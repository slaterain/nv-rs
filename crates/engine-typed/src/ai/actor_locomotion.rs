//! `Actor`'s locomotion (its Xbox PDB source unit, the part in batches ai-009 and ai-010): the move
//! delta an actor's animation gives (`008b7100`, with the character controller state's test
//! `008b7320`), the locomotion animation lists of the actor's model (`008b73f0`: the model path cut
//! at its last `'\'` and extended with `Locomotion\`, the lists the model loader builds from it and
//! their install into the animation), their reload for the actor, and for the player once more for
//! the first-person animation (`008b7360`), the reload when the kinds the loaded sequence names
//! differ from the actor's present state (`008b78c0`, which has `008b7360`'s body inlined) and the
//! hurt test (`008b7b70`).
//!
//! **Native.** Between these the calls are typed calls, and so are those to the other families'
//! typed functions (the leaves, the reference's 3D and angles, the row vector times a matrix, the
//! player's animation, the string setting, the form's flag 0x10, the occlusion plane's centre,
//! `Actor::GetAnimation`, `Actor::IsVisible` (`008b0190`, [`super::actor_reactions`]) and the
//! player's sleep test). The actor's slots 0x1d0, 0x22c and 0x1e4 are
//! made as typed calls when they hold the `Actor` bodies (`actor_frame`'s helpers); every other
//! slot is called through the slot, and every other callee by address, as the exe calls it. The
//! globals (the player, the model loader) are read
//! where the exe reads them.
//!
//! **Threads and floats.** `008b7100` runs where the path handlers run (main and the AI threads),
//! the reloads where the actors' updates run, so the family's row says both. The only float moved
//! is the actor's z angle in `008b7100`, loaded with `FLD` and stored as the z rotation's argument
//! (`004a0c90`), a signalling NaN quieted; the matrix products are the scene family's. The actor
//! values `008b7b70` asks come back in `ST0` and are compared with the exe's 0.0 double as its
//! `FCOMP`, `TEST AH, 0x44` and parity jumps compare them: equal and ordered.

use super::{actor_core_values, actor_frame, actor_packages, actor_reactions, movement, FAMILY};
use crate::{dispatch, extra_data, game_update, scene};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// The player.
const PLAYER: u32 = 0x011d_ea3c;
/// The default location (three floats) a move delta falls back to.
const DEFAULT_LOCATION: u32 = 0x011f_426c;
/// The exe's 0.0 as a double.
const ZERO_DOUBLE: u32 = 0x0101_2060;
/// The model loader, the string setting holding the first-person model's path and the list options
/// by object group index.
const MODEL_LOADER: u32 = 0x011c_3b3c;
const FIRST_PERSON_MODEL: u32 = 0x011c_dd78;
const LIST_OPTIONS: u32 = 0x0118_a838;
/// The path buffer's size (`MAX_PATH`).
const PATH_SIZE: u32 = 0x104;
/// The exe's path pieces: `\Locomotion\`, `Hurt\`, `Toddler\`, `IdleAnims`, the child, female and
/// male locomotion folders.
const LOCOMOTION: u32 = 0x0101_7114;
const HURT: u32 = 0x0101_70f8;
const TODDLER: u32 = 0x0108_4f20;
const IDLE_ANIMS: u32 = 0x0101_70ec;
const CHILD_LOCOMOTION: u32 = 0x0108_4f0c;
const FEMALE_LOCOMOTION: u32 = 0x0108_4ef8;
const MALE_LOCOMOTION: u32 = 0x0108_4ee4;
/// The names a loaded sequence is searched for: `Child\` and `Female\` (with `Hurt\` and
/// `Toddler\` above).
const CHILD: u32 = 0x0108_4f34;
const FEMALE: u32 = 0x0108_4f2c;

fn player(e: &Engine) -> u32 {
    e.mem.u32(PLAYER)
}

fn copy3(e: &mut Engine, to: u32, from: u32) {
    for at in [0, 4, 8] {
        let word = e.mem.u32(from.wrapping_add(at));
        e.mem.set_u32(to.wrapping_add(at), word);
    }
}

