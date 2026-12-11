//! `BSMain/bsrangenode.obj` (Xbox PDB source unit), subsystem `BSMain`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.

use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00c457d0
/// Answers the constant address 01202e0c without reading the receiver. The map names this body `BSRangeNode::GetRTTI`; it takes only `this` (plain `RET`).
pub fn fn_00c457d0(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0120_2e0c
}

/// `BSRangeNode`'s vtable (its class confirmed by the RTTI before it).
const BS_RANGE_NODE_VTABLE: u32 = 0x010c_1b2c;
/// `BSNiNode::BSNiNode` (`thiscall`, no arguments), the base `CopyMembers` (`00c5fb60`,
/// `thiscall`, `(destination, cloning)`), `NiNode::LoadBinary` and `NiNode::LinkObject`
/// (`thiscall`, `(stream)`) and `NiStreamLoadBinary<unsigned char>` (`cdecl`, `(stream,
/// &byte)`).
const BS_NI_NODE_CONSTRUCTOR: u32 = 0x00c5_f570;
const BASE_COPY_MEMBERS: u32 = 0x00c5_fb60;
const NI_NODE_LOAD_BINARY: u32 = 0x00a5_dd40;
const NI_NODE_LINK_OBJECT: u32 = 0x00a5_e9d0;
const STREAM_LOAD_BYTE: u32 = 0x00a6_43b0;
/// The callback `SetCurrent` calls when the node's visibility changes (`cdecl`, `(node,
/// visible)`), null when none is set.
const RANGE_CHANGED_CALLBACK: u32 = 0x0120_2e08;

crate::image! {
    /// `BSRangeNode` (Xbox PDB), 0xB0 bytes on PC (its own fields 0x24 lower than the Xbox PDB says).
    pub struct BSRangeNode / BSRangeNodeImage: 0xB0 {
0x0 reserved_0: [u8; 48],
0x30 m_uFlags: u32,
0x34 reserved_34: [u8; 120],
0xAC bEnabled: u8,
0xAD cCurrent: u8,
0xAE cMin: u8,
0xAF cMax: u8,
}
}

// Typed from 00c450d0
/// `BSRangeNode::BSRangeNode` (Xbox PDB): `BSNiNode`'s constructor, the class's vtable, the
/// range 0..=255, current 0 and `bEnabled` true. Answers `this`.
pub fn bs_range_node_constructor(e: &mut Engine, this: Ptr<BSRangeNode>) -> Ptr<BSRangeNode> {
    e.call(BS_NI_NODE_CONSTRUCTOR, &args![this]);
    e.mem.set_u32(this.addr(), BS_RANGE_NODE_VTABLE);
    e.set(this, BSRangeNode::cMin, 0);
    e.set(this, BSRangeNode::cMax, 0xff);
    e.set(this, BSRangeNode::cCurrent, 0);
    e.set(this, BSRangeNode::bEnabled, 1);
    this
}

// Typed from 00c455a0
/// `BSRangeNode::SetCurrent` (Xbox PDB): the node is to be shown when `index` lies in
/// `[min, max]`; when that differs from its shown state (bit 0 of the flags
/// clear), the bit is set (hidden) or cleared (shown) and the callback at `01202e08`, when
/// set, is called with the node and the new state. The index itself is not stored. Answers
/// the new state.
pub fn bs_range_node_set_current(e: &mut Engine, this: Ptr<BSRangeNode>, index: u8) -> bool {
    let shown = e.get(this, BSRangeNode::m_uFlags) & 1 == 0;
    let visible =
        !(index < e.get(this, BSRangeNode::cMin) || index > e.get(this, BSRangeNode::cMax));
    if shown != visible {
        let flags = e.get(this, BSRangeNode::m_uFlags);
        let flags = if visible { flags & !1 } else { flags | 1 };
        e.set(this, BSRangeNode::m_uFlags, flags);
        let callback = e.global::<u32>(RANGE_CHANGED_CALLBACK);
        if callback != 0 {
            e.call(callback, &args![this, u32::from(visible)]);
        }
    }
    visible
}

