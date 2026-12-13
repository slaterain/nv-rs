use super::layouts::HkpVehicleLinearCastWheelCollide;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const HALF: f64 = 0.5;
const SIGN_MASK_XYZ: u32 = 0x010c_4c00;
fn allocate_object(e: &mut Engine, size: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![size]).u32();
    e.mem.set_u16(
        block + 4,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    block
}
const STATE_SIZE: u32 = 0x60;
const COLLIDABLE_MINUS_ONE: u32 = 0x0101_2054;
fn copy_vector(e: &mut Engine, from: u32, to: u32) {
    for i in 0..4 {
        let word = e.mem.u32(from.wrapping_add(4 * i));
        e.mem.set_u32(to.wrapping_add(4 * i), word);
    }
}
const GET_POINT_VELOCITY: u32 = 0x00ca_0c40;
const MINUS_ONE: f64 = -1.0;
const SUSPENSION_SIZE: u32 = 0x30;
const WHEEL_INFO_SIZE: u32 = 0xe0;
fn lanes(e: &Engine, at: u32) -> [f32; 4] {
    std::array::from_fn(|i| {
        e.mem
            .f32(at.wrapping_add(4 * u32::try_from(i).expect("index fits in a game word")))
    })
}
fn sum_xyz(values: [f32; 4]) -> f32 {
    values[2] + (values[1] + values[0])
}
const SIGN_MASK_ALL: u32 = 0x010c_44d0;
const MINUS_ZERO: f32 = -0.0;
const WHEEL_PARAMS_SIZE: u32 = 0x28;
const COLLECTOR_DISTANCE: u32 = 0x0104_da48;
const COLLECTOR_VTABLE: u32 = 0x010c_476c;
const COLLIDABLE_CONSTRUCTOR: u32 = 0x00cd_2d80;
const ROOT_CD_POINT_ASSIGN: u32 = 0x0062_12c0;
const INITIAL_TOLERANCE: u32 = 0x0104_da4c;
const LISTENER_BASE_VTABLE: u32 = 0x010d_ebe4;
const LISTENER_BASE_VTABLE_FIRST: u32 = 0x010c_925c;
const LISTENER_VTABLE: u32 = 0x010d_ebf4;
const VTABLE: u32 = 0x010d_ec3c;
const BASE_VTABLE: u32 = 0x0102_e388;
const LISTENER_DESTRUCTOR: u32 = 0x00e3_60f0;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
fn overlap_listener(this: u32) -> u32 {
    if this.wrapping_add(0x1c) == 0 {
        0
    } else {
        this.wrapping_add(0x24)
    }
}
const ADD_REFERENCE: u32 = 0x00c9_0510;
const CONSTRUCT: u32 = 0x00e3_6b20;
// Typed from 00e36120
pub fn create_wheel_shape(
    e: &mut Engine,
    _this: Ptr<HkpVehicleLinearCastWheelCollide>,
    width: f32,
    radius: f32,
) -> u32 {
    let half = crate::native::to_float(f64::from(x87_quiet(width)) * HALF);
    let end_a = [0.0f32, 0.0, half, 0.0].map(f32::to_bits);
    let mask: [u32; 4] = std::array::from_fn(|i| {
        e.mem
            .u32(SIGN_MASK_XYZ + 4 * u32::try_from(i).expect("index fits in a game word"))
    });
    let end_b: [u32; 4] = std::array::from_fn(|i| mask[i] ^ end_a[i]);
    let block = allocate_object(e, 0x60);
    e.with_stack(0x20, |e, vectors| {
        let a = vectors.addr();
        let b = a + 0x10;
        for (i, (first, second)) in end_a.iter().zip(end_b.iter()).enumerate() {
            e.mem.set_u32(
                a + 4 * u32::try_from(i).expect("index fits in a game word"),
                *first,
            );
            e.mem.set_u32(
                b + 4 * u32::try_from(i).expect("index fits in a game word"),
                *second,
            );
        }
        typed_call!(
            FAMILY,
            0x00d5_7aa0,
            crate::havok::link_ops::hkpcylindershape::hkp_cylinder_shape_constructor(
                e,
                Ptr::new(block),
                a,
                b,
                x87_quiet(radius),
                0.0f32
            )
        )
        .addr()
    })
}

// Typed from 00e36360
pub fn get_total_num_commands(e: &mut Engine, this: Ptr<HkpVehicleLinearCastWheelCollide>) -> i32 {
    let count = e.get(this, HkpVehicleLinearCastWheelCollide::m_wheel_states_size);
    let mut total = 0i32;
    let mut wheel = 0u8;
    if count > 0 {
        loop {
            let wheel_word = (this.addr() & 0xffff_ff00) | u32::from(wheel);
            let commands = e.vcall(this.addr(), 0x34, &args![wheel_word]).i32();
            wheel = wheel.wrapping_add(1);
            total = total.wrapping_add(commands);
            if i32::from(wheel) >= count {
                break;
            }
        }
    }
    total
}

