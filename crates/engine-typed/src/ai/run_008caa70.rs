//! `fallout/ai/run_008caa70` (the Xbox PDB's source unit), part 1: the small leaves of
//! `ArrowProjectile`'s code and of the `MobileObject` base it builds on - the copy constructor,
//! the two base constructors and the clear, the critical-section forwarder, the word setters and
//! getters, the collision record's constructor, the two-word forwarder, and the cached collision
//! layer. Runs on main and on the AI threads like the rest of the family; none of these compute a
//! float.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet, x87_quiet_bits, x87_store32, x87_sub,
};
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
/// `pShooter` (Xbox PDB +0xB4).
const SHOOTER: u32 = 0xa4;
/// `psCollisionData` (Xbox PDB +0x98): the collision record.
const COLLISION: u32 = 0x88;
/// `eState` (Xbox PDB +0x9C).
const STATE: u32 = 0x8c;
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

/// The collision record's point, normal, velocity and rotation.
const COLLISION_POINT: u32 = 0x04;
const COLLISION_NORMAL: u32 = 0x10;
const COLLISION_VELOCITY: u32 = 0x1c;
const COLLISION_ROTATION: u32 = 0x30;
/// Size of the PC collision record (`operator new(0x54)`).
const COLLISION_SIZE: u32 = 0x54;
/// The nine floats at `011a9448` (an identity matrix in the file's data) and the three-float
/// zero vector at `011f426c`.
const IDENTITY_ROTATION: u32 = 0x011a_9448;
const ZERO_POINT: u32 = 0x011f_426c;
/// `float` `FLT_MAX` at `01085910`.
const FLOAT_MAX: u32 = 0x0108_5910;
/// The player's arrow speed field.
const SPEED: u32 = 0x98;

/// `MobileObject::GetCharController` (`009306d0`), `bhkCharacterProxy::GethkLinearVelocity`
/// (`00807080`), the vector helpers `004a3c90`, `00458700`, `004586d0`, `00458620`, the point
/// scale `0045bb20`, the node's world rotation `00461130` and a matrix times a point `004b4500`.
const GET_CHAR_CONTROLLER: u32 = 0x0093_06d0;
const LINEAR_VELOCITY: u32 = 0x0080_7080;
const VECTOR_LOAD: u32 = 0x004a_3c90;
const VECTOR_PREPARE: u32 = 0x0045_8700;
const VECTOR_LENGTH_OF: u32 = 0x0045_86d0;
const VECTOR_STORE: u32 = 0x0045_8620;
const POINT_SCALE: u32 = 0x0045_bb20;
const NODE_ROTATION: u32 = 0x0046_1130;
const MATRIX_TIMES_POINT: u32 = 0x004b_4500;
/// The forward axis vector at `011a9478` (0, 1, 0 in the file's data).
const FORWARD_AXIS: u32 = 0x011a_9478;
/// `00439090` (`thiscall(a, b)`): whether the vector at `a` passes its test against `b`.
const VECTOR_TEST: u32 = 0x0043_9090;
/// The frame timer object `0084d030` reads (`011f6394`).
const FRAME_TIMER: u32 = 0x011f_6394;

/// The kinds (`006205a0`, `00457880`) for which the arrow takes the bounce path: the exe's byte
/// map sends 0, 3, 5, 10, 11, 13 and 15 there and every other kind up to 15 past it.
fn takes_bounce_path(kind: u32) -> bool {
    matches!(kind, 0 | 3 | 5 | 10 | 11 | 13 | 15)
}

/// `count` words copied from `source` to `destination`, first to last.
fn copy_words(e: &mut Engine, destination: u32, source: u32, count: u32) {
    for i in 0..count {
        let word = e.mem.u32(source + 4 * i);
        e.mem.set_u32(destination + 4 * i, word);
    }
}

/// The collision record of the arrow (`psCollisionData`).
fn collision(e: &Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + COLLISION)
}

/// A new collision record: `operator new(0x54)`, constructed by `008cc6f0` when the allocation
/// succeeded (null otherwise), stored in `psCollisionData`.
fn new_collision(e: &mut Engine, this: Ptr) -> u32 {
    let block = e.call(OPERATOR_NEW, &args![COLLISION_SIZE]).u32();
    let record = if block == 0 {
        0
    } else {
        typed_call!(
            FAMILY,
            0x008c_c6f0,
            construct_collision_record(e, Ptr::new(block))
        )
        .addr()
    };
    e.mem.set_u32(this.addr() + COLLISION, record);
    record
}

/// The start shared by the record builders (`008cba30`, `008cc740`, `008ccce0`, `008ccfb0`):
/// with a character controller, the record's velocity becomes the controller's linear
/// velocity, or, when that vector's length equals `-FLT_MAX`, the forward axis scaled by the
/// speed and turned by the arrow's 3D (when it has one).
fn take_controller_velocity(e: &mut Engine, this: Ptr) {
    if e.call(GET_CHAR_CONTROLLER, &args![this]).u32() == 0 {
        return;
    }
    let controller = e.call(GET_CHAR_CONTROLLER, &args![this]).u32();
    let velocity = e.call(LINEAR_VELOCITY, &args![controller]).u32();
    e.with_stack(0x38, |e, locals| {
        let vector = locals.addr();
        let prepared = vector + 0x10;
        let scaled = vector + 0x20;
        let turned = vector + 0x2c;
        e.call(VECTOR_LOAD, &args![vector, velocity]);
        let prepared = e.call(VECTOR_PREPARE, &args![vector, prepared, 0u32]).u32();
        let length = e.call(VECTOR_LENGTH_OF, &args![prepared]).f64();
        let lowest = -x87_load32(e.mem.u32(FLOAT_MAX));
        if lowest == length {
            let node = e.vcall(this.addr(), 0x1d0, &[]).u32();
            if node != 0 {
                let speed = x87_quiet_bits(e.mem.u32(this.addr() + SPEED));
                let along = e
                    .call(POINT_SCALE, &args![FORWARD_AXIS, scaled, speed])
                    .u32();
                let node = e.vcall(this.addr(), 0x1d0, &[]).u32();
                let rotation = e.call(NODE_ROTATION, &args![node]).u32();
                let result = e
                    .call(MATRIX_TIMES_POINT, &args![rotation, turned, along])
                    .u32();
                let record = collision(e, this);
                copy_words(e, record + COLLISION_VELOCITY, result, 3);
            }
        } else {
            let record = collision(e, this);
            e.call(VECTOR_STORE, &args![record + COLLISION_VELOCITY, vector]);
        }
    });
}

// Typed from 008cb380
/// Calls slot 0x2F8 of `this` with the frame time `0084d030` reads from `011f6394`. The stack
/// word (`RET 4`) is not read.
pub fn frame_time_step(e: &mut Engine, this: Ptr, _unused: u32) {
    let seconds = e.call(0x0084_d030, &args![FRAME_TIMER]).f64();
    e.vcall(this.addr(), 0x2f8, &args![x87_store32(seconds)]);
}

// Typed from 008ccfb0
/// Makes the arrow fall (record type 4): an existing record only changes its type; otherwise
/// a new one with `collidee`, zero point and normal, identity rotation and the controller's
/// velocity is built. The state becomes 1 either way.
pub fn fall(e: &mut Engine, this: Ptr, collidee: Ptr) {
    let at = this.addr();
    if e.mem.u32(at + COLLISION) != 0 {
        let record = e.mem.u32(at + COLLISION);
        e.mem.set_u32(record + COLLISION_TYPE, 4);
    } else {
        let record = new_collision(e, this);
        e.mem.set_u32(record + COLLISION_TYPE, 4);
        let record = e.mem.u32(at + COLLISION);
        e.mem.set_u32(record + COLLISION_CLOSEST_OBJECT, 0);
        let record = e.mem.u32(at + COLLISION);
        e.mem.set_u32(record + COLLISION_COLLIDEE, collidee.addr());
        let record = e.mem.u32(at + COLLISION);
        copy_words(e, record + COLLISION_NORMAL, ZERO_POINT, 3);
        let record = e.mem.u32(at + COLLISION);
        copy_words(e, record + COLLISION_POINT, ZERO_POINT, 3);
        let record = e.mem.u32(at + COLLISION);
        copy_words(e, record + COLLISION_ROTATION, IDENTITY_ROTATION, 9);
        let record = e.mem.u32(at + COLLISION);
        copy_words(e, record + COLLISION_VELOCITY, ZERO_POINT, 3);
        take_controller_velocity(e, this);
    }
    e.mem.set_u32(at + STATE, 1);
}

// Typed from 008ccce0
/// Makes the collision a bounce (type 3) at `point` with `normal`. An existing record keeps
/// its point and normal unless the new ones pass `00439090` against the zero vector, loses its
/// collidee and keeps the state; otherwise a new record (point, normal, identity rotation, the
/// controller's velocity) is built and the state becomes 1.
pub fn bounce(e: &mut Engine, this: Ptr, point: Ptr, normal: Ptr) {
    let at = this.addr();
    if e.mem.u32(at + COLLISION) != 0 {
        if e.call(VECTOR_TEST, &args![normal, ZERO_POINT]).bool() {
            let record = e.mem.u32(at + COLLISION);
            copy_words(e, record + COLLISION_NORMAL, normal.addr(), 3);
        }
        if e.call(VECTOR_TEST, &args![point, ZERO_POINT]).bool() {
            let record = e.mem.u32(at + COLLISION);
            copy_words(e, record + COLLISION_POINT, point.addr(), 3);
        }
        let record = e.mem.u32(at + COLLISION);
        e.mem.set_u32(record + COLLISION_TYPE, 3);
        let record = e.mem.u32(at + COLLISION);
        e.mem.set_u32(record + COLLISION_COLLIDEE, 0);
        return;
    }
    let record = new_collision(e, this);
    e.mem.set_u32(record + COLLISION_TYPE, 3);
    let record = e.mem.u32(at + COLLISION);
    e.mem.set_u32(record + COLLISION_CLOSEST_OBJECT, 0);
    let record = e.mem.u32(at + COLLISION);
    e.mem.set_u32(record + COLLISION_COLLIDEE, 0);
    let record = e.mem.u32(at + COLLISION);
    copy_words(e, record + COLLISION_NORMAL, normal.addr(), 3);
    let record = e.mem.u32(at + COLLISION);
    copy_words(e, record + COLLISION_POINT, point.addr(), 3);
    let record = e.mem.u32(at + COLLISION);
    copy_words(e, record + COLLISION_ROTATION, IDENTITY_ROTATION, 9);
    let record = e.mem.u32(at + COLLISION);
    copy_words(e, record + COLLISION_VELOCITY, ZERO_POINT, 3);
    take_controller_velocity(e, this);
    e.mem.set_u32(at + STATE, 1);
}

/// The settings the bounce reads: `00403e20` gives the address of a `Setting`'s value; the
/// bounce speed and spin settings at `011ce1dc` and `011cedac`.
const SETTING_VALUE: u32 = 0x0040_3e20;
const SETTING_BOUNCE_SPEED: u32 = 0x011c_e1dc;
const SETTING_BOUNCE_SPIN: u32 = 0x011c_edac;

/// The save/load game object (`011de45c`) and its test (`0047c850`).
const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
const SAVE_LOAD_TEST: u32 = 0x0047_c850;

