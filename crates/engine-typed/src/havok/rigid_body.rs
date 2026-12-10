//! `hkpRigidBody` and its construction info: the body's destructor and constructors, the shape
//! and motion setters, the cached shape info, the queued operations of a locked world, the
//! construction info's round trip, the clone and the property copy.
//!
//! `hkpRigidBody` holds its Havok `hkpEntity` base words at their PC offsets: the world at `+8`,
//! the shape at `+0x10`, the motion state at `+0xF0`, the embedded motion at `+0xE0`, the motion
//! type at `+0xE8` and the `hkpWorldObject` properties at `+0x78`. A world's lock count is at
//! `+0x94`, its pending flag at `+0x9C`.
//!
//! Floats: the SSE vector maths is `f32` lane by lane in the exe's operand order; the x87 steps
//! run at the running thread's precision (`at_precision!`); the x87 copies are moves that only
//! quiet a signalling NaN (`x87_quiet`).

use super::{agents, world, FAMILY};
use crate::native::Real;
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_quiet, x87_quiet_bits};
use engine_core::{args, typed_call, Engine};
use std::cmp::Ordering;

/// The base destructor `00ca80a0` jumps to (`00c9cf60`, `this`).
const ENTITY_BASE_DESTRUCT: u32 = 0x00c9_cf60;
/// The entity constructor (`00c9cce0`, `this`, `(shape)`): it stores the shape word at +0x10.
const ENTITY_CONSTRUCT: u32 = 0x00c9_cce0;
/// `hkReferencedObject::addReference` and `removeReference` (`00c90510`, `00c905b0`, `this`).
const ADD_REFERENCE: u32 = 0x00c9_0510;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
/// The world's broad-phase calls around a shape change (cdecl `(world, entity)`): `00cb5c10`
/// removes the entity, `00cb59f0` adds it back.
const REMOVE_ENTITY_BROAD_PHASE: u32 = 0x00cb_5c10;
const ADD_ENTITY_BROAD_PHASE: u32 = 0x00cb_59f0;
/// `00c9c040` (`this` = the body, `(world, shape)`) and the two callbacks `00d00640` (cdecl
/// `(world, entity)`) and `00cffcf0` (cdecl `(entity)`) the shape change fires.
const ENTITY_SET_CACHED_SHAPE_DATA: u32 = 0x00c9_c040;
const WORLD_FIRE_SHAPE_SET: u32 = 0x00d0_0640;
const ENTITY_FIRE_SHAPE_SET: u32 = 0x00cf_fcf0;
/// The motion calls the body wraps: `00c90ed0` (`this` = the motion, three bytes of the
/// world), `00c86420` (`this` = the motion, a class number) and `00c86430` (the mass, in ST0).
const MOTION_SET_DEACTIVATION_FLAGS: u32 = 0x00c9_0ed0;
const MOTION_SET_DEACTIVATION_CLASS: u32 = 0x00c8_6420;
const MOTION_GET_MASS: u32 = 0x00c8_6430;
/// The cdecl helper `00d21960` (`(shape)`) answering a byte limit for the shape-key level.
const SHAPE_KEY_LEVEL_LIMIT: u32 = 0x00d2_1960;
/// The text stream the constructor's assertion writes through: `00cb1600` (`this` = the
/// stream, `(buffer, size)`), `00cc01c0` (`this`, `(text)`) and its destructor `00cc00e0`.
const STREAM_INIT: u32 = 0x00cb_1600;
const STREAM_WRITE_TEXT: u32 = 0x00cc_01c0;
const STREAM_DESTRUCT: u32 = 0x00cc_00e0;
/// The error reporter object the constructor reports through (a pointer at `01268360`).
const ERROR_REPORTER: u32 = 0x0126_8360;
/// The assertion text and the file name the constructor reports with line 0x149.
const ASSERT_MESSAGE: u32 = 0x010c_78d0;
const ASSERT_FILE: u32 = 0x010c_78b0;
/// The cinfo constructor `00cf5ea0` (`this` = the cinfo).
const CINFO_CONSTRUCT: u32 = 0x00cf_5ea0;
/// `hkStringPtr::operator=` (`00cb0c10`, `this`, `(string)`).
const STRING_ASSIGN: u32 = 0x00cb_0c10;
/// The CRT square root (`00ec6040`): the operand in ST0, the result in ST0.
const X87_SQRT: u32 = 0x00ec_6040;
/// The constant address `getAabb` (shape slot 0x1C) takes as its first argument.
const SHAPE_TRANSFORM: u32 = 0x0126_8370;
/// Floats and doubles of the exe's data read below.
const HALF: u32 = 0x0101_6248;
const EXTENT_SCALE: u32 = 0x010c_78a8;
const EXTENT_DEFAULT: u32 = 0x0101_e2bc;
const UNSET_VALUE_DOUBLE: u32 = 0x0104_e138;
const MINUS_ONE: u32 = 0x0101_2054;
const UNSET_VALUE: u32 = 0x0104_da48;
const DAMPING_TABLE: u32 = 0x010c_7948;
/// The vtable of the block `clone` makes for the extra data at +0x1F8.
const EXTRA_DATA_VTABLE: u32 = 0x010c_6c64;
/// The vtable `hkpRigidBody` writes at +0.
const RIGID_BODY_VTABLE: u32 = 0x010c_7888;
/// Vtables of the two motion constructors this unit holds.
const CHARACTER_MOTION_VTABLE: u32 = 0x010c_6ea4;
const SPHERE_MOTION_VTABLE: u32 = 0x010c_6d54;
/// The motion base constructor (`00c86530`, `this`, `(position, rotation, 0)`).
const MOTION_CONSTRUCT: u32 = 0x00c8_6530;
/// The world's operation queue (`00c91160`, `this` = the world, `(operation)`).
const WORLD_QUEUE_OPERATION: u32 = 0x00c9_1160;
/// `hkpEntity::isActive` (`00c9bff0`, `this` = the entity, `(out)`).
const ENTITY_IS_ACTIVE: u32 = 0x00c9_bff0;
/// `hkpWorldCallbackUtil::fireInactiveEntityMoved` (`00d017b0`, cdecl `(world, entity)`).
const FIRE_INACTIVE_ENTITY_MOVED: u32 = 0x00d0_17b0;
/// `hkpSimulation::collideEntitiesBroadPhaseDiscrete` (`00cf9c60`, cdecl
/// `(entities, count, world)`).
const COLLIDE_ENTITIES_BROAD_PHASE: u32 = 0x00cf_9c60;
/// Two world calls that finish a critical section (`00c91120`, `00c91140`).
const WORLD_FLUSH_FIRST: u32 = 0x00c9_1120;
const WORLD_FLUSH_SECOND: u32 = 0x00c9_1140;
/// `hkpWorldOperationUtil::setRigidBodyMotionType` (`00cb6f70`, cdecl `(body, a, b, c)`).
const SET_RIGID_BODY_MOTION_TYPE: u32 = 0x00cb_6f70;
/// `hkpWorldCallbackUtil::fireEntitySetMotionType` (`00d006e0`) and
/// `hkpEntityCallbackUtil::fireEntitySetMotionType` (`00cffda0`).
const WORLD_FIRE_SET_MOTION_TYPE: u32 = 0x00d0_06e0;
const ENTITY_FIRE_SET_MOTION_TYPE: u32 = 0x00cf_fda0;
/// The `float` helpers of `createDynamicRigidMotion` (cdecl `(float, float)`, result in ST0).
const FLOAT_MIN: u32 = 0x00c9_e0f0;
const FLOAT_MAX: u32 = 0x00c9_8210;
/// `hkUFloat8::operator=(const float&)` (`00ca9360`, `this`, `(pointer to float)`).
const UFLOAT8_ASSIGN: u32 = 0x00ca_9360;
/// The motion constructors `createDynamicRigidMotion` selects (`this` = the buffer,
/// `(position, rotation)`).
const SPHERE_MOTION_CONSTRUCT: u32 = 0x00ca_9270;
const BOX_MOTION_CONSTRUCT: u32 = 0x00d1_e690;
const MOTION_TYPE_SIX_CONSTRUCT: u32 = 0x00d2_1930;
const KEYFRAMED_MOTION_CONSTRUCT: u32 = 0x00d1_dfa0;
const CHARACTER_MOTION_CONSTRUCT: u32 = 0x00ca_9240;
const FIXED_MOTION_CONSTRUCT: u32 = 0x00d1_e160;
/// `0.8` as a `double` (`010217d8`) and the keyframed motion's `1.0e6f` (`0108cb00`).
const INERTIA_RATIO: u32 = 0x0102_17d8;
const KEYFRAMED_DAMPING: u32 = 0x0108_cb00;

