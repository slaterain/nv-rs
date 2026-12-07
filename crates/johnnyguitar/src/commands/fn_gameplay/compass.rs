//! `JG/functions/fn_gameplay.cpp` (JohnnyGuitar NVSE 5.28), the commands that read the player's
//! compass and the hostiles around them: the nearest hostile on the compass and the eighth of the
//! compass it is in (`GetNearestCompassHostile`, `GetNearestCompassHostileDirection`), every
//! hostile on it (`GetCompassHostiles`), whether a hostile is near (`IsHostilesNearby`), and the
//! trespass alarm on a reference's owner (`SendTrespassAlarmAlt`). The compass's list
//! (`PlayerCharacter::compassTargets`) is walked in one place, `hostile_compass_actors`, which
//! JohnnyGuitar's `IsHostileCompassTarget` (`hostile_compass_target`) reads too.

use crate::commands::{append_element, assign_array_result, create_array, Element, Handlers};
use crate::systems::{form_id, list_items};
use engine_core::prelude::*;
use nvse::args::f64_to_i32;
use nvse::commands::Read;
use nvse::{handled, CommandArgs};
use std::f64::consts::{FRAC_PI_2, FRAC_PI_6, PI, TAU};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (GET_NEAREST_COMPASS_HOSTILE_DIRECTION, get_nearest_compass_hostile_direction, None),
    (GET_NEAREST_COMPASS_HOSTILE, get_nearest_compass_hostile, None),
    (IS_HOSTILES_NEARBY, is_hostiles_nearby, None),
    (GET_COMPASS_HOSTILES, get_compass_hostiles, None),
    (SEND_TRESPASS_ALARM_ALT, send_trespass_alarm_alt, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const GET_NEAREST_COMPASS_HOSTILE_DIRECTION: u32 = 0x3181;
pub(crate) const GET_NEAREST_COMPASS_HOSTILE: u32 = 0x3182;
pub(crate) const IS_HOSTILES_NEARBY: u32 = 0x318f;
pub(crate) const GET_COMPASS_HOSTILES: u32 = 0x319d;
pub(crate) const SEND_TRESPASS_ALARM_ALT: u32 = 0x31a4;

/// The player (`PlayerCharacter::GetSingleton`, `*011DEA3C`) and its compass's list
/// (`PlayerCharacter::compassTargets`, +0xD48, a `tList<CompassTarget>*`).
const PLAYER: u32 = 0x011d_ea3c;
const COMPASS_TARGETS: u32 = 0xd48;
/// `PlayerCharacter::CompassTarget::isHostile` (+4; the actor is its first word).
const TARGET_IS_HOSTILE: u32 = 4;
/// `ProcessLists::GetSingleton` (`0x11E0E80`).
const PROCESS_LISTS: u32 = 0x011e_0e80;

/// `TESObjectREFR::parentCell` (+0x40) and `extraDataList` (+0x44); `ExtraPersistentCell`'s type
/// (`EXTRA_DATA_TYPE::ExtraPersistentCell`, 12) and its `pPersistentCell` (+0xC).
const PARENT_CELL: u32 = 0x40;
const REFR_EXTRA: u32 = 0x44;
const EXTRA_PERSISTENT_CELL: u32 = 0x0c;
const PERSISTENT_CELL: u32 = 0x0c;
/// `TESObjectCELL::cellFlags` (+0x24) and its `bInterior` bit.
const CELL_FLAGS: u32 = 0x24;
const CELL_INTERIOR: u8 = 1;

/// `TESObjectREFR::GetPos` (vtable +0x1F4, the position's address) and `MobileObject::GetZRotation`
/// (vtable +0x2BC, a `bool`, the angle in st0).
const GET_POS_SLOT: u32 = 0x1f4;
const GET_Z_ROTATION_SLOT: u32 = 0x2bc;
/// `Actor::avOwner` (+0xA4) and `ActorValueOwner::GetActorValueI` (vtable +0x8, the value in eax);
/// `kAVCode_Invisibility` (0x30) and `kAVCode_Chameleon` (0x31).
const AV_OWNER: u32 = 0xa4;
const GET_ACTOR_VALUE_I_SLOT: u32 = 0x8;
const AV_INVISIBILITY: u32 = 0x30;
const AV_CHAMELEON: u32 = 0x31;

/// The game settings `fSneakMaxDistance` (`0x11CD7D8`) and `fSneakExteriorDistanceMult`
/// (`0x11CDCBC`), whose float JohnnyGuitar reads at +4.
const SNEAK_MAX_DISTANCE: u32 = 0x011c_d7d8;
const SNEAK_EXTERIOR_DISTANCE_MULT: u32 = 0x011c_dcbc;
const SETTING_VALUE: u32 = 4;

/// `BaseExtraList::GetExtraData` (`00410220`, `thiscall`: the list and the type).
const GET_EXTRA_DATA: u32 = 0x0041_0220;
/// `ApplyPerkModifiers` as JohnnyGuitar binds it (`JohnnyGuitarNVSE.cpp`: `0x5E58F0`, the game's
/// `BGSEntryPoint::HandleEntryPoint`, variadic `cdecl`) and the entry point
/// `kPerkEntry_HasImprovedDetection` (0x45).
const APPLY_PERK_MODIFIERS: u32 = 0x005e_58f0;
const HAS_IMPROVED_DETECTION: u32 = 0x45;
/// `ProcessLists` method `009764A0` (`thiscall`, the interior flag): whether an actor in high
/// process near the player (within the exterior or, with the flag, the interior distance
/// setting) is in combat with the player or would attack them.
const HOSTILES_NEARBY: u32 = 0x0097_64a0;
/// `TESObjectREFR::GetOwner` (`00567790`, `thiscall`).
const GET_OWNER: u32 = 0x0056_7790;
/// `Actor::TrespassAlarm` (`008C0EC0`, `thiscall`: the reference, its owner and -1).
const TRESPASS_ALARM: u32 = 0x008c_0ec0;

/// JohnnyGuitar's `kDblPIx3d2` (`internal/utility.h`), 4.71238898038469; its `kDblPI`,
/// `kDblPIx2`, `kDblPId2` and `kDblPId6` are exactly [`PI`], [`TAU`], [`FRAC_PI_2`] and
/// [`FRAC_PI_6`].
const PI_X3_D2: f64 = 4.712_388_980_384_69;
/// `kDblTanPId6` and `kDblTanPId12`.
const TAN_PI_D6: f64 = 0.577_350_269_189_625_7;
const TAN_PI_D12: f64 = 0.267_949_192_431_122_7;
/// The degrees in a radian as `GetAngleBetweenPoints` writes them.
const DEGREES_PER_RADIAN: f64 = 57.295_779_513;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// IsHostileCompassTarget.
/// Whether the actor is a hostile on the player's compass ([`hostile_compass_actors`]).
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn hostile_compass_target(e: &mut Engine, actor: u32) -> bool {
    hostile_compass_actors(e).contains(&actor)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp: the walk of
// `PlayerCharacter::compassTargets` in IsHostileCompassTarget and the compass commands, with
// nvse/nvse/GameTypes.h: tList::Iterator.
/// The actors of the player's compass targets marked hostile, in the list's order: from its head
/// node up to the node `End` answers for (no node, or no item and no next; none for no list). A
/// null entry is skipped (5.28 reads its `isHostile` unchecked).
fn hostile_compass_actors(e: &Engine) -> Vec<u32> {
    let player = e.mem.u32(PLAYER);
    list_items(e, e.mem.u32(player + COMPASS_TARGETS))
        .into_iter()
        .filter(|&target| target != 0 && e.mem.u8(target + TARGET_IS_HOSTILE) != 0)
        .map(|target| e.mem.u32(target))
        .collect()
}

/// The actor's invisibility, else its chameleon, above 0 (`avOwner.GetActorValueI`, the second
/// read only when the first is not).
fn unseen(e: &mut Engine, actor: u32) -> bool {
    e.vcall(
        actor + AV_OWNER,
        GET_ACTOR_VALUE_I_SLOT,
        &args![AV_INVISIBILITY],
    )
    .i32()
        > 0
        || e.vcall(
            actor + AV_OWNER,
            GET_ACTOR_VALUE_I_SLOT,
            &args![AV_CHAMELEON],
        )
        .i32()
            > 0
}

/// A reference's position (`GetPos`): the address of its x, y and z.
fn position(e: &mut Engine, reference: u32) -> u32 {
    e.vcall(reference, GET_POS_SLOT, &args![]).u32()
}

/// The three floats at `at`.
fn point(e: &Engine, at: u32) -> [f32; 3] {
    [e.mem.f32(at), e.mem.f32(at + 4), e.mem.f32(at + 8)]
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/Game/Gamebryo/NiPoint3.inl:
// NiPoint3::SqrDistance.
/// `(a - b).SqrLength()`: `x * x + y * y + z * z` in floats.
fn sqr_distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    let (x, y, z) = (a[0] - b[0], a[1] - b[1], a[2] - b[2]);
    x * x + y * y + z * z
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), nvse/nvse/GameObjects.cpp:
// TESObjectREFR::GetParentCell, with nvse/nvse/GameForms.h: TESObjectCELL::IsInterior.
/// Whether the reference's cell (its parent cell, else its `ExtraPersistentCell`'s cell) is an
/// interior; `None` when it has neither cell.
fn cell_is_interior(e: &mut Engine, reference: u32) -> Option<bool> {
    let mut cell = e.mem.u32(reference + PARENT_CELL);
    if cell == 0 {
        let extra = e
            .call(
                GET_EXTRA_DATA,
                &args![reference + REFR_EXTRA, EXTRA_PERSISTENT_CELL],
            )
            .u32();
        if extra != 0 {
            cell = e.mem.u32(extra + PERSISTENT_CELL);
        }
    }
    (cell != 0).then(|| e.mem.u8(cell + CELL_FLAGS) & CELL_INTERIOR != 0)
}

/// The loop the two nearest-hostile commands share: of the hostile compass actors (each one
/// unseen ([`unseen`]) passed over when `skip_unseen`), the first whose squared distance from the
/// player's position at `player_pos` (each actor's `GetPos` read then) is below `max_distance`
/// and every nearer one found before it; 0 for none.
fn nearest_hostile(e: &mut Engine, player_pos: u32, max_distance: f32, skip_unseen: bool) -> u32 {
    let mut max_distance = max_distance;
    let mut closest = 0;
    for actor in hostile_compass_actors(e) {
        if skip_unseen && unseen(e, actor) {
            continue;
        }
        let at = position(e, actor);
        let distance = sqr_distance(point(e, at), point(e, player_pos));
        if distance < max_distance {
            max_distance = distance;
            closest = actor;
        }
    }
    closest
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/utility.cpp: dAtan.
/// JohnnyGuitar's arctangent: the sign set aside, a value above 1 inverted (its complement
/// taken at the end), one above `tan(pi/12)` shifted by pi/6, then the rational approximation
/// `x (1.6867629106 + 0.4378497304 x²) / (1.6867633134 + x²)`, all in doubles.
fn d_atan(value: f64) -> f64 {
    let mut value = value;
    let sign = value < 0.0;
    if sign {
        value = -value;
    }
    let complement = value > 1.0;
    if complement {
        value = 1.0 / value;
    }
    let region = value > TAN_PI_D12;
    if region {
        value = (value - TAN_PI_D6) / (1.0 + TAN_PI_D6 * value);
    }
    let mut res = value;
    value *= value;
    res *= (1.6867629106 + value * 0.4378497304) / (1.6867633134 + value);
    if region {
        res += FRAC_PI_6;
    }
    if complement {
        res = FRAC_PI_2 - res;
    }
    if sign {
        -res
    } else {
        res
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// GetVectorAngle2D.
/// The angle of the point in x and y from the y axis: for y 0, 3pi/2 (x at most 0) or pi/2;
/// else [`d_atan`] of `x / y` (divided in floats), pi more for a negative y.
fn vector_angle_2d(pt: [f32; 3]) -> f64 {
    let [x, y, _] = pt;
    if y == 0.0 {
        if x <= 0.0 {
            PI_X3_D2
        } else {
            FRAC_PI_2
        }
    } else {
        let mut angle = d_atan(f64::from(x / y));
        if f64::from(y) < 0.0 {
            angle += PI;
        }
        angle
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// GetAngleBetweenPoints.
/// In degrees, the angle of `actor - player` ([`vector_angle_2d`], the points subtracted in
/// floats) less `offset`; one above pi becomes 2pi less it, one at most -pi gains 2pi.
fn angle_between_points(actor: [f32; 3], player: [f32; 3], offset: f32) -> f64 {
    let diff = [
        actor[0] - player[0],
        actor[1] - player[1],
        actor[2] - player[2],
    ];
    let mut angle = vector_angle_2d(diff) - f64::from(offset);
    if angle > -PI {
        if angle > PI {
            angle = TAU - angle;
        }
    } else {
        angle += TAU;
    }
    angle * DEGREES_PER_RADIAN
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_GetNearestCompassHostileDirection_Execute.
/// The result -1; then, with the player's position (`GetPos`), the sneak distance settings and
/// whether the player's cell is an interior read, the optional int (skip the unseen when not 0)
/// read: the nearest hostile ([`nearest_hostile`]) within `powf(fSneakMaxDistance, 2)` in an
/// interior, `powf(fSneakMaxDistance * fSneakExteriorDistanceMult, 2)` outside. With one, the
/// player's `GetZRotation(0)` (as a float) and the actor's `GetPos` read again give the angle
/// ([`angle_between_points`]); the result is the eighth of the compass it is in, 0 in front, 1
/// front right, 2 right and on round: `int angle = heading + 180 + 22.5` (truncated, the integer
/// indefinite for NaN), `angle /= 45`, `(angle + 4) % 8` (C's remainder). No cell: the result
/// stays -1 and nothing more is read (5.28 reads the player's cell unchecked).
fn get_nearest_compass_hostile_direction(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, -1.0);
    let player = e.mem.u32(PLAYER);
    let player_pos = position(e, player);
    let sneak_max_distance = e.mem.f32(SNEAK_MAX_DISTANCE + SETTING_VALUE);
    let exterior_mult = e.mem.f32(SNEAK_EXTERIOR_DISTANCE_MULT + SETTING_VALUE);
    let Some(interior) = cell_is_interior(e, player) else {
        return handled(true);
    };
    let max_distance = if interior {
        sneak_max_distance.powf(2.0)
    } else {
        (sneak_max_distance * exterior_mult).powf(2.0)
    };
    let read = Read::of(e, &a);
    let skip_unseen = read.int(0, 0);
    let closest = nearest_hostile(e, player_pos, max_distance, skip_unseen != 0);
    if closest != 0 {
        let rotation = e.vcall(player, GET_Z_ROTATION_SLOT, &args![0u32]).f32();
        let at = position(e, closest);
        let heading = angle_between_points(point(e, at), point(e, player_pos), rotation);
        let angle = f64_to_i32(heading + 180.0 + 22.5) / 45;
        a.set_result(e, f64::from((angle + 4) % 8));
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_GetNearestCompassHostile_Execute.
/// The result -1; then, with the player's position (`GetPos`), the sneak distance settings and
/// whether the player's cell is an interior read, the optional int (skip the unseen when not 0)
/// read: the nearest hostile ([`nearest_hostile`]) within `fSneakMaxDistance` squared in an
/// interior, `fSneakMaxDistance * fSneakExteriorDistanceMult` squared outside (floats). With one,
/// its form id over the result's low word (`*(uint32_t*)result`, the high word of -1.0 kept).
/// No cell: the result stays -1 and nothing more is read (5.28 reads the player's cell
/// unchecked).
fn get_nearest_compass_hostile(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, -1.0);
    let player = e.mem.u32(PLAYER);
    let player_pos = position(e, player);
    let sneak_max_distance = e.mem.f32(SNEAK_MAX_DISTANCE + SETTING_VALUE);
    let exterior_mult = e.mem.f32(SNEAK_EXTERIOR_DISTANCE_MULT + SETTING_VALUE);
    let Some(interior) = cell_is_interior(e, player) else {
        return handled(true);
    };
    let interior_squared = sneak_max_distance * sneak_max_distance;
    let exterior = sneak_max_distance * exterior_mult;
    let exterior_squared = exterior * exterior;
    let max_distance = if interior {
        interior_squared
    } else {
        exterior_squared
    };
    let read = Read::of(e, &a);
    let skip_unseen = read.int(0, 0);
    let closest = nearest_hostile(e, player_pos, max_distance, skip_unseen != 0);
    if closest != 0 {
        let id = form_id(e, closest);
        e.mem.set_u32(a.result, id);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_IsHostilesNearby_Execute.
/// The result 0; with the player in a cell (`parentCell` alone), the answer of `009764A0` on the
/// process lists with the cell's interior flag (1 or 0).
fn is_hostiles_nearby(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let player = e.mem.u32(PLAYER);
    let cell = e.mem.u32(player + PARENT_CELL);
    if cell != 0 {
        let interior = e.mem.u8(cell + CELL_FLAGS) & CELL_INTERIOR != 0;
        let nearby = e
            .call(HOSTILES_NEARBY, &args![PROCESS_LISTS, u32::from(interior)])
            .bool();
        a.set_result(e, f64::from(u8::from(nearby)));
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_GetCompassHostiles_Execute.
/// The result 0; the two optional ints read (skip the unseen, account for Improved Detection);
/// with the second not 0, the player's `HasImprovedDetection` entry point
/// (`ApplyPerkModifiers` on a float from 0) above 0 lets the unseen be listed. Then a new array
/// of the hostile compass actors ([`hostile_compass_actors`]), each unseen one ([`unseen`])
/// passed over when the first is not 0 and the player lacks it, into the result.
fn get_compass_hostiles(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let skip_unseen = read.int(0, 0);
    let account_for_improved_detection = read.int(1, 0);
    let mut has_improved_detection = false;
    if account_for_improved_detection != 0 {
        let player = e.mem.u32(PLAYER);
        let has_perk = e.with_stack(4, |e, out| {
            e.mem.set_f32(out.addr(), 0.0);
            e.call(
                APPLY_PERK_MODIFIERS,
                &args![HAS_IMPROVED_DETECTION, player, out],
            );
            e.mem.f32(out.addr())
        });
        if has_perk > 0.0 {
            has_improved_detection = true;
        }
    }
    let array = create_array(e, a.script);
    for actor in hostile_compass_actors(e) {
        if skip_unseen != 0 && !has_improved_detection && unseen(e, actor) {
            continue;
        }
        append_element(e, array, Element::Form(actor));
    }
    assign_array_result(e, &a, array);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_SendTrespassAlarmAlt_Execute.
/// The result 0; with an owner of the calling reference (`GetOwner`), the player's
/// `TrespassAlarm` on the reference, the owner and -1, and the result 1.
fn send_trespass_alarm_alt(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let owner = e.call(GET_OWNER, &args![a.this_obj]).u32();
    if owner != 0 {
        let player = e.mem.u32(PLAYER);
        e.call(
            TRESPASS_ALARM,
            &args![player, a.this_obj, owner, 0xffff_ffff_u32],
        );
        a.set_result(e, 1.0);
    }
    handled(true)
}

#[cfg(test)]
#[path = "compass_tests.rs"]
mod tests;
