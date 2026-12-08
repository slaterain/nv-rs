//! `Actor` (its Xbox PDB source unit), `008a78f0` to `008a8e50`: the fall-out behaviour test of
//! the running package, the clear of the attack and reload animation groups, `TriggerPain` and the
//! process's pain timer, the combat style's getter and setter, the type 0x1b package's start,
//! `SetHasBeenEaten`, `IsCloseToGround`, the reload with a weapon's ammunition and its helpers
//! (`QueueReload`, the reload anim actions, the clip's count and `GetCurrentAmmoClipPercent`), the
//! use of the clip's shots, the weapon's flag `ShouldUseAmmo` reads and `StopAttack`.
//!
//! - The package test (`008a78f0`) and the package of type 0x1b (`008a8060`); the combat style in
//!   the actor's extra data, else the package's, else the base form's (`008a7f80`), and its
//!   setter, which tells the combat controller (`008a8010`); the eaten flag of the dismemberment
//!   extra data (`008a80c0`).
//! - The animation groups 0, 1, 2, 3 and 7 cleared (`008a7a90`), the attack's groups 4 and 2
//!   (`008a8e50`), the slot 0x3e8 after `004938c0` (`008a83c0`), the reload actions (`008a8870`)
//!   and the group word +0x122 (`008a8820`).
//! - The pain (`008a7d50`) with the process's timer (`008a7f40`, `008a7f60`); the height above the
//!   ground (`008a8300`).
//! - The reload (`008a8420`), its queue (`008a8840`), the clip's count (`008a88b0`) and share
//!   (`008a88f0`), the shots used (`008a89a0`) and the weapon's flag `ShouldUseAmmo` reads
//!   (`008a8e30`).
//!
//! **Native.** Between these and the AI family's other functions the calls are typed calls, and
//! the other families' typed functions are typed calls too (the leaves, the package flags and the
//! package's creation, the extra data's combat style and dismemberment, the animation groups'
//! types, the settings, the player's animations, the C runtime's `_ftol2`). `ShouldUseAmmo`
//! (`008a8dd0`) stays translated and is called by address everywhere: a built-in extender
//! overrides it at its entry (JIP LN's RemoveAmmo, `overridable.tsv`), and a family holding it would
//! go by address while that runs. The reload keeps its caller's mark around that call
//! (`0x8A86B0`). Every slot is called through the slot, every other callee by address, as the exe
//! calls it.
//!
//! **Threads and floats.** These run on main and on the AI threads, so the family's row says both.
//! Every computed float is the exe's x87 step at the running thread's precision
//! (`engine_core::x87`: the pain timer's sum and its limit, the rumble's product before `_ftol2`,
//! the height's difference, the clip's share), stored as the exe stores it; a moved float is loaded
//! as `FLD` loads it (a signalling NaN quieted) and compared as the exe's `FCOMP` and flag tests
//! compare it.

use super::{
    actor_frame, actor_p2_equip, actor_p3, actor_packages, actor_steps, actor_update,
    mobile_object, movement, word_as, FAMILY,
};
use crate::{animation, crt, dispatch, draw, extra_data, forms, game_update, multibound};
use engine_core::extend::Hook;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// The player.
const PLAYER: u32 = 0x011d_ea3c;
/// The exe's 0.0 as a double (`01012060`).
const ZERO_DOUBLE: u32 = 0x0101_2060;
/// The actor's process (+0x68) and its float +0x114 (the time the pain timer is measured by).
const PROCESS: u32 = 0x68;
const PAIN_CLOCK: u32 = 0x114;
/// The process's pain timer (+0x344).
const PAIN_TIMER: u32 = 0x344;
/// `Actor::ShouldUseAmmo`, called by address (JIP LN's RemoveAmmo answers it).
const SHOULD_USE_AMMO: u32 = 0x008a_8dd0;
/// The animation's slot value (`00491040`), `Animation::ClearGroup` (`00496080`),
/// `Animation::PlayGroup` (`00494740`) and `Animation::BlendOut` (`004994f0`).
const SLOT_VALUE: u32 = 0x0049_1040;
const CLEAR_GROUP: u32 = 0x0049_6080;
const PLAY_GROUP: u32 = 0x0049_4740;
const BLEND_OUT: u32 = 0x0049_94f0;
/// The reference's extra data list (`005d43c0`).
const EXTRA_LIST: u32 = 0x005d_43c0;
/// `ItemChange::HasModEffectActive_ov2` (`004bda70`, overridable) and
/// `TESObjectWEAP::GetFormClipRounds` (`004fe160`).
const HAS_MOD: u32 = 0x004b_da70;
const CLIP_ROUNDS: u32 = 0x004f_e160;
/// The clip count's setter (`006ecd40`).
const SET_COUNT: u32 = 0x006e_cd40;
/// The weapon's reload group (`0051e2a0`) and the weapon test that shifts it (`004938c0`).
const RELOAD_GROUP: u32 = 0x0051_e2a0;
const SHIFTED_GROUP: u32 = 0x0049_38c0;
/// The `GameSetting`s: the pain timer's delay, the get-hit effect's strength, the rumble's
/// duration and its two motors' strength.
const SETTING_PAIN_DELAY: u32 = 0x011d_0694;
const SETTING_HIT_EFFECT: u32 = 0x011c_f834;
const SETTING_RUMBLE_DURATION: u32 = 0x011d_0508;
const SETTING_RUMBLE_STRENGTH: u32 = 0x011d_0f48;
/// The double the rumble's duration is scaled by (`01017b70`).
const DURATION_SCALE: u32 = 0x0101_7b70;
/// The globals `TriggerPain` reads: the image space's state (+8 asked), the input devices and
/// the dialogue manager.
const IMAGE_SPACE_STATE: u32 = 0x011f_2250;
const INPUT_DEVICES: u32 = 0x011d_ea0c;
const DIALOGUE: u32 = 0x011f_1708;
/// The name `"Bip01 NonAccum"` (`01064f70`).
const BONE_NON_ACCUM: u32 = 0x0106_4f70;

