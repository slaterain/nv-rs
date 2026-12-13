//! `BSMain/bsdamagestage1.obj` (Xbox PDB source unit), subsystem `BSMain`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.

use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

/// `00c45220` (named `BSRangeNode::LoadBinary` in the engine map): the base body the
/// wrapper forwards to; `thiscall`, `this` plus one stack word (`RET 4`).
const LOAD_BINARY_BASE: u32 = 0x00c4_5220;

// Typed from 00c4b000
/// Unnamed in the engine map: vtable word 010c2120 of the class in unit `bsdamagestage1.obj`.
/// Forwards `this` and the stream to `00c45220` (`BSRangeNode::LoadBinary`). Returns nothing:
/// Xbox PDB `?LoadBinary@NiObject@@UAAXAAVNiStream@@@Z` is void; `stream` is the `NiStream`
/// reference as an address. Parameter count from the `RET 4` of both bodies.
pub fn fn_00c4b000(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(LOAD_BINARY_BASE, &args![this, stream]);
}

/// `00c452a0` (unnamed in the engine map): the base body the wrapper forwards to;
/// `thiscall`, `this` plus one stack word (`RET 4`).
const LINK_OBJECT_BASE: u32 = 0x00c4_52a0;

// Typed from 00c4b020
/// Unnamed in the engine map: vtable word 010c2124 of the `bsdamagestage1.obj` class, the slot
/// after the `LoadBinary` word 010c2120. Forwards `this` and the stream to `00c452a0`
/// (`bsrangenode.obj`, unnamed; its body calls `NiNode::LinkObject` `00a5e9d0`). Returns
/// nothing: Xbox PDB `?LinkObject@NiObject@@UAAXAAVNiStream@@@Z` is void; `stream` is the
/// `NiStream` reference as an address. Parameter count from the `RET 4` of both bodies.
pub fn fn_00c4b020(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(LINK_OBJECT_BASE, &args![this, stream]);
}

/// `00c452f0` (named `BSRangeNode::SaveBinary` in the engine map): the base body the
/// wrapper forwards to; `thiscall`, `this` plus one stack word (`RET 4`).
const SAVE_BINARY_BASE: u32 = 0x00c4_52f0;

// Typed from 00c4b070
/// Unnamed in the engine map: vtable word 010c212c of the `bsdamagestage1.obj` class, three
/// words after the `LoadBinary` word 010c2120. Forwards `this` and the stream to `00c452f0`
/// (`BSRangeNode::SaveBinary`). Returns nothing: Xbox PDB
/// `?SaveBinary@NiObject@@UAAXAAVNiStream@@@Z` is void; `stream` is the `NiStream` reference
/// as an address. Parameter count from the `RET 4` of both bodies.
pub fn fn_00c4b070(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(SAVE_BINARY_BASE, &args![this, stream]);
}

// Typed from 00c4b210
/// Answers the constant address 01202e8c without reading the receiver. The map names this body `BSDamageStage::GetRTTI`; it takes only `this` (plain `RET`).
pub fn fn_00c4b210(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0120_2e8c
}

/// `BSDamageStage`'s vtable (its class confirmed by the RTTI before it), `operator new`
/// (`cdecl`, `(size)`), `BSRangeNode::BSRangeNode` (`thiscall`, no arguments),
/// `BSRangeNode::CopyMembers` (`thiscall`, `(destination, cloning)`) and
/// `NiNode::UpdateDownwardPass` / `NiNode::UpdateSelectedDownwardPass` (`thiscall`, two
/// words).
const BS_DAMAGE_STAGE_VTABLE: u32 = 0x010c_20d4;
const OPERATOR_NEW: u32 = 0x00aa_13e0;
const RANGE_NODE_CONSTRUCTOR: u32 = 0x00c4_50d0;
const RANGE_NODE_COPY_MEMBERS: u32 = 0x00c4_51b0;
const NI_NODE_UPDATE_DOWNWARD_PASS: u32 = 0x00a5_dd70;
const NI_NODE_UPDATE_SELECTED_DOWNWARD_PASS: u32 = 0x00a5_ded0;

