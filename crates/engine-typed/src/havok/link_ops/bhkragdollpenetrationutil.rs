use super::layouts::{BhkRagdollPenetrationUtil, ConstrainedSystem, DetectionInput};
use super::splat;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
fn push_realloc(e: &mut Engine, list: u32, value: u32) {
    let capacity = e.mem.u32(list + 0xc);
    if e.mem.u32(list + 8) == capacity {
        let data;
        if capacity == 0 {
            data = e.vcall(list, 4, &args![4u32]).u32();
            e.mem.set_u32(list + 0xc, 4);
        } else {
            let new_capacity = if capacity > 0x400 {
                capacity + 0x400
            } else {
                capacity * 2
            };
            let old = e.mem.u32(list + 4);
            if old != 0 {
                data = e.vcall(list, 0xc, &args![old, new_capacity]).u32();
            } else {
                data = e.vcall(list, 4, &args![new_capacity]).u32();
            }
            e.mem.set_u32(list + 0xc, new_capacity);
        }
        e.mem.set_u32(list + 4, data);
    }
    let size = e.mem.u32(list + 8) + 1;
    e.mem.set_u32(list + 8, size);
    let data = e.mem.u32(list + 4);
    e.mem.set_u32(data + 4 * (size - 1), value);
}
const RESET_DETECTION: u32 = 0x00d1_fa20;
fn budget_exceeded(e: &mut Engine, this: Ptr<BhkRagdollPenetrationUtil>) -> bool {
    let now = e.call(GET_TIMER, &args![]).u64();
    let start = e.get(this, BhkRagdollPenetrationUtil::timerStart);
    let limit = e.get(this, BhkRagdollPenetrationUtil::timerLimit);
    (now.wrapping_sub(start) as i64) > (limit as i64)
}
fn system_at(
    e: &Engine,
    this: Ptr<BhkRagdollPenetrationUtil>,
    index: u32,
) -> Ptr<ConstrainedSystem> {
    let data = e
        .get(this, BhkRagdollPenetrationUtil::pActiveSystems)
        .addr();
    Ptr::new(e.mem.u32(data + 4 * index))
}
fn update_system(e: &mut Engine, this: Ptr<BhkRagdollPenetrationUtil>, index: u32) {
    if !budget_exceeded(e, this)
        || e.get(system_at(e, this, index), ConstrainedSystem::bPenetrating)
    {
        let system = system_at(e, this, index);
        let detector = e.get(system, ConstrainedSystem::pDetectionUtil);
        e.call(RESET_DETECTION, &args![detector]);
    }
    let system = system_at(e, this, index);
    let instance = e.get(system, ConstrainedSystem::pRagdollInstance).addr();

    let skeleton = e.mem.u32(instance + 0x2c);
    e.with_stack(DetectionInput::SIZE, |e, input| {
        let input = Ptr::<DetectionInput>::new(input.addr());
        e.set(input, DetectionInput::skeleton, Ptr::new(skeleton));
        for (data, size, capacity) in [
            (
                DetectionInput::firstData,
                DetectionInput::firstSize,
                DetectionInput::firstCapacity,
            ),
            (
                DetectionInput::poseData,
                DetectionInput::poseSize,
                DetectionInput::poseCapacity,
            ),
            (
                DetectionInput::boneFlagsData,
                DetectionInput::boneFlagsSize,
                DetectionInput::boneFlagsCapacity,
            ),
            (
                DetectionInput::wordsData,
                DetectionInput::wordsSize,
                DetectionInput::wordsCapacity,
            ),
        ] {
            e.set(input, data, Ptr::NULL);
            e.set(input, size, 0);
            e.set(input, capacity, 0x8000_0000);
        }
        e.set(input, DetectionInput::flagA, 0);
        e.set(input, DetectionInput::flagB, 0);
        let bones = e.mem.i32(skeleton + 0x1c);
        let base = input.addr();
        reserve(e, base + 0x10, bones, 0x30, true);
        e.mem.set_u32(base + 0x14, bones as u32);
        reserve(e, base + 4, bones, 0x30, true);
        e.mem.set_u32(base + 8, bones as u32);
        reserve(e, base + 0x1c, bones, 4, true);
        e.mem.set_u32(base + 0x20, bones as u32);
        let rounded = (e.mem.i32(skeleton + 0x34) + 3) & !3;
        reserve(e, base + 0x2c, rounded, 4, false);
        let slots = e.mem.i32(skeleton + 0x34);
        reserve(e, base + 0x2c, slots, 4, true);
        let words_size = e.mem.i32(base + 0x30);
        let data = e.mem.u32(base + 0x2c);
        if slots - words_size > 0 {
            for word in 0..(slots - words_size) as u32 {
                e.mem.set_u32(data + 4 * (words_size as u32 + word), 0);
            }
        }
        e.mem.set_u32(base + 0x30, slots as u32);
        let pose = typed_call!(FAMILY,0x00cd_9fe0, crate::havok::sdk::support_90_sets_every_word_to_one_and_flags_the_object::sets_every_word_to_one_and_flags_the_object(e, input.cast()));
        let pose_data = e.mem.u32(pose);
        let system = system_at(e, this, index);
        let instance = e.get(system, ConstrainedSystem::pRagdollInstance);
        typed_call!(FAMILY,0x00ce_18d0, crate::havok::sdk::hkaragdollinstance::the_current_pose_is_the_pose_over_the_root_transform(e, instance, Ptr::new(pose_data)));
        align_phantom_world(e, this, index);
        let system = system_at(e, this, index);
        let was_penetrating = e.get(system, ConstrainedSystem::bPenetrating);
        let detector = e.get(system, ConstrainedSystem::pDetectionUtil);
        let output = system.addr() + 0x14;
        let answer = e.with_stack(4, |e, result| {
            let pointer = e
                .call(DETECT_PENETRATION, &args![detector, result, input, output])
                .u32();
            e.mem.u8(pointer) != 0
        });
        e.set(
            system_at(e, this, index),
            ConstrainedSystem::bPenetrating,
            answer,
        );
        let system = system_at(e, this, index);
        if e.get(system, ConstrainedSystem::bPenetrating) {
            push_out_penetrating(e, this, index);
        } else if was_penetrating {
            let detector = e.get(system, ConstrainedSystem::pDetectionUtil);
            e.call(RESET_DETECTION, &args![detector]);
            clear_penetration_marks(e, this, index);
        }
        typed_call!(FAMILY,0x00c7_c030, crate::havok::dispatch_ops::bhkragdollcontroller::empties_its_four_arrays_in_order(e, input.cast()));
    });
}
const DETECT_PENETRATION: u32 = 0x00d1_fb00;
const GET_TIMER: u32 = 0x00aa_4d80;
fn align_phantom_world(e: &mut Engine, this: Ptr<BhkRagdollPenetrationUtil>, index: u32) {
    let system = system_at(e, this, index);
    let phantom = e.get(system, ConstrainedSystem::pBoundingPhantom).addr();
    let instance = e.get(system, ConstrainedSystem::pRagdollInstance).addr();
    let first = e.mem.u32(e.mem.u32(instance + 8));
    let body_world = if first != 0 { e.mem.u32(first + 8) } else { 0 };
    let phantom_world = e.vcall(phantom, 0x94, &args![]).u32();
    if body_world != phantom_world {
        let system = system_at(e, this, index);
        let instance = e.get(system, ConstrainedSystem::pRagdollInstance).addr();
        let first = e.mem.u32(e.mem.u32(instance + 8));
        let world = if first != 0 { e.mem.u32(first + 8) } else { 0 };
        let back_pointer = if world != 0 {
            e.mem.u32(world + 0x350)
        } else {
            0
        };
        let phantom = e.get(system, ConstrainedSystem::pBoundingPhantom).addr();
        e.vcall(phantom, 0x9c, &args![back_pointer]);
    }
}
fn clear_penetration_marks(e: &mut Engine, this: Ptr<BhkRagdollPenetrationUtil>, index: u32) {
    let system = system_at(e, this, index);
    let instance = e.get(system, ConstrainedSystem::pRagdollInstance).addr();
    let mut bone = 0i32;
    while bone < e.mem.i32(e.mem.u32(instance + 0x2c) + 0x1c) {
        let map = e.mem.i32(e.mem.u32(instance + 0x20) + 4 * bone as u32);
        if map >= 0 {
            let hk_body = e.mem.u32(e.mem.u32(instance + 8) + 4 * map as u32);
            if hk_body != 0 {
                let wrapper = e.mem.u32(hk_body + 0xc);
                if wrapper != 0 {
                    let wrapped = e.mem.u32(wrapper + 8);
                    set_filter_bit(e, wrapper, wrapped, false);
                }
            }
        }
        bone += 1;
    }
}
fn push_out_penetrating(e: &mut Engine, this: Ptr<BhkRagdollPenetrationUtil>, index: u32) {
    let system = system_at(e, this, index);
    let detector = e.get(system, ConstrainedSystem::pDetectionUtil).addr();
    let flags_pointer = detector + 0x18;
    let mut bone = 0i32;
    loop {
        let system = system_at(e, this, index);
        let instance = e.get(system, ConstrainedSystem::pRagdollInstance).addr();
        if bone >= e.mem.i32(e.mem.u32(instance + 0x2c) + 0x1c) {
            break;
        }
        let map = e.mem.i32(e.mem.u32(instance + 0x20) + 4 * bone as u32);
        if map >= 0 {
            let hk_body = e.mem.u32(e.mem.u32(instance + 8) + 4 * map as u32);
            if hk_body != 0 {
                let wrapper = e.mem.u32(hk_body + 0xc);
                if wrapper != 0 {
                    let wrapped = e.mem.u32(wrapper + 8);
                    let flag = e.mem.u32(e.mem.u32(flags_pointer) + 4 * bone as u32);
                    if flag == 0 {
                        set_filter_bit(e, wrapper, wrapped, false);
                    } else {
                        set_filter_bit(e, wrapper, wrapped, true);
                        if e.mem.u32(e.mem.u32(flags_pointer) + 4 * bone as u32) == 1 {
                            apply_push(e, this, index, bone, hk_body);
                        }
                    }
                }
            }
        }
        bone += 1;
    }
}
fn reserve(e: &mut Engine, array: u32, needed: i32, element: u32, double: bool) {
    let heap = allocator(e);
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < needed {
        let new_capacity = if double && 2 * capacity > needed {
            2 * capacity
        } else {
            needed
        };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(heap),
                Ptr::new(array),
                new_capacity,
                element as i32
            )
        );
    }
}
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn apply_push(
    e: &mut Engine,
    this: Ptr<BhkRagdollPenetrationUtil>,
    index: u32,
    bone: i32,
    hk_body: u32,
) {
    let zero = e.global::<f32>(ZERO);
    let one = e.global::<f32>(ONE);
    let mut point: Vec4 = splat(zero);
    let mut direction: Vec4 = [zero, zero, one, zero];
    let system = system_at(e, this, index);
    let mut entry = 0;
    while entry < e.get(system, ConstrainedSystem::penetratedBonesSize) {
        let data = e.get(system, ConstrainedSystem::penetratedBones).addr();
        let element = data + 0x30 * entry as u32;
        if bone == i32::from(e.mem.i16(element)) {
            let system = system_at(e, this, index);
            let data = e.get(system, ConstrainedSystem::penetratedBones).addr();
            point = load_vec(e, data + 0x30 * entry as u32 + 0x10);
            direction = load_vec(e, data + 0x30 * entry as u32 + 0x20);
        }
        entry += 1;
    }
    let threshold = e.global::<f32>(SPEED_THRESHOLD);
    let centre = load_vec(e, hk_body + 0x140);
    let relative = subps(point, centre);
    let angular = load_vec(e, hk_body + 0x1c0);
    let motion = hk_body + 0xe0;
    let cross_a = mulps(
        shufps(angular, angular, 0xc9),
        shufps(relative, relative, 0xd2),
    );
    let cross_b = mulps(
        shufps(angular, angular, 0xd2),
        shufps(relative, relative, 0xc9),
    );
    let linear = load_vec(e, motion + 0xd0);
    let velocity = addps(subps(cross_a, cross_b), linear);
    let squares = mulps(velocity, velocity);
    let speed = (squares[2] + (squares[1] + squares[0])).sqrt();
    let t = if threshold < speed {
        let half = e.global::<f32>(HALF);
        let three = e.global::<f32>(THREE);
        let sum = squares[2] + (squares[1] + squares[0]);
        let inverse = refined_rsqrt(sum, half, three);
        let unit = mulps(splat(inverse), velocity);
        let product = mulps(unit, direction);
        sum_xyz(product)
    } else {
        0.0
    };
    let mass = crate::native::to_float(f64::from(typed_call!(
        FAMILY,
        0x00c8_6430,
        crate::havok::sdk::hkpmotion::hkp_motion_get_mass(e, Ptr::new(motion))
    )));
    let base = e.global::<f32>(IMPULSE_BASE);
    let limit = e.global::<f32>(IMPULSE_LIMIT);
    let mut factor = crate::native::to_float(
        (f64::from(base) - f64::from(speed) * f64::from(t)) * f64::from(mass),
    );
    if limit < factor {
        factor = limit;
    }
    let negative_limit = -limit;
    if negative_limit > factor {
        factor = negative_limit;
    }
    let impulse = mulps(splat(factor), direction);
    typed_call!(
        FAMILY,
        0x00c9_c1d0,
        crate::havok::bodies::activate(e, Ptr::new(hk_body))
    );
    e.with_stack(0x20, |e, block| {
        store_vec(e, block.addr(), impulse);
        store_vec(e, block.addr() + 0x10, point);
        e.vcall(motion, 0x50, &args![block, block.addr() + 0x10]);
    });
}
fn set_filter_bit(e: &mut Engine, wrapper: u32, hk_body: u32, set: bool) {
    let filter = if hk_body != 0 {
        e.mem.u32(hk_body + 0x10 + 0x1c)
    } else {
        0
    };
    if (filter >> 14 & 1 != 0) == set {
        return;
    }
    let new_filter = if set {
        filter | 0x4000
    } else {
        filter & 0xffff_bfff
    };
    if hk_body != 0 {
        e.call(NO_OP, &args![wrapper]);
        e.call(NO_OP, &args![wrapper]);
        e.mem.set_u32(hk_body + 0x10 + 0x1c, new_filter);
    }
    e.vcall(wrapper, 0xc4, &args![]);
}
const HALF: u32 = 0x0101_6248;
const IMPULSE_BASE: u32 = 0x0126_829c;
const IMPULSE_LIMIT: u32 = 0x0126_82a8;
const NO_OP: u32 = 0x00a2_9680;
const ONE: u32 = 0x0101_2068;
const SPEED_THRESHOLD: u32 = 0x0104_da4c;
const THREE: u32 = 0x0101_7718;
type Vec4 = [f32; 4];
const ZERO: u32 = 0x0101_1d78;
fn addps(a: Vec4, b: Vec4) -> Vec4 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}
fn load_vec(e: &Engine, address: u32) -> Vec4 {
    [
        e.mem.f32(address),
        e.mem.f32(address + 4),
        e.mem.f32(address + 8),
        e.mem.f32(address + 12),
    ]
}
fn mulps(a: Vec4, b: Vec4) -> Vec4 {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
}
fn refined_rsqrt(sum: f32, half: f32, three: f32) -> f32 {
    let estimate = rsqrt_estimate(sum);
    let step = three - (sum * estimate) * estimate;
    let value = (half * estimate) * step;
    if sum == 0.0 {
        0.0
    } else {
        value
    }
}
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let select = |lane: u8| usize::from((imm >> (2 * lane)) & 3);
    [
        dst[select(0)],
        dst[select(1)],
        src[select(2)],
        src[select(3)],
    ]
}