// Typed from 00e363a0
pub fn get_num_commands(
    e: &mut Engine,
    this: Ptr<HkpVehicleLinearCastWheelCollide>,
    wheel_word: u32,
) -> i32 {
    let wheel = wheel_word & 0xff;
    let states = e
        .get(this, HkpVehicleLinearCastWheelCollide::m_wheel_states)
        .addr();
    let phantom = e
        .mem
        .u32(states.wrapping_add(wheel.wrapping_mul(STATE_SIZE)));
    e.vcall(phantom, 0x28, &args![]);
    e.mem.i32(phantom + 0xd4)
}

// Typed from 00e363d0
pub fn build_linear_cast_commands(
    e: &mut Engine,
    this: Ptr<HkpVehicleLinearCastWheelCollide>,
    _unused_1: u32,
    _unused_2: u32,
    records: u32,
    inputs: u32,
    outputs: u32,
) -> i32 {
    let count = e.get(this, HkpVehicleLinearCastWheelCollide::m_wheel_states_size);
    let (mut record, mut input, mut output) = (records, inputs, outputs);
    let mut total = 0i32;
    let mut wheel = 0i8;
    if count <= 0 {
        return 0;
    }
    loop {
        let states = e
            .get(this, HkpVehicleLinearCastWheelCollide::m_wheel_states)
            .addr();
        let state = states.wrapping_add((i32::from(wheel) as u32).wrapping_mul(STATE_SIZE));
        if record != 0 {
            let shape = e.mem.u32(state + 4);
            e.mem.set_u32(record, shape);
            e.mem.set_u32(record + 0xc, 0);
            e.mem.set_u8(record + 0x10, 0);
            e.mem.set_u32(record + 4, 0xffff_ffff);
            e.mem.set_u32(record + 8, state + 0x10);
            e.mem.set_u32(record + 0x14, 0);
            e.mem.set_u8(record + 0x18, 0);
            e.mem.set_u32(record + 0x1c, 0);
            e.mem.set_u8(record + 0x1a, 0xff);
            e.mem.set_u8(record + 0x19, 0x7f);
            typed_call!(
                FAMILY,
                0x00d0_1a60,
                crate::havok::scalar::hkp_collidable_bounding_volume_data_constructor(
                    e,
                    Ptr::new(record + 0x20)
                )
            );
            let minus_one = x87_quiet_bits(e.mem.u32(COLLIDABLE_MINUS_ONE));
            e.mem.set_u32(record + 0x4c, minus_one);
            e.mem.set_u8(
                record + 0x19,
                (record.to_le_bytes()[0])
                    .wrapping_sub((record.wrapping_add(0x14)).to_le_bytes()[0]),
            );
            e.mem.set_u8(record + 0x11, 0);
            e.mem.set_u16(record + 0x12, 0);
        }
        let phantom = e.mem.u32(state);
        e.vcall(phantom, 0x28, &args![]);
        let phantom = e.mem.u32(state);
        let array = phantom.wrapping_add(0xd0);
        let overlaps = e.mem.i32(array + 4);
        let mut overlap = 0i8;
        if overlaps > 0 {
            loop {
                total = total.wrapping_add(1);
                e.mem.set_u32(input + 0x20, record);
                let data = e.mem.u32(array);
                let collidable = e
                    .mem
                    .u32(data.wrapping_add((i32::from(overlap) as u32).wrapping_mul(4)));
                e.mem.set_u32(input + 0x24, collidable);
                copy_vector(e, state + 0x40, input);
                e.mem.set_u32(input + 0x28, output);
                output = output.wrapping_add(0x70);
                overlap = overlap.wrapping_add(1);
                copy_vector(e, state + 0x50, input + 0x10);
                e.mem.set_u32(input + 0x2c, 1);
                e.mem.set_u32(input + 0x30, 0);
                e.mem.set_u32(input + 0x38, 0);
                input = input.wrapping_add(0x40);
                if i32::from(overlap) >= overlaps {
                    break;
                }
            }
        }
        record = record.wrapping_add(0x50);
        wheel = wheel.wrapping_add(1);
        if i32::from(wheel) >= count {
            break;
        }
    }
    total
}