/// Whether `value <= 0.0` with both sides ordered (`FLDZ`, `FCOMP`, `TEST AH,1`, `JNZ` skips
/// when `0.0 < value` or the compare is unordered).
fn is_non_positive(value: f32) -> bool {
    matches!(
        value.partial_cmp(&0.0),
        Some(Ordering::Less | Ordering::Equal)
    )
}

/// The low byte of a word, what an 8-bit store keeps.
fn low_byte(word: u32) -> u8 {
    #[allow(clippy::cast_possible_truncation)]
    {
        word as u8
    }
}

/// The exe's `double` at `at` at the running thread's precision: exactly on the Havok threads,
/// rounded to a float on main (where the x87 works in 24 bits).
fn load_double<R: Real>(e: &Engine, at: u32) -> R {
    R::narrow(e.global::<f64>(at))
}

/// Allocates `size` bytes through the memory router's allocator (slot 4).
fn allocate_block(e: &mut Engine, size: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    e.vcall(allocator, 4, &args![size]).u32()
}

/// Copies `len` bytes (the exe's `MOVAPS` or dword copies).
fn copy_bytes(e: &mut Engine, from: u32, to: u32, len: u32) {
    let data = e.mem.bytes(from, len);
    e.mem.write(to, &data);
}

/// An `FLD dword` / `FSTP dword` copy: a signalling NaN comes out quiet.
fn quiet_copy(e: &mut Engine, from: u32, to: u32) {
    let bits = x87_quiet_bits(e.mem.u32(from));
    e.mem.set_u32(to, bits);
}

/// The world of `body` (+8) when it is non-null and its lock count (+0x94) is non-zero.
fn locked_world(e: &Engine, body: Ptr) -> Option<u32> {
    let world = e.mem.u32(body.addr().wrapping_add(8));
    if world != 0 && e.mem.u32(world.wrapping_add(0x94)) != 0 {
        Some(world)
    } else {
        None
    }
}

/// The end of a locked-world operation: drops the lock count and, at 0 with no pending flag,
// runs the two world flushes.
fn unlock_world(e: &mut Engine, world: u32) {
    let count = e.mem.u32(world.wrapping_add(0x94)).wrapping_sub(1);
    e.mem.set_u32(world.wrapping_add(0x94), count);
    if count == 0 && e.mem.u8(world.wrapping_add(0x9c)) == 0 {
        if e.mem.u32(world.wrapping_add(0x8c)) != 0 {
            e.call(WORLD_FLUSH_FIRST, &args![world]);
        }
        if e.mem.u32(world.wrapping_add(0xa4)) == 1 && e.mem.u32(world.wrapping_add(0x90)) != 0 {
            e.call(WORLD_FLUSH_SECOND, &args![world]);
        }
    }
}

// Typed from 00ca80a0
/// Destructor body: stores the rigid body vtable and continues into the base destructor
/// (`00c9cf60`, a jump, so its result is not known).
pub fn rigid_body_destructor_body(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), RIGID_BODY_VTABLE);
    e.call(ENTITY_BASE_DESTRUCT, &args![this]);
}

// Typed from 00ca80b0
/// `hkpRigidBody::getMotionState` (Xbox PDB): the address of the motion state at +0xF0.
pub fn rigid_body_get_motion_state(_e: &mut Engine, this: Ptr) -> Ptr {
    Ptr::new(this.addr().wrapping_add(0xf0))
}

// Typed from 00ca80c0
/// Whether the byte at +0xE9 (set by `00ca8630`) is anything but 0xFF.
pub fn rigid_body_has_deactivation(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u8(this.addr().wrapping_add(0xe9)) != 0xff
}

// Typed from 00ca80d0
/// Register-convention helper (`ECX` = `vector`, `EDX` = `target`, plain `RET`): finds the
/// smallest of the vector's three floats (each comparison keeps the second operand unless the
/// second is greater, so an unordered compare keeps the second) and, when it is below 0.5,
/// stores `smallest * 0.2` (a double multiply rounded to float) at `target + 0x4C`; otherwise
/// the float constant at `0101e2bc`.
pub fn rigid_body_set_extent(e: &mut Engine, vector: Ptr, target: Ptr) {
    let v = vector.addr();
    let first = x87_quiet(e.mem.f32(v));
    let second = x87_quiet(e.mem.f32(v.wrapping_add(4)));
    let third = x87_quiet(e.mem.f32(v.wrapping_add(8)));
    let low = if second > first { first } else { second };
    let smallest = if third > low { low } else { third };
    let limit: f32 = e.global(HALF);
    if smallest < limit {
        let product = at_precision!((R::load(smallest.to_bits())
            * load_double::<R>(e, EXTENT_SCALE))
        .store());
        e.mem
            .set_f32(target.addr().wrapping_add(0x4c), f32::from_bits(product));
    } else {
        quiet_copy(e, EXTENT_DEFAULT, target.addr().wrapping_add(0x4c));
    }
}

// Typed from 00ca8150
/// `hkpRigidBody::updateCachedShapeInfo` (Xbox PDB): asks the shape (slot 0x1C, with the
/// constant transform address, a tolerance of 0.0 and a 32-byte local for the minimum and
/// maximum) for its box; `out` gets `maximum - minimum` (four float lanes). The float at
/// +0x190 becomes the square root of the larger of the two sums of squared distances from the
/// centre at +0x170 (summed as `z + (y + x)`, one for the maximum and one for the
/// minimum; the minimum's is taken unless it is strictly smaller).
pub fn rigid_body_update_cached_shape_info(e: &mut Engine, this: Ptr, shape: Ptr, out: Ptr) {
    let t = this.addr();
    let distance = e.with_stack(0x20, |e, bounds| {
        let b = bounds.addr();
        e.vcall(shape.addr(), 0x1c, &args![SHAPE_TRANSFORM, 0.0f32, bounds]);
        let min = [0u32, 1, 2, 3].map(|i| e.mem.f32(b.wrapping_add(4 * i)));
        let max = [0u32, 1, 2, 3].map(|i| e.mem.f32(b.wrapping_add(0x10 + 4 * i)));
        for (i, (high, low)) in (0u32..).zip(max.iter().zip(min.iter())) {
            e.mem.set_f32(out.addr().wrapping_add(4 * i), high - low);
        }
        let centre = [0u32, 1, 2, 3].map(|i| e.mem.f32(t.wrapping_add(0x170 + 4 * i)));
        let squares = |edge: &[f32; 4]| {
            let lane = |i: usize| (edge[i] - centre[i]) * (edge[i] - centre[i]);
            lane(2) + (lane(1) + lane(0))
        };
        let from_max = squares(&max);
        let from_min = squares(&min);
        if from_min < from_max {
            from_max
        } else {
            from_min
        }
    });
    let root = e.call(X87_SQRT, &args![f64::from(distance)]).f64();
    let stored = at_precision!(R::narrow(root).store());
    e.mem
        .set_f32(t.wrapping_add(0x190), x87_quiet(f32::from_bits(stored)));
}

