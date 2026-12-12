use engine_core::prelude::*;
const ONES: u32 = 0x010e_c7f0;
fn add_lanes(a: Lanes, b: Lanes) -> Lanes {
    engine_core::sse::addps(a, b)
}
fn dot3(a: Lanes, b: Lanes) -> f32 {
    sum3(mul(a, b))
}
fn load(e: &Engine, at: u32) -> Lanes {
    std::array::from_fn(|lane| {
        e.mem
            .f32(at.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")))
    })
}
fn mul(a: Lanes, b: Lanes) -> Lanes {
    engine_core::sse::mulps(a, b)
}
fn splat(value: f32) -> Lanes {
    [value; 4]
}
fn sub(a: Lanes, b: Lanes) -> Lanes {
    engine_core::sse::subps(a, b)
}
fn sum3(v: Lanes) -> f32 {
    engine_core::sse::add(v[2], engine_core::sse::add(v[1], v[0]))
}
type Lanes = [f32; 4];
// Typed from 00ddd0b0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn run_clip(
    e: &mut Engine,
    result: Ptr,
    a: Ptr,
    b: Ptr,
    count: i32,
    planes: Ptr,
    out_a: Ptr,
    out_b: Ptr,
) -> Ptr {
    let mut start = load(e, a.addr());
    let mut end = load(e, b.addr());
    if count > 0 {
        let ones = load(e, ONES);
        for index in 0..count {
            let plane = load(e, planes.addr().wrapping_add(16 * index as u32));
            let w = x87_quiet(plane[3]);
            let start_distance =
                crate::native::to_float((w as f64) + (x87_quiet(dot3(plane, start)) as f64));
            let end_distance =
                crate::native::to_float((w as f64) + (x87_quiet(dot3(end, plane)) as f64));
            // C0 of FCOM: below zero or unordered.
            let start_below = !(start_distance)
                .partial_cmp(&(0.0))
                .is_some_and(|order| order.is_ge());
            if !start_below {
                let end_below = !(end_distance)
                    .partial_cmp(&(0.0))
                    .is_some_and(|order| order.is_ge());
                if !end_below {
                    e.mem.set_u8(result.addr(), 0);
                    return result;
                }
            }
            let product = (end_distance as f64) * (start_distance as f64);
            if !(product)
                .partial_cmp(&(0.0))
                .is_some_and(|order| order.is_lt())
            {
                continue;
            }
            let t = crate::native::to_float(
                (start_distance as f64) / ((start_distance as f64) - (end_distance as f64)),
            );
            let t = splat(t);
            let point = add_lanes(mul(sub(ones, t), start), mul(t, end));
            if !(start_distance)
                .partial_cmp(&(0.0))
                .is_some_and(|order| order.is_gt())
            {
                end = point;
            } else {
                start = point;
            }
        }
    }
    let original = load(e, a.addr());
    let direction = sub(load(e, b.addr()), original);
    let length_squared = sum3(mul(direction, direction));
    let start_numerator = sum3(mul(sub(start, original), direction));
    let end_numerator = sum3(mul(sub(end, original), direction));
    e.mem.set_u8(result.addr(), 1);
    let start_parameter = crate::native::to_float(
        (x87_quiet(start_numerator) as f64) / (x87_quiet(length_squared) as f64),
    );
    e.mem.set_f32(out_a.addr(), start_parameter);
    let end_parameter = crate::native::to_float(
        (x87_quiet(end_numerator) as f64) / (x87_quiet(length_squared) as f64),
    );
    e.mem.set_f32(out_b.addr(), end_parameter);
    result
}
