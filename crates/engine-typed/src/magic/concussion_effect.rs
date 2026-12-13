//! `ConcussionEffect` (the Xbox PDB unit `fallout shared/magic/concussioneffect`, translated in
//! `concussioneffect.rs`), native: the effect that applies a concussion to its target, with its
//! copy, target check, per-frame update and the apply check, and the image-space modifier it
//! triggers.
//!
//! **Native.** Calls into this family go through `typed_call!`; the target's vtable slots,
//! settings, audio and the process object stay by address.
//!
//! **Floats.** The timer adds through engine-core's x87 helpers at the running thread's
//! precision; its copies are quieted floats.

use super::FAMILY;
use crate::image;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_add, x87_load32, x87_m32, x87_quiet_bits, x87_store32};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

image! {
    /// `ConcussionEffect` (Xbox PDB), 0x4c bytes (the PC code allocates 0x4c): an
    /// `ActiveEffect` (0x48) and the timer.
    pub struct ConcussionEffect / ConcussionEffectImage: 0x4c {
        0x00 vtable: u32,
        0x04 padding_04: [u8; 4],
        /// `ActiveEffect::pSpell` (Xbox PDB): `MagicItem*`.
        0x08 pSpell: u32,
        /// `ActiveEffect::pEffect` (Xbox PDB): `EffectItem*`.
        0x0c pEffect: u32,
        0x10 padding_10: [u8; 0x18],
        /// `ActiveEffect::pCaster` (Xbox PDB): `MagicCaster*`.
        0x28 pCaster: u32,
        0x2c padding_2c: [u8; 0x1c],
        /// `fTimer` (Xbox PDB).
        0x48 fTimer: u32,
    }
}

/// The allocator `00401000` (`cdecl`, one word: the size).
const ALLOCATE: u32 = 0x0040_1000;
/// The `ConcussionEffect` constructor `0080bc70` (`thiscall`, three words).
const CONCUSSION_EFFECT_CONSTRUCTOR: u32 = 0x0080_bc70;
/// `MagicTarget::GetTargetAsActor` (engine map, `00822b40`, `thiscall`).
const GET_TARGET_AS_ACTOR: u32 = 0x0082_2b40;
/// `0059bb30` (`thiscall`): the effect's magic target.
const GET_MAGIC_TARGET: u32 = 0x0059_bb30;
/// `004534f0` (`thiscall`, one word: the elapsed time as a `float`), the base update.
const BASE_UPDATE: u32 = 0x0045_34f0;
/// `00403e20` (`thiscall`): the address of a `Setting`'s value.
const SETTING_VALUE: u32 = 0x0040_3e20;
/// The `Setting` whose value the timer must exceed (`011d1ba4`).
const SETTING_THRESHOLD: u32 = 0x011d_1ba4;
/// The `Setting` whose value is passed to the image-space trigger (`011cf834`).
const SETTING_TRIGGER: u32 = 0x011c_f834;
/// `008be870` (`thiscall`): a `float` of the actor in ST0, compared with 0.0.
const ACTOR_VALUE: u32 = 0x008b_e870;
/// `0.0` (`double`, `01012060`).
const ZERO: u32 = 0x0101_2060;
/// A byte set to 1 while a concussion is applied and cleared after (`011dbe50`).
const APPLYING: u32 = 0x011d_be50;
/// The player (`PlayerCharacter *`, `011dea3c`).
const PLAYER: u32 = 0x011d_ea3c;
/// `PlayerCharacter::IsSleepingorResting` (engine map, `0094df60`, `thiscall`).
const IS_SLEEPING_OR_RESTING: u32 = 0x0094_df60;
/// `TESImageSpaceModifier::GetConcussion` (engine map, `0080bfa0`, `cdecl`, no words).
const GET_CONCUSSION_MODIFIER: u32 = 0x0080_bfa0;
/// `ImageSpaceModifierInstanceForm::Trigger` (engine map, `005299a0`, `cdecl`, three
/// words: the modifier, a `float`, a word).
const TRIGGER_MODIFIER: u32 = 0x0052_99a0;
/// `BSAudio::QInstance` (engine map, `00453a70`): the audio manager.
const AUDIO_INSTANCE: u32 = 0x0045_3a70;
/// `BSAudio::GetSoundHandleByName` (engine map, `00ad7550`, `thiscall`, three words: the
/// handle to fill, the name, flags).
const GET_SOUND_HANDLE_BY_NAME: u32 = 0x00ad_7550;
/// `BSSoundHandle::Play` (engine map, `00ad8830`, `thiscall`, one word).
const SOUND_HANDLE_PLAY: u32 = 0x00ad_8830;
/// The sound handle's destructor `00483710` (`thiscall`).
const SOUND_HANDLE_DESTRUCTOR: u32 = 0x0048_3710;
/// `"FXCrippleHead"`.
const CRIPPLE_HEAD_SOUND: u32 = 0x0107_9c38;
/// A byte that must be set for `GetConcussion` to answer (`0118abb1`).
const CONCUSSION_ENABLED: u32 = 0x0118_abb1;
/// The concussion modifier `GetConcussion` keeps (`011c9704`).
const CONCUSSION_MODIFIER: u32 = 0x011c_9704;
/// `004839c0` (cdecl, one word: a form id; returns the form).
const LOOKUP_FORM: u32 = 0x0048_39c0;
/// `__RTDynamicCast` (`00ec43fb`, cdecl: object, vfDelta, source type, target type, isReference).
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// `TESForm`'s RTTI type descriptor (`.?AVTESForm@@`).
const TES_FORM_TYPE: u32 = 0x0118_3028;
/// `TESImageSpaceModifier`'s RTTI type descriptor (`.?AVTESImageSpaceModifier@@`).
const TES_IMAGE_SPACE_MODIFIER_TYPE: u32 = 0x0118_62b8;

