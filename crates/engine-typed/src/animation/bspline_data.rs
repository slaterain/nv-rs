//! `NiBSplineData` (the Xbox PDB's NiAnimation source unit): the control points a compact B-spline
//! interpolator reads, and the class's equality, deleting destructor, binary load and save and
//! viewer strings.
//!
//! Fields as the code reads them (Xbox PDB): `NiObject`'s vtable (+0) and reference count (+4),
//! the float control points (+8), the compact 16-bit ones (+0xc), and their counts (+0x10,
//! +0x14). A binary stream has its position at +4 and its read and write functions at +8 and
//! +0xc; `NiStream`'s input and output streams are at +0x24C and +0x250.
//!
//! **Floats.** None: these functions move words and compare counts; the control points' floats
//! are only ever copied as bytes, so both threads' x87 precision gives the same words.

use crate::image;
use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

image! {
    /// `NiBSplineData` (Xbox PDB), 0x18 bytes.
    pub struct NiBSplineData / NiBSplineDataImage: 0x18 {
        /// The vtable.
        0x00 m_vtable: u32,
        /// `NiObject::m_uiRefCount` (Xbox PDB).
        0x04 m_uiRefCount: u32,
        /// `m_pafControlPoints` (Xbox PDB): the float control points.
        0x08 m_pafControlPoints: u32,
        /// `m_pasCompactControlPoints` (Xbox PDB): the compact 16-bit ones.
        0x0C m_pasCompactControlPoints: u32,
        /// `m_uiControlPointCount` (Xbox PDB).
        0x10 m_uiControlPointCount: u32,
        /// `m_uiCompactControlPointCount` (Xbox PDB).
        0x14 m_uiCompactControlPointCount: u32,
    }
}

/// `NiBSplineData::ms_RTTI` (the class's `NiRTTI` record; its first word is the class name).
const RTTI: u32 = 0x011f_4034;
/// The class's vtable and its size.
const VTABLE: u32 = 0x0109_9e54;
const OBJECT_SIZE: u32 = 0x18;
/// `NiObject`'s destructor body (`00a5d3d0`), `IsEqual` (`00a5d470`), `LoadBinary`
/// (`00a5d610`), `GetViewerStrings` (`00a5d6e0`) and the base `SaveBinary` (`00a89af0`), all
/// `thiscall`.
const OBJECT_DESTRUCT: u32 = 0x00a5_d3d0;
const OBJECT_IS_EQUAL: u32 = 0x00a5_d470;
const OBJECT_LOAD_BINARY: u32 = 0x00a5_d610;
const OBJECT_GET_VIEWER_STRINGS: u32 = 0x00a5_d6e0;
const OBJECT_SAVE_BINARY: u32 = 0x00a8_9af0;
/// The `cdecl` allocate (size), free (block) and sized delete (block, size).
const ALLOCATE: u32 = 0x00aa_1070;
const FREE: u32 = 0x00aa_10f0;
/// `NiGetViewerString` (`cdecl`, the text) and its unsigned overload (`cdecl`, name, value).
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_UNSIGNED: u32 = 0x00a7_d510;
/// The viewer-string array's grow (`0096ad30`, `thiscall` (array, new capacity)) and store
/// (`0096ae90`, `thiscall` (array, index, address of the string)).
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
/// `"m_uiControlPointCount"` and `"m_uiCompactControlPointCount"`.
const NAME_CONTROL_POINT_COUNT: u32 = 0x0109_9f08;
const NAME_COMPACT_CONTROL_POINT_COUNT: u32 = 0x0109_9ee8;
/// `NiStream`'s input and output binary streams, and a binary stream's position, read and
/// write functions.
const STREAM_INPUT: u32 = 0x24c;
const STREAM_OUTPUT: u32 = 0x250;
const STREAM_POSITION: u32 = 4;
const STREAM_READ: u32 = 8;
const STREAM_WRITE: u32 = 0xc;

