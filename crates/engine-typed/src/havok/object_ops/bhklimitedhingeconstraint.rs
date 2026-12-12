use super::enter_scope;
use super::increment_count;
use super::push_viewer_string;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CONSTRAINT_SET_ENTITY_B: u32 = 0x00c8_9cf0;
const ALLOCATE: u32 = 0x00aa_13e0;
const COUNT_CONSTRAINT: u32 = 0x0126_8188;
const COUNT_LIMITED_HINGE: u32 = 0x0126_8318;
const VTABLE_CONSTRAINT: u32 = 0x0108_febc;
const VTABLE_LIMITED_HINGE: u32 = 0x010c_5ce4;

const APPLY_SCALE: u32 = 0x00cb_d9e0;
const CINFO_CLONE_DATA: u32 = 0x00c8_a1b0;
const DATA_CONSTRUCT: u32 = 0x00cb_9090;
const DATA_SET_MOTOR: u32 = 0x00cb_8ac0;
const DATA_SIZE: u32 = 0xe0;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
fn allocate_sized(e: &mut Engine, size: u32) -> u32 {
    let heap = allocator(e);
    let block = e.vcall(heap, 4, &args![size]).u32();
    e.mem.set_u16(
        block + 4,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    block
}
fn copy_float(e: &mut Engine, from: u32, to: u32) {
    let bits = x87_quiet_bits(e.mem.u32(from));
    e.mem.set_u32(to, bits);
}

fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const CLONE_CRIT_LOCK: u32 = 0x00c8_76f0;
const CLONE_CRIT_UNLOCK: u32 = 0x00c8_7700;
const CONSTRAINT_COPY_MEMBERS: u32 = 0x00c8_9730;
const CINFO_SIZE: u32 = 0x14;
const CONSTRAINT_COPY_CINFO: u32 = 0x00c8_9c80;
const POOL_ALLOCATE: u32 = 0x00aa_3e40;
const POOL_OBJECT: u32 = 0x011f_6238;
const VTABLE_CINFO: u32 = 0x010c_5dc0;
const CINFO_LOAD_BINARY: u32 = 0x00c8_a230;
const CINFO_LOAD_MOTOR: u32 = 0x00c8_a330;
const DEFAULT_MAX_FRICTION: u32 = 0x0101_6410;
const FIX_ROTATION_BLOCK: u32 = 0x00c8_cdb0;
fn stream_transfer(e: &mut Engine, io: u32, offset: u32, buffer: u32, size: u32, counted: bool) {
    let function = e.mem.u32(io + offset);
    let done = if counted {
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), size);
            e.call(function, &args![io, buffer, size, slot, 1u32]).u32()
        })
    } else {
        e.call(function, &args![io, buffer, size, 0u32, 0u32]).u32()
    };
    let position = e.mem.u32(io + 4);
    e.mem.set_u32(io + 4, position.wrapping_add(done));
}
const CINFO_SAVE_BINARY: u32 = 0x00c8_a280;
const CINFO_SAVE_MOTOR: u32 = 0x00c8_a4b0;
const CINFO_GET_VIEWER_STRINGS: u32 = 0x00c8_a560;
const NAME_ANGLE: u32 = 0x010c_832c;
const NAME_AXLE_IN_B: u32 = 0x010c_8388;
const NAME_MAX_ANGLE: u32 = 0x010c_8350;
const NAME_MAX_FRICTION: u32 = 0x010c_8340;
const NAME_MIN_ANGLE: u32 = 0x010c_835c;
const NAME_MOTOR: u32 = 0x010c_8338;
const NAME_PERP_AXIS_IN_A: u32 = 0x010c_8378;
const NAME_PERP_AXIS_IN_B: u32 = 0x010c_8368;
const NAME_PIVOT_IN_A: u32 = 0x010c_839c;
const NAME_PIVOT_IN_B: u32 = 0x010c_8390;
const POINT_FROM_VECTOR: u32 = 0x004a_3970;
const POINT_GET_VIEWER_STRING: u32 = 0x00a5_9af0;
const TEXT_ACTIVE: u32 = 0x0109_c938;
const TEXT_INACTIVE: u32 = 0x010c_66e4;
const VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
const VIEWER_STRING_TEXT: u32 = 0x00a7_d5e0;
fn degrees_bits(e: &mut Engine, value: u32) -> u32 {
    let factor = e.global::<f64>(DEGREES_FACTOR);
    let product = crate::native::to_float(f64::from(f32::from_bits(value)) * factor);
    x87_quiet_bits(product.to_bits())
}

