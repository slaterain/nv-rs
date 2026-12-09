//! `fallout shared/havok/bgsacousticspacelistener`: the acoustic space listener, its removal
//! queue map (`NiTMap<TESObjectREFR *, int>` at +0x18) and the map's base classes. Contact
//! callbacks clear or queue acoustic spaces; `Update` counts queued removals down.
//!
//! `BGSAcousticSpaceListener` (Xbox PDB) is 0x28 bytes; `bBufferRemovalOperations` is the byte at
//! +0x14 and the removal queue map starts at +0x18. The map is a `NiTMapBase`: vtable +0, hash size
//! +4, bucket table +8, count +0xC.
//!
//! **Threads.** Havok's listeners are used on the main thread: `Threads::Main`. **Floats.** None.

use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

use super::FAMILY;

/// `bBufferRemovalOperations` (Xbox PDB), a bool at +0x14.
const BUFFER_REMOVAL_OPERATIONS: u32 = 0x14;
/// Offset of `RemovalQueueMap` (`NiTMap<TESObjectREFR *,int>`, Xbox PDB).
const REMOVAL_QUEUE_MAP: u32 = 0x18;
/// `BGSAcousticSpaceListener` vtable (RTTI `.?AVBGSAcousticSpaceListener@@`).
const LISTENER_VTABLE: u32 = 0x0104_d8e8;
/// `NiTMap<TESObjectREFR *,int>` vtable (RTTI).
const REF_MAP_VTABLE: u32 = 0x0104_d948;
/// `NiTMapBase<DFALL<NiTMapItem<TESObjectREFR *,int>>,TESObjectREFR *,int>` vtable (RTTI).
const REF_MAP_BASE_VTABLE: u32 = 0x0104_d968;
/// The global reference these callbacks compare against (other units read it as the player
/// character; not confirmed here).
const REFERENCE_GLOBAL_011DEA3C: u32 = 0x011d_ea3c;

/// `TESHavokUtilities::FindCollidableRef` (Xbox PDB), another unit.
const FIND_COLLIDABLE_REF: u32 = 0x0062_b4e0;
/// `FalloutAudio::ClearAcousticSpace` (engine map name), called with one word.
const CLEAR_ACOUSTIC_SPACE: u32 = 0x0082_eb70;
/// Unnamed one-word callee taken on the add path (`0082eae0`).
const ADD_PATH_CALLEE: u32 = 0x0082_eae0;
/// Map `SetAt(key, value)` (`00844700`, a folded `NiTMapBase<..>::SetAt` body).
const MAP_SET_AT: u32 = 0x0084_4700;
/// Map `RemoveAt(key)` (`00405430`, a folded `NiTMapBase<..>::RemoveAt` body).
const MAP_REMOVE_AT: u32 = 0x0040_5430;
/// Map first-position getter (`004b9ba0`).
const MAP_GET_FIRST_POS: u32 = 0x004b_9ba0;
/// Map `GetNext(&pos, &key, &value)` (`006b7f20`).
const MAP_GET_NEXT: u32 = 0x006b_7f20;
/// Map `RemoveAll` (`00438af0`).
const MAP_REMOVE_ALL: u32 = 0x0043_8af0;
/// `operator delete` (`00401030`), cdecl, one pointer word.
const FREE: u32 = 0x0040_1030;
/// `005545f0`: the listener's base destructor.
const BASE_DESTRUCTOR: u32 = 0x0055_45f0;
/// `00aa1070` / `00aa10f0`: the game's allocate and free of a block.
const ALLOCATE: u32 = 0x00aa_1070;
const FREE_BLOCK: u32 = 0x00aa_10f0;
/// `00403d30`: fills a block with a byte.
const FILL: u32 = 0x0040_3d30;

// Typed from 0061f5a0
/// `BGSAcousticSpaceListener::_scalar_deleting_destructor_` (Xbox PDB): the destructor body and,
/// when bit 0 of `flags` is set, the object's free. Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0061_f5d0, destructor_body(e, this));
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

