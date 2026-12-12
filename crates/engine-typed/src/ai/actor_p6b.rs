//! `Actor` (its Xbox PDB source unit, part 6), its functions from `008bc590` to
//! `008bec20` (batch ai-012):
//!
//! - The tracked actor's reset (`008bc590`), the combat target test (`008bc700`), the extra data
//!   list's run-once package and followers (`008bc750`, `008bc790`, `008bc7d0`), the follow tests
//!   (`008bc7f0`, `008bc860`), the speech start (`008bc980`), the command test and its combat bit
//!   (`008bc9d0`, `008bca70`), the player's teammate removal (`008bcb00`), the player crime list's
//!   walk and add (`008bcb40`, `008bcbd0`, `008bcc60`), the radiation test (`008bcc80`) and the
//!   fades (`008bcd20`, `008bcd60`, `008bcda0`, `008bcdd0`).
//! - The ragdoll update (`008bcdf0`) with its range setting and the controller's one-store
//!   setters and getter (`008bd550` to `008bd610`), `Actor::FadeSkins` (`008bd630`), the test of
//!   the subobject at +0x94 (`008bd700`), `Actor::GetVATSAreaFree` and `GetVATSTargetVisible`
//!   (`008bd830`, `008bdbd0`) and the fire node's setter (`008be180`).
//! - The cached values' getters: each actor-level getter (`Actor::GetRadius` and its siblings)
//!   and the process-level reader it goes through (`008be1b0` to `008bec20`).
//!
//! `Actor::SetPlayerTeammate` (`008bca90`) stays translated: JIP rewrites it (O18's wrap), and a
//! family on by default may not hold a wrapped address.
//!
//! **Native.** Between these and the AI family's other functions the calls are typed calls, as are
//! those to the other families' typed functions (the leaves, the extra data list's, the AI
//! queries', the dispatch family's points, arrays and scene nodes, the pathing family's vector
//! steps, the settings' readers). Every slot is called through the slot and every other callee by
//! address, as the exe calls it. The player crime list's add (`0041ce50`) stays a call by address:
//! the exe leaves the stamp pushed below the crime, a third word the typed function has no
//! parameter for.
//!
//! **Threads and floats.** These run on main and on the AI threads. The floats are moved (a cached
//! value or a setting loaded and returned) or computed as the exe stores them: a sum or product of
//! two floats as one double step rounded to a float (the eye height, the heading, the ray lengths,
//! the ragdoll's margin), the same at either precision for the float operands they get.

use super::{
    actor_alert, actor_core, actor_frame, actor_life_state, actor_p2_frame, actor_p3,
    mobile_object, movement, word_as, FAMILY,
};
use crate::{
    ai_queries, animation, cell_refs, dispatch, draw, extra_data, forms, game_update, pathing,
    scene, scripts, shader,
};
use engine_core::abi::Ret;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_store32;
use engine_core::{args, typed_call, Engine};

/// The player.
const PLAYER: u32 = 0x011d_ea3c;
/// The actor's process (+0x68), its `ActorValueOwner` (+0xa4), its `CachedValuesOwner` (+0xa8),
/// its ragdoll controller (+0xac), its combat target array (+0x12c) and its `bFootIKInRange`
/// byte (+0x18c).
const PROCESS: u32 = 0x68;
const VALUE_OWNER: u32 = 0xa4;
const CACHED_OWNER: u32 = 0xa8;
const RAGDOLL: u32 = 0xac;
const COMBAT_TARGETS: u32 = 0x12c;
const FOOT_IK_IN_RANGE: u32 = 0x18c;
/// The reference's extra data list (`005d43c0`).
const EXTRA_LIST: u32 = 0x005d_43c0;

/// The float `a` widened, as `FLD dword` gives it to a double step.
fn wide(a: f32) -> f64 {
    f64::from(a)
}

/// A double rounded to a float (`FSTP dword`).
fn narrow(a: f64) -> f32 {
    f32::from_bits(x87_store32(a))
}

/// The player (`011dea3c`).
fn player(e: &Engine) -> u32 {
    e.mem.u32(PLAYER)
}

/// The actor's process word (+0x68), read in place.
fn process_word(e: &Engine, actor: u32) -> u32 {
    e.mem.u32(actor.wrapping_add(PROCESS))
}

/// The actor's process through `008d8520`.
fn process(e: &mut Engine, actor: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor))
}

/// The process's slot `slot`, the process read afresh.
fn process_vcall(e: &mut Engine, actor: u32, slot: u32, words: &[u32]) -> Ret {
    let process = process_word(e, actor);
    e.vcall(process, slot, words)
}

/// The float game setting `setting` (`00403e20`, then its float).
fn setting_float(e: &mut Engine, setting: u32) -> f32 {
    let at = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, setting)
    );
    e.mem.f32(at)
}

/// The one-byte setting `setting` (`00408d60`, then its byte).
fn setting_byte(e: &mut Engine, setting: u32) -> u8 {
    let at = typed_call!(
        game_update::FAMILY,
        0x0040_8d60,
        game_update::readers::setting_byte(e, setting)
    );
    e.mem.u8(at)
}

/// Copies `count` words.
fn copy_words(e: &mut Engine, to: u32, from: u32, count: u32) {
    for i in 0..count {
        let word = e.mem.u32(from.wrapping_add(4 * i));
        e.mem.set_u32(to.wrapping_add(4 * i), word);
    }
}

/// The package's type (`0041ca90`) is 1 or 7 (the follow packages), asked again for the 7.
fn package_is_follow(e: &mut Engine, package: u32) -> bool {
    typed_call!(
        ai_queries::FAMILY,
        0x0041_ca90,
        ai_queries::queries::package_type(e, package)
    ) == 1
        || typed_call!(
            ai_queries::FAMILY,
            0x0041_ca90,
            ai_queries::queries::package_type(e, package)
        ) == 7
}

/// The actor's current package (`009344a0`).
fn current_package(e: &mut Engine, actor: u32) -> u32 {
    typed_call!(
        ai_queries::FAMILY,
        0x0093_44a0,
        ai_queries::queries::current_package(e, actor)
    )
}

/// The actor's state byte +0x104 (`00493bb0`).
fn state_byte(e: &mut Engine, actor: u32) -> u8 {
    typed_call!(
        ai_queries::FAMILY,
        0x0049_3bb0,
        ai_queries::queries::byte_at_104(e, actor)
    )
}

/// The reference's base form (`004181e0`).
fn base_form(e: &mut Engine, reference: u32) -> u32 {
    typed_call!(
        extra_data::FAMILY,
        0x0041_81e0,
        extra_data::access::save_form(e, reference)
    )
}

/// The actor's process type (`00931850`).
fn process_type(e: &mut Engine, actor: u32) -> i32 {
    typed_call!(
        FAMILY,
        0x0093_1850,
        mobile_object::current_process_type(e, Ptr::new(actor))
    )
}

/// Calls `0047eb90` with `flag` on the form of every element of the crime's list
/// (`009e32d0`) up to the first empty one (`008256d0`).
fn mark_crime_elements(e: &mut Engine, holder: u32, flag: u32) {
    let mut element = e.call(0x009e_32d0, &args![holder]).u32();
    while element != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, element))
    {
        let data = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, element));
        let form = e.mem.u32(data);
        e.call(0x0047_eb90, &args![form, flag]);
        element = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, element));
    }
}

// ---- The tracked actor, combat, followers and commands ---------------------------------------------

/// The tracked actor global (`011df680`).
const TRACKED_ACTOR: u32 = 0x011d_f680;

fn tracked(e: &Engine) -> u32 {
    e.mem.u32(TRACKED_ACTOR)
}

