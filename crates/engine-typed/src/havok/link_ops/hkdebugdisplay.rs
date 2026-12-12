use super::layouts::HkDebugDisplay;
use super::store_bits;
use engine_core::prelude::*;
const BOX_EDGES: [(u32, u32); 12] = [
    (0b000, 0b010),
    (0b000, 0b100),
    (0b000, 0b001),
    (0b111, 0b011),
    (0b111, 0b110),
    (0b111, 0b101),
    (0b010, 0b011),
    (0b010, 0b110),
    (0b011, 0b001),
    (0b110, 0b100),
    (0b100, 0b101),
    (0b101, 0b001),
];
const DISPLAY_LINE: u32 = 0x00c9_86c0;
const ZERO_F32: u32 = 0x0101_1d78;

// Typed from 00c98c80
pub fn the_box_draws_its_twelve_edges(
    e: &mut Engine,
    this: Ptr<HkDebugDisplay>,
    box_at: u32,
    colour: u32,
    id_a: u32,
    id_b: u32,
) {
    let fourth = e.mem.u32(ZERO_F32);
    let minimum: [u32; 3] = std::array::from_fn(|lane| {
        e.mem
            .u32(box_at + 4 * u32::try_from(lane).expect("index fits in a game word"))
    });
    let maximum: [u32; 3] = std::array::from_fn(|lane| {
        e.mem
            .u32(box_at + 0x10 + 4 * u32::try_from(lane).expect("index fits in a game word"))
    });
    e.with_stack(0x1f0, |e, block| {
        let frame = (block.addr() + 0xf) & !0xf;
        let corner = |code: u32| -> [u32; 4] {
            let pick = |lane: usize| {
                if code >> lane & 1 != 0 {
                    maximum[lane]
                } else {
                    minimum[lane]
                }
            };
            [pick(0), pick(1), pick(2), fourth]
        };
        for (index, (from, to)) in BOX_EDGES.into_iter().enumerate() {
            let pair =
                frame + 0x50 + 0x20 * u32::try_from(index).expect("index fits in a game word");
            store_bits(e, pair, corner(from));
            store_bits(e, pair + 0x10, corner(to));
        }
        for index in 0..12u32 {
            let pair = frame + 0x50 + 0x20 * index;
            e.call(
                DISPLAY_LINE,
                &args![this, pair, pair + 0x10, colour, id_a, id_b],
            );
        }
    });
}
