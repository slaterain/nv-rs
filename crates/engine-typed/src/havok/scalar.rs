//! Small Havok operations on object fields, indices and packed values.
use engine_core::{ptr::Ptr, Engine};

// Typed from 00c66300
pub fn bhk_world_increment_batch_add(e: &mut Engine, this: Ptr) {
    let count = e.mem.u32(this.addr() + 0x18);
    e.mem.set_u32(this.addr() + 0x18, count.wrapping_add(1));
}

// Typed from 00c66310
pub fn bhk_world_increment_batch_remove(e: &mut Engine, this: Ptr) {
    let count = e.mem.u32(this.addr() + 0x1c);
    e.mem.set_u32(this.addr() + 0x1c, count.wrapping_add(1));
}

// Typed from 00c747d0
pub fn update_ragdoll_state(e: &mut Engine, this: u32, flag: u32) {
    let old = e.mem.u8(this + 0x222);
    let new = if e.mem.u8(this + 0x43) != 0 {
        old
    } else if e.mem.u8(this + 0x220) != 0 && flag.to_le_bytes()[0] != 0 {
        1
    } else {
        0
    };
    e.mem.set_u8(this + 0x222, new);
    if old != 0 && new == 0 {
        e.mem.set_u8(this + 0x223, 1);
    }
}

// Typed from 00c74820
pub fn select_ragdoll_flag(e: &mut Engine, this: u32, index: u32, flag: u32) {
    let flag = flag.to_le_bytes()[0];
    if flag != 0 {
        let value = if e.mem.u8(this + 0x43) == 0 {
            (e.mem.u8(this + 0x21d) != 0) as u8
        } else {
            e.mem.u8(this + 0x21e)
        };
        e.mem.set_u8(this + 0x21e, value);
    }
    if e.mem.u8(this + 0x21e) != 0 {
        let slot = this
            .wrapping_add(index.wrapping_mul(48))
            .wrapping_add(0x1bc);
        e.mem.set_u8(slot, flag);
    }
}

// Typed from 00c74890
pub fn set_ragdoll_slot(e: &mut Engine, this: u32, index: u32, value: u32) {
    let slot = this
        .wrapping_add(index.wrapping_mul(48))
        .wrapping_add(0x1b0);
    e.mem.set_u32(slot, value);
}

// Typed from 00c748b0
pub fn begin_ragdoll_update(e: &mut Engine, this: u32) {
    if e.mem.u32(this + 0x194) == 0 {
        e.mem.set_u8(this + 0x181, 1);
        e.mem.set_u32(this + 0x194, 1);
    }
}

// Typed from 00c75f60
pub fn set_key_and_value(e: &mut Engine, _this: u32, item: Ptr, key: u32, value: u32) {
    e.mem.set_u32(item.addr() + 4, key);
    e.mem.set_u16(
        item.addr() + 8,
        u16::from_le_bytes([value.to_le_bytes()[0], value.to_le_bytes()[1]]),
    );
}

// Typed from 00c762f0
pub fn lookup_ragdoll_entry(e: &mut Engine, this: Ptr) -> u32 {
    let list = e.mem.u32(this.addr() + 0x48);
    if list == 0 {
        return 0;
    }
    let position = e.mem.u32(this.addr() + 0x2b8);
    let table = e.mem.u32(list + 0x20);
    let slot = e.mem.i32(table.wrapping_add(position.wrapping_mul(4)));
    if slot < 0 {
        return 0;
    }
    let entries = e.mem.u32(list + 8);
    e.mem
        .u32(entries.wrapping_add((slot as u32).wrapping_mul(4)))
}

// Typed from 00c76320
pub fn first_ragdoll_property(e: &mut Engine, this: Ptr) -> u32 {
    let list = e.mem.u32(this.addr() + 0x48);
    if list == 0 {
        return 0;
    }
    let entries = e.mem.u32(list + 8);
    let first = e.mem.u32(entries);
    if first == 0 {
        return 0;
    }
    let inner = e.mem.u32(first + 8);
    if inner == 0 {
        return 0;
    }
    e.mem.u32(inner + 0x350)
}

// Typed from 00c84e20
pub fn bhk_shape_copy_cinfo(e: &mut Engine, this: Ptr, out: Ptr) {
    let mut value = 0;
    if this.addr() != 0 {
        let object = e.mem.u32(this.addr() + 8);
        if object != 0 {
            value = e.mem.u32(object + 8);
        }
    }
    e.mem.set_u32(out.addr(), value);
}

// Typed from 00c86420
pub fn hkp_motion_set_deactivation_class(e: &mut Engine, this: Ptr, class: u8) {
    e.mem.set_u8(this.addr() + 0xbe, class);
}

// Typed from 00c9a420
pub fn reject_query(_e: &mut Engine, _this: u32, _unused_1: u32) -> bool {
    false
}

// Typed from 00c9e3d0
pub fn hkp_phantom_callback_shape_cast_ray_impl(
    e: &mut Engine,
    _this: Ptr,
    result: u32,
    _input: u32,
    _output: u32,
) -> u32 {
    e.mem.set_u8(result, 0);
    result
}

// Typed from 00c9e810
pub fn hkp_shape_phantom_get_motion_state(_e: &mut Engine, this: Ptr) -> Ptr {
    Ptr::new(this.addr() + 0xb0)
}

// Typed from 00cb0da0
pub fn hk_monitor_stream_reset(e: &mut Engine, stream: Ptr) {
    let start = e.mem.u32(stream.addr());
    e.mem.set_u32(stream.addr() + 4, start);
}

// Typed from 00cb15a0
pub fn hk_stream_reader_tell(_e: &mut Engine, _this: Ptr) -> i32 {
    -1
}

// Typed from 00cb15e0
pub fn hk_stream_writer_tell(_e: &mut Engine, _this: Ptr) -> i32 {
    -1
}

// Typed from 00cb15f0
pub fn hk_stream_writer_seek_tell_supported(e: &mut Engine, _this: Ptr, out: u32) -> u32 {
    e.mem.set_u8(out, 0);
    out
}

// Typed from 00cb8a90
pub fn hkp_limited_hinge_constraint_data_set_body_to_notify(
    e: &mut Engine,
    this: Ptr,
    index: u32,
) -> Ptr {
    let shift = index & 0x1f;
    let mask = if shift < 8 { 1u8 << shift } else { 0 };
    e.mem.set_u8(this.addr() + 0xd6, mask);
    this
}

// Typed from 00cb8ab0
pub fn hkp_limited_hinge_constraint_data_get_notified_body_index(e: &mut Engine, this: Ptr) -> u32 {
    u32::from(e.mem.u8(this.addr() + 0xd6)) >> 1
}

// Typed from 00cb8b10
pub fn hkp_limited_hinge_constraint_data_get_runtime_info(
    e: &mut Engine,
    _this: Ptr,
    _unused_0: u32,
    info: Ptr,
) {
    e.mem.set_u32(info.addr() + 4, 8);
    e.mem.set_u32(info.addr(), 0x50);
}

// Typed from 00cbe1b0
pub fn hkp_hinge_constraint_data_set_body_to_notify(e: &mut Engine, this: Ptr, index: u32) -> Ptr {
    let shift = index & 0x1f;
    let mask = if shift < 8 { 1u8 << shift } else { 0 };
    e.mem.set_u8(this.addr() + 0xa6, mask);
    this
}

// Typed from 00cbe1d0
pub fn hkp_hinge_constraint_data_get_notified_body_index(e: &mut Engine, this: Ptr) -> u32 {
    u32::from(e.mem.u8(this.addr() + 0xa6)) >> 1
}

// Typed from 00cbe1e0
pub fn hkp_hinge_constraint_data_get_runtime_info(
    e: &mut Engine,
    _this: Ptr,
    want_runtime: u8,
    info: Ptr,
) {
    let (size, results) = if want_runtime != 0 { (0x28, 5) } else { (0, 0) };
    e.mem.set_u32(info.addr() + 4, results);
    e.mem.set_u32(info.addr(), size);
}

// Typed from 00cbf270
pub fn hk_memory_allocator_can_alloc_total(_e: &mut Engine, _this: Ptr, _unused_1: u32) -> bool {
    true
}

// Typed from 00cbfb90
#[allow(clippy::too_many_arguments)] // The virtual method takes all eight words.
pub fn hkp_collision_filter_num_shape_key_hits_limit_breached(
    e: &mut Engine,
    _unused_this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
    _unused_6: u32,
    seventh: u32,
) -> u32 {
    let _ = e;
    seventh
}

// Typed from 00cc0680
pub fn hk_memory_track_stream_writer_tell(e: &mut Engine, this: Ptr) -> u32 {
    let record = e.mem.u32(this.addr() + 8);
    e.mem
        .u32(record + 0xc)
        .wrapping_sub(1)
        .wrapping_mul(e.mem.u32(record))
        .wrapping_add(e.mem.u32(record + 4))
}