// Typed from 008bc590
/// The tracked actor's reset (`cdecl`): its byte +0x7d cleared, +0x7c set and +0x7e set for
/// `flag`; with a process answering its slot 0x748 and the actor's slot 0x1e4 an object, that
/// object's value zeroed (`0049bdc0`) and the process told (slots 0x744 and 0x74c with 0); then
/// either the process's slot 0x44 or +0x7e cleared; without `keep_time` the float setting
/// `011d32c4` copied to `011d951c`. The global is cleared last, and read afresh at each use, as the
/// exe reads it.
pub fn reset_tracked_actor(e: &mut Engine, flag: u32, keep_time: u8) {
    if tracked(e) != 0 {
        let actor = tracked(e);
        e.mem.set_u8(actor.wrapping_add(0x7d), 0);
        let actor = tracked(e);
        e.mem.set_u8(actor.wrapping_add(0x7c), 1);
        if flag != 0 {
            let actor = tracked(e);
            e.mem.set_u8(actor.wrapping_add(0x7e), 1);
        }
        let actor = tracked(e);
        if process(e, actor) != 0 {
            let actor = tracked(e);
            let process_now = process(e, actor);
            if e.vcall(process_now, 0x748, &[]).u32() != 0 {
                let actor = tracked(e);
                if e.vcall(actor, 0x1e4, &[]).u32() != 0 {
                    let actor = tracked(e);
                    let object = e.vcall(actor, 0x1e4, &[]).u32();
                    e.call(0x0049_bdc0, &args![object, 0.0f32]);
                    let actor = tracked(e);
                    let process_now = process(e, actor);
                    e.vcall(process_now, 0x744, &args![0u32]);
                    let actor = tracked(e);
                    let process_now = process(e, actor);
                    e.vcall(process_now, 0x74c, &args![0u32]);
                }
            }
        }
        let actor = tracked(e);
        let mut clear = e.mem.u8(actor.wrapping_add(0x7e)) != 0;
        if !clear {
            let actor = tracked(e);
            if process(e, actor) != 0 {
                let actor = tracked(e);
                let process_now = process(e, actor);
                let actor = tracked(e);
                e.vcall(
                    process_now,
                    0x44,
                    &args![actor, 0u32, 2u32, 0u32, 1u32, 1u32],
                );
            } else {
                clear = true;
            }
        }
        if clear {
            let actor = tracked(e);
            e.mem.set_u8(actor.wrapping_add(0x7e), 0);
        }
        if keep_time == 0 {
            let at = typed_call!(
                game_update::FAMILY,
                0x0040_3e20,
                game_update::readers::setting_float(e, 0x011d_32c4)
            );
            let time = e.mem.u32(at);
            e.mem.set_u32(0x011d_951c, time);
        }
    }
    e.mem.set_u32(TRACKED_ACTOR, 0);
}

// Typed from 008bc700
/// `Actor::IsInCombatWithActor` (Xbox PDB): the state byte (`00493bb0`) set, a combat target
/// array (+0x12c), and `other` found in it (`00719b20` from 0 with the compare `009a3830`, given a
/// local holding `other`).
pub fn in_combat_with_actor(e: &mut Engine, this: Ptr, other: u32) -> bool {
    if state_byte(e, this.addr()) == 0 {
        return false;
    }
    let list = e.mem.u32(this.addr().wrapping_add(COMBAT_TARGETS));
    if list == 0 {
        return false;
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), other);
        typed_call!(
            dispatch::FAMILY,
            0x0071_9b20,
            dispatch::refs::array_find(e, Ptr::new(list), slot.addr(), 0, 0x009a_3830)
        ) != -1
    })
}

// Typed from 008bc750
/// The reference's extra data list's run-once package added (`0041d700`), then the reference's
/// slot 0x48 with `0x80000000`.
pub fn add_run_once_package(e: &mut Engine, this: Ptr, package: u32, flag: u8) {
    let list = e.call(EXTRA_LIST, &args![this]).u32();
    typed_call!(
        extra_data::FAMILY,
        0x0041_d700,
        extra_data::packages::add_run_once_package(e, list, package, flag)
    );
    e.vcall(this.addr(), 0x48, &args![0x8000_0000u32]);
}

// Typed from 008bc790
/// `Actor::AddFollower` (Xbox PDB): `ExtraDataList::AddFollower` (`00422480`), then the actor's
/// slot 0x48 with `0x800`.
pub fn add_follower(e: &mut Engine, this: Ptr, follower: u32) {
    let list = e.call(EXTRA_LIST, &args![this]).u32();
    typed_call!(
        extra_data::FAMILY,
        0x0042_2480,
        extra_data::followers::add_follower(e, list, follower)
    );
    e.vcall(this.addr(), 0x48, &args![0x800u32]);
}

// Typed from 008bc7d0
/// Whether the reference's extra data list has `follower` (`00422550`; the exe ends on that call,
/// its `AL` the answer).
pub fn has_follower(e: &mut Engine, this: Ptr, follower: u32) -> u8 {
    let list = e.call(EXTRA_LIST, &args![this]).u32();
    u8::from(typed_call!(
        extra_data::FAMILY,
        0x0042_2550,
        extra_data::followers::has_follower(e, list, follower)
    ))
}

// Typed from 008bc7f0
/// `Actor::IsFollowing_ov2` (Xbox PDB): a process, a current package of type 1 or 7, and the
/// process's slot 0x128 answering `other`.
pub fn is_following(e: &mut Engine, this: Ptr, other: u32) -> bool {
    let actor = this.addr();
    if process_word(e, actor) == 0 {
        return false;
    }
    let package = current_package(e, actor);
    package != 0
        && package_is_follow(e, package)
        && process_vcall(e, actor, 0x128, &[]).u32() == other
}

// Typed from 008bc860
/// `Actor::CouldBeFollowing` (Xbox PDB): [`is_following`]'s test, else a package of type 1 or 7 in
/// the process's slots 0x22c or 0x20c, or as the extra data list's package (`0041cb10`).
pub fn could_be_following(e: &mut Engine, this: Ptr, other: u32) -> bool {
    let actor = this.addr();
    if process_word(e, actor) == 0 {
        return false;
    }
    let package = current_package(e, actor);
    if package != 0
        && package_is_follow(e, package)
        && process_vcall(e, actor, 0x128, &[]).u32() == other
    {
        return true;
    }
    for slot in [0x22cu32, 0x20c] {
        let package = process_vcall(e, actor, slot, &[]).u32();
        if package != 0 && package_is_follow(e, package) {
            return true;
        }
    }
    let list = e.call(EXTRA_LIST, &args![actor]).u32();
    let package = typed_call!(
        extra_data::FAMILY,
        0x0041_cb10,
        extra_data::packages::package(e, list)
    );
    package != 0 && package_is_follow(e, package)
}

// Typed from 008bc980
/// With an object from the actor's slot 0x428, `0097f820` on it with the four words.
pub fn start_speech(e: &mut Engine, this: Ptr, a: u32, b: u32, c: u32, d: u8) {
    let object = e.vcall(this.addr(), 0x428, &[]).u32();
    if object != 0 {
        e.call(0x0097_f820, &args![object, a, b, c, d]);
    }
}

