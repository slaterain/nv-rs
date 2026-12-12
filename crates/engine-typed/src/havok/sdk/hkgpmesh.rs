use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ELEMENT_NEXT: u32 = 0;
const MESH_VERTEX_HEAD: u32 = 0x14;
const VERTEX_POSITION: u32 = 0x10;
fn copy_vec(e: &mut Engine, destination: u32, source: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(source + 4 * lane);
        e.mem.set_u32(destination + 4 * lane, word);
    }
}
fn fcom_ah(st0: f64, st1: f64) -> u8 {
    if st0.is_nan() || st1.is_nan() {
        0x45
    } else if st0 > st1 {
        0
    } else if st0 < st1 {
        0x01
    } else {
        0x40
    }
}
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn mul_ps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] * b[lane])
}
fn parity_even(masked: u8) -> bool {
    masked.count_ones() % 2 == 0
}
fn sum_of_three(p: Vec4) -> f32 {
    p[2] + (p[1] + p[0])
}
type Vec4 = [f32; 4];
const THIRD: u32 = 0x0106_c2e0;
const TRIANGLE_VERTEX_0: u32 = 0x08;
const TRIANGLE_VERTEX_1: u32 = 0x0c;
const TRIANGLE_VERTEX_2: u32 = 0x10;
fn add_ps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] + b[lane])
}
fn store_vec(e: &mut Engine, addr: u32, value: Vec4) {
    for (lane, word) in value.into_iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            word,
        );
    }
}
const MESH_CONVEX_HULL: u32 = 0xe4;
const MESH_VERTEX_COUNT: u32 = 0x18;
const ZERO_VECTOR: u32 = 0x0126_7e30;
const ELEMENT_PREVIOUS: u32 = 4;
const MESH_TRIANGLE_HEAD: u32 = 0x2c;
fn triangle_scaled_area(e: &Engine, triangle: u32, scale: f64) -> u32 {
    let v0 = e.mem.u32(triangle + TRIANGLE_VERTEX_0);
    let p0 = load_vec(e, v0 + VERTEX_POSITION);
    let v1 = e.mem.u32(triangle + TRIANGLE_VERTEX_1);
    let p1 = load_vec(e, v1 + VERTEX_POSITION);
    let v2 = e.mem.u32(triangle + TRIANGLE_VERTEX_2);
    let p2 = load_vec(e, v2 + VERTEX_POSITION);
    let first = sub_ps(p1, p0);
    let second = sub_ps(p2, p0);
    let cross = cross_ps(first, second);
    let length = sum_of_three(mul_ps(cross, cross)).sqrt();
    store_float(rounded(x87_load32(length.to_bits()) * scale))
}
fn cross_ps(first: Vec4, second: Vec4) -> Vec4 {
    let negative = mul_ps(shuffle_d2(second), shuffle_c9(first));
    let positive = mul_ps(shuffle_c9(second), shuffle_d2(first));
    sub_ps(negative, positive)
}
fn sub_ps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] - b[lane])
}
fn shuffle_c9(v: Vec4) -> Vec4 {
    [v[1], v[2], v[0], v[3]]
}
fn shuffle_d2(v: Vec4) -> Vec4 {
    [v[2], v[0], v[1], v[3]]
}
const MESH_DIRTY_FLAG: u32 = 0x101;
const TRIANGLE_INDEX: u32 = 0x30;
const TRIANGLE_LINK_0: u32 = 0x14;
const TRIANGLE_PLANE: u32 = 0x20;
fn array_push_pair(e: &mut Engine, array: u32, first: u32, second: u32) {
    let allocator = memory_allocator(e);
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 8u32 as i32)
        );
    }
    let data = e.mem.u32(array);
    let size = e.mem.u32(array + 4);
    let slot = data.wrapping_add(size.wrapping_mul(8));
    if slot != 0 {
        e.mem.set_u32(slot, first);
        e.mem.set_u32(slot + 4, second);
    }
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
fn memory_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00e11570
pub fn finds_the_vertex_furthest_along_the_direction(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    direction: Ptr,
) -> Ptr {
    let head = e.mem.u32(this.addr() + MESH_VERTEX_HEAD);
    for word in 0..4 {
        let value = e.mem.u32(head + VERTEX_POSITION + 4 * word);
        e.mem.set_u32(out.addr() + 4 * word, value);
    }
    let direction = load_vec(e, direction.addr());
    let current = load_vec(e, out.addr());
    let mut best = sum_of_three(mul_ps(current, direction));
    let mut vertex = head;
    let mut index = 0u32;
    while vertex != 0 {
        let position = load_vec(e, vertex + VERTEX_POSITION);
        let candidate = sum_of_three(mul_ps(position, direction));
        // FLD candidate; FLD best; FCOMP; TEST AH,5; JP skips.
        let condition = fcom_ah(f64::from(best), f64::from(candidate));
        if !parity_even(condition & 0x05) {
            best = candidate;
            copy_vec(e, out.addr(), vertex + VERTEX_POSITION);
            e.mem.set_u32(out.addr() + 0xc, index | 0x3f00_0000);
        }
        vertex = e.mem.u32(vertex + ELEMENT_NEXT);
        index += 1;
    }
    out
}