// Typed from 00e36510
pub fn get_collision_output_from_cast_result(
    e: &mut Engine,
    _this: Ptr<HkpVehicleLinearCastWheelCollide>,
    instance: Ptr,
    wheel_word: u32,
    cast: Ptr,
    out: Ptr,
) {
    let wheel = wheel_word & 0xff;
    let instance_at = instance.addr();
    let (cast_at, out_at) = (cast.addr(), out.addr());
    let info = e
        .mem
        .u32(instance_at + 0x48)
        .wrapping_add(wheel.wrapping_mul(WHEEL_INFO_SIZE));
    let suspension = e.mem.u32(e.mem.u32(instance_at + 0x34) + 8);
    let f = x87_quiet(
        e.mem.f32(
            suspension
                .wrapping_add(wheel.wrapping_mul(SUSPENSION_SIZE))
                .wrapping_add(0x20),
        ),
    );
    copy_vector(e, cast_at, out_at);
    copy_vector(e, cast_at + 0x10, out_at + 0x10);
    let body = e.mem.u32(cast_at + 0x48);
    let other = if e.mem.u8(body + 0x18) == 1 {
        body.wrapping_add(i32::from(e.mem.i8(body + 0x10)) as u32)
    } else {
        0
    };
    e.mem.set_u32(out_at + 0x24, other);
    let velocity_word = x87_quiet_bits(e.mem.u32(other.wrapping_add(0x90)));
    e.mem.set_u32(out_at + 0x20, velocity_word);
    let hit_body = e.mem.u32(cast_at + 0x4c);
    e.mem.set_u32(out_at + 0x28, hit_body);
    e.mem.set_u32(out_at + 0x2c, 0xffff_ffff);
    let fraction = x87_quiet(e.mem.f32(cast_at + 0x1c));
    e.mem.set_f32(
        out_at + 0x48,
        crate::native::to_float(f64::from(fraction) * f64::from(f)),
    );
    let axis = lanes(e, info + 0x80);
    let normal = lanes(e, out_at + 0x10);
    let d = sum_xyz(std::array::from_fn(|i| axis[i] * normal[i]));
    let data = e.mem.u32(instance_at + 0x1c);
    let limit = -x87_quiet(e.mem.f32(data + 0x84));
    if d < limit {
        let chassis = e.mem.u32(instance_at + 0x18);
        let (va, vb) = e.with_stack(0x20, |e, vectors| {
            let a = vectors.addr();
            e.call(GET_POINT_VELOCITY, &args![chassis, out, a]);
            e.call(GET_POINT_VELOCITY, &args![other, out, a + 0x10]);
            (lanes(e, a), lanes(e, a + 0x10))
        });
        let r = crate::native::to_float(MINUS_ONE / f64::from(d));
        let normal = lanes(e, out_at + 0x10);
        let relative = sum_xyz(std::array::from_fn(|i| (va[i] - vb[i]) * normal[i]));
        e.mem.set_f32(
            out_at + 0x4c,
            crate::native::to_float(f64::from(relative) * f64::from(r)),
        );
        e.mem.set_f32(out_at + 0x50, r);
    } else {
        e.mem.set_f32(out_at + 0x4c, 0.0);
        let data = e.mem.u32(instance_at + 0x1c);
        let stiffness = x87_quiet(e.mem.f32(data + 0x84));
        e.mem.set_f32(
            out_at + 0x50,
            crate::native::to_float(1.0 / f64::from(stiffness)),
        );
    }
}

// Typed from 00e36670
pub fn get_collision_output_without_hit(
    e: &mut Engine,
    _this: Ptr<HkpVehicleLinearCastWheelCollide>,
    instance: Ptr,
    wheel_word: u32,
    out: Ptr,
) {
    let wheel = wheel_word & 0xff;
    let instance_at = instance.addr();
    let out_at = out.addr();
    let info = e
        .mem
        .u32(instance_at + 0x48)
        .wrapping_add(wheel.wrapping_mul(WHEEL_INFO_SIZE));
    let suspension = e.mem.u32(e.mem.u32(instance_at + 0x34) + 8);
    let f_bits = x87_quiet_bits(
        e.mem.u32(
            suspension
                .wrapping_add(wheel.wrapping_mul(SUSPENSION_SIZE))
                .wrapping_add(0x20),
        ),
    );
    e.mem.set_u32(out_at + 0x24, 0);
    e.mem.set_u32(out_at + 0x48, f_bits);
    e.mem.set_f32(out_at + 0x4c, 0.0);
    copy_vector(e, info + 0x60, out_at);
    for lane in 0..3 {
        let mask = e.mem.u32(SIGN_MASK_ALL + 4 * lane);
        let word = e.mem.u32(info + 0x80 + 4 * lane);
        e.mem.set_u32(out_at + 0x10 + 4 * lane, word ^ mask);
    }
    e.mem.set_f32(out_at + 0x20, 0.0);
    e.mem.set_f32(out_at + 0x50, 1.0);
    e.mem.set_u32(out_at + 0x1c, f_bits);
}

