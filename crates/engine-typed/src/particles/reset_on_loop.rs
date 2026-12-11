//! `NiPSysResetOnLoopCtlr`'s functions: the three stream thunks to the time controller's bodies, the
//! class's RTTI, its deleting destructor and clone, its `Update` (which flags the target when the
//! scaled time loops back), its target-type check and its viewer strings.
//!
//! **Floats.** The update only compares and copies floats; the comparisons are exact at either
//! precision and the copies are the x87's `FLD`/`FSTP` (a signalling NaN quieted), written as the
//! bit operation they are.

use super::shared::push_viewer_string;
use super::NiTimeController;
use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

/// `NiTimeController::m_uFlags` (+8)'s clearing mask: bits 1 and 2.
const CLEARED_FLAGS: u16 = 0xfff9;
/// `m_fLastScaledTime` (Xbox PDB), +0x34.
const LAST_SCALED_TIME: u32 = 0x34;
/// The class's `NiRTTI` record, its vtable, and `NiParticleSystem`'s RTTI record.
const RTTI: u32 = 0x0120_26a8;
const VTABLE: u32 = 0x010b_e8e4;
const PARTICLE_SYSTEM_RTTI: u32 = 0x0120_24e0;
/// `NiObject::GetRTTI` (vtable slot +8) and `NiRTTI::m_pkBaseRTTI` (+4).
const GET_RTTI_SLOT: u32 = 0x08;
const RTTI_BASE: u32 = 0x04;
/// The target's byte set when the time loops (+0xd8, as the PC code writes it).
const TARGET_RESET: u32 = 0xd8;
/// The `float` -FLT_MAX (`01015f5c`) a clone starts with, and the `double` the last time is
/// compared with (`010241b0`): no time yet.
const NO_TIME_FLOAT: u32 = 0x0101_5f5c;
const NO_TIME_DOUBLE: u32 = 0x0102_41b0;
/// The Ni allocation (`00aa13e0`), the time controller's constructor (`00a6d220`), member copy
/// (`00a6cfe0`), destructor body (`00a6d290`) and viewer strings (`00a6d830`), the sized delete
/// (`00aa1460`), `DontDoUpdate` (`00a36250`) and the class name reader (`00a7d330`).
const NI_NEW: u32 = 0x00aa_13e0;
const TIME_CONTROLLER_CONSTRUCTOR: u32 = 0x00a6_d220;
const TIME_CONTROLLER_COPY_MEMBERS: u32 = 0x00a6_cfe0;
const TIME_CONTROLLER_DESTRUCTOR: u32 = 0x00a6_d290;
const TIME_CONTROLLER_GET_VIEWER_STRINGS: u32 = 0x00a6_d830;
const SIZED_DELETE: u32 = 0x00aa_1460;
const DONT_DO_UPDATE: u32 = 0x00a3_6250;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;

// Typed from 00a2f8b0
/// `NiPSysResetOnLoopCtlr::RegisterStreamables`: a jump to `NiTimeController::RegisterStreamables`
/// (`00a6d0f0`) with the same words.
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    e.call(0x00a6_d0f0, &args![this, stream]).bool()
}

// Typed from 00c27120
/// `NiPSysResetOnLoopCtlr::SaveBinary`: a jump to `NiTimeController::SaveBinary` (`00a6d730`) with
/// the same words.
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(0x00a6_d730, &args![this, stream]);
}

// Typed from 00c283e0
/// `NiPSysResetOnLoopCtlr::LoadBinary`: a jump to `NiTimeController::LoadBinary` (`00a6d5e0`) with
/// the same words.
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(0x00a6_d5e0, &args![this, stream]);
}

// Typed from 00c283f0
/// `NiPSysResetOnLoopCtlr::IsEqual`: a jump to `NiTimeController::IsEqual` (`00a6cc80`) with the
/// same words.
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    e.call(0x00a6_cc80, &args![this, other]).bool()
}

// Typed from 00c28400
/// `NiPSysResetOnLoopCtlr::GetRTTI`: the class's `NiRTTI` record.
pub fn get_rtti(_e: &mut Engine) -> u32 {
    RTTI
}

