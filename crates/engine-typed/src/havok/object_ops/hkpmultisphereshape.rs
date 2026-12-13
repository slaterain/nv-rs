use super::layouts::HkpMultiSphereShape;
use super::{load_vec, store_vec};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MULTI_SPHERE_CLASS: u32 = 0x0126_8910;
const CAST_RAY_INTERNAL: u32 = 0x00d2_a960;
const GET_BEST_HIT: u32 = 0x00d2_a610;
const OUT_EXTRA_INFO: u32 = 0x14;
const OUT_HIT_FRACTION: u32 = 0x10;
const OUT_NORMAL: u32 = 0x00;
const OUT_SHAPE_KEYS: u32 = 0x20;
const OUT_SHAPE_KEY_INDEX: u32 = 0x40;
const SPHERES: u32 = 0x20;
type Vec4 = [f32; 4];

// Typed from 00d2a600
pub fn hkp_multi_sphere_shape_calc_content_statistics(
    e: &mut Engine,
    this: Ptr<HkpMultiSphereShape>,
    collector: u32,
    _unused_1: u32,
) {
    typed_call!(
        FAMILY,
        0x00c9_0360,
        crate::havok::sdk::hkreferencedobject::calc_content_statistics(
            e,
            this.cast(),
            Ptr::new(collector),
            Ptr::new(MULTI_SPHERE_CLASS)
        )
    );
}

// Typed from 00d2abe0
pub fn hkp_multi_sphere_shape_cast_ray_with_collector_impl(
    e: &mut Engine,
    this: Ptr<HkpMultiSphereShape>,
    input: Ptr,
    cd_body: Ptr,
    collector: Ptr,
) {
    let spheres = Ptr::<()>::new(this.addr() + SPHERES);
    let count = e.get(this, HkpMultiSphereShape::m_numSpheres);
    // One scratch frame: the output (0x50 bytes), then the fractions and the
    // indices (8 entries each), as the exe lays them out on its stack.
    e.with_stack(0x90, |e, frame| {
        let output = frame;
        let fractions = Ptr::<()>::new(frame.addr() + 0x50);
        let indices = Ptr::<()>::new(frame.addr() + 0x70);
        let mut remaining = e
            .call(
                CAST_RAY_INTERNAL,
                &args![indices, input, spheres, count, fractions],
            )
            .u32() as i32;
        e.mem.set_f32(output.addr() + OUT_HIT_FRACTION, 1.0);
        e.mem.set_u32(output.addr() + OUT_EXTRA_INFO, 0xffff_ffff);
        e.mem.set_u32(output.addr() + OUT_SHAPE_KEYS, 0xffff_ffff);
        e.mem.set_u32(output.addr() + OUT_SHAPE_KEY_INDEX, 0);
        while remaining != 0 {
            e.mem.set_u32(output.addr() + OUT_EXTRA_INFO, 0xffff_ffff);
            e.mem.set_u32(output.addr() + OUT_SHAPE_KEYS, 0xffff_ffff);
            e.mem.set_f32(output.addr() + OUT_HIT_FRACTION, 1.0);
            e.mem.set_u32(output.addr() + OUT_SHAPE_KEY_INDEX, 0);
            let best = e
                .call(
                    GET_BEST_HIT,
                    &args![output, spheres, fractions, indices, remaining, input],
                )
                .u32() as i32;
            let motion = e.mem.u32(cd_body.addr() + 8);
            let normal = load_vec(e, output.addr() + OUT_NORMAL);
            let c0 = load_vec(e, motion);
            let c1 = load_vec(e, motion + 0x10);
            let c2 = load_vec(e, motion + 0x20);
            let world: Vec4 = std::array::from_fn(|lane| {
                (normal[1] * c1[lane] + normal[0] * c0[lane]) + normal[2] * c2[lane]
            });
            store_vec(e, output.addr() + OUT_NORMAL, world);
            e.vcall(collector.addr(), 0, &args![cd_body, output]);
            let last = (remaining - 1) as u32;
            let fraction = x87_quiet(e.mem.f32(fractions.addr() + 4 * last));
            let index = e.mem.u32(indices.addr() + 4 * last);
            let slot = 4u32.wrapping_mul(best as u32);
            e.mem.set_f32(fractions.addr().wrapping_add(slot), fraction);
            e.mem.set_u32(indices.addr().wrapping_add(slot), index);
            remaining -= 1;
        }
    });
}
