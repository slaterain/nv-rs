//! The quaternion blend interpolator (`NiBlendQuaternionInterpolator`): a quaternion from one
//! interpolator or a weighted blend of several, its factory and clone, the single-value store, the
//! blend, the update, and the binary and viewer-string methods. The blend's float maths is the
//! exe's x87 arithmetic, in its order, through [`engine_core::x87`].
//!
//! Fields as the code reads them (Xbox PDB): `NiBlendInterpolator`'s last time (+8), flags (+0xc,
//! bit 0 manager controlled), array size (+0xd), interpolator count (+0xe), items (+0x14, 0x18
//! bytes each: interpolator +0, normalized weight +8, update time +0x14), single interpolator
//! (+0x18) and single time (+0x20); `NiBlendQuaternionInterpolator`'s quaternion value (+0x30,
//! four floats).

use super::blend;
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_add, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine};

/// The class's vtable and object size.
const VTABLE: u32 = 0x0109_a3ac;
const OBJECT_SIZE: u32 = 0x40;
/// The default quaternion (four words at `011f4208`) and `NiInterpolator::INVALID_FLOAT`.
const DEFAULT_QUATERNION: u32 = 0x011f_4208;
const INVALID_FLOAT: u32 = 0x0109_696c;
/// The class's `NiRTTI` record and the name `"m_kQuaternionValue"`.
const RTTI: u32 = 0x011f_4064;
const NAME_QUATERNION_VALUE: u32 = 0x0109_8800;
/// `NiBlendInterpolator`'s fields.
const LAST_TIME: u32 = 0x8;
const FLAGS: u32 = 0xc;
const MANAGER_CONTROLLED: u8 = 1;
const ARRAY_SIZE: u32 = 0xd;
const INTERP_COUNT: u32 = 0xe;
const INTERP_ARRAY: u32 = 0x14;
const SINGLE_INTERPOLATOR: u32 = 0x18;
const SINGLE_TIME: u32 = 0x20;
const ITEM_SIZE: u32 = 0x18;
const ITEM_NORMALIZED_WEIGHT: u32 = 0x8;
const ITEM_UPDATE_TIME: u32 = 0x14;
/// `NiBlendQuaternionInterpolator`'s quaternion value.
const QUATERNION_VALUE: u32 = 0x30;
/// An interpolator's `IsQuaternionValueSupported` (vtable +0xac) and quaternion `Update` (+0x98,
/// `(time, target, &quaternion)`).
const SLOT_IS_QUATERNION_VALUE_SUPPORTED: u32 = 0xac;
const SLOT_UPDATE_QUATERNION: u32 = 0x98;

/// Copies four words.
fn copy_quaternion(e: &mut Engine, to: u32, from: u32) {
    for i in 0..4 {
        let word = e.mem.u32(from.wrapping_add(4 * i));
        e.mem.set_u32(to.wrapping_add(4 * i), word);
    }
}

/// Appends `text` to a viewer-string array as the exe's inlined `Add` does: when the 16-bit size
/// (+0xa) has reached the capacity (+0x8) the array grows to the step (+0xe) plus the size
/// (`0096ad30`), then the string is stored at the old size (`0096ae90`) through a stack slot
/// holding it.
fn push_viewer_string(e: &mut Engine, strings: Ptr, text: u32) {
    let size = u32::from(e.mem.u16(strings.addr().wrapping_add(0xa)));
    if size >= u32::from(e.mem.u16(strings.addr().wrapping_add(8))) {
        let step = u32::from(e.mem.u16(strings.addr().wrapping_add(0xe)));
        e.call(0x0096_ad30, &args![strings, step + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(0x0096_ae90, &args![strings, size, slot]);
    });
}

/// The construction both the factory and the clone inline: the `NiBlendInterpolator` constructor
/// (`00a36890`), the class's vtable and the default quaternion (copied as words).
fn construct_in(e: &mut Engine, object: u32) {
    e.call(0x00a3_6890, &args![object]);
    e.mem.set_u32(object, VTABLE);
    copy_quaternion(e, object.wrapping_add(QUATERNION_VALUE), DEFAULT_QUATERNION);
}

// Typed from 00a55450
/// `NiBlendQuaternionInterpolator::InterpolatorIsCorrectType` (Xbox PDB; `thiscall`, one word: the
/// interpolator): the interpolator's `IsQuaternionValueSupported` (vtable +0xac). `this` is not
/// read.
pub fn interpolator_is_correct_type(e: &mut Engine, _this: Ptr, interpolator: u32) -> bool {
    e.vcall(interpolator, SLOT_IS_QUATERNION_VALUE_SUPPORTED, &args![])
        .bool()
}

// Typed from 00a55470
/// The class's `CreateObject` (registered for `"NiBlendQuaternionInterpolator"` by `00a2d8a0`;
/// Ghidra has no function here and the engine map no name): a 0x40-byte block from the allocator
/// (`00aa13e0`) constructed as [`construct_in`] does (the base constructor, the vtable, the default
/// quaternion), or null when the allocation fails.
pub fn create(e: &mut Engine) -> Ptr {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, OBJECT_SIZE)
    );
    if object == 0 {
        return Ptr::NULL;
    }
    construct_in(e, object);
    Ptr::new(object)
}

