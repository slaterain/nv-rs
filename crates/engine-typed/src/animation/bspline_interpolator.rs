//! `NiBSplineInterpolator` (an Xbox PDB NiAnimation source unit): the base of
//! the B-spline interpolators. This module has its constructor and destructor, the deleting
//! destructor, the member copy, the binary load and save, the active time range, the allocated
//! size and control point count, the base registration, equality and viewer strings.
//!
//! Fields as the code reads them (Xbox PDB): `NiInterpolator`'s last time (+8), the start and
//! end time (+0xC, +0x10), the spline data (+0x14) and the basis data (+0x18).
//!
//! **Floats.** The animation family runs on main and on the AI threads, so every float copied
//! through the x87 stack is quieted as the exe's `FLD`/`FSTP` does
//! ([`engine_core::x87::x87_quiet_bits`]), and a float compared as the x87 loads it
//! ([`engine_core::x87::x87_load32`]). Nothing here does float arithmetic.

use crate::image;
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_quiet_bits};
use engine_core::{args, typed_call, Engine};

use super::bspline;
use super::FAMILY;

image! {
    /// `NiBSplineInterpolator` (Xbox PDB), 0x1C bytes: an `NiInterpolator` (vtable, reference
    /// count, last time) with the start and end times and the spline and basis data pointers.
    /// Floats are declared as their bit patterns.
    pub struct NiBSplineInterpolator / NiBSplineInterpolatorImage: 0x1C {
        /// The vtable.
        0x00 m_vtable: u32,
        /// `m_uiRefCount` (Xbox PDB).
        0x04 m_uiRefCount: u32,
        /// `NiInterpolator::m_fLastTime` (Xbox PDB), a float.
        0x08 m_fLastTime: u32,
        /// `m_fStartTime` (Xbox PDB), a float.
        0x0C m_fStartTime: u32,
        /// `m_fEndTime` (Xbox PDB), a float.
        0x10 m_fEndTime: u32,
        /// `m_spData` (Xbox PDB): `NiPointer<NiBSplineData>`.
        0x14 m_spData: u32,
        /// `m_spBasisData` (Xbox PDB): `NiPointer<NiBSplineBasisData>`.
        0x18 m_spBasisData: u32,
    }
}

/// The class's virtual table (`0109ae8c`).
const VTABLE: u32 = 0x0109_ae8c;
/// The floats the constructor copies into the start and end times (`0109ae80`, `01015f5c`).
const START_TIME_DEFAULT: u32 = 0x0109_ae80;
const END_TIME_DEFAULT: u32 = 0x0101_5f5c;
/// The doubles `GetActiveTimeRange` compares the times with (`010231b0`, `010241b0`).
const UNSET_START: u32 = 0x0102_31b0;
const UNSET_END: u32 = 0x0102_41b0;
/// The class's `NiRTTI` record (`011f4240`; its first word is the class name).
const RTTI: u32 = 0x011f_4240;
/// `"m_fStartTime"` (`0109af98`) and `"m_fEndTime"` (`0109af8c`).
const NAME_START_TIME: u32 = 0x0109_af98;
const NAME_END_TIME: u32 = 0x0109_af8c;
/// The class's size (the deleting destructor's sized delete).
const SIZE: u32 = 0x1c;
/// A handle that names no control points.
const INVALID_HANDLE: u32 = 0xffff;

