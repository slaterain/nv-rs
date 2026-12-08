//! `NiBSplineCompTransformInterpolator`: the compact B-spline transform interpolator, whose
//! `Update` ([`super::bspline::comp_transform_update`]) evaluates its translation, rotation and
//! scale curves at a time. This module has its equality, its deleting destructor, the factory and
//! clone, the binary load and save and the viewer strings. The transform interpolator's
//! constructor and member copy it runs are [`super::bspline_transform`]'s, and the destructor body
//! [`super::bspline_interpolator`]'s.
//!
//! Fields as the code reads them (Xbox PDB): the six compact scalars (`m_afCompScalars`, +0x48),
//! and the class's size (0x60). The objects stay in guest memory (stage 1), each function
//! registered at its exe address.
//!
//! **Floats.** The animation runs on the AI threads as well as main, so every float copied
//! through the x87 stack is quieted as the exe's `FLD`/`FSTP` does
//! ([`engine_core::x87::x87_quiet_bits`]), and a float compared as the x87 loads it
//! ([`engine_core::x87::x87_load32`]). Nothing here does float arithmetic.

use super::{bspline_interpolator, bspline_transform, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_quiet_bits};
use engine_core::{args, typed_call, Engine};

/// The class's vtable (`0109991c`) and size (the factory's allocation and the deleting
/// destructor's sized delete).
const VTABLE: u32 = 0x0109_991c;
const OBJECT_SIZE: u32 = 0x60;
/// The class's `NiRTTI` record (`011f4004`: its first word is the name pointer).
const RTTI: u32 = 0x011f_4004;
/// The float the six compact scalars start as (`01099908`, loaded once and stored six times).
const SCALAR_DEFAULT: u32 = 0x0109_9908;
/// `m_afCompScalars` (Xbox PDB): six floats from +0x48.
const COMP_SCALARS: u32 = 0x48;
/// The control point handle that means "no curve".
const NO_CURVE: u32 = 0xffff;
/// `NiGetViewerString` (`00a7d330`); the viewer-string array's grow (`0096ad30`) and store
/// (`0096ae90`).
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
/// `NiStream`'s reader (+0x24c: its read function at +8, the byte count at +4) and writer
/// (+0x250: its write function at +0xc, the byte count at +4).
const READER: u32 = 0x24c;
const WRITER: u32 = 0x250;
const READ_FUNCTION: u32 = 8;
const WRITE_FUNCTION: u32 = 0xc;
const STREAM_COUNT: u32 = 4;

/// The constructor the factory and the clone run: the transform interpolator's constructor with
/// no data, no curves and no basis data, the class's vtable and the six compact scalars from the
/// float at `01099908` (one `FLD`, six `FST`s).
fn construct_in_place(e: &mut Engine, object: u32) {
    typed_call!(
        FAMILY,
        0x00a4_fff0,
        bspline_transform::constructor(
            e,
            Ptr::new(object),
            0u32,
            NO_CURVE,
            NO_CURVE,
            NO_CURVE,
            0u32
        )
    );
    let scalar = x87_quiet_bits(e.global::<u32>(SCALAR_DEFAULT));
    e.mem.set_u32(object, VTABLE);
    for offset in (COMP_SCALARS..OBJECT_SIZE).step_by(4) {
        e.mem.set_u32(object.wrapping_add(offset), scalar);
    }
}

/// Appends `text` to the viewer-string array at `strings`: grown by its step when full, then
/// stored at the old size through a stack word holding it.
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

// Typed from 00a50e00
/// `NiBSplineCompTransformInterpolator::IsEqual` (Xbox PDB, matched by the engine map; `thiscall`,
/// one word: the other object): the transform interpolator's `IsEqual` (`00a501b0`) and all six
/// compact scalars equal (`FUCOMPP`, in order; a NaN is unequal).
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(
        FAMILY,
        0x00a5_01b0,
        bspline_transform::is_equal(e, this, other)
    ) {
        return false;
    }
    for index in 0..6 {
        let at = COMP_SCALARS + 4 * index;
        let ours = x87_load32(e.mem.u32(this.addr().wrapping_add(at)));
        let theirs = x87_load32(e.mem.u32(other.addr().wrapping_add(at)));
        if theirs != ours {
            return false;
        }
    }
    true
}

