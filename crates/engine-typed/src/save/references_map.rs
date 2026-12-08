//! `BGSSaveLoadReferencesMap` (Xbox PDB): the created and moved references of a save that wait for
//! their cell to load. The object holds three hash maps of 0x10 bytes each (vtable, bucket count at
//! `+4`, bucket table at `+8`, item count at `+0xc`):
//!
//! - `+0`: `NiTPointerMap<unsigned int, unsigned int>`;
//! - `+0x10`: `BGSCellNumericIDArrayMap`, an interior cell's id to the array of its references;
//! - `+0x20`: `NiTPointerMap<unsigned int, BGSCellNumericIDArrayMap*>`, a world space's id to such a
//!   map over its cells' grid keys.
//!
//! Each map class has its own vtable over a base whose vtable its destructor puts back, so every
//! class has a constructor, a destructor and a scalar deleting destructor of its own. The names here
//! end in the last byte of the vtable they store.

use super::{refs, FAMILY};
use crate::{ai, crt, dispatch, draw_f, game_update, pathing, scene};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// `00aa1070`: the allocator (cdecl, byte count).
const ALLOCATE: u32 = 0x00aa_1070;
/// The bucket count `00852810` and `00852a70` pass on.
const BUCKET_COUNT: u32 = 0x25;

/// The body of the three base constructors. The bucket count is read again after the allocation, as
/// the exe reads it.
fn init_bucket_table(e: &mut Engine, this: Ptr, vtable: u32, bucket_count: u32) {
    let t = this.addr();
    e.mem.set_u32(t, vtable);
    e.mem.set_u32(t.wrapping_add(4), bucket_count);
    e.mem.set_u32(t.wrapping_add(0xc), 0);
    let bytes = e.mem.u32(t.wrapping_add(4)) << 2;
    let table = e.call(ALLOCATE, &args![bytes]).u32();
    e.mem.set_u32(t.wrapping_add(8), table);
    let bytes = e.mem.u32(t.wrapping_add(4)) << 2;
    let table = e.mem.u32(t.wrapping_add(8));
    typed_call!(
        crt::FAMILY,
        0x0040_3d30,
        crt::mem::memset_wrapper(e, Ptr::new(table), 0, bytes)
    );
}

// Typed from 00853240
/// The maps' `DeleteItem` slot (`thiscall`, `RET 4`): the item's value cleared, the item freed.
pub fn delete_item(e: &mut Engine, this: Ptr, item: Ptr) {
    e.mem.set_u32(item.addr().wrapping_add(8), 0);
    typed_call!(
        pathing::FAMILY,
        0x006b_8310,
        pathing::search::free_item(e, this.byte_add(0xc), item)
    );
}

// Typed from 00853270
/// The base constructor under `00852fd0` (`thiscall`, `RET 4`).
pub fn new_bucket_table_a8(e: &mut Engine, this: Ptr, bucket_count: u32) -> Ptr {
    init_bucket_table(e, this, 0x0108_00a8, bucket_count);
    this
}

// Typed from 00853370
/// The base constructor under `00853000` (`thiscall`, `RET 4`).
pub fn new_bucket_table_c8(e: &mut Engine, this: Ptr, bucket_count: u32) -> Ptr {
    init_bucket_table(e, this, 0x0108_00c8, bucket_count);
    this
}

// Typed from 008530c0
/// The base constructor under `00852fa0` (`thiscall`, `RET 4`).
pub fn new_bucket_table_88(e: &mut Engine, this: Ptr, bucket_count: u32) -> Ptr {
    init_bucket_table(e, this, 0x0108_0088, bucket_count);
    this
}

// Typed from 00852fa0
/// `NiTMap<unsigned int, BSSimpleArray<unsigned int,1024>*>`'s constructor (`thiscall`, `RET 4`).
pub fn new_map_28(e: &mut Engine, this: Ptr, bucket_count: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x0085_30c0,
        new_bucket_table_88(e, this, bucket_count)
    );
    e.mem.set_u32(this.addr(), 0x0108_0028);
    this
}

// Typed from 00852fd0
/// `NiTPointerMap<unsigned int, unsigned int>`'s constructor (`thiscall`, `RET 4`).
pub fn new_map_48(e: &mut Engine, this: Ptr, bucket_count: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x0085_3270,
        new_bucket_table_a8(e, this, bucket_count)
    );
    e.mem.set_u32(this.addr(), 0x0108_0048);
    this
}

