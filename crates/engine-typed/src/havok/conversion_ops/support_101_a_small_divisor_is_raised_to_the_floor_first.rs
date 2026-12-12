use engine_core::prelude::*;
const DIVISOR_FLOOR: u32 = 0x010c_7200;
fn addps(a: Xmm, b: Xmm) -> Xmm {
    engine_core::sse::addps(a, b)
}
type Xmm = [f32; 4];
fn maxps(dest: Xmm, src: Xmm) -> Xmm {
    engine_core::sse::maxps(dest, src)
}
fn movaps(e: &Engine, at: u32) -> Xmm {
    std::array::from_fn(|lane| {
        e.mem
            .f32(at.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")))
    })
}
fn movhlps(dest: Xmm, src: Xmm) -> Xmm {
    [src[2], src[3], dest[2], dest[3]]
}
fn movlhps(dest: Xmm, src: Xmm) -> Xmm {
    [dest[0], dest[1], src[0], src[1]]
}
fn mulps(a: Xmm, b: Xmm) -> Xmm {
    engine_core::sse::mulps(a, b)
}
fn rcpps(v: Xmm) -> Xmm {
    v.map(engine_core::estimate::rcp)
}
fn shufps(dest: Xmm, src: Xmm, imm: u8) -> Xmm {
    [
        dest[usize::from(imm & 3)],
        dest[usize::from((imm >> 2) & 3)],
        src[usize::from((imm >> 4) & 3)],
        src[usize::from((imm >> 6) & 3)],
    ]
}
fn splat0(v: Xmm) -> Xmm {
    shufps(v, v, 0)
}
fn subps(a: Xmm, b: Xmm) -> Xmm {
    engine_core::sse::subps(a, b)
}
fn sum3(v: Xmm) -> f32 {
    let one = addss(shufps(v, v, 0x55), v);
    addss(shufps(v, v, 0xaa), one)[0]
}
fn addss(dest: Xmm, src: Xmm) -> Xmm {
    engine_core::sse::addss(dest, src)
}
fn unpckhps(dest: Xmm, src: Xmm) -> Xmm {
    [dest[2], src[2], dest[3], src[3]]
}
fn unpcklps(dest: Xmm, src: Xmm) -> Xmm {
    [dest[0], src[0], dest[1], src[1]]
}
// Typed from 00df6380
pub fn a_small_divisor_is_raised_to_the_floor_first(e: &mut Engine, this: Ptr, pair: Ptr) -> f32 {
    let me = this.addr();
    let rows = e.mem.u32(me.wrapping_add(0x74));
    let r0 = movaps(e, rows);
    let r1 = movaps(e, rows.wrapping_add(0x10));
    let r2 = movaps(e, rows.wrapping_add(0x20));
    let low = unpcklps(r0, r1);
    let high = unpckhps(r0, r1);
    let x4 = movlhps(low, r2);
    let x2 = shufps(movhlps(x4, low), r2, 0xd4);
    let v = movaps(e, pair.addr().wrapping_add(0x10));
    let mut sum = mulps(shufps(v, v, 0x55), x2);
    let v2 = shufps(v, v, 0xaa);
    sum = addps(sum, mulps(shufps(v, v, 0), x4));
    let divisor = movaps(e, me.wrapping_add(0x60));
    let x3 = shufps(high, r2, 0xe4);
    let x3 = mulps(x3, v2);
    let floor = movaps(e, DIVISOR_FLOOR);
    let divisor = maxps(divisor, floor);
    sum = addps(sum, x3);
    let estimate = rcpps(divisor);
    let refined_term = mulps(mulps(estimate, divisor), estimate);
    let u = movaps(e, pair.addr());
    let refined = subps(addps(estimate, estimate), refined_term);
    let sum = mulps(sum, sum);
    let sum = mulps(sum, refined);
    let u = mulps(u, u);
    let scale = splat0(shufps(refined, refined, 0xff));
    let total = addps(mulps(scale, u), sum);
    x87_quiet(sum3(total))
}