// Typed from 00c451b0
/// `BSRangeNode::CopyMembers` (Xbox PDB), `(destination, cloning)`: the base's
/// `CopyMembers` (`00c5fb60`), the range copied, and `SetCurrent` on the destination with
/// this node's current index.
pub fn bs_range_node_copy_members(
    e: &mut Engine,
    this: Ptr<BSRangeNode>,
    destination: Ptr<BSRangeNode>,
    cloning: Ptr,
) {
    e.call(BASE_COPY_MEMBERS, &args![this, destination, cloning]);
    let low = e.get(this, BSRangeNode::cMin);
    e.set(destination, BSRangeNode::cMin, low);
    let high = e.get(this, BSRangeNode::cMax);
    e.set(destination, BSRangeNode::cMax, high);
    let current = e.get(this, BSRangeNode::cCurrent);
    typed_call!(
        FAMILY,
        0x00c4_55a0,
        bs_range_node_set_current(e, destination, current)
    );
}

// Typed from 00c45220
/// `BSRangeNode::LoadBinary` (Xbox PDB): `NiNode::LoadBinary`, then three bytes from the
/// stream (through one local): the lowest and highest index, and the current index given to
/// `SetCurrent`.
pub fn bs_range_node_load_binary(e: &mut Engine, this: Ptr<BSRangeNode>, stream: Ptr) {
    e.call(NI_NODE_LOAD_BINARY, &args![this, stream]);
    e.with_stack(4, |e, local| {
        e.call(STREAM_LOAD_BYTE, &args![stream, local]);
        let low = e.mem.u8(local.addr());
        e.set(this, BSRangeNode::cMin, low);
        e.call(STREAM_LOAD_BYTE, &args![stream, local]);
        let high = e.mem.u8(local.addr());
        e.set(this, BSRangeNode::cMax, high);
        e.call(STREAM_LOAD_BYTE, &args![stream, local]);
        let current = e.mem.u8(local.addr());
        typed_call!(
            FAMILY,
            0x00c4_55a0,
            bs_range_node_set_current(e, this, current)
        );
    });
}

// Typed from 00c452a0
/// `BSRangeNode`'s `LinkObject` (unnamed in the map): `NiNode::LinkObject` with the stream.
pub fn fn_00c452a0(e: &mut Engine, this: Ptr<BSRangeNode>, stream: Ptr) {
    e.call(NI_NODE_LINK_OBJECT, &args![this, stream]);
}

/// `00aa13e0` (`cdecl`, one word): the Ni allocator; `BSRangeNode` is 0xB0 bytes.
const NI_ALLOCATE: u32 = 0x00aa_13e0;
const BS_RANGE_NODE_SIZE: u32 = 0xb0;
/// `NiNode::RegisterStreamables` (`00a5e5b0`), `NiNode::SaveBinary` (`00a5e880`),
/// `NiNode::IsEqual` (`00a5e600`) and `NiNode::GetViewerStrings` (`00a5ea70`), each
/// `thiscall` with one word.
const NI_NODE_REGISTER_STREAMABLES: u32 = 0x00a5_e5b0;
const NI_NODE_SAVE_BINARY: u32 = 0x00a5_e880;
const NI_NODE_IS_EQUAL: u32 = 0x00a5_e600;
const NI_NODE_GET_VIEWER_STRINGS: u32 = 0x00a5_ea70;
/// `NiStreamSaveBinary<unsigned char>` (`00a29550`, `cdecl`, `(stream, &byte)`).
const STREAM_SAVE_BYTE: u32 = 0x00a2_9550;
/// `NiGetViewerString`'s `(label, unsigned char)` form `00a7d410` and `(label, bool)` form
/// `00a7d370` (`cdecl`), and the viewer-string array's add (`0096a610`, `thiscall`,
/// `(&string)`).
const NI_GET_VIEWER_STRING_BYTE: u32 = 0x00a7_d410;
const NI_GET_VIEWER_STRING_BOOL: u32 = 0x00a7_d370;
const VIEWER_STRINGS_ADD: u32 = 0x0096_a610;
/// The labels `"Min"`, `"Max"`, `"Current"` and `"Enabled"`, and the `"-"` the name parser
/// looks for.
const MIN_LABEL: u32 = 0x010c_1c40;
const MAX_LABEL: u32 = 0x010c_1c3c;
const CURRENT_LABEL: u32 = 0x010c_1c34;
const ENABLED_LABEL: u32 = 0x0109_c7d8;
const DASH: u32 = 0x0103_45e0;
/// `strlen`, `strstr` and `atol` (CRT, `cdecl`).
const STRLEN: u32 = 0x00ec_6130;
const STRSTR: u32 = 0x00ec_7750;
const ATOL: u32 = 0x00ec_a6d3;

