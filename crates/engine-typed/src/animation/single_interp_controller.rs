//! `NiSingleInterpController`: the `NiInterpController` base of the controllers that drive one
//! interpolator. Its interpolator accessors, the inlined `NiPointer` assignment behind them, the
//! process-clone and binary-load overrides that pass the interpolator along, and the target-type,
//! time-range, stream, equality and viewer-string overrides.
//!
//! Fields as the code reads them (Xbox PDB, the same offsets on PC): `NiTimeController`'s flags
//! (+8), low and high key times (+0x14, +0x18), target (+0x2c) and `NiSingleInterpController`'s
//! `m_spInterpolator` (+0x34).
//!
//! **Floats.** The only float words are copied through the x87 (`GuaranteeTimeRange`'s two
//! times), so [`x87_quiet_bits`] does the quieting; there is no arithmetic to round at a
//! thread's precision.

use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, Engine};

/// `NiTimeController`'s fields read here, and `NiSingleInterpController`'s interpolator.
const FLAGS: u32 = 0x8;
const LOW_KEY_TIME: u32 = 0x14;
const HIGH_KEY_TIME: u32 = 0x18;
const TARGET: u32 = 0x2c;
const INTERPOLATOR: u32 = 0x34;
/// `NiStream::m_uiNifFileVersion` (+0xD8): from 10.1.0.104 (`0x0a010068`) the interpolator link
/// is read.
const STREAM_FILE_VERSION: u32 = 0xd8;
const VERSION_10_1_0_104: u32 = 0x0a01_0068;
/// The 16-bit "invalid index" answer (`01096320`).
const INVALID_INDEX: u32 = 0x0109_6320;
/// The class's `NiRTTI` record.
const RTTI: u32 = 0x011f_3714;
/// Virtual slots: `NiRefObject::DeleteThis` (+4), `NiObject::RegisterStreamables` (+0x54),
/// `NiObject::IsEqual` (+0x5c), `NiInterpolator::GetViewerStrings` (+0x60),
/// `NiInterpolator::ProcessClone` (+0x68), `GetActiveTimeRange` (+0xc0), `GuaranteeTimeRange`
/// (+0xc4), `NiStream::SaveLinkID` (+0x30) and `TargetIsRequiredType` (+0xe8).
const SLOT_DELETE_THIS: u32 = 0x04;
const SLOT_SAVE_LINK_ID: u32 = 0x30;
const SLOT_REGISTER_STREAMABLES: u32 = 0x54;
const SLOT_IS_EQUAL: u32 = 0x5c;
const SLOT_GET_VIEWER_STRINGS: u32 = 0x60;
const SLOT_PROCESS_CLONE: u32 = 0x68;
const SLOT_GET_ACTIVE_TIME_RANGE: u32 = 0xc0;
const SLOT_GUARANTEE_TIME_RANGE: u32 = 0xc4;
const SLOT_TARGET_IS_REQUIRED_TYPE: u32 = 0xe8;
/// `InterlockedIncrement` / `InterlockedDecrement` (import slots).
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// `NiTimeController::ProcessClone` (`00a6d0c0`), `NiInterpController`'s `LoadBinary`
/// (`00a2f910`), `ResetTimeExtrema` (`00a2f8f0`), `RegisterStreamables` (`00a2f8b0`),
/// `SaveBinary` (`00c27120`), `IsEqual` (`00c283f0`) and `GetViewerStrings` (`00a2f980`);
/// `NiStream::ResolveLinkID` (`00a64620`); `NiGetViewerString` (`00a7d330`) and the viewer-string
/// array's `SetSize` (`0096ad30`) and `SetAt` (`0096ae90`).
const TIME_CONTROLLER_PROCESS_CLONE: u32 = 0x00a6_d0c0;
const INTERP_CONTROLLER_LOAD_BINARY: u32 = 0x00a2_f910;
const INTERP_CONTROLLER_RESET_TIME_EXTREMA: u32 = 0x00a2_f8f0;
const INTERP_CONTROLLER_REGISTER_STREAMABLES: u32 = 0x00a2_f8b0;
const INTERP_CONTROLLER_SAVE_BINARY: u32 = 0x00c2_7120;
const INTERP_CONTROLLER_IS_EQUAL: u32 = 0x00c2_83f0;
const INTERP_CONTROLLER_GET_VIEWER_STRINGS: u32 = 0x00a2_f980;
const STREAM_RESOLVE_LINK_ID: u32 = 0x00a6_4620;
const GET_VIEWER_STRING: u32 = 0x00a7_d330;
const VIEWER_STRINGS_GROW: u32 = 0x0096_ad30;
const VIEWER_STRINGS_SET_AT: u32 = 0x0096_ae90;

