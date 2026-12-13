use super::layouts::{HkArrayBase, HkpLinearParametricCurve};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
const JUST_BEFORE: u32 = 0x0106_682c;
const JUST_PAST: u32 = 0x0101_3ea4;
const QUARTER: u32 = 0x0101_622c;
const QUARTER_DOUBLE: u32 = 0x0102_90b0;
fn count(e: &Engine, this: Ptr<HkpLinearParametricCurve>) -> i32 {
    e.mem.i32(this.addr() + 0x24)
}
fn float_to_int(e: &mut Engine, value: f32) -> i32 {
    e.call(FLOAT_TO_INT, &args![x87_quiet(value)]).i32()
}
fn inverse_length(e: &Engine, sum: f32) -> f32 {
    let zero: f32 = e.global(ZERO);
    let three: f32 = e.global(THREE);
    let half: f32 = e.global(HALF);
    let estimate = rsqrt_estimate(sum);
    let step = three - (sum * estimate) * estimate;
    let value = (half * estimate) * step;
    if sum == zero {
        0.0
    } else {
        value
    }
}
fn lerp(e: &Engine, from: Lanes, to: Lanes, t: f32) -> Lanes {
    let ones = load(e, ONES);
    add_lanes(mul(sub(ones, splat(t)), from), mul(to, splat(t)))
}
fn load(e: &Engine, addr: u32) -> Lanes {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")))
    })
}
fn mul(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|lane| a[lane] * b[lane])
}
fn point(e: &Engine, this: Ptr<HkpLinearParametricCurve>, index: i32) -> Lanes {
    load(e, point_address(e, this, index))
}
fn splat(value: f32) -> Lanes {
    [value; 4]
}
fn store(e: &mut Engine, addr: u32, v: Lanes) {
    for (lane, value) in v.iter().enumerate() {
        e.mem.set_f32(
            addr.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")),
            *value,
        );
    }
}
fn sub(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|lane| a[lane] - b[lane])
}
fn sum_xyz(v: Lanes) -> f32 {
    v[2] + (v[1] + v[0])
}
const FLOAT_TO_INT: u32 = 0x00cb_fef0;
const HALF: u32 = 0x0101_6248;
type Lanes = [f32; 4];
const ONES: u32 = 0x010e_c7f0;
const THREE: u32 = 0x0101_7718;
const ZERO: u32 = 0x0101_1d78;
fn add_lanes(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|lane| a[lane] + b[lane])
}
fn point_address(e: &Engine, this: Ptr<HkpLinearParametricCurve>, index: i32) -> u32 {
    e.mem
        .u32(this.addr() + 0x20)
        .wrapping_add((index as u32).wrapping_shl(4))
}
const BINORMAL_WEIGHTS: u32 = 0x0126_8380;
const PARALLEL_LIMIT: u32 = 0x010d_5378;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const CURVE_SIZE: u32 = 0x40;
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00e474e0
pub fn hkp_linear_parametric_curve_get_nearest_point(
    e: &mut Engine,
    this: Ptr<HkpLinearParametricCurve>,
    parameter: f32,
    query: Ptr,
    result: Ptr,
) -> f32 {
    let parameter = if parameter < 0.0 { 0.0 } else { parameter };
    let mut i = float_to_int(e, parameter);
    let total = count(e, this);
    let mut j = i.wrapping_add(1);
    if j >= total {
        j = total.wrapping_sub(1);
        i = j.wrapping_sub(1);
    }
    let q = load(e, query.addr());
    let mut fraction;
    loop {
        let from = point(e, this, i);
        let to = point(e, this, j);
        let d = sub(to, from);
        let along = sum_xyz(mul(sub(q, from), d));
        let length_squared = sum_xyz(mul(d, d));
        fraction = crate::native::to_float((along as f64) / (length_squared as f64));
        if fraction < 0.0 {
            if i == 0 {
                break;
            }
            i = i.wrapping_sub(1);
            j = j.wrapping_sub(1);
            continue;
        }
        let r = sub(q, to);
        let past = sum_xyz(mul(r, d));
        if past <= 0.0 || j.wrapping_add(1) >= total {
            break;
        }
        let after = point(e, this, j.wrapping_add(1));
        let d_next = sub(after, to);
        let along_next = sum_xyz(mul(d_next, r));
        if 0.0 < along_next {
            i = i.wrapping_add(1);
            j = j.wrapping_add(1);
            continue;
        }
        // The point is past the vertex but behind the next segment: take the segment it lies
        // more along.
        let inverse = inverse_length(e, sum_xyz(mul(d, d)));
        let inverse_next = inverse_length(e, sum_xyz(mul(d_next, d_next)));
        let a = sum_xyz(mul(mul(splat(inverse), d), r));
        let b = sum_xyz(mul(mul(splat(inverse_next), d_next), r));
        if a < -b {
            fraction = e.global(JUST_BEFORE);
        } else {
            fraction = e.global(JUST_PAST);
            i = i.wrapping_add(1);
            j = j.wrapping_add(1);
        }
        break;
    }
    let value = crate::native::to_float((i as f64) + (fraction as f64));
    let from = point(e, this, i);
    let to = point(e, this, j);
    let nearest = lerp(e, from, to, fraction);
    store(e, result.addr(), nearest);
    if e.get(this, HkpLinearParametricCurve::m_closedLoop) == 0 {
        return value;
    }
    let last = total.wrapping_sub(1) as f32 as f64;
    let quarter: f32 = e.global(QUARTER);
    let wrapped = if value < quarter {
        Some(last - (1.0 - value as f64))
    } else {
        let limit: f64 = e.global(QUARTER_DOUBLE);
        if last - limit < value as f64 {
            Some(1.0 - (last - value as f64))
        } else {
            None
        }
    };
    match wrapped {
        Some(wrapped) => e
            .vcall(
                this.addr(),
                0x10,
                &args![crate::native::to_float(wrapped), query, result],
            )
            .f32(),
        None => value,
    }
}

