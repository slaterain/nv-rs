//! The actors' per-frame step after the draw (the P2 stage on main): the process lists' ragdoll
//! and process step (`009781d0`, the process family's) calls, for every high-process actor, the
//! actor's pending animation and equipment actions (`008ba600`, `Actor`), its process's slots
//! 0x104 (`HighProcess::CheckForExpiredDetectionEvent`), 0x500 (`MiddleHighProcess::
//! CalculateLightValue`) and 0x1d8 (`MiddleHighProcess::UpdateReparentWeapon`), the ragdoll
//! controller's flag (`00978400`) and, through the actor's slot 0x34c (`00887b90`, the AI family's
//! step of an actor that is not the player), the process's slot 0x464
//! (`HighProcess::Update3dModel`), the muzzle flash's update (`MuzzleFlash::Update` and
//! `Position3D`) and the fade (`HighProcess::FadeUpdate`); then the process lists' own muzzle
//! flashes (`00978890`) and an explosion's 3D update (`009b17a0`). With them: the process getters
//! and setters those ask (the post-animation actions' clear, the automatic fire flag and shot
//! delay, the worn armour flags, the 3D update flags, the light level and its timer, the fire node),
//! the target notice after a 3D update (`00936f50` with its distance and flag tests), the muzzle
//! flash's firing, `Actor::GetFireNode`, the fade state test and the explosion's cell test.
//!
//! **Native.** The process's slots are answered in place or as typed calls when they hold their
//! known bodies: the `HighProcess` vtable (`01087864`) holds these functions (and `004727d0`,
//! `008d81e0`, `00602150` of the AI family) at the slots the step calls; the other process classes
//! hold the stubs `00acbb70` (0), `0047c850` (false), `00483710` and `004534f0` (nothing), done
//! in place. The actor's slots are the AI family's typed calls when they hold `008b70d0` (+0x1e4),
//! `008844f0` (+0x22c), `0043fcd0` (+0x1d0) or `008ae4c0` (+0x1f4), and false in place for
//! `0047c850` (+0x21c). The one-load callees are done in place (the process at +0x68, a setting's
//! value at +4, the frame time at the timer's +0xc, the empty `00483710` and `004534f0`). Every
//! other target goes through the slot, and every other callee by address, as the exe calls it.
//!
//! **Threads and floats.** These run on main (`009781d0`) and, through the actor's slot 0x34c and
//! the process's slots, wherever the game calls those. The floats are moved (a load that quiets a
//! signalling NaN where the exe loads with `FLD`), compared, or one operation on two floats stored
//! as a float (the timers less a time, the fade's step, the muzzle flash's time over the time
//! divisor), which is the exe's result at either precision; the fade's step and its alpha go
//! through the x87 helpers for the x87's choice of a NaN (an alpha and a step can both be NaNs).
//! The light value's height (two subtractions) and its timer (a product and a sum) are the
//! exe's x87 steps at the running thread's precision (`engine_core::x87`), as are their
//! translations.

use super::{actor_frame, FAMILY};
use crate::native::to_float;
use crate::{animation, cell_refs, dispatch, extra_data, game_update, multibound};
use crate::{pathing, scene, scene_node, slot_target};
use engine_core::ptr::Ptr;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// The player.
const PLAYER: u32 = 0x011d_ea3c;
/// The frame timer (its float at +0xc: `0084d030`).
const FRAME_TIMER: u32 = 0x011f_6394;
/// The actor's process (+0x68) and queued attack (+0x110, 0xff for none).
const PROCESS: u32 = 0x68;
const QUEUED_ATTACK: u32 = 0x110;

/// The bodies the slots hold that are answered in place: 0 (`00acbb70`), false (`0047c850`), and
/// nothing at all (`00483710`, no words; `004534f0`, one word).
const ANSWERS_ZERO: u32 = 0x00ac_bb70;
const ANSWERS_FALSE: u32 = 0x0047_c850;
const NOTHING: u32 = 0x0048_3710;
const NOTHING_ONE_WORD: u32 = 0x0045_34f0;
/// `HighProcess`' bodies of the slots the step calls (`01087864`).
const POST_ANIMATION_ACTIONS: u32 = 0x0047_27d0;
const CLEAR_POST_ANIMATION_ACTIONS: u32 = 0x008d_96b0;
const CURRENT_WEAPON: u32 = 0x008d_81e0;
const AUTOMATIC_FIRE: u32 = 0x008d_8cf0;
const AUTOMATIC_SHOT_DELAY: u32 = 0x008d_83c0;
const SET_AUTOMATIC_FIRE: u32 = 0x008d_8d10;
const BACK_PACK_WORN: u32 = 0x008d_82d0;
const POWER_ARMOR_WORN: u32 = 0x008d_8290;
const UPDATE_FLAGS: u32 = 0x008d_87e0;
const CLEAR_UPDATE_FLAGS: u32 = 0x008d_87a0;
const LIGHT_LEVEL_TIMER: u32 = 0x008d_94f0;
const SET_LIGHT_LEVEL_TIMER: u32 = 0x008d_9510;
const SET_LIGHT_LEVEL: u32 = 0x008d_94d0;
const FIRE_NODE: u32 = 0x0050_2430;
const SET_FIRE_NODE: u32 = 0x008d_82f0;
const PROCESS_ANIMATION: u32 = 0x0060_2150;

/// The actor's process (its word at +0x68: `008d8520`, read afresh where the exe reads it).
fn process_of(e: &Engine, actor: u32) -> u32 {
    e.mem.u32(actor.wrapping_add(PROCESS))
}

/// A float field loaded with `FLD` (a signalling NaN quieted).
fn float_at(e: &Engine, at: u32) -> f32 {
    f32::from_bits(x87_quiet_bits(e.mem.u32(at)))
}

/// A game setting's float (`00403e20`: the setting's value at +4).
fn setting_float(e: &Engine, setting: u32) -> f32 {
    f32::from_bits(e.mem.u32(setting.wrapping_add(4)))
}

/// The frame time (`0084d030`: `FLD` of the timer's +0xc).
fn frame_time(e: &Engine) -> f32 {
    float_at(e, FRAME_TIMER + 0xc)
}

// ---- The process getters and setters ---------------------------------------------------------

// Typed from 008d96b0
/// `HighProcess::ClearPostAnimationActions` (Xbox PDB): the word at +0x424 cleared.
pub fn clear_post_animation_actions(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr().wrapping_add(0x424), 0);
}

// Typed from 008d8cf0
/// `HighProcess::GetAutomaticFireAtLeastOnce` (Xbox PDB): the byte at +0x2f4 (`AL`).
pub fn automatic_fire(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(0x2f4))
}

// Typed from 008d8d10
/// `HighProcess::SetAutomaticFireAtLeastOnce` (Xbox PDB): the byte at +0x2f4.
pub fn set_automatic_fire(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr().wrapping_add(0x2f4), value);
}

// Typed from 008d83c0
/// `MiddleHighProcess::GetAutomaticShotDelay` (Xbox PDB): the float at +0x1d4 (`FLD`).
pub fn automatic_shot_delay(e: &mut Engine, this: Ptr) -> f32 {
    e.mem.f32(this.addr().wrapping_add(0x1d4))
}

// Typed from 008d82d0
/// `MiddleHighProcess::HasBackPackWorn` (Xbox PDB): the byte at +0x12a (`AL`).
pub fn back_pack_worn(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(0x12a))
}

// Typed from 008d8290
/// `MiddleHighProcess::IsPowerBodyArmorWorn` (Xbox PDB): the byte at +0x128 (`AL`).
pub fn power_armor_worn(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(0x128))
}

// Typed from 008d87e0
/// `MiddleHighProcess::GetAll3DUpdateFlags` (Xbox PDB): `cUpdate3DModel`, the byte at +0x18c.
pub fn update_flags(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(0x18c))
}

// Typed from 008d87a0
/// `MiddleHighProcess::ClearAll3DUpdateFlags` (Xbox PDB): the byte at +0x18c cleared.
pub fn clear_update_flags(e: &mut Engine, this: Ptr) {
    e.mem.set_u8(this.addr().wrapping_add(0x18c), 0);
}

// Typed from 008d94f0
/// `HighProcess::GetLightLevelTimer` (Xbox PDB): the float at +0x3c8 (`FLD`).
pub fn light_level_timer(e: &mut Engine, this: Ptr) -> f32 {
    e.mem.f32(this.addr().wrapping_add(0x3c8))
}

// Typed from 008d9510
/// `HighProcess::SetLightLevelTimer` (Xbox PDB): the float at +0x3c8 (`FLD`/`FSTP`: a signalling
/// NaN quieted).
pub fn set_light_level_timer(e: &mut Engine, this: Ptr, value: f32) {
    let bits = x87_quiet_bits(value.to_bits());
    e.mem.set_u32(this.addr().wrapping_add(0x3c8), bits);
}

// Typed from 008d94d0
/// `HighProcess::SetActorLightLevel` (Xbox PDB): the float at +0x3c4 (`FLD`/`FSTP`: a signalling
/// NaN quieted).
pub fn set_light_level(e: &mut Engine, this: Ptr, value: f32) {
    let bits = x87_quiet_bits(value.to_bits());
    e.mem.set_u32(this.addr().wrapping_add(0x3c4), bits);
}

// Typed from 00502430
/// `MiddleHighProcess::GetFireNode` (Xbox PDB): `pFireNode`, the word at +0x130.
pub fn fire_node(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(0x130))
}

// Typed from 008d82f0
/// `MiddleHighProcess::SetFireNode` (Xbox PDB): the word at +0x130.
pub fn set_fire_node(e: &mut Engine, this: Ptr, value: u32) {
    e.mem.set_u32(this.addr().wrapping_add(0x130), value);
}

// Typed from 00923000
/// The address of the member at +0xd4 of `this` (`MiddleHighProcess::CalculateLightValue`'s
/// second scene node pair).
pub fn member_at_d4(_e: &mut Engine, this: u32) -> u32 {
    this.wrapping_add(0xd4)
}

// Typed from 00978400
/// The byte at +0x18 (the ragdoll controller's flag the ragdoll step tests).
pub fn byte_at_18(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(0x18))
}

// Typed from 008ff080
/// Whether `HighProcess`' fade state (+0x3e8) is 3 to 6 (compared as signed numbers).
pub fn fading_out(e: &mut Engine, this: Ptr) -> bool {
    let state = e.mem.i32(this.addr().wrapping_add(FADE_STATE));
    (3..=6).contains(&state)
}

// ---- The process's slots ---------------------------------------------------------------------
//
// Each answered in place when it holds its known body (a load or a store at the process), as the
// exe's body does it; any other target through the slot.

/// The process's post-animation actions (slot 0x618): the word at +0x424 for `004727d0`, 0 for
/// `00acbb70`.
fn pending_flags(e: &mut Engine, process: u32) -> u32 {
    match slot_target(e, process, 0x618) {
        POST_ANIMATION_ACTIONS => e.mem.u32(process.wrapping_add(0x424)),
        ANSWERS_ZERO => 0,
        _ => e.vcall(process, 0x618, &[]).u32(),
    }
}

/// The process's slot 0x61c: the word at +0x424 cleared for `008d96b0`, nothing for `00483710`.
fn clear_pending(e: &mut Engine, process: u32) {
    match slot_target(e, process, 0x61c) {
        CLEAR_POST_ANIMATION_ACTIONS => e.mem.set_u32(process.wrapping_add(0x424), 0),
        NOTHING => {}
        _ => {
            e.vcall(process, 0x61c, &[]);
        }
    }
}

/// The process's weapon in hand (slot 0x148): the word at +0x114 for `008d81e0`, 0 for `00acbb70`.
fn weapon_entry(e: &mut Engine, process: u32) -> u32 {
    match slot_target(e, process, 0x148) {
        CURRENT_WEAPON => e.mem.u32(process.wrapping_add(0x114)),
        ANSWERS_ZERO => 0,
        _ => e.vcall(process, 0x148, &[]).u32(),
    }
}

/// A byte test slot of the process: the byte at `at` when it holds `body`, false for `0047c850`.
fn byte_slot(e: &mut Engine, process: u32, slot: u32, body: u32, at: u32) -> bool {
    match slot_target(e, process, slot) {
        target if target == body => e.mem.u8(process.wrapping_add(at)) != 0,
        ANSWERS_FALSE => false,
        _ => e.vcall(process, slot, &[]).bool(),
    }
}

/// The process's automatic fire flag (slot 0x3f0, `008d8cf0`: the byte at +0x2f4).
fn automatic_fire_slot(e: &mut Engine, process: u32) -> bool {
    byte_slot(e, process, 0x3f0, AUTOMATIC_FIRE, 0x2f4)
}

/// The process's automatic shot delay (slot 0x444, `008d83c0`: the float at +0x1d4).
fn shot_delay(e: &mut Engine, process: u32) -> f32 {
    if slot_target(e, process, 0x444) == AUTOMATIC_SHOT_DELAY {
        e.mem.f32(process.wrapping_add(0x1d4))
    } else {
        e.vcall(process, 0x444, &[]).f32()
    }
}

