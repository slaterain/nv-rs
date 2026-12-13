use super::{load_vec, store_vec};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MAP_CLEAR: u32 = 0x00cb_1a60;
const AABB_TREE_REMOVE: u32 = 0x00d9_c7d0;
fn tree_data(e: &mut Engine, collidable: u32) -> u16 {
    u16::from_le_bytes(
        e.call(GET_TREE_DATA, &args![collidable])
            .u32()
            .to_le_bytes()[..2]
            .try_into()
            .unwrap(),
    )
}
const GET_TREE_DATA: u32 = 0x00d0_83e0;
const AABB_TREE_CAST_RAY: u32 = 0x00d1_bd00;
const KD_TREE_CAST_RAY: u32 = 0x00d9_8ca0;
const LABEL_ACTIVE_TREE_SPLIT: u32 = 0x010c_d004;
const LABEL_CAST_RAY: u32 = 0x010c_d014;
const LABEL_INACTIVE_TREE_SPLIT: u32 = 0x010c_cff4;
const LABEL_SPLIT_END: u32 = 0x0107_6f38;
fn profile_pair_stamp(e: &mut Engine, first: u32, second: u32) -> Option<u32> {
    let (stream, cursor) = monitor_cursor(e);
    let cursor = cursor?;
    let stamp = time_stamp_low();
    e.mem.set_u32(cursor, first);
    e.mem.set_u32(cursor + 0xc, second);
    e.mem.set_u32(cursor + 4, stamp);
    e.mem.set_u32(stream + 4, cursor + 0x10);
    Some(stamp)
}
fn profile_record(e: &mut Engine, label: u32) {
    let (stream, cursor) = monitor_cursor(e);
    if let Some(cursor) = cursor {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
}
fn monitor_cursor(e: &mut Engine) -> (u32, Option<u32>) {
    let index: u32 = e.global(MONITOR_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![index]).u32();
    let cursor = e.mem.u32(stream + 4);
    let room = cursor < e.mem.u32(stream + 0xc);
    (stream, room.then_some(cursor))
}
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes(elapsed.as_nanos().to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
const MONITOR_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn is_inactivated(e: &mut Engine, collidable: u32) -> bool {
    if e.mem.u8(collidable.wrapping_add(0x18)) != 1 {
        return false;
    }
    let owner = collidable_owner(e, collidable);
    if owner == 0 {
        return false;
    }
    e.with_stack(4, |e, slot| {
        let answer = typed_call!(
            FAMILY,
            0x00c9_bff0,
            crate::havok::sdk::hkpentity::hkp_entity_is_active(e, Ptr::new(owner), slot)
        )
        .addr();
        e.mem.u8(answer) == 0
    })
}
fn move_to_inactivated(e: &mut Engine, base: u32, out: u32, index: i32) {
    let list = e.mem.u32(base + 0x44);
    let value = e.mem.u32(list.wrapping_add(4 * index as u32));
    let out_size = e.mem.u32(out + 4);
    let out_data = e.mem.u32(out);
    e.mem
        .set_u32(out_data.wrapping_add(out_size.wrapping_mul(4)), value);
    e.mem.set_u32(out + 4, out_size.wrapping_add(1));
    let size = e.mem.i32(base + 0x48).wrapping_sub(1);
    e.mem.set_i32(base + 0x48, size);
    if size != index {
        let list = e.mem.u32(base + 0x44);
        let last = e.mem.u32(list.wrapping_add(4 * size as u32));
        e.mem.set_u32(list.wrapping_add(4 * index as u32), last);
    }
}
fn collidable_owner(e: &Engine, collidable: u32) -> u32 {
    let offset = e.mem.u8(collidable.wrapping_add(0x10)) as i8;
    collidable.wrapping_add(offset as i32 as u32)
}
const SET_TREE_DATA: u32 = 0x00d0_8400;
fn array_push(e: &mut Engine, array: u32, value: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 4u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), value);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
const MAP_DESTRUCT: u32 = 0x00a2_9680;
const WORLD_REMOVE_LISTENERS: [u32; 4] = [0x00c9_17a0, 0x00c9_17f0, 0x00c9_1840, 0x00c9_18e0];
fn release_array(e: &mut Engine, allocator: u32, data: u32, capacity_word: u32, element: u32) {
    if capacity_word & 0x8000_0000 == 0 {
        let bytes = (capacity_word & 0x3fff_ffff).wrapping_mul(element);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
}
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const AABB_TREE_INSERT_ALL: u32 = 0x00d9_ce50;
const BOUNDS_W: u32 = 0x0101_1d78;
const LABEL_END: u32 = 0x010c_41f8;
const LABEL_TREE_BUILD: u32 = 0x010c_d0a4;
const LABEL_TREE_PREPARE: u32 = 0x010c_d0ac;
const RECIPROCAL_FILL: u32 = 0x010c_7170;
type Vec4 = [f32; 4];
fn integer_box_corner(e: &Engine, at: u32, w: f32) -> Vec4 {
    [
        unsigned_to_float(e, e.mem.u32(at)),
        unsigned_to_float(e, e.mem.u32(at + 4)),
        unsigned_to_float(e, e.mem.u32(at + 8)),
        w,
    ]
}

fn rcp_estimate(x: f32) -> f32 {
    engine_core::estimate::rcp(x)
}

fn unsigned_to_float(e: &Engine, value: u32) -> f32 {
    let signed = value as i32;
    let bias = if signed < 0 {
        f64::from(e.mem.f32(UNSIGNED_BIAS))
    } else {
        0.0
    };
    crate::native::to_float(f64::from(signed) + bias)
}
const UNSIGNED_BIAS: u32 = 0x0109_9378;
const BUILD_TREE: u32 = 0x00d9_db30;
const FINISH_TREE: u32 = 0x00d9_d950;
const LABEL_BUILD: u32 = 0x010c_d11c;
const LABEL_BUILD_KD_TREE_MT: u32 = 0x010c_d130;
const LABEL_BUILD_TREE_DISTRIBUTED: u32 = 0x010c_d104;
const LABEL_FINALIZE: u32 = 0x010c_d0b8;
const LABEL_FINISH_PPU: u32 = 0x010c_d0c4;
const LABEL_PREPARE: u32 = 0x010c_d124;
const LABEL_QUEUE: u32 = 0x010c_d0fc;
const LABEL_START: u32 = 0x010c_d0f4;
const LABEL_WAIT_FOR_COMPLETION: u32 = 0x010c_d0e0;
const LABEL_WAIT_SEMAPHORE: u32 = 0x010c_d0d0;
const QUEUE_ADD_JOB: u32 = 0x00d0_4b50;
const QUEUE_FINISH: u32 = 0x00d0_51b0;
const SOURCE_CONSTRUCT: u32 = 0x00d9_df50;
fn create_or_reset_kd_tree(e: &mut Engine, slot: u32, info: u32) {
    let tree = e.mem.u32(slot);
    if tree != 0 {
        e.call(KD_TREE_RESET, &args![tree, info]);
    } else {
        let allocator = router_allocator(e);
        let block = e.vcall(allocator, 4, &args![0x50u32]).u32();
        let tree = if block != 0 {
            e.call(KD_TREE_CONSTRUCT, &args![block, info]).u32()
        } else {
            0
        };
        e.mem.set_u32(slot, tree);
    }
}
fn profile_pair(e: &mut Engine, first: u32, second: u32) {
    profile_pair_stamp(e, first, second);
}
fn take_scratch_block(e: &mut Engine, allocator: u32, size_word: u32) -> (u32, u32) {
    e.mem.set_u32(size_word, 0x10);
    let block = e.vcall(allocator, 0xc, &args![size_word]).u32();
    let granted = e.mem.i32(size_word);
    let capacity = granted / 4;
    (
        block,
        if capacity == 0 {
            0x8000_0000
        } else {
            capacity as u32
        },
    )
}
const KD_TREE_CONSTRUCT: u32 = 0x00d9_7970;
const KD_TREE_RESET: u32 = 0x00d9_78d0;
// Typed from 00d08550
pub fn clears_the_flag_and_tail_calls_the_map_clear(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.set_u8(this.addr() + 0x69, 0);
    e.call(MAP_CLEAR, &args![this.addr() + 0x50]).u32()
}

// Typed from 00d08560
pub fn resets_the_list_size_and_two_bytes(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr() + 0x48, 0);
    e.mem.set_u8(this.addr() + 0x2c, 0);
    e.mem.set_u8(this.addr() + 0x69, 0);
}

// Typed from 00d08570
pub fn removes_a_listed_collidable_by_moving_the_last_one_in(
    e: &mut Engine,
    this: Ptr,
    object: u32,
) {
    let base = this.addr();
    let collidable = object.wrapping_add(0x10);
    if e.mem.u8(base + 0x24) == 0 {
        return;
    }
    let handle = tree_data(e, collidable);
    let count = e.mem.i32(base + 0x48);
    let mut found = None;
    if count > 0 {
        let data = e.mem.u32(base + 0x44);
        let mut index = 0i32;
        while index < count {
            if e.mem.u32(data.wrapping_add(4 * index as u32)) == collidable {
                found = Some(index);
                break;
            }
            index += 1;
        }
    }
    match found {
        Some(index) => {
            let size = e.mem.i32(base + 0x48).wrapping_sub(1);
            e.mem.set_i32(base + 0x48, size);
            if size != index {
                let data = e.mem.u32(base + 0x44);
                let last = e.mem.u32(data.wrapping_add(4 * size as u32));
                e.mem.set_u32(data.wrapping_add(4 * index as u32), last);
            }
        }
        None => {
            if handle != 0xffff {
                let tree = e.mem.u32(base + 0xc);
                e.call(AABB_TREE_REMOVE, &args![tree, u32::from(handle)]);
            }
        }
    }
}

// Typed from 00d085e0
pub fn cast_ray(e: &mut Engine, this: Ptr, ray: u32, filter_source: u32, collector: u32) {
    let base = this.addr();
    e.with_stack(0x44, |e, frame| {
        let object = frame.addr();
        let ray_collector = object + 0x20;
        let out = object + 0x40;
        e.mem.set_u32(out, collector);
        typed_call!(FAMILY,0x00d9_a040, crate::havok::sdk::support_97_the_constructor_sets_both_vtables_and_clears_the_fields::the_constructor_sets_both_vtables_and_clears_the_fields(e, Ptr::new(ray_collector)));
        let (second, first) = if filter_source != 0 {
            (filter_source + 0x14, filter_source + 0x10)
        } else {
            (0, 0)
        };
        e.mem.set_u32(ray_collector + 0x14, collector);
        e.mem.set_u32(ray_collector + 8, ray);
        e.mem.set_u32(ray_collector + 0xc, second);
        e.mem.set_u32(ray_collector + 0x10, first);
        if let Some(stamp) = profile_pair_stamp(e, LABEL_CAST_RAY, LABEL_ACTIVE_TREE_SPLIT) {
            e.mem.set_u32(out, stamp);
        }
        let tree = e.mem.u32(base + 0x10);
        if tree != 0 {
            e.mem.set_u32(object, 0x010c_cfb8);
            e.mem.set_u32(object + 0x14, 0);
            e.mem.set_u32(object + 0x10, collector);
            e.mem.set_u32(object + 4, ray);
            e.mem.set_u32(object + 8, second);
            e.mem.set_u32(object + 0xc, first);
            e.call(KD_TREE_CAST_RAY, &args![out, tree, ray, ray + 0x10, object]);
        }
        profile_record(e, LABEL_INACTIVE_TREE_SPLIT);
        if e.mem.u8(base + 0x24) != 0 {
            let inactive_tree = e.mem.u32(base + 0xc);
            e.call(
                AABB_TREE_CAST_RAY,
                &args![
                    inactive_tree,
                    ray,
                    ray + 0x10,
                    ray_collector + 4,
                    1.0f32.to_bits()
                ],
            );
        }
        profile_record(e, LABEL_SPLIT_END);
    });
}

// Typed from 00d08800
pub fn scan_active_list_and_get_inactivated(e: &mut Engine, this: Ptr, out: u32) -> bool {
    let base = this.addr();
    if e.mem.u8(base + 0x5c) != 0 {
        let mut index = e.mem.i32(base + 0x48).wrapping_sub(1);
        while index >= 0 {
            let list = e.mem.u32(base + 0x44);
            let collidable = e.mem.u32(list.wrapping_add(4 * index as u32));
            if is_inactivated(e, collidable) {
                move_to_inactivated(e, base, out, index);
            }
            index = index.wrapping_sub(1);
        }
        return true;
    }
    let last = e.mem.i32(base + 0x48).wrapping_sub(1);
    let cursor = e.mem.i32(base + 0x60);
    e.mem
        .set_i32(base + 0x60, if cursor >= last { last } else { cursor });
    let mut scanned = 0i32;
    if e.mem.i32(base + 0x64) > 0 {
        let mut round = 0i32;
        loop {
            let index = e.mem.i32(base + 0x60);
            e.mem.set_i32(base + 0x60, index.wrapping_sub(1));
            if index < 0 {
                let size = e.mem.u32(base + 0x48);
                e.mem.set_u32(base + 0x60, size);
                break;
            }
            let list = e.mem.u32(base + 0x44);
            let collidable = e.mem.u32(list.wrapping_add(4 * index as u32));
            if is_inactivated(e, collidable) {
                move_to_inactivated(e, base, out, index);
            }
            scanned += 1;
            round += 1;
            if round >= e.mem.i32(base + 0x64) {
                break;
            }
        }
    }
    scanned == e.mem.i32(base + 0x48)
}

// Typed from 00d08c90
pub fn push_back_to_active_list(e: &mut Engine, this: Ptr, object: u32) {
    if e.mem.u8(this.addr() + 0x24) == 0 {
        return;
    }
    e.call(SET_TREE_DATA, &args![object, 0xffffu32]);
    array_push(e, this.addr() + 0x44, object);
}

// Typed from 00d08e80
pub fn hkp_aabb_tree_world_manager_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, 0x010c_d078);
    e.mem.set_u32(base + 0x14, 0x010c_d05c);
    e.mem.set_u32(base + 0x18, 0x010c_d044);
    e.mem.set_u32(base + 0x1c, 0x010c_d034);
    e.mem.set_u32(base + 0x20, 0x010c_d024);
    for (index, remove) in WORLD_REMOVE_LISTENERS.into_iter().enumerate() {
        let world = e.mem.u32(base + 0x28);
        e.call(
            remove,
            &args![
                world,
                base + 0x14 + 4 * u32::try_from(index).expect("index fits in a game word")
            ],
        );
    }
    let inactive_tree = e.mem.u32(base + 0xc);
    if inactive_tree != 0 {
        e.vcall(inactive_tree, 0, &args![1u32]);
    }
    let kd_tree = e.mem.u32(base + 0x10);
    if kd_tree != 0 {
        typed_call!(
            FAMILY,
            0x00d9_7850,
            crate::havok::sdk::hkkdtree::hk_kd_tree_destructor(e, Ptr::new(kd_tree))
        );
        let allocator = router_allocator(e);
        e.vcall(allocator, 8, &args![kd_tree, 0x50u32]);
    }
    let block = e.mem.u32(base + 0x3c);
    let allocator = router_allocator(e);
    e.vcall(allocator, 8, &args![block, 0x10u32]);
    let semaphore = e.mem.u32(base + 0x6c);
    if semaphore != 0 {
        typed_call!(
            FAMILY,
            0x00d0_4370,
            crate::havok::dispatch_ops::hkwin32semaphore::hk_semaphore_destructor(
                e,
                Ptr::new(semaphore)
            )
        );
        let allocator = router_allocator(e);
        e.vcall(allocator, 8, &args![semaphore, 4u32]);
    }
    let allocator = router_allocator(e);
    e.call(MAP_CLEAR_AND_DEALLOCATE, &args![base + 0x50, allocator]);
    e.call(MAP_DESTRUCT, &args![base + 0x50]);
    let allocator = router_allocator(e);
    let capacity_word = e.mem.u32(base + 0x4c);
    e.mem.set_u32(base + 0x48, 0);
    let data = e.mem.u32(base + 0x44);
    release_array(e, allocator, data, capacity_word, 4);
    e.mem.set_u32(base + 0x44, 0);
    e.mem.set_u32(base + 0x4c, 0x8000_0000);
    e.mem.set_u32(base + 0x20, 0x010c_cf7c);
    e.mem.set_u32(base + 0x1c, 0x0104_de10);
    e.mem.set_u32(base, 0x0102_e388);
    e.mem.set_u32(base + 0x18, 0x0104_e3d0);
    e.mem.set_u32(base + 0x14, 0x0102_f13c);
}

