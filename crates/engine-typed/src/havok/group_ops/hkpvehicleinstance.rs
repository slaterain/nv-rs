use super::{load_vec, splat, store_vec};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}

type Vec4 = [f32; 4];
const X87_SQRT: u32 = 0x00ec_6040;
fn wheel_params(e: &Engine, this: u32, wheel: u32) -> u32 {
    let data = e.mem.u32(this + 0x1c);
    e.mem
        .u32(data + 0x8c)
        .wrapping_add(wheel.wrapping_mul(0x28))
}
fn mulps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] * b[lane])
}

fn sum_of_three(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}

fn add_weighted(
    e: &mut Engine,
    this: u32,
    wheel: u32,
    param_offset: u32,
    output_slot: u32,
    weighted: f32,
) {
    let parameter = f64::from(e.mem.f32(wheel_params(e, this, wheel) + param_offset));
    let old = f64::from(e.mem.f32(output_slot));
    e.mem.set_f32(
        output_slot,
        crate::native::to_float(parameter * f64::from(weighted) + old),
    );
}
fn addps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] + b[lane])
}
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[usize::from((imm >> shift) & 3)];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}
fn subps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] - b[lane])
}
fn inverse_length(e: &Engine, sum: f32) -> f32 {
    let zero: f32 = e.global(ZERO_F32);
    let three: f32 = e.global(THREE_F32);
    let half: f32 = e.global(HALF_F32);
    let estimate = rsqrt_estimate(sum);
    let step = three - (sum * estimate) * estimate;
    let value = (half * estimate) * step;
    if sum == zero {
        0.0
    } else {
        value
    }
}
const HALF_F32: u32 = 0x0101_6248;
const THREE_F32: u32 = 0x0101_7718;
const ZERO_F32: u32 = 0x0101_1d78;
fn chassis_speed(e: &Engine, this: u32) -> f32 {
    let body = e.mem.u32(this + 0x18);
    let velocity = load_vec(e, body + 0x1b0);
    sum_of_three(mulps(velocity, velocity)).sqrt()
}
const UPDATE_PROFILE_LABEL: u32 = 0x010e_b830;
fn profile_record(e: &mut Engine, label: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
}
const PROFILE_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
const PROFILE_END: u32 = 0x010c_41f8;
const NEGATIVE_HALVES: u32 = 0x010c_71e0;
fn normalise_in_place(e: &mut Engine, address: u32) {
    let v = load_vec(e, address);
    let scale = inverse_length(e, sum_of_three(mulps(v, v)));
    store_vec(e, address, mulps(splat(scale), v));
}
fn reserve_array(e: &mut Engine, array: u32, count: i32, element_size: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let mut capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < count {
        capacity = capacity.wrapping_add(capacity);
        if count >= capacity {
            capacity = count;
        }
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                capacity,
                element_size as i32
            )
        );
    }
}
const UNARY_ACTION_CONSTRUCTOR: u32 = 0x00d2_b260;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
fn free_array(e: &mut Engine, array: u32, element_size: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if (capacity as i32) >= 0 {
        let buffer = e.mem.u32(array);
        e.vcall(
            allocator,
            0x10,
            &args![buffer, (capacity & 0x3fff_ffff).wrapping_mul(element_size)],
        );
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}
const UPDATE_COMPONENTS_LABEL: u32 = 0x010e_b858;
const STEP_OUTPUT_LABEL: u32 = 0x010e_b86c;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const STRING_PTR_ASSIGN: u32 = 0x00cb_0c30;
fn reallocate_exact(e: &mut Engine, array: u32, wanted: i32, element_size: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let word = e.mem.u32(array + 8);
    let capacity = (word & 0x3fff_ffff) as i32;
    if capacity < wanted {
        if (word as i32) >= 0 {
            let old = e.mem.u32(array);
            e.vcall(
                allocator,
                0x10,
                &args![old, (capacity as u32).wrapping_mul(element_size)],
            );
        }
        let bytes = (wanted as u32).wrapping_mul(element_size);
        let (buffer, granted) = e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), bytes);
            let buffer = e.vcall(allocator, 0xc, &args![slot.addr()]).u32();
            (buffer, e.mem.u32(slot.addr()))
        });
        e.mem.set_u32(array, buffer);
        e.mem
            .set_u32(array + 8, (granted as i32 / element_size as i32) as u32);
    }
}
// Typed from 00e36f50
pub fn hkp_vehicle_instance_get_phantoms(e: &mut Engine, this: Ptr, phantoms: u32) -> u32 {
    let wheel_collide = e.mem.u32(this.addr() + 0x3c);
    e.vcall(wheel_collide, 0x14, &args![phantoms]).u32()
}

// Typed from 00e36f60
pub fn passes_the_flag_byte_through_the_block(e: &mut Engine, this: Ptr, value: f32, block: u32) {
    let t = this.addr();
    let flag = e.mem.u8(t + 0xb0);
    e.mem.set_u8(block + 0xd, flag);
    let word = e.mem.u32(t + 0x9c);
    let component = e.mem.u32(t + 0x20);
    e.vcall(component, 0xc, &args![x87_quiet(value), t, word, block]);
    let flag = e.mem.u8(block + 0xd);
    e.mem.set_u8(t + 0xb0, flag);
}

// Typed from 00e36fa0
pub fn copies_the_state_through_the_block(e: &mut Engine, this: Ptr, value: f32, block: u32) {
    let t = this.addr();
    let data = e.mem.u32(t + 0x1c);
    let wheels = e.mem.u8(data + 0x20);
    e.mem.set_u8(block + 0xc, wheels);
    for k in 0..3 {
        let byte = e.mem.u8(t + 0xcc + k);
        e.mem.set_u8(block + 0xd + k, byte);
    }
    let float_bits = x87_quiet_bits(e.mem.u32(t + 0xd0));
    e.mem.set_u32(block + 0x10, float_bits);
    let component = e.mem.u32(t + 0x2c);
    e.vcall(component, 0xc, &args![x87_quiet(value), t, block]);
    for k in 0..3 {
        let byte = e.mem.u8(block + 0xd + k);
        e.mem.set_u8(t + 0xcc + k, byte);
    }
    let float_bits = x87_quiet_bits(e.mem.u32(block + 0x10));
    e.mem.set_u32(t + 0xd0, float_bits);
}

// Typed from 00e37020
pub fn round_trips_the_two_floats(e: &mut Engine, this: Ptr, value: f32, word_a: u32, word_b: u32) {
    let t = this.addr();
    let low = x87_quiet_bits(e.mem.u32(t + 0xb4));
    let high = x87_quiet_bits(e.mem.u32(t + 0xb8));
    let component = e.mem.u32(t + 0x28);
    e.with_stack(8, |e, local| {
        e.mem.set_u32(local.addr(), low);
        e.mem.set_u32(local.addr() + 4, high);
        e.vcall(
            component,
            0xc,
            &args![x87_quiet(value), t, word_a, word_b, local.addr()],
        );
        let high = x87_quiet_bits(e.mem.u32(local.addr() + 4));
        e.mem.set_u32(t + 0xb8, high);
        let low = x87_quiet_bits(e.mem.u32(local.addr()));
        e.mem.set_u32(t + 0xb4, low);
    });
}

// Typed from 00e37080
pub fn calls_the_component_at_0x38(e: &mut Engine, this: Ptr, value: f32, word: u32) {
    let component = e.mem.u32(this.addr() + 0x38);
    e.vcall(component, 0xc, &args![x87_quiet(value), this.addr(), word]);
}

