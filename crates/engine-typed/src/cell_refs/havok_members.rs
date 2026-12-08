//! The small Havok members a reference's collision is built with (`bhkWorldObject`, `bhkEntity`,
//! `bhkRigidBody` and `bhkCollisionObject`, Xbox PDB): their constructors, `GetRTTI`s, scalar
//! deleting destructors and `bhkRigidBody::QCinfoSize`, `bhkWorldObject::ForceAdd`, the add of a
//! world object to a `bhkWorld`, the Havok allocation of a sized block, and the setters of the
//! rigid body's creation info (the position at +0x30, the rotation at +0x40, the byte at +0xd4)
//! with the 16-byte vector copy and the identity quaternion they use.
//!
//! **Native.** Every read, store and call stays the exe's, in its order. Typed calls: the identity
//! on `this` the game uses as a trivial constructor (`006815c0`, the leaves'), the thread's memory
//! router (`00c85750`, the Havok family's), the router's allocator (`0044edb0`, the word at +0x10,
//! the face generation family's), the destructor body of `bhkCollisionObject` (`0066d410`, the
//! scene family's, folded with `bhkPCollisionObject`'s) and this module's own members. Called by
//! address: the base classes' constructors and destructors (`004b5120`, `00c85790`, `00c9d620`,
//! `00c8e9c0`, `00c6b950`), the rigid body's member constructor (`004ee810`) and `Init`
//! (`00c8d650`), the vector copy (`004a3f10`), the byte store (`005407b0`) and the sized free
//! (`00aa1460`). The virtual calls (the allocator's slot 4 and the world object's slot 0x9c) stay
//! virtual. Nothing here is wrapped, patched or replaced by an extender or a fix.
//!
//! **Which thread.** The family's row, [`Threads::Both`](engine_core::typed::Threads::Both).
//! Integers and 16-byte word copies only: no float rule applies.

