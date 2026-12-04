//! The per-frame passes over the loaded cells: see the family's documentation ([`super`]) for what
//! is done in place and what stays by address.

use super::{
    cell_frame, form_type, grid_side, grid_slot, grids_to_load, node_item, node_next, ref_3d,
    CELL_LOADED, CELL_LOADED_DATA, CELL_REFERENCES, CELL_STATE, FAMILY, TES_GRID,
    TES_INTERIOR_CELL,
};
use crate::{cell_refs, dispatch, multibound, pathing};
use engine_core::ptr::Ptr;
use engine_core::x87::{fistp_chop64, x87_quiet};
use engine_core::{args, typed_call, Engine};

/// The count `TES::RunAnimations` clears first.
const ANIMATION_COUNT: u32 = 0x011c_56e8;
/// The loaded data's animated reference map (+0xc): the reference and its node.
const ANIMATED_REFERENCES: u32 = 0xc;
/// The map's first position (`thiscall(map)`) and its step (`thiscall(map, &position, &key,
/// &value)`).
const MAP_FIRST_POSITION: u32 = 0x004b_9ba0;
const MAP_NEXT: u32 = 0x006b_7f20;
/// A reference's slots: the animation update (0x1e0), the sound exclusion pair (0x21c, 0x22c) and
/// its position (0x1f4); a node's update (0xc0); the exterior world's step (0xc4).
const SLOT_ANIMATE: u32 = 0x1e0;
/// `TESObjectREFR`'s body of the animation update slot (`00567050`), answered as its typed call.
const REFERENCE_ANIMATION_STEP: u32 = 0x0056_7050;
const SLOT_HAS_SOUND_EXCLUSION: u32 = 0x21c;
const SLOT_SOUND_EXCLUDED: u32 = 0x22c;
const SLOT_POSITION: u32 = 0x1f4;
const SLOT_NODE_UPDATE: u32 = 0xc0;
const SLOT_WORLD_STEP: u32 = 0xc4;
/// The base form type the animations pass leaves out (0x25).
const FORM_TYPE_SKIPPED: u32 = 0x25;
/// The form flags word (+8) and its flag 0x800.
const FORM_FLAGS: u32 = 8;
const FORM_FLAG_800: u32 = 0x800;
/// The sound pass's callees: the destroyed test, the chance test (`cdecl(float)`), the form's sound
/// name, the distance (`thiscall(source, reference, 0, 0)`) from the player, the chance's divisor
/// (a double), the audio, the sound handle's make, follow, position, priority and play, the sound
/// lookup (`thiscall(holder, out)`, nine words copied into `out`) and the handle's empty call
/// (`00483710`, the dispatch family's).
const REFERENCE_IS_DESTROYED: u32 = 0x0047_7ba0;
const SOUND_CHANCE_TEST: u32 = 0x004d_ff00;
const FORM_SOUND_NAME: u32 = 0x0051_1840;
const REFERENCE_DISTANCE: u32 = 0x0057_23b0;
const PLAYER: u32 = 0x011d_ea3c;
const SOUND_CHANCE_DIVISOR: u32 = 0x0101_79e0;
const AUDIO_GET: u32 = 0x0045_3a70;
const AUDIO_GET_SOUND_HANDLE: u32 = 0x00ad_73b0;
const SOUND_HANDLE_FOLLOW: u32 = 0x00ad_8f20;
const SOUND_HANDLE_SET_POSITION: u32 = 0x00ad_8b60;
const SOUND_HANDLE_SET_PRIORITY: u32 = 0x00ad_9030;
const SOUND_HANDLE_PLAY: u32 = 0x00ad_8830;
const SOUND_HANDLE_SIZE: u32 = 12;
const SOUND_FLAGS: u32 = 0x2102;
const SOUND_PRIORITY: u32 = 0xc0;
const SOUND_LOOKUP: u32 = 0x004e_75d0;
const SOUND_LOOKUP_SIZE: u32 = 0x24;
/// A form's sound flags (+0x48, bit 1: a chance), chance (+0x68, signed), range in hundreds
/// (+0x45) and id (+0xc); the sound holder of a reference (+0x1c).
const FORM_SOUND_FLAGS: u32 = 0x48;
const FORM_SOUND_CHANCE: u32 = 0x68;
const FORM_SOUND_RANGE: u32 = 0x45;
const FORM_ID: u32 = 0xc;
const SOUND_HOLDER: u32 = 0x1c;
/// The grid's two border toggles.
const BORDER_TOGGLE_A: u32 = 0x011c_642c;
const BORDER_TOGGLE_B: u32 = 0x011c_642d;
/// The update record (`thiscall(record, time, a, b)`, 12 bytes), the cell's node (`005497a0`) and an
/// animated node's owner (`009611e0`).
const UPDATE_RECORD_CONSTRUCT: u32 = 0x0043_d410;
const UPDATE_RECORD_SIZE: u32 = 12;
const CELL_NODE: u32 = 0x0054_97a0;
const ANIMATED_NODE_OWNER: u32 = 0x0096_11e0;
/// `TESObjectCELL::spExteriorWorld`'s word (`00559450` reads it).
const EXTERIOR_WORLD: u32 = 0x011c_a0d8;
/// The land quadrants' passes: the centre-only switch, the two 5x5 tables, the marking context, the
/// mark (`thiscall(target, operation, flag)`) and the two operations.
const CENTRE_ONLY: u32 = 0x011c_3c0c;
const QUADRANT_FLAGS_FIRST: u32 = 0x0101_7830;
const QUADRANT_FLAGS_SECOND: u32 = 0x0101_784c;
const MARKING_CONTEXT: u32 = 0x0043_8220;
const MARK: u32 = 0x0044_1130;
const OPERATION_FIRST: u32 = 0x2e;
const OPERATION_SECOND: u32 = 0x34;
/// The cell's quadrant list (its list 2) and an object's slot 0x18 (the marked object).
const QUADRANT_LIST: u32 = 2;
const SLOT_MARKED_OBJECT: u32 = 0x18;
/// The cell's reference lock (+0x80) and the name the exe gives its entry.
const CELL_LOCK: u32 = 0x80;
const CELL_LOCK_NAME: u32 = 0x0102_eaec;

