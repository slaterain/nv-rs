use super::increment_count;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const COLLECTION_DESTRUCT: u32 = 0x00cd_2de0;
const COUNT_LIST_SHAPE: u32 = 0x0126_81a0;
const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
const VTABLE_LIST_SHAPE: u32 = 0x010c_485c;
fn construct(e: &mut Engine, object: u32) {
    typed_call!(FAMILY,0x00c8_7c30, crate::havok::sdk::support_21_the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word::the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word(e, Ptr::new(object)));
    e.mem.set_u32(object, VTABLE_SHAPE);
    e.mem.set_u32(object + 0xc, 0);
    e.mem.set_u32(object + 0x10, 0);
    increment_count(e, COUNT_SHAPE);
    e.mem.set_u32(object, VTABLE_COLLECTION);
    increment_count(e, COUNT_COLLECTION);
    e.mem.set_u32(object, VTABLE_LIST_SHAPE);
    increment_count(e, COUNT_LIST_SHAPE);
}
const COUNT_COLLECTION: u32 = 0x0126_86d0;
const COUNT_SHAPE: u32 = 0x0126_80f8;
const VTABLE_COLLECTION: u32 = 0x010c_44e4;
const VTABLE_SHAPE: u32 = 0x0103_0bf4;
const ALLOCATE: u32 = 0x00aa_13e0;

const SHAPE_COPY_MEMBERS: u32 = 0x00c8_4df0;
const READ_MULTIPLE_LINK_IDS: u32 = 0x00a6_4670;
const SHAPE_LOAD_BINARY: u32 = 0x00c8_4d00;
const STREAM_LOAD_ARRAY: u32 = 0x00cf_10f0;
const REGISTER_STREAMABLES_BASE: u32 = 0x00aa_0ad0;
fn child_count(e: &mut Engine, this: u32) -> u32 {
    let container = container_of(e, this);
    if container == 0 {
        return 0;
    }
    e.vcall(container, 4, &args![]).u32()
}
fn child_wrapper(e: &mut Engine, this: u32, offset: u32) -> u32 {
    let entry = child_entry(e, this, offset);
    if entry == 0 {
        return 0;
    }
    e.mem.u32(entry + 8)
}
fn child_entry(e: &mut Engine, this: u32, offset: u32) -> u32 {
    if this == 0 {
        return 0;
    }
    let shape = e.mem.u32(this + 8);
    if shape == 0 {
        return 0;
    }
    let children = e.mem.u32(shape + 0x18);
    e.mem.u32(children.wrapping_add(offset))
}
fn container_of(e: &mut Engine, this: u32) -> u32 {
    if this != 0 {
        let shape = e.mem.u32(this + 8);
        if shape != 0 {
            return shape + 0x10;
        }
    }
    0
}
const SHAPE_CAN_SHARE: u32 = 0x00c8_4ec0;
// Typed from 00c8adf0
pub fn bhk_list_shape_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_LIST_SHAPE);
    e.call(SERIALIZABLE_KILL, &args![this]);
    let count = e.mem.u32(COUNT_LIST_SHAPE);
    e.mem.set_u32(COUNT_LIST_SHAPE, count.wrapping_sub(1));
    e.call(COLLECTION_DESTRUCT, &args![this]);
}

// Typed from 00c8ae60
pub fn builds_the_object_and_counts_it(e: &mut Engine) -> u32 {
    let object = e.call(ALLOCATE, &args![0x14u32]).u32();
    if object == 0 {
        return 0;
    }
    construct(e, object);
    object
}