// Typed from 0061f5d0
/// `BGSAcousticSpaceListener` destructor body: sets its vtable, destroys the removal queue map
/// and runs the base destructor (`005545f0`). The exception frame's unwind is not modelled.
pub fn destructor_body(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), LISTENER_VTABLE);
    typed_call!(
        FAMILY,
        0x0061_fae0,
        map_destructor_body(e, Ptr::new(this.addr().wrapping_add(REMOVAL_QUEUE_MAP)))
    );
    e.call(BASE_DESTRUCTOR, &args![this]);
}

// Typed from 0061f630
/// `BGSAcousticSpaceListener::entityRemovedCallback` (Xbox PDB): clears the acoustic space when
/// the removed entity belongs to the reference in the global at `011dea3c`.
pub fn entity_removed_callback(e: &mut Engine, _this: Ptr, entity: Ptr) {
    let reference: u32 = e.global(REFERENCE_GLOBAL_011DEA3C);
    if reference == 0 {
        return;
    }
    if e.call(0x004e_af60, &args![reference]).bool() {
        let removed = e.call(0x0046_0140, &args![entity]).u32();
        let reference: u32 = e.global(REFERENCE_GLOBAL_011DEA3C);
        let holder = typed_call!(FAMILY, 0x0061_f6c0, holder_getter(e, Ptr::new(reference)));
        let own = e.call(0x0043_b560, &args![holder]).u32();
        if removed == own {
            e.call(CLEAR_ACOUSTIC_SPACE, &args![0u32]);
        }
    } else {
        let collidable = e.call(0x0046_0140, &args![entity]).u32();
        let found = e.call(FIND_COLLIDABLE_REF, &args![collidable]).u32();
        if found == e.global::<u32>(REFERENCE_GLOBAL_011DEA3C) {
            e.call(CLEAR_ACOUSTIC_SPACE, &args![0u32]);
        }
    }
}

// Typed from 0061f6c0
/// Reads the pointer held at `this + 0xdec` through `00559450`.
pub fn holder_getter(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, this.addr().wrapping_add(0xdec))
    )
}

/// The reference on the other side of a contact with the global reference, as both contact
/// callbacks compute it (0 when the contact is not with it).
fn contact_partner(e: &mut Engine, event: Ptr) -> u32 {
    let reference: u32 = e.global(REFERENCE_GLOBAL_011DEA3C);
    let mut partner = 0;
    if e.call(0x004e_af60, &args![reference]).bool() {
        let reference: u32 = e.global(REFERENCE_GLOBAL_011DEA3C);
        let holder = typed_call!(FAMILY, 0x0061_f6c0, holder_getter(e, Ptr::new(reference)));
        let own = e.call(0x0043_b560, &args![holder]).u32();
        if e.mem.u32(event.addr().wrapping_add(0x48)) == own {
            let other = e.mem.u32(event.addr().wrapping_add(0x20));
            partner = e.call(FIND_COLLIDABLE_REF, &args![other]).u32();
        }
    } else {
        let first = e.mem.u32(event.addr().wrapping_add(0x48));
        let found = e.call(FIND_COLLIDABLE_REF, &args![first]).u32();
        if found == e.global::<u32>(REFERENCE_GLOBAL_011DEA3C) {
            let other = e.mem.u32(event.addr().wrapping_add(0x20));
            partner = e.call(FIND_COLLIDABLE_REF, &args![other]).u32();
        }
    }
    partner
}

// Typed from 0061f6e0
/// `BGSAcousticSpaceListener::contactPointAddedCallback` (Xbox PDB): finds the reference
/// touching the global reference (event words +0x48 and +0x20); unless a buffered removal of it
/// was cancelled, passes its key to `0082eae0`. True when such a reference was found.
pub fn contact_point_added_callback(e: &mut Engine, this: Ptr, event: Ptr) -> bool {
    let partner = contact_partner(e, event);
    if partner == 0 {
        return false;
    }
    let cancelled = e
        .mem
        .u8(this.addr().wrapping_add(BUFFER_REMOVAL_OPERATIONS))
        != 0
        && cancel_removal(e, this, Ptr::new(partner), false) != 0;
    if !cancelled {
        let key = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, partner));
        e.call(ADD_PATH_CALLEE, &args![key]);
    }
    true
}