// Typed from 00853000
/// `NiTPointerMap<unsigned int, BGSCellNumericIDArrayMap*>`'s constructor (`thiscall`, `RET 4`).
pub fn new_map_68(e: &mut Engine, this: Ptr, bucket_count: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x0085_3370,
        new_bucket_table_c8(e, this, bucket_count)
    );
    e.mem.set_u32(this.addr(), 0x0108_0068);
    this
}

// Typed from 00852810
/// `BGSCellNumericIDArrayMap`'s constructor (`thiscall`).
pub fn new_cell_numeric_id_array_map(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x0085_2fa0, new_map_28(e, this, BUCKET_COUNT));
    e.mem.set_u32(this.addr(), 0x0107_fef4);
    this
}

// Typed from 00852a70
/// `BGSSaveLoadReferencesMap`'s constructor (`thiscall`).
pub fn new_references_map(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x0085_2fd0, new_map_48(e, this, BUCKET_COUNT));
    typed_call!(
        FAMILY,
        0x0085_2810,
        new_cell_numeric_id_array_map(e, this.byte_add(0x10))
    );
    typed_call!(
        FAMILY,
        0x0085_3000,
        new_map_68(e, this.byte_add(0x20), BUCKET_COUNT)
    );
    this
}

/// `NiTMapBase::RemoveAll` (`00438af0`, `thiscall`, one body for every map).
const MAP_REMOVE_ALL: u32 = 0x0043_8af0;
/// `00aa10f0`: frees a block from `00aa1070` (cdecl, the block).
const FREE: u32 = 0x00aa_10f0;

/// The body of the three base destructors. The table is read after the map is emptied, as the exe
/// reads it.
fn destroy_bucket_table(e: &mut Engine, this: Ptr, vtable: u32) {
    e.mem.set_u32(this.addr(), vtable);
    e.call(MAP_REMOVE_ALL, &args![this]);
    let table = e.mem.u32(this.addr().wrapping_add(8));
    e.call(FREE, &args![table]);
}

// Typed from 00853210
/// The base destructor under `008531b0` (`thiscall`).
pub fn destroy_bucket_table_88(e: &mut Engine, this: Ptr) {
    destroy_bucket_table(e, this, 0x0108_0088);
}

// Typed from 00853340
/// The base destructor under `008532e0` (`thiscall`).
pub fn destroy_bucket_table_a8(e: &mut Engine, this: Ptr) {
    destroy_bucket_table(e, this, 0x0108_00a8);
}

// Typed from 00853440
/// The base destructor under `008533e0` (`thiscall`).
pub fn destroy_bucket_table_c8(e: &mut Engine, this: Ptr) {
    destroy_bucket_table(e, this, 0x0108_00c8);
}

// Typed from 008531b0
/// The destructor of `00852fa0`'s map (`thiscall`).
pub fn destroy_map_28(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0108_0028);
    e.call(MAP_REMOVE_ALL, &args![this]);
    typed_call!(FAMILY, 0x0085_3210, destroy_bucket_table_88(e, this));
}

// Typed from 008532e0
/// The destructor of `00852fd0`'s map (`thiscall`).
pub fn destroy_map_48(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0108_0048);
    e.call(MAP_REMOVE_ALL, &args![this]);
    typed_call!(FAMILY, 0x0085_3340, destroy_bucket_table_a8(e, this));
}

// Typed from 008533e0
/// The destructor of `00853000`'s map (`thiscall`).
pub fn destroy_map_68(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0108_0068);
    e.call(MAP_REMOVE_ALL, &args![this]);
    typed_call!(FAMILY, 0x0085_3440, destroy_bucket_table_c8(e, this));
}

/// `008528d0` (`thiscall`): deletes every array of a `BGSCellNumericIDArrayMap` and empties it.
const CELL_ARRAY_MAP_REMOVE_ALL: u32 = 0x0085_28d0;

// Typed from 00852870
/// `BGSCellNumericIDArrayMap`'s destructor (`thiscall`).
pub fn destroy_cell_numeric_id_array_map(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0107_fef4);
    e.call(CELL_ARRAY_MAP_REMOVE_ALL, &args![this]);
    typed_call!(FAMILY, 0x0085_31b0, destroy_map_28(e, this));
}

