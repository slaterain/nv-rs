use super::{add_lanes, load_bits, load_vec, mul, shufps, store_bits, store_vec, sum3, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
const CENTRE: u32 = 0x10;
const INERTIA: u32 = 0x20;
const MASS: u32 = 4;
const SPHERE_MOMENT_FACTOR: u32 = 0x0102_90c0;
const SPHERE_VOLUME_FACTOR: u32 = 0x010c_bf40;
const VOLUME: u32 = 0;
fn store(e: &mut Engine, addr: u32, value: f64) {
    e.mem.set_f32(addr, crate::native::to_float(value));
}
fn zero_vector(e: &mut Engine, addr: u32) {
    store_vec(e, addr, [0.0; 4]);
}

type Vec4 = [f32; 4];
const FOUR_D: u32 = 0x0101_db80;
const HALF_D: u32 = 0x0101_1588;
const PROJECTION_DIVISORS: [(u32, u32); 9] = [
    (0x10, 0x0103_4208),
    (0x18, 0x0103_5710),
    (0x24, 0x0102_fc70),
    (0x14, 0x010a_57b8),
    (0x20, 0x010a_57b0),
    (0x30, 0x0107_4f30),
    (0x1c, 0x0103_56d8),
    (0x28, 0x0101_2638),
    (0x2c, 0x010c_bf58),
];
const THREE_D: u32 = 0x0102_1928;
fn accumulate(e: &mut Engine, addr: u32, term: f64) -> f64 {
    let sum = rounded(term + load(e, addr));
    store(e, addr, sum);
    sum
}
fn load(e: &Engine, addr: u32) -> f64 {
    f64::from(e.mem.f32(addr))
}
fn rounded(value: f64) -> f64 {
    f64::from(crate::native::to_float(value))
}
const TWO_D: u32 = 0x0101_1590;
const AABB_ONES: u32 = 0x010e_c7f0;
const LARGE_FLOAT: u32 = 0x0104_da48;

fn maxps(dst: f32, src: f32) -> f32 {
    if dst > src {
        dst
    } else {
        src
    }
}
fn minps(dst: f32, src: f32) -> f32 {
    if dst < src {
        dst
    } else {
        src
    }
}
const HALF_F32: u32 = 0x0101_6248;
const SIGN_MASK: u32 = 0x010c_44d0;
fn cross(r: Vec4, v: Vec4) -> Vec4 {
    let minus = mul(shufps(v, v, 0xc9), shufps(r, r, 0xd2));
    let plus = mul(shufps(v, v, 0xd2), shufps(r, r, 0xc9));
    sub(plus, minus)
}

fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}
fn scaled(v: Vec4, scale: f32) -> Vec4 {
    zip_with([scale; 4], v, |s, c| s * c)
}

