use crate::havok::quiet;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
const HALF_D: u32 = 0x0101_1588;
const IDENTITY_ROWS: [Vec4; 3] = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
];
const INERTIA: u32 = 0x20;
const MINUS_THREE_EIGHTHS_D: u32 = 0x010c_bf60;
const PI_D: u32 = 0x0101_ff40;
const SPHERE_VOLUME_FACTOR: u32 = 0x010c_bf40;
const THREE_EIGHTHS_D: u32 = 0x010c_bf68;
fn cylinder_diagonal(e: &mut Engine, r: f32, length: f32) -> (f64, f64) {
    let r2 = f64::from(r) * f64::from(r);
    let l = f64::from(length);
    let thick = ((l * (l * e.mem.f64(HALF_D))) * e.mem.f64(HALF_D)) / e.mem.f64(THREE_D);
    (
        f64::from(crate::native::to_float(thick + r2 * e.mem.f64(QUARTER_D))),
        f64::from(crate::native::to_float(r2 * e.mem.f64(HALF_D))),
    )
}
fn fill_element(
    e: &mut Engine,
    slot: u32,
    (volume, mass): (f32, f32),
    centre: Vec4,
    rows: u32,
    (rotation, translation): ([Vec4; 3], Vec4),
) {
    e.mem.set_f32(slot + VOLUME, quiet(volume));
    e.mem.set_f32(slot + MASS, quiet(mass));
    store_vec(e, slot + CENTRE, centre);
    for row in 0..3 {
        copy_vec(e, rows + 0x10 * row, slot + INERTIA + 0x10 * row);
        store_vec(e, slot + 0x50 + 0x10 * row, rotation[row as usize]);
    }
    store_vec(e, slot + 0x80, translation);
}
fn push_element(e: &mut Engine, array: u32) -> u32 {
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
                ELEMENT as i32
            )
        );
    }
    let size = e.mem.u32(array + 4);
    e.mem.set_u32(array + 4, size + 1);
    e.mem.u32(array).wrapping_add(size.wrapping_mul(ELEMENT))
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
fn rotation_from(e: &mut Engine, scratch: u32, up: Vec4, direction: Vec4) -> [Vec4; 3] {
    let dot = sum3(mul(up, direction));
    let limit = e.mem.f64(NEARLY_ONE_D);
    if f64::from(quiet(dot).abs()) < limit {
        let axis = normalised(e, cross(up, direction));
        store_vec(e, scratch + 0x10, axis);
        let angle = crate::native::to_float(f64::from(typed_call!(
            FAMILY,
            0x00c7_4a70,
            crate::havok::maths::acos(e, dot)
        )));
        typed_call!(
            FAMILY,
            0x00cb_2450,
            crate::havok::world::set_axis_angle(
                e,
                Ptr::new(scratch),
                Ptr::new(scratch + 0x10),
                angle
            )
        );
        typed_call!(
            FAMILY,
            0x00cb_2d90,
            crate::havok::maths::rotation_from_quaternion(
                e,
                Ptr::new(scratch + 0x20),
                Ptr::new(scratch)
            )
        );
        [0, 1, 2].map(|row| load_vec(e, scratch + 0x20 + 0x10 * row))
    } else {
        IDENTITY_ROWS
    }
}
fn scale_rows(e: &mut Engine, matrix: u32, factor: f32) {
    e.with_stack(0x10, |e, vector| {
        store_vec(e, vector.addr(), [factor, 0.0, 0.0, 0.0]);
        typed_call!(
            FAMILY,
            0x00cd_4c70,
            crate::havok::sdk::hkmatrix3::columns_scaled_by_lane_zero_of_a_vector(
                e,
                Ptr::new(matrix),
                vector
            )
        );
    });
}
fn store(e: &mut Engine, addr: u32, value: f64) {
    e.mem.set_f32(addr, crate::native::to_float(value));
}
fn zero_vector(e: &mut Engine, addr: u32) {
    store_vec(e, addr, [0.0; 4]);
}
const CENTRE: u32 = 0x10;
const ELEMENT: u32 = 0x90;
const MASS: u32 = 4;
const NEARLY_ONE_D: u32 = 0x010c_bf70;
const QUARTER_D: u32 = 0x0102_90b0;
const THREE_D: u32 = 0x0102_1928;
const VOLUME: u32 = 0;
fn add_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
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
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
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
fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}
const HALF_F32: u32 = 0x0101_6248;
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
fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[((imm >> shift) & 3) as usize];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}
const CYLINDER_UP: u32 = 0x0126_8390;
const SET_TRANSFORMED_POS: u32 = TRANSFORM_POINT;
const SPHERE_CONSTRUCT: u32 = 0x00cd_8160;
const TRIANGLE_THICKNESS: u32 = 0x00c9_8210;
fn merge_leaf(e: &mut Engine, leaf: u32, transform: u32, out: u32) {
    let volume = e.mem.f32(leaf + VOLUME);
    if volume == 0.0 {
        return;
    }
    typed_call!(FAMILY,0x00ce_bfd0, crate::havok::numeric_ops::hkpinertiatensorcomputer::scaling_a_record_scales_its_mass_and_rows(e, Ptr::new(leaf), quiet(volume)));
    e.with_stack(0x130, |e, frame| {
        let array = frame.addr();
        e.mem.set_u32(array, array + 0x10);
        e.mem.set_u32(array + 8, 0x8000_0002);
        let slot = push_element(e, array);
        typed_call!(FAMILY,0x00cf_0820, crate::havok::utility_ops::hkpinertiatensorcomputer::a_record_is_copied_with_signalling_floats_quieted(e, Ptr::new(slot), Ptr::new(out)));
        for row in 0..3 {
            store_vec(
                e,
                slot + 0x50 + 0x10 * row,
                IDENTITY_TRANSFORM.0[row as usize],
            );
        }
        store_vec(e, slot + 0x80, IDENTITY_TRANSFORM.1);
        let slot = push_element(e, array);
        typed_call!(FAMILY,0x00cf_0820, crate::havok::utility_ops::hkpinertiatensorcomputer::a_record_is_copied_with_signalling_floats_quieted(e, Ptr::new(slot), Ptr::new(leaf)));
        for row in 0..4 {
            copy_vec(e, transform + 0x10 * row, slot + 0x50 + 0x10 * row);
        }
        typed_call!(FAMILY,0x00ce_d090, crate::havok::numeric_ops::hkpinertiatensorcomputer::hkp_inertia_tensor_computer_combine_mass_properties(e, Ptr::new(array), Ptr::new(out)));
        release_array(e, array, 0);
    });
}
const IDENTITY_TRANSFORM: ([Vec4; 3], Vec4) = (IDENTITY_ROWS, [0.0; 4]);
const TRANSFORM_POINT: u32 = 0x00c7_f640;
const RETRY_PARAMETER: u32 = 0x0101_3ea4;
// Typed from 00ceeca0
pub fn hkp_inertia_tensor_computer_compute_capsule_volume_mass_properties(
    e: &mut Engine,
    a: Ptr,
    b: Ptr,
    radius: f32,
    mass: f32,
    out: Ptr,
) -> u32 {
    if mass <= 0.0 || radius <= 0.0 {
        return 1;
    }
    let (pa, pb, out) = (a.addr(), b.addr(), out.addr());
    let (va, vb) = (load_vec(e, pa), load_vec(e, pb));
    let direction = sub(vb, va);
    let length = sum3(mul(direction, direction)).sqrt();
    e.with_stack(0x300, |e, frame| {
        let base = frame.addr();
        let (array, scratch, rows, midpoint) = (base, base + 0x10, base + 0x30, base + 0x60);
        let (offset, record, temp, buffer) = (base + 0x70, base + 0x80, base + 0xd0, base + 0x110);
        let up: Vec4 = [0.0, 0.0, 1.0, 0.0];
        let rotation = if length > 0.0 {
            rotation_from(e, scratch, up, normalised(e, direction))
        } else {
            IDENTITY_ROWS
        };
        for (index, row) in rotation.into_iter().enumerate() {
            store_vec(e, rows + 0x10 * u32::try_from(index).expect("index fits in a game word"), row);
        }
        let half: f32 = e.global(HALF_F32);
        let sum = add_lanes(va, vb);
        let mid: Vec4 = std::array::from_fn(|lane| half * sum[lane]);
        store_vec(e, midpoint, mid);
        e.mem.set_u32(array, buffer);
        e.mem.set_u32(array + 8, 0x8000_0003);
        let (r, l, m) = (f64::from(radius), f64::from(length), f64::from(mass));
        let sphere_volume = crate::native::to_float(((r * e.mem.f64(SPHERE_VOLUME_FACTOR)) * r) * r);
        let cylinder_volume = crate::native::to_float(((r * e.mem.f64(PI_D)) * r) * l);
        let total = crate::native::to_float(f64::from(cylinder_volume) + f64::from(sphere_volume));
        let sphere_mass = crate::native::to_float((f64::from(sphere_volume) * m) / f64::from(total));
        let cylinder_mass = crate::native::to_float((f64::from(cylinder_volume) * m) / f64::from(total));
        // The cylinder.
        let slot = push_element(e, array);
        let (ip, ip_z) = cylinder_diagonal(e, radius, length);
        for row in 0..3 {
            zero_vector(e, temp + 0x10 * row);
        }
        store(e, temp, ip);
        store(e, temp + 0x14, ip);
        store(e, temp + 0x28, ip_z);
        scale_rows(e, temp, cylinder_mass);
        fill_element(
            e,
            slot,
            (cylinder_volume, cylinder_mass),
            [0.0; 4],
            temp,
            (rotation, mid),
        );
        // The two hemispheres.
        let half_mass = crate::native::to_float(f64::from(sphere_mass) * e.mem.f64(HALF_D));
        let half_volume = crate::native::to_float(f64::from(sphere_volume) * e.mem.f64(HALF_D));
        let half_length = l * e.mem.f64(HALF_D);
        // The signed half length along the axis and the double giving the centre of mass.
        let hemispheres = [
            (crate::native::to_float(half_length), THREE_EIGHTHS_D),
            (crate::native::to_float(-half_length), MINUS_THREE_EIGHTHS_D),
        ];
        for (half, centre_factor) in hemispheres {
            store_vec(e, offset, [0.0, 0.0, half, 0.0]);
            typed_call!(FAMILY,0x00c7_f700, crate::havok::maths::set_rotated_dir(e, Ptr::new(offset), Ptr::new(rows), Ptr::new(offset)));
            let moved = load_vec(e, offset);
            let centre_z = crate::native::to_float(f64::from(radius) * e.mem.f64(centre_factor));
            let translation: Vec4 = std::array::from_fn(|lane| mid[lane] + moved[lane]);
            for row in 0..3 {
                zero_vector(e, record + INERTIA + 0x10 * row);
            }
            typed_call!(FAMILY,0x00ce_ba60, crate::havok::scene_ops::hkpinertiatensorcomputer::hkp_inertia_tensor_computer_compute_sphere_volume_mass_properties(e, radius, sphere_mass, Ptr::new(record)));
            for row in 0..3 {
                copy_vec(e, record + INERTIA + 0x10 * row, temp + 0x10 * row);
            }
            scale_rows(e, temp, 0.5);
            let centre: Vec4 = [0.0, 0.0, centre_z, 0.0];
            store_vec(e, scratch, centre);
            typed_call!(FAMILY,0x00ce_be80, crate::havok::numeric_ops::hkpinertiatensorcomputer::hkp_inertia_tensor_computer_shift_inertia_to_com(e, Ptr::new(scratch), half_mass, Ptr::new(temp)));
            let slot = push_element(e, array);
            fill_element(
                e,
                slot,
                (half_volume, half_mass),
                centre,
                temp,
                (rotation, translation),
            );
        }
        typed_call!(FAMILY,0x00ce_d090, crate::havok::numeric_ops::hkpinertiatensorcomputer::hkp_inertia_tensor_computer_combine_mass_properties(e, Ptr::new(array), Ptr::new(out)));
        release_array(e, array, 0);
    });
    0
}