// Typed from 00e370b0
pub fn initialises_a_wheel_record(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    copy_vec(e, 0x0126_7e30, t);
    copy_vec(e, 0x010c_7190, t + 0x10);
    e.mem.set_f32(t + 0x1c, 1.0);
    for offset in [0x50, 0x60, 0x80, 0xa0] {
        store_vec(e, t + offset, [0.0; 4]);
    }
    e.mem.set_f32(t + 0x20, 0.0);
    e.mem.set_f32(t + 0x70, 0.0);
    let lane_0: f32 = e.global(0x0101_2068);
    let fill: f32 = e.global(0x0101_1d78);
    e.mem.set_u32(t + 0x24, 0);
    e.mem.set_u32(t + 0x28, 0xffff_ffff);
    store_vec(e, t + 0x90, [lane_0, fill, fill, fill]);
    copy_vec(e, 0x010c_71b0, t + 0xb0);
    for offset in [0xc0, 0xc4, 0xc8, 0xcc, 0xd0, 0xd4] {
        e.mem.set_f32(t + offset, 0.0);
    }
}

// Typed from 00e37160
pub fn hkp_vehicle_instance_handle_fixed_ground_accum(
    e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    accum: u32,
) {
    e.mem.set_f32(accum + 8, 0.0);
    e.mem.set_u8(accum, 1);
    for offset in [0x30, 0x10, 0x20, 0x40, 0x50, 0x60, 0x70] {
        store_vec(e, accum + offset, [0.0; 4]);
    }
}

// Typed from 00e371a0
pub fn passes_the_referenced_word_on(
    e: &mut Engine,
    this: Ptr,
    value: f32,
    word: u32,
    word_ref: u32,
) {
    let component = e.mem.u32(this.addr() + 0x34);
    let referenced = e.mem.u32(word_ref);
    e.vcall(
        component,
        0xc,
        &args![x87_quiet(value), this.addr(), word, referenced],
    );
}

// Typed from 00e371d0
pub fn hkp_vehicle_instance_apply_suspension_forces_at_wheel(
    e: &mut Engine,
    this: Ptr,
    factor: f32,
    wheel: u32,
    magnitude: f32,
) {
    let t = this.addr();
    let product = crate::native::to_float(f64::from(factor) * f64::from(magnitude));
    let info = e.mem.u32(t + 0x48).wrapping_add(wheel.wrapping_mul(0xe0));
    let direction = load_vec(e, info + 0x10);
    let mut force = mulps(splat(product), direction);
    e.with_stack(16, |e, local| {
        let local = local.addr();
        store_vec(e, local, force);
        if 0.0 < magnitude {
            let body = e.mem.u32(t + 0x18);
            typed_call!(
                FAMILY,
                0x00c9_c1d0,
                crate::havok::bodies::activate(e, Ptr::new(body))
            );
            e.vcall(body + 0xe0, 0x50, &args![local, info + 0x50]);
            force = load_vec(e, local);
        }
        let ground = e.mem.u32(info + 0x24);
        if ground != 0 {
            let entry = wheel_params(e, t, wheel);
            let negated = x87_quiet_bits(e.mem.u32(entry + 0x1c)) ^ 0x8000_0000;
            let motion = ground + 0xe0;
            store_vec(e, local, mulps(splat(f32::from_bits(negated)), force));
            let mass = typed_call!(
                FAMILY,
                0x00c8_6430,
                crate::havok::sdk::hkpmotion::hkp_motion_get_mass(e, Ptr::new(motion))
            );
            let allowed = e.mem.f32(entry + 0x20);
            let limit =
                crate::native::to_float((f64::from(allowed) * f64::from(mass)) * f64::from(factor));
            let scaled = load_vec(e, local);
            let length_squared = sum_of_three(mulps(scaled, scaled));
            if f64::from(length_squared) > f64::from(limit) * f64::from(limit) {
                let root = crate::native::to_float(
                    e.call(X87_SQRT, &args![f64::from(length_squared)]).f64(),
                );
                let inverse = crate::native::to_float(1.0f64 / f64::from(root));
                let ratio = crate::native::to_float(f64::from(inverse) * f64::from(limit));
                let vector = load_vec(e, local);
                store_vec(e, local, mulps(splat(ratio), vector));
            }
            e.vcall(motion, 0x50, &args![local, info + 0x50]);
        }
    });
}

// Typed from 00e37350
pub fn hkp_vehicle_instance_get_axle_params_from_wheel(
    e: &mut Engine,
    this: Ptr,
    wheel: u32,
    add_48: f32,
    add_44: f32,
    factor_4c: f32,
    output: u32,
) {
    let t = this.addr();
    let tolerance: f32 = e.global(0x0104_da4c);
    let data = e.mem.u32(t + 0x1c);
    let axle = i32::from(e.mem.i8(wheel_params(e, t, wheel) + 0x24)) as u32;
    let info = e.mem.u32(t + 0x48).wrapping_add(wheel.wrapping_mul(0xe0));
    let v0 = load_vec(e, info + 0xa0);
    let v1 = load_vec(e, info + 0x10);
    let v0_c9 = shufps(v0, v0, 0xc9);
    let v0_d2 = shufps(v0, v0, 0xd2);
    let v1_d2 = shufps(v1, v1, 0xd2);
    let v1_c9 = shufps(v1, v1, 0xc9);
    let mut cross = subps(mulps(v1_c9, v0_d2), mulps(v1_d2, v0_c9));
    if tolerance > sum_of_three(mulps(cross, cross)) {
        let v2 = load_vec(e, info + 0x80);
        cross = subps(
            mulps(shufps(v2, v2, 0xd2), v0_c9),
            mulps(shufps(v2, v2, 0xc9), v0_d2),
        );
    }
    let table = e.mem.u32(data + 0x98);
    let count = i32::from(e.mem.i8(table.wrapping_add(axle)));
    let reciprocal = crate::native::to_float(1.0f64 / f64::from(count));
    let scale = inverse_length(e, sum_of_three(mulps(cross, cross)));
    let normal = mulps(splat(scale), cross);
    let weighted =
        crate::native::to_float(f64::from(e.mem.f32(info + 0x20)) * f64::from(reciprocal));
    let info_head = load_vec(e, info);
    let head = load_vec(e, output);
    store_vec(e, output, addps(mulps(splat(reciprocal), info_head), head));
    let torque = subps(
        mulps(shufps(normal, normal, 0xc9), v1_d2),
        mulps(shufps(normal, normal, 0xd2), v1_c9),
    );
    let old_torque = load_vec(e, output + 0x10);
    store_vec(e, output + 0x10, addps(torque, old_torque));
    let old_normal = load_vec(e, output + 0x20);
    store_vec(e, output + 0x20, addps(old_normal, normal));
    add_weighted(e, t, wheel, 0xc, output + 0x38, weighted);
    add_weighted(e, t, wheel, 0x10, output + 0x3c, weighted);
    let was_set = e.mem.u8(output + 0x50) != 0;
    add_weighted(e, t, wheel, 0x14, output + 0x40, weighted);
    let old = f64::from(e.mem.f32(output + 0x44));
    e.mem.set_f32(
        output + 0x44,
        crate::native::to_float(f64::from(add_44) + old),
    );
    let old = f64::from(e.mem.f32(output + 0x48));
    e.mem.set_f32(
        output + 0x48,
        crate::native::to_float(old + f64::from(add_48)),
    );
    let flag = if was_set {
        1
    } else {
        let flags = e.mem.u32(t + 0xa0);
        u8::from(e.mem.u8(flags.wrapping_add(wheel)) != 0)
    };
    e.mem.set_u8(output + 0x50, flag);
    let entry = wheel_params(e, t, wheel);
    let last = (f64::from(reciprocal) * f64::from(e.mem.f32(entry + 0x18))) * f64::from(factor_4c);
    let old = f64::from(e.mem.f32(output + 0x4c));
    e.mem
        .set_f32(output + 0x4c, crate::native::to_float(last + old));
}

