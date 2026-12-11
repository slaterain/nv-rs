//! `BSMain/bsdecalpvextradata.obj` (Xbox PDB source unit), subsystem `BSMain`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.

use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

/// `00a9af00` (named `NiTextKeyExtraData::LinkObject` in the engine map): the base body
/// the wrapper forwards to; `thiscall`, `this` plus one stack word (`RET 4`).
const LINK_OBJECT_BASE: u32 = 0x00a9_af00;

// Typed from 00c644b0
/// Unnamed in the engine map: the `BSDecalPlacementVectorExtraData` vtable word 010c38fc,
/// right after its `LoadBinary` (010c38f8). Forwards `this` and the stream to `00a9af00`, a
/// one-instruction jump to `NiExtraData::LinkObject` (`00a7b3b0`). Returns nothing: Xbox PDB
/// `?LinkObject@NiObject@@UAAXAAVNiStream@@@Z` is void; `stream` is the `NiStream` reference
/// as an address. Parameter count from the `RET 4` of both bodies.
pub fn fn_00c644b0(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(LINK_OBJECT_BASE, &args![this, stream]);
}

// Typed from 00c64600
/// Answers the constant address 012043d4 without reading the receiver. The map names this body `BSDecalPlacementVectorExtraData::GetRTTI`; it takes only `this` (plain `RET`).
pub fn fn_00c64600(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0120_43d4
}

/// `00aa13e0`: `operator new` (`cdecl`: size).
const OPERATOR_NEW: u32 = 0x00aa_13e0;
/// `00aa1460`: the sized delete (`cdecl`: block, size).
const SIZED_DELETE: u32 = 0x00aa_1460;
/// The class's constructor (`00c63ab0`; `thiscall`: value).
const DECAL_PLACEMENT_VECTOR_CONSTRUCTOR: u32 = 0x00c6_3ab0;
/// The decal placement group constructor (`00c64640`; `thiscall`).
const GROUP_CONSTRUCTOR: u32 = 0x00c6_4640;
/// The skinned-object list's clear (`00c64710`; `thiscall`).
const LIST_CLEAR: u32 = 0x00c6_4710;
/// The base class's member copy (`00a99c40`; `thiscall` on the source: clone, cloning
/// process) and `LoadBinary` (`00a99d30`; `thiscall`: stream).
const BASE_COPY_MEMBERS: u32 = 0x00a9_9c40;
const BASE_LOAD_BINARY: u32 = 0x00a9_9d30;
/// The `NiExtraData` destructor (`00a7b300`; `thiscall`).
const EXTRA_DATA_DESTRUCTOR: u32 = 0x00a7_b300;
/// The function the create function calls on the new object with the address `011f49e0`
/// (`00a5b950`; `thiscall`, one stack word).
const CREATE_SETUP: u32 = 0x00a5_b950;
const CREATE_SETUP_ARGUMENT: u32 = 0x011f_49e0;
/// Stream reads (`cdecl`): one 16-bit word (`00a30370`: stream, destination) and a run
/// of floats (`00a41770`: stream, destination, count).
const READ_WORD16: u32 = 0x00a3_0370;
const READ_FLOATS: u32 = 0x00a4_1770;
/// The memory manager (`011f6238`) with its allocate (`00aa3e40`) and free (`00aa4060`),
/// both `thiscall` with one stack word.
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_FREE: u32 = 0x00aa_4060;
/// The virtual tables: the class's (`010c38ac`) and the base extra data class's
/// (`010a0d24`).
const DECAL_PLACEMENT_VECTOR_VTABLE: u32 = 0x010c_38ac;
const BASE_VTABLE: u32 = 0x010a_0d24;
/// The size of a decal placement group (0xC4 bytes).
const GROUP_SIZE: u32 = 0xc4;

crate::image! {
    /// `BSDecalPlacementVectorExtraData` (Xbox PDB), 0x40 bytes.
    pub struct BSDecalPlacementVectorExtraData / BSDecalPlacementVectorExtraDataImage: 0x40 {
0x0 reserved_0: [u8; 16],
0x10 usGroupCount: u16,
0x12 reserved_12: [u8; 2],
0x14 pDecalPlacementGroups: u32,
0x18 reserved_18: [u8; 40],
}
}

/// A new decal placement group: 0xC4 bytes from the memory manager, constructed
/// (`00c64640`) when the allocation succeeded; null otherwise.
fn new_group(e: &mut Engine) -> u32 {
    let block = e
        .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, GROUP_SIZE])
        .u32();
    if block == 0 {
        return 0;
    }
    e.call(GROUP_CONSTRUCTOR, &args![block]).u32()
}