// Typed from 008bc9d0
/// Whether `other` may command the actor: never with `other`'s combat bit ([`combat_bit`]); with
/// the actor's slot 0x218, when `force` is set or `0047bcf0` holds for `other`; otherwise the
/// commanding test (`005f65d0`) of the base form's entry (`005f9b50`, then `00500940`) for a local
/// holding `other`.
pub fn can_be_commanded(e: &mut Engine, this: Ptr, other: Ptr, force: u8) -> bool {
    if typed_call!(FAMILY, 0x008b_ca70, combat_bit(e, other)) {
        return false;
    }
    if e.vcall(this.addr(), 0x218, &[]).bool() {
        return force != 0 || e.call(0x0047_bcf0, &args![other]).bool();
    }
    let base = base_form(e, this.addr());
    let form = e.call(0x005f_9b50, &args![base]).u32();
    if form == 0 {
        return false;
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), other.addr());
        let entry = typed_call!(
            scripts::FAMILY,
            0x0050_0940,
            scripts::run::plus_18(e, Ptr::new(form))
        );
        e.call(0x005f_65d0, &args![entry, slot]).bool()
    })
}

// Typed from 008bca70
/// Bit 0 of the combat target word (+0x12c).
pub fn combat_bit(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr().wrapping_add(COMBAT_TARGETS)) & 1 != 0
}

// Typed from 008bcb00
/// The player's teammate count (+0xd68) less one, and the teammate removed from the list at +0x5fc
/// (`00905330`, given a local holding it).
pub fn remove_teammate(e: &mut Engine, this: Ptr, teammate: u32) {
    let at = this.addr().wrapping_add(0xd68);
    let count = e.mem.u32(at);
    e.mem.set_u32(at, count.wrapping_sub(1));
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), teammate);
        e.call(0x0090_5330, &args![this.addr().wrapping_add(0x5fc), slot]);
    });
}

// Typed from 008bcb40
/// The player crime list of the reference's extra data list (`0041cf00`) walked: for each node up
/// to the first with a zero data word, `0047eb90(form, 0)` on its crime's elements.
pub fn clear_crime_marks(e: &mut Engine, this: Ptr) {
    let extra = e.call(EXTRA_LIST, &args![this]).u32();
    let mut node = typed_call!(
        extra_data::FAMILY,
        0x0041_cf00,
        extra_data::packages::player_crime_list(e, extra)
    );
    while node != 0 {
        let data = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(data) == 0 {
            return;
        }
        let data = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let holder = e.mem.u32(data);
        mark_crime_elements(e, holder, 0);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

// Typed from 008bcbd0
/// `crime` added to the player crime list of the reference's extra data list (`0041ce50`) with the
/// stamp `006a7f50` gives for its word +0x34 ([`copy_word_34`] into a local), `0047eb90(form, 1)`
/// on its elements, and the process lists told (`009721f0`).
pub fn add_crime(e: &mut Engine, this: Ptr, crime: Ptr) {
    let stamp = e.with_stack(4, |e, local| {
        let holder = typed_call!(FAMILY, 0x008b_cc60, copy_word_34(e, crime, local));
        narrow(typed_call!(
            pathing::FAMILY,
            0x006a_7f50,
            pathing::search::first_float(e, Ptr::new(holder.addr()))
        ))
    });
    let extra = e.call(EXTRA_LIST, &args![this]).u32();
    e.call(0x0041_ce50, &args![extra, crime, stamp]);
    mark_crime_elements(e, crime.addr(), 1);
    e.call(0x0097_21f0, &args![0x011e_0e80u32, crime]);
}

// Typed from 008bcc60
/// The word +0x34 stored through `out`; returns `out`.
pub fn copy_word_34(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let value = e.mem.u32(this.addr().wrapping_add(0x34));
    e.mem.set_u32(out.addr(), value);
    out
}

// Typed from 008bcc80
/// `Actor::ShouldActorAvoidRadiation` (Xbox PDB): false with the state byte (`00493bb0`) set or
/// the float setting `011cdcc8` below the actor value 0x14 (the value owner's slot 0xc); false for
/// a current package with the flag 0x1000 (`0067a380`) and without the behaviour flag 0x100
/// (`0067ac50`); true otherwise.
pub fn should_avoid_radiation(e: &mut Engine, this: Ptr) -> bool {
    let actor = this.addr();
    if state_byte(e, actor) != 0 {
        return false;
    }
    let value = e
        .vcall(actor.wrapping_add(VALUE_OWNER), 0xc, &args![0x14u32])
        .f64();
    if wide(setting_float(e, 0x011c_dcc8)) < value {
        return false;
    }
    let package = current_package(e, actor);
    if package != 0
        && typed_call!(
            forms::FAMILY,
            0x0067_a380,
            forms::package_flags::pack_flag_1000(e, package)
        )
        && !typed_call!(
            forms::FAMILY,
            0x0067_ac50,
            forms::package_flags::behavior_flag_100(e, package)
        )
    {
        return false;
    }
    true
}

// Typed from 008bcd20
/// `Actor::FadeIn` (Xbox PDB): for process type 0, `HighProcess::FadeIn(actor, 0)` (`008fe8f0`).
pub fn fade_in(e: &mut Engine, this: Ptr) {
    let actor = this.addr();
    if process_type(e, actor) == 0 {
        let process = process(e, actor);
        e.call(0x008f_e8f0, &args![process, actor, 0u32]);
    }
}

// Typed from 008bcd60
/// The fade-out twin of [`fade_in`]: `HighProcess::FadeOut(actor, 0, 0)` (`008fe960`).
pub fn fade_out(e: &mut Engine, this: Ptr) {
    let actor = this.addr();
    if process_type(e, actor) == 0 {
        let process = process(e, actor);
        e.call(0x008f_e960, &args![process, actor, 0u32, 0u32]);
    }
}

// Typed from 008bcda0
/// For process type 0 the process's fade value ([`process_fade_value`]), else 1.0.
pub fn fade_value(e: &mut Engine, this: Ptr) -> f32 {
    let actor = this.addr();
    if process_type(e, actor) == 0 {
        let process = process(e, actor);
        typed_call!(
            FAMILY,
            0x008b_cdd0,
            process_fade_value(e, Ptr::new(process))
        )
    } else {
        1.0
    }
}

// Typed from 008bcdd0
/// The process's float +0x3ec.
pub fn process_fade_value(e: &mut Engine, this: Ptr) -> f32 {
    e.mem.f32(this.addr().wrapping_add(0x3ec))
}

// ---- The ragdoll update and its controller's flags --------------------------------------------------

/// Whether `actor` is the player in first person: `00524d10` reads the player's third-person byte
/// (+0x64b, `is3rdPerson` in xNVSE's headers).
fn first_person_player(e: &mut Engine, actor: u32) -> bool {
    let player = player(e);
    actor == player && !e.call(0x0052_4d10, &args![player]).bool()
}

/// Whether the actor's 3D (`scene`) is in the ragdoll's range: the eye point (the position of
/// `011e07d4`'s object while the player is in third person (`004eaf60`), else of `011e07d0`'s,
/// else the player's position raised by its eye level along `011a9484`) less the 3D's bound's
/// centre, its length less 1.25 (`01021798`) radii, below the range setting ([`ragdoll_range`]).
fn in_ragdoll_range(e: &mut Engine, scene: u32) -> bool {
    e.with_stack(0x60, |e, frame| {
        let position = frame.addr();
        let bound = position + 0x10;
        let scaled = position + 0x20;
        let eye = position + 0x30;
        let difference = position + 0x40;
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, position));
        let player = player(e);
        let source_a = e.mem.u32(0x011e_07d4);
        let source_b = e.mem.u32(0x011e_07d0);
        if typed_call!(
            game_update::FAMILY,
            0x004e_af60,
            game_update::readers::third_person(e, player)
        ) != 0
            && source_a != 0
        {
            let from = typed_call!(
                draw::FAMILY,
                0x0045_bb80,
                draw::packet::world_translate(e, source_a)
            );
            copy_words(e, position, from, 3);
        } else if source_b != 0 {
            let from = typed_call!(
                draw::FAMILY,
                0x0045_bb80,
                draw::packet::world_translate(e, source_b)
            );
            copy_words(e, position, from, 3);
        } else {
            let player = self::player(e);
            let height = typed_call!(FAMILY, 0x008b_e940, eye_level(e, Ptr::new(player)));
            let offset = typed_call!(
                pathing::FAMILY,
                0x004a_3760,
                pathing::point::scaled(e, Ptr::new(scaled), height, Ptr::new(0x011a_9484))
            );
            let player_position = typed_call!(
                dispatch::FAMILY,
                0x0043_6aa0,
                dispatch::refs::position(e, Ptr::new(player))
            );
            let sum = typed_call!(
                pathing::FAMILY,
                0x0043_9e90,
                pathing::point::add(e, Ptr::new(player_position.addr()), Ptr::new(eye), offset)
            );
            copy_words(e, position, sum.addr(), 3);
        }
        let from = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, scene));
        copy_words(e, bound, from, 4);
        let anchor = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, bound));
        let offset = typed_call!(
            pathing::FAMILY,
            0x0043_9ef0,
            pathing::point::subtract(
                e,
                Ptr::new(position),
                Ptr::new(difference),
                Ptr::new(anchor)
            )
        );
        let distance = wide(typed_call!(
            pathing::FAMILY,
            0x0045_7990,
            pathing::point::length(e, offset)
        ));
        let radius = typed_call!(
            scripts::FAMILY,
            0x0084_d030,
            scripts::run::float_at_c(e, Ptr::new(bound))
        );
        let factor = e.mem.f64(0x0102_1798);
        let margin = narrow(distance - radius * factor);
        let limit = typed_call!(FAMILY, 0x008b_d550, ragdoll_range(e));
        margin < limit
    })
}

