use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const DIRECTORY_ATTRIBUTE: u32 = 0x10;
const FIND_CLOSE: u32 = 0x00fd_f064;
const FIND_FIRST_FILE: u32 = 0x00fd_f070;
const FIND_NEXT_FILE: u32 = 0x00fd_f068;
const FRAME_FIND_DATA: u32 = 0x134;
const FRAME_NATIVE_PATH: u32 = 0x1c;
const FRAME_PATH: u32 = 0xa8;
const GET_FILE_ATTRIBUTES: u32 = 0x00fd_f160;
const NATIVE_PATH_POINTER: u32 = 0x011b_3dc0;
const STRING_BUFFER_APPEND: u32 = 0x00d6_1df0;
const STRING_BUFFER_ENDS_WITH: u32 = 0x00d6_1700;
const STRING_BUFFER_FROM_TEXT: u32 = 0x00d6_1a50;
const STRING_BUFFER_NEW: u32 = 0x00cb_bd80;
const STRING_BUFFER_REPLACE: u32 = 0x00d6_1840;
const STRING_COMPARE: u32 = 0x00cb_0fa0;
const TEXT_DOT: u32 = 0x0104_4c28;
const TEXT_DOT_DOT: u32 = 0x010a_2560;
const TEXT_SLASH: u32 = 0x0106_3cbc;
const TEXT_STAR: u32 = 0x0101_ffbc;
const UNIX_EPOCH_FILETIME: u64 = 0x019d_b1de_d53e_8000;
fn add_directory_entry(e: &mut Engine, entries: u32, name: u32, time: u32, kind: u32) {
    let size = e.mem.u32(entries + 4);
    if size == e.mem.u32(entries + 8) & 0x3fff_ffff {
        let allocator = e.mem.u32(entries + 0xc);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                Ptr::new(allocator),
                Ptr::new(entries),
                0xcu32 as i32
            )
        );
    }
    let size = e.mem.u32(entries + 4);
    let data = e.mem.u32(entries);
    let slot = data.wrapping_add(size.wrapping_mul(12));
    e.mem.set_u32(entries + 4, size.wrapping_add(1));
    let allocator = e.mem.u32(entries + 0xc);
    let copy = e.call(STRING_COPY, &args![name, allocator]).u32();
    e.mem.set_u32(slot + 8, kind);
    e.mem.set_u32(slot + 4, time);
    e.mem.set_u32(slot, copy);
}
fn release_string_buffer(e: &mut Engine, buffer: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0xc);
    let capacity = e.mem.u32(buffer + 8);
    e.mem.set_u32(buffer + 4, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(buffer);
        e.vcall(allocator, 0x10, &args![data, capacity & 0x3fff_ffff]);
    }
}
const STRING_COPY: u32 = 0x00cb_1160;
const GET_CURRENT_PROCESS: u32 = 0x00fd_f110;
const LOAD_LIBRARY: u32 = 0x00fd_f0b0;
const OUTPUT_DEBUG_STRING: u32 = 0x00fd_f16c;
fn load_symbol(e: &mut Engine, state: u32, name: u32) -> u32 {
    let module = e.mem.u32(state);
    e.call(GET_PROC_ADDRESS, &args![module, name]).u32()
}
const GET_PROC_ADDRESS: u32 = 0x00fd_f0ac;
// Typed from 00da25a0
pub fn a_directory_is_listed_with_files_timed_in_seconds_and_dots_skipped(
    e: &mut Engine,
    path: u32,
    entries: u32,
) -> u32 {
    e.with_stack(0x274, |e, frame| {
        let base = frame.addr();
        let native = base + FRAME_NATIVE_PATH;
        let source = base + FRAME_PATH;
        let find = base + FRAME_FIND_DATA;
        e.call(STRING_BUFFER_NEW, &args![native]);
        e.call(STRING_BUFFER_FROM_TEXT, &args![source, path]);
        if (e.mem.u32(source + 4).wrapping_sub(1) as i32) > 0 {
            e.call(
                STRING_BUFFER_REPLACE,
                &args![source, 0x5cu32, 0x2fu32, 1u32],
            );
            if e.call(STRING_BUFFER_ENDS_WITH, &args![source, TEXT_SLASH])
                .u32()
                == 0
            {
                e.call(STRING_BUFFER_APPEND, &args![source, TEXT_SLASH]);
            }
            let text = e.mem.u32(source);
            let convert = e.mem.u32(NATIVE_PATH_POINTER);
            e.call(convert, &args![text, native]);
        }
        release_string_buffer(e, source);
        let text = e.mem.u32(native);
        let attributes = e.call(GET_FILE_ATTRIBUTES, &args![text]).u32();
        if attributes == 0xffff_ffff || (attributes >> 4) & 1 == 0 {
            release_string_buffer(e, native);
            return 1;
        }
        if e.mem.u32(native + 4).wrapping_sub(1) != 0 {
            e.call(STRING_BUFFER_APPEND, &args![native, TEXT_STAR]);
        }
        let text = e.mem.u32(native);
        let handle = e.call(FIND_FIRST_FILE, &args![text, find]).u32();
        if handle != 0xffff_ffff {
            loop {
                let name = find + 0x2c;
                let is_dot = e.call(STRING_COMPARE, &args![name, TEXT_DOT]).u32() == 0;
                if !is_dot && e.call(STRING_COMPARE, &args![name, TEXT_DOT_DOT]).u32() != 0 {
                    if e.mem.u32(find) & DIRECTORY_ATTRIBUTE == 0 {
                        let low = e.mem.u32(find + 0x14);
                        let high = e.mem.u32(find + 0x18);
                        let ticks = ((u64::from(high) << 32) | u64::from(low))
                            .wrapping_sub(UNIX_EPOCH_FILETIME)
                            as i64;
                        let seconds = u32::from_le_bytes(
                            (ticks / 10_000_000).to_le_bytes()[..4].try_into().unwrap(),
                        );
                        add_directory_entry(e, entries, name, seconds, 1);
                    } else {
                        add_directory_entry(e, entries, name, 0, 2);
                    }
                }
                if e.call(FIND_NEXT_FILE, &args![handle, find]).u32() == 0 {
                    break;
                }
            }
        }
        e.call(FIND_CLOSE, &args![handle]);
        release_string_buffer(e, native);
        0
    })
}