// Typed from 00e36700
pub fn calc_aabb_of_wheel(
    e: &mut Engine,
    this: Ptr<HkpVehicleLinearCastWheelCollide>,
    instance: Ptr,
    wheel_word: u32,
    aabb: Ptr,
) {
    let wheel = wheel_word & 0xff;
    let instance_at = instance.addr();
    let data = e.mem.u32(instance_at + 0x1c);
    let params = e
        .mem
        .u32(data + 0x8c)
        .wrapping_add(wheel.wrapping_mul(WHEEL_PARAMS_SIZE));
    let suspension = e.mem.u32(e.mem.u32(instance_at + 0x34) + 8);
    let f = x87_quiet(
        e.mem.f32(
            suspension
                .wrapping_add(wheel.wrapping_mul(SUSPENSION_SIZE))
                .wrapping_add(0x20),
        ),
    );
    let radius_bits = e.mem.u32(params);
    let radius = x87_quiet(f32::from_bits(radius_bits));
    let h1 = crate::native::to_float((f64::from(f) + f64::from(radius)) * HALF);
    let width = x87_quiet(e.mem.f32(params + 8));
    let h2 = crate::native::to_float(HALF * f64::from(width));
    let states = e
        .get(this, HkpVehicleLinearCastWheelCollide::m_wheel_states)
        .addr();
    let transform = states
        .wrapping_add(wheel.wrapping_mul(STATE_SIZE))
        .wrapping_add(0x10);
    let first = [radius_bits, h1.to_bits(), h2.to_bits(), 0.0f32.to_bits()];
    let second = [
        0.0f32.to_bits(),
        (MINUS_ZERO - h1).to_bits(),
        0.0f32.to_bits(),
        0.0f32.to_bits(),
    ];
    e.with_stack(0x20, |e, vectors| {
        let a = vectors.addr();
        for (i, (lane_a, lane_b)) in first.iter().zip(second.iter()).enumerate() {
            e.mem.set_u32(
                a + 4 * u32::try_from(i).expect("index fits in a game word"),
                *lane_a,
            );
            e.mem.set_u32(
                a + 0x10 + 4 * u32::try_from(i).expect("index fits in a game word"),
                *lane_b,
            );
        }
        typed_call!(
            FAMILY,
            0x00d2_6230,
            crate::havok::bounds::calc_aabb(
                e,
                Ptr::new(transform),
                Ptr::new(a),
                Ptr::new(a + 0x10),
                0.0f32,
                aabb
            )
        );
    });
}

// Typed from 00e367d0
pub fn update_wheel_state(
    e: &mut Engine,
    this: Ptr<HkpVehicleLinearCastWheelCollide>,
    instance: Ptr,
    wheel_word: u32,
) {
    let wheel = wheel_word & 0xff;
    let instance_at = instance.addr();
    let info = e
        .mem
        .u32(instance_at + 0x48)
        .wrapping_add(wheel.wrapping_mul(WHEEL_INFO_SIZE));
    let states = e
        .get(this, HkpVehicleLinearCastWheelCollide::m_wheel_states)
        .addr();
    let state = states.wrapping_add(wheel.wrapping_mul(STATE_SIZE));
    let body = e.mem.u32(instance_at + 0x18);
    e.with_stack(0x10, |e, quaternion| {
        typed_call!(
            FAMILY,
            0x00c6_6320,
            crate::havok::maths::quaternion_set_mul(
                e,
                quaternion,
                Ptr::new(body + 0x160),
                Ptr::new(info + 0xb0)
            )
        );
        typed_call!(
            FAMILY,
            0x00cb_2d90,
            crate::havok::maths::rotation_from_quaternion(e, Ptr::new(state + 0x10), quaternion)
        );
    });
    copy_vector(e, info + 0x50, state + 0x40);
    let suspension = e.mem.u32(e.mem.u32(instance_at + 0x34) + 8);
    let f = e.mem.f32(
        suspension
            .wrapping_add(wheel.wrapping_mul(SUSPENSION_SIZE))
            .wrapping_add(0x20),
    );
    let direction = lanes(e, info + 0x80);
    let origin = lanes(e, info + 0x50);
    for (i, lane) in direction.iter().enumerate() {
        let value = f * lane + origin[i];
        e.mem.set_f32(
            state + 0x50 + 4 * u32::try_from(i).expect("index fits in a game word"),
            value,
        );
    }
}

// Typed from 00e36870
pub fn add_to_world(e: &mut Engine, this: Ptr<HkpVehicleLinearCastWheelCollide>, world: Ptr) {
    let count = e.get(this, HkpVehicleLinearCastWheelCollide::m_wheel_states_size);
    for index in 0..count {
        let states = e
            .get(this, HkpVehicleLinearCastWheelCollide::m_wheel_states)
            .addr();
        let phantom = e
            .mem
            .u32(states.wrapping_add((index as u32).wrapping_mul(STATE_SIZE)));
        typed_call!(
            FAMILY,
            0x00c9_36a0,
            crate::havok::hkpworld_f::add_phantom(e, world, phantom)
        );
    }
}

