//! `BSFaceGenAnimationData` (0x1c0 bytes on PC): a face's animation state, which
//! `BSFaceGenAnimationData::Update` (`0064b630`) steps for every head close to the camera each frame:
//! the expression moved toward its target, the speech keyframe lists (modifiers +0x88, phonemes
//! +0xbc, custom morphs +0xf0) stepped by `UpdateKeyframeList` (`0064ca60`) and merged with the
//! animation keyframes, the automatic blink; with the eye tracking (`0064be40`, `0064bf90`,
//! `0064c410`), the expression target, the keyframe queues and their resets, the head-track
//! vector, the copy (`0064c5a0`) and the destructors.
//!
//! The current keyframes are `BSFaceGenKeyframeMultiple`s in place: target expression +0x10, anim
//! expression +0x24, anim modifiers +0x38, anim phonemes +0x4c, anim custom morph +0x60,
//! expression +0x74, speech modifiers +0x94, modifiers +0xa8, speech phonemes +0xc8, phonemes
//! +0xdc, speech custom morph +0xfc, custom morph +0x110. `pTargetExpressionData` is at +0xc; the
//! flags `bShouldHeadTrack` +0x189, `bChangedLastUpdate` +0x18b, `bMustUpdate` +0x18c, `bDead`
//! +0x18e, `bAnimHeadCulled` +0x18f and `bAnimHeadCulledLastFrame` +0x190; the eye angles at
//! +0x140.. and the expression's eye drift at +0x17c..; the `AnimLock` (PC +0x1a0).
//!
//! The keyframes' weights, constructors, destructor, `SetTime`, `AddToList` and assignment are the
//! keyframe module's, called directly; the lock is the dispatch family's, and the settings, the
//! clamp and the list helpers their families'. In `Update` and `UpdateKeyframeList` the keyframes'
//! `UpdateToTarget`, `IsTargetAvailable`, `CopyFrom` and `MergeMorphDataFrom` are called directly
//! when the slot holds the class's own function, and the expression getter in
//! `GetCurrentExpression` likewise. Every other virtual call goes through the vtable as in the exe.
//!
//! Floats: the face runs on main and on loading threads ([`super::FACEGEN`]'s `Threads::Both`). The
//! compares are exact in any width; the angle, eye and time steps are the exe's x87 steps at the
//! running thread's precision (`engine_core::x87`), stored as floats where the exe stores them.
//!
//! The translations also note the speech lists for the `NV_SPEECH_CHECK` diagnostic (not exe
//! behaviour); with this family on that diagnostic takes no notes here (`NV_TYPED=facegen:off` for
//! them).

use super::{apply, keyframe, FAMILY};
use crate::dispatch::{self, layout::LightLock};
use crate::{game_update, multibound, scene, slot_target};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_load64, x87_m32, x87_mul, x87_quiet, x87_quiet_bits,
    x87_store32, x87_sub,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// The fields.
const TARGET_EXPRESSION: u32 = 0xc;
const CURRENT_TARGET: u32 = 0x10;
const ANIM_EXPRESSION: u32 = 0x24;
const EXPRESSION: u32 = 0x74;
const SPEECH_MODIFIER_LIST: u32 = 0x88;
const MODIFIERS: u32 = 0xa8;
const SPEECH_PHONEME_LIST: u32 = 0xbc;
const SPEECH_CUSTOM_LIST: u32 = 0xf0;
const HEAD_TRACK_VECTOR: u32 = 0x124;
const CURRENT_EYE_HEADING: u32 = 0x140;
const CURRENT_EYE_PITCH: u32 = 0x144;
const DESIRED_EYE_HEADING: u32 = 0x150;
const DESIRED_EYE_PITCH: u32 = 0x154;
const TRACKING_STATE: u32 = 0x174;
const JUST_ACQUIRED_TIMER: u32 = 0x178;
const EYE_OFFSET_TIMER: u32 = 0x17c;
const EYE_OFFSET_HEADING: u32 = 0x180;
const EYE_OFFSET_PITCH: u32 = 0x184;
const FULL_TRACK_UPDATE: u32 = 0x188;
const SHOULD_HEAD_TRACK: u32 = 0x189;
const CHANGED_LAST_UPDATE: u32 = 0x18b;
const MUST_UPDATE: u32 = 0x18c;
const DEAD: u32 = 0x18e;
const ANIM_HEAD_CULLED: u32 = 0x18f;
const ANIM_HEAD_CULLED_LAST_FRAME: u32 = 0x190;
const ANIM_LOCK: u32 = 0x1a0;
/// The speech lists with their speech, anim and combined keyframes, in `Update`'s order.
const SPEECH_TYPES: [(u32, u32, u32, u32); 3] = [
    (SPEECH_MODIFIER_LIST, 0x94, 0x38, MODIFIERS),
    (SPEECH_PHONEME_LIST, 0xc8, 0x4c, 0xdc),
    (SPEECH_CUSTOM_LIST, 0xfc, 0x60, 0x110),
];

/// The class's virtual slots this calls: `GetExpressionValue` (+0x94), `SetModifierValue` (+0xa0),
/// `ResetCurrentMorphs` (+0xb4), `ResetSpeechCurrentMorphs` (+0xb8), `ResetAnimCurrentMorphs`
/// (+0xbc), `AddModifiersKeyframe` (+0xf0), `AddSpeechEmptyKeyframe` (+0xf4),
/// `AddAnimEmptyKeyframe` (+0xf8), `ClearKeyframeLists` (+0xfc), `ClearSpeechKeyframeLists`
/// (+0x100), `ClearAnimKeyframeLists` (+0x104), `SetExpressionTarget` (+0x114),
/// `ClearExpressionTarget` (+0x120).
const VT_GET_EXPRESSION_VALUE: u32 = 0x94;
const VT_SET_MODIFIER_VALUE: u32 = 0xa0;
const VT_RESET_CURRENT_MORPHS: u32 = 0xb4;
const VT_RESET_SPEECH_CURRENT_MORPHS: u32 = 0xb8;
const VT_RESET_ANIM_CURRENT_MORPHS: u32 = 0xbc;
const VT_ADD_MODIFIERS_KEYFRAME: u32 = 0xf0;
const VT_ADD_SPEECH_EMPTY_KEYFRAME: u32 = 0xf4;
const VT_ADD_ANIM_EMPTY_KEYFRAME: u32 = 0xf8;
const VT_CLEAR_KEYFRAME_LISTS: u32 = 0xfc;
const VT_CLEAR_SPEECH_KEYFRAME_LISTS: u32 = 0x100;
const VT_CLEAR_ANIM_KEYFRAME_LISTS: u32 = 0x104;
const VT_SET_EXPRESSION_TARGET: u32 = 0x114;
const VT_CLEAR_EXPRESSION_TARGET: u32 = 0x120;
const OWN_GET_EXPRESSION_VALUE: u32 = 0x0064_99e0;
/// The keyframes' virtual slots this calls: the scalar deleting destructor (+0), `GetType` (+0x4),
/// `GetTime` (+0xc), `SetTime` (+0x10), `MergeMorphDataFrom` (+0x1c), `ClearData` (+0x20),
/// `CopyFrom` (+0x28), `Compare` (+0x2c), `SetToZero` (+0x38), `UpdateToTarget` (+0x3c),
/// `IsTargetAvailable` (+0x40), `IsMultiple` (+0x44); and the class's own functions in four.
const KF_DELETE: u32 = 0x0;
const KF_GET_TYPE: u32 = 0x4;
const KF_GET_TIME: u32 = 0xc;
const KF_SET_TIME: u32 = 0x10;
const KF_MERGE: u32 = 0x1c;
const KF_CLEAR_DATA: u32 = 0x20;
const KF_COPY_FROM: u32 = 0x28;
const KF_COMPARE: u32 = 0x2c;
const KF_SET_TO_ZERO: u32 = 0x38;
const KF_UPDATE_TO_TARGET: u32 = 0x3c;
const KF_IS_TARGET_AVAILABLE: u32 = 0x40;
const KF_IS_MULTIPLE: u32 = 0x44;
const OWN_MERGE: u32 = 0x0064_eea0;
const OWN_COPY_FROM: u32 = 0x0064_f5b0;
const OWN_UPDATE_TO_TARGET: u32 = 0x0064_f900;
const OWN_IS_TARGET_AVAILABLE: u32 = 0x0064_f880;

/// `00649a50` (`thiscall(keyframe, index, value)`): the weight stored unchecked.
const KEYFRAME_STORE_VALUE: u32 = 0x0064_9a50;
/// `operator new` (`00401000`), the `NiNew` allocation (`00aa13e0`) and free (`00aa1460`).
const ALLOCATE: u32 = 0x0040_1000;
const NI_ALLOCATE: u32 = 0x00aa_13e0;
const NI_FREE: u32 = 0x00aa_1460;
/// The class's constructor (`00649680`), the lists' destructor (`004a1a30`), `NiExtraData`'s
/// destructor (`00a7b300`).
const CONSTRUCT: u32 = 0x0064_9680;
const LIST_DESTRUCT: u32 = 0x004a_1a30;
const EXTRA_DATA_DESTRUCT: u32 = 0x00a7_b300;
/// The list helpers by address: the head item's element (`0073ac90`), remove-head (`007b5390`),
/// add-to-tail (`004ed8c0`).
const LIST_HEAD_ELEMENT: u32 = 0x0073_ac90;
const LIST_REMOVE_HEAD: u32 = 0x007b_5390;
const LIST_ADD_TAIL: u32 = 0x004e_d8c0;
/// `00653dc0` (cdecl `(values, count, flag)`): fills a float array.
const FILL_VALUES: u32 = 0x0065_3dc0;
/// A setting's float in ST0 (`00450410`), `RandomFloat(min, max)` (`00476b70`), the chance test
/// (`004dff00`) and the random number in `[0, 1)` (`005c5420`).
const SETTING_FLOAT: u32 = 0x0045_0410;
const RANDOM_FLOAT: u32 = 0x0047_6b70;
const RANDOM_CHANCE: u32 = 0x004d_ff00;
const RANDOM_UNIT: u32 = 0x005c_5420;
/// The quaternion made from three angles (`00a6e1f0`).
const QUATERNION_FROM_ANGLES: u32 = 0x00a6_e1f0;
/// The points' equality (`004390c0`) and inequality (`00439090`).
const POINT_EQUAL: u32 = 0x0043_90c0;
const POINT_NOT_EQUAL: u32 = 0x0043_9090;
/// The tag `InitSDM` makes (`00438170`) and `KillSDM` deletes (`004b9900`).
const TAG_CONSTRUCT: u32 = 0x0043_8170;
const TAG_DELETE: u32 = 0x004b_9900;

/// The class's vtable, its tag (`pTag`) and the tag's text, the eye-tracking switch, the quaternion
/// the rotation is compared with, the head-track rest point.
const VTABLE: u32 = 0x0106_4e1c;
const TAG: u32 = 0x011d_5744;
const TAG_TEXT: u32 = 0x0106_4f48;
const EYE_TRACKING_ENABLED: u32 = 0x011d_59e0;
const ROTATION_REFERENCE: u32 = 0x011a_9ea4;
const HEAD_TRACK_ZERO_POINT: u32 = 0x011f_426c;

