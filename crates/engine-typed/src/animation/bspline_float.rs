//! `NiBSplineFloatInterpolator` (an Xbox PDB NiAnimation source unit): the B-spline interpolator
//! of one float value. This module has its channel getters and setter, its equality, its deleting
//! destructor, its `Update`, its clone, its binary load and save and its viewer strings. The
//! degree-3 basis and the curve value `Update` evaluates are in [`super::bspline`]; the
//! `NiBSplineInterpolator` base it builds on is in [`super::bspline_interpolator`].
//!
//! Fields as the code reads them (Xbox PDB): `NiBSplineInterpolator`'s last time (+8), start and
//! end time (+0xC, +0x10), spline data (+0x14) and basis data (+0x18); this class's float value
//! (+0x1C) and control-point handle (+0x20), in a 0x24-byte object.
//!
//! **Floats.** The animation family runs on main and on the AI threads; `Update`'s arithmetic is
//! the exe's x87 code at the running thread's precision, through `engine_core::x87`, and every
//! float the code copies through the x87 stack is quieted as an `FLD`/`FSTP` does
//! ([`engine_core::x87::x87_quiet_bits`]).

use super::bspline_interpolator::NiBSplineInterpolator;
use super::{bspline, bspline_interpolator, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_div, x87_load32, x87_m32, x87_quiet_bits, x87_store32, x87_sub};
use engine_core::{args, typed_call, Engine};

/// The class's virtual table (`010997f4`) and the object's size.
const VTABLE: u32 = 0x0109_97f4;
const SIZE: u32 = 0x24;
/// `NiBSplineInterpolator` fields (Xbox PDB): last time, start and end time, spline data and
/// basis data.
const LAST_TIME: u32 = 0x08;
const START_TIME: u32 = 0x0c;
const END_TIME: u32 = 0x10;
const SPLINE_DATA: u32 = 0x14;
const BASIS_DATA: u32 = 0x18;
/// This class's fields: the float value and the control-point handle.
const FLOAT_VALUE: u32 = 0x1c;
const FLOAT_HANDLE: u32 = 0x20;
/// The handle that means "no control points".
const INVALID_HANDLE: u32 = 0xffff;
/// The class's `NiRTTI` record (`011f3ffc`; its first word is the class name) and the labels
/// `"m_fFloatValue"` (`0109703c`) and `"m_kFloatCPHandle"` (`010998f4`).
const RTTI: u32 = 0x011f_3ffc;
const NAME_FLOAT_VALUE: u32 = 0x0109_703c;
const NAME_HANDLE: u32 = 0x0109_98f4;
/// The stream's input object (`NiStream` +0x24C) and output object (+0x250), their byte counts
/// (+4), read function (input +8) and write function (output +0xC).
const STREAM_INPUT: u32 = 0x24c;
const STREAM_OUTPUT: u32 = 0x250;
const STREAM_POSITION: u32 = 0x4;
const STREAM_READ: u32 = 0x8;
const STREAM_WRITE: u32 = 0xc;
/// `NiGetViewerString` (`00a7d330`), its float (`00a7d550`) and unsigned (`00a7d510`)
/// overloads; the viewer-string array's grow (`0096ad30`) and store (`0096ae90`).
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
const NI_GET_VIEWER_STRING_UNSIGNED: u32 = 0x00a7_d510;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;

/// The low 16 bits of a word (a channel, compared as the exe compares it).
fn low16(value: u32) -> u16 {
    let bytes = value.to_le_bytes();
    u16::from_le_bytes([bytes[0], bytes[1]])
}

// Typed from 00a50a20
/// `NiBSplineFloatInterpolator::GetDimension` (Xbox PDB, matched by the engine map; `thiscall`,
/// one word: the channel, compared as 16 bits): 1 for channel 0, 0 for any other.
pub fn get_dimension(_e: &mut Engine, _this: Ptr, channel: u32) -> u32 {
    u32::from(low16(channel) == 0)
}

// Typed from 00a50a60
/// `NiBSplineFloatInterpolator::GetControlHandle` (Xbox PDB, matched by the engine map;
/// `thiscall`, one word: the channel, compared as 16 bits): the handle for channel 0, 0xFFFF for
/// any other.
pub fn get_control_handle(e: &mut Engine, this: Ptr, channel: u32) -> u32 {
    if low16(channel) != 0 {
        return INVALID_HANDLE;
    }
    e.mem.u32(this.addr().wrapping_add(FLOAT_HANDLE))
}

// Typed from 00a50a80
/// `NiBSplineFloatInterpolator::SetControlHandle` (Xbox PDB, matched by the engine map;
/// `thiscall (this; handle, channel)`): stores the whole handle word for channel 0 (16-bit
/// compare), nothing for another.
pub fn set_control_handle(e: &mut Engine, this: Ptr, handle: u32, channel: u32) {
    if low16(channel) == 0 {
        e.mem
            .set_u32(this.addr().wrapping_add(FLOAT_HANDLE), handle);
    }
}