// Typed from 00ccba20
pub fn bhk_extended_mesh_shape_data_is_equal(_e: &mut Engine, this: Ptr, other: u32) -> bool {
    other == this.addr()
}

// Typed from 00cd06c0
pub fn set_paired_values(e: &mut Engine, this: Ptr, value: u32) {
    e.mem.set_u32(this.addr() + 4, value);
    e.mem.set_u32(this.addr() + 0x18, value);
}

// Typed from 00cd8800
pub fn hka_raycast_interface_cast_ray(
    e: &mut Engine,
    _this: Ptr,
    hit: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
) -> Ptr {
    e.mem.set_u8(hit.addr(), 0);
    hit
}

// Typed from 00cd8810
#[allow(clippy::too_many_arguments)] // Preserve the registered signature.
pub fn hka_raycast_interface_cast_ray_ov2(
    e: &mut Engine,
    _this: Ptr,
    hit: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> Ptr {
    e.mem.set_u8(hit.addr(), 0);
    hit
}

// Typed from 00cdf6c0
pub fn hkp_malleable_constraint_data_get_wrapped_constraint_data(e: &mut Engine, this: Ptr) -> Ptr {
    Ptr::new(e.mem.u32(this.addr() + 0xc))
}

// Typed from 00cdf6d0
pub fn constraint_child(e: &mut Engine, this: Ptr) -> Ptr {
    Ptr::new(e.mem.u32(this.addr() + 0xc))
}

// Typed from 00cf3070
pub fn set_priority(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr() + 0x1c, value);
    let record = e.mem.u32(this.addr() + 0x30);
    if record != 0 {
        e.mem.set_u8(record + 0x13, value);
    }
}

// Typed from 00cf3dd0
pub fn get_entity_value(e: &mut Engine, this: Ptr) -> u32 {
    let mut entity = e.mem.u32(this.addr() + 0x14);
    if e.mem.u8(entity + 0xe8) == 5 {
        entity = e.mem.u32(this.addr() + 0x18);
    }
    e.mem.u32(entity + 0xcc)
}

// Typed from 00cf4f00
pub fn clear_collision_bit(e: &mut Engine, this: Ptr, index: u32) {
    let word_at = this.addr() + 0x50 + (index >> 5) * 4;
    let before = e.mem.u32(word_at);
    let after = !(1u32 << (index & 0x1f)) & before;
    if before != after {
        e.mem.set_u32(word_at, after);
        let count = e.mem.u16(this.addr() + 0x26);
        e.mem.set_u16(this.addr() + 0x26, count.wrapping_add(1));
    }
}

// Typed from 00cf4f30
pub fn set_collision_bit(e: &mut Engine, this: Ptr, index: u32) {
    let word_at = this.addr() + 0x50 + (index >> 5) * 4;
    let before = e.mem.u32(word_at);
    let after = (1u32 << (index & 0x1f)) | before;
    if before != after {
        e.mem.set_u32(word_at, after);
        let count = e.mem.u16(this.addr() + 0x26);
        e.mem
            .set_u16(this.addr() + 0x26, count.wrapping_add(0xffff));
    }
}

// Typed from 00cf5070
pub fn read_key_first(e: &mut Engine, this: Ptr, key: u32, _unused_1: u32) -> u32 {
    let data = e.mem.u32(this.addr() + 8);
    e.mem.u32(data.wrapping_add(key << 4))
}

// Typed from 00cf5080
pub fn read_key_second(e: &mut Engine, this: Ptr, key: u32) -> u32 {
    let data = e.mem.u32(this.addr() + 8);
    e.mem.u32(data.wrapping_add(key << 4).wrapping_add(4))
}

// Typed from 00cf50a0
pub fn store_indexed_word(e: &mut Engine, this: Ptr, index: u32, value: u32) {
    let data = e.mem.u32(this.addr() + 0x18);
    e.mem
        .set_u32(data.wrapping_add(index << 4).wrapping_add(4), value);
}

// Typed from 00cf5830
pub fn adjusted_entry_count(e: &mut Engine, this: Ptr) -> i32 {
    let count = e.mem.i32(this.addr() + 0xc);
    count.wrapping_sub(i32::from(e.mem.u16(this.addr() + 0x16)))
}

// Typed from 00cf69a0
pub fn finish_loaded_object(e: &mut Engine, object: Ptr, _unused_1: u32) -> u32 {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x0102_e378);
    }
    object.addr()
}

// Typed from 00cf6dc0
pub fn hkp_default_convex_list_filter_get_convex_list_collision_type(
    e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    first: Ptr,
    second: Ptr,
) -> u32 {
    let first_shape = e.mem.u32(first.addr());
    let shape_type = e.mem.u32(first_shape + 0xc);
    let second_shape = e.mem.u32(second.addr());
    let entry = e.mem.u32(second_shape + 0x110 + shape_type.wrapping_mul(4));
    (entry >> 8) & 1
}

// Typed from 00cfb050
pub fn clear_entry_return_data(e: &mut Engine, _unused_0: u32, entry: Ptr, data: u32) -> u32 {
    e.mem.set_u8(entry.addr(), 0);
    data
}

// Typed from 00cfb070
pub fn retain_data(
    _e: &mut Engine,
    _unused_0: u32,
    _unused_1: u32,
    data: u32,
    _unused_3: u32,
    _unused_4: u32,
) -> u32 {
    data
}

// Typed from 00cfb1e0
pub fn set_dispatch_flag(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr() + 0x1e23, value);
}

// Typed from 00cfcb80
pub fn smaller_word(_e: &mut Engine, a: u16, b: u16) -> u16 {
    a.min(b)
}

// Typed from 00d01a60
pub fn hkp_collidable_bounding_volume_data_constructor(e: &mut Engine, this: Ptr) -> Ptr {
    let address = this.addr();
    e.mem.set_u16(address + 0x20, 0);
    e.mem.set_u16(address + 0x22, 0);
    e.mem.set_u32(address + 0x24, 0);
    e.mem.set_u32(address + 0x28, 0);
    e.mem.set_u32(address, 1);
    e.mem.set_u32(address + 0x10, 0);
    this
}

// Typed from 00d02220
pub fn compare_indirect_keys(e: &mut Engine, out: u32, a: u32, b: u32) -> u32 {
    let a_block = e.mem.u32(a + 0x48);
    let a_object = e.mem.u32(a_block);
    let b_block = e.mem.u32(b + 0x48);
    let b_object = e.mem.u32(b_block);
    let less = e.mem.u32(a_object + 0xd4) < e.mem.u32(b_object + 0xd4);
    e.mem.set_u8(out, u8::from(less));
    out
}

// Typed from 00d04440
pub fn read_job_data(e: &mut Engine, this: Ptr) -> u32 {
    let data = e.mem.u32(this.addr() + 0x18);
    e.mem.u32(data.wrapping_add(0x18))
}

// Typed from 00d044c0
pub fn set_job_handlers(e: &mut Engine, this: Ptr, job_type: u32, a: u32, b: u32, c: u32, d: u32) {
    let entry = job_type
        .wrapping_add(0xf)
        .wrapping_shl(4)
        .wrapping_add(this.addr());
    e.mem.set_u32(entry, a);
    e.mem.set_u32(entry.wrapping_add(4), b);
    e.mem.set_u32(entry.wrapping_add(8), c);
    e.mem.set_u32(entry.wrapping_add(12), d);
}

// Typed from 00d07100
pub fn hkp_simulation_island_add_callback_request(
    e: &mut Engine,
    _this: Ptr,
    constraint: Ptr,
    request: u8,
) {
    let internal = e.mem.u32(constraint.addr() + 0x30);
    let old = e.mem.u8(internal + 0x12);
    e.mem.set_u8(internal + 0x12, old | request);
}

// Typed from 00d081f0
pub fn compare_object_keys(e: &mut Engine, a: u32, b: u32) -> u32 {
    let a_object = e.mem.u32(a + 4);
    let b_object = e.mem.u32(b + 4);
    u32::from(e.mem.u32(a_object + 0x14) < e.mem.u32(b_object + 0x14))
}

// Typed from 00d08390
pub fn set_batch_size(e: &mut Engine, this: Ptr, count: u32) -> u32 {
    e.mem.set_u32(this.addr() + 0x38, count);
    count << 5
}

// Typed from 00d083a0
pub fn assign_batch_buffer(e: &mut Engine, this: Ptr, data: u32) {
    let base = this.addr();
    let count = e.mem.u32(base + 0x38);
    e.mem.set_u32(base + 0x30, data);
    e.mem.set_u32(base + 0x34, (count << 4).wrapping_add(data));
}

// Typed from 00d0a1e0
pub fn read_job_flag(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr() + 0x68)
}

// Typed from 00d0a1f0
pub fn write_job_flag(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr() + 0x68, value);
}

// Typed from 00d0a290
pub fn mark_job_ready(e: &mut Engine, this: Ptr, _unused_1: u32) {
    e.mem.set_u8(this.addr() + 0xc, 1);
}

