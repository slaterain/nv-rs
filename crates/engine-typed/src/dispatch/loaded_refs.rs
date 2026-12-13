//! `BGSLoadedReferenceCollection` (Xbox PDB): the collection of loaded references in eight
//! `NiTMap`s, its iterator, and the `NiTMap`/`NiTMapBase` constructors and destructors it is built
//! on.
//!
//! Fields as the code reads them: a map is 0x18 bytes - vtable (+0), bucket count (+4), table
//! (+8), allocator word (+0xc), count (+0x10), time stamp (+0x14); the collection is eight maps
//! (dynamic, items, weapons, ammo, containers, actors, radiation, teleport doors at 0, 0x18, 0x30,
//! 0x48, 0x60, 0x78, 0x90, 0xa8); the iterator is 0x38 bytes - form type (+0), base form (+4),
//! activate argument (+8), current map (+0xc), current container (+0x10), its changes (+0x14),
//! position (+0x18), an embedded `ItemChange` (+0x1c) and the map stage (+0x34).
//!
//! **Native.** The exe's order of work. The one-word leaves are the leaf family's, the map lookup
//! this family's, the map set the save family's; the rest (the map clear, the hash table's
//! allocator, the scope guards, the inventory walks, the virtual calls) stay by address.

use super::FAMILY;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// The maps' vtables and the source file name the scope guards are given.
const LOADED_REFERENCE_MAP_VTABLE: u32 = 0x0102_cf0c;
const NI_T_MAP_VTABLE: u32 = 0x0102_cf80;
const NI_T_MAP_BASE_VTABLE: u32 = 0x0102_cfa0;
const SOURCE_FILE_NAME: u32 = 0x0102_cf28;
/// The one collection, the radiation map's form and the time stamp's source object.
const COLLECTION_INSTANCE: u32 = 0x011c_95c8;
const FORM_FOR_RADIATION_MAP: u32 = 0x011c_a264;
const TIME_STAMP_SOURCE: u32 = 0x011f_6394;
/// A `LoadedReferenceMap`'s buckets, the collection's size and a map's size.
const LOADED_REFERENCE_MAP_BUCKETS: u32 = 0x25;
const COLLECTION_SIZE: u32 = 0xc0;
const MAP_SIZE: u32 = 0x18;
/// The map's fields.
const MAP_HASH_SIZE: u32 = 4;
const MAP_TABLE: u32 = 8;
const MAP_ALLOCATOR_COUNT: u32 = 0xc;
const MAP_COUNT: u32 = 0x10;
const MAP_TIME_STAMP: u32 = 0x14;
/// The collection's maps.
const ITEMS_MAP: u32 = 0x18;
const WEAPONS_MAP: u32 = 0x30;
const AMMO_MAP: u32 = 0x48;
const CONTAINERS_MAP: u32 = 0x60;
const ACTORS_MAP: u32 = 0x78;
const RADIATION_MAP: u32 = 0x90;
const TELEPORT_DOOR_MAP: u32 = 0xa8;
/// The iterator's fields.
const ITER_FORM_TYPE: u32 = 0;
const ITER_BASE_FORM: u32 = 4;
const ITER_ACTIVATE_ARGUMENT: u32 = 8;
const ITER_CURRENT_MAP: u32 = 0xc;
const ITER_CURRENT_CONTAINER: u32 = 0x10;
const ITER_CONTAINER_CHANGES: u32 = 0x14;
const ITER_POSITION: u32 = 0x18;
const ITER_ITEM_CHANGE: u32 = 0x1c;
const ITER_MAP_STAGE: u32 = 0x34;
/// The extra data type asked for when the form type is 0x51.
const EXTRA_TYPE_FOR_FORM_51: u8 = 0x5d;
/// A reference's slots: a no-argument predicate (0x160) and a one-argument one (0x22c); a form's
/// no-argument predicate at 0x94.
const REFERENCE_SLOT_160: u32 = 0x160;
const FORM_SLOT_94: u32 = 0x94;
const REFERENCE_SLOT_22C: u32 = 0x22c;
/// Callees with no native body: allocators, the map clear, the guards, the map operations, the
/// extra data getters, the inventory walk and the container activate.
const OPERATOR_NEW: u32 = 0x0040_1000;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const TABLE_ALLOCATE: u32 = 0x00aa_1070;
const TABLE_FREE: u32 = 0x00aa_10f0;
const MEMSET: u32 = 0x0040_3d30;
const GUARD_CONSTRUCT: u32 = 0x0040_4eb0;
const GUARD_DESTRUCT: u32 = 0x0040_4ee0;
const MAP_CLEAR: u32 = 0x0043_8af0;
const MAP_SET_AT: u32 = 0x0084_4700;
const MAP_REMOVE_AT: u32 = 0x0040_5430;
const GET_TIME_STAMP: u32 = 0x0082_5c00;
const GET_FORM_TYPE: u32 = 0x0040_1170;
const CONTAINER_CAN_HOLD_TYPE: u32 = 0x0048_1f30;
const GET_EXTRA_DATA_LIST: u32 = 0x005d_43c0;
const GET_EXTRA_DATA: u32 = 0x0041_0220;
const GET_CONTAINER_CHANGES: u32 = 0x0041_8520;
const TELEPORT_DOOR_PREDICATE: u32 = 0x0056_8e50;
const ITEM_CHANGE_CONSTRUCT: u32 = 0x0076_b630;
const ITEM_CHANGE_RELEASE: u32 = 0x004b_c5f0;
const NEXT_INVENTORY_ITEM: u32 = 0x004d_4830;
const OFFSET_0X18: u32 = 0x0050_0940;
const MAP_FIRST_POSITION: u32 = 0x004b_9ba0;
const MAP_NEXT_ITEM: u32 = 0x006b_7f20;
const REFERENCE_FLAG_2000000: u32 = 0x0040_1210;
const CONTAINER_CAN_ACTIVATE: u32 = 0x0051_6cd0;