// Typed from 00a50b30
/// `NiBSplineFloatInterpolator::IsEqual` (Xbox PDB, matched by the engine map; `thiscall`, one
/// word: the other object): the base `IsEqual` (`00a57e90`), the same value (`FUCOMPP`; a NaN is
/// unequal) and the same handle.
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(
        FAMILY,
        0x00a5_7e90,
        bspline_interpolator::is_equal(e, this.cast(), other.cast())
    ) {
        return false;
    }
    let value = x87_load32(e.mem.u32(this.addr().wrapping_add(FLOAT_VALUE)));
    let other_value = x87_load32(e.mem.u32(other.addr().wrapping_add(FLOAT_VALUE)));
    if other_value != value {
        return false;
    }
    e.mem.u32(other.addr().wrapping_add(FLOAT_HANDLE))
        == e.mem.u32(this.addr().wrapping_add(FLOAT_HANDLE))
}

// Typed from 00a50b80
/// `NiBSplineFloatInterpolator::_scalar_deleting_destructor_` (Xbox PDB): runs the destructor
/// body at `00a57f80`, then the sized delete (`00aa1460`, `(this, size)`) of 0x24 bytes when bit 0
/// of `flags` is set. Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x00a5_7f80,
        bspline_interpolator::destructor(e, this.cast())
    );
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), SIZE)
        );
    }
    this
}

// Typed from 00a50ba0
/// `NiBSplineFloatInterpolator::Update` (Xbox PDB, matched by the engine map; `thiscall (this;
/// time, target, &value)`, `RET 0xC`; the target is not read): at the last time (`FUCOMP` equal)
/// the value is copied out (through the FPU). Otherwise, unless the handle is 0xFFFF, the spline
/// data's degree-3 value (`00a52550`, dimension 1) at the normalized time
/// `(time - start) / (end - start)` (x87, stored as a `float`) is written straight into the
/// value; then the value is copied out and the time (through the FPU) becomes the last time.
/// Always true.
pub fn update(e: &mut Engine, this: Ptr, time: f32, _target: u32, value: Ptr) -> bool {
    let object = this.addr();
    let last = x87_load32(e.mem.u32(object.wrapping_add(LAST_TIME)));
    let now = x87_load32(time.to_bits());
    if now == last {
        let current = x87_quiet_bits(e.mem.u32(object.wrapping_add(FLOAT_VALUE)));
        e.mem.set_u32(value.addr(), current);
        return true;
    }
    let handle = e.mem.u32(object.wrapping_add(FLOAT_HANDLE));
    if handle != INVALID_HANDLE {
        let start = e.mem.u32(object.wrapping_add(START_TIME));
        let from_start = x87_sub(now, x87_m32(start));
        let basis = e.mem.u32(object.wrapping_add(BASIS_DATA));
        let span = x87_sub(
            x87_load32(e.mem.u32(object.wrapping_add(END_TIME))),
            x87_m32(start),
        );
        let normalized = x87_quiet_bits(x87_store32(x87_div(from_start, span)));
        let data = e.mem.u32(object.wrapping_add(SPLINE_DATA));
        typed_call!(
            FAMILY,
            0x00a5_2550,
            bspline::value_degree3(
                e,
                Ptr::new(data),
                f32::from_bits(normalized),
                Ptr::new(object.wrapping_add(FLOAT_VALUE)),
                1u32,
                Ptr::new(basis),
                handle
            )
        );
    }
    let current = x87_quiet_bits(e.mem.u32(object.wrapping_add(FLOAT_VALUE)));
    e.mem.set_u32(value.addr(), current);
    e.mem.set_u32(
        object.wrapping_add(LAST_TIME),
        x87_quiet_bits(time.to_bits()),
    );
    true
}

// Typed from 00a50c20
/// `NiBSplineFloatInterpolator::CreateClone` (Xbox PDB, matched by the engine map; `thiscall`,
/// one word: the cloning process): a 0x24-byte block built by the base constructor with no data
/// (`00a57f20`), the vtable and the handle 0xFFFF (null when the allocation fails), the base
/// `CopyMembers` (`00a57fd0`) into it, then the value (through the FPU) and the handle copied
/// (into address 0 when the allocation failed, as the exe does). Answers the new object.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: u32) -> Ptr {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, SIZE)
    );
    if object != 0 {
        typed_call!(
            FAMILY,
            0x00a5_7f20,
            bspline_interpolator::constructor(
                e,
                Ptr::<NiBSplineInterpolator>::new(object),
                0u32,
                0u32
            )
        );
        e.mem.set_u32(object, VTABLE);
        e.mem
            .set_u32(object.wrapping_add(FLOAT_HANDLE), INVALID_HANDLE);
    }
    typed_call!(
        FAMILY,
        0x00a5_7fd0,
        bspline_interpolator::copy_members(
            e,
            this.cast(),
            Ptr::<NiBSplineInterpolator>::new(object),
            Ptr::new(cloning)
        )
    );
    let value = x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(FLOAT_VALUE)));
    e.mem.set_u32(object.wrapping_add(FLOAT_VALUE), value);
    let handle = e.mem.u32(this.addr().wrapping_add(FLOAT_HANDLE));
    e.mem.set_u32(object.wrapping_add(FLOAT_HANDLE), handle);
    Ptr::new(object)
}

