use super::store_vec;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

const QUEUE: u32 = 0x50;
const RELEASE_REFERENCE: u32 = 0x00c9_05b0;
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
const LISTENERS: u32 = 0x14;
const LISTENER_COUNT: u32 = 0x18;
const BALL_GUN_NAME: u32 = 0x010e_c198;
const BALL_GUN_VTABLE: u32 = 0x010e_c174;
const BASE_CONSTRUCT: u32 = 0x00e4_6660;
const BULLET_MASS: u32 = 0x28;
const BULLET_VALUE: u32 = 0x2c;
const CONSTANT_MASS: u32 = 0x0101_b268;
const CONSTANT_RADIUS: u32 = 0x0101_df44;
const CONSTANT_SPEED: u32 = 0x0104_ef80;
const MAX_BULLETS: u32 = 0x30;
const MUZZLE_OFFSET: u32 = 0x40;
const MUZZLE_SPEED: u32 = 0x24;
const QUEUE_CONSTRUCT: u32 = 0x00e4_6e80;
const QUEUE_SET_CAPACITY: u32 = 0x00e4_5460;
const SPHERE_RADIUS: u32 = 0x20;
const STRING_ASSIGN: u32 = 0x00cb_0c10;
fn allocate(e: &mut Engine, size: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    e.vcall(allocator, 4, &args![size]).u32()
}
fn copy_float_bits(e: &Engine, addr: u32) -> u32 {
    x87_quiet_bits(e.mem.u32(addr))
}

// Typed from 00e46ea0
pub fn hkp_ball_gun_reset(e: &mut Engine, this: Ptr, world: u32) {
    let this = this.addr();
    // The exe passes the address of its own argument slot as the result slot.
    e.with_stack(4, |e, out| loop {
        let queue = e.mem.u32(this + QUEUE);
        if e.mem.u32(queue + 0x10) == 0 {
            break;
        }
        let body = queue_pop_front(e, queue);
        notify_listeners_backwards(e, this, 0x10, body);
        if e.mem.u32(body + 8) == world {
            typed_call!(
                FAMILY,
                0x00c9_1620,
                crate::havok::hkpworld_i::remove_entity(e, Ptr::new(world), out, Ptr::new(body))
            );
        }
        e.call(RELEASE_REFERENCE, &args![body]);
    });
}

// Typed from 00e46f90
pub fn hkp_ball_gun_construct(e: &mut Engine, this: Ptr, max_bullets: u32) -> Ptr {
    let gun = this.addr();
    e.call(BASE_CONSTRUCT, &args![this]);
    let radius = copy_float_bits(e, CONSTANT_RADIUS);
    e.mem.set_u32(gun + SPHERE_RADIUS, radius);
    let speed = copy_float_bits(e, CONSTANT_SPEED);
    e.mem.set_u32(gun + MUZZLE_SPEED, speed);
    let mass = copy_float_bits(e, CONSTANT_MASS);
    e.mem.set_u32(gun + BULLET_MASS, mass);
    e.mem.set_u32(gun, BALL_GUN_VTABLE);
    e.mem.set_u32(gun + BULLET_VALUE, mass);
    e.mem.set_u32(gun + MAX_BULLETS, max_bullets);
    store_vec(e, gun + MUZZLE_OFFSET, [0.0; 4]);
    e.mem.set_u8(gun + 8, 1);
    e.call(STRING_ASSIGN, &args![gun + 0xc, BALL_GUN_NAME]);
    let block = allocate(e, 0x14);
    let queue = if block != 0 {
        e.call(QUEUE_CONSTRUCT, &args![block]).u32()
    } else {
        0
    };
    e.mem.set_u32(gun + QUEUE, queue);
    e.call(QUEUE_SET_CAPACITY, &args![queue, max_bullets]);
    this
}
