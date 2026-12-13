use super::{load_vec, store_vec, sum3, zip_with};
use engine_core::prelude::*;
use engine_core::x87::rsqrt_estimate;
type Vec4 = [f32; 4];
fn cross(first: Vec4, second: Vec4) -> Vec4 {
    let plus = zip_with(yzx(first), zxy(second), |a, b| a * b);
    let minus = zip_with(zxy(first), yzx(second), |a, b| a * b);
    zip_with(plus, minus, |a, b| a - b)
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

const HALF: u32 = 0x0101_6248;
const THREE: u32 = 0x0101_7718;
const ZERO: u32 = 0x0101_1d78;
fn yzx(v: Vec4) -> Vec4 {
    [v[1], v[2], v[0], v[3]]
}
fn zxy(v: Vec4) -> Vec4 {
    [v[2], v[0], v[1], v[3]]
}
// Typed from 00e2d1b0
pub fn closing_a_hole_builds_a_ring_of_faces(
    e: &mut Engine,
    this: Ptr,
    count: i32,
    edge_list: Ptr,
    point: Ptr,
) -> u32 {
    let t = this.addr();
    // A scratch array of face pointers on the stack (up to 100).
    e.with_stack(0x200, |e, scratch| {
        let local = scratch.addr();
        let mut top = e.mem.i32(t + 0xc).wrapping_sub(1);
        let mut filled = 0u32;
        let mut remaining = count;
        if count != 0 {
            let mut slot = t
                .wrapping_add(0xde0)
                .wrapping_add((top as u32).wrapping_mul(4));
            loop {
                if top < 0 {
                    break;
                }
                let face = e.mem.u32(slot);
                let depth = e.mem.i32(t + 0xc);
                e.mem.set_i32(t + 0xc, depth.wrapping_sub(1));
                e.mem.set_u32(local + 4 * filled, face);
                remaining = remaining.wrapping_sub(1);
                filled += 1;
                top = top.wrapping_sub(1);
                slot = slot.wrapping_sub(4);
                if remaining == 0 {
                    break;
                }
            }
        }
        if remaining > 0 {
            let in_use = e.mem.i32(t + 0x10);
            let mut offset = (in_use as u32).wrapping_mul(0x50);
            for k in 0..remaining as u32 {
                e.mem.set_u32(
                    local + 4 * (filled + k),
                    offset.wrapping_add(t).wrapping_add(0xf70),
                );
                offset = offset.wrapping_add(0x50);
            }
            e.mem.set_i32(t + 0x10, in_use.wrapping_add(remaining));
        }

        let mut edge = edge_list.addr();
        let mut index = 0i32;
        if count > 0 {
            loop {
                if edge == 0 {
                    return 2;
                }
                let face = e.mem.u32(local + 4 * index as u32);
                let next_index = index + 1;
                let next_face = if next_index < count {
                    e.mem.u32(local + 4 * next_index as u32)
                } else {
                    e.mem.u32(local)
                };
                e.mem.set_u32(face + 0x1c, face);
                e.mem.set_u32(face + 0x2c, face);
                e.mem.set_u32(face + 0x3c, face);
                let second_slot = face + 0x20;
                e.mem.set_u32(face + 0x14, second_slot);
                let third_slot = face + 0x30;
                e.mem.set_u32(face + 0x24, third_slot);
                let first_slot = face + 0x10;
                e.mem.set_u32(face + 0x34, first_slot);
                let second_pointer = e.mem.u32(e.mem.u32(edge + 4));
                let first_pointer = e.mem.u32(edge);
                e.mem.set_u32(first_slot, second_pointer);
                e.mem.set_u32(third_slot, point.addr());
                e.mem.set_u32(face + 0x20, first_pointer);
                e.mem.set_u32(edge + 8, first_slot);
                e.mem.set_u32(face + 0x18, edge);
                e.mem.set_u32(next_face + 0x28, third_slot);
                e.mem.set_u32(face + 0x38, next_face + 0x20);

                let second = load_vec(e, second_pointer);
                let first = load_vec(e, first_pointer);
                let apex = load_vec(e, point.addr());
                let along = zip_with(second, first, |a, b| a - b);
                let back = zip_with(first, apex, |a, b| a - b);
                let normal = cross(along, back);
                let sum = sum3(zip_with(normal, normal, |a, b| a * b));
                if sum == 0.0 {
                    return 2;
                }
                let scale = inverse_length(e, sum);
                let unit: Vec4 = normal.map(|lane| scale * lane);
                let distance = sum3(zip_with(second, unit, |a, b| a * b));
                e.mem.set_f32(face + 0x40, x87_quiet(distance));
                store_vec(e, face, unit);
                let next_slot = e.mem.u32(edge + 4);
                let vertex = e.mem.u32(next_slot);
                edge = e.mem.u32(vertex + 0x30);
                e.mem.set_u32(vertex + 0x30, 0);
                index = next_index;
                if index >= count {
                    break;
                }
            }
        }
        for face in 0..e.mem.i32(t + 0x10).max(0) as u32 {
            e.mem.set_u32(t + 0xfb4 + 0x50 * face, 0);
        }
        for vertex in 0..e.mem.i32(t + 8).max(0) as u32 {
            e.mem.set_u32(t + 0x50 + 0x40 * vertex, 0);
        }
        if edge_list.addr() != edge {
            2
        } else {
            0
        }
    })
}