/// A double constant of the exe (a memory operand of an x87 instruction).
fn double_at(e: &Engine, at: u32) -> f64 {
    f64::from_bits(e.mem.u64(at))
}

/// The actor's process (its word +0x68, read afresh where the exe reads it).
fn process_of(e: &Engine, actor: u32) -> u32 {
    e.mem.u32(actor.wrapping_add(PROCESS))
}

/// The actor's process through `008d8520`.
fn process(e: &mut Engine, actor: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor))
}

/// The value's address of a float `GameSetting` (`00403e20`).
fn setting(e: &mut Engine, setting: u32) -> u32 {
    typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, setting)
    )
}

/// The animation's value in `slot`.
fn slot_value(e: &mut Engine, anim: u32, slot: u32) -> u32 {
    e.call(SLOT_VALUE, &args![anim, slot]).u32()
}

/// The animation group in `slot` (`004301b0`).
fn slot_group(e: &mut Engine, anim: u32, slot: i32) -> u16 {
    typed_call!(
        extra_data::FAMILY,
        0x0043_01b0,
        extra_data::objects::sequence_word(e, anim, slot)
    )
}

/// An animation group's type (`005f2440`).
fn group_type(e: &mut Engine, group: u16) -> u32 {
    typed_call!(
        animation::FAMILY,
        0x005f_2440,
        animation::anim_group::type_of(e, group)
    )
}

/// `Animation::ClearGroup(group, 0.0)`.
fn clear_group(e: &mut Engine, anim: u32, group: u32) {
    e.call(CLEAR_GROUP, &args![anim, group, 0.0f32]);
}

/// `Actor::GetAnimGroup(first, 0, 0, 0)`.
fn anim_group(e: &mut Engine, actor: u32, first: u32) -> u16 {
    typed_call!(
        FAMILY,
        0x0089_7910,
        actor_p3::actor_get_anim_group(e, Ptr::new(actor), first, 0u32, 0u8, Ptr::NULL)
    )
}

/// The player's animation (`00950a60`): the first person's (1) or the third person's (0).
fn player_animation(e: &mut Engine, which: u8) -> u32 {
    let player = e.mem.u32(PLAYER);
    typed_call!(
        game_update::FAMILY,
        0x0095_0a60,
        game_update::player_steps::animation(e, player, which)
    )
}

// ---- The running package and the extra data ------------------------------------------------

// Typed from 008a78f0
/// `Actor::ShouldSkipFallOutBehavior` (`thiscall(actor, kind)`, `RET 4`, `AL`): with the process's
/// package (its slot 0x22c, asked without a test of the process) that has the flag 0x1000
/// (`0067a380`), the negation of its behaviour flag for `kind` (0, 1, 2, 4 to 8: the flags 1, 2,
/// 4, 0x10 to 0x100, `0067a850` to `0067ac50`); false for kind 3, above 8 (unsigned) and without
/// a package or the flag.
pub fn should_skip_fall_out_behavior(e: &mut Engine, this: Ptr, kind: u32) -> bool {
    let process = process_of(e, this.addr());
    let package = e.vcall(process, 0x22c, &[]).u32();
    if package == 0
        || !typed_call!(
            forms::FAMILY,
            0x0067_a380,
            forms::package_flags::pack_flag_1000(e, package)
        )
    {
        return false;
    }
    let flag = match kind {
        0 => typed_call!(
            forms::FAMILY,
            0x0067_a850,
            forms::package_flags::behavior_flag_1(e, package)
        ),
        1 => typed_call!(
            forms::FAMILY,
            0x0067_a8d0,
            forms::package_flags::behavior_flag_2(e, package)
        ),
        2 => typed_call!(
            forms::FAMILY,
            0x0067_a950,
            forms::package_flags::behavior_flag_4(e, package)
        ),
        4 => typed_call!(
            forms::FAMILY,
            0x0067_aa50,
            forms::package_flags::behavior_flag_10(e, package)
        ),
        5 => typed_call!(
            forms::FAMILY,
            0x0067_aad0,
            forms::package_flags::behavior_flag_20(e, package)
        ),
        6 => typed_call!(
            forms::FAMILY,
            0x0067_ab50,
            forms::package_flags::behavior_flag_40(e, package)
        ),
        7 => typed_call!(
            forms::FAMILY,
            0x0067_abd0,
            forms::package_flags::behavior_flag_80(e, package)
        ),
        8 => typed_call!(
            forms::FAMILY,
            0x0067_ac50,
            forms::package_flags::behavior_flag_100(e, package)
        ),
        _ => return false,
    };
    !flag
}