fn store_vec(e: &mut Engine, address: u32, vector: Vec4) {
    for (lane, value) in vector.iter().enumerate() {
        e.mem.set_f32(
            address + 4 * u32::try_from(lane).expect("index fits in a game word"),
            *value,
        );
    }
}
fn subps(a: Vec4, b: Vec4) -> Vec4 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}
fn sum_xyz(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}
const HEAP_FREE: u32 = 0x00aa_4060;
const HEAP_SINGLETON: u32 = 0x011f_6238;
const RAYCAST_INTERFACE_VTABLE: u32 = 0x010c_7304;
const SYSTEM_ARRAY_VTABLE: u32 = 0x010c_7310;
const UTIL_VTABLE: u32 = 0x010c_7324;
// Typed from 00ca1080
pub fn the_filter_pushes_the_second_field_of_entries_that_fail_both_tests(
    e: &mut Engine,
    _this: Ptr,
    source: Ptr,
    target: Ptr,
) {
    let source = source.addr();
    let target = target.addr();
    let entry = |e: &Engine, index: u32| e.mem.u32(e.mem.u32(source) + 4 * index);
    let mut index = 0;
    while (index as i32) < e.mem.i32(source + 4) {
        let mut all_kind_b = true;
        let mut item = 0;
        while item < u32::from(e.mem.u16(entry(e, index) + 0xb0)) && all_kind_b {
            let current = entry(e, index);
            let element = e.mem.u32(e.mem.u32(current + 0xac) + 0x30 * item);
            let object = e.mem.u32(element + 0xc);
            all_kind_b = e.vcall(object, 0x20, &args![]).u32() == 0xb;
            item += 1;
        }
        let mut other_kind = false;
        let mut item = 0;
        while (item as i32) < e.mem.i32(entry(e, index) + 0xb8) && !other_kind {
            let current = entry(e, index);
            let element = e.mem.u32(e.mem.u32(current + 0xb4) + 4 * item);
            let object = e.mem.u32(element + 0xc);
            other_kind = e.vcall(object, 0x20, &args![]).u32() != 0xb;
            item += 1;
        }
        if !all_kind_b && !other_kind {
            let current = entry(e, index);
            let value = if current == 0 {
                0
            } else {
                e.mem.u32(current + 0xc)
            };
            push_realloc(e, target, value);
        }
        index += 1;
    }
}