const DEGREES_FACTOR: u32 = 0x0102_f248;

// Typed from 00caa1b0
pub fn set_entity_b_forwards_both_words(e: &mut Engine, this: Ptr, entity: u32) {
    e.call(CONSTRAINT_SET_ENTITY_B, &args![this, entity]);
}

// Typed from 00caa1c0
pub fn builds_the_object_and_counts_it(e: &mut Engine) -> u32 {
    let object = e.call(ALLOCATE, &args![0x10u32]).u32();
    if object == 0 {
        return 0;
    }
    typed_call!(FAMILY,0x00c8_7c30, crate::havok::sdk::support_21_the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word::the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word(e, Ptr::new(object)));
    e.mem.set_u32(object, VTABLE_CONSTRAINT);
    e.mem.set_u32(object + 0xc, 0);
    increment_count(e, COUNT_CONSTRAINT);
    e.mem.set_u32(object, VTABLE_LIMITED_HINGE);
    increment_count(e, COUNT_LIMITED_HINGE);
    object
}

// Typed from 00caa250
pub fn clone_data_copies_the_blocks_and_the_floats(
    e: &mut Engine,
    this: Ptr,
    target: u32,
    info: u32,
) {
    let (word, saved) = enter_scope(e);
    let data = e.mem.u32(this.addr() + 4);
    let mut target = target;
    if target == 0 {
        let block = allocate_sized(e, DATA_SIZE);
        target = e.call(DATA_CONSTRUCT, &args![block]).u32();
    }
    for block in 2..10u32 {
        let bytes = e.mem.bytes(data + block * 0x10, 0x10);
        e.mem.write(target + block * 0x10, &bytes);
    }
    copy_float(e, data + 0xbc, target + 0xbc);
    copy_float(e, data + 0xc4, target + 0xc4);
    copy_float(e, data + 0xc8, target + 0xc8);
    let scale = x87_quiet_bits(e.mem.u32(info + 0x10));
    if f32::from_bits(scale) != 1.0 {
        e.call(APPLY_SCALE, &args![scale, target]);
    }
    let motor = e.mem.u32(data + 0xb0);
    if motor != 0 {
        let clone = e.vcall(motor, 0xc, &args![]).u32();
        e.call(DATA_SET_MOTOR, &args![target, clone]);
        e.call(REMOVE_REFERENCE, &args![clone]);
        let active = e.mem.u8(data + 0xa2);
        e.mem.set_u8(target + 0xa2, active);
    }
    e.call(CINFO_CLONE_DATA, &args![this, target, info]);
    e.mem.set_u32(word, saved);
}

// Typed from 00caa3f0
pub fn create_data_builds_the_block_once(e: &mut Engine, this: Ptr) -> u32 {
    let (word, saved) = enter_scope(e);
    if e.mem.u32(this.addr() + 4) == 0 {
        let block = allocate_sized(e, DATA_SIZE);
        let data = e.call(DATA_CONSTRUCT, &args![block]).u32();
        e.mem.set_u32(this.addr() + 4, data);
    }
    e.mem.set_u32(word, saved);
    DATA_SIZE
}

