use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ARCHIVE_WRITE_32: u32 = 0x00d6_0940;
const ARCHIVE_WRITE_32U: u32 = 0x00d6_0960;
const ARCHIVE_WRITE_64U: u32 = 0x00d6_09a0;
fn stream_is_ok(e: &mut Engine, stream: u32, cell: u32) -> bool {
    let answer = e.vcall(stream, 0xc, &args![cell]).u32();
    e.mem.u8(answer) != 0
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const NOT_OWNED: u32 = 0x8000_0000;
fn reserve_at_least(e: &mut Engine, allocator: u32, array: u32, wanted: u32, element: u32) {
    let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
    if (capacity as i32) < wanted as i32 {
        let doubled = capacity.wrapping_add(capacity);
        let target = if (wanted as i32) < doubled as i32 {
            doubled
        } else {
            wanted
        };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                target as i32,
                element as i32
            )
        );
    }
}
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const HOST_ENDIAN_FLAG: u32 = 0x011b_7b89;
const PLATFORM_WRITER_CONSTRUCT: u32 = 0x00e0_2bb0;
const PLATFORM_WRITER_DESTRUCT: u32 = 0x00e0_2c70;
const PLATFORM_WRITE_OBJECT: u32 = 0x00e0_2a80;
// Typed from 00e0b850
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn write_data(
    e: &mut Engine,
    stream: u32,
    tables: Ptr,
    first_low: u32,
    first_high: u32,
    second_low: u32,
    second_high: u32,
    data: u32,
    size: u32,
    swap_flag: u32,
) -> i32 {
    let tables = tables.addr();
    e.with_stack(0x14, |e, locals| {
        let archive = locals.addr();
        let cell = locals.addr() + 0x10;
        typed_call!(
            FAMILY,
            0x00d6_0830,
            crate::havok::dispatch_ops::hkoarchive::hk_oarchive_constructor(
                e,
                Ptr::new(archive),
                Ptr::new(stream),
                swap_flag.to_le_bytes()[0]
            )
        );
        e.call(ARCHIVE_WRITE_64U, &args![archive, first_low, first_high]);
        let fail = |e: &mut Engine| -> i32 {
            typed_call!(
                FAMILY,
                0x00d6_0590,
                crate::havok::dispatch_ops::hkoarchive::hk_oarchive_destructor(
                    e,
                    Ptr::new(archive)
                )
            );
            -1
        };
        if !stream_is_ok(e, stream, cell) {
            return fail(e);
        }
        e.call(ARCHIVE_WRITE_64U, &args![archive, second_low, second_high]);
        if !stream_is_ok(e, stream, cell) {
            return fail(e);
        }
        let first_count = e.mem.u32(tables + 4);
        e.call(ARCHIVE_WRITE_32U, &args![archive, first_count]);
        let mut written = 0x14u32;
        for index in 0..first_count {
            let entries = e.mem.u32(tables);
            let word = e.mem.u32(entries.wrapping_add(index.wrapping_mul(8)));
            e.call(ARCHIVE_WRITE_32, &args![archive, word]);
            let entries = e.mem.u32(tables);
            let word = e.mem.u32(entries.wrapping_add(index.wrapping_mul(8)) + 4);
            e.call(ARCHIVE_WRITE_32, &args![archive, word]);
            if !stream_is_ok(e, stream, cell) {
                return fail(e);
            }
            written = written.wrapping_add(8);
        }
        let second_count = e.mem.u32(tables + 0x10);
        e.call(ARCHIVE_WRITE_32U, &args![archive, second_count]);
        written = written.wrapping_add(4);
        for index in 0..second_count {
            let entries = e.mem.u32(tables + 0xc);
            let at = entries.wrapping_add(index.wrapping_mul(0x10));
            let word = e.mem.u32(at);
            e.call(ARCHIVE_WRITE_32, &args![archive, word]);
            let entries = e.mem.u32(tables + 0xc);
            let at = entries.wrapping_add(index.wrapping_mul(0x10));
            let word = e.mem.u32(at + 4);
            e.call(ARCHIVE_WRITE_64U, &args![archive, word, 0u32]);
            let entries = e.mem.u32(tables + 0xc);
            let at = entries.wrapping_add(index.wrapping_mul(0x10));
            let word = e.mem.u32(at + 8);
            e.call(ARCHIVE_WRITE_64U, &args![archive, word, 0u32]);
            if !stream_is_ok(e, stream, cell) {
                return fail(e);
            }
            written = written.wrapping_add(0x14);
        }
        e.call(ARCHIVE_WRITE_32U, &args![archive, size]);
        if !stream_is_ok(e, stream, cell) {
            return fail(e);
        }
        e.vcall(stream, 0x10, &args![data, size]);
        if !stream_is_ok(e, stream, cell) {
            return fail(e);
        }
        typed_call!(
            FAMILY,
            0x00d6_0590,
            crate::havok::dispatch_ops::hkoarchive::hk_oarchive_destructor(e, Ptr::new(archive))
        );
        written.wrapping_add(size).wrapping_add(4) as i32
    })
}

