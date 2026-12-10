//! The door lock family (`NV_TYPED=door_lock`): what a door reference says about getting through
//! it and what an actor brings to the test, from the door lock unit (`00501d20` to
//! `00502670`, Xbox PDB names `DoorLock` and `ActorLockData`).
//!
//! A `DoorLock` is the pathfinder's copy of a door's cell, teleport cell, lock, owner, ownership
//! rank and ownership global; an `ActorLockData` is what an actor brings: its base object, its
//! inventory and whether it is alarmed. The pathing searches build and test them
//! ([`crate::pathing::search_flee`], [`crate::pathing::los`], [`crate::pathing::max_cost`],
//! [`crate::pathing::teleport_door`], [`crate::pathing::info_search`]) by address, which reaches
//! these natives.
//!
//! **Native.** The fields are read in place through the two layouts, and every call the exe makes
//! outside this unit stays a call by address (`e.call`), with the exe's arguments and order; the
//! unit's own functions are `typed_call!`s. The ownership test's `double` compare is kept as the
//! translation has it (an `f32` global value widened and compared with the exe's zero double: a NaN
//! keeps the answer).
//!
//! **Threads.** Both: the main thread tests doors as they are used, and the AI threads' path
//! searches test them while they plan. Integers and logic are exact; the one float comparison is
//! exact too (zero is exactly representable), so nothing depends on the x87's precision.

use engine_core::ptr::Ptr;
use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

pub mod layout;

use layout::{ActorLockData, DoorLock, RefrLock};

/// This family's bit: what each `typed_call!` of it names. Id 55: the next after the highest in
/// use (54, distant_terrain).
pub const FAMILY: FamilyId = FamilyId::new(55);

/// `NV_TYPED=door_lock`. A native conversion proved by its differential tests: on unless
/// `NV_TYPED` says otherwise (`NV_TYPED=off` or `door_lock:off`).
pub static DOOR_LOCK: Family = Family {
    name: "door_lock",
    id: FAMILY,
    past_gate: true,
    threads: Threads::Both,
    stage2: false,
    funcs,
};

/// A reference's parent cell (`008d6f30`).
const PARENT_CELL: u32 = 0x008d_6f30;
/// A reference's door teleport data (`00568e50`) and `DoorTeleportData::GetTeleportCell`
/// (`0043a2b0`).
const TELEPORT_DATA: u32 = 0x0056_8e50;
const GET_TELEPORT_CELL: u32 = 0x0043_a2b0;
/// `TESObjectREFR::GetLock` (`00569160`).
const GET_LOCK: u32 = 0x0056_9160;
/// The `MemoryManager` allocate and free wrappers (`00401000`, `00401030`).
const ALLOCATE: u32 = 0x0040_1000;
const FREE: u32 = 0x0040_1030;
/// Zeroes a `REFR_LOCK` (`00411b00`).
const LOCK_CONSTRUCT: u32 = 0x0041_1b00;
/// `TESObjectREFR::GetOwner`, `GetOwnershipRank` and `GetOwnershipGlobal`
/// (`00567790`, `005679f0`, `00567960`).
const GET_OWNER: u32 = 0x0056_7790;
const GET_OWNERSHIP_RANK: u32 = 0x0056_79f0;
const GET_OWNERSHIP_GLOBAL: u32 = 0x0056_7960;
/// The player pointer.
const PLAYER: u32 = 0x011d_ea3c;
/// `TESObjectCELL::GetOwner` (`00546a40`) and the cell's ownership tests for an actor and a base
/// (`00546ca0`, `00546ee0`).
const CELL_GET_OWNER: u32 = 0x0054_6a40;
const CELL_OWNED_BY_ACTOR: u32 = 0x0054_6ca0;
const CELL_OWNED_BY_BASE: u32 = 0x0054_6ee0;
/// A lock's `cFlags` bit 0 (`005021a0`) and `Actor::IsAlarmed` (`008a61b0`).
const LOCK_FLAG_0: u32 = 0x0050_21a0;
const IS_ALARMED: u32 = 0x008a_61b0;
/// Bit 0 and bit 0x20 of a cell's flag byte at +0x24 (`00425fd0`, `00502180`).
const CELL_FLAG_0: u32 = 0x0042_5fd0;
const CELL_FLAG_20: u32 = 0x0050_2180;
/// The form type byte of a form (`00401170`).
const FORM_TYPE: u32 = 0x0040_1170;
/// `BGSSaveFormBuffer::GetForm` (Xbox PDB name of `007af430`).
const SAVE_FORM_BUFFER_GET_FORM: u32 = 0x007a_f430;
/// `__RTDynamicCast` (`00ec43fb`, cdecl, five words) and the RTTI type descriptors of
/// `TESBoundObject` and `TESActorBase`.
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const TYPE_TES_BOUND_OBJECT: u32 = 0x0118_3108;
const TYPE_TES_ACTOR_BASE: u32 = 0x0118_46e8;
/// `TESActorBaseData::GetFactionRank` (`0047d680`, `RET 8`).
const GET_FACTION_RANK: u32 = 0x0047_d680;
/// The value of a `TESGlobal` (`00526ac0`) and the `double` it is compared with (`01012060`,
/// 0.0).
const GLOBAL_VALUE: u32 = 0x0052_6ac0;
const ZERO: u32 = 0x0101_2060;
/// `InventoryChanges::ContainerHasObjects` (`004cffe0`, six words).
const CONTAINER_HAS_OBJECTS: u32 = 0x004c_ffe0;
/// `REFR_LOCK::GetLockLevel` (`004309e0`, `RET 4`).
const GET_LOCK_LEVEL: u32 = 0x0043_09e0;
/// The form `CanActorUnlockDoorLock` looks for in the inventory when the key is missing
/// (`011ca268`).
const UNLOCK_ITEM: u32 = 0x011c_a268;

