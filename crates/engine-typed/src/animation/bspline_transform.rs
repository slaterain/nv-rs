//! `NiBSplineTransformInterpolator`: the B-spline transform interpolator that evaluates its
//! translation, rotation and scale curves at a time and keeps the result as a `NiQuatTransform`.
//! This module has its constructor and deleting destructor, its member copy, its binary load and
//! save, its viewer strings, the channel getters and setters, its channel-posed test, its factory
//! and clone, its equality and its `Update`. The degree-3 basis and the curve values it evaluates
//! are in [`super::bspline`]; the quaternion constructor and `FastNormalize` its rotation takes are
//! in the animation keys family (`crate::anim_keys::quaternion`).
//!
//! The animation runs on the AI threads as well as main, so the float maths is the exe's x87 code
//! at the running thread's precision, through `engine_core::x87` (each operation rounded as the
//! control word rounds it, each stored float rounded to a float). The objects stay in guest memory
//! (stage 1), each function registered at its exe address.

use super::{accum_blend, bspline, FAMILY};
use crate::anim_keys::{self, quaternion};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_div, x87_load32, x87_m32, x87_quiet_bits, x87_store32, x87_sub};
use engine_core::{args, typed_call, Engine};

/// The `NiBSplineTransformInterpolator` fields (Xbox PDB, 0x48 bytes): the last update time
/// +0x08, the start and end time +0x0C and +0x10, the spline data +0x14, the basis data +0x18,
/// the transform value +0x1C (translation, rotation `w x y z` at +0x28, scale +0x38) and the
/// three control point handles +0x3C, +0x40 and +0x44.
const LAST_TIME: u32 = 0x08;
const START_TIME: u32 = 0x0c;
const END_TIME: u32 = 0x10;
const SPLINE_DATA: u32 = 0x14;
const BASIS_DATA: u32 = 0x18;
const TRANSFORM: u32 = 0x1c;
const ROTATION: u32 = 0x28;
const ROTATION_X: u32 = 0x2c;
const SCALE: u32 = 0x38;
const TRANSLATE_HANDLE: u32 = 0x3c;
const ROTATE_HANDLE: u32 = 0x40;
const SCALE_HANDLE: u32 = 0x44;
/// The class's size (the clone and factory allocations).
const SIZE: u32 = 0x48;
/// A handle that names no control points.
const INVALID_HANDLE: u32 = 0xffff;
/// The `double` `-FLT_MAX` (`010241b0`) a transform part holds while unset.
const INVALID_PART: u32 = 0x0102_41b0;
/// The class's vtable (`0109957c`).
const VTABLE: u32 = 0x0109_957c;
/// The words the constructor copies into the transform value: the invalid translation
/// (`011a8400`, three words), the invalid rotation (`011f3704`, four words) and the float for
/// the invalid scale (`01096b8c`, moved through the x87).
const INVALID_TRANSLATE: u32 = 0x011a_8400;
const INVALID_ROTATE: u32 = 0x011f_3704;
const INVALID_SCALE: u32 = 0x0109_6b8c;
/// `NiBSplineTransformInterpolator`'s destructor body (`00a57f80`).
const DESTRUCTOR_BODY: u32 = 0x00a5_7f80;
/// `NiBSplineInterpolator`'s constructor (`00a57f20`, `thiscall`: data, basis data), member copy
/// (`00a57fd0`) and `LoadBinary` (`00a58080`), and its `IsEqual` (`00a57e90`), `SaveBinary`
/// (`00a58160`) and `GetViewerStrings` (`00a58200`).
const B_SPLINE_INTERPOLATOR_CONSTRUCTOR: u32 = 0x00a5_7f20;
const B_SPLINE_INTERPOLATOR_COPY_MEMBERS: u32 = 0x00a5_7fd0;
const B_SPLINE_INTERPOLATOR_LOAD_BINARY: u32 = 0x00a5_8080;
const B_SPLINE_INTERPOLATOR_IS_EQUAL: u32 = 0x00a5_7e90;
const B_SPLINE_INTERPOLATOR_SAVE_BINARY: u32 = 0x00a5_8160;
const B_SPLINE_INTERPOLATOR_GET_VIEWER_STRINGS: u32 = 0x00a5_8200;
/// `NiQuatTransform`'s `LoadBinary` (`00a38bb0`), equality (`00a391c0`), `SaveBinary`
/// (`00a38b60`) and `GetViewerStrings` (`00a38cb0`), `thiscall` on the transform.
const QUAT_TRANSFORM_LOAD_BINARY: u32 = 0x00a3_8bb0;
const QUAT_TRANSFORM_SAVE_BINARY: u32 = 0x00a3_8b60;
const QUAT_TRANSFORM_GET_VIEWER_STRINGS: u32 = 0x00a3_8cb0;
/// Virtual slot +0xE0 (`GetControlPointCount`, Xbox PDB): the control point count of a channel.
const SLOT_GET_CONTROL_POINT_COUNT: u32 = 0xe0;
/// The stream's input object (`NiStream` +0x24C) and output object (+0x250), and their byte
/// counts (input +4, output +4), read function (input +8) and write function (output +0xC).
const STREAM_INPUT: u32 = 0x24c;
const STREAM_OUTPUT: u32 = 0x250;
const BINARY_STREAM_POSITION: u32 = 0x4;
const BINARY_STREAM_READ: u32 = 0x8;
const BINARY_STREAM_WRITE: u32 = 0xc;
/// `NiGetViewerString` (`00a7d330`), `NiGetViewerString_ov8` (`00a7d510`) and the
/// viewer-string array's grow (`0096ad30`) and store (`0096ae90`).
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_VALUE: u32 = 0x00a7_d510;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
/// The class's `NiRTTI` record (`011f3fe4`, its first word the name pointer) and the labels
/// `"m_kTransCPHandle"` (`010996bc`), `"m_kRotCPHandle"` (`010996ac`) and `"m_kScaleCPHandle"`
/// (`01099698`).
const RTTI: u32 = 0x011f_3fe4;
const LABEL_TRANSLATE_HANDLE: u32 = 0x0109_96bc;
const LABEL_ROTATE_HANDLE: u32 = 0x0109_96ac;
const LABEL_SCALE_HANDLE: u32 = 0x0109_9698;

