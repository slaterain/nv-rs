//! The reference maps a save builds (`BGSSaveLoadReferencesMap`, Xbox PDB): the object's three maps
//! and the bucket tables under them, their initializers, destructors and the item delete, made
//! native.
//!
//! `00852a70` builds the object: a `NiTPointerMap<unsigned int, unsigned int>` at `+0`
//! (`00852fd0`), a `BGSCellNumericIDArrayMap` at `+0x10` (`00852810`) and a
//! `NiTPointerMap<unsigned int, BGSCellNumericIDArrayMap*>` at `+0x20` (`00853000`). Each wrapper
//! runs a bucket-table initializer (`00853270`, `008530c0`, `00853370`) and then stores its own
//! vtable. The maps stay in guest memory where the game made them, as the family's stage 1. The
//! work is integer and pointer only: no floats. The save runs on the main thread, but the object's
//! members are the same maps other threads reach, so the family says `Threads::Both`.

use super::FAMILY;
use crate::dispatch;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// `00aa1070`: the allocator (cdecl, byte count).
const ALLOCATE: u32 = 0x00aa_1070;
/// `00403d30` (`memset`, cdecl: destination, value, byte count).
const MEMSET: u32 = 0x0040_3d30;
/// The bucket count `00852810` and `00852a70` pass on.
const BUCKET_COUNT: u32 = 0x25;
/// `006b8310` (`thiscall`, two words): releases the map item `item` through the allocator at `+0xc`.
const ITEM_DELETE: u32 = 0x006b_8310;

/// Shared body of `00853270`, `00853370` and `008530c0`: stores `vtable`, the bucket count at +4 and
/// 0 at +0xc, allocates `4 * count` bytes for the table (+8) and zeroes it.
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
    e.call(MEMSET, &args![table, 0u32, bytes]);
}

// Typed from 00853240
/// Clears the item's value then releases it through the allocator at `+0xc`.
pub fn delete_item(e: &mut Engine, this: Ptr, item: Ptr) {
    e.mem.set_u32(item.addr().wrapping_add(8), 0);
    e.call(ITEM_DELETE, &args![this.addr().wrapping_add(0xc), item]);
}

// Typed from 00853270
/// Unnamed in the engine map: bucket-table initializer with the vtable `010800a8`. Returns `this`.
pub fn new_bucket_table_a8(e: &mut Engine, this: Ptr, bucket_count: u32) -> Ptr {
    init_bucket_table(e, this, 0x0108_00a8, bucket_count);
    this
}

// Typed from 00853370
/// Unnamed in the engine map: bucket-table initializer with the vtable `010800c8`. Returns `this`.
pub fn new_bucket_table_c8(e: &mut Engine, this: Ptr, bucket_count: u32) -> Ptr {
    init_bucket_table(e, this, 0x0108_00c8, bucket_count);
    this
}

// Typed from 008530c0
/// Unnamed in the engine map: the bucket-table initializer with the vtable `01080088` (same body as
/// `00853270`). Returns `this`.
pub fn new_bucket_table_88(e: &mut Engine, this: Ptr, bucket_count: u32) -> Ptr {
    init_bucket_table(e, this, 0x0108_0088, bucket_count);
    this
}

// Typed from 00852fa0
/// Unnamed in the engine map: `008530c0(this, word)` and then the vtable `01080028`. Returns `this`.
pub fn new_map_28(e: &mut Engine, this: Ptr, word: u32) -> Ptr {
    typed_call!(FAMILY, 0x0085_30c0, new_bucket_table_88(e, this, word));
    e.mem.set_u32(this.addr(), 0x0108_0028);
    this
}

// Typed from 00852fd0
/// Unnamed in the engine map: `00853270(this, bucket_count)`, then the vtable `01080048`. Returns
/// `this`.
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
/// Unnamed in the engine map: `00853370(this, bucket_count)`, then the vtable `01080068`. Returns
/// `this`.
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
/// Unnamed in the engine map: `00852fa0(this, 0x25)`, then the vtable `0107fef4`. Returns `this`.
pub fn new_cell_numeric_id_array_map(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x0085_2fa0, new_map_28(e, this, BUCKET_COUNT));
    e.mem.set_u32(this.addr(), 0x0107_fef4);
    this
}

