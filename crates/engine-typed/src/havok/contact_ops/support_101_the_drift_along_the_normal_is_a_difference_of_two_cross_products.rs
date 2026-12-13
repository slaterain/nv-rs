use engine_core::prelude::*;

type Xmm = [f32; 4];
fn movaps(e: &Engine, at: u32) -> Xmm {
    std::array::from_fn(|lane| {
        e.mem
            .f32(at.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")))
    })
}

fn shufps(dest: Xmm, src: Xmm, imm: u8) -> Xmm {
    [
        dest[usize::from(imm & 3)],
        dest[usize::from((imm >> 2) & 3)],
        src[usize::from((imm >> 4) & 3)],
        src[usize::from((imm >> 6) & 3)],
    ]
}

// Typed from 00df2510
pub fn the_drift_along_the_normal_is_a_difference_of_two_cross_products(
    e: &mut Engine,
    a1: Ptr,
    a2: Ptr,
    a3: Ptr,
    a4: Ptr,
    a5: Ptr,
) -> f32 {
    // SSE arithmetic with the SSE choice of NaN (the shared `engine_core::sse` helpers): a NaN in
    // the destination operand wins (quieted), else a NaN in the source (quieted); an invalid
    // operation on two numbers gives the default NaN 0xffc00000.
    use engine_core::sse::{addps as add_lanes, mulps as mul, subps as sub};
    // MOVAPS XMM2,[a5]; MOVAPS XMM0,[a3]; MOVAPS XMM3,[a1+0x1c0]; SUBPS XMM1(=XMM2),XMM0.
    let point = movaps(e, a5.addr());
    let first = movaps(e, a3.addr());
    let m3 = movaps(e, a1.addr().wrapping_add(0x1c0));
    let d1 = sub(point, first);
    let second = movaps(e, a4.addr());
    let m4 = movaps(e, a2.addr().wrapping_add(0x1c0));
    let d2 = sub(point, second);
    let down = shufps(d1, d1, 0xd2);
    let up = shufps(d1, d1, 0xc9);
    let forward = mul(shufps(m3, m3, 0xc9), down);
    let back = mul(shufps(m3, m3, 0xd2), up);
    let offset = movaps(e, a1.addr().wrapping_add(0x1b0));
    let down2 = shufps(d2, d2, 0xd2);
    let cross = add_lanes(sub(forward, back), offset);
    let forward = mul(shufps(m4, m4, 0xc9), down2);
    let up2 = shufps(d2, d2, 0xc9);
    let back = mul(shufps(m4, m4, 0xd2), up2);
    let offset = movaps(e, a2.addr().wrapping_add(0x1b0));
    let cross2 = add_lanes(sub(forward, back), offset);
    let diff = sub(cross, cross2);
    let normal = movaps(e, a5.addr().wrapping_add(0x10));
    let product = mul(diff, normal);
    // ADDSS XMM1(lane 1),XMM0(lane 0); ADDSS XMM2(lane 2),XMM1; MOVSS; FLD (quiets).
    let first_two = engine_core::sse::add(product[1], product[0]);
    let sum = engine_core::sse::add(product[2], first_two);
    x87_quiet(sum)
}