/// Whether the actor's animation (its slot 0x1e4, the sub-object `00491040(1)`, its state
/// `0048f7f0`) is playing: the state's test `005f4d60`, or its group kind (`005f2420`) one of
/// 0xe3, 0xe5 and 0xf1 to 0xf4.
fn animating(e: &mut Engine, actor: u32) -> bool {
    let animation = e.vcall(actor, 0x1e4, &[]).u32();
    if animation == 0 || e.call(0x0049_1040, &args![animation, 1u32]).u32() == 0 {
        return false;
    }
    let sub = e.call(0x0049_1040, &args![animation, 1u32]).u32();
    let state = e.call(0x0048_f7f0, &args![sub]).u32();
    if e.call(0x005f_4d60, &args![state]).bool() {
        return true;
    }
    let sub = e.call(0x0049_1040, &args![animation, 1u32]).u32();
    let state = e.call(0x0048_f7f0, &args![sub]).u32();
    let code = typed_call!(
        animation::FAMILY,
        0x005f_2420,
        animation::anim_group::kind(e, Ptr::new(state))
    );
    matches!(code, 0xe3 | 0xe5 | 0xf1..=0xf4)
}

// Typed from 008bcdf0
/// The ragdoll update of an actor with an initialised `bhkRagdollController` (+0xac, `0087ea20`);
/// false without one or without `update`. It sets `bFootIKInRange` (+0x18c) for a 3D (slot 0x1d0)
/// in range, turns the ease-out flags on ([`set_ease_out`]) out of range or the ragdoll animation
/// on (`00c7a8d0`, `Actor::SetHavokWeapon` when it was off) in range, then, while the ragdoll is
/// wanted, hands the controller its flags (`005ba130`, `00c747d0`, [`set_byte_243`]), its mode
/// step (`00c75910` for the mode word 4 of `011f2250`, else `00c759f0`), the face data's four
/// words ([`set_face_value`]), the process kind's flag (`008a3bf0`) and the mover's feedback
/// switches; it answers whether the ragdoll is wanted. The second stack word is never read.
pub fn ragdoll_update(e: &mut Engine, this: Ptr, update: u8, _unused: u32) -> bool {
    let actor = this.addr();
    let ragdoll = e.mem.u32(actor.wrapping_add(RAGDOLL));
    if ragdoll == 0
        || !(typed_call!(
            FAMILY,
            0x0087_ea20,
            actor_core::controller_init_flag(e, Ptr::new(ragdoll))
        ) != 0)
    {
        return false;
    }
    let player = player(e);
    let hidden_player = actor == player
        && typed_call!(
            game_update::FAMILY,
            0x004e_af60,
            game_update::readers::third_person(e, player)
        ) == 0;
    if update == 0 {
        return false;
    }
    let scene = e.vcall(actor, 0x1d0, &[]).u32();
    let mut wanted = !first_person_player(e, actor);
    let in_range_at = actor.wrapping_add(FOOT_IK_IN_RANGE);
    e.mem.set_u8(in_range_at, 0);
    if scene != 0 {
        let in_range = in_ragdoll_range(e, scene);
        e.mem.set_u8(in_range_at, u8::from(in_range));
    }
    let in_range = e.mem.u8(in_range_at) != 0;
    if !(wanted && in_range) {
        if !hidden_player
            && e.call(0x0055_2490, &args![ragdoll]).bool()
            && typed_call!(FAMILY, 0x008b_d5c0, ease_out(e, Ptr::new(ragdoll))) == 0
        {
            typed_call!(FAMILY, 0x008b_d570, set_ease_out(e, Ptr::new(ragdoll), 1));
        }
    } else if !e.vcall(actor, 0x22c, &args![0u32]).bool()
        && (!e.call(0x0055_2490, &args![ragdoll]).bool()
            || (typed_call!(
                FAMILY,
                0x008a_3bd0,
                actor_p3::fn_008a3bd0(e, Ptr::new(ragdoll))
            ) != 0))
    {
        let active = e.call(0x0055_2490, &args![ragdoll]).bool();
        e.call(0x00c7_a8d0, &args![ragdoll]);
        if !active {
            typed_call!(
                FAMILY,
                0x008a_5eb0,
                actor_alert::set_havok_weapon(e, Ptr::new(actor))
            );
        }
    }
    wanted = wanted
        && (e.mem.u8(in_range_at) != 0
            || typed_call!(FAMILY, 0x008b_d5c0, ease_out(e, Ptr::new(ragdoll))) != 0);
    if !wanted {
        return false;
    }

    let flags = typed_call!(FAMILY, 0x0088_46e0, actor_frame::mover_flags(e, this));
    let playing = animating(e, actor);
    let enabled = e.vcall(actor, 0x214, &[]).u32() == 0
        && !playing
        && !e.call(0x00c7_8090, &args![ragdoll]).bool()
        && !e.vcall(actor, 0x364, &[]).bool();
    let masked = flags & 0xf != 0;
    let forced = flags & 0x8500 != 0 || first_person_player(e, actor);
    let unmasked = forced || !masked;
    e.call(0x005b_a130, &args![ragdoll, u32::from(enabled)]);
    let in_range = e.mem.u8(in_range_at) != 0;
    e.call(
        0x00c7_47d0,
        &args![ragdoll, u32::from(enabled && in_range && unmasked)],
    );
    typed_call!(
        FAMILY,
        0x008b_d610,
        set_byte_243(e, Ptr::new(ragdoll), u8::from(!masked))
    );
    let mode = typed_call!(
        leaf::FAMILY,
        0x0044_ddc0,
        leaf::word_at_8(e, 0x011f_2250u32)
    );
    if mode == 4 {
        e.call(0x00c7_5910, &args![ragdoll]);
    } else {
        e.call(0x00c7_59f0, &args![ragdoll]);
    }
    let face = typed_call!(
        FAMILY,
        0x008a_dcb0,
        actor_life_state::face_animation_data(e, Ptr::new(actor))
    );
    if face != 0 {
        e.with_stack(0x10, |e, value| {
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, value));
            e.vcall(face, 0x9c, &args![value]);
            typed_call!(
                FAMILY,
                0x008b_d5e0,
                set_face_value(e, Ptr::new(ragdoll), value.addr())
            );
        });
    } else {
        typed_call!(
            FAMILY,
            0x008b_d5e0,
            set_face_value(e, Ptr::new(ragdoll), 0x011a_9ea4)
        );
    }
    let process_now = process(e, actor);
    let kind = e.vcall(process_now, 0x4bc, &[]).i32();
    if kind == 10 || kind == 5 {
        typed_call!(
            FAMILY,
            0x008a_3bf0,
            actor_p3::fn_008a3bf0(e, Ptr::new(ragdoll), 1u8)
        );
    }
    let process_now = process(e, actor);
    if process_now != 0
        && typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process_now)) == 0
    {
        let mover = typed_call!(
            FAMILY,
            0x0089_d620,
            actor_p3::fn_0089d620(e, Ptr::new(process_now))
        );
        if mover != 0
            && typed_call!(
                FAMILY,
                0x005f_36f0,
                movement::word_at_34(e, Ptr::new(mover))
            ) as i32
                > 1
        {
            if typed_call!(
                FAMILY,
                0x0089_d690,
                actor_p3::fn_0089d690(e, Ptr::new(ragdoll))
            ) != 0
            {
                e.call(0x00c7_b6a0, &args![ragdoll, 0u32]);
            }
            if typed_call!(
                FAMILY,
                0x0088_8a50,
                actor_p2_frame::ragdoll_byte_b3(e, Ptr::new(ragdoll))
            ) != 0
            {
                e.call(0x00c7_5580, &args![ragdoll, 0u32]);
            }
        }
    }
    wanted
}