/// The process's slot 0x3f4 with a byte: the byte at +0x2f4 for `008d8d10`, nothing for
/// `004534f0`.
fn set_fire_flag(e: &mut Engine, process: u32, value: u8) {
    match slot_target(e, process, 0x3f4) {
        SET_AUTOMATIC_FIRE => e.mem.set_u8(process.wrapping_add(0x2f4), value),
        NOTHING_ONE_WORD => {}
        _ => {
            e.vcall(process, 0x3f4, &args![u32::from(value)]);
        }
    }
}

// ---- The actor's pending actions -------------------------------------------------------------

/// `Actor::GetAnimGroup` (`00897910`, four words, the group in `AX`), `Animation::PlayGroup`
/// (`00494740`, four words), `Actor::StartAttack` (`00893a40`), `Animation::SpecialIdleWorking`
/// (`00498f80`), the handlers of the pending flags 0x1000, 0x400 and 0x8000 (`008b0ac0`,
/// `008a7a90`, `00894940`), `PlayerCharacter::GetAnimation` (`00950a60`, one word), the animation
/// object's step and kind (`0048f7f0`, `005f2420`) and the kind table (`011977e4`, 0x24 bytes an
/// entry), `ItemChange::HasModEffectActive` (`004bda70`), `TESObjectWEAP::GetFormClipRounds`
/// (`004fe160`), `InventoryChanges::GetInventoryChanges` (`004bf220`, cdecl),
/// `Actor::QueueEquipObject` (`0088c650`), `TESAnimGroup::AnimGroup` (`005f2370`, cdecl, `AX`),
/// `Animation::PickBestAnimation` (`00495740`), the weapon form's animation type (`0051e2a0`),
/// `TESAnimGroup::GetType` (`005f2440`, cdecl), `Actor::SetAnimAction` (`008a73e0`), an
/// animation's slot (`00491040`), `Actor::GetOutofFurnitureQuick` (`0088d640`),
/// `TESIdleForm::GetIdleAnimGroupSection` (`005ff160`), the idle's play (`00497f20`), the idle
/// pointer's constructor (`00633c90`) and `AnimIdle::Loaded` (`00496cd0`),
/// `Actor::GetCurrentWeapon` (`008a1710`) and the weapon's animation type (`0051f610`),
/// `Actor::SetHavokWeapon` (`008a5eb0`), `TESObjectWEAP::ExpelShellCasing` (`00524db0`),
/// `Actor::SetIronSights` (`008bb650`), the weapon form's test, preparation and state (`004c0c30`,
/// `00523150`, `00525620`) with the actor's state update (`008bc240`), the attack's hit
/// (`00899200`) and the form's action flag set (`005ac750`, overridable: by address).
const GET_ANIM_GROUP: u32 = 0x0089_7910;
const PLAY_GROUP: u32 = 0x0049_4740;
const START_ATTACK: u32 = 0x0089_3a40;
const HANDLE_FLAG_1000: u32 = 0x008b_0ac0;
const HANDLE_FLAG_400: u32 = 0x008a_7a90;
const HANDLE_FLAG_8000: u32 = 0x0089_4940;
const PLAYER_GET_ANIMATION: u32 = 0x0095_0a60;
const ANIMATION_STEP: u32 = 0x0048_f7f0;
const ANIMATION_KIND: u32 = 0x005f_2420;
const ANIMATION_KIND_TABLE: u32 = 0x0119_77e4;
const HAS_MOD_EFFECT_ACTIVE: u32 = 0x004b_da70;
const GET_FORM_CLIP_ROUNDS: u32 = 0x004f_e160;
const GET_INVENTORY_CHANGES: u32 = 0x004b_f220;
const QUEUE_EQUIP_OBJECT: u32 = 0x0088_c650;
const PACK_ANIM_GROUP: u32 = 0x005f_2370;
const PICK_BEST_ANIMATION: u32 = 0x0049_5740;
const WEAPON_ANIM_TYPE: u32 = 0x0051_e2a0;
const ANIM_GROUP_GET_TYPE: u32 = 0x005f_2440;
const SET_ANIM_ACTION: u32 = 0x008a_73e0;
const ANIMATION_SLOT: u32 = 0x0049_1040;
const GET_OUT_OF_FURNITURE_QUICK: u32 = 0x0088_d640;
const IDLE_ANIM_GROUP_SECTION: u32 = 0x005f_f160;
const IDLE_POINTER_CONSTRUCTOR: u32 = 0x0063_3c90;
const CURRENT_WEAPON_ANIM_TYPE: u32 = 0x0051_f610;
const SET_HAVOK_WEAPON: u32 = 0x008a_5eb0;
const EXPEL_SHELL_CASING: u32 = 0x0052_4db0;
const SET_IRON_SIGHTS: u32 = 0x008b_b650;
const WEAPON_FORM_TEST: u32 = 0x004c_0c30;
const WEAPON_FORM_PREPARE: u32 = 0x0052_3150;
const WEAPON_FORM_STATE: u32 = 0x0052_5620;
const APPLY_WEAPON_STATE: u32 = 0x008b_c240;
const ATTACK_HIT: u32 = 0x0089_9200;
const SET_ACTION_FLAG: u32 = 0x005a_c750;

/// The form of an inventory entry (`0044ddc0`: its word at +8).
fn entry_form(e: &Engine, entry: u32) -> u32 {
    e.mem.u32(entry.wrapping_add(8))
}

/// `Actor::GetAnimGroup` with its four words: the group number in `AX`.
fn anim_group(e: &mut Engine, actor: u32, words: [u32; 4]) -> u32 {
    let [kind, entry, flag, animation] = words;
    let group = e
        .call(GET_ANIM_GROUP, &args![actor, kind, entry, flag, animation])
        .u16();
    u32::from(group)
}

/// `Animation::PlayGroup(group, 1, first, second)`.
fn play_group(e: &mut Engine, animation: u32, group: u32, first: u32, second: u32) {
    e.call(PLAY_GROUP, &args![animation, group, 1u32, first, second]);
}

// Typed from 008ba3e0
/// The process's slot 0x6f4 (`MiddleHighProcess::HasBackPackWorn` for the high processes), false
/// without a process.
pub fn back_pack_test(e: &mut Engine, this: Ptr) -> u8 {
    match process_of(e, this.addr()) {
        0 => 0,
        process => u8::from(byte_slot(e, process, 0x6f4, BACK_PACK_WORN, 0x12a)),
    }
}

// Typed from 008ba410
/// The process's slot 0x6ec (`MiddleHighProcess::IsPowerBodyArmorWorn` for the high processes),
/// false without a process.
pub fn power_armor_test(e: &mut Engine, this: Ptr) -> u8 {
    match process_of(e, this.addr()) {
        0 => 0,
        process => u8::from(byte_slot(e, process, 0x6ec, POWER_ARMOR_WORN, 0x128)),
    }
}

// Typed from 008ba600
/// The actor's pending animation and equipment actions (`thiscall(actor)`): nothing without a
/// process. The actor's animation (slot 0x1e4) and the process's pending flags (slot 0x618) are
/// read and the flags cleared (slot 0x61c); nothing more without an animation. Then, in order:
/// 0x20 plays group 0xe0 and calls the process's slot 0x294; an actor in a state (slot 0x22c with 0)
/// stops there; 0x1000; the queued attack (+0x110, `StartAttack`; set back to 0xff with the
/// process's automatic fire flag cleared, slot 0x3f4, when that flag (slot 0x3f0) is clear or the
/// shot delay (slot 0x444) is 0.0); 0x800 (the process's slot 0xd8 while a special idle is not
/// working, else the flag cleared through slot 0x614); 0x400; 0x8000; 0x40000 ([`equip_or_reload`]);
/// 0x1 ([`weapon_form_setup`]); 0x2 ([`equip_weapon`]); 0x4 and 0x8 (the furniture: either drops
/// 0x10); 0x200; 0x80 (the queued idle played); 0x10; 0x2000 (the loaded idles); 0x40 and 0x100
/// (a group played); 0x4000 (`SetHavokWeapon`); 0x20000 (a shell casing); 0x10000 (the iron
/// sights from the process's slot 0x404). The process is read afresh before each of its slots.
pub fn pending_actions(e: &mut Engine, this: Ptr) {
    let actor = this.addr();
    if process_of(e, actor) == 0 {
        return;
    }
    let animation = actor_frame::animation_of(e, actor);
    let process = process_of(e, actor);
    let mut flags = pending_flags(e, process);
    let process = process_of(e, actor);
    clear_pending(e, process);
    if animation == 0 {
        return;
    }
    if flags & 0x20 != 0 {
        let group = anim_group(e, actor, [0xe0, 0, 0, 0]);
        play_group(e, animation, group, u32::MAX, u32::MAX);
        let process = process_of(e, actor);
        e.vcall(process, 0x294, &args![actor]);
    }
    if actor_frame::in_state(e, actor, false) {
        return;
    }
    if flags & 0x1000 != 0 {
        e.call(HANDLE_FLAG_1000, &args![actor]);
    }
    let process = process_of(e, actor);
    let equipped = weapon_entry(e, process);
    let equipped_form = if equipped != 0 {
        entry_form(e, equipped)
    } else {
        0
    };
    let queued = e.mem.u32(actor.wrapping_add(QUEUED_ATTACK));
    if queued != 0xff {
        e.call(START_ATTACK, &args![actor, queued]);
        let process = process_of(e, actor);
        // `FCOMP` with 0.0, `TEST AH, 0x44`, `JP`: only an equal delay (not a NaN) is over.
        let over = !automatic_fire_slot(e, process) || {
            let process = process_of(e, actor);
            shot_delay(e, process) == 0.0
        };
        if over {
            let process = process_of(e, actor);
            set_fire_flag(e, process, 0);
            e.mem.set_u32(actor.wrapping_add(QUEUED_ATTACK), 0xff);
        }
    }
    if flags & 0x800 != 0 {
        if process_of(e, actor) == 0
            || animation == 0
            || typed_call!(
                crate::animation::FAMILY,
                0x0049_8f80,
                animation::special::special_idle_working_ov3(e, Ptr::new(animation))
            )
        {
            let process = process_of(e, actor);
            e.vcall(process, 0x614, &args![0x800u32]);
        } else {
            let process = process_of(e, actor);
            e.vcall(process, 0xd8, &args![actor]);
        }
    }
    if flags & 0x400 != 0 {
        e.call(HANDLE_FLAG_400, &args![actor]);
    }
    if flags & 0x8000 != 0 {
        e.call(HANDLE_FLAG_8000, &args![actor]);
    }
    if flags & 0x40000 != 0 {
        equip_or_reload(e, actor, animation, equipped_form);
    }
    if flags & 0x1 != 0 {
        weapon_form_setup(e, actor);
    }
    if flags & 0x2 != 0 && equipped_form != 0 && equipped != 0 {
        equip_weapon(e, actor, animation, equipped, equipped_form);
    }
    if flags & 0x4 != 0 {
        let process = process_of(e, actor);
        if e.vcall(process, 0x4d0, &[]).u32() > 0xc8 {
            e.call(GET_OUT_OF_FURNITURE_QUICK, &args![actor]);
        } else {
            let process = process_of(e, actor);
            if !e.vcall(process, 0x2b0, &args![actor]).bool() {
                let process = process_of(e, actor);
                e.vcall(process, 0x708, &args![0u32]);
            }
        }
        flags &= !0x10;
    }
    if flags & 0x8 != 0 {
        let process = process_of(e, actor);
        if !e.vcall(process, 0x2b8, &args![actor]).bool() {
            let process = process_of(e, actor);
            e.vcall(process, 0x708, &args![0u32]);
        }
        flags &= !0x10;
    }
    if flags & 0x200 != 0 {
        e.call(GET_OUT_OF_FURNITURE_QUICK, &args![actor]);
    }
    if flags & 0x80 != 0 {
        let process = process_of(e, actor);
        let idle = e.vcall(process, 0x718, &[]).u32();
        if idle != 0 {
            let section = e.call(IDLE_ANIM_GROUP_SECTION, &args![idle]).u32();
            // 008bb1d5: the pushed 3 is the last word of `00497f20` (`RET 0x10`); `005ff160`
            // takes no stack word.
            typed_call!(
                crate::animation::FAMILY,
                0x0049_7f20,
                animation::special::idle_queue_for_process(
                    e,
                    Ptr::new(animation),
                    Ptr::new(idle),
                    Ptr::new(actor),
                    section as i32,
                    3u32,
                )
            );
        }
    }
    if flags & 0x10 != 0 {
        let process = process_of(e, actor);
        e.vcall(process, 0x70c, &args![actor]);
    }
    if flags & 0x2000 != 0 {
        loaded_idles(e, actor);
    }
    if flags & 0x40 != 0 {
        let process = process_of(e, actor);
        let drawn = e.vcall(process, 0x454, &[]).bool();
        let unarmed = u32::from(drawn && equipped == 0);
        let entry = if drawn { equipped } else { u32::MAX };
        let group = anim_group(e, actor, [0, entry, unarmed, animation]);
        play_group(e, animation, group, u32::MAX, u32::MAX);
    }
    if flags & 0x100 != 0
        && typed_call!(
            FAMILY,
            0x008a_1710,
            super::actor_update::current_weapon(e, Ptr::new(actor))
        ) != 0
    {
        let weapon = typed_call!(
            FAMILY,
            0x008a_1710,
            super::actor_update::current_weapon(e, Ptr::new(actor))
        );
        let kind = e.call(CURRENT_WEAPON_ANIM_TYPE, &args![weapon]).u32();
        let process = process_of(e, actor);
        let entry = weapon_entry(e, process);
        let group = anim_group(e, actor, [kind, entry, 0, animation]);
        play_group(e, animation, group, u32::MAX, u32::MAX);
    }
    if flags & 0x4000 != 0 {
        e.call(SET_HAVOK_WEAPON, &args![actor]);
    }
    if flags & 0x20000 != 0 {
        let process = process_of(e, actor);
        let form = match weapon_entry(e, process) {
            0 => 0,
            _ => {
                let process = process_of(e, actor);
                let entry = weapon_entry(e, process);
                entry_form(e, entry)
            }
        };
        if form != 0 {
            e.call(EXPEL_SHELL_CASING, &args![form, actor]);
        }
    }
    if flags & 0x10000 != 0 {
        let process = process_of(e, actor);
        let sights = e.vcall(process, 0x404, &[]).u8();
        e.call(
            SET_IRON_SIGHTS,
            &args![actor, u32::from(sights), 1u32, 0u32],
        );
    }
}

