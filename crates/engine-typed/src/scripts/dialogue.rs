//! The dialogue script commands: `SayTo`, the `Say`-style handler, `ResetAI` and
//! `EvaluatePackage`, the player command beside them, and a dialogue item's scalar deleting
//! destructor.

use super::script_args::ScriptArgs;
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// `__RTDynamicCast` (`object, 0, source type, target type, 0`), `cdecl`.
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// RTTI type descriptor of `TESObjectREFR` (`.?AVTESObjectREFR@@`).
const RTTI_TES_OBJECT_REFR: u32 = 0x0118_41cc;
/// RTTI type descriptor of `Actor` (`.?AVActor@@`).
const RTTI_ACTOR: u32 = 0x0118_46d4;
/// `Actor::EvaluatePackage` (engine map), `thiscall`, two words.
const ACTOR_EVALUATE_PACKAGE: u32 = 0x008a_6ce0;

/// `DialogueItem::~DialogueItem` (engine map), `thiscall`.
const DIALOGUE_ITEM_DESTRUCTOR: u32 = 0x0083_c670;
/// The game's `operator delete` (`cdecl`, one word).
const OPERATOR_DELETE: u32 = 0x0040_1030;

/// The object at `011cd378` that `SayTo` reads a word from (`0043d4d0` returns its address) and
/// sets through `0045ce80` around its work.
const SAY_TO_GUARD_OBJECT: u32 = 0x011c_d378;
/// `0043d4d0`: `thiscall` on [`SAY_TO_GUARD_OBJECT`], returns the address of the word `SayTo`
/// saves.
const GUARD_GET: u32 = 0x0043_d4d0;
/// `0045ce80`: `thiscall` on [`SAY_TO_GUARD_OBJECT`], one word.
const GUARD_SET: u32 = 0x0045_ce80;
/// `MobileObject::StopCurrentDialogue` (engine map), `thiscall`.
const STOP_CURRENT_DIALOGUE: u32 = 0x0093_4250;
/// `MobileObject::GetCurrentProcessType` (engine map), `thiscall`.
const GET_CURRENT_PROCESS_TYPE: u32 = 0x0093_1850;
/// `0057bd60`: `thiscall` on an actor, one word (the other actor).
const ACTOR_WITH_OTHER_0057BD60: u32 = 0x0057_bd60;
/// `PlayerCharacter::IsSleepingorResting` (engine map), `thiscall`.
const IS_SLEEPING_OR_RESTING: u32 = 0x0094_df60;
/// The player (`PlayerCharacter *`) global.
const PLAYER: u32 = 0x011d_ea3c;
/// `Actor::GetEssential` (engine map), `thiscall`, `bool`.
const ACTOR_GET_ESSENTIAL: u32 = 0x0087_f3d0;
/// `004f8960`: `thiscall` on an actor, a word result compared with 6.
const ACTOR_STATE_004F8960: u32 = 0x004f_8960;
/// `TESTopic::CreateDialogueItem` (engine map), `thiscall`, five words.
const CREATE_DIALOGUE_ITEM: u32 = 0x0061_b320;
/// `DialogueItem::FirstResponse` (engine map), `thiscall`.
const DIALOGUE_ITEM_FIRST_RESPONSE: u32 = 0x0083_c7b0;
/// `DialogueItem::GetCurrentResponse` (engine map), `thiscall`.
const DIALOGUE_ITEM_GET_CURRENT_RESPONSE: u32 = 0x0083_c820;
/// `DialogueItem::RunResult` (engine map), `thiscall`, one word.
const DIALOGUE_ITEM_RUN_RESULT: u32 = 0x0083_c850;
/// `005d43c0`: `thiscall`, returns `this + 0x44`.
const ACTOR_PLUS_44: u32 = 0x005d_43c0;
/// `Script::SetActionFlag` (engine map), `cdecl`, three words.
const SCRIPT_SET_ACTION_FLAG: u32 = 0x005a_c750;
/// `005e3fa0`: `thiscall` on the reference, returns an object with a vtable.
const REFR_OBJECT_005E3FA0: u32 = 0x005e_3fa0;
/// `TESObjectREFR::SetSayToTopic` (engine map), `thiscall`, one word.
const SET_SAY_TO_TOPIC: u32 = 0x0057_ad20;
/// `TESObjectREFR::SetSayToTopicInfo` (engine map), `thiscall`, one word.
const SET_SAY_TO_TOPIC_INFO: u32 = 0x0057_ace0;
/// `BSSoundHandle::SetCompletionCallback` (engine map), `thiscall`, two words.
const SOUND_HANDLE_SET_COMPLETION_CALLBACK: u32 = 0x00ad_8e60;
/// The completion callback `SayTo` gives the sound (`005790f0`), passed as its address.
const SAY_TO_COMPLETION_CALLBACK: u32 = 0x0057_90f0;
/// `00483710`: destroys the 12-byte sound handle on the stack (`thiscall`).
const SOUND_HANDLE_DESTRUCTOR: u32 = 0x0048_3710;
/// Size of the sound handle `SayTo` keeps on its stack (`EBP-0x3c..-0x30`).
const SOUND_HANDLE_SIZE: u32 = 0x0c;