// Typed from 008bd550
/// The float setting `01267c6c`, the ragdoll's range.
pub fn ragdoll_range(e: &mut Engine) -> f32 {
    setting_float(e, 0x0126_7c6c)
}

// Typed from 008bd570
/// `value` in the ragdoll controller's five flag bytes +0x221, +0x1ed, +0x1bd, +0xb2 and +0x43
/// (`bEaseOutRagdollAnim`).
pub fn set_ease_out(e: &mut Engine, this: Ptr, value: u8) {
    for offset in [0x221u32, 0x1ed, 0x1bd, 0xb2, 0x43] {
        e.mem.set_u8(this.addr().wrapping_add(offset), value);
    }
}

// Typed from 008bd5c0
/// The ragdoll controller's byte +0x43 (`bEaseOutRagdollAnim`).
pub fn ease_out(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(0x43))
}

// Typed from 008bd5e0
/// `value` handed to the ragdoll controller's four-word object +0xc0 (`00561500`).
pub fn set_face_value(e: &mut Engine, this: Ptr, value: u32) {
    e.call(0x0056_1500, &args![this.addr().wrapping_add(0xc0), value]);
}

// Typed from 008bd610
/// The ragdoll controller's byte +0x243 set.
pub fn set_byte_243(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr().wrapping_add(0x243), value);
}

// Typed from 008bd630
/// `Actor::FadeSkins` (Xbox PDB): for a node whose skin (slot 0x18) answers 0 to its slot 0x34,
/// the alpha of its shader property (`00a59d30` of the type `00438220` gives) set twice
/// (`00ba8ab0`, `00819a70`); then the same for each child (slot 0xc, `0043b480`, `0043b4a0`).
pub fn fade_skins(e: &mut Engine, this: Ptr, node: Ptr, alpha: f32) {
    let skin = e.vcall(node.addr(), 0x18, &[]).u32();
    if skin != 0 && e.vcall(skin, 0x34, &[]).u32() == 0 {
        let kind = e.call(0x0043_8220, &[]).i32();
        let property = typed_call!(
            cell_refs::FAMILY,
            0x00a5_9d30,
            cell_refs::scenegraph::get_property(e, skin, kind)
        );
        if property != 0 {
            typed_call!(
                shader::FAMILY,
                0x00ba_8ab0,
                shader::accumulator::set_alpha(e, Ptr::new(property), alpha)
            );
            e.call(0x0081_9a70, &args![property, alpha]);
        }
    }
    let children = e.vcall(node.addr(), 0x0c, &[]).u32();
    if children != 0 {
        let mut index = 0u32;
        while index
            < u32::from(typed_call!(
                dispatch::FAMILY,
                0x0043_b480,
                dispatch::scene::child_count(e, Ptr::new(children))
            ))
        {
            let child = typed_call!(
                dispatch::FAMILY,
                0x0043_b4a0,
                dispatch::scene::child(e, Ptr::new(children), index)
            );
            if !child.is_null() {
                typed_call!(FAMILY, 0x008b_d630, fade_skins(e, this, child, alpha));
            }
            index += 1;
        }
    }
}

// Typed from 008bd700
/// A slot of the subobject at `Actor + 0x94`: true when the base form's part +0x30 answers its slot
/// 0x24; with the actor's slot 0x21c, `008ace90`'s answer; otherwise `008ace90` or the actor's slot
/// 0x1a0 (with 0).
pub fn subobject_test(e: &mut Engine, this: Ptr) -> u8 {
    let actor = this.addr().wrapping_sub(0x94);
    let base = base_form(e, actor);
    if e.vcall(base.wrapping_add(0x30), 0x24, &[]).bool() {
        return 1;
    }
    if e.vcall(actor, 0x21c, &[]).bool() {
        return typed_call!(
            FAMILY,
            0x008a_ce90,
            actor_life_state::is_ghost(e, word_as(actor))
        );
    }
    if typed_call!(
        FAMILY,
        0x008a_ce90,
        actor_life_state::is_ghost(e, word_as(actor))
    ) != 0
    {
        return 1;
    }
    u8::from(e.vcall(actor, 0x1a0, &args![0u32]).bool())
}

// ---- The VATS rays ---------------------------------------------------------------------------------

/// The pieces of the ray-cast frame both VATS functions build on their stack.
#[derive(Clone, Copy)]
struct RayFrame {
    ray: u32,
    filter: u32,
    scratch: u32,
    collector: u32,
}

/// The ray input reset with its start and end, the actor's collision filter (layer 0x23, the
/// actor's group) stored in it and a fresh `hkpAllRayHitCollector` attached.
fn prepare_ray(e: &mut Engine, actor: u32, frame: RayFrame, from: u32, to: u32) {
    e.call(0x004a_3c20, &args![frame.ray]);
    e.call(0x004a_3da0, &args![frame.ray, from]);
    e.call(0x004a_3eb0, &args![frame.ray, to]);
    typed_call!(
        dispatch::FAMILY,
        0x008c_71b0,
        dispatch::refs::store_word(e, Ptr::new(frame.filter), 0)
    );
    e.call(0x004a_39f0, &args![frame.filter, 0x23u32]);
    let word = typed_call!(
        FAMILY,
        0x0093_1ed0,
        movement::controller_word(e, Ptr::new(actor), frame.scratch)
    );
    let group = e.call(0x004a_3a20, &args![word]).u32();
    e.call(0x0059_ce80, &args![frame.filter, group]);
    let filter = e.mem.u32(frame.filter);
    e.call(0x004a_3f70, &args![frame.ray, filter]);
    e.call(0x004a_3a70, &args![frame.collector]);
    e.call(0x004a_3fb0, &args![frame.ray, frame.collector]);
}

