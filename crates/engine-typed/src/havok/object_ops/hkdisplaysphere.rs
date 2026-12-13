use super::{load_vec, store_vec};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

const IDENTITY_QUATERNION: u32 = 0x0126_83b0;
const SPHERE_VTABLE: u32 = 0x010e_a630;

fn reset_transform(e: &mut Engine, this: u32) {
    for row in [0x10, 0x20, 0x30, 0x40] {
        for lane in 0..4 {
            e.mem.set_u32(this + row + 4 * lane, 0);
        }
    }
    for diagonal in [0x10, 0x24, 0x38] {
        e.mem.set_f32(this + diagonal, 1.0);
    }
}

// Typed from 00e0af50
pub fn hk_display_sphere_constructor(
    e: &mut Engine,
    this: Ptr,
    sphere: Ptr,
    first: u32,
    second: u32,
) -> Ptr {
    let me = this.addr();
    e.mem.set_u32(me + 8, 0);
    e.mem.set_u16(me + 6, 1);
    e.mem.set_u32(me + 0x50, 1);
    reset_transform(e, me);
    e.mem.set_u32(me, SPHERE_VTABLE);
    for lane in 0..4 {
        let word = e.mem.u32(sphere.addr() + 4 * lane);
        e.mem.set_u32(me + 0x60 + 4 * lane, word);
    }
    e.mem.set_u32(me + 0x70, first);
    e.mem.set_u32(me + 0x74, second);
    typed_call!(
        FAMILY,
        0x00cb_2d90,
        crate::havok::maths::rotation_from_quaternion(
            e,
            Ptr::new(me + 0x10),
            Ptr::new(IDENTITY_QUATERNION)
        )
    );
    let vector = load_vec(e, sphere.addr());
    store_vec(e, me + 0x40, vector);
    this
}
