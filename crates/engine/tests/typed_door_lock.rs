//! The differential test of every typed function of the door lock family
//! (`engine_typed::door_lock`) against its translation.
//!
//! The world is the translated unit's own test world: an actor whose parent cell sits at
//! +0x40, alarmed byte at +0x50, vtable slot answers at +0x54 (slot 0x304) and +0x58 (slot
//! 0x448), base at +0x5c; a cell whose owner is at +0x10, ownership answer at +0x14 and flags at
//! +0x24; a form whose type is at +4; a lock whose level, key and flags are 0, 4 and 8; and a
//! `TESGlobal` whose value is its first `f32`.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::door_lock::{
    self,
    layout::{ActorLockData, DoorLock},
};

/// The callees of the family, by the addresses the translation uses.
const PARENT_CELL: u32 = 0x008d_6f30;
const TELEPORT_DATA: u32 = 0x0056_8e50;
const GET_TELEPORT_CELL: u32 = 0x0043_a2b0;
const GET_LOCK: u32 = 0x0056_9160;
const ALLOCATE: u32 = 0x0040_1000;
const FREE: u32 = 0x0040_1030;
const LOCK_CONSTRUCT: u32 = 0x0041_1b00;
const GET_OWNER: u32 = 0x0056_7790;
const GET_OWNERSHIP_RANK: u32 = 0x0056_79f0;
const GET_OWNERSHIP_GLOBAL: u32 = 0x0056_7960;
const PLAYER: u32 = 0x011d_ea3c;
const CELL_GET_OWNER: u32 = 0x0054_6a40;
const CELL_OWNED_BY_ACTOR: u32 = 0x0054_6ca0;
const CELL_OWNED_BY_BASE: u32 = 0x0054_6ee0;
const LOCK_FLAG_0: u32 = 0x0050_21a0;
const IS_ALARMED: u32 = 0x008a_61b0;
const CELL_FLAG_0: u32 = 0x0042_5fd0;
const CELL_FLAG_20: u32 = 0x0050_2180;
const FORM_TYPE: u32 = 0x0040_1170;
const SAVE_FORM_BUFFER_GET_FORM: u32 = 0x007a_f430;
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const GET_FACTION_RANK: u32 = 0x0047_d680;
const GLOBAL_VALUE: u32 = 0x0052_6ac0;
const ZERO: u32 = 0x0101_2060;
const CONTAINER_HAS_OBJECTS: u32 = 0x004c_ffe0;
const GET_LOCK_LEVEL: u32 = 0x0043_09e0;
const UNLOCK_ITEM: u32 = 0x011c_a268;

const VTABLE: u32 = 0x0600_0000;
const SLOT_1A4: u32 = 0x7000_0000;
const SLOT_304: u32 = 0x7000_0004;
const SLOT_448: u32 = 0x7000_0008;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn st0(value: f64) -> Ret {
    Ret {
        st0: value,
        ..Ret::default()
    }
}

fn nothing(_e: &mut Engine, _a: &[u32]) -> Ret {
    Ret::default()
}

/// A block of `size` junk bytes.
fn junk(e: &mut Engine, size: u32) -> u32 {
    let at = e.mem.alloc(size);
    for i in 0..size {
        e.mem.set_u8(at + i, 0x6b);
    }
    at
}

