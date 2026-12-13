use engine_core::prelude::*;
fn pass_flipped_point(e: &mut Engine, this: u32, point: u32, position: Vec4, target: u32) {
    let mask = load_bits(e, NEGATE_MASK);
    let normal = load_bits(e, point + 0x10);
    let flipped: [u32; 4] = std::array::from_fn(|lane| normal[lane] ^ mask[lane]);
    let first_word = e.mem.u32(point + 0x24);
    let second_word = e.mem.u32(point + 0x20);
    e.with_stack(0x30, |e, block| {
        let block = block.addr();
        store_vec(e, block, position);
        e.mem.set_u32(block + 0x20, first_word);
        e.mem.set_u32(block + 0x24, second_word);
        store_bits(e, block + 0x10, flipped);
        e.vcall(target, 4, &args![block]);
    });
    let status = x87_quiet_bits(e.mem.u32(target + 4));
    e.mem.set_u32(this + 4, status);
}
const NEGATE_MASK: u32 = 0x010c_4c00;
fn add_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}
fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}
fn splat(v: Vec4, lane: u8) -> Vec4 {
    shufps(v, v, 0x55 * lane)
}
fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
    std::array::from_fn(|lane| {
        e.mem
            .u32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
type Vec4 = [f32; 4];
fn store_bits(e: &mut Engine, addr: u32, v: [u32; 4]) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_u32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[((imm >> shift) & 3) as usize];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}
fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}
// Typed from 00da7070
pub fn hkp_symmetric_agent_flip_collector_add_cd_point(e: &mut Engine, this: Ptr, point: Ptr) {
    let this = this.addr();
    let point = point.addr();
    let position = load_vec(e, point);
    let normal = load_vec(e, point + 0x10);
    let moved = add_lanes(mul(splat(normal, 3), normal), position);
    let target = e.mem.u32(this + 8);
    pass_flipped_point(e, this, point, moved, target);
}

// Typed from 00da70e0
pub fn hkp_symmetric_agent_flip_cast_collector_add_cd_point(e: &mut Engine, this: Ptr, point: Ptr) {
    let this = this.addr();
    let point = point.addr();
    let normal = load_vec(e, point + 0x10);
    let direction = load_vec(e, this + 0x10);
    let position = load_vec(e, point);
    let moved = add_lanes(mul(splat(normal, 3), direction), position);
    let target = e.mem.u32(this + 0x20);
    pass_flipped_point(e, this, point, moved, target);
}
