//! `NiTransformController` and `NiBlendAccumTransformInterpolator`: the transform controller's
//! constructor, destructor, clone and factory, its interpolator's creation, linking, pose
//! synchronisation and viewer strings, the type test of its target, the equality test, the blend
//! accumulation interpolator's constructor and deleting destructor, and the pose value
//! `NiTransformInterpolator::SetPoseValue`.
//!
//! Fields as the code reads them (Xbox PDB): `NiTimeController`'s target (+0x2c) and scaled time
//! (+0x28); `NiSingleInterpController`'s interpolator (+0x34); a `NiTransformInterpolator`'s
//! rotation (+0x18), scale (+0x28) and data (+0x2c); the target's local rotation (+0x34),
//! translation (+0x58) and scale (+0x64); the blend accumulation interpolator's accumulated
//! transform (+0x30), array (+0x50) and reset flag (+0x54).
//!
//! **Floats.** The animation family runs on main and on the AI threads, so every float copied
//! through the x87 stack is quieted as the exe's `FLD`/`FSTP` does
//! ([`engine_core::x87::x87_quiet_bits`]), and the unset marker is compared as the x87 loads it
//! ([`engine_core::x87::x87_load32`]).

use crate::image;
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_quiet_bits};
use engine_core::{args, typed_call, Engine};

use super::accum_blend;
use super::forwarding;
use super::FAMILY;

image! {
    /// `NiTransformInterpolator` (Xbox PDB), 0x48 bytes: an `NiKeyBasedInterpolator` (vtable,
    /// count, last time), the transform value (translation, rotation `w x y z`, scale), the data
    /// and the last key indices. Floats are declared as their bit patterns.
    pub struct NiTransformInterpolator / NiTransformInterpolatorImage: 0x48 {
        /// The vtable.
        0x00 m_vtable: u32,
        /// `m_uiRefCount` (Xbox PDB).
        0x04 m_uiRefCount: u32,
        /// `NiInterpolator::m_fLastTime` (Xbox PDB).
        0x08 m_fLastTime: u32,
        /// `m_kTransformValue.m_kTranslate` (Xbox PDB), three floats.
        0x0C m_kTranslate: [u32; 3],
        /// `m_kTransformValue.m_kRotate` (Xbox PDB), four floats (`m_fW` first).
        0x18 m_kRotate: [u32; 4],
        /// `m_kTransformValue.m_fScale` (Xbox PDB).
        0x28 m_fScale: u32,
        /// `m_spData` (Xbox PDB): `NiPointer<NiTransformData>`.
        0x2C m_spData: u32,
        /// `m_usLastTransIdx` (Xbox PDB).
        0x30 m_usLastTransIdx: u16,
        /// `m_usLastRotIdx` (Xbox PDB).
        0x32 m_usLastRotIdx: u16,
        /// `m_usLastScaleIdx` (Xbox PDB).
        0x34 m_usLastScaleIdx: u16,
        /// Padding after the last key indices.
        0x36 m_pad: u16,
        /// `m_origTranslate` (Xbox PDB), three floats.
        0x38 m_origTranslate: [u32; 3],
        /// `bPose` (Xbox PDB).
        0x44 bPose: u8,
        /// Padding to the class's size.
        0x45 m_pad2: [u8; 3],
    }
}

/// `NiTransformController::ms_RTTI` (the class's `NiRTTI` record).
const NI_TRANSFORM_CONTROLLER_RTTI: u32 = 0x011f_36ec;
/// `NiTransformInterpolator::ms_RTTI` and `NiAVObject::ms_RTTI`.
const NI_TRANSFORM_INTERPOLATOR_RTTI: u32 = 0x011f_3e50;
const NI_AV_OBJECT_RTTI: u32 = 0x011f_4280;

/// `NiSingleInterpController::m_spInterpolator` (+0x34) and `NiTimeController`'s target (+0x2c).
const INTERPOLATOR: u32 = 0x34;
const TARGET: u32 = 0x2c;