/// The door's cell, teleport cell and owner fields, with the lock handled between by `lock`: the
/// parts the constructor and `SetFromDoorRef` share, in their order.
fn read_door(
    e: &mut Engine,
    this: Ptr<DoorLock>,
    door: Ptr,
    lock: impl FnOnce(&mut Engine, Ptr<DoorLock>, Ptr),
) {
    let cell = e.call(PARENT_CELL, &args![door]).u32();
    e.set(this, DoorLock::pDoorCell, cell);
    let teleport = e.call(TELEPORT_DATA, &args![door]).u32();
    let teleport_cell = if teleport != 0 {
        e.call(GET_TELEPORT_CELL, &args![teleport]).u32()
    } else {
        0
    };
    e.set(this, DoorLock::pTeleportDoorCell, teleport_cell);
    let door_lock = e.call(GET_LOCK, &args![door]).ptr::<RefrLock>();
    lock(e, this, door_lock.cast());
    let owner = e.call(GET_OWNER, &args![door]).u32();
    e.set(this, DoorLock::pOwnershipForm, owner);
    let rank = e.call(GET_OWNERSHIP_RANK, &args![door]).i32();
    e.set(this, DoorLock::iOwnershipRank, rank);
    let global = e.call(GET_OWNERSHIP_GLOBAL, &args![door]).u32();
    e.set(this, DoorLock::pOwnershipGlobal, global);
}

/// A new zeroed `REFR_LOCK` (`00401000` then `00411b00`), null when the allocation fails.
fn new_lock(e: &mut Engine) -> Ptr<RefrLock> {
    let memory = e.call(ALLOCATE, &args![0x14u32]).u32();
    if memory == 0 {
        Ptr::new(0)
    } else {
        e.call(LOCK_CONSTRUCT, &args![memory]).ptr()
    }
}

/// Copies the key, the base level and the flags of `source` into the owned lock copy (in that
/// order, through `pLockData` each time).
fn copy_lock(e: &mut Engine, this: Ptr<DoorLock>, source: Ptr<RefrLock>) {
    let key = e.get(source, RefrLock::pKey);
    let copy = e.get(this, DoorLock::pLockData);
    e.set(copy, RefrLock::pKey, key);
    let level = e.get(source, RefrLock::cBaseLevel);
    let copy = e.get(this, DoorLock::pLockData);
    e.set(copy, RefrLock::cBaseLevel, level);
    let flags = e.get(source, RefrLock::cFlags);
    let copy = e.get(this, DoorLock::pLockData);
    e.set(copy, RefrLock::cFlags, flags);
}

/// The ownership-global part of [`fn_005021c0`] and [`fn_00502550`]: false when there is no global
/// or its value equals the `double` at `01012060` (a NaN keeps the answer, as the exe's flag test
/// does).
fn global_refuses(e: &mut Engine, this: Ptr<DoorLock>) -> bool {
    let global = e.get(this, DoorLock::pOwnershipGlobal);
    if global == 0 {
        return true;
    }
    let value = e.call(GLOBAL_VALUE, &args![global]).f32();
    f64::from(value) == e.global::<f64>(ZERO)
}