// Typed from 00c63b40
// Translation incomplete: 00c63b40 - the compiler's exception frame (FS:[0] unwind states) is not translated
/// `BSDecalPlacementVectorExtraData`'s destructor (unnamed in the engine map; `thiscall`):
/// stores the class's virtual table, frees every set group pointer of the eight
/// (`00aa4060`) and clears it, empties the skinned-object list (`00c64710`), then the base
/// class's virtual table and the `NiExtraData` destructor (`00a7b300`).
pub fn fn_00c63b40(e: &mut Engine, this: Ptr) {
    let object = this.addr();
    e.mem.set_u32(object, DECAL_PLACEMENT_VECTOR_VTABLE);
    for index in 0..8 {
        let slot = object + 0x14 + 4 * index;
        let group = e.mem.u32(slot);
        if group != 0 {
            e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER, group]);
        }
        e.mem.set_u32(slot, 0);
    }
    e.call(LIST_CLEAR, &args![object + 0x34]);
    e.mem.set_u32(object, BASE_VTABLE);
    e.call(EXTRA_DATA_DESTRUCTOR, &args![this]);
}

// Typed from 00c64610
/// `BSDecalPlacementVectorExtraData::_scalar_deleting_destructor_` (Xbox PDB; `thiscall`,
/// `RET 4`): the destructor ([`fn_00c63b40`]) and, when bit 0 of `flags` is set, the sized
/// delete of 0x40 bytes. Answers `this`.
pub fn bs_decal_placement_vector_extra_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(FAMILY, 0x00c6_3b40, fn_00c63b40(e, this));
    if flags & 1 != 0 {
        e.call(SIZED_DELETE, &args![this, 0x40u32]);
    }
    this
}

// Typed from 00c640f0
// Translation incomplete: 00c640f0 - the compiler's exception frame (FS:[0] unwind states) is not translated
/// `BSDecalPlacementVectorExtraData::CopyMembers` (unnamed in the engine map; `thiscall` on
/// the source, `RET 8`: clone, cloning process): the base copy (`00a99c40`), the group
/// count, and for each group a new group (memory manager, `00c64640`) with the source's
/// 16-bit point count and its points copied from both arrays (`+0x4` and `+0x64`, 12 bytes
/// each). Every count is read again from memory for each step, as the exe does.
pub fn bs_decal_placement_vector_extra_data_copy_members(
    e: &mut Engine,
    this: Ptr<BSDecalPlacementVectorExtraData>,
    clone: Ptr<BSDecalPlacementVectorExtraData>,
    cloning: Ptr,
) {
    e.call(BASE_COPY_MEMBERS, &args![this, clone, cloning]);
    let count = e.get(this, BSDecalPlacementVectorExtraData::usGroupCount);
    e.set(clone, BSDecalPlacementVectorExtraData::usGroupCount, count);
    let mut index = 0i32;
    while index < i32::from(e.get(this, BSDecalPlacementVectorExtraData::usGroupCount)) {
        let offset = 0x14 + 4 * index as u32;
        let group = new_group(e);
        e.mem.set_u32(clone.addr() + offset, group);
        let source = e.mem.u32(this.addr() + offset);
        let target = e.mem.u32(clone.addr() + offset);
        let points = e.mem.u16(source);
        e.mem.set_u16(target, points);
        let mut point = 0i32;
        while point < i32::from(e.mem.u16(e.mem.u32(this.addr() + offset))) {
            let source = e.mem.u32(this.addr() + offset);
            let target = e.mem.u32(clone.addr() + offset);
            for base in [0x4u32, 0x64] {
                let at = base.wrapping_add((point as u32).wrapping_mul(12));
                for word in 0..3 {
                    let value = e.mem.u32(source.wrapping_add(at + 4 * word));
                    e.mem.set_u32(target.wrapping_add(at + 4 * word), value);
                }
            }
            point += 1;
        }
        index += 1;
    }
}

// Typed from 00c64060
// Translation incomplete: 00c64060 - the compiler's exception frame (FS:[0] unwind states) is not translated
/// `BSDecalPlacementVectorExtraData::CreateClone` (Xbox PDB; `thiscall`, `RET 4`: cloning
/// process): a new 0x40-byte object built by the constructor (`00c63ab0`, value 0; null
/// when the allocation fails), filled by
/// [`bs_decal_placement_vector_extra_data_copy_members`]. Answers the clone.
pub fn bs_decal_placement_vector_extra_data_create_clone(
    e: &mut Engine,
    this: Ptr<BSDecalPlacementVectorExtraData>,
    cloning: Ptr,
) -> Ptr<BSDecalPlacementVectorExtraData> {
    let block = e.call(OPERATOR_NEW, &args![0x40u32]).u32();
    let clone = if block == 0 {
        0
    } else {
        e.call(DECAL_PLACEMENT_VECTOR_CONSTRUCTOR, &args![block, 0u32])
            .u32()
    };
    let clone = Ptr::new(clone);
    typed_call!(
        FAMILY,
        0x00c6_40f0,
        bs_decal_placement_vector_extra_data_copy_members(e, this, clone, cloning)
    );
    clone
}

