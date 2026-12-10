//! The game's Havok objects' per-frame work around the step: the force controllers' update, a
//! collision object's scene object, the bodies' position and rotation setters (the keyframed bodies,
//! the character controllers and the ragdolls set them every frame), the entity listener's rigid
//! body test, the character controller's radius and distance to the camera, the ragdoll's bone
//! bodies, `hkArray`'s growth through the thread's allocator, the quaternion of an axis and angle,
//! the transform-to-`hkQsTransform` copy and the string compares' lower-casing.

use super::{agents, bodies, FAMILY};
use crate::native::Real;
use crate::slot_target;
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_quiet, x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine};

/// The force controller's first step time (`010c8ae4`, 0.016) and "no delay" (`010241b0`, the
/// double `-FLT_MAX`); its force (`00cb9290`) stays by address.
const FIRST_STEP: u32 = 0x3c83_126f;
const APPLY_FORCE: u32 = 0x00cb_9290;
/// The run-time type test (`00653290`, `(object, &type)`) and the types it is asked for: the
/// rigid body (`012681c0`) and the capsule shape (`0126832c`).
const IS_KIND_OF: u32 = 0x0065_3290;
const RIGID_BODY_TYPE: u32 = 0x0126_81c0;
const CAPSULE_TYPE: u32 = 0x0126_832c;
/// The world object's scene-object property key (`01267b70`) and the scene object of a
/// collidable's other owner (`00c85c80`).
const SCENE_OBJECT_KEY: u32 = 0x0126_7b70;
const OTHER_SCENE_OBJECT: u32 = 0x00c8_5c80;
/// `bhkEntityListener::AddEntity` (its exception frame stays by address).
const ADD_ENTITY: u32 = 0x00c9_a460;
/// `hkpRigidBody`'s broad-phase update after a warp, `hkpMotionState`'s warp and `hkQuaternion`'s
/// rotation set-up (`hkQuaternion::set`).
const WARP_TO: u32 = 0x00cf_1f80;
const QUATERNION_SET: u32 = 0x00cb_26e0;
/// The C runtime's `memcpy`, `_CIsin`, `_CIcos` and `_CIsqrt` (a double in `ST0`).
const MEMCPY: u32 = 0x00ec_44d0;
const SINE: u32 = 0x00ec_a0a0;
const COSINE: u32 = 0x00ec_9f70;
const SQUARE_ROOT: u32 = 0x00ec_6040;
/// The default capsule radius (`010c72bc`) and the camera point when a reference has none
/// (`011f4288`).
const DEFAULT_RADIUS: u32 = 0x010c_72bc;
const NO_POINT: u32 = 0x011f_4288;

// Typed from 00cb9770
/// `bhkForceController::Update` (`thiscall(this, &time)`): the step time (+0x50) set to the first
/// step's; when the controller is active (bit 3 of +8) and has a target (+0x2c): with a delay (+0x20
/// not `-FLT_MAX`) the time less the delay (the first step's when negative). Then the controller's
/// time (slot 0xa4 with the time), the force, and the active bit cleared when the answer is the end
/// time (+0x18).
pub fn force_update(e: &mut Engine, this: Ptr, time: u32) {
    let at = this.addr();
    let first = f32::from_bits(FIRST_STEP);
    e.mem.set_f32(at.wrapping_add(0x50), first);
    if (e.mem.u8(at.wrapping_add(8)) >> 3) & 1 == 0 || e.mem.u32(at.wrapping_add(0x2c)) == 0 {
        return;
    }
    let delay = x87_quiet(e.mem.f32(at.wrapping_add(0x20)));
    if delay != f32::MIN {
        let now = x87_quiet(e.mem.f32(time));
        let delay = x87_quiet(e.mem.f32(at.wrapping_add(0x20)));
        let left = x87_quiet(now - delay);
        e.mem.set_f32(at.wrapping_add(0x50), left);
        if 0.0 > left {
            e.mem.set_f32(at.wrapping_add(0x50), first);
        }
    }
    let now = x87_quiet(e.mem.f32(time));
    let answer = x87_quiet(e.vcall(at, 0xa4, &args![now]).f32());
    e.call(APPLY_FORCE, &args![at]);
    if x87_quiet(e.mem.f32(at.wrapping_add(0x18))) == answer {
        let flags = e.mem.u16(at.wrapping_add(8));
        e.mem.set_u16(at.wrapping_add(8), flags & 0xfff7);
    }
}

