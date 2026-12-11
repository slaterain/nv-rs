//! `BSMain/bsmultibound.obj` (Xbox PDB source unit), subsystem `BSMain`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.
//!
//! A `BSMultiBound` is a `NiObject` that holds a reference-counted
//! `BSMultiBoundShape` (`spShape`, +0xC) and the frame number its bound was
//! last updated (`uiBoundFrameCount`, +8). It is 0x10 bytes; its vtable is
//! at `010c0f7c`.
//!
//! The constructor, the destructor, `CreateClone` and the factory
//! (`fn_00c361a0`) carry the compiler's C++ exception-unwinding frame, which
//! is not translated; they are marked `Translation incomplete`.

use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

/// Address of the `BSMultiBound` vtable.
pub(crate) const BS_MULTI_BOUND_VTABLE: u32 = 0x010c_0f7c;
/// Address of `BSMultiBound`'s run-time type information (`GetRTTI`'s result).
const BS_MULTI_BOUND_RTTI: u32 = 0x0120_2810;
/// Size of a `BSMultiBound`.
pub(crate) const BS_MULTI_BOUND_SIZE: u32 = 0x10;

/// `NiObject::NiObject()`, thiscall, no arguments.
const NI_OBJECT_CONSTRUCT: u32 = 0x00a5_d3a0;
/// The `NiObject` destructor body the `BSMultiBound` destructor ends with
/// (thiscall, no arguments).
const NI_OBJECT_DESTRUCT: u32 = 0x00a5_d3d0;
/// `NiObject::CopyMembers(this, target, cloneProcess)`.
const NI_OBJECT_COPY_MEMBERS: u32 = 0x00a5_d450;
/// `NiObject::LoadBinary(this, stream)` (Xbox PDB).
const NI_OBJECT_LOAD_BINARY: u32 = 0x00a5_d610;
/// `NiObject::RegisterStreamables(this, stream)` (Xbox PDB): bool.
const NI_OBJECT_REGISTER_STREAMABLES: u32 = 0x00a5_d2f0;
/// `NiObject::IsEqual(this, other)` (Xbox PDB): bool.
const NI_OBJECT_IS_EQUAL: u32 = 0x00a5_d470;
/// `NiObject::GetViewerStrings(this, strings)` (Xbox PDB).
const NI_OBJECT_GET_VIEWER_STRINGS: u32 = 0x00a5_d6e0;
/// A one-word method of the stream (`this` = the stream) the engine map has
/// no name for; `LoadBinary` calls it after the base class.
const STREAM_AFTER_LOAD: u32 = 0x00a6_45b0;
/// `NiStream::GetObjectFromLinkID()` (Xbox PDB), `this` the stream.
const NI_STREAM_GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
/// The empty stub (`RET 4`) that `LinkObject` and `SaveBinary` call first
/// (`this`, stream).
const LINK_STUB: u32 = 0x00a8_9af0;
/// The `NiPointer` assignment (`this` = the holder, then the new pointer;
/// returns the holder).
const NI_POINTER_ASSIGN: u32 = 0x0066_b0d0;
/// `operator new(size)` (cdecl) and `operator delete(block, size)` (cdecl).
const OPERATOR_NEW: u32 = 0x00aa_13e0;
const OPERATOR_DELETE_SIZED: u32 = 0x00aa_1460;
/// Import slots of `InterlockedIncrement` and `InterlockedDecrement`.
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

/// Vtable slots (byte offsets) used by this unit.
/// `NiObject::CreateClone` (slot 0x48), `RegisterStreamables` (0x54) and the
/// stream's slot 0x30, as the code indexes them.
const SLOT_CREATE_CLONE: u32 = 0x48;
const SLOT_REGISTER_STREAMABLES: u32 = 0x54;
const SLOT_STREAM_SAVE_LINK: u32 = 0x30;
/// The shape's `QPointWithin` (slot 0xB4).
const SLOT_SHAPE_POINT_WITHIN: u32 = 0xb4;
/// `NiRefObject::DeleteThis` (slot 4), called when a reference count falls
/// to zero.
const SLOT_DELETE_THIS: u32 = 0x04;

