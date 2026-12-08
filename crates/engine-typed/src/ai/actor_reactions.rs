//! `Actor`'s reactions to other actors and to its own death, and the small queries around them
//! (`Actor` in its Xbox PDB source unit, part 5, `008b00c0` to `008b1070`).
//!
//! - The character controller's `0x4000` flag from the actor value `0x15` (`008b00c0`) and
//!   `Actor::IsVisible` (`008b0190`).
//! - `Actor::DoDeathStuff` (`008b01c0`): the death record, the murder alarm, the player's process
//!   reaction, the killer's script action flags, the process's stop and the life state.
//! - `Actor::GetShouldAttackActor` (`008b06d0`) with its caller that asks it as engaged
//!   (`008b0670`), and `Actor::GetShouldHelp` (`008b0970`).
//! - `Actor::ReloadTargets` (`008b0b00`) and the reload with the queued flag (`008b0ac0`); the
//!   process's slot `0x52c` (`008b0ba0`); `Actor::InitLightingPropertyPtr` (`008b0bd0`).
//! - The `MagicTarget` base's thunks (`this` the actor + 0xa4): the process's slots `0x5e4` and
//!   `0x5ec` (`008b0d30`, `008b0d70`) and the permanent modifier (`008b0db0`).
//! - The gun skill value by selector with its four caches (`008b0dd0`), with JIP LN NVSE's O19
//!   seam at its iron sights test (`0x8b0fbf`), and the dialogue package's re-run (`008b1070`).
//!
//! **Native.** Between these and the AI family's other functions the calls are typed calls (the
//! recursive asks of `008b06d0` and `008b0970` too, and `GetFactionFightReaction` (`008b87a0`,
//! [`super::actor_factions`])); the other families' typed functions are typed
//! calls too (the leaves, the havok flag mask, the AI queries' bytes and package type, the
//! settings' readers, the player's animation, the extra data, the C runtime's `_strnicmp`, the
//! scene's children, the folded false answer and word +0xb8, the package's dialogue flag). Every
//! slot is called through the slot, and every other callee by address, as the exe calls it;
//! `Script::SetActionFlag` (`005ac750`), `004bda70` and `008bca90` stay calls by address, as a fix
//! or an extender can override them.
//!
//! **Threads and floats.** These run on main and on the AI threads, so the family's row says both.
//! Most floats here are moved (a slot's or a callee's answer handed back, a cache read and
//! returned, `FLDZ`) or compared against the exe's double 0.0 as `FCOMP` and the flag tests
//! compare them. The two computed ones are the VATS gun skill's product with the game setting and
//! its sum with the process's base value, each stored as a float: one double operation rounded to
//! a float, the exe's result at either precision for the float operands it gets.

use super::{
    actor_core_packages, actor_core_values, actor_factions, actor_frame, actor_p3, actor_p6,
    actor_p6b, actor_p7, mobile_object, movement, process_lists, word_as, FAMILY,
};
use crate::native::to_float;
use crate::{ai_queries, crt, dispatch, draw, extra_data, forms, game_update, havok, magic};
use engine_core::abi::Ret;
use engine_core::extend::jip_patches::CREATURE_SPREAD_FIX;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// `PlayerCharacter::pSingleton`.
const PLAYER: u32 = 0x011d_ea3c;
/// The exe's 0.0 as a double (`FCOMP`'s operand).
const ZERO_DOUBLE: u32 = 0x0101_2060;
/// The process lists, the lip sync manager and the VATS state (its mode at +8).
const PROCESS_LISTS: u32 = 0x011e_0e80;
const LIP_SYNC_MANAGER: u32 = 0x011f_11e0;
const VATS_STATE: u32 = 0x011f_2250;
/// The actor's fields (PC offsets): its process, killer, murder alarm, queued reload, visibility
/// flags, death record and the gun skill's four caches.
const PROCESS: u32 = 0x68;
const MY_KILLER: u32 = 0xc0;
const MURDER_ALARM: u32 = 0xc4;
const RELOAD_TARGET_QUEUED: u32 = 0xf1;
const VIS_FLAGS: u32 = 0x11c;
const SET_ON_DEATH: u32 = 0x174;
const GUN_SKILL_GUN: u32 = 0x178;
const GUN_SKILL_HUD: u32 = 0x17c;
const GUN_SKILL_ACTOR: u32 = 0x180;
const GUN_SKILL_VATS: u32 = 0x184;
/// The callees by address: `PlayerCharacter::IsTargetPerceivedAndHostile`,
/// `BGSEntryPoint::HandleEntryPoint` (cdecl), `Animation::ReloadTargets`, `Actor::SetLifeState`
/// and the extra data list (`005d43c0`).
const IS_TARGET_PERCEIVED_AND_HOSTILE: u32 = 0x0093_dee0;
const HANDLE_ENTRY_POINT: u32 = 0x005e_58f0;
const ANIMATION_RELOAD_TARGETS: u32 = 0x0049_9240;
const SET_LIFE_STATE: u32 = 0x008a_1800;
const EXTRA_DATA_LIST: u32 = 0x005d_43c0;
/// The dialogue package's type.
const DIALOGUE_PACKAGE: i32 = 0x1c;

