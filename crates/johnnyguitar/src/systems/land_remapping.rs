//! JohnnyGuitar's land remapping (`JG/internal/JG/LandRemapping.cpp`): `RemapLand` gives a land
//! (by form id) another world space's cell to read its vertices from, kept by land form id. The
//! land loaders ask it where they ask the land for its own place ([`IS_REMAPPED_SITES`],
//! [`WORLD_SITE`], [`X_SITE`], [`Y_SITE`]): a remapped land counts as one whose data comes from a
//! world space's land file, the remap's world space and cell coordinates in place of its own.
//!
//! The map is saved in JohnnyGuitar's co-save section (record `JGLR`, [`crate::cosave`]), read back
//! after a load with each remapped land reloaded, and cleared at a new game and before a load
//! (the lands still loaded reloaded at their own place). It lives in a lock-free extension slot
//! made at JohnnyGuitar's install (before the threads start), behind a mutex: the loaders ask it
//! from the loading threads while a script on another thread changes it (JohnnyGuitar's map has
//! no lock).

use crate::systems::form_id;
use engine_core::extend::{Owner, SiteSlot};
use engine_core::prelude::*;
use nvse::cosave::{OutOfRange, Reader};
use nvse::plugins::Records;
use std::collections::BTreeMap;
use std::sync::Mutex;

/// `LandRemapping::Install`'s `ReplaceCallEx(.., &Hooks::IsRemapped)`: the calls of
/// `TESObjectLAND::GetLandRemapped` (`00534140`) in `Load`, `LoadVertices` and
/// `LoadVerticesIntoArrays` (twice).
pub const IS_REMAPPED_SITES: [SiteSlot; 4] = [
    SiteSlot::new(Owner::JohnnyGuitar, 0x0053_4ba8),
    SiteSlot::new(Owner::JohnnyGuitar, 0x0053_5c2d),
    SiteSlot::new(Owner::JohnnyGuitar, 0x0053_5d75),
    SiteSlot::new(Owner::JohnnyGuitar, 0x0053_5fd6),
];
/// `ReplaceCallEx(0x535E22, &Hooks::GetRemapWorld)`: `LoadVerticesIntoArrays`' call of the land's
/// world space (`005340B0`).
pub const WORLD_SITE: SiteSlot = SiteSlot::new(Owner::JohnnyGuitar, 0x0053_5e22);
/// `ReplaceCallEx(0x535E3E, &Hooks::GetRemapY)` and `(0x535E4A, &Hooks::GetRemapX)`: its calls of
/// the land's cell Y (`00534010`) and X (`00533FD0`).
pub const Y_SITE: SiteSlot = SiteSlot::new(Owner::JohnnyGuitar, 0x0053_5e3e);
pub const X_SITE: SiteSlot = SiteSlot::new(Owner::JohnnyGuitar, 0x0053_5e4a);

/// `TESForm::GetFormByNumericID` (`004839C0`, `cdecl`) and the form types compared
/// (`FORM_TYPE::TESWorldSpace`, `::TESObjectLAND`, the byte at +4).
pub(crate) const FORM_BY_ID: u32 = 0x0048_39c0;
pub(crate) const FORM_TYPE: u32 = 4;
const TYPE_WORLD_SPACE: u8 = 0x41;
pub(crate) const TYPE_LAND: u8 = 0x42;

/// `TESObjectLAND`'s flags (+0x1C, `bLoaded` 0x8), parent cell (+0x20) and loaded data (+0x28,
/// its first word `ppMesh`, four nodes).
pub(crate) const LAND_FLAGS: u32 = 0x1c;
pub(crate) const LAND_LOADED: u32 = 0x8;
const LAND_PARENT_CELL: u32 = 0x20;
const LAND_LOADED_DATA: u32 = 0x28;