/// The imported `InterlockedIncrement` and `InterlockedDecrement`.
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// The memory manager singleton and its `Allocate` (thiscall, the size).
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
/// The compiler's array constructor iterator and the accumulation item constructor it is given.
const VECTOR_CONSTRUCT: u32 = 0x0040_1050;
const ACCUM_ITEM_CONSTRUCT: u32 = 0x00a3_62f0;

/// `NiQuaternion::FromRotation` (00a6df40) and `ToRotation` (004f0180; a family member).
const QUATERNION_FROM_ROTATION: u32 = 0x00a6_df40;
/// `NiTransformInterpolator::NiTransformInterpolator` (00a3fae0, a `NiQuatTransform` by value)
/// and the constructor from a data object (00a3fa30).
const TRANSFORM_INTERPOLATOR_CONSTRUCT: u32 = 0x00a3_fae0;
const TRANSFORM_INTERPOLATOR_FROM_DATA: u32 = 0x00a3_fa30;

/// `NiSingleInterpController::LoadBinary` (00a38f80), `00a645b0` (thiscall on the stream) and
/// `NiStream::GetObjectFromLinkID` (00a63430).
const SINGLE_LOAD_BINARY: u32 = 0x00a3_8f80;
const STREAM_READ_LINK: u32 = 0x00a6_45b0;
const STREAM_GET_OBJECT_FROM_LINK: u32 = 0x00a6_3430;
/// The stream's file version word (+0xd8) and the version below which the old data link is read.
const STREAM_VERSION: u32 = 0xd8;
const LINK_VERSION: u32 = 0x0a01_0068;

/// `NiBlendInterpolator::NiBlendInterpolator` (00a370b0; (flag, float, count)), the
/// `NiBlendAccumTransformInterpolator` vtable and the other blend interpolator's constructor
/// (00a40980).
const BLEND_INTERPOLATOR_CONSTRUCT: u32 = 0x00a3_70b0;
const BLEND_ACCUM_VTABLE: u32 = 0x0109_6784;
const BLEND_TRANSFORM_CONSTRUCT: u32 = 0x00a4_0980;

/// The constant words copied into a fresh `NiQuatTransform`: the translation (`011a8400`), the
/// rotation (`011f3704`) and the scale float (`01096b8c`); the double the pose value compares
/// against (`010241b0`, -FLT_MAX).
const INVALID_TRANSLATE: u32 = 0x011a_8400;
const INVALID_ROTATE: u32 = 0x011f_3704;
const INVALID_SCALE: u32 = 0x0109_6b8c;
const UNSET_DOUBLE: u32 = 0x0102_41b0;

/// `NiTimeController::DontDoUpdate`-era base destructor `00a6d290`.
const TIME_CONTROLLER_DESTRUCT: u32 = 0x00a6_d290;

/// The `NiTransformController` vtable, its base constructor (00a38e00) and the members copy
/// (00a38ef0).
const TRANSFORM_CONTROLLER_VTABLE: u32 = 0x0109_687c;
const SINGLE_INTERP_CONSTRUCT: u32 = 0x00a3_8e00;
const COPY_MEMBERS: u32 = 0x00a3_8ef0;

/// `NiSingleInterpController::IsEqual` (00a39030) and `GetViewerStrings` (00a390a0).
const SINGLE_IS_EQUAL: u32 = 0x00a3_9030;
const SINGLE_GET_VIEWER_STRINGS: u32 = 0x00a3_90a0;
/// The key replacements of `NiTransformData` (thiscall, (keys, count, type)): rotation
/// `00a4e2e0`, position `00a4e350`, scale `00a4e3b0`.
const DATA_SET_ROTATION_KEYS: u32 = 0x00a4_e2e0;
const DATA_SET_POSITION_KEYS: u32 = 0x00a4_e350;
const DATA_SET_SCALE_KEYS: u32 = 0x00a4_e3b0;
/// `00653290` (thiscall on an object, an `NiRTTI` record): the object when it is of that class.
const DYNAMIC_CAST: u32 = 0x0065_3290;
/// `NiGetViewerString` (00a7d330) and the viewer-string array's grow (0096ad30) and set
/// (0096ae90).
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;

