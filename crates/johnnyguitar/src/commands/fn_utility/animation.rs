//! `JG/functions/fn_utility.cpp` (JohnnyGuitar NVSE 5.28), the animation and physics commands: the
//! group a reference's animation sequence plays (`GetSequenceAnimGroup`), an actor's idle cleared
//! (`RefreshIdle`), and the linear velocity of a block's rigid body written into three script
//! variables named by the script (`GetLinearVelocity`).

use crate::commands::fn_gamebryo::scene::with_fixed_string;
use crate::commands::Handlers;
use engine_core::prelude::*;
use nvse::commands::{arg_in_buffer, Read};
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (GET_LINEAR_VELOCITY, get_linear_velocity, None),
    (GET_SEQUENCE_ANIM_GROUP, get_sequence_anim_group, None),
    (REFRESH_IDLE, refresh_idle, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const GET_LINEAR_VELOCITY: u32 = 0x3146;
pub(crate) const GET_SEQUENCE_ANIM_GROUP: u32 = 0x316f;
pub(crate) const REFRESH_IDLE: u32 = 0x3183;

/// `TESObjectREFR::GetAnimation` (vtable +0x1E4, entry 0x79) and `TESObjectREFR::Get3D` (vtable
/// +0x1D0, entry 0x74), both taking only `this`.
const GET_ANIMATION: u32 = 0x1e4;
const GET_3D: u32 = 0x1d0;

// ---- GetSequenceAnimGroup ----

/// `Animation` (JG's `AnimData`): `groupIDs[8]` (+0x4C, 16 bits each) and `animSequence[8]`
/// (+0xE0), the two arrays the constructor (`0048F810`) clears.
const ANIM_GROUP_IDS: u32 = 0x4c;
const ANIM_SEQUENCES: u32 = 0xe0;
const SEQUENCE_COUNT: u32 = 8;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_utility.cpp:
// Cmd_GetSequenceAnimGroup_Execute.
/// The group of the calling reference's animation sequence `0..8` (the low byte of its
/// `groupIDs` entry) when that sequence is playing; -1 for a failed read, an index of 8 or more,
/// no animation, or no sequence in that place. No calling reference (5.28 calls through it
/// unchecked) answers -1 too.
fn get_sequence_anim_group(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, -1.0);
    let read = Read::of(e, &a);
    let sequence = read.int(0, 0);
    if read.ok && sequence < SEQUENCE_COUNT && a.this_obj != 0 {
        let animation = e.vcall(a.this_obj, GET_ANIMATION, &args![]).u32();
        if animation != 0 && e.mem.u32(animation + ANIM_SEQUENCES + sequence * 4) != 0 {
            let group = e.mem.u16(animation + ANIM_GROUP_IDS + sequence * 2) & 0xff;
            a.set_result(e, f64::from(group));
        }
    }
    handled(true)
}

// ---- RefreshIdle ----

/// `MobileObject::baseProcess` (+0x68) and the process's `ResetQueuedIdleFlags` (vtable +0x61C,
/// entry 0x187), `GetIdleForm350` (+0x718, entry 0x1C6) and `SetIdleForm350` (+0x71C, entry
/// 0x1C7, the idle).
const BASE_PROCESS: u32 = 0x68;
const RESET_QUEUED_IDLE_FLAGS: u32 = 0x61c;
const GET_IDLE_FORM_350: u32 = 0x718;
const SET_IDLE_FORM_350: u32 = 0x71c;
/// `Animation::SpecialIdleFree` (`00498910`, `thiscall`: free the queued idle, at once).
const SPECIAL_IDLE_FREE: u32 = 0x0049_8910;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_utility.cpp:
// Cmd_RefreshIdle_Execute.
/// For a calling actor whose process holds an idle (`GetIdleForm350`): its queued idle flags
/// reset, its idle set to none and, with a nonzero argument, its animation's special idles freed
/// (`SpecialIdleFree(1, 1)`); the result 1. The result 0 and nothing done for no calling
/// reference, one that is not an actor, or no idle. The argument is optional (0) and a failed
/// read is not checked. An actor without a process (5.28 calls through it unchecked) counts as
/// one without an idle; no animation (5.28 frees through it unchecked) frees nothing.
fn refresh_idle(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let stop_anim = read.int(0, 0);
    let actor = a.this_obj;
    if actor == 0 || !e.vcall(actor, nvse::vtable::IS_ACTOR, &args![]).bool() {
        return handled(true);
    }
    let process = e.mem.u32(actor + BASE_PROCESS);
    if process == 0 || e.vcall(process, GET_IDLE_FORM_350, &args![]).u32() == 0 {
        return handled(true);
    }
    e.vcall(process, RESET_QUEUED_IDLE_FLAGS, &args![]);
    e.vcall(process, SET_IDLE_FORM_350, &args![0u32]);
    if stop_anim > 0 {
        let animation = e.vcall(actor, GET_ANIMATION, &args![]).u32();
        if animation != 0 {
            e.call(SPECIAL_IDLE_FREE, &args![animation, 1u32, 1u32]);
        }
    }
    a.set_result(e, 1.0);
    handled(true)
}

// ---- GetLinearVelocity ----

