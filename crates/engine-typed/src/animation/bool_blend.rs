//! The blend bool interpolator's remaining methods (the Xbox PDB's `NiBlendBoolInterpolator`
//! source unit): its constructor, factory, clone and destructor, its type test and equality, and
//! its binary and viewer-string methods. The update, single store and blend of several are in
//! [`super::bools`].
//!
//! Fields as the code reads them (Xbox PDB): the blend's flags (+0xc), array size (+0xd),
//! interpolator count (+0xe), item array (+0x14), single interpolator (+0x18) and single time
//! (+0x20), then the bool value byte (+0x30); the object is 0x34 bytes. The stream's input is
//! +0x24c (its read function +8, position +4) and its output +0x250 (its write function +0xc,
//! position +4).

use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// The class's vtable, RTTI and size, and the unset bool byte (`0109a914`): the last read where it
/// is.
const VTABLE: u32 = 0x0109_a67c;
const RTTI: u32 = 0x011f_407c;
const OBJECT_SIZE: u32 = 0x34;
const INVALID_BOOL: u32 = 0x0109_a914;
/// The name `"m_bBoolValue"`.
const BOOL_VALUE_NAME: u32 = 0x0109_a1bc;
/// The bool value byte (+0x30).
const BOOL_VALUE: u32 = 0x30;
/// `NiInterpolator::IsBoolValueSupported` (vtable +0xa4).
const SLOT_IS_BOOL_VALUE_SUPPORTED: u32 = 0xa4;
/// `NiBlendInterpolator`'s constructor (`00a370b0`), default constructor (`00a36890`), copy of
/// its members (`00a37510`), `IsEqual` (`00a36fd0`), `LoadBinary` (`00a37980`), `SaveBinary`
/// (`00a37ec0`) and `GetViewerStrings` (`00a38080`), and the bool blend's destructor body
/// (`00a37170`).
const BLEND_CONSTRUCT: u32 = 0x00a3_70b0;
const BLEND_CONSTRUCT_DEFAULT: u32 = 0x00a3_6890;
const BLEND_COPY_MEMBERS: u32 = 0x00a3_7510;
const BLEND_IS_EQUAL: u32 = 0x00a3_6fd0;
const BLEND_LOAD_BINARY: u32 = 0x00a3_7980;
const BLEND_SAVE_BINARY: u32 = 0x00a3_7ec0;
const BLEND_GET_VIEWER_STRINGS: u32 = 0x00a3_8080;
const DESTRUCTOR_BODY: u32 = 0x00a3_7170;
/// `NiGetViewerString` (`00a7d330`) and its byte form (`00a7d410`); the viewer-string array's
/// grow (`0096ad30`) and store (`0096ae90`).
const VIEWER_STRING: u32 = 0x00a7_d330;
const VIEWER_STRING_BYTE: u32 = 0x00a7_d410;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
/// The stream's input (+0x24c) and output (+0x250), and their position and function words.
const STREAM_INPUT: u32 = 0x24c;
const STREAM_OUTPUT: u32 = 0x250;
const INPUT_POSITION: u32 = 4;
const INPUT_READ: u32 = 8;
const OUTPUT_POSITION: u32 = 4;
const OUTPUT_WRITE: u32 = 0xc;

/// The class's vtable and the unset bool byte, the last step of every constructor.
fn finish(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, VTABLE);
    let unset = e.mem.u8(INVALID_BOOL);
    e.mem.set_u8(this.wrapping_add(BOOL_VALUE), unset);
}

// Typed from 00a56560
/// `NiBlendBoolInterpolator::NiBlendBoolInterpolator` (Xbox PDB; `thiscall(this, manager
/// controlled, weight threshold, array size)`): the `NiBlendInterpolator` base with the three
/// arguments (the threshold moved through the x87), the class's vtable and the unset bool byte.
/// Answers `this`.
pub fn construct(
    e: &mut Engine,
    this: Ptr,
    manager_controlled: u32,
    weight_threshold: f32,
    array_size: u32,
) -> Ptr {
    let threshold = x87_quiet_bits(weight_threshold.to_bits());
    e.call(
        BLEND_CONSTRUCT,
        &args![this, manager_controlled, threshold, array_size],
    );
    finish(e, this.addr());
    this
}

// Typed from 00a565a0
/// `NiBlendBoolInterpolator::InterpolatorIsCorrectType` (Xbox PDB; `thiscall`, one word: the
/// interpolator; `this` is not read): the interpolator's `IsBoolValueSupported` (vtable +0xa4).
pub fn interpolator_is_correct_type(e: &mut Engine, _this: Ptr, interpolator: Ptr) -> bool {
    e.vcall(interpolator.addr(), SLOT_IS_BOOL_VALUE_SUPPORTED, &args![])
        .bool()
}

// Typed from 00a565c0
/// `NiBlendBoolInterpolator::CreateObject` (the class's stream factory; Ghidra made no function of
/// it): a new 0x34-byte object from the Gamebryo allocator with the default `NiBlendInterpolator`
/// constructor, the class's vtable and the unset bool byte; null when the allocation fails.
pub fn create_object(e: &mut Engine) -> Ptr {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, OBJECT_SIZE)
    );
    if object == 0 {
        return Ptr::NULL;
    }
    e.call(BLEND_CONSTRUCT_DEFAULT, &args![object]);
    finish(e, object);
    Ptr::new(object)
}

