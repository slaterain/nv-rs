//! `Actor`'s package, flee and weapon-out bodies (the Xbox PDB's `Actor` unit in `fallout/ai`, part 4: `008a6630` to
//! `008a7760`).
//!
//! - The flee package's targets: `Actor::RemoveFleeTarget` (`008a6730`) and the test of an empty
//!   target list (`008a67d0`); the character controller's flag 0x80 (`008a6630`).
//! - The getters on the process: `Actor::IsTalking` (`008a67f0`) and
//!   `Actor::IsContinuingPackageforPC` (`008a69d0`).
//! - The weapon-out state: its test (`008a6970`, with the VATS playback's end for the player) and
//!   its setter (`008a6840`, with the load of the weapon-out animation group an actor lacks).
//! - The heading set in the reference's states 0 and 4 (`008a6a00`).
//! - `Actor::UnlockLockDoorsProcedure` (`008a6a40`) and `Actor::EvaluatePackage` (`008a6ce0`): the
//!   door searches around the actor, the package change and its cleanup.
//! - `Actor::SetAnimAction` (`008a73e0`): the upper-body group's clear and the two JIP LN NVSE
//!   seams before the process is told.
//! - The two packages made on the spot (`008a75a0`, type 0x1a at the actor itself; `008a7760`, the
//!   back-up package).
//!
//! **Native.** Between these and the AI family's other functions the calls are typed calls; the
//! other families' typed functions are typed calls too (the leaves, the AI queries' package, type,
//! body and cell, the forms' package flags and makers, the reference's state word and hour, the
//! extra data's follower removal and sequence word, the animation groups, the weapon and player
//! readers, the allocation and `__RTDynamicCast`). `005ac750` stays a call by address, as a fix can
//! override it. Every slot is called through the slot, and every other callee by address, as the
//! exe calls it. `SetAnimAction` keeps the translation's two seams (`0x8A7549`, `0x8A7551`) behind
//! the same hook-user tests.
//!
//! **Threads and floats.** These run on main and on the AI threads, so the family's row says both.
//! The one computed float is the calendar's hour less 1.0 (`FSUB` of the double at `01012070`,
//! stored as a float), the exe's x87 step at the running thread's precision
//! (`engine_core::x87`). The other floats are moved as the exe moves them: the search radius and
//! the -1.0 the package is asked with are `FLD`/`FSTP` pairs (a signalling NaN quieted), as is the
//! heading passed on; the animation group's clear gets `FLDZ`'s 0.0.

use super::{
    actor_core_packages, actor_core_values, actor_frame, actor_p2_equip, actor_p6, actor_pathing,
    actor_steps, mobile_object, movement, FAMILY,
};
use crate::{ai_queries, animation, crt, dispatch, extra_data, forms, game_update};
use engine_core::extend::Hook;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_quiet_bits, x87_store32, x87_sub};
use engine_core::{args, typed_call, Engine};