/// The settings.
const F_TRACK_EYE_XY: u32 = 0x011d_5950;
const F_TRACK_EYE_Z: u32 = 0x011d_58f4;
const F_TRACK_DEAD_ZONE_XY: u32 = 0x011d_58a0;
const F_TRACK_DEAD_ZONE_Z: u32 = 0x011d_5974;
const F_TRACK_SPEED: u32 = 0x011d_5924;
const F_BLINK_DOWN_TIME: u32 = 0x011d_595c;
const F_BLINK_UP_TIME: u32 = 0x011d_58b8;
const F_BLINK_DELAY_MIN: u32 = 0x011d_580c;
const F_BLINK_DELAY_MAX: u32 = 0x011d_5914;
const F_LOOK_DOWN_DISABLE_BLINKING_AMT: u32 = 0x011d_57f8;
const F_EYE_PITCH_MAX_ANGRY: u32 = 0x011d_57d0;
const F_EYE_PITCH_MIN_ANGRY: u32 = 0x011d_5944;
const F_EYE_HEADING_MAX_ANGRY: u32 = 0x011d_5750;
const F_EYE_HEADING_MIN_ANGRY: u32 = 0x011d_5968;
const F_EYE_PITCH_MAX_HAPPY: u32 = 0x011d_5874;
const F_EYE_PITCH_MIN_HAPPY: u32 = 0x011d_58e8;
const F_EYE_HEADING_MAX_HAPPY: u32 = 0x011d_5988;
const F_EYE_HEADING_MIN_HAPPY: u32 = 0x011d_5794;
const F_EYE_PITCH_MAX_SAD: u32 = 0x011d_57b8;
const F_EYE_PITCH_MIN_SAD: u32 = 0x011d_581c;
const F_EYE_HEADING_MAX_SAD: u32 = 0x011d_5894;
const F_EYE_HEADING_MIN_SAD: u32 = 0x011d_5930;
const F_EYE_HEADING_MAX_FEAR: u32 = 0x011d_58d8;
const F_EYE_HEADING_MIN_FEAR: u32 = 0x011d_5868;
const F_EYE_PITCH_MAX_NEUTRAL: u32 = 0x011d_5834;
const F_EYE_PITCH_MIN_NEUTRAL: u32 = 0x011d_58c4;
const F_EYE_HEADING_MAX_NEUTRAL: u32 = 0x011d_5908;
const F_EYE_HEADING_MIN_NEUTRAL: u32 = 0x011d_585c;

/// The exe's constants read in place: degrees to radians, `pi / 2` and `-pi / 2`, `-1.0` and
/// `FLT_MAX` (doubles), `pi / 2` (float); the floats the eye drift passes to the chance test and
/// `RandomFloat`. Its 0.0 and 1.0 doubles (`01012060`, `01012070`) are the literals.
const DEGREES_TO_RADIANS: u32 = 0x0102_3128;
const HALF_PI: u32 = 0x0106_4f50;
const MINUS_HALF_PI: u32 = 0x0106_4f58;
const HALF_PI_FLOAT: u32 = 0x0101_ff38;
const MINUS_ONE: u32 = 0x0101_a6b0;
const FLOAT_MAX: u32 = 0x0102_31b0;
const EYE_CHANCE: u32 = 0x0101_7870;
const EYE_TIME_A: u32 = 0x0101_62c0;
const EYE_TIME_B: u32 = 0x0101_7718;
const EYE_TIME_C: u32 = 0x0101_6248;
const EYE_TIME_D: u32 = 0x0101_6088;
const EYE_TIME_E: u32 = 0x0101_e570;

const FLOAT_ZERO: u32 = 0;
const FLOAT_ONE: u32 = 0x3f80_0000;

#[inline(always)]
fn at(this: Ptr, offset: u32) -> u32 {
    this.addr().wrapping_add(offset)
}

#[inline(always)]
fn byte(e: &Engine, this: Ptr, offset: u32) -> u8 {
    e.mem.u8(at(this, offset))
}

fn lock_refs(e: &mut Engine, this: Ptr) {
    let lock = Ptr::<LightLock>::new(at(this, ANIM_LOCK));
    typed_call!(
        dispatch::FAMILY,
        0x0040_fbf0,
        dispatch::refs::lock(e, lock, 0u32)
    );
}

fn unlock_refs(e: &mut Engine, this: Ptr) {
    let lock = Ptr::<LightLock>::new(at(this, ANIM_LOCK));
    typed_call!(
        dispatch::FAMILY,
        0x0040_fba0,
        dispatch::refs::unlock(e, lock)
    );
}

/// A setting's value address (`00403e20`).
#[inline(always)]
fn setting(e: &mut Engine, setting: u32) -> u32 {
    typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, setting)
    )
}

/// A setting's value bits, as `FLD` from its address reads them.
fn setting_bits(e: &mut Engine, which: u32) -> u32 {
    let address = setting(e, which);
    e.mem.u32(address)
}

/// `00450410` on a setting, stored to a float.
fn setting_float(e: &mut Engine, which: u32) -> u32 {
    x87_store32(e.call(SETTING_FLOAT, &args![which]).st0)
}

/// `RandomFloat(min, max)`, stored to a float.
fn random_float(e: &mut Engine, min: u32, max: u32) -> u32 {
    x87_store32(e.call(RANDOM_FLOAT, &args![min, max]).st0)
}

/// The chance test (`004dff00`) on the float constant at `constant`.
fn random_chance(e: &mut Engine, constant: u32) -> bool {
    let chance = x87_quiet_bits(e.mem.u32(constant));
    e.call(RANDOM_CHANCE, &args![chance]).bool()
}

/// A float constant moved through the x87 (`FLD dword` / `FSTP dword`).
fn constant_bits(e: &Engine, constant: u32) -> u32 {
    x87_quiet_bits(e.mem.u32(constant))
}

/// The clamp (`005330e0`): the float at `value` into `[low, high]`.
fn clamp(e: &mut Engine, value: u32, low: u32, high: u32) {
    typed_call!(
        game_update::FAMILY,
        0x0053_30e0,
        game_update::image_space::clamp(e, value, low, high)
    );
}

/// A list's item count (`0044ddc0`).
#[inline(always)]
fn list_count(e: &mut Engine, list: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, list))
}

/// Weight `index` of the keyframe at `keyframe` (`005dd4e0`), as the x87 loads it.
#[inline(always)]
fn weight(e: &mut Engine, keyframe: u32, index: u32) -> f32 {
    x87_quiet(typed_call!(
        FAMILY,
        0x005d_d4e0,
        keyframe::quantity(e, Ptr::new(keyframe), index)
    ))
}

/// Sets weight `index` of the keyframe at `keyframe` (`0064a4d0`).
#[inline(always)]
fn set_weight(e: &mut Engine, keyframe: u32, index: u32, value: f32) {
    typed_call!(
        FAMILY,
        0x0064_a4d0,
        keyframe::set_quantity(e, Ptr::new(keyframe), index, value)
    );
}

fn keyframe_set_time_zero(e: &mut Engine, keyframe: u32) {
    e.vcall(keyframe, KF_SET_TIME, &args![FLOAT_ZERO]);
}

fn keyframe_clear_data(e: &mut Engine, keyframe: u32) {
    e.vcall(keyframe, KF_CLEAR_DATA, &args![1u32]);
}

/// The element of a list's head item, or 0 when the list is empty.
fn list_head(e: &mut Engine, list: u32) -> u32 {
    if list_count(e, list) != 0 {
        let element = e.call(LIST_HEAD_ELEMENT, &args![list]).u32();
        e.mem.u32(element)
    } else {
        0
    }
}

// Typed from 00649ba0
/// `SetMustUpdate` (`thiscall(this, must_update)`, vtable +0xd0): stores `bMustUpdate`.
pub fn set_must_update(e: &mut Engine, this: Ptr, must_update: u8) {
    e.mem.set_u8(at(this, MUST_UPDATE), must_update);
}

// Typed from 00649bc0
/// `GetDead` (`thiscall(this)`, vtable +0xd4): `bDead`.
pub fn get_dead(e: &mut Engine, this: Ptr) -> u8 {
    byte(e, this, DEAD)
}

/// The `SetAnim*Value` setters: for `index` below `limit` (signed), `value` stored in the keyframe
/// at `offset` (`00649a50`).
fn set_anim_value(e: &mut Engine, this: Ptr, offset: u32, limit: i32, index: i32, value: f32) {
    if index < limit {
        let value = x87_quiet_bits(value.to_bits());
        e.call(KEYFRAME_STORE_VALUE, &args![at(this, offset), index, value]);
    }
}

// Typed from 00649be0
/// `SetAnimExpressionValue` (`thiscall(this, index, value)`, vtable +0xdc): below 15, in the anim
/// expression keyframe (+0x24).
pub fn set_anim_expression_value(e: &mut Engine, this: Ptr, index: i32, value: f32) {
    set_anim_value(e, this, ANIM_EXPRESSION, 0xf, index, value);
}

// Typed from 00649c10
/// `SetAnimModifierValue` (`thiscall(this, index, value)`, vtable +0xe0): below 17, in the anim
/// modifiers keyframe (+0x38).
pub fn set_anim_modifier_value(e: &mut Engine, this: Ptr, index: i32, value: f32) {
    set_anim_value(e, this, 0x38, 0x11, index, value);
}

// Typed from 00649c40
/// `SetAnimPhonemeValue` (`thiscall(this, index, value)`, vtable +0xe4): below 16, in the anim
/// phonemes keyframe (+0x4c).
pub fn set_anim_phoneme_value(e: &mut Engine, this: Ptr, index: i32, value: f32) {
    set_anim_value(e, this, 0x4c, 0x10, index, value);
}

// Typed from 00649c70
/// `SetAnimCustomMorphValue` (`thiscall(this, index, value)`, vtable +0xe8): below 1, in the anim
/// custom morph keyframe (+0x60).
pub fn set_anim_custom_morph_value(e: &mut Engine, this: Ptr, index: i32, value: f32) {
    set_anim_value(e, this, 0x60, 1, index, value);
}

// Typed from 00649ca0
/// The scalar deleting destructor (`thiscall(this, flags)`, vtable +0): the destructor, then the
/// 0x1c0 bytes freed (`00aa1460`) when bit 0 of `flags` is set. Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0064_9ce0, destructor(e, this));
    if flags & 1 != 0 {
        e.call(NI_FREE, &args![this, 0x1c0u32]);
    }
    this
}

