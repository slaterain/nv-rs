use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const FIXED_STRING_EQUALS: u32 = 0x00a3_05e0;
const GET_OBJECT_BY_NAME: u32 = 0x00c4_b470;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const NAME_NON_ACCUM: u32 = 0x0106_4f70;
const NULL_STRING: u32 = 0x0109_b220;
fn copy16(e: &mut Engine, from: u32, to: u32) {
    for offset in [0, 4, 8, 12] {
        let word = e.mem.u32(from + offset);
        e.mem.set_u32(to + offset, word);
    }
}
const ELEMENT_DESTRUCT: u32 = 0x00c9_05b0;
const FOOT_RECORD_INIT: u32 = 0x00cd_8920;
const FOOT_RECORD_SIZE: u32 = 0x78;
const RAY_UP_OFFSET: u32 = 0x010c_4dd0;
const WEIGHT_OFFSET: u32 = 0x010c_4dc8;
fn collision_name(e: &mut Engine, object: u32) -> u32 {
    if object != 0 {
        let inner = e.mem.u32(object + 8);
        e.mem.u32(inner + 8)
    } else {
        e.mem.u32(DEFAULT_NAME)
    }
}
fn find_object_by_name(e: &mut Engine, world: u32, name: u32) -> u32 {
    let copy = if name == 0 {
        e.mem.u32(NULL_STRING)
    } else {
        e.call(STRING_COPY, &args![name]).u32()
    };
    e.with_stack(4, |e, local| {
        let local = local.addr();
        e.mem.set_u32(local, copy);
        let found = e.call(GET_OBJECT_BY_NAME, &args![world, local, 1u32]).u32();
        let held = e.mem.u32(local);
        if held != e.mem.u32(NULL_STRING) {
            e.call(INTERLOCKED_DECREMENT, &args![held.wrapping_sub(8)]);
        }
        found
    })
}
fn first_child(e: &mut Engine, node: u32) -> u32 {
    let group = e.vcall(node, 0xc, &args![]).u32();
    if group != 0 && e.mem.u16(node + 0xa6) != 0 {
        let children = e.mem.u32(node + 0xa0);
        e.mem.u32(children)
    } else {
        0
    }
}
const DEFAULT_NAME: u32 = 0x011f_49e0;
const STRING_COPY: u32 = 0x00a5_b690;
const GET_SYNCED_POSE_MODEL_SPACE: u32 = 0x00cd_a8d0;
const GET_TIMER: u32 = 0x00aa_4d80;
const MAP_POSE: u32 = 0x00ce_3a00;
const MODEL_TO_LOCAL_POSE: u32 = 0x00cd_def0;
const LINE_ACTIVE_COLOR: u32 = 0x011a_9c10;
const LINE_DEFAULT_WEIGHT: u32 = 0x0101_6264;
const POINT_COPY: u32 = 0x0045_8620;
fn load4(e: &Engine, address: u32) -> [f32; 4] {
    [0, 4, 8, 12].map(|offset| e.mem.f32(address + offset))
}
fn mulps(a: Lanes, b: Lanes) -> Lanes {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
}
fn prepare_line_object(e: &mut Engine, object: u32) {
    let flags = e.mem.u32(object + 0x30);
    e.mem.set_u32(object + 0x30, flags | 0x800);
    if e.mem.u32(object + 0x20) == 0 {
        let block = e
            .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x10u32])
            .u32();
        e.vcall(object, 0x78, &args![block]);
        let data = e.mem.u32(object + 0x20);
        let first = e.mem.u32(LINE_BASE_COLOR);
        e.mem.set_u32(data, first);
        let second = e.mem.u32(LINE_BASE_COLOR + 4);
        e.mem.set_u32(data + 4, second);
        let third = e.mem.u32(LINE_BASE_COLOR + 8);
        e.mem.set_u32(data + 0xc, 0);
        e.mem.set_u32(data + 8, third);
    }
    let data = e.mem.u32(object + 0x20);
    e.mem.set_f32(data + 0xc, 1.0);
}
fn store4(e: &mut Engine, address: u32, lanes: [f32; 4]) {
    for (lane, value) in lanes.into_iter().enumerate() {
        e.mem.set_f32(
            address + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
const LINE_BASE_COLOR: u32 = 0x011f_426c;
type Lanes = [f32; 4];
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER: u32 = 0x011f_6238;
fn drive_rigid_bodies(e: &mut Engine, this: Ptr, list: u32, count: i32, first: u32, second: u32) {
    let base = this.addr();
    if e.mem.u8(base + 0x50) != 0 {
        let controller = e.mem.u32(base + 0x4c);
        typed_call!(FAMILY,0x00cd_b3e0, crate::havok::object_ops::hkaragdollrigidbodycontroller::hka_ragdoll_rigid_body_controller_reinitialize(e, Ptr::new(controller)));
        e.mem.set_u8(base + 0x50, 0);
    }
    let strength_bits = x87_quiet_bits(e.mem.u32(DRIVE_STRENGTH));
    let drives = 0.0 < f32::from_bits(strength_bits);
    if !drives {
        return;
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let (scratch, flags) = if count == 0 {
        (0, 0x8000_0000)
    } else {
        let (scratch, size) = e.with_stack(4, |e, size_ptr| {
            let size = size_ptr.addr();
            e.mem.set_i32(size, count.wrapping_mul(4));
            let block = e.vcall(allocator, 0xc, &args![size]).u32();
            (block, e.mem.i32(size))
        });
        let capacity = size.wrapping_add((size >> 31) & 3) >> 2;
        (
            scratch,
            if capacity == 0 {
                0x8000_0000
            } else {
                capacity as u32
            },
        )
    };
    let controller = e.mem.u32(base + 0x4c);
    typed_call!(FAMILY,0x00cd_b7c0, crate::havok::object_ops::hkaragdollrigidbodycontroller::hka_ragdoll_rigid_body_controller_drive_to_pose(e, Ptr::new(controller), f32::from_bits(strength_bits), Ptr::new(first), Ptr::new(base + 0x10), Ptr::new(scratch)));
    let mut exceeded = false;
    let mut index = 0u32;
    let bodies_object = e.mem.u32(list + 0x2c);
    if e.mem.i32(bodies_object + 0x1c) > 0 {
        loop {
            if exceeded {
                break;
            }
            let table = e.mem.u32(list + 0x20);
            let slot = e.mem.i32(table.wrapping_add(index.wrapping_mul(4)));
            if slot >= 0 {
                let bodies = e.mem.u32(list + 8);
                let body = e
                    .mem
                    .u32(bodies.wrapping_add((slot as u32).wrapping_mul(4)));
                if body != 0 {
                    let [x, y, z, _] = load4(e, body + 0x1b0);
                    let (x2, y2, z2) = (x * x, y * y, z * z);
                    let kind = u32::from(e.mem.u8(body + 0x19c));
                    let limit = x87_quiet(e.mem.f32(LIMIT_TABLE + 4 * kind));
                    let limit_squared =
                        crate::native::to_float(f64::from(limit) * f64::from(limit));
                    let sum = z2 + (y2 + x2);
                    exceeded = limit_squared < sum;
                }
            }
            index += 1;
            let bodies_object = e.mem.u32(list + 0x2c);
            if index as i32 >= e.mem.i32(bodies_object + 0x1c) {
                break;
            }
        }
    }
    if exceeded {
        typed_call!(FAMILY,0x00ce_1ad0, crate::havok::vector_ops::hkaragdollinstance::placing_the_bodies_sets_their_transform_and_stops_the_ones_that_move(e, Ptr::new(list), Ptr::new(second), Ptr::new(base + 0x10)));
        e.mem.set_u8(base + 0x50, 1);
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    if flags & 0x8000_0000 == 0 {
        e.vcall(allocator, 0x10, &args![scratch, (flags & 0x3fff_ffff) * 4]);
    }
}
const DRIVE_STRENGTH: u32 = 0x011a_fe64;
const LIMIT_TABLE: u32 = 0x010c_7948;
const SET_MOTION: u32 = 0x00c6_a350;
const UPDATE_OBJECT: u32 = 0x00a5_9c60;
const MATRIX_MULTIPLY: u32 = 0x0043_f8d0;
const UPDATE_SYNC_TRANSFORM: u32 = 0x00c7_aa60;
const WORLD_TRANSFORM_FETCH: u32 = 0x0062_c250;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
const ARRAY_ALLOCATE: u32 = 0x00aa_1070;
const ARRAY_FREE: u32 = 0x00aa_10f0;
const BONE_ARRAY_FREE_SLOT: u32 = 0x010c_4cec;
const BONE_ARRAY_VTABLE: u32 = 0x010c_4ce4;
const CRT_MEMSET: u32 = 0x00ec_61c0;
const MAP_CLEAR: u32 = 0x00b6_01a0;
const NODE_MAP_BASE_VTABLE: u32 = 0x010c_4cf8;
const NODE_MAP_VTABLE: u32 = 0x010c_4d18;
fn build_pose(e: &mut Engine, base: u32) -> u32 {
    let pose = allocator_block(e, 0x38);
    if pose == 0 {
        return 0;
    }
    let mappers = e.mem.u32(base + 0x2a4);
    let skeleton = e.mem.u32(mappers + 0xc);
    e.mem.set_u32(pose, skeleton);
    e.mem.set_u32(pose + 4, 0);
    e.mem.set_u32(pose + 8, 0);
    e.mem.set_u32(pose + 0xc, 0x8000_0000);
    e.mem.set_u32(pose + 0x10, 0);
    e.mem.set_u32(pose + 0x14, 0);
    e.mem.set_u32(pose + 0x18, 0x8000_0000);
    e.mem.set_u32(pose + 0x1c, 0);
    e.mem.set_u32(pose + 0x20, 0);
    e.mem.set_u32(pose + 0x24, 0x8000_0000);
    e.mem.set_u8(pose + 0x28, 0);
    e.mem.set_u8(pose + 0x29, 0);
    e.mem.set_u32(pose + 0x2c, 0);
    e.mem.set_u32(pose + 0x30, 0);
    e.mem.set_u32(pose + 0x34, 0x8000_0000);
    let skeleton = e.mem.u32(pose);
    let count = e.mem.u32(skeleton + 0x1c);
    grow_array(e, pose + 0x10, count, 0x30);
    e.mem.set_u32(pose + 0x14, count);
    grow_array(e, pose + 4, count, 0x30);
    e.mem.set_u32(pose + 8, count);
    grow_array(e, pose + 0x1c, count, 4);
    e.mem.set_u32(pose + 0x20, count);
    let skeleton = e.mem.u32(pose);
    let rounded = e.mem.u32(skeleton + 0x34).wrapping_add(3) & 0xffff_fffc;
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(pose + 0x34) & 0x3fff_ffff;
    if (capacity as i32) < (rounded as i32) {
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(pose + 0x2c),
                rounded as i32,
                4u32 as i32
            )
        );
    }
    let skeleton = e.mem.u32(pose);
    let slots = e.mem.u32(skeleton + 0x34);
    grow_array(e, pose + 0x2c, slots, 4);
    let size = e.mem.u32(pose + 0x30);
    let data = e.mem.u32(pose + 0x2c);
    let missing = slots.wrapping_sub(size) as i32;
    if missing > 0 {
        for index in 0..missing as u32 {
            e.mem.set_u32(data + 4 * size + 4 * index, 0);
        }
    }
    e.mem.set_u32(pose + 0x30, slots);
    pose
}
fn build_skeleton(e: &mut Engine, base: u32, records: u32) {
    let skeleton = allocator_block(e, 0x48);
    e.mem.set_u16(skeleton + 4, 0x48);
    e.mem.set_u16(skeleton + 6, 1);
    e.mem.set_u32(skeleton, HKA_SKELETON_VTABLE);
    e.call(HK_STRING_CONSTRUCT, &args![skeleton + 8]);
    for array in 0..5 {
        let at = skeleton + 0xc + 0xc * array;
        e.mem.set_u32(at, 0);
        e.mem.set_u32(at + 4, 0);
        e.mem.set_u32(at + 8, 0x8000_0000);
    }
    let mappers = e.mem.u32(base + 0x2a4);
    e.mem.set_u32(mappers + 0xc, skeleton);
    let mappers = e.mem.u32(base + 0x2a4);
    let skeleton = e.mem.u32(mappers + 0xc);
    let count = e.mem.u32(records + 8);
    let bones = skeleton + 0x18;
    grow_array(e, bones, count, 8);
    let size = e.mem.u32(bones + 4);
    let data = e.mem.u32(bones);
    let surplus = size.wrapping_sub(count) as i32;
    if surplus > 0 {
        for index in 0..surplus as u32 {
            typed_call!(
                FAMILY,
                0x00cb_0c00,
                crate::havok::link_ops::hkstringptr::hk_string_ptr_dtor(
                    e,
                    Ptr::new(data + 8 * count + 8 * index)
                )
            );
        }
    }
    let size = e.mem.u32(bones + 4);
    let data = e.mem.u32(bones);
    let missing = count.wrapping_sub(size) as i32;
    if missing > 0 {
        for index in 0..missing as u32 {
            let bone = data + 8 * size + 8 * index;
            if bone != 0 {
                e.call(HK_STRING_CONSTRUCT, &args![bone]);
                e.mem.set_u8(bone + 4, 0);
            }
        }
    }
    e.mem.set_u32(bones + 4, count);
    let mappers = e.mem.u32(base + 0x2a4);
    let skeleton = e.mem.u32(mappers + 0xc);
    grow_array(e, skeleton + 0xc, count, 2);
    e.mem.set_u32(skeleton + 0x10, count);
    let mappers = e.mem.u32(base + 0x2a4);
    let skeleton = e.mem.u32(mappers + 0xc);
    grow_array(e, skeleton + 0x24, count, 0x30);
    e.mem.set_u32(skeleton + 0x28, count);
    for index in 0..count {
        let mappers = e.mem.u32(base + 0x2a4);
        let skeleton = e.mem.u32(mappers + 0xc);
        let bone = e.mem.u32(skeleton + 0x18) + 8 * index;
        let items = e.mem.u32(records + 4);
        let record = e.mem.u32(items + 4 * index);
        let name = e.mem.u32(record);
        let text = typed_call!(
            FAMILY,
            0x00cb_1410,
            crate::havok::dispatch_ops::hkstring::hk_string_str_dup(e, name)
        );
        e.call(HK_STRING_ASSIGN, &args![bone, text]);
        let mappers = e.mem.u32(base + 0x2a4);
        let skeleton = e.mem.u32(mappers + 0xc);
        let bones = e.mem.u32(skeleton + 0x18);
        e.mem.set_u8(bones + 8 * index + 4, 1);
        let mappers = e.mem.u32(base + 0x2a4);
        let skeleton = e.mem.u32(mappers + 0xc);
        let poses = e.mem.u32(skeleton + 0x24);
        let items = e.mem.u32(records + 4);
        let record = e.mem.u32(items + 4 * index);
        let pose = poses + 0x30 * index;
        copy16(e, record + 0x10, pose);
        copy16(e, record + 0x20, pose + 0x10);
        copy16(e, record + 0x30, pose + 0x20);
        let mappers = e.mem.u32(base + 0x2a4);
        let items = e.mem.u32(records + 4);
        let record = e.mem.u32(items + 4 * index);
        let skeleton = e.mem.u32(mappers + 0xc);
        let parents = e.mem.u32(skeleton + 0xc);
        let parent = e.mem.u16(record + 0x40);
        e.mem.set_u16(parents + 2 * index, parent);
    }
}
fn grow_array(e: &mut Engine, array: u32, wanted: u32, element_size: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let mut capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if (capacity as i32) < (wanted as i32) {
        capacity = capacity.wrapping_add(capacity);
        if (wanted as i32) >= (capacity as i32) {
            capacity = wanted;
        }
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                capacity as i32,
                element_size as i32
            )
        );
    }
}
const HKA_SKELETON_VTABLE: u32 = 0x010c_4dec;
const HK_STRING_ASSIGN: u32 = 0x00cb_0c10;
const HK_STRING_CONSTRUCT: u32 = 0x00cb_0a60;
fn allocator_block(e: &mut Engine, size: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    e.vcall(allocator, 4, &args![size]).u32()
}
// Typed from 00c74fb0
pub fn reports_any_difference_between_the_records(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let a = this.addr();
    let b = other.addr();
    let count = e.mem.u32(a + 0x48);
    if count != e.mem.u32(b + 0x48) {
        return true;
    }
    if count != 0 {
        let first = e.mem.u32(a + 0x44);
        let second = e.mem.u32(b + 0x44);
        for index in 0..count {
            let offset = index.wrapping_mul(2);
            if e.mem.u16(first.wrapping_add(offset)) != e.mem.u16(second.wrapping_add(offset)) {
                return true;
            }
        }
    }
    if e.mem.u8(a) != e.mem.u8(b) {
        return true;
    }
    let floats_equal = |e: &Engine, offset: u32| e.mem.f32(a + offset) == e.mem.f32(b + offset);
    for offset in (4..=0x30).step_by(4) {
        if !floats_equal(e, offset) {
            return true;
        }
    }
    if e.mem.u32(a + 0x38) != e.mem.u32(b + 0x38) || e.mem.u32(a + 0x3c) != e.mem.u32(b + 0x3c) {
        return true;
    }
    !floats_equal(e, 0x34)
}

// Typed from 00c75460
pub fn bhk_ragdoll_controller_init_grab_ik(e: &mut Engine, this: Ptr) -> u8 {
    const NAMES: [u32; 6] = [
        0x0102_03c4,
        0x010c_4c50,
        0x010c_4c40,
        0x0102_03a0,
        0x010c_4c30,
        0x010c_4c20,
    ];
    let base = this.addr();
    let mut flag = e.mem.u8(base + 0x42);
    if flag != 0 {
        let owner = e.mem.u32(base + 0x2a4);
        let skeleton = e.mem.u32(owner + 0xc);
        if skeleton != 0 {
            for (index, name) in NAMES.into_iter().enumerate() {
                let slot = u16::from_le_bytes((typed_call!(FAMILY,0x00cd_d390, crate::havok::vector_ops::hkaskeletonutils::hka_skeleton_utils_find_bone_with_name(e, Ptr::new(skeleton), name, 0u32))).to_le_bytes()[..2].try_into().unwrap());
                e.mem.set_u16(
                    base + 0x210 + 2 * u32::try_from(index).expect("index fits in a game word"),
                    slot,
                );
            }
            let missing = |e: &Engine, first: u32| {
                [0, 2, 4]
                    .into_iter()
                    .any(|offset| e.mem.u16(base + first + offset) == 0xffff)
            };
            if missing(e, 0x210) {
                flag = 0;
            }
            if missing(e, 0x216) {
                flag = 0;
            }
        }
    }
    for index in 0..2u32 {
        let entry = base + 0x1b0 + 0x30 * index;
        e.mem.set_u32(entry, 0);
        e.mem.set_f32(entry + 4, 0.0);
        e.mem.set_f32(entry + 8, 0.0);
        e.mem.set_u8(entry + 0xc, 0);
    }
    flag
}

// Typed from 00c7a730
pub fn appends_a_slot_growing_the_array_when_full(e: &mut Engine, this: Ptr) -> u32 {
    let array = this.addr();
    let size = e.mem.u32(array + 8);
    let capacity = e.mem.u32(array + 0xc);
    if size == capacity {
        if capacity == 0 {
            let block = e.vcall(array, 4, &args![4u32]).u32();
            let used = e.mem.u32(array + 8);
            e.mem.set_u32(array + 8, used.wrapping_add(1));
            e.mem.set_u32(array + 4, block);
            e.mem.set_u32(array + 0xc, 4);
            return e.mem.u32(array + 8).wrapping_sub(1);
        }
        let grown = if capacity > 0x400 {
            capacity.wrapping_add(0x400)
        } else {
            capacity.wrapping_add(capacity)
        };
        typed_call!(FAMILY,0x00c7_6180, crate::havok::service_ops::bhkragdollcontroller::allocates_resizes_or_moves_the_elements(e, this, grown, size));
        e.mem.set_u32(array + 0xc, grown);
    }
    let used = e.mem.u32(array + 8).wrapping_add(1);
    e.mem.set_u32(array + 8, used);
    used.wrapping_sub(1)
}

// Typed from 00c7a990
pub fn collects_the_node_value_and_the_items_of_the_wanted_type(
    e: &mut Engine,
    node: u32,
    first: u32,
    second: u32,
) {
    const WANTED_TYPE: u32 = 0x0126_818c;
    fn push_back(e: &mut Engine, array: u32, value: u32) {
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
                    4u32 as i32
                )
            );
        }
        let size = e.mem.u32(array + 4);
        let data = e.mem.u32(array);
        e.mem
            .set_u32(data.wrapping_add(size.wrapping_mul(4)), value);
        e.mem.set_u32(array + 4, size.wrapping_add(1));
    }
    if node == 0 {
        return;
    }
    let value = e.mem.u32(node + 8);
    push_back(e, first, value);
    let mut link = node + 0x14;
    while link != 0 {
        let item = e.mem.u32(link);
        if item == 0 {
            break;
        }
        let mut kind = e.vcall(item, 8, &args![]).u32();
        let mut found = false;
        while kind != 0 {
            if kind == WANTED_TYPE {
                found = true;
                break;
            }
            kind = e.mem.u32(kind + 4);
        }
        if found {
            let value = e.mem.u32(item + 8);
            push_back(e, second, value);
        }
        link = e.mem.u32(link + 4);
    }
}