/// `NiInterpolator`'s constructor (`00a56ff0`) and destructor (`00a57010`); `thiscall`, no stack
/// word.
const INTERPOLATOR_CONSTRUCTOR: u32 = 0x00a5_6ff0;
const INTERPOLATOR_DESTRUCTOR: u32 = 0x00a5_7010;
/// `NiInterpolator::LoadBinary` (`00a88a40`; `thiscall`: stream).
const INTERPOLATOR_LOAD_BINARY: u32 = 0x00a8_8a40;
/// The base member copy `CopyMembers` runs first (`00aa1000`; `thiscall` on the source: clone,
/// cloning process).
const BASE_COPY_MEMBERS: u32 = 0x00aa_1000;
/// `NiObject::Clone` (`00a5d3f0`; `thiscall`: cloning process), answers the copy.
const OBJECT_CLONE: u32 = 0x00a5_d3f0;
/// `NiStream::ResolveLinkID` (`00a64620`; `thiscall`, no stack word): the next linked object.
const RESOLVE_LINK_ID: u32 = 0x00a6_4620;
/// `InterlockedIncrement` and `InterlockedDecrement` (import slots).
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// `NiRefObject::DeleteThis`, virtual slot 4.
const SLOT_DELETE_THIS: u32 = 0x04;
/// The base `RegisterStreamables` (`00a81fe0`), `IsEqual` (`00ba87d0`) and `SaveBinary`
/// (`00a724d0`); `thiscall`, one word each.
const BASE_REGISTER_STREAMABLES: u32 = 0x00a8_1fe0;
const BASE_IS_EQUAL: u32 = 0x00ba_87d0;
const BASE_SAVE_BINARY: u32 = 0x00a7_24d0;
/// `NiInterpolator::GetViewerStrings` (`00a570b0`; `thiscall`, one word).
const INTERPOLATOR_GET_VIEWER_STRINGS: u32 = 0x00a5_70b0;
/// `NiGetViewerString` (`00a7d330`, `cdecl (text)`) and its float overload (`00a7d550`,
/// `cdecl (name, value)`); the viewer-string array's grow (`0096ad30`, `thiscall (array; new
/// capacity)`) and store (`0096ae90`, `thiscall (array; index, &string)`).
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;

/// `NiBSplineInterpolator` virtual slots (Xbox PDB names): `GetChannelCount` +0xDC,
/// `GetControlPointCount` +0xE0, `GetDimension` +0xE4, `UsesCompressedControlPoints` +0xF0,
/// `GetControlHandle` +0xF8.
const SLOT_GET_CHANNEL_COUNT: u32 = 0xdc;
const SLOT_GET_CONTROL_POINT_COUNT: u32 = 0xe0;
const SLOT_GET_DIMENSION: u32 = 0xe4;
const SLOT_USES_COMPRESSED_CONTROL_POINTS: u32 = 0xf0;
const SLOT_GET_CONTROL_HANDLE: u32 = 0xf8;
/// `NiObject` virtual slots: `RegisterStreamables` +0x54, `IsEqual` +0x5C, `GetViewerStrings`
/// +0x60; and the stream's link-id write +0x30.
const SLOT_REGISTER_STREAMABLES: u32 = 0x54;
const SLOT_IS_EQUAL: u32 = 0x5c;
const SLOT_GET_VIEWER_STRINGS: u32 = 0x60;
const SLOT_STREAM_LINK_ID: u32 = 0x30;

/// The stream's input object (+0x24C) and output object (+0x250), their positions (+4), the read
/// function (input +8) and the write function (output +0xC).
const STREAM_INPUT: u32 = 0x24c;
const STREAM_OUTPUT: u32 = 0x250;
const STREAM_POSITION: u32 = 0x4;
const STREAM_READ: u32 = 0x8;
const STREAM_WRITE: u32 = 0xc;

/// The low 16 bits of a word (a channel, compared as the exe compares it).
fn low16(value: u32) -> u16 {
    let bytes = value.to_le_bytes();
    u16::from_le_bytes([bytes[0], bytes[1]])
}

/// The inline `NiPointer` reference: `InterlockedIncrement` of the count at +4.
fn add_ref(e: &mut Engine, object: u32) {
    e.call(INTERLOCKED_INCREMENT, &args![object.wrapping_add(4)]);
}

/// The inline `NiPointer` release: `InterlockedDecrement` of the count at +4 and, when it
/// reaches zero, the object's `DeleteThis` (virtual slot 4).
fn release(e: &mut Engine, object: u32) {
    if e.call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .u32()
        == 0
    {
        e.vcall(object, SLOT_DELETE_THIS, &args![]);
    }
}

/// The inline `NiPointer::operator=` for the pointer stored at `slot`.
fn assign_pointer(e: &mut Engine, slot: u32, new: u32) {
    let old = e.mem.u32(slot);
    if old != new {
        if old != 0 {
            release(e, old);
        }
        e.mem.set_u32(slot, new);
        if new != 0 {
            add_ref(e, new);
        }
    }
}