// Typed from 00649ce0
/// The destructor (`thiscall(this)`): the class's vtable back, `ClearKeyframeLists(1, 1, 1, 1)`,
/// the members destroyed last to first (keyframes `0064ed00`, lists `004a1a30`), then
/// `NiExtraData`'s destructor (`00a7b300`).
pub fn destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE);
    typed_call!(
        FAMILY,
        0x0064_ae60,
        clear_keyframe_lists(e, this, 1, 1, 1, 1)
    );
    for (offset, list) in [
        (0x110, false),
        (0xfc, false),
        (SPEECH_CUSTOM_LIST, true),
        (0xdc, false),
        (0xc8, false),
        (SPEECH_PHONEME_LIST, true),
        (MODIFIERS, false),
        (0x94, false),
        (SPEECH_MODIFIER_LIST, true),
        (EXPRESSION, false),
        (0x60, false),
        (0x4c, false),
        (0x38, false),
        (ANIM_EXPRESSION, false),
        (CURRENT_TARGET, false),
    ] {
        let member = at(this, offset);
        if list {
            e.call(LIST_DESTRUCT, &args![member]);
        } else {
            typed_call!(FAMILY, 0x0064_ed00, keyframe::destroy(e, Ptr::new(member)));
        }
    }
    e.call(EXTRA_DATA_DESTRUCT, &args![this]);
}

// Typed from 00649e40
/// `InitSDM` (static): 4 bytes allocated and, when that succeeds, constructed as the tag from the
/// text at `01064f48` (`00438170`); the tag (or null) stored in `pTag`.
pub fn init_sdm(e: &mut Engine) {
    let block = e.call(ALLOCATE, &args![4u32]).u32();
    let tag = if block == 0 {
        0
    } else {
        e.call(TAG_CONSTRUCT, &args![block, TAG_TEXT]).u32()
    };
    e.set_global(TAG, tag);
}

// Typed from 00649ec0
/// `KillSDM` (static): `pTag` deleted when set (`004b9900` with 1) and cleared.
pub fn kill_sdm(e: &mut Engine) {
    let tag: u32 = e.global(TAG);
    if tag != 0 {
        e.call(TAG_DELETE, &args![tag, 1u32]);
    }
    e.set_global(TAG, 0u32);
}

/// A setting in degrees into `*max` in radians, clamped into `[0, pi / 2]`.
fn radians_into(e: &mut Engine, which: u32, max: u32) {
    let degrees = setting_bits(e, which);
    let radians = x87_mul(x87_load32(degrees), e.global::<f64>(DEGREES_TO_RADIANS));
    e.mem.set_u32(max, x87_store32(radians));
    if x87_load32(e.mem.u32(max)) < 0.0 {
        e.mem.set_u32(max, FLOAT_ZERO);
    }
    if x87_load32(e.mem.u32(max)) > e.global::<f64>(HALF_PI) {
        let half_pi = constant_bits(e, HALF_PI_FLOAT);
        e.mem.set_u32(max, half_pi);
    }
}

/// `*min = *max * -1`.
fn negate_into(e: &mut Engine, min: u32, max: u32) {
    let negated = x87_mul(x87_load32(e.mem.u32(max)), e.global::<f64>(MINUS_ONE));
    e.mem.set_u32(min, x87_store32(negated));
}

// Typed from 00649f00
/// `GetTrackEyeXYMinMax` (static, `cdecl(min, max)`): `fTrackEyeXY` in radians clamped into
/// `[0, pi / 2]` into `*max`, its negation into `*min`.
pub fn track_eye_xy_min_max(e: &mut Engine, min: Ptr, max: Ptr) {
    radians_into(e, F_TRACK_EYE_XY, max.addr());
    negate_into(e, min.addr(), max.addr());
}

// Typed from 00649f70
/// `GetTrackEyeZMinMax` (static, `cdecl(min, max)`): as the XY range for `fTrackEyeZ`.
pub fn track_eye_z_min_max(e: &mut Engine, min: Ptr, max: Ptr) {
    radians_into(e, F_TRACK_EYE_Z, max.addr());
    negate_into(e, min.addr(), max.addr());
}

/// The dead zones: as the eye ranges for `which`, then `*max` at most the eye range's maximum
/// (`range` on a stack pair), and `*min = *max * -1`.
fn dead_zone(e: &mut Engine, which: u32, xy: bool, min: Ptr, max: Ptr) {
    let max = max.addr();
    radians_into(e, which, max);
    e.with_stack(8, |e, locals| {
        let eye_min = locals;
        let eye_max = locals.byte_add(4);
        if xy {
            typed_call!(
                FAMILY,
                0x0064_9f00,
                track_eye_xy_min_max(e, eye_min, eye_max)
            );
        } else {
            typed_call!(
                FAMILY,
                0x0064_9f70,
                track_eye_z_min_max(e, eye_min, eye_max)
            );
        }
        let limit = e.mem.u32(eye_max.addr());
        if x87_load32(limit) < x87_load32(e.mem.u32(max)) {
            e.mem.set_u32(max, x87_quiet_bits(limit));
        }
    });
    negate_into(e, min.addr(), max);
}

// Typed from 00649fe0
/// `GetTrackDeadZoneXYMinMax` (static, `cdecl(min, max)`): `fTrackDeadZoneXY` in radians, clamped
/// into `[0, pi / 2]` and to the XY eye range's maximum, into `*max`; its negation into `*min`.
pub fn track_dead_zone_xy_min_max(e: &mut Engine, min: Ptr, max: Ptr) {
    dead_zone(e, F_TRACK_DEAD_ZONE_XY, true, min, max);
}

// Typed from 0064a070
/// `GetTrackDeadZoneZMinMax` (static, `cdecl(min, max)`): as the XY dead zone for
/// `fTrackDeadZoneZ` and the Z eye range.
pub fn track_dead_zone_z_min_max(e: &mut Engine, min: Ptr, max: Ptr) {
    dead_zone(e, F_TRACK_DEAD_ZONE_Z, false, min, max);
}

/// One angle of the rotation: exactly `FLT_MAX` becomes 0, then clamped into `[-pi / 2, pi / 2]`
/// (not above `-pi / 2`, a NaN too, becomes `-pi / 2`), stored as a float.
fn rotation_angle(e: &Engine, bits: u32) -> u32 {
    let bits = if x87_load32(bits) == e.global::<f64>(FLOAT_MAX) {
        FLOAT_ZERO
    } else {
        bits
    };
    let value = x87_load32(bits);
    let low: u64 = e.global(MINUS_HALF_PI);
    let high: u64 = e.global(HALF_PI);
    let clamped = if value > f64::from_bits(low) {
        if value < f64::from_bits(high) {
            value
        } else {
            x87_load64(high)
        }
    } else {
        x87_load64(low)
    };
    x87_store32(clamped)
}

// Typed from 0064a100
/// `GetModifierValuesAsRotation` (`thiscall(this, result)`, vtable +0x9c): modifier weights 16, 15
/// and 14, each through the angle clamp, made into the quaternion `result` (`00a6e1f0`); whether it
/// differs from the one at `011a9ea4` (`0064a290`).
pub fn modifier_values_as_rotation(e: &mut Engine, this: Ptr, result: Ptr) -> bool {
    let modifiers = at(this, MODIFIERS);
    let first = weight(e, modifiers, 0x10).to_bits();
    let second = weight(e, modifiers, 0xf).to_bits();
    let third = weight(e, modifiers, 0xe).to_bits();
    let first = x87_quiet_bits(rotation_angle(e, first));
    let second = x87_quiet_bits(rotation_angle(e, second));
    let third = x87_quiet_bits(rotation_angle(e, third));
    e.call(QUATERNION_FROM_ANGLES, &args![result, first, second, third]);
    typed_call!(
        FAMILY,
        0x0064_a290,
        quaternion_differs(e, result, Ptr::new(ROTATION_REFERENCE))
    )
}

// Typed from 0064a290
/// `thiscall(this, other)`: whether any of the four floats differ (a NaN differs from everything).
pub fn quaternion_differs(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    (0..4u32).any(|i| e.mem.f32(at(other, 4 * i)) != e.mem.f32(at(this, 4 * i)))
}

// Typed from 0064a310
/// `ResetCurrentMorphs` (`thiscall(this, time, expression, phonemes, modifiers, custom, eyes)`,
/// vtable +0xb4): under the lock, the speech morphs reset (+0xb8, all six) and the anim morphs
/// (+0xbc, the first five); at a time of exactly 0 also each selected current keyframe's time
/// zeroed and its data cleared, the modifiers' weights 0 and 1 set back to 1 with `eyes`.
#[allow(clippy::too_many_arguments)]
pub fn reset_current_morphs(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    expression: u8,
    phonemes: u8,
    modifiers: u8,
    custom: u8,
    eyes: u8,
) {
    lock_refs(e, this);
    let time_bits = x87_quiet_bits(time.to_bits());
    let flags = [expression, phonemes, modifiers, custom].map(u32::from);
    e.vcall(
        this.addr(),
        VT_RESET_SPEECH_CURRENT_MORPHS,
        &args![
            time_bits,
            flags[0],
            flags[1],
            flags[2],
            flags[3],
            u32::from(eyes)
        ],
    );
    e.vcall(
        this.addr(),
        VT_RESET_ANIM_CURRENT_MORPHS,
        &args![time_bits, flags[0], flags[1], flags[2], flags[3]],
    );
    if time == 0.0 {
        if expression != 0 {
            let keyframe = at(this, EXPRESSION);
            keyframe_set_time_zero(e, keyframe);
            keyframe_clear_data(e, keyframe);
        }
        if modifiers != 0 {
            let keyframe = at(this, MODIFIERS);
            keyframe_set_time_zero(e, keyframe);
            keyframe_clear_data(e, keyframe);
            if eyes != 0 {
                set_weight(e, keyframe, 0, 1.0);
                set_weight(e, keyframe, 1, 1.0);
            }
        }
        if phonemes != 0 {
            let keyframe = at(this, 0xdc);
            keyframe_set_time_zero(e, keyframe);
            keyframe_clear_data(e, keyframe);
        }
        if custom != 0 {
            let keyframe = at(this, 0x110);
            keyframe_set_time_zero(e, keyframe);
            keyframe_clear_data(e, keyframe);
        }
    }
    unlock_refs(e, this);
}

