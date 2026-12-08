//! The cell's walks over its references (`TESObjectCELL`, `0054d090` to `00552390`): the place a
//! "center on cell" puts the player, the walks that hand every reference within two ranges to a
//! callback (`0054da20`, and `0054d4b0`, which also follows doors into interiors and remembers the
//! nearest door into a world space), the cell's lists of doors, the check of a cell loaded again
//! after a detach (`0054df30`), the marker reference the cell's items go into, and the scene node
//! walk that synchronises actors' collision.
//!
//! **Native.** Every call the exe makes stays, in its order. Read in place: the cell's list
//! (`009604f0`, +0xac), a form's type (`00401170`, the byte at +4) and a reference's extra data
//! list (`005d43c0`, +0x44). The JIP LN extender's three sites in `0054df30` stay where the exe's
//! code is patched.
//!
//! **Floats.** The ranges' limits are compared with the double `FLT_MAX` at `010231b0` as the x87
//! does (`FCOMP qword`, `test ah, 0x44`: a NaN limit counts as set) and handed on through `FLD` /
//! `FSTP dword`, which quiets a signalling NaN. The room left in a range is one `FSUBR dword` of the
//! reference's distance (`ST0`) at the running thread's precision, stored to a float; a door's
//! radius is squared by `FMUL dword` and stored; the cell's water height is stored from `ST0`.

use super::refr_members::{extra_list, form_type};
use super::{
    base_form, is_actor, node_item, node_next, CELL_REFERENCES, FAMILY, GAME_LOADER_POINTER,
    SCRIPT_SET_ACTION_FLAG,
};
use crate::culling::layout::{NiNode, NiPoint3};
use crate::{ai, ai_queries, crt, dispatch, extra_data, forms, game_update, pathing, save, scene};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_m32, x87_mul_store32, x87_quiet_bits, x87_store32, x87_sub};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0054_d090, determine_coc_placement(u32, u32, u32)),
        entry!(0x0054_d4b0, references_in_range_through_doors(u32, u32, f32, u32, f32, u32, u32) -> bool),
        entry!(0x0054_da00, visited_cells_drop(u32)),
        entry!(0x0054_da20, references_in_range(u32, u32, f32, u32, f32, u32, u32) -> bool),
        entry!(0x0054_db50, door_references(u32, u32)),
        entry!(0x0054_dc00, door_references_near(u32, u32, f32, u32) -> u32),
        entry!(0x0054_dcf0, usable_door_references(u32, u32)),
        entry!(0x0054_df30, reattach_references(u32) -> u8),
        entry!(0x0055_1110, first_marker_reference(u32) -> u32),
        entry!(0x0055_1180, new_marker_reference(u32, u32) -> u32),
        entry!(0x0055_12f0, marker_takes_items(u32, u32)),
        entry!(0x0055_2390, sync_actor_nodes_to_havok(u32)),
    ]
}