// Typed from 008a7f80
/// The actor's combat style (`thiscall`): its extra data's (`0042ea20`), else, with a process
/// whose package (its slot 0x22c, asked twice) is there, the package's (`006733e0`), else the
/// base form's (`004181e0`, its slot 0x188).
pub fn combat_style(e: &mut Engine, this: Ptr) -> u32 {
    let actor = this.addr();
    let list = e.call(EXTRA_LIST, &args![actor]).u32();
    let mut style = typed_call!(
        extra_data::FAMILY,
        0x0042_ea20,
        extra_data::more_setters::combat_style(e, list)
    );
    if style != 0 {
        return style;
    }
    if process_of(e, actor) != 0 {
        let process = process_of(e, actor);
        if e.vcall(process, 0x22c, &[]).u32() != 0 {
            let process = process_of(e, actor);
            let package = e.vcall(process, 0x22c, &[]).u32();
            style = typed_call!(
                multibound::FAMILY,
                0x0067_33e0,
                multibound::getters::word_at_48(e, Ptr::new(package))
            );
        }
    }
    if style != 0 {
        return style;
    }
    let base = typed_call!(
        extra_data::FAMILY,
        0x0041_81e0,
        extra_data::access::save_form(e, actor)
    );
    e.vcall(base, 0x188, &[]).u32()
}

// Typed from 008a8010
/// The actor's combat style set in its extra data (`0042ea50`; `thiscall`, `RET 4`); the combat
/// controller (the actor's slot 0x428), when there is one, is told (`0097f3f0`).
pub fn set_combat_style(e: &mut Engine, this: Ptr, style: u32) {
    let actor = this.addr();
    let list = e.call(EXTRA_LIST, &args![actor]).u32();
    typed_call!(
        extra_data::FAMILY,
        0x0042_ea50,
        extra_data::more_setters::set_combat_style(e, list, style)
    );
    let controller = e.vcall(actor, 0x428, &[]).u32();
    if controller != 0 {
        e.call(0x0097_f3f0, &args![controller]);
    }
}

// Typed from 008a8060
/// With the process's level (`0045cd60`, signed) below 2, a package of type 0x1b is created
/// (`00670b90`), set up (`00826b90(1)`, `006777b0(0)`) and given to the actor's slot 0x2f4 with
/// two ones (`thiscall`).
pub fn start_package_1b(e: &mut Engine, this: Ptr) {
    let actor = this.addr();
    let process = process(e, actor);
    if (typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) as i32) < 2 {
        let package = typed_call!(
            forms::FAMILY,
            0x0067_0b90,
            forms::package::create_package(e, 0x1b)
        );
        e.call(0x0082_6b90, &args![package, 1u32]);
        typed_call!(
            forms::FAMILY,
            0x0067_77b0,
            forms::package_place::calculate_procedure_type(e, package, 0)
        );
        e.vcall(actor, 0x2f4, &args![package, 1u32, 1u32]);
    }
}

// Typed from 008a80c0
/// `Actor::SetHasBeenEaten` (`thiscall(actor, value)`, `RET 4`): when the actor's slot 0x22c(0)
/// holds, the extra data of type 0x5f (`00410220` on the extra list), added when missing
/// (`0042e820`, asked again, the actor's slot 0x48 given 0x20000), is given `value` (`008a8150`).
pub fn set_has_been_eaten(e: &mut Engine, this: Ptr, value: u8) {
    let actor = this.addr();
    if !e.vcall(actor, 0x22c, &args![0u32]).bool() {
        return;
    }
    let list = e.call(EXTRA_LIST, &args![actor]).u32();
    let mut extra = typed_call!(
        dispatch::FAMILY,
        0x0041_0220,
        dispatch::extra::get_extra_data(e, Ptr::new(list), 0x5f)
    )
    .addr();
    if extra == 0 {
        let list = e.call(EXTRA_LIST, &args![actor]).u32();
        typed_call!(
            extra_data::FAMILY,
            0x0042_e820,
            extra_data::more_setters::add_dismemberment(e, list)
        );
        let list = e.call(EXTRA_LIST, &args![actor]).u32();
        extra = typed_call!(
            dispatch::FAMILY,
            0x0041_0220,
            dispatch::extra::get_extra_data(e, Ptr::new(list), 0x5f)
        )
        .addr();
        e.vcall(actor, 0x48, &args![0x20000u32]);
    }
    if extra != 0 {
        e.call(0x008a_8150, &args![extra, u32::from(value)]);
    }
}

// ---- The animation groups ----------------------------------------------------------------------

/// The clear of `008a7a90` on one animation: group 0 unless it holds the base group, groups 1, 2
/// (unless its group's type is 0xe6 to 0xeb, signed), 3 and 7, then the base group played when slot
/// 0 is left empty. Whether one of the slots cleared held `current` (each slot asked just before its
/// clear, only when `current` is not 0).
fn clear_groups(e: &mut Engine, actor: u32, anim: u32, current: u32) -> bool {
    let held = |e: &mut Engine, slot: u32| current != 0 && slot_value(e, anim, slot) == current;
    let mut found = held(e, 0);
    if slot_group(e, anim, 0) != anim_group(e, actor, 0) {
        clear_group(e, anim, 0);
    }
    found |= held(e, 1);
    clear_group(e, anim, 1);
    let group = slot_group(e, anim, 2);
    if !(0xe6..=0xeb).contains(&(group_type(e, group) as i32)) {
        found |= held(e, 2);
        clear_group(e, anim, 2);
    }
    found |= held(e, 3);
    clear_group(e, anim, 3);
    found |= held(e, 7);
    clear_group(e, anim, 7);
    if slot_value(e, anim, 0) == 0 {
        let group = anim_group(e, actor, 0);
        e.call(
            PLAY_GROUP,
            &args![anim, u32::from(group), 0u32, u32::MAX, u32::MAX],
        );
    }
    found
}