// Typed from 00e375a0
pub fn hkp_vehicle_instance_per_wheel_behavior(
    e: &mut Engine,
    this: Ptr,
    step: f32,
    forces_ref: u32,
    inputs_ref: u32,
    ground_by_axle: u32,
    axle_output: u32,
) {
    let t = this.addr();
    let speed = chassis_speed(e, t);
    let count = i32::from(e.mem.i8(e.mem.u32(t + 0x1c) + 0x20));
    if count <= 0 {
        return;
    }
    let mut wheel = 0u32;
    loop {
        let axle = i32::from(e.mem.i8(wheel_params(e, t, wheel) + 0x24)) as u32;
        let info = e.mem.u32(t + 0x48).wrapping_add(wheel.wrapping_mul(0xe0));
        let forces = e.mem.u32(forces_ref);
        let force = x87_quiet(e.mem.f32(forces + 4 * wheel));
        typed_call!(FAMILY,0x00e3_71d0, crate::havok::group_ops::hkpvehicleinstance::hkp_vehicle_instance_apply_suspension_forces_at_wheel(e, this, x87_quiet(step), wheel, force));
        let ground = e.mem.u32(info + 0x24);
        if ground != 0 {
            let slot = ground_by_axle.wrapping_add(axle.wrapping_mul(4));
            let current = e.mem.u32(slot);
            let replace = if current == 0 {
                true
            } else {
                let new_w = load_vec(e, ground + 0x1a0)[3];
                let old_w = load_vec(e, current + 0x1a0)[3];
                old_w > new_w
            };
            if replace {
                e.mem.set_u32(slot, ground);
            }
        }
        let inputs = e.mem.u32(inputs_ref);
        let forces = e.mem.u32(forces_ref);
        let input = x87_quiet(e.mem.f32(inputs + 4 * wheel));
        let force = x87_quiet(e.mem.f32(forces + 4 * wheel));
        typed_call!(FAMILY,0x00e3_7350, crate::havok::group_ops::hkpvehicleinstance::hkp_vehicle_instance_get_axle_params_from_wheel(e, this, wheel, input, force, x87_quiet(speed), axle_output.wrapping_add(axle.wrapping_mul(0x60))));
        wheel += 1;
        let count = i32::from(e.mem.i8(e.mem.u32(t + 0x1c) + 0x20));
        if wheel as i32 >= count {
            break;
        }
    }
}

// Typed from 00e376e0
pub fn adds_the_scaled_vector_unless_the_mass_is_zero(
    e: &mut Engine,
    this: Ptr,
    factor: f32,
    output: u32,
) {
    let t = this.addr();
    let data = e.mem.u32(t + 0x1c);
    let mass = e.mem.f32(data + 0x6c);
    if mass == 0.0 {
        return;
    }
    let scalar = crate::native::to_float(
        (f64::from(e.mem.f32(t + 0xbc)) * f64::from(mass)) * f64::from(factor),
    );
    let first = load_vec(e, data + 0x30);
    let second = load_vec(e, data + 0x180);
    let old = load_vec(e, output + 0x20);
    store_vec(
        e,
        output + 0x20,
        addps(mulps(mulps(splat(scalar), first), second), old),
    );
}

// Typed from 00e37740
pub fn hkp_vehicle_instance_prepare_friction_solver_params(
    e: &mut Engine,
    this: Ptr,
    step_info: u32,
    output: u32,
) {
    let t = this.addr();
    let body = e.mem.u32(t + 0x18);
    let accumulator = output + 0xd0;
    e.with_stack(4, |e, list| {
        e.mem.set_u32(list.addr(), body + 0xe0);
        typed_call!(
            FAMILY,
            0x00d2_9830,
            crate::havok::motion::apply_forces_and_build_accumulators(
                e,
                Ptr::new(step_info),
                Ptr::new(list.addr()),
                1u32 as i32,
                0u32,
                Ptr::new(accumulator)
            )
        );
    });
    let body = e.mem.u32(t + 0x18);
    let w = x87_quiet(e.mem.f32(body + 0x14c));
    let upper = load_vec(e, body + 0x140);
    let lower = load_vec(e, body + 0x130);
    let difference = mulps(subps(upper, lower), splat(w));
    let body_vector = load_vec(e, body + 0xf0 + 0x90);
    let scaled = mulps(splat(w), body_vector);
    let data = e.mem.u32(t + 0x1c);
    copy_vec(e, data + 0x180, output + 0x100);
    typed_call!(FAMILY,0x00d7_2030, crate::havok::sdk::support_96_copies_the_record_but_not_the_word_at_0xc::copies_the_record_but_not_the_word_at_0xc(e, Ptr::new(output + 0x150), Ptr::new(accumulator)));
    e.with_stack(16, |e, local| {
        store_vec(e, local.addr(), scaled);
        typed_call!(
            FAMILY,
            0x00c7_f700,
            crate::havok::maths::set_rotated_dir(
                e,
                Ptr::new(output + 0x170),
                Ptr::new(output + 0x120),
                Ptr::new(local.addr())
            )
        );
    });
    store_vec(e, output + 0x160, difference);
}

// Typed from 00e37820
pub fn hkp_vehicle_instance_calc_kmph(e: &mut Engine, this: Ptr) -> f32 {
    let speed = chassis_speed(e, this.addr());
    let divisor = e.mem.f64(0x0101_7b70);
    let factor = e.mem.f64(0x0101_2640);
    crate::native::to_float((f64::from(speed) / divisor) * factor)
}

// Typed from 00e37880
pub fn hkp_vehicle_instance_calc_mph(e: &mut Engine, this: Ptr) -> f32 {
    let speed = chassis_speed(e, this.addr());
    let divisor = e.mem.f64(0x010e_b828);
    let factor = e.mem.f64(0x0101_2640);
    crate::native::to_float((f64::from(speed) / divisor) * factor)
}

// Typed from 00e378e0
pub fn hkp_vehicle_instance_add_to_world(e: &mut Engine, this: Ptr, world: u32) {
    let body = e.mem.u32(this.addr() + 0x18);
    typed_call!(
        FAMILY,
        0x00c9_14d0,
        crate::havok::hkpworld_j::add_entity(e, Ptr::new(world), Ptr::new(body), 1u32)
    );
    let wheel_collide = e.mem.u32(this.addr() + 0x3c);
    e.vcall(wheel_collide, 0x20, &args![world]);
}

// Typed from 00e37910
pub fn hkp_vehicle_instance_remove_from_world(e: &mut Engine, this: Ptr) {
    let wheel_collide = e.mem.u32(this.addr() + 0x3c);
    e.vcall(wheel_collide, 0x24, &args![]);
    let body = e.mem.u32(this.addr() + 0x18);
    let world = e.mem.u32(body + 8);
    e.with_stack(4, |e, slot| {
        typed_call!(
            FAMILY,
            0x00c9_1620,
            crate::havok::hkpworld_i::remove_entity(
                e,
                Ptr::new(world),
                Ptr::new(slot.addr() + 3),
                Ptr::new(body)
            )
        );
    });
}

// Typed from 00e37940
pub fn hkp_vehicle_instance_update_before_collision_detection(e: &mut Engine, this: Ptr) {
    profile_record(e, UPDATE_PROFILE_LABEL);
    let t = this.addr();
    let body = e.mem.u32(t + 0x18);
    let data = e.mem.u32(t + 0x1c);
    let transform = body + 0xf0;
    if e.mem.i8(data + 0x20) > 0 {
        let mut wheel = 0u32;
        loop {
            let entry_offset = wheel.wrapping_mul(0x30);
            let info = e.mem.u32(t + 0x48).wrapping_add(wheel.wrapping_mul(0xe0));
            let entries = e.mem.u32(e.mem.u32(t + 0x34) + 8);
            typed_call!(
                FAMILY,
                0x00c7_f700,
                crate::havok::maths::set_rotated_dir(
                    e,
                    Ptr::new(info + 0x80),
                    Ptr::new(transform),
                    Ptr::new(entries + entry_offset + 0x10)
                )
            );
            let entries = e.mem.u32(e.mem.u32(t + 0x34) + 8);
            typed_call!(
                FAMILY,
                0x00c7_f640,
                crate::havok::maths::set_transformed_pos(
                    e,
                    Ptr::new(info + 0x50),
                    Ptr::new(transform),
                    Ptr::new(entries + entry_offset)
                )
            );
            let entries = e.mem.u32(e.mem.u32(t + 0x34) + 8);
            let base = f64::from(e.mem.f32(entries + entry_offset + 0x20));
            let extra = f64::from(e.mem.f32(wheel_params(e, t, wheel)));
            let scalar = crate::native::to_float(base + extra);
            let rotated = load_vec(e, info + 0x80);
            let moved = load_vec(e, info + 0x50);
            store_vec(e, info + 0x60, addps(mulps(splat(scalar), rotated), moved));
            wheel += 1;
            let count = i32::from(e.mem.i8(e.mem.u32(t + 0x1c) + 0x20));
            if wheel as i32 >= count {
                break;
            }
        }
    }
    let wheel_collide = e.mem.u32(t + 0x3c);
    e.vcall(wheel_collide, 0x18, &args![t]);
    profile_record(e, PROFILE_END);
}

