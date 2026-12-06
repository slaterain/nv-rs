//! `BSTreeManager`, the singleton that keeps one model per tree form, the trees the loader threads
//! finished, the canopy shadow texture and the wind, with the settings the trees are made with.
//!
//! The switches the update and the culling read are in [`super::trees`].

use super::FAMILY;
use crate::game_update;
use engine_core::x87::{x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32};
use engine_core::{typed_call, Engine};

/// `fTreeNearDistanceBase`, `fTreeFarDistanceBase`, `fLODMultTrees:LOD` and `fTreeSizeConversion`.
const NEAR_DISTANCE_BASE: u32 = 0x011d_5d64;
const FAR_DISTANCE_BASE: u32 = 0x011d_5d74;
const LOD_MULTIPLIER: u32 = 0x011f_9158;
const TREE_SIZE_CONVERSION: u32 = 0x011d_5d30;

/// The bits of the float setting at `setting`.
pub(super) fn setting_bits(e: &mut Engine, setting: u32) -> u32 {
    let value = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, setting)
    );
    e.mem.u32(value)
}

/// The float setting at `at` as `FLD` leaves it.
pub(super) fn setting(e: &mut Engine, at: u32) -> f32 {
    f32::from_bits(x87_quiet_bits(setting_bits(e, at)))
}

/// `base` times the distances' shared multiplier.
fn multiplied(e: &mut Engine, base: f32) -> f32 {
    let multiplier = x87_load32(setting_bits(e, LOD_MULTIPLIER));
    f32::from_bits(x87_store32(x87_mul(multiplier, x87_m32(base.to_bits()))))
}

// Typed from 00665570
/// The distance at which a tree's level of detail starts to fall (`cdecl`, no words; `ST0`).
pub fn near_distance(e: &mut Engine) -> f32 {
    let base = typed_call!(FAMILY, 0x0066_55a0, near_distance_base(e));
    multiplied(e, base)
}

// Typed from 006655a0
/// `fTreeNearDistanceBase` (`cdecl`, no words; `ST0`).
pub fn near_distance_base(e: &mut Engine) -> f32 {
    setting(e, NEAR_DISTANCE_BASE)
}

// Typed from 006655c0
/// The distance at which a tree's level of detail is lowest (`cdecl`, no words; `ST0`).
pub fn far_distance(e: &mut Engine) -> f32 {
    let base = typed_call!(FAMILY, 0x0066_55f0, far_distance_base(e));
    multiplied(e, base)
}

// Typed from 006655f0
/// `fTreeFarDistanceBase` (`cdecl`, no words; `ST0`).
pub fn far_distance_base(e: &mut Engine) -> f32 {
    setting(e, FAR_DISTANCE_BASE)
}

// Typed from 0066b0b0
/// `fTreeSizeConversion` (`cdecl`, no words; `ST0`): the game's units to a SpeedTree unit.
pub fn tree_size_conversion(e: &mut Engine) -> f32 {
    setting(e, TREE_SIZE_CONVERSION)
}
