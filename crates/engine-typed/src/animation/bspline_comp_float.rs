//! `NiBSplineCompFloatInterpolator`: the compact B-spline interpolator of one float (the Xbox
//! PDB's NiAnimation source unit). This module has its deleting destructor, its equality, its
//! `Update` (the curve's value at a time into the caller's word), the class factory, the clone,
//! the binary load and save and the viewer strings. The degree-3 curve value `Update` evaluates is
//! [`super::bspline::compacted_value_degree3`]. The objects stay in guest memory (stage 1), each
//! function registered at its exe address.
//!
//! `Update`'s float maths is the exe's x87 code at the running thread's precision, through
//! `engine_core::x87` (the animation runs on the AI threads as well as main), each stored float
//! rounded to a float. The rest moves words and calls.
//!
//! Fields as the code reads them (Xbox PDB): `NiBSplineInterpolator`'s last time (+8), start time
//! (+0xc), end time (+0x10), spline data (+0x14) and basis data (+0x18); the float value (+0x1c),
//! the control-point handle (+0x20) and the class's `m_afCompScalars` offset (+0x24) and half
//! range (+0x28).

use engine_core::ptr::Ptr;
use engine_core::x87::{x87_div, x87_load32, x87_m32, x87_quiet_bits, x87_store32, x87_sub};
use engine_core::{args, Engine};

/// The class's vtable (`01099b2c`), the size the deleting destructor frees, and the float its two
/// scalars start as (`01099b24`, read through the x87).
const VTABLE: u32 = 0x0109_9b2c;
const OBJECT_SIZE: u32 = 0x2c;
const DEFAULT_SCALAR: u32 = 0x0109_9b24;
/// The class's `NiRTTI` record (`011f401c`: its first word is the name pointer).
const RTTI: u32 = 0x011f_401c;
/// `NiBSplineInterpolator`'s destructor body (`00a57f80`).
const DESTRUCTOR_BODY: u32 = 0x00a5_7f80;
/// `NiBSplineFloatInterpolator`'s constructor (`00a509f0`, `thiscall`: data, handle, basis data),
/// member copy (`00a50aa0`, `thiscall`: clone, cloning process), `LoadBinary` (`00a50cd0`),
/// `IsEqual` (`00a50b30`), `SaveBinary` (`00a50c70`) and `GetViewerStrings` (`00a50d30`).
const FLOAT_INTERPOLATOR_CONSTRUCTOR: u32 = 0x00a5_09f0;
const FLOAT_INTERPOLATOR_COPY_MEMBERS: u32 = 0x00a5_0aa0;
const FLOAT_INTERPOLATOR_LOAD_BINARY: u32 = 0x00a5_0cd0;
const FLOAT_INTERPOLATOR_IS_EQUAL: u32 = 0x00a5_0b30;
const FLOAT_INTERPOLATOR_SAVE_BINARY: u32 = 0x00a5_0c70;
const FLOAT_INTERPOLATOR_GET_VIEWER_STRINGS: u32 = 0x00a5_0d30;
/// `NiBSplineData::GetCompactedValueDegree3` (`00a526b0`, `thiscall (data; time, &value,
/// dimension, basis data, handle, offset, half range)`, `RET 0x1c`).
const GET_COMPACTED_VALUE_DEGREE3: u32 = 0x00a5_26b0;
/// `NiGetViewerString` (`00a7d330`, `cdecl (text)`); the viewer-string array's grow
/// (`0096ad30`, `thiscall (array; new capacity)`) and store (`0096ae90`, `thiscall (array;
/// index, &string)`).
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
/// The interpolator's fields.
const LAST_TIME: u32 = 0x8;
const START_TIME: u32 = 0xc;
const END_TIME: u32 = 0x10;
const SPLINE_DATA: u32 = 0x14;
const BASIS_DATA: u32 = 0x18;
const FLOAT_VALUE: u32 = 0x1c;
const FLOAT_HANDLE: u32 = 0x20;
const COMP_OFFSET: u32 = 0x24;
const COMP_HALF_RANGE: u32 = 0x28;
/// The handle that means "no control points".
const INVALID_HANDLE: u32 = 0xffff;
/// `NiStream`'s reader (+0x24c: its read function at +8, the byte count at +4) and writer
/// (+0x250: its write function at +0xc, the byte count at +4).
const READER: u32 = 0x24c;
const WRITER: u32 = 0x250;
const READ_FUNCTION: u32 = 8;
const WRITE_FUNCTION: u32 = 0xc;
const STREAM_COUNT: u32 = 4;

