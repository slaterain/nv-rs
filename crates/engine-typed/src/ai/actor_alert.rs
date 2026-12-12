//! `Actor` (the Xbox PDB's source unit of that name, in `fallout/ai`, part 4, `008a50d0` to `008a6290`):
//! the alert, the havok weapon, the weapon's position and the per-frame speech update, with the
//! small bodies between them.
//!
//! - The vector bodies the combat code asks: a float into lane 3 (`008a50d0`) and the copy of a
//!   vector's x, y and z (`008a5110`, and `008a50f0`, which forwards to it); a global word
//!   (`008a5190`).
//! - The process's slots 0x770 to 0x784 asked through `008d8520` (`008a51a0` to `008a5300`), and
//!   `Actor::SetAlert` and `Actor::GetAlert` (slots 0x320 and 0x31c of the process at +0x68).
//! - `Actor::GetWeaponPosition` (`008a5340`): the weapon node's transform, made relative to the
//!   actor's 3D unless the world one is asked for, applied to `(0, reach, 0)`.
//! - The per-frame speech and movement update (`008a5580`): the speech the speaker starts or
//!   queues, the rotation towards the player and the move step for an idle actor with a mover, the
//!   bone level of detail, the face's mood from the emotion and the special idle's restart; with
//!   the face's fade reset (`008a5530`) and the emotion byte's setter (`008a5cf0`).
//! - The per-frame update with the frame time (`008a5d10`): the bone level of detail, the
//!   animation's slots, the ragdoll, the queued scene graph and the cell.
//! - `Actor::SetHavokWeapon` and its overload (`008a5eb0`, `008a5f20`): the weapon's physics object
//!   made or updated, or the task queue told on a thread that has to be treated specially.
//! - The package tests: the current package's type 0x18 (`008a6170`), `Actor::IsAlarmed`
//!   (`008a61b0`), the waiting test against the package types' procedure table (`008a6210`) and
//!   the package's flag 0x10000 (`008a6290`).
//!
//! **Native.** Between these and the AI family's other functions the calls are typed calls; the
//! other families' typed functions are typed calls too (the leaves, the dispatch family's vector,
//! transform and scene bodies, the AI queries' package type, current package, byte +0x104 and
//! parent cell, the extra data's sound handle and angles, the pathing family's point subtraction,
//! world space and `abs`, the queued scene graph). Every slot is called through the slot, and every
//! other callee by address, as the exe calls it.
//!
//! **Threads and floats.** The speech update and the frame update run on the AI threads (the
//! process lists' passes) and on main, so the family's row says both. One float is computed: the
//! angle between the player's direction and the actor's heading in `008a5580`, one `FSUB` of two
//! floats stored as a float (`x87_sub` at the running thread's precision, which gives the exe's
//! float at either precision). The other floats are moved: each `FLD`/`FSTP` pair of the exe
//! quiets a signalling NaN (`x87_quiet_bits`), a float result is stored as `FSTP` stores it, and
//! the angle's size is compared with the exe's double as `FCOMP` compares it.

use super::{
    actor_frame, actor_life_state, actor_mover, actor_p2_frame, actor_p2_items, actor_p3,
    actor_update, mobile_object, movement, word_as, FAMILY,
};
use crate::{ai_queries, dispatch, extra_data, pathing};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_load32, x87_m32, x87_quiet_bits, x87_store32, x87_sub};
use engine_core::{args, typed_call, Engine};

/// The player.
const PLAYER: u32 = 0x011d_ea3c;
/// The actor `008a5580` is speaking for.
const SPEAKING_ACTOR: u32 = 0x011d_f680;
/// The exe's constants: the face's fade (`0.75`, a float), one degree in radians (a double), pi
/// and -pi (floats), the zero point (three words) and the pointer to the name `"Weapon"`.
const FACE_FADE: u32 = 0x0101_6264;
const ONE_DEGREE: u32 = 0x0102_3128;
const PI: u32 = 0x0102_b3c8;
const MINUS_PI: u32 = 0x0106_b648;
const ZERO_POINT: u32 = 0x011f_426c;
const WEAPON_NODE_NAME: u32 = 0x0118_8b78;
/// The package types' procedure tables (a table of pointers to tables of words).
const PACKAGE_TYPE_TABLE: u32 = 0x011a_3ff0;
/// The cache `008a5f20` looks a collision object up in.
const COLLISION_CACHE: u32 = 0x0126_817c;
/// The sound callbacks `008a5580` registers.
const QUEUED_DONE: u32 = 0x0093_5cc0;
const SPEECH_STARTED: u32 = 0x0093_5f00;
const SPEECH_DONE: u32 = 0x008b_c590;
/// Actor fields: the process (+0x68), `bSpeakingDone` (+0x7c), `bTalkingToPlayer` (+0x7d),
/// `bSoundFileDone` (+0x7f), `bVoiceFileDone` (+0x80), `bUseEmotion` (+0x86), the actor value
/// owner (+0xa4), the ragdoll controller (+0xac), `ePersuasionEmotion` (+0xb4) and the mover
/// (+0x190).
const PROCESS: u32 = 0x68;
const SPEAKING_DONE: u32 = 0x7c;
const TALKING_TO_PLAYER: u32 = 0x7d;
const SOUND_FILE_DONE: u32 = 0x7f;
const VOICE_FILE_DONE: u32 = 0x80;
const USE_EMOTION: u32 = 0x86;
const VALUE_OWNER: u32 = 0xa4;
const RAGDOLL: u32 = 0xac;
const EMOTION: u32 = 0xb4;
const MOVER: u32 = 0x190;
/// The special idle package's actor (+0x94).
const IDLE_ACTOR: u32 = 0x94;

