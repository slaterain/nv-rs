use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
struct Clip {
    lo: f32,
    hi: f32,
    r0: f32,
    r1: f32,
    near: u32,
    far: u32,
}
fn big_endian(e: &Engine, at: u32, count: u32) -> u32 {
    let mut value = 0u32;
    for i in 0..count {
        value = (value << 8) | byte(e, at + i);
    }
    value
}
fn byte(e: &Engine, at: u32) -> u32 {
    u32::from(e.mem.u8(at))
}
fn ld(e: &Engine, at: u32) -> f64 {
    f64::from(crate::havok::quiet(e.mem.f32(at)))
}
fn lerp(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    let mut r = [0.0f32; 4];
    for i in 0..4 {
        r[i] = (1.0 - t) * a[i] + b[i] * t;
    }
    r
}
fn own_query(e: &mut Engine, query: u32, local: u32) -> u32 {
    if query != local {
        typed_call!(FAMILY,0x00da_7180, crate::havok::dispatch_ops::hkpmoppaabbcastvirtualmachine::the_record_copy_moves_vectors_floats_and_words(e, Ptr::new(local), Ptr::new(query)));
    }
    local
}
fn report_corrupted(e: &mut Engine, stream: u32, buffer: u32) {
    typed_call!(
        FAMILY,
        0x00cb_1600,
        crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(
            e,
            Ptr::new(stream),
            buffer,
            0x200u32
        )
    );
    typed_call!(
        FAMILY,
        0x00cc_01c0,
        crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(
            e,
            Ptr::new(stream),
            Ptr::new(CORRUPTED_TEXT)
        )
    );
    let reporter: u32 = e.global(ERROR_REPORTER);
    let wanted_break = e
        .vcall(
            reporter,
            0xc,
            &args![3u32, 0x1298_feddu32, buffer, ERROR_FILE, 0x209u32],
        )
        .u32();
    if wanted_break != 0 {
        panic!("00da7f1f: the exe's INT3 trap (the error reporter asked for a break)");
    }
    typed_call!(
        FAMILY,
        0x00cc_00e0,
        crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(
            e,
            Ptr::new(stream)
        )
    );
}
fn set_vec4(e: &mut Engine, at: u32, v: [f32; 4]) {
    for (i, lane) in v.iter().enumerate() {
        e.mem.set_f32(
            at + 4 * u32::try_from(i).expect("index fits in a game word"),
            *lane,
        );
    }
}
fn update_best(e: &mut Engine, me: u32, query: u32, ray: u32) {
    let fraction = crate::havok::quiet(e.mem.f32(me + 0x1c));
    e.mem.set_f32(me + 0x20, fraction);
    let top = e.mem.u32(me + 0x2c);
    let start = vec4(e, top);
    let end = vec4(e, top + 0x10);
    let code = e.mem.u32(me + 0x10);
    let origin = vec4(e, code + 0x10);
    let mut point = [0.0f32; 4];
    for i in 0..4 {
        point[i] = ((1.0 - fraction) * start[i] + end[i] * fraction) - origin[i];
    }
    let scale = e.mem.f32(query + 0x28);
    let offset = vec4(e, query);
    for i in 0..4 {
        let scaled = scale * point[i];
        point[i] = scaled - offset[i];
    }
    set_vec4(e, ray + 0x10, point);
}
fn vec4(e: &Engine, at: u32) -> [f32; 4] {
    [
        e.mem.f32(at),
        e.mem.f32(at + 4),
        e.mem.f32(at + 8),
        e.mem.f32(at + 12),
    ]
}
const CORRUPTED_TEXT: u32 = 0x010d_5100;
const ERROR_FILE: u32 = 0x010d_50c0;
const ERROR_REPORTER: u32 = 0x0126_8360;
const LICENSE_FLAG: u32 = 0x0126_9b0c;
const SCALE_SHIFT: f64 = 1.52587890625e-05;
const THREE: f64 = 3.0;
// Typed from 00da71c0
pub fn hkp_mopp_aabb_cast_virtual_machine_query_ray_on_tree(
    e: &mut Engine,
    this: Ptr,
    query: Ptr,
    code: Ptr,
    ray: Ptr,
    bits: u32,
) {
    visit_hkp_mopp_aabb_cast_virtual_machine_query_ray_on_tree(e, this, query, code, ray, bits)
}