/// The 0x2000 block of [`pending_actions`]: while the process has a queued idle (slot 0x724), it is
/// held in a pointer local (`00633c90`), loaded into the idle of slot 0x728 when both are there
/// (`AnimIdle::Loaded`), taken off the queue (slot 0x720 with 0, 0) and the local released
/// (`0045cec0`).
fn loaded_idles(e: &mut Engine, actor: u32) {
    loop {
        let process = process_of(e, actor);
        if e.vcall(process, 0x724, &[]).u32() == 0 {
            break;
        }
        let process = process_of(e, actor);
        let queued = e.vcall(process, 0x724, &[]).u32();
        e.with_stack(4, |e, local| {
            e.call(IDLE_POINTER_CONSTRUCTOR, &args![local, queued]);
            let process = process_of(e, actor);
            let idle = e.vcall(process, 0x728, &[]).u32();
            let held = e.mem.u32(local.addr());
            if held != 0 && idle != 0 {
                typed_call!(
                    crate::animation::FAMILY,
                    0x0049_6cd0,
                    animation::idle::anim_idle_loaded(e, Ptr::new(held), Ptr::new(idle))
                );
            }
            let process = process_of(e, actor);
            e.vcall(process, 0x720, &args![0u32, 0u32]);
            typed_call!(
                dispatch::FAMILY,
                0x0045_cec0,
                dispatch::refs::release_held(e, local)
            );
        });
    }
}

/// The 0x40000 block of [`pending_actions`]: the equip or reload group for the weapon and the
/// ammunition in hand. The current animation is the actor's (slot 0x1e4; the player's
/// `GetAnimation(0)`); the process's weapon (slot 0x148), ammunition (slot 0x14c) and animation
/// object (slot 0x3e8, its kind's table entry read but not used); the actor's flag word picks the
/// slot kind and the group index; the clip's rounds (with the clip mod) and the count of the
/// ammunition in the inventory decide: the next ammunition entry is queued to be equipped when
/// there is one, a reload plays the weapon's own group, otherwise the best group for the packed
/// group is played (and, for an actor that is not the player, the weapon's own equip group too).
fn equip_or_reload(e: &mut Engine, actor: u32, animation: u32, equipped_form: u32) {
    let player = e.mem.u32(PLAYER);
    let mut current = actor_frame::animation_of(e, actor);
    if actor == player {
        current = e.call(PLAYER_GET_ANIMATION, &args![player, 0u32]).u32();
    }
    let process = process_of(e, actor);
    let weapon = weapon_entry(e, process);
    let process = process_of(e, actor);
    let ammo = e.vcall(process, 0x14c, &[]).u32();
    let process = process_of(e, actor);
    let object = e.vcall(process, 0x3e8, &[]).u32();
    let stepped = e.call(ANIMATION_STEP, &args![object]).u32();
    let kind = e.call(ANIMATION_KIND, &args![stepped]).u32();
    // The kind's entry is read (as the exe reads it) and not used.
    let _ = e
        .mem
        .u32(ANIMATION_KIND_TABLE.wrapping_add(kind.wrapping_mul(0x24)));
    let state = typed_call!(
        FAMILY,
        0x0088_46e0,
        actor_frame::mover_flags(e, Ptr::new(actor))
    ) & 0xffff;
    let slot_kind = if state & 0x800 != 0 {
        2
    } else if state & 0x2000 != 0 {
        3
    } else if state & 0x400 != 0 {
        1
    } else {
        0
    };
    let groups: [u32; 4] = if state & 0x200 != 0 {
        [7, 8, 9, 10]
    } else {
        [3, 4, 5, 6]
    };
    let group_index = [1u32, 2, 4, 8]
        .into_iter()
        .zip(groups)
        .find(|&(bit, _)| state & bit != 0)
        .map_or(0xff, |(_, group)| group);
    let mut clip = 0i32;
    if weapon != 0 && equipped_form != 0 {
        let modded = e.call(HAS_MOD_EFFECT_ACTIVE, &args![weapon, 2u32]).u8();
        clip = e
            .call(
                GET_FORM_CLIP_ROUNDS,
                &args![equipped_form, u32::from(modded)],
            )
            .i32();
    }
    let inventory = e.call(GET_INVENTORY_CHANGES, &args![actor]).u32();
    let mut count = 0i32;
    if inventory != 0 && ammo != 0 {
        let form = entry_form(e, ammo);
        count = typed_call!(
            dispatch::FAMILY,
            0x004c_8f30,
            dispatch::refs::item_count(e, Ptr::new(inventory), form)
        );
    }
    let mut index = 0i32;
    if ammo != 0 {
        let next = e.mem.u32(ammo.wrapping_add(4));
        index = i32::from_le_bytes(next.to_le_bytes()).wrapping_add(1);
    }
    if ammo != 0 && index <= count {
        let form = entry_form(e, ammo);
        e.call(
            QUEUE_EQUIP_OBJECT,
            &args![
                actor,
                form,
                u32::from_le_bytes(index.to_le_bytes()),
                0u32,
                1u32,
                0u32,
                0u32
            ],
        );
    }
    if index < clip && count != index && count != 0 {
        // A reload: the group of the weapon's own animation type.
        let form = entry_form(e, weapon);
        let kind = e.call(WEAPON_ANIM_TYPE, &args![form, 0u32]).u32();
        let group = anim_group(e, actor, [kind, weapon, 0, current]);
        let slot = e.call(ANIMATION_SLOT, &args![current, 4u32]).u32();
        e.call(SET_ANIM_ACTION, &args![actor, 0x11u32, slot]);
        play_group(e, current, group, 1, 4);
        if actor == player {
            e.vcall(player, 0x4b0, &args![group, 1u32]);
        }
        return;
    }
    let pack = u32::from(
        typed_call!(FAMILY, 0x008b_a3e0, back_pack_test(e, Ptr::new(actor))) != 0
            || typed_call!(FAMILY, 0x008b_a410, power_armor_test(e, Ptr::new(actor))) != 0,
    );
    let packed = e
        .call(PACK_ANIM_GROUP, &args![slot_kind, 0u32, group_index, pack])
        .u16();
    let picked = e
        .call(
            PICK_BEST_ANIMATION,
            &args![current, u32::from(packed), 0u32],
        )
        .u16();
    if picked == 0xff || current == 0 {
        return;
    }
    let picked = u32::from(picked);
    play_group(e, current, picked, 1, 4);
    if actor != player {
        let kind = e.call(WEAPON_ANIM_TYPE, &args![equipped_form, 0u32]).u32();
        let group = anim_group(e, actor, [kind, 0, 0, 0]);
        let group_type = e.call(ANIM_GROUP_GET_TYPE, &args![group]).u32();
        if group_type == kind && animation != 0 {
            play_group(e, animation, group, u32::MAX, u32::MAX);
            e.vcall(actor, 0x4b0, &args![group, 1u32]);
            let slot = e.call(ANIMATION_SLOT, &args![animation, 4u32]).u32();
            e.call(SET_ANIM_ACTION, &args![actor, 9u32, slot]);
        }
    }
    if actor == player {
        e.vcall(player, 0x4b0, &args![picked, 0u32]);
        e.call(SET_ANIM_ACTION, &args![player, u32::MAX, 0u32]);
    }
}

/// The 0x1 block of [`pending_actions`]: the form of the weapon in hand set up. A form that
/// passes `004c0c30` is prepared and gives the actor its state (with the mods 0xb and 0x10 of the
/// weapon in hand); otherwise `00899200(0, 1)` for the player, an actor in combat (`00493bb0`) or
/// one whose process's object (slot 0x27c) is a package of type 8 or 0x10, else `00899200(0, 0)`.
/// A form with an object at +0x68's +4 then sets the action flag 0x400000 of the weapon's form from
/// the held object's first word.
fn weapon_form_setup(e: &mut Engine, actor: u32) {
    let process = process_of(e, actor);
    let form = match weapon_entry(e, process) {
        0 => 0,
        _ => {
            let process = process_of(e, actor);
            let entry = weapon_entry(e, process);
            entry_form(e, entry)
        }
    };
    if form == 0 {
        return;
    }
    if e.call(WEAPON_FORM_TEST, &args![form]).bool() {
        e.call(WEAPON_FORM_PREPARE, &args![form, actor]);
        let process = process_of(e, actor);
        let entry = weapon_entry(e, process);
        let (first, second) = if entry != 0 {
            let first = e.call(HAS_MOD_EFFECT_ACTIVE, &args![entry, 0xbu32]).u8();
            let second = e.call(HAS_MOD_EFFECT_ACTIVE, &args![entry, 0x10u32]).u8();
            (first, second)
        } else {
            (0, 0)
        };
        let state = e
            .call(
                WEAPON_FORM_STATE,
                &args![form, u32::from(first), u32::from(second)],
            )
            .u32();
        e.call(APPLY_WEAPON_STATE, &args![actor, state]);
    } else {
        let player = e.mem.u32(PLAYER);
        // `00493bb0`: the actor's combat byte at +0x104.
        let in_combat = actor == player || e.mem.u8(actor.wrapping_add(0x104)) != 0;
        let flag = if in_combat {
            1
        } else {
            let process = process_of(e, actor);
            let object = e.vcall(process, 0x27c, &[]).u32();
            u32::from(object != 0 && matches!(package_type(e, object), 8 | 0x10))
        };
        e.call(ATTACK_HIT, &args![actor, 0u32, flag]);
    }
    let attached = e.mem.u32(form.wrapping_add(0x6c));
    if attached == 0 {
        return;
    }
    // The weapon in hand is asked for four times (slot 0x148, 008baf32 to 008bafaf): for the test,
    // the held object's test, the held object and the target form.
    let process = process_of(e, actor);
    if weapon_entry(e, process) == 0 {
        return;
    }
    let process = process_of(e, actor);
    let entry = weapon_entry(e, process);
    if e.mem.u32(entry) == 0 {
        return;
    }
    let process = process_of(e, actor);
    let entry = weapon_entry(e, process);
    let value = e.mem.u32(e.mem.u32(entry));
    let process = process_of(e, actor);
    let entry = weapon_entry(e, process);
    let target = entry_form(e, entry);
    // `005ac750` (the form's action flag set) is in overridable.tsv: by address.
    e.call(SET_ACTION_FLAG, &args![target, value, 0x0040_0000u32]);
}

/// A package's type (`0041ca90`: its signed byte at +0x20).
fn package_type(e: &Engine, package: u32) -> i32 {
    i32::from(e.mem.i8(package.wrapping_add(0x20)))
}

/// The 0x2 block of [`pending_actions`]: the weapon in hand equipped (the actor's slot 0x3ec with
/// its form, 2 and the mod 2) when each of the animation's slots 0, 1 and 4 is empty or in generic
/// location 1; otherwise the pending flag 0x2 is cleared (the process's slot 0x614).
fn equip_weapon(e: &mut Engine, actor: u32, animation: u32, equipped: u32, form: u32) {
    let mut generic = true;
    for slot in [0u32, 1, 4] {
        if e.call(ANIMATION_SLOT, &args![animation, slot]).u32() != 0 {
            let entry = e.call(ANIMATION_SLOT, &args![animation, slot]).u32();
            // `LowProcess::GetGenericLocation` (`008041a0`): the entry's word at +0x44.
            let location = e.mem.u32(entry.wrapping_add(0x44));
            if location != 1 {
                generic = false;
                break;
            }
        }
    }
    if generic {
        let modded = e.call(HAS_MOD_EFFECT_ACTIVE, &args![equipped, 2u32]).u8();
        e.vcall(actor, 0x3ec, &args![form, 2u32, u32::from(modded), 0u32]);
    } else {
        let process = process_of(e, actor);
        e.vcall(process, 0x614, &args![2u32]);
    }
}

// ---- The 3D model update and the target notice ----------------------------------------------

