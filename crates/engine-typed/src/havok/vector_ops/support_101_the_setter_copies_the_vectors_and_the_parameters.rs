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
// Typed from 00de4950
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn the_setter_copies_the_vectors_and_the_parameters(
    e: &mut Engine,
    this: Ptr,
    radius: f32,
    start_angle: f32,
    end_angle: f32,
    segments: u32,
    centre: Ptr,
    axis: Ptr,
    start_direction: Ptr,
) {
    let me = this.addr();
    let centre_vector = load_vector(e, centre.addr());
    store_vector(e, me.wrapping_add(0x80), centre_vector);
    let axis_vector = load_vector(e, axis.addr());
    store_vector(e, me.wrapping_add(0x60), axis_vector);
    let direction_vector = load_vector(e, start_direction.addr());
    e.mem
        .set_u32(me.wrapping_add(0x90), x87_quiet_bits(start_angle.to_bits()));
    store_vector(e, me.wrapping_add(0x70), direction_vector);
    e.mem
        .set_u32(me.wrapping_add(0x94), x87_quiet_bits(end_angle.to_bits()));
    e.mem.set_u32(me.wrapping_add(0x9c), segments);
    e.mem
        .set_u32(me.wrapping_add(0x98), x87_quiet_bits(radius.to_bits()));
}

// Typed from 00de49b0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn the_parameter_constructor_builds_the_block_and_copies_the_vectors(
    e: &mut Engine,
    this: Ptr,
    centre: Ptr,
    axis: Ptr,
    start_direction: Ptr,
    start_angle: f32,
    end_angle: f32,
    radius: f32,
    segments: u32,
) -> Ptr {
    let me = this.addr();
    start_block(e, me);
    e.mem.set_u32(me, VTABLE);
    let axis_vector = load_vector(e, axis.addr());
    store_vector(e, me.wrapping_add(0x60), axis_vector);
    let direction_vector = load_vector(e, start_direction.addr());
    store_vector(e, me.wrapping_add(0x70), direction_vector);
    for word in 0..3 {
        let value = e.mem.u32(centre.addr().wrapping_add(4 * word));
        e.mem.set_u32(me.wrapping_add(0x80 + 4 * word), value);
    }
    let centre_last = e.mem.u32(centre.addr().wrapping_add(0xc));
    e.mem
        .set_u32(me.wrapping_add(0x90), x87_quiet_bits(start_angle.to_bits()));
    e.mem
        .set_u32(me.wrapping_add(0x94), x87_quiet_bits(end_angle.to_bits()));
    e.mem.set_u32(me.wrapping_add(0x8c), centre_last);
    e.mem.set_u32(me.wrapping_add(0x9c), segments);
    e.mem
        .set_u32(me.wrapping_add(0x98), x87_quiet_bits(radius.to_bits()));
    this
}