// Typed from 00a554c0
/// `NiBlendQuaternionInterpolator::LoadBinary` (Xbox PDB; `thiscall`, one word: the stream):
/// `NiBlendInterpolator::LoadBinary` (`00a37980`), then the quaternion value's four floats
/// (`00a69800`).
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(0x00a3_7980, &args![this, stream]);
    e.call(
        0x00a6_9800,
        &args![this.addr().wrapping_add(QUATERNION_VALUE), stream],
    );
}

// Typed from 00a554e0
/// `NiBlendQuaternionInterpolator::SaveBinary` (Xbox PDB; `thiscall`, one word: the stream):
/// `NiBlendInterpolator::SaveBinary` (`00a37ec0`), then `NiQuaternion::SaveBinary`
/// (`00a6e4a0`) on the quaternion value.
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(0x00a3_7ec0, &args![this, stream]);
    e.call(
        0x00a6_e4a0,
        &args![this.addr().wrapping_add(QUATERNION_VALUE), stream],
    );
}

// Typed from 00a55510
/// `NiBlendQuaternionInterpolator::CreateClone` (Xbox PDB; `thiscall`, one word: the cloning
/// process): a new object as [`create`] builds it (null when the allocation fails),
/// `NiBlendInterpolator::CopyMembers` (`00a37510`) into it and the quaternion value copied as
/// words (into address 0x30 when the allocation failed, as the exe does). Answers the new object.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: u32) -> Ptr {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, OBJECT_SIZE)
    );
    if object != 0 {
        construct_in(e, object);
    }
    e.call(0x00a3_7510, &args![this, object, cloning]);
    copy_quaternion(
        e,
        object.wrapping_add(QUATERNION_VALUE),
        this.addr().wrapping_add(QUATERNION_VALUE),
    );
    Ptr::new(object)
}

// Typed from 00a55590
/// `NiBlendQuaternionInterpolator::IsEqual` (Xbox PDB; `thiscall`, one word: the other object):
/// `NiBlendInterpolator::IsEqual` (`00a36fd0`) and the same quaternion value (`0064a290`
/// answering false when any of the four floats differs).
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !e.call(0x00a3_6fd0, &args![this, other]).bool() {
        return false;
    }
    !e.call(
        0x0064_a290,
        &args![
            this.addr().wrapping_add(QUATERNION_VALUE),
            other.addr().wrapping_add(QUATERNION_VALUE)
        ],
    )
    .bool()
}

// Typed from 00a555c0
/// `NiBlendQuaternionInterpolator::StoreSingleValue` (Xbox PDB; `thiscall (time, target, &value)`,
/// `value` a `NiQuaternion*`): the single interpolator's quaternion at `time` (the single time,
/// through the x87, when manager controlled). At the invalid time (`FUCOMPP` equal), or when its
/// `Update` (vtable +0x98, into the quaternion value) gives nothing, `value` becomes the default
/// quaternion, the quaternion value is copied from it and the answer is false; otherwise the
/// quaternion value is copied out and the answer is true.
pub fn store_single_value(e: &mut Engine, this: Ptr, time: f32, target: u32, value: Ptr) -> bool {
    let object = this.addr();
    let quaternion = object.wrapping_add(QUATERNION_VALUE);
    let mut time_bits = time.to_bits();
    if e.mem.u8(object.wrapping_add(FLAGS)) & MANAGER_CONTROLLED != 0 {
        time_bits = x87_quiet_bits(e.mem.u32(object.wrapping_add(SINGLE_TIME)));
    }
    let time = x87_load32(time_bits);
    let invalid = x87_load32(e.mem.u32(INVALID_FLOAT));
    if invalid == time {
        copy_quaternion(e, value.addr(), DEFAULT_QUATERNION);
        copy_quaternion(e, quaternion, value.addr());
        return false;
    }
    let single = e.mem.u32(object.wrapping_add(SINGLE_INTERPOLATOR));
    let updated = e
        .vcall(
            single,
            SLOT_UPDATE_QUATERNION,
            &args![x87_store32(time), target, quaternion],
        )
        .bool();
    if !updated {
        copy_quaternion(e, value.addr(), DEFAULT_QUATERNION);
        copy_quaternion(e, quaternion, value.addr());
        return false;
    }
    copy_quaternion(e, value.addr(), quaternion);
    true
}

