use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::{x87_load32, x87_m32};
const NO_HIT: u32 = 0x0104_da48;
const RECORD_VTABLE: u32 = 0x010c_ebe0;
const ZERO_DOUBLE: u32 = 0x0101_2060;
fn copy16(e: &mut Engine, from: u32, to: u32) {
    for i in 0..4 {
        let word = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, word);
    }
}
fn dot3(a: Vec4, b: Vec4) -> f32 {
    let p = [a[0] * b[0], a[1] * b[1], a[2] * b[2]];
    p[2] + (p[1] + p[0])
}
fn ld(e: &Engine, at: u32) -> Vec4 {
    [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
}
fn load_float(e: &Engine, at: u32) -> f32 {
    crate::havok::quiet(e.mem.f32(at))
}
fn st(e: &mut Engine, at: u32, v: Vec4) {
    for (i, lane) in v.into_iter().enumerate() {
        e.mem.set_f32(
            at + 4 * u32::try_from(i).expect("index fits in a game word"),
            lane,
        );
    }
}
type Vec4 = [f32; 4];
fn fcom_status(st0: f64, operand: f64) -> u8 {
    if st0.is_nan() || operand.is_nan() {
        0x45
    } else if st0 < operand {
        0x01
    } else if st0 == operand {
        0x40
    } else {
        0
    }
}
fn parity_even(status: u8) -> bool {
    (status & 5).count_ones() % 2 == 0
}
fn step_lanes(scale: f32, direction: Vec4, position: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| scale * direction[i] + position[i])
}
// Typed from 00daf540
pub fn hkp_iterative_linear_cast_agent_linear_cast(
    e: &mut Engine,
    this: Ptr,
    body: Ptr,
    other: Ptr,
    input: Ptr,
    output: Ptr,
    early_out: Ptr,
) {
    let t = this.addr();
    let (a1, a2) = (body.addr(), other.addr());
    let inp = input.addr();
    let (out4, out5) = (output.addr(), early_out.addr());
    e.with_stack(0x200, |e, frame| {
        let f = frame.addr();
        let record = f + 0x54;
        let hit = f + 0x14;
        let copy = f + 0xc4;
        let motion = f + 0x114;
        let big = load_float(e, NO_HIT);
        let raise = load_float(e, inp + 0x64);
        for i in 0..20 {
            let word = e.mem.u32(inp + 4 * i);
            e.mem.set_u32(copy + 4 * i, word);
        }
        let raised = crate::native::to_float(f64::from(raise) + f64::from(load_float(e, copy + 8)));
        e.mem.set_f32(copy + 8, raised);
        e.mem.set_f32(record + 0x2c, big);
        e.mem.set_f32(record + 4, big);
        e.mem.set_u32(record, RECORD_VTABLE);
        e.mem.set_u8(record + 8, 0);
        e.vcall(t, 0x10, &args![a1, a2, copy, record]);
        if e.mem.u8(record + 8) == 0 {
            return;
        }
        let mut d = load_float(e, record + 0x2c);
        copy16(e, record + 0x10, hit);
        copy16(e, record + 0x20, hit + 0x10);
        e.mem.set_u32(hit + 0x20, a1);
        e.mem.set_u32(hit + 0x24, a2);
        let limit = load_float(e, inp + 8);
        if limit > d && out5 != 0 {
            e.vcall(out5, 4, &args![hit]);
            d = load_float(e, record + 0x2c);
        }
        let direction = ld(e, inp + 0x50);
        st(e, f + 0xb4, direction);
        let s = crate::havok::quiet(dot3(direction, ld(e, record + 0x20)));
        let f1 = crate::native::to_float(f64::from(d) + f64::from(s));
        if f1 > 0.0 {
            return;
        }
        let u = load_float(e, inp + 0x60);
        let reach = f64::from(s) + f64::from(u);
        // daf667..daf672: `TEST AH,1; JZ` leaves only when C0 is clear, so a NaN goes on.
        let below_zero = !(reach)
            .partial_cmp(&(e.mem.f64(ZERO_DOUBLE)))
            .is_some_and(|order| order.is_ge());
        if !below_zero {
            return;
        }
        let list = e.mem.u32(inp + 0x68);
        if load_float(e, list) >= d {
            if 0.0 < d {
                let fraction =
                    crate::native::to_float(f64::from(d) / (f64::from(d) - f64::from(f1)));
                if load_float(e, out4 + 4) < fraction {
                    return;
                }
                e.mem.set_f32(hit + 0x1c, fraction);
            } else {
                e.mem.set_f32(hit + 0x1c, 0.0);
            }
            e.vcall(out4, 4, &args![hit]);
            return;
        }
        let fraction = crate::native::to_float(f64::from(d) / (f64::from(d) - f64::from(f1)));
        e.mem.set_f32(hit + 0x1c, fraction);
        let second = f + 0x84;
        e.mem.set_u32(second, RECORD_VTABLE);
        e.mem.set_u8(second + 8, 0);
        e.mem.set_f32(second + 0x2c, big);
        e.mem.set_f32(second + 4, big);
        let source_motion = e.mem.u32(a1 + 8);
        typed_call!(
            FAMILY,
            0x00d4_31b0,
            crate::havok::dispatch_ops::hkptransformagent::hkp_motion_state_copy_constructor(
                e,
                Ptr::new(motion),
                Ptr::new(source_motion)
            )
        );
        let body_record = f + 0x44;
        let first_word = e.mem.u32(a1);
        e.mem.set_u32(body_record + 0xc, a1);
        e.mem.set_u32(body_record + 8, motion);
        e.mem.set_u32(body_record, first_word);
        e.mem.set_u32(body_record + 4, 0xffff_ffff);
        let mut remaining = (e.mem.u32(list + 4) as i32).wrapping_sub(1);
        if remaining >= 0 {
            let mut step = ld(e, f + 0xb4);
            loop {
                e.mem.set_f32(second + 0x2c, big);
                e.mem.set_f32(second + 4, big);
                let current = load_float(e, hit + 0x1c);
                e.mem.set_u8(second + 8, 0);
                let state = e.mem.u32(a1 + 8);
                let position = ld(e, state + 0x30);
                let moved = [0, 1, 2, 3].map(|i| current * step[i] + position[i]);
                st(e, motion + 0x30, moved);
                e.vcall(t, 0x10, &args![body_record, a2, copy, second]);
                step = ld(e, inp + 0x50);
                let slope = crate::havok::quiet(dot3(step, ld(e, second + 0x20)));
                // daf7ff..daf808: as above, a NaN goes on.
                let negative = !(slope)
                    .partial_cmp(&(0.0))
                    .is_some_and(|order| order.is_ge());
                if !negative {
                    return;
                }
                let drop = -slope;
                let product = crate::native::to_float(f64::from(current) * f64::from(drop));
                let d2 = load_float(e, second + 0x2c);
                if f64::from(product) + f64::from(d2) > f64::from(drop) {
                    return;
                }
                let refined =
                    crate::native::to_float(f64::from(current) + f64::from(d2) / f64::from(drop));
                if load_float(e, out4 + 4) < refined {
                    return;
                }
                copy16(e, second + 0x20, hit + 0x10);
                e.mem.set_f32(hit + 0x1c, refined);
                copy16(e, second + 0x10, hit);
                let list_now = e.mem.u32(inp + 0x68);
                let first = load_float(e, list_now);
                // daf882..daf889: a NaN takes the next entry.
                if !(first)
                    .partial_cmp(&(d2))
                    .is_some_and(|order| order.is_ge())
                {
                    remaining -= 1;
                    if remaining >= 0 {
                        continue;
                    }
                }
                break;
            }
        }
        e.vcall(out4, 4, &args![hit]);
    });
}