fn at(this: u32, offset: u32) -> u32 {
    this.wrapping_add(offset)
}

/// The map at `offset` of the collection, as a word.
fn map_of(collection: u32, offset: u32) -> u32 {
    at(collection, offset)
}

/// The collection's map for a form type: weapons for 0x28, ammo for 0x29, else 0.
fn map_for_type(collection: u32, form_type: u32) -> u32 {
    match form_type {
        0x28 => map_of(collection, WEAPONS_MAP),
        0x29 => map_of(collection, AMMO_MAP),
        _ => 0,
    }
}

/// Adds a reference to a map if its key is not there yet: counts it and takes a new time stamp.
/// Answers whether it was added.
fn add_reference(e: &mut Engine, map: u32, reference: u32) -> bool {
    e.with_stack(4, |e, found| {
        let found = found.addr();
        e.mem.set_u32(found, 0);
        let key = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, reference));
        if e.call(0x0085_3130, &args![map, key, found]).bool() {
            return false;
        }
        let key = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, reference));
        e.call(MAP_SET_AT, &args![map, key, reference]);
        let count = e.mem.u32(at(map, MAP_COUNT));
        e.mem.set_u32(at(map, MAP_COUNT), count.wrapping_add(1));
        let stamp = e.call(GET_TIME_STAMP, &args![TIME_STAMP_SOURCE]).u32();
        e.mem.set_u32(at(map, MAP_TIME_STAMP), stamp);
        true
    })
}

/// Removes a reference from a map by its key: when something was removed the count goes down and
/// the time stamp is renewed. Answers whether it was removed.
fn remove_reference(e: &mut Engine, map: u32, reference: u32) -> bool {
    let key = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, reference));
    if !e.call(MAP_REMOVE_AT, &args![map, key]).bool() {
        return false;
    }
    let count = e.mem.u32(at(map, MAP_COUNT));
    e.mem.set_u32(at(map, MAP_COUNT), count.wrapping_sub(1));
    let stamp = e.call(GET_TIME_STAMP, &args![TIME_STAMP_SOURCE]).u32();
    e.mem.set_u32(at(map, MAP_TIME_STAMP), stamp);
    true
}