/// The player.
const PLAYER: u32 = 0x011d_ea3c;
/// The actor's process (+0x68), its talking-to-player byte (+0x7d), its buffered evaluation and
/// reset bytes (+0x145, +0x146).
const PROCESS: u32 = 0x68;
const TALKING_TO_PLAYER: u32 = 0x7d;
const EVP_BUFFERED: u32 = 0x145;
const RESET_AI: u32 = 0x146;
/// The VATS state (its mode at +8, `0044ddc0`) and its playback's end (`009c8950`).
const VATS_STATE: u32 = 0x011f_2250;
const VATS_END_PLAYBACK: u32 = 0x009c_8950;
/// The calendar and its hour (`00867da0`, in ST0); the exe's 1.0 (a double), -1.0 (a float) and
/// the doors' search radius (a float).
const CALENDAR: u32 = 0x011d_e7b8;
const CALENDAR_GET_HOUR: u32 = 0x0086_7da0;
const ONE_DOUBLE: u32 = 0x0101_2070;
const MINUS_ONE: u32 = 0x0101_2054;
const SEARCH_RADIUS: u32 = 0x0103_0020;
/// `TESDataHandler::EnumReferencesCloseToPoint` (`0046f280`, `thiscall` on the data handler,
/// seven stack words) and its two callbacks: the door lock's (`0090d480`) and unlock's
/// (`0090d570`).
const ENUM_REFERENCES_CLOSE_TO_POINT: u32 = 0x0046_f280;
const DATA_HANDLER: u32 = 0x011c_3f2c;
const DOOR_CALLBACK_B: u32 = 0x0090_d480;
const DOOR_CALLBACK_A: u32 = 0x0090_d570;
/// The global object whose flag `0042ce10` tests before the doors are searched.
const DOORS_GLOBAL: u32 = 0x011d_df38;
/// The model loader and its key-frame list build (`00447330`, four stack words), the reference's
/// model (`005715d0`), `Animation::AddAnimationsFromList` (`00490400`) and the test of a group in
/// the animation (`00494710`).
const MODEL_LOADER: u32 = 0x011c_3b3c;
const BUILD_KF_FILE_LIST: u32 = 0x0044_7330;
const REFERENCE_MODEL: u32 = 0x0057_15d0;
const ADD_ANIMATIONS_FROM_LIST: u32 = 0x0049_0400;
const ANIMATION_HAS_GROUP: u32 = 0x0049_4710;
/// The animation's slot value (`00491040`), `Animation::ClearGroup` (`00496080`, a group and a
/// float) and the sequence's anim group (`0048f7f0`); the table `011977e0` of 0x24-byte entries
/// the group's index picks.
const ANIMATION_SLOT_VALUE: u32 = 0x0049_1040;
const ANIMATION_CLEAR_GROUP: u32 = 0x0049_6080;
const SEQUENCE_ANIM_GROUP: u32 = 0x0048_f7f0;
const ANIM_GROUP_TABLE: u32 = 0x0119_77e0;
/// The extra data list of a reference (`005d43c0`) and the script action flag's set (`005ac750`,
/// `cdecl`, overridable).
const GET_EXTRA_LIST: u32 = 0x005d_43c0;
const SET_ACTION_FLAG: u32 = 0x005a_c750;
/// The type descriptors `__RTDynamicCast` is given for the back-up package.
const TYPE_TES_PACKAGE: u32 = 0x0118_46a0;
const TYPE_BACK_UP_PACKAGE: u32 = 0x011a_32e0;

/// The actor's process (its word +0x68, read afresh where the exe reads it).
fn process_of(e: &Engine, actor: u32) -> u32 {
    e.mem.u32(actor.wrapping_add(PROCESS))
}

/// The actor's process through `008d8520`.
fn acquire(e: &mut Engine, actor: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor))
}

/// `Actor::GetCurrentPackage` (`009344a0`).
fn current_package(e: &mut Engine, actor: u32) -> u32 {
    typed_call!(
        ai_queries::FAMILY,
        0x0093_44a0,
        ai_queries::queries::current_package(e, actor)
    )
}

/// The package's type (`0041ca90`).
fn package_type(e: &mut Engine, package: u32) -> i32 {
    typed_call!(
        ai_queries::FAMILY,
        0x0041_ca90,
        ai_queries::queries::package_type(e, package)
    )
}

/// `00493bb0`: the byte the exe tests (`AL`) before the actor's slot 0x434.
fn alive_body(e: &mut Engine, actor: u32) -> bool {
    typed_call!(
        ai_queries::FAMILY,
        0x0049_3bb0,
        ai_queries::queries::byte_at_104(e, actor)
    ) != 0
}

/// The actor's parent cell (`008d6f30`).
fn parent_cell(e: &mut Engine, actor: u32) -> u32 {
    typed_call!(
        ai_queries::FAMILY,
        0x008d_6f30,
        ai_queries::queries::word_at_40(e, actor)
    )
}

/// The actor mover's flags (`008846e0`).
fn mover_flags(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(FAMILY, 0x0088_46e0, actor_frame::mover_flags(e, this))
}

/// `Actor::GetAnimation` (`008b70d0`).
fn animation_of(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(FAMILY, 0x008b_70d0, actor_frame::actor_animation(e, this))
}

/// The process is told the hour before now: `Calendar::GetHour` less the exe's 1.0 (`FSUB` of the
/// double, stored as a float), then `00693d50` on the process (+0x68, read after the hour).
fn tell_hour_before(e: &mut Engine, actor: u32) {
    let hour = e.call(CALENDAR_GET_HOUR, &args![CALENDAR]).f64();
    let one = f64::from_bits(e.mem.u64(ONE_DOUBLE));
    let earlier = f32::from_bits(x87_store32(x87_sub(hour, one)));
    let process = process_of(e, actor);
    typed_call!(
        dispatch::FAMILY,
        0x0069_3d50,
        dispatch::refs::set_hour(e, Ptr::new(process), earlier)
    );
}