/// The game functions `ReloadModel` calls (`thiscall` unless said): the land's cell X and Y
/// (`GetDataX` 00533FD0, `GetDataY` 00534010), `TallGrassShaderProperty::RemoveFromCell`
/// (00B61570, `cdecl`: X, Y), `NiObjectNET::RemoveExtraData` (00A5BE90: the key's address),
/// `TESObjectCELL::GetCellMopp` (00537B30), `CellMopp::Kill` (00621E60),
/// `TESObjectLAND::UnloadVertices` (00536D80), `LoadVertices` (00535B90: whether to build the
/// meshes), `Attach3D` (005374F0), `TESObjectCELL::SetupMopp` (005535F0),
/// `TESMain::GetWorldRootCamera` (00524C90, `cdecl`) and `TESTerrainLODManager::UpdateGrass`
/// (0057D0A0, `cdecl`: a position and a direction by value, then a float).
pub(crate) const LAND_GET_DATA_X: u32 = 0x0053_3fd0;
pub(crate) const LAND_GET_DATA_Y: u32 = 0x0053_4010;
pub(crate) const TALL_GRASS_REMOVE_FROM_CELL: u32 = 0x00b6_1570;
pub(crate) const REMOVE_EXTRA_DATA: u32 = 0x00a5_be90;
pub(crate) const CELL_GET_MOPP: u32 = 0x0053_7b30;
pub(crate) const CELL_MOPP_KILL: u32 = 0x0062_1e60;
pub(crate) const LAND_UNLOAD_VERTICES: u32 = 0x0053_6d80;
pub(crate) const LAND_LOAD_VERTICES: u32 = 0x0053_5b90;
pub(crate) const LAND_ATTACH_3D: u32 = 0x0053_74f0;
pub(crate) const CELL_SETUP_MOPP: u32 = 0x0055_35f0;
pub(crate) const WORLD_ROOT_CAMERA: u32 = 0x0052_4c90;
pub(crate) const UPDATE_GRASS: u32 = 0x0057_d0a0;
/// The fixed strings' pointers: `BSShaderManager`'s texture percent tag (`pTexPercTag`) and
/// `FixedStrings::pDecalNode`.
const TEX_PERC_TAG: u32 = 0x011f_94bc;
const DECAL_NODE: u32 = 0x011c_61d4;
/// `NiAVObject::GetObjectByName` (vtable +0x9C) and `NiNode::DetachChild` (+0xE8).
const GET_OBJECT_BY_NAME: u32 = 0x9c;
const DETACH_CHILD: u32 = 0xe8;
/// `NiAVObject::m_kWorld.m_kTranslate` (+0x8C).
const WORLD_TRANSLATE: u32 = 0x8c;

/// A remap (`LandRemapping::LandData`): the cell's coordinates (`TESObjectCELL::GetCoord`: X in
/// the high half, Y in the low) and the world space's form id.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LandData {
    pub coords: u32,
    pub world_id: u32,
}

impl LandData {
    // Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), nvse/nvse/GameForms.h:
    // TESObjectCELL::GetCoord.
    /// The remap to cell `x`, `y` of the world space `world_id`.
    pub fn new(world_id: u32, x: i16, y: i16) -> LandData {
        LandData {
            coords: ((i32::from(x) << 16) as u32) | u32::from(y as u16),
            world_id,
        }
    }

    pub fn x(self) -> i16 {
        (self.coords >> 16) as i16
    }

    pub fn y(self) -> i16 {
        self.coords as i16
    }
}

/// `kRemappedLands`: a land's form id to its remap.
#[derive(Default)]
struct Remapped(Mutex<BTreeMap<u32, LandData>>);

fn remapped(e: &Engine) -> Option<std::sync::MutexGuard<'_, BTreeMap<u32, LandData>>> {
    let r = e.ext_get::<Remapped>()?;
    Some(r.0.lock().unwrap_or_else(|p| p.into_inner()))
}

/// The map and the loaders' seams.
pub fn install(e: &mut Engine) {
    e.ext_free::<Remapped>();
    for slot in IS_REMAPPED_SITES {
        e.on_site(slot, is_remapped_site);
    }
    e.on_site(WORLD_SITE, world_site);
    e.on_site(Y_SITE, y_site);
    e.on_site(X_SITE, x_site);
}

/// The remap of the land with form id `land_id`, none for one not remapped.
pub fn get(e: &Engine, land_id: u32) -> Option<LandData> {
    remapped(e)?.get(&land_id).copied()
}

fn lookup_form(e: &mut Engine, id: u32) -> u32 {
    e.call(FORM_BY_ID, &args![id]).u32()
}