// Typed from 00852b60
/// Empties the three maps (`thiscall`). The cell maps that the world spaces' map points to are owned
/// by it, so each is deleted through its vtable first.
pub fn clear_references_map(e: &mut Engine, this: Ptr) {
    e.call(MAP_REMOVE_ALL, &args![this]);
    let second = this.addr().wrapping_add(0x10);
    e.call(CELL_ARRAY_MAP_REMOVE_ALL, &args![second]);
    let third = this.addr().wrapping_add(0x20);
    e.with_stack(0xc, |e, locals| {
        let value_slot = locals.addr();
        let key_slot = value_slot.wrapping_add(4);
        let position_slot = value_slot.wrapping_add(8);
        let first = typed_call!(
            scene::FAMILY,
            0x004b_9ba0,
            scene::maths::map_first(e, Ptr::new(third))
        );
        e.mem.set_u32(position_slot, first);
        while e.mem.u32(position_slot) != 0 {
            e.mem.set_u32(key_slot, 0);
            e.mem.set_u32(value_slot, 0);
            typed_call!(
                pathing::FAMILY,
                0x006b_7f20,
                pathing::navmesh_info_map::map_step(
                    e,
                    Ptr::new(third),
                    Ptr::new(position_slot),
                    Ptr::new(key_slot),
                    Ptr::new(value_slot)
                )
            );
            let value = e.mem.u32(value_slot);
            if value != 0 {
                e.vcall(value, 0, &args![1u32]);
            }
        }
    });
    e.call(MAP_REMOVE_ALL, &args![third]);
}

// Typed from 00852ae0
/// `BGSSaveLoadReferencesMap`'s destructor (`thiscall`).
pub fn destroy_references_map(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x0085_2b60, clear_references_map(e, this));
    typed_call!(FAMILY, 0x0085_33e0, destroy_map_68(e, this.byte_add(0x20)));
    typed_call!(
        FAMILY,
        0x0085_2870,
        destroy_cell_numeric_id_array_map(e, this.byte_add(0x10))
    );
    typed_call!(FAMILY, 0x0085_32e0, destroy_map_48(e, this));
}

/// The scalar deleting destructors' end: `operator delete` when bit 0 of `flags` is set. Answers
/// `this`.
#[inline]
fn free_when(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    if flags & 1 != 0 {
        typed_call!(
            draw_f::FAMILY,
            0x0040_1030,
            draw_f::memory::operator_delete(e, this)
        );
    }
    this
}

// Typed from 00852840
/// `BGSCellNumericIDArrayMap`'s scalar deleting destructor (`thiscall`, `RET 4`).
pub fn delete_cell_numeric_id_array_map(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x0085_2870,
        destroy_cell_numeric_id_array_map(e, this)
    );
    free_when(e, this, flags)
}

// Typed from 00853030
/// The scalar deleting destructor of `00852fa0`'s map (`thiscall`, `RET 4`).
pub fn delete_map_28(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0085_31b0, destroy_map_28(e, this));
    free_when(e, this, flags)
}

// Typed from 00853060
/// The scalar deleting destructor of `00852fd0`'s map (`thiscall`, `RET 4`).
pub fn delete_map_48(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0085_32e0, destroy_map_48(e, this));
    free_when(e, this, flags)
}

// Typed from 00853090
/// The scalar deleting destructor of `00853000`'s map (`thiscall`, `RET 4`).
pub fn delete_map_68(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0085_33e0, destroy_map_68(e, this));
    free_when(e, this, flags)
}

// Typed from 00853470
/// The scalar deleting destructor of the base under `00853030` (`thiscall`, `RET 4`).
pub fn delete_bucket_table_88(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0085_3210, destroy_bucket_table_88(e, this));
    free_when(e, this, flags)
}

// Typed from 008534a0
/// The scalar deleting destructor of the base under `00853060` (`thiscall`, `RET 4`).
pub fn delete_bucket_table_a8(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0085_3340, destroy_bucket_table_a8(e, this));
    free_when(e, this, flags)
}

// Typed from 008534d0
/// The scalar deleting destructor of the base under `00853090` (`thiscall`, `RET 4`).
pub fn delete_bucket_table_c8(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0085_3440, destroy_bucket_table_c8(e, this));
    free_when(e, this, flags)
}

