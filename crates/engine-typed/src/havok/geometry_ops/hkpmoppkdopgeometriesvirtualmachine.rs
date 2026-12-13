use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const SAVED_K_DOP_SIZE: u32 = 0x70;
const CORRUPTED_TEXT: u32 = 0x010d_5100;
const ERROR_FILE: u32 = 0x010e_d034;
const ERROR_REPORTER: u32 = 0x0126_8360;
fn big_endian(e: &Engine, at: u32, count: u32) -> u32 {
    (0..count).fold(0u32, |acc, i| (acc << 8).wrapping_add(byte(e, at + i)))
}
fn byte(e: &Engine, at: u32) -> u32 {
    u32::from(e.mem.u8(at))
}
fn combined_axis_operand(op: u32, value: i32) -> i32 {
    match op {
        0x13 | 0x15 | 0x17 => value.wrapping_mul(2),
        0x14 | 0x16 | 0x18 => value.wrapping_mul(2).wrapping_sub(255),
        0x19 => value.wrapping_mul(3),
        0x1a | 0x1b => value.wrapping_sub(0x55).wrapping_mul(3),
        _ => value.wrapping_sub(0xaa).wrapping_mul(3),
    }
}
fn copy_record(e: &mut Engine, from: u32, to: u32) {
    for i in 0..6 {
        let word = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, word);
    }
}
fn query_both_halves(
    e: &mut Engine,
    this: Ptr,
    state: u32,
    code: u32,
    axis: u32,
    (near, far): (u32, u32),
    (upper, lower): (f32, f32),
) {
    let t = this.addr();
    let upper_slot = t + 0x48 + axis * 8;
    let lower_slot = t + 0x44 + axis * 8;
    let first = code.wrapping_add(near);
    let saved_upper = x87_quiet_bits(e.mem.u32(upper_slot));
    e.mem.set_u32(upper_slot, upper.to_bits());
    hkp_mopp_k_dop_geometries_virtual_machine_query_mopp_k_dop_geometries_recurse(
        e,
        this,
        Ptr::new(state),
        Ptr::new(first),
    );
    e.mem.set_u32(upper_slot, x87_quiet_bits(saved_upper));
    let second = first.wrapping_add(far.wrapping_sub(near));
    let saved_lower = x87_quiet_bits(e.mem.u32(lower_slot));
    e.mem.set_u32(lower_slot, lower.to_bits());
    hkp_mopp_k_dop_geometries_virtual_machine_query_mopp_k_dop_geometries_recurse(
        e,
        this,
        Ptr::new(state),
        Ptr::new(second),
    );
    e.mem.set_u32(lower_slot, x87_quiet_bits(saved_lower));
}
fn scale(e: &Engine, this: u32) -> f64 {
    f64::from(x87_quiet(e.mem.f32(this + 0x10)))
}
// Typed from 00e65040
pub fn hkp_mopp_k_dop_geometries_virtual_machine_push_k_dop(
    e: &mut Engine,
    this: Ptr,
    has_value: u8,
    value: u32,
) {
    let t = this.addr();
    let saved = e.mem.u32(t + 0x40);
    e.mem.set_u8(saved + 0x6d, has_value);
    if has_value != 0 {
        e.mem.set_u32(saved + 0x68, value);
    }
    let depth = e.mem.u8(t + 0xac);
    e.mem.set_u8(saved + 0x6c, depth);
    for word in 0..0x1a {
        let bits = e.mem.u32(t + 0x44 + 4 * word);
        e.mem.set_u32(saved + 4 * word, bits);
    }
    e.mem
        .set_u32(t + 0x40, saved.wrapping_add(SAVED_K_DOP_SIZE));
}