/// The world object's scene object property (`00c85ef0` into an 8-byte local): the slot's word.
fn scene_property(e: &mut Engine, world: u32) -> u32 {
    e.with_stack(8, |e, out| {
        let slot = typed_call!(
            FAMILY,
            0x00c8_5ef0,
            bodies::world_object_property(e, out, world, SCENE_OBJECT_KEY)
        );
        e.mem.u32(slot.addr())
    })
}

// Typed from 00c7fa90
/// `bhkUtilFunctions::GetNiAVObject` (`cdecl(collidable)`): the scene object of a collidable's owner
/// (+0x10 a signed offset to it, +0x18 its kind): a world object's (kind 1) or an entity's (kind 2)
/// scene object property's object (+8); an entity without one asks its other owner (+0xc). 0
/// otherwise.
pub fn scene_object_of(e: &mut Engine, collidable: Ptr) -> u32 {
    let at = collidable.addr();
    let kind = e.mem.u8(at.wrapping_add(0x18));
    let world = at.wrapping_add(e.mem.i8(at.wrapping_add(0x10)) as u32);
    if (kind != 1 && kind != 2) || world == 0 {
        return 0;
    }
    let property = scene_property(e, world);
    if property != 0 {
        return e.mem.u32(property.wrapping_add(8));
    }
    if kind == 2 {
        let other = e.mem.u32(world.wrapping_add(0xc));
        if other != 0 {
            return e.call(OTHER_SCENE_OBJECT, &args![other, 0u32]).u32();
        }
    }
    0
}

/// `hkArrayUtil`'s growth to `bytes`: the allocator's reallocation (slot 0x14) when the array owns
/// its block (the flag bit 31 clear), else a new block (slot 0xc) with the elements copied; the
/// capacity is what the allocator granted (a 4-byte local) over the element size.
fn regrow(e: &mut Engine, allocator: u32, array: u32, bytes: i32, element: i32) {
    let capacity = e.mem.u32(array.wrapping_add(8));
    e.with_stack(4, |e, request| {
        let request = request.addr();
        e.mem.set_u32(request, bytes as u32);
        let block = if capacity as i32 >= 0 {
            let data = e.mem.u32(array);
            let old = ((capacity & 0x3fff_ffff) as i32).wrapping_mul(element);
            e.vcall(allocator, 0x14, &args![data, old, request]).u32()
        } else {
            let block = e.vcall(allocator, 0xc, &args![request]).u32();
            let size = e.mem.u32(array.wrapping_add(4)) as i32;
            let data = e.mem.u32(array);
            e.call(MEMCPY, &args![block, data, size.wrapping_mul(element)]);
            block
        };
        e.mem.set_u32(array, block);
        let granted = e.mem.u32(request) as i32;
        e.mem
            .set_u32(array.wrapping_add(8), (granted / element) as u32);
    });
}

// Typed from 00c908c0
/// `hkArrayUtil::_reserve` (Xbox PDB; `cdecl(allocator, &array, count, element size)`): grows the
/// array to `count` elements.
pub fn reserve(e: &mut Engine, allocator: Ptr, array: Ptr, count: i32, element: i32) {
    regrow(
        e,
        allocator.addr(),
        array.addr(),
        count.wrapping_mul(element),
        element,
    );
}

// Typed from 00c90940
/// `hkArrayUtil::_reserveMore` (`cdecl(allocator, &array, element size)`): grows the array to twice
/// its size (one element when empty).
pub fn reserve_more(e: &mut Engine, allocator: Ptr, array: Ptr, element: i32) {
    let size = e.mem.u32(array.addr().wrapping_add(4)) as i32;
    let count = if size == 0 {
        1
    } else {
        size.wrapping_add(size)
    };
    regrow(
        e,
        allocator.addr(),
        array.addr(),
        count.wrapping_mul(element),
        element,
    );
}

/// Allocate a block through the calling thread's Havok heap allocator.
pub(super) fn router_alloc(e: &mut Engine, size: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    e.vcall(allocator, 4, &args![size]).u32()
}

/// Return a block and its allocation size to the calling thread's Havok heap allocator.
pub(super) fn router_free(e: &mut Engine, block: u32, size: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    e.vcall(allocator, 8, &args![block, size]);
}

