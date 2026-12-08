//! The rest of the point3 blend interpolator (`NiBlendPoint3Interpolator`) after [`super::colors`]'s
//! point blend methods: the point3 support test, the factory, the destructor, the clone, the binary
//! methods, equality and the viewer strings. No float arithmetic of its own: the point is copied as
//! words, and the loaded point's lanes are compared as the x87 loads them. Runs on both threads.
//!
//! Fields as the code reads them (Xbox PDB): `NiBlendPoint3Interpolator`'s point (+0x30, three
//! floats) and "has a value" byte (+0x3c).

use engine_core::ptr::Ptr;
use engine_core::x87::x87_load32;
use engine_core::{args, Engine};

/// The class's vtable, object size and `NiRTTI` record; the "no value" point (`011a9424`) and the
/// name `"m_kPoint3Value"`.
const VTABLE: u32 = 0x0109_a49c;
const OBJECT_SIZE: u32 = 0x40;
const RTTI: u32 = 0x011f_406c;
const NO_POINT: u32 = 0x011a_9424;
const POINT_VALUE_NAME: u32 = 0x0109_8924;
/// `NiBlendPoint3Interpolator`'s point and "has a value" byte.
const POINT_VALUE: u32 = 0x30;
const HAS_VALUE: u32 = 0x3c;
/// An interpolator's `IsPoint3ValueSupported` (vtable +0xb0).
const SLOT_IS_POINT3_VALUE_SUPPORTED: u32 = 0xb0;

/// Copies the three words of a point.
fn copy_point(e: &mut Engine, to: u32, from: u32) {
    for lane in 0..3 {
        let word = e.mem.u32(from.wrapping_add(4 * lane));
        e.mem.set_u32(to.wrapping_add(4 * lane), word);
    }
}

/// Appends `text` to a viewer-string array as the exe's inlined `Add` does: when the 16-bit size
/// (+0xa) has reached the capacity (+0x8) the array grows to the step (+0xe) plus the size
/// (`0096ad30`), then the string is stored at the old size (`0096ae90`) through a stack slot
/// holding it.
fn append_viewer_string(e: &mut Engine, strings: Ptr, slot: u32, text: u32) {
    let size = u32::from(e.mem.u16(strings.addr().wrapping_add(0xa)));
    e.mem.set_u32(slot, text);
    if size >= u32::from(e.mem.u16(strings.addr().wrapping_add(8))) {
        let step = u32::from(e.mem.u16(strings.addr().wrapping_add(0xe)));
        e.call(0x0096_ad30, &args![strings, step.wrapping_add(size)]);
    }
    e.call(0x0096_ae90, &args![strings, size, slot]);
}

/// The construction both the factory and the clone inline: the `NiBlendInterpolator` constructor
/// (`00a36890`), the class's vtable, the "no value" point (as words) and the "has value" byte 0.
fn construct_in(e: &mut Engine, object: u32) {
    e.call(0x00a3_6890, &args![object]);
    e.mem.set_u32(object, VTABLE);
    copy_point(e, object.wrapping_add(POINT_VALUE), NO_POINT);
    e.mem.set_u8(object.wrapping_add(HAS_VALUE), 0);
}

// Typed from 00a55a60
/// `NiBlendPoint3Interpolator::InterpolatorIsCorrectType` (Xbox PDB; `thiscall`, one word: the
/// interpolator): the interpolator's `IsPoint3ValueSupported` (vtable +0xb0). `this` is not read.
pub fn interpolator_is_correct_type(e: &mut Engine, _this: Ptr, interpolator: Ptr) -> bool {
    e.vcall(
        interpolator.addr(),
        SLOT_IS_POINT3_VALUE_SUPPORTED,
        &args![],
    )
    .bool()
}

// Typed from 00a55a80
/// The class's create function (no function in Ghidra; read from the bytes): a 0x40-byte block
/// from the allocator (`00aa13e0`) constructed as [`construct_in`] does, or null when the
/// allocation fails.
pub fn create(e: &mut Engine) -> Ptr {
    let object = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, OBJECT_SIZE)
    );
    if object == 0 {
        return Ptr::NULL;
    }
    construct_in(e, object);
    Ptr::new(object)
}

