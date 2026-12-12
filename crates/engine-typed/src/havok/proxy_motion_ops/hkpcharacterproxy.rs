use super::layouts::HkpCharacterProxy;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
fn support_check_body(
    e: &mut Engine,
    this: Ptr<HkpCharacterProxy>,
    v: u32,
    s: u32,
    collector: Ptr,
    f: u32,
) {
    let me = this.addr();
    profile_record(e, LABEL_CHECK_SUPPORT);
    if e.mem.u8(me + 0xb0) != 0 {
        typed_call!(FAMILY,0x00ca_e7f0, crate::havok::movement_ops::hkpcharacterproxy::refreshes_the_manifold_around_the_phantom(e, this.cast(), collector));
    }
    fill_support_planes(e, this, f + 0x20);
    make_vector_array(e, this, f + 0x40, f + 0x20);
    make_vector_array(e, this, f + 0x30, f + 0x20);
    copy_quiet(e, f + 0x90, SOLVER_TIME_STEP);
    copy_quiet(e, f + 0x94, SOLVER_TIME_STEP);
    let plane_data = e.mem.u32(f + 0x20);
    let plane_count = e.mem.u32(f + 0x24);
    store4(e, f + 0xa0, [0.0; 4]);
    store4(e, f + 0x50, [0.0; 4]);
    e.mem.set_u32(f + 0x9c, plane_count);
    let direction = load4(e, v);
    store4(e, f + 0x60, direction);
    let up = load4(e, me + 0x40);
    store4(e, f + 0x80, up);
    e.mem.set_u32(f + 0x98, plane_data);
    let maximum_speed = e.mem.f32(me + 0x68);
    store4(e, f + 0x70, [maximum_speed; 4]);
    let flags_data = e.mem.u32(f + 0x40);
    e.mem.set_u32(f + 0xd4, flags_data);
    typed_call!(
        FAMILY,
        0x00ca_d440,
        crate::havok::request_ops::hkpcharacterproxy::notify_listeners_at_slot_4(
            e,
            this.cast(),
            Ptr::<()>::new(me + 0x74),
            Ptr::<()>::new(f + 0x50)
        )
    );
    let count = e.mem.i32(f + 0x9c);
    reserve_array(e, f + 0x30, count, 0x10);
    e.mem.set_i32(f + 0x34, count);
    reserve_array(e, f + 0x40, count, 0x10);
    e.mem.set_i32(f + 0x44, count);
    reserve_array(e, f + 0x20, count, 0x40);
    e.mem.set_i32(f + 0x24, count);
    if e.mem.i32(f + 0x9c) > 0 {
        let zero = load4(e, f + 0xa0);
        let planes = e.mem.u32(f + 0x20);
        let saved = e.mem.u32(f + 0x30);
        for i in 0..e.mem.u32(f + 0x9c) {
            let plane_vector = load4(e, planes.wrapping_add(i * 0x40 + 0x10));
            store4(e, saved.wrapping_add(i * 0x10), plane_vector);
            store4(e, planes.wrapping_add(i * 0x40 + 0x10), zero);
        }
    }
    typed_call!(FAMILY,0x00d2_4360, crate::havok::group_ops::support_92_entries_are_sorted_by_key_then_by_length::the_search_state_sits_at_0x30_of_the_aligned_frame(e, Ptr::new(f + 0x50), Ptr::new(f + 0xb0)));
    let zero = load4(e, f + 0xa0);
    let mut solved = load4(e, f + 0xc0);
    store4(e, s + 0x20, zero);
    store4(e, s + 0x10, zero);
    let direction = load4(e, v);
    if lanes_within_tolerance(e, solved, direction) {
        e.mem.set_u32(s, 0);
    } else {
        let tolerance: f32 = e.global(TOLERANCE);
        let length_squared = dot3(solved, solved);
        if tolerance > length_squared {
            e.mem.set_u32(s, 2);
        } else {
            let scale = normalizing_scale(e, length_squared);
            solved = scaled(solved, scale);
            store4(e, f + 0xc0, solved);
            let along = dot3(direction, solved);
            let slope_cosine = e.mem.f32(me + 0xa4) as f64;
            let rest = crate::native::to_float(1.0f64 - along as f64 * along as f64);
            let status = if (rest as f64) < slope_cosine * slope_cosine {
                1
            } else {
                2
            };
            e.mem.set_u32(s, status);
        }
        let count = e.mem.i32(f + 0x9c);
        if count <= 0 {
            e.mem.set_u32(s, 0);
        } else {
            let limit: f32 = e.global(SUPPORT_LIMIT);
            let planes = e.mem.u32(f + 0x20);
            let saved = e.mem.u32(f + 0x30);
            let flags = e.mem.u32(f + 0x40);
            let mut contributing = 0i32;
            for i in 0..count as u32 {
                if e.mem.u8(flags.wrapping_add(i * 0x10)) == 0 {
                    continue;
                }
                let plane = load4(e, planes.wrapping_add(i * 0x40));
                let along = dot3(load4(e, v), plane);
                if limit > along {
                    let sum = add4(load4(e, s + 0x10), plane);
                    store4(e, s + 0x10, sum);
                    contributing += 1;
                    let sum = add4(load4(e, saved.wrapping_add(i * 0x10)), load4(e, s + 0x20));
                    store4(e, s + 0x20, sum);
                }
            }
            if contributing <= 0 {
                e.mem.set_u32(s, 0);
            } else {
                let inverse = crate::native::to_float(1.0f64 / contributing as f64);
                let normal = normalized(e, load4(e, s + 0x10));
                store4(e, s + 0x10, normal);
                let averaged = scaled(load4(e, s + 0x20), inverse);
                store4(e, s + 0x20, averaged);
            }
        }
    }
    e.mem.set_f32(s + 0x30, 0.0);
    profile_record(e, LABEL_END);
    release_array_with_slab(e, f + 0x30, 4);
    release_array_with_slab(e, f + 0x40, 4);
    release_array_with_slab(e, f + 0x20, 6);
}
const LABEL_CHECK_SUPPORT: u32 = 0x010c_8520;
const LABEL_END: u32 = 0x010c_41f8;
const SOLVER_TIME_STEP: u32 = 0x010c_42e8;
const SUPPORT_LIMIT: u32 = 0x010c_851c;
const TOLERANCE: u32 = 0x0101_7d00;
fn add4(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}
fn copy_quiet(e: &mut Engine, dst: u32, src: u32) {
    let bits = x87_quiet_bits(e.mem.u32(src));
    e.mem.set_u32(dst, bits);
}
fn dot3(a: [f32; 4], b: [f32; 4]) -> f32 {
    let product = |i: usize| a[i] * b[i];
    product(2) + (product(1) + product(0))
}
fn fill_support_planes(e: &mut Engine, this: Ptr<HkpCharacterProxy>, array: u32) {
    let me = this.addr();
    let manifold_size = e.get(this, HkpCharacterProxy::m_manifoldSize);
    let user_planes = e.get(this, HkpCharacterProxy::m_userPlanes);
    let plane_capacity = manifold_size.wrapping_add(user_planes).wrapping_add(10);
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, NO_STORAGE);
    let slab = stack_allocate(e, (plane_capacity as u32).wrapping_shl(6));
    let manifold_size = e.get(this, HkpCharacterProxy::m_manifoldSize);
    e.mem.set_u32(array, slab);
    e.mem.set_u32(array + 0xc, slab);
    e.mem
        .set_u32(array + 8, (plane_capacity as u32) | NO_STORAGE);
    e.mem.set_i32(array + 4, manifold_size);
    if manifold_size > 0 {
        let mut plane_offset = 0u32;
        let mut hit_offset = 0u32;
        let mut index = 0i32;
        loop {
            let planes = e.mem.u32(array);
            let hit = e.mem.u32(me + 0x74).wrapping_add(hit_offset);
            e.vcall(
                me,
                0x10,
                &args![hit, planes.wrapping_add(plane_offset), 0.0f32],
            );
            let slope = x87_quiet(e.mem.f32(me + 0xa4));
            typed_call!(FAMILY,0x00ca_dca0, crate::havok::movement_ops::hkpcharacterproxy::copies_a_plane_that_faces_the_displacement(e, Ptr::new(array), index as u32, slope, Ptr::<()>::new(me + 0x40)));
            plane_offset = plane_offset.wrapping_add(0x40);
            hit_offset = hit_offset.wrapping_add(ROOT_CD_POINT_SIZE);
            index += 1;
            if index >= e.mem.i32(me + 0x78) {
                break;
            }
        }
    }
    let size = e.mem.i32(array + 4);
    let free = ((e.mem.u32(array + 8) & CAPACITY_MASK) as i32).wrapping_sub(size);
    let user_planes = e.get(this, HkpCharacterProxy::m_userPlanes);
    if free < user_planes {
        let needed = size.wrapping_add(user_planes);
        let router = memory_router(e);
        let allocator = e.mem.u32(router + 0x10);
        let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK) as i32;
        if capacity < needed {
            let doubled = capacity.wrapping_add(capacity);
            let count = if needed < doubled { doubled } else { needed };
            typed_call!(
                FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(array),
                    count,
                    0x40u32 as i32
                )
            );
        }
    }
}
fn lanes_within_tolerance(e: &Engine, a: [f32; 4], b: [f32; 4]) -> bool {
    let tolerance: f32 = e.global(TOLERANCE);
    let diff = sub4(a, b);
    (0..3).all(|i| {
        let magnitude = f32::from_bits(
            diff[i].to_bits()
                & e.mem
                    .u32(ABS_MASK + 4 * u32::try_from(i).expect("index fits in a game word")),
        );
        magnitude <= tolerance
    })
}
fn load4(e: &Engine, addr: u32) -> [f32; 4] {
    [0, 4, 8, 12].map(|o| e.mem.f32(addr.wrapping_add(o)))
}
fn make_vector_array(e: &mut Engine, this: Ptr<HkpCharacterProxy>, array: u32, planes: u32) {
    let user_planes = e.get(this, HkpCharacterProxy::m_userPlanes);
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, NO_STORAGE);
    let count = user_planes.wrapping_add(e.mem.i32(planes + 4));
    let slab = stack_allocate(e, (count as u32).wrapping_shl(4));
    e.mem.set_u32(array + 8, (count as u32) | NO_STORAGE);
    e.mem.set_u32(array, slab);
    e.mem.set_u32(array + 0xc, slab);
}
fn normalized(e: &Engine, v: [f32; 4]) -> [f32; 4] {
    let scale = normalizing_scale(e, dot3(v, v));
    v.map(|lane| scale * lane)
}
fn normalizing_scale(e: &Engine, sum: f32) -> f32 {
    let zero: f32 = e.global(FLOAT_ZERO);
    let three: f32 = e.global(FLOAT_THREE);
    let half: f32 = e.global(FLOAT_HALF);
    let estimate = rsqrt_estimate(sum);
    let value = (half * estimate) * (three - (sum * estimate) * estimate);
    if sum == zero {
        0.0
    } else {
        value
    }
}
fn profile_record(e: &mut Engine, label: u32) {
    let stream = monitor_stream(e);
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
}
fn release_array_with_slab(e: &mut Engine, array: u32, element_shift: u32) {
    let slab = e.mem.u32(array + 0xc);
    release_stack_array(e, array, slab, element_shift);
}
fn reserve_array(e: &mut Engine, array: u32, needed: i32, element_size: u32) {
    let router = memory_router(e);
    let allocator = e.mem.u32(router + 0x10);
    let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK) as i32;
    if capacity < needed {
        let doubled = capacity.wrapping_add(capacity);
        let count = if needed < doubled { doubled } else { needed };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                count,
                element_size as i32
            )
        );
    }
}
fn scaled(v: [f32; 4], scale: f32) -> [f32; 4] {
    v.map(|lane| lane * scale)
}
fn store4(e: &mut Engine, addr: u32, v: [f32; 4]) {
    for (i, lane) in v.iter().enumerate() {
        e.mem.set_f32(
            addr.wrapping_add(4 * u32::try_from(i).expect("index fits in a game word")),
            *lane,
        );
    }
}
const ABS_MASK: u32 = 0x0101_7d10;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const FLOAT_HALF: u32 = 0x0101_6248;
const FLOAT_THREE: u32 = 0x0101_7718;
const FLOAT_ZERO: u32 = 0x0101_1d78;
const NO_STORAGE: u32 = 0x8000_0000;
const ROOT_CD_POINT_SIZE: u32 = 0x70;
fn memory_router(e: &mut Engine) -> u32 {
    typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e))
}
fn monitor_stream(e: &mut Engine) -> u32 {
    let index: u32 = e.global(MONITOR_SLOT);
    e.call(TLS_GET_VALUE, &args![index]).u32()
}
fn release_stack_array(e: &mut Engine, array: u32, slab_start: u32, element_shift: u32) {
    if e.mem.u32(array) == slab_start {
        e.mem.set_u32(array + 4, 0);
    }
    let router = memory_router(e);
    e.mem.set_u32(router, slab_start);
    let router = memory_router(e);
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if capacity & NO_STORAGE == 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & CAPACITY_MASK) << element_shift;
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, NO_STORAGE);
}
fn stack_allocate(e: &mut Engine, bytes: u32) -> u32 {
    let router = memory_router(e);
    let top = e.mem.u32(router);
    e.mem.set_u32(
        router,
        top.wrapping_add(bytes.wrapping_add(0x7f) & 0xffff_ff80),
    );
    top
}
fn sub4(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
const MONITOR_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn support_variant_body(e: &mut Engine, this: Ptr<HkpCharacterProxy>, v: u32, s: u32, f: u32) {
    let me = this.addr();
    profile_record(e, LABEL_CHECK_SUPPORT);
    fill_support_planes(e, this, f + 0x1c);
    make_vector_array(e, this, f + 0x2c, f + 0x1c);
    let vector_count = e
        .get(this, HkpCharacterProxy::m_userPlanes)
        .wrapping_add(e.mem.i32(f + 0x20));
    reserve_array(e, f + 0x2c, vector_count, 0x10);
    let flags_data = e.mem.u32(f + 0x2c);
    e.mem.set_i32(f + 0x30, vector_count);
    copy_quiet(e, f + 0x80, SOLVER_TIME_STEP);
    copy_quiet(e, f + 0x84, SOLVER_TIME_STEP);
    store4(e, f + 0xc0, [0.0; 4]);
    store4(e, f + 0x40, [0.0; 4]);
    let planes_data = e.mem.u32(f + 0x1c);
    let manifold_size = e.mem.u32(me + 0x78);
    e.mem.set_u32(f + 0x88, planes_data);
    let combined = add4(load4(e, me + 0x10), load4(e, v));
    store4(e, f + 0x50, combined);
    e.mem.set_u32(f + 0x8c, manifold_size);
    let up = load4(e, me + 0x40);
    store4(e, f + 0x70, up);
    let maximum_speed = e.mem.f32(me + 0x68);
    store4(e, f + 0x60, [maximum_speed; 4]);
    e.mem.set_u32(f + 0xb4, flags_data);
    typed_call!(
        FAMILY,
        0x00ca_d440,
        crate::havok::request_ops::hkpcharacterproxy::notify_listeners_at_slot_4(
            e,
            this.cast(),
            Ptr::<()>::new(me + 0x74),
            Ptr::<()>::new(f + 0x40)
        )
    );
    typed_call!(FAMILY,0x00d2_4360, crate::havok::group_ops::support_92_entries_are_sorted_by_key_then_by_length::the_search_state_sits_at_0x30_of_the_aligned_frame(e, Ptr::new(f + 0x40), Ptr::new(f + 0x90)));
    let relative = sub4(load4(e, f + 0xa0), load4(e, me + 0x10));
    let direction = load4(e, v);
    let along = dot3(direction, relative);
    store4(e, f + 0xa0, relative);
    let near_one: f64 = e.global(DOUBLE_NEAR_ONE);
    e.mem.set_u8(s, ((along as f64) < near_one) as u8);
    let negated = -along;
    let hundredth: f32 = e.global(ONE_HUNDREDTH);
    let residual = add4(scaled(direction, negated), relative);
    let residual_squared = dot3(residual, residual);
    e.mem.set_u8(s + 1, (hundredth < residual_squared) as u8);
    store4(e, s + 0x20, [0.0; 4]);
    store4(e, s + 0x10, [0.0; 4]);
    let count = e.mem.i32(f + 0x8c);
    if count <= 0 {
        e.mem.set_u8(s, 0);
    } else {
        let limit: f32 = e.global(SUPPORT_LIMIT);
        let planes = e.mem.u32(f + 0x1c);
        let flags = e.mem.u32(f + 0x2c);
        let mut contributing = 0i32;
        for i in 0..count as u32 {
            if e.mem.u8(flags.wrapping_add(i * 0x10)) == 0 {
                continue;
            }
            let plane = load4(e, planes.wrapping_add(i * 0x40));
            let along = dot3(plane, load4(e, v));
            if limit > along {
                let sum = add4(plane, load4(e, s + 0x10));
                store4(e, s + 0x10, sum);
                let second = add4(
                    load4(e, planes.wrapping_add(i * 0x40 + 0x10)),
                    load4(e, s + 0x20),
                );
                store4(e, s + 0x20, second);
                contributing += 1;
            }
        }
        if contributing <= 0 {
            e.mem.set_u8(s, 0);
        } else {
            let inverse = crate::native::to_float(1.0f64 / contributing as f64);
            let normal = normalized(e, load4(e, s + 0x10));
            store4(e, s + 0x10, normal);
            let averaged = scaled(load4(e, s + 0x20), inverse);
            store4(e, s + 0x20, averaged);
        }
    }
    profile_record(e, LABEL_END);
    release_array_with_slab(e, f + 0x2c, 4);
    release_array_with_slab(e, f + 0x1c, 6);
}
const DOUBLE_NEAR_ONE: u32 = 0x0106_d508;
const ONE_HUNDREDTH: u32 = 0x0101_3ea4;
fn construct_collector(e: &mut Engine, base: u32, inline: u32) {
    e.mem.set_u32(base, ALL_CD_POINT_COLLECTOR_VTABLE);
    copy_quiet(e, base + 4, FAR_DISTANCE);
    e.mem.set_u32(base + 0x10, inline);
    e.mem.set_u32(base + 0x14, 0);
    e.mem.set_u32(base + 0x18, INLINE_EIGHT);
}
fn destruct_collector(e: &mut Engine, base: u32, reset: bool) {
    e.mem.set_u32(base, ALL_CD_POINT_COLLECTOR_VTABLE);
    let router = memory_router(e);
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(base + 0x18);
    e.mem.set_u32(base + 0x14, 0);
    if capacity & NO_STORAGE == 0 {
        let data = e.mem.u32(base + 0x10);
        let bytes = (capacity & CAPACITY_MASK).wrapping_mul(ROOT_CD_POINT_SIZE);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    if reset {
        e.mem.set_u32(base + 0x10, 0);
        e.mem.set_u32(base + 0x18, NO_STORAGE);
        e.mem.set_u32(base, CD_POINT_COLLECTOR_VTABLE);
    }
}
const ALL_CD_POINT_COLLECTOR_VTABLE: u32 = 0x0104_da28;
const CD_POINT_COLLECTOR_VTABLE: u32 = 0x0104_da3c;
const FAR_DISTANCE: u32 = 0x0104_da48;
const INLINE_EIGHT: u32 = 0x8000_0008;
// Typed from 00cae900
pub fn hkp_character_proxy_check_support_with_collector(
    e: &mut Engine,
    this: Ptr<HkpCharacterProxy>,
    velocity: Ptr,
    info: Ptr,
    collector: Ptr,
) {
    e.with_stack(0x100, |e, frame| {
        support_check_body(
            e,
            this,
            velocity.addr(),
            info.addr(),
            collector,
            frame.addr(),
        );
    });
}

// Typed from 00caefd0
pub fn check_proxy_support(e: &mut Engine, this: Ptr<HkpCharacterProxy>, velocity: Ptr, info: Ptr) {
    e.with_stack(0xe0, |e, frame| {
        support_variant_body(e, this, velocity.addr(), info.addr(), frame.addr());
    });
}

// Typed from 00cafad0
pub fn integrate_with_local_collectors(
    e: &mut Engine,
    this: Ptr<HkpCharacterProxy>,
    step: Ptr,
    velocity: Ptr,
) {
    e.with_stack(0x750, |e, frame| {
        let f = frame.addr();
        construct_collector(e, f + 0x3b0, f + 0x3d0);
        construct_collector(e, f + 0x10, f + 0x30);
        e.call(
            0x00ca_de20,
            &args![
                this,
                step,
                velocity,
                Ptr::<()>::new(f + 0x3b0),
                Ptr::<()>::new(f + 0x10),
                0,
                0,
            ],
        );
        destruct_collector(e, f + 0x10, true);
        destruct_collector(e, f + 0x3b0, false);
    });
}

// Typed from 00cafbd0
pub fn hkp_character_proxy_integrate_with_collectors(
    e: &mut Engine,
    this: Ptr<HkpCharacterProxy>,
    step: Ptr,
    velocity: Ptr,
    cast_collector: Ptr,
    start_collector: Ptr,
) {
    e.call(
        0x00ca_de20,
        &args![this, step, velocity, cast_collector, start_collector, 0, 0,],
    );
}

// Typed from 00cafbf0
pub fn integrate_motion_state(
    e: &mut Engine,
    this: Ptr<HkpCharacterProxy>,
    step: Ptr,
    velocity: Ptr,
    out: Ptr,
    limit: i32,
) {
    e.with_stack(0x750, |e, frame| {
        let f = frame.addr();
        construct_collector(e, f + 0x3b0, f + 0x3d0);
        construct_collector(e, f + 0x10, f + 0x30);
        e.call(
            0x00ca_de20,
            &args![
                this,
                step,
                velocity,
                Ptr::<()>::new(f + 0x3b0),
                Ptr::<()>::new(f + 0x10),
                out,
                limit,
            ],
        );
        destruct_collector(e, f + 0x10, true);
        destruct_collector(e, f + 0x3b0, false);
    });
}

#[allow(clippy::too_many_arguments)] // Preserve the parameters of the translated helper.
fn integrate_rounds(
    e: &mut Engine,
    this: Ptr<HkpCharacterProxy>,
    step: Ptr,
    velocity: Ptr,
    cast_collector: Ptr,
    start_collector: Ptr,
    out: Ptr,
    limit: i32,
    f: u32,
) {
    let me = this.addr();
    let c1 = cast_collector.addr();
    let c2 = start_collector.addr();
    profile_record_wide(e);
    let has_out = out.addr() != 0;
    let position = typed_call!(
        FAMILY,
        0x00ca_c910,
        crate::havok::movement_ops::hkpcharacterproxy::hkp_character_proxy_get_position(
            e,
            this.cast()
        )
    )
    .cast::<()>();
    copy_bytes(e, f + 0x30, position.addr(), 16);
    let mut time_left = x87_quiet(e.mem.f32(step.addr() + 8));
    e.mem.set_u32(f + 0x48, 0);
    let tolerance_sum =
        crate::native::to_float(e.mem.f32(me + 0x5c) as f64 + e.mem.f32(me + 0x58) as f64);
    e.mem.set_f32(f + 0x74, tolerance_sum);
    copy_quiet(e, f + 0x70, ONE_HUNDREDTH);
    let mut iteration = 0i32;
    loop {
        let epsilon: f32 = e.global(EPSILON);
        if !(epsilon)
            .partial_cmp(&(time_left))
            .is_some_and(|order| order.is_lt())
        {
            break;
        }
        if iteration >= e.get(this, HkpCharacterProxy::m_maxCastIterations) {
            break;
        }
        profile_record(e, LABEL_INITIAL_CAST);
        let old = load4(e, me + 0x20);
        let current = load4(e, f + 0x30);
        store4(e, f + 0x60, add4(old, current));
        e.vcall(c1, 8, &args![]);
        e.vcall(c2, 8, &args![]);
        let phantom = e.mem.u32(me + 0x30);
        if has_out {
            let motion = e.vcall(phantom, 0x10, &args![]).u32();
            copy_bytes(e, motion + 0x30, f + 0x30, 16);
            typed_call!(
                FAMILY,
                0x00ca_caa0,
                crate::havok::movement_ops::hkpcharacterproxy::hkp_character_proxy_linear_cast(
                    e,
                    this.cast(),
                    iteration != 0,
                    Ptr::<()>::new(f + 0x60),
                    cast_collector,
                    start_collector
                )
            );
        } else {
            e.vcall(phantom, 0x38, &args![f + 0x30, f + 0x60, c1, c2]);
        }
        if e.mem.i32(c1 + 0x14) > 0 {
            typed_call!(FAMILY,0x00ca_bad0, crate::havok::object_ops::hkpallcdpointcollector::hkp_all_cd_point_collector_sort_hits(e, Ptr::new(c1)));
            let hits = e.mem.u32(c1 + 0x10);
            let count = e.mem.i32(c1 + 0x14);
            typed_call!(FAMILY,0x00ca_c890, crate::havok::movement_ops::hkpcharacterproxy::reweights_the_hits_against_the_vector(e, this.cast(), Ptr::new(hits), count, Ptr::<()>::new(me + 0x20)));
        }
        profile_record(e, LABEL_UPDATE_MANIFOLD);
        e.vcall(me, 0xc, &args![c2, c1, has_out]);

        let manifold_size = e.get(this, HkpCharacterProxy::m_manifoldSize);
        let user_planes = e.get(this, HkpCharacterProxy::m_userPlanes);
        let plane_capacity = manifold_size.wrapping_add(user_planes).wrapping_add(10);
        e.mem.set_u32(f + 0x18, 0);
        e.mem.set_u32(f + 0x1c, 0);
        e.mem.set_u32(f + 0x20, NO_STORAGE);
        let planes_slab = stack_allocate(e, (plane_capacity as u32).wrapping_shl(6));
        let manifold_size = e.get(this, HkpCharacterProxy::m_manifoldSize);
        e.mem.set_u32(f + 0x18, planes_slab);
        e.mem
            .set_u32(f + 0x20, (plane_capacity as u32) | NO_STORAGE);
        e.mem.set_u32(f + 0x24, planes_slab);
        e.mem.set_i32(f + 0x1c, manifold_size);
        if manifold_size > 0 {
            let mut plane_offset = 0u32;
            let mut hit_offset = 0u32;
            let mut index = 0i32;
            loop {
                let step_time = x87_quiet(e.mem.f32(step.addr() + 8));
                let planes = e.mem.u32(f + 0x18);
                let remaining = crate::native::to_float(step_time as f64 - time_left as f64);
                let hit = e.mem.u32(me + 0x74).wrapping_add(hit_offset);
                e.vcall(
                    me,
                    0x10,
                    &args![hit, planes.wrapping_add(plane_offset), remaining],
                );
                let slope = x87_quiet(e.mem.f32(me + 0xa4));
                typed_call!(FAMILY,0x00ca_dca0, crate::havok::movement_ops::hkpcharacterproxy::copies_a_plane_that_faces_the_displacement(e, Ptr::<()>::new(f + 0x18), index as u32, slope, Ptr::<()>::new(me + 0x40)));
                plane_offset = plane_offset.wrapping_add(0x40);
                hit_offset = hit_offset.wrapping_add(ROOT_CD_POINT_SIZE);
                index += 1;
                if index >= e.mem.i32(me + 0x78) {
                    break;
                }
            }
        }
        let plane_count = e.mem.i32(f + 0x1c);
        let free = ((e.mem.u32(f + 0x20) & CAPACITY_MASK) as i32).wrapping_sub(plane_count);
        let user_planes = e.get(this, HkpCharacterProxy::m_userPlanes);
        if free < user_planes {
            let needed = plane_count.wrapping_add(user_planes);
            let router = memory_router(e);
            let allocator = e.mem.u32(router + 0x10);
            let capacity = (e.mem.u32(f + 0x20) & CAPACITY_MASK) as i32;
            if capacity < needed {
                let doubled = capacity.wrapping_add(capacity);
                let count = if needed < doubled { doubled } else { needed };
                typed_call!(
                    FAMILY,
                    0x00c9_08c0,
                    crate::havok::world::reserve(
                        e,
                        Ptr::new(allocator),
                        Ptr::new(f + 0x18),
                        count,
                        0x40u32 as i32
                    )
                );
            }
        }
        profile_record(e, LABEL_SOLVE);

        let second_count = e
            .get(this, HkpCharacterProxy::m_userPlanes)
            .wrapping_add(e.mem.i32(f + 0x1c));
        let epsilon: f32 = e.global(EPSILON);
        store4(e, f + 0xf0, [epsilon; 4]);
        store4(e, f + 0x100, [0.0, 1.0, 0.0, 0.0]);
        store4(e, f + 0xc0, [0.0; 4]);
        store4(e, f + 0xd0, [0.0; 4]);
        let second_slab = stack_allocate(e, (second_count as u32).wrapping_shl(4));
        e.mem.set_f32(f + 0x110, x87_quiet(time_left));
        let travelled = load4(e, me + 0x10);
        store4(e, f + 0xe0, travelled);
        let speed_squared = dot3(travelled, travelled);
        e.mem.set_f32(f + 0x88, speed_squared);
        let plane_count = e.mem.u32(f + 0x1c);
        let planes_data = e.mem.u32(f + 0x18);
        e.mem.set_u32(f + 0x11c, plane_count);
        e.mem.set_u32(f + 0x128, (second_count as u32) | NO_STORAGE);
        e.mem.set_u32(f + 0x10, second_slab);
        e.mem.set_u32(f + 0x118, planes_data);
        let mut factor = 0.0f32;
        if 0.0 != speed_squared {
            let scale = normalizing_scale(e, speed_squared);
            let half: f64 = e.global(DOUBLE_HALF);
            let keep_distance = e.mem.f32(me + 0x58);
            factor = crate::native::to_float((scale as f64 * keep_distance as f64) * half);
        }
        e.mem.set_f32(f + 0x114, factor);
        store4(e, f + 0xd0, [0.0; 4]);
        let up = load4(e, me + 0x40);
        store4(e, f + 0x100, up);
        let maximum_speed = e.mem.f32(me + 0x68);
        store4(e, f + 0xf0, [maximum_speed; 4]);
        typed_call!(
            FAMILY,
            0x00ca_d440,
            crate::havok::request_ops::hkpcharacterproxy::notify_listeners_at_slot_4(
                e,
                this.cast(),
                Ptr::<()>::new(me + 0x74),
                Ptr::<()>::new(f + 0xd0)
            )
        );
        e.mem.set_u32(f + 0xb4, second_slab);
        typed_call!(FAMILY,0x00d2_4360, crate::havok::group_ops::support_92_entries_are_sorted_by_key_then_by_length::the_search_state_sits_at_0x30_of_the_aligned_frame(e, Ptr::new(f + 0xd0), Ptr::new(f + 0x90)));
        profile_record(e, LABEL_APPLY_SURFACE);
        typed_call!(FAMILY,0x00ca_cf80, crate::havok::movement_ops::hkpcharacterproxy::hkp_character_proxy_apply_surface_interactions(e, this.cast(), step, velocity, out, limit));
        profile_record(e, LABEL_CAST_MOVE);
        let old = load4(e, me + 0x20);
        let solved = load4(e, f + 0x90);
        let converged = lanes_within_tolerance(e, old, solved);
        e.mem.set_u32(f + 0xc0, converged as u32);
        let mut use_solved_step = converged;
        if !converged {
            let current = load4(e, f + 0x30);
            store4(e, f + 0x60, add4(solved, current));
            e.vcall(c1, 8, &args![]);
            let phantom = e.mem.u32(me + 0x30);
            if has_out {
                let motion = e.vcall(phantom, 0x10, &args![]).u32();
                copy_bytes(e, motion + 0x30, f + 0x30, 16);
                typed_call!(
                    FAMILY,
                    0x00ca_caa0,
                    crate::havok::movement_ops::hkpcharacterproxy::hkp_character_proxy_linear_cast(
                        e,
                        this.cast(),
                        true,
                        Ptr::<()>::new(f + 0x60),
                        cast_collector,
                        Ptr::new(0)
                    )
                );
            } else {
                e.vcall(phantom, 0x38, &args![f + 0x30, f + 0x60, c1, 0u32]);
            }
            if e.mem.i32(c1 + 0x14) <= 0 {
                use_solved_step = true;
            } else {
                typed_call!(FAMILY,0x00ca_bad0, crate::havok::object_ops::hkpallcdpointcollector::hkp_all_cd_point_collector_sort_hits(e, Ptr::new(c1)));
                let hits = e.mem.u32(c1 + 0x10);
                let count = e.mem.i32(c1 + 0x14);
                typed_call!(FAMILY,0x00ca_c890, crate::havok::movement_ops::hkpcharacterproxy::reweights_the_hits_against_the_vector(e, this.cast(), Ptr::new(hits), count, Ptr::<()>::new(f + 0x90)));
                drop_known_hits(e, this, c1, f);
                if e.mem.i32(c1 + 0x14) > 0 {
                    adopt_first_hit(e, this, c1, has_out);
                }
                if e.mem.u32(f + 0xc0) != 0 {
                    use_solved_step = true;
                }
            }
        }
        if use_solved_step {
            let solved = load4(e, f + 0x90);
            let current = load4(e, f + 0x30);
            let used = e.mem.f32(f + 0xb0);
            time_left = crate::native::to_float(time_left as f64 - used as f64);
            store4(e, f + 0x30, add4(solved, current));
        } else {
            e.mem.set_f64(f + 0xc0, time_left as f64);
            let used = typed_call!(
                FAMILY,
                0x00ca_cc50,
                crate::havok::movement_ops::hkpcharacterproxy::blends_the_result_toward_the_start(
                    e,
                    this.cast(),
                    Ptr::<()>::new(f + 0x90),
                    cast_collector,
                    Ptr::<()>::new(f + 0x60),
                    Ptr::<()>::new(f + 0x30)
                )
            );
            time_left = crate::native::to_float(e.mem.f64(f + 0xc0) - used as f64);
        }
        let solved = load4(e, f + 0x90);
        store4(e, me + 0x20, solved);

        let router = memory_router(e);
        e.mem.set_u32(router, second_slab);
        let router = memory_router(e);
        let allocator = e.mem.u32(router + 0x10);
        let second_capacity = e.mem.u32(f + 0x128);
        if second_capacity & NO_STORAGE == 0 {
            let bytes = (second_capacity & CAPACITY_MASK) << 4;
            e.vcall(allocator, 0x10, &args![second_slab, bytes]);
        }
        let slab = e.mem.u32(f + 0x24);
        if slab == e.mem.u32(f + 0x18) {
            e.mem.set_u32(f + 0x1c, 0);
        }
        let router = memory_router(e);
        e.mem.set_u32(router, slab);
        let router = memory_router(e);
        let allocator = e.mem.u32(router + 0x10);
        let capacity = e.mem.u32(f + 0x20);
        e.mem.set_u32(f + 0x1c, 0);
        if capacity & NO_STORAGE == 0 {
            let data = e.mem.u32(f + 0x18);
            let bytes = (capacity & CAPACITY_MASK) << 6;
            e.vcall(allocator, 0x10, &args![data, bytes]);
        }
        iteration += 1;
        e.mem.set_i32(f + 0x48, iteration);
        e.mem.set_u32(f + 0x18, 0);
        e.mem.set_u32(f + 0x20, NO_STORAGE);
    }
    copy_bytes(e, me + 0x10, f + 0xa0, 16);
    let phantom = e.mem.u32(me + 0x30);
    if has_out {
        let motion = e.vcall(phantom, 0x10, &args![]).u32();
        copy_bytes(e, motion + 0x30, f + 0x30, 16);
    } else {
        let tolerance = x87_quiet(e.mem.f32(f + 0x74));
        typed_call!(
            FAMILY,
            0x00c9_e990,
            crate::havok::sdk::hkpshapephantom::hkp_shape_phantom_set_position(
                e,
                Ptr::new(phantom),
                Ptr::new(f + 0x30),
                tolerance
            )
        );
    }
    profile_record(e, LABEL_INTEGRATE_END);
}
const DOUBLE_HALF: u32 = 0x0101_1588;
const EPSILON: u32 = 0x0104_da4c;
const LABEL_APPLY_SURFACE: u32 = 0x010c_84c4;
const LABEL_CAST_MOVE: u32 = 0x010c_84b8;
const LABEL_INITIAL_CAST: u32 = 0x010c_84f0;
const LABEL_INTEGRATE_END: u32 = 0x0107_6f38;
const LABEL_SOLVE: u32 = 0x010c_84d0;
const LABEL_UPDATE_MANIFOLD: u32 = 0x010c_84dc;

fn adopt_first_hit(e: &mut Engine, this: Ptr<HkpCharacterProxy>, collector: u32, has_out: bool) {
    let me = this.addr();
    let hit = e.mem.u32(collector + 0x10);
    e.call(0x00ca_d480, &args![this, hit]);
    reserve_more_if_full(e, me + 0x74, ROOT_CD_POINT_SIZE);
    let size = e.mem.u32(me + 0x78);
    let data = e.mem.u32(me + 0x74);
    let slot = size.wrapping_mul(ROOT_CD_POINT_SIZE).wrapping_add(data);
    if slot != 0 {
        copy_bytes(e, slot, hit, ROOT_CD_POINT_SIZE);
    }
    let size = e.mem.u32(me + 0x78);
    e.mem.set_u32(me + 0x78, size.wrapping_add(1));
    if e.mem.u8(me + 0xb0) != 0 {
        return;
    }
    let collidable = e.mem.u32(hit + 0x48);
    let body = collidable_owner(e, collidable, 1);
    if body != 0 && find_pointer(e, me + 0x8c, body) == -1 {
        if !has_out {
            typed_call!(
                FAMILY,
                0x00c9_c5b0,
                crate::havok::sdk::hkpentity::listener_add_makes_the_block_and_reuses_null_entries(
                    e,
                    Ptr::new(body),
                    me + 8
                )
            );
        }
        push_pointer(e, me + 0x8c, body);
    }
    let collidable = e.mem.u32(hit + 0x48);
    let phantom = collidable_owner(e, collidable, 2);
    if phantom != 0 && find_pointer(e, me + 0x98, phantom) == -1 {
        if !has_out {
            typed_call!(
                FAMILY,
                0x00d0_7da0,
                crate::havok::sdk::hkpphantom::add_listener_grows_a_full_array_first(
                    e,
                    Ptr::new(phantom),
                    me + 0xc
                )
            );
        }
        push_pointer(e, me + 0x98, phantom);
    }
}
fn copy_bytes(e: &mut Engine, dst: u32, src: u32, n: u32) {
    let bytes = e.mem.bytes(src, n);
    e.mem.write(dst, &bytes);
}

fn drop_known_hits(e: &mut Engine, this: Ptr<HkpCharacterProxy>, collector: u32, f: u32) {
    let hits = e.mem.u32(collector + 0x10);
    let mut index = typed_call!(
        FAMILY,
        0x00ca_cf10,
        crate::havok::movement_ops::hkpcharacterproxy::finds_the_closest_manifold_point(
            e,
            this.cast(),
            Ptr::new(hits)
        )
    );
    while index != -1 {
        let size = e.mem.i32(collector + 0x14).wrapping_sub(1);
        e.mem.set_i32(collector + 0x14, size);
        let bytes = (size as u32).wrapping_mul(ROOT_CD_POINT_SIZE);
        let data = e.mem.u32(collector + 0x10);
        if (bytes as i32) > 0 {
            copy_points(e, data, data.wrapping_add(ROOT_CD_POINT_SIZE), bytes);
        }
        if e.mem.i32(collector + 0x14) <= 0 {
            e.mem.set_u32(f + 0xc0, 1);
            return;
        }
        let data = e.mem.u32(collector + 0x10);
        index = typed_call!(
            FAMILY,
            0x00ca_cf10,
            crate::havok::movement_ops::hkpcharacterproxy::finds_the_closest_manifold_point(
                e,
                this.cast(),
                Ptr::new(data)
            )
        );
    }
}

fn profile_record_wide(e: &mut Engine) {
    let stream = monitor_stream(e);
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, LABEL_START_FIRST);
        e.mem.set_u32(cursor + 0xc, LABEL_START_SECOND);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 0x10);
    }
}