/// The actor's process (its word +0x68, read afresh where the exe reads it).
fn process_of(e: &Engine, actor: u32) -> u32 {
    e.mem.u32(actor.wrapping_add(PROCESS))
}

/// The actor's process through `008d8520`.
fn actor_process(e: &mut Engine, actor: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor))
}

/// A form's id (`0084e3a0`, its word +0xc).
fn form_id(e: &mut Engine, form: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form))
}

/// A package's type (`0041ca90`).
fn package_type(e: &mut Engine, package: u32) -> i32 {
    typed_call!(
        ai_queries::FAMILY,
        0x0041_ca90,
        ai_queries::queries::package_type(e, package)
    )
}

/// Copies `count` words from `from` to `to`, one at a time (`REP MOVSD`, the exe's three loads and
/// stores).
fn copy_words(e: &mut Engine, to: u32, from: u32, count: u32) {
    for i in 0..count {
        let word = e.mem.u32(from.wrapping_add(4 * i));
        e.mem.set_u32(to.wrapping_add(4 * i), word);
    }
}

/// The process's slot `slot` with `words` when `008d8520` answers a process (asked once for the
/// test and again for the call, as the exe asks it).
fn process_slot(e: &mut Engine, this: Ptr, slot: u32, words: &[u32]) -> Option<u32> {
    if actor_process(e, this.addr()) == 0 {
        return None;
    }
    let process = actor_process(e, this.addr());
    Some(e.vcall(process, slot, words).u32())
}

// ---- The vector bodies and a global -------------------------------------------------------------

// Typed from 008a50d0
/// `value` stored in lane 3 of the vector at `this` (`00560d30`'s address of the lane; `FLD` and
/// `FSTP`, a signalling NaN quieted; `thiscall`, `RET 4`).
pub fn set_lane_3(e: &mut Engine, this: Ptr, value: f32) {
    let lane = typed_call!(
        dispatch::FAMILY,
        0x0056_0d30,
        dispatch::math::lane(e, this, 3)
    );
    e.mem.set_u32(lane.addr(), x87_quiet_bits(value.to_bits()));
}

// Typed from 008a50f0
/// [`copy_xyz`] (`thiscall`, `RET 4`).
pub fn copy_xyz_from(e: &mut Engine, this: Ptr, source: Ptr) {
    typed_call!(FAMILY, 0x008a_5110, copy_xyz(e, this, source));
}

// Typed from 008a5110
/// The x, y and z of the 16-byte vector at `source` copied over `this`'s, its fourth word kept
/// (`thiscall`, `RET 4`): the exe's aligned loads, `UNPCKHPS`, `SHUFPS 0xc4` and one 16-byte
/// store move the words bit for bit.
pub fn copy_xyz(e: &mut Engine, this: Ptr, source: Ptr) {
    let words = [0u32, 4, 8].map(|at| e.mem.u32(source.addr().wrapping_add(at)));
    for (at, word) in [0u32, 4, 8].into_iter().zip(words) {
        e.mem.set_u32(this.addr().wrapping_add(at), word);
    }
}

// Typed from 008a5190
/// The global word `011c6254`.
pub fn global_11c6254(e: &mut Engine) -> u32 {
    e.mem.u32(0x011c_6254)
}

// ---- The process's slots ------------------------------------------------------------------------

// Typed from 008a51a0
/// The process's slot 0x77c, 0 without a process (`008d8520` asked twice).
pub fn process_slot_77c(e: &mut Engine, this: Ptr) -> u32 {
    process_slot(e, this, 0x77c, &[]).unwrap_or(0)
}

// Typed from 008a51f0
/// The process's slot 0x780 with `value`, when there is a process (`thiscall`, `RET 4`).
pub fn process_slot_780(e: &mut Engine, this: Ptr, value: u32) {
    process_slot(e, this, 0x780, &[value]);
}

// Typed from 008a5230
/// The process's slot 0x784, when there is a process.
pub fn process_slot_784(e: &mut Engine, this: Ptr) {
    process_slot(e, this, 0x784, &[]);
}

// Typed from 008a5270
/// The process's slot 0x770, 0 without a process.
pub fn process_slot_770(e: &mut Engine, this: Ptr) -> u32 {
    process_slot(e, this, 0x770, &[]).unwrap_or(0)
}

// Typed from 008a52c0
/// The process's slot 0x774 with `value`, when there is a process (`thiscall`, `RET 4`).
pub fn process_slot_774(e: &mut Engine, this: Ptr, value: u32) {
    process_slot(e, this, 0x774, &[value]);
}

