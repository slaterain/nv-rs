use super::enter_scope;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CONSTRAINT_CINFO_CLONE_DATA: u32 = 0x00c8_a1b0;
fn new_limits_data(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0xc0u32]).u32();
    e.mem.set_u16(block + 4, 0xc0);
    e.call(RAGDOLL_LIMITS_DATA_CONSTRUCT, &args![block]).u32()
}
const RAGDOLL_LIMITS_DATA_CONSTRUCT: u32 = 0x00d4_f2a0;
fn construct_constraint(e: &mut Engine) -> u32 {
    let object = e.call(HEAP_ALLOCATE, &args![0x10u32]).u32();
    if object == 0 {
        return 0;
    }
    typed_call!(FAMILY,0x00c8_7c30, crate::havok::sdk::support_21_the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word::the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word(e, Ptr::new(object)));
    e.mem.set_u32(object, VTABLE_BASE);
    e.mem.set_u32(object + 0xc, 0);
    count_up(e, COUNT_BASE);
    e.mem.set_u32(object, VTABLE_CLASS);
    count_up(e, COUNT_CLASS);
    object
}
const COUNT_BASE: u32 = 0x0126_8188;
const COUNT_CLASS: u32 = 0x0126_8600;
const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
const VTABLE_BASE: u32 = 0x0108_febc;
const VTABLE_CLASS: u32 = 0x010c_9b0c;
fn count_up(e: &mut Engine, counter: u32) {
    let value: u32 = e.global(counter);
    e.set_global(counter, value.wrapping_add(1));
}
const CLONE_LOCK: u32 = 0x00c8_76f0;
const CLONE_UNLOCK: u32 = 0x00c8_7700;
const CONSTRAINT_COPY_MEMBERS: u32 = 0x00c8_9730;
const CONSTRAINT_COPY_CINFO: u32 = 0x00c8_9c80;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const VTABLE_CINFO_BLOCK: u32 = 0x010c_9be8;

const CONSTRAINT_CINFO_GET_VIEWER_STRINGS: u32 = 0x00c8_a560;
const NAME_CONE_MIN_ANGLE: u32 = 0x010c_9c40;
const NAME_PLANE_MAX_ANGLE: u32 = 0x010c_9c20;
const NAME_PLANE_MIN_ANGLE: u32 = 0x010c_9c30;
const NAME_TWIST_MAX_ANGLE: u32 = 0x010c_9c00;
const NAME_TWIST_MIN_ANGLE: u32 = 0x010c_9c10;
const VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
fn push_viewer_string(e: &mut Engine, array: u32, text: u32) {
    let size = u32::from(e.mem.u16(array + 0xa));
    if size >= u32::from(e.mem.u16(array + 8)) {
        let grow_by = u32::from(e.mem.u16(array + 0xe));
        e.call(STRINGS_GROW, &args![array, grow_by + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![array, size, slot]);
    });
}
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
// Typed from 00cc5f30
pub fn hk_ragdoll_limits_constraint_cinfo_clone_data(
    e: &mut Engine,
    this: Ptr,
    data: Ptr,
    info: Ptr,
) -> u32 {
    let source = e.mem.u32(this.addr() + 4);
    let destination = if data.addr() == 0 {
        new_limits_data(e)
    } else {
        data.addr()
    };
    for offset in (0x20..0x80u32).step_by(4) {
        let value = e.mem.u32(source + offset);
        e.mem.set_u32(destination + offset, value);
    }
    for offset in [0xa0u32, 0xb0, 0xb4, 0x88, 0x8c] {
        let value = x87_quiet_bits(e.mem.u32(source + offset));
        e.mem.set_u32(destination + offset, value);
    }
    e.call(CONSTRAINT_CINFO_CLONE_DATA, &args![this, destination, info])
        .u32()
}

// Typed from 00cc6030
pub fn hk_ragdoll_limits_constraint_cinfo_create_data(e: &mut Engine, this: Ptr) -> u32 {
    if e.mem.u32(this.addr() + 4) == 0 {
        let data = new_limits_data(e);
        e.mem.set_u32(this.addr() + 4, data);
    }
    0xc0
}

// Typed from 00cc60b0
pub fn new_builds_the_object_and_counts_it_or_answers_zero(e: &mut Engine) -> u32 {
    construct_constraint(e)
}

// Typed from 00cc6140
pub fn bhk_ragdoll_limits_constraint_create_clone(e: &mut Engine, this: Ptr, process: u32) -> u32 {
    e.call(CLONE_LOCK, &args![]);
    let clone = construct_constraint(e);
    e.call(CONSTRAINT_COPY_MEMBERS, &args![this, clone, process]);
    e.call(CLONE_UNLOCK, &args![]);
    clone
}

// Typed from 00cc6310
pub fn bhk_ragdoll_limits_constraint_create_cinfo(e: &mut Engine, this: Ptr, created: Ptr) -> u32 {
    let (word, saved) = enter_scope(e);
    let missing = e.mem.u32(this.addr() + 0xc) == 0;
    e.mem.set_u8(created.addr(), u8::from(missing));
    if missing {
        let block = e
            .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x14u32])
            .u32();
        let cinfo = if block == 0 {
            0
        } else {
            e.mem.set_u32(block + 8, 1);
            e.mem.set_u32(block + 0xc, 0);
            e.mem.set_u32(block + 0x10, 0);
            e.mem.set_u32(block, VTABLE_CINFO_BLOCK);
            e.mem.set_u32(block + 4, 0);
            block + 4
        };
        e.mem.set_u32(this.addr() + 0xc, cinfo);
        if e.mem.u32(this.addr() + 8) != 0 {
            let argument = if cinfo == 0 { 0 } else { cinfo - 4 };
            e.call(CONSTRAINT_COPY_CINFO, &args![this, argument]);
        }
    }
    let cinfo = e.mem.u32(this.addr() + 0xc);
    e.mem.set_u32(word, saved);
    cinfo
}

// Typed from 00cc6540
pub fn hk_ragdoll_limits_constraint_cinfo_get_viewer_strings(
    e: &mut Engine,
    this: Ptr,
    array: Ptr,
) {
    e.call(CONSTRAINT_CINFO_GET_VIEWER_STRINGS, &args![this, array]);
    let data = e.mem.u32(this.addr() + 4);
    if data == 0 {
        return;
    }
    for (offset, name) in [
        (0xa0u32, NAME_CONE_MIN_ANGLE),
        (0xb0, NAME_PLANE_MIN_ANGLE),
        (0xb4, NAME_PLANE_MAX_ANGLE),
        (0x88, NAME_TWIST_MIN_ANGLE),
        (0x8c, NAME_TWIST_MAX_ANGLE),
    ] {
        let value = x87_quiet_bits(e.mem.u32(data + offset));
        let text = e.call(VIEWER_STRING_FLOAT, &args![name, value]).u32();
        push_viewer_string(e, array.addr(), text);
    }
}
