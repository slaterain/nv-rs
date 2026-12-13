use super::layouts::{HkArrayBase, HkpLinearParametricCurve};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn count(e: &Engine, this: Ptr<HkpLinearParametricCurve>) -> i32 {
    e.mem.i32(this.addr() + 0x24)
}
fn float_to_int(e: &mut Engine, value: f32) -> i32 {
    e.call(FLOAT_TO_INT, &args![x87_quiet(value)]).i32()
}
fn lerp(e: &Engine, from: Lanes, to: Lanes, t: f32) -> Lanes {
    let ones = load(e, ONES);
    add_lanes(mul(sub(ones, splat(t)), from), mul(to, splat(t)))
}
fn point(e: &Engine, this: Ptr<HkpLinearParametricCurve>, index: i32) -> Lanes {
    load(e, point_address(e, this, index))
}
fn store(e: &mut Engine, addr: u32, v: Lanes) {
    for (lane, value) in v.iter().enumerate() {
        e.mem.set_f32(
            addr.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")),
            *value,
        );
    }
}
const FLOAT_TO_INT: u32 = 0x00cb_fef0;
type Lanes = [f32; 4];
const ONES: u32 = 0x010e_c7f0;
fn add_lanes(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|lane| a[lane] + b[lane])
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
fn point_address(e: &Engine, this: Ptr<HkpLinearParametricCurve>, index: i32) -> u32 {
    e.mem
        .u32(this.addr() + 0x20)
        .wrapping_add((index as u32).wrapping_shl(4))
}
fn splat(value: f32) -> Lanes {
    [value; 4]
}
fn sub(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|lane| a[lane] - b[lane])
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00e47400
pub fn hkp_linear_parametric_curve_is_closed_loop(
    e: &mut Engine,
    this: Ptr<HkpLinearParametricCurve>,
    result: Ptr,
) -> Ptr {
    let closed = e.get(this, HkpLinearParametricCurve::m_closedLoop);
    e.mem.set_u8(result.addr(), closed);
    result
}

// Typed from 00e47410
pub fn hkp_linear_parametric_curve_get_start(
    _e: &mut Engine,
    _this: Ptr<HkpLinearParametricCurve>,
) -> f32 {
    0.0
}

// Typed from 00e47440
pub fn hkp_linear_parametric_curve_get_point(
    e: &mut Engine,
    this: Ptr<HkpLinearParametricCurve>,
    parameter: f32,
    result: Ptr,
) {
    let index = if parameter < 0.0 {
        0
    } else {
        float_to_int(e, parameter)
    };
    let fraction = crate::native::to_float((parameter as f64) - (index as f64));
    let next = index.wrapping_add(1);
    if next >= count(e, this) {
        let from = point(e, this, index);
        store(e, result.addr(), from);
    } else {
        let from = point(e, this, index);
        let to = point(e, this, next);
        let blended = lerp(e, from, to, fraction);
        store(e, result.addr(), blended);
    }
}

// Typed from 00e47c20
pub fn hkp_linear_parametric_curve_get_end(
    e: &mut Engine,
    this: Ptr<HkpLinearParametricCurve>,
) -> f64 {
    count(e, this).wrapping_sub(1) as f64
}

// Typed from 00e47e50
pub fn hkp_linear_parametric_curve_transform_points(
    e: &mut Engine,
    this: Ptr<HkpLinearParametricCurve>,
    transform: Ptr,
) {
    let mut remaining = count(e, this);
    let mut offset = 0u32;
    while remaining > 0 {
        let target = e.mem.u32(this.addr() + 0x20).wrapping_add(offset);
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(target),
                transform,
                Ptr::new(target)
            )
        );
        offset = offset.wrapping_add(0x10);
        remaining -= 1;
    }
}

// Typed from 00e47fa0
pub fn hkp_linear_parametric_curve_get_points_to_draw(
    e: &mut Engine,
    this: Ptr<HkpLinearParametricCurve>,
    points: Ptr<HkArrayBase>,
) {
    let allocator = allocator(e);
    let flags = e.get(points, HkArrayBase::m_capacityAndFlags);
    let capacity = flags & CAPACITY_MASK;
    if (capacity as i32) < count(e, this) {
        if (flags as i32) >= 0 {
            let data = e.get(points, HkArrayBase::m_data);
            e.vcall(allocator, 0x10, &args![data, capacity << 4]);
        }
        let bytes = (count(e, this) as u32) << 4;
        e.with_stack(4, |e, size| {
            e.mem.set_u32(size.addr(), bytes);
            let block = e.vcall(allocator, 0xc, &args![size]).u32();
            e.set(points, HkArrayBase::m_data, Ptr::new(block));
            let got = e.mem.i32(size.addr());
            let capacity = (got.wrapping_add((got >> 31) & 0xf)) >> 4;
            e.set(points, HkArrayBase::m_capacityAndFlags, capacity as u32);
        });
    }
    let total = count(e, this);
    let destination = e.get(points, HkArrayBase::m_data).addr();
    e.set(points, HkArrayBase::m_size, total);
    let source = e.mem.u32(this.addr() + 0x20);
    let mut index = 0u32;
    while (index as i32) < total {
        let lanes = load(e, source.wrapping_add(index << 4));
        store(e, destination.wrapping_add(index << 4), lanes);
        index += 1;
    }
}
