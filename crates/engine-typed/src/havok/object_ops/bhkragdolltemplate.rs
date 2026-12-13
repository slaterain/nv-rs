use engine_core::prelude::*;
const EXTRA_DATA_COPY_MEMBERS: u32 = 0x00a7_b330;
const EXTRA_DATA_IS_EQUAL: u32 = 0x00a7_b3d0;
const MEMMOVE: u32 = 0x00ec_7230;
const VTABLE_BALL_AND_SOCKET_CINFO: u32 = 0x010c_8cc8;
fn construct_cinfo_holder(e: &mut Engine, this: Ptr, vtable: u32) -> Ptr {
    let me = this.addr();
    e.mem.set_u32(me + 4, 0);
    e.mem.set_u32(me + 8, 1);
    e.mem.set_u32(me + 0xc, 0);
    e.mem.set_u32(me + 0x10, 0);
    e.mem.set_u32(me, vtable);
    this
}
const VTABLE_RAGDOLL_CINFO: u32 = 0x010c_8ce4;
const EXTRA_DATA_REGISTER_STREAMABLES: u32 = 0x00a7_b290;
const OBJECT_SAVE_BINARY: u32 = 0x00a8_9af0;
const STREAM_SAVE_FIXED_STRING: u32 = 0x00a6_41f0;
fn transfer(e: &mut Engine, stream: u32, file_slot: u32, function: u32, buffer: u32, size: u32) {
    let file = e.mem.u32(stream + file_slot);
    let routine = e.mem.u32(file + function);
    let count = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), size);
        e.call(routine, &args![file, buffer, size, slot, 1u32])
            .u32()
    });
    let position = e.mem.u32(file + 4);
    e.mem.set_u32(file + 4, position.wrapping_add(count));
}
const EXTRA_DATA_LINK_OBJECT: u32 = 0x00a7_b3b0;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const STREAM_GET_LINK_OBJECT: u32 = 0x00a6_3430;
fn release(e: &mut Engine, object: u32) {
    if e.call(INTERLOCKED_DECREMENT, &args![object + 4]).u32() == 0 {
        e.vcall(object, 4, &args![]);
    }
}
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const EXTRA_DATA_SAVE_BINARY: u32 = 0x00a7_b2c0;
const OBJECT_LOAD_BINARY: u32 = 0x00a5_d610;
const STREAM_LOAD_FIXED_STRING: u32 = 0x00a6_4df0;
const VTABLE_HINGE_CINFO: u32 = 0x0108_ff98;
const VTABLE_LIMITED_HINGE_CINFO: u32 = 0x010c_5dc0;
const VTABLE_MALLEABLE_CINFO: u32 = 0x010c_8288;
fn load_resize(e: &mut Engine, array: u32, count: u32) {
    if count == 0 {
        let buffer = e.mem.u32(array + ARRAY_BUFFER);
        if buffer != 0 {
            free_array_buffer(e, array, buffer);
        }
        return;
    }
    let reserved = e.mem.u32(array + ARRAY_RESERVED);
    if count > reserved {
        if reserved == 0 {
            let buffer = e.vcall(array, 4, &args![count]).u32();
            e.mem.set_u32(array + ARRAY_BUFFER, buffer);
        } else {
            let size = e.mem.u32(array + ARRAY_SIZE);
            e.call(ARRAY_REALLOCATE, &args![array, count, size]);
        }
        e.mem.set_u32(array + ARRAY_SIZE, count);
        e.mem.set_u32(array + ARRAY_RESERVED, count);
    } else {
        let size = e.mem.u32(array + ARRAY_SIZE);
        e.mem.set_u32(array + ARRAY_SIZE, count);
        if count < size && count <= reserved >> 2 {
            e.call(ARRAY_REALLOCATE, &args![array, count, count]);
            e.mem.set_u32(array + ARRAY_RESERVED, count);
        }
    }
}
fn new_cinfo_holder(e: &mut Engine, vtable: u32) -> u32 {
    const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
    let block = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x14u32])
        .u32();
    if block != 0 {
        e.mem.set_u32(block + 4, 0);
        e.mem.set_u32(block + 8, 1);
        e.mem.set_u32(block + 0xc, 0);
        e.mem.set_u32(block + 0x10, 0);
        e.mem.set_u32(block, vtable);
    }
    block
}
const ARRAY_BUFFER: u32 = 4;
const ARRAY_REALLOCATE: u32 = 0x00cb_9ce0;
const ARRAY_RESERVED: u32 = 0xc;
const ARRAY_SIZE: u32 = 8;
const MEMORY_MANAGER: u32 = 0x011f_6238;
fn free_array_buffer(e: &mut Engine, array: u32, buffer: u32) {
    e.vcall(array, 8, &args![buffer]);
    e.mem.set_u32(array + ARRAY_BUFFER, 0);
    e.mem.set_u32(array + 0xc, 0);
    e.mem.set_u32(array + ARRAY_SIZE, 0);
}
// Typed from 00cb9910
pub fn bhk_ragdoll_template_copy_members(
    e: &mut Engine,
    this: Ptr,
    destination: u32,
    cloning: u32,
) {
    e.call(EXTRA_DATA_COPY_MEMBERS, &args![this, destination, cloning]);
}

