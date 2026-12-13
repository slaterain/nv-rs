use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ARCHIVE_WRITE_32: u32 = 0x00d6_0940;
const ARCHIVE_WRITE_FLOAT32: u32 = 0x00d6_09c0;
fn with_aligned_frame<R>(e: &mut Engine, below: u32, f: impl FnOnce(&mut Engine, u32) -> R) -> R {
    e.with_stack(below + 0x10, |e, raw| {
        let boundary = (raw.addr() + below + 0xf) & !0xf;
        f(e, boundary - below)
    })
}
fn write_float_result(e: &mut Engine, archive: u32, value: f64) {
    e.call(ARCHIVE_WRITE_FLOAT32, &args![archive, store_float(value)]);
}
fn write_vector_from(e: &mut Engine, archive: u32, function: u32, shape: u32, scratch: u32) {
    let vector = e.call(function, &args![shape, scratch]).u32();
    typed_call!(
        FAMILY,
        0x00dd_a730,
        crate::havok::object_ops::hkdisplayserializeostream::the_vector_writer_writes_three_floats(
            e,
            Ptr::new(archive),
            vector
        )
    );
}
const DISPLAY_ISTREAM_VTABLE: u32 = 0x010d_7dc8;
// Typed from 00dda7c0
pub fn the_two_lists_are_written_as_vectors_then_as_three_words(
    e: &mut Engine,
    this: u32,
    lists: u32,
) {
    let count = e.mem.i32(lists + 4);
    e.call(ARCHIVE_WRITE_32, &args![this, count as u32]);
    if count > 0 {
        let mut offset = 0u32;
        let mut left = count;
        loop {
            let data = e.mem.u32(lists);
            typed_call!(FAMILY,0x00dd_a730, crate::havok::object_ops::hkdisplayserializeostream::the_vector_writer_writes_three_floats(e, Ptr::new(this), data.wrapping_add(offset)));
            offset = offset.wrapping_add(0x10);
            left -= 1;
            if left == 0 {
                break;
            }
        }
    }
    let count = e.mem.i32(lists + 0x10);
    e.call(ARCHIVE_WRITE_32, &args![this, count as u32]);
    if count > 0 {
        let mut offset = 0u32;
        let mut left = count;
        loop {
            let data = e.mem.u32(lists + 0xc);
            typed_call!(FAMILY,0x00dd_a6b0, crate::havok::group_ops::support_99_the_constructor_builds_the_section_and_the_destructor_deletes_it::three_words_are_written_one_by_one(e, this, data.wrapping_add(offset)));
            offset = offset.wrapping_add(0x10);
            left -= 1;
            if left == 0 {
                break;
            }
        }
    }
}

// Typed from 00dda830
pub fn the_sizes_depend_on_the_type(e: &mut Engine, lists: u32) -> i32 {
    let total = e.mem.i32(lists + 0x10).wrapping_add(e.mem.i32(lists + 4));
    total.wrapping_mul(12).wrapping_add(8)
}