// Typed from 00e37aa0
pub fn hkp_vehicle_instance_update_wheels(e: &mut Engine, this: Ptr, _unused_1: u32, source: u32) {
    let t = this.addr();
    let transform = e.mem.u32(t + 0x18) + 0xf0;
    if e.mem.i8(e.mem.u32(t + 0x1c) + 0x20) <= 0 {
        return;
    }
    let mut wheel = 0u32;
    loop {
        let from = source.wrapping_add(wheel.wrapping_mul(0x60));
        let info_offset = wheel.wrapping_mul(0xe0);
        let info = e.mem.u32(t + 0x48).wrapping_add(info_offset);
        let bits = x87_quiet_bits(e.mem.u32(from + 0x48));
        e.mem.set_u32(info + 0x70, bits);
        copy_vec(e, from, info);
        copy_vec(e, from + 0x10, info + 0x10);
        let bits = x87_quiet_bits(e.mem.u32(from + 0x20));
        e.mem.set_u32(info + 0x20, bits);
        let word = e.mem.u32(from + 0x24);
        e.mem.set_u32(info + 0x24, word);
        for offset in (0x28..0x48).step_by(4) {
            let infos = e.mem.u32(t + 0x48);
            let word = e.mem.u32(from + offset);
            e.mem
                .set_u32(infos.wrapping_add(info_offset) + offset, word);
        }
        let ground_scale = e.mem.f32(e.mem.u32(t + 0xc0) + 4 * wheel);
        let entries = e.mem.u32(e.mem.u32(t + 0x34) + 8);
        let half = e.mem.f64(0x0101_1588);
        let scalar = crate::native::to_float(f64::from(ground_scale) * half);
        let entry = load_vec(e, entries + wheel.wrapping_mul(0x30) + 0x10);
        let mut direction = mulps(splat(scalar), entry);
        direction[3] = 1.0;
        let squares = mulps(direction, direction);
        let total = (squares[3] + squares[1]) + (squares[2] + squares[0]);
        let scale = inverse_length(e, total);
        store_vec(e, info + 0xb0, mulps(splat(scale), direction));
        let data = e.mem.u32(t + 0x1c);
        copy_vec(e, data + 0x50, info + 0x90);
        let n = load_vec(e, info + 0xb0);
        let d = load_vec(e, info + 0x90);
        let product = mulps(d, n);
        let dot = product[2] + (product[1] + product[0]);
        let cross = subps(
            mulps(shufps(d, d, 0xd2), shufps(n, n, 0xc9)),
            mulps(shufps(d, d, 0xc9), shufps(n, n, 0xd2)),
        );
        let w = shufps(n, n, 0xff);
        let crossed = mulps(cross, w);
        let halves = load_vec(e, NEGATIVE_HALVES);
        let along_d = mulps(addps(mulps(w, w), halves), d);
        let along_n = mulps(splat(dot), n);
        let sum = addps(crossed, addps(along_d, along_n));
        let doubled = addps(sum, sum);
        e.with_stack(16, |e, local| {
            store_vec(e, local.addr(), doubled);
            typed_call!(
                FAMILY,
                0x00c7_f700,
                crate::havok::maths::set_rotated_dir(
                    e,
                    Ptr::new(info + 0xa0),
                    Ptr::new(transform),
                    Ptr::new(local.addr())
                )
            );
        });
        wheel += 1;
        let count = i32::from(e.mem.i8(e.mem.u32(t + 0x1c) + 0x20));
        if wheel as i32 >= count {
            break;
        }
    }
}

// Typed from 00e37d60
pub fn hkp_vehicle_instance_get_axle_params(
    e: &mut Engine,
    this: Ptr,
    step_info: u32,
    grounds: u32,
    accumulators: u32,
    bases: u32,
    axles: u32,
) {
    let t = this.addr();
    let data = e.mem.u32(t + 0x1c);
    if e.mem.i32(data + 0x9c) <= 0 {
        return;
    }
    let mut wheel = 0i32;
    loop {
        let axle = axles.wrapping_add((wheel as u32).wrapping_mul(0x60));
        let accumulator = accumulators.wrapping_add((wheel as u32).wrapping_mul(0x80));
        let base = bases.wrapping_add((wheel as u32).wrapping_mul(0x80));
        normalise_in_place(e, axle + 0x10);
        normalise_in_place(e, axle + 0x20);
        let ground = e
            .mem
            .u32(grounds.wrapping_add((wheel as u32).wrapping_mul(4)));
        e.mem.set_u32(axle + 0x30, accumulator);
        e.mem.set_u32(axle + 0x34, accumulator);
        if ground == 0 {
            e.mem.set_f32(accumulator + 8, 0.0);
            e.mem.set_u8(accumulator, 1);
            for offset in [0x30, 0x10, 0x20, 0x40, 0x50, 0x60, 0x70] {
                store_vec(e, accumulator + offset, [0.0; 4]);
            }
        } else if e.mem.u8(ground + 0xe8) == 5 {
            e.vcall(t, 0x3c, &args![ground, accumulator]);
        } else if wheel > 0 && ground == e.mem.u32(grounds) {
            let first_a = e.mem.u32(axles + 0x30);
            let first_b = e.mem.u32(axles + 0x34);
            e.mem.set_u32(axle + 0x30, first_a);
            e.mem.set_u32(axle + 0x34, first_b);
        } else {
            let motion = ground + 0xe0;
            e.with_stack(4, |e, list| {
                e.mem.set_u32(list.addr(), motion);
                typed_call!(
                    FAMILY,
                    0x00d2_9830,
                    crate::havok::motion::apply_forces_and_build_accumulators(
                        e,
                        Ptr::new(step_info),
                        Ptr::new(list.addr()),
                        1u32 as i32,
                        0u32,
                        Ptr::new(accumulator)
                    )
                );
            });
            let body = e.mem.u32(t + 0x18);
            let chassis_w = load_vec(e, body + 0x1a0)[3];
            let data = e.mem.u32(t + 0x1c);
            let limit = x87_quiet(e.mem.f32(data + 0x88));
            let motion_w = load_vec(e, motion + 0xc0)[3];
            if f64::from(motion_w) > f64::from(chassis_w) * f64::from(limit) {
                let ratio = crate::native::to_float(f64::from(chassis_w) / f64::from(motion_w));
                let factor = crate::native::to_float(f64::from(limit) * f64::from(ratio));
                let old = load_vec(e, accumulator + 0x30);
                store_vec(e, accumulator + 0x30, mulps(splat(factor), old));
            }
            let scalar = x87_quiet(e.mem.f32(motion + 0x6c));
            let upper = load_vec(e, motion + 0x60);
            let lower = load_vec(e, motion + 0x50);
            let first = mulps(subps(upper, lower), splat(scalar));
            let motion_axes = load_vec(e, motion + 0xa0);
            let second = mulps(splat(scalar), motion_axes);
            typed_call!(FAMILY,0x00d7_2030, crate::havok::sdk::support_96_copies_the_record_but_not_the_word_at_0xc::copies_the_record_but_not_the_word_at_0xc(e, Ptr::new(base), Ptr::new(accumulator)));
            e.mem.set_u32(axle + 0x34, base);
            let acc_60 = load_vec(e, accumulator + 0x60);
            let acc_50 = load_vec(e, accumulator + 0x50);
            let acc_70 = load_vec(e, accumulator + 0x70);
            let mixed = addps(
                mulps(shufps(second, second, 0x55), acc_60),
                mulps(shufps(second, second, 0x00), acc_50),
            );
            let mixed = addps(mixed, mulps(shufps(second, second, 0xaa), acc_70));
            store_vec(e, base + 0x20, mixed);
            store_vec(e, base + 0x10, first);
        }
        wheel += 1;
        let data = e.mem.u32(t + 0x1c);
        if wheel >= e.mem.i32(data + 0x9c) {
            break;
        }
    }
}

