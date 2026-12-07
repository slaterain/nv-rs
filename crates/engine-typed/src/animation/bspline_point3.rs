//! `NiBSplinePoint3Interpolator` (an Xbox PDB NiAnimation source unit): the interpolator of a
//! `NiPoint3` from a B-spline curve. This module has the control handle's getter and setter, the
//! member copy, `Update` (the curve's degree-3 value at a time into the point), the factory and the
//! clone, the binary load and save, the equality and the viewer strings. The objects stay in guest
//! memory (stage 1), each function registered at its exe address.
//!
//! Fields as the code reads them (Xbox PDB): `NiBSplineInterpolator`'s last time (+8), start time
//! (+0xc), end time (+0x10), spline data (+0x14) and basis data (+0x18); this class's point value
//! (+0x1c, three floats) and control-point handle (+0x28). The object is 0x2c bytes.
//!
//! **Floats.** The animation family runs on main and on the AI threads: `Update`'s normalized time
//! `(time - start) / (end - start)` is computed once over [`Real`] at the running thread's
//! precision, and every float the exe moves through the x87 stack is quieted as its `FLD`/`FSTP`
//! does ([`engine_core::x87::x87_quiet_bits`]).

use crate::native::{float_precision, Real};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

use super::bspline;
use super::FAMILY;

/// The class's vtable (RTTI `.?AVNiBSplinePoint3Interpolator@@`) and the object's size.
const VTABLE: u32 = 0x0109_96dc;
const OBJECT_SIZE: u32 = 0x2c;
/// `operator new` (`00aa13e0`, `cdecl (size)`).
const OPERATOR_NEW: u32 = 0x00aa_13e0;
/// The `NiBSplineInterpolator(NiBSplineData*, NiBSplineBasisData*)` constructor (`00a57f20`), its
/// `CopyMembers` (`00a57fd0`), `IsEqual` (`00a57e90`), `LoadBinary` (`00a58080`), `SaveBinary`
/// (`00a58160`) and `GetViewerStrings` (`00a58200`); `thiscall`, one word each.
const BASE_CONSTRUCTOR: u32 = 0x00a5_7f20;
const BASE_COPY_MEMBERS: u32 = 0x00a5_7fd0;
const BASE_IS_EQUAL: u32 = 0x00a5_7e90;
const BASE_LOAD_BINARY: u32 = 0x00a5_8080;
const BASE_SAVE_BINARY: u32 = 0x00a5_8160;
const BASE_GET_VIEWER_STRINGS: u32 = 0x00a5_8200;
/// `NiColor::LoadBinary` (`00a59be0`) and `NiColor::SaveBinary` (`00a69780`): three floats.
const COLOR_LOAD_BINARY: u32 = 0x00a5_9be0;
const COLOR_SAVE_BINARY: u32 = 0x00a6_9780;
/// `00439090` (`thiscall (point; other)`, no engine map name): the negation of `004390c0`'s answer
/// on the two points; by its use here, true when they differ.
const POINT3_NOT_EQUAL: u32 = 0x0043_9090;
/// `NiGetViewerString` (`00a7d330`) and its unsigned overload (`00a7d510`); the viewer-string
/// array's grow (`0096ad30`) and store (`0096ae90`).
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_UNSIGNED: u32 = 0x00a7_d510;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
/// The class's `NiRTTI` record (`011f3ff4`: its first word is the name pointer) and the name
/// `"m_kPoint3CPHandle"` (`010997dc`).
const RTTI: u32 = 0x011f_3ff4;
const NAME_HANDLE: u32 = 0x0109_97dc;
/// The interpolator's fields.
const LAST_TIME: u32 = 0x8;
const START_TIME: u32 = 0xc;
const END_TIME: u32 = 0x10;
const SPLINE_DATA: u32 = 0x14;
const BASIS_DATA: u32 = 0x18;
const POINT3_VALUE: u32 = 0x1c;
const POINT3_HANDLE: u32 = 0x28;
/// The handle that means "no control points".
const INVALID_HANDLE: u32 = 0xffff;
/// `NiStream`'s reader (+0x24c: its read function at +8, the byte count at +4) and writer
/// (+0x250: its write function at +0xc, the byte count at +4).
const READER: u32 = 0x24c;
const WRITER: u32 = 0x250;
const READ_FUNCTION: u32 = 8;
const WRITE_FUNCTION: u32 = 0xc;
const STREAM_COUNT: u32 = 4;