// Typed from 00852a70
/// Unnamed in the engine map: the constructor of the object that holds three maps: `00852fd0(this,
/// 0x25)`, `00852810` on the member at +0x10 and `00853000(this + 0x20, 0x25)`. Returns `this`.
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

/// `00438af0` (unnamed in the engine map): `thiscall`, no stack words; empties a hash map (the
/// shared `RemoveAll` body of the `NiTMapBase` instances).
const MAP_REMOVE_ALL: u32 = 0x0043_8af0;
/// `00aa10f0` (unnamed in the engine map): `cdecl`, one word; frees a block from `00aa1070`.
const FREE: u32 = 0x00aa_10f0;

/// Shared body of the three bucket-table destructors `00853210`, `00853340` and `00853440`: stores
/// `vtable`, empties the map (`00438af0`) and frees its bucket table (`+8`) through `00aa10f0`.
fn destroy_bucket_table(e: &mut Engine, this: Ptr, vtable: u32) {
    e.mem.set_u32(this.addr(), vtable);
    e.call(MAP_REMOVE_ALL, &args![this]);
    let table = e.mem.u32(this.addr().wrapping_add(8));
    e.call(FREE, &args![table]);
}

// Typed from 00853210
/// Unnamed in the engine map: destructor of the bucket table `008530c0` builds (vtable `01080088`):
/// stores the vtable, empties the map through `00438af0` and frees the bucket table (`+8`) through
/// `00aa10f0`.
pub fn destroy_bucket_table_88(e: &mut Engine, this: Ptr) {
    destroy_bucket_table(e, this, 0x0108_0088);
}

// Typed from 00853340
/// Unnamed in the engine map: destructor of the bucket table `00853270` builds (vtable `010800a8`),
/// the same body as `00853210`.
pub fn destroy_bucket_table_a8(e: &mut Engine, this: Ptr) {
    destroy_bucket_table(e, this, 0x0108_00a8);
}

// Typed from 00853440
/// Unnamed in the engine map: destructor of the bucket table `00853370` builds (vtable `010800c8`),
/// the same body as `00853210`.
pub fn destroy_bucket_table_c8(e: &mut Engine, this: Ptr) {
    destroy_bucket_table(e, this, 0x0108_00c8);
}

// Typed from 008531b0
/// Unnamed in the engine map: destructor of the map `00852fa0` builds: stores the vtable `01080028`,
/// empties the map through `00438af0`, then runs the base destructor `00853210` of this unit.
pub fn destroy_map_28(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0108_0028);
    e.call(MAP_REMOVE_ALL, &args![this]);
    typed_call!(FAMILY, 0x0085_3210, destroy_bucket_table_88(e, this));
}

// Typed from 008532e0
/// Unnamed in the engine map: destructor of the map `00852fd0` builds: stores the vtable `01080048`,
/// empties the map through `00438af0`, then runs the base destructor `00853340` of this unit.
pub fn destroy_map_48(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0108_0048);
    e.call(MAP_REMOVE_ALL, &args![this]);
    typed_call!(FAMILY, 0x0085_3340, destroy_bucket_table_a8(e, this));
}

// Typed from 008533e0
/// Unnamed in the engine map: destructor of the map `00853000` builds: stores the vtable `01080068`,
/// empties the map through `00438af0`, then runs the base destructor `00853440` of this unit.
pub fn destroy_map_68(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0108_0068);
    e.call(MAP_REMOVE_ALL, &args![this]);
    typed_call!(FAMILY, 0x0085_3440, destroy_bucket_table_c8(e, this));
}

/// `008528d0` (unnamed in the engine map): `thiscall`, no stack words; empties the map at `+0x10`
/// of `BGSSaveLoadReferencesMap`.
const CELL_ARRAY_MAP_REMOVE_ALL: u32 = 0x0085_28d0;

// Typed from 00852870
/// Unnamed in the engine map: destructor of the map `00852810` builds: stores the vtable
/// `0107fef4`, empties it through `008528d0`, then runs `008531b0` of this unit.
pub fn destroy_cell_numeric_id_array_map(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0107_fef4);
    e.call(CELL_ARRAY_MAP_REMOVE_ALL, &args![this]);
    typed_call!(FAMILY, 0x0085_31b0, destroy_map_28(e, this));
}