/// `-1.0` (`float`), stored at +0x78 of the speaking actor.
const MINUS_ONE: u32 = 0x0101_2054;
/// `TESObjectREFR::CreateReference` (engine map, `00564480`, `cdecl`: form type, 0),
/// `TESForm::SetTemporary` (`00484490`), `TESObjectREFR::SetObjectReference`
/// (`00575690`) and `TESObjectREFR::SetLocationOnReference` (`00575830`), all `ECX` = the new
/// reference.
const CREATE_REFERENCE: u32 = 0x0056_4480;
const SET_TEMPORARY: u32 = 0x0048_4490;
const SET_OBJECT_REFERENCE: u32 = 0x0057_5690;
const SET_LOCATION_ON_REFERENCE: u32 = 0x0057_5830;

/// `00952830` (`playercharacter.cpp`; `ECX` = the player, three stack words).
const PLAYER_00952830: u32 = 0x0095_2830;

/// The two handlers' shared body: the actor `thisObj` is (by `__RTDynamicCast`), unless one of
/// its checks (`00440da0`, `00440d80`, virtual slot `0x360`) is true, evaluates its package with
/// `Actor::EvaluatePackage(0, reset)`. Always true.
fn evaluate_package_unless_busy(e: &mut Engine, a: ScriptArgs, reset: u32) -> bool {
    let actor = e
        .call(
            DYNAMIC_CAST,
            &args![a.this_obj, 0u32, RTTI_TES_OBJECT_REFR, RTTI_ACTOR, 0u32],
        )
        .u32();
    if actor != 0
        && !typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, actor))
        && !typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, actor))
        && !e.vcall(actor, 0x360, &args![]).bool()
    {
        e.call(ACTOR_EVALUATE_PACKAGE, &args![actor, 0u32, reset]);
    }
    true
}

