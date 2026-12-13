use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ACTION_NAME: u32 = 0x011b_1f3c;
const DAMPING_DEFAULT: u32 = 0x0101_6248;
const ELASTICITY_DEFAULT: u32 = 0x0101_7870;
const LIMIT_DEFAULT: u32 = 0x0101_ffc0;
const MAX_FORCE_DEFAULT: u32 = 0x0101_b2d0;
const MOUSE_SPRING_VTABLE: u32 = 0x010c_8e94;
const STRING_ASSIGN: u32 = 0x00cb_0c10;
const UNARY_ACTION_CONSTRUCT: u32 = 0x00d2_b260;
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn assign_words(e: &mut Engine, action: u32, allocator: u32, count: i32, source: u32) {
    let flags = e.mem.u32(action + 0x5c);
    let capacity = (flags & 0x3fff_ffff) as i32;
    if capacity < count {
        if (flags as i32) >= 0 {
            let data = e.mem.u32(action + 0x54);
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity as u32).wrapping_mul(4)],
            );
        }
        e.with_stack(4, |e, request| {
            e.mem.set_i32(request.addr(), count.wrapping_mul(4));
            let block = e.vcall(allocator, 0xc, &args![request]).u32();
            e.mem.set_u32(action + 0x54, block);
            let granted = e.mem.i32(request.addr());
            e.mem.set_i32(
                action + 0x5c,
                granted.wrapping_add((granted >> 31) & 3) >> 2,
            );
        });
    }
    let data = e.mem.u32(action + 0x54);
    e.mem.set_i32(action + 0x58, count);
    for index in 0..count.max(0) as u32 {
        let word = e.mem.u32(source + 4 * index);
        e.mem.set_u32(data + 4 * index, word);
    }
}
const COLLIDABLE_CONSTANT: u32 = 0x0101_2054;
const SPRING_SET_MOUSE_POSITION: u32 = 0x00cb_b150;
// Typed from 00cbb1b0
pub fn hkp_mouse_spring_action_set_max_relative_force(e: &mut Engine, this: Ptr, force: u32) {
    e.mem.set_u32(this.addr() + 0x48, x87_quiet_bits(force));
}

// Typed from 00cbb1c0
pub fn hkp_mouse_spring_action_entity_removed_callback(e: &mut Engine, this: Ptr, entity: u32) {
    typed_call!(
        FAMILY,
        0x00d2_b1f0,
        crate::havok::scene_ops::hkpunaryaction::entity_removed_callback(e, this.cast(), entity)
    );
    e.mem.set_u32(this.addr() + 0x18, 0);
}

// Typed from 00cbb4e0
pub fn hkp_mouse_spring_action_hkp_mouse_spring_action(
    e: &mut Engine,
    this: Ptr,
    entity: u32,
) -> Ptr {
    let base = this.addr();
    e.call(UNARY_ACTION_CONSTRUCT, &args![this, entity, 0u32]);
    for (offset, constant) in [
        (0x40, DAMPING_DEFAULT),
        (0x44, ELASTICITY_DEFAULT),
        (0x48, MAX_FORCE_DEFAULT),
        (0x4c, LIMIT_DEFAULT),
    ] {
        let bits = x87_quiet_bits(e.mem.u32(constant));
        e.mem.set_u32(base + offset, bits);
    }
    e.mem.set_u32(base, MOUSE_SPRING_VTABLE);
    e.mem.set_u32(base + 0x54, 0);
    e.mem.set_u32(base + 0x58, 0);
    e.mem.set_u32(base + 0x5c, 0x8000_0000);
    for offset in (0..0x20).step_by(4) {
        e.mem.set_u32(base + 0x20 + offset, 0);
    }
    e.mem.set_u32(base + 0x50, 0xffff_ffff);
    e.call(STRING_ASSIGN, &args![base + 0x14, ACTION_NAME]);
    this
}

