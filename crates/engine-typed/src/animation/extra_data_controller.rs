//! `NiExtraDataController`: the base controller of the extra-data controllers. Its
//! constructor and destructor, its target's extra-data lookup and the value member it keeps, the
//! stream and clone hooks, the target type test and the viewer strings; `GetRTTI` is the
//! [`rtti`](super::rtti) module's (`00a57290`).
//!
//! Fields as the code reads them (Xbox PDB, the same offsets on PC): `NiTimeController`'s target
//! (+0x2c); `NiSingleInterpController`'s interpolator (+0x34); `NiExtraDataController`'s
//! extra-data name (`NiFixedString` handle, +0x38) and extra data (+0x3c). Its vtable is
//! `0109aa14`.
//!
//! The family runs on main and on the AI threads. No float arithmetic happens here: words are
//! copied and pointers compared, so both threads' x87 precision gives the same results.

use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

/// `NiTimeController`'s target, `NiSingleInterpController`'s interpolator and
/// `NiExtraDataController`'s extra-data name and extra data.
const TARGET: u32 = 0x2c;
const INTERPOLATOR: u32 = 0x34;
const EXTRA_DATA_NAME: u32 = 0x38;
const EXTRA_DATA: u32 = 0x3c;

/// The class's vtable, its `NiRTTI` record and the pooled empty `NiFixedString` handle
/// (`0109b220`, never counted).
const VTABLE: u32 = 0x0109_aa14;
const RTTI: u32 = 0x011f_4218;
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;

/// The base class's constructor (`00a38e00`) and destructor (`00a6d290`), `ProcessClone`
/// (`00a38f50`), `RegisterStreamables` (`00a38fe0`), `IsEqual` (`00a39030`), `GetViewerStrings`
/// (`00a390a0`) and `SetTarget` (`00a6d450`); `PostLinkObject` is `00a89af0`. All `thiscall`.
const BASE_CONSTRUCTOR: u32 = 0x00a3_8e00;
const BASE_DESTRUCTOR: u32 = 0x00a6_d290;
const BASE_PROCESS_CLONE: u32 = 0x00a3_8f50;
const BASE_REGISTER_STREAMABLES: u32 = 0x00a3_8fe0;
const BASE_IS_EQUAL: u32 = 0x00a3_9030;
const BASE_GET_VIEWER_STRINGS: u32 = 0x00a3_90a0;
const BASE_SET_TARGET: u32 = 0x00a6_d450;
const BASE_POST_LINK_OBJECT: u32 = 0x00a8_9af0;

/// `NiObjectNET::GetExtraData` (`00a5bdd0`; `thiscall` on the target: address of the name).
const GET_EXTRA_DATA: u32 = 0x00a5_bdd0;
/// The cloning process's map lookup (`00a53c30`; `thiscall` on the map: key, address of the
/// result word; answers whether the key was found).
const CLONE_MAP_LOOKUP: u32 = 0x00a5_3c30;
/// `NiPointer` assignment (`0066b0d0`; `thiscall` on the pointer: the new object).
const POINTER_ASSIGN: u32 = 0x0066_b0d0;
/// `00a62660` (`thiscall` on an extra data object): the address of its name handle.
const EXTRA_DATA_NAME_ADDRESS: u32 = 0x00a6_2660;
/// `InterlockedIncrement` and `InterlockedDecrement` (import slots).
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

/// `NiObjectNET`'s extra-data array (Xbox PDB `m_ppkExtra` +0x10, its 16-bit count
/// `m_usExtraDataSize` +0x14; PC offsets as the code uses them) and its `NiRTTI` record
/// (`011f4304`).
const OBJECT_EXTRA_DATA: u32 = 0x10;
const OBJECT_EXTRA_DATA_COUNT: u32 = 0x14;
const NI_OBJECT_NET_RTTI: u32 = 0x011f_4304;

