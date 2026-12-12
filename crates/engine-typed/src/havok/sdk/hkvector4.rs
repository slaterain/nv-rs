use engine_core::prelude::*;
type Lanes = [f32; 4];
fn add(a: Lanes, b: Lanes) -> Lanes {
    engine_core::sse::addps(a, b)
}
fn load(e: &Engine, addr: u32) -> Lanes {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn mul(a: Lanes, b: Lanes) -> Lanes {
    engine_core::sse::mulps(a, b)
}
fn splat(v: Lanes, lane: usize) -> Lanes {
    [v[lane]; 4]
}
fn store(e: &mut Engine, addr: u32, v: Lanes) {
    for (lane, value) in v.iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            *value,
        );
    }
}
fn sub(a: Lanes, b: Lanes) -> Lanes {
    engine_core::sse::subps(a, b)
}
// Typed from 00c7f690
pub fn set_transformed_inverse_pos(e: &mut Engine, this: Ptr, transform: Ptr, vector: Ptr) {
    let translation = load(e, transform.addr() + 0x30);
    let v: Lanes = sub(load(e, vector.addr()), translation);
    let c0 = load(e, transform.addr());
    let c1 = load(e, transform.addr() + 0x10);
    let c2 = load(e, transform.addr() + 0x20);
    let row0 = [c0[0], c1[0], c2[0], c2[1]];
    let row1 = [c0[1], c1[1], c2[1], c2[3]];
    let row2 = [c0[2], c1[2], c2[2], c2[3]];
    let by_y = mul(splat(v, 1), row1);
    let by_x = mul(splat(v, 0), row0);
    // `MULPS` with the row as the destination here.
    let by_z = mul(row2, splat(v, 2));
    store(e, this.addr(), add(add(by_y, by_x), by_z));
}