// Typed from 00e65080
pub fn hkp_mopp_k_dop_geometries_virtual_machine_add_hit(
    e: &mut Engine,
    this: Ptr,
    hit: u32,
    _unused_0: u32,
) {
    let t = this.addr();
    let array = t + 0x34;
    let count = e.mem.u32(t + 0x38) as i32;
    let data = e.mem.u32(array);
    let found = (0..count).any(|i| e.mem.u32(data.wrapping_add(4 * i as u32)) == hit);
    if !found {
        let restricted = e.mem.u8(t + 0xb8) != 0;
        let is_the_one = restricted && hit == e.mem.u32(t + 0xbc);
        if !restricted || is_the_one {
            typed_call!(FAMILY,0x00e6_5040, crate::havok::geometry_ops::hkpmoppkdopgeometriesvirtualmachine::hkp_mopp_k_dop_geometries_virtual_machine_push_k_dop(e, this, 1, hit));
            let set = e.mem.u8(t + 0xb0) != 0 || is_the_one;
            e.mem.set_u8(t + 0xb0, u8::from(set));
        }
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
        if e.mem.u32(array + 4) == capacity {
            let allocator = e.mem.u32(router + 0x10);
            typed_call!(
                FAMILY,
                0x00c9_0940,
                crate::havok::world::reserve_more(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(array),
                    4u32 as i32
                )
            );
        }
        let size = e.mem.u32(array + 4);
        let data = e.mem.u32(array);
        e.mem.set_u32(data.wrapping_add(size.wrapping_mul(4)), hit);
        e.mem.set_u32(array + 4, size.wrapping_add(1));
    }
    if e.mem.u8(t + 0xb0) != 0 {
        e.mem.set_u8(t + 0xc0, 1);
    }
}

// Typed from 00e65140
pub fn hkp_mopp_k_dop_geometries_virtual_machine_query_mopp_k_dop_geometries_recurse(
    e: &mut Engine,
    this: Ptr,
    state: Ptr,
    code: Ptr,
) {
    visit_hkp_mopp_k_dop_geometries_virtual_machine_query_mopp_k_dop_geometries_recurse(
        e, this, state, code,
    )
}