// Typed from 00a565f0
/// `NiBlendBoolInterpolator::IsEqual` (Xbox PDB; `thiscall`, one word: the other object):
/// `NiBlendInterpolator`'s `IsEqual`, then the bool value bytes equal.
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !e.call(BLEND_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    e.mem.u8(this.addr().wrapping_add(BOOL_VALUE))
        == e.mem.u8(other.addr().wrapping_add(BOOL_VALUE))
}

// Typed from 00a56630
/// `NiBlendBoolInterpolator::_scalar_deleting_destructor_` (Xbox PDB; `thiscall`, one word: flags):
/// runs the destructor body (`00a37170`), then the sized delete (`00aa1460`, `(this, size)`) of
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

// Typed from 00a56650
/// `NiBlendBoolInterpolator::CreateClone` (Xbox PDB; `thiscall`, one word: the cloning process): a
/// new object as [`create_object`] makes it (null when the allocation fails), the base's members
/// copied into it (`00a37510`), then the bool value byte. The exe stores the byte through the clone
/// pointer even when it is null.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let clone = typed_call!(super::FAMILY, 0x00a5_65c0, create_object(e));
    e.call(BLEND_COPY_MEMBERS, &args![this, clone, cloning]);
    let value = e.mem.u8(this.addr().wrapping_add(BOOL_VALUE));
    e.mem.set_u8(clone.addr().wrapping_add(BOOL_VALUE), value);
    clone
}

// Typed from 00a568e0
/// `NiBlendBoolInterpolator::LoadBinary` (Xbox PDB; `thiscall`, one word: the stream): the base's
/// part, then the bool value byte read through the stream's input (`+0x24C`, its read function at
/// +8: 1 byte, one component of size 1; the count it answers moves the input's position at +4).
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(BLEND_LOAD_BINARY, &args![this, stream]);
    let input = e.mem.u32(stream.addr().wrapping_add(STREAM_INPUT));
    let read = e.mem.u32(input.wrapping_add(INPUT_READ));
    let count = e.with_stack(4, |e, sizes| {
        e.mem.set_u32(sizes.addr(), 1);
        e.call(
            read,
            &args![
                input,
                this.addr().wrapping_add(BOOL_VALUE),
                1u32,
                sizes,
                1u32
            ],
        )
        .u32()
    });
    let position = e.mem.u32(input.wrapping_add(INPUT_POSITION));
    e.mem.set_u32(
        input.wrapping_add(INPUT_POSITION),
        position.wrapping_add(count),
    );
}

// Typed from 00a56920
/// `NiBlendBoolInterpolator::SaveBinary` (Xbox PDB; `thiscall`, one word: the stream): the base's
/// part, then the bool value (1 byte; the component size in the stream argument's stack word).
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(BLEND_SAVE_BINARY, &args![this, stream]);
    e.with_stack(4, |e, argument| {
        stream_write(
            e,
            stream,
            this.addr().wrapping_add(BOOL_VALUE),
            1,
            argument.addr(),
        );
    });
}

/// One write through `stream`'s output (`m_pkOstr` +0x250): the component-size word set, the write
/// function at the output's +0xC run, and the output's position (+4) advanced by what it wrote.
fn stream_write(e: &mut Engine, stream: Ptr, buffer: u32, size: u32, component_size: u32) {
    let output = e.mem.u32(stream.addr().wrapping_add(STREAM_OUTPUT));
    let function = e.mem.u32(output.wrapping_add(OUTPUT_WRITE));
    e.mem.set_u32(component_size, size);
    let written = e
        .call(function, &args![output, buffer, size, component_size, 1u32])
        .u32();
    let position = output.wrapping_add(OUTPUT_POSITION);
    let advanced = e.mem.u32(position).wrapping_add(written);
    e.mem.set_u32(position, advanced);
}

// Typed from 00a56960
/// `NiBlendBoolInterpolator::GetViewerStrings` (Xbox PDB; `thiscall`, one word: the strings array):
/// `NiBlendInterpolator`'s strings, then the class name and `m_bBoolValue` (the value byte,
/// zero-extended; both through the argument's stack word).
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(BLEND_GET_VIEWER_STRINGS, &args![this, strings]);
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        let class_name = e.mem.u32(RTTI);
        let text = e.call(VIEWER_STRING, &args![class_name]).u32();
        append_viewer_string(e, strings, slot, text);
        let value = u32::from(e.mem.u8(this.addr().wrapping_add(BOOL_VALUE)));
        let text = e
            .call(VIEWER_STRING_BYTE, &args![BOOL_VALUE_NAME, value])
            .u32();
        append_viewer_string(e, strings, slot, text);
    });
}

/// The inline append of a viewer string (`NiTPrimitiveArray<char*>`: size `u16` +0xA, capacity
/// +0x8, growth step +0xE): `text` goes into the stack word at `slot`; when the size has reached
/// the capacity the array is resized to the step plus the size (`0096ad30`); then the string is
/// stored at the old size (`0096ae90`, given `slot`).
fn append_viewer_string(e: &mut Engine, strings: Ptr, slot: u32, text: u32) {
    let size = u32::from(e.mem.u16(strings.addr().wrapping_add(0xa)));
    e.mem.set_u32(slot, text);
    if size >= u32::from(e.mem.u16(strings.addr().wrapping_add(8))) {
        let step = u32::from(e.mem.u16(strings.addr().wrapping_add(0xe)));
        e.call(STRINGS_GROW, &args![strings, step.wrapping_add(size)]);
    }
    e.call(STRINGS_SET_AT, &args![strings, size, slot]);
}
