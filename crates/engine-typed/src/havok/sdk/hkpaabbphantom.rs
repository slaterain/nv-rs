use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
const UPDATE_BROAD_PHASE: u32 = 0x00d0_7ec0;
const LABEL_END: u32 = 0x010c_41f8;
const LABEL_RAY: u32 = 0x010c_9538;
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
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
fn ray_filter(e: &Engine, this: Ptr, input: Ptr) -> (u32, u32) {
    let filter_info = e.mem.u32(input.addr() + 0x24);
    let mut filter_pointer = 0;
    if e.mem.u8(input.addr() + 0x20) != 0 {
        let world = e.mem.u32(this.addr() + 8);
        let filter = e.mem.u32(world + 0x7c);
        if filter != 0 {
            filter_pointer = filter + 0x10;
        }
    }
    (filter_info, filter_pointer)
}
fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
fn to_local_space(e: &Engine, transform: u32, point: Vec4) -> Vec4 {
    let c0 = load_vec(e, transform);
    let c1 = load_vec(e, transform + 0x10);
    let c2 = load_vec(e, transform + 0x20);
    let translation = load_vec(e, transform + 0x30);
    let d: Vec4 = std::array::from_fn(|lane| point[lane] - translation[lane]);
    let x_lane = [c0[0], c1[0], c2[0], c2[1]];
    let y_lane = [c0[1], c1[1], c2[1], c2[3]];
    let z_lane = [c0[2], c1[2], c2[2], c2[3]];
    std::array::from_fn(|lane| (d[1] * y_lane[lane] + d[0] * x_lane[lane]) + z_lane[lane] * d[2])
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
const LABEL_LINEAR_CAST: u32 = 0x010c_bfd0;
const FIRE_COLLIDABLE_REMOVED: u32 = 0x00ca_9520;
const GET_ALLOCATED_SIZE: u32 = 0x00d0_6f80;
const NAME_OVERLAPPING: u32 = 0x010c_bff0;
const PHANTOM_CLASS_RECORD: u32 = 0x0126_902c;
const FIRE_COLLIDABLE_ADDED: u32 = 0x00ca_94c0;
const QUICK_SORT_RECURSIVE: u32 = 0x00cf_2ed0;
const BASE_DEALLOCATE_INTERNAL_ARRAYS: u32 = 0x00d0_7e20;
fn release_overlapping_array(e: &mut Engine, this: Ptr) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity_word = e.mem.u32(this.addr() + 0xd8);
    e.mem.set_u32(this.addr() + 0xd4, 0);
    if (capacity_word as i32) >= 0 {
        let data = e.mem.u32(this.addr() + 0xd0);
        let bytes = (capacity_word & 0x3fff_ffff).wrapping_mul(4);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(this.addr() + 0xd0, 0);
    e.mem.set_u32(this.addr() + 0xd8, 0x8000_0000);
}
// Typed from 00cf2470
pub fn hkp_aabb_phantom_calc_aabb(e: &mut Engine, this: Ptr, out: Ptr) {
    copy_vec(e, this.addr() + 0xb0, out.addr());
    copy_vec(e, this.addr() + 0xc0, out.addr() + 0x10);
}

// Typed from 00cf24a0
pub fn hkp_aabb_phantom_set_aabb(e: &mut Engine, this: Ptr, aabb: Ptr) {
    let own = this.addr() + 0xb0;
    copy_vec(e, aabb.addr(), own);
    copy_vec(e, aabb.addr() + 0x10, own + 0x10);
    e.call(UPDATE_BROAD_PHASE, &args![this, own]);
}

// Typed from 00cf24d0
pub fn hkp_aabb_phantom_is_overlapping_collidable_added(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    collidable: u32,
) -> Ptr {
    let size = e.mem.i32(this.addr() + 0xd4);
    let data = e.mem.u32(this.addr() + 0xd0);
    let mut found = 0u8;
    let mut index = 0i32;
    if size > 0 {
        loop {
            if e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4))) == collidable {
                found = 1;
                break;
            }
            index += 1;
            if index >= size {
                break;
            }
        }
    }
    e.mem.set_u8(out.addr(), found);
    out
}