// Typed from 00e38080
pub fn passes_the_step_floats_to_the_solver_call(
    e: &mut Engine,
    this: Ptr,
    step_info: u32,
    argument: u32,
) {
    let t = this.addr();
    let first = x87_quiet_bits(e.mem.u32(step_info + 8));
    let second = x87_quiet_bits(e.mem.u32(step_info + 0xc));
    let data = e.mem.u32(t + 0x1c);
    e.with_stack(8, |e, local| {
        e.mem.set_u32(local.addr(), first);
        e.mem.set_u32(local.addr() + 4, second);
        e.call(
            0x00e5_9a40,
            &args![local.addr(), data + 0xa4, argument, t + 0x54],
        );
    });
}

// Typed from 00e380c0
pub fn combines_the_columns_and_calls_the_motion(e: &mut Engine, this: Ptr, vector: u32) {
    let body = e.mem.u32(this.addr() + 0x18);
    let column_y = load_vec(e, body + 0x100);
    let column_x = load_vec(e, body + 0xf0);
    let v = load_vec(e, vector + 0x20);
    let motion = body + 0xe0;
    let column_z = load_vec(e, motion + 0x30);
    let result = addps(
        addps(
            mulps(shufps(v, v, 0x55), column_y),
            mulps(shufps(v, v, 0x00), column_x),
        ),
        mulps(shufps(v, v, 0xaa), column_z),
    );
    e.with_stack(16, |e, local| {
        store_vec(e, local.addr(), result);
        e.vcall(motion, 0x44, &args![local.addr()]);
    });
    e.vcall(motion, 0x40, &args![vector + 0x10]);
}

// Typed from 00e38310
pub fn hkp_vehicle_instance_apply_results_to_wheel_info(
    e: &mut Engine,
    this: Ptr,
    factor: f32,
    axle_grounds: u32,
    axle_records: u32,
) {
    let t = this.addr();
    if e.mem.i8(e.mem.u32(t + 0x1c) + 0x20) <= 0 {
        return;
    }
    let mut wheel = 0u32;
    loop {
        let entry = wheel_params(e, t, wheel);
        let axle = i32::from(e.mem.i8(entry + 0x24)) as u32;
        let info = e.mem.u32(t + 0x48).wrapping_add(wheel.wrapping_mul(0xe0));
        let axle_data = t + 0x54 + axle.wrapping_mul(0x24);
        let ground = e.mem.u32(info + 0x24);
        let landed = if ground != 0 && e.mem.u8(ground + 0xe8) == 5 {
            x87_quiet_bits(e.mem.u32(axle_data + 8))
        } else {
            0
        };
        e.mem.set_u32(info + 0xc8, landed);
        for (from, to) in [(0xc, 0xcc), (4, 0xd4), (0, 0xd0)] {
            let bits = x87_quiet_bits(e.mem.u32(axle_data + from));
            e.mem.set_u32(info + to, bits);
        }
        let data = e.mem.u32(t + 0x1c);
        let body = e.mem.u32(t + 0x18);
        e.with_stack(16, |e, local| {
            typed_call!(
                FAMILY,
                0x00c7_f700,
                crate::havok::maths::set_rotated_dir(
                    e,
                    Ptr::new(local.addr()),
                    Ptr::new(body + 0xf0),
                    Ptr::new(data + 0x40)
                )
            );
            let w = load_vec(e, local.addr());
            let chassis = e.mem.u32(t + 0x18);
            let velocity = load_vec(e, chassis + 0x1b0);
            let flags = e.mem.u32(t + 0xa0);
            let flagged = e.mem.u8(flags.wrapping_add(wheel)) != 0;
            let speed = sum_of_three(mulps(velocity, w));
            if flagged {
                e.mem.set_f32(info + 0xc0, 0.0);
            } else {
                let mut value =
                    crate::native::to_float(f64::from(speed) + f64::from(e.mem.f32(info + 0xd0)));
                if e.mem.u32(axle_grounds.wrapping_add(axle.wrapping_mul(4))) != 0 {
                    let record = axle_records.wrapping_add(axle.wrapping_mul(0x60));
                    let accumulator = e.mem.u32(record + 0x30);
                    let direction = load_vec(e, accumulator + 0x10);
                    let along = sum_of_three(mulps(direction, w));
                    value = crate::native::to_float(f64::from(value) - f64::from(along));
                }
                let divisor = e.mem.f32(wheel_params(e, t, wheel));
                let quotient = crate::native::to_float(f64::from(value) / f64::from(divisor));
                e.mem.set_f32(info + 0xc0, quotient);
                let scaled = crate::native::to_float(f64::from(quotient) * f64::from(factor));
                let old = f64::from(e.mem.f32(info + 0xc4));
                e.mem.set_f32(
                    info + 0xc4,
                    crate::native::to_float(f64::from(scaled) + old),
                );
            }
        });
        wheel += 1;
        let count = i32::from(e.mem.i8(e.mem.u32(t + 0x1c) + 0x20));
        if wheel as i32 >= count {
            break;
        }
    }
}

// Typed from 00e384e0
pub fn hkp_vehicle_instance_calc_current_position_and_rotation(
    e: &mut Engine,
    this: Ptr,
    frame: u32,
    entries: u32,
    wheel: u32,
    position: u32,
    rotation: u32,
) {
    let info = e
        .mem
        .u32(this.addr() + 0x48)
        .wrapping_add(wheel.wrapping_mul(0xe0));
    let angle = f32::from_bits(x87_quiet_bits(e.mem.u32(info + 0xc4)) ^ 0x8000_0000);
    e.with_stack(32, |e, locals| {
        let first = locals.addr();
        let second = locals.addr() + 16;
        typed_call!(
            FAMILY,
            0x00cb_2450,
            crate::havok::world::set_axis_angle(e, Ptr::new(first), Ptr::new(info + 0x90), angle)
        );
        typed_call!(
            FAMILY,
            0x00c6_6320,
            crate::havok::maths::quaternion_set_mul(
                e,
                Ptr::new(second),
                Ptr::new(frame + 0x160),
                Ptr::new(info + 0xb0)
            )
        );
        typed_call!(
            FAMILY,
            0x00c6_6320,
            crate::havok::maths::quaternion_set_mul(
                e,
                Ptr::new(rotation),
                Ptr::new(second),
                Ptr::new(first)
            )
        );
    });
    let spin = x87_quiet(e.mem.f32(info + 0x70));
    let spin = if f64::from(spin) < e.mem.f64(0x0101_2060) {
        0.0
    } else {
        spin
    };
    let entry = e
        .mem
        .u32(entries + 8)
        .wrapping_add(wheel.wrapping_mul(0x30));
    let q = load_vec(e, entry);
    let column_y = load_vec(e, frame + 0x100);
    let column_x = load_vec(e, frame + 0xf0);
    let column_z = load_vec(e, frame + 0x110);
    let origin = load_vec(e, frame + 0x120);
    let low = addps(
        mulps(shufps(q, q, 0x55), column_y),
        mulps(shufps(q, q, 0x00), column_x),
    );
    let high = addps(mulps(shufps(q, q, 0xaa), column_z), origin);
    let result = addps(low, high);
    store_vec(e, position, result);
    let direction = load_vec(e, info + 0x80);
    store_vec(e, position, addps(mulps(splat(spin), direction), result));
}

