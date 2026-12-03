//! `hkpWorld`'s listener arrays, constraint-update lock and small accessors (hkpworld):
//! removals from the post-simulation, contact and deletion listener arrays; pushes onto the
//! action, constraint, entity, phantom, island-activation, post-simulation, collision and
//! deletion listener arrays; the multithread configuration's first word; the constraint-update
//! critical section's enter and leave; and the `hkBool` answer stored through a pointer.
//!
//! **Threads.** The original runs these on the main thread and on the Havok threads alike, so the
//! family is [`Threads::Both`](engine_core::typed::Threads::Both). **Floats.** None: every word
//! here is an integer or a pointer.

use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

/// The thread's memory router (`00c85750`) and `hkArrayUtil::_reserveMore` (`00c90940`), which
/// the array pushes reach.
const MEMORY_ROUTER: u32 = 0x00c8_5750;
const ARRAY_GROW: u32 = 0x00c9_0940;
/// `EnterCriticalSection` and `LeaveCriticalSection` import slots.
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

/// Nulls the first entry equal to `listener` in the `hkArray` (data pointer at `data_offset`,
/// size at `data_offset + 4`) of the world; when no entry matches (or the array is empty),
/// the word before the array is written (the original indexes with -1, and so do we).
fn null_listener(e: &mut Engine, this: Ptr, data_offset: u32, listener: u32) {
    let world = this.addr();
    let size = e.mem.i32(world.wrapping_add(data_offset).wrapping_add(4));
    if size > 0 {
        let mut data = e.mem.u32(world.wrapping_add(data_offset));
        for index in 0..size {
            if e.mem.u32(data) == listener {
                let data = e.mem.u32(world.wrapping_add(data_offset));
                e.mem
                    .set_u32(data.wrapping_add((index as u32).wrapping_mul(4)), 0);
                return;
            }
            data = data.wrapping_add(4);
        }
    }
    let data = e.mem.u32(world.wrapping_add(data_offset));
    e.mem.set_u32(data.wrapping_sub(4), 0);
}

/// Makes room for one more 4-byte element: the router's allocator grows the array when it is full.
fn array_make_room(e: &mut Engine, array: u32, element_size: u32) {
    let router = e.call(MEMORY_ROUTER, &args![]).u32();
    let capacity = e.mem.u32(array.wrapping_add(8)) & 0x3fff_ffff;
    if e.mem.u32(array.wrapping_add(4)) == capacity {
        let allocator = e.mem.u32(router.wrapping_add(0x10));
        e.call(ARRAY_GROW, &args![allocator, array, element_size]);
    }
}

/// `array.pushBack(value)` for 4-byte elements.
fn array_push_word(e: &mut Engine, array: u32, value: u32) {
    array_make_room(e, array, 4);
    let data = e.mem.u32(array);
    let size = e.mem.u32(array.wrapping_add(4));
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), value);
    e.mem.set_u32(array.wrapping_add(4), size.wrapping_add(1));
}

/// Enters or leaves the world's constraint-update critical section (+0xb8) when it has one.
fn critical_section_call(e: &mut Engine, this: Ptr, import_slot: u32) {
    let section = Ptr::<()>::new(e.mem.u32(this.addr().wrapping_add(0xb8)));
    if !section.is_null() {
        e.call(import_slot, &args![section]);
    }
}

// Typed from 00c90f30
/// `hkpMultithreadConfig::hkpMultithreadConfig` (Xbox PDB): stores 0x46 in its first word and
/// returns `this`.
pub fn multithread_config_new(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), 0x46);
    this
}

// Typed from 00c911d0
/// `hkpWorld::lockIslandForConstraintUpdate` (Xbox PDB): enters the world's
/// `m_modifyConstraintCriticalSection` (+0xb8) when it exists.
pub fn lock_island_for_constraint_update(e: &mut Engine, this: Ptr, _unused_2: u32) {
    critical_section_call(e, this, ENTER_CRITICAL_SECTION);
}

// Typed from 00c91210
/// `hkpWorld::unlockIslandForConstraintUpdate` (Xbox PDB): leaves the critical section at
/// +0xb8 when it exists.
pub fn unlock_island_for_constraint_update(e: &mut Engine, this: Ptr, _unused_2: u32) {
    critical_section_call(e, this, LEAVE_CRITICAL_SECTION);
}