/// The owner when it is of form type 8 (the faction case), else 0.
fn owner_faction(e: &mut Engine, this: Ptr<DoorLock>) -> u32 {
    let owner = e.get(this, DoorLock::pOwnershipForm);
    if owner != 0 && e.call(FORM_TYPE, &args![owner]).u32() == 8 {
        e.get(this, DoorLock::pOwnershipForm)
    } else {
        0
    }
}

// Typed from 00501d20
/// `DoorLock::DoorLock` (Xbox PDB): fills the lock from a door reference: its parent cell, the
/// teleport cell of its teleport data (null without data), a new copy of its lock's key, base level
/// and flags (null without a lock) and its owner, ownership rank and ownership global. Returns
/// `this`.
pub fn door_lock_door_lock(e: &mut Engine, this: Ptr<DoorLock>, door: Ptr) -> Ptr<DoorLock> {
    read_door(e, this, door, |e, this, door_lock| {
        if door_lock.is_null() {
            e.set(this, DoorLock::pLockData, Ptr::new(0));
        } else {
            let copy = new_lock(e);
            e.set(this, DoorLock::pLockData, copy);
            copy_lock(e, this, door_lock.cast());
        }
    });
    this
}

// Typed from 00501e50
/// `DoorLock::~DoorLock` (Xbox PDB): frees the lock copy (`00401030`) when there is one.
pub fn door_lock_destructor(e: &mut Engine, this: Ptr<DoorLock>) {
    let copy = e.get(this, DoorLock::pLockData);
    if !copy.is_null() {
        e.call(FREE, &args![copy]);
    }
}

// Typed from 00501e80
/// `DoorLock::SetFromDoorRef` (Xbox PDB): as the constructor, but the lock copy is kept: made only
/// when missing and the door has a lock, freed (`00401030`) and cleared when the door has none.
pub fn door_lock_set_from_door_ref(e: &mut Engine, this: Ptr<DoorLock>, door: Ptr) {
    read_door(e, this, door, |e, this, door_lock| {
        if door_lock.is_null() {
            let copy = e.get(this, DoorLock::pLockData);
            if !copy.is_null() {
                e.call(FREE, &args![copy]);
                e.set(this, DoorLock::pLockData, Ptr::new(0));
            }
        } else {
            if e.get(this, DoorLock::pLockData).is_null() {
                let copy = new_lock(e);
                e.set(this, DoorLock::pLockData, copy);
            }
            copy_lock(e, this, door_lock.cast());
        }
    });
}

// Typed from 00501fd0
/// `DoorLock::CanActorIgnoreDoorLock` (Xbox PDB): whether `actor` may go through the door
/// regardless of the lock. False for no actor. True when `allow_unlocked` is set and the door has
/// no lock or a lock without `cFlags` bit 0. For an actor other than the player in an owned cell
/// that `00546ca0` accepts for it, the answer is decided there: true unless the teleport cell is
/// owned and `00546ca0` refuses the actor for it. Otherwise true when, for an actor other than the
/// player, [`fn_005021c0`] accepts it (with true); when vtable slot 0x304 and
/// `Actor::IsAlarmed` both hold; or, for the player, when slot 0x448 holds, the door leads
/// somewhere, has a lock whose base level is not 100, and the teleport cell lacks flag bit 0 or has
/// flag 0x20. The second word is never read.
pub fn door_lock_can_actor_ignore_door_lock(
    e: &mut Engine,
    this: Ptr<DoorLock>,
    actor: u32,
    _unused_1: u32,
    allow_unlocked: bool,
) -> bool {
    if actor == 0 {
        return false;
    }
    let lock = e.get(this, DoorLock::pLockData);
    if lock.is_null() && allow_unlocked {
        return true;
    }
    if !lock.is_null() && !e.call(LOCK_FLAG_0, &args![lock]).bool() && allow_unlocked {
        return true;
    }
    let player = e.global::<u32>(PLAYER);
    if actor != player && e.call(PARENT_CELL, &args![actor]).u32() != 0 {
        let cell = e.call(PARENT_CELL, &args![actor]).u32();
        if e.call(CELL_GET_OWNER, &args![cell]).u32() != 0 {
            let cell = e.call(PARENT_CELL, &args![actor]).u32();
            if e.call(CELL_OWNED_BY_ACTOR, &args![cell, actor]).bool() {
                let teleport_cell = e.get(this, DoorLock::pTeleportDoorCell);
                return teleport_cell == 0
                    || e.call(CELL_GET_OWNER, &args![teleport_cell]).u32() == 0
                    || e.call(CELL_OWNED_BY_ACTOR, &args![teleport_cell, actor])
                        .bool();
            }
        }
    }
    if actor != e.global::<u32>(PLAYER)
        && typed_call!(FAMILY, 0x0050_21c0, fn_005021c0(e, this, actor, true))
    {
        return true;
    }
    if e.vcall(actor, 0x304, &args![]).bool() && e.call(IS_ALARMED, &args![actor]).bool() {
        return true;
    }
    if actor != e.global::<u32>(PLAYER) {
        return false;
    }
    let player = e.global::<u32>(PLAYER);
    if !e.vcall(player, 0x448, &args![]).bool() {
        return false;
    }
    let teleport_cell = e.get(this, DoorLock::pTeleportDoorCell);
    if teleport_cell == 0 {
        return false;
    }
    let lock = e.get(this, DoorLock::pLockData);
    if lock.is_null() || e.get(lock, RefrLock::cBaseLevel) == 0x64 {
        return false;
    }
    let teleport_cell = e.get(this, DoorLock::pTeleportDoorCell);
    if !e.call(CELL_FLAG_0, &args![teleport_cell]).bool() {
        return true;
    }
    let teleport_cell = e.get(this, DoorLock::pTeleportDoorCell);
    e.call(CELL_FLAG_20, &args![teleport_cell]).bool()
}