/// The reference search around the actor with `callback`: the radius (`FLD`/`FSTP`, read before
/// each), the actor's slot 0x1f4 twice, its parent cell, then the data handler's
/// `EnumReferencesCloseToPoint` with the actor for the callback.
fn search_around(e: &mut Engine, actor: u32, callback: u32) {
    let far = x87_quiet_bits(e.mem.u32(SEARCH_RADIUS));
    let first = e.vcall(actor, 0x1f4, &[]).u32();
    let near = x87_quiet_bits(e.mem.u32(SEARCH_RADIUS));
    let second = e.vcall(actor, 0x1f4, &[]).u32();
    let cell = parent_cell(e, actor);
    let handler = e.mem.u32(DATA_HANDLER);
    e.call(
        ENUM_REFERENCES_CLOSE_TO_POINT,
        &args![handler, cell, second, near, first, far, callback, actor],
    );
}

/// The package changes `008a75a0` and `008a7760` share: none while `00437bf0` or `00437bd0` holds
/// (`AL`) or the running package (the process's slot 0x27c, asked first) already has type 0x1a.
fn package_change_allowed(e: &mut Engine, actor: u32) -> bool {
    let process = acquire(e, actor);
    let package = e.vcall(process, 0x27c, &[]).u32();
    if e.call(0x0043_7bf0, &args![actor]).bool() || e.call(0x0043_7bd0, &args![actor]).bool() {
        return false;
    }
    package == 0 || package_type(e, package) != 0x1a
}

/// A new package of `kind` (`TESPackage::CreatePackage`, `SetPackType`), with `00826b40(0)` and
/// `00826b90(1)`.
fn new_package(e: &mut Engine, kind: i32) -> u32 {
    let package = typed_call!(
        forms::FAMILY,
        0x0067_0b90,
        forms::package::create_package(e, kind)
    );
    typed_call!(
        forms::FAMILY,
        0x0067_0fc0,
        forms::package::set_pack_type(e, package, kind)
    );
    e.call(0x0082_6b40, &args![package, 0u32]);
    e.call(0x0082_6b90, &args![package, 1u32]);
    package
}

/// The new package installed: `00984f60` with `flag`, the process's slot 0x28, then the actor's
/// slot 0x2f4 with the package, 1 and 1.
fn install_package(e: &mut Engine, actor: u32, package: u32, flag: u32) {
    e.call(0x0098_4f60, &args![package, flag]);
    let process = acquire(e, actor);
    e.vcall(process, 0x28, &[]);
    e.vcall(actor, 0x2f4, &args![package, 1u32, 1u32]);
}

// Typed from 008a6630
/// `006296b0` on the sub-object at +0x410 with 0x80 (the character controller's flag).
pub fn controller_flag_80(e: &mut Engine, this: Ptr) {
    e.call(
        0x0062_96b0,
        &args![this.addr().wrapping_add(0x410), 0x80u32],
    );
}

// Typed from 008a6730
/// `Actor::RemoveFleeTarget` (`thiscall`, `RET 4`): with a flee package running (the current
/// package, `009344a0`, of type 0x16, asked again for the package) whose targets are not empty
/// ([`flee_targets_empty`]), `target` is removed from it (`009f1350`); when that empties it the
/// actor stops: its slot 0x434 with 0 when `00493bb0` holds, else `Actor::EndInterruptPackage`
/// (`00881680`) with 0.
pub fn remove_flee_target(e: &mut Engine, this: Ptr, target: u32) {
    let actor = this.addr();
    let package = current_package(e, actor);
    let flee = if package != 0 && package_type(e, package) == 0x16 {
        current_package(e, actor)
    } else {
        0
    };
    if flee == 0 || typed_call!(FAMILY, 0x008a_67d0, flee_targets_empty(e, Ptr::new(flee))) {
        return;
    }
    e.call(0x009f_1350, &args![flee, target]);
    if !typed_call!(FAMILY, 0x008a_67d0, flee_targets_empty(e, Ptr::new(flee))) {
        return;
    }
    if alive_body(e, actor) {
        e.vcall(actor, 0x434, &args![0u32]);
    } else {
        typed_call!(
            FAMILY,
            0x0088_1680,
            actor_core_packages::end_interrupt_package(e, Ptr::new(actor), false)
        );
    }
}

// Typed from 008a67d0
/// Whether the flee package's target list (+0x98) is empty: both its words 0 (`008256d0`, `AL`).
pub fn flee_targets_empty(e: &mut Engine, this: Ptr) -> bool {
    typed_call!(
        leaf::FAMILY,
        0x0082_56d0,
        leaf::both_words_zero(e, this.addr().wrapping_add(0x98))
    )
}

// Typed from 008a67f0
/// `Actor::IsTalking` (`AL`): the talking-to-player byte (+0x7d), else the process's slot 0x4b8
/// with the actor, false without a process.
pub fn is_talking(e: &mut Engine, this: Ptr) -> bool {
    let actor = this.addr();
    if e.mem.u8(actor.wrapping_add(TALKING_TO_PLAYER)) != 0 {
        return true;
    }
    if process_of(e, actor) == 0 {
        return false;
    }
    let process = process_of(e, actor);
    e.vcall(process, 0x4b8, &args![actor]).bool()
}