// Typed from 00e385e0
pub fn hkp_vehicle_instance_simulate_vehicle(
    e: &mut Engine,
    this: Ptr,
    step_info: u32,
    vectors: u32,
    forces_ref: u32,
    inputs_ref: u32,
) {
    profile_record(e, 0x010e_b844);
    let t = this.addr();
    let body = e.mem.u32(t + 0x18);
    let dt = x87_quiet(e.mem.f32(step_info + 8));
    typed_call!(
        FAMILY,
        0x00c9_c1d0,
        crate::havok::bodies::activate(e, Ptr::new(body))
    );
    e.vcall(body + 0xe0, 0x5c, &args![dt, vectors]);
    let body = e.mem.u32(t + 0x18);
    typed_call!(
        FAMILY,
        0x00c9_c1d0,
        crate::havok::bodies::activate(e, Ptr::new(body))
    );
    e.vcall(body + 0xe0, 0x60, &args![dt, vectors + 0x10]);
    let observer = e.mem.u32(t + 0x44);
    if observer != 0 {
        e.vcall(observer, 0xc, &args![dt, t]);
    }
    e.with_stack(0x400, |e, frame| {
        let f = frame.addr();
        let records = f + 0x20;
        for record in [records, records + 0x60] {
            for offset in [0, 0x10, 0x20] {
                store_vec(e, record + offset, [0.0; 4]);
            }
            e.mem.set_u32(record + 0x30, 0);
            e.mem.set_u32(record + 0x34, 0);
            for offset in (0x38..0x50).step_by(4) {
                e.mem.set_f32(record + offset, 0.0);
            }
            e.mem.set_u8(record + 0x50, 0);
        }
        let grounds = f + 0x18;
        e.mem.set_u32(grounds, 0);
        e.mem.set_u32(grounds + 4, 0);
        typed_call!(FAMILY,0x00e3_75a0, crate::havok::group_ops::hkpvehicleinstance::hkp_vehicle_instance_per_wheel_behavior(e, this, dt, forces_ref, inputs_ref, grounds, records));
        let data = e.mem.u32(t + 0x1c);
        let bits = x87_quiet_bits(e.mem.u32(data + 0x70));
        e.mem.set_u32(f + 0xe0, bits);
        typed_call!(FAMILY,0x00e3_7d60, crate::havok::group_ops::hkpvehicleinstance::hkp_vehicle_instance_get_axle_params(e, this, step_info, grounds, f + 0x1f0, f + 0x2f0, records));
        typed_call!(FAMILY,0x00e3_7740, crate::havok::group_ops::hkpvehicleinstance::hkp_vehicle_instance_prepare_friction_solver_params(e, this, step_info, records));
        typed_call!(FAMILY,0x00e3_76e0, crate::havok::group_ops::hkpvehicleinstance::adds_the_scaled_vector_unless_the_mass_is_zero(e, this, dt, f + 0xf0));
        typed_call!(FAMILY,0x00e3_8080, crate::havok::group_ops::hkpvehicleinstance::passes_the_step_floats_to_the_solver_call(e, this, step_info, records));
        typed_call!(FAMILY,0x00e3_80c0, crate::havok::group_ops::hkpvehicleinstance::combines_the_columns_and_calls_the_motion(e, this, f + 0xf0));
        e.call(0x00e3_8140, &args![this, dt, records, grounds]);
        typed_call!(FAMILY,0x00e3_8310, crate::havok::group_ops::hkpvehicleinstance::hkp_vehicle_instance_apply_results_to_wheel_info(e, this, dt, grounds, records));
    });
    profile_record(e, PROFILE_END);
}

// Typed from 00e38a30
pub fn round_trips_the_wheel_flags_and_the_float(
    e: &mut Engine,
    this: Ptr,
    value: f32,
    word: u32,
    target: u32,
) {
    let t = this.addr();
    let wheels = e.mem.i32(t + 0xa4);
    reserve_array(e, target + 0xc, wheels, 1);
    e.mem.set_u32(target + 0x10, wheels as u32);
    let wheels = e.mem.i32(t + 0xa4);
    reserve_array(e, target, wheels, 4);
    e.mem.set_u32(target + 4, wheels as u32);
    let mut index = 0u32;
    while (index as i32) < e.mem.i32(t + 0xa4) {
        let source = e.mem.u32(t + 0xa0);
        let byte = e.mem.u8(source.wrapping_add(index));
        let destination = e.mem.u32(target + 0xc);
        e.mem.set_u8(destination.wrapping_add(index), byte);
        index += 1;
    }
    let float_bits = x87_quiet_bits(e.mem.u32(t + 0xac));
    e.mem.set_u32(target + 0x18, float_bits);
    let component = e.mem.u32(t + 0x30);
    e.vcall(component, 0xc, &args![x87_quiet(value), t, word, target]);
    let mut index = 0u32;
    while (index as i32) < e.mem.i32(target + 0x10) {
        let source = e.mem.u32(target + 0xc);
        let byte = e.mem.u8(source.wrapping_add(index));
        let destination = e.mem.u32(t + 0xa0);
        e.mem.set_u8(destination.wrapping_add(index), byte);
        index += 1;
    }
    let float_bits = x87_quiet_bits(e.mem.u32(target + 0x18));
    e.mem.set_u32(t + 0xac, float_bits);
}

// Typed from 00e38b20
pub fn hkp_vehicle_instance_constructor(e: &mut Engine, this: Ptr, entity: u32) -> Ptr {
    let t = this.addr();
    e.call(UNARY_ACTION_CONSTRUCTOR, &args![t, entity, 0u32]);
    e.mem.set_u32(t, 0x010d_f34c);
    for array in [0x48, 0xa0, 0xc0] {
        e.mem.set_u32(t + array, 0);
        e.mem.set_u32(t + array + 4, 0);
        e.mem.set_u32(t + array + 8, 0x8000_0000);
    }
    for offset in (0x54..=0x98).step_by(4) {
        e.mem.set_f32(t + offset, 0.0);
    }
    for offset in (0x1c..=0x44).step_by(4) {
        e.mem.set_u32(t + offset, 0);
    }
    e.mem.set_u32(t + 0x9c, 0);
    this
}

// Typed from 00e38bf0
pub fn hkp_vehicle_instance_destructor(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    e.mem.set_u32(t, 0x010d_f34c);
    for offset in [
        0x1c, 0x20, 0x24, 0x28, 0x2c, 0x30, 0x34, 0x38, 0x3c, 0x44, 0x9c, 0x40,
    ] {
        let object = e.mem.u32(t + offset);
        if object != 0 {
            e.call(REMOVE_REFERENCE, &args![object]);
        }
    }
    free_array(e, t + 0xc0, 4);
    free_array(e, t + 0xa0, 1);
    free_array(e, t + 0x48, 0xe0);
    typed_call!(
        FAMILY,
        0x00d2_b2b0,
        crate::havok::scene_ops::hkpunaryaction::hkp_unary_action_destructor(e, Ptr::new(t))
    );
}

// Typed from 00e38d50
pub fn round_trips_the_wheel_floats(e: &mut Engine, this: Ptr, value: f32, word: u32) {
    let t = this.addr();
    let count = e.mem.i32(t + 0xc4);
    e.with_stack(16, |e, local| {
        let l = local.addr();
        let held = x87_quiet_bits(e.mem.u32(t + 0xbc));
        e.mem.set_u32(l, held);
        e.mem.set_u32(l + 4, 0);
        e.mem.set_u32(l + 8, 0);
        e.mem.set_u32(l + 12, 0x8000_0000);
        reserve_array(e, l + 4, count, 4);
        e.mem.set_u32(l + 8, count as u32);
        let mut index = 0u32;
        while (index as i32) < e.mem.i32(t + 0xc4) {
            let source = e.mem.u32(t + 0xc0);
            let bits = x87_quiet_bits(e.mem.u32(source.wrapping_add(index * 4)));
            let destination = e.mem.u32(l + 4);
            e.mem.set_u32(destination.wrapping_add(index * 4), bits);
            index += 1;
        }
        let component = e.mem.u32(t + 0x24);
        e.vcall(component, 0xc, &args![x87_quiet(value), t, word, l]);
        let held = x87_quiet_bits(e.mem.u32(l));
        e.mem.set_u32(t + 0xbc, held);
        let mut index = 0u32;
        while (index as i32) < e.mem.i32(t + 0xc4) {
            let source = e.mem.u32(l + 4);
            let bits = x87_quiet_bits(e.mem.u32(source.wrapping_add(index * 4)));
            let destination = e.mem.u32(t + 0xc0);
            e.mem.set_u32(destination.wrapping_add(index * 4), bits);
            index += 1;
        }
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = e.mem.u32(l + 12);
        e.mem.set_u32(l + 8, 0);
        if (capacity as i32) >= 0 {
            let buffer = e.mem.u32(l + 4);
            e.vcall(
                allocator,
                0x10,
                &args![buffer, (capacity & 0x3fff_ffff) * 4],
            );
        }
    });
}