/// Clear the array's length and free its buffer through the selected router allocator
/// when the capacity flags say the array owns the buffer.
pub(super) fn array_release(e: &mut Engine, array: u32, element_size: u32, allocator_offset: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(allocator_offset));
    let data = e.mem.u32(array);
    let capacity = e.mem.u32(array.wrapping_add(8));
    e.mem.set_u32(array.wrapping_add(4), 0);
    if (capacity as i32) >= 0 {
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(element_size);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
}

/// Reserves `bytes` (rounded up to 0x80) from the router's bump cursor and returns the cursor
/// before the allocation.
fn bump_allocate(e: &mut Engine, bytes: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, agents::memory_router(e));
    let saved = e.mem.u32(router);
    e.mem
        .set_u32(router, saved.wrapping_add(bytes.wrapping_add(0x7f) & !0x7f));
    saved
}

/// Starts an `hkArray` on the bump cursor: `capacity` elements of `element_size` bytes, the
/// storage flagged as not owned. Returns the saved cursor.
pub(super) fn bump_array(e: &mut Engine, array: u32, capacity: u32, element_size: u32) -> u32 {
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array.wrapping_add(4), 0);
    e.mem.set_u32(array.wrapping_add(8), 0x8000_0000);
    let saved = bump_allocate(e, capacity.wrapping_mul(element_size));
    e.mem.set_u32(array, saved);
    e.mem.set_u32(array.wrapping_add(8), capacity | 0x8000_0000);
    saved
}

/// Gives a bump-allocated array back: an array still on its storage is emptied, the cursor goes
/// back to `saved`, then the array is released like any other.
pub(super) fn bump_array_release(e: &mut Engine, array: u32, saved: u32, element_size: u32) {
    if e.mem.u32(array) == saved {
        e.mem.set_u32(array.wrapping_add(4), 0);
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, agents::memory_router(e));
    e.mem.set_u32(router, saved);
    array_release(e, array, element_size, 0x10);
}

/// Append one 4-byte element to a world array, growing it through the thread's allocator.
pub(super) fn array_push_word(e: &mut Engine, array: u32, value: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, agents::memory_router(e));
    let capacity = e.mem.u32(array.wrapping_add(8)) & 0x3fff_ffff;
    if e.mem.u32(array.wrapping_add(4)) == capacity {
        let allocator = e.mem.u32(router.wrapping_add(0x10));
        typed_call!(
            FAMILY,
            0x00c9_0940,
            reserve_more(e, Ptr::new(allocator), Ptr::new(array), 4)
        );
    }
    let data = e.mem.u32(array);
    let size = e.mem.u32(array.wrapping_add(4));
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), value);
    e.mem.set_u32(array.wrapping_add(4), size.wrapping_add(1));
}

// Typed from 00cb2450
/// `hkQuaternion::setAxisAngle` (Xbox PDB; `thiscall(this, &axis, angle)`): `sin(angle / 2) *
/// axis` (the C runtime's sine, stored as a float) in the first three lanes and the fourth, then the
/// cosine (stored) in the fourth.
pub fn set_axis_angle(e: &mut Engine, this: Ptr, axis: Ptr, angle: f32) {
    let half = angle * 0.5;
    let sine = x87_store32(e.call(SINE, &args![x87_load32(half.to_bits())]).f64());
    let sine = f32::from_bits(x87_quiet_bits(sine));
    let at = axis.addr();
    for k in (0..16).step_by(4) {
        let lane = e.mem.f32(at.wrapping_add(k));
        e.mem.set_f32(this.addr().wrapping_add(k), sine * lane);
    }
    let cosine = x87_store32(e.call(COSINE, &args![x87_load32(half.to_bits())]).f64());
    e.mem
        .set_u32(this.addr().wrapping_add(0xc), x87_quiet_bits(cosine));
}

// Typed from 00ce5070
/// `hkQsTransform::setFromTransformNoScale` (Xbox PDB; `thiscall(this, &transform)`): the rotation
/// (`hkQuaternion::set`, +0x10), the translation (+0) and a unit scale (+0x20).
pub fn qs_from_transform(e: &mut Engine, this: Ptr, transform: Ptr) {
    let at = this.addr();
    e.call(QUATERNION_SET, &args![at.wrapping_add(0x10), transform]);
    for k in (0..16).step_by(4) {
        let w = e.mem.u32(transform.addr().wrapping_add(0x30 + k));
        e.mem.set_u32(at.wrapping_add(k), w);
    }
    for k in (0..16).step_by(4) {
        e.mem.set_f32(at.wrapping_add(0x20 + k), 1.0);
    }
}

