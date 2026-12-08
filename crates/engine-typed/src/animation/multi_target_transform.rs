//! `NiMultiTargetTransformController`: a controller driving several blend transform interpolators
//! into their targets, with its array set-up, destructor, clone, binary save and load, and viewer
//! strings. The class is 0x40 bytes: an `NiTimeController` (flags +8, key times +0x14 and +0x18,
//! target +0x2c) then the interpolator array (+0x34, 0x30-byte elements), the target table (+0x38)
//! and the 16-bit interpolator count (+0x3c).
//!
//! Every float is only copied through the x87 (the two times of `GuaranteeTimeRange`, the active
//! ranges of `ResetTimeExtrema` and the scale of `CreatePoseInterpolator`), so the x87 helpers do
//! the quieting and the compares; there is no arithmetic to round at a thread's precision.

use super::blend_interp;
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed_call;
use engine_core::x87::{x87_load32, x87_quiet, x87_quiet_bits};
use engine_core::{args, Engine};

/// The class's vtable and size, and its fields: flags (the `NiTimeController` byte at +8), low and
/// high key times, target, interpolator array, target table and interpolator count.
const VTABLE: u32 = 0x0109_6444;
const SIZE: u32 = 0x40;
const FLAGS: u32 = 0x8;
const LOW_KEY_TIME: u32 = 0x14;
const HIGH_KEY_TIME: u32 = 0x18;
const TARGET: u32 = 0x2c;
const INTERPOLATORS: u32 = 0x34;
const TARGETS: u32 = 0x38;
const COUNT: u32 = 0x3c;
/// The size of one blend transform interpolator (an element of the interpolator array).
const INTERPOLATOR_SIZE: u32 = 0x30;
/// `NiAVObject`: the name handle (+8, the `NiObjectNET` name), the local rotation matrix (+0x34),
/// translation (+0x58) and scale (+0x64).
const NAME: u32 = 0x8;
const AV_LOCAL_ROTATE: u32 = 0x34;
const AV_LOCAL_TRANSLATE: u32 = 0x58;
const AV_LOCAL_SCALE: u32 = 0x64;
/// The 16-bit "no index" answer (`01096320`) of both index searches.
const INVALID_INDEX: u32 = 0x0109_6320;
/// The `NiRTTI` of `NiAVObject`, looked for in the target's class chain.
const NI_AV_OBJECT_RTTI: u32 = 0x011f_4280;
/// Virtual slots: the `NiObject`/`NiInterpolator` ones (GetRTTI +8, IsEqual +0x5c, ProcessClone
/// +0x68, GetActiveTimeRange +0xc0, GuaranteeTimeRange +0xc4) and the `NiStream` SaveLinkID
/// (+0x30).
const SLOT_GET_RTTI: u32 = 0x8;
const SLOT_IS_EQUAL: u32 = 0x5c;
const SLOT_PROCESS_CLONE: u32 = 0x68;
const SLOT_GET_ACTIVE_TIME_RANGE: u32 = 0xc0;
const SLOT_GUARANTEE_TIME_RANGE: u32 = 0xc4;
const SLOT_SAVE_LINK_ID: u32 = 0x30;
/// The memory manager (`011f6238`) and its allocate and deallocate; `operator new`, the array
/// allocator, the table allocator and free, the sized deletes, `memset`, the vector constructor
/// iterator, the blend interpolator's constructor and `InterlockedIncrement`.
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
const TABLE_ALLOCATE: u32 = 0x00aa_1070;
const TABLE_FREE: u32 = 0x00aa_10f0;
const MEMSET: u32 = 0x00ec_61c0;
const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x0040_1050;
const BLEND_INTERPOLATOR_CONSTRUCTOR: u32 = 0x00a4_09b0;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
/// `NiTimeController`'s destructor, `ProcessClone`, the member copy (`this` = source, then
/// destination and process), `IsEqual`, and `SaveBinary`; `NiInterpController`'s constructor,
/// `ResetTimeExtrema`, `LoadBinary` and `GetViewerStrings`; the blend interpolator's member copy.
const TIME_CONTROLLER_DESTRUCT: u32 = 0x00a6_d290;
const TIME_CONTROLLER_PROCESS_CLONE: u32 = 0x00a6_d0c0;
const TIME_CONTROLLER_COPY_MEMBERS: u32 = 0x00a2_f8a0;
const TIME_CONTROLLER_IS_EQUAL: u32 = 0x00c2_83f0;
const TIME_CONTROLLER_SAVE_BINARY: u32 = 0x00c2_7120;
const INTERP_CONTROLLER_CONSTRUCT: u32 = 0x00a2_f8c0;
const INTERP_CONTROLLER_RESET_TIME_EXTREMA: u32 = 0x00a2_f8f0;
const INTERP_CONTROLLER_LOAD_BINARY: u32 = 0x00a2_f910;
const INTERP_CONTROLLER_GET_VIEWER_STRINGS: u32 = 0x00a2_f980;
const BLEND_INTERPOLATOR_COPY_MEMBERS: u32 = 0x00a4_0aa0;
/// `NiTransformInterpolator`'s constructor and `NiQuaternion::FromRotation`.
const TRANSFORM_INTERPOLATOR_CONSTRUCT: u32 = 0x00a3_fae0;
const QUATERNION_FROM_ROTATION: u32 = 0x00a6_df40;
/// The cloning process's map lookup (`this` = map, `(key, &out)`, answers whether found).
const CLONE_MAP_GET_AT: u32 = 0x00a5_3c30;
/// `NiStream::ResolveLinkID` (`this` = the stream).
const STREAM_RESOLVE_LINK_ID: u32 = 0x00a6_4620;
/// `NiGetViewerString` and `NiGetViewerString_ov6`, the viewer-string array's growth and store,
/// and the `"m_usNumInterps"` text.
const GET_VIEWER_STRING: u32 = 0x00a7_d330;
const GET_VIEWER_STRING_OV6: u32 = 0x00a7_d490;
const VIEWER_STRINGS_GROW: u32 = 0x0096_ad30;
const VIEWER_STRINGS_SET_AT: u32 = 0x0096_ae90;
const TEXT_NUM_INTERPS: u32 = 0x0109_652c;
/// The class's `NiRTTI` record.
const RTTI: u32 = 0x011f_36bc;
/// The float `FLT_MAX` and `-FLT_MAX` (key-time starts) and the `double`s they are compared with;
/// the `-FLT_MAX` scale, the invalid translation and rotation statics.
const FLT_MAX_FLOAT: u32 = 0x0109_643c;
const NEGATIVE_FLT_MAX_FLOAT: u32 = 0x0101_5f5c;
const FLT_MAX_DOUBLE: u32 = 0x0102_31b0;
const NEGATIVE_FLT_MAX_DOUBLE: u32 = 0x0102_41b0;
/// `NiStream`'s input and output binary streams (+0x24c, +0x250); a binary stream's position,
/// read function and write function.
const STREAM_INPUT: u32 = 0x24c;
const STREAM_OUTPUT: u32 = 0x250;
const STREAM_POSITION: u32 = 0x4;
const STREAM_READ: u32 = 0x8;
const STREAM_WRITE: u32 = 0xc;
/// `NiTransformInterpolator`'s size.
const TRANSFORM_INTERPOLATOR_SIZE: u32 = 0x48;

