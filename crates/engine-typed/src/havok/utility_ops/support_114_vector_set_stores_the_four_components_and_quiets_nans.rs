use engine_core::prelude::*;
fn copied_word(bits: u32) -> u32 {
    x87_quiet_bits(bits)
}
// Typed from 00e53160
pub fn vector_set_stores_the_four_components_and_quiets_nans(
    e: &mut Engine,
    this: Ptr,
    x: f32,
    y: f32,
    z: f32,
    w: f32,
) -> Ptr {
    let base = this.addr();
    for (index, value) in [x, y, z, w].into_iter().enumerate() {
        e.mem.set_u32(
            base.wrapping_add(4 * u32::try_from(index).expect("index fits in a game word")),
            copied_word(value.to_bits()),
        );
    }
    this
}