// Typed from 00ca84b0
/// `hkpRigidBody::setShape` (Xbox PDB): with the body's world (+8) locked (+0x94 non-zero)
/// the change is queued (record type 5, the body at +4, the shape at +8) and `false` is
/// returned. Otherwise the world's lock count is raised and the entity leaves the broad phase
/// (`00cb5c10`), the shape at +0x10 is replaced (added reference on the new one, removed on
/// the old), the cached info is updated, and, when there was an old shape and the float at
/// +0x5C is not the double `3.4028...e38`, +0x5C becomes -1.0. When +0x5C is not above 0.0
/// (or is ordered and equal) `00ca80d0` recomputes it from the box extents. The world gets
/// `00c9c040` and `00d00640`, the entity `00cffcf0`, the entity returns to the broad phase
/// (`00cb59f0`), the lock count drops and, at 0 with no pending flag (+0x9C), the two world
/// flushes run. Returns `true`.
pub fn rigid_body_set_shape(e: &mut Engine, this: Ptr, shape: Ptr) -> bool {
    let t = this.addr();
    let world = e.mem.u32(t.wrapping_add(8));
    if world != 0 {
        if e.mem.u32(world.wrapping_add(0x94)) != 0 {
            e.with_stack(0xc, |e, record| {
                e.mem.set_u8(record.addr(), 5);
                e.mem.set_u32(record.addr().wrapping_add(4), t);
                e.mem.set_u32(record.addr().wrapping_add(8), shape.addr());
                e.call(WORLD_QUEUE_OPERATION, &args![world, record]);
            });
            return false;
        }
        let count = e.mem.u32(world.wrapping_add(0x94)).wrapping_add(1);
        e.mem.set_u32(world.wrapping_add(0x94), count);
        let world = e.mem.u32(t.wrapping_add(8));
        e.call(REMOVE_ENTITY_BROAD_PHASE, &args![world, this]);
    }
    let old = e.mem.u32(t.wrapping_add(0x10));
    e.mem.set_u32(t.wrapping_add(0x10), shape.addr());
    e.call(ADD_REFERENCE, &args![shape]);
    if old != 0 {
        e.call(REMOVE_REFERENCE, &args![old]);
    }
    e.with_stack(0x10, |e, extent| {
        typed_call!(
            FAMILY,
            0x00ca_8150,
            rigid_body_update_cached_shape_info(e, this, shape, extent)
        );
        if old != 0 {
            let value = x87_quiet(e.mem.f32(t.wrapping_add(0x5c)));
            let unset: f64 = e.global(UNSET_VALUE_DOUBLE);
            if f64::from(value) != unset {
                quiet_copy(e, MINUS_ONE, t.wrapping_add(0x5c));
            }
        }
        if is_non_positive(e.mem.f32(t.wrapping_add(0x5c))) {
            typed_call!(
                FAMILY,
                0x00ca_80d0,
                rigid_body_set_extent(e, extent, Ptr::new(t.wrapping_add(0x10)))
            );
        }
    });
    let world = e.mem.u32(t.wrapping_add(8));
    if world != 0 {
        e.call(ENTITY_SET_CACHED_SHAPE_DATA, &args![this, world, shape]);
    }
    let world = e.mem.u32(t.wrapping_add(8));
    if world != 0 {
        e.call(WORLD_FIRE_SHAPE_SET, &args![world, this]);
    }
    e.call(ENTITY_FIRE_SHAPE_SET, &args![this]);
    let world = e.mem.u32(t.wrapping_add(8));
    if world != 0 {
        e.call(ADD_ENTITY_BROAD_PHASE, &args![world, this]);
        let world = e.mem.u32(t.wrapping_add(8));
        unlock_world(e, world);
    }
    true
}

// Typed from 00ca85f0
/// `hkpRigidBody::setCenterOfMassLocal` (Xbox PDB): passes the vector to the embedded motion
/// (+0xE0, slot 0x2C), then refreshes the cached info of the shape at +0x10.
pub fn rigid_body_set_center_of_mass_local(e: &mut Engine, this: Ptr, centre: Ptr) {
    e.vcall(this.addr().wrapping_add(0xe0), 0x2c, &args![centre]);
    let shape = e.mem.u32(this.addr().wrapping_add(0x10));
    e.with_stack(0x10, |e, extent| {
        typed_call!(
            FAMILY,
            0x00ca_8150,
            rigid_body_update_cached_shape_info(e, this, Ptr::new(shape), extent)
        );
    });
}

// Typed from 00ca8630
/// With `flag` 0 the byte at +0xE9 becomes 0xFF and the words at +0xEA and +0xEC 0. Otherwise
/// the low nibble of the byte at +0xD4 goes to +0xE9 and `00c90ed0` runs on the embedded
/// motion (+0xE0) with the bytes at +0x305, +0x306 and +0x307 of the world (+8), or with
// 0, 0, 0 when the body has no world.
pub fn rigid_body_apply_deactivation(e: &mut Engine, this: Ptr, flag: u8) {
    let t = this.addr();
    if flag == 0 {
        e.mem.set_u8(t.wrapping_add(0xe9), 0xff);
        e.mem.set_u16(t.wrapping_add(0xea), 0);
        e.mem.set_u16(t.wrapping_add(0xec), 0);
        return;
    }
    let world = e.mem.u32(t.wrapping_add(8));
    let nibble = e.mem.u8(t.wrapping_add(0xd4)) & 0xf;
    let (first, second, third) = if world != 0 {
        (
            u32::from(e.mem.u8(world.wrapping_add(0x305))),
            u32::from(e.mem.u8(world.wrapping_add(0x306))),
            u32::from(e.mem.u8(world.wrapping_add(0x307))),
        )
    } else {
        (0, 0, 0)
    };
    e.mem.set_u8(t.wrapping_add(0xe9), nibble);
    e.call(
        MOTION_SET_DEACTIVATION_FLAGS,
        &args![t.wrapping_add(0xe0), first, second, third],
    );
}

// Typed from 00ca8700
/// `hkpRigidBody::updateBroadphaseAndResetCollisionInformationOfWarpedBody` (Xbox PDB): with
/// no world (+8) nothing happens; with the world locked (+0x94 non-zero) the update is
/// queued as an operation of type 0x16 with the body at +4. Otherwise the lock count becomes
/// 1 while the world's simulation (+8, vtable slot 0x20) gets the body as a one-entity list
/// with 7, the broad phase is updated when the body has a collidable (+0x10), an inactive
/// body is activated (when the world allows it, +0xD6, and the body is not fixed, +0xE8
/// is not 5) and reported moved, the world's listener (+0x5C, slot 0x14) is called with 0,
/// and when the count returns to 0 with no pending flag (+0x9C) the two world flushes run.
pub fn rigid_body_warped(e: &mut Engine, body: Ptr) {
    let world = e.mem.u32(body.addr().wrapping_add(8));
    if world == 0 {
        return;
    }
    if e.mem.u32(world.wrapping_add(0x94)) != 0 {
        e.with_stack(8, |e, operation| {
            e.mem.set_u8(operation.addr(), 0x16);
            e.mem.set_u32(operation.addr().wrapping_add(4), body.addr());
            e.call(WORLD_QUEUE_OPERATION, &args![world, operation]);
        });
        return;
    }
    e.mem.set_u32(world.wrapping_add(0x94), 1);
    let simulation = e.mem.u32(world.wrapping_add(8));
    e.with_stack(4, |e, entities| {
        e.mem.set_u32(entities.addr(), body.addr());
        e.vcall(simulation, 0x20, &args![entities, 1u32, world, 7u32]);
        if e.mem.u32(body.addr().wrapping_add(0x10)) != 0 {
            e.call(COLLIDE_ENTITIES_BROAD_PHASE, &args![entities, 1u32, world]);
        }
    });
    let active = e.with_stack(4, |e, out| {
        let flag = e.call(ENTITY_IS_ACTIVE, &args![body, out]).u32();
        e.mem.u8(flag) != 0
    });
    if !active {
        if e.mem.u8(world.wrapping_add(0xd6)) != 0 && e.mem.u8(body.addr().wrapping_add(0xe8)) != 5
        {
            typed_call!(FAMILY, 0x00c9_c1d0, super::bodies::activate(e, body));
        }
        e.call(FIRE_INACTIVE_ENTITY_MOVED, &args![world, body]);
    }
    let listener = e.mem.u32(world.wrapping_add(0x5c));
    if listener != 0 {
        e.vcall(listener, 0x14, &args![0u32]);
    }
    unlock_world(e, world);
}

