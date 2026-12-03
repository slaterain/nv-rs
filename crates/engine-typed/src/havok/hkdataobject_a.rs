//! The Havok SDK's `hkdataobject` handles, the first part: the class handle's constructor,
//! destructor, null test, name, version, parent and world, the class's member counts and record
//! lookup, and the object handle's constructor, copy constructor, destructor, handle, class and
//! keyed record operator. A handle is one word, the pointer to its implementation; a call on it is
//! a virtual call through the implementation's vtable at the byte offset the translation passes.
//! The implementation's 16-bit count is at +6 and its 32-bit count at +8. Main-thread code, no
//! floats.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// Adds a reference to a handle's implementation, as `00dba760`'s translation does: the 16-bit
/// count at +6 and the 32-bit count at +8 both go up by one, when there is an implementation.
fn add_reference(e: &mut Engine, implementation: u32) {
    if implementation != 0 {
        let small = e.mem.u16(implementation + 6).wrapping_add(1);
        e.mem.set_u16(implementation + 6, small);
        let big = e.mem.u32(implementation + 8).wrapping_add(1);
        e.mem.set_u32(implementation + 8, big);
    }
}

/// Drops a reference of a handle's implementation, as `00dba7f0`'s translation does: both counts
/// go down by one and, when the 32-bit count reaches zero, the implementation's deleting
/// destructor (slot 0) runs with flag 1.
fn release_reference(e: &mut Engine, implementation: u32) {
    if implementation != 0 {
        let small = e.mem.u16(implementation + 6).wrapping_add(0xffff);
        e.mem.set_u16(implementation + 6, small);
        let big = e.mem.u32(implementation + 8).wrapping_add(0xffff_ffff);
        e.mem.set_u32(implementation + 8, big);
        if big == 0 {
            e.vcall(implementation, 0, &args![1u32]);
        }
    }
}

// Typed from 00dba650
/// `hkDataClass::hkDataClass` (Xbox PDB): stores the implementation pointer at `this + 0` (no
/// reference is taken). Returns `this`.
pub fn hk_data_class_constructor(e: &mut Engine, this: Ptr, implementation: u32) -> Ptr {
    e.mem.set_u32(this.addr(), implementation);
    this
}

// Typed from 00dba660
/// `hkDataClass::~hkDataClass` (Xbox PDB): does nothing (the exe's body is a bare `RET`).
pub fn hk_data_class_destructor(_e: &mut Engine, _this: Ptr) {}

// Typed from 00dba670
/// `hkDataClass::isNull` (Xbox PDB): whether the implementation pointer at `this + 0` is null.
pub fn hk_data_class_is_null(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr()) == 0
}

// Typed from 00dba680
/// `hkDataClass::getName` (Xbox PDB): the implementation's slot `0x8` called with no arguments;
/// its result is returned.
pub fn hk_data_class_get_name(e: &mut Engine, this: Ptr) -> u32 {
    let implementation = e.mem.u32(this.addr());
    e.vcall(implementation, 0x8, &args![]).u32()
}

// Typed from 00dba690
/// `hkDataClass::getVersion` (Xbox PDB): the implementation's slot `0xc` called with no
/// arguments; its result is returned.
pub fn hk_data_class_get_version(e: &mut Engine, this: Ptr) -> u32 {
    let implementation = e.mem.u32(this.addr());
    e.vcall(implementation, 0xc, &args![]).u32()
}

// Typed from 00dba6a0
/// `hkDataClass::getParent` (Xbox PDB): builds the parent class handle in `out` from the
/// implementation's slot `0x10` result. Returns `out`.
pub fn hk_data_class_get_parent(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let implementation = e.mem.u32(this.addr());
    let parent = e.vcall(implementation, 0x10, &args![]).u32();
    typed_call!(
        FAMILY,
        0x00db_a650,
        hk_data_class_constructor(e, out, parent)
    )
}

// Typed from 00dba6c0
/// `hkDataClass::getWorld` (Xbox PDB): the implementation's slot `0x4` called with no arguments;
/// its result is returned.
pub fn hk_data_class_get_world(e: &mut Engine, this: Ptr) -> u32 {
    let implementation = e.mem.u32(this.addr());
    e.vcall(implementation, 0x4, &args![]).u32()
}

// Typed from 00dba6f0
/// `hkDataClass::getNumDeclaredMembers` (Xbox PDB): the implementation's slot `0x18` called with
/// no arguments; its count is returned.
pub fn hk_data_class_get_num_declared_members(e: &mut Engine, this: Ptr) -> i32 {
    let implementation = e.mem.u32(this.addr());
    e.vcall(implementation, 0x18, &args![]).i32()
}

