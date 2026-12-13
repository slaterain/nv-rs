use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn consume_member_command(e: &mut Engine, at: u32) {
    let (object, object_high) = read_u64(e, at);
    let (class, class_high) = read_u64(e, at);
    let steps = e.with_stack(4, |e, buffer| {
        read_items(e, at, buffer.addr(), 2, 1);
        u32::from(e.mem.u16(buffer.addr()))
    });

    e.with_stack(0xc, |e, path| {
        let path_array = path.addr();
        e.mem.set_u32(path_array, 0);
        e.mem.set_u32(path_array + 4, 0);
        e.mem.set_u32(path_array + 8, NOT_OWNED);
        let mut capacity = steps;
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let data = if steps != 0 {
            e.with_stack(4, |e, bytes| {
                e.mem.set_u32(bytes.addr(), steps.wrapping_add(steps));
                let block = e.vcall(allocator, 0xc, &args![bytes]).u32();
                let rounded = e.mem.i32(bytes.addr());
                capacity = (rounded.wrapping_sub(rounded >> 31) >> 1) as u32;
                block
            })
        } else {
            0
        };
        let flags = if capacity == 0 { NOT_OWNED } else { capacity };
        e.mem.set_u32(path_array, data);
        e.mem.set_u32(path_array + 4, capacity);
        e.mem.set_u32(path_array + 8, flags);
        grow_array(e, path_array, steps, 2);
        e.mem.set_u32(path_array + 4, steps);
        let mut index = 0u32;
        if (steps as i32) > 0 {
            loop {
                let step = e.with_stack(4, |e, buffer| {
                    read_items(e, at, buffer.addr(), 2, 1);
                    e.mem.u16(buffer.addr())
                });
                let data = e.mem.u32(path_array);
                e.mem
                    .set_u16(data.wrapping_add(index.wrapping_mul(2)), step);
                index += 1;
                if index >= steps {
                    break;
                }
            }
        }
        let value_size = e.with_stack(4, |e, buffer| {
            read_items(e, at, buffer.addr(), 4, 1);
            e.mem.u32(buffer.addr())
        });
        e.with_stack(0xc, |e, value| {
            let value_array = value.addr();
            e.mem.set_u32(value_array, 0);
            e.mem.set_u32(value_array + 4, 0);
            e.mem.set_u32(value_array + 8, NOT_OWNED);
            let mut capacity = value_size;
            let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            let allocator = e.mem.u32(router + 0x10);
            let data = if value_size != 0 {
                e.with_stack(4, |e, bytes| {
                    e.mem.set_u32(bytes.addr(), value_size);
                    let block = e.vcall(allocator, 0xc, &args![bytes]).u32();
                    capacity = e.mem.u32(bytes.addr());
                    block
                })
            } else {
                0
            };
            let flags = if capacity == 0 { NOT_OWNED } else { capacity };
            e.mem.set_u32(value_array, data);
            e.mem.set_u32(value_array + 4, capacity);
            e.mem.set_u32(value_array + 8, flags);
            grow_array(e, value_array, value_size, 1);
            let reader = e.mem.u32(at + 8);
            let buffer = e.mem.u32(value_array);
            e.mem.set_u32(value_array + 4, value_size);
            typed_call!(
                FAMILY,
                0x00dd_90d0,
                crate::havok::record_ops::hkiarchive::hk_i_archive_read_raw(
                    e,
                    Ptr::new(reader),
                    buffer,
                    value_size
                )
            );
            let object_set = object_high > 0 || object > 0;
            let class_set = class_high > 0 || class > 0;
            if object_set && class_set && (e.mem.i32(path_array + 4) > 0) && value_size > 0 {
                let first = u32::from(e.mem.u16(e.mem.u32(path_array)));
                let member = typed_call!(
                    FAMILY,
                    0x00d4_6f60,
                    crate::havok::reflection::hk_class_get_member_ov2(
                        e,
                        Ptr::new(class),
                        first as i32
                    )
                );
                let offset = u32::from(e.mem.u16(member + 0x12));
                let kind = u32::from(e.mem.u8(member + 0xc));
                let found = typed_call!(
                    FAMILY,
                    0x00dd_b450,
                    crate::havok::dispatch_ops::hkinspectprocess::find_member_item(
                        e,
                        member,
                        offset.wrapping_add(object),
                        kind,
                        path_array,
                        0
                    )
                );
                if found != 0 {
                    let source = e.mem.u32(value_array);
                    e.call(MEM_COPY, &args![found, source, value_size]);
                }
            }
            empty_array(e, value_array, 1);
            e.mem.set_u32(value_array, 0);
            e.mem.set_u32(value_array + 8, NOT_OWNED);
        });
        empty_array(e, path_array, 2);
    });
}
fn consume_object_command(e: &mut Engine, at: u32) {
    let (object, object_high) = read_u64(e, at);
    let (class, class_high) = read_u64(e, at);
    let flags = e.with_stack(4, |e, buffer| {
        read_items(e, at, buffer.addr(), 1, 1);
        e.mem.u8(buffer.addr())
    });
    if !(object_high > 0 || object > 0) || !(class_high > 0 || class > 0) {
        return;
    }
    e.with_stack(0xc, |e, visited| {
        let list = visited.addr();
        e.mem.set_u32(list, 0);
        e.mem.set_u32(list + 4, 0);
        e.mem.set_u32(list + 8, NOT_OWNED);
        let recursion = class == INIT_STRING || (flags & 2) != 0;
        typed_call!(
            FAMILY,
            0x00dd_b770,
            crate::havok::dispatch_ops::hkinspectprocess::hk_inspect_process_write_object(
                e,
                Ptr::<()>::new(at - 8),
                object,
                class,
                (list & 0xffff_ff00) | u32::from(recursion),
                list
            )
        );
        let top_level = at + 0x18;
        let size = e.mem.i32(at + 0x1c);
        let index = find_entry(e, top_level, object);
        let present = index != size;
        if flags & 1 != 0 {
            if !present {
                push_entry(e, top_level, object, class);
            }
        } else if present {
            swap_remove_entry(e, top_level, index);
        }
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = e.mem.u32(list + 8);
        e.mem.set_u32(list + 4, 0);
        if (capacity as i32) >= 0 {
            let bytes = (capacity & CAPACITY_MASK).wrapping_mul(8);
            let data = e.mem.u32(list);
            e.vcall(allocator, 0x10, &args![data, bytes]);
        }
    });
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const INIT_STRING: u32 = 0x0126_cae8;
const MEM_COPY: u32 = 0x00cb_1260;
const NOT_OWNED: u32 = 0x8000_0000;
fn empty_array(e: &mut Engine, array: u32, element_size: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if (capacity as i32) >= 0 {
        let bytes = (capacity & CAPACITY_MASK).wrapping_mul(element_size);
        let data = e.mem.u32(array);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
}
fn find_entry(e: &Engine, array: u32, object: u32) -> i32 {
    let size = e.mem.i32(array + 4);
    let mut index = 0i32;
    if size > 0 {
        let mut entry = e.mem.u32(array);
        loop {
            if e.mem.u32(entry) == object {
                break;
            }
            index += 1;
            entry = entry.wrapping_add(8);
            if index >= size {
                break;
            }
        }
    }
    index
}
fn grow_array(e: &mut Engine, array: u32, wanted: u32, element_size: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK) as i32;
    if capacity < wanted as i32 {
        let mut grown = capacity.wrapping_add(capacity);
        if (wanted as i32) >= grown {
            grown = wanted as i32;
        }
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                grown,
                element_size as i32
            )
        );
    }
}
fn push_entry(e: &mut Engine, array: u32, object: u32, class: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 8u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let entry = e.mem.u32(array).wrapping_add(size.wrapping_mul(8));
    e.mem.set_u32(array + 4, size.wrapping_add(1));
    e.mem.set_u32(entry, object);
    e.mem.set_u32(entry + 4, class);
}
fn read_items(e: &mut Engine, process: u32, buffer: u32, size: u32, count: u32) {
    let reader = e.mem.u32(process + 8);
    typed_call!(
        FAMILY,
        0x00dd_8fe0,
        crate::havok::record_ops::hkiarchive::hk_i_archive_read_array_generic(
            e,
            Ptr::new(reader),
            buffer,
            size,
            count as i32
        )
    );
}
fn read_u64(e: &mut Engine, process: u32) -> (u32, u32) {
    e.with_stack(8, |e, buffer| {
        read_items(e, process, buffer.addr(), 8, 1);
        (e.mem.u32(buffer.addr()), e.mem.u32(buffer.addr() + 4))
    })
}
fn swap_remove_entry(e: &mut Engine, array: u32, index: i32) {
    let size = e.mem.u32(array + 4).wrapping_sub(1);
    e.mem.set_u32(array + 4, size);
    if size as i32 != index {
        let data = e.mem.u32(array);
        let last = data.wrapping_add(size.wrapping_mul(8));
        let target = data.wrapping_add((index as u32).wrapping_mul(8));
        for word in 0..2 {
            let value = e.mem.u32(last + 4 * word);
            e.mem.set_u32(target + 4 * word, value);
        }
    }
}
// Typed from 00ddbae0
pub fn hk_inspect_process_consume_command(e: &mut Engine, this: Ptr, command: u8) {
    let at = this.addr();
    if command == 0x23 {
        consume_object_command(e, at);
    } else if command == 0x25 {
        consume_member_command(e, at);
    }
}
