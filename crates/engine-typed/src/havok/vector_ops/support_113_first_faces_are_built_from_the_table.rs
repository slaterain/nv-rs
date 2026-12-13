use super::{load_vec, sum3, zip_with};
use engine_core::prelude::*;
const FACE_TABLE: u32 = 0x010e_d0f0;
const NORMALIZE_FACE: u32 = 0x00e2_cfe0;

// Typed from 00e2d440
pub fn first_faces_are_built_from_the_table(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    e.mem.set_u32(t + 0x10, 4);
    let mut table = FACE_TABLE;
    let end = t + 0x10b0;
    let mut face = t + 0xf70;
    while face != end {
        e.mem.set_u32(face + 0x14, face + 0x20);
        e.mem.set_u32(face + 0x24, face + 0x30);
        let mut slot = face + 0x10;
        let limit = face + 0x40;
        e.mem.set_u32(face + 0x44, 0);
        e.mem.set_u32(face + 0x34, slot);
        while slot < limit {
            e.mem.set_u32(slot + 0xc, face);
            let first = e.mem.u32(table);
            e.mem
                .set_u32(slot, first.wrapping_add(t).wrapping_add(0x20));
            let third = e.mem.u32(table + 8).wrapping_add(e.mem.u32(table + 4));
            slot += 0x10;
            e.mem
                .set_u32(slot - 8, third.wrapping_add(t).wrapping_add(0xf80));
            table = table.wrapping_add(0xc);
        }
        face += 0x50;
    }
    let last_face = t + 0x1060;
    e.call(NORMALIZE_FACE, &args![last_face]);
    let v60 = t + 0x60;
    let v20 = t + 0x20;
    let difference = zip_with(load_vec(e, v20), load_vec(e, v60), |a, b| a - b);
    let normal = load_vec(e, last_face);
    let side = sum3(zip_with(difference, normal, |a, b| a * b));
    if side > 0.0 {
        e.mem.set_u32(t + 0x1020, v60);
        e.mem.set_u32(t + 0xfd0, v60);
        e.mem.set_u32(t + 0xf80, v60);
        e.mem.set_u32(last_face + 0x10, v20);
        e.mem.set_u32(t + 0xfe0, v20);
        e.mem.set_u32(t + 0xfa0, v20);
    }
    for k in 0..4 {
        e.call(NORMALIZE_FACE, &args![t + 0xf70 + 0x50 * k]);
    }
}