/// `double` 0.0, 2.0 at `01012060` and `01011590`, and `float` -1.0, 2.0 at `01012054`,
/// `010162c0`.
const DOUBLE_ZERO: u32 = 0x0101_2060;
const DOUBLE_HALF: u32 = 0x0101_1588;
const DOUBLE_TWO: u32 = 0x0101_1590;
const FLOAT_MINUS_ONE: u32 = 0x0101_2054;
const FLOAT_TWO: u32 = 0x0101_62c0;

/// The node update `0043d410` fills and `00a59c60` runs; the node's translate, rotate and
/// scale setters `00440460`, `0043fa80`, `00440490`.
const UPDATE_DATA: u32 = 0x0043_d410;
const NODE_UPDATE: u32 = 0x00a5_9c60;
const NODE_SET_TRANSLATE: u32 = 0x0044_0460;
const NODE_SET_ROTATE: u32 = 0x0043_fa80;
const NODE_SET_SCALE: u32 = 0x0044_0490;
/// `mobileObject_RemoveHavokFromWorld`-style helpers the handler calls: `0062bc10` on the node,
/// `00450b80(0)` (the shadow scene node), `00b5b1c0` and `00b5eeb0` (attach and detach),
/// `00573ed0` (wake a collision object).
const REMOVE_FROM_WORLD: u32 = 0x0062_bc10;
const SHADOW_SCENE: u32 = 0x0045_0b80;
const ATTACH: u32 = 0x00b5_b1c0;
const DETACH: u32 = 0x00b5_eeb0;
const WAKE_OBJECT: u32 = 0x0057_3ed0;
/// `009cdae0` and `008d01e0` (the 3D's speed, native in [`super::run_008cfbc0`]): the two scales
/// the hit actor is scaled by.
const NODE_SCALE_A: u32 = 0x009c_dae0;
/// `005b5e40`: prints the message whose address it gets.
const PRINT_MESSAGE: u32 = 0x005b_5e40;
/// The messages at `01085c5c`, `01085c90` and `01085cf0`.
const MESSAGE_NO_COLLISION_DATA: u32 = 0x0108_5c5c;
const MESSAGE_NO_ACTOR: u32 = 0x0108_5c90;
const MESSAGE_NO_REFERENCE: u32 = 0x0108_5cf0;

/// `bhkWorld::SetMotion` (`00c6a350`).
const SET_MOTION: u32 = 0x00c6_a350;
/// `bhkWorld::RemoveObjects` (`00c69ee0`): `(node, word, word)`.
const REMOVE_OBJECTS: u32 = 0x00c6_9ee0;
/// `005ae3d0` (adds an item to the list `004610f0` gives).
const ADD_LIST_ITEM: u32 = 0x005a_e3d0;

/// The filter helpers: `0043b4f0` (a body's filter word into `out`), `004a3a20` (its upper
/// half), `00622290` (build one), `0043b4d0` (its low 7 bits), `004a39f0` (set them),
/// `00626cb0` (set a body's filter), `00810f90` (another field of it).
const BODY_GET_FILTER: u32 = 0x0043_b4f0;
const FILTER_HIGH_HALF: u32 = 0x004a_3a20;
const MAKE_FILTER: u32 = 0x0062_2290;
const FILTER_LOW_BITS: u32 = 0x0043_b4d0;
const FILTER_SET_LOW_BITS: u32 = 0x004a_39f0;
const BODY_SET_FILTER: u32 = 0x0062_6cb0;
const FILTER_OTHER_FIELD: u32 = 0x0081_0f90;
/// `0062ab20`: a rigid body's dynamic mass.
const DYNAMIC_MASS: u32 = 0x0062_ab20;
/// `0062a7e0`: applies a velocity to a bone.
const APPLY_VELOCITY: u32 = 0x0062_a7e0;

/// `00575830`: sets a reference's location.
const SET_LOCATION_ON_REFERENCE: u32 = 0x0057_5830;

/// The vector helpers of the bounce: `004a3760` (scale into), `00525340` (normalize),
/// `00439ef0` (subtract), `0063c8a0` (reflect), `005615d0` (set a body's linear velocity),
/// `004b46a0` (a matrix's inverse), `00408820` (|x|), `00631070` (sign), `00416870` (a
/// point3 constructor) and `00561630` (set a body's angular velocity).
const SCALE_INTO: u32 = 0x004a_3760;
const NORMALIZE: u32 = 0x0052_5340;
const POINT_SUBTRACT: u32 = 0x0043_9ef0;
/// `00439e90` (`thiscall(out, other)`): `this + other` written to `out`.
const POINT_ADD: u32 = 0x0043_9e90;
const REFLECT: u32 = 0x0063_c8a0;
const SET_LINEAR_VELOCITY: u32 = 0x0056_15d0;
const MATRIX_INVERSE: u32 = 0x004b_46a0;
const ABSOLUTE: u32 = 0x0040_8820;
const SIGN: u32 = 0x0063_1070;
const SET_ANGULAR_VELOCITY: u32 = 0x0056_1630;

/// `__RTDynamicCast` and the descriptors of `TESObjectREFR` and `Actor`.
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const REFERENCE_TYPE: u32 = 0x0118_41cc;
const ACTOR_TYPE: u32 = 0x0118_46d4;

// Typed from 008cd210
/// Applies the collision record: without one, false. Without a collision object on the
/// arrow's 3D the message `"AI: No collision data was found on this arrow"` is printed, the
/// record freed and false returned. Otherwise the record's type picks the handler (0
/// [`hit_actor`], 1 [`hit_reference`], 2 [`hit_ground`], 3 [`hit_bounce`], 4 [`hit_fall`], each
/// with the object's rigid body; another type does nothing and counts as false); when it fails
/// the record is freed and the state set to 0. Returns the handler's result.
pub fn apply_collision(e: &mut Engine, this: Ptr) -> bool {
    let at = this.addr();
    if e.mem.u32(at + COLLISION) == 0 {
        return false;
    }
    let object = if e.vcall(at, 0x1d0, &[]).u32() == 0 {
        0
    } else {
        let node = e.vcall(at, 0x1d0, &[]).u32();
        e.call(FIND_FIRST_COLLISION_OBJECT, &args![node]).u32()
    };
    if object == 0 {
        e.call(PRINT_MESSAGE, &args![MESSAGE_NO_COLLISION_DATA]);
        let record = e.mem.u32(at + COLLISION);
        e.call(OPERATOR_DELETE, &args![record]);
        e.mem.set_u32(at + COLLISION, 0);
        return false;
    }
    let body = Ptr::new(e.call(COLLISION_OBJECT_BODY, &args![object]).u32());
    let result = match e.mem.u32(e.mem.u32(at + COLLISION) + COLLISION_TYPE) {
        0 => typed_call!(FAMILY, 0x008c_d390, hit_actor(e, this, body)),
        1 => typed_call!(FAMILY, 0x008c_d520, hit_reference(e, this, body)),
        2 => typed_call!(FAMILY, 0x008c_d6d0, hit_ground(e, this, body)),
        3 => typed_call!(FAMILY, 0x008c_d780, hit_bounce(e, this, body)),
        4 => typed_call!(FAMILY, 0x008c_daf0, hit_fall(e, this, body)),
        _ => false,
    };
    if !result {
        let record = e.mem.u32(at + COLLISION);
        if record != 0 {
            e.call(OPERATOR_DELETE, &args![record]);
            e.mem.set_u32(at + COLLISION, 0);
        }
        e.mem.set_u32(at + STATE, 0);
    }
    result
}

// Typed from 008cd390
/// Collision type 0 (the record `008cba30` builds for an actor): the arrow's own
/// physics stops (slot 0x2A0) and, when the collidee passes slot 0x100 and the record has a
/// bone, the arrow's 3D is taken out of the world, placed at the record's point and rotation,
/// scaled by `009cdae0(3D) / 008d01e0(bone)`, moved from the shadow scene node (`00450b80(0)`)
/// under the bone (slot 0xDC) and back, and the collidee's process told (slot 0x6A4). Without
/// a bone: false. Without an actor collidee: the message `"AI: An arrow thinks it is colliding
/// with an Actor, ..."` and false. `body` (`RET 4`) is not read.
pub fn hit_actor(e: &mut Engine, this: Ptr, _body: Ptr) -> bool {
    let at = this.addr();
    let node = e.vcall(at, 0x1d0, &[]).u32();
    e.vcall(at, 0x2a0, &[]);
    let collidee = e.mem.u32(e.mem.u32(at + COLLISION) + COLLISION_COLLIDEE);
    if collidee == 0 || !e.vcall(collidee, 0x100, &[]).bool() {
        e.call(PRINT_MESSAGE, &args![MESSAGE_NO_ACTOR]);
        return false;
    }
    let bone = e
        .mem
        .u32(e.mem.u32(at + COLLISION) + COLLISION_CLOSEST_OBJECT);
    if bone == 0 {
        return false;
    }
    e.call(REMOVE_OBJECTS, &args![node, 1u32, 0u32]);
    e.call(REMOVE_FROM_WORLD, &args![node]);
    let point = e.mem.u32(at + COLLISION) + COLLISION_POINT;
    e.call(NODE_SET_TRANSLATE, &args![node, point]);
    let rotation = e.mem.u32(at + COLLISION) + COLLISION_ROTATION;
    e.call(NODE_SET_ROTATE, &args![node, rotation]);
    let own = e.call(NODE_SCALE_A, &args![node]).f64();
    let other = f64::from(typed_call!(
        FAMILY,
        0x008d_01e0,
        super::run_008cfbc0::speed(e, Ptr::new(bone))
    ));
    let scale = x87_store32(x87_div(own, other));
    e.call(NODE_SET_SCALE, &args![node, x87_quiet_bits(scale)]);
    let shadow = e.call(SHADOW_SCENE, &args![0u32]).u32();
    e.call(ATTACH, &args![shadow, node]);
    e.vcall(bone, 0xdc, &args![node, 1u32]);
    e.call(DETACH, &args![shadow, node]);
    let collidee = e.mem.u32(e.mem.u32(at + COLLISION) + COLLISION_COLLIDEE);
    if collidee != 0 && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, collidee)) != 0 {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, collidee));
        e.vcall(process, 0x6a4, &args![this]);
    }
    true
}