/// A new point3 interpolator in a block from `operator new`: the base constructor with no data and
/// no basis data, the vtable and the handle 0xFFFF. Null when the allocation fails.
fn new_point3(e: &mut Engine) -> u32 {
    let object = e.call(OPERATOR_NEW, &args![OBJECT_SIZE]).u32();
    if object == 0 {
        return 0;
    }
    e.call(BASE_CONSTRUCTOR, &args![object, 0u32, 0u32]);
    e.mem.set_u32(object, VTABLE);
    e.mem
        .set_u32(object.wrapping_add(POINT3_HANDLE), INVALID_HANDLE);
    object
}

/// Copies the point value and the handle (four words) between objects.
fn copy_value_and_handle(e: &mut Engine, from: u32, to: u32) {
    for offset in [POINT3_VALUE, 0x20, 0x24, POINT3_HANDLE] {
        let word = e.mem.u32(from.wrapping_add(offset));
        e.mem.set_u32(to.wrapping_add(offset), word);
    }
}

// Typed from 00a50640
/// `NiBSplinePoint3Interpolator::GetControlHandle` (Xbox PDB; `thiscall`, one word: the channel,
/// compared as 16 bits): the handle for channel 0, 0xFFFF for any other.
pub fn get_control_handle(e: &mut Engine, this: Ptr, channel: u32) -> u32 {
    if channel & 0xffff != 0 {
        return INVALID_HANDLE;
    }
    e.mem.u32(this.addr().wrapping_add(POINT3_HANDLE))
}

// Typed from 00a50660
/// `NiBSplinePoint3Interpolator::SetControlHandle` (Xbox PDB; `thiscall (this; handle, channel)`):
/// stores the whole handle word for channel 0 (16-bit compare), nothing for another.
pub fn set_control_handle(e: &mut Engine, this: Ptr, handle: u32, channel: u32) {
    if channel & 0xffff == 0 {
        e.mem
            .set_u32(this.addr().wrapping_add(POINT3_HANDLE), handle);
    }
}

// Typed from 00a50680
/// `NiBSplinePoint3Interpolator::CopyMembers` (body; the engine map has no name):
/// `thiscall (this; dest, cloning)`: the base class's `CopyMembers` (`00a57fd0`), then the point
/// value (+0x1c, 3 words) and the control-point handle (+0x28) copied word for word.
pub fn copy_members(e: &mut Engine, this: Ptr, dest: Ptr, cloning: Ptr) {
    e.call(BASE_COPY_MEMBERS, &args![this, dest, cloning]);
    copy_value_and_handle(e, this.addr(), dest.addr());
}

/// `(time - start) / (end - start)` at precision `R`, stored as a float's bits.
fn normalized<R: Real>(e: &Engine, object: u32, time: f32) -> u32 {
    let start = R::load(e.mem.u32(object.wrapping_add(START_TIME)));
    let end = R::load(e.mem.u32(object.wrapping_add(END_TIME)));
    ((R::load(time.to_bits()) - start) / (end - start)).store()
}