/// `FLT_MAX` as the double the limits are compared with (`010231b0`) and as the float that stands
/// for a limit that is not set (`01016970`).
const FLT_MAX_DOUBLE: u32 = 0x0102_31b0;
const FLT_MAX_FLOAT: u32 = 0x0101_6970;
/// The reference classes' slots: the position (three floats), the place to copy it to and the
/// rotation, the actor's parent cell and world space, the persistence and reset steps, the deleted
/// test, the actor's death and respawn steps.
const SLOT_POSITION: u32 = 0x1f4;
const SLOT_START_POSITION: u32 = 0x170;
const SLOT_START_ROTATION: u32 = 0x16c;
const SLOT_START_CELL: u32 = 0x298;
const SLOT_START_WORLD: u32 = 0x294;
const SLOT_SET_PERSISTENT: u32 = 0x208;
const SLOT_RESET: u32 = 0xc4;
const SLOT_IS_DELETED: u32 = 0x160;
const SLOT_ACTOR_RESURRECT: u32 = 0x324;
const SLOT_ACTOR_SHOULD_DELETE: u32 = 0x22c;
/// The three marker base forms a "center on cell" looks for (globals) and the form type it takes
/// next.
const COC_MARKER_24C: u32 = 0x011c_a24c;
const COC_MARKER_244: u32 = 0x011c_a244;
const COC_MARKER_248: u32 = 0x011c_a248;
const FORM_TYPE_COC_FALLBACK: u8 = 0x20;
/// A reference's teleport data (`thiscall(reference)`) and the teleport's position, world space and
/// cell.
const REFERENCE_TELEPORT_DATA: u32 = 0x0056_8e50;
const TELEPORT_POSITION: u32 = 0x0071_7e50;
const TELEPORT_WORLD_SPACE: u32 = 0x0043_a320;
const TELEPORT_CELL: u32 = 0x0043_a2b0;
/// The cell's land, the land's height at a point (`thiscall(land, point, out)`) and the cell's
/// water height (`ST0`).
const CELL_LAND: u32 = 0x0054_6fb0;
const LAND_HEIGHT: u32 = 0x0053_f180;
const CELL_WATER_HEIGHT: u32 = 0x0054_71e0;
/// A point's z, and a vector's size.
const POINT_Z: u32 = 8;
const VECTOR_SIZE: u32 = 12;
/// Whether two points are equal (`thiscall(point, other)`), and a reference's distance to a point
/// (`thiscall(reference, point)`, `ST0`).
const POINTS_EQUAL: u32 = 0x0043_90c0;
const REFERENCE_DISTANCE: u32 = 0x0057_2380;
/// The door walk's static state: its guard bits (the container, the best position), the visited
/// cells' container and its `atexit` destructor, the walk's depth, the best door's world space,
/// position and room, and the origin the position starts at.
const WALK_GUARD: u32 = 0x011c_a204;
const GUARD_VISITED: u32 = 1;
const GUARD_BEST_POSITION: u32 = 2;
const WALK_VISITED: u32 = 0x011c_a1f8;
const WALK_VISITED_DESTRUCTOR: u32 = 0x00fc_af60;
const WALK_DEPTH: u32 = 0x011c_a1e8;
const WALK_BEST_WORLD: u32 = 0x011c_a1e4;
const WALK_BEST_POSITION: u32 = 0x011c_a1ec;
const WALK_BEST_ROOM: u32 = 0x0118_b6f4;
const ORIGIN: u32 = 0x011f_426c;
/// The container of cells or doors: its constructor, add (`thiscall(list, &item)`), clear and
/// destructor.
const LIST_CONSTRUCT: u32 = 0x0048_f200;
const LIST_ADD: u32 = 0x0055_97d0;
const LIST_CLEAR: u32 = 0x0055_9c30;
const LIST_DESTRUCT: u32 = 0x0055_9810;
/// The world space's own walk (`thiscall(world, point_a, limit_a, point_b, limit_b, callback,
/// context)`).
const WORLD_SPACE_WALK: u32 = 0x0058_85f0;
/// Doors: their base form type, the excluded door form (a global), the array append
/// (`thiscall(array, &item)`), the form flags `0x820` test, the object filter of the base form and
/// the linked list's front insert.
const FORM_TYPE_DOOR: u8 = 0x1c;
const EXCLUDED_DOOR: u32 = 0x011c_a258;
const ARRAY_APPEND: u32 = 0x007c_b2e0;
const FORM_FLAGS_820: u32 = 0x0043_7b90;
const OBJECT_FILTER_USABLE: u32 = 0x0051_94d0;
const LIST_INSERT_FRONT: u32 = 0x005a_e3d0;
/// The reattach check's callees: the game time and its object, the cell's detach time and its set
/// (`(cell, 0, 0)`), the cell's encounter zone, the zone's delay, test and test of the cell.
const GAME_TIME_NOW: u32 = 0x0086_7e30;
const GAME_TIME: u32 = 0x011d_e7b8;
const CELL_DETACH_TIME: u32 = 0x0054_6af0;
const CELL_SET_DETACH_TIME: u32 = 0x0054_6b10;
const DETACHED_FOREVER: u32 = u32::MAX;
const CELL_ENCOUNTER_ZONE: u32 = 0x0054_6c20;
const ZONE_DELAY: u32 = 0x0052_6100;
const ZONE_TEST: u32 = 0x0052_62a0;
const ZONE_TEST_CELL: u32 = 0x0052_6120;
/// The reference's tests and steps there: persistence, the actor's time check (`(actor, now)`),
/// `00577de0`, the destruction flag, its form and its apply (`(destruction, reference)`), the
/// encounter zone, the death test, the deletion, the position and rotation set, the lock, the test
/// of a type 0x1d form and the data handler (a global).
const REFERENCE_PERSISTS: u32 = 0x0056_53d0;
const ACTOR_TIME_CHECK: u32 = 0x0088_1c90;
const REFERENCE_TEST_577DE0: u32 = 0x0057_7de0;
const REFERENCE_DESTRUCTIBLE: u32 = 0x0045_2370;
const BASE_DESTRUCTION: u32 = 0x0047_5400;
const DESTRUCTION_APPLY: u32 = 0x0047_7090;
const REFERENCE_ENCOUNTER_ZONE: u32 = 0x0056_7d20;
const ACTOR_IS_DEAD: u32 = 0x0087_f4a0;
const MARK_AS_DELETED: u32 = 0x0057_2270;
const SET_LOCATION: u32 = 0x0057_5830;
const SET_ROTATION: u32 = 0x0057_5700;
const REFERENCE_LOCK: u32 = 0x0056_9250;
const REFERENCE_TEST_565450: u32 = 0x0056_5450;
const LIST_POP_FRONT: u32 = 0x0063_f7b0;
const DATA_HANDLER_POINTER: u32 = 0x011c_3f2c;
/// The cell's world space (`TESObjectCELL::GetWorldSpace`).
const CELL_WORLD_SPACE: u32 = 0x0054_ddd0;
/// The form types the reattach check treats apart: containers, the actor bases' range, the type
/// 0x1d forms that may be reset and the type 0x26 ones that are emptied.
const FORM_TYPE_CONTAINER: u8 = 0x1b;
const FORM_TYPE_ACTOR_BELOW: u8 = 0x29;
const FORM_TYPE_ACTOR_LAST: u8 = 0x2b;
const FORM_TYPE_RESETTABLE: u8 = 0x1d;
const FORM_TYPE_EMPTIED: u8 = 0x26;
/// The type descriptors of the cast of a type 0x1d base form, and the slot of its +0x3c object that says it may be reset.
const RTTI_FORM: u32 = 0x0118_3108;
const RTTI_RESETTABLE: u32 = 0x0118_39dc;
const RESETTABLE_PART: u32 = 0x3c;
const RESETTABLE_SLOT: u32 = 4;
/// The flag `Script::SetActionFlag` gives every reference at the end.
const ACTION_FLAG_RESET: u32 = 0x8000_0000;
/// JIP LN's sites in the reattach check.
const SITE_RESPAWN_EXTRA_LIST: u32 = 0x0054_e2a4;
const SITE_KEEP_ASH_PILE: u32 = 0x0054_e421;
const SITE_CLEAR_ASH_PILES: u32 = 0x0054_e4e1;
/// The marker base form (a global), the player (a global), the reference's constructor and size,
/// the game's allocator, the reference's base form and owner set, and the cell's `AddReference`.
const MARKER_FORM: u32 = 0x011c_3f40;
const PLAYER_POINTER: u32 = 0x011d_ea3c;
const ALLOCATE: u32 = 0x0040_1000;
const REFERENCE_SIZE: u32 = 0x68;
const REFERENCE_CONSTRUCT: u32 = 0x0055_a2f0;
const SET_BASE_FORM: u32 = 0x0057_5690;
const SET_OWNER: u32 = 0x0056_7ad0;
const CELL_ADD_REFERENCE: u32 = 0x0054_8230;
/// The marker's take of the cell's items: the test of a type 0x1e form, the container's test of a
/// type (`cdecl(type)`), the take (`thiscall(target, item, count, 0, 0)`) and the pick-up mark.
const FORM_TYPE_TAKEN_TESTED: u8 = 0x1e;
const FORM_TYPE_1E_TEST: u32 = 0x0046_f070;
const CONTAINER_HOLDS_TYPE: u32 = 0x0048_1f30;
const TAKE_ITEM: u32 = 0x0057_4b30;
const MARK_PICKED_UP: u32 = 0x0057_2230;
/// The scene node walk: the reference's actor part (+0xac), its two byte tests, the child's flag
/// test and the collision's synchronise (`cdecl(child, 2)`).
const ACTOR_PART: u32 = 0xac;
const PART_BYTE_41: u32 = 0x0055_2490;
const PART_BYTE_8C: u32 = 0x0055_24b0;
const NODE_FLAG_100000: u32 = 0x0055_2470;
const SYNCHRONIZE: u32 = 0x00c6_c3d0;
const SYNCHRONIZE_MODE: u32 = 2;

/// The cell's reference lock taken and given back (`00541ac0`, `00541ae0`).
#[inline]
fn lock_enter(e: &mut Engine, cell: u32) {
    typed_call!(
        game_update::FAMILY,
        0x0054_1ac0,
        game_update::cells::cell_lock_enter(e, cell)
    );
}

#[inline]
fn lock_leave(e: &mut Engine, cell: u32) {
    typed_call!(
        game_update::FAMILY,
        0x0054_1ae0,
        game_update::cells::cell_lock_leave(e, cell)
    );
}

/// The list's end (`008256d0`: both of the node's words 0).
#[inline]
fn node_is_end(e: &mut Engine, node: u32) -> bool {
    typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
}

#[inline]
fn is_interior(e: &mut Engine, cell: u32) -> bool {
    typed_call!(
        game_update::FAMILY,
        0x0042_5fd0,
        game_update::frame::cell_is_interior(e, cell)
    )
}

#[inline]
fn holds_point(e: &mut Engine, cell: u32, point: u32) -> bool {
    typed_call!(
        game_update::FAMILY,
        0x0055_0200,
        game_update::frame::cell_holds_point(e, cell, point)
    )
}

