use super::{load_bits, load_vec, splat, store_vec, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
fn listener_address(this: u32) -> u32 {
    if this.wrapping_add(0x14) != 0 {
        this.wrapping_add(0x1c)
    } else {
        0
    }
}
const REJECT_CHASSIS_LISTENER_DESTRUCTOR: u32 = 0x00e3_60f0;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const WHEEL_COLLIDE_BASE_VTABLE: u32 = 0x0102_e388;
const WHEEL_COLLIDE_VTABLE: u32 = 0x010e_5ae4;

type Vec4 = [f32; 4];
fn maxps(dst: f32, src: f32) -> f32 {
    if dst > src {
        dst
    } else {
        src
    }
}
fn minps(dst: f32, src: f32) -> f32 {
    if dst < src {
        dst
    } else {
        src
    }
}

const NEGATIVE_ONE: u32 = 0x0101_a6b0;
fn addps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] + b[lane])
}
fn mulps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] * b[lane])
}
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[usize::from((imm >> shift) & 3)];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}

fn subps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] - b[lane])
}
fn sum_of_three(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}

fn store_bits(e: &mut Engine, addr: u32, v: [u32; 4]) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_u32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
const SIGN_MASK: u32 = 0x010c_44d0;
const ADD_REFERENCE: u32 = 0x00c9_0510;
// Typed from 00e41e70
pub fn hkp_vehicle_ray_cast_wheel_collide_update_before_collision_detection(
    e: &mut Engine,
    this: Ptr,
    vehicle: u32,
) {
    let t = this.addr();
    e.with_stack(0x30, |e, frame| {
        let aabb = frame.addr();
        e.vcall(t, 0x34, &args![vehicle, aabb]);
        let phantom = e.mem.u32(t + 0x10);
        typed_call!(
            FAMILY,
            0x00cf_24a0,
            crate::havok::sdk::hkpaabbphantom::hkp_aabb_phantom_set_aabb(
                e,
                Ptr::new(phantom),
                Ptr::new(aabb)
            )
        );
    });
}

// Typed from 00e41eb0
pub fn hkp_vehicle_ray_cast_wheel_collide_cast_single_wheel(
    e: &mut Engine,
    this: Ptr,
    wheel: u32,
    output: u32,
) {
    let t = this.addr();
    e.with_stack(0x30, |e, frame| {
        let input = frame.addr();
        copy_vec(e, wheel + 0x50, input);
        copy_vec(e, wheel + 0x60, input + 0x10);
        let filter = e.mem.u32(t + 0xc);
        e.mem.set_u32(input + 0x24, filter);
        e.mem.set_u8(input + 0x20, 1);
        let phantom = e.mem.u32(t + 0x10);
        typed_call!(
            FAMILY,
            0x00cf_26b0,
            crate::havok::sdk::hkpaabbphantom::hkp_aabb_phantom_cast_ray(
                e,
                Ptr::new(phantom),
                Ptr::new(input),
                Ptr::new(output)
            )
        );
    });
}

// Typed from 00e41ef0
pub fn hkp_vehicle_ray_cast_wheel_collide_add_to_world(e: &mut Engine, this: Ptr, world: u32) {
    let phantom = e.mem.u32(this.addr() + 0x10);
    typed_call!(
        FAMILY,
        0x00c9_36a0,
        crate::havok::hkpworld_f::add_phantom(e, Ptr::new(world), phantom)
    );
}

// Typed from 00e41f00
pub fn hkp_vehicle_ray_cast_wheel_collide_remove_from_world(e: &mut Engine, this: Ptr) {
    let phantom = e.mem.u32(this.addr() + 0x10);
    let world = e.mem.u32(phantom + 8);
    typed_call!(
        FAMILY,
        0x00c9_2c70,
        crate::havok::hkpworld_h::remove_phantom(e, Ptr::new(world), phantom)
    );
}

