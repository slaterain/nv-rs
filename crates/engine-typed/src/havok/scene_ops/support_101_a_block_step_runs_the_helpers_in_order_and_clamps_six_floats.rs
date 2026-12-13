use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MINIMUM: u32 = 0x0104_da4c;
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
fn store_xmm(e: &mut Engine, at: u32, v: Xmm) {
    for (lane, value) in v.iter().enumerate() {
        e.mem.set_f32(
            at.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")),
            *value,
        );
    }
}
type Xmm = [f32; 4];
fn addps(a: Xmm, b: Xmm) -> Xmm {
    engine_core::sse::addps(a, b)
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
fn shufps(dest: Xmm, src: Xmm, imm: u8) -> Xmm {
    [
        dest[usize::from(imm & 3)],
        dest[usize::from((imm >> 2) & 3)],
        src[usize::from((imm >> 4) & 3)],
        src[usize::from((imm >> 6) & 3)],
    ]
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
    let m = x87_quiet_bits(e.mem.u32(entry_at.wrapping_add(0x10)));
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
// Typed from 00df0870
pub fn a_block_step_runs_the_helpers_in_order_and_clamps_six_floats(
    e: &mut Engine,
    flag: u32,
    block: Ptr,
    flagrec: Ptr,
    out: Ptr,
    cursor: Ptr,
) {
    e.with_stack(0x310, |e, frame| {
        let base = frame.addr();
        let copy = base.wrapping_add(0x10);
        let tmp = base.wrapping_add(0x250);
        let second_copy = base.wrapping_add(0x190);
        let me = block.addr();
        for i in 0..24u32 {
            let vector = movaps(e, me.wrapping_add(0x240 + 0x10 * i));
            store_xmm(e, copy.wrapping_add(0x10 * i), vector);
        }
        typed_call!(FAMILY,0x00df_06a0, crate::havok::sdk::support_101_the_first_block_marks_each_axis_with_a_unit_entry::the_first_block_marks_each_axis_with_a_unit_entry(e, flagrec, flag, Ptr::new(copy), Ptr::new(copy.wrapping_add(0xc0))));
        typed_call!(FAMILY,0x00df_07c0, crate::havok::vector_ops::support_101_the_vector_clearer_takes_the_axes_of_the_flag_byte::the_vector_clearer_takes_the_axes_of_the_flag_byte(e, flagrec, out));
        typed_call!(FAMILY,0x00e2_9250, crate::havok::records::transpose_blocks(e, block, out));
        let held = e.mem.u32(cursor.addr());
        typed_call!(FAMILY,0x00e2_9470, crate::havok::records::multiply_blocks(e, Ptr::new(tmp), block, Ptr::new(held)));
        let rows = me.wrapping_add(0xc0);
        for i in 0..12u32 {
            let vector = movaps(e, copy.wrapping_add(0x10 * i));
            store_xmm(e, rows.wrapping_add(0x10 * i), vector);
        }
        typed_call!(FAMILY,0x00e2_9380, crate::havok::records::subtract_blocks(e, Ptr::new(rows), Ptr::new(tmp)));
        let minimum = x87_quiet_bits(e.mem.u32(MINIMUM));
        for offset in [0xc0u32, 0x150, 0xd4, 0x164, 0xe8, 0x178] {
            let at = me.wrapping_add(offset);
            let value = x87_quiet_bits(e.mem.u32(at));
            let above = compare_ah(x87_load32(value), x87_load32(minimum)) & 0x41 == 0;
            e.mem.set_u32(at, if above { value } else { minimum });
        }
        for i in 0..12u32 {
            let vector = movaps(e, rows.wrapping_add(0x10 * i));
            store_xmm(e, second_copy.wrapping_add(0x10 * i), vector);
        }
        typed_call!(FAMILY,0x00e2_98f0, crate::havok::records::set_inverse(e, Ptr::new(rows), Ptr::new(second_copy)));
        let next = me.wrapping_add(0x180);
        typed_call!(FAMILY,0x00e2_9470, crate::havok::records::multiply_blocks(e, Ptr::new(next), Ptr::new(rows), Ptr::new(copy.wrapping_add(0xc0))));
        for i in 0..12u32 {
            let vector = movaps(e, me.wrapping_add(0x300 + 0x10 * i));
            store_xmm(e, out.addr().wrapping_add(0x10 * i), vector);
        }
        e.mem.set_u32(cursor.addr(), next);
    });
}

// Typed from 00df0d30
pub fn the_two_rows_of_every_axis_follow_the_formulas(e: &mut Engine, context: Ptr, rows: Ptr) {
    let ctx = context.addr();
    let count = e.mem.i32(ctx.wrapping_add(4));
    if count <= 0 {
        return;
    }
    let mut link = e.mem.u32(ctx.wrapping_add(0x10)).wrapping_add(0x10);
    let mut second = e.mem.u32(ctx.wrapping_add(0x14)).wrapping_add(0x10);
    let mut flag_offset = 0u32;
    let mut row = rows.addr();
    let mut index = 0u32;
    loop {
        let table = e.mem.u32(ctx.wrapping_add(0x18));
        let bodies = e.mem.u32(ctx.wrapping_add(0x1c));
        let entry = table.wrapping_add(index.wrapping_mul(4));
        let body_a = e.mem.u32(entry).wrapping_add(bodies);
        let body_b = e.mem.u32(entry.wrapping_add(4)).wrapping_add(bodies);
        let a40 = movaps(e, body_a.wrapping_add(0x40));
        let a50 = movaps(e, body_a.wrapping_add(0x50));
        let a10 = movaps(e, body_a.wrapping_add(0x10));
        let a20 = movaps(e, body_a.wrapping_add(0x20));
        let b40 = movaps(e, body_b.wrapping_add(0x40));
        let b50 = movaps(e, body_b.wrapping_add(0x50));
        let b10 = movaps(e, body_b.wrapping_add(0x10));
        let b20 = movaps(e, body_b.wrapping_add(0x20));
        let from_b = subps(b10, b40);
        let d = subps(subps(a10, a40), from_b);
        let diff = subps(a40, b40);
        let fb = subps(b20, b50);
        let ga = subps(a20, a50);
        let flags = e.mem.u32(ctx.wrapping_add(0x24)).wrapping_add(flag_offset);
        let mut entry_at = flags.wrapping_add(0x14);
        for axis in 0..3u32 {
            let f3 = x87_quiet_bits(e.mem.u32(ctx.wrapping_add(0xc)));
            let f2 = x87_quiet_bits(e.mem.u32(ctx.wrapping_add(8)));
            let info = e.mem.u32(ctx);
            let lm1 = movaps(e, link.wrapping_sub(0x10));
            let l0 = movaps(e, link);
            let l1 = movaps(e, link.wrapping_add(0x10));
            let f3_splat = splat0(movss_bits(f3));
            let f2_value = x87_load32(f2);
            let scale = store_float(rounded(
                x87_load32(e.mem.u32(info.wrapping_add(0x40))) * f2_value,
            ));
            let head = rounded(f2_value * x87_m32(e.mem.u32(link.wrapping_sub(4))));
            let part = mulps(ga, l0);
            let part = addps(part, mulps(fb, l1));
            let part = addps(part, mulps(d, lm1));
            let part = mulps(part, f3_splat);
            let rest = mulps(l1, b50);
            let rest = addps(rest, mulps(a50, l0));
            let rest = addps(rest, mulps(diff, lm1));
            let rest = mulps(rest, splat0(movss_bits(scale)));
            let sum = sum3(addps(part, rest));
            let value = store_float(rounded(head - x87_m32(sum.to_bits())));
            e.mem
                .set_u32(row.wrapping_add(4 * axis), x87_quiet_bits(value));

            let info = e.mem.u32(ctx);
            let m = x87_quiet_bits(e.mem.u32(entry_at.wrapping_sub(4)));
            let c = movss_mem(e, entry_at);
            let s_prev = movaps(e, second.wrapping_sub(0x10));
            let s_here = movaps(e, second);
            let m_value = x87_load32(m);
            let scale = store_float(rounded(
                x87_load32(e.mem.u32(info.wrapping_add(0x40))) * m_value,
            ));
            let part = mulps(a50, s_prev);
            let part = addps(part, mulps(b50, s_here));
            let part = mulps(part, splat0(movss_bits(scale)));
            let other = mulps(ga, s_prev);
            let other = addps(other, mulps(fb, s_here));
            let other = mulps(other, splat0(c));
            let tail = rounded(m_value * x87_m32(e.mem.u32(second.wrapping_add(0xc))));
            let sum = sum3(addps(part, other));
            let value = store_float(rounded(tail - x87_m32(sum.to_bits())));
            e.mem
                .set_u32(row.wrapping_add(0x10 + 4 * axis), x87_quiet_bits(value));
            link = link.wrapping_add(0x30);
            second = second.wrapping_add(0x20);
            entry_at = entry_at.wrapping_add(0x14);
        }
        flag_offset = flag_offset.wrapping_add(0x40);
        e.mem.set_u32(row.wrapping_add(0xc), 0);
        e.mem.set_u32(row.wrapping_add(0x1c), 0);
        index = index.wrapping_add(1);
        row = row.wrapping_add(0x20);
        if (index as i32) >= e.mem.i32(ctx.wrapping_add(4)) {
            break;
        }
    }
}

// Typed from 00df1060
pub fn a_single_row_value_matches_the_second_row_of_the_full_pass(
    e: &mut Engine,
    first: u32,
    second: u32,
    context: Ptr,
    rows: Ptr,
) {
    let value = chain_row(e, context.addr(), first, second);
    let at = rows
        .addr()
        .wrapping_add(first << 5)
        .wrapping_add(second.wrapping_mul(4))
        .wrapping_add(0x10);
    e.mem.set_u32(at, x87_quiet_bits(value));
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
