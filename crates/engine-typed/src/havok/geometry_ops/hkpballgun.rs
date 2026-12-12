use super::{load_vec, store_vec};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BODY_INFO_CONSTRUCT: u32 = 0x00cf_5ea0;
const BULLET_MASS: u32 = 0x28;
const BULLET_VALUE: u32 = 0x2c;
const CONSTANT_BODY_A: u32 = 0x0101_3ea4;
const CONSTANT_BODY_B: u32 = 0x0102_31a8;
const CONSTANT_RADIUS: u32 = 0x0101_df44;
const LISTENERS: u32 = 0x14;
const LISTENER_COUNT: u32 = 0x18;
const MAX_BULLETS: u32 = 0x30;
const MUZZLE_OFFSET: u32 = 0x40;
const MUZZLE_SPEED: u32 = 0x24;
const QUEUE: u32 = 0x50;
const QUEUE_SET_CAPACITY: u32 = 0x00e4_5460;
const RELEASE_REFERENCE: u32 = 0x00c9_05b0;
const RIGID_BODY_CONSTRUCT: u32 = 0x00ca_8c90;
const SET_SHAPE_MASS_PROPERTIES: u32 = 0x00cf_07a0;
const SPHERE_CONSTRUCT: u32 = 0x00cd_8160;
const SPHERE_RADIUS: u32 = 0x20;
const TARGET_DISTANCE: u32 = 0x0102_226c;
fn allocate(e: &mut Engine, size: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    e.vcall(allocator, 4, &args![size]).u32()
}
fn copy_float_bits(e: &Engine, addr: u32) -> u32 {
    x87_quiet_bits(e.mem.u32(addr))
}
fn notify_listeners_backwards(e: &mut Engine, this: u32, slot: u32, body: u32) {
    let mut index = e.mem.i32(this + LISTENER_COUNT).wrapping_sub(1);
    while index >= 0 {
        let array = e.mem.u32(this + LISTENERS);
        let listener = e.mem.u32(array + (index as u32).wrapping_mul(4));
        e.vcall(listener, slot, &args![body]);
        index = index.wrapping_sub(1);
    }
}
fn queue_pop_front(e: &mut Engine, queue: u32) -> u32 {
    let head = e.mem.u32(queue + 8);
    let data = e.mem.u32(queue);
    let body = e.mem.u32(data + head * 4);
    let head = head.wrapping_add(1);
    e.mem.set_u32(queue + 8, head);
    if head == e.mem.u32(queue + 4) {
        e.mem.set_u32(queue + 8, 0);
    }
    let count = e.mem.u32(queue + 0x10).wrapping_sub(1);
    e.mem.set_u32(queue + 0x10, count);
    body
}
fn remove_and_release(e: &mut Engine, world: u32, body: u32, out: u32) {
    typed_call!(
        FAMILY,
        0x00c9_1620,
        crate::havok::hkpworld_i::remove_entity(e, Ptr::new(world), Ptr::new(out), Ptr::new(body))
    );
    e.call(RELEASE_REFERENCE, &args![body]);
}
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}

type Vec4 = [f32; 4];

