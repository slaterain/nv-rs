use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ACTION_NAME: u32 = 0x011b_1f3c;
const COLLECTOR_CONSTANT: u32 = 0x0104_da48;
const COLLECTOR_VTABLE: u32 = 0x010c_476c;
const MAX_FORCE_DEFAULT: u32 = 0x0101_b2d0;
const MOUSE_SPRING_VTABLE: u32 = 0x010c_8e94;
const SPHERE_CONSTRUCT: u32 = 0x00cd_8160;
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
// Typed from 00cbb560
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hkp_mouse_spring_action_hkp_mouse_spring_action_ov2(
    e: &mut Engine,
    this: Ptr,
    first_vector: Ptr,
    second_vector: Ptr,
    first_float: u32,
    second_float: u32,
    third_float: u32,
    entity: u32,
    words: u32,
) -> Ptr {
    let base = this.addr();
    e.call(UNARY_ACTION_CONSTRUCT, &args![this, entity, 0u32]);
    e.mem.set_u32(base, MOUSE_SPRING_VTABLE);
    for offset in (0..0x10).step_by(4) {
        let first = e.mem.u32(first_vector.addr() + offset);
        e.mem.set_u32(base + 0x20 + offset, first);
        let second = e.mem.u32(second_vector.addr() + offset);
        e.mem.set_u32(base + 0x30 + offset, second);
    }
    e.mem.set_u32(base + 0x40, x87_quiet_bits(first_float));
    e.mem.set_u32(base + 0x44, x87_quiet_bits(second_float));
    e.mem.set_u32(base + 0x4c, x87_quiet_bits(third_float));
    e.mem.set_u32(base + 0x54, 0);
    let constant = x87_quiet_bits(e.mem.u32(MAX_FORCE_DEFAULT));
    e.mem.set_u32(base + 0x58, 0);
    e.mem.set_u32(base + 0x5c, 0x8000_0000);
    e.mem.set_u32(base + 0x48, constant);
    if words != 0 {
        let allocator = allocator(e);
        let count = e.mem.i32(words + 4);
        let source = e.mem.u32(words);
        assign_words(e, base, allocator, count, source);
    }
    let world = e.mem.u32(entity + 8);
    e.mem.set_u32(base + 0x50, 0xffff_ffff);
    if world != 0 {
        e.with_stack(0x190, |e, frame| {
            // Frame (offsets from the aligned frame base): `+0x10` a copy of the world's
            // words, `+0x60` the sphere shape, `+0x80` the transform (three columns and the
            // position), `+0xC0` the collector, `+0x140` the collidable.
            let f = frame.addr();
            let (copy, sphere, transform, collector, collidable) =
                (f + 0x10, f + 0x60, f + 0x80, f + 0xc0, f + 0x140);
            e.call(SPHERE_CONSTRUCT, &args![sphere, 1.0f32]);
            let identity = typed_call!(
                FAMILY,
                0x00cd_4b50,
                crate::havok::registry::hk_matrix3_get_identity(e)
            );
            for offset in (0..0x30).step_by(4) {
                let word = e.mem.u32(identity + offset);
                e.mem.set_u32(transform + offset, word);
            }
            for offset in (0..0x10).step_by(4) {
                let word = e.mem.u32(second_vector.addr() + offset);
                e.mem.set_u32(transform + 0x30 + offset, word);
            }
            typed_call!(
                FAMILY,
                0x00cd_2d80,
                crate::havok::group_ops::hkpmousespringaction::hkp_collidable_hkp_collidable(
                    e,
                    Ptr::new(collidable),
                    sphere,
                    transform,
                    0u32
                )
            );
            let constant = x87_quiet_bits(e.mem.u32(COLLECTOR_CONSTANT));
            let table = e.mem.u32(world + 0x80);
            let shape_type = e.mem.u32(sphere + 0xc);
            let owner = e.mem.u32(entity + 0x10);
            let index = shape_type
                .wrapping_add(0xd)
                .wrapping_shl(5)
                .wrapping_add(e.mem.u32(owner + 0xc));
            let kind = u32::from(e.mem.u8(table.wrapping_add(index)));
            let function = e.mem.u32(
                table
                    .wrapping_add(kind.wrapping_mul(0x14))
                    .wrapping_add(0x9a8),
            );
            let source = e.mem.u32(world + 0x78);
            for offset in (0..0x18).step_by(4) {
                let word = e.mem.u32(source + offset);
                e.mem.set_u32(copy + offset, word);
            }
            for (to, from) in [(0x20, 0x20), (0x30, 0x30), (0x40, 0x40)] {
                for offset in (0..0x10).step_by(4) {
                    let word = e.mem.u32(source + from + offset);
                    e.mem.set_u32(copy + to + offset, word);
                }
            }
            e.mem.set_u32(collector + 0x2c, constant);
            e.mem.set_u32(collector + 4, constant);
            e.mem.set_u32(collector, COLLECTOR_VTABLE);
            e.mem.set_u32(collector + 0x30, 0);
            e.call(function, &args![collidable, entity + 0x10, copy, collector]);
            if e.mem.u32(collector + 0x30) != 0 {
                let hit = e.mem.u32(collector + 0x5c);
                e.mem.set_u32(base + 0x50, hit);
            }
        });
    }
    e.call(STRING_ASSIGN, &args![base + 0x14, ACTION_NAME]);
    this
}
