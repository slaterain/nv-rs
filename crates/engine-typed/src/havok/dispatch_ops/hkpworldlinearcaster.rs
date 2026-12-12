use engine_core::prelude::*;
const HALF_FLOAT: u32 = 0x0101_6248;
const ONES_VECTOR: u32 = 0x010e_c7f0;
fn read_lanes(e: &Engine, addr: u32) -> [f32; 4] {
    [0, 4, 8, 12].map(|offset| e.mem.f32(addr + offset))
}
fn write_lanes(e: &mut Engine, addr: u32, lanes: [f32; 4]) {
    for (i, lane) in lanes.iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(i).expect("index fits in a game word"),
            *lane,
        );
    }
}
// Typed from 00cfaed0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hkp_world_linear_caster_linear_cast(
    e: &mut Engine,
    this: Ptr,
    object: Ptr,
    collidable: Ptr,
    input: Ptr,
    word: u32,
    config: Ptr,
    extra: u32,
    flag: u32,
    stored_c: u32,
    stored_10: u32,
) {
    let (this_a, collidable_a, input_a, config_a) =
        (this.addr(), collidable.addr(), input.addr(), config.addr());
    e.mem.set_u32(this_a + 0xc, stored_c);
    e.mem.set_u32(this_a + 8, word);
    e.mem.set_u32(this_a + 0x10, stored_10);
    e.mem.set_u32(this_a + 0x14, collidable_a);
    e.mem.set_u32(this_a + 4, input_a);
    let shape_holder = e.mem.u32(collidable_a);
    let value = e.mem.u32(shape_holder + 0xc);
    e.mem.set_u32(this_a + 0x18, value);
    for i in 0..6u32 {
        let value = e.mem.u32(config_a + 4 * i);
        e.mem.set_u32(this_a + 0x20 + 4 * i, value);
    }
    for (from, to) in [(0x20u32, 0x40u32), (0x30, 0x50)] {
        let lanes = read_lanes(e, config_a + from);
        write_lanes(e, this_a + to, lanes);
    }
    let last_block = read_lanes(e, config_a + 0x40);
    write_lanes(e, this_a + 0x60, last_block);
    e.mem.set_u32(this_a + 0x88, extra);

    let time = x87_quiet(e.mem.f32(input_a + 0x14));
    let body = e.mem.u32(collidable_a + 8);
    let position = read_lanes(e, input_a);
    let origin = read_lanes(e, body + 0x30);
    let delta = [0, 1, 2, 3].map(|i| position[i] - origin[i]);
    write_lanes(e, this_a + 0x70, delta);
    let squares = delta.map(|lane| lane * lane);
    let length = (squares[2] + (squares[1] + squares[0])).sqrt();
    e.mem.set_f32(this_a + 0x84, x87_quiet(length));
    e.mem.set_f32(this_a + 0x28, time);

    // The stack frame: the two vectors the virtual call fills, then the
    // block handed to `object`.
    e.with_stack(0x90, |e, frame| {
        let vectors = frame.addr() + 0x30;
        let holder = e.mem.u32(collidable_a);
        let body = e.mem.u32(collidable_a + 8);
        let time = x87_quiet(e.mem.f32(input_a + 0x14));
        e.vcall(holder, 0x1c, &args![body, time, vectors]);
        let half = e.mem.f32(HALF_FLOAT);
        let ones = read_lanes(e, ONES_VECTOR);
        let first = read_lanes(e, vectors);
        let second = read_lanes(e, vectors + 0x10);
        let speed = x87_quiet(e.mem.f32(input_a + 0x10));
        e.mem.set_f32(this_a + 0x80, speed);
        let midpoint = [0, 1, 2, 3].map(|i| (ones[i] - half) * first[i] + second[i] * half);
        write_lanes(e, frame.addr() + 0x50, midpoint);
        let moved = [0, 1, 2, 3].map(|i| midpoint[i] + delta[i]);
        write_lanes(e, frame.addr() + 0x60, moved);
        e.mem.set_u32(frame.addr() + 0x80, flag);
        let half_span = [0, 1, 2, 3].map(|i| half * (second[i] - first[i]));
        write_lanes(e, frame.addr() + 0x70, half_span);
        e.vcall(object.addr(), 0x6c, &args![frame.addr() + 0x50, this]);
    });
}