// Typed from 00c7b140
pub fn collects_the_node_found_through_the_casts_and_recurses_into_the_children(
    e: &mut Engine,
    node: u32,
    first: u32,
    second: u32,
) {
    visit_collects_the_node_found_through_the_casts_and_recurses_into_the_children(
        e, node, first, second,
    )
}

fn visit_collects_the_node_found_through_the_casts_and_recurses_into_the_children(
    e: &mut Engine,
    node: u32,
    first: u32,
    second: u32,
) {
    const CAST: u32 = 0x0065_3290;
    if node == 0 {
        return;
    }
    let object = e.mem.u32(node + 0x1c);
    if object != 0 {
        let outer = e.call(CAST, &args![object, 0x0126_7e64u32]).u32();
        if outer != 0 {
            let flagged = e.call(CAST, &args![outer, 0x0126_817cu32]).u32();
            let inner = e.mem.u32(outer + 0x10);
            if inner != 0 {
                let target = e.call(CAST, &args![inner, 0x0126_81c0u32]).u32();
                if target != 0 && flagged == 0 {
                    typed_call!(FAMILY,0x00c7_a990, crate::havok::link_ops::bhkragdollcontroller::collects_the_node_value_and_the_items_of_the_wanted_type(e, target, first, second));
                }
            }
        }
    }
    let group = e.call(CAST, &args![node, 0x011f_4428u32]).u32();
    if group != 0 {
        let mut index = 0u32;
        while index < u32::from(e.mem.u16(group + 0xa6)) {
            let children = e.mem.u32(group + 0xa0);
            let child = e.mem.u32(children.wrapping_add(index.wrapping_mul(4)));
            visit_collects_the_node_found_through_the_casts_and_recurses_into_the_children(
                e, child, first, second,
            );
            index += 1;
        }
    }
}