/// The exe's double 0.0.
fn zero_double(e: &Engine) -> f64 {
    f64::from_bits(e.mem.u64(ZERO_DOUBLE))
}

/// The actor's process (its word +0x68, read afresh where the exe reads it).
fn process_of(e: &Engine, actor: u32) -> u32 {
    e.mem.u32(actor.wrapping_add(PROCESS))
}

/// The actor's process through `008d8520`.
fn fetch_process(e: &mut Engine, actor: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor))
}

/// A slot of the actor's process, the process fetched through `008d8520` first.
fn process_call(e: &mut Engine, actor: u32, slot: u32, words: &[u32]) -> Ret {
    let process = fetch_process(e, actor);
    e.vcall(process, slot, words)
}

/// The player's teammate byte (`00566950`).
fn is_teammate(e: &mut Engine, actor: u32) -> bool {
    typed_call!(
        FAMILY,
        0x0056_6950,
        movement::force_next_update(e, Ptr::new(actor))
    ) != 0
}

/// `Actor::bInCombat` (`00493bb0`).
fn in_combat(e: &mut Engine, actor: u32) -> bool {
    typed_call!(
        ai_queries::FAMILY,
        0x0049_3bb0,
        ai_queries::queries::byte_at_104(e, actor)
    ) != 0
}

/// A package's type (`0041ca90`).
fn package_type(e: &mut Engine, package: u32) -> i32 {
    typed_call!(
        ai_queries::FAMILY,
        0x0041_ca90,
        ai_queries::queries::package_type(e, package)
    )
}

/// The extra data list's talking actor removed (`0042e130`).
fn remove_talking_actor(e: &mut Engine, list: u32) {
    typed_call!(
        extra_data::FAMILY,
        0x0042_e130,
        extra_data::more_setters::remove_talking_actor(e, list)
    );
}

/// `Script::SetActionFlag` (`005ac750`, cdecl, overridable) on `target` with the actor's extra
/// data list.
fn set_action_flag(e: &mut Engine, this: u32, target: u32, flag: u32) {
    let list = e.call(EXTRA_DATA_LIST, &args![this]).u32();
    e.call(0x005a_c750, &args![target, list, flag]);
}

// Typed from 008b00c0
/// The character controller's state flag `0x4000` (state at +0x410) set exactly when the actor
/// value `0x15` (`0087f9c0`) is the exe's 0.0, when the actor has a controller whose state lacks
/// `0x10000000`.
pub fn sync_controller_flag(e: &mut Engine, this: Ptr) {
    let controller = typed_call!(FAMILY, 0x0093_06d0, mobile_object::char_controller(e, this));
    if controller == 0 {
        return;
    }
    let state = controller.wrapping_add(0x410);
    if typed_call!(
        havok::FAMILY,
        0x0062_1270,
        havok::bodies::flags_masked(e, state, 0x1000_0000)
    ) != 0
    {
        return;
    }
    let value = typed_call!(FAMILY, 0x0087_f9c0, actor_core_values::value_15(e, this));
    let is_zero = value == zero_double(e);
    e.call(0x0062_9670, &args![state, 0x4000u32, u32::from(is_zero)]);
}

// Typed from 008b0190
/// `Actor::IsVisible`: every bit of `mask` set in the visibility flags (+0x11c).
pub fn is_visible(e: &mut Engine, this: Ptr, mask: u32) -> bool {
    let flags = e.mem.u32(this.addr().wrapping_add(VIS_FLAGS));
    (!(flags & mask) & mask) == 0
}