// Typed from 00e470d0
pub fn hkp_ball_gun_fire_gun(e: &mut Engine, this: Ptr, world: u32, matrix: Ptr) {
    let gun = this.addr();
    e.with_stack(0x160, |e, frame| {
        let f = frame.addr();
        // Frame (offsets from the aligned frame base): `+0x14` from, `+0x24`
        // direction, `+0x34` position, `+0x44` to, `+0x54` hit copy,
        // `+0x64` body description (0xc0 bytes), `+0x124` hit.
        let from = f + 0x14;
        let direction_slot = f + 0x24;
        let position_slot = f + 0x34;
        let to = f + 0x44;
        let hit_copy = f + 0x54;
        let info = f + 0x64;
        let hit = f + 0x124;

        let direction = load_vec(e, matrix.addr());
        let position = load_vec(e, matrix.addr() + 0x30);
        let distance: f32 = e.global(TARGET_DISTANCE);
        let splat = [distance; 4];
        store_vec(e, position_slot, position);
        let sum: Vec4 = std::array::from_fn(|lane| position[lane] + direction[lane]);
        let far: Vec4 = std::array::from_fn(|lane| splat[lane] * direction[lane] + sum[lane]);
        store_vec(e, direction_slot, direction);
        store_vec(e, from, sum);
        store_vec(e, to, far);

        e.call(BODY_INFO_CONSTRUCT, &args![info]);
        let sphere_block = allocate(e, 0x20);
        e.mem.set_u16(sphere_block + 4, 0x20);
        let radius = copy_float_bits(e, gun + SPHERE_RADIUS);
        let shape = e.call(SPHERE_CONSTRUCT, &args![sphere_block, radius]).u32();
        let mass_bits = copy_float_bits(e, gun + BULLET_MASS);
        e.mem.set_u32(info + 0x90, mass_bits);
        let constant_a = copy_float_bits(e, CONSTANT_BODY_A);
        e.mem.set_u32(info + 0xb0, constant_a);
        e.mem.set_u32(info + 4, shape);
        let radius_default = copy_float_bits(e, CONSTANT_RADIUS);
        e.mem.set_u32(info + 0xa4, radius_default);
        e.mem.set_u8(info + 0xb7, 6);
        e.mem.set_u8(info + 0xb4, 2);
        e.mem.set_f32(info + 0xa0, 1.0);
        // `FLD mass; FADD ST0,ST0; FSTP` then `FLD; FSTP` into the argument slot.
        let mass = f64::from(f32::from_bits(mass_bits));
        let double_mass = x87_quiet(crate::native::to_float(mass + mass));
        e.mem.set_f32(f + 0x10, double_mass);
        let double_mass = x87_quiet(e.mem.f32(f + 0x10));
        e.call(SET_SHAPE_MASS_PROPERTIES, &args![shape, double_mass, info]);
        let mass_bits = copy_float_bits(e, gun + BULLET_MASS);
        e.mem.set_u32(info + 0x90, mass_bits);
        let muzzle = load_vec(e, gun + MUZZLE_OFFSET);
        e.mem.set_f32(info + 0x94, 0.0);
        let constant_b = copy_float_bits(e, CONSTANT_BODY_B);
        e.mem.set_u32(info + 0x98, constant_b);
        let radius = copy_float_bits(e, gun + SPHERE_RADIUS);
        let start: Vec4 = std::array::from_fn(|lane| muzzle[lane] + sum[lane]);
        store_vec(e, info + 0x10, start);
        let missed = typed_call!(FAMILY,0x00e4_64e0, crate::havok::geometry_ops::hkpfirstpersongun::hkp_first_person_gun_sweep_sphere(e, Ptr::new(world), Ptr::new(from), f32::from_bits(radius), Ptr::new(to), Ptr::new(hit)));
        if missed == 0 {
            let speed = copy_float_bits(e, gun + MUZZLE_SPEED);
            typed_call!(FAMILY,0x00e4_63d0, crate::havok::geometry_ops::hkpfirstpersongun::hkp_first_person_gun_calc_velocity_to_target(e, Ptr::new(info + 0x10), Ptr::new(hit), Ptr::new(world + 0x10), f32::from_bits(speed), Ptr::new(info + 0x30)));
        } else {
            let speed = e.mem.f32(gun + MUZZLE_SPEED);
            let velocity: Vec4 = std::array::from_fn(|lane| speed * direction[lane]);
            store_vec(e, info + 0x30, velocity);
        }
        copy_vec(e, hit, hit_copy);
        let mut index = 0;
        while index < e.mem.i32(gun + LISTENER_COUNT) {
            let array = e.mem.u32(gun + LISTENERS);
            let listener = e.mem.u32(array + (index as u32) * 4);
            e.vcall(listener, 0x14, &args![position_slot, hit_copy]);
            index += 1;
        }

        let body_block = allocate(e, 0x220);
        e.mem.set_u16(body_block + 4, 0x220);
        let body = e.call(RIGID_BODY_CONSTRUCT, &args![body_block, info]).u32();
        let shape = e.mem.u32(info + 4);
        e.call(RELEASE_REFERENCE, &args![shape]);
        let bullet_value = copy_float_bits(e, gun + BULLET_VALUE);
        e.mem.set_u32(body + 0x9c, bullet_value);
        let mut index = 0;
        while index < e.mem.i32(gun + LISTENER_COUNT) {
            let array = e.mem.u32(gun + LISTENERS);
            let listener = e.mem.u32(array + (index as u32) * 4);
            e.vcall(listener, 0xc, &args![body]);
            index += 1;
        }
        typed_call!(FAMILY,0x00c9_14d0, crate::havok::hkpworld_j::add_entity(e, Ptr::new(world), Ptr::new(body), 1u32));

        let queue = e.mem.u32(gun + QUEUE);
        let capacity = e.mem.i32(queue + 4);
        if e.mem.i32(queue + 0x10) >= capacity {
            let new_capacity = if capacity == 0 {
                8
            } else {
                capacity.wrapping_add(capacity)
            };
            e.call(QUEUE_SET_CAPACITY, &args![queue, new_capacity]);
        }
        if e.mem.u32(queue + 0xc) == e.mem.u32(queue + 4) {
            e.mem.set_u32(queue + 0xc, 0);
        }
        let tail = e.mem.u32(queue + 0xc);
        let data = e.mem.u32(queue);
        e.mem.set_u32(data + tail * 4, body);
        e.mem.set_u32(queue + 0xc, tail.wrapping_add(1));
        let count = e.mem.u32(queue + 0x10);
        e.mem.set_u32(queue + 0x10, count.wrapping_add(1));

        let queue = e.mem.u32(gun + QUEUE);
        if e.mem.i32(queue + 0x10) > e.mem.i32(gun + MAX_BULLETS) {
            let oldest = queue_pop_front(e, queue);
            notify_listeners_backwards(e, gun, 0x10, oldest);
            if e.mem.u32(oldest + 8) != 0 {
                remove_and_release(e, world, oldest, f + 0x13);
            } else {
                e.call(RELEASE_REFERENCE, &args![oldest]);
            }
        }
    });
}
