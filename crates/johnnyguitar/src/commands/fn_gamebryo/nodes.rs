//! `JG/functions/fn_gamebryo.cpp` (JohnnyGuitar NVSE 5.28), the node commands, each on an object
//! found by name under the calling reference's root (or the root itself): a switch node's child
//! index (`SetSwitchNodeIndex`, `GetSwitchNodeIndex`), the forced level of detail of every LOD
//! node (`SetNiLODLevel`, `GetNiLODLevel`), an update of a part of the scene graph
//! (`UpdateScenegraph`), an object's world bound (`GetNiBound`) and whether an animation
//! sequence is playing (`IsNiSequenceActive`).

use super::scene;
use crate::commands::{
    append_element, assign_array_result, console_echo, create_array, Element, Handlers,
};
use engine_core::prelude::*;
use nvse::commands::{arg_in_buffer, Read};
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (IS_NI_SEQUENCE_ACTIVE, is_ni_sequence_active, None),
    (SET_SWITCH_NODE_INDEX, set_switch_node_index, None),
    (GET_SWITCH_NODE_INDEX, get_switch_node_index, None),
    (SET_NI_LOD_LEVEL, set_ni_lod_level, None),
    (GET_NI_LOD_LEVEL, get_ni_lod_level, None),
    (UPDATE_SCENEGRAPH, update_scenegraph, None),
    (GET_NI_BOUND, get_ni_bound, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const IS_NI_SEQUENCE_ACTIVE: u32 = 0x3240;
pub(crate) const SET_SWITCH_NODE_INDEX: u32 = 0x3260;
pub(crate) const GET_SWITCH_NODE_INDEX: u32 = 0x3261;
pub(crate) const SET_NI_LOD_LEVEL: u32 = 0x3262;
pub(crate) const GET_NI_LOD_LEVEL: u32 = 0x3263;
pub(crate) const UPDATE_SCENEGRAPH: u32 = 0x3267;
pub(crate) const GET_NI_BOUND: u32 = 0x3268;

/// The names' buffers (`MAX_PATH`).
const MAX_PATH: usize = 260;

/// `NiSwitchNode::ms_RTTI` (`011F5EB4`), its `m_iIndex` (+0xB0), and the node's child count
/// (`m_kChildren.m_usSize`, +0xA6).
pub(crate) const NI_SWITCH_NODE_RTTI: u32 = 0x011f_5eb4;
pub(crate) const SWITCH_INDEX: u32 = 0xb0;
pub(crate) const CHILDREN_SIZE: u32 = 0xa6;

/// `NiLODNode::ms_iGlobalLOD` (`011ABDF4`, signed: below 0 none forced).
pub(crate) const GLOBAL_LOD: u32 = 0x011a_bdf4;

/// The updates (`NiAVObject::Update` `00A59C60`, `UpdateSelected` `00A59C90` and
/// `UpdateProperties` `00A5A040`, each `thiscall`; the virtual `UpdateControllers` +0x8C,
/// `UpdateWorldBound` +0xBC and `UpdateTransformAndBounds` +0xC0).
pub(crate) const UPDATE: u32 = 0x00a5_9c60;
pub(crate) const UPDATE_SELECTED: u32 = 0x00a5_9c90;
pub(crate) const UPDATE_PROPERTIES: u32 = 0x00a5_a040;
pub(crate) const UPDATE_CONTROLLERS: u32 = 0x8c;
pub(crate) const UPDATE_WORLD_BOUND: u32 = 0xbc;
pub(crate) const UPDATE_TRANSFORM_AND_BOUNDS: u32 = 0xc0;
/// `NiUpdateData`: the time (a float), whether to update controllers, whether in parallel, then
/// three flags that start false; 12 bytes.
const UPDATE_DATA_SIZE: u32 = 0xc;
/// JG's `NiUpdateType`: from 0 to below 10 (`InRange`).
const UPDATE_TYPES: i32 = 10;
/// `bhkNiCollisionObject::SyncMode`: both ways, to Havok, from Havok.
const SYNC_BOTH: u32 = 0;
const SYNC_TO_HAVOK: u32 = 1;
const SYNC_FROM_HAVOK: u32 = 2;

/// `NiAVObject::m_pWorldBound` (+0x20): the centre's three floats, then the radius.
pub(crate) const WORLD_BOUND: u32 = 0x20;

/// `NiControllerManager::ms_RTTI` (`011F36AC`); the manager's `m_kActiveSequences` (an
/// `NiTPrimitiveSet`: its base +0x44, its count +0x4C); a sequence's `sequenceName` (+8, an
/// `NiFixedString`) and `m_eState` (+0x44, 0 `INACTIVE`).
pub(crate) const NI_CONTROLLER_MANAGER_RTTI: u32 = 0x011f_36ac;
pub(crate) const ACTIVE_SEQUENCES: u32 = 0x44;
pub(crate) const ACTIVE_SEQUENCE_COUNT: u32 = 0x4c;
pub(crate) const SEQUENCE_NAME: u32 = 8;
pub(crate) const SEQUENCE_STATE: u32 = 0x44;

/// The object named under `root`, or the root itself for an empty name.
fn target(e: &mut Engine, root: u32, name: &[u8]) -> u32 {
    if name.is_empty() {
        root
    } else {
        scene::object_by_name(e, root, name)
    }
}

/// [`console_echo`] with each text on the stack, its address as the argument.
fn echo_texts(e: &mut Engine, format: &str, texts: &[&[u8]]) {
    let size: u32 = texts
        .iter()
        .map(|t| (t.len() as u32 + 1).next_multiple_of(4))
        .sum();
    e.with_stack(size.max(4), |e, block| {
        let mut at = block.addr();
        let mut words = Vec::new();
        for text in texts {
            e.mem.write(at, text);
            e.mem.set_u8(at + text.len() as u32, 0);
            words.push(at);
            at += (text.len() as u32 + 1).next_multiple_of(4);
        }
        console_echo(e, format, &words);
    });
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gamebryo.cpp:
// Cmd_SetSwitchNodeIndex_Execute, with JG/internal/netimmerse.h: NiSwitchNode::SetIndex.
/// The named object, when its class is `NiSwitchNode` itself (a node derived from it, such as an
/// `NiLODNode`, is not), shows child `index`: the index is kept only from -1 (none) to below the
/// child count; the result 1 either way. An empty name, no such object or another class: 0.
fn set_switch_node_index(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let name = arg_in_buffer(e, &read, 0, MAX_PATH, "SetSwitchNodeIndex");
    let index = read.int(1, 0) as i32;
    let first_person = read.int(2, 0) != 0;
    if !read.ok || name.is_empty() {
        return handled(true);
    }
    let root = scene::root(e, a.this_obj, first_person);
    let object = scene::object_by_name(e, root, &name);
    if object != 0 && scene::is_exact_kind_of(e, object, NI_SWITCH_NODE_RTTI) {
        let count = i32::from(e.mem.u16(object + CHILDREN_SIZE));
        if index >= -1 && index < count {
            e.mem.set_i32(object + SWITCH_INDEX, index);
        }
        a.set_result(e, 1.0);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gamebryo.cpp:
// Cmd_GetSwitchNodeIndex_Execute.
/// The child index the named `NiSwitchNode` (that class itself) shows (-1 none); 0 for an empty
/// name, no such object or another class.
fn get_switch_node_index(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let name = arg_in_buffer(e, &read, 0, MAX_PATH, "GetSwitchNodeIndex");
    let first_person = read.int(1, 0) != 0;
    if !read.ok || name.is_empty() {
        return handled(true);
    }
    let root = scene::root(e, a.this_obj, first_person);
    let object = scene::object_by_name(e, root, &name);
    if object != 0 && scene::is_exact_kind_of(e, object, NI_SWITCH_NODE_RTTI) {
        let index = e.mem.i32(object + SWITCH_INDEX);
        a.set_result(e, f64::from(index));
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gamebryo.cpp:
// Cmd_SetNiLODLevel_Execute.
/// The level of detail every LOD node is forced to (`ms_iGlobalLOD`; below 0 none) set to the
/// integer, and the result 1; a failed read: 0, nothing set.
fn set_ni_lod_level(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    if read.ok {
        let level = read.int(0, u32::MAX) as i32;
        e.mem.set_i32(GLOBAL_LOD, level);
        a.set_result(e, 1.0);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gamebryo.cpp:
// Cmd_GetNiLODLevel_Execute.
/// The forced level of detail (`ms_iGlobalLOD`, -1 when none is).
fn get_ni_lod_level(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let level = e.mem.i32(GLOBAL_LOD);
    a.set_result(e, f64::from(level));
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gamebryo.cpp:
// Cmd_UpdateScenegraph_Execute.
/// The named object (the root for no name) updated by type: 0 `Update`, 1 `UpdateSelected`, 2
/// `UpdateWorldBound`, 3 `UpdateTransformAndBounds`, 4 `UpdateProperties`, 5
/// `UpdateControllers`, 6 its render passes invalidated, 7 to 9 its collision synchronised with
/// Havok both ways, to it, from it. The updates take an `NiUpdateData` of the time (0 when not
/// given), whether to update controllers and whether the game wants 3D work queued (the last
/// four types are queued then); the result 1. A type out of range, no root or no such object: 0.
fn update_scenegraph(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let kind = read.int(0, u32::MAX) as i32;
    let time = read.float(1, f32::MAX);
    let update_controllers = read.int(2, 0) != 0;
    let name = arg_in_buffer(e, &read, 3, MAX_PATH, "UpdateScenegraph");
    let first_person = read.int(4, 0) != 0;
    if !read.ok || !(0..UPDATE_TYPES).contains(&kind) {
        return handled(true);
    }
    let root = scene::root(e, a.this_obj, first_person);
    let object = target(e, root, &name);
    if object == 0 {
        return handled(true);
    }
    let queue = crate::systems::task_queue::should_queue_3d_task(e);
    let time = if time != f32::MAX { time } else { 0.0 };
    e.with_stack(UPDATE_DATA_SIZE, |e, data| {
        let data = data.addr();
        e.mem.set_f32(data, time);
        e.mem.set_u8(data + 4, u8::from(update_controllers));
        e.mem.set_u8(data + 5, u8::from(queue));
        e.mem.set_u8(data + 6, 0);
        e.mem.set_u8(data + 7, 0);
        e.mem.set_u8(data + 8, 0);
        match kind {
            0 => {
                e.call(UPDATE, &args![object, data]);
            }
            1 => {
                e.call(UPDATE_SELECTED, &args![object, data]);
            }
            2 => {
                e.vcall(object, UPDATE_WORLD_BOUND, &args![]);
            }
            3 => {
                e.vcall(object, UPDATE_TRANSFORM_AND_BOUNDS, &args![data]);
            }
            4 => {
                e.call(UPDATE_PROPERTIES, &args![object]);
            }
            5 => {
                e.vcall(object, UPDATE_CONTROLLERS, &args![data]);
            }
            6 => scene::invalidate_render_passes(e, object, queue),
            7 => scene::synchronize_havok(e, object, SYNC_BOTH, queue),
            8 => scene::synchronize_havok(e, object, SYNC_TO_HAVOK, queue),
            _ => scene::synchronize_havok(e, object, SYNC_FROM_HAVOK, queue),
        }
    });
    a.set_result(e, 1.0);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gamebryo.cpp:
// Cmd_GetNiBound_Execute.
/// A new array of the named object's (the root's for no name) world bound: its centre's x, y and
/// z and its radius. A failed read, no such object or one without a bound: four zeros.
fn get_ni_bound(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let name = arg_in_buffer(e, &read, 0, MAX_PATH, "GetNiBound");
    let first_person = read.int(1, 0) != 0;
    let mut bound = [0.0f32; 4];
    if read.ok {
        let root = scene::root(e, a.this_obj, first_person);
        let object = target(e, root, &name);
        let at = if object != 0 {
            e.mem.u32(object + WORLD_BOUND)
        } else {
            0
        };
        if at != 0 {
            bound = std::array::from_fn(|i| e.mem.f32(at + 4 * i as u32));
        }
    }
    let array = create_array(e, a.script);
    for v in bound {
        append_element(e, array, Element::Number(f64::from(v)));
    }
    assign_array_result(e, &a, array);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/netimmerse.h:
// NiControllerManager::IsSequenceActive.
/// Whether the manager's active sequence named `name` (the first whose `NiFixedString` is the
/// name's) is in any state but inactive; false when none is named so.
fn is_sequence_active(e: &mut Engine, manager: u32, name: &[u8]) -> bool {
    scene::with_fixed_string(e, name, |e, fixed| {
        let handle = e.mem.u32(fixed);
        let base = e.mem.u32(manager + ACTIVE_SEQUENCES);
        let count = e.mem.u32(manager + ACTIVE_SEQUENCE_COUNT);
        for i in 0..count {
            let sequence = e.mem.u32(base + 4 * i);
            if sequence != 0 && e.mem.u32(sequence + SEQUENCE_NAME) == handle {
                return e.mem.u32(sequence + SEQUENCE_STATE) != 0;
            }
        }
        false
    })
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gamebryo.cpp:
// Cmd_IsNiSequenceActive_Execute.
/// Whether the sequence named is playing on the named object's (the root's for no name)
/// controller manager (1 or 0), echoed `IsNiSequenceActive >> name: true` (or `false`). An empty
/// sequence name: 0 and nothing printed. No root, no such object or no manager: 0, and the
/// console told `Root node not found`, `Block not found: name` or `Controller not found`.
fn is_ni_sequence_active(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let sequence = arg_in_buffer(e, &read, 0, MAX_PATH, "IsNiSequenceActive");
    let name = arg_in_buffer(e, &read, 1, MAX_PATH, "IsNiSequenceActive");
    let first_person = read.int(2, 0) != 0;
    if !read.ok || sequence.is_empty() {
        return handled(true);
    }
    let root = scene::root(e, a.this_obj, first_person);
    if root == 0 {
        console_echo(e, "Root node not found", &[]);
        return handled(true);
    }
    let object = target(e, root, &name);
    if object == 0 {
        echo_texts(e, "Block not found: %s", &[&name]);
        return handled(true);
    }
    let manager = scene::controller(e, object, NI_CONTROLLER_MANAGER_RTTI);
    if manager == 0 {
        console_echo(e, "Controller not found", &[]);
        return handled(true);
    }
    let active = is_sequence_active(e, manager, &sequence);
    a.set_result(e, if active { 1.0 } else { 0.0 });
    let answer: &[u8] = if active { b"true" } else { b"false" };
    echo_texts(e, "IsNiSequenceActive >> %s: %s", &[&sequence, answer]);
    handled(true)
}

#[cfg(test)]
#[path = "nodes_tests.rs"]
mod tests;
