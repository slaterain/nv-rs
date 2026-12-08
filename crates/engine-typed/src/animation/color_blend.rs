//! The color blend interpolator (the Xbox PDB's `NiBlendColorInterpolator` source unit): a color
//! from one interpolator or a weighted blend of several, its constructor and factory, the
//! single-value store, the blend, the update, and the binary and viewer-string methods. The blend's
//! float maths is the exe's x87 arithmetic, in its order, through [`engine_core::x87`].
//!
//! Fields as the code reads them (Xbox PDB): `NiBlendInterpolator`'s last time (+8), flags (+0xc,
//! bit 0 manager controlled), array size (+0xd), interpolator count (+0xe), items (+0x14, 0x18
//! bytes each: interpolator +0, normalized weight +8, update time +0x14), single interpolator
//! (+0x18) and single time (+0x20); `NiBlendColorInterpolator`'s color (+0x30, four floats) and
//! valid flag (+0x40).

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// `NiBlendColorInterpolator`'s vtable and size.
const VTABLE: u32 = 0x0109_a58c;
const OBJECT_SIZE: u32 = 0x44;
/// The class's fields.
const COLOR_VALUE: u32 = 0x30;
const VALID_VALUE: u32 = 0x40;
/// `NiBlendInterpolator`'s fields.
const LAST_TIME: u32 = 0x8;
const FLAGS: u32 = 0xc;
const ARRAY_SIZE: u32 = 0xd;
const INTERP_COUNT: u32 = 0xe;
const INTERP_ARRAY: u32 = 0x14;
const SINGLE_INTERPOLATOR: u32 = 0x18;
const SINGLE_TIME: u32 = 0x20;
const ITEM_SIZE: u32 = 0x18;
const ITEM_NORMALIZED_WEIGHT: u32 = 0x8;
const ITEM_UPDATE_TIME: u32 = 0x14;
/// The "no color" value and `NiInterpolator::INVALID_FLOAT`: read where they are.
const INVALID_COLOR: u32 = 0x011a_9430;
const INVALID_TIME: u32 = 0x0109_696c;
/// `NiBlendColorInterpolator::ms_RTTI` and the name `"m_kColorValue"`.
const RTTI: u32 = 0x011f_4074;
const COLOR_VALUE_NAME: u32 = 0x0109_6f1c;
/// An interpolator's `IsColorAValueSupported` (vtable +0xb4) and color `Update` (+0x90,
/// `(time, target, &color)`).
const SLOT_IS_COLOR_VALUE_SUPPORTED: u32 = 0xb4;
const SLOT_UPDATE_COLOR: u32 = 0x90;
/// `NiBlendInterpolator::ComputeNormalizedWeights` (`00a37260`): kNVSE hooks it, so by address.
const COMPUTE_NORMALIZED_WEIGHTS: u32 = 0x00a3_7260;

/// Copies the four words of a color.
fn copy_color(e: &mut Engine, from: u32, to: u32) {
    for i in 0..4 {
        let word = e.mem.u32(from.wrapping_add(4 * i));
        e.mem.set_u32(to.wrapping_add(4 * i), word);
    }
}

/// The fields after the base constructor: the vtable, the "no color" value and no valid value.
fn init_members(e: &mut Engine, object: u32) {
    e.mem.set_u32(object, VTABLE);
    copy_color(e, INVALID_COLOR, object.wrapping_add(COLOR_VALUE));
    e.mem.set_u8(object.wrapping_add(VALID_VALUE), 0);
}

// Typed from 00a55f80
/// `NiBlendColorInterpolator::NiBlendColorInterpolator` (Xbox PDB): the `NiBlendInterpolator`
/// constructor with the three arguments (the threshold moved through the x87), the class's vtable,
/// the "no color" value and no valid value. Answers `this`.
pub fn construct(
    e: &mut Engine,
    this: Ptr,
    manager_controlled: u32,
    weight_threshold: f32,
    array_size: u32,
) -> Ptr {
    let threshold = x87_quiet_bits(weight_threshold.to_bits());
    e.call(
        0x00a3_70b0,
        &args![this, manager_controlled, threshold, array_size],
    );
    init_members(e, this.addr());
    this
}