// Typed from 00d0a2b0
pub fn propagate_job_flag(e: &mut Engine, this: Ptr, other: Ptr) {
    if e.mem.u32(other.addr() + 0x10) != 0 {
        e.mem.set_u8(this.addr() + 8, 1);
    }
}

// Typed from 00d0ad80
pub fn is_enabled(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u8(this.addr() + 0x20) == 0
}

// Typed from 00d0ad90
pub fn set_disabled(e: &mut Engine, this: Ptr, flag: u8) {
    e.mem.set_u8(this.addr() + 0x20, u8::from(flag == 0));
}

// Typed from 00d0b5d0
pub fn compare_keys(e: &mut Engine, a: u32, b: u32) -> u32 {
    u32::from(e.mem.u32(a + 0xd4) < e.mem.u32(b + 0xd4))
}

// Typed from 00d0bc60
pub fn compare_shape_keys(e: &mut Engine, out: Ptr, first: Ptr, second: Ptr) -> u32 {
    let first_key = e.mem.u32(first.addr().wrapping_add(0xd4));
    let second_key = e.mem.u32(second.addr().wrapping_add(0xd4));
    e.mem.set_u8(out.addr(), u8::from(first_key < second_key));
    out.addr()
}

// Typed from 00d107b0
pub fn initialize_reference(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u16(this.addr() + 6, 1);
    e.mem.set_u32(this.addr() + 8, 0);
    e.mem.set_u32(this.addr(), 0x010c_d54c);
    this
}

// Typed from 00d19d70
pub fn larger_halfword(_e: &mut Engine, first: u16, second: u16) -> u16 {
    if first > second {
        first
    } else {
        second
    }
}

// Typed from 00d1bb40
pub fn indexed_data_address(e: &mut Engine, this: Ptr, index: u16) -> Ptr {
    let base = e.mem.u32(this.addr());
    Ptr::new(base.wrapping_add(u32::from(index) * 0x30))
}

// Typed from 00d21a50
pub fn hkp_constraint_data_get_solver_results(_e: &mut Engine, _this: Ptr, runtime: Ptr) -> Ptr {
    runtime
}

// Typed from 00d2b5b0
pub fn hk_default_error_section_end(e: &mut Engine, this: Ptr) {
    let size = e.mem.u32(this.addr() + 0x18);
    e.mem.set_u32(this.addr() + 0x18, size.wrapping_sub(1));
}

// Typed from 00d2bb10
pub fn hk_buffered_stream_reader_mark_supported(e: &mut Engine, this: Ptr, out: u32) -> u32 {
    let supported = e.mem.u32(this.addr() + 0x18) != 0;
    e.mem.set_u8(out, u8::from(supported));
    out
}

// Typed from 00d2bb20
pub fn hk_buffered_stream_reader_set_mark(e: &mut Engine, this: Ptr, limit: u32) -> bool {
    let t = this.addr();
    let position = e.mem.u32(t + 0x10);
    e.mem.set_u32(t + 0x1c, position);
    e.mem.set_u32(t + 0x20, limit);
    limit as i32 > e.mem.u32(t + 0x18) as i32
}

// Typed from 00d2bb40
pub fn hk_buffered_stream_reader_rewind_to_mark(e: &mut Engine, this: Ptr) -> u32 {
    let t = this.addr();
    let mark = e.mem.u32(t + 0x1c);
    if (mark as i32) < 0 {
        return 1;
    }
    e.mem.set_u32(t + 0x10, mark);
    0
}

// Typed from 00d2bd00
pub fn hk_stdio_stream_reader_is_ok(e: &mut Engine, this: Ptr, out: u32) -> u32 {
    let ok = e.mem.u8(this.addr() + 0x10);
    e.mem.set_u8(out, ok);
    out
}

// Typed from 00d2bd10
pub fn hk_stdio_stream_reader_mark_supported(e: &mut Engine, _this: Ptr, out: u32) -> u32 {
    e.mem.set_u8(out, 1);
    out
}

// Typed from 00d2bd20
pub fn hk_stdio_stream_reader_seek_tell_supported(e: &mut Engine, _this: Ptr, out: u32) -> u32 {
    e.mem.set_u8(out, 1);
    out
}

// Typed from 00d2d380
pub fn hk_cpu_job_thread_pool_cinfo_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let info = this.addr();
    e.mem.set_u32(info, 1);
    e.mem.set_u32(info + 4, 0x003d_0900);
    e.mem.set_u32(info + 0xc, 0);
    e.mem.set_u32(info + 0x10, 0);
    e.mem.set_u32(info + 0x14, 0);
    e.mem.set_u32(info + 0x18, 0x8000_0000);
    e.mem.set_u32(info + 0x1c, 0x010c_e7b0);
    e.mem.set_u32(info + 8, 0);
    this
}

// Typed from 00d32ac0
pub fn get_agent_1n_track(_e: &mut Engine, _unused_0: u32, entry: u32) -> u32 {
    entry.wrapping_add(0x10)
}

// Typed from 00d32ad0
pub fn get_agent_1n_track_ov2(_e: &mut Engine, _unused_0: u32, entry: u32) -> u32 {
    entry.wrapping_add(0x10)
}

// Typed from 00d464f0
pub fn hk_get_shape_type_name(_e: &mut Engine, shape_type: u32) -> u32 {
    match shape_type {
        0xffff_ffff => 0x010c_f70c,
        0 => 0x010c_f71c,
        1 => 0x010c_f6a8,
        2 => 0x010c_f65c,
        3 => 0x010c_f694,
        4 => 0x010c_f684,
        5 => 0x010c_f670,
        6 => 0x010c_f640,
        7 => 0x010c_f6cc,
        8 => 0x010c_f6b8,
        9 => 0x010c_f600,
        10 => 0x010c_f53c,
        11 => 0x010c_f50c,
        12 => 0x010c_f4f0,
        13 => 0x010c_f57c,
        14 => 0x010c_f4d8,
        15 => 0x010c_f528,
        16 => 0x010c_f6e0,
        17 => 0x010c_f4ac,
        18 => 0x010c_f6fc,
        19 => 0x010c_f4c0,
        20 => 0x010c_f628,
        21 => 0x010c_f610,
        22 => 0x010c_f5e8,
        23 => 0x010c_f5c8,
        24 => 0x010c_f5b4,
        25 => 0x010c_f59c,
        26 => 0x010c_f568,
        27 => 0x010c_f55c,
        28 => 0x010c_f54c,
        29 => 0x010c_f490,
        30 => 0x010c_f480,
        31 => 0x010c_f470,
        32 => 0x010c_f460,
        _ => 0,
    }
}

// Typed from 00d46c80
pub fn memory_track_stream_reader_skip(e: &mut Engine, this: Ptr, count: u32) -> u32 {
    let at = this.addr() + 0xc;
    e.mem.set_u32(at, e.mem.u32(at).wrapping_add(count));
    count
}

// Typed from 00d46ca0
pub fn memory_track_stream_reader_is_ok(e: &mut Engine, this: Ptr, result: u32) -> u32 {
    let r = this.addr();
    let track = e.mem.u32(r + 8);
    let end = e
        .mem
        .u32(track + 0xc)
        .wrapping_sub(1)
        .wrapping_mul(e.mem.u32(track))
        .wrapping_add(e.mem.u32(track + 4));
    let ok = (e.mem.u32(r + 0xc) as i32) <= (end as i32);
    e.mem.set_u8(result, u8::from(ok));
    result
}

// Typed from 00d48350
pub fn finish_registry_object(e: &mut Engine, object: Ptr, _unused_1: u32) {
    if object.addr() != 0 {
        e.mem.set_u32(object.addr(), 0x010c_f9a4);
    }
}

// Typed from 00d495a0
pub fn initialize_loaded_object(e: &mut Engine, object: Ptr, extra: u32) -> u32 {
    let base = object.addr();
    if base == 0 {
        return 0;
    }
    e.mem.set_u32(base, 0x0103_05a8);
    if extra != 0 {
        e.mem.set_u32(base.wrapping_add(0xc), 0);
    }
    e.mem.set_u32(base.wrapping_add(0xc), 0x19);
    e.mem.set_u32(base, 0x010c_e31c);
    if extra != 0 {
        e.mem.set_u32(base.wrapping_add(0xc), 0xd);
    }
    e.mem.set_u32(base, 0x010c_fb34);
    if extra != 0 {
        e.mem.set_u8(base.wrapping_add(0x1d), 0);
    }
    base
}

// Typed from 00d49600
pub fn get_height_at_impl(e: &mut Engine, this: Ptr, x: u32, z: u32) -> f32 {
    let object = this.addr();
    let rows = e.mem.u32(object + 0x68);
    let samples = e.mem.u32(object + 0x60);
    let columns = e.mem.u32(object + 0x10);
    let index = rows.wrapping_sub(z).wrapping_mul(columns).wrapping_add(x);
    let entry = index.wrapping_add(index.wrapping_mul(2));
    let at = samples.wrapping_add(entry.wrapping_mul(4)).wrapping_add(8);
    let sum = f64::from(e.mem.f32(at)) + f64::from(e.mem.f32(object + 0x6c));
    crate::native::to_float(sum)
}