/// The doubles of the world, reading the fields the exe's own helpers read.
fn world(e: &mut Engine) {
    e.register(PARENT_CELL, |e, a| ret(e.mem.u32(a[0] + 0x40)));
    e.register(CELL_GET_OWNER, |e, a| ret(e.mem.u32(a[0] + 0x10)));
    e.register(
        CELL_OWNED_BY_ACTOR,
        |e, a| ret(e.mem.u8(a[0] + 0x14) as u32),
    );
    e.register(CELL_OWNED_BY_BASE, |e, a| ret(e.mem.u8(a[0] + 0x14) as u32));
    e.register(LOCK_FLAG_0, |e, a| ret((e.mem.u8(a[0] + 8) & 1) as u32));
    e.register(IS_ALARMED, |e, a| ret(e.mem.u8(a[0] + 0x50) as u32));
    e.register(SLOT_304, |e, a| ret(e.mem.u8(a[0] + 0x54) as u32));
    e.register(SLOT_448, |e, a| ret(e.mem.u8(a[0] + 0x58) as u32));
    e.register(SLOT_1A4, |e, a| ret(e.mem.u32(a[0] + 0x5c)));
    e.register(CELL_FLAG_0, |e, a| ret((e.mem.u8(a[0] + 0x24) & 1) as u32));
    e.register(CELL_FLAG_20, |e, a| {
        ret((e.mem.u8(a[0] + 0x24) & 0x20) as u32)
    });
    e.register(FORM_TYPE, |e, a| ret(e.mem.u8(a[0] + 4) as u32));
    e.register(GLOBAL_VALUE, |e, a| st0(f64::from(e.mem.f32(a[0]))));
    e.register(SAVE_FORM_BUFFER_GET_FORM, |e, a| {
        ret(e.mem.u32(a[0] + 0x20))
    });
    e.register(RT_DYNAMIC_CAST, |e, a| ret(e.mem.u32(a[0] + 0x18)));
    e.register(GET_FACTION_RANK, |e, a| ret(e.mem.u32(a[1] + 0x10)));
    let mut slots = vec![0u32; 0x44c / 4];
    slots[0x1a4 / 4] = SLOT_1A4;
    slots[0x304 / 4] = SLOT_304;
    slots[0x448 / 4] = SLOT_448;
    e.put_vtable(VTABLE, &slots);
    e.map(PLAYER, 4);
    e.map(ZERO, 8);
    e.set_global(ZERO, 0.0f64);
    e.map(UNLOCK_ITEM, 4);
}

fn object(e: &mut Engine) -> u32 {
    let o = e.mem.alloc(0x60);
    e.mem.set_u32(o, VTABLE);
    o
}

fn lock(e: &mut Engine, level: u8, key: u32, flags: u8) -> u32 {
    let l = e.mem.alloc(0x14);
    e.mem.set_u8(l, level);
    e.mem.set_u32(l + 4, key);
    e.mem.set_u8(l + 8, flags);
    l
}

fn data(e: &mut Engine, base: u32, inventory: u32, alarmed: u8) -> u32 {
    let d = e.mem.alloc(0xc);
    e.mem.set_u32(d, base);
    e.mem.set_u32(d + 4, inventory);
    e.mem.set_u8(d + 8, alarmed);
    d
}

/// The doubles a door's constructor needs: a parent cell, a teleport cell, the door's lock and
/// its owner fields. `door` says which parts exist (bit 0 the teleport data, bit 1 the lock).
fn door_doubles(e: &mut Engine, door: u32, source: u32) {
    e.register(PARENT_CELL, |_, _| ret(0x0c00));
    e.register_double(TELEPORT_DATA, move |_, _| {
        ret(if door & 1 != 0 { 0x0d00 } else { 0 })
    });
    e.register(GET_TELEPORT_CELL, |_, a| ret(a[0] + 1));
    e.register_double(GET_LOCK, move |_, _| {
        ret(if door & 2 != 0 { source } else { 0 })
    });
    e.register(ALLOCATE, |e, a| ret(e.mem.alloc(a[0])));
    e.register(LOCK_CONSTRUCT, |_, a| ret(a[0]));
    e.register(GET_OWNER, |_, _| ret(0x0e00));
    e.register(GET_OWNERSHIP_RANK, |_, _| ret(u32::MAX));
    e.register(GET_OWNERSHIP_GLOBAL, |_, _| ret(0x0f00));
}

