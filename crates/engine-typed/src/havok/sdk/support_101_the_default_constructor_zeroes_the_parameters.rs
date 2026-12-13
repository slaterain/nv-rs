use engine_core::prelude::*;
const VTABLE: u32 = 0x010d_8274;
fn start_block(e: &mut Engine, me: u32) {
    e.mem.set_u16(me.wrapping_add(6), 1);
    e.mem.set_u32(me.wrapping_add(0x50), 5);
    e.mem.set_u32(me.wrapping_add(8), 0);
    for row in [0x10, 0x20, 0x30] {
        store_vector(e, me.wrapping_add(row), [0; 4]);
    }
    e.mem.set_f32(me.wrapping_add(0x10), 1.0);
    e.mem.set_f32(me.wrapping_add(0x24), 1.0);
    e.mem.set_f32(me.wrapping_add(0x38), 1.0);
    store_vector(e, me.wrapping_add(0x40), [0; 4]);
}
fn store_vector(e: &mut Engine, at: u32, v: [u32; 4]) {
    for (lane, word) in v.iter().enumerate() {
        e.mem.set_u32(
            at.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")),
            *word,
        );
    }
}
// Typed from 00de4a80
pub fn the_default_constructor_zeroes_the_parameters(e: &mut Engine, this: Ptr) -> Ptr {
    let me = this.addr();
    start_block(e, me);
    e.mem.set_u32(me, VTABLE);
    e.mem.set_f32(me.wrapping_add(0x90), 0.0);
    e.mem.set_u32(me.wrapping_add(0x9c), 0);
    e.mem.set_f32(me.wrapping_add(0x94), 0.0);
    store_vector(e, me.wrapping_add(0x60), [0; 4]);
    e.mem.set_f32(me.wrapping_add(0x98), 0.0);
    store_vector(e, me.wrapping_add(0x80), [0; 4]);
    store_vector(e, me.wrapping_add(0x70), [0; 4]);
    this
}