// Typed from 00d496b0
pub fn hkp_storage_sampled_height_field_shape_calc_size_for_spu(
    _e: &mut Engine,
    _this: u32,
    _unused: u32,
    buffer_size: u32,
) -> u32 {
    if buffer_size as i32 >= 0x80 {
        0x80
    } else {
        0xffff_ffff
    }
}

// Typed from 00d49c20
pub fn count_primitive_indices(_e: &mut Engine, count: u32, units: u32) -> u32 {
    match units.wrapping_sub(1) {
        0 => count.wrapping_add(2),
        1 => count.wrapping_mul(2).wrapping_add(1),
        _ => count.wrapping_mul(4),
    }
}

// Typed from 00d4e580
pub fn hkp_wheel_constraint_data_get_runtime_info(e: &mut Engine, _this: Ptr, want: u8, info: u32) {
    if want != 0 {
        e.mem.set_u32(info + 4, 6);
        e.mem.set_u32(info, 0x30);
    } else {
        e.mem.set_u32(info + 4, 0);
        e.mem.set_u32(info, 0);
    }
}

// Typed from 00d4f090
pub fn hkp_stiff_spring_constraint_data_get_runtime_info(
    e: &mut Engine,
    _this: Ptr,
    flag: u8,
    info: Ptr,
) {
    let (size, count) = if flag != 0 { (8, 1) } else { (0, 0) };
    e.mem.set_u32(info.addr() + 4, count);
    e.mem.set_u32(info.addr(), size);
}

// Typed from 00d4f0c0
pub fn hkp_stiff_spring_constraint_data_is_valid(e: &mut Engine, this: Ptr, valid: Ptr) -> u32 {
    let positive = 0.0 < e.mem.f32(this.addr() + 0x44);
    e.mem.set_u8(valid.addr(), u8::from(positive));
    valid.addr()
}

// Typed from 00d4f8a0
pub fn prismatic_get_runtime_info(e: &mut Engine, _this: Ptr, _unused_0: u32, info: Ptr) {
    e.mem.set_u32(info.addr() + 4, 8);
    e.mem.set_u32(info.addr(), 0x48);
}

// Typed from 00d503a0
pub fn get_runtime_info(e: &mut Engine, this: Ptr, _unused: u32, info: Ptr) {
    let rows = e.mem.u32(this.addr() + 0x20);
    e.mem.set_u32(info.addr() + 4, rows);
    e.mem.set_u32(info.addr(), rows.wrapping_mul(8));
}

// Typed from 00d504f0
pub fn get_scheme(_e: &mut Engine, this: Ptr) -> Ptr {
    Ptr::new(this.addr() + 0x18)
}

// Typed from 00d52f30
pub fn hkp_hinge_limits_data_get_runtime_info(
    e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    info: Ptr,
) {
    e.mem.set_u32(info.addr() + 4, 3);
    e.mem.set_u32(info.addr(), 0x1c);
}

// Typed from 00d53ca0
pub fn hkp_ball_socket_chain_data_get_constraint_info(e: &mut Engine, this: Ptr, info: Ptr) {
    let (this, info) = (this.addr(), info.addr());
    e.mem.set_u32(info + 0x10, this + 0xc);
    e.mem.set_u32(info + 8, 0);
    e.mem.set_u32(info + 0xc, 0);
    e.mem.set_u32(info, 0);
    e.mem.set_u32(info + 4, 0x10);
    e.mem.set_u32(info + 0x14, 0xc);
    let count = e.mem.u32(this + 0x1c);
    let triple = count.wrapping_add(count.wrapping_mul(2));
    let size = (count.wrapping_mul(0x134).wrapping_add(0x33) & 0xffff_fff0).wrapping_add(0x10);
    e.mem.set_u32(info + 4, size);
    e.mem.set_u32(info + 8, triple);
    e.mem.set_u32(info + 0xc, triple);
}

// Typed from 00d53cf0
pub fn hkp_ball_socket_chain_data_get_runtime_info(e: &mut Engine, this: Ptr, flag: u8, info: Ptr) {
    let info = info.addr();
    if flag != 0 {
        let count = e.mem.u32(this.addr() + 0x1c);
        let triple = count.wrapping_add(count.wrapping_mul(2));
        e.mem.set_u32(info + 4, triple);
        e.mem.set_u32(info, triple.wrapping_mul(8));
    } else {
        e.mem.set_u32(info + 4, 0);
        e.mem.set_u32(info, 0);
    }
}

// Typed from 00d541f0
pub fn hkp_ball_and_socket_constraint_data_set_body_to_notify(
    e: &mut Engine,
    this: Ptr,
    body: u32,
) {
    let bit = 1u32 << (body & 0x1f);
    e.mem.set_u8(this.addr() + 0x42, bit.to_le_bytes()[0]);
}

// Typed from 00d54200
pub fn hkp_ball_and_socket_constraint_data_get_notified_body_index(
    e: &mut Engine,
    this: Ptr,
) -> u32 {
    u32::from(e.mem.u8(this.addr() + 0x42)) >> 1
}

// Typed from 00d54270
pub fn hkp_ball_and_socket_constraint_data_is_valid(e: &mut Engine, _this: Ptr, valid: Ptr) -> Ptr {
    e.mem.set_u8(valid.addr(), 1);
    valid
}

// Typed from 00d5e0c0
pub fn read_shape_flag(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr() + 0x40)
}

// Typed from 00d5e2e0
pub fn next_shape_key(e: &mut Engine, this: Ptr, key: i32) -> i32 {
    let next = key.wrapping_add(1);
    if next < e.mem.i32(this.addr() + 0x34) {
        next
    } else {
        -1
    }
}

// Typed from 00d5e2f0
pub fn read_shape_index(e: &mut Engine, this: Ptr, index: u32, _unused_2: u32) -> u32 {
    let data = e.mem.u32(this.addr() + 0x30);
    e.mem.u32(data.wrapping_add(index.wrapping_mul(4)))
}

// Typed from 00d5e8a0
pub fn hk_solver_allocator_can_alloc_single_block(e: &mut Engine, this: Ptr, size: i32) -> bool {
    let base = this.addr();
    let capacity = e.mem.i32(base + 8).wrapping_sub(e.mem.i32(base + 4));
    size <= capacity
}

// Typed from 00d5e8c0
pub fn hk_solver_allocator_get_memory_statistics(e: &mut Engine, this: Ptr, statistics: u32) {
    let base = this.addr();
    let size = e.mem.u32(base + 8).wrapping_sub(e.mem.u32(base + 4));
    e.mem.set_u32(statistics, size);
    let free = e.mem.u32(base + 8).wrapping_sub(e.mem.u32(base + 0xc));
    e.mem.set_u32(statistics + 0xc, free);
    let used = e.mem.u32(base + 0xc).wrapping_sub(e.mem.u32(base + 4));
    e.mem.set_u32(statistics + 4, used);
    let peak = e.mem.u32(base + 0x14);
    e.mem.set_u32(statistics + 8, peak);
}

// Typed from 00d5e8f0
pub fn hk_solver_allocator_reset_peak_memory_statistics(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let used = e.mem.u32(base + 0xc).wrapping_sub(e.mem.u32(base + 4));
    e.mem.set_u32(base + 0x14, used);
}

// Typed from 00d5fc40
pub fn hk_free_list_allocator_can_alloc_total(e: &mut Engine, this: Ptr, size: u32) -> bool {
    let base = this.addr();
    let in_use = e.mem.u32(base + 0xe8).wrapping_sub(e.mem.u32(base + 0x1c));
    let mut peak = e.mem.u32(base + 0x20);
    if in_use > peak {
        peak = in_use;
    }
    e.mem.set_u32(base + 0x20, peak);
    in_use < e.mem.u32(base + 0xa94).wrapping_sub(size)
}

// Typed from 00d60500
pub fn initialize_pair(e: &mut Engine, this: Ptr, first: u32, second: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base + 0x10, first);
    e.mem.set_u32(base, 0x010d_14c8);
    e.mem.set_u32(base + 8, 0);
    e.mem.set_u32(base + 0xc, 0);
    e.mem
        .set_u32(base + 4, if second == 0 { 0x2_0000 } else { second });
    this
}

// Typed from 00d60530
pub fn clear_result(
    e: &mut Engine,
    _this: Ptr,
    out: Ptr,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) {
    e.mem.set_u8(out.addr(), 0);
}

// Typed from 00d60b90
pub fn hkp_world_viewer_base_get_consumable_commands(
    e: &mut Engine,
    _this: Ptr,
    first: u32,
    second: u32,
) {
    e.mem.set_u32(first, 0);
    e.mem.set_u32(second, 0);
}

