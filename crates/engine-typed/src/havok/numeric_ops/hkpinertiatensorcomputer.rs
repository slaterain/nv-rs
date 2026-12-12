use super::{load_vec, store_vec, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CENTRE: u32 = 0x10;
const EIGHT: u32 = 0x0102_40b0;
const INERTIA: u32 = 0x20;
const MASS: u32 = 4;
const THIRD: u32 = 0x0109_9ee0;
const VOLUME: u32 = 0;
fn rounded(value: f64) -> f64 {
    f64::from(crate::native::to_float(value))
}
fn store(e: &mut Engine, addr: u32, value: f64) {
    e.mem.set_f32(addr, crate::native::to_float(value));
}
fn zero_vector(e: &mut Engine, addr: u32) {
    store_vec(e, addr, [0.0; 4]);
}

type Vec4 = [f32; 4];
const FIVE_D: u32 = 0x0102_0998;
const FOUR_PI_D: u32 = 0x010c_bf50;
const HULL_CONSTRUCT: u32 = 0x00d7_6ca0;
const MARGIN_SEED: u32 = 0x011b_153c;
const MINIMUM_VOLUME_D: u32 = 0x010c_bf48;
const ONE_D: u32 = 0x0101_2070;
const THREE_D: u32 = 0x0102_1928;
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
fn load(e: &Engine, addr: u32) -> f64 {
    f64::from(e.mem.f32(addr))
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
fn shift_to_centre(e: &mut Engine, a: u32, p: f64, m: u32) {
    let (fadd, fsub, fmul) = (x87_add, x87_sub, x87_mul);
    let ld = |e: &Engine, addr: u32| x87_load32(e.mem.u32(addr));
    let mem = |e: &Engine, addr: u32| x87_m32(e.mem.u32(addr));
    let square = |e: &Engine, addr: u32| fmul(ld(e, addr), ld(e, addr));
    let sum = fadd(square(e, a + 8), square(e, a + 4));
    store(e, m, fsub(ld(e, m), fmul(sum, p)));
    let sum = fadd(square(e, a + 8), square(e, a));
    store(e, m + 0x14, fsub(mem(e, m + 0x14), fmul(sum, p)));
    let sum = fadd(square(e, a + 4), square(e, a));
    store(e, m + 0x28, fsub(mem(e, m + 0x28), fmul(sum, p)));
    let product = fmul(fmul(ld(e, a), p), mem(e, a + 4));
    let xy = rounded(fadd(product, mem(e, m + 4)));
    store(e, m + 4, xy);
    store(e, m + 0x10, xy);
    let product = fmul(fmul(p, mem(e, a + 4)), mem(e, a + 8));
    let yz = rounded(fadd(product, mem(e, m + 0x18)));
    store(e, m + 0x18, yz);
    store(e, m + 0x24, yz);
    let product = fmul(fmul(p, mem(e, a + 8)), mem(e, a));
    let zx = rounded(fadd(product, mem(e, m + 0x20)));
    store(e, m + 0x20, zx);
    store(e, m + 8, zx);
}
fn scaled(v: Vec4, scale: f32) -> Vec4 {
    zip_with([scale; 4], v, |s, c| s * c)
}

const SPHERE_VOLUME_FACTOR: u32 = 0x010c_bf40;
fn subtract_record(e: &mut Engine, outer: u32, hollow: u32, out: u32) {
    zero_vector(e, out + CENTRE);
    e.call(COPY_ROWS, &args![out + INERTIA, outer + INERTIA]);
    typed_call!(
        FAMILY,
        0x00cd_5180,
        crate::havok::state_ops::hkmatrix3::hk_matrix3_sub(
            e,
            Ptr::new(out + INERTIA),
            Ptr::new(hollow + INERTIA)
        )
    );
    store(
        e,
        out + MASS,
        load(e, outer + MASS) - load(e, hollow + MASS),
    );
    store(
        e,
        out + VOLUME,
        load(e, outer + VOLUME) - load(e, hollow + VOLUME),
    );
}
const COPY_ROWS: u32 = 0x00c6_cd00;

const FLAT_LIMIT: u32 = 0x0107_18c0;
const HALF_D: u32 = 0x0101_1588;
const TINY_AREA: u32 = 0x010c_bf78;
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
fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[((imm >> shift) & 3) as usize];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}
// Typed from 00cebaf0
pub fn hkp_inertia_tensor_computer_compute_box_volume_mass_properties(
    e: &mut Engine,
    half_extents: Ptr,
    mass: f32,
    out: Ptr,
) -> u32 {
    if mass <= 0.0 {
        return 1;
    }
    let (h, out) = (half_extents.addr(), out.addr());
    let [x, y, z] = [0, 4, 8].map(|offset| f64::from(x87_quiet(e.mem.f32(h + offset))));
    let m = rounded(rounded(e.mem.f64(THIRD) * f64::from(mass)));
    for row in 0..3 {
        zero_vector(e, out + INERTIA + 0x10 * row);
    }
    zero_vector(e, out + CENTRE);
    // The x87 stack code, with the x87 choice of NaN.
    let (fadd, fmul) = (x87_add, x87_mul);
    store(e, out + 0x20, fmul(fadd(fmul(y, y), fmul(z, z)), m));
    store(e, out + 0x34, fmul(fadd(fmul(z, z), fmul(x, x)), m));
    store(e, out + 0x48, fmul(fadd(fmul(y, y), fmul(x, x)), m));
    let eight = e.mem.f64(EIGHT);
    store(e, out + VOLUME, fmul(fmul(z, fmul(y, x)), eight));
    e.mem.set_f32(out + MASS, x87_quiet(mass));
    0
}

// Typed from 00cebbb0
pub fn hkp_inertia_tensor_computer_compute_convex_hull_mass_properties(
    e: &mut Engine,
    source: Ptr,
    radius: f32,
    out: Ptr,
) -> u32 {
    let (source, out) = (source.addr(), out.addr());
    e.with_stack(0x90, |e, frame| {
        let hull = frame.addr();
        let config = hull + 0x40;
        let vector = hull + 0x70;
        e.call(HULL_CONSTRUCT, &args![hull]);
        typed_call!(
            FAMILY,
            0x00d7_4d40,
            crate::havok::dispatch_ops::hkgpconvexhull::hkgp_convex_hull_build_config_build_config(
                e,
                Ptr::new(config)
            )
        );
        e.mem.set_u8(config, 1);
        typed_call!(
            FAMILY,
            0x00d7_7200,
            crate::havok::agent_ops::hkgpconvexhull::hkgp_convex_hull_build_ov2(
                e,
                Ptr::new(hull),
                Ptr::new(source),
                Ptr::new(config)
            )
        );
        if typed_call!(
            FAMILY,
            0x00d7_4e10,
            crate::havok::dispatch_ops::hkgpconvexhull::hkgp_convex_hull_get_dimensions(
                e,
                Ptr::new(hull)
            )
        ) as u32
            == u32::MAX
        {
            typed_call!(
                FAMILY,
                0x00d7_6940,
                crate::havok::link_ops::hkgpconvexhull::hkgp_convex_hull_destruct(
                    e,
                    Ptr::new(hull)
                )
            );
            return 1;
        }
        let mut margin =
            crate::native::to_float(f64::from(e.global::<f32>(MARGIN_SEED)) / e.mem.f64(FIVE_D));
        let mut surplus = 0.0f32;
        if typed_call!(
            FAMILY,
            0x00d7_4e10,
            crate::havok::dispatch_ops::hkgpconvexhull::hkgp_convex_hull_get_dimensions(
                e,
                Ptr::new(hull)
            )
        ) as u32
            == 3
        {
            typed_call!(
                FAMILY,
                0x00d7_62f0,
                crate::havok::link_ops::hkgpconvexhull::hkgp_convex_hull_build_mass_properties(
                    e,
                    Ptr::new(hull)
                )
            );
            if 0.0 < radius {
                let area = f64::from(typed_call!(
                    FAMILY,
                    0x00d7_5390,
                    crate::havok::dispatch_ops::hkgpconvexhull::hkgp_convex_hull_get_surface_area(
                        e,
                        Ptr::new(hull)
                    )
                ));
                let r = f64::from(radius);
                let shell = crate::native::to_float(area * r);
                let ball = r * ((r * e.mem.f64(FOUR_PI_D)) * r);
                surplus = crate::native::to_float(f64::from(shell) + ball / e.mem.f64(THREE_D));
            }
        }
        loop {
            let rebuild = if typed_call!(
                FAMILY,
                0x00d7_4e10,
                crate::havok::dispatch_ops::hkgpconvexhull::hkgp_convex_hull_get_dimensions(
                    e,
                    Ptr::new(hull)
                )
            ) as u32
                == 3
            {
                f64::from(typed_call!(
                    FAMILY,
                    0x00d7_52e0,
                    crate::havok::dispatch_ops::hkgpconvexhull::hkgp_convex_hull_get_volume(
                        e,
                        Ptr::new(hull)
                    )
                )) < e.mem.f64(MINIMUM_VOLUME_D)
            } else {
                true
            };
            if !rebuild {
                break;
            }
            typed_call!(
                FAMILY,
                0x00d7_7200,
                crate::havok::agent_ops::hkgpconvexhull::hkgp_convex_hull_build_ov2(
                    e,
                    Ptr::new(hull),
                    Ptr::new(source),
                    Ptr::new(config)
                )
            );
            typed_call!(
                FAMILY,
                0x00d7_7be0,
                crate::havok::link_ops::hkgpconvexhull::hkgp_convex_hull_expand_by_planar_margin(
                    e,
                    Ptr::new(hull),
                    margin
                )
            );
            if typed_call!(
                FAMILY,
                0x00d7_4e10,
                crate::havok::dispatch_ops::hkgpconvexhull::hkgp_convex_hull_get_dimensions(
                    e,
                    Ptr::new(hull)
                )
            ) as u32
                == 3
            {
                typed_call!(
                    FAMILY,
                    0x00d7_62f0,
                    crate::havok::link_ops::hkgpconvexhull::hkgp_convex_hull_build_mass_properties(
                        e,
                        Ptr::new(hull)
                    )
                );
            }
            margin = crate::native::to_float(f64::from(margin) + f64::from(margin));
        }
        let centre = typed_call!(
            FAMILY,
            0x00d7_5600,
            crate::havok::utility_ops::hkgpconvexhull::and_answer_block_addresses_ov2(
                e,
                Ptr::new(hull)
            )
        );
        copy_vec(e, centre, out + CENTRE);
        let rows = typed_call!(
            FAMILY,
            0x00d7_5560,
            crate::havok::utility_ops::hkgpconvexhull::and_answer_block_addresses(
                e,
                Ptr::new(hull)
            )
        );
        for row in 0..3 {
            copy_vec(e, rows + 0x10 * row, out + INERTIA + 0x10 * row);
        }
        let volume = f64::from(typed_call!(
            FAMILY,
            0x00d7_52e0,
            crate::havok::dispatch_ops::hkgpconvexhull::hkgp_convex_hull_get_volume(
                e,
                Ptr::new(hull)
            )
        ));
        let total = crate::native::to_float(volume + f64::from(surplus));
        e.mem.set_f32(out + VOLUME, total);
        e.mem.set_f32(out + MASS, 1.0);
        if 0.0 < total && 0.0 < surplus {
            let factor =
                crate::native::to_float(f64::from(surplus) / f64::from(total) + e.mem.f64(ONE_D));
            store_vec(e, vector, [factor, 0.0, 0.0, 0.0]);
            typed_call!(
                FAMILY,
                0x00cd_4c70,
                crate::havok::sdk::hkmatrix3::columns_scaled_by_lane_zero_of_a_vector(
                    e,
                    Ptr::new(out + INERTIA),
                    Ptr::new(vector)
                )
            );
        }
        typed_call!(
            FAMILY,
            0x00d7_6940,
            crate::havok::link_ops::hkgpconvexhull::hkgp_convex_hull_destruct(e, Ptr::new(hull))
        );
        0
    })
}

// Typed from 00cebdf0
pub fn rows_are_copied_and_scaled_by_the_mass_ratio(
    e: &mut Engine,
    source: Ptr,
    mass: f32,
    destination: Ptr,
) {
    let (s, base) = (source.addr(), destination.addr() + 0x50);
    let scale = crate::native::to_float(f64::from(mass) / load(e, s + 4));
    e.mem.set_f32(base + 0x40, x87_quiet(mass));
    for (from, to) in [(0x10, 0x30), (0x20, 0), (0x30, 0x10), (0x40, 0x20)] {
        copy_vec(e, s + from, base + to);
    }
    scale_rows(e, base, scale);
}

// Typed from 00cebe80
pub fn hkp_inertia_tensor_computer_shift_inertia_to_com(
    e: &mut Engine,
    offset: Ptr,
    mass: f32,
    inertia: Ptr,
) {
    shift_to_centre(e, offset.addr(), x87_load32(mass.to_bits()), inertia.addr());
}

// Typed from 00cebf30
pub fn the_opposite_shift_adds_the_parallel_axis_terms(
    e: &mut Engine,
    offset: Ptr,
    mass: f32,
    inertia: Ptr,
) {
    // The x87 stack code with the x87 choice of NaN: `FLD` loads (quiet) and the memory
    // operands of `FADD`/`FMUL`/`FSUBR` (a signalling NaN stays one there), each read when
    // the code reads it.
    let (a, m) = (offset.addr(), inertia.addr());
    let (fadd, fsub, fmul) = (x87_add, x87_sub, x87_mul);
    let ld = |e: &Engine, addr: u32| x87_load32(e.mem.u32(addr));
    let mem = |e: &Engine, addr: u32| x87_m32(e.mem.u32(addr));
    let square = |e: &Engine, addr: u32| fmul(ld(e, addr), ld(e, addr));
    let p = x87_load32(mass.to_bits());
    let sum = fadd(square(e, a + 8), square(e, a + 4));
    store(e, m, fadd(fmul(sum, p), ld(e, m)));
    let sum = fadd(square(e, a + 8), square(e, a));
    store(e, m + 0x14, fadd(fmul(sum, p), mem(e, m + 0x14)));
    let sum = fadd(square(e, a + 4), square(e, a));
    store(e, m + 0x28, fadd(fmul(sum, p), mem(e, m + 0x28)));
    let product = fmul(fmul(ld(e, a), p), mem(e, a + 4));
    let xy = rounded(fsub(ld(e, m + 4), product));
    store(e, m + 4, xy);
    store(e, m + 0x10, xy);
    let product = fmul(fmul(ld(e, a + 4), p), mem(e, a + 8));
    let yz = rounded(fsub(ld(e, m + 0x18), product));
    store(e, m + 0x18, yz);
    store(e, m + 0x24, yz);
    let product = fmul(fmul(p, ld(e, a + 8)), ld(e, a));
    let zx = rounded(fsub(mem(e, m + 0x20), product));
    store(e, m + 0x20, zx);
    store(e, m + 8, zx);
}

// Typed from 00cebfd0
pub fn scaling_a_record_scales_its_mass_and_rows(e: &mut Engine, props: Ptr, scale: f32) {
    let p = props.addr();
    let scaled = f64::from(scale) * load(e, p + MASS);
    store(e, p + MASS, scaled);
    scale_rows(e, p + INERTIA, scale);
}

// Typed from 00cec6b0
pub fn internal_inertia_tensor_computer_compute_inertial_tensor_internal(
    e: &mut Engine,
    this: Ptr,
    mass: f32,
    density: f32,
    center_of_mass: Ptr,
    inertia: Ptr,
) {
    // The x87 stack code with the x87 choice of NaN: `FLD` loads (quiet) and the memory
    // operands of `FDIV`/`FADD`/`FMUL` (a signalling NaN stays one there).
    let (t, com, m) = (this.addr(), center_of_mass.addr(), inertia.addr());
    let (fadd, fmul) = (x87_add, x87_mul);
    let ld = |e: &Engine, addr: u32| x87_load32(e.mem.u32(addr));
    let mem = |e: &Engine, addr: u32| x87_m32(e.mem.u32(addr));
    for lane in 0..3 {
        let quotient = rounded(ld(e, t + 0x68 + 4 * lane) / mem(e, t + 0x64));
        store(e, com + 4 * lane, quotient);
    }
    let rho = x87_load32(density.to_bits());
    store(e, m, fmul(fadd(ld(e, t + 0x7c), mem(e, t + 0x78)), rho));
    store(
        e,
        m + 0x14,
        fmul(fadd(ld(e, t + 0x7c), mem(e, t + 0x74)), rho),
    );
    store(
        e,
        m + 0x28,
        fmul(fadd(ld(e, t + 0x78), mem(e, t + 0x74)), rho),
    );
    // `FCHS` of the density, stored to a scratch float and loaded back.
    let negative = rounded(-rho);
    let xy = rounded(fmul(ld(e, t + 0x80), negative));
    store(e, m + 4, xy);
    store(e, m + 0x10, xy);
    let yz = rounded(fmul(ld(e, t + 0x84), negative));
    store(e, m + 0x18, yz);
    store(e, m + 0x24, yz);
    let zx = rounded(fmul(negative, mem(e, t + 0x88)));
    store(e, m + 0x20, zx);
    store(e, m + 8, zx);
    shift_to_centre(e, com, x87_load32(mass.to_bits()), m);
}

// Typed from 00cecc90
pub fn a_record_is_given_a_new_mass_and_its_rows(e: &mut Engine, this: Ptr, mass: f32) {
    let t = this.addr();
    let quiet = x87_quiet(mass);
    let scale = crate::native::to_float(f64::from(quiet) / load(e, t + MASS));
    e.mem.set_f32(t + MASS, quiet);
    scale_rows(e, t + INERTIA, scale);
}

// Typed from 00ceccf0
pub fn hkp_inertia_tensor_computer_compute_sphere_surface_mass_properties(
    e: &mut Engine,
    radius: f32,
    mass: f32,
    thickness: f32,
    out: Ptr,
) -> u32 {
    if mass <= 0.0 || thickness >= radius || thickness <= 0.0 {
        return 1;
    }
    let out = out.addr();
    let inner = crate::native::to_float(f64::from(radius) - f64::from(thickness));
    let factor = e.mem.f64(SPHERE_VOLUME_FACTOR);
    let r = f64::from(radius);
    let t = f64::from(inner);
    let outer_volume = crate::native::to_float(((r * factor) * r) * r);
    let inner_volume = crate::native::to_float(((factor * t) * t) * t);
    e.with_stack(0xa0, |e, frame| {
        let (outer, hollow) = (frame.addr(), frame.addr() + 0x50);
        typed_call!(FAMILY,0x00ce_ba60, crate::havok::scene_ops::hkpinertiatensorcomputer::hkp_inertia_tensor_computer_compute_sphere_volume_mass_properties(e, radius, outer_volume, Ptr::new(outer)));
        typed_call!(FAMILY,0x00ce_ba60, crate::havok::scene_ops::hkpinertiatensorcomputer::hkp_inertia_tensor_computer_compute_sphere_volume_mass_properties(e, inner, inner_volume, Ptr::new(hollow)));
        subtract_record(e, outer, hollow, out);
        let scale = crate::native::to_float(f64::from(mass) / (f64::from(outer_volume) - f64::from(inner_volume)));
        typed_call!(FAMILY,0x00ce_bfd0, crate::havok::numeric_ops::hkpinertiatensorcomputer::scaling_a_record_scales_its_mass_and_rows(e, Ptr::new(out), scale));
    });
    0
}

// Typed from 00cece50
pub fn hkp_inertia_tensor_computer_compute_box_surface_mass_properties(
    e: &mut Engine,
    half_extents: Ptr,
    mass: f32,
    thickness: f32,
    out: Ptr,
) -> u32 {
    let h = half_extents.addr();
    let [x, y, z] = [0, 4, 8].map(|offset| e.mem.f32(h + offset));
    let fits = thickness < x && y > thickness && z > thickness;
    if mass <= 0.0 || !fits || thickness <= 0.0 {
        return 1;
    }
    let out = out.addr();
    let reduce = |half: f32| crate::native::to_float(f64::from(half) - f64::from(thickness));
    let inner = [reduce(x), reduce(y), reduce(z)];
    let eight = e.mem.f64(EIGHT);
    let outer_volume =
        crate::native::to_float(((f64::from(x) * eight) * f64::from(y)) * f64::from(z));
    let inner_volume = crate::native::to_float(
        ((eight * f64::from(inner[0])) * f64::from(inner[1])) * f64::from(inner[2]),
    );
    e.with_stack(0xd0, |e, frame| {
        let (inner_extents, outer, hollow) =
            (frame.addr(), frame.addr() + 0x10, frame.addr() + 0x60);
        store_vec(e, inner_extents, [inner[0], inner[1], inner[2], 0.0]);
        typed_call!(FAMILY,0x00ce_baf0, crate::havok::numeric_ops::hkpinertiatensorcomputer::hkp_inertia_tensor_computer_compute_box_volume_mass_properties(e, half_extents, outer_volume, Ptr::new(outer)));
        typed_call!(FAMILY,0x00ce_baf0, crate::havok::numeric_ops::hkpinertiatensorcomputer::hkp_inertia_tensor_computer_compute_box_volume_mass_properties(e, Ptr::new(inner_extents), inner_volume, Ptr::new(hollow)));
        subtract_record(e, outer, hollow, out);
        let scale = crate::native::to_float(f64::from(mass) / (f64::from(outer_volume) - f64::from(inner_volume)));
        typed_call!(FAMILY,0x00ce_bfd0, crate::havok::numeric_ops::hkpinertiatensorcomputer::scaling_a_record_scales_its_mass_and_rows(e, Ptr::new(out), scale));
    });
    0
}

// Typed from 00ced090
pub fn hkp_inertia_tensor_computer_combine_mass_properties(
    e: &mut Engine,
    list: Ptr,
    out: Ptr,
) -> u32 {
    let (list, out) = (list.addr(), out.addr());
    let count = e.mem.i32(list + 4);
    if count <= 0 {
        return 1;
    }
    e.with_stack(0x50, |e, frame| {
        let (position, rows, offset) = (frame.addr(), frame.addr() + 0x10, frame.addr() + 0x40);
        let element = |e: &Engine, index: i32| e.mem.u32(list).wrapping_add(0x90 * index as u32);
        let mut mass_sum = 0.0f32;
        let mut volume_sum = 0.0f32;
        let mut weighted: Vec4 = [0.0; 4];
        for index in 0..count {
            let item = element(e, index);
            typed_call!(FAMILY,0x00c7_f640, crate::havok::maths::set_transformed_pos(e, Ptr::new(position), Ptr::new(item + 0x50), Ptr::new(item + 0x10)));
            let mass = e.mem.f32(item + MASS);
            let moved = load_vec(e, position);
            mass_sum = crate::native::to_float(f64::from(mass_sum) + f64::from(mass));
            volume_sum = crate::native::to_float(load(e, item + VOLUME) + f64::from(volume_sum));
            weighted = std::array::from_fn(|lane| mass * moved[lane] + weighted[lane]);
        }
        if mass_sum <= 0.0 {
            return 1;
        }
        let inverse = crate::native::to_float(1.0 / f64::from(mass_sum));
        let centre = scaled(weighted, inverse);
        e.mem.set_f32(out + MASS, mass_sum);
        store_vec(e, out + CENTRE, centre);
        e.mem.set_f32(out + VOLUME, volume_sum);
        for row in 0..3 {
            zero_vector(e, out + INERTIA + 0x10 * row);
        }
        for index in 0..count {
            let item = element(e, index);
            for row in 0..3 {
                copy_vec(e, item + INERTIA + 0x10 * row, rows + 0x10 * row);
            }
            typed_call!(FAMILY,0x00cd_5880, crate::havok::link_ops::hkmatrix3::hk_matrix3_change_basis(e, Ptr::new(rows), Ptr::new(item + 0x50)));
            typed_call!(FAMILY,0x00c7_f640, crate::havok::maths::set_transformed_pos(e, Ptr::new(position), Ptr::new(item + 0x50), Ptr::new(item + 0x10)));
            let moved = load_vec(e, position);
            store_vec(
                e,
                offset,
                std::array::from_fn(|lane| moved[lane] - centre[lane]),
            );
            typed_call!(FAMILY,0x00ce_bf30, crate::havok::numeric_ops::hkpinertiatensorcomputer::the_opposite_shift_adds_the_parallel_axis_terms(e, Ptr::new(offset), x87_quiet(e.mem.f32(item + MASS)), Ptr::new(rows)));
            typed_call!(FAMILY,0x00cd_5140, crate::havok::sdk::hkmatrix3::hk_matrix3_add(e, Ptr::new(out + INERTIA), Ptr::new(rows)));
        }
        0
    })
}

// Typed from 00cefb90
pub fn the_faces_of_a_plate_share_the_mass_by_area(
    e: &mut Engine,
    mesh: Ptr,
    thickness: f32,
    area_weighted: u8,
    mass: f32,
    out: Ptr,
) -> u32 {
    if mass <= 0.0 || thickness <= 0.0 {
        return 1;
    }
    let (mesh, out) = (mesh.addr(), out.addr());
    for offset in [CENTRE, INERTIA, INERTIA + 0x10, INERTIA + 0x20] {
        zero_vector(e, out + offset);
    }
    let count = e.mem.i32(mesh + 0x10);
    e.with_stack(0xd0, |e, frame| {
        let base = frame.addr();
        let (areas, corners, record) = (base, base + 0x10, base + 0x40);
        let (rows, offset) = (base + 0x90, base + 0xc0);
        e.mem.set_u32(areas + 8, 0x8000_0000);
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = (e.mem.u32(areas + 8) & 0x3fff_ffff) as i32;
        if capacity < count {
            let doubled = capacity.wrapping_mul(2);
            let wanted = if count < doubled { doubled } else { count };
            typed_call!(FAMILY,0x00c9_08c0, crate::havok::world::reserve(e, Ptr::new(allocator), Ptr::new(areas), wanted, 4u32 as i32));
        }
        e.mem.set_i32(areas + 4, count);
        let vertices = e.mem.u32(mesh);
        let faces = e.mem.u32(mesh + 0xc);
        let vertex = |e: &Engine, face: u32, word: u32| {
            let index = e.mem.u32(faces.wrapping_add(0x10 * face) + 4 * word);
            load_vec(e, vertices.wrapping_add(index << 4))
        };
        let weights = e.mem.u32(areas);
        let mut total = 0.0f32;
        for face in 0..count as u32 {
            let pivot = vertex(e, face, 1);
            let first_edge = sub(vertex(e, face, 2), pivot);
            let second_edge = sub(vertex(e, face, 0), pivot);
            let normal = cross(first_edge, second_edge);
            let length = sum3(mul(normal, normal)).sqrt();
            let limit: f32 = e.global(FLAT_LIMIT);
            let weight = if area_weighted == 0 {
                1.0
            } else if length < limit {
                e.global::<f32>(TINY_AREA)
            } else {
                crate::native::to_float(f64::from(length) * e.mem.f64(HALF_D))
            };
            e.mem.set_f32(weights.wrapping_add(4 * face), weight);
            total = crate::native::to_float(f64::from(weight) + f64::from(total));
        }
        let mass_q = x87_quiet(mass);
        for face in 0..count as u32 {
            for word in 0..3 {
                let corner = vertex(e, face, word);
                store_vec(e, corners + 0x10 * word, corner);
            }
            let weight = e.mem.f32(weights.wrapping_add(4 * face));
            let part = crate::native::to_float((f64::from(weight) * f64::from(mass_q)) / f64::from(total));
            for step in 0..5 {
                zero_vector(e, record + 0x10 * step);
            }
            typed_call!(FAMILY,0x00ce_e290, crate::havok::scene_ops::hkpinertiatensorcomputer::hkp_inertia_tensor_computer_compute_triangle_surface_mass_properties(e, Ptr::new(corners), Ptr::<()>::new(corners + 0x10), Ptr::<()>::new(corners + 0x20), part, thickness, Ptr::new(record)));
            for row in 0..3 {
                copy_vec(e, record + INERTIA + 0x10 * row, rows + 0x10 * row);
            }
            let centre = load_vec(e, record + CENTRE);
            let accumulated = load_vec(e, out + CENTRE);
            store_vec(
                e,
                out + CENTRE,
                std::array::from_fn(|lane| part * centre[lane] + accumulated[lane]),
            );
            copy_vec(e, record + CENTRE, offset);
            typed_call!(FAMILY,0x00ce_bf30, crate::havok::numeric_ops::hkpinertiatensorcomputer::the_opposite_shift_adds_the_parallel_axis_terms(e, Ptr::new(offset), part, Ptr::new(rows)));
            typed_call!(FAMILY,0x00cd_5140, crate::havok::sdk::hkmatrix3::hk_matrix3_add(e, Ptr::new(out + INERTIA), Ptr::new(rows)));
        }
        e.mem.set_f32(out + MASS, mass_q);
        let inverse = crate::native::to_float(1.0 / f64::from(mass_q));
        let centre = load_vec(e, out + CENTRE);
        store_vec(e, out + CENTRE, scaled(centre, inverse));
        typed_call!(FAMILY,0x00ce_be80, crate::havok::numeric_ops::hkpinertiatensorcomputer::hkp_inertia_tensor_computer_shift_inertia_to_com(e, Ptr::<()>::new(out + CENTRE), mass_q, Ptr::<()>::new(out + INERTIA)));
        release_array(e, areas, 2);
    });
    0
}