// Typed from 00a4fde0
/// `NiBSplineTransformInterpolator::GetDimension` (Xbox PDB; `this` not read): 3 for channel 0
/// (translation), 4 for 1 (rotation), 1 for 2 (scale), 0 otherwise.
pub fn get_dimension(_e: &mut Engine, _this: Ptr, channel: u16) -> u32 {
    match channel {
        0 => 3,
        1 => 4,
        2 => 1,
        _ => 0,
    }
}

// Typed from 00a4fe20
/// `NiBSplineTransformInterpolator::GetDegree` (Xbox PDB; `this` not read): 3 for channels 0 to
/// 2, 0 otherwise.
pub fn get_degree(_e: &mut Engine, _this: Ptr, channel: u16) -> u32 {
    match channel {
        0..=2 => 3,
        _ => 0,
    }
}

// Typed from 00a4fe50
/// `NiBSplineTransformInterpolator::GetControlHandle` (Xbox PDB): the translation, rotation or
/// scale handle for channel 0, 1 or 2, 0xFFFF otherwise.
pub fn get_control_handle(e: &mut Engine, this: Ptr, channel: u16) -> u32 {
    let offset = match channel {
        0 => TRANSLATE_HANDLE,
        1 => ROTATE_HANDLE,
        2 => SCALE_HANDLE,
        _ => return INVALID_HANDLE,
    };
    e.mem.u32(this.addr().wrapping_add(offset))
}

// Typed from 00a4fe80
/// `NiBSplineTransformInterpolator::SetControlHandle` (Xbox PDB; `RET 8`: handle, channel):
/// stores the handle for channel 0, 1 or 2; nothing for another channel.
pub fn set_control_handle(e: &mut Engine, this: Ptr, handle: u32, channel: u16) {
    let offset = match channel {
        0 => TRANSLATE_HANDLE,
        1 => ROTATE_HANDLE,
        2 => SCALE_HANDLE,
        _ => return,
    };
    e.mem.set_u32(this.addr().wrapping_add(offset), handle);
}

// Typed from 00a4fec0
/// `NiBSplineTransformInterpolator::CopyMembers` (unnamed in the engine map; `thiscall` on the
/// source, `RET 8`: clone, cloning process): the `NiBSplineInterpolator` copy, then the eight
/// words of the transform value and the three handles copied as they are.
pub fn copy_members(e: &mut Engine, this: Ptr, clone: Ptr, cloning: Ptr) {
    e.call(
        B_SPLINE_INTERPOLATOR_COPY_MEMBERS,
        &args![this, clone, cloning],
    );
    for offset in (TRANSFORM..SIZE).step_by(4) {
        let word = e.mem.u32(this.addr().wrapping_add(offset));
        e.mem.set_u32(clone.addr().wrapping_add(offset), word);
    }
}