// Typed from 00c8b000
pub fn bhk_list_shape_copy_members(e: &mut Engine, this: Ptr, clone: u32, process_info: u32) {
    let me = this.addr();
    let info = e.with_stack(4, |e, created| e.vcall(me, 0xb4, &args![created]).u32());
    let mut index = 0u32;
    while (index as i32) < (e.mem.u32(info + 8) as i32) {
        let entries = e.mem.u32(info + 4);
        let entry = e.mem.u32(entries + index * 4);
        if entry != 0 {
            let wrapper = e.mem.u32(entry + 8);
            if wrapper != 0 && !e.vcall(wrapper, 0xd0, &args![process_info]).bool() {
                let copy = e.vcall(wrapper, 0x48, &args![process_info]).u32();
                let shape = if copy != 0 { e.mem.u32(copy + 8) } else { 0 };
                let entries = e.mem.u32(info + 4);
                e.mem.set_u32(entries + index * 4, shape);
            }
        }
        index += 1;
    }
    e.call(SHAPE_COPY_MEMBERS, &args![this, clone, process_info]);
}

// Typed from 00c8b1d0
pub fn bhk_list_shape_load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let me = this.addr();
    e.call(READ_MULTIPLE_LINK_IDS, &args![stream]);
    e.call(SHAPE_LOAD_BINARY, &args![this, stream]);
    let info = e.with_stack(4, |e, created| e.vcall(me, 0xb4, &args![created]).u32());
    if e.mem.u8(stream + 0x1e5) != 1 {
        let size = e.vcall(me, 0xa8, &args![]).u32();
        typed_call!(
            FAMILY,
            0x00cf_0930,
            crate::havok::sdk::bhkstream::bhk_stream_swap_hk_array(
                e,
                info,
                size as i32,
                Ptr::new(info + 0x10)
            )
        );
        typed_call!(
            FAMILY,
            0x00cf_0930,
            crate::havok::sdk::bhkstream::bhk_stream_swap_hk_array(
                e,
                info,
                size as i32,
                Ptr::new(info + 4)
            )
        );
    }
    e.call(STREAM_LOAD_ARRAY, &args![stream, info + 0x10]);
}

// Typed from 00c8b240
pub fn bhk_list_shape_register_streamables(e: &mut Engine, this: Ptr, stream: u32) -> u8 {
    let count = child_count(e, this.addr());
    for index in 0..count {
        let wrapper = child_wrapper(e, this.addr(), index * 0x10);
        if wrapper != 0 {
            e.vcall(wrapper, 0x54, &args![stream]);
        }
    }
    e.call(REGISTER_STREAMABLES_BASE, &args![this, stream]).u8()
}

// Typed from 00c8b440
pub fn bhk_list_shape_can_share(e: &mut Engine, this: Ptr, process_info: u32) -> u8 {
    let mut result = e.call(SHAPE_CAN_SHARE, &args![this, process_info]).u8();
    if result != 0 {
        let count = child_count(e, this.addr()) as i32;
        let mut index = 0;
        while index < count {
            let wrapper = child_wrapper(e, this.addr(), index as u32 * 0x10);
            if wrapper != 0 {
                result &= e.vcall(wrapper, 0xd0, &args![process_info]).u8();
            }
            index += 1;
            if result == 0 {
                break;
            }
        }
    }
    result
}

// Typed from 00c8b4d0
pub fn bhk_list_shape_build_display_geometry(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    let count = child_count(e, this.addr()) as i32;
    for index in 0..count.max(0) {
        let wrapper = child_wrapper(e, this.addr(), index as u32 * 0x10);
        if wrapper != 0 {
            e.vcall(wrapper, 0xd4, &args![first, second]);
        }
    }
}

// Typed from 00c8b540
pub fn bhk_list_shape_q_sub_material(e: &mut Engine, this: Ptr, key: u32) -> u32 {
    let mut result = 0x24;
    let count = child_count(e, this.addr());
    for index in 0..count {
        if result != 0x24 {
            return result;
        }
        let wrapper = child_wrapper(e, this.addr(), index * 0x10);
        let material = e.vcall(wrapper, 0xcc, &args![]).u32();
        if material != 0 {
            result = e.vcall(material, 0xe0, &args![key]).u32();
        }
    }
    if result != 0x24 {
        return result;
    }
    e.mem.u32(this.addr() + 0x10) & 0x1f
}