/// The 3D update's callees by address: the animation's data and its owner's palette
/// (`00496940`, `00537bd0`), the palette's removal of an object (`00a6e8e0`), the base form's
/// `ClearHead` (`005dd560`), the actor's face (`005d9f90`), the head's two words and its rebuild
/// (`00607370`, `00607420`), `TESRace::KillEGTData` (`00613fd0`), the 3D's reload (`005710c0`, with
/// the byte `011c5cb4` set around it), the face data (`008adcb0`), the save form's update
/// (`006056f0`), the refraction test pair (`005b9b00`, `008c51c0`), `Actor::UpdateAlpha`
/// (`008c4640`), the player's first person test (`004eaf60`), `InitLightingPropertyPtr`
/// (`008b0bd0`) and the pair `00598040`/`00567490`.
const OWNER_PALETTE: u32 = 0x0053_7bd0;
const PALETTE_REMOVE: u32 = 0x00a6_e8e0;
const CLEAR_HEAD: u32 = 0x005d_d560;
const ACTOR_FACE: u32 = 0x005d_9f90;
const HEAD_WORDS: u32 = 0x0060_7370;
const INIT_HEAD: u32 = 0x0060_7420;
const KILL_EGT_DATA: u32 = 0x0061_3fd0;
const RELOAD_3D: u32 = 0x0057_10c0;
const RELOAD_GUARD: u32 = 0x011c_5cb4;
const FACE_DATA: u32 = 0x008a_dcb0;
const SAVE_FORM_UPDATE: u32 = 0x0060_56f0;
const REFRACTION_ON: u32 = 0x005b_9b00;
const REFRACTIVE: u32 = 0x008c_51c0;
const UPDATE_ALPHA: u32 = 0x008c_4640;
const FIRST_PERSON: u32 = 0x004e_af60;
const INIT_LIGHTING: u32 = 0x008b_0bd0;
const SCALE_VALUE: u32 = 0x0059_8040;
const SET_SCALE_VALUE: u32 = 0x0056_7490;

/// The process's 3D update flags (slot 0x478): the byte at +0x18c for `008d87e0`, false for
/// `0047c850`.
fn update_flags_slot(e: &mut Engine, process: u32) -> u8 {
    match slot_target(e, process, 0x478) {
        UPDATE_FLAGS => e.mem.u8(process.wrapping_add(0x18c)),
        ANSWERS_FALSE => 0,
        _ => e.vcall(process, 0x478, &[]).u8(),
    }
}

/// The process's slot 0x470: the byte at +0x18c cleared for `008d87a0`, nothing for `00483710`.
fn clear_update_flags_slot(e: &mut Engine, process: u32) {
    match slot_target(e, process, 0x470) {
        CLEAR_UPDATE_FLAGS => e.mem.set_u8(process.wrapping_add(0x18c), 0),
        NOTHING => {}
        _ => {
            e.vcall(process, 0x470, &[]);
        }
    }
}

/// The parent of a scene graph object (`009611e0`: its word at +0x18).
fn parent_of(e: &Engine, object: u32) -> u32 {
    e.mem.u32(object.wrapping_add(0x18))
}

/// The shadow scene node (`00450b80(0)`), the multibound family's typed call.
fn shadow_scene_node(e: &mut Engine) -> u32 {
    typed_call!(
        multibound::FAMILY,
        0x0045_0b80,
        multibound::getters::shadow_scene_node(e, 0)
    )
}

// Typed from 008f69e0
/// `HighProcess::Update3dModel` (Xbox PDB; `thiscall(process, actor)`, the process's slot 0x464):
/// with the process's 3D update flags (slot 0x478), the actor's slot 0x21c false and its 3D (slot
/// 0x1d0): flags 4 or 8 rebuild the head ([`rebuild_head`]); flag 1 reloads the 3D
/// ([`reload_3d`]). Flag 0x10 hands `00598040`'s float to `00567490`. Then the flags are cleared
/// (slot 0x470) and an actor that is not the player gets [`notice_target`] with 0.
pub fn update_3d_model(e: &mut Engine, this: Ptr, actor: Ptr) {
    let process = this.addr();
    let actor = actor.addr();
    let flags = update_flags_slot(e, process);
    let player = e.mem.u32(PLAYER);
    let skip = actor_frame::slot_21c(e, actor);
    let node = if skip || flags == 0 {
        0
    } else {
        actor_frame::reference_3d(e, actor)
    };
    if node != 0 {
        if flags & 0xc != 0 {
            rebuild_head(e, process, actor, flags, node);
        }
        if flags & 1 != 0 {
            reload_3d(e, process, actor, flags, player);
        }
    }
    if flags & 0x10 != 0 {
        let value = e.call(SCALE_VALUE, &args![actor]).f32();
        e.call(SET_SCALE_VALUE, &args![actor, value]);
    }
    clear_update_flags_slot(e, process);
    if actor != player {
        typed_call!(FAMILY, 0x0093_6f50, notice_target(e, actor, 0));
    }
}

/// Flags 4 and 8 of [`update_3d_model`]: when the 3D's slot 0x0c answers, the head (the actor's
/// slot 0x1b0 with 0) and the torso (slot 0x1ac with 0) are taken out of the animation's palette
/// (the process's animation, slot 0x1b8, through `00496940`/`00537bd0`) and released through their
/// parent's slot 0xe8, the process's face nodes cleared first (slot 0x79c; slots 0x794 and 0x7a4).
/// Then the base form's `ClearHead` (flag 4 only), the process's face animation data cleared (slot
/// 0x58), the head rebuilt from the face and the two words `00607370` gives, and a form of type 7
/// (its word +0xc) kills its race's EGT data.
fn rebuild_head(e: &mut Engine, process: u32, actor: u32, flags: u8, node: u32) {
    if e.vcall(node, 0x0c, &[]).u32() != 0 {
        // `00602150`: the process's animation at +0x1c0, in place.
        let animation = if slot_target(e, process, 0x1b8) == PROCESS_ANIMATION {
            e.mem.u32(process.wrapping_add(0x1c0))
        } else {
            e.vcall(process, 0x1b8, &[]).u32()
        };
        let mut palette = 0;
        if animation != 0
            && typed_call!(
                crate::animation::FAMILY,
                0x0049_6940,
                animation::helpers::manager_of(e, Ptr::new(animation))
            ) != 0
        {
            let owner = typed_call!(
                crate::animation::FAMILY,
                0x0049_6940,
                animation::helpers::manager_of(e, Ptr::new(animation))
            );
            palette = e.call(OWNER_PALETTE, &args![owner]).u32();
        }
        let head = e.vcall(actor, 0x1b0, &args![0u32]).u32();
        if head != 0 && parent_of(e, head) != 0 {
            e.vcall(process, 0x79c, &args![0u32]);
            e.call(PALETTE_REMOVE, &args![head, palette]);
            let parent = parent_of(e, head);
            e.vcall(parent, 0xe8, &args![head]);
        }
        let torso = e.vcall(actor, 0x1ac, &args![0u32]).u32();
        if torso != 0 && parent_of(e, torso) != 0 {
            e.vcall(process, 0x794, &args![0u32]);
            e.vcall(process, 0x7a4, &args![0u32]);
            e.call(PALETTE_REMOVE, &args![torso, palette]);
            let parent = parent_of(e, torso);
            e.vcall(parent, 0xe8, &args![torso]);
        }
    }
    let base = typed_call!(
        extra_data::FAMILY,
        0x0041_81e0,
        extra_data::access::save_form(e, actor)
    );
    if flags & 4 != 0 {
        e.call(CLEAR_HEAD, &args![base]);
    }
    e.vcall(process, 0x58, &[]);
    let face = e.call(ACTOR_FACE, &args![actor]).u32();
    let (first, second) = e.with_stack(8, |e, out| {
        let at = out.addr();
        e.mem.set_u32(at, 0);
        e.mem.set_u32(at.wrapping_add(4), 0);
        e.call(HEAD_WORDS, &args![base, at, at.wrapping_add(4)]);
        (e.mem.u32(at), e.mem.u32(at.wrapping_add(4)))
    });
    e.call(INIT_HEAD, &args![base, actor, face, first, second]);
    // `0084e3a0`: the form's word at +0xc; the race's (+0x10c) word at +4.
    if e.mem.u32(base.wrapping_add(0xc)) == 7 {
        let race = e.mem.u32(base.wrapping_add(0x110));
        e.call(KILL_EGT_DATA, &args![race]);
    }
}

/// Flag 1 of [`update_3d_model`]: the actor's slot 0x210 with 0; its 3D taken off the shadow scene
/// node, reloaded (`005710c0`, the byte `011c5cb4` set around it with flag 2 when it was clear) and
/// put back. A creature (slot 0x218) has its save form (+0x20) updated after the face data's slot
/// 0xd8 (the actor's slot 0x22c with 0, and 1). The process refreshes its magic shaders (slot 0x580
/// with 1, 1, 0); the actor's alpha is updated, or a refractive one (`005b9b00` and `008c51c0`) gets
/// its refraction power from its extra data (slot 0x384 with 1). Unless the actor is the player with
/// the inventory menu shown (`00704ad0`), its lighting property pointer is set up from its 3D (the
/// player's first child outside first person) and an actor that is not the player sets its form id
/// on its scene graph.
fn reload_3d(e: &mut Engine, process: u32, actor: u32, flags: u8, player: u32) {
    e.vcall(actor, 0x210, &args![0u32]);
    let current = actor_frame::reference_3d(e, actor);
    let scene = shadow_scene_node(e);
    typed_call!(
        scene_node::FAMILY,
        0x00b5_b1c0,
        scene_node::lists::remove_object(e, Ptr::new(scene), current)
    );
    let guard = flags & 2 != 0 && e.mem.u8(RELOAD_GUARD) == 0;
    if guard {
        e.mem.set_u8(RELOAD_GUARD, 1);
    }
    e.call(RELOAD_3D, &args![actor]);
    if guard {
        e.mem.set_u8(RELOAD_GUARD, 0);
    }
    let current = actor_frame::reference_3d(e, actor);
    let scene = shadow_scene_node(e);
    typed_call!(
        cell_refs::FAMILY,
        0x00b5_eeb0,
        cell_refs::lighting::add_object(e, scene, current)
    );
    // `007af430`: the reference's base form at +0x20.
    let save_form = if e.vcall(actor, 0x218, &[]).bool() {
        e.mem.u32(actor.wrapping_add(0x20))
    } else {
        0
    };
    let face_data = e.call(FACE_DATA, &args![actor]).u32();
    if face_data != 0 {
        // 008f6d02: slot 0x22c takes one word (0); the pushed 1 is the second word of the call
        // through +0xd8.
        let state = actor_frame::in_state(e, actor, false);
        e.vcall(face_data, 0xd8, &args![u32::from(state), 1u32]);
    }
    if save_form != 0 {
        e.call(SAVE_FORM_UPDATE, &args![save_form, actor]);
    }
    e.vcall(process, 0x580, &args![1u32, 1u32, 0u32]);
    if e.call(REFRACTION_ON, &[]).bool() && e.call(REFRACTIVE, &args![actor]).bool() {
        // `005d43c0`: the extra data list at +0x44; the power loaded with `FLD` and pushed.
        let extra = typed_call!(
            extra_data::FAMILY,
            0x0042_2820,
            extra_data::followers::refraction_property_extra(e, actor.wrapping_add(0x44))
        );
        let power = x87_quiet_bits(e.mem.u32(extra.wrapping_add(0xc)));
        e.vcall(actor, 0x384, &args![1u32, power]);
    } else {
        e.call(UPDATE_ALPHA, &args![actor]);
    }
    if actor == player
        && typed_call!(
            crate::interface::FAMILY,
            0x0070_4ad0,
            crate::interface::interface_cpp::interface_get_inventory_menu_visible(e)
        ) != 0
    {
        return;
    }
    let mut lit = actor_frame::reference_3d(e, actor);
    if actor == player && !e.call(FIRST_PERSON, &args![player]).bool() {
        lit = typed_call!(
            multibound::FAMILY,
            0x0045_bc00,
            multibound::getters::node_child(e, Ptr::new(lit), 0)
        );
    }
    e.call(INIT_LIGHTING, &args![actor, lit]);
    if actor != player {
        // `0084e3a0`: the form id, the word at +0xc.
        let id = e.mem.u32(actor.wrapping_add(0xc));
        let current = actor_frame::reference_3d(e, actor);
        typed_call!(
            cell_refs::FAMILY,
            0x004b_6dc0,
            cell_refs::scenegraph::set_reference_id_on_scenegraph(e, current, id)
        );
    }
}

/// The global whose position the target notice measures from (the player), the limit setting
/// (`011cd2f4`, its float at +4) and the distance to a point (`00572380`, a float).
const NOTICE_LIMIT: u32 = 0x011c_d2f4;
const DISTANCE_TO: u32 = 0x0057_2380;

// Typed from 00936ef0
/// Whether `this` is within the notice limit of the player (`thiscall(reference)`): its distance
/// (`00572380`) to the player's position (slot 0x1f4) at most the setting at `011cd2f4` (`FCOMPP`,
/// `TEST AH, 1`: false for a NaN on either side).
pub fn within_notice_limit(e: &mut Engine, this: u32) -> bool {
    let player = e.mem.u32(PLAYER);
    let position = actor_frame::position_of(e, player);
    let distance = e.call(DISTANCE_TO, &args![this, position]).f32();
    let limit = setting_float(e, NOTICE_LIMIT);
    f64::from(distance) <= f64::from(limit)
}

// Typed from 00936fb0
/// Whether the object's flag word (+0x30) has bit 0x1000000 (`00456630`).
pub fn notice_flag(e: &mut Engine, this: u32) -> bool {
    e.mem.u32(this.wrapping_add(0x30)) & 0x0100_0000 != 0
}