/// Every entry of the cell's animated reference map (`NiTMap`), in the map's order, through its
/// first position (in the loaded data `loaded`) and step. The exe reads the cell's loaded data
/// (+0xc4) again before each step, after the visit's virtual calls, so this does too.
fn for_each_map_entry(
    e: &mut Engine,
    cell: u32,
    loaded: u32,
    mut visit: impl FnMut(&mut Engine, u32, u32),
) {
    e.with_stack(12, |e, scratch| {
        let position = scratch.addr();
        let key = position + 4;
        let value = position + 8;
        let first = e
            .call(MAP_FIRST_POSITION, &args![loaded + ANIMATED_REFERENCES])
            .u32();
        e.mem.set_u32(position, first);
        while e.mem.u32(position) != 0 {
            e.mem.set_u32(key, 0);
            e.mem.set_u32(value, 0);
            let map = e
                .mem
                .u32(cell.wrapping_add(CELL_LOADED_DATA))
                .wrapping_add(ANIMATED_REFERENCES);
            e.call(MAP_NEXT, &args![map, position, key, value]);
            let (k, v) = (e.mem.u32(key), e.mem.u32(value));
            visit(e, k, v);
        }
    });
}

// Typed from 00455640
/// `TES::RunAnimations` (`thiscall(tes)`): clears the animation count ([`clear_animation_count`]),
/// then runs the animations over the loaded interior cell ([`cell_animations`]) or, without one,
/// over the grid ([`grid_animations`]).
pub fn run_animations(e: &mut Engine, this: u32) {
    typed_call!(FAMILY, 0x0045_5680, clear_animation_count(e));
    let interior = e.mem.u32(this.wrapping_add(TES_INTERIOR_CELL));
    if interior != 0 {
        typed_call!(FAMILY, 0x0055_3820, cell_animations(e, interior));
    } else {
        let grid = e.mem.u32(this.wrapping_add(TES_GRID));
        typed_call!(FAMILY, 0x004b_aba0, grid_animations(e, grid));
    }
}

