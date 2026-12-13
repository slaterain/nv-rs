use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BLEND_CONTROLLER_CONSTRUCT: u32 = 0x00c9_aeb0;
const BLEND_CONTROLLER_SIZE: u32 = 0x5c;
const GET_CONTROLLER: u32 = 0x00a5_c570;
const RTTI_BLEND_COLLISION: u32 = 0x0126_7e64;
const RTTI_CAST: u32 = 0x0065_3290;
const RTTI_CONTROLLER: u32 = 0x0126_81f0;
const SET_COLLISION_OBJECT: u32 = 0x0062_bc90;
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}
const SCOPE_WORD: u32 = 0x2b4;
fn release_ni_object(e: &mut Engine, object: u32) {
    let count = e
        .call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .i32();
    if count == 0 {
        e.vcall(object, 4, &args![]);
    }
}
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
// Typed from 00c892c0
pub fn weapon_object_init(
    e: &mut Engine,
    this: u32,
    first: u32,
    root: u32,
    third: u32,
    collision: u32,
    last: u32,
) {
    let (word, saved) = enter_scope(e);
    if root == 0 || third == 0 || collision == 0 {
        e.mem.set_u32(word, saved);
        return;
    }
    let flags = e.mem.u16(this + 0xc);
    e.mem.set_u16(this + 0xc, flags | 0x41);
    let cast = e
        .call(RTTI_CAST, &args![collision, RTTI_BLEND_COLLISION])
        .u32();
    if cast != 0 {
        for offset in [0x18, 0x1c] {
            let value = crate::havok::quiet_bits(e.mem.u32(cast + offset));
            e.mem.set_u32(this + offset, value);
        }
        for offset in [0x24, 0x28, 0x20] {
            let value = e.mem.u32(cast + offset);
            e.mem.set_u32(this + offset, value);
        }
    } else {
        e.mem.set_u32(this + 0x20, 4);
        e.mem.set_f32(this + 0x18, 1.0);
        e.mem.set_f32(this + 0x1c, 1.0);
    }
    let reference = e.mem.u32(collision + 0x10);
    if reference != 0 {
        e.call(INTERLOCKED_INCREMENT, &args![reference + 4]);
    }
    typed_call!(
        FAMILY,
        0x00c6_b980,
        crate::havok::dispatch_ops::bhknicollisionobject::bhk_ni_collision_object_set_world_object(
            e,
            Ptr::new(collision),
            Ptr::new(0u32)
        )
    );
    let node = e.mem.u32(collision + 8);
    e.call(SET_COLLISION_OBJECT, &args![node, this]);
    typed_call!(
        FAMILY,
        0x00c6_b980,
        crate::havok::dispatch_ops::bhknicollisionobject::bhk_ni_collision_object_set_world_object(
            e,
            Ptr::new(this),
            Ptr::new(reference)
        )
    );
    typed_call!(
        FAMILY,
        0x00c8_9050,
        crate::havok::link_ops::weaponobject::weapon_object_update_constraints(
            e, 1, first, root, last
        )
    );
    let held = e.mem.u32(this + 0x10);
    if held != 0 {
        let body = e.mem.u32(held + 8);
        let mode_value = if body != 0 {
            u32::from(e.mem.u8(body + 0xe8))
        } else {
            5
        };
        let accepted = e.with_stack(4, |e, cell| {
            e.mem.set_u32(cell.addr(), mode_value);
            typed_call!(FAMILY,0x00c8_cce0, crate::havok::query_ops::bhkrigidbody::motion_type_test_accepts_one_to_three_and_six(e, cell))
        });
        if accepted {
            e.mem.set_u32(this + 0x20, 1);
            e.mem.set_f32(this + 0x18, 0.0);
            e.mem.set_f32(this + 0x1c, 0.0);
        }
    }
    let mut controller = e.call(GET_CONTROLLER, &args![node, RTTI_CONTROLLER]).u32();
    if controller == 0 {
        let block = e.call(HEAP_ALLOCATE, &args![BLEND_CONTROLLER_SIZE]).u32();
        controller = if block != 0 {
            e.call(BLEND_CONTROLLER_CONSTRUCT, &args![block]).u32()
        } else {
            0
        };
    }
    let controller_flags = e.mem.u16(controller + 8);
    e.mem.set_u16(controller + 8, controller_flags | 8);
    e.vcall(controller, 0x98, &args![node]);
    if reference != 0 {
        release_ni_object(e, reference);
    }
    e.mem.set_u32(word, saved);
}