// Typed from 008a6840
/// `Actor::SetWeaponOut` (`thiscall`, `RET 4`): nothing when `out` is set and the mover's flags
/// (`008846e0`) have 0x800, for the player with the iron sights up (`008bbc10`), without a process
/// (`008d8520`) or when `out` is the state already ([`is_weapon_out`]). Otherwise the actor's slot
/// 0x340 with 0xd and the process's slot 0x450 with `out`; for another actor than the player whose
/// process holds no weapon (slot 0x148) and with `out` set, the animation (`008b70d0`) gets the
/// weapon-out group (`005f2370` of 0, 1, 0x18 and 0) when it lacks it (`00494710`): the model
/// loader's key-frame list of the actor's model (`00447330`, `005715d0`) added to it
/// (`00490400`).
pub fn set_weapon_out(e: &mut Engine, this: Ptr, out: u8) {
    let actor = this.addr();
    if out != 0 && mover_flags(e, this) & 0x800 != 0 {
        return;
    }
    if actor == e.mem.u32(PLAYER)
        && (typed_call!(
            FAMILY,
            0x008b_bc10,
            actor_p6::iron_sights(e, Ptr::new(actor))
        ) != 0)
    {
        return;
    }
    let process = acquire(e, actor);
    if process == 0 {
        return;
    }
    if out == typed_call!(FAMILY, 0x008a_6970, is_weapon_out(e, this)) {
        return;
    }
    e.vcall(actor, 0x340, &args![0xdu32]);
    e.vcall(process, 0x450, &args![out]);
    if actor == e.mem.u32(PLAYER) {
        return;
    }
    if e.vcall(process, 0x148, &[]).u32() != 0 || out == 0 {
        return;
    }
    let anim = animation_of(e, this);
    if anim == 0 {
        return;
    }
    let group = typed_call!(
        animation::FAMILY,
        0x005f_2370,
        animation::anim_group::pack(e, 0u32, 1u32, 0x18u32, 0u8)
    );
    if e.call(ANIMATION_HAS_GROUP, &args![anim, group & 0xffff])
        .bool()
    {
        return;
    }
    let model = e.call(REFERENCE_MODEL, &args![actor]).u32();
    let loader = e.mem.u32(MODEL_LOADER);
    let list = e
        .call(BUILD_KF_FILE_LIST, &args![loader, model, 1u32, 0u32, 1u32])
        .u32();
    e.call(ADD_ANIMATIONS_FROM_LIST, &args![anim, list]);
}

// Typed from 008a6970
/// `Actor::IsWeaponOut` (`AL`): with the mover's flags (`008846e0`) having 0x800, false, and for
/// the player in VATS mode 4 (`0044ddc0` of the VATS state) the playback ends first (`009c8950`
/// with 0 and 0). Otherwise the process's slot 0x44c, its `AL` passed on (the exe assumes a
/// process there).
pub fn is_weapon_out(e: &mut Engine, this: Ptr) -> u8 {
    let actor = this.addr();
    if mover_flags(e, this) & 0x800 != 0 {
        if actor == e.mem.u32(PLAYER)
            && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, VATS_STATE)) == 4
        {
            e.call(VATS_END_PLAYBACK, &args![VATS_STATE, 0u32, 0u32]);
        }
        return 0;
    }
    let process = process_of(e, actor);
    e.vcall(process, 0x44c, &[]).u8()
}

// Typed from 008a69d0
/// `Actor::IsContinuingPackageforPC` (`AL`): the process's slot 0x4e0, false without a process.
pub fn is_continuing_package_for_pc(e: &mut Engine, this: Ptr) -> u8 {
    let actor = this.addr();
    if process_of(e, actor) == 0 {
        return 0;
    }
    let process = process_of(e, actor);
    e.vcall(process, 0x4e0, &[]).u8()
}

// Typed from 008a6a00
/// The heading set (`MobileObject::SetHeading`, `FLD`/`FSTP` of `heading`: a signalling NaN
/// quieted) when the reference's word +0x108 (`004f8960`, asked again for the second test) is 0
/// or 4 (`thiscall`, `RET 4`).
pub fn set_heading_in_state_0_or_4(e: &mut Engine, this: Ptr, heading: f32) {
    let state = typed_call!(
        dispatch::FAMILY,
        0x004f_8960,
        dispatch::refs::word_108(e, this)
    );
    if state != 0
        && typed_call!(
            dispatch::FAMILY,
            0x004f_8960,
            dispatch::refs::word_108(e, this)
        ) != 4
    {
        return;
    }
    let heading = f32::from_bits(x87_quiet_bits(heading.to_bits()));
    typed_call!(FAMILY, 0x0093_1b60, movement::set_heading(e, this, heading));
}