// Typed from 00d09020
pub fn build_inactive_tree(e: &mut Engine, this: Ptr, array: u32, _unused_2: u32, _unused_3: u32) {
    let base = this.addr();
    let tree = e.mem.u32(base + 0xc);
    let count = e.mem.i32(array + 4);
    e.with_stack(0x50, |e, frame| {
        let b = frame.addr();
        // The AABB slots (elements of 0x20 bytes) at b + 0x40, the pointers at b + 0x30,
        // the handles at b + 0x24: data, size, capacity word (and the base at +0xc).
        e.mem.set_u32(b + 0x40, 0);
        e.mem.set_u32(b + 0x44, 0);
        e.mem.set_u32(b + 0x48, 0x8000_0000);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let top = e.mem.u32(router);
        let advance = (((count as u32) << 5).wrapping_add(0x7f)) & 0xffff_ff80;
        e.mem.set_u32(router, top.wrapping_add(advance));
        let flagged = (count as u32) | 0x8000_0000;
        e.mem.set_u32(b + 0x40, top);
        e.mem.set_u32(b + 0x48, flagged);
        e.mem.set_u32(b + 0x4c, top);
        let allocator = router_allocator(e);
        let capacity = (e.mem.u32(b + 0x48) & 0x3fff_ffff) as i32;
        if capacity < count {
            let doubled = capacity.wrapping_add(capacity);
            let wanted = if count < doubled { doubled } else { count };
            typed_call!(
                FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(b + 0x40),
                    wanted,
                    0x20u32 as i32
                )
            );
        }
        e.mem.set_u32(b + 0x44, count as u32);
        e.mem.set_u32(b + 0x30, 0);
        e.mem.set_u32(b + 0x34, 0);
        e.mem.set_u32(b + 0x38, 0x8000_0000);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let top = e.mem.u32(router);
        let advance = ((count as u32).wrapping_mul(4).wrapping_add(0x7f)) & 0xffff_ff80;
        e.mem.set_u32(router, top.wrapping_add(advance));
        e.mem.set_u32(b + 0x30, top);
        e.mem.set_u32(b + 0x38, flagged);
        e.mem.set_u32(b + 0x3c, top);
        let allocator = router_allocator(e);
        let capacity = (e.mem.u32(b + 0x38) & 0x3fff_ffff) as i32;
        if capacity < count {
            let doubled = capacity.wrapping_add(capacity);
            let wanted = if count < doubled { doubled } else { count };
            typed_call!(
                FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(b + 0x30),
                    wanted,
                    4u32 as i32
                )
            );
        }
        e.mem.set_u32(b + 0x34, count as u32);
        profile_record(e, LABEL_TREE_PREPARE);
        let world = e.mem.u32(base + 0x28);
        let bounds = e.mem.u32(world + 0x78).wrapping_add(0x20);
        let mut index = 0i32;
        let mut offset = 0u32;
        while index < count {
            let w = e.mem.f32(BOUNDS_W);
            let collidables = e.mem.u32(array);
            let collidable = e.mem.u32(collidables.wrapping_add(4 * index as u32));
            let slots = e.mem.u32(b + 0x40);
            let slot = slots.wrapping_add(offset);
            let box_at = collidable.wrapping_add(0x20);
            if e.mem.u32(box_at) <= e.mem.u32(box_at + 0x10) {
                let low = integer_box_corner(e, box_at, w);
                let high = integer_box_corner(e, box_at + 0x10, w);
                let scale = load_vec(e, bounds + 0x20);
                let fill = load_vec(e, RECIPROCAL_FILL);
                let scale = [scale[0], scale[1], scale[2], fill[3]];
                let estimate = scale.map(rcp_estimate);
                let refined: Vec4 = std::array::from_fn(|lane| {
                    (estimate[lane] + estimate[lane])
                        - (estimate[lane] * scale[lane]) * estimate[lane]
                });
                let origin = load_vec(e, bounds);
                let low: Vec4 = std::array::from_fn(|lane| refined[lane] * low[lane]);
                let high: Vec4 = std::array::from_fn(|lane| high[lane] * refined[lane]);
                let low: Vec4 = std::array::from_fn(|lane| low[lane] - origin[lane]);
                let high: Vec4 = std::array::from_fn(|lane| high[lane] - origin[lane]);
                store_vec(e, slot, low);
                store_vec(e, slot + 0x10, high);
            } else {
                let shape = e.mem.u32(collidable);
                let transform = e.mem.u32(collidable + 8);
                e.vcall(shape, 0x1c, &args![transform, 0u32, slot]);
            }
            let collidables = e.mem.u32(array);
            let value = e.mem.u32(collidables.wrapping_add(4 * index as u32));
            let pointers = e.mem.u32(b + 0x30);
            e.mem
                .set_u32(pointers.wrapping_add(4 * index as u32), value);
            offset = offset.wrapping_add(0x20);
            index += 1;
        }
        profile_record(e, LABEL_END);
        e.mem.set_u32(b + 0x24, 0);
        e.mem.set_u32(b + 0x28, 0);
        e.mem.set_u32(b + 0x2c, 0x8000_0000);
        profile_record(e, LABEL_TREE_BUILD);
        if count > 0 {
            let slots = e.mem.u32(b + 0x40);
            let pointers = e.mem.u32(b + 0x30);
            e.call(
                AABB_TREE_INSERT_ALL,
                &args![tree, slots, pointers, count as u32, b + 0x24],
            );
        }
        profile_record(e, LABEL_END);
        let mut index = 0i32;
        while index < count {
            let handles = e.mem.u32(b + 0x24);
            let handle = e.mem.u16(handles.wrapping_add(2 * index as u32));
            let collidables = e.mem.u32(array);
            let collidable = e.mem.u32(collidables.wrapping_add(4 * index as u32));
            e.call(SET_TREE_DATA, &args![collidable, u32::from(handle)]);
            index += 1;
        }
        let allocator = router_allocator(e);
        let capacity_word = e.mem.u32(b + 0x2c);
        e.mem.set_u32(b + 0x28, 0);
        let handles = e.mem.u32(b + 0x24);
        release_array(e, allocator, handles, capacity_word, 2);
        let pointer_base = e.mem.u32(b + 0x3c);
        e.mem.set_u32(b + 0x24, 0);
        e.mem.set_u32(b + 0x2c, 0x8000_0000);
        if pointer_base == e.mem.u32(b + 0x30) {
            e.mem.set_u32(b + 0x34, 0);
        }
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        e.mem.set_u32(router, pointer_base);
        let allocator = router_allocator(e);
        let capacity_word = e.mem.u32(b + 0x38);
        e.mem.set_u32(b + 0x34, 0);
        let pointers = e.mem.u32(b + 0x30);
        release_array(e, allocator, pointers, capacity_word, 4);
        let slot_base = e.mem.u32(b + 0x4c);
        e.mem.set_u32(b + 0x30, 0);
        e.mem.set_u32(b + 0x38, 0x8000_0000);
        if slot_base == e.mem.u32(b + 0x40) {
            e.mem.set_u32(b + 0x44, 0);
        }
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        e.mem.set_u32(router, slot_base);
        let allocator = router_allocator(e);
        let capacity_word = e.mem.u32(b + 0x48);
        e.mem.set_u32(b + 0x44, 0);
        let slots = e.mem.u32(b + 0x40);
        release_array(e, allocator, slots, capacity_word, 0x20);
    });
}