// Typed from 008a5300
/// The process's slot 0x778, when there is a process.
pub fn process_slot_778(e: &mut Engine, this: Ptr) {
    process_slot(e, this, 0x778, &[]);
}

// Typed from 008a5e40
/// `Actor::SetAlert` (Xbox PDB): the process's (+0x68) slot 0x320 with the byte `alert`, when
/// there is a process (`thiscall`, `RET 4`).
pub fn set_alert(e: &mut Engine, this: Ptr, alert: u8) {
    let actor = this.addr();
    if process_of(e, actor) == 0 {
        return;
    }
    e.vcall(process_of(e, actor), 0x320, &[u32::from(alert)]);
}

// Typed from 008a5e80
/// `Actor::GetAlert` (Xbox PDB): the process's (+0x68) slot 0x31c (`AL`), false without a process.
pub fn get_alert(e: &mut Engine, this: Ptr) -> u8 {
    let actor = this.addr();
    if process_of(e, actor) == 0 {
        return 0;
    }
    e.vcall(process_of(e, actor), 0x31c, &[]).u8()
}

// ---- The weapon's position ----------------------------------------------------------------------

// Typed from 008a5340
/// `Actor::GetWeaponPosition` (Xbox PDB; `thiscall`, `RET 8`): into `result` the point
/// `(0, reach, 0)` transformed (`00524c40`) by the weapon node's world transform (`00461130`, 13
/// words), first multiplied by the inverse of the actor's 3D's transform when `keep_world` is 0
/// (`00476a80`, `004b4880`, `0062c250`); returns `result`. `reach` is the current weapon's
/// (the process's slot 0x148, its form +8, `006447f0` and `006463e0`), 0 without one. The node is
/// the process's slot 0x190 for the actor's slot 0x1e8, or without a process the `"Weapon"` node
/// under the 3D (`004aae30`). Without a 3D (the actor's slot 0x1d0) or a node, `result` is the
/// zero point (`011f426c`).
///
/// The working values are in one stack block, as the translation lays them out: the transform at
/// +0, the inverse at +0x34, the product at +0x68, the point at +0x9c and the output at +0xa8.
pub fn weapon_position(e: &mut Engine, this: Ptr, result: Ptr, keep_world: u8) -> Ptr {
    let actor = this.addr();
    let root = e.vcall(actor, 0x1d0, &[]).u32();
    if root == 0 {
        copy_words(e, result.addr(), ZERO_POINT, 3);
        return result;
    }
    let weapon = e.vcall(process_of(e, actor), 0x148, &[]).u32();
    let reach = if weapon != 0 {
        let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, weapon));
        let base = e.call(0x0064_47f0, &args![form]).f32();
        e.call(0x0064_63e0, &args![base]).f32()
    } else {
        0.0
    };
    let node = if process_of(e, actor) != 0 {
        let biped = e.vcall(actor, 0x1e8, &[]).u32();
        e.vcall(process_of(e, actor), 0x190, &[biped]).u32()
    } else {
        let name = e.mem.u32(WEAPON_NODE_NAME);
        e.call(0x004a_ae30, &args![root, name]).u32()
    };
    if node == 0 {
        copy_words(e, result.addr(), ZERO_POINT, 3);
        return result;
    }
    e.with_stack(0xb8, |e, block| {
        let transform = block.addr();
        let inverse = transform + 0x34;
        let product = transform + 0x68;
        let point = transform + 0x9c;
        let output = transform + 0xa8;
        let node_transform = e.call(0x0046_1130, &args![node]).u32();
        copy_words(e, transform, node_transform, 13);
        if keep_world == 0 {
            typed_call!(
                dispatch::FAMILY,
                0x0047_6a80,
                dispatch::math::transform_new(e, Ptr::new(inverse))
            );
            let root_transform = e.call(0x0046_1130, &args![root]).u32();
            typed_call!(
                dispatch::FAMILY,
                0x004b_4880,
                dispatch::math::invert_non_uniform(e, Ptr::new(root_transform), Ptr::new(inverse))
            );
            let combined = typed_call!(
                dispatch::FAMILY,
                0x0062_c250,
                dispatch::math::compose(
                    e,
                    Ptr::new(inverse),
                    Ptr::new(product),
                    Ptr::new(transform)
                )
            );
            copy_words(e, transform, combined.addr(), 13);
        }
        let made = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, point, 0.0f32, reach, 0.0f32)
        );
        e.call(0x0052_4c40, &args![transform, output, made]);
        copy_words(e, result.addr(), output, 3);
    });
    result
}

// ---- The face and the speech update -------------------------------------------------------------

// Typed from 008a5530
/// The face animation data's (`008adcb0`) slot 0xb4 with `(fade, 0, 1, 1, 1, 0)`, `fade` the
/// exe's float at `01016264` (`FLD`/`FSTP`), when the actor has face animation data.
pub fn face_fade(e: &mut Engine, this: Ptr) {
    let face = typed_call!(
        FAMILY,
        0x008a_dcb0,
        actor_life_state::face_animation_data(e, this)
    );
    if face == 0 {
        return;
    }
    let fade = x87_quiet_bits(e.mem.u32(FACE_FADE));
    e.vcall(face, 0xb4, &[fade, 0, 1, 1, 1, 0]);
}