/// A new `NiBSplineCompFloatInterpolator` from the allocator: the float interpolator constructor
/// with no data, handle 0xFFFF and no basis data, the class's vtable, and both scalars the
/// default (one float loaded through the x87 and stored twice). 0 when the allocation fails.
fn new_comp_float(e: &mut Engine) -> u32 {
    let object = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, OBJECT_SIZE)
    );
    if object == 0 {
        return 0;
    }
    e.call(
        FLOAT_INTERPOLATOR_CONSTRUCTOR,
        &args![object, 0u32, INVALID_HANDLE, 0u32],
    );
    let default = x87_quiet_bits(e.global::<u32>(DEFAULT_SCALAR));
    e.mem.set_u32(object, VTABLE);
    e.mem.set_u32(object.wrapping_add(COMP_OFFSET), default);
    e.mem.set_u32(object.wrapping_add(COMP_HALF_RANGE), default);
    object
}

// Typed from 00a506f0
/// `NiBSplineCompFloatInterpolator::_scalar_deleting_destructor_` (Xbox PDB; `thiscall`, `RET 4`):
/// the `NiBSplineInterpolator` destructor body (`00a57f80`), then the sized delete of 0x2c bytes
/// (`00aa1460`) when bit 0 of `flags` is set. Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(DESTRUCTOR_BODY, &args![this]);
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), OBJECT_SIZE)
        );
    }
    this
}

// Typed from 00a514e0
/// `NiBSplineCompFloatInterpolator::IsEqual` (Xbox PDB; `thiscall`, one word: the other object):
/// the float interpolator's `IsEqual` (`00a50b30`), then both scalars at +0x24 and +0x28 equal
/// (loaded through the x87: a NaN is unequal).
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !e
        .call(FLOAT_INTERPOLATOR_IS_EQUAL, &args![this, other])
        .bool()
    {
        return false;
    }
    for index in 0..2 {
        let at = COMP_OFFSET + 4 * index;
        let ours = x87_load32(e.mem.u32(this.addr().wrapping_add(at)));
        let theirs = x87_load32(e.mem.u32(other.addr().wrapping_add(at)));
        if theirs != ours {
            return false;
        }
    }
    true
}

// Typed from 00a51530
/// `NiBSplineCompFloatInterpolator::Update` (Xbox PDB; `thiscall(this, time, target, &value)`,
/// `RET 0xc`; the target is not read): at the last update's time (compared through the x87) the
/// float value is copied out (through the x87). Otherwise, unless the handle is 0xFFFF, the spline
/// data's compacted degree-3 value (`00a526b0`) of dimension 1 with the two scalars is evaluated
/// at the normalized time `(time - start) / (end - start)` (each x87 step under the running
/// thread's control word, the result stored as a float) straight into the value; then the value
/// is copied out and the time becomes the last time. Always true.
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
        let half_range = x87_quiet_bits(e.mem.u32(object.wrapping_add(COMP_HALF_RANGE)));
        let basis = e.mem.u32(object.wrapping_add(BASIS_DATA));
        let offset = x87_quiet_bits(e.mem.u32(object.wrapping_add(COMP_OFFSET)));
        let start = e.mem.u32(object.wrapping_add(START_TIME));
        let from_start = x87_sub(now, x87_m32(start));
        let span = x87_sub(
            x87_load32(e.mem.u32(object.wrapping_add(END_TIME))),
            x87_m32(start),
        );
        let normalized = x87_quiet_bits(x87_store32(x87_div(from_start, span)));
        let data = e.mem.u32(object.wrapping_add(SPLINE_DATA));
        e.call(
            GET_COMPACTED_VALUE_DEGREE3,
            &args![
                data,
                normalized,
                object.wrapping_add(FLOAT_VALUE),
                1u32,
                basis,
                handle,
                offset,
                half_range
            ],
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

// Typed from 00a515c0
/// `NiBSplineCompFloatInterpolator::CreateClone` (Xbox PDB; `RET 4`: cloning process): a new
/// object as the factory builds it (0 when the allocation fails), the float interpolator's
/// members copied into it (`00a50aa0`), then both scalars copied through the x87 (written even
/// to a null clone, as the exe does). Answers the clone.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let object = new_comp_float(e);
    e.call(
        FLOAT_INTERPOLATOR_COPY_MEMBERS,
        &args![this, object, cloning],
    );
    let offset = x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(COMP_OFFSET)));
    e.mem.set_u32(object.wrapping_add(COMP_OFFSET), offset);
    let half_range = x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(COMP_HALF_RANGE)));
    e.mem
        .set_u32(object.wrapping_add(COMP_HALF_RANGE), half_range);
    Ptr::new(object)
}