// Typed from 00ca1410
pub fn bhk_ragdoll_penetration_util_update(e: &mut Engine, this: Ptr<BhkRagdollPenetrationUtil>) {
    let mut index = 0;
    while index < e.get(this, BhkRagdollPenetrationUtil::iActiveSystemsSize) {
        let system = system_at(e, this, index);
        let instance = e.get(system, ConstrainedSystem::pRagdollInstance).addr();
        // hkaRagdollInstance: +0xC rigid body count, +8 rigid body array.
        let body_count = e.mem.i32(instance + 0xc);
        let mut motionless = false;
        let mut position = 0;
        while position < body_count && !motionless {
            let body = e.mem.u32(e.mem.u32(instance + 8) + 4 * position as u32);
            let motion_type = e.mem.u8(body + 0xe8);
            motionless = motion_type == 4 || motion_type == 5;
            position += 1;
        }
        let first_body = e.mem.u32(e.mem.u32(instance + 8));
        let mut skip = first_body == 0 || e.mem.u32(first_body + 8) == 0 || motionless;
        if !skip && !e.get(system, ConstrainedSystem::bPenetrating) && budget_exceeded(e, this) {
            skip = true;
        }
        if skip {
            let system = system_at(e, this, index);
            let instance = e.get(system, ConstrainedSystem::pRagdollInstance).addr();
            let body = e.mem.u32(e.mem.u32(instance + 8));
            if body != 0 && e.mem.u32(body + 8) != 0 {
                let detector = e.get(system, ConstrainedSystem::pDetectionUtil);
                e.call(RESET_DETECTION, &args![detector]);
            }
        } else {
            update_system(e, this, index);
        }
        index += 1;
    }
}