// Typed from 008cd520
/// Collision type 1 (a reference, as the exe's message calls it): the arrow's physics stops
/// (slot 0x2A0); without a collidee the message `"AI: An arrow thinks it is colliding with an
/// Reference, ..."` and false; without a collision object on the record's bone, false.
/// Otherwise the arrow's 3D gets motion 4, `body` takes the filter built from (6, the upper
/// half of the hit body's filter, 0), its low 7 bits set to 0xF unless the hit body's are 4, the
/// arrow joins the list `004610f0` gives on the process lists, and when `body` is not null and
/// the hit body's dynamic mass is above zero, `body`'s velocity (slot 0xF0) goes to `0062a7e0`
/// with the bone. Returns true.
pub fn hit_reference(e: &mut Engine, this: Ptr, body: Ptr) -> bool {
    let at = this.addr();
    e.vcall(at, 0x2a0, &[]);
    if e.mem.u32(e.mem.u32(at + COLLISION) + COLLISION_COLLIDEE) == 0 {
        e.call(PRINT_MESSAGE, &args![MESSAGE_NO_REFERENCE]);
        return false;
    }
    let bone = e
        .mem
        .u32(e.mem.u32(at + COLLISION) + COLLISION_CLOSEST_OBJECT);
    let object = e.call(FIND_FIRST_COLLISION_OBJECT, &args![bone]).u32();
    if object == 0 {
        return false;
    }
    let hit_body = e.call(COLLISION_OBJECT_BODY, &args![object]).u32();
    let node = e.vcall(at, 0x1d0, &[]).u32();
    e.call(SET_MOTION, &args![node, 4u32, 1u32, 0u32, 1u32]);
    e.with_stack(0x40, |e, frame| {
        let local = |offset: u32| frame.addr() + 0x40 - offset;
        let hit_filter = e.call(BODY_GET_FILTER, &args![hit_body, local(0x14)]).u32();
        let layer = e.call(FILTER_HIGH_HALF, &args![hit_filter]).u32();
        let filter = local(0x18);
        e.call(MAKE_FILTER, &args![filter, 6u32, layer, 0u32]);
        let hit_filter = e.call(BODY_GET_FILTER, &args![hit_body, local(0x1c)]).u32();
        if e.call(FILTER_LOW_BITS, &args![hit_filter]).u32() != 4 {
            e.call(FILTER_SET_LOW_BITS, &args![filter, 0xfu32]);
        }
        let word = e.mem.u32(filter);
        e.call(BODY_SET_FILTER, &args![body, word]);
        let list = e.call(GET_PROCESS_LIST, &args![PROCESS_LISTS]).u32();
        if list != 0 {
            let item = local(0x24);
            e.mem.set_u32(item, at);
            e.call(ADD_LIST_ITEM, &args![list, item]);
        }
        if !body.is_null() {
            let mass = e.call(DYNAMIC_MASS, &args![hit_body]).f64();
            if mass > e.mem.f64(DOUBLE_ZERO) {
                let velocity = local(0x40);
                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, velocity));
                e.vcall(body.addr(), 0xf0, &args![velocity]);
                let bone = e
                    .mem
                    .u32(e.mem.u32(at + COLLISION) + COLLISION_CLOSEST_OBJECT);
                e.call(APPLY_VELOCITY, &args![velocity, bone]);
            }
        }
    });
    true
}

// Typed from 008cd6d0
/// Collision type 2 (the record `008cc740` builds): the arrow's physics stops (slot 0x2A0),
/// its 3D and location go to the record's point, and `body`'s filter gets the low bits 0xF and
/// `00810f90(0)`, then the filter built from (0xF, [`cached_layer`], 0). Returns true.
pub fn hit_ground(e: &mut Engine, this: Ptr, body: Ptr) -> bool {
    let at = this.addr();
    e.vcall(at, 0x2a0, &[]);
    let point = e.mem.u32(at + COLLISION) + COLLISION_POINT;
    let node = e.vcall(at, 0x1d0, &[]).u32();
    e.call(NODE_SET_TRANSLATE, &args![node, point]);
    let point = e.mem.u32(at + COLLISION) + COLLISION_POINT;
    e.call(SET_LOCATION_ON_REFERENCE, &args![this, point]);
    e.with_stack(8, |e, frame| {
        let filter = frame.addr() + 4;
        let fresh = frame.addr();
        e.call(BODY_GET_FILTER, &args![body, filter]);
        e.call(FILTER_SET_LOW_BITS, &args![filter, 0xfu32]);
        e.call(FILTER_OTHER_FIELD, &args![filter, 0u32]);
        let word = e.mem.u32(filter);
        e.call(BODY_SET_FILTER, &args![body, word]);
        let group = typed_call!(FAMILY, 0x008c_ddb0, cached_layer(e));
        let made = e
            .call(MAKE_FILTER, &args![fresh, 0xfu32, group, 0u32])
            .u32();
        let word = e.mem.u32(made);
        e.call(BODY_SET_FILTER, &args![body, word]);
    });
    true
}

// Typed from 008cd780
/// Collision type 3 (the record `008ccce0` builds): the arrow's physics stops (slot 0x2A0);
/// unless the save/load game's test (`0047c850`) holds, its 3D moves to the record's point and
/// is updated. Its 3D gets motion 1 and `body` the filter built from (4, [`cached_layer`], 0).
/// Unless that test holds again, `body` is sent off: the reflection of `-DeltaS` (normalized,
/// against the normalized record normal: `2 (n . d) n - d`, `0063c8a0`) times the bounce-speed
/// setting and the speed (`005615d0`), and a spin about the arrow's axes (`00561630`) from the
/// record normal in the 3D's space (`|z|` replaced by `|y| * 00631070(z)` when below `|y|`, `y`
/// zeroed, normalized) times the bounce-spin setting. Last the 3D's collision object is woken
/// (`00573ed0(1)`). Returns true.
pub fn hit_bounce(e: &mut Engine, this: Ptr, body: Ptr) -> bool {
    let at = this.addr();
    e.vcall(at, 0x2a0, &[]);
    let save_load_game = e.mem.u32(SAVE_LOAD_GAME);
    if !e.call(SAVE_LOAD_TEST, &args![save_load_game]).bool() {
        let point = e.mem.u32(at + COLLISION) + COLLISION_POINT;
        let node = e.vcall(at, 0x1d0, &[]).u32();
        e.call(NODE_SET_TRANSLATE, &args![node, point]);
        e.with_stack(0x10, |e, update| {
            e.call(UPDATE_DATA, &args![update, 0.0f32, 0u32, 0u32]);
            let node = e.vcall(at, 0x1d0, &[]).u32();
            e.call(NODE_UPDATE, &args![node, update]);
        });
    }
    let node = e.vcall(at, 0x1d0, &[]).u32();
    e.call(SET_MOTION, &args![node, 1u32, 1u32, 0u32, 1u32]);
    e.with_stack(0xc0, |e, frame| {
        let local = |offset: u32| frame.addr() + 0xc0 - offset;
        let group = typed_call!(FAMILY, 0x008c_ddb0, cached_layer(e));
        let made = e
            .call(MAKE_FILTER, &args![local(0x6c), 4u32, group, 0u32])
            .u32();
        let word = e.mem.u32(made);
        e.call(BODY_SET_FILTER, &args![body, word]);
        let save_load_game = e.mem.u32(SAVE_LOAD_GAME);
        if e.call(SAVE_LOAD_TEST, &args![save_load_game]).bool() {
            return;
        }
        let back = local(0x68);
        let minus_one = x87_quiet_bits(e.mem.u32(FLOAT_MINUS_ONE));
        e.call(SCALE_INTO, &args![back, minus_one, at + DELTA]);
        e.call(NORMALIZE, &args![back]);
        let normal = e.mem.u32(at + COLLISION) + COLLISION_NORMAL;
        e.call(NORMALIZE, &args![normal]);
        let normal = e.mem.u32(at + COLLISION) + COLLISION_NORMAL;
        let dot =
            typed_call!(leaf::FAMILY, 0x004b_6190, leaf::point3_dot(e, normal, back)).to_bits();
        let normal = e.mem.u32(at + COLLISION) + COLLISION_NORMAL;
        let along = e
            .call(SCALE_INTO, &args![local(0x78), x87_quiet_bits(dot), normal])
            .u32();
        let rest = e
            .call(POINT_SUBTRACT, &args![along, local(0x84), back])
            .u32();
        let two = x87_quiet_bits(e.mem.u32(FLOAT_TWO));
        e.call(SCALE_INTO, &args![local(0x44), two, rest]);
        e.call(REFLECT, &args![back, local(0x44)]);
        let setting = e.call(SETTING_VALUE, &args![SETTING_BOUNCE_SPEED]).u32();
        let speed = x87_mul(
            x87_load32(e.mem.u32(setting)),
            x87_m32(e.mem.u32(at + SPEED)),
        );
        let speed = x87_store32(speed);
        let launch = e
            .call(SCALE_INTO, &args![local(0x90), x87_quiet_bits(speed), back])
            .u32();
        e.call(SET_LINEAR_VELOCITY, &args![body, launch]);

        let inverse = local(0x34);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, inverse));
        let node = e.vcall(at, 0x1d0, &[]).u32();
        let rotation = e.call(NODE_ROTATION, &args![node]).u32();
        e.call(MATRIX_INVERSE, &args![rotation, inverse]);
        let local_normal = local(0x5c);
        let normal = e.mem.u32(at + COLLISION) + COLLISION_NORMAL;
        e.call(MATRIX_TIMES_POINT, &args![inverse, local_normal, normal]);
        let y = local_normal + 4;
        let z = local_normal + 8;
        let side = e.call(ABSOLUTE, &args![x87_quiet_bits(e.mem.u32(y))]).f64();
        let up = e.call(ABSOLUTE, &args![x87_quiet_bits(e.mem.u32(z))]).f64();
        if up < side {
            let side = e.call(ABSOLUTE, &args![x87_quiet_bits(e.mem.u32(y))]).f64();
            let sign = e.call(SIGN, &args![x87_quiet_bits(e.mem.u32(z))]).f64();
            e.mem.set_u32(z, x87_store32(x87_mul(sign, side)));
        }
        e.mem.set_u32(y, 0.0f32.to_bits());
        e.call(NORMALIZE, &args![local_normal]);
        let setting = e.call(SETTING_VALUE, &args![SETTING_BOUNCE_SPIN]).u32();
        let x = -x87_load32(e.mem.u32(local_normal));
        let third = x87_store32(x87_mul(x, x87_m32(e.mem.u32(setting))));
        let setting = e.call(SETTING_VALUE, &args![SETTING_BOUNCE_SPIN]).u32();
        let first = x87_mul(
            x87_load32(e.mem.u32(setting)),
            x87_m32(e.mem.u32(local_normal + 8)),
        );
        let first = x87_store32(first);
        let spin = local(0x50);
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(
                e,
                spin,
                x87_quiet_bits(first),
                0.0f32,
                x87_quiet_bits(third)
            )
        );
        let node = e.vcall(at, 0x1d0, &[]).u32();
        let rotation = e.call(NODE_ROTATION, &args![node]).u32();
        let turned = e
            .call(MATRIX_TIMES_POINT, &args![rotation, local(0x9c), spin])
            .u32();
        e.call(SET_ANGULAR_VELOCITY, &args![body, turned]);
    });
    let node = e.vcall(at, 0x1d0, &[]).u32();
    let object = e.call(FIND_FIRST_COLLISION_OBJECT, &args![node]).u32();
    if object != 0 {
        e.call(WAKE_OBJECT, &args![object, 1u32]);
    }
    true
}