// Typed from 00e368a0
pub fn remove_from_world(e: &mut Engine, this: Ptr<HkpVehicleLinearCastWheelCollide>) {
    let count = e.get(this, HkpVehicleLinearCastWheelCollide::m_wheel_states_size);
    for index in 0..count {
        let states = e
            .get(this, HkpVehicleLinearCastWheelCollide::m_wheel_states)
            .addr();
        let phantom = e
            .mem
            .u32(states.wrapping_add((index as u32).wrapping_mul(STATE_SIZE)));
        let world = e.mem.u32(phantom + 8);
        typed_call!(
            FAMILY,
            0x00c9_2c70,
            crate::havok::hkpworld_h::remove_phantom(e, Ptr::new(world), phantom)
        );
    }
}

// Typed from 00e368d0
pub fn set_collision_filter_info(
    e: &mut Engine,
    this: Ptr<HkpVehicleLinearCastWheelCollide>,
    info: u32,
) {
    let count = e.get(this, HkpVehicleLinearCastWheelCollide::m_wheel_states_size);
    e.set(
        this,
        HkpVehicleLinearCastWheelCollide::m_collision_filter_info,
        info,
    );
    for index in 0..count {
        let states = e
            .get(this, HkpVehicleLinearCastWheelCollide::m_wheel_states)
            .addr();
        let phantom = e
            .mem
            .u32(states.wrapping_add((index as u32).wrapping_mul(STATE_SIZE)));
        if phantom != 0 {
            e.mem.set_u32(phantom + 0x2c, info);
        }
    }
}

// Typed from 00e36900
pub fn center_wheel_contact_point(
    e: &mut Engine,
    this: Ptr<HkpVehicleLinearCastWheelCollide>,
    _unused_1: u32,
    wheel_word: u32,
    point: Ptr,
) {
    let wheel = wheel_word & 0xff;
    let states = e
        .get(this, HkpVehicleLinearCastWheelCollide::m_wheel_states)
        .addr();
    let transform = states
        .wrapping_add(wheel.wrapping_mul(STATE_SIZE))
        .wrapping_add(0x10);
    e.with_stack(0x20, |e, vectors| {
        let a = vectors.addr();
        let b = a + 0x10;
        typed_call!(
            FAMILY,
            0x00c7_f690,
            crate::havok::sdk::hkvector4::set_transformed_inverse_pos(
                e,
                Ptr::new(a),
                Ptr::new(transform),
                point
            )
        );
        e.mem.set_f32(a + 8, 0.0);
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(b),
                Ptr::new(transform),
                Ptr::new(a)
            )
        );
        copy_vector(e, b, point.addr());
    });
}

// Typed from 00e36950
pub fn update_before_collision_detection(
    e: &mut Engine,
    this: Ptr<HkpVehicleLinearCastWheelCollide>,
    instance: Ptr,
) {
    let count = e.get(this, HkpVehicleLinearCastWheelCollide::m_wheel_states_size);
    if count <= 0 {
        return;
    }
    let mut wheel = 0u8;
    e.with_stack(0x20, |e, aabb| loop {
        let wheel_word = u32::from(wheel);
        typed_call!(
            FAMILY,
            0x00e3_67d0,
            crate::havok::scene_ops::hkpvehiclelinearcastwheelcollide::update_wheel_state(
                e,
                this.cast(),
                instance,
                wheel_word
            )
        );
        typed_call!(
            FAMILY,
            0x00e3_6700,
            crate::havok::scene_ops::hkpvehiclelinearcastwheelcollide::calc_aabb_of_wheel(
                e,
                this.cast(),
                instance,
                wheel_word,
                aabb
            )
        );
        let states = e
            .get(this, HkpVehicleLinearCastWheelCollide::m_wheel_states)
            .addr();
        let phantom = e
            .mem
            .u32(states.wrapping_add(wheel_word.wrapping_mul(STATE_SIZE)));
        typed_call!(
            FAMILY,
            0x00cf_24a0,
            crate::havok::sdk::hkpaabbphantom::hkp_aabb_phantom_set_aabb(
                e,
                Ptr::new(phantom),
                aabb
            )
        );
        wheel = wheel.wrapping_add(1);
        if i32::from(wheel) >= count {
            break;
        }
    });
}

