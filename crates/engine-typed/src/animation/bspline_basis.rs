//! `NiBSplineBasisData` : the object that
//! holds a B-spline basis's control point count (at +8) and the class's parameter (+0x1c). This
//! module has its factory, its clone, its equality, its deleting destructor, its binary load and
//! save, and its viewer strings; the degree-3 basis inside it (+8) and the class's RTTI getter are
//! in [`super::bspline`] and [`super::rtti`]. The objects stay in guest memory (stage 1), each
//! function registered at its exe address. Nothing here does float arithmetic: the one float (a
//! new object's initial parameter) is only moved through the x87, which quiets a signalling NaN.

use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, Engine};

/// The class's vtable (RTTI `.?AVNiBSplineBasisData@@`) and the size the deleting destructor frees.
const VTABLE: u32 = 0x0109_9f24;
const SIZE: u32 = 0x28;
/// The basis inside the object: its control point count at +8 (the words to +0x28 are the
/// `NiBSplineBasis<float,3>`) and the class's parameter at +0x1c.
const BASIS: u32 = 8;
const PARAMETER: u32 = 0x1c;
const WORDS: u32 = 8;
/// `NiObject`'s constructor, destructor body, member copy and `LoadBinary`.
const OBJECT_CONSTRUCTOR: u32 = 0x00a5_d3a0;
const OBJECT_DESTRUCTOR: u32 = 0x00a5_d3d0;
const OBJECT_COPY_MEMBERS: u32 = 0x00a5_d450;
const OBJECT_LOAD_BINARY: u32 = 0x00a5_d610;
/// The float a new basis starts its parameter with (`01012054`), read as the exe reads it: loaded
/// through the x87, which quiets a signalling NaN.
const INITIAL_PARAMETER: u32 = 0x0101_2054;
/// `NiObject::IsEqual` and the base `SaveBinary`.
const OBJECT_IS_EQUAL: u32 = 0x00a5_d470;
const OBJECT_SAVE_BINARY: u32 = 0x00a8_9af0;
/// `NiStream`'s reader (+0x24c: its read function at +8, the byte count it has read at +4) and
/// writer (+0x250: its write function at +0xc, the byte count at +4).
const READER: u32 = 0x24c;
const WRITER: u32 = 0x250;
const READ_FUNCTION: u32 = 8;
const WRITE_FUNCTION: u32 = 0xc;
const STREAM_COUNT: u32 = 4;
/// The parent `GetViewerStrings` (`NiObject`'s), `NiGetViewerString`, and the class name's RTTI
/// record (`011f403c`: its first word is the name pointer).
const PARENT_GET_VIEWER_STRINGS: u32 = 0x00a5_d6e0;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const CLASS_NAME_POINTER: u32 = 0x011f_403c;
/// `NiTArray`'s append (`NiTPrimitiveArray<char*>`): the size at +0xA, the capacity at +8, the
/// growth step at +0xE, and the size setter and element setter it calls.
const STRINGS_SIZE: u32 = 0xa;
const STRINGS_CAPACITY: u32 = 8;
const STRINGS_STEP: u32 = 0xe;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;

/// A new basis, built as the factory builds it: 0x28 bytes from the allocator (null when the
/// allocation fails), the `NiObject` constructor, the class's vtable, the initial parameter (moved
/// through the x87) at +0x1c, and 0 at +8, +0x20 and 3 at +0x24.
fn construct(e: &mut Engine) -> Ptr {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, SIZE)
    );
    if block == 0 {
        return Ptr::NULL;
    }
    e.call(OBJECT_CONSTRUCTOR, &args![block]);
    let parameter = x87_quiet_bits(e.mem.u32(INITIAL_PARAMETER));
    e.mem.set_u32(block, VTABLE);
    e.mem.set_u32(block.wrapping_add(PARAMETER), parameter);
    e.mem.set_u32(block.wrapping_add(BASIS), 0);
    e.mem.set_u32(block.wrapping_add(0x20), 0);
    e.mem.set_u32(block.wrapping_add(0x24), 3);
    Ptr::new(block)
}

// Typed from 00a52b60
/// The class factory (no Xbox PDB name; `cdecl`, no argument): [`construct`], which allocates the
/// object and sets its defaults. Null when the allocation fails.
pub fn create(e: &mut Engine) -> Ptr {
    construct(e)
}

