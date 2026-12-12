use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn quiet_word(e: &Engine, at: u32) -> u32 {
    x87_quiet_bits(e.mem.u32(at))
}
// Typed from 00e31b20
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn write_compressed_vector_samples(
    e: &mut Engine,
    this: Ptr,
    mask: u8,
    wide: u32,
    mean: u32,
    low: u32,
    high: u32,
    last: i32,
    samples: u32,
) {
    let array = this.addr() + 0x74;
    let bits = u32::from(mask);
    typed_call!(
        FAMILY,
        0x00e3_1850,
        crate::havok::dispatch_ops::support_113_appends_zero_bytes::pads_to_the_alignment(
            e,
            4u32,
            Ptr::new(array)
        )
    );
    for lane in 0..3u32 {
        let bit = 1u32 << lane;
        if bits & (bit << 4) != 0 {
            let value = quiet_word(e, low + 4 * lane);
            typed_call!(FAMILY,0x00e3_1b00, crate::havok::object_ops::support_113_stores_the_word_in_the_new_bytes::stores_the_float_in_the_new_bytes(e, f32::from_bits(value), Ptr::new(array)));
            let value = quiet_word(e, high + 4 * lane);
            typed_call!(FAMILY,0x00e3_1b00, crate::havok::object_ops::support_113_stores_the_word_in_the_new_bytes::stores_the_float_in_the_new_bytes(e, f32::from_bits(value), Ptr::new(array)));
        } else if bits & bit != 0 {
            let value = quiet_word(e, mean + 4 * lane);
            typed_call!(FAMILY,0x00e3_1b00, crate::havok::object_ops::support_113_stores_the_word_in_the_new_bytes::stores_the_float_in_the_new_bytes(e, f32::from_bits(value), Ptr::new(array)));
        }
    }
    if mask & 0xf0 != 0 && last >= 0 {
        for sample in 0..=last as u32 {
            for lane in 0..3u32 {
                if bits & ((1 << lane) << 4) == 0 {
                    continue;
                }
                let low_word = quiet_word(e, low + 4 * lane);
                let high_word = quiet_word(e, high + 4 * lane);
                let data = e.mem.u32(samples);
                let value = quiet_word(e, data.wrapping_add((lane + 4 * sample).wrapping_mul(4)));
                if wide == 0 {
                    let byte = u32::from(typed_call!(
                        FAMILY,
                        0x00e3_0f70,
                        crate::havok::sdk::support_113_calls_the_table_entry::packs_a_byte(
                            e,
                            f32::from_bits(low_word),
                            f32::from_bits(high_word),
                            f32::from_bits(value)
                        )
                    )) & 0xff;
                    typed_call!(FAMILY,0x00e3_17c0, crate::havok::object_ops::support_113_appends_and_grows_when_full::appends_and_grows_when_full(e, byte as u8, Ptr::new(array)));
                } else {
                    let word = typed_call!(
                        FAMILY,
                        0x00e3_0fb0,
                        crate::havok::sdk::support_113_calls_the_table_entry::packs_a_word(
                            e,
                            f32::from_bits(low_word),
                            f32::from_bits(high_word),
                            f32::from_bits(value)
                        )
                    );
                    typed_call!(FAMILY,0x00e3_1ad0, crate::havok::object_ops::support_113_stores_the_word_in_the_new_bytes::stores_the_word_in_the_new_bytes(e, word, Ptr::new(array)));
                }
            }
        }
    }
}