/// Element `index` of the interpolator array at `interpolators`.
fn interpolator_at(interpolators: u32, index: u16) -> u32 {
    interpolators.wrapping_add(u32::from(index).wrapping_mul(INTERPOLATOR_SIZE))
}

/// `strcmp(a, b) == 0` as the exe's inlined loop does it: byte by byte, stopping at the first
/// difference or at the common end.
fn same_text(e: &Engine, a: u32, b: u32) -> bool {
    let mut offset = 0u32;
    loop {
        let left = e.mem.u8(a.wrapping_add(offset));
        let right = e.mem.u8(b.wrapping_add(offset));
        if left != right {
            return false;
        }
        if left == 0 {
            return true;
        }
        offset = offset.wrapping_add(1);
    }
}

/// The array of `count` `NiBlendTransformInterpolator`s as `00a2feb0` and `00a30160` make it: a
/// block of the count word plus the elements (all ones on a size overflow; a count of 0, which no
/// caller reaches, asks the memory manager for 4 bytes), the count stored first and the
/// constructor run on every element. Answers the first element, 0 when the allocation fails.
fn new_blend_interpolators(e: &mut Engine, count: u32) -> u32 {
    let block = if count == 0 {
        e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 4u32]).u32()
    } else {
        let size = count.saturating_mul(INTERPOLATOR_SIZE).saturating_add(4);
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1420,
            crate::crt::ni_file::allocate_kind_2(e, size)
        )
    };
    if block == 0 {
        return 0;
    }
    e.mem.set_u32(block, count);
    e.call(
        VECTOR_CONSTRUCTOR_ITERATOR,
        &args![
            block.wrapping_add(4),
            INTERPOLATOR_SIZE,
            count,
            BLEND_INTERPOLATOR_CONSTRUCTOR
        ],
    );
    block.wrapping_add(4)
}