// Typed from 008cdaf0
/// Collision type 4 (the record [`fall`] builds): the arrow's physics stops (slot 0x2A0), its
/// 3D gets motion 1, and `body` the filter built from (4, the group, 0), the group being that
/// of the collidee's character controller (`00819250`) when the collidee is an `Actor`
/// (`__RTDynamicCast`) with one, else [`cached_layer`]'s. `body` takes the record's velocity
/// (`005615d0`) and the object of `00620b80`'s result (`004b5a20`) is woken (`00573ed0(1)`).
/// Returns true.
pub fn hit_fall(e: &mut Engine, this: Ptr, body: Ptr) -> bool {
    let at = this.addr();
    e.vcall(at, 0x2a0, &[]);
    let node = e.vcall(at, 0x1d0, &[]).u32();
    e.call(SET_MOTION, &args![node, 1u32, 1u32, 0u32, 1u32]);
    let collidee = e.mem.u32(e.mem.u32(at + COLLISION) + COLLISION_COLLIDEE);
    let actor = e
        .call(
            RT_DYNAMIC_CAST,
            &args![collidee, 0u32, REFERENCE_TYPE, ACTOR_TYPE, 0u32],
        )
        .u32();
    e.with_stack(8, |e, frame| {
        if actor != 0
            && typed_call!(
                FAMILY,
                0x0093_06d0,
                super::mobile_object::char_controller(e, Ptr::new(actor))
            ) != 0
        {
            let controller = typed_call!(
                FAMILY,
                0x0093_06d0,
                super::mobile_object::char_controller(e, Ptr::new(actor))
            );
            let group = e.call(0x0081_9250, &args![controller]).u32();
            let made = e
                .call(MAKE_FILTER, &args![frame.addr() + 4, 4u32, group, 0u32])
                .u32();
            let word = e.mem.u32(made);
            e.call(BODY_SET_FILTER, &args![body, word]);
        } else {
            let group = typed_call!(FAMILY, 0x008c_ddb0, cached_layer(e));
            let made = e
                .call(MAKE_FILTER, &args![frame.addr(), 4u32, group, 0u32])
                .u32();
            let word = e.mem.u32(made);
            e.call(BODY_SET_FILTER, &args![body, word]);
        }
    });
    let velocity = e.mem.u32(at + COLLISION) + COLLISION_VELOCITY;
    e.call(SET_LINEAR_VELOCITY, &args![body, velocity]);
    let owner = e.call(0x0062_0b80, &args![body]).u32();
    let object = e.call(0x004b_5a20, &args![owner]).u32();
    if object != 0 {
        e.call(WAKE_OBJECT, &args![object, 1u32]);
    }
    true
}

/// The player global (`011dea3c`), `TES` (`011dea10`), the model loader (`011c3b3c`),
/// `008d6f30` (a reference's parent cell), `00445750` (the model loader's test) and
/// `004511e0` (`TES::IsCellLoaded`-like: `(tes, cell, flag)`).
const PLAYER: u32 = 0x011d_ea3c;
const TES: u32 = 0x011d_ea10;
const MODEL_LOADER: u32 = 0x011c_3b3c;
const PARENT_CELL: u32 = 0x008d_6f30;
const MODEL_LOADER_TEST: u32 = 0x0044_5750;
const CELL_LOADED: u32 = 0x0045_11e0;

// Typed from 008cdbf0
/// Moves the arrow to the process level its cell calls for. The wanted level is 0 when
/// `TES::IsCellLoaded(cell, 1)`, else 1 when `IsCellLoaded(cell, 0)`, else 3; it is only worked
/// out when the arrow has 3D or the model loader's test (`00445750`) holds. The cell is the
/// arrow's, or for a stuck arrow (state 2) the collidee's; an arrow stuck in the player only
/// moves to high (slot 0x240) when not already there and returns true. Same level: true.
/// Level 0: slot 0x240 (to high). Level 1 while not flying (state not 0): slot 0x24C (to middle
/// high). Otherwise the arrow deletes itself (slot 0x10 with 1) and false is returned.
pub fn process_level_move(e: &mut Engine, this: Ptr) -> bool {
    let at = this.addr();
    let process = e.mem.u32(at + PROCESS);
    let level = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process));
    let mut wanted = 3u32;
    let mut cell = e.call(PARENT_CELL, &args![this]).u32();
    if e.mem.u32(at + STATE) == 2 && e.mem.u32(at + COLLISION) != 0 {
        let collidee = e.mem.u32(e.mem.u32(at + COLLISION) + COLLISION_COLLIDEE);
        if collidee != 0 {
            if collidee == e.mem.u32(PLAYER) {
                if level != 0 {
                    e.vcall(at, 0x240, &[]);
                }
                return true;
            }
            cell = e.call(PARENT_CELL, &args![collidee]).u32();
        }
    }
    let has_3d = e.vcall(at, 0x1d0, &[]).u32() != 0;
    let model_loader = e.mem.u32(MODEL_LOADER);
    if has_3d || e.call(MODEL_LOADER_TEST, &args![model_loader, this]).bool() {
        let tes = e.mem.u32(TES);
        if e.call(CELL_LOADED, &args![tes, cell, 1u32]).bool() {
            wanted = 0;
        } else {
            let tes = e.mem.u32(TES);
            if e.call(CELL_LOADED, &args![tes, cell, 0u32]).bool() {
                wanted = 1;
            }
        }
    }
    let flying = e.mem.u32(at + STATE) == 0;
    if level == wanted {
        return true;
    }
    match wanted {
        0 => {
            e.vcall(at, 0x240, &[]);
            true
        }
        1 if !flying => {
            e.vcall(at, 0x24c, &[]);
            true
        }
        _ => {
            // `this` is never null here; the exe still tests it.
            if at != 0 {
                e.vcall(at, 0x10, &args![1u32]);
            }
            false
        }
    }
}

/// The construction of the arrow's character controller and the calls that place it:
/// `004543c0` (a cell's world), `00c6da50` ... `00c6de10` (the construction record),
/// `00810550`, `0066ef20`, `00646660`, `00407860`, `008ac890`, `00810510`, `00857230`,
/// `00aa13e0`, `0056e950`, `008105c0`, `00810530`, `00931ed0`, `00810590`, `00810570`,
/// `00553300`, `008106b0`, `00525420`, `00810610`, `008105e0`, `00633c90`, `00810640`,
/// `005471e0` (a cell's water height), `0057b1d0` (set the controller's water height),
/// `00621ad0` (the controller's world), `00c70c90` (set it), `00810660` (the controller's
/// object), `00c6d7a0` (set it), `004bae00` (a world test), `00b6b910`, `005620e0` (set the
/// controller's position), `0070c440` (its filter) and `00c69f50` (update the world's position).
const CELL_WORLD: u32 = 0x0045_43c0;
const INFO_CONSTRUCT: u32 = 0x00c6_da50;
const INFO_SET_FLOAT: u32 = 0x0081_0550;
const SHAPE_STEP: u32 = 0x0066_ef20;
const BLEND: u32 = 0x0064_6660;
const INFO_SET_BLEND: u32 = 0x0040_7860;
const INFO_SET_NODE: u32 = 0x008a_c890;
const INFO_SET_POSITION: u32 = 0x0081_0510;
const INFO_SET_WORLD: u32 = 0x0085_7230;
const SHAPE_ALLOC: u32 = 0x00aa_13e0;
const SPHERE_SHAPE: u32 = 0x0056_e950;
const INFO_SET_SHAPE: u32 = 0x0081_05c0;
const INFO_SET_RADIUS: u32 = 0x0081_0530;
const SHOOTER_FILTER: u32 = 0x0093_1ed0;
const INFO_SET_LAYER: u32 = 0x0081_0590;
const INFO_SET_GROUP: u32 = 0x0081_0570;
const CONTROLLER_ALLOC: u32 = 0x0055_3300;
const CONTROLLER_SCALE: u32 = 0x0081_06b0;
const FLAG_GET: u32 = 0x0052_5420;
const CONTROLLER_SET_FLAG: u32 = 0x0081_0610;
const CONTROLLER_SET_OTHER: u32 = 0x0081_05e0;
const POINTER_BUILD: u32 = 0x0063_3c90;
const CONTROLLER_SET_OBJECT: u32 = 0x0081_0640;
const INFO_DESTRUCT: u32 = 0x00c6_de10;
const CELL_WATER_HEIGHT: u32 = 0x0054_71e0;
const SET_WATER_HEIGHT: u32 = 0x0057_b1d0;
const CONTROLLER_WORLD: u32 = 0x0062_1ad0;
const SET_CONTROLLER_WORLD: u32 = 0x00c7_0c90;
const CONTROLLER_OBJECT: u32 = 0x0081_0660;
const SET_CONTROLLER_OBJECT: u32 = 0x00c6_d7a0;
const WORLD_TEST: u32 = 0x004b_ae00;
const OBJECT_WAKE: u32 = 0x00b6_b910;
const SET_CONTROLLER_POSITION: u32 = 0x0056_20e0;
const CONTROLLER_FILTER: u32 = 0x0070_c440;
const UPDATE_POSITION: u32 = 0x00c6_9f50;

/// `float` 50.0 at `0101b268`, 0.1 at `0101e2bc`, the lowest at `01015f5c`; `double` 8.0 at
/// `010240b0`.
const FLOAT_FIFTY: u32 = 0x0101_b268;
const FLOAT_TENTH: u32 = 0x0101_e2bc;
const FLOAT_LOWEST: u32 = 0x0101_5f5c;
const DOUBLE_EIGHT: u32 = 0x0102_40b0;