/// The extra data of the given type on a reference: its list, then the entry looked up.
fn extra_data_of(e: &mut Engine, reference: u32, extra_type: u8) -> u32 {
    let list = e.call(GET_EXTRA_DATA_LIST, &args![reference]).u32();
    e.call(GET_EXTRA_DATA, &args![list, u32::from(extra_type)])
        .u32()
}

/// The embedded `ItemChange`'s words at +0xc and +0x10 and byte at +0x14 cleared.
fn clear_item_change(e: &mut Engine, this: u32) {
    e.mem.set_u32(at(this, 0xc), 0);
    e.mem.set_u32(at(this, 0x10), 0);
    e.mem.set_u8(at(this, 0x14), 0);
}

// Typed from 00526b00
/// `LoadedReferenceMap` constructor (`thiscall(this)`): the `NiTMap` constructor with 37 buckets,
/// the vtable, count and time stamp zero. Answers `this`.
pub fn map_construct(e: &mut Engine, this: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x0052_7770,
        ni_t_map_construct(e, this, LOADED_REFERENCE_MAP_BUCKETS)
    );
    e.mem.set_u32(this, LOADED_REFERENCE_MAP_VTABLE);
    e.mem.set_u32(at(this, MAP_COUNT), 0);
    e.mem.set_u32(at(this, MAP_TIME_STAMP), 0);
    this
}

// Typed from 00526b40
/// `LoadedReferenceMap::_scalar_deleting_destructor_` (`thiscall(this, flags)`): the destructor
/// body, then the free when bit 0 of `flags` is set. Answers `this`.
pub fn map_scalar_deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x0052_6b70, map_destruct(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 00526b70
/// `LoadedReferenceMap` destructor body (`thiscall(this)`): the vtable, the map cleared, then the
/// `NiTMap` destructor body.
pub fn map_destruct(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, LOADED_REFERENCE_MAP_VTABLE);
    e.call(MAP_CLEAR, &args![this]);
    typed_call!(FAMILY, 0x0052_7840, ni_t_map_destruct(e, this));
}

// Typed from 00526bd0
/// Adds a reference to a `LoadedReferenceMap` (`thiscall(map, reference)`): looks its key up and,
/// when it is not there yet, stores it, counts it and takes a new time stamp. Answers whether it
/// was added.
pub fn map_add(e: &mut Engine, this: u32, reference: u32) -> bool {
    add_reference(e, this, reference)
}

// Typed from 00526c40
/// Removes a reference from a `LoadedReferenceMap` (`thiscall(map, reference)`): by its key. Answers
/// whether it was removed.
pub fn map_remove(e: &mut Engine, this: u32, reference: u32) -> bool {
    remove_reference(e, this, reference)
}

// Typed from 00526c90
/// `BGSLoadedReferenceCollection` constructor (`thiscall(this)`): constructs its eight maps in
/// order. Answers `this`.
pub fn collection_construct(e: &mut Engine, this: u32) -> u32 {
    for index in 0..8 {
        typed_call!(
            FAMILY,
            0x0052_6b00,
            map_construct(e, at(this, index * MAP_SIZE))
        );
    }
    this
}

// Typed from 00526d50
/// `BGSLoadedReferenceCollection` destructor body (`thiscall(this)`): destroys the eight maps from
/// the last to the first.
pub fn collection_destruct(e: &mut Engine, this: u32) {
    for index in (0..8).rev() {
        typed_call!(
            FAMILY,
            0x0052_6b70,
            map_destruct(e, at(this, index * MAP_SIZE))
        );
    }
}

// Typed from 00526e10
/// Creates the one collection (`cdecl`): under a scope guard (0x2c, 1, the source file, line 0x58)
/// allocates 0xc0 bytes, constructs the collection when that succeeded, and stores it at
/// `011c95c8`.
pub fn collection_new(e: &mut Engine) {
    e.with_stack(4, |e, guard| {
        let guard = guard.addr();
        e.call(
            GUARD_CONSTRUCT,
            &args![guard, 0x2cu32, 1u32, SOURCE_FILE_NAME, 0x58u32],
        );
        let block = e.call(OPERATOR_NEW, &args![COLLECTION_SIZE]).u32();
        let collection = if block == 0 {
            0
        } else {
            typed_call!(FAMILY, 0x0052_6c90, collection_construct(e, block))
        };
        e.mem.set_u32(COLLECTION_INSTANCE, collection);
        e.call(GUARD_DESTRUCT, &args![guard]);
    });
}