#[inline]
fn position(e: &mut Engine, reference: u32) -> u32 {
    e.vcall(reference, SLOT_POSITION, &args![]).u32()
}

#[inline]
fn form_flag_20(e: &mut Engine, reference: u32) -> bool {
    typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, reference))
}

#[inline]
fn form_flag_800(e: &mut Engine, reference: u32) -> bool {
    typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, reference))
}

/// The word at `teleport` (`00559450`).
#[inline]
fn first_word(e: &mut Engine, at: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, at))
}

/// The vector constructor (`006815c0`, which answers `this`).
#[inline]
fn vector_new(e: &mut Engine, vector: u32) {
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, vector));
}

fn copy_vector(e: &mut Engine, to: u32, from: u32) {
    for at in (0..VECTOR_SIZE).step_by(4) {
        let word = e.mem.u32(from.wrapping_add(at));
        e.mem.set_u32(to.wrapping_add(at), word);
    }
}

/// `thiscall(list, &item)`: the item in a 4-byte local, its address handed on.
fn add_by_address(e: &mut Engine, add: u32, list: u32, item: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), item);
        e.call(add, &args![list, slot]);
    });
}

/// `FLD dword; FCOMP qword [010231b0]; test ah, 0x44; jnp`: the limit is set unless it equals
/// `FLT_MAX` (a NaN is unordered, so set).
#[inline]
fn limit_is_set(e: &Engine, limit: f32) -> bool {
    f64::from(limit) != e.global::<f64>(FLT_MAX_DOUBLE)
}

/// `FLD`, `FUCOMPP`, `test ah, 0x44`: the two limits equal (never for a NaN).
#[inline]
fn same_limit(a: f32, b: f32) -> bool {
    f64::from(a) == f64::from(b)
}

/// The float the exe pushes with `FLD dword` / `FSTP dword`.
#[inline]
fn pushed(value: f32) -> f32 {
    f32::from_bits(x87_quiet_bits(value.to_bits()))
}

/// The reference out of range of `point` for `limit` (`004b5440(position, point, limit) >= 0`).
fn out_of_range(e: &mut Engine, item: u32, point: u32, limit: f32) -> bool {
    let at = position(e, item);
    typed_call!(
        scene::FAMILY,
        0x004b_5440,
        scene::maths::distance_against(e, Ptr::new(at), Ptr::new(point), pushed(limit))
    ) >= 0
}

/// The two range tests of the walks: out of range of the first point when its limit is set, or of
/// the second when its limit is set and the limits or the points differ.
fn skipped_by_ranges(e: &mut Engine, item: u32, ranges: Ranges) -> bool {
    let Ranges {
        point_a,
        limit_a,
        point_b,
        limit_b,
    } = ranges;
    if limit_is_set(e, limit_a) && out_of_range(e, item, point_a, limit_a) {
        return true;
    }
    limit_is_set(e, limit_b)
        && (!same_limit(limit_a, limit_b) || !e.call(POINTS_EQUAL, &args![point_a, point_b]).bool())
        && out_of_range(e, item, point_b, limit_b)
}

/// `limit - distance(item, point)` as the exe stores it: `FSUBR dword` of the distance's `ST0` at
/// the thread's precision, `FSTP dword`.
fn room_in(e: &mut Engine, item: u32, point: u32, limit: f32) -> f32 {
    let distance = e.call(REFERENCE_DISTANCE, &args![item, point]).f64();
    f32::from_bits(x87_store32(x87_sub(x87_m32(limit.to_bits()), distance)))
}

/// The least room the reference has left in the set limits (the second only when it differs from
/// the first), `FLT_MAX` for none.
fn room_left(e: &mut Engine, item: u32, ranges: Ranges) -> f32 {
    let mut room = pushed(e.global::<f32>(FLT_MAX_FLOAT));
    if limit_is_set(e, ranges.limit_a) {
        let left = room_in(e, item, ranges.point_a, ranges.limit_a);
        if left < room {
            room = left;
        }
    }
    if limit_is_set(e, ranges.limit_b) && !same_limit(ranges.limit_b, ranges.limit_a) {
        let left = room_in(e, item, ranges.point_b, ranges.limit_b);
        if left < room {
            room = left;
        }
    }
    room
}

/// The two points and their limits of a walk.
#[derive(Clone, Copy)]
struct Ranges {
    point_a: u32,
    limit_a: f32,
    point_b: u32,
    limit_b: f32,
}

/// Whether the reference may take the player's place: anywhere in an interior, in an exterior
/// where the cell holds its position.
fn usable_position(e: &mut Engine, cell: u32, item: u32) -> bool {
    if is_interior(e, cell) {
        return true;
    }
    let at = position(e, item);
    holds_point(e, cell, at)
}

/// The first reference of base form `marker` (a global) with a usable position, kept in `slot`.
fn remember_marker(e: &mut Engine, cell: u32, item: u32, marker: u32, slot: &mut u32) {
    if *slot == 0 && base_form(e, item) == e.global::<u32>(marker) && usable_position(e, cell, item)
    {
        *slot = item;
    }
}

// Typed from 0054d090
/// `TESObjectCELL::DetermineCOCPlacement` (Xbox PDB), `thiscall(cell, out_position, out_rotation)`,
/// `ret 8`: where "center on cell" puts the player. Under the reference lock, of the references
/// without form flag `0x20`, the first usable one of each marker (`011ca24c`, `011ca244`,
/// `011ca248`), of base form type 0x20 and of any kind; the first door whose teleport's target has
/// teleport data at a usable position writes that position at once. The position (and for the
/// `011ca24c` and `011ca248` markers the rotation, `00430830`) comes from the first found in the
/// exe's order. An exterior cell with land raises the height to the land's and the water's.
pub fn determine_coc_placement(e: &mut Engine, this: u32, out_position: u32, out_rotation: u32) {
    lock_enter(e, this);
    let (mut marker_244, mut marker_248, mut marker_24c) = (0, 0, 0);
    let (mut fallback, mut any) = (0, 0);
    let mut teleported = false;
    let mut cursor = this.wrapping_add(CELL_REFERENCES);
    while cursor != 0 && !node_is_end(e, cursor) {
        let item = node_item(e, cursor);
        if !form_flag_20(e, item) {
            remember_marker(e, this, item, COC_MARKER_24C, &mut marker_24c);
            remember_marker(e, this, item, COC_MARKER_244, &mut marker_244);
            remember_marker(e, this, item, COC_MARKER_248, &mut marker_248);
            if !teleported {
                teleported = teleport_position(e, this, item, out_position);
            }
            if fallback == 0 {
                let base = base_form(e, item);
                if form_type(e, base) == FORM_TYPE_COC_FALLBACK && usable_position(e, this, item) {
                    fallback = item;
                }
            }
            if usable_position(e, this, item) {
                any = item;
            }
        }
        cursor = node_next(e, cursor);
    }
    lock_leave(e, this);
    if marker_24c != 0 || marker_248 != 0 {
        let marker = if marker_24c != 0 {
            marker_24c
        } else {
            marker_248
        };
        let at = position(e, marker);
        copy_vector(e, out_position, at);
        let rotation = typed_call!(
            extra_data::FAMILY,
            0x0043_0830,
            extra_data::objects::angles_of(e, marker)
        );
        copy_vector(e, out_rotation, rotation);
    } else if marker_244 != 0 {
        let at = position(e, marker_244);
        copy_vector(e, out_position, at);
    } else if !teleported {
        let pick = if fallback != 0 { fallback } else { any };
        if pick != 0 {
            let at = position(e, pick);
            copy_vector(e, out_position, at);
        }
    }
    if !is_interior(e, this) {
        let land = e.call(CELL_LAND, &args![this]).u32();
        if land != 0 {
            raise_to_ground(e, this, land, out_position);
        }
    }
}