// Typed from 00dda8c0
pub fn the_first_types_write_their_transform_and_vectors(e: &mut Engine, this: u32, shape: u32) {
    // The exe aligns ESP, then `SUB ESP,0x64` and three pushes: a 0x70-byte frame with the vector
    // copy at +0x10 (type 1, 00dda91b), the two vectors of type 4 at +0x20 and +0x30 and the three
    // of type 5 at +0x40, +0x50 and +0x60 (00ddaa4e..00ddaada).
    with_aligned_frame(e, 0x70, |e, frame| {
        let kind = e.mem.u32(shape + 0x50);
        typed_call!(
            FAMILY,
            0x00d6_05b0,
            crate::havok::callback_ops::hkoarchive::hk_oarchive_write8(
                e,
                Ptr::new(this),
                kind.to_le_bytes()[0]
            )
        );
        if kind.wrapping_sub(1) > 8 {
            return;
        }
        match kind {
            1 => {
                typed_call!(FAMILY,0x00dd_a740, crate::havok::vector_ops::hkdisplayserializeostream::hk_display_serialize_o_stream_write_transform(e, Ptr::new(this), shape + 0x10));
                let copy = frame + 0x10;
                for lane in 0..4 {
                    let word = e.mem.u32(shape + 0x60 + 4 * lane);
                    e.mem.set_u32(copy + 4 * lane, word);
                }
                let lane_three = e.mem.u32(copy + 0xc);
                e.call(
                    ARCHIVE_WRITE_FLOAT32,
                    &args![this, x87_quiet_bits(lane_three)],
                );
                typed_call!(FAMILY,0x00dd_a730, crate::havok::object_ops::hkdisplayserializeostream::the_vector_writer_writes_three_floats(e, Ptr::new(this), copy));
                let word = e.mem.u32(shape + 0x70);
                e.call(ARCHIVE_WRITE_32, &args![this, word]);
                let word = e.mem.u32(shape + 0x74);
                e.call(ARCHIVE_WRITE_32, &args![this, word]);
            }
            2 => {
                typed_call!(FAMILY,0x00dd_a740, crate::havok::vector_ops::hkdisplayserializeostream::hk_display_serialize_o_stream_write_transform(e, Ptr::new(this), shape + 0x10));
                typed_call!(FAMILY,0x00dd_a730, crate::havok::object_ops::hkdisplayserializeostream::the_vector_writer_writes_three_floats(e, Ptr::new(this), shape + 0x60));
            }
            3 => {
                for getter in [0x00de_1150, 0x00de_1160] {
                    let vector = e.call(getter, &args![shape]).u32();
                    typed_call!(FAMILY,0x00dd_a730, crate::havok::object_ops::hkdisplayserializeostream::the_vector_writer_writes_three_floats(e, Ptr::new(this), vector));
                }
            }
            4 => {
                let scratch = frame + 0x20;
                write_vector_from(e, this, 0x00de_5300, shape, scratch);
                write_vector_from(e, this, 0x00de_5320, shape, scratch + 0x10);
                for getter in [0x00de_5350, 0x00de_5340] {
                    let value = e.call(getter, &args![shape]).f64();
                    write_float_result(e, this, value);
                }
                let word = typed_call!(
                    FAMILY,
                    0x00de_5360,
                    crate::havok::scalar::read_second_level(e, Ptr::new(shape))
                ) as u32;
                e.call(ARCHIVE_WRITE_32, &args![this, word]);
            }
            5 => {
                let scratch = frame + 0x40;
                write_vector_from(e, this, 0x00de_4920, shape, scratch);
                write_vector_from(e, this, 0x00de_48a0, shape, scratch + 0x10);
                write_vector_from(e, this, 0x00de_48c0, shape, scratch + 0x20);
                for getter in [0x00de_4900, 0x00de_48e0, 0x00de_48f0] {
                    let value = e.call(getter, &args![shape]).f64();
                    write_float_result(e, this, value);
                }
                let word = typed_call!(
                    FAMILY,
                    0x00de_4910,
                    crate::havok::scalar::read_first_level(e, Ptr::new(shape))
                ) as u32;
                e.call(ARCHIVE_WRITE_32, &args![this, word]);
            }
            6 => {
                typed_call!(FAMILY,0x00dd_a740, crate::havok::vector_ops::hkdisplayserializeostream::hk_display_serialize_o_stream_write_transform(e, Ptr::new(this), shape + 0x10));
                let lists = e.mem.u32(shape + 8);
                typed_call!(FAMILY,0x00dd_a7c0, crate::havok::group_ops::support_99_the_two_lists_are_written_as_vectors_then_as_three_words::the_two_lists_are_written_as_vectors_then_as_three_words(e, this, lists));
            }
            7 => {
                for getter in [0x00de_4df0, 0x00de_4de0, 0x00de_4e00] {
                    let vector = e.call(getter, &args![shape]).u32();
                    typed_call!(FAMILY,0x00dd_a730, crate::havok::object_ops::hkdisplayserializeostream::the_vector_writer_writes_three_floats(e, Ptr::new(this), vector));
                }
                let at = typed_call!(
                    FAMILY,
                    0x00de_4e10,
                    crate::havok::scalar::fourth_vector(e, Ptr::new(shape))
                )
                .addr();
                let bits = e.mem.u32(at);
                e.call(ARCHIVE_WRITE_FLOAT32, &args![this, x87_quiet_bits(bits)]);
            }
            _ => {
                // Types 8 and 9: two identical blocks in the code.
                typed_call!(FAMILY,0x00dd_a740, crate::havok::vector_ops::hkdisplayserializeostream::hk_display_serialize_o_stream_write_transform(e, Ptr::new(this), shape + 0x10));
                let bits = e.mem.u32(shape + 0x80);
                e.call(ARCHIVE_WRITE_FLOAT32, &args![this, x87_quiet_bits(bits)]);
                typed_call!(FAMILY,0x00dd_a730, crate::havok::object_ops::hkdisplayserializeostream::the_vector_writer_writes_three_floats(e, Ptr::new(this), shape + 0x60));
                typed_call!(FAMILY,0x00dd_a730, crate::havok::object_ops::hkdisplayserializeostream::the_vector_writer_writes_three_floats(e, Ptr::new(this), shape + 0x70));
                let word = e.mem.u32(shape + 0x84);
                e.call(ARCHIVE_WRITE_32, &args![this, word]);
                let word = e.mem.u32(shape + 0x88);
                e.call(ARCHIVE_WRITE_32, &args![this, word]);
            }
        }
    })
}

// Typed from 00ddabe0
pub fn the_display_input_stream_constructor_clears_the_flag_byte(
    e: &mut Engine,
    this: u32,
    reader: u32,
) -> u32 {
    typed_call!(FAMILY,0x00dd_9130, crate::havok::sdk::support_99_the_archive_over_a_reader_references_it::the_archive_over_a_reader_references_it(e, this, reader, this & 0xffff_ff00));
    e.mem.set_u32(this, DISPLAY_ISTREAM_VTABLE);
    this
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