// Typed from 00ca20e0
pub fn bhk_ragdoll_penetration_util_clear(e: &mut Engine, this: Ptr<BhkRagdollPenetrationUtil>) {
    let mut index = 0;
    while index < e.get(this, BhkRagdollPenetrationUtil::iActiveSystemsSize) {
        let system = system_at(e, this, index);
        if !system.is_null() {
            typed_call!(FAMILY,0x00ca_2020, crate::havok::service_ops::bhkragdollpenetrationutil::destroying_a_system_deletes_its_parts_inside_the_allocation_scope(e, system));
            e.call(HEAP_FREE, &args![HEAP_SINGLETON, system]);
        }
        index += 1;
    }
    let buffer = e.get(this, BhkRagdollPenetrationUtil::pActiveSystems);
    if !buffer.is_null() {
        let array = this.addr() + 4;
        e.vcall(array, 8, &args![buffer]);
        e.set(this, BhkRagdollPenetrationUtil::pActiveSystems, Ptr::NULL);
        e.set(this, BhkRagdollPenetrationUtil::iActiveSystemsReserved, 0);
        e.set(this, BhkRagdollPenetrationUtil::iActiveSystemsSize, 0);
    }
    e.set(this, BhkRagdollPenetrationUtil::timerLimit, 0);
}

