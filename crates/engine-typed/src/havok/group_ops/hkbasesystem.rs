use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const API_GET_SYSTEM_INFO: u32 = 0x00fd_f0f8;
const API_TLS_GET_VALUE: u32 = 0x00fd_f044;
const GET_INSTANCE_PTR: u32 = 0x00c8_5760;
const MONITOR_TLS_INDEX: u32 = 0x0126_835c;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const NOT_OWNED: u32 = 0x8000_0000;
const SINGLETON_LIST: u32 = 0x0126_8790;
fn free_array_buffer(e: &mut Engine, allocator: u32, data: u32, capacity: u32, element_size: u32) {
    if capacity as i32 >= 0 {
        let bytes = (capacity & CAPACITY_MASK).wrapping_mul(element_size);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
}
fn router_allocator(e: &mut Engine, offset: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + offset)
}
const INITIALISED: u32 = 0x0126_8414;
const ERROR_HANDLER_SLOT: u32 = 0x0126_8360;
const SMALL_OBJECT_SLOT: u32 = 0x0126_8364;
const REMOVE_REFERENCE_UNCHECKED: u32 = 0x00c9_03b0;
const SMALL_OBJECT_VTABLE: u32 = 0x010c_8eb8;
const STARTUP_OBJECT: u32 = 0x0126_8410;
fn allocate_sized(e: &mut Engine, size: u32) -> u32 {
    let allocator = router_allocator(e, 0x10);
    let block = e.vcall(allocator, 4, &args![size]).u32();
    e.mem.set_u16(
        block + 4,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    block
}
const QUIT_CALLBACK: u32 = 0x011b_3dec;
const QUIT_CALLBACK_PENDING: u32 = 0x0126_8a44;
const LIST_DIRECTORY_POINTER: u32 = 0x011b_3dbc;
const OPEN_FILE_POINTER: u32 = 0x011b_3dc0;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
fn free_string_buffer(e: &mut Engine, buffer: u32) {
    let allocator = router_allocator(e, 0xc);
    let capacity = e.mem.u32(buffer + 8);
    let data = e.mem.u32(buffer);
    e.mem.set_u32(buffer + 4, 0);
    free_array_buffer(e, allocator, data, capacity, 1);
}
// Typed from 00cbb930
pub fn hk_base_system_init_thread(e: &mut Engine, router: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00c8_5730,
        crate::havok::object_ops::hkmemoryrouter::hk_memory_router_replace_instance(e, router)
    );
    typed_call!(
        FAMILY,
        0x00cb_0db0,
        crate::havok::state_ops::hkmonitorstream::hk_monitor_stream_init(e)
    );
    0
}

// Typed from 00cbb960
pub fn processors(e: &mut Engine, result: u32) {
    e.with_stack(0x24, |e, info| {
        e.call(API_GET_SYSTEM_INFO, &args![info]);
        let processors = e.mem.i32(info.addr() + 0x14);
        e.mem.set_i32(result, processors.min(4));
    });
}

// Typed from 00cbb990
pub fn hk_base_system_quit_thread(e: &mut Engine) -> u32 {
    let index = e.mem.u32(MONITOR_TLS_INDEX);
    let stream = e.call(API_TLS_GET_VALUE, &args![index]).u32();
    if stream != 0 {
        typed_call!(
            FAMILY,
            0x00cb_0df0,
            crate::havok::dispatch_ops::hkmonitorstream::hk_monitor_stream_quit(
                e,
                Ptr::new(stream)
            )
        );
    }
    if e.call(GET_INSTANCE_PTR, &args![]).u32() != 0 {
        typed_call!(
            FAMILY,
            0x00c8_5730,
            crate::havok::object_ops::hkmemoryrouter::hk_memory_router_replace_instance(e, 0u32)
        );
    }
    0
}

