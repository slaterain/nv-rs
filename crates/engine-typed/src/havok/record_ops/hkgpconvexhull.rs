use super::layouts::HkgpConvexHull;
use super::{load_vec, zip_with};
use engine_core::prelude::*;
type Vec4 = [f32; 4];
fn grid_coordinate(e: &mut Engine, limits: &GridLimits, value: f32) -> i32 {
    let quiet = x87_quiet(value);
    let m = if fld(quiet) > limits.top_double {
        x87_quiet(limits.top_float)
    } else {
        quiet
    };
    let (rounding, base) = if fld(m) < limits.bottom_double {
        (x87_quiet(limits.round_down), x87_quiet(limits.bottom_float))
    } else if fld(m) < 0.0 {
        (x87_quiet(limits.round_down), m)
    } else {
        (x87_quiet(e.mem.f32(HALF_FLOAT)), m)
    };
    let sum = fld(rounding) + fld(base);
    e.call(FTOL, &args![sum]).i32()
}
fn grid_limits(e: &Engine) -> GridLimits {
    GridLimits {
        top_double: e.global(GRID_MAX_DOUBLE),
        top_float: e.global(GRID_MAX_FLOAT),
        bottom_double: e.global(GRID_MIN_DOUBLE),
        bottom_float: e.global(GRID_MIN_FLOAT),
        round_down: e.global(GRID_ROUND_DOWN),
    }
}
fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}
fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}
const FTOL: u32 = 0x00ec_62c0;
const GRID_MAX_DOUBLE: u32 = 0x010d_3698;
const GRID_MAX_FLOAT: u32 = 0x010d_3690;
const GRID_MIN_DOUBLE: u32 = 0x010d_3688;
const GRID_MIN_FLOAT: u32 = 0x010d_3694;
const GRID_ROUND_DOWN: u32 = 0x0102_295c;
struct GridLimits {
    top_double: f64,
    top_float: f32,
    bottom_double: f64,
    bottom_float: f32,
    round_down: f32,
}
const HALF_FLOAT: u32 = 0x0101_6248;
fn fld(value: f32) -> f64 {
    f64::from(x87_quiet(value))
}

// Typed from 00d75fc0
pub fn finds_a_vertex_in_the_grid_cell(
    e: &mut Engine,
    this: Ptr<HkgpConvexHull>,
    point: Ptr,
) -> bool {
    let limits = grid_limits(e);
    let implementation = e.get(this, HkgpConvexHull::implementation).addr();
    let cell: Vec4 = std::array::from_fn(|lane| {
        f32::from_bits(
            e.mem
                .u32(point.addr() + 4 * u32::try_from(lane).expect("index fits in a game word")),
        )
    });
    let offset = load_vec(e, implementation + 0xf0);
    let scale = load_vec(e, implementation + 0x100);
    let q = mul(sub(cell, offset), scale);
    let mut integers = [0i32; 3];
    for (lane, integer) in integers.iter_mut().enumerate() {
        *integer = grid_coordinate(e, &limits, q[lane]);
    }
    let mut node = e.mem.u32(implementation + 0x24);
    while node != 0 {
        if integers[0] == e.mem.i32(node + 0x20) && integers[1] == e.mem.i32(node + 0x24) {
            return true;
        }
        node = e.mem.u32(node);
    }
    false
}