fn visit_hkp_mopp_aabb_cast_virtual_machine_query_ray_on_tree(
    e: &mut Engine,
    this: Ptr,
    query: Ptr,
    code: Ptr,
    ray: Ptr,
    bits: u32,
) {
    let me = this.addr();
    let ray = ray.addr();
    // The frame is laid out like the exe's: the local query record at +0x50, scratch words
    // at +0x80, the leaf call's structure at +0x40, the error stream at +0x94 and its buffer
    // at +0xD0, the copies of the ray at +0xB0 and +0xC0.
    e.with_stack(0x2d0, |e, frame| {
        let f = frame.addr();
        let local = f + 0x50;
        let mut query = query.addr();
        let mut pc = code.addr();
        let mut bits = bits;
        loop {
            let op = byte(e, pc);
            let mut axis: i32 = 999;
            let clip = match op {
                0 => return,
                1..=4 => {
                    let offset = [
                        byte(e, pc + 1) as f32,
                        byte(e, pc + 2) as f32,
                        byte(e, pc + 3) as f32,
                        0.0,
                    ];
                    let scale = (1u32 << op) as f32;
                    let mut start = vec4(e, ray);
                    let mut end = vec4(e, ray + 0x10);
                    for i in 0..4 {
                        start[i] = scale * (start[i] - offset[i]);
                        end[i] = scale * (end[i] - offset[i]);
                    }
                    set_vec4(e, ray, start);
                    set_vec4(e, ray + 0x10, end);
                    let origin = vec4(e, query);
                    let mut corner = [0.0f32; 4];
                    for i in 0..4 {
                        corner[i] = (offset[i] + origin[i]) * scale;
                    }
                    let end_vector = vec4(e, query + 0x10);
                    let mut far_corner = [0.0f32; 4];
                    for i in 0..4 {
                        far_corner[i] = end_vector[i] * scale;
                    }
                    let word = e.mem.u32(query + 0x24).wrapping_add(op);
                    let width = crate::native::to_float(
                        f64::from(e.mem.f32(query + 0x28)) * f64::from(scale),
                    );
                    let depth = crate::native::to_float(
                        f64::from(scale) * f64::from(e.mem.f32(query + 0x20)),
                    );
                    let last = e.mem.u32(query + 0x30);
                    let second = e.mem.u32(query + 0x2c);
                    set_vec4(e, local, corner);
                    e.mem.set_u32(local + 0x24, word);
                    e.mem.set_f32(local + 0x28, width);
                    set_vec4(e, local + 0x10, far_corner);
                    e.mem.set_f32(local + 0x20, depth);
                    e.mem.set_u32(local + 0x30, last);
                    e.mem.set_u32(local + 0x2c, second);
                    query = local;
                    pc = pc.wrapping_add(4);
                    continue;
                }
                5 => {
                    pc = pc.wrapping_add(byte(e, pc + 1)).wrapping_add(2);
                    continue;
                }
                6 => {
                    pc = pc.wrapping_add(big_endian(e, pc + 1, 2)).wrapping_add(3);
                    continue;
                }
                7 => {
                    pc = pc.wrapping_add(big_endian(e, pc + 1, 3)).wrapping_add(4);
                    continue;
                }
                9 => {
                    let add_lanes = byte(e, pc + 1);
                    query = own_query(e, query, local);
                    let value = e.mem.u32(local + 0x2c).wrapping_add(add_lanes);
                    e.mem.set_u32(local + 0x2c, value);
                    pc = pc.wrapping_add(2);
                    continue;
                }
                0xa => {
                    let add_lanes = big_endian(e, pc + 1, 2);
                    query = own_query(e, query, local);
                    let value = e.mem.u32(local + 0x2c).wrapping_add(add_lanes);
                    e.mem.set_u32(local + 0x2c, value);
                    pc = pc.wrapping_add(3);
                    continue;
                }
                0xb => {
                    let value = big_endian(e, pc + 1, 4);
                    query = own_query(e, query, local);
                    e.mem.set_u32(local + 0x2c, value);
                    pc = pc.wrapping_add(5);
                    continue;
                }
                0xc => {
                    bits = big_endian(e, pc + 1, 2) << 9;
                    let base = e.mem.u32(e.mem.u32(me + 0x10) + 0x20);
                    pc = base.wrapping_add(bits);
                    continue;
                }
                0xd => {
                    pc = pc.wrapping_add(5);
                    continue;
                }
                0x10..=0x12 => {
                    let a = op - 0x10;
                    let bound = ld(e, query + 0x10 + 4 * a);
                    axis = a as i32;
                    let clip = Clip {
                        lo: crate::native::to_float(f64::from(byte(e, pc + 2)) - bound),
                        hi: crate::native::to_float(f64::from(byte(e, pc + 1)) + bound),
                        r0: crate::havok::quiet(e.mem.f32(ray + 4 * a)),
                        r1: crate::havok::quiet(e.mem.f32(ray + 0x10 + 4 * a)),
                        near: byte(e, pc + 3),
                        far: 0,
                    };
                    pc = pc.wrapping_add(4);
                    clip
                }
                0x13..=0x1c => {
                    let b1 = byte(e, pc + 1) as i32;
                    let b2 = byte(e, pc + 2) as i32;
                    let p = |i: u32| ld(e, ray + 4 * i);
                    let (center, high, low, r0, r1) = match op {
                        0x13..=0x18 => {
                            let (x, y) = match op {
                                0x13 | 0x14 => (ld(e, query + 0x18), ld(e, query + 0x14)),
                                0x15 | 0x16 => (ld(e, query + 0x18), ld(e, query + 0x10)),
                                _ => (ld(e, query + 0x14), ld(e, query + 0x10)),
                            };
                            let center = crate::native::to_float((x + y) * 2.0);
                            let (i1, i2) = if op & 1 == 1 {
                                (2 * b1, 2 * b2)
                            } else {
                                (2 * b1 - 255, 2 * b2 - 255)
                            };
                            let (r0, r1) = match op {
                                0x13 => (p(2) + p(1), p(6) + p(5)),
                                0x14 => (p(1) - p(2), p(5) - p(6)),
                                0x15 => (p(2) + p(0), p(6) + p(4)),
                                0x16 => (p(0) - p(2), p(4) - p(6)),
                                0x17 => (p(1) + p(0), p(5) + p(4)),
                                _ => (p(0) - p(1), p(4) - p(5)),
                            };
                            (center, i1, i2, r0, r1)
                        }
                        _ => {
                            let center = crate::havok::quiet(e.mem.f32(query + 0x20));
                            let (m1, m2) = match op {
                                0x19 => (3 * b1, 3 * b2),
                                0x1a | 0x1b => (3 * (b1 - 0x55), 3 * (b2 - 0x55)),
                                _ => (3 * (b1 - 0xaa), 3 * (b2 - 0xaa)),
                            };
                            let (r0, r1) = match op {
                                0x19 => ((p(1) + p(0)) + p(2), (p(5) + p(4)) + p(6)),
                                0x1a => ((p(1) + p(0)) - p(2), (p(5) + p(4)) - p(6)),
                                0x1b => ((p(0) - p(1)) + p(2), (p(4) - p(5)) + p(6)),
                                _ => ((p(0) - p(1)) - p(2), (p(4) - p(5)) - p(6)),
                            };
                            (center, m1, m2, r0, r1)
                        }
                    };
                    let clip = Clip {
                        lo: crate::native::to_float(f64::from(low) - f64::from(center)),
                        hi: crate::native::to_float(f64::from(center) + f64::from(high)),
                        r0: crate::native::to_float(r0),
                        r1: crate::native::to_float(r1),
                        near: byte(e, pc + 3),
                        far: 0,
                    };
                    pc = pc.wrapping_add(4);
                    clip
                }
                0x20..=0x22 => {
                    let a = op - 0x20;
                    let b1 = f64::from(byte(e, pc + 1));
                    let bound = ld(e, query + 0x10 + 4 * a);
                    let widened = crate::native::to_float(1.0 + b1);
                    axis = a as i32;
                    let clip = Clip {
                        lo: crate::native::to_float(b1 - bound),
                        hi: crate::native::to_float(bound + f64::from(widened)),
                        r0: crate::havok::quiet(e.mem.f32(ray + 4 * a)),
                        r1: crate::havok::quiet(e.mem.f32(ray + 0x10 + 4 * a)),
                        near: byte(e, pc + 2),
                        far: 0,
                    };
                    pc = pc.wrapping_add(3);
                    clip
                }
                0x23..=0x25 => {
                    let a = op - 0x23;
                    let bound = ld(e, query + 0x10 + 4 * a);
                    axis = a as i32;
                    let clip = Clip {
                        lo: crate::native::to_float(f64::from(byte(e, pc + 2)) - bound),
                        hi: crate::native::to_float(f64::from(byte(e, pc + 1)) + bound),
                        r0: crate::havok::quiet(e.mem.f32(ray + 4 * a)),
                        r1: crate::havok::quiet(e.mem.f32(ray + 0x10 + 4 * a)),
                        near: big_endian(e, pc + 5, 2),
                        far: big_endian(e, pc + 3, 2),
                    };
                    pc = pc.wrapping_add(7);
                    clip
                }
                0x26..=0x2b => {
                    let (a, lo, hi);
                    if op <= 0x28 {
                        a = op - 0x26;
                        let bound = ld(e, query + 0x10 + 4 * a);
                        lo = crate::native::to_float(f64::from(byte(e, pc + 1)) - bound);
                        hi = crate::native::to_float(f64::from(byte(e, pc + 2)) + bound);
                        pc = pc.wrapping_add(3);
                    } else {
                        a = op - 0x29;
                        let inverse = f64::from(e.mem.f32(me + 0x14));
                        let scale = f64::from(e.mem.f32(query + 0x28));
                        let first = f64::from(big_endian(e, pc + 1, 3));
                        let second = f64::from(big_endian(e, pc + 4, 3));
                        let low_bound = ld(e, query + 4 * a);
                        let high_bound = ld(e, query + 0x10 + 4 * a);
                        let t1 = crate::native::to_float(first * inverse);
                        let t2 = crate::native::to_float(f64::from(t1) * scale);
                        let t3 = crate::native::to_float(f64::from(t2) - low_bound);
                        lo = crate::native::to_float(f64::from(t3) - high_bound);
                        let u1 = crate::native::to_float(second * inverse);
                        let u2 = crate::native::to_float(f64::from(u1) * scale);
                        let u3 = crate::native::to_float(f64::from(u2) - low_bound);
                        hi = crate::native::to_float(f64::from(u3) + high_bound);
                        pc = pc.wrapping_add(7);
                    }
                    let r0 = crate::havok::quiet(e.mem.f32(ray + 4 * a));
                    let r1 = crate::havok::quiet(e.mem.f32(ray + 0x10 + 4 * a));

                    let side = if r1 > r0 {
                        if lo > r1 || hi < r0 {
                            return;
                        }
                        0u32
                    } else {
                        if lo > r0 || hi < r1 {
                            return;
                        }
                        1
                    };
                    let start = vec4(e, ray);
                    let end = vec4(e, ray + 0x10);
                    let d0 = crate::native::to_float(f64::from(r0) - f64::from(hi));
                    let d1 = crate::native::to_float(f64::from(r1) - f64::from(hi));
                    if f64::from(d1) * f64::from(d0) < 0.0 {
                        let t = crate::native::to_float(
                            f64::from(d0) / (f64::from(d0) - f64::from(d1)),
                        );
                        // The slot of the side that lies beyond the upper bound.
                        let at = if side == 0 { ray + 0x10 } else { ray };
                        set_vec4(e, at, lerp(start, end, t));
                    }
                    let e0 = crate::native::to_float(f64::from(r0) - f64::from(lo));
                    let e1 = crate::native::to_float(f64::from(r1) - f64::from(lo));
                    if f64::from(e1) * f64::from(e0) < 0.0 {
                        let t = crate::native::to_float(
                            f64::from(e0) / (f64::from(e0) - f64::from(e1)),
                        );
                        let at = if side == 0 { ray } else { ray + 0x10 };
                        set_vec4(e, at, lerp(start, end, t));
                    }
                    continue;
                }
                0x30..=0x53 => {
                    let value = match op {
                        0x30..=0x4f => op - 0x30,
                        0x50 => byte(e, pc + 1),
                        0x51 => big_endian(e, pc + 1, 2),
                        0x52 => big_endian(e, pc + 1, 3),
                        _ => big_endian(e, pc + 1, 4),
                    };
                    let mask = e.mem.u32(me + 0x30);
                    let chunk = (((bits as i32) >> 9) << 8) as u32 & mask;
                    let id = chunk | e.mem.u32(query + 0x2c).wrapping_add(value);
                    let top = e.mem.u32(me + 0x2c);
                    let holder = e.mem.u32(e.mem.u32(top + 0x38));
                    let table = e.mem.u32(holder + 0x34);
                    let object = if table == 0 { 0 } else { table + 0x10 };
                    let buffer = f + 0xd0;
                    let shape = e.vcall(object, 0x14, &args![id, buffer]).u32();
                    let top = e.mem.u32(me + 0x2c);
                    let words = e.mem.u32(top + 0x30);
                    let tail = e.mem.u32(words + 0xc) + 0xc;
                    let (word34, word38) = (e.mem.u32(top + 0x34), e.mem.u32(top + 0x38));
                    let flag = e
                        .vcall(tail, 4, &args![f + 0x3f, words, word34, word38, object, id])
                        .u32();
                    if e.mem.u8(flag) == 0 {
                        return;
                    }
                    let top = e.mem.u32(me + 0x2c);
                    let holder = e.mem.u32(top + 0x38);
                    let list = e.mem.u32(top + 0x30);
                    let table = e.mem.u32(list);
                    let key = byte(
                        e,
                        e.mem
                            .u32(me + 0x18)
                            .wrapping_add(0xd)
                            .wrapping_shl(5)
                            .wrapping_add(e.mem.u32(shape + 0xc))
                            .wrapping_add(table),
                    );
                    e.mem.set_u32(f + 0x40, shape);
                    e.mem.set_u32(f + 0x44, id);
                    let extra = e.mem.u32(holder + 8);
                    e.mem.set_u32(f + 0x48, extra);
                    e.mem.set_u32(f + 0x4c, holder);
                    let routine = e
                        .mem
                        .u32(table.wrapping_add(key * 0x14).wrapping_add(0x9ac));
                    let (out, context) = (e.mem.u32(me + 0x24), e.mem.u32(me + 0x28));
                    let word34 = e.mem.u32(top + 0x34);
                    e.call(routine, &args![word34, f + 0x40, list, out, context]);
                    let fraction = crate::havok::quiet(e.mem.f32(e.mem.u32(me + 0x24) + 4));
                    e.mem.set_f32(me + 0x1c, fraction);
                    return;
                }
                0x60..=0x6b => {
                    let (value, length) = match op {
                        0x60..=0x63 => (byte(e, pc + 1), 2),
                        0x64..=0x67 => (big_endian(e, pc + 1, 2), 3),
                        _ => (big_endian(e, pc + 1, 4), 5),
                    };
                    pc = pc.wrapping_add(length);
                    e.mem.set_u32(f + 0x80 + 4 * (op & 3), value);
                    // The query's word at +0x30 survives the copy.
                    let kept = e.mem.u32(local + 0x30);
                    query = own_query(e, query, local);
                    e.mem.set_u32(local + 0x30, kept);
                    continue;
                }
                0x70 => {
                    bits = big_endian(e, pc + 1, 4);
                    let base = e.mem.u32(e.mem.u32(me + 0x10) + 0x20);
                    pc = base.wrapping_add(bits);
                    continue;
                }
                _ => {
                    report_corrupted(e, f + 0x94, f + 0xd0);
                    continue;
                }
            };
            let Clip {
                lo,
                hi,
                r0,
                r1,
                near,
                far,
            } = clip;
            // The ray lies outside the interval: only the far block is left.
            if lo > r1 && r0 < lo {
                pc = pc.wrapping_add(far);
                continue;
            }
            pc = pc.wrapping_add(near);
            if hi < r0 && hi < r1 {
                continue;
            }
            let start = vec4(e, ray);
            let end = vec4(e, ray + 0x10);
            let d0 = crate::native::to_float(f64::from(r0) - f64::from(hi));
            let d1 = crate::native::to_float(f64::from(r1) - f64::from(hi));
            let c0 = crate::native::to_float(f64::from(r0) - f64::from(lo));
            let c1 = crate::native::to_float(f64::from(r1) - f64::from(lo));
            let copy = f + 0xb0;
            if d1 > d0 {
                // The far block first, with the ray clipped at the upper bound.
                let mut clipped = end;
                if f64::from(d1) * f64::from(d0) < 0.0 {
                    let t =
                        crate::native::to_float(f64::from(d0) / (f64::from(d0) - f64::from(d1)));
                    clipped = lerp(start, end, t);
                }
                set_vec4(e, copy, start);
                set_vec4(e, copy + 0x10, clipped);
                let other = pc.wrapping_add(far).wrapping_sub(near);
                visit_hkp_mopp_aabb_cast_virtual_machine_query_ray_on_tree(
                    e,
                    this,
                    Ptr::new(query),
                    Ptr::new(other),
                    Ptr::new(copy),
                    bits,
                );
                if f64::from(c1) * f64::from(c0) < 0.0 {
                    let t =
                        crate::native::to_float(f64::from(c0) / (f64::from(c0) - f64::from(c1)));
                    let new_start = lerp(vec4(e, ray), vec4(e, ray + 0x10), t);
                    set_vec4(e, ray, new_start);
                }
                if e.mem.f32(me + 0x1c) < e.mem.f32(me + 0x20) {
                    update_best(e, me, query, ray);
                    if axis < 3 && lo > crate::native::to_float(ld(e, ray + 0x10 + 4 * axis as u32))
                    {
                        return;
                    }
                }
            } else {
                // The near block first, with the ray clipped at the lower bound.
                let mut clipped = end;
                if f64::from(c1) * f64::from(c0) < 0.0 {
                    let t =
                        crate::native::to_float(f64::from(c0) / (f64::from(c0) - f64::from(c1)));
                    clipped = lerp(start, end, t);
                }
                set_vec4(e, copy, start);
                set_vec4(e, copy + 0x10, clipped);
                visit_hkp_mopp_aabb_cast_virtual_machine_query_ray_on_tree(
                    e,
                    this,
                    Ptr::new(query),
                    Ptr::new(pc),
                    Ptr::new(copy),
                    bits,
                );
                if f64::from(d1) * f64::from(d0) < 0.0 {
                    let t =
                        crate::native::to_float(f64::from(d0) / (f64::from(d0) - f64::from(d1)));
                    let new_start = lerp(vec4(e, ray), vec4(e, ray + 0x10), t);
                    set_vec4(e, ray, new_start);
                }
                if e.mem.f32(me + 0x1c) < e.mem.f32(me + 0x20) {
                    update_best(e, me, query, ray);
                    if axis < 3 && crate::native::to_float(ld(e, ray + 0x10 + 4 * axis as u32)) > hi
                    {
                        return;
                    }
                }
                pc = pc.wrapping_add(far).wrapping_sub(near);
            }
        }
    });
}