const LABEL_START_FIRST: u32 = 0x010c_8508;
const LABEL_START_SECOND: u32 = 0x010c_8500;
fn collidable_owner(e: &Engine, collidable: u32, kind: u8) -> u32 {
    if e.mem.u8(collidable + 0x18) == kind {
        collidable.wrapping_add(e.mem.i8(collidable + 0x10) as i32 as u32)
    } else {
        0
    }
}
fn copy_points(e: &mut Engine, dst: u32, src: u32, bytes: u32) {
    let mut done = 0;
    while done < bytes {
        let chunk = e.mem.u64(src.wrapping_add(done));
        e.mem.set_u64(dst.wrapping_add(done), chunk);
        done += 8;
    }
}
fn find_pointer(e: &Engine, array: u32, value: u32) -> i32 {
    let size = e.mem.i32(array + 4);
    let data = e.mem.u32(array);
    (0..size)
        .find(|i| e.mem.u32(data.wrapping_add(4 * *i as u32)) == value)
        .unwrap_or(-1)
}

fn push_pointer(e: &mut Engine, array: u32, value: u32) {
    reserve_more_if_full(e, array, 4);
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), value);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
fn reserve_more_if_full(e: &mut Engine, array: u32, element_size: u32) {
    let router = memory_router(e);
    let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                element_size as i32
            )
        );
    }
}

// Typed from 00cade20
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hkp_character_proxy_integrate_implementation(
    e: &mut Engine,
    this: Ptr<HkpCharacterProxy>,
    step: Ptr,
    velocity: Ptr,
    cast_collector: Ptr,
    start_collector: Ptr,
    out: Ptr,
    limit: i32,
) {
    e.with_stack(0x140, |e, frame| {
        integrate_rounds(
            e,
            this,
            step,
            velocity,
            cast_collector,
            start_collector,
            out,
            limit,
            frame.addr(),
        );
    });
}