// Typed from 00a4fff0
/// `NiBSplineTransformInterpolator`'s constructor (unnamed in the engine map; `thiscall`,
/// `RET 0x14`: data, translation handle, rotation handle, scale handle, basis data): the
/// `NiBSplineInterpolator` constructor (data and basis data), the class's vtable, the transform
/// value set to the invalid translation, rotation and scale (the scale moved through the x87),
/// then the three handles. Answers `this`.
pub fn constructor(
    e: &mut Engine,
    this: Ptr,
    data: u32,
    translate_handle: u32,
    rotate_handle: u32,
    scale_handle: u32,
    basis_data: u32,
) -> Ptr {
    e.call(
        B_SPLINE_INTERPOLATOR_CONSTRUCTOR,
        &args![this, data, basis_data],
    );
    let object = this.addr();
    e.mem.set_u32(object, VTABLE);
    for index in 0..3 {
        let word = e.global::<u32>(INVALID_TRANSLATE + 4 * index);
        e.mem
            .set_u32(object.wrapping_add(TRANSFORM + 4 * index), word);
    }
    for index in 0..4 {
        let word = e.global::<u32>(INVALID_ROTATE + 4 * index);
        e.mem
            .set_u32(object.wrapping_add(ROTATION + 4 * index), word);
    }
    let scale = x87_quiet_bits(e.global::<u32>(INVALID_SCALE));
    e.mem.set_u32(object.wrapping_add(SCALE), scale);
    e.mem
        .set_u32(object.wrapping_add(TRANSLATE_HANDLE), translate_handle);
    e.mem
        .set_u32(object.wrapping_add(ROTATE_HANDLE), rotate_handle);
    e.mem
        .set_u32(object.wrapping_add(SCALE_HANDLE), scale_handle);
    this
}

// Typed from 00a50070
/// `NiBSplineTransformInterpolator::_scalar_deleting_destructor_` (Xbox PDB; `thiscall`,
/// `RET 4`): the destructor body at `00a57f80`, then the sized delete of 0x48 bytes when bit 0
/// of `flags` is set. Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(DESTRUCTOR_BODY, &args![this]);
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), SIZE)
        );
    }
    this
}

// Typed from 00a50090
/// `NiBSplineTransformInterpolator::GetChannelPosed` (Xbox PDB): for channels 0, 1 and 2, true
/// when the channel has no control points (`GetControlPointCount`, slot +0xE0, given the whole
/// channel word) and its part of the transform value (translation x, rotation x, scale) is not
/// the invalid `-FLT_MAX` (a NaN counts as set); false otherwise.
pub fn get_channel_posed(e: &mut Engine, this: Ptr, channel: u32) -> bool {
    let part = match (channel & 0xffff) as u16 {
        0 => TRANSFORM,
        1 => ROTATION_X,
        2 => SCALE,
        _ => return false,
    };
    let object = this.addr();
    if e.vcall(object, SLOT_GET_CONTROL_POINT_COUNT, &args![channel])
        .u32()
        != 0
    {
        return false;
    }
    let invalid = f64::from_bits(e.mem.u64(INVALID_PART));
    x87_load32(e.mem.u32(object.wrapping_add(part))) != invalid
}

/// The constructor the clone and factory run: no data, invalid handles, no basis data.
fn construct_empty(e: &mut Engine, block: u32) -> u32 {
    e.call(
        0x00a4_fff0,
        &args![
            Ptr::<()>::new(block),
            0u32,
            INVALID_HANDLE,
            INVALID_HANDLE,
            INVALID_HANDLE,
            0u32
        ],
    )
    .u32()
}