// Typed from 00e41f30
pub fn hkp_vehicle_ray_cast_wheel_collide_init(e: &mut Engine, this: Ptr, vehicle: u32) {
    let t = this.addr();
    e.with_stack(0x30, |e, frame| {
        let aabb = frame.addr();
        e.vcall(t, 0x34, &args![vehicle, aabb]);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let block = e.vcall(allocator, 4, &args![0xe0u32]).u32();
        e.mem.set_u16(block + 4, 0xe0);
        let filter = e.mem.u32(t + 0xc);
        let phantom = typed_call!(
            FAMILY,
            0x00cf_2cb0,
            crate::havok::dispatch_ops::hkpaabbphantom::hkp_aabb_phantom_construct(
                e,
                Ptr::new(block),
                Ptr::new(aabb),
                filter
            )
        )
        .addr();
        e.mem.set_u32(t + 0x10, phantom);
        let chassis = e.mem.u32(vehicle + 0x18);
        e.mem.set_u32(t + 0x20, chassis.wrapping_add(0x10));
        typed_call!(
            FAMILY,
            0x00d0_7de0,
            crate::havok::sdk::hkpphantom::hkp_phantom_add_phantom_overlap_listener(
                e,
                Ptr::new(phantom),
                listener_address(t)
            )
        );
    });
}

// Typed from 00e41fc0
pub fn hkp_vehicle_ray_cast_wheel_collide_destructor(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    e.mem.set_u32(t, WHEEL_COLLIDE_VTABLE);
    let phantom = e.mem.u32(t + 0x10);
    if phantom != 0 {
        if e.mem.u32(t + 0x20) != 0 {
            typed_call!(
                FAMILY,
                0x00d0_7c80,
                crate::havok::sdk::hkpphantom::hkp_phantom_remove_phantom_overlap_listener(
                    e,
                    Ptr::new(phantom),
                    listener_address(t)
                )
            );
        }
        e.call(REMOVE_REFERENCE, &args![phantom]);
    }
    e.call(
        REJECT_CHASSIS_LISTENER_DESTRUCTOR,
        &args![t.wrapping_add(0x14)],
    );
    e.mem.set_u32(t, WHEEL_COLLIDE_BASE_VTABLE);
}

// Typed from 00e42010
pub fn hkp_vehicle_ray_cast_wheel_collide_calc_wheels_aabb(
    e: &mut Engine,
    _this: Ptr,
    vehicle: u32,
    aabb: u32,
) {
    let first = e.mem.u32(vehicle + 0x48);
    let start = load_vec(e, first + 0x50);
    let end = load_vec(e, first + 0x60);
    let mut low = zip_with(start, end, minps);
    let mut high = zip_with(start, end, maxps);
    store_vec(e, aabb, low);
    store_vec(e, aabb + 0x10, high);
    let wheels = e.mem.i8(e.mem.u32(vehicle + 0x1c) + 0x20);
    if wheels > 1 {
        let mut index = 1i32;
        let mut offset = 0xe0u32;
        loop {
            let info = e.mem.u32(vehicle + 0x48).wrapping_add(offset);
            low = zip_with(low, load_vec(e, info + 0x60), minps);
            store_vec(e, aabb, low);
            low = zip_with(low, load_vec(e, info + 0x50), minps);
            store_vec(e, aabb, low);
            high = zip_with(high, load_vec(e, info + 0x60), maxps);
            store_vec(e, aabb + 0x10, high);
            high = zip_with(high, load_vec(e, info + 0x50), maxps);
            store_vec(e, aabb + 0x10, high);
            index += 1;
            offset = offset.wrapping_add(0xe0);
            let wheels = e.mem.i8(e.mem.u32(vehicle + 0x1c) + 0x20);
            if index >= i32::from(wheels) {
                break;
            }
        }
    }
}

