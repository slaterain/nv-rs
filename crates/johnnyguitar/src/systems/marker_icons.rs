//! JohnnyGuitar's map marker icons (`JG/internal/JG/ExtraMarkerIcons.cpp`): `SetCustomMapMarkerIcon`
//! gives a map marker its own icon path, kept by form id in the game's heap; the world map reads a
//! marker's icon through JohnnyGuitar (its patch at `0x79D330`): the marker's own path, else the
//! game's icon for its kind (the list at `0x11A0404`). Kept for the run, never saved or cleared.

use engine_core::extend::{Owner, SiteSlot};
use engine_core::prelude::*;
use std::collections::HashMap;
use std::sync::Mutex;

/// `ExtraMarkerIcons::Install`: the icon read in `MapMenu::UpdateWorldMap` (`0x79D330`, made two
/// NOPs and the call at `0x79D332`).
pub const SITE: SiteSlot = SiteSlot::new(Owner::JohnnyGuitar, 0x0079_d330);

/// The game's icon paths by marker kind (`defaultMarkerList`, `0x11A0404`).
const DEFAULT_ICONS: u32 = 0x011a_0404;

/// `markerIconMap`: a marker's form id to its path's copy in the game's heap.
#[derive(Default)]
pub struct MarkerIcons(Mutex<HashMap<u32, u32>>);

fn icons(e: &Engine) -> std::sync::MutexGuard<'_, HashMap<u32, u32>> {
    e.ext_get::<MarkerIcons>()
        .expect("JohnnyGuitar's marker icons, made at its install")
        .0
        .lock()
        .unwrap_or_else(|p| p.into_inner())
}

/// The map and the seam's handler.
pub fn install(e: &mut Engine) {
    e.ext_free::<MarkerIcons>();
    e.on_site(SITE, site);
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/ExtraMarkerIcons.cpp:
// SetMapMarkerIcon.
/// The marker's icon path: a copy of `path` in the game's heap, the one it replaces freed.
pub fn set(e: &mut Engine, marker: u32, path: &[u8]) {
    let id = super::form_id(e, marker);
    let copy = super::heap_copy(e, path);
    let old = icons(e).insert(id, copy);
    if let Some(old) = old {
        // As 5.28: its `delete[]` is `BSMemory::free` too (`JohnnyGuitarNVSE.cpp`'s
        // `BS_ALLOCATORS` puts the DLL's `new` and `delete` on the game heap).
        super::heap_free(e, old);
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/ExtraMarkerIcons.cpp:
// GetMapMarker.
/// The marker's icon path (guest text): its own, read while the map is locked and handed out as
/// this engine's copy ([`super::hand_out`]: a script on another thread may replace and free the
/// map's copy while the world map still reads it), else the game's for `kind`.
pub fn icon(e: &mut Engine, marker: u32, kind: u16) -> u32 {
    match own(e, marker) {
        Some(text) => super::hand_out(e, &text),
        None => default_icon(e, kind),
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/ExtraMarkerIcons.cpp:
// GetMapMarker.
/// The text of the marker's icon path, as [`icon`] answers it: its own (copied out while the map
/// is locked), else the game's for `kind`.
pub fn path(e: &Engine, marker: u32, kind: u16) -> Vec<u8> {
    own(e, marker).unwrap_or_else(|| e.mem.cstr(default_icon(e, kind)))
}

/// The text of the marker's own icon path, read while the map is locked; none when it has none.
fn own(e: &Engine, marker: u32) -> Option<Vec<u8>> {
    let id = super::form_id(e, marker);
    icons(e).get(&id).map(|&path| e.mem.cstr(path))
}

/// The game's icon path for the marker kind (`defaultMarkerList[kind]`).
fn default_icon(e: &Engine, kind: u16) -> u32 {
    e.mem.u32(DEFAULT_ICONS + 4 * u32::from(kind))
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/ExtraMarkerIcons.cpp:
// GetMapMarkerHook.
/// The seam (words: the marker, its icon kind; JohnnyGuitar's `GetMapMarker` takes the kind's 16
/// bits): always answers, as the patched code always calls it.
fn site(e: &mut Engine, w: &[u32]) -> Option<u32> {
    Some(icon(e, w[0], w[1] as u16))
}