/// `004b9ba0` (unnamed in the engine map): `thiscall`, no stack words; the map's first position.
const MAP_FIRST_POSITION: u32 = 0x004b_9ba0;
/// `006b7f20` (unnamed in the engine map): `thiscall`, `RET 0xc`: the map, the position, and the
/// key and value outputs; advances the position to the next entry.
const MAP_NEXT_ENTRY: u32 = 0x006b_7f20;

// Typed from 00852b60
/// Unnamed in the engine map: empties the three maps of `BGSSaveLoadReferencesMap`: the map at `+0`
/// through `00438af0`, the one at `+0x10` through `008528d0`; for the one at `+0x20` it takes the
/// first position from `004b9ba0` and, while the position is non-zero, gets the next entry through
/// `006b7f20(map, &position, &key, &value)` (key and value cleared first) and deletes a non-null
/// value through its vtable slot 0 with 1 (the scalar deleting destructor); then that map is
/// emptied through `00438af0`.
pub fn clear_references_map(e: &mut Engine, this: Ptr) {
    e.call(MAP_REMOVE_ALL, &args![this]);
    let second = this.addr().wrapping_add(0x10);
    e.call(CELL_ARRAY_MAP_REMOVE_ALL, &args![second]);
    let third = this.addr().wrapping_add(0x20);
    e.with_stack(0xc, |e, locals| {
        let value_slot = locals.addr();
        let key_slot = value_slot.wrapping_add(4);
        let position_slot = value_slot.wrapping_add(8);
        let first = e.call(MAP_FIRST_POSITION, &args![third]).u32();
        e.mem.set_u32(position_slot, first);
        while e.mem.u32(position_slot) != 0 {
            e.mem.set_u32(key_slot, 0);
            e.mem.set_u32(value_slot, 0);
            e.call(
                MAP_NEXT_ENTRY,
                &args![third, position_slot, key_slot, value_slot],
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
/// Unnamed in the engine map: destructor of `BGSSaveLoadReferencesMap` (the object `00852a70`
/// builds): empties the maps through `00852b60`, then destroys the members in reverse order:
/// `008533e0` on `+0x20`, `00852870` on `+0x10` and `008532e0` on `this`.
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

/// `00401030` (cdecl: block): the game's `operator delete`.
const OPERATOR_DELETE: u32 = 0x0040_1030;

/// The scalar deleting destructors' end: `operator delete` when bit 0 of `flags` is set. Answers
/// `this`.
#[inline]
fn free_when(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 00852840
/// `BGSCellNumericIDArrayMap` scalar deleting destructor (engine map name; `RET 4`): `00852870`,
/// then deleted on flag bit 0.
pub fn delete_cell_numeric_id_array_map(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x0085_2870,
        destroy_cell_numeric_id_array_map(e, this)
    );
    free_when(e, this, flags)
}

// Typed from 00853030
/// Scalar deleting destructor (engine map: `NiTMap<unsigned int, BSSimpleArray<unsigned int,1024>*>`;
/// `RET 4`): `008531b0`, then deleted on flag bit 0.
pub fn delete_map_28(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0085_31b0, destroy_map_28(e, this));
    free_when(e, this, flags)
}

// Typed from 00853060
/// Scalar deleting destructor (engine map: `NiTPointerMap<unsigned int, unsigned int>`; `RET 4`):
/// `008532e0`, then deleted on flag bit 0.
pub fn delete_map_48(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0085_32e0, destroy_map_48(e, this));
    free_when(e, this, flags)
}

// Typed from 00853090
/// Scalar deleting destructor (engine map: `NiTPointerMap<unsigned int, BGSCellNumericIDArrayMap*>`;
/// `RET 4`): `008533e0`, then deleted on flag bit 0.
pub fn delete_map_68(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0085_33e0, destroy_map_68(e, this));
    free_when(e, this, flags)
}

// Typed from 00853470
/// Scalar deleting destructor of the `NiTMapBase` under `00853030` (engine map name; `RET 4`):
/// `00853210`, then deleted on flag bit 0.
pub fn delete_bucket_table_88(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0085_3210, destroy_bucket_table_88(e, this));
    free_when(e, this, flags)
}

// Typed from 008534a0
/// Scalar deleting destructor of the `NiTMapBase` under `00853060` (engine map name; `RET 4`):
/// `00853340`, then deleted on flag bit 0.
pub fn delete_bucket_table_a8(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0085_3340, destroy_bucket_table_a8(e, this));
    free_when(e, this, flags)
}

