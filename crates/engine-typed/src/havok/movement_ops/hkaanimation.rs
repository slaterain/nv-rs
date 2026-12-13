use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const ANIMATION_VTABLE: u32 = 0x010d_db3c;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
fn reserve_at_least(e: &mut Engine, array: u32, wanted: i32, element_size: u32) {
    let alloc = allocator(e);
    let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK) as i32;
    if capacity < wanted {
        let new_capacity = capacity.wrapping_mul(2).max(wanted);
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(alloc),
                Ptr::new(array),
                new_capacity,
                element_size as i32
            )
        );
    }
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const STRING_ASSIGN: u32 = 0x00cb_0c30;
const STRING_COPY_CONSTRUCT: u32 = 0x00cb_0bd0;
// Typed from 00e2f500
pub fn hka_animation_hka_animation(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    let me = this.addr();
    let src = source.addr();
    e.mem.set_u32(me, ANIMATION_VTABLE);
    e.mem.set_u16(me + 6, 1);
    e.mem.set_u32(me + 0x18, 0);
    e.mem.set_u32(me + 0x1c, 0);
    e.mem.set_u32(me + 0x20, 0);
    e.mem.set_u32(me + 0x24, 0x8000_0000);
    let word = e.mem.u32(src + 8);
    e.mem.set_u32(me + 8, word);
    let duration = x87_quiet(e.mem.f32(src + 0xc));
    e.mem.set_f32(me + 0xc, duration);
    let word = e.mem.u32(src + 0x10);
    e.mem.set_u32(me + 0x10, word);
    let word = e.mem.u32(src + 0x14);
    e.mem.set_u32(me + 0x14, word);
    let motion = e.mem.u32(src + 0x18);
    if motion != 0 {
        e.call(ADD_REFERENCE, &args![motion]);
    }
    // The pointer was zeroed above, so this release is never made (the compiler kept the
    // assignment sequence of a reference-counted pointer).
    let own = e.mem.u32(me + 0x18);
    if own != 0 {
        e.call(REMOVE_REFERENCE, &args![own]);
    }
    let motion = e.mem.u32(src + 0x18);
    e.mem.set_u32(me + 0x18, motion);

    let header = me + 0x1c;
    let old_size = e.mem.i32(header + 4);
    let new_size = e.mem.i32(src + 0x20);
    // The number of tracks both arrays have.
    let common = if new_size > old_size {
        old_size
    } else {
        new_size
    };
    reserve_at_least(e, header, new_size, 0x10);
    // Surplus tracks of the destination are destroyed (only for a negative source size, as the
    // destination starts empty).
    let data = e.mem.u32(header);
    let mut surplus_at = data.wrapping_add((new_size as u32) << 4);
    for _ in 0..(old_size.wrapping_sub(new_size)).max(0) {
        typed_call!(FAMILY,0x00df_b5a0, crate::havok::query_ops::hkawaveletcompressedanimationclass::hka_annotation_track_destructor(e, Ptr::new(surplus_at)));
        surplus_at = surplus_at.wrapping_add(0x10);
    }
    // Tracks present in both are assigned. Unreachable here: the destination has no tracks, so
    // `common` is never positive.
    let src_data = e.mem.u32(src + 0x1c);
    let dest_data = e.mem.u32(header);
    for index in 0..common.max(0) as u32 {
        typed_call!(FAMILY,0x00e2_f680, crate::havok::movement_ops::hkaanimation::track_assign_into_an_empty_track_constructs_every_annotation(e, Ptr::<()>::new(dest_data.wrapping_add(index << 4)), Ptr::<()>::new(src_data.wrapping_add(index << 4)))).cast::<()>();
    }
    // The remaining source tracks are copy-constructed in place.
    let src_data = e.mem.u32(src + 0x1c).wrapping_add((common as u32) << 4);
    let dest_data = e.mem.u32(header).wrapping_add((common as u32) << 4);
    for index in 0..new_size.wrapping_sub(common).max(0) as u32 {
        let dest = dest_data.wrapping_add(index << 4);
        if dest != 0 {
            typed_call!(FAMILY,0x00e4_e420, crate::havok::object_ops::support_116_router_thunk_returns_the_router::copy_constructor_reserves_and_constructs_every_element(e, Ptr::new(dest), src_data.wrapping_add(index << 4)));
        }
    }
    e.mem.set_u32(header + 4, new_size as u32);
    this
}

// Typed from 00e2f680
pub fn track_assign_into_an_empty_track_constructs_every_annotation(
    e: &mut Engine,
    this: Ptr,
    source: Ptr,
) -> Ptr {
    let me = this.addr();
    let src = source.addr();
    e.call(STRING_ASSIGN, &args![me, src]);
    let header = me + 4;
    let old_size = e.mem.i32(header + 4);
    let new_size = e.mem.i32(src + 8);
    let common = if new_size > old_size {
        old_size
    } else {
        new_size
    };
    reserve_at_least(e, header, new_size, 8);
    let data = e.mem.u32(header);
    let mut text_at = data.wrapping_add((new_size as u32) << 3).wrapping_add(4);
    for _ in 0..old_size.wrapping_sub(new_size).max(0) {
        typed_call!(
            FAMILY,
            0x00cb_0c00,
            crate::havok::link_ops::hkstringptr::hk_string_ptr_dtor(e, Ptr::new(text_at))
        );
        text_at = text_at.wrapping_add(8);
    }
    let src_data = e.mem.u32(src + 4);
    let dest_data = e.mem.u32(me + 4);
    for index in 0..common.max(0) as u32 {
        let from = src_data.wrapping_add(index << 3);
        let to = dest_data.wrapping_add(index << 3);
        let time = x87_quiet(e.mem.f32(from));
        e.mem.set_f32(to, time);
        e.call(STRING_ASSIGN, &args![to + 4, from + 4]);
    }
    let src_data = e.mem.u32(src + 4).wrapping_add((common as u32) << 3);
    let dest_data = e.mem.u32(me + 4).wrapping_add((common as u32) << 3);
    for index in 0..new_size.wrapping_sub(common).max(0) as u32 {
        let from = src_data.wrapping_add(index << 3);
        let to = dest_data.wrapping_add(index << 3);
        if to != 0 {
            let time = x87_quiet(e.mem.f32(from));
            e.mem.set_f32(to, time);
            e.call(STRING_COPY_CONSTRUCT, &args![to + 4, from + 4]);
        }
    }
    e.mem.set_u32(me + 8, new_size as u32);
    this
}