/// Virtual slots (Xbox PDB names): `NiObject::GetRTTI` +0x08, `NiObject::IsEqual` +0x5C,
/// `NiRefObject::DeleteThis` +0x04 and `NiStream::RegisterFixedString` +0x20.
const SLOT_GET_RTTI: u32 = 0x08;
const SLOT_IS_EQUAL: u32 = 0x5c;
const SLOT_DELETE_THIS: u32 = 0x04;
const SLOT_REGISTER_FIXED_STRING: u32 = 0x20;

/// `NiGetViewerString` (`00a7d330`, `cdecl`: the class name) and
/// `NiGetViewerString_ov11` (`00a7d5e0`, `cdecl`: label, fixed string); the viewer-string
/// array's grow (`0096ad30`) and store (`0096ae90`).
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_FIXED: u32 = 0x00a7_d5e0;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
/// `"Extra Data Name"`.
const LABEL_EXTRA_DATA_NAME: u32 = 0x0109_ab00;

/// The inline `NiPointer` release: `InterlockedDecrement` of the count at `+4` and, when it
/// reaches zero, the object's `DeleteThis` (virtual slot 4).
fn release(e: &mut Engine, object: u32) {
    if e.call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .u32()
        == 0
    {
        e.vcall(object, SLOT_DELETE_THIS, &args![]);
    }
}

/// Appends `text` to the viewer-string array at `strings` (grown by its step when full),
/// through a stack word holding it.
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

// Typed from 00a57100
/// `NiExtraDataController::RegisterStreamables` (Xbox PDB; `thiscall(this, stream) -> bool`):
/// false when the base `RegisterStreamables` answers false; otherwise the stream's
/// `RegisterFixedString` (slot +0x20) of the extra data name, and true.
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    if !e
        .call(BASE_REGISTER_STREAMABLES, &args![this, stream])
        .bool()
    {
        return false;
    }
    let name = this.addr().wrapping_add(EXTRA_DATA_NAME);
    e.vcall(stream.addr(), SLOT_REGISTER_FIXED_STRING, &args![name]);
    true
}

// Typed from 00a57150
/// `NiExtraDataController::ProcessClone` (Xbox PDB; `thiscall(this, cloning process)`,
/// `RET 4`): the base `ProcessClone`, then this controller's clone looked up in the cloning
/// process's map (`00a53c30`; the result goes into the argument's own word, which keeps the
/// cloning process when nothing is found). When this controller and the clone both have a
/// target, the clone of the extra data is looked up the same way and assigned to the clone's
/// extra data pointer (`0066b0d0`).
pub fn process_clone(e: &mut Engine, this: Ptr, cloning: Ptr) {
    e.call(BASE_PROCESS_CLONE, &args![this, cloning]);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), cloning.addr());
        let map = e.mem.u32(cloning.addr());
        e.call(CLONE_MAP_LOOKUP, &args![map, this, slot]);
        if e.mem.u32(this.addr().wrapping_add(TARGET)) == 0 {
            return;
        }
        let clone = e.mem.u32(slot.addr());
        // NiTimeController::m_pkTarget (Xbox PDB) +0x2C of the clone.
        if e.mem.u32(clone.wrapping_add(TARGET)) == 0 {
            return;
        }
        let extra = e.mem.u32(this.addr().wrapping_add(EXTRA_DATA));
        let map = e.mem.u32(cloning.addr());
        e.call(CLONE_MAP_LOOKUP, &args![map, extra, slot]);
        let found = e.mem.u32(slot.addr());
        e.call(
            POINTER_ASSIGN,
            &args![clone.wrapping_add(EXTRA_DATA), found],
        );
    });
}

