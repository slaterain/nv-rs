//! `hkpWorld`'s small accessors and no-ops of the Havok SDK: the gravity vector copy,
//! the simulation's current and PSI times, the determinism check, the broad-phase border, the
//! island constraint-update lock and unlock, the listener arrays' removal of one listener, and the
//! memory watch dog.
//!
//! `hkpWorld`'s fields are read at their PC offsets (the Xbox PDB names them): the simulation +8,
//! the memory watch dog +0x50, the constraint-update critical section +0xB8, the broad-phase border
//! +0x1BC, and the listener arrays at +0x11C (action), +0x128 (entity), +0x134 (phantom), +0x140
//! (constraint), +0x158 (island activation). Each listener array is an `hkArray`: data pointer,
//! then size.
//!
//! Floats: the two time getters load a float through the x87 and store it back, one move that only
//! quiets a signalling NaN (`x87_quiet_bits`); there is no arithmetic.

use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, Engine};

/// `hkpWorld` fields this module reads (Xbox PDB names, PC offsets).
const SIMULATION: u32 = 0x08;
const MEMORY_WATCH_DOG: u32 = 0x50;
const MODIFY_CONSTRAINT_CRITICAL_SECTION: u32 = 0xb8;
const BROAD_PHASE_BORDER: u32 = 0x1bc;
/// `m_gravity`, the 16-byte vector the constructor's copy fills.
const GRAVITY: u32 = 0x10;
/// The simulation's `m_currentTime` and `m_currentPsiTime`.
const CURRENT_TIME: u32 = 0x14;
const CURRENT_PSI_TIME: u32 = 0x18;
/// The listener arrays' data offsets.
const ACTION_LISTENERS: u32 = 0x11c;
const ENTITY_LISTENERS: u32 = 0x128;
const PHANTOM_LISTENERS: u32 = 0x134;
const CONSTRAINT_LISTENERS: u32 = 0x140;
const ISLAND_ACTIVATION_LISTENERS: u32 = 0x158;
/// `EnterCriticalSection` and `LeaveCriticalSection` import slots.
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

// Typed from 00c91000
/// Unnamed. Copies the 16-byte vector at `source` to +0x10 (`m_gravity`).
pub fn copy_gravity(e: &mut Engine, this: Ptr, source: Ptr) {
    let mut bytes = [0; 16];
    e.mem.read(source.addr(), &mut bytes);
    e.mem.write(this.addr().wrapping_add(GRAVITY), &bytes);
}

// Typed from 00c91020
/// `hkpWorld::getCurrentTime` (Xbox PDB): the float at +0x14 of the simulation, through the x87.
pub fn current_time(e: &mut Engine, this: Ptr) -> f32 {
    let simulation = e.mem.u32(this.addr().wrapping_add(SIMULATION));
    f32::from_bits(x87_quiet_bits(
        e.mem.u32(simulation.wrapping_add(CURRENT_TIME)),
    ))
}

// Typed from 00c91030
/// `hkpWorld::getCurrentPsiTime` (Xbox PDB): the float at +0x18 of the simulation, through the x87.
pub fn current_psi_time(e: &mut Engine, this: Ptr) -> f32 {
    let simulation = e.mem.u32(this.addr().wrapping_add(SIMULATION));
    f32::from_bits(x87_quiet_bits(
        e.mem.u32(simulation.wrapping_add(CURRENT_PSI_TIME)),
    ))
}

// Typed from 00c910a0
/// Unnamed. Does nothing; takes one stack argument.
pub fn nothing_10a0(_e: &mut Engine, _this: Ptr, _unused: u32) {}

// Typed from 00c910b0
/// `hkpWorld::checkDeterminism` (Xbox PDB): does nothing in this build.
pub fn check_determinism(_e: &mut Engine, _this: Ptr) {}

// Typed from 00c91110
/// Unnamed getter of the world's `m_broadPhaseBorder` (+0x1BC).
pub fn broad_phase_border(e: &mut Engine, this: Ptr) -> Ptr {
    Ptr::new(e.mem.u32(this.addr().wrapping_add(BROAD_PHASE_BORDER)))
}

// Typed from 00c911a0
/// Unnamed. Does nothing.
pub fn nothing_11a0(_e: &mut Engine, _this: Ptr) {}

// Typed from 00c911f0
/// Unnamed twin of `hkpWorld::lockIslandForConstraintUpdate`: enters the critical section at +0xB8
/// when it exists.
pub fn lock_island_constraint_update(e: &mut Engine, this: Ptr, _unused: u32) {
    critical_section_call(e, this, ENTER_CRITICAL_SECTION);
}

// Typed from 00c91230
/// Unnamed twin of `hkpWorld::unlockIslandForConstraintUpdate`: leaves the critical section at
/// +0xB8 when it exists.
pub fn unlock_island_constraint_update(e: &mut Engine, this: Ptr, _unused: u32) {
    critical_section_call(e, this, LEAVE_CRITICAL_SECTION);
}

/// Calls the import at `import_slot` on the world's constraint-update critical section (+0xB8)
/// when it has one.
fn critical_section_call(e: &mut Engine, this: Ptr, import_slot: u32) {
    let section = e
        .mem
        .u32(this.addr().wrapping_add(MODIFY_CONSTRAINT_CRITICAL_SECTION));
    if section != 0 {
        e.call(import_slot, &args![section]);
    }
}

// Typed from 00c91700
/// Unnamed. Nulls the entry equal to `listener` in the array at +0x11C (`m_actionListeners`); see
/// [`null_listener`] for the no-match case.
pub fn null_action_listener(e: &mut Engine, this: Ptr, listener: u32) {
    null_listener(e, this, ACTION_LISTENERS, listener);
}

// Typed from 00c91750
/// Unnamed. As [`null_action_listener`] on the array at +0x140 (`m_constraintListeners`).
pub fn null_constraint_listener(e: &mut Engine, this: Ptr, listener: u32) {
    null_listener(e, this, CONSTRAINT_LISTENERS, listener);
}

// Typed from 00c917a0
/// Unnamed. As [`null_action_listener`] on the array at +0x128 (`m_entityListeners`).
pub fn null_entity_listener(e: &mut Engine, this: Ptr, listener: u32) {
    null_listener(e, this, ENTITY_LISTENERS, listener);
}

// Typed from 00c917f0
/// Unnamed. As [`null_action_listener`] on the array at +0x134 (`m_phantomListeners`).
pub fn null_phantom_listener(e: &mut Engine, this: Ptr, listener: u32) {
    null_listener(e, this, PHANTOM_LISTENERS, listener);
}

// Typed from 00c91840
/// Unnamed. As [`null_action_listener`] on the array at +0x158 (`m_islandActivationListeners`).
pub fn null_island_activation_listener(e: &mut Engine, this: Ptr, listener: u32) {
    null_listener(e, this, ISLAND_ACTIVATION_LISTENERS, listener);
}

/// Nulls the first entry equal to `listener` in the `hkArray` at `data_offset` of the world; with
/// no match (or an empty array) the word before the array's data is cleared instead.
fn null_listener(e: &mut Engine, this: Ptr, data_offset: u32, listener: u32) {
    let world = this.addr();
    let size = e.mem.i32(world.wrapping_add(data_offset + 4));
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

// Typed from 00c93570
/// `hkpWorld::getMemoryWatchDog` (Xbox PDB): `m_memoryWatchDog` (+0x50).
pub fn memory_watch_dog(e: &mut Engine, this: Ptr) -> Ptr {
    Ptr::new(e.mem.u32(this.addr().wrapping_add(MEMORY_WATCH_DOG)))
}