// Typed from 00a50710
/// `NiBSplinePoint3Interpolator::Update` (Xbox PDB; `thiscall (this; time, target, &point)`,
/// `RET 0xC`; the target is not read): at the last time (`FUCOMP` equal) the value is copied out.
/// Otherwise, unless the handle is 0xFFFF, the value becomes the spline data's degree-3 value
/// (`00a52550`, dimension 3, into a stack buffer) at the normalized time
/// `(time - start) / (end - start)` (native at the running thread's precision, stored as a
/// float), its three floats copied in through the x87; then the value is copied out and the time
/// (through the x87) becomes the last time. Always true.
pub fn update(e: &mut Engine, this: Ptr, time: f32, _target: u32, point: Ptr) -> bool {
    let object = this.addr();
    let copy_out = |e: &mut Engine| {
        for i in 0..3u32 {
            let value = e.mem.u32(object.wrapping_add(POINT3_VALUE + 4 * i));
            e.mem.set_u32(point.addr().wrapping_add(4 * i), value);
        }
    };
    if time == f32::from_bits(e.mem.u32(object.wrapping_add(LAST_TIME))) {
        copy_out(e);
        return true;
    }
    let handle = e.mem.u32(object.wrapping_add(POINT3_HANDLE));
    if handle != INVALID_HANDLE {
        let normalized = if float_precision() {
            normalized::<f32>(e, object, time)
        } else {
            normalized::<f64>(e, object, time)
        };
        let data = Ptr::new(e.mem.u32(object.wrapping_add(SPLINE_DATA)));
        let basis = Ptr::new(e.mem.u32(object.wrapping_add(BASIS_DATA)));
        e.with_stack(0xc, |e, result| {
            typed_call!(
                FAMILY,
                0x00a5_2550,
                bspline::value_degree3(
                    e,
                    data,
                    f32::from_bits(normalized),
                    result,
                    3,
                    basis,
                    handle
                )
            );
            for i in 0..3u32 {
                let value = x87_quiet_bits(e.mem.u32(result.addr().wrapping_add(4 * i)));
                e.mem
                    .set_u32(object.wrapping_add(POINT3_VALUE + 4 * i), value);
            }
        });
    }
    copy_out(e);
    e.mem.set_u32(
        object.wrapping_add(LAST_TIME),
        x87_quiet_bits(time.to_bits()),
    );
    true
}

// Typed from 00a507e0
/// `NiBSplinePoint3Interpolator::CreateClone` (Xbox PDB; `thiscall`, one word: the cloning
/// process): a new object as the factory builds it, the base `CopyMembers` (`00a57fd0`) into it,
/// then the point value and the handle copied as words (into address 0 when the allocation
/// failed, as the exe does). Answers the new object.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: u32) -> Ptr {
    let object = new_point3(e);
    e.call(BASE_COPY_MEMBERS, &args![this, object, cloning]);
    copy_value_and_handle(e, this.addr(), object);
    Ptr::new(object)
}

// Typed from 00a50840
/// The class's `CreateObject` (`cdecl`, no words; registered for
/// `"NiBSplinePoint3Interpolator"` by `00a2d8a0`; Ghidra has no function here and the engine map
/// no name): a new point3 interpolator (no data, no basis data, handle 0xFFFF), null when the
/// allocation fails.
pub fn create_object(e: &mut Engine) -> Ptr {
    Ptr::new(new_point3(e))
}

// Typed from 00a50880
/// `NiBSplinePoint3Interpolator::SaveBinary` (Xbox PDB; `thiscall`, one word: the stream): the
/// base `SaveBinary` (`00a58160`), the point value as three floats (`NiColor::SaveBinary` on
/// +0x1C), then the handle (4 bytes from +0x28 through the stream writer's function at its +0xC,
/// `cdecl (writer, this + 0x28, 4, &4, 1)`, the answer added to the writer's +4).
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(BASE_SAVE_BINARY, &args![this, stream]);
    e.call(
        COLOR_SAVE_BINARY,
        &args![this.addr().wrapping_add(POINT3_VALUE), stream],
    );
    let writer = e.mem.u32(stream.addr().wrapping_add(WRITER));
    let write_function = e.mem.u32(writer.wrapping_add(WRITE_FUNCTION));
    let source = this.addr().wrapping_add(POINT3_HANDLE);
    let written = e.with_stack(4, |e, size| {
        e.mem.set_u32(size.addr(), 4);
        e.call(write_function, &args![writer, source, 4u32, size, 1u32])
            .u32()
    });
    let position = e
        .mem
        .u32(writer.wrapping_add(STREAM_COUNT))
        .wrapping_add(written);
    e.mem.set_u32(writer.wrapping_add(STREAM_COUNT), position);
}