// Typed from 00a571e0
/// `NiExtraDataController::IsEqual` (Xbox PDB; `thiscall(this, other) -> bool`): the base
/// `IsEqual`, either both without extra data or both with extra data the first's `IsEqual`
/// (slot +0x5C) finds equal, and the same extra data name handle.
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !e.call(BASE_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    let at = this.addr();
    let other_at = other.addr();
    let extra = e.mem.u32(at.wrapping_add(EXTRA_DATA));
    let other_extra = e.mem.u32(other_at.wrapping_add(EXTRA_DATA));
    if extra != 0 {
        if other_extra == 0 {
            return false;
        }
    } else if other_extra != 0 {
        return false;
    }
    if extra != 0 {
        let other_extra = e.mem.u32(other_at.wrapping_add(EXTRA_DATA));
        // Never null here (checked above).
        if other_extra != 0 && !e.vcall(extra, SLOT_IS_EQUAL, &args![other_extra]).bool() {
            return false;
        }
    }
    e.mem.u32(other_at.wrapping_add(EXTRA_DATA_NAME)) == e.mem.u32(at.wrapping_add(EXTRA_DATA_NAME))
}

// Typed from 00a57240
/// Unnamed in the engine map (`thiscall(this)`, plain `RET`): looks the extra data up on the
/// target by name (`NiObjectNET::GetExtraData`, `00a5bdd0`) and assigns it to the controller's
/// extra data pointer (the old one released, the new one counted, when they differ).
pub fn fn_00a57240(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    let target = e.mem.u32(at.wrapping_add(TARGET));
    let name = at.wrapping_add(EXTRA_DATA_NAME);
    let found = e.call(GET_EXTRA_DATA, &args![target, name]).u32();
    let old = e.mem.u32(at.wrapping_add(EXTRA_DATA));
    if old == found {
        return;
    }
    if old != 0 {
        release(e, old);
    }
    e.mem.set_u32(at.wrapping_add(EXTRA_DATA), found);
    if found != 0 {
        e.call(INTERLOCKED_INCREMENT, &args![found.wrapping_add(4)]);
    }
}

// Typed from 00a572a0
/// `NiExtraDataController`'s constructor (unnamed in the engine map; `thiscall(this)`, plain
/// `RET`): the base constructor (`00a38e00`), the class's vtable, the extra data name set to
/// the empty string's handle (`0109b220`, read, not counted) and no extra data. Answers `this`.
pub fn constructor(e: &mut Engine, this: Ptr) -> Ptr {
    let at = this.addr();
    e.call(BASE_CONSTRUCTOR, &args![this]);
    e.mem.set_u32(at, VTABLE);
    let empty = e.global::<u32>(EMPTY_FIXED_STRING);
    e.mem.set_u32(at.wrapping_add(EXTRA_DATA_NAME), empty);
    e.mem.set_u32(at.wrapping_add(EXTRA_DATA), 0);
    this
}

// Typed from 00a572d0
/// `NiExtraDataController`'s destructor (unnamed in the engine map; `thiscall(this)`): stores
/// the class's vtable, releases the extra data, the extra data name (unless it is the empty
/// string) and the interpolator (+0x34), then the base destructor (`00a6d290`, a jump).
pub fn destructor(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    e.mem.set_u32(at, VTABLE);
    let extra = e.mem.u32(at.wrapping_add(EXTRA_DATA));
    if extra != 0 {
        release(e, extra);
    }
    let name = e.mem.u32(at.wrapping_add(EXTRA_DATA_NAME));
    if name != e.global::<u32>(EMPTY_FIXED_STRING) {
        e.call(INTERLOCKED_DECREMENT, &args![name.wrapping_sub(8)]);
    }
    let interpolator = e.mem.u32(at.wrapping_add(INTERPOLATOR));
    if interpolator != 0 {
        release(e, interpolator);
    }
    e.call(BASE_DESTRUCTOR, &args![this]);
}

