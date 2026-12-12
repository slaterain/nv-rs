use super::layouts::BhkEntity;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
const WORLD_OBJECT_LOAD_BINARY: u32 = 0x00c8_5f20;
const WORLD_OBJECT_SAVE_BINARY: u32 = 0x00c8_6060;
const WORLD_REMOVE: u32 = 0x00c6_8bf0;
const ENTITY_COUNT: u32 = 0x0126_81fc;
const ENTITY_VTABLE: u32 = 0x0103_02bc;
const WORLD_OBJECT_DESTRUCT: u32 = 0x00c8_5790;
const ACTIVE_NAME: u32 = 0x0109_c938;
const ENTITY_RTTI: u32 = 0x0126_8200;
const FIXED_NAME: u32 = 0x010c_6084;
const FORMAT_TEXT: u32 = 0x0040_6d00;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_BOOL: u32 = 0x00a7_d370;
const NI_GET_VIEWER_STRING_TEXT: u32 = 0x00a7_d5e0;
const POINTER_FORMAT: u32 = 0x010c_54b0;
const SIM_ISLAND_NAME: u32 = 0x010c_6f94;
const WORLD_OBJECT_GET_VIEWER_STRINGS: u32 = 0x00c8_6190;
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}
fn push_viewer_string(e: &mut Engine, strings: u32, text: u32) {
    let size = u32::from(e.mem.u16(strings + 0xa));
    if size >= u32::from(e.mem.u16(strings + 8)) {
        let step = u32::from(e.mem.u16(strings + 0xe));
        e.call(STRINGS_GROW, &args![strings, step + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![strings, size, slot]);
    });
}
const SCOPE_WORD: u32 = 0x2b4;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
// Typed from 00c9d4c0
pub fn bhk_entity_kill(e: &mut Engine, this: Ptr<BhkEntity>) -> u32 {
    let entity = e.get(this, BhkEntity::phkObject).addr();
    if entity != 0 {
        let frame = e.mem.u32(entity + 0x210);
        if frame != 0 {
            e.call(REMOVE_REFERENCE, &args![frame]);
        }
        e.mem.set_u32(entity + 0x210, 0);
    }
    e.call(SERIALIZABLE_KILL, &args![this]).u32()
}

// Typed from 00c9d4f0
pub fn bhk_entity_load_binary(e: &mut Engine, this: Ptr<BhkEntity>, stream: u32) {
    e.call(WORLD_OBJECT_LOAD_BINARY, &args![this, stream]);
    if e.mem.u8(stream + 0x1e5) != 1 {
        let cinfo = e
            .with_stack(4, |e, slot| {
                e.mem.set_u32(slot.addr(), stream);
                e.vcall(this.addr(), 0xb4, &args![slot])
            })
            .u32();
        let value = e.mem.u16(cinfo + 0x1a);
        e.mem.set_u16(cinfo + 0x1a, value.swap_bytes());
    }
}

// Typed from 00c9d530
pub fn bhk_entity_save_binary(e: &mut Engine, this: Ptr<BhkEntity>, stream: u32) {
    let cinfo = e
        .with_stack(4, |e, slot| {
            e.vcall(this.addr(), 0xb4, &args![slot.addr() + 3])
        })
        .u32();
    if e.mem.u8(stream + 0x1e4) != 1 {
        let value = e.mem.u16(cinfo + 0x1a);
        e.mem.set_u16(cinfo + 0x1a, value.swap_bytes());
    }
    e.call(WORLD_OBJECT_SAVE_BINARY, &args![this, stream]);
    if e.mem.u8(stream + 0x1e4) != 1 {
        let value = e.mem.u16(cinfo + 0x1a);
        e.mem.set_u16(cinfo + 0x1a, value.swap_bytes());
    }
}

// Typed from 00c9d590
pub fn bhk_entity_remove(e: &mut Engine, this: Ptr<BhkEntity>) -> u8 {
    let world_object = e.vcall(this.addr(), 0x94, &args![]).u32();
    let world = if world_object != 0 {
        e.mem.u32(world_object + 0x350)
    } else {
        0
    };
    if world != 0 {
        let entity = e.get(this, BhkEntity::phkObject);
        e.call(WORLD_REMOVE, &args![world, entity]).u8()
    } else {
        0
    }
}

