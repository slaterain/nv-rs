use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const LABEL_CAST_RAY_GROUP: u32 = 0x010c_9278;
const LABEL_END: u32 = 0x010c_41f8;
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn max_ps(dst: Vec4, src: Vec4) -> Vec4 {
    std::array::from_fn(|lane| {
        if dst[lane] > src[lane] {
            dst[lane]
        } else {
            src[lane]
        }
    })
}
fn min_ps(dst: Vec4, src: Vec4) -> Vec4 {
    std::array::from_fn(|lane| {
        if dst[lane] < src[lane] {
            dst[lane]
        } else {
            src[lane]
        }
    })
}
fn profile_record(e: &mut Engine, label: u32) {
    let index: u32 = e.global(MONITOR_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![index]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
}
fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
const MONITOR_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
type Vec4 = [f32; 4];
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes(elapsed.as_nanos().to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
const LABEL_CAST_RAYS_FROM_SINGLE_POINT: u32 = 0x010c_9288;
fn run_cast(
    e: &mut Engine,
    caster: u32,
    world_like: u32,
    input: u32,
    count: u32,
    stride: u32,
    extra: u32,
) {
    e.with_stack(0x20, |e, cast| {
        let at = cast.addr();
        let first = load_vec(e, input);
        store_vec(e, at, first);
        e.mem.set_u32(at + 0x10, count);
        e.mem.set_u32(at + 0x14, input + 0x10);
        e.mem.set_u32(at + 0x18, stride);
        e.mem.set_u32(at + 0x1c, extra);
        e.vcall(world_like, 0x5c, &args![cast, caster, 0u32]);
    });
}
fn set_up_ray_caster(
    e: &mut Engine,
    caster: u32,
    input: u32,
    filter: u32,
    results: u32,
    stride: u32,
) {
    e.mem.set_u32(caster + 4, input);
    e.mem
        .set_u32(caster + 8, if filter != 0 { filter + 0x14 } else { 0 });
    e.mem.set_u32(caster + 0xc, results);
    e.mem.set_u32(caster + 0x10, stride);
    let shape_filter = if e.mem.u8(input + 0x20) != 0 && filter != 0 {
        filter + 0x10
    } else {
        0
    };
    e.mem.set_u32(caster + 0x44, shape_filter);
}
// Typed from 00cbf950
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hkp_world_ray_caster_cast_ray_group(
    e: &mut Engine,
    this: Ptr,
    broad_phase: Ptr,
    rays: Ptr,
    count: i32,
    filter: Ptr,
    results: u32,
    stride: u32,
) {
    profile_record(e, LABEL_CAST_RAY_GROUP);
    let first = load_vec(e, rays.addr());
    let second = load_vec(e, rays.addr() + 0x10);
    let mut low = min_ps(first, second);
    let mut high = max_ps(first, second);
    // `ADD ECX,-2` then a sign test: the later rays are only folded in for a count of 2 or more.
    let mut remaining = count.wrapping_sub(2);
    let mut cursor = rays.addr() + 0x30;
    if remaining >= 0 {
        loop {
            let to = load_vec(e, cursor + 0x10);
            let from = load_vec(e, cursor);
            cursor += 0x30;
            remaining -= 1;
            low = min_ps(low, to);
            high = max_ps(high, to);
            low = min_ps(low, from);
            high = max_ps(high, from);
            if remaining < 0 {
                break;
            }
        }
    }
    e.with_stack(0x20, |e, bounds| {
        store_vec(e, bounds.addr(), low);
        store_vec(e, bounds.addr() + 0x10, high);
        let size = e.vcall(broad_phase.addr(), 0x60, &args![]).u32();
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let buffer = e.mem.u32(router);
        let rounded = size.wrapping_add(0x7f) & 0xffff_ff80;
        e.mem.set_u32(router, rounded.wrapping_add(buffer));
        e.vcall(broad_phase.addr(), 0x68, &args![bounds, buffer]);
        let mut results = results;
        let mut ray = rays;
        let mut left = count.wrapping_sub(1);
        while left >= 0 {
            typed_call!(
                FAMILY,
                0x00cb_f860,
                crate::havok::casts::caster_cast_ray(
                    e,
                    this,
                    broad_phase,
                    ray,
                    filter,
                    buffer,
                    results
                )
            );
            results = results.wrapping_add(stride);
            ray = Ptr::new(ray.addr() + 0x30);
            left -= 1;
        }
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        e.mem.set_u32(router, buffer);
    });
    profile_record(e, LABEL_END);
}

// Typed from 00cbfaa0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hkp_world_ray_caster_cast_rays_from_single_point(
    e: &mut Engine,
    this: Ptr,
    world: Ptr,
    input: Ptr,
    count: u32,
    filter: Ptr,
    buffer: u32,
    results: u32,
    stride: u32,
) {
    profile_record(e, LABEL_CAST_RAYS_FROM_SINGLE_POINT);
    set_up_ray_caster(e, this.addr(), input.addr(), filter.addr(), results, stride);
    run_cast(
        e,
        this.addr(),
        world.addr(),
        input.addr(),
        count,
        0x30,
        buffer,
    );
    profile_record(e, LABEL_END);
}