// Typed from 005021c0
/// Whether the door's owner lets `actor` through. False without an owner or an actor. The actor's
/// base form is vtable slot 0x1A4, or `BGSSaveFormBuffer::GetForm` when that is null; when its form
/// type is 0x2A or 0x2B it is cast to `TESActorBase` (`__RTDynamicCast(form, 0, TESBoundObject,
/// TESActorBase, 0)`). The owner being that form answers true. Otherwise the answer is true unless
/// (the owner is not of form type 8 or `use_faction` is false) and the ownership global is missing
/// or zero, and unless the owner is of type 8, the cast succeeded and the actor's rank in it
/// (`TESActorBaseData::GetFactionRank` on the cast form +0x30, with whether the actor is the
/// player) is below `iOwnershipRank`.
pub fn fn_005021c0(e: &mut Engine, this: Ptr<DoorLock>, actor: u32, use_faction: bool) -> bool {
    if e.get(this, DoorLock::pOwnershipForm) == 0 || actor == 0 {
        return false;
    }
    let mut answer = true;
    let mut base = e.vcall(actor, 0x1a4, &args![]).u32();
    if base == 0 {
        base = e.call(SAVE_FORM_BUFFER_GET_FORM, &args![actor]).u32();
    }
    let mut actor_base = 0;
    let kind = e.call(FORM_TYPE, &args![base]).i32();
    if (0x2a..=0x2b).contains(&kind) {
        actor_base = e
            .call(
                RT_DYNAMIC_CAST,
                &args![base, 0u32, TYPE_TES_BOUND_OBJECT, TYPE_TES_ACTOR_BASE, 0u32],
            )
            .u32();
    }
    if e.get(this, DoorLock::pOwnershipForm) == base {
        return answer;
    }
    let faction = owner_faction(e, this);
    if (faction == 0 || !use_faction) && global_refuses(e, this) {
        answer = false;
    }
    if faction != 0 && actor_base != 0 {
        let is_player = actor == e.global::<u32>(PLAYER);
        let rank = e
            .call(
                GET_FACTION_RANK,
                &args![actor_base + 0x30, faction, is_player as u32],
            )
            .i32();
        if rank < e.get(this, DoorLock::iOwnershipRank) {
            answer = false;
        }
    }
    answer
}