// Typed from 00936f50
/// The target notice (`thiscall(reference, force)`, `RET 4`): the reference's 3D (slot 0x1d0),
/// when it is there and either its flag ([`notice_flag`]) is clear or `force` is set, and the
/// reference is within the limit ([`within_notice_limit`]), goes to `004534f0` on the singleton at
/// `011c3b3c`: a body that does nothing, so only the tests are made (in the exe's order).
pub fn notice_target(e: &mut Engine, this: u32, force: u8) {
    let object = actor_frame::reference_3d(e, this);
    let _ = object != 0
        && (!typed_call!(FAMILY, 0x0093_6fb0, notice_flag(e, object)) || force != 0)
        && typed_call!(FAMILY, 0x0093_6ef0, within_notice_limit(e, this));
}

// ---- The expired detection event ------------------------------------------------------------

/// `pActorsGeneratedDetectionEvent` (+0x3dc), its time stamp's age (`00435e00` on its +0x10, a
/// float), the setting for its life (`011ce558`) and `operator delete` (`00401030`).
const DETECTION_EVENT: u32 = 0x3dc;
const STAMP_AGE: u32 = 0x0043_5e00;
const DETECTION_EVENT_LIFE: u32 = 0x011c_e558;
const OPERATOR_DELETE: u32 = 0x0040_1030;

// Typed from 00903f90
/// `HighProcess::CheckForExpiredDetectionEvent` (Xbox PDB; the process's slot 0x104): the
/// generated detection event is freed once its stamp's age is above the setting at `011ce558`
/// (`TEST AH, 5`: not for a NaN).
pub fn check_expired_detection_event(e: &mut Engine, this: Ptr) {
    let at = this.addr().wrapping_add(DETECTION_EVENT);
    let event = e.mem.u32(at);
    if event == 0 {
        return;
    }
    let age = e.call(STAMP_AGE, &args![event.wrapping_add(0x10)]).f32();
    let life = setting_float(e, DETECTION_EVENT_LIFE);
    if life < age {
        let event = e.mem.u32(at);
        e.call(OPERATOR_DELETE, &args![event]);
        e.mem.set_u32(at, 0);
    }
}

// ---- The light value -------------------------------------------------------------------------

/// The light value's doubles (0.0 `01012060`, 1.0 `01012070`, 2.0 `01011590`, 100.0 `01017a40`,
/// 0.01 `01031148`, 3.0 `01021928`) and the float 100.0 (`01016410`); the pointer local's
/// constructor (`00633c90`), the property's first and next light (`00b70490`, `00e93000`, which
/// takes the iterator alone), the actor's light data (`005725f0`: its extra data 0x29's word at
/// +0xc) and the player's animation (`00950bb0`), the scene's node (`009b0900`), the node's pair
/// and its point (`004e6540`, `006377e0`) and `InitLightingPropertyPtr` (`008b0bd0`).
const ZERO: u32 = 0x0101_2060;
const ONE: u32 = 0x0101_2070;
const TWO: u32 = 0x0101_1590;
const HUNDRED: u32 = 0x0101_7a40;
const HUNDRED_FLOAT: u32 = 0x0101_6410;
const HUNDREDTH: u32 = 0x0103_1148;
const THREE: u32 = 0x0102_1928;
const POINTER_LOCAL: u32 = 0x0063_3c90;
const FIRST_LIGHT: u32 = 0x00b7_0490;
const NEXT_LIGHT: u32 = 0x00e9_3000;
const EXTRA_LIGHT_DATA: u32 = 0x0057_25f0;
const SCENE_NODE_OF: u32 = 0x009b_0900;
const NODE_PAIR: u32 = 0x004e_6540;
const PAIR_POINT: u32 = 0x0063_77e0;

/// A double constant of the exe.
fn double_at(e: &Engine, at: u32) -> f64 {
    f64::from_bits(e.mem.u64(at))
}

/// The process's light level timer (slot 0x50c): the float at +0x3c8 for `008d94f0`, as `ST0`.
fn light_timer_slot(e: &mut Engine, process: u32) -> f64 {
    if slot_target(e, process, 0x50c) == LIGHT_LEVEL_TIMER {
        f64::from(e.mem.f32(process.wrapping_add(0x3c8)))
    } else {
        e.vcall(process, 0x50c, &[]).f64()
    }
}

/// The process's slot 0x510 with a float: the float at +0x3c8 for `008d9510`, nothing for
/// `004534f0`.
fn set_light_timer_slot(e: &mut Engine, process: u32, bits: u32) {
    match slot_target(e, process, 0x510) {
        SET_LIGHT_LEVEL_TIMER => {
            e.mem
                .set_u32(process.wrapping_add(0x3c8), x87_quiet_bits(bits));
        }
        NOTHING_ONE_WORD => {}
        _ => {
            e.vcall(process, 0x510, &args![bits]);
        }
    }
}

/// The process's slot 0x738 with a float: the float at +0x3c4 for `008d94d0`, nothing for
/// `004534f0`.
fn set_light_level_slot(e: &mut Engine, process: u32, bits: u32) {
    match slot_target(e, process, 0x738) {
        SET_LIGHT_LEVEL => {
            e.mem
                .set_u32(process.wrapping_add(0x3c4), x87_quiet_bits(bits));
        }
        NOTHING_ONE_WORD => {}
        _ => {
            e.vcall(process, 0x738, &args![bits]);
        }
    }
}

// Typed from 00922b80
/// `MiddleHighProcess::CalculateLightValue` (Xbox PDB; `thiscall(process, actor, extra)`, the
/// process's slot 0x500): while the light level timer (slot 0x50c) is above 0.0 (or a NaN) it only
/// runs down by the frame time (slot 0x510). Otherwise, with the shader property at +0x220, the
/// light at the actor ([`light_sum`]) times 100.0, kept within 0.0 and 100.0 (a NaN stays), is the
/// light level (slot 0x738), and the timer is the level times 0.01 plus 3.0 (two x87 steps at the
/// running thread's precision, stored as a float).
#[allow(clippy::neg_cmp_op_on_partial_ord)] // The exe's flag tests: a NaN takes the side its jump gives it.
pub fn calculate_light_value(e: &mut Engine, this: Ptr, actor: u32, extra: u8) {
    let process = this.addr();
    let timer = light_timer_slot(e, process);
    // `FCOMP` with 0.0, `TEST AH, 0x41`: above or unordered only runs the timer down.
    if !(timer <= double_at(e, ZERO)) {
        let again = light_timer_slot(e, process);
        // `FSUBR double` (00922fc0): the timer (stored as a double) less the frame time, the x87's
        // difference (of a NaN pair the larger significand wins).
        let left = x87_store32(x87_sub(again, f64::from(frame_time(e))));
        set_light_timer_slot(e, process, x87_quiet_bits(left));
        return;
    }
    let mut value = 0.0f32;
    if e.mem.u32(process.wrapping_add(0x220)) != 0 {
        value = light_sum(e, process, actor, extra != 0);
    }
    if f64::from(value) > double_at(e, HUNDRED) {
        value = float_at(e, HUNDRED_FLOAT);
    } else if f64::from(value) < double_at(e, ZERO) {
        value = 0.0;
    }
    set_light_level_slot(e, process, x87_quiet_bits(value.to_bits()));
    let scaled = to_float(x87_add(
        x87_mul(f64::from(value), double_at(e, HUNDREDTH)),
        double_at(e, THREE),
    ));
    set_light_timer_slot(e, process, x87_quiet_bits(scaled.to_bits()));
}

/// The light at the actor, times 100.0 (`CalculateLightValue`'s sum). The exe's frame: the pointer
/// local (+0), the light counter (+4), the second sum (+8), an out value (+0xc), the iterator
/// (+0x10) and the two buffers of the actor's slots 0x1dc and 0x1d8 (+0x14, +0x20). Without the
/// scene's lighting (`00450b80(0)`) the actor's lighting property is set up instead and the light
/// is 0.0. Otherwise the point is the actor's position raised by half its height less one (each an
/// x87 step stored as a float); the player's light is `00b5b4d0`'s, any other's the sum of each of
/// the property's lights (`00b9bc50`, the actor's light data's object with `extra`), with
/// the node pair's lengths (`00404010` of the three floats) as the second sum. In a cell that is
/// an interior (`00425fd0`) the second sum is added, otherwise the scene node's own light.
fn light_sum(e: &mut Engine, process: u32, actor: u32, extra: bool) -> f32 {
    e.with_stack(44, |e, locals| {
        let base = locals.addr();
        let local = base;
        let counter = base.wrapping_add(4);
        let second_sum = base.wrapping_add(8);
        let out_value = base.wrapping_add(0xc);
        let state = base.wrapping_add(0x10);
        let top_buffer = base.wrapping_add(0x14);
        let bottom_buffer = base.wrapping_add(0x20);
        e.call(POINTER_LOCAL, &args![local, 0u32]);
        e.mem.set_u32(second_sum, 0);
        e.mem.set_u32(out_value, 0);
        e.mem.set_u32(state, 0);
        let property = e.mem.u32(process.wrapping_add(0x220));
        let mut light = e.call(FIRST_LIGHT, &args![property, state]).u32();
        let mut held = 0u32;
        if extra {
            let holder = e.call(EXTRA_LIGHT_DATA, &args![actor]).u32();
            if holder != 0 {
                held = e.mem.u32(holder);
            }
        }
        let player = e.mem.u32(PLAYER);
        if light == 0 && actor == player {
            typed_call!(
                FAMILY,
                0x0095_0bb0,
                super::actor_update::player_3d(e, Ptr::new(player), 1)
            );
            let property = e.mem.u32(process.wrapping_add(0x220));
            light = e.call(FIRST_LIGHT, &args![property, state]).u32();
        }
        let scene = shadow_scene_node(e);
        let result = if scene == 0 {
            let node = typed_call!(
                dispatch::FAMILY,
                0x0043_fcd0,
                dispatch::scene::reference_3d(e, Ptr::new(actor))
            )
            .addr();
            e.call(INIT_LIGHTING, &args![actor, node]);
            0.0f32
        } else {
            lit_scene(
                e,
                scene,
                actor,
                light,
                held,
                [
                    counter,
                    second_sum,
                    out_value,
                    state,
                    top_buffer,
                    bottom_buffer,
                ],
            )
        };
        typed_call!(
            dispatch::FAMILY,
            0x0045_cec0,
            dispatch::refs::release_held(e, Ptr::new(local))
        );
        result
    })
}

/// [`light_sum`] with the scene's lighting: the sums at the raised point, times 100.0.
fn lit_scene(
    e: &mut Engine,
    scene: u32,
    actor: u32,
    first: u32,
    held: u32,
    locals: [u32; 6],
) -> f32 {
    let [counter, second_sum, out_value, state, top_buffer, bottom_buffer] = locals;
    let player = e.mem.u32(PLAYER);
    let node = e.call(SCENE_NODE_OF, &args![scene]).u32();
    e.mem.set_u32(counter, 0);
    let at = actor_frame::position_of(e, actor);
    let x = e.mem.u32(at);
    let y = e.mem.u32(at.wrapping_add(4));
    let z = e.mem.u32(at.wrapping_add(8));
    let top = e.vcall(actor, 0x1dc, &args![top_buffer]).u32();
    let bottom = e.vcall(actor, 0x1d8, &args![bottom_buffer]).u32();
    // `FLD`, `FSUB dword`, `FSUB` 1.0 (double), stored; `FDIV` 2.0 (double), stored; `FADD dword`.
    let height = to_float(x87_sub(
        x87_sub(
            x87_m32(e.mem.u32(top.wrapping_add(8))),
            x87_m32(e.mem.u32(bottom.wrapping_add(8))),
        ),
        double_at(e, ONE),
    ));
    let half = to_float(f64::from(height) / double_at(e, TWO));
    let z = to_float(f64::from(f32::from_bits(z)) + f64::from(half));
    let z = z.to_bits();
    let mut total;
    if actor == player {
        total = typed_call!(
            scene_node::FAMILY,
            0x00b5_b4d0,
            scene_node::node::light_value_at(
                e,
                Ptr::new(scene),
                x,
                y,
                z,
                Ptr::new(counter),
                Ptr::new(second_sum),
                Ptr::new(out_value),
                held
            )
        );
    } else {
        total = 0.0;
        let mut light = first;
        while light != 0 {
            let amount = typed_call!(
                crate::lights::FAMILY,
                0x00b9_bc50,
                crate::lights::scene_light::luminance_at(e, Ptr::new(light), x, y, z, held)
            );
            total = to_float(f64::from(amount) + f64::from(total));
            // 00922de0: `00e93000` takes the iterator alone (`RET 4`); the property is not read.
            light = e.call(NEXT_LIGHT, &args![state]).u32();
            let seen = e.mem.u32(counter);
            e.mem.set_u32(counter, seen.wrapping_add(1));
        }
        if node != 0 {
            let pair = e.call(NODE_PAIR, &args![node]).u32();
            let point = e.call(PAIR_POINT, &args![pair]).u32();
            let first_length = point_length(e, point);
            let pair = e.call(NODE_PAIR, &args![node]).u32();
            let point = typed_call!(FAMILY, 0x0092_3000, member_at_d4(e, pair));
            let second_length = point_length(e, point);
            let sum = to_float(f64::from(first_length) + f64::from(second_length));
            e.mem.set_u32(second_sum, sum.to_bits());
        }
    }
    // `008d6f30`: the reference's parent cell at +0x40.
    let cell = e.mem.u32(actor.wrapping_add(0x40));
    let interior = cell != 0
        && typed_call!(
            game_update::FAMILY,
            0x0042_5fd0,
            game_update::frame::cell_is_interior(e, cell)
        );
    if interior {
        total = to_float(f64::from(total) + f64::from(f32::from_bits(e.mem.u32(second_sum))));
    } else if node != 0 {
        let amount = typed_call!(
            crate::lights::FAMILY,
            0x00b9_bc50,
            crate::lights::scene_light::luminance_at(e, Ptr::new(node), x, y, z, 0)
        );
        total = to_float(f64::from(amount) + f64::from(total));
    }
    let total = f32::from_bits(x87_quiet_bits(total.to_bits()));
    to_float(f64::from(total) * double_at(e, HUNDRED))
}