// Typed from 00ca8800
/// `hkpRigidBody::setPosition` (Xbox PDB): the embedded motion's slot 0x30, then `00ca8700`.
pub fn rigid_body_set_position(e: &mut Engine, this: Ptr, position: Ptr) {
    e.vcall(this.addr().wrapping_add(0xe0), 0x30, &args![position]);
    typed_call!(FAMILY, 0x00ca_8700, rigid_body_warped(e, this));
}

// Typed from 00ca8830
/// `hkpRigidBody::setRotation` (Xbox PDB): the embedded motion's slot 0x34, then `00ca8700`.
pub fn rigid_body_set_rotation(e: &mut Engine, this: Ptr, rotation: Ptr) {
    e.vcall(this.addr().wrapping_add(0xe0), 0x34, &args![rotation]);
    typed_call!(FAMILY, 0x00ca_8700, rigid_body_warped(e, this));
}

// Typed from 00ca8890
/// `hkpRigidBody::setTransform` (Xbox PDB): the embedded motion's slot 0x3C, then `00ca8700`.
pub fn rigid_body_set_transform(e: &mut Engine, this: Ptr, transform: Ptr) {
    e.vcall(this.addr().wrapping_add(0xe0), 0x3c, &args![transform]);
    typed_call!(FAMILY, 0x00ca_8700, rigid_body_warped(e, this));
}

// Typed from 00ca88c0
/// Passes the float (as a quieted bit pattern) to the embedded motion's slot 0xC.
pub fn rigid_body_set_motion_float_c(e: &mut Engine, this: Ptr, value: f32) {
    e.vcall(
        this.addr().wrapping_add(0xe0),
        0xc,
        &args![x87_quiet(value)],
    );
}

// Typed from 00ca88e0
/// Passes the float (as a quieted bit pattern) to the embedded motion's slot 0x10.
pub fn rigid_body_set_motion_float_10(e: &mut Engine, this: Ptr, value: f32) {
    e.vcall(
        this.addr().wrapping_add(0xe0),
        0x10,
        &args![x87_quiet(value)],
    );
}

// Typed from 00ca8920
/// A jump into the embedded motion's slot 0x1C (`this` = +0xE0) that keeps the caller's one
/// stack word, `out`; the result of that slot is not known, so none is returned here.
pub fn rigid_body_motion_slot_1c(e: &mut Engine, this: Ptr, out: Ptr) {
    e.vcall(this.addr().wrapping_add(0xe0), 0x1c, &args![out]);
}

// Typed from 00ca8960
/// Moves the body: with the world locked, queues operation 0x18 (the body at +4, a 0x20-byte
/// block at +8 allocated through the memory router, holding the two 16-byte arguments, the
/// block has no size word); otherwise `hkpRigidBody::setPositionAndRotation` (`00ca8860`).
pub fn rigid_body_move(e: &mut Engine, this: Ptr, position: Ptr, rotation: Ptr) {
    if let Some(world) = locked_world(e, this) {
        e.with_stack(0xc, |e, record| {
            e.mem.set_u8(record.addr(), 0x18);
            e.mem.set_u32(record.addr().wrapping_add(4), this.addr());
            let block = allocate_block(e, 0x20);
            e.mem.set_u32(record.addr().wrapping_add(8), block);
            copy_bytes(e, position.addr(), block, 0x10);
            copy_bytes(e, rotation.addr(), block.wrapping_add(0x10), 0x10);
            e.call(WORLD_QUEUE_OPERATION, &args![world, record]);
        });
    } else {
        typed_call!(
            FAMILY,
            0x00ca_8860,
            world::body_set_position_and_rotation(e, this, position, rotation)
        );
    }
}

/// Shared body of `00ca8a80` and `00ca8b80`: with the world locked, queues `operation` (the
// body at +4, the three floats of `vector` copied at +8, +0xC and +0x10); otherwise
/// activates the body and jumps into the embedded motion's `slot` with `vector`.
fn queue_or_forward_vector(e: &mut Engine, this: Ptr, vector: Ptr, operation: u8, slot: u32) {
    if let Some(world) = locked_world(e, this) {
        e.with_stack(0x14, |e, record| {
            let r = record.addr();
            e.mem.set_u8(r, operation);
            e.mem.set_u32(r.wrapping_add(4), this.addr());
            quiet_copy(e, vector.addr(), r.wrapping_add(8));
            quiet_copy(e, vector.addr().wrapping_add(4), r.wrapping_add(0xc));
            quiet_copy(e, vector.addr().wrapping_add(8), r.wrapping_add(0x10));
            e.call(WORLD_QUEUE_OPERATION, &args![world, record]);
        });
    } else {
        typed_call!(FAMILY, 0x00c9_c1d0, super::bodies::activate(e, this));
        e.vcall(this.addr().wrapping_add(0xe0), slot, &args![vector]);
    }
}

// Typed from 00ca8a80
/// Queues operation 0x1B with the vector when the world is locked, else activates the body
/// and calls the embedded motion's slot 0x4C (a jump, so no result is returned).
pub fn rigid_body_queue_vector_1b(e: &mut Engine, this: Ptr, vector: Ptr) {
    queue_or_forward_vector(e, this, vector, 0x1b, 0x4c);
}

// Typed from 00ca8b80
/// Queues operation 0x1D with the vector when the world is locked, else activates the body
/// and calls the embedded motion's slot 0x54 (a jump, so no result is returned).
pub fn rigid_body_queue_vector_1d(e: &mut Engine, this: Ptr, vector: Ptr) {
    queue_or_forward_vector(e, this, vector, 0x1d, 0x54);
}

// Typed from 00ca8af0
/// With the world locked, queues operation 0x1C (the body at +4, a 0x20-byte block at +8 with
/// the second argument at +0 and the first at +0x10, no size word); otherwise activates the
/// body and calls the embedded motion's slot 0x50 with both arguments.
pub fn rigid_body_queue_pair_1c(e: &mut Engine, this: Ptr, first: Ptr, second: Ptr) {
    if let Some(world) = locked_world(e, this) {
        e.with_stack(0xc, |e, record| {
            e.mem.set_u8(record.addr(), 0x1c);
            e.mem.set_u32(record.addr().wrapping_add(4), this.addr());
            let block = allocate_block(e, 0x20);
            e.mem.set_u32(record.addr().wrapping_add(8), block);
            copy_bytes(e, second.addr(), block, 0x10);
            copy_bytes(e, first.addr(), block.wrapping_add(0x10), 0x10);
            e.call(WORLD_QUEUE_OPERATION, &args![world, record]);
        });
    } else {
        typed_call!(FAMILY, 0x00c9_c1d0, super::bodies::activate(e, this));
        e.vcall(this.addr().wrapping_add(0xe0), 0x50, &args![first, second]);
    }
}

