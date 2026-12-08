//! The bool timeline interpolator's remaining methods (the Xbox PDB's
//! `NiBoolTimelineInterpolator` source unit): its constructor, deleting destructor, factory, clone
//! and viewer strings. Its update and key hand-out are in [`super::bools`], and the thunks it
//! shares with its base class in [`super::forwarding`].
//!
//! Fields as the code reads them (Xbox PDB): `NiBoolInterpolator`'s data (+0x10), then this
//! class's previous key index (+0x18) and previous key value byte (+0x1c); the object is 0x20
//! bytes.

use super::bool_interp;
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// The class's vtable, RTTI record and size.
const VTABLE: u32 = 0x0109_9fb4;
const RTTI: u32 = 0x011f_4044;
const OBJECT_SIZE: u32 = 0x20;
/// The fields read here.
const DATA: u32 = 0x10;
const PREVIOUS_INDEX: u32 = 0x18;
const PREVIOUS_VALUE: u32 = 0x1c;
/// `NiKeyBasedInterpolator`'s destructor body (`00a3ca30`), the Gamebryo allocator and the sized
/// delete (`00aa13e0`, `00aa1460`), `InterlockedDecrement` (an import slot), the delete slot of a
/// released object's vtable, and `NiGetViewerString` (`00a7d330`) with the viewer-string array's
/// grow and store (`0096ad30`, `0096ae90`).
const KEY_BASED_DESTRUCT: u32 = 0x00a3_ca30;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const SLOT_DELETE_THIS: u32 = 4;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;

// Typed from 00a52f00
/// The `NiBoolTimelineInterpolator(NiBoolData*)` constructor (no engine-map name; `thiscall`, one
/// word: the data): the `NiBoolInterpolator` constructor on the data (`00a53280`), previous index
/// 0, previous value 0, then the class's vtable. Answers `this`.
pub fn construct_with_data(e: &mut Engine, this: Ptr, data: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x00a5_3280,
        bool_interp::construct_with_data(e, this, data)
    );
    let t = this.addr();
    e.mem.set_u32(t.wrapping_add(PREVIOUS_INDEX), 0);
    e.mem.set_u8(t.wrapping_add(PREVIOUS_VALUE), 0);
    e.mem.set_u32(t, VTABLE);
    this
}

// Typed from 00a52f30
/// `NiBoolTimelineInterpolator::_scalar_deleting_destructor_` (Xbox PDB; `thiscall`, one word:
/// flags): releases the bool data (one off its count at +4, and its vtable's delete slot at zero),
/// runs the destructor body (`00a3ca30`), then the sized delete of 0x20 bytes when bit 0 of `flags`
/// is set. Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let data = e.mem.u32(this.addr().wrapping_add(DATA));
    if data != 0
        && e.call(INTERLOCKED_DECREMENT, &args![data.wrapping_add(4)])
            .u32()
            == 0
    {
        e.vcall(data, SLOT_DELETE_THIS, &args![]);
    }
    e.call(KEY_BASED_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), OBJECT_SIZE)
        );
    }
    this
}

/// The constructor body `create_clone` and `create_object` share: the `NiBoolInterpolator`
/// constructor with no data, the class's vtable, previous index 0 and previous value 0.
fn construct_in(e: &mut Engine, object: u32) {
    typed_call!(
        FAMILY,
        0x00a5_3280,
        bool_interp::construct_with_data(e, Ptr::new(object), 0)
    );
    e.mem.set_u32(object, VTABLE);
    e.mem.set_u32(object.wrapping_add(PREVIOUS_INDEX), 0);
    e.mem.set_u8(object.wrapping_add(PREVIOUS_VALUE), 0);
}

// Typed from 00a52f80
/// `NiBoolTimelineInterpolator::CreateClone` (Xbox PDB; `thiscall`, one word: the cloning
/// process): allocates 0x20 bytes and, when that succeeds, constructs it (as [`construct_in`]) and
/// runs the `NiBoolInterpolator` member copy (`00a53480`) into it; answers it. When the allocation
/// fails the member copy still runs, into address 0, and 0 is answered.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: u32) -> Ptr {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, OBJECT_SIZE)
    );
    if object == 0 {
        typed_call!(
            FAMILY,
            0x00a5_3480,
            bool_interp::copy_members(e, this, Ptr::NULL, cloning)
        );
        return Ptr::NULL;
    }
    construct_in(e, object);
    typed_call!(
        FAMILY,
        0x00a5_3480,
        bool_interp::copy_members(e, this, Ptr::new(object), cloning)
    );
    Ptr::new(object)
}

// Typed from 00a52fe0
/// `NiBoolTimelineInterpolator::CreateObject` (the class's stream factory; Ghidra has no function
/// here): allocates 0x20 bytes and, when that succeeds, constructs it (as [`construct_in`]);
/// answers it, or 0.
pub fn create_object(e: &mut Engine) -> Ptr {
    let object = typed_call!(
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

// Typed from 00a53020
/// `NiBoolTimelineInterpolator::GetViewerStrings` (Xbox PDB; `thiscall`, one word: the strings
/// array): `NiBoolInterpolator::GetViewerStrings` (`00a536d0`), then the class name (the first
/// word of the `NiRTTI` record) appended: when the 16-bit size (+0xa) has reached the capacity
/// (+0x8) the array grows to the step (+0xe) plus the size first, then the string is stored at the
/// old size.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        FAMILY,
        0x00a5_36d0,
        bool_interp::get_viewer_strings(e, this, strings)
    );
    let class_name: u32 = e.global(RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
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
