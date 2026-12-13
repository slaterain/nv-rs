use super::layouts::HkpCharacterProxy;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
const ROOT_CD_POINT_SIZE: u32 = 0x70;
fn dot3(a: [f32; 4], b: [f32; 4]) -> f32 {
    let product = |i: usize| a[i] * b[i];
    product(2) + (product(1) + product(0))
}
fn load4(e: &Engine, addr: u32) -> [f32; 4] {
    [0, 4, 8, 12].map(|o| e.mem.f32(addr.wrapping_add(o)))
}
const ACOS: u32 = 0x00ec_a1d0;
const FLOAT_ONE: u32 = 0x0101_2068;
const FLOAT_PI: u32 = 0x0102_b3c8;
fn copy_bytes(e: &mut Engine, dst: u32, src: u32, n: u32) {
    let bytes = e.mem.bytes(src, n);
    e.mem.write(dst, &bytes);
}
fn copy_quiet(e: &mut Engine, dst: u32, src: u32) {
    let bits = x87_quiet_bits(e.mem.u32(src));
    e.mem.set_u32(dst, bits);
}
fn store4(e: &mut Engine, addr: u32, v: [f32; 4]) {
    for (i, lane) in v.iter().enumerate() {
        e.mem.set_f32(
            addr.wrapping_add(4 * u32::try_from(i).expect("index fits in a game word")),
            *lane,
        );
    }
}
const DOUBLE_ZERO: u32 = 0x0101_2060;
const ONES_VECTOR: u32 = 0x010e_c7f0;
fn add4(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}
fn mul4(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
}
fn scaled(v: [f32; 4], scale: f32) -> [f32; 4] {
    v.map(|lane| lane * scale)
}
fn sub4(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}
const BODY_POINT_VELOCITY: u32 = 0x00ca_0c40;
const NEGATIVE_EPSILON: u32 = 0x010c_8440;
fn collidable_owner(e: &Engine, collidable: u32, kind: u8) -> u32 {
    if e.mem.u8(collidable + 0x18) == kind {
        collidable.wrapping_add(e.mem.i8(collidable + 0x10) as i32 as u32)
    } else {
        0
    }
}
fn shuffle_120(v: [f32; 4]) -> [f32; 4] {
    [v[1], v[2], v[0], v[3]]
}
fn shuffle_201(v: [f32; 4]) -> [f32; 4] {
    [v[2], v[0], v[1], v[3]]
}
const SAME_POINT_DISTANCE: u32 = 0x0101_e2bc;
const SURFACE_RECORD_SIZE: u32 = 0x30;
#[allow(clippy::too_many_arguments)] // Preserve the parameters of the translated helper.
fn surface_interaction_step(
    e: &mut Engine,
    this: Ptr<HkpCharacterProxy>,
    step: u32,
    velocity: u32,
    frame: u32,
    offset: u32,
    has_out: bool,
    cursor: &mut u32,
) {
    let me = this.addr();
    let manifold = e.mem.u32(me + 0x74);
    let entry = manifold.wrapping_add(offset);
    let collidable = e.mem.u32(entry + 0x48);
    let owner = collidable.wrapping_add(e.mem.i8(collidable + 0x10) as i32 as u32);
    let property_count = e.mem.i32(owner + 0x7c);
    let properties = e.mem.u32(owner + 0x78);
    let found = (0..property_count)
        .find(|i| e.mem.u32(properties.wrapping_add(16 * *i as u32)) == PROXY_PROPERTY_KEY);
    if let Some(index) = found {
        let value_low = e.mem.u32(properties.wrapping_add(16 * index as u32 + 8));
        let mut listener_index = e.mem.i32(me + 0x84).wrapping_sub(1);
        while listener_index >= 0 {
            let listeners = e.mem.u32(me + 0x80);
            let listener = e.mem.u32(listeners.wrapping_add(4 * listener_index as u32));
            if listener != 0 {
                let point = e.mem.u32(me + 0x74).wrapping_add(offset);
                e.vcall(listener, 0x10, &args![this, value_low, point]);
            }
            listener_index -= 1;
        }
    }
    let entry = e.mem.u32(me + 0x74).wrapping_add(offset);
    let collidable = e.mem.u32(entry + 0x48);
    if e.mem.u8(collidable + 0x18) != 1 {
        return;
    }
    let owner = collidable.wrapping_add(e.mem.i8(collidable + 0x10) as i32 as u32);
    if owner == 0 {
        return;
    }
    let motion_type = e.mem.u8(owner + 0xe8);
    if motion_type == 5 || motion_type == 4 {
        return;
    }
    let mut position = load4(e, entry);
    position[3] = x87_quiet(e.mem.f32(entry + 0x1c));
    store4(e, frame + 0x40, position);
    let normal = load4(e, entry + 0x10);
    store4(e, frame + 0x50, normal);
    e.mem.set_u32(frame + 0x70, owner);
    let motion = owner + 0xe0;
    e.mem.set_u32(frame + 0x30, motion);
    let arm = sub4(position, load4(e, owner + 0x140));
    let spin = load4(e, owner + 0x1c0);
    let cross = sub4(
        mul4(shuffle_201(arm), shuffle_120(spin)),
        mul4(shuffle_120(arm), shuffle_201(spin)),
    );
    let relative = sub4(add4(cross, load4(e, owner + 0x1b0)), load4(e, me + 0x10));
    let closing = dot3(relative, normal);
    e.mem.set_f32(frame + 0x68, closing);
    let nine_tenths: f64 = e.global(DOUBLE_NINE_TENTHS);
    let mut push = crate::native::to_float(-(closing as f64) * nine_tenths);
    let distance = position[3];
    if distance < 0.0 {
        let step_value = e.mem.f32(step + 0xc);
        let four_tenths: f64 = e.global(DOUBLE_FOUR_TENTHS);
        push = crate::native::to_float(
            (distance as f64 * step_value as f64) * four_tenths + push as f64,
        );
    }
    let mut impulse = [0.0f32; 4];
    store4(e, frame + 0x90, position);
    if push < 0.0 {
        e.vcall(motion, 0x28, &args![frame + 0xc0]);
        let arm = sub4(load4(e, frame + 0x40), load4(e, owner + 0x140));
        let moment = sub4(
            mul4(shuffle_201(normal), shuffle_120(arm)),
            mul4(shuffle_120(normal), shuffle_201(arm)),
        );
        store4(e, frame + 0xa0, moment);
        typed_call!(
            FAMILY,
            0x00c7_f750,
            crate::havok::maths::set_mul3(
                e,
                Ptr::new(frame + 0xb0),
                Ptr::new(frame + 0xc0),
                Ptr::new(frame + 0xa0)
            )
        );
        let along = dot3(load4(e, frame + 0xb0), load4(e, frame + 0xa0));
        let inverse_mass = e.mem.f32(owner + 0x1ac);
        let denominator = crate::native::to_float(along as f64 + inverse_mass as f64);
        let mut strength = crate::native::to_float(push as f64 / denominator as f64);
        let strength_limit =
            crate::native::to_float(-(e.mem.f32(me + 0x6c) as f64) * e.mem.f32(step + 8) as f64);
        if strength_limit > strength {
            strength = strength_limit;
        }
        impulse = scaled(normal, strength);
    }
    let step_scaled = x87_quiet(e.mem.f32(step + 8));
    let velocity_vector = load4(e, velocity);
    let product = mul4(mul4([step_scaled; 4], velocity_vector), normal);
    let mut along_velocity = product[2] + (product[1] + product[0]);
    if closing < 0.0 {
        along_velocity = crate::native::to_float(along_velocity as f64 - closing as f64);
    }
    let negative_epsilon: f32 = e.global(NEGATIVE_EPSILON);
    if along_velocity < negative_epsilon {
        along_velocity =
            crate::native::to_float(along_velocity as f64 * e.mem.f32(me + 0x70) as f64);
        impulse = add4(scaled(normal, along_velocity), impulse);
    }
    store4(e, frame + 0x80, impulse);
    let mut listener_index = e.mem.i32(me + 0x84).wrapping_sub(1);
    while listener_index >= 0 {
        let listeners = e.mem.u32(me + 0x80);
        let listener = e.mem.u32(listeners.wrapping_add(4 * listener_index as u32));
        if listener != 0 {
            e.vcall(listener, 0x14, &args![this, frame + 0x40, frame + 0x80]);
        }
        listener_index -= 1;
    }
    let impulse = load4(e, frame + 0x80);
    if has_out {
        let record = *cursor;
        e.mem.set_u32(record + 0x20, owner);
        copy_bytes(e, record + 0x10, frame + 0x90, 16);
        store4(e, record, impulse);
        *cursor = record.wrapping_add(SURFACE_RECORD_SIZE);
    } else {
        typed_call!(
            FAMILY,
            0x00c9_c1d0,
            crate::havok::bodies::activate(e, Ptr::new(owner))
        );
        e.vcall(motion, 0x50, &args![frame + 0x80, frame + 0x90]);
    }
}
const DOUBLE_FOUR_TENTHS: u32 = 0x0102_90c0;
const DOUBLE_NINE_TENTHS: u32 = 0x0106_b9e8;
const PROXY_PROPERTY_KEY: u32 = 0x1300;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const COS: u32 = 0x00ec_9f70;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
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
const FLOAT_HALF: u32 = 0x0101_6248;
const FLOAT_THREE: u32 = 0x0101_7718;
const FLOAT_ZERO: u32 = 0x0101_1d78;
fn find_pointer(e: &Engine, array: u32, value: u32) -> i32 {
    let size = e.mem.i32(array + 4);
    let data = e.mem.u32(array);
    (0..size)
        .find(|i| e.mem.u32(data.wrapping_add(4 * *i as u32)) == value)
        .unwrap_or(-1)
}
fn remove_pointer_at(e: &mut Engine, array: u32, index: i32) {
    let size = e.mem.i32(array + 4).wrapping_sub(1);
    e.mem.set_i32(array + 4, size);
    if size != index {
        let data = e.mem.u32(array);
        let last = e.mem.u32(data.wrapping_add((size as u32).wrapping_mul(4)));
        e.mem
            .set_u32(data.wrapping_add((index as u32).wrapping_mul(4)), last);
    }
}
fn forget_owner(e: &mut Engine, proxy: u32, kind: u8, who: u32, list: u32) {
    let mut index = e.mem.i32(proxy + 0x78).wrapping_sub(1);
    while index >= 0 {
        let data = e.mem.u32(proxy + 0x74);
        let entry = data.wrapping_add((index as u32).wrapping_mul(ROOT_CD_POINT_SIZE));
        let collidable = e.mem.u32(entry + 0x48);
        let owner = collidable_owner(e, collidable, kind);
        if owner == who {
            let size = e.mem.i32(proxy + 0x78).wrapping_sub(1);
            e.mem.set_i32(proxy + 0x78, size);
            if size != index {
                let last = e
                    .mem
                    .u32(proxy + 0x74)
                    .wrapping_add((size as u32).wrapping_mul(ROOT_CD_POINT_SIZE));
                copy_points(e, entry, last, ROOT_CD_POINT_SIZE);
            }
        }
        index -= 1;
    }
    let found = find_pointer(e, proxy + list, who);
    remove_pointer_at(e, proxy + list, found);
}
fn copy_points(e: &mut Engine, dst: u32, src: u32, bytes: u32) {
    let mut done = 0;
    while done < bytes {
        let chunk = e.mem.u64(src.wrapping_add(done));
        e.mem.set_u64(dst.wrapping_add(done), chunk);
        done += 8;
    }
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const NAME_LISTENERS: u32 = 0x010c_8444;
const NAME_MANIFOLD: u32 = 0x010c_8460;
const NAME_OVERLAPS: u32 = 0x010c_8450;
const NO_STORAGE: u32 = 0x8000_0000;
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
fn memory_router(e: &mut Engine) -> u32 {
    typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e))
}
const BASE_ENTITY_LISTENER_VTABLE: u32 = 0x0102_f13c;
const BASE_PHANTOM_LISTENER_VTABLE: u32 = 0x0104_e3d0;
const ENTITY_LISTENER_VTABLE: u32 = 0x010c_8488;
const PHANTOM_LISTENER_VTABLE: u32 = 0x010c_8470;
const PROXY_VTABLE: u32 = 0x010c_84a4;
const REFERENCED_OBJECT_VTABLE: u32 = 0x0102_e388;
fn free_hk_array(e: &mut Engine, array: u32, element_size: u32) {
    let router = memory_router(e);
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if capacity & NO_STORAGE == 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & CAPACITY_MASK).wrapping_mul(element_size);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, NO_STORAGE);
}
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
const NEAREST_LIMIT: u32 = 0x0105_6528;
const ROOT_CD_POINT_ASSIGN: u32 = 0x0062_12c0;
fn append_point(e: &mut Engine, proxy: u32, point: u32) {
    reserve_more_if_full(e, proxy + 0x74, ROOT_CD_POINT_SIZE);
    let size = e.mem.u32(proxy + 0x78);
    let data = e.mem.u32(proxy + 0x74);
    let slot = size.wrapping_mul(ROOT_CD_POINT_SIZE).wrapping_add(data);
    if slot != 0 {
        copy_bytes(e, slot, point, ROOT_CD_POINT_SIZE);
    }
    e.mem.set_u32(proxy + 0x78, size.wrapping_add(1));
}
fn prune_close_points(e: &mut Engine, this: Ptr<HkpCharacterProxy>) {
    let me = this.addr();
    let mut i = e.mem.i32(me + 0x78).wrapping_sub(1);
    let mut offset = (i as u32).wrapping_mul(ROOT_CD_POINT_SIZE);
    while i > 0 {
        let next = i - 1;
        let mut j = next;
        let mut other_offset = offset.wrapping_sub(ROOT_CD_POINT_SIZE);
        while j >= 0 {
            let data = e.mem.u32(me + 0x74);
            let distance = typed_call!(FAMILY,0x00ca_fd90, crate::havok::movement_ops::hkpcharacterproxy::measures_how_far_apart_two_contacts_are(e, this.cast(), Ptr::<()>::new(data.wrapping_add(offset)), Ptr::<()>::new(data.wrapping_add(other_offset))));
            let tenth: f64 = e.global(DOUBLE_TENTH);
            if (distance as f64) < tenth {
                let data = e.mem.u32(me + 0x74);
                e.call(
                    0x00ca_d4c0,
                    &args![this, Ptr::<()>::new(data.wrapping_add(offset))],
                );
                let size = e.mem.i32(me + 0x78).wrapping_sub(1);
                e.mem.set_i32(me + 0x78, size);
                if size != i {
                    let data = e.mem.u32(me + 0x74);
                    let last = data.wrapping_add((size as u32).wrapping_mul(ROOT_CD_POINT_SIZE));
                    copy_points(e, data.wrapping_add(offset), last, ROOT_CD_POINT_SIZE);
                }
                break;
            }
            j -= 1;
            other_offset = other_offset.wrapping_sub(ROOT_CD_POINT_SIZE);
        }
        i = next;
        offset = offset.wrapping_sub(ROOT_CD_POINT_SIZE);
    }
}
fn rebuild_owner_lists(e: &mut Engine, this: Ptr<HkpCharacterProxy>, keep: bool) {
    let me = this.addr();
    let mut index = 0i32;
    let mut offset = 0u32;
    if e.mem.i32(me + 0x78) <= 0 {
        return;
    }
    loop {
        let entry = e.mem.u32(me + 0x74).wrapping_add(offset);
        let collidable = e.mem.u32(entry + 0x48);
        let body = collidable_owner(e, collidable, 1);
        if body != 0 && find_pointer(e, me + 0x8c, body) == -1 {
            if !keep {
                typed_call!(FAMILY,0x00c9_c5b0, crate::havok::sdk::hkpentity::listener_add_makes_the_block_and_reuses_null_entries(e, Ptr::new(body), me + 8));
            }
            push_pointer(e, me + 0x8c, body);
        }
        let entry = e.mem.u32(me + 0x74).wrapping_add(offset);
        let collidable = e.mem.u32(entry + 0x48);
        let phantom = collidable_owner(e, collidable, 2);
        if phantom != 0 && find_pointer(e, me + 0x98, phantom) == -1 {
            if !keep {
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
        index += 1;
        offset = offset.wrapping_add(ROOT_CD_POINT_SIZE);
        if index >= e.mem.i32(me + 0x78) {
            break;
        }
    }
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
const DOUBLE_TENTH: u32 = 0x0101_ffa0;
const DOUBLE_TEN: u32 = 0x0102_0758;
// Typed from 00cac890
pub fn reweights_the_hits_against_the_vector(
    e: &mut Engine,
    _this: Ptr<HkpCharacterProxy>,
    hits: Ptr,
    count: i32,
    vector: Ptr,
) {
    let direction = load4(e, vector.addr());
    let mut remaining = count.wrapping_sub(1);
    let mut hit = hits.addr();
    while remaining >= 0 {
        let weight = x87_quiet(e.mem.f32(hit.wrapping_add(0x1c)));
        let normal = load4(e, hit.wrapping_add(0x10));
        e.mem.set_f32(hit.wrapping_add(0xc), weight);
        let dot = dot3(normal, direction);
        e.mem.set_f32(
            hit.wrapping_add(0x1c),
            crate::native::to_float(weight as f64 * -(dot as f64)),
        );
        hit = hit.wrapping_add(ROOT_CD_POINT_SIZE);
        remaining -= 1;
    }
}

// Typed from 00cac910
pub fn hkp_character_proxy_get_position(e: &mut Engine, this: Ptr<HkpCharacterProxy>) -> Ptr {
    let phantom = e.get(this, HkpCharacterProxy::m_shapePhantom);
    let motion_state = e.mem.u32(phantom.addr() + 0x18);
    Ptr::new(motion_state.wrapping_add(0x30))
}

// Typed from 00cac920
pub fn hkp_character_proxy_set_position(
    e: &mut Engine,
    this: Ptr<HkpCharacterProxy>,
    position: Ptr,
) {
    let tolerance = e.get(this, HkpCharacterProxy::m_keepContactTolerance);
    let distance = e.get(this, HkpCharacterProxy::m_keepDistance);
    let sum = crate::native::to_float(tolerance as f64 + distance as f64);
    let phantom = e.get(this, HkpCharacterProxy::m_shapePhantom);
    typed_call!(
        FAMILY,
        0x00c9_e990,
        crate::havok::sdk::hkpshapephantom::hkp_shape_phantom_set_position(
            e, phantom, position, sum
        )
    );
}

// Typed from 00cac950
pub fn hkp_character_proxy_get_linear_velocity(
    _e: &mut Engine,
    this: Ptr<HkpCharacterProxy>,
) -> Ptr {
    this.at(HkpCharacterProxy::m_velocity).cast()
}

// Typed from 00cac9a0
pub fn fills_the_cinfo_from_the_proxy(e: &mut Engine, this: Ptr<HkpCharacterProxy>, cinfo: Ptr) {
    let out = cinfo.addr();
    let me = this.addr();
    let position = typed_call!(
        FAMILY,
        0x00ca_c910,
        crate::havok::movement_ops::hkpcharacterproxy::hkp_character_proxy_get_position(
            e,
            this.cast()
        )
    )
    .cast::<()>();
    copy_bytes(e, out, position.addr(), 16);
    copy_bytes(e, out + 0x10, me + 0x10, 16);
    let phantom = e.mem.u32(me + 0x30);
    e.mem.set_u32(out + 0x48, phantom);
    copy_quiet(e, out + 0x20, me + 0x34);
    copy_quiet(e, out + 0x24, me + 0x38);
    copy_quiet(e, out + 0x28, me + 0x5c);
    copy_bytes(e, out + 0x30, me + 0x40, 16);
    copy_quiet(e, out + 0x40, me + 0x50);
    copy_quiet(e, out + 0x44, me + 0x54);
    copy_quiet(e, out + 0x4c, me + 0x58);
    copy_quiet(e, out + 0x50, me + 0x60);
    let user_planes = e.mem.u32(me + 0x64);
    e.mem.set_u32(out + 0x54, user_planes);
    copy_quiet(e, out + 0x58, me + 0x68);
    copy_quiet(e, out + 0x5c, me + 0x6c);
    copy_quiet(e, out + 0x60, me + 0x70);
    let cosine = x87_quiet(e.get(this, HkpCharacterProxy::m_maxSlopeCosine));
    let one: f32 = e.global(FLOAT_ONE);
    let slope = if !(cosine.abs())
        .partial_cmp(&(one))
        .is_some_and(|order| order.is_ge())
    {
        crate::native::to_float(e.call(ACOS, &args![cosine as f64]).f64())
    } else if 0.0 < cosine {
        0.0
    } else {
        e.global(FLOAT_PI)
    };
    e.mem.set_f32(out + 0x64, slope);
    copy_quiet(e, out + 0x68, me + 0xa8);
    let iterations = e.mem.u32(me + 0xac);
    e.mem.set_u32(out + 0x6c, iterations);
    let refresh = e.mem.u8(me + 0xb0);
    e.mem.set_u8(out + 0x70, refresh);
}

// Typed from 00cacaa0
pub fn hkp_character_proxy_linear_cast(
    e: &mut Engine,
    this: Ptr<HkpCharacterProxy>,
    use_world: bool,
    input: Ptr,
    cast_collector: Ptr,
    start_collector: Ptr,
) {
    let phantom = e.get(this, HkpCharacterProxy::m_shapePhantom).addr();
    let world = e.mem.u32(phantom + 8);
    let collidable = phantom + 0x10;
    if use_world {
        typed_call!(
            FAMILY,
            0x00c9_2430,
            crate::havok::hkpworld_g::linear_cast(
                e,
                Ptr::new(world),
                collidable,
                input.addr(),
                cast_collector.addr(),
                start_collector.addr()
            )
        );
        return;
    }
    let world_input = e.mem.u32(world + 0x78);
    let old_displacement = load4(e, this.addr() + 0x20);
    let length = dot3(old_displacement, old_displacement).sqrt();
    e.with_stack(0x80, |e, frame| {
        let q = frame.addr();
        for offset in [0u32, 4, 8, 12, 16, 20] {
            let word = e.mem.u32(world_input + offset);
            e.mem.set_u32(q + offset, word);
        }
        copy_quiet(e, q + 8, input.addr() + 0x14);
        for offset in [0x20u32, 0x30, 0x40] {
            copy_bytes(e, q + offset, world_input + offset, 16);
        }
        store4(e, q + 0x50, old_displacement);
        copy_quiet(e, q + 0x60, input.addr() + 0x10);
        e.mem.set_f32(q + 0x64, x87_quiet(length));
        let tail = e.mem.u32(world_input + 0x70);
        e.mem.set_u32(q + 0x68, tail);
        let kind = e.vcall(phantom, 0x14, &args![]).u32();
        let data = e.mem.u32(phantom + 0x160);
        let mut index = e.mem.i32(phantom + 0x164).wrapping_sub(1);
        if kind == 1 {
            let table = e.mem.u32(world + 0x80);
            while index >= 0 {
                let other = e.mem.u32(data.wrapping_add(4 * index as u32));
                let first_shape = e.mem.u32(collidable);
                let second_shape = e.mem.u32(other);
                let pair = e
                    .mem
                    .u32(first_shape + 0xc)
                    .wrapping_add(13)
                    .wrapping_mul(32)
                    .wrapping_add(e.mem.u32(second_shape + 0xc));
                let cell = e.mem.u8(table.wrapping_add(pair)) as u32;
                let function = e.mem.u32(table.wrapping_add(cell * 0x14 + 0x9ac));
                e.call(
                    function,
                    &args![collidable, other, q, cast_collector, start_collector],
                );
                index -= 1;
            }
        } else {
            while index >= 0 {
                let entry = data.wrapping_add(8 * index as u32);
                let object = e.mem.u32(entry);
                let other = e.mem.u32(entry + 4);
                e.vcall(
                    object,
                    0x14,
                    &args![collidable, other, q, cast_collector, start_collector],
                );
                index -= 1;
            }
        }
    });
}

// Typed from 00cacc50
pub fn blends_the_result_toward_the_start(
    e: &mut Engine,
    this: Ptr<HkpCharacterProxy>,
    displacement: Ptr,
    cast: Ptr,
    start: Ptr,
    result: Ptr,
) -> f32 {
    let a = load4(e, displacement.addr());
    let hit = e.mem.u32(cast.addr() + 0x10);
    let fraction = e.mem.f32(hit + 0xc);
    let keep_distance = e.get(this, HkpCharacterProxy::m_keepDistance);
    let length_squared = dot3(a, a);
    let along = dot3(load4(e, hit + 0x10), a);
    let length = x87_quiet(length_squared.sqrt());
    let cosine = crate::native::to_float(along as f64 / length as f64);
    let travelled = crate::native::to_float(keep_distance as f64 / -(cosine as f64));
    let t = crate::native::to_float(fraction as f64 - travelled as f64 / length as f64);
    let upper = if t < 1.0 { t } else { 1.0 };
    let zero: f64 = e.global(DOUBLE_ZERO);
    let blend = if (upper as f64) < zero { 0.0 } else { upper };
    let ones = load4(e, ONES_VECTOR);
    let current = load4(e, result.addr());
    let target = load4(e, start.addr());
    let keep = mul4(sub4(ones, [blend; 4]), current);
    let move_toward = scaled(target, blend);
    store4(e, result.addr(), add4(keep, move_toward));
    let weight = e.mem.f32(displacement.addr() + 0x20);
    crate::native::to_float(weight as f64 * blend as f64)
}

// Typed from 00cacd60
pub fn hkp_character_proxy_extract_surface_constraint_info(
    e: &mut Engine,
    this: Ptr<HkpCharacterProxy>,
    hit: Ptr,
    info: Ptr,
    time: f32,
) {
    let me = this.addr();
    let p = hit.addr();
    let r = info.addr();
    copy_bytes(e, r, p + 0x10, 16);
    let distance = x87_quiet(e.mem.f32(r + 0xc));
    let keep_distance = e.mem.f32(me + 0x58);
    e.mem.set_f32(
        r + 0xc,
        crate::native::to_float(distance as f64 - keep_distance as f64),
    );
    copy_quiet(e, r + 0x20, me + 0x38);
    copy_quiet(e, r + 0x2c, me + 0x34);
    copy_quiet(e, r + 0x24, me + 0x50);
    copy_quiet(e, r + 0x28, me + 0x54);
    store4(e, r + 0x10, [0.0; 4]);
    e.mem.set_u32(r + 0x30, 0);
    let collidable = e.mem.u32(p + 0x48);
    let owner = collidable_owner(e, collidable, 1);
    if owner != 0 {
        let body_type = e.mem.u8(owner + 0xe8);
        if body_type == 5 || body_type == 4 {
            e.call(BODY_POINT_VELOCITY, &args![owner, hit, r + 0x10]);
        } else {
            let factor = x87_quiet(e.mem.f32(owner + 0x14c));
            let linear = scaled(
                sub4(load4(e, owner + 0x140), load4(e, owner + 0x130)),
                factor,
            );
            let angular = scaled(load4(e, owner + 0x180), factor);
            let offset = sub4(load4(e, p), load4(e, owner + 0x140));
            let cross = sub4(
                mul4(shuffle_120(angular), shuffle_201(offset)),
                mul4(shuffle_201(angular), shuffle_120(offset)),
            );
            store4(e, r + 0x10, add4(cross, linear));
        }
        let plane = load4(e, r);
        let velocity = load4(e, r + 0x10);
        let rate = x87_quiet(e.mem.f32(r + 0xc));
        let along = dot3(velocity, plane);
        e.mem.set_f32(
            r + 0xc,
            crate::native::to_float(rate as f64 - along as f64 * time as f64),
        );
        if e.mem.u8(owner + 0xe8) == 5 {
            e.mem.set_u32(r + 0x30, 2);
        }
        if e.mem.u8(owner + 0xe8) == 4 {
            e.mem.set_u32(r + 0x30, 1);
        }
    }
    let negative_epsilon: f32 = e.global(NEGATIVE_EPSILON);
    let depth = e.mem.f32(r + 0xc);
    if negative_epsilon > depth {
        let recovery = x87_quiet(e.mem.f32(me + 0xa8));
        let speed = crate::native::to_float(recovery as f64 * -(x87_quiet(depth) as f64));
        let normal = load4(e, p + 0x10);
        let velocity = load4(e, r + 0x10);
        store4(e, r + 0x10, add4(scaled(normal, speed), velocity));
        e.mem.set_f32(r + 0xc, 0.0);
    }
}

// Typed from 00cacf10
pub fn finds_the_closest_manifold_point(
    e: &mut Engine,
    this: Ptr<HkpCharacterProxy>,
    hit: Ptr,
) -> i32 {
    let mut best = -1;
    let mut nearest = x87_quiet(e.global::<f32>(SAME_POINT_DISTANCE));
    let manifold = e.get(this, HkpCharacterProxy::m_manifold).addr();
    let size = e.get(this, HkpCharacterProxy::m_manifoldSize);
    let mut index = 0;
    while index < size {
        let entry = manifold.wrapping_add(index as u32 * ROOT_CD_POINT_SIZE);
        let distance = x87_quiet(typed_call!(
            FAMILY,
            0x00ca_fd90,
            crate::havok::movement_ops::hkpcharacterproxy::measures_how_far_apart_two_contacts_are(
                e,
                this.cast(),
                hit,
                Ptr::new(entry)
            )
        ));
        if nearest > distance {
            nearest = distance;
            best = index;
        }
        index += 1;
    }
    best
}

// Typed from 00cacf80
pub fn hkp_character_proxy_apply_surface_interactions(
    e: &mut Engine,
    this: Ptr<HkpCharacterProxy>,
    step: Ptr,
    velocity: Ptr,
    out: Ptr,
    limit: i32,
) {
    let has_out = out.addr() != 0;
    let mut count = e.get(this, HkpCharacterProxy::m_manifoldSize);
    let mut cursor = 0u32;
    if has_out {
        if limit < count {
            count = limit;
        }
        cursor = e.mem.u32(out.addr());
    }
    e.with_stack(0x100, |e, frame| {
        let mut offset = 0u32;
        let mut remaining = count;
        while remaining > 0 {
            surface_interaction_step(
                e,
                this,
                step.addr(),
                velocity.addr(),
                frame.addr(),
                offset,
                has_out,
                &mut cursor,
            );
            offset = offset.wrapping_add(ROOT_CD_POINT_SIZE);
            remaining -= 1;
        }
    });
    if has_out {
        let written =
            (cursor.wrapping_sub(e.mem.u32(out.addr())) as i32) / SURFACE_RECORD_SIZE as i32;
        if written < limit {
            e.mem.set_u32(cursor + 0x20, 0);
        }
    }
}

// Typed from 00cad500
pub fn sets_the_proxy_up_from_the_cinfo(e: &mut Engine, this: Ptr<HkpCharacterProxy>, cinfo: Ptr) {
    let me = this.addr();
    let source = cinfo.addr();
    let new_phantom = e.mem.u32(source + 0x48);
    e.call(ADD_REFERENCE, &args![new_phantom]);
    let old_phantom = e.mem.u32(me + 0x30);
    if old_phantom != 0 {
        e.call(REMOVE_REFERENCE, &args![old_phantom]);
    }
    copy_bytes(e, me + 0x10, source + 0x10, 16);
    copy_quiet(e, me + 0x34, source + 0x20);
    copy_quiet(e, me + 0x38, source + 0x24);
    copy_quiet(e, me + 0x5c, source + 0x28);
    copy_quiet(e, me + 0x50, source + 0x40);
    copy_quiet(e, me + 0x54, source + 0x44);
    copy_quiet(e, me + 0x58, source + 0x4c);
    let phantom = e.mem.u32(source + 0x48);
    e.mem.set_u32(me + 0x30, phantom);
    copy_quiet(e, me + 0x60, source + 0x50);
    let user_planes = e.mem.u32(source + 0x54);
    e.mem.set_u32(me + 0x64, user_planes);
    copy_quiet(e, me + 0x68, source + 0x58);
    copy_quiet(e, me + 0x6c, source + 0x5c);
    copy_quiet(e, me + 0x70, source + 0x60);
    let slope = x87_quiet(e.mem.f32(source + 0x64));
    let cosine = crate::native::to_float(e.call(COS, &args![slope as f64]).f64());
    e.mem.set_f32(me + 0xa4, cosine);
    copy_quiet(e, me + 0xa8, source + 0x68);
    let iterations = e.mem.u32(source + 0x6c);
    e.mem.set_u32(me + 0xac, iterations);
    let refresh = e.mem.u8(source + 0x70);
    e.mem.set_u8(me + 0xb0, refresh);
    let up = load4(e, source + 0x30);
    store4(e, me + 0x40, up);
    let up = normalized(e, up);
    store4(e, me + 0x40, up);
    let in_world = e.mem.u32(phantom + 8);
    if in_world != 0 {
        typed_call!(
            FAMILY,
            0x00ca_c920,
            crate::havok::movement_ops::hkpcharacterproxy::hkp_character_proxy_set_position(
                e,
                this.cast(),
                cinfo
            )
        );
    }
    store4(e, me + 0x20, [0.0; 4]);
    let mut index = 0;
    while e.mem.i32(me + 0x90) > index {
        let bodies = e.mem.u32(me + 0x8c);
        let body = e.mem.u32(bodies.wrapping_add(4 * index as u32));
        typed_call!(
            FAMILY,
            0x00c9_c670,
            crate::havok::sdk::hkpentity::listener_remove_writes_before_the_data_when_absent(
                e,
                Ptr::new(body),
                me + 8
            )
        );
        index += 1;
    }
    e.mem.set_u32(me + 0x90, 0);
    let mut index = 0;
    while e.mem.i32(me + 0x9c) > index {
        let phantoms = e.mem.u32(me + 0x98);
        let other = e.mem.u32(phantoms.wrapping_add(4 * index as u32));
        typed_call!(
            FAMILY,
            0x00d0_7c10,
            crate::havok::sdk::hkpphantom::remove_listener_shifts_the_rest_down(
                e,
                Ptr::new(other),
                me + 0xc
            )
        );
        index += 1;
    }
    e.mem.set_u32(me + 0x9c, 0);
    e.mem.set_u32(me + 0x78, 0);
    let phantom = e.mem.u32(me + 0x30);
    let property_count = e.mem.i32(phantom + 0x7c);
    let properties = e.mem.u32(phantom + 0x78);
    let has_property = (0..property_count)
        .any(|i| e.mem.u32(properties.wrapping_add(16 * i as u32)) == PROXY_PROPERTY_KEY);
    if !has_property {
        typed_call!(
            FAMILY,
            0x00cd_2be0,
            crate::havok::sdk::hkpworldobject::hkp_world_object_add_property(
                e,
                Ptr::new(phantom),
                PROXY_PROPERTY_KEY,
                me,
                0u32
            )
        );
    }
}

// Typed from 00cad6f0
pub fn removes_a_listener_by_moving_the_last_one_in(
    e: &mut Engine,
    this: Ptr<HkpCharacterProxy>,
    listener: Ptr,
) {
    let array = this.addr() + 0x80;
    let index = find_pointer(e, array, listener.addr());
    remove_pointer_at(e, array, index);
}

// Typed from 00cad740
pub fn hkp_character_proxy_entity_removed_callback(e: &mut Engine, this: Ptr, entity: Ptr) {
    let listener = if this.addr() != 8 { this.addr() } else { 0 };
    typed_call!(
        FAMILY,
        0x00c9_c670,
        crate::havok::sdk::hkpentity::listener_remove_writes_before_the_data_when_absent(
            e, entity, listener
        )
    );
    let proxy = this.addr().wrapping_sub(8);
    forget_owner(e, proxy, 1, entity.addr(), 0x8c);
}

// Typed from 00cad820
pub fn hkp_character_proxy_phantom_removed_callback(e: &mut Engine, this: Ptr, phantom: Ptr) {
    let listener = if this.addr() != 0xc { this.addr() } else { 0 };
    typed_call!(
        FAMILY,
        0x00d0_7c10,
        crate::havok::sdk::hkpphantom::remove_listener_shifts_the_rest_down(e, phantom, listener)
    );
    let proxy = this.addr().wrapping_sub(0xc);
    forget_owner(e, proxy, 2, phantom.addr(), 0x98);
}

// Typed from 00cad900
pub fn hkp_character_proxy_calc_content_statistics(
    e: &mut Engine,
    this: Ptr<HkpCharacterProxy>,
    collector: Ptr,
    _unused_1: u32,
) {
    let me = this.addr();
    let blocks = [
        (0x74u32, ROOT_CD_POINT_SIZE, NAME_MANIFOLD),
        (0x8c, 4, NAME_OVERLAPS),
        (0x98, 4, NAME_MANIFOLD),
        (0x80, 4, NAME_LISTENERS),
    ];
    for (array, element_size, name) in blocks {
        let capacity = e.mem.u32(me + array + 8);
        if capacity & NO_STORAGE != 0 && e.mem.u8(collector.addr() + 0x10) == 0 {
            continue;
        }
        let data = e.mem.u32(me + array);
        let allocated = typed_call!(FAMILY,0x00d0_6f80, crate::havok::dispatch_ops::hkstatisticscollector::hk_statistics_collector_get_allocated_size(e, data, (capacity & CAPACITY_MASK).wrapping_mul(element_size)));
        let data = e.mem.u32(me + array);
        let used = e.mem.u32(me + array + 4).wrapping_mul(element_size);
        e.vcall(
            collector.addr(),
            0x14,
            &args![3u32, name, data, used, allocated],
        );
    }
}

// Typed from 00cada30
pub fn hkp_character_proxy_add_character_proxy_listener(
    e: &mut Engine,
    this: Ptr<HkpCharacterProxy>,
    listener: Ptr,
) {
    push_pointer(e, this.addr() + 0x80, listener.addr());
}

// Typed from 00cada70
pub fn constructs_the_proxy(
    e: &mut Engine,
    this: Ptr<HkpCharacterProxy>,
    cinfo: Ptr,
) -> Ptr<HkpCharacterProxy> {
    let me = this.addr();
    e.mem.set_u16(me + 6, 1);
    e.mem.set_u32(me + 8, BASE_ENTITY_LISTENER_VTABLE);
    e.mem.set_u32(me + 0xc, BASE_PHANTOM_LISTENER_VTABLE);
    e.mem.set_u32(me, PROXY_VTABLE);
    e.mem.set_u32(me + 8, ENTITY_LISTENER_VTABLE);
    e.mem.set_u32(me + 0xc, PHANTOM_LISTENER_VTABLE);
    e.mem.set_u32(me + 0x30, 0);
    e.mem.set_u32(me + 0x74, 0);
    e.mem.set_u32(me + 0x78, 0);
    e.mem.set_u32(me + 0x7c, NO_STORAGE);
    e.mem.set_u32(me + 0x88, NO_STORAGE);
    e.mem.set_u32(me + 0x80, 0);
    e.mem.set_u32(me + 0x84, 0);
    e.mem.set_u32(me + 0x94, NO_STORAGE);
    e.mem.set_u32(me + 0x8c, 0);
    e.mem.set_u32(me + 0x90, 0);
    e.mem.set_u32(me + 0xa0, NO_STORAGE);
    e.mem.set_u32(me + 0x98, 0);
    e.mem.set_u32(me + 0x9c, 0);
    typed_call!(
        FAMILY,
        0x00ca_d500,
        crate::havok::movement_ops::hkpcharacterproxy::sets_the_proxy_up_from_the_cinfo(
            e,
            this.cast(),
            cinfo
        )
    );
    this
}

// Typed from 00cadb00
pub fn destroys_the_proxy(e: &mut Engine, this: Ptr<HkpCharacterProxy>) {
    let me = this.addr();
    e.mem.set_u32(me, PROXY_VTABLE);
    e.mem.set_u32(me + 8, ENTITY_LISTENER_VTABLE);
    e.mem.set_u32(me + 0xc, PHANTOM_LISTENER_VTABLE);
    let mut index = 0;
    while e.mem.i32(me + 0x90) > index {
        let bodies = e.mem.u32(me + 0x8c);
        let body = e.mem.u32(bodies.wrapping_add(4 * index as u32));
        typed_call!(
            FAMILY,
            0x00c9_c670,
            crate::havok::sdk::hkpentity::listener_remove_writes_before_the_data_when_absent(
                e,
                Ptr::new(body),
                me + 8
            )
        );
        index += 1;
    }
    e.mem.set_u32(me + 0x90, 0);
    let mut index = 0;
    while e.mem.i32(me + 0x9c) > index {
        let phantoms = e.mem.u32(me + 0x98);
        let other = e.mem.u32(phantoms.wrapping_add(4 * index as u32));
        typed_call!(
            FAMILY,
            0x00d0_7c10,
            crate::havok::sdk::hkpphantom::remove_listener_shifts_the_rest_down(
                e,
                Ptr::new(other),
                me + 0xc
            )
        );
        index += 1;
    }
    let phantom = e.mem.u32(me + 0x30);
    e.mem.set_u32(me + 0x9c, 0);
    e.with_stack(8, |e, removed| {
        typed_call!(
            FAMILY,
            0x00cd_2a50,
            crate::havok::sdk::hkpworldobject::hkp_world_object_remove_property(
                e,
                Ptr::new(phantom),
                removed,
                PROXY_PROPERTY_KEY
            )
        );
    });
    e.call(REMOVE_REFERENCE, &args![phantom]);
    free_hk_array(e, me + 0x98, 4);
    free_hk_array(e, me + 0x8c, 4);
    free_hk_array(e, me + 0x80, 4);
    free_hk_array(e, me + 0x74, ROOT_CD_POINT_SIZE);
    e.mem.set_u32(me + 0xc, BASE_PHANTOM_LISTENER_VTABLE);
    e.mem.set_u32(me, REFERENCED_OBJECT_VTABLE);
    e.mem.set_u32(me + 8, BASE_ENTITY_LISTENER_VTABLE);
}

// Typed from 00cadca0
pub fn copies_a_plane_that_faces_the_displacement(
    e: &mut Engine,
    array: Ptr,
    index: u32,
    limit: f32,
    vector: Ptr,
) -> bool {
    let array = array.addr();
    let plane_offset = index.wrapping_shl(6);
    let data = e.mem.u32(array);
    let plane = load4(e, data.wrapping_add(plane_offset));
    let direction = load4(e, vector.addr());
    let along = dot3(plane, direction);
    let hundredth: f32 = e.global(ONE_HUNDREDTH);
    if along <= hundredth || along.is_nan() {
        return false;
    }
    if limit <= along || limit.is_nan() {
        return false;
    }
    reserve_more_if_full(e, array, 0x40);
    let data = e.mem.u32(array);
    let size = e.mem.u32(array + 4);
    let target = data.wrapping_add(size.wrapping_shl(6));
    e.mem.set_u32(array + 4, size.wrapping_add(1));
    let source = data.wrapping_add(plane_offset);
    copy_bytes(e, target, source, 32);
    for offset in [0x20u32, 0x24, 0x28, 0x2c] {
        copy_quiet(e, target + offset, source + offset);
    }
    let tail = e.mem.u32(source + 0x30);
    e.mem.set_u32(target + 0x30, tail);
    let moved = add4(scaled(direction, -along), load4(e, target));
    let result = normalized(e, moved);
    store4(e, target, result);
    true
}

// Typed from 00cae7f0
pub fn refreshes_the_manifold_around_the_phantom(
    e: &mut Engine,
    this: Ptr<HkpCharacterProxy>,
    collector: Ptr,
) {
    let me = this.addr();
    let a = collector.addr();
    e.vcall(a, 8, &args![]);
    let tolerance = e.mem.f32(me + 0x5c) as f64;
    let phantom = e.mem.u32(me + 0x30);
    let world = e.mem.u32(phantom + 8);
    let input = e.mem.u32(world + 0x78);
    e.with_stack(0x420, |e, frame| {
        let f = frame.addr();
        for offset in [0u32, 4, 8, 0xc, 0x10, 0x14] {
            let word = e.mem.u32(input + offset);
            e.mem.set_u32(f + 0x10 + offset, word);
        }
        let widened = crate::native::to_float(
            (tolerance + e.mem.f32(me + 0x58) as f64) + e.mem.f32(f + 0x18) as f64,
        );
        for offset in [0x20u32, 0x30, 0x40] {
            copy_bytes(e, f + 0x10 + offset, input + offset, 16);
        }
        e.mem.set_f32(f + 0x18, widened);
        let phantom = e.mem.u32(me + 0x30);
        e.vcall(phantom, 0x40, &args![a, f + 0x10]);
        construct_collector(e, f + 0x60, f + 0x80);
        e.vcall(me, 0xc, &args![a, f + 0x60, false]);
        destruct_collector(e, f + 0x60, false);
    });
}

// Typed from 00caf4d0
pub fn hkp_character_proxy_update_manifold(
    e: &mut Engine,
    this: Ptr<HkpCharacterProxy>,
    start_points: Ptr,
    cast_points: Ptr,
    keep: bool,
) {
    let me = this.addr();
    let first = start_points.addr();
    let second = cast_points.addr();
    if !keep {
        let mut index = 0;
        while e.mem.i32(me + 0x90) > index {
            let bodies = e.mem.u32(me + 0x8c);
            let body = e.mem.u32(bodies.wrapping_add(4 * index as u32));
            typed_call!(
                FAMILY,
                0x00c9_c670,
                crate::havok::sdk::hkpentity::listener_remove_writes_before_the_data_when_absent(
                    e,
                    Ptr::new(body),
                    me + 8
                )
            );
            index += 1;
        }
        let mut index = 0;
        while e.mem.i32(me + 0x9c) > index {
            let phantoms = e.mem.u32(me + 0x98);
            let other = e.mem.u32(phantoms.wrapping_add(4 * index as u32));
            typed_call!(
                FAMILY,
                0x00d0_7c10,
                crate::havok::sdk::hkpphantom::remove_listener_shifts_the_rest_down(
                    e,
                    Ptr::new(other),
                    me + 0xc
                )
            );
            index += 1;
        }
    }
    let mut nearest_overall = x87_quiet(e.global::<f32>(FAR_DISTANCE));
    e.mem.set_u32(me + 0x90, 0);
    e.mem.set_u32(me + 0x9c, 0);
    let first_count = e.mem.i32(first + 0x14);
    let slab = stack_allocate(e, (first_count as u32).wrapping_mul(ROOT_CD_POINT_SIZE));
    let mut temp_count = e.mem.i32(first + 0x14);
    let temp_capacity = (first_count as u32) | NO_STORAGE;
    // Copy the start points to the temporary array, tracking the smallest distance.
    let mut offset = 0u32;
    for _ in 0..temp_count.max(0) {
        let source = e.mem.u32(first + 0x10).wrapping_add(offset);
        e.call(
            ROOT_CD_POINT_ASSIGN,
            &args![slab.wrapping_add(offset), source],
        );
        let distance = e.mem.f32(slab.wrapping_add(offset).wrapping_add(0x1c));
        if nearest_overall > distance {
            nearest_overall = x87_quiet(distance);
        }
        offset = offset.wrapping_add(ROOT_CD_POINT_SIZE);
    }
    // Match each manifold point (last to first) with its closest temporary point.
    let mut entry_index = e.mem.i32(me + 0x78).wrapping_sub(1);
    let mut entry_offset = (entry_index as u32).wrapping_mul(ROOT_CD_POINT_SIZE);
    while entry_index >= 0 {
        let entry = e.mem.u32(me + 0x74).wrapping_add(entry_offset);
        let mut nearest = x87_quiet(e.global::<f32>(NEAREST_LIMIT));
        let mut best = -1i32;
        let mut candidate = slab;
        let mut j = 0i32;
        while j < temp_count {
            let distance = x87_quiet(typed_call!(FAMILY,0x00ca_fd90, crate::havok::movement_ops::hkpcharacterproxy::measures_how_far_apart_two_contacts_are(e, this.cast(), Ptr::new(candidate), Ptr::new(entry))));
            if nearest > distance {
                nearest = distance;
                best = j;
            }
            candidate = candidate.wrapping_add(ROOT_CD_POINT_SIZE);
            j += 1;
        }
        if best >= 0 {
            let matched = slab.wrapping_add((best as u32).wrapping_mul(ROOT_CD_POINT_SIZE));
            if e.mem.u32(matched + 0x48) != e.mem.u32(entry + 0x48) {
                e.call(0x00ca_d4c0, &args![this, entry]);
                e.call(0x00ca_d480, &args![this, matched]);
            }
            e.call(ROOT_CD_POINT_ASSIGN, &args![entry, matched]);
            temp_count = temp_count.wrapping_sub(1);
            if temp_count != best {
                let last = slab.wrapping_add((temp_count as u32).wrapping_mul(ROOT_CD_POINT_SIZE));
                copy_points(e, matched, last, ROOT_CD_POINT_SIZE);
            }
        } else {
            let entry = e.mem.u32(me + 0x74).wrapping_add(entry_offset);
            e.call(0x00ca_d4c0, &args![this, entry]);
            let size = e.mem.i32(me + 0x78).wrapping_sub(1);
            e.mem.set_i32(me + 0x78, size);
            if size != entry_index {
                let data = e.mem.u32(me + 0x74);
                let last = data.wrapping_add((size as u32).wrapping_mul(ROOT_CD_POINT_SIZE));
                copy_points(e, data.wrapping_add(entry_offset), last, ROOT_CD_POINT_SIZE);
            }
        }
        entry_index -= 1;
        entry_offset = entry_offset.wrapping_sub(ROOT_CD_POINT_SIZE);
    }
    // Add the remaining temporary points at the smallest distance.
    if temp_count > 0 {
        let mut point = slab;
        for _ in 0..temp_count {
            let distance = e.mem.f32(point + 0x1c);
            if distance == nearest_overall {
                let found = typed_call!(
                    FAMILY,
                    0x00ca_cf10,
                    crate::havok::movement_ops::hkpcharacterproxy::finds_the_closest_manifold_point(
                        e,
                        this.cast(),
                        Ptr::new(point)
                    )
                );
                if found >= 0 {
                    let entry = e
                        .mem
                        .u32(me + 0x74)
                        .wrapping_add((found as u32).wrapping_mul(ROOT_CD_POINT_SIZE));
                    if e.mem.u32(point + 0x48) != e.mem.u32(entry + 0x48) {
                        e.call(0x00ca_d4c0, &args![this, entry]);
                        e.call(0x00ca_d480, &args![this, point]);
                    }
                    e.call(ROOT_CD_POINT_ASSIGN, &args![entry, point]);
                } else {
                    e.call(0x00ca_d480, &args![this, point]);
                    append_point(e, me, point);
                }
            }
            point = point.wrapping_add(ROOT_CD_POINT_SIZE);
        }
    }
    // The first point of the cast, if it is new.
    if e.mem.i32(second + 0x14) > 0 {
        let hit = e.mem.u32(second + 0x10);
        if typed_call!(
            FAMILY,
            0x00ca_cf10,
            crate::havok::movement_ops::hkpcharacterproxy::finds_the_closest_manifold_point(
                e,
                this.cast(),
                Ptr::new(hit)
            )
        ) == -1
        {
            e.call(0x00ca_d480, &args![this, hit]);
            append_point(e, me, hit);
        }
    }
    prune_close_points(e, this);
    rebuild_owner_lists(e, this, keep);
    let router = memory_router(e);
    e.mem.set_u32(router, slab);
    let router = memory_router(e);
    let allocator = e.mem.u32(router + 0x10);
    if temp_capacity & NO_STORAGE == 0 {
        let bytes = (temp_capacity & CAPACITY_MASK).wrapping_mul(ROOT_CD_POINT_SIZE);
        e.vcall(allocator, 0x10, &args![slab, bytes]);
    }
}

// Typed from 00cafd00
pub fn hkp_character_proxy_check_support(
    e: &mut Engine,
    this: Ptr<HkpCharacterProxy>,
    direction: Ptr,
    info: Ptr,
) {
    e.with_stack(0x3a0, |e, frame| {
        let f = frame.addr();
        construct_collector(e, f, f + 0x20);
        e.call(0x00ca_e900, &args![this, direction, info, f]);
        destruct_collector(e, f, false);
    });
}

// Typed from 00cafd90
pub fn measures_how_far_apart_two_contacts_are(
    e: &mut Engine,
    this: Ptr<HkpCharacterProxy>,
    hit: Ptr,
    other: Ptr,
) -> f32 {
    let sensitivity = e.get(this, HkpCharacterProxy::m_contactAngleSensitivity);
    let first = hit.addr();
    let second = other.addr();
    let dot = dot3(load4(e, first + 0x10), load4(e, second + 0x10));
    let flat = crate::native::to_float(1.0f64 - dot as f64);
    let angle_term = crate::native::to_float(sensitivity as f64 * sensitivity as f64 * flat as f64);
    let gap =
        crate::native::to_float(e.mem.f32(first + 0x1c) as f64 - e.mem.f32(second + 0x1c) as f64);
    let gap_squared = crate::native::to_float(gap as f64 * gap as f64);
    let mut velocity_first = [0.0f32; 4];
    let mut velocity_second = [0.0f32; 4];
    let first_collidable = e.mem.u32(first + 0x48);
    let first_owner = collidable_owner(e, first_collidable, 1);
    if first_owner != 0 {
        e.with_stack(0x10, |e, out| {
            e.call(BODY_POINT_VELOCITY, &args![first_owner, hit, out]);
            velocity_first = load4(e, out.addr());
        });
    }
    let second_collidable = e.mem.u32(second + 0x48);
    let second_owner = collidable_owner(e, second_collidable, 1);
    if second_owner != 0 {
        e.with_stack(0x10, |e, out| {
            e.call(BODY_POINT_VELOCITY, &args![second_owner, other, out]);
            velocity_second = load4(e, out.addr());
        });
    }
    let difference = sub4(velocity_first, velocity_second);
    let squared = dot3(difference, difference);
    let tenth: f64 = e.global(DOUBLE_TENTH);
    let ten: f64 = e.global(DOUBLE_TEN);
    crate::native::to_float((squared as f64 * tenth + angle_term as f64 * ten) + gap_squared as f64)
}