// Typed from 005c90d0
/// `DialogueItem`'s scalar deleting destructor: `~DialogueItem` (`0083c670`), then
/// `operator delete` when bit 0 of `flags` is set. Returns `this`.
pub fn dialogue_item_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(DIALOGUE_ITEM_DESTRUCTOR, &args![this]);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 005c9100
/// The `SayTo` script command (its `CommandInfo` at `01191130`): parses a reference (`target`),
/// a topic and two optional integers; sets `*result` to 0 first. False when the parameters do
/// not parse.
///
/// Around its work it saves the word `0043d4d0` returns for the object at `011cd378`, sets it to
/// `0x7fffffff` (`0045ce80`) and restores it after. When `thisObj` is an actor (virtual slot
/// `0x100`) and a target was given, the speaker's dialogue stops and, with both actors'
/// `008d8520` objects present and the speaker's slot `0x22c(1)` false, the two are turned to
/// each other (when the speaker's process type is 0) and the line is either said through the
/// speaker's slot `0x2a4` or, when the player is sleeping or resting, `0045cd60` is non-zero, or
/// the speaker is essential with `004f8960` = 6, run at once as a dialogue item (first
/// response, both result scripts, the topic's action flag `0x40000`, then deleted). Without
/// that, when `thisObj` (or its `005e3fa0` object) answers slot `0x1d0`, the topic is said
/// through `thisObj`'s slot `0x13c` with a sound handle whose completion callback is
/// `005790f0`.
pub fn say_to(e: &mut Engine, a: ScriptArgs) -> bool {
    e.mem.set_f64(a.result.addr(), 0.0);
    // The parsed locals, in the order passed: target, topic, third, fourth.
    let Some([target, topic, third_param, fourth_param]) = a.parse_into(e, [0, 0, 0, 0]) else {
        return false;
    };
    let say_flag = u32::from(third_param as i32 > 0);

    let saved_word = e.call(GUARD_GET, &args![SAY_TO_GUARD_OBJECT]).u32();
    let saved = e.mem.u32(saved_word);
    e.call(GUARD_SET, &args![SAY_TO_GUARD_OBJECT, 0x7fff_ffffu32]);

    let this_obj = a.this_obj.addr();
    let mut speaker = 0u32;
    if e.vcall(this_obj, 0x100, &args![]).bool() {
        speaker = this_obj;
    }

    if speaker != 0 && target != 0 {
        say_to_actor(e, speaker, target, topic, fourth_param, say_flag);
    } else if this_obj != 0 {
        let mut speaks = e.vcall(this_obj, 0x1d0, &args![]).u32() != 0;
        if !speaks && e.vcall(this_obj, 0xfc, &args![]).bool() {
            let object = e.call(REFR_OBJECT_005E3FA0, &args![this_obj]).u32();
            speaks = e.vcall(object, 0x1d0, &args![]).u32() != 0;
        }
        if speaks {
            e.call(SET_SAY_TO_TOPIC, &args![this_obj, topic]);
            let item = e
                .call(
                    CREATE_DIALOGUE_ITEM,
                    &args![topic, this_obj, 0u32, 0u32, 0u32, 0u32],
                )
                .u32();
            if item != 0 {
                let info = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, item));
                e.call(SET_SAY_TO_TOPIC_INFO, &args![this_obj, info]);
            }
            e.with_stack(SOUND_HANDLE_SIZE, |e, handle| {
                e.vcall(
                    this_obj,
                    0x13c,
                    &args![handle, topic, target, 0u32, 0u32, 0u32, 0u32, say_flag],
                );
                let word = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this_obj));
                e.call(
                    SOUND_HANDLE_SET_COMPLETION_CALLBACK,
                    &args![handle, SAY_TO_COMPLETION_CALLBACK, word],
                );
                e.call(SOUND_HANDLE_DESTRUCTOR, &args![handle]);
            });
        }
    }

    e.call(GUARD_SET, &args![SAY_TO_GUARD_OBJECT, saved]);
    true
}

/// [`say_to`]'s branch for an actor speaker with a target (`005c91ee` to `005c9412`).
fn say_to_actor(
    e: &mut Engine,
    speaker: u32,
    target: u32,
    topic: u32,
    fourth_param: u32,
    say_flag: u32,
) {
    e.call(STOP_CURRENT_DIALOGUE, &args![speaker]);
    if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, speaker)) == 0 {
        return;
    }
    if e.vcall(speaker, 0x22c, &args![1u32]).bool() {
        return;
    }
    if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, target)) == 0 {
        return;
    }
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, speaker));
    e.vcall(process, 0x370, &args![0u32]);
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, speaker));
    e.vcall(process, 0x224, &args![]);
    if e.call(GET_CURRENT_PROCESS_TYPE, &args![speaker]).u32() == 0 {
        if fourth_param == 0 {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, target));
            e.vcall(process, 0x648, &args![0u32]);
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, target));
            e.vcall(process, 0x628, &args![speaker]);
            e.call(ACTOR_WITH_OTHER_0057BD60, &args![target, speaker]);
        }
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, speaker));
        e.vcall(process, 0x648, &args![0u32]);
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, speaker));
        e.vcall(process, 0x628, &args![target]);
    }

    let player = e.global::<u32>(PLAYER);
    let mut run_at_once = e.call(IS_SLEEPING_OR_RESTING, &args![player]).bool();
    if !run_at_once {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, speaker));
        run_at_once = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) != 0;
    }
    if !run_at_once && e.call(ACTOR_GET_ESSENTIAL, &args![speaker]).bool() {
        run_at_once = e.call(ACTOR_STATE_004F8960, &args![speaker]).u32() == 6;
    }

    if run_at_once {
        let item = e
            .call(
                CREATE_DIALOGUE_ITEM,
                &args![topic, speaker, target, 0u32, 0u32, 1u32],
            )
            .u32();
        if item != 0 {
            e.call(DIALOGUE_ITEM_FIRST_RESPONSE, &args![item]);
            e.call(DIALOGUE_ITEM_GET_CURRENT_RESPONSE, &args![item]);
            e.call(DIALOGUE_ITEM_RUN_RESULT, &args![item, 0u32]);
            e.call(DIALOGUE_ITEM_RUN_RESULT, &args![item, 1u32]);
            let flags = e.call(ACTOR_PLUS_44, &args![speaker]).u32();
            e.call(SCRIPT_SET_ACTION_FLAG, &args![topic, flags, 0x40000u32]);
            typed_call!(
                FAMILY,
                0x005c_90d0,
                dialogue_item_scalar_deleting_destructor(e, Ptr::new(item), 1)
            );
        }
    } else {
        e.call(ACTOR_WITH_OTHER_0057BD60, &args![speaker, target]);
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, speaker));
        e.vcall(
            process,
            0x2a4,
            &args![speaker, topic, say_flag, 0u32, 1u32, 1u32],
        );
    }
}