fn geometry_volume_mass_properties(
    e: &mut Engine,
    geometry: Ptr,
    mass: f32,
    out: Ptr,
    fallback: bool,
) -> bool {
    let (geometry, out) = (geometry.addr(), out.addr());
    e.with_stack(0x120, |e, frame| {
        let base = frame.addr();
        let (extent, centre, boxed, integrals) =
            (base + 0x20, base + 0x30, base + 0x40, base + 0x90);
        let vertices = e.mem.u32(geometry);
        let count = e.mem.i32(geometry + 4);
        typed_call!(FAMILY,0x00ce_c7f0, crate::havok::scene_ops::hkpinertiatensorcomputer::internal_inertia_tensor_computer_comp_geometry_aabb(e, Ptr::new(vertices), count, Ptr::new(centre), Ptr::new(extent)));
        e.call(0x00ce_baf0, &args![extent,
            mass,
            boxed,]).u32();
        let middle = load_vec(e, centre);
        store_vec(e, boxed + CENTRE, middle);
        let sign = load_bits(e, SIGN_MASK);
        store_bits(
            e,
            extent,
            std::array::from_fn(|lane| sign[lane] ^ middle[lane].to_bits()),
        );
        typed_call!(FAMILY,0x00ce_d390, crate::havok::scene_ops::hkpinertiatensorcomputer::internal_inertia_tensor_computer_comp_volume_integrals(e, Ptr::new(integrals), Ptr::new(geometry), Ptr::new(extent)));
        let volume = e.mem.f32(integrals + 0x64);
        if volume <= 0.0 {
            if fallback {
                e.mem
                    .set_f32(out + VOLUME, x87_quiet(e.mem.f32(boxed + VOLUME)));
                e.mem
                    .set_f32(out + MASS, x87_quiet(e.mem.f32(boxed + MASS)));
                store_vec(e, out + CENTRE, middle);
                for row in 0..3 {
                    copy_vec(e, boxed + INERTIA + 0x10 * row, out + INERTIA + 0x10 * row);
                }
            }
            return false;
        }
        let mass = x87_quiet(mass);
        e.mem.set_f32(out + VOLUME, x87_quiet(volume));
        e.mem.set_f32(out + MASS, mass);
        let density = crate::native::to_float(f64::from(mass) / f64::from(volume));
        e.call(0x00ce_c6b0, &args![integrals,
            mass,
            density,
            Ptr::<()>::new(out + CENTRE),
            Ptr::<()>::new(out + INERTIA),]);
        let moved = load_vec(e, out + CENTRE);
        store_vec(
            e,
            out + CENTRE,
            std::array::from_fn(|lane| moved[lane] + middle[lane]),
        );
        let tenth = e.mem.f64(TENTH_D);
        for index in 0..3u32 {
            let diagonal = out + INERTIA + 0x14 * index;
            let threshold = load(e, boxed + INERTIA + 0x14 * index) * tenth;
            if load(e, diagonal) < threshold {
                store(e, diagonal, threshold);
                e.mem
                    .set_f32(out + CENTRE + 4 * index, middle[index as usize]);
                for other in (0..3u32).filter(|other| *other != index) {
                    let entry = out + INERTIA + 0x10 * index + 4 * other;
                    let value = x87_quiet(e.mem.f32(entry));
                    let value = if value < 0.0 { 0.0 } else { value };
                    e.mem.set_f32(entry, value);
                    e.mem
                        .set_f32(out + INERTIA + 0x10 * other + 4 * index, value);
                }
            }
        }
        true
    })
}
const TENTH_D: u32 = 0x0101_ffa0;
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}

const FLAT_LIMIT: u32 = 0x0107_18c0;
const GEOMETRY_DESTRUCT: u32 = 0x00cc_e530;
const NINE_D: u32 = 0x0102_e438;
const SLAB_TRIANGLES: [[u32; 3]; 8] = [
    [0, 2, 4],
    [1, 5, 3],
    [0, 3, 2],
    [0, 1, 3],
    [1, 0, 4],
    [1, 4, 5],
    [2, 5, 4],
    [2, 3, 5],
];
const THIRD_F32: u32 = 0x0106_c2e0;
const TWELVE_D: u32 = 0x0103_5710;
fn finish_surface(
    e: &mut Engine,
    out: u32,
    mass: f32,
    thickness: f32,
    length: f32,
    centre: u32,
    rows: u32,
) {
    e.mem.set_f32(out + MASS, x87_quiet(mass));
    for row in 0..3 {
        copy_vec(e, rows + 0x10 * row, out + INERTIA + 0x10 * row);
    }
    let half = e.mem.f64(HALF_D);
    store(
        e,
        out + VOLUME,
        (f64::from(length) * half) * f64::from(thickness),
    );
    copy_vec(e, centre, out + CENTRE);
}
fn push_triangle(e: &mut Engine, array: u32, corners: [u32; 3]) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let size = e.mem.i32(array + 4);
    let flags = e.mem.u32(array + 8);
    let wanted = size + 1;
    let capacity = (flags & 0x3fff_ffff) as i32;
    if capacity < wanted {
        let doubled = capacity.wrapping_mul(2);
        let reserve = if wanted >= doubled { wanted } else { doubled };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                reserve,
                0x10u32 as i32
            )
        );
    }
    e.mem.set_i32(array + 4, wanted);
    let slot = e.mem.u32(array).wrapping_add((size as u32) << 4);
    for (lane, corner) in corners.into_iter().enumerate() {
        e.mem.set_u32(
            slot + 4 * u32::try_from(lane).expect("index fits in a game word"),
            corner,
        );
    }
    e.mem.set_u32(slot + 12, u32::MAX);
}
fn write_symmetric(e: &mut Engine, rows: u32, diagonal: [f64; 3], pairs: [f64; 3]) {
    let [xx, yy, zz] = diagonal;
    let [xy, xz, yz] = pairs;
    for (row, values) in [[xx, xy, xz], [xy, yy, yz], [xz, yz, zz]]
        .into_iter()
        .enumerate()
    {
        store_vec(
            e,
            rows + 0x10 * u32::try_from(row).expect("index fits in a game word"),
            [0.0; 4],
        );
        for (lane, value) in values.into_iter().enumerate() {
            store(
                e,
                rows + 0x10 * u32::try_from(row).expect("index fits in a game word")
                    + 4 * u32::try_from(lane).expect("index fits in a game word"),
                value,
            );
        }
    }
}

