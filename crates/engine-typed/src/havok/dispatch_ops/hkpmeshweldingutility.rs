use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ANGLE_BASE: u32 = 0x0101_ff40;
const ANGLE_STEP: u32 = 0x010c_d5a8;
const VERTEX_TOLERANCE: u32 = 0x0101_7d00;
fn close3(a: Lanes, b: Lanes, tolerance: f32) -> bool {
    (0..3).all(|lane| (a[lane] - b[lane]).abs() <= tolerance)
}
fn load(e: &Engine, at: u32) -> Lanes {
    std::array::from_fn(|lane| {
        e.mem
            .f32(at.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")))
    })
}
type Lanes = [f32; 4];
const PERPENDICULAR_LIMIT: u32 = 0x0103_c7c8;
fn dot3(a: Lanes, b: Lanes) -> f32 {
    sum3(mul(a, b))
}
fn mul(a: Lanes, b: Lanes) -> Lanes {
    engine_core::sse::mulps(a, b)
}
fn sum3(v: Lanes) -> f32 {
    engine_core::sse::add(v[2], engine_core::sse::add(v[1], v[0]))
}
const ATAN2_APPROXIMATION: u32 = 0x00cb_ff80;
const ARRAY_INSERT: u32 = 0x00dd_ecd0;
// Typed from 00ddce10
pub fn the_angle_quantizer_finds_the_first_index_not_below_the_value(
    e: &mut Engine,
    value: f32,
) -> u32 {
    let step = e.global::<f64>(ANGLE_STEP);
    let base = e.global::<f64>(ANGLE_BASE);
    let value = x87_quiet(value);
    let mut index: i32 = 0;
    let candidate = loop {
        let candidate = crate::native::to_float((index as f64) * step - base);
        // FCOM sets C0 for "below" and for "unordered".
        if candidate >= value {
            break candidate;
        }
        index += 1;
        if index >= 0x1f {
            return 0x1f;
        }
    };
    if value.is_nan() || value <= 0.0 || candidate == value {
        index as u32
    } else {
        (index - 1) as u32
    }
}

// Typed from 00ddced0
pub fn same_triangle_compares_the_three_vertices_within_a_tolerance(
    e: &mut Engine,
    result: Ptr,
    a: Ptr,
    b: Ptr,
) -> Ptr {
    let tolerance = e.global::<f32>(VERTEX_TOLERANCE);
    let same = [0x20, 0x30, 0x40].into_iter().all(|offset| {
        close3(
            load(e, a.addr() + offset),
            load(e, b.addr() + offset),
            tolerance,
        )
    });
    e.mem.set_u8(result.addr(), u8::from(same));
    result
}

// Typed from 00ddd040
pub fn nearly_perpendicular_is_an_absolute_dot_below_the_limit(
    e: &mut Engine,
    result: Ptr,
    a: Ptr,
    b: Ptr,
) -> Ptr {
    let dot = dot3(load(e, a.addr()), load(e, b.addr()));
    let limit = e.global::<f64>(PERPENDICULAR_LIMIT);
    let perpendicular = (x87_quiet(dot).abs() as f64) < limit;
    e.mem.set_u8(result.addr(), u8::from(perpendicular));
    result
}

// Typed from 00ddd5a0
pub fn the_angle_helper_passes_the_two_dot_products_to_the_atan2_approximation(
    e: &mut Engine,
    x: Ptr,
    y: Ptr,
    z: Ptr,
) -> f32 {
    let z = load(e, z.addr());
    let along_y = dot3(load(e, y.addr()), z);
    let along_x = dot3(load(e, x.addr()), z);
    e.call(
        ATAN2_APPROXIMATION,
        &args![x87_quiet(along_y), x87_quiet(along_x)],
    )
    .f32()
}

// Typed from 00ddecf0
pub fn insertion_index_is_one_past_the_first_smaller_first_float(
    e: &mut Engine,
    this: Ptr,
    a: f32,
    b: f32,
    c: f32,
) {
    let me = this.addr();
    let size = e.mem.u32(me + 8) as i32;
    let a = x87_quiet(a);
    let mut index = size;
    if size > 0 {
        let mut at = e.mem.u32(me + 4);
        for position in 0..size {
            if x87_quiet(e.mem.f32(at)) < a {
                index = position + 1;
                break;
            }
            at = at.wrapping_add(0xc);
        }
    }
    e.with_stack(0xc, |e, record| {
        e.mem.set_f32(record.addr(), a);
        e.mem.set_f32(record.addr() + 4, x87_quiet(b));
        e.mem.set_f32(record.addr() + 8, x87_quiet(c));
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        e.call(
            ARRAY_INSERT,
            &args![me + 4, allocator, index as u32, record],
        );
    });
}
