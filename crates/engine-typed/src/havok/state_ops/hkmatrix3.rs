use engine_core::prelude::*;
fn load_lanes(e: &Engine, addr: u32) -> Lanes {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn store_lanes(e: &mut Engine, addr: u32, v: Lanes) {
    for (lane, value) in v.iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            *value,
        );
    }
}
fn subps(dst: Lanes, src: Lanes) -> Lanes {
    engine_core::sse::subps(dst, src)
}
type Lanes = [f32; 4];
// Typed from 00cd5180
pub fn hk_matrix3_sub(e: &mut Engine, this: Ptr, other: Ptr) {
    for column in 0..3u32 {
        let theirs = load_lanes(e, other.addr() + 0x10 * column);
        let mine = load_lanes(e, this.addr() + 0x10 * column);
        store_lanes(e, this.addr() + 0x10 * column, subps(mine, theirs));
    }
}