/// `00404010` of a point's floats twice (`f(x, f(y, z))`), each loaded with `FLD` and the inner
/// result stored as a float.
fn point_length(e: &mut Engine, point: u32) -> f32 {
    let x = f32::from_bits(x87_quiet_bits(e.mem.u32(point)));
    let y = f32::from_bits(x87_quiet_bits(e.mem.u32(point.wrapping_add(4))));
    let z = f32::from_bits(x87_quiet_bits(e.mem.u32(point.wrapping_add(8))));
    let inner = typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4010,
        crate::draw_f::helpers::float_max(e, y, z)
    );
    typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4010,
        crate::draw_f::helpers::float_max(e, x, inner)
    )
}

// ---- The weapon's reparent -------------------------------------------------------------------

/// The reparent's callees: the weapon form's group index and the table it indexes (`00446390`,
/// `0118a838`), the animation's test and data (`00493830`, `00496940`), the group pack (`005f2370`,
/// cdecl), the group's loaded test (`00494710`), the model loader (`011c3b3c`) with the model
/// (`005715d0`) and its KF file list (`00447330`) added to the animation (`00490400`), the dead
/// test (`005722c0`), `TESObjectREFR::RemoveWeapon` (`00571b50`) and
/// `MiddleHighProcess::ReparentWeapon` (`00923960`).
const OBJECT_GROUP_INDEX: u32 = 0x0044_6390;
const OBJECT_GROUP_TABLE: u32 = 0x0118_a838;
const ANIMATION_BUSY: u32 = 0x0049_3830;
const GROUP_LOADED: u32 = 0x0049_4710;
const MODEL_LOADER: u32 = 0x011c_3b3c;
const REFERENCE_MODEL: u32 = 0x0057_15d0;
const KF_FILE_LIST: u32 = 0x0044_7330;
const ADD_FROM_LIST: u32 = 0x0049_0400;
const REFERENCE_IS_DEAD: u32 = 0x0057_22c0;
const REMOVE_WEAPON: u32 = 0x0057_1b50;
const REPARENT_WEAPON: u32 = 0x0092_3960;

// Typed from 00923020
/// `MiddleHighProcess::UpdateReparentWeapon` (Xbox PDB; `thiscall(process, actor)`, the process's
/// slot 0x1d8): with the reparent flag (+0xe2) and the actor's 3D (slot 0x1d0): with an animation
/// (+0x1c0) and a weapon change (+0x114), the weapon form's group kind (the table at `0118a838` by
/// its group index); an animation that is not busy (`00493830`), has data and lacks the kind's
/// group gets the actor's KF files of that kind, unless the actor's slot 0x22c (with 1) holds.
/// Then, without an animation or one that is not busy, a living actor reparents its weapon (the
/// drawn byte +0x135, its bones and animation, slots 0x1e8 and 0x1e4), a dead one loses it; the
/// flags +0xe2 and +0xe3 are cleared.
pub fn update_reparent_weapon(e: &mut Engine, this: Ptr, actor: u32) {
    let process = this.addr();
    if e.mem.u8(process.wrapping_add(0xe2)) == 0 || actor_frame::reference_3d(e, actor) == 0 {
        return;
    }
    let animation = e.mem.u32(process.wrapping_add(0x1c0));
    let change = e.mem.u32(process.wrapping_add(0x114));
    if animation != 0 && change != 0 {
        let form = entry_form(e, change);
        let index = e.call(OBJECT_GROUP_INDEX, &args![form]).u32();
        let kind = e
            .mem
            .u32(OBJECT_GROUP_TABLE.wrapping_add(index.wrapping_mul(4)));
        let animation = e.mem.u32(process.wrapping_add(0x1c0));
        if !e.call(ANIMATION_BUSY, &args![animation]).bool() {
            let animation = e.mem.u32(process.wrapping_add(0x1c0));
            if typed_call!(
                crate::animation::FAMILY,
                0x0049_6940,
                animation::helpers::manager_of(e, Ptr::new(animation))
            ) != 0
            {
                let group = e
                    .call(PACK_ANIM_GROUP, &args![0u32, kind, 0x18u32, 0u32])
                    .u16();
                let animation = e.mem.u32(process.wrapping_add(0x1c0));
                if !e
                    .call(GROUP_LOADED, &args![animation, u32::from(group)])
                    .bool()
                    && !actor_frame::in_state(e, actor, true)
                {
                    let loader = e.mem.u32(MODEL_LOADER);
                    let model = e.call(REFERENCE_MODEL, &args![actor]).u32();
                    let list = e
                        .call(KF_FILE_LIST, &args![loader, model, 1u32, 0u32, kind])
                        .u32();
                    let animation = e.mem.u32(process.wrapping_add(0x1c0));
                    e.call(ADD_FROM_LIST, &args![animation, list]);
                }
            }
        }
    }
    let animation = e.mem.u32(process.wrapping_add(0x1c0));
    if animation != 0 && e.call(ANIMATION_BUSY, &args![animation]).bool() {
        return;
    }
    if e.call(REFERENCE_IS_DEAD, &args![actor, 0u32]).bool() {
        e.call(REMOVE_WEAPON, &args![actor]);
    } else {
        let animation = actor_frame::animation_of(e, actor);
        let bones = e.vcall(actor, 0x1e8, &[]).u32();
        let drawn = e.mem.u8(process.wrapping_add(0x135));
        e.call(
            REPARENT_WEAPON,
            &args![process, u32::from(drawn), bones, animation, actor],
        );
    }
    e.mem.set_u8(process.wrapping_add(0xe2), 0);
    e.mem.set_u8(process.wrapping_add(0xe3), 0);
}

// ---- The muzzle flashes ----------------------------------------------------------------------

/// `MuzzleFlash` (0x20 bytes): `bEnabled` (+0), `bMPSEnabled` (+1), `bUpdateLight` (+2),
/// `fEnableTimer` (+4), `fDurationTimer` (+8), `spAVObject` (+0xc), `spLight` (+0x10),
/// `pProjectile` (+0x14), `pWeaponSource` (+0x18), `pParentReference` (+0x1c).
const FLASH_ENABLED: u32 = 0;
const FLASH_MPS_ENABLED: u32 = 1;
const FLASH_UPDATE_LIGHT: u32 = 2;
const FLASH_ENABLE_TIMER: u32 = 4;
const FLASH_DURATION: u32 = 8;
const FLASH_NODE: u32 = 0xc;
const FLASH_PROJECTILE: u32 = 0x14;
const FLASH_WEAPON: u32 = 0x18;
const FLASH_REFERENCE: u32 = 0x1c;
/// The muzzle flash's callees: the node's hidden flag (`00450f90`), the master particle addon
/// nodes' add and removal (`00578060`, `00578170`, cdecl), `MuzzleFlash::UpdateLight` (`009bb8a0`,
/// by address: it holds a JIP LN site), the VATS state (`011f2250`, its mode at +8), the timer rate
/// (`00716440`: the float at `011ac3a0`), the projectile's flash duration (`00507e10`) and the
/// enable timer's reset (the float at `0101e2bc`).
const SET_HIDDEN: u32 = 0x0045_0f90;
const ADD_ADDON_NODES: u32 = 0x0057_8060;
const REMOVE_ADDON_NODES: u32 = 0x0057_8170;
const UPDATE_LIGHT: u32 = 0x009b_b8a0;
const VATS_STATE: u32 = 0x011f_2250;
const TIMER_RATE: u32 = 0x011a_c3a0;
const FLASH_DURATION_OF: u32 = 0x0050_7e10;
const ENABLE_TIMER_RESET: u32 = 0x0101_e2bc;
/// The actor slot 0x100 bodies: true (`008d0360`) and false (`0047c850`).
const ANSWERS_TRUE: u32 = 0x008d_0360;
/// `Actor::GetFireNode`, the actors' slot 0x20c.
const ACTOR_FIRE_NODE: u32 = 0x008b_e0a0;

/// The flash's node (`00559450` of its `spAVObject`: the pointer it holds).
fn flash_node(e: &Engine, flash: u32) -> u32 {
    e.mem.u32(flash.wrapping_add(FLASH_NODE))
}

/// The reference's slot 0x100 (whether it is an actor): true or false in place for `008d0360`
/// and `0047c850`.
fn is_actor(e: &mut Engine, reference: u32) -> bool {
    match slot_target(e, reference, 0x100) {
        ANSWERS_TRUE => true,
        ANSWERS_FALSE => false,
        _ => e.vcall(reference, 0x100, &[]).bool(),
    }
}

/// The time divisor (`00716440`: `FLD` of the timer rate).
fn timer_rate(e: &Engine) -> f32 {
    float_at(e, TIMER_RATE)
}

// Typed from 009bb080
/// `MuzzleFlash::Update` (Xbox PDB; `thiscall(flash, elapsed, reference)`, `RET 8`): with a flash
/// node, it is positioned ([`flash_position_3d`]) and hidden while not enabled; the master particle
/// addon nodes follow `bEnabled` against `bMPSEnabled`; the light is updated when asked
/// (`009bb8a0`). The time is the elapsed time over the timer rate in VATS (its mode 4, a positive
/// rate) or for an actor whose actor value 0x33 is positive. The enable timer runs down by it and,
/// while enabled, the duration: at or below 0.0 (not a NaN) the duration is the projectile's flash
/// duration again, the enable timer its reset, the flash disabled and its light to update.
pub fn flash_update(e: &mut Engine, this: Ptr, elapsed: f32, reference: Ptr) {
    let flash = this.addr();
    if flash_node(e, flash) == 0 {
        return;
    }
    typed_call!(FAMILY, 0x009b_b240, flash_position_3d(e, this, reference));
    let hidden = u32::from(e.mem.u8(flash.wrapping_add(FLASH_ENABLED)) == 0);
    let node = flash_node(e, flash);
    e.call(SET_HIDDEN, &args![node, hidden]);
    if e.mem.u8(flash.wrapping_add(FLASH_ENABLED)) != 0
        && e.mem.u8(flash.wrapping_add(FLASH_MPS_ENABLED)) == 0
    {
        let node = flash_node(e, flash);
        let root = e.vcall(node, 0x0c, &[]).u32();
        e.call(ADD_ADDON_NODES, &args![root]);
        e.mem.set_u8(flash.wrapping_add(FLASH_MPS_ENABLED), 1);
    }
    if e.mem.u8(flash.wrapping_add(FLASH_ENABLED)) == 0
        && e.mem.u8(flash.wrapping_add(FLASH_MPS_ENABLED)) != 0
    {
        let node = flash_node(e, flash);
        let root = e.vcall(node, 0x0c, &[]).u32();
        e.call(REMOVE_ADDON_NODES, &args![root]);
        e.mem.set_u8(flash.wrapping_add(FLASH_MPS_ENABLED), 0);
    }
    if e.mem.u8(flash.wrapping_add(FLASH_UPDATE_LIGHT)) != 0 {
        e.call(UPDATE_LIGHT, &args![flash]);
    }
    // The elapsed time stays the stored float argument (`[EBP+8]`), which the x87 takes as a memory
    // operand (`FDIVR`/`FSUB float`): of a NaN pair a quiet one wins over a signalling one, else
    // the larger significand.
    let mut elapsed = elapsed.to_bits();
    // `0044ddc0`: the VATS state's mode at +8. `FCOMP` with 0.0: only a positive rate (not a NaN).
    let scaled = (e.mem.u32(VATS_STATE + 8) == 4 && f64::from(timer_rate(e)) > double_at(e, ZERO))
        || (is_actor(e, reference.addr())
            && super::mobile_object::actor_value(e, reference.addr(), 0x33) > 0);
    if scaled {
        // `FDIVR float [EBP+8]`, `FSTP` (009bb183, 009bb1ca).
        elapsed = x87_store32(x87_div(x87_m32(elapsed), f64::from(timer_rate(e))));
    }
    // `FLD`, `FSUB float [EBP+8]`, `FSTP` (009bb1d3; the duration 009bb1ec).
    let at = flash.wrapping_add(FLASH_ENABLE_TIMER);
    let timer = x87_load32(e.mem.u32(at));
    e.mem
        .set_u32(at, x87_store32(x87_sub(timer, x87_m32(elapsed))));
    if e.mem.u8(flash.wrapping_add(FLASH_ENABLED)) == 0 {
        return;
    }
    let at = flash.wrapping_add(FLASH_DURATION);
    let duration = x87_load32(e.mem.u32(at));
    e.mem
        .set_u32(at, x87_store32(x87_sub(duration, x87_m32(elapsed))));
    // `FCOMP` with 0.0, `TEST AH, 0x41`, `JP`: at most 0.0, not a NaN.
    if f64::from(f32::from_bits(e.mem.u32(at))) <= double_at(e, ZERO) {
        let projectile = e.mem.u32(flash.wrapping_add(FLASH_PROJECTILE));
        let reload = to_float(e.call(FLASH_DURATION_OF, &args![projectile]).f64());
        e.mem.set_u32(at, reload.to_bits());
        let reset = x87_quiet_bits(e.mem.u32(ENABLE_TIMER_RESET));
        e.mem.set_u32(flash.wrapping_add(FLASH_ENABLE_TIMER), reset);
        e.mem.set_u8(flash.wrapping_add(FLASH_ENABLED), 0);
        e.mem.set_u8(flash.wrapping_add(FLASH_UPDATE_LIGHT), 1);
    }
}