// Typed from 00455680
/// Clears the animation count at `011c56e8`.
pub fn clear_animation_count(e: &mut Engine) {
    e.mem.set_u32(ANIMATION_COUNT, 0);
}

// Typed from 00455690
/// The references' sounds over the loaded interior cell ([`cell_update_ref_sounds`]) or, without
/// one, over the grid ([`grid_ref_sounds`]) (`thiscall(tes)`).
pub fn update_ref_sounds_pass(e: &mut Engine, this: u32) {
    let interior = e.mem.u32(this.wrapping_add(TES_INTERIOR_CELL));
    if interior != 0 {
        typed_call!(FAMILY, 0x0055_38e0, cell_update_ref_sounds(e, interior));
    } else {
        let grid = e.mem.u32(this.wrapping_add(TES_GRID));
        typed_call!(FAMILY, 0x004b_ac20, grid_ref_sounds(e, grid));
    }
}

// Typed from 004baba0
/// The animations of every filled slot's cell ([`cell_animations`]); the grid's side is read at each
/// step (`thiscall(grid)`).
pub fn grid_animations(e: &mut Engine, this: u32) {
    let mut x = 0;
    while x < grid_side(e, this) {
        let mut y = 0;
        while y < grid_side(e, this) {
            let slot = grid_slot(e, this, x, y);
            let cell = e.mem.u32(slot);
            if cell != 0 {
                typed_call!(FAMILY, 0x0055_3820, cell_animations(e, cell));
            }
            y += 1;
        }
        x += 1;
    }
}

// Typed from 004bac20
/// `TESObjectCELL::UpdateRefSounds` ([`cell_update_ref_sounds`]) on the cell of every filled slot;
/// the grid's side is read at each step (`thiscall(grid)`).
pub fn grid_ref_sounds(e: &mut Engine, this: u32) {
    let mut x = 0;
    while x < grid_side(e, this) {
        let mut y = 0;
        while y < grid_side(e, this) {
            let slot = grid_slot(e, this, x, y);
            if slot != 0 {
                let cell = e.mem.u32(slot);
                if cell != 0 {
                    typed_call!(FAMILY, 0x0055_38e0, cell_update_ref_sounds(e, cell));
                }
            }
            y += 1;
        }
        x += 1;
    }
}

// Typed from 00553820
/// A loaded cell's animations (`thiscall(cell)`): with loaded data, every reference of the animated
/// reference map that is not an actor and has a base form whose type is not 0x25 runs its slot
/// 0x1e0 (`TESObjectREFR`'s body, [`cell_frame::reference_animation_step`], as its typed call).
pub fn cell_animations(e: &mut Engine, this: u32) {
    if !typed_call!(FAMILY, 0x0045_0ff0, cell_is_loaded(e, this)) {
        return;
    }
    let loaded = e.mem.u32(this.wrapping_add(CELL_LOADED_DATA));
    if loaded == 0 {
        return;
    }
    for_each_map_entry(e, this, loaded, |e, reference, _node| {
        if cell_refs::is_actor(e, reference) {
            return;
        }
        let base = e.mem.u32(reference.wrapping_add(0x20));
        if base != 0 && form_type(e, base) != FORM_TYPE_SKIPPED {
            if crate::slot_target(e, reference, SLOT_ANIMATE) == REFERENCE_ANIMATION_STEP {
                typed_call!(
                    FAMILY,
                    0x0056_7050,
                    cell_frame::reference_animation_step(e, reference)
                );
            } else {
                e.vcall(reference, SLOT_ANIMATE, &args![]);
            }
        }
    });
}

// Typed from 005538e0
/// `TESObjectCELL::UpdateRefSounds` (`thiscall(cell)`): under the cell's lock, for a loaded cell,
/// every reference of its list up to the first empty node may start its base form's sound
/// ([`reference_sound`]).
pub fn cell_update_ref_sounds(e: &mut Engine, this: u32) {
    typed_call!(FAMILY, 0x0054_1ac0, cell_lock_enter(e, this));
    if typed_call!(FAMILY, 0x0045_0ff0, cell_is_loaded(e, this)) {
        let mut node = this.wrapping_add(CELL_REFERENCES);
        while node != 0 {
            let reference = node_item(e, node);
            if reference == 0 {
                break;
            }
            reference_sound(e, reference);
            node = node_next(e, node);
        }
    }
    typed_call!(FAMILY, 0x0054_1ae0, cell_lock_leave(e, this));
}