// Typed from 00e38e60
pub fn hkp_vehicle_instance_update_components(
    e: &mut Engine,
    this: Ptr,
    step_info: u32,
    wheel_source: u32,
    vectors: u32,
    inputs_ref: u32,
    outputs_ref: u32,
) {
    let t = this.addr();
    profile_record(e, UPDATE_COMPONENTS_LABEL);
    e.with_stack(0x44, |e, frame| {
        let f = frame.addr();
        let block_a = f + 4;
        let block_b = f + 0x14;
        let saved_block = f + 0x1c;
        let result = f + 0x28;
        e.mem.set_u32(result, 0);
        e.mem.set_u32(result + 4, 0);
        e.mem.set_u32(result + 8, 0x8000_0000);
        e.mem.set_u32(result + 0xc, 0);
        e.mem.set_u32(result + 0x10, 0);
        e.mem.set_u32(result + 0x14, 0x8000_0000);
        let data = e.mem.u32(t + 0x1c);
        let wheels = i32::from(e.mem.i8(data + 0x20));
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let top = e.mem.u32(router);
        let reserved =
            ((wheels as u32).wrapping_mul(4).wrapping_add(0x7f) & 0xffff_ff80).wrapping_add(top);
        e.mem.set_u32(router, reserved);
        let dt = x87_quiet(e.mem.f32(step_info + 8));
        e.mem.set_u32(saved_block, top);
        typed_call!(
            FAMILY,
            0x00e3_7aa0,
            crate::havok::group_ops::hkpvehicleinstance::hkp_vehicle_instance_update_wheels(
                e,
                this,
                dt.to_bits(),
                wheel_source
            )
        );
        typed_call!(
            FAMILY,
            0x00e3_6f60,
            crate::havok::group_ops::hkpvehicleinstance::passes_the_flag_byte_through_the_block(
                e, this, dt, block_a
            )
        );
        typed_call!(
            FAMILY,
            0x00e3_8d50,
            crate::havok::group_ops::hkpvehicleinstance::round_trips_the_wheel_floats(
                e, this, dt, block_a
            )
        );
        typed_call!(
            FAMILY,
            0x00e3_6fa0,
            crate::havok::group_ops::hkpvehicleinstance::copies_the_state_through_the_block(
                e, this, dt, block_b
            )
        );
        typed_call!(
            FAMILY,
            0x00e3_7020,
            crate::havok::group_ops::hkpvehicleinstance::round_trips_the_two_floats(
                e, this, dt, block_a, block_b
            )
        );
        typed_call!(
            FAMILY,
            0x00e3_8a30,
            crate::havok::group_ops::hkpvehicleinstance::round_trips_the_wheel_flags_and_the_float(
                e, this, dt, block_a, result
            )
        );
        typed_call!(
            FAMILY,
            0x00e3_71a0,
            crate::havok::group_ops::hkpvehicleinstance::passes_the_referenced_word_on(
                e,
                this,
                dt,
                wheel_source,
                inputs_ref
            )
        );
        typed_call!(
            FAMILY,
            0x00e3_7080,
            crate::havok::group_ops::hkpvehicleinstance::calls_the_component_at_0x38(
                e, this, dt, vectors
            )
        );
        let data = e.mem.u32(t + 0x1c);
        if e.mem.i8(data + 0x20) > 0 {
            let outputs = e.mem.u32(outputs_ref);
            let mut index = 0u32;
            loop {
                let floats = e.mem.u32(result);
                let first = f64::from(e.mem.f32(floats.wrapping_add(index * 4)));
                let block = e.mem.u32(saved_block);
                let second = f64::from(e.mem.f32(block.wrapping_add(index * 4)));
                let sum = crate::native::to_float(first + second);
                let divisor = e.mem.f32(e.mem.u32(data + 0x8c).wrapping_add(index * 0x28));
                e.mem.set_f32(
                    outputs.wrapping_add(index * 4),
                    crate::native::to_float(f64::from(sum) / f64::from(divisor)),
                );
                index += 1;
                if index as i32 >= i32::from(e.mem.i8(data + 0x20)) {
                    break;
                }
            }
        }
        let block = e.mem.u32(saved_block);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        e.mem.set_u32(router, block);
        profile_record(e, PROFILE_END);
        typed_call!(
            FAMILY,
            0x00e3_9400,
            crate::havok::group_ops::hkpvehicleinstance::frees_both_arrays(e, Ptr::new(result))
        );
    });
}

// Typed from 00e39030
pub fn hkp_vehicle_instance_step_vehicle_using_wheel_collide_output(
    e: &mut Engine,
    this: Ptr,
    step_info: u32,
    collision_output: u32,
) {
    let t = this.addr();
    profile_record(e, STEP_OUTPUT_LABEL);
    let data = e.mem.u32(t + 0x1c);
    let wheels = i32::from(e.mem.i8(data + 0x20));
    e.with_stack(0xc4, |e, frame| {
        let f = frame.addr();
        let outputs = f + 4;
        let vectors = f + 0x54;
        let inputs = f + 0x74;
        e.mem.set_u32(inputs + 4, wheels as u32);
        e.mem.set_u32(inputs + 8, 0x8000_0010);
        e.mem.set_u32(inputs, f + 0x80);
        e.mem.set_u32(outputs + 4, wheels as u32);
        e.mem.set_u32(outputs + 8, 0x8000_0010);
        e.mem.set_u32(outputs, f + 0x10);
        typed_call!(
            FAMILY,
            0x00e3_8e60,
            crate::havok::group_ops::hkpvehicleinstance::hkp_vehicle_instance_update_components(
                e,
                this,
                step_info,
                collision_output,
                vectors,
                inputs,
                outputs
            )
        );
        typed_call!(
            FAMILY,
            0x00e3_85e0,
            crate::havok::group_ops::hkpvehicleinstance::hkp_vehicle_instance_simulate_vehicle(
                e, this, step_info, vectors, inputs, outputs
            )
        );
        profile_record(e, PROFILE_END);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = e.mem.u32(outputs + 8);
        e.mem.set_u32(outputs + 4, 0);
        if (capacity as i32) >= 0 {
            let buffer = e.mem.u32(outputs);
            e.vcall(
                allocator,
                0x10,
                &args![buffer, (capacity & 0x3fff_ffff) * 4],
            );
        }
        e.mem.set_u32(outputs, 0);
        e.mem.set_u32(outputs + 8, 0x8000_0000);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = e.mem.u32(inputs + 8);
        e.mem.set_u32(inputs + 4, 0);
        if (capacity as i32) >= 0 {
            let buffer = e.mem.u32(inputs);
            e.vcall(
                allocator,
                0x10,
                &args![buffer, (capacity & 0x3fff_ffff) * 4],
            );
        }
    });
}

