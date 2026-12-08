//! `NiBlendTransformInterpolator`'s remaining methods: equality, cloning, binary loading and the
//! viewer strings. Its update, single-value store, blend of several and quaternion normalisation
//! are in [`super::blend`].
//!
//! Fields as the code reads them (Xbox PDB): the blend's array size (+0xD), item array (+0x14) and
//! the class's RTTI record; the object is 0x30 bytes. These functions do no float arithmetic: they
//! call the `NiBlendInterpolator` base methods and the stream and viewer-string helpers by address,
//! and copy the fresh transform's words, so they are the same code on both kinds of thread.

use super::blend_interp;
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// `NiBlendTransformInterpolator::ms_RTTI` (the class's `NiRTTI` record; its first word is the
/// class name) and the class's vtable, and the object's size.
const RTTI: u32 = 0x011f_3e64;
const VTABLE: u32 = 0x0109_750c;
const OBJECT_SIZE: u32 = 0x30;
/// `NiBlendInterpolator`'s default constructor (`00a36890`).
const BLEND_CONSTRUCT: u32 = 0x00a3_6890;
/// `operator new` (`00aa13e0`, `cdecl (size)`).
const OPERATOR_NEW: u32 = 0x00aa_13e0;
/// `NiQuatTransform::LoadBinary` (`00a38bb0`, `thiscall (transform; stream)`).
const QUAT_TRANSFORM_LOAD_BINARY: u32 = 0x00a3_8bb0;
/// `NiStream::m_uiNifFileVersion` (+0xD8, as the PC code reads it) and the first file version that
/// no longer stores the blend's transform.
const STREAM_VERSION: u32 = 0xd8;
const VERSION_WITHOUT_TRANSFORM: u32 = 0x0a01_006e;
/// `NiGetViewerString` (`00a7d330`, `cdecl (text)`); the viewer-string array's grow
/// (`0096ad30`, `thiscall (array; new capacity)`) and store
/// (`0096ae90`, `thiscall (array; index, &string)`).
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
/// The fresh transform's translation (`011a8400`) and rotation (`011f3704`), and the invalid scale
/// (`01096b8c`): read where they are (`NiQuatTransform`: rotation +0xC, scale +0x1C).
const FRESH_TRANSLATE: u32 = 0x011a_8400;
const FRESH_ROTATE: u32 = 0x011f_3704;
const INVALID_SCALE: u32 = 0x0109_6b8c;
const ROTATE: u32 = 0xc;
const SCALE: u32 = 0x1c;

// Typed from 00a40a20
/// `NiBlendTransformInterpolator::IsEqual` (Xbox PDB, matched by the engine map; `thiscall`, one
/// word: the other object): `NiBlendInterpolator::IsEqual`'s answer.
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    typed_call!(FAMILY, 0x00a3_6fd0, blend_interp::is_equal(e, this, other))
}

// Typed from 00a40a50
/// `NiBlendTransformInterpolator::CreateClone` (Xbox PDB, matched by the engine map; `thiscall`,
/// one word: the cloning process): a 0x30-byte block constructed as a `NiBlendInterpolator`
/// (`00a36890`) with this class's vtable, then `CopyMembers` (`00a37510`) into it. When the
/// allocation fails `CopyMembers` still runs, into address 0, and null is the answer.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: u32) -> Ptr {
    let object = e.call(OPERATOR_NEW, &args![OBJECT_SIZE]).u32();
    if object == 0 {
        typed_call!(
            FAMILY,
            0x00a3_7510,
            blend_interp::copy_members(e, this, Ptr::new(0), Ptr::new(cloning))
        );
        return Ptr::new(0);
    }
    e.call(BLEND_CONSTRUCT, &args![object]);
    e.mem.set_u32(object, VTABLE);
    typed_call!(
        FAMILY,
        0x00a3_7510,
        blend_interp::copy_members(e, this, Ptr::new(object), Ptr::new(cloning))
    );
    Ptr::new(object)
}

// Typed from 00a40ab0
/// `NiBlendTransformInterpolator::LoadBinary` (Xbox PDB, matched by the engine map; `thiscall`,
/// one word: the stream): `NiBlendInterpolator::LoadBinary`; files before version `0x0a01006e`
/// also hold a transform, read (`NiQuatTransform::LoadBinary`, `00a38bb0`) into a stack
/// `NiQuatTransform` that starts as a fresh one (translation `011a8400` and rotation `011f3704`
/// copied as words, the scale `01096b8c` through the FPU) and is then dropped.
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00a3_7980,
        blend_interp::load_binary(e, this, stream)
    );
    if e.mem.u32(stream.addr().wrapping_add(STREAM_VERSION)) >= VERSION_WITHOUT_TRANSFORM {
        return;
    }
    e.with_stack(0x20, |e, transform| {
        let transform = transform.addr();
        for i in 0..3u32 {
            let word = e.mem.u32(FRESH_TRANSLATE.wrapping_add(4 * i));
            e.mem.set_u32(transform.wrapping_add(4 * i), word);
        }
        for i in 0..4u32 {
            let word = e.mem.u32(FRESH_ROTATE.wrapping_add(4 * i));
            e.mem.set_u32(transform.wrapping_add(ROTATE + 4 * i), word);
        }
        let scale = x87_quiet_bits(e.mem.u32(INVALID_SCALE));
        e.mem.set_u32(transform.wrapping_add(SCALE), scale);
        e.call(QUAT_TRANSFORM_LOAD_BINARY, &args![transform, stream]);
    });
}

// Typed from 00a41170
/// `NiBlendTransformInterpolator::GetViewerStrings` (Xbox PDB, matched by the engine map;
/// `thiscall`, one word: the strings array): `NiBlendInterpolator::GetViewerStrings`
/// (`00a38080`), then the class name (the first word of the `NiRTTI` record) appended: when the
/// 16-bit size (+0xA) has reached the capacity (+0x8) the array grows to the step (+0xE) plus the
/// size first, then the string is stored at the old size.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        FAMILY,
        0x00a3_8080,
        blend_interp::get_viewer_strings(e, this, strings)
    );
    let class_name = e.mem.u32(RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    let size = u32::from(e.mem.u16(strings.addr().wrapping_add(0xa)));
    if size >= u32::from(e.mem.u16(strings.addr().wrapping_add(8))) {
        let step = u32::from(e.mem.u16(strings.addr().wrapping_add(0xe)));
        e.call(STRINGS_GROW, &args![strings, step.wrapping_add(size)]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![strings, size, slot]);
    });
}