// Typed from 008caea0
/// Gives the arrow its Havok character controller and puts it in its cell's world. Nothing
/// happens without a process or when the process level (`0045cd60`) is not 0. Without a
/// controller one is built (`008d10e0`, 0x660 bytes from `00553300`) from a construction record
/// (`00c6da50` ... `00c6de10` on the 0xD8-byte local) holding the arrow's 3D and position, the
/// cell's world, a sphere shape of radius 0.1 (`0056e950`), the collision layer of `shooter`'s
/// shape (`00931ed0`) or of [`cached_layer`], and with a `shooter` the value
/// `00646660(value, 50.0)`; the process is given it (slot 0x290, as an `NiPointer` built by
/// `00633c90`). Then the controller is placed: the cell's water height
/// (`TESObjectCELL::GetWaterHeight`) or `-FLT_MAX`, the world (`bhkCharacterController::SetWorld`),
/// the 3D (`SetNiObject`, wireframe and motion 4 when it changes), its position (8 higher when
/// the world changed) and the world's add (slot 0xD0) with the controller's layer.
pub fn place_controller(e: &mut Engine, this: Ptr, shooter: Ptr, value: f32) {
    let at = this.addr();
    let process = e.mem.u32(at + PROCESS);
    if process == 0 || typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) != 0 {
        return;
    }
    let mut controller = typed_call!(
        FAMILY,
        0x0093_06d0,
        super::mobile_object::char_controller(e, this)
    );
    let cell = e.call(PARENT_CELL, &args![this]).u32();
    let world = if cell == 0 {
        0
    } else {
        e.call(CELL_WORLD, &args![cell]).u32()
    };

    if controller == 0 {
        controller = e.with_stack(0xe0, |e, locals| {
            let info = locals.addr();
            let filter = info + 0xd8;
            e.call(INFO_CONSTRUCT, &args![info, 1u32]);
            e.call(INFO_SET_FLOAT, &args![info, 0.0f32]);
            if !shooter.is_null() {
                // The integer value is pushed only to reserve the stack slot that the blend
                // below overwrites.
                e.call(SHAPE_STEP, &args![shooter.addr() + 0xa4, 0xbu32]);
                let fifty = x87_quiet_bits(e.mem.u32(FLOAT_FIFTY));
                let blended = e
                    .call(BLEND, &args![x87_quiet(value), f32::from_bits(fifty)])
                    .f64();
                e.call(INFO_SET_BLEND, &args![info, x87_store32(blended)]);
            }
            let node = e.vcall(at, 0x1d0, &[]).u32();
            e.call(INFO_SET_NODE, &args![info, node]);
            let position = e.vcall(at, 0x1f4, &[]).u32();
            e.call(INFO_SET_POSITION, &args![info, position]);
            e.call(INFO_SET_WORLD, &args![info, world]);
            let block = e.call(SHAPE_ALLOC, &args![0x14u32]).u32();
            let shape = if block == 0 {
                0
            } else {
                let radius = x87_quiet_bits(e.mem.u32(FLOAT_TENTH));
                e.call(SPHERE_SHAPE, &args![block, radius, 1u32]).u32()
            };
            e.call(INFO_SET_SHAPE, &args![info, shape]);
            e.call(INFO_SET_RADIUS, &args![info, 0u32]);
            let layer = if !shooter.is_null() {
                let shape = e.call(SHOOTER_FILTER, &args![shooter, filter]).u32();
                e.call(FILTER_HIGH_HALF, &args![shape]).u32()
            } else {
                typed_call!(FAMILY, 0x008c_ddb0, cached_layer(e))
            };
            e.call(INFO_SET_LAYER, &args![info, 6u32, layer]);
            e.call(INFO_SET_GROUP, &args![info, 6u32]);
            let block = e.call(CONTROLLER_ALLOC, &args![0x660u32]).u32();
            let controller: u32 = if block == 0 {
                0
            } else {
                let listener = typed_call!(
                    FAMILY,
                    0x008d_10e0,
                    super::run_008d10e0::construct_listener(e, Ptr::new(block), info, this.addr())
                );
                listener.addr()
            };
            e.call(CONTROLLER_SCALE, &args![controller, 1.0f32]);
            let flag = e.call(FLAG_GET, &args![]).u8();
            e.call(CONTROLLER_SET_FLAG, &args![controller, u32::from(flag)]);
            e.call(CONTROLLER_SET_OTHER, &args![controller, 1u32]);
            // The process takes the controller as an `NiPointer` by value, built in its
            // argument slot.
            let pointer = e.with_stack(4, |e, slot| {
                e.call(POINTER_BUILD, &args![slot, controller]);
                e.mem.u32(slot.addr())
            });
            let process = e.mem.u32(at + PROCESS);
            e.vcall(process, 0x290, &args![pointer]);
            e.call(CONTROLLER_SET_OBJECT, &args![controller, this]);
            e.call(INFO_DESTRUCT, &args![info]);
            controller
        });
    }

    if controller == 0 {
        return;
    }
    if cell != 0 && world != 0 {
        let height = e.call(CELL_WATER_HEIGHT, &args![cell]).f64();
        e.call(SET_WATER_HEIGHT, &args![controller, x87_store32(height)]);
    } else {
        let lowest = x87_quiet_bits(e.mem.u32(FLOAT_LOWEST));
        e.call(SET_WATER_HEIGHT, &args![controller, lowest]);
    }
    let old_world = e.call(CONTROLLER_WORLD, &args![controller]).u32();
    e.call(SET_CONTROLLER_WORLD, &args![controller, world]);
    let node = e.vcall(at, 0x1d0, &[]).u32();
    let current = e.call(CONTROLLER_OBJECT, &args![controller]).u32();
    let mut moved = true;
    if current != node {
        e.call(SET_CONTROLLER_OBJECT, &args![controller, node]);
        if world != 0 && e.call(WORLD_TEST, &args![world]).bool() {
            e.vcall(controller, 0xd0, &args![0u32]);
            let object = e.call(CONTROLLER_OBJECT, &args![controller]).u32();
            e.call(OBJECT_WAKE, &args![object, 1u32]);
        }
        e.call(SET_MOTION, &args![node, 4u32, 1u32, 0u32, 1u32]);
        moved = true;
    }
    // The position (EBP-0x130) and the filter word (EBP-0x134).
    e.with_stack(0x10, |e, locals| {
        let position = locals.addr();
        let filter = position + 0xc;
        let source = e.vcall(at, 0x1f4, &[]).u32();
        copy_words(e, position, source, 3);
        if old_world != world {
            if old_world != 0 {
                e.call(REMOVE_OBJECTS, &args![node, 1u32, 0u32]);
            }
            let z = x87_load32(e.mem.u32(position + 8));
            let eight = e.mem.f64(DOUBLE_EIGHT);
            e.mem.set_u32(position + 8, x87_store32(x87_add(z, eight)));
            moved = true;
        }
        if world == 0 {
            return;
        }
        e.call(SET_CONTROLLER_POSITION, &args![controller, position]);
        // `moved` is set on every path above, so the exe's branch to
        // `bhkWorld::UpdatePosition` below never runs; it is kept as the exe has it.
        if moved {
            e.call(CONTROLLER_FILTER, &args![controller, filter]);
            let layer = e.call(FILTER_HIGH_HALF, &args![filter]).u32();
            e.vcall(world, 0xd0, &args![node, 1u32, 0u32, layer, 0u32]);
        } else {
            e.call(UPDATE_POSITION, &args![node, 1u32, 0u32]);
        }
    });
}

/// The arrow's update fields: age, fade alpha, water speed.
const FADE_ALPHA: u32 = 0x90;
const AGE: u32 = 0x94;
const WATER_SPEED: u32 = 0xa0;
const DAMAGE: u32 = 0x9c;

/// `double` 3.0 at `01021928`; the age-limit setting `011ce684`.
const DOUBLE_THREE: u32 = 0x0102_1928;
const SETTING_AGE_LIMIT: u32 = 0x011c_e684;

/// `00810a80` (the controller's water height), `004587d0` (a float helper), `00a59400` (angles
/// from a matrix), `00a59660` (a matrix from angles), `004b54c0` (`asin`), `0043c490` (a node's
/// location) and `00b6bb30` (an alpha setter).
const CONTROLLER_WATER: u32 = 0x0081_0a80;
const FLOAT_HELPER: u32 = 0x0045_87d0;
const MATRIX_ANGLES: u32 = 0x00a5_9400;
const ANGLES_MATRIX: u32 = 0x00a5_9660;
const ASIN: u32 = 0x004b_54c0;
const NODE_LOCATION: u32 = 0x0043_c490;
const SET_ALPHA: u32 = 0x00b6_bb30;
/// `006a9540`: the node's rotation matrix.
const NODE_ROTATION_MATRIX: u32 = 0x006a_9540;
/// `00457990`: the length of a vector (ST0).
const POINT_LENGTH: u32 = 0x0045_7990;

// Typed from 008cb3c0
/// The arrow's update for `seconds`. A pending load-game finish runs first (slot 0x6C with
/// `iLoadGameFlags`, then `0085f750` on the save/load game) unless the record says it hit
/// something whose 3D is not loaded. With `seconds >= 0` the age grows and passing the age
/// setting makes the state 3; a test on the arrow (`00440d80`) ends the update there. Flying
/// with a controller (state 0): the move (slot 0x250 with the velocity `(0, speed * seconds,
/// 0)` and 0xF), the slowdown under water (speed, damage and the controller's scale by
/// `(water - seconds) / water`; below 0.5 the record becomes type 4 and [`apply_collision`]
/// runs), a new state from a collision ([`apply_collision`]; 3 stays 3, the rest become 2, and
/// the arrow moves to the 3D's location), else the 3D follows the position and points along
/// the motion (`DeltaS`, pitch `-asin(dz / |DeltaS|)`). In state 2 a stuck arrow follows the
/// actor it hit (or is dropped, slot 0xC4, when that actor's 3D or cell is gone); in state 3 it
/// fades out over three seconds and is dropped at zero. Last the 3D is updated (`0043d410`,
/// `00a59c60`).
pub fn update(e: &mut Engine, this: Ptr, seconds: f32) {
    let at = this.addr();
    let seconds_bits = seconds.to_bits();
    if e.mem.u8(at + NEEDS_FINISH_INIT_LOAD_GAME) != 0 {
        let mut finish = true;
        let record = e.mem.u32(at + COLLISION);
        if record != 0 {
            let kind = e.mem.u32(record + COLLISION_TYPE);
            if (kind == 1 || kind == 0) && e.mem.u32(record + COLLISION_COLLIDEE) != 0 {
                let collidee = e.mem.u32(e.mem.u32(at + COLLISION) + COLLISION_COLLIDEE);
                if e.call(REFERENCE_3D, &args![collidee]).u32() == 0 {
                    finish = false;
                }
            }
        }
        if finish {
            e.mem.set_u8(at + NEEDS_FINISH_INIT_LOAD_GAME, 0);
            let flags = e.mem.u32(at + LOAD_GAME_FLAGS);
            e.vcall(at, 0x6c, &args![flags, 0u32]);
            let save_load_game = e.mem.u32(SAVE_LOAD_GAME);
            e.call(0x0085_f750, &args![save_load_game]);
        }
    }
    let node = e.vcall(at, 0x1d0, &[]).u32();
    // `FCOMP 0.0; TEST AH,1; JNZ`: below zero or unordered skips to the end.
    if x87_load32(seconds_bits) >= e.mem.f64(DOUBLE_ZERO) {
        let age = x87_add(x87_load32(e.mem.u32(at + AGE)), x87_m32(seconds_bits));
        e.mem.set_u32(at + AGE, x87_store32(age));
        let limit = e.call(SETTING_VALUE, &args![SETTING_AGE_LIMIT]).u32();
        if x87_load32(e.mem.u32(limit)) < x87_load32(e.mem.u32(at + AGE)) {
            e.mem.set_u32(at + STATE, 3);
        }
        if typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, this)) {
            return;
        }
        if e.mem.u32(at + STATE) == 0
            && typed_call!(
                FAMILY,
                0x0093_06d0,
                super::mobile_object::char_controller(e, this)
            ) != 0
        {
            if update_flight(e, this, node, seconds_bits) {
                return;
            }
        } else if e.mem.u32(at + STATE) == 2 && e.mem.u32(at + COLLISION) != 0 {
            follow_collidee(e, this, node);
        } else if e.mem.u32(at + STATE) == 3 {
            let step = x87_div(x87_load32(seconds_bits), e.mem.f64(DOUBLE_THREE));
            let alpha = x87_sub(x87_m32(e.mem.u32(at + FADE_ALPHA)), step);
            e.mem.set_u32(at + FADE_ALPHA, x87_store32(alpha));
            // `TEST AH,0x41; JP`: zero or below (not unordered) clears it.
            if x87_load32(e.mem.u32(at + FADE_ALPHA)) <= e.mem.f64(DOUBLE_ZERO) {
                e.mem.set_u32(at + FADE_ALPHA, 0.0f32.to_bits());
                e.vcall(at, 0xc4, &args![1u32]);
            }
            if node != 0 {
                let alpha = x87_quiet_bits(e.mem.u32(at + FADE_ALPHA));
                e.call(SET_ALPHA, &args![node, alpha]);
            }
        }
    }
    if node != 0 {
        e.with_stack(0x10, |e, update| {
            let seconds = x87_quiet_bits(seconds_bits);
            e.call(UPDATE_DATA, &args![update, seconds, 1u32, 0u32]);
            e.call(NODE_UPDATE, &args![node, update]);
        });
    }
}

