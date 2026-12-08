//! `NiFloatController`: its viewer strings, binary load and save, animation keys, clone
//! processing, linking, streamable registration, equality, member copy and destructor.
//!
//! Fields as the code reads them (Xbox PDB): `NiTimeController`'s base is called by address;
//! `NiFloatController`'s `m_spFloatData` (+0x38) is a `NiFloatData` whose `m_uiNumKeys` (+0x08),
//! `m_pkKeys` (+0x0C), `m_eType` (+0x10) and `m_ucKeySize` (+0x14) the key functions read.

use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

/// `NiFloatController::m_spFloatData` (+0x38).
const FLOAT_DATA: u32 = 0x38;
/// The class's vtable (RTTI `.?AVNiFloatController@@`).
const NI_FLOAT_CONTROLLER_VTABLE: u32 = 0x0109_857c;
/// `NiTimeController` functions this class calls (`thiscall`, named by the engine map):
/// `IsEqual` (`00a6cc80`), the member copy (`00a6cfe0`, unnamed), `ProcessClone` (`00a6d0c0`),
/// `RegisterStreamables` (`00a6d0f0`), `LinkObject` (`00a6d500`), `LoadBinary` (`00a6d5e0`) and
/// `SaveBinary` (`00a6d730`); the base destructor `00a6d290` the destructor ends in.
const TIME_CONTROLLER_IS_EQUAL: u32 = 0x00a6_cc80;
const TIME_CONTROLLER_COPY_MEMBERS: u32 = 0x00a6_cfe0;
const TIME_CONTROLLER_PROCESS_CLONE: u32 = 0x00a6_d0c0;
const TIME_CONTROLLER_REGISTER_STREAMABLES: u32 = 0x00a6_d0f0;
const TIME_CONTROLLER_LINK_OBJECT: u32 = 0x00a6_d500;
const TIME_CONTROLLER_LOAD_BINARY: u32 = 0x00a6_d5e0;
const TIME_CONTROLLER_SAVE_BINARY: u32 = 0x00a6_d730;
const BASE_DESTRUCT: u32 = 0x00a6_d290;
/// `NiObject::GetViewerStrings` (`00a6d830`), `NiGetViewerString` (`00a7d330`) and the viewer
/// string array's grow (`0096ad30`) and set (`0096ae90`).
const PARENT_GET_VIEWER_STRINGS: u32 = 0x00a6_d830;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
/// The class's `NiRTTI` record, whose first word is the class name.
const CLASS_NAME_POINTER: u32 = 0x011f_4230;
/// `00a645b0` (`thiscall` on the stream, no stack word): reads one link ID (4 bytes) and appends
/// it to the stream's link-ID list; `NiStream::GetObjectFromLinkID` (`00a63430`).
const STREAM_READ_LINK_ID: u32 = 0x00a6_45b0;
const STREAM_GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
/// `InterlockedIncrement` / `InterlockedDecrement` (import slots).
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// Virtual slots (Xbox PDB names): `NiRefObject::DeleteThis` +0x04,
/// `NiObject::CreateClone` +0x48, `RegisterStreamables` +0x54, `IsEqual` +0x5C,
/// `ProcessClone` +0x68, and `NiStream::SaveLinkID` +0x30.
const SLOT_DELETE_THIS: u32 = 0x04;
const SLOT_CREATE_CLONE: u32 = 0x48;
const SLOT_REGISTER_STREAMABLES: u32 = 0x54;
const SLOT_IS_EQUAL: u32 = 0x5c;
const SLOT_PROCESS_CLONE: u32 = 0x68;
const SLOT_SAVE_LINK_ID: u32 = 0x30;

/// The inline `NiPointer` release: `InterlockedDecrement` of the count at `+4` and, when it
/// reaches zero, the object's `DeleteThis`.
fn release(e: &mut Engine, object: u32) {
    if e.call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .u32()
        == 0
    {
        e.vcall(object, SLOT_DELETE_THIS, &args![]);
    }
}

/// The inline `NiPointer::operator=` for the float data of `controller`: when `new` differs,
/// the old one (if set) is released, `new` stored and (if set) counted.
fn assign_float_data(e: &mut Engine, controller: u32, new: u32) {
    let slot = controller.wrapping_add(FLOAT_DATA);
    let old = e.mem.u32(slot);
    if old == new {
        return;
    }
    if old != 0 {
        release(e, old);
    }
    e.mem.set_u32(slot, new);
    if new != 0 {
        e.call(INTERLOCKED_INCREMENT, &args![new.wrapping_add(4)]);
    }
}

// Typed from 00a57970
/// `NiFloatController::LoadBinary` (Xbox PDB): `NiTimeController::LoadBinary`, then the float
/// data's link ID read from the stream.
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(TIME_CONTROLLER_LOAD_BINARY, &args![this, stream]);
    e.call(STREAM_READ_LINK_ID, &args![stream]);
}

// Typed from 00a57990
/// The `NiFloatController` destructor (unnamed in the engine map; by the vtable it stores): the
/// vtable, the float data released and cleared, the (now null) pointer released again when set,
/// then the base destructor.
pub fn destructor(e: &mut Engine, this: Ptr) {
    let object = this.addr();
    e.mem.set_u32(object, NI_FLOAT_CONTROLLER_VTABLE);
    let data = e.mem.u32(object.wrapping_add(FLOAT_DATA));
    if data != 0 {
        release(e, data);
        e.mem.set_u32(object.wrapping_add(FLOAT_DATA), 0);
    }
    // The `NiPointer` member's own destructor: the pointer is null by now.
    let data = e.mem.u32(object.wrapping_add(FLOAT_DATA));
    if data != 0 {
        release(e, data);
    }
    e.call(BASE_DESTRUCT, &args![this]);
}