/// The buffers 5.28 reads the arguments into: the node name's (`MAX_PATH`) and each variable
/// name's (`VAR_NAME_SIZE`, `JG/misc/misc.h`).
const MAX_PATH: usize = 260;
const VAR_NAME_SIZE: usize = 64;
/// `NiAVObject::GetObjectByName` (vtable +0x9C, the `NiFixedString`'s address) and
/// `NiObject::IsNode` (vtable +0xC: the object when it is a node, else null).
const GET_OBJECT_BY_NAME: u32 = 0x9c;
const IS_NODE: u32 = 0xc;
/// `NiAVObject::m_spCollisionObject` (+0x1C), `bhkNiCollisionObject::worldObj` (+0x10) and
/// `bhkRefObject::refObject` (+8, the `hkpRigidBody`).
const COLLISION_OBJECT: u32 = 0x1c;
const WORLD_OBJECT: u32 = 0x10;
const REF_OBJECT: u32 = 8;
/// `hkpRigidBody::motion` (+0xE0): its type (byte, +0xE8) and `linVelocity` (+0x1B0, x, y, z
/// floats).
const MOTION_TYPE: u32 = 0xe8;
const LIN_VELOCITY: u32 = 0x1b0;
/// `Script::varList` (+0x4C, a `tList<VariableInfo>` whose head node is in the script),
/// `VariableInfo::idx` (+0) and `name` (+0x18: `pString`, then `usLength` (16 bits) at +0x1C),
/// and `ScriptLocal::data` (+8, a `double`).
const SCRIPT_VAR_LIST: u32 = 0x4c;
const VAR_INFO_INDEX: u32 = 0;
const VAR_INFO_NAME: u32 = 0x18;
const VAR_INFO_NAME_LENGTH: u32 = 0x1c;
const LOCAL_DATA: u32 = 8;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_utility.cpp:
// Cmd_GetLinearVelocity_Execute.
/// The linear velocity of the rigid body under the calling reference's node named by the first
/// argument ([`rigid_body`]) written, x, y and z, into the script variables the other three name
/// ([`set_var_by_name`]). Nothing written for a failed read or no such body; the result is never
/// set. No calling reference (5.28 calls through it unchecked) writes nothing.
fn get_linear_velocity(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    let node = arg_in_buffer(e, &read, 0, MAX_PATH, "GetLinearVelocity");
    let names = {
        let e: &Engine = e;
        [1, 2, 3].map(|i| arg_in_buffer(e, &read, i, VAR_NAME_SIZE, "GetLinearVelocity"))
    };
    if !read.ok || a.this_obj == 0 {
        return handled(true);
    }
    let body = rigid_body(e, a.this_obj, &node);
    if body != 0 {
        for (i, name) in names.iter().enumerate() {
            let value = e.mem.f32(body + LIN_VELOCITY + 4 * i as u32);
            set_var_by_name(e, a.script, a.event_list, name, value);
        }
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), nvse/nvse/GameObjects.cpp:
// TESObjectREFR::GetRigidBody.
/// The rigid body of the node named `name` under the reference's 3D ([`node_named`]): its
/// collision object's world object's Havok object, when that body's motion type is 2, 3 or 6;
/// else 0. A world object without a Havok object (5.28 reads through it unchecked) is none.
fn rigid_body(e: &mut Engine, refr: u32, name: &[u8]) -> u32 {
    let root = e.vcall(refr, GET_3D, &args![]).u32();
    if root == 0 {
        return 0;
    }
    let node = node_named(e, root, name);
    if node == 0 {
        return 0;
    }
    let collision = e.mem.u32(node + COLLISION_OBJECT);
    if collision == 0 {
        return 0;
    }
    let world = e.mem.u32(collision + WORLD_OBJECT);
    if world == 0 {
        return 0;
    }
    let body = e.mem.u32(world + REF_OBJECT);
    if body == 0 {
        return 0;
    }
    match e.mem.u8(body + MOTION_TYPE) {
        2 | 3 | 6 => body,
        _ => 0,
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/netimmerse.cpp: NiNode::GetNode
// and NiNode::GetBlock.
/// The node named `name` under `root`: the root's `GetObjectByName` asked with a temporary
/// `NiFixedString` ([`with_fixed_string`]), and the object found kept only when it is a node
/// (`IsNode`).
fn node_named(e: &mut Engine, root: u32, name: &[u8]) -> u32 {
    let found = with_fixed_string(e, name, |e, text| {
        e.vcall(root, GET_OBJECT_BY_NAME, &args![text]).u32()
    });
    if found == 0 {
        return 0;
    }
    e.vcall(found, IS_NODE, &args![]).u32()
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/misc/misc.cpp: setVarByName.
/// The script's variables in order: the first whose name is `name` (its `usLength` bytes, the
/// whole text for a length of 0xFFFF) and whose local the event list holds gets `value` there; a
/// variable of that name without a local is passed over. A name no variable has changes nothing.
fn set_var_by_name(e: &mut Engine, script: u32, event_list: u32, name: &[u8], value: f32) {
    let mut node = script + SCRIPT_VAR_LIST;
    while node != 0 {
        let info = e.mem.u32(node);
        if info != 0 && variable_name(e, info) == name {
            let index = e.mem.u32(info + VAR_INFO_INDEX);
            let local = nvse::args::event_list_variable(e, event_list, index);
            if local != 0 {
                e.mem.set_f64(local + LOCAL_DATA, f64::from(value));
                return;
            }
        }
        node = e.mem.u32(node + 4);
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/Game/Bethesda/BSStringT.inl:
// BSStringT::GetLength.
/// A variable's name as 5.28 views it: `usLength` bytes of its text, or the text up to its 0 for
/// a length of 0xFFFF. A null text (5.28 views it unchecked) is the empty name.
fn variable_name(e: &Engine, info: u32) -> Vec<u8> {
    let text = e.mem.u32(info + VAR_INFO_NAME);
    let length = e.mem.u16(info + VAR_INFO_NAME_LENGTH);
    if text == 0 {
        return Vec::new();
    }
    if length == u16::MAX {
        return nvse::table::guest_text(e, text);
    }
    let mut out = vec![0; usize::from(length)];
    e.mem.read(text, &mut out);
    out
}

#[cfg(test)]
#[path = "animation_tests.rs"]
mod tests;
