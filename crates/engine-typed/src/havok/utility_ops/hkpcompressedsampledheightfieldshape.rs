use super::{load_vec, sum3, zip_with};
use engine_core::prelude::*;
use engine_core::x87::rsqrt_estimate;
const CELL_BIAS: u32 = 0x011b_1bd0;
const HALF: u32 = 0x0101_6248;
const LARGE: u32 = 0x0104_da48;
const ONE: u32 = 0x0101_2068;
const SLOT_DIAGONAL: u32 = 0x38;
const THREE: u32 = 0x0101_7718;
const ZERO: u32 = 0x0101_1d78;
fn cell_plane(
    e: &mut Engine,
    this: u32,
    diagonal: bool,
    (x, z): (u32, u32),
    frac: (f32, f32),
) -> Plane {
    let (fx, fz) = frac;
    let (fx64, fz64) = (f64::from(fx), f64::from(fz));
    if diagonal {
        let h00 = sample(e, this, x, z);
        let h11 = sample(e, this, x + 1, z + 1);
        let (x_slope, z_slope) = if fz < fx {
            let h10 = sample(e, this, x + 1, z);
            (
                crate::native::to_float(f64::from(h10) - f64::from(h00)),
                crate::native::to_float(f64::from(h11) - f64::from(h10)),
            )
        } else {
            let h01 = sample(e, this, x, z + 1);
            (
                crate::native::to_float(f64::from(h11) - f64::from(h01)),
                crate::native::to_float(f64::from(h01) - f64::from(h00)),
            )
        };
        let across = f64::from(h00) + f64::from(z_slope) * fz64;
        let height = crate::native::to_float(across + f64::from(x_slope) * fx64);
        return Plane {
            x_slope,
            z_slope,
            height,
            anchor: (x, h00),
        };
    }
    let h10 = sample(e, this, x + 1, z);
    let h01 = sample(e, this, x, z + 1);
    let one = e.mem.f64(ONE_DOUBLE);
    if fz64 + fx64 > one {
        let h11 = sample(e, this, x + 1, z + 1);
        let x_slope = crate::native::to_float(f64::from(h11) - f64::from(h01));
        let z_slope = crate::native::to_float(f64::from(h11) - f64::from(h10));
        let across = f64::from(h10) + f64::from(z_slope) * fz64;
        let height = crate::native::to_float(across + (fx64 - one) * f64::from(x_slope));
        Plane {
            x_slope,
            z_slope,
            height,
            anchor: (x + 1, h10),
        }
    } else {
        let h00 = sample(e, this, x, z);
        let x_slope = crate::native::to_float(f64::from(h10) - f64::from(h00));
        let z_slope = crate::native::to_float(f64::from(h01) - f64::from(h00));
        let across = f64::from(h00) + f64::from(z_slope) * fz64;
        let height = crate::native::to_float(across + f64::from(x_slope) * fx64);
        Plane {
            x_slope,
            z_slope,
            height,
            anchor: (x + 1, h10),
        }
    }
}
const ONE_DOUBLE: u32 = 0x0101_2070;
struct Plane {
    x_slope: f32,
    z_slope: f32,
    height: f32,

    anchor: (u32, f32),
}
fn sample(e: &mut Engine, this: u32, x: u32, z: u32) -> f32 {
    e.vcall(this, SLOT_HEIGHT, &args![x, z]).f32()
}
const SLOT_HEIGHT: u32 = 0x34;

type Vec4 = [f32; 4];
fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}

// Typed from 00e49530
pub fn collide_points_outside_the_grid_keep_the_default_vector(
    e: &mut Engine,
    this: Ptr,
    positions: Ptr,
    output: Ptr,
) {
    let this = this.addr();
    let mut cursor = e.mem.u32(positions.addr());
    let count = e.mem.u32(positions.addr() + 4) as i32;
    let mut out = output.addr();
    let default: Vec4 = [
        e.mem.f32(ZERO),
        e.mem.f32(ONE),
        e.mem.f32(ZERO),
        e.mem.f32(LARGE),
    ];
    e.with_stack(0x10, |e, diagonal_byte| {
        for _ in 0..count.max(0) {
            store_vec(e, out, default);
            let scale = load_vec(e, this + 0x30);
            let point = load_vec(e, cursor);
            let scaled = zip_with(point, scale, |p, s| p * s);
            let moved = zip_with(
                zip_with(point, load_vec(e, this + 0x40), |p, o| p + o),
                scale,
                |m, s| m * s,
            );
            let biased = zip_with(moved, load_vec(e, CELL_BIAS), |m, k| m + k);
            let cell_x = (biased[0].to_bits() >> 6) & 0xffff;
            let cell_z = (biased[2].to_bits() >> 6) & 0xffff;
            let in_x = (cell_x as i32) < (e.mem.u32(this + 0x10) as i32).wrapping_sub(1);
            if in_x && (cell_z as i32) < (e.mem.u32(this + 0x14) as i32).wrapping_sub(1) {
                let frac_x = crate::native::to_float(
                    f64::from(x87_quiet(scaled[0])) - f64::from(cell_x as i32),
                );
                let frac_z = crate::native::to_float(
                    f64::from(x87_quiet(scaled[2])) - f64::from(cell_z as i32),
                );
                e.vcall(this, SLOT_DIAGONAL, &args![diagonal_byte]);
                let diagonal = e.mem.u8(diagonal_byte.addr()) != 0;
                let plane = cell_plane(e, this, diagonal, (cell_x, cell_z), (frac_x, frac_z));
                e.mem.set_f32(out, -x87_quiet(plane.x_slope));
                e.mem.set_f32(out + 8, -x87_quiet(plane.z_slope));
                let raw = zip_with(load_vec(e, this + 0x30), load_vec(e, out), |s, v| s * v);
                store_vec(e, out, raw);
                let squares = zip_with(raw, raw, |a, b| a * b);
                let sum = sum3(squares);
                let estimate = rsqrt_estimate(sum);
                let factor = if sum == e.mem.f32(ZERO) {
                    0.0
                } else {
                    (e.mem.f32(HALF) * estimate) * (e.mem.f32(THREE) - (sum * estimate) * estimate)
                };
                let unit = raw.map(|lane| factor * lane);
                store_vec(e, out, unit);
                let radius = f64::from(x87_quiet(e.mem.f32(cursor + 0xc)));
                let distance = if e.mem.u8(this + 0x1c) == 0 {
                    let height = f64::from(x87_quiet(plane.height));
                    let slope = f64::from(x87_quiet(e.mem.f32(this + 0x24)));
                    ((f64::from(x87_quiet(scaled[1])) - height) * slope) - radius
                } else {
                    let (anchor_x, anchor_height) = plane.anchor;
                    let anchor: Vec4 = [
                        anchor_x as i32 as f32,
                        anchor_height,
                        cell_z as i32 as f32,
                        e.mem.f32(ZERO),
                    ];
                    let offset = zip_with(scaled, anchor, |q, a| q - a);
                    let weighted = zip_with(offset, load_vec(e, this + 0x20), |o, w| o * w);
                    let along = sum3(zip_with(weighted, unit, |w, n| w * n));
                    f64::from(x87_quiet(along)) - radius
                };
                e.mem
                    .set_f32(out + 0xc, x87_quiet(crate::native::to_float(distance)));
            }
            cursor += 0x10;
            out += 0x10;
        }
    });
}