/// One reference of [`cell_update_ref_sounds`]: one that is not flagged 0x800 or destroyed, whose
/// sound holder's record has bit 1 ([`sound_record_flag`]), that its slots 0x21c / 0x22c(0) do not
/// exclude, whose form passes the chance test (its chance over the divisor) and has a sound name,
/// and that is nearer the player than the form's range (hundreds of units; the distance's low word
/// as the x87 truncates it) starts the form's sound: a handle for the form's id with flags 0x2102,
/// following the reference's 3D when it has one, at its position, priority 0xc0, played.
fn reference_sound(e: &mut Engine, reference: u32) {
    if e.mem.u32(reference.wrapping_add(FORM_FLAGS)) & FORM_FLAG_800 != 0
        || e.call(REFERENCE_IS_DESTROYED, &args![reference]).bool()
        || !typed_call!(FAMILY, 0x0055_3bb0, sound_record_flag(e, reference))
    {
        return;
    }
    if e.vcall(reference, SLOT_HAS_SOUND_EXCLUSION, &args![])
        .bool()
        && e.vcall(reference, SLOT_SOUND_EXCLUDED, &args![0u32]).bool()
    {
        return;
    }
    let form = typed_call!(
        pathing::FAMILY,
        0x0044_1110,
        pathing::location::world_space(e, Ptr::new(reference))
    );
    if form == 0 {
        return;
    }
    let chance = i32::from(typed_call!(FAMILY, 0x0055_3b60, sound_chance(e, form)));
    let divisor = e.mem.f64(SOUND_CHANCE_DIVISOR);
    #[allow(clippy::cast_possible_truncation)]
    // The quotient stored as a float, as the exe passes it.
    let chance = (f64::from(chance) / divisor) as f32;
    if !e.call(SOUND_CHANCE_TEST, &args![chance]).bool() {
        return;
    }
    let name = e.call(FORM_SOUND_NAME, &args![form]).u32();
    if e.mem.u8(name) == 0 {
        return;
    }
    let range = u32::from(typed_call!(FAMILY, 0x0055_3b90, sound_range(e, form))) * 100;
    let player: u32 = e.global(PLAYER);
    let distance = e
        .call(REFERENCE_DISTANCE, &args![player, reference, 0u32, 0u32])
        .f32();
    // The exe's `FISTP` of the distance with truncation, of which it compares the low word.
    if range <= pathing::low_word(fistp_chop64(f64::from(distance))) {
        return;
    }
    e.with_stack(SOUND_HANDLE_SIZE, |e, handle| {
        let audio = e.call(AUDIO_GET, &args![]).u32();
        let form_id = e.mem.u32(form.wrapping_add(FORM_ID));
        e.call(
            AUDIO_GET_SOUND_HANDLE,
            &args![audio, handle, form_id, SOUND_FLAGS],
        );
        if ref_3d(e, reference) != 0 {
            let follow = ref_3d(e, reference);
            e.call(SOUND_HANDLE_FOLLOW, &args![handle, follow]);
        }
        let position = e.vcall(reference, SLOT_POSITION, &args![]).u32();
        // Each word goes through the x87 (`FLD` / `FSTP`) onto the stack: a signalling NaN
        // arrives quiet.
        let (x, y, z) = (
            x87_quiet(e.mem.f32(position)),
            x87_quiet(e.mem.f32(position + 4)),
            x87_quiet(e.mem.f32(position + 8)),
        );
        e.call(SOUND_HANDLE_SET_POSITION, &args![handle, x, y, z]);
        e.call(SOUND_HANDLE_SET_PRIORITY, &args![handle, SOUND_PRIORITY]);
        e.call(SOUND_HANDLE_PLAY, &args![handle, 0u32]);
        typed_call!(
            dispatch::FAMILY,
            0x0048_3710,
            dispatch::refs::nothing_1(e, handle.addr())
        );
    });
}

