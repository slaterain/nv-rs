use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const AXIS_MASKS: u32 = 0x010c_92e0;
const FLOAT_MAX: u32 = 0x00c9_8210;
const MARGIN: u32 = 0x0102_90b0;
const SIXTEEN_BIT_RANGE: u32 = 0x0102_17d0;
fn leaf(
    e: &mut Engine,
    frame: u32,
    header: u32,
    count: u32,
    words: [u32; 5],
    floats: [f32; 2],
    a10: u32,
) {
    if header == 0x7fff_ffff || (count as i32) <= 0 {
        return;
    }
    let [a2, a3, a4, a5, a6] = words;
    let [a7, a8] = floats;
    let zero: Vec4 = [0.0; 4];
    let weight = [quiet_float(e.mem.u32(HIGH_WEIGHT)); 4];
    let near_value = [quiet_float(e.mem.u32(ZERO_LANE_NEAR)); 4];
    let far_value = [quiet_float(e.mem.u32(ZERO_LANE_FAR)); 4];
    let start_all = [a7; 4];
    let end_all = [a8; 4];
    let mut entry = a2.wrapping_add((header & 0x7fff_ffff) << 4);
    for _ in 0..count {
        let dwords: [u32; 4] = std::array::from_fn(|lane| {
            e.mem
                .u32(entry + 4 * u32::try_from(lane).expect("index fits in a game word"))
        });
        let first_word = e.mem.u16(entry + 6);
        let second_word = e.mem.u16(entry + 0xe);
        let scale = mulps(load_lanes(e, BOX_WORD_SCALE), load_lanes(e, a3));
        let offset = load_lanes(e, a4);
        let direction = load_lanes(e, a6);
        let low_words = punpcklwd(dwords, [0; 4]);
        let high_words = punpckhwd(dwords, [0; 4]);
        let low_part = cvtdq2ps(psrld(pslld(low_words, 16), 16));
        let low_top = cvtdq2ps(psrld(low_words, 16));
        let box_min = addps(mulps(low_top, weight), low_part);
        let high_part = cvtdq2ps(psrld(pslld(high_words, 16), 16));
        let high_top = cvtdq2ps(psrld(high_words, 16));
        let box_max = addps(mulps(high_top, weight), high_part);
        let box_min = addps(mulps(box_min, scale), offset);
        let box_max = addps(mulps(box_max, scale), offset);
        let spread = unpckhps(direction, load_lanes(e, ONES));
        let packed = shufps(direction, spread, 0xc4);
        let estimate = rcpps(packed);
        let refined = subps(
            addps(estimate, estimate),
            mulps(mulps(estimate, packed), estimate),
        );
        let is_zero = cmpeqps(zero, direction);
        let inverse = orps(andnps(is_zero, refined), andps(is_zero, zero));
        let origin = load_lanes(e, a5);
        let near_raw = mulps(subps(box_min, origin), inverse);
        let far_raw = mulps(subps(box_max, origin), inverse);
        let forward = cmpleps(zero, inverse);
        let flat = cmpeqps(zero, inverse);
        let low_pick = orps(andnps(forward, far_raw), andps(forward, near_raw));
        let t_near = orps(andnps(flat, low_pick), andps(flat, near_value));
        let high_pick = orps(andps(forward, far_raw), andnps(forward, near_raw));
        let t_far = orps(andnps(flat, high_pick), andps(flat, far_value));
        let far_min = minps(
            minps(shufps(t_far, t_far, 0x00), shufps(t_far, t_far, 0x55)),
            shufps(t_far, t_far, 0xaa),
        );
        let end = minps(end_all, far_min);
        let near_max = maxps(
            maxps(shufps(t_near, t_near, 0x00), shufps(t_near, t_near, 0x55)),
            shufps(t_near, t_near, 0xaa),
        );
        let start = maxps(start_all, near_max);
        let hit = cmpltps(start, end);
        let not_flat_hit = andnps(flat, hit);
        let inside = andps(
            andps(cmpleps(box_min, origin), cmpleps(origin, box_max)),
            flat,
        );
        let result = orps(not_flat_hit, inside);
        if movmskps(result) & 7 == 7 {
            let id = u32::from(first_word) | (u32::from(second_word) << 16);
            e.vcall(a10, 4, &args![frame + 0x17, id]);
        }
        entry = entry.wrapping_add(16);
    }
}
fn load_float(e: &Engine, address: u32) -> f64 {
    x87_load32(e.mem.u32(address))
}
fn load_lanes(e: &Engine, address: u32) -> Vec4 {
    load_vec(e, address)
}
fn operand(e: &Engine, base: u32, axis: u32) -> f64 {
    x87_m32(e.mem.u32(base.wrapping_add(4 * axis)))
}
fn quiet_float(bits: u32) -> f32 {
    f32::from_bits(x87_quiet_bits(bits))
}
fn stored_float(value: f64) -> f32 {
    f32::from_bits(store_float(value))
}
const BOX_WORD_SCALE: u32 = 0x011b_6de0;
const HIGH_WEIGHT: u32 = 0x010c_d644;
const ONES: u32 = 0x010c_7170;
const ZERO_LANE_FAR: u32 = 0x0104_da48;
const ZERO_LANE_NEAR: u32 = 0x0104_e148;
fn addps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| sse_lane(dest[lane], source[lane], |a, b| a + b))
}
type Vec4 = [f32; 4];
fn sse_lane(dest: f32, source: f32, op: fn(f32, f32) -> f32) -> f32 {
    if dest.is_nan() {
        sse_quiet(dest)
    } else if source.is_nan() {
        sse_quiet(source)
    } else {
        op(dest, source)
    }
}
fn sse_quiet(value: f32) -> f32 {
    f32::from_bits(value.to_bits() | 0x0040_0000)
}
fn cmpeqps(dest: Vec4, source: Vec4) -> Vec4 {
    from_lane_bits(std::array::from_fn(|lane| {
        if dest[lane] == source[lane] {
            u32::MAX
        } else {
            0
        }
    }))
}
fn from_lane_bits(bits: [u32; 4]) -> Vec4 {
    std::array::from_fn(|lane| f32::from_bits(bits[lane]))
}
fn cmpltps(dest: Vec4, source: Vec4) -> Vec4 {
    from_lane_bits(std::array::from_fn(|lane| {
        if dest[lane] < source[lane] {
            u32::MAX
        } else {
            0
        }
    }))
}
fn load_vec(e: &Engine, address: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(address.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")))
    })
}
fn movmskps(v: Vec4) -> u32 {
    (0..4).fold(0, |mask, lane| mask | ((v[lane].to_bits() >> 31) << lane))
}
fn mulps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| sse_lane(dest[lane], source[lane], |a, b| a * b))
}
fn shufps(dest: Vec4, source: Vec4, selector: u8) -> Vec4 {
    [
        dest[usize::from(selector & 3)],
        dest[usize::from((selector >> 2) & 3)],
        source[usize::from((selector >> 4) & 3)],
        source[usize::from((selector >> 6) & 3)],
    ]
}
fn subps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| sse_lane(dest[lane], source[lane], |a, b| a - b))
}
fn unpckhps(dest: Vec4, source: Vec4) -> Vec4 {
    [dest[2], source[2], dest[3], source[3]]
}
fn andnps(dest: Vec4, source: Vec4) -> Vec4 {
    let (d, s) = (lane_bits(dest), lane_bits(source));
    from_lane_bits(std::array::from_fn(|lane| !d[lane] & s[lane]))
}
fn lane_bits(v: Vec4) -> [u32; 4] {
    std::array::from_fn(|lane| v[lane].to_bits())
}
fn andps(dest: Vec4, source: Vec4) -> Vec4 {
    let (d, s) = (lane_bits(dest), lane_bits(source));
    from_lane_bits(std::array::from_fn(|lane| d[lane] & s[lane]))
}
fn cmpleps(dest: Vec4, source: Vec4) -> Vec4 {
    from_lane_bits(std::array::from_fn(|lane| {
        if dest[lane] <= source[lane] {
            u32::MAX
        } else {
            0
        }
    }))
}
fn cvtdq2ps(v: [u32; 4]) -> Vec4 {
    v.map(|lane| lane as i32 as f32)
}
fn fcom_status(st0: f64, operand: f64) -> u8 {
    match st0.partial_cmp(&operand) {
        Some(std::cmp::Ordering::Greater) => 0x00,
        Some(std::cmp::Ordering::Less) => 0x01,
        Some(std::cmp::Ordering::Equal) => 0x40,
        None => 0x45,
    }
}
fn maxps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| {
        if dest[lane] > source[lane] {
            dest[lane]
        } else {
            source[lane]
        }
    })
}
fn minps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| {
        if dest[lane] < source[lane] {
            dest[lane]
        } else {
            source[lane]
        }
    })
}
fn orps(dest: Vec4, source: Vec4) -> Vec4 {
    let (d, s) = (lane_bits(dest), lane_bits(source));
    from_lane_bits(std::array::from_fn(|lane| d[lane] | s[lane]))
}
fn pslld(v: [u32; 4], count: u32) -> [u32; 4] {
    v.map(|lane| lane.checked_shl(count).unwrap_or(0))
}
fn psrld(v: [u32; 4], count: u32) -> [u32; 4] {
    v.map(|lane| lane.checked_shr(count).unwrap_or(0))
}
fn punpckhwd(dest: [u32; 4], source: [u32; 4]) -> [u32; 4] {
    let word = |v: [u32; 4], index: usize| (v[index / 2] >> (16 * (index % 2))) & 0xffff;
    std::array::from_fn(|lane| word(dest, lane + 4) | (word(source, lane + 4) << 16))
}
fn punpcklwd(dest: [u32; 4], source: [u32; 4]) -> [u32; 4] {
    let word = |v: [u32; 4], index: usize| (v[index / 2] >> (16 * (index % 2))) & 0xffff;
    std::array::from_fn(|lane| word(dest, lane) | (word(source, lane) << 16))
}
fn rcpps(v: Vec4) -> Vec4 {
    v.map(engine_core::estimate::rcp)
}
// Typed from 00d986c0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn the_loop_walk_finds_what_the_recursive_walk_finds(
    e: &mut Engine,
    a0: u32,
    node: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    a5: u32,
    a6: u32,
    a7: f32,
    a8: f32,
    a9: f32,
    a10: u32,
) {
    visit_the_loop_walk_finds_what_the_recursive_walk_finds(
        e, a0, node, a2, a3, a4, a5, a6, a7, a8, a9, a10,
    )
}

