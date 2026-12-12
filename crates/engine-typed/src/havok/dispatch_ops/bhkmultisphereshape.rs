use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn reserve_spheres(e: &mut Engine, array: u32, wanted: i32) {
    let heap = allocator(e);
    let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK) as i32;
    if capacity < wanted {
        let doubled = capacity.wrapping_add(capacity);
        let new_capacity = if wanted < doubled { doubled } else { wanted };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(heap),
                Ptr::new(array),
                new_capacity,
                0x10u32 as i32
            )
        );
    }
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}
const SCOPE_WORD: u32 = 0x2b4;
// Typed from 00cb7c60
pub fn bhk_multi_sphere_shape_copy_cinfo(e: &mut Engine, this: Ptr, info: u32) {
    let (word, saved) = enter_scope(e);
    typed_call!(
        FAMILY,
        0x00c8_4e20,
        crate::havok::scalar::bhk_shape_copy_cinfo(e, this, Ptr::new(info))
    );
    let havok = if this.addr() != 0 {
        e.mem.u32(this.addr() + 8)
    } else {
        0
    };
    let count = if havok != 0 {
        e.mem.u32(havok + 0x10) as i32
    } else {
        0
    };
    e.mem.set_u32(info + 8, 0);
    reserve_spheres(e, info + 4, count);
    e.mem.set_u32(info + 8, count as u32);
    let source = if havok != 0 { havok + 0x20 } else { 0 };
    for index in 0..count.max(0) as u32 {
        let target = e.mem.u32(info + 4);
        for lane in 0..4 {
            let value = e.mem.u32(source.wrapping_add(index * 16 + lane * 4));
            e.mem
                .set_u32(target.wrapping_add(index * 16 + lane * 4), value);
        }
    }
    e.mem.set_u32(word, saved);
}