// Typed from 008b01c0
/// `Actor::DoDeathStuff`: nothing for an actor whose animation (slot 0x1e4) is a death one
/// (`00491040`) while its form lacks flag 0x800, or that is essential while the setting at
/// `011e0888` is on. The first time it records the death (+0x174), raises the murder alarm for a
/// killer (+0xc0) that answers slot 0x218 (`008c09e0`, or the owner's witness through the process
/// lists and `008c0460` with action flag 0x20), lets the player's process react (slot 0xfc with
/// the actor's position), clears the owner's extra crime flag, sets action flag 0x10 on the
/// killer and stops the process; then (every time) the life state 2, the combat's end, the
/// process's resets and `008bca90`.
pub fn do_death_stuff(e: &mut Engine, this: Ptr) {
    let actor = this.addr();
    let animation = e.vcall(actor, 0x1e4, &args![]).u32();
    if animation != 0
        && e.call(0x0049_1040, &args![animation, 0u32]).u32() != 0
        && !typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, actor))
    {
        return;
    }
    let essential_only = typed_call!(
        game_update::FAMILY,
        0x0040_8d60,
        game_update::readers::setting_byte(e, 0x011e_0888)
    );
    if e.mem.u8(essential_only) != 0 && e.call(0x0087_f3d0, &args![this]).bool() {
        return;
    }
    if e.mem.u8(actor.wrapping_add(SET_ON_DEATH)) != 0 {
        e.call(SET_LIFE_STATE, &args![this, 2u32]);
        return;
    }
    e.mem.set_u8(actor.wrapping_add(SET_ON_DEATH), 1);
    let player = e.mem.u32(PLAYER);
    let killer = e.mem.u32(actor.wrapping_add(MY_KILLER));
    if e.mem.u8(actor.wrapping_add(MURDER_ALARM)) != 0
        && killer != 0
        && e.vcall(killer, 0x218, &args![]).bool()
    {
        let mut witness = actor;
        let owner = e.call(0x0056_7790, &args![this]).u32();
        let slot_21c = e.vcall(actor, 0x21c, &args![]).bool();
        if !slot_21c && owner == 0 {
            typed_call!(
                FAMILY,
                0x008c_09e0,
                actor_p7::alarm_crime_4(e, this, Ptr::new(killer))
            );
        } else {
            if owner != 0 {
                if e.call(0x0040_1170, &args![owner]).u32() == 0x2a {
                    witness = e
                        .call(0x0097_0a20, &args![PROCESS_LISTS, owner, 0u32])
                        .u32();
                } else if e.call(0x0040_1170, &args![owner]).u32() == 8 {
                    witness = e
                        .call(0x0097_0b30, &args![PROCESS_LISTS, owner, 0u32, 0u32])
                        .u32();
                }
            }
            set_action_flag(e, actor, killer, 0x20);
            let killer = e.mem.u32(actor.wrapping_add(MY_KILLER));
            if witness != 0 && killer != 0 {
                typed_call!(
                    FAMILY,
                    0x008c_0460,
                    actor_p7::attack_alarm(e, word_as(witness), Ptr::new(killer), false, 1u32)
                );
            }
            e.mem.set_u8(actor.wrapping_add(MURDER_ALARM), 0);
        }
    }
    let killer = e.mem.u32(actor.wrapping_add(MY_KILLER));
    if killer == player {
        let process = fetch_process(e, killer);
        let position = e.vcall(actor, 0x1f4, &args![]).u32();
        let (x, y, z) = (
            e.mem.u32(position),
            e.mem.u32(position.wrapping_add(4)),
            e.mem.u32(position.wrapping_add(8)),
        );
        e.vcall(process, 0xfc, &args![killer, x, y, z, 0u32, 4u32, 0u32]);
    }
    let killer = e.mem.u32(actor.wrapping_add(MY_KILLER));
    if killer == player && e.mem.u8(actor.wrapping_add(MURDER_ALARM)) != 0 {
        let extra = typed_call!(
            extra_data::FAMILY,
            0x0041_81e0,
            extra_data::access::save_form(e, actor)
        );
        if extra != 0 {
            e.call(0x0047_ead0, &args![extra.wrapping_add(0x30), 0u32]);
        }
    }
    let killer = e.mem.u32(actor.wrapping_add(MY_KILLER));
    set_action_flag(e, actor, killer, 0x10);
    if fetch_process(e, actor) != 0 {
        let process = fetch_process(e, actor);
        let limit = e.mem.u32(0x0101_6970);
        e.vcall(process, 0x4b4, &args![limit]);
        let process = fetch_process(e, actor);
        e.vcall(process, 0x4c0, &args![this, 0u32, 0u32, 0x7fu32]);
    }
    e.call(SET_LIFE_STATE, &args![this, 2u32]);
    if in_combat(e, actor) {
        e.vcall(actor, 0x434, &args![0u32]);
    }
    let process = process_of(e, actor);
    if process != 0 {
        typed_call!(
            FAMILY,
            0x0088_1680,
            actor_core_packages::end_interrupt_package(e, this, false)
        );
        e.vcall(process, 0x214, &args![]);
        e.vcall(process, 0x234, &args![]);
    }
    e.call(0x008b_ca90, &args![this, 0u32]);
}

// Typed from 008b0670
/// True when `other` is not the player and `this` is the player or the player's teammate;
/// otherwise [`should_attack_actor`] asked as engaged (its out word discarded).
pub fn should_attack_engaged(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let player = e.mem.u32(PLAYER);
    let must_ask = if other.addr() == player {
        true
    } else if this.addr() == player {
        false
    } else {
        !is_teammate(e, this.addr())
    };
    if !must_ask {
        return true;
    }
    e.with_stack(4, |e, out| {
        typed_call!(
            FAMILY,
            0x008b_06d0,
            should_attack_actor(e, this, other, true, out, false)
        )
    })
}