// Typed from 00cf26b0
pub fn hkp_aabb_phantom_cast_ray(e: &mut Engine, this: Ptr, input: Ptr, output: Ptr) {
    profile_record(e, LABEL_RAY);
    let (filter_info, filter_pointer) = ray_filter(e, this, input);
    let data = e.mem.u32(this.addr() + 0xd0);
    let size = e.mem.i32(this.addr() + 0xd4);
    let from = load_vec(e, input.addr());
    let to = load_vec(e, input.addr() + 0x10);
    e.with_stack(0x50, |e, block| {
        // The exe's frame: the hit flag byte at +0x1b, the local input at +0x20.
        let flag = block.addr() + 0x1b;
        let local = block.addr() + 0x20;
        let mut index = size.wrapping_sub(1);
        let mut cursor = data;
        while index >= 0 {
            let collidable = e.mem.u32(cursor);
            let shape = e.mem.u32(collidable);
            if shape != 0 {
                let transform = e.mem.u32(collidable + 8);
                let local_from = to_local_space(e, transform, from);
                let local_to = to_local_space(e, transform, to);
                store_vec(e, local, local_from);
                store_vec(e, local + 0x10, local_to);
                e.mem.set_u32(local + 0x20, filter_info);
                e.mem.set_u32(local + 0x24, filter_pointer);
                e.vcall(shape, 0x20, &args![flag, local, output]);
                if e.mem.u8(flag) != 0 {
                    e.mem.set_u32(output.addr() + 0x50, collidable);
                }
            }
            cursor = cursor.wrapping_add(4);
            index = index.wrapping_sub(1);
        }
    });
    let hit_collidable = e.mem.u32(output.addr() + 0x50);
    if hit_collidable != 0 {
        let transform = e.mem.u32(hit_collidable + 8);
        typed_call!(
            FAMILY,
            0x00c7_f700,
            crate::havok::maths::set_rotated_dir(e, output, Ptr::new(transform), output)
        );
    }
    profile_record(e, LABEL_END);
}

// Typed from 00cf2880
pub fn hkp_aabb_phantom_linear_cast(
    e: &mut Engine,
    this: Ptr,
    collidable: u32,
    cast_input: Ptr,
    cast_collector: u32,
    start_collector: u32,
) {
    profile_record(e, LABEL_LINEAR_CAST);
    let world = e.mem.u32(this.addr() + 8);
    let world_input = e.mem.u32(world + 0x78);
    let transform = e.mem.u32(collidable + 8);
    let point = load_vec(e, cast_input.addr());
    let translation = load_vec(e, transform + 0x30);
    let delta: Vec4 = std::array::from_fn(|lane| point[lane] - translation[lane]);
    let squares: Vec4 = std::array::from_fn(|lane| delta[lane] * delta[lane]);
    let length = (squares[2] + (squares[1] + squares[0])).sqrt();
    let filter = e.mem.u32(world + 0x7c);
    let dispatcher = e.mem.u32(world + 0x80);
    let count = e.mem.i32(this.addr() + 0xd4);
    e.with_stack(0x90, |e, block| {
        let flag = block.addr() + 0x13;
        let input = block.addr() + 0x20;
        for word in [0u32, 4, 0xc, 0x10, 0x14] {
            let value = e.mem.u32(world_input + word);
            e.mem.set_u32(input + word, value);
        }
        let to_y = x87_quiet_bits(e.mem.u32(cast_input.addr() + 0x14));
        e.mem.set_u32(input + 8, to_y);
        for offset in [0x20u32, 0x30, 0x40] {
            copy_vec(e, world_input + offset, input + offset);
        }
        store_vec(e, input + 0x50, delta);
        let to_x = x87_quiet_bits(e.mem.u32(cast_input.addr() + 0x10));
        e.mem.set_u32(input + 0x60, to_x);
        e.mem.set_f32(input + 0x64, x87_quiet(length));
        let world_word = e.mem.u32(world_input + 0x70);
        e.mem.set_u32(input + 0x68, world_word);
        let mut index = 0;
        while index < count {
            let data = e.mem.u32(this.addr() + 0xd0);
            let other = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
            let enabled = e
                .vcall(filter + 8, 4, &args![flag, collidable, other])
                .u32();
            let other_shape = e.mem.u32(other);
            if other_shape != 0 && e.mem.u8(enabled) != 0 && other != collidable {
                let shape = e.mem.u32(collidable);
                let first_type = e.mem.u32(shape + 0xc);
                let second_type = e.mem.u32(other_shape + 0xc);
                let slot = dispatcher
                    .wrapping_add(first_type.wrapping_add(0xd).wrapping_mul(0x20))
                    .wrapping_add(second_type);
                let record = u32::from(e.mem.u8(slot));
                let function = e.mem.u32(dispatcher + 0x9ac + record * 0x14);
                e.call(
                    function,
                    &args![collidable, other, input, cast_collector, start_collector],
                );
            }
            index += 1;
        }
    });
    profile_record(e, LABEL_END);
}