/// The face's mood from the dialogue, shared by the branches of `008a5580`: unless the process says
/// it is busy (its slot 0x2e8, the whole word) or the interface is not in a dialogue (`007050d0`),
/// the actor value owner's (+0xa4) slot 8 (`GetActorValue`, `RET 4`) with 4, handed to the face's
/// slot 0x11c with the 0 the exe pushed before the 4 (`008a5acf`): the face's slot takes two words.
fn face_mood_from_dialogue(e: &mut Engine, actor: u32, face: u32) {
    if actor_process(e, actor) != 0 {
        let process = actor_process(e, actor);
        if e.vcall(process, 0x2e8, &[]).u32() != 0 {
            return;
        }
    }
    if !e.call(0x0070_50d0, &[]).bool() {
        return;
    }
    let value = e.vcall(actor.wrapping_add(VALUE_OWNER), 8, &[4]).u32();
    e.vcall(face, 0x11c, &[value, 0]);
}

/// The face's slot 0xb4 with `(0.0, 1, 0, 0, 0, 0)` (`FLDZ`/`FSTP`).
fn face_reset(e: &mut Engine, face: u32) {
    e.vcall(face, 0xb4, &[0, 1, 0, 0, 0, 0]);
}

/// The face's mood for the emotion 8: from the dialogue when `005b7470` answers, else the reset.
fn face_for_emotion_8(e: &mut Engine, actor: u32, face: u32) {
    if e.call(0x005b_7470, &[]).bool() {
        face_mood_from_dialogue(e, actor, face);
    } else {
        face_reset(e, face);
    }
}

/// The speech `008a5580` starts when the speaker's sound file is done: the actor's slot 0x284
/// with the speaker's name (`00460140`, its word +0), the sound handle, the speaker's base form,
/// id, owner form (`004048e0`), word +0x18 and world space (`00441110`), the player and
/// `(1, 1, 0, 1, 1)`; the completion callbacks registered (`00adc050`, `00adbfd0`) when `notify`
/// is set, `bVoiceFileDone` cleared and the speech's length handed to the process's slot 0x318.
fn start_speech(e: &mut Engine, actor: u32, speaker: u32, handle: u32, notify: u8) {
    let player = e.mem.u32(PLAYER);
    let world_space = typed_call!(
        pathing::FAMILY,
        0x0044_1110,
        pathing::location::world_space(e, Ptr::new(speaker))
    );
    let word_18 = typed_call!(
        FAMILY,
        0x0096_11e0,
        actor_frame::word_at_18(e, Ptr::new(speaker))
    );
    let same = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, speaker));
    let owner_form = e.call(0x0040_48e0, &args![same]).u32();
    let speaker_id = form_id(e, speaker);
    let base = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, speaker));
    let name_field = typed_call!(
        dispatch::FAMILY,
        0x0046_0140,
        dispatch::refs::at_10(e, Ptr::new(speaker))
    );
    let name = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, name_field));
    let length = e
        .vcall(
            actor,
            0x284,
            &[
                name,
                handle,
                base,
                speaker_id,
                owner_form,
                word_18,
                world_space,
                player,
                1,
                1,
                0,
                1,
                1,
            ],
        )
        .f32();
    let manager = e.call(0x00ad_9060, &[]).u32();
    if notify != 0 {
        let id = form_id(e, actor);
        let sound = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, handle));
        e.call(0x00ad_c050, &args![manager, sound, SPEECH_STARTED, id]);
        let id = form_id(e, actor);
        let sound = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, handle));
        e.call(0x00ad_bfd0, &args![manager, sound, SPEECH_DONE, id]);
    }
    e.mem.set_u8(actor.wrapping_add(VOICE_FILE_DONE), 0);
    let process = actor_process(e, actor);
    e.vcall(process, 0x318, &[x87_quiet_bits(length.to_bits())]);
}