crate::image! {
    /// `BSMultiBound` (Xbox PDB), 0x10 bytes on PC.
    pub struct BSMultiBound / BSMultiBoundImage: 0x10 {
0x0 reserved_0: [u8; 8],
0x08 uiBoundFrameCount: u32,
0x0C spShape: Ptr = u32,
}
}

/// Drops one reference to `object` (the body of the `NiPointer` destructor):
/// the count is at +4 and `DeleteThis` (vtable slot 4) runs when it reaches
/// zero.
fn release(e: &mut Engine, object: Ptr) {
    let count = e
        .call(INTERLOCKED_DECREMENT, &args![object.addr() + 4])
        .u32();
    if count == 0 {
        e.vcall(object.addr(), SLOT_DELETE_THIS, &args![]);
    }
}

// Typed from 00c35e00
/// `BSMultiBound::BSMultiBound` (Xbox PDB): builds the `NiObject` base, sets
/// the vtable, clears the shape pointer (the `NiPointer` constructor's
/// increment of a null pointer never runs) and the frame count, and assigns
/// null to the holder. Returns `this`.
// Translation incomplete: 00c35e00 - C++ exception unwinding frame is not translated.
pub fn bs_multi_bound_bs_multi_bound(e: &mut Engine, this: Ptr<BSMultiBound>) -> Ptr<BSMultiBound> {
    e.call(NI_OBJECT_CONSTRUCT, &args![this]);
    e.mem.set_u32(this.addr(), BS_MULTI_BOUND_VTABLE);
    e.set(this, BSMultiBound::spShape, Ptr::NULL);
    let shape = e.get(this, BSMultiBound::spShape);
    if !shape.is_null() {
        e.call(INTERLOCKED_INCREMENT, &args![shape.addr() + 4]);
    }
    e.set(this, BSMultiBound::uiBoundFrameCount, 0);
    e.call(NI_POINTER_ASSIGN, &args![this.addr() + 0xc, 0u32]);
    this
}

// Typed from 00c35eb0
/// The `BSMultiBound` destructor body (the engine map has no name for it):
/// restores the vtable, releases the shape, then runs the `NiObject`
/// destructor body.
// Translation incomplete: 00c35eb0 - C++ exception unwinding frame is not translated.
pub fn fn_00c35eb0(e: &mut Engine, this: Ptr<BSMultiBound>) {
    e.mem.set_u32(this.addr(), BS_MULTI_BOUND_VTABLE);
    e.call(NI_POINTER_ASSIGN, &args![this.addr() + 0xc, 0u32]);
    let shape = e.get(this, BSMultiBound::spShape);
    if !shape.is_null() {
        release(e, shape);
    }
    e.call(NI_OBJECT_DESTRUCT, &args![this]);
}

// Typed from 00c35f50
/// `BSMultiBound::CreateClone` (Xbox PDB): allocates and constructs a new
/// `BSMultiBound`, copies this one's members into it and returns it (null if
/// the allocation failed; `CopyMembers` still runs, as in the game).
// Translation incomplete: 00c35f50 - C++ exception unwinding frame is not translated.
pub fn bs_multi_bound_create_clone(
    e: &mut Engine,
    this: Ptr<BSMultiBound>,
    clone_process: u32,
) -> Ptr<BSMultiBound> {
    let block = e
        .call(OPERATOR_NEW, &args![BS_MULTI_BOUND_SIZE])
        .ptr::<BSMultiBound>();
    let clone = if block.is_null() {
        Ptr::NULL
    } else {
        typed_call!(FAMILY, 0x00c3_5e00, bs_multi_bound_bs_multi_bound(e, block))
    };
    typed_call!(
        FAMILY,
        0x00c3_5fe0,
        bs_multi_bound_copy_members(e, this, clone, clone_process)
    );
    clone
}

// Typed from 00c35fe0
/// `BSMultiBound::CopyMembers` (Xbox PDB): copies the base members into
/// `target`, then gives it a clone of this one's shape (`CreateClone`, vtable
/// slot 0x48, with the clone process).
pub fn bs_multi_bound_copy_members(
    e: &mut Engine,
    this: Ptr<BSMultiBound>,
    target: Ptr<BSMultiBound>,
    clone_process: u32,
) {
    e.call(NI_OBJECT_COPY_MEMBERS, &args![this, target, clone_process]);
    let shape = e.get(this, BSMultiBound::spShape);
    let shape_clone = e
        .vcall(shape.addr(), SLOT_CREATE_CLONE, &args![clone_process])
        .u32();
    e.call(NI_POINTER_ASSIGN, &args![target.addr() + 0xc, shape_clone]);
}

