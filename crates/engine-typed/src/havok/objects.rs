//! The collision objects' world-data update, once a frame for every object with a collision object
//! (the scene's `NiAVObject::UpdateWorldData` hands its word to slot 0x90):
//! `bhkCollisionObject::UpdateWorldData`, the base `bhkNiCollisionObject::UpdateWorldData` it
//! continues in, and `bhkCollisionObject::QKeyframe`, which the base asks through slot 0xB4 (answered
//! here directly when the slot holds it). A collision object (Xbox PDB names) holds its scene object
//! at +8 (`m_pkSceneObject`), its flags at +0xC (`m_uFlags`: bit 0 `bActive`, bit 6 `bReset`) and
//! its body at +0x10 (`spWorldObject`), whose Havok object is at the body's +8 (its motion type the
//! byte +0xE8).

use super::FAMILY;
use crate::{culling, dispatch};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// The word `Synchronize` sets in the thread block (`+0x2C0`): 1 and 2 hold back one direction of
/// the transform exchange, 3 both.
const THREAD_SYNCHRONIZE_ARGUMENT: u32 = 0x2c0;
/// The base update's slots: `hktoNiTransform`, `NitohkTransform`, `ClearVelocities`, `QKeyframe`.
const SLOT_TO_NI: u32 = 0xa4;
const SLOT_TO_HAVOK: u32 = 0xa8;
const SLOT_CLEAR_VELOCITIES: u32 = 0xac;
const SLOT_Q_KEYFRAME: u32 = 0xb4;
/// `bhkCollisionObject::QKeyframe`, what slot 0xB4 holds for it.
const Q_KEYFRAME: u32 = 0x00c6_59a0;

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
    typed_call!(FAMILY, 0x00c6_b670, ni_update_world_data(e, this, word));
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
                typed_call!(FAMILY, 0x00c6_59a0, q_keyframe(e, this))
            } else {
                e.vcall(me, SLOT_Q_KEYFRAME, &[]).bool()
            };
            if keyframed {
                if e.mem.u32(synchronize) != 2 {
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

/// The hook told of a changed transform (`01267b68`), the byte that reports every transform as
/// changed (`01267b6c`), the rotation's (`01017d00`) and the translation's (`01013ea4`) tolerances.
const CHANGE_HOOK: u32 = 0x0126_7b68;
const ALWAYS_CHANGED: u32 = 0x0126_7b6c;
const ROTATION_TOLERANCE: u32 = 0x0101_7d00;
const TRANSLATION_TOLERANCE: u32 = 0x0101_3ea4;

fn copy_words(e: &mut Engine, from: u32, to: u32, count: u32) {
    for word in 0..count {
        let value = e.mem.u32(from.wrapping_add(4 * word));
        e.mem.set_u32(to.wrapping_add(4 * word), value);
    }
}

// Typed from 00c6bbb0
/// `bhkNiCollisionObject::SetTransform` (Xbox PDB; `thiscall(this, &transform)`, an `NiTransform`:
/// rotation +0, translation +0x24): nothing without a scene object (+8). With `bSetLocal` (flags
/// +0xC bit 3) the transform is first taken into the parent's space (the inverse of the parent's
/// world transform, `004b4880`, times it, `0062c250`) and becomes the scene object's local
/// rotation (+0x34) and translation (+0x58). The world transform (+0x68, +0x8C) is then replaced
/// unless nothing changed: the rotation within 0.001 row by row (`0049e2f0`) and the translation
/// within `01013ea4`, or always when the byte at `01267b6c` is set (flags 3). With `bNotify` (bit 2)
/// the hook at `01267b68`, if any, hears `(this, flags)`: 2 for the rotation, 1 for the
/// translation.
pub fn set_transform(e: &mut Engine, this: Ptr, transform: Ptr) {
    let me = this.addr();
    let scene = e.mem.u32(me.wrapping_add(8));
    if scene == 0 {
        return;
    }
    let t = transform.addr();
    if e.mem.u8(me.wrapping_add(0xc)) & 8 != 0 {
        let parent = e.mem.u32(scene.wrapping_add(0x18));
        e.with_stack(0x68, |e, area| {
            let local = area.addr();
            let source = if parent == 0 {
                t
            } else {
                let (from, inverse) = (Ptr::new(parent.wrapping_add(0x68)), Ptr::new(local));
                typed_call!(
                    dispatch::FAMILY,
                    0x004b_4880,
                    dispatch::math::invert_non_uniform(e, from, inverse)
                );
                let product = Ptr::new(local + 0x34);
                typed_call!(
                    dispatch::FAMILY,
                    0x0062_c250,
                    dispatch::math::compose(e, inverse, product, transform.cast())
                )
                .addr()
            };
            copy_words(e, source, local, 0xd);
            copy_words(e, local, scene.wrapping_add(0x34), 9);
            copy_words(e, local + 0x24, scene.wrapping_add(0x58), 3);
        });
    }
    let flags = if e.mem.u8(ALWAYS_CHANGED) != 0 {
        3
    } else {
        let tolerance = e.mem.f32(ROTATION_TOLERANCE);
        let world = Ptr::new(scene.wrapping_add(0x68));
        let mut flags = 0;
        if !typed_call!(
            FAMILY,
            0x00c6_b5f0,
            rotations_match(e, world, transform, tolerance)
        ) {
            flags = 2;
        }
        let tolerance = f32::from_bits(x87_quiet_bits(e.mem.u32(TRANSLATION_TOLERANCE)));
        let (here, there) = (
            Ptr::new(scene.wrapping_add(0x8c)),
            Ptr::new(t.wrapping_add(0x24)),
        );
        if !typed_call!(
            dispatch::FAMILY,
            0x0049_e2f0,
            dispatch::math::points_close(e, here, there, tolerance)
        ) {
            flags |= 1;
        }
        if flags == 0 {
            return;
        }
        flags
    };
    copy_words(e, t, scene.wrapping_add(0x68), 9);
    copy_words(e, t.wrapping_add(0x24), scene.wrapping_add(0x8c), 3);
    let hook = e.mem.u32(CHANGE_HOOK);
    if hook != 0 && e.mem.u8(me.wrapping_add(0xc)) & 4 != 0 {
        e.call(hook, &args![me, flags]);
    }
}

// Typed from 00c6b5f0
/// Whether two 3x3 rotations (rows of three floats) match row by row within `tolerance` (no map
/// name; cdecl `(a, b, tolerance)`): each row pair through `0049e2f0`, false at the first that
/// does not. Each row pair is first copied through the x87 to the stack (`b`'s row at +0, `a`'s at
/// +0xC), as the exe hands the copies on.
pub fn rotations_match(e: &mut Engine, a: Ptr, b: Ptr, tolerance: f32) -> bool {
    let tolerance = f32::from_bits(x87_quiet_bits(tolerance.to_bits()));
    e.with_stack(0x18, |e, rows| {
        let (row_b, row_a) = (rows.addr(), rows.addr() + 0xc);
        (0..3u32).all(|row| {
            for lane in 0..3u32 {
                let at = 12 * row + 4 * lane;
                let from_a = x87_quiet_bits(e.mem.u32(a.addr().wrapping_add(at)));
                e.mem.set_u32(row_a + 4 * lane, from_a);
                let from_b = x87_quiet_bits(e.mem.u32(b.addr().wrapping_add(at)));
                e.mem.set_u32(row_b + 4 * lane, from_b);
            }
            let (first, second) = (Ptr::new(row_a), Ptr::new(row_b));
            typed_call!(
                dispatch::FAMILY,
                0x0049_e2f0,
                dispatch::math::points_close(e, first, second, tolerance)
            )
        })
    })
}