/// One read of `bytes` bytes into `destination` through the stream's input object: its read
/// function at +8 with the component size in a stack word, the answer added to the input's
/// position (+4).
fn stream_read(e: &mut Engine, stream: Ptr, destination: u32, bytes: u32, component: u32) {
    let input = e.mem.u32(stream.addr().wrapping_add(STREAM_INPUT));
    let read = e.mem.u32(input.wrapping_add(STREAM_READ));
    let answer = e.with_stack(4, |e, size| {
        e.mem.set_u32(size.addr(), component);
        e.call(read, &args![input, destination, bytes, size, 1u32])
            .u32()
    });
    let position = e.mem.u32(input.wrapping_add(STREAM_POSITION));
    e.mem.set_u32(
        input.wrapping_add(STREAM_POSITION),
        position.wrapping_add(answer),
    );
}

/// One write of `bytes` bytes from `source` through the stream's output object: its write
/// function at +0xc with the component size in a stack word, the answer added to the output's
/// position (+4).
fn stream_write(e: &mut Engine, stream: Ptr, source: u32, bytes: u32, component: u32) {
    let output = e.mem.u32(stream.addr().wrapping_add(STREAM_OUTPUT));
    let write = e.mem.u32(output.wrapping_add(STREAM_WRITE));
    let answer = e.with_stack(4, |e, size| {
        e.mem.set_u32(size.addr(), component);
        e.call(write, &args![output, source, bytes, size, 1u32])
            .u32()
    });
    let position = e.mem.u32(output.wrapping_add(STREAM_POSITION));
    e.mem.set_u32(
        output.wrapping_add(STREAM_POSITION),
        position.wrapping_add(answer),
    );
}

// Typed from 00a51e50
/// `NiBSplineData::IsEqual` (Xbox PDB; `thiscall`, the other object): `NiObject::IsEqual` and
/// the same control point and compact control point counts.
pub fn is_equal(e: &mut Engine, this: Ptr<NiBSplineData>, other: Ptr<NiBSplineData>) -> bool {
    if !e.call(OBJECT_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    e.get(other, NiBSplineData::m_uiControlPointCount)
        == e.get(this, NiBSplineData::m_uiControlPointCount)
        && e.get(other, NiBSplineData::m_uiCompactControlPointCount)
            == e.get(this, NiBSplineData::m_uiCompactControlPointCount)
}

// Typed from 00a52510
/// `NiBSplineData`'s scalar deleting destructor (Xbox PDB; `thiscall`, `RET 4`): stores the
/// class's vtable, frees both control point blocks (`00aa10f0`, also when null), runs the
/// `NiObject` destructor (`00a5d3d0`) and, when bit 0 of `flags` is set, frees the 0x18 bytes
/// (`00aa1460`). Answers `this`.
pub fn scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<NiBSplineData>,
    flags: u32,
) -> Ptr<NiBSplineData> {
    let points = e.get(this, NiBSplineData::m_pafControlPoints);
    e.mem.set_u32(this.addr(), VTABLE);
    e.call(FREE, &args![points]);
    let compact = e.get(this, NiBSplineData::m_pasCompactControlPoints);
    e.call(FREE, &args![compact]);
    e.call(OBJECT_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), OBJECT_SIZE)
        );
    }
    this
}

