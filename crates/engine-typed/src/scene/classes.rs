//! The update slots of the scene graph's other classes, so the downward pass stays native across
//! them: the particle system's `UpdateWorldData`, `UpdateWorldBound`, selected pass and selective
//! flags (`00c1add0`, `00c1af60`, `00c1af20`, `00c1b020`) and its `GetRTTI` (`00c1b5b0`); the point,
//! directional and spot lights' `UpdateWorldData` (`00a7d7a0`, `00a75cb0`, `00a94d90`); the
//! multi-bound node's downward and upward passes and world bound (`00c3a5b0`, `00c3a5e0`,
//! `00c47250`) and its `GetRTTI` (`00c47650`); the temporary node manager's three passes and the
//! expiry walk they run first (`00c44e40`, `00c44e70`, `00c44ea0`, `00c44ed0`); the fade node's
//! `GetRTTI` (`00b4e1d0`).
//!
//! [`super::walk`] answers these slots in place when they hold exactly these bodies (none of them
//! is wrapped or patched by an extender). A multi-bound's shape (slot +0xa4) and a child's
//! `GetRTTI` (slot +8) stay calls through the vtable.
//!
//! Floats: the particle bound's scaling and the expiry's subtractions are each one operation on two
//! floats stored at once: plain `f32` gives the exe's float on the other threads' 53-bit word (53 >= 2 *
//! 24 + 2) and, on the main thread's 24-bit word, while the result is normal (the x87 keeps its wide
//! exponent where `f32` goes subnormal), as ADR-0014 accepts.

use super::{children, passes, walk, FAMILY};
use crate::culling::layout::{NiAVObject, NiBound, NiGeometry, NiNode, NiTransform};
use crate::{culling, dispatch, slot_target};
use engine_core::ptr::Ptr;
use engine_core::sync_direct::interlocked_decrement;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// An object's world bound block (+0x20), flags (+0x30), world transform (+0x68: rotation, then
/// the translation at +0x8c and the scale at +0x98).
const WORLD_BOUND: u32 = 0x20;
const FLAGS: u32 = 0x30;
const WORLD_ROTATION: u32 = 0x68;
const WORLD_TRANSLATION: u32 = 0x8c;
const WORLD_SCALE: u32 = 0x98;
/// A node's child array block (+0xa0) and size (+0xa6).
const CHILDREN_BASE: u32 = 0xa0;
const CHILDREN_SIZE: u32 = 0xa6;
/// The particle system's data (+0xb8, its bound at +0x10), world space flag (+0xc4), dynamic
/// bounds flag (+0xd9) and the unmodified world transform (+0xdc, 0xd words).
const PARTICLE_DATA: u32 = 0xb8;
const DATA_BOUND: u32 = 0x10;
const WORLD_SPACE: u32 = 0xc4;
const DYNAMIC_BOUNDS: u32 = 0xd9;
const UNMODIFIED_WORLD: u32 = 0xdc;
/// `NiPoint3::ZERO` and the identity rotation (`011a9448`) a world-space system takes.
const IDENTITY_ROTATION: u32 = 0x011a_9448;
/// The update data's flags: skip the particle systems (+5), the byte a skipped one sets (+6).
const DATA_SKIP_PARTICLES: u32 = 5;
const DATA_PARTICLES_SKIPPED: u32 = 6;
/// A light's revision (+0xa8); the directional light's world direction (+0xf0), the spot light's
/// (+0xfc).
const REVISION: u32 = 0xa8;
const DIRECTIONAL_DIRECTION: u32 = 0xf0;
const SPOT_DIRECTION: u32 = 0xfc;
/// The multi-bound node's multi-bound (+0xac; its shape at +0xc) and the shape's slot that sets a
/// world bound (+0xa4).
const MULTI_BOUND: u32 = 0xac;
const MULTI_BOUND_SHAPE: u32 = 0xc;
const SLOT_SHAPE_WORLD_BOUND: u32 = 0xa4;
/// The temporary node manager's last time (+0xac), a temporary node's time left (+0xac), the
/// temporary node's `NiRTTI` record (`01202e00`).
const MANAGER_TIME: u32 = 0xac;
const NODE_TIME: u32 = 0xac;
const TEMP_NODE_RTTI: u32 = 0x0120_2e00;
/// Slots: `GetRTTI` (+8), a node's detach by index with the hand-back (+0xec), `DeleteThis` (+4).
const SLOT_GET_RTTI: u32 = 8;
const SLOT_DETACH_CHILD_AT_OUT: u32 = 0xec;
const SLOT_DELETE_THIS: u32 = 4;
/// The classes' `NiRTTI` records.
const PARTICLE_SYSTEM_RTTI: u32 = 0x0120_24e0;
const MULTI_BOUND_NODE_RTTI: u32 = 0x0120_2e74;
const FADE_NODE_RTTI: u32 = 0x011f_9140;

