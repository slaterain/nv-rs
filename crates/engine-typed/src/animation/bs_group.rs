//! The `BSAnimGroupSequence` wrapper's basics and the animation's small tail: the sequence
//! class's constructor, run-time type and scalar deleting destructor, the load buffer's byte
//! skip, the animation reset the frame manager calls, `Animation::UpdateBipOnly` (the bip nodes
//! and the accumulation root's translation), the queued model count, the two lip drivers that
//! weight a sequence by a scalar, `Animation::SkipUpdate` and the static initializer of the
//! `bAnimateDoorPhysics:General` setting. The lip drivers run in the AI threads, the rest on the
//! main thread; the float maths follows the translation's `f32` locals, which round at every
//! store as the exe's float copies do.

use super::helpers::{
    current_sequence_at, double_constant, sequence_set_phase, sequence_update_to, to_float,
    word_at_14, Animation, BSAnimGroupSequence,
};
use super::FAMILY;
use crate::{ai, crt, game_update};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// The `BSAnimGroupSequence` vtable (`0101de3c`), its run-time type (`011c7d74`) and size
/// (0x78).
const VTABLE_ANIM_GROUP_SEQUENCE: u32 = 0x0101_de3c;
const RTTI_ANIM_GROUP_SEQUENCE: u32 = 0x011c_7d74;
const ANIM_GROUP_SEQUENCE_SIZE: u32 = 0x78;
/// The `NiControllerSequence` base constructor (`00a316a0`), the sequence destruct
/// (`004eeb00`) and the counted pointer init (`00633c90`).
const SEQUENCE_BASE_CONSTRUCT: u32 = 0x00a3_16a0;
const SEQUENCE_DESTRUCT: u32 = 0x004e_eb00;
/// The node's world translation get (`0043c490`), the bip node's
/// `UpdateBipOnly` (`004efe80`) and the zero vector (`011f426c`).
const NODE_WORLD_TRANSLATION: u32 = 0x0043_c490;
const BIP_NODE_UPDATE_BIP_ONLY: u32 = 0x004e_fe80;
const ZERO_VECTOR: u32 = 0x011f_426c;
/// The sequence's begin time (`00759450`), end time (`00508100`) and state (`008041a0`), the
/// animation group play (`00494740`) and clear (`00496080`).
const SEQUENCE_BEGIN_TIME: u32 = 0x0075_9450;
const SEQUENCE_END_TIME: u32 = 0x0050_8100;
const ANIMATION_PLAY_GROUP: u32 = 0x0049_4740;
const ANIMATION_CLEAR_GROUP: u32 = 0x0049_6080;
/// The controller manager's activate (`0047aab0`).
const MANAGER_ACTIVATE: u32 = 0x0047_aab0;
/// The time scale object (`011f6394`) and the double constant 1000.0 (`01017b70`).
const TIME_SCALE_OBJECT: u32 = 0x011f_6394;
const DOUBLE_THOUSAND: u32 = 0x0101_7b70;
/// The static initializer's setting object (`011c4c64`), its name string (`0101abb4`), the
/// constructor it calls (`0045cf30`) and the atexit (`00ec658f`) registering the destructor
/// (`00fc8470`).
const SETTING_OBJECT: u32 = 0x011c_4c64;
const SETTING_NAME: u32 = 0x0101_abb4;
const SETTING_DESTRUCTOR: u32 = 0x00fc_8470;

// Typed from 0049baa0
/// `BSAnimGroupSequence`'s default constructor (the map has no name for it), `__thiscall`: the
/// `NiControllerSequence` base constructor (`00a316a0`), the `BSAnimGroupSequence` vtable, and
/// an empty `spAnimGroup` (+0x74). Returns `this`. The compiler's exception frame is not
/// translated.
pub fn fn_0049baa0(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(SEQUENCE_BASE_CONSTRUCT, &args![this]);
    e.mem.set_u32(this.addr(), VTABLE_ANIM_GROUP_SEQUENCE);
    typed_call!(
        FAMILY,
        0x0063_3c90,
        super::queued::pointer_init(
            e,
            Ptr::new(this.addr() + BSAnimGroupSequence::spAnimGroup.off),
            Ptr::NULL
        )
    );
    this
}

// Typed from 0049bb10
/// `BSAnimGroupSequence::GetRTTI` (Xbox PDB), `__thiscall`: the class's `NiRTTI`
/// (`RTTI_ANIM_GROUP_SEQUENCE`).
pub fn bs_anim_group_sequence_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    RTTI_ANIM_GROUP_SEQUENCE
}

// Typed from 0049bb20
/// `BSAnimGroupSequence::_scalar_deleting_destructor_` (Xbox PDB), `__thiscall(flags)`: the
/// destructor (`004eeb00`), then `NiMemObject::operator delete(this, 0x78)` when bit 0 of
/// `flags` is set. Returns `this`.
pub fn bs_anim_group_sequence_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    e.call(SEQUENCE_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), ANIM_GROUP_SEQUENCE_SIZE)
        );
    }
    this
}

