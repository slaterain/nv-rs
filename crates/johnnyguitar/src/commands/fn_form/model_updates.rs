//! `JG/functions/fn_form.cpp` (JohnnyGuitar NVSE 5.28): the commands that rebuild a model, done
//! at once or queued for the main thread on JohnnyGuitar's task queue
//! ([`crate::systems::task_queue`]): a reference's 3D by flags (`Update3DAlt`) and a land remapped
//! to another world space's cell, reloaded where it now reads its vertices (`RemapLand`,
//! [`crate::systems::land_remapping`]).

use super::super::{console_echo, Handlers};
use super::references::update_3d;
use crate::systems::form_id;
use crate::systems::land_remapping::{
    self, FORM_BY_ID, FORM_TYPE, LAND_FLAGS, LAND_LOADED, TYPE_LAND,
};
use crate::systems::task_queue::{self, QueuedTask};
use engine_core::prelude::*;
use nvse::args::f64_to_i32;
use nvse::commands::Read;
use nvse::vtable::IS_ACTOR;
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (UPDATE_3D_ALT, update_3d_alt, None),
    (REMAP_LAND, remap_land, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const UPDATE_3D_ALT: u32 = 0x326d;
pub(crate) const REMAP_LAND: u32 = 0x3273;

// ---- Update3DAlt ----

/// `UPDATE3D_FLAGS_EX`: the model, the skin, the head, the face, the scale, the lights, the
/// position.
pub(crate) const UPDATE_MODEL: u32 = 1 << 0;
pub(crate) const UPDATE_SCALE: u32 = 1 << 4;
pub(crate) const UPDATE_LIGHTS: u32 = 1 << 5;
pub(crate) const UPDATE_POS: u32 = 1 << 6;

/// `TESForm::uiFormFlags` (+8) and its `STILL_LOADING` bit.
const FORM_FLAGS: u32 = 8;
const STILL_LOADING: u32 = 1 << 21;
/// A reference's `renderState` (+0x64) and its `rootNode` (+0x14) (`Get3DSimple`), its `scale`
/// (+0x3C, `GetRawScale`); an actor's `baseProcess` (+0x68).
const REFR_RENDER_STATE: u32 = 0x64;
const RENDER_STATE_ROOT: u32 = 0x14;
const REFR_SCALE: u32 = 0x3c;
const ACTOR_BASE_PROCESS: u32 = 0x68;
/// `TESObjectREFR::IsCreature` (vtable +0x21C); `BaseProcess::Update3DModel` (+0x464, the actor)
/// and `Set3DUpdateFlag` (+0x468, the flags' byte); `NiObject::IsFadeNode` (+0x10).
const IS_CREATURE: u32 = 0x21c;
const PROCESS_UPDATE_3D_MODEL: u32 = 0x464;
const PROCESS_SET_3D_UPDATE_FLAG: u32 = 0x468;
const IS_FADE_NODE: u32 = 0x10;

/// The game functions `RefreshReferenceModel` calls (`thiscall`): `IOManager::LoadQueuedPriority`
/// (00456520) on the `IOManager` (`0x1202D98`), `BSFadeNode::TurnFadeNodeOn` (00476AB0),
/// `TESObjectREFR::SetScale` (00567490, the scale), `ShadowSceneNode::UpdateObjectLighting`
/// (00B5D9F0: the object, whether only the active lights) on the world's shadow scene node
/// (`BSShaderManager::GetShadowSceneNode(WORLD)`, the first of `0x11F91C8`) and
/// `TESObjectREFR::Update3DPosition` (00562020).
const IO_MANAGER: u32 = 0x0120_2d98;
const IO_LOAD_QUEUED_PRIORITY: u32 = 0x0045_6520;
const TURN_FADE_NODE_ON: u32 = 0x0047_6ab0;
const REFR_SET_SCALE: u32 = 0x0056_7490;
const SHADOW_SCENE_NODES: u32 = 0x011f_91c8;
const UPDATE_OBJECT_LIGHTING: u32 = 0x00b5_d9f0;
const REFR_UPDATE_3D_POSITION: u32 = 0x0056_2020;

/// The reference's 3D root (`Get3DSimple`): its render state's root, none without a render state.
fn root_3d(e: &Engine, reference: u32) -> u32 {
    let state = e.mem.u32(reference + REFR_RENDER_STATE);
    if state == 0 {
        0
    } else {
        e.mem.u32(state + RENDER_STATE_ROOT)
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// RefreshReferenceModel.
/// The reference's 3D refreshed by `flags`: the model (`Update3D`, the queued loads at priority
/// taken, a fade node turned on), the scale (set again to its own), the lights (its root lit
/// again by the world's shadow scene node), the position.
pub(crate) fn refresh_reference_model(e: &mut Engine, reference: u32, flags: u32) {
    if flags & UPDATE_MODEL != 0 {
        update_3d(e, reference);
        let io = e.mem.u32(IO_MANAGER);
        e.call(IO_LOAD_QUEUED_PRIORITY, &args![io]);
        let root = root_3d(e, reference);
        if root != 0 && e.vcall(root, IS_FADE_NODE, &args![]).u32() != 0 {
            e.call(TURN_FADE_NODE_ON, &args![root]);
        }
    }
    if flags & UPDATE_SCALE != 0 {
        let scale = e.mem.f32(reference + REFR_SCALE);
        e.call(REFR_SET_SCALE, &args![reference, scale]);
    }
    if flags & UPDATE_LIGHTS != 0 {
        let node = e.mem.u32(SHADOW_SCENE_NODES);
        let root = root_3d(e, reference);
        e.call(UPDATE_OBJECT_LIGHTING, &args![node, root, 0u32]);
    }
    if flags & UPDATE_POS != 0 {
        e.call(REFR_UPDATE_3D_POSITION, &args![reference]);
    }
}

/// `TESForm::IsReference` (+0xF0).
const IS_REFERENCE: u32 = 0xf0;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp: RequestModelUpdate's
// queued task.
/// The queued refresh (words: the reference's form id, the flags): the form with that id now
/// (`GetFormByNumericID`) refreshed when it is a reference; nothing when no form has that id any
/// more or it is no reference.
fn refresh_task(e: &mut Engine, task: &QueuedTask) {
    let reference = e.call(FORM_BY_ID, &args![task.items[0]]).u32();
    if reference != 0 && e.vcall(reference, IS_REFERENCE, &args![]).bool() {
        refresh_reference_model(e, reference, task.items[1]);
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp: RequestModelUpdate.
/// The reference's refresh by `flags`, queued for the main thread when `queue`, else done now.
/// JohnnyGuitar's task holds the reference's `JohnnyExtraData` (xNVSE's form extra data, with a
/// count the task takes) and refreshes its owner when it runs, so a reference destroyed before
/// then is never touched. Here the task holds the reference's form id and looks it up when it
/// runs, as the game's form map has it then: a reference destroyed meanwhile is out of the map and
/// skipped, never reached through its freed address.
pub(crate) fn request_model_update(e: &mut Engine, reference: u32, flags: u32, queue: bool) {
    if queue {
        let mut task = QueuedTask::new(refresh_task);
        task.items[0] = form_id(e, reference);
        task.items[1] = flags;
        task_queue::queue_task(e, task);
    } else {
        refresh_reference_model(e, reference, flags);
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_Update3DAlt_Execute.
/// The calling reference's 3D updated by the flags, queued when the game says 3D work must be
/// ([`task_queue::should_queue_3d_task`]): an actor's through its process (its update flags set,
/// its model updated now unless queued, the lights and position refreshed as for any reference),
/// a creature's and any other reference's refreshed here; the result 1. No flags, no 3D or a
/// reference still loading: nothing, the result 0. An actor without a process: nothing, the
/// result 1. No calling reference: the result 0 (5.28 reads its 3D unchecked).
fn update_3d_alt(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let flags = read.int(0, 0);
    let this = a.this_obj;
    if !read.ok || flags == 0 || this == 0 {
        return handled(true);
    }
    if root_3d(e, this) == 0 || e.mem.u32(this + FORM_FLAGS) & STILL_LOADING != 0 {
        return handled(true);
    }
    let queue = task_queue::should_queue_3d_task(e);
    if e.vcall(this, IS_ACTOR, &args![]).bool() {
        let process = e.mem.u32(this + ACTOR_BASE_PROCESS);
        if process != 0 {
            if e.vcall(this, IS_CREATURE, &args![]).bool() {
                request_model_update(e, this, flags, queue);
            } else {
                e.vcall(process, PROCESS_SET_3D_UPDATE_FLAG, &args![flags & 0xff]);
                if !queue {
                    e.vcall(process, PROCESS_UPDATE_3D_MODEL, &args![this]);
                }
                let custom = flags & (UPDATE_LIGHTS | UPDATE_POS);
                if custom != 0 {
                    request_model_update(e, this, custom, queue);
                }
            }
        }
    } else {
        request_model_update(e, this, flags, queue);
    }
    a.set_result(e, 1.0);
    handled(true)
}

// ---- RemapLand ----

/// `TESWorldSpace::kMinCoords` (+0xA0) and `kMaxCoords` (+0xA8): two floats each, X then Y.
const WORLD_MIN_COORDS: u32 = 0xa0;
const WORLD_MAX_COORDS: u32 = 0xa8;

/// A world space's bound in cells: `int32_t(coordinate) >> 12`.
fn cell_of(e: &Engine, at: u32) -> i32 {
    f64_to_i32(f64::from(e.mem.f32(at))) >> 12
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp: Cmd_RemapLand_Execute's
// queued task.
/// The queued reload (words: the land's form id): the form with that id, when there is one,
/// reloaded ([`land_remapping::reload_model`]).
fn reload_task(e: &mut Engine, task: &QueuedTask) {
    let land = e.call(FORM_BY_ID, &args![task.items[0]]).u32();
    if land != 0 {
        land_remapping::reload_model(e, land, true);
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_RemapLand_Execute.
/// The land with the form id given remapped to the world space's cell (its coordinates within the
/// world space's bounds, in cells), or its remap taken away without a world space; a loaded land
/// reloaded on the main thread at the next frame; the result 1. A form of that id that is not a
/// land, or coordinates out of the world space's bounds: a console line, nothing changed, the
/// result 0. The coordinates are kept as 16-bit numbers.
fn remap_land(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    if !read.ok {
        return handled(true);
    }
    let land_id = read.int(0, 0);
    let world = read.form(1);
    let x = read.int(2, i32::MAX as u32) as i32;
    let y = read.int(3, i32::MAX as u32) as i32;
    if world != 0 {
        let min_x = cell_of(e, world + WORLD_MIN_COORDS);
        let min_y = cell_of(e, world + WORLD_MIN_COORDS + 4);
        let max_x = cell_of(e, world + WORLD_MAX_COORDS);
        let max_y = cell_of(e, world + WORLD_MAX_COORDS + 4);
        if x > max_x || y > max_y || x < min_x || y < min_y {
            console_echo(
                e,
                "RemapLand >> You must provide valid cell coordinates",
                &[],
            );
            return handled(true);
        }
    }
    let form = e.call(FORM_BY_ID, &args![land_id]).u32();
    if form != 0 && e.mem.u8(form + FORM_TYPE) != TYPE_LAND {
        console_echo(e, "RemapLand >> Found form is not to a TESObjectLAND!", &[]);
        return handled(true);
    }
    land_remapping::remap(e, land_id, world, x as i16, y as i16);
    if form != 0 && e.mem.u32(form + LAND_FLAGS) & LAND_LOADED != 0 {
        let mut task = QueuedTask::new(reload_task);
        task.items[0] = land_id;
        task_queue::queue_task(e, task);
    }
    a.set_result(e, 1.0);
    handled(true)
}

#[cfg(test)]
#[path = "model_updates_tests.rs"]
mod tests;