/// The rotation `008a5580` requests for an idle actor whose mover is not rotating: the angle of
/// the player's position less the actor's (slot 0x1f4 of each, `00439ef0`, `004b13c0`) less the
/// actor's heading (its angles' z, `00430830`), brought into [-pi, pi]
/// (`004e44f0` on the stored float); when its size (`00408840`) is above one degree,
/// `ActorMover::RequestRotateActor` (`009dce20`) towards the player's position.
fn rotate_to_player(e: &mut Engine, actor: u32, offset: u32, wrapped: u32) {
    let own = e.vcall(actor, 0x1f4, &[]).u32();
    let player_position = e.vcall(e.mem.u32(PLAYER), 0x1f4, &[]).u32();
    typed_call!(
        pathing::FAMILY,
        0x0043_9ef0,
        pathing::point::subtract(
            e,
            Ptr::new(player_position),
            Ptr::new(offset),
            Ptr::new(own)
        )
    );
    let direction = e.call(0x004b_13c0, &args![offset]).f32();
    let angles = typed_call!(
        extra_data::FAMILY,
        0x0043_0830,
        extra_data::objects::angles_of(e, actor)
    );
    let heading = e.mem.u32(angles.wrapping_add(8));
    let angle = x87_store32(x87_sub(x87_load32(direction.to_bits()), x87_m32(heading)));
    e.mem.set_u32(wrapped, angle);
    let high = x87_quiet_bits(e.mem.u32(PI));
    let low = x87_quiet_bits(e.mem.u32(MINUS_PI));
    e.call(0x004e_44f0, &[wrapped, low, high]);
    let wrapped_angle = f32::from_bits(x87_quiet_bits(e.mem.u32(wrapped)));
    let size = typed_call!(
        pathing::FAMILY,
        0x0040_8840,
        pathing::point::abs(e, wrapped_angle)
    );
    if f64::from(size) > f64::from_bits(e.mem.u64(ONE_DEGREE)) {
        let position = e.vcall(e.mem.u32(PLAYER), 0x1f4, &[]).u32();
        let [x, y, z] = [0u32, 4, 8].map(|at| e.mem.u32(position.wrapping_add(at)));
        let mover = e.mem.u32(actor.wrapping_add(MOVER));
        typed_call!(
            FAMILY,
            0x009d_ce20,
            actor_mover::request_rotate_to_point(
                e,
                Ptr::new(mover),
                word_as(x),
                word_as(y),
                word_as(z),
                0u8
            )
        );
    }
}

/// The bone level of detail of a process at level 0 (its word +0x28, `0045cd60`): the process's
/// controller (`0089d620`), when its word +0x34 (`005f36f0`) is set, told 0 (`00c52960`).
fn relax_bone_lod(e: &mut Engine, process: u32) {
    let bone = typed_call!(
        FAMILY,
        0x0089_d620,
        actor_p3::fn_0089d620(e, Ptr::new(process))
    );
    if bone != 0 && typed_call!(FAMILY, 0x005f_36f0, movement::word_at_34(e, Ptr::new(bone))) != 0 {
        e.call(0x00c5_2960, &args![bone, 0u32]);
    }
}