/// Copies `count` words from `from` to `to`, first to last.
fn copy_words(e: &mut Engine, from: u32, to: u32, count: u32) {
    for i in 0..count {
        let word = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, word);
    }
}

/// A float moved through the x87 (`FLD`/`FSTP`): a signalling NaN arrives quiet.
#[inline(always)]
fn through_x87(e: &Engine, at: u32) -> u32 {
    x87_quiet_bits(e.mem.u32(at))
}

// ---- The particle system ----

// Typed from 00c1add0
/// `NiParticleSystem::UpdateWorldData` (`thiscall(this, data)`): `NiAVObject::UpdateWorldData`
/// (`00a68c60`), then the world transform (0xd words at +0x68) kept at +0xdc; a world-space system
/// (its flag read before the copy) then takes the zero translation and the identity rotation.
pub fn particles_world_data(e: &mut Engine, this: Ptr<NiAVObject>, data: u32) {
    typed_call!(
        culling::FAMILY,
        0x00a6_8c60,
        culling::update::update_world_data(e, this, data)
    );
    let t = this.addr();
    let world_space = e.mem.u8(t + WORLD_SPACE) != 0;
    copy_words(e, t + WORLD_ROTATION, t + UNMODIFIED_WORLD, 0xd);
    if world_space {
        copy_words(e, culling::POINT_ZERO, t + WORLD_TRANSLATION, 3);
        copy_words(e, IDENTITY_ROTATION, t + WORLD_ROTATION, 9);
    }
}

// Typed from 00c1af60
/// `NiParticleSystem::UpdateWorldBound` (`thiscall(this)`): `NiGeometry::UpdateWorldBound`
/// (`00a80710`); a world-space system's world bound then becomes its data's bound: with dynamic
/// bounds copied and its centre and radius times the world scale, otherwise the bound moved by the
/// unmodified world transform (`NiBound::Update`, `00a7fdd0`).
pub fn particles_world_bound(e: &mut Engine, this: Ptr<NiAVObject>) {
    let t = this.addr();
    typed_call!(
        culling::FAMILY,
        0x00a8_0710,
        culling::update::geometry_update_world_bound(e, this.cast::<NiGeometry>())
    );
    if e.mem.u8(t + WORLD_SPACE) == 0 {
        return;
    }
    let source = e.mem.u32(t + PARTICLE_DATA).wrapping_add(DATA_BOUND);
    let bound = e.mem.u32(t + WORLD_BOUND);
    if e.mem.u8(t + DYNAMIC_BOUNDS) == 0 {
        typed_call!(
            culling::FAMILY,
            0x00a7_fdd0,
            culling::update::bound_update(
                e,
                Ptr::<NiBound>::new(bound),
                Ptr::new(source),
                Ptr::<NiTransform>::new(t + UNMODIFIED_WORLD),
            )
        );
        return;
    }
    // The copy, in the exe's order of loads and stores (the radius through the x87).
    let x = e.mem.u32(source);
    let radius = through_x87(e, source + 0xc);
    e.mem.set_u32(bound, x);
    let y = e.mem.u32(source + 4);
    e.mem.set_u32(bound + 4, y);
    let z = e.mem.u32(source + 8);
    e.mem.set_u32(bound + 0xc, radius);
    e.mem.set_u32(bound + 8, z);
    // Then each word times the scale (read again for the radius), the bound block read again.
    let scale = f32::from_bits(through_x87(e, t + WORLD_SCALE));
    let bound = e.mem.u32(t + WORLD_BOUND);
    let x = e.mem.f32(bound) * scale;
    let y = e.mem.f32(bound + 4) * scale;
    let z = scale * e.mem.f32(bound + 8);
    let r = e.mem.f32(bound + 0xc) * e.mem.f32(t + WORLD_SCALE);
    e.mem.set_f32(bound, x);
    e.mem.set_f32(bound + 4, y);
    e.mem.set_f32(bound + 8, z);
    e.mem.set_f32(bound + 0xc, r);
}