// Typed from 008a6a40
/// `Actor::UnlockLockDoorsProcedure`: for an actor with a process (+0x68) whose slot 0x22c with 0
/// is false (`AL`), while the global object's flag (`0042ce10`) is clear, with a current package
/// (the process's slot 0x22c) that is no interrupt package (`00678610`) and a parent cell: the
/// door search with the lock callback (`005394a0`) or else the unlock one (`00670ed0`), then the
/// package's slot 0x13c with the actor, 0, -1.0 and 0; when that holds (`AL`) and the process's
/// slot 0x1bc does not, the lock search again with the process's slot 0x1c0 with 1
/// (`00670f40`), or else the unlock search (`00670f60`).
pub fn unlock_lock_doors_procedure(e: &mut Engine, this: Ptr) {
    let actor = this.addr();
    if process_of(e, actor) == 0 || e.vcall(actor, 0x22c, &args![0u32]).bool() {
        return;
    }
    let global = e.mem.u32(DOORS_GLOBAL);
    if typed_call!(
        extra_data::FAMILY,
        0x0042_ce10,
        extra_data::classes::flag_2_of_244(e, global)
    ) {
        return;
    }
    let process = process_of(e, actor);
    let package = e.vcall(process, 0x22c, &[]).u32();
    if package == 0
        || parent_cell(e, actor) == 0
        || typed_call!(
            forms::FAMILY,
            0x0067_8610,
            forms::package::is_interrupt_package(e, package)
        )
    {
        return;
    }
    if e.call(0x0053_94a0, &args![package]).bool() {
        search_around(e, actor, DOOR_CALLBACK_B);
    } else if typed_call!(
        forms::FAMILY,
        0x0067_0ed0,
        forms::package::pack_flag_40(e, package)
    ) {
        search_around(e, actor, DOOR_CALLBACK_A);
    }
    let minus_one = x87_quiet_bits(e.mem.u32(MINUS_ONE));
    if !e
        .vcall(package, 0x13c, &args![actor, 0u32, minus_one, 0u32])
        .bool()
    {
        return;
    }
    let process = acquire(e, actor);
    if e.vcall(process, 0x1bc, &[]).bool() {
        return;
    }
    if typed_call!(
        forms::FAMILY,
        0x0067_0f40,
        forms::package::pack_flag_20(e, package)
    ) {
        search_around(e, actor, DOOR_CALLBACK_B);
        let process = acquire(e, actor);
        e.vcall(process, 0x1c0, &args![1u32]);
    } else if typed_call!(
        forms::FAMILY,
        0x0067_0f60,
        forms::package::pack_flag_100(e, package)
    ) {
        search_around(e, actor, DOOR_CALLBACK_A);
    }
}

