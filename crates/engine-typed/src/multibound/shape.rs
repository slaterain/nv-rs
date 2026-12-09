//! `BSMultiBoundShape`: the multibound base shape's own members. Its constructor and
//! `_scalar_deleting_destructor_`, and the vtable slots that forward to the `NiObject` base
//! (`CopyMembers`, `LoadBinary`, `LinkObject`, `RegisterStreamables`, `SaveBinary`, `IsEqual`,
//! `GetViewerStrings`) or answer a constant (`GetRTTI`). The slot numbers below are read from the
//! class's vtable at `010c2324`.
//!
//! The objects stay in guest memory; each function is registered at its exe address.

use crate::crt;
use crate::culling::layout::BSMultiBoundShape;
use crate::scene;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// `BSMultiBoundShape::ms_RTTI`: what `GetRTTI` answers.
const RTTI: u32 = 0x0120_30c0;

/// `NiObject`'s constructor (`00a5d3a0`), destructor (`00a5d3d0`), member copy (`00a5d450`),
/// `LoadBinary` (`00a5d610`), `RegisterStreamables` (`00a5d2f0`), `IsEqual` (`00a5d470`) and
/// `GetViewerStrings` (`00a5d6e0`).
const NI_OBJECT_CONSTRUCTOR: u32 = 0x00a5_d3a0;
const NI_OBJECT_DESTRUCTOR: u32 = 0x00a5_d3d0;
const NI_OBJECT_COPY_MEMBERS: u32 = 0x00a5_d450;
const NI_OBJECT_LOAD_BINARY: u32 = 0x00a5_d610;
const NI_OBJECT_REGISTER_STREAMABLES: u32 = 0x00a5_d2f0;
const NI_OBJECT_IS_EQUAL: u32 = 0x00a5_d470;
const NI_OBJECT_GET_VIEWER_STRINGS: u32 = 0x00a5_d6e0;

// Typed from 00c4f980
/// `BSMultiBoundShape::BSMultiBoundShape`: the `NiObject` constructor, then the class's vtable.
/// Answers `this`.
pub fn constructor(e: &mut Engine, this: Ptr<BSMultiBoundShape>) -> Ptr {
    e.call(NI_OBJECT_CONSTRUCTOR, &args![this]);
    e.mem.set_u32(this.addr(), 0x010c_2324);
    this.cast()
}

// Typed from 00c4f9a0
/// Vtable slot +0x48 (`CreateClone` in the Xbox PDB's slot order): answers `this`; the one stack
/// word is never read.
pub fn create_clone_forward(_e: &mut Engine, this: Ptr<BSMultiBoundShape>, _process: u32) -> Ptr {
    this.cast()
}

// Typed from 00c4f9b0
/// `BSMultiBoundShape::CopyMembers`: the `NiObject` member copy into `target` with the cloning
/// process, then the cull result (+8) copied to `target`.
pub fn copy_members(
    e: &mut Engine,
    this: Ptr<BSMultiBoundShape>,
    target: Ptr<BSMultiBoundShape>,
    cloning_process: u32,
) {
    e.call(
        NI_OBJECT_COPY_MEMBERS,
        &args![this, target, cloning_process],
    );
    let cull_result = e.get(this, BSMultiBoundShape::kCullResult);
    e.set(target, BSMultiBoundShape::kCullResult, cull_result);
}

// Typed from 00c4f9f0
/// `BSMultiBoundShape::LoadBinary`, vtable slot +0x4c: forwards the stream to
/// `NiObject::LoadBinary`.
pub fn load_binary(e: &mut Engine, this: Ptr<BSMultiBoundShape>, stream: Ptr) {
    e.call(NI_OBJECT_LOAD_BINARY, &args![this, stream]);
}

// Typed from 00c4fa10
/// Vtable slot +0x50 (`LinkObject` in the Xbox PDB's slot order): forwards the stream to the
/// empty function `00a89af0`.
pub fn link_object_forward(e: &mut Engine, this: Ptr<BSMultiBoundShape>, stream: Ptr) {
    typed_call!(
        scene::FAMILY,
        0x00a8_9af0,
        scene::helpers::nothing(e, this.cast(), stream.addr())
    );
}

// Typed from 00c4fa30
/// `BSMultiBoundShape::RegisterStreamables`, vtable slot +0x54: `NiObject::RegisterStreamables`,
/// normalized to false for a zero `AL` and true otherwise.
pub fn register_streamables(
    e: &mut Engine,
    this: Ptr<BSMultiBoundShape>,
    stream: Ptr,
) -> bool {
    e.call(NI_OBJECT_REGISTER_STREAMABLES, &args![this, stream])
        .bool()
}

// Typed from 00c4fa60
/// Vtable slot +0x58 (`SaveBinary` in the Xbox PDB's slot order; the engine map names this body
/// after slot +0x50, whose body is identical): forwards the stream to `00a89af0`.
pub fn save_binary_forward(e: &mut Engine, this: Ptr<BSMultiBoundShape>, stream: Ptr) {
    typed_call!(
        scene::FAMILY,
        0x00a8_9af0,
        scene::helpers::nothing(e, this.cast(), stream.addr())
    );
}

// Typed from 00c4fa80
/// `BSMultiBoundShape::IsEqual`, vtable slot +0x5c: the result byte of `NiObject::IsEqual`.
pub fn is_equal(
    e: &mut Engine,
    this: Ptr<BSMultiBoundShape>,
    other: Ptr<BSMultiBoundShape>,
) -> u8 {
    e.call(NI_OBJECT_IS_EQUAL, &args![this, other]).u8()
}

// Typed from 00c4fab0
/// Vtable slot +0x60 (`GetViewerStrings`): forwards the string array to
/// `NiObject::GetViewerStrings`.
pub fn get_viewer_strings(
    e: &mut Engine,
    this: Ptr<BSMultiBoundShape>,
    strings: Ptr,
) {
    e.call(NI_OBJECT_GET_VIEWER_STRINGS, &args![this, strings]);
}

// Typed from 00c4fad0
/// `BSMultiBoundShape::_scalar_deleting_destructor_`, vtable slot 0: the `NiObject` destructor and,
/// when bit 0 of `flags` is set, the sized free of the 0xc bytes. Answers `this`.
pub fn scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<BSMultiBoundShape>,
    flags: u32,
) -> Ptr {
    e.call(NI_OBJECT_DESTRUCTOR, &args![this]);
    if flags & 1 != 0 {
        typed_call!(
            crt::FAMILY,
            0x00aa_1460,
            crt::ni_file::free_sized(e, this.addr(), 0xc)
        );
    }
    this.cast()
}

// Typed from 00c4fb00
/// `BSMultiBoundShape::GetRTTI`, vtable slot +8: the class's static RTTI address.
pub fn get_rtti(_e: &mut Engine) -> u32 {
    RTTI
}
