use engine_core::prelude::*;
const ABS_MASK: u32 = 0x0101_7d10;
const SIGN_MASK: u32 = 0x010c_44d0;
fn fistp(value: f32) -> i32 {
    let v = f64::from(value);
    let mut r = v.round();
    if (v - v.trunc()).abs() == 0.5 && r % 2.0 != 0.0 {
        r -= v.signum();
    }
    if r.is_nan() || r < f64::from(i32::MIN) || r > f64::from(i32::MAX) {
        i32::MIN
    } else {
        engine_core::x87::fistp_chop(r)
    }
}
fn lanes(e: &Engine, at: u32) -> [f32; 4] {
    [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
}
fn run_tree_query(e: &mut Engine, this: u32, mopp: u32) {
    e.with_stack(0x40, |e, record| {
        let r = record.addr();
        for i in 0..0x10 {
            e.mem.set_u32(r + 4 * i, 0);
        }
        e.mem.set_u32(r + 0x10, short(e, this + 0x22) as u32);
        e.mem
            .set_u32(r, short(e, this + 0x12).wrapping_add(1) as u32);
        e.mem.set_u32(r + 0x14, short(e, this + 0x26) as u32);
        e.mem
            .set_u32(r + 4, short(e, this + 0x16).wrapping_add(1) as u32);
        e.mem.set_u32(r + 0x18, short(e, this + 0x2a) as u32);
        let top = (int(e, this + 0x18) >> 16).wrapping_add(1);
        e.mem.set_u32(r + 8, top as u32);
        let code = e.mem.u32(mopp + 0x20);
        let not_marker = u32::from(e.mem.u8(code) != 0x0d);
        e.mem.set_u32(this + 0x34, not_marker.wrapping_sub(1));

        e.call(QUERY_AABB_ON_TREE, &args![this, r, code, 0u32]);
    });
}
fn zip(a: [f32; 4], b: [f32; 4], op: impl Fn(f32, f32) -> f32) -> [f32; 4] {
    [0, 1, 2, 3].map(|i| op(a[i], b[i]))
}
const QUERY_AABB_ON_TREE: u32 = 0x00dd_1400;
fn int(e: &Engine, at: u32) -> i32 {
    e.mem.u32(at) as i32
}
fn short(e: &Engine, at: u32) -> i32 {
    i32::from(e.mem.u16(at) as i16)
}
// Typed from 00dd1bf0
pub fn hkp_mopp_obb_virtual_machine_query_obb(
    e: &mut Engine,
    this: Ptr,
    mopp: Ptr,
    matrix: Ptr,
    vector: Ptr,
    extra: f32,
    output: Ptr,
) {
    let t = this.addr();
    let m = mopp.addr();
    e.mem.set_u32(t, output.addr());
    e.mem.set_u32(t + 0x30, m);
    let scale = x87_quiet(e.mem.f32(m + 0x1c));
    let v = lanes(e, vector.addr());
    let rows = [0, 0x10, 0x20, 0x30].map(|o| lanes(e, matrix.addr() + o));
    let abs_mask = [0, 4, 8, 12].map(|o| e.mem.u32(ABS_MASK + o));
    let sign_mask = [0, 4, 8, 12].map(|o| e.mem.u32(SIGN_MASK + o));
    let masked = |p: [f32; 4]| [0, 1, 2, 3].map(|i| f32::from_bits(p[i].to_bits() & abs_mask[i]));
    let product = |lane: f32, row: [f32; 4]| masked(zip([lane; 4], row, |a, b| a * b));
    let y_term = product(v[1], rows[1]);
    let x_term = product(v[0], rows[0]);
    let mut half = zip(y_term, x_term, |a, b| a + b);
    let z_term = product(v[2], rows[2]);
    let origin = lanes(e, m + 0x10);
    half = zip(half, z_term, |a, b| a + b);
    half = zip(half, [extra; 4], |a, b| a + b);
    let centre = zip(rows[3], origin, |a, b| a - b);
    let negated = [0, 1, 2, 3].map(|i| f32::from_bits(half[i].to_bits() ^ sign_mask[i]));
    let lower = zip(zip(negated, centre, |a, b| a + b), [scale; 4], |a, b| b * a);
    let upper = zip(zip(centre, half, |a, b| a + b), [scale; 4], |a, b| a * b);
    for i in 0..3u32 {
        let low = fistp(x87_quiet(lower[i as usize]));
        e.mem.set_u32(
            t + 0x20 + 4 * i,
            u32::from_ne_bytes(low.wrapping_sub(1).to_ne_bytes()),
        );
        let high = fistp(x87_quiet(upper[i as usize]));
        e.mem.set_u32(
            t + 0x10 + 4 * i,
            u32::from_ne_bytes(high.wrapping_add(1).to_ne_bytes()),
        );
    }
    run_tree_query(e, t, m);
}