// Typed from 008a6ce0
/// `Actor::EvaluatePackage` (`thiscall`, `RET 8`): nothing while the actor's slot 0x22c with 1
/// holds (`AL`). With `now` 0 the evaluation is buffered (+0x145 set, +0x146 `reset_ai`) and a
/// process is told the hour before now. Otherwise the actor's slot 0x434 with 0 when `00493bb0`
/// holds; then with `reset_ai` 0, and the actor's slot 0x214 0, 4 or 9 (asked for each), the actor
/// stops moving (`008b3ab0`) and a process re-starts its package (slots 0x524, 0x118, 0x24) and,
/// with its word +0x28, is told the hour. With `reset_ai` set and a process (`008d8520`): its slot
/// 0x20c; the door searches for its current package (`00670f10`, `00670ef0`); its follower's
/// removal (slots 0x360, 0x128 and the follower's 0x100; `00422690` on the follower's extra list);
/// `Actor::EndInterruptPackage`, the current package's slot 0x234, leaving furniture
/// (`0088d640`); the package switch (slots 0x524, 0x4ec, 0x24); for an editor package
/// (`008814b0`) other than the new one its script action flag (`005ac750` with 0x800) and the
/// slots 0x59c and 0x5a8; the old package's form check (type 4 or `00441b00`); `0087faa0`; and by
/// the actor's slot 0x214: 4 with a package or 9, its slot 0x418; another but 0, `00931fb0`, the
/// process's slot 0x4c0, [`set_anim_action`] with -1 and 0 and the animation's group 0x14 cleared
/// (`00496080`, `00498910`). Then the hour as before, the process's slot 0x15c with the package's
/// initial target count when it has a target (`00671d10`, `00672930`), and both bytes cleared.
pub fn evaluate_package(e: &mut Engine, this: Ptr, now: u8, reset_ai: u8) {
    let actor = this.addr();
    if e.vcall(actor, 0x22c, &args![1u32]).bool() {
        return;
    }
    if now == 0 {
        e.mem.set_u8(actor.wrapping_add(EVP_BUFFERED), 1);
        e.mem.set_u8(actor.wrapping_add(RESET_AI), reset_ai);
        if process_of(e, actor) != 0 {
            tell_hour_before(e, actor);
        }
        return;
    }
    if alive_body(e, actor) {
        e.vcall(actor, 0x434, &args![0u32]);
    }
    if reset_ai == 0 {
        if e.vcall(actor, 0x214, &[]).u32() != 0
            && e.vcall(actor, 0x214, &[]).u32() != 4
            && e.vcall(actor, 0x214, &[]).u32() != 9
        {
            return;
        }
        typed_call!(
            FAMILY,
            0x008b_3ab0,
            actor_pathing::stop_moving(e, Ptr::new(actor))
        );
        if process_of(e, actor) != 0 {
            let process = process_of(e, actor);
            e.vcall(process, 0x524, &args![actor]);
            let process = process_of(e, actor);
            e.vcall(process, 0x118, &args![1u32]);
            let process = process_of(e, actor);
            e.vcall(process, 0x24, &args![actor, 1u32]);
            let process = process_of(e, actor);
            if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) != 0 {
                tell_hour_before(e, actor);
            }
        }
        e.mem.set_u8(actor.wrapping_add(EVP_BUFFERED), 0);
        e.mem.set_u8(actor.wrapping_add(RESET_AI), 0);
        return;
    }
    if acquire(e, actor) != 0 {
        change_package(e, this);
    }
    let process = process_of(e, actor);
    if process != 0 && typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) != 0 {
        tell_hour_before(e, actor);
    }
    let package = if process_of(e, actor) == 0 {
        0
    } else {
        let process = process_of(e, actor);
        e.vcall(process, 0x22c, &[]).u32()
    };
    if package != 0 && typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package)) != 0 {
        let count = typed_call!(
            forms::FAMILY,
            0x0067_2930,
            forms::package::initial_target_count(e, package)
        );
        let process = process_of(e, actor);
        e.vcall(process, 0x15c, &args![count]);
    }
    e.mem.set_u8(actor.wrapping_add(EVP_BUFFERED), 0);
    e.mem.set_u8(actor.wrapping_add(RESET_AI), 0);
}