// Typed from 008a5580
/// The actor's per-frame speech and movement update (`thiscall`, `RET 0xc`; the map has no name
/// for it): `delta` the frame time, `speaker` the reference the actor speaks for (or null) and
/// `notify` whether the completion callbacks are registered.
///
/// - Nothing without an animation (the actor's slot 0x1e4). The process's (`008d8520`) slot 0x22c
///   is asked first: a package of type 0x1c is the special idle.
/// - With a speaker, a process and `bSpeakingDone`: the sound handle made (`0041a250`), the actor
///   recorded in `011df680` and `bTalkingToPlayer` set. A speaker with a save form (`007af430`)
///   queues that form's sound (`00933150`) with its callback (`00adbfd0`), clearing
///   `bSoundFileDone` and `bSpeakingDone`; the emotion byte is set from `00543c30`; with the sound
///   file done (and nothing queued), the speech starts ([`start_speech`]).
/// - The ragdoll controller told (`00c748b0`). For an actor with a mover, not in the state of its
///   slot 0x214 and not dead (`00493bb0`): the rotation towards the player while the mover is not
///   rotating (`009ddb50`, [`rotate_to_player`]), then the move step (slot 0x348) with the mover's
///   flag (`009c9900`) raised around it. Then the actor's slot 0x140.
/// - The bone level of detail; the process's sound (slot 0x48c into a handle, `00ad8930`): when it
///   is not playing, the special idle's actor cleared and the face's mood set from the emotion (8:
///   the dialogue's or the reset; 1 and 5: moods 6 and 5); when it is, the emotion 8's again.
/// - The special idle's actor set to this actor when the speech was claimed, and the idle restarted
///   (the process's slot 0x44) when the animation is done (`004985f0`) and the process's slot 0x718
///   answers 0.
///
/// The two sound handles, the process's sound and the points are one heap block, as the
/// translation lays them out: the handle at +0, the queued sound at +0x10, the process's sound at
/// +0x20, the offset at +0x30 and the wrapped angle at +0x3c. The handles' ends call the empty
/// `00483710`, which is done in place: nothing.
pub fn speech_update(e: &mut Engine, this: Ptr, delta: f32, speaker: Ptr, notify: u8) {
    let actor = this.addr();
    let speaker = speaker.addr();
    let animation = e.vcall(actor, 0x1e4, &[]).u32();
    let process = actor_process(e, actor);
    let package = e.vcall(process, 0x22c, &[]).u32();
    let special_idle = if package != 0 && package_type(e, package) == 0x1c {
        package
    } else {
        0
    };
    if animation == 0 {
        return;
    }
    let scratch = e.mem.alloc(0x40);
    let handle = scratch;
    let queued = scratch + 0x10;
    let sound_state = scratch + 0x20;
    let mut speech_claimed = false;
    if speaker != 0
        && actor_process(e, actor) != 0
        && e.mem.u8(actor.wrapping_add(SPEAKING_DONE)) != 0
    {
        typed_call!(
            extra_data::FAMILY,
            0x0041_a250,
            extra_data::access::sound_handle_init(e, handle)
        );
        speech_claimed = true;
        e.mem.set_u32(SPEAKING_ACTOR, actor);
        e.mem.set_u8(actor.wrapping_add(TALKING_TO_PLAYER), 1);
        let mut speaking = true;
        if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, speaker)) != 0 {
            let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, speaker));
            let id = form_id(e, form);
            typed_call!(
                FAMILY,
                0x0093_3150,
                mobile_object::play_sound_id(
                    e,
                    Ptr::new(actor),
                    word_as(queued),
                    id,
                    0u8,
                    0x102u32,
                    1u32
                )
            );
            let manager = e.call(0x00ad_9060, &[]).u32();
            let own_id = form_id(e, actor);
            let sound = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, queued));
            e.call(0x00ad_bfd0, &args![manager, sound, QUEUED_DONE, own_id]);
            e.mem.set_u8(actor.wrapping_add(SOUND_FILE_DONE), 0);
            speaking = false;
            e.mem.set_u8(actor.wrapping_add(SPEAKING_DONE), 0);
        }
        let flag = e.call(0x0054_3c30, &args![speaker]).u8();
        typed_call!(FAMILY, 0x008a_5cf0, set_use_emotion(e, this, flag));
        if speaking && e.mem.u8(actor.wrapping_add(SOUND_FILE_DONE)) != 0 {
            start_speech(e, actor, speaker, handle, notify);
        }
    }

    let ragdoll = e.mem.u32(actor.wrapping_add(RAGDOLL));
    if ragdoll != 0 {
        e.call(0x00c7_48b0, &args![ragdoll]);
    }

    if e.mem.u32(actor.wrapping_add(MOVER)) != 0
        && e.vcall(actor, 0x214, &[]).u32() == 0
        && typed_call!(
            ai_queries::FAMILY,
            0x0049_3bb0,
            ai_queries::queries::byte_at_104(e, actor)
        ) == 0
    {
        let mover = e.mem.u32(actor.wrapping_add(MOVER));
        if !typed_call!(
            FAMILY,
            0x009d_db50,
            actor_mover::is_rotating(e, Ptr::new(mover))
        ) {
            rotate_to_player(e, actor, scratch + 0x30, scratch + 0x3c);
        }
        let mover = e.mem.u32(actor.wrapping_add(MOVER));
        e.call(0x009c_9900, &args![mover, 1u32]);
        e.vcall(actor, 0x348, &[x87_quiet_bits(delta.to_bits()), 0]);
        let mover = e.mem.u32(actor.wrapping_add(MOVER));
        e.call(0x009c_9900, &args![mover, 0u32]);
    }

    e.vcall(actor, 0x140, &[]);

    if actor_process(e, actor) != 0 {
        let process = actor_process(e, actor);
        if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) == 0 {
            let process = actor_process(e, actor);
            relax_bone_lod(e, process);
        }
    }

    if actor_process(e, actor) != 0 {
        let process = actor_process(e, actor);
        e.vcall(process, 0x48c, &[sound_state, 0]);
        let face = typed_call!(
            FAMILY,
            0x008a_dcb0,
            actor_life_state::face_animation_data(e, Ptr::new(actor))
        );
        if !e.call(0x00ad_8930, &args![sound_state]).bool() {
            if special_idle != 0 && e.mem.u32(special_idle.wrapping_add(IDLE_ACTOR)) != 0 {
                e.mem.set_u32(special_idle.wrapping_add(IDLE_ACTOR), 0);
            }
            if face != 0 {
                match e.mem.u32(actor.wrapping_add(EMOTION)) {
                    8 => face_for_emotion_8(e, actor, face),
                    1 => {
                        e.vcall(face, 0x11c, &[6, 0]);
                    }
                    5 => {
                        e.vcall(face, 0x11c, &[5, 0]);
                    }
                    _ => {}
                }
            }
        } else if face != 0 && e.mem.u32(actor.wrapping_add(EMOTION)) == 8 {
            let face = typed_call!(
                FAMILY,
                0x008a_dcb0,
                actor_life_state::face_animation_data(e, Ptr::new(actor))
            );
            if face != 0 {
                face_for_emotion_8(e, actor, face);
            }
        }
    }

    if speech_claimed && special_idle != 0 {
        e.mem.set_u32(special_idle.wrapping_add(IDLE_ACTOR), actor);
    }
    if special_idle != 0 && e.call(0x0049_85f0, &args![animation]).bool() {
        let process = actor_process(e, actor);
        if e.vcall(process, 0x718, &[]).u32() == 0 {
            let process = actor_process(e, actor);
            e.vcall(process, 0x44, &[actor, 0, 2, 1, 0, 1]);
        }
    }
    e.mem.free(scratch);
}

// Typed from 008a5cf0
/// `bUseEmotion` (+0x86) set (`thiscall`, `RET 4`).
pub fn set_use_emotion(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr().wrapping_add(USE_EMOTION), value);
}