fn form_type(e: &Engine, form: u32) -> u8 {
    e.mem.u8(form + FORM_TYPE)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/LandRemapping.cpp: RemapLand.
/// The land with form id `land_id` remapped to cell `x`, `y` of `world` (a world space); no world
/// takes its remap away. Nothing without JohnnyGuitar's map.
pub fn remap(e: &mut Engine, land_id: u32, world: u32, x: i16, y: i16) {
    let data = (world != 0).then(|| LandData::new(form_id(e, world), x, y));
    let Some(mut map) = remapped(e) else {
        return;
    };
    match data {
        None => {
            map.remove(&land_id);
        }
        Some(data) => {
            map.insert(land_id, data);
        }
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/LandRemapping.cpp:
// ReloadModel.
/// The land's model taken down: its tall grass, each quadrant mesh's texture percent data and
/// decal node, its cell's Havok MOPP, its vertices. With `load`, built again where the loaders
/// (and so the remap) place it: the vertices loaded (the meshes attached when they load), the
/// cell's MOPP set up, the grass around the camera updated.
pub(crate) fn reload_model(e: &mut Engine, land: u32, load: bool) {
    let x = e.call(LAND_GET_DATA_X, &args![land]).u32();
    let y = e.call(LAND_GET_DATA_Y, &args![land]).u32();
    e.call(TALL_GRASS_REMOVE_FROM_CELL, &args![x, y]);
    let data = e.mem.u32(land + LAND_LOADED_DATA);
    let meshes = if data == 0 { 0 } else { e.mem.u32(data) };
    if meshes != 0 {
        for i in 0..4 {
            let node = e.mem.u32(meshes + 4 * i);
            if node == 0 {
                continue;
            }
            let tag = e.mem.u32(TEX_PERC_TAG);
            e.call(REMOVE_EXTRA_DATA, &args![node, tag]);
            let name = e.mem.u32(DECAL_NODE);
            let decal = e.vcall(node, GET_OBJECT_BY_NAME, &args![name]).u32();
            if decal != 0 {
                e.vcall(node, DETACH_CHILD, &args![decal]);
            }
        }
    }
    let cell = e.mem.u32(land + LAND_PARENT_CELL);
    if cell != 0 {
        let mopp = e.call(CELL_GET_MOPP, &args![cell]).u32();
        if mopp != 0 {
            e.call(CELL_MOPP_KILL, &args![mopp]);
        }
    }
    e.call(LAND_UNLOAD_VERTICES, &args![land]);
    if !load {
        return;
    }
    if e.call(LAND_LOAD_VERTICES, &args![land, 0u32]).bool() {
        e.call(LAND_ATTACH_3D, &args![land]);
    }
    if cell != 0 {
        e.call(CELL_SETUP_MOPP, &args![cell]);
    }
    let camera = e.call(WORLD_ROOT_CAMERA, &args![]).u32();
    let at = camera + WORLD_TRANSLATE;
    let position = [e.mem.u32(at), e.mem.u32(at + 4), e.mem.u32(at + 8)];
    let unit_y = [0.0f32.to_bits(), 1.0f32.to_bits(), 0.0f32.to_bits()];
    let words = [
        position[0],
        position[1],
        position[2],
        unit_y[0],
        unit_y[1],
        unit_y[2],
        1.0f32.to_bits(),
    ];
    e.call(UPDATE_GRASS, &words);
}

/// The lands of `ids` that exist as lands (`GetFormByNumericID`, a `TESObjectLAND`), with loaded
/// data only when `loaded_only`.
fn lands_of(e: &mut Engine, ids: &[u32], loaded_only: bool) -> Vec<u32> {
    let mut lands = Vec::new();
    for &id in ids {
        let form = lookup_form(e, id);
        if form != 0
            && form_type(e, form) == TYPE_LAND
            && (!loaded_only || e.mem.u32(form + LAND_LOADED_DATA) != 0)
        {
            lands.push(form);
        }
    }
    lands
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/LandRemapping.cpp: Reset.
/// Every remap taken away (a new game, a load about to start), each remapped land with loaded data
/// reloaded at its own place. Nothing without JohnnyGuitar's map.
pub fn reset(e: &mut Engine) {
    let Some(mut map) = remapped(e) else {
        return;
    };
    let ids: Vec<u32> = std::mem::take(&mut *map).into_keys().collect();
    drop(map);
    for land in lands_of(e, &ids, true) {
        reload_model(e, land, true);
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/LandRemapping.cpp:
// HasDataToSave.
/// Whether any land is remapped.
pub fn has_data_to_save(e: &Engine) -> bool {
    remapped(e).is_some_and(|m| !m.is_empty())
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/LandRemapping.cpp:
// SerializeData.
/// The open record's data: the count, then each land's form id, coordinates and world space's
/// form id (by land form id).
pub fn serialize(e: &Engine, r: &mut Records) {
    let entries: Vec<(u32, LandData)> = remapped(e)
        .map(|m| m.iter().map(|(&id, &data)| (id, data)).collect())
        .unwrap_or_default();
    r.u32(entries.len() as u32);
    for (id, data) in entries {
        r.u32(id);
        r.u32(data.coords);
        r.u32(data.world_id);
    }
}

/// `readFunc(&value, 4)` (`ReadRecordData`): the record's next bytes over `value`'s (fewer when the
/// record has fewer left).
fn read_word(r: &mut Reader, value: u32) -> Result<u32, OutOfRange> {
    let bytes = r.read_data(4)?;
    let mut raw = value.to_le_bytes();
    raw[..bytes.len()].copy_from_slice(&bytes);
    Ok(u32::from_le_bytes(raw))
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/LandRemapping.cpp:
// DeserializeData.
/// The `JGLR` record read into the map: each land whose form id and world space's both resolve to
/// today's files (`ResolveRefID`) is remapped; then every remapped land that exists is reloaded.
/// A count running past the record's end stops at its end (JohnnyGuitar's loop goes on reading
/// nothing); an entry cut short keeps what it has over the entry before it (5.28 reads it over its
/// uninitialised `kData`).
pub fn deserialize(e: &mut Engine, r: &mut Reader) -> Result<(), OutOfRange> {
    let count = read_word(r, 0)?;
    let mut data = LandData::default();
    for _ in 0..count {
        if r.left() == 0 {
            break;
        }
        let id = read_word(r, 0)?;
        data.coords = read_word(r, data.coords)?;
        data.world_id = read_word(r, data.world_id)?;
        let land = nvse::saveload::resolve_ref_id(e, id);
        let world = nvse::saveload::resolve_ref_id(e, data.world_id);
        if let (Some(land), Some(world)) = (land, world) {
            if let Some(mut map) = remapped(e) {
                map.insert(
                    land,
                    LandData {
                        coords: data.coords,
                        world_id: world,
                    },
                );
            }
        }
    }
    let ids: Vec<u32> = remapped(e)
        .map(|m| m.keys().copied().collect())
        .unwrap_or_default();
    for land in lands_of(e, &ids, false) {
        reload_model(e, land, true);
    }
    Ok(())
}

// ---- the seams ----

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/LandRemapping.cpp:
// Hooks::IsRemapped.
/// A loader asking whether the land's data comes from a world space's land file (words: the land):
/// yes for a remapped land, else the land's own flag (the call).
fn is_remapped_site(e: &mut Engine, w: &[u32]) -> Option<u32> {
    let id = form_id(e, w[0]);
    get(e, id).map(|_| 1)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/LandRemapping.cpp:
// Hooks::GetRemapWorld.
/// The loader asking for the land's world space (words: the land): a remapped land's remap world
/// space, none when its form is not a world space (or is gone: 5.28 reads its type unchecked);
/// else the land's own (the call).
fn world_site(e: &mut Engine, w: &[u32]) -> Option<u32> {
    let id = form_id(e, w[0]);
    let data = get(e, id)?;
    let form = lookup_form(e, data.world_id);
    if form != 0 && form_type(e, form) == TYPE_WORLD_SPACE {
        Some(form)
    } else {
        Some(0)
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/LandRemapping.cpp:
// Hooks::GetRemapX.
/// The loader asking for the land's cell X (words: the land): a remapped land's remap X, else the
/// land's own (the call).
fn x_site(e: &mut Engine, w: &[u32]) -> Option<u32> {
    let id = form_id(e, w[0]);
    get(e, id).map(|d| i32::from(d.x()) as u32)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/LandRemapping.cpp:
// Hooks::GetRemapY.
/// The loader asking for the land's cell Y (words: the land), as [`x_site`].
fn y_site(e: &mut Engine, w: &[u32]) -> Option<u32> {
    let id = form_id(e, w[0]);
    get(e, id).map(|d| i32::from(d.y()) as u32)
}

#[cfg(test)]
#[path = "land_remapping_tests.rs"]
mod tests;