// Typed from 00cb9920
pub fn passes_the_extra_data_comparison_through(e: &mut Engine, this: Ptr, other: Ptr) -> u8 {
    e.call(EXTRA_DATA_IS_EQUAL, &args![this, other]).u8()
}

// Typed from 00cb9930
pub fn moves_items_forwards_or_backwards_one_by_one(
    e: &mut Engine,
    _this: Ptr,
    destination: u32,
    source: u32,
    count: u32,
) {
    if count == 0 {
        return;
    }
    if destination < source {
        let mut target = destination;
        let mut left = count;
        while left != 0 {
            let from = source.wrapping_add(target.wrapping_sub(destination));
            e.call(MEMMOVE, &args![target, from, 4u32]);
            target = target.wrapping_add(4);
            left -= 1;
        }
    } else if destination > source {
        let mut index = count.wrapping_sub(1) as i32;
        if index < 0 {
            return;
        }
        let mut target = destination.wrapping_add((index as u32).wrapping_mul(4));
        let delta = source.wrapping_sub(destination);
        while index >= 0 {
            let from = target.wrapping_add(delta);
            e.call(MEMMOVE, &args![target, from, 4u32]);
            index -= 1;
            target = target.wrapping_sub(4);
        }
    }
}

// Typed from 00cb9c30
pub fn constructs_a_ball_and_socket_cinfo_holder(e: &mut Engine, this: Ptr) -> Ptr {
    construct_cinfo_holder(e, this, VTABLE_BALL_AND_SOCKET_CINFO)
}

// Typed from 00cb9c50
pub fn constructs_a_ragdoll_cinfo_holder(e: &mut Engine, this: Ptr) -> Ptr {
    construct_cinfo_holder(e, this, VTABLE_RAGDOLL_CINFO)
}

// Typed from 00cb9c70
pub fn bhk_ragdoll_template_register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> u8 {
    let registered = e
        .call(EXTRA_DATA_REGISTER_STREAMABLES, &args![this, stream])
        .u32();
    if registered.to_le_bytes()[0] != 0 {
        let count = e.mem.u32(this.addr() + 0x14);
        let mut index = 0;
        while index < count {
            let item = e.mem.u32(e.mem.u32(this.addr() + 0x10) + 4 * index);
            e.vcall(item, 0x54, &args![stream]);
            index += 1;
        }
    }
    registered.to_le_bytes()[0]
}

