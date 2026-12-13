use super::{load_vec, sum3, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
const JACOBI_THRESHOLD: u32 = 0x010c_b428;
const MINUS_ONE_F32: u32 = 0x0101_2054;
const ONE_D: u32 = 0x0101_2070;
const X87_SQRT: u32 = 0x00ec_6040;
fn load(e: &Engine, addr: u32) -> f64 {
    f64::from(e.mem.f32(addr))
}
fn rounded(value: f64) -> f64 {
    f64::from(crate::native::to_float(value))
}
fn store(e: &mut Engine, addr: u32, value: f64) {
    e.mem.set_f32(addr, crate::native::to_float(value));
}
fn zero_vector(e: &mut Engine, addr: u32) {
    store_vec(e, addr, [0.0; 4]);
}
fn cross(r: Vec4, v: Vec4) -> Vec4 {
    let minus = mul(shufps(v, v, 0xc9), shufps(r, r, 0xd2));
    let plus = mul(shufps(v, v, 0xd2), shufps(r, r, 0xc9));
    sub(plus, minus)
}
fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}
fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}
fn normalised(e: &Engine, v: Vec4) -> Vec4 {
    let squares = zip_with(v, v, |a, b| a * b);
    scaled(v, inverse_length(e, sum3(squares)))
}
fn scaled(v: Vec4, scale: f32) -> Vec4 {
    zip_with([scale; 4], v, |s, c| s * c)
}

type Vec4 = [f32; 4];
fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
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

fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[((imm >> shift) & 3) as usize];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}
const ABS_MASK: u32 = 0x0101_7d10;
fn largest_axis(abs: Vec4) -> usize {
    if abs[1] > abs[0] {
        if abs[2] > abs[1] {
            2
        } else {
            1
        }
    } else if abs[2] > abs[0] {
        2
    } else {
        0
    }
}
fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
    std::array::from_fn(|lane| {
        e.mem
            .u32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
const CENTRE: u32 = 0x10;
const INERTIA: u32 = 0x20;
const MASS: u32 = 4;
fn accumulate(e: &mut Engine, addr: u32, term: f64) -> f64 {
    let sum = rounded(term + load(e, addr));
    store(e, addr, sum);
    sum
}
fn release_array(e: &mut Engine, array: u32, element_shift: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let flags = e.mem.u32(array + 8);
    let data = e.mem.u32(array);
    e.mem.set_u32(array + 4, 0);
    if (flags as i32) >= 0 {
        e.vcall(
            allocator,
            0x10,
            &args![data, (flags & 0x3fff_ffff) << element_shift],
        );
    }
}
const SET_INERTIA: u32 = 0x00ca_8920;
fn not_less(a: f32, b: f32) -> bool {
    a.partial_cmp(&b) != Some(std::cmp::Ordering::Less)
}
const VOLUME: u32 = 0;
// Typed from 00cebdb0
pub fn mass_and_vectors_are_copied_into_the_constraint_block(
    e: &mut Engine,
    source: Ptr,
    destination: Ptr,
) {
    let (s, d) = (source.addr(), destination.addr());
    e.mem.set_f32(d + 0x90, x87_quiet(e.mem.f32(s + 4)));
    for (from, to) in [(0x10, 0x80), (0x20, 0x50), (0x30, 0x60), (0x40, 0x70)] {
        copy_vec(e, s + from, d + to);
    }
}

// Typed from 00cec880
pub fn a_symmetric_matrix_is_diagonalised_and_its_axes_are_orthonormal(
    e: &mut Engine,
    matrix: Ptr,
    out: Ptr,
) {
    let (m, o) = (matrix.addr(), out.addr());
    for row in 0..3 {
        zero_vector(e, o + 0x10 * row);
    }
    for diagonal in [0, 0x14, 0x28] {
        e.mem.set_f32(o + diagonal, 1.0);
    }
    let one = e.mem.f64(ONE_D);
    for _ in 0..5 {
        let square = |e: &Engine, offset: u32| rounded(load(e, m + offset) * load(e, m + offset));
        let (mut best, mut p, mut q) = (square(e, 4), 0u32, 1u32);
        let second = square(e, 8);
        if best < second {
            best = second;
            q = 2;
        }
        let third = square(e, 0x18);
        if best < third {
            best = third;
            p = 1;
            q = 2;
        }
        let threshold = f64::from(e.global::<f32>(JACOBI_THRESHOLD));
        if threshold > best {
            break;
        }
        let diagonal_q = load(e, m + q * 20);
        let diagonal_p = load(e, m + p * 20);
        let off_diagonal = load(e, m + (p + 4 * q) * 4);
        let theta = rounded((diagonal_q - diagonal_p) / (off_diagonal + off_diagonal));
        let sign = if theta > 0.0 {
            1.0
        } else {
            f64::from(e.global::<f32>(MINUS_ONE_F32))
        };
        let root = rounded(e.call(X87_SQRT, &args![rounded(theta * theta + one)]).f64());
        let tangent = rounded(sign / (root + rounded(theta.abs())));
        let hypotenuse = rounded(
            e.call(X87_SQRT, &args![rounded(tangent * tangent + one)])
                .f64(),
        );
        let cosine = rounded(1.0 / hypotenuse);
        let sine = rounded(cosine * tangent);
        e.with_stack(0x60, |e, locals| {
            let (g, h) = (locals.addr(), locals.addr() + 0x30);
            for row in 0..3 {
                zero_vector(e, g + 0x10 * row);
            }
            for diagonal in [0, 0x14, 0x28] {
                e.mem.set_f32(g + diagonal, 1.0);
            }
            store(e, g + p * 20, cosine);
            store(e, g + q * 20, cosine);
            store(e, g + (q * 4 + p) * 4, -sine);
            store(e, g + (p * 4 + q) * 4, sine);
            typed_call!(
                FAMILY,
                0x00cd_55b0,
                crate::havok::dispatch_ops::hkmatrix3::hk_matrix3_set_mul_ov2(
                    e,
                    Ptr::new(h),
                    Ptr::new(g),
                    Ptr::new(m)
                )
            );
            store(e, g + (q * 4 + p) * 4, sine);
            store(e, g + (p * 4 + q) * 4, -sine);
            typed_call!(
                FAMILY,
                0x00cd_55b0,
                crate::havok::dispatch_ops::hkmatrix3::hk_matrix3_set_mul_ov2(
                    e,
                    Ptr::new(m),
                    Ptr::new(h),
                    Ptr::new(g)
                )
            );
            typed_call!(
                FAMILY,
                0x00cd_55b0,
                crate::havok::dispatch_ops::hkmatrix3::hk_matrix3_set_mul_ov2(
                    e,
                    Ptr::new(h),
                    Ptr::new(o),
                    Ptr::new(g)
                )
            );
            for row in 0..3 {
                copy_vec(e, h + 0x10 * row, o + 0x10 * row);
            }
        });
    }
    let row0 = normalised(e, load_vec(e, o));
    store_vec(e, o, row0);
    let row1 = normalised(e, cross(load_vec(e, o + 0x20), row0));
    store_vec(e, o + 0x10, row1);
    let row2 = normalised(e, cross(row0, row1));
    store_vec(e, o + 0x20, row2);
}

// Typed from 00ced310
pub fn the_diagonal_becomes_its_largest_entry(e: &mut Engine, matrix: Ptr) {
    let m = matrix.addr();
    let first = x87_quiet(e.mem.f32(m));
    let second = x87_quiet(e.mem.f32(m + 0x14));
    let larger = if second < first { first } else { second };
    let third = x87_quiet(e.mem.f32(m + 0x28));
    let largest = if third < larger { larger } else { third };
    for row in 0..3 {
        zero_vector(e, m + 0x10 * row);
    }
    for diagonal in [0, 0x14, 0x28] {
        e.mem.set_f32(m + diagonal, largest);
    }
}

// Typed from 00cedae0
pub fn the_two_longest_axes_of_the_bounds_are_picked(
    e: &mut Engine,
    shape: Ptr,
    rotation: Ptr,
    out_1: Ptr,
    out_2: Ptr,
) {
    let rotation = rotation.addr();
    e.with_stack(0xe0, |e, frame| {
        let base = frame.addr();
        let (flag, column_a, column_c, column_b) =
            (base + 0xf, base + 0x10, base + 0x20, base + 0x30);
        let (matrix, bounds, copy) = (base + 0x40, base + 0x80, base + 0xa0);
        for row in 0..3 {
            copy_vec(e, rotation + 0x10 * row, copy + 0x10 * row);
        }
        typed_call!(FAMILY,0x00d5_ac50, crate::havok::scene_ops::hkgeometryutility::the_axes_are_the_solved_rows_made_right_handed(e, flag, copy, column_a, column_b, column_c));
        let [a, b, c] = [column_a, column_b, column_c].map(|column| load_vec(e, column));
        for row in 0..3 {
            store_vec(e, matrix + 0x10 * u32::try_from(row).expect("index fits in a game word"), [a[row], b[row], c[row], 0.0]);
        }
        store_vec(e, matrix + 0x30, [0.0; 4]);
        e.vcall(shape.addr(), 0x1c, &args![matrix, 0.0f32, bounds]);
        let (minimum, maximum) = (load_vec(e, bounds), load_vec(e, bounds + 0x10));
        let mask = load_bits(e, ABS_MASK);
        let absolute = |extent: Vec4| -> Vec4 {
            std::array::from_fn(|lane| f32::from_bits(extent[lane].to_bits() & mask[lane]))
        };
        let mut extent: Vec4 = std::array::from_fn(|lane| maximum[lane] - minimum[lane]);
        let first = largest_axis(absolute(extent));
        extent[first] = 0.0;
        let second = largest_axis(absolute(extent));
        copy_vec(e, matrix + 0x10 * u32::try_from(first).expect("index fits in a game word"), out_1.addr());
        copy_vec(e, matrix + 0x10 * u32::try_from(second).expect("index fits in a game word"), out_2.addr());
    });
}

// Typed from 00cedcb0
pub fn point_masses_give_the_summed_squares_about_their_mean(
    e: &mut Engine,
    points: Ptr,
    stride: i32,
    count: i32,
    mass: f32,
    out: Ptr,
) -> u32 {
    if count <= 0 {
        return 1;
    }
    let (points, out) = (points.addr(), out.addr());
    e.with_stack(12, |e, array| {
        let a = array.addr();
        e.mem.set_u32(a + 8, 0x8000_0000);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = e.mem.u32(a + 8) & 0x3fff_ffff;
        if (capacity as i32) < count {
            let doubled = capacity.wrapping_mul(2);
            let wanted = if count < doubled as i32 {
                doubled
            } else {
                count as u32
            };
            typed_call!(
                FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(a),
                    wanted as i32,
                    0x10u32 as i32
                )
            );
        }
        e.mem.set_u32(a + 4, count as u32);
        let data = e.mem.u32(a);
        for index in 0..count {
            let point = points.wrapping_add((stride as u32).wrapping_mul(index as u32));
            let slot = data.wrapping_add(0x10 * index as u32);
            for lane in 0..3 {
                let coordinate = x87_quiet(e.mem.f32(point + 4 * lane));
                e.mem.set_f32(slot + 4 * lane, coordinate);
            }
            e.mem.set_f32(slot + 12, 0.0);
        }
        e.mem.set_f32(out + MASS, x87_quiet(mass));
        for offset in [CENTRE, INERTIA, INERTIA + 0x10, INERTIA + 0x20] {
            zero_vector(e, out + offset);
        }
        let points_f32 = count as f32;
        let per_point = crate::native::to_float(f64::from(x87_quiet(mass)) / f64::from(points_f32));
        let mut sum: Vec4 = [0.0; 4];
        for index in 0..count {
            let vector = load_vec(e, data.wrapping_add(0x10 * index as u32));
            sum = std::array::from_fn(|lane| vector[lane] + sum[lane]);
        }
        let inverse = crate::native::to_float(1.0 / f64::from(points_f32));
        let centre = scaled(sum, inverse);
        store_vec(e, out + CENTRE, centre);
        let weight = f64::from(per_point);
        for index in 0..count {
            let slot = data.wrapping_add(0x10 * index as u32);
            let delta = |e: &Engine, lane: u32| {
                f64::from(crate::native::to_float(
                    load(e, slot + 4 * lane) - f64::from(centre[lane as usize]),
                ))
            };
            let (dx, dy, dz) = (delta(e, 0), delta(e, 1), delta(e, 2));
            let (dx2, dy2, dz2) = (dx * dx, dy * dy, dz * dz);
            accumulate(e, out + 0x20, (dy2 + dz2) * weight);
            accumulate(e, out + 0x34, (dz2 + dx2) * weight);
            accumulate(e, out + 0x48, (dy2 + dx2) * weight);
            let xy = (dy * dx) * weight;
            let xz = (dx * dz) * weight;
            let yz = (dz * dy) * weight;
            for (offset, product) in [
                (0x30, xy),
                (0x24, xy),
                (0x40, xz),
                (0x28, xz),
                (0x38, yz),
                (0x44, yz),
            ] {
                store(e, out + offset, load(e, out + offset) - product);
            }
        }
        release_array(e, a, 4);
    });
    0
}

// Typed from 00cedec0
pub fn inertia_is_raised_to_the_largest_of_the_linked_nodes(
    e: &mut Engine,
    list: Ptr,
    node: Ptr,
    factor: f32,
) -> f32 {
    visit_inertia_is_raised_to_the_largest_of_the_linked_nodes(e, list, node, factor)
}

fn visit_inertia_is_raised_to_the_largest_of_the_linked_nodes(
    e: &mut Engine,
    list: Ptr,
    node: Ptr,
    factor: f32,
) -> f32 {
    let (list, node) = (list.addr(), node.addr());
    let factor = x87_quiet(factor);
    e.with_stack(0x80, |e, frame| {
        let array = frame.addr();
        let (buffer, out) = (array + 0x10, array + 0x50);
        e.mem.set_u32(array, buffer);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0010);
        for index in (0..e.mem.i32(list + 4)).rev() {
            let entries = e.mem.u32(list);
            let entry = e.mem.u32(entries.wrapping_add(4 * index as u32));
            let first = e.mem.u32(entry + 0x14);
            let other = if first == node {
                e.mem.u32(entry + 0x18)
            } else if e.mem.u32(entry + 0x18) == node {
                first
            } else {
                continue;
            };
            if other == 0 {
                continue;
            }
            let remaining = e.mem.i32(list + 4) - 1;
            e.mem.set_i32(list + 4, remaining);
            if remaining != index {
                let last = e.mem.u32(entries.wrapping_add(4 * remaining as u32));
                e.mem.set_u32(entries.wrapping_add(4 * index as u32), last);
            }
            let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
            if e.mem.u32(array + 4) == capacity {
                let allocator = e.mem.u32(router + 0x10);
                typed_call!(
                    FAMILY,
                    0x00c9_0940,
                    crate::havok::world::reserve_more(
                        e,
                        Ptr::new(allocator),
                        Ptr::new(array),
                        4u32 as i32
                    )
                );
            }
            let size = e.mem.u32(array + 4);
            let data = e.mem.u32(array);
            e.mem.set_u32(data.wrapping_add(4 * size), entry);
            e.mem.set_u32(array + 4, size + 1);
        }
        let mut sum = 0.0f32;
        let mut largest = 0.0f32;
        for index in (0..e.mem.i32(array + 4)).rev() {
            let entry = e.mem.u32(e.mem.u32(array).wrapping_add(4 * index as u32));
            let first = e.mem.u32(entry + 0x14);
            let child = if first == node {
                e.mem.u32(entry + 0x18)
            } else {
                first
            };
            let result = visit_inertia_is_raised_to_the_largest_of_the_linked_nodes(
                e,
                Ptr::new(list),
                Ptr::new(child),
                factor,
            );
            sum = crate::native::to_float(f64::from(result) + f64::from(sum));
            if largest < result {
                largest = result;
            }
        }
        if matches!(e.mem.u8(node + 0xe8), 4 | 5) {
            release_array(e, array, 2);
            return 0.0;
        }
        e.vcall(node + 0xe0, 0x14, &args![out]);
        let [d0, d1, d2] = [out, out + 0x14, out + 0x28].map(|slot| e.mem.f32(slot));
        let upper = if d2 < d1 { d1 } else { d2 };
        let a = if upper < d0 { d0 } else { upper };
        if sum == 0.0 {
            release_array(e, array, 2);
            return a;
        }
        let capped = crate::native::to_float(f64::from(a) * f64::from(factor));
        let limited = if capped > sum { sum } else { capped };
        let floor = if largest < limited { limited } else { largest };
        for slot in [out, out + 0x14, out + 0x28] {
            if not_less(floor, e.mem.f32(slot)) {
                e.mem.set_f32(slot, floor);
            }
        }
        e.call(SET_INERTIA, &args![node, out]);
        let total = crate::native::to_float(f64::from(a) + f64::from(sum));
        let bounded = if total > capped { capped } else { total };
        let answer = if floor < bounded { bounded } else { floor };
        release_array(e, array, 2);
        answer
    })
}