// Typed from 008a7a90
/// Unless the actor's slot 0x214 answers, the animation groups are cleared on the actor's
/// animation ([`actor_frame::actor_animation`]; `thiscall`) and, for the player, on its first
/// person's (`00950a60(1)`): group 0 unless it holds the base group (`00897910`), 1, 2 (unless its
/// type is 0xe6 to 0xeb), 3 and 7, and the base group played when slot 0 is left empty. When one
/// of the actor's slots cleared held the process's slot 0x3e8 answer (asked without a test of the
/// process), the anim action ends (`Actor::SetAnimAction(-1, 0)`).
pub fn reset_animation_groups(e: &mut Engine, this: Ptr) {
    let actor = this.addr();
    if e.vcall(actor, 0x214, &[]).u32() != 0 {
        return;
    }
    let process = process_of(e, actor);
    let current = e.vcall(process, 0x3e8, &[]).u32();
    let anim = typed_call!(FAMILY, 0x008b_70d0, actor_frame::actor_animation(e, this));
    let cleared_current = anim != 0 && clear_groups(e, actor, anim, current);
    if cleared_current {
        typed_call!(
            FAMILY,
            0x008a_73e0,
            actor_packages::set_anim_action(e, this, -1, 0)
        );
    }
    if actor == e.mem.u32(PLAYER) {
        let anim = player_animation(e, 1);
        if anim != 0 {
            clear_groups(e, actor, anim, 0);
        }
    }
}

// Typed from 008a8e50
/// `Actor::StopAttack` (`thiscall`): with a process whose slot 0x3e4 answers 2 or 4, the groups 4
/// and 2 are cleared on the player's two animations (`00950a60(1)` and `(0)`, 4 on each, then 2 on
/// each) or on the process's slot 0x1b8 answer, and the process's slot 0x3ec is given (-1, 0).
pub fn stop_attack(e: &mut Engine, this: Ptr) {
    let actor = this.addr();
    if process_of(e, actor) == 0 {
        return;
    }
    let process = process_of(e, actor);
    let state = e.vcall(process, 0x3e4, &[]).i32();
    if state != 2 && state != 4 {
        return;
    }
    if actor == e.mem.u32(PLAYER) {
        let first = player_animation(e, 1);
        let second = player_animation(e, 0);
        clear_group(e, first, 4);
        clear_group(e, second, 4);
        clear_group(e, first, 2);
        clear_group(e, second, 2);
    } else {
        let process = process_of(e, actor);
        let anim = e.vcall(process, 0x1b8, &[]).u32();
        clear_group(e, anim, 4);
        clear_group(e, anim, 2);
    }
    let process = process_of(e, actor);
    e.vcall(process, 0x3ec, &args![u32::MAX, 0u32]);
}

// Typed from 008a83c0
/// `004938c0` asked of `first`, then, whatever it answers, the actor's slot 0x3e8 given `first`,
/// `second` and the byte `third` (`thiscall`, `RET 0x10`: the fourth word is not read); its `AL`.
pub fn slot_3e8_after_test(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u8,
    _unused: u32,
) -> bool {
    e.call(SHIFTED_GROUP, &args![first]);
    e.vcall(this.addr(), 0x3e8, &args![first, second, u32::from(third)])
        .bool()
}

// Typed from 008a8870
/// Whether the anim action ([`actor_steps::anim_action`]) is 9 or 15 to 17 (signed; `AL`).
pub fn is_reload_action(e: &mut Engine, this: Ptr) -> bool {
    let action = typed_call!(FAMILY, 0x008a_7570, actor_steps::anim_action(e, this));
    action == 9 || (0xf..=0x11).contains(&action)
}

// Typed from 008a8820
/// The word +0x122 set (`thiscall`, `RET 4`; the animation's queued group).
pub fn set_word_122(e: &mut Engine, this: Ptr, value: u16) {
    e.mem.set_u16(this.addr().wrapping_add(0x122), value);
}

// ---- The pain and the ground -------------------------------------------------------------------

// Typed from 008a7f40
/// The process's pain timer (+0x344) set (`thiscall`, `RET 4`; `FLD`/`FSTP`, a signalling NaN
/// quieted).
pub fn set_pain_timer(e: &mut Engine, this: Ptr, value: f32) {
    e.mem.set_u32(
        this.addr().wrapping_add(PAIN_TIMER),
        x87_quiet_bits(value.to_bits()),
    );
}

// Typed from 008a7f60
/// The process's pain timer (+0x344; `FLD`, a signalling NaN quieted).
pub fn pain_timer(e: &mut Engine, this: Ptr) -> f32 {
    f32::from_bits(x87_quiet_bits(
        e.mem.u32(this.addr().wrapping_add(PAIN_TIMER)),
    ))
}

