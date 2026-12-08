//! `NiBSplineCompColorInterpolator`: the color interpolator over a compact B-spline curve (the Xbox
//! PDB's NiAnimation source unit). This module has the registration, the equality, the deleting
//! destructor, `Update` (the curve's value at a time into the color), the factory and the clone, the
//! binary load and save, and the viewer strings. The objects stay in guest memory (stage 1), each
//! function registered at its exe address. `Update`'s float maths is native at the running thread's
//! precision ([`Real`]), since the animation runs on the AI threads as well as main; the curve is
//! evaluated through [`super::bspline::compacted_value_degree3`].
//!
//! Fields as the code reads them (Xbox PDB): `NiBSplineInterpolator`'s last time (+8), start time
//! (+0xc), end time (+0x10), spline data (+0x14) and basis data (+0x18); this class's color value
//! (+0x1c, four floats), control-point handle (+0x2c), compacted offset (+0x34) and half range
//! (+0x38).

use super::bspline;
use super::bspline_color;
use super::bspline_interpolator;
use super::FAMILY;
use crate::native::{float_precision, Real};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_quiet_bits};
use engine_core::{args, typed_call, Engine};

/// The class's `NiRTTI` record (`011f4024`: its first word is the name pointer), its vtable (RTTI
/// `.?AVNiBSplineCompColorInterpolator@@`), its size and the float both scalars start as
/// (`01099c2c`).
const RTTI: u32 = 0x011f_4024;
const VTABLE: u32 = 0x0109_9c34;
const OBJECT_SIZE: u32 = 0x3c;
const DEFAULT_SCALAR: u32 = 0x0109_9c2c;
/// `NiGetViewerString` (`00a7d330`); the viewer-string array's grow (`0096ad30`) and store
/// (`0096ae90`).
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
/// The interpolator's fields.
const LAST_TIME: u32 = 0x8;
const START_TIME: u32 = 0xc;
const END_TIME: u32 = 0x10;
const SPLINE_DATA: u32 = 0x14;
const BASIS_DATA: u32 = 0x18;
const COLOR_VALUE: u32 = 0x1c;
const COLOR_HANDLE: u32 = 0x2c;
const COMP_OFFSET: u32 = 0x34;
const COMP_HALF_RANGE: u32 = 0x38;
/// The handle that means "no control points".
const INVALID_HANDLE: u32 = 0xffff;
/// `NiStream`'s reader (+0x24c: its read function at +8, the byte count at +4) and writer
/// (+0x250: its write function at +0xc, the byte count at +4).
const READER: u32 = 0x24c;
const WRITER: u32 = 0x250;
const READ_FUNCTION: u32 = 8;
const WRITE_FUNCTION: u32 = 0xc;
const STREAM_COUNT: u32 = 4;

/// Builds a new `NiBSplineCompColorInterpolator` in a block from `operator new`: the color
/// interpolator constructor with no data, the handle 0xFFFF and no basis data
/// ([`bspline_color::construct`]), the class's vtable, both scalars the default (one `FLD`
/// stored twice). Null when the allocation fails.
fn new_comp_color(e: &mut Engine) -> u32 {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, OBJECT_SIZE)
    );
    if object == 0 {
        return 0;
    }
    typed_call!(
        FAMILY,
        0x00a5_1ab0,
        bspline_color::construct(e, Ptr::new(object), 0, INVALID_HANDLE, 0)
    );
    let default = x87_quiet_bits(e.global::<u32>(DEFAULT_SCALAR));
    e.mem.set_u32(object, VTABLE);
    e.mem.set_u32(object.wrapping_add(COMP_OFFSET), default);
    e.mem.set_u32(object.wrapping_add(COMP_HALF_RANGE), default);
    object
}

/// One transfer of the two scalars through the stream's reader (+0x24C, function at +8) or writer
/// (+0x250, function at +0xC): `cdecl (file, this + 0x34, 8, &4, 1)`, the answer added to the
/// file's +4.
fn transfer_scalars(
    e: &mut Engine,
    this: Ptr,
    stream: Ptr,
    file_offset: u32,
    function_offset: u32,
) {
    let file = e.mem.u32(stream.addr().wrapping_add(file_offset));
    let function = e.mem.u32(file.wrapping_add(function_offset));
    let scalars = this.addr().wrapping_add(COMP_OFFSET);
    let moved = e.with_stack(4, |e, size| {
        e.mem.set_u32(size.addr(), 4);
        e.call(function, &args![file, scalars, 8u32, size, 1u32])
            .u32()
    });
    let position = e
        .mem
        .u32(file.wrapping_add(STREAM_COUNT))
        .wrapping_add(moved);
    e.mem.set_u32(file.wrapping_add(STREAM_COUNT), position);
}

/// `(time - start) / (end - start)` at precision `R`, stored as a float.
fn normalized<R: Real>(e: &Engine, this: u32, time: f32) -> u32 {
    let start = R::load(e.mem.u32(this.wrapping_add(START_TIME)));
    let end = R::load(e.mem.u32(this.wrapping_add(END_TIME)));
    ((R::load(time.to_bits()) - start) / (end - start)).store()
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

// Typed from 00a51210
/// `NiBSplineCompColorInterpolator::RegisterStreamables` (Xbox PDB, matched by the engine map;
/// `thiscall`, one word: the stream): the color interpolator's `RegisterStreamables`
/// (`00a50b10`).
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    typed_call!(
        FAMILY,
        0x00a5_0b10,
        bspline_color::register_streamables(e, this, stream)
    )
}