// Typed from 00cee1c0
pub fn the_entries_are_copied_onto_the_router_stack_for_the(
    e: &mut Engine,
    entries: Ptr,
    count: i32,
    node: Ptr,
    factor: f32,
) {
    let entries = entries.addr();
    e.with_stack(0x10, |e, frame| {
        let array = frame.addr();
        e.mem.set_u32(array + 8, 0x8000_0000);
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let top = e.mem.u32(router);
        let reserved = (count as u32).wrapping_mul(4).wrapping_add(0x7f) & 0xffff_ff80;
        e.mem.set_u32(router, reserved.wrapping_add(top));
        e.mem.set_u32(array + 8, count as u32 | 0x8000_0000);
        e.mem.set_u32(array, top);
        for index in 0..count {
            let entry = e.mem.u32(entries.wrapping_add(4 * index as u32));
            let size = e.mem.u32(array + 4);
            e.mem
                .set_u32(e.mem.u32(array).wrapping_add(4 * size), entry);
            e.mem.set_u32(array + 4, size + 1);
        }
        typed_call!(FAMILY,0x00ce_dec0, crate::havok::utility_ops::hkpinertiatensorcomputer::inertia_is_raised_to_the_largest_of_the_linked_nodes(e, Ptr::new(array), node, x87_quiet(factor)));
        if top == e.mem.u32(array) {
            e.mem.set_u32(array + 4, 0);
        }
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        e.mem.set_u32(router, top);
        release_array(e, array, 2);
    });
}

// Typed from 00cf0820
pub fn a_record_is_copied_with_signalling_floats_quieted(e: &mut Engine, this: Ptr, source: Ptr) {
    let (this, source) = (this.addr(), source.addr());
    e.mem
        .set_f32(this + VOLUME, x87_quiet(e.mem.f32(source + VOLUME)));
    e.mem
        .set_f32(this + MASS, x87_quiet(e.mem.f32(source + MASS)));
    for offset in [CENTRE, INERTIA, INERTIA + 0x10, INERTIA + 0x20] {
        copy_vec(e, source + offset, this + offset);
    }
}