/// [`evaluate_package`]'s whole change, for an actor with a process: every process is
/// `008d8520`'s, asked afresh for each slot, except the one the slot 0x4c0 is called on (+0x68).
fn change_package(e: &mut Engine, this: Ptr) {
    let actor = this.addr();
    let process = acquire(e, actor);
    e.vcall(process, 0x20c, &[]);
    let process = acquire(e, actor);
    if e.vcall(process, 0x22c, &[]).u32() != 0 {
        let process = acquire(e, actor);
        let package = e.vcall(process, 0x22c, &[]).u32();
        if typed_call!(
            forms::FAMILY,
            0x0067_0f10,
            forms::package::pack_flag_80(e, package)
        ) {
            search_around(e, actor, DOOR_CALLBACK_A);
        }
        if typed_call!(
            forms::FAMILY,
            0x0067_0ef0,
            forms::package::pack_flag_10(e, package)
        ) {
            search_around(e, actor, DOOR_CALLBACK_B);
        }
    }
    let process = acquire(e, actor);
    if e.vcall(process, 0x360, &[]).bool() {
        let mut follower = 0;
        let process = acquire(e, actor);
        if e.vcall(process, 0x128, &[]).u32() != 0 {
            let process = acquire(e, actor);
            let candidate = e.vcall(process, 0x128, &[]).u32();
            if e.vcall(candidate, 0x100, &[]).bool() {
                let process = acquire(e, actor);
                follower = e.vcall(process, 0x128, &[]).u32();
            }
        }
        if follower != 0 {
            let list = e.call(GET_EXTRA_LIST, &args![follower]).u32();
            typed_call!(
                extra_data::FAMILY,
                0x0042_2690,
                extra_data::followers::remove_follower(e, list, actor)
            );
        }
    }
    let editor = typed_call!(
        FAMILY,
        0x0088_14b0,
        actor_core_packages::current_editor_package(e, Ptr::new(actor))
    );
    typed_call!(
        FAMILY,
        0x0088_1680,
        actor_core_packages::end_interrupt_package(e, Ptr::new(actor), false)
    );
    let process = acquire(e, actor);
    let old = e.vcall(process, 0x22c, &[]).u32();
    let process = acquire(e, actor);
    if e.vcall(process, 0x22c, &[]).u32() != 0 {
        let process = acquire(e, actor);
        e.vcall(process, 0x234, &[]);
    }
    typed_call!(
        FAMILY,
        0x0088_d640,
        actor_p2_equip::get_out_of_furniture_quick(e, Ptr::new(actor))
    );
    let process = acquire(e, actor);
    e.vcall(process, 0x524, &args![actor]);
    let process = acquire(e, actor);
    e.vcall(process, 0x4ec, &args![0u32]);
    let process = acquire(e, actor);
    e.vcall(process, 0x24, &args![actor, 1u32]);
    let process = acquire(e, actor);
    let new = e.vcall(process, 0x22c, &[]).u32();
    if editor != 0 && new != editor {
        let list = e.call(GET_EXTRA_LIST, &args![actor]).u32();
        e.call(SET_ACTION_FLAG, &args![editor, list, 0x800u32]);
        let process = acquire(e, actor);
        e.vcall(process, 0x59c, &args![actor, editor]);
        let process = acquire(e, actor);
        e.vcall(process, 0x5a8, &args![0u32]);
    }
    if old != 0 && (package_type(e, old) == 4 || e.call(0x0044_1b00, &args![old]).bool()) {
        let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, actor));
        e.call(0x0040_1170, &args![form]);
    }
    typed_call!(
        FAMILY,
        0x0087_faa0,
        actor_core_values::end_movement(e, Ptr::new(actor))
    );
    match e.vcall(actor, 0x214, &[]).u32() {
        0 => {}
        4 => {
            let process = acquire(e, actor);
            if e.vcall(process, 0x22c, &[]).u32() != 0 {
                e.vcall(actor, 0x418, &[]);
            }
        }
        9 => {
            e.vcall(actor, 0x418, &[]);
        }
        _ => {
            typed_call!(
                FAMILY,
                0x0093_1fb0,
                mobile_object::set_chase_bip(e, Ptr::new(actor), 0u8)
            );
            let process = process_of(e, actor);
            e.vcall(process, 0x4c0, &args![actor, 0u32, 0u32, 0x7fu32]);
            typed_call!(FAMILY, 0x008a_73e0, set_anim_action(e, this, -1, 0));
            let anim = animation_of(e, this);
            if anim != 0 {
                e.call(ANIMATION_CLEAR_GROUP, &args![anim, 0x14u32, 0.0f32]);
                e.call(0x0049_8910, &args![anim, 1u32, 0u32]);
            }
        }
    }
}