// Typed from 00c7ba10
pub fn bhk_ragdoll_controller_enable_ragdoll_feedback(e: &mut Engine, this: Ptr, enable: u8) {
    let base = this.addr();
    if e.mem.u8(base + 0x28c) != 0 && enable != 0 {
        e.mem.set_u8(base + 0x28d, 1);
        return;
    }
    if e.mem.u8(base + 0x28e) != 0 {
        typed_call!(FAMILY,0x00c7_b6a0, crate::havok::service_ops::bhkragdollcontroller::bhk_ragdoll_controller_set_ragdoll_feedback_active(e, this, 0));
    }
    e.mem.set_u8(base + 0x28d, 0);
}

// Typed from 00c7bcb0
pub fn bhk_ragdoll_controller_copy_pose_to_3d_rec(
    e: &mut Engine,
    root: u32,
    node: u32,
    transforms: Ptr,
) {
    visit_bhk_ragdoll_controller_copy_pose_to_3d_rec(e, root, node, transforms)
}

fn visit_bhk_ragdoll_controller_copy_pose_to_3d_rec(
    e: &mut Engine,
    root: u32,
    node: u32,
    transforms: Ptr,
) {
    e.with_stack(4, |e, name_ptr| {
        let name = name_ptr.addr();
        let held = e.mem.u32(node + 8);
        if held != e.mem.u32(NULL_STRING) {
            e.call(INTERLOCKED_INCREMENT, &args![held.wrapping_sub(8)]);
        }
        let kept = e.mem.u32(node + 8);
        e.mem.set_u32(name, kept);
        let mut source = node;
        let equal = (e
            .call(FIXED_STRING_EQUALS, &args![name, NAME_NON_ACCUM])
            .u32()).to_le_bytes()[0];
        if equal != 0 {
            source = e.mem.u32(node + 0x18);
        }
        let found = e.call(GET_OBJECT_BY_NAME, &args![root, name, 1u32]).u32();
        if found != 0 {
            let mut record = vec![found];
            for index in 0..13 {
                record.push(e.mem.u32(found + 0x34 + 4 * index));
            }
            let slot = typed_call!(FAMILY,0x00c7_a730, crate::havok::link_ops::bhkragdollcontroller::appends_a_slot_growing_the_array_when_full(e, transforms));
            let element = e
                .mem
                .u32(transforms.addr() + 4)
                .wrapping_add(slot.wrapping_mul(0x38));
            typed_call!(FAMILY,0x00c7_60f0, crate::havok::dispatch_ops::bhkragdollcontroller::constructs_each_element(e, element, 1));
            let element = e
                .mem
                .u32(transforms.addr() + 4)
                .wrapping_add(slot.wrapping_mul(0x38));
            for (index, value) in record.into_iter().enumerate() {
                e.mem.set_u32(element + 4 * u32::try_from(index).expect("index fits in a game word"), value);
            }
            for index in 0..9 {
                let value = e.mem.u32(source + 0x34 + 4 * index);
                e.mem.set_u32(found + 0x34 + 4 * index, value);
            }
            for offset in [0x58, 0x5c, 0x60] {
                let value = e.mem.u32(source + offset);
                e.mem.set_u32(found + offset, value);
            }
        }
        let group = e.vcall(node, 0xc, &args![]).u32();
        if group != 0 {
            let mut index = 0u32;
            while index < u32::from(e.mem.u16(group + 0xa6)) {
                let children = e.mem.u32(group + 0xa0);
                let child = e.mem.u32(children.wrapping_add(index.wrapping_mul(4)));
                if child != 0 {
                    visit_bhk_ragdoll_controller_copy_pose_to_3d_rec(e, root, child, transforms);
                }
                index += 1;
            }
        }
        let held = e.mem.u32(name);
        if held != e.mem.u32(NULL_STRING) {
            e.call(INTERLOCKED_DECREMENT, &args![held.wrapping_sub(8)]);
        }
    });
}