// Typed from 00a50110
/// `NiBSplineTransformInterpolator::CreateClone` (Xbox PDB; `RET 4`: cloning process): a
/// 0x48-byte interpolator from the constructor (no data, handles 0xFFFF; 0 when the allocation
/// fails), the `NiBSplineInterpolator` copy into it, then the transform value (eight words) and
/// the three handles copied (also through a null clone).
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, SIZE)
    );
    let clone = if block == 0 {
        0
    } else {
        construct_empty(e, block)
    };
    e.call(
        B_SPLINE_INTERPOLATOR_COPY_MEMBERS,
        &args![this, clone, cloning],
    );
    let source = this.addr();
    for offset in (TRANSFORM..TRANSLATE_HANDLE).step_by(4) {
        let word = e.mem.u32(source.wrapping_add(offset));
        e.mem.set_u32(clone.wrapping_add(offset), word);
    }
    for offset in [TRANSLATE_HANDLE, ROTATE_HANDLE, SCALE_HANDLE] {
        let word = e.mem.u32(source.wrapping_add(offset));
        e.mem.set_u32(clone.wrapping_add(offset), word);
    }
    Ptr::new(clone)
}

// Typed from 00a50180
/// `NiBSplineTransformInterpolator::CreateObject` (no Ghidra function; the loader's factory by
/// its body): allocates 0x48 bytes and runs the constructor on them (no data, handles 0xFFFF,
/// no basis data). Answers the object, or 0.
pub fn create_object(e: &mut Engine) -> Ptr {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, SIZE)
    );
    if block == 0 {
        return Ptr::new(0);
    }
    Ptr::new(construct_empty(e, block))
}

// Typed from 00a501b0
/// `NiBSplineTransformInterpolator::IsEqual` (Xbox PDB): `NiBSplineInterpolator::IsEqual`,
/// equal transform values (`NiQuatTransform`'s equality) and the same three handles.
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !e
        .call(B_SPLINE_INTERPOLATOR_IS_EQUAL, &args![this, other])
        .bool()
    {
        return false;
    }
    let object = this.addr();
    let other = other.addr();
    if !typed_call!(
        FAMILY,
        0x00a3_91c0,
        accum_blend::quat_transform_equal(
            e,
            Ptr::new(object.wrapping_add(TRANSFORM)),
            Ptr::new(other.wrapping_add(TRANSFORM))
        )
    ) {
        return false;
    }
    [TRANSLATE_HANDLE, ROTATE_HANDLE, SCALE_HANDLE]
        .iter()
        .all(|offset| {
            e.mem.u32(other.wrapping_add(*offset)) == e.mem.u32(object.wrapping_add(*offset))
        })
}

/// The transform value's eight words copied to `out` (`REP MOVSD`).
fn copy_transform(e: &mut Engine, this: u32, out: u32) {
    for index in 0..8 {
        let word = e.mem.u32(this.wrapping_add(TRANSFORM + 4 * index));
        e.mem.set_u32(out.wrapping_add(4 * index), word);
    }
}

/// The transform value's three validity tests, in the exe's order: the scale, the rotation's x
/// and the translation's x each compared with the invalid `-FLT_MAX` (`FUCOM`/`FUCOMPP`: a NaN
/// counts as set); true when one is set.
fn transform_is_set(e: &Engine, this: u32) -> bool {
    let invalid = f64::from_bits(e.mem.u64(INVALID_PART));
    for part in [SCALE, ROTATION_X, TRANSFORM] {
        if x87_load32(e.mem.u32(this.wrapping_add(part))) != invalid {
            return true;
        }
    }
    false
}

