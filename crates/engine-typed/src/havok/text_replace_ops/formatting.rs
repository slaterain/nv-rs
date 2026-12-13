use crate::havok::{
    dispatch_ops::{
        hkstring::hk_string_vsnprintf,
        hkstringbuf::{capacity, reserve_for, temp_allocator},
        layouts::HkStringBuf,
    },
    FAMILY,
};
use engine_core::prelude::*;
use engine_core::typed_call;

fn argument_block(e: &mut Engine, args: &[u32]) -> u32 {
    let count = u32::try_from(args.len()).unwrap().max(1);
    let block = e.mem.alloc(count * 4);
    for (index, &word) in (0u32..).zip(args) {
        e.mem.set_u32(block + 4 * index, word);
    }
    block
}

// Typed from 00cb0f60
pub fn format_into_array(e: &mut Engine, words: &[u32]) -> Ret {
    let [destination, count, format, arguments @ ..] = words else {
        panic!(
            "hkString::snprintf needs 3 argument words, got {}",
            words.len()
        )
    };
    let block = argument_block(e, arguments);
    let result = typed_call!(
        FAMILY,
        0x00cb_0f50,
        hk_string_vsnprintf(e, Ptr::new(*destination), *count, Ptr::new(*format), block)
    );
    e.mem.free(block);
    result.into_ret()
}

fn resize(e: &mut Engine, buffer: Ptr<HkStringBuf>, end: i32) {
    let size = end.wrapping_add(1);
    let allocator = temp_allocator(e);
    reserve_for(e, allocator, buffer, size);
    let data = e.get(buffer, HkStringBuf::m_data);
    e.set(buffer, HkStringBuf::m_size, size);
    e.mem.set_u8(data.addr().wrapping_add_signed(end), 0);
}

// Typed from 00d61d00
pub fn format_string_buffer(e: &mut Engine, words: &[u32]) -> Ret {
    let [this, format, arguments @ ..] = words else {
        panic!("00d61d00 needs 2 argument words, got {}", words.len())
    };
    let buffer = Ptr::new(*this);
    let block = argument_block(e, arguments);
    loop {
        let room = capacity(e, buffer);
        let data = e.get(buffer, HkStringBuf::m_data);
        let result = typed_call!(
            FAMILY,
            0x00cb_0f50,
            hk_string_vsnprintf(e, data.cast(), room as u32, Ptr::new(*format), block)
        );
        let end = if result < 0 {
            room.wrapping_mul(2).max(255)
        } else {
            result
        };
        resize(e, buffer, end);
        if (0..room).contains(&result) {
            break;
        }
    }
    e.mem.free(block);
    Ret::default()
}

// Typed from 00d61e30
pub fn append_six_strings(e: &mut Engine, words: &[u32]) -> Ret {
    assert_eq!(
        words.len(),
        7,
        "hkStringBuf::appendJoin needs 7 argument words, got {}",
        words.len()
    );
    let buffer = Ptr::new(words[0]);
    let mut offset = e.get(buffer, HkStringBuf::m_size).wrapping_sub(1);
    let mut end = offset;
    let mut lengths = [0i32; 6];
    let parts = &words[1..];
    for (&part, len) in parts.iter().zip(&mut lengths) {
        if part == 0 {
            break;
        }
        *len = typed_call!(
            FAMILY,
            0x00cb_10d0,
            crate::havok::dispatch_ops::hkstring::hk_string_str_len(e, Ptr::new(part))
        );
        end = end.wrapping_add(*len);
    }
    resize(e, buffer, end);
    for (&part, len) in parts.iter().zip(lengths) {
        if part == 0 {
            break;
        }
        let data = e.get(buffer, HkStringBuf::m_data);
        typed_call!(
            FAMILY,
            0x00cb_1260,
            crate::havok::callback_ops::hkstring::hk_string_mem_cpy(
                e,
                Ptr::new(data.addr().wrapping_add_signed(offset)),
                Ptr::new(part),
                len as u32
            )
        );
        offset = offset.wrapping_add(len);
    }
    Ret::default()
}
