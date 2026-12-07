//! `NiBSplineCompPoint3Interpolator`: the compact B-spline interpolator of a point (three
//! floats) over the Xbox PDB's NiAnimation source unit. This module has its equality, its
//! `Update` (the three curve values at a time), the class factory, the clone, the binary load and
//! save and the viewer strings. The degree-3 curve values `Update` evaluates are
//! [`super::bspline::compacted_value_degree3`]'s. The objects stay in guest memory (stage 1),
//! each function registered at its exe address.
//!
//! **Floats.** The animation runs on the AI threads as well as main, so `Update`'s normalized
//! time is the exe's x87 code at the running thread's precision
//! ([`engine_core::x87`]), each stored float rounded to a float, and every float the exe moves
//! through the x87 stack is quieted as its `FLD`/`FSTP` does
//! ([`engine_core::x87::x87_quiet_bits`]).
//!
//! Fields as the code reads them (Xbox PDB, PC offsets): the point3 interpolator's last time
//! (+8), start time (+0xc), end time (+0x10), spline data (+0x14), basis data (+0x18), point3
//! value (+0x1c) and control-point handle (+0x28); this class's `m_afCompScalars`: offset
//! (+0x2c) and half range (+0x30).

use super::{bspline, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_div, x87_load32, x87_m32, x87_quiet_bits, x87_store32, x87_sub};
use engine_core::{args, typed_call, Engine};

/// The class's vtable (`01099a24`), the size the factory allocates, and the float its two
/// scalars start as (`01099a1c`, read through the x87).
const VTABLE: u32 = 0x0109_9a24;
const OBJECT_SIZE: u32 = 0x34;
const DEFAULT_SCALAR: u32 = 0x0109_9a1c;
/// The allocator (`00aa13e0`, `cdecl (size)`).
const ALLOCATE: u32 = 0x00aa_13e0;
/// `NiBSplinePoint3Interpolator`'s constructor (`00a506c0`), member copy (`00a50680`),
/// `LoadBinary` (`00a50910`), `IsEqual` (`00a508d0`), `SaveBinary` (`00a50880`) and
/// `GetViewerStrings` (`00a50960`).
const POINT3_INTERPOLATOR_CONSTRUCTOR: u32 = 0x00a5_06c0;
const POINT3_INTERPOLATOR_COPY_MEMBERS: u32 = 0x00a5_0680;
const POINT3_INTERPOLATOR_LOAD_BINARY: u32 = 0x00a5_0910;
const POINT3_INTERPOLATOR_IS_EQUAL: u32 = 0x00a5_08d0;
const POINT3_INTERPOLATOR_SAVE_BINARY: u32 = 0x00a5_0880;
const POINT3_INTERPOLATOR_GET_VIEWER_STRINGS: u32 = 0x00a5_0960;
/// The class's `NiRTTI` record (`011f4014`: its first word is the name pointer),
/// `NiGetViewerString` (`00a7d330`) and the viewer-string array's grow (`0096ad30`) and store
/// (`0096ae90`).
const RTTI: u32 = 0x011f_4014;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
/// The interpolator's fields.
const LAST_TIME: u32 = 8;
const START_TIME: u32 = 0xc;
const END_TIME: u32 = 0x10;
const SPLINE_DATA: u32 = 0x14;
const BASIS_DATA: u32 = 0x18;
const POINT3_VALUE: u32 = 0x1c;
const POINT3_HANDLE: u32 = 0x28;
const COMP_OFFSET: u32 = 0x2c;
const COMP_HALF_RANGE: u32 = 0x30;
/// The handle that means "no control points".
const INVALID_HANDLE: u32 = 0xffff;
/// `NiStream`'s reader (+0x24c: its read function at +8, the byte count at +4) and writer
/// (+0x250: its write function at +0xc, the byte count at +4).
const READER: u32 = 0x24c;
const WRITER: u32 = 0x250;
const READ_FUNCTION: u32 = 8;
const WRITE_FUNCTION: u32 = 0xc;
const STREAM_COUNT: u32 = 4;