// Typed from 00ca8bf0
/// Writes a byte at `out`: 0 without a shape (+0x10), else 1 unless a size check fails. For
/// motion types other than 4 and 5 and shape kinds (+0xC of the shape) 0xA or 8 the count
/// from slot 4 of the object slot 0x10 of the shape returns must not exceed 100. Shape kind
/// 0x17 or 7 asks the same of the object embedded at shape + 0x10, kind 9 likewise (using the
/// shape read first), and kind 0xF always fails. Answers `out`.
pub fn rigid_body_shape_key_fits(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let t = this.addr();
    let shape = e.mem.u32(t.wrapping_add(0x10));
    if shape == 0 {
        e.mem.set_u8(out.addr(), 0);
        return out;
    }
    let motion = e.mem.u8(t.wrapping_add(0xe8));
    let kind = e.mem.u32(shape.wrapping_add(0xc));
    let mut fits = true;
    if motion != 5 && motion != 4 && (kind == 0xa || kind == 8) {
        let inner = e.vcall(shape, 0x10, &args![]).u32();
        if e.vcall(inner, 4, &args![]).i32() > 0x64 {
            fits = false;
        }
    }
    // Kinds 0x17 and 7 have separate but identical blocks in the exe.
    let embedded = match kind {
        0x17 | 7 => Some(e.mem.u32(t.wrapping_add(0x10)).wrapping_add(0x10)),
        0xf => {
            fits = false;
            None
        }
        9 => Some(shape.wrapping_add(0x10)),
        _ => None,
    };
    if let Some(object) = embedded {
        if e.vcall(object, 4, &args![]).i32() > 0x64 {
            fits = false;
        }
    }
    e.mem.set_u8(out.addr(), u8::from(fits));
    out
}

// Typed from 00ca9240
/// Constructor of `hkpCharacterMotion` (RTTI of the vtable `010c6ea4` confirmed): the motion
/// base constructor with a trailing 0, the vtable, and motion type 7 at +8.
pub fn character_motion_construct(e: &mut Engine, this: Ptr, position: Ptr, rotation: Ptr) -> Ptr {
    e.call(MOTION_CONSTRUCT, &args![this, position, rotation, 0u32]);
    e.mem.set_u32(this.addr(), CHARACTER_MOTION_VTABLE);
    e.mem.set_u8(this.addr().wrapping_add(8), 7);
    this
}

// Typed from 00ca9270
/// Constructor of `hkpSphereMotion` (RTTI of the vtable `010c6d54` confirmed): the motion base
/// constructor with a trailing 0, the vtable, and motion type 2 at +8.
pub fn sphere_motion_construct(e: &mut Engine, this: Ptr, position: Ptr, rotation: Ptr) -> Ptr {
    e.call(MOTION_CONSTRUCT, &args![this, position, rotation, 0u32]);
    e.mem.set_u32(this.addr(), SPHERE_MOTION_VTABLE);
    e.mem.set_u8(this.addr().wrapping_add(8), 2);
    this
}

// Typed from 00ca8420
/// `hkpRigidBody::setMotionType` (Xbox PDB): when the body's world (+8) is locked (its +0x94
/// is non-zero) the change is queued as an operation (type 4 at +0, the body at +4 and the
/// three arguments as bytes at +8, +9 and +0xA); otherwise it is applied now: the world
/// operation `00cb6f70`, then the world's and the entity's callbacks.
pub fn rigid_body_set_motion_type(e: &mut Engine, this: Ptr, first: u32, second: u32, third: u32) {
    let world = e.mem.u32(this.addr().wrapping_add(8));
    if world != 0 && e.mem.u32(world.wrapping_add(0x94)) != 0 {
        e.with_stack(0xc, |e, operation| {
            let op = operation.addr();
            e.mem.set_u8(op, 4);
            e.mem.set_u32(op.wrapping_add(4), this.addr());
            e.mem.set_u8(op.wrapping_add(8), low_byte(first));
            e.mem.set_u8(op.wrapping_add(9), low_byte(second));
            e.mem.set_u8(op.wrapping_add(0xa), low_byte(third));
            e.call(WORLD_QUEUE_OPERATION, &args![world, operation]);
        });
        return;
    }
    e.call(
        SET_RIGID_BODY_MOTION_TYPE,
        &args![this, first, second, third],
    );
    let world = e.mem.u32(this.addr().wrapping_add(8));
    if world != 0 {
        e.call(WORLD_FIRE_SET_MOTION_TYPE, &args![world, this]);
    }
    e.call(ENTITY_FIRE_SET_MOTION_TYPE, &args![this]);
}

// Typed from 00ca8240
/// `hkpRigidBody::createDynamicRigidMotion` (Xbox PDB): builds the motion for `motion_type`
/// in `buffer` with the constructor of its class (a null buffer gives a null motion): 1 picks
/// sphere (`00ca9270`) or box (`00d1e690`) from the diagonal of the inertia matrix (box
/// unless the smallest of the three entries is above 0.8 of the largest; an unordered
/// comparison also gives box), 2 sphere, 3 box, 4 keyframed (`00d1dfa0`; both damping values
/// become the constant `1.0e6` and the virtual set-up calls are skipped), 6 `00d21930`,
/// 7 character, anything else fixed. For every type but 4 the motion's vtable slots 0x1C
/// (the inertia), 0x2C (`sixth`) and 0xC (`mass`) are called. Then the two damping values
/// are assigned to the `hkUFloat8`s at +0xBC and +0xBD of the motion.
#[allow(clippy::too_many_arguments)]
pub fn create_dynamic_rigid_motion(
    e: &mut Engine,
    motion_type: u32,
    position: Ptr,
    rotation: Ptr,
    mass: f32,
    inertia: Ptr,
    sixth: u32,
    mut first_damping: f32,
    mut second_damping: f32,
    buffer: Ptr,
) {
    let constructor = match motion_type.wrapping_sub(1) {
        0 => {
            let diagonal =
                |e: &Engine, off: u32| x87_quiet(e.mem.f32(inertia.addr().wrapping_add(off)));
            let (a, b, c) = (diagonal(e, 0), diagonal(e, 0x14), diagonal(e, 0x28));
            let inner_min = e.call(FLOAT_MIN, &args![b, c]).f32();
            let smallest = e.call(FLOAT_MIN, &args![a, inner_min]).f32();
            let inner_max = e.call(FLOAT_MAX, &args![b, c]).f32();
            let largest = e.call(FLOAT_MAX, &args![a, inner_max]).f64();
            // `FCOMPP` then `TEST AH,0x41`: box unless `smallest > largest * 0.8`.
            let above = at_precision!(
                R::narrow(f64::from(smallest))
                    > R::narrow(largest) * load_double::<R>(e, INERTIA_RATIO)
            );
            if above {
                SPHERE_MOTION_CONSTRUCT
            } else {
                BOX_MOTION_CONSTRUCT
            }
        }
        1 => SPHERE_MOTION_CONSTRUCT,
        2 => BOX_MOTION_CONSTRUCT,
        3 => {
            let damping = x87_quiet(e.global::<f32>(KEYFRAMED_DAMPING));
            first_damping = damping;
            second_damping = damping;
            KEYFRAMED_MOTION_CONSTRUCT
        }
        5 => MOTION_TYPE_SIX_CONSTRUCT,
        6 => CHARACTER_MOTION_CONSTRUCT,
        _ => FIXED_MOTION_CONSTRUCT,
    };
    let motion = if buffer.addr() != 0 {
        e.call(constructor, &args![buffer, position, rotation])
            .u32()
    } else {
        0
    };
    if motion_type != 4 {
        e.vcall(motion, 0x1c, &args![inertia]);
        e.vcall(motion, 0x2c, &args![sixth]);
        e.vcall(motion, 0xc, &args![x87_quiet(mass)]);
    }
    e.with_stack(8, |e, floats| {
        e.mem.set_f32(floats.addr(), first_damping);
        e.mem.set_f32(floats.addr().wrapping_add(4), second_damping);
        e.call(UFLOAT8_ASSIGN, &args![motion.wrapping_add(0xbc), floats]);
        e.call(
            UFLOAT8_ASSIGN,
            &args![motion.wrapping_add(0xbd), floats.byte_add(4)],
        );
    });
}

