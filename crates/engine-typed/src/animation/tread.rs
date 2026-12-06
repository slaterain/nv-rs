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
    let object = e.call(0x00aa_13e0, &args![0x34u32]).u32();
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

// Typed from 00a432d0
pub fn update(e: &mut Engine, this: Ptr, time: f32, target: Ptr, value: Ptr) -> bool {
    use super::{weights, FAMILY};
    use engine_core::typed_call;
    let time = f32::from_bits(x87_quiet_bits(time.to_bits()));
    let updated = match e.mem.u8(this.addr().wrapping_add(14)) {
        0 => false,
        1 => typed_call!(
            FAMILY,
            0x00a4_3040,
            store_single(e, this, time, target, value)
        ),
        _ => {
            typed_call!(
                FAMILY,
                0x00a3_7260,
                weights::compute_normalized_weights(e, this)
            );
            e.call(0x00a4_3160, &args![this, time, target, value])
                .bool()
        }
    };
    e.mem.set_f32(this.addr().wrapping_add(8), time);
    updated
}