/// The flying part of [`update`] (state 0 with a controller). Returns whether the update ends
/// there (a collision changed the state).
fn update_flight(e: &mut Engine, this: Ptr, node: u32, seconds_bits: u32) -> bool {
    let at = this.addr();
    e.with_stack(0x90, |e, frame| {
        let local = |offset: u32| frame.addr() + 0x90 - offset;
        let velocity = local(0x20);
        let start = local(0x14);
        let position = local(0x2c);
        let rotation = local(0x5c);
        let first_angle = local(0x64);
        let pitch = local(0x38);
        let last_angle = local(0x6c);
        let difference = local(0x8c);

        let step = x87_mul(x87_load32(e.mem.u32(at + SPEED)), x87_m32(seconds_bits));
        let step = x87_store32(step);
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, velocity, 0.0f32, step, 0.0f32)
        );
        let source = e.vcall(at, 0x1f4, &[]).u32();
        copy_words(e, start, source, 3);
        let controller = typed_call!(
            FAMILY,
            0x0093_06d0,
            super::mobile_object::char_controller(e, this)
        );
        let level = e.call(CONTROLLER_WATER, &args![controller]).f64();
        let height = e.call(FLOAT_HELPER, &args![x87_store32(level)]).f64();
        let source = e.vcall(at, 0x1f4, &[]).u32();
        // `TEST AH,0x41; JP`: at or below the water height.
        if x87_load32(e.mem.u32(source + 8)) <= height {
            let spent = x87_mul(x87_load32(seconds_bits), 1.0);
            let water = e.mem.u32(at + WATER_SPEED);
            let left = x87_sub(x87_m32(water), spent);
            let factor = x87_store32(x87_div(left, x87_m32(water)));
            let speed = x87_mul(x87_load32(e.mem.u32(at + SPEED)), x87_m32(factor));
            e.mem.set_u32(at + SPEED, x87_store32(speed));
            let damage = x87_mul(x87_load32(e.mem.u32(at + DAMAGE)), x87_m32(factor));
            e.mem.set_u32(at + DAMAGE, x87_store32(damage));
            let controller = typed_call!(
                FAMILY,
                0x0093_06d0,
                super::mobile_object::char_controller(e, this)
            );
            e.call(CONTROLLER_SCALE, &args![controller, x87_quiet_bits(factor)]);
            let spent = x87_mul(x87_load32(seconds_bits), 1.0);
            let water = x87_sub(x87_m32(e.mem.u32(at + WATER_SPEED)), spent);
            e.mem.set_u32(at + WATER_SPEED, x87_store32(water));
            if x87_load32(e.mem.u32(at + WATER_SPEED)) < e.mem.f64(DOUBLE_HALF) {
                typed_call!(FAMILY, 0x008c_cfb0, fall(e, this, Ptr::new(0u32)));
                typed_call!(FAMILY, 0x008c_d210, apply_collision(e, this));
            }
        }
        let seconds = x87_quiet_bits(seconds_bits);
        e.vcall(at, 0x250, &args![seconds, velocity, 0xfu32]);
        if e.mem.u32(at + STATE) != 0 {
            let next = u32::from(e.mem.u32(at + STATE) == 3) + 2;
            if typed_call!(FAMILY, 0x008c_d210, apply_collision(e, this)) {
                if node != 0 {
                    let location = e.call(NODE_LOCATION, &args![node]).u32();
                    e.call(SET_LOCATION_ON_REFERENCE, &args![this, location]);
                }
                e.mem.set_u32(at + STATE, next);
                return true;
            }
        }
        let source = e.vcall(at, 0x1f4, &[]).u32();
        copy_words(e, position, source, 3);
        if node != 0 {
            e.call(NODE_SET_TRANSLATE, &args![node, position]);
            let current = e.call(NODE_ROTATION_MATRIX, &args![node]).u32();
            copy_words(e, rotation, current, 9);
            e.call(
                MATRIX_ANGLES,
                &args![rotation, first_angle, pitch, last_angle],
            );
            let moved = e
                .call(POINT_SUBTRACT, &args![position, difference, start])
                .u32();
            copy_words(e, at + DELTA, moved, 3);
            let rise = x87_quiet_bits(e.mem.u32(at + DELTA + 8));
            let length = e.call(POINT_LENGTH, &args![at + DELTA]).f64();
            let length = x87_store32(length);
            let sine = x87_store32(x87_div(x87_load32(rise), x87_m32(length)));
            let angle = e.call(ASIN, &args![x87_quiet_bits(sine)]).f64();
            e.mem.set_u32(pitch, x87_store32(-angle));
            let first = x87_quiet_bits(e.mem.u32(first_angle));
            let second = x87_quiet_bits(e.mem.u32(pitch));
            let last = x87_quiet_bits(e.mem.u32(last_angle));
            e.call(ANGLES_MATRIX, &args![rotation, first, second, last]);
            e.call(NODE_SET_ROTATE, &args![node, rotation]);
        }
        false
    })
}

/// State 2 of [`update`]: the arrow stuck in what it hit.
fn follow_collidee(e: &mut Engine, this: Ptr, node: u32) {
    let at = this.addr();
    let kind = e.mem.u32(e.mem.u32(at + COLLISION) + COLLISION_TYPE);
    if node != 0 && kind == 0 {
        let location = e.call(0x0045_bb80, &args![node]).u32();
        e.call(SET_LOCATION_ON_REFERENCE, &args![this, location]);
        let mut cell = 0;
        let collidee = e.mem.u32(e.mem.u32(at + COLLISION) + COLLISION_COLLIDEE);
        if collidee != 0 {
            let collidee = e.mem.u32(e.mem.u32(at + COLLISION) + COLLISION_COLLIDEE);
            cell = e.call(PARENT_CELL, &args![collidee]).u32();
        }
        if cell != e.call(PARENT_CELL, &args![this]).u32() {
            if cell == 0 {
                e.vcall(at, 0xc4, &args![1u32]);
            } else {
                e.call(0x0096_e870, &args![PROCESS_LISTS, this]);
            }
        }
    }
    if node != 0 && kind == 1 {
        let record = e.mem.u32(at + COLLISION);
        let gone = record == 0 || {
            let collidee = e.mem.u32(record + COLLISION_COLLIDEE);
            collidee == 0 || {
                let collidee = e.mem.u32(e.mem.u32(at + COLLISION) + COLLISION_COLLIDEE);
                e.call(REFERENCE_3D, &args![collidee]).u32() == 0
            }
        };
        if gone {
            e.vcall(at, 0xc4, &args![1u32]);
        }
    }
}

/// `float` 24.0 at `0104e0e8`; `TES` (`011dea10`); `00457880` (`TES`'s material kind at a
/// point) and `008cfad0` (the hit sound).
const FLOAT_TWENTY_FOUR: u32 = 0x0104_e0e8;
const MATERIAL_KIND: u32 = 0x0045_7880;
const HIT_SOUND: u32 = 0x008c_fad0;
/// `008d0600` (a process told of a hit), `009ee040` and `004f9bf0` (item getters),
/// `00815870` (`MagicCaster::ReleaseCast`) and `007af430` (the arrow's item).
const PROCESS_TOLD: u32 = 0x008d_0600;
const GET_ITEM_A: u32 = 0x009e_e040;
const GET_ITEM_B: u32 = 0x004f_9bf0;
const RELEASE_CAST: u32 = 0x0081_5870;

// Typed from 008cc740
/// The arrow hits the ground or a static at `point` (surface `normal`): a new record of type 2
/// whose point is `point` plus 24 units along the normalized `DeltaS`, identity rotation and the
/// controller's velocity; a kind at `point` that the exe's byte map sends there (`00457880` on
/// `TES`) also takes the bounce path ([`bounce`]). State 1, the hit sound ([`HIT_SOUND`] with the
/// velocity's length), the shooter's process told ([`PROCESS_TOLD`]), and for each of the
/// arrow's enchantment ([`word_at_a8`], its effects at +0x18), `009ee040`'s (+0x30) and
/// `004f9bf0`'s (+0x18) the shooter's magic caster (+0x88) casts it at the item (slots 0x40, 0x48,
/// [`RELEASE_CAST`]). With an enchantment the arrow then drops (`008cc6d0(3)`).
pub fn hit_ground_record(e: &mut Engine, this: Ptr, point: Ptr, normal: Ptr) {
    let at = this.addr();
    new_collision(e, this);
    e.with_stack(0x18, |e, locals| {
        let direction = locals.addr();
        let sum = direction + 0xc;
        copy_words(e, direction, at + DELTA, 3);
        e.call(NORMALIZE, &args![direction]);
        let length = x87_quiet_bits(e.mem.u32(FLOAT_TWENTY_FOUR));
        e.call(0x0043_9180, &args![direction, length]);
        let record = e.mem.u32(at + COLLISION);
        e.mem.set_u32(record + COLLISION_TYPE, 2);
        let record = e.mem.u32(at + COLLISION);
        e.mem.set_u32(record + COLLISION_CLOSEST_OBJECT, 0);
        let record = e.mem.u32(at + COLLISION);
        e.mem.set_u32(record + COLLISION_COLLIDEE, 0);
        let record = e.mem.u32(at + COLLISION);
        copy_words(e, record + COLLISION_NORMAL, normal.addr(), 3);
        let moved = e.call(0x0043_9e90, &args![point, sum, direction]).u32();
        let record = e.mem.u32(at + COLLISION);
        copy_words(e, record + COLLISION_POINT, moved, 3);
    });
    let record = e.mem.u32(at + COLLISION);
    copy_words(e, record + COLLISION_ROTATION, IDENTITY_ROTATION, 9);
    let record = e.mem.u32(at + COLLISION);
    copy_words(e, record + COLLISION_VELOCITY, ZERO_POINT, 3);
    take_controller_velocity(e, this);
    let tes = e.mem.u32(TES);
    let kind = e.call(MATERIAL_KIND, &args![tes, point]).u32();
    if takes_bounce_path(kind) {
        typed_call!(FAMILY, 0x008c_cce0, bounce(e, this, point, normal));
    }
    e.mem.set_u32(at + STATE, 1);
    let velocity = e.mem.u32(at + COLLISION) + COLLISION_VELOCITY;
    let speed = e.call(POINT_LENGTH, &args![velocity]).f64();
    let mut sound = vec![at, x87_store32(speed)];
    for i in 0..3 {
        sound.push(e.mem.u32(point.addr() + 4 * i));
    }
    sound.push(0);
    sound.push(kind);
    e.call(HIT_SOUND, &sound);
    let shooter = e.mem.u32(at + SHOOTER);
    if shooter != 0 && e.vcall(shooter, 0x428, &[]).u32() != 0 {
        let shooter = e.mem.u32(at + SHOOTER);
        let process = e.vcall(shooter, 0x428, &[]).u32();
        e.call(PROCESS_TOLD, &args![process, point, 0u32]);
    }
    if e.mem.u32(at + SHOOTER) != 0 {
        if typed_call!(FAMILY, 0x008c_dd90, word_at_a8(e, this)) != 0 {
            let item = typed_call!(FAMILY, 0x008c_dd90, word_at_a8(e, this));
            cast_on_hit(e, this, if item == 0 { 0 } else { item + 0x18 });
        }
        if e.call(GET_ITEM_A, &args![this]).u32() != 0 {
            let item = e.call(GET_ITEM_A, &args![this]).u32();
            cast_on_hit(e, this, if item == 0 { 0 } else { item + 0x30 });
        }
        if e.call(GET_ITEM_B, &args![this]).u32() != 0 {
            let item = e.call(GET_ITEM_B, &args![this]).u32();
            cast_on_hit(e, this, if item == 0 { 0 } else { item + 0x18 });
        }
    }
    if typed_call!(FAMILY, 0x008c_dd90, word_at_a8(e, this)) != 0 {
        typed_call!(FAMILY, 0x008c_c6d0, set_word_8c(e, this, 3));
    }
}