// Typed from 00c7c150
pub fn bhk_ragdoll_controller_disable_ragdoll_anim(e: &mut Engine, this: Ptr, add_to_world: u8) {
    if e.hook_users(engine_core::extend::Hook::OnRagdoll) != 0 {
        e.site(0x00c7_c151, &[this.addr()]);
    }
    let base = this.addr();
    if e.mem.u8(base + 0x42) == 0 {
        return;
    }
    let previous = e.mem.u8(base + 0x222);
    e.mem.set_u8(base + 0x41, 0);
    e.mem.set_u8(base + 0x43, 0);
    e.mem.set_u8(base + 0x222, 0);
    if previous != 0 {
        e.mem.set_u8(base + 0x223, 1);
    }
    e.mem.set_u8(base + 0x21e, 0);
    e.mem.set_u8(base + 0xb3, 0);
    copy16(e, 0x010c_71b0, base + 0x120);
    copy16(e, 0x010c_71b0, base + 0x170);
    e.mem.set_u8(base + 0x180, 1);
    e.mem.set_u8(base + 0x130, 1);
    if e.mem.u8(base + 0x28d) != 0 {
        typed_call!(FAMILY,0x00c7_b6a0, crate::havok::service_ops::bhkragdollcontroller::bhk_ragdoll_controller_set_ragdoll_feedback_active(e, this, 0));
    }
    let owner = e.mem.u32(base + 0x2a4);
    if owner != 0 {
        let skeleton = e.mem.u32(owner + 0xc);
        let count = e.mem.i32(skeleton + 0x1c);
        for index in 0..count {
            let bones = e.mem.u32(base + 0xa4);
            let bone = e
                .mem
                .u32(bones.wrapping_add((index as u32).wrapping_mul(4)));
            let object = e.mem.u32(bone + 0x1c);
            if object != 0 {
                let found = e.vcall(object, 0x3c, &args![]).u32();
                if found != 0 {
                    e.mem.set_u8(found + 0x14, 0);
                }
            }
        }
    }
    e.mem.set_u8(base + 0xb2, 0);
    e.mem.set_f32(base + 0x1e8, 0.0);
    e.mem.set_u8(base + 0x1ec, 0);
    e.mem.set_f32(base + 0x1b8, 0.0);
    e.mem.set_u8(base + 0x1bc, 0);
    e.mem.set_u8(base + 0x221, 0);
    e.mem.set_f32(base + 0x290, 1.0);
    e.mem.set_u32(base + 0x228, 0);
    e.mem.set_u8(base + 0x28f, 0);
    e.mem.set_u32(base + 0x294, 0);
    if add_to_world != 0 {
        typed_call!(FAMILY,0x00c7_a230, crate::havok::dispatch_ops::bhkragdollcontroller::bhk_ragdoll_controller_update_constraints_world(e, this, 1));
    }
}