use super::FAMILY;
use crate::{facegen, havok, scene};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// The 16-byte constant `0056d250` stores (0, 0, 0, 1.0: the identity quaternion).
const IDENTITY_QUATERNION: u32 = 0x010c_71b0;
const VECTOR4_WORDS: usize = 4;
/// The allocator's slot that hands out a block (`thiscall(allocator, size)`), and the half-word of
/// the block the size is kept in.
const SLOT_ALLOCATE: u32 = 4;
const BLOCK_SIZE: u32 = 4;
/// A world object's slot that adds it to a world (`thiscall(object, world)`, a byte answer).
const SLOT_ADD_TO_WORLD: u32 = 0x9c;
/// The 16-byte vector copy (`thiscall(to, from)`, an aligned `MOVAPS`) and the byte store
/// (`thiscall(to, value)`).
const COPY_VECTOR4: u32 = 0x004a_3f10;
const STORE_BYTE: u32 = 0x0054_07b0;
/// The rigid body's creation info: its position, its rotation and the byte the callers set to 5 or
/// 2, and its size (`QCinfoSize`).
const CINFO_POSITION: u32 = 0x30;
const CINFO_ROTATION: u32 = 0x40;
const CINFO_BYTE_D4: u32 = 0xd4;
const RIGID_BODY_CINFO_SIZE: u32 = 0xe0;
/// `bhkWorldObject`: its base's constructor (`004b5120`), its vtable, the word it clears at +0x10,
/// its instance counter, its `NiRTTI`, its destructor and its size.
const WORLD_OBJECT_BASE_NEW: u32 = 0x004b_5120;
const WORLD_OBJECT_VTABLE: u32 = 0x0103_0394;
const WORLD_OBJECT_WORD_10: u32 = 0x10;
const WORLD_OBJECT_COUNT: u32 = 0x0126_810c;
const WORLD_OBJECT_RTTI: u32 = 0x0126_8110;
const WORLD_OBJECT_DESTRUCT: u32 = 0x00c8_5790;
const WORLD_OBJECT_SIZE: u32 = 0x14;
/// `bhkEntity`: its vtable, instance counter, `NiRTTI`, destructor and size.
const ENTITY_VTABLE: u32 = 0x0103_02bc;
const ENTITY_COUNT: u32 = 0x0126_81fc;
const ENTITY_RTTI: u32 = 0x0126_8200;
const ENTITY_DESTRUCT: u32 = 0x00c9_d620;
const ENTITY_SIZE: u32 = 0x14;
/// `bhkRigidBody`: its vtable, the member it constructs at +0x14 (`004ee810`), its `Init` from the
/// creation info, its instance counter, `NiRTTI`, destructor and size.
const RIGID_BODY_VTABLE: u32 = 0x0103_01b4;
const RIGID_BODY_MEMBER: u32 = 0x14;
const RIGID_BODY_MEMBER_NEW: u32 = 0x004e_e810;
const RIGID_BODY_INIT: u32 = 0x00c8_d650;
const RIGID_BODY_COUNT: u32 = 0x0126_81bc;
const RIGID_BODY_RTTI: u32 = 0x0126_81c0;
const RIGID_BODY_DESTRUCT: u32 = 0x00c8_e9c0;
const RIGID_BODY_SIZE: u32 = 0x1c;
/// `bhkCollisionObject`: its base's constructor for a node (`bhkNiCollisionObject`, `00c6b950`), its
/// vtable, `NiRTTI` and size.
const COLLISION_OBJECT_BASE_NEW: u32 = 0x00c6_b950;
const COLLISION_OBJECT_VTABLE: u32 = 0x0103_046c;
const COLLISION_OBJECT_RTTI: u32 = 0x0120_43f8;
const COLLISION_OBJECT_SIZE: u32 = 0x14;
/// The scalar deleting destructors' flag that frees the object.
const DELETE_FREES: u32 = 1;

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0056_d250, set_identity_quaternion(Ptr)),
        entry!(0x0056_d280, havok_allocate(u32) -> u32),
        entry!(0x0056_d2c0, world_add(Ptr, Ptr) -> u8),
        entry!(0x0056_d300, cinfo_set_position(Ptr, Ptr)),
        entry!(0x0056_d320, cinfo_set_rotation(Ptr, Ptr)),
        entry!(0x0056_d340, copy_vector4(Ptr, Ptr)),
        entry!(0x0056_d360, cinfo_set_byte_d4(Ptr, u32)),
        entry!(0x0056_d380, rigid_body_new(Ptr, Ptr) -> Ptr),
        entry!(0x0056_d410, entity_new(Ptr) -> Ptr),
        entry!(0x0056_d440, world_object_new(Ptr) -> Ptr),
        entry!(0x0056_d480, world_object_rtti(Ptr) -> u32),
        entry!(0x0056_d490, world_object_force_add(Ptr, u32) -> u32),
        entry!(0x0056_d4c0, world_object_delete(Ptr, u32) -> Ptr),
        entry!(0x0056_d4f0, entity_rtti(Ptr) -> u32),
        entry!(0x0056_d500, entity_delete(Ptr, u32) -> Ptr),
        entry!(0x0056_d530, rigid_body_rtti(Ptr) -> u32),
        entry!(0x0056_d540, rigid_body_cinfo_size(Ptr) -> u32),
        entry!(0x0056_d550, rigid_body_delete(Ptr, u32) -> Ptr),
        entry!(0x0056_d580, collision_object_new(Ptr, Ptr) -> Ptr),
        entry!(0x0056_d5b0, collision_object_rtti(Ptr) -> u32),
        entry!(0x0056_d5c0, collision_object_delete(Ptr, u32) -> Ptr),
    ]
}

/// The constructors' instance counters go up by one.
fn count_up(e: &mut Engine, counter: u32) {
    let count = e.mem.u32(counter);
    e.mem.set_u32(counter, count.wrapping_add(1));
}

/// A scalar deleting destructor's end: the flag frees the `size` bytes of `this`.
fn free_if_asked(e: &mut Engine, this: Ptr, flags: u32, size: u32) -> Ptr {
    if flags & DELETE_FREES != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), size)
        );
    }
    this
}

// Typed from 0056d250
/// The identity quaternion stored into the 16-byte vector at `this` (`thiscall(this)`, on a stack
/// aligned to 16 for its `MOVAPS`).
pub fn set_identity_quaternion(e: &mut Engine, this: Ptr) {
    let to = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, this));
    let mut quaternion = [0u32; VECTOR4_WORDS];
    for (value, at) in quaternion.iter_mut().zip((0..).step_by(4)) {
        *value = e.mem.u32(IDENTITY_QUATERNION + at);
    }
    for (at, value) in (0..).step_by(4).zip(quaternion) {
        e.mem.set_u32(to.wrapping_add(at), value);
    }
}

