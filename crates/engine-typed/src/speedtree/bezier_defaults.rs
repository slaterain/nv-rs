//! Default construction of the branch parameter spline.

use crate::forms::{self, word_vector};
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

const CONSTRUCT_SPLINE_VECTOR: u32 = 0x00b3_1270;

// Typed from 00b37590
/// Constructs a spline with its default 0, 1, 0 values and five empty member vectors.
///
/// The exception frame is not translated.
pub fn construct_spline(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, 0);
    e.mem.set_f32(base.wrapping_add(4), 1.0);
    e.mem.set_u32(base.wrapping_add(8), 0);
    e.call(CONSTRUCT_SPLINE_VECTOR, &args![base.wrapping_add(0x0c)]);
    e.call(CONSTRUCT_SPLINE_VECTOR, &args![base.wrapping_add(0x24)]);
    typed_call!(
        forms::FAMILY,
        0x0044_9fd0,
        word_vector::word_vector_construct(e, base.wrapping_add(0x3c))
    );
    e.call(CONSTRUCT_SPLINE_VECTOR, &args![base.wrapping_add(0x54)]);
    e.call(CONSTRUCT_SPLINE_VECTOR, &args![base.wrapping_add(0x6c)]);
    this
}
