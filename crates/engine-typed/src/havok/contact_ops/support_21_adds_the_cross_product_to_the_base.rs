use engine_core::prelude::*;

// Typed from 00ca0c40
pub fn adds_the_cross_product_to_the_base(e: &mut Engine, this: Ptr, point: Ptr, out: Ptr) {
    let read = |e: &Engine, base: u32| -> [f32; 4] {
        [0, 4, 8, 12].map(|offset| e.mem.f32(base + offset))
    };
    let origin = read(e, this.addr() + 0x140);
    let point = read(e, point.addr());
    let axis = read(e, this.addr() + 0x1c0);
    use engine_core::sse::{addps, mulps, subps};
    // `SUBPS`, `MULPS`, `ADDPS` with the SSE NaN rules, the destination operand
    // first: `(axis.yzxw * d.zxyw) - (axis.zxyw * d.yzxw)`, whose fourth lane is
    // `a3*d3 - a3*d3` (0, or NaN).
    let d = subps(point, origin);
    let yzxw = |v: [f32; 4]| [v[1], v[2], v[0], v[3]];
    let zxyw = |v: [f32; 4]| [v[2], v[0], v[1], v[3]];
    let cross = subps(mulps(yzxw(axis), zxyw(d)), mulps(zxyw(axis), yzxw(d)));
    for (i, lane) in cross.iter().enumerate() {
        e.mem.set_f32(
            out.addr() + 4 * u32::try_from(i).expect("index fits in a game word"),
            *lane,
        );
    }
    let base = read(e, this.addr() + 0x1b0);
    for (i, lane) in addps(base, cross).iter().enumerate() {
        e.mem.set_f32(
            out.addr() + 4 * u32::try_from(i).expect("index fits in a game word"),
            *lane,
        );
    }
}
