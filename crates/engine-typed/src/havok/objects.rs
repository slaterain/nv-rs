//! The collision objects' world-data update, once a frame for every object with a collision object
//! (the scene's `NiAVObject::UpdateWorldData` hands its word to slot 0x90):
//! `bhkCollisionObject::UpdateWorldData`, the base `bhkNiCollisionObject::UpdateWorldData` it
//! continues in, and `bhkCollisionObject::QKeyframe`, which the base asks through slot 0xB4 (answered
//! here directly when the slot holds it). A collision object (Xbox PDB names) holds its scene object
//! at +8 (`m_pkSceneObject`), its flags at +0xC (`m_uFlags`: bit 0 `bActive`, bit 6 `bReset`) and
//! its body at +0x10 (`spWorldObject`), whose Havok object is at the body's +8 (its motion type the
//! byte +0xE8).

use super::FAMILY;
use crate::culling;
use engine_core::ptr::Ptr;
use engine_core::{typed_call, Engine};

/// The word `Synchronize` sets in the thread block (`+0x2C0`): 1 and 2 hold back one direction of
/// the transform exchange, 3 both.
const THREAD_SYNCHRONIZE_ARGUMENT: u32 = 0x2c0;
/// The base update's slots: `hktoNiTransform`, `NitohkTransform`, `ClearVelocities`, `QKeyframe`.
const SLOT_TO_NI: u32 = 0xa4;
const SLOT_TO_HAVOK: u32 = 0xa8;
const SLOT_CLEAR_VELOCITIES: u32 = 0xac;
const SLOT_Q_KEYFRAME: u32 = 0xb4;
/// `bhkCollisionObject::QKeyframe` and the base update.
const Q_KEYFRAME: u32 = 0x00c6_59a0;
const BASE_UPDATE_WORLD_DATA: u32 = 0x00c6_b670;

/// The scene object's world transform update (`00a68bf0`, the culling family's), when there is a
/// scene object.
fn update_scene_object(e: &mut Engine, this: u32) {
    let object = e.mem.u32(this.wrapping_add(8));
    if object != 0 {
        let object = Ptr::new(object);
        typed_call!(
            culling::FAMILY,
            0x00a6_8bf0,
            culling::update::update_world_transform(e, object)
        );
    }
}

// Typed from 00c65890
/// `bhkCollisionObject::UpdateWorldData` (Xbox PDB; `thiscall(this, word)`): with a body whose
/// flags word (+0x10) has bit 6 only the scene object's world transform; otherwise the base update
/// with the word.
pub fn update_world_data(e: &mut Engine, this: Ptr, word: u32) {
    let body = e.mem.u32(this.addr().wrapping_add(0x10));
    if body != 0 && e.mem.u32(body.wrapping_add(0x10)) & 0x40 != 0 {
        update_scene_object(e, this.addr());
        return;
    }
    typed_call!(
        FAMILY,
        BASE_UPDATE_WORLD_DATA,
        ni_update_world_data(e, this, word)
    );
}

// Typed from 00c6b670
/// `bhkNiCollisionObject::UpdateWorldData` (Xbox PDB; `thiscall(this, word)`, the word never read),
/// by the thread block's `Synchronize` word: 3 goes straight to the scene object; a reset object
/// (bit 6) clears its velocities and takes the scene's transform (slots 0xAC, 0xA8) and drops the
/// bit, unless the word is 2; an active one (bit 0) that is keyframed (slot 0xB4) takes the scene's
/// transform unless the word is 2, one that is not gives the body's transform to the scene
/// (slot 0xA4) unless the word is 1. Whatever did not return ends with the scene object's world
/// transform. The word and the flags are read again where the exe reads them again.
pub fn ni_update_world_data(e: &mut Engine, this: Ptr, _word: u32) {
    let me = this.addr();
    let synchronize = e.tls().wrapping_add(THREAD_SYNCHRONIZE_ARGUMENT);
    let flags_at = me.wrapping_add(0xc);
    let mode = e.mem.u32(synchronize);
    if mode != 3 {
        if e.mem.u8(flags_at) & 0x40 != 0 {
            if mode != 2 {
                e.vcall(me, SLOT_CLEAR_VELOCITIES, &[]);
                e.vcall(me, SLOT_TO_HAVOK, &[]);
                let flags = e.mem.u16(flags_at);
                e.mem.set_u16(flags_at, flags & 0xffbf);
                return;
            }
        } else if e.mem.u8(flags_at) & 1 != 0 {
            let keyframed = if crate::slot_target(e, me, SLOT_Q_KEYFRAME) == Q_KEYFRAME {
                typed_call!(FAMILY, Q_KEYFRAME, q_keyframe(e, this))
            } else {
                e.vcall(me, SLOT_Q_KEYFRAME, &[]).bool()
            };
            if keyframed {
                if e.mem.u32(synchronize) != 1 {
                    e.vcall(me, SLOT_TO_HAVOK, &[]);
                    return;
                }
            } else if e.mem.u32(synchronize) != 1 {
                e.vcall(me, SLOT_TO_NI, &[]);
                return;
            }
        }
    }
    update_scene_object(e, me);
}

// Typed from 00c659a0
/// `bhkCollisionObject::QKeyframe` (Xbox PDB; `thiscall`): false without a body; true when the body
/// has no Havok object or its motion type is 4 or 5 (keyframed or fixed).
pub fn q_keyframe(e: &mut Engine, this: Ptr) -> bool {
    let body = e.mem.u32(this.addr().wrapping_add(0x10));
    if body == 0 {
        return false;
    }
    let object = e.mem.u32(body.wrapping_add(8));
    object == 0 || matches!(e.mem.u8(object.wrapping_add(0xe8)), 4 | 5)
}