// Typed from 00c45120
// Translation incomplete: 00c45120 - the C++ exception-unwinding frame (FS:[0] chain, handler at 00f2e512, state variable) is not translated
/// `BSRangeNode::CreateClone` (Xbox PDB, engine map): allocates 0xB0 bytes, constructs a
/// node in it when that succeeds, copies the members into it (into address 0 when the
/// allocation failed) and returns it.
pub fn bs_range_node_create_clone(
    e: &mut Engine,
    this: Ptr<BSRangeNode>,
    cloning: Ptr,
) -> Ptr<BSRangeNode> {
    let block = e.call(NI_ALLOCATE, &args![BS_RANGE_NODE_SIZE]).u32();
    let node = if block == 0 {
        Ptr::new(0)
    } else {
        typed_call!(
            FAMILY,
            0x00c4_50d0,
            bs_range_node_constructor(e, Ptr::new(block))
        )
    };
    typed_call!(
        FAMILY,
        0x00c4_51b0,
        bs_range_node_copy_members(e, this, node, cloning)
    );
    node
}

// Typed from 00c452c0
/// Unnamed in the engine map (the `BSRangeNode` vtable's `RegisterStreamables` place):
/// whether `NiNode::RegisterStreamables` succeeded.
pub fn fn_00c452c0(e: &mut Engine, this: Ptr<BSRangeNode>, stream: Ptr) -> bool {
    e.call(NI_NODE_REGISTER_STREAMABLES, &args![this, stream])
        .u8()
        != 0
}

// Typed from 00c452f0
/// `BSRangeNode::SaveBinary` (Xbox PDB, engine map): `NiNode::SaveBinary`, then the lowest,
/// highest and current index, each copied into one local byte and saved
/// (`NiStreamSaveBinary<unsigned char>`).
pub fn bs_range_node_save_binary(e: &mut Engine, this: Ptr<BSRangeNode>, stream: Ptr) {
    e.call(NI_NODE_SAVE_BINARY, &args![this, stream]);
    e.with_stack(4, |e, local| {
        for field in [BSRangeNode::cMin, BSRangeNode::cMax, BSRangeNode::cCurrent] {
            let byte = e.get(this, field);
            e.mem.set_u8(local.addr(), byte);
            e.call(STREAM_SAVE_BYTE, &args![stream, local]);
        }
    });
}

// Typed from 00c45380
/// `BSRangeNode::IsEqual` (Xbox PDB, engine map): `NiNode::IsEqual`, and when that holds,
/// whether the lowest, highest and current indices are equal.
pub fn bs_range_node_is_equal(
    e: &mut Engine,
    this: Ptr<BSRangeNode>,
    other: Ptr<BSRangeNode>,
) -> bool {
    if e.call(NI_NODE_IS_EQUAL, &args![this, other]).u8() == 0 {
        return false;
    }
    e.get(this, BSRangeNode::cMin) == e.get(other, BSRangeNode::cMin)
        && e.get(this, BSRangeNode::cMax) == e.get(other, BSRangeNode::cMax)
        && e.get(this, BSRangeNode::cCurrent) == e.get(other, BSRangeNode::cCurrent)
}

// Typed from 00c45440
// Translation incomplete: 00c45440 - the C++ exception-unwinding frame (FS:[0] chain, handler at 00f2e53f, state variable) is not translated
/// Unnamed in the engine map (the `BSRangeNode` factory, no arguments): allocates 0xB0
/// bytes and constructs a node in it when that succeeds. Returns it, or 0.
pub fn fn_00c45440(e: &mut Engine) -> Ptr<BSRangeNode> {
    let block = e.call(NI_ALLOCATE, &args![BS_RANGE_NODE_SIZE]).u32();
    if block == 0 {
        return Ptr::new(0);
    }
    typed_call!(
        FAMILY,
        0x00c4_50d0,
        bs_range_node_constructor(e, Ptr::new(block))
    )
}

