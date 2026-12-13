use engine_core::prelude::*;
const ARRAY_ENDED_VTABLE: u32 = 0x010c_759c;
const BASE_VTABLE: u32 = 0x010c_6fb0;
const CONTAINER_VTABLE: u32 = 0x010c_75a4;
const FREE_BUFFER: u32 = 0x00aa_10f0;
const SHAPE_ENDED_VTABLE: u32 = 0x0102_e388;
const SHAPE_VTABLE: u32 = 0x010c_75c4;
const GET_STRIP_LISTS: u32 = 0x00a7_5f10;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
fn release_ni_object(e: &mut Engine, object: u32) {
    let count = e
        .call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .i32();
    if count == 0 {
        e.vcall(object, 4, &args![]);
    }
}
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

// Typed from 00ca4490
pub fn the_destructor_body_frees_the_array_block_and_ends_with_its_vtables(
    e: &mut Engine,
    this: u32,
) {
    e.mem.set_u32(this, SHAPE_VTABLE);
    e.mem.set_u32(this + 0x10, CONTAINER_VTABLE);
    let block = e.mem.u32(this + 0x98);
    e.mem.set_u32(this + 0x94, ARRAY_ENDED_VTABLE);
    e.call(FREE_BUFFER, &args![block]);
    e.mem.set_u32(this + 0x10, BASE_VTABLE);
    e.mem.set_u32(this, SHAPE_ENDED_VTABLE);
}

// Typed from 00ca4520
pub fn a_triangle_is_degenerate_when_two_indices_match(
    e: &mut Engine,
    this: Ptr,
    key: u32,
) -> bool {
    let table = e.mem.u32(this.addr() + 0x98);
    let data = e.mem.u32(table + (key >> 20) * 8);
    let strip_count = e.mem.u16(data + 0x44);
    let mut indices = e.call(GET_STRIP_LISTS, &args![data]).u32();
    let lengths = e.mem.u32(data + 0x48);
    let mut triangle = key & 0xfffff;
    let mut strip: u16 = 0;
    if strip_count != 0 {
        loop {
            let length = u32::from(e.mem.u16(lengths + u32::from(strip) * 2));
            if triangle < length.wrapping_sub(2) {
                break;
            }
            triangle = triangle.wrapping_add(2u32.wrapping_sub(length));
            indices = indices.wrapping_add(length * 2);
            strip = strip.wrapping_add(1);
            if strip >= strip_count {
                break;
            }
        }
    }
    let at = indices.wrapping_add(triangle.wrapping_mul(2));
    let first = e.mem.u16(at);
    let second = e.mem.u16(at + 2);
    let third = e.mem.u16(at + 4);
    first == second || first == third || second == third
}

// Typed from 00ca47a0
pub fn assigning_an_entry_swaps_the_counted_pointers(
    e: &mut Engine,
    this: u32,
    source: u32,
) -> u32 {
    let old = e.mem.u32(this);
    if old != e.mem.u32(source) {
        if old != 0 {
            release_ni_object(e, old);
        }
        let new = e.mem.u32(source);
        e.mem.set_u32(this, new);
        if new != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![new + 4]);
        }
    }
    let extra = e.mem.u32(source + 4);
    e.mem.set_u32(this + 4, extra);
    this
}

// Typed from 00ca4b20
pub fn ni_t_large_array_hk_ni_tri_strips_data_remove_all(e: &mut Engine, this: u32) {
    let mut index = 0u32;
    while index < e.mem.u32(this + 0xc) {
        let entry = e.mem.u32(this + 4).wrapping_add(index.wrapping_mul(8));
        let object = e.mem.u32(entry);
        if object != 0 {
            release_ni_object(e, object);
            e.mem.set_u32(entry, 0);
        }
        e.mem.set_u32(entry + 4, 0);
        index += 1;
    }
    e.mem.set_u32(this + 0x10, 0);
    e.mem.set_u32(this + 0xc, 0);
}
