use engine_core::prelude::*;
fn load_vector(e: &Engine, from: u32) -> [u32; 4] {
    std::array::from_fn(|lane| {
        e.mem
            .u32(from.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")))
    })
}
fn store_vector(e: &mut Engine, at: u32, v: [u32; 4]) {
    for (lane, word) in v.iter().enumerate() {
        e.mem.set_u32(
            at.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")),
            *word,
        );
    }
}
const VTABLE: u32 = 0x010d_82a4;
fn start_block(e: &mut Engine, me: u32) {
    e.mem.set_u16(me.wrapping_add(6), 1);
    e.mem.set_u32(me.wrapping_add(0x50), 4);
    e.mem.set_u32(me.wrapping_add(8), 0);
    for row in [0x10, 0x20, 0x30] {
        store_vector(e, me.wrapping_add(row), [0; 4]);
    }
    e.mem.set_f32(me.wrapping_add(0x10), 1.0);
    e.mem.set_f32(me.wrapping_add(0x24), 1.0);
    e.mem.set_f32(me.wrapping_add(0x38), 1.0);
    store_vector(e, me.wrapping_add(0x40), [0; 4]);
}
// Typed from 00de5370
pub fn the_setter_copies_the_vectors_and_the_parameters(
    e: &mut Engine,
    this: Ptr,
    angle: f32,
    scale: f32,
    sides: u32,
    direction: Ptr,
    point: Ptr,
) {
    let me = this.addr();
    e.mem
        .set_u32(me.wrapping_add(0x84), x87_quiet_bits(angle.to_bits()));
    let point_vector = load_vector(e, point.addr());
    store_vector(e, me.wrapping_add(0x60), point_vector);
    let direction_vector = load_vector(e, direction.addr());
    e.mem
        .set_u32(me.wrapping_add(0x88), x87_quiet_bits(scale.to_bits()));
    store_vector(e, me.wrapping_add(0x70), direction_vector);
    e.mem.set_u32(me.wrapping_add(0x80), sides);
}

// Typed from 00de53b0
pub fn the_parameter_constructor_builds_the_block_and_copies_the_vectors(
    e: &mut Engine,
    this: Ptr,
    angle: f32,
    scale: f32,
    sides: u32,
    direction: Ptr,
    point: Ptr,
) -> Ptr {
    let me = this.addr();
    start_block(e, me);
    e.mem.set_u32(me, VTABLE);
    let point_vector = load_vector(e, point.addr());
    store_vector(e, me.wrapping_add(0x60), point_vector);
    for word in 0..3 {
        let value = e.mem.u32(direction.addr().wrapping_add(4 * word));
        e.mem.set_u32(me.wrapping_add(0x70 + 4 * word), value);
    }
    let direction_last = e.mem.u32(direction.addr().wrapping_add(0xc));
    e.mem
        .set_u32(me.wrapping_add(0x84), x87_quiet_bits(angle.to_bits()));
    e.mem
        .set_u32(me.wrapping_add(0x88), x87_quiet_bits(scale.to_bits()));
    e.mem.set_u32(me.wrapping_add(0x7c), direction_last);
    e.mem.set_u32(me.wrapping_add(0x80), sides);
    this
}
