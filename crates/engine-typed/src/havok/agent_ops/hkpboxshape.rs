use super::layouts::HkpBoxShape;
use engine_core::prelude::*;
const HALF_EXTENTS: u32 = 0x20;
const SIGN_MASK: u32 = 0x010c_44d0;
fn move_mask(a: Vec4, b: Vec4, test: impl Fn(f32, f32) -> bool) -> u32 {
    (0..4).fold(0, |mask, lane| {
        mask | (u32::from(test(a[lane], b[lane])) << lane)
    })
}
type Vec4 = [f32; 4];
// Typed from 00c9dc40
pub fn hkp_box_shape_get_supporting_vertex_impl(
    e: &mut Engine,
    this: Ptr<HkpBoxShape>,
    direction: Ptr,
    out: Ptr,
) {
    let mut corner = [0u32; 4];
    for (lane, word) in corner.iter_mut().enumerate() {
        let lane = u32::try_from(lane).expect("index fits in a game word");
        let mask = e.mem.u32(SIGN_MASK + 4 * lane);
        let sign = e.mem.u32(direction.addr() + 4 * lane) & mask;
        *word = sign ^ e.mem.u32(this.addr() + HALF_EXTENTS + 4 * lane);
    }
    let lanes = corner.map(f32::from_bits);
    let negative = move_mask(lanes, [0.0; 4], |a, b| a < b) & 7;
    for (lane, word) in corner.iter().take(3).enumerate() {
        e.mem.set_u32(
            out.addr() + 4 * u32::try_from(lane).expect("index fits in a game word"),
            *word,
        );
    }
    e.mem.set_u32(out.addr() + 0xc, negative | 0x3f00_0000);
}