// Typed from 00c7c3a0
pub fn bhk_ragdoll_controller_init_foot_ik(e: &mut Engine, this: Ptr, setup: u32) {
    let base = this.addr();
    let count = e.mem.u32(setup + 8);
    if count == 0 || e.mem.u8(base + 0x42) == 0 {
        return;
    }
    e.with_stack(FOOT_RECORD_SIZE, |e, record| {
        let record = record.addr();
        e.call(FOOT_RECORD_INIT, &args![record]);
        let succeeded = e.call(0x00c7_7ac0, &args![this, record, setup]).bool();
        let mappers = e.mem.u32(base + 0x2a4);
        let skeleton = e.mem.u32(mappers + 0xc);
        if !succeeded {
            return;
        }
        let weight_bits = x87_quiet_bits(e.mem.u32(0x0126_7d90));
        let fill = e.mem.u32(0x0101_1d78);
        let third = e.mem.u32(0x0101_2068);
        e.mem.set_u32(record + 0x50, weight_bits);
        e.mem.set_u32(record, skeleton);
        for lanes_at in [0x30, 0x40] {
            for (lane, value) in [fill, fill, third, fill].into_iter().enumerate() {
                e.mem.set_u32(record + lanes_at + 4 * u32::try_from(lane).expect("index fits in a game word"), value);
            }
        }
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let array = base + 0x22c;
        let mut capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
        if (capacity as i32) < (count as i32) {
            capacity = capacity.wrapping_add(capacity);
            if (count as i32) >= (capacity as i32) {
                capacity = count;
            }
            typed_call!(FAMILY,0x00c9_08c0, crate::havok::world::reserve(e, Ptr::new(allocator), Ptr::new(array), capacity as i32, 0xd0u32 as i32));
        }
        let size = e.mem.u32(array + 4);
        let mut missing = count.wrapping_sub(size) as i32;
        let mut element = size.wrapping_mul(0xd0).wrapping_add(e.mem.u32(array));
        while missing > 0 {
            if element != 0 {
                e.mem.set_f32(element + 4, 0.0);
                e.mem.set_u32(element, 0);
                e.mem.set_u16(element + 0xc0, 0xffff);
            }
            element = element.wrapping_add(0xd0);
            missing -= 1;
        }
        e.mem.set_u32(base + 0x230, count);
        let mut offset = 0u32;
        for index in 0..count {
            let names = e.mem.u32(setup + 4);
            let name = e.mem.u32(names + 4 * index);
            let world = e.mem.u32(base + 0x58);
            let found = find_object_by_name(e, world, name);
            let mut child = 0;
            if found != 0 {
                child = first_child(e, found);
            }
            let mut grandchild = 0;
            if child != 0 {
                grandchild = first_child(e, child);
            }
            let mut first_collision = 0;
            if found != 0 {
                first_collision = typed_call!(FAMILY,0x00c8_02d0, crate::havok::dispatch_ops::bhkutilfunctions::bhk_util_functions_find_next_collision_object(e, Ptr::new(found)));
            }
            let mut second_collision = 0;
            if child != 0 {
                second_collision = typed_call!(FAMILY,0x00c8_02d0, crate::havok::dispatch_ops::bhkutilfunctions::bhk_util_functions_find_next_collision_object(e, Ptr::new(child)));
            }
            let mut third_collision = 0;
            if grandchild != 0 {
                third_collision = typed_call!(FAMILY,0x00c8_02d0, crate::havok::dispatch_ops::bhkutilfunctions::bhk_util_functions_find_next_collision_object(e, Ptr::new(grandchild)));
            }
            let info = typed_call!(FAMILY,0x00c7_5180, crate::havok::dispatch_ops::bhkragdollcontroller::bhk_ragdoll_controller_get_capsule_bone_shape_info(e, grandchild));
            let weight = if info != 0 {
                x87_quiet(e.mem.f32(info + 4))
            } else {
                0.0
            };
            let weight_offset = e.mem.f64(WEIGHT_OFFSET);
            let adjusted = crate::native::to_float(f64::from(weight) + weight_offset);
            let ray_up = e.mem.f64(RAY_UP_OFFSET);
            e.mem
                .set_f32(record + 0x6c, crate::native::to_float(f64::from(weight) + ray_up));
            e.mem.set_f32(record + 0x70, adjusted);
            e.mem.set_f32(base + 0x244, adjusted);
            let first_name = collision_name(e, first_collision);
            let second_name = collision_name(e, second_collision);
            let third_name = collision_name(e, third_collision);
            if second_name != 0
                && third_name != 0
                && first_collision != second_collision
                && first_collision != third_collision
                && third_collision != second_collision
            {
                let lookups = [first_name, second_name, third_name].map(|name| {
                    u16::from_le_bytes((typed_call!(FAMILY,0x00cd_d390, crate::havok::vector_ops::hkaskeletonutils::hka_skeleton_utils_find_bone_with_name(e, Ptr::new(skeleton), name, 0u32))).to_le_bytes()[..2].try_into().unwrap())
                });
                for (lane, value) in lookups.into_iter().enumerate() {
                    e.mem.set_u16(record + 4 + 2 * u32::try_from(lane).expect("index fits in a game word"), value);
                }
                if lookups.iter().all(|&value| value != 0xffff) {
                    let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
                    let allocator = e.mem.u32(router + 0x10);
                    let block = e.vcall(allocator, 4, &args![0xf0u32]).u32();
                    e.mem.set_u16(block + 4, 0xf0);
                    let object = typed_call!(FAMILY,0x00cd_8820, crate::havok::sdk::hkafootplacementiksolver::the_first_constructor_is_reachable_through_the_uniform_form(e, Ptr::new(block), Ptr::new(record))).addr();
                    let data = e.mem.u32(base + 0x22c);
                    e.mem.set_u32(data + offset, object);
                }
            }
            let mappers = e.mem.u32(base + 0x2a4);
            let mapper = e.mem.u32(mappers + 0x10);
            if mapper != 0 && e.mem.i32(mapper + 0x1c) > 0 {
                let mut position = 0i32;
                let mut at = 0u32;
                loop {
                    let mappers = e.mem.u32(base + 0x2a4);
                    let mapper = e.mem.u32(mappers + 0x10);
                    let records = e.mem.u32(mapper + 0x18);
                    let wanted = e.mem.u16(record + 8);
                    let current = records.wrapping_add(at);
                    if e.mem.u16(current) == wanted {
                        let data = e.mem.u32(base + 0x22c);
                        let target = e.mem.u16(current + 2);
                        e.mem.set_u16(data + offset + 0xc0, target);
                    }
                    let mappers = e.mem.u32(base + 0x2a4);
                    let mapper = e.mem.u32(mappers + 0x10);
                    position += 1;
                    at += 0x40;
                    if position >= e.mem.i32(mapper + 0x1c) {
                        break;
                    }
                }
            }
            offset += 0xd0;
        }
        let complete = (0..count).all(|index| {
            let data = e.mem.u32(base + 0x22c);
            e.mem.u32(data + 0xd0 * index) != 0
        });
        if !complete {
            for index in 0..count {
                let data = e.mem.u32(base + 0x22c);
                let object = e.mem.u32(data + 0xd0 * index);
                if object != 0 {
                    e.call(ELEMENT_DESTRUCT, &args![object]);
                }
            }
            e.mem.set_u32(base + 0x230, 0);
        }
        e.mem.set_u8(base + 0x21f, u8::from(complete));
    });
}

// Typed from 00c7c870
pub fn bhk_ragdoll_controller_do_ragdoll_feedback(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let now = e.call(GET_TIMER, &args![]).u64() as i64;
    let started =
        (u64::from(e.mem.u32(base + 0x2ac)) << 32 | u64::from(e.mem.u32(base + 0x2a8))) as i64;
    let limit =
        (u64::from(e.mem.u32(base + 0x2b4)) << 32 | u64::from(e.mem.u32(base + 0x2b0))) as i64;
    if now.wrapping_sub(started) > limit {
        typed_call!(FAMILY,0x00c7_b6a0, crate::havok::service_ops::bhkragdollcontroller::bhk_ragdoll_controller_set_ragdoll_feedback_active(e, this, 0));
        return;
    }
    let list = e.mem.u32(base + 0x48);
    let skeleton = e.mem.u32(list + 0x2c);
    let count = e.mem.u32(skeleton + 0x1c);
    let rounded = count.wrapping_mul(0x30).wrapping_add(0x7f) & 0xffff_ff80;
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let first = e.mem.u32(router);
    e.mem.set_u32(router, first.wrapping_add(rounded));
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let second = e.mem.u32(router);
    e.mem.set_u32(router, second.wrapping_add(rounded));
    typed_call!(
        FAMILY,
        0x00ce_18f0,
        crate::havok::state_ops::hkaragdollinstance::hka_ragdoll_instance_get_pose_model_space(
            e,
            Ptr::new(list),
            Ptr::new(second),
            Ptr::new(base + 0x10)
        )
    );
    let parents = e.mem.u32(skeleton + 0xc);
    e.call(MODEL_TO_LOCAL_POSE, &args![count, parents, second, first]);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, second);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let first_pose_block = e.mem.u32(router);
    e.mem
        .set_u32(router, first_pose_block.wrapping_add(rounded));
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let model_block = e.mem.u32(router);
    e.mem.set_u32(router, model_block.wrapping_add(rounded));
    let parents = e.mem.u32(skeleton + 0xc);
    let skeleton_local = e.mem.u32(skeleton + 0x24);
    typed_call!(FAMILY,0x00cd_dcf0, crate::havok::vector_ops::hkaskeletonutils::hka_skeleton_utils_transform_local_pose_to_model_pose(e, count as i32, parents, skeleton_local, model_block));
    let skeleton_local = e.mem.u32(skeleton + 0x24);
    let pose = e.mem.u32(base + 0x88);
    let synced = e.call(GET_SYNCED_POSE_MODEL_SPACE, &args![pose]).u32();
    let owner = e.mem.u32(base + 0x2a4);
    let mapper = e.mem.u32(owner + 0x10);
    let synced_pose = e.mem.u32(synced);
    e.call(
        MAP_POSE,
        &args![mapper, synced_pose, skeleton_local, model_block, 2u32],
    );
    let parents = e.mem.u32(skeleton + 0xc);
    e.call(
        MODEL_TO_LOCAL_POSE,
        &args![count, parents, model_block, first_pose_block],
    );
    let list = e.mem.u32(base + 0x48);
    let bodies = e.mem.i32(list + 0xc);
    for body in 0..bodies.max(0) {
        let owner = e.mem.u32(base + 0x2a4);
        let table = e.mem.u32(owner + 0x18);
        let size = e.mem.u32(table + 0x48);
        let mut found = None;
        let mut index = 0u32;
        while index < size {
            let data = e.mem.u32(table + 0x44);
            if data != 0
                && e.mem.u16(data + 2 * index)
                    == u16::from_le_bytes([body.to_le_bytes()[0], body.to_le_bytes()[1]])
            {
                found = Some(index);
                break;
            }
            index += 1;
        }
        if let Some(index) = found {
            if index != 0xffff_ffff {
                let weight = x87_quiet_bits(e.mem.u32(base + 0x290));
                let rotation = 0x10 + 0x30 * body as u32;
                let from = first + rotation;
                let to = first_pose_block + rotation;
                e.with_stack(0x10, |e, result| {
                    let result = result.addr();
                    typed_call!(
                        FAMILY,
                        0x00cb_2850,
                        crate::havok::vector_ops::hkquaternion::hk_quaternion_set_slerp(
                            e,
                            Ptr::new(result),
                            Ptr::new(from),
                            Ptr::new(to),
                            f32::from_bits(weight)
                        )
                    );
                    copy16(e, result, to);
                });
            }
        }
    }
    let parents = e.mem.u32(skeleton + 0xc);
    typed_call!(FAMILY,0x00cd_dcf0, crate::havok::vector_ops::hkaskeletonutils::hka_skeleton_utils_transform_local_pose_to_model_pose(e, count as i32, parents, first_pose_block, model_block));
    let pose = e.mem.u32(base + 0x88);
    let access = typed_call!(
        FAMILY,
        0x00cd_a4b0,
        crate::havok::object_ops::hkapose::hka_pose_access_synced_pose_model_space(
            e,
            Ptr::new(pose)
        )
    );
    let model_pose = e.mem.u32(access);
    let pose = e.mem.u32(base + 0x88);
    let synced = typed_call!(
        FAMILY,
        0x00cd_b290,
        crate::havok::object_ops::hkapose::hka_pose_get_synced_pose_local_space(e, Ptr::new(pose))
    );
    let local_pose = e.mem.u32(synced);
    let owner = e.mem.u32(base + 0x2a4);
    let mapper = e.mem.u32(owner + 0x14);
    e.call(
        MAP_POSE,
        &args![mapper, model_block, local_pose, model_pose, 2u32],
    );
    let pose = e.mem.u32(base + 0x88);
    typed_call!(FAMILY,0x00cd_9fe0, crate::havok::sdk::support_90_sets_every_word_to_one_and_flags_the_object::sets_every_word_to_one_and_flags_the_object(e, Ptr::new(pose)));
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, model_block);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, first_pose_block);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, first);
}