// Typed from 0080bcb0
/// `ConcussionEffect::Copy` (engine map; `thiscall`, plain `RET`): allocates a 0x4c-byte
/// `ConcussionEffect` (`00401000`) and constructs it (`0080bc70`) with this effect's
/// `pCaster`, `pSpell` and `pEffect` (null when the allocation fails), copies `fTimer`
/// into it (`FLD`/`FSTP`: a signalling NaN is copied quiet; the copy is written even when
/// the allocation failed) and lets this effect copy the rest (its slot +0x44 with the
/// copy). Returns the copy. The exception frame is not translated.
pub fn concussion_effect_copy(e: &mut Engine, this: Ptr<ConcussionEffect>) -> u32 {
    let block = e.call(ALLOCATE, &args![0x4cu32]).u32();
    let copy = if block != 0 {
        let caster = e.get(this, ConcussionEffect::pCaster);
        let spell = e.get(this, ConcussionEffect::pSpell);
        let effect = e.get(this, ConcussionEffect::pEffect);
        e.call(
            CONCUSSION_EFFECT_CONSTRUCTOR,
            &args![block, caster, spell, effect],
        )
        .u32()
    } else {
        0
    };
    let timer = x87_quiet_bits(e.get(this, ConcussionEffect::fTimer));
    e.mem.set_u32(copy.wrapping_add(0x48), timer);
    e.vcall(this.addr(), 0x44, &args![copy]);
    copy
}

// Typed from 0080bd60
/// `ConcussionEffect::CheckTarget` (engine map; `thiscall`, `RET 4`: the magic target):
/// true when the target is an actor (`MagicTarget::GetTargetAsActor`; a null target is
/// none) whose slot +0x22c (with 0) and slot +0x2e8 both answer false (`AL`); false
/// otherwise.
pub fn concussion_effect_check_target(
    e: &mut Engine,
    _this: Ptr<ConcussionEffect>,
    target: u32,
) -> bool {
    let actor = if target != 0 {
        e.call(GET_TARGET_AS_ACTOR, &args![target]).u32()
    } else {
        0
    };
    if actor == 0 {
        return false;
    }
    if e.vcall(actor, 0x22c, &args![0u32]).u8() != 0 {
        return false;
    }
    e.vcall(actor, 0x2e8, &args![]).u8() == 0
}

// Typed from 0080bdd0
/// `ConcussionEffect::Update` (engine map; `thiscall`, `RET 4`: the elapsed time): runs
/// the base update `004534f0` with the time, adds the time to `fTimer`, and when the
/// effect's magic target (`0059bb30`) is an actor (`MagicTarget::GetTargetAsActor`)
/// checks whether to apply the concussion to it (`0080be40`).
pub fn concussion_effect_update(e: &mut Engine, this: Ptr<ConcussionEffect>, seconds: u32) {
    e.call(BASE_UPDATE, &args![this, x87_quiet_bits(seconds)]);
    let timer = x87_load32(e.get(this, ConcussionEffect::fTimer));
    let timer = x87_store32(x87_add(timer, x87_m32(seconds)));
    e.set(this, ConcussionEffect::fTimer, timer);
    let actor = if e.call(GET_MAGIC_TARGET, &args![this]).u32() != 0 {
        let target = e.call(GET_MAGIC_TARGET, &args![this]).u32();
        e.call(GET_TARGET_AS_ACTOR, &args![target]).u32()
    } else {
        0
    };
    if actor != 0 {
        typed_call!(
            FAMILY,
            0x0080_be40,
            concussion_effect_check_apply_concussion(e, this, actor)
        );
    }
}