// Typed from 00d66bd0
pub fn set_type_descriptor(e: &mut Engine, _this: Ptr, first: Ptr, second: Ptr) {
    e.mem.set_u32(first.addr(), 0x011b_5ff0);
    e.mem.set_u32(second.addr(), 3);
}

// Typed from 00d69180
pub fn read_registry_slot(e: &mut Engine) -> u32 {
    e.mem.u32(0x0126_9010)
}

// Typed from 00d72090
pub fn hk_simple_contact_constraint_data_add_a_little_surface_viscosity(e: &mut Engine, data: Ptr) {
    let base = data.addr();
    e.mem.set_f32(base + 0xc, 0.0);
    e.mem.set_f32(base + 0x14, 0.0);
    e.mem.set_f32(base + 0x1c, 0.0);
}

// Typed from 00d733e0
pub fn clear_pair(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), 0);
    e.mem.set_u32(this.addr().wrapping_add(4), 0);
    e.mem.set_u8(this.addr().wrapping_add(8), 1);
    this
}

// Typed from 00d84780
pub fn point_to_plane_get_runtime_info(e: &mut Engine, _this: Ptr, flag: u8, info: Ptr) {
    let (size, count) = if flag != 0 { (8, 1) } else { (0, 0) };
    e.mem.set_u32(info.addr() + 4, count);
    e.mem.set_u32(info.addr(), size);
}

// Typed from 00d88310
pub fn buffer_has_room(e: &mut Engine, out: Ptr, buffer: Ptr, _unused_1: u32, count: u32) -> Ptr {
    let at = buffer.addr();
    let used = e.mem.u32(at + 0x14);
    let free = e.mem.u32(at + 0x10).wrapping_sub(used);
    let count = if used == e.mem.u32(at + 0xc) {
        count.wrapping_add(1)
    } else {
        count
    };
    let room = free.wrapping_add(0xffff_fff0) as i32;
    let needed = count.wrapping_shl(7) as i32;
    e.mem.set_u8(out.addr(), u8::from(needed <= room));
    out
}

// Typed from 00d927d0
pub fn hkp_simple_contact_constraint_data_get_runtime_info(
    e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    info: Ptr,
) -> Ptr {
    e.mem.set_u32(info.addr(), 0);
    e.mem.set_u32(info.addr() + 4, 0);
    info
}

// Typed from 00d92800
pub fn hkp_simple_contact_constraint_data_is_valid(e: &mut Engine, _this: Ptr, valid: Ptr) -> Ptr {
    e.mem.set_u8(valid.addr(), 1);
    valid
}

// Typed from 00d93330
pub fn hkp_deferred_constraint_owner_add_constraint_to_critical_locked_island(
    e: &mut Engine,
    this: Ptr,
    constraint: u32,
) {
    let me = this.addr();
    let count = e.mem.u32(me + 0x18).wrapping_add(1);
    e.mem.set_u32(me + 0x18, count);
    e.mem.set_u32(me + 0x1c, constraint);
}

// Typed from 00d93340
pub fn hkp_deferred_constraint_owner_remove_constraint_from_critical_locked_island(
    e: &mut Engine,
    this: Ptr,
    constraint: u32,
) {
    let me = this.addr();
    let count = e.mem.u32(me + 0x18).wrapping_sub(1);
    e.mem.set_u32(me + 0x18, count);
    e.mem.set_u32(me + 0x1c, constraint);
}

// Typed from 00d93350
pub fn hkp_deferred_constraint_owner_add_callback_request(
    e: &mut Engine,
    this: Ptr,
    constraint: Ptr,
    request: u32,
) {
    let target = e.mem.u32(constraint.addr() + 0x30);
    if target != 0 {
        let byte = e.mem.u8(target + 0x12) | request.to_le_bytes()[0];
        e.mem.set_u8(target + 0x12, byte);
    } else {
        let mask = e.mem.u32(this.addr() + 0x20) | request;
        e.mem.set_u32(this.addr() + 0x20, mask);
    }
}

// Typed from 00d9a4c0
pub fn triangle_record_address(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    index
        .wrapping_mul(3)
        .wrapping_shl(4)
        .wrapping_add(e.mem.u32(this.addr()))
}

// Typed from 00d9a4d0
pub fn packed_record_address(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let element = (index & 0xffff).wrapping_mul(5).wrapping_mul(4);
    e.mem.u32(this.addr()).wrapping_add(element)
}

// Typed from 00d9e000
pub fn hkp_collidable_mediator_get_num_primitives(e: &mut Engine, this: Ptr) -> u32 {
    let list = e.mem.u32(this.addr() + 8);
    e.mem.u32(list + 4)
}

// Typed from 00d9e010
pub fn hkp_collidable_mediator_get_primitive_id(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let list = e.mem.u32(this.addr() + 8);
    let data = e.mem.u32(list);
    e.mem.u32(data.wrapping_add(index.wrapping_mul(4)))
}

// Typed from 00d9e2b0
pub fn equal_triplet(e: &mut Engine, this: Ptr, out: u32, other: u32) -> u32 {
    let this = this.addr();
    let equal = (0..3u32).all(|word| e.mem.u32(other + 4 * word) == e.mem.u32(this + 4 * word));
    e.mem.set_u8(out, u8::from(equal));
    out
}

// Typed from 00d9f6d0
pub fn finish_loaded_shape(e: &mut Engine, object: u32, _unused_1: u32) {
    if object != 0 {
        e.mem.set_u32(object, 0x010c_c4f4);
    }
}

// Typed from 00d9fca0
pub fn hkp_collision_agent_invalidate_tim(e: &mut Engine, _unused_this: Ptr, _unused_1: u32) {
    let _ = e;
}

// Typed from 00d9fcb0
pub fn hkp_collision_agent_warp_time(
    e: &mut Engine,
    _unused_this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
) {
    let _ = e;
}

// Typed from 00d9fcc0
pub fn hkp_collision_agent_remove_point(e: &mut Engine, _unused_this: Ptr, _unused_1: u32) {
    let _ = e;
}

// Typed from 00d9fcd0
pub fn hkp_collision_agent_commit_potential(e: &mut Engine, _unused_this: Ptr, _unused_1: u32) {
    let _ = e;
}

// Typed from 00d9fce0
pub fn hkp_collision_agent_create_zombie(e: &mut Engine, _unused_this: Ptr, _unused_1: u32) {
    let _ = e;
}

// Typed from 00da0680
pub fn finish_loaded_record(e: &mut Engine, object: Ptr, flag: u32) {
    if object.is_null() {
        return;
    }
    let me = object.addr();
    if flag != 0 {
        e.mem.set_u16(me.wrapping_add(0x42), 0);
        e.mem.set_u16(me.wrapping_add(0x40), 0);
        let member = me.wrapping_add(0x14);
        let distance = (me.to_le_bytes()[0]).wrapping_sub(member.to_le_bytes()[0]);
        e.mem.set_u32(me.wrapping_add(0x44), 0);
        e.mem.set_u32(me.wrapping_add(0x48), 0);
        e.mem.set_u32(me.wrapping_add(0x20), 1);
        e.mem.set_u32(me.wrapping_add(0x30), 0);
        e.mem.set_u8(member.wrapping_add(5), distance);
    }
    e.mem.set_u32(me.wrapping_add(0x50), 0);
    e.mem.set_u32(me.wrapping_add(0x54), 0);
    e.mem.set_u32(me.wrapping_add(0x58), 0x8000_0000);
}

// Typed from 00da0850
pub fn hk_simple_localframe_set_parent_frame(e: &mut Engine, this: Ptr, frame: u32) {
    e.mem.set_u32(this.addr() + 0x5c, frame);
}

// Typed from 00da0890
pub fn hk_simple_localframe_get_name(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0x64) & 0xffff_fffe
}

// Typed from 00da08e0
pub fn hkp_keyframed_rigid_motion_finish_loaded_object(e: &mut Engine, object: Ptr, flag: u32) {
    if object.is_null() {
        return;
    }
    let base = object.addr();
    e.mem.set_u32(base, 0x010c_59f4);
    if flag != 0 {
        // FLD1; FSTP: the float 1.0 (exact), then its bits shifted right 16, arithmetic.

        e.mem.set_u16(base + 0x11e, 0x3f80);
    }
    e.mem.set_u32(base, 0x010c_6bec);
}

// Typed from 00da0920
pub fn hkp_max_size_motion_finish_loaded_object(e: &mut Engine, object: Ptr, flag: u32) {
    if object.is_null() {
        return;
    }
    let base = object.addr();
    e.mem.set_u32(base, 0x010c_59f4);
    if flag != 0 {
        // FLD1; FSTP: the float 1.0 (exact), then its bits shifted right 16, arithmetic.

        e.mem.set_u16(base + 0x11e, 0x3f80);
    }
    e.mem.set_u32(base, 0x010c_6c64);
}