// Typed from 00502310
/// Whether the actor described by `data` may go through regardless of the lock. False without
/// data. True when the door has no lock, or (with `allow_keyless`) its lock has no key. When the
/// door's cell is owned by the actor's base (`00546ee0`), true unless the teleport cell is owned
/// and `00546ee0` refuses the base for it. Otherwise true when [`fn_00502550`] accepts (with
/// true), or the base is of form type 0x2A, its class (`00502430`) is a guard (`005f6e60`) and
/// `bIsAlarmed` is set.
pub fn fn_00502310(
    e: &mut Engine,
    this: Ptr<DoorLock>,
    data: Ptr<ActorLockData>,
    allow_keyless: bool,
) -> bool {
    if data.is_null() {
        return false;
    }
    let lock = e.get(this, DoorLock::pLockData);
    if lock.is_null() {
        return true;
    }
    if e.get(lock, RefrLock::pKey) == 0 && allow_keyless {
        return true;
    }
    let door_cell = e.get(this, DoorLock::pDoorCell);
    if door_cell != 0 {
        let base = e.get(data, ActorLockData::pActorBase);
        if e.call(CELL_OWNED_BY_BASE, &args![door_cell, base]).bool() {
            let teleport_cell = e.get(this, DoorLock::pTeleportDoorCell);
            return teleport_cell == 0
                || e.call(CELL_GET_OWNER, &args![teleport_cell]).u32() == 0
                || {
                    let base = e.get(data, ActorLockData::pActorBase);
                    e.call(CELL_OWNED_BY_BASE, &args![teleport_cell, base])
                        .bool()
                };
        }
    }
    if typed_call!(FAMILY, 0x0050_2550, fn_00502550(e, this, data, true)) {
        return true;
    }
    let base = e.get(data, ActorLockData::pActorBase);
    if base == 0 || e.call(FORM_TYPE, &args![base]).u32() != 0x2a {
        return false;
    }
    let base = e.get(data, ActorLockData::pActorBase);
    let class = if base != 0 {
        e.call(0x0050_2430, &args![base]).u32()
    } else {
        0
    };
    class != 0
        && e.call(0x005f_6e60, &args![class]).bool()
        && e.get(data, ActorLockData::bIsAlarmed) != 0
}

// Typed from 00502450
/// `DoorLock::CanActorUnlockDoorLock` (Xbox PDB): clears `*used_item`; false without data. True
/// when [`fn_00502310`] lets the actor through (keyless not allowed) or the lock lacks `cFlags`
/// bit 0. True when the lock has a key, the actor an inventory and the inventory holds the key
/// (`InventoryChanges::ContainerHasObjects` with the key, 0, 1, the address of a stack word
/// starting 0, 0, 0). Otherwise, when the lock level (`REFR_LOCK::GetLockLevel` with
/// `level_argument`) is not 5 and the inventory holds the form at `011ca268` (same call), true
/// with `*used_item` set to 1.
pub fn door_lock_can_actor_unlock_door_lock(
    e: &mut Engine,
    this: Ptr<DoorLock>,
    data: Ptr<ActorLockData>,
    level_argument: u32,
    used_item: Ptr,
) -> bool {
    e.mem.set_u8(used_item.addr(), 0);
    if data.is_null() {
        return false;
    }
    if typed_call!(FAMILY, 0x0050_2310, fn_00502310(e, this, data, false)) {
        return true;
    }
    let lock = e.get(this, DoorLock::pLockData);
    if !e.call(LOCK_FLAG_0, &args![lock]).bool() {
        return true;
    }
    e.with_stack(4, |e, count| {
        let lock = e.get(this, DoorLock::pLockData);
        let key = e.get(lock, RefrLock::pKey);
        if key != 0 && e.get(data, ActorLockData::pInventory) != 0 {
            let inventory = e.get(data, ActorLockData::pInventory);
            if e.call(
                CONTAINER_HAS_OBJECTS,
                &args![inventory, key, 0u32, 1u32, count.addr(), 0u32, 0u32],
            )
            .bool()
            {
                return true;
            }
        }
        let lock = e.get(this, DoorLock::pLockData);
        if e.call(GET_LOCK_LEVEL, &args![lock, level_argument]).i32() == 5
            || e.get(data, ActorLockData::pInventory) == 0
        {
            return false;
        }
        let item = e.global::<u32>(UNLOCK_ITEM);
        let inventory = e.get(data, ActorLockData::pInventory);
        if e.call(
            CONTAINER_HAS_OBJECTS,
            &args![inventory, item, 0u32, 1u32, count.addr(), 0u32, 0u32],
        )
        .bool()
        {
            e.mem.set_u8(used_item.addr(), 1);
            return true;
        }
        false
    })
}

