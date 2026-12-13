use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const HEAP_FREE: u32 = 0x00aa_10f0;
const INDEX_ARRAY_VTABLE: u32 = 0x0109_b2d4;
const MEMCPY: u32 = 0x00ec_44d0;
const SUBPART_CONSTRUCTOR: u32 = 0x00e4_6e80;
const SUBPART_DESTRUCTOR: u32 = 0x00cc_bb50;
const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x00ec_782f;
fn create_mesh_data(e: &mut Engine) -> u32 {
    typed_call!(FAMILY,0x00cc_b9a0, crate::havok::dispatch_ops::bhkextendedmeshshape::data_factory_builds_a_data_object_or_nothing(e))
}
fn index_array_push(e: &mut Engine, array: u32, value: u16) {
    let index = u32::from(e.mem.u16(array + 0xa));
    if index >= u32::from(e.mem.u16(array + 8)) {
        let growth = u32::from(e.mem.u16(array + 0xe));
        typed_call!(FAMILY,0x00a5_b790, crate::havok::dispatch_ops::bhkpackednitristripsshape::resizing_up_copies_the_elements_and_zeroes_the_rest(e, Ptr::new(array), growth.wrapping_add(index)));
    }
    let count = e.mem.u16(array + 0xc);
    if index >= u32::from(e.mem.u16(array + 0xa)) {
        e.mem.set_u16(
            array + 0xa,
            u16::from_le_bytes((index + 1).to_le_bytes()[..2].try_into().unwrap()),
        );
        if value != 0 {
            e.mem.set_u16(array + 0xc, count.wrapping_add(1));
        }
    } else {
        let data = e.mem.u32(array + 4);
        let old = e.mem.u16(data + 2 * index);
        if value != 0 {
            if old == 0 {
                e.mem.set_u16(array + 0xc, count.wrapping_add(1));
            }
        } else if old != 0 {
            e.mem.set_u16(array + 0xc, count.wrapping_add(0xffff));
        }
    }
    let data = e.mem.u32(array + 4);
    e.mem.set_u16(data + 2 * index, value);
}
fn saturating_times(a: u32, b: u32) -> u32 {
    a.saturating_mul(b)
}
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
fn aligned_allocate(e: &mut Engine, size: u32) -> u32 {
    let block = e
        .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, size])
        .u32();
    let distance = 0x10 - (block.to_le_bytes()[0] & 0xf);
    let aligned = block.wrapping_add(u32::from(distance));
    e.mem.set_u8(aligned.wrapping_sub(1), distance);
    aligned
}
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}
const SCOPE_WORD: u32 = 0x2b4;
// Typed from 00ccc980
pub fn conversion_splits_the_mesh_into_sub_parts(e: &mut Engine, this: Ptr, source: u32) {
    let (word, saved) = enter_scope(e);
    let mesh = e.mem.u32(source + 4);
    let data = create_mesh_data(e);
    let subparts = u32::from(e.mem.u16(mesh + 0x10));
    let size = saturating_times(subparts, 0x14).saturating_add(4);
    let block = e
        .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, size])
        .u32();
    let array = if block != 0 {
        e.mem.set_u32(block, subparts);
        e.call(
            VECTOR_CONSTRUCTOR_ITERATOR,
            &args![
                block + 4,
                0x14u32,
                subparts,
                SUBPART_CONSTRUCTOR,
                SUBPART_DESTRUCTOR
            ],
        );
        block + 4
    } else {
        0
    };
    e.mem.set_u32(data + 0xc, array);
    let subparts = u32::from(e.mem.u16(mesh + 0x10));
    e.mem.set_u32(data + 8, subparts);
    e.with_stack(0x10, |e, indices| {
        let indices = indices.addr();
        e.mem.set_u16(indices + 8, 0);
        e.mem.set_u16(indices + 0xe, 1);
        e.mem.set_u16(indices + 0xa, 0);
        e.mem.set_u16(indices + 0xc, 0);
        e.mem.set_u32(indices + 4, 0);
        e.mem.set_u32(indices, INDEX_ARRAY_VTABLE);
        if e.mem.u16(mesh + 0x10) != 0 {
            let mut base = 0u32;
            let mut entry = 0u32;
            let mut record_offset = 0u32;
            let mut element4 = array.wrapping_add(4);
            let mut subpart = 0u32;
            loop {
                let record = e.mem.u32(mesh + 0x24).wrapping_add(record_offset);
                let mut triangles = 0u32;
                // The triangles of this sub-part.
                loop {
                    let entry_count = e.mem.u16(mesh + 8);
                    let table = e.mem.u32(mesh + 0x14);
                    let at = table.wrapping_add((entry & 0xffff) * 8);
                    if (entry & 0xffff) as u16 >= entry_count {
                        break;
                    }
                    let first = u32::from(e.mem.u16(at));
                    let limit = (base & 0xffff).wrapping_add(e.mem.u32(record + 4));
                    if first >= limit {
                        break;
                    }
                    let second = u32::from(e.mem.u16(at + 2));
                    let third = u32::from(e.mem.u16(at + 4));
                    for value in [first, second, third] {
                        index_array_push(e, indices, (value.wrapping_sub(base) & 0xffff) as u16);
                    }
                    entry += 1;
                    triangles += 1;
                }
                let advance = if triangles == 0 {
                    let count = e.mem.u32(data + 8);
                    e.mem.set_u32(data + 8, count.wrapping_sub(1));
                    0
                } else {
                    let vertex_count = u32::from(e.mem.u16(record + 4));
                    let size = saturating_times(vertex_count * 3 + 3, 4);
                    let vertices = e
                        .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, size])
                        .u32();
                    let base16 = base & 0xffff;
                    let limit = vertex_count + base16;
                    if (base16 as i32) < (limit as i32) {
                        let mut counter = base16;
                        let mut vertex = base16;
                        loop {
                            let source_offset = vertex.wrapping_mul(12);
                            let target = vertices.wrapping_add((vertex - base16).wrapping_mul(12));
                            for lane in 0..3 {
                                let table = e.mem.u32(mesh + 0x18);
                                let word = e.mem.u32(table.wrapping_add(source_offset) + 4 * lane);
                                e.mem.set_u32(target + 4 * lane, x87_quiet_bits(word));
                            }
                            counter += 1;
                            vertex = counter & 0xffff;
                            if (vertex as i32) >= (vertex_count + base16) as i32 {
                                break;
                            }
                        }
                    }
                    let index_words = u32::from(e.mem.u16(indices + 0xa));
                    let index_block = e
                        .call(
                            MEMORY_MANAGER_ALLOCATE,
                            &args![MEMORY_MANAGER, saturating_times(index_words, 2)],
                        )
                        .u32();
                    let index_data = e.mem.u32(indices + 4);
                    e.call(
                        MEMCPY,
                        &args![index_block, index_data, index_words + index_words],
                    );
                    let small = aligned_allocate(e, 0x18);
                    let record_again = e.mem.u32(mesh + 0x24).wrapping_add(record_offset);
                    let first_word = e.mem.u32(record_again);
                    let second_word = e.mem.u32(record_again + 8);
                    e.mem.set_u32(small, first_word);
                    e.mem.set_u32(small + 4, second_word);
                    e.mem.set_u32(element4 + 0xc, small);
                    e.mem.set_u32(element4 - 4, vertex_count);
                    e.mem.set_u32(element4, vertices);
                    e.mem.set_u32(element4 + 8, index_block);
                    e.mem.set_u32(element4 + 4, triangles);
                    vertex_count
                };
                // Empty the index array.
                let size = e.mem.u16(indices + 0xa);
                if size > 0 {
                    let index_data = e.mem.u32(indices + 4);
                    for word in 0..u32::from(size) {
                        e.mem.set_u16(index_data + 2 * word, 0);
                    }
                }
                let subparts = u32::from(e.mem.u16(mesh + 0x10));
                base = base.wrapping_add(advance);
                record_offset = record_offset.wrapping_add(0xc);
                element4 = element4.wrapping_add(0x14);
                e.mem.set_u16(indices + 0xa, 0);
                subpart += 1;
                e.mem.set_u16(indices + 0xc, 0);
                if (subpart as i32) >= (subparts as i32) {
                    break;
                }
            }
        }
        // The initialisation record for slot 0xB0.
        e.with_stack(0x20, |e, wrapper| {
            let wrapper = wrapper.addr();
            typed_call!(FAMILY,0x00cc_baa0, crate::havok::state_ops::bhkextendedmeshshape::pointer_wrapper_holds_a_counted_reference(e, Ptr::new(wrapper), data));
            let scale = x87_quiet_bits(e.mem.u32(source + 8));
            e.mem.set_u32(wrapper + 8, scale);
            for lane in 0..4 {
                let word = e.mem.u32(source + 0x10 + 4 * lane);
                e.mem.set_u32(wrapper + 0x10 + 4 * lane, word);
            }
            e.vcall(this.addr(), 0xb0, &args![wrapper]);
            typed_call!(FAMILY,0x00ca_5620, crate::havok::dispatch_ops::bhkpackednitristripsshape::cinfo_destructor_releases_the_pointer_once_and_clears_it(e, Ptr::new(wrapper)));
        });
        let index_data = e.mem.u32(indices + 4);
        e.call(HEAP_FREE, &args![index_data]);
    });
    e.mem.set_u32(word, saved);
}