/// `Position3D`'s callees: the player's first person flag and node (`00524d10`, `00950bb0`), the
/// player's animation and its time (`00950a60`, `00453700`), the cell's node (`005497a0`), the
/// thread test (`008c7aa0`: off the main thread), the task queue interface and its attach
/// (`004537b0`, `0087ac00`), the recursive fade alpha (`00b6bb30`), the node's scale (`00440490`),
/// a weapon's fire node (`00525700`) and the warning once off the main thread (`005b5e40`, the text
/// `01090010`, the flag `011a59bc`).
const PLAYER_FIRST_PERSON: u32 = 0x0052_4d10;
const ANIMATION_TIME: u32 = 0x0045_3700;
const CELL_NODE: u32 = 0x0054_97a0;
const QUEUE_ATTACH: u32 = 0x0087_ac00;
const SET_FADE_ALPHA: u32 = 0x00b6_bb30;
const SET_SCALE: u32 = 0x0044_0490;
const WEAPON_FIRE_NODE: u32 = 0x0052_5700;
const PRINT_WARNING: u32 = 0x005b_5e40;
const WARNING_TEXT: u32 = 0x0109_0010;
const WARNING_ONCE: u32 = 0x011a_59bc;
/// `Position3D`'s frame (0x110 bytes below `EBP`), at its offsets from `EBP`: the local transform
/// (-0x40), the inverse of the player's node (-0x78), the update data (-0x88), the transposed
/// rotation (-0xac), the negated (-0xb8) and rotated (-0xc4) points and the product (-0xf8).
const FRAME: u32 = 0x110;
const LOCAL_TRANSFORM: u32 = 0x40;
const INVERSE: u32 = 0x78;
const UPDATE_DATA: u32 = 0x88;
const TRANSPOSED: u32 = 0xac;
const NEGATED: u32 = 0xb8;
const ROTATED: u32 = 0xc4;
const PRODUCT: u32 = 0xf8;

/// A node's world transform (`00461130`: the node's +0x68).
fn world_transform(node: u32) -> u32 {
    node.wrapping_add(0x68)
}

fn copy_words(e: &mut Engine, to: u32, from: u32, words: u32) {
    let bytes = e.mem.bytes(from, 4 * words);
    e.mem.write(to, &bytes);
}

// Typed from 009bb240
/// `MuzzleFlash::Position3D` (Xbox PDB; `thiscall(flash, reference)`, `RET 4`): with a flash node,
/// a reference in a cell (+0x40) with a 3D, and a fire node (an actor's slot 0x20c, `GetFireNode`;
/// else the weapon source's fire node in the reference's 3D), the flash node takes the fire node's
/// world transform: for the player, seen from the player's node (the inverse of its world
/// transform: the transposed rotation, the inverted scale, the negated and rotated translation),
/// then updated with the player's animation time; otherwise with the cell's node as the parent. A
/// node not under that parent yet is attached (through the parent's slot 0xdc on the main thread,
/// queued otherwise) and its fade alpha set to 1.0. Off the main thread the player's update is
/// skipped and a warning printed once.
pub fn flash_position_3d(e: &mut Engine, this: Ptr, reference: Ptr) {
    let flash = this.addr();
    let reference = reference.addr();
    if flash_node(e, flash) == 0
        || reference == 0
        || e.mem.u32(reference.wrapping_add(0x40)) == 0
        || actor_frame::reference_3d(e, reference) == 0
    {
        return;
    }
    let fire_node = if is_actor(e, reference) {
        if slot_target(e, reference, 0x20c) == ACTOR_FIRE_NODE {
            typed_call!(FAMILY, 0x008b_e0a0, actor_fire_node(e, Ptr::new(reference)))
        } else {
            e.vcall(reference, 0x20c, &[]).u32()
        }
    } else if e.mem.u32(flash.wrapping_add(FLASH_WEAPON)) != 0 {
        let root = actor_frame::reference_3d(e, reference);
        let weapon = e.mem.u32(flash.wrapping_add(FLASH_WEAPON));
        e.call(WEAPON_FIRE_NODE, &args![weapon, root]).u32()
    } else {
        0
    };
    if fire_node == 0 {
        return;
    }
    e.with_stack(FRAME, |e, block| {
        let at = |offset: u32| block.addr().wrapping_add(FRAME - offset);
        position_in_frame(e, flash, reference, fire_node, &at);
    });
}

fn position_in_frame(
    e: &mut Engine,
    flash: u32,
    reference: u32,
    fire_node: u32,
    at: &dyn Fn(u32) -> u32,
) {
    let local = at(LOCAL_TRANSFORM);
    let inverse = at(INVERSE);
    let mut player_update = false;
    let mut time = 0.0f32;
    transform_new(e, local);
    let player = e.mem.u32(PLAYER);
    let parent = if reference == player {
        let parent = if e.call(PLAYER_FIRST_PERSON, &args![player]).bool() {
            actor_frame::reference_3d(e, player)
        } else {
            typed_call!(
                FAMILY,
                0x0095_0bb0,
                super::actor_update::player_3d(e, Ptr::new(player), 1)
            )
        };
        transform_new(e, inverse);
        if parent != 0 {
            let world = world_transform(parent);
            let transposed = typed_call!(
                dispatch::FAMILY,
                0x0047_68c0,
                dispatch::math::transpose(e, Ptr::new(world), Ptr::new(at(TRANSPOSED)))
            );
            copy_words(e, inverse, transposed.addr(), 9);
            // `FLD1`, `FDIV dword`, stored: one operation on floats.
            let scale = f32::from_bits(e.mem.u32(world.wrapping_add(0x30)));
            let scale = to_float(1.0 / f64::from(scale));
            e.mem.set_u32(inverse.wrapping_add(0x30), scale.to_bits());
            let negated = typed_call!(
                pathing::FAMILY,
                0x004a_0bd0,
                pathing::point::negated(
                    e,
                    Ptr::new(world.wrapping_add(0x24)),
                    Ptr::new(at(NEGATED))
                )
            );
            copy_words(e, inverse.wrapping_add(0x24), negated.addr(), 3);
            let rotated = typed_call!(
                dispatch::FAMILY,
                0x004b_4500,
                dispatch::math::rotate(
                    e,
                    Ptr::new(inverse),
                    Ptr::new(at(ROTATED)),
                    Ptr::new(inverse.wrapping_add(0x24))
                )
            );
            copy_words(e, inverse.wrapping_add(0x24), rotated.addr(), 3);
            let scale = f32::from_bits(x87_quiet_bits(e.mem.u32(inverse.wrapping_add(0x30))));
            typed_call!(
                pathing::FAMILY,
                0x0043_9180,
                pathing::point::scale_by(e, Ptr::new(inverse.wrapping_add(0x24)), scale)
            );
        }
        let world = world_transform(fire_node);
        let product = typed_call!(
            dispatch::FAMILY,
            0x0062_c250,
            dispatch::math::compose(e, Ptr::new(inverse), Ptr::new(at(PRODUCT)), Ptr::new(world))
        );
        copy_words(e, local, product.addr(), 13);
        player_update = true;
        // One first-person test (009bb44e), then the animation asked for twice on its branch.
        let first_person = e.call(PLAYER_FIRST_PERSON, &args![player]).bool();
        let player_animation = |e: &mut Engine| {
            if first_person {
                actor_frame::animation_of(e, player)
            } else {
                e.call(PLAYER_GET_ANIMATION, &args![player, 1u32]).u32()
            }
        };
        if player_animation(e) != 0 {
            let animation = player_animation(e);
            time = to_float(e.call(ANIMATION_TIME, &args![animation]).f64());
        }
        parent
    } else {
        copy_words(e, local, world_transform(fire_node), 13);
        let cell = e.mem.u32(reference.wrapping_add(0x40));
        e.call(CELL_NODE, &args![cell]).u32()
    };
    if parent != 0 {
        let node = flash_node(e, flash);
        if parent != parent_of(e, node) {
            let node = flash_node(e, flash);
            if typed_call!(
                FAMILY,
                0x008c_7aa0,
                super::actor_update::thread_is_special(e)
            ) {
                let queue =
                    typed_call!(FAMILY, 0x0045_37b0, super::actor_update::current_object(e));
                e.call(QUEUE_ATTACH, &args![queue, node, parent, 1u32, 0u32]);
            } else {
                e.vcall(parent, 0xdc, &args![node, 1u32]);
            }
            let node = flash_node(e, flash);
            let root = e.vcall(node, 0x0c, &[]).u32();
            e.call(SET_FADE_ALPHA, &args![root, 1.0f32]);
        }
    }
    // `00440460` and `0043fa80`: the translate (3 words to +0x58) and the rotation (9 words to
    // +0x34) copied into the node.
    let node = flash_node(e, flash);
    copy_words(e, node.wrapping_add(0x58), local.wrapping_add(0x24), 3);
    let node = flash_node(e, flash);
    copy_words(e, node.wrapping_add(0x34), local, 9);
    let scale = f32::from_bits(x87_quiet_bits(e.mem.u32(local.wrapping_add(0x30))));
    let node = flash_node(e, flash);
    e.call(SET_SCALE, &args![node, scale]);
    if !player_update {
        return;
    }
    if typed_call!(
        FAMILY,
        0x008c_7aa0,
        super::actor_update::thread_is_special(e)
    ) {
        if e.mem.u8(WARNING_ONCE) != 0 {
            e.call(PRINT_WARNING, &args![WARNING_TEXT]);
            e.mem.set_u8(WARNING_ONCE, 0);
        }
    } else {
        let data = at(UPDATE_DATA);
        let time = f32::from_bits(x87_quiet_bits(time.to_bits()));
        typed_call!(
            game_update::FAMILY,
            0x0043_d410,
            game_update::frame::update_data_new(e, data, time, 0, 0)
        );
        let node = flash_node(e, flash);
        typed_call!(
            scene::FAMILY,
            0x00a5_9c60,
            scene::walk::update(e, Ptr::new(node), data)
        );
    }
}

/// A new transform at `at` (`NiTransform`'s constructor, `00476a80`).
fn transform_new(e: &mut Engine, at: u32) {
    typed_call!(
        dispatch::FAMILY,
        0x0047_6a80,
        dispatch::math::transform_new(e, Ptr::new(at))
    );
}

// Typed from 009bb690
/// The flash fired (`thiscall(flash)`) once its enable timer has run out (at most 0.0, not a
/// NaN): enabled, its light to update and its duration the projectile's flash duration.
#[allow(clippy::neg_cmp_op_on_partial_ord)] // The exe's flag test: a NaN is not run out.
pub fn flash_fire(e: &mut Engine, this: Ptr) {
    let flash = this.addr();
    let timer = f32::from_bits(e.mem.u32(flash.wrapping_add(FLASH_ENABLE_TIMER)));
    if !(f64::from(timer) <= double_at(e, ZERO)) {
        return;
    }
    e.mem.set_u8(flash.wrapping_add(FLASH_ENABLED), 1);
    e.mem.set_u8(flash.wrapping_add(FLASH_UPDATE_LIGHT), 1);
    let projectile = e.mem.u32(flash.wrapping_add(FLASH_PROJECTILE));
    let duration = to_float(e.call(FLASH_DURATION_OF, &args![projectile]).f64());
    e.mem
        .set_u32(flash.wrapping_add(FLASH_DURATION), duration.to_bits());
}

/// The process lists' muzzle flashes (+0x68), each flash's flag (`009373f0`: its first byte, read
/// before its update) and parent reference (`00441110`: +0x1c), the list's removal of a value
/// (`00905330`, the value's address) and the flash's deleting destructor (`008d9f70`).
const LISTS_FLASHES: u32 = 0x68;
const LIST_REMOVE: u32 = 0x0090_5330;
const FLASH_DELETE: u32 = 0x008d_9f70;

