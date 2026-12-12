use super::{load_vec, store_vec};
use engine_core::prelude::*;
type Vec4 = [f32; 4];
fn edge_function(a: Vec4, s: [Vec4; 3], b: Vec4, n: Vec4) -> Vec4 {
    std::array::from_fn(|lane| {
        let d = [a[0] - s[0][lane], a[1] - s[1][lane], a[2] - s[2][lane]];
        let v = [b[0] - s[0][lane], b[1] - s[1][lane], b[2] - s[2][lane]];
        let c1 = v[2] * d[1] - d[2] * v[1];
        let c2 = d[2] * v[0] - v[2] * d[0];
        let c3 = v[1] * d[0] - d[1] * v[0];
        n[2] * c3 + ((n[1] * c2) + ((n[0] * c1) + 0.0))
    })
}

// Typed from 00d201a0
pub fn the_edge_function_of_four_points(e: &mut Engine, a: Ptr, s: Ptr, b: Ptr, n: Ptr, out: Ptr) {
    let points: [Vec4; 3] = std::array::from_fn(|axis| {
        load_vec(
            e,
            s.addr() + 0x10 * u32::try_from(axis).expect("index fits in a game word"),
        )
    });
    let av = load_vec(e, a.addr());
    let bv = load_vec(e, b.addr());
    let nv = load_vec(e, n.addr());
    store_vec(e, out.addr(), edge_function(av, points, bv, nv));
}