// Typed from 00ca8c90
/// `hkpRigidBody::hkpRigidBody` (Xbox PDB): builds the body from a construction info.
/// Runs the entity constructor with the word at cinfo+4 (the shape), stores the vtable, the
/// bytes and words (cinfo+0xC to +0x8C, cinfo+0xE to +0xAA, cinfo+0 to +0x2C) and the shape
/// (cinfo+8: reference added, the old one at +0x210 released, stored there with a second
/// reference). Motion type 5 (cinfo+0xB4) builds a fixed motion in the embedded buffer
/// (+0xE0) with the two damping values at the cinfo's +0xA8 and +0xAC, selects class 1, and
/// +0x5C becomes the float at cinfo+0xB0 when that is above 0.0 or unordered, else the float
/// constant at `0104da48`. Other types go through `createDynamicRigidMotion` (`00ca8240`),
/// then the class from cinfo+0xB6, the two velocities and +0x5C = cinfo+0xB0. Then `00ca8630`
/// runs with cinfo+0xB5 != 0, the floats at +0x194 and +0x198 are copied from cinfo+0x94 and
/// +0x98, and with a shape the cached info is refreshed (and `00ca80d0` run when +0x5C is not
/// above 0.0). The byte at +0x2A is cinfo+0xB7 unless that is 0xFF (then 0 for motion type 5,
/// else 1 + (cinfo+0xB4 != 4)), +0xD0 = cinfo+0xB8, +0x21 gets bit 0 set when cinfo+0xBB is
/// non-zero, the floats at +0x90 and +0x94 come from cinfo+0xA0 and +0xA4, the word at +0x1FE
/// from cinfo+0x9E. The byte at +0xD1 is cinfo+0xBA, or, when that is negative, the limit
/// `00d21960` answers for that word; a positive cinfo+0xBA larger than that limit reports an
/// assertion through the error reporter. Last the byte at +0xD2 = cinfo+0xB9. Returns `this`.
pub fn rigid_body_ctor(e: &mut Engine, this: Ptr, cinfo: Ptr) -> Ptr {
    let t = this.addr();
    let c = cinfo.addr();
    let shape_word = e.mem.u32(c.wrapping_add(4));
    e.call(ENTITY_CONSTRUCT, &args![this, shape_word]);
    e.mem.set_u32(t, RIGID_BODY_VTABLE);
    let flag = e.mem.u8(c.wrapping_add(0xc));
    e.mem.set_u8(t.wrapping_add(0x8c), flag);
    let word = e.mem.u16(c.wrapping_add(0xe));
    e.mem.set_u16(t.wrapping_add(0xaa), word);
    let first = e.mem.u32(c);
    e.mem.set_u32(t.wrapping_add(0x2c), first);
    let held = e.mem.u32(c.wrapping_add(8));
    if held != 0 {
        e.call(ADD_REFERENCE, &args![held]);
        let previous = e.mem.u32(t.wrapping_add(0x210));
        if previous != 0 {
            e.call(REMOVE_REFERENCE, &args![previous]);
        }
        e.mem.set_u32(t.wrapping_add(0x210), held);
        e.call(ADD_REFERENCE, &args![held]);
    }
    let motion = e.mem.u8(c.wrapping_add(0xb4));
    let extent_bits = if motion == 5 {
        let buffer = t.wrapping_add(0xe0);
        let built = if buffer != 0 {
            e.call(
                FIXED_MOTION_CONSTRUCT,
                &args![buffer, c.wrapping_add(0x10), c.wrapping_add(0x20)],
            )
            .u32()
        } else {
            0
        };
        e.call(
            UFLOAT8_ASSIGN,
            &args![built.wrapping_add(0xbc), c.wrapping_add(0xa8)],
        );
        e.call(
            UFLOAT8_ASSIGN,
            &args![built.wrapping_add(0xbd), c.wrapping_add(0xac)],
        );
        e.call(MOTION_SET_DEACTIVATION_CLASS, &args![built, 1u32]);
        e.mem.set_u32(t.wrapping_add(0x18), t.wrapping_add(0xf0));
        if is_non_positive(e.mem.f32(c.wrapping_add(0xb0))) {
            x87_quiet_bits(e.mem.u32(UNSET_VALUE))
        } else {
            x87_quiet_bits(e.mem.u32(c.wrapping_add(0xb0)))
        }
    } else {
        let mass = x87_quiet(e.mem.f32(c.wrapping_add(0x90)));
        let first_damping = x87_quiet(e.mem.f32(c.wrapping_add(0xa8)));
        let second_damping = x87_quiet(e.mem.f32(c.wrapping_add(0xac)));
        typed_call!(
            FAMILY,
            0x00ca_8240,
            create_dynamic_rigid_motion(
                e,
                i32::from(motion as i8) as u32,
                Ptr::new(c.wrapping_add(0x10)),
                Ptr::new(c.wrapping_add(0x20)),
                mass,
                Ptr::new(c.wrapping_add(0x50)),
                c.wrapping_add(0x80),
                first_damping,
                second_damping,
                Ptr::new(t.wrapping_add(0xe0)),
            )
        );
        let class = i32::from(e.mem.u8(c.wrapping_add(0xb6)) as i8) as u32;
        e.call(
            MOTION_SET_DEACTIVATION_CLASS,
            &args![t.wrapping_add(0xe0), class],
        );
        e.call(SET_LINEAR_VELOCITY, &args![this, c.wrapping_add(0x30)]);
        e.call(SET_ANGULAR_VELOCITY, &args![this, c.wrapping_add(0x40)]);
        e.mem.set_u32(t.wrapping_add(0x18), t.wrapping_add(0xf0));
        x87_quiet_bits(e.mem.u32(c.wrapping_add(0xb0)))
    };
    e.mem.set_u32(t.wrapping_add(0x5c), extent_bits);
    let enabled = u8::from(e.mem.u8(c.wrapping_add(0xb5)) != 0);
    typed_call!(
        FAMILY,
        0x00ca_8630,
        rigid_body_apply_deactivation(e, this, enabled)
    );
    quiet_copy(e, c.wrapping_add(0x94), t.wrapping_add(0x194));
    quiet_copy(e, c.wrapping_add(0x98), t.wrapping_add(0x198));
    let shape = e.mem.u32(t.wrapping_add(0x10));
    if shape != 0 {
        e.with_stack(0x10, |e, extent| {
            typed_call!(
                FAMILY,
                0x00ca_8150,
                rigid_body_update_cached_shape_info(e, this, Ptr::new(shape), extent)
            );
            if is_non_positive(e.mem.f32(t.wrapping_add(0x5c))) {
                typed_call!(
                    FAMILY,
                    0x00ca_80d0,
                    rigid_body_set_extent(e, extent, Ptr::new(t.wrapping_add(0x10)))
                );
            }
        });
    }
    let quality = e.mem.u8(c.wrapping_add(0xb7));
    let quality = if quality != 0xff {
        quality
    } else if e.mem.u8(t.wrapping_add(0xe8)) == 5 {
        0
    } else {
        u8::from(e.mem.u8(c.wrapping_add(0xb4)) != 4) + 1
    };
    e.mem.set_u8(t.wrapping_add(0x2a), quality);
    let byte = e.mem.u8(c.wrapping_add(0xb8));
    e.mem.set_u8(t.wrapping_add(0xd0), byte);
    if e.mem.u8(c.wrapping_add(0xbb)) != 0 {
        let flags = e.mem.u8(t.wrapping_add(0x21)) | 1;
        e.mem.set_u8(t.wrapping_add(0x21), flags);
    }
    quiet_copy(e, c.wrapping_add(0xa0), t.wrapping_add(0x90));
    quiet_copy(e, c.wrapping_add(0xa4), t.wrapping_add(0x94));
    let word = e.mem.u16(c.wrapping_add(0x9e));
    e.mem.set_u16(t.wrapping_add(0x1fe), word);
    let level = e.mem.u8(c.wrapping_add(0xba));
    if (level as i8) < 0 {
        let limit = low_byte(e.call(SHAPE_KEY_LEVEL_LIMIT, &args![shape_word]).u32());
        e.mem.set_u8(t.wrapping_add(0xd1), limit);
    } else {
        e.mem.set_u8(t.wrapping_add(0xd1), level);
        if level != 0 {
            let limit = low_byte(e.call(SHAPE_KEY_LEVEL_LIMIT, &args![shape_word]).u32());
            if level < limit {
                e.with_stack(0x210, |e, stream| {
                    let text = stream.addr().wrapping_add(0x10);
                    e.call(STREAM_INIT, &args![stream, text, 0x200u32]);
                    e.call(STREAM_WRITE_TEXT, &args![stream, ASSERT_MESSAGE]);
                    let reporter = e.mem.u32(ERROR_REPORTER);
                    e.vcall(
                        reporter,
                        0xc,
                        &args![1u32, 0x458a_1bb2u32, text, ASSERT_FILE, 0x149u32],
                    );
                    e.call(STREAM_DESTRUCT, &args![stream]);
                });
            }
        }
    }
    let byte = e.mem.u8(c.wrapping_add(0xb9));
    e.mem.set_u8(t.wrapping_add(0xd2), byte);
    this
}

