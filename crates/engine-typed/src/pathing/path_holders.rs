//! The path object holder (a pointer to a reference-counted object, the count at +0x14) and the
//! destructors of the message queues of `PathingMessage` and `NiPointer<NiAVObject>`.

use super::smoother_arrays::free_if_flagged;
use crate::dispatch::{self, refs};
use engine_core::ptr::Ptr;
use engine_core::{typed_call, Engine};

/// The count's offset in the held object.
const MEMBER: u32 = 0x14;

/// The vtables.
const PATHING_MESSAGE_QUEUE_VTABLE: u32 = 0x0106_d698;
const PATHING_MESSAGE_QUEUE_BASE_VTABLE: u32 = 0x0106_d6b8;
const AV_OBJECT_QUEUE_VTABLE: u32 = 0x0106_d6f0;
const AV_OBJECT_QUEUE_BASE_VTABLE: u32 = 0x0106_d710;

fn acquire_member(e: &mut Engine, object: u32) {
    typed_call!(
        dispatch::FAMILY,
        0x0040_f6e0,
        refs::add_reference(e, Ptr::new(object.wrapping_add(MEMBER)))
    );
}

// Typed from 006ebf60
/// The holder's constructor (`thiscall(this, object)`): stores `object` at `*this`; when it is not
/// null, takes a reference (`0040f6e0`) on its member at +0x14. Returns `this`.
pub fn holder_new(e: &mut Engine, this: Ptr, object: u32) -> Ptr {
    e.mem.set_u32(this.addr(), object);
    if e.mem.u32(this.addr()) != 0 {
        acquire_member(e, object);
    }
    this
}

// Typed from 006ebf30
/// The holder's copy constructor (`thiscall(this, other)`): stores the object `*other` at `*this`
/// and takes a reference on it as [`holder_new`] does. Returns `this`.
pub fn holder_copy(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    let object = e.mem.u32(other.addr());
    e.mem.set_u32(this.addr(), object);
    if e.mem.u32(this.addr()) != 0 {
        let held = e.mem.u32(this.addr());
        acquire_member(e, held);
    }
    this
}

// Typed from 006ebf90
/// The holder's destructor: when the object at `*this` is not null, releases (`00401970`) its member
/// at +0x14.
pub fn holder_drop(e: &mut Engine, this: Ptr) {
    if e.mem.u32(this.addr()) != 0 {
        let member = e.mem.u32(this.addr()).wrapping_add(MEMBER);
        typed_call!(
            dispatch::FAMILY,
            0x0040_1970,
            refs::release(e, Ptr::new(member))
        );
    }
}

// Typed from 006ec1c0
/// The `BSTCommonMessageQueue<PathingMessage>` destructor: stores its vtable `0106d698`, then runs
/// the base destructor ([`pathing_message_queue_base_drop`]).
pub fn pathing_message_queue_drop(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), PATHING_MESSAGE_QUEUE_VTABLE);
    typed_call!(
        super::FAMILY,
        0x006e_c1e0,
        pathing_message_queue_base_drop(e, this)
    );
}

// Typed from 006ec1e0
/// The `BSTMessageQueue<PathingMessage>` destructor: stores its vtable `0106d6b8`.
pub fn pathing_message_queue_base_drop(e: &mut Engine, this: Ptr) {
    e.mem
        .set_u32(this.addr(), PATHING_MESSAGE_QUEUE_BASE_VTABLE);
}

// Typed from 006ec200
/// The scalar deleting destructor of `BSTCommonMessageQueue<PathingMessage>`: the destructor
/// ([`pathing_message_queue_drop`]), then `operator delete` when bit 0 of `flags` is set. Returns
/// `this`.
pub fn pathing_message_queue_scalar_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x006e_c1c0,
        pathing_message_queue_drop(e, this)
    );
    free_if_flagged(e, this, flags)
}

// Typed from 006ec410
/// The `BSTCommonMessageQueue<NiPointer<NiAVObject>>` destructor: stores its vtable `0106d6f0`,
/// then runs the base destructor ([`av_object_queue_base_drop`]).
pub fn av_object_queue_drop(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), AV_OBJECT_QUEUE_VTABLE);
    typed_call!(
        super::FAMILY,
        0x006e_c430,
        av_object_queue_base_drop(e, this)
    );
}

// Typed from 006ec430
/// The `BSTMessageQueue<NiPointer<NiAVObject>>` destructor: stores its vtable `0106d710`.
pub fn av_object_queue_base_drop(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), AV_OBJECT_QUEUE_BASE_VTABLE);
}

// Typed from 006ec450
/// The scalar deleting destructor of `BSTCommonMessageQueue<NiPointer<NiAVObject>>`: the destructor
/// ([`av_object_queue_drop`]), then `operator delete` when bit 0 of `flags` is set. Returns `this`.
pub fn av_object_queue_scalar_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x006e_c410, av_object_queue_drop(e, this));
    free_if_flagged(e, this, flags)
}

// Typed from 006ec480
/// The scalar deleting destructor of `BSTMessageQueue<NiPointer<NiAVObject>>`: the destructor
/// ([`av_object_queue_base_drop`]), then `operator delete` when bit 0 of `flags` is set. Returns
/// `this`.
pub fn av_object_queue_base_scalar_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x006e_c430,
        av_object_queue_base_drop(e, this)
    );
    free_if_flagged(e, this, flags)
}