// Typed from 00e0ba10
pub fn read_object(
    e: &mut Engine,
    stream: Ptr,
    block_out: Ptr,
    size_out: Ptr,
    relocations: Ptr,
    second_out: Ptr,
) -> u64 {
    let stream = stream.addr();
    e.with_stack(0x30, |e, frame| {
        let value = frame.addr();
        let count_cell = frame.addr() + 8;
        let relocation_count_cell = frame.addr() + 0xc;
        let cell = frame.addr() + 0x10;
        let array = frame.addr() + 0x14;
        e.vcall(stream, 0x10, &args![value, 8u32]);
        if !stream_is_ok(e, stream, cell) {
            return 0;
        }
        e.vcall(stream, 0x10, &args![second_out, 8u32]);
        if !stream_is_ok(e, stream, cell) {
            return 0;
        }
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, NOT_OWNED);
        e.vcall(stream, 0x10, &args![count_cell, 4u32]);
        // Empties the local array: the size to 0, the data freed unless it is not owned.
        let empty_array = |e: &mut Engine| {
            let allocator = router_allocator(e);
            let capacity = e.mem.u32(array + 8);
            e.mem.set_u32(array + 4, 0);
            if (capacity as i32) >= 0 {
                let data = e.mem.u32(array);
                let bytes = (capacity & CAPACITY_MASK).wrapping_mul(8);
                e.vcall(allocator, 0x10, &args![data, bytes]);
            }
        };
        if !stream_is_ok(e, stream, cell) {
            empty_array(e);
            return 0;
        }
        let fixups = e.mem.u32(count_cell);
        let allocator = router_allocator(e);
        reserve_at_least(e, allocator, array, fixups, 8);
        e.mem.set_u32(array + 4, fixups);
        for index in 0..fixups {
            let entries = e.mem.u32(array);
            let entry = entries.wrapping_add(index.wrapping_mul(8));
            e.vcall(stream, 0x10, &args![entry, 4u32]);
            e.vcall(stream, 0x10, &args![entry + 4, 4u32]);
            if !stream_is_ok(e, stream, cell) {
                empty_array(e);
                return 0;
            }
        }
        e.vcall(stream, 0x10, &args![relocation_count_cell, 4u32]);
        if !stream_is_ok(e, stream, cell) {
            empty_array(e);
            return 0;
        }
        let relocation_count = e.mem.u32(relocation_count_cell);
        let allocator = router_allocator(e);
        reserve_at_least(e, allocator, relocations.addr(), relocation_count, 0x18);
        e.mem.set_u32(relocations.addr() + 4, relocation_count);
        for index in 0..relocation_count {
            let entries = e.mem.u32(relocations.addr());
            let entry = entries.wrapping_add(index.wrapping_mul(0x18));
            e.vcall(stream, 0x10, &args![entry, 4u32]);
            e.vcall(stream, 0x10, &args![entry + 8, 8u32]);
            e.vcall(stream, 0x10, &args![entry + 0x10, 8u32]);
            if !stream_is_ok(e, stream, cell) {
                empty_array(e);
                return 0;
            }
        }
        e.vcall(stream, 0x10, &args![size_out, 4u32]);
        if !stream_is_ok(e, stream, cell) {
            empty_array(e);
            return 0;
        }
        let size = e.mem.u32(size_out.addr());
        let allocator = router_allocator(e);
        let block = typed_call!(
            FAMILY,
            0x00c8_5690,
            crate::havok::object_ops::hkmemoryrouter::hk_memory_router_easy_alloc(
                e, allocator, size
            )
        );
        let size = e.mem.u32(size_out.addr());
        e.vcall(stream, 0x10, &args![block, size]);
        if !stream_is_ok(e, stream, cell) {
            let allocator = router_allocator(e);
            typed_call!(
                FAMILY,
                0x00c8_56c0,
                crate::havok::object_ops::hkmemoryrouter::hk_memory_router_easy_free(
                    e, allocator, block
                )
            );
            empty_array(e);
            return 0;
        }
        for index in 0..fixups {
            let entries = e.mem.u32(array);
            let at = entries.wrapping_add(index.wrapping_mul(8));
            let offset = e.mem.u32(at);
            if (offset as i32) >= 0 {
                let target = e.mem.u32(at + 4).wrapping_add(block);
                e.mem.set_u32(offset.wrapping_add(block), target);
            }
        }
        e.mem.set_u32(block_out.addr(), block);
        let low = e.mem.u32(value);
        let high = e.mem.u32(value + 4);
        empty_array(e);
        u64::from(low) | u64::from(high) << 32
    })
}