// Typed from 008534d0
/// Scalar deleting destructor of the `NiTMapBase` under `00853090` (engine map name; `RET 4`):
/// `00853440`, then deleted on flag bit 0.
pub fn delete_bucket_table_c8(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0085_3440, destroy_bucket_table_c8(e, this));
    free_when(e, this, flags)
}

/// `00425fd0` (unnamed in the engine map): one word; whether the cell is an interior one.
const CELL_IS_INTERIOR: u32 = 0x0042_5fd0;
/// `00544c60` and `00544c30` (unnamed in the engine map): one word; the cell's Y and X grid words.
const CELL_DATA_Y: u32 = 0x0054_4c60;
const CELL_DATA_X: u32 = 0x0054_4c30;
/// `00587410` (`TESWorldSpace::GetKeyForWorldCoord`, cdecl: X, Y): the cell's key from its grid.
const KEY_FOR_WORLD_COORD: u32 = 0x0058_7410;
/// `0054ddd0` (unnamed in the engine map): one word; the cell's world space.
const CELL_WORLD: u32 = 0x0054_ddd0;
/// `006a7ad0` (unnamed in the engine map): the address of `list`'s entry `index`.
const ARRAY_ENTRY: u32 = 0x006a_7ad0;
/// `00852e40` (`BGSSaveLoadReferencesMap::LoadChangedReference`, `thiscall`, `RET 8`).
const LOAD_CHANGED_REFERENCE: u32 = 0x0085_2e40;
/// `00405430` (unnamed in the engine map): removes a key from the map.
const MAP_REMOVE_KEY: u32 = 0x0040_5430;

// Typed from 00852d20
/// `BGSSaveLoadReferencesMap::LoadReferencesForCell` (Xbox PDB). `RET 8`: `cell` and a word passed
/// on to each `LoadChangedReference` (`00852e40`). When `00425fd0(cell)` is true the cell's key is
/// `0084e3a0(cell)` and the map is the one at `+0x10`. Otherwise the key is `00587410(TESObjectCELL::GetDataX(cell), TESObjectCELL::GetDataY(cell))`
/// (`00544c30`, `00544c60`, called Y first) and the map is looked up (`00853130`) in the map at
/// `+0x20` under `0084e3a0(TESObjectCELL::GetWorldSpace(cell))` (`0054ddd0`); a failed lookup
/// leaves it null. With a map, a successful lookup of the cell's key gives a list: each of its
/// `0044ddc0` entries (`006a7ad0(list, index)` gives the entry's address) is loaded through
/// `00852e40(this, entry, word)`; the key is then removed from the map (`00405430`) and the list is
/// deleted through its vtable slot 0 with 1.
pub fn load_references_for_cell(e: &mut Engine, this: Ptr, cell: Ptr, word: u32) {
    e.with_stack(8, |e, locals| {
        let map_slot = locals.addr();
        let list_slot = map_slot.wrapping_add(4);
        e.mem.set_u32(map_slot, 0);
        let key = if e.call(CELL_IS_INTERIOR, &args![cell]).bool() {
            let key = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, cell));
            e.mem.set_u32(map_slot, this.addr().wrapping_add(0x10));
            key
        } else {
            let y = e.call(CELL_DATA_Y, &args![cell]).u32();
            let x = e.call(CELL_DATA_X, &args![cell]).u32();
            let key = e.call(KEY_FOR_WORLD_COORD, &args![x, y]).u32();
            let world = e.call(CELL_WORLD, &args![cell]).u32();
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
            let entry = e.call(ARRAY_ENTRY, &args![list, index]).u32();
            let reference = e.mem.u32(entry);
            e.call(LOAD_CHANGED_REFERENCE, &args![this, reference, word]);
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