// Typed from 008a7d50
/// `Actor::TriggerPain` (`thiscall(actor, start_dialogue, show_effect)`, `RET 8`). Nothing when the
/// actor's slot 0x22c(0) or 0x230 answers, `00608d80` holds, it has no process (`008d8520`) or the
/// process's level (`0045cd60`) is not 0. On a thread that is treated specially
/// ([`actor_update::thread_is_special`]) the pain is queued (`0087b7c0` on
/// [`actor_update::current_object`]). Otherwise only when the actor's float +0x114 is not below
/// the pain timer ([`pain_timer`]; `FCOMPP`, `TEST AH, 5`, `JP`), or not above the timer less the
/// delay setting (`FSUBR`, `FCOMPP`, `TEST AH, 0x41`, `JNE`): the timer is set to +0x114 plus the
/// delay (`FADD`, stored as a float), and for the player the get-hit image space modifier is
/// triggered (`005299a0`, with `show_effect` and the image space's state 0) and, outside the menu
/// mode (`00702360`), the controller rumbles (`00a255b0`, its duration the setting times the
/// exe's double, truncated by `_ftol2`); `start_dialogue` starts the combat dialogue (`009839b0`).
pub fn trigger_pain(e: &mut Engine, this: Ptr, start_dialogue: u8, show_effect: u8) {
    let actor = this.addr();
    if e.vcall(actor, 0x22c, &args![0u32]).bool()
        || e.vcall(actor, 0x230, &[]).bool()
        || e.call(0x0060_8d80, &args![actor]).bool()
        || process(e, actor) == 0
    {
        return;
    }
    let level_owner = process(e, actor);
    if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, level_owner)) != 0 {
        return;
    }
    if typed_call!(FAMILY, 0x008c_7aa0, actor_update::thread_is_special(e)) {
        let object = typed_call!(FAMILY, 0x0045_37b0, actor_update::current_object(e));
        e.call(
            0x0087_b7c0,
            &args![
                object,
                actor,
                u32::from(start_dialogue),
                u32::from(show_effect)
            ],
        );
        return;
    }
    let owner = Ptr::new(process(e, actor));
    let timer = typed_call!(FAMILY, 0x008a_7f60, pain_timer(e, owner));
    let clock = x87_load32(e.mem.u32(actor.wrapping_add(PAIN_CLOCK)));
    if clock < f64::from(timer) {
        let timer = typed_call!(FAMILY, 0x008a_7f60, pain_timer(e, owner));
        let delay = setting(e, SETTING_PAIN_DELAY);
        let limit = x87_sub(f64::from(timer), x87_load32(e.mem.u32(delay)));
        let clock = x87_load32(e.mem.u32(actor.wrapping_add(PAIN_CLOCK)));
        if clock > limit {
            return;
        }
    }
    let delay = setting(e, SETTING_PAIN_DELAY);
    let clock = x87_load32(e.mem.u32(actor.wrapping_add(PAIN_CLOCK)));
    let next = x87_store32(x87_add(clock, x87_m32(e.mem.u32(delay))));
    let next = f32::from_bits(x87_quiet_bits(next));
    typed_call!(FAMILY, 0x008a_7f40, set_pain_timer(e, owner, next));
    if actor == e.mem.u32(PLAYER) {
        if show_effect != 0
            && typed_call!(
                leaf::FAMILY,
                0x0044_ddc0,
                leaf::word_at_8(e, IMAGE_SPACE_STATE)
            ) == 0
        {
            let strength = setting(e, SETTING_HIT_EFFECT);
            let strength = x87_quiet_bits(e.mem.u32(strength));
            let modifier = e.call(0x005d_2860, &[]).u32();
            e.call(0x0052_99a0, &args![modifier, strength, 0u32]);
        }
        if !e.call(0x0070_2360, &[]).bool() {
            let devices = e.mem.u32(INPUT_DEVICES);
            let controls = typed_call!(
                game_update::FAMILY,
                0x0087_7720,
                game_update::readers::controls(e, devices)
            );
            let scale = setting(e, SETTING_RUMBLE_DURATION);
            let product = x87_mul(x87_load32(e.mem.u32(scale)), double_at(e, DURATION_SCALE));
            let duration = crt::low_word(typed_call!(
                crt::FAMILY,
                0x00ec_62c0,
                crt::math::ftol2_sse(e, product)
            ));
            let high = setting(e, SETTING_RUMBLE_STRENGTH);
            let high = x87_quiet_bits(e.mem.u32(high));
            let low = setting(e, SETTING_RUMBLE_STRENGTH);
            let low = x87_quiet_bits(e.mem.u32(low));
            e.call(
                0x00a2_55b0,
                &args![controls, low, high, duration, 0u32, 0u32, 0u32, 0u32],
            );
        }
    }
    if start_dialogue != 0 {
        let dialogue = e.mem.u32(DIALOGUE);
        e.call(
            0x0098_39b0,
            &args![dialogue, actor, 0u32, 2u32, 2u32, 0u32, 0u32],
        );
    }
}