// Typed from 00c454c0
/// `BSRangeNode::GetViewerStrings` (Xbox PDB, engine map): `NiNode::GetViewerStrings`, then
/// `"Min"`, `"Max"` and `"Current"` with their indices and `"Enabled"` with whether
/// `bEnabled` is set, each added to the list.
pub fn bs_range_node_get_viewer_strings(e: &mut Engine, this: Ptr<BSRangeNode>, strings: Ptr) {
    e.call(NI_NODE_GET_VIEWER_STRINGS, &args![this, strings]);
    e.with_stack(0x10, |e, slots| {
        let lines = [
            (MIN_LABEL, BSRangeNode::cMin, 0xc),
            (MAX_LABEL, BSRangeNode::cMax, 8),
            (CURRENT_LABEL, BSRangeNode::cCurrent, 4),
        ];
        for (label, field, offset) in lines {
            let value = u32::from(e.get(this, field));
            let text = e
                .call(NI_GET_VIEWER_STRING_BYTE, &args![label, value])
                .u32();
            let slot = slots.addr().wrapping_add(offset);
            e.mem.set_u32(slot, text);
            e.call(VIEWER_STRINGS_ADD, &args![strings, slot]);
        }
        let enabled = u32::from(e.get(this, BSRangeNode::bEnabled) != 0);
        let text = e
            .call(NI_GET_VIEWER_STRING_BOOL, &args![ENABLED_LABEL, enabled])
            .u32();
        e.mem.set_u32(slots.addr(), text);
        e.call(VIEWER_STRINGS_ADD, &args![strings, slots]);
    });
}

// Typed from 00c45670
/// `BSRangeNode::ParseNameForRanges` (Xbox PDB, engine map): scans the name (+8) back from
/// its end over digits and `-` (the character before the name's start is read when the
/// whole name is such characters). In the rest, `low-high` sets both bounds (`atol` of each
/// side present; missing sides stay 0 and 255) and a single number sets both to it; the
/// lower of the two (signed) becomes `cMin` and the higher `cMax`, as bytes.
pub fn bs_range_node_parse_name_for_ranges(e: &mut Engine, this: Ptr<BSRangeNode>) {
    let name = e.mem.u32(this.addr().wrapping_add(8));
    let length = e.call(STRLEN, &args![name]).u32();
    let mut back = 1u32;
    loop {
        let c = e.mem.i8(name.wrapping_add(length.wrapping_sub(back)));
        let marker = (0x30..=0x39).contains(&c) || c == 0x2d;
        if !marker || back > length {
            break;
        }
        back = back.wrapping_add(1);
    }
    let mut rest = name.wrapping_add(length.wrapping_sub(back)).wrapping_add(1);
    let mut low = 0i32;
    let mut high = 0xffi32;
    let dash = e.call(STRSTR, &args![rest, DASH]).u32();
    if dash != 0 {
        if dash != rest {
            low = e.call(ATOL, &args![rest]).i32();
        }
        rest = dash.wrapping_add(1);
        if e.mem.u8(rest) != 0 {
            high = e.call(ATOL, &args![rest]).i32();
        }
    } else if e.mem.u8(rest) != 0 {
        low = e.call(ATOL, &args![rest]).i32();
        high = low;
    }
    let lower = if low < high { low } else { high };
    e.set(this, BSRangeNode::cMin, lower.to_le_bytes()[0]);
    let higher = if low > high { low } else { high };
    e.set(this, BSRangeNode::cMax, higher.to_le_bytes()[0]);
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00c4_5120,
            bs_range_node_create_clone(Ptr<BSRangeNode>, Ptr) -> Ptr<BSRangeNode>
        ),
        entry!(0x00c4_52c0, fn_00c452c0(Ptr<BSRangeNode>, Ptr) -> bool),
        entry!(
            0x00c4_52f0,
            bs_range_node_save_binary(Ptr<BSRangeNode>, Ptr)
        ),
        entry!(
            0x00c4_5380,
            bs_range_node_is_equal(Ptr<BSRangeNode>, Ptr<BSRangeNode>) -> bool
        ),
        entry!(0x00c4_5440, fn_00c45440()-> Ptr<BSRangeNode>),
        entry!(
            0x00c4_54c0,
            bs_range_node_get_viewer_strings(Ptr<BSRangeNode>, Ptr)
        ),
        entry!(
            0x00c4_5670,
            bs_range_node_parse_name_for_ranges(Ptr<BSRangeNode>)
        ),
        entry!(0x00c4_57d0, fn_00c457d0(Ptr)-> u32),
        entry!(
            0x00c4_50d0,
            bs_range_node_constructor(Ptr<BSRangeNode>) -> Ptr<BSRangeNode>
        ),
        entry!(
            0x00c4_55a0,
            bs_range_node_set_current(Ptr<BSRangeNode>, u8) -> bool
        ),
        entry!(
            0x00c4_51b0,
            bs_range_node_copy_members(Ptr<BSRangeNode>, Ptr<BSRangeNode>, Ptr)
        ),
        entry!(
            0x00c4_5220,
            bs_range_node_load_binary(Ptr<BSRangeNode>, Ptr)
        ),
        entry!(0x00c4_52a0, fn_00c452a0(Ptr<BSRangeNode>, Ptr)),
    ]
}