// Typed from 00c1af20
/// The particle system's `UpdateSelectedDownwardPass` (`thiscall(this, data, flags)`): with the
/// data's byte +5 set only its byte +6 is set; otherwise, with flag bit 2, its `UpdateWorldData`
/// (+0xb8), then `NiAVObject`'s selected pass (`00a59fd0`) with both words.
pub fn particles_update_selected(e: &mut Engine, this: Ptr<NiAVObject>, data: Ptr, flags: u32) {
    let d = data.addr();
    if e.mem.u8(d + DATA_SKIP_PARTICLES) != 0 {
        e.mem.set_u8(d + DATA_PARTICLES_SKIPPED, 1);
        return;
    }
    if (e.mem.u32(this.addr() + FLAGS) >> 2) & 1 != 0 {
        walk::world_data(e, this, d);
    }
    typed_call!(
        FAMILY,
        0x00a5_9fd0,
        passes::object_update_selected(e, this, data, flags)
    );
}

// Typed from 00c1b020
/// `NiParticleSystem::SetSelectiveUpdateFlags` (`thiscall(this, selective, unused, rigid)`): the
/// first answer byte 1 and the third 0, then flag bit 1 from the first byte as read back, bits 2
/// and 3 set, and bit 4 from the third byte as read back.
pub fn particles_selective_flags(
    e: &mut Engine,
    this: Ptr<NiAVObject>,
    selective: Ptr,
    _unused: Ptr,
    rigid: Ptr,
) {
    e.mem.set_u8(selective.addr(), 1);
    e.mem.set_u8(rigid.addr(), 0);
    let at = this.addr() + FLAGS;
    let mut flags = e.mem.u32(at);
    if e.mem.u8(selective.addr()) != 0 {
        flags |= 2;
    } else {
        flags &= !2;
    }
    flags |= 0xc;
    e.mem.set_u32(at, flags);
    if e.mem.u8(rigid.addr()) != 0 {
        e.mem.set_u32(at, flags | 0x10);
    } else {
        e.mem.set_u32(at, flags & !0x10);
    }
}

// Typed from 00c1b5b0
/// `NiParticleSystem::GetRTTI`: the class's `NiRTTI` record (`012024e0`).
pub fn particles_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(PARTICLE_SYSTEM_RTTI)
}

// ---- The lights ----

// Typed from 00a7d7a0
/// `NiPointLight::UpdateWorldData` (`thiscall(this, data)`): `NiAVObject::UpdateWorldData`, then
/// the light's revision (+0xa8) up by one.
pub fn point_light_world_data(e: &mut Engine, this: Ptr<NiAVObject>, data: u32) {
    typed_call!(
        culling::FAMILY,
        0x00a6_8c60,
        culling::update::update_world_data(e, this, data)
    );
    let at = this.addr() + REVISION;
    let revision = e.mem.u32(at).wrapping_add(1);
    e.mem.set_u32(at, revision);
}

