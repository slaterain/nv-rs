//! The float blend interpolator's rest: its constructor, factory and clone, its type query, its
//! equality, its binary load and save and its viewer strings.
//!
//! Fields as the code reads them (Xbox PDB): `NiBlendFloatInterpolator`'s float value at +0x30,
//! after `NiBlendInterpolator`. The weight threshold and every float copied go through the x87, so
//! they are stored quiet; the base class's parts stay calls by address.

use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_quiet_bits};
use engine_core::{args, Engine};

/// `NiBlendFloatInterpolator::m_fFloatValue` (Xbox PDB) +0x30.
const FLOAT_VALUE: u32 = 0x30;
/// The class's vtable and the invalid float value it starts with (`0109a918`, `-FLT_MAX`).
const VTABLE: u32 = 0x0109_7414;
const FLOAT_VALUE_INVALID: u32 = 0x0109_a918;
/// The class's `NiRTTI` record, the viewer-string makers: the class name (`00a7d330`) and the
/// float form (`00a7d550`); the name `"m_fFloatValue"` (`0109703c`).
const RTTI: u32 = 0x011f_3e58;
const VIEWER_STRING: u32 = 0x00a7_d330;
const VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
const FLOAT_VALUE_NAME: u32 = 0x0109_703c;
/// The `NiBlendInterpolator` parts: its constructor (`00a370b0`), default constructor
/// (`00a36890`), member copy (`00a37510`), `LoadBinary` (`00a37980`), `IsEqual` (`00a36fd0`),
/// `SaveBinary` (`00a37ec0`) and `GetViewerStrings` (`00a38080`); the Gamebryo allocator
/// (`00aa13e0`).
const BASE_CONSTRUCT: u32 = 0x00a3_70b0;
const BASE_CONSTRUCT_DEFAULT: u32 = 0x00a3_6890;
const BASE_COPY_MEMBERS: u32 = 0x00a3_7510;
const BASE_LOAD_BINARY: u32 = 0x00a3_7980;
const BASE_IS_EQUAL: u32 = 0x00a3_6fd0;
const BASE_SAVE_BINARY: u32 = 0x00a3_7ec0;
const BASE_GET_VIEWER_STRINGS: u32 = 0x00a3_8080;
/// The object size.
const SIZE: u32 = 0x34;
/// `NiInterpolator::IsFloatValueSupported` (vtable +0xa8).
const SLOT_IS_FLOAT_VALUE_SUPPORTED: u32 = 0xa8;
/// `NiTArray`'s size slot and element setter, for the viewer strings.
const STRINGS_SET_SIZE: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;

/// The class's vtable and invalid float value, after a constructor: the value read where it lives
/// and stored quiet (an x87 load quieting a signalling NaN).
fn finish(e: &mut Engine, at: u32) {
    e.mem.set_u32(at, VTABLE);
    let invalid = x87_quiet_bits(e.mem.u32(FLOAT_VALUE_INVALID));
    e.mem.set_u32(at.wrapping_add(FLOAT_VALUE), invalid);
}

/// A new object as the factory makes it: 0x34 bytes from the Gamebryo allocator with the base's
/// default constructor, the class's vtable and the invalid float value; null when the allocation
/// fails. Both the factory and the clone inline this, as the exe does.
fn allocate(e: &mut Engine) -> Ptr {
    let object = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, SIZE)
    );
    if object == 0 {
        return Ptr::NULL;
    }
    e.call(BASE_CONSTRUCT_DEFAULT, &args![object]);
    finish(e, object);
    Ptr::new(object)
}

// Typed from 00a40520
/// `NiBlendFloatInterpolator::NiBlendFloatInterpolator` (`thiscall(this, manager_controlled,
/// weight_threshold, array_size)`): the base constructor with the threshold moved through the x87
/// (stored quiet), then the class's vtable and the invalid float value. Returns `this`.
pub fn construct(
    e: &mut Engine,
    this: Ptr,
    manager_controlled: u32,
    weight_threshold: f32,
    array_size: u32,
) -> Ptr {
    let threshold = x87_quiet_bits(weight_threshold.to_bits());
    e.call(
        BASE_CONSTRUCT,
        &args![this, manager_controlled, threshold, array_size],
    );
    finish(e, this.addr());
    this
}

// Typed from 00a40560
/// `NiBlendFloatInterpolator::InterpolatorIsCorrectType` (`thiscall`, one stack word): the
/// interpolator's `IsFloatValueSupported` (vtable +0xa8); `this` is not read.
pub fn interpolator_is_correct_type(e: &mut Engine, _this: Ptr, interpolator: Ptr) -> bool {
    e.vcall(interpolator.addr(), SLOT_IS_FLOAT_VALUE_SUPPORTED, &args![])
        .bool()
}

// Typed from 00a40580
/// `NiBlendFloatInterpolator::CreateObject` (the class's stream factory): a new 0x34-byte object
/// ([`allocate`]); null when the allocation fails.
pub fn create(e: &mut Engine) -> Ptr {
    allocate(e)
}