/// One 4-byte read into `destination` through the stream's input object (`NiStream` +0x24C; read
/// function at +8, `cdecl` (input, destination, 4, address of the component size 4, 1)); the
/// answer added to the input's position at +4.
fn read_word(e: &mut Engine, stream: Ptr, destination: u32) {
    let input = e.mem.u32(stream.addr().wrapping_add(STREAM_INPUT));
    let read = e.mem.u32(input.wrapping_add(STREAM_READ));
    let answer = e.with_stack(4, |e, size| {
        e.mem.set_u32(size.addr(), 4);
        e.call(read, &args![input, destination, 4u32, size, 1u32])
            .u32()
    });
    let total = e
        .mem
        .u32(input.wrapping_add(STREAM_POSITION))
        .wrapping_add(answer);
    e.mem.set_u32(input.wrapping_add(STREAM_POSITION), total);
}

/// One 4-byte write from `source` through the stream's output object (`NiStream` +0x250; write
/// function at +0xC, `cdecl` (output, source, 4, address of the component size 4, 1)); the
/// answer added to the output's position at +4.
fn write_word(e: &mut Engine, stream: Ptr, source: u32) {
    let output = e.mem.u32(stream.addr().wrapping_add(STREAM_OUTPUT));
    let write = e.mem.u32(output.wrapping_add(STREAM_WRITE));
    let answer = e.with_stack(4, |e, size| {
        e.mem.set_u32(size.addr(), 4);
        e.call(write, &args![output, source, 4u32, size, 1u32])
            .u32()
    });
    let total = e
        .mem
        .u32(output.wrapping_add(STREAM_POSITION))
        .wrapping_add(answer);
    e.mem.set_u32(output.wrapping_add(STREAM_POSITION), total);
}

/// Appends `text` to a viewer-string array as the exe's inlined `Add` does: when the 16-bit size
/// (+0xA) has reached the capacity (+0x8) the array grows to the step (+0xE) plus the size, then
/// the string is stored at the old size (through a stack slot holding it).
fn push_viewer_string(e: &mut Engine, strings: u32, text: u32) {
    let size = u32::from(e.mem.u16(strings.wrapping_add(0xa)));
    if size >= u32::from(e.mem.u16(strings.wrapping_add(8))) {
        let step = u32::from(e.mem.u16(strings.wrapping_add(0xe)));
        e.call(STRINGS_GROW, &args![strings, step.wrapping_add(size)]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![strings, size, slot]);
    });
}

// Typed from 00a57d60
/// `NiBSplineInterpolator::GetActiveTimeRange` (Xbox PDB; `thiscall`, `RET 8`: addresses of the
/// begin and end times). When the begin time equals the double at `010231b0` and the end time the
/// one at `010241b0` (the unset range; a NaN is unequal) both become 0; otherwise they become the
/// interpolator's start and end times (x87 copies).
pub fn get_active_time_range(
    e: &mut Engine,
    this: Ptr<NiBSplineInterpolator>,
    begin: Ptr,
    end: Ptr,
) {
    let unset_start = f64::from_bits(e.mem.u64(UNSET_START));
    if x87_load32(e.mem.u32(begin.addr())) == unset_start {
        let unset_end = f64::from_bits(e.mem.u64(UNSET_END));
        if x87_load32(e.mem.u32(end.addr())) == unset_end {
            e.mem.set_u32(begin.addr(), 0);
            e.mem.set_u32(end.addr(), 0);
            return;
        }
    }
    let start = x87_quiet_bits(e.get(this, NiBSplineInterpolator::m_fStartTime));
    e.mem.set_u32(begin.addr(), start);
    let finish = x87_quiet_bits(e.get(this, NiBSplineInterpolator::m_fEndTime));
    e.mem.set_u32(end.addr(), finish);
}

// Typed from 00a57da0
/// `NiBSplineInterpolator::GetAllocatedSize` (Xbox PDB, matched by the engine map; `thiscall`,
/// one word: the channel): the channel's dimension times its control point count (both virtual,
/// given the channel word) times 2 with compressed control points (vtable +0xF0), 4 without.
pub fn get_allocated_size(e: &mut Engine, this: Ptr<NiBSplineInterpolator>, channel: u32) -> u32 {
    let object = this.addr();
    let compressed = e
        .vcall(object, SLOT_USES_COMPRESSED_CONTROL_POINTS, &args![])
        .bool();
    let dimension = e.vcall(object, SLOT_GET_DIMENSION, &args![channel]).u32();
    let count = e
        .vcall(object, SLOT_GET_CONTROL_POINT_COUNT, &args![channel])
        .u32();
    let size = dimension.wrapping_mul(count);
    if compressed {
        size.wrapping_add(size)
    } else {
        let size = size.wrapping_add(size);
        size.wrapping_add(size)
    }
}