/// `00587410` (cdecl: x, y): the key of the cell at a grid position.
const KEY_FOR_GRID: u32 = 0x0058_7410;
/// `NiTMapBase::RemoveAt` (`00405430`, `thiscall`, `RET 4`: the key).
const MAP_REMOVE_KEY: u32 = 0x0040_5430;

// Typed from 00852d20
/// `BGSSaveLoadReferencesMap::LoadReferencesForCell` (Xbox PDB; `thiscall`, `RET 8`): loads the
/// references that wait for `cell`, then drops their array. `reconstruct` goes on to each
/// [`load_changed_reference`].
pub fn load_references_for_cell(e: &mut Engine, this: Ptr, cell: Ptr, reconstruct: u32) {
    e.with_stack(8, |e, locals| {
        let map_slot = locals.addr();
        let list_slot = map_slot.wrapping_add(4);
        e.mem.set_u32(map_slot, 0);
        let key = if typed_call!(
            game_update::FAMILY,
            0x0042_5fd0,
            game_update::frame::cell_is_interior(e, cell.addr())
        ) {
            let key = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, cell));
            e.mem.set_u32(map_slot, this.addr().wrapping_add(0x10));
            key
        } else {
            let y = typed_call!(
                game_update::FAMILY,
                0x0054_4c60,
                game_update::frame::cell_grid_y(e, cell.addr())
            );
            let x = typed_call!(
                game_update::FAMILY,
                0x0054_4c30,
                game_update::frame::cell_grid_x(e, cell.addr())
            );
            let key = e.call(KEY_FOR_GRID, &args![x, y]).u32();
            let world = typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_ddd0,
                crate::cell_refs::cell_members::world_space(e, cell.addr())
            );
            let world_key = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, world));
            typed_call!(
                dispatch::FAMILY,
                0x0085_3130,
                dispatch::refs::map_lookup(e, this.byte_add(0x20), world_key, Ptr::new(map_slot))
            );
            key
        };
        let map = e.mem.u32(map_slot);
        if map == 0 {
            return;
        }
        e.mem.set_u32(list_slot, 0);
        if typed_call!(
            dispatch::FAMILY,
            0x0085_3130,
            dispatch::refs::map_lookup(e, Ptr::new(map), key, Ptr::new(list_slot))
        ) == 0
        {
            return;
        }
        let mut index = 0u32;
        loop {
            let list = e.mem.u32(list_slot);
            let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, list));
            if index >= count {
                break;
            }
            let list = e.mem.u32(list_slot);
            let entry = typed_call!(
                pathing::FAMILY,
                0x006a_7ad0,
                pathing::search::element(e, Ptr::new(list), index)
            );
            let reference = e.mem.u32(entry);
            typed_call!(
                FAMILY,
                0x0085_2e40,
                load_changed_reference(e, this, reference, reconstruct)
            );
            index = index.wrapping_add(1);
        }
        let map = e.mem.u32(map_slot);
        e.call(MAP_REMOVE_KEY, &args![map, key]);
        let list = e.mem.u32(list_slot);
        if list != 0 {
            e.vcall(list, 0, &args![1u32]);
        }
    });
}

/// The word compare `00852a10` passes (`009a3830`, `cdecl(a, b)`: the words at `a` and `b` are
/// equal).
const ARRAY_COMPARE: u32 = 0x009a_3830;
/// `009a4320` (`thiscall`, `RET 8`: index, count): removes `count` items at `index` from an array.
const ARRAY_MOVE_ITEMS: u32 = 0x009a_4320;
/// `TESWorldSpace::GetKeyForWorldCoord` (`00587440`, cdecl: the address of a position): the key of
/// the cell there.
const KEY_FOR_POSITION: u32 = 0x0058_7440;

// Typed from 00852a10
/// `BGSCellNumericIDArrayMap::RemoveReference` (Xbox PDB; `thiscall`, `RET 8`). The exe passes the
/// address of its own argument word to the search: here a stack word holding `reference`.
pub fn remove_reference_from_cell_array_map(e: &mut Engine, this: Ptr, key: u32, reference: u32) {
    e.with_stack(8, |e, locals| {
        let array_slot = locals.addr();
        let reference_slot = array_slot.wrapping_add(4);
        e.mem.set_u32(array_slot, 0);
        e.mem.set_u32(reference_slot, reference);
        if typed_call!(
            dispatch::FAMILY,
            0x0085_3130,
            dispatch::refs::map_lookup(e, this, key, Ptr::new(array_slot))
        ) == 0
        {
            return;
        }
        let array = e.mem.u32(array_slot);
        let index = typed_call!(
            dispatch::FAMILY,
            0x0071_9b20,
            dispatch::refs::array_find(e, Ptr::new(array), reference_slot, 0, ARRAY_COMPARE)
        );
        if index != -1 {
            let array = e.mem.u32(array_slot);
            e.call(ARRAY_MOVE_ITEMS, &args![array, index, 1u32]);
        }
    });
}