// Typed from 00da0b10
pub fn hkp_single_shape_container_finish_loaded_object(
    e: &mut Engine,
    object: Ptr,
    _unused_1: u32,
) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010c_6fd0);
    }
}

// Typed from 00dafc80
pub fn hkp_flag_cd_body_pair_collector_add_cd_body_pair(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
) {
    e.mem.set_u8(this.addr() + 4, 1);
}

// Typed from 00db7ab0
pub fn initialize_patch(e: &mut Engine, this: Ptr, first: u32, second: u32, third: u32) -> Ptr {
    e.mem.set_u16(this.addr() + 6, 1);
    e.mem.set_u32(this.addr() + 0xc, first);
    e.mem.set_u32(this.addr(), 0x010d_6014);
    e.mem.set_u32(this.addr() + 0x10, second);
    e.mem.set_u32(this.addr() + 0x14, 1);
    e.mem.set_u32(this.addr() + 8, third);
    this
}

// Typed from 00db7cf0
pub fn read_patch_entry(e: &mut Engine, this: u32, index: u32, _unused_1: u32) -> u32 {
    let array = e.mem.u32(this + 0x10);
    e.mem.u32(array.wrapping_add(index.wrapping_mul(4)))
}

// Typed from 00dbba10
pub fn zero_real(_e: &mut Engine, _this: Ptr, _unused_1: u32) -> f32 {
    0.0
}

// Typed from 00dbba20
pub fn hk_data_array_impl_as_half(e: &mut Engine, _this: Ptr, out: Ptr, _unused_2: u32) -> Ptr {
    e.mem.set_u16(out.addr(), 0);
    out
}

// Typed from 00dca2d0
pub fn int_array_implementation_set_int64(
    e: &mut Engine,
    this: u32,
    index: i32,
    low: u32,
    high: u32,
) {
    let data = e.mem.u32(this + 0xc);
    let element = data.wrapping_add((index as u32).wrapping_mul(8));
    e.mem.set_u32(element, low);
    e.mem.set_u32(element + 4, high);
}

// Typed from 00dcd4d0
pub fn hkp_save_contact_points_util_get_serialized_agent_type(
    _e: &mut Engine,
    process: u32,
) -> u32 {
    match process {
        0x00d3_fe90 => 1,
        0x00d3_9390 => 2,
        0x00d4_1a30 => 3,
        0x00d4_0d80 => 4,
        0x00d3_2cd0 => 5,
        0x00da_6eb0 => 6,
        0x00d2_d890 => 7,
        0x00d3_5770 => 8,
        0x00d3_65d0 => 9,
        _ => 0,
    }
}

// Typed from 00dd13e0
pub fn indexed_record_offset(_e: &mut Engine, base: u32, index: u32) -> u32 {
    index
        .wrapping_mul(9)
        .wrapping_shl(4)
        .wrapping_add(base)
        .wrapping_add(0x20)
}

// Typed from 00dd51f0
pub fn hkp_mopp_shape_mediator_get_primitive_properties(
    e: &mut Engine,
    _unused_0: Ptr,
    primitive: Ptr,
    properties: Ptr,
) -> u32 {
    let value = e.mem.u32(primitive.addr() + 4);
    e.mem.set_u32(properties.addr(), value);
    1
}

// Typed from 00dd55d0
pub fn hkp_mopp_cached_shape_mediator_get_primitive_properties(
    e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    properties: Ptr,
) -> u32 {
    e.mem.set_u32(properties.addr(), 0);
    1
}

// Typed from 00ddcdd0
pub fn set_packed_field(_e: &mut Engine, word: u32, index: u32, value: u32) -> u32 {
    let shift = index.wrapping_mul(5) & 0x1f;
    (!(0x1fu32 << shift) & word) | (value << shift)
}

// Typed from 00ddcdf0
pub fn read_packed_field(_e: &mut Engine, word: u32, index: u32) -> u32 {
    let shift = (i32::from(index.to_le_bytes()[0] as i8) * 5) as u32 & 0x1f;
    (u32::from(u16::from_le_bytes([
        word.to_le_bytes()[0],
        word.to_le_bytes()[1],
    ])) >> shift)
        & 0x1f
}

// Typed from 00ddfb70
pub fn hkp_shape_display_builder_environment_constructor(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), 8);
    e.mem.set_u32(this.addr() + 4, 8);
    this
}

// Typed from 00ddfb80
pub fn hkp_shape_display_builder_constructor(e: &mut Engine, this: Ptr, environment: Ptr) -> Ptr {
    let at = this.addr();
    e.mem.set_u16(at + 6, 1);
    e.mem.set_u32(at, 0x010d_8094);
    let first = e.mem.u32(environment.addr());
    e.mem.set_u32(at + 8, first);
    let second = e.mem.u32(environment.addr() + 4);
    e.mem.set_u32(at + 0xc, second);
    e.mem.set_u32(at + 0x10, 0);
    this
}

// Typed from 00de4910
pub fn read_first_level(e: &mut Engine, this: Ptr) -> i32 {
    e.mem.i32(this.addr().wrapping_add(0x9c))
}

// Typed from 00de4de0
pub fn first_vector(_e: &mut Engine, this: Ptr) -> Ptr {
    Ptr::new(this.addr().wrapping_add(0x60))
}

// Typed from 00de4df0
pub fn second_vector(_e: &mut Engine, this: Ptr) -> Ptr {
    Ptr::new(this.addr().wrapping_add(0x70))
}

// Typed from 00de4e00
pub fn third_vector(_e: &mut Engine, this: Ptr) -> Ptr {
    Ptr::new(this.addr().wrapping_add(0x80))
}

// Typed from 00de4e10
pub fn fourth_vector(_e: &mut Engine, this: Ptr) -> Ptr {
    Ptr::new(this.addr().wrapping_add(0x90))
}

// Typed from 00de5360
pub fn read_second_level(e: &mut Engine, this: Ptr) -> i32 {
    e.mem.i32(this.addr().wrapping_add(0x80))
}

// Typed from 00dee720
pub fn point_to_path_get_runtime_info(e: &mut Engine, _this: Ptr, _unused_1: u32, info: u32) {
    e.mem.set_u32(info + 4, 7);
    e.mem.set_u32(info, 0x3c);
}

// Typed from 00dee7f0
pub fn point_to_path_get_constraint_info(e: &mut Engine, this: Ptr, info: u32) {
    e.mem.set_u32(info + 0x10, this.addr() + 0xc);
    e.mem.set_u32(info + 0x14, 0xc);
    e.mem.set_u32(info, 0);
    e.mem.set_u32(info + 4, 0x180);
    e.mem.set_u32(info + 8, 7);
    e.mem.set_u32(info + 0xc, 8);
}

// Typed from 00deef60
pub fn pulley_get_runtime_info(e: &mut Engine, _this: Ptr, flag: u8, info: Ptr) {
    let (size, count) = if flag != 0 { (8, 1) } else { (0, 0) };
    e.mem.set_u32(info.addr() + 4, count);
    e.mem.set_u32(info.addr(), size);
}

// Typed from 00df3110
pub fn hk_kd_tree_builder_sparse_writer_hk_kd_tree_builder_sparse_writer(
    e: &mut Engine,
    this: Ptr,
) -> Ptr {
    e.mem.set_u32(this.addr() + 0x100, 0);
    this
}

// Typed from 00df64d0
pub fn finish_loaded_array(e: &mut Engine, object: Ptr, finishing: u32) {
    let base = object.addr();
    if base == 0 || finishing == 0 {
        return;
    }
    e.mem.set_u16(base + 0x20, 0);
    e.mem.set_u16(base + 0x22, 0);
    e.mem.set_u32(base + 0x24, 0);
    e.mem.set_u32(base + 0x28, 0);
    e.mem.set_u32(base, 1);
    e.mem.set_u32(base + 0x10, 0);
}

// Typed from 00df6500
pub fn finish_loaded_storage(e: &mut Engine, object: Ptr, finishing: u32) {
    let base = object.addr();
    if base == 0 || finishing == 0 {
        return;
    }
    e.mem.set_u32(base + 0x44, 0);
    e.mem.set_u32(base + 0x48, 0);
    e.mem.set_u32(base + 0x30, 0);
    e.mem.set_u16(base + 0x40, 0);
    e.mem.set_u16(base + 0x42, 0);
    e.mem.set_u32(base + 0x20, 1);
    let inner = base.wrapping_add(0x14);
    e.mem.set_u8(
        inner + 5,
        (base.to_le_bytes()[0]).wrapping_sub(inner.to_le_bytes()[0]),
    );
}

// Typed from 00df6690
pub fn hk_simple_localframe_get_child_frame(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    let children = e.mem.u32(this.addr() + 0x50);
    e.mem
        .u32(children.wrapping_add((index as u32).wrapping_mul(4)))
}