/// The world rotation's first column (+0x68, +0x74, +0x80) to `to`, each through the x87.
fn direction_from_rotation(e: &mut Engine, t: u32, to: u32) {
    for (i, from) in (0u32..).zip([0x68u32, 0x74, 0x80]) {
        let bits = through_x87(e, t + from);
        e.mem.set_u32(t + to + 4 * i, bits);
    }
}

// Typed from 00a75cb0
/// `NiDirectionalLight::UpdateWorldData` (`thiscall(this, data)`): `NiAVObject::UpdateWorldData`,
/// the world direction (+0xf0) from the world rotation's first column, the revision up by one.
pub fn directional_light_world_data(e: &mut Engine, this: Ptr<NiAVObject>, data: u32) {
    typed_call!(
        culling::FAMILY,
        0x00a6_8c60,
        culling::update::update_world_data(e, this, data)
    );
    let t = this.addr();
    direction_from_rotation(e, t, DIRECTIONAL_DIRECTION);
    let revision = e.mem.u32(t + REVISION).wrapping_add(1);
    e.mem.set_u32(t + REVISION, revision);
}

// Typed from 00a94d90
/// `NiSpotLight::UpdateWorldData` (`thiscall(this, data)`): the point light's (`00a7d7a0`), the
/// world direction (+0xfc) from the world rotation's first column, the revision up by one more.
pub fn spot_light_world_data(e: &mut Engine, this: Ptr<NiAVObject>, data: u32) {
    typed_call!(FAMILY, 0x00a7_d7a0, point_light_world_data(e, this, data));
    let t = this.addr();
    direction_from_rotation(e, t, SPOT_DIRECTION);
    let revision = e.mem.u32(t + REVISION).wrapping_add(1);
    e.mem.set_u32(t + REVISION, revision);
}

// ---- The multi-bound node ----

// Typed from 00c3a5b0
/// `BSMultiBoundNode::UpdateDownwardPass` (`thiscall(this, data, flags)`): `NiNode`'s pass
/// (`00a5dd70`) with both words, then the node's `UpdateWorldBound` (+0xbc).
pub fn multi_bound_update_downward(e: &mut Engine, this: Ptr<NiNode>, data: u32, flags: u32) {
    typed_call!(
        dispatch::FAMILY,
        0x00a5_dd70,
        dispatch::scene::update_downward(e, this, data, flags)
    );
    walk::world_bound(e, this.cast());
}

// Typed from 00c3a5e0
/// `BSMultiBoundNode::UpdateUpwardPass` (`thiscall(this)`): `NiNode`'s (`00a5db30`), then the
/// node's `UpdateWorldBound` (+0xbc).
pub fn multi_bound_update_upward(e: &mut Engine, this: Ptr<NiNode>) {
    typed_call!(
        FAMILY,
        0x00a5_db30,
        passes::node_update_upward(e, this.cast())
    );
    walk::world_bound(e, this.cast());
}

/// A child's world bound with a radius other than 0.0 (a NaN radius counts), or 0.
fn bound_with_radius(e: &Engine, child: u32) -> u32 {
    let bound = e.mem.u32(child + WORLD_BOUND);
    if bound != 0 && f32::from_bits(e.mem.u32(bound + 0xc)) != 0.0 {
        bound
    } else {
        0
    }
}

