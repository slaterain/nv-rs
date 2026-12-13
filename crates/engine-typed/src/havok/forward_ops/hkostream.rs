use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const FORMAT_INT64: u32 = 0x010c_9320;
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
const FORMAT_UINT64: u32 = 0x010c_9328;
// Typed from 00cc0370
pub fn shl_of_64_bit_numbers_passes_both_words_1(e: &mut Engine, this: Ptr, value: u64) -> Ptr {
    format_and_write(
        e,
        this,
        FORMAT_INT64,
        &[
            u32::from_le_bytes((value).to_le_bytes()[..4].try_into().unwrap()),
            (value >> 32) as u32,
        ],
    )
}

// Typed from 00cc03c0
pub fn shl_of_64_bit_numbers_passes_both_words_2(e: &mut Engine, this: Ptr, value: u64) -> Ptr {
    format_and_write(
        e,
        this,
        FORMAT_UINT64,
        &[
            u32::from_le_bytes((value).to_le_bytes()[..4].try_into().unwrap()),
            (value >> 32) as u32,
        ],
    )
}
