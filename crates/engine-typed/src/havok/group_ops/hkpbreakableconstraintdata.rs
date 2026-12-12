use super::{load_vec, store_vec, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BUILD_ATOMS: u32 = 0x00d6_f2b0;
const WRAPPED: u32 = 0x18;
const RUNTIME_COUNT: u32 = 0x1e;
const RUNTIME_OFFSET: u32 = 0x1c;
const EVENT_TYPE: u32 = 0x0126_9c44;
const THRESHOLD: u32 = 0x20;
const CONTACT_ATOM_TYPE: u16 = 0x16;
const REMOVE_WHEN_BROKEN: u32 = 0x24;
const REVERT_VELOCITY: u32 = 0x25;
const X87_SQRT: u32 = 0x00ec_6040;
fn blend_row(e: &mut Engine, row: u32, saved: Vec4, factor: f32) {
    let ones = load_vec(e, ONES_VECTOR);
    let remaining = zip_with(ones, [factor; 4], |x, y| x - y);
    let kept = zip_with(saved, remaining, |x, y| x * y);
    let current = zip_with(load_vec(e, row), [factor; 4], |x, y| x * y);
    store_vec(e, row, zip_with(kept, current, |x, y| x + y));
}
const ONES_VECTOR: u32 = 0x010e_c7f0;

type Vec4 = [f32; 4];

const ZERO_F32: u32 = 0x0101_1d78;
// Typed from 00d4de30
pub fn broken_jacobian_builder_appends_zero_and_eight(e: &mut Engine, params: u32, third: u32) {
    e.call(BUILD_ATOMS, &args![params, third, 0u32, 8u32]);
}

// Typed from 00d4de50
pub fn hkp_breakable_constraint_data_get_constraint_info(e: &mut Engine, this: Ptr, info: Ptr) {
    let wrapped = e.mem.u32(this.addr() + WRAPPED);
    e.vcall(wrapped, 0x3c, &args![info]);
    e.mem.set_u32(info.addr() + 0x10, this.addr() + 0xc);
    e.mem.set_u32(info.addr() + 0x14, 0xc);
}

// Typed from 00d4de80
pub fn hkp_breakable_constraint_data_get_runtime_info(
    e: &mut Engine,
    this: Ptr,
    _unused: u32,
    info: Ptr,
) {
    let data = this.addr();
    let results = u32::from(e.mem.u16(data + RUNTIME_COUNT));
    e.mem.set_u32(info.addr() + 4, results);
    let size = u32::from(e.mem.u16(data + RUNTIME_OFFSET)) + 0x34;
    e.mem.set_u32(info.addr(), size);
}

// Typed from 00d4dea0
pub fn hkp_breakable_constraint_data_is_valid(e: &mut Engine, this: Ptr, word: u32) -> u32 {
    let wrapped = e.mem.u32(this.addr() + WRAPPED);
    e.vcall(wrapped, 0x1c, &args![word]);
    word
}

// Typed from 00d4e020
pub fn breaking_notifies_the_instance_then_the_world(
    e: &mut Engine,
    this: Ptr,
    instance: Ptr,
    broken: u8,
    impulse: f32,
) {
    let data = this.addr();
    let instance = instance.addr();
    let internal = e.mem.u32(instance + 0x30);
    let flag = u32::from(e.mem.u16(data + RUNTIME_OFFSET)) + e.mem.u32(internal + 0x1c);
    let was_broken = i32::from(e.mem.u8(flag) != 0);
    if i32::from(broken as i8) == was_broken {
        return;
    }
    e.mem.set_u8(flag, broken);
    let internal = e.mem.u32(instance + 0x30);
    let state = e.mem.u8(internal + 0x12);
    e.mem.set_u8(
        internal + 0x12,
        if broken == 0 { state | 4 } else { state & 0xfb },
    );
    let world = e.mem.u32(e.mem.u32(instance + 8) + 0x18);
    e.with_stack(0x18, |e, event| {
        let event = event.addr();
        e.mem.set_u32(event, world);
        e.mem.set_u32(event + 4, instance);
        e.mem.set_u32(event + 8, EVENT_TYPE);
        e.mem.set_u32(event + 0xc, 0);
        let has_listeners = e.mem.u16(instance + 0x24) != 0;
        if broken != 0 {
            e.mem
                .set_u32(event + 0x10, x87_quiet_bits(impulse.to_bits()));
            let threshold = x87_quiet_bits(e.mem.u32(data + THRESHOLD));
            e.mem.set_u32(event + 0x14, threshold);
            if has_listeners {
                typed_call!(FAMILY,0x00d8_5fa0, crate::havok::sdk::support_96_broken_calls_slot_0x14_of_each_listener_from_the_last_with_timer_records::broken_calls_slot_0x14_of_each_listener_from_the_last_with_timer_records(e, event));
            }
            typed_call!(FAMILY,0x00d0_0b40, crate::havok::callbacks::fire_constraint_broken(e, Ptr::new(world), event));
        } else {
            if has_listeners {
                typed_call!(FAMILY,0x00d8_6050, crate::havok::sdk::support_96_broken_calls_slot_0x14_of_each_listener_from_the_last_with_timer_records::repaired_calls_slot_0x18_and_a_full_stream_takes_no_records(e, event));
            }
            typed_call!(FAMILY,0x00d0_0bf0, crate::havok::callbacks::fire_constraint_repaired(e, Ptr::new(world), event));
        }
    });
}

// Typed from 00d4e0f0
pub fn hkp_breakable_constraint_data_build_jacobian(
    e: &mut Engine,
    this: Ptr,
    params: Ptr,
    third: u32,
) {
    let data = this.addr();
    let params_address = params.addr();
    let flag = u32::from(e.mem.u16(data + RUNTIME_OFFSET)) + e.mem.u32(params_address + 0x64);
    if e.mem.u8(flag) != 0 {
        typed_call!(FAMILY,0x00d4_de30, crate::havok::group_ops::hkpbreakableconstraintdata::broken_jacobian_builder_appends_zero_and_eight(e, params.addr(), third));
        if e.mem.u8(data + REMOVE_WHEN_BROKEN) != 0 {
            let instance = e.mem.u32(params_address + 0x60);
            let world = e.mem.u32(e.mem.u32(instance + 0x14) + 8);
            e.with_stack(4, |e, result| {
                e.mem.set_u32(result.addr(), third);
                typed_call!(
                    FAMILY,
                    0x00c9_7e80,
                    crate::havok::hkpworld_g::remove_constraint(
                        e,
                        Ptr::new(world),
                        result,
                        instance
                    )
                );
            });
        }
        return;
    }
    let body_a = e.mem.u32(params_address + 0x30);
    let body_b = e.mem.u32(params_address + 0x34);
    let snapshot = [
        (0x04, body_a, 0x10),
        (0x08, body_a, 0x14),
        (0x0c, body_a, 0x18),
        (0x10, body_b, 0x10),
        (0x14, body_b, 0x14),
        (0x18, body_b, 0x18),
        (0x1c, body_a, 0x20),
        (0x20, body_a, 0x24),
        (0x24, body_a, 0x28),
        (0x28, body_b, 0x20),
        (0x2c, body_b, 0x24),
        (0x30, body_b, 0x28),
    ];
    for (to, body, from) in snapshot {
        let word = x87_quiet_bits(e.mem.u32(body + from));
        e.mem.set_u32(flag + to, word);
    }
    let wrapped = e.mem.u32(data + WRAPPED);
    e.with_stack(0x18, |e, info| {
        e.vcall(wrapped, 0x3c, &args![info]);
        let atoms = e.mem.u32(info.addr() + 0x10);
        let size = e.mem.u32(info.addr() + 0x14);
        if e.mem.u16(atoms) == CONTACT_ATOM_TYPE {
            let marked = (params_address & 0xffff_ff00) | 1;
            typed_call!(FAMILY,0x00d7_2190, crate::havok::link_ops::hkpsimplecontactconstraintinfo::hk_simple_contact_constraint_data_build_jacobian(e, Ptr::new(atoms), params, marked.to_le_bytes()[0], Ptr::new(third)));
        } else {
            typed_call!(FAMILY,0x00d6_f460, crate::havok::link_ops::hkpbuildjacobianfromatoms::hk_solver_build_jacobian_from_atoms_not_contact(e, Ptr::new(atoms), size, params, Ptr::new(third)));
        }
    });
}

// Typed from 00d4e1e0
pub fn hkp_breakable_constraint_data_build_jacobian_callback(
    e: &mut Engine,
    this: Ptr,
    params: Ptr,
) {
    let data = this.addr();
    let params_address = params.addr();
    let results = e.mem.u32(params_address + 0x64);
    let flag = u32::from(e.mem.u16(data + RUNTIME_OFFSET)) + results;
    let count = u32::from(e.mem.u16(data + RUNTIME_COUNT));
    if e.mem.u8(flag) == 0 {
        let mut sum = 0.0f32;
        for index in 0..count {
            let value = f64::from(x87_quiet(e.mem.f32(results + 8 * index)));
            sum = crate::native::to_float(value * value + f64::from(sum));
        }
        let threshold = f64::from(e.mem.f32(data + THRESHOLD));
        if threshold * threshold < f64::from(sum) {
            let magnitude = crate::native::to_float(e.call(X87_SQRT, &args![f64::from(sum)]).f64());
            let instance = e.mem.u32(params_address + 0x60);
            typed_call!(FAMILY,0x00d4_e020, crate::havok::group_ops::hkpbreakableconstraintdata::breaking_notifies_the_instance_then_the_world(e, this, Ptr::new(instance), 1u8, magnitude));
            if e.mem.u8(data + REVERT_VELOCITY) != 0 {
                let reciprocal = crate::native::to_float(1.0f64 / f64::from(magnitude));
                let factor = crate::native::to_float(
                    f64::from(reciprocal) * f64::from(e.mem.f32(data + THRESHOLD)),
                );
                let zero: f32 = e.global(ZERO_F32);
                let body_a = e.mem.u32(params_address + 0x30);
                let body_b = e.mem.u32(params_address + 0x34);
                let saved = |e: &Engine, from: u32| -> Vec4 {
                    [
                        e.mem.f32(flag + from),
                        e.mem.f32(flag + from + 4),
                        e.mem.f32(flag + from + 8),
                        zero,
                    ]
                };
                let a_first = saved(e, 0x04);
                let b_first = saved(e, 0x10);
                let a_second = saved(e, 0x1c);
                let b_second = saved(e, 0x28);
                blend_row(e, body_a + 0x10, a_first, factor);
                blend_row(e, body_b + 0x10, b_first, factor);
                blend_row(e, body_a + 0x20, a_second, factor);
                blend_row(e, body_b + 0x20, b_second, factor);
            }
        }
    }
    for index in 0..count {
        e.mem.set_u32(results + 8 * index, 0);
    }
}