/// Appends `text` to the viewer-string array `strings`: grown to the step plus the size first when
/// the 16-bit size (+0xa) has reached the capacity (+8), then stored at the old size.
fn append_viewer_string(e: &mut Engine, strings: u32, text: u32) {
    let size = u32::from(e.mem.u16(strings.wrapping_add(0xa)));
    if size >= u32::from(e.mem.u16(strings.wrapping_add(8))) {
        let step = u32::from(e.mem.u16(strings.wrapping_add(0xe)));
        e.call(VIEWER_STRINGS_GROW, &args![strings, step + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(VIEWER_STRINGS_SET_AT, &args![strings, size, slot]);
    });
}

// Typed from 00a2fa20
/// `NiMultiTargetTransformController::GetInterpolatorCount`: the 16-bit interpolator count at
/// +0x3c.
pub fn get_interpolator_count(e: &mut Engine, this: Ptr) -> u16 {
    e.mem.u16(this.addr().wrapping_add(COUNT))
}

// Typed from 00a2fa30
/// `NiMultiTargetTransformController::GetInterpolator`: the address of element `index` (0x30
/// bytes each) of the interpolator array at +0x34.
pub fn get_interpolator(e: &mut Engine, this: Ptr, index: u16) -> Ptr {
    let interpolators = e.mem.u32(this.addr().wrapping_add(INTERPOLATORS));
    Ptr::new(interpolator_at(interpolators, index))
}

// Typed from 00a2fa50
/// `NiMultiTargetTransformController::CreateBlendInterpolator`: the same element address as
/// [`get_interpolator`]; the four words after the index are never read (`RET 0x14`).
pub fn create_blend_interpolator(
    e: &mut Engine,
    this: Ptr,
    index: u16,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
) -> Ptr {
    let interpolators = e.mem.u32(this.addr().wrapping_add(INTERPOLATORS));
    Ptr::new(interpolator_at(interpolators, index))
}

// Typed from 00a2fa70
/// `NiMultiTargetTransformController::GuaranteeTimeRange`: both times (each through `FLD`/`FSTP`,
/// so a signalling NaN goes on quieted) passed to `GuaranteeTimeRange` (slot +0xc4) of every blend
/// interpolator, the count read again after each.
pub fn guarantee_time_range(e: &mut Engine, this: Ptr, start: f32, end: f32) {
    let object = this.addr();
    let mut index = 0u16;
    while index < e.mem.u16(object.wrapping_add(COUNT)) {
        let interpolators = e.mem.u32(object.wrapping_add(INTERPOLATORS));
        e.vcall(
            interpolator_at(interpolators, index),
            SLOT_GUARANTEE_TIME_RANGE,
            &args![x87_quiet(start), x87_quiet(end)],
        );
        index = index.wrapping_add(1);
    }
}

// Typed from 00a2fae0
/// `NiMultiTargetTransformController::IsEqual`: false unless the time-controller comparison
/// (`00c283f0`) holds and the counts are equal; then for each index the two targets must be both
/// null or both set, and for two set ones the other's `IsEqual` (slot +0x5c) must answer true for
/// this one's. The count is read again after each index.
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !e.call(TIME_CONTROLLER_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    let object = this.addr();
    let count = e.mem.u16(object.wrapping_add(COUNT));
    if e.mem.u16(other.addr().wrapping_add(COUNT)) != count {
        return false;
    }
    let mut index = 0u16;
    if 0 < count {
        loop {
            let offset = u32::from(index).wrapping_mul(4);
            let ours = e.mem.u32(object.wrapping_add(TARGETS));
            let target = e.mem.u32(ours.wrapping_add(offset));
            let theirs = e.mem.u32(other.addr().wrapping_add(TARGETS));
            let other_target = e.mem.u32(theirs.wrapping_add(offset));
            if target == 0 {
                if other_target != 0 {
                    return false;
                }
            } else {
                if other_target == 0 {
                    return false;
                }
                if !e.vcall(other_target, SLOT_IS_EQUAL, &args![target]).bool() {
                    return false;
                }
            }
            index = index.wrapping_add(1);
            if index >= e.mem.u16(object.wrapping_add(COUNT)) {
                break;
            }
        }
    }
    true
}

// Typed from 00a2fb70
/// `NiMultiTargetTransformController::~NiMultiTargetTransformController` (body): stores the
/// class vtable, then deletes the interpolator array (its first element's vector deleting
/// destructor, slot 0 with flags 3, when its count word is not 0, else the block goes back to the
/// memory manager), frees the target table and runs the `NiTimeController` destructor body.
pub fn destructor(e: &mut Engine, this: Ptr) {
    let object = this.addr();
    let interpolators = e.mem.u32(object.wrapping_add(INTERPOLATORS));
    e.mem.set_u32(object, VTABLE);
    if interpolators != 0 {
        if e.mem.u32(interpolators.wrapping_sub(4)) != 0 {
            e.vcall(interpolators, 0, &args![3u32]);
        } else {
            e.call(
                MEMORY_DEALLOCATE,
                &args![MEMORY_MANAGER, interpolators.wrapping_sub(4)],
            );
        }
    }
    let targets = e.mem.u32(object.wrapping_add(TARGETS));
    e.call(TABLE_FREE, &args![targets]);
    e.call(TIME_CONTROLLER_DESTRUCT, &args![object]);
}

// Typed from 00a2fd40
/// `NiMultiTargetTransformController::GetInterpolatorID`: the name handle (+8) of target number
/// `index`.
pub fn get_interpolator_id(e: &mut Engine, this: Ptr, index: u16) -> u32 {
    let targets = e.mem.u32(this.addr().wrapping_add(TARGETS));
    let target = e
        .mem
        .u32(targets.wrapping_add(u32::from(index).wrapping_mul(4)));
    e.mem.u32(target.wrapping_add(NAME))
}

// Typed from 00a2fd60
/// `NiMultiTargetTransformController::GetInterpolatorIndex`: the index of the first non-null
/// target whose name (the string pointer at +8) equals the string `name`; the "no index" word
/// (read from `01096320`) when `name` is null or none matches. The count and table are read once.
pub fn get_interpolator_index(e: &mut Engine, this: Ptr, name: Ptr) -> u16 {
    if name.is_null() {
        return e.global::<u16>(INVALID_INDEX);
    }
    let object = this.addr();
    let count = e.mem.u16(object.wrapping_add(COUNT));
    let mut index = 0u16;
    if 0 < count {
        let targets = e.mem.u32(object.wrapping_add(TARGETS));
        loop {
            let target = e
                .mem
                .u32(targets.wrapping_add(u32::from(index).wrapping_mul(4)));
            if target != 0 {
                let target_name = e.mem.u32(target.wrapping_add(NAME));
                if same_text(e, target_name, name.addr()) {
                    return index;
                }
            }
            index = index.wrapping_add(1);
            if index >= count {
                break;
            }
        }
    }
    e.global::<u16>(INVALID_INDEX)
}

// Typed from 00a2fde0
/// `NiMultiTargetTransformController::ResetTimeExtrema`: unless bit 5 of the flags byte is set,
/// resets the key-time range (+0x14, +0x18) to `FLT_MAX` and `-FLT_MAX`, widens it with each
/// interpolator's active time range (slot +0xc0, `(&low, &high)`, both started at `FLT_MAX` and
/// `-FLT_MAX`), and when the range is still `FLT_MAX` and `-FLT_MAX` runs
/// `NiInterpController::ResetTimeExtrema` on the controller. Every float goes through the x87.
pub fn reset_time_extrema(e: &mut Engine, this: Ptr) {
    let object = this.addr();
    if (e.mem.u8(object.wrapping_add(FLAGS)) >> 5) & 1 != 0 {
        return;
    }
    let low_start = x87_quiet_bits(e.mem.u32(FLT_MAX_FLOAT));
    e.mem.set_u32(object.wrapping_add(LOW_KEY_TIME), low_start);
    let high_start = x87_quiet_bits(e.mem.u32(NEGATIVE_FLT_MAX_FLOAT));
    e.mem
        .set_u32(object.wrapping_add(HIGH_KEY_TIME), high_start);
    let mut index = 0u16;
    if 0 < e.mem.u16(object.wrapping_add(COUNT)) {
        e.with_stack(8, |e, range| {
            let low = range.addr();
            let high = range.addr().wrapping_add(4);
            loop {
                let negative_max = x87_quiet_bits(e.mem.u32(NEGATIVE_FLT_MAX_FLOAT));
                e.mem.set_u32(high, negative_max);
                let positive_max = x87_quiet_bits(e.mem.u32(FLT_MAX_FLOAT));
                e.mem.set_u32(low, positive_max);
                let interpolators = e.mem.u32(object.wrapping_add(INTERPOLATORS));
                e.vcall(
                    interpolator_at(interpolators, index),
                    SLOT_GET_ACTIVE_TIME_RANGE,
                    &args![low, high],
                );
                let new_low = x87_load32(e.mem.u32(low));
                let old_low = x87_load32(e.mem.u32(object.wrapping_add(LOW_KEY_TIME)));
                if new_low < old_low {
                    let bits = x87_quiet_bits(e.mem.u32(low));
                    e.mem.set_u32(object.wrapping_add(LOW_KEY_TIME), bits);
                }
                let new_high = x87_load32(e.mem.u32(high));
                let old_high = x87_load32(e.mem.u32(object.wrapping_add(HIGH_KEY_TIME)));
                if old_high < new_high {
                    let bits = x87_quiet_bits(e.mem.u32(high));
                    e.mem.set_u32(object.wrapping_add(HIGH_KEY_TIME), bits);
                }
                index = index.wrapping_add(1);
                if index >= e.mem.u16(object.wrapping_add(COUNT)) {
                    break;
                }
            }
        });
    }
    let low_key = x87_load32(e.mem.u32(object.wrapping_add(LOW_KEY_TIME)));
    if low_key == e.global::<f64>(FLT_MAX_DOUBLE) {
        let high_key = x87_load32(e.mem.u32(object.wrapping_add(HIGH_KEY_TIME)));
        if high_key == e.global::<f64>(NEGATIVE_FLT_MAX_DOUBLE) {
            e.call(INTERP_CONTROLLER_RESET_TIME_EXTREMA, &args![this]);
        }
    }
}

// Typed from 00a2feb0
/// Unnamed in the engine map (`thiscall`, `RET 4`): stores the interpolator count at +0x3c; when
/// it is not 0, makes the array of that many blend interpolators (+0x34, each counted once), and
/// the zeroed target table (+0x38, `count * 4` bytes).
pub fn create_arrays(e: &mut Engine, this: Ptr, count: u16) {
    let object = this.addr();
    e.mem.set_u16(object.wrapping_add(COUNT), count);
    if count == 0 {
        return;
    }
    let count = u32::from(count);
    let interpolators = new_blend_interpolators(e, count);
    e.mem
        .set_u32(object.wrapping_add(INTERPOLATORS), interpolators);
    let mut offset = 0u32;
    let mut remaining = count;
    loop {
        let interpolators = e.mem.u32(object.wrapping_add(INTERPOLATORS));
        e.call(
            INTERLOCKED_INCREMENT,
            &args![offset.wrapping_add(interpolators).wrapping_add(4)],
        );
        offset = offset.wrapping_add(INTERPOLATOR_SIZE);
        remaining = remaining.wrapping_sub(1);
        if remaining == 0 {
            break;
        }
    }
    let targets = e.call(TABLE_ALLOCATE, &args![count * 4]).u32();
    e.mem.set_u32(object.wrapping_add(TARGETS), targets);
    e.call(MEMSET, &args![targets, 0u32, count * 4]);
}

// Typed from 00a2ff70
/// `NiBlendTransformInterpolator::_vector_deleting_destructor_`: with bit 1 of `flags` set,
/// `this` is the first element of an array whose count is the word before it: each element is
/// destroyed from the last to the first, the block (`this - 4`) is deleted (0x30-byte elements)
/// when bit 0 is set, and the block's address is answered. Without bit 1, the one object is
/// destroyed and, with bit 0, deleted; answers `this`.
pub fn blend_vector_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    if flags & 2 != 0 {
        let block = this.addr().wrapping_sub(4);
        let count = e.mem.u32(block);
        let mut element = this
            .addr()
            .wrapping_add(count.wrapping_mul(INTERPOLATOR_SIZE));
        let mut remaining = count.wrapping_sub(1);
        // The exe's loop takes the count as a signed index: it runs while it is not negative.
        while remaining < 0x8000_0000 {
            element = element.wrapping_sub(INTERPOLATOR_SIZE);
            typed_call!(
                FAMILY,
                0x00a3_7170,
                blend_interp::destruct(e, Ptr::new(element))
            );
            remaining = remaining.wrapping_sub(1);
        }
        if flags & 1 != 0 {
            typed_call!(
                crate::crt::FAMILY,
                0x00aa_1490,
                crate::crt::ni_file::free(e, block); words block, INTERPOLATOR_SIZE);
        }
        Ptr::new(block)
    } else {
        typed_call!(
            FAMILY,
            0x00a3_7170,
            blend_interp::destruct(e, Ptr::new(this.addr()))
        );
        if flags & 1 != 0 {
            typed_call!(
                crate::crt::FAMILY,
                0x00aa_1460,
                crate::crt::ni_file::free_sized(e, this.addr(), INTERPOLATOR_SIZE)
            );
        }
        this
    }
}