// Typed from 00a50e50
/// `NiBSplineCompTransformInterpolator::_scalar_deleting_destructor_` (Xbox PDB): runs the
/// `NiBSplineInterpolator` destructor body at `00a57f80`, then the sized delete (`00aa1460`,
/// `(this, size)`) of 0x60 bytes when bit 0 of `flags` is set. Answers `this`.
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

// Typed from 00a50e70
/// `NiBSplineCompTransformInterpolator::CreateClone` (Xbox PDB; `thiscall`, `RET 4`: cloning
/// process): a new object (null when the allocation fails), the transform interpolator's member
/// copy (`00a4fec0`, from `this`), then the six compact scalars (`+0x48`..`+0x5c`, x87 copies).
/// Answers the clone.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, OBJECT_SIZE)
    );
    if block != 0 {
        construct_in_place(e, block);
    }
    typed_call!(
        FAMILY,
        0x00a4_fec0,
        bspline_transform::copy_members(e, this, Ptr::new(block), cloning)
    );
    for offset in (COMP_SCALARS..OBJECT_SIZE).step_by(4) {
        let scalar = x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(offset)));
        e.mem.set_u32(block.wrapping_add(offset), scalar);
    }
    Ptr::new(block)
}

// Typed from 00a50f00
/// The class's create function (no Ghidra function; the bytes at `00a50f00` are a plain `RET`):
/// allocates 0x60 bytes and, when that succeeds, constructs a
/// `NiBSplineCompTransformInterpolator` in them ([`construct_in_place`]). Answers the object, null
/// when the allocation failed.
pub fn create_object(e: &mut Engine) -> Ptr {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, OBJECT_SIZE)
    );
    if block == 0 {
        return Ptr::new(0);
    }
    construct_in_place(e, block);
    Ptr::new(block)
}

// Typed from 00a51140
/// `NiBSplineCompTransformInterpolator::LoadBinary` (Xbox PDB; `thiscall`, `RET 4`: stream): the
/// transform interpolator's `LoadBinary` (`00a50470`), then the six compact scalars in one read of
/// 0x18 bytes (component size 4) through the stream reader (+0x24c, its function at +8), the
/// answer added to the reader's +4.
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00a5_0470,
        bspline_transform::load_binary(e, this, stream)
    );
    let input = e.mem.u32(stream.addr().wrapping_add(READER));
    let read = e.mem.u32(input.wrapping_add(READ_FUNCTION));
    let destination = this.addr().wrapping_add(COMP_SCALARS);
    let answer = e.with_stack(4, |e, size| {
        e.mem.set_u32(size.addr(), 4);
        e.call(read, &args![input, destination, 0x18u32, size, 1u32])
            .u32()
    });
    let total = e
        .mem
        .u32(input.wrapping_add(STREAM_COUNT))
        .wrapping_add(answer);
    e.mem.set_u32(input.wrapping_add(STREAM_COUNT), total);
}

// Typed from 00a51180
/// `NiBSplineCompTransformInterpolator::SaveBinary` (Xbox PDB, matched by the engine map;
/// `thiscall`, one word: the stream): the transform interpolator's `SaveBinary` (`00a503e0`),
/// then the six compact scalars in one write of 0x18 bytes (component size 4) through the stream
/// writer (+0x250, its function at +0xc), the answer added to the writer's +4.
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00a5_03e0,
        bspline_transform::save_binary(e, this, stream)
    );
    let output = e.mem.u32(stream.addr().wrapping_add(WRITER));
    let write = e.mem.u32(output.wrapping_add(WRITE_FUNCTION));
    let source = this.addr().wrapping_add(COMP_SCALARS);
    let answer = e.with_stack(4, |e, size| {
        e.mem.set_u32(size.addr(), 4);
        e.call(write, &args![output, source, 0x18u32, size, 1u32])
            .u32()
    });
    let total = e
        .mem
        .u32(output.wrapping_add(STREAM_COUNT))
        .wrapping_add(answer);
    e.mem.set_u32(output.wrapping_add(STREAM_COUNT), total);
}

// Typed from 00a511c0
/// `NiBSplineCompTransformInterpolator::GetViewerStrings` (Xbox PDB, matched by the engine map;
/// `thiscall`, one word: the strings array): the transform interpolator's strings (`00a50500`),
/// then the class name (the first word of the `NiRTTI` record) appended.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        FAMILY,
        0x00a5_0500,
        bspline_transform::get_viewer_strings(e, this, strings)
    );
    let class_name = e.global::<u32>(RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    push_viewer_string(e, strings.addr(), text);
}