// Typed from 00a57e00
/// `NiBSplineInterpolator::GetControlPointCount` (Xbox PDB, matched by the engine map;
/// `thiscall`, one word: the channel): for a channel below the channel count (vtable +0xDC,
/// 16-bit compare), with data and a control handle (vtable +0xF8, given the whole channel word)
/// other than 0xFFFF, the first word of the basis data's degree-3 basis (`00a62660`); otherwise 0.
pub fn get_control_point_count(
    e: &mut Engine,
    this: Ptr<NiBSplineInterpolator>,
    channel: u32,
) -> u32 {
    let object = this.addr();
    let channels = e.vcall(object, SLOT_GET_CHANNEL_COUNT, &args![]).u16();
    if low16(channel) < channels && e.get(this, NiBSplineInterpolator::m_spData) != 0 {
        let handle = e
            .vcall(object, SLOT_GET_CONTROL_HANDLE, &args![channel])
            .u32();
        if handle != INVALID_HANDLE {
            let basis_data = e.get(this, NiBSplineInterpolator::m_spBasisData);
            let basis = typed_call!(
                FAMILY,
                0x00a6_2660,
                bspline::degree3_basis(e, Ptr::new(basis_data))
            );
            return e.mem.u32(basis.addr());
        }
    }
    0
}

// Typed from 00a57e50
/// `NiBSplineInterpolator::RegisterStreamables` (Xbox PDB, matched by the engine map;
/// `thiscall`, one word: the stream): false when the base registration (`00a81fe0`) answers
/// false; otherwise the data and the basis data (when set) register themselves (vtable +0x54)
/// and the answer is true.
pub fn register_streamables(e: &mut Engine, this: Ptr<NiBSplineInterpolator>, stream: Ptr) -> bool {
    if !e
        .call(BASE_REGISTER_STREAMABLES, &args![this, stream])
        .bool()
    {
        return false;
    }
    let data = e.get(this, NiBSplineInterpolator::m_spData);
    if data != 0 {
        e.vcall(data, SLOT_REGISTER_STREAMABLES, &args![stream]);
    }
    let basis_data = e.get(this, NiBSplineInterpolator::m_spBasisData);
    if basis_data != 0 {
        e.vcall(basis_data, SLOT_REGISTER_STREAMABLES, &args![stream]);
    }
    true
}