// Typed from 008a5d10
/// A per-frame update of the actor with the frame time `delta` (`thiscall`, `RET 4`): the
/// process's (`008d8520`) slot 0x22c and its package's type asked (and not used), the animation
/// (slot 0x1e4) taken; the bone level of detail of a process at level 0; the actor's slots 0x268
/// (`delta`) and 0x350; the ragdoll's step (`00888970`) when there is a ragdoll controller; the
/// animation's queued scene graph (`00493930`); the slot 0x2f8 (`delta`), the parent cell's update
/// (`0054baf0`) and the slot 0x178.
pub fn frame_update(e: &mut Engine, this: Ptr, delta: f32) {
    let actor = this.addr();
    let process = actor_process(e, actor);
    let package = e.vcall(process, 0x22c, &[]).u32();
    if package != 0 {
        package_type(e, package);
    }
    let animation = e.vcall(actor, 0x1e4, &[]).u32();
    if process != 0 && typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) == 0 {
        relax_bone_lod(e, process);
    }
    let delta = x87_quiet_bits(delta.to_bits());
    e.vcall(actor, 0x268, &[delta]);
    e.vcall(actor, 0x350, &[]);
    if e.mem.u32(actor.wrapping_add(RAGDOLL)) != 0 {
        typed_call!(
            FAMILY,
            0x0088_8970,
            actor_p2_frame::ragdoll_face_step(e, Ptr::new(actor), 0u32)
        );
    }
    if animation != 0 {
        typed_call!(
            crate::animation::FAMILY,
            0x0049_3930,
            crate::animation::queued::update_queued_scenegraph(e, Ptr::new(animation))
        );
    }
    e.vcall(actor, 0x2f8, &[delta]);
    let cell = typed_call!(
        ai_queries::FAMILY,
        0x008d_6f30,
        ai_queries::queries::word_at_40(e, actor)
    );
    if cell != 0 {
        e.call(0x0054_baf0, &args![cell]);
    }
    e.vcall(actor, 0x178, &[]);
}

// ---- The havok weapon ---------------------------------------------------------------------------

// Typed from 008a5eb0
/// `Actor::SetHavokWeapon` (Xbox PDB): with a current weapon (`Actor::GetCurrentWeapon`),
/// [`set_havok_weapon_mode`] with 0 when the ragdoll controller answers `00552490`, else 1; its
/// answer, 0 without a weapon.
pub fn set_havok_weapon(e: &mut Engine, this: Ptr) -> u32 {
    let actor = this.addr();
    if typed_call!(FAMILY, 0x008a_1710, actor_update::current_weapon(e, this)) == 0 {
        return 0;
    }
    let ragdolled = e.mem.u32(actor.wrapping_add(RAGDOLL)) != 0 && {
        let ragdoll = e.mem.u32(actor.wrapping_add(RAGDOLL));
        e.call(0x0055_2490, &args![ragdoll]).bool()
    };
    typed_call!(
        FAMILY,
        0x008a_5f20,
        set_havok_weapon_mode(e, this, u8::from(!ragdolled))
    )
}