// Typed from 00526eb0
/// Destroys the one collection (`cdecl`): its scalar deleting destructor with the free flag when
/// it exists, then the global cleared.
pub fn collection_delete(e: &mut Engine) {
    let collection = e.mem.u32(COLLECTION_INSTANCE);
    if collection != 0 {
        typed_call!(
            FAMILY,
            0x0052_6ef0,
            collection_scalar_deleting_destructor(e, collection, 1)
        );
    }
    e.mem.set_u32(COLLECTION_INSTANCE, 0);
}

// Typed from 00526ef0
/// `BGSLoadedReferenceCollection`'s scalar deleting destructor (`thiscall(this, flags)`): the
/// destructor body, then the free when bit 0 of `flags` is set. Answers `this`.
pub fn collection_scalar_deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x0052_6d50, collection_destruct(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 00526f20
/// Sorts a reference into the collection's maps by the type of its base form (`thiscall(this,
/// reference)`), under a scope guard: the items map and the type's map when `ContainerCanHoldType`
/// accepts the type; type 0x1b the containers map; 0x2a or 0x2b the actors map; the radiation map
/// when the base form is the global form at `011ca264`; type 0x51 with extra data 0x5d present
/// the radiation map; type 0x1c with `00568e50` non-zero the teleport door map.
pub fn collection_add(e: &mut Engine, this: u32, reference: u32) {
    e.with_stack(4, |e, guard| {
        let guard = guard.addr();
        e.call(
            GUARD_CONSTRUCT,
            &args![guard, 0x2cu32, 1u32, SOURCE_FILE_NAME, 0x68u32],
        );
        let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
        let form_type = e.call(GET_FORM_TYPE, &args![form]).u32();
        if e.call(CONTAINER_CAN_HOLD_TYPE, &args![form_type & 0xff])
            .bool()
        {
            typed_call!(
                FAMILY,
                0x0052_6bd0,
                map_add(e, map_of(this, ITEMS_MAP), reference)
            );
            let map = map_for_type(this, form_type);
            if map != 0 {
                typed_call!(FAMILY, 0x0052_6bd0, map_add(e, map, reference));
            }
        }
        if form_type == 0x1b {
            typed_call!(
                FAMILY,
                0x0052_6bd0,
                map_add(e, map_of(this, CONTAINERS_MAP), reference)
            );
        }
        if form_type == 0x2a || form_type == 0x2b {
            typed_call!(
                FAMILY,
                0x0052_6bd0,
                map_add(e, map_of(this, ACTORS_MAP), reference)
            );
        }
        let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
        if form == e.mem.u32(FORM_FOR_RADIATION_MAP) {
            typed_call!(
                FAMILY,
                0x0052_6bd0,
                map_add(e, map_of(this, RADIATION_MAP), reference)
            );
        }
        if form_type == 0x51
            && typed_call!(
                FAMILY,
                0x0052_7080,
                extra_data_lookup(e, reference, EXTRA_TYPE_FOR_FORM_51)
            ) != 0
        {
            typed_call!(
                FAMILY,
                0x0052_6bd0,
                map_add(e, map_of(this, RADIATION_MAP), reference)
            );
        }
        if form_type == 0x1c && e.call(TELEPORT_DOOR_PREDICATE, &args![reference]).u32() != 0 {
            typed_call!(
                FAMILY,
                0x0052_6bd0,
                map_add(e, map_of(this, TELEPORT_DOOR_MAP), reference)
            );
        }
        e.call(GUARD_DESTRUCT, &args![guard]);
    });
}

// Typed from 00527080
/// Looks up the extra data of the given type on a reference (`thiscall(reference, type)`): its
/// extra data list, then the entry found in it.
pub fn extra_data_lookup(e: &mut Engine, this: u32, extra_type: u8) -> u32 {
    extra_data_of(e, this, extra_type)
}

// Typed from 005270b0
/// The reverse of [`collection_add`] (`thiscall(this, reference)`): removes a reference from the
/// same maps. Unlike the add, the type 0x51 case removes from the radiation map without asking
/// for the extra data.
pub fn collection_remove(e: &mut Engine, this: u32, reference: u32) {
    let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
    let form_type = e.call(GET_FORM_TYPE, &args![form]).u32();
    if e.call(CONTAINER_CAN_HOLD_TYPE, &args![form_type & 0xff])
        .bool()
    {
        typed_call!(
            FAMILY,
            0x0052_6c40,
            map_remove(e, map_of(this, ITEMS_MAP), reference)
        );
        let map = map_for_type(this, form_type);
        if map != 0 {
            typed_call!(FAMILY, 0x0052_6c40, map_remove(e, map, reference));
        }
    }
    if form_type == 0x1b {
        typed_call!(
            FAMILY,
            0x0052_6c40,
            map_remove(e, map_of(this, CONTAINERS_MAP), reference)
        );
    }
    if form_type == 0x2a || form_type == 0x2b {
        typed_call!(
            FAMILY,
            0x0052_6c40,
            map_remove(e, map_of(this, ACTORS_MAP), reference)
        );
    }
    let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
    if form == e.mem.u32(FORM_FOR_RADIATION_MAP) {
        typed_call!(
            FAMILY,
            0x0052_6c40,
            map_remove(e, map_of(this, RADIATION_MAP), reference)
        );
    }
    if form_type == 0x51 {
        typed_call!(
            FAMILY,
            0x0052_6c40,
            map_remove(e, map_of(this, RADIATION_MAP), reference)
        );
    }
    if form_type == 0x1c && e.call(TELEPORT_DOOR_PREDICATE, &args![reference]).u32() != 0 {
        typed_call!(
            FAMILY,
            0x0052_6c40,
            map_remove(e, map_of(this, TELEPORT_DOOR_MAP), reference)
        );
    }
}

// Typed from 005271b0
/// The collection's map for a form type: the weapons map for 0x28, the ammo map for 0x29, else 0.
pub fn map_of_type(_e: &mut Engine, this: u32, form_type: u32) -> u32 {
    map_for_type(this, form_type)
}

// Typed from 005271f0
/// Iterator constructor searching by form type (`thiscall(this, type, argument)`): stores the
/// type, a null base form and the argument, constructs the embedded `ItemChange` and resets the
/// walk. Answers `this`.
pub fn iterator_new(e: &mut Engine, this: u32, form_type: u32, activate_argument: u32) -> u32 {
    e.mem.set_u32(at(this, ITER_FORM_TYPE), form_type);
    e.mem.set_u32(at(this, ITER_BASE_FORM), 0);
    e.mem
        .set_u32(at(this, ITER_ACTIVATE_ARGUMENT), activate_argument);
    typed_call!(
        FAMILY,
        0x0052_7270,
        item_change_init(e, at(this, ITER_ITEM_CHANGE))
    );
    typed_call!(FAMILY, 0x0052_7350, iterator_reset(e, this));
    this
}

// Typed from 00527270
/// The embedded `ItemChange` initializer (`thiscall(this)`): its constructor, then the words at
/// +0xc and +0x10 and the byte at +0x14 zero. Answers `this`.
pub fn item_change_init(e: &mut Engine, this: u32) -> u32 {
    e.call(ITEM_CHANGE_CONSTRUCT, &args![this]);
    clear_item_change(e, this);
    this
}

// Typed from 005272b0
/// The embedded `ItemChange` cleanup (`thiscall(this)`): the first word cleared, then
/// `004bc5f0`.
pub fn item_change_cleanup(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, 0);
    e.call(ITEM_CHANGE_RELEASE, &args![this]);
}