// Typed from 00c47250
/// `BSMultiBoundNode::UpdateWorldBound` (`thiscall(this)`): with a multi-bound that has a shape,
/// the bound is made sure of (`005467e0`) and the shape sets it (slot +0xa4). Otherwise the
/// radius is cleared (a bound held, flag 0x80000), the first child with a radius gives the bound
/// its centre and radius (after `005467e0`) and each later one is merged in (`NiBound::Merge`).
pub fn multi_bound_world_bound(e: &mut Engine, this: Ptr<NiNode>) {
    let t = this.addr();
    let multi_bound = e.mem.u32(t + MULTI_BOUND);
    if multi_bound != 0 {
        let shape = e.mem.u32(multi_bound + MULTI_BOUND_SHAPE);
        if shape != 0 {
            typed_call!(
                culling::FAMILY,
                0x0054_67e0,
                culling::update::ensure_world_bound(e, this.cast())
            );
            let bound = e.mem.u32(t + WORLD_BOUND);
            e.vcall(shape, SLOT_SHAPE_WORLD_BOUND, &args![bound]);
            return;
        }
    }
    let bound = e.mem.u32(t + WORLD_BOUND);
    if bound != 0 && e.mem.u32(t + FLAGS) & 0x8_0000 != 0 {
        e.mem.set_f32(bound + 0xc, 0.0);
    }
    let count = u32::from(e.mem.u16(t + CHILDREN_SIZE));
    let child_at = |e: &Engine, index: u32| {
        let base = e.mem.u32(t + CHILDREN_BASE);
        e.mem.u32(base.wrapping_add(4 * index))
    };
    let mut index = 0;
    while index < count {
        let child = child_at(e, index);
        index += 1;
        if child != 0 && bound_with_radius(e, child) != 0 {
            typed_call!(
                culling::FAMILY,
                0x0054_67e0,
                culling::update::ensure_world_bound(e, this.cast())
            );
            let source = e.mem.u32(child + WORLD_BOUND);
            let target = e.mem.u32(t + WORLD_BOUND);
            let radius = through_x87(e, source + 0xc);
            copy_words(e, source, target, 3);
            e.mem.set_u32(target + 0xc, radius);
            break;
        }
    }
    while index < count {
        let child = child_at(e, index);
        if child != 0 {
            let source = bound_with_radius(e, child);
            if source != 0 {
                let target = Ptr::<NiBound>::new(e.mem.u32(t + WORLD_BOUND));
                typed_call!(
                    culling::FAMILY,
                    0x00a7_f3f0,
                    culling::bound::merge(e, target, Ptr::new(source))
                );
            }
        }
        index += 1;
    }
}

// Typed from 00c47650
/// `BSMultiBoundNode::GetRTTI`: the class's `NiRTTI` record (`01202e74`).
pub fn multi_bound_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    MULTI_BOUND_NODE_RTTI
}

// ---- The temporary node manager ----

/// One reference fewer to `object`; at zero its `DeleteThis` (slot +4).
fn release(e: &mut Engine, object: u32) {
    if interlocked_decrement(e, object.wrapping_add(4)) == 0 {
        e.vcall(object, SLOT_DELETE_THIS, &args![]);
    }
}

/// Whether `child`'s class is the temporary node or derives from it: its `NiRTTI` (slot +8) and
/// each record's base (+4) compared with the temporary node's.
fn is_temp_node(e: &mut Engine, child: u32) -> bool {
    let mut rtti = e.vcall(child, SLOT_GET_RTTI, &args![]).u32();
    while rtti != 0 {
        if rtti == TEMP_NODE_RTTI {
            return true;
        }
        rtti = e.mem.u32(rtti + 4);
    }
    false
}

/// The time passed and each temporary node's time left: each one subtraction of two floats stored at
/// once, which plain `f32` gives on the 53-bit word (53 >= 2 * 24 + 2) and on the 24-bit word while
/// the result is normal (ADR-0014).
fn expire(e: &mut Engine, this: u32, time: u32, held: u32) {
    let previous = e.mem.u32(this + MANAGER_TIME);
    // FCOMP with 0.0, `TEST AH,0x44`: only an ordered equal keeps the stored time (a zero) as it is.
    let passed = if f32::from_bits(previous) == 0.0 {
        f32::from_bits(previous)
    } else {
        f32::from_bits(time) - f32::from_bits(previous)
    };
    e.mem.set_u32(this + MANAGER_TIME, time);
    let mut index = u32::from(e.mem.u16(this + CHILDREN_SIZE));
    while index != 0 {
        index -= 1;
        let base = e.mem.u32(this + CHILDREN_BASE);
        let child = e.mem.u32(base.wrapping_add(4 * index));
        if child == 0 || !is_temp_node(e, child) {
            continue;
        }
        let left = e.mem.f32(child + NODE_TIME) - passed;
        e.mem.set_f32(child + NODE_TIME, left);
        // Ordered compares only (`TEST AH,5` / `TEST AH,0x44`): a NaN neither clamps nor detaches.
        if f32::from_bits(e.mem.u32(child + NODE_TIME)) < 0.0 {
            e.mem.set_f32(child + NODE_TIME, 0.0);
        }
        if f32::from_bits(e.mem.u32(child + NODE_TIME)) == 0.0 {
            if slot_target(e, this, SLOT_DETACH_CHILD_AT_OUT) == 0x00a5_e690 {
                typed_call!(
                    FAMILY,
                    0x00a5_e690,
                    children::detach_child_at_out(e, Ptr::new(this), index, held)
                );
            } else {
                e.vcall(this, SLOT_DETACH_CHILD_AT_OUT, &args![index, held]);
            }
        }
    }
}