// Typed from 00a52b00
/// `NiBSplineBasisData::CreateClone` (Xbox PDB; `thiscall`, `RET 4`): a new object built as
/// [`create`] builds it (null when the allocation fails), the `NiObject` member copy from `this`
/// to it with `cloning`, then the eight words at +8..+0x28 of `this` copied over (written even to a
/// null clone, as the exe does). Answers the clone.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: u32) -> Ptr {
    let clone = construct(e).addr();
    e.call(OBJECT_COPY_MEMBERS, &args![this, clone, cloning]);
    for word in 0..WORDS {
        let at = BASIS + 4 * word;
        let value = e.mem.u32(this.addr().wrapping_add(at));
        e.mem.set_u32(clone.wrapping_add(at), value);
    }
    Ptr::new(clone)
}

// Typed from 00a52bb0
/// `NiBSplineBasisData::IsEqual` (Xbox PDB; `thiscall`, one word: the other object):
/// `NiObject::IsEqual`, then the same word at +8 (the basis's control point count).
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !e.call(OBJECT_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    e.mem.u32(other.addr().wrapping_add(BASIS)) == e.mem.u32(this.addr().wrapping_add(BASIS))
}

// Typed from 00a52be0
/// `NiBSplineBasisData::_scalar_deleting_destructor_` (Xbox PDB; `thiscall`, `RET 4`): the class's
/// vtable set, the `NiObject` destructor body, then the sized delete of 0x28 bytes when bit 0 of
/// `flags` is set. Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), VTABLE);
    e.call(OBJECT_DESTRUCTOR, &args![this]);
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), SIZE)
        );
    }
    this
}

// Typed from 00a52c10
/// `NiBSplineBasisData::LoadBinary` (Xbox PDB; `thiscall`, `RET 4`): `NiObject::LoadBinary`, then
/// the stream's reader reads one 4-byte word into +8 through the function at its +8 (`cdecl`
/// `(reader, this + 8, 4, &4, 1)`, the count in a stack local); the answer is added to the reader's
/// word at +4.
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(OBJECT_LOAD_BINARY, &args![this, stream]);
    let reader = e.mem.u32(stream.addr().wrapping_add(READER));
    let read_function = e.mem.u32(reader.wrapping_add(READ_FUNCTION));
    let destination = this.addr().wrapping_add(BASIS);
    let read = e.with_stack(4, |e, count| {
        e.mem.set_u32(count.addr(), 4);
        e.call(
            read_function,
            &args![reader, destination, 4u32, count, 1u32],
        )
        .u32()
    });
    let total = e
        .mem
        .u32(reader.wrapping_add(STREAM_COUNT))
        .wrapping_add(read);
    e.mem.set_u32(reader.wrapping_add(STREAM_COUNT), total);
}

// Typed from 00a52c50
/// `NiBSplineBasisData::SaveBinary` (Xbox PDB; `thiscall`, one word: the stream): the base
/// `SaveBinary`, then the stream's writer writes the word at +8 through the function at its +0xc
/// (`cdecl` `(writer, this + 8, 4, &4, 1)`, the count in a stack local); the answer is added to
/// the writer's word at +4.
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(OBJECT_SAVE_BINARY, &args![this, stream]);
    let writer = e.mem.u32(stream.addr().wrapping_add(WRITER));
    let write_function = e.mem.u32(writer.wrapping_add(WRITE_FUNCTION));
    let source = this.addr().wrapping_add(BASIS);
    let written = e.with_stack(4, |e, count| {
        e.mem.set_u32(count.addr(), 4);
        e.call(write_function, &args![writer, source, 4u32, count, 1u32])
            .u32()
    });
    let total = e
        .mem
        .u32(writer.wrapping_add(STREAM_COUNT))
        .wrapping_add(written);
    e.mem.set_u32(writer.wrapping_add(STREAM_COUNT), total);
}

// Typed from 00a52c90
/// `NiBSplineBasisData::GetViewerStrings` (Xbox PDB): the parent's `GetViewerStrings` on
/// `strings`, then the class name (the first word of the RTTI record at `011f403c`, through
/// `NiGetViewerString`) appended to the viewer-string array: when the 16-bit size has reached the
/// capacity the array is grown by the step plus the size first, then the string is stored at the
/// old size (all through one stack word).
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(PARENT_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.global::<u32>(CLASS_NAME_POINTER);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    let size = u32::from(e.mem.u16(strings.addr().wrapping_add(STRINGS_SIZE)));
    if size >= u32::from(e.mem.u16(strings.addr().wrapping_add(STRINGS_CAPACITY))) {
        let step = u32::from(e.mem.u16(strings.addr().wrapping_add(STRINGS_STEP)));
        e.call(STRINGS_GROW, &args![strings, step + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![strings, size, slot]);
    });
}