// Typed from 00e47c30
pub fn hkp_linear_parametric_curve_get_length_from_start(
    e: &mut Engine,
    this: Ptr<HkpLinearParametricCurve>,
    parameter: f32,
) -> f32 {
    let mut index = float_to_int(e, parameter);
    let last = count(e, this).wrapping_sub(1);
    let distances = e.mem.u32(this.addr() + 0x2c);
    let distance = |e: &Engine, index: i32| {
        e.mem
            .f32(distances.wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())) << 2))
    };

    let segment = if index >= last {
        index = last;
        crate::native::to_float(
            (distance(e, index) as f64) - (distance(e, index.wrapping_sub(1)) as f64),
        )
    } else {
        if index < 0 {
            index = 0;
        }
        crate::native::to_float(
            (distance(e, index.wrapping_add(1)) as f64) - (distance(e, index) as f64),
        )
    };
    crate::native::to_float(
        (((parameter as f64) - (index as f64)) * segment as f64) + distance(e, index) as f64,
    )
}

// Typed from 00e47cb0
pub fn hkp_linear_parametric_curve_get_binormal(
    e: &mut Engine,
    this: Ptr<HkpLinearParametricCurve>,
    parameter: f32,
    result: Ptr,
) {
    e.with_stack(0x10, |e, tangent_ptr| {
        e.vcall(this.addr(), 0x14, &args![x87_quiet(parameter), tangent_ptr]);
        let tangent = load(e, tangent_ptr.addr());
        let weights = load(e, BINORMAL_WEIGHTS);
        let dot = sum_xyz(mul(weights, tangent));
        let limit: f64 = e.global(PARALLEL_LIMIT);
        let parallel = !(dot as f64)
            .partial_cmp(&(limit))
            .is_some_and(|order| order.is_lt());
        if !parallel {
            let direction = load(e, this.addr() + 0x10);
            let first = mul(
                [direction[1], direction[2], direction[0], direction[3]],
                [tangent[2], tangent[0], tangent[1], tangent[3]],
            );
            let second = mul(
                [direction[2], direction[0], direction[1], direction[3]],
                [tangent[1], tangent[2], tangent[0], tangent[3]],
            );
            store(e, result.addr(), sub(second, first));
        } else {
            let magnitude = |v: f32| f32::from_bits(x87_quiet_bits(v.to_bits()) & 0x7fff_ffff);
            let a0 = magnitude(tangent[0]);
            let a1 = magnitude(tangent[1]);
            let a2 = magnitude(tangent[2]);
            // `larger` is the index of the larger of the first two (ties and NaN: 1).
            let (larger, smaller, smallest_of_two) = if a0 > a1 {
                (0usize, 1usize, a1)
            } else {
                (1usize, 0usize, a0)
            };
            let other = if smallest_of_two > a2 { smaller } else { 2 };
            store(e, result.addr(), [0.0; 4]);
            let kept = x87_quiet(tangent[other]);
            e.mem.set_f32(
                result.addr() + 4 * u32::try_from(larger).expect("index fits in a game word"),
                kept,
            );
            let negated = f32::from_bits(x87_quiet_bits(tangent[larger].to_bits()) ^ 0x8000_0000);
            e.mem.set_f32(
                result.addr() + 4 * u32::try_from(other).expect("index fits in a game word"),
                negated,
            );
        }
        let v = load(e, result.addr());
        let inverse = inverse_length(e, sum_xyz(mul(v, v)));
        store(e, result.addr(), mul(splat(inverse), v));
    });
}