/// The position a door leads on to, written to `out` when the teleport's target has teleport data
/// and the position is usable in the cell; whether it was.
fn teleport_position(e: &mut Engine, cell: u32, item: u32, out: u32) -> bool {
    let teleport = e.call(REFERENCE_TELEPORT_DATA, &args![item]).u32();
    if teleport == 0 || first_word(e, teleport) == 0 {
        return false;
    }
    let target = first_word(e, teleport);
    let data = e.call(REFERENCE_TELEPORT_DATA, &args![target]).u32();
    if data == 0 {
        return false;
    }
    let at = e.call(TELEPORT_POSITION, &args![data]).u32();
    e.with_stack(VECTOR_SIZE, |e, local| {
        copy_vector(e, local.addr(), at);
        let usable = is_interior(e, cell) || holds_point(e, cell, local.addr());
        if usable {
            copy_vector(e, out, local.addr());
        }
        usable
    })
}

/// The height at least the land's under the position and the cell's water height.
fn raise_to_ground(e: &mut Engine, cell: u32, land: u32, out: u32) {
    e.with_stack(4, |e, height| {
        e.mem.set_f32(height.addr(), 0.0);
        e.call(LAND_HEIGHT, &args![land, out, height]);
        let water = f32::from_bits(x87_store32(e.call(CELL_WATER_HEIGHT, &args![cell]).f64()));
        if e.mem.f32(height.addr()) < water {
            e.mem.set_f32(height.addr(), water);
        }
        let ground = e.mem.f32(height.addr());
        let z = out.wrapping_add(POINT_Z);
        if e.mem.f32(z) < ground {
            e.mem.set_u32(z, ground.to_bits());
        }
    });
}

// Typed from 0054d4b0
/// `cdecl(cell, point_a, limit_a, point_b, limit_b, callback, context)`: [`references_in_range`]
/// over a cell that may be null, which also follows doors (base form type 0x1c, not the form in
/// `011ca258`): into a world space, remembering the door with the most room (the static state at
/// `011ca1e4`, `011ca1ec`, `0118b6f4`), or into an interior cell not yet in the visited container
/// (`011ca1f8`), whose references are walked in turn from the door's target with the room left.
/// The outermost walk (the depth at `011ca1e8` back at 0) that found nothing hands the remembered
/// door to the world space's walk (`005885f0`). Answers 1 when no callback said yes. The visited
/// container and its `atexit` destructor are set up on first use (the guard at `011ca204`).
#[allow(clippy::too_many_arguments)]
pub fn references_in_range_through_doors(
    e: &mut Engine,
    cell: u32,
    point_a: u32,
    limit_a: f32,
    point_b: u32,
    limit_b: f32,
    callback: u32,
    context: u32,
) -> bool {
    let ranges = Ranges {
        point_a,
        limit_a,
        point_b,
        limit_b,
    };
    if cell != 0 {
        lock_enter(e, cell);
    }
    let guard = e.global::<u32>(WALK_GUARD);
    if guard & GUARD_VISITED == 0 {
        e.set_global(WALK_GUARD, guard | GUARD_VISITED);
        e.call(LIST_CONSTRUCT, &args![WALK_VISITED]);
        typed_call!(
            crt::FAMILY,
            0x00ec_658f,
            crt::runtime::atexit(e, Ptr::new(WALK_VISITED_DESTRUCTOR))
        );
    }
    let guard = e.global::<u32>(WALK_GUARD);
    if guard & GUARD_BEST_POSITION == 0 {
        e.set_global(WALK_GUARD, guard | GUARD_BEST_POSITION);
        vector_new(e, WALK_BEST_POSITION);
    }
    let mut found = false;
    if e.global::<u32>(WALK_DEPTH) == 0 {
        copy_vector(e, WALK_BEST_POSITION, ORIGIN);
        e.set_global(WALK_BEST_WORLD, 0u32);
        let room = x87_quiet_bits(e.global::<u32>(FLT_MAX_FLOAT));
        e.set_global(WALK_BEST_ROOM, room);
    }
    if cell != 0 && callback != 0 {
        let depth = e.global::<u32>(WALK_DEPTH);
        e.set_global(WALK_DEPTH, depth.wrapping_add(1));
        add_by_address(e, LIST_ADD, WALK_VISITED, cell);
        e.with_stack(VECTOR_SIZE, |e, doors| {
            let doors = doors.addr();
            e.call(LIST_CONSTRUCT, &args![doors]);
            let mut cursor = cell.wrapping_add(CELL_REFERENCES);
            while cursor != 0 && !found {
                let item = node_item(e, cursor);
                cursor = node_next(e, cursor);
                if item == 0 || skipped_by_ranges(e, item, ranges) {
                    continue;
                }
                if e.call(callback, &args![item, context]).bool() {
                    found = true;
                }
                note_door(e, item, ranges, doors);
            }
            let mut at = first_word(e, doors);
            while at != 0 && !found {
                let door = e.with_stack(4, |e, slot| {
                    e.mem.set_u32(slot.addr(), at);
                    let entry = typed_call!(
                        scene::FAMILY,
                        0x0057_cbe0,
                        scene::frame::list_step(e, Ptr::new(doors), slot)
                    );
                    at = e.mem.u32(slot.addr());
                    e.mem.u32(entry)
                });
                if door != 0 && !walk_through(e, door, ranges, callback, context) {
                    found = true;
                }
            }
            let depth = e.global::<u32>(WALK_DEPTH);
            e.set_global(WALK_DEPTH, depth.wrapping_sub(1));
            typed_call!(FAMILY, 0x0054_da00, visited_cells_drop(e, doors));
        });
    }
    if e.global::<u32>(WALK_DEPTH) == 0 {
        e.call(LIST_CLEAR, &args![WALK_VISITED]);
        let world = e.global::<u32>(WALK_BEST_WORLD);
        if !found && world != 0 {
            let room = pushed(e.global::<f32>(WALK_BEST_ROOM));
            let flt_max = pushed(e.global::<f32>(FLT_MAX_FLOAT));
            e.call(
                WORLD_SPACE_WALK,
                &args![
                    world,
                    WALK_BEST_POSITION,
                    room,
                    point_b,
                    flt_max,
                    callback,
                    context
                ],
            );
            found = true;
        }
    }
    if cell != 0 {
        lock_leave(e, cell);
    }
    !found
}