// Typed from 00c7cb50
pub fn bhk_ragdoll_controller_update_debug_lines(e: &mut Engine, this: Ptr, stage: u32) {
    let base = this.addr();
    let world = e.mem.u32(base + 0x58);
    let scale = x87_quiet(e.mem.f32(world + 0x98));
    let inverse_scale = crate::native::to_float(1.0f64 / f64::from(scale));
    let owner = e.mem.u32(base + 0x84);
    if owner == 0 {
        return;
    }
    let entries = e.mem.u32(owner + 0xa0);
    let entry = e.mem.u32(entries.wrapping_add(stage.wrapping_mul(4)));
    let lines = e.vcall(entry, 0xc, &args![]).u32();
    if e.mem.u8(entry + 0x30) & 1 != 0 {
        return;
    }
    let first = e.mem.u32(base + 0x58);
    prepare_line_object(e, first);
    let second = e.mem.u32(base + 0x84);
    prepare_line_object(e, second);
    prepare_line_object(e, lines);
    let mappers = e.mem.u32(base + 0x2a4);
    let skeleton = if stage == 1 {
        e.mem.u32(mappers + 8)
    } else {
        e.mem.u32(mappers + 0xc)
    };
    let count = e.mem.u32(skeleton + 0x1c);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let (block, flags) = if count != 0 {
        let (block, bytes) = e.with_stack(4, |e, requested| {
            let requested = requested.addr();
            e.mem.set_u32(requested, count.wrapping_mul(0x30));
            let block = e.vcall(allocator, 0xc, &args![requested]).u32();
            (block, e.mem.i32(requested))
        });
        let capacity = bytes / 0x30;
        (
            block,
            if capacity == 0 {
                0x8000_0000
            } else {
                capacity as u32
            },
        )
    } else {
        (0, 0x8000_0000)
    };
    let list = e.mem.u32(base + 0x48);
    typed_call!(
        FAMILY,
        0x00ce_18f0,
        crate::havok::state_ops::hkaragdollinstance::hka_ragdoll_instance_get_pose_model_space(
            e,
            Ptr::new(list),
            Ptr::new(block),
            Ptr::new(base + 0x10)
        )
    );
    let access = if stage == 1 {
        0
    } else {
        let pose = e.mem.u32(base + 0x88);
        typed_call!(
            FAMILY,
            0x00cd_a4b0,
            crate::havok::object_ops::hkapose::hka_pose_access_synced_pose_model_space(
                e,
                Ptr::new(pose)
            )
        )
    };
    let mut line_offset = 0u32;
    for bone in 0..count {
        let parents = e.mem.u32(skeleton + 0xc);
        let parent = e.mem.i16(parents + 2 * bone);
        if parent == -1 {
            continue;
        }
        let line_objects = e.mem.u32(lines + 0xa0);
        let line = e.mem.u32(line_objects.wrapping_add(line_offset));
        if line == 0 {
            continue;
        }
        prepare_line_object(e, line);
        if stage == 1 {
            // c7ce30..c7ce5f: the 1.0 still on the x87 stack fills the last two lanes.
            let weight = x87_quiet_bits(e.mem.u32(LINE_DEFAULT_WEIGHT));
            let one = store_float(1.0);
            let mut color = [0, weight, one, one];
            let list = e.mem.u32(base + 0x48);
            let table = e.mem.u32(list + 0x20);
            let slot = e.mem.i32(table.wrapping_add(bone.wrapping_mul(4)));
            let entries = e.mem.u32(list + 8);
            if slot >= 0
                && e.mem
                    .u32(entries.wrapping_add((slot as u32).wrapping_mul(4)))
                    != 0
            {
                let body = typed_call!(FAMILY,0x00c7_6220, crate::havok::dispatch_ops::bhkragdollcontroller::and_index_through_the_table_or_answer_zero(e, Ptr::new(list), bone));
                let active = e.with_stack(4, |e, out| {
                    let out = out.addr();
                    e.call(0x00c7_61f0, &args![body, out]).ptr::<()>();
                    e.mem.u8(out) != 0
                });
                if active {
                    color = [0, 4, 8, 12].map(|offset| e.mem.u32(LINE_ACTIVE_COLOR + offset));
                }
            }
            let geometry = e.mem.u32(line + 0xb8);
            let target = e.mem.u32(geometry + 0x28);
            for (lane, value) in color.into_iter().enumerate() {
                e.mem.set_u32(
                    target + 4 * u32::try_from(lane).expect("index fits in a game word"),
                    value,
                );
            }
            let geometry = e.mem.u32(line + 0xb8);
            let target = e.mem.u32(geometry + 0x28);
            for (lane, value) in color.into_iter().enumerate() {
                e.mem.set_u32(
                    target + 0x10 + 4 * u32::try_from(lane).expect("index fits in a game word"),
                    value,
                );
            }
        }
        let poses = if stage == 1 { block } else { e.mem.u32(access) };
        let parents = e.mem.u32(skeleton + 0xc);
        let parent = i32::from(e.mem.i16(parents + 2 * bone));
        let parent_offset = (parent as u32).wrapping_mul(0x30);
        let parent_lanes = load4(e, poses.wrapping_add(parent_offset));
        let from = mulps([inverse_scale; 4], parent_lanes);
        let own_lanes = load4(e, poses.wrapping_add(0x30 * bone));
        let to = mulps(own_lanes, [inverse_scale; 4]);
        let vertices = e.with_stack(0x40, |e, scratch| {
            let scratch = scratch.addr();
            store4(e, scratch, from);
            store4(e, scratch + 0x10, to);
            e.call(POINT_COPY, &args![scratch + 0x20, scratch]);
            e.call(POINT_COPY, &args![scratch + 0x2c, scratch + 0x10]);
            [0, 4, 8, 12, 16, 20].map(|offset| e.mem.u32(scratch + 0x20 + offset))
        });
        let geometry = e.mem.u32(line + 0xb8);
        let data = e.mem.u32(geometry + 0x20);
        e.mem.set_u32(data, vertices[0]);
        e.mem.set_u32(data + 4, vertices[1]);
        e.mem.set_u32(data + 0xc, vertices[3]);
        e.mem.set_u32(data + 8, vertices[2]);
        e.mem.set_u32(data + 0x10, vertices[4]);
        e.mem.set_u32(data + 0x14, vertices[5]);
        line_offset += 4;
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    if flags & 0x8000_0000 == 0 {
        e.vcall(
            allocator,
            0x10,
            &args![block, (flags & 0x3fff_ffff).wrapping_mul(0x30)],
        );
    }
}

// Typed from 00c7d030
pub fn bhk_ragdoll_controller_update_ragdoll_rigid_bodies(e: &mut Engine, this: Ptr, source: u32) {
    let base = this.addr();
    let list = e.mem.u32(base + 0x48);
    let skeleton = e.mem.u32(list + 0x2c);
    let count = e.mem.i32(skeleton + 0x1c);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let rounded = (count as u32).wrapping_mul(0x30).wrapping_add(0x7f) & 0xffff_ff80;
    let first = e.mem.u32(router);
    e.mem.set_u32(router, first.wrapping_add(rounded));
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let second = e.mem.u32(router);
    e.mem.set_u32(router, second.wrapping_add(rounded));
    let saved_mode = e.mem.u32(base + 0xc);
    if e.mem.u8(base + 0x44) != 0 {
        e.mem.set_u32(base + 0xc, 1);
    }
    if e.mem.u8(base + 4) != 0 {
        typed_call!(FAMILY,0x00c7_a380, crate::havok::dispatch_ops::bhkragdollcontroller::bhk_ragdoll_powered_constraint_controller_stop_motors(e, list));
        e.mem.set_u8(base + 4, 0);
    }
    if source == 0 {
        let parents = e.mem.u32(skeleton + 0xc);
        let local = e.mem.u32(skeleton + 0x24);
        typed_call!(FAMILY,0x00cd_dcf0, crate::havok::vector_ops::hkaskeletonutils::hka_skeleton_utils_transform_local_pose_to_model_pose(e, count, parents, local, second));
        let local = e.mem.u32(skeleton + 0x24);
        let synced_owner = e.mem.u32(base + 0x88);
        let synced = e
            .call(GET_SYNCED_POSE_MODEL_SPACE, &args![synced_owner])
            .u32();
        let synced_pose = e.mem.u32(synced);
        let owner = e.mem.u32(base + 0x2a4);
        let mapper = e.mem.u32(owner + 0x10);
        e.call(MAP_POSE, &args![mapper, synced_pose, local, second, 2u32]);
        if e.mem.u32(base + 0xc) != 1 {
            let parents = e.mem.u32(skeleton + 0xc);
            e.call(
                MODEL_TO_LOCAL_POSE,
                &args![count as u32, parents, second, first],
            );
        }
    } else if count > 0 {
        for index in 0..count as u32 {
            copy16(e, source + 0x30 * index, first + 0x30 * index);
            copy16(e, source + 0x30 * index + 0x10, first + 0x30 * index + 0x10);
            copy16(e, source + 0x30 * index + 0x20, first + 0x30 * index + 0x20);
        }
    }
    match e.mem.u32(base + 0xc) {
        1 => {
            typed_call!(FAMILY,0x00ce_1ad0, crate::havok::vector_ops::hkaragdollinstance::placing_the_bodies_sets_their_transform_and_stops_the_ones_that_move(e, Ptr::new(list), Ptr::new(second), Ptr::new(base + 0x10)));
        }
        2 => drive_rigid_bodies(e, this, list, count, first, second),
        3 => {
            typed_call!(FAMILY,0x00c7_a2d0, crate::havok::dispatch_ops::bhkragdollcontroller::bhk_ragdoll_powered_constraint_controller_start_motors(e, list));
            typed_call!(FAMILY,0x00c7_a410, crate::havok::service_ops::bhkragdollcontroller::bhk_ragdoll_powered_constraint_controller_drive_to_pose(e, list, first));
            e.mem.set_u32(base + 0xc, 0);
        }
        _ => {}
    }
    if e.mem.u8(base + 0x44) != 0 {
        e.mem.set_u32(base + 0xc, saved_mode);
        e.mem.set_u8(base + 0x44, 0);
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, second);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, first);
}