/// The prepared ray cast through the player's cell's physics world (slot 0xc8).
fn cast_ray(e: &mut Engine, ray: u32) {
    let player = player(e);
    let cell = typed_call!(
        ai_queries::FAMILY,
        0x008d_6f30,
        ai_queries::queries::word_at_40(e, player)
    );
    let physics = typed_call!(
        game_update::FAMILY,
        0x0045_43c0,
        game_update::cell_frame::cell_havok_world(e, cell)
    );
    e.vcall(physics, 0xc8, &args![ray]);
}

/// The hit array of the ray's collector (`008cdd90`, `00460140`).
fn ray_hits(e: &mut Engine, ray: u32) -> u32 {
    let collector = e.call(0x008c_dd90, &args![ray]).u32();
    typed_call!(
        dispatch::FAMILY,
        0x0046_0140,
        dispatch::refs::at_10(e, Ptr::new(collector))
    )
    .addr()
}

/// The number of the ray's hits.
fn ray_hit_count(e: &mut Engine, ray: u32) -> i32 {
    let hits = ray_hits(e, ray);
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, hits)) as i32
}

/// The ray's hit `index` copied into `result`; its collidable's 3D object, the reference found for
/// it and the collidable's second object.
fn ray_hit_objects(e: &mut Engine, ray: u32, index: i32, result: u32) -> (u32, u32, u32) {
    let hits = ray_hits(e, ray);
    let hit = e.call(0x004a_46b0, &args![hits, index]).u32();
    typed_call!(
        pathing::FAMILY,
        0x0069_6c30,
        pathing::navmesh_misc::copy_assign_54(e, Ptr::new(result), Ptr::new(hit))
    );
    let collidable = e.mem.u32(result.wrapping_add(0x50));
    let object = e.call(0x004b_5820, &args![collidable]).u32();
    let reference = typed_call!(
        scene::FAMILY,
        0x0056_f930,
        scene::helpers::reference_for_3d(e, object)
    );
    let collidable = e.mem.u32(result.wrapping_add(0x50));
    let second = e.call(0x004b_59f0, &args![collidable]).u32();
    (object, reference, second)
}

/// The eye point (slot 0x1f4, raised by the setting `011d1200`) copied to `start`, and the heading
/// (slot 0x2bc plus `heading_offset`) turned into the unit vector `direction` through `matrix`.
fn eye_and_heading(
    e: &mut Engine,
    actor: u32,
    heading_offset: f32,
    start: u32,
    direction: u32,
    matrix: u32,
) {
    let position = e.vcall(actor, 0x1f4, &[]).u32();
    copy_words(e, start, position, 3);
    let height = setting_float(e, 0x011d_1200);
    let at = start.wrapping_add(8);
    let raised = narrow(wide(e.mem.f32(at)) + wide(height));
    e.mem.set_f32(at, raised);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, direction));
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix));
    let heading = e.vcall(actor, 0x2bc, &args![0u32]).f64();
    let angle = narrow(heading + wide(heading_offset));
    e.call(0x004a_0c90, &args![matrix, angle]);
    e.call(0x0043_9f50, &args![matrix, 1u32, direction]);
    typed_call!(
        dispatch::FAMILY,
        0x004a_0c10,
        dispatch::math::normalize(e, Ptr::new(direction))
    );
}

/// Yellow (`00414430`) in `colour`.
fn yellow(e: &mut Engine, colour: u32) {
    typed_call!(
        extra_data::FAMILY,
        0x0041_4430,
        extra_data::records::color_new(e, colour, 1.0, 1.0, 0.0, 1.0)
    );
}

/// The debug line from `from` to `to` in `colour` (`004b3890`) added to `TES` for the seconds at
/// `01017b78`.
fn debug_line(e: &mut Engine, colour: u32, from: u32, to: u32) {
    let line = e
        .call(0x004b_3890, &args![from, colour, to, colour, 1u32])
        .u32();
    let seconds = e.mem.f32(0x0101_7b78);
    let tes = e.mem.u32(0x011d_ea10);
    e.call(0x0045_8e20, &args![tes, line, seconds]);
}

// Typed from 008bd830
/// `Actor::GetVATSAreaFree` (Xbox PDB): the distance along the heading (plus `heading_offset`) from
/// the actor's eye to the first hit that is not the actor, on a ray of the length at `01022958`;
/// `FLT_MAX` (`01016970`) when nothing is hit. With the debug setting `011df868` the ray is drawn.
/// The first stack word is never read. The frame keeps the exe's stack offsets.
pub fn vats_area_free(e: &mut Engine, this: Ptr, _unused: u32, heading_offset: f32) -> f32 {
    let actor = this.addr();
    e.with_stack(0x540, |e, block| {
        let top = block.addr() + 0x530;
        let start = top - 0x24;
        let direction = top - 0x30;
        let matrix = top - 0x54;
        let scaled_ray = top - 0x68;
        let end = top - 0x74;
        let frame = RayFrame {
            ray: top - 0x130,
            filter: top - 0x134,
            scratch: top - 0x138,
            collector: top - 0x460,
        };
        let result = top - 0x4d0;
        let colour = top - 0x4ec;
        let debug_scaled = top - 0x4f8;
        let debug_end = top - 0x504;

        eye_and_heading(e, actor, heading_offset, start, direction, matrix);
        let length = e.mem.f32(0x0102_2958);
        let long_ray = typed_call!(
            pathing::FAMILY,
            0x004a_3760,
            pathing::point::scaled(e, Ptr::new(scaled_ray), length, Ptr::new(direction))
        );
        typed_call!(
            pathing::FAMILY,
            0x0043_9e90,
            pathing::point::add(e, Ptr::new(start), Ptr::new(end), long_ray)
        );
        let mut found = false;
        let mut distance = e.mem.f32(0x0101_6970);
        prepare_ray(e, actor, frame, start, end);
        cast_ray(e, frame.ray);
        let mut index = 0;
        while !found && index < ray_hit_count(e, frame.ray) {
            let (object, reference, second) = ray_hit_objects(e, frame.ray, index, result);
            if object != 0 && second != 0 && reference != actor {
                found = true;
                distance = narrow(wide(e.mem.f32(result + 0x10)) * wide(length));
            }
            index += 1;
        }
        if setting_byte(e, 0x011d_f868) != 0 {
            yellow(e, colour);
            let along = typed_call!(
                pathing::FAMILY,
                0x004a_3760,
                pathing::point::scaled(e, Ptr::new(debug_scaled), distance, Ptr::new(direction))
            );
            let to = typed_call!(
                pathing::FAMILY,
                0x0043_9e90,
                pathing::point::add(e, Ptr::new(start), Ptr::new(debug_end), along)
            );
            debug_line(e, colour, start, to.addr());
        }
        e.call(0x004a_3bc0, &args![frame.collector]);
        distance
    })
}

