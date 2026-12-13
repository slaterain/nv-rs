use super::{load_vec, store_vec};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

fn read(e: &mut Engine, this: Ptr, buffer: u32, size: u32, count: u32) {
    typed_call!(
        FAMILY,
        0x00dd_8fe0,
        crate::havok::record_ops::hkiarchive::hk_i_archive_read_array_generic(
            e,
            this.cast(),
            buffer,
            size,
            count as i32
        )
    );
}

// Typed from 00ddac00
pub fn the_word_reader_fills_three_words(e: &mut Engine, this: Ptr, out: Ptr) {
    let target = out.addr();
    e.with_stack(8, |e, scratch| {
        let first = scratch.addr();
        let second = first + 4;
        e.mem.set_u32(first, this.addr());
        e.mem.set_u32(second, target);
        read(e, this, first, 4, 1);
        let word = e.mem.u32(first);
        e.mem.set_u32(target, word);
        read(e, this, second, 4, 1);
        let word = e.mem.u32(second);
        e.mem.set_u32(target + 4, word);
        read(e, this, second, 4, 1);
        let word = e.mem.u32(second);
        e.mem.set_u32(target + 8, word);
    });
}

// Typed from 00ddac60
pub fn hk_display_serialize_i_stream_read_quad_vector4(e: &mut Engine, this: Ptr, out: Ptr) {
    read(e, this, out.addr(), 4, 3);
    e.mem.set_u32(out.addr() + 0xc, 0);
}

// Typed from 00ddac80
pub fn hk_display_serialize_i_stream_read_transform(e: &mut Engine, this: Ptr, out: Ptr) {
    e.with_stack(0x50, |e, block| {
        let b = (block.addr() + 0xf) & !0xf;
        read(e, this, b + 0x10, 4, 3);
        e.mem.set_f32(b + 0x1c, 1.0);
        read(e, this, b + 0x20, 4, 4);
        let translation = load_vec(e, b + 0x10);
        store_vec(e, out.addr() + 0x30, translation);
        typed_call!(
            FAMILY,
            0x00cb_2d90,
            crate::havok::maths::rotation_from_quaternion(e, out, Ptr::new(b + 0x20))
        );
    });
}