// Typed from 00caa4a0
pub fn bhk_limited_hinge_constraint_create_clone(
    e: &mut Engine,
    this: Ptr,
    process_info: u32,
) -> u32 {
    let (word, saved) = enter_scope(e);
    e.call(CLONE_CRIT_LOCK, &args![]);
    let clone = e.call(ALLOCATE, &args![0x10u32]).u32();
    let clone = if clone == 0 {
        0
    } else {
        typed_call!(FAMILY,0x00c8_7c30, crate::havok::sdk::support_21_the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word::the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word(e, Ptr::new(clone)));
        e.mem.set_u32(clone, VTABLE_CONSTRAINT);
        e.mem.set_u32(clone + 0xc, 0);
        increment_count(e, COUNT_CONSTRAINT);
        e.mem.set_u32(clone, VTABLE_LIMITED_HINGE);
        increment_count(e, COUNT_LIMITED_HINGE);
        clone
    };
    e.call(CONSTRAINT_COPY_MEMBERS, &args![this, clone, process_info]);
    let me = this.addr();
    let hk_object = if me != 0 { e.mem.u32(me + 8) } else { 0 };
    let data = if hk_object != 0 {
        Some(e.mem.u32(hk_object + 0xc))
    } else {
        let info = e.mem.u32(me + 0xc);
        if info != 0 {
            Some(e.mem.u32(info))
        } else {
            None
        }
    };
    if let Some(data) = data {
        if data != 0 && e.mem.u32(data + 0xb0) != 0 {
            let info = e.with_stack(4, |e, created| e.vcall(me, 0xb4, &args![created]).u32());
            let cinfo = if info != 0 { info.wrapping_sub(4) } else { 0 };
            e.vcall(cinfo, 4, &args![0u32, process_info]);
        }
    }
    e.call(CLONE_CRIT_UNLOCK, &args![]);
    e.mem.set_u32(word, saved);
    clone
}

// Typed from 00caa5d0
pub fn bhk_limited_hinge_constraint_create_cinfo(e: &mut Engine, this: Ptr, created: Ptr) -> u32 {
    let me = this.addr();
    let (word, saved) = enter_scope(e);
    let empty = e.mem.u32(me + 0xc) == 0;
    e.mem.set_u8(created.addr(), u8::from(empty));
    if empty {
        let block = e.call(POOL_ALLOCATE, &args![POOL_OBJECT, CINFO_SIZE]).u32();
        let mut info = 0;
        if block != 0 {
            e.mem.set_u32(block + 8, 1);
            e.mem.set_u32(block + 0xc, 0);
            e.mem.set_u32(block + 0x10, 0);
            e.mem.set_u32(block, VTABLE_CINFO);
            e.mem.set_u32(block + 4, 0);
            info = block + 4;
        }
        e.mem.set_u32(me + 0xc, info);
        if e.mem.u32(me + 8) != 0 {
            let cinfo = if info != 0 { info - 4 } else { 0 };
            e.call(CONSTRAINT_COPY_CINFO, &args![this, cinfo]);
        }
    }
    let info = e.mem.u32(me + 0xc);
    e.mem.set_u32(word, saved);
    info
}

// Typed from 00caa6a0
pub fn load_binary_reads_the_blocks_and_defaults_a_zero_friction(
    e: &mut Engine,
    this: Ptr,
    stream: u32,
) {
    e.call(CINFO_LOAD_BINARY, &args![this, stream]);
    let data = e.mem.u32(this.addr() + 4);
    let io = e.mem.u32(stream + 0x24c);
    stream_transfer(e, io, 8, data + 0x20, 0x40, false);
    let io = e.mem.u32(stream + 0x24c);
    stream_transfer(e, io, 8, data + 0x60, 0x40, false);
    for offset in [0xc4, 0xc8, 0xbc] {
        let io = e.mem.u32(stream + 0x24c);
        stream_transfer(e, io, 8, data + offset, 4, true);
    }
    if e.mem.u8(stream + 0x1e5) != 1 {
        for (block, first) in [(data + 0x20, data + 0x50), (data + 0x60, data + 0x90)] {
            for word in 0..4 {
                let value = e.mem.u32(first + 4 * word);
                e.mem.set_u32(first + 4 * word, value.swap_bytes());
            }
            e.call(FIX_ROTATION_BLOCK, &args![block]);
        }
    }
    if e.mem.u32(stream + 4) > 0x1d {
        let motor = e.call(CINFO_LOAD_MOTOR, &args![this, stream]).u32();
        e.call(DATA_SET_MOTOR, &args![data, motor]);
        if motor != 0 {
            let io = e.mem.u32(stream + 0x24c);
            stream_transfer(e, io, 8, data + 0xa2, 1, true);
            e.call(REMOVE_REFERENCE, &args![motor]);
        }
    }
    if e.mem.f32(data + 0xbc) == 0.0 {
        copy_float(e, DEFAULT_MAX_FRICTION, data + 0xbc);
    }
}

