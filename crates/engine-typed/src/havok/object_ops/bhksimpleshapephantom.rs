use super::leave_scope;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
const SIMPLE_SHAPE_PHANTOM_COUNT: u32 = 0x0126_822c;
const SIMPLE_SHAPE_PHANTOM_VTABLE: u32 = 0x0103_05dc;
const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
const PHANTOM_CONSTRUCT: u32 = 0x00c6_d190;
const CLONE_LOCK: u32 = 0x00c8_76f0;
const CLONE_UNLOCK: u32 = 0x00c8_7700;
const WORLD_OBJECT_COPY_MEMBERS: u32 = 0x00c8_5900;
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let thread = e.tls();
    let saved = e.mem.u32(thread + SCOPE_WORD);
    e.mem.set_u32(thread + SCOPE_WORD, 0x10);
    (thread, saved)
}

const SCOPE_WORD: u32 = 0x2b4;
const CINFO_TRANSFORM: u32 = 0x20;
const HAVOK_PHANTOM_CONSTRUCT: u32 = 0x00d1_f730;
const HAVOK_PHANTOM_SIZE: u32 = 0x170;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const TRANSFORM_SIZE: u32 = 0x40;
const VSLOT_POST_INIT: u32 = 0xbc;
const VSLOT_SET_HK_OBJECT: u32 = 0x8c;
const VSLOT_GET_WORLD: u32 = 0x94;
const CLASS_RTTI: u32 = 0x0126_8230;
const GET_VIEWER_STRING: u32 = 0x00a7_d330;
const SHAPE_PHANTOM_GET_VIEWER_STRINGS: u32 = 0x00c9_ed30;
const STRING_ARRAY_SET_AT: u32 = 0x0096_ae90;
const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;
// Typed from 00c9eec0
pub fn bhk_simple_shape_phantom_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), SIMPLE_SHAPE_PHANTOM_VTABLE);
    e.call(SERIALIZABLE_KILL, &args![this]);
    let count = e.mem.u32(SIMPLE_SHAPE_PHANTOM_COUNT);
    e.mem
        .set_u32(SIMPLE_SHAPE_PHANTOM_COUNT, count.wrapping_sub(1));
    typed_call!(
        FAMILY,
        0x00c9_eb30,
        crate::havok::object_ops::bhkshapephantom::bhk_shape_phantom_destructor(e, this)
    );
}

// Typed from 00c9ef30
pub fn constructs_the_wrapper_in_a_new_block(e: &mut Engine) -> Ptr {
    let block = e.call(HEAP_ALLOCATE, &args![0x18u32]).u32();
    if block == 0 {
        return Ptr::new(0);
    }
    Ptr::new(e.call(PHANTOM_CONSTRUCT, &args![block]).u32())
}

// Typed from 00c9efa0
pub fn bhk_simple_shape_phantom_create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    let scope = enter_scope(e);
    e.call(CLONE_LOCK, &args![]);
    let block = e.call(HEAP_ALLOCATE, &args![0x18u32]).u32();
    let mut clone = 0;
    if block != 0 {
        clone = e.call(PHANTOM_CONSTRUCT, &args![block]).u32();
    }
    e.call(WORLD_OBJECT_COPY_MEMBERS, &args![this, clone, process]);
    e.call(CLONE_UNLOCK, &args![]);
    leave_scope(e, scope);
    Ptr::new(clone)
}

// Typed from 00c9f050
pub fn bhk_simple_shape_phantom_init(e: &mut Engine, this: Ptr, cinfo: Ptr) {
    let scope = enter_scope(e);
    e.with_stack(TRANSFORM_SIZE, |e, transform| {
        for word in 0..TRANSFORM_SIZE / 4 {
            let value = e.mem.u32(cinfo.addr() + CINFO_TRANSFORM + 4 * word);
            e.mem.set_u32(transform.addr() + 4 * word, value);
        }
        typed_call!(
            FAMILY,
            0x00cb_2fc0,
            crate::havok::object_ops::hkrotation::hk_rotation_renormalize(e, transform)
        );
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let block = e.vcall(allocator, 4, &args![HAVOK_PHANTOM_SIZE]).u32();
        e.mem.set_u16(
            block + 4,
            u16::from_le_bytes([
                HAVOK_PHANTOM_SIZE.to_le_bytes()[0],
                HAVOK_PHANTOM_SIZE.to_le_bytes()[1],
            ]),
        );
        let first = e.mem.u32(cinfo.addr() + 4);
        let second = e.mem.u32(cinfo.addr());
        let object = e
            .call(
                HAVOK_PHANTOM_CONSTRUCT,
                &args![block, first, transform, second],
            )
            .u32();
        e.vcall(this.addr(), VSLOT_SET_HK_OBJECT, &args![object]);
        e.call(REMOVE_REFERENCE, &args![object]);
        e.vcall(this.addr(), VSLOT_POST_INIT, &args![cinfo]);
    });
    leave_scope(e, scope);
}

// Typed from 00c9f1e0
pub fn calls_the_handler_of_each_element_from_the_last(e: &mut Engine, this: Ptr, list: Ptr) {
    let world = e.vcall(this.addr(), VSLOT_GET_WORLD, &args![]).u32();
    let dispatcher = e.mem.u32(world + 0x78);
    let table = e.mem.u32(dispatcher);
    let object = e.mem.u32(this.addr() + 8);
    let interface = if object != 0 { object + 0x10 } else { 0 };
    let mut index = e.mem.u32(object + 0x164).wrapping_sub(1);
    while (index as i32) >= 0 {
        if e.mem.u32(list.addr() + 0x14) == e.mem.u32(list.addr() + 0x10) {
            break;
        }
        let elements = e.mem.u32(object + 0x160);
        let interface_class = e.mem.u32(interface);
        let first = e.mem.u32(interface_class + 0xc);
        let element = e.mem.u32(elements.wrapping_add(index.wrapping_mul(4)));
        let element_class = e.mem.u32(element);
        let key = first
            .wrapping_add(0xd)
            .wrapping_shl(5)
            .wrapping_add(e.mem.u32(element_class + 0xc));
        let kind = u32::from(e.mem.u8(table.wrapping_add(key)));
        let handler = e.mem.u32(
            table
                .wrapping_add(kind.wrapping_mul(20))
                .wrapping_add(0x9a8),
        );
        e.call(handler, &args![interface, element, dispatcher, list]);
        index = index.wrapping_sub(1);
    }
}

// Typed from 00c9f270
pub fn bhk_simple_shape_phantom_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let scope = enter_scope(e);
    e.call(SHAPE_PHANTOM_GET_VIEWER_STRINGS, &args![this, strings]);
    let name = e.mem.u32(CLASS_RTTI);
    let text = e.call(GET_VIEWER_STRING, &args![name]).u32();
    let array = strings.addr();
    let size = u32::from(e.mem.u16(array + 0xa));
    if size >= u32::from(e.mem.u16(array + 8)) {
        let grow_by = u32::from(e.mem.u16(array + 0xe));
        e.call(STRING_ARRAY_SET_SIZE, &args![array, grow_by + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRING_ARRAY_SET_AT, &args![array, size, slot]);
    });
    leave_scope(e, scope);
}