fn normalised(e: &Engine, v: Vec4) -> Vec4 {
    let squares = zip_with(v, v, |a, b| a * b);
    scaled(v, inverse_length(e, sum3(squares)))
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
const THREE_F32: u32 = 0x0101_7718;
const ZERO_F32: u32 = 0x0101_1d78;
// Typed from 00ceba60
pub fn hkp_inertia_tensor_computer_compute_sphere_volume_mass_properties(
    e: &mut Engine,
    radius: f32,
    mass: f32,
    out: Ptr,
) -> u32 {
    if mass <= 0.0 || radius <= 0.0 {
        return 1;
    }
    let out = out.addr();
    let (r, m) = (f64::from(radius), f64::from(mass));
    let moment = ((r * m) * r) * e.mem.f64(SPHERE_MOMENT_FACTOR);
    let volume = ((r * e.mem.f64(SPHERE_VOLUME_FACTOR)) * r) * r;
    for row in 0..3 {
        zero_vector(e, out + INERTIA + 0x10 * row);
    }
    zero_vector(e, out + CENTRE);
    for diagonal in [0x20, 0x34, 0x48] {
        store(e, out + diagonal, moment);
    }
    store(e, out + VOLUME, volume);
    e.mem.set_f32(out + MASS, x87_quiet(mass));
    0
}

// Typed from 00cec000
pub fn internal_inertia_tensor_computer_comp_projection_integrals(
    e: &mut Engine,
    this: Ptr,
    vertices: Ptr,
) {
    let (t, v) = (this.addr(), vertices.addr());
    for offset in (0xc..=0x30).step_by(4) {
        store(e, t + offset, 0.0);
    }
    let (index_a, index_b) = (e.mem.u32(t), e.mem.u32(t + 4));
    let (mut at_a, mut at_b) = (
        v.wrapping_add(index_a.wrapping_mul(4)),
        v.wrapping_add(index_b.wrapping_mul(4)),
    );
    let three = e.mem.f64(THREE_D);
    let four = e.mem.f64(FOUR_D);
    for corner in 1..=3u32 {
        let (a0, b0) = (load(e, at_a), load(e, at_b));
        let next = (corner % 3) * 4;
        let a1 = load(
            e,
            v.wrapping_add(index_a.wrapping_add(next).wrapping_mul(4)),
        );
        let b1 = load(
            e,
            v.wrapping_add(index_b.wrapping_add(next).wrapping_mul(4)),
        );
        let da = rounded(a1 - a0);
        let db = rounded(b1 - b0);
        let a_sq = rounded(a0 * a0);
        let a_cu = rounded(a_sq * a0);
        let b_sq = rounded(b0 * b0);
        let b_cu = rounded(b_sq * b0);
        let a1_sq = rounded(a1 * a1);
        let b1_sq = rounded(b1 * b1);
        let b1_cu = rounded(b1_sq * b1);
        let sum_a = rounded(a1 + a0);
        let ca = rounded(sum_a * a1 + a_sq);
        let ka = rounded(ca * a1 + a_cu);
        let cb = rounded((b1 + b0) * b1 + b_sq);
        let kb = rounded(cb * b1 + b_cu);
        let two = (a1 + a1) * a0;
        let pa = rounded((two + a1_sq * three) + a_sq);
        let pb = rounded(three * a_sq + (a1_sq + two));
        accumulate(e, t + 0xc, sum_a * db);
        accumulate(e, t + 0x10, ca * db);
        accumulate(e, t + 0x18, ka * db);
        let a_4 = rounded(a_cu * a0);
        let la = rounded(ka * a1 + a_4);
        accumulate(e, t + 0x24, la * db);
        accumulate(e, t + 0x14, cb * da);
        accumulate(e, t + 0x20, kb * da);
        let b_4 = rounded(b_cu * b0);
        let lb = rounded(kb * b1 + b_4);
        accumulate(e, t + 0x30, lb * da);
        accumulate(e, t + 0x1c, db * (pa * b1 + pb * b0));
        let a1_cu = rounded(a1_sq * a1);
        let qa = rounded(four * a1_cu + pa * a0);
        let qb = rounded(pb * a1 + a_cu * four);
        accumulate(e, t + 0x28, (qa * b1 + qb * b0) * db);
        let x = (b1_sq * three) * b0;
        let s = four * b1_cu + x;
        let s2 = s + (b1 + b1) * b_sq;
        let sb = rounded(s2 + b_cu);
        let w = (b1_sq + b1_sq) * b0 + b1_cu;
        let z = ((three * b1) * b_sq + w) + b_cu * four;
        let tb = rounded(z);
        accumulate(e, t + 0x2c, (a1 * sb + a0 * tb) * da);
        at_a = at_a.wrapping_add(0x10);
        at_b = at_b.wrapping_add(0x10);
    }
    let half = e.mem.f64(HALF_D);
    store(e, t + 0xc, load(e, t + 0xc) * half);
    for (offset, divisor) in PROJECTION_DIVISORS {
        let divisor = e.mem.f64(divisor);
        store(e, t + offset, load(e, t + offset) / divisor);
    }
}

// Typed from 00cec3d0
pub fn internal_inertia_tensor_computer_comp_face_integrals(
    e: &mut Engine,
    this: Ptr,
    vertices: Ptr,
    normal: Ptr,
) {
    typed_call!(FAMILY,0x00ce_c000, crate::havok::scene_ops::hkpinertiatensorcomputer::internal_inertia_tensor_computer_comp_projection_integrals(e, this, vertices));
    let (t, v, n) = (this.addr(), vertices.addr(), normal.addr());
    let [n0, n1, n2] = [0, 4, 8].map(|offset| load(e, n + offset));
    let [v0, v1, v2] = [0, 4, 8].map(|offset| load(e, v + offset));
    let w = rounded(((-n0 * v0) - (v1 * n1)) - (v2 * n2));
    let (index_a, index_b, index_c) = (e.mem.u32(t), e.mem.u32(t + 4), e.mem.u32(t + 8));
    let component = |e: &Engine, index: u32| load(e, n.wrapping_add(index.wrapping_mul(4)));
    let n_c = component(e, index_c);
    let n_b = component(e, index_b);
    let n_a = component(e, index_a);
    let k = rounded(1.0 / n_c);
    let k2 = rounded(k * k);
    let k3 = rounded(k2 * k);
    let [p1, pa, pb, paa, pab, pbb, paaa, paab, pabb, pbbb] =
        [0xc, 0x10, 0x14, 0x18, 0x1c, 0x20, 0x24, 0x28, 0x2c, 0x30].map(|o| load(e, t + o));
    let c2 = e.mem.f64(TWO_D);
    let c3 = e.mem.f64(THREE_D);
    store(e, t + 0x34, pa * k);
    store(e, t + 0x38, pb * k);
    let p1w = w * p1;
    let negative_k2 = -k2;
    store(e, t + 0x3c, ((n_b * pb + n_a * pa) + p1w) * negative_k2);
    store(e, t + 0x40, paa * k);
    store(e, t + 0x44, pbb * k);
    let a_sq = rounded(n_a * n_a);
    let b_sq = rounded(n_b * n_b);
    let quadratic = (((n_a * c2) * n_b) * pab + a_sq * paa) + b_sq * pbb;
    let linear = n_b * pb + n_a * pa;
    store(e, t + 0x48, (quadratic + ((linear * c2 + p1w) * w)) * k3);
    store(e, t + 0x4c, k * paaa);
    store(e, t + 0x50, k * pbbb);
    let a_cu = rounded((n_a * n_a) * n_a);
    let b_cu = rounded((n_b * n_b) * n_b);
    let mut cubic = ((a_sq * c3) * n_b) * paab + a_cu * paaa;
    cubic += ((n_a * c3) * b_sq) * pabb;
    cubic += b_cu * pbbb;
    cubic += (((((n_a * c2) * n_b) * pab) + a_sq * paa) + b_sq * pbb) * (w * c3);
    cubic += (p1w + linear * c3) * (w * w);
    let k4 = rounded(k3 * k);
    store(e, t + 0x54, cubic * -k4);
    store(e, t + 0x58, k * paab);
    store(
        e,
        t + 0x5c,
        ((n_b * pbbb + n_a * pabb) + pbb * w) * negative_k2,
    );
    let mixed = (a_sq * paaa + ((n_a * c2) * n_b) * paab) + b_sq * pabb;
    let mixed = mixed + (((n_a * paa + pab * n_b) * c2 + pa * w) * w);
    store(e, t + 0x60, k3 * mixed);
}

// Typed from 00cec7f0
pub fn internal_inertia_tensor_computer_comp_geometry_aabb(
    e: &mut Engine,
    vertices: Ptr,
    count: i32,
    center: Ptr,
    extent: Ptr,
) {
    zero_vector(e, center.addr());
    zero_vector(e, extent.addr());
    let large = e.mem.u32(LARGE_FLOAT);
    let sign = load_bits(e, SIGN_MASK);
    let mut minimum: Vec4 = [f32::from_bits(large); 4];
    let mut maximum: Vec4 = std::array::from_fn(|lane| f32::from_bits(sign[lane] ^ large));
    for index in 0..count.max(0) as u32 {
        let vector = load_vec(e, vertices.addr().wrapping_add(0x10 * index));
        minimum = std::array::from_fn(|lane| minps(vector[lane], minimum[lane]));
        maximum = std::array::from_fn(|lane| maxps(vector[lane], maximum[lane]));
    }
    if count == 0 {
        return;
    }
    let half: f32 = e.global(HALF_F32);
    let ones = load_vec(e, AABB_ONES);
    let middle: Vec4 =
        std::array::from_fn(|lane| (ones[lane] - half) * minimum[lane] + half * maximum[lane]);
    store_vec(e, center.addr(), middle);
    let size: Vec4 = std::array::from_fn(|lane| maximum[lane] - minimum[lane]);
    store_vec(e, extent.addr(), size);
}

// Typed from 00ced390
pub fn internal_inertia_tensor_computer_comp_volume_integrals(
    e: &mut Engine,
    this: Ptr,
    mesh: Ptr,
    offset: Ptr,
) {
    let (t, mesh) = (this.addr(), mesh.addr());
    for slot in 0..10 {
        store(e, t + 0x64 + 4 * slot, 0.0);
    }
    let count = e.mem.i32(mesh + 0x10);
    if count > 0 {
        let shift = load_vec(e, offset.addr());
        e.with_stack(0x40, |e, frame| {
            let (corners, normal) = (frame.addr(), frame.addr() + 0x30);
            for face in 0..count as u32 {
                let entry = e.mem.u32(mesh + 0xc).wrapping_add(0x10 * face);
                let vertices = e.mem.u32(mesh);
                let [first, second, third] = [0, 4, 8].map(|offset| e.mem.u32(entry + offset));
                let moved = |e: &Engine, index: u32| {
                    let vertex = load_vec(e, vertices.wrapping_add(index << 4));
                    std::array::from_fn::<f32, 4, _>(|lane| vertex[lane] + shift[lane])
                };
                let (v0, v1, v2) = (moved(e, first), moved(e, second), moved(e, third));
                store_vec(e, corners, v0);
                store_vec(e, corners + 0x10, v1);
                store_vec(e, corners + 0x20, v2);
                let edge_1: Vec4 = std::array::from_fn(|lane| v1[lane] - v0[lane]);
                let edge_2: Vec4 = std::array::from_fn(|lane| v2[lane] - v0[lane]);
                let raw = cross(edge_1, edge_2);
                let length = sum3(mul(raw, raw)).sqrt();
                if length > 0.0 {
                    let unit = scaled(raw, crate::native::to_float(1.0 / f64::from(length)));
                    store_vec(e, normal, unit);
                    let [ax, ay, az] = [unit[0].abs(), unit[1].abs(), unit[2].abs()];
                    let axis_c = if ay < ax && az < ax {
                        0
                    } else if ay > az {
                        1
                    } else {
                        2
                    };
                    let axis_a = (axis_c + 1) % 3;
                    let axis_b = (axis_a + 1) % 3;
                    e.mem.set_u32(t + 8, axis_c);
                    e.mem.set_u32(t, axis_a);
                    e.mem.set_u32(t + 4, axis_b);
                    typed_call!(FAMILY,0x00ce_c3d0, crate::havok::scene_ops::hkpinertiatensorcomputer::internal_inertia_tensor_computer_comp_face_integrals(e, this, Ptr::new(corners), Ptr::new(normal)));
                    let selected = if axis_a == 0 {
                        load(e, t + 0x34)
                    } else if axis_b == 0 {
                        load(e, t + 0x38)
                    } else {
                        load(e, t + 0x3c)
                    };
                    accumulate(e, t + 0x64, f64::from(unit[0]) * selected);
                    let lanes = [axis_a, axis_b, axis_c];
                    for (group, base) in [0x68u32, 0x74, 0x80].into_iter().enumerate() {
                        for (position, lane) in lanes.into_iter().enumerate() {
                            let factor = t + 0x40 + 0xc * u32::try_from(group).expect("index fits in a game word") + 4 * u32::try_from(position).expect("index fits in a game word");
                            accumulate(
                                e,
                                t + base + 4 * lane,
                                f64::from(unit[lane as usize]) * load(e, factor),
                            );
                        }
                    }
                }
            }
        });
    }
    let half = e.mem.f64(HALF_D);
    for offset in [0x68, 0x6c, 0x70, 0x80, 0x84, 0x88] {
        store(e, t + offset, load(e, t + offset) * half);
    }
    let three = e.mem.f64(THREE_D);
    for offset in [0x74, 0x78, 0x7c] {
        store(e, t + offset, load(e, t + offset) / three);
    }
}

// Typed from 00ced6b0
pub fn hkp_inertia_tensor_computer_compute_geometry_volume_mass_properties(
    e: &mut Engine,
    geometry: Ptr,
    mass: f32,
    out: Ptr,
) {
    let mass = if mass <= 0.0 { 1.0 } else { mass };
    geometry_volume_mass_properties(e, geometry, mass, out, true);
}

// Typed from 00ced8e0
pub fn hkp_inertia_tensor_computer_compute_geometry_volume_mass_properties_checked(
    e: &mut Engine,
    geometry: Ptr,
    mass: f32,
    out: Ptr,
) -> u32 {
    if mass <= 0.0 {
        return 1;
    }
    u32::from(!geometry_volume_mass_properties(
        e, geometry, mass, out, false,
    ))
}

// Typed from 00cee290
pub fn hkp_inertia_tensor_computer_compute_triangle_surface_mass_properties(
    e: &mut Engine,
    a: Ptr,
    b: Ptr,
    c: Ptr,
    mass: f32,
    thickness: f32,
    out: Ptr,
) -> u32 {
    if mass <= 0.0 || thickness < 0.0 {
        return 1;
    }
    let (pa, pb, pc, out) = (a.addr(), b.addr(), c.addr(), out.addr());
    let [va, vb, vc] = [pa, pb, pc].map(|corner| load_vec(e, corner));
    let normal = cross(sub(vc, vb), sub(va, vb));
    let length = sum3(mul(normal, normal)).sqrt();
    let limit: f32 = e.global(FLAT_LIMIT);
    let third: f32 = e.global(THIRD_F32);
    let centre = scaled(add_lanes(add_lanes(va, vb), vc), third);
    let m = f64::from(x87_quiet(mass));
    e.with_stack(0x140, |e, frame| {
        let base = frame.addr();
        let (g, rows, record) = (base, base + 0x10, base + 0x40);
        let geometry = base + 0xa0;
        store_vec(e, g, centre);
        if limit > thickness {
            let nine = e.mem.f64(NINE_D);
            let f = m / e.mem.f64(TWELVE_D);
            let at = |corner: Vec4, lane: usize| f64::from(corner[lane]);
            let g64 = [0, 1, 2].map(|lane| at(centre, lane));
            let diagonal = |lane: usize| {
                let c9 = g64[lane] * nine;
                let sum = at(va, lane) * at(va, lane) + g64[lane] * c9;
                let sum = sum + at(vb, lane) * at(vb, lane);
                let sum = sum + at(vc, lane) * at(vc, lane);
                f64::from(crate::native::to_float(sum * f))
            };
            let (ixx, iyy, izz) = (diagonal(0), diagonal(1), diagonal(2));
            let c9x = g64[0] * nine;
            let c9y = g64[1] * nine;
            let xy = (at(va, 0) * at(va, 1) + g64[1] * c9x) + at(vb, 0) * at(vb, 1);
            let xy = xy + at(vc, 1) * at(vc, 0);
            let xz = (at(va, 0) * at(va, 2) + c9x * g64[2]) + at(vb, 0) * at(vb, 2);
            let xz = xz + at(vc, 2) * at(vc, 0);
            let yz = (at(va, 2) * at(va, 1) + g64[2] * c9y) + at(vb, 2) * at(vb, 1);
            let yz = yz + at(vc, 2) * at(vc, 1);
            let xy = -f64::from(crate::native::to_float(xy * f));
            let xz = -f64::from(crate::native::to_float(xz * f));
            let yz = -f64::from(crate::native::to_float(yz * f));
            let xx = izz + iyy;
            let yy = izz + ixx;
            let zz = ixx + iyy;
            write_symmetric(e, rows, [xx, yy, zz], [xy, xz, yz]);
            e.call(0x00ce_be80, &args![g,
                x87_quiet(mass),
                rows,]);
            finish_surface(e, out, mass, thickness, length, g, rows);
        } else if limit > length {
            let g64 = [0, 1, 2].map(|lane| f64::from(centre[lane]));
            let [gx2, gy2, gz2] = g64.map(|value| value * value);
            let xx = (gy2 + gz2) * m;
            let yy = (gz2 + gx2) * m;
            let zz = (gy2 + gx2) * m;
            let negative = f64::from(crate::native::to_float(-m));
            let xy = (g64[1] * g64[0]) * negative;
            let xz = (g64[0] * g64[2]) * negative;
            let yz = (g64[2] * g64[1]) * negative;
            let round = |value: f64| f64::from(crate::native::to_float(value));
            write_symmetric(
                e,
                rows,
                [round(xx), round(yy), round(zz)],
                [round(xy), round(xz), round(yz)],
            );
            finish_surface(e, out, mass, thickness, length, g, rows);
        } else {
            let direction = normalised(e, normal);
            let half = crate::native::to_float(f64::from(thickness) * e.mem.f64(HALF_D));
            let lower = crate::native::to_float(-e.mem.f64(HALF_D) * f64::from(thickness));
            let corners = [va, vb, vc];
            let scratch = base + 0xc0;
            let vertices = base + 0xd0;
            typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
            for (index, corner) in corners.into_iter().enumerate() {
                for (step, shift) in [half, lower].into_iter().enumerate() {
                    let moved: Vec4 = std::array::from_fn(|lane| {
                        let offset = shift * direction[lane];
                        offset + corner[lane]
                    });
                    store_vec(
                        e,
                        vertices + 0x20 * u32::try_from(index).expect("index fits in a game word") + 0x10 * u32::try_from(step).expect("index fits in a game word"),
                        moved,
                    );
                }
            }
            let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
            let allocator = e.mem.u32(router + 0x10);
            e.mem.set_u32(geometry + 8, 0x8000_0000);
            e.mem.set_u32(geometry + 0x14, 0x8000_0000);
            e.mem.set_i32(scratch, 6 << 4);
            let data = e.vcall(allocator, 0xc, &args![scratch]).u32();
            e.mem.set_u32(geometry, data);
            let granted = e.mem.i32(scratch);
            let capacity = (granted + ((granted >> 31) & 0xf)) >> 4;
            e.mem.set_i32(geometry + 8, capacity);
            e.mem.set_u32(geometry + 4, 6);
            for index in 0..6u32 {
                copy_vec(e, vertices + 0x10 * index, data + 0x10 * index);
            }
            for corners in SLAB_TRIANGLES {
                push_triangle(e, geometry + 0xc, corners);
            }
            typed_call!(FAMILY,0x00ce_d6b0, crate::havok::scene_ops::hkpinertiatensorcomputer::hkp_inertia_tensor_computer_compute_geometry_volume_mass_properties(e, Ptr::new(geometry), x87_quiet(mass), Ptr::new(record)));
            e.call(GEOMETRY_DESTRUCT, &args![geometry]);
            copy_vec(e, record + CENTRE, g);
            for row in 0..3 {
                copy_vec(e, record + INERTIA + 0x10 * row, rows + 0x10 * row);
            }
            typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
            finish_surface(e, out, mass, thickness, length, g, rows);
        }
    });
    0
}
