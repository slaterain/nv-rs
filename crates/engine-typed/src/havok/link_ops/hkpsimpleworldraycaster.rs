use super::{load_vec, shufps, store_vec, zip_with};
use engine_core::prelude::*;
type Vec4 = [f32; 4];
fn inverse_transform_point(e: &Engine, transform: u32, point: Vec4) -> Vec4 {
    let (columns, translation) = transform_parts(e, transform);
    let relative = zip_with(point, translation, |point, translation| point - translation);
    let [column_0, column_1, column_2] = columns;
    let low = unpcklps(column_0, column_1);
    let high = unpckhps(column_0, column_1);
    let x_row = movlhps(low, column_2);
    let y_row = shufps(movhlps(x_row, low), column_2, 0xd4);
    let z_row = shufps(high, column_2, 0xe4);
    let scale = |row: Vec4, lane: u8| {
        let factor = shufps(relative, relative, lane * 0x55)[0];
        row.map(|value| factor * value)
    };
    let y_terms = scale(y_row, 1);
    let x_terms = scale(x_row, 0);
    let z_terms = scale(z_row, 2);
    let partial = zip_with(y_terms, x_terms, |y, x| y + x);
    zip_with(partial, z_terms, |partial, z| partial + z)
}
fn rotate_vector(e: &Engine, transform: u32, vector: Vec4) -> Vec4 {
    let (columns, _) = transform_parts(e, transform);
    let term = |column: Vec4, lane: usize| column.map(|value| vector[lane] * value);
    let partial = zip_with(term(columns[0], 0), term(columns[1], 1), |x, y| x + y);
    zip_with(partial, term(columns[2], 2), |partial, z| partial + z)
}
fn transform_parts(e: &Engine, transform: u32) -> ([Vec4; 3], Vec4) {
    (
        [
            load_vec(e, transform),
            load_vec(e, transform + 0x10),
            load_vec(e, transform + 0x20),
        ],
        load_vec(e, transform + 0x30),
    )
}

fn movhlps(a: Vec4, b: Vec4) -> Vec4 {
    [b[2], b[3], a[2], a[3]]
}
fn movlhps(a: Vec4, b: Vec4) -> Vec4 {
    [a[0], a[1], b[0], b[1]]
}

fn unpckhps(a: Vec4, b: Vec4) -> Vec4 {
    [a[2], b[2], a[3], b[3]]
}
fn unpcklps(a: Vec4, b: Vec4) -> Vec4 {
    [a[0], b[0], a[1], b[1]]
}

// Typed from 00cfa890
pub fn hkp_simple_world_ray_caster_add_broad_phase_handle(
    e: &mut Engine,
    this: Ptr,
    handle: Ptr,
    index: u32,
) -> f32 {
    let base = this.addr();
    let offset = i32::from(e.mem.i8(handle.addr() + 5));
    let collidable = handle.addr().wrapping_add(offset as u32);
    let shape = e.mem.u32(collidable);
    if shape != 0 {
        e.with_stack(4, |e, flag| {
            let ray_offset = index.wrapping_mul(0x30);
            let ray_filter = e.mem.u32(base + 8);
            let ray = e.mem.u32(base + 4).wrapping_add(ray_offset);
            let answer = e.vcall(ray_filter, 4, &args![flag, ray, collidable]).u32();
            if e.mem.u8(answer) == 0 {
                return;
            }
            let transform = e.mem.u32(collidable + 8);
            let ray = e.mem.u32(base + 4).wrapping_add(ray_offset);
            for (end, target) in [(0u32, 0x10u32), (0x10, 0x20)] {
                let local = inverse_transform_point(e, transform, load_vec(e, ray + end));
                store_vec(e, base + target, local);
            }
            let filter_info = e.mem.u32(ray + 0x24);
            e.mem.set_u32(base + 0x30, filter_info);
            let output = e.mem.u32(base + 0xc);
            e.vcall(shape, 0x20, &args![flag, base + 0x10, output]);
            if e.mem.u8(flag.addr()) != 0 {
                let output = e.mem.u32(base + 0xc);
                e.mem.set_u32(output + 0x50, collidable);
                let output = e.mem.u32(base + 0xc);
                let normal = load_vec(e, output);
                let rotated = rotate_vector(e, transform, normal);
                store_vec(e, output, rotated);
            }
        });
    }
    let output = e.mem.u32(base + 0xc);
    x87_quiet(e.mem.f32(output + 0x10))
}
