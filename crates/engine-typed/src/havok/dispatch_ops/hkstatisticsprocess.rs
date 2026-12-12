use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CONSTRUCTOR_FRAME_SIZE: u32 = 0x5c;
const FRAME_INFO_CLASS: u32 = 0x0126_c860;
const LAYOUT_RULES: u32 = 0x010d_6ae8;
const LAYOUT_RULES_COPY: u32 = 0x00dc_1680;
const PROCESS_VTABLE: u32 = 0x010d_1508;
const STATISTICS_PROCESS_PROCESS_VTABLE: u32 = 0x010d_7e28;
const STATISTICS_PROCESS_VTABLE: u32 = 0x010d_7e48;
const THOUSAND: u32 = 0x0101_7b70;
const WRITE_OBJECT: u32 = 0x00e0_bd40;
fn copy_words(e: &mut Engine, allocator: u32, dest: u32, source: u32) {
    let flags = e.mem.u32(dest + 8);
    let capacity = (flags & 0x3fff_ffff) as i32;
    let wanted = e.mem.i32(source + 4);
    if capacity < wanted {
        if (flags as i32) >= 0 {
            let data = e.mem.u32(dest);
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity as u32).wrapping_mul(4)],
            );
        }
        let cell = e.mem.alloc(4);
        e.mem.set_i32(cell, wanted.wrapping_mul(4));
        let block = e.vcall(allocator, 0xc, &args![cell]).u32();
        e.mem.set_u32(dest, block);
        let granted = e.mem.i32(cell);
        e.mem.free(cell);

        e.mem
            .set_i32(dest + 8, granted.wrapping_add((granted >> 31) & 3) >> 2);
    }
    let size = e.mem.i32(source + 4);
    let destination = e.mem.u32(dest);
    e.mem.set_i32(dest + 4, size);
    let words = e.mem.u32(source);
    if size > 0 {
        for i in 0..size as u32 {
            let word = e.mem.u32(words.wrapping_add(4 * i));
            e.mem.set_u32(destination.wrapping_add(4 * i), word);
        }
    }
}
fn free_if_owned(e: &mut Engine, allocator: u32, array: u32, flags: u32, bytes: u32) {
    if flags & 0x8000_0000 == 0 {
        let data = e.mem.u32(array);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
}
fn init_array(e: &mut Engine, array: u32) {
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const BASE_OBJECT_VTABLE: u32 = 0x0102_e388;
// Typed from 00ddbf00
pub fn hk_statistics_process_hk_statistics_process(e: &mut Engine, this: Ptr, source: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u16(base + 6, 1);
    e.mem.set_u32(base + 8, PROCESS_VTABLE);
    e.mem.set_u8(base + 0xc, 1);
    e.mem.set_u32(base, STATISTICS_PROCESS_VTABLE);
    e.mem.set_u32(base + 8, STATISTICS_PROCESS_PROCESS_VTABLE);
    init_array(e, base + 0x20);
    init_array(e, base + 0x2c);
    init_array(e, base + 0x38);
    // The exe's frame (00ddbf00: `SUB ESP,0x4c` and four pushes) holds the layout word at
    // +0x10, the throw-away array at +0x18, the writer at +0x24 and the frame info at +0x38.
    e.with_stack(CONSTRUCTOR_FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        let (layout, array, writer, frame_info) =
            (frame + 0x10, frame + 0x18, frame + 0x24, frame + 0x38);
        typed_call!(FAMILY,0x00e0_c320, crate::havok::dispatch_ops::hkmonitorstreamanalyzer::hk_monitor_stream_frame_info_hk_monitor_stream_frame_info(e, Ptr::new(frame_info)));
        e.mem.set_u32(frame_info, 0);
        e.mem.set_u32(frame_info + 0xc, 0);
        e.mem.set_u32(frame_info + 4, 0);
        e.mem.set_u32(frame_info + 8, 1);
        let ticks = typed_call!(FAMILY,0x00d6_0580, crate::havok::dispatch_ops::hkstopwatch::hk_stopwatch_get_ticks_per_second(e));
        let low = u32::from_le_bytes(ticks.to_le_bytes()[..4].try_into().unwrap());
        let high = (ticks >> 32) as u32;
        // The two `FILD`s: the 63 low bits, and the top bit as an `i64` (`-2^63` or 0) negated.
        let low_part = (u64::from(high & 0x7fff_ffff) << 32 | u64::from(low)) as i64;
        let top_part = (u64::from(high & 0x8000_0000) << 32) as i64;
        let total = rounded(low_part as f64 + -(top_part as f64));
        let numerator = e.mem.f64(THOUSAND);
        let per_tick = store_float(rounded(numerator / total));
        init_array(e, array);
        e.mem.set_u32(frame_info + 0x10, per_tick);
        e.mem.set_u32(frame_info + 0x14, 0x3f80_0000);
        typed_call!(FAMILY,0x00cc_06f0, crate::havok::dispatch_ops::hkostream::hk_array_stream_writer_constructor(e, Ptr::new(writer), Ptr::new(base + 0x2c), 1u32));
        e.call(LAYOUT_RULES_COPY, &args![layout, LAYOUT_RULES]);
        e.call(
            WRITE_OBJECT,
            &args![
                writer,
                layout,
                1u32,
                0u32,
                frame_info,
                FRAME_INFO_CLASS,
                array
            ],
        );
        typed_call!(FAMILY,0x00cc_0780, crate::havok::dispatch_ops::hkostream::hk_array_stream_writer_destructor(e, Ptr::new(writer)));
        let allocator = router_allocator(e);
        let flags = e.mem.u32(array + 8);
        e.mem.set_u32(array + 4, 0);
        free_if_owned(
            e,
            allocator,
            array,
            flags,
            (flags & 0x3fff_ffff).wrapping_mul(0x18),
        );
    });
    let allocator = router_allocator(e);
    copy_words(e, allocator, base + 0x20, source);
    this
}

// Typed from 00ddc0b0
pub fn destructor_body_frees_owned_arrays_and_restores_the_base_vtables(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, STATISTICS_PROCESS_VTABLE);
    e.mem.set_u32(base + 8, STATISTICS_PROCESS_PROCESS_VTABLE);
    for (array, element_size) in [(base + 0x38, 1u32), (base + 0x2c, 1), (base + 0x20, 4)] {
        let allocator = router_allocator(e);
        let flags = e.mem.u32(array + 8);
        e.mem.set_u32(array + 4, 0);
        free_if_owned(
            e,
            allocator,
            array,
            flags,
            (flags & 0x3fff_ffff).wrapping_mul(element_size),
        );
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 8, 0x8000_0000);
    }
    e.mem.set_u32(base + 8, PROCESS_VTABLE);
    e.mem.set_u32(base, BASE_OBJECT_VTABLE);
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