// Typed from 00e11630
pub fn is_the_centroid_of_the_triangle(e: &mut Engine, out: Ptr, triangle: Ptr) {
    let t = triangle.addr();
    let v0 = e.mem.u32(t + TRIANGLE_VERTEX_0);
    let v1 = e.mem.u32(t + TRIANGLE_VERTEX_1);
    let v2 = e.mem.u32(t + TRIANGLE_VERTEX_2);
    let p0 = load_vec(e, v0 + VERTEX_POSITION);
    let p1 = load_vec(e, v1 + VERTEX_POSITION);
    let scale = e.mem.f32(THIRD);
    let p2 = load_vec(e, v2 + VERTEX_POSITION);
    let sum = add_ps(add_ps(p1, p0), p2);
    store_vec(e, out.addr(), mul_ps(sum, [scale; 4]));
}

// Typed from 00e11670
pub fn averages_the_vertex_positions(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let o = out.addr();
    for lane in 0..4 {
        let word = e.mem.u32(ZERO_VECTOR + 4 * lane);
        e.mem.set_u32(o + 4 * lane, word);
    }
    let count = e.mem.i32(this.addr() + MESH_VERTEX_COUNT);
    if count > 0 {
        let head = e.mem.u32(this.addr() + MESH_VERTEX_HEAD);
        if head != 0 {
            let mut sum = load_vec(e, o);
            let mut vertex = head;
            while vertex != 0 {
                let position = load_vec(e, vertex + VERTEX_POSITION);
                vertex = e.mem.u32(vertex + ELEMENT_NEXT);
                sum = add_ps(position, sum);
            }
            store_vec(e, o, sum);
        }
        let reciprocal = f32::from_bits(store_float(rounded(1.0 / f64::from(count))));
        let sum = load_vec(e, o);
        store_vec(e, o, mul_ps([reciprocal; 4], sum));
    } else {
        let hull = e.mem.u32(this.addr() + MESH_CONVEX_HULL);
        if hull != 0 {
            let vector = e.call(0x00d7_52d0, &args![hull]).u32();
            copy_vec(e, o, vector);
        }
    }
    out
}