// Typed from 00a55ad0
/// `NiBlendPoint3Interpolator::SaveBinary` (Xbox PDB; `thiscall`, one word: the stream):
/// `NiBlendInterpolator::SaveBinary` (`00a37ec0`), then `NiPoint3::SaveBinary` (`00a69780`) on
/// the point value.
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(0x00a3_7ec0, &args![this, stream]);
    e.call(
        0x00a6_9780,
        &args![this.addr().wrapping_add(POINT_VALUE), stream],
    );
}

// Typed from 00a55b00
/// `NiBlendPoint3Interpolator::_scalar_deleting_destructor_` (Xbox PDB; `thiscall`, one word: the
/// flags): the destructor body (`00a37170`), then the sized delete (`00aa1460`,
/// `(this, 0x40)`) when bit 0 of the flags is set. Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x00a3_7170, &args![this]);
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), OBJECT_SIZE)
        );
    }
    this
}

// Typed from 00a55b20
/// `NiBlendPoint3Interpolator::CreateClone` (Xbox PDB; `thiscall`, one word: the cloning
/// process): a new object as [`create`] builds it (null when the allocation fails),
/// `NiBlendInterpolator::CopyMembers` (`00a37510`) into it, then the point copied as words and
/// the "has value" byte (into 0x30 and 0x3c when the allocation failed, as the exe does). Answers
/// the new object.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let object = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, OBJECT_SIZE)
    );
    if object != 0 {
        construct_in(e, object);
    }
    e.call(0x00a3_7510, &args![this, object, cloning]);
    copy_point(
        e,
        object.wrapping_add(POINT_VALUE),
        this.addr().wrapping_add(POINT_VALUE),
    );
    let has_value = e.mem.u8(this.addr().wrapping_add(HAS_VALUE));
    e.mem.set_u8(object.wrapping_add(HAS_VALUE), has_value);
    Ptr::new(object)
}

// Typed from 00a55e60
/// `NiBlendPoint3Interpolator::LoadBinary` (Xbox PDB; `thiscall`, one word: the stream):
/// `NiBlendInterpolator::LoadBinary` (`00a37980`), the point (`00a59be0`), and the "has value"
/// byte set when the point is not the "no value" point (each lane loaded through the x87, so a
/// signalling NaN is quieted before the compare, as in the exe).
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let t = this.addr();
    e.call(0x00a3_7980, &args![this, stream]);
    e.call(0x00a5_9be0, &args![t.wrapping_add(POINT_VALUE), stream]);
    let same = (0..3).all(|lane| {
        x87_load32(e.mem.u32(t.wrapping_add(POINT_VALUE + 4 * lane)))
            == x87_load32(e.mem.u32(NO_POINT.wrapping_add(4 * lane)))
    });
    if !same {
        e.mem.set_u8(t.wrapping_add(HAS_VALUE), 1);
    }
}

// Typed from 00a55ec0
/// `NiBlendPoint3Interpolator::IsEqual` (Xbox PDB; `thiscall`, one word: the other object):
/// `NiBlendInterpolator::IsEqual` (`00a36fd0`), then true when the point comparison
/// (`00439090`) of the two point values answers false.
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !e.call(0x00a3_6fd0, &args![this, other]).bool() {
        return false;
    }
    !e.call(
        0x0043_9090,
        &args![
            this.addr().wrapping_add(POINT_VALUE),
            other.addr().wrapping_add(POINT_VALUE)
        ],
    )
    .bool()
}

// Typed from 00a55ef0
/// `NiBlendPoint3Interpolator::GetViewerStrings` (Xbox PDB; `thiscall`, one word: the strings
/// array): `NiBlendInterpolator::GetViewerStrings` (`00a38080`), then the class name (the first
/// word of the `NiRTTI` record) and the point value's string (`NiPoint3::GetViewerString`,
/// `00a59af0`, with `"m_kPoint3Value"`), each appended through one stack slot.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(0x00a3_8080, &args![this, strings]);
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        let class_name = e.mem.u32(RTTI);
        let text = e.call(0x00a7_d330, &args![class_name]).u32();
        append_viewer_string(e, strings, slot, text);
        let text = e
            .call(
                0x00a5_9af0,
                &args![this.addr().wrapping_add(POINT_VALUE), POINT_VALUE_NAME],
            )
            .u32();
        append_viewer_string(e, strings, slot, text);
    });
}