// Typed from 00553b60
/// A form's sound chance: the signed byte at +0x68 when bit 1 of the word at +0x48 is set, else 0.
pub fn sound_chance(e: &mut Engine, this: u32) -> i8 {
    if e.mem.u32(this.wrapping_add(FORM_SOUND_FLAGS)) & 2 != 0 {
        e.mem.i8(this.wrapping_add(FORM_SOUND_CHANCE))
    } else {
        0
    }
}

// Typed from 00553b90
/// A form's sound range in hundreds (the byte at +0x45).
pub fn sound_range(e: &mut Engine, this: u32) -> u8 {
    e.mem.u8(this.wrapping_add(FORM_SOUND_RANGE))
}

// Typed from 00553bb0
/// Whether the reference's sound holder (+0x1c) exists and its record (`004e75d0`, copied into a
/// local of 0x24 bytes) has bit 1 of its word at +4.
pub fn sound_record_flag(e: &mut Engine, this: u32) -> bool {
    let holder = e.mem.u32(this.wrapping_add(SOUND_HOLDER));
    if holder == 0 {
        return false;
    }
    e.with_stack(SOUND_LOOKUP_SIZE, |e, out| {
        let record = e.call(SOUND_LOOKUP, &args![holder, out]).u32();
        e.mem.u32(record.wrapping_add(4)) & 2 != 0
    })
}

/// Whether the border pattern of [`grid_managed_nodes`] and [`grid_node_updates`] selects cell
/// (x, y) of a grid whose last index is `last`: cells off the border always, border cells by the
/// parity of `x ^ y`, the toggle inverting the border.
#[inline]
fn border_pattern(x: u32, y: u32, last: u32, toggle: bool) -> bool {
    if x == 0 || y == 0 || x == last || y == last {
        ((x ^ y) & 1 == 0) != toggle
    } else {
        true
    }
}

/// Flips a border toggle byte (0 becomes 1, anything else 0) and answers the new value.
#[inline]
fn flip(e: &mut Engine, toggle: u32) -> bool {
    let flipped = e.mem.u8(toggle) == 0;
    e.mem.set_u8(toggle, u8::from(flipped));
    flipped
}

// Typed from 004ba9a0
/// The grid's managed nodes' step (`thiscall(grid, time)`): the exterior world's call
/// ([`exterior_world_step`]), then the first border toggle flips and every filled slot's cell runs
/// its per-frame update of its 3D ([`cell_frame::cell_update_3d`]), `hidden` being the
/// opposite of the border pattern for the slot. The exe hands both callees the time through the
/// x87 (`FLD` / `FSTP`), so a signalling NaN arrives quiet.
pub fn grid_managed_nodes(e: &mut Engine, this: u32, time: f32) {
    let time = x87_quiet(time);
    // `00554780` never reads the word the exe pushes for it: the call notes it all the same.
    typed_call!(FAMILY, 0x0055_4780, exterior_world_step(e); words time);
    let limit = grid_side(e, this);
    let last = limit.wrapping_sub(1);
    let toggle = flip(e, BORDER_TOGGLE_A);
    for x in 0..limit {
        for y in 0..limit {
            let hidden = !border_pattern(x, y, last, toggle);
            let slot = grid_slot(e, this, x, y);
            let cell = e.mem.u32(slot);
            if cell != 0 {
                typed_call!(
                    FAMILY,
                    0x0055_1890,
                    cell_frame::cell_update_3d(e, cell, time, u8::from(hidden))
                );
            }
        }
    }
}

// Typed from 004baab0
/// The second border toggle flips and every filled slot the border pattern selects updates its
/// cell's nodes ([`cell_node_update`]) (`thiscall(grid)`).
pub fn grid_node_updates(e: &mut Engine, this: u32) {
    let limit = grid_side(e, this);
    let last = limit.wrapping_sub(1);
    let toggle = flip(e, BORDER_TOGGLE_B);
    for x in 0..limit {
        for y in 0..limit {
            if border_pattern(x, y, last, toggle) {
                let slot = grid_slot(e, this, x, y);
                let cell = e.mem.u32(slot);
                if cell != 0 {
                    typed_call!(FAMILY, 0x0055_2840, cell_node_update(e, cell));
                }
            }
        }
    }
}