// Typed from 00da8180
pub fn hkp_mopp_aabb_cast_virtual_machine_aabb_cast(
    e: &mut Engine,
    this: Ptr,
    record: Ptr,
    output: u32,
    context: u32,
) {
    let me = this.addr();
    if e.mem.u8(LICENSE_FLAG) == 0 {
        typed_call!(
            FAMILY,
            0x00df_22f0,
            crate::havok::dispatch_ops::hkpsolvercheck::hkp_process_flying_colors(
                e,
                Ptr::new(LICENSE_FLAG)
            )
        );
        if e.mem.u8(LICENSE_FLAG) == 0 {
            return;
        }
    }
    let record = record.addr();
    e.mem.set_u32(me + 0x2c, record);
    let code_object = e.mem.u32(e.mem.u32(e.mem.u32(record + 0x38)) + 0x14);
    e.mem.set_u32(me + 0x10, code_object);
    e.mem.set_u32(me + 0x28, context);
    e.mem.set_u32(me + 0x24, output);
    let word = e.mem.u32(e.mem.u32(e.mem.u32(record + 0x34)) + 0xc);
    e.mem.set_f32(me + 0x1c, 1.0);
    e.mem.set_f32(me + 0x20, 1.0);
    e.mem.set_u32(me + 0x18, word);
    let code_bytes = e.mem.u32(code_object + 0x20);
    let unit = ld(e, code_object + 0x1c);
    e.mem
        .set_f32(me + 0x14, crate::native::to_float(1.0 / unit));
    let scale = crate::native::to_float(unit * SCALE_SHIFT);
    e.with_stack(0x6c, |e, frame| {
        let b = frame.addr();
        // The query record at +0x2C of the frame, the ray at +0xC.
        let query = b + 0x2c;
        let ray = b + 0xc;
        set_vec4(e, query, [0.0; 4]);
        let direction = vec4(e, record + 0x20);
        let mut scaled = [0.0f32; 4];
        for i in 0..4 {
            scaled[i] = scale * direction[i];
        }
        set_vec4(e, query + 0x10, scaled);
        let sum = scaled[2] + (scaled[1] + scaled[0]);
        e.mem.set_f32(query + 0x20, crate::native::to_float(f64::from(sum) * THREE));
        e.mem.set_u32(query + 0x24, 0);
        e.mem.set_f32(query + 0x28, scale);
        e.mem.set_u32(query + 0x2c, 0);
        e.mem.set_u32(query + 0x30, 0);
        let origin = vec4(e, code_object + 0x10);
        let start = vec4(e, record);
        let end = vec4(e, record + 0x10);
        let mut moved_start = [0.0f32; 4];
        let mut moved_end = [0.0f32; 4];
        for i in 0..4 {
            moved_start[i] = scale * (start[i] - origin[i]);
            moved_end[i] = scale * (end[i] - origin[i]);
        }
        set_vec4(e, ray, moved_start);
        set_vec4(e, ray + 0x10, moved_end);
        let mask = if e.mem.u8(code_bytes) != 0x0d {
            0
        } else {
            0xffff_ffffu32
        };
        e.mem.set_u32(me + 0x30, mask);
        typed_call!(FAMILY,0x00da_71c0, crate::havok::box_casts_ops::hkpmoppaabbcastvirtualmachine::hkp_mopp_aabb_cast_virtual_machine_query_ray_on_tree(e, this, Ptr::new(query), Ptr::new(code_bytes), Ptr::new(ray), 0));
    });
}