/// Releases a reference-counted object: `InterlockedDecrement` of its count at `+4` and, when it
/// reaches zero, its `DeleteThis` (slot +4).
fn release(e: &mut Engine, object: u32) {
    if e.call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .u32()
        == 0
    {
        e.vcall(object, SLOT_DELETE_THIS, &args![]);
    }
}

/// The inlined `NiPointer` assignment of `object` to the slot at `address`: when it differs, the
/// old one released and the new stored and counted up.
fn assign_pointer(e: &mut Engine, address: u32, object: u32) {
    let old = e.mem.u32(address);
    if old == object {
        return;
    }
    if old != 0 {
        release(e, old);
    }
    e.mem.set_u32(address, object);
    if object != 0 {
        e.call(INTERLOCKED_INCREMENT, &args![object.wrapping_add(4)]);
    }
}

/// Appends `text` to the viewer-string array at `strings`: grown by its step when full, then
/// stored at the old size. The string's word is the array argument's own stack slot.
fn append_viewer_string(e: &mut Engine, strings: u32, text: u32) {
    let size = u32::from(e.mem.u16(strings.wrapping_add(0xa)));
    if size >= u32::from(e.mem.u16(strings.wrapping_add(8))) {
        let step = u32::from(e.mem.u16(strings.wrapping_add(0xe)));
        e.call(
            VIEWER_STRINGS_GROW,
            &args![strings, step.wrapping_add(size)],
        );
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(VIEWER_STRINGS_SET_AT, &args![strings, size, slot]);
    });
}

// Typed from 00a38e30
/// `NiSingleInterpController::GetInterpolator` (Xbox PDB; the index is not read): `m_spInterpolator`.
pub fn get_interpolator(e: &mut Engine, this: Ptr, _index: u32) -> Ptr {
    Ptr::new(e.mem.u32(this.addr().wrapping_add(INTERPOLATOR)))
}

// Typed from 00a38e40
/// `NiSingleInterpController::SetInterpolator` (Xbox PDB; the index is not read): assigns
/// `m_spInterpolator` ([`assign_pointer`]).
pub fn set_interpolator(e: &mut Engine, this: Ptr, interpolator: Ptr, _index: u32) {
    assign_pointer(
        e,
        this.addr().wrapping_add(INTERPOLATOR),
        interpolator.addr(),
    );
}

// Typed from 00a38f50
/// `NiSingleInterpController::ProcessClone` (Xbox PDB; one stack word): `NiTimeController::
/// ProcessClone`, then the interpolator's own `ProcessClone` (slot +0x68) with the process when
/// there is one.
pub fn process_clone(e: &mut Engine, this: Ptr, process: Ptr) {
    e.call(
        TIME_CONTROLLER_PROCESS_CLONE,
        &args![this.addr(), process.addr()],
    );
    let interpolator = e.mem.u32(this.addr().wrapping_add(INTERPOLATOR));
    if interpolator != 0 {
        e.vcall(interpolator, SLOT_PROCESS_CLONE, &args![process.addr()]);
    }
}

// Typed from 00a38f80
/// `NiSingleInterpController::LoadBinary` (Xbox PDB; one stack word): `NiInterpController::
/// LoadBinary`, then, for a file of version 10.1.0.104 or later, the interpolator link
/// (`NiStream::ResolveLinkID`) assigned to `m_spInterpolator`.
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(
        INTERP_CONTROLLER_LOAD_BINARY,
        &args![this.addr(), stream.addr()],
    );
    if e.mem.u32(stream.addr().wrapping_add(STREAM_FILE_VERSION)) < VERSION_10_1_0_104 {
        return;
    }
    let linked = e.call(STREAM_RESOLVE_LINK_ID, &args![stream.addr()]).u32();
    assign_pointer(e, this.addr().wrapping_add(INTERPOLATOR), linked);
}

// Typed from 00a39080
/// `NiSingleInterpController::GetInterpolatorIndexFx` (Xbox PDB; the address of a fixed string):
/// 0 when the target's name (+8 of +0x2C) is that string, else the 16-bit value at `01096320`.
pub fn get_interpolator_index_fx(e: &mut Engine, this: Ptr, name: Ptr) -> u16 {
    let target = e.mem.u32(this.addr().wrapping_add(TARGET));
    if e.mem.u32(target.wrapping_add(0x8)) == e.mem.u32(name.addr()) {
        return 0;
    }
    e.mem.u16(INVALID_INDEX)
}

// Typed from 00a38df0
/// `NiSingleInterpController::TargetIsRequiredType` (Xbox PDB; no stack word): this controller's
/// own slot +0xE8 run on its target, answering what that slot answers.
pub fn target_is_required_type(e: &mut Engine, this: Ptr) -> u32 {
    let target = e.mem.u32(this.addr().wrapping_add(TARGET));
    e.vcall(this.addr(), SLOT_TARGET_IS_REQUIRED_TYPE, &args![target])
        .u32()
}