// Typed from 00e420c0
pub fn hkp_vehicle_ray_cast_wheel_collide_collide_wheels(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    vehicle: u32,
    outputs: u32,
) {
    let t = this.addr();
    let wheels = e.mem.u8(e.mem.u32(vehicle + 0x1c) + 0x20);
    if wheels == 0 {
        return;
    }
    e.with_stack(0x60, |e, frame| {
        let ray = frame.addr();
        let mut index = 0u8;
        let mut offset = 0u32;
        let mut output = outputs;
        loop {
            e.mem.set_u32(ray + 0x10, 0x3f80_0000);
            e.mem.set_u32(ray + 0x14, 0xffff_ffff);
            e.mem.set_u32(ray + 0x20, 0xffff_ffff);
            e.mem.set_u32(ray + 0x40, 0);
            e.mem.set_u32(ray + 0x50, 0);
            let info = e.mem.u32(vehicle + 0x48).wrapping_add(offset);
            e.vcall(t, 0x38, &args![info, ray]);
            let word = u32::from(index);
            if e.mem.u32(ray + 0x50) == 0 {
                e.vcall(t, 0x40, &args![vehicle, word, output]);
            } else {
                e.vcall(t, 0x3c, &args![vehicle, word, ray, output]);
            }
            e.vcall(t, 0x2c, &args![vehicle, word, output]);
            offset = offset.wrapping_add(0xe0);
            index = index.wrapping_add(1);
            output = output.wrapping_add(0x60);
            if index >= wheels {
                break;
            }
        }
    });
}

// Typed from 00e42190
pub fn hkp_vehicle_ray_cast_wheel_collide_get_collision_output_from_cast_result(
    e: &mut Engine,
    _this: Ptr,
    vehicle: u32,
    wheel: u32,
    cast: u32,
    output: u32,
) {
    let index = wheel & 0xff;
    let data = e.mem.u32(vehicle + 0x1c);
    let holder = e.mem.u32(vehicle + 0x34);
    let rest_address = e
        .mem
        .u32(holder + 8)
        .wrapping_add(0x20)
        .wrapping_add(index.wrapping_mul(0x30));
    let rest = f32::from_bits(x87_quiet_bits(e.mem.u32(rest_address)));
    let info = e
        .mem
        .u32(vehicle + 0x48)
        .wrapping_add(index.wrapping_mul(0xe0));
    let normal = load_bits(e, cast);
    let tail = e.mem.u32(output + 0x1c);
    store_bits(e, output + 0x10, [normal[0], normal[1], normal[2], tail]);
    for word in 0..8 {
        let value = e.mem.u32(cast + 0x20 + 4 * word);
        e.mem.set_u32(output + 0x28 + 4 * word, value);
    }
    let collidable = e.mem.u32(cast + 0x50);
    let owner = if e.mem.u8(collidable + 0x18) == 1 {
        collidable.wrapping_add(i32::from(e.mem.i8(collidable + 0x10)) as u32)
    } else {
        0
    };
    e.mem.set_u32(output + 0x24, owner);
    let parameters = e.mem.u32(data + 0x8c);
    let base = f32::from_bits(x87_quiet_bits(
        e.mem.u32(parameters.wrapping_add(index.wrapping_mul(0x28))),
    ));
    let fraction = e.mem.f32(cast + 0x10);
    let scaled = crate::native::to_float((f64::from(base) + f64::from(rest)) * f64::from(fraction));
    let distance = crate::native::to_float(f64::from(scaled) - f64::from(base));
    e.mem.set_f32(output + 0x48, distance);
    let direction = load_vec(e, info + 0x80);
    let start = load_vec(e, info + 0x50);
    let position = addps(mulps(splat(scaled), direction), start);
    store_vec(e, output, position);
    e.mem.set_f32(output + 0x1c, distance);
    let owner_value = x87_quiet_bits(e.mem.u32(owner.wrapping_add(0x90)));
    e.mem.set_u32(output + 0x20, owner_value);
    let normal = load_vec(e, output + 0x10);
    let along = sum_of_three(mulps(normal, direction));
    let threshold = x87_quiet(e.mem.f32(data + 0x84));
    if -f64::from(threshold) > f64::from(along) {
        let ratio = crate::native::to_float(e.mem.f64(NEGATIVE_ONE) / f64::from(along));
        let chassis = e.mem.u32(vehicle + 0x18);
        let from_chassis = subps(position, load_vec(e, chassis + 0x140));
        let from_owner = subps(position, load_vec(e, owner.wrapping_add(0x140)));
        let owner_spin = load_vec(e, owner.wrapping_add(0x1c0));
        let chassis_spin = load_vec(e, chassis + 0x1c0);
        let owner_part = mulps(
            shufps(from_owner, from_owner, 0xc9),
            shufps(owner_spin, owner_spin, 0xd2),
        );
        let owner_other = mulps(
            shufps(from_owner, from_owner, 0xd2),
            shufps(owner_spin, owner_spin, 0xc9),
        );
        let owner_velocity = addps(
            subps(owner_other, owner_part),
            load_vec(e, owner.wrapping_add(0x1b0)),
        );
        let chassis_part = mulps(
            shufps(from_chassis, from_chassis, 0xd2),
            shufps(chassis_spin, chassis_spin, 0xc9),
        );
        let chassis_other = mulps(
            shufps(from_chassis, from_chassis, 0xc9),
            shufps(chassis_spin, chassis_spin, 0xd2),
        );
        let chassis_velocity = addps(
            subps(chassis_part, chassis_other),
            load_vec(e, chassis + 0x1b0),
        );
        let relative = mulps(subps(chassis_velocity, owner_velocity), normal);
        let speed = sum_of_three(relative);
        e.mem.set_f32(
            output + 0x4c,
            crate::native::to_float(f64::from(speed) * f64::from(ratio)),
        );
        e.mem.set_f32(output + 0x50, ratio);
    } else {
        e.mem.set_u32(output + 0x4c, 0);
        let threshold = x87_quiet(e.mem.f32(data + 0x84));
        e.mem.set_f32(
            output + 0x50,
            crate::native::to_float(1.0f64 / f64::from(threshold)),
        );
    }
}