// Typed from 00a51730
/// `NiBSplineCompColorInterpolator::IsEqual` (Xbox PDB, matched by the engine map; `thiscall`,
/// one word: the other object): the color interpolator's `IsEqual` (`00a51cf0`) and both scalars
/// equal (`FUCOMPP`; a NaN is unequal).
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(FAMILY, 0x00a5_1cf0, bspline_color::is_equal(e, this, other)) {
        return false;
    }
    for i in 0..2 {
        let ours = x87_load32(e.mem.u32(this.addr().wrapping_add(COMP_OFFSET + 4 * i)));
        let theirs = x87_load32(e.mem.u32(other.addr().wrapping_add(COMP_OFFSET + 4 * i)));
        if theirs != ours {
            return false;
        }
    }
    true
}

// Typed from 00a51780
/// `NiBSplineCompColorInterpolator::_scalar_deleting_destructor_` (Xbox PDB): runs the destructor
/// body at `00a57f80`, then the sized delete (`00aa1460`, `(this, size)`) of 0x3c bytes when bit 0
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
            crate::crt::ni_file::free_sized(e, this.addr(), OBJECT_SIZE)
        );
    }
    this
}

// Typed from 00a517a0
/// `NiBSplineCompColorInterpolator::Update` (Xbox PDB, matched by the engine map;
/// `thiscall (this; time, target, &color)`, `RET 0xC`; the target is not read): at the last time
/// (`FUCOMP` equal) the color is copied out. Otherwise, unless the handle is 0xFFFF, the color
/// becomes the spline data's compacted degree-3 value (`00a526b0`, dimension 4, the two scalars,
/// into a stack buffer) at the normalized time `(time - start) / (end - start)` (native at the
/// running thread's precision, stored as a float), its four floats copied in through the x87;
/// then the color is copied out and the time (through the x87) becomes the last time. Always
/// true.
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
        let half_range = f32::from_bits(x87_quiet_bits(
            e.mem.u32(object.wrapping_add(COMP_HALF_RANGE)),
        ));
        let offset = f32::from_bits(x87_quiet_bits(e.mem.u32(object.wrapping_add(COMP_OFFSET))));
        let basis = e.mem.u32(object.wrapping_add(BASIS_DATA));
        let normalized = if float_precision() {
            normalized::<f32>(e, object, time)
        } else {
            normalized::<f64>(e, object, time)
        };
        let data = Ptr::new(e.mem.u32(object.wrapping_add(SPLINE_DATA)));
        e.with_stack(0x10, |e, result| {
            typed_call!(
                FAMILY,
                0x00a5_26b0,
                bspline::compacted_value_degree3(
                    e,
                    data,
                    f32::from_bits(normalized),
                    result,
                    4,
                    Ptr::new(basis),
                    handle,
                    offset,
                    half_range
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

// Typed from 00a51890
/// `NiBSplineCompColorInterpolator::CreateClone` (Xbox PDB, matched by the engine map;
/// `thiscall`, one word: the cloning process): a new object as the factory builds it, the color
/// interpolator's members copied into it (`00a51a60`), then both scalars (through the FPU); into
/// address 0 when the allocation failed, as the exe does. Answers the new object.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: u32) -> Ptr {
    let object = new_comp_color(e);
    typed_call!(
        FAMILY,
        0x00a5_1a60,
        bspline_color::copy_members(e, this, Ptr::new(object), cloning)
    );
    let offset = x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(COMP_OFFSET)));
    e.mem.set_u32(object.wrapping_add(COMP_OFFSET), offset);
    let half_range = x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(COMP_HALF_RANGE)));
    e.mem
        .set_u32(object.wrapping_add(COMP_HALF_RANGE), half_range);
    Ptr::new(object)
}

// Typed from 00a518f0
/// The class's `CreateObject` (`cdecl`, no words; registered for
/// `"NiBSplineCompColorInterpolator"` by `00a2d8a0`): a new compact color interpolator (no data,
/// handle 0xFFFF, both scalars the default), null when the allocation fails.
pub fn create_object(e: &mut Engine) -> Ptr {
    Ptr::new(new_comp_color(e))
}

// Typed from 00a51930
/// `NiBSplineCompColorInterpolator::LoadBinary` (Xbox PDB, matched by the engine map; `thiscall`,
/// one word: the stream): the color interpolator's `LoadBinary` (`00a51d30`), then the two scalars
/// read in one call to the stream reader's function at its +8 (`cdecl (reader, this + 0x34, 8,
/// &4, 1)`), the answer added to the reader's +4.
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00a5_1d30,
        bspline_color::load_binary(e, this, stream)
    );
    transfer_scalars(e, this, stream, READER, READ_FUNCTION);
}

// Typed from 00a51970
/// `NiBSplineCompColorInterpolator::SaveBinary` (Xbox PDB, matched by the engine map; `thiscall`,
/// one word: the stream): the color interpolator's `SaveBinary` (`00a51ca0`), then the two scalars
/// written in one call to the stream writer's function at its +0xC (`cdecl (writer, this + 0x34,
/// 8, &4, 1)`), the answer added to the writer's +4.
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00a5_1ca0,
        bspline_color::save_binary(e, this, stream)
    );
    transfer_scalars(e, this, stream, WRITER, WRITE_FUNCTION);
}

// Typed from 00a519b0
/// `NiBSplineCompColorInterpolator::GetViewerStrings` (Xbox PDB, matched by the engine map;
/// `thiscall`, one word: the strings array): the color interpolator's strings (`00a51d80`), then
/// the class name (the first word of the `NiRTTI` record) appended.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        FAMILY,
        0x00a5_1d80,
        bspline_color::get_viewer_strings(e, this, strings)
    );
    let class_name: u32 = e.global(RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    push_viewer_string(e, strings, text);
}