// Typed from 00a2ffe0
/// `NiMultiTargetTransformController::CreatePoseInterpolator`: takes target number `index`, makes
/// a quaternion from its local rotation matrix (`00a6df40`) and a `NiQuatTransform` of its local
/// translation, that quaternion and its local scale (through the x87). Allocates 0x48 bytes and,
/// when that gives memory, constructs an `NiTransformInterpolator` in it (the transform passed by
/// value as 8 words) and answers it; otherwise answers 0.
pub fn create_pose_interpolator(e: &mut Engine, this: Ptr, index: u16) -> Ptr {
    let targets = e.mem.u32(this.addr().wrapping_add(TARGETS));
    let target = e
        .mem
        .u32(targets.wrapping_add(u32::from(index).wrapping_mul(4)));
    let rotation = e.with_stack(0x10, |e, quaternion| {
        e.call(
            QUATERNION_FROM_ROTATION,
            &args![quaternion, target.wrapping_add(AV_LOCAL_ROTATE)],
        );
        [
            e.mem.u32(quaternion.addr()),
            e.mem.u32(quaternion.addr().wrapping_add(4)),
            e.mem.u32(quaternion.addr().wrapping_add(8)),
            e.mem.u32(quaternion.addr().wrapping_add(12)),
        ]
    });
    let translation = [
        e.mem.u32(target.wrapping_add(AV_LOCAL_TRANSLATE)),
        e.mem
            .u32(target.wrapping_add(AV_LOCAL_TRANSLATE).wrapping_add(4)),
        e.mem
            .u32(target.wrapping_add(AV_LOCAL_TRANSLATE).wrapping_add(8)),
    ];
    let scale = x87_quiet_bits(e.mem.u32(target.wrapping_add(AV_LOCAL_SCALE)));
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, TRANSFORM_INTERPOLATOR_SIZE)
    );
    if object == 0 {
        return Ptr::NULL;
    }
    e.call(
        TRANSFORM_INTERPOLATOR_CONSTRUCT,
        &args![
            object,
            translation[0],
            translation[1],
            translation[2],
            rotation[0],
            rotation[1],
            rotation[2],
            rotation[3],
            scale
        ],
    )
    .ptr()
}