// Typed from 00a508d0
/// `NiBSplinePoint3Interpolator::IsEqual` (Xbox PDB; `thiscall`, one word: the other object): the
/// base `IsEqual` (`00a57e90`), the same point value (`00439090` answering false) and the same
/// handle.
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !e.call(BASE_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    if e.call(
        POINT3_NOT_EQUAL,
        &args![
            this.addr().wrapping_add(POINT3_VALUE),
            other.addr().wrapping_add(POINT3_VALUE)
        ],
    )
    .bool()
    {
        return false;
    }
    e.mem.u32(other.addr().wrapping_add(POINT3_HANDLE))
        == e.mem.u32(this.addr().wrapping_add(POINT3_HANDLE))
}

// Typed from 00a50910
/// `NiBSplinePoint3Interpolator::LoadBinary` (Xbox PDB; `thiscall`, one word: the stream): the
/// base `LoadBinary` (`00a58080`), the point value loaded as three floats (`NiColor`'s loader on
/// +0x1C), then the control-point handle read (4 bytes into +0x28 through the stream reader's
/// function at its +8, `cdecl (reader, this + 0x28, 4, &4, 1)`, the answer added to the reader's
/// +4).
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(BASE_LOAD_BINARY, &args![this, stream]);
    e.call(
        COLOR_LOAD_BINARY,
        &args![this.addr().wrapping_add(POINT3_VALUE), stream],
    );
    let reader = e.mem.u32(stream.addr().wrapping_add(READER));
    let read_function = e.mem.u32(reader.wrapping_add(READ_FUNCTION));
    let destination = this.addr().wrapping_add(POINT3_HANDLE);
    let read = e.with_stack(4, |e, size| {
        e.mem.set_u32(size.addr(), 4);
        e.call(read_function, &args![reader, destination, 4u32, size, 1u32])
            .u32()
    });
    let position = e
        .mem
        .u32(reader.wrapping_add(STREAM_COUNT))
        .wrapping_add(read);
    e.mem.set_u32(reader.wrapping_add(STREAM_COUNT), position);
}

/// Appends `text` to a viewer-string array as the exe's inlined `Add` does: when the 16-bit size
/// (+0xa) has reached the capacity (+0x8) the array grows to the step (+0xe) plus the size, then
/// the string is stored at the old size (through a stack slot holding it).
fn push_viewer_string(e: &mut Engine, strings: Ptr, text: u32) {
    let size = u32::from(e.mem.u16(strings.addr().wrapping_add(0xa)));
    if size >= u32::from(e.mem.u16(strings.addr().wrapping_add(8))) {
        let step = u32::from(e.mem.u16(strings.addr().wrapping_add(0xe)));
        e.call(STRINGS_GROW, &args![strings, step.wrapping_add(size)]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![strings, size, slot]);
    });
}

// Typed from 00a50960
/// `NiBSplinePoint3Interpolator::GetViewerStrings` (Xbox PDB; `thiscall`, one word: the strings
/// array): the base's strings (`00a58200`), then the class name (the first word of the `NiRTTI`
/// record) and `m_kPoint3CPHandle`, each appended.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(BASE_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name: u32 = e.global(RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    push_viewer_string(e, strings, text);
    let handle = e.mem.u32(this.addr().wrapping_add(POINT3_HANDLE));
    let text = e
        .call(NI_GET_VIEWER_STRING_UNSIGNED, &args![NAME_HANDLE, handle])
        .u32();
    push_viewer_string(e, strings, text);
}
