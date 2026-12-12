use super::store_vec;
use engine_core::prelude::*;

fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
const PLANE_VTABLE: u32 = 0x010d_828c;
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

// Typed from 00de4ee0
pub fn copies_the_vectors_to_the_crossed_slots(
    e: &mut Engine,
    this: Ptr,
    first: Ptr,
    second: Ptr,
    third: Ptr,
    fourth: Ptr,
) {
    let me = this.addr();
    copy_vec(e, first.addr(), me + 0x60);
    copy_vec(e, third.addr(), me + 0x70);
    copy_vec(e, second.addr(), me + 0x80);
    copy_vec(e, fourth.addr(), me + 0x90);
}

// Typed from 00de4f20
pub fn builds_the_header_and_copies_the_vectors(
    e: &mut Engine,
    this: Ptr,
    first: Ptr,
    second: Ptr,
    third: Ptr,
    fourth: Ptr,
) -> Ptr {
    let me = this.addr();
    e.mem.set_u32(me + 8, 0);
    e.mem.set_u32(me + 0x50, 7);
    e.mem.set_u16(me + 6, 1);
    reset_transform(e, me);
    e.mem.set_u32(me, PLANE_VTABLE);
    copy_vec(e, first.addr(), me + 0x60);
    copy_vec(e, third.addr(), me + 0x70);
    copy_vec(e, second.addr(), me + 0x80);
    copy_vec(e, fourth.addr(), me + 0x90);
    this
}

// Typed from 00de4ff0
pub fn builds_the_header_and_zeroes_the_vectors(e: &mut Engine, this: Ptr) -> Ptr {
    let me = this.addr();
    e.mem.set_u32(me + 8, 0);
    e.mem.set_u32(me + 0x50, 7);
    e.mem.set_u16(me + 6, 1);
    reset_transform(e, me);
    e.mem.set_u32(me, PLANE_VTABLE);
    for vector in [0x90, 0x60, 0x70, 0x80] {
        store_vec(e, me + vector, [0.0; 4]);
    }
    this
}