// Typed from 005272d0
/// Iterator constructor searching by base form (`thiscall(this, base, argument)`): the type is
/// the base form's type, the base form and argument stored, the embedded `ItemChange`
/// constructed and the walk reset. Answers `this`.
pub fn iterator_new_for_form(
    e: &mut Engine,
    this: u32,
    base_form: u32,
    activate_argument: u32,
) -> u32 {
    let form_type = e.call(GET_FORM_TYPE, &args![base_form]).u32();
    e.mem.set_u32(at(this, ITER_FORM_TYPE), form_type);
    e.mem.set_u32(at(this, ITER_BASE_FORM), base_form);
    e.mem
        .set_u32(at(this, ITER_ACTIVATE_ARGUMENT), activate_argument);
    typed_call!(
        FAMILY,
        0x0052_7270,
        item_change_init(e, at(this, ITER_ITEM_CHANGE))
    );
    typed_call!(FAMILY, 0x0052_7350, iterator_reset(e, this));
    this
}

// Typed from 00527350
/// Resets an iterator's walk (`thiscall(this)`): no container, no changes, stage zero; the map is
/// the collection's map for the type or, when there is none, the object `00500940` returns for
/// the collection; the position is the map's first.
pub fn iterator_reset(e: &mut Engine, this: u32) {
    e.mem.set_u32(at(this, ITER_CURRENT_CONTAINER), 0);
    e.mem.set_u32(at(this, ITER_CONTAINER_CHANGES), 0);
    e.mem.set_u8(at(this, ITER_MAP_STAGE), 0);
    let collection = e.mem.u32(COLLECTION_INSTANCE);
    let form_type = e.mem.u32(at(this, ITER_FORM_TYPE));
    let mut map = map_for_type(collection, form_type);
    e.mem.set_u32(at(this, ITER_CURRENT_MAP), map);
    if map == 0 {
        map = e.call(OFFSET_0X18, &args![collection]).u32();
        e.mem.set_u32(at(this, ITER_CURRENT_MAP), map);
    }
    let position = e.call(MAP_FIRST_POSITION, &args![map]).u32();
    e.mem.set_u32(at(this, ITER_POSITION), position);
}

