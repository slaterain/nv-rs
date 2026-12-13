use super::{load_vec, store_vec, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

const PROFILE_BEGIN_CAST_RAY_GROUP: u32 = 0x010c_c678;
const PROFILE_END: u32 = 0x010c_41f8;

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
fn profile_record(e: &mut Engine, label: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
}
const PROFILE_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes(elapsed.as_nanos().to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}

// Typed from 00cfac20
pub fn hkp_simple_world_ray_caster_cast_ray_group(
    e: &mut Engine,
    this: Ptr,
    broad_phase: Ptr,
    rays: Ptr,
    count: i32,
    collision_filter: u32,
    outputs: u32,
) {
    profile_record(e, PROFILE_BEGIN_CAST_RAY_GROUP);
    e.with_stack(0x20, |e, aabb| {
        let first_start = load_vec(e, rays.addr());
        let first_end = load_vec(e, rays.addr() + 0x10);
        let mut lower = zip_with(first_start, first_end, minps);
        let mut upper = zip_with(first_start, first_end, maxps);
        store_vec(e, aabb.addr(), lower);
        store_vec(e, aabb.addr() + 0x10, upper);
        let mut remaining = count.wrapping_sub(2);
        if remaining >= 0 {
            let mut ray = rays.addr() + 0x30;
            loop {
                let end = load_vec(e, ray + 0x10);
                let start = load_vec(e, ray);
                ray = ray.wrapping_add(0x30);
                remaining = remaining.wrapping_sub(1);
                lower = zip_with(lower, end, minps);
                upper = zip_with(upper, end, maxps);
                lower = zip_with(lower, start, minps);
                upper = zip_with(upper, start, maxps);
                if remaining < 0 {
                    break;
                }
            }
            store_vec(e, aabb.addr() + 0x10, upper);
            store_vec(e, aabb.addr(), lower);
        }
        let scratch_size = e.vcall(broad_phase.addr(), 0x60, &args![]).u32();
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let scratch = e.mem.u32(router);
        let rounded = scratch_size.wrapping_add(0x7f) & 0xffff_ff80;
        e.mem.set_u32(router, rounded.wrapping_add(scratch));
        e.vcall(broad_phase.addr(), 0x68, &args![aabb, scratch]);
        let mut output = outputs;
        let mut left = count.wrapping_sub(1);
        let mut ray = rays.addr();
        while left >= 0 {
            typed_call!(FAMILY,0x00cf_ab30, crate::havok::dispatch_ops::hkpsimpleworldraycaster::hkp_simple_world_ray_caster_cast_ray_ov2(e, this, broad_phase, Ptr::new(ray), collision_filter, scratch, output));
            output = output.wrapping_add(0x60);
            ray = ray.wrapping_add(0x30);
            left = left.wrapping_sub(1);
        }
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        e.mem.set_u32(router, scratch);
    });
    profile_record(e, PROFILE_END);
}