// Typed from 00e423d0
pub fn hkp_vehicle_ray_cast_wheel_collide_get_collision_output_without_hit(
    e: &mut Engine,
    _this: Ptr,
    vehicle: u32,
    wheel: u32,
    output: u32,
) {
    let index = wheel & 0xff;
    let holder = e.mem.u32(vehicle + 0x34);
    let rest_address = e
        .mem
        .u32(holder + 8)
        .wrapping_add(0x20)
        .wrapping_add(index.wrapping_mul(0x30));
    let rest = x87_quiet_bits(e.mem.u32(rest_address));
    let info = e
        .mem
        .u32(vehicle + 0x48)
        .wrapping_add(index.wrapping_mul(0xe0));
    e.mem.set_u32(output + 0x24, 0);
    e.mem.set_u32(output + 0x48, rest);
    e.mem.set_u32(output + 0x4c, 0);
    copy_vec(e, info + 0x60, output);
    let mask = load_bits(e, SIGN_MASK);
    let direction = load_bits(e, info + 0x80);
    let tail = e.mem.u32(output + 0x1c);
    store_bits(
        e,
        output + 0x10,
        [
            direction[0] ^ mask[0],
            direction[1] ^ mask[1],
            direction[2] ^ mask[2],
            tail,
        ],
    );
    e.mem.set_u32(output + 0x20, 0);
    e.mem.set_u32(output + 0x50, 0x3f80_0000);
    e.mem.set_u32(output + 0x1c, rest);
}

