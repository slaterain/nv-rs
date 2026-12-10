//! `fallout/ai/run_008caa70` (the Xbox PDB's source unit), part 1: the small leaves of
//! `ArrowProjectile`'s code and of the `MobileObject` base it builds on - the copy constructor,
//! the two base constructors and the clear, the critical-section forwarder, the word setters and
//! getters, the collision record's constructor, the two-word forwarder, and the cached collision
//! layer. Runs on main and on the AI threads like the rest of the family; none of these compute a
//! float.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// `0044fae0`: the base constructor of the object at `008caab0`.
const BASE_CONSTRUCTOR: u32 = 0x0044_fae0;
/// `0044fb00`: on its argument it calls the import slot `00fdf058` (`DeleteCriticalSection`).
const DELETE_CRITICAL_SECTION: u32 = 0x0044_fb00;
/// `005dbe10`: the collision layer, cached by [`cached_layer`] in the word at `011dfc9c`.
const COLLISION_LAYER: u32 = 0x005d_be10;
/// The word [`cached_layer`] caches the layer in.
const CACHED_LAYER_WORD: u32 = 0x011d_fc9c;
/// `00cb2d90` and `004a3f10`: the two forwarders of `008cd6a0`.
const FORWARD_FIRST: u32 = 0x00cb_2d90;
const FORWARD_SECOND: u32 = 0x004a_3f10;

// Typed from 008caa70
/// Copies the three words at `source` to `this` (a 12-byte copy constructor). Returns `this`.
pub fn copy_three_words(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    for i in 0..3 {
        let word = e.mem.u32(source.addr() + 4 * i);
        e.mem.set_u32(this.addr() + 4 * i, word);
    }
    this
}

// Typed from 008caab0
/// Runs the base constructor `0044fae0` on `this`, then clears the words at +0x44 and +0x40.
/// Returns `this`.
pub fn construct_base(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(BASE_CONSTRUCTOR, &args![this]);
    e.mem.set_u32(this.addr() + 0x44, 0);
    e.mem.set_u32(this.addr() + 0x40, 0);
    this
}

// Typed from 008caae0
/// Clears the word at +0xc. Returns `this`.
pub fn clear_word_c(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr() + 0xc, 0);
    this
}

// Typed from 008cab00
/// A forwarder: it hands `this` to `0044fb00`, which calls the import slot `00fdf058`
/// (`DeleteCriticalSection`) on it.
pub fn delete_critical_section(e: &mut Engine, this: Ptr) {
    e.call(DELETE_CRITICAL_SECTION, &args![this]);
}

// Typed from 008cc6d0
/// Stores `value` in the word at +0x8C.
pub fn set_word_8c(e: &mut Engine, this: Ptr, value: u32) {
    e.mem.set_u32(this.addr() + 0x8c, value);
}

// Typed from 008cc730
/// Does nothing with `this` and its four stack words.
pub fn nothing(_e: &mut Engine, _this: Ptr, _a: u32, _b: u32, _c: u32, _d: u32) {}

// Typed from 008cdd90
/// The word at +0xA8 (the arrow's enchantment).
pub fn word_at_a8(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0xa8)
}

// Typed from 008cc6f0
/// The collision record's constructor: constructs in place the point (+4), the normal (+0x10),
/// the velocity (+0x1C) and the rotation (+0x30). Returns `this`.
pub fn construct_collision_record(e: &mut Engine, this: Ptr) -> Ptr {
    for offset in [0x04, 0x10, 0x1c, 0x30] {
        typed_call!(
            leaf::FAMILY,
            0x0068_15c0,
            leaf::same_word(e, this.addr() + offset)
        );
    }
    this
}

// Typed from 008cd6a0
/// Forwards `first` to `00cb2d90` on `this` and `second` to `004a3f10` on `this + 0x30`.
pub fn forward_two_words(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    e.call(FORWARD_FIRST, &args![this, first]);
    e.call(FORWARD_SECOND, &args![this.addr() + 0x30, second]);
}

// Typed from 008cddb0
/// The value `005dbe10` returns, asked once and cached in the word at `011dfc9c` (asked again
/// while it is 0).
pub fn cached_layer(e: &mut Engine) -> u32 {
    if e.mem.u32(CACHED_LAYER_WORD) == 0 {
        let value = e.call(COLLISION_LAYER, &args![]).u32();
        e.mem.set_u32(CACHED_LAYER_WORD, value);
    }
    e.mem.u32(CACHED_LAYER_WORD)
}

// ---- `ArrowProjectile`'s fields (Xbox PDB names, PC offsets 0x10 below the PDB's) ----