// Typed from 0064a520
/// `ResetSpeechCurrentMorphs` (`thiscall(this, time, expression, phonemes, modifiers, custom,
/// eyes)`, vtable +0xb8): the keyframe lists cleared (+0xfc, the four flags); per selected type the
/// current speech keyframe's time zeroed, then over a positive `time` eased back (the expression
/// target -1 at 1.0, +0x114; an empty speech keyframe, +0xf4; with `eyes` a modifiers keyframe of
/// eyelids at 1.0, +0xf0), else its data cleared (with `eyes` modifiers 0 and 1 set to 1.0, +0xa0).
#[allow(clippy::too_many_arguments)]
pub fn reset_speech_current_morphs(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    expression: u8,
    phonemes: u8,
    modifiers: u8,
    custom: u8,
    eyes: u8,
) {
    let base = this.addr();
    e.vcall(
        base,
        VT_CLEAR_KEYFRAME_LISTS,
        &args![
            u32::from(expression),
            u32::from(phonemes),
            u32::from(modifiers),
            u32::from(custom)
        ],
    );
    let time_bits = x87_quiet_bits(time.to_bits());
    if expression != 0 {
        let keyframe = at(this, CURRENT_TARGET);
        keyframe_set_time_zero(e, keyframe);
        if time > 0.0 {
            e.vcall(base, VT_SET_EXPRESSION_TARGET, &args![u32::MAX, FLOAT_ONE]);
        } else {
            keyframe_clear_data(e, keyframe);
        }
    }
    if modifiers != 0 {
        let keyframe = at(this, 0x94);
        keyframe_set_time_zero(e, keyframe);
        if time > 0.0 {
            if eyes != 0 {
                e.with_stack(0x44, |e, values| {
                    e.call(FILL_VALUES, &args![values, 0x11u32, 1u32]);
                    e.mem.set_u32(values.addr(), FLOAT_ONE);
                    e.mem.set_u32(values.addr().wrapping_add(4), FLOAT_ONE);
                    e.vcall(base, VT_ADD_MODIFIERS_KEYFRAME, &args![values, time_bits]);
                });
            } else {
                e.vcall(
                    base,
                    VT_ADD_SPEECH_EMPTY_KEYFRAME,
                    &args![2u32, time_bits, 1u32],
                );
            }
        } else {
            keyframe_clear_data(e, keyframe);
            if eyes != 0 {
                e.vcall(base, VT_SET_MODIFIER_VALUE, &args![0u32, FLOAT_ONE]);
                e.vcall(base, VT_SET_MODIFIER_VALUE, &args![1u32, FLOAT_ONE]);
            }
        }
    }
    for (selected, offset, kind) in [(phonemes, 0xc8u32, 0u32), (custom, 0xfc, 3)] {
        if selected == 0 {
            continue;
        }
        let keyframe = at(this, offset);
        keyframe_set_time_zero(e, keyframe);
        if time > 0.0 {
            e.vcall(
                base,
                VT_ADD_SPEECH_EMPTY_KEYFRAME,
                &args![kind, time_bits, 1u32],
            );
        } else {
            keyframe_clear_data(e, keyframe);
        }
    }
}

// Typed from 0064a770
/// `ResetAnimCurrentMorphs` (`thiscall(this, time, expression, phonemes, modifiers, custom)`,
/// vtable +0xbc): the anim lists cleared (+0x104); per selected type the current anim keyframe's
/// time zeroed, then an empty anim keyframe over a positive `time` (+0xf8: 1 expression, 2
/// modifiers, 0 phonemes, 3 custom), else its data cleared.
pub fn reset_anim_current_morphs(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    expression: u8,
    phonemes: u8,
    modifiers: u8,
    custom: u8,
) {
    let base = this.addr();
    e.vcall(
        base,
        VT_CLEAR_ANIM_KEYFRAME_LISTS,
        &args![
            u32::from(expression),
            u32::from(phonemes),
            u32::from(modifiers),
            u32::from(custom)
        ],
    );
    let time_bits = x87_quiet_bits(time.to_bits());
    for (selected, offset, kind) in [
        (expression, ANIM_EXPRESSION, 1u32),
        (modifiers, 0x38, 2),
        (phonemes, 0x4c, 0),
        (custom, 0x60, 3),
    ] {
        if selected == 0 {
            continue;
        }
        let keyframe = at(this, offset);
        keyframe_set_time_zero(e, keyframe);
        if time > 0.0 {
            e.vcall(
                base,
                VT_ADD_ANIM_EMPTY_KEYFRAME,
                &args![kind, time_bits, 1u32],
            );
        } else {
            keyframe_clear_data(e, keyframe);
        }
    }
}

// Typed from 0064a920
/// `SetDead` (`thiscall(this, dead, immediately)`, vtable +0xd8): on dying all morphs reset (+0xb4,
/// time 0 when `immediately`, else 1, all five flags), `bDead` and `bChangedLastUpdate` set; on
/// coming back `bDead` cleared, the morphs reset without the eyes, `bChangedLastUpdate` and
/// `bShouldHeadTrack` set.
pub fn set_dead(e: &mut Engine, this: Ptr, dead: u8, immediately: u8) {
    let was_dead = byte(e, this, DEAD);
    let time = if immediately != 0 {
        FLOAT_ZERO
    } else {
        FLOAT_ONE
    };
    if dead != 0 && was_dead == 0 {
        e.vcall(
            this.addr(),
            VT_RESET_CURRENT_MORPHS,
            &args![time, 1u32, 1u32, 1u32, 1u32, 1u32],
        );
        e.mem.set_u8(at(this, DEAD), dead);
        e.mem.set_u8(at(this, CHANGED_LAST_UPDATE), 1);
    } else if dead == 0 && was_dead != 0 {
        e.mem.set_u8(at(this, DEAD), dead);
        e.vcall(
            this.addr(),
            VT_RESET_CURRENT_MORPHS,
            &args![time, 1u32, 1u32, 1u32, 1u32, 0u32],
        );
        e.mem.set_u8(at(this, CHANGED_LAST_UPDATE), 1);
        e.mem.set_u8(at(this, SHOULD_HEAD_TRACK), 1);
    }
}

/// A keyframe of `count` weights of `kind` on the stack (`0064eb60`), `body` run on it, then its
/// destructor (`0064ed00`).
fn with_stack_keyframe(e: &mut Engine, kind: u32, count: u32, body: impl FnOnce(&mut Engine, u32)) {
    e.with_stack(0x14, |e, keyframe| {
        typed_call!(
            FAMILY,
            0x0064_eb60,
            keyframe::construct(e, keyframe, kind, count)
        );
        body(e, keyframe.addr());
        typed_call!(FAMILY, 0x0064_ed00, keyframe::destroy(e, keyframe));
    });
}

/// Whether a keyframe can be queued: alive, with values, at a time not below 0 (a NaN passes).
#[allow(clippy::neg_cmp_op_on_partial_ord)] // NaN-aware as the exe.
fn can_queue(e: &Engine, this: Ptr, values: Ptr, time: f32) -> bool {
    byte(e, this, DEAD) == 0 && !values.is_null() && !(time < 0.0)
}

/// The stack keyframe at `time` with `count` weights from `values`, added to the list at `list`.
fn queue(e: &mut Engine, this: Ptr, keyframe: u32, values: Ptr, time: f32, count: u32, list: u32) {
    set_time_and_add(e, keyframe, time, at(this, list), |e| {
        for i in 0..count {
            let value = x87_quiet(e.mem.f32(values.addr().wrapping_add(4 * i)));
            set_weight(e, keyframe, i, value);
        }
    });
}

/// The stack keyframe's `SetTime` (`0064eb30`, the time quieted), `fill_frame`, then its `AddToList`
/// (`0064ed60`) on `list`.
fn set_time_and_add(
    e: &mut Engine,
    keyframe: u32,
    time: f32,
    list: u32,
    fill_frame: impl FnOnce(&mut Engine),
) {
    let time = x87_quiet(time);
    typed_call!(
        FAMILY,
        0x0064_eb30,
        keyframe::set_time(e, Ptr::new(keyframe), time)
    );
    fill_frame(e);
    typed_call!(
        FAMILY,
        0x0064_ed60,
        keyframe::add_to_list(e, Ptr::new(keyframe), list)
    );
}

// Typed from 0064aa00
/// `AddPhonemeKeyframe` (`thiscall(this, values, time)`, vtable +0xec): unless dead, `values` null
/// or `time` below 0, and when all 16 values are in `[0, 1]` (a NaN passes), a phoneme keyframe (type
/// 0, 16 weights) at `time` with them added to the speech phoneme list.
pub fn add_phoneme_keyframe(e: &mut Engine, this: Ptr, values: Ptr, time: f32) {
    with_stack_keyframe(e, 0, 0x10, |e, keyframe| {
        if !can_queue(e, this, values, time) {
            return;
        }
        for i in 0..0x10u32 {
            let value = e.mem.f32(values.addr().wrapping_add(4 * i));
            if value < 0.0 || value > 1.0 {
                return;
            }
        }
        queue(e, this, keyframe, values, time, 0x10, SPEECH_PHONEME_LIST);
    });
}

// Typed from 0064ab40
/// `AddModifiersKeyframe` (`thiscall(this, values, time)`, vtable +0xf0): unless dead, `values` null
/// or `time` below 0, a modifiers keyframe (type 2, 17 weights) at `time` with the 17 values added
/// to the speech modifier list.
pub fn add_modifiers_keyframe(e: &mut Engine, this: Ptr, values: Ptr, time: f32) {
    with_stack_keyframe(e, 2, 0x11, |e, keyframe| {
        if can_queue(e, this, values, time) {
            queue(e, this, keyframe, values, time, 0x11, SPEECH_MODIFIER_LIST);
        }
    });
}

// Typed from 0064ac30
/// `AddCustomMorphKeyframe` (`thiscall(this, values, time)`, vtable +0x110): unless dead, `values`
/// null or `time` below 0, a custom morph keyframe (type 3, one weight) at `time` with `values[0]`
/// added to the speech custom morph list.
pub fn add_custom_morph_keyframe(e: &mut Engine, this: Ptr, values: Ptr, time: f32) {
    with_stack_keyframe(e, 3, 1, |e, keyframe| {
        if can_queue(e, this, values, time) {
            queue(e, this, keyframe, values, time, 1, SPEECH_CUSTOM_LIST);
        }
    });
}

// Typed from 0064ad20
/// `AddSpeechEmptyKeyframe` (`thiscall(this, kind, time, unused)`, vtable +0xf4): unless dead, an
/// empty keyframe at `time` added to the speech list of `kind` (0 phonemes, 16 weights; 2
/// modifiers, 17; 3 custom, 1); any other kind adds nothing.
pub fn add_speech_empty_keyframe(e: &mut Engine, this: Ptr, kind: u32, time: f32, _unused: u32) {
    if byte(e, this, DEAD) != 0 {
        return;
    }
    let (count, list) = match kind {
        0 => (0x10, SPEECH_PHONEME_LIST),
        2 => (0x11, SPEECH_MODIFIER_LIST),
        3 => (1, SPEECH_CUSTOM_LIST),
        _ => return,
    };
    with_stack_keyframe(e, kind, count, |e, keyframe| {
        set_time_and_add(e, keyframe, time, at(this, list), |_| {});
    });
}

// Typed from 0064ae60
/// `ClearKeyframeLists` (`thiscall(this, expression, phonemes, modifiers, custom)`, vtable +0xfc):
/// the speech lists (+0x100) and the anim lists (+0x104), both with the four flags.
pub fn clear_keyframe_lists(
    e: &mut Engine,
    this: Ptr,
    expression: u8,
    phonemes: u8,
    modifiers: u8,
    custom: u8,
) {
    let flags = args![
        u32::from(expression),
        u32::from(phonemes),
        u32::from(modifiers),
        u32::from(custom)
    ];
    e.vcall(this.addr(), VT_CLEAR_SPEECH_KEYFRAME_LISTS, &flags);
    e.vcall(this.addr(), VT_CLEAR_ANIM_KEYFRAME_LISTS, &flags);
}