// Typed from 0061f7b0
/// `BGSAcousticSpaceListener::contactPointRemovedCallback` (Xbox PDB): for the reference
/// touching the global reference, queues its removal when removals are buffered, else clears its
/// acoustic space at once. Returns false (`AL` = 0; the upper bytes of `EAX` are left from the
/// last call).
pub fn contact_point_removed_callback(e: &mut Engine, this: Ptr, event: Ptr) -> bool {
    let partner = contact_partner(e, event);
    if partner != 0 {
        if e.mem
            .u8(this.addr().wrapping_add(BUFFER_REMOVAL_OPERATIONS))
            != 0
        {
            typed_call!(
                FAMILY,
                0x0061_f870,
                queue_removal(e, this, Ptr::new(partner))
            );
        } else {
            let key = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, partner));
            e.call(CLEAR_ACOUSTIC_SPACE, &args![key]);
        }
    }
    false
}

// Typed from 0061f870
/// Queues a reference in the removal map with a count of 5.
pub fn queue_removal(e: &mut Engine, this: Ptr, reference: Ptr) {
    e.call(
        MAP_SET_AT,
        &args![this.addr().wrapping_add(REMOVAL_QUEUE_MAP), reference, 5u32],
    );
}

// Typed from 0061f890
/// Removes a reference from the removal map; when it was there and `clear` is set, clears its
/// acoustic space. Returns whether it was removed.
pub fn cancel_removal(e: &mut Engine, this: Ptr, reference: Ptr, clear: bool) -> u8 {
    let removed = e
        .call(
            MAP_REMOVE_AT,
            &args![this.addr().wrapping_add(REMOVAL_QUEUE_MAP), reference],
        )
        .u8();
    if removed != 0 && clear {
        let key = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
        e.call(CLEAR_ACOUSTIC_SPACE, &args![key]);
    }
    removed
}

// Typed from 0061f8e0
/// Clears the acoustic space of every queued reference, then empties the removal map. The stack
/// word it takes (`RET 4`) is never read.
pub fn flush_removals(e: &mut Engine, this: Ptr, _unused: u32) {
    let map = this.addr().wrapping_add(REMOVAL_QUEUE_MAP);
    e.with_stack(12, |e, locals| {
        let position = locals.addr();
        let key = position.wrapping_add(4);
        let value = position.wrapping_add(8);
        let first = e.call(MAP_GET_FIRST_POS, &args![map]).u32();
        e.mem.set_u32(position, first);
        while e.mem.u32(position) != 0 {
            e.call(MAP_GET_NEXT, &args![map, position, key, value]);
            let audio_key = typed_call!(
                leaf::FAMILY,
                0x007a_f430,
                leaf::word_at_20(e, e.mem.u32(key))
            );
            e.call(CLEAR_ACOUSTIC_SPACE, &args![audio_key]);
        }
    });
    e.call(MAP_REMOVE_ALL, &args![map]);
}