// Typed from 00e48090
pub fn hkp_linear_parametric_curve_clone(
    e: &mut Engine,
    this: Ptr<HkpLinearParametricCurve>,
) -> Ptr<HkpLinearParametricCurve> {
    let heap = allocator(e);
    let block = e.vcall(heap, 4, &args![CURVE_SIZE]).u32();
    e.mem.set_u16(
        block + 4,
        u16::from_le_bytes([CURVE_SIZE.to_le_bytes()[0], CURVE_SIZE.to_le_bytes()[1]]),
    );
    let copy = e
        .call(0x00e4_8030, &args![block])
        .ptr::<HkpLinearParametricCurve>();
    let mut remaining = count(e, this);
    let mut offset = 0u32;
    while remaining > 0 {
        let source = e.mem.u32(this.addr() + 0x20).wrapping_add(offset);
        e.call(0x00e4_7e80, &args![copy, source]).u32();
        offset = offset.wrapping_add(0x10);
        remaining -= 1;
    }
    let closed = e.get(this, HkpLinearParametricCurve::m_closedLoop);
    e.set(copy, HkpLinearParametricCurve::m_closedLoop, closed);
    let zero: f32 = e.global(ZERO);
    let direction = load(e, this.addr() + 0x10);
    store(
        e,
        copy.addr() + 0x10,
        [
            direction[0],
            x87_quiet(direction[1]),
            x87_quiet(direction[2]),
            zero,
        ],
    );
    let heap = allocator(e);
    let distances = copy.at(HkpLinearParametricCurve::m_distance);
    let wanted = e.mem.i32(this.addr() + 0x30);
    let flags = e.get(distances, HkArrayBase::m_capacityAndFlags);
    let capacity = flags & CAPACITY_MASK;
    if (capacity as i32) < wanted {
        if (flags as i32) >= 0 {
            let data = e.get(distances, HkArrayBase::m_data);
            e.vcall(heap, 0x10, &args![data, capacity << 2]);
        }
        let bytes = (wanted as u32) << 2;
        e.with_stack(4, |e, size| {
            e.mem.set_u32(size.addr(), bytes);
            let block = e.vcall(heap, 0xc, &args![size]).u32();
            e.set(distances, HkArrayBase::m_data, Ptr::new(block));
            let got = e.mem.i32(size.addr());
            let capacity = (got.wrapping_add((got >> 31) & 3)) >> 2;
            e.set(distances, HkArrayBase::m_capacityAndFlags, capacity as u32);
        });
    }
    let size = e.mem.i32(this.addr() + 0x30);
    let destination = e.get(distances, HkArrayBase::m_data).addr();
    e.set(distances, HkArrayBase::m_size, size);
    let source = e.mem.u32(this.addr() + 0x2c);
    let mut index = 0u32;
    while (index as i32) < size {
        let value = e.mem.f32(source.wrapping_add(index << 2));
        e.mem
            .set_f32(destination.wrapping_add(index << 2), x87_quiet(value));
        index += 1;
    }
    let smoothing = e.get(this, HkpLinearParametricCurve::m_smoothingFactor);
    e.set(
        copy,
        HkpLinearParametricCurve::m_smoothingFactor,
        x87_quiet(smoothing),
    );
    copy
}