// Typed from 00dba720
/// Not named by the engine map. Forwards to the implementation's slot `0x28` the two words every
/// caller pushes (an index and the address of a zeroed 0x14-byte record the callee fills); its
/// result is returned.
pub fn fn_00dba720(e: &mut Engine, this: Ptr, index: u32, record: u32) -> u32 {
    let implementation = e.mem.u32(this.addr());
    e.vcall(implementation, 0x28, &args![index, record]).u32()
}

// Typed from 00dba730
/// `hkDataClass::getNumMembers` (Xbox PDB): the implementation's slot `0x24` called with no
/// arguments; its count is returned.
pub fn hk_data_class_get_num_members(e: &mut Engine, this: Ptr) -> i32 {
    let implementation = e.mem.u32(this.addr());
    e.vcall(implementation, 0x24, &args![]).i32()
}

// Typed from 00dba740
/// Not named by the engine map. Forwards to the implementation's slot `0x2c` the one word every
/// caller pushes; its result is returned.
pub fn fn_00dba740(e: &mut Engine, this: Ptr, argument: u32) -> u32 {
    let implementation = e.mem.u32(this.addr());
    e.vcall(implementation, 0x2c, &args![argument]).u32()
}

// Typed from 00dba760
/// `hkDataObject::hkDataObject` (Xbox PDB): stores the implementation pointer at `this + 0` and,
/// when it is not null, adds a reference (16-bit count at +6, 32-bit count at +8). Returns
/// `this`.
pub fn hk_data_object_constructor(e: &mut Engine, this: Ptr, implementation: u32) -> Ptr {
    e.mem.set_u32(this.addr(), implementation);
    add_reference(e, implementation);
    this
}

// Typed from 00dba780
/// `hkDataObject::hkDataObject` copy constructor (Xbox PDB): takes the implementation pointer of
/// `other` (`other + 0`), stores it at `this + 0` and adds a reference when it is not null.
/// Returns `this`.
pub fn hk_data_object_constructor_ov2(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    let implementation = e.mem.u32(other.addr());
    e.mem.set_u32(this.addr(), implementation);
    add_reference(e, implementation);
    this
}

// Typed from 00dba7f0
/// `hkDataObject::~hkDataObject` (Xbox PDB): drops the reference on the implementation at
/// `this + 0` when it is not null; at zero the implementation's slot `0` (deleting destructor)
/// runs with flag 1.
pub fn hk_data_object_destructor(e: &mut Engine, this: Ptr) {
    let implementation = e.mem.u32(this.addr());
    release_reference(e, implementation);
}

// Typed from 00dba810
/// `hkDataObject::getHandle` (Xbox PDB): writes the object's two-word handle to `out`. With an
/// implementation the words are those of the record its slot `0x4` returns (the slot gets the
/// address of a scratch record); without one they are zero. Returns `out`.
pub fn hk_data_object_get_handle(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let implementation = e.mem.u32(this.addr());
    e.with_stack(0x10, |e, scratch| {
        let handle = if implementation != 0 {
            e.vcall(implementation, 0x4, &args![scratch.addr() + 8])
                .u32()
        } else {
            scratch.addr()
        };
        let low = e.mem.u32(handle);
        let high = e.mem.u32(handle + 4);
        e.mem.set_u32(out.addr() + 4, high);
        e.mem.set_u32(out.addr(), low);
        out
    })
}

// Typed from 00dba850
/// `hkDataObject::getClass` (Xbox PDB): builds the class handle of the object in `out` from the
/// implementation's slot `0x8` result. Returns `out`.
pub fn hk_data_object_get_class(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let implementation = e.mem.u32(this.addr());
    let class = e.vcall(implementation, 0x8, &args![]).u32();
    typed_call!(
        FAMILY,
        0x00db_a650,
        hk_data_class_constructor(e, out, class)
    )
}

// Typed from 00dba870
/// `hkDataObject::operator_` (engine map name, the operator is unconfirmed): the implementation's
/// slot `0xc` is called with the result record `out` and `key`. Returns `out`.
pub fn hk_data_object_operator(e: &mut Engine, this: Ptr, out: Ptr, key: u32) -> Ptr {
    let implementation = e.mem.u32(this.addr());
    e.vcall(implementation, 0xc, &args![out, key]);
    out
}