// Typed from 008a8300
/// `Actor::IsCloseToGround` (`thiscall(actor, limit)`, `RET 4`, `AL`): true without a character
/// controller ([`mobile_object::char_controller`]), a 3D model (`0043fcd0`) or its
/// `"Bip01 NonAccum"` node (`004aae30`); otherwise whether `limit` is at least the node's z
/// (`0045bb80`) less the controller's (`00812b00` into a local), the difference stored as a float
/// (`FCOMPP`, `TEST AH, 1`: a NaN answers false).
pub fn is_close_to_ground(e: &mut Engine, this: Ptr, limit: f32) -> bool {
    let controller = typed_call!(FAMILY, 0x0093_06d0, mobile_object::char_controller(e, this));
    if controller == 0 {
        return true;
    }
    let model = typed_call!(
        dispatch::FAMILY,
        0x0043_fcd0,
        dispatch::scene::reference_3d(e, this)
    )
    .addr();
    if model == 0 {
        return true;
    }
    let node = e.call(0x004a_ae30, &args![model, BONE_NON_ACCUM]).u32();
    if node == 0 {
        return true;
    }
    let vector = typed_call!(
        draw::FAMILY,
        0x0045_bb80,
        draw::packet::world_translate(e, node)
    );
    let node_z = e.mem.u32(vector.wrapping_add(8));
    e.with_stack(0x10, |e, position| {
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, position));
        e.call(0x0081_2b00, &args![controller, position]);
        let ground_z = e.mem.u32(position.addr().wrapping_add(8));
        let height = x87_store32(x87_sub(x87_load32(node_z), x87_m32(ground_z)));
        x87_load32(limit.to_bits()) >= x87_load32(height)
    })
}

// ---- The ammunition ----------------------------------------------------------------------------

// Typed from 008a8420
/// The reload of the actor's weapon with `weapon`'s ammunition (`thiscall(actor, weapon, mode,
/// flag)`, `RET 0xc`, `AL`): true at once without a weapon; the ammunition is the weapon's
/// current one (`00525980`), or the form itself for the form types 10, 11 and 13 (`00446390`),
/// false without one. The actor's inventory item of it (`004bf220`, `004d0650`) gives the count;
/// without the process's ammunition item change (its slot 0x14c) and with the item, one is made
/// (`operator new(0xc)`, `004bc550` with the item's form and the count) and given to the process's
/// slot 0x168. `mode` 2 plays the reload group when the clip is neither full nor at the count;
/// `mode` above 0 tells the combat controller (`0097f7a0`). With a count, the item and the item
/// change, the clip count is set (`006ecd40`): the count, or the clip's rounds when the actor does
/// not use ammunition (`ShouldUseAmmo`, by address, marked at `0x8A86B0` for JIP LN's RemoveAmmo,
/// then `004c0bf0`) or the rounds are fewer; `mode` 1 then starts the group (or keeps it,
/// [`set_word_122`]), and the answer is true. The item is released (`004459e0`) either way.
pub fn reload(e: &mut Engine, this: Ptr, weapon: u32, mode: i32, flag: u8) -> bool {
    let actor = this.addr();
    if weapon == 0 {
        return true;
    }
    let mut ammo = e.call(0x0052_5980, &args![weapon, actor]).u32();
    if ammo == 0 {
        let is_kind = |e: &mut Engine, kind: u32| e.call(0x0044_6390, &args![weapon]).u32() == kind;
        if is_kind(e, 10) || is_kind(e, 0xb) || is_kind(e, 0xd) {
            ammo = weapon;
        }
    }
    if ammo == 0 {
        return false;
    }
    let act = e.vcall(actor, 0x1e4, &[]).u32();
    let changes = e.call(0x004b_f220, &args![actor]).u32();
    let item = e.call(0x004d_0650, &args![changes, ammo, 0u32]).u32();
    let count = if item != 0 {
        typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, item))
    } else {
        0
    };
    let process = process_of(e, actor);
    let mut change = e.vcall(process, 0x14c, &[]).u32();
    let process = process_of(e, actor);
    let held = e.vcall(process, 0x148, &[]).u32();
    if change == 0 && item != 0 {
        let block = typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, 0xc)).addr();
        change = if block != 0 {
            let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
            e.call(0x004b_c550, &args![block, form, count]).u32()
        } else {
            0
        };
        let process = process_of(e, actor);
        e.vcall(process, 0x168, &args![change]);
    }
    if mode == 2 && change != 0 {
        let modifier = if held != 0 {
            e.call(HAS_MOD, &args![held, 2u32]).u8()
        } else {
            0
        };
        let rounds = e
            .call(CLIP_ROUNDS, &args![weapon, u32::from(modifier)])
            .u32();
        if rounds != typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, change))
            && count != typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, change))
        {
            let group_id = e.call(RELOAD_GROUP, &args![weapon, u32::from(flag)]).u32();
            let group = anim_group(e, actor, group_id);
            if group_type(e, group) == group_id {
                e.call(
                    PLAY_GROUP,
                    &args![act, u32::from(group), 1u32, u32::MAX, u32::MAX],
                );
                let sequence = slot_value(e, act, 4);
                typed_call!(
                    FAMILY,
                    0x008a_73e0,
                    actor_packages::set_anim_action(e, Ptr::new(actor), 9, sequence)
                );
            }
        }
    }
    if mode > 0 {
        let controller = e.vcall(actor, 0x428, &[]).u32();
        if controller != 0 {
            e.call(
                0x0097_f7a0,
                &args![controller, weapon, u32::from(mode == 2)],
            );
        }
    }
    let reloaded = count != 0 && item != 0 && change != 0;
    if reloaded {
        let mark = e.mark_caller(Hook::RemoveAmmo, 0x008a_86b0);
        let should = e.call(SHOULD_USE_AMMO, &args![actor, weapon]).bool();
        drop(mark);
        let uses_ammo = should || e.call(0x004c_0bf0, &args![weapon]).bool();
        let take_rounds = !uses_ammo
            || (e.call(CLIP_ROUNDS, &args![weapon, u32::from(flag)]).i32()) < count as i32;
        let count = if take_rounds {
            e.call(CLIP_ROUNDS, &args![weapon, u32::from(flag)]).u32()
        } else {
            count
        };
        e.call(SET_COUNT, &args![change, count]);
        if mode == 1 {
            let mut group_id = e.call(RELOAD_GROUP, &args![weapon, u32::from(flag)]).u32();
            if e.call(SHIFTED_GROUP, &args![weapon]).bool() {
                group_id = group_id.wrapping_sub(0x17);
            }
            let group = anim_group(e, actor, group_id);
            if group_type(e, group) == group_id {
                if e.call(0x0052_4b40, &args![weapon]).bool() {
                    e.call(BLEND_OUT, &args![act, 5u32, 0u32]);
                    e.call(BLEND_OUT, &args![act, 6u32, 0u32]);
                    e.call(
                        PLAY_GROUP,
                        &args![act, u32::from(group), 1u32, u32::MAX, u32::MAX],
                    );
                    let sequence = slot_value(e, act, 4);
                    typed_call!(
                        FAMILY,
                        0x008a_73e0,
                        actor_packages::set_anim_action(e, Ptr::new(actor), 9, sequence)
                    );
                } else {
                    typed_call!(FAMILY, 0x008a_8820, set_word_122(e, Ptr::new(act), group));
                }
            }
        }
    }
    if item != 0 {
        e.call(0x0044_59e0, &args![item, 1u32]);
    }
    reloaded
}