// Typed from 00ca2140
pub fn the_destructor_body_clears_and_ends_with_the_interface_vtable(
    e: &mut Engine,
    this: Ptr<BhkRagdollPenetrationUtil>,
) {
    e.set(this, BhkRagdollPenetrationUtil::vtable, UTIL_VTABLE);
    typed_call!(
        FAMILY,
        0x00ca_20e0,
        crate::havok::link_ops::bhkragdollpenetrationutil::bhk_ragdoll_penetration_util_clear(
            e,
            this.cast()
        )
    );
    let array = this.addr() + 4;
    let buffer = e.get(this, BhkRagdollPenetrationUtil::pActiveSystems);
    e.mem.set_u32(array, SYSTEM_ARRAY_VTABLE);
    if !buffer.is_null() {
        let free = e.mem.u32(SYSTEM_ARRAY_VTABLE + 8);
        e.call(free, &args![array, buffer]);
        e.set(this, BhkRagdollPenetrationUtil::pActiveSystems, Ptr::NULL);
        e.set(this, BhkRagdollPenetrationUtil::iActiveSystemsReserved, 0);
        e.set(this, BhkRagdollPenetrationUtil::iActiveSystemsSize, 0);
    }
    e.set(
        this,
        BhkRagdollPenetrationUtil::vtable,
        RAYCAST_INTERFACE_VTABLE,
    );
}