// Typed from 00c64270
// Translation incomplete: 00c64270 - the compiler's exception frame (FS:[0] unwind states) is not translated
/// `BSDecalPlacementVectorExtraData::LoadBinary` (Xbox PDB; `thiscall`, `RET 4`: stream):
/// the base `LoadBinary` (`00a99d30`), the 16-bit group count (`00a30370`), then for each
/// group a new group (memory manager, `00c64640`), its 16-bit point count and both point
/// arrays (`00a41770`, three floats per point, at `+0x4` and `+0x64`).
pub fn bs_decal_placement_vector_extra_data_load_binary(
    e: &mut Engine,
    this: Ptr<BSDecalPlacementVectorExtraData>,
    stream: Ptr,
) {
    e.call(BASE_LOAD_BINARY, &args![this, stream]);
    e.call(READ_WORD16, &args![stream, this.addr() + 0x10]);
    let mut index = 0i32;
    while index < i32::from(e.get(this, BSDecalPlacementVectorExtraData::usGroupCount)) {
        let offset = 0x14 + 4 * index as u32;
        let group = new_group(e);
        e.mem.set_u32(this.addr() + offset, group);
        let group = e.mem.u32(this.addr() + offset);
        e.call(READ_WORD16, &args![stream, group]);
        let group = e.mem.u32(this.addr() + offset);
        let count = u32::from(e.mem.u16(group));
        e.call(
            READ_FLOATS,
            &args![stream, group.wrapping_add(4), count.wrapping_mul(3)],
        );
        let group = e.mem.u32(this.addr() + offset);
        let count = u32::from(e.mem.u16(group));
        e.call(
            READ_FLOATS,
            &args![stream, group.wrapping_add(0x64), count.wrapping_mul(3)],
        );
        index += 1;
    }
}

// Typed from 00c64530
// Translation incomplete: 00c64530 - the compiler's exception frame (FS:[0] unwind states) is not translated
/// The class's create function (unnamed in the engine map; plain `RET`): a new 0x40-byte
/// object built by the constructor (`00c63ab0`, value 0; null when the allocation fails),
/// then `00a5b950` called on it with the address `011f49e0` (also on a null object).
/// Answers the object.
pub fn fn_00c64530(e: &mut Engine) -> Ptr {
    let block = e.call(OPERATOR_NEW, &args![0x40u32]).u32();
    let object = if block == 0 {
        0
    } else {
        e.call(DECAL_PLACEMENT_VECTOR_CONSTRUCTOR, &args![block, 0u32])
            .u32()
    };
    e.call(CREATE_SETUP, &args![object, CREATE_SETUP_ARGUMENT]);
    Ptr::new(object)
}

/// `NiFloatExtraData::SaveBinary` (`00a9a4e0`), `00a742a0` (unnamed,
/// `NiMain/nistringextradata`), `NiBinaryExtraData::RegisterStreamables`
/// (`00a89ae0`) and `NiIntegerExtraData::GetViewerStrings` (`00a99d70`):
/// the engine map's names for the bodies this class's slots call;
/// `thiscall`, one word each.
const BASE_SAVE_BINARY: u32 = 0x00a9_a4e0;
const BASE_IS_EQUAL: u32 = 0x00a7_42a0;
const BASE_REGISTER_STREAMABLES: u32 = 0x00a8_9ae0;
const BASE_GET_VIEWER_STRINGS: u32 = 0x00a9_9d70;
/// `NiStreamSaveBinary<unsigned short>` (`00a303a0`, `cdecl`, `(stream,
/// &value)`) and `00a417b0` (unnamed, `cdecl`, `(stream, floats, count)`:
/// writes `count` floats).
const SAVE_WORD16: u32 = 0x00a3_03a0;
const SAVE_FLOATS: u32 = 0x00a4_17b0;
/// `NiGetViewerString` (`00a7d330`, the class name) and the viewer-string
/// array's `Add` (`0096a610`, `thiscall` on the array, the string's
/// address); the word the class name is read from (`011f4428`, which other
/// units read as `NiNode`'s `NiRTTI` record).
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const STRINGS_ADD: u32 = 0x0096_a610;
const CLASS_NAME_RECORD: u32 = 0x011f_4428;