// Typed from 00552840
/// Sends an update record `(0.0, 0, 0)` to the cell's node (`005497a0`, its slot 0xc0) and then to
/// every node of the loaded data's animated reference map whose owner (`009611e0`) is not the
/// cell's node (`thiscall(cell)`).
pub fn cell_node_update(e: &mut Engine, this: u32) {
    e.with_stack(UPDATE_RECORD_SIZE, |e, record| {
        e.call(UPDATE_RECORD_CONSTRUCT, &args![record, 0.0f32, 0u32, 0u32]);
        let own = e.call(CELL_NODE, &args![this]).u32();
        if own != 0 {
            e.vcall(own, SLOT_NODE_UPDATE, &args![record]);
        }
        let loaded = e.mem.u32(this.wrapping_add(CELL_LOADED_DATA));
        if loaded != 0 {
            for_each_map_entry(e, this, loaded, |e, _reference, node| {
                if node != 0 && e.call(ANIMATED_NODE_OWNER, &args![node]).u32() != own {
                    e.vcall(node, SLOT_NODE_UPDATE, &args![record]);
                }
            });
        }
    });
}

// Typed from 00554780
/// With an exterior world (`TESObjectCELL::spExteriorWorld`'s word), its slot 0xc4. No arguments.
pub fn exterior_world_step(e: &mut Engine) {
    let world = e.mem.u32(EXTERIOR_WORLD);
    if world != 0 {
        e.vcall(world, SLOT_WORLD_STEP, &args![]);
    }
}

/// The land quadrants' pass over the 5x5 grid (only when `uGridsToLoad` is 5; the grid's side read
/// at each step), with each cell's flag from `flag`.
fn mark_quadrants(e: &mut Engine, this: u32, mut each: impl FnMut(&mut Engine, u32, u32)) {
    if grids_to_load(e) != 5 {
        return;
    }
    let mut x = 0;
    while x < grid_side(e, e.mem.u32(this.wrapping_add(TES_GRID))) {
        let mut y = 0;
        while y < grid_side(e, e.mem.u32(this.wrapping_add(TES_GRID))) {
            each(e, x, y);
            y += 1;
        }
        x += 1;
    }
}

// Typed from 0045c780
/// The first land quadrants' pass (`thiscall(tes)`): every cell of the 5x5 grid is marked
/// ([`mark_cell_first`]) with the flag (x == 2 and y == 2) when the centre-only byte is set, else
/// the byte at row x, column y of the first 5x5 table.
pub fn mark_quadrants_first(e: &mut Engine, this: u32) {
    mark_quadrants(e, this, |e, x, y| {
        let flag = if e.mem.u8(CENTRE_ONLY) != 0 {
            u8::from(x == 2 && y == 2)
        } else {
            e.mem.u8(QUADRANT_FLAGS_FIRST + x * 5 + y)
        };
        typed_call!(FAMILY, 0x0045_c8d0, mark_cell_first(e, this, x, y, flag));
    });
}

// Typed from 0045c840
/// The second land quadrants' pass (`thiscall(tes)`): every cell of the 5x5 grid is marked
/// ([`mark_cell_second`]) with the byte at row x, column y of the second table.
pub fn mark_quadrants_second(e: &mut Engine, this: u32) {
    mark_quadrants(e, this, |e, x, y| {
        let flag = e.mem.u8(QUADRANT_FLAGS_SECOND + x * 5 + y);
        typed_call!(FAMILY, 0x0045_c9e0, mark_cell_second(e, this, x, y, flag));
    });
}