/// The inlined `NiPointer` release of `object` (the decrement of its count at +4; `DeleteThis`,
/// vtable slot +4, at zero).
fn release(e: &mut Engine, object: u32) {
    if object != 0
        && e.call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
            .u32()
            == 0
    {
        e.vcall(object, 4, &[]);
    }
}

// Typed from 00a360b0
/// `NiTransformController::IsEqual` (Xbox PDB; thiscall, the other object): what
/// `NiSingleInterpController::IsEqual` (00a39030) answers.
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    e.call(SINGLE_IS_EQUAL, &args![this, other]).bool()
}

// Typed from 00a360d0
/// Unnamed in the engine map (thiscall, no stack words; a destructor body): releases
/// `m_spInterpolator` (+0x34), then tail-jumps to the base destructor `00a6d290`.
pub fn fn_00a360d0(e: &mut Engine, this: Ptr) {
    let interpolator = e.mem.u32(this.addr().wrapping_add(INTERPOLATOR));
    release(e, interpolator);
    e.call(TIME_CONTROLLER_DESTRUCT, &args![this]);
}

// Typed from 00a36100
/// `NiTransformController::CreatePoseInterpolator` (Xbox PDB; thiscall, one word it does not
/// read, `RET 4`): a `NiTransformInterpolator` (0x48 bytes from `operator new`, null when that
/// fails) made from the target's local transform: its translation (+0x58), its rotation (+0x34)
/// as a quaternion and its scale (+0x64), passed by value.
pub fn create_pose_interpolator(e: &mut Engine, this: Ptr, _unused: u32) -> Ptr {
    let target = e.mem.u32(this.addr().wrapping_add(TARGET));
    e.with_stack(0x10, |e, quaternion| {
        let quaternion = quaternion.addr();
        e.call(
            QUATERNION_FROM_ROTATION,
            &args![quaternion, target.wrapping_add(0x34)],
        );
        let scale = x87_quiet_bits(e.mem.u32(target.wrapping_add(0x64)));
        let translate = [
            e.mem.u32(target.wrapping_add(0x58)),
            e.mem.u32(target.wrapping_add(0x5c)),
            e.mem.u32(target.wrapping_add(0x60)),
        ];
        let rotate = [
            e.mem.u32(quaternion),
            e.mem.u32(quaternion.wrapping_add(4)),
            e.mem.u32(quaternion.wrapping_add(8)),
            e.mem.u32(quaternion.wrapping_add(0xc)),
        ];
        let block = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0x48u32)
        );
        if block == 0 {
            return Ptr::NULL;
        }
        Ptr::new(
            e.call(
                TRANSFORM_INTERPOLATOR_CONSTRUCT,
                &args![
                    block,
                    translate[0],
                    translate[1],
                    translate[2],
                    rotate[0],
                    rotate[1],
                    rotate[2],
                    rotate[3],
                    scale
                ],
            )
            .u32(),
        )
    })
}

// Typed from 00a36190
/// `NiTransformController::LoadBinary` (Xbox PDB; thiscall, one word, `RET 4`):
/// `NiSingleInterpController::LoadBinary`, then for a file older than 10.1.0.104 the old data
/// link (00a645b0 on the stream).
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(SINGLE_LOAD_BINARY, &args![this, stream]);
    if e.mem.u32(stream.addr().wrapping_add(STREAM_VERSION)) < LINK_VERSION {
        e.call(STREAM_READ_LINK, &args![stream]);
    }
}