// Typed from 00a51620
/// The class factory (no Ghidra function; the engine map has no name): [`new_comp_float`], a new
/// interpolator with no data, handle 0xFFFF and both scalars the default. Null when the allocation
/// fails.
pub fn create_object(e: &mut Engine) -> Ptr {
    Ptr::new(new_comp_float(e))
}

// Typed from 00a51660
/// `NiBSplineCompFloatInterpolator::LoadBinary` (Xbox PDB; `thiscall`, `RET 4`: stream): the float
/// interpolator's `LoadBinary` (`00a50cd0`), then both scalars read in one call to the reader's
/// function at its +8 (`cdecl (reader, this + 0x24, 8, &4, 1)`, the count in a stack word); the
/// answer is added to the reader's word at +4.
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(FLOAT_INTERPOLATOR_LOAD_BINARY, &args![this, stream]);
    let reader = e.mem.u32(stream.addr().wrapping_add(READER));
    let read_function = e.mem.u32(reader.wrapping_add(READ_FUNCTION));
    let destination = this.addr().wrapping_add(COMP_OFFSET);
    let read = e.with_stack(4, |e, count| {
        e.mem.set_u32(count.addr(), 4);
        e.call(
            read_function,
            &args![reader, destination, 8u32, count, 1u32],
        )
        .u32()
    });
    let total = e
        .mem
        .u32(reader.wrapping_add(STREAM_COUNT))
        .wrapping_add(read);
    e.mem.set_u32(reader.wrapping_add(STREAM_COUNT), total);
}

// Typed from 00a516a0
/// `NiBSplineCompFloatInterpolator::SaveBinary` (Xbox PDB; `thiscall`, one word: the stream): the
/// float interpolator's `SaveBinary` (`00a50c70`), then both scalars written in one call to the
/// writer's function at its +0xc (`cdecl (writer, this + 0x24, 8, &4, 1)`, the count in a stack
/// word); the answer is added to the writer's word at +4.
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(FLOAT_INTERPOLATOR_SAVE_BINARY, &args![this, stream]);
    let writer = e.mem.u32(stream.addr().wrapping_add(WRITER));
    let write_function = e.mem.u32(writer.wrapping_add(WRITE_FUNCTION));
    let source = this.addr().wrapping_add(COMP_OFFSET);
    let written = e.with_stack(4, |e, count| {
        e.mem.set_u32(count.addr(), 4);
        e.call(write_function, &args![writer, source, 8u32, count, 1u32])
            .u32()
    });
    let total = e
        .mem
        .u32(writer.wrapping_add(STREAM_COUNT))
        .wrapping_add(written);
    e.mem.set_u32(writer.wrapping_add(STREAM_COUNT), total);
}

// Typed from 00a516e0
/// `NiBSplineCompFloatInterpolator::GetViewerStrings` (Xbox PDB; `thiscall`, one word: the strings
/// array): the float interpolator's strings (`00a50d30`), then the class name (the first word of
/// the `NiRTTI` record) appended: when the 16-bit size (+0xa) has reached the capacity (+8) the
/// array grows to the step (+0xe) plus the size first, then the string is stored at the old size
/// (through one stack word).
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(FLOAT_INTERPOLATOR_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.global::<u32>(RTTI);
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