/// Every keyframe of `list` deleted (slot 0 with 1) and its head removed, until it is empty.
fn delete_list_keyframes(e: &mut Engine, list: u32) {
    if list_count(e, list) == 0 {
        return;
    }
    let element = e.call(LIST_HEAD_ELEMENT, &args![list]).u32();
    let mut keyframe = e.mem.u32(element);
    while keyframe != 0 {
        e.vcall(keyframe, KF_DELETE, &args![1u32]);
        e.call(LIST_REMOVE_HEAD, &args![list]);
        keyframe = list_head(e, list);
    }
}

// Typed from 0064aec0
/// `ClearSpeechKeyframeLists` (`thiscall(this, expression, phonemes, modifiers, custom)`, vtable
/// +0x100): `expression` clears the expression target (+0x120); `modifiers`, `phonemes` and
/// `custom` delete every keyframe of their speech lists, in that order.
pub fn clear_speech_keyframe_lists(
    e: &mut Engine,
    this: Ptr,
    expression: u8,
    phonemes: u8,
    modifiers: u8,
    custom: u8,
) {
    if expression != 0 {
        e.vcall(this.addr(), VT_CLEAR_EXPRESSION_TARGET, &[]);
    }
    if modifiers != 0 {
        delete_list_keyframes(e, at(this, SPEECH_MODIFIER_LIST));
    }
    if phonemes != 0 {
        delete_list_keyframes(e, at(this, SPEECH_PHONEME_LIST));
    }
    if custom != 0 {
        delete_list_keyframes(e, at(this, SPEECH_CUSTOM_LIST));
    }
}

// Typed from 0064b0f0
/// `IsSpeechKeyframeListEmpty` (`thiscall(this, kind)`, vtable +0x108): whether the speech list of
/// `kind` (0 phonemes, 2 modifiers, 3 custom) has no items; true for any other kind.
pub fn is_speech_keyframe_list_empty(e: &mut Engine, this: Ptr, kind: u32) -> bool {
    let list = match kind {
        0 => SPEECH_PHONEME_LIST,
        2 => SPEECH_MODIFIER_LIST,
        3 => SPEECH_CUSTOM_LIST,
        _ => return true,
    };
    list_count(e, at(this, list)) == 0
}

/// A new expression keyframe (0x14 bytes, type 1, 15 weights), or null when the allocation fails.
fn new_expression_keyframe(e: &mut Engine) -> u32 {
    let block = e.call(ALLOCATE, &args![0x14u32]).u32();
    if block == 0 {
        0
    } else {
        typed_call!(
            FAMILY,
            0x0064_eb60,
            keyframe::construct(e, Ptr::new(block), 1, 0xf)
        )
        .addr()
    }
}

/// `pTargetExpressionData` made ready: its data cleared (+0x20) when there is one, else a new
/// expression keyframe zeroed (+0x38; the exe calls through it unchecked).
fn prepare_expression_target(e: &mut Engine, this: Ptr) {
    let target = e.mem.u32(at(this, TARGET_EXPRESSION));
    if target != 0 {
        keyframe_clear_data(e, target);
        return;
    }
    let target = new_expression_keyframe(e);
    e.mem.set_u32(at(this, TARGET_EXPRESSION), target);
    e.vcall(target, KF_SET_TO_ZERO, &[]);
}

/// The target cleared (+0x120) when the current target keyframe compares false with it (+0x2c).
fn finish_expression_target(e: &mut Engine, this: Ptr) {
    let target = e.mem.u32(at(this, TARGET_EXPRESSION));
    if !e
        .vcall(at(this, CURRENT_TARGET), KF_COMPARE, &args![target])
        .bool()
    {
        e.vcall(this.addr(), VT_CLEAR_EXPRESSION_TARGET, &[]);
    }
}

// Typed from 0064b160
/// `SetExpressionTarget(const float *)` (`thiscall(this, values)`, vtable +0x118): dead or without
/// values, only the target cleared (+0x120); otherwise the old target deleted (slot 0 with 1), a
/// new expression keyframe with the 15 values, and the target cleared when the current target
/// compares false with it.
pub fn set_expression_target_values(e: &mut Engine, this: Ptr, values: Ptr) {
    if byte(e, this, DEAD) != 0 || values.is_null() {
        e.vcall(this.addr(), VT_CLEAR_EXPRESSION_TARGET, &[]);
        return;
    }
    let old = e.mem.u32(at(this, TARGET_EXPRESSION));
    if old != 0 {
        e.vcall(old, KF_DELETE, &args![1u32]);
    }
    let target = new_expression_keyframe(e);
    e.mem.set_u32(at(this, TARGET_EXPRESSION), target);
    for i in 0..0xfu32 {
        let value = x87_quiet(e.mem.f32(values.addr().wrapping_add(4 * i)));
        let target = e.mem.u32(at(this, TARGET_EXPRESSION));
        set_weight(e, target, i, value);
    }
    finish_expression_target(e, this);
}

// Typed from 0064b2b0
/// `SetExpressionTarget(expression, value)` (`thiscall`, vtable +0x114): for an expression in `[-1,
/// 15]` and a value in `[0, 1]` (a NaN passes), the target made ready; for a real expression and a
/// value other than 0 that weight set in it, and the target cleared when the current target compares
/// false with it.
pub fn set_expression_target(e: &mut Engine, this: Ptr, expression: i32, value: f32) {
    if !(-1..=0xf).contains(&expression) || value < 0.0 || value > 1.0 {
        return;
    }
    prepare_expression_target(e, this);
    if expression == -1 || value == 0.0 {
        return;
    }
    let target = e.mem.u32(at(this, TARGET_EXPRESSION));
    set_weight(e, target, expression as u32, x87_quiet(value));
    finish_expression_target(e, this);
}

// Typed from 0064b400
/// `SetExpressionTargetFromMood` (`thiscall(this, mood, unused)`, vtable +0x11c): the target made
/// ready; unless dead, expression `mood + 5` set to 1.0 for moods 0 to 7, and the target cleared when
/// the current target compares false with it.
pub fn set_expression_target_from_mood(e: &mut Engine, this: Ptr, mood: u32, _unused: u32) {
    prepare_expression_target(e, this);
    if byte(e, this, DEAD) != 0 {
        return;
    }
    if mood <= 7 {
        let target = e.mem.u32(at(this, TARGET_EXPRESSION));
        set_weight(e, target, mood + 5, 1.0);
    }
    finish_expression_target(e, this);
}

// Typed from 0064b5e0
/// `ClearExpressionTarget` (`thiscall(this)`, vtable +0x120): `pTargetExpressionData` deleted (slot
/// 0 with 1) when set, and cleared.
pub fn clear_expression_target(e: &mut Engine, this: Ptr) {
    let target = e.mem.u32(at(this, TARGET_EXPRESSION));
    if target != 0 {
        e.vcall(target, KF_DELETE, &args![1u32]);
    }
    e.mem.set_u32(at(this, TARGET_EXPRESSION), 0);
}

/// `values` filled with zeros (`00653dc0`), the eyelids (0 and 1) set to `lids`.
fn eyelids(e: &mut Engine, values: Ptr, lids: u32) {
    e.call(FILL_VALUES, &args![values, 0x11u32, 0u32]);
    e.mem.set_u32(values.addr(), lids);
    e.mem.set_u32(values.addr().wrapping_add(4), lids);
}

/// The automatic blink: three modifiers keyframes of eyelids at 0, 1, 0, after a random delay in
/// `[fBlinkDelayMin, fBlinkDelayMax]`, `fBlinkDownTime` and `fBlinkUpTime`.
fn add_blink(e: &mut Engine, this: Ptr) {
    let max = setting(e, F_BLINK_DELAY_MAX);
    let min = setting(e, F_BLINK_DELAY_MIN);
    let span = x87_store32(x87_sub(x87_load32(e.mem.u32(max)), x87_m32(e.mem.u32(min))));
    let base = this.addr();
    e.with_stack(0x44, |e, values| {
        eyelids(e, values, FLOAT_ZERO);
        let min = setting(e, F_BLINK_DELAY_MIN);
        let random = e.call(RANDOM_UNIT, &[]).st0;
        let delay = x87_store32(x87_add(
            x87_mul(random, x87_m32(span)),
            x87_m32(e.mem.u32(min)),
        ));
        e.vcall(
            base,
            VT_ADD_MODIFIERS_KEYFRAME,
            &args![values, x87_quiet_bits(delay)],
        );
        eyelids(e, values, FLOAT_ONE);
        let down = x87_quiet_bits(setting_bits(e, F_BLINK_DOWN_TIME));
        e.vcall(base, VT_ADD_MODIFIERS_KEYFRAME, &args![values, down]);
        eyelids(e, values, FLOAT_ZERO);
        let up = x87_quiet_bits(setting_bits(e, F_BLINK_UP_TIME));
        e.vcall(base, VT_ADD_MODIFIERS_KEYFRAME, &args![values, up]);
    });
}

/// Whether the anim keyframe counts: when the head was culled this frame but not the last, else its
/// `IsTargetAvailable` (+0x40).
fn anim_available(e: &mut Engine, this: Ptr, anim: u32) -> bool {
    if byte(e, this, ANIM_HEAD_CULLED_LAST_FRAME) == 0 && byte(e, this, ANIM_HEAD_CULLED) != 0 {
        return true;
    }
    if slot_target(e, anim, KF_IS_TARGET_AVAILABLE) == OWN_IS_TARGET_AVAILABLE {
        typed_call!(
            FAMILY,
            0x0064_f880,
            keyframe::is_target_available(e, Ptr::new(anim))
        )
    } else {
        e.vcall(anim, KF_IS_TARGET_AVAILABLE, &[]).bool()
    }
}

/// `CopyFrom` (+0x28) of `source` into `keyframe`.
fn copy_keyframe_from(e: &mut Engine, keyframe: u32, source: u32) {
    if slot_target(e, keyframe, KF_COPY_FROM) == OWN_COPY_FROM {
        typed_call!(
            FAMILY,
            0x0064_f5b0,
            keyframe::copy_from(e, Ptr::new(keyframe), source)
        );
    } else {
        e.vcall(keyframe, KF_COPY_FROM, &args![source]);
    }
}

/// `MergeMorphDataFrom(source, weight, skip_unset, keep_unset)` (+0x1c) into `keyframe`.
fn merge_keyframes(
    e: &mut Engine,
    keyframe: u32,
    source: u32,
    weight: u32,
    skip: u8,
    keep: u8,
) -> bool {
    if slot_target(e, keyframe, KF_MERGE) == OWN_MERGE {
        typed_call!(
            FAMILY,
            0x0064_eea0,
            keyframe::merge_morph_data_from(
                e,
                Ptr::new(keyframe),
                source,
                f32::from_bits(weight),
                skip,
                keep
            )
        )
    } else {
        let flags = [skip, keep].map(u32::from);
        e.vcall(
            keyframe,
            KF_MERGE,
            &args![source, weight, flags[0], flags[1]],
        )
        .bool()
    }
}