// Typed from 00852c00
/// Adds `reference` to the cell at `position` (three floats) of the world space whose id is `key`
/// (`thiscall`, `RET 0xc`). When the allocation of a new cell map fails, the exe stores null and still
/// adds to it.
pub fn add_reference_to_world_cell_array_map(
    e: &mut Engine,
    this: Ptr,
    key: u32,
    reference: u32,
    position: Ptr,
) {
    let worlds = this.addr().wrapping_add(0x20);
    let map = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), 0);
        if typed_call!(
            dispatch::FAMILY,
            0x0085_3130,
            dispatch::refs::map_lookup(e, Ptr::new(worlds), key, slot.cast())
        ) == 0
        {
            let block = typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, 0x10));
            let made = if block.addr() == 0 {
                0
            } else {
                typed_call!(FAMILY, 0x0085_2810, new_cell_numeric_id_array_map(e, block)).addr()
            };
            e.mem.set_u32(slot.addr(), made);
            typed_call!(
                FAMILY,
                0x0084_4700,
                refs::set_at(e, Ptr::new(worlds), key, made)
            );
        }
        e.mem.u32(slot.addr())
    });
    let cell_key = e.call(KEY_FOR_POSITION, &args![position]).u32();
    typed_call!(
        pathing::FAMILY,
        0x0085_2950,
        pathing::los_map::add_to_key_array(e, Ptr::new(map), cell_key, reference)
    );
}

// Typed from 00852cd0
/// `BGSSaveLoadReferencesMap::RemoveReference` (Xbox PDB; `thiscall`, `RET 0xc`): the arguments are
/// those of [`add_reference_to_world_cell_array_map`].
pub fn remove_reference_from_world_cell_array_map(
    e: &mut Engine,
    this: Ptr,
    key: u32,
    reference: u32,
    position: Ptr,
) {
    let worlds = this.addr().wrapping_add(0x20);
    let map = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), 0);
        let found = typed_call!(
            dispatch::FAMILY,
            0x0085_3130,
            dispatch::refs::map_lookup(e, Ptr::new(worlds), key, slot.cast())
        );
        (found != 0).then(|| e.mem.u32(slot.addr()))
    });
    if let Some(map) = map {
        let cell_key = e.call(KEY_FOR_POSITION, &args![position]).u32();
        typed_call!(
            FAMILY,
            0x0085_2a10,
            remove_reference_from_cell_array_map(e, Ptr::new(map), cell_key, reference)
        );
    }
}

/// The save/load game singleton pointer (`011ddf38`).
const SAVE_LOAD_GAME: u32 = 0x011d_df38;
/// `0084e730` (cdecl: id, form type, word): the changed form's kind (5 a created reference, 6 a
/// moved one, by the warnings).
const CHANGE_KIND: u32 = 0x0084_e730;
/// `SaveGameWarning` (`00845cc0`, cdecl with variable arguments).
const SAVE_GAME_WARNING: u32 = 0x0084_5cc0;
/// The three warnings `LoadChangedReference` gives.
const WARNING_NOT_CREATED_OR_MOVED: u32 = 0x0107_ffc0;
const WARNING_NO_UNLOADED_BUFFER: u32 = 0x0107_ff58;
const WARNING_NO_CELL_OR_WORLD: u32 = 0x0107_ff10;
/// `00849280` (`thiscall`): constructs the initial-data local (0x30 bytes).
const INITIAL_DATA_CONSTRUCT: u32 = 0x0084_9280;
/// `BGSUnloadedFormBuffer::GetAdvancedBuffer` (`00866390`, `thiscall`).
const ADVANCED_BUFFER: u32 = 0x0086_6390;
/// `BGSSaveLoadInitialData::LoadInitialDataStruct_ov3` (`0084e930`, cdecl: data, kind, structure).
const LOAD_INITIAL_DATA: u32 = 0x0084_e930;
/// `BGSSaveLoadInitialData::CreateReference` (`0084f8e0`, cdecl: id, structure, 0).
const CREATE_REFERENCE: u32 = 0x0084_f8e0;
/// `BGSSaveLoadGame::LoadForm` (`008495d0`, `thiscall`, `RET 4`).
const LOAD_FORM: u32 = 0x0084_95d0;
/// `ReferenceInitialData::GetOriginalLocationCellAndWorld` (`0084e6a0`, `thiscall`, `RET 8`: cell
/// out, world out).
const ORIGINAL_CELL_AND_WORLD: u32 = 0x0084_e6a0;
/// `BGSReconstructFormsInAllFilesMap::AddReference` (`00843750`, `RET 0xc`: cell, id, 0) and
/// `AddReference_ov2` (`008438b0`, `RET 0x14`: world, two coordinate words, id, 0).
const RECONSTRUCT_ADD_REFERENCE: u32 = 0x0084_3750;
const RECONSTRUCT_ADD_REFERENCE_IN_WORLD: u32 = 0x0084_38b0;