// Typed from 00a55fd0
/// `NiBlendColorInterpolator::InterpolatorIsCorrectType` (Xbox PDB; `thiscall`, one stack word):
/// the interpolator's `IsColorAValueSupported` (vtable +0xb4); `this` is not read.
pub fn interpolator_is_correct_type(e: &mut Engine, _this: Ptr, interpolator: Ptr) -> bool {
    e.vcall(interpolator.addr(), SLOT_IS_COLOR_VALUE_SUPPORTED, &args![])
        .bool()
}

// Typed from 00a55ff0
/// The class factory (registered through `NiStream::RegisterLoader` at `00a2d8ad`; Ghidra made no
/// function of it): 0x44 bytes from the Ni allocator, the `NiBlendInterpolator` default
/// constructor, the vtable, the "no color" value and no valid value. Null when the allocation
/// fails.
pub fn create(e: &mut Engine) -> Ptr {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, OBJECT_SIZE)
    );
    if object == 0 {
        return Ptr::NULL;
    }
    e.call(0x00a3_6890, &args![object]);
    init_members(e, object);
    Ptr::new(object)
}

// Typed from 00a56040
/// `NiBlendColorInterpolator::SaveBinary` (Xbox PDB): `NiBlendInterpolator`'s `SaveBinary`, then
/// the color (`NiColorA::SaveBinary`).
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(0x00a3_7ec0, &args![this, stream]);
    e.call(
        0x00a6_98a0,
        &args![this.addr().wrapping_add(COLOR_VALUE), stream],
    );
}

// Typed from 00a56070
/// `NiBlendColorInterpolator::_scalar_deleting_destructor_` (Xbox PDB): runs the destructor body
/// at `00a37170`, then the sized delete (`00aa1460`, `(this, size)`) of 0x44 bytes when bit 0 of
/// `flags` is set. Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x00a3_7170, &args![this]);
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), OBJECT_SIZE)
        );
    }
    this
}

// Typed from 00a56090
/// `NiBlendColorInterpolator::CreateClone` (Xbox PDB): a new object as the factory makes it (null
/// when the allocation fails), the `NiBlendInterpolator` members copied into it, then the color
/// and the valid flag; the exe stores them through the clone pointer even when it is null.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let clone = typed_call!(FAMILY, 0x00a5_5ff0, create(e));
    e.call(0x00a3_7510, &args![this, clone, cloning]);
    copy_color(
        e,
        this.addr().wrapping_add(COLOR_VALUE),
        clone.addr().wrapping_add(COLOR_VALUE),
    );
    let valid = e.mem.u8(this.addr().wrapping_add(VALID_VALUE));
    e.mem.set_u8(clone.addr().wrapping_add(VALID_VALUE), valid);
    clone
}

/// A normalized weight as the x87 reads a memory operand (a signalling NaN still signalling).
fn weight(e: &Engine, at: u32) -> f64 {
    x87_m32(e.mem.u32(at.wrapping_add(ITEM_NORMALIZED_WEIGHT)))
}

/// The weight taken off the total (`total` a float's bits), stored as a float.
fn subtract_weight(e: &mut Engine, at: u32, total: u32) -> u32 {
    x87_store32(x87_sub(x87_load32(total), weight(e, at)))
}

// Typed from 00a56110
/// `NiBlendColorInterpolator::StoreSingleValue` (Xbox PDB; `thiscall (time, target, &value)`): the
/// time is the single time when manager controlled (flag 1); at `INVALID_FLOAT` false. Otherwise
/// the single interpolator's color `Update` (vtable +0x90) into this one's color: on success the
/// color is copied to `value` and true answered; on failure `value` and the color become the "no
/// color" value and false is answered.
pub fn store_single_value(e: &mut Engine, this: Ptr, time: f32, target: Ptr, value: Ptr) -> bool {
    let object = this.addr();
    let time = if e.mem.u8(object.wrapping_add(FLAGS)) & 1 != 0 {
        x87_quiet_bits(e.mem.u32(object.wrapping_add(SINGLE_TIME)))
    } else {
        x87_quiet_bits(time.to_bits())
    };
    if x87_load32(e.mem.u32(INVALID_TIME)) == x87_load32(time) {
        return false;
    }
    let single = e.mem.u32(object.wrapping_add(SINGLE_INTERPOLATOR));
    let color = object.wrapping_add(COLOR_VALUE);
    if e.vcall(single, SLOT_UPDATE_COLOR, &args![time, target, color])
        .bool()
    {
        copy_color(e, color, value.addr());
        return true;
    }
    copy_color(e, INVALID_COLOR, value.addr());
    copy_color(e, value.addr(), color);
    false
}