// Typed from 0056d280
/// A block of `size` bytes from the thread's Havok allocator (`cdecl(size)`): the memory router's
/// allocator (its word at +0x10), whose slot 4 hands it out. The block keeps the size's low half in
/// its half-word at +4.
pub fn havok_allocate(e: &mut Engine, size: u32) -> u32 {
    let router = typed_call!(havok::FAMILY, 0x00c8_5750, havok::agents::memory_router(e));
    let allocator = typed_call!(
        facegen::FAMILY,
        0x0044_edb0,
        facegen::keyframe::word_at_10(e, Ptr::new(router))
    );
    let block = e.vcall(allocator, SLOT_ALLOCATE, &args![size]).u32();
    let [low, high, ..] = size.to_le_bytes();
    e.mem.set_u16(
        block.wrapping_add(BLOCK_SIZE),
        u16::from_le_bytes([low, high]),
    );
    block
}

// Typed from 0056d2c0
/// A world object added to the world `this` (`thiscall(world, object)`, `RET 4`): the object's
/// slot 0x9c with the world, its byte answered; 0 for no object.
pub fn world_add(e: &mut Engine, this: Ptr, object: Ptr) -> u8 {
    if object.is_null() {
        return 0;
    }
    e.vcall(object.addr(), SLOT_ADD_TO_WORLD, &args![this]).u8()
}

// Typed from 0056d300
/// The rigid body creation info's position (+0x30) set from the vector `source`
/// (`thiscall(cinfo, source)`, `RET 4`).
pub fn cinfo_set_position(e: &mut Engine, this: Ptr, source: Ptr) {
    let to = this.addr().wrapping_add(CINFO_POSITION);
    e.call(COPY_VECTOR4, &args![to, source]);
}

// Typed from 0056d320
/// The rigid body creation info's rotation (+0x40) set from the vector `source`
/// (`thiscall(cinfo, source)`, `RET 4`).
pub fn cinfo_set_rotation(e: &mut Engine, this: Ptr, source: Ptr) {
    let to = Ptr::new(this.addr().wrapping_add(CINFO_ROTATION));
    typed_call!(FAMILY, 0x0056_d340, copy_vector4(e, to, source));
}

// Typed from 0056d340
/// The 16-byte vector `source` copied to `this` (`thiscall(this, source)`, `RET 4`).
pub fn copy_vector4(e: &mut Engine, this: Ptr, source: Ptr) {
    e.call(COPY_VECTOR4, &args![this, source]);
}

// Typed from 0056d360
/// The rigid body creation info's byte at +0xd4 set to the low byte of `value`
/// (`thiscall(cinfo, value)`, `RET 4`).
pub fn cinfo_set_byte_d4(e: &mut Engine, this: Ptr, value: u32) {
    let to = this.addr().wrapping_add(CINFO_BYTE_D4);
    e.call(STORE_BYTE, &args![to, value]);
}

// Typed from 0056d380
/// `bhkRigidBody::bhkRigidBody` (Xbox PDB, `thiscall(this, cinfo)`, `RET 4`): the `bhkEntity`
/// part, the vtable, the member at +0x14, `bhkRigidBody::Init` from `cinfo` and the instance
/// counter. Answers `this`. The exe's exception frame unwinds nothing a caller sees.
pub fn rigid_body_new(e: &mut Engine, this: Ptr, cinfo: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x0056_d410, entity_new(e, this));
    e.mem.set_u32(this.addr(), RIGID_BODY_VTABLE);
    let member = this.addr().wrapping_add(RIGID_BODY_MEMBER);
    e.call(RIGID_BODY_MEMBER_NEW, &args![member]);
    e.call(RIGID_BODY_INIT, &args![this, cinfo]);
    count_up(e, RIGID_BODY_COUNT);
    this
}

// Typed from 0056d410
/// `bhkEntity::bhkEntity` (Xbox PDB, `thiscall(this)`): the `bhkWorldObject` part, the vtable and
/// the instance counter. Answers `this`.
pub fn entity_new(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x0056_d440, world_object_new(e, this));
    e.mem.set_u32(this.addr(), ENTITY_VTABLE);
    count_up(e, ENTITY_COUNT);
    this
}