fn process(e: &mut Engine, actor: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor))
}

// Typed from 008b7100
/// The actor's move delta into `out` (three floats; `thiscall`, `RET 4`) and whether it has one.
/// Without 3D (slot 0x1d0), not visible (`008b0190` with 7) or while the player sleeps or rests
/// (`0094df60`): the default location, false. Knocked (slot 0x230) or in its life state (slot
/// 0x22c with 0): the bip transform (`00c821b0` of `0043fcd0`, flagged when slot 0x22c is false)
/// turned by the z rotation of the actor's z angle (`004a0c90`, `004b3ae0`), true. Otherwise the
/// default location when the process's character controller (slot 0x28c) has a ready state at
/// +0x410 (`008b7320`) or the actor has no animation (slot 0x1e4), else the animation's delta
/// (`00494390`, its two flags by the form's flag 0x10, `0050d4a0`); true.
pub fn move_delta(e: &mut Engine, this: Ptr, out: Ptr) -> bool {
    let actor = this.addr();
    let out = out.addr();
    if actor_frame::reference_3d(e, actor) == 0
        || !typed_call!(
            FAMILY,
            0x008b_0190,
            actor_reactions::is_visible(e, Ptr::new(actor), 7)
        )
        || typed_call!(
            FAMILY,
            0x0094_df60,
            movement::is_sleeping_or_resting(e, Ptr::new(player(e)))
        )
    {
        copy3(e, out, DEFAULT_LOCATION);
        return false;
    }
    if e.vcall(actor, 0x230, &[]).bool() || actor_frame::in_state(e, actor, false) {
        let flag = !actor_frame::in_state(e, actor, false);
        let root = typed_call!(
            dispatch::FAMILY,
            0x0043_fcd0,
            dispatch::scene::reference_3d(e, this)
        )
        .addr();
        e.call(0x00c8_21b0, &args![root, out, flag]);
        let angles = typed_call!(
            extra_data::FAMILY,
            0x0043_0830,
            extra_data::objects::angles_of(e, actor)
        );
        let angle = x87_quiet_bits(e.mem.u32(angles.wrapping_add(8)));
        e.with_stack(0x40, |e, scratch| {
            let rotation = scratch.addr();
            let result = rotation.wrapping_add(0x30);
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, rotation));
            e.call(0x004a_0c90, &args![rotation, angle]);
            let rotated = typed_call!(
                scene::FAMILY,
                0x004b_3ae0,
                scene::maths::row_times(e, Ptr::new(result), Ptr::new(out), Ptr::new(rotation))
            )
            .addr();
            copy3(e, out, rotated);
        });
        return true;
    }
    let process = process(e, actor);
    let controller = e.vcall(process, 0x28c, &[]).u32();
    let state = if controller == 0 {
        0
    } else {
        controller.wrapping_add(0x410)
    };
    if state != 0
        && typed_call!(
            FAMILY,
            0x008b_7320,
            controller_state_ready(e, Ptr::new(state))
        )
    {
        copy3(e, out, DEFAULT_LOCATION);
        return true;
    }
    let animation = actor_frame::animation_of(e, actor);
    if animation == 0 {
        copy3(e, out, DEFAULT_LOCATION);
        return true;
    }
    if typed_call!(
        game_update::FAMILY,
        0x0050_d4a0,
        game_update::readers::flag_10(e, actor)
    ) {
        e.call(0x0049_4390, &args![animation, out, actor, 1u32, 0u32]);
    } else {
        e.call(0x0049_4390, &args![animation, out, actor, 0u32, 1u32]);
    }
    true
}

// Typed from 008b7320
/// A character controller state (`this`) is ready: its byte +0x69 is set and its word +0x6c is
/// not 0 (`AL`).
pub fn controller_state_ready(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u8(this.addr().wrapping_add(0x69)) != 0 && e.mem.u32(this.addr().wrapping_add(0x6c)) != 0
}