#[test]
fn door_lock_constructor_and_destructor() {
    Diff::new(entry!(
        0x0050_1d20,
        door_lock::door_lock_door_lock(Ptr<DoorLock>, Ptr<_>) -> Ptr<DoorLock>
    ))
    .family(&door_lock::DOOR_LOCK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        world(e);
        let source = lock(e, 50, 0x777, 5);
        door_doubles(e, case.word(0), source);
        let fails = case.word(0) & 4 != 0;
        e.register_double(ALLOCATE, move |e, a| {
            ret(if fails { 0 } else { e.mem.alloc(a[0]) })
        });
        vec![junk(e, 0x18), 0x0500_0000]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0050_1e50,
        door_lock::door_lock_destructor(Ptr<DoorLock>)
    ))
    .family(&door_lock::DOOR_LOCK)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let this = junk(e, 0x18);
        e.mem
            .set_u32(this + 8, if case.word(0) != 0 { 0x1234 } else { 0 });
        e.register(FREE, nothing);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn door_lock_set_from_door_ref() {
    Diff::new(entry!(
        0x0050_1e80,
        door_lock::door_lock_set_from_door_ref(Ptr<DoorLock>, Ptr<_>)
    ))
    .family(&door_lock::DOOR_LOCK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Flag])
    .setup(|e, case| {
        world(e);
        let source = lock(e, 75, 0x888, 1);
        door_doubles(e, case.word(0), source);
        let fails = case.word(0) & 4 != 0;
        e.register_double(ALLOCATE, move |e, a| {
            ret(if fails { 0 } else { e.mem.alloc(a[0]) })
        });
        e.register(FREE, nothing);
        let this = junk(e, 0x18);
        e.mem.set_u32(this + 8, 0);
        if case.word(1) != 0 {
            let existing = lock(e, 0, 0, 0);
            e.mem.set_u32(this + 8, existing);
        }
        vec![this, 0x0500_0000]
    })
    .run()
    .assert_same();
}

/// A door lock object, the actor (or the player) and a lock.
fn ignore_world(e: &mut Engine, actor_kind: u32, lock_kind: u32) -> (u32, u32, u32) {
    world(e);
    let actor = object(e);
    let player = object(e);
    e.set_global(PLAYER, player);
    let actor = match actor_kind {
        0 => 0,
        2 => player,
        _ => actor,
    };
    let this = e.mem.alloc(0x18);
    if lock_kind != 0 {
        let l = lock(
            e,
            if lock_kind == 2 { 50 } else { 0 },
            0,
            if lock_kind == 2 { 1 } else { 0 },
        );
        e.mem.set_u32(this + 8, l);
    }
    (this, actor, player)
}