// Typed from 00cef6d0
pub fn hkp_inertia_tensor_computer_compute_cylinder_volume_mass_properties(
    e: &mut Engine,
    a: Ptr,
    b: Ptr,
    radius: f32,
    mass: f32,
    out: Ptr,
) -> u32 {
    if mass <= 0.0 || radius <= 0.0 {
        return 1;
    }
    let (pa, pb, out) = (a.addr(), b.addr(), out.addr());
    let (va, vb) = (load_vec(e, pa), load_vec(e, pb));
    let direction = sub(vb, va);
    let length = sum3(mul(direction, direction)).sqrt();
    if length <= 0.0 || length.is_nan() {
        return 1;
    }
    e.with_stack(0x1c0, |e, frame| {
        let base = frame.addr();
        let (array, scratch, rows, buffer) = (base, base + 0x10, base + 0x30, base + 0x60);
        let up = load_vec(e, CYLINDER_UP);
        let rotation = rotation_from(e, scratch, up, normalised(e, direction));
        let half: f32 = e.global(HALF_F32);
        let sum = add_lanes(va, vb);
        let mid: Vec4 = std::array::from_fn(|lane| half * sum[lane]);
        let (r, l) = (f64::from(radius), f64::from(length));
        let volume = crate::native::to_float(((r * e.mem.f64(PI_D)) * r) * l);
        let mass_q = quiet(mass);
        e.mem.set_u32(array, buffer);
        e.mem.set_u32(array + 8, 0x8000_0001);
        let slot = push_element(e, array);
        for row in 0..3 {
            zero_vector(e, rows + 0x10 * row);
        }
        let (ip, ip_z) = cylinder_diagonal(e, radius, length);
        store(e, rows, ip);
        store(e, rows + 0x14, ip);
        store(e, rows + 0x28, ip_z);
        scale_rows(e, rows, mass_q);
        fill_element(e, slot, (volume, mass_q), [0.0; 4], rows, (rotation, mid));
        typed_call!(FAMILY,0x00ce_d090, crate::havok::numeric_ops::hkpinertiatensorcomputer::hkp_inertia_tensor_computer_combine_mass_properties(e, Ptr::new(array), Ptr::new(out)));
        release_array(e, array, 0);
    });
    0
}