/// `pCurrentProcess` (Xbox PDB +0x78): the process.
const PROCESS: u32 = 0x68;
/// `psCollisionData` (Xbox PDB +0x98): the collision record.
const COLLISION: u32 = 0x88;
/// `eState` (Xbox PDB +0x9C).
const STATE: u32 = 0x8c;
/// `pShooter` (Xbox PDB +0xB4).
const SHOOTER: u32 = 0xa4;
/// `DeltaS` (Xbox PDB +0xC4, an `NiPoint3`).
const DELTA: u32 = 0xb4;
/// `bNeedsFinishInitLoadGame`, `bAddedToInventory` and `bPostForce`.
const NEEDS_FINISH_INIT_LOAD_GAME: u32 = 0xc0;
const ADDED_TO_INVENTORY: u32 = 0xc1;
const POST_FORCE: u32 = 0xc3;
/// `iLoadGameFlags`.
const LOAD_GAME_FLAGS: u32 = 0xc4;
/// `ArrowProjectile`'s two vtables (primary at +0, the second at +0x18).
const VTABLE: u32 = 0x0108_5954;
const VTABLE_2: u32 = 0x0108_5948;
/// `ArrowProjectile::iArrowCount`: the constructor adds one, the destructor takes one.
const ARROW_COUNT: u32 = 0x011d_fc98;

/// `operator new` / `operator delete` (cdecl, one word).
const OPERATOR_NEW: u32 = 0x0040_1000;
const OPERATOR_DELETE: u32 = 0x0040_1030;

/// The collision record's fields (`ArrowProjectile::CollisionInfo`): type, collidee and closest
/// object.
const COLLISION_TYPE: u32 = 0x00;
const COLLISION_COLLIDEE: u32 = 0x28;
const COLLISION_CLOSEST_OBJECT: u32 = 0x2c;

/// `MobileObject`'s constructor the arrow's starts with (`0092eb50`), the `NiPoint3`
/// constructor `006815c0`, `0046a010` and the `HighProcess` constructor `008d7510`.
const MOBILE_OBJECT_CONSTRUCT: u32 = 0x0092_eb50;
const HIGH_PROCESS_CONSTRUCT: u32 = 0x008d_7510;
const PROCESS_SETUP: u32 = 0x0046_a010;

/// The process lists object (`011e0e80`) and the list `004610f0` gives on it.
const PROCESS_LISTS: u32 = 0x011e_0e80;
const GET_PROCESS_LIST: u32 = 0x0046_10f0;
/// `00905330`: removes an item from that list.
const REMOVE_LIST_ITEM: u32 = 0x0090_5330;
/// `0043fcd0`: a reference's loaded 3D.
const REFERENCE_3D: u32 = 0x0043_fcd0;
/// `004b5260`: the first collision object of a node.
const FIND_FIRST_COLLISION_OBJECT: u32 = 0x004b_5260;
/// `006fa820`: what the code uses as the collision object's rigid body.
const COLLISION_OBJECT_BODY: u32 = 0x006f_a820;
/// `0062ab60`: applies a force to a body.
const APPLY_FORCE: u32 = 0x0062_ab60;
/// `TESObjectREFR::Set3D` (`005702e0`): `(this, node, flag)`.
const SET_3D: u32 = 0x0057_02e0;
/// `004226e0`: the data handler's byte.
const DATA_HANDLER_BYTE: u32 = 0x0042_26e0;
/// The data handler word (`011c3f2c`).
const DATA_HANDLER: u32 = 0x011c_3f2c;
/// `MobileObject::CleanUpOtherMobileObjects` (`0092ed60`) and
/// `MobileObject::~MobileObject` (`0092ec40`).
const CLEAN_UP_OTHER_MOBILE_OBJECTS: u32 = 0x0092_ed60;
const MOBILE_OBJECT_DESTRUCT: u32 = 0x0092_ec40;