/// One cast of [`hit_ground_record`]: on the shooter's magic caster (`+0x88`), slot 0x40 with
/// `spell`, slot 0x48 with 0, then [`RELEASE_CAST`] with the arrow's item (`007af430`).
fn cast_on_hit(e: &mut Engine, this: Ptr, spell: u32) {
    let caster = e.mem.u32(this.addr() + SHOOTER) + 0x88;
    e.vcall(caster, 0x40, &args![spell]);
    let caster = e.mem.u32(this.addr() + SHOOTER) + 0x88;
    e.vcall(caster, 0x48, &args![0u32]);
    let item = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
    let caster = e.mem.u32(this.addr() + SHOOTER) + 0x88;
    e.call(RELEASE_CAST, &args![caster, item]);
}

/// `float` 512.0, 2.0, 200.0, 18.0 at `010231a0`, `010162c0`, `0102226c`, `01047224`; `double`
/// 18.0 and 2.0 at `010356f0`, `01011590`; `float` -1024.0 at `01085c58`.
const FLOAT_512: u32 = 0x0102_31a0;
const FLOAT_200: u32 = 0x0102_226c;
const FLOAT_EIGHTEEN: u32 = 0x0104_7224;
const DOUBLE_EIGHTEEN: u32 = 0x0103_56f0;
const FLOAT_MINUS_1024: u32 = 0x0108_5c58;
/// The settings the actor hit reads: the impulse (`011cf624`) and the chance of keeping the
/// arrow (`011cf510`, read as an integer through `0043d4d0`).
const SETTING_IMPULSE: u32 = 0x011c_f624;
const SETTING_KEEP_CHANCE: u32 = 0x011c_f510;
const SETTING_INT_VALUE: u32 = 0x0043_d4d0;
/// `00493bb0` (a reference test), `008a5300` (an actor hit), `005d43c0` and `005ac750`
/// (the hit's item and actor), `00950bb0` (the player's 3D), `004a0c90`, `00524ac0`,
/// `0043f8d0` (a matrix product), `00439f50` (a matrix from a heading and a pitch),
/// `0053d280` (scale a vector), `00894d60` (a block test), `009a6ae0` (a point test),
/// `00436aa0` (a reference's position), `006240d0`, `004a3e00`, `008a50f0`, `008a50d0`
/// (the pick record), `00c7ff40` and `00c806b0` (two world searches), `004ae750` and
/// `004b5a20` (an object of a body), `0043b610` (a
/// collision object's body), `004ae6a0` (a body's material), `006205a0` (its kind),
/// `0064 66e0` (an impulse), `00cb9650` (release a node's force), `004a0c10` and
/// `0062b660` (push).
const REFERENCE_TEST: u32 = 0x0049_3bb0;
const ACTOR_HIT: u32 = 0x008a_5300;
const HIT_ITEM: u32 = 0x005d_43c0;
const HIT_ACTOR: u32 = 0x005a_c750;
const PLAYER_3D: u32 = 0x0095_0bb0;
const ANGLE_SET: u32 = 0x004a_0c90;
const PITCH_SET: u32 = 0x0052_4ac0;
const MATRIX_PRODUCT: u32 = 0x0043_f8d0;
const ORIENTATION: u32 = 0x0043_9f50;
const SCALE_VECTOR: u32 = 0x0053_d280;
const BLOCK_TEST: u32 = 0x0089_4d60;
const POINT_TEST: u32 = 0x009a_6ae0;
const REFERENCE_POSITION: u32 = 0x0043_6aa0;
const PICK_CONSTRUCT: u32 = 0x0062_40d0;
const VECTOR_FROM_POINT: u32 = 0x004a_3e00;
const PICK_SET_FROM: u32 = 0x008a_50f0;
const PICK_SET_RADIUS: u32 = 0x008a_50d0;
const PICK_BLOCKED: u32 = 0x00c7_ff40;
const PICK_ALIVE: u32 = 0x00c8_06b0;
const BODY_OBJECT: u32 = 0x004a_e750;
const OBJECT_OWNER: u32 = 0x004b_5a20;
const CLOSEST_BODY: u32 = 0x0043_b610;
const BODY_MATERIAL: u32 = 0x004a_e6a0;
const MATERIAL_KIND_OF: u32 = 0x0062_05a0;
const IMPULSE: u32 = 0x0064_66e0;
const RELEASE_FORCE: u32 = 0x00cb_9650;
const FORWARD_NORMALIZE: u32 = 0x004a_0c10;
const PUSH_BODY: u32 = 0x0062_b660;
/// The arrow's item (`007af430`, a leaf) and the actor process getter `008d8520` (a leaf).
/// The word at +0x20 of the arrow is the item form.
/// `00487f50`: a random number.
const RANDOM: u32 = 0x0048_7f50;

// Typed from 008cba30
/// The arrow hits `target` at `point` (surface `normal`): a new collision record of type 0
/// (point, normal, identity rotation, the controller's velocity) and state 1. With a `target`:
/// the shooter's process hears of it, the target is recorded and told; when the shooter is the
/// player (or `00493bb0` holds for it), the target's slot 0x22C (with 0) answers false and then
/// true, and slot 0x21C is false or slot 0x38C true, the target's 3D is pushed with
/// `006466e0(impulse setting, 1)` from 1024 units behind the arrow along its forward axis.
/// Then a ray (`008cfbc0`, 9 words) from 512 units behind the arrow along its heading (slot
/// 0x2BC) and pitch (`00931d70`) finds a node of the target's 3D: the record gets the point 18
/// units deeper and the rotation in that node's space, and the node's collision body is kept.
/// When nothing was found, or `00894d60`, the target's process and `009a6ae0` hold and the point
/// is at or above the target's position plus half its height (`008853a0`), a second search
/// (`00c7ff40` with 7 in the latter case, else `00c806b0` with a 200-unit pick at `point`)
/// gives the node; without one the arrow falls and stops. A found body takes the hit
/// (`008d0020`). A kind (`006205a0` of the node's body's `004ae6a0`) that the exe's byte map
/// sends there makes the arrow bounce; when slot 0x21C holds and slot 0x38C does not, the arrow
/// falls and drops (`008cc6d0(3)`); otherwise, without an enchantment, `00487f50() % 100` below
/// the keep-chance setting gives the target the arrow's item (slot 0x190 with it, 0, 1) and
/// sets `bAddedToInventory`.
pub fn hit_target(e: &mut Engine, this: Ptr, point: Ptr, normal: Ptr, target: Ptr) {
    let at = this.addr();
    let record = new_collision(e, this);
    e.mem.set_u32(record + COLLISION_TYPE, 0);
    let record = e.mem.u32(at + COLLISION);
    e.mem.set_u32(record + COLLISION_CLOSEST_OBJECT, 0);
    let record = e.mem.u32(at + COLLISION);
    e.mem.set_u32(record + COLLISION_COLLIDEE, 0);
    let record = e.mem.u32(at + COLLISION);
    copy_words(e, record + COLLISION_NORMAL, normal.addr(), 3);
    let record = e.mem.u32(at + COLLISION);
    copy_words(e, record + COLLISION_POINT, point.addr(), 3);
    let record = e.mem.u32(at + COLLISION);
    copy_words(e, record + COLLISION_ROTATION, IDENTITY_ROTATION, 9);
    let record = e.mem.u32(at + COLLISION);
    copy_words(e, record + COLLISION_VELOCITY, ZERO_POINT, 3);
    take_controller_velocity(e, this);
    e.mem.set_u32(at + STATE, 1);
    if target.is_null() {
        return;
    }
    e.with_stack(0x320, |e, frame| {
        let local = |offset: u32| frame.addr() + 0x320 - offset;
        actor_hit(e, this, point, normal, target, &local);
    });
}