// Typed from 00df6a40
pub fn has_inner_items(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let inner = e.mem.u32(this.addr().wrapping_add(8));
    let count = e.mem.i32(inner.wrapping_add(0x14));
    e.mem.set_u8(out.addr(), u8::from(count > 0));
    out
}

// Typed from 00df7210
pub fn has_nested_items(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let inner = e.mem.u32(this.addr() + 0x10);
    let count = e.mem.i32(inner + 0x14);
    e.mem.set_u8(out.addr(), u8::from(count > 0));
    out
}

// Typed from 00df8910
pub fn copy_flag(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let value = e.mem.u8(this.addr() + 0x14);
    e.mem.set_u8(out.addr(), value);
    out
}

// Typed from 00e01140
pub fn hkp_compressed_sampled_height_field_shape_get_triangle_flip_impl(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
) -> Ptr {
    let flip = e.mem.u8(this.addr() + 0x6c);
    e.mem.set_u8(out.addr(), flip);
    out
}

// Typed from 00e01150
pub fn hkp_compressed_sampled_height_field_shape_get_height_at_impl(
    e: &mut Engine,
    this: Ptr,
    x: i32,
    z: i32,
) -> f32 {
    let base = this.addr();
    let width = e.mem.u32(base + 0x10) as i32;
    let index = width.wrapping_mul(z).wrapping_add(x) as u32;
    let data = e.mem.u32(base + 0x60);
    let sample = e.mem.u16(data.wrapping_add(index.wrapping_mul(2)));
    let scale = e.mem.f32(base + 0x74);
    let offset = e.mem.f32(base + 0x70);
    crate::native::to_float((f64::from(sample) * f64::from(scale)) + f64::from(offset))
}

// Typed from 00e01500
pub fn hk_memory_mesh_shape_get_name(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0x2c) & 0xffff_fffe
}

// Typed from 00e032d0
pub fn are_members_compatible(e: &mut Engine, _unused_0: Ptr, first: Ptr, second: Ptr) -> u32 {
    let ty = e.mem.u8(first.addr() + 0xc);
    let same_type = ty == e.mem.u8(second.addr() + 0xc);
    let same_subtype = e.mem.u8(first.addr() + 0xd) == e.mem.u8(second.addr() + 0xd);
    u32::from(same_type && (same_subtype || ty == 0x18))
}

// Typed from 00e0a0a0
pub fn hkp_mopp_default_splitter_get_free_nodes(e: &mut Engine, this: Ptr) -> u32 {
    let me = this.addr();
    e.mem.u32(me + 0x1c).wrapping_add(e.mem.u32(me + 0x14))
}

// Typed from 00e10a10
pub fn hkp_primitive_drawer_set_display_handler(e: &mut Engine, this: Ptr, handler: Ptr) {
    e.mem.set_u32(this.addr(), handler.addr());
}

// Typed from 00e247a0
pub fn initialize_inline_buffer(e: &mut Engine, this: u32) -> u32 {
    e.mem.set_u8(this, 0);
    e.mem.set_u32(this + 4, this + 0x10);
    e.mem.set_u32(this + 8, 0);
    e.mem.set_u32(this + 0xc, 0x8000_0004);
    this
}

// Typed from 00e2baa0
pub fn copy_transform_fields(e: &mut Engine, object: Ptr, source: Ptr, extra: u32) {
    let (object, source) = (object.addr(), source.addr());
    e.mem.set_u32(object + 0x14, 0x3f80_0000);
    e.mem.set_u8(object + 0x18, 0);
    let first = e.mem.u32(source + 0x30);
    e.mem.set_u32(object + 0x24, first);
    let second = e.mem.u32(source + 0x30);
    e.mem.set_u32(object + 0x20, source);
    e.mem.set_u32(object + 0x28, second);
    let third = e.mem.u32(source + 0x24);
    e.mem.set_u32(object + 0x1c, source);
    e.mem.set_u32(object + 0x50, third);
    let selected = if e.mem.i8(source + 0x20) != 0 {
        extra
    } else {
        0
    };
    if selected != 0 {
        e.mem.set_u32(object + 0x54, selected.wrapping_add(0x10));
    } else {
        e.mem.set_u32(object + 0x54, 0);
    }
}

// Typed from 00e2df60
pub fn hk_memory_resource_container_get_name(e: &mut Engine, this: Ptr, _unused_1: u32) -> u32 {
    e.mem.u32(this.addr() + 8) & 0xffff_fffe
}

// Typed from 00e2f8c0
pub fn hka_wavelet_compressed_animation_get_num_data_chunks(
    e: &mut Engine,
    this: Ptr,
    frame: u32,
    _unused_2: u32,
) -> u32 {
    let block_size = e.mem.u32(this.addr() + 0x2c);
    if block_size == 0 {
        panic!("integer divide fault at 0x00e2f8c9");
    }
    let remainder = frame % block_size;
    if remainder.wrapping_add(1).wrapping_sub(block_size) != 0 {
        3
    } else {
        4
    }
}

// Typed from 00e2f9f0
pub fn hka_wavelet_compressed_animation_get_full_cache_key(
    e: &mut Engine,
    this: Ptr,
    frame: u32,
) -> u32 {
    let block_size = e.mem.u32(this.addr() + 0x2c);
    if block_size == 0 {
        panic!("integer divide fault at 0x00e2f9f6");
    }
    (frame / block_size).wrapping_add(e.mem.u32(this.addr() + 0x64))
}

// Typed from 00e30f20
pub fn pack_three_indices(_e: &mut Engine, a: u32, b: u32, c: u32) -> u32 {
    ((c << 4) | b).wrapping_mul(4) | a
}

// Typed from 00e30f40
pub fn pack_two_bits(_e: &mut Engine, a: u8, b: u8) -> u32 {
    (u32::from(b) * 2) | u32::from(a)
}

// Typed from 00e33330
pub fn compressed_storage_size(e: &mut Engine, this: Ptr) -> u32 {
    let this = this.addr();
    let sizes = e
        .mem
        .u32(this + 0x6c)
        .wrapping_add(e.mem.u32(this + 0x60))
        .wrapping_add(e.mem.u32(this + 0x48));
    e.mem
        .u32(this + 0x78)
        .wrapping_add(sizes.wrapping_mul(4))
        .wrapping_add(0x84)
}

// Typed from 00e36100
pub fn compare_sizes(e: &mut Engine, this: Ptr, other: Ptr) {
    let theirs = e.mem.u32(other.addr() + 4);
    let ours = e.mem.u32(this.addr() + 4);
    if theirs == ours || e.mem.u8(theirs + 0x18) != 1 {
        e.mem.set_u32(other.addr() + 8, 1);
    }
}

// Typed from 00e3af40
pub fn hkp_stiff_spring_chain_data_get_constraint_info(e: &mut Engine, this: Ptr, info: Ptr) {
    let (this, info) = (this.addr(), info.addr());
    e.mem.set_u32(info + 0x10, this + 0xc);
    e.mem.set_u32(info + 8, 0);
    e.mem.set_u32(info + 0xc, 0);
    e.mem.set_u32(info, 0);
    e.mem.set_u32(info + 4, 0x10);
    e.mem.set_u32(info + 0x14, 0xc);
    let count = e.mem.u32(this + 0x1c);
    let size = (count.wrapping_mul(0x50).wrapping_add(0x33) & 0xffff_fff0).wrapping_add(0x10);
    e.mem.set_u32(info + 4, size);
    e.mem.set_u32(info + 8, count);
    e.mem.set_u32(info + 0xc, count);
}

// Typed from 00e3af80
pub fn hkp_stiff_spring_chain_data_get_runtime_info(
    e: &mut Engine,
    this: Ptr,
    flag: u8,
    info: Ptr,
) {
    let info = info.addr();
    if flag != 0 {
        let count = e.mem.u32(this.addr() + 0x1c);
        e.mem.set_u32(info + 4, count);
        e.mem.set_u32(info, count.wrapping_mul(8));
    } else {
        e.mem.set_u32(info + 4, 0);
        e.mem.set_u32(info, 0);
    }
}

// Typed from 00e3b520
pub fn hkp_rotational_constraint_data_get_runtime_info(
    e: &mut Engine,
    _this: u32,
    want_runtime: u32,
    info: Ptr,
) {
    if want_runtime.to_le_bytes()[0] != 0 {
        e.mem.set_u32(info.addr() + 4, 3);
        e.mem.set_u32(info.addr(), 0x18);
    } else {
        e.mem.set_u32(info.addr() + 4, 0);
        e.mem.set_u32(info.addr(), 0);
    }
}

