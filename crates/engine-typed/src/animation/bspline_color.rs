//! `NiBSplineColorInterpolator`: the interpolator of a `NiColorA` from a compact B-spline curve (the
//! Xbox PDB's NiAnimation source unit). This module has the
//! channel queries and the control handle, the constructor and the member copy, the deleting
//! destructor, `Update` (the curve's value at a time into the color), the factory and the clone,
//! the binary load and save, the equality and the viewer strings. The objects stay in guest memory
//! (stage 1), each function registered at its exe address. `Update`'s float maths is native at the
//! running thread's precision ([`Real`]), since the animation runs on the AI threads as well as
//! main; the curve is evaluated in place through [`super::bspline::value_degree3`].
//!
//! Fields as the code reads them (Xbox PDB): `NiBSplineInterpolator`'s last time (+8), start time
//! (+0xc), end time (+0x10), spline data (+0x14) and basis data (+0x18); this class's color value
//! (+0x1c, four floats) and control-point handle (+0x2c).

use super::bspline;
use super::FAMILY;
use crate::native::{float_precision, Real};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// The class's vtable (RTTI `.?AVNiBSplineColorInterpolator@@`) and the size the deleting
/// destructor frees.
const VTABLE: u32 = 0x0109_9d3c;
const OBJECT_SIZE: u32 = 0x34;
/// The base `NiBSplineInterpolator`'s constructor (`00a57f20`), destructor body (`00a57f80`),
/// member copy (`00a57fd0`), `RegisterStreamables` (`00a57e50`), `IsEqual` (`00a57e90`),
/// `LoadBinary` (`00a58080`), `SaveBinary` (`00a58160`) and `GetViewerStrings` (`00a58200`).
const BASE_CONSTRUCTOR: u32 = 0x00a5_7f20;
const DESTRUCTOR_BODY: u32 = 0x00a5_7f80;
const BASE_COPY_MEMBERS: u32 = 0x00a5_7fd0;
const BASE_REGISTER_STREAMABLES: u32 = 0x00a5_7e50;
const BASE_IS_EQUAL: u32 = 0x00a5_7e90;
const BASE_LOAD_BINARY: u32 = 0x00a5_8080;
const BASE_SAVE_BINARY: u32 = 0x00a5_8160;
const BASE_GET_VIEWER_STRINGS: u32 = 0x00a5_8200;
/// `NiBSplineData::GetValueDegree3` (`00a52550`), typed in this family as
/// [`super::bspline::value_degree3`].
/// `NiColorA::LoadBinary` (`00a69800`), `NiColorA::SaveBinary` (`00a698a0`) and
/// `NiColorA::operator!=` (`004a4c90`).
const COLOR_LOAD_BINARY: u32 = 0x00a6_9800;
const COLOR_SAVE_BINARY: u32 = 0x00a6_98a0;
const COLOR_NOT_EQUAL: u32 = 0x004a_4c90;
/// `NiBSplineInterpolator::GetControlPointCount` (vtable +0xE0, Xbox PDB slot name).
const SLOT_GET_CONTROL_POINT_COUNT: u32 = 0xe0;
/// `NiGetViewerString` (`00a7d330`) and its unsigned overload (`00a7d510`); the viewer-string
/// array's grow (`0096ad30`) and store (`0096ae90`).
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_UNSIGNED: u32 = 0x00a7_d510;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
/// The class's `NiRTTI` record (`011f402c`: its first word is the name pointer) and the name
/// `"m_kColorACPHandle"` (`01099e3c`).
const RTTI: u32 = 0x011f_402c;
const NAME_HANDLE: u32 = 0x0109_9e3c;
/// The interpolator's fields.
const LAST_TIME: u32 = 0x8;
const START_TIME: u32 = 0xc;
const END_TIME: u32 = 0x10;
const SPLINE_DATA: u32 = 0x14;
const BASIS_DATA: u32 = 0x18;
const COLOR_VALUE: u32 = 0x1c;
const COLOR_HANDLE: u32 = 0x2c;
/// The handle that means "no control points".
const INVALID_HANDLE: u32 = 0xffff;
/// `NiStream`'s reader (+0x24c: its read function at +8, the byte count at +4) and writer
/// (+0x250: its write function at +0xc, the byte count at +4).
const READER: u32 = 0x24c;
const WRITER: u32 = 0x250;
const READ_FUNCTION: u32 = 8;
const WRITE_FUNCTION: u32 = 0xc;
const STREAM_COUNT: u32 = 4;