// Typed from 00a57330
/// `NiExtraDataController::SetTarget` (Xbox PDB; `thiscall(this, target)`): releases and
/// clears the extra data, runs `NiTimeController::SetTarget` (`00a6d450`), then, with a target,
/// looks the extra data up again ([`fn_00a57240`]).
pub fn set_target(e: &mut Engine, this: Ptr, target: Ptr) {
    let at = this.addr();
    let extra = e.mem.u32(at.wrapping_add(EXTRA_DATA));
    if extra != 0 {
        release(e, extra);
        e.mem.set_u32(at.wrapping_add(EXTRA_DATA), 0);
    }
    e.call(BASE_SET_TARGET, &args![this, target]);
    if e.mem.u32(at.wrapping_add(TARGET)) != 0 {
        fn_00a57240(e, this);
    }
}

// Typed from 00a57380
/// `NiExtraDataController::InterpTargetIsCorrectType` (Xbox PDB;
/// `thiscall(this, target) -> bool`): false for a null target, a target that is not an
/// `NiObjectNET` (its `GetRTTI` and the base records walked for `011f4304`) or a controller
/// whose extra data name is the empty string; otherwise whether one of the target's extra data
/// (the array at +0x10, 16-bit count at +0x14) has this name (the handle at the address
/// `00a62660` answers).
pub fn interp_target_is_correct_type(e: &mut Engine, this: Ptr, target: Ptr) -> bool {
    let target = target.addr();
    if target == 0 {
        return false;
    }
    let mut rtti = e.vcall(target, SLOT_GET_RTTI, &args![]).u32();
    loop {
        if rtti == 0 {
            return false;
        }
        if rtti == NI_OBJECT_NET_RTTI {
            break;
        }
        rtti = e.mem.u32(rtti.wrapping_add(4));
    }
    let name = e.mem.u32(this.addr().wrapping_add(EXTRA_DATA_NAME));
    if name == e.global::<u32>(EMPTY_FIXED_STRING) {
        return false;
    }
    let mut index = 0u32;
    if e.mem.u16(target.wrapping_add(OBJECT_EXTRA_DATA_COUNT)) == 0 {
        return false;
    }
    loop {
        let array = e.mem.u32(target.wrapping_add(OBJECT_EXTRA_DATA));
        let extra = e
            .mem
            .u32(array.wrapping_add((index & 0xffff).wrapping_mul(4)));
        let name_address = e.call(EXTRA_DATA_NAME_ADDRESS, &args![extra]).u32();
        if e.mem.u32(name_address) == name {
            return true;
        }
        index = index.wrapping_add(1);
        if index >= u32::from(e.mem.u16(target.wrapping_add(OBJECT_EXTRA_DATA_COUNT))) {
            return false;
        }
    }
}

// Typed from 00a57400
/// `NiExtraDataController::PostLinkObject` (Xbox PDB; `thiscall(this, stream)`, `RET 4`):
/// the base `PostLinkObject` (`00a89af0`), then, with a target, the extra data looked up again
/// ([`fn_00a57240`]).
pub fn post_link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(BASE_POST_LINK_OBJECT, &args![this, stream]);
    if e.mem.u32(this.addr().wrapping_add(TARGET)) != 0 {
        fn_00a57240(e, this);
    }
}

// Typed from 00a57420
/// `NiExtraDataController::GetViewerStrings` (Xbox PDB; `thiscall(this, strings)`): the base
/// `GetViewerStrings`, then the class name (the `NiRTTI` record's first word through
/// `NiGetViewerString`) and the extra data name
/// (`NiGetViewerString_ov11("Extra Data Name", name)`).
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let strings = strings.addr();
    e.call(BASE_GET_VIEWER_STRINGS, &args![this, strings]);
    let name = e.mem.u32(RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![name]).u32();
    add_viewer_string(e, strings, text);
    let extra_name = e.mem.u32(this.addr().wrapping_add(EXTRA_DATA_NAME));
    let text = e
        .call(
            NI_GET_VIEWER_STRING_FIXED,
            &args![LABEL_EXTRA_DATA_NAME, extra_name],
        )
        .u32();
    add_viewer_string(e, strings, text);
}
