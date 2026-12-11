//! `BSAudio/run_00ae91f0` (Xbox PDB source unit), subsystem `BSAudio`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.
//!
//! A run of unoptimised helpers next to `BSGameSound`: a hash map's
//! remove-all, a smart-pointer release, and `BSGameSound`'s constructor and
//! destructor bodies.

use engine_core::prelude::*;
use engine_core::types::{NiRefObject, NiTPointerList, NiTPointerMap};

/// `InterlockedDecrement` (KERNEL32 import slot).
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// `BSGameSound`'s vtable.
const BS_GAME_SOUND_VTABLE: u32 = 0x010a_3964;
/// `BSGameSound`'s field reset (`00ae95e0`, `units/bsaudio/bsgamesound.rs`).
const BS_GAME_SOUND_RESET: u32 = 0x00ae_95e0;
/// The removal of every item of the `QueuedMessages` list (`00ae8370`,
/// `this` = the list).
const QUEUED_MESSAGES_REMOVE_ALL: u32 = 0x00ae_8370;
/// `BSGameSound::QueuedMessages` (Xbox PDB): an `NiTPointerList` at +0x18C.
const QUEUED_MESSAGES: u32 = 0x18c;

// Typed from 00ae91f0
/// A hash map's remove-all (the `NiTMapBase` shape, shared by many map
/// types): for every bucket, unlinks its items one by one (each item's
/// first word is the next item) and hands each to the map's virtual slots
/// +0x10 and then +0x18 (in the Xbox PDB's `NiTMapBase` order the value
/// clear and the item free; not confirmed here); then the item count is 0.
pub fn fn_00ae91f0(e: &mut Engine, this: Ptr<NiTPointerMap>) {
    let mut bucket = 0u32;
    while bucket < e.get(this, NiTPointerMap::m_uiHashSize) {
        loop {
            let slot = e
                .get(this, NiTPointerMap::m_ppkHashTable)
                .wrapping_add(bucket.wrapping_mul(4));
            let item = e.mem.u32(slot);
            if item == 0 {
                break;
            }
            let next = e.mem.u32(item);
            let slot = e
                .get(this, NiTPointerMap::m_ppkHashTable)
                .wrapping_add(bucket.wrapping_mul(4));
            e.mem.set_u32(slot, next);
            e.vcall(this.addr(), 0x10, &args![item]);
            e.vcall(this.addr(), 0x18, &args![item]);
        }
        bucket = bucket.wrapping_add(1);
    }
    e.set(this, NiTPointerMap::m_uiCount, 0);
}

// Typed from 00ae9290
/// A smart pointer's release (`NiPointer`-style, `this` = the pointer
/// slot): when it holds an object, decrements the object's reference count
/// (`InterlockedDecrement` on +4) and, at zero, calls the object's virtual
/// slot +4 (its deleting method, no arguments). The slot is not cleared.
pub fn fn_00ae9290(e: &mut Engine, this: Ptr) {
    if e.mem.u32(this.addr()) != 0 {
        let object = Ptr::<NiRefObject>::new(e.mem.u32(this.addr()));
        let count = object.byte_add(NiRefObject::m_uiRefCount.off);
        let left = e.call(INTERLOCKED_DECREMENT, &args![count]).u32();
        if left == 0 {
            e.vcall(object.addr(), 0x4, &[]);
        }
    }
}

// Typed from 00ae9360
/// `BSGameSound`'s constructor body: sets the vtable (`010a3964`), empties
/// the `QueuedMessages` list (count, head, tail), resets the fields
/// (`00ae95e0`) and returns `this`.
// Translation incomplete: 00ae9360 - SEH exception frame (FS:[0]) for the member list's unwinding is not modelled.
pub fn fn_00ae9360(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), BS_GAME_SOUND_VTABLE);
    let list = Ptr::<NiTPointerList>::new(this.addr().wrapping_add(QUEUED_MESSAGES));
    e.set(list, NiTPointerList::m_uiCount, 0);
    e.set(list, NiTPointerList::m_pkHead, 0);
    e.set(list, NiTPointerList::m_pkTail, 0);
    e.call(BS_GAME_SOUND_RESET, &args![this]);
    this
}

// Typed from 00ae93f0
/// `BSGameSound`'s destructor body: sets the vtable (`010a3964`) and
/// removes every queued message (`00ae8370` on the list at +0x18C).
// Translation incomplete: 00ae93f0 - SEH exception frame (FS:[0]) for the member list's unwinding is not modelled.
pub fn fn_00ae93f0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), BS_GAME_SOUND_VTABLE);
    let list = this.addr().wrapping_add(QUEUED_MESSAGES);
    e.call(QUEUED_MESSAGES_REMOVE_ALL, &args![list]);
}

// Translation incomplete: 00ae92d0 - SEH exception frame (FS:[0], with its /GS cookie word) for the member list's unwinding is not modelled.
// Typed from 00ae92d0
/// Unnamed in the engine map (no code references it): a `BSGameSound` constructor
/// (`thiscall`, one stack word it does not read, `RET 4`) with the body of `00ae9360`: sets
/// the vtable (`010a3964`), empties the `QueuedMessages` list (count, head, tail), resets
/// the fields (`00ae95e0`) and returns `this`.
pub fn fn_00ae92d0(e: &mut Engine, this: Ptr, _unused_1: u32) -> Ptr {
    e.mem.set_u32(this.addr(), BS_GAME_SOUND_VTABLE);
    let list = Ptr::<NiTPointerList>::new(this.addr().wrapping_add(QUEUED_MESSAGES));
    e.set(list, NiTPointerList::m_uiCount, 0);
    e.set(list, NiTPointerList::m_pkHead, 0);
    e.set(list, NiTPointerList::m_pkTail, 0);
    e.call(BS_GAME_SOUND_RESET, &args![this]);
    this
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ae_92d0, fn_00ae92d0(Ptr, u32)-> Ptr),
        entry!(0x00ae_91f0, fn_00ae91f0(Ptr<NiTPointerMap>)),
        entry!(0x00ae_9290, fn_00ae9290(Ptr)),
        entry!(0x00ae_9360, fn_00ae9360(Ptr)-> Ptr),
        entry!(0x00ae_93f0, fn_00ae93f0(Ptr)),
    ]
}
