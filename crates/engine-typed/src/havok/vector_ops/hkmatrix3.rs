use engine_core::prelude::*;
fn addps(dst: Lanes, src: Lanes) -> Lanes {
    engine_core::sse::addps(dst, src)
}
fn load_columns(e: &Engine, addr: u32) -> [Lanes; 3] {
    [
        load_lanes(e, addr),
        load_lanes(e, addr + 0x10),
        load_lanes(e, addr + 0x20),
    ]
}
fn load_lanes(e: &Engine, addr: u32) -> Lanes {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn movhlps(dst: Lanes, src: Lanes) -> Lanes {
    [src[2], src[3], dst[2], dst[3]]
}
fn movlhps(dst: Lanes, src: Lanes) -> Lanes {
    [dst[0], dst[1], src[0], src[1]]
}
fn mulps(dst: Lanes, src: Lanes) -> Lanes {
    engine_core::sse::mulps(dst, src)
}
fn shufps(dst: Lanes, src: Lanes, imm: u8) -> Lanes {
    let pick = |v: Lanes, shift: u8| v[usize::from((imm >> shift) & 3)];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}
fn splat(v: Lanes, lane: usize) -> Lanes {
    [v[lane]; 4]
}
fn store_lanes(e: &mut Engine, addr: u32, v: Lanes) {
    for (lane, value) in v.iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            *value,
        );
    }
}
fn unpckhps(dst: Lanes, src: Lanes) -> Lanes {
    [dst[2], src[2], dst[3], src[3]]
}
fn unpcklps(dst: Lanes, src: Lanes) -> Lanes {
    [dst[0], src[0], dst[1], src[1]]
}
type Lanes = [f32; 4];
// Typed from 00cd4bf0
pub fn matrix_transpose_times_matrix(e: &mut Engine, this: Ptr, a: Ptr, b: Ptr) {
    let [first, second, third] = load_columns(e, a.addr());
    let low = unpcklps(first, second);
    let high = unpckhps(first, second);
    let row_x = movlhps(low, third);
    let row_y = shufps(movhlps(row_x, low), third, 0xd4);
    let row_z = shufps(high, third, 0xe4);
    for column in 0..3u32 {
        let v = load_lanes(e, b.addr() + 0x10 * column);
        let from_x = mulps(splat(v, 0), row_x);
        let from_y = mulps(splat(v, 1), row_y);
        let from_z = mulps(splat(v, 2), row_z);
        let result = addps(addps(from_y, from_x), from_z);
        store_lanes(e, this.addr() + 0x10 * column, result);
    }
}