// Typed from 0056d440
/// `bhkWorldObject::bhkWorldObject` (Xbox PDB, `thiscall(this)`): the base part, the vtable, the
/// word at +0x10 and the instance counter. Answers `this`.
pub fn world_object_new(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(WORLD_OBJECT_BASE_NEW, &args![this]);
    e.mem.set_u32(this.addr(), WORLD_OBJECT_VTABLE);
    e.mem
        .set_u32(this.addr().wrapping_add(WORLD_OBJECT_WORD_10), 0);
    count_up(e, WORLD_OBJECT_COUNT);
    this
}

// Typed from 0056d480
/// `bhkWorldObject::GetRTTI` (Xbox PDB, `thiscall(this)`).
pub fn world_object_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    WORLD_OBJECT_RTTI
}

// Typed from 0056d490
/// `bhkWorldObject::ForceAdd` (Xbox PDB, `thiscall(this, world)`, `RET 4`): its own slot 0x9c with
/// `world`. The exe returns right after that call, so the whole `EAX` the slot leaves is answered
/// (a `bool` in the PDB: callers read its low byte).
pub fn world_object_force_add(e: &mut Engine, this: Ptr, world: u32) -> u32 {
    e.vcall(this.addr(), SLOT_ADD_TO_WORLD, &args![world]).u32()
}

// Typed from 0056d4c0
/// `bhkWorldObject`'s scalar deleting destructor (`thiscall(this, flags)`, `RET 4`).
pub fn world_object_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(WORLD_OBJECT_DESTRUCT, &args![this]);
    free_if_asked(e, this, flags, WORLD_OBJECT_SIZE)
}

// Typed from 0056d4f0
/// `bhkEntity::GetRTTI` (Xbox PDB, `thiscall(this)`).
pub fn entity_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    ENTITY_RTTI
}

// Typed from 0056d500
/// `bhkEntity`'s scalar deleting destructor (`thiscall(this, flags)`, `RET 4`).
pub fn entity_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(ENTITY_DESTRUCT, &args![this]);
    free_if_asked(e, this, flags, ENTITY_SIZE)
}

// Typed from 0056d530
/// `bhkRigidBody::GetRTTI` (Xbox PDB, `thiscall(this)`).
pub fn rigid_body_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    RIGID_BODY_RTTI
}

// Typed from 0056d540
/// `bhkRigidBody::QCinfoSize` (Xbox PDB, `thiscall(this)`): the size of its creation info.
pub fn rigid_body_cinfo_size(_e: &mut Engine, _this: Ptr) -> u32 {
    RIGID_BODY_CINFO_SIZE
}

// Typed from 0056d550
/// `bhkRigidBody`'s scalar deleting destructor (`thiscall(this, flags)`, `RET 4`).
pub fn rigid_body_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(RIGID_BODY_DESTRUCT, &args![this]);
    free_if_asked(e, this, flags, RIGID_BODY_SIZE)
}

// Typed from 0056d580
/// `bhkCollisionObject::bhkCollisionObject` (Xbox PDB, `thiscall(this, node)`, `RET 4`): the
/// `bhkNiCollisionObject` part for `node`, then the vtable. Answers `this`.
pub fn collision_object_new(e: &mut Engine, this: Ptr, node: Ptr) -> Ptr {
    e.call(COLLISION_OBJECT_BASE_NEW, &args![this, node]);
    e.mem.set_u32(this.addr(), COLLISION_OBJECT_VTABLE);
    this
}

// Typed from 0056d5b0
/// `bhkCollisionObject::GetRTTI` (Xbox PDB, `thiscall(this)`).
pub fn collision_object_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    COLLISION_OBJECT_RTTI
}

// Typed from 0056d5c0
/// `bhkCollisionObject`'s scalar deleting destructor (`thiscall(this, flags)`, `RET 4`; slot 0 of
/// its vtable `0103046c`).
pub fn collision_object_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        scene::FAMILY,
        0x0066_d410,
        scene::tree_collision::destruct_p_collision_object(e, this)
    );
    free_if_asked(e, this, flags, COLLISION_OBJECT_SIZE)
}