// Typed from 00c9d5d0
pub fn bhk_entity_update_c_filter(e: &mut Engine, this: Ptr<BhkEntity>) {
    let world = e.vcall(this.addr(), 0x98, &args![]).u32();
    if world != 0 {
        let entity = e.get(this, BhkEntity::phkObject);
        typed_call!(
            FAMILY,
            0x00c9_46e0,
            crate::havok::hkpworld_k::update_collision_filter_on_entity(
                e,
                Ptr::new(world),
                entity.addr(),
                0u32 as i32,
                1u32
            )
        );
    }
}

// Typed from 00c9d600
pub fn deactivate_helper_needs_the_object_and_its_entity(e: &mut Engine, this: Ptr<BhkEntity>) {
    if this.addr() != 0 {
        let entity = e.get(this, BhkEntity::phkObject);
        if entity.addr() != 0 {
            typed_call!(
                FAMILY,
                0x00c9_c240,
                crate::havok::sdk::hkpentity::hkp_entity_deactivate(e, entity)
            );
        }
    }
}

// Typed from 00c9d620
pub fn bhk_entity_destruct(e: &mut Engine, this: Ptr<BhkEntity>) {
    e.mem.set_u32(this.addr(), ENTITY_VTABLE);
    let entity = e.get(this, BhkEntity::phkObject).addr();
    if entity != 0 {
        let frame = e.mem.u32(entity + 0x210);
        if frame != 0 {
            e.call(REMOVE_REFERENCE, &args![frame]);
        }
        e.mem.set_u32(entity + 0x210, 0);
    }
    typed_call!(
        FAMILY,
        0x00c8_76a0,
        crate::havok::dispatch_ops::bhkserializable::bhk_serializable_kill(e, this.cast())
    );
    let count = e.mem.u32(ENTITY_COUNT);
    e.mem.set_u32(ENTITY_COUNT, count.wrapping_sub(1));
    e.call(WORLD_OBJECT_DESTRUCT, &args![this]);
}

// Typed from 00c9d6b0
pub fn bhk_entity_get_viewer_strings(e: &mut Engine, this: Ptr<BhkEntity>, strings: u32) {
    let (word, saved) = enter_scope(e);
    e.call(WORLD_OBJECT_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.global::<u32>(ENTITY_RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    push_viewer_string(e, strings, text);

    let entity = if this.addr() != 0 {
        e.get(this, BhkEntity::phkObject).addr()
    } else {
        0
    };
    let active = if entity != 0 {
        e.with_stack(4, |e, out| {
            typed_call!(
                FAMILY,
                0x00c9_bff0,
                crate::havok::sdk::hkpentity::hkp_entity_is_active(e, Ptr::new(entity), out)
            );
            e.mem.u8(out.addr()) != 0
        })
    } else {
        false
    };
    let text = e
        .call(NI_GET_VIEWER_STRING_BOOL, &args![ACTIVE_NAME, active])
        .u32();
    push_viewer_string(e, strings, text);

    let fixed = entity != 0 && e.mem.u8(entity + 0xe8) == 5;
    let text = e
        .call(NI_GET_VIEWER_STRING_BOOL, &args![FIXED_NAME, fixed])
        .u32();
    push_viewer_string(e, strings, text);

    let island = if entity != 0 {
        e.mem.u32(entity + 0xcc)
    } else {
        0
    };
    let buffer = e.with_stack(0x40, |e, buffer| {
        e.call(FORMAT_TEXT, &args![buffer, 0x40u32, POINTER_FORMAT, island]);
        e.call(NI_GET_VIEWER_STRING_TEXT, &args![SIM_ISLAND_NAME, buffer])
            .u32()
    });
    push_viewer_string(e, strings, buffer);
    e.mem.set_u32(word, saved);
}