/// A 0xB0-byte block (`operator new`) constructed as a `BSRangeNode` and given
/// `BSDamageStage`'s vtable; null when the allocation fails.
fn new_damage_stage(e: &mut Engine) -> Ptr {
    let block = e.call(OPERATOR_NEW, &args![0xb0u32]).u32();
    if block == 0 {
        return Ptr::NULL;
    }
    e.call(RANGE_NODE_CONSTRUCTOR, &args![block]);
    e.mem.set_u32(block, BS_DAMAGE_STAGE_VTABLE);
    Ptr::new(block)
}

// Typed from 00c4b0c0
/// The `BSDamageStage` factory (unnamed in the map): a 0xB0-byte block constructed as a
/// `BSRangeNode` with `BSDamageStage`'s vtable, or null when the allocation fails.
// Translation incomplete: 00c4b0c0 - SEH exception unwinding is unsupported.
pub fn fn_00c4b0c0(e: &mut Engine) -> Ptr {
    new_damage_stage(e)
}

// Typed from 00c4afa0
/// `BSDamageStage`'s `CopyMembers` (unnamed in the map), `(destination, cloning)`:
/// `BSRangeNode::CopyMembers` with the same arguments.
pub fn fn_00c4afa0(e: &mut Engine, this: Ptr, destination: Ptr, cloning: Ptr) {
    e.call(RANGE_NODE_COPY_MEMBERS, &args![this, destination, cloning]);
}

// Typed from 00c4af00
/// `BSDamageStage::CreateClone` (Xbox PDB), `(cloning)`: a new damage stage (as the factory
/// makes it) and this node's members copied into it (`fn_00c4afa0`, also with a null
/// destination when the allocation failed). Answers the clone.
// Translation incomplete: 00c4af00 - SEH exception unwinding is unsupported.
pub fn bs_damage_stage_create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let clone = new_damage_stage(e);
    typed_call!(FAMILY, 0x00c4_afa0, fn_00c4afa0(e, this, clone, cloning));
    clone
}

// Typed from 00c4b150
/// `BSDamageStage::UpdateDownwardPass` (Xbox PDB): `NiNode::UpdateDownwardPass` with the
/// same two words unless bit 0 of the flags (`NiAVObject::m_uFlags`, +0x30) is set.
pub fn bs_damage_stage_update_downward_pass(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    if e.mem.u32(this.addr() + 0x30) & 1 == 0 {
        e.call(NI_NODE_UPDATE_DOWNWARD_PASS, &args![this, first, second]);
    }
}

// Typed from 00c4b190
/// `BSDamageStage::UpdateSelectedDownwardPass` (Xbox PDB): `NiNode::UpdateSelectedDownwardPass`
/// with the same two words unless bit 0 of the flags (+0x30) is set.
pub fn bs_damage_stage_update_selected_downward_pass(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
) {
    if e.mem.u32(this.addr() + 0x30) & 1 == 0 {
        e.call(
            NI_NODE_UPDATE_SELECTED_DOWNWARD_PASS,
            &args![this, first, second],
        );
    }
}