// Typed from 00a405b0
/// `NiBlendFloatInterpolator::IsEqual` (`thiscall(this, other)`): the base's `IsEqual`, then the
/// float values equal (an x87 compare: a NaN is never equal).
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !e.call(BASE_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    x87_load32(e.mem.u32(this.addr().wrapping_add(FLOAT_VALUE)))
        == x87_load32(e.mem.u32(other.addr().wrapping_add(FLOAT_VALUE)))
}

// Typed from 00a405f0
/// `NiBlendFloatInterpolator::CreateClone` (`thiscall(this, cloning)`): a new object ([`allocate`],
/// null when the allocation fails), the base's members copied into it, then the float value
/// (through the x87, quiet). The exe stores the value through the clone pointer even when it is
/// null.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let clone = allocate(e);
    e.call(BASE_COPY_MEMBERS, &args![this, clone, cloning]);
    let value = x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(FLOAT_VALUE)));
    e.mem.set_u32(clone.addr().wrapping_add(FLOAT_VALUE), value);
    clone
}

/// `NiStream`'s input stream (+0x24C) and output stream (+0x250), and each one's position (+4),
/// read function (+8) and write function (+0xC).
const STREAM_INPUT: u32 = 0x24c;
const STREAM_OUTPUT: u32 = 0x250;
const STREAM_POSITION: u32 = 0x4;
const STREAM_READ: u32 = 0x8;
const STREAM_WRITE: u32 = 0xc;

// Typed from 00a40870
/// `NiBlendFloatInterpolator::LoadBinary` (`thiscall(this, stream)`): the base's part, then the
/// float value read through the stream's input (4 bytes, one component of size 4; the input's
/// position moves on by the count read).
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(BASE_LOAD_BINARY, &args![this, stream]);
    let input = e.mem.u32(stream.addr().wrapping_add(STREAM_INPUT));
    let read = e.mem.u32(input.wrapping_add(STREAM_READ));
    let count = e.with_stack(4, |e, sizes| {
        e.mem.set_u32(sizes.addr(), 4);
        e.call(
            read,
            &args![
                input,
                this.addr().wrapping_add(FLOAT_VALUE),
                4u32,
                sizes,
                1u32
            ],
        )
        .u32()
    });
    let position = e.mem.u32(input.wrapping_add(STREAM_POSITION));
    e.mem.set_u32(
        input.wrapping_add(STREAM_POSITION),
        position.wrapping_add(count),
    );
}

// Typed from 00a408b0
/// `NiBlendFloatInterpolator::SaveBinary` (`thiscall(this, stream)`): the base's part, then the
/// float value written (4 bytes; the component size in the stream argument's stack word, the
/// output's position moved on by what the write answers).
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(BASE_SAVE_BINARY, &args![this, stream]);
    let output = e.mem.u32(stream.addr().wrapping_add(STREAM_OUTPUT));
    let write = e.mem.u32(output.wrapping_add(STREAM_WRITE));
    e.with_stack(4, |e, argument| {
        e.mem.set_u32(argument.addr(), 4);
        let written = e
            .call(
                write,
                &args![
                    output,
                    this.addr().wrapping_add(FLOAT_VALUE),
                    4u32,
                    argument,
                    1u32
                ],
            )
            .u32();
        let position = output.wrapping_add(STREAM_POSITION);
        let advanced = e.mem.u32(position).wrapping_add(written);
        e.mem.set_u32(position, advanced);
    });
}

/// The inline append of a viewer string (`NiTPrimitiveArray<char*>`: size `u16` +0xA, capacity
/// +0x8, growth step +0xE): `text` goes into the stack word at `slot`; when the size has reached
/// the capacity the array is resized to the step plus the size; then the string is stored at the
/// old size.
fn append_viewer_string(e: &mut Engine, strings: Ptr, slot: u32, text: u32) {
    let size = u32::from(e.mem.u16(strings.addr().wrapping_add(0xa)));
    e.mem.set_u32(slot, text);
    if size >= u32::from(e.mem.u16(strings.addr().wrapping_add(8))) {
        let step = u32::from(e.mem.u16(strings.addr().wrapping_add(0xe)));
        e.call(STRINGS_SET_SIZE, &args![strings, step.wrapping_add(size)]);
    }
    e.call(STRINGS_SET_AT, &args![strings, size, slot]);
}

// Typed from 00a408f0
/// `NiBlendFloatInterpolator::GetViewerStrings` (`thiscall(this, strings)`): the base's strings,
/// then the class name and `m_fFloatValue` (the value quieted, both through the argument's stack
/// word).
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(BASE_GET_VIEWER_STRINGS, &args![this, strings]);
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        let class_name = e.mem.u32(RTTI);
        let text = e.call(VIEWER_STRING, &args![class_name]).u32();
        append_viewer_string(e, strings, slot, text);
        let value = x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(FLOAT_VALUE)));
        let text = e
            .call(VIEWER_STRING_FLOAT, &args![FLOAT_VALUE_NAME, value])
            .u32();
        append_viewer_string(e, strings, slot, text);
    });
}