// Typed from 00cb0f30
/// The string compares' lower-casing of a character (`cdecl(c)`): `A` to `Z` to `a` to `z`.
pub fn to_lower(_e: &mut Engine, character: u32) -> u8 {
    let byte = character.to_le_bytes()[0];
    if byte.wrapping_sub(0x41) <= 0x19 {
        byte.wrapping_add(0x20)
    } else {
        byte
    }
}

// Typed from 00c9a430
/// `bhkEntityListener::GetRB` (`thiscall(this, entity)`): the entity's owner (+0xc) as a rigid body
/// when its layer bits (+0x10) meet the listener's (+4); 0 otherwise.
pub fn listener_body(e: &mut Engine, this: Ptr, entity: u32) -> u32 {
    if entity == 0 {
        return 0;
    }
    let owner = e.mem.u32(entity.wrapping_add(0xc));
    if owner == 0 {
        return 0;
    }
    let body = e.call(IS_KIND_OF, &args![owner, RIGID_BODY_TYPE]).u32();
    if body != 0 && e.mem.u32(this.addr().wrapping_add(4)) & e.mem.u32(body.wrapping_add(0x10)) != 0
    {
        body
    } else {
        0
    }
}

// Typed from 00c9a600
/// `bhkEntityListener::entityAddedCallback` (`thiscall(this, entity)`): the listener's body of the
/// entity (slot 0x24, [`listener_body`] directly when it holds it) added (`AddEntity`).
pub fn entity_added(e: &mut Engine, this: Ptr, entity: u32) {
    let at = this.addr();
    let body = if slot_target(e, at, 0x24) == 0x00c9_a430 {
        typed_call!(FAMILY, 0x00c9_a430, listener_body(e, this, entity))
    } else {
        e.vcall(at, 0x24, &args![entity]).u32()
    };
    e.call(ADD_ENTITY, &args![at, body]);
}

// Typed from 00c87a50
/// `bhkWorldObject::GethkWorldRw` (`thiscall(this)`): the Havok object's (+8) world (+8); 0 when
/// either is missing.
pub fn world_rw(e: &mut Engine, this: Ptr) -> u32 {
    if this.is_null() {
        return 0;
    }
    let object = e.mem.u32(this.addr().wrapping_add(8));
    if object == 0 {
        return 0;
    }
    e.mem.u32(object.wrapping_add(8))
}

// Typed from 00c863e0
/// `hkpMotion::setPositionAndRotation` (Xbox PDB; `thiscall(this, &position, &rotation)`): the
/// motion state (+0x10) warped there.
pub fn motion_set_position_and_rotation(e: &mut Engine, this: Ptr, position: u32, rotation: u32) {
    let state = this.addr().wrapping_add(0x10);
    e.call(WARP_TO, &args![position, rotation, state]);
}

// Typed from 00ca8860
/// `hkpRigidBody::setPositionAndRotation` (Xbox PDB; `thiscall(this, &position, &rotation)`): the
/// motion's (+0xe0, slot 0x38; [`motion_set_position_and_rotation`] directly when it holds it), then
/// the broad phase's update of a warped body.
pub fn body_set_position_and_rotation(e: &mut Engine, this: Ptr, position: Ptr, rotation: Ptr) {
    let motion = this.addr().wrapping_add(0xe0);
    if slot_target(e, motion, 0x38) == 0x00c8_63e0 {
        let (m, p, r) = (Ptr::new(motion), position.addr(), rotation.addr());
        typed_call!(
            FAMILY,
            0x00c8_63e0,
            motion_set_position_and_rotation(e, m, p, r)
        );
    } else {
        e.vcall(motion, 0x38, &args![position, rotation]);
    }
    typed_call!(
        FAMILY,
        0x00ca_8700,
        super::rigid_body::rigid_body_warped(e, this)
    );
}

// Typed from 00c8d1d0
/// `bhkRigidBody::SetPosRot` (`thiscall(this, &position, &rotation)`): with a Havok body (+8), its
/// world asked for ([`world_rw`]) and [`body_set_position_and_rotation`].
pub fn set_pos_rot(e: &mut Engine, this: Ptr, position: Ptr, rotation: Ptr) {
    if this.is_null() {
        return;
    }
    let body = Ptr::new(e.mem.u32(this.addr().wrapping_add(8)));
    if body.is_null() {
        return;
    }
    typed_call!(FAMILY, 0x00c8_7a50, world_rw(e, this));
    typed_call!(
        FAMILY,
        0x00ca_8860,
        body_set_position_and_rotation(e, body, position, rotation)
    );
}