// Typed from 00cf2a60
pub fn hkp_aabb_phantom_remove_overlapping_collidable(e: &mut Engine, this: Ptr, collidable: u32) {
    let size = e.mem.i32(this.addr() + 0xd4);
    let mut found = -1i32;
    let mut index = 0i32;
    if size > 0 {
        let data = e.mem.u32(this.addr() + 0xd0);
        loop {
            let at = data.wrapping_add((index as u32).wrapping_mul(4));
            if e.mem.u32(at) == collidable {
                found = index;
                break;
            }
            index += 1;
            if index >= size {
                break;
            }
        }
    }
    let flag = (size as u32 & 0xffff_ff00) | u32::from(found >= 0);
    e.call(FIRE_COLLIDABLE_REMOVED, &args![this, collidable, flag]);
    if found >= 0 {
        let new_size = e.mem.i32(this.addr() + 0xd4).wrapping_sub(1);
        e.mem.set_i32(this.addr() + 0xd4, new_size);
        if new_size != found {
            let data = e.mem.u32(this.addr() + 0xd0);
            let last = e
                .mem
                .u32(data.wrapping_add((new_size as u32).wrapping_mul(4)));
            e.mem
                .set_u32(data.wrapping_add((found as u32).wrapping_mul(4)), last);
        }
        e.mem.set_u8(this.addr() + 0xdc, 1);
    }
}

// Typed from 00cf2ae0
pub fn hkp_aabb_phantom_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    collector: Ptr,
    _unused_2: u32,
) {
    let capacity_word = e.mem.u32(this.addr() + 0xd8);
    if (capacity_word as i32) >= 0 || e.mem.u8(collector.addr() + 0x10) != 0 {
        let data = e.mem.u32(this.addr() + 0xd0);
        let bytes = (capacity_word & 0x3fff_ffff).wrapping_mul(4);
        let allocated = e.call(GET_ALLOCATED_SIZE, &args![data, bytes]).u32();
        let data = e.mem.u32(this.addr() + 0xd0);
        let used = e.mem.u32(this.addr() + 0xd4).wrapping_mul(4);
        e.vcall(
            collector.addr(),
            0x14,
            &args![3u32, NAME_OVERLAPPING, data, used, allocated],
        );
    }
    typed_call!(
        FAMILY,
        0x00d0_7cf0,
        crate::havok::sdk::hkpphantom::hkp_phantom_calc_content_statistics(
            e,
            this,
            collector.addr(),
            PHANTOM_CLASS_RECORD
        )
    );
}

// Typed from 00cf2b50
pub fn hkp_aabb_phantom_add_overlapping_collidable(e: &mut Engine, this: Ptr, collidable: u32) {
    if e.call(FIRE_COLLIDABLE_ADDED, &args![this, collidable])
        .u32()
        == 0
    {
        let array = this.addr() + 0xd0;
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        if e.mem.u32(array + 4) == e.mem.u32(array + 8) & 0x3fff_ffff {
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
            .set_u32(data.wrapping_add(size.wrapping_mul(4)), collidable);
        e.mem.set_u32(array + 4, size.wrapping_add(1));
        e.mem.set_u8(this.addr() + 0xdc, 1);
    }
}

// Typed from 00cf2bb0
pub fn hkp_aabb_phantom_ensure_deterministic_order(e: &mut Engine, this: Ptr) {
    if e.mem.u8(this.addr() + 0xdc) != 0 {
        let size = e.mem.i32(this.addr() + 0xd4);
        if size > 1 {
            let data = e.mem.u32(this.addr() + 0xd0);
            e.call(
                QUICK_SORT_RECURSIVE,
                &args![data, 0u32, size - 1, this.addr() & 0xffff_ff00],
            );
        }
        e.mem.set_u8(this.addr() + 0xdc, 0);
    }
}

// Typed from 00cf2c50
pub fn hkp_aabb_phantom_deallocate_internal_arrays(e: &mut Engine, this: Ptr) -> u32 {
    if e.mem.u32(this.addr() + 0xd4) == 0 {
        release_overlapping_array(e, this);
    }
    e.call(BASE_DEALLOCATE_INTERNAL_ARRAYS, &args![this]).u32()
}