// Typed from 00c36040
/// `BSMultiBound::LoadBinary` (Xbox PDB): loads the `NiObject` base, then
/// calls the stream method `00a645b0` (unnamed in the engine map) on the
/// stream.
pub fn bs_multi_bound_load_binary(e: &mut Engine, this: Ptr<BSMultiBound>, stream: Ptr) {
    e.call(NI_OBJECT_LOAD_BINARY, &args![this, stream]);
    e.call(STREAM_AFTER_LOAD, &args![stream]);
}

// Typed from 00c36070
/// `BSMultiBound::LinkObject` (Xbox PDB): calls the empty stub `00a89af0`
/// and takes the next object from the stream's link IDs into the shape
/// holder.
pub fn bs_multi_bound_link_object(e: &mut Engine, this: Ptr<BSMultiBound>, stream: Ptr) {
    e.call(LINK_STUB, &args![this, stream]);
    let object = e
        .call(NI_STREAM_GET_OBJECT_FROM_LINK_ID, &args![stream])
        .u32();
    e.call(NI_POINTER_ASSIGN, &args![this.addr() + 0xc, object]);
}

// Typed from 00c360a0
/// `BSMultiBound::RegisterStreamables` (Xbox PDB): registers the base class;
/// when that succeeds, registers the shape too (`RegisterStreamables`, vtable
/// slot 0x54). Returns whether the base class registered.
pub fn bs_multi_bound_register_streamables(
    e: &mut Engine,
    this: Ptr<BSMultiBound>,
    stream: Ptr,
) -> bool {
    if !e
        .call(NI_OBJECT_REGISTER_STREAMABLES, &args![this, stream])
        .bool()
    {
        return false;
    }
    let shape = e.get(this, BSMultiBound::spShape);
    e.vcall(shape.addr(), SLOT_REGISTER_STREAMABLES, &args![stream]);
    true
}

// Typed from 00c360f0
/// `BSMultiBound::SaveBinary` (Xbox PDB): calls the empty stub `00a89af0`,
/// then writes the shape's link through the stream's vtable slot 0x30.
pub fn bs_multi_bound_save_binary(e: &mut Engine, this: Ptr<BSMultiBound>, stream: Ptr) {
    e.call(LINK_STUB, &args![this, stream]);
    let shape = e.get(this, BSMultiBound::spShape);
    e.vcall(stream.addr(), SLOT_STREAM_SAVE_LINK, &args![shape]);
}

// Typed from 00c36130
/// `BSMultiBound::IsEqual` (Xbox PDB): true when both the shape pointers and
/// the bound frame counts are equal. The base class `IsEqual` runs first but
/// its result is overwritten, as in the game.
pub fn bs_multi_bound_is_equal(
    e: &mut Engine,
    this: Ptr<BSMultiBound>,
    other: Ptr<BSMultiBound>,
) -> bool {
    e.call(NI_OBJECT_IS_EQUAL, &args![this, other]);
    e.get(this, BSMultiBound::spShape) == e.get(other, BSMultiBound::spShape)
        && e.get(this, BSMultiBound::uiBoundFrameCount)
            == e.get(other, BSMultiBound::uiBoundFrameCount)
}

// Typed from 00c361a0
/// Factory for the run-time type information: allocates a `BSMultiBound` and
/// constructs it (null if the allocation failed).
// Translation incomplete: 00c361a0 - C++ exception unwinding frame is not translated.
pub fn fn_00c361a0(e: &mut Engine) -> Ptr<BSMultiBound> {
    let block = e
        .call(OPERATOR_NEW, &args![BS_MULTI_BOUND_SIZE])
        .ptr::<BSMultiBound>();
    if block.is_null() {
        Ptr::NULL
    } else {
        typed_call!(FAMILY, 0x00c3_5e00, bs_multi_bound_bs_multi_bound(e, block))
    }
}

