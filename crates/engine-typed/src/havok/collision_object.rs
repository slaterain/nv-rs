//! `bhkCollisionObject` (`bhkcollisionobject.obj`) remaining functions: the binary jumps,
//! the object factory, the velocity clearing, the clone, the two transform directions'
//! helpers, the velocity getter, the motion type setter and the viewer strings.
//!
//! `bhkCollisionObject` (0x14 bytes) holds the scene-graph node it moves (`+8`) and the Havok
//! body (`spWorldObject`, `+0x10`); the Havok body's motion type is the byte at `+0xe8` of its
//! Havok object (`+8`), 5 meaning "no Havok object".
//!
//! **Threads.** Collision objects are updated, cloned and streamed on the main thread and on
//! the Havok threads: [`Threads::Both`] as the family. **Floats.** The velocity checks are SSE
//! comparisons of `f32` differences; the squared distance is `f32` lane by lane; the
//! quaternion words move through the x87 stack ([`x87_quiet_bits`]).

use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, layout, typed_call, Engine};

use super::FAMILY;

/// `bhkCollisionObject` base constructor (`00c6b910`) and the members copy `CopyMembers`
/// (`00c6ba30`, thiscall: the clone and the process).
const BASE_CONSTRUCT: u32 = 0x00c6_b910;
const COPY_MEMBERS: u32 = 0x00c6_ba30;
/// The base `UpdateWorldData` (`00c6b670`) and the base `AddViewerStrings` (`00c6c430`).
const BASE_UPDATE_WORLD_DATA: u32 = 0x00c6_b670;
const BASE_ADD_VIEWER_STRINGS: u32 = 0x00c6_c430;
/// `operator new` (`00aa13e0`, cdecl size).
const OPERATOR_NEW: u32 = 0x00aa_13e0;
/// A function of no effect called on a body (`00a29680`) and `00a68bf0`, called on the
/// scene-graph node.
const NO_EFFECT: u32 = 0x00a2_9680;
const NODE_UPDATE: u32 = 0x00a6_8bf0;
/// Velocity setters/getters of the Havok object and of the body wrapper.
const SET_LINEAR_VELOCITY_OBJECT: u32 = 0x0056_16d0;
const SET_ANGULAR_VELOCITY_OBJECT: u32 = 0x0056_1800;
const SET_LINEAR_VELOCITY: u32 = 0x0056_1690;
const SET_ANGULAR_VELOCITY: u32 = 0x0056_17c0;
const GET_LINEAR_VELOCITY: u32 = 0x0056_0d80;
const GET_ANGULAR_VELOCITY: u32 = 0x0056_0e10;
/// The body's rotation as a quaternion (`00560c20`), translation (`00560bc0`), the quaternion
/// to matrix conversion (`004f0180`) and `NiQuaternion::FromRotation` (`00a6df40`).
const BODY_GET_ROTATION: u32 = 0x0056_0c20;
const BODY_GET_TRANSLATION: u32 = 0x0056_0bc0;
const QUATERNION_TO_MATRIX: u32 = 0x004f_0180;
const QUATERNION_FROM_ROTATION: u32 = 0x00a6_df40;
/// A position to a Havok vector (`004a3e00`) and a Havok vector to a point (`00458620`).
const POSITION_TO_VECTOR: u32 = 0x004a_3e00;
const VECTOR_TO_POINT: u32 = 0x0045_8620;
/// `bhkRigidBody::ApplyHardKeyframe` (`00c8e160`), the quaternion normalisation (`005611c0`)
/// and `bhkWorldObject::GethkWorld` (`00c87a40`), family members.
const APPLY_HARD_KEYFRAME: u32 = 0x00c8_e160;
const NORMALIZE_QUATERNION: u32 = 0x0056_11c0;
const GET_HK_WORLD: u32 = 0x00c8_7a40;
/// Tests on a body or on the object (`0047b470`) and on a motion type word (`00c8cce0`);
/// `00517630` answers a word for the body.
const OBJECT_TEST: u32 = 0x0047_b470;
const MOTION_TYPE_TEST: u32 = 0x00c8_cce0;
const BODY_WORD: u32 = 0x0051_7630;
/// `hkpEntity::activate` (`00c9c1d0`, a family member).
const ACTIVATE: u32 = 0x00c9_c1d0;
/// A dynamic cast (`00653290`) and the RTTI of the target class (`012681c0`).
const DYNAMIC_CAST: u32 = 0x0065_3290;
const BODY_RTTI: u32 = 0x0126_81c0;
/// The recursive lock (`01267b80`) and its acquire (`0040fbf0`).
const LOCK: u32 = 0x0126_7b80;
const LOCK_ACQUIRE: u32 = 0x0040_fbf0;
/// The shared zero vector (`01267e30`), the velocity epsilon (`01017d00`), the sign mask
/// (`01017d10`) and the default velocity (`011f426c`).
const ZERO_VECTOR: u32 = 0x0126_7e30;
const VELOCITY_EPSILON: u32 = 0x0101_7d00;
const ABS_MASK: u32 = 0x0101_7d10;
const DEFAULT_VELOCITY: u32 = 0x011f_426c;
/// The vtable stored in a new object (`0103046c`).
const OBJECT_VTABLE: u32 = 0x0103_046c;
/// `NiGetViewerString` (`00a7d330`, `00a7d370`), the string array's resize (`0096ad30`) and
/// store (`0096ae90`), the object's RTTI name pointer (`012043f8`) and the label (`010c3a30`).
const GET_VIEWER_STRING: u32 = 0x00a7_d330;
const GET_VIEWER_STRING_OF_BOOL: u32 = 0x00a7_d370;
const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;
const STRING_ARRAY_SET_AT: u32 = 0x0096_ae90;
const COLLISION_OBJECT_RTTI: u32 = 0x0120_43f8;
const VIEWER_LABEL: u32 = 0x010c_3a30;
/// Per-thread word the Havok-allocating functions set to 0x10 (`TLS + 0x2b4`).
const SCOPE_WORD: u32 = 0x2b4;
/// The `bhkNiCollisionObject` methods the five binary/registration thunks jump to.
const NI_COLLISION_OBJECT_LOAD_BINARY: u32 = 0x00c6_c330;
const NI_COLLISION_OBJECT_LINK_OBJECT: u32 = 0x00c6_bb70;
const NI_COLLISION_OBJECT_SAVE_BINARY: u32 = 0x00c6_c380;
const NI_COLLISION_OBJECT_REGISTER_STREAMABLES: u32 = 0x00c6_b730;
const NI_COLLISION_OBJECT_IS_EQUAL: u32 = 0x00c6_b760;