// Typed from 00da2840
pub fn the_library_is_loaded_and_its_entry_points_stored_in_order(e: &mut Engine, state: u32) {
    let library_name = e.mem.u32(0x011b_76d0);
    let module = e.call(LOAD_LIBRARY, &args![library_name]).u32();
    e.mem.set_u32(state, module);
    if module == 0 {
        e.call(OUTPUT_DEBUG_STRING, &args![0x010d_4da0u32]);
        if e.mem.u32(state) == 0 {
            return;
        }
    }
    e.mem.set_u32(state + 4, 1);
    let symbol = load_symbol(e, state, 0x010d_4d90);
    e.mem.set_u32(state + 8, symbol);
    let symbol = load_symbol(e, state, 0x010d_4d78);
    e.mem.set_u32(state + 0xc, symbol);
    if symbol == 0 {
        e.call(OUTPUT_DEBUG_STRING, &args![0x010d_4cf8u32]);
    }
    let names = [
        (0x10u32, 0x010d_4ce4u32),
        (0x14, 0x010d_4cd4),
        (0x18, 0x010d_4cc0),
        (0x1c, 0x010d_4cb4),
        (0x20, 0x010d_4c98),
        (0x24, 0x010d_4c84),
        (0x28, 0x010d_4c6c),
        (0x2c, 0x010d_4c60),
    ];
    for (slot, name) in names {
        let symbol = load_symbol(e, state, name);
        e.mem.set_u32(state + slot, symbol);
    }
    let get_options = e.mem.u32(state + 0x10);
    let options = e.call(get_options, &args![]).u32();
    let set_options = e.mem.u32(state + 0x14);
    e.call(set_options, &args![options | 0x8000_0010]);
    let process = e.call(GET_CURRENT_PROCESS, &args![]).u32();
    let initialize = e.mem.u32(state + 8);
    e.call(initialize, &args![process, 0u32, 1u32]);
}