// Typed from 00c7d3b0
pub fn bhk_ragdoll_controller_copy_pose_to_3d(
    e: &mut Engine,
    object: u32,
    node: u32,
    transforms: Ptr,
    moved: u32,
    motion: u32,
) {
    let collision = typed_call!(
        FAMILY,
        0x00c8_02d0,
        crate::havok::dispatch_ops::bhkutilfunctions::bhk_util_functions_find_next_collision_object(
            e,
            Ptr::new(object)
        )
    );
    let flag = if collision != 0 {
        let flags = e.mem.u16(collision + 0xc);
        u8::from(flags & 0x20 != 0 && (flags.to_le_bytes()[0] >> 6) & 1 == 0)
    } else {
        0
    };
    e.mem.set_u8(moved, flag);
    if flag != 0 {
        typed_call!(
            FAMILY,
            0x00c8_0330,
            crate::havok::dispatch_ops::bhkutilfunctions::bhk_util_functions_set_c_o_use_vel(
                e,
                0u32,
                Ptr::new(object)
            )
        );
    }
    if collision != 0 {
        let body = e.mem.u32(collision + 0x10);
        let kind = if body != 0 {
            let body = e.mem.u32(body + 8);
            if body != 0 {
                u32::from(e.mem.u8(body + 0xe8))
            } else {
                5
            }
        } else {
            5
        };
        e.mem.set_u32(motion, kind);
    }
    if e.mem.u32(motion) != 4 {
        e.call(SET_MOTION, &args![object, 4u32, 1u32, 0u32, 1u32]);
    }
    if object != 0 && node != 0 {
        typed_call!(FAMILY,0x00c7_bcb0, crate::havok::link_ops::bhkragdollcontroller::bhk_ragdoll_controller_copy_pose_to_3d_rec(e, object, node, transforms));
        e.with_stack(0xc, |e, record_ptr| {
            let record = record_ptr.addr();
            e.mem.set_f32(record, 0.0);
            for offset in 4..9 {
                e.mem.set_u8(record + offset, 0);
            }
            e.call(UPDATE_OBJECT, &args![object, record]);
        });
    }
}