// Typed from 00cbb9f0
pub fn creating_the_singletons_retries_the_failed_ones_and_relinks_them_at_the_end(e: &mut Engine) {
    // The local array: data pointer, size, capacity word. The exe's frame (`SUB ESP,0xc`,
    // three pushes): 0x18 bytes, the array at +0xc (00cbba03).
    e.with_stack(0x18, |e, frame| {
        let array = frame.addr() + 0xc;
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, NOT_OWNED);
        let mut link = SINGLETON_LIST;
        let mut node = e.mem.u32(SINGLETON_LIST);
        if node != 0 {
            loop {
                let slot = e.mem.u32(node + 0xc);
                let creator = e.mem.u32(node + 4);
                if e.mem.u32(slot) == 0 && creator != 0 {
                    let created = e.call(creator, &args![]).u32();
                    if created == 0 {
                        // Creation failed: move the node onto the array.
                        let router = typed_call!(
                            FAMILY,
                            0x00c8_5750,
                            crate::havok::agents::memory_router(e)
                        );
                        let size = e.mem.u32(array + 4);
                        if size == (e.mem.u32(array + 8) & CAPACITY_MASK) {
                            let allocator = e.mem.u32(router + 0xc);
                            typed_call!(
                                FAMILY,
                                0x00c9_0940,
                                crate::havok::world::reserve_more(
                                    e,
                                    Ptr::new(allocator),
                                    Ptr::new(array),
                                    4u32 as i32
                                )
                            );
                        }
                        let size = e.mem.u32(array + 4);
                        let data = e.mem.u32(array);
                        e.mem.set_u32(data.wrapping_add(size.wrapping_mul(4)), node);
                        e.mem.set_u32(array + 4, size.wrapping_add(1));
                        let following = e.mem.u32(node + 8);
                        let linked = e.mem.u32(link);
                        e.mem.set_u32(linked + 8, 0);
                        e.mem.set_u32(link, following);
                        node = following;
                        if node == 0 {
                            break;
                        }
                        continue;
                    }
                    e.mem.set_u32(slot, created);
                }
                link = node + 8;
                node = e.mem.u32(link);
                if node == 0 {
                    break;
                }
            }
            let mut size = e.mem.u32(array + 4);
            while size != 0 {
                let mut index = size.wrapping_sub(1) as i32;
                while index >= 0 {
                    let data = e.mem.u32(array);
                    let retry = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
                    let creator = e.mem.u32(retry + 4);
                    let created = e.call(creator, &args![]).u32();
                    if created != 0 {
                        let slot = e.mem.u32(retry + 0xc);
                        e.mem.set_u32(slot, created);
                        e.mem.set_u32(link, retry);
                        let remaining = e.mem.u32(array + 4).wrapping_sub(1);
                        link = retry + 8;
                        e.mem.set_u32(array + 4, remaining);
                        if remaining != index as u32 {
                            let data = e.mem.u32(array);
                            let moved = e.mem.u32(data.wrapping_add(remaining.wrapping_mul(4)));
                            e.mem
                                .set_u32(data.wrapping_add((index as u32).wrapping_mul(4)), moved);
                        }
                    }
                    index = index.wrapping_sub(1);
                }
                size = e.mem.u32(array + 4);
            }
        }
        let allocator = router_allocator(e, 0xc);
        let capacity = e.mem.u32(array + 8);
        let data = e.mem.u32(array);
        e.mem.set_u32(array + 4, 0);
        free_array_buffer(e, allocator, data, capacity, 4);
    });
}

// Typed from 00cbbb10
pub fn start_up_makes_the_objects_and_runs_once(
    e: &mut Engine,
    router: u32,
    error_report_function: u32,
    error_report_object: u32,
) -> u32 {
    if e.mem.u8(INITIALISED) == 0 {
        typed_call!(
            FAMILY,
            0x00cb_b930,
            crate::havok::group_ops::hkbasesystem::hk_base_system_init_thread(e, router)
        );
        let small = allocate_sized(e, 8);
        e.mem.set_u16(small + 6, 1);
        e.mem.set_u32(small, SMALL_OBJECT_VTABLE);
        let previous = e.mem.u32(SMALL_OBJECT_SLOT);
        if previous != 0 {
            e.call(REMOVE_REFERENCE_UNCHECKED, &args![previous]);
        }
        e.mem.set_u32(SMALL_OBJECT_SLOT, small);
        let block = allocate_sized(e, 0x28);
        let object = typed_call!(
            FAMILY,
            0x00d2_b640,
            crate::havok::object_ops::hkdefaulterror::construct_sets_up_the_handler(
                e,
                Ptr::new(block),
                error_report_function,
                error_report_object
            )
        )
        .addr();
        let previous = e.mem.u32(ERROR_HANDLER_SLOT);
        if previous != 0 {
            e.call(REMOVE_REFERENCE_UNCHECKED, &args![previous]);
        }
        e.mem.set_u32(ERROR_HANDLER_SLOT, object);
        typed_call!(FAMILY,0x00cb_b9f0, crate::havok::group_ops::hkbasesystem::creating_the_singletons_retries_the_failed_ones_and_relinks_them_at_the_end(e));
        let startup = e.mem.u32(STARTUP_OBJECT);
        e.vcall(startup, 0xc, &args![]);
        e.mem.set_u8(INITIALISED, 1);
    }
    0
}