#[allow(clippy::too_many_arguments)] // The recursive step carries the same inputs.
#[allow(clippy::only_used_in_recursion)] // Forward the original argument to child nodes.
fn visit_the_loop_walk_finds_what_the_recursive_walk_finds(
    e: &mut Engine,
    a0: u32,
    node: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    a5: u32,
    a6: u32,
    a7: f32,
    a8: f32,
    a9: f32,
    a10: u32,
) {
    let mut node = node;
    let zero: Vec4 = [0.0; 4];
    // The frame's byte result buffer (`+0x17` in the exe's stack frame).
    e.with_stack(0x20, |e, frame| {
        let frame = frame.addr();
        let mut header = e.mem.u32(node);
        let mut field = e.mem.u32(node.wrapping_add(4));
        // `~(header >> 31)` is non-zero for a leaf.
        if (header as i32) >= 0 {
            leaf(e, frame, header, field, [a2, a3, a4, a5, a6], [a7, a8], a10);
            return;
        }
        let range = e.mem.f64(SIXTEEN_BIT_RANGE);
        let margin = e.mem.f64(MARGIN);
        loop {
            let first_child = node.wrapping_add(header & 0x7fff_fffc);
            let second_child = first_child.wrapping_add(8);
            let low = f64::from(field & 0xffff);
            let high = f64::from(field >> 16);
            let axis = header & 3;
            let direction = load_lanes(e, a6);
            let mask = e.mem.u32(AXIS_MASKS + 4 * axis);
            let zero_lanes = movmskps(cmpeqps(zero, direction)) & mask;
            let low_plane = store_float(rounded(rounded(rounded(low /  range) *  operand(e, a3, axis)) +
                operand(e, a4, axis)));
            let high_plane = store_float(rounded(rounded(rounded(high /  range) *  load_float(e, a3 + 4 * axis)) +
                load_float(e, a4 + 4 * axis)));
            if zero_lanes == mask {
                // The ray does not move along the axis.
                let origin = load_float(e, a5 + 4 * axis);
                let high_with_margin = rounded(x87_load32(high_plane) +  margin);
                let visit_first = fcom_status(high_with_margin, origin) & 1 == 0;
                let origin_again = load_float(e, a5 + 4 * axis);
                let low_without_margin = rounded(x87_load32(low_plane) -  margin);
                let visit_second = fcom_status(origin_again, low_without_margin) & 1 == 0;
                if visit_first {
                    visit_the_loop_walk_finds_what_the_recursive_walk_finds(
                        e,
                        a0,
                        first_child,
                        a2,
                        a3,
                        a4,
                        a5,
                        a6,
                        quiet_float(a7.to_bits()),
                        quiet_float(a8.to_bits()),
                        quiet_float(a9.to_bits()),
                        a10,
                    );
                }
                if !visit_second {
                    return;
                }
                node = second_child;
            } else {
                // The ray moves along the axis: the plane distances along the ray.
                let positive = cmpltps(zero, direction);
                let t_low = store_float(rounded(rounded(x87_load32(low_plane) -  operand(e, a5, axis)) /
                    operand(e, a6, axis)));
                let t_high = store_float(rounded(rounded(x87_load32(high_plane) -  operand(e, a5, axis)) /
                    operand(e, a6, axis)));
                let along = movmskps(positive) & mask;
                // The child to visit first, the one to visit second and their distances.
                let (first, second, mut t_first, t_second) = if along == mask {
                    (first_child, second_child, t_low, t_high)
                } else {
                    (second_child, first_child, t_high, t_low)
                };
                let length = e.vcall(a10, 0xc, &args![]).f64();
                let scaled = store_float(rounded(length *  x87_m32(a9.to_bits())));
                let scaled_loaded = x87_load32(scaled);
                let end_loaded = x87_load32(a8.to_bits());
                // `FCOM`: the interval end `a8` is kept unless it is above the scaled length.
                let clamped = if fcom_status(end_loaded, scaled_loaded) & 0x41 == 0 {
                    store_float(scaled_loaded)
                } else {
                    store_float(end_loaded)
                };
                let second_t_loaded = x87_load32(t_second);
                let start_loaded = x87_load32(a7.to_bits());
                if fcom_status(start_loaded, second_t_loaded) & 0x41 == 0 {
                    // The interval starts beyond the first range: only the second child.
                    node = second;
                } else if !matches!(
                    fcom_status(x87_load32(clamped), x87_load32(t_first)) & 5,
                    0 | 5
                ) {
                    // The interval ends inside the first range: only the first child.
                    node = first;
                } else {
                    // Both children: the first by recursion, then the second.
                    e.vcall(a10, 8, &args![frame + 0x17]);
                    let entry = e
                        .call(
                            FLOAT_MAX,
                            &args![quiet_float(t_first), quiet_float(a7.to_bits())],
                        )
                        .f64();
                    t_first = store_float(entry);
                    let exit = f64::from(typed_call!(FAMILY,0x00c9_e0f0, crate::havok::sdk::support_90_min_returns_a_only_when_b_is_greater::min_returns_a_only_when_b_is_greater(e, quiet_float(a8.to_bits()), quiet_float(t_second))));
                    visit_the_loop_walk_finds_what_the_recursive_walk_finds(
                        e,
                        a0,
                        first,
                        a2,
                        a3,
                        a4,
                        a5,
                        a6,
                        quiet_float(a7.to_bits()),
                        stored_float(exit),
                        quiet_float(a9.to_bits()),
                        a10,
                    );
                    let length = e.vcall(a10, 0xc, &args![]).f64();
                    let scaled = store_float(rounded(length *  x87_m32(a9.to_bits())));
                    let limit = f64::from(typed_call!(FAMILY,0x00c9_e0f0, crate::havok::sdk::support_90_min_returns_a_only_when_b_is_greater::min_returns_a_only_when_b_is_greater(e, quiet_float(scaled), quiet_float(a8.to_bits()))));
                    let entry_loaded = x87_load32(t_first);
                    if !matches!(fcom_status(entry_loaded, limit) & 5, 0 | 5) {
                        visit_the_loop_walk_finds_what_the_recursive_walk_finds(
                            e,
                            a0,
                            second,
                            a2,
                            a3,
                            a4,
                            a5,
                            a6,
                            stored_float(entry_loaded),
                            quiet_float(a8.to_bits()),
                            quiet_float(a9.to_bits()),
                            a10,
                        );
                    }
                    return;
                }
            }
            header = e.mem.u32(node);
            field = e.mem.u32(node.wrapping_add(4));
            if (header as i32) >= 0 {
                leaf(e, frame, header, field, [a2, a3, a4, a5, a6], [a7, a8], a10);
                return;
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