// Typed from 00c7d630
pub fn bhk_ragdoll_controller_do_ragdoll_anim(e: &mut Engine, this: Ptr, _unused: u32) {
    let base = this.addr();
    if e.mem.u8(base + 0x43) != 0
        && e.mem.u8(base + 0xb3) == 0
        && e.mem.u8(base + 0x222) == 0
        && e.mem.u8(base + 0x21e) == 0
        && e.mem.u8(base + 0x28e) == 0
    {
        e.mem.set_u8(base + 0x43, 0);
        e.mem.set_u8(base + 0x41, 0);
    }
    if e.mem.u8(0x0126_7c28) == 0 || e.mem.u8(base + 0x41) == 0 {
        return;
    }
    let world = e.mem.u32(base + 0x58);
    let owner = e.mem.u32(world + 0x18);
    let transform = base + 0x10;
    e.with_stack(0x34, |e, record| {
        let record = record.addr();
        e.call(
            WORLD_TRANSFORM_FETCH,
            &args![owner + 0x68, record, world + 0x34],
        );
        e.with_stack(0x24, |e, result| {
            let product = e
                .call(MATRIX_MULTIPLY, &args![base + 0x60, result, record])
                .u32();
            for index in 0..9 {
                let value = e.mem.u32(product + 4 * index);
                e.mem.set_u32(record + 4 * index, value);
            }
        });
        e.mem.set_f32(record + 0x30, 1.0);
        typed_call!(
            FAMILY,
            0x00c7_4dd0,
            crate::havok::dispatch_ops::bhkragdollcontroller::ni2hk_ov2(
                e,
                Ptr::new(transform),
                Ptr::new(record)
            )
        )
        .cast::<()>();
    });
    if e.mem.u8(base + 0x40) == 0 {
        typed_call!(FAMILY,0x00c7_9680, crate::havok::service_ops::bhkragdollcontroller::bhk_ragdoll_controller_get_sg_pose_local_space(e, this));
        typed_call!(
            FAMILY,
            0x00c7_cb50,
            crate::havok::link_ops::bhkragdollcontroller::bhk_ragdoll_controller_update_debug_lines(
                e, this, 0
            )
        );
        if e.mem.u8(0x0126_7c34) != 0
            && (e.mem.u8(base + 0x222) != 0 || e.mem.u8(base + 0x223) != 0)
        {
            typed_call!(
                FAMILY,
                0x00c7_6350,
                crate::havok::dispatch_ops::bhkragdollcontroller::bhk_ragdoll_controller_do_foot_ik(
                    e, this, transform
                )
            );
        }
        if e.mem.u8(0x0126_7c40) != 0 && e.mem.u8(base + 0x21e) != 0 {
            typed_call!(
                FAMILY,
                0x00c7_51f0,
                crate::havok::service_ops::bhkragdollcontroller::bhk_ragdoll_controller_do_grab_ik(
                    e, this, transform
                )
            );
        }
        if e.mem.u8(0x0126_7c4c) != 0 && e.mem.u8(base + 0xb3) != 0 {
            e.call(UPDATE_SYNC_TRANSFORM, &args![base, transform]);
        }
    }
    let list = e.mem.u32(base + 0x48);
    let skeleton = e.mem.u32(list + 0x2c);
    let count = e.mem.u32(skeleton + 0x1c);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let rounded = count.wrapping_mul(0x30).wrapping_add(0x7f) & 0xffff_ff80;
    let cursor = e.mem.u32(router);
    e.mem.set_u32(router, cursor.wrapping_add(rounded));
    let source = if e.mem.u8(0x0126_7c64) != 0 && e.mem.u8(base + 0x256) != 0 {
        e.with_stack(4, |e, flag| {
            let flag = flag.addr();
            e.mem.set_u8(flag, 0);
            typed_call!(FAMILY,0x00c7_ba50, crate::havok::dispatch_ops::bhkragdollcontroller::bhk_ragdoll_controller_do_pose_matching(e, this, transform, cursor, flag));
            if e.mem.u8(flag) != 0 {
                cursor
            } else {
                0
            }
        })
    } else {
        0
    };
    typed_call!(FAMILY,0x00c7_d030, crate::havok::link_ops::bhkragdollcontroller::bhk_ragdoll_controller_update_ragdoll_rigid_bodies(e, this, source));
    typed_call!(
        FAMILY,
        0x00c7_cb50,
        crate::havok::link_ops::bhkragdollcontroller::bhk_ragdoll_controller_update_debug_lines(
            e, this, 1
        )
    );
    if e.mem.u8(base + 0x40) == 0 {
        if e.mem.u8(0x0126_7c58) != 0 && e.mem.u8(base + 0x28e) != 0 {
            typed_call!(FAMILY,0x00c7_c870, crate::havok::link_ops::bhkragdollcontroller::bhk_ragdoll_controller_do_ragdoll_feedback(e, this));
        }
        typed_call!(
            FAMILY,
            0x00c7_cb50,
            crate::havok::link_ops::bhkragdollcontroller::bhk_ragdoll_controller_update_debug_lines(
                e, this, 2
            )
        );
        typed_call!(FAMILY,0x00c7_9a50, crate::havok::service_ops::bhkragdollcontroller::bhk_ragdoll_controller_set_sg_pose_local_space(e, this));
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, cursor);
}

// Typed from 00c7de30
pub fn bhk_ragdoll_controller_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(
        FAMILY,
        0x00c7_d900,
        crate::havok::service_ops::bhkragdollcontroller::destroys_the_members_in_order(e, this)
    );
    if flags & 1 != 0 && this.addr() != 0 {
        let pad = u32::from(e.mem.u8(this.addr().wrapping_sub(1)));
        e.call(
            MEMORY_DEALLOCATE,
            &args![MEMORY_MANAGER, this.addr().wrapping_sub(pad)],
        );
    }
    this
}

// Typed from 00c7e3b0
pub fn builds_the_skeleton_and_the_pose_from_the_bone_records(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let root = e.mem.u32(base + 0x58);
    if root == 0 {
        return;
    }
    e.with_stack(0x20, |e, frame| {
        let records = frame.addr();
        let map = records + 0x10;
        let collision = typed_call!(FAMILY,0x00c8_02d0, crate::havok::dispatch_ops::bhkutilfunctions::bhk_util_functions_find_next_collision_object(e, Ptr::new(root)));
        let node = e.mem.u32(collision + 8);
        e.mem.set_u32(records, BONE_ARRAY_VTABLE);
        e.mem.set_u32(records + 4, 0);
        e.mem.set_u32(records + 8, 0);
        e.mem.set_u32(records + 0xc, 0);
        e.mem.set_u32(map, NODE_MAP_BASE_VTABLE);
        e.mem.set_u32(map + 4, 0x25);
        e.mem.set_u32(map + 0xc, 0);
        let table = e.call(ARRAY_ALLOCATE, &args![0x94u32]).u32();
        e.mem.set_u32(map + 8, table);
        let table_bytes = e.mem.u32(map + 4).wrapping_mul(4);
        e.call(CRT_MEMSET, &args![table, 0u32, table_bytes]);
        e.mem.set_u32(map, NODE_MAP_VTABLE);
        typed_call!(FAMILY,0x00c7_b4f0, crate::havok::service_ops::bhkragdollcontroller::records_the_node_and_the_children_that_have_a_collision_object(e, this, node, records, map));
        let mappers = e.mem.u32(base + 0x2a4);
        if e.mem.u32(mappers + 0xc) == 0 {
            build_skeleton(e, base, records);
        }
        let used = e.mem.u32(records + 8);
        for index in 0..used {
            let data = e.mem.u32(records + 4);
            let record = e.mem.u32(data + 4 * index);
            if record != 0 {
                let pad = u32::from(e.mem.u8(record - 1));
                e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, record - pad]);
            }
        }
        let data = e.mem.u32(records + 4);
        if data != 0 {
            e.vcall(records, 8, &args![data]);
            e.mem.set_u32(records + 4, 0);
            e.mem.set_u32(records + 0xc, 0);
            e.mem.set_u32(records + 8, 0);
        }
        let pose = build_pose(e, base);
        e.mem.set_u32(base + 0x88, pose);
        typed_call!(FAMILY,0x00cd_a110, crate::havok::object_ops::hkapose::hka_pose_set_to_reference_pose(e, Ptr::new(pose)));
        let mappers = e.mem.u32(base + 0x2a4);
        let skeleton = e.mem.u32(mappers + 0xc);
        let bones = e.mem.u32(skeleton + 0x1c);
        grow_array(e, base + 0x94, bones, 0x30);
        e.mem.set_u32(base + 0x98, bones);
        e.mem.set_u32(map, NODE_MAP_VTABLE);
        e.call(MAP_CLEAR, &args![map]);
        e.mem.set_u32(map, NODE_MAP_BASE_VTABLE);
        e.call(MAP_CLEAR, &args![map]);
        let table = e.mem.u32(map + 8);
        e.call(ARRAY_FREE, &args![table]);
        let data = e.mem.u32(records + 4);
        e.mem.set_u32(records, BONE_ARRAY_VTABLE);
        if data != 0 {
            let free = e.mem.u32(BONE_ARRAY_FREE_SLOT);
            e.call(free, &args![records, data]);
        }
    });
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
