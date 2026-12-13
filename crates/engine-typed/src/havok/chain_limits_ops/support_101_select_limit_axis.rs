use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::{x87_load32, x87_m32};
const LIMIT_SCALE: u32 = 0x010d_5288;
fn compare_ah(left: f64, right: f64) -> u8 {
    if left.is_nan() || right.is_nan() {
        0x45
    } else if left > right {
        0x00
    } else if left < right {
        0x01
    } else {
        0x40
    }
}
fn movaps(e: &Engine, at: u32) -> Xmm {
    std::array::from_fn(|lane| {
        e.mem
            .f32(at.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")))
    })
}
fn parity_even(ah: u8, mask: u8) -> bool {
    (ah & mask).count_ones() % 2 == 0
}
fn shl8(value: u8, count: u32) -> u8 {
    let count = count & 0x1f;
    if count >= 8 {
        0
    } else {
        value << count
    }
}
fn store_xmm(e: &mut Engine, at: u32, v: Xmm) {
    for (lane, value) in v.iter().enumerate() {
        e.mem.set_f32(
            at.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")),
            *value,
        );
    }
}
fn subps(a: Xmm, b: Xmm) -> Xmm {
    engine_core::sse::subps(a, b)
}
type Xmm = [f32; 4];
fn addps(a: Xmm, b: Xmm) -> Xmm {
    engine_core::sse::addps(a, b)
}
fn chain_row(e: &Engine, ctx: u32, first: u32, second: u32) -> u32 {
    let table = e.mem.u32(ctx.wrapping_add(0x18));
    let bodies = e.mem.u32(ctx.wrapping_add(0x1c));
    let entry = table.wrapping_add(first.wrapping_mul(4));
    let body_a = e.mem.u32(entry).wrapping_add(bodies);
    let body_b = e.mem.u32(entry.wrapping_add(4)).wrapping_add(bodies);
    let record = first.wrapping_mul(3).wrapping_add(second);
    let a50 = movaps(e, body_a.wrapping_add(0x50));
    let b50 = movaps(e, body_b.wrapping_add(0x50));
    let flags = (first << 6).wrapping_add(e.mem.u32(ctx.wrapping_add(0x24)));
    let entry_at = flags.wrapping_add(second.wrapping_mul(5).wrapping_mul(4));
    let m = crate::havok::quiet_bits(e.mem.u32(entry_at.wrapping_add(0x10)));
    let c = movss_mem(e, entry_at.wrapping_add(0x14));
    let seconds = (record << 5).wrapping_add(e.mem.u32(ctx.wrapping_add(0x14)));
    let info = e.mem.u32(ctx);
    let u = store_float(rounded(
        x87_load32(e.mem.u32(info.wrapping_add(0x40))) * x87_load32(m),
    ));
    let s1 = movaps(e, seconds.wrapping_add(0x10));
    let s0 = movaps(e, seconds);
    let tail = rounded(x87_load32(m) * x87_m32(e.mem.u32(seconds.wrapping_add(0x1c))));
    let ga = subps(movaps(e, body_a.wrapping_add(0x20)), a50);
    let fb = subps(movaps(e, body_b.wrapping_add(0x20)), b50);
    let part = mulps(ga, s0);
    let part = addps(part, mulps(fb, s1));
    let part = mulps(part, splat0(c));
    let rest = mulps(s0, a50);
    let rest = addps(rest, mulps(s1, b50));
    let rest = mulps(rest, splat0(movss_bits(u)));
    let sum = sum3(addps(part, rest));
    store_float(rounded(tail - x87_m32(sum.to_bits())))
}
fn movss_bits(bits: u32) -> Xmm {
    [f32::from_bits(bits), 0.0, 0.0, 0.0]
}
fn movss_mem(e: &Engine, at: u32) -> Xmm {
    [e.mem.f32(at), 0.0, 0.0, 0.0]
}
fn mulps(a: Xmm, b: Xmm) -> Xmm {
    engine_core::sse::mulps(a, b)
}
fn splat0(v: Xmm) -> Xmm {
    shufps(v, v, 0)
}
fn sum3(v: Xmm) -> f32 {
    let one = addss(shufps(v, v, 0x55), v);
    addss(shufps(v, v, 0xaa), one)[0]
}
fn addss(dest: Xmm, src: Xmm) -> Xmm {
    engine_core::sse::addss(dest, src)
}
fn shufps(dest: Xmm, src: Xmm, imm: u8) -> Xmm {
    [
        dest[usize::from(imm & 3)],
        dest[usize::from((imm >> 2) & 3)],
        src[usize::from((imm >> 4) & 3)],
        src[usize::from((imm >> 6) & 3)],
    ]
}
// Typed from 00df1260
pub fn select_limit_axis(
    e: &mut Engine,
    context: Ptr,
    link_out: Ptr,
    axis_out: Ptr,
    value_out: Ptr,
) {
    e.with_stack(0x80, |e, frame| {
        let b = frame.addr();
        let at = |offset: u32| b.wrapping_add(offset);
        let ctx = context.addr();
        let mut best = 0u32;
        let mut best_link = u32::MAX;
        let mut best_axis = u32::MAX;
        let vectors = e.mem.u32(ctx.wrapping_add(0x28)).wrapping_add(0x20);
        let mut k = e.mem.u32(ctx.wrapping_add(4)).wrapping_sub(1) as i32;
        store_xmm(e, at(0x40), [0.0; 4]);
        store_xmm(e, at(0x50), [0.0; 4]);
        if k >= 0 {
            let mut block_offset = (k as u32).wrapping_mul(0x3c0);
            let mut row = ((k as u32) << 5).wrapping_add(vectors);
            loop {
                let matrices = e.mem.u32(ctx.wrapping_add(0x20));
                typed_call!(
                    FAMILY,
                    0x00e2_9510,
                    crate::havok::records::transform_pair(
                        e,
                        Ptr::new(at(0x60)),
                        Ptr::new(matrices.wrapping_add(block_offset).wrapping_add(0x180)),
                        Ptr::new(at(0x40))
                    )
                );
                let low = subps(movaps(e, row), movaps(e, at(0x60)));
                store_xmm(e, at(0x40), low);
                let high = subps(movaps(e, row.wrapping_add(0x10)), movaps(e, at(0x70)));
                store_xmm(e, at(0x50), high);
                let flag_offset = (k as u32) << 6;
                for axis in 0..3u32 {
                    let flags = e.mem.u32(ctx.wrapping_add(0x24));
                    let byte = e.mem.u8(flag_offset.wrapping_add(flags));
                    let shift = (axis.to_le_bytes()[0]).wrapping_add(axis.to_le_bytes()[0]);
                    let mode = if shift >= 8 { 0 } else { (byte >> shift) & 3 };
                    if mode != 0 {
                        continue;
                    }
                    let y_bits = crate::havok::quiet_bits(e.mem.u32(at(0x50 + 4 * axis)));
                    let y = x87_load32(y_bits);
                    let entry = e
                        .mem
                        .u32(ctx.wrapping_add(0x24))
                        .wrapping_add(0x14 * axis)
                        .wrapping_add(flag_offset);
                    let scale = e.mem.f64(LIMIT_SCALE);
                    let f1 = x87_load32(e.mem.u32(entry.wrapping_add(4)));
                    let lo = store_float(rounded(y - rounded(f1 * scale)));
                    let f2 = x87_load32(e.mem.u32(entry.wrapping_add(8)));
                    let hi = store_float(rounded(rounded(f2 * scale) - y));
                    let status = compare_ah(x87_load32(hi), x87_load32(lo));
                    let kept = if parity_even(status, 5) { hi } else { lo };
                    let candidate = x87_load32(crate::havok::quiet_bits(kept));
                    let status = compare_ah(x87_load32(best), candidate);
                    if !parity_even(status, 5) {
                        best = store_float(candidate);
                        best_link = k as u32;
                        e.mem.set_u32(value_out.addr(), store_float(y));
                        best_axis = axis;
                    }
                }
                block_offset = block_offset.wrapping_sub(0x3c0);
                row = row.wrapping_sub(0x20);
                k -= 1;
                if k < 0 {
                    break;
                }
            }
            if (best_link as i32) >= 0 {
                let flags = e.mem.u32(ctx.wrapping_add(0x24));
                let value = x87_load32(e.mem.u32(value_out.addr()));
                let record = (best_link << 6).wrapping_add(flags);
                let entry = record.wrapping_add(best_axis.wrapping_mul(5).wrapping_mul(4));
                let flag = x87_load32(e.mem.u32(entry.wrapping_add(4)));
                let status = compare_ah(flag, value);
                let new_mode: u8 = if parity_even(status, 5) { 3 } else { 1 };
                let shift = best_axis.wrapping_add(best_axis);
                let mask = shl8(3, shift);
                let bits = shl8(new_mode & 3, shift);
                let byte = e.mem.u8(record);
                e.mem.set_u8(record, (!mask & byte) | bits);
                e.mem.set_u32(link_out.addr(), best_link);
                e.mem.set_u32(axis_out.addr(), best_axis);
            }
        }
    });
}

// Typed from 00df1430
pub fn select_error_axis(e: &mut Engine, context: Ptr, link_out: Ptr, axis_out: Ptr) {
    e.with_stack(0x210, |e, frame| {
        let b = frame.addr();
        let at = |offset: u32| b.wrapping_add(offset);
        let ctx = context.addr();
        let mut best = 0u32;
        let mut best_link = u32::MAX;
        let mut best_axis = u32::MAX;
        let matrices = e.mem.u32(ctx.wrapping_add(0x20));
        let count = e.mem.u32(ctx.wrapping_add(4));
        let vectors = e.mem.u32(ctx.wrapping_add(0x28)).wrapping_add(0x20);
        for offset in [0x110u32, 0x120, 0x130, 0xf0, 0x100, 0x70, 0x80] {
            store_xmm(e, at(offset), [0.0; 4]);
        }
        typed_call!(
            FAMILY,
            0x00e2_9510,
            crate::havok::records::transform_pair(
                e,
                Ptr::new(at(0x90)),
                Ptr::new(
                    count
                        .wrapping_mul(0x3c0)
                        .wrapping_add(matrices)
                        .wrapping_sub(0x240)
                ),
                Ptr::new(at(0x70))
            )
        );
        let count = e.mem.u32(ctx.wrapping_add(4));
        let t_low = movaps(e, at(0x90));
        let t_high = movaps(e, at(0xa0));
        let row = (count << 5).wrapping_add(vectors).wrapping_sub(0x20);
        let low = subps(movaps(e, row), t_low);
        store_xmm(e, at(0x70), low);
        let high = subps(movaps(e, row.wrapping_add(0x10)), t_high);
        store_xmm(e, at(0x80), high);
        let mut k = count.wrapping_sub(1) as i32;
        if k < 0 {
            return;
        }
        let mut row = ((k as u32) << 5).wrapping_add(vectors).wrapping_sub(0x20);
        let mut previous = k.wrapping_sub(1);
        loop {
            let old_low = movaps(e, at(0xf0));
            let old_high = movaps(e, at(0x100));
            let v_low = movaps(e, at(0x70));
            let v_high = movaps(e, at(0x80));
            let block = ((i16::from_le_bytes((previous).to_le_bytes()[..2].try_into().unwrap())
                as i32) as u32)
                .wrapping_mul(0x3c0)
                .wrapping_add(e.mem.u32(ctx.wrapping_add(0x20)));
            store_xmm(e, at(0x120), old_low);
            store_xmm(e, at(0x130), old_high);
            store_xmm(e, at(0xf0), v_low);
            store_xmm(e, at(0x100), v_high);
            let zero = movaps(e, at(0x110));
            if previous >= 0 {
                typed_call!(
                    FAMILY,
                    0x00e2_9510,
                    crate::havok::records::transform_pair(
                        e,
                        Ptr::new(at(0x90)),
                        Ptr::new(block.wrapping_add(0x180)),
                        Ptr::new(at(0x70))
                    )
                );
                let t_low = movaps(e, at(0x90));
                let low = subps(movaps(e, row), t_low);
                store_xmm(e, at(0x70), low);
                let t_high = movaps(e, at(0xa0));
                let high = subps(movaps(e, row.wrapping_add(0x10)), t_high);
                store_xmm(e, at(0x80), high);
            } else {
                store_xmm(e, at(0x70), zero);
                store_xmm(e, at(0x80), zero);
            }
            if previous >= 0 {
                typed_call!(
                    FAMILY,
                    0x00e2_9250,
                    crate::havok::records::transpose_blocks(
                        e,
                        Ptr::new(at(0x140)),
                        Ptr::new(block.wrapping_add(0x300))
                    )
                );
            } else {
                for (vector, unit) in [
                    (0x140u32, 0x140u32),
                    (0x150, 0x154),
                    (0x160, 0x168),
                    (0x1d0, 0x1d0),
                    (0x1e0, 0x1e4),
                    (0x1f0, 0x1f8),
                ] {
                    store_xmm(e, at(vector), zero);
                    e.mem.set_f32(at(unit), 1.0);
                }
                for vector in [0x170u32, 0x180, 0x190, 0x1a0, 0x1b0, 0x1c0] {
                    store_xmm(e, at(vector), zero);
                }
            }
            typed_call!(
                FAMILY,
                0x00e2_9510,
                crate::havok::records::transform_pair(
                    e,
                    Ptr::new(at(0xb0)),
                    Ptr::new(at(0x140)),
                    Ptr::new(at(0x70))
                )
            );
            typed_call!(
                FAMILY,
                0x00e2_9510,
                crate::havok::records::transform_pair(
                    e,
                    Ptr::new(at(0x90)),
                    Ptr::new(block.wrapping_add(0x600)),
                    Ptr::new(at(0xf0))
                )
            );
            let first = addps(movaps(e, at(0xb0)), movaps(e, at(0x90)));
            let t_high = movaps(e, at(0xa0));
            store_xmm(e, at(0xb0), first);
            let second = addps(movaps(e, at(0xc0)), t_high);
            store_xmm(e, at(0xc0), second);
            typed_call!(
                FAMILY,
                0x00e2_9510,
                crate::havok::records::transform_pair(
                    e,
                    Ptr::new(at(0x90)),
                    Ptr::new(block.wrapping_add(0x6c0)),
                    Ptr::new(at(0x120))
                )
            );
            let first = addps(movaps(e, at(0xb0)), movaps(e, at(0x90)));
            let t_high = movaps(e, at(0xa0));
            store_xmm(e, at(0xb0), first);
            let second = addps(movaps(e, at(0xc0)), t_high);
            store_xmm(e, at(0xc0), second);
            let record = e
                .mem
                .u32(ctx.wrapping_add(0x24))
                .wrapping_add((k as u32) << 6);
            let byte = u32::from(e.mem.u8(record));
            for axis in 0..3u32 {
                let shift = (axis.to_le_bytes()[0]).wrapping_add(axis.to_le_bytes()[0]);
                let mode = (byte >> shift) & 3;
                if mode != 3 && mode != 1 {
                    continue;
                }
                let r_bits = chain_row(e, ctx, k as u32, axis);
                let q_bits = crate::havok::quiet_bits(e.mem.u32(at(0xc0 + 4 * axis)));
                let r = x87_load32(r_bits);
                let q = x87_load32(q_bits);
                let status = compare_ah(r, q);
                let go_on = if mode == 3 {
                    status & 1 == 0
                } else {
                    !parity_even(status, 0x41)
                };
                if !go_on {
                    continue;
                }
                let difference = store_float(rounded(q - r));
                let magnitude = store_float(x87_load32(difference).abs());
                let magnitude = x87_load32(magnitude);
                let status = compare_ah(x87_load32(best), magnitude);
                if !parity_even(status, 5) {
                    best = store_float(magnitude);
                    best_link = k as u32;
                    best_axis = axis;
                }
            }
            row = row.wrapping_sub(0x20);
            previous = previous.wrapping_sub(1);
            k -= 1;
            if k < 0 {
                break;
            }
        }
        if (best_link as i32) >= 0 {
            let record = (best_link << 6).wrapping_add(e.mem.u32(ctx.wrapping_add(0x24)));
            let shift = best_axis.wrapping_add(best_axis);
            let mask = shl8(3, shift);
            let byte = e.mem.u8(record);
            e.mem.set_u8(record, !mask & byte);
            e.mem.set_u32(link_out.addr(), best_link);
            e.mem.set_u32(axis_out.addr(), best_axis);
        }
    });
}

// Typed from 00df19e0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn prepare_link_matrices(
    e: &mut Engine,
    count: i32,
    floats: Ptr,
    flags: Ptr,
    links: Ptr,
    seconds: Ptr,
    table: Ptr,
    bodies: Ptr,
    matrices: Ptr,
    _unused_9: u32,
) {
    e.with_stack(0x1a0, |e, frame| {
        let b = frame.addr();
        let at = |offset: u32| b.wrapping_add(offset);
        for offset in (0xd0u32..=0x190).step_by(0x10) {
            store_xmm(e, at(offset), [0.0; 4]);
        }
        e.mem.set_u32(at(0xb0), at(0xe0));
        if count <= 0 {
            return;
        }
        let f = floats.addr();
        let mut tptr = table.addr().wrapping_add(4);
        let mut sec = seconds.addr().wrapping_add(0x10);
        let mut lnk = links.addr().wrapping_add(0xa0);
        let mut m = matrices.addr().wrapping_add(0x350);
        let mut index = 0i32;
        loop {
            let mut edi = sec.wrapping_sub(0x10);
            let mut esi = lnk.wrapping_sub(0x90);
            let mut edx = m.wrapping_sub(0x110);
            let ebx = m;
            for j in 0..3u32 {
                let first = e.mem.u32(tptr.wrapping_sub(4));
                let second = e.mem.u32(tptr);
                let base = bodies.addr();
                let body_a = first.wrapping_add(base);
                let body_b = second.wrapping_add(base);
                let sj0 = movaps(e, edi);
                let lj0 = movaps(e, esi.wrapping_sub(0x10));
                let lj2 = movaps(e, esi.wrapping_add(0x10));
                let lj1 = movaps(e, esi);
                let sj1 = movaps(e, edi.wrapping_add(0x10));
                store_xmm(e, at(0xc0), sj0);
                let mut cur84 = edx;
                let mut cur6c = edx.wrapping_add(0x90);
                let mut esi_m = esi;
                let mut edi_m = edi;
                for _ in 0..(3 - j) {
                    let b30 = movaps(e, body_b.wrapping_add(0x30));
                    let a30 = movaps(e, body_a.wrapping_add(0x30));
                    let lm0 = movaps(e, esi_m.wrapping_sub(0x10));
                    let t = mulps(lm0, lj0);
                    let by_b = mulps(shufps(b30, b30, 0xff), t);
                    let by_a = mulps(shufps(a30, a30, 0xff), t);
                    let lm2 = movaps(e, esi_m.wrapping_add(0x10));
                    let cross2 = mulps(mulps(lm2, lj2), b30);
                    let lm1 = movaps(e, esi_m);
                    let cross1 = mulps(lm1, lj1);
                    let total = addps(by_a, by_b);
                    let cross1 = mulps(cross1, movaps(e, body_a.wrapping_add(0x30)));
                    let cross2 = addps(cross2, cross1);
                    let total = addps(total, cross2);
                    let s1 = sum3(total);
                    let sm1 = movaps(e, edi_m.wrapping_add(0x10));
                    e.mem.set_f32(at(0xa8), s1);
                    let quiet = crate::havok::quiet_bits(s1.to_bits());
                    let sm0 = movaps(e, edi_m);
                    e.mem.set_u32(cur84, quiet);
                    e.mem.set_u32(cur6c.wrapping_sub(0x90), quiet);
                    let b30 = movaps(e, body_b.wrapping_add(0x30));
                    let part = mulps(mulps(sm1, sj1), b30);
                    let copy = movaps(e, at(0xc0));
                    let part2 = mulps(copy, sm0);
                    let a30 = movaps(e, body_a.wrapping_add(0x30));
                    let part2 = mulps(part2, a30);
                    let total = addps(part, part2);
                    let s2 = sum3(total);
                    e.mem.set_f32(at(0xb4), s2);
                    let quiet = crate::havok::quiet_bits(s2.to_bits());
                    e.mem.set_u32(cur84.wrapping_add(0x90), quiet);
                    e.mem.set_u32(cur6c, quiet);
                    cur84 = cur84.wrapping_add(0x10);
                    cur6c = cur6c.wrapping_add(4);
                    esi_m = esi_m.wrapping_add(0x30);
                    edi_m = edi_m.wrapping_add(0x20);
                }
                // The diagonal: E[0] = f1 * E[0] + f0 and E[0x90] = E[0x90] * f3 + f2.
                let product = rounded(x87_load32(e.mem.u32(f.wrapping_add(4))) *
                    x87_m32(e.mem.u32(edx)));
                e.mem.set_u32(edx, store_float(product));
                let high = rounded(x87_load32(e.mem.u32(edx.wrapping_add(0x90))) *
                    x87_m32(e.mem.u32(f.wrapping_add(0xc))));
                e.mem.set_u32(edx.wrapping_add(0x90), store_float(high));
                let sum = rounded(x87_load32(e.mem.u32(edx)) +  x87_m32(e.mem.u32(f)));
                e.mem.set_u32(edx, store_float(sum));
                let sum = rounded(x87_load32(e.mem.u32(edx.wrapping_add(0x90))) +
                    x87_m32(e.mem.u32(f.wrapping_add(8))));
                e.mem.set_u32(edx.wrapping_add(0x90), store_float(sum));
                edi = edi.wrapping_add(0x20);
                esi = esi.wrapping_add(0x30);
                edx = edx.wrapping_add(0x14);
            }
            // Second part: the 3 by 3 table at M - 0xb0.
            let first = e.mem.u32(tptr.wrapping_sub(4));
            let second = e.mem.u32(tptr);
            let base = bodies.addr();
            let body_b = second.wrapping_add(base);
            let a30_at = first.wrapping_add(base).wrapping_add(0x30);
            let link_base = lnk.wrapping_sub(0xa0).wrapping_add(0x10);
            let table_at = ebx.wrapping_sub(0x110).wrapping_add(0x60);
            let mut sec_o = sec.wrapping_sub(0x10);
            let mut out = table_at;
            for _ in 0..3u32 {
                let s1 = movaps(e, sec_o.wrapping_add(0x10));
                let s0 = movaps(e, sec_o);
                let mut link_m = link_base;
                let mut cell = out;
                for _ in 0..3u32 {
                    let lm2 = movaps(e, link_m.wrapping_add(0x10));
                    let b30 = movaps(e, body_b.wrapping_add(0x30));
                    let lm1 = movaps(e, link_m);
                    let part = mulps(mulps(lm2, s1), b30);
                    let part2 = mulps(s0, lm1);
                    let a30 = movaps(e, a30_at);
                    let part2 = mulps(part2, a30);
                    let total = addps(part, part2);
                    let s = sum3(total);
                    e.mem.set_f32(at(0xac), s);
                    e.mem.set_u32(cell, crate::havok::quiet_bits(s.to_bits()));
                    link_m = link_m.wrapping_add(0x30);
                    cell = cell.wrapping_add(0x10);
                }
                out = out.wrapping_add(4);
                sec_o = sec_o.wrapping_add(0x20);
            }
            // Third part: the table moved into place.
            let table_at = ebx.wrapping_sub(0x110).wrapping_add(0x60);
            for (from, to) in [
                (0x00u32, 0xffff_ff20u32),
                (0x14, 0xffff_ff34),
                (0x28, 0xffff_ff48),
            ] {
                let bits = crate::havok::quiet_bits(e.mem.u32(table_at.wrapping_add(from)));
                e.mem.set_u32(ebx.wrapping_add(to), bits);
            }
            for to in [0xffff_ff2cu32, 0xffff_ff3c, 0xffff_ff4c] {
                e.mem.set_u32(ebx.wrapping_add(to), 0);
            }
            for (from, to) in [
                (0x10u32, 0xffff_ff24u32),
                (0x04, 0xffff_ff30),
                (0x20, 0xffff_ff28),
                (0x08, 0xffff_ff40),
                (0x24, 0xffff_ff38),
                (0x18, 0xffff_ff44),
            ] {
                let bits = crate::havok::quiet_bits(e.mem.u32(table_at.wrapping_add(from)));
                e.mem.set_u32(ebx.wrapping_add(to), bits);
            }
            // Fourth part.
            let n = count;
            if index < n.wrapping_sub(1) {
                let mut edi = lnk.wrapping_sub(0xa0);
                let mut sec_cur = sec;
                let mut out = ebx.wrapping_sub(0x20);
                for _ in 0..3u32 {
                    let cur = movaps(e, sec_cur);
                    let l2 = movaps(e, edi.wrapping_add(0x20));
                    let mut edx_m = lnk;
                    let mut esi_m = sec.wrapping_add(0x50);
                    let mut cell = out;
                    for _ in 0..3u32 {
                        let b30 = movaps(e, body_b.wrapping_add(0x30));
                        let next0 = movaps(e, edx_m.wrapping_sub(0x10));
                        let own0 = movaps(e, edi);
                        let next1 = movaps(e, edx_m);
                        let part = mulps(next0, own0);
                        let b30b = movaps(e, body_b.wrapping_add(0x30));
                        let splat = shufps(b30, b30, 0xff);
                        let part = mulps(part, splat);
                        let diff = subps(mulps(mulps(next1, l2), b30b), part);
                        let s = sum3(diff);
                        let next_sec = movaps(e, esi_m);
                        e.mem.set_f32(at(0xb8), s);
                        e.mem
                            .set_u32(cell.wrapping_sub(0x30), crate::havok::quiet_bits(s.to_bits()));
                        let b30 = movaps(e, body_b.wrapping_add(0x30));
                        let v = mulps(mulps(next_sec, cur), b30);
                        let s2 = sum3(v);
                        e.mem.set_f32(at(0x9c), s2);
                        e.mem
                            .set_u32(cell.wrapping_add(0x60), crate::havok::quiet_bits(s2.to_bits()));
                        let b30 = movaps(e, body_b.wrapping_add(0x30));
                        let v = mulps(mulps(next_sec, l2), b30);
                        let s3 = sum3(v);
                        e.mem.set_f32(at(0xa0), s3);
                        e.mem.set_u32(cell, crate::havok::quiet_bits(s3.to_bits()));
                        let b30 = movaps(e, body_b.wrapping_add(0x30));
                        let v = mulps(mulps(next1, cur), b30);
                        let s4 = sum3(v);
                        e.mem.set_f32(at(0x90), s4);
                        e.mem
                            .set_u32(cell.wrapping_add(0x30), crate::havok::quiet_bits(s4.to_bits()));
                        esi_m = esi_m.wrapping_add(0x20);
                        edx_m = edx_m.wrapping_add(0x30);
                        cell = cell.wrapping_add(0x10);
                    }
                    out = out.wrapping_add(4);
                    sec_cur = sec_cur.wrapping_add(0x20);
                    edi = edi.wrapping_add(0x30);
                }
            } else {
                for k in 0..12u32 {
                    store_xmm(e, ebx.wrapping_sub(0x50).wrapping_add(0x10 * k), [0.0; 4]);
                }
            }
            index += 1;
            tptr = tptr.wrapping_add(4);
            lnk = lnk.wrapping_add(0x90);
            sec = sec.wrapping_add(0x60);
            m = m.wrapping_add(0x3c0);
            if index >= count {
                break;
            }
        }
        let mut record = flags.addr();
        let mut block = matrices.addr();
        let mut after = count.wrapping_sub(1);
        let mut left = count;
        loop {
            e.mem.set_u8(at(0x90), u8::from(after != 0));
            let flag = e.mem.u32(at(0x90));
            typed_call!(FAMILY,0x00df_0870, crate::havok::scene_ops::support_101_a_block_step_runs_the_helpers_in_order_and_clamps_six_floats::a_block_step_runs_the_helpers_in_order_and_clamps_six_floats(e, flag, Ptr::new(block), Ptr::new(record), Ptr::new(at(0xe0)), Ptr::new(at(0xb0))));
            after = after.wrapping_sub(1);
            record = record.wrapping_add(0x40);
            block = block.wrapping_add(0x3c0);
            left -= 1;
            if left == 0 {
                break;
            }
        }
    });
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