// Typed from 005273c0
/// Steps a loaded-reference iterator (`thiscall(this, iterator, out_reference, out_item, flags)`)
/// and answers whether a matching reference was found; see [`next_loaded_reference`].
pub fn iterator_next(
    e: &mut Engine,
    this: u32,
    iterator: u32,
    out_reference: u32,
    out_item: u32,
    flags: u32,
) -> bool {
    e.with_stack(12, |e, scratch| {
        next_loaded_reference(
            e,
            this,
            iterator,
            out_reference,
            out_item,
            flags,
            scratch.addr(),
        )
    })
}

/// The body of `005273c0`; `scratch` holds its three stack locals: the inventory entry (+0), the
/// map key (+4) and the map value (+8).
fn next_loaded_reference(
    e: &mut Engine,
    this: u32,
    iter: u32,
    out_reference: u32,
    out_item: u32,
    flags: u32,
    scratch: u32,
) -> bool {
    let entry_slot = scratch;
    let key_slot = at(scratch, 4);
    let value_slot = at(scratch, 8);
    let item_change = at(iter, ITER_ITEM_CHANGE);
    let containers_map = map_of(this, CONTAINERS_MAP);
    let actors_map = map_of(this, ACTORS_MAP);
    let items_map = map_of(this, ITEMS_MAP);
    'restart: loop {
        if e.mem.u32(at(iter, ITER_CURRENT_MAP)) == 0 {
            return false;
        }
        if e.mem.u32(at(iter, ITER_CURRENT_CONTAINER)) != 0 {
            e.mem.set_u32(entry_slot, 0);
            loop {
                let changes = e.mem.u32(at(iter, ITER_CONTAINER_CHANGES));
                let more = e
                    .call(
                        NEXT_INVENTORY_ITEM,
                        &args![changes, item_change, entry_slot, 1u32],
                    )
                    .bool();
                if !more {
                    typed_call!(FAMILY, 0x0052_7740, inventory_clear(e, item_change));
                    e.mem.set_u32(at(iter, ITER_CONTAINER_CHANGES), 0);
                    e.mem.set_u32(at(iter, ITER_CURRENT_CONTAINER), 0);
                    break;
                }
                let entry = e.mem.u32(entry_slot);
                let base_form = e.mem.u32(at(iter, ITER_BASE_FORM));
                let matches = if base_form != 0 {
                    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry)) == base_form
                } else {
                    let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
                    e.call(GET_FORM_TYPE, &args![form]).u32() == e.mem.u32(at(iter, ITER_FORM_TYPE))
                };
                if matches && typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, entry)) != 0
                {
                    let container = e.mem.u32(at(iter, ITER_CURRENT_CONTAINER));
                    e.mem.set_u32(out_reference, container);
                    e.mem.set_u32(out_item, entry);
                    return true;
                }
            }
        }
        while e.mem.u32(at(iter, ITER_POSITION)) == 0 {
            match e.mem.u8(at(iter, ITER_MAP_STAGE)) {
                0 => {
                    if flags & 1 != 0 {
                        e.mem.set_u32(at(iter, ITER_CURRENT_MAP), containers_map);
                    }
                }
                1 => {
                    if flags & 6 != 0 {
                        e.mem.set_u32(at(iter, ITER_CURRENT_MAP), actors_map);
                    }
                }
                2 => {
                    e.mem.set_u32(at(iter, ITER_CURRENT_MAP), 0);
                    return false;
                }
                _ => {}
            }
            let stage = e.mem.u8(at(iter, ITER_MAP_STAGE));
            e.mem
                .set_u8(at(iter, ITER_MAP_STAGE), stage.wrapping_add(1));
            let map = e.mem.u32(at(iter, ITER_CURRENT_MAP));
            if map != 0 {
                let position = e.call(MAP_FIRST_POSITION, &args![map]).u32();
                e.mem.set_u32(at(iter, ITER_POSITION), position);
            }
        }
        let past_first_stage = e.mem.u8(at(iter, ITER_MAP_STAGE)) != 0;
        let not_items_map = e.mem.u32(at(iter, ITER_CURRENT_MAP)) != items_map;

        loop {
            if e.mem.u32(at(iter, ITER_POSITION)) == 0 {
                continue 'restart;
            }
            e.mem.set_u32(key_slot, 0);
            e.mem.set_u32(value_slot, 0);
            let map = e.mem.u32(at(iter, ITER_CURRENT_MAP));
            e.call(
                MAP_NEXT_ITEM,
                &args![map, at(iter, ITER_POSITION), key_slot, value_slot],
            );
            let reference = e.mem.u32(value_slot);
            if typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, reference))
                || typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, reference))
                || e.vcall(reference, REFERENCE_SLOT_160, &args![]).bool()
            {
                continue;
            }
            let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
            if e.vcall(form, FORM_SLOT_94, &args![]).bool() {
                continue;
            }
            if e.call(REFERENCE_FLAG_2000000, &args![reference]).bool() && flags & 8 == 0 {
                continue;
            }
            if !past_first_stage {
                let base_form = e.mem.u32(at(iter, ITER_BASE_FORM));
                if base_form != 0 {
                    let form =
                        typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
                    if base_form != form {
                        continue;
                    }
                } else if !not_items_map {
                    let form =
                        typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
                    let form_type = e.call(GET_FORM_TYPE, &args![form]).u32();
                    if e.mem.u32(at(iter, ITER_FORM_TYPE)) != form_type {
                        continue;
                    }
                }
                e.mem.set_u32(out_reference, reference);
                e.mem.set_u32(out_item, 0);
                return true;
            }
            if e.mem.u32(at(iter, ITER_CURRENT_MAP)) == actors_map {
                let wants_a = flags & 2 != 0;
                let wants_b = flags & 4 != 0;
                if wants_a != wants_b {
                    let answer = e.vcall(reference, REFERENCE_SLOT_22C, &args![0u32]).u8();
                    if u32::from(answer) == u32::from(!wants_a) {
                        continue;
                    }
                }
            } else {
                let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
                let form_type = e.call(GET_FORM_TYPE, &args![form]).u32();
                if form_type == 0x1b {
                    let form =
                        typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
                    let activate_argument = e.mem.u32(at(iter, ITER_ACTIVATE_ARGUMENT));
                    if !e
                        .call(
                            CONTAINER_CAN_ACTIVATE,
                            &args![form, reference, activate_argument, 0u32],
                        )
                        .bool()
                    {
                        continue;
                    }
                }
            }
            let list = e.call(GET_EXTRA_DATA_LIST, &args![reference]).u32();
            let changes = e.call(GET_CONTAINER_CHANGES, &args![list]).u32();
            e.mem.set_u32(at(iter, ITER_CONTAINER_CHANGES), changes);
            if changes != 0 {
                e.mem.set_u32(at(iter, ITER_CURRENT_CONTAINER), reference);
            }
            continue 'restart;
        }
    }
}

