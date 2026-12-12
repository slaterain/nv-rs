//! `BSMain/bsdebrisnode.obj` (Xbox PDB source unit), subsystem `BSMain`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.
//!
//! `BSDebrisNode` is a `BSRangeNode` (0xB0 bytes on PC) that adds no members:
//! its methods forward to the `BSRangeNode` ones, and `GetViewerStrings`
//! adds the class name. The C++ exception-unwinding frames of `CreateClone`
//! and of the factory `00c4ae60` are not translated; those two carry the
//! `Translation incomplete` marker.

use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

/// Address of the `BSDebrisNode` vtable.
pub(crate) const BS_DEBRIS_NODE_VTABLE: u32 = 0x010c_1fc4;
/// Address of `BSDebrisNode`'s run-time type information (`GetRTTI`'s
/// result); its first word is the class name the viewer strings use.
pub(crate) const BS_DEBRIS_NODE_RTTI: u32 = 0x0120_2e84;
/// Size of a `BSDebrisNode` on PC (the Xbox build is 0xE0).
pub(crate) const BS_DEBRIS_NODE_SIZE: u32 = 0xb0;

/// The allocator `00aa13e0` (cdecl, size): returns the block.
const ALLOCATE: u32 = 0x00aa_13e0;
/// `BSRangeNode::BSRangeNode` (Xbox PDB), thiscall, no arguments.
const BS_RANGE_NODE_CONSTRUCT: u32 = 0x00c4_50d0;
/// `BSRangeNode::CopyMembers(this, target, cloneProcess)` (Xbox PDB).
const BS_RANGE_NODE_COPY_MEMBERS: u32 = 0x00c4_51b0;
/// `BSRangeNode::GetViewerStrings(this, strings)` (Xbox PDB).
const BS_RANGE_NODE_GET_VIEWER_STRINGS: u32 = 0x00c4_54c0;
/// `BSRangeNode::LoadBinary(this, stream)` (Xbox PDB).
const BS_RANGE_NODE_LOAD_BINARY: u32 = 0x00c4_5220;
/// A one-argument `BSRangeNode` method the engine map has no name for (the
/// one `00c4adc0` forwards to).
const BS_RANGE_NODE_LINK_STREAM: u32 = 0x00c4_52a0;
/// A one-argument `BSRangeNode` method returning a byte, unnamed in the
/// engine map (the one `00c4ade0` forwards to).
const BS_RANGE_NODE_REGISTER_STREAM: u32 = 0x00c4_52c0;
/// `BSRangeNode::SaveBinary(this, stream)` (Xbox PDB).
const BS_RANGE_NODE_SAVE_BINARY: u32 = 0x00c4_52f0;
/// `BSRangeNode::IsEqual(this, other)` (Xbox PDB): result in `AL`.
const BS_RANGE_NODE_IS_EQUAL: u32 = 0x00c4_5380;
/// `NiGetViewerString(name)` (Xbox PDB), cdecl: returns the new string.
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
/// Appends the string whose address is passed to the viewer-string array
/// (`this` = the array; its body grows the `NiTArray` with `SetAtGrow`).
const VIEWER_STRINGS_ADD: u32 = 0x0096_a610;

crate::image! {
    /// `BSDebrisNode` (Xbox PDB), 0xB0 bytes on PC: a `BSRangeNode` with no
    /// members of its own.
    pub struct BSDebrisNode / BSDebrisNodeImage: 0xb0 {
0x0 reserved_0: [u8; 176],
}
}

type Node = Ptr<BSDebrisNode>;

/// Allocates and constructs a `BSDebrisNode` (null when the allocation
/// failed), as `CreateClone` and the factory do.
fn new_debris_node(e: &mut Engine) -> Node {
    let block = e.call(ALLOCATE, &args![BS_DEBRIS_NODE_SIZE]).u32();
    if block == 0 {
        return Ptr::NULL;
    }
    e.call(BS_RANGE_NODE_CONSTRUCT, &args![block]);
    e.mem.set_u32(block, BS_DEBRIS_NODE_VTABLE);
    Ptr::new(block)
}

// Typed from 00c4aca0
/// `BSDebrisNode::CreateClone` (Xbox PDB): allocates 0xB0 bytes, builds a
/// `BSRangeNode` in them with the `BSDebrisNode` vtable (null if the
/// allocation failed) and copies this node's members into it
/// (`00c4ad40`, which also runs on a null result, as in the game).
// Translation incomplete: 00c4aca0 - C++ exception unwinding frame is not translated.
pub fn bs_debris_node_create_clone(e: &mut Engine, this: Node, clone_process: u32) -> Node {
    let clone = new_debris_node(e);
    typed_call!(
        FAMILY,
        0x00c4_ad40,
        fn_00c4ad40(e, this, clone, clone_process)
    );
    clone
}

