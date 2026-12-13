use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn report_missing_handler(e: &mut Engine, f: u32, key: u32) {
    e.mem.set_u32(f + 0x40, f + 0x4c);
    e.mem.set_u32(f + 0x44, 0);
    e.mem.set_u32(f + 0x48, 0x8000_0080);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0xc);
    let mut capacity = (e.mem.u32(f + 0x48) & 0x3fff_ffff) as i32;
    if capacity < 1 {
        capacity = capacity.wrapping_add(capacity);
        if capacity <= 1 {
            capacity = 1;
        }
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(f + 0x40),
                capacity,
                1i32
            )
        );
    }
    let data = e.mem.u32(f + 0x40);
    e.mem.set_u32(f + 0x44, 1);
    e.mem.set_u8(data, 0);
    let data = e.mem.u32(f + 0x40);
    e.mem.set_u8(data, 0);
    e.call(FORMAT_INTO_ARRAY, &args![f + 0x40, NO_HANDLER_FORMAT, key]);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0xc);
    e.mem.set_u32(f + 0x44, 0);
    let capacity_word = e.mem.u32(f + 0x48);
    if (capacity_word as i32) >= 0 {
        let data = e.mem.u32(f + 0x40);
        e.vcall(allocator, 0x10, &args![data, capacity_word & 0x3fff_ffff]);
    }
}
const FORMAT_INTO_ARRAY: u32 = 0x00d6_1d00;
const NO_HANDLER_FORMAT: u32 = 0x010d_7cb0;
// Typed from 00dd9660
pub fn hk_command_router_consume_commands(e: &mut Engine, this: Ptr, out: Ptr, archive: Ptr) {
    e.with_stack(0xe0, |e, frame| {
        let f = frame.addr();
        // The frame, as the exe lays it out: the isOk out byte (+0x1B), the handler out word
        // (+0x1C), the router (+0x20), the command word (+0x24), eight bytes (+0x28), a quad
        // vector (+0x30), the message array (+0x40: data, size, capacity word) and its local
        // storage (+0x4C).
        e.mem.set_u32(f + 0x20, this.addr());
        loop {
            typed_call!(FAMILY,0x00dd_8fe0, crate::havok::record_ops::hkiarchive::hk_i_archive_read_array_generic(e, archive.cast(), f + 0x24, 1u32, 1i32));
            let command = e.mem.u32(f + 0x24);
            let command_byte = command.to_le_bytes()[0];
            if command_byte != 0xf0 {
                let key = u32::from(command_byte);
                let map = e.mem.u32(f + 0x20).wrapping_add(8);
                let missing = typed_call!(FAMILY,0x00cb_1980, crate::havok::group_ops::hkmap::hk_map_base_u32_get(e, Ptr::new(map), key, Ptr::new(f + 0x1c)));
                let handler = e.mem.u32(f + 0x1c);
                if missing == 0 && handler != 0 {
                    e.vcall(handler, 0xc, &args![command]);
                } else {
                    if command_byte == 0xb0 {
                        typed_call!(FAMILY,0x00dd_ac60, crate::havok::dispatch_ops::hkdisplayserializeistream::hk_display_serialize_i_stream_read_quad_vector4(e, archive, Ptr::new(f + 0x30)));
                        typed_call!(FAMILY,0x00dd_8fe0, crate::havok::record_ops::hkiarchive::hk_i_archive_read_array_generic(e, archive.cast(), f + 0x28, 8u32, 1i32));
                    } else if command_byte == 0xb1 {
                        typed_call!(FAMILY,0x00dd_ac60, crate::havok::dispatch_ops::hkdisplayserializeistream::hk_display_serialize_i_stream_read_quad_vector4(e, archive, Ptr::new(f + 0x30)));
                    }
                    report_missing_handler(e, f, key);
                }
            }
            let ok = typed_call!(FAMILY,0x00dd_90e0, crate::havok::record_ops::hkiarchive::hk_i_archive_is_ok(e, archive.cast(), Ptr::new(f + 0x1b))).addr();
            if e.mem.u8(ok) == 0 || command_byte == 0xf0 {
                break;
            }
        }
        e.mem.set_u8(out.addr(), 1);
    });
}