// Typed from 00a57e90
/// `NiBSplineInterpolator::IsEqual` (Xbox PDB, matched by the engine map; `thiscall`, one word:
/// the other object), as the exe has it: after the base `IsEqual` (`00ba87d0`), equal start and
/// end times (`FUCOMPP`; a NaN is unequal) answer true. Otherwise the data and then the basis
/// data are compared the usual way (both null, or both set and equal by the first's `IsEqual`,
/// vtable +0x5C; a mismatch stops), but every way through that answers false.
pub fn is_equal(
    e: &mut Engine,
    this: Ptr<NiBSplineInterpolator>,
    other: Ptr<NiBSplineInterpolator>,
) -> bool {
    if !e.call(BASE_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    let start = x87_load32(e.get(this, NiBSplineInterpolator::m_fStartTime));
    let other_start = x87_load32(e.get(other, NiBSplineInterpolator::m_fStartTime));
    if other_start == start {
        let end = x87_load32(e.get(this, NiBSplineInterpolator::m_fEndTime));
        let other_end = x87_load32(e.get(other, NiBSplineInterpolator::m_fEndTime));
        if other_end == end {
            return true;
        }
    }
    let data = e.get(this, NiBSplineInterpolator::m_spData);
    let other_data = e.get(other, NiBSplineInterpolator::m_spData);
    if data != 0 {
        if other_data == 0 {
            return false;
        }
        if !e.vcall(data, SLOT_IS_EQUAL, &args![other_data]).bool() {
            return false;
        }
    } else if other_data != 0 {
        return false;
    }
    let basis_data = e.get(this, NiBSplineInterpolator::m_spBasisData);
    let other_basis_data = e.get(other, NiBSplineInterpolator::m_spBasisData);
    if basis_data != 0 && other_basis_data != 0 {
        // The exe drops this answer: the code after the call returns false.
        e.vcall(basis_data, SLOT_IS_EQUAL, &args![other_basis_data]);
    }
    false
}

// Typed from 00a57f20
/// `NiBSplineInterpolator::NiBSplineInterpolator(NiBSplineData*, NiBSplineBasisData*)`
/// (unnamed in the engine map; `thiscall`, `RET 8`): the `NiInterpolator` constructor
/// (`00a56ff0`), the start and end times from the floats at `0109ae80` and `01015f5c` (through
/// the x87 stack), the class's virtual table, then both pointers stored and counted (when not
/// null). Answers `this`.
pub fn constructor(
    e: &mut Engine,
    this: Ptr<NiBSplineInterpolator>,
    data: u32,
    basis_data: u32,
) -> Ptr<NiBSplineInterpolator> {
    e.call(INTERPOLATOR_CONSTRUCTOR, &args![this]);
    let start = x87_quiet_bits(e.global::<u32>(START_TIME_DEFAULT));
    e.set(this, NiBSplineInterpolator::m_fStartTime, start);
    let end = x87_quiet_bits(e.global::<u32>(END_TIME_DEFAULT));
    e.set(this, NiBSplineInterpolator::m_fEndTime, end);
    e.mem.set_u32(this.addr(), VTABLE);
    e.set(this, NiBSplineInterpolator::m_spData, data);
    if data != 0 {
        add_ref(e, data);
    }
    e.set(this, NiBSplineInterpolator::m_spBasisData, basis_data);
    if basis_data != 0 {
        add_ref(e, basis_data);
    }
    this
}

// Typed from 00a57f80
/// `NiBSplineInterpolator::~NiBSplineInterpolator` (Xbox PDB; `thiscall`): stores the class's
/// virtual table, releases the basis data and the data (when set), then the `NiInterpolator`
/// destructor (`00a57010`, a jump).
pub fn destructor(e: &mut Engine, this: Ptr<NiBSplineInterpolator>) {
    e.mem.set_u32(this.addr(), VTABLE);
    let basis_data = e.get(this, NiBSplineInterpolator::m_spBasisData);
    if basis_data != 0 {
        release(e, basis_data);
    }
    let data = e.get(this, NiBSplineInterpolator::m_spData);
    if data != 0 {
        release(e, data);
    }
    e.call(INTERPOLATOR_DESTRUCTOR, &args![this]);
}

// Typed from 00a57fd0
/// `NiBSplineInterpolator::CopyMembers` (unnamed in the engine map; `thiscall` on the source,
/// `RET 8`: clone, cloning process). The base copy (`00aa1000`), the end and start times (x87
/// copies), the data pointer assigned to the clone's (counted), and, when the source has basis
/// data, its clone (`NiObject::Clone`, `00a5d3f0`) assigned.
pub fn copy_members(
    e: &mut Engine,
    this: Ptr<NiBSplineInterpolator>,
    clone: Ptr<NiBSplineInterpolator>,
    cloning: Ptr,
) {
    e.call(BASE_COPY_MEMBERS, &args![this, clone, cloning]);
    let end = x87_quiet_bits(e.get(this, NiBSplineInterpolator::m_fEndTime));
    e.set(clone, NiBSplineInterpolator::m_fEndTime, end);
    let start = x87_quiet_bits(e.get(this, NiBSplineInterpolator::m_fStartTime));
    e.set(clone, NiBSplineInterpolator::m_fStartTime, start);
    let slot = clone.addr().wrapping_add(0x14);
    let old = e.mem.u32(slot);
    if old != e.get(this, NiBSplineInterpolator::m_spData) {
        if old != 0 {
            release(e, old);
        }
        let data = e.get(this, NiBSplineInterpolator::m_spData);
        e.mem.set_u32(slot, data);
        if data != 0 {
            add_ref(e, data);
        }
    }
    let basis_data = e.get(this, NiBSplineInterpolator::m_spBasisData);
    if basis_data != 0 {
        let copy = e.call(OBJECT_CLONE, &args![basis_data, cloning]).u32();
        assign_pointer(e, clone.addr().wrapping_add(0x18), copy);
    }
}

// Typed from 00a58080
/// `NiBSplineInterpolator::LoadBinary` (Xbox PDB; `thiscall`, `RET 4`: stream).
/// `NiInterpolator::LoadBinary` (`00a88a40`), the start and end times (one 4-byte read each),
/// then the data and the basis data as the next two linked objects (`NiStream::ResolveLinkID`,
/// `00a64620`), each assigned and counted.
pub fn load_binary(e: &mut Engine, this: Ptr<NiBSplineInterpolator>, stream: Ptr) {
    e.call(INTERPOLATOR_LOAD_BINARY, &args![this, stream]);
    read_word(e, stream, this.addr().wrapping_add(0xc));
    read_word(e, stream, this.addr().wrapping_add(0x10));
    let data = e.call(RESOLVE_LINK_ID, &args![stream]).u32();
    assign_pointer(e, this.addr().wrapping_add(0x14), data);
    let basis_data = e.call(RESOLVE_LINK_ID, &args![stream]).u32();
    assign_pointer(e, this.addr().wrapping_add(0x18), basis_data);
}

// Typed from 00a58160
/// `NiBSplineInterpolator::SaveBinary` (Xbox PDB, matched by the engine map; `thiscall`, one
/// word: the stream): the base `SaveBinary` (`00a724d0`), the start and end times (one 4-byte
/// write each), then the data's and the basis data's link ids (the stream's vtable +0x30).
pub fn save_binary(e: &mut Engine, this: Ptr<NiBSplineInterpolator>, stream: Ptr) {
    e.call(BASE_SAVE_BINARY, &args![this, stream]);
    write_word(e, stream, this.addr().wrapping_add(0xc));
    write_word(e, stream, this.addr().wrapping_add(0x10));
    let data = e.get(this, NiBSplineInterpolator::m_spData);
    e.vcall(stream.addr(), SLOT_STREAM_LINK_ID, &args![data]);
    let basis_data = e.get(this, NiBSplineInterpolator::m_spBasisData);
    e.vcall(stream.addr(), SLOT_STREAM_LINK_ID, &args![basis_data]);
}

// Typed from 00a581e0
/// `NiBSplineInterpolator::_scalar_deleting_destructor_` (Xbox PDB): runs the destructor body at
/// `00a57f80`, then the sized delete (`00aa1460`, `(this, size)`) of 0x1c bytes when bit 0 of
/// `flags` is set. Answers `this`.
pub fn scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<NiBSplineInterpolator>,
    flags: u32,
) -> Ptr<NiBSplineInterpolator> {
    e.call(0x00a5_7f80, &args![this]);
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), SIZE)
        );
    }
    this
}