/// Copies the color value and the handle (five words) between objects.
fn copy_color_and_handle(e: &mut Engine, from: u32, to: u32) {
    for offset in [COLOR_VALUE, 0x20, 0x24, 0x28, COLOR_HANDLE] {
        let word = e.mem.u32(from.wrapping_add(offset));
        e.mem.set_u32(to.wrapping_add(offset), word);
    }
}

/// Stores the class's vtable, the color 0 (four words) and `handle`: what the factory and the
/// clone give a new object.
fn set_up(e: &mut Engine, object: u32, handle: u32) {
    e.mem.set_u32(object, VTABLE);
    for i in 0..4 {
        e.mem.set_u32(object.wrapping_add(COLOR_VALUE + 4 * i), 0);
    }
    e.mem.set_u32(object.wrapping_add(COLOR_HANDLE), handle);
}

/// A new object as the factory builds it: 0x34 bytes from the allocator (null when the allocation
/// fails), the base constructor with no data and no basis data, then [`set_up`] with the handle
/// 0xFFFF.
fn new_color(e: &mut Engine) -> u32 {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, OBJECT_SIZE)
    );
    if object == 0 {
        return 0;
    }
    e.call(BASE_CONSTRUCTOR, &args![object, 0u32, 0u32]);
    set_up(e, object, INVALID_HANDLE);
    object
}

// Typed from 00a50610
/// `NiBSplineColorInterpolator::GetChannelPosed` (Xbox PDB; `thiscall`, one word: the channel,
/// compared as 16 bits): for channel 0, true when `GetControlPointCount(0)` (vtable +0xE0) is 0;
/// false for any other channel.
pub fn get_channel_posed(e: &mut Engine, this: Ptr, channel: u32) -> bool {
    if channel & 0xffff != 0 {
        return false;
    }
    e.vcall(this.addr(), SLOT_GET_CONTROL_POINT_COUNT, &args![0u32])
        .u32()
        == 0
}

// Typed from 00a50a40
/// `NiBSplineColorInterpolator::GetDegree` (Xbox PDB; `thiscall`, one word: the channel,
/// compared as 16 bits): 3 for channel 0, 0 for any other.
pub fn get_degree(_e: &mut Engine, _this: Ptr, channel: u32) -> u32 {
    (u32::from(channel & 0xffff != 0).wrapping_sub(1)) & 3
}

// Typed from 00a50b10
/// `NiBSplineColorInterpolator::RegisterStreamables` (Xbox PDB; `thiscall`, one word: the
/// stream): the base `NiBSplineInterpolator::RegisterStreamables`'s answer (`00a57e50`).
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    e.call(BASE_REGISTER_STREAMABLES, &args![this, stream])
        .bool()
}

// Typed from 00a51a00
/// `NiBSplineColorInterpolator::GetDimension` (Xbox PDB; `thiscall`, one word: the channel,
/// compared as 16 bits): 4 for channel 0, 0 for any other.
pub fn get_dimension(_e: &mut Engine, _this: Ptr, channel: u32) -> u32 {
    (u32::from(channel & 0xffff != 0).wrapping_sub(1)) & 4
}

// Typed from 00a51a20
/// `NiBSplineColorInterpolator::GetControlHandle` (Xbox PDB; `thiscall`, one word: the channel,
/// compared as 16 bits): the handle for channel 0, 0xFFFF for any other.
pub fn get_control_handle(e: &mut Engine, this: Ptr, channel: u32) -> u32 {
    if channel & 0xffff != 0 {
        return INVALID_HANDLE;
    }
    e.mem.u32(this.addr().wrapping_add(COLOR_HANDLE))
}

// Typed from 00a51a40
/// `NiBSplineColorInterpolator::SetControlHandle` (Xbox PDB; `thiscall (this; handle, channel)`):
/// stores the whole handle word for channel 0 (16-bit compare), nothing for another.
pub fn set_control_handle(e: &mut Engine, this: Ptr, handle: u32, channel: u32) {
    if channel & 0xffff == 0 {
        e.mem
            .set_u32(this.addr().wrapping_add(COLOR_HANDLE), handle);
    }
}