/// One morph type of `Update`: the combined keyframe copies the moved keyframe (merging the anim one
/// at 1.0 when it counts) or the anim one alone; whether either happened.
fn combine(e: &mut Engine, this: Ptr, moved: bool, from: u32, anim: u32, combined: u32) -> bool {
    let available = anim_available(e, this, anim);
    if moved {
        copy_keyframe_from(e, combined, from);
        if available {
            merge_keyframes(e, combined, anim, FLOAT_ONE, 0, 0);
        }
    } else if available {
        copy_keyframe_from(e, combined, anim);
    }
    moved || available
}

// Typed from 0064b630
/// `Update` (`thiscall(this, seconds)`, vtable +0x128): under the lock, an automatic blink when eye
/// tracking is on, the face alive, no modifiers keyframe queued, the blink settings positive with
/// `fBlinkDelayMin <= fBlinkDelayMax` and modifier 8 below `fLookDownDisableBlinkingAmt`. With a
/// positive `seconds` the expression moved toward its target (+0x3c), the target cleared when
/// neither it nor the anim expression moved, each speech list stepped (`UpdateKeyframeList`) and
/// combined with its anim keyframe, and `bChangedLastUpdate` set to whether anything moved. Always
/// `bAnimHeadCulled` copied to `bAnimHeadCulledLastFrame`; answers `bChangedLastUpdate`.
pub fn update(e: &mut Engine, this: Ptr, seconds: f32) -> u8 {
    lock_refs(e, this);
    let elapsed = x87_quiet(seconds);
    let look_down = weight(e, at(this, MODIFIERS), 8);
    if typed_call!(FAMILY, 0x0064_bcb0, eye_tracking_on(e)) != 0
        && byte(e, this, DEAD) == 0
        && typed_call!(
            scene::FAMILY,
            0x0076_b610,
            scene::helpers::word_8_is_zero(e, Ptr::new(at(this, SPEECH_MODIFIER_LIST)))
        )
        && f32::from_bits(setting_bits(e, F_BLINK_DOWN_TIME)) > 0.0
        && f32::from_bits(setting_bits(e, F_BLINK_UP_TIME)) > 0.0
        && f32::from_bits(setting_bits(e, F_BLINK_DELAY_MIN)) > 0.0
    {
        let max = setting(e, F_BLINK_DELAY_MAX);
        let min = setting(e, F_BLINK_DELAY_MIN);
        if e.mem.f32(min) <= e.mem.f32(max) {
            let limit = f32::from_bits(setting_bits(e, F_LOOK_DOWN_DISABLE_BLINKING_AMT));
            if limit > look_down {
                add_blink(e, this);
            }
        }
    }
    if seconds > 0.0 {
        e.mem.set_u8(at(this, CHANGED_LAST_UPDATE), 0);
        let target = e.mem.u32(at(this, TARGET_EXPRESSION));
        let current = at(this, CURRENT_TARGET);
        let moved = if slot_target(e, current, KF_UPDATE_TO_TARGET) == OWN_UPDATE_TO_TARGET {
            typed_call!(
                FAMILY,
                0x0064_f900,
                keyframe::update_to_target(e, Ptr::new(current), elapsed, target)
            )
        } else {
            e.vcall(
                current,
                KF_UPDATE_TO_TARGET,
                &args![elapsed.to_bits(), target],
            )
            .bool()
        };
        let anim = at(this, ANIM_EXPRESSION);
        let available = anim_available(e, this, anim);
        if !available && !moved {
            e.vcall(this.addr(), VT_CLEAR_EXPRESSION_TARGET, &[]);
        }
        let expression = at(this, EXPRESSION);
        if moved {
            copy_keyframe_from(e, expression, current);
            if available {
                merge_keyframes(e, expression, anim, FLOAT_ONE, 0, 0);
            }
        } else if available {
            copy_keyframe_from(e, expression, anim);
        }
        let mut any = moved || available;
        for (list, speech, anim, combined) in SPEECH_TYPES {
            let stepped = typed_call!(
                FAMILY,
                0x0064_ca60,
                update_keyframe_list(
                    e,
                    elapsed,
                    Ptr::new(at(this, list)),
                    Ptr::new(at(this, speech)),
                    0u8
                )
            ) != 0;
            let changed = combine(
                e,
                this,
                stepped,
                at(this, speech),
                at(this, anim),
                at(this, combined),
            );
            any = any || changed;
        }
        e.mem.set_u8(at(this, CHANGED_LAST_UPDATE), u8::from(any));
    }
    let culled = byte(e, this, ANIM_HEAD_CULLED);
    e.mem.set_u8(at(this, ANIM_HEAD_CULLED_LAST_FRAME), culled);
    unlock_refs(e, this);
    byte(e, this, CHANGED_LAST_UPDATE)
}

// Typed from 0064bcb0
/// The global byte at `011d59e0` (`cdecl`), eye tracking and blinking on.
pub fn eye_tracking_on(e: &mut Engine) -> u8 {
    e.global(EYE_TRACKING_ENABLED)
}

// Typed from 0064bcc0
/// `SetHeadTrackVector` (`thiscall(this, x, y, z, unused)`, the vector by value, vtable +0xc0): when
/// the current vector (+0x124) is the rest point at `011f426c` and the new one is not
/// (`004390c0`, `00439090`), the tracking state (+0x174) 1 and its timer (+0x178) 0; when the new one
/// is the rest point the state 0. Then the vector stored and `bShouldHeadTrack` set.
pub fn set_head_track_vector(e: &mut Engine, this: Ptr, x: f32, y: f32, z: f32, _unused: u32) {
    e.with_stack(0xc, |e, vector| {
        let vector = vector.addr();
        e.mem.set_u32(vector, x.to_bits());
        e.mem.set_u32(vector.wrapping_add(4), y.to_bits());
        e.mem.set_u32(vector.wrapping_add(8), z.to_bits());
        let current = at(this, HEAD_TRACK_VECTOR);
        if e.call(POINT_EQUAL, &args![current, HEAD_TRACK_ZERO_POINT])
            .bool()
            && e.call(POINT_NOT_EQUAL, &args![vector, HEAD_TRACK_ZERO_POINT])
                .bool()
        {
            e.mem.set_u32(at(this, TRACKING_STATE), 1);
            e.mem.set_u32(at(this, JUST_ACQUIRED_TIMER), FLOAT_ZERO);
        }
        if e.call(POINT_EQUAL, &args![vector, HEAD_TRACK_ZERO_POINT])
            .bool()
        {
            e.mem.set_u32(at(this, TRACKING_STATE), 0);
        }
    });
    e.mem.set_u32(at(this, HEAD_TRACK_VECTOR), x.to_bits());
    e.mem.set_u32(at(this, HEAD_TRACK_VECTOR + 4), y.to_bits());
    e.mem.set_u32(at(this, HEAD_TRACK_VECTOR + 8), z.to_bits());
    e.mem.set_u8(at(this, SHOULD_HEAD_TRACK), 1);
}

// Typed from 0064bd60
/// `ClearHeadTracking` (`thiscall(this, full_track_update)`, vtable +0xc4): the rest point at
/// `011f426c` copied into the head-track vector, `bFullTrackUpdate` (+0x188) stored.
pub fn clear_head_tracking(e: &mut Engine, this: Ptr, full_track_update: u8) {
    for word in [0u32, 4, 8] {
        let value = e.mem.u32(HEAD_TRACK_ZERO_POINT + word);
        e.mem.set_u32(at(this, HEAD_TRACK_VECTOR + word), value);
    }
    e.mem.set_u8(at(this, FULL_TRACK_UPDATE), full_track_update);
}

// Typed from 0064bda0
/// `GetCurrentExpression` (`thiscall(this)`): the expression from -1 to 14 (asked through +0x94)
/// with the largest weight in `(0, 1]`, the first on ties; -1 when none.
pub fn current_expression(e: &mut Engine, this: Ptr) -> i32 {
    let mut best_index = -1i32;
    let mut best = 0.0f32;
    let own = slot_target(e, this.addr(), VT_GET_EXPRESSION_VALUE) == OWN_GET_EXPRESSION_VALUE;
    for expression in -1..0xf {
        let level = if own {
            typed_call!(
                FAMILY,
                0x0064_99e0,
                apply::expression_value(e, this, expression)
            )
        } else {
            f32::from_bits(x87_store32(
                e.vcall(this.addr(), VT_GET_EXPRESSION_VALUE, &args![expression])
                    .st0,
            ))
        };
        let level = x87_quiet(level);
        if level > 0.0 && level <= 1.0 && best < level {
            best = level;
            best_index = expression;
        }
    }
    best_index
}

// Typed from 0064be40
/// `UpdateEyeTracking` (`thiscall(this, seconds, unused)`): under the lock and unless dead, the eye
/// heading and pitch moved toward the desired ones (with the current expression's eye drift for an
/// expression below 15) by at most `fTrackSpeed * seconds` each, and applied (`SetEyePosition`).
/// Whether it ran (alive).
pub fn update_eye_tracking(e: &mut Engine, this: Ptr, seconds: f32, _unused: u32) -> u8 {
    lock_refs(e, this);
    let alive = u8::from(byte(e, this, DEAD) == 0);
    if alive != 0 {
        let expression = typed_call!(FAMILY, 0x0064_bda0, current_expression(e, this));
        e.with_stack(0x10, |e, locals| {
            let heading = locals;
            let pitch = locals.byte_add(4);
            let heading_step = locals.byte_add(8);
            let pitch_step = locals.byte_add(0xc);
            let desired = e.mem.u32(at(this, DESIRED_EYE_HEADING));
            e.mem.set_u32(heading.addr(), x87_quiet_bits(desired));
            let desired = e.mem.u32(at(this, DESIRED_EYE_PITCH));
            e.mem.set_u32(pitch.addr(), x87_quiet_bits(desired));
            if expression < 0xf {
                typed_call!(
                    FAMILY,
                    0x0064_bf90,
                    modify_eye_heading_and_pitch(
                        e,
                        this,
                        expression,
                        heading,
                        pitch,
                        x87_quiet(seconds)
                    )
                );
            }
            let step = x87_sub(
                x87_load32(e.mem.u32(heading.addr())),
                x87_m32(e.mem.u32(at(this, CURRENT_EYE_HEADING))),
            );
            e.mem.set_u32(heading_step.addr(), x87_store32(step));
            let step = x87_sub(
                x87_load32(e.mem.u32(pitch.addr())),
                x87_m32(e.mem.u32(at(this, CURRENT_EYE_PITCH))),
            );
            e.mem.set_u32(pitch_step.addr(), x87_store32(step));
            let speed = setting_bits(e, F_TRACK_SPEED);
            let limit = x87_quiet_bits(x87_store32(x87_mul(
                x87_load32(speed),
                x87_m32(seconds.to_bits()),
            )));
            let negative = limit ^ 0x8000_0000;
            clamp(e, heading_step.addr(), negative, limit);
            clamp(e, pitch_step.addr(), negative, limit);
            let heading = x87_store32(x87_add(
                x87_load32(e.mem.u32(at(this, CURRENT_EYE_HEADING))),
                x87_m32(e.mem.u32(heading_step.addr())),
            ));
            e.mem.set_u32(at(this, CURRENT_EYE_HEADING), heading);
            let pitch = x87_store32(x87_add(
                x87_load32(e.mem.u32(at(this, CURRENT_EYE_PITCH))),
                x87_m32(e.mem.u32(pitch_step.addr())),
            ));
            e.mem.set_u32(at(this, CURRENT_EYE_PITCH), pitch);
        });
        let heading = x87_quiet(e.mem.f32(at(this, CURRENT_EYE_HEADING)));
        let pitch = x87_quiet(e.mem.f32(at(this, CURRENT_EYE_PITCH)));
        typed_call!(
            FAMILY,
            0x0064_c410,
            set_eye_position(e, this, heading, pitch)
        );
    }
    unlock_refs(e, this);
    alive
}