// Typed from 00a561c0
/// `NiBlendColorInterpolator::BlendValues` (Xbox PDB; `thiscall (time, target, &value)`): the
/// color starts at zero, the valid flag clear and the weight total at 1. Each item with an
/// interpolator and a positive normalized weight is updated (vtable +0x90, at its update time
/// when manager controlled) into a zeroed local color: on success the weighted local color is
/// added to the color and the flag set; otherwise (also for a weight of 0 or a time at
/// `INVALID_FLOAT`) its weight is taken off the total. With the flag set the color is divided by
/// the total, copied to `value` and true answered; without, the color and `value` become the "no
/// color" value and false is answered. Every product, sum and quotient is an x87 operation
/// stored as a `float`, in the exe's order.
pub fn blend_values(e: &mut Engine, this: Ptr, time: f32, target: Ptr, value: Ptr) -> bool {
    let object = this.addr();
    for i in 0..4 {
        e.mem.set_u32(object.wrapping_add(COLOR_VALUE + 4 * i), 0);
    }
    let mut total = 1.0f32.to_bits();
    e.mem.set_u8(object.wrapping_add(VALID_VALUE), 0);
    let mut i = 0u8;
    while i < e.mem.u8(object.wrapping_add(ARRAY_SIZE)) {
        let offset = u32::from(i) * ITEM_SIZE;
        let entry = e
            .mem
            .u32(object.wrapping_add(INTERP_ARRAY))
            .wrapping_add(offset);
        let interpolator = e.mem.u32(entry);
        if interpolator != 0 && 0.0 < weight(e, entry) {
            let mut update = None;
            if 0.0 != weight(e, entry) {
                let item_time = if e.mem.u8(object.wrapping_add(FLAGS)) & 1 != 0 {
                    x87_quiet_bits(e.mem.u32(entry.wrapping_add(ITEM_UPDATE_TIME)))
                } else {
                    x87_quiet_bits(time.to_bits())
                };
                if x87_load32(e.mem.u32(INVALID_TIME)) != x87_load32(item_time) {
                    update = Some(item_time);
                }
            }
            match update {
                None => total = subtract_weight(e, entry, total),
                Some(item_time) => {
                    let (updated, local) = e.with_stack(0x10, |e, local| {
                        let local = local.addr();
                        let updated = e
                            .vcall(
                                interpolator,
                                SLOT_UPDATE_COLOR,
                                &args![item_time, target, local],
                            )
                            .bool();
                        let mut words = [0u32; 4];
                        for (k, word) in (0u32..).zip(words.iter_mut()) {
                            *word = e.mem.u32(local.wrapping_add(4 * k));
                        }
                        (updated, words)
                    });
                    let entry = e
                        .mem
                        .u32(object.wrapping_add(INTERP_ARRAY))
                        .wrapping_add(offset);
                    if updated {
                        // `FLD`, `FSTP` to a local and `FLD` again.
                        let w = x87_load32(e.mem.u32(entry.wrapping_add(ITEM_NORMALIZED_WEIGHT)));
                        let products = [
                            x87_store32(x87_mul(x87_load32(local[0]), w)),
                            x87_store32(x87_mul(x87_load32(local[1]), w)),
                            x87_store32(x87_mul(x87_load32(local[2]), w)),
                            x87_store32(x87_mul(w, x87_m32(local[3]))),
                        ];
                        for (k, product) in (0u32..).zip(products) {
                            let at = object.wrapping_add(COLOR_VALUE + 4 * k);
                            let sum = x87_add(x87_load32(e.mem.u32(at)), x87_m32(product));
                            e.mem.set_u32(at, x87_store32(sum));
                        }
                        e.mem.set_u8(object.wrapping_add(VALID_VALUE), 1);
                    } else {
                        total = subtract_weight(e, entry, total);
                    }
                }
            }
        }
        i = i.wrapping_add(1);
    }
    if e.mem.u8(object.wrapping_add(VALID_VALUE)) == 0 {
        copy_color(e, INVALID_COLOR, object.wrapping_add(COLOR_VALUE));
        copy_color(e, object.wrapping_add(COLOR_VALUE), value.addr());
        return false;
    }
    let total = x87_load32(total);
    for k in 0..3 {
        let at = object.wrapping_add(COLOR_VALUE + 4 * k);
        let quotient = x87_div(x87_load32(e.mem.u32(at)), total);
        e.mem.set_u32(at, x87_store32(quotient));
    }
    let at = object.wrapping_add(COLOR_VALUE + 0xc);
    let quotient = x87_div(x87_m32(e.mem.u32(at)), total);
    e.mem.set_u32(at, x87_store32(quotient));
    copy_color(e, object.wrapping_add(COLOR_VALUE), value.addr());
    true
}