/// A door of the walk: into a world space it may become the remembered one, into an interior cell
/// not yet visited it goes on the list of doors to walk through.
fn note_door(e: &mut Engine, item: u32, ranges: Ranges, doors: u32) {
    let base = base_form(e, item);
    if form_type(e, base) != FORM_TYPE_DOOR || base_form(e, item) == e.global::<u32>(EXCLUDED_DOOR)
    {
        return;
    }
    let teleport = e.call(REFERENCE_TELEPORT_DATA, &args![item]).u32();
    if teleport == 0 {
        return;
    }
    let world = e.call(TELEPORT_WORLD_SPACE, &args![teleport]).u32();
    let mut target = e.call(TELEPORT_CELL, &args![teleport]).u32();
    if target != 0 && !is_interior(e, target) {
        target = 0;
    }
    if world != 0 {
        let room = room_left(e, item, ranges);
        if e.global::<u32>(WALK_BEST_WORLD) == 0 || e.global::<f32>(WALK_BEST_ROOM) < room {
            e.set_global(WALK_BEST_ROOM, room.to_bits());
            let at = e.call(TELEPORT_POSITION, &args![teleport]).u32();
            copy_vector(e, WALK_BEST_POSITION, at);
            e.set_global(WALK_BEST_WORLD, world);
        }
    } else if target != 0 {
        let visited = e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), target);
            typed_call!(
                dispatch::FAMILY,
                0x0049_c680,
                dispatch::refs::list_find(e, Ptr::new(WALK_VISITED), slot.cast(), 0)
            )
        });
        if visited == 0 {
            add_by_address(e, LIST_ADD, doors, item);
        }
    }
}

/// The walk on from a door's target with the room the door has left; its answer.
fn walk_through(e: &mut Engine, door: u32, ranges: Ranges, callback: u32, context: u32) -> bool {
    let room = room_left(e, door, ranges);
    let teleport = e.call(REFERENCE_TELEPORT_DATA, &args![door]).u32();
    let at = e.call(TELEPORT_POSITION, &args![teleport]).u32();
    let target = e.call(TELEPORT_CELL, &args![teleport]).u32();
    let flt_max = pushed(e.global::<f32>(FLT_MAX_FLOAT));
    e.call(
        0x0054_d4b0,
        &args![
            target,
            at,
            pushed(room),
            ranges.point_b,
            flt_max,
            callback,
            context
        ],
    )
    .bool()
}

// Typed from 0054da00
/// The container of visited cells or doors destroyed (`thiscall(this)`, `00559810`).
pub fn visited_cells_drop(e: &mut Engine, this: u32) {
    e.call(LIST_DESTRUCT, &args![this]);
}

// Typed from 0054da20
/// `thiscall(cell, point_a, limit_a, point_b, limit_b, callback, context)`, `ret 0x18`: under the
/// reference lock, the cdecl `callback(reference, context)` (called by address) for every reference
/// within the limits of the two points (a limit equal to `FLT_MAX` is not set; the second point is
/// not tested again when its limit and point equal the first's). Answers 0 at the first yes, else
/// 1; 0 for a null callback.
#[allow(clippy::too_many_arguments)]
pub fn references_in_range(
    e: &mut Engine,
    this: u32,
    point_a: u32,
    limit_a: f32,
    point_b: u32,
    limit_b: f32,
    callback: u32,
    context: u32,
) -> bool {
    if callback == 0 {
        return false;
    }
    let ranges = Ranges {
        point_a,
        limit_a,
        point_b,
        limit_b,
    };
    lock_enter(e, this);
    let mut cursor = this.wrapping_add(CELL_REFERENCES);
    while cursor != 0 && !node_is_end(e, cursor) {
        let item = node_item(e, cursor);
        cursor = node_next(e, cursor);
        if skipped_by_ranges(e, item, ranges) {
            continue;
        }
        if e.call(callback, &args![item, context]).bool() {
            lock_leave(e, this);
            return false;
        }
    }
    lock_leave(e, this);
    true
}

/// A door: base form of type 0x1c that is not the form in `011ca258`.
fn is_door(e: &mut Engine, base: u32) -> bool {
    form_type(e, base) == FORM_TYPE_DOOR && base != e.global::<u32>(EXCLUDED_DOOR)
}

/// A door without the form flags `0x800` and `0x20`.
fn is_listed_door(e: &mut Engine, item: u32) -> bool {
    if form_flag_800(e, item) || form_flag_20(e, item) {
        return false;
    }
    let base = base_form(e, item);
    is_door(e, base)
}

// Typed from 0054db50
/// `thiscall(cell, array)`, `ret 4`: under the reference lock, every door of the cell (no form flag
/// `0x800` or `0x20`) with teleport data appended to the array (`007cb2e0`).
pub fn door_references(e: &mut Engine, this: u32, list: u32) {
    lock_enter(e, this);
    let mut cursor = this.wrapping_add(CELL_REFERENCES);
    while cursor != 0 {
        let item = node_item(e, cursor);
        if item != 0
            && is_listed_door(e, item)
            && e.call(REFERENCE_TELEPORT_DATA, &args![item]).u32() != 0
        {
            add_by_address(e, ARRAY_APPEND, list, item);
        }
        cursor = node_next(e, cursor);
    }
    lock_leave(e, this);
}

// Typed from 0054dc00
/// `thiscall(cell, point, radius, array)`, `ret 0xc`: under the reference lock, every door of the
/// cell (no form flag `0x820`, `00437b90`) with teleport data whose squared distance from `point` is
/// below `radius * radius` appended to the array. Answers the array's size (`0044ddc0`), 0 for a
/// null array.
pub fn door_references_near(e: &mut Engine, this: u32, point: u32, radius: f32, list: u32) -> u32 {
    if list == 0 {
        return 0;
    }
    let radius_squared = f32::from_bits(x87_mul_store32(radius.to_bits(), radius.to_bits()));
    lock_enter(e, this);
    let mut cursor = this.wrapping_add(CELL_REFERENCES);
    while cursor != 0 {
        let item = node_item(e, cursor);
        if item != 0 && !e.call(FORM_FLAGS_820, &args![item]).bool() {
            let base = base_form(e, item);
            if is_door(e, base) && e.call(REFERENCE_TELEPORT_DATA, &args![item]).u32() != 0 {
                let at = position(e, item);
                e.with_stack(VECTOR_SIZE, |e, offset| {
                    typed_call!(
                        pathing::FAMILY,
                        0x0043_9ef0,
                        pathing::point::subtract(
                            e,
                            Ptr::<NiPoint3>::new(point),
                            offset.cast(),
                            Ptr::new(at)
                        )
                    );
                    let squared = typed_call!(
                        pathing::FAMILY,
                        0x004a_7290,
                        pathing::point::length_squared(e, offset.cast())
                    );
                    if squared < radius_squared {
                        add_by_address(e, ARRAY_APPEND, list, item);
                    }
                });
            }
        }
        cursor = node_next(e, cursor);
    }
    lock_leave(e, this);
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, list))
}