// Typed from 00ceff00
pub fn compute_recursive_shape_volume_mass_properties(
    e: &mut Engine,
    shape: Ptr,
    transform: Ptr,
    param3: f32,
    out: Ptr,
) {
    visit_compute_recursive_shape_volume_mass_properties(e, shape, transform, param3, out)
}

fn visit_compute_recursive_shape_volume_mass_properties(
    e: &mut Engine,
    shape: Ptr,
    transform: Ptr,
    param3: f32,
    out: Ptr,
) {
    let (shape, transform, out) = (shape.addr(), transform.addr(), out.addr());
    let kind = e.mem.u32(shape + 0xc);
    if kind == 0 || kind > 28 {
        return;
    }
    // The compiler's switch on the shape type: the case of each type 1 to 28; the cases 12 and 13
    // do nothing.
    let case = match kind {
        1 => 0,
        2 => 1,
        3 => 2,
        4 => 3,
        5 => 4,
        6 => 5,
        7..=10 | 14 | 22..=23 => 6,
        11 => 7,
        12 => 8,
        13 | 16..=20 | 24..=26 => 13,
        15 => 9,
        21 => 10,
        27 => 11,
        28 => 12,
        _ => unreachable!(),
    };
    // The exe's frame is 0x320 bytes and its child-shape buffer the last 0x200 of them; the
    // locals of the other cases share that room, as no case uses both.
    e.with_stack(0x320, |e, frame| {
        let base = frame.addr();
        let (leaf, first, second, third) = (base, base + 0x50, base + 0x60, base + 0x70);
        let (array, source, sphere) = (base + 0x90, base + 0xa0, base + 0xb0);
        let (local, result, copy) = (base + 0x100, base + 0x140, base + 0x180);
        let buffer = base + 0x120;
        let rho = e.mem.f32(shape + 0x10);
        match case {
            0 => {
                typed_call!(FAMILY,0x00ce_ba60, crate::havok::scene_ops::hkpinertiatensorcomputer::hkp_inertia_tensor_computer_compute_sphere_volume_mass_properties(e, rho, 1.0f32, Ptr::new(leaf)));
            }
            1 => {
                let radius = quiet(rho);
                let (a, b) = (load_vec(e, shape + 0x20), load_vec(e, shape + 0x30));
                let unit = normalised(e, sub(b, a));
                let along = scaled(unit, radius);
                store_vec(e, first, sub(a, along));
                store_vec(e, second, add_lanes(along, b));
                let core = f64::from(typed_call!(FAMILY,0x00d5_71a0, crate::havok::sdk::hkpcylindershape::hkp_cylinder_shape_get_cylinder_radius(e, Ptr::new(shape))));
                let grown = crate::native::to_float(core + f64::from(radius));
                typed_call!(FAMILY,0x00ce_f6d0, crate::havok::shape_mass_ops::hkpinertiatensorcomputer::hkp_inertia_tensor_computer_compute_cylinder_volume_mass_properties(e, Ptr::new(first), Ptr::new(second), grown, 1.0f32, Ptr::new(leaf)));
            }
            2 => {
                for (slot, offset) in [(first, 0x20), (second, 0x30), (third, 0x40)] {
                    copy_vec(e, shape + offset, slot);
                }
                let thickness = crate::native::to_float(e
                    .call(
                        TRIANGLE_THICKNESS,
                        &args![quiet(rho), quiet(param3)],
                    )
                    .f64());
                typed_call!(FAMILY,0x00ce_e290, crate::havok::scene_ops::hkpinertiatensorcomputer::hkp_inertia_tensor_computer_compute_triangle_surface_mass_properties(e, Ptr::new(first), Ptr::new(second), Ptr::new(third), 1.0f32, thickness, Ptr::new(leaf)));
            }
            3 => {
                let half = load_vec(e, shape + 0x20);
                store_vec(e, first, std::array::from_fn(|lane| rho + half[lane]));
                typed_call!(FAMILY,0x00ce_baf0, crate::havok::numeric_ops::hkpinertiatensorcomputer::hkp_inertia_tensor_computer_compute_box_volume_mass_properties(e, Ptr::new(first), 1.0f32, Ptr::new(leaf)));
            }
            4 => {
                typed_call!(FAMILY,0x00ce_eca0, crate::havok::shape_mass_ops::hkpinertiatensorcomputer::hkp_inertia_tensor_computer_compute_capsule_volume_mass_properties(e, Ptr::<()>::new(shape + 0x20), Ptr::<()>::new(shape + 0x30), rho, 1.0f32, Ptr::new(leaf)));
            }
            5 => {
                e.mem.set_u32(array + 8, 0x8000_0000);
                typed_call!(FAMILY,0x00d5_9200, crate::havok::dispatch_ops::hkpconvexverticesshape::hkp_convex_vertices_shape_get_original_vertices(e, Ptr::new(shape), Ptr::new(array)));
                e.mem.set_u32(source, e.mem.u32(array));
                e.mem.set_u32(source + 4, e.mem.u32(array + 4));
                e.mem.set_u32(source + 8, 0x10);
                typed_call!(FAMILY,0x00ce_bbb0, crate::havok::numeric_ops::hkpinertiatensorcomputer::hkp_inertia_tensor_computer_compute_convex_hull_mass_properties(e, Ptr::new(source), rho, Ptr::new(leaf)));
                release_array(e, array, 4);
            }
            6 => {
                let container = e.vcall(shape, 0x10, &args![]).u32();
                let mut key = e.vcall(container, 8, &args![]).u32();
                while key != u32::MAX {
                    let child = e.vcall(container, 0x14, &args![key, buffer]).u32();
                    if child != 0 {
                        visit_compute_recursive_shape_volume_mass_properties(
                            e,
                            Ptr::new(child),
                            Ptr::new(transform),
                            param3,
                            Ptr::new(out),
                        );
                    }
                    key = e.vcall(container, 0xc, &args![key]).u32();
                }
                return;
            }
            7 => {
                for (row, vector) in IDENTITY_ROWS.into_iter().enumerate() {
                    store_vec(e, local + 0x10 * u32::try_from(row).expect("index fits in a game word"), vector);
                }
                copy_vec(e, shape + 0x20, local + 0x30);
                typed_call!(FAMILY,0x00cb_2240, crate::havok::maths::set_mul(e, Ptr::new(result), Ptr::new(transform), Ptr::new(local)));
                let child = e.mem.u32(shape + 0x18);
                visit_compute_recursive_shape_volume_mass_properties(
                    e,
                    Ptr::new(child),
                    Ptr::new(result),
                    param3,
                    Ptr::new(out),
                );
                return;
            }
            8 | 9 => {
                let (placement, child) = if case == 8 {
                    (0x20, 0x18)
                } else {
                    (0x30, 0x14)
                };
                typed_call!(FAMILY,0x00cb_2240, crate::havok::maths::set_mul(e, Ptr::new(result), Ptr::new(transform), Ptr::new(shape + placement)));
                let child = e.mem.u32(shape + child);
                visit_compute_recursive_shape_volume_mass_properties(
                    e,
                    Ptr::new(child),
                    Ptr::new(result),
                    param3,
                    Ptr::new(out),
                );
                return;
            }
            10 => {
                for index in 0..e.mem.i32(shape + 0x10) {
                    let entry = shape + 0x20 + 0x10 * index as u32;
                    for row in 0..4 {
                        copy_vec(e, transform + 0x10 * row, copy + 0x10 * row);
                    }
                    e.call(SET_TRANSFORMED_POS, &args![copy + 0x30, copy, entry]);
                    let radius = e.mem.f32(entry + 0xc);
                    e.call(SPHERE_CONSTRUCT, &args![sphere, radius]);
                    visit_compute_recursive_shape_volume_mass_properties(
                        e,
                        Ptr::new(sphere),
                        Ptr::new(copy),
                        param3,
                        Ptr::new(out),
                    );
                }
                return;
            }
            11 => {
                let child = e.mem.u32(shape + 0x18);
                visit_compute_recursive_shape_volume_mass_properties(
                    e,
                    Ptr::new(child),
                    Ptr::new(transform),
                    param3,
                    Ptr::new(out),
                );
                return;
            }
            _ => return,
        }
        merge_leaf(e, leaf, transform, out);
    });
}