// Typed from 00a58200
/// `NiBSplineInterpolator::GetViewerStrings` (Xbox PDB, matched by the engine map; `thiscall`,
/// one word: the strings array): `NiInterpolator::GetViewerStrings` (`00a570b0`), then the class
/// name (the first word of the `NiRTTI` record), `m_fStartTime` and `m_fEndTime` (the floats
/// through the FPU) appended, then the data's and the basis data's own strings (vtable +0x60,
/// when set).
pub fn get_viewer_strings(e: &mut Engine, this: Ptr<NiBSplineInterpolator>, strings: Ptr) {
    e.call(INTERPOLATOR_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name: u32 = e.global(RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    push_viewer_string(e, strings.addr(), text);
    let start = x87_quiet_bits(e.get(this, NiBSplineInterpolator::m_fStartTime));
    let text = e
        .call(NI_GET_VIEWER_STRING_FLOAT, &args![NAME_START_TIME, start])
        .u32();
    push_viewer_string(e, strings.addr(), text);
    let end = x87_quiet_bits(e.get(this, NiBSplineInterpolator::m_fEndTime));
    let text = e
        .call(NI_GET_VIEWER_STRING_FLOAT, &args![NAME_END_TIME, end])
        .u32();
    push_viewer_string(e, strings.addr(), text);
    let data = e.get(this, NiBSplineInterpolator::m_spData);
    if data != 0 {
        e.vcall(data, SLOT_GET_VIEWER_STRINGS, &args![strings]);
    }
    let basis_data = e.get(this, NiBSplineInterpolator::m_spBasisData);
    if basis_data != 0 {
        e.vcall(basis_data, SLOT_GET_VIEWER_STRINGS, &args![strings]);
    }
}