// Typed from 00a50200
/// `NiBSplineTransformInterpolator::Update` (Xbox PDB, the transform `Update`; `RET 0xC`: time,
/// target, address of the value; the target is not read). At the time of the last update
/// (`FUCOMP`: a NaN is never equal) the transform value is copied out. Otherwise the normalized
/// time `(time - start) / (end - start)` (stored as a float) evaluates each channel whose handle
/// is not 0xFFFF through `NiBSplineData::GetValueDegree3` (dimension 3, 4, 1): the translation
/// (three floats), the rotation (four floats made a quaternion and normalized) and the scale;
/// the transform value is then copied out. Either way the answer is whether one part of the
/// value is set (scale, rotation x, translation x against `-FLT_MAX`); only the evaluating path
/// stores `time` as the last time, and only then.
pub fn update(e: &mut Engine, this: Ptr, time: f32, _target: u32, value: Ptr) -> bool {
    let object = this.addr();
    let time_bits = x87_quiet_bits(time.to_bits());
    let last_time = x87_load32(e.mem.u32(object.wrapping_add(LAST_TIME)));
    if x87_load32(time_bits) == last_time {
        copy_transform(e, object, value.addr());
        return transform_is_set(e, object);
    }
    let start = e.mem.u32(object.wrapping_add(START_TIME));
    let offset = x87_sub(x87_load32(time_bits), x87_m32(start));
    let end = x87_load32(e.mem.u32(object.wrapping_add(END_TIME)));
    let span = x87_sub(end, x87_m32(start));
    let normalized = x87_store32(x87_div(offset, span));
    // The frame: the quaternion +0 (16 bytes), the evaluated floats +0x10.
    e.with_stack(0x20, |e, frame| {
        let quaternion = frame.addr();
        let output = quaternion + 0x10;
        let data = e.mem.u32(object.wrapping_add(SPLINE_DATA));
        let handle = e.mem.u32(object.wrapping_add(TRANSLATE_HANDLE));
        if handle != INVALID_HANDLE {
            let basis = e.mem.u32(object.wrapping_add(BASIS_DATA));
            typed_call!(
                FAMILY,
                0x00a5_2550,
                bspline::value_degree3(
                    e,
                    Ptr::new(data),
                    f32::from_bits(normalized),
                    Ptr::new(output),
                    3,
                    Ptr::new(basis),
                    handle
                )
            );
            for index in 0..3 {
                let word = x87_quiet_bits(e.mem.u32(output + 4 * index));
                e.mem.set_u32(quaternion + 4 * index, word);
                e.mem
                    .set_u32(object.wrapping_add(TRANSFORM + 4 * index), word);
            }
        }
        let handle = e.mem.u32(object.wrapping_add(ROTATE_HANDLE));
        if handle != INVALID_HANDLE {
            let basis = e.mem.u32(object.wrapping_add(BASIS_DATA));
            let data = e.mem.u32(object.wrapping_add(SPLINE_DATA));
            typed_call!(
                FAMILY,
                0x00a5_2550,
                bspline::value_degree3(
                    e,
                    Ptr::new(data),
                    f32::from_bits(normalized),
                    Ptr::new(output),
                    4,
                    Ptr::new(basis),
                    handle
                )
            );
            let [w, x, y, z] =
                [0u32, 4, 8, 12].map(|offset| x87_quiet_bits(e.mem.u32(output + offset)));
            typed_call!(
                anim_keys::FAMILY,
                0x00a6_db50,
                quaternion::from_floats(
                    e,
                    Ptr::new(quaternion),
                    f32::from_bits(w),
                    f32::from_bits(x),
                    f32::from_bits(y),
                    f32::from_bits(z)
                )
            );
            typed_call!(
                anim_keys::FAMILY,
                0x00a4_ff00,
                quaternion::fast_normalize(e, Ptr::new(quaternion))
            );
            for index in 0..4 {
                let word = e.mem.u32(quaternion + 4 * index);
                e.mem
                    .set_u32(object.wrapping_add(ROTATION + 4 * index), word);
            }
        }
        let handle = e.mem.u32(object.wrapping_add(SCALE_HANDLE));
        if handle != INVALID_HANDLE {
            let basis = e.mem.u32(object.wrapping_add(BASIS_DATA));
            let data = e.mem.u32(object.wrapping_add(SPLINE_DATA));
            typed_call!(
                FAMILY,
                0x00a5_2550,
                bspline::value_degree3(
                    e,
                    Ptr::new(data),
                    f32::from_bits(normalized),
                    Ptr::new(output),
                    1,
                    Ptr::new(basis),
                    handle
                )
            );
            let scale = x87_quiet_bits(e.mem.u32(output));
            e.mem.set_u32(object.wrapping_add(SCALE), scale);
        }
    });
    copy_transform(e, object, value.addr());
    if !transform_is_set(e, object) {
        return false;
    }
    e.mem.set_u32(object.wrapping_add(LAST_TIME), time_bits);
    true
}

// Typed from 00a503e0
/// `NiBSplineTransformInterpolator::SaveBinary` (Xbox PDB): `NiBSplineInterpolator::SaveBinary`,
/// `NiQuatTransform::SaveBinary` of the transform value, then the three handles (4 bytes each
/// through the output stream's write function, the component size in the argument's own stack
/// word, the answer added to the stream's position).
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(B_SPLINE_INTERPOLATOR_SAVE_BINARY, &args![this, stream]);
    let object = this.addr();
    e.call(
        QUAT_TRANSFORM_SAVE_BINARY,
        &args![object.wrapping_add(TRANSFORM), stream],
    );
    e.with_stack(4, |e, component_size| {
        for offset in [TRANSLATE_HANDLE, ROTATE_HANDLE, SCALE_HANDLE] {
            let output = e.mem.u32(stream.addr().wrapping_add(STREAM_OUTPUT));
            let write = e.mem.u32(output.wrapping_add(BINARY_STREAM_WRITE));
            e.mem.set_u32(component_size.addr(), 4);
            let bytes = e
                .call(
                    write,
                    &args![
                        output,
                        object.wrapping_add(offset),
                        4u32,
                        component_size,
                        1u32
                    ],
                )
                .u32();
            let position = e.mem.u32(output.wrapping_add(BINARY_STREAM_POSITION));
            e.mem.set_u32(
                output.wrapping_add(BINARY_STREAM_POSITION),
                position.wrapping_add(bytes),
            );
        }
    });
}