// Typed from 00a56400
/// `NiBlendColorInterpolator::Update` (Xbox PDB; `thiscall (time, target, &value)`): with one
/// interpolator [`store_single_value`]; with more the weights are normalized (by address) and the
/// values blended ([`blend_values`]); with none false. The last time takes `time` (through the
/// x87) in every case; the answer is the called function's.
pub fn update(e: &mut Engine, this: Ptr, time: f32, target: Ptr, value: Ptr) -> bool {
    let count = e.mem.u8(this.addr().wrapping_add(INTERP_COUNT));
    let time_bits = x87_quiet_bits(time.to_bits());
    let quiet = f32::from_bits(time_bits);
    let answer = if count == 1 {
        typed_call!(
            FAMILY,
            0x00a5_6110,
            store_single_value(e, this, quiet, target, value)
        )
    } else if count != 0 {
        e.call(COMPUTE_NORMALIZED_WEIGHTS, &args![this]);
        typed_call!(
            FAMILY,
            0x00a5_61c0,
            blend_values(e, this, quiet, target, value)
        )
    } else {
        false
    };
    e.mem
        .set_u32(this.addr().wrapping_add(LAST_TIME), time_bits);
    answer
}

// Typed from 00a56460
/// `NiBlendColorInterpolator::LoadBinary` (Xbox PDB): `NiBlendInterpolator`'s `LoadBinary`, the
/// color (`NiColorA::LoadBinary`), and the valid flag set when the color comparison
/// (`004a4c90`) with the "no color" value answers true.
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(0x00a3_7980, &args![this, stream]);
    let color = this.addr().wrapping_add(COLOR_VALUE);
    e.call(0x00a6_9800, &args![color, stream]);
    if e.call(0x004a_4c90, &args![color, INVALID_COLOR]).bool() {
        e.mem.set_u8(this.addr().wrapping_add(VALID_VALUE), 1);
    }
}

// Typed from 00a564a0
/// `NiBlendColorInterpolator::IsEqual` (Xbox PDB): `NiBlendInterpolator`'s `IsEqual`, then true
/// when the color comparison (`004a4c90`) of the two colors answers false.
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !e.call(0x00a3_6fd0, &args![this, other]).bool() {
        return false;
    }
    !e.call(
        0x004a_4c90,
        &args![
            this.addr().wrapping_add(COLOR_VALUE),
            other.addr().wrapping_add(COLOR_VALUE)
        ],
    )
    .bool()
}

/// The inline append of a viewer string (`NiTPrimitiveArray<char*>`: size `u16` +0xA, capacity
/// +0x8, growth step +0xE): `text` goes into the stack word at `slot`; when the size has reached
/// the capacity the array is resized to the step plus the size (`0096ad30`); then the string is
/// stored at the old size (`0096ae90`, given `slot`).
fn append_viewer_string(e: &mut Engine, strings: Ptr, slot: u32, text: u32) {
    let size = u32::from(e.mem.u16(strings.addr().wrapping_add(0xa)));
    e.mem.set_u32(slot, text);
    if size >= u32::from(e.mem.u16(strings.addr().wrapping_add(8))) {
        let step = u32::from(e.mem.u16(strings.addr().wrapping_add(0xe)));
        e.call(0x0096_ad30, &args![strings, step.wrapping_add(size)]);
    }
    e.call(0x0096_ae90, &args![strings, size, slot]);
}

// Typed from 00a564d0
/// `NiBlendColorInterpolator::GetViewerStrings` (Xbox PDB): `NiBlendInterpolator`'s strings, then
/// the class name and the color's string named `"m_kColorValue"` (both through the argument's
/// stack word).
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(0x00a3_8080, &args![this, strings]);
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        let class_name = e.mem.u32(RTTI);
        let text = e.call(0x00a7_d330, &args![class_name]).u32();
        append_viewer_string(e, strings, slot, text);
        let text = e
            .call(
                0x00a6_9720,
                &args![this.addr().wrapping_add(COLOR_VALUE), COLOR_VALUE_NAME],
            )
            .u32();
        append_viewer_string(e, strings, slot, text);
    });
}