// Typed from 00978890
/// The process lists' own muzzle flashes updated (`thiscall(lists, delta)`, `RET 4`): each flash
/// of the list at +0x68 is updated with `delta` and its parent reference, and one whose first byte
/// was clear before the update is removed and deleted. The walk stays on the first node while it
/// removes there (the next item moves into it) and otherwise steps on before each item but the
/// first.
pub fn update_flashes(e: &mut Engine, this: Ptr, delta: f32) {
    let list = this.addr().wrapping_add(LISTS_FLASHES);
    if e.mem.u32(list.wrapping_add(4)) == 0 && e.mem.u32(list) == 0 {
        return;
    }
    let mut node = list;
    let mut first = true;
    while node != 0 {
        let item = e.mem.u32(node);
        if !first {
            node = e.mem.u32(node.wrapping_add(4));
        }
        let mut remove = false;
        if item != 0 {
            remove = e.mem.u8(item) == 0;
            let reference = e.mem.u32(item.wrapping_add(FLASH_REFERENCE));
            // `FLD`/`FSTP` of the frame time (00978917): a signalling NaN goes quieted.
            let delta = f32::from_bits(x87_quiet_bits(delta.to_bits()));
            typed_call!(
                FAMILY,
                0x009b_b080,
                flash_update(e, Ptr::new(item), delta, Ptr::new(reference))
            );
            if remove {
                e.with_stack(4, |e, local| {
                    e.mem.set_u32(local.addr(), item);
                    e.call(LIST_REMOVE, &args![list, local]);
                });
                e.call(FLASH_DELETE, &args![item, 1u32]);
            }
        }
        if !remove && first {
            node = e.mem.u32(node.wrapping_add(4));
            first = false;
        }
    }
}

/// `Actor::GetFireNode`'s callees: the player's current 3D (`00950be0`), `Actor::GetCurrentWeapon`
/// (`008a1710`), the weapon's fire node (`00525700`) and the node found by name (`004aae30`) with
/// the name "ProjectileNode" (`0102cb10`).
const PLAYER_CURRENT_3D: u32 = 0x0095_0be0;
const FIND_NODE_BY_NAME: u32 = 0x004a_ae30;
const PROJECTILE_NODE_NAME: u32 = 0x0102_cb10;

// Typed from 008be0a0
/// `Actor::GetFireNode` (Xbox PDB; the actors' slot 0x20c): 0 without a process; the process's
/// fire node (slot 0x184) when it has one; otherwise found in the actor's 3D (the player's
/// current 3D for the player): the current weapon's fire node, or without a weapon the node named
/// "ProjectileNode"; kept in the process (slot 0x188) and returned.
pub fn actor_fire_node(e: &mut Engine, this: Ptr) -> u32 {
    let actor = this.addr();
    let process = process_of(e, actor);
    if process == 0 {
        return 0;
    }
    let cached = match slot_target(e, process, 0x184) {
        FIRE_NODE => e.mem.u32(process.wrapping_add(0x130)),
        ANSWERS_ZERO => 0,
        _ => e.vcall(process, 0x184, &[]).u32(),
    };
    if cached != 0 {
        return cached;
    }
    let player = e.mem.u32(PLAYER);
    let scene = if actor == player {
        e.call(PLAYER_CURRENT_3D, &args![player]).u32()
    } else {
        actor_frame::reference_3d(e, actor)
    };
    if scene == 0 {
        return 0;
    }
    let weapon = typed_call!(
        FAMILY,
        0x008a_1710,
        super::actor_update::current_weapon(e, Ptr::new(actor))
    );
    let node = if weapon != 0 {
        e.call(WEAPON_FIRE_NODE, &args![weapon, scene]).u32()
    } else {
        e.call(FIND_NODE_BY_NAME, &args![scene, PROJECTILE_NODE_NAME])
            .u32()
    };
    let process = process_of(e, actor);
    match slot_target(e, process, 0x188) {
        SET_FIRE_NODE => e.mem.set_u32(process.wrapping_add(0x130), node),
        NOTHING_ONE_WORD => {}
        _ => {
            e.vcall(process, 0x188, &args![node]);
        }
    }
    node
}

// ---- The fade --------------------------------------------------------------------------------

/// `HighProcess`' fade: its state (+0x3e8), alpha (+0x3ec), the reference to activate (+0x3f0)
/// and the move's block (+0x3f4); the fade time settings of the player and of other actors
/// (`011cd7c8`, `011cdab8`), `Actor::UpdateAlpha` (`008c4640`), `Script::MoveToFunctionBase`
/// (`005ccb20`), `TESObjectREFR::Activate` (`00573170`), the desired process level (`009334b0`,
/// overridable: by address), `HighProcess::FadeIn` (`008fe8f0`), the actor's slot 0xc4 and
/// `TESObjectREFR::Disable` (`00574400`).
const FADE_STATE: u32 = 0x3e8;
const FADE_ALPHA: u32 = 0x3ec;
const FADE_REFERENCE: u32 = 0x3f0;
const FADE_MOVE: u32 = 0x3f4;
const FADE_PLAYER_SETTING: u32 = 0x011c_d7c8;
const FADE_ACTOR_SETTING: u32 = 0x011c_dab8;
const SCRIPT_MOVE_TO: u32 = 0x005c_cb20;
const REFERENCE_ACTIVATE: u32 = 0x0057_3170;
const DESIRED_PROCESS_LEVEL: u32 = 0x0093_34b0;
const FADE_IN: u32 = 0x008f_e8f0;
const REFERENCE_DISABLE: u32 = 0x0057_4400;

/// The fade's alpha (as a float field) and its store.
fn alpha_at(e: &Engine, process: u32) -> f32 {
    f32::from_bits(e.mem.u32(process.wrapping_add(FADE_ALPHA)))
}
/// The alpha with the step added or taken off: `FLD dword` of the alpha, `FADD`/`FSUB dword` of the
/// stored step, `FSTP dword`. Two floats' sum rounds alike at either precision; the x87 helpers give
/// the x87's choice when both are NaNs (the larger payload, then the positive one) and its
/// indefinite for an invalid one, which plain Rust leaves open.
fn alpha_plus(alpha: f32, step: f32) -> f32 {
    to_float(x87_add(f64::from(alpha), f64::from(step)))
}
fn alpha_less(alpha: f32, step: f32) -> f32 {
    to_float(x87_sub(f64::from(alpha), f64::from(step)))
}
fn set_alpha(e: &mut Engine, process: u32, value: f32) {
    e.mem
        .set_u32(process.wrapping_add(FADE_ALPHA), value.to_bits());
}

/// Hands the reference to activate (+0x3f0, cleared) to `TESObjectREFR::Activate(actor, 0, 0, 1)`.
fn activate_reference(e: &mut Engine, process: u32, actor: u32) {
    let at = process.wrapping_add(FADE_REFERENCE);
    let reference = e.mem.u32(at);
    e.mem.set_u32(at, 0);
    if reference != 0 {
        e.call(
            REFERENCE_ACTIVATE,
            &args![reference, actor, 0u32, 0u32, 1u32],
        );
    }
}

// Typed from 008fec10
/// `HighProcess::FadeUpdate` (Xbox PDB; `thiscall(process, actor)`, `RET 4`): in state 0 the alpha
/// becomes 1.0 (and the actor's alpha is updated) when it is below 1.0 (or a NaN); false. Otherwise
/// the step is the frame time over the fade time setting (the player's or the others'), a float:
/// states 1 and 3 add it (above 1.0 the alpha is 1.0 and the state 0); state 2 takes it off while
/// the alpha is above 0.0 (below, the alpha is 0.0 and the reference cleared); state 7 the same,
/// and at or below 0.0 the actor moves with the stored block (freed); state 4 activates the
/// reference at once for the player (state 0, true), and for another actor once the alpha runs
/// below 0.0, then fades it in (the player or an actor wanted at level 0) or sets state 0 and
/// answers true; state 6 calls the actor's slot 0xc4 with 1 and state 5 disables the reference
/// when the alpha runs below 0.0. Then the actor's alpha is updated and the answer is whether the
/// state is 3 to 6 ([`fading_out`]).
pub fn fade_update(e: &mut Engine, this: Ptr, actor: u32) -> bool {
    let process = this.addr();
    let state = e.mem.u32(process.wrapping_add(FADE_STATE));
    let zero = double_at(e, ZERO);
    let one = double_at(e, ONE);
    if state == 0 {
        // `FCOMP` with 1.0: at least 1.0 stays; below it (or a NaN) becomes 1.0.
        if f64::from(alpha_at(e, process)) >= one {
            return false;
        }
        set_alpha(e, process, 1.0);
        e.call(UPDATE_ALPHA, &args![actor]);
        return false;
    }
    let player = e.mem.u32(PLAYER);
    let setting = if actor == player {
        FADE_PLAYER_SETTING
    } else {
        FADE_ACTOR_SETTING
    };
    // `FDIVR double` of the frame time (stored as a double) by the setting's float (`FLD dword`),
    // stored as a float; the alpha is loaded with `FLD dword`.
    let time = f64::from(frame_time(e));
    let divisor = float_at(e, setting.wrapping_add(4));
    let step = to_float(x87_div(time, f64::from(divisor)));
    let alpha = float_at(e, process.wrapping_add(FADE_ALPHA));
    match state {
        1 | 3 => {
            let alpha = alpha_plus(alpha, step);
            set_alpha(e, process, alpha);
            if f64::from(alpha) > one {
                set_alpha(e, process, 1.0);
                e.mem.set_u32(process.wrapping_add(FADE_STATE), 0);
            }
        }
        2 => {
            if f64::from(alpha) > zero {
                let alpha = alpha_less(alpha, step);
                set_alpha(e, process, alpha);
                if f64::from(alpha) < zero {
                    set_alpha(e, process, 0.0);
                    e.mem.set_u32(process.wrapping_add(FADE_REFERENCE), 0);
                }
            }
        }
        7 => {
            if f64::from(alpha) > zero {
                let alpha = alpha_less(alpha, step);
                set_alpha(e, process, alpha);
                if f64::from(alpha) <= zero {
                    set_alpha(e, process, 0.0);
                    let block = e.mem.u32(process.wrapping_add(FADE_MOVE));
                    if block != 0 {
                        // The cell word as stored; x, y and z through `FLD`/`FSTP dword` (quieted).
                        let [cell, x, y, z] =
                            [0u32, 4, 8, 12].map(|at| e.mem.u32(block.wrapping_add(at)));
                        let [x, y, z] = [x, y, z].map(x87_quiet_bits);
                        e.call(SCRIPT_MOVE_TO, &args![actor, cell, x, y, z]);
                        let block = e.mem.u32(process.wrapping_add(FADE_MOVE));
                        e.call(OPERATOR_DELETE, &args![block]);
                    }
                    e.mem.set_u32(process.wrapping_add(FADE_MOVE), 0);
                    e.mem.set_u32(process.wrapping_add(FADE_REFERENCE), 0);
                }
            }
        }
        4 => {
            if actor == player {
                set_alpha(e, process, 1.0);
                activate_reference(e, process, actor);
                e.mem.set_u32(process.wrapping_add(FADE_STATE), 0);
                return true;
            }
            let alpha = alpha_less(alpha, step);
            set_alpha(e, process, alpha);
            if f64::from(alpha) < zero {
                set_alpha(e, process, 0.0);
                activate_reference(e, process, actor);
                if actor == player || e.call(DESIRED_PROCESS_LEVEL, &args![actor]).u32() == 0 {
                    e.call(FADE_IN, &args![process, actor, 1u32]);
                } else {
                    e.mem.set_u32(process.wrapping_add(FADE_STATE), 0);
                    return true;
                }
            }
        }
        6 => {
            let alpha = alpha_less(alpha, step);
            set_alpha(e, process, alpha);
            if f64::from(alpha) < zero {
                set_alpha(e, process, 0.0);
                e.vcall(actor, 0xc4, &args![1u32]);
            }
        }
        5 => {
            let alpha = alpha_less(alpha, step);
            set_alpha(e, process, alpha);
            if f64::from(alpha) < zero {
                set_alpha(e, process, 0.0);
                e.call(REFERENCE_DISABLE, &args![actor]);
            }
        }
        _ => {}
    }
    e.call(UPDATE_ALPHA, &args![actor]);
    typed_call!(FAMILY, 0x008f_f080, fading_out(e, this))
}

// ---- The explosions' 3D update ---------------------------------------------------------------

/// The time the explosion's 3D update gets (the float at `011c3c08`).
const EXPLOSION_TIME: u32 = 0x011c_3c08;

// Typed from 009ad5f0
/// Whether the reference has no parent cell (`008d6f30`: its word at +0x40).
pub fn without_cell(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr().wrapping_add(0x40)) == 0
}

// Typed from 009b17a0
/// An explosion's step of its 3D (`thiscall(explosion, unused)`, `RET 4`): without a parent cell
/// and with a 3D (slot 0x1d0), the 3D is updated (`00a59c60`) with an update record of the time at
/// `011c3c08` (`0043d410` with 1, 0).
pub fn explosion_step(e: &mut Engine, this: Ptr, _unused: u32) {
    let explosion = this.addr();
    if !typed_call!(FAMILY, 0x009a_d5f0, without_cell(e, this))
        || actor_frame::reference_3d(e, explosion) == 0
    {
        return;
    }
    e.with_stack(12, |e, record| {
        let time = float_at(e, EXPLOSION_TIME);
        typed_call!(
            game_update::FAMILY,
            0x0043_d410,
            game_update::frame::update_data_new(e, record.addr(), time, 1, 0)
        );
        let object = actor_frame::reference_3d(e, explosion);
        typed_call!(
            scene::FAMILY,
            0x00a5_9c60,
            scene::walk::update(e, Ptr::new(object), record.addr())
        );
    });
}