/// One 4-byte read into `destination` through the stream's input object (read function at +8,
/// `cdecl` `(input, destination, 4, &4, 1)`); the answer added to the input's word at +4.
fn read_word(e: &mut Engine, stream: Ptr, destination: u32) {
    let input = e.mem.u32(stream.addr().wrapping_add(STREAM_INPUT));
    let read = e.mem.u32(input.wrapping_add(BINARY_STREAM_READ));
    let answer = e.with_stack(4, |e, size| {
        e.mem.set_u32(size.addr(), 4);
        e.call(read, &args![input, destination, 4u32, size, 1u32])
            .u32()
    });
    let total = e
        .mem
        .u32(input.wrapping_add(BINARY_STREAM_POSITION))
        .wrapping_add(answer);
    e.mem
        .set_u32(input.wrapping_add(BINARY_STREAM_POSITION), total);
}

// Typed from 00a50470
/// `NiBSplineTransformInterpolator::LoadBinary` (Xbox PDB; `thiscall`, `RET 4`: stream):
/// `NiBSplineInterpolator::LoadBinary`, the transform value (`NiQuatTransform::LoadBinary`), then
/// the three handles (one 4-byte read each).
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(B_SPLINE_INTERPOLATOR_LOAD_BINARY, &args![this, stream]);
    e.call(
        QUAT_TRANSFORM_LOAD_BINARY,
        &args![this.addr().wrapping_add(TRANSFORM), stream],
    );
    read_word(e, stream, this.addr().wrapping_add(TRANSLATE_HANDLE));
    read_word(e, stream, this.addr().wrapping_add(ROTATE_HANDLE));
    read_word(e, stream, this.addr().wrapping_add(SCALE_HANDLE));
}

/// Appends `text` to the viewer-string array at `strings` (grown by its step when full), through
/// a stack word holding it.
fn add_viewer_string(e: &mut Engine, strings: u32, text: u32) {
    let size = u32::from(e.mem.u16(strings.wrapping_add(0xa)));
    if size >= u32::from(e.mem.u16(strings.wrapping_add(8))) {
        let step = u32::from(e.mem.u16(strings.wrapping_add(0xe)));
        e.call(STRINGS_GROW, &args![strings, step + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![strings, size, slot]);
    });
}

// Typed from 00a50500
/// `NiBSplineTransformInterpolator::GetViewerStrings` (Xbox PDB):
/// `NiBSplineInterpolator::GetViewerStrings`, the class name (the `NiRTTI` record's first word
/// through `NiGetViewerString`), the transform value's strings, then the three handles
/// (`NiGetViewerString_ov8` with `"m_kTransCPHandle"`, `"m_kRotCPHandle"`,
/// `"m_kScaleCPHandle"`).
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let object = this.addr();
    let strings = strings.addr();
    e.call(
        B_SPLINE_INTERPOLATOR_GET_VIEWER_STRINGS,
        &args![this, strings],
    );
    let name = e.mem.u32(RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![name]).u32();
    add_viewer_string(e, strings, text);
    e.call(
        QUAT_TRANSFORM_GET_VIEWER_STRINGS,
        &args![object.wrapping_add(TRANSFORM), strings],
    );
    for (label, offset) in [
        (LABEL_TRANSLATE_HANDLE, TRANSLATE_HANDLE),
        (LABEL_ROTATE_HANDLE, ROTATE_HANDLE),
        (LABEL_SCALE_HANDLE, SCALE_HANDLE),
    ] {
        let handle = e.mem.u32(object.wrapping_add(offset));
        let text = e
            .call(NI_GET_VIEWER_STRING_VALUE, &args![label, handle])
            .u32();
        add_viewer_string(e, strings, text);
    }
}