// Typed from 0054dcf0
/// `thiscall(cell, list)`, `ret 4`: under the reference lock, every door of the cell (no form flag
/// `0x800` or `0x20`) that has teleport data or whose base form passes the object filter
/// (`005194d0`) put at the front of the linked list (`005ae3d0`). Nothing for a null list.
pub fn usable_door_references(e: &mut Engine, this: u32, list: u32) {
    if list == 0 {
        return;
    }
    lock_enter(e, this);
    let mut cursor = this.wrapping_add(CELL_REFERENCES);
    while cursor != 0 {
        let item = node_item(e, cursor);
        if item != 0 && is_listed_door(e, item) {
            let base = base_form(e, item);
            if e.call(REFERENCE_TELEPORT_DATA, &args![item]).u32() != 0
                || e.call(OBJECT_FILTER_USABLE, &args![base]).bool()
            {
                add_by_address(e, LIST_INSERT_FRONT, list, item);
            }
        }
        cursor = node_next(e, cursor);
    }
    lock_leave(e, this);
}

/// The reference's slot 0x208 with whether its base form does not respawn (`0056ae60`).
fn set_persistent_unless_respawning(e: &mut Engine, item: u32) {
    let respawns = typed_call!(
        FAMILY,
        0x0056_ae60,
        super::refr_members::base_respawns(e, item)
    );
    e.vcall(item, SLOT_SET_PERSISTENT, &args![u32::from(!respawns)]);
}

#[inline]
fn actor_time_check(e: &mut Engine, actor: u32, now: u32) -> bool {
    e.call(ACTOR_TIME_CHECK, &args![actor, now]).bool()
}

/// The reattach check of a cell with no detach time: persistent containers, and persistent actors
/// that pass their time check, get their slot 0x208.
fn mark_persistent(e: &mut Engine, this: u32, now: u32) {
    lock_enter(e, this);
    let mut cursor = this.wrapping_add(CELL_REFERENCES);
    while cursor != 0 && !node_is_end(e, cursor) {
        let item = node_item(e, cursor);
        cursor = node_next(e, cursor);
        let base = base_form(e, item);
        let kind = form_type(e, base);
        if kind == FORM_TYPE_CONTAINER {
            if e.call(REFERENCE_PERSISTS, &args![item]).bool() {
                set_persistent_unless_respawning(e, item);
            }
        } else if kind > FORM_TYPE_ACTOR_BELOW
            && kind <= FORM_TYPE_ACTOR_LAST
            && e.call(REFERENCE_PERSISTS, &args![item]).bool()
            && actor_time_check(e, item, now)
        {
            set_persistent_unless_respawning(e, item);
        }
    }
    lock_leave(e, this);
}

/// The actor's dropped items (`ExtraDroppedItemList`) cleared one by one (each one's own dropper
/// cleared, the item deleted unless slot 0x160 says it is), then the list removed. `list` is the
/// extra data list the dropped item list is read from.
fn clear_dropped_items(e: &mut Engine, actor: u32, list: u32) {
    let dropped = typed_call!(
        extra_data::FAMILY,
        0x0041_df90,
        extra_data::links::dropped_item_list(e, list)
    );
    if dropped == 0 {
        return;
    }
    while dropped != 0 && !node_is_end(e, dropped) {
        let item = node_item(e, dropped);
        typed_call!(
            extra_data::FAMILY,
            0x0041_de40,
            extra_data::links::add_dropped_item(e, extra_list(item), 0)
        );
        if !e.vcall(item, SLOT_IS_DELETED, &args![]).bool() {
            e.call(MARK_AS_DELETED, &args![item]);
        }
        e.call(LIST_POP_FRONT, &args![dropped]);
    }
    typed_call!(
        extra_data::FAMILY,
        0x0041_dfd0,
        extra_data::links::remove_dropped_item_list(e, extra_list(actor))
    );
}

/// Neither deleted (slot 0x160) nor held by `00577de0`.
fn may_go(e: &mut Engine, item: u32) -> bool {
    !e.vcall(item, SLOT_IS_DELETED, &args![]).bool()
        && !e.call(REFERENCE_TEST_577DE0, &args![item]).bool()
}

/// A dead actor brought back: slot 0x324(1, 0, 0), its dropped items cleared, and put back at its
/// start position and rotation when it starts in the cell or in the cell's world space at a point
/// the cell holds.
fn respawn(e: &mut Engine, cell: u32, actor: u32) {
    e.vcall(actor, SLOT_ACTOR_RESURRECT, &args![1u32, 0u32, 0u32]);
    // JIP LN's `bNPCWeaponMods` answers the actor's extra data list in place of `005d43c0`.
    let jip = if e.jip_patches() & engine_core::extend::jip_patches::NPC_WEAPON_MODS != 0 {
        e.site(SITE_RESPAWN_EXTRA_LIST, &[actor])
    } else {
        None
    };
    let list = jip.unwrap_or_else(|| extra_list(actor));
    clear_dropped_items(e, actor, list);
    e.with_stack(VECTOR_SIZE, |e, placed| {
        e.vcall(actor, SLOT_START_POSITION, &args![placed]);
        let back = e.vcall(actor, SLOT_START_CELL, &args![]).u32() == cell || {
            let world = e.vcall(actor, SLOT_START_WORLD, &args![]).u32();
            world == e.call(CELL_WORLD_SPACE, &args![cell]).u32()
                && holds_point(e, cell, placed.addr())
        };
        if back {
            e.call(SET_LOCATION, &args![actor, placed]);
            e.with_stack(VECTOR_SIZE, |e, buffer| {
                let rotation = e.vcall(actor, SLOT_START_ROTATION, &args![buffer]).u32();
                let words = [0, 4, 8].map(|at| e.mem.u32(rotation.wrapping_add(at)));
                e.call(SET_ROTATION, &args![actor, words[0], words[1], words[2]]);
            });
        }
    });
}

/// An actor slot 0x22c says goes: deleted with its ash pile (unless JIP LN keeps the pile), and
/// its dropped items cleared.
fn delete_actor(e: &mut Engine, actor: u32) {
    if may_go(e, actor) {
        e.call(MARK_AS_DELETED, &args![actor]);
        let keep_ash_pile = e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0
            && e.site(SITE_KEEP_ASH_PILE, &[actor]).is_some();
        if !keep_ash_pile {
            let ash = typed_call!(
                extra_data::FAMILY,
                0x0041_e310,
                extra_data::links::ash_pile_ref(e, extra_list(actor))
            );
            if ash != 0 {
                e.call(MARK_AS_DELETED, &args![ash]);
            }
        }
    }
    clear_dropped_items(e, actor, extra_list(actor));
}