// Typed from 008b7360
/// Reloads the actor's locomotion lists (`008b73f0`; `thiscall(this, hurt, replacement)`, `RET 8`):
/// the player's for its animation and then for the first-person one with the first-person model's
/// path (`00464f30` of the string setting at `011cdd78`), another actor's for its own animation.
pub fn reload_locomotion(e: &mut Engine, this: Ptr, hurt: u8, replacement: u32) {
    reload(e, this.addr(), hurt, replacement);
}

/// `008b7360`'s body, which `008b78c0` has inlined.
fn reload(e: &mut Engine, actor: u32, hurt: u8, replacement: u32) {
    let this = Ptr::new(actor);
    if actor == player(e) {
        let animation = typed_call!(
            game_update::FAMILY,
            0x0095_0a60,
            game_update::player_steps::animation(e, player(e), 0)
        );
        typed_call!(
            FAMILY,
            0x008b_73f0,
            load_locomotion(e, this, hurt, animation, 0, replacement)
        );
        let setting = typed_call!(
            game_update::FAMILY,
            0x0040_3df0,
            game_update::readers::setting_string(e, FIRST_PERSON_MODEL)
        );
        let path = e.call(0x0046_4f30, &args![setting]).u32();
        let animation = typed_call!(
            game_update::FAMILY,
            0x0095_0a60,
            game_update::player_steps::animation(e, player(e), 1)
        );
        typed_call!(
            FAMILY,
            0x008b_73f0,
            load_locomotion(e, this, hurt, animation, path, replacement)
        );
    } else {
        let animation = typed_call!(FAMILY, 0x008b_70d0, actor_frame::actor_animation(e, this));
        typed_call!(
            FAMILY,
            0x008b_73f0,
            load_locomotion(e, this, hurt, animation, 0, replacement)
        );
    }
}

// Typed from 008b73f0
/// Loads the locomotion lists of the actor's model into `animation` (the actor's own, `008b70d0`,
/// when 0; nothing without one and without `replacement`; `thiscall`, `RET 0x10`): the path is
/// `model_path` (the reference's model, `005715d0`, when 0) in a `MAX_PATH` buffer, cut after its
/// last `'\'` (none: nothing more) and extended with `Locomotion\`, `Hurt\` (`hurt`) or `Toddler\`
/// (the player in the toddler state, `008397d0`, with a `model_path`) and `IdleAnims`. The model
/// loader builds the list (`00447330`, with the options 0xC for the player, or by the process's
/// object group (slot 0x148) or `008a6970` for a process of level 0 or 1) and it is installed.
/// Then, unless `hurt`, an actor with slot 0x390 gets the child, female or male list too (slot
/// 0x1a0 with 1, `0087f4c0`). The stack cookie is not modelled.
pub fn load_locomotion(
    e: &mut Engine,
    this: Ptr,
    hurt: u8,
    animation: u32,
    model_path: u32,
    replacement: u32,
) {
    let animation = if animation == 0 {
        typed_call!(FAMILY, 0x008b_70d0, actor_frame::actor_animation(e, this))
    } else {
        animation
    };
    if animation == 0 && replacement == 0 {
        return;
    }
    e.with_stack(PATH_SIZE, |e, buffer| {
        locomotion_lists(
            e,
            this.addr(),
            hurt,
            animation,
            model_path,
            replacement,
            buffer.addr(),
        );
    });
}

/// The list options of `00447330` for the first list: 0xC for the player; for a process of level
/// 0 or 1, the object group table's entry of its slot 0x148's group (`00446390`), else 1 when
/// `008a6970` says so; otherwise 0.
fn list_options(e: &mut Engine, actor: u32) -> u32 {
    if actor == player(e) {
        return 0xc;
    }
    if process(e, actor) == 0 {
        return 0;
    }
    let process_now = process(e, actor);
    let level = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process_now));
    if level > 1 {
        return 0;
    }
    let process_now = process(e, actor);
    if e.vcall(process_now, 0x148, &[]).u32() != 0 {
        let source = e.vcall(process_now, 0x148, &[]).u32();
        let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, source));
        let index = e.call(0x0044_6390, &args![form]).u32();
        e.mem.u32(LIST_OPTIONS.wrapping_add(index.wrapping_mul(4)))
    } else if typed_call!(
        FAMILY,
        0x008a_6970,
        actor_packages::is_weapon_out(e, Ptr::new(actor))
    ) != 0
    {
        1
    } else {
        0
    }
}

