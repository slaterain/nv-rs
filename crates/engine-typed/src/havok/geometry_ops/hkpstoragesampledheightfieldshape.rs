use super::{load_vec, store_vec, sum3, zip_with};
use engine_core::prelude::*;
use engine_core::x87::rsqrt_estimate;
const CELL_BIAS: u32 = 0x011b_1bd0;
const LARGE_F32: u32 = 0x0104_da48;
const ONE_F32: u32 = 0x0101_2068;
fn sample_cell(
    e: &mut Engine,
    field: u32,
    column: u32,
    row: u32,
    fx: f32,
    fz: f32,
    flip: bool,
) -> CellSample {
    if flip {
        let h00 = height_at(e, field, column, row);
        let h11 = height_at(e, field, column.wrapping_add(1), row.wrapping_add(1));
        let (slope_column, slope_row) = if fz < fx {
            let h10 = height_at(e, field, column.wrapping_add(1), row);
            (
                crate::native::to_float(wide(h10) - wide(h00)),
                crate::native::to_float(wide(h11) - wide(h10)),
            )
        } else {
            let h01 = height_at(e, field, column, row.wrapping_add(1));
            (
                crate::native::to_float(wide(h11) - wide(h01)),
                crate::native::to_float(wide(h01) - wide(h00)),
            )
        };
        let height = crate::native::to_float(
            (wide(h00) + wide(slope_row) * wide(fz)) + wide(slope_column) * wide(fx),
        );
        CellSample {
            slope_column,
            slope_row,
            height,
            corner_column: column,
            corner_height: h00,
        }
    } else {
        let h10 = height_at(e, field, column.wrapping_add(1), row);
        let h01 = height_at(e, field, column, row.wrapping_add(1));
        let limit = e.mem.f64(ONE_F64);
        let (slope_column, slope_row, height) = if wide(fz) + wide(fx) > limit {
            let h11 = height_at(e, field, column.wrapping_add(1), row.wrapping_add(1));
            let slope_column = crate::native::to_float(wide(h11) - wide(h01));
            let slope_row = crate::native::to_float(wide(h11) - wide(h10));
            let near = wide(h10) + wide(slope_row) * wide(fz);
            let height = crate::native::to_float((wide(fx) - limit) * wide(slope_column) + near);
            (slope_column, slope_row, height)
        } else {
            let h00 = height_at(e, field, column, row);
            let slope_column = crate::native::to_float(wide(h10) - wide(h00));
            let slope_row = crate::native::to_float(wide(h01) - wide(h00));
            let height = crate::native::to_float(
                (wide(h00) + wide(slope_row) * wide(fz)) + wide(slope_column) * wide(fx),
            );
            (slope_column, slope_row, height)
        };
        CellSample {
            slope_column,
            slope_row,
            height,
            corner_column: column.wrapping_add(1),
            corner_height: h10,
        }
    }
}
fn wide(value: f32) -> f64 {
    f64::from(value)
}
struct CellSample {
    slope_column: f32,
    slope_row: f32,

    height: f32,

    corner_column: u32,
    corner_height: f32,
}
const ONE_F64: u32 = 0x0101_2070;
fn height_at(e: &mut Engine, field: u32, column: u32, row: u32) -> f32 {
    e.vcall(field, 0x34, &args![column, row]).f32()
}
fn add_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}
fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}
fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}
fn inverse_length(e: &Engine, sum: f32) -> f32 {
    let zero: f32 = e.global(ZERO_F32);
    let three: f32 = e.global(THREE_F32);
    let half: f32 = e.global(HALF_F32);
    let estimate = rsqrt_estimate(sum);
    let step = three - (sum * estimate) * estimate;
    let value = (half * estimate) * step;
    if sum == zero {
        0.0
    } else {
        value
    }
}
const HALF_F32: u32 = 0x0101_6248;
const THREE_F32: u32 = 0x0101_7718;
const ZERO_F32: u32 = 0x0101_1d78;

type Vec4 = [f32; 4];

// Typed from 00d49850
pub fn hkp_storage_sampled_height_field_shape_collide_spheres(
    e: &mut Engine,
    this: Ptr,
    input: Ptr,
    output: Ptr,
) {
    let field = this.addr();
    let spheres = e.mem.u32(input.addr());
    let count = e.mem.u32(input.addr() + 4);
    let default = [
        e.mem.u32(ZERO_F32),
        e.mem.u32(ONE_F32),
        e.mem.u32(ZERO_F32),
        e.mem.u32(LARGE_F32),
    ];
    let mut remaining = count.wrapping_sub(1) as i32;
    let mut cursor = spheres;
    let mut out = output.addr();
    while remaining >= 0 {
        for (lane, word) in default.into_iter().enumerate() {
            e.mem.set_u32(
                out + 4 * u32::try_from(lane).expect("index fits in a game word"),
                word,
            );
        }
        let sphere = load_vec(e, cursor);
        let scale = load_vec(e, field + 0x30);
        let scaled = mul(sphere, scale);
        let shifted = mul(add_lanes(sphere, load_vec(e, field + 0x40)), scale);
        let biased = add_lanes(shifted, load_vec(e, CELL_BIAS));
        let column = (biased[0].to_bits() >> 6) & 0xffff;
        let row = (biased[2].to_bits() >> 6) & 0xffff;
        let last_column = e.mem.u32(field + 0x10).wrapping_sub(1) as i32;
        let last_row = e.mem.u32(field + 0x14).wrapping_sub(1) as i32;
        if (column as i32) < last_column && (row as i32) < last_row {
            let fx = crate::native::to_float(wide(scaled[0]) - f64::from(column));
            let fz = crate::native::to_float(wide(scaled[2]) - f64::from(row));
            let flip = e.with_stack(4, |e, byte| {
                let byte = byte.addr();
                e.vcall(field, 0x38, &args![byte]);
                e.mem.u8(byte)
            });
            let cell = sample_cell(e, field, column, row, fx, fz, flip != 0);
            e.mem.set_f32(out, -cell.slope_column);
            e.mem.set_f32(out + 8, -cell.slope_row);
            let result = load_vec(e, out);
            let direction = mul(load_vec(e, field + 0x30), result);
            let length_squared = sum3(mul(direction, direction));
            store_vec(e, out, direction);
            let normal = mul([inverse_length(e, length_squared); 4], direction);
            store_vec(e, out, normal);
            let radius = e.mem.f32(cursor + 0xc);
            let distance = if e.mem.u8(field + 0x1c) == 0 {
                let above = wide(scaled[1]) - wide(cell.height);
                crate::native::to_float(above * wide(e.mem.f32(field + 0x24)) - wide(radius))
            } else {
                let origin = [
                    cell.corner_column as f32,
                    cell.corner_height,
                    row as f32,
                    f32::from_bits(e.mem.u32(ZERO_F32)),
                ];
                let relative = mul(mul(sub(scaled, origin), load_vec(e, field + 0x20)), normal);
                crate::native::to_float(wide(sum3(relative)) - wide(radius))
            };
            e.mem.set_f32(out + 0xc, distance);
        }
        cursor = cursor.wrapping_add(0x10);
        out = out.wrapping_add(0x10);
        remaining = remaining.wrapping_sub(1);
    }
}