// Typed from 00a556b0
/// `NiBlendQuaternionInterpolator::BlendValues` (Xbox PDB; `thiscall (time, target, &value)`): the
/// quaternion value and a weight sum start at 0. For each array item (`m_ucArraySize` items,
/// re-read each round) with an interpolator and a normalized weight above 0 (and not equal to 0),
/// at its time (the item's update time when manager controlled) unless that is the invalid time:
/// its `Update` (vtable +0x98) into a stack quaternion; when it gives a value, the quaternion is
/// negated (`00a6dbd0`) if the sum is above 0 and its dot product with the value (x87, stored as a
/// `float`) is below 0, scaled by the item's weight (`00a39120`); the value becomes the value
/// scaled by the sum plus that quaternion (x87 adds, component by component), normalized
/// (`00a38560`), and the weight joins the sum. When any item gave a value it is copied out and the
/// answer is true; otherwise the quaternion value (and `value`) become the default quaternion and
/// the answer is false.
pub fn blend_values(e: &mut Engine, this: Ptr, time: f32, target: u32, value: Ptr) -> bool {
    let object = this.addr();
    let quaternion = object.wrapping_add(QUATERNION_VALUE);
    // `FLDZ`, `FST` into the four floats and the weight sum.
    let zero = x87_store32(0.0);
    for i in 0..4 {
        e.mem.set_u32(quaternion.wrapping_add(4 * i), zero);
    }
    let mut sum = zero;
    let mut blended = false;
    if e.mem.u8(object.wrapping_add(ARRAY_SIZE)) != 0 {
        // The frame: the update's quaternion +0, the negation's result +0x10,
        // the two products' results +0x20 and +0x30.
        e.with_stack(0x40, |e, frame| {
            let local = frame.addr();
            let negated = local.wrapping_add(0x10);
            let scaled = local.wrapping_add(0x20);
            let scaled_value = local.wrapping_add(0x30);
            let mut index = 0u8;
            loop {
                let offset = u32::from(index) * ITEM_SIZE;
                let item = e
                    .mem
                    .u32(object.wrapping_add(INTERP_ARRAY))
                    .wrapping_add(offset);
                let interpolator = e.mem.u32(item);
                let weight = x87_m32(e.mem.u32(item.wrapping_add(ITEM_NORMALIZED_WEIGHT)));
                // `FCOM` (0 against the weight), `TEST AH,5` / `JP`: only a weight above 0 goes
                // on; `FCOM`, `TEST AH,0x44` / `JNP`: an equal one stops.
                if interpolator != 0 && 0.0 < weight && 0.0 != weight {
                    let mut item_time = x87_quiet_bits(time.to_bits());
                    if e.mem.u8(object.wrapping_add(FLAGS)) & MANAGER_CONTROLLED != 0 {
                        item_time = x87_quiet_bits(e.mem.u32(item.wrapping_add(ITEM_UPDATE_TIME)));
                    }
                    let item_time = x87_load32(item_time);
                    let invalid = x87_load32(e.mem.u32(INVALID_FLOAT));
                    if invalid != item_time
                        && e.vcall(
                            interpolator,
                            SLOT_UPDATE_QUATERNION,
                            &args![x87_store32(item_time), target, local],
                        )
                        .bool()
                    {
                        if 0.0 < x87_m32(sum) {
                            let y = x87_mul(
                                x87_load32(e.mem.u32(quaternion.wrapping_add(4))),
                                x87_m32(e.mem.u32(local.wrapping_add(4))),
                            );
                            let x = x87_mul(
                                x87_load32(e.mem.u32(quaternion)),
                                x87_m32(e.mem.u32(local)),
                            );
                            let dot = x87_add(y, x);
                            let z = x87_mul(
                                x87_load32(e.mem.u32(quaternion.wrapping_add(8))),
                                x87_m32(e.mem.u32(local.wrapping_add(8))),
                            );
                            let dot = x87_add(dot, z);
                            let w = x87_mul(
                                x87_load32(e.mem.u32(quaternion.wrapping_add(0xc))),
                                x87_m32(e.mem.u32(local.wrapping_add(0xc))),
                            );
                            let dot = x87_store32(x87_add(dot, w));
                            // `FCOMP` (0 against the dot), `TEST AH,0x41` / `JNZ`: only a dot
                            // below 0 negates.
                            if x87_m32(dot) < 0.0 {
                                let result = e.call(0x00a6_dbd0, &args![local, negated]).u32();
                                copy_quaternion(e, local, result);
                            }
                        }
                        let item = e
                            .mem
                            .u32(object.wrapping_add(INTERP_ARRAY))
                            .wrapping_add(offset);
                        let weight =
                            x87_quiet_bits(e.mem.u32(item.wrapping_add(ITEM_NORMALIZED_WEIGHT)));
                        let result = e.call(0x00a3_9120, &args![local, scaled, weight]).u32();
                        copy_quaternion(e, local, result);
                        let result = e
                            .call(
                                0x00a3_9120,
                                &args![quaternion, scaled_value, x87_quiet_bits(sum)],
                            )
                            .u32();
                        copy_quaternion(e, quaternion, result);
                        let w = x87_quiet_bits(e.mem.u32(quaternion.wrapping_add(0xc)));
                        let z = x87_quiet_bits(e.mem.u32(quaternion.wrapping_add(8)));
                        let y = x87_quiet_bits(e.mem.u32(quaternion.wrapping_add(4)));
                        let x =
                            x87_add(x87_load32(e.mem.u32(local)), x87_m32(e.mem.u32(quaternion)));
                        e.mem.set_u32(quaternion, x87_store32(x));
                        for (i, part) in [(1u32, y), (2, z), (3, w)] {
                            let sum_part = x87_add(
                                x87_load32(e.mem.u32(local.wrapping_add(4 * i))),
                                x87_m32(part),
                            );
                            e.mem
                                .set_u32(quaternion.wrapping_add(4 * i), x87_store32(sum_part));
                        }
                        typed_call!(
                            FAMILY,
                            0x00a3_8560,
                            blend::normalize(e, Ptr::new(quaternion))
                        );
                        let item = e
                            .mem
                            .u32(object.wrapping_add(INTERP_ARRAY))
                            .wrapping_add(offset);
                        let weight = e.mem.u32(item.wrapping_add(ITEM_NORMALIZED_WEIGHT));
                        blended = true;
                        sum = x87_store32(x87_add(x87_load32(weight), x87_m32(sum)));
                    }
                }
                index = index.wrapping_add(1);
                if index >= e.mem.u8(object.wrapping_add(ARRAY_SIZE)) {
                    break;
                }
            }
        });
        if blended {
            copy_quaternion(e, value.addr(), quaternion);
            return true;
        }
    }
    copy_quaternion(e, quaternion, DEFAULT_QUATERNION);
    copy_quaternion(e, value.addr(), quaternion);
    false
}

