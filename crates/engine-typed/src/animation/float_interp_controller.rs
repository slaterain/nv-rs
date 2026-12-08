//! `NiFloatInterpController`, the controller that drives one float interpolator: its pose
//! interpolator's creation (the target's float into a fresh `NiFloatInterpolator`) and
//! synchronisation (the target's float into the cast interpolator), and its viewer strings. Its
//! `GetRTTI` (`00a57660`) is [`super::rtti::ni_float_interp_controller_rtti`] and its `LoadBinary`
//! (`00a57c70`) [`super::forwarding::ni_float_interp_controller_load_binary`].
//!
//! Fields as the code reads them (Xbox PDB): `NiTimeController`'s target (+0x2c),
//! `NiSingleInterpController`'s interpolator (+0x34) and the controller's `GetTargetFloatValue`
//! virtual slot (+0xec). A `NiFloatInterpolator` is 0x18 bytes, its value at +0xc and its float
//! data at +0x10. The class's `NiRTTI` record is `011f4220`, the float interpolator's
//! `011f3738`.
//!
//! **Floats.** The target value is copied through the x87 (a load and a store quiet a signalling
//! NaN) into the interpolator: a copy, not arithmetic, so both threads' control words give the
//! same bits.

use super::{float_interpolator, single_interp_controller, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// The controller's `GetTargetFloatValue` slot.
const SLOT_GET_TARGET_FLOAT_VALUE: u32 = 0xec;
/// `00aa13e0` (cdecl, one word): allocates from the Ni allocator; a `NiFloatInterpolator`'s size.
const FLOAT_INTERPOLATOR_SIZE: u32 = 0x18;
/// `NiFloatInterpolator`'s `NiRTTI` record.
const FLOAT_INTERPOLATOR_RTTI: u32 = 0x011f_3738;
/// `00653290` (`thiscall` on an object, `RET 4`: an `NiRTTI` record): the object when it is of
/// that class (or derived), else 0.
const OBJECT_CAST: u32 = 0x0065_3290;
/// The class's `NiRTTI` record, `NiGetViewerString` (`00a7d330`) and the viewer-string array's
/// grow (`0096ad30`) and store (`0096ae90`).
const RTTI: u32 = 0x011f_4220;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;

// Typed from 00a575e0
/// `NiFloatInterpController::CreatePoseInterpolator` (Xbox PDB; `thiscall(this, index)`, `RET 4`,
/// the index unread): the controller's `GetTargetFloatValue` (slot +0xec) into a stack float,
/// then a 0x18-byte `NiFloatInterpolator` holding it (its constructor, the float copied through
/// the x87). Answers the constructor's result, 0 when the allocation fails.
pub fn create_pose_interpolator(e: &mut Engine, this: Ptr, _index: u32) -> Ptr {
    e.with_stack(4, |e, value| {
        // The local is the word `PUSH ECX` reserved, holding `this`.
        e.mem.set_u32(value.addr(), this.addr());
        e.vcall(this.addr(), SLOT_GET_TARGET_FLOAT_VALUE, &args![value]);
        let block = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, FLOAT_INTERPOLATOR_SIZE)
        );
        if block == 0 {
            return Ptr::new(0);
        }
        let value = x87_quiet_bits(e.mem.u32(value.addr()));
        typed_call!(
            FAMILY,
            0x00a3_c390,
            float_interpolator::construct(e, Ptr::new(block), f32::from_bits(value))
        )
    })
}

// Typed from 00a57670
/// `NiFloatInterpController::SynchronizePoseInterpolator` (Xbox PDB; `thiscall(this,
/// interpolator, index)`, `RET 8`, the index unread): the interpolator cast to
/// `NiFloatInterpolator` (`00653290`; a null interpolator gives 0 without the call), the
/// controller's `GetTargetFloatValue` (slot +0xec) into the interpolator argument's own stack
/// word, then `SetPoseValue` of that float on the cast result (even when it is 0).
pub fn synchronize_pose_interpolator(e: &mut Engine, this: Ptr, interpolator: Ptr, _index: u32) {
    let cast = if interpolator.addr() == 0 {
        0
    } else {
        e.call(OBJECT_CAST, &args![interpolator, FLOAT_INTERPOLATOR_RTTI])
            .u32()
    };
    e.with_stack(4, |e, value| {
        e.mem.set_u32(value.addr(), interpolator.addr());
        e.vcall(this.addr(), SLOT_GET_TARGET_FLOAT_VALUE, &args![value]);
        let value = x87_quiet_bits(e.mem.u32(value.addr()));
        typed_call!(
            FAMILY,
            0x00a3_c500,
            float_interpolator::set_pose_value(e, Ptr::new(cast), f32::from_bits(value))
        );
    });
}

// Typed from 00a576c0
/// `NiFloatInterpController::GetViewerStrings` (Xbox PDB; `thiscall(this, strings)`):
/// `NiSingleInterpController::GetViewerStrings`, then the class name (the `NiRTTI` record's
/// first word through `NiGetViewerString`), appended (the array grown by its step when full)
/// through the argument's own stack word.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        FAMILY,
        0x00a3_90a0,
        single_interp_controller::get_viewer_strings(e, this, strings)
    );
    let strings = strings.addr();
    let name = e.mem.u32(RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![name]).u32();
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