// Typed from 0061f940
/// `BGSAcousticSpaceListener::Update` (Xbox PDB): counts every queued removal down by one, then
/// repeatedly removes the first entry whose count is 0 and clears its acoustic space,
/// restarting the scan after each. The stack word it takes (`RET 4`) is never read.
pub fn update(e: &mut Engine, this: Ptr, _unused: u32) {
    let map = this.addr().wrapping_add(REMOVAL_QUEUE_MAP);
    e.with_stack(24, |e, locals| {
        let position = locals.addr();
        let key = position.wrapping_add(4);
        let value = position.wrapping_add(8);
        let first = e.call(MAP_GET_FIRST_POS, &args![map]).u32();
        e.mem.set_u32(position, first);
        while e.mem.u32(position) != 0 {
            e.call(MAP_GET_NEXT, &args![map, position, key, value]);
            let count = e.mem.u32(value).wrapping_sub(1);
            e.mem.set_u32(value, count);
            e.call(MAP_SET_AT, &args![map, e.mem.u32(key), count]);
        }
        let scan = position.wrapping_add(12);
        let scan_key = position.wrapping_add(16);
        let scan_value = position.wrapping_add(20);
        let mut again = true;
        while again {
            again = false;
            let first = e.call(MAP_GET_FIRST_POS, &args![map]).u32();
            e.mem.set_u32(scan, first);
            while e.mem.u32(scan) != 0 {
                e.call(MAP_GET_NEXT, &args![map, scan, scan_key, scan_value]);
                if e.mem.u32(scan_value) == 0 {
                    let reference = e.mem.u32(scan_key);
                    e.call(MAP_REMOVE_AT, &args![map, reference]);
                    let reference = e.mem.u32(scan_key);
                    let audio_key =
                        typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
                    e.call(CLEAR_ACOUSTIC_SPACE, &args![audio_key]);
                    again = true;
                    break;
                }
            }
        }
    });
}

// Typed from 0061fa10
/// `NiTMap<TESObjectREFR *,int>` constructor: base map with `hash_size` buckets, then the
/// `NiTMap` vtable.
pub fn map_construct(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    typed_call!(FAMILY, 0x0061_fa70, map_base_construct(e, this, hash_size));
    e.mem.set_u32(this.addr(), REF_MAP_VTABLE);
    this
}

// Typed from 0061fa40
/// `NiTMap<TESObjectREFR *,int>::_scalar_deleting_destructor_` (Xbox PDB): the map's destructor
/// body and, when bit 0 of `flags` is set, the object's free. Answers `this`.
pub fn map_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0061_fae0, map_destructor_body(e, this));
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

// Typed from 0061fa70
/// `NiTMapBase<..TESObjectREFR *,int>` constructor: stores the hash size, zero count, allocates
/// the bucket table and clears it.
pub fn map_base_construct(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    e.mem.set_u32(this.addr(), REF_MAP_BASE_VTABLE);
    e.mem.set_u32(this.addr().wrapping_add(4), hash_size);
    e.mem.set_u32(this.addr().wrapping_add(0xc), 0);
    let bytes = e.mem.u32(this.addr().wrapping_add(4)) << 2;
    let table = e.call(ALLOCATE, &args![bytes]).u32();
    e.mem.set_u32(this.addr().wrapping_add(8), table);
    // The size and the table are both reloaded after the allocation.
    let clear_bytes = e.mem.u32(this.addr().wrapping_add(4)) << 2;
    let table = e.mem.u32(this.addr().wrapping_add(8));
    e.call(FILL, &args![table, 0u32, clear_bytes]);
    this
}

// Typed from 0061fae0
/// `NiTMap<TESObjectREFR *,int>` destructor body: `RemoveAll`, then the base destructor. The
/// exception frame's unwind is not modelled.
pub fn map_destructor_body(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), REF_MAP_VTABLE);
    e.call(MAP_REMOVE_ALL, &args![this]);
    typed_call!(FAMILY, 0x0061_fb40, map_base_destructor_body(e, this));
}

// Typed from 0061fb40
/// `NiTMapBase<..TESObjectREFR *,int>` destructor body: `RemoveAll`, then frees the bucket table.
pub fn map_base_destructor_body(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), REF_MAP_BASE_VTABLE);
    e.call(MAP_REMOVE_ALL, &args![this]);
    e.call(FREE_BLOCK, &args![e.mem.u32(this.addr().wrapping_add(8))]);
}

// Typed from 0061fb70
/// `NiTMapBase<DFALL<NiTMapItem<TESObjectREFR *,int>>,TESObjectREFR *,int>::_scalar_deleting_destructor_`
/// (Xbox PDB): the base destructor body and, when bit 0 of `flags` is set, the object's free.
/// Answers `this`.
pub fn map_base_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0061_fb40, map_base_destructor_body(e, this));
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}