// Typed from 00a30070
/// Unnamed in the engine map (`thiscall`, `RET 8`): the controller's member copy for a clone,
/// `this` being the source: the `NiTimeController` copy, the destination's interpolator array
/// made for the source's count, then each source interpolator copied into the destination's.
pub fn copy_members(e: &mut Engine, this: Ptr, destination: Ptr, process: Ptr) {
    e.call(
        TIME_CONTROLLER_COPY_MEMBERS,
        &args![this, destination, process],
    );
    let count = e.mem.u16(this.addr().wrapping_add(COUNT));
    typed_call!(FAMILY, 0x00a2_feb0, create_arrays(e, destination, count));
    let mut index = 0u16;
    if 0 < e.mem.u16(this.addr().wrapping_add(COUNT)) {
        loop {
            let destination_interpolators =
                e.mem.u32(destination.addr().wrapping_add(INTERPOLATORS));
            let source_interpolators = e.mem.u32(this.addr().wrapping_add(INTERPOLATORS));
            e.call(
                BLEND_INTERPOLATOR_COPY_MEMBERS,
                &args![
                    interpolator_at(source_interpolators, index),
                    interpolator_at(destination_interpolators, index),
                    process
                ],
            );
            index = index.wrapping_add(1);
            if index >= e.mem.u16(this.addr().wrapping_add(COUNT)) {
                break;
            }
        }
    }
}