// Typed from 0049bb50
/// Adds `count` to the word at +0xc of a load game buffer (it skips `count` bytes; the linker
/// folded the body with `ExternalStatistics::IncrementDequeuedTaskCounter`, whose name the map
/// gives it), `__thiscall`.
pub fn fn_0049bb50(e: &mut Engine, this: Ptr, count: u32) {
    let field = this.addr() + 0xc;
    let value = e.mem.u32(field).wrapping_add(count);
    e.mem.set_u32(field, value);
}

// Typed from 0049bb70
/// Resets the animation (the map has no name for it), `__thiscall` with one unread stack word:
/// `cSkipNextBlend` cleared, then the groups and idles (`clear_idles_and_slot_7` steps), and the
/// replay delays freed and the list emptied.
pub fn fn_0049bb70(e: &mut Engine, this: Ptr<Animation>, _unused_0: u32) {
    e.set(this, Animation::cSkipNextBlend, 0u8);
    super::save_game::clear_idles_and_slot_7(e, this);
    let list = this.addr() + Animation::replayDelayList.off;
    let mut node = list;
    while node != 0 {
        let cell = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(cell);
        super::helpers::operator_delete(e, item);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    super::helpers::list_clear(e, list);
}

// Typed from 0049bca0
/// `Animation::UpdateBipOnly` (Xbox PDB), `__thiscall(time, out, _)`: moves the accumulation
/// root to `AccumRootTranslate` (+0x1c), updates the bip nodes of the animation root
/// (`BSBipNode::UpdateBipOnly(time, accumRoot)`) and, with an accumulation root, copies its
/// world translation (three words) to `out` when `out` is not null and moves the root back to
/// the zero vector. The third word is never read.
pub fn animation_update_bip_only(
    e: &mut Engine,
    this: Ptr<Animation>,
    time: f32,
    out: Ptr,
    _unused_2: u32,
) {
    let a = this.addr();
    let accum_root = e.get(this, Animation::pAccumRoot).addr();
    if accum_root != 0 {
        typed_call!(
            FAMILY,
            0x0044_0460,
            super::bone::set_translate(
                e,
                Ptr::new(accum_root),
                Ptr::new(a + Animation::AccumRootTranslate.off)
            )
        );
    }
    let accum_root = e.get(this, Animation::pAccumRoot).addr();
    let root = super::helpers::pointer_get(e, a + Animation::pAnimRoot.off);
    e.call(BIP_NODE_UPDATE_BIP_ONLY, &args![root, time, accum_root]);
    let accum_root = e.get(this, Animation::pAccumRoot).addr();
    if accum_root != 0 {
        if !out.is_null() {
            let translation = e.call(NODE_WORLD_TRANSLATION, &args![accum_root]).u32();
            for i in 0..3u32 {
                let word = e.mem.u32(translation + 4 * i);
                e.mem.set_u32(out.addr() + 4 * i, word);
            }
        }
        let accum_root = e.get(this, Animation::pAccumRoot).addr();
        typed_call!(
            FAMILY,
            0x0044_0460,
            super::bone::set_translate(e, Ptr::new(accum_root), Ptr::new(ZERO_VECTOR))
        );
    }
}

// Typed from 0049bd30
/// The number of models queued in `kfModelList` (+0x104), `__thiscall`; the map has no name for
/// it.
pub fn fn_0049bd30(e: &mut Engine, this: Ptr<Animation>) -> u32 {
    let list = this.addr() + Animation::kfModelList.off;
    let mut count = 0u32;
    if !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
        let mut node = list;
        while node != 0 {
            count += 1;
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    }
    count
}

// Typed from 0049bdc0
/// Drives the group 0xe1 in slot 3 with `weight` (the map has no name for it), `__thiscall`. A
/// weight of exactly 0 updates the slot's sequence to time 0 and clears the slot. Otherwise
/// starts the group when the slot is empty (and updates the new sequence to its begin time plus
/// `time`), and while the slot's sequence is in state 1 stores a time between its begin and end
/// times in `fLipTime` (+0xd4, begin + (end - begin) * weight) and sets the sequence's phase to
/// `fLipTime - time`.
pub fn fn_0049bdc0(e: &mut Engine, this: Ptr<Animation>, weight: f32) {
    let slot_3 = current_sequence_at(this, 3);
    if weight == 0.0 {
        let sequence = e.mem.u32(slot_3);
        if sequence != 0 {
            sequence_update_to(e, sequence, 0.0);
            e.call(ANIMATION_CLEAR_GROUP, &args![this, 3i32, 0.0f32]);
        }
        return;
    }
    if e.mem.u32(slot_3) == 0 {
        e.call(
            ANIMATION_PLAY_GROUP,
            &args![this, 0xe1u16, 1i32, -1i32, -1i32],
        );
        let sequence = e.mem.u32(slot_3);
        if sequence != 0 {
            let begin = e.call(SEQUENCE_BEGIN_TIME, &args![sequence]).f32();
            let time = e.get(this, Animation::time);
            let moment = to_float(begin as f64 + time as f64);
            sequence_update_to(e, sequence, moment);
        }
    }
    let sequence = e.mem.u32(slot_3);
    if sequence != 0
        && typed_call!(
            crate::ai::FAMILY,
            0x0080_41a0,
            ai::actor_frame::generic_location(e, Ptr::new(sequence))
        ) == 1
    {
        let end = e.call(SEQUENCE_END_TIME, &args![sequence]).f64();
        let begin = e.call(SEQUENCE_BEGIN_TIME, &args![sequence]).f32();
        let span = to_float(end - begin as f64);
        let begin = e.call(SEQUENCE_BEGIN_TIME, &args![sequence]).f32();
        let lip_time = to_float(begin as f64 + span as f64 * weight as f64);
        e.set(this, Animation::fLipTime, lip_time);
        let time = e.get(this, Animation::time);
        let phase = to_float(lip_time as f64 - time as f64);
        sequence_set_phase(e, sequence, phase);
    }
}

// Typed from 0049bf10
/// Drives a sequence on a controller manager by `weight` (`__cdecl(weight, manager, sequence)`;
/// the map has no name for it); nothing without both. A weight of exactly 0 resets a sequence
/// in state 1 (phase 0, update to time 0). Otherwise a sequence in state 0 is activated and
/// updated to its begin time plus the time in seconds `TIME_SCALE_OBJECT` keeps in milliseconds
/// at +0x14, and a sequence in state 1 gets the phase begin + (end - begin) * weight minus that
/// time.
pub fn fn_0049bf10(e: &mut Engine, weight: f32, manager: Ptr, sequence: Ptr) {
    if manager.is_null() || sequence.is_null() {
        return;
    }
    let sequence = sequence.addr();
    if weight == 0.0 {
        if typed_call!(
            crate::ai::FAMILY,
            0x0080_41a0,
            ai::actor_frame::generic_location(e, Ptr::new(sequence))
        ) == 1
        {
            sequence_set_phase(e, sequence, 0.0);
            sequence_update_to(e, sequence, 0.0);
        }
        return;
    }
    if typed_call!(
        crate::ai::FAMILY,
        0x0080_41a0,
        ai::actor_frame::generic_location(e, Ptr::new(sequence))
    ) == 0
    {
        super::helpers::manager_set_active(e, manager.addr(), 1);
        e.call(
            MANAGER_ACTIVATE,
            &args![manager, sequence, 0u32, 0u32, 1.0f32, 0.0f32, 0u32],
        );
        let milliseconds = word_at_14(e, TIME_SCALE_OBJECT);
        let seconds = milliseconds as f64 / double_constant(e, DOUBLE_THOUSAND);
        let begin = e.call(SEQUENCE_BEGIN_TIME, &args![sequence]).f32();
        let moment = to_float(begin as f64 + seconds);
        sequence_update_to(e, sequence, moment);
    }
    if typed_call!(
        crate::ai::FAMILY,
        0x0080_41a0,
        ai::actor_frame::generic_location(e, Ptr::new(sequence))
    ) == 1
    {
        let end = e.call(SEQUENCE_END_TIME, &args![sequence]).f64();
        let begin = e.call(SEQUENCE_BEGIN_TIME, &args![sequence]).f32();
        let span = to_float(end - begin as f64);
        let begin = e.call(SEQUENCE_BEGIN_TIME, &args![sequence]).f32();
        let target = to_float(begin as f64 + span as f64 * weight as f64);
        let milliseconds = word_at_14(e, TIME_SCALE_OBJECT);
        let seconds = milliseconds as f64 / double_constant(e, DOUBLE_THOUSAND);
        let phase = to_float(target as f64 - seconds);
        sequence_set_phase(e, sequence, phase);
    }
}

// Typed from 008eeaa0
/// `Animation::SkipUpdate` (Xbox PDB), `__thiscall(value)`: stores `value` in `cSkipUpdate`.
pub fn animation_skip_update(e: &mut Engine, this: Ptr<Animation>, value: u8) {
    e.set(this, Animation::cSkipUpdate, value);
}

// Typed from 00f39c20
/// `Animation::SpecialIdleAuto` (Xbox PDB name of the slot; the body is a static initializer):
/// builds the `bAnimateDoorPhysics:General` setting object at `011c4c64` (name string at
/// `0101abb4`, value 1) and registers its destructor (`00fc8470`) with `atexit`.
pub fn animation_special_idle_auto(e: &mut Engine) {
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_cf30,
        game_update::tes_settings::ini_setting_byte(
            e,
            Ptr::new(SETTING_OBJECT),
            Ptr::new(SETTING_NAME),
            1u8,
        )
    );
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_658f,
        crt::runtime::atexit(e, Ptr::new(SETTING_DESTRUCTOR))
    );
}