// Typed from 00cac960
/// The character proxy's velocity setter (`thiscall(this, &velocity)`): the 16 bytes to +0x10.
pub fn proxy_set_velocity(e: &mut Engine, this: Ptr, velocity: Ptr) {
    for k in (0..16).step_by(4) {
        let w = e.mem.u32(velocity.addr().wrapping_add(k));
        e.mem.set_u32(this.addr().wrapping_add(0x10 + k), w);
    }
}

// Typed from 00c7be20
/// `bhkRagdollController::GetRBForBones` (`thiscall(this, &array)`): the bone bodies' list (+0x48;
/// its count +0xc, data +8) copied into the array, grown first ([`reserve`] through the thread's
/// allocator, to the count or twice the capacity) when it holds fewer.
pub fn bone_bodies(e: &mut Engine, this: Ptr, out: Ptr) {
    let list = e.mem.u32(this.addr().wrapping_add(0x48));
    if list == 0 {
        return;
    }
    let count = e.mem.i32(list.wrapping_add(0xc));
    let router = typed_call!(FAMILY, 0x00c8_5750, agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    let array = out.addr();
    let capacity = (e.mem.u32(array.wrapping_add(8)) & 0x3fff_ffff) as i32;
    if capacity < count {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if count < doubled { doubled } else { count };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            reserve(e, Ptr::new(allocator), out, wanted, 4)
        );
    }
    e.mem.set_u32(array.wrapping_add(4), count as u32);
    let list = e.mem.u32(this.addr().wrapping_add(0x48));
    let count = e.mem.i32(list.wrapping_add(0xc));
    let source = e.mem.u32(list.wrapping_add(8));
    let data = e.mem.u32(array);
    for k in 0..count.max(0) as u32 {
        let w = e.mem.u32(source.wrapping_add(4 * k));
        e.mem.set_u32(data.wrapping_add(4 * k), w);
    }
}

// Typed from 00c6e280
/// `bhkCharacterController::GetRadius` (`thiscall(this)`, a float in ST0): a capsule shape's radius
/// (+0x5a4 the shape, its Havok shape +8, the radius +0x10; the default radius without one), else
/// the controller's own (+0x5f0).
pub fn controller_radius(e: &mut Engine, this: Ptr) -> f32 {
    let at = this.addr();
    let shape = e.mem.u32(at.wrapping_add(0x5a4));
    if shape != 0 {
        let capsule = e.call(IS_KIND_OF, &args![shape, CAPSULE_TYPE]).u32();
        if capsule != 0 {
            let havok = e.mem.u32(capsule.wrapping_add(8));
            let from = if havok != 0 {
                havok.wrapping_add(0x10)
            } else {
                DEFAULT_RADIUS
            };
            return x87_quiet(e.mem.f32(from));
        }
    }
    x87_quiet(e.mem.f32(at.wrapping_add(0x5f0)))
}

// Typed from 00c6d6b0
/// The character controller's distance from a reference's point (`thiscall(this, &point,
/// reference)`): with a reference, the length of the point less its point (+0x20, or `011f4288`;
/// the differences stored, the squares summed at the thread's precision and stored, the C runtime's
/// square root) less its radius (+0xc), at least 0, to +0x5fc.
pub fn controller_distance(e: &mut Engine, this: Ptr, point: Ptr, reference: u32) {
    if reference == 0 {
        return;
    }
    let vector = e.mem.u32(reference.wrapping_add(0x20));
    let base = if vector != 0 { vector } else { NO_POINT };
    let p = point.addr();
    let d: [u32; 3] = std::array::from_fn(|k| {
        let k = [0u32, 4, 8][k];
        (e.mem.f32(p.wrapping_add(k)) - e.mem.f32(base.wrapping_add(k))).to_bits()
    });
    let sum = at_precision!({
        let [x, y, z] = d.map(R::load);
        (z * z + (x * x + y * y)).store()
    });
    let root = e
        .call(SQUARE_ROOT, &args![f64::from(f32::from_bits(sum))])
        .f32();
    let rest = root - e.mem.f32(base.wrapping_add(0xc));
    let distance = if rest > 0.0 { rest } else { 0.0 };
    e.mem.set_f32(this.addr().wrapping_add(0x5fc), distance);
}