/// One 4-byte write from `source` through the stream's output object (`stream + 0x250`): its
/// function at +0xC, `cdecl (output, source, 4, &4, 1)`, the answer added to the output's +4.
fn write_through_stream(e: &mut Engine, stream: u32, source: u32) {
    let output = e.mem.u32(stream.wrapping_add(STREAM_OUTPUT));
    let write = e.mem.u32(output.wrapping_add(STREAM_WRITE));
    let written = e.with_stack(4, |e, component| {
        e.mem.set_u32(component.addr(), 4);
        e.call(write, &args![output, source, 4u32, component, 1u32])
            .u32()
    });
    let position = e
        .mem
        .u32(output.wrapping_add(STREAM_POSITION))
        .wrapping_add(written);
    e.mem
        .set_u32(output.wrapping_add(STREAM_POSITION), position);
}

// Typed from 00a50c70
/// `NiBSplineFloatInterpolator::SaveBinary` (Xbox PDB, matched by the engine map; `thiscall`,
/// one word: the stream): the base `SaveBinary` (`00a58160`), then two 4-byte writes, from +0x1C
/// (the value) and +0x20 (the control-point handle).
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00a5_8160,
        bspline_interpolator::save_binary(e, this.cast(), stream)
    );
    write_through_stream(e, stream.addr(), this.addr().wrapping_add(FLOAT_VALUE));
    write_through_stream(e, stream.addr(), this.addr().wrapping_add(FLOAT_HANDLE));
}

/// One 4-byte read into `destination` through the stream's input object (`stream + 0x24C`): its
/// function at +8, `cdecl (input, destination, 4, &4, 1)` (the component size 4 in the caller's
/// argument slot), the answer added to the input's +4.
fn read_through_stream(e: &mut Engine, stream: u32, destination: u32) {
    let input = e.mem.u32(stream.wrapping_add(STREAM_INPUT));
    let read = e.mem.u32(input.wrapping_add(STREAM_READ));
    let answer = e.with_stack(4, |e, component| {
        e.mem.set_u32(component.addr(), 4);
        e.call(read, &args![input, destination, 4u32, component, 1u32])
            .u32()
    });
    let position = e
        .mem
        .u32(input.wrapping_add(STREAM_POSITION))
        .wrapping_add(answer);
    e.mem.set_u32(input.wrapping_add(STREAM_POSITION), position);
}

// Typed from 00a50cd0
/// `NiBSplineFloatInterpolator::LoadBinary` (Xbox PDB): the base class's `LoadBinary`
/// (`00a58080`), then two 4-byte reads, into +0x1C (the value) and +0x20 (the control-point
/// handle).
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00a5_8080,
        bspline_interpolator::load_binary(e, this.cast(), stream)
    );
    read_through_stream(e, stream.addr(), this.addr().wrapping_add(FLOAT_VALUE));
    read_through_stream(e, stream.addr(), this.addr().wrapping_add(FLOAT_HANDLE));
}

/// Appends `text` to a viewer-string array as the exe's inlined `Add` does: when the 16-bit size
/// (+0xA) has reached the capacity (+0x8) the array grows to the step (+0xE) plus the size, then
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

// Typed from 00a50d30
/// `NiBSplineFloatInterpolator::GetViewerStrings` (Xbox PDB, matched by the engine map;
/// `thiscall`, one word: the strings array): the base's strings (`00a58200`), then the class name
/// (the first word of the `NiRTTI` record), `m_fFloatValue` (through the FPU) and
/// `m_kFloatCPHandle`, each appended.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        FAMILY,
        0x00a5_8200,
        bspline_interpolator::get_viewer_strings(e, this.cast(), strings)
    );
    let class_name: u32 = e.global(RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    push_viewer_string(e, strings, text);
    let value = x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(FLOAT_VALUE)));
    let text = e
        .call(NI_GET_VIEWER_STRING_FLOAT, &args![NAME_FLOAT_VALUE, value])
        .u32();
    push_viewer_string(e, strings, text);
    let handle = e.mem.u32(this.addr().wrapping_add(FLOAT_HANDLE));
    let text = e
        .call(NI_GET_VIEWER_STRING_UNSIGNED, &args![NAME_HANDLE, handle])
        .u32();
    push_viewer_string(e, strings, text);
}