// Typed from 00a55920
/// `NiBlendQuaternionInterpolator::Update` (Xbox PDB; `thiscall (time, target, &value)`): with one
/// interpolator [`store_single_value`], with several `NiBlendInterpolator::ComputeNormalizedWeights`
/// (`00a37260`, by address: a built-in may replace it) then [`blend_values`], with none false. The
/// time (through the x87) becomes the last time in every case; the answer is the called function's.
pub fn update(e: &mut Engine, this: Ptr, time: f32, target: u32, value: Ptr) -> bool {
    let object = this.addr();
    let count = e.mem.u8(object.wrapping_add(INTERP_COUNT));
    let time_bits = x87_quiet_bits(time.to_bits());
    let quiet = f32::from_bits(time_bits);
    let answer = if count == 1 {
        typed_call!(
            FAMILY,
            0x00a5_55c0,
            store_single_value(e, this, quiet, target, value)
        )
    } else if count != 0 {
        e.call(0x00a3_7260, &args![this]);
        typed_call!(
            FAMILY,
            0x00a5_56b0,
            blend_values(e, this, quiet, target, value)
        )
    } else {
        false
    };
    e.mem.set_u32(object.wrapping_add(LAST_TIME), time_bits);
    answer
}

// Typed from 00a55980
/// `NiBlendQuaternionInterpolator::GetViewerStrings` (Xbox PDB; `thiscall`, one word: the strings
/// array): `NiBlendInterpolator::GetViewerStrings` (`00a38080`), then the class name (the first
/// word of the `NiRTTI` record) and the quaternion value's string (`NiQuaternion::GetViewerString`
/// with `"m_kQuaternionValue"`), each appended.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(0x00a3_8080, &args![this, strings]);
    let class_name: u32 = e.global(RTTI);
    let text = e.call(0x00a7_d330, &args![class_name]).u32();
    push_viewer_string(e, strings, text);
    let text = e
        .call(
            0x00a6_e190,
            &args![
                this.addr().wrapping_add(QUATERNION_VALUE),
                NAME_QUATERNION_VALUE
            ],
        )
        .u32();
    push_viewer_string(e, strings, text);
}