layout! {
    /// `bhkCollisionObject` (Xbox PDB, 0x14 bytes).
    pub struct BhkCollisionObject: 0x14 {
        /// `m_pkSceneObject` (Xbox PDB): the scene-graph node.
        0x08 m_pkSceneObject: Ptr,
        /// `m_uFlags` (Xbox PDB).
        0x0C m_uFlags: u16,
        /// `spWorldObject` (Xbox PDB): the Havok body.
        0x10 spWorldObject: Ptr,
    }
}

/// Sets the per-thread word `TLS + 0x2b4` to 0x10, answering the thread block and the old value.
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let thread = e.tls();
    let saved = e.mem.u32(thread + SCOPE_WORD);
    e.mem.set_u32(thread + SCOPE_WORD, 0x10);
    (thread, saved)
}

fn leave_scope(e: &mut Engine, scope: (u32, u32)) {
    e.mem.set_u32(scope.0 + SCOPE_WORD, scope.1);
}

/// Stores the string pointer `text` in the string array: grows the array by its grow-by
/// (`0096ad30`) when the size (`+0xa`) has reached the capacity (`+8`), then stores through
/// `0096ae90` (array, index = the old size, address of the pointer).
fn store_text(e: &mut Engine, array: u32, text: u32) {
    let size = u32::from(e.mem.u16(array + 0xa));
    if size >= u32::from(e.mem.u16(array + 8)) {
        let grow_by = u32::from(e.mem.u16(array + 0xe));
        e.call(STRING_ARRAY_SET_SIZE, &args![array, grow_by + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRING_ARRAY_SET_AT, &args![array, size, slot]);
    });
}

/// The velocity checks of the exe (`SUBPS`, `ANDPS` with the sign mask, `CMPLEPS`,
/// `MOVMSKPS`): true when each of the first `lanes` lanes of the vector at `vector` differs
/// from the zero vector by no more than the epsilon (`float` at `01017d00`); a NaN lane is
/// not within.
fn velocity_within_epsilon(e: &Engine, vector: u32, lanes: u32) -> bool {
    let epsilon = e.mem.f32(VELOCITY_EPSILON);
    (0..lanes).all(|lane| {
        let difference = e.mem.f32(vector + 4 * lane) - e.mem.f32(ZERO_VECTOR + 4 * lane);
        let magnitude = f32::from_bits(difference.to_bits() & e.mem.u32(ABS_MASK + 4 * lane));
        magnitude <= epsilon
    })
}