// Typed from 00a38e90
/// `NiSingleInterpController::GuaranteeTimeRange` (Xbox PDB; the start and end times): with an
/// interpolator, its `GuaranteeTimeRange` (slot +0xC4) on the two times (quieted through the
/// x87).
pub fn guarantee_time_range(e: &mut Engine, this: Ptr, start: f32, end: f32) {
    let interpolator = e.mem.u32(this.addr().wrapping_add(INTERPOLATOR));
    if interpolator != 0 {
        e.vcall(
            interpolator,
            SLOT_GUARANTEE_TIME_RANGE,
            &args![
                x87_quiet_bits(start.to_bits()),
                x87_quiet_bits(end.to_bits())
            ],
        );
    }
}

// Typed from 00a38ec0
/// `NiSingleInterpController::ResetTimeExtrema` (Xbox PDB): unless flag bit 5 is set,
/// `NiInterpController::ResetTimeExtrema` and, with an interpolator, its `GetActiveTimeRange`
/// (slot +0xC0) into the low and high key times (+0x14, +0x18).
pub fn reset_time_extrema(e: &mut Engine, this: Ptr) {
    let object = this.addr();
    if (e.mem.u8(object.wrapping_add(FLAGS)) >> 5) & 1 != 0 {
        return;
    }
    e.call(INTERP_CONTROLLER_RESET_TIME_EXTREMA, &args![this]);
    let interpolator = e.mem.u32(object.wrapping_add(INTERPOLATOR));
    if interpolator != 0 {
        e.vcall(
            interpolator,
            SLOT_GET_ACTIVE_TIME_RANGE,
            &args![
                object.wrapping_add(LOW_KEY_TIME),
                object.wrapping_add(HIGH_KEY_TIME)
            ],
        );
    }
}

// Typed from 00a38fe0
/// `NiSingleInterpController::RegisterStreamables` (Xbox PDB; the stream): false when
/// `NiInterpController::RegisterStreamables` says so; otherwise the interpolator's own (slot
/// +0x54) when there is one, and true.
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    if !e
        .call(
            INTERP_CONTROLLER_REGISTER_STREAMABLES,
            &args![this.addr(), stream.addr()],
        )
        .bool()
    {
        return false;
    }
    let interpolator = e.mem.u32(this.addr().wrapping_add(INTERPOLATOR));
    if interpolator != 0 {
        e.vcall(
            interpolator,
            SLOT_REGISTER_STREAMABLES,
            &args![stream.addr()],
        );
    }
    true
}

// Typed from 00a39010
/// `NiSingleInterpController::SaveBinary` (Xbox PDB; the stream): `NiInterpController::
/// SaveBinary`, then the stream's link ID of the interpolator (its `SaveLinkID`, slot +0x30).
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(
        INTERP_CONTROLLER_SAVE_BINARY,
        &args![this.addr(), stream.addr()],
    );
    let interpolator = e.mem.u32(this.addr().wrapping_add(INTERPOLATOR));
    e.vcall(stream.addr(), SLOT_SAVE_LINK_ID, &args![interpolator]);
}

// Typed from 00a39030
/// `NiSingleInterpController::IsEqual` (Xbox PDB; the other object): false unless
/// `NiInterpController::IsEqual` holds and both have an interpolator or neither does; with both,
/// the interpolators' own `IsEqual` (slot +0x5C) decides.
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !e
        .call(
            INTERP_CONTROLLER_IS_EQUAL,
            &args![this.addr(), other.addr()],
        )
        .bool()
    {
        return false;
    }
    let own = e.mem.u32(this.addr().wrapping_add(INTERPOLATOR));
    let theirs = e.mem.u32(other.addr().wrapping_add(INTERPOLATOR));
    if (own == 0) != (theirs == 0) {
        return false;
    }
    if own == 0 {
        return true;
    }
    e.vcall(own, SLOT_IS_EQUAL, &args![theirs]).bool()
}

// Typed from 00a390a0
/// `NiSingleInterpController::GetViewerStrings` (Xbox PDB; the viewer-string array):
/// `NiInterpController::GetViewerStrings`, the class name (the first word of the `NiRTTI` record
/// at `011f3714`, through `NiGetViewerString`) appended ([`append_viewer_string`]), then the
/// interpolator's own `GetViewerStrings` (slot +0x60) when there is one.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(
        INTERP_CONTROLLER_GET_VIEWER_STRINGS,
        &args![this.addr(), strings.addr()],
    );
    let class_name = e.mem.u32(RTTI);
    let text = e.call(GET_VIEWER_STRING, &args![class_name]).u32();
    append_viewer_string(e, strings.addr(), text);
    let interpolator = e.mem.u32(this.addr().wrapping_add(INTERPOLATOR));
    if interpolator != 0 {
        e.vcall(
            interpolator,
            SLOT_GET_VIEWER_STRINGS,
            &args![strings.addr()],
        );
    }
}
