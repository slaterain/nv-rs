//! `NiPoint3InterpController`: the controller that drives one point3 interpolator. This module has
//! its pose interpolator's creation (the target's point into a fresh `NiPoint3Interpolator`) and
//! synchronisation (the target's point into the cast interpolator), and its viewer strings. Its
//! `GetRTTI` (`00a57ca0`) is [`super::rtti`]'s.
//!
//! Fields as the code reads them (Xbox PDB): `NiTimeController`'s target (+0x2c) and the
//! controller's `GetTargetPoint3Value` virtual slot (+0xec). A `NiPoint3Interpolator` is 0x20
//! bytes. The class's `NiRTTI` record is `011f4238`, the point3 interpolator's `011f3f70`.
//!
//! **Floats.** The target point is copied as words through the x87 stack (the interpolator's
//! constructor and `SetPoseValue` both take it by value): a copy, not arithmetic, so both threads'
//! control words give the same bits.

use super::{point3_interp, single_interp_controller, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// The controller's `GetTargetPoint3Value` slot.
const SLOT_GET_TARGET_POINT_VALUE: u32 = 0xec;
/// `00aa13e0` (`cdecl`, one word): allocates from the Ni allocator; a `NiPoint3Interpolator`'s size.
const POINT3_INTERPOLATOR_SIZE: u32 = 0x20;
/// `NiPoint3Interpolator`'s `NiRTTI` record.
const POINT3_INTERPOLATOR_RTTI: u32 = 0x011f_3f70;
/// `00653290` (`thiscall` on an object, `RET 4`: an `NiRTTI` record): the object when it is of
/// that class (or derived), else 0.
const OBJECT_CAST: u32 = 0x0065_3290;
/// The class's `NiRTTI` record, `NiGetViewerString` (`00a7d330`) and the viewer-string array's
/// grow (`0096ad30`) and store (`0096ae90`).
const RTTI: u32 = 0x011f_4238;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;

/// Appends `text` to the viewer-string array at `strings`: grown by its step when full, then
/// stored at the old size through a stack word holding it.
fn push_viewer_string(e: &mut Engine, strings: u32, text: u32) {
    let size = u32::from(e.mem.u16(strings.wrapping_add(0xa)));
    if size >= u32::from(e.mem.u16(strings.wrapping_add(8))) {
        let step = u32::from(e.mem.u16(strings.wrapping_add(0xe)));
        e.call(STRINGS_GROW, &args![strings, step.wrapping_add(size)]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![strings, size, slot]);
    });
}

// Typed from 00a57c20
/// `NiPoint3InterpController::CreatePoseInterpolator` (Xbox PDB; `thiscall`, the index it does
/// not read, `RET 4`): the target's point (this controller's slot +0xec into a local), then a
/// 0x20-byte `NiPoint3Interpolator` made with it (`00a49650`), or null when the allocation fails.
pub fn create_pose_interpolator(e: &mut Engine, this: Ptr, _index: u32) -> Ptr {
    e.with_stack(0xc, |e, point| {
        e.vcall(this.addr(), SLOT_GET_TARGET_POINT_VALUE, &args![point]);
        let block = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, POINT3_INTERPOLATOR_SIZE)
        );
        if block == 0 {
            return Ptr::new(0);
        }
        let at = point.addr();
        let (x, y, z) = (e.mem.u32(at), e.mem.u32(at + 4), e.mem.u32(at + 8));
        typed_call!(
            FAMILY,
            0x00a4_9650,
            point3_interp::construct_with_value(e, Ptr::new(block), x, y, z)
        )
    })
}

// Typed from 00a57cb0
/// `NiPoint3InterpController::SynchronizePoseInterpolator` (Xbox PDB; `thiscall`, (the
/// interpolator, an index it does not read), `RET 8`): the interpolator cast to
/// `NiPoint3Interpolator` (`00653290`; null stays null), the target's point (slot +0xec into a
/// local), and that interpolator's `SetPoseValue` with it (run on the cast's answer, null or not).
pub fn synchronize_pose_interpolator(e: &mut Engine, this: Ptr, interpolator: Ptr, _index: u32) {
    let pose = if interpolator.addr() == 0 {
        0
    } else {
        e.call(OBJECT_CAST, &args![interpolator, POINT3_INTERPOLATOR_RTTI])
            .u32()
    };
    e.with_stack(0xc, |e, point| {
        e.vcall(this.addr(), SLOT_GET_TARGET_POINT_VALUE, &args![point]);
        let at = point.addr();
        let (x, y, z) = (e.mem.u32(at), e.mem.u32(at + 4), e.mem.u32(at + 8));
        typed_call!(
            FAMILY,
            0x00a4_94b0,
            point3_interp::set_pose_value(e, Ptr::new(pose), x, y, z)
        );
    });
}

// Typed from 00a57d10
/// `NiPoint3InterpController::GetViewerStrings` (Xbox PDB): runs the parent class's
/// `GetViewerStrings` (`00a390a0`) on `strings`, then appends the class name (the first word of
/// the `NiRTTI` record at `011f4238`, passed through `NiGetViewerString`).
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        FAMILY,
        0x00a3_90a0,
        single_interp_controller::get_viewer_strings(e, this, strings)
    );
    let class_name = e.global::<u32>(RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    push_viewer_string(e, strings.addr(), text);
}