/// A new `NiBSplineCompPoint3Interpolator` from the allocator: the point3 interpolator
/// constructor with no data, handle 0xFFFF and no basis data, the class's vtable, and both
/// scalars the default (one float loaded through the x87 and stored twice). 0 when the
/// allocation fails.
fn new_comp_point3(e: &mut Engine) -> u32 {
    let object = e.call(ALLOCATE, &args![OBJECT_SIZE]).u32();
    if object == 0 {
        return 0;
    }
    e.call(
        POINT3_INTERPOLATOR_CONSTRUCTOR,
        &args![object, 0u32, INVALID_HANDLE, 0u32],
    );
    let default = x87_quiet_bits(e.global::<u32>(DEFAULT_SCALAR));
    e.mem.set_u32(object, VTABLE);
    e.mem.set_u32(object.wrapping_add(COMP_OFFSET), default);
    e.mem.set_u32(object.wrapping_add(COMP_HALF_RANGE), default);
    object
}

// Typed from 00a51230
/// `NiBSplineCompPoint3Interpolator::IsEqual` (Xbox PDB, matched by the engine map; `thiscall`,
/// one word: the other object): the point3 interpolator's `IsEqual` (`00a508d0`) and both
/// scalars equal (`FUCOMPP`, in order; a NaN is unequal).
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !e
        .call(POINT3_INTERPOLATOR_IS_EQUAL, &args![this, other])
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

/// The point3 value's three words copied to `point` (`REP MOVSD`).
fn copy_out(e: &mut Engine, object: u32, point: u32) {
    for index in 0..3u32 {
        let value = e
            .mem
            .u32(object.wrapping_add(POINT3_VALUE).wrapping_add(4 * index));
        e.mem.set_u32(point.wrapping_add(4 * index), value);
    }
}

/// `(time - start) / (end - start)` through the x87, as a float's bits.
fn normalized(e: &Engine, this: u32, time: f32) -> u32 {
    let start = e.mem.u32(this.wrapping_add(START_TIME));
    let from_start = x87_sub(x87_load32(time.to_bits()), x87_m32(start));
    let span = x87_sub(
        x87_load32(e.mem.u32(this.wrapping_add(END_TIME))),
        x87_m32(start),
    );
    x87_store32(x87_div(from_start, span))
}

// Typed from 00a51280
/// `NiBSplineCompPoint3Interpolator::Update` (Xbox PDB; `thiscall(this, time, target, &point)`,
/// `RET 0xc`; the target is not read): at the last time the current value is copied out.
/// Otherwise, unless the handle is 0xFFFF, the value becomes the spline data's compacted
/// degree-3 value (dimension 3, [`super::bspline::compacted_value_degree3`]) at the normalized
/// time `(time - start) / (end - start)` (a float, at the running thread's precision), its three
/// floats copied in through the x87; then the value is copied out and the last time set. Always
/// true.
pub fn update(e: &mut Engine, this: Ptr, time: f32, _target: Ptr, point: Ptr) -> bool {
    let object = this.addr();
    let point = point.addr();
    if time == f32::from_bits(e.mem.u32(object.wrapping_add(LAST_TIME))) {
        copy_out(e, object, point);
        return true;
    }
    let handle = e.mem.u32(object.wrapping_add(POINT3_HANDLE));
    if handle != INVALID_HANDLE {
        let half_range = x87_quiet_bits(e.mem.u32(object.wrapping_add(COMP_HALF_RANGE)));
        let offset = x87_quiet_bits(e.mem.u32(object.wrapping_add(COMP_OFFSET)));
        let basis = e.mem.u32(object.wrapping_add(BASIS_DATA));
        let time_bits = normalized(e, object, time);
        let data = e.mem.u32(object.wrapping_add(SPLINE_DATA));
        e.with_stack(0xc, |e, result| {
            typed_call!(
                FAMILY,
                0x00a5_26b0,
                bspline::compacted_value_degree3(
                    e,
                    Ptr::new(data),
                    f32::from_bits(time_bits),
                    result,
                    3u32,
                    Ptr::new(basis),
                    handle,
                    f32::from_bits(offset),
                    f32::from_bits(half_range)
                )
            );
            for index in 0..3u32 {
                let value = x87_quiet_bits(e.mem.u32(result.addr().wrapping_add(4 * index)));
                e.mem.set_u32(
                    object.wrapping_add(POINT3_VALUE).wrapping_add(4 * index),
                    value,
                );
            }
        });
    }
    copy_out(e, object, point);
    e.mem.set_u32(
        object.wrapping_add(LAST_TIME),
        x87_quiet_bits(time.to_bits()),
    );
    true
}