// Typed from 00d094a0
pub fn build_kd_tree(
    e: &mut Engine,
    this: Ptr,
    kd_slot: u32,
    array: u32,
    world: u32,
    job_queue: u32,
    thread_pool: u32,
) {
    let base = this.addr();
    let distributed = job_queue != 0 && thread_pool != 0 && e.mem.i32(array + 4) >= 0x20;
    e.with_stack(0xd0, |e, frame| {
        let b = frame.addr();
        if !distributed {
            e.call(SOURCE_CONSTRUCT, &args![b + 0xc4, array, world]);
            let count = typed_call!(FAMILY,0x00d9_e000, crate::havok::scalar::hkp_collidable_mediator_get_num_primitives(e, Ptr::new(b + 0xc4)));
            typed_call!(FAMILY,0x00d9_76d0, crate::havok::sdk::hkkdtree::hk_kd_tree_cinfo_hk_kd_tree_cinfo(e, Ptr::new(b + 0x20)));
            let world_object = e.mem.u32(world + 0x58);
            e.mem.set_u32(b + 0x20, count);
            e.mem.set_u8(b + 0x25, 0);
            e.vcall(world_object, 0x40, &args![b + 0x30, b + 0x40]);
            create_or_reset_kd_tree(e, kd_slot, b + 0x20);
            let words = e.mem.u32(base + 0x30);
            typed_call!(FAMILY,0x00d9_dab0, crate::havok::dispatch_ops::hkkdtreebuildingutils::hk_kd_tree_building_utils_project_primitives(e, Ptr::new(b + 0xc4), 0u32 as i32, count as i32, Ptr::new(words)));
            let tree = e.mem.u32(kd_slot);
            e.call(BUILD_TREE, &args![base + 0x30, tree]);
            return;
        }
        profile_pair(e, LABEL_BUILD_KD_TREE_MT, LABEL_PREPARE);
        let count = e.mem.u32(array + 4);
        e.mem.set_u32(b + 0x54, count);
        typed_call!(FAMILY,0x00d9_76d0, crate::havok::sdk::hkkdtree::hk_kd_tree_cinfo_hk_kd_tree_cinfo(e, Ptr::new(b + 0x20)));
        let world_object = e.mem.u32(world + 0x58);
        e.mem.set_u32(b + 0x20, count);
        e.mem.set_u8(b + 0x25, 1);
        e.vcall(world_object, 0x40, &args![b + 0x30, b + 0x40]);
        create_or_reset_kd_tree(e, kd_slot, b + 0x20);
        let sync_block = e.mem.u32(base + 0x3c);
        e.mem.set_u32(sync_block, 4);
        let allocator = router_allocator(e);
        let (block_1, capacity_1) = take_scratch_block(e, allocator, b + 0x10);
        e.mem.set_u32(b + 0x58, block_1);
        e.mem.set_u32(b + 0x14, capacity_1);
        let allocator = router_allocator(e);
        let (block_2, capacity_2) = take_scratch_block(e, allocator, b + 0x1c);
        e.mem.set_u32(b + 0x5c, block_2);
        e.mem.set_u32(b + 0x18, capacity_2);
        let job = b + 0x60;
        let tree = e.mem.u32(kd_slot);
        e.mem.set_u32(job + 0x14, sync_block);
        e.mem.set_u16(job + 6, 0xffff);
        e.mem.set_u16(job + 4, 0x60);
        let world_data = e.mem.u32(world + 0x78);
        e.mem.set_u32(job + 0x1c, world_data);
        let semaphore = e.mem.u32(base + 0x6c);
        e.mem.set_u32(job + 0x10, semaphore);
        let words_0 = e.mem.u32(base + 0x30);
        e.mem.set_u32(job + 0x20, words_0);
        let array_data = e.mem.u32(array);
        e.mem.set_u32(job + 0x50, array_data);
        let words_1 = e.mem.u32(base + 0x34);
        e.mem.set_u32(job + 0x34, block_2);
        e.mem.set_u8(job + 1, 3);
        e.mem.set_u32(job + 0x18, 0);
        e.mem.set_u8(job + 2, 1);
        e.mem.set_u8(job, 6);
        e.mem.set_u32(job + 0x24, words_1);
        e.mem.set_u32(job + 0x30, block_1);
        let tree_field_10 = e.mem.u32(tree + 0x10);
        e.mem.set_u32(job + 0x38, tree_field_10);
        let tree_field_0 = e.mem.u32(tree);
        e.mem.set_u32(job + 0x28, tree_field_0);
        let tree_sum = e.mem.u32(tree + 0x18).wrapping_add(e.mem.u32(tree + 0x14));
        e.mem.set_u32(job + 0x3c, tree_sum);
        let tree_field_1c = e.mem.u32(tree + 0x1c);
        e.mem.set_u32(job + 0x2c, tree_field_1c);
        let tree_field_18 = e.mem.u32(tree + 0x18);
        e.mem.set_u32(job + 0x40, tree_field_18);
        profile_record(e, LABEL_BUILD);
        profile_pair(e, LABEL_BUILD_TREE_DISTRIBUTED, LABEL_QUEUE);
        e.call(QUEUE_ADD_JOB, &args![job_queue, job, 0u32]);
        profile_record(e, LABEL_START);
        e.vcall(thread_pool, 0xc, &args![job_queue, 3u32]);
        e.call(QUEUE_FINISH, &args![job_queue]);
        profile_record(e, LABEL_WAIT_FOR_COMPLETION);
        e.vcall(thread_pool, 0x10, &args![]);
        profile_record(e, LABEL_WAIT_SEMAPHORE);
        let semaphore = e.mem.u32(base + 0x6c);
        typed_call!(FAMILY,0x00d0_4380, crate::havok::dispatch_ops::hkwin32semaphore::hk_semaphore_acquire(e, Ptr::new(semaphore)));
        profile_record(e, LABEL_FINISH_PPU);
        let block_2_now = e.mem.u32(job + 0x34);
        let block_1_now = e.mem.u32(job + 0x30);
        let count_now = e.mem.u32(b + 0x54);
        let tree = e.mem.u32(kd_slot);
        e.call(
            FINISH_TREE,
            &args![tree, count_now, block_1_now, block_2_now],
        );
        profile_record(e, LABEL_SPLIT_END);
        profile_record(e, LABEL_FINALIZE);
        profile_record(e, LABEL_SPLIT_END);
        let allocator = router_allocator(e);
        let capacity_word = e.mem.u32(b + 0x18);
        let data = e.mem.u32(b + 0x5c);
        release_array(e, allocator, data, capacity_word, 4);
        let allocator = router_allocator(e);
        let capacity_word = e.mem.u32(b + 0x14);
        let data = e.mem.u32(b + 0x58);
        release_array(e, allocator, data, capacity_word, 4);
    });
}