// Typed from 00a51a60
/// `NiBSplineColorInterpolator::CopyMembers` (body; `thiscall (this; dest, cloning)`): the base
/// `CopyMembers` (`00a57fd0`), then the color value and the handle copied word for word.
pub fn copy_members(e: &mut Engine, this: Ptr, dest: Ptr, cloning: u32) {
    e.call(BASE_COPY_MEMBERS, &args![this, dest, cloning]);
    copy_color_and_handle(e, this.addr(), dest.addr());
}

// Typed from 00a51ab0
/// The `NiBSplineColorInterpolator(NiBSplineData*, unsigned int, NiBSplineBasisData*)`
/// constructor (`thiscall (this; data, handle, basis data)`, `RET 0xC`): the base constructor on
/// the data and the basis data (`00a57f20`), the vtable, the color 0 and the handle. Returns
/// `this`.
pub fn construct(e: &mut Engine, this: Ptr, data: u32, handle: u32, basis_data: u32) -> Ptr {
    e.call(BASE_CONSTRUCTOR, &args![this, data, basis_data]);
    set_up(e, this.addr(), handle);
    this
}

// Typed from 00a51af0
/// `NiBSplineColorInterpolator::_scalar_deleting_destructor_` (Xbox PDB; `thiscall`, `RET 4`):
/// runs the destructor body at `00a57f80`, then the sized delete (`00aa1460`, `(this, size)`) of
/// 0x34 bytes when bit 0 of `flags` is set. Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(DESTRUCTOR_BODY, &args![this]);
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), OBJECT_SIZE)
        );
    }
    this
}

/// `(time - start) / (end - start)` at precision `R`, stored as a float.
fn normalized<R: Real>(e: &Engine, object: u32, time: f32) -> u32 {
    let start = R::load(e.mem.u32(object.wrapping_add(START_TIME)));
    let end = R::load(e.mem.u32(object.wrapping_add(END_TIME)));
    ((R::load(time.to_bits()) - start) / (end - start)).store()
}