// Typed from 00502550
/// The owner check of [`fn_00502310`], on an `ActorLockData`: false without an owner or data;
/// true when the owner is the actor's base. Otherwise true unless (the owner is not of form type 8
/// or `use_faction` is false) and the ownership global is missing or zero, and unless the owner is
/// of type 8, the data has a base and the base's rank in it (`TESActorBaseData::GetFactionRank` on
/// base +0x30, with 0) is below `iOwnershipRank`.
pub fn fn_00502550(
    e: &mut Engine,
    this: Ptr<DoorLock>,
    data: Ptr<ActorLockData>,
    use_faction: bool,
) -> bool {
    if e.get(this, DoorLock::pOwnershipForm) == 0 || data.is_null() {
        return false;
    }
    let mut answer = true;
    if e.get(this, DoorLock::pOwnershipForm) == e.get(data, ActorLockData::pActorBase) {
        return answer;
    }
    let faction = owner_faction(e, this);
    if (faction == 0 || !use_faction) && global_refuses(e, this) {
        answer = false;
    }
    let base = e.get(data, ActorLockData::pActorBase);
    if faction != 0 && base != 0 {
        let rank = e
            .call(GET_FACTION_RANK, &args![base + 0x30, faction, 0u32])
            .i32();
        if rank < e.get(this, DoorLock::iOwnershipRank) {
            answer = false;
        }
    }
    answer
}

// Typed from 00502630
/// `ActorLockData`'s assignment: copies the base, the inventory and the alarmed byte from
/// `source`; returns `this`.
pub fn fn_00502630(
    e: &mut Engine,
    this: Ptr<ActorLockData>,
    source: Ptr<ActorLockData>,
) -> Ptr<ActorLockData> {
    let base = e.get(source, ActorLockData::pActorBase);
    e.set(this, ActorLockData::pActorBase, base);
    let inventory = e.get(source, ActorLockData::pInventory);
    e.set(this, ActorLockData::pInventory, inventory);
    let alarmed = e.get(source, ActorLockData::bIsAlarmed);
    e.set(this, ActorLockData::bIsAlarmed, alarmed);
    this
}

// Typed from 00502670
/// `ActorLockData::ActorLockData` (Xbox PDB): from an actor, its base object (`004181e0`), the
/// container changes of its extra data list (`005d43c0`, then `ExtraDataList::GetContainerChanges`
/// at `00418520`) and `Actor::IsAlarmed`. Returns `this`.
pub fn actor_lock_data_actor_lock_data(
    e: &mut Engine,
    this: Ptr<ActorLockData>,
    actor: u32,
) -> Ptr<ActorLockData> {
    let base = e.call(0x0041_81e0, &args![actor]).u32();
    e.set(this, ActorLockData::pActorBase, base);
    let extra = e.call(0x005d_43c0, &args![actor]).u32();
    let inventory = e.call(0x0041_8520, &args![extra]).u32();
    e.set(this, ActorLockData::pInventory, inventory);
    let alarmed = e.call(IS_ALARMED, &args![actor]).u8();
    e.set(this, ActorLockData::bIsAlarmed, alarmed);
    this
}

/// The family's functions, by exe address.
#[rustfmt::skip]
fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0050_1d20, door_lock_door_lock(Ptr<DoorLock>, Ptr) -> Ptr<DoorLock>),
        entry!(0x0050_1e50, door_lock_destructor(Ptr<DoorLock>)),
        entry!(0x0050_1e80, door_lock_set_from_door_ref(Ptr<DoorLock>, Ptr)),
        entry!(0x0050_1fd0, door_lock_can_actor_ignore_door_lock(Ptr<DoorLock>, u32, u32, bool) -> bool),
        entry!(0x0050_21c0, fn_005021c0(Ptr<DoorLock>, u32, bool) -> bool),
        entry!(0x0050_2310, fn_00502310(Ptr<DoorLock>, Ptr<ActorLockData>, bool) -> bool),
        entry!(0x0050_2450, door_lock_can_actor_unlock_door_lock(Ptr<DoorLock>, Ptr<ActorLockData>, u32, Ptr) -> bool),
        entry!(0x0050_2550, fn_00502550(Ptr<DoorLock>, Ptr<ActorLockData>, bool) -> bool),
        entry!(0x0050_2630, fn_00502630(Ptr<ActorLockData>, Ptr<ActorLockData>) -> Ptr<ActorLockData>),
        entry!(0x0050_2670, actor_lock_data_actor_lock_data(Ptr<ActorLockData>, u32) -> Ptr<ActorLockData>),
    ]
}