// Typed from 00e369d0
pub fn cast_single_wheel(
    e: &mut Engine,
    this: Ptr<HkpVehicleLinearCastWheelCollide>,
    found: Ptr,
    _unused_1: u32,
    wheel_word: u32,
    hit: Ptr,
) -> Ptr {
    let wheel = wheel_word & 0xff;
    let states = e
        .get(this, HkpVehicleLinearCastWheelCollide::m_wheel_states)
        .addr();
    let state = states.wrapping_add(wheel.wrapping_mul(STATE_SIZE));
    let hit_found = e.with_stack(0x100, |e, frame| {
        let at = frame.addr();
        let collidable = at + 0xb0;
        let input = at + 0x10;
        let collector = at + 0x30;
        let shape = e.mem.u32(state + 4);
        e.call(
            COLLIDABLE_CONSTRUCTOR,
            &args![collidable, shape, state + 0x10, 0u32],
        );
        let filter = e.get(
            this,
            HkpVehicleLinearCastWheelCollide::m_collision_filter_info,
        );
        e.mem.set_u32(collidable + 0x1c, filter);
        copy_vector(e, state + 0x50, input);
        let penetration = e.get(
            this,
            HkpVehicleLinearCastWheelCollide::m_max_extra_penetration,
        );
        e.mem.set_f32(input + 0x10, x87_quiet(penetration));
        let tolerance = e.get(
            this,
            HkpVehicleLinearCastWheelCollide::m_start_point_tolerance,
        );
        e.mem.set_f32(input + 0x14, x87_quiet(tolerance));
        let distance = x87_quiet_bits(e.mem.u32(COLLECTOR_DISTANCE));
        e.mem.set_u32(collector + 0x2c, distance);
        e.mem.set_u32(collector + 4, distance);
        e.mem.set_u32(collector, COLLECTOR_VTABLE);
        e.mem.set_u32(collector + 0x30, 0);
        let phantom = e.mem.u32(state);
        typed_call!(
            FAMILY,
            0x00cf_2880,
            crate::havok::sdk::hkpaabbphantom::hkp_aabb_phantom_linear_cast(
                e,
                Ptr::new(phantom),
                collidable,
                Ptr::new(input),
                collector,
                0u32
            )
        );
        let hit_found = e.mem.u32(collector + 0x30) != 0;
        if hit_found {
            e.call(ROOT_CD_POINT_ASSIGN, &args![hit, collector + 0x10]);
        }
        hit_found
    });
    e.mem.set_u8(found.addr(), u8::from(hit_found));
    found
}

// Typed from 00e36aa0
pub fn wheel_collide_callback(
    e: &mut Engine,
    this: Ptr<HkpVehicleLinearCastWheelCollide>,
    instance: Ptr,
    wheel_word: u32,
    point: Ptr,
) {
    typed_call!(
        FAMILY,
        0x00e3_6900,
        crate::havok::scene_ops::hkpvehiclelinearcastwheelcollide::center_wheel_contact_point(
            e,
            this.cast(),
            instance.addr(),
            wheel_word,
            point
        )
    );
}

// Typed from 00e36ab0
pub fn get_phantoms(e: &mut Engine, this: Ptr<HkpVehicleLinearCastWheelCollide>, array: Ptr) {
    let count = e.get(this, HkpVehicleLinearCastWheelCollide::m_wheel_states_size);
    let array_at = array.addr();
    for index in 0..count {
        let states = e
            .get(this, HkpVehicleLinearCastWheelCollide::m_wheel_states)
            .addr();
        let phantom = e
            .mem
            .u32(states.wrapping_add((index as u32).wrapping_mul(STATE_SIZE)));
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let capacity = e.mem.u32(array_at + 8) & 0x3fff_ffff;
        if e.mem.u32(array_at + 4) == capacity {
            let allocator = e.mem.u32(router + 0x10);
            typed_call!(
                FAMILY,
                0x00c9_0940,
                crate::havok::world::reserve_more(e, Ptr::new(allocator), array, 4u32 as i32)
            );
        }
        let size = e.mem.u32(array_at + 4);
        let data = e.mem.u32(array_at);
        e.mem
            .set_u32(data.wrapping_add(size.wrapping_mul(4)), phantom);
        e.mem.set_u32(array_at + 4, size.wrapping_add(1));
    }
}

// Typed from 00e36b20
pub fn construct(
    e: &mut Engine,
    this: Ptr<HkpVehicleLinearCastWheelCollide>,
) -> Ptr<HkpVehicleLinearCastWheelCollide> {
    let at = this.addr();
    let tolerance = x87_quiet_bits(e.mem.u32(INITIAL_TOLERANCE));
    e.mem.set_u32(at, VTABLE);
    e.mem.set_u16(at + 6, 1);
    e.mem.set_u32(at + 0x18, 0x8000_0000);
    e.mem.set_u32(at + 0x10, 0);
    e.mem.set_u32(at + 0x14, 0);
    e.mem.set_u16(at + 0x22, 1);
    e.mem.set_u32(at + 0x24, LISTENER_BASE_VTABLE_FIRST);
    e.mem.set_u32(at + 0x1c, LISTENER_VTABLE);
    e.mem.set_u32(at + 0x24, LISTENER_BASE_VTABLE);
    e.mem.set_u32(at + 0x2c, tolerance);
    e.mem.set_u32(at + 0x30, tolerance);
    e.mem.set_u8(at + 8, 0);
    e.mem.set_u8(at + 9, 2);
    this
}

