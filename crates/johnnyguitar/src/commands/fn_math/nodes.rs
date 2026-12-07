//! `JG/functions/fn_math.cpp` (JohnnyGuitar NVSE 5.28), the commands on scene-graph nodes and
//! the projection that writes variables by name: the distance between two references' named
//! nodes (`Get3DDistanceBetweenNiNodes`), from an actor's last hit to its named node
//! (`Get3DDistanceFromHitToNiNode`), and `JGLegacyWorldToScreen`.

use super::{point_distance, set_var};
use crate::commands::fn_gamebryo::scene;
use crate::commands::{console_echo, Handlers};
use engine_core::prelude::*;
use nvse::commands::{arg_in_buffer, Read};
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (JG_LEGACY_WORLD_TO_SCREEN, jg_legacy_world_to_screen, None),
    (GET_3D_DISTANCE_BETWEEN_NI_NODES, get_3d_distance_between_ni_nodes, None),
    (GET_3D_DISTANCE_FROM_HIT_TO_NI_NODE, get_3d_distance_from_hit_to_ni_node, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const JG_LEGACY_WORLD_TO_SCREEN: u32 = 0x3100;
pub(crate) const GET_3D_DISTANCE_BETWEEN_NI_NODES: u32 = 0x3142;
pub(crate) const GET_3D_DISTANCE_FROM_HIT_TO_NI_NODE: u32 = 0x3144;

/// The node names' buffers (`MAX_PATH`) and the variable names' (`VAR_NAME_SIZE`, 64).
const MAX_PATH: usize = 260;
const VAR_NAME_SIZE: usize = 64;

/// `NiAVObject::m_kWorld.m_kTranslate` (+0x8C, three floats).
pub(crate) const WORLD_TRANSLATE: u32 = 0x8c;
/// `TESForm::IsActor` (vtable +0x100), `MobileObject::baseProcess` (+0x68),
/// `BaseProcess::GetHitData` (vtable +0x770) and `ActorHitData::impactPos` (+0x38, three floats).
const IS_ACTOR: u32 = 0x100;
pub(crate) const BASE_PROCESS: u32 = 0x68;
pub(crate) const GET_HIT_DATA: u32 = 0x770;
pub(crate) const IMPACT_POSITION: u32 = 0x38;

/// `Script::varList` (its head node at +0x4C; a node's data +0, next +4) and a `VariableInfo`'s
/// `idx` (+0) and `name` (a `BSStringT`: its text +0x18, its length +0x1C, 0xFFFF for one to be
/// measured).
const SCRIPT_VARS: u32 = 0x4c;
const VAR_NAME_TEXT: u32 = 0x18;
const VAR_NAME_LENGTH: u32 = 0x1c;
const MEASURED: u16 = 0xffff;

fn point(e: &Engine, at: u32) -> [f32; 3] {
    std::array::from_fn(|i| e.mem.f32(at + 4 * i as u32))
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_math.cpp:
// Cmd_Get3DDistanceBetweenNiNodes_Execute.
/// The distance between the first reference's node named by the first text and the second's
/// named by the second (their world positions, [`point_distance`]), echoed
/// `Get3DDistanceBetweenNiNodes >> %f` in the console; 0 when either node is not found.
fn get_3d_distance_between_ni_nodes(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let first = read.form(0);
    let second = read.form(1);
    let first_name = arg_in_buffer(e, &read, 2, MAX_PATH, "Get3DDistanceBetweenNiNodes");
    let second_name = arg_in_buffer(e, &read, 3, MAX_PATH, "Get3DDistanceBetweenNiNodes");
    if !read.ok {
        return handled(true);
    }
    let first = scene::ni_block(e, first, &first_name);
    let second = scene::ni_block(e, second, &second_name);
    if first == 0 || second == 0 {
        return handled(true);
    }
    let distance = point_distance(
        point(e, first + WORLD_TRANSLATE),
        point(e, second + WORLD_TRANSLATE),
    );
    a.set_result(e, f64::from(distance));
    console_echo(
        e,
        "Get3DDistanceBetweenNiNodes >> %f",
        &args![f64::from(distance)],
    );
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_math.cpp:
// Cmd_Get3DDistanceFromHitToNiNode_Execute.
/// The distance from the calling actor's last hit (its process's hit data's impact position) to
/// its node named by the text (its world position, [`point_distance`]). The result is left as
/// it was (5.28 does not zero it) for a failed read, a caller that is not an actor or has no
/// process, no hit data or no such node; nothing is echoed.
fn get_3d_distance_from_hit_to_ni_node(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    let name = arg_in_buffer(e, &read, 0, MAX_PATH, "Get3DDistanceFromHitToNiNode");
    let actor = a.this_obj;
    if !read.ok || actor == 0 || !e.vcall(actor, IS_ACTOR, &args![]).bool() {
        return handled(true);
    }
    let process = e.mem.u32(actor + BASE_PROCESS);
    if process == 0 {
        return handled(true);
    }
    let node = scene::ni_block(e, actor, &name);
    let hit = e.vcall(process, GET_HIT_DATA, &args![]).u32();
    if hit == 0 || node == 0 {
        return handled(true);
    }
    let distance = point_distance(
        point(e, node + WORLD_TRANSLATE),
        point(e, hit + IMPACT_POSITION),
    );
    a.set_result(e, f64::from(distance));
    handled(true)
}

/// A `BSStringT`'s text at `at` (its pointer, then its length; a length of 0xFFFF measured up to
/// the 0).
fn string_text(e: &Engine, at: u32) -> Vec<u8> {
    let text = e.mem.u32(at);
    let length = e.mem.u16(at + VAR_NAME_LENGTH - VAR_NAME_TEXT);
    if length == MEASURED {
        return e.mem.cstr(text);
    }
    let mut out = vec![0u8; usize::from(length)];
    if length != 0 {
        e.mem.read(text, &mut out);
    }
    out
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/misc/misc.cpp: setVarByName.
/// The first of the script's variables named `name` (case counts) that the event list holds set to
/// the value; nothing when none is. No script: nothing.
fn set_var_by_name(e: &mut Engine, script: u32, events: u32, name: &[u8], value: f32) {
    if script == 0 {
        return;
    }
    let mut node = script + SCRIPT_VARS;
    while node != 0 {
        let info = e.mem.u32(node);
        if info != 0 && string_text(e, info + VAR_NAME_TEXT) == name {
            let local = nvse::args::event_list_variable(e, events, e.mem.u32(info));
            if local != 0 {
                set_var(e, local, f64::from(value));
                return;
            }
        }
        node = e.mem.u32(node + 4);
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_math.cpp:
// Cmd_JGLegacyWorldToScreen_Execute.
/// `WorldToScreen` with the three variables given by name: the point (plus the reference's
/// position when one is given) projected with the camera copy
/// ([`crate::world_to_screen::project_point`]), 1 when on screen, else 0; the projected x, y, z
/// into the calling script's variables of those names ([`set_var_by_name`]). A failed read
/// writes nothing.
fn jg_legacy_world_to_screen(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let names: [Vec<u8>; 3] =
        std::array::from_fn(|i| arg_in_buffer(e, &read, i, VAR_NAME_SIZE, "JGLegacyWorldToScreen"));
    if !read.ok {
        return handled(true);
    }
    let p = [read.float(3, 0.0), read.float(4, 0.0), read.float(5, 0.0)];
    let handling = read.int(6, 0) as i32;
    let reference = read.form(7);
    let (on, out) = crate::world_to_screen::project_point(e, p, handling, reference);
    a.set_result(e, if on { 1.0 } else { 0.0 });
    for (name, v) in names.iter().zip(out) {
        set_var_by_name(e, a.script, a.event_list, name, v);
    }
    handled(true)
}

#[cfg(test)]
#[path = "nodes_tests.rs"]
mod tests;