/// The marking of a grid cell's four quadrants: for a loaded slot at (x, y), each quadrant node
/// ([`quadrant_node`]) with a first child gives that child's slot 0x18 object, and an object found
/// is marked (`00441130`) with `operation` and `flag` on its property for the marking context.
fn mark_cell(e: &mut Engine, this: u32, x: u32, y: u32, operation: u32, flag: u32) {
    let grid = e.mem.u32(this.wrapping_add(TES_GRID));
    let slot = grid_slot(e, grid, x, y);
    if slot == 0 || e.mem.u32(slot) == 0 {
        return;
    }
    for index in 0..4 {
        let cell = e.mem.u32(slot);
        let node = typed_call!(FAMILY, 0x0045_c9a0, quadrant_node(e, cell, index));
        let object = if typed_call!(
            multibound::FAMILY,
            0x0045_bc00,
            multibound::getters::node_child(e, Ptr::new(node), 0)
        ) != 0
        {
            let first = typed_call!(
                dispatch::FAMILY,
                0x0043_b4a0,
                dispatch::scene::child(e, Ptr::new(node), 0)
            )
            .addr();
            e.vcall(first, SLOT_MARKED_OBJECT, &args![]).u32()
        } else {
            0
        };
        if object != 0 {
            let context = e.call(MARKING_CONTEXT, &args![]).u32();
            let target = typed_call!(
                cell_refs::FAMILY,
                0x00a5_9d30,
                cell_refs::scenegraph::get_property(e, object, context as i32)
            );
            e.call(MARK, &args![target, operation, flag]);
        }
    }
}

// Typed from 0045c8d0
/// The first pass's marking of the grid cell at (x, y) (`thiscall(tes, x, y, flag)`): operation 0x2e
/// with `flag` ([`mark_cell`]).
pub fn mark_cell_first(e: &mut Engine, this: u32, x: u32, y: u32, flag: u8) {
    mark_cell(e, this, x, y, OPERATION_FIRST, u32::from(flag));
}

// Typed from 0045c9a0
/// Entry `index` of the cell's quadrant list (its list 2, `00456fc0`), or 0 when the cell has none
/// (`thiscall(cell, index)`).
pub fn quadrant_node(e: &mut Engine, this: u32, index: u32) -> u32 {
    let list = typed_call!(
        multibound::FAMILY,
        0x0045_6fc0,
        multibound::getters::cell_child(e, Ptr::new(this), QUADRANT_LIST)
    );
    if list == 0 {
        return 0;
    }
    typed_call!(
        dispatch::FAMILY,
        0x0043_b4a0,
        dispatch::scene::child(e, Ptr::new(list), index)
    )
    .addr()
}

// Typed from 0045c9e0
/// The second pass's marking of the grid cell at (x, y) (`thiscall(tes, x, y, flag)`): operation 0x34
/// with the flag inverted, 1 when `flag` is 0 ([`mark_cell`]).
pub fn mark_cell_second(e: &mut Engine, this: u32, x: u32, y: u32, flag: u8) {
    mark_cell(e, this, x, y, OPERATION_SECOND, u32::from(flag == 0));
}

// Typed from 00450ff0
/// Whether a cell is loaded: its load state (+0x26) is 6 (`thiscall(cell)`).
pub fn cell_is_loaded(e: &mut Engine, this: u32) -> bool {
    e.mem.u8(this.wrapping_add(CELL_STATE)) == CELL_LOADED
}

// Typed from 00541ac0
/// `CellRefLockEnter`: the cell's reference lock (+0x80) taken under the name
/// `"TESObjectCELL::CellRefLockEnter()"` (`thiscall(cell)`).
pub fn cell_lock_enter(e: &mut Engine, this: u32) {
    typed_call!(
        dispatch::FAMILY,
        0x0040_fbf0,
        dispatch::refs::lock(e, Ptr::new(this.wrapping_add(CELL_LOCK)), CELL_LOCK_NAME)
    );
}

// Typed from 00541ae0
/// The cell's reference lock (+0x80) given back (`thiscall(cell)`).
pub fn cell_lock_leave(e: &mut Engine, this: u32) {
    typed_call!(
        dispatch::FAMILY,
        0x0040_fba0,
        dispatch::refs::unlock(e, Ptr::new(this.wrapping_add(CELL_LOCK)))
    );
}