// Typed from 008bdbd0
/// `Actor::GetVATSTargetVisible` (Xbox PDB): how far toward `target` the actor sees it. 0 without a
/// target or its 3D (slot 0x1d0). Otherwise a ray from each step `n` (1, 2, ...: the step length
/// `011d09e8` along the heading from the eye, while `n - 1` is below the count `011d0850`) to the
/// centre of the target's bound, until one strikes something other than the target at a fraction
/// up to 0.85 (`01019de8`; a reference whose slot 0x100 holds blocks only within 256, `010231d8`).
/// The answer is the reach of the last step not blocked. With the debug setting each ray is drawn.
/// The frame keeps the exe's stack offsets.
pub fn vats_target_visible(e: &mut Engine, this: Ptr, target: Ptr, heading_offset: f32) -> f32 {
    let actor = this.addr();
    if target.is_null() {
        return 0.0;
    }
    if e.vcall(target.addr(), 0x1d0, &[]).u32() == 0 {
        return 0.0;
    }
    e.with_stack(0x560, |e, block| {
        let top = block.addr() + 0x550;
        let start = top - 0x24;
        let direction = top - 0x30;
        let matrix = top - 0x54;
        let centre = top - 0x64;
        let scaled_ray = top - 0x98;
        let end = top - 0xa4;
        let frame = RayFrame {
            ray: top - 0x160,
            filter: top - 0x164,
            scratch: top - 0x168,
            collector: top - 0x490,
        };
        let colour = top - 0x4a0;
        let result = top - 0x510;
        let difference = top - 0x528;

        eye_and_heading(e, actor, heading_offset, start, direction, matrix);
        let scene = e.vcall(target.addr(), 0x1d0, &[]).u32();
        let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, scene));
        let bound = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, bound));
        copy_words(e, centre, bound, 3);

        let mut blocked = false;
        let mut visible = 0.0f32;
        let mut step = 0i32;
        loop {
            if blocked {
                break;
            }
            let count = setting_float(e, 0x011d_0850);
            if wide(count).partial_cmp(&f64::from(step)) != Some(std::cmp::Ordering::Greater) {
                break;
            }
            let next = step + 1;
            let step_length = setting_float(e, 0x011d_09e8);
            let reach = narrow(wide(step_length) * f64::from(next));
            let ray = typed_call!(
                pathing::FAMILY,
                0x004a_3760,
                pathing::point::scaled(e, Ptr::new(scaled_ray), reach, Ptr::new(direction))
            );
            typed_call!(
                pathing::FAMILY,
                0x0043_9e90,
                pathing::point::add(e, Ptr::new(start), Ptr::new(end), ray)
            );
            prepare_ray(e, actor, frame, end, centre);
            if setting_byte(e, 0x011d_f868) != 0 {
                yellow(e, colour);
                debug_line(e, colour, centre, end);
            }
            cast_ray(e, frame.ray);
            let mut index = 0;
            while !blocked && index < ray_hit_count(e, frame.ray) {
                let (object, reference, second) = ray_hit_objects(e, frame.ray, index, result);
                if object != 0 && second != 0 && reference != target.addr() {
                    blocked = true;
                    let fraction = e.mem.f32(result + 0x10);
                    if wide(fraction) > e.mem.f64(0x0101_9de8) {
                        blocked = false;
                    }
                    if reference != 0 && e.vcall(reference, 0x100, &[]).bool() {
                        let offset = typed_call!(
                            pathing::FAMILY,
                            0x0043_9ef0,
                            pathing::point::subtract(
                                e,
                                Ptr::new(centre),
                                Ptr::new(difference),
                                Ptr::new(end)
                            )
                        );
                        let length = wide(typed_call!(
                            pathing::FAMILY,
                            0x0045_7990,
                            pathing::point::length(e, offset)
                        ));
                        let scaled = narrow(length * wide(fraction));
                        if wide(scaled) > e.mem.f64(0x0102_31d8) {
                            blocked = false;
                        }
                    }
                }
                index += 1;
            }
            if !blocked {
                let step_length = setting_float(e, 0x011d_09e8);
                visible = narrow(wide(step_length) * f64::from(step + 1));
            }
            e.call(0x004a_3bc0, &args![frame.collector]);
            step += 1;
        }
        visible
    })
}

// Typed from 008be180
/// With a process, `node` handed to its slot 0x188 (the fire node's setter).
pub fn set_fire_node(e: &mut Engine, this: Ptr, node: u32) {
    let process = process_word(e, this.addr());
    if process != 0 {
        e.vcall(process, 0x188, &args![node]);
    }
}

// ---- The cached values -----------------------------------------------------------------------------

/// The actor's process and its `CachedValuesOwner` (+0xa8, 0 for a null actor) when the process
/// has a cached-values block (`00884920`).
fn cached_process(e: &mut Engine, actor: Ptr) -> Option<(Ptr, Ptr)> {
    let process = process_word(e, actor.addr());
    if process != 0
        && typed_call!(
            FAMILY,
            0x0088_4920,
            movement::word_2c_set(e, Ptr::new(process))
        )
    {
        let owner = if actor.is_null() {
            Ptr::NULL
        } else {
            Ptr::new(actor.addr().wrapping_add(CACHED_OWNER))
        };
        Some((Ptr::new(process), owner))
    } else {
        None
    }
}

/// The actor's `CachedValuesOwner` slot `slot`, the value computed afresh.
fn owner_value(e: &mut Engine, actor: Ptr, slot: u32) -> Ret {
    e.vcall(actor.addr().wrapping_add(CACHED_OWNER), slot, &[])
}

/// The process-level readers' body: 0 without a cached-values block (+0x2c); the cached word at
/// `offset` (as a word and as the float it holds) while one of `mask`'s flags is set (`00884e90`
/// answering false); otherwise the owner's slot at the same offset.
fn cached_value(e: &mut Engine, process: Ptr, owner: Ptr, mask: u32, offset: u32) -> Ret {
    let block = e.mem.u32(process.addr().wrapping_add(0x2c));
    if block == 0 {
        return Ret::default();
    }
    if typed_call!(
        FAMILY,
        0x0088_4e90,
        movement::flags_clear(e, Ptr::new(block), mask)
    ) {
        e.vcall(owner.addr(), offset, &[])
    } else {
        let at = block.wrapping_add(offset);
        Ret {
            eax: e.mem.u32(at),
            st0: wide(e.mem.f32(at)),
            ..Ret::default()
        }
    }
}

// Typed from 008be1b0
/// `Actor::GetRadius` (Xbox PDB): the process's cached radius ([`process_radius`]) with a
/// cached-values block, else the owner's slot 0 (`CalculateCachedRadius`).
pub fn radius(e: &mut Engine, this: Ptr) -> f32 {
    match cached_process(e, this) {
        Some((process, owner)) => {
            typed_call!(FAMILY, 0x008b_e220, process_radius(e, process, owner))
        }
        None => owner_value(e, this, 0x00).f32(),
    }
}

// Typed from 008be220
/// The process's radius: flag 0x1, the float +0x00, the owner's slot 0.
pub fn process_radius(e: &mut Engine, this: Ptr, owner: Ptr) -> f32 {
    cached_value(e, this, owner, 0x1, 0x00).f32()
}

// Typed from 008be280
/// The actor's width (owner slot 4, `CalculateCachedWidth`), as [`radius`] through
/// [`process_width`].
pub fn width(e: &mut Engine, this: Ptr) -> f32 {
    match cached_process(e, this) {
        Some((process, owner)) => {
            typed_call!(FAMILY, 0x008b_e2f0, process_width(e, process, owner))
        }
        None => owner_value(e, this, 0x04).f32(),
    }
}

// Typed from 008be2f0
/// The process's width: flag 0x2, the float +0x04, the owner's slot 4.
pub fn process_width(e: &mut Engine, this: Ptr, owner: Ptr) -> f32 {
    cached_value(e, this, owner, 0x2, 0x04).f32()
}

// Typed from 008be350
/// The actor's length (owner slot 8, `CalculateCachedLength`), as [`radius`] through
/// [`process_length`].
pub fn length(e: &mut Engine, this: Ptr) -> f32 {
    match cached_process(e, this) {
        Some((process, owner)) => {
            typed_call!(FAMILY, 0x008b_e3c0, process_length(e, process, owner))
        }
        None => owner_value(e, this, 0x08).f32(),
    }
}

// Typed from 008be3c0
/// The process's length: flag 0x4, the float +0x08, the owner's slot 8.
pub fn process_length(e: &mut Engine, this: Ptr, owner: Ptr) -> f32 {
    cached_value(e, this, owner, 0x4, 0x08).f32()
}