// Typed from 008a73e0
/// `Actor::SetAnimAction` (`thiscall`, `RET 8`): before the process (+0x68) is told (its slot
/// 0x3ec with `action` and `sequence`), the animation's (`008b70d0`) upper-body group 2 is cleared
/// (`Animation::ClearGroup` with 0.0; for the player also its first-person animation's,
/// `00950a60` with 1) when the group in slot 2 (`004301b0`) is of type 0xaa (`005f2440`), unless
/// the anim action ([`actor_steps::anim_action`]) is 4, there is no animation or slot-2 value
/// (`00491040`), `action` is 7, the sequence's anim group (`0048f7f0`, `005f2420`) has the entry 2
/// in table `011977e0`, or `action` is a weapon one (2, 4 to 6, signed) that the process's weapon
/// form (slot 0x148, its +8) does not allow (`006450c0`). Before the slot, with users of the hooks,
/// JIP LN NVSE's ReloadWeapon seam (`0x8A7549`) and SetAnimAction seam (`0x8A7551`, whose answer
/// skips the slot), each with the actor, the action and the sequence.
pub fn set_anim_action(e: &mut Engine, this: Ptr, action: i32, sequence: u32) {
    let actor = this.addr();
    let anim = animation_of(e, this);
    let current = typed_call!(FAMILY, 0x008a_7570, actor_steps::anim_action(e, this));
    'clear: {
        if current == 4
            || anim == 0
            || e.call(ANIMATION_SLOT_VALUE, &args![anim, 2u32]).u32() == 0
            || action == 7
        {
            break 'clear;
        }
        if sequence != 0 {
            let group = e.call(SEQUENCE_ANIM_GROUP, &args![sequence]).u32();
            let index = typed_call!(
                animation::FAMILY,
                0x005f_2420,
                animation::anim_group::kind(e, Ptr::new(group))
            );
            if e.mem
                .u32(ANIM_GROUP_TABLE.wrapping_add(index.wrapping_mul(0x24)))
                == 2
            {
                break 'clear;
            }
        }
        let process = process_of(e, actor);
        let weapon = if e.vcall(process, 0x148, &[]).u32() != 0 {
            let process = process_of(e, actor);
            let weapon = e.vcall(process, 0x148, &[]).u32();
            typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, weapon))
        } else {
            0
        };
        if (action == 2 || (4..=6).contains(&action))
            && weapon != 0
            && !typed_call!(
                game_update::FAMILY,
                0x0064_50c0,
                game_update::readers::is_melee(e, weapon)
            )
        {
            break 'clear;
        }
        let group = typed_call!(
            extra_data::FAMILY,
            0x0043_01b0,
            extra_data::objects::sequence_word(e, anim, 2)
        );
        if typed_call!(
            animation::FAMILY,
            0x005f_2440,
            animation::anim_group::type_of(e, group)
        ) != 0xaa
        {
            break 'clear;
        }
        e.call(ANIMATION_CLEAR_GROUP, &args![anim, 2u32, 0.0f32]);
        if actor == e.mem.u32(PLAYER) {
            let player = e.mem.u32(PLAYER);
            let first_person = typed_call!(
                game_update::FAMILY,
                0x0095_0a60,
                game_update::player_steps::animation(e, player, 1)
            );
            e.call(ANIMATION_CLEAR_GROUP, &args![first_person, 2u32, 0.0f32]);
        }
    }
    if process_of(e, actor) == 0 {
        return;
    }
    let words = [actor, action as u32, sequence];
    if e.hook_users(Hook::ReloadWeapon) != 0 {
        e.site(0x008a_7549, &words);
    }
    if e.hook_users(Hook::SetAnimAction) != 0 && e.site(0x008a_7551, &words).is_some() {
        return;
    }
    let process = process_of(e, actor);
    e.vcall(process, 0x3ec, &args![action, sequence]);
}

// Typed from 008a75a0
/// The actor runs a new package of type 0x1a at itself, unless the change is not allowed (the
/// extra data's two tests, or a running package of type 0x1a): with the process's slot 0x4d0 at
/// 0x7f the process's slot 0x4c0 (the actor, 0, 0, 0x7f) instead. The package
/// (`TESPackage::CreatePackage`) gets a `PackageLocation` (0xc bytes, `0067f030`; null when the
/// allocation fails) referring to the actor (`0067f3c0`, called on it either way), set as its
/// location (`00671d30`), with `00670b30(1)` on it when there is one, then is installed with flag
/// 0x15.
pub fn start_package_at_self(e: &mut Engine, this: Ptr) {
    let actor = this.addr();
    if !package_change_allowed(e, actor) {
        return;
    }
    let process = process_of(e, actor);
    if e.vcall(process, 0x4d0, &[]).u32() == 0x7f {
        let process = process_of(e, actor);
        e.vcall(process, 0x4c0, &args![actor, 0u32, 0u32, 0x7fu32]);
        return;
    }
    let package = new_package(e, 0x1a);
    let block = typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, 0xc)).addr();
    let location = if block != 0 {
        e.call(0x0067_f030, &args![block]).u32()
    } else {
        0
    };
    e.call(0x0067_f3c0, &args![location, actor]);
    typed_call!(
        forms::FAMILY,
        0x0067_1d30,
        forms::package::set_location(e, package, location)
    );
    if location != 0 {
        e.call(0x0067_0b30, &args![location, 1u32]);
    }
    install_package(e, actor, package, 0x15);
}

// Typed from 008a7760
/// The actor runs a new back-up package (type 0x27), under the same conditions as
/// [`start_package_at_self`] without the slot 0x4d0 test: cast to `BackUpPackage`
/// (`__RTDynamicCast`), it is initialized (`BackUpPackage::InitializeBackUpPackage`, `009ed0d0`)
/// with the actor, its parent cell and the player, then installed with flag 0x30.
pub fn start_back_up_package(e: &mut Engine, this: Ptr) {
    let actor = this.addr();
    if !package_change_allowed(e, actor) {
        return;
    }
    let package = new_package(e, 0x27);
    let back_up = typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(e, package, 0, TYPE_TES_PACKAGE, TYPE_BACK_UP_PACKAGE, 0)
    );
    if back_up != 0 {
        let player = e.mem.u32(PLAYER);
        let cell = parent_cell(e, actor);
        e.call(0x009e_d0d0, &args![back_up, actor, cell, player]);
    }
    install_package(e, actor, package, 0x30);
}