/// `BSRangeNode::GetViewerStrings` (`00c454c0`), `00c452c0` (unnamed,
/// `BSMain/bsrangenode.obj`) and `BSRangeNode::IsEqual` (`00c45380`):
/// `thiscall`, one word each.
const RANGE_NODE_GET_VIEWER_STRINGS: u32 = 0x00c4_54c0;
const RANGE_NODE_REGISTER_STREAMABLES: u32 = 0x00c4_52c0;
const RANGE_NODE_IS_EQUAL: u32 = 0x00c4_5380;
/// `NiNode::UpdateRigidDownwardPass` (`00a5e1f0`, `thiscall`, two words).
const NI_NODE_UPDATE_RIGID_DOWNWARD_PASS: u32 = 0x00a5_e1f0;
/// `NiGetViewerString` (`00a7d330`, `cdecl`, the class name) and the
/// viewer-string array's `Add` (`0096a610`, `thiscall` on the array, the
/// string's address; the engine map places it in a folded unit).
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const STRINGS_ADD: u32 = 0x0096_a610;
/// `BSDamageStage`'s `NiRTTI` record (its first word is the class name).
const BS_DAMAGE_STAGE_RTTI: u32 = 0x0120_2e8c;

// Typed from 00c4afc0
/// `BSDamageStage::GetViewerStrings` (Xbox PDB): the range-node strings
/// (`00c454c0`), then the class name added through `0096a610` with the
/// address of the local holding it.
pub fn bs_damage_stage_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(RANGE_NODE_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.global::<u32>(BS_DAMAGE_STAGE_RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_ADD, &args![strings, slot]);
    });
}

// Typed from 00c4b040
/// Unnamed in the engine map: the `BSDamageStage` vtable's
/// `RegisterStreamables` slot (word `010c2128`). Answers whether `00c452c0`
/// (the range node's, `thiscall`, the stream) answered nonzero in AL.
pub fn fn_00c4b040(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    e.call(RANGE_NODE_REGISTER_STREAMABLES, &args![this, stream])
        .u8()
        != 0
}

// Typed from 00c4b090
/// Unnamed in the engine map: the `BSDamageStage` vtable's `IsEqual` slot
/// (word `010c2130`). Answers `BSRangeNode::IsEqual` (`00c45380`): its AL as it is.
pub fn fn_00c4b090(e: &mut Engine, this: Ptr, other: Ptr) -> u8 {
    e.call(RANGE_NODE_IS_EQUAL, &args![this, other]).u8()
}

// Typed from 00c4b1d0
/// `BSDamageStage::UpdateRigidDownwardPass` (Xbox PDB):
/// `NiNode::UpdateRigidDownwardPass` with the same two words unless bit 0
/// of the flags (`NiAVObject::m_uFlags`, +0x30) is set.
pub fn bs_damage_stage_update_rigid_downward_pass(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
) {
    if e.mem.u32(this.addr() + 0x30) & 1 == 0 {
        e.call(
            NI_NODE_UPDATE_RIGID_DOWNWARD_PASS,
            &args![this, first, second],
        );
    }
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00c4_afc0, bs_damage_stage_get_viewer_strings(Ptr, Ptr)),
        entry!(0x00c4_b040, fn_00c4b040(Ptr, Ptr)-> bool),
        entry!(0x00c4_b090, fn_00c4b090(Ptr, Ptr)-> u8),
        entry!(
            0x00c4_b1d0,
            bs_damage_stage_update_rigid_downward_pass(Ptr, u32, u32)
        ),
        entry!(0x00c4_b210, fn_00c4b210(Ptr)-> u32),
        entry!(0x00c4_b000, fn_00c4b000(Ptr, Ptr)),
        entry!(0x00c4_b020, fn_00c4b020(Ptr, Ptr)),
        entry!(0x00c4_b070, fn_00c4b070(Ptr, Ptr)),
        entry!(0x00c4_b0c0, fn_00c4b0c0()-> Ptr),
        entry!(0x00c4_afa0, fn_00c4afa0(Ptr, Ptr, Ptr)),
        entry!(0x00c4_af00, bs_damage_stage_create_clone(Ptr, Ptr)-> Ptr),
        entry!(
            0x00c4_b150,
            bs_damage_stage_update_downward_pass(Ptr, u32, u32)
        ),
        entry!(
            0x00c4_b190,
            bs_damage_stage_update_selected_downward_pass(Ptr, u32, u32)
        ),
    ]
}