/// A random float in `[min, max]` of the two settings.
fn random_setting_range(e: &mut Engine, max_setting: u32, min_setting: u32) -> u32 {
    let max = setting_float(e, max_setting);
    let min = setting_float(e, min_setting);
    random_float(e, min, max)
}

/// A random float between the two float constants.
fn random_time(e: &mut Engine, low: u32, high: u32) -> u32 {
    let (low, high) = (constant_bits(e, low), constant_bits(e, high));
    random_float(e, low, high)
}

/// A new drift: a timer between `long` and `last`, and no drift; or by chance a timer between the
/// short pair and a pitch and heading from the four settings.
fn drift(e: &mut Engine, this: Ptr, long: (u32, u32), settings: [u32; 4]) {
    if random_chance(e, EYE_CHANCE) {
        let time = random_time(e, long.0, long.1);
        e.mem.set_u32(at(this, EYE_OFFSET_TIMER), time);
        e.mem.set_u32(at(this, EYE_OFFSET_HEADING), FLOAT_ZERO);
        e.mem.set_u32(at(this, EYE_OFFSET_PITCH), FLOAT_ZERO);
    } else {
        let time = random_time(e, EYE_TIME_C, EYE_TIME_D);
        e.mem.set_u32(at(this, EYE_OFFSET_TIMER), time);
        let offset = random_setting_range(e, settings[0], settings[1]);
        e.mem.set_u32(at(this, EYE_OFFSET_PITCH), offset);
        let offset = random_setting_range(e, settings[2], settings[3]);
        e.mem.set_u32(at(this, EYE_OFFSET_HEADING), offset);
    }
}

// Typed from 0064bf90
/// `ModifyEyeHeadingAndPitchBasedOnExpression` (`thiscall(this, expression, heading, pitch,
/// seconds)`): the drift timer counted down by `seconds`; when it runs out (at or below 0, not a NaN) a new drift
/// for the expression (the exe's jump tables at `0064c3e4`/`0064c3fc`: -1, 0, 8 and 11 angry, 2 and
/// 4 happy, 3, 9 and 12 sad, 5 neutral, 1 and 6 a heading-only fear drift, others none) with a new
/// random timer; the drift added to `*heading` and `*pitch`.
pub fn modify_eye_heading_and_pitch(
    e: &mut Engine,
    this: Ptr,
    expression: i32,
    heading: Ptr,
    pitch: Ptr,
    seconds: f32,
) {
    let timer = x87_store32(x87_sub(
        x87_load32(e.mem.u32(at(this, EYE_OFFSET_TIMER))),
        x87_m32(seconds.to_bits()),
    ));
    e.mem.set_u32(at(this, EYE_OFFSET_TIMER), timer);
    if f32::from_bits(timer) <= 0.0 {
        match expression.wrapping_add(1) as u32 {
            0 | 1 | 9 | 12 => drift(
                e,
                this,
                (EYE_TIME_A, EYE_TIME_B),
                [
                    F_EYE_PITCH_MAX_ANGRY,
                    F_EYE_PITCH_MIN_ANGRY,
                    F_EYE_HEADING_MAX_ANGRY,
                    F_EYE_HEADING_MIN_ANGRY,
                ],
            ),
            3 | 5 => drift(
                e,
                this,
                (EYE_TIME_B, EYE_TIME_E),
                [
                    F_EYE_PITCH_MAX_HAPPY,
                    F_EYE_PITCH_MIN_HAPPY,
                    F_EYE_HEADING_MAX_HAPPY,
                    F_EYE_HEADING_MIN_HAPPY,
                ],
            ),
            6 => drift(
                e,
                this,
                (EYE_TIME_B, EYE_TIME_E),
                [
                    F_EYE_PITCH_MAX_NEUTRAL,
                    F_EYE_PITCH_MIN_NEUTRAL,
                    F_EYE_HEADING_MAX_NEUTRAL,
                    F_EYE_HEADING_MIN_NEUTRAL,
                ],
            ),
            4 | 10 | 13 => {
                let time = random_time(e, EYE_TIME_A, EYE_TIME_B);
                e.mem.set_u32(at(this, EYE_OFFSET_TIMER), time);
                if random_chance(e, EYE_CHANCE) {
                    e.mem.set_u32(at(this, EYE_OFFSET_HEADING), FLOAT_ZERO);
                    e.mem.set_u32(at(this, EYE_OFFSET_PITCH), FLOAT_ZERO);
                } else {
                    let offset = random_setting_range(e, F_EYE_PITCH_MAX_SAD, F_EYE_PITCH_MIN_SAD);
                    e.mem.set_u32(at(this, EYE_OFFSET_PITCH), offset);
                    let offset =
                        random_setting_range(e, F_EYE_HEADING_MAX_SAD, F_EYE_HEADING_MIN_SAD);
                    e.mem.set_u32(at(this, EYE_OFFSET_HEADING), offset);
                }
            }
            2 | 7 => {
                let time = random_time(e, EYE_TIME_C, EYE_TIME_D);
                e.mem.set_u32(at(this, EYE_OFFSET_TIMER), time);
                e.mem.set_u32(at(this, EYE_OFFSET_PITCH), FLOAT_ZERO);
                if random_chance(e, EYE_TIME_C) {
                    e.mem.set_u32(at(this, EYE_OFFSET_HEADING), FLOAT_ZERO);
                } else {
                    let offset =
                        random_setting_range(e, F_EYE_HEADING_MAX_FEAR, F_EYE_HEADING_MIN_FEAR);
                    e.mem.set_u32(at(this, EYE_OFFSET_HEADING), offset);
                }
            }
            _ => {}
        }
    }
    let value = x87_store32(x87_add(
        x87_load32(e.mem.u32(heading.addr())),
        x87_m32(e.mem.u32(at(this, EYE_OFFSET_HEADING))),
    ));
    e.mem.set_u32(heading.addr(), value);
    let value = x87_store32(x87_add(
        x87_load32(e.mem.u32(pitch.addr())),
        x87_m32(e.mem.u32(at(this, EYE_OFFSET_PITCH))),
    ));
    e.mem.set_u32(pitch.addr(), value);
}

/// An eye angle as the two modifier weights: a non-negative angle as `up` over the maximum with
/// `down` 0, a negative one (or a NaN) as `down` over the minimum with `up` 0.
fn eye_weights(e: &mut Engine, modifiers: u32, angle: u32, min: u32, max: u32, up: u32, down: u32) {
    if f32::from_bits(angle) >= 0.0 {
        let ratio = x87_store32(x87_div(x87_load32(angle), x87_m32(e.mem.u32(max))));
        set_weight(e, modifiers, up, f32::from_bits(x87_quiet_bits(ratio)));
        set_weight(e, modifiers, down, 0.0);
    } else {
        set_weight(e, modifiers, up, 0.0);
        let ratio = x87_store32(x87_div(x87_load32(angle), x87_m32(e.mem.u32(min))));
        set_weight(e, modifiers, down, f32::from_bits(x87_quiet_bits(ratio)));
    }
}

// Typed from 0064c410
/// `SetEyePosition` (`thiscall(this, heading, pitch)`): when eye tracking is on, the angles clamped
/// into the eye ranges (`GetTrackEyeXYMinMax`, `GetTrackEyeZMinMax`) and written as modifier
/// weights (the heading as 10 or 9, the pitch as 11 or 8), then stored as the current eye angles.
pub fn set_eye_position(e: &mut Engine, this: Ptr, heading: f32, pitch: f32) {
    if typed_call!(FAMILY, 0x0064_bcb0, eye_tracking_on(e)) == 0 {
        return;
    }
    let modifiers = at(this, MODIFIERS);
    e.with_stack(0x18, |e, locals| {
        let heading_arg = locals.addr();
        let pitch_arg = locals.addr().wrapping_add(4);
        let xy_min = locals.byte_add(8);
        let xy_max = locals.byte_add(0xc);
        let z_min = locals.byte_add(0x10);
        let z_max = locals.byte_add(0x14);
        e.mem.set_u32(heading_arg, heading.to_bits());
        e.mem.set_u32(pitch_arg, pitch.to_bits());
        typed_call!(FAMILY, 0x0064_9f00, track_eye_xy_min_max(e, xy_min, xy_max));
        typed_call!(FAMILY, 0x0064_9f70, track_eye_z_min_max(e, z_min, z_max));
        let (low, high) = (
            x87_quiet_bits(e.mem.u32(xy_min.addr())),
            x87_quiet_bits(e.mem.u32(xy_max.addr())),
        );
        clamp(e, heading_arg, low, high);
        let (low, high) = (
            x87_quiet_bits(e.mem.u32(z_min.addr())),
            x87_quiet_bits(e.mem.u32(z_max.addr())),
        );
        clamp(e, pitch_arg, low, high);
        let heading = e.mem.u32(heading_arg);
        eye_weights(e, modifiers, heading, xy_min.addr(), xy_max.addr(), 10, 9);
        let pitch = e.mem.u32(pitch_arg);
        eye_weights(e, modifiers, pitch, z_min.addr(), z_max.addr(), 11, 8);
        e.mem
            .set_u32(at(this, CURRENT_EYE_HEADING), x87_quiet_bits(heading));
        e.mem
            .set_u32(at(this, CURRENT_EYE_PITCH), x87_quiet_bits(pitch));
    });
}

/// A new copy of `keyframe` (0x14 bytes, `0064ec10`), or null when the allocation fails.
fn copy_keyframe(e: &mut Engine, keyframe: u32) -> u32 {
    let block = e.call(ALLOCATE, &args![0x14u32]).u32();
    if block == 0 {
        0
    } else {
        typed_call!(
            FAMILY,
            0x0064_ec10,
            keyframe::construct_copy(e, Ptr::new(block), keyframe)
        )
        .addr()
    }
}