// Typed from 00cbbbd0
pub fn releasing_the_singletons_walks_the_nodes_from_the_last_and_clears_the_slots(e: &mut Engine) {
    // The local array (12 header bytes, then 512 bytes of storage). The exe's frame
    // (`SUB ESP,0x20c`, one push): 0x210 bytes, the header at +0x4 and the storage at +0x10
    // (00cbbbdd).
    e.with_stack(0x210, |e, frame| {
        let array = frame.addr() + 4;
        e.mem.set_u32(array, array + 12);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0080);
        let mut node = e.mem.u32(SINGLETON_LIST);
        while node != 0 {
            let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            let size = e.mem.u32(array + 4);
            if size == (e.mem.u32(array + 8) & CAPACITY_MASK) {
                let allocator = e.mem.u32(router + 0x10);
                typed_call!(
                    FAMILY,
                    0x00c9_0940,
                    crate::havok::world::reserve_more(
                        e,
                        Ptr::new(allocator),
                        Ptr::new(array),
                        4u32 as i32
                    )
                );
            }
            let size = e.mem.u32(array + 4);
            let data = e.mem.u32(array);
            e.mem.set_u32(data.wrapping_add(size.wrapping_mul(4)), node);
            e.mem.set_u32(array + 4, size.wrapping_add(1));
            node = e.mem.u32(node + 8);
        }
        let mut index = e.mem.u32(array + 4).wrapping_sub(1) as i32;
        while index >= 0 {
            let data = e.mem.u32(array);
            let entry = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
            let slot = e.mem.u32(entry + 0xc);
            let singleton = e.mem.u32(slot);
            if singleton != 0 {
                e.call(REMOVE_REFERENCE_UNCHECKED, &args![singleton]);
                let data = e.mem.u32(array);
                let entry = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
                let slot = e.mem.u32(entry + 0xc);
                e.mem.set_u32(slot, 0);
            }
            index = index.wrapping_sub(1);
        }
        let allocator = router_allocator(e, 0x10);
        let capacity = e.mem.u32(array + 8);
        let data = e.mem.u32(array);
        e.mem.set_u32(array + 4, 0);
        free_array_buffer(e, allocator, data, capacity, 4);
    });
}

// Typed from 00cbbcb0
pub fn shutdown_does_nothing_unless_started(e: &mut Engine) -> u32 {
    if e.mem.u8(INITIALISED) != 0 {
        typed_call!(
            FAMILY,
            0x00c9_0410,
            crate::havok::sdk::hkreferencedobject::set_lock_mode(e, 0u32)
        );
        typed_call!(FAMILY,0x00cb_bbd0, crate::havok::group_ops::hkbasesystem::releasing_the_singletons_walks_the_nodes_from_the_last_and_clears_the_slots(e));
        if e.mem.u8(QUIT_CALLBACK_PENDING) != 0 {
            let callback = e.mem.u32(QUIT_CALLBACK);
            if callback != 0 {
                e.call(callback, &args![]);
                e.mem.set_u8(QUIT_CALLBACK_PENDING, 0);
            }
        }
        let object = e.mem.u32(ERROR_HANDLER_SLOT);
        if object != 0 {
            e.call(REMOVE_REFERENCE_UNCHECKED, &args![object]);
        }
        let small = e.mem.u32(SMALL_OBJECT_SLOT);
        e.mem.set_u32(ERROR_HANDLER_SLOT, 0);
        if small != 0 {
            e.call(REMOVE_REFERENCE_UNCHECKED, &args![small]);
        }
        e.mem.set_u32(SMALL_OBJECT_SLOT, 0);
        typed_call!(
            FAMILY,
            0x00cb_b990,
            crate::havok::group_ops::hkbasesystem::hk_base_system_quit_thread(e)
        );
        e.mem.set_u8(INITIALISED, 0);
    }
    0
}

// Typed from 00cbbd20
pub fn hk_native_file_system_list_directory(
    e: &mut Engine,
    _this: u32,
    first: u32,
    second: u32,
) -> u32 {
    let function = e.mem.u32(LIST_DIRECTORY_POINTER);
    e.call(function, &args![first, second]).u32()
}

