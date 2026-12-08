//! The blend interpolator for tread transforms.

use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, Engine};

const VTABLE: u32 = 0x0109_7904;
const CURRENT_LERP: u32 = 0x30;

// Typed from 00a42f80
pub fn destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE);
    e.call(0x00a3_7170, &args![this]);
}

// Both the factory and CreateClone inline this allocation and construction sequence.
fn allocate(e: &mut Engine) -> Ptr {
    let object = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x34u32)
    );
    if object != 0 {
        e.call(0x00a3_6890, &args![object]);
        e.mem.set_u32(object.wrapping_add(CURRENT_LERP), 0);
        e.mem.set_u32(object, VTABLE);
    }
    Ptr::new(object)
}

// Typed from 00a42f90
pub fn create(e: &mut Engine) -> Ptr {
    allocate(e)
}

// Typed from 00a42ff0
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let clone = allocate(e);
    e.call(0x00a3_7510, &args![this, clone, cloning]);
    let lerp = x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(CURRENT_LERP)));
    e.mem.set_u32(clone.addr().wrapping_add(CURRENT_LERP), lerp);
    clone
}

// Typed from 00a39100
pub fn supports_transform(e: &mut Engine, _this: Ptr, interpolator: Ptr) -> bool {
    e.vcall(interpolator.addr(), 0xb8, &[]).bool()
}

// Typed from 00a43040
pub fn store_single(e: &mut Engine, this: Ptr, time: f32, target: Ptr, value: Ptr) -> bool {
    let owner = this.addr();
    let time = if e.mem.u8(owner.wrapping_add(12)) & 1 != 0 {
        e.mem.u32(owner.wrapping_add(0x20))
    } else {
        time.to_bits()
    };
    let time = x87_quiet_bits(time);
    let valid_time = f32::from_bits(time) != e.mem.f32(0x0109_696c);
    if !valid_time || {
        let single = e.mem.u32(owner.wrapping_add(0x18));
        !e.vcall(single, 0x8c, &args![time, target, value]).bool()
    } {
        let invalid = x87_quiet_bits(e.mem.u32(0x0101_5f5c));
        for offset in [0, 0x10, 0x1c] {
            e.mem.set_u32(value.addr().wrapping_add(offset), invalid);
        }
        return false;
    }

    let single = e.mem.u32(owner.wrapping_add(0x18));
    let delta = e.mem.u32(single.wrapping_add(0x18));
    let position = owner.wrapping_add(CURRENT_LERP);
    let current = e.mem.u32(position);
    let sum = if f32::from_bits(delta).is_finite() && f32::from_bits(current).is_finite() {
        f32::from_bits(delta) + f32::from_bits(current)
    } else {
        use engine_core::x87::{x87_add, x87_load32, x87_m32, x87_store32};
        f32::from_bits(x87_store32(x87_add(x87_load32(delta), x87_m32(current))))
    };
    e.mem.set_f32(position, sum);
    if sum > 1.0 || sum < 0.0 {
        let unit = f64::from_bits(e.mem.u64(0x0101_2070));
        let wrapped = if sum > 1.0 {
            f64::from(sum) - unit
        } else {
            f64::from(sum) + unit
        };
        e.mem.set_f32(position, crate::native::to_float(wrapped));
    }

    let rotation_x = e.mem.f32(value.addr().wrapping_add(0x10));
    if f64::from(rotation_x) != f64::from_bits(e.mem.u64(0x0102_41b0)) {
        super::blend::normalize_copy(e, value.addr().wrapping_add(12));
    }
    true
}

/// `NiInterpolator::INVALID_FLOAT` (`0109696c`), the invalid marker written into the value
/// (`01015f5c`), the fresh transform's translation (`011a8400`), rotation (`011f3704`) and scale
/// (`01096b8c`), and the `double` 1.0 (`01012070`).
const INVALID_FLOAT: u32 = 0x0109_696c;
const INVALID_PART: u32 = 0x0101_5f5c;
const FRESH_TRANSLATE: u32 = 0x011a_8400;
const FRESH_ROTATE: u32 = 0x011f_3704;
const FRESH_SCALE: u32 = 0x0109_6b8c;
const ONE: u32 = 0x0101_2070;