// Typed from 00a361c0
/// `NiTransformController::LinkObject` (Xbox PDB; thiscall, one word, `RET 4`):
/// `NiSingleInterpController::LinkObject`, then for a file older than 10.1.0.104 a
/// `NiTransformInterpolator` (0x48 bytes, 00a3fa30 with the linked data object; null when the
/// allocation fails) becomes `m_spInterpolator` (the old one released, the new one counted up
/// when they differ) and gets its vtable slot +0xBC call.
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00a3_5850,
        forwarding::ni_single_interp_controller_link_object(e, this, stream)
    );
    if e.mem.u32(stream.addr().wrapping_add(STREAM_VERSION)) >= LINK_VERSION {
        return;
    }
    let data = e.call(STREAM_GET_OBJECT_FROM_LINK, &args![stream]).u32();
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x48u32)
    );
    let interpolator = if block != 0 {
        e.call(TRANSFORM_INTERPOLATOR_FROM_DATA, &args![block, data])
            .u32()
    } else {
        0
    };
    let old = e.mem.u32(this.addr().wrapping_add(INTERPOLATOR));
    if old != interpolator {
        release(e, old);
        e.mem
            .set_u32(this.addr().wrapping_add(INTERPOLATOR), interpolator);
        if interpolator != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![interpolator.wrapping_add(4)]);
        }
    }
    let interpolator = e.mem.u32(this.addr().wrapping_add(INTERPOLATOR));
    e.vcall(interpolator, 0xbc, &[]);
}

// Typed from 00a363b0
/// Unnamed in the engine map (by its vtable the `NiBlendAccumTransformInterpolator`
/// constructor; thiscall, three words, `RET 0xC`): `NiBlendInterpolator::NiBlendInterpolator`,
/// the vtable, the invalid accumulated transform (+0x30), no `m_pkAccumArray` (+0x50),
/// `m_bReset` (+0x54) false; then, for a non-zero `m_ucArraySize` (+0xD), an array of that many
/// 0x68-byte items from the memory manager built by the vector constructor iterator. Answers
/// `this`.
pub fn fn_00a363b0(e: &mut Engine, this: Ptr, flag: u32, threshold: u32, count: u32) -> Ptr {
    let at = this.addr();
    e.call(
        BLEND_INTERPOLATOR_CONSTRUCT,
        &args![this, flag, x87_quiet_bits(threshold), count],
    );
    e.mem.set_u32(at, BLEND_ACCUM_VTABLE);
    for i in 0..3 {
        let word = e.mem.u32(INVALID_TRANSLATE + i * 4);
        e.mem.set_u32(at.wrapping_add(0x30 + i * 4), word);
    }
    for i in 0..4 {
        let word = e.mem.u32(INVALID_ROTATE + i * 4);
        e.mem.set_u32(at.wrapping_add(0x3c + i * 4), word);
    }
    let scale = x87_quiet_bits(e.mem.u32(INVALID_SCALE));
    e.mem.set_u32(at.wrapping_add(0x4c), scale);
    let size = e.mem.u8(at.wrapping_add(0xd));
    e.mem.set_u32(at.wrapping_add(0x50), 0);
    e.mem.set_u8(at.wrapping_add(0x54), 0);
    if size == 0 {
        return this;
    }
    let items = u32::from(size);
    let bytes = items.saturating_mul(0x68);
    let array = e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, bytes]).u32();
    if array != 0 {
        e.call(
            VECTOR_CONSTRUCT,
            &args![array, 0x68u32, items, ACCUM_ITEM_CONSTRUCT],
        );
    }
    e.mem.set_u32(at.wrapping_add(0x50), array);
    this
}

// Typed from 00a36490
/// `NiBlendAccumTransformInterpolator::_scalar_deleting_destructor_` (Xbox PDB): runs the
/// destructor body, then the sized delete of 0x58 bytes when bit 0 of `flags` is set. Answers
/// `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00a3_9290, accum_blend::destructor(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), 0x58u32)
        );
    }
    this
}

