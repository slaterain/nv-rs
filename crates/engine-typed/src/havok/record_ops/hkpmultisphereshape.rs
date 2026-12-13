use super::layouts::HkpMultiSphereShape;
use super::{load_vec, store_vec};
use engine_core::prelude::*;
const MULTI_SPHERE_TYPE: u32 = 0x15;
const MULTI_SPHERE_VTABLE: u32 = 0x010c_e4bc;
const SPHERES: u32 = 0x20;
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
const BOUND_MAX_START: u32 = 0x0104_e148;
const BOUND_MIN_START: u32 = 0x0104_da48;
type Vec4 = [f32; 4];

const CAST_RAY_INTERNAL: u32 = 0x00d2_a960;
const GET_BEST_HIT: u32 = 0x00d2_a610;
// Typed from 00d2a5f0
pub fn hkp_multi_sphere_shape_get_num_collision_spheres_impl(
    e: &mut Engine,
    this: Ptr<HkpMultiSphereShape>,
) -> i32 {
    e.get(this, HkpMultiSphereShape::m_numSpheres)
}

// Typed from 00d2a760
pub fn hkp_multi_sphere_shape_construct(
    e: &mut Engine,
    this: Ptr<HkpMultiSphereShape>,
    spheres: u32,
    count: i32,
) -> Ptr<HkpMultiSphereShape> {
    e.set(this, HkpMultiSphereShape::m_referenceCount, 1);
    e.set(this, HkpMultiSphereShape::m_userData, 0);
    e.set(this, HkpMultiSphereShape::m_type, MULTI_SPHERE_TYPE);
    e.set(this, HkpMultiSphereShape::vtable, MULTI_SPHERE_VTABLE);
    for index in 0..u32::try_from(count).unwrap_or_default() {
        copy_vec(
            e,
            spheres + 0x10 * index,
            this.addr() + SPHERES + 0x10 * index,
        );
    }
    e.set(this, HkpMultiSphereShape::m_numSpheres, count);
    this
}

// Typed from 00d2a7c0
pub fn hkp_multi_sphere_shape_get_aabb_impl(
    e: &mut Engine,
    this: Ptr<HkpMultiSphereShape>,
    transform: Ptr,
    tolerance: f32,
    out: Ptr,
) {
    let count = e.get(this, HkpMultiSphereShape::m_numSpheres);
    let c0 = load_vec(e, transform.addr());
    let c1 = load_vec(e, transform.addr() + 0x10);
    let c2 = load_vec(e, transform.addr() + 0x20);
    let c3 = load_vec(e, transform.addr() + 0x30);
    let start_min = e.mem.f32(BOUND_MIN_START);
    let start_max = e.mem.f32(BOUND_MAX_START);
    let mut min = [start_min; 4];
    let mut max = [start_max; 4];
    // The exe transforms the spheres last to first into a stack array and
    // runs that pass once even for a count of 0 or less (no visible effect).
    for index in 0..u32::try_from(count).unwrap_or_default() {
        let sphere = load_vec(e, this.addr() + SPHERES + 0x10 * index);
        let radius = sphere[3];
        let centre: Vec4 = std::array::from_fn(|lane| {
            (sphere[1] * c1[lane] + sphere[0] * c0[lane]) + (sphere[2] * c2[lane] + c3[lane])
        });
        for lane in 0..4 {
            let low = centre[lane] - radius;
            let high = centre[lane] + radius;
            // `MINPS dest, src`: the source unless `dest < src`; `MAXPS`
            // likewise with `dest > src`.
            min[lane] = if min[lane] < low { min[lane] } else { low };
            max[lane] = if max[lane] > high { max[lane] } else { high };
        }
    }
    let low: Vec4 = min.map(|lane| lane - tolerance);
    let high: Vec4 = max.map(|lane| tolerance + lane);
    store_vec(e, out.addr(), low);
    store_vec(e, out.addr() + 0x10, high);
}

// Typed from 00d2a920
pub fn hkp_multi_sphere_shape_get_collision_spheres_impl(
    e: &mut Engine,
    this: Ptr<HkpMultiSphereShape>,
    out: Ptr,
) -> Ptr {
    let count = e.get(this, HkpMultiSphereShape::m_numSpheres);
    for index in 0..u32::try_from(count).unwrap_or_default() {
        copy_vec(
            e,
            this.addr() + SPHERES + 0x10 * index,
            out.addr() + 0x10 * index,
        );
    }
    out
}

// Typed from 00d2ab90
pub fn hkp_multi_sphere_shape_cast_ray_impl(
    e: &mut Engine,
    this: Ptr<HkpMultiSphereShape>,
    result: Ptr,
    input: Ptr,
    output: Ptr,
) -> Ptr {
    let spheres = Ptr::<()>::new(this.addr() + SPHERES);
    let count = e.get(this, HkpMultiSphereShape::m_numSpheres);
    let best = e.with_stack(0x40, |e, block| {
        let indices = block;
        let fractions = Ptr::<()>::new(block.addr() + 0x20);
        let hits = e
            .call(
                CAST_RAY_INTERNAL,
                &args![indices, input, spheres, count, fractions],
            )
            .u32() as i32;
        e.call(
            GET_BEST_HIT,
            &args![output, spheres, fractions, indices, hits, input],
        )
        .u32() as i32
    });
    e.mem.set_u8(result.addr(), u8::from(best != -1));
    result
}