// Typed from 00a300d0
/// `NiMultiTargetTransformController::ProcessClone`: runs `NiTimeController::ProcessClone`,
/// looks this controller up in the cloning process's map (the first word of `process`) to find
/// its clone, and for each interpolator runs the interpolator's `ProcessClone` (slot +0x68); when
/// its target is set, the target's clone from the same map (or 0 when not found) is stored at the
/// same index of the clone's target table. The lookup's result word is kept between targets.
pub fn process_clone(e: &mut Engine, this: Ptr, process: Ptr) {
    e.call(TIME_CONTROLLER_PROCESS_CLONE, &args![this, process]);
    e.with_stack(4, |e, found| {
        let map = e.mem.u32(process.addr());
        e.call(CLONE_MAP_GET_AT, &args![map, this, found]);
        let clone = e.mem.u32(found.addr());
        let mut index = 0u16;
        if 0 < e.mem.u16(this.addr().wrapping_add(COUNT)) {
            loop {
                let interpolators = e.mem.u32(this.addr().wrapping_add(INTERPOLATORS));
                e.vcall(
                    interpolator_at(interpolators, index),
                    SLOT_PROCESS_CLONE,
                    &args![process],
                );
                let targets = e.mem.u32(this.addr().wrapping_add(TARGETS));
                let target = e
                    .mem
                    .u32(targets.wrapping_add(u32::from(index).wrapping_mul(4)));
                if target != 0 {
                    let map = e.mem.u32(process.addr());
                    let has_clone = e.call(CLONE_MAP_GET_AT, &args![map, target, found]).bool();
                    let clone_targets = e.mem.u32(clone.wrapping_add(TARGETS));
                    let value = if has_clone {
                        e.mem.u32(found.addr())
                    } else {
                        0
                    };
                    e.mem.set_u32(
                        clone_targets.wrapping_add(u32::from(index).wrapping_mul(4)),
                        value,
                    );
                }
                index = index.wrapping_add(1);
                if index >= e.mem.u16(this.addr().wrapping_add(COUNT)) {
                    break;
                }
            }
        }
    });
}