// Typed from 00e12360
pub fn sorts_the_triangles_by_decreasing_area(e: &mut Engine, this: Ptr, scale: f32) {
    let t = this.addr();
    let scale = f64::from(x87_quiet(scale));
    loop {
        let mut current = e.mem.u32(t + MESH_TRIANGLE_HEAD);
        let mut previous_area = triangle_scaled_area(e, current, scale);
        let mut swapped = false;
        if e.mem.u32(current + ELEMENT_NEXT) == 0 {
            return;
        }
        loop {
            let next = e.mem.u32(current + ELEMENT_NEXT);
            let area = triangle_scaled_area(e, next, scale);
            let condition = fcom_ah(x87_load32(previous_area), x87_load32(area));
            if !parity_even(condition & 0x05) {
                let before = e.mem.u32(next + ELEMENT_PREVIOUS);
                if before != 0 {
                    let after = e.mem.u32(next + ELEMENT_NEXT);
                    let earlier = e.mem.u32(before + ELEMENT_PREVIOUS);
                    if after != 0 {
                        e.mem.set_u32(after + ELEMENT_PREVIOUS, before);
                        e.mem.set_u32(before + ELEMENT_NEXT, after);
                    } else {
                        e.mem.set_u32(before + ELEMENT_NEXT, 0);
                    }
                    if earlier != 0 {
                        e.mem.set_u32(earlier + ELEMENT_NEXT, next);
                        e.mem.set_u32(next + ELEMENT_PREVIOUS, earlier);
                    } else {
                        e.mem.set_u32(t + MESH_TRIANGLE_HEAD, next);
                        e.mem.set_u32(next + ELEMENT_PREVIOUS, 0);
                    }
                    e.mem.set_u32(before + ELEMENT_PREVIOUS, next);
                    e.mem.set_u32(next + ELEMENT_NEXT, before);
                }
                swapped = true;
            }
            previous_area = store_float(x87_load32(area));
            current = next;
            if e.mem.u32(current + ELEMENT_NEXT) == 0 {
                break;
            }
        }
        if !swapped {
            return;
        }
    }
}

// Typed from 00e150e0
pub fn flips_the_triangles_of_a_part(e: &mut Engine, this: Ptr, part: u32) {
    let t = this.addr();
    e.with_stack(0x10, |e, frame| {
        let array = frame.addr();
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0000);
        let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
        while triangle != 0 {
            if e.mem.u32(triangle + TRIANGLE_INDEX) == part {
                let factor = e.mem.f32(0x0101_2054);
                let plane = load_vec(e, triangle + TRIANGLE_PLANE);
                store_vec(e, triangle + TRIANGLE_PLANE, mul_ps([factor; 4], plane));
                for edge in 0..3u32 {
                    array_push_pair(e, array, triangle, edge);
                }
                let second = e.mem.u32(triangle + TRIANGLE_VERTEX_1);
                let first = e.mem.u32(triangle + TRIANGLE_VERTEX_0);
                e.mem.set_u32(triangle + TRIANGLE_VERTEX_0, second);
                e.mem.set_u32(triangle + TRIANGLE_VERTEX_1, first);
            }
            triangle = e.mem.u32(triangle + ELEMENT_NEXT);
        }
        let mut index = 0;
        while index < e.mem.i32(array + 4) {
            let data = e.mem.u32(array);
            let owner = e.mem.u32(data + 8 * index as u32);
            let edge = e.mem.u32(data + 8 * index as u32 + 4);
            let link = e.mem.u32(owner + TRIANGLE_LINK_0 + 4 * edge);
            if link & 0xffff_fffc != 0 {
                let neighbour = link & 0xffff_fffc;
                let slot = link & 3;
                e.mem.set_u32(neighbour + TRIANGLE_LINK_0 + 4 * slot, 0);
            }
            e.mem.set_u32(owner + TRIANGLE_LINK_0 + 4 * edge, 0);
            index += 1;
        }
        e.call(0x00e1_24d0, &args![this, array]);
        e.mem.set_u8(t + MESH_DIRTY_FLAG, 0);
        let allocator = memory_allocator(e);
        let capacity = e.mem.u32(array + 8);
        e.mem.set_u32(array + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(array);
            let bytes = (capacity & 0x3fff_ffff) << 3;
            e.vcall(allocator, 0x10, &args![data, bytes]);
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