// Typed from 008cab20
/// The `ArrowProjectile` constructor: the `MobileObject` base (`0092eb50`), the two vtables, the
/// `DeltaS` point (`006815c0` at +0xB4), `0046a010(1)`, a new `HighProcess`
/// (`operator new(0x46c)`, `008d7510`) as its process, cleared collision record and flags, and
/// one more in `iArrowCount`. Returns `this`.
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let at = this.addr();
    e.call(MOBILE_OBJECT_CONSTRUCT, &args![this]);
    e.mem.set_u32(at, VTABLE);
    e.mem.set_u32(at + 0x18, VTABLE_2);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, at + DELTA));
    e.call(PROCESS_SETUP, &args![this, 1u32]);
    let block = e.call(OPERATOR_NEW, &args![0x46cu32]).u32();
    let process = if block == 0 {
        0
    } else {
        e.call(HIGH_PROCESS_CONSTRUCT, &args![block]).u32()
    };
    e.mem.set_u32(at + PROCESS, process);
    e.mem.set_u32(at + COLLISION, 0);
    e.mem.set_u8(at + NEEDS_FINISH_INIT_LOAD_GAME, 0);
    e.mem.set_u32(at + LOAD_GAME_FLAGS, 0);
    e.mem.set_u8(at + ADDED_TO_INVENTORY, 0);
    e.mem.set_u8(at + POST_FORCE, 0);
    let count = e.mem.u32(ARROW_COUNT);
    e.mem.set_u32(ARROW_COUNT, count.wrapping_add(1));
    this
}

// Typed from 008cac60
/// The `ArrowProjectile` destructor body: the vtables, one less in `iArrowCount`, removal from
/// the list `004610f0` gives on `ProcessLists` (`00905330`), the force on the collidee's body
/// (`0062ab60`) when the record says it hit a reference (`eCollisionType` 1) and the arrow has
/// 3D, the collidee's process told (slot 0x6A8) when it hit an actor (type 0) that slot 0x100
/// accepts and the arrow is not waiting for its load, the record freed, no 3D
/// (`TESObjectREFR::Set3D(0, 1)`), the other mobile objects cleaned up
/// (`MobileObject::CleanUpOtherMobileObjects(0)`) unless the data handler's byte (`004226e0`) is
/// set, and `MobileObject::~MobileObject`.
pub fn destroy(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    e.mem.set_u32(at, VTABLE);
    e.mem.set_u32(at + 0x18, VTABLE_2);
    let count = e.mem.u32(ARROW_COUNT);
    e.mem.set_u32(ARROW_COUNT, count.wrapping_sub(1));

    let list = e.call(GET_PROCESS_LIST, &args![PROCESS_LISTS]).u32();
    if list != 0 {
        e.with_stack(4, |e, item| {
            e.mem.set_u32(item.addr(), at);
            e.call(REMOVE_LIST_ITEM, &args![list, item]);
        });
    }

    let node = e.call(REFERENCE_3D, &args![this]).u32();
    if node != 0 {
        let record = e.mem.u32(at + COLLISION);
        if record != 0 && e.mem.u32(record + COLLISION_TYPE) == 1 {
            let object = e.call(FIND_FIRST_COLLISION_OBJECT, &args![node]).u32();
            let body = if object == 0 {
                0
            } else {
                e.call(COLLISION_OBJECT_BODY, &args![object]).u32()
            };
            if body != 0 {
                e.with_stack(0x10, |e, point| {
                    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
                    e.vcall(body, 0xf0, &args![point]);
                    let record = e.mem.u32(at + COLLISION);
                    let closest = e.mem.u32(record + COLLISION_CLOSEST_OBJECT);
                    e.call(APPLY_FORCE, &args![point, closest]);
                });
            }
        }
    }

    if e.mem.u8(at + NEEDS_FINISH_INIT_LOAD_GAME) == 0 {
        let record = e.mem.u32(at + COLLISION);
        if record != 0
            && e.mem.u32(record + COLLISION_TYPE) == 0
            && e.mem.u32(record + COLLISION_COLLIDEE) != 0
        {
            let collidee = e.mem.u32(record + COLLISION_COLLIDEE);
            if e.vcall(collidee, 0x100, &[]).bool() {
                let collidee = e.mem.u32(e.mem.u32(at + COLLISION) + COLLISION_COLLIDEE);
                if collidee != 0
                    && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, collidee)) != 0
                {
                    let process =
                        typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, collidee));
                    e.vcall(process, 0x6a8, &args![this]);
                }
            }
        }
    }

    let record = e.mem.u32(at + COLLISION);
    e.call(OPERATOR_DELETE, &args![record]);
    e.call(SET_3D, &args![this, 0u32, 1u32]);
    let data_handler = e.mem.u32(DATA_HANDLER);
    if !e.call(DATA_HANDLER_BYTE, &args![data_handler]).bool() {
        e.call(CLEAN_UP_OTHER_MOBILE_OBJECTS, &args![this, 0u32]);
    }
    e.call(MOBILE_OBJECT_DESTRUCT, &args![this]);
}

// Typed from 008cac30
/// The scalar deleting destructor: [`destroy`], then `operator delete(this)` when bit 0 of
/// `flags` is set. Returns `this`.
pub fn delete_this(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x008c_ac60, destroy(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}