// Typed from 00c643d0
/// `BSDecalPlacementVectorExtraData::SaveBinary` (Xbox PDB): the base part
/// (`00a9a4e0`), the group count (`00a303a0` with +0x10), then for each
/// group (index below the 16-bit count, signed) its vertex count
/// (`00a303a0` with the group's first word), its positions (`00a417b0`:
/// group +4, three floats per vertex) and its normals (group +0x64, the
/// same count).
pub fn bs_decal_placement_vector_extra_data_save_binary(
    e: &mut Engine,
    this: Ptr<BSDecalPlacementVectorExtraData>,
    stream: Ptr,
) {
    e.call(BASE_SAVE_BINARY, &args![this, stream]);
    e.call(SAVE_WORD16, &args![stream, this.addr() + 0x10]);
    let mut index = 0i32;
    while index < i32::from(e.get(this, BSDecalPlacementVectorExtraData::usGroupCount)) {
        let slot = this.addr() + 0x14 + 4 * index as u32;
        let group = e.mem.u32(slot);
        e.call(SAVE_WORD16, &args![stream, group]);
        let group = e.mem.u32(slot);
        let vertices = u32::from(e.mem.u16(group));
        e.call(
            SAVE_FLOATS,
            &args![stream, group + 4, vertices.wrapping_mul(3)],
        );
        let group = e.mem.u32(slot);
        let vertices = u32::from(e.mem.u16(group));
        e.call(
            SAVE_FLOATS,
            &args![stream, group + 0x64, vertices.wrapping_mul(3)],
        );
        index += 1;
    }
}

// Typed from 00c644d0
/// Unnamed in the engine map: the class vtable's `IsEqual` slot (word
/// `010c3908`). Answers `00a742a0`'s AL as it is.
pub fn fn_00c644d0(e: &mut Engine, this: Ptr, other: Ptr) -> u8 {
    e.call(BASE_IS_EQUAL, &args![this, other]).u8()
}

// Typed from 00c64500
/// Unnamed in the engine map: the class vtable's `RegisterStreamables` slot
/// (word `010c3900`). The answer in EAX is 0 when `00a89ae0` answered
/// nonzero in AL and 1 otherwise (`NEG`, `SBB`, `ADD 1`, as the exe
/// computes it).
pub fn fn_00c64500(e: &mut Engine, this: Ptr, stream: Ptr) -> u32 {
    let registered = e.call(BASE_REGISTER_STREAMABLES, &args![this, stream]).u8();
    u32::from(registered == 0)
}

// Typed from 00c645c0
/// `BSDecalPlacementVectorExtraData::GetViewerStrings` (Xbox PDB): the base
/// strings (`00a99d70`), then the name in the record at `011f4428` (not
/// this class's own `012043d4`), added through `0096a610`.
pub fn bs_decal_placement_vector_extra_data_get_viewer_strings(
    e: &mut Engine,
    this: Ptr,
    strings: Ptr,
) {
    e.call(BASE_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.global::<u32>(CLASS_NAME_RECORD);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_ADD, &args![strings, slot]);
    });
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00c6_43d0,
            bs_decal_placement_vector_extra_data_save_binary(
                Ptr<BSDecalPlacementVectorExtraData>,
                Ptr,
            )
        ),
        entry!(0x00c6_44d0, fn_00c644d0(Ptr, Ptr)-> u8),
        entry!(0x00c6_4500, fn_00c64500(Ptr, Ptr)-> u32),
        entry!(
            0x00c6_45c0,
            bs_decal_placement_vector_extra_data_get_viewer_strings(Ptr, Ptr)
        ),
        entry!(0x00c6_4600, fn_00c64600(Ptr)-> u32),
        entry!(0x00c6_44b0, fn_00c644b0(Ptr, Ptr)),
        entry!(0x00c6_3b40, fn_00c63b40(Ptr)),
        entry!(0x00c6_4610, bs_decal_placement_vector_extra_data_scalar_deleting_destructor(Ptr, u32)-> Ptr),
        entry!(
            0x00c6_40f0,
            bs_decal_placement_vector_extra_data_copy_members(
                Ptr<BSDecalPlacementVectorExtraData>,
                Ptr<BSDecalPlacementVectorExtraData>,
                Ptr,
            )
        ),
        entry!(
            0x00c6_4060,
            bs_decal_placement_vector_extra_data_create_clone(
                Ptr<BSDecalPlacementVectorExtraData>,
                Ptr,
            ) -> Ptr<
                BSDecalPlacementVectorExtraData,
            >
        ),
        entry!(
            0x00c6_4270,
            bs_decal_placement_vector_extra_data_load_binary(
                Ptr<BSDecalPlacementVectorExtraData>,
                Ptr,
            )
        ),
        entry!(0x00c6_4530, fn_00c64530()-> Ptr),
    ]
}