/// A reference that is no actor, by its base form's type: a container that respawns is made non
/// persistent and locked again when its changes are not empty; with JIP LN's fixes its ash pile
/// handler takes every other type; a type 0x1d form with flag `0x20` may be reset (slot 0xc4(0)); a
/// type 0x26 one is emptied.
fn reset_object(e: &mut Engine, item: u32) {
    let base = base_form(e, item);
    let kind = form_type(e, base);
    if kind == FORM_TYPE_CONTAINER {
        if typed_call!(
            FAMILY,
            0x0056_ae60,
            super::refr_members::base_respawns(e, item)
        ) {
            e.vcall(item, SLOT_SET_PERSISTENT, &args![0u32]);
            if container_changes(e, item) != 0 {
                let changes = container_changes(e, item);
                if !typed_call!(
                    extra_data::FAMILY,
                    0x0042_cde0,
                    extra_data::classes::list_at_is_empty(e, changes)
                ) {
                    e.call(REFERENCE_LOCK, &args![item]);
                }
            }
        }
    } else if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0
        && e.site(SITE_CLEAR_ASH_PILES, &[item, base]).is_some()
    {
        // JIP LN's ash pile handler replaces the type tests and goes on past them.
    } else if kind == FORM_TYPE_RESETTABLE {
        if form_flag_20(e, item)
            && !e.call(REFERENCE_TEST_565450, &args![item]).bool()
            && !e.vcall(item, SLOT_IS_DELETED, &args![]).bool()
        {
            let base = base_form(e, item);
            let cast = typed_call!(
                crt::FAMILY,
                0x00ec_43fb,
                crt::rtti::rt_dyn_cast(e, base, 0, RTTI_FORM, RTTI_RESETTABLE, 0)
            );
            if cast != 0 {
                let part = cast.wrapping_add(RESETTABLE_PART);
                if e.vcall(part, RESETTABLE_SLOT, &args![]).bool() {
                    e.vcall(item, SLOT_RESET, &args![0u32]);
                }
            }
        }
    } else if kind == FORM_TYPE_EMPTIED {
        typed_call!(
            forms::FAMILY,
            0x0048_4580,
            forms::tesform::set_empty(e, item, false)
        );
    }
}

#[inline]
fn container_changes(e: &mut Engine, item: u32) -> u32 {
    typed_call!(
        extra_data::FAMILY,
        0x0041_8520,
        extra_data::access::container_changes(e, extra_list(item))
    )
}

/// The reattach check's view of the detach: whether it lasted forever (-1), was long enough, and
/// what the check answers.
struct Detach {
    forever: bool,
    long_enough: bool,
    answer: u8,
}

// Typed from 0054df30
/// `thiscall(cell)`: the cell's references when it is loaded again after a detach; answers whether
/// the detach lasted long enough (0 at once while the game loader's flag `0042ce10` is set). With no
/// detach time (`00546af0`) persistent containers and actors get their slot 0x208, answering 1.
/// Otherwise the game time (`00867e30`) against the encounter zone's delay decides, and every
/// reference is reset as its kind asks; each gets its action list set up again
/// (`Script::InitActionList`, `SetActionFlag(0x80000000)`) and the detach time is cleared
/// (`00546b10(0, 0)`). JIP LN's sites: the respawned actor's extra list (`0054e2a4`), the ash pile
/// kept (`0054e421`) and the ash piles' handler (`0054e4e1`).
pub fn reattach_references(e: &mut Engine, this: u32) -> u8 {
    let loader = e.global::<u32>(GAME_LOADER_POINTER);
    if typed_call!(
        extra_data::FAMILY,
        0x0042_ce10,
        extra_data::classes::flag_2_of_244(e, loader)
    ) {
        return 0;
    }
    let now = e.call(GAME_TIME_NOW, &args![GAME_TIME]).u32();
    let detach_time = e.call(CELL_DETACH_TIME, &args![this]).u32();
    if detach_time == 0 {
        mark_persistent(e, this, now);
        return 1;
    }
    let zone = e.call(CELL_ENCOUNTER_ZONE, &args![this]).u32();
    let detach = if detach_time == DETACHED_FOREVER {
        Detach {
            forever: true,
            long_enough: true,
            answer: 1,
        }
    } else {
        let elapsed = now.wrapping_sub(detach_time);
        let long_enough = elapsed > e.call(ZONE_DELAY, &args![]).u32();
        let answer = if zone == 0 {
            u8::from(long_enough)
        } else if e.call(ZONE_TEST, &args![zone]).bool() {
            e.call(ZONE_TEST_CELL, &args![zone, this]).u8()
        } else {
            0
        };
        Detach {
            forever: false,
            long_enough,
            answer,
        }
    };
    lock_enter(e, this);
    let mut cursor = this.wrapping_add(CELL_REFERENCES);
    while cursor != 0 && !node_is_end(e, cursor) {
        let item = node_item(e, cursor);
        cursor = node_next(e, cursor);
        if reset_reference(e, this, item, now, zone, &detach) {
            let list = extra_list(item);
            typed_call!(FAMILY, 0x005a_c190, super::init_action_list(e, item, list));
            e.call(
                SCRIPT_SET_ACTION_FLAG,
                &args![item, extra_list(item), ACTION_FLAG_RESET],
            );
        }
    }
    lock_leave(e, this);
    e.call(CELL_SET_DETACH_TIME, &args![this, 0u32, 0u32]);
    detach.answer
}

/// One reference of [`reattach_references`]'s walk; whether the walk goes on to its action list.
fn reset_reference(e: &mut Engine, cell: u32, item: u32, now: u32, zone: u32, d: &Detach) -> bool {
    if d.forever {
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, item));
        let handler = e.global::<u32>(DATA_HANDLER_POINTER);
        if typed_call!(
            save::FAMILY,
            0x0046_9860,
            save::refs::is_created_id(e, Ptr::new(handler), id)
        ) {
            if may_go(e, item) {
                e.vcall(item, SLOT_RESET, &args![1u32]);
            }
            return false;
        }
    }
    let actor = if is_actor(e, item) { item } else { 0 };
    if actor != 0 {
        if !actor_time_check(e, actor, now) {
            return false;
        }
    } else {
        if d.long_enough && e.call(REFERENCE_DESTRUCTIBLE, &args![item]).bool() {
            let base = base_form(e, item);
            let destruction = e.call(BASE_DESTRUCTION, &args![base]).u32();
            e.call(DESTRUCTION_APPLY, &args![destruction, item]);
            if typed_call!(
                extra_data::FAMILY,
                0x0042_e250,
                extra_data::more_setters::model_swap(e, extra_list(item))
            ) != 0
            {
                typed_call!(
                    forms::FAMILY,
                    0x0048_4610,
                    forms::tesform::set_flag_2000(e, item, true)
                );
            }
        }
        let item_zone = e.call(REFERENCE_ENCOUNTER_ZONE, &args![item]).u32();
        let skipped = if item_zone == zone {
            d.answer == 0
        } else {
            item_zone != 0 && !e.call(ZONE_TEST, &args![item_zone]).bool()
        };
        if skipped {
            return false;
        }
    }
    if actor != 0 {
        if e.call(ACTOR_IS_DEAD, &args![actor]).bool() {
            respawn(e, cell, actor);
        } else if e
            .vcall(actor, SLOT_ACTOR_SHOULD_DELETE, &args![0u32])
            .bool()
        {
            delete_actor(e, actor);
        }
    } else {
        reset_object(e, item);
    }
    true
}