// Typed from 00a30160
/// Unnamed in the engine map (`fastcall`, no stack words): when the count and the interpolator
/// array are both set, deletes the array (its vector deleting destructor with flags 3 when the
/// count word is not 0, else the block goes back to the memory manager), makes a new array of the
/// same count (constructed elements, each counted once) and zeroes the target table, which it
/// keeps.
pub fn rebuild_interpolators(e: &mut Engine, this: Ptr) {
    let object = this.addr();
    if e.mem.u16(object.wrapping_add(COUNT)) == 0 {
        return;
    }
    let interpolators = e.mem.u32(object.wrapping_add(INTERPOLATORS));
    if interpolators == 0 {
        return;
    }
    if e.mem.u32(interpolators.wrapping_sub(4)) == 0 {
        e.call(
            MEMORY_DEALLOCATE,
            &args![MEMORY_MANAGER, interpolators.wrapping_sub(4)],
        );
    } else {
        e.vcall(interpolators, 0, &args![3u32]);
    }
    let count = u32::from(e.mem.u16(object.wrapping_add(COUNT)));
    let new_interpolators = new_blend_interpolators(e, count);
    e.mem
        .set_u32(object.wrapping_add(INTERPOLATORS), new_interpolators);
    let mut index = 0u16;
    if 0 < e.mem.u16(object.wrapping_add(COUNT)) {
        loop {
            let interpolators = e.mem.u32(object.wrapping_add(INTERPOLATORS));
            e.call(
                INTERLOCKED_INCREMENT,
                &args![interpolator_at(interpolators, index).wrapping_add(4)],
            );
            index = index.wrapping_add(1);
            if index >= e.mem.u16(object.wrapping_add(COUNT)) {
                break;
            }
        }
    }
    let size = u32::from(e.mem.u16(object.wrapping_add(COUNT))) * 4;
    let targets = e.mem.u32(object.wrapping_add(TARGETS));
    e.call(MEMSET, &args![targets, 0u32, size]);
}

// Typed from 00a30240
/// `NiMultiTargetTransformController::GetInterpolatorIndexFx`: the index of the first non-null
/// target whose name handle (+8) equals the word `id` points to; the "no index" word when none
/// does. The count and table are read once.
pub fn get_interpolator_index_fx(e: &mut Engine, this: Ptr, id: Ptr) -> u16 {
    let object = this.addr();
    let count = e.mem.u16(object.wrapping_add(COUNT));
    let mut index = 0u16;
    if 0 < count {
        let targets = e.mem.u32(object.wrapping_add(TARGETS));
        loop {
            let target = e
                .mem
                .u32(targets.wrapping_add(u32::from(index).wrapping_mul(4)));
            if target != 0 && e.mem.u32(target.wrapping_add(NAME)) == e.mem.u32(id.addr()) {
                return index;
            }
            index = index.wrapping_add(1);
            if index >= count {
                break;
            }
        }
    }
    e.global::<u16>(INVALID_INDEX)
}

// Typed from 00a30280
/// `NiMultiTargetTransformController::_scalar_deleting_destructor_`: the destructor body, then
/// the sized delete of 0x40 bytes when bit 0 of `flags` is set. Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00a2_fb70, destructor(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), SIZE)
        );
    }
    this
}

// Typed from 00a302a0
/// `NiMultiTargetTransformController::TargetIsRequiredType`: whether the target (+0x2c) is an
/// `NiAVObject`: false for no target, else its `GetRTTI` (slot 8) chain of parent records (+4) is
/// walked for the `NiAVObject` record (`011f4280`).
pub fn target_is_required_type(e: &mut Engine, this: Ptr) -> bool {
    let target = e.mem.u32(this.addr().wrapping_add(TARGET));
    if target == 0 {
        return false;
    }
    let mut rtti = e.vcall(target, SLOT_GET_RTTI, &args![]).u32();
    while rtti != 0 {
        if rtti == NI_AV_OBJECT_RTTI {
            return true;
        }
        rtti = e.mem.u32(rtti.wrapping_add(4));
    }
    false
}

// Typed from 00a302d0
/// `NiMultiTargetTransformController::CreateClone`: allocates 0x40 bytes; when that gives memory,
/// runs the `NiInterpController` constructor, stores this class's vtable and clears the
/// interpolators, targets and count; then runs the member copy `00a30070` from this controller
/// into it (into address 0 when there was no memory) and answers the clone.
pub fn create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, SIZE)
    );
    if object == 0 {
        typed_call!(
            FAMILY,
            0x00a3_0070,
            copy_members(e, this, Ptr::NULL, process)
        );
        return Ptr::NULL;
    }
    e.call(INTERP_CONTROLLER_CONSTRUCT, &args![object]);
    e.mem.set_u32(object, VTABLE);
    e.mem.set_u32(object.wrapping_add(INTERPOLATORS), 0);
    e.mem.set_u32(object.wrapping_add(TARGETS), 0);
    e.mem.set_u16(object.wrapping_add(COUNT), 0);
    typed_call!(
        FAMILY,
        0x00a3_0070,
        copy_members(e, this, Ptr::new(object), process)
    );
    Ptr::new(object)
}