#[test]
fn door_lock_ignore_early_answers() {
    Diff::new(entry!(
        0x0050_1fd0,
        door_lock::door_lock_can_actor_ignore_door_lock(Ptr<DoorLock>, u32, u32, bool) -> bool
    ))
    .family(&door_lock::DOOR_LOCK)
    .translation_calls_plainly(&[0x0050_21c0])
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, case| {
        let (this, actor, _) = ignore_world(e, case.word(0), case.word(1));
        vec![this, actor, 0xdead, case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn door_lock_ignore_owned_cell() {
    Diff::new(entry!(
        0x0050_1fd0,
        door_lock::door_lock_can_actor_ignore_door_lock(Ptr<DoorLock>, u32, u32, bool) -> bool
    ))
    .family(&door_lock::DOOR_LOCK)
    .translation_calls_plainly(&[0x0050_21c0])
    .inputs(&[
        Input::Of(&[0, 1]), // the actor's cell has an owner
        Input::Of(&[0, 1]), // it accepts the actor
        Input::Of(&[0, 1]), // a teleport cell
        Input::Of(&[0, 1]), // it has an owner
        Input::Of(&[0, 1]), // it accepts the actor
    ])
    .setup(|e, case| {
        let (this, actor, player) = ignore_world(e, 1, 2);
        e.set_global(PLAYER, player);
        let cell = object(e);
        e.mem.set_u32(actor + 0x40, cell);
        e.mem
            .set_u32(cell + 0x10, if case.word(0) != 0 { 0x0abc } else { 0 });
        e.mem.set_u8(cell + 0x14, case.word(1) as u8);
        let teleport = object(e);
        e.mem
            .set_u32(teleport + 0x10, if case.word(3) != 0 { 0x0abc } else { 0 });
        e.mem.set_u8(teleport + 0x14, case.word(4) as u8);
        e.mem
            .set_u32(this + 4, if case.word(2) != 0 { teleport } else { 0 });
        // The rest stays out of the way: the actor's faction check and slots answer nothing.
        vec![this, actor, 0xdead, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn door_lock_ignore_alarm_and_player() {
    Diff::new(entry!(
        0x0050_1fd0,
        door_lock::door_lock_can_actor_ignore_door_lock(Ptr<DoorLock>, u32, u32, bool) -> bool
    ))
    .family(&door_lock::DOOR_LOCK)
    .translation_calls_plainly(&[0x0050_21c0])
    .inputs(&[
        Input::Of(&[0, 1, 2]),    // slot 0x304
        Input::Of(&[0, 1]),       // alarmed
        Input::Of(&[0, 1]),       // slot 0x448
        Input::Of(&[0, 1]),       // a teleport cell
        Input::Of(&[0, 1, 2]),    // no lock, level 99, level 100
        Input::Of(&[0, 1, 0x21]), // the teleport cell's flags
    ])
    .setup(|e, case| {
        let (this, actor, player) = ignore_world(e, 2, 2);
        e.mem.set_u8(player + 0x54, case.word(0) as u8);
        e.mem.set_u8(player + 0x50, case.word(1) as u8);
        e.mem.set_u8(player + 0x58, case.word(2) as u8);
        let teleport = object(e);
        e.mem.set_u8(teleport + 0x24, case.word(5) as u8);
        e.mem
            .set_u32(this + 4, if case.word(3) != 0 { teleport } else { 0 });
        match case.word(4) {
            0 => e.mem.set_u32(this + 8, 0),
            1 => {
                let l = lock(e, 99, 0, 1);
                e.mem.set_u32(this + 8, l);
            }
            _ => {
                let l = lock(e, 100, 0, 1);
                e.mem.set_u32(this + 8, l);
            }
        }
        vec![this, actor, 0xdead, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn door_lock_owner_check_for_an_actor() {
    Diff::new(entry!(
        0x0050_21c0,
        door_lock::fn_005021c0(Ptr<DoorLock>, u32, bool) -> bool
    ))
    .family(&door_lock::DOOR_LOCK)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]), // no owner, ordinary, faction, the base's own
        Input::Of(&[0, 1]),       // the base from the slot, or from the save buffer
        Input::Of(&[0, 1, 2]),    // no base, type 0x2a (cast), type 0x2c (no cast)
        Input::Of(&[0, 1]),       // the cast finds the actor base
        Input::Of(&[0, 1, 2]),    // no global, a zero global, a nonzero one
        Input::Flag,              // use_faction
        Input::Of(&[0, 1, 2]),    // the rank below the owner's, above it, or equal
    ])
    .setup(|e, case| {
        world(e);
        let actor = object(e);
        let player = object(e);
        e.set_global(PLAYER, player);
        let this = e.mem.alloc(0x18);
        let base = object(e);
        e.mem
            .set_u8(base + 4, [0, 0x2a, 0x2c][case.word(2) as usize]);
        e.mem
            .set_u32(base + 0x18, if case.word(3) != 0 { 0x0300_0000 } else { 0 });
        if case.word(1) != 0 {
            e.mem.set_u32(actor + 0x5c, 0);
            e.mem.set_u32(actor + 0x20, base);
        } else {
            e.mem.set_u32(actor + 0x5c, base);
        }
        let owner = match case.word(0) {
            0 => 0,
            1 => object(e),
            2 => {
                let owner = object(e);
                e.mem.set_u8(owner + 4, 8);
                owner
            }
            _ => base,
        };
        if owner != 0 {
            e.mem
                .set_u32(owner + 0x10, [1, 5, 3][case.word(6) as usize]);
        }
        e.mem.set_u32(this + 0xc, owner);
        e.mem.set_i32(this + 0x10, 3);
        let global = match case.word(4) {
            0 => 0,
            1 => {
                let g = e.mem.alloc(4);
                e.mem.set_f32(g, 0.0);
                g
            }
            _ => {
                let g = e.mem.alloc(4);
                e.mem.set_f32(g, 1.0);
                g
            }
        };
        e.mem.set_u32(this + 0x14, global);
        vec![this, actor, case.word(5)]
    })
    .run()
    .assert_same();
}

#[test]
fn door_lock_may_pass_and_unlock() {
    Diff::new(entry!(
        0x0050_2310,
        door_lock::fn_00502310(Ptr<DoorLock>, Ptr<ActorLockData>, bool) -> bool
    ))
    .family(&door_lock::DOOR_LOCK)
    .translation_calls_plainly(&[0x0050_2550])
    .inputs(&[
        Input::Of(&[0, 1]), // data
        Input::Of(&[0, 1]), // lock
        Input::Of(&[0, 1]), // key
        Input::Flag,        // allow_keyless
        Input::Of(&[0, 1]), // the door's cell
        Input::Of(&[0, 1]), // owned by the base
        Input::Of(&[0, 1]), // a teleport cell
        Input::Of(&[0, 1]), // teleport cell owner
        Input::Of(&[0, 1]), // teleport cell accepts the base
    ])
    .setup(|e, case| {
        world(e);
        let this = e.mem.alloc(0x18);
        if case.word(1) != 0 {
            let l = lock(e, 0, if case.word(2) != 0 { 0x777 } else { 0 }, 1);
            e.mem.set_u32(this + 8, l);
        }
        let base = object(e);
        if case.word(0) != 0 {
            let cell = object(e);
            e.mem.set_u8(cell + 0x14, case.word(5) as u8);
            e.mem
                .set_u32(this, if case.word(4) != 0 { cell } else { 0 });
            let teleport = object(e);
            e.mem
                .set_u32(teleport + 0x10, if case.word(7) != 0 { 0x0abc } else { 0 });
            e.mem.set_u8(teleport + 0x14, case.word(8) as u8);
            e.mem
                .set_u32(this + 4, if case.word(6) != 0 { teleport } else { 0 });
        }
        let d = data(e, base, 0, 0);
        let d = if case.word(0) != 0 { d } else { 0 };
        vec![this, d, case.word(3)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0050_2450,
        door_lock::door_lock_can_actor_unlock_door_lock(
            Ptr<DoorLock>,
            Ptr<ActorLockData>,
            u32,
            Ptr,
        ) -> bool
    ))
    .family(&door_lock::DOOR_LOCK)
    .translation_calls_plainly(&[0x0050_2310, 0x0050_2550])
    .inputs(&[
        Input::Of(&[0, 1]), // data
        Input::Of(&[0, 1]), // lock
        Input::Of(&[0, 1]), // locked
        Input::Of(&[0, 1]), // key
        Input::Of(&[0, 1]), // inventory
        Input::Of(&[0, 1]), // the inventory holds the key
        Input::Of(&[0, 1]), // lock level 5
        Input::Of(&[0, 1]), // the inventory holds the unlock item
    ])
    .local_at(CONTAINER_HAS_OBJECTS, 4, 4)
    .setup(|e, case| {
        world(e);
        let this = e.mem.alloc(0x18);
        if case.word(1) != 0 {
            let l = lock(
                e,
                0,
                if case.word(3) != 0 { 0x777 } else { 0 },
                case.word(2) as u8,
            );
            e.mem.set_u32(this + 8, l);
        }
        let level_five = case.word(6) != 0;
        let holds_key = case.word(5) != 0;
        let holds_item = case.word(7) != 0;
        e.register_double(GET_LOCK_LEVEL, move |_, _| {
            ret(if level_five { 5 } else { 1 })
        });
        e.register_double(CONTAINER_HAS_OBJECTS, move |_, a| {
            let holds = if a[1] == 0x0777 {
                holds_key
            } else {
                holds_item
            };
            ret(holds as u32)
        });
        e.set_global(UNLOCK_ITEM, 0x0999u32);
        let d = data(e, 0, if case.word(4) != 0 { 0x0800 } else { 0 }, 0);
        let d = if case.word(0) != 0 { d } else { 0 };
        let used = e.mem.alloc(4);
        vec![this, d, 0, used]
    })
    .run()
    .assert_same();
}

#[test]
fn door_lock_owner_check_for_lock_data() {
    Diff::new(entry!(
        0x0050_2550,
        door_lock::fn_00502550(Ptr<DoorLock>, Ptr<ActorLockData>, bool) -> bool
    ))
    .family(&door_lock::DOOR_LOCK)
    .inputs(&[
        Input::Of(&[0, 1]),    // data
        Input::Of(&[0, 1, 2]), // no owner, ordinary owner, faction owner
        Input::Of(&[0, 1]),    // the owner is the data's base
        Input::Of(&[0, 1]),    // the data has a base
        Input::Of(&[0, 1, 2]), // no global, zero, nonzero
        Input::Flag,           // use_faction
        Input::Of(&[0, 1]),    // the rank below the owner's, or not
    ])
    .setup(|e, case| {
        world(e);
        let this = e.mem.alloc(0x18);
        let base = object(e);
        let owner = match case.word(1) {
            0 => 0,
            1 => object(e),
            _ => {
                let owner = object(e);
                e.mem.set_u8(owner + 4, 8);
                owner
            }
        };
        e.mem
            .set_u32(this + 0xc, if case.word(2) != 0 { base } else { owner });
        e.mem.set_i32(this + 0x10, 3);
        let global = match case.word(4) {
            0 => 0,
            1 => {
                let g = e.mem.alloc(4);
                e.mem.set_f32(g, 0.0);
                g
            }
            _ => {
                let g = e.mem.alloc(4);
                e.mem.set_f32(g, 1.0);
                g
            }
        };
        e.mem.set_u32(this + 0x14, global);
        if owner != 0 {
            e.mem
                .set_u32(owner + 0x10, if case.word(6) != 0 { 5 } else { 1 });
        }
        let d = data(e, if case.word(3) != 0 { base } else { 0 }, 0, 0);
        let d = if case.word(0) != 0 { d } else { 0 };
        vec![this, d, case.word(5)]
    })
    .run()
    .assert_same();
}

#[test]
fn door_lock_data_assignment_and_constructor() {
    Diff::new(entry!(
        0x0050_2630,
        door_lock::fn_00502630(Ptr<ActorLockData>, Ptr<ActorLockData>) -> Ptr<ActorLockData>
    ))
    .family(&door_lock::DOOR_LOCK)
    .setup(|e, _| {
        let source = data(e, 0x11, 0x22, 1);
        let this = e.mem.alloc(0xc);
        e.mem.set_u32(this + 8, 0xffff_ff00);
        vec![this, source]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0050_2670,
        door_lock::actor_lock_data_actor_lock_data(Ptr<ActorLockData>, u32) -> Ptr<ActorLockData>
    ))
    .family(&door_lock::DOOR_LOCK)
    .setup(|e, _| {
        e.register(0x0041_81e0, |_, a| ret(a[0] + 1));
        e.register(0x005d_43c0, |_, a| ret(a[0] + 2));
        e.register(0x0041_8520, |_, a| ret(a[0] + 3));
        e.register(IS_ALARMED, |_, _| ret(0xffff_ff01));
        let this = e.mem.alloc(0xc);
        vec![this, 0x100]
    })
    .run()
    .assert_same();
}