// Typed from 005c9530
/// The `ResetAI` script command (its `CommandInfo` at `01195820`): on an actor `thisObj` that
/// none of `00440da0`, `00440d80` and virtual slot `0x360` holds back,
/// `Actor::EvaluatePackage(0, 1)`. Always true.
pub fn reset_ai(e: &mut Engine, a: ScriptArgs) -> bool {
    evaluate_package_unless_busy(e, a, 1)
}

// Typed from 005c95a0
/// The `EvaluatePackage` (`evp`) script command (its `CommandInfo` at `011917c0`): as
/// [`reset_ai`] with `Actor::EvaluatePackage(0, 0)`.
pub fn evaluate_package(e: &mut Engine, a: ScriptArgs) -> bool {
    evaluate_package_unless_busy(e, a, 0)
}

/// Says `topic` through `speaker`'s vtable slot +0x13c (with the sound handle `handle`, the
/// `listener` word and the flags), the topic and its info set on `this_obj` first
/// (`SetSayToTopic`, and `SetSayToTopicInfo` with the `0084e3a0` word of the dialogue item
/// `CreateDialogueItem` makes for `speaker`), then the handle's completion callback.
#[allow(clippy::too_many_arguments)]
fn say_through(
    e: &mut Engine,
    this_obj: u32,
    speaker: u32,
    listener: u32,
    topic: u32,
    subtitles: u32,
    flag_c: u32,
    flag_a: u32,
    handle: Ptr,
) {
    e.call(SET_SAY_TO_TOPIC, &args![this_obj, topic]);
    let item = e
        .call(
            CREATE_DIALOGUE_ITEM,
            &args![topic, speaker, 0u32, 0u32, 0u32, 0u32],
        )
        .u32();
    if item != 0 {
        let info = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, item));
        e.call(SET_SAY_TO_TOPIC_INFO, &args![this_obj, info]);
    }
    e.vcall(
        speaker,
        0x13c,
        &args![handle, topic, listener, subtitles, flag_c, 0u32, 0u32, flag_a],
    );
    let word = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this_obj));
    e.call(
        SOUND_HANDLE_SET_COMPLETION_CALLBACK,
        &args![handle, SAY_TO_COMPLETION_CALLBACK, word],
    );
}

