//! JohnnyGuitar NVSE's seams for its land remapping, step "jg-land"
//! (`crates/johnnyguitar/src/systems/land_remapping.rs`): the 5.28 release's
//! `LandRemapping::Install` (`JG/internal/JG/LandRemapping.cpp`), whose `ReplaceCallEx` calls
//! replace the land loaders' calls of the land's own place, installed while JohnnyGuitar answers
//! "installed". Rows by address, owner `super::JG`; each seam's words are the land, and an answer
//! stands in for the call's.

use super::super::Entry;
use super::JG;

const fn land(addr: u32) -> Entry {
    Entry {
        addr,
        owners: JG,
        step: "jg-land",
    }
}

/// The seams (by address).
pub(in super::super) const SITES: &[Entry] = &[
    // `ReplaceCallEx(0x534BA8, &Hooks::IsRemapped)`: `TESObjectLAND::Load` 00534ad0's call of
    // `GetLandRemapped` (00534140) before it reads the geometry.
    land(0x0053_4ba8),
    // `ReplaceCallEx(0x535C2D, ..)`: `TESObjectLAND::LoadVertices` 00535b90's.
    land(0x0053_5c2d),
    // `ReplaceCallEx(0x535D75, ..)`: `TESObjectLAND::LoadVerticesIntoArrays` 00535d00's first,
    // which picks the world space's land file ...
    land(0x0053_5d75),
    // ... `ReplaceCallEx(0x535E22, &Hooks::GetRemapWorld)`: its call of the land's world space
    // (005340b0) ...
    land(0x0053_5e22),
    // ... `ReplaceCallEx(0x535E3E, &Hooks::GetRemapY)`: of its cell Y (00534010) ...
    land(0x0053_5e3e),
    // ... `ReplaceCallEx(0x535E4A, &Hooks::GetRemapX)`: of its cell X (00533fd0) ...
    land(0x0053_5e4a),
    // ... and `ReplaceCallEx(0x535FD6, &Hooks::IsRemapped)`: its `DATA` chunk's.
    land(0x0053_5fd6),
];

/// The wraps (none).
pub(in super::super) const WRAPS: &[Entry] = &[];