// Typed from 00e0bd40
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn write_object(
    e: &mut Engine,
    stream: u32,
    rules: u32,
    first_low: u32,
    first_high: u32,
    object: u32,
    class: u32,
    relocations: Ptr,
) -> i32 {
    e.with_stack(0x64, |e, frame| {
        let base = frame.addr();
        // The exe's frame: the local array at +0, the platform writer at +0xc, the array stream
        // writer at +0x1c and the relocation record (0x34 bytes) at +0x30.
        let (bytes, writer, stream_writer, record) = (base, base + 0xc, base + 0x1c, base + 0x30);
        e.call(PLATFORM_WRITER_CONSTRUCT, &args![writer, rules]);
        e.mem.set_u32(bytes, 0);
        e.mem.set_u32(bytes + 4, 0);
        e.mem.set_u32(bytes + 8, NOT_OWNED);
        typed_call!(
            FAMILY,
            0x00cc_06f0,
            crate::havok::dispatch_ops::hkostream::hk_array_stream_writer_constructor(
                e,
                Ptr::new(stream_writer),
                Ptr::new(bytes),
                1u32
            )
        );
        for array in 0..4 {
            e.mem.set_u32(record + 12 * array, 0);
            e.mem.set_u32(record + 12 * array + 4, 0);
            e.mem.set_u32(record + 12 * array + 8, NOT_OWNED);
        }
        e.mem.set_u32(record + 0x30, 0);
        e.call(
            PLATFORM_WRITE_OBJECT,
            &args![writer, stream_writer, object, class, record],
        );
        let relocations = relocations.addr();
        let appended = e.mem.u32(record + 0x10);
        let needed = e.mem.u32(relocations + 4).wrapping_add(appended);
        let allocator = router_allocator(e);
        let capacity = e.mem.u32(relocations + 8) & CAPACITY_MASK;
        if (capacity as i32) < needed as i32 {
            let doubled = capacity.wrapping_add(capacity);
            let wanted = if (needed as i32) >= doubled as i32 {
                needed
            } else {
                doubled
            };
            typed_call!(
                FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(relocations),
                    wanted as i32,
                    0x18u32 as i32
                )
            );
        }
        if (e.mem.u32(record + 0x10) as i32) > 0 {
            let mut index = 0i32;
            let mut offset = 0u32;
            loop {
                let allocator = router_allocator(e);
                let capacity = e.mem.u32(relocations + 8) & CAPACITY_MASK;
                if e.mem.u32(relocations + 4) == capacity {
                    typed_call!(
                        FAMILY,
                        0x00c9_0940,
                        crate::havok::world::reserve_more(
                            e,
                            Ptr::new(allocator),
                            Ptr::new(relocations),
                            0x18u32 as i32
                        )
                    );
                }
                let size = e.mem.u32(relocations + 4);
                let data = e.mem.u32(relocations);
                let entry = data.wrapping_add(size.wrapping_mul(0x18));
                e.mem.set_u32(relocations + 4, size.wrapping_add(1));
                let source = e.mem.u32(record + 0xc);
                let word = e.mem.u32(source.wrapping_add(offset));
                e.mem.set_u32(entry, word);
                let source = e.mem.u32(record + 0xc);
                let word = e.mem.u32(source.wrapping_add(offset) + 4);
                e.mem.set_u32(entry + 8, word);
                e.mem.set_u32(entry + 0xc, 0);
                let source = e.mem.u32(record + 0xc);
                let word = e.mem.u32(source.wrapping_add(offset) + 8);
                e.mem.set_u32(entry + 0x10, word);
                e.mem.set_u32(entry + 0x14, 0);
                index += 1;
                offset = offset.wrapping_add(0x10);
                if index >= e.mem.i32(record + 0x10) {
                    break;
                }
            }
        }
        let swap = e.mem.u8(rules + 1) != e.mem.u8(HOST_ENDIAN_FLAG);
        let data = e.mem.u32(bytes);
        let size = e.mem.u32(bytes + 4);
        let result = typed_call!(
            FAMILY,
            0x00e0_b850,
            crate::havok::link_ops::hkobjectserialize::write_data(
                e,
                stream,
                Ptr::new(record),
                first_low,
                first_high,
                class,
                0,
                data,
                size,
                u32::from(swap)
            )
        );
        typed_call!(
            FAMILY,
            0x00e0_28e0,
            crate::havok::service_ops::hkrelocationinfo::hk_relocation_info_destructor(
                e,
                Ptr::new(record)
            )
        );
        typed_call!(
            FAMILY,
            0x00cc_0780,
            crate::havok::dispatch_ops::hkostream::hk_array_stream_writer_destructor(
                e,
                Ptr::new(stream_writer)
            )
        );
        let allocator = router_allocator(e);
        let capacity = e.mem.u32(bytes + 8);
        e.mem.set_u32(bytes + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(bytes);
            e.vcall(allocator, 0x10, &args![data, capacity & CAPACITY_MASK]);
        }
        e.mem.set_u32(bytes, 0);
        e.mem.set_u32(bytes + 8, NOT_OWNED);
        e.call(PLATFORM_WRITER_DESTRUCT, &args![writer]);
        result
    })
}