// Typed from 00a51b10
/// `NiBSplineColorInterpolator::Update` (Xbox PDB; `thiscall (this; time, target, &color)`,
/// `RET 0xC`; the target is not read): at the last time the color is copied out. Otherwise,
/// unless the handle is 0xFFFF, the color becomes the spline data's degree-3 value
/// (`00a52550`, dimension 4, into a stack buffer) at the normalized time
/// `(time - start) / (end - start)` (native at the running thread's precision, stored as a
/// float), its four floats copied in through the x87; then the color is copied out and the time
/// (through the x87) becomes the last time. Always true.
pub fn update(e: &mut Engine, this: Ptr, time: f32, _target: u32, color: Ptr) -> bool {
    let object = this.addr();
    let copy_out = |e: &mut Engine| {
        for i in 0..4 {
            let value = e.mem.u32(object.wrapping_add(COLOR_VALUE + 4 * i));
            e.mem.set_u32(color.addr().wrapping_add(4 * i), value);
        }
    };
    if time == f32::from_bits(e.mem.u32(object.wrapping_add(LAST_TIME))) {
        copy_out(e);
        return true;
    }
    let handle = e.mem.u32(object.wrapping_add(COLOR_HANDLE));
    if handle != INVALID_HANDLE {
        let normalized = if float_precision() {
            normalized::<f32>(e, object, time)
        } else {
            normalized::<f64>(e, object, time)
        };
        let data = Ptr::new(e.mem.u32(object.wrapping_add(SPLINE_DATA)));
        let basis = Ptr::new(e.mem.u32(object.wrapping_add(BASIS_DATA)));
        e.with_stack(0x10, |e, result| {
            typed_call!(
                FAMILY,
                0x00a5_2550,
                bspline::value_degree3(
                    e,
                    data,
                    f32::from_bits(normalized),
                    result,
                    4,
                    basis,
                    handle
                )
            );
            for i in 0..4 {
                let value = x87_quiet_bits(e.mem.u32(result.addr().wrapping_add(4 * i)));
                e.mem
                    .set_u32(object.wrapping_add(COLOR_VALUE + 4 * i), value);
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

// Typed from 00a51bf0
/// `NiBSplineColorInterpolator::CreateClone` (Xbox PDB; `thiscall`, one word: the cloning
/// process): a new object as the factory builds it, the base `CopyMembers` (`00a57fd0`) into it,
/// then the color and the handle copied as words (into address 0 when the allocation failed, as
/// the exe does). Answers the new object.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: u32) -> Ptr {
    let object = new_color(e);
    e.call(BASE_COPY_MEMBERS, &args![this, object, cloning]);
    copy_color_and_handle(e, this.addr(), object);
    Ptr::new(object)
}

// Typed from 00a51c60
/// The class's `CreateObject` (`cdecl`, no words; registered for
/// `"NiBSplineColorInterpolator"` by `00a2d8a0`): a new color interpolator (no data, no basis
/// data, color 0, handle 0xFFFF), null when the allocation fails.
pub fn create_object(e: &mut Engine) -> Ptr {
    Ptr::new(new_color(e))
}

// Typed from 00a51ca0
/// `NiBSplineColorInterpolator::SaveBinary` (Xbox PDB; `thiscall`, one word: the stream): the
/// base `SaveBinary` (`00a58160`), the color (`NiColorA::SaveBinary` on +0x1C), then the handle
/// (4 bytes from +0x2C through the stream writer's function at its +0xC, `cdecl (writer,
/// this + 0x2c, 4, &4, 1)`, the answer added to the writer's +4).
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(BASE_SAVE_BINARY, &args![this, stream]);
    e.call(
        COLOR_SAVE_BINARY,
        &args![this.addr().wrapping_add(COLOR_VALUE), stream],
    );
    let writer = e.mem.u32(stream.addr().wrapping_add(WRITER));
    let write_function = e.mem.u32(writer.wrapping_add(WRITE_FUNCTION));
    let source = this.addr().wrapping_add(COLOR_HANDLE);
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

// Typed from 00a51cf0
/// `NiBSplineColorInterpolator::IsEqual` (Xbox PDB; `thiscall`, one word: the other object): the
/// base `IsEqual` (`00a57e90`), the same color (`NiColorA::operator!=` answering false) and the
/// same handle.
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !e.call(BASE_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    if e.call(
        COLOR_NOT_EQUAL,
        &args![
            this.addr().wrapping_add(COLOR_VALUE),
            other.addr().wrapping_add(COLOR_VALUE)
        ],
    )
    .bool()
    {
        return false;
    }
    e.mem.u32(other.addr().wrapping_add(COLOR_HANDLE))
        == e.mem.u32(this.addr().wrapping_add(COLOR_HANDLE))
}

// Typed from 00a51d30
/// `NiBSplineColorInterpolator::LoadBinary` (Xbox PDB; `thiscall`, one word: the stream): the
/// base `LoadBinary` (`00a58080`), the color (`NiColorA::LoadBinary` on +0x1C), then the handle
/// (4 bytes into +0x2C through the stream reader's function at its +8, `cdecl (reader,
/// this + 0x2c, 4, &4, 1)`, the answer added to the reader's +4).
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(BASE_LOAD_BINARY, &args![this, stream]);
    e.call(
        COLOR_LOAD_BINARY,
        &args![this.addr().wrapping_add(COLOR_VALUE), stream],
    );
    let reader = e.mem.u32(stream.addr().wrapping_add(READER));
    let read_function = e.mem.u32(reader.wrapping_add(READ_FUNCTION));
    let destination = this.addr().wrapping_add(COLOR_HANDLE);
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
/// (+0xA) has reached the capacity (+0x8) the array grows to the step (+0xE) plus the size, then
/// the string is stored at the old size (through a stack slot holding it).
fn push_viewer_string(e: &mut Engine, strings: Ptr, text: u32) {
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

// Typed from 00a51d80
/// `NiBSplineColorInterpolator::GetViewerStrings` (Xbox PDB; `thiscall`, one word: the strings
/// array): the base's strings (`00a58200`), then the class name (the first word of the `NiRTTI`
/// record) and `m_kColorACPHandle`, each appended.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(BASE_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name: u32 = e.global(RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    push_viewer_string(e, strings, text);
    let handle = e.mem.u32(this.addr().wrapping_add(COLOR_HANDLE));
    let text = e
        .call(NI_GET_VIEWER_STRING_UNSIGNED, &args![NAME_HANDLE, handle])
        .u32();
    push_viewer_string(e, strings, text);
}
