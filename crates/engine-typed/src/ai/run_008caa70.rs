//! `fallout/ai/run_008caa70` (the Xbox PDB's source unit), part 1: the small leaves of
//! `ArrowProjectile`'s code and of the `MobileObject` base it builds on - the copy constructor,
//! the two base constructors and the clear, the critical-section forwarder, the word setters and
//! getters, the collision record's constructor, the two-word forwarder, and the cached collision
//! layer. Runs on main and on the AI threads like the rest of the family; none of these compute a
//! float.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_load32, x87_quiet_bits, x87_store32};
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