// Typed from 00daf8e0
pub fn hkp_iterative_linear_cast_agent_static_linear_cast(
    e: &mut Engine,
    body: Ptr,
    other: Ptr,
    input: Ptr,
    collector: Ptr,
    start_collector: Ptr,
) {
    let (p1, p2) = (body.addr(), other.addr());
    let inp = input.addr();
    let (out4, out5) = (collector.addr(), start_collector.addr());
    // `s` below is the 16-byte-aligned stack frame after the three register pushes.
    e.with_stack(0x1d0, |e, frame| {
        let s = frame.addr();
        let record = s + 0x90;
        let hit = s + 0x60;
        let copy = s + 0xd0;
        let second = s + 0x30;
        let body_record = s + 0x20;
        let motion = s + 0x120;
        // 00daf8ec: FLD [0104da48], FST/FSTP into the record's two distance floats.
        let big = store_float(x87_load32(e.mem.u32(NO_HIT)));
        e.mem.set_u32(record + 0x2c, big);
        e.mem.set_u32(record + 4, big);
        let dispatcher = e.mem.u32(inp);
        let raise = x87_load32(e.mem.u32(inp + 0x64));
        for i in 0..20 {
            let word = e.mem.u32(inp + 4 * i);
            e.mem.set_u32(copy + 4 * i, word);
        }
        let raised = rounded(raise + x87_m32(e.mem.u32(copy + 8)));
        e.mem.set_u32(copy + 8, store_float(raised));
        e.mem.set_u32(record, RECORD_VTABLE);
        e.mem.set_u8(record + 8, 0);
        let type_a = e.mem.u32(e.mem.u32(p1) + 0xc);
        let type_b = e.mem.u32(e.mem.u32(p2) + 0xc);
        let index_at = (type_a.wrapping_add(0xd) << 5)
            .wrapping_add(type_b)
            .wrapping_add(dispatcher);
        let index = u32::from(e.mem.u8(index_at));
        let function = e
            .mem
            .u32(dispatcher.wrapping_add(index * 0x14).wrapping_add(0x9a8));
        e.call(function, &args![p1, p2, copy, record]);
        if e.mem.u8(record + 8) == 0 {
            return;
        }
        // 00daf989
        let mut d = x87_load32(e.mem.u32(record + 0x2c));
        copy16(e, record + 0x20, hit + 0x10);
        let limit = x87_load32(e.mem.u32(inp + 8));
        e.mem.set_u32(hit + 0x20, p1);
        e.mem.set_u32(hit + 0x24, p2);
        copy16(e, record + 0x10, hit);
        if fcom_status(limit, d) & 0x41 == 0 && out5 != 0 {
            e.vcall(out5, 4, &args![hit]);
            d = x87_load32(e.mem.u32(record + 0x2c));
        }
        // 00daf9e0
        let direction = ld(e, inp + 0x50);
        st(e, s + 0xc0, direction);
        let slope_s = x87_load32(dot3(direction, ld(e, record + 0x20)).to_bits());
        let f1 = x87_load32(store_float(rounded(d + slope_s)));
        if fcom_status(f1, 0.0) & 0x41 == 0 {
            return;
        }
        // 00dafa33
        let reach = rounded(slope_s + x87_load32(e.mem.u32(inp + 0x60)));
        if fcom_status(reach, e.mem.f64(ZERO_DOUBLE)) & 1 == 0 {
            return;
        }
        let list = e.mem.u32(inp + 0x68);
        if fcom_status(x87_load32(e.mem.u32(list)), d) & 1 == 0 {
            // 00dafa59
            if !parity_even(fcom_status(0.0, d)) {
                // 00dafa65
                let product = rounded(rounded(d - f1) * x87_load32(e.mem.u32(out4 + 4)));
                let q = x87_load32(store_float(product));
                if !parity_even(fcom_status(q, d)) {
                    return;
                }
            }
            // 00dafa87 / 00dafa9e: the FLDZ goes to the fraction.
            e.mem.set_u32(hit + 0x1c, store_float(0.0));
            e.vcall(out4, 4, &args![hit]);
            return;
        }
        // 00dafab9
        let source_motion = e.mem.u32(p1 + 8);
        e.mem.set_u32(second, RECORD_VTABLE);
        let mut fraction = store_float(rounded(d / rounded(d - f1)));
        e.mem.set_u8(second + 8, 0);
        let big = store_float(x87_load32(e.mem.u32(NO_HIT)));
        e.mem.set_u32(second + 0x2c, big);
        e.mem.set_u32(second + 4, big);
        typed_call!(
            FAMILY,
            0x00d4_31b0,
            crate::havok::dispatch_ops::hkptransformagent::hkp_motion_state_copy_constructor(
                e,
                Ptr::new(motion),
                Ptr::new(source_motion)
            )
        );
        let first_word = e.mem.u32(p1);
        e.mem.set_u32(body_record + 0xc, p1);
        e.mem.set_u32(body_record + 8, motion);
        e.mem.set_u32(body_record, first_word);
        e.mem.set_u32(body_record + 4, 0xffff_ffff);
        let mut remaining = (e.mem.u32(list + 4) as i32).wrapping_sub(1);
        if remaining < 0 {
            e.vcall(out4, 4, &args![hit]);
            return;
        }
        // 00dafb17: the direction copy, then input + 0x50 again from the second pass on.
        let mut step = ld(e, s + 0xc0);
        loop {
            // 00dafb20
            let big = store_float(x87_load32(e.mem.u32(NO_HIT)));
            let state = e.mem.u32(p1 + 8);
            e.mem.set_u32(second + 0x2c, big);
            e.mem.set_u8(second + 8, 0);
            e.mem.set_u32(second + 4, big);
            let position = ld(e, state + 0x30);
            let moved = step_lanes(f32::from_bits(fraction), step, position);
            st(e, motion + 0x30, moved);
            e.call(function, &args![body_record, p2, copy, second]);
            if e.mem.u8(second + 8) == 0 {
                return;
            }
            // 00dafb7d
            let current = x87_load32(fraction);
            let normal = ld(e, second + 0x20);
            step = ld(e, inp + 0x50);
            copy16(e, second + 0x10, hit);
            st(e, hit + 0x10, normal);
            e.mem.set_u32(hit + 0x1c, store_float(current));
            let slope = x87_load32(dot3(step, normal).to_bits());
            if fcom_status(slope, 0.0) & 1 == 0 {
                return;
            }
            // 00dafbd4: FCHS, through the stack slot.
            let drop = x87_load32(store_float(-slope));
            let product = x87_load32(store_float(rounded(drop * current)));
            let d2 = x87_load32(e.mem.u32(second + 0x2c));
            if fcom_status(rounded(product + d2), drop) & 0x41 == 0 {
                return;
            }
            // 00dafbfd
            let first = x87_load32(e.mem.u32(e.mem.u32(inp + 0x68)));
            if fcom_status(first, d2) & 1 == 0 {
                break;
            }
            // 00dafc0b
            fraction = store_float(rounded(current + rounded(d2 / drop)));
            let refined = x87_load32(fraction);
            let allowed = x87_load32(e.mem.u32(out4 + 4));
            if !parity_even(fcom_status(allowed, refined)) {
                return;
            }
            remaining = remaining.wrapping_sub(1);
            if remaining < 0 {
                break;
            }
        }
        // 00dafc2f / 00dafc4b
        e.vcall(out4, 4, &args![hit]);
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