// Typed from 008b06d0
/// `Actor::GetShouldAttackActor`: whether `this` should attack `target`, the faction fight
/// reaction stored at `out`. A teammate of the player judges the player by its anger, a target
/// answering slot 0x1a0 never, and without `FollowerSwitchAggressive` only a target in combat
/// with the player or itself; with it its aggression counts as 1 and the reaction is the
/// target's to the player. An actor facing a teammate asks about the player instead. Engaged
/// (`engaged`, or the target in combat with it or, for a teammate, with the player, unless
/// `ignore_combat`) it attacks unless the reaction is 2 or 3 and the target fights; otherwise by
/// aggression and reaction. `HandleEntryPoint` 0xf has the last word.
pub fn should_attack_actor(
    e: &mut Engine,
    this: Ptr,
    target: Ptr,
    engaged: bool,
    out: Ptr,
    ignore_combat: bool,
) -> bool {
    let player = e.mem.u32(PLAYER);
    let mut engaged = engaged;
    let mut follower = false;
    let teammate = is_teammate(e, this.addr());
    if teammate {
        if target.addr() == player {
            return typed_call!(FAMILY, 0x008b_ffc0, actor_p7::is_angry_with_player(e, this));
        }
        if e.vcall(target.addr(), 0x1a0, &args![0u32]).bool() {
            return false;
        }
        let switch_aggressive = typed_call!(
            FAMILY,
            0x008c_1740,
            actor_p7::script_variable(e, this, 0x0107_1de0u32)
        );
        if switch_aggressive == zero_double(e) {
            if !in_combat(e, target.addr()) {
                return false;
            }
            return typed_call!(
                FAMILY,
                0x008b_c700,
                actor_p6b::in_combat_with_actor(e, target, player)
            ) || typed_call!(
                FAMILY,
                0x008b_c700,
                actor_p6b::in_combat_with_actor(e, target, word_as(this))
            );
        }
        follower = true;
    } else if is_teammate(e, target.addr()) {
        return e.with_stack(4, |e, ignored| {
            typed_call!(
                FAMILY,
                0x008b_06d0,
                should_attack_actor(e, this, Ptr::new(player), engaged, ignored, false)
            )
        });
    }
    let aggression = if follower {
        1
    } else {
        typed_call!(FAMILY, 0x008b_ea10, actor_p6b::aggression(e, this)) as i32
    };
    if aggression == 3 {
        return true;
    }
    if (typed_call!(
        FAMILY,
        0x008b_c700,
        actor_p6b::in_combat_with_actor(e, target, word_as(this))
    ) || (is_teammate(e, this.addr())
        && typed_call!(
            FAMILY,
            0x008b_c700,
            actor_p6b::in_combat_with_actor(e, target, player)
        )))
        && !ignore_combat
    {
        engaged = true;
    }
    e.with_stack(8, |e, scratch| {
        let reaction = if follower && !target.is_null() {
            typed_call!(
                FAMILY,
                0x008b_87a0,
                actor_factions::faction_fight_reaction(e, target, Ptr::new(player), scratch)
            )
        } else {
            typed_call!(
                FAMILY,
                0x008b_87a0,
                actor_factions::faction_fight_reaction(e, this, target, scratch)
            )
        };
        e.mem.set_i32(out.addr(), reaction);
        let verdict = scratch.addr().wrapping_add(4);
        e.mem.set_u8(verdict, 0);
        if target.addr() == player
            && typed_call!(FAMILY, 0x008b_ffc0, actor_p7::is_angry_with_player(e, this))
        {
            e.mem.set_u8(verdict, 1);
        } else if engaged {
            if (typed_call!(FAMILY, 0x008b_ea10, actor_p6b::aggression(e, target)) as i32) == 3
                || (reaction != 3 && reaction != 2)
            {
                e.mem.set_u8(verdict, 1);
            }
        } else {
            let attacks = match aggression {
                1 => {
                    reaction == 1
                        && (!teammate
                            || e.call(IS_TARGET_PERCEIVED_AND_HOSTILE, &args![player, target])
                                .bool())
                }
                2 => reaction <= 1,
                3 => true,
                _ => false,
            };
            if attacks {
                e.mem.set_u8(verdict, 1);
            }
        }
        e.call(HANDLE_ENTRY_POINT, &args![0xfu32, this, target, verdict]);
        e.mem.u8(verdict) != 0
    })
}

// Typed from 008b0970
/// `Actor::GetShouldHelp`: never nobody, always oneself. A teammate of the player helps the
/// player unless angry with it, refuses a target in combat with the player or itself, and
/// otherwise helps whom the player would; an actor facing a teammate asks about the player. Else
/// never one whose aggression is 3, and by assistance (1: the faction reaction 2; 2: 2 or 3).
pub fn should_help(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if other.is_null() {
        return false;
    }
    if other == this {
        return true;
    }
    let player = e.mem.u32(PLAYER);
    if is_teammate(e, this.addr()) {
        if other.addr() == player {
            return !typed_call!(FAMILY, 0x008b_ffc0, actor_p7::is_angry_with_player(e, this));
        }
        if in_combat(e, other.addr())
            && (typed_call!(
                FAMILY,
                0x008b_c700,
                actor_p6b::in_combat_with_actor(e, other, player)
            ) || typed_call!(
                FAMILY,
                0x008b_c700,
                actor_p6b::in_combat_with_actor(e, other, word_as(this))
            ))
        {
            return false;
        }
        return typed_call!(FAMILY, 0x008b_0970, should_help(e, Ptr::new(player), other));
    }
    if is_teammate(e, other.addr()) {
        return typed_call!(FAMILY, 0x008b_0970, should_help(e, this, Ptr::new(player)));
    }
    if (typed_call!(FAMILY, 0x008b_ea10, actor_p6b::aggression(e, other)) as i32) == 3 {
        return false;
    }
    let assistance = (typed_call!(FAMILY, 0x008b_eae0, actor_p6b::assistance(e, this)) as i32);
    let reaction = e.with_stack(4, |e, flag| {
        typed_call!(
            FAMILY,
            0x008b_87a0,
            actor_factions::faction_fight_reaction(e, this, other, flag)
        )
    });
    match assistance {
        1 => reaction == 2,
        2 => reaction == 3 || reaction == 2,
        _ => false,
    }
}