// Typed from 00c28410
/// `NiPSysResetOnLoopCtlr::_scalar_deleting_destructor_`: the time controller's destructor body,
/// then, with bit 0 of `flags`, the sized delete of 0x38 bytes. Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(TIME_CONTROLLER_DESTRUCTOR, &args![this]);
    if flags & 1 != 0 {
        e.call(SIZED_DELETE, &args![this, 0x38u32]);
    }
    this
}

// Typed from 00c28430
/// `NiPSysResetOnLoopCtlr::CreateClone`: a 0x38-byte object through the time controller's
/// constructor, its last scaled time the quieted `float` at `01015f5c` and this class's vtable
/// (when the allocation fails, none of that), then the time controller's member copy into it
/// (which still runs for a null clone). Answers the clone.
pub fn create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    let block = e.call(NI_NEW, &args![0x38u32]).u32();
    if block != 0 {
        e.call(TIME_CONTROLLER_CONSTRUCTOR, &args![block]);
        let no_time = super::data::quiet(e.global::<u32>(NO_TIME_FLOAT));
        e.mem.set_u32(block + LAST_SCALED_TIME, no_time);
        e.mem.set_u32(block, VTABLE);
    }
    e.call(TIME_CONTROLLER_COPY_MEMBERS, &args![this, block, process]);
    Ptr::new(block)
}

// Typed from 00c28490
/// `NiPSysResetOnLoopCtlr::Update`: clears flag bits 1 and 2; with a target and when `DontDoUpdate`
/// (the quieted `time`) does not skip, the last scaled time becomes the scaled time if it is still
/// exactly the double `-FLT_MAX`; when the scaled time is below the last one (the animation
/// looped) the target's byte +0xd8 is set; then the last scaled time takes the scaled time.
pub fn update(e: &mut Engine, this: Ptr<NiTimeController>, time: Ptr) {
    let flags = e.get(this, NiTimeController::m_uFlags);
    e.set(this, NiTimeController::m_uFlags, flags & CLEARED_FLAGS);
    if e.get(this, NiTimeController::m_pkTarget) == 0 {
        return;
    }
    let now = super::data::quiet(e.mem.u32(time.addr()));
    if e.call(DONT_DO_UPDATE, &args![this, now]).bool() {
        return;
    }
    let no_time = e.global::<f64>(NO_TIME_DOUBLE);
    let last = e.get(this, NiTimeController::m_fScaledTime);
    let kept = e.mem.u32(this.addr() + LAST_SCALED_TIME);
    if f64::from(f32::from_bits(kept)) == no_time {
        e.mem
            .set_u32(this.addr() + LAST_SCALED_TIME, super::data::quiet(last));
    }
    let kept = e.mem.u32(this.addr() + LAST_SCALED_TIME);
    let scaled = e.get(this, NiTimeController::m_fScaledTime);
    if f32::from_bits(scaled) < f32::from_bits(kept) {
        let target = e.get(this, NiTimeController::m_pkTarget);
        e.mem.set_u8(target.wrapping_add(TARGET_RESET), 1);
    }
    let scaled = super::data::quiet(e.get(this, NiTimeController::m_fScaledTime));
    e.mem.set_u32(this.addr() + LAST_SCALED_TIME, scaled);
}

// Typed from 00c284f0
/// `NiPSysResetOnLoopCtlr::TargetIsRequiredType`: true when the target is set and its `NiRTTI`
/// chain (vtable slot +8, then each base at +4) reaches `NiParticleSystem`'s record.
pub fn target_is_required_type(e: &mut Engine, this: Ptr<NiTimeController>) -> bool {
    let target = e.get(this, NiTimeController::m_pkTarget);
    if target == 0 {
        return false;
    }
    let mut record = e.vcall(target, GET_RTTI_SLOT, &args![]).u32();
    while record != 0 {
        if record == PARTICLE_SYSTEM_RTTI {
            return true;
        }
        record = e.mem.u32(record.wrapping_add(RTTI_BASE));
    }
    false
}

// Typed from 00c28520
/// `NiPSysResetOnLoopCtlr::GetViewerStrings`: the time controller's strings, then the class name
/// appended.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(TIME_CONTROLLER_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.global::<u32>(RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    push_viewer_string(e, strings, text);
}