// Typed from 00527740
/// Clears the words at +0xc and +0x10 and the byte at +0x14 of the embedded `ItemChange`.
pub fn inventory_clear(e: &mut Engine, this: u32) {
    clear_item_change(e, this);
}

// Typed from 00527770
/// `NiTMap<unsigned int, TESObjectREFR *>` constructor (`thiscall(this, hash_size)`): the
/// `NiTMapBase` constructor with `hash_size` buckets, then the vtable. Answers `this`.
pub fn ni_t_map_construct(e: &mut Engine, this: u32, hash_size: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x0052_77d0,
        ni_t_map_base_construct(e, this, hash_size)
    );
    e.mem.set_u32(this, NI_T_MAP_VTABLE);
    this
}

// Typed from 005277a0
/// `NiTMap<unsigned int, TESObjectREFR *>::_scalar_deleting_destructor_` (`thiscall(this,
/// flags)`): the destructor body, then the free when bit 0 of `flags` is set. Answers `this`.
pub fn ni_t_map_scalar_deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x0052_7840, ni_t_map_destruct(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 005277d0
/// `NiTMapBase<..., unsigned int, TESObjectREFR *>` constructor (`thiscall(this, hash_size)`):
/// the vtable, the bucket count, a zero count, and a hash table of `hash_size` words, allocated
/// and cleared. Answers `this`.
pub fn ni_t_map_base_construct(e: &mut Engine, this: u32, hash_size: u32) -> u32 {
    e.mem.set_u32(this, NI_T_MAP_BASE_VTABLE);
    e.mem.set_u32(at(this, MAP_HASH_SIZE), hash_size);
    e.mem.set_u32(at(this, MAP_ALLOCATOR_COUNT), 0);
    let table = e
        .call(TABLE_ALLOCATE, &args![hash_size.wrapping_shl(2)])
        .u32();
    e.mem.set_u32(at(this, MAP_TABLE), table);
    let buckets = e.mem.u32(at(this, MAP_HASH_SIZE));
    e.call(MEMSET, &args![table, 0u32, buckets.wrapping_shl(2)]);
    this
}

// Typed from 00527840
/// `NiTMap<unsigned int, TESObjectREFR *>` destructor body (`thiscall(this)`): the vtable, the map
/// cleared and the `NiTMapBase` destructor body.
pub fn ni_t_map_destruct(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, NI_T_MAP_VTABLE);
    e.call(MAP_CLEAR, &args![this]);
    typed_call!(FAMILY, 0x0052_78a0, ni_t_map_base_destruct(e, this));
}

// Typed from 005278a0
/// `NiTMapBase<..., unsigned int, TESObjectREFR *>` destructor body (`thiscall(this)`): the
/// vtable, the map cleared and the hash table freed.
pub fn ni_t_map_base_destruct(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, NI_T_MAP_BASE_VTABLE);
    e.call(MAP_CLEAR, &args![this]);
    let table = e.mem.u32(at(this, MAP_TABLE));
    e.call(TABLE_FREE, &args![table]);
}

// Typed from 005278d0
/// `NiTMapBase<...>::_scalar_deleting_destructor_` (`thiscall(this, flags)`): the destructor body,
/// then the free when bit 0 of `flags` is set. Answers `this`.
pub fn ni_t_map_base_scalar_deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x0052_78a0, ni_t_map_base_destruct(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}
