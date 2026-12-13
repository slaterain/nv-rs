use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn read_variable_integer(e: &mut Engine, this: u32) -> u64 {
    let first = read_byte(e, this);
    let negative = first & 1 != 0;
    let mut value = u64::from((first >> 1) & 0x3f);
    let mut shift = 6u32;
    let mut byte = first;
    while byte & 0x80 != 0 {
        byte = read_byte(e, this);
        let piece = e
            .call(SHIFT_LEFT_64, &args![u64::from(byte & 0x7f), shift])
            .u64();
        value |= piece;
        shift = shift.wrapping_add(7);
    }
    if negative {
        value.wrapping_neg()
    } else {
        value
    }
}
const SHIFT_LEFT_64: u32 = 0x00ec_7810;
fn read_byte(e: &mut Engine, this: u32) -> u8 {
    e.with_stack(4, |e, buffer| {
        typed_call!(
            FAMILY,
            0x00dd_8fe0,
            crate::havok::record_ops::hkiarchive::hk_i_archive_read_array_generic(
                e,
                Ptr::new(this),
                buffer.addr(),
                1u32,
                1u32 as i32
            )
        );
        e.mem.u8(buffer.addr())
    })
}
// Typed from 00dc5bd0
pub fn read_int_32(e: &mut Engine, this: u32) -> u32 {
    u32::from_le_bytes(
        (read_variable_integer(e, this)).to_le_bytes()[..4]
            .try_into()
            .unwrap(),
    )
}
