//! The bool interpolation controller (the Xbox PDB's `NiBoolInterpController` source unit): the
//! constructor body that sets up its `NiSingleInterpController` base, the pose interpolator's
//! creation and synchronisation, and the viewer strings.
//!
//! Fields as the code reads them (Xbox PDB, the same offsets on PC): `NiTimeController`'s target
//! (+0x2c) and `NiSingleInterpController`'s `m_spInterpolator` (+0x34). The class is 0x38 bytes.
//!
//! **Floats.** No float is loaded or stored: the only float words are the target value the
//! interpolator's slot hands over and the bool it becomes, both plain words.

use super::{single_interp_controller, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// The class's `NiRTTI` record.
const RTTI: u32 = 0x011f_4228;
/// The `NiSingleInterpController` vtable.
const SINGLE_INTERP_CONTROLLER_VTABLE: u32 = 0x0109_6bd4;
/// `NiInterpController`'s base constructor (`00a2f8c0`, `thiscall`, no words).
const INTERP_CONTROLLER_CONSTRUCT: u32 = 0x00a2_f8c0;
/// The game's `operator new` (`00aa13e0`, cdecl, the size) and the bool interpolator's size.
const BOOL_INTERPOLATOR_SIZE: u32 = 0x18;
/// `NiBoolInterpolator::ms_RTTI` (`011f404c`) and the class cast (`00653290`: the object when it
/// is of the class, else null).
const NI_BOOL_INTERPOLATOR_RTTI: u32 = 0x011f_404c;
const DYNAMIC_CAST: u32 = 0x0065_3290;
/// `NiBoolInterpolator::NiBoolInterpolator(bool)` (`00a532d0`) and `SetPoseValue` (`00a531a0`),
/// the animation family's.
const BOOL_INTERPOLATOR_CONSTRUCT: u32 = 0x00a5_32d0;
const BOOL_INTERPOLATOR_SET_POSE_VALUE: u32 = 0x00a5_31a0;
/// `NiGetViewerString` (`00a7d330`, cdecl, one word) and the viewer-string array's grow
/// (`0096ad30`) and store (`0096ae90`).
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
/// The fields read here.
const TARGET_VALUE_SLOT: u32 = 0xec;
const INTERPOLATOR: u32 = 0x34;

// Typed from 00a38e00
/// Unnamed in the engine map (the Xbox PDB gives `NiBoolInterpController::CopyMembers`, folded
/// code; by the vtable it stores, the `NiSingleInterpController` constructor body; `thiscall`, no
/// stack words): `NiInterpController`'s constructor (`00a2f8c0`), the
/// `NiSingleInterpController` vtable and a null interpolator (+0x34). Answers `this`.
pub fn fn_00a38e00(e: &mut Engine, this: Ptr) -> u32 {
    e.call(INTERP_CONTROLLER_CONSTRUCT, &args![this]);
    e.mem.set_u32(this.addr(), SINGLE_INTERP_CONTROLLER_VTABLE);
    e.mem.set_u32(this.addr().wrapping_add(INTERPOLATOR), 0);
    this.addr()
}

// Typed from 00a57710
/// `NiBoolInterpController::CreatePoseInterpolator` (Xbox PDB; `thiscall`, one word it does not
/// read, `RET 4`): the target value from `this` (slot +0xEC with the address of a stack word that
/// starts out holding `this`, as the exe's `PUSH ECX` leaves it; the slot writes only the low
/// byte), then a 0x18-byte `NiBoolInterpolator` built with that whole word, or null when
/// `operator new` fails.
///
/// The constructor is called by address: its Rust form takes only the value's byte, which is all
/// it reads, but the exe pushes the whole stack word and the differential test compares the
/// words of each call.
pub fn create_pose_interpolator(e: &mut Engine, this: Ptr, _unused_1: u32) -> Ptr {
    e.with_stack(4, |e, value| {
        let value = value.addr();
        e.mem.set_u32(value, this.addr());
        e.vcall(this.addr(), TARGET_VALUE_SLOT, &args![value]);
        let block = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, BOOL_INTERPOLATOR_SIZE)
        );
        if block == 0 {
            return Ptr::NULL;
        }
        let word = e.mem.u32(value);
        Ptr::new(
            e.call(BOOL_INTERPOLATOR_CONSTRUCT, &args![block, word])
                .u32(),
        )
    })
}

// Typed from 00a577c0
/// `NiBoolInterpController::SynchronizePoseInterpolator` (Xbox PDB; `thiscall`, two words,
/// `RET 8`, the second not read): the interpolator as a `NiBoolInterpolator` (`00653290` with
/// its `NiRTTI`; null stays null), the target's value from `this` (slot +0xEC given the address
/// of the interpolator's own word, which starts out holding the interpolator), and that whole
/// word handed to the cast interpolator's `SetPoseValue` (`00a531a0`).
///
/// As in [`create_pose_interpolator`], `SetPoseValue` is called by address: its Rust form takes
/// only the value's byte, but the exe pushes the whole stack word.
pub fn synchronize_pose_interpolator(e: &mut Engine, this: Ptr, interpolator: Ptr, _unused_2: u32) {
    let cast = if interpolator.addr() == 0 {
        0
    } else {
        e.call(
            DYNAMIC_CAST,
            &args![interpolator, NI_BOOL_INTERPOLATOR_RTTI],
        )
        .u32()
    };
    let value = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), interpolator.addr());
        e.vcall(this.addr(), TARGET_VALUE_SLOT, &args![slot]);
        e.mem.u32(slot.addr())
    });
    e.call(BOOL_INTERPOLATOR_SET_POSE_VALUE, &args![cast, value]);
}

// Typed from 00a57800
/// `NiBoolInterpController::GetViewerStrings` (Xbox PDB; `thiscall`, one word: the strings
/// array): `NiSingleInterpController::GetViewerStrings` (`00a390a0`), then the class name (the
/// first word of the `NiRTTI` record) appended: when the 16-bit size (+0xA) has reached the
/// capacity (+0x8) the array grows to the step (+0xE) plus the size first, then the string is
/// stored at the old size (through the stack word holding it).
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        FAMILY,
        0x00a3_90a0,
        single_interp_controller::get_viewer_strings(e, this, strings)
    );
    let class_name = e.mem.u32(RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    let at = strings.addr();
    let size = u32::from(e.mem.u16(at.wrapping_add(0xa)));
    if size >= u32::from(e.mem.u16(at.wrapping_add(8))) {
        let step = u32::from(e.mem.u16(at.wrapping_add(0xe)));
        e.call(STRINGS_GROW, &args![strings, step.wrapping_add(size)]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![strings, size, slot]);
    });
}