// Typed from 008a5f20
/// `Actor::SetHavokWeapon_ov2` (Xbox PDB; `thiscall`, `RET 4`): the physics object of the current
/// weapon made or updated; always 0.
///
/// - On a thread that has to be treated specially (`008c7aa0`) only the task queue
///   (`004537b0`) is told (`TaskQueueInterface::QueueActorSetHavokWeapon`, `0087b6b0`).
/// - Otherwise the actor's 3D (the player's `00950bb0` with 0, another's `0043fcd0`), the current
///   weapon and the weapon node (`004ade00` with `00891350`'s name) are needed. `keep` is set for
///   `mode` 0 when the actor's slots 0x22c (with 0) and 0x230 answer false, or when the ragdoll
///   controller answers `0089d690`. With the controller's word (`00931ed0`), the node's collision
///   object (`004b5260`) found in the cache (`00653270`) has its constraints updated
///   (`00c89050`, which takes its four pushed words only), or the weapon object is made
///   (`00c89540`) and, for `mode` 0, updated. The child rigid bodies are updated (`00c891c0`)
///   when there is a weapon object and the actor is in a state that needs it (`00437bd0`, the
///   slots 0x22c with 0, 0x2e8 and 0x230).
///
/// The controller's word is a 4-byte heap block, as the translation has it.
pub fn set_havok_weapon_mode(e: &mut Engine, this: Ptr, mode: u8) -> u32 {
    let actor = this.addr();
    if typed_call!(FAMILY, 0x008c_7aa0, actor_update::thread_is_special(e)) {
        let queue = typed_call!(FAMILY, 0x0045_37b0, actor_update::current_object(e));
        e.call(0x0087_b6b0, &args![queue, actor, mode]);
        return 0;
    }
    let root = if actor == e.mem.u32(PLAYER) {
        let player = e.mem.u32(PLAYER);
        typed_call!(
            FAMILY,
            0x0095_0bb0,
            actor_update::player_3d(e, Ptr::new(player), 0)
        )
    } else {
        typed_call!(
            dispatch::FAMILY,
            0x0043_fcd0,
            dispatch::scene::reference_3d(e, this)
        )
        .addr()
    };
    if root == 0 || typed_call!(FAMILY, 0x008a_1710, actor_update::current_weapon(e, this)) == 0 {
        return 0;
    }
    let name = typed_call!(FAMILY, 0x0089_1350, actor_p2_items::node_key(e));
    let node = e.call(0x004a_de00, &args![root, name]).u32();
    if node == 0 {
        return 0;
    }
    let keep = (mode == 0
        && e.vcall(actor, 0x22c, &[0]).u8() == 0
        && e.vcall(actor, 0x230, &[]).u8() == 0)
        || {
            let ragdoll = e.mem.u32(actor.wrapping_add(RAGDOLL));
            ragdoll != 0
                && typed_call!(
                    FAMILY,
                    0x0089_d690,
                    actor_p3::fn_0089d690(e, Ptr::new(ragdoll))
                ) != 0
        };
    let keep = u32::from(keep);
    let mode = u32::from(mode);
    let link = e.mem.alloc(4);
    typed_call!(
        FAMILY,
        0x0093_1ed0,
        movement::controller_word(e, this, link)
    );
    let link_value = e.mem.u32(link);
    let collision = e.call(0x004b_5260, &args![node]).u32();
    let found = if collision != 0 {
        typed_call!(
            dispatch::FAMILY,
            0x0065_3270,
            dispatch::scene::cast_if(e, COLLISION_CACHE, collision)
        )
    } else {
        0
    };
    let weapon_object = if found != 0 {
        e.call(0x00c8_9050, &[mode, link_value, root, keep]);
        found
    } else {
        let made = e.call(0x00c8_9540, &[link_value, root, node, keep]).u32();
        if made != 0 && mode == 0 {
            e.call(0x00c8_9050, &[mode, link_value, root, keep]);
        }
        made
    };
    e.mem.free(link);
    let needs_children = e.call(0x0043_7bd0, &args![actor]).bool()
        || e.vcall(actor, 0x22c, &[0]).u8() != 0
        || e.vcall(actor, 0x2e8, &[]).u8() != 0
        || e.vcall(actor, 0x230, &[]).u8() != 0;
    if weapon_object != 0 && needs_children {
        e.call(0x00c8_91c0, &args![weapon_object]);
    }
    0
}

// ---- The package tests --------------------------------------------------------------------------

// Typed from 008a6170
/// Whether the current package (`MobileObject::GetCurrentPackage`) has type 0x18 (`AL`).
pub fn package_is_18(e: &mut Engine, this: Ptr) -> bool {
    let package = typed_call!(
        ai_queries::FAMILY,
        0x0093_44a0,
        ai_queries::queries::current_package(e, this.addr())
    );
    package != 0 && package_type(e, package) == 0x18
}

// Typed from 008a61b0
/// `Actor::IsAlarmed` (Xbox PDB): whether the process's (+0x68) slot 0x22c answers a package of
/// type 0x15 (`AL`).
pub fn is_alarmed(e: &mut Engine, this: Ptr) -> bool {
    let actor = this.addr();
    let package = if process_of(e, actor) != 0 {
        e.vcall(process_of(e, actor), 0x22c, &[]).u32()
    } else {
        0
    };
    package != 0 && package_type(e, package) == 0x15
}

// Typed from 008a6210
/// Whether the actor waits in its current package (`AL`): the package has a procedure type
/// (`009611e0`, not -1) and either its flag 0x10000 ([`package_flag_10000`]) or the procedure of
/// the process's index (slot 0x280) in that type's table (`011a3ff0`) is 0xd. The type and the
/// index are asked before the flag, as the exe asks them.
pub fn is_waiting(e: &mut Engine, this: Ptr) -> bool {
    let package = typed_call!(
        ai_queries::FAMILY,
        0x0093_44a0,
        ai_queries::queries::current_package(e, this.addr())
    );
    if package == 0
        || typed_call!(
            FAMILY,
            0x0096_11e0,
            actor_frame::word_at_18(e, Ptr::new(package))
        ) == u32::MAX
    {
        return false;
    }
    let kind = typed_call!(
        FAMILY,
        0x0096_11e0,
        actor_frame::word_at_18(e, Ptr::new(package))
    );
    let process = actor_process(e, this.addr());
    let index = e.vcall(process, 0x280, &[]).u32();
    if typed_call!(
        FAMILY,
        0x008a_6290,
        package_flag_10000(e, Ptr::new(package))
    ) {
        return true;
    }
    let table = e
        .mem
        .u32(PACKAGE_TYPE_TABLE.wrapping_add(kind.wrapping_mul(4)));
    e.mem.u32(table.wrapping_add(index.wrapping_mul(4))) == 0xd
}

// Typed from 008a6290
/// Whether the package's flag word (+0x1c) has bit 0x10000 (`AL`).
pub fn package_flag_10000(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr().wrapping_add(0x1c)) & 0x10000 != 0
}