// Typed from 00e36b80
pub fn destructor(e: &mut Engine, this: Ptr<HkpVehicleLinearCastWheelCollide>) {
    let at = this.addr();
    let count = e.get(this, HkpVehicleLinearCastWheelCollide::m_wheel_states_size);
    e.mem.set_u32(at, VTABLE);
    for index in 0..count {
        let states = e
            .get(this, HkpVehicleLinearCastWheelCollide::m_wheel_states)
            .addr();
        let state = states.wrapping_add((index as u32).wrapping_mul(STATE_SIZE));
        let shape = e.mem.u32(state + 4);
        e.call(REMOVE_REFERENCE, &args![shape]);
        let phantom = e.mem.u32(state);
        if e.mem.u16(at + 4) != 0 && e.mem.u16(phantom.wrapping_add(4)) != 0 {
            typed_call!(
                FAMILY,
                0x00d0_7c80,
                crate::havok::sdk::hkpphantom::hkp_phantom_remove_phantom_overlap_listener(
                    e,
                    Ptr::new(phantom),
                    overlap_listener(at)
                )
            );
        }
        e.call(REMOVE_REFERENCE, &args![phantom]);
    }
    e.call(LISTENER_DESTRUCTOR, &args![at + 0x1c]);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.get(
        this,
        HkpVehicleLinearCastWheelCollide::m_wheel_states_capacity_and_flags,
    );
    e.set(
        this,
        HkpVehicleLinearCastWheelCollide::m_wheel_states_size,
        0,
    );
    if (capacity as i32) >= 0 {
        let data = e
            .get(this, HkpVehicleLinearCastWheelCollide::m_wheel_states)
            .addr();
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & 0x3fff_ffff).wrapping_mul(STATE_SIZE)],
        );
    }
    e.set(
        this,
        HkpVehicleLinearCastWheelCollide::m_wheel_states,
        Ptr::new(0),
    );
    e.set(
        this,
        HkpVehicleLinearCastWheelCollide::m_wheel_states_capacity_and_flags,
        0x8000_0000,
    );
    e.mem.set_u32(at, BASE_VTABLE);
}

// Typed from 00e36cc0
pub fn init(e: &mut Engine, this: Ptr<HkpVehicleLinearCastWheelCollide>, instance: Ptr) {
    let at = this.addr();
    let instance_at = instance.addr();
    let data = e.mem.u32(instance_at + 0x1c);
    let count = u32::from(e.mem.u8(data + 0x20));
    if e.get(this, HkpVehicleLinearCastWheelCollide::m_wheel_states_size) == 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = (e.get(
            this,
            HkpVehicleLinearCastWheelCollide::m_wheel_states_capacity_and_flags,
        ) & 0x3fff_ffff) as i32;
        if capacity < count as i32 {
            let doubled = capacity.wrapping_add(capacity);
            let wanted = if (count as i32) < doubled {
                doubled
            } else {
                count as i32
            };
            typed_call!(
                FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(at + 0x10),
                    wanted,
                    STATE_SIZE as i32
                )
            );
        }
        e.set(
            this,
            HkpVehicleLinearCastWheelCollide::m_wheel_states_size,
            count as i32,
        );
        let mut wheel = 0u8;
        if count != 0 {
            loop {
                let params = e.mem.u32(e.mem.u32(instance_at + 0x1c) + 0x8c);
                let entry = params.wrapping_add(u32::from(wheel).wrapping_mul(WHEEL_PARAMS_SIZE));
                let radius = x87_quiet(e.mem.f32(entry));
                let states = e
                    .get(this, HkpVehicleLinearCastWheelCollide::m_wheel_states)
                    .addr();
                let state = states.wrapping_add(u32::from(wheel).wrapping_mul(STATE_SIZE));
                let width = x87_quiet(e.mem.f32(entry + 8));
                let shape = typed_call!(
                    FAMILY,
                    0x00e3_6120,
                    crate::havok::scene_ops::hkpvehiclelinearcastwheelcollide::create_wheel_shape(
                        e,
                        this.cast(),
                        width,
                        radius
                    )
                );
                e.mem.set_u32(state + 4, shape);
                wheel = wheel.wrapping_add(1);
                if u32::from(wheel) >= count {
                    break;
                }
            }
        }
    }
    let chassis = e.mem.u32(instance_at + 0x18);
    e.set(
        this,
        HkpVehicleLinearCastWheelCollide::m_chassis,
        Ptr::new(chassis.wrapping_add(0x10)),
    );
    let mut wheel = 0u8;
    if count == 0 {
        return;
    }
    loop {
        let wheel_word = u32::from(wheel);
        typed_call!(
            FAMILY,
            0x00e3_67d0,
            crate::havok::scene_ops::hkpvehiclelinearcastwheelcollide::update_wheel_state(
                e,
                this.cast(),
                instance,
                wheel_word
            )
        );
        e.with_stack(0x20, |e, aabb| {
            typed_call!(
                FAMILY,
                0x00e3_6700,
                crate::havok::scene_ops::hkpvehiclelinearcastwheelcollide::calc_aabb_of_wheel(
                    e,
                    this.cast(),
                    instance,
                    wheel_word,
                    aabb
                )
            );
            let block = allocate_object(e, 0xe0);
            let filter = e.get(
                this,
                HkpVehicleLinearCastWheelCollide::m_collision_filter_info,
            );
            let phantom = typed_call!(
                FAMILY,
                0x00cf_2cb0,
                crate::havok::dispatch_ops::hkpaabbphantom::hkp_aabb_phantom_construct(
                    e,
                    Ptr::new(block),
                    aabb,
                    filter
                )
            )
            .addr();
            let states = e
                .get(this, HkpVehicleLinearCastWheelCollide::m_wheel_states)
                .addr();
            let state = states.wrapping_add(wheel_word.wrapping_mul(STATE_SIZE));
            e.mem.set_u32(state, phantom);
            let phantom = e.mem.u32(state);
            typed_call!(
                FAMILY,
                0x00d0_7de0,
                crate::havok::sdk::hkpphantom::hkp_phantom_add_phantom_overlap_listener(
                    e,
                    Ptr::new(phantom),
                    overlap_listener(at)
                )
            );
        });
        wheel = wheel.wrapping_add(1);
        if u32::from(wheel) >= count {
            break;
        }
    }
}