/// Releases the recursive lock `01267b80` in line: lowers the count (`+4`) and clears the
/// owner (`+0`) when it reaches 0.
fn release_lock(e: &mut Engine) {
    let count = e.mem.u32(LOCK + 4).wrapping_sub(1);
    e.mem.set_u32(LOCK + 4, count);
    if count == 0 {
        e.mem.set_u32(LOCK, 0);
    }
}

/// Moves the body to the node's position and rotation: the position (`004a3e00` on the node's
/// translation), the rotation as the quaternion `(x, y, z, w)` of the `NiQuaternion`
/// `(w, x, y, z)` at `quaternion` (each word copied through `FLD`/`FSTP`) normalised
/// (`005611c0`), then, under the lock (`0040fbf0`, released in line), the body's virtual
/// `+0xe8` with both.
fn move_body(e: &mut Engine, body: u32, translation: u32, quaternion: u32) {
    e.with_stack(0x20, |e, vectors| {
        let position = vectors.addr();
        let rotation = position + 0x10;
        e.call(POSITION_TO_VECTOR, &args![position, translation]);
        for (target, source) in [(0, 4), (4, 8), (8, 0xc), (0xc, 0)] {
            let bits = x87_quiet_bits(e.mem.u32(quaternion + source));
            e.mem.set_u32(rotation + target, bits);
        }
        e.call(NORMALIZE_QUATERNION, &args![rotation]);
        e.call(LOCK_ACQUIRE, &args![LOCK, 0u32]);
        e.vcall(body, 0xe8, &args![position, rotation]);
    });
    release_lock(e);
}

// Typed from 00c65800
/// `bhkCollisionObject::LoadBinary`: a 5-byte jump to `bhkNiCollisionObject::LoadBinary`
/// (`00c6c330`), passing on `this` and its one argument.
pub fn bhk_collision_object_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(NI_COLLISION_OBJECT_LOAD_BINARY, &args![this, stream]);
}

// Typed from 00c65810
/// `bhkCollisionObject::LinkObject`: a 5-byte jump to `bhkNiCollisionObject::LinkObject`
/// (`00c6bb70`), passing on `this` and its one argument.
pub fn bhk_collision_object_link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(NI_COLLISION_OBJECT_LINK_OBJECT, &args![this, stream]);
}

// Typed from 00c65820
/// `bhkCollisionObject::SaveBinary`: a 5-byte jump to `bhkNiCollisionObject::SaveBinary`
/// (`00c6c380`), passing on `this` and its one argument.
pub fn bhk_collision_object_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(NI_COLLISION_OBJECT_SAVE_BINARY, &args![this, stream]);
}

// Typed from 00c87fa0
/// `bhkCollisionObject::RegisterStreamables`: a 5-byte jump to
/// `bhkNiCollisionObject::RegisterStreamables` (`00c6b730`), passing on `this` and its one
/// argument; returns the target result.
pub fn bhk_collision_object_register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> u8 {
    e.call(
        NI_COLLISION_OBJECT_REGISTER_STREAMABLES,
        &args![this, stream],
    )
    .u8()
}

// Typed from 00c87fb0
/// `bhkCollisionObject::IsEqual`: a 5-byte jump to `bhkNiCollisionObject::IsEqual`
/// (`00c6b760`), passing on `this` and its one argument; returns the target result.
pub fn bhk_collision_object_is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> u8 {
    e.call(NI_COLLISION_OBJECT_IS_EQUAL, &args![this, other])
        .u8()
}

// Typed from 00c65830
/// Allocates (0x14 bytes, `operator new`) and constructs a collision object: the base
/// constructor (`00c6b910`) and the vtable `0103046c`. Answers the object, or 0 when the
/// allocation failed.
pub fn fn_00c65830(e: &mut Engine) -> Ptr {
    let block = e.call(OPERATOR_NEW, &args![0x14u32]).u32();
    if block == 0 {
        return Ptr::new(0);
    }
    e.call(BASE_CONSTRUCT, &args![block]);
    e.mem.set_u32(block, OBJECT_VTABLE);
    Ptr::new(block)
}