/// The part of [`hit_target`] after the record is built (`target` not null); `local(n)` is the
/// address of the exe's `EBP - n`.
fn actor_hit(
    e: &mut Engine,
    this: Ptr,
    point: Ptr,
    normal: Ptr,
    target: Ptr,
    local: &dyn Fn(u32) -> u32,
) {
    let at = this.addr();
    let target_at = target.addr();
    let node = e.vcall(at, 0x1d0, &[]).u32();
    let shooter = e.mem.u32(at + SHOOTER);
    if shooter != 0 && e.vcall(shooter, 0x428, &[]).u32() != 0 {
        let position = e.vcall(target_at, 0x1f4, &[]).u32();
        let shooter = e.mem.u32(at + SHOOTER);
        let process = e.vcall(shooter, 0x428, &[]).u32();
        e.call(PROCESS_TOLD, &args![process, position, 1u32]);
    }
    let record = e.mem.u32(at + COLLISION);
    e.mem.set_u32(record + COLLISION_COLLIDEE, target_at);
    e.call(ACTOR_HIT, &args![target]);
    let collidee = e.mem.u32(e.mem.u32(at + COLLISION) + COLLISION_COLLIDEE);
    let collidee_word = e.call(HIT_ITEM, &args![collidee]).u32();
    let item = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
    e.call(HIT_ACTOR, &args![item, collidee_word, 0x100u32]);

    let shooter = e.mem.u32(at + SHOOTER);
    if shooter != 0
        && (shooter == e.mem.u32(PLAYER) || e.call(REFERENCE_TEST, &args![shooter]).bool())
        && !e.vcall(target_at, 0x22c, &args![0u32]).bool()
        && e.vcall(target_at, 0x22c, &args![0u32]).bool()
        && (!e.vcall(target_at, 0x21c, &[]).bool() || e.vcall(target_at, 0x38c, &[]).bool())
    {
        let target_node = e.call(REFERENCE_3D, &args![target]).u32();
        if target_node != 0 {
            push_target(e, this, node, target_node, local);
        }
    }

    let mut body = 0u32;
    let player = e.mem.u32(PLAYER);
    let ray_root = if target_at == player {
        e.call(PLAYER_3D, &args![player, 0u32]).u32()
    } else {
        e.call(REFERENCE_3D, &args![target]).u32()
    };
    let distance = local(0xcc);
    e.mem
        .set_u32(distance, x87_quiet_bits(e.mem.u32(FLOAT_512)));
    let direction = local(0xd8);
    let heading = local(0xfc);
    let pitch = local(0x120);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, direction));
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, heading));
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, pitch));
    let angle = e.vcall(at, 0x2bc, &args![0u32]).f64();
    e.call(ANGLE_SET, &args![heading, x87_store32(angle)]);
    let looking = e.call(0x0093_1d70, &args![this]).f64();
    e.call(PITCH_SET, &args![pitch, x87_store32(looking)]);
    let product = e
        .call(MATRIX_PRODUCT, &args![heading, local(0x144), pitch])
        .u32();
    copy_words(e, heading, product, 9);
    e.call(ORIENTATION, &args![heading, 1u32, direction]);
    e.call(NORMALIZE, &args![direction]);
    let two = x87_quiet_bits(e.mem.u32(FLOAT_TWO));
    let reach = x87_quiet_bits(e.mem.u32(distance));
    let ahead = e
        .call(POINT_SCALE, &args![direction, local(0x15c), reach])
        .u32();
    let back = e.call(SCALE_VECTOR, &args![ahead, local(0x150), two]).u32();
    let position = e.vcall(at, 0x1f4, &[]).u32();
    let start = local(0x168);
    e.call(POINT_SUBTRACT, &args![position, start, back]);

    let mut found = false;
    let alive = !e.vcall(target_at, 0x22c, &args![1u32]).bool();
    let target_node = e.vcall(target_at, 0x1d0, &[]).u32();
    let mut ray = vec![target_node];
    for i in 0..3 {
        ray.push(e.mem.u32(start + 4 * i));
    }
    for i in 0..3 {
        ray.push(e.mem.u32(direction + 4 * i));
    }
    ray.push(distance);
    ray.push(u32::from(alive));
    let mut bone = e.call(0x008c_fbc0, &ray).u32();
    if bone != 0 {
        let depth = x87_add(x87_load32(e.mem.u32(distance)), e.mem.f64(DOUBLE_EIGHTEEN));
        let depth = x87_store32(depth);
        e.call(
            POINT_SCALE,
            &args![direction, local(0x180), x87_quiet_bits(depth)],
        );
        place_on_bone(
            e,
            this,
            node,
            bone,
            Some(start),
            local(0x180),
            local,
            BoneLocals::FIRST,
        );
        let object = e.call(FIND_FIRST_COLLISION_OBJECT, &args![bone]).u32();
        if object != 0 {
            body = e.call(COLLISION_OBJECT_BODY, &args![object]).u32();
        }
        found = true;
    }

    let mut blocked = false;
    if e.call(BLOCK_TEST, &args![target]).bool()
        && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, target)) != 0
        && e.call(POINT_TEST, &args![target, this, 0u32]).bool()
    {
        let source = e.call(REFERENCE_POSITION, &args![target]).u32();
        let feet = local(0x228);
        copy_words(e, feet, source, 3);
        let height = e.call(0x0088_53a0, &args![target]).f64();
        let half = x87_div(height, e.mem.f64(DOUBLE_TWO));
        let top = x87_store32(x87_add(half, x87_m32(e.mem.u32(feet + 8))));
        // `FCOMPP; TEST AH,1; JNZ`: the point's height at or above the middle (not unordered)
        // marks it blocked.
        if x87_load32(e.mem.u32(point.addr() + 8)) >= x87_load32(top) {
            blocked = true;
        }
    }

    if !found || blocked {
        let pick = local(0x240);
        let from = local(0x250);
        e.call(PICK_CONSTRUCT, &args![pick]);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, from));
        e.call(VECTOR_FROM_POINT, &args![from, point]);
        e.call(PICK_SET_FROM, &args![pick, from]);
        let radius = x87_quiet_bits(e.mem.u32(FLOAT_200));
        e.call(PICK_SET_RADIUS, &args![pick, radius]);
        let picked = if blocked {
            e.call(PICK_BLOCKED, &args![ray_root, 7u32]).u32()
        } else {
            let alive = !e.vcall(target_at, 0x22c, &args![1u32]).bool();
            e.call(PICK_ALIVE, &args![ray_root, pick, u32::from(alive)])
                .u32()
        };
        if picked != 0 {
            body = picked;
            let object = e.call(BODY_OBJECT, &args![body]).u32();
            let owner = e.call(OBJECT_OWNER, &args![object]).u32();
            if owner != 0 {
                bone = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, owner));
                let depth = x87_quiet_bits(e.mem.u32(FLOAT_EIGHTEEN));
                e.call(POINT_SCALE, &args![direction, local(0x264), depth]);
                place_on_bone(
                    e,
                    this,
                    node,
                    bone,
                    None,
                    local(0x264),
                    local,
                    BoneLocals::SECOND,
                );
            }
        }
        if e.mem
            .u32(e.mem.u32(at + COLLISION) + COLLISION_CLOSEST_OBJECT)
            == 0
        {
            typed_call!(FAMILY, 0x008c_cfb0, fall(e, this, target));
            return;
        }
    }

    if body != 0 {
        let rotation = e.call(NODE_ROTATION, &args![node]).u32();
        let forward = e
            .call(
                MATRIX_TIMES_POINT,
                &args![rotation, local(0x304), FORWARD_AXIS],
            )
            .u32();
        let mut words = Vec::with_capacity(7);
        for i in 0..3 {
            words.push(e.mem.u32(point.addr() + 4 * i));
        }
        for i in 0..3 {
            words.push(e.mem.u32(forward + 4 * i));
        }
        words.push(body);
        let mut hit = vec![at];
        hit.extend(words);
        e.call(0x008d_0020, &hit);
    }

    let closest = e
        .mem
        .u32(e.mem.u32(at + COLLISION) + COLLISION_CLOSEST_OBJECT);
    if closest != 0 {
        let closest = e
            .mem
            .u32(e.mem.u32(at + COLLISION) + COLLISION_CLOSEST_OBJECT);
        let object = e.call(CLOSEST_BODY, &args![closest]).u32();
        let rigid = if object == 0 {
            0
        } else {
            e.call(COLLISION_OBJECT_BODY, &args![object]).u32()
        };
        let material = if rigid == 0 {
            0
        } else {
            e.call(BODY_MATERIAL, &args![rigid]).u32()
        };
        if material != 0 {
            let kind = e.call(MATERIAL_KIND_OF, &args![material]).u32();
            if takes_bounce_path(kind) {
                typed_call!(FAMILY, 0x008c_cce0, bounce(e, this, point, normal));
                return;
            }
        }
    }

    if e.vcall(target_at, 0x21c, &[]).bool() && !e.vcall(target_at, 0x38c, &[]).bool() {
        typed_call!(FAMILY, 0x008c_cfb0, fall(e, this, target));
        typed_call!(FAMILY, 0x008c_c6d0, set_word_8c(e, this, 3));
        return;
    }
    if typed_call!(FAMILY, 0x008c_dd90, word_at_a8(e, this)) == 0 {
        let roll = e.call(RANDOM, &[]).u32() % 100;
        let chance = e.call(SETTING_INT_VALUE, &args![SETTING_KEEP_CHANCE]).u32();
        if roll < e.mem.u32(chance) {
            let item = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
            e.vcall(target_at, 0x190, &args![item, 0u32, 1u32]);
            e.mem.set_u8(at + ADDED_TO_INVENTORY, 1);
        }
    }
}

/// The locals one bone placement of [`hit_target`] uses (the exe's `EBP - n`): the inverse
/// transform, the sum, the result point, the inverse rotation and the product.
struct BoneLocals {
    transform: u32,
    sum: u32,
    result: u32,
    rotation: u32,
    product: u32,
}

impl BoneLocals {
    const FIRST: BoneLocals = BoneLocals {
        transform: 0x1b4,
        sum: 0x1c0,
        result: 0x1cc,
        rotation: 0x1f0,
        product: 0x214,
    };
    const SECOND: BoneLocals = BoneLocals {
        transform: 0x298,
        sum: 0x2a4,
        result: 0x2b0,
        rotation: 0x2d4,
        product: 0x2f8,
    };
}

/// One bone placement of [`hit_target`]: the record's point becomes `origin + depth` in the
/// bone's space (`origin` the ray start, or with `None` the bone's own position `0045bb80`,
/// read where the exe reads it) (`00476a80`, the inverse of the bone's transform `004b4880`,
/// `00439e90`, `00524c40`), its rotation the inverse of the bone's rotation (`004b46a0`)
/// times the arrow's (`0043f8d0`), and its closest object the bone.
#[allow(clippy::too_many_arguments)]
fn place_on_bone(
    e: &mut Engine,
    this: Ptr,
    node: u32,
    bone: u32,
    origin: Option<u32>,
    depth: u32,
    local: &dyn Fn(u32) -> u32,
    locals: BoneLocals,
) {
    let transform = local(locals.transform);
    e.call(0x0047_6a80, &args![transform]);
    let world = e.call(NODE_ROTATION, &args![bone]).u32();
    e.call(0x004b_4880, &args![world, transform]);
    let origin = match origin {
        Some(origin) => origin,
        None => e.call(0x0045_bb80, &args![bone]).u32(),
    };
    let sum = e
        .call(POINT_ADD, &args![origin, local(locals.sum), depth])
        .u32();
    let result = e
        .call(0x0052_4c40, &args![transform, local(locals.result), sum])
        .u32();
    let record = e.mem.u32(this.addr() + COLLISION);
    copy_words(e, record + COLLISION_POINT, result, 3);
    let rotation = local(locals.rotation);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, rotation));
    let world = e.call(NODE_ROTATION, &args![bone]).u32();
    e.call(MATRIX_INVERSE, &args![world, rotation]);
    let own = e.call(NODE_ROTATION, &args![node]).u32();
    let product = e
        .call(MATRIX_PRODUCT, &args![rotation, local(locals.product), own])
        .u32();
    let record = e.mem.u32(this.addr() + COLLISION);
    copy_words(e, record + COLLISION_ROTATION, product, 9);
    let record = e.mem.u32(this.addr() + COLLISION);
    e.mem.set_u32(record + COLLISION_CLOSEST_OBJECT, bone);
}

/// The impulse part of [`hit_target`]: the target's 3D is released from its force
/// (`00cb9650`) and set to motion 1, updated, and pushed (`0062b660`) along the arrow's
/// forward axis from 1024 units behind its position with the impulse `006466e0(setting, 1)`.
fn push_target(e: &mut Engine, this: Ptr, node: u32, target_node: u32, local: &dyn Fn(u32) -> u32) {
    let at = this.addr();
    let setting = e.call(SETTING_VALUE, &args![SETTING_IMPULSE]).u32();
    let value = x87_quiet_bits(e.mem.u32(setting));
    let impulse = e.call(IMPULSE, &args![value, 1u32]).f64();
    let impulse = x87_store32(impulse);
    e.call(RELEASE_FORCE, &args![target_node]);
    e.call(SET_MOTION, &args![target_node, 1u32, 1u32, 0u32, 1u32]);
    let update = local(0x84);
    e.call(UPDATE_DATA, &args![update, 0.0f32, 0u32, 0u32]);
    e.call(NODE_UPDATE, &args![target_node, update]);
    let forward = local(0x90);
    let rotation = e.call(NODE_ROTATION, &args![node]).u32();
    e.call(MATRIX_TIMES_POINT, &args![rotation, forward, FORWARD_AXIS]);
    e.call(FORWARD_NORMALIZE, &args![forward]);
    let back = x87_quiet_bits(e.mem.u32(FLOAT_MINUS_1024));
    let offset = e
        .call(POINT_SCALE, &args![forward, local(0x9c), back])
        .u32();
    let position = e.vcall(at, 0x1f4, &[]).u32();
    let from = e
        .call(POINT_ADD, &args![position, local(0xa8), offset])
        .u32();
    copy_words(e, forward, from, 3);
    let origin = local(0xc0);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, origin));
    e.call(VECTOR_FROM_POINT, &args![origin, forward]);
    e.call(
        PUSH_BODY,
        &args![target_node, origin, x87_quiet_bits(impulse), 0u32],
    );
}