// Typed from 00c36220
/// The `BSMultiBound` vtable's slot 0x60 (`GetViewerStrings`): forwards to
/// `NiObject::GetViewerStrings`.
pub fn fn_00c36220(e: &mut Engine, this: Ptr<BSMultiBound>, strings: Ptr) {
    e.call(NI_OBJECT_GET_VIEWER_STRINGS, &args![this, strings]);
}

// Typed from 00c36240
/// `BSMultiBound::QPointWithin` (Xbox PDB): false without a shape, otherwise
/// the shape's `QPointWithin` (vtable slot 0xB4) on the point.
pub fn bs_multi_bound_q_point_within(e: &mut Engine, this: Ptr<BSMultiBound>, point: Ptr) -> bool {
    let shape = e.get(this, BSMultiBound::spShape);
    if shape.is_null() {
        return false;
    }
    e.vcall(shape.addr(), SLOT_SHAPE_POINT_WITHIN, &args![point])
        .bool()
}

// Typed from 00c36290
/// `BSMultiBound::_scalar_deleting_destructor_` (Xbox PDB): runs the
/// destructor body and, when bit 0 of `flags` is set, frees the 0x10 bytes.
/// Returns `this`.
pub fn bs_multi_bound_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<BSMultiBound>,
    flags: u32,
) -> Ptr<BSMultiBound> {
    typed_call!(FAMILY, 0x00c3_5eb0, fn_00c35eb0(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE_SIZED, &args![this, BS_MULTI_BOUND_SIZE]);
    }
    this
}

// Typed from 00c362c0
/// The `NiPointer` destructor for a `BSMultiBoundShape` holder (fastcall:
/// `holder` is the address of the pointer): releases the held object, if
/// any; the holder keeps its value.
pub fn fn_00c362c0(e: &mut Engine, holder: Ptr) {
    let object = Ptr::<()>::new(e.mem.u32(holder.addr()));
    if !object.is_null() {
        release(e, object);
    }
}

// Typed from 00c36300
/// `BSMultiBound::GetRTTI` (Xbox PDB): the address of the class's run-time
/// type information.
pub fn bs_multi_bound_get_rtti(_e: &mut Engine, _this: Ptr<BSMultiBound>) -> u32 {
    BS_MULTI_BOUND_RTTI
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00c3_5e00,
            bs_multi_bound_bs_multi_bound(Ptr<BSMultiBound>) -> Ptr<BSMultiBound>
        ),
        entry!(0x00c3_5eb0, fn_00c35eb0(Ptr<BSMultiBound>)),
        entry!(
            0x00c3_5f50,
            bs_multi_bound_create_clone(Ptr<BSMultiBound>, u32) -> Ptr<BSMultiBound>
        ),
        entry!(
            0x00c3_5fe0,
            bs_multi_bound_copy_members(Ptr<BSMultiBound>, Ptr<BSMultiBound>, u32)
        ),
        entry!(
            0x00c3_6040,
            bs_multi_bound_load_binary(Ptr<BSMultiBound>, Ptr)
        ),
        entry!(
            0x00c3_6070,
            bs_multi_bound_link_object(Ptr<BSMultiBound>, Ptr)
        ),
        entry!(
            0x00c3_60a0,
            bs_multi_bound_register_streamables(Ptr<BSMultiBound>, Ptr) -> bool
        ),
        entry!(
            0x00c3_60f0,
            bs_multi_bound_save_binary(Ptr<BSMultiBound>, Ptr)
        ),
        entry!(
            0x00c3_6130,
            bs_multi_bound_is_equal(Ptr<BSMultiBound>, Ptr<BSMultiBound>) -> bool
        ),
        entry!(0x00c3_61a0, fn_00c361a0()-> Ptr<BSMultiBound>),
        entry!(0x00c3_6220, fn_00c36220(Ptr<BSMultiBound>, Ptr)),
        entry!(
            0x00c3_6240,
            bs_multi_bound_q_point_within(Ptr<BSMultiBound>, Ptr) -> bool
        ),
        entry!(
            0x00c3_6290,
            bs_multi_bound_scalar_deleting_destructor(Ptr<BSMultiBound>, u32) -> Ptr<BSMultiBound>
        ),
        entry!(0x00c3_62c0, fn_00c362c0(Ptr)),
        entry!(
            0x00c3_6300,
            bs_multi_bound_get_rtti(Ptr<BSMultiBound>) -> u32
        ),
    ]
}