// Typed from 00a364b0
/// `NiTransformInterpolator::SetPoseValue` (Xbox PDB; thiscall, an `NiQuatTransform` by value:
/// translation, rotation `w x y z`, scale): each part that is not the unset double -FLT_MAX
/// (`010241b0`; a NaN counts as set) is stored in the transform value, and the data's keys of
/// that part, when there is data, are replaced by none. The rotation is tested by its `x` word
/// and copied as words; the scale goes through the x87 stack; the translation is tested by its
/// first word and copied as words. In that order.
#[allow(clippy::too_many_arguments)]
pub fn set_pose_value(
    e: &mut Engine,
    this: Ptr,
    translate_x: u32,
    translate_y: u32,
    translate_z: u32,
    rotate_w: u32,
    rotate_x: u32,
    rotate_y: u32,
    rotate_z: u32,
    scale: u32,
) {
    let unset = f64::from_bits(e.mem.u64(UNSET_DOUBLE));
    let this = this.cast::<NiTransformInterpolator>();
    let at = this.addr();
    if x87_load32(rotate_x) != unset {
        let rotate = [rotate_w, rotate_x, rotate_y, rotate_z];
        for i in 0..4u32 {
            e.mem
                .set_u32(at.wrapping_add(0x18 + 4 * i), rotate[i as usize]);
        }
        let data = e.get(this, NiTransformInterpolator::m_spData);
        if data != 0 {
            e.call(DATA_SET_ROTATION_KEYS, &args![data, 0u32, 0u32, 0u32]);
        }
    }
    if x87_load32(scale) != unset {
        let data = e.get(this, NiTransformInterpolator::m_spData);
        e.set(
            this,
            NiTransformInterpolator::m_fScale,
            x87_quiet_bits(scale),
        );
        if data != 0 {
            e.call(DATA_SET_SCALE_KEYS, &args![data, 0u32, 0u32, 0u32]);
        }
    }
    if x87_load32(translate_x) != unset {
        let translate = [translate_x, translate_y, translate_z];
        for i in 0..3u32 {
            e.mem
                .set_u32(at.wrapping_add(0xc + 4 * i), translate[i as usize]);
        }
        let data = e.get(this, NiTransformInterpolator::m_spData);
        if data != 0 {
            e.call(DATA_SET_POSITION_KEYS, &args![data, 0u32, 0u32, 0u32]);
        }
    }
}

// Typed from 00a36560
/// Unnamed in the engine map (thiscall, no stack words; by its body the `NiTransformController`
/// constructor): the base constructor 00a38e00, then the `NiTransformController` vtable. Answers
/// `this`.
pub fn fn_00a36560(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(SINGLE_INTERP_CONSTRUCT, &args![this]);
    e.mem.set_u32(this.addr(), TRANSFORM_CONTROLLER_VTABLE);
    this
}

// Typed from 00a36590
/// `NiTransformController::SynchronizePoseInterpolator` (Xbox PDB; thiscall, two words, `RET 8`,
/// the second not read): the interpolator as an `NiTransformInterpolator` (00653290 with its
/// `NiRTTI` record; null stays null) is given the target's local transform as its pose
/// (`SetPoseValue`, 00a364b0): the translation (+0x58), the rotation (+0x34) as a quaternion and
/// the scale (+0x64).
pub fn synchronize_pose_interpolator(e: &mut Engine, this: Ptr, interpolator: Ptr, _unused: u32) {
    let pose = if interpolator.addr() == 0 {
        0
    } else {
        e.call(
            DYNAMIC_CAST,
            &args![interpolator, NI_TRANSFORM_INTERPOLATOR_RTTI],
        )
        .u32()
    };
    let target = e.mem.u32(this.addr().wrapping_add(TARGET));
    e.with_stack(0x10, |e, quaternion| {
        let q = quaternion.addr();
        e.call(
            QUATERNION_FROM_ROTATION,
            &args![q, target.wrapping_add(0x34)],
        );
        let scale = x87_quiet_bits(e.mem.u32(target.wrapping_add(0x64)));
        let translate = [
            e.mem.u32(target.wrapping_add(0x58)),
            e.mem.u32(target.wrapping_add(0x5c)),
            e.mem.u32(target.wrapping_add(0x60)),
        ];
        let rotate = [
            e.mem.u32(q),
            e.mem.u32(q.wrapping_add(4)),
            e.mem.u32(q.wrapping_add(8)),
            e.mem.u32(q.wrapping_add(0xc)),
        ];
        e.call(
            0x00a3_64b0,
            &args![
                pose,
                translate[0],
                translate[1],
                translate[2],
                rotate[0],
                rotate[1],
                rotate[2],
                rotate[3],
                scale
            ],
        );
    });
}