// Typed from 0064c5a0
/// The copy (`thiscall(this)`): a new object (0x1c0 bytes, `00aa13e0`, constructed by `00649680`,
/// null when the allocation fails; written through unchecked) with the twelve current keyframes
/// assigned (`0064fcd0`, in the exe's order), the head-track vector, the flags `bChangedLastUpdate`,
/// `bFullTrackUpdate`, `bMustUpdate`, `bAnimHeadCulled` and `bAnimHeadCulledLastFrame`, a copy of the
/// target (or null), and each keyframe of the three speech lists copied when it is a multiple one
/// (+0x44; else null) and added to the same list of the copy. Answers the copy.
pub fn copy(e: &mut Engine, this: Ptr) -> Ptr {
    let block = e.call(NI_ALLOCATE, &args![0x1c0u32]).u32();
    let copy = if block == 0 {
        0
    } else {
        e.call(CONSTRUCT, &args![block]).u32()
    };
    for offset in [
        CURRENT_TARGET,
        ANIM_EXPRESSION,
        EXPRESSION,
        0x94,
        0x38,
        MODIFIERS,
        0xc8,
        0x4c,
        0xdc,
        0xfc,
        0x60,
        0x110,
    ] {
        typed_call!(
            FAMILY,
            0x0064_fcd0,
            keyframe::assign(
                e,
                Ptr::new(copy.wrapping_add(offset)),
                Ptr::new(at(this, offset))
            )
        );
    }
    for offset in [
        HEAD_TRACK_VECTOR,
        HEAD_TRACK_VECTOR + 4,
        HEAD_TRACK_VECTOR + 8,
    ] {
        let value = e.mem.u32(at(this, offset));
        e.mem.set_u32(copy.wrapping_add(offset), value);
    }
    for offset in [
        CHANGED_LAST_UPDATE,
        FULL_TRACK_UPDATE,
        MUST_UPDATE,
        ANIM_HEAD_CULLED,
        ANIM_HEAD_CULLED_LAST_FRAME,
    ] {
        let value = byte(e, this, offset);
        e.mem.set_u8(copy.wrapping_add(offset), value);
    }
    let target = e.mem.u32(at(this, TARGET_EXPRESSION));
    let target_copy = if target == 0 {
        0
    } else {
        copy_keyframe(e, target)
    };
    e.mem
        .set_u32(copy.wrapping_add(TARGET_EXPRESSION), target_copy);
    for list in [
        SPEECH_MODIFIER_LIST,
        SPEECH_PHONEME_LIST,
        SPEECH_CUSTOM_LIST,
    ] {
        let source = Ptr::new(at(this, list));
        let mut item = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, source));
        while item != 0 {
            let element = typed_call!(
                multibound::FAMILY,
                0x0063_17a0,
                multibound::getters::item_address(e, source, Ptr::new(item))
            );
            let keyframe = e.mem.u32(element);
            let added = if e.vcall(keyframe, KF_IS_MULTIPLE, &[]).bool() {
                copy_keyframe(e, keyframe)
            } else {
                0
            };
            e.with_stack(4, |e, slot| {
                e.mem.set_u32(slot.addr(), added);
                e.call(LIST_ADD_TAIL, &args![copy.wrapping_add(list), slot]);
            });
            item = typed_call!(
                multibound::FAMILY,
                0x007b_52d0,
                multibound::getters::next_position(e, source, Ptr::new(item))
            );
        }
    }
    Ptr::new(copy)
}

// Typed from 0064ca60
/// `UpdateKeyframeList` (static, `cdecl(seconds, list, current, flag)`): `current` advanced through
/// the queued keyframes of `list` by `seconds`. 0 without a list or keyframe, or when the head
/// keyframe's type differs from `current`'s; with an empty list `current`'s time set to 0.
/// Otherwise `current`'s time grows by `seconds`; each queued keyframe whose time is reached is
/// merged in fully (+0x1c at 1.0), its time taken off `current`'s, and deleted; a remaining head is
/// merged in by the fraction of its time reached, else `current`'s time set to 0. Whether any merge
/// changed something.
#[allow(clippy::neg_cmp_op_on_partial_ord)] // NaN-aware as the exe.
pub fn update_keyframe_list(e: &mut Engine, seconds: f32, list: Ptr, current: Ptr, flag: u8) -> u8 {
    let (list, current) = (list.addr(), current.addr());
    if current == 0 || list == 0 {
        return 0;
    }
    if list_count(e, list) != 0 {
        let element = e.call(LIST_HEAD_ELEMENT, &args![list]).u32();
        if e.mem.u32(element) != 0 {
            let element = e.call(LIST_HEAD_ELEMENT, &args![list]).u32();
            let head = e.mem.u32(element);
            let head_type = e.vcall(head, KF_GET_TYPE, &[]).u32();
            let own_type = e.vcall(current, KF_GET_TYPE, &[]).u32();
            if head_type != own_type {
                return 0;
            }
        }
    }
    if list_count(e, list) == 0 {
        keyframe_set_time_zero(e, current);
        return 0;
    }
    let mut changed = 0u8;
    let time = e.vcall(current, KF_GET_TIME, &[]).st0;
    let time = x87_store32(x87_add(time, x87_m32(seconds.to_bits())));
    e.vcall(current, KF_SET_TIME, &args![x87_quiet_bits(time)]);
    let element = e.call(LIST_HEAD_ELEMENT, &args![list]).u32();
    let mut keyframe = e.mem.u32(element);
    while keyframe != 0 {
        let own_time = e.vcall(current, KF_GET_TIME, &[]).st0;
        let its_time = e.vcall(keyframe, KF_GET_TIME, &[]).st0;
        if !(its_time <= own_time) {
            break;
        }
        changed |= u8::from(merge_keyframes(e, current, keyframe, FLOAT_ONE, 1, flag));
        let own_time = e.vcall(current, KF_GET_TIME, &[]).st0;
        let its_time = e.vcall(keyframe, KF_GET_TIME, &[]).st0;
        let rest = x87_store32(x87_sub(own_time, its_time));
        e.vcall(current, KF_SET_TIME, &args![x87_quiet_bits(rest)]);
        e.call(LIST_REMOVE_HEAD, &args![list]);
        e.vcall(keyframe, KF_DELETE, &args![1u32]);
        keyframe = list_head(e, list);
    }
    if keyframe != 0 {
        let own_time = e.vcall(current, KF_GET_TIME, &[]).st0;
        let its_time = e.vcall(keyframe, KF_GET_TIME, &[]).st0;
        let fraction = x87_quiet_bits(x87_store32(x87_div(own_time, its_time)));
        changed |= u8::from(merge_keyframes(e, current, keyframe, fraction, 1, flag));
    } else {
        keyframe_set_time_zero(e, current);
    }
    changed
}

// Typed from 0064cc90
/// `SetAnimHeadCulled` (`thiscall(this, culled)`): when it changes, a newly culled head first resets
/// the anim morphs at once (+0xbc, time 0, all four flags); `bAnimHeadCulled` stored.
pub fn set_anim_head_culled(e: &mut Engine, this: Ptr, culled: u8) {
    if culled == byte(e, this, ANIM_HEAD_CULLED) {
        return;
    }
    if culled != 0 {
        e.vcall(
            this.addr(),
            VT_RESET_ANIM_CURRENT_MORPHS,
            &args![FLOAT_ZERO, 1u32, 1u32, 1u32, 1u32],
        );
    }
    e.mem.set_u8(at(this, ANIM_HEAD_CULLED), culled);
}

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0064_9ba0, set_must_update(Ptr, u8)),
        entry!(0x0064_9bc0, get_dead(Ptr) -> u8),
        entry!(0x0064_9be0, set_anim_expression_value(Ptr, i32, f32)),
        entry!(0x0064_9c10, set_anim_modifier_value(Ptr, i32, f32)),
        entry!(0x0064_9c40, set_anim_phoneme_value(Ptr, i32, f32)),
        entry!(0x0064_9c70, set_anim_custom_morph_value(Ptr, i32, f32)),
        entry!(0x0064_9ca0, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0064_9ce0, destructor(Ptr)),
        entry!(0x0064_9e40, init_sdm()),
        entry!(0x0064_9ec0, kill_sdm()),
        entry!(0x0064_9f00, track_eye_xy_min_max(Ptr, Ptr)),
        entry!(0x0064_9f70, track_eye_z_min_max(Ptr, Ptr)),
        entry!(0x0064_9fe0, track_dead_zone_xy_min_max(Ptr, Ptr)),
        entry!(0x0064_a070, track_dead_zone_z_min_max(Ptr, Ptr)),
        entry!(0x0064_a100, modifier_values_as_rotation(Ptr, Ptr) -> bool),
        entry!(0x0064_a290, quaternion_differs(Ptr, Ptr) -> bool),
        entry!(0x0064_a310, reset_current_morphs(Ptr, f32, u8, u8, u8, u8, u8)),
        entry!(0x0064_a520, reset_speech_current_morphs(Ptr, f32, u8, u8, u8, u8, u8)),
        entry!(0x0064_a770, reset_anim_current_morphs(Ptr, f32, u8, u8, u8, u8)),
        entry!(0x0064_a920, set_dead(Ptr, u8, u8)),
        entry!(0x0064_aa00, add_phoneme_keyframe(Ptr, Ptr, f32)),
        entry!(0x0064_ab40, add_modifiers_keyframe(Ptr, Ptr, f32)),
        entry!(0x0064_ac30, add_custom_morph_keyframe(Ptr, Ptr, f32)),
        entry!(0x0064_ad20, add_speech_empty_keyframe(Ptr, u32, f32, u32)),
        entry!(0x0064_ae60, clear_keyframe_lists(Ptr, u8, u8, u8, u8)),
        entry!(0x0064_aec0, clear_speech_keyframe_lists(Ptr, u8, u8, u8, u8)),
        entry!(0x0064_b0f0, is_speech_keyframe_list_empty(Ptr, u32) -> bool),
        entry!(0x0064_b160, set_expression_target_values(Ptr, Ptr)),
        entry!(0x0064_b2b0, set_expression_target(Ptr, i32, f32)),
        entry!(0x0064_b400, set_expression_target_from_mood(Ptr, u32, u32)),
        entry!(0x0064_b5e0, clear_expression_target(Ptr)),
        entry!(0x0064_b630, update(Ptr, f32) -> u8),
        entry!(0x0064_bcb0, eye_tracking_on() -> u8),
        entry!(0x0064_bcc0, set_head_track_vector(Ptr, f32, f32, f32, u32)),
        entry!(0x0064_bd60, clear_head_tracking(Ptr, u8)),
        entry!(0x0064_bda0, current_expression(Ptr) -> i32),
        entry!(0x0064_be40, update_eye_tracking(Ptr, f32, u32) -> u8),
        entry!(0x0064_bf90, modify_eye_heading_and_pitch(Ptr, i32, Ptr, Ptr, f32)),
        entry!(0x0064_c410, set_eye_position(Ptr, f32, f32)),
        entry!(0x0064_c5a0, copy(Ptr) -> Ptr),
        entry!(0x0064_ca60, update_keyframe_list(f32, Ptr, Ptr, u8) -> u8),
        entry!(0x0064_cc90, set_anim_head_culled(Ptr, u8)),
    ]
}