// Typed from 00a43160
/// `BSBlendTreadTransfInterpolator::BlendValues` (Xbox PDB; `thiscall (time, target, &value)`):
/// for every item with an interpolator and a normalized weight above 0 (and not 0), at its time
/// (its update time when manager controlled) unless that is `INVALID_FLOAT`, the
/// interpolator's transform `Update` (vtable +0x8C) into a fresh transform local; each that
/// succeeds adds its `fDiffLerp` times its weight to a sum (from 0). The sum plus `fCurrLerp`
/// becomes `fCurrLerp` (wrapped into 0..1); the value's three parts are marked invalid and true
/// is answered.
pub fn blend(e: &mut Engine, this: Ptr, time: f32, target: Ptr, value: Ptr) -> bool {
    use engine_core::x87::{x87_add, x87_load32, x87_m32, x87_mul, x87_store32};
    let owner = this.addr();
    let mut sum = 0u32;
    let mut i = 0u8;
    while i < e.mem.u8(owner.wrapping_add(0xd)) {
        let entry = e
            .mem
            .u32(owner.wrapping_add(0x14))
            .wrapping_add(u32::from(i) * 0x18);
        let interpolator = e.mem.u32(entry);
        let weight = x87_m32(e.mem.u32(entry.wrapping_add(8)));
        if interpolator != 0 && 0.0 < weight && 0.0 != weight {
            let item_time = if e.mem.u8(owner.wrapping_add(12)) & 1 != 0 {
                x87_quiet_bits(e.mem.u32(entry.wrapping_add(0x14)))
            } else {
                x87_quiet_bits(time.to_bits())
            };
            if x87_load32(e.mem.u32(INVALID_FLOAT)) != x87_load32(item_time) {
                let updated = e.with_stack(0x20, |e, local| {
                    let local = local.addr();
                    for k in 0..3u32 {
                        let word = e.mem.u32(FRESH_TRANSLATE.wrapping_add(4 * k));
                        e.mem.set_u32(local.wrapping_add(4 * k), word);
                    }
                    for k in 0..4u32 {
                        let word = e.mem.u32(FRESH_ROTATE.wrapping_add(4 * k));
                        e.mem.set_u32(local.wrapping_add(0xc + 4 * k), word);
                    }
                    let scale = x87_quiet_bits(e.mem.u32(FRESH_SCALE));
                    e.mem.set_u32(local.wrapping_add(0x1c), scale);
                    e.vcall(
                        interpolator,
                        0x8c,
                        &args![f32::from_bits(item_time), target, local],
                    )
                    .bool()
                });
                if updated {
                    let interpolator = e.mem.u32(entry);
                    let product = x87_mul(
                        x87_load32(e.mem.u32(interpolator.wrapping_add(0x18))),
                        x87_m32(e.mem.u32(entry.wrapping_add(8))),
                    );
                    sum = x87_store32(x87_add(product, x87_m32(sum)));
                }
            }
        }
        i = i.wrapping_add(1);
    }
    let position = owner.wrapping_add(CURRENT_LERP);
    let total = x87_add(x87_load32(e.mem.u32(position)), x87_m32(sum));
    wrap_lerp(e, position, x87_store32(total));
    let invalid = x87_quiet_bits(e.mem.u32(INVALID_PART));
    let value = value.addr();
    e.mem.set_u32(value, invalid);
    e.mem.set_u32(value.wrapping_add(0x10), invalid);
    e.mem.set_u32(value.wrapping_add(0x1c), invalid);
    true
}

/// The `fCurrLerp` wrap `BlendValues` ends with: `sum` (a float's bits) is stored at `position`,
/// then replaced by `sum - 1` when above 1 or `sum + 1` when below 0 (the `double` 1.0; NaN stays).
fn wrap_lerp(e: &mut Engine, position: u32, sum: u32) {
    use engine_core::x87::{x87_add, x87_load32, x87_store32, x87_sub};
    let sum = x87_load32(sum);
    e.mem.set_u32(position, x87_store32(sum));
    let one = f64::from_bits(e.mem.u64(ONE));
    if 1.0 < sum {
        e.mem.set_u32(position, x87_store32(x87_sub(sum, one)));
    } else if 0.0 > sum {
        e.mem.set_u32(position, x87_store32(x87_add(sum, one)));
    }
}

// Typed from 00a432d0
pub fn update(e: &mut Engine, this: Ptr, time: f32, target: Ptr, value: Ptr) -> bool {
    use super::FAMILY;
    let time = f32::from_bits(x87_quiet_bits(time.to_bits()));
    let updated = match e.mem.u8(this.addr().wrapping_add(14)) {
        0 => false,
        1 => engine_core::typed_call!(
            FAMILY,
            0x00a4_3040,
            store_single(e, this, time, target, value)
        ),
        _ => {
            e.call(0x00a3_7260, &args![this]);
            engine_core::typed_call!(FAMILY, 0x00a4_3160, blend(e, this, time, target, value))
        }
    };
    e.mem.set_f32(this.addr().wrapping_add(8), time);
    updated
}