// Typed from 00e3b720
pub fn powered_chain_get_constraint_info(e: &mut Engine, this: Ptr, info: u32) {
    e.mem.set_u32(info + 0x10, this.addr() + 0xc);
    e.mem.set_u32(info + 0x8, 0);
    e.mem.set_u32(info + 0xc, 0);
    e.mem.set_u32(info, 0);
    e.mem.set_u32(info + 0x4, 0x10);
    e.mem.set_u32(info + 0x14, 0xc);
    let links = e.mem.u32(this.addr() + 0x1c);
    let counts = links.wrapping_mul(3).wrapping_mul(2);
    let size = (links.wrapping_mul(0x534).wrapping_add(0x53) & !0xf).wrapping_add(0x10);
    e.mem.set_u32(info + 0x4, size);
    e.mem.set_u32(info + 0x8, counts);
    e.mem.set_u32(info + 0xc, counts);
}

// Typed from 00e3b770
pub fn powered_chain_get_runtime_info(e: &mut Engine, this: Ptr, _unused_1: u32, info: u32) {
    let links = e.mem.u32(this.addr() + 0x1c);
    let counts = links.wrapping_mul(3).wrapping_mul(2);
    e.mem.set_u32(info + 4, counts);
    let size = (links.wrapping_add(3) & !3)
        .wrapping_add(counts.wrapping_add(links.wrapping_mul(2)).wrapping_mul(8));
    e.mem.set_u32(info, size);
}

// Typed from 00e3c240
pub fn set_table_tag(e: &mut Engine, this: Ptr, index: u32, value: u16) {
    let table = e.mem.u32(this.addr() + 0x24);
    e.mem.set_u16(
        index.wrapping_shl(4).wrapping_add(table).wrapping_add(0xc),
        value,
    );
}

// Typed from 00e3c260
pub fn set_mesh_flag(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr() + 0x40, value);
}

// Typed from 00e3c610
pub fn hkp_multi_ray_shape_cast_ray_impl(
    e: &mut Engine,
    _this: Ptr,
    result: Ptr,
    _unused_2: u32,
    _unused_3: u32,
) -> Ptr {
    e.mem.set_u8(result.addr(), 0);
    result
}

// Typed from 00e3d060
pub fn set_shape_tag(e: &mut Engine, this: Ptr, key: u32, value: u16) {
    let this = this.addr();
    let shift = e.mem.u32(this.wrapping_add(0x1c));
    let high = key.wrapping_shr(shift);
    if high == 0 {
        let slot = (e.mem.u32(this.wrapping_add(0x20)) & key).wrapping_shl(4);
        let table = e.mem.u32(this.wrapping_add(0x6c));
        e.mem
            .set_u16(slot.wrapping_add(table).wrapping_add(0xc), value);
        return;
    }
    let low = e.mem.u32(this.wrapping_add(0x24)) & key;
    let entries = e.mem.u32(this.wrapping_add(0x78));
    let mut entry = high.wrapping_sub(1);
    let tag = e.mem.u16(
        entry
            .wrapping_mul(0x50)
            .wrapping_add(entries)
            .wrapping_add(0x44),
    );
    if tag != 0xffff {
        entry = u32::from(tag);
    }
    let target = e.mem.u32(
        entry
            .wrapping_mul(0x50)
            .wrapping_add(entries)
            .wrapping_add(0x34),
    );
    e.mem
        .set_u16(target.wrapping_add(low.wrapping_mul(2)), value);
}

// Typed from 00e3d0d0
pub fn set_collection_flag(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr().wrapping_add(0x2c), value);
}

// Typed from 00e41f10
pub fn hkp_vehicle_ray_cast_wheel_collide_set_collision_filter_info(
    e: &mut Engine,
    this: Ptr,
    info: u32,
) {
    let t = this.addr();
    e.mem.set_u32(t + 0xc, info);
    let phantom = e.mem.u32(t + 0x10);
    if phantom != 0 {
        e.mem.set_u32(phantom + 0x2c, info);
    }
}

// Typed from 00e42940
pub fn simulation_mask(e: &mut Engine, world: Ptr) -> u32 {
    let simulation = e.mem.u32(world.addr() + 0x7c);
    if e.mem.u32(simulation + 0x20) == 2 {
        0x100
    } else {
        0
    }
}

// Typed from 00e43c00
pub fn calc_is_reversing(
    e: &mut Engine,
    _unused_this: Ptr,
    result: Ptr,
    instance: Ptr,
    output: Ptr,
) -> Ptr {
    let reversing =
        e.mem.u8(instance.addr() + 0xb0) != 0 && (e.mem.u8(output.addr() + 0xe) as i8) <= 0;
    e.mem.set_u8(result.addr(), u8::from(reversing));
    result
}

// Typed from 00e450b0
pub fn update_flags(e: &mut Engine, this: Ptr, _unused_0: u32) {
    let flags = e.mem.u8(this.addr() + 0xc);
    e.mem.set_u8(this.addr() + 0xc, flags | 2);
}

// Typed from 00e463b0
pub fn hkp_first_person_gun_get_name(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0xc) & !1
}

// Typed from 00e46780
#[allow(clippy::too_many_arguments)] // Preserve the registered signature.
pub fn hkp_disable_entity_collision_filter_is_collision_enabled_ov3(
    e: &mut Engine,
    _this: Ptr,
    result: Ptr,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
    _unused_6: u32,
) -> Ptr {
    e.mem.set_u8(result.addr(), 1);
    result
}

// Typed from 00e46790
pub fn accept_shape_pair(
    e: &mut Engine,
    _this: Ptr,
    result: Ptr,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> Ptr {
    e.mem.set_u8(result.addr(), 1);
    result
}

// Typed from 00e467a0
#[allow(clippy::too_many_arguments)] // Preserve the registered signature.
pub fn hkp_disable_entity_collision_filter_is_collision_enabled_ov4(
    e: &mut Engine,
    _this: Ptr,
    result: Ptr,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
    _unused_6: u32,
    _unused_7: u32,
    _unused_8: u32,
) -> Ptr {
    e.mem.set_u8(result.addr(), 1);
    result
}

// Typed from 00e467b0
pub fn accept_filter_pair(
    e: &mut Engine,
    _this: Ptr,
    out: u32,
    _unused_2: u32,
    _unused_3: u32,
) -> u32 {
    e.mem.set_u8(out, 1);
    out
}

// Typed from 00e48550
pub fn inverted_bit(e: &mut Engine, this: Ptr, out: u32, index: i32, _unused_3: u32) -> u32 {
    let holder = e.mem.u32(this.addr().wrapping_add(0x14));
    let data = e.mem.u32(holder);
    let word_address = data.wrapping_add((index >> 5).wrapping_mul(4) as u32);
    let word = e.mem.u32(word_address);
    let bit = word.wrapping_shr(index as u32);
    e.mem.set_u8(out, !(bit.to_le_bytes()[0]) & 1);
    out
}

// Typed from 00e48de0
pub fn hkp_convex_vertices_connectivity_clear(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr() + 0xc, 0);
    e.mem.set_u32(this.addr() + 0x18, 0);
}

// Typed from 00e49100
pub fn next_combined_index(e: &mut Engine, this: Ptr, index: i32) -> i32 {
    let owner = e.mem.u32(this.addr().wrapping_add(8));
    let total = e
        .mem
        .i32(owner.wrapping_add(0x24))
        .wrapping_add(e.mem.i32(owner.wrapping_add(0x18)));
    let next = index.wrapping_add(1);
    if next >= total {
        -1
    } else {
        next
    }
}

// Typed from 00e51da0
pub fn hk_calc_quantized_size(e: &mut Engine, count: i32, record: Ptr) -> i32 {
    let bits = i32::from(e.mem.u8(record.addr()));
    let full = i32::from(e.mem.u8(record.addr() + 1));
    let total = count.wrapping_sub(full).wrapping_mul(bits).wrapping_add(7);
    let rounded = total.wrapping_add((total >> 31) & 7);
    (rounded >> 3).wrapping_add(full.wrapping_mul(4))
}

// Typed from 00e60650
pub fn read_mesh_count(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(0x1c))
}

// Typed from 00e60680
pub fn next_mesh_index(e: &mut Engine, this: Ptr, index: i32) -> i32 {
    let next = index.wrapping_add(1);
    if next < e.mem.i32(this.addr().wrapping_add(0x14)) {
        next
    } else {
        -1
    }
}

// Typed from 00e60cb0
pub fn hk_mesh_primitive_util_calculate_num_indices(_e: &mut Engine, kind: u32, count: u32) -> u32 {
    match kind.wrapping_sub(1) {
        0 => count,
        1 => count.wrapping_add(count),
        2 => count.wrapping_add(count.wrapping_mul(2)),
        3 => count.wrapping_add(2),
        _ => 0,
    }
}

// Typed from 00e65e70
pub fn clear_mesh_storage(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    e.mem.set_u32(t + 0x34, 0);
    e.mem.set_u32(t + 0x38, 0);
    e.mem.set_u32(t + 0x3c, 0x8000_0000);
    e.mem.set_u8(t + 0xb0, 0);
    e.mem.set_u32(t + 0xb4, 0xffff_ffff);
    e.mem.set_u8(t + 0xb8, 0);
    e.mem.set_u32(t + 0xbc, 0);
}