// Typed from 00c918e0
/// Unnamed. As `00c91700` on the array at +0x164 (`m_worldPostSimulationListeners` in the Xbox
/// PDB layout).
pub fn remove_world_post_simulation_listener(e: &mut Engine, this: Ptr, listener: u32) {
    null_listener(e, this, 0x164, listener);
}

// Typed from 00c91a20
/// Unnamed. As `00c91700` on the array at +0x1a0 (`m_contactListeners` in the Xbox PDB layout).
pub fn remove_contact_listener(e: &mut Engine, this: Ptr, listener: u32) {
    null_listener(e, this, 0x1a0, listener);
}

// Typed from 00c91a70
/// Unnamed. As `00c91700` on the array at +0x14c (`m_worldDeletionListeners` in the Xbox PDB
/// layout).
pub fn remove_world_deletion_listener(e: &mut Engine, this: Ptr, listener: u32) {
    null_listener(e, this, 0x14c, listener);
}

// Typed from 00c937a0
/// Unnamed. One stack word (`RET 4`): `value`. Appends it to the pointer array at +0x11C
/// (data, size +0x120, capacity word +0x124; grown through `00c90940` when full).
pub fn push_action_listener(e: &mut Engine, this: Ptr, value: u32) {
    array_push_word(e, this.addr().wrapping_add(0x11c), value);
}

// Typed from 00c937e0
/// Unnamed (the "ConstrLisPtr" array of the statistics). One stack word: `listener`. Appends it
/// to the pointer array at +0x140.
pub fn push_constraint_listener(e: &mut Engine, this: Ptr, listener: u32) {
    array_push_word(e, this.addr().wrapping_add(0x140), listener);
}

// Typed from 00c93820
/// Unnamed (the "EntLisPtr" array of the statistics). One stack word: `listener`. Appends it to
/// the pointer array at +0x128.
pub fn push_entity_listener(e: &mut Engine, this: Ptr, listener: u32) {
    array_push_word(e, this.addr().wrapping_add(0x128), listener);
}

// Typed from 00c93860
/// Unnamed (the "PhantLisPtr" array of the statistics). One stack word: `listener`. Appends it
/// to the pointer array at +0x134.
pub fn push_phantom_listener(e: &mut Engine, this: Ptr, listener: u32) {
    array_push_word(e, this.addr().wrapping_add(0x134), listener);
}

// Typed from 00c938a0
/// Unnamed (the "IslActLisPtr" array of the statistics). One stack word: `listener`. Appends it
/// to the pointer array at +0x158.
pub fn push_island_activation_listener(e: &mut Engine, this: Ptr, listener: u32) {
    array_push_word(e, this.addr().wrapping_add(0x158), listener);
}

// Typed from 00c93920
/// `hkpWorld::addWorldPostSimulationListener` (Xbox PDB). One stack word: `listener`. Appends it
/// to the pointer array at +0x164.
pub fn add_world_post_simulation_listener(e: &mut Engine, this: Ptr, listener: u32) {
    array_push_word(e, this.addr().wrapping_add(0x164), listener);
}

// Typed from 00c93a20
/// Unnamed (the "CollLisPtr" array of the statistics). One stack word: `listener`. Appends it to
/// the pointer array at +0x1A0.
pub fn push_collision_listener(e: &mut Engine, this: Ptr, listener: u32) {
    array_push_word(e, this.addr().wrapping_add(0x1a0), listener);
}

// Typed from 00c93a60
/// Unnamed (the "WldDelLisPtr" array of the statistics). One stack word: `listener`. Appends it
/// to the pointer array at +0x14C.
pub fn push_world_deletion_listener(e: &mut Engine, this: Ptr, listener: u32) {
    array_push_word(e, this.addr().wrapping_add(0x14c), listener);
}

// Typed from 00c982d0
/// Unnamed. Two further stack words after `out` (`RET 0xC`; `ECX` is not read): stores the byte
/// 1 at `out`. Answers `out`: the exe leaves it in `EAX` at every `RET` (the hkBool result
/// returned through a pointer), and virtual call sites test the flag through `EAX`.
pub fn bool_out(e: &mut Engine, _this: Ptr, out: u32, _unused_3: u32, _unused_4: u32) -> u32 {
    e.mem.set_u8(out, 1);
    out
}