// Typed from 00c658c0
/// `bhkCollisionObject::ClearVelocities`: with a Havok body, for its Havok object's linear
/// velocity (`+0x1b0`) and then angular velocity (`+0x1c0`; the zero vector `01267e30` when
/// there is no Havok object): unless each of the first three lanes is within the epsilon
/// (`01017d00`) of zero (SSE code, NaN not within) and while the Havok object exists, sets it
/// to the zero vector (`005616d0`, `00561800`; `00a29680` runs on the body before and after).
pub fn bhk_collision_object_clear_velocities(e: &mut Engine, this: Ptr<BhkCollisionObject>) {
    let body = e.get(this, BhkCollisionObject::spWorldObject).addr();
    if body == 0 {
        return;
    }
    for (offset, setter) in [
        (0x1b0, SET_LINEAR_VELOCITY_OBJECT),
        (0x1c0, SET_ANGULAR_VELOCITY_OBJECT),
    ] {
        let object = e.mem.u32(body + 8);
        let vector = if object != 0 {
            object + offset
        } else {
            ZERO_VECTOR
        };
        if !velocity_within_epsilon(e, vector, 3) && object != 0 {
            e.call(NO_EFFECT, &args![body]);
            if setter == SET_LINEAR_VELOCITY_OBJECT {
                typed_call!(
                    FAMILY,
                    0x0056_16d0,
                    super::keyframe::rigid_set_linear_velocity(
                        e,
                        Ptr::new(object),
                        Ptr::new(ZERO_VECTOR)
                    )
                );
            } else {
                typed_call!(
                    FAMILY,
                    0x0056_1800,
                    super::keyframe::rigid_set_angular_velocity(
                        e,
                        Ptr::new(object),
                        Ptr::new(ZERO_VECTOR)
                    )
                );
            }
            e.call(NO_EFFECT, &args![body]);
        }
    }
}

// Typed from 00c659d0
/// `bhkCollisionObject::CreateClone`, `(process)`: inside the `TLS + 0x2b4 = 0x10` scope,
/// creates a collision object as [`fn_00c65830`] does (0 when the allocation fails) and runs
/// `CopyMembers` (`00c6ba30`, with the clone and the process) on `this`. Answers the clone.
pub fn bhk_collision_object_create_clone(
    e: &mut Engine,
    this: Ptr<BhkCollisionObject>,
    process: Ptr,
) -> Ptr {
    let scope = enter_scope(e);
    let clone = typed_call!(FAMILY, 0x00c6_5830, fn_00c65830(e));
    e.call(COPY_MEMBERS, &args![this, clone, process]);
    leave_scope(e, scope);
    clone
}

// Typed from 00c65a80
/// `bhkCollisionObject::hktoNiTransform`: does nothing without a Havok body or Havok object.
/// When the Havok object's motion type is 5 and its `+8` is set, only runs `00a68bf0` on the
/// node (when there is one). Otherwise builds a `NiTransform` on the stack (the body's
/// rotation as a quaternion `00560c20`, turned into the matrix `004f0180`; its translation
/// `00560bc0` at the transform's `+0x24`) and gives it to `SetTransform` (virtual `+0xb8`).
pub fn bhk_collision_object_hk_to_ni_transform(e: &mut Engine, this: Ptr<BhkCollisionObject>) {
    let body = e.get(this, BhkCollisionObject::spWorldObject).addr();
    if body == 0 {
        return;
    }
    let object = e.mem.u32(body + 8);
    if object == 0 {
        return;
    }
    if e.mem.u8(object + 0xe8) == 5 && e.mem.u32(object + 8) != 0 {
        let node = e.get(this, BhkCollisionObject::m_pkSceneObject).addr();
        if node != 0 {
            e.call(NODE_UPDATE, &args![node]);
        }
        return;
    }
    // The quaternion (16 bytes) and the transform (0x34 bytes: matrix, translation, scale).
    e.with_stack(0x44, |e, frame| {
        let quaternion = frame.addr();
        let transform = quaternion + 0x10;
        e.call(BODY_GET_ROTATION, &args![body, quaternion]);
        e.call(QUATERNION_TO_MATRIX, &args![quaternion, transform]);
        e.call(BODY_GET_TRANSLATION, &args![body, transform + 0x24]);
        e.vcall(this.addr(), 0xb8, &args![transform]);
    });
}

// Typed from 00c65ef0
/// `bhkCollisionObject::GetVelocity`, `(out)`: stores the Havok object's linear velocity
/// (`+0x1b0`; the zero vector `01267e30` without a Havok object) converted to a point
/// (`00458620`) at `out`; without a body, the three words at `011f426c` instead. Answers
/// `out`.
pub fn bhk_collision_object_get_velocity(
    e: &mut Engine,
    this: Ptr<BhkCollisionObject>,
    out: Ptr,
) -> Ptr {
    let body = e.get(this, BhkCollisionObject::spWorldObject).addr();
    if body == 0 {
        for word in 0..3 {
            let value = e.mem.u32(DEFAULT_VELOCITY + 4 * word);
            e.mem.set_u32(out.addr() + 4 * word, value);
        }
        return out;
    }
    let object = e.mem.u32(body + 8);
    let velocity = if object != 0 {
        object + 0x1b0
    } else {
        ZERO_VECTOR
    };
    e.call(VECTOR_TO_POINT, &args![out, velocity]);
    out
}

