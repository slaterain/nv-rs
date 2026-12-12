use engine_core::prelude::*;
fn lanes(e: &Engine, at: u32) -> [f32; 4] {
    [0u32, 1, 2, 3].map(|lane| e.mem.f32(at + lane * 4))
}
// Typed from 00d40940
pub fn builds_the_packed_product(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    for lane in 0..4 {
        let bits = e.mem.u32(me + 0x50 + lane * 4);
        e.mem.set_u32(me + 0xc0 + lane * 4, bits);
    }
    let x0 = lanes(e, me + 0x20);
    let x1 = lanes(e, me + 0x30);
    let x2 = lanes(e, me + 0x40);
    let v = lanes(e, me + 0xc0);
    let a = [x0[1], x1[1], x2[1], x2[3]];
    let b = [x0[0], x1[0], x2[0], x2[1]];
    let c = [x0[2], x1[2], x2[2], x2[3]];
    // `MULPS` with the splatted lane as the destination, `ADDPS`: the SSE NaN rules.
    use engine_core::sse::{add as add_lanes, mul};
    for lane in 0..4usize {
        let by_y = mul(v[1], a[lane]);
        let by_x = mul(v[0], b[lane]);
        let by_z = mul(v[2], c[lane]);
        e.mem.set_f32(
            me + 0xd0 + u32::try_from(lane).expect("index fits in a game word") * 4,
            add_lanes(add_lanes(by_y, by_x), by_z),
        );
    }
}