// Typed from 00cbbd40
pub fn clearing_a_char_array_frees_only_a_buffer_it_owns(e: &mut Engine, this: u32) {
    let allocator = router_allocator(e, 0xc);
    e.mem.set_u32(this + 4, 0);
    let capacity = e.mem.u32(this + 8);
    let data = e.mem.u32(this);
    free_array_buffer(e, allocator, data, capacity, 1);
    e.mem.set_u32(this + 8, NOT_OWNED);
    e.mem.set_u32(this, 0);
}

// Typed from 00cbbd80
pub fn string_buffer_construction_points_at_its_own_storage_and_holds_one_zero_byte(
    e: &mut Engine,
    this: u32,
) -> u32 {
    e.mem.set_u32(this, this + 0xc);
    e.mem.set_u32(this + 4, 0);
    e.mem.set_u32(this + 8, 0x8000_0080);
    let allocator = router_allocator(e, 0xc);
    let capacity = (e.mem.u32(this + 8) & CAPACITY_MASK) as i32;
    if capacity < 1 {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = doubled.max(1);
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(this),
                wanted,
                1u32 as i32
            )
        );
    }
    let data = e.mem.u32(this);
    e.mem.set_u32(this + 4, 1);
    e.mem.set_u8(data, 0);
    let data = e.mem.u32(this);
    e.mem.set_u8(data, 0);
    this
}

// Typed from 00cbbde0
pub fn hk_native_file_system_open_reader(e: &mut Engine, _this: u32, path: u32) -> u32 {
    // The exe's frame (`SUB ESP,0x90`, one push): 0x94 bytes, the answer byte at +0x7
    // (00cbbe31) and the string buffer at +0x8 (00cbbde7).
    e.with_stack(0x94, |e, frame| {
        let buffer = frame.addr() + 8;
        let temporary = frame.addr() + 7;
        typed_call!(FAMILY,0x00cb_bd80, crate::havok::group_ops::hkbasesystem::string_buffer_construction_points_at_its_own_storage_and_holds_one_zero_byte(e, buffer));
        let block = allocate_sized(e, 0x14);
        let function = e.mem.u32(OPEN_FILE_POINTER);
        let stream = e.call(function, &args![path, buffer]).u32();
        let reader = typed_call!(FAMILY,0x00d2_bd60, crate::havok::object_ops::hkstdiostreamreader::the_constructor_opens_the_file_and_records_whether_it_worked(e, Ptr::new(block), stream)).addr();
        let answered = e.vcall(reader, 0x18, &args![temporary]).u32();
        let result = if e.mem.u8(answered) == 0 {
            let block = allocate_sized(e, 0x24);
            let buffered = typed_call!(FAMILY,0x00d2_bc30, crate::havok::service_ops::hkbufferedstreamreader::construct(e, Ptr::new(block), reader, 0x1000u32)).addr();
            e.call(REMOVE_REFERENCE, &args![reader]);
            buffered
        } else {
            reader
        };
        free_string_buffer(e, buffer);
        result
    })
}

// Typed from 00cbbee0
pub fn hk_native_file_system_open_writer(e: &mut Engine, _this: u32, path: u32) -> u32 {
    // The exe's frame (`SUB ESP,0x8c`, two pushes): 0x94 bytes, the string buffer at +0x8
    // (00cbbee8).
    e.with_stack(0x94, |e, frame| {
        let buffer = frame.addr() + 8;
        typed_call!(FAMILY,0x00cb_bd80, crate::havok::group_ops::hkbasesystem::string_buffer_construction_points_at_its_own_storage_and_holds_one_zero_byte(e, buffer));
        let block = allocate_sized(e, 0x10);
        let function = e.mem.u32(OPEN_FILE_POINTER);
        let stream = e.call(function, &args![path, buffer]).u32();
        let writer = typed_call!(FAMILY,0x00d2_bf70, crate::havok::service_ops::hkstdiostreamwriter::file_constructor_opens_a_given_name_for_writing(e, Ptr::new(block), Ptr::new(stream))).addr();
        let block = allocate_sized(e, 0x1c);
        let buffered = typed_call!(FAMILY,0x00d2_7460, crate::havok::sdk::hkbufferedstreamwriter::hk_buffered_stream_writer_hk_buffered_stream_writer(e, Ptr::new(block), writer, 0x1000u32)).addr();
        e.call(REMOVE_REFERENCE, &args![writer]);
        free_string_buffer(e, buffer);
        buffered
    })
}