// Typed from 00c65f40
/// `bhkCollisionObject::SetMotionType`, `(motion_type, object, update_flag)`: the body is
/// `object` cast by `00653290` to the class with RTTI `012681c0`, or, when there is no such
/// object, the collision object's own. Nothing happens without a body or when its motion type
/// (byte `+0xe8` of its Havok object, 5 without one) is already `motion_type`, or when
/// `motion_type` is 1 and `00c8cce0` answers true for the current type. Otherwise, under the
/// lock `01267b80`, the body's virtual `+0xe4` sets the type; on success `m_uFlags` bit 3 is
/// set or cleared by `00c8cce0` on the new type and, when `update_flag` is set, the word
/// `00517630` answers for the body goes through `00c8cce0` and, when true and the Havok object
/// exists, it is activated (`00c9c1d0`; `00a29680` runs on the body before and after).
pub fn bhk_collision_object_set_motion_type(
    e: &mut Engine,
    this: Ptr<BhkCollisionObject>,
    motion_type: u32,
    object: Ptr,
    update_flag: bool,
) {
    let mut body = 0;
    if object.addr() != 0 {
        body = e.call(DYNAMIC_CAST, &args![object, BODY_RTTI]).u32();
    }
    if body == 0 {
        body = e.get(this, BhkCollisionObject::spWorldObject).addr();
        if body == 0 {
            return;
        }
    }
    let current_type = |e: &Engine| {
        let hk = e.mem.u32(body + 8);
        if hk != 0 {
            u32::from(e.mem.u8(hk + 0xe8))
        } else {
            5
        }
    };
    let current = current_type(e);
    if current == motion_type {
        return;
    }
    if motion_type == 1 {
        let skip = e.with_stack(4, |e, word| {
            e.mem.set_u32(word.addr(), current);
            e.call(MOTION_TYPE_TEST, &args![word]).bool()
        });
        if skip {
            return;
        }
    }
    e.call(LOCK_ACQUIRE, &args![LOCK, 0u32]);
    let changed = e.vcall(body, 0xe4, &args![motion_type]).bool();
    release_lock(e);
    if !changed {
        return;
    }
    let new_type = current_type(e);
    let flagged = e.with_stack(4, |e, word| {
        e.mem.set_u32(word.addr(), new_type);
        e.call(MOTION_TYPE_TEST, &args![word]).bool()
    });
    let flags = e.get(this, BhkCollisionObject::m_uFlags);
    e.set(
        this,
        BhkCollisionObject::m_uFlags,
        if flagged { flags | 8 } else { flags & 0xfff7 },
    );
    if !update_flag {
        return;
    }
    let word = e.call(BODY_WORD, &args![body]).u32();
    let active = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), word);
        e.call(MOTION_TYPE_TEST, &args![slot]).bool()
    });
    if !active {
        return;
    }
    let hk = e.mem.u32(body + 8);
    if hk != 0 {
        e.call(NO_EFFECT, &args![body]);
        typed_call!(
            FAMILY,
            0x00c9_c1d0,
            super::bodies::activate(e, Ptr::new(hk))
        );
        e.call(NO_EFFECT, &args![body]);
    }
}

// Typed from 00c66060
/// `bhkCollisionObject::AddViewerStrings`, `(strings)`: inside the `TLS + 0x2b4 = 0x10`
/// scope, the base strings (`00c6c430`), the class name (`NiGetViewerString` of the first word
/// of the RTTI at `012043f8`) and a bool string (`00a7d370`, label `010c3a30`) that is 1 when
/// `m_uFlags` has bit 5 set and bit 6 clear.
pub fn bhk_collision_object_add_viewer_strings(
    e: &mut Engine,
    this: Ptr<BhkCollisionObject>,
    strings: Ptr,
) {
    let scope = enter_scope(e);
    e.call(BASE_ADD_VIEWER_STRINGS, &args![this, strings]);
    let name = e.mem.u32(COLLISION_OBJECT_RTTI);
    let text = e.call(GET_VIEWER_STRING, &args![name]).u32();
    store_text(e, strings.addr(), text);
    let flags = e.get(this, BhkCollisionObject::m_uFlags);
    let value = u32::from(flags & 0x20 != 0 && (flags >> 6) & 1 == 0);
    let text = e
        .call(GET_VIEWER_STRING_OF_BOOL, &args![VIEWER_LABEL, value])
        .u32();
    store_text(e, strings.addr(), text);
    leave_scope(e, scope);
}