// Typed from 00a303d0
/// `NiMultiTargetTransformController::LoadBinary`: runs `NiInterpController::LoadBinary`, reads
/// the 16-bit count into +0x3c through the stream's input stream (`function(input, destination,
/// 2, &sizes, 1)` with the sizes word 2, the byte count added to the stream position), makes the
/// arrays for it and stores into each target slot the object `NiStream::ResolveLinkID` answers.
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(INTERP_CONTROLLER_LOAD_BINARY, &args![this, stream]);
    let input = e.mem.u32(stream.addr().wrapping_add(STREAM_INPUT));
    e.with_stack(4, |e, sizes| {
        e.mem.set_u32(sizes.addr(), 2);
        let function = e.mem.u32(input.wrapping_add(STREAM_READ));
        let done = e
            .call(
                function,
                &args![input, this.addr().wrapping_add(COUNT), 2u32, sizes, 1u32],
            )
            .u32();
        let position = e.mem.u32(input.wrapping_add(STREAM_POSITION));
        e.mem.set_u32(
            input.wrapping_add(STREAM_POSITION),
            position.wrapping_add(done),
        );
    });
    let count = e.mem.u16(this.addr().wrapping_add(COUNT));
    typed_call!(FAMILY, 0x00a2_feb0, create_arrays(e, this, count));
    let mut index = 0u16;
    if 0 < e.mem.u16(this.addr().wrapping_add(COUNT)) {
        loop {
            let link = e.call(STREAM_RESOLVE_LINK_ID, &args![stream]).u32();
            let targets = e.mem.u32(this.addr().wrapping_add(TARGETS));
            e.mem
                .set_u32(targets.wrapping_add(u32::from(index).wrapping_mul(4)), link);
            index = index.wrapping_add(1);
            if index >= e.mem.u16(this.addr().wrapping_add(COUNT)) {
                break;
            }
        }
    }
}

// Typed from 00a30440
/// `NiMultiTargetTransformController::SaveBinary`: runs the `NiTimeController` `SaveBinary`,
/// writes the 16-bit count through the stream's output stream (sizes word 2, the byte count added
/// to its position) and then the stream's `SaveLinkID` (slot +0x30) for each target, in order.
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(TIME_CONTROLLER_SAVE_BINARY, &args![this, stream]);
    let output = e.mem.u32(stream.addr().wrapping_add(STREAM_OUTPUT));
    e.with_stack(4, |e, sizes| {
        e.mem.set_u32(sizes.addr(), 2);
        let function = e.mem.u32(output.wrapping_add(STREAM_WRITE));
        let done = e
            .call(
                function,
                &args![output, this.addr().wrapping_add(COUNT), 2u32, sizes, 1u32],
            )
            .u32();
        let position = e.mem.u32(output.wrapping_add(STREAM_POSITION));
        e.mem.set_u32(
            output.wrapping_add(STREAM_POSITION),
            position.wrapping_add(done),
        );
    });
    let mut index = 0u16;
    if 0 < e.mem.u16(this.addr().wrapping_add(COUNT)) {
        loop {
            let targets = e.mem.u32(this.addr().wrapping_add(TARGETS));
            let target = e
                .mem
                .u32(targets.wrapping_add(u32::from(index).wrapping_mul(4)));
            e.vcall(stream.addr(), SLOT_SAVE_LINK_ID, &args![target]);
            index = index.wrapping_add(1);
            if index >= e.mem.u16(this.addr().wrapping_add(COUNT)) {
                break;
            }
        }
    }
}

// Typed from 00a304b0
/// `NiMultiTargetTransformController::GetViewerStrings`: runs
/// `NiInterpController::GetViewerStrings` on `strings`, then appends the class name (the first
/// word of the `NiRTTI` record at `011f36bc`) and `"m_usNumInterps"` with the 16-bit count, each
/// through the array's growth when it is full.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(INTERP_CONTROLLER_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.mem.u32(RTTI);
    let text = e.call(GET_VIEWER_STRING, &args![class_name]).u32();
    append_viewer_string(e, strings.addr(), text);
    let count = u32::from(e.mem.u16(this.addr().wrapping_add(COUNT)));
    let text = e
        .call(GET_VIEWER_STRING_OV6, &args![TEXT_NUM_INTERPS, count])
        .u32();
    append_viewer_string(e, strings.addr(), text);
}

// The update (00a2fbe0) and GetRTTI (00a2fbd0) of this class live in `controllers`.