fn locomotion_lists(
    e: &mut Engine,
    actor: u32,
    hurt: u8,
    animation: u32,
    model_path: u32,
    replacement: u32,
    buffer: u32,
) {
    let source = if model_path != 0 {
        model_path
    } else {
        e.call(0x0057_15d0, &args![actor]).u32()
    };
    e.call(0x0040_6d30, &args![buffer, PATH_SIZE, source]);
    let slash = e.call(0x0040_ab30, &args![buffer, 0x5cu32]).u32();
    if slash == 0 {
        return;
    }
    let room = PATH_SIZE.wrapping_sub(slash.wrapping_sub(buffer));
    e.call(0x0040_6d30, &args![slash, room, LOCOMOTION]);
    if hurt != 0 {
        e.call(0x0040_6d50, &args![slash, room, HURT]);
    } else if actor == player(e) && e.call(0x0083_97d0, &args![player(e)]).bool() && model_path != 0
    {
        e.call(0x0040_6d50, &args![slash, room, TODDLER]);
    }
    e.call(0x0040_6d50, &args![slash, room, IDLE_ANIMS]);
    let options = list_options(e, actor);
    let loader = e.mem.u32(MODEL_LOADER);
    let list = e
        .call(0x0044_7330, &args![loader, buffer, 0u32, 1u32, options])
        .u32();
    if list == 0 {
        return;
    }
    install_list(e, list, animation, replacement, true);
    if hurt != 0 || e.vcall(actor, 0x390, &[]).u32() == 0 {
        return;
    }
    let folder = if e.vcall(actor, 0x1a0, &args![1u32]).bool() {
        CHILD_LOCOMOTION
    } else if (typed_call!(
        FAMILY,
        0x0087_f4c0,
        actor_core_values::base_sex(e, Ptr::new(actor))
    ) as u32)
        == 1
    {
        FEMALE_LOCOMOTION
    } else {
        MALE_LOCOMOTION
    };
    e.call(0x0040_6d30, &args![slash, room, folder]);
    e.call(0x0040_6d50, &args![slash, room, IDLE_ANIMS]);
    let loader = e.mem.u32(MODEL_LOADER);
    let list = e
        .call(0x0044_7330, &args![loader, buffer, 0u32, 0u32, 0u32])
        .u32();
    if list != 0 {
        install_list(e, list, animation, replacement, false);
    }
}

/// Installs a built list: without `replacement` into the animation (`004465f0`, after the old
/// list's cancel `00445430` for the first list), else into the replacement (`00446500` with its
/// `0043cc60`); the list is released afterwards (`004702f0` with 1).
fn install_list(e: &mut Engine, list: u32, animation: u32, replacement: u32, first: bool) {
    if replacement == 0 {
        if first {
            let loader = e.mem.u32(MODEL_LOADER);
            e.call(0x0044_5430, &args![loader, animation]);
        }
        let loader = e.mem.u32(MODEL_LOADER);
        e.call(
            0x0044_65f0,
            &args![loader, list, animation, 5u32, 0u32, 0u32],
        );
    } else {
        let head = e.call(0x0043_cc60, &args![replacement]).u32();
        let loader = e.mem.u32(MODEL_LOADER);
        e.call(0x0044_6500, &args![loader, list, head, replacement, 0u32]);
    }
    e.call(0x0047_02f0, &args![list, 1u32]);
}