// Typed from 00c4ad40
/// The `CopyMembers` that `CreateClone` calls: forwards to
/// `BSRangeNode::CopyMembers`.
pub fn fn_00c4ad40(e: &mut Engine, this: Node, target: Node, clone_process: u32) {
    e.call(
        BS_RANGE_NODE_COPY_MEMBERS,
        &args![this, target, clone_process],
    );
}

// Typed from 00c4ad60
/// `BSDebrisNode::GetViewerStrings` (Xbox PDB): the `BSRangeNode` strings,
/// then `NiGetViewerString` of the class name (the first word of the
/// run-time type information) appended to `strings`.
pub fn bs_debris_node_get_viewer_strings(e: &mut Engine, this: Node, strings: Ptr) {
    e.call(BS_RANGE_NODE_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.mem.u32(BS_DEBRIS_NODE_RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(VIEWER_STRINGS_ADD, &args![strings, slot]);
    });
}

// Typed from 00c4ada0
/// The `BSDebrisNode` `LoadBinary`: forwards to `BSRangeNode::LoadBinary`.
pub fn fn_00c4ada0(e: &mut Engine, this: Node, stream: Ptr) {
    e.call(BS_RANGE_NODE_LOAD_BINARY, &args![this, stream]);
}

// Typed from 00c4adc0
/// Forwards its one argument to the `BSRangeNode` method `00c452a0`.
pub fn fn_00c4adc0(e: &mut Engine, this: Node, stream: Ptr) {
    e.call(BS_RANGE_NODE_LINK_STREAM, &args![this, stream]);
}

// Typed from 00c4ade0
/// Forwards its one argument to the `BSRangeNode` method `00c452c0` and
/// returns whether its byte result is non-zero.
pub fn fn_00c4ade0(e: &mut Engine, this: Node, stream: Ptr) -> bool {
    e.call(BS_RANGE_NODE_REGISTER_STREAM, &args![this, stream])
        .u8()
        != 0
}

// Typed from 00c4ae10
/// The `BSDebrisNode` `SaveBinary`: forwards to `BSRangeNode::SaveBinary`.
pub fn fn_00c4ae10(e: &mut Engine, this: Node, stream: Ptr) {
    e.call(BS_RANGE_NODE_SAVE_BINARY, &args![this, stream]);
}

// Typed from 00c4ae30
/// The `BSDebrisNode` `IsEqual`: the byte `BSRangeNode::IsEqual` returns.
pub fn fn_00c4ae30(e: &mut Engine, this: Node, other: Ptr) -> u8 {
    e.call(BS_RANGE_NODE_IS_EQUAL, &args![this, other]).u8()
}

// Typed from 00c4ae60
/// The `BSDebrisNode` factory (no arguments): allocates and constructs a
/// node as `CreateClone` does and returns it (null if the allocation
/// failed).
// Translation incomplete: 00c4ae60 - C++ exception unwinding frame is not translated.
pub fn fn_00c4ae60(e: &mut Engine) -> Node {
    new_debris_node(e)
}

// Typed from 00c4aef0
/// `BSDebrisNode::GetRTTI` (Xbox PDB): the address of the class's run-time
/// type information.
pub fn bs_debris_node_get_rtti(_e: &mut Engine, _this: Node) -> u32 {
    BS_DEBRIS_NODE_RTTI
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00c4_aca0,
            bs_debris_node_create_clone(Ptr<BSDebrisNode>, u32) -> Ptr<BSDebrisNode>
        ),
        entry!(
            0x00c4_ad40,
            fn_00c4ad40(Ptr<BSDebrisNode>, Ptr<BSDebrisNode>, u32)
        ),
        entry!(
            0x00c4_ad60,
            bs_debris_node_get_viewer_strings(Ptr<BSDebrisNode>, Ptr)
        ),
        entry!(0x00c4_ada0, fn_00c4ada0(Ptr<BSDebrisNode>, Ptr)),
        entry!(0x00c4_adc0, fn_00c4adc0(Ptr<BSDebrisNode>, Ptr)),
        entry!(0x00c4_ade0, fn_00c4ade0(Ptr<BSDebrisNode>, Ptr) -> bool),
        entry!(0x00c4_ae10, fn_00c4ae10(Ptr<BSDebrisNode>, Ptr)),
        entry!(0x00c4_ae30, fn_00c4ae30(Ptr<BSDebrisNode>, Ptr) -> u8),
        entry!(0x00c4_ae60, fn_00c4ae60()-> Ptr<BSDebrisNode>),
        entry!(
            0x00c4_aef0,
            bs_debris_node_get_rtti(Ptr<BSDebrisNode>) -> u32
        ),
    ]
}