// Typed from 00e36e20
pub fn clone_wheel_collide(
    e: &mut Engine,
    this: Ptr<HkpVehicleLinearCastWheelCollide>,
    body: Ptr,
    phantoms: Ptr,
) -> Ptr<HkpVehicleLinearCastWheelCollide> {
    let at = this.addr();
    let block = allocate_object(e, 0x34);
    let clone = e
        .call(CONSTRUCT, &args![block])
        .ptr::<HkpVehicleLinearCastWheelCollide>();
    let count = e.get(this, HkpVehicleLinearCastWheelCollide::m_wheel_states_size);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = (e.get(
        clone,
        HkpVehicleLinearCastWheelCollide::m_wheel_states_capacity_and_flags,
    ) & 0x3fff_ffff) as i32;
    if capacity < count {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if count < doubled { doubled } else { count };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(clone.addr() + 0x10),
                wanted,
                STATE_SIZE as i32
            )
        );
    }
    e.set(
        clone,
        HkpVehicleLinearCastWheelCollide::m_wheel_states_size,
        count,
    );
    for index in 0..count {
        let offset = (index as u32).wrapping_mul(STATE_SIZE);
        let new_state = e
            .get(clone, HkpVehicleLinearCastWheelCollide::m_wheel_states)
            .addr()
            .wrapping_add(offset);
        let old_state = e
            .get(this, HkpVehicleLinearCastWheelCollide::m_wheel_states)
            .addr()
            .wrapping_add(offset);
        let shape = e.mem.u32(old_state + 4);
        e.mem.set_u32(new_state + 4, shape);
        e.call(ADD_REFERENCE, &args![shape]);
        let phantom_data = e.mem.u32(phantoms.addr());
        let phantom = e
            .mem
            .u32(phantom_data.wrapping_add((index as u32).wrapping_mul(4)));
        e.mem.set_u32(new_state, phantom);
        e.call(ADD_REFERENCE, &args![phantom]);
        typed_call!(
            FAMILY,
            0x00d0_7c80,
            crate::havok::sdk::hkpphantom::hkp_phantom_remove_phantom_overlap_listener(
                e,
                Ptr::new(phantom),
                overlap_listener(at)
            )
        );
        typed_call!(
            FAMILY,
            0x00d0_7de0,
            crate::havok::sdk::hkpphantom::hkp_phantom_add_phantom_overlap_listener(
                e,
                Ptr::new(phantom),
                overlap_listener(clone.addr())
            )
        );
        e.set(
            clone,
            HkpVehicleLinearCastWheelCollide::m_chassis,
            Ptr::new(body.addr().wrapping_add(0x10)),
        );
    }
    let filter = e.get(
        this,
        HkpVehicleLinearCastWheelCollide::m_collision_filter_info,
    );
    e.set(
        clone,
        HkpVehicleLinearCastWheelCollide::m_collision_filter_info,
        filter,
    );
    let penetration = e.get(
        this,
        HkpVehicleLinearCastWheelCollide::m_max_extra_penetration,
    );
    e.set(
        clone,
        HkpVehicleLinearCastWheelCollide::m_max_extra_penetration,
        x87_quiet(penetration),
    );
    let tolerance = e.get(
        this,
        HkpVehicleLinearCastWheelCollide::m_start_point_tolerance,
    );
    e.set(
        clone,
        HkpVehicleLinearCastWheelCollide::m_start_point_tolerance,
        x87_quiet(tolerance),
    );
    clone
}