// Typed from 008a8840
/// `Actor::QueueReload` (`thiscall`): with a process, its slot 0x614 given 2.
pub fn queue_reload(e: &mut Engine, this: Ptr) {
    let actor = this.addr();
    if process_of(e, actor) != 0 {
        let process = process_of(e, actor);
        e.vcall(process, 0x614, &args![2u32]);
    }
}

// Typed from 008a88b0
/// The count (`00726070`) of the process's ammunition item change (its slot 0x14c, asked without a
/// test of the process), -1 without one.
pub fn clip_count(e: &mut Engine, this: Ptr) -> u32 {
    let process = process_of(e, this.addr());
    let change = e.vcall(process, 0x14c, &[]).u32();
    if change == 0 {
        u32::MAX
    } else {
        typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, change))
    }
}

// Typed from 008a88f0
/// `Actor::GetCurrentAmmoClipPercent` (`thiscall`, `ST0`): the count of the process's ammunition
/// item change (slot 0x14c, asked without a test of the process) over the clip's rounds of the
/// weapon item change's form (slot 0x148, `004fe160` with its mod effect 2), each an integer
/// stored as a float (`FILD`, `FSTP`), the quotient stored as a float; 1.0 without the item changes
/// or with no rounds (`FCOMP` with 0.0, `TEST AH, 0x44`, `JP`).
pub fn ammo_clip_percent(e: &mut Engine, this: Ptr) -> f32 {
    let actor = this.addr();
    let process = process_of(e, actor);
    let change = e.vcall(process, 0x14c, &[]).u32();
    if change == 0 {
        return 1.0;
    }
    let process = process_of(e, actor);
    let held = e.vcall(process, 0x148, &[]).u32();
    if held == 0 {
        return 1.0;
    }
    let weapon = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, held));
    let modifier = e.call(HAS_MOD, &args![held, 2u32]).u8();
    let rounds = e
        .call(CLIP_ROUNDS, &args![weapon, u32::from(modifier)])
        .i32();
    let clip = x87_store32(f64::from(rounds));
    let count = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, change)) as i32;
    let count = x87_store32(f64::from(count));
    if x87_load32(clip) == double_at(e, ZERO_DOUBLE) {
        return 1.0;
    }
    f32::from_bits(x87_store32(x87_div(x87_load32(count), x87_m32(clip))))
}