// Typed from 00a52870
/// `NiBSplineData::LoadBinary` (Xbox PDB; `thiscall`, `RET 4`: stream): `NiObject::LoadBinary`
/// (`00a5d610`), the control point count (4 bytes) and, when it is not zero, that many floats
/// into a new block (`00aa1070`, count * 4 bytes); then the compact count and, when not zero,
/// that many 16-bit values (component size 2) into a new block of count * 2 bytes.
pub fn load_binary(e: &mut Engine, this: Ptr<NiBSplineData>, stream: Ptr) {
    e.call(OBJECT_LOAD_BINARY, &args![this, stream]);
    stream_read(
        e,
        stream,
        this.addr()
            .wrapping_add(NiBSplineData::m_uiControlPointCount.off),
        4,
        4,
    );
    let count = e.get(this, NiBSplineData::m_uiControlPointCount);
    if count != 0 {
        let block = e.call(ALLOCATE, &args![count.wrapping_mul(4)]).u32();
        let bytes = e
            .get(this, NiBSplineData::m_uiControlPointCount)
            .wrapping_mul(4);
        e.set(this, NiBSplineData::m_pafControlPoints, block);
        stream_read(e, stream, block, bytes, 4);
    }
    stream_read(
        e,
        stream,
        this.addr()
            .wrapping_add(NiBSplineData::m_uiCompactControlPointCount.off),
        4,
        4,
    );
    let count = e.get(this, NiBSplineData::m_uiCompactControlPointCount);
    if count != 0 {
        let block = e.call(ALLOCATE, &args![count.wrapping_mul(2)]).u32();
        let bytes = e
            .get(this, NiBSplineData::m_uiCompactControlPointCount)
            .wrapping_mul(2);
        e.set(this, NiBSplineData::m_pasCompactControlPoints, block);
        stream_read(e, stream, block, bytes, 2);
    }
}

// Typed from 00a52950
/// `NiBSplineData::SaveBinary` (Xbox PDB; `thiscall`, `RET 4`: stream): the base `SaveBinary`
/// (`00a89af0`), the control point count (4 bytes) and, when not zero, the control points
/// (count * 4 bytes, component size 4); then the compact count and, when not zero, the compact
/// points (count * 2 bytes, component size 2).
pub fn save_binary(e: &mut Engine, this: Ptr<NiBSplineData>, stream: Ptr) {
    e.call(OBJECT_SAVE_BINARY, &args![this, stream]);
    stream_write(
        e,
        stream,
        this.addr()
            .wrapping_add(NiBSplineData::m_uiControlPointCount.off),
        4,
        4,
    );
    let count = e.get(this, NiBSplineData::m_uiControlPointCount);
    if count != 0 {
        let points = e.get(this, NiBSplineData::m_pafControlPoints);
        stream_write(e, stream, points, count.wrapping_mul(4), 4);
    }
    stream_write(
        e,
        stream,
        this.addr()
            .wrapping_add(NiBSplineData::m_uiCompactControlPointCount.off),
        4,
        4,
    );
    let count = e.get(this, NiBSplineData::m_uiCompactControlPointCount);
    if count != 0 {
        let compact = e.get(this, NiBSplineData::m_pasCompactControlPoints);
        stream_write(e, stream, compact, count.wrapping_add(count), 2);
    }
}

/// Appends `text` to a viewer-string array as the exe's inlined `Add` does: when the 16-bit
/// size (+0xA) has reached the capacity (+8) the array grows to the step (+0xE) plus the size,
/// then the string is stored at the old size (through a stack slot holding it).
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

// Typed from 00a52a20
/// `NiBSplineData::GetViewerStrings` (Xbox PDB; `thiscall`, the strings array):
/// `NiObject::GetViewerStrings` (`00a5d6e0`), then the class name (the first word of the
/// `NiRTTI` record), `m_uiControlPointCount` and `m_uiCompactControlPointCount`, each appended.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr<NiBSplineData>, strings: Ptr) {
    e.call(OBJECT_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.mem.u32(RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    push_viewer_string(e, strings, text);
    let count = e.get(this, NiBSplineData::m_uiControlPointCount);
    let text = e
        .call(
            NI_GET_VIEWER_STRING_UNSIGNED,
            &args![NAME_CONTROL_POINT_COUNT, count],
        )
        .u32();
    push_viewer_string(e, strings, text);
    let count = e.get(this, NiBSplineData::m_uiCompactControlPointCount);
    let text = e
        .call(
            NI_GET_VIEWER_STRING_UNSIGNED,
            &args![NAME_COMPACT_CONTROL_POINT_COUNT, count],
        )
        .u32();
    push_viewer_string(e, strings, text);
}