// Typed from 008be420
/// `Actor::GetForwardLength` (Xbox PDB; owner slot 0xc, `CalculateCachedForwardLength`), as
/// [`radius`] through [`process_forward_length`].
pub fn forward_length(e: &mut Engine, this: Ptr) -> f32 {
    match cached_process(e, this) {
        Some((process, owner)) => {
            typed_call!(
                FAMILY,
                0x008b_e490,
                process_forward_length(e, process, owner)
            )
        }
        None => owner_value(e, this, 0x0c).f32(),
    }
}

// Typed from 008be490
/// The process's forward length: flag 0x8000, the float +0x0c, the owner's slot 0xc.
pub fn process_forward_length(e: &mut Engine, this: Ptr, owner: Ptr) -> f32 {
    cached_value(e, this, owner, 0x8000, 0x0c).f32()
}

// Typed from 008be5a0
/// The process's paralysis (`CalculateCachedParalysis`, Xbox PDB): flag 0x20, the float +0x1c, the
/// owner's slot 0x1c.
pub fn process_paralysis(e: &mut Engine, this: Ptr, owner: Ptr) -> f32 {
    cached_value(e, this, owner, 0x20, 0x1c).f32()
}

// Typed from 008be600
/// `Actor::GetWeaponDamagePerSecond` (Xbox PDB; owner slot 0x10, `CalculateCachedWeaponDPS`), as
/// [`radius`] through [`process_weapon_dps`].
pub fn weapon_dps(e: &mut Engine, this: Ptr) -> f32 {
    match cached_process(e, this) {
        Some((process, owner)) => {
            typed_call!(FAMILY, 0x008b_e670, process_weapon_dps(e, process, owner))
        }
        None => owner_value(e, this, 0x10).f32(),
    }
}

// Typed from 008be670
/// The process's weapon damage per second: flag 0x8, the float +0x10, the owner's slot 0x10.
pub fn process_weapon_dps(e: &mut Engine, this: Ptr, owner: Ptr) -> f32 {
    cached_value(e, this, owner, 0x8, 0x10).f32()
}

// Typed from 008be6d0
/// The actor's healing rate (owner slot 0x20, `CalculateCachedHealingRate`), as [`radius`] through
/// [`process_healing_rate`].
pub fn healing_rate(e: &mut Engine, this: Ptr) -> f32 {
    match cached_process(e, this) {
        Some((process, owner)) => {
            typed_call!(FAMILY, 0x008b_e740, process_healing_rate(e, process, owner))
        }
        None => owner_value(e, this, 0x20).f32(),
    }
}

// Typed from 008be740
/// The process's healing rate: flag 0x40, the float +0x20, the owner's slot 0x20.
pub fn process_healing_rate(e: &mut Engine, this: Ptr, owner: Ptr) -> f32 {
    cached_value(e, this, owner, 0x40, 0x20).f32()
}

// Typed from 008be7a0
/// `Actor::GetEndurance` (Xbox PDB; owner slot 0x24, `CalculateCachedEndurance`), as [`radius`]
/// through [`process_endurance`].
pub fn endurance(e: &mut Engine, this: Ptr) -> f32 {
    match cached_process(e, this) {
        Some((process, owner)) => {
            typed_call!(FAMILY, 0x008b_e810, process_endurance(e, process, owner))
        }
        None => owner_value(e, this, 0x24).f32(),
    }
}

// Typed from 008be810
/// The process's endurance: flag 0x80, the float +0x24, the owner's slot 0x24.
pub fn process_endurance(e: &mut Engine, this: Ptr, owner: Ptr) -> f32 {
    cached_value(e, this, owner, 0x80, 0x24).f32()
}

// Typed from 008be870
/// The actor's perception condition (owner slot 0x28, `CalculateCachedPerceptionCondition`), as
/// [`radius`] through [`process_perception_condition`].
pub fn perception_condition(e: &mut Engine, this: Ptr) -> f32 {
    match cached_process(e, this) {
        Some((process, owner)) => typed_call!(
            FAMILY,
            0x008b_e8e0,
            process_perception_condition(e, process, owner)
        ),
        None => owner_value(e, this, 0x28).f32(),
    }
}

// Typed from 008be8e0
/// The process's perception condition: flag 0x100, the float +0x28, the owner's slot 0x28.
pub fn process_perception_condition(e: &mut Engine, this: Ptr, owner: Ptr) -> f32 {
    cached_value(e, this, owner, 0x100, 0x28).f32()
}

// Typed from 008be940
/// `Actor::GetEyeLevel` (Xbox PDB; owner slot 0x2c, `CalculateCachedEyeLevel`), as [`radius`]
/// through [`process_eye_level`].
pub fn eye_level(e: &mut Engine, this: Ptr) -> f32 {
    match cached_process(e, this) {
        Some((process, owner)) => {
            typed_call!(FAMILY, 0x008b_e9b0, process_eye_level(e, process, owner))
        }
        None => owner_value(e, this, 0x2c).f32(),
    }
}

// Typed from 008be9b0
/// The process's eye level: flag 0x200, the float +0x2c, the owner's slot 0x2c.
pub fn process_eye_level(e: &mut Engine, this: Ptr, owner: Ptr) -> f32 {
    cached_value(e, this, owner, 0x200, 0x2c).f32()
}

// Typed from 008bea10
/// `Actor::GetActorAggression` (Xbox PDB; owner slot 0x30, `CalculateCachedActorAggression`), a
/// word, as [`radius`] through [`process_aggression`].
pub fn aggression(e: &mut Engine, this: Ptr) -> u32 {
    match cached_process(e, this) {
        Some((process, owner)) => {
            typed_call!(FAMILY, 0x008b_ea80, process_aggression(e, process, owner))
        }
        None => owner_value(e, this, 0x30).u32(),
    }
}

// Typed from 008bea80
/// The process's aggression: flag 0x400, the word +0x30, the owner's slot 0x30.
pub fn process_aggression(e: &mut Engine, this: Ptr, owner: Ptr) -> u32 {
    cached_value(e, this, owner, 0x400, 0x30).u32()
}

// Typed from 008beae0
/// `Actor::GetActorAssistance` (Xbox PDB; owner slot 0x34, `CalculateCachedActorAssistance`), a
/// word, as [`radius`] through [`process_assistance`].
pub fn assistance(e: &mut Engine, this: Ptr) -> u32 {
    match cached_process(e, this) {
        Some((process, owner)) => {
            typed_call!(FAMILY, 0x008b_eb50, process_assistance(e, process, owner))
        }
        None => owner_value(e, this, 0x34).u32(),
    }
}

// Typed from 008beb50
/// The process's assistance: flag 0x800, the word +0x34, the owner's slot 0x34.
pub fn process_assistance(e: &mut Engine, this: Ptr, owner: Ptr) -> u32 {
    cached_value(e, this, owner, 0x800, 0x34).u32()
}

// Typed from 008bebb0
/// The actor's medicine effectiveness multiplier (owner slot 0x14,
/// `CalculateCachedMedicineEffectivenessMult`), as [`radius`] through [`process_medicine_mult`].
pub fn medicine_mult(e: &mut Engine, this: Ptr) -> f32 {
    match cached_process(e, this) {
        Some((process, owner)) => {
            typed_call!(
                FAMILY,
                0x008b_ec20,
                process_medicine_mult(e, process, owner)
            )
        }
        None => owner_value(e, this, 0x14).f32(),
    }
}

// Typed from 008bec20
/// The process's medicine effectiveness multiplier: flag 0x10, the float +0x14, the owner's slot
/// 0x14.
pub fn process_medicine_mult(e: &mut Engine, this: Ptr, owner: Ptr) -> f32 {
    cached_value(e, this, owner, 0x10, 0x14).f32()
}