// Typed from 008a89a0
/// The shots used of the clip (`thiscall(actor, amount)`, `RET 4`; 0 without a process or its
/// item changes, slots 0x148 and 0x14c): `amount` (-1: the process's slot 0x440, a byte) times the
/// weapon's ammunition per shot (`00524b60`, without a weapon form `amount` as it is), at most the
/// count, is taken off it (`006ecd40`). When the actor uses ammunition (`ShouldUseAmmo`, by
/// address) the actor's slot 0x17c removes the shots of the ammunition. With nothing left the
/// process's slot 0x6b8 answer, when there is one, is given 0.0 (`00560cf0`); a weapon whose
/// regeneration (`00709430` with its mod effect 6) is at most 0.0 and for which the actor's slot
/// 0x3ec answers takes the item change's count again; otherwise, when both item changes are of one
/// form, its biped models are released (`004ab5b0`: the player's two, `00950b00`, or the actor's
/// slot 0x1e8) and the process drops the weapon (slot 0x160, the weapon-out state set to 0). Still
/// with nothing left the ammunition is unequipped (`0088c790`), the combat controller told
/// (`0097f6d0`) and, with the process's forced update byte, the follower barks (`008d5cb0`, 7).
/// Returns the count left.
pub fn use_ammo(e: &mut Engine, this: Ptr, amount: u32) -> u32 {
    let actor = this.addr();
    let slot = |e: &mut Engine, slot: u32| {
        let process = process_of(e, actor);
        e.vcall(process, slot, &[]).u32()
    };
    let form_of = |e: &mut Engine, change: u32| {
        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, change))
    };
    if process_of(e, actor) == 0 || slot(e, 0x148) == 0 || slot(e, 0x14c) == 0 {
        return 0;
    }
    let change = slot(e, 0x14c);
    let mut left = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, change));
    let held = slot(e, 0x148);
    let weapon = form_of(e, held);
    let change = slot(e, 0x14c);
    let ammo = form_of(e, change);
    let mut used = if amount == u32::MAX {
        let process = process_of(e, actor);
        u32::from(e.vcall(process, 0x440, &[]).u8())
    } else {
        amount
    };
    if weapon != 0 {
        let per_shot = typed_call!(
            game_update::FAMILY,
            0x0052_4b60,
            game_update::readers::ammo_per_shot(e, weapon)
        );
        used = u32::from(per_shot).wrapping_mul(used);
    }
    used = used.min(left);
    left -= used;
    let change = slot(e, 0x14c);
    e.call(SET_COUNT, &args![change, left]);
    if e.call(SHOULD_USE_AMMO, &args![actor, weapon]).bool() {
        let change = slot(e, 0x14c);
        let form = form_of(e, change);
        e.vcall(
            actor,
            0x17c,
            &args![form, 0u32, used, 0u32, 0u32, 0u32, 0u32, 0u32, 1u32, 0u32],
        );
    }
    if left == 0 {
        let drain = slot(e, 0x6b8);
        if drain != 0 {
            e.call(0x0056_0cf0, &args![drain, 0.0f32]);
        }
        let mut regenerated = false;
        if slot(e, 0x148) != 0 {
            let held = slot(e, 0x148);
            let modifier = e.call(HAS_MOD, &args![held, 6u32]).u8();
            let held = slot(e, 0x148);
            let form = form_of(e, held);
            let rate = e.call(0x0070_9430, &args![form, u32::from(modifier)]).f64();
            if rate <= double_at(e, ZERO_DOUBLE) {
                let held = slot(e, 0x148);
                let modifier = e.call(HAS_MOD, &args![held, 2u32]).u8();
                let drawn = typed_call!(
                    FAMILY,
                    0x008a_16d0,
                    actor_p3::actor_is_weapon_drawn(e, Ptr::new(actor))
                );
                let held = slot(e, 0x148);
                let form = form_of(e, held);
                if e.vcall(
                    actor,
                    0x3ec,
                    &args![form, u32::from(drawn), u32::from(modifier), 0u32],
                )
                .bool()
                {
                    let change = slot(e, 0x14c);
                    left = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, change));
                    regenerated = true;
                }
            }
        }
        if !regenerated && slot(e, 0x148) != 0 && slot(e, 0x14c) != 0 {
            let held = slot(e, 0x148);
            let weapon_form = form_of(e, held);
            let change = slot(e, 0x14c);
            if weapon_form == form_of(e, change) {
                if actor == e.mem.u32(PLAYER) {
                    for which in [1u32, 0] {
                        let player = e.mem.u32(PLAYER);
                        let biped = e.call(0x0095_0b00, &args![player, which]).u32();
                        e.call(0x004a_b5b0, &args![biped]);
                    }
                } else if e.vcall(actor, 0x1e8, &[]).u32() != 0 {
                    let biped = e.vcall(actor, 0x1e8, &[]).u32();
                    e.call(0x004a_b5b0, &args![biped]);
                }
                let process = process_of(e, actor);
                e.vcall(process, 0x160, &args![0u32, 0u32, 0u32]);
                typed_call!(
                    FAMILY,
                    0x008a_6840,
                    actor_packages::set_weapon_out(e, Ptr::new(actor), 0)
                );
            }
        }
    }
    if left == 0 {
        typed_call!(
            FAMILY,
            0x0088_c790,
            actor_p2_equip::queue_un_equip_object(
                e,
                Ptr::new(actor),
                word_as(ammo),
                1i32,
                Ptr::NULL,
                0u8,
                0u8,
                1u8
            )
        );
        let controller = e.vcall(actor, 0x428, &[]).u32();
        if controller != 0 {
            e.call(0x0097_f6d0, &args![controller, 0u32]);
        }
        if typed_call!(FAMILY, 0x0056_6950, movement::force_next_update(e, this)) != 0 {
            e.call(0x008d_5cb0, &args![actor, 7u32]);
        }
    }
    left
}

// Typed from 008a8e30
/// Whether the weapon's flags word (+0x12c) has bit 1 (`AL`).
pub fn weapon_flag_2(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr().wrapping_add(0x12c)) & 2 != 0
}
