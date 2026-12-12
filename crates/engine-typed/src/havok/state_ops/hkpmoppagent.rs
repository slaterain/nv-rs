use engine_core::prelude::*;
const BV_TREE_PROCESS_COLLISION: u32 = 0x00d3_02d0;
type Lanes = [f32; 4];
const NORMAL_SIGN_MASK: u32 = 0x010c_4c00;
fn load_lanes(e: &Engine, at: u32) -> Lanes {
    std::array::from_fn(|lane| {
        e.mem
            .f32(at + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn store_lanes(e: &mut Engine, at: u32, v: Lanes) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(
            at + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
// Typed from 00d31610
pub fn hkp_symmetric_agent_linear_cast_mopp_agent_process_collision(
    e: &mut Engine,
    this: u32,
    body_a: u32,
    body_b: u32,
    input: u32,
    output: Ptr,
) {
    let out = output.addr();
    let saved = x87_quiet(e.mem.f32(out + 0x3030));
    let mut point = e.mem.u32(out);
    // 00d31637: `00d302d0` (RET 0x10) reads ECX, this function's `this`.
    e.call(
        BV_TREE_PROCESS_COLLISION,
        &args![this, body_b, body_a, input, output],
    );
    while point < e.mem.u32(out) {
        let position = load_lanes(e, point);
        let normal = load_lanes(e, point + 0x10);
        let distance = normal[3];
        let moved: Lanes = std::array::from_fn(|lane| distance * normal[lane] + position[lane]);
        store_lanes(e, point, moved);
        let flipped: Lanes = std::array::from_fn(|lane| {
            f32::from_bits(
                normal[lane].to_bits()
                    ^ e.mem.u32(
                        NORMAL_SIGN_MASK
                            + 4 * u32::try_from(lane).expect("index fits in a game word"),
                    ),
            )
        });
        store_lanes(e, point + 0x10, flipped);
        point = point.wrapping_add(0x30);
    }
    let current = x87_quiet(e.mem.f32(out + 0x3030));
    // FUCOMPP: equal skips the rest; unordered and different continue.
    if current == saved {
        return;
    }
    for lane in 0..4 {
        let word = e.mem.u32(out + 0x3020 + 4 * lane) ^ e.mem.u32(NORMAL_SIGN_MASK + 4 * lane);
        e.mem.set_u32(out + 0x3020 + 4 * lane, word);
    }
    let nibbles = e.mem.u8(out + 0x304a);
    e.mem.set_u8(out + 0x304a, nibbles.rotate_left(4));
    let second_byte = e.mem.u8(out + 0x3049);
    let first_byte = e.mem.u8(out + 0x3048);
    e.mem.set_u8(out + 0x3049, first_byte);
    e.mem.set_u8(out + 0x3048, second_byte);
    let head = e.mem.u16(out + 0x3040);
    let index = u32::from(second_byte) + u32::from(first_byte) - 1;
    let other = out.wrapping_add(0x3040).wrapping_add(index.wrapping_mul(2));
    let swapped = e.mem.u16(other);
    e.mem.set_u16(out + 0x3040, swapped);
    e.mem.set_u16(other, head);
    if e.mem.u8(out + 0x3048) & e.mem.u8(out + 0x3049) == 2 {
        let first = e.mem.u16(out + 0x3042);
        let second = e.mem.u16(out + 0x3044);
        e.mem.set_u16(out + 0x3042, second);
        e.mem.set_u16(out + 0x3044, first);
    }
}