// Typed from 00cbb790
pub fn hkp_mouse_spring_action_clone(
    e: &mut Engine,
    this: Ptr,
    first_array: Ptr,
    second_array: Ptr,
) -> u32 {
    let base = this.addr();
    if e.mem.u32(first_array.addr() + 4) != 1 || e.mem.u32(second_array.addr() + 4) != 0 {
        return 0;
    }
    let block_allocator = allocator(e);
    let block = e.vcall(block_allocator, 4, &args![0x60u32]).u32();
    e.mem.set_u16(block + 4, 0x60);
    let elements = e.mem.u32(first_array.addr());
    let entity = e.mem.u32(elements);
    let copy = typed_call!(FAMILY,0x00cb_b4e0, crate::havok::group_ops::hkpmousespringaction::hkp_mouse_spring_action_hkp_mouse_spring_action(e, Ptr::new(block), entity)).addr();
    for offset in (0..0x20).step_by(4) {
        let word = e.mem.u32(base + 0x20 + offset);
        e.mem.set_u32(copy + 0x20 + offset, word);
    }
    for offset in [0x40, 0x44, 0x48, 0x4c] {
        let bits = x87_quiet_bits(e.mem.u32(base + offset));
        e.mem.set_u32(copy + offset, bits);
    }
    let user_data = e.mem.u32(base + 0x10);
    e.mem.set_u32(copy + 0x10, user_data);
    let hit = e.mem.u32(base + 0x50);
    e.mem.set_u32(copy + 0x50, hit);
    let array_allocator = allocator(e);
    let count = e.mem.i32(base + 0x58);
    let source = e.mem.u32(base + 0x54);
    assign_words(e, copy, array_allocator, count, source);
    copy
}

// Typed from 00cbb8b0
pub fn hkp_mouse_spring_action_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    let base = this.addr();
    let array_allocator = allocator(e);
    let capacity_word = e.mem.u32(base + 0x5c);
    e.mem.set_u32(base + 0x58, 0);
    if (capacity_word as i32) >= 0 {
        let data = e.mem.u32(base + 0x54);
        e.vcall(
            array_allocator,
            0x10,
            &args![data, (capacity_word & 0x3fff_ffff).wrapping_mul(4)],
        );
    }
    e.mem.set_u32(base + 0x54, 0);
    e.mem.set_u32(base + 0x5c, 0x8000_0000);
    typed_call!(
        FAMILY,
        0x00d2_b2b0,
        crate::havok::scene_ops::hkpunaryaction::hkp_unary_action_destructor(e, this.cast())
    );
    if flags & 1 != 0 {
        let block_allocator = allocator(e);
        let size = u32::from(e.mem.u16(base + 4));
        e.vcall(block_allocator, 8, &args![this, size]);
    }
    this
}

// Typed from 00cd2d80
pub fn hkp_collidable_hkp_collidable(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base + 8, second);
    e.mem.set_u32(base, first);
    e.mem.set_u32(base + 0xc, 0);
    e.mem.set_u32(base + 4, 0xffff_ffff);
    e.mem.set_u8(base + 0x10, 0);
    e.mem.set_u8(base + 0x1a, 0xff);
    e.mem.set_u32(base + 0x14, 0);
    e.mem.set_u8(base + 0x18, third.to_le_bytes()[0]);
    e.mem.set_u32(base + 0x1c, 0);
    e.mem.set_u8(base + 0x19, 0x7f);
    typed_call!(
        FAMILY,
        0x00d0_1a60,
        crate::havok::scalar::hkp_collidable_bounding_volume_data_constructor(
            e,
            Ptr::new(base + 0x20)
        )
    );
    let constant = x87_quiet_bits(e.mem.u32(COLLIDABLE_CONSTANT));
    e.mem.set_u32(base + 0x4c, constant);
    e.mem.set_u8(base + 0x19, 0xec);
    e.mem.set_u8(base + 0x11, 0);
    e.mem.set_u16(base + 0x12, 0);
    this
}

// Typed from 00d66bf0
pub fn hkp_mouse_spring_action_set_mouse_position(e: &mut Engine, this: Ptr, position: u32) {
    let action = e.mem.u32(this.addr() + 0x2c);
    if action != 0 && e.mem.u32(action + 8) != 0 {
        e.call(SPRING_SET_MOUSE_POSITION, &args![action, position]);
    }
}
