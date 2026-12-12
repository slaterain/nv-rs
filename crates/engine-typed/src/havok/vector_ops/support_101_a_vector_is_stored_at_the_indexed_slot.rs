type Xmm = [f32; 4];
use engine_core::prelude::*;
fn movaps(e: &Engine, at: u32) -> Xmm {
    std::array::from_fn(|lane| {
        e.mem
            .f32(at.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")))
    })
}
fn store_xmm(e: &mut Engine, at: u32, v: Xmm) {
    for (lane, value) in v.iter().enumerate() {
        e.mem.set_f32(
            at.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")),
            *value,
        );
    }
}
// Typed from 00df30f0
pub fn a_vector_is_stored_at_the_indexed_slot(e: &mut Engine, vector: Ptr, index: u32, base: Ptr) {
    let value = movaps(e, vector.addr());
    store_xmm(e, base.addr().wrapping_add(index << 4), value);
}