// Typed from 005c8a50
/// A script command handler (the standard eight-word `cdecl` signature; no code reference, so
/// reached through the command table; its `CommandInfo` entry was not looked up): sets
/// `*result` to 0, parses a topic, an integer `a`, a reference, and the integers `b` and `c`,
/// false when they do not parse. With a topic, and the word `0043d4d0` answers for `011cd378`
/// saved and set to `0x7fffffff` (`0045ce80`) meanwhile:
///
/// - `thisObj` an actor (`__RTDynamicCast` to `Actor`) with a `008d8520` object whose slot
///   +0x22c(1) answers false: -1.0 at the actor's +0x78, the object's slots +0x370(0) and
///   +0xac; with process type 0 the object's slots +0x674(2), +0x648(0), +0x628 (with +0x674's
///   answer) and +0x224; otherwise, with `b` nonzero, the topic is said through the actor's
///   slot +0x408 (handle, topic, actor, `b != 0`, `c > 0`, 0, 0) with its completion callback,
///   and true is answered at once (the saved word is not restored on this path). Then the line
///   is run at once as a dialogue item (first response, both result scripts, the action flag
///   0x40000, deleted) when the player sleeps or rests, the object's `0045cd60` is nonzero, or
///   the actor is essential with `004f8960` = 6; else the object's slot +0x2a4 (actor, topic,
///   `a > 0`, 0, 1, 1).
/// - Such an actor whose slot +0x22c(1) answers true, or without the object: when it has the
///   object, the topic's action flag 0x40000 and the object's slot +0x88(0).
/// - A non-actor `thisObj` with a reference given: a temporary reference of form type 0x3b
///   (`CreateReference`) for that reference at `thisObj`'s slot +0x1f4 location says the topic
///   (slot +0x13c with itself as the listener), then is deleted (its slot +0x10 with 1).
/// - Otherwise, when `thisObj` (or its `005e3fa0` object) answers slot +0x1d0, `thisObj` says
///   it (slot +0x13c with no listener).
///
/// Then the saved word is restored; true.
pub fn fn_005c8a50(e: &mut Engine, a: ScriptArgs) -> bool {
    e.mem.set_f64(a.result.addr(), 0.0);
    let Some([topic, int_a, reference, int_b, int_c]) = a.parse_into(e, [0, 0, 0, 0, 0]) else {
        return false;
    };
    let flag_a = u32::from(int_a as i32 > 0);
    let flag_b = u32::from(int_b != 0);
    let flag_c = u32::from(int_c as i32 > 0);
    let this_obj = a.this_obj.addr();
    let actor = e
        .call(
            DYNAMIC_CAST,
            &args![this_obj, 0u32, RTTI_TES_OBJECT_REFR, RTTI_ACTOR, 0u32],
        )
        .u32();
    let saved_word = e.call(GUARD_GET, &args![SAY_TO_GUARD_OBJECT]).u32();
    let saved = e.mem.u32(saved_word);
    e.call(GUARD_SET, &args![SAY_TO_GUARD_OBJECT, 0x7fff_ffffu32]);

    if topic != 0 {
        if actor != 0 {
            let has_process =
                typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0;
            if has_process && !e.vcall(actor, 0x22c, &args![1u32]).bool() {
                let minus_one = x87_quiet_bits(e.global::<u32>(MINUS_ONE));
                e.mem.set_u32(actor + 0x78, minus_one);
                let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                e.vcall(process, 0x370, &args![0u32]);
                let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                e.vcall(process, 0xac, &args![]);
                if e.call(GET_CURRENT_PROCESS_TYPE, &args![actor]).u32() == 0 {
                    let process =
                        typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                    let value = e.vcall(process, 0x674, &args![2u32]).u32();
                    let process =
                        typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                    e.vcall(process, 0x648, &args![0u32]);
                    let process =
                        typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                    e.vcall(process, 0x628, &args![value]);
                    let process =
                        typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                    e.vcall(process, 0x224, &args![]);
                } else if int_b != 0 {
                    e.call(SET_SAY_TO_TOPIC, &args![actor, topic]);
                    let item = e
                        .call(
                            CREATE_DIALOGUE_ITEM,
                            &args![topic, actor, 0u32, 0u32, 0u32, 0u32],
                        )
                        .u32();
                    if item != 0 {
                        let info = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, item));
                        e.call(SET_SAY_TO_TOPIC_INFO, &args![this_obj, info]);
                    }
                    e.with_stack(SOUND_HANDLE_SIZE, |e, handle| {
                        e.vcall(
                            actor,
                            0x408,
                            &args![handle, topic, actor, flag_b, flag_c, 0u32, 0u32],
                        );
                        let word =
                            typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this_obj));
                        e.call(
                            SOUND_HANDLE_SET_COMPLETION_CALLBACK,
                            &args![handle, SAY_TO_COMPLETION_CALLBACK, word],
                        );
                        e.call(SOUND_HANDLE_DESTRUCTOR, &args![handle]);
                    });
                    return true;
                }
                let player = e.global::<u32>(PLAYER);
                let mut run_at_once = e.call(IS_SLEEPING_OR_RESTING, &args![player]).bool();
                if !run_at_once {
                    let process =
                        typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                    run_at_once =
                        typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) != 0;
                }
                if !run_at_once && e.call(ACTOR_GET_ESSENTIAL, &args![actor]).bool() {
                    run_at_once = e.call(ACTOR_STATE_004F8960, &args![actor]).u32() == 6;
                }
                if run_at_once {
                    let item = e
                        .call(
                            CREATE_DIALOGUE_ITEM,
                            &args![topic, actor, 0u32, 0u32, 0u32, 1u32],
                        )
                        .u32();
                    if item != 0 {
                        e.call(DIALOGUE_ITEM_FIRST_RESPONSE, &args![item]);
                        e.call(DIALOGUE_ITEM_GET_CURRENT_RESPONSE, &args![item]);
                        e.call(DIALOGUE_ITEM_RUN_RESULT, &args![item, 0u32]);
                        e.call(DIALOGUE_ITEM_RUN_RESULT, &args![item, 1u32]);
                        let flags = e.call(ACTOR_PLUS_44, &args![actor]).u32();
                        e.call(SCRIPT_SET_ACTION_FLAG, &args![topic, flags, 0x40000u32]);
                        typed_call!(
                            FAMILY,
                            0x005c_90d0,
                            dialogue_item_scalar_deleting_destructor(e, Ptr::new(item), 1)
                        );
                    }
                } else {
                    let process =
                        typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                    e.vcall(
                        process,
                        0x2a4,
                        &args![actor, topic, flag_a, 0u32, 1u32, 1u32],
                    );
                }
            } else if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0 {
                let flags = e.call(ACTOR_PLUS_44, &args![actor]).u32();
                e.call(SCRIPT_SET_ACTION_FLAG, &args![topic, flags, 0x40000u32]);
                let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                e.vcall(process, 0x88, &args![0u32]);
            }
        } else if this_obj != 0 && reference != 0 {
            let temporary = e.call(CREATE_REFERENCE, &args![0x3bu32, 0u32]).u32();
            e.call(SET_TEMPORARY, &args![temporary]);
            e.call(SET_OBJECT_REFERENCE, &args![temporary, reference]);
            let location = e.vcall(this_obj, 0x1f4, &args![]).u32();
            e.call(SET_LOCATION_ON_REFERENCE, &args![temporary, location]);
            e.with_stack(SOUND_HANDLE_SIZE, |e, handle| {
                say_through(
                    e, this_obj, temporary, temporary, topic, flag_b, flag_c, flag_a, handle,
                );
                if temporary != 0 {
                    e.vcall(temporary, 0x10, &args![1u32]);
                }
                e.call(SOUND_HANDLE_DESTRUCTOR, &args![handle]);
            });
        } else {
            let mut speaks = e.vcall(this_obj, 0x1d0, &args![]).u32() != 0;
            if !speaks && e.vcall(this_obj, 0xfc, &args![]).bool() {
                let object = e.call(REFR_OBJECT_005E3FA0, &args![this_obj]).u32();
                speaks = e.vcall(object, 0x1d0, &args![]).u32() != 0;
            }
            if speaks {
                e.with_stack(SOUND_HANDLE_SIZE, |e, handle| {
                    say_through(
                        e, this_obj, this_obj, 0, topic, flag_b, flag_c, flag_a, handle,
                    );
                    e.call(SOUND_HANDLE_DESTRUCTOR, &args![handle]);
                });
            }
        }
    }

    e.call(GUARD_SET, &args![SAY_TO_GUARD_OBJECT, saved]);
    true
}

// Typed from 005c9610
/// A script command handler (the standard eight-word `cdecl` signature; no code reference; its
/// `CommandInfo` entry was not looked up): parses one word (0 before parsing) and, when the
/// parameters parse, hands it to `00952830` on the player with 1 and 0. Answers whether they
/// parsed (`*result` is not written).
pub fn player_command(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value]) = a.parse_into(e, [0]) else {
        return false;
    };
    let player: u32 = e.global(PLAYER);
    e.call(PLAYER_00952830, &args![player, value, 1u32, 0u32]);
    true
}