// Typed from 008b0ac0
/// The animation's (slot 0x1e4) targets reloaded with the queued byte (+0xf1), which is then
/// cleared.
pub fn reload_queued_targets(e: &mut Engine, this: Ptr) {
    let queued = u32::from(e.mem.u8(this.addr().wrapping_add(RELOAD_TARGET_QUEUED)));
    let animation = e.vcall(this.addr(), 0x1e4, &args![]).u32();
    e.call(ANIMATION_RELOAD_TARGETS, &args![animation, queued]);
    e.mem
        .set_u8(this.addr().wrapping_add(RELOAD_TARGET_QUEUED), 0);
}

// Typed from 008b0b00
/// `Actor::ReloadTargets`: the player's first and then third person animations' targets
/// reloaded with `flag`, each one there is; any other actor's animation's when it has one and a
/// process.
pub fn reload_targets(e: &mut Engine, this: Ptr, flag: u8) {
    let player = e.mem.u32(PLAYER);
    if this.addr() == player {
        for first_person in [1u8, 0] {
            if player_animation(e, player, first_person) != 0 {
                let animation = player_animation(e, player, first_person);
                e.call(ANIMATION_RELOAD_TARGETS, &args![animation, flag]);
            }
        }
    } else if actor_animation(e, this) != 0 && process_of(e, this.addr()) != 0 {
        let animation = actor_animation(e, this);
        e.call(ANIMATION_RELOAD_TARGETS, &args![animation, flag]);
    }
}

/// `PlayerCharacter::GetAnimation` (`00950a60`).
fn player_animation(e: &mut Engine, player: u32, first_person: u8) -> u32 {
    typed_call!(
        game_update::FAMILY,
        0x0095_0a60,
        game_update::player_steps::animation(e, player, first_person)
    )
}

/// `Actor::GetAnimation` (`008b70d0`).
fn actor_animation(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(FAMILY, 0x008b_70d0, actor_frame::actor_animation(e, this))
}

// Typed from 008b0ba0
/// The process's slot 0x52c, or 0 without a process.
pub fn process_slot_52c(e: &mut Engine, this: Ptr) -> u32 {
    let process = process_of(e, this.addr());
    if process == 0 {
        return 0;
    }
    e.vcall(process, 0x52c, &args![]).u32()
}

// Typed from 008b0bd0
/// `Actor::InitLightingPropertyPtr`: with a process and a node whose first child (slot 0xc) is
/// there, the lighting source is the child named `"SkinAttachment"` (`004aae30`), else the first
/// grandchild list of a child not named `"BIP..."` that has children, a lighting property
/// (`004b2960`) and a property (`004b5710`), else the first child; its property goes to the
/// process (slot 0x4fc).
pub fn init_lighting_property(e: &mut Engine, this: Ptr, node: Ptr) {
    let process = process_of(e, this.addr());
    if process == 0 || node.is_null() {
        return;
    }
    let first = e.vcall(node.addr(), 0xc, &args![]).u32();
    let mut property = 0u32;
    if first == 0 {
        return;
    }
    let mut chosen = e.call(0x004a_ae30, &args![node, 0x0101_f724u32]).u32();
    if chosen == 0 {
        let mut index = 0u32;
        loop {
            let count = child_count(e, first);
            if index >= count || chosen != 0 {
                break;
            }
            let child = typed_call!(
                dispatch::FAMILY,
                0x0043_b4a0,
                dispatch::scene::child(e, Ptr::new(first), index)
            )
            .addr();
            if child != 0 {
                let name_holder = typed_call!(
                    extra_data::FAMILY,
                    0x0041_3f40,
                    extra_data::records::plane_center(e, child)
                );
                let name = e.call(0x0043_b1b0, &args![name_holder]).u32();
                if name != 0
                    && typed_call!(
                        crt::FAMILY,
                        0x00ec_7ec0,
                        crt::string::strnicmp(e, name, 0x0108_4e60, 3)
                    ) != 0
                {
                    let grandchildren = e.vcall(child, 0xc, &args![]).u32();
                    if grandchildren != 0
                        && child_count(e, grandchildren) != 0
                        && e.call(0x004b_2960, &args![grandchildren]).u32() != 0
                    {
                        property = e.call(0x004b_5710, &args![grandchildren]).u32();
                        if property != 0 {
                            chosen = grandchildren;
                        }
                    }
                }
            }
            index += 1;
        }
        if chosen == 0 {
            chosen = first;
        }
    }
    if property == 0 {
        property = e.call(0x004b_5710, &args![chosen]).u32();
    }
    e.vcall(process, 0x4fc, &args![property]);
}