// Typed from 00a36620
/// `NiTransformController::CreateBlendInterpolator` (Xbox PDB; thiscall, five words,
/// `RET 0x14`; the first is not read): with `accumulate` (a byte) a 0x58-byte
/// `NiBlendAccumTransformInterpolator` (00a363b0), else a 0x30-byte blend interpolator built by
/// 00a40980, each from (flag, threshold, count); null when `operator new` fails.
pub fn create_blend_interpolator(
    e: &mut Engine,
    _this: Ptr,
    _unused: u32,
    flag: u32,
    accumulate: u32,
    threshold: u32,
    count: u32,
) -> Ptr {
    let threshold = x87_quiet_bits(threshold);
    if accumulate & 0xff != 0 {
        let block = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0x58u32)
        );
        if block == 0 {
            return Ptr::NULL;
        }
        return e
            .call(0x00a3_63b0, &args![block, flag, threshold, count])
            .ptr();
    }
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x30u32)
    );
    if block == 0 {
        return Ptr::NULL;
    }
    e.call(
        BLEND_TRANSFORM_CONSTRUCT,
        &args![block, flag, threshold, count],
    )
    .ptr()
}

// Typed from 00a367c0
/// `NiTransformController::CreateClone` (Xbox PDB; thiscall, one word, `RET 4`): a new
/// 0x38-byte controller (`operator new`, 00a38e00, the `NiTransformController` vtable) given the
/// members (00a38ef0(clone, process), also run with a null clone when the allocation fails).
/// Answers the clone.
pub fn create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x38u32)
    );
    if block != 0 {
        e.call(SINGLE_INTERP_CONSTRUCT, &args![block]);
        e.mem.set_u32(block, TRANSFORM_CONTROLLER_VTABLE);
    }
    e.call(COPY_MEMBERS, &args![this, block, process]);
    Ptr::new(block)
}

// Typed from 00a36810
/// Unnamed (no Ghidra function; by its body the creation function of `NiTransformController`; no
/// arguments): a new 0x38-byte controller (`operator new`, 00a38e00, the vtable), or null.
pub fn fn_00a36810(e: &mut Engine) -> Ptr {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x38u32)
    );
    if block == 0 {
        return Ptr::NULL;
    }
    e.call(SINGLE_INTERP_CONSTRUCT, &args![block]);
    e.mem.set_u32(block, TRANSFORM_CONTROLLER_VTABLE);
    Ptr::new(block)
}

// Typed from 00a36840
/// `NiTransformController::GetViewerStrings` (Xbox PDB; thiscall, the strings): the parent's
/// strings (00a390a0), then the class name (the first word of the `NiRTTI` record at 011f36ec)
/// appended: when the 16-bit size (+0xa) has reached the capacity (+0x8) the array grows to the
/// step (+0xe) plus the size first; the text goes in through the strings argument's stack word.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(SINGLE_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.mem.u32(NI_TRANSFORM_CONTROLLER_RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    let at = strings.addr();
    let size = u32::from(e.mem.u16(at.wrapping_add(0xa)));
    if size >= u32::from(e.mem.u16(at.wrapping_add(8))) {
        let step = u32::from(e.mem.u16(at.wrapping_add(0xe)));
        e.call(STRINGS_GROW, &args![strings, step + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![strings, size, slot]);
    });
}

// Typed from 00a44de0
/// `NiTransformController::InterpTargetIsCorrectType` (Xbox PDB; thiscall, the target, `RET 4`;
/// `this` is not read): whether the target is an `NiAVObject`: its `NiRTTI` (vtable +8) or a base
/// of it (each record's +4) is `NiAVObject::ms_RTTI` (011f4280). A null target is not.
pub fn interp_target_is_correct_type(e: &mut Engine, _unused: Ptr, target: Ptr) -> bool {
    if target.addr() == 0 {
        return false;
    }
    let mut rtti = e.vcall(target.addr(), 8, &[]).u32();
    while rtti != 0 {
        if rtti == NI_AV_OBJECT_RTTI {
            return true;
        }
        rtti = e.mem.u32(rtti.wrapping_add(4));
    }
    false
}