// Typed from 0080be40
/// `ConcussionEffect::CheckApplyConcussion` (engine map; `thiscall`, `RET 4`: the actor).
/// Only when the value of the `Setting` at `011d1ba4` is below `fTimer` (not when either
/// is NaN): the timer is reset to 0.0, and when the actor's `008be870` value equals 0.0
/// (`01012060`) and the object at the actor's +0xa4 answers 0 from its slot +8 with 0x48,
/// the concussion is applied with the byte at `011dbe50` set to 1 around it: the
/// image-space modifier is triggered and the `"FXCrippleHead"` sound played when the
/// actor's slot +0x360 answers true and the player is not sleeping or resting, and the
/// `008d8520` object's slot +0x44 gets the actor, 0, 2, 1, 0, 1. The exception frame is
/// not translated.
pub fn concussion_effect_check_apply_concussion(
    e: &mut Engine,
    this: Ptr<ConcussionEffect>,
    actor: u32,
) {
    let threshold = e.call(SETTING_VALUE, &args![SETTING_THRESHOLD]).u32();
    let timer = f64::from(f32::from_bits(e.get(this, ConcussionEffect::fTimer)));
    let threshold = f64::from(e.mem.f32(threshold));
    // FLD fTimer; FLD setting; FCOMPP; TEST AH,5; JP: goes on only for setting < timer.
    if !(threshold < timer) {
        return;
    }
    e.set(this, ConcussionEffect::fTimer, 0);
    let value = e.call(ACTOR_VALUE, &args![actor]).f64();
    let zero = e.mem.f64(ZERO);
    // FCOMP double; TEST AH,0x44; JP: goes on only when equal (not when unordered).
    if value != zero {
        return;
    }
    let embedded = actor.wrapping_add(0xa4);
    if e.vcall(embedded, 8, &args![0x48u32]).u32() != 0 {
        return;
    }
    e.mem.set_u8(APPLYING, 1);
    if e.vcall(actor, 0x360, &args![]).u8() != 0 {
        let player = e.mem.u32(PLAYER);
        if e.call(IS_SLEEPING_OR_RESTING, &args![player]).u8() == 0 {
            let value = e.call(SETTING_VALUE, &args![SETTING_TRIGGER]).u32();
            let strength = x87_quiet_bits(e.mem.u32(value));
            let modifier = e.call(GET_CONCUSSION_MODIFIER, &args![]).u32();
            e.call(TRIGGER_MODIFIER, &args![modifier, strength, 0u32]);
            e.with_stack(0xc, |e, handle| {
                let audio = e.call(AUDIO_INSTANCE, &args![]).u32();
                let filled = e
                    .call(
                        GET_SOUND_HANDLE_BY_NAME,
                        &args![audio, handle, CRIPPLE_HEAD_SOUND, 0x101u32],
                    )
                    .u32();
                e.call(SOUND_HANDLE_PLAY, &args![filled, 0u32]);
                e.call(SOUND_HANDLE_DESTRUCTOR, &args![handle]);
            });
        }
    }
    let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    e.vcall(object, 0x44, &args![actor, 0u32, 2u32, 1u32, 0u32, 1u32]);
    e.mem.set_u8(APPLYING, 0);
}

// Typed from 0080bfa0
/// `TESImageSpaceModifier::GetConcussion` (Xbox PDB, cdecl, no words): null unless the
/// byte at `0118abb1` is set; otherwise the modifier kept at `011c9704`, found on first
/// use as form 0x164 (`004839c0`) cast from `TESForm` to `TESImageSpaceModifier`.
pub fn tes_image_space_modifier_get_concussion(e: &mut Engine) -> u32 {
    if e.mem.u8(CONCUSSION_ENABLED) == 0 {
        return 0;
    }
    if e.global::<u32>(CONCUSSION_MODIFIER) == 0 {
        let form = e.call(LOOKUP_FORM, &args![0x164u32]).u32();
        let modifier = e
            .call(
                RT_DYNAMIC_CAST,
                &args![
                    form,
                    0u32,
                    TES_FORM_TYPE,
                    TES_IMAGE_SPACE_MODIFIER_TYPE,
                    0u32
                ],
            )
            .u32();
        e.set_global(CONCUSSION_MODIFIER, modifier);
    }
    e.global::<u32>(CONCUSSION_MODIFIER)
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_bfa0, tes_image_space_modifier_get_concussion() -> u32),
        entry!(
            0x0080_bcb0,
            concussion_effect_copy(Ptr<ConcussionEffect>) -> u32
        ),
        entry!(
            0x0080_bd60,
            concussion_effect_check_target(Ptr<ConcussionEffect>, u32) -> bool
        ),
        entry!(
            0x0080_bdd0,
            concussion_effect_update(Ptr<ConcussionEffect>, u32)
        ),
        entry!(
            0x0080_be40,
            concussion_effect_check_apply_concussion(Ptr<ConcussionEffect>, u32)
        ),
    ]
}