// Typed from 00ca8f50
/// `hkpRigidBody::getCinfo` (Xbox PDB): fills the construction info from the body, the
/// reverse of the constructor: bytes, words and floats (float copies quiet signalling NaNs),
/// the 16-byte vectors (+0x1B0, +0x1C0, +0x120, +0x160, +0x170 to cinfo+0x30, +0x40, +0x10,
/// +0x20, +0x80), the mass from `00c86430` at cinfo+0x90, the inertia from the motion's
/// slot 0x14 into cinfo+0x50, the two damping values from the table at `010c7948` indexed by
/// the bytes at +0x19C and +0x19D, the shape and the other words. cinfo+0x9C gets the word at
/// +0x1FE shifted to the high half as a float bit pattern.
pub fn rigid_body_get_cinfo(e: &mut Engine, this: Ptr, cinfo: Ptr) {
    let t = this.addr();
    let c = cinfo.addr();
    let bit = e.mem.u8(t.wrapping_add(0x21)) & 1;
    e.mem.set_u8(c.wrapping_add(0xbb), bit);
    let byte = e.mem.u8(t.wrapping_add(0xd0));
    e.mem.set_u8(c.wrapping_add(0xb8), byte);
    let byte = e.mem.u8(t.wrapping_add(0xd1));
    e.mem.set_u8(c.wrapping_add(0xba), byte);
    let word = e.mem.u16(t.wrapping_add(0xaa));
    e.mem.set_u16(c.wrapping_add(0xe), word);
    // `00ca80c0`'s body in place: the byte at +0xE9 is not the "off" 0xFF.
    let enabled = e.mem.u8(t.wrapping_add(0xe9)) != 0xff;
    e.mem.set_u8(c.wrapping_add(0xb5), u8::from(enabled));
    let held = e.mem.u32(t.wrapping_add(0x210));
    e.mem.set_u32(c.wrapping_add(8), held);
    quiet_copy(e, t.wrapping_add(0x90), c.wrapping_add(0xa0));
    let byte = e.mem.u8(t.wrapping_add(0x8c));
    e.mem.set_u8(c.wrapping_add(0xc), byte);
    quiet_copy(e, t.wrapping_add(0x94), c.wrapping_add(0xa4));
    quiet_copy(e, t.wrapping_add(0x194), c.wrapping_add(0x94));
    quiet_copy(e, t.wrapping_add(0x198), c.wrapping_add(0x98));
    copy_bytes(e, t.wrapping_add(0x1b0), c.wrapping_add(0x30), 0x10);
    copy_bytes(e, t.wrapping_add(0x1c0), c.wrapping_add(0x40), 0x10);
    let mass = e.call(MOTION_GET_MASS, &args![t.wrapping_add(0xe0)]).f32();
    e.mem.set_f32(c.wrapping_add(0x90), x87_quiet(mass));
    e.vcall(t.wrapping_add(0xe0), 0x14, &args![c.wrapping_add(0x50)]);
    let byte = e.mem.u8(t.wrapping_add(0xe8));
    e.mem.set_u8(c.wrapping_add(0xb4), byte);
    let byte = e.mem.u8(t.wrapping_add(0x19e));
    e.mem.set_u8(c.wrapping_add(0xb6), byte);
    let index = u32::from(e.mem.u8(t.wrapping_add(0x19c)));
    quiet_copy(e, DAMPING_TABLE + 4 * index, c.wrapping_add(0xa8));
    let index = u32::from(e.mem.u8(t.wrapping_add(0x19d)));
    quiet_copy(e, DAMPING_TABLE + 4 * index, c.wrapping_add(0xac));
    copy_bytes(e, t.wrapping_add(0x120), c.wrapping_add(0x10), 0x10);
    copy_bytes(e, t.wrapping_add(0x160), c.wrapping_add(0x20), 0x10);
    copy_bytes(e, t.wrapping_add(0x170), c.wrapping_add(0x80), 0x10);
    let shape = e.mem.u32(t.wrapping_add(0x10));
    e.mem.set_u32(c.wrapping_add(4), shape);
    let first = e.mem.u32(t.wrapping_add(0x2c));
    e.mem.set_u32(c, first);
    quiet_copy(e, t.wrapping_add(0x5c), c.wrapping_add(0xb0));
    let byte = e.mem.u8(t.wrapping_add(0x2a));
    e.mem.set_u8(c.wrapping_add(0xb7), byte);
    let shifted = (i32::from(e.mem.u16(t.wrapping_add(0x1fe)) as i16) << 16) as u32;
    e.mem.set_u32(c.wrapping_add(0x9c), x87_quiet_bits(shifted));
}

// Typed from 00ca90c0
/// `hkpRigidBody::clone` (Xbox PDB, fastcall): builds a construction info (`00cf5ea0`, then
/// `getCinfo`), allocates a 0x220-byte block (size word 0x220 at +4) and constructs the new
/// body in it, copies the 0x120 bytes of the embedded motion at +0xE0, and when +0x1F8 holds
/// an extra block makes a 0x120-byte copy of it (the allocation's size word, vtable
/// `010c6c64` and the word at +0x118 are written first and then overwritten by the copy).
/// The new body's +0x18 is the result of its own slot 0x10, the properties are copied
/// (`00ca92a0`), the string at +0x74 is assigned with bit 0 cleared (`00cb0c10`), +0xC is
/// copied, and a non-null +0xA0 is cloned through its slot 0xC. Returns the new body.
pub fn rigid_body_clone(e: &mut Engine, this: Ptr) -> Ptr {
    let t = this.addr();
    let new = e.with_stack(0xc0, |e, cinfo| {
        e.call(CINFO_CONSTRUCT, &args![cinfo]);
        typed_call!(FAMILY, 0x00ca_8f50, rigid_body_get_cinfo(e, this, cinfo));
        let block = allocate_block(e, 0x220);
        e.mem.set_u16(block.wrapping_add(4), 0x220);
        typed_call!(
            FAMILY,
            0x00ca_8c90,
            rigid_body_ctor(e, Ptr::new(block), cinfo)
        )
        .addr()
    });
    copy_bytes(e, t.wrapping_add(0xe0), new.wrapping_add(0xe0), 0x120);
    let extra = e.mem.u32(t.wrapping_add(0x1f8));
    if extra != 0 {
        let copy = allocate_block(e, 0x120);
        e.mem.set_u16(copy.wrapping_add(4), 0x120);
        e.mem.set_u32(copy.wrapping_add(0x118), 0);
        e.mem.set_u32(copy, EXTRA_DATA_VTABLE);
        e.mem.set_u32(new.wrapping_add(0x1f8), copy);
        let source = e.mem.u32(t.wrapping_add(0x1f8));
        copy_bytes(e, source, copy, 0x120);
    }
    let motion_state = e.vcall(new, 0x10, &args![]).u32();
    e.mem.set_u32(new.wrapping_add(0x18), motion_state);
    typed_call!(
        FAMILY,
        0x00ca_92a0,
        rigid_body_copy_properties(e, Ptr::new(new), this)
    );
    let name = e.mem.u32(t.wrapping_add(0x74)) & 0xffff_fffe;
    e.call(STRING_ASSIGN, &args![new.wrapping_add(0x74), name]);
    let word = e.mem.u32(t.wrapping_add(0xc));
    e.mem.set_u32(new.wrapping_add(0xc), word);
    let property = e.mem.u32(t.wrapping_add(0xa0));
    if property != 0 {
        let cloned = e.vcall(property, 0xc, &args![new]).u32();
        e.mem.set_u32(new.wrapping_add(0xa0), cloned);
    }
    Ptr::new(new)
}

