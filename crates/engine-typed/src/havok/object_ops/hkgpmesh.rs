use super::load_vec;
use engine_core::prelude::*;

fn store_vec(e: &mut Engine, addr: u32, value: Vec4) {
    for (lane, word) in value.into_iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            word,
        );
    }
}
fn sub_ps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] - b[lane])
}
type Vec4 = [f32; 4];
// Typed from 00e121c0
pub fn casts_a_ray_through_the_tree(
    e: &mut Engine,
    this: Ptr,
    from: Ptr,
    to: Ptr,
    hit_out: u32,
) -> f32 {
    let start = load_vec(e, from.addr());
    let end = load_vec(e, to.addr());
    e.with_stack(0x40, |e, collector| {
        let c = collector.addr();
        e.mem.set_u32(c, 0x010e_ade0);
        store_vec(e, c + 0x10, start);
        store_vec(e, c + 0x20, sub_ps(end, start));
        e.mem.set_u32(c + 0x30, 0);
        e.mem.set_f32(c + 0x34, 1.0);
        e.call(
            0x00d1_d0b0,
            &args![this.addr() + 0x40, from, to, collector, 1.0f32],
        );
        let fraction = x87_quiet(e.mem.f32(c + 0x34));
        if hit_out != 0 {
            let hit = e.mem.u32(c + 0x30);
            e.mem.set_u32(hit_out, hit);
        }
        fraction
    })
}
