use super::enter_scope;
use super::layouts::BhkPhantom;
use super::push_viewer_string;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const PHANTOM_COUNT: u32 = 0x0126_8238;
const PHANTOM_VTABLE: u32 = 0x0103_078c;
const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
const WORLD_OBJECT_DESTRUCT: u32 = 0x00c8_5790;
const WORLD_REMOVE_PHANTOM: u32 = 0x00c6_8cb0;
const PHANTOM_RTTI: u32 = 0x0126_823c;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const WORLD_OBJECT_GET_VIEWER_STRINGS: u32 = 0x00c8_6190;

// Typed from 00c9f3b0
pub fn bhk_phantom_destruct(e: &mut Engine, this: Ptr<BhkPhantom>) {
    e.mem.set_u32(this.addr(), PHANTOM_VTABLE);
    e.call(SERIALIZABLE_KILL, &args![this]);
    let count = e.mem.u32(PHANTOM_COUNT);
    e.mem.set_u32(PHANTOM_COUNT, count.wrapping_sub(1));
    e.call(WORLD_OBJECT_DESTRUCT, &args![this]);
}

// Typed from 00c9f420
pub fn bhk_phantom_remove(e: &mut Engine, this: Ptr<BhkPhantom>) -> u8 {
    let world_object = e.vcall(this.addr(), 0x94, &args![]).u32();
    let world = if world_object != 0 {
        e.mem.u32(world_object + 0x350)
    } else {
        0
    };
    if world != 0 {
        let phantom = e.get(this, BhkPhantom::phkObject);
        e.call(WORLD_REMOVE_PHANTOM, &args![world, phantom]).u8()
    } else {
        0
    }
}

// Typed from 00c9f460
pub fn bhk_phantom_update_c_filter(e: &mut Engine, this: Ptr<BhkPhantom>) {
    let world = e.vcall(this.addr(), 0x98, &args![]).u32();
    if world != 0 {
        let phantom = e.get(this, BhkPhantom::phkObject);
        typed_call!(
            FAMILY,
            0x00c9_44a0,
            crate::havok::hkpworld_f::update_collision_filter_on_phantom(
                e,
                Ptr::new(world),
                phantom.addr(),
                1u32
            )
        );
    }
}

// Typed from 00c9f480
pub fn bhk_phantom_get_viewer_strings(e: &mut Engine, this: Ptr<BhkPhantom>, strings: u32) {
    let (word, saved) = enter_scope(e);
    e.call(WORLD_OBJECT_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.global::<u32>(PHANTOM_RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    push_viewer_string(e, strings, text);
    e.mem.set_u32(word, saved);
}