// Typed from 00e42460
pub fn hkp_vehicle_ray_cast_wheel_collide_build_ray_cast_commands(
    e: &mut Engine,
    this: Ptr,
    vehicle: u32,
    info: u32,
    argument: u32,
    commands: u32,
    outputs: u32,
) -> i32 {
    let t = this.addr();
    let phantom = e.mem.u32(t + 0x10);
    e.vcall(phantom, 0x28, &args![]);
    let count = e.mem.i32(e.mem.u32(t + 0x10) + 0xd4);
    if count < 1 {
        return 0;
    }
    let wheels = e.mem.i8(e.mem.u32(vehicle + 0x1c) + 0x20);
    if wheels > 0 {
        let mut remaining = u32::from(wheels.to_le_bytes()[0]);
        let mut offset = 0u32;
        let mut command = commands;
        let mut output = outputs;
        loop {
            let first = e.mem.u32(vehicle + 0x48);
            copy_vec(e, first.wrapping_add(offset).wrapping_add(0x50), command);
            copy_vec(
                e,
                first.wrapping_add(offset).wrapping_add(0x60),
                command + 0x10,
            );
            let filter = e.mem.u32(t + 0xc);
            e.mem.set_u32(command + 0x20, filter);
            let linked = if info == 0 {
                0
            } else {
                info.wrapping_add(0x10)
            };
            e.mem.set_u32(command + 0x24, linked);
            let word = e.mem.u32(info.wrapping_add(0x20));
            e.mem.set_u32(command + 0x30, word);
            e.mem.set_u32(command + 0x34, argument);
            e.mem.set_u8(command + 0x4c, 0);
            let phantom_word = e.mem.u32(e.mem.u32(t + 0x10) + 0xd0);
            e.mem.set_u32(command + 0x38, phantom_word);
            e.mem.set_u32(command + 0x40, output);
            e.mem.set_u32(command + 0x3c, count as u32);
            e.mem.set_u32(command + 0x44, 1);
            e.mem.set_u32(command + 0x48, 0);
            offset = offset.wrapping_add(0xe0);
            command = command.wrapping_add(0x50);
            output = output.wrapping_add(0x60);
            remaining -= 1;
            if remaining == 0 {
                break;
            }
        }
    }
    i32::from(wheels)
}

// Typed from 00e42550
pub fn initialises_the_object(e: &mut Engine, this: Ptr) -> Ptr {
    let t = this.addr();
    e.mem.set_u16(t + 6, 1);
    e.mem.set_u32(t, WHEEL_COLLIDE_VTABLE);
    e.mem.set_u32(t + 0xc, 0);
    e.mem.set_u32(t + 0x10, 0);
    e.mem.set_u16(t + 0x1a, 1);
    e.mem.set_u32(t + 0x1c, 0x010c_925c);
    e.mem.set_u32(t + 0x14, 0x010d_ebf4);
    e.mem.set_u32(t + 0x1c, 0x010d_ebe4);
    e.mem.set_u8(t + 8, 0);
    e.mem.set_u8(t + 9, 1);
    this
}

// Typed from 00e42590
pub fn hkp_vehicle_ray_cast_wheel_collide_clone(
    e: &mut Engine,
    this: Ptr,
    body: u32,
    source: u32,
) -> Ptr {
    let t = this.addr();
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x24u32]).u32();
    e.mem.set_u16(block + 4, 0x24);
    let copy = typed_call!(
        FAMILY,
        0x00e4_2550,
        crate::havok::group_ops::hkpvehicleraycastwheelcollide::initialises_the_object(
            e,
            Ptr::new(block)
        )
    )
    .cast::<()>()
    .addr();
    let phantom = e.mem.u32(e.mem.u32(source));
    e.mem.set_u32(copy + 0x10, phantom);
    e.call(ADD_REFERENCE, &args![phantom]);
    typed_call!(
        FAMILY,
        0x00d0_7c80,
        crate::havok::sdk::hkpphantom::hkp_phantom_remove_phantom_overlap_listener(
            e,
            Ptr::new(phantom),
            listener_address(t)
        )
    );
    typed_call!(
        FAMILY,
        0x00d0_7de0,
        crate::havok::sdk::hkpphantom::hkp_phantom_add_phantom_overlap_listener(
            e,
            Ptr::new(phantom),
            listener_address(copy)
        )
    );
    e.mem.set_u32(copy + 0x20, body.wrapping_add(0x10));
    let filter = e.mem.u32(t + 0xc);
    e.mem.set_u32(copy + 0xc, filter);
    Ptr::new(copy)
}

// Typed from 00e42610
pub fn hkp_vehicle_ray_cast_wheel_collide_get_phantoms(e: &mut Engine, this: Ptr, array: u32) {
    let phantom = e.mem.u32(this.addr() + 0x10);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    if e.mem.u32(array + 4) == e.mem.u32(array + 8) & 0x3fff_ffff {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 4u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), phantom);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