// Typed from 00a51360
/// `NiBSplineCompPoint3Interpolator::CreateClone` (Xbox PDB; `RET 4`: cloning process): a new
/// object as the factory builds it (0 when the allocation fails), the point3 interpolator's
/// members copied into it (`00a50680`), then both scalars copied through the x87 (written even to
/// a null clone, as the exe does). Answers the clone.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let object = new_comp_point3(e);
    e.call(
        POINT3_INTERPOLATOR_COPY_MEMBERS,
        &args![this, object, cloning],
    );
    let offset = x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(COMP_OFFSET)));
    e.mem.set_u32(object.wrapping_add(COMP_OFFSET), offset);
    let half_range = x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(COMP_HALF_RANGE)));
    e.mem
        .set_u32(object.wrapping_add(COMP_HALF_RANGE), half_range);
    Ptr::new(object)
}

// Typed from 00a513c0
/// The class factory (no Ghidra function; the engine map has no name): [`new_comp_point3`], a new
/// interpolator with no data, handle 0xFFFF and both scalars the default. Null when the
/// allocation fails.
pub fn create_object(e: &mut Engine) -> Ptr {
    Ptr::new(new_comp_point3(e))
}

// Typed from 00a51400
/// `NiBSplineCompPoint3Interpolator::LoadBinary` (Xbox PDB; `thiscall`, `RET 4`: stream): the
/// point3 interpolator's `LoadBinary` (`00a50910`), then both scalars read in one call to the
/// reader's function at its +8 (`cdecl (reader, this + 0x2c, 8, &4, 1)`, the count in a stack
/// word); the answer is added to the reader's word at +4.
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(POINT3_INTERPOLATOR_LOAD_BINARY, &args![this, stream]);
    let reader = e.mem.u32(stream.addr().wrapping_add(READER));
    let read = e.mem.u32(reader.wrapping_add(READ_FUNCTION));
    let destination = this.addr().wrapping_add(COMP_OFFSET);
    let bytes = e.with_stack(4, |e, component| {
        e.mem.set_u32(component.addr(), 4);
        e.call(read, &args![reader, destination, 8u32, component, 1u32])
            .u32()
    });
    let position = e
        .mem
        .u32(reader.wrapping_add(STREAM_COUNT))
        .wrapping_add(bytes);
    e.mem.set_u32(reader.wrapping_add(STREAM_COUNT), position);
}

// Typed from 00a51440
/// `NiBSplineCompPoint3Interpolator::SaveBinary` (Xbox PDB, matched by the engine map;
/// `thiscall`, one word: the stream): the point3 interpolator's `SaveBinary` (`00a50880`), then
/// both scalars written in one call to the writer's function at its +0xc (`cdecl (writer, this +
/// 0x2c, 8, &4, 1)`, the count in a stack word); the answer is added to the writer's word at +4.
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(POINT3_INTERPOLATOR_SAVE_BINARY, &args![this, stream]);
    let writer = e.mem.u32(stream.addr().wrapping_add(WRITER));
    let write = e.mem.u32(writer.wrapping_add(WRITE_FUNCTION));
    let source = this.addr().wrapping_add(COMP_OFFSET);
    let bytes = e.with_stack(4, |e, component| {
        e.mem.set_u32(component.addr(), 4);
        e.call(write, &args![writer, source, 8u32, component, 1u32])
            .u32()
    });
    let position = e
        .mem
        .u32(writer.wrapping_add(STREAM_COUNT))
        .wrapping_add(bytes);
    e.mem.set_u32(writer.wrapping_add(STREAM_COUNT), position);
}

// Typed from 00a51480
/// `NiBSplineCompPoint3Interpolator::GetViewerStrings` (Xbox PDB; `thiscall`, one word: the
/// strings array): the point3 interpolator's strings (`00a50960`), then the class name (the
/// first word of the `NiRTTI` record) appended: when the 16-bit size (+0xa) has reached the
/// capacity (+8) the array grows to the step (+0xe) plus the size first, then the string is
/// stored at the old size (through one stack word).
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(
        POINT3_INTERPOLATOR_GET_VIEWER_STRINGS,
        &args![this, strings],
    );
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
