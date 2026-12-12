use super::layouts::HkgpConvexHull;
use super::{load_vec, store_vec, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
type Vec4 = [f32; 4];
const POW: u32 = 0x00ec_9b00;
const SPHERICITY_EXPONENT: u32 = 0x010d_35e8;
const SPHERICITY_FACTOR: u32 = 0x010d_35e0;
fn fld(value: f32) -> f64 {
    f64::from(x87_quiet(value))
}
const NEGATIVE_FLOAT_MAX: u32 = 0x0104_e148;
fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}

fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}

const HALF_DOUBLE: u32 = 0x0101_1588;
const HALF_FLOAT: u32 = 0x0101_6248;
fn add_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}
fn splat(value: f32) -> Vec4 {
    [value; 4]
}
fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}
const ZERO_F32: u32 = 0x0101_1d78;
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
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

fn array_append(e: &mut Engine, array: u32, count: i32, element_size: u32) -> i32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let size = e.mem.i32(array + 4);
    let needed = count.wrapping_add(size);
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < needed {
        let doubled = capacity.wrapping_add(capacity);
        let target = if needed >= doubled { needed } else { doubled };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                target,
                element_size as i32
            )
        );
    }
    let size_now = e.mem.i32(array + 4);
    e.mem.set_i32(array + 4, size_now.wrapping_add(count));
    size
}
const SIGN_MASK: u32 = 0x010c_44d0;
fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
    std::array::from_fn(|lane| {
        e.mem
            .u32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
// Typed from 00d752d0
pub fn runs_the_centre_on_the_implementation(e: &mut Engine, this: Ptr<HkgpConvexHull>) -> Ptr {
    let implementation = e.get(this, HkgpConvexHull::implementation);
    typed_call!(
        FAMILY,
        0x00d7_a180,
        crate::havok::dispatch_ops::hkgpconvexhull::averages_the_vertex_positions_once(
            e,
            implementation
        )
    )
    .cast::<()>()
}

// Typed from 00d75440
pub fn hkgp_convex_hull_get_sphericity(e: &mut Engine, this: Ptr<HkgpConvexHull>) -> f32 {
    let volume = typed_call!(
        FAMILY,
        0x00d7_52e0,
        crate::havok::dispatch_ops::hkgpconvexhull::hkgp_convex_hull_get_volume(e, this.cast())
    );
    let exponent: f64 = e.global(SPHERICITY_EXPONENT);
    let power = crate::native::to_float(e.call(POW, &args![fld(volume), exponent]).f64());
    let factor: f64 = e.global(SPHERICITY_FACTOR);
    let numerator = fld(power) * factor;
    let area = typed_call!(
        FAMILY,
        0x00d7_5390,
        crate::havok::dispatch_ops::hkgpconvexhull::hkgp_convex_hull_get_surface_area(
            e,
            this.cast()
        )
    );
    x87_quiet(crate::native::to_float(numerator / fld(area)))
}

// Typed from 00d75880
pub fn is_the_largest_signed_distance_to_the_planes(
    e: &mut Engine,
    this: Ptr<HkgpConvexHull>,
    point: Ptr,
) -> f32 {
    let mut best = x87_quiet(e.global::<f32>(NEGATIVE_FLOAT_MAX));
    let mut index = 0;
    if typed_call!(
        FAMILY,
        0x00d7_4f10,
        crate::havok::dispatch_ops::hkgpconvexhull::plane_accessors_report_missing_indices(
            e,
            this.cast()
        )
    ) > 0
    {
        loop {
            let plane = typed_call!(FAMILY,0x00d7_4fb0, crate::havok::dispatch_ops::hkgpconvexhull::plane_accessors_report_missing_indices_ov2(e, this.cast(), index));
            let products = mul(load_vec(e, point.addr()), load_vec(e, plane));
            let distance = x87_quiet(sum3(products) + e.mem.f32(plane + 0xc));
            if fld(distance).partial_cmp(&fld(best)) != Some(std::cmp::Ordering::Less) {
                best = distance;
            }
            index += 1;
            if index >= typed_call!(FAMILY,0x00d7_4f10, crate::havok::dispatch_ops::hkgpconvexhull::plane_accessors_report_missing_indices(e, this.cast())) {
                break;
            }
        }
    }
    x87_quiet(best)
}

// Typed from 00d75920
pub fn builds_and_caches_the_box_of_the_positions(
    e: &mut Engine,
    this: Ptr<HkgpConvexHull>,
    out: Ptr,
    index: u32,
    scale: f32,
    margin: f32,
) {
    let implementation = e.get(this, HkgpConvexHull::implementation).addr();
    let cached = implementation + 0x90 + (index << 5);
    let low = load_vec(e, cached);
    let high = load_vec(e, cached + 0x10);
    let empty = (0..3).any(|lane| high[lane] <= low[lane]);
    if empty && typed_call!(FAMILY,0x00d7_5050, crate::havok::dispatch_ops::hkgpconvexhull::simple_hull_getters_read_their_implementation_fields_ov2(e, this.cast())) > 0 {
        let head = typed_call!(FAMILY,0x00d7_5060, crate::havok::dispatch_ops::hkgpconvexhull::simple_hull_getters_read_their_implementation_fields_ov3(e, this.cast())).cast::<()>().addr();
        if index == 0 {
            let position = typed_call!(FAMILY,0x00d7_4ed0, crate::havok::dispatch_ops::hkgpconvexhull::is_the_position_inside_a_node(e, Ptr::new(head))).cast::<()>().addr();
            copy_vec(e, position, cached);
            copy_vec(e, position, cached + 0x10);
            let mut node = typed_call!(FAMILY,0x00d7_5120, crate::havok::dispatch_ops::hkgpconvexhull::node_accessors_read_their_words(e, Ptr::new(head)));
            while node != 0 {
                let position = typed_call!(FAMILY,0x00d7_4ed0, crate::havok::dispatch_ops::hkgpconvexhull::is_the_position_inside_a_node(e, Ptr::new(node))).cast::<()>().addr();
                let point = load_vec(e, position);
                let lower = zip_with(load_vec(e, cached), point, minps);
                store_vec(e, cached, lower);
                let point = load_vec(e, position);
                let upper = zip_with(load_vec(e, cached + 0x10), point, maxps);
                store_vec(e, cached + 0x10, upper);
                node = typed_call!(FAMILY,0x00d7_5120, crate::havok::dispatch_ops::hkgpconvexhull::node_accessors_read_their_words(e, Ptr::new(node)));
            }
        } else {
            e.with_stack(0x10, |e, scratch| {
                let first = typed_call!(FAMILY,0x00d7_4e80, crate::havok::dispatch_ops::hkgpconvexhull::maps_grid_coordinates_to_a_position(e, this.cast(), scratch, Ptr::new(head)))
                    .cast::<()>()
                    .addr();
                copy_vec(e, first, cached);
                let second = typed_call!(FAMILY,0x00d7_4e80, crate::havok::dispatch_ops::hkgpconvexhull::maps_grid_coordinates_to_a_position(e, this.cast(), scratch, Ptr::new(head)))
                    .cast::<()>()
                    .addr();
                copy_vec(e, second, cached + 0x10);
                let mut node = typed_call!(FAMILY,0x00d7_5120, crate::havok::dispatch_ops::hkgpconvexhull::node_accessors_read_their_words(e, Ptr::new(head)));
                while node != 0 {
                    let position = typed_call!(FAMILY,0x00d7_4e80, crate::havok::dispatch_ops::hkgpconvexhull::maps_grid_coordinates_to_a_position(e, this.cast(), scratch, Ptr::new(node)))
                        .cast::<()>()
                        .addr();
                    let point = load_vec(e, position);
                    let lower = zip_with(load_vec(e, cached), point, minps);
                    store_vec(e, cached, lower);
                    let point = load_vec(e, position);
                    let upper = zip_with(load_vec(e, cached + 0x10), point, maxps);
                    store_vec(e, cached + 0x10, upper);
                    node = typed_call!(FAMILY,0x00d7_5120, crate::havok::dispatch_ops::hkgpconvexhull::node_accessors_read_their_words(e, Ptr::new(node)));
                }
            });
        }
    }
    if scale == 1.0 && (margin.is_nan() || margin <= 0.0) {
        for word in 0..8 {
            let value = e.mem.u32(cached + 4 * word);
            e.mem.set_u32(out.addr() + 4 * word, value);
        }
        return;
    }
    let mut low = load_vec(e, cached);
    let mut high = load_vec(e, cached + 0x10);
    let half_double: f64 = e.global(HALF_DOUBLE);
    if 0.0 < margin {
        let extent = sub(high, low);
        let squares = mul(extent, extent);
        let length = sum3(squares).sqrt();
        let step = crate::native::to_float((fld(margin) * half_double) * fld(length));
        let spread = [step, step, step, e.mem.f32(ZERO_F32)];
        low = sub(low, spread);
        high = add_lanes(spread, high);
    }
    if scale != 1.0 {
        let half_scale = crate::native::to_float(half_double * fld(scale));
        let extent = sub(high, low);
        let reach = mul(splat(half_scale), extent);
        let centre = mul(splat(e.mem.f32(HALF_FLOAT)), add_lanes(high, low));
        low = sub(centre, reach);
        high = add_lanes(centre, reach);
    }
    store_vec(e, out.addr(), low);
    store_vec(e, out.addr() + 0x10, high);
}

// Typed from 00d76250
pub fn hkgp_convex_hull_fetch_planes(e: &mut Engine, this: Ptr<HkgpConvexHull>, array: Ptr) {
    let count = typed_call!(
        FAMILY,
        0x00d7_4f10,
        crate::havok::dispatch_ops::hkgpconvexhull::plane_accessors_report_missing_indices(
            e,
            this.cast()
        )
    );
    let old_size = array_append(e, array.addr(), count, 0x10);
    let data = e.mem.u32(array.addr());
    let mut destination = (old_size as u32).wrapping_shl(4).wrapping_add(data);
    let total = typed_call!(
        FAMILY,
        0x00d7_4f10,
        crate::havok::dispatch_ops::hkgpconvexhull::plane_accessors_report_missing_indices(
            e,
            this.cast()
        )
    );
    if total > 0 {
        let mut index = 0;
        loop {
            let plane = typed_call!(FAMILY,0x00d7_4fb0, crate::havok::dispatch_ops::hkgpconvexhull::plane_accessors_report_missing_indices_ov2(e, this.cast(), index));
            copy_vec(e, plane, destination);
            destination = destination.wrapping_add(0x10);
            index += 1;
            if index >= total {
                break;
            }
        }
    }
}

// Typed from 00d76840
pub fn support_functions_evaluate_the_plane_at_the_support_point(
    e: &mut Engine,
    this: Ptr<HkgpConvexHull>,
    plane: Ptr,
) -> f32 {
    let original = load_vec(e, plane.addr());
    let mask = load_bits(e, SIGN_MASK);
    let negated: Vec4 =
        std::array::from_fn(|lane| f32::from_bits(original[lane].to_bits() ^ mask[lane]));
    e.with_stack(0x10, |e, input| {
        e.with_stack(0x10, |e, point| {
            store_vec(e, input.addr(), negated);
            typed_call!(
                FAMILY,
                0x00d7_6320,
                crate::havok::dispatch_ops::hkgpconvexhull::builds_the_support_structure_once(
                    e,
                    this.cast(),
                    input,
                    point
                )
            );
            let plane_now = load_vec(e, plane.addr());
            let products = mul(plane_now, load_vec(e, point.addr()));
            x87_quiet(sum3(products) + plane_now[3])
        })
    })
}

// Typed from 00d768b0
pub fn support_functions_evaluate_the_plane_at_the_support_point_ov2(
    e: &mut Engine,
    this: Ptr<HkgpConvexHull>,
    plane: Ptr,
) -> f32 {
    e.with_stack(0x10, |e, point| {
        typed_call!(
            FAMILY,
            0x00d7_6320,
            crate::havok::dispatch_ops::hkgpconvexhull::builds_the_support_structure_once(
                e,
                this.cast(),
                plane,
                point
            )
        );
        let plane_now = load_vec(e, plane.addr());
        let products = mul(plane_now, load_vec(e, point.addr()));
        x87_quiet(sum3(products) + plane_now[3])
    })
}