// Typed from 00551110
/// `thiscall(cell)`: under the reference lock, the first reference whose base form is the marker
/// form (the global at `011c3f40`), 0 when there is none.
pub fn first_marker_reference(e: &mut Engine, this: u32) -> u32 {
    let mut found = 0;
    lock_enter(e, this);
    let mut cursor = this.wrapping_add(CELL_REFERENCES);
    while cursor != 0 {
        let item = node_item(e, cursor);
        if item != 0 && base_form(e, item) == e.global::<u32>(MARKER_FORM) {
            found = item;
            break;
        }
        cursor = node_next(e, cursor);
    }
    lock_leave(e, this);
    found
}

#[inline]
fn parent_cell(e: &mut Engine, reference: u32) -> u32 {
    typed_call!(
        ai_queries::FAMILY,
        0x008d_6f30,
        ai_queries::queries::word_at_40(e, reference)
    )
}

/// The frame of [`new_marker_reference`]: the rotation at its start and the position after it.
const MARKER_FRAME: u32 = 0x20;
const MARKER_POSITION: u32 = 0x10;

// Typed from 00551180
/// `thiscall(cell, source)`, `ret 4`: a new reference (0x68 bytes) of the marker form (the global at
/// `011c3f40`) added to the cell (`AddReference(reference, 0)`), at the position of `source` when it
/// is in the cell, else the player's when the player is, else where `DetermineCOCPlacement` puts
/// it; owned by the player's base form, and given the cell's items (`005512f0`).
pub fn new_marker_reference(e: &mut Engine, this: u32, source: u32) -> u32 {
    e.with_stack(MARKER_FRAME, |e, frame| {
        let rotation = frame.addr();
        let at = rotation.wrapping_add(MARKER_POSITION);
        vector_new(e, at);
        let from = if source != 0 && parent_cell(e, source) == this {
            source
        } else {
            let player = e.global::<u32>(PLAYER_POINTER);
            if parent_cell(e, player) == this {
                player
            } else {
                0
            }
        };
        if from != 0 {
            let position = position(e, from);
            copy_vector(e, at, position);
        } else {
            vector_new(e, rotation);
            typed_call!(
                FAMILY,
                0x0054_d090,
                determine_coc_placement(e, this, at, rotation)
            );
        }
        let memory = e.call(ALLOCATE, &args![REFERENCE_SIZE]).u32();
        let reference = if memory != 0 {
            e.call(REFERENCE_CONSTRUCT, &args![memory]).u32()
        } else {
            0
        };
        e.call(SET_LOCATION, &args![reference, at]);
        let marker = e.global::<u32>(MARKER_FORM);
        e.call(SET_BASE_FORM, &args![reference, marker]);
        let player = e.global::<u32>(PLAYER_POINTER);
        let owner = base_form(e, player);
        e.call(SET_OWNER, &args![reference, owner]);
        typed_call!(FAMILY, 0x0055_12f0, marker_takes_items(e, this, reference));
        e.call(CELL_ADD_REFERENCE, &args![this, reference, 0u32]);
        reference
    })
}

// Typed from 005512f0
/// `thiscall(cell, target)`, `ret 4`: when `target` has the marker form (the global at `011c3f40`),
/// under the reference lock every reference without form flag `0x20` or `0x800` whose base form's
/// type is 0x1e and passes `0046f070`, or is another type the container test (`00481f30`) takes, is
/// taken by `target` with its count (`00574b30(target, item, count, 0, 0)`) and marked picked up.
pub fn marker_takes_items(e: &mut Engine, this: u32, target: u32) {
    if target == 0 || base_form(e, target) != e.global::<u32>(MARKER_FORM) {
        return;
    }
    lock_enter(e, this);
    let mut cursor = this.wrapping_add(CELL_REFERENCES);
    while cursor != 0 {
        let item = node_item(e, cursor);
        if item != 0 && !form_flag_20(e, item) && !form_flag_800(e, item) {
            let base = base_form(e, item);
            let kind = form_type(e, base);
            let take = if kind == FORM_TYPE_TAKEN_TESTED {
                let base = base_form(e, item);
                e.call(FORM_TYPE_1E_TEST, &args![base]).bool()
            } else {
                e.call(CONTAINER_HOLDS_TYPE, &args![u32::from(kind)]).bool()
            };
            if take {
                let count = typed_call!(
                    extra_data::FAMILY,
                    0x0041_8770,
                    extra_data::access::count(e, extra_list(item))
                );
                let count = i32::from(i16::from_ne_bytes(count.to_ne_bytes()));
                e.call(TAKE_ITEM, &args![target, item, count, 0u32, 0u32]);
                e.call(MARK_PICKED_UP, &args![item]);
            }
        }
        cursor = node_next(e, cursor);
    }
    lock_leave(e, this);
}

// Typed from 00552390
/// `TESObjectCELL::SyncActorNodeToHavok` (Xbox PDB), `cdecl(node)`: for each child of the node (the
/// count asked again each pass) that belongs to an actor (`FindReferenceFor3D`, slot 0x100) whose
/// part at +0xac has its byte test `00552490` and not `005524b0`, when the child has no flag
/// `0x100000` and the actor is not in dialogue with the player, `Synchronize(child, 2)`.
pub fn sync_actor_nodes_to_havok(e: &mut Engine, node: u32) {
    let mut index = 0u32;
    while index
        < u32::from(typed_call!(
            dispatch::FAMILY,
            0x0043_b480,
            dispatch::scene::child_count(e, Ptr::<NiNode>::new(node))
        ))
    {
        let child = typed_call!(
            dispatch::FAMILY,
            0x0043_b4a0,
            dispatch::scene::child(e, Ptr::<NiNode>::new(node), index)
        )
        .addr();
        if child != 0 {
            sync_child(e, child);
        }
        index = index.wrapping_add(1);
    }
}

/// One child of [`sync_actor_nodes_to_havok`]'s node.
fn sync_child(e: &mut Engine, child: u32) {
    let reference = typed_call!(
        scene::FAMILY,
        0x0056_f930,
        scene::helpers::reference_for_3d(e, child)
    );
    if reference == 0 || !is_actor(e, reference) {
        return;
    }
    let part_of = |e: &Engine| e.mem.u32(reference.wrapping_add(ACTOR_PART));
    if part_of(e) == 0 {
        return;
    }
    let part = part_of(e);
    if !e.call(PART_BYTE_41, &args![part]).bool() {
        return;
    }
    let part = part_of(e);
    if e.call(PART_BYTE_8C, &args![part]).bool()
        || e.call(NODE_FLAG_100000, &args![child]).bool()
        || typed_call!(
            ai::FAMILY,
            0x0093_3840,
            ai::mobile_object::in_dialogue_with_player(e, Ptr::new(reference))
        )
    {
        return;
    }
    e.call(SYNCHRONIZE, &args![child, SYNCHRONIZE_MODE]);
}
