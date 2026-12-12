use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const FORMAT_SIGNED: u32 = 0x0102_0774;
fn format_and_write(e: &mut Engine, this: Ptr, format: u32, words: &[u32]) -> Ptr {
    e.with_stack(FORMAT_BUFFER_SIZE, |e, buffer| {
        let mut arguments = vec![buffer.addr(), FORMAT_BUFFER_SIZE, format];
        arguments.extend_from_slice(words);
        e.call(SNPRINTF, &arguments);
        let writer = e.mem.u32(this.addr() + 8);
        typed_call!(
            FAMILY,
            0x00cc_0080,
            crate::havok::dispatch_ops::hkostream::writes_the_text_or_the_null_marker(
                e,
                Ptr::new(writer),
                buffer
            )
        );
    });
    this
}
const FORMAT_BUFFER_SIZE: u32 = 0x2728;
const SNPRINTF: u32 = 0x00cb_0f60;
const FORMAT_UNSIGNED: u32 = 0x010c_1a98;
const FORMAT_FLOAT: u32 = 0x0109_4cf0;
// Typed from 00cc01e0
pub fn write_signed_short(e: &mut Engine, this: Ptr, value: i16) -> Ptr {
    format_and_write(e, this, FORMAT_SIGNED, &[i32::from(value) as u32])
}

// Typed from 00cc0230
pub fn write_unsigned_short(e: &mut Engine, this: Ptr, value: u16) -> Ptr {
    format_and_write(e, this, FORMAT_UNSIGNED, &[u32::from(value)])
}

// Typed from 00cc0280
pub fn hk_ostream_shl_ov3(e: &mut Engine, this: Ptr, value: u32) -> Ptr {
    format_and_write(e, this, FORMAT_SIGNED, &[value])
}

// Typed from 00cc02d0
pub fn hk_ostream_shl_ov4(e: &mut Engine, this: Ptr, value: u32) -> Ptr {
    format_and_write(e, this, FORMAT_UNSIGNED, &[value])
}

// Typed from 00cc0320
pub fn hk_ostream_shl_ov5(e: &mut Engine, this: Ptr, value: u32) -> Ptr {
    let double = x87_load32(value).to_bits();
    format_and_write(
        e,
        this,
        FORMAT_FLOAT,
        &[
            u32::from_le_bytes(double.to_le_bytes()[..4].try_into().unwrap()),
            u32::from_le_bytes(double.to_le_bytes()[4..].try_into().unwrap()),
        ],
    )
}