// Typed from 00cb9d80
pub fn bhk_ragdoll_template_data_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let me = this.addr();
    e.call(OBJECT_SAVE_BINARY, &args![this, stream]);
    let count = e.mem.u32(me + 0x14);
    e.call(STREAM_SAVE_FIXED_STRING, &args![stream, me + 8]);
    for offset in [0x2cu32, 0x30, 0x34, 0x38, 0x3c] {
        transfer(e, stream.addr(), 0x250, 0xc, me + offset, 4);
    }
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), count);
        transfer(e, stream.addr(), 0x250, 0xc, local.addr(), 4);
    });
    let mut index = 0;
    while index < count {
        let value = e.mem.u32(e.mem.u32(me + 0x20) + 4 * index);
        e.with_stack(4, |e, local| {
            e.mem.set_u32(local.addr(), value);
            transfer(e, stream.addr(), 0x250, 0xc, local.addr(), 4);
        });
        index += 1;
    }
    let mut index = 0;
    while index < count {
        let cinfo = e.mem.u32(e.mem.u32(me + 0x10) + 4 * index);
        e.vcall(cinfo, 0xc, &args![stream]);
        index += 1;
    }
}

// Typed from 00cb9ee0
pub fn bhk_ragdoll_template_link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    let me = this.addr();
    e.call(EXTRA_DATA_LINK_OBJECT, &args![this, stream]);
    if e.mem.u32(me + 0x14) == 0 {
        return;
    }
    let mut index = 0;
    loop {
        let slot = e.mem.u32(me + 0x10).wrapping_add(4 * index);
        let new = e.call(STREAM_GET_LINK_OBJECT, &args![stream]).u32();
        let old = e.mem.u32(slot);
        if old != new {
            if old != 0 {
                release(e, old);
            }
            e.mem.set_u32(slot, new);
            if new != 0 {
                e.call(INTERLOCKED_INCREMENT, &args![new + 4]);
            }
        }
        index += 1;
        if index >= e.mem.u32(me + 0x14) {
            break;
        }
    }
}

// Typed from 00cb9f60
pub fn bhk_ragdoll_template_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let me = this.addr();
    e.call(EXTRA_DATA_SAVE_BINARY, &args![this, stream]);
    let count = e.mem.u32(me + 0x14);
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), count);
        transfer(e, stream.addr(), 0x250, 0xc, local.addr(), 4);
    });
    let mut index = 0;
    while index < count {
        let item = e.mem.u32(e.mem.u32(me + 0x10) + 4 * index);
        e.vcall(stream.addr(), 0x30, &args![item]);
        index += 1;
    }
}

// Typed from 00cba340
pub fn bhk_ragdoll_template_data_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let me = this.addr();
    e.call(OBJECT_LOAD_BINARY, &args![this, stream]);
    e.call(STREAM_LOAD_FIXED_STRING, &args![stream, me + 8]);
    for offset in [0x2cu32, 0x30, 0x34, 0x38, 0x3c] {
        transfer(e, stream.addr(), 0x24c, 8, me + offset, 4);
    }
    let count = e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), 0);
        transfer(e, stream.addr(), 0x24c, 8, local.addr(), 4);
        e.mem.u32(local.addr())
    });
    load_resize(e, me + 0xc, count);
    load_resize(e, me + 0x1c, count);
    let mut index = 0;
    while index < count {
        let value = e.with_stack(4, |e, local| {
            transfer(e, stream.addr(), 0x24c, 8, local.addr(), 4);
            e.mem.u32(local.addr())
        });
        let types = e.mem.u32(me + 0x20);
        e.mem.set_u32(types + 4 * index, value);
        index += 1;
    }
    let mut index = 0;
    while index < count {
        let kind = e.mem.u32(e.mem.u32(me + 0x20) + 4 * index);
        let vtable = match kind {
            0 => Some(VTABLE_BALL_AND_SOCKET_CINFO),
            1 => Some(VTABLE_HINGE_CINFO),
            2 => Some(VTABLE_LIMITED_HINGE_CINFO),
            7 => Some(VTABLE_RAGDOLL_CINFO),
            13 => Some(VTABLE_MALLEABLE_CINFO),
            _ => None,
        };
        if let Some(vtable) = vtable {
            let cinfo = new_cinfo_holder(e, vtable);
            let buffer = e.mem.u32(me + 0x10);
            e.mem.set_u32(buffer + 4 * index, cinfo);
        }
        let cinfo = e.mem.u32(e.mem.u32(me + 0x10) + 4 * index);
        e.vcall(cinfo, 8, &args![stream]);
        index += 1;
    }
}