/// `NiNode::GetArrayCount` (`0043b480`).
fn child_count(e: &mut Engine, node: u32) -> u32 {
    u32::from(typed_call!(
        dispatch::FAMILY,
        0x0043_b480,
        dispatch::scene::child_count(e, Ptr::new(node))
    ))
}

// Typed from 008b0d30
/// The `MagicTarget` thunk (`this` the actor + 0xa4): the process's slot 0x5e4 as a float, or
/// 0.0 without a process.
pub fn magic_target_slot_5e4(e: &mut Engine, this: Ptr, argument: u32) -> f32 {
    let process = e.mem.u32(this.addr().wrapping_sub(0x3c));
    if process == 0 {
        return 0.0;
    }
    e.vcall(process, 0x5e4, &args![argument]).f32()
}

// Typed from 008b0d70
/// The `MagicTarget` thunk (`this` the actor + 0xa4): the process's slot 0x5ec as a float, or
/// 0.0 without a process.
pub fn magic_target_slot_5ec(e: &mut Engine, this: Ptr, argument: u32) -> f32 {
    let process = e.mem.u32(this.addr().wrapping_sub(0x3c));
    if process == 0 {
        return 0.0;
    }
    e.vcall(process, 0x5ec, &args![argument]).f32()
}

// Typed from 008b0db0
/// The `MagicTarget` thunk (`this` the actor + 0xa4): `ModifierList::GetModifier` (`00937730`)
/// of the actor's permanent modifiers (`this + 0x2c`), as a float.
pub fn magic_target_permanent_modifier(e: &mut Engine, this: Ptr, modifier: u8) -> f32 {
    e.call(
        0x0093_7730,
        &args![this.addr().wrapping_add(0x2c), modifier],
    )
    .f32()
}

// Typed from 008b0dd0
/// The gun skill value by `selector` (1 the gun's, 0 the HUD's, 2 the actor's, 3 VATS'), 0.0
/// without a process or its item (slot 0x148). A cache that is not below 0.0 (nor a NaN) is the
/// answer; selector 1's is otherwise reset to 0.0 and that is the answer. Else the value is
/// `00646910` of the item, the process's base value (slot 0x42c) and the mover's flags (with VATS
/// modes 2 and 3 as aiming, else the iron sights test and the walk), through entry point 0x22,
/// for VATS scaled by the setting `011ce034` and added to the base value again, and cached.
///
/// The iron sights test (`008bbc10`, at `0x8b0fbf`) is JIP LN NVSE's O19 seam
/// (`bCreatureSpreadFix`): with its switch on, a handler's answer's low byte is the test.
pub fn gun_skill(e: &mut Engine, this: Ptr, selector: i32) -> f32 {
    let actor = this.addr();
    let process = process_of(e, actor);
    if process == 0 || e.vcall(process, 0x148, &args![]).u32() == 0 {
        return 0.0;
    }
    let item = e.vcall(process, 0x148, &args![]).u32();
    let item_value = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
    let cache = match selector {
        1 => {
            let cached = e.mem.f32(actor.wrapping_add(GUN_SKILL_GUN));
            if cached >= 0.0 {
                return cached;
            }
            e.mem.set_f32(actor.wrapping_add(GUN_SKILL_GUN), 0.0);
            return 0.0;
        }
        2 => Some(GUN_SKILL_ACTOR),
        0 => Some(GUN_SKILL_HUD),
        3 => Some(GUN_SKILL_VATS),
        _ => None,
    };
    if let Some(cache) = cache {
        let cached = e.mem.f32(actor.wrapping_add(cache));
        if cached >= 0.0 {
            return cached;
        }
    }
    let base = e.vcall(process, 0x42c, &args![]).f32();
    let mut flag_100 = false;
    let mut running = false;
    if selector != 3 {
        let flags = typed_call!(FAMILY, 0x0088_46e0, actor_frame::mover_flags(e, this));
        flag_100 = flags & 0x100 != 0;
        running = flags & 0xf != 0
            && typed_call!(
                FAMILY,
                0x0088_4730,
                actor_core_packages::is_running(e, this)
            );
    }
    e.vcall(actor, 0x1e4, &args![]);
    let mode = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, VATS_STATE));
    let mut value = if mode == 2 || mode == 3 {
        e.call(
            0x0064_6910,
            &args![this, item_value, base, 1u32, 0u32, flag_100, running],
        )
        .f32()
    } else {
        let walking = typed_call!(
            game_update::FAMILY,
            0x0049_97b0,
            game_update::readers::is_walking(e, actor)
        );
        let mut iron_sights = None;
        if e.jip_patches() & CREATURE_SPREAD_FIX != 0 {
            iron_sights = e
                .site(0x008b_0fbf, &[actor])
                .map(|aiming| aiming & 0xff != 0);
        }
        let iron_sights = iron_sights.unwrap_or_else(|| {
            (typed_call!(FAMILY, 0x008b_bc10, actor_p6::iron_sights(e, this)) != 0)
        });
        e.call(
            0x0064_6910,
            &args![
                this,
                item_value,
                base,
                iron_sights,
                walking,
                flag_100,
                running
            ],
        )
        .f32()
    };
    e.with_stack(4, |e, slot| {
        e.mem.set_f32(slot.addr(), value);
        e.call(HANDLE_ENTRY_POINT, &args![0x22u32, this, item_value, slot]);
        value = e.mem.f32(slot.addr());
    });
    match selector {
        2 => e.mem.set_f32(actor.wrapping_add(GUN_SKILL_ACTOR), value),
        0 => e.mem.set_f32(actor.wrapping_add(GUN_SKILL_HUD), value),
        3 => {
            let setting = typed_call!(
                game_update::FAMILY,
                0x0040_3e20,
                game_update::readers::setting_float(e, 0x011c_e034)
            );
            let scale = e.mem.f32(setting);
            value = to_float(f64::from(value) * f64::from(scale));
            let process = fetch_process(e, actor);
            let base = e.vcall(process, 0x42c, &args![]).f64();
            value = to_float(base + f64::from(value));
            e.mem.set_f32(actor.wrapping_add(GUN_SKILL_VATS), value);
        }
        _ => {}
    }
    value
}