// Typed from 00e39190
pub fn hkp_vehicle_instance_step_vehicle(e: &mut Engine, this: Ptr, step_info: u32) {
    let t = this.addr();
    typed_call!(FAMILY,0x00e3_7940, crate::havok::group_ops::hkpvehicleinstance::hkp_vehicle_instance_update_before_collision_detection(e, this));
    let data = e.mem.u32(t + 0x1c);
    let wheels = i32::from(e.mem.i8(data + 0x20)) as u32;
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let top = e.mem.u32(router);
    let dt = x87_quiet(e.mem.f32(step_info + 8));
    let size = (wheels.wrapping_mul(3) << 5).wrapping_add(0x7f) & 0xffff_ff80;
    e.mem.set_u32(router, size.wrapping_add(top));
    let wheel_collide = e.mem.u32(t + 0x3c);
    let flags = wheels | 0x8000_0000;
    e.vcall(wheel_collide, 0x10, &args![dt, t, top]);
    typed_call!(FAMILY,0x00e3_9030, crate::havok::group_ops::hkpvehicleinstance::hkp_vehicle_instance_step_vehicle_using_wheel_collide_output(e, this, step_info, top));
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, top);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    if (flags as i32) >= 0 {
        let bytes = (flags & 0x3fff_ffff).wrapping_mul(3) << 5;
        e.vcall(allocator, 0x10, &args![top, bytes]);
    }
}

// Typed from 00e39210
pub fn hkp_vehicle_instance_clone(e: &mut Engine, this: Ptr, holder: u32, argument: u32) -> Ptr {
    let t = this.addr();
    let body = e.mem.u32(e.mem.u32(holder));
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0xd4u32]).u32();
    e.mem.set_u16(block + 4, 0xd4);
    let c = typed_call!(
        FAMILY,
        0x00e3_8b20,
        crate::havok::group_ops::hkpvehicleinstance::hkp_vehicle_instance_constructor(
            e,
            Ptr::new(block),
            body
        )
    )
    .addr();
    typed_call!(
        FAMILY,
        0x00e3_9480,
        crate::havok::group_ops::hkpvehicleinstance::copies_the_instance_state(e, Ptr::new(c), t)
    );
    e.mem.set_u32(c + 8, 0);
    e.mem.set_u32(c + 0xc, 0);
    e.mem.set_u32(c + 0x18, body);
    let wheel_collide = e.mem.u32(t + 0x3c);
    let cloned = e.vcall(wheel_collide, 0x1c, &args![body, argument]).u32();
    e.mem.set_u32(c + 0x3c, cloned);
    e.mem.set_u8(cloned + 8, 1);
    let component = e.mem.u32(t + 0x9c);
    let result = e.vcall(component, 0xc, &args![]).u32();
    e.mem.set_u32(c + 0x9c, result);
    for offset in [0x1c, 0x20, 0x24, 0x28, 0x2c, 0x30, 0x34, 0x38, 0x44] {
        let object = e.mem.u32(c + offset);
        e.call(ADD_REFERENCE, &args![object]);
    }
    if e.mem.u32(t + 0x40) != 0 {
        let object = e.mem.u32(c + 0x40);
        e.call(ADD_REFERENCE, &args![object]);
    }
    Ptr::new(c)
}

// Typed from 00e392f0
pub fn hkp_vehicle_instance_apply_action(e: &mut Engine, this: Ptr, step_info: u32) {
    typed_call!(
        FAMILY,
        0x00e3_9190,
        crate::havok::group_ops::hkpvehicleinstance::hkp_vehicle_instance_step_vehicle(
            e, this, step_info
        )
    );
}

// Typed from 00e39400
pub fn frees_both_arrays(e: &mut Engine, this: Ptr) {
    free_array(e, this.addr() + 0xc, 1);
    free_array(e, this.addr(), 4);
}

// Typed from 00e39480
pub fn copies_the_instance_state(e: &mut Engine, this: Ptr, source: u32) -> Ptr {
    let t = this.addr();
    let s = source;
    let half = e.mem.u16(s + 4);
    e.mem.set_u16(t + 4, half);
    let half = e.mem.u16(s + 6);
    e.mem.set_u16(t + 6, half);
    for offset in [8, 0xc, 0x10] {
        let word = e.mem.u32(s + offset);
        e.mem.set_u32(t + offset, word);
    }
    e.call(STRING_PTR_ASSIGN, &args![t + 0x14, s + 0x14]);
    for offset in (0x18..=0x44).step_by(4) {
        let word = e.mem.u32(s + offset);
        e.mem.set_u32(t + offset, word);
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let own_size = e.mem.i32(t + 0x4c);
    let wanted = e.mem.i32(s + 0x4c);
    let shared = wanted.min(own_size);
    let capacity = (e.mem.u32(t + 0x50) & 0x3fff_ffff) as i32;
    if capacity < wanted {
        let mut new_capacity = capacity.wrapping_add(capacity);
        if wanted >= new_capacity {
            new_capacity = wanted;
        }
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(t + 0x48),
                new_capacity,
                0xe0u32 as i32
            )
        );
    }
    let destination = e.mem.u32(t + 0x48);
    let origin = e.mem.u32(s + 0x48);
    for index in 0..shared.max(0) as u32 {
        let record = index.wrapping_mul(0xe0);
        typed_call!(FAMILY,0x00e3_9300, crate::havok::link_ops::support_113_copies_the_fields_and_leaves_the_gaps::copies_the_fields_and_leaves_the_gaps(e, Ptr::new(destination.wrapping_add(record)), Ptr::new(origin.wrapping_add(record))));
    }
    let rest = shared.max(0) as u32;
    let destination = e.mem.u32(t + 0x48).wrapping_add(rest.wrapping_mul(0xe0));
    let origin = e.mem.u32(s + 0x48).wrapping_add(rest.wrapping_mul(0xe0));
    for index in 0..wanted.wrapping_sub(shared).max(0) as u32 {
        let record = index.wrapping_mul(0xe0);
        if destination.wrapping_add(record) != 0 {
            for word in 0..0x38 {
                let value = e.mem.u32(origin.wrapping_add(record) + word * 4);
                e.mem
                    .set_u32(destination.wrapping_add(record) + word * 4, value);
            }
        }
    }
    e.mem.set_u32(t + 0x4c, wanted as u32);
    for word in 0..0x12 {
        let value = e.mem.u32(s + 0x54 + word * 4);
        e.mem.set_u32(t + 0x54 + word * 4, value);
    }
    let word = e.mem.u32(s + 0x9c);
    e.mem.set_u32(t + 0x9c, word);
    let count = e.mem.i32(s + 0xa4);
    reallocate_exact(e, t + 0xa0, count, 1);
    e.mem.set_u32(t + 0xa4, count as u32);
    let destination = e.mem.u32(t + 0xa0);
    let origin = e.mem.u32(s + 0xa0);
    for index in 0..count.max(0) as u32 {
        let byte = e.mem.u8(origin.wrapping_add(index));
        e.mem.set_u8(destination.wrapping_add(index), byte);
    }
    let bits = x87_quiet_bits(e.mem.u32(s + 0xac));
    e.mem.set_u32(t + 0xac, bits);
    let byte = e.mem.u8(s + 0xb0);
    e.mem.set_u8(t + 0xb0, byte);
    for offset in [0xb4, 0xb8, 0xbc] {
        let bits = x87_quiet_bits(e.mem.u32(s + offset));
        e.mem.set_u32(t + offset, bits);
    }
    let count = e.mem.i32(s + 0xc4);
    reallocate_exact(e, t + 0xc0, count, 4);
    let destination = e.mem.u32(t + 0xc0);
    e.mem.set_u32(t + 0xc4, count as u32);
    let origin = e.mem.u32(s + 0xc0);
    for index in 0..count.max(0) as u32 {
        let bits = x87_quiet_bits(e.mem.u32(origin.wrapping_add(index * 4)));
        e.mem.set_u32(destination.wrapping_add(index * 4), bits);
    }
    for offset in [0xcc, 0xcd, 0xce] {
        let byte = e.mem.u8(s + offset);
        e.mem.set_u8(t + offset, byte);
    }
    let bits = x87_quiet_bits(e.mem.u32(s + 0xd0));
    e.mem.set_u32(t + 0xd0, bits);
    this
}