// Typed from 008b78c0
/// Reloads the actor's locomotion lists (`008b7360`'s body, inlined, with no replacement;
/// `thiscall(this, force)`, `RET 4`) when the kinds the loaded sets name differ from the actor's
/// present state, or with `force`. For each of the actor's animations (the player's two,
/// `PlayerCharacter::GetAnimation`) the current sequence (`0049c390` of `00497280` with 3, its
/// slot 0x10 with -1) and its name (`0043b1b0` of `00413f40`) are needed, or nothing is done; the
/// names are searched (`00ec7750`) for `Hurt\`, `Toddler\`, `Child\` and `Female\`. The state:
/// hurt (`008b7b70`), the player's toddler state (`008397d0`), a child (slot 0x1a0 with 1, whose
/// female set then counts as found when it is female) and female (`0087f4c0` is 1).
pub fn refresh_locomotion(e: &mut Engine, this: Ptr, force: u8) {
    let actor = this.addr();
    let mut has_hurt = false;
    let mut has_female = false;
    let mut has_toddler = false;
    let mut has_child = false;
    let rounds = if actor == player(e) { 2 } else { 1 };
    for round in 0..rounds {
        let animation = if actor == player(e) {
            typed_call!(
                game_update::FAMILY,
                0x0095_0a60,
                game_update::player_steps::animation(e, player(e), u8::from(round == 1))
            )
        } else {
            typed_call!(FAMILY, 0x008b_70d0, actor_frame::actor_animation(e, this))
        };
        if animation == 0 || e.call(0x0049_7280, &args![animation]).u32() == 0 {
            return;
        }
        let (present, found) = e.with_stack(4, |e, slot| {
            let slot = slot.addr();
            e.mem.set_u32(slot, 0);
            let sequences = e.call(0x0049_7280, &args![animation]).u32();
            let present = e.call(0x0049_c390, &args![sequences, 3u32, slot]).bool();
            (present, e.mem.u32(slot))
        });
        if !present || found == 0 {
            return;
        }
        let sequence = e.vcall(found, 0x10, &args![u32::MAX]).u32();
        if sequence == 0 {
            return;
        }
        let holder = typed_call!(
            extra_data::FAMILY,
            0x0041_3f40,
            extra_data::records::plane_center(e, sequence)
        );
        if e.call(0x0043_b1b0, &args![holder]).u32() == 0 {
            return;
        }
        let holder = typed_call!(
            extra_data::FAMILY,
            0x0041_3f40,
            extra_data::records::plane_center(e, sequence)
        );
        let name = e.call(0x0043_b1b0, &args![holder]).u32();
        let contains =
            |e: &mut Engine, piece: u32| e.call(0x00ec_7750, &args![name, piece]).u32() != 0;
        has_hurt |= contains(e, HURT);
        has_toddler |= contains(e, TODDLER);
        has_child |= contains(e, CHILD);
        has_female |= contains(e, FEMALE);
    }
    let hurt = u8::from(typed_call!(FAMILY, 0x008b_7b70, is_hurt(e, this)));
    let female = (typed_call!(
        FAMILY,
        0x0087_f4c0,
        actor_core_values::base_sex(e, Ptr::new(actor))
    ) as u32)
        == 1;
    let toddler = if actor == player(e) {
        e.call(0x0083_97d0, &args![player(e)]).u8()
    } else {
        0
    };
    let child = e.vcall(actor, 0x1a0, &args![1u32]).u8();
    if child != 0 {
        has_female = female;
    }
    if force == 0
        && child == u8::from(has_child)
        && toddler == u8::from(has_toddler)
        && hurt == u8::from(has_hurt)
        && has_female == female
    {
        return;
    }
    reload(e, actor, hurt, 0);
}

// Typed from 008b7b70
/// Whether the actor is hurt (`AL`): the magic target's (+0xa4) actor value 0x1d or 0x1e (slot
/// 0xc) is 0.0, and 0x48 is 0.0; each compared as the exe's `FCOMP` with its 0.0 double and
/// `TEST AH, 0x44`: equal and ordered.
pub fn is_hurt(e: &mut Engine, this: Ptr) -> bool {
    let zero = f64::from_bits(e.mem.u64(ZERO_DOUBLE));
    let target = this.addr().wrapping_add(0xa4);
    let value = |e: &mut Engine, kind: u32| e.vcall(target, 0xc, &args![kind]).f64();
    if value(e, 0x1d) != zero && value(e, 0x1e) != zero {
        return false;
    }
    value(e, 0x48) == zero
}