// Typed from 008b1070
/// The actor's dialogue package re-run on its process. The package is the process's current one
/// (slot 0x20c) or else its next one (slot 0x22c), a dialogue package when its type is 0x1c. For
/// one: the player's word +0x208 cleared when it names it, the talking actor's extra data
/// cleared on the actor and twice on the package's reference's holder, the reference re-queued on
/// the process lists, the speakers (`009ee040` the starter, `008d80e0` the target) pointed at each
/// other, their lip files cancelled and the package re-run or cleared. Without one the actor's own
/// process is reset (slots 0x674, 0x650, 0x624, 0x71c). Last, a process with an item (slot 0x148)
/// but none at slot 0x14c whose ammo regeneration (`00709430`) is not above 0.0 has the actor's
/// slot 0x3ec called with the item.
pub fn reapply_dialogue_package(e: &mut Engine, this: Ptr) {
    let actor = this.addr();
    let process = process_of(e, actor);
    if process == 0 {
        return;
    }
    let setting_holder = e.mem.u32(0x011d_e45c);
    if typed_call!(
        draw::FAMILY,
        0x0047_c850,
        draw::shapes::answers_false(e, setting_holder)
    ) {
        return;
    }
    let mut current = true;
    let mut target_ok = true;
    let list = e.call(EXTRA_DATA_LIST, &args![this]).u32();
    remove_talking_actor(e, list);
    e.vcall(process, 0x24c, &args![0u32]);
    let mut package = e.vcall(process, 0x20c, &args![]).u32();
    if package == 0 || package_type(e, package) != DIALOGUE_PACKAGE {
        current = false;
        package = e.vcall(process, 0x22c, &args![]).u32();
    }
    if package != 0 && package_type(e, package) == DIALOGUE_PACKAGE {
        let player = e.mem.u32(PLAYER);
        if package == e.mem.u32(player.wrapping_add(0x208)) {
            e.mem.set_u32(player.wrapping_add(0x208), 0);
        }
        let starter = e.call(0x009e_e040, &args![package]).u32();
        let target = e.call(0x008d_80e0, &args![package]).u32();
        let reference = typed_call!(
            magic::FAMILY,
            0x0040_36b0,
            magic::alchemy_item::cost_override(e, Ptr::new(package))
        ) as u32;
        if reference != 0 {
            for _ in 0..2 {
                let holder = e.call(0x005e_3fa0, &args![reference]).u32();
                let list = e.call(EXTRA_DATA_LIST, &args![holder]).u32();
                remove_talking_actor(e, list);
            }
            e.call(0x0096_d470, &args![PROCESS_LISTS, reference, 0u32]);
            typed_call!(
                FAMILY,
                0x0096_e870,
                process_lists::add_to_temp_change_list(e, Ptr::new(PROCESS_LISTS), reference)
            );
        }
        if starter != target && current {
            let other = if actor == starter { target } else { starter };
            let wait_type = e.mem.u32(package.wrapping_add(0x8c));
            if wait_type != 0
                && typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, wait_type)) == 0xef
            {
                if fetch_process(e, other) != 0
                    && process_call(e, other, 0x20c, &args![]).u32() == package
                {
                    process_call(e, actor, 0x214, &args![]);
                    return;
                }
            } else if target != 0
                && (fetch_process(e, target) == 0
                    || process_call(e, target, 0x20c, &args![]).u32() != package)
            {
                target_ok = false;
            }
        }
        if e.call(0x00ad_8ce0, &args![package.wrapping_add(0x80)])
            .bool()
        {
            e.call(0x009e_f530, &args![package]);
        }
        for speaker in [starter, target] {
            if speaker != 0 && e.vcall(speaker, 0x100, &args![]).bool() {
                e.call(0x0090_6050, &args![LIP_SYNC_MANAGER, speaker]);
                e.mem.set_u8(speaker.wrapping_add(0x80), 1);
            }
        }
        do_not_control_target(e, package);
        if starter != 0 && fetch_process(e, starter) != 0 {
            process_call(e, starter, 0x650, &args![1u32]);
            process_call(e, starter, 0x624, &args![target]);
            e.mem.set_f32(starter.wrapping_add(0x74), 1.0);
            process_call(e, starter, 0x374, &args![0u32]);
            process_call(e, starter, 0x2ec, &args![0u32]);
            if current {
                process_call(e, starter, 0x214, &args![]);
            } else {
                process_call(e, starter, 0x714, &args![starter]);
            }
            if !e.vcall(starter, 0x274, &args![1u32]).bool() {
                process_call(e, actor, 0x71c, &args![0u32]);
                if e.vcall(starter, 0x1e4, &args![]).u32() != 0 && is_idle_kind(e, starter) {
                    process_call(e, starter, 0x614, &args![0x800u32]);
                    process_call(e, starter, 0x71c, &args![0u32]);
                }
            }
        }
        if target_ok
            && target != 0
            && starter != target
            && target != player
            && fetch_process(e, target) != 0
        {
            if !do_not_control_target(e, package) {
                process_call(e, target, 0x650, &args![1u32]);
            }
            if !do_not_control_target(e, package) {
                process_call(e, target, 0x624, &args![starter]);
                e.mem.set_f32(target.wrapping_add(0x74), 1.0);
            }
            process_call(e, target, 0x374, &args![0u32]);
            process_call(e, target, 0x2ec, &args![0u32]);
            if current {
                let running = typed_call!(
                    ai_queries::FAMILY,
                    0x0093_44a0,
                    ai_queries::queries::current_package(e, target)
                );
                if running == package {
                    process_call(e, target, 0x214, &args![]);
                }
            } else {
                let target_package = process_call(e, target, 0x20c, &args![]).u32();
                if typed_call!(
                    FAMILY,
                    0x0093_36c0,
                    mobile_object::is_in_dialogue(e, Ptr::new(target))
                ) && !do_not_control_target(e, package)
                {
                    if target_package != 0 && package_type(e, target_package) == DIALOGUE_PACKAGE {
                        process_call(e, target, 0x214, &args![]);
                    } else {
                        process_call(e, target, 0x714, &args![target]);
                    }
                }
            }
            if !e.vcall(target, 0x274, &args![1u32]).bool()
                && e.vcall(target, 0x1e4, &args![]).u32() != 0
                && is_idle_kind(e, target)
            {
                process_call(e, target, 0x614, &args![0x800u32]);
                process_call(e, target, 0x71c, &args![0u32]);
            }
        }
    } else if fetch_process(e, actor) != 0 {
        let value = process_call(e, actor, 0x674, &args![4u32]).u32();
        process_call(e, actor, 0x650, &args![1u32]);
        process_call(e, actor, 0x624, &args![value]);
        e.mem.set_f32(actor.wrapping_add(0x74), 1.0);
        process_call(e, actor, 0x71c, &args![0u32]);
    }
    let process = process_of(e, actor);
    if process != 0
        && e.vcall(process, 0x14c, &args![]).u32() == 0
        && e.vcall(process, 0x148, &args![]).u32() != 0
    {
        let item = e.vcall(process, 0x148, &args![]).u32();
        let flag = e.call(0x004b_da70, &args![item, 6u32]).u8();
        let item = e.vcall(process, 0x148, &args![]).u32();
        let item_value = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
        let rate = e.call(0x0070_9430, &args![item_value, flag]).f64();
        if rate <= zero_double(e) {
            let item = e.vcall(process, 0x148, &args![]).u32();
            let second = e.call(0x004b_da70, &args![item, 2u32]).u8();
            let drawn = typed_call!(
                FAMILY,
                0x008a_16d0,
                actor_p3::actor_is_weapon_drawn(e, this.cast())
            );
            let item = e.vcall(process, 0x148, &args![]).u32();
            let item_value = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
            e.vcall(actor, 0x3ec, &args![item_value, drawn, second, 0u32]);
        }
    }
}

/// `TESPackage::GetDialogueDoNotControlTarget` (`006727b0`).
fn do_not_control_target(e: &mut Engine, package: u32) -> bool {
    typed_call!(
        forms::FAMILY,
        0x0067_27b0,
        forms::package::dialogue_do_not_control_target(e, package)
    ) != 0
}

/// Whether the actor's slot 0x214 answers 0, 9 or 4 (asked again for each).
fn is_idle_kind(e: &mut Engine, actor: u32) -> bool {
    e.vcall(actor, 0x214, &args![]).u32() == 0
        || e.vcall(actor, 0x214, &args![]).u32() == 9
        || e.vcall(actor, 0x214, &args![]).u32() == 4
}