// Typed from 00cf0690
pub fn hkp_inertia_tensor_computer_compute_shape_volume_mass_properties(
    e: &mut Engine,
    shape: Ptr,
    mass: f32,
    out: Ptr,
) {
    let out = out.addr();
    e.with_stack(0xa0, |e, frame| {
        let record = frame.addr();
        let transform = record + 0x50;
        for (row, vector) in IDENTITY_ROWS.into_iter().enumerate() {
            store_vec(e, transform + 0x10 * u32::try_from(row).expect("index fits in a game word"), vector);
        }
        typed_call!(FAMILY,0x00ce_ff00, crate::havok::shape_mass_ops::hkpinertiatensorcomputer::compute_recursive_shape_volume_mass_properties(e, shape, Ptr::new(transform), 0.0f32, Ptr::new(record)));
        if e.mem.f32(record + VOLUME) == 0.0 {
            let retry: f32 = e.global(RETRY_PARAMETER);
            typed_call!(FAMILY,0x00ce_ff00, crate::havok::shape_mass_ops::hkpinertiatensorcomputer::compute_recursive_shape_volume_mass_properties(e, shape, Ptr::new(transform), retry, Ptr::new(record)));
            if e.mem.f32(record + VOLUME) == 0.0 {
                return;
            }
        }
        let scale = crate::native::to_float(f64::from(mass) / f64::from(e.mem.f32(record + VOLUME)));
        typed_call!(FAMILY,0x00ce_bfd0, crate::havok::numeric_ops::hkpinertiatensorcomputer::scaling_a_record_scales_its_mass_and_rows(e, Ptr::new(record), scale));
        typed_call!(FAMILY,0x00cf_0820, crate::havok::utility_ops::hkpinertiatensorcomputer::a_record_is_copied_with_signalling_floats_quieted(e, Ptr::new(out), Ptr::new(record)));
    });
}

// Typed from 00cf07a0
pub fn hkp_inertia_tensor_computer_set_shape_volume_mass_properties(
    e: &mut Engine,
    shape: Ptr,
    mass: f32,
    cinfo: Ptr,
) {
    let cinfo = cinfo.addr();
    e.with_stack(0x50, |e, frame| {
        let record = frame.addr();
        typed_call!(FAMILY,0x00cf_0690, crate::havok::shape_mass_ops::hkpinertiatensorcomputer::hkp_inertia_tensor_computer_compute_shape_volume_mass_properties(e, shape, quiet(mass), Ptr::new(record)));
        e.mem
            .set_f32(cinfo + 0x90, quiet(e.mem.f32(record + MASS)));
        copy_vec(e, record + CENTRE, cinfo + 0x80);
        for row in 0..3 {
            copy_vec(e, record + INERTIA + 0x10 * row, cinfo + 0x50 + 0x10 * row);
        }
    });
}