// Typed from 00caa840
pub fn save_binary_writes_the_blocks_and_the_active_byte_only_with_a_motor(
    e: &mut Engine,
    this: Ptr,
    stream: u32,
) {
    e.call(CINFO_SAVE_BINARY, &args![this, stream]);
    let data = e.mem.u32(this.addr() + 4);
    for (offset, size) in [(0x20, 0x40), (0x60, 0x40), (0xc4, 4), (0xc8, 4), (0xbc, 4)] {
        let io = e.mem.u32(stream + 0x250);
        stream_transfer(e, io, 0xc, data + offset, size, true);
    }
    let motor = e.mem.u32(data + 0xb0);
    e.call(CINFO_SAVE_MOTOR, &args![motor, stream]);
    if e.mem.u32(data + 0xb0) != 0 {
        let io = e.mem.u32(stream + 0x250);
        stream_transfer(e, io, 0xc, data + 0xa2, 1, true);
    }
}

// Typed from 00caa960
pub fn get_viewer_strings_lists_the_points_angles_and_motor_state(
    e: &mut Engine,
    this: Ptr,
    strings: u32,
) {
    let (word, saved) = enter_scope(e);
    e.call(CINFO_GET_VIEWER_STRINGS, &args![this, strings]);
    let data = e.mem.u32(this.addr() + 4);
    if data != 0 {
        for (offset, name) in [
            (0x50, NAME_PIVOT_IN_A),
            (0x90, NAME_PIVOT_IN_B),
            (0x60, NAME_AXLE_IN_B),
            (0x30, NAME_PERP_AXIS_IN_A),
            (0x40, NAME_PERP_AXIS_IN_B),
        ] {
            let text = e.with_stack(12, |e, point| {
                e.call(POINT_FROM_VECTOR, &args![point, data + offset]);
                e.call(POINT_GET_VIEWER_STRING, &args![point, name]).u32()
            });
            push_viewer_string(e, strings, text);
        }
        let bits = e.mem.u32(data + 0xc4);
        let value = degrees_bits(e, bits);
        let text = e
            .call(VIEWER_STRING_FLOAT, &args![NAME_MIN_ANGLE, value])
            .u32();
        push_viewer_string(e, strings, text);
        let bits = e.mem.u32(data + 0xc8);
        let value = degrees_bits(e, bits);
        let text = e
            .call(VIEWER_STRING_FLOAT, &args![NAME_MAX_ANGLE, value])
            .u32();
        push_viewer_string(e, strings, text);
        let value = x87_quiet_bits(e.mem.u32(data + 0xbc));
        let text = e
            .call(VIEWER_STRING_FLOAT, &args![NAME_MAX_FRICTION, value])
            .u32();
        push_viewer_string(e, strings, text);
        let state = if e.mem.u8(data + 0xa2) != 0 {
            TEXT_ACTIVE
        } else {
            TEXT_INACTIVE
        };
        let text = e.call(VIEWER_STRING_TEXT, &args![NAME_MOTOR, state]).u32();
        push_viewer_string(e, strings, text);
        let bits = x87_quiet_bits(e.mem.u32(data + 0xac));
        let value = degrees_bits(e, bits);
        let text = e.call(VIEWER_STRING_FLOAT, &args![NAME_ANGLE, value]).u32();
        push_viewer_string(e, strings, text);
    }
    e.mem.set_u32(word, saved);
}
