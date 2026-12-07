//! JohnnyGuitar NVSE's systems that its setters fill and the game reads at JohnnyGuitar's patches
//! (`JohnnyFixes::Install` and `JohnnyPatches::Install` put them in whenever JohnnyGuitar is
//! loaded; here while it answers "installed"): the map markers' icons ([`marker_icons`]), the
//! reputations' icons ([`reputation_icons`]), the NPCs' extra accuracy multipliers
//! ([`npc_accuracy`]), the dialogue response overrides ([`dialogue_override`]), the barter filter
//! ([`barter_filter`]), the barber menu's hair and head part lists ([`barber`]), the patches the
//! gameplay commands steer ([`gameplay`]), the task queue the commands' 3D work waits on for the
//! main thread ([`task_queue`]) and the land remapping ([`land_remapping`]). Their maps live on the
//! engine, in shared extension slots made at the install (before the threads start; the barter
//! filter's, the HUD shudder's, the queue's and the remapped lands' behind mutexes), so every
//! thread's engine reads the one set; as JohnnyGuitar's, only the remapped lands are saved (in its
//! co-save section, [`crate::cosave`]), and of these maps only the actors' accuracy multipliers, the
//! barter filter's sets, the barber menu's sets and the remapped lands are cleared, at a new game
//! and before a load (`JohnnyGuitarNVSE.cpp`'s `MessageHandler`).
//!
//! JohnnyGuitar hands the game its own copy of an icon path and frees that copy when a script
//! replaces it, which is safe there because its scripts and the menus that read the paths run on
//! the one main thread. Here a script on another thread can replace a path while a menu still
//! reads it, so a seam hands the game this engine's own copy ([`hand_out`]), made while the map is
//! locked; the map keeps JohnnyGuitar's copies and frees them as it does.
//!
//! Also the quest update sounds ([`ui_sounds`]), the viewmodel's near clip distance
//! ([`viewmodel`]) and the third-person camera override ([`camera_override`]), each in its own
//! lock-free slot or behind a mutex; of these only the camera override is reset, at a new game
//! and before a load (`CameraOverride::Reset`).

pub mod barber;
pub mod barter_filter;
pub mod camera_override;
pub mod dialogue_override;
pub mod gameplay;
pub mod land_remapping;
pub mod marker_icons;
pub mod npc_accuracy;
pub mod reputation_icons;
pub mod task_queue;
pub mod ui_sounds;
pub mod viewmodel;

#[cfg(test)]
pub(crate) mod test_forms;
#[cfg(test)]
mod tests;

use engine_core::prelude::*;
use nvse::plugins::msg;

/// Each system's state and its seams' handlers (JohnnyGuitar answering "installed").
pub fn install(e: &mut Engine) {
    marker_icons::install(e);
    reputation_icons::install(e);
    npc_accuracy::install(e);
    dialogue_override::install(e);
    barter_filter::install(e);
    barber::install(e);
    gameplay::install(e);
    ui_sounds::install(e);
    viewmodel::install(e);
    camera_override::install(e);
    task_queue::install(e);
    land_remapping::install(e);
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/JohnnyGuitarNVSE.cpp: MessageHandler's
// `kMessage_NewGame` and `kMessage_PreLoadGame` (`NPCAccuracy::Reset()`, `BarterFilter::Reset()`,
// `RSMBarberHook::Reset()`, `LandRemapping::Reset()`) and `kMessage_MainGameLoop`
// (`TaskQueue::ExecuteTasks()` first).
/// xNVSE's message `kind` to JohnnyGuitar: each frame of the main loop runs the queued tasks
/// first; a new game and a load about to start clear the actors' accuracy multipliers, the barter
/// filter's sets, the barber menu's sets and the remapped lands.
pub fn on_message(e: &mut Engine, kind: u32) {
    if kind == msg::MAIN_GAME_LOOP {
        task_queue::execute_tasks(e);
    }
    let reset = kind == msg::NEW_GAME || kind == msg::PRE_LOAD_GAME;
    if reset {
        npc_accuracy::reset(e);
        barter_filter::reset(e);
        barber::reset(e);
        camera_override::reset(e);
    }
    gameplay::on_message(e, kind);
    if reset {
        land_remapping::reset(e);
    }
}

/// The game's `MemoryManager` (`0x11F6238`) and its allocate and free (`00AA3E40`, `00AA4060`,
/// `thiscall`): what JohnnyGuitar's `BSMemory::malloc` and `BSMemory::free` call.
const GAME_HEAP: u32 = 0x011f_6238;
const HEAP_ALLOCATE: u32 = 0x00aa_3e40;
const HEAP_FREE: u32 = 0x00aa_4060;

/// A copy of `text` and its 0 in the game's heap (`BSMemory::malloc`).
fn heap_copy(e: &mut Engine, text: &[u8]) -> u32 {
    let size: u32 = text.len() as u32 + 1;
    let at = e.call(HEAP_ALLOCATE, &args![GAME_HEAP, size]).u32();
    e.mem.write(at, text);
    e.mem.set_u8(at + text.len() as u32, 0);
    at
}

/// A block of the game's heap freed (`BSMemory::free`).
fn heap_free(e: &mut Engine, block: u32) {
    e.call(HEAP_FREE, &args![GAME_HEAP, block]);
}

/// The path a seam last handed the game from this engine: its block in the game's heap and the
/// block's size (none yet: 0, 0).
#[derive(Default, Clone, Copy)]
struct HeldPath {
    at: u32,
    size: u32,
}

/// `text` and its 0 in this engine's own block of the game's heap, for a seam to hand the game in
/// place of a map's copy: only this engine's next hand-out replaces it (the block grows when the
/// text needs more), after the game has used the last one.
pub(crate) fn hand_out(e: &mut Engine, text: &[u8]) -> u32 {
    let need = text.len() as u32 + 1;
    let held = *e.ext::<HeldPath>();
    let at = if need <= held.size {
        held.at
    } else {
        if held.at != 0 {
            heap_free(e, held.at);
        }
        let at = e.call(HEAP_ALLOCATE, &args![GAME_HEAP, need]).u32();
        *e.ext::<HeldPath>() = HeldPath { at, size: need };
        at
    };
    e.mem.write(at, text);
    e.mem.set_u8(at + text.len() as u32, 0);
    at
}

/// A form's id (`TESForm::uiFormID`, +0xC).
pub(crate) fn form_id(e: &Engine, form: u32) -> u32 {
    e.mem.u32(form + 0xc)
}

/// A form's vtable (what JohnnyGuitar's `IS_TYPE` compares).
pub(crate) fn vtable(e: &Engine, form: u32) -> u32 {
    e.mem.u32(form)
}

/// The items of a `BSSimpleList` from its first node, as JohnnyGuitar walks one: up to the node
/// `IsEmpty` answers for (no next and a null item), null items included.
pub(crate) fn list_items(e: &Engine, mut node: u32) -> Vec<u32> {
    let mut items = Vec::new();
    while node != 0 && !(e.mem.u32(node + 4) == 0 && e.mem.u32(node) == 0) {
        items.push(e.mem.u32(node));
        node = e.mem.u32(node + 4);
    }
    items
}