// Typed from 00c44ed0
/// `BSTempNodeManager::RemoveExpired` (`thiscall(this, time)`): the time passed is `time` less the
/// last time (or the last time itself while that is 0.0), and `time` becomes the last; then, from
/// the last child to the first, each temporary node's time left goes down by it (0.0 at the least)
/// and a node left with 0.0 is detached into a local pointer, which is let go at the end.
pub fn remove_expired(e: &mut Engine, this: Ptr<NiNode>, time: f32) {
    let t = this.addr();
    let time = x87_quiet_bits(time.to_bits());
    e.with_stack(4, |e, held| {
        let held = held.addr();
        e.mem.set_u32(held, 0);
        expire(e, t, time, held);
        let pointer = e.mem.u32(held);
        if pointer != 0 {
            release(e, pointer);
        }
    });
}

/// The time the update data starts with (its first float, through the x87).
fn data_time(e: &Engine, data: u32) -> f32 {
    f32::from_bits(through_x87(e, data))
}

// Typed from 00c44e40
/// `BSTempNodeManager::UpdateDownwardPass` (`thiscall(this, data, flags)`): `RemoveExpired` with
/// the data's time, then `NiNode`'s pass (`00a5dd70`).
pub fn temp_update_downward(e: &mut Engine, this: Ptr<NiNode>, data: u32, flags: u32) {
    let time = data_time(e, data);
    typed_call!(FAMILY, 0x00c4_4ed0, remove_expired(e, this, time));
    typed_call!(
        dispatch::FAMILY,
        0x00a5_dd70,
        dispatch::scene::update_downward(e, this, data, flags)
    );
}

// Typed from 00c44e70
/// `BSTempNodeManager::UpdateSelectedDownwardPass` (`thiscall(this, data, flags)`):
/// `RemoveExpired` with the data's time, then `NiNode`'s selected pass (`00a5ded0`).
pub fn temp_update_selected(e: &mut Engine, this: Ptr<NiNode>, data: u32, flags: u32) {
    let time = data_time(e, data);
    typed_call!(FAMILY, 0x00c4_4ed0, remove_expired(e, this, time));
    typed_call!(
        dispatch::FAMILY,
        0x00a5_ded0,
        dispatch::scene::update_selected_downward(e, this, data, flags)
    );
}

// Typed from 00c44ea0
/// `BSTempNodeManager::UpdateRigidDownwardPass` (`thiscall(this, data, flags)`): `RemoveExpired`
/// with the data's time, then `NiNode`'s rigid pass (`00a5e1f0`).
pub fn temp_update_rigid(e: &mut Engine, this: Ptr<NiNode>, data: u32, flags: u32) {
    let time = data_time(e, data);
    typed_call!(FAMILY, 0x00c4_4ed0, remove_expired(e, this, time));
    typed_call!(
        FAMILY,
        0x00a5_e1f0,
        passes::node_update_rigid(e, this, data, flags)
    );
}

// Typed from 00b4e1d0
/// `BSFadeNode::GetRTTI` (`thiscall(this)`): the class's `NiRTTI` record (`011f9140`).
pub fn fade_node_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    FADE_NODE_RTTI
}