fn visit_hkp_mopp_k_dop_geometries_virtual_machine_query_mopp_k_dop_geometries_recurse(
    e: &mut Engine,
    this: Ptr,
    state: Ptr,
    code: Ptr,
) {
    let t = this.addr();
    e.with_stack(0x230, |e, frame| {
        // The frame: the local record at +0, the slots of commands 0x60 to 0x6B from +0x14,
        // the error stream at +0x18 and its 0x200-byte buffer behind it.
        let local = frame.addr();
        let mut s = state.addr();
        let mut c = code.addr();
        loop {
            if e.mem.u8(t + 0xc0) != 0 {
                return;
            }
            let op = byte(e, c);
            match op {
                0..=4 => {
                    let shift = 0x10u32.wrapping_sub(e.mem.u32(s + 0xc)) & 31;
                    let words = [0, 4, 8, 0xc, 0x10, 0x14].map(|offset| e.mem.u32(s + offset));
                    for axis in 0..3u32 {
                        let value =
                            (byte(e, c + 1 + axis) << shift).wrapping_add(words[axis as usize]);
                        e.mem.set_u32(local + 4 * axis, value);
                    }
                    e.mem.set_u32(local + 0xc, words[3].wrapping_add(op));
                    e.mem.set_u32(local + 0x10, words[4]);
                    e.mem.set_u32(local + 0x14, words[5]);
                    s = local;
                    c += 4;
                }
                5 => c = c.wrapping_add(byte(e, c + 1) + 2),
                6 => c = c.wrapping_add(big_endian(e, c + 1, 2) + 3),
                7 => c = c.wrapping_add(big_endian(e, c + 1, 3) + 4),
                9..=11 => {
                    let (amount, length) = match op {
                        9 => (byte(e, c + 1), 2),
                        10 => (big_endian(e, c + 1, 2), 3),
                        _ => (big_endian(e, c + 1, 4), 5),
                    };
                    if s != local {
                        copy_record(e, s, local);
                        s = local;
                    }
                    let id_offset = if op == 11 {
                        amount
                    } else {
                        e.mem.u32(local + 0x10).wrapping_add(amount)
                    };
                    e.mem.set_u32(local + 0x10, id_offset);
                    c += length;
                }
                0x10..=0x12 => {
                    let axis = op - 0x10;
                    let shift = 0x10u32.wrapping_sub(e.mem.u32(s + 0xc)) & 31;
                    let base = e.mem.u32(s + 4 * axis);
                    let factor = scale(e, t);
                    let upper = (byte(e, c + 1) << shift).wrapping_add(base);
                    let lower = (byte(e, c + 2) << shift).wrapping_add(base);
                    let upper = crate::native::to_float(f64::from(i32::from_le_bytes(upper.to_le_bytes())) * factor);
                    let lower = crate::native::to_float(f64::from(i32::from_le_bytes(lower.to_le_bytes())) * factor);
                    let skip = byte(e, c + 3);
                    query_both_halves(e, this, s, c + 4, axis, (0, skip), (upper, lower));
                    return;
                }
                0x13..=0x1c => {
                    let axis = op - 0x10;
                    let shift = 0x10u32.wrapping_sub(e.mem.u32(s + 0xc)) & 31;
                    let [x, y, z] = [0, 4, 8].map(|offset| e.mem.u32(s + offset) as i32);
                    let sum = match op {
                        0x13 => z.wrapping_add(y),
                        0x14 => y.wrapping_sub(z),
                        0x15 => z.wrapping_add(x),
                        0x16 => x.wrapping_sub(z),
                        0x17 => y.wrapping_add(x),
                        0x18 => x.wrapping_sub(y),
                        0x19 => z.wrapping_add(y).wrapping_add(x),
                        0x1a => y.wrapping_sub(z).wrapping_add(x),
                        0x1b => z.wrapping_sub(y).wrapping_add(x),
                        _ => x.wrapping_sub(z).wrapping_sub(y),
                    };
                    let upper = combined_axis_operand(op, byte(e, c + 1) as i32);
                    let lower = combined_axis_operand(op, byte(e, c + 2) as i32);
                    let upper = f64::from(upper.wrapping_shl(shift));
                    let lower = f64::from(lower.wrapping_shl(shift));
                    let factor = scale(e, t);
                    let sum = sum as f32;
                    let upper = crate::native::to_float(upper + f64::from(sum));
                    let lower = crate::native::to_float(f64::from(sum) + lower);
                    let upper = crate::native::to_float(f64::from(upper) * factor);
                    let lower = crate::native::to_float(f64::from(lower) * factor);
                    let skip = byte(e, c + 3);
                    query_both_halves(e, this, s, c + 4, axis, (0, skip), (upper, lower));
                    return;
                }
                0x20..=0x22 => {
                    let axis = op - 0x20;
                    let shift = 0x10u32.wrapping_sub(e.mem.u32(s + 0xc)) & 31;
                    let base = e.mem.u32(s + 4 * axis);
                    let position = ((byte(e, c + 1) << shift).wrapping_add(base) as i32) as f32;
                    let cell = f64::from(1u32.wrapping_shl(shift) as i32);
                    let factor = scale(e, t);
                    let cell_end = crate::native::to_float(cell + f64::from(position));
                    let lower = crate::native::to_float(f64::from(position) * factor);
                    let upper = crate::native::to_float(factor * f64::from(cell_end));
                    let skip = byte(e, c + 2);
                    query_both_halves(e, this, s, c + 3, axis, (0, skip), (upper, lower));
                    return;
                }
                0x23..=0x25 => {
                    let axis = op - 0x23;
                    let shift = 0x10u32.wrapping_sub(e.mem.u32(s + 0xc)) & 31;
                    let base = e.mem.u32(s + 4 * axis);
                    let factor = scale(e, t);
                    let upper = (byte(e, c + 1) << shift).wrapping_add(base);
                    let lower = (byte(e, c + 2) << shift).wrapping_add(base);
                    let upper = crate::native::to_float(f64::from(i32::from_le_bytes(upper.to_le_bytes())) * factor);
                    let lower = crate::native::to_float(f64::from(i32::from_le_bytes(lower.to_le_bytes())) * factor);
                    let near = big_endian(e, c + 3, 2);
                    let far = big_endian(e, c + 5, 2);
                    query_both_halves(e, this, s, c + 7, axis, (near, far), (upper, lower));
                    return;
                }
                0x26..=0x2b => {
                    let (axis, lower, upper, length) = if op <= 0x28 {
                        let axis = op - 0x26;
                        let shift = 0x10u32.wrapping_sub(e.mem.u32(s + 0xc)) & 31;
                        let base = e.mem.u32(s + 4 * axis);
                        let factor = scale(e, t);
                        let lower = (byte(e, c + 1) << shift).wrapping_add(base);
                        let upper = (byte(e, c + 2) << shift).wrapping_add(base);
                        let lower = crate::native::to_float(f64::from(i32::from_le_bytes(lower.to_le_bytes())) * factor);
                        let upper = crate::native::to_float(f64::from(i32::from_le_bytes(upper.to_le_bytes())) * factor);
                        (axis, lower, upper, 3)
                    } else {
                        let factor = scale(e, t);
                        let lower = crate::native::to_float(f64::from(big_endian(e, c + 1, 3) as i32) * factor);
                        let upper = crate::native::to_float(f64::from(big_endian(e, c + 4, 3) as i32) * factor);
                        (op - 0x29, lower, upper, 7)
                    };
                    let limit = e.mem.u32(t + 0xb4) as i32;
                    let pushed = limit == 0 || (e.mem.u32(t + 0xac) as i32) < limit;
                    if pushed {
                        typed_call!(FAMILY,0x00e6_5040, crate::havok::geometry_ops::hkpmoppkdopgeometriesvirtualmachine::hkp_mopp_k_dop_geometries_virtual_machine_push_k_dop(e, this, 0, 0xffff_ffff));
                    }
                    let lower_slot = t + 0x44 + axis * 8;
                    let upper_slot = t + 0x48 + axis * 8;
                    let saved_lower = x87_quiet_bits(e.mem.u32(lower_slot));
                    let saved_upper = x87_quiet_bits(e.mem.u32(upper_slot));
                    e.mem.set_u32(lower_slot, lower.to_bits());
                    e.mem.set_u32(upper_slot, upper.to_bits());
                    let depth = e.mem.u32(t + 0xac);
                    e.mem.set_u32(t + 0xac, depth.wrapping_add(1));
                    visit_hkp_mopp_k_dop_geometries_virtual_machine_query_mopp_k_dop_geometries_recurse(
                        e,
                        this,
                        Ptr::new(s),
                        Ptr::new(c + length),
                    );
                    let depth = e.mem.u32(t + 0xac);
                    e.mem.set_u32(t + 0xac, depth.wrapping_sub(1));
                    // The byte ranges pop the saved k-dop unless the query was stopped; the
                    // 24-bit ranges pop it whenever the flag at +0xB8 is set.
                    let popped =
                        pushed && e.mem.u8(t + 0xb8) != 0 && (op > 0x28 || e.mem.u8(t + 0xc0) == 0);
                    if popped {
                        let top = e.mem.u32(t + 0x40);
                        e.mem.set_u32(t + 0x40, top.wrapping_sub(SAVED_K_DOP_SIZE));
                    }
                    e.mem.set_u32(lower_slot, saved_lower);
                    e.mem.set_u32(upper_slot, saved_upper);
                    return;
                }
                0x30..=0x52 => {
                    let id = match op {
                        0x30..=0x4f => op - 0x30,
                        0x50 => byte(e, c + 1),
                        0x51 => big_endian(e, c + 1, 2),
                        _ => big_endian(e, c + 1, 3),
                    };
                    e.mem.set_u32(t + 0x30, id);
                    let id_offset = e.mem.u32(s + 0x10);
                    let hit = id.wrapping_add(id_offset);
                    e.mem.set_u32(t + 0x30, hit);
                    typed_call!(FAMILY,0x00e6_5080, crate::havok::geometry_ops::hkpmoppkdopgeometriesvirtualmachine::hkp_mopp_k_dop_geometries_virtual_machine_add_hit(e, this, hit, s + 0x14));
                    e.mem.set_u32(t + 0x30, 0xffff_ffff);
                    return;
                }
                0x60..=0x6b => {
                    let (value, length) = match op {
                        0x60..=0x63 => (byte(e, c + 1), 2),
                        0x64..=0x67 => (big_endian(e, c + 1, 2), 3),
                        _ => (big_endian(e, c + 1, 4), 5),
                    };
                    e.mem.set_u32(local + 0x14 + 4 * (op & 3), value);
                    c += length;
                    // The exe keeps the record's last word in a register across the copy.
                    let kept = e.mem.u32(local + 0x14);
                    if s != local {
                        copy_record(e, s, local);
                        s = local;
                    }
                    e.mem.set_u32(local + 0x14, kept);
                }
                _ => {
                    let stream = local + 0x18;
                    let buffer = stream + 0xc;
                    typed_call!(FAMILY,0x00cb_1600, crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(e, Ptr::new(stream), buffer, 0x200u32));
                    typed_call!(FAMILY,0x00cc_01c0, crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(e, Ptr::new(stream), Ptr::new(CORRUPTED_TEXT)));
                    let reporter: u32 = e.global(ERROR_REPORTER);
                    let wanted_break = e
                        .vcall(
                            reporter,
                            0xc,
                            &args![3u32, 0x1298_feddu32, buffer, ERROR_FILE, 0x251u32],
                        )
                        .u32();
                    if wanted_break != 0 {
                        panic!(
                            "00e65140: the exe's INT3 trap (the error reporter asked for a break)"
                        );
                    }
                    typed_call!(FAMILY,0x00cc_00e0, crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(e, Ptr::new(stream)));
                }
            }
        }
    });
}