// Typed from 00ca92a0
/// `hkpWorldObject::copyProperties` (Xbox PDB): copies the array of 16-byte elements at +0x78
/// (data pointer, size at +4, capacity and flags at +8) from `other` into this one. When the
/// capacity (low 30 bits) is below the other's size the array is grown to the larger of
/// twice the capacity and that size (`00c908c0` through the memory router's allocator). The
/// first `min(size, other size)` elements are copied, the rest are copied only where the
/// destination address is non-null, and the size becomes the other's.
pub fn rigid_body_copy_properties(e: &mut Engine, this: Ptr, other: Ptr) {
    let array = this.addr().wrapping_add(0x78);
    let router = typed_call!(FAMILY, 0x00c8_5750, agents::memory_router(e));
    let size = e.mem.u32(array.wrapping_add(4)) as i32;
    let wanted = e.mem.u32(other.addr().wrapping_add(0x7c)) as i32;
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    let keep = if wanted > size { size } else { wanted };
    let capacity = (e.mem.u32(array.wrapping_add(8)) & 0x3fff_ffff) as i32;
    if capacity < wanted {
        let doubled = capacity.wrapping_add(capacity);
        let grown = if wanted < doubled { doubled } else { wanted };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            world::reserve(e, Ptr::new(allocator), Ptr::new(array), grown, 0x10)
        );
    }
    let mut source = e.mem.u32(other.addr().wrapping_add(0x78));
    let mut dest = e.mem.u32(array);
    for _ in 0..keep {
        copy_bytes(e, source, dest, 0x10);
        source = source.wrapping_add(0x10);
        dest = dest.wrapping_add(0x10);
    }
    let skipped = (keep as u32) << 4;
    let mut source = e
        .mem
        .u32(other.addr().wrapping_add(0x78))
        .wrapping_add(skipped);
    let mut dest = e.mem.u32(array).wrapping_add(skipped);
    let remaining = wanted.wrapping_sub(keep);
    for _ in 0..remaining {
        if dest != 0 {
            copy_bytes(e, source, dest, 0x10);
        }
        source = source.wrapping_add(0x10);
        dest = dest.wrapping_add(0x10);
    }
    e.mem.set_u32(array.wrapping_add(4), wanted as u32);
}

// Typed from 00ca9210
/// Deleting destructor: runs the base destructor (`0x00ca_80a0`) on `this` and, when bit 0 of
/// `flags` is set, returns the block to the memory router's allocator (slot `8`) with the
/// 16-bit size kept at `this + 4`. Returns `this`. The class is unconfirmed.
pub fn rigid_body_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(FAMILY, 0x00ca_80a0, rigid_body_destructor_body(e, this));
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, agents::memory_router(e));
        let allocator = e.mem.u32(router.wrapping_add(0x10));
        let size = u32::from(e.mem.u16(this.addr().wrapping_add(4)));
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
}

/// The velocity setters the body constructor calls (`this` = the body, `(vector)`).
const SET_LINEAR_VELOCITY: u32 = 0x0056_16d0;
const SET_ANGULAR_VELOCITY: u32 = 0x0056_1800;

// Typed from 00cf5ea0
/// `hkpRigidBodyCinfo::hkpRigidBodyCinfo` (Xbox PDB name), fastcall; answers `this`. Stores the
/// default construction info: zero vectors at `+0x10`, `+0x30`, `+0x40`, `+0x50`, `+0x60`,
/// `+0x70` and `+0x80`, the vector `010c71b0` at `+0x20`, `1.0` at `+0x50`, `+0x64`, `+0x78`,
/// `+0x90` and `+0x9C`, `0` at `+0x94`, the exe's floats through the x87 (a signalling NaN comes
/// out quiet), the bytes `+0xB4`, `+0xB5` and `+0xC` = 1, `+0xE` (16 bits) = `0xFFFF`, `+0xB6` =
/// 2, `+0xB7` = `0xFF`, and zero in the first three words and in `+0xB8` to `+0xBB`.
pub fn rigid_body_cinfo_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let me = this.addr();
    for lane in [0u32, 4, 8, 12] {
        e.mem.set_u32(me.wrapping_add(0x10).wrapping_add(lane), 0);
    }
    let vector = [0u32, 4, 8, 12].map(|lane| e.mem.u32(CINFO_ROTATION_VECTOR.wrapping_add(lane)));
    for (lane, word) in (0u32..).zip(vector) {
        e.mem
            .set_u32(me.wrapping_add(0x20).wrapping_add(4 * lane), word);
    }
    for offset in [0x30u32, 0x40, 0x50, 0x60, 0x70] {
        for lane in [0u32, 4, 8, 12] {
            e.mem.set_u32(me.wrapping_add(offset).wrapping_add(lane), 0);
        }
    }
    e.mem.set_f32(me.wrapping_add(0x50), 1.0);
    e.mem.set_f32(me.wrapping_add(0x64), 1.0);
    e.mem.set_f32(me.wrapping_add(0x78), 1.0);
    e.mem.set_u8(me.wrapping_add(0xb4), 1);
    e.mem.set_f32(me.wrapping_add(0x90), 1.0);
    for lane in [0u32, 4, 8, 12] {
        e.mem.set_u32(me.wrapping_add(0x80).wrapping_add(lane), 0);
    }
    e.mem.set_f32(me.wrapping_add(0x94), 0.0);
    let bits = x87_quiet_bits(e.global::<u32>(CINFO_FLOAT_98));
    e.mem.set_u32(me.wrapping_add(0x98), bits);
    e.mem.set_f32(me.wrapping_add(0x9c), 1.0);
    let bits = x87_quiet_bits(e.global::<u32>(CINFO_FLOAT_A0));
    e.mem.set_u32(me.wrapping_add(0xa0), bits);
    let bits = x87_quiet_bits(e.global::<u32>(CINFO_FLOAT_A4));
    e.mem.set_u32(me.wrapping_add(0xa4), bits);
    let bits = x87_quiet_bits(e.global::<u32>(CINFO_FLOAT_A8_AC));
    e.mem.set_u32(me.wrapping_add(0xa8), bits);
    e.mem.set_u32(me.wrapping_add(0xac), bits);
    let bits = x87_quiet_bits(e.global::<u32>(CINFO_FLOAT_B0));
    e.mem.set_u32(me.wrapping_add(0xb0), bits);
    e.mem.set_u8(me.wrapping_add(0xb5), 1);
    e.mem.set_u8(me.wrapping_add(0xc), 1);
    e.mem.set_u16(me.wrapping_add(0xe), 0xffff);
    e.mem.set_u8(me.wrapping_add(0xb6), 2);
    e.mem.set_u8(me.wrapping_add(0xb7), 0xff);
    for offset in [0u32, 4, 8] {
        e.mem.set_u32(me.wrapping_add(offset), 0);
    }
    for offset in [0xb8u32, 0xb9, 0xba, 0xbb] {
        e.mem.set_u8(me.wrapping_add(offset), 0);
    }
    this
}

/// The cinfo constants: the vector stored at +0x20 and the floats loaded through the x87.
const CINFO_ROTATION_VECTOR: u32 = 0x010c_71b0;
const CINFO_FLOAT_98: u32 = 0x0101_81bc;
const CINFO_FLOAT_A0: u32 = 0x0101_6248;
const CINFO_FLOAT_A4: u32 = 0x0102_31a8;
const CINFO_FLOAT_A8_AC: u32 = 0x0102_226c;
const CINFO_FLOAT_B0: u32 = 0x0101_2054;