// Typed from 00852e40
/// `BGSSaveLoadReferencesMap::LoadChangedReference` (Xbox PDB; `thiscall`, `RET 8`; `this` is not
/// read): creates the reference `id` (kind 5), or gives a moved one (kind 6) to the map `reconstruct`
/// under its original cell, or its world space and position when it has no cell. The initial data is a
/// 0x30-byte local: the location's id at `+8`, the position at `+0xc` and `+0x10`.
pub fn load_changed_reference(e: &mut Engine, _this: Ptr, id: u32, reconstruct: u32) {
    let game = e.global::<u32>(SAVE_LOAD_GAME);
    let changes = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, game));
    let entry = typed_call!(
        ai::FAMILY,
        0x009a_4250,
        ai::movement::target_attacker_array(e, Ptr::new(changes), id)
    );
    if entry == 0 {
        return;
    }
    let first = e.mem.u32(entry);
    let kind = e.call(CHANGE_KIND, &args![id, 0x3au32, first]).u32();
    if kind != 5 && kind != 6 {
        e.call(SAVE_GAME_WARNING, &args![WARNING_NOT_CREATED_OR_MOVED, id]);
        return;
    }
    let buffer = entry.wrapping_add(4);
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, buffer)) == 0 {
        e.call(SAVE_GAME_WARNING, &args![WARNING_NO_UNLOADED_BUFFER, id]);
        return;
    }
    e.with_stack(0x38, |e, locals| {
        let data = locals.addr();
        let cell_slot = data.wrapping_add(0x30);
        let world_slot = data.wrapping_add(0x34);
        e.call(INITIAL_DATA_CONSTRUCT, &args![data]);
        let advanced = e.call(ADVANCED_BUFFER, &args![buffer]).u32();
        e.call(LOAD_INITIAL_DATA, &args![advanced, kind, data]);
        if kind == 5 {
            let reference = e.call(CREATE_REFERENCE, &args![id, data, 0u32]).u32();
            if reference != 0 {
                let game = e.global::<u32>(SAVE_LOAD_GAME);
                e.call(LOAD_FORM, &args![game, reference]);
            }
            return;
        }
        e.mem.set_u32(cell_slot, 0);
        e.mem.set_u32(world_slot, 0);
        let found = e
            .call(ORIGINAL_CELL_AND_WORLD, &args![data, cell_slot, world_slot])
            .bool();
        if !found {
            let location = e.mem.u32(data.wrapping_add(8));
            e.call(
                SAVE_GAME_WARNING,
                &args![WARNING_NO_CELL_OR_WORLD, location, id],
            );
            return;
        }
        let cell = e.mem.u32(cell_slot);
        if cell != 0 {
            e.call(
                RECONSTRUCT_ADD_REFERENCE,
                &args![reconstruct, cell, id, 0u32],
            );
        } else {
            let world = e.mem.u32(world_slot);
            let x = e.mem.u32(data.wrapping_add(0xc));
            let y = e.mem.u32(data.wrapping_add(0x10));
            e.call(
                RECONSTRUCT_ADD_REFERENCE_IN_WORLD,
                &args![reconstruct, world, x, y, id, 0u32],
            );
        }
    });
}