// Typed from 00a579f0
/// `NiFloatController::GetAnim` (Xbox PDB; `RET 0xC`: addresses of the key count, key type and
/// key size): the float data's keys, with its count, type and key size (a byte) written out;
/// without float data all three are cleared and 0 is returned.
pub fn get_anim(e: &mut Engine, this: Ptr, num_keys: Ptr, key_type: Ptr, key_size: Ptr) -> u32 {
    let data = e.mem.u32(this.addr().wrapping_add(FLOAT_DATA));
    if data == 0 {
        e.mem.set_u32(num_keys.addr(), 0);
        e.mem.set_u32(key_type.addr(), 0);
        e.mem.set_u8(key_size.addr(), 0);
        return 0;
    }
    let count = e.mem.u32(data.wrapping_add(8));
    e.mem.set_u32(num_keys.addr(), count);
    let kind = e.mem.u32(data.wrapping_add(0x10));
    e.mem.set_u32(key_type.addr(), kind);
    let size = e.mem.u8(data.wrapping_add(0x14));
    e.mem.set_u8(key_size.addr(), size);
    e.mem.u32(data.wrapping_add(0xc))
}

// Typed from 00a57a40
/// `NiFloatController::ProcessClone` (Xbox PDB): `NiTimeController::ProcessClone`, then the
/// float data's `ProcessClone` (slot +0x68) when there is float data.
pub fn process_clone(e: &mut Engine, this: Ptr, cloning: Ptr) {
    e.call(TIME_CONTROLLER_PROCESS_CLONE, &args![this, cloning]);
    let data = e.mem.u32(this.addr().wrapping_add(FLOAT_DATA));
    if data != 0 {
        e.vcall(data, SLOT_PROCESS_CLONE, &args![cloning]);
    }
}

// Typed from 00a57a70
/// `NiFloatController::LinkObject` (Xbox PDB): `NiTimeController::LinkObject`, then the next
/// linked object (`NiStream::GetObjectFromLinkID`) becomes the float data (counted, the old one
/// released, when they differ).
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(TIME_CONTROLLER_LINK_OBJECT, &args![this, stream]);
    let data = e.call(STREAM_GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
    assign_float_data(e, this.addr(), data);
}

// Typed from 00a57ad0
/// `NiFloatController::RegisterStreamables` (Xbox PDB): false when
/// `NiTimeController::RegisterStreamables` answers false; otherwise the float data's
/// `RegisterStreamables` (slot +0x54, with no null check) and true.
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    if !e
        .call(TIME_CONTROLLER_REGISTER_STREAMABLES, &args![this, stream])
        .bool()
    {
        return false;
    }
    let data = e.mem.u32(this.addr().wrapping_add(FLOAT_DATA));
    e.vcall(data, SLOT_REGISTER_STREAMABLES, &args![stream]);
    true
}

// Typed from 00a57b00
/// `NiFloatController::SaveBinary` (Xbox PDB): `NiTimeController::SaveBinary`, then the stream's
/// `SaveLinkID` (slot +0x30) of the float data.
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(TIME_CONTROLLER_SAVE_BINARY, &args![this, stream]);
    let data = e.mem.u32(this.addr().wrapping_add(FLOAT_DATA));
    e.vcall(stream.addr(), SLOT_SAVE_LINK_ID, &args![data]);
}

// Typed from 00a57b20
/// `NiFloatController::IsEqual` (Xbox PDB): `NiTimeController::IsEqual`, then the float data's
/// `IsEqual` (slot +0x5C, with no null check) on the other's float data.
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !e.call(TIME_CONTROLLER_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    let data = e.mem.u32(this.addr().wrapping_add(FLOAT_DATA));
    let other_data = e.mem.u32(other.addr().wrapping_add(FLOAT_DATA));
    e.vcall(data, SLOT_IS_EQUAL, &args![other_data]).bool()
}

// Typed from 00a57b50
/// Unnamed in the engine map (`thiscall`, `RET 8`: destination, cloning process):
/// `NiFloatController`'s member copy. The `NiTimeController` copy, then, with float data, its
/// clone (`CreateClone`, slot +0x48) becomes the destination's float data (counted, the old one
/// released, when they differ).
pub fn copy_members(e: &mut Engine, this: Ptr, destination: Ptr, cloning: Ptr) {
    e.call(
        TIME_CONTROLLER_COPY_MEMBERS,
        &args![this, destination, cloning],
    );
    let data = e.mem.u32(this.addr().wrapping_add(FLOAT_DATA));
    if data == 0 {
        return;
    }
    let clone = e.vcall(data, SLOT_CREATE_CLONE, &args![cloning]).u32();
    assign_float_data(e, destination.addr(), clone);
}

// Typed from 00a57bb0
/// `NiFloatController::GetViewerStrings` (Xbox PDB): runs the parent class's
/// `GetViewerStrings` on `strings`, then appends the class name (the first word of its `NiRTTI`
/// record, passed through `NiGetViewerString`) to the viewer-string array: when the 16-bit size
/// (+0xA) has reached the capacity (+0x8) the array is grown by the step (+0xE) plus the size
/// first, then the string is stored at the old size.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(PARENT_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name: u32 = e.global(CLASS_NAME_POINTER);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    let size = u32::from(e.mem.u16(strings.addr().wrapping_add(0xa)));
    if size >= u32::from(e.mem.u16(strings.addr().wrapping_add(8))) {
        let step = u32::from(e.mem.u16(strings.addr().wrapping_add(0xe)));
        e.call(STRINGS_GROW, &args![strings, step + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![strings, size, slot]);
    });
}
