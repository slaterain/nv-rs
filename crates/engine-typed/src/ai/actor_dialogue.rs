//! `Actor`'s conversations and animation groups (part 5 of the `Actor` source unit,
//! `008b1910` to `008b2c30`): the talking actor recorded and handed to the process (`008b1910`),
//! the conversation started from a package (`008b19c0`) and the scripted one with a partner
//! (`008b2170`) with their dialogue package's byte setters (`008b2860`, `008b2880`, `008b28a0`)
//! and the package flag test (`008b1ff0`), an animation group and its follow-ups played
//! (`008b28c0`) with the iron sights group step (`008b2b60`) and its two item tests (`008b2bf0`,
//! `008b2c10`), and the player's weapon node rotation scaled (`008b2c30`).
//!
//! **Native.** Between these the calls are typed calls, and so are the other families' typed
//! callees (the leaves, the talking-actor extra data, the packages' getters and setters and their
//! targets, `operator new`, the animation groups' tests, the player's animation, the setting
//! reader, the scene's 3D, collision word and cast, the matrix product, the conversation's
//! deleting destructor), and the gun skill cache (`008b0dd0`, [`super::actor_reactions`]). Every
//! slot is called through the slot, and every other callee by address, as the exe calls it. The stack frames the callees
//! read (the two package locations, the matrices and the angles) are the translation's.
//!
//! **Threads and floats.** These run on main and on the AI threads. The scale of the weapon node
//! (the cache times a setting, then each angle times the scale) is the exe's `FLD`, `FMUL dword`,
//! `FSTP dword` at the running thread's precision (`engine_core::x87`); the second location's
//! radius is the exe's `FADD` of the setting and the count, truncated to 64 bits (`FISTP qword`
//! under the chop mode), at the same precision. The item value's test is the exe's `FCOMP` against
//! the double 0.0; every other float is moved.

use super::base_process::low_half;
use super::{
    actor_frame, actor_p3, actor_p6, actor_p7, actor_reactions, actor_steps,
    mobile_object_dialogue, movement, word_as, FAMILY,
};
use crate::{
    ai_queries, animation, cell_refs, crt, dispatch, extra_data, forms, game_update, interface,
};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{fistp_chop64, x87_add, x87_load32, x87_mul_store32};
use engine_core::{args, typed_call, Engine};
use std::cmp::Ordering;

/// The player (the global word).
const PLAYER: u32 = 0x011d_ea3c;
/// 0.0 as a double, which the item value is compared with.
const ZERO_DOUBLE: u32 = 0x0101_2060;
/// The actor's process (+0x68).
const PROCESS: u32 = 0x68;
/// The settings: the second location's added radius, the weapon node's scale.
const RADIUS_SETTING: u32 = 0x011c_cf38;
const SCALE_SETTING: u32 = 0x011c_ec34;
/// The weapon node names by the item's kind, the identity matrix the rotation starts from, and
/// the classes the collision object is cast to (`bhkBlendCollisionObject`,
/// `bhkBlendCollisionObjectAddRotation`).
const NODE_NAMES: u32 = 0x0118_a838;
const IDENTITY: u32 = 0x011a_9448;
const BLEND_COLLISION: u32 = 0x0126_7e64;
const ADD_ROTATION: u32 = 0x0126_81cc;

/// The callees called by address (not typed yet).
const EXTRA_LIST: u32 = 0x005d_43c0;
const FORM_TOPIC_OWNER: u32 = 0x0051_6bf0;
const FORM_KIND: u32 = 0x0040_1170;
const DIALOGUE_PACKAGE_CONSTRUCTOR: u32 = 0x009e_dd80;
const SET_PACKAGE_FLAG_A: u32 = 0x0082_6b40;
const SET_PACKAGE_FLAG_B: u32 = 0x0082_6b90;
const SET_PACKAGE_PRIORITY: u32 = 0x0098_4f60;
const TARGET_RELEASE: u32 = 0x007b_3fa0;
const SET_BS_BOUND: u32 = 0x005c_8a30;
const SET_DIALOGUE_PARTNER: u32 = 0x0057_bd60;
const LIMB_DISMEMBERED: u32 = 0x0057_3090;
const CONVERSATION_CONSTRUCTOR: u32 = 0x0083_b850;
const CONVERSATION_FIRST_ITEM: u32 = 0x0083_b9a0;
const PACKAGE_LOCATION_CONSTRUCTOR: u32 = 0x0067_f030;
const PACKAGE_LOCATION_COPY: u32 = 0x0067_f4d0;
const PACKAGE_LOCATION_SET_REFERENCE: u32 = 0x0067_f3c0;
const PACKAGE_LOCATION_SET_RADIUS: u32 = 0x0067_f1f0;
const PACKAGE_LOCATION_DESTRUCTOR: u32 = 0x0067_f110;
const ITEM_VALUE: u32 = 0x0050_8070;
const PICK_BEST_ANIMATION: u32 = 0x0049_5740;
const PLAY_GROUP: u32 = 0x0049_4740;
const CLEAR_GROUP: u32 = 0x0049_6080;
const ANIMATION_TIME: u32 = 0x0045_3700;
const ITEM_KIND: u32 = 0x0044_6390;
const WEAPON_NODE_NAME: u32 = 0x008d_6970;
const FIND_NODE: u32 = 0x004a_ae30;
const NI_NEW: u32 = 0x00aa_13e0;
const ADD_ROTATION_CONSTRUCTOR: u32 = 0x00c8_ffd0;
const SET_COLLISION_OBJECT: u32 = 0x0062_bc90;
const ADD_ROTATION_COPY: u32 = 0x00c9_0090;
const TO_EULER_ANGLES: u32 = 0x00a5_92c0;
const FROM_EULER_ANGLES: u32 = 0x00a5_9540;
const SET_ROTATION: u32 = 0x004f_0110;

/// The actor's process (its word +0x68, read afresh where the exe reads it).
fn process_of(e: &Engine, actor: u32) -> u32 {
    e.mem.u32(actor.wrapping_add(PROCESS))
}

/// The actor's process through `008d8520`.
fn fetched_process(e: &mut Engine, actor: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor))
}

/// A slot of the actor's process, the process fetched through `008d8520` first.
fn process_slot(e: &mut Engine, actor: u32, slot: u32, words: &[u32]) -> u32 {
    let process = fetched_process(e, actor);
    e.vcall(process, slot, words).u32()
}

/// The talking-actor extra of `talker` recorded (`0042e060` with `form`) and read back
/// (`0042e110`).
fn record_talking_actor(e: &mut Engine, talker: u32, form: u32) -> u32 {
    let extra = e.call(EXTRA_LIST, &args![talker]).u32();
    typed_call!(
        extra_data::FAMILY,
        0x0042_e060,
        extra_data::more_setters::set_talking_actor(e, extra, form, talker)
    );
    let extra = e.call(EXTRA_LIST, &args![talker]).u32();
    typed_call!(
        extra_data::FAMILY,
        0x0042_e110,
        extra_data::more_setters::talking_actor(e, extra)
    )
}

/// `operator new` of `size` bytes.
fn allocate(e: &mut Engine, size: u32) -> u32 {
    typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, size)).addr()
}

/// A new `PackageTarget` (`0067ff70` on 0x10 bytes), or null when the allocation fails.
fn new_package_target(e: &mut Engine) -> u32 {
    let memory = allocate(e, 0x10);
    if memory == 0 {
        return 0;
    }
    typed_call!(
        forms::FAMILY,
        0x0067_ff70,
        forms::package_target::construct(e, memory)
    )
}

/// The package's target set to `target` (`00672fc0`), then the target released (`007b3fa0`).
fn set_target_and_release(e: &mut Engine, package: u32, target: u32) {
    typed_call!(
        forms::FAMILY,
        0x0067_2fc0,
        forms::package::set_target(e, package, target)
    );
    if target != 0 {
        e.call(TARGET_RELEASE, &args![target, 1u32]);
    }
}

/// The package's target holder (`00671d10`).
fn target_holder(e: &mut Engine, package: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package))
}

/// The player's first-person animation (`00950a60` on the player).
fn first_person_animation(e: &mut Engine) -> u32 {
    let player = e.mem.u32(PLAYER);
    typed_call!(
        game_update::FAMILY,
        0x0095_0a60,
        game_update::player_steps::animation(e, player, 1)
    )
}

/// The value a setting holds (`00403e20` gives its address).
fn setting(e: &mut Engine, setting: u32) -> u32 {
    let at = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, setting)
    );
    e.mem.u32(at)
}

/// The item value of the process's item (slot 0x148, `0044ddc0`), or 0 without an item.
fn process_item_value(e: &mut Engine, process: u32) -> u32 {
    let item = e.vcall(process, 0x148, &[]).u32();
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item))
}

// Typed from 008b1910
/// The talking actor of `talker` recorded in its extra data (with the form `007af430` gives),
/// `talker`'s slot 0x48 with 0x80000000, then the extra read back: when there is one its word
/// +0xc is stored at `out` and is the answer, replaced by the form's topic owner (`00516bf0`) when
/// that is not null; otherwise the answer is `talker`. The process's slot 0x12c gets the answer
/// (`thiscall`, `RET 8`).
pub fn set_talker(e: &mut Engine, this: Ptr, talker: Ptr, out: Ptr) -> u32 {
    let talker = talker.addr();
    let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, talker));
    let extra = e.call(EXTRA_LIST, &args![talker]).u32();
    typed_call!(
        extra_data::FAMILY,
        0x0042_e060,
        extra_data::more_setters::set_talking_actor(e, extra, form, talker)
    );
    e.vcall(talker, 0x48, &args![0x8000_0000u32]);
    let extra = e.call(EXTRA_LIST, &args![talker]).u32();
    let talking = typed_call!(
        extra_data::FAMILY,
        0x0042_e110,
        extra_data::more_setters::talking_actor(e, extra)
    );
    let mut result = talker;
    if talking != 0 {
        result = e.mem.u32(talking.wrapping_add(0xc));
        let value = e.mem.u32(talking.wrapping_add(0xc));
        e.mem.set_u32(out.addr(), value);
        if e.call(FORM_TOPIC_OWNER, &args![form]).u32() != 0 {
            result = e.call(FORM_TOPIC_OWNER, &args![form]).u32();
        }
    }
    let process = process_of(e, this.addr());
    e.vcall(process, 0x12c, &args![result]);
    result
}

// Typed from 008b1ff0
/// Whether bit 1 of the word +0x1c is set (the package flag `008b19c0` copies; `AL`).
pub fn package_flag_2(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr().wrapping_add(0x1c)) & 2 != 0
}

// Typed from 008b19c0
/// Starts a conversation from the package `source` (`thiscall`, `RET 4`, `AL`): the talk partner
/// from the process (slot 0x128, the process asked through slot 0x8c first when there is none),
/// the partner itself when it is a mobile object (its slot 0xfc) or the talking actor of its extra
/// data when its form kind is 0x16; false without a partner that has a process. A dialogue package
/// (`DialoguePackage`, type 0x1c) is built with the source's settings (flags, location, topic,
/// second location, a target on the partner, the do-not-control, field of view and no-headtrack
/// settings) and run by this actor and, when the source controls the target and has no second
/// location, by a partner that is neither the player nor this actor. The exe's block at
/// `008b1afc` (a partner found through slot 0x300) can't run: the partner is still null there.
pub fn start_conversation(e: &mut Engine, this: Ptr, source: u32) -> bool {
    let actor = this.addr();
    let process = fetched_process(e, actor);
    e.vcall(process, 0x22c, &[]);
    let process = process_of(e, actor);
    let talker = e.vcall(process, 0x128, &[]).u32();
    let mut partner = 0u32;
    let mut partner_extra = 0u32;
    if talker == 0 {
        let process = fetched_process(e, actor);
        e.vcall(process, 0x8c, &args![actor]);
    }
    let process = process_of(e, actor);
    let talker = e.vcall(process, 0x128, &[]).u32();
    if talker == 0 {
        return false;
    }
    if e.vcall(talker, 0xfc, &[]).bool() {
        partner = talker;
    } else {
        let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, talker));
        if e.call(FORM_KIND, &args![form]).u32() == 0x16 {
            let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, talker));
            let talking = record_talking_actor(e, talker, form);
            partner = e.mem.u32(talking.wrapping_add(0xc));
            partner_extra = partner;
        }
    }
    if partner == 0 || fetched_process(e, partner) == 0 {
        return false;
    }
    if partner != actor {
        e.vcall(partner, 0x288, &[]);
    }
    let topic = typed_call!(
        forms::FAMILY,
        0x0067_2760,
        forms::package::dialogue_topic(e, source)
    );
    let process = process_of(e, actor);
    e.vcall(process, 0x214, &[]);
    if !typed_call!(
        forms::FAMILY,
        0x0067_a690,
        forms::package_flags::pack_flag_100000(e, source)
    ) && typed_call!(
        forms::FAMILY,
        0x0067_2800,
        forms::package::dialogue_no_headtrack(e, source)
    ) == 0
    {
        process_slot(e, actor, 0x644, &args![1u32]);
        process_slot(e, actor, 0x634, &args![partner]);
    }
    let memory = allocate(e, 0xd0);
    let package = if memory != 0 {
        let getter_is_zero = typed_call!(
            FAMILY,
            0x005f_36f0,
            movement::word_at_34(e, Ptr::new(source))
        ) == 0;
        e.call(
            DIALOGUE_PACKAGE_CONSTRUCTOR,
            &args![
                memory,
                0u32,
                actor,
                partner,
                partner_extra,
                0u32,
                getter_is_zero
            ],
        )
        .u32()
    } else {
        0
    };
    if source != 0 {
        typed_call!(
            forms::FAMILY,
            0x0067_a1b0,
            forms::package_flags::copy_flags_from(e, package, source)
        );
    }
    typed_call!(
        forms::FAMILY,
        0x0067_0fc0,
        forms::package::set_pack_type(e, package, 0x1c)
    );
    let flag = typed_call!(FAMILY, 0x008b_1ff0, package_flag_2(e, Ptr::new(source)));
    e.call(SET_PACKAGE_FLAG_A, &args![package, flag]);
    let flag = typed_call!(
        forms::FAMILY,
        0x0067_efd0,
        forms::package_list::is_missable(e, source)
    );
    e.call(SET_PACKAGE_FLAG_B, &args![package, flag]);
    e.call(SET_PACKAGE_PRIORITY, &args![package, 10u32]);
    let location = typed_call!(
        ai_queries::FAMILY,
        0x0055_b980,
        ai_queries::queries::word_at_2c(e, source)
    );
    typed_call!(
        forms::FAMILY,
        0x0067_1d30,
        forms::package::set_location(e, package, location)
    );
    e.mem.set_u32(package.wrapping_add(0x8c), topic);
    if typed_call!(
        forms::FAMILY,
        0x0067_2dd0,
        forms::package::second_location(e, source)
    ) != 0
    {
        let second = typed_call!(
            forms::FAMILY,
            0x0067_2dd0,
            forms::package::second_location(e, source)
        );
        typed_call!(
            forms::FAMILY,
            0x0067_1e10,
            forms::package::set_second_location(e, package, second)
        );
    }
    let target = new_package_target(e);
    typed_call!(
        forms::FAMILY,
        0x0068_0110,
        forms::package_target::set_targ_reference(e, target, partner)
    );
    typed_call!(
        forms::FAMILY,
        0x0068_00b0,
        forms::package_target::set_targ_type(e, target, 0)
    );
    let holder = target_holder(e, source);
    let value = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, holder));
    typed_call!(
        cell_refs::FAMILY,
        0x0040_3550,
        cell_refs::extra_list::set_next(e, target, value)
    );
    set_target_and_release(e, package, target);
    let flag = typed_call!(
        forms::FAMILY,
        0x0067_27b0,
        forms::package::dialogue_do_not_control_target(e, source)
    );
    typed_call!(
        forms::FAMILY,
        0x0067_2aa0,
        forms::package::set_dialogue_do_not_control_target(e, package, flag)
    );
    let fov = typed_call!(
        forms::FAMILY,
        0x0067_2850,
        forms::package::dialogue_fov(e, source)
    );
    typed_call!(
        forms::FAMILY,
        0x0067_2c40,
        forms::package::set_dialogue_fov(e, package, fov)
    );
    let topic = typed_call!(
        forms::FAMILY,
        0x0067_2760,
        forms::package::dialogue_topic(e, source)
    );
    typed_call!(
        forms::FAMILY,
        0x0067_29d0,
        forms::package::set_dialogue_topic(e, package, topic)
    );
    let flag = typed_call!(
        forms::FAMILY,
        0x0067_2800,
        forms::package::dialogue_no_headtrack(e, source)
    );
    typed_call!(
        forms::FAMILY,
        0x0067_2b70,
        forms::package::set_dialogue_no_headtrack(e, package, flag)
    );
    process_slot(e, actor, 0x28, &[]);
    let player = e.mem.u32(PLAYER);
    e.call(SET_BS_BOUND, &args![player, package]);
    process_slot(e, actor, 0x710, &args![actor]);
    e.vcall(actor, 0x2f4, &args![package, 0u32, 1u32]);
    if process_slot(e, actor, 0x280, &[]) != 1 {
        process_slot(e, actor, 0x238, &args![1u32]);
    }
    let process = process_of(e, actor);
    e.vcall(process, 0x12c, &args![partner]);
    for _ in 0..2 {
        let process = process_of(e, actor);
        typed_call!(
            dispatch::FAMILY,
            0x0048_3710,
            dispatch::refs::nothing_1(e, process)
        );
    }
    e.call(SET_DIALOGUE_PARTNER, &args![actor, partner]);
    if typed_call!(
        forms::FAMILY,
        0x0067_27b0,
        forms::package::dialogue_do_not_control_target(e, source)
    ) == 0
        && typed_call!(
            forms::FAMILY,
            0x0067_2dd0,
            forms::package::second_location(e, source)
        ) == 0
    {
        if partner != e.mem.u32(PLAYER) && partner != actor {
            process_slot(e, partner, 0x710, &args![partner]);
            let current = typed_call!(
                ai_queries::FAMILY,
                0x0093_44a0,
                ai_queries::queries::current_package(e, actor)
            );
            e.vcall(partner, 0x2f4, &args![current, 0u32, 1u32]);
            process_slot(e, partner, 0x12c, &args![partner]);
            process_slot(e, partner, 0x288, &args![partner, 1u32]);
            e.call(SET_DIALOGUE_PARTNER, &args![partner, actor]);
        } else if !e.vcall(partner, 0x22c, &args![0u32]).bool()
            && partner != e.mem.u32(PLAYER)
            && partner != actor
        {
            process_slot(e, actor, 0x288, &args![actor, 3u32]);
            return true;
        }
    }
    let process = process_of(e, actor);
    let result = e.vcall(process, 0x90, &args![actor, 1u32]).u32();
    e.mem.set_u32(package.wrapping_add(0x9c), result);
    true
}

// Typed from 008b2170
/// Starts a scripted conversation with `partner` (`thiscall`, `RET 0x24`, `AL`): a `Conversation`
/// on `topic` (unless the partner is the player) and a dialogue package (`DialoguePackage`, type
/// 0x1c) set up from the arguments and the process's current package (slot 0x22c), run by this
/// actor and, unless `option_c` without `option_d`, by a partner that is neither the player nor
/// this actor; true.
///
/// False without a process, a partner or the partner's process, for a mobile partner entering
/// furniture (`008c13d0`), for this actor while its slot 0x22c answers true and limb 1 or 2 is
/// dismembered, when the conversation has no first item (it is deleted), and when the partner
/// doesn't take the package (this actor's slot 0x288 is told). `location` and `second_location`
/// are copied into two `PackageLocation`s on the stack, the second with the radius
/// `00676280` gives plus a setting.
#[allow(clippy::too_many_arguments)]
pub fn start_scripted_conversation(
    e: &mut Engine,
    this: Ptr,
    partner: Ptr,
    location: Ptr,
    second_location: Ptr,
    head_track: bool,
    option_a: bool,
    option_b: bool,
    topic: u32,
    option_c: bool,
    option_d: bool,
) -> bool {
    let actor = this.addr();
    let partner = partner.addr();
    if fetched_process(e, actor) == 0 {
        return false;
    }
    let current_package = process_slot(e, actor, 0x22c, &[]);
    let mut mobile = 0u32;
    if partner != 0 && e.vcall(partner, 0x100, &[]).bool() {
        mobile = partner;
    }
    if partner == 0
        || (mobile != 0
            && typed_call!(
                FAMILY,
                0x008c_13d0,
                actor_p7::is_trying_to_enter_furniture(e, word_as(mobile))
            ))
        || fetched_process(e, partner) == 0
    {
        return false;
    }
    if e.vcall(actor, 0x22c, &args![0u32]).bool()
        && (e.call(LIMB_DISMEMBERED, &args![actor, 1u32]).bool()
            || e.call(LIMB_DISMEMBERED, &args![actor, 2u32]).bool())
    {
        return false;
    }
    let mut conversation = 0u32;
    if partner != e.mem.u32(PLAYER) {
        let memory = allocate(e, 0xc);
        if memory != 0 {
            conversation = e
                .call(
                    CONVERSATION_CONSTRUCTOR,
                    &args![memory, actor, partner, topic],
                )
                .u32();
        }
    }
    typed_call!(
        FAMILY,
        0x0093_4250,
        mobile_object_dialogue::stop_current_dialogue(e, Ptr::new(actor))
    );
    let process = process_of(e, actor);
    e.vcall(process, 0x214, &[]);
    if partner != e.mem.u32(PLAYER) && !e.call(CONVERSATION_FIRST_ITEM, &args![conversation]).bool()
    {
        if conversation != 0 {
            typed_call!(
                interface::FAMILY,
                0x0079_8450,
                interface::map_menu_p2::fn_00798450(e, Ptr::new(conversation), 1)
            );
        }
        return false;
    }
    if head_track {
        process_slot(e, actor, 0x644, &args![1u32]);
        process_slot(e, actor, 0x634, &args![partner]);
        process_slot(e, partner, 0x644, &args![1u32]);
        process_slot(e, partner, 0x634, &args![actor]);
    }
    let memory = allocate(e, 0xd0);
    let package = if memory != 0 {
        e.call(
            DIALOGUE_PACKAGE_CONSTRUCTOR,
            &args![memory, conversation, actor, partner, 0u32, 1u32, 1u32],
        )
        .u32()
    } else {
        0
    };
    e.mem.set_u32(package.wrapping_add(0x8c), topic);
    if current_package != 0 {
        typed_call!(
            forms::FAMILY,
            0x0067_a1b0,
            forms::package_flags::copy_flags_from(e, package, current_package)
        );
    }
    typed_call!(
        forms::FAMILY,
        0x0067_0fc0,
        forms::package::set_pack_type(e, package, 0x1c)
    );
    e.call(SET_PACKAGE_FLAG_A, &args![package, 1u32]);
    e.call(SET_PACKAGE_FLAG_B, &args![package, 1u32]);
    typed_call!(
        forms::FAMILY,
        0x0067_29d0,
        forms::package::set_dialogue_topic(e, package, topic)
    );
    typed_call!(
        FAMILY,
        0x008b_2860,
        set_byte_be(e, Ptr::new(package), u8::from(option_a))
    );
    typed_call!(
        FAMILY,
        0x008b_2880,
        set_byte_bf(e, Ptr::new(package), u8::from(option_c))
    );
    typed_call!(
        forms::FAMILY,
        0x0067_2aa0,
        forms::package::set_dialogue_do_not_control_target(e, package, u8::from(option_c))
    );
    typed_call!(
        forms::FAMILY,
        0x0067_a6b0,
        forms::package_flags::set_pack_flag_100000(e, package, u8::from(!head_track))
    );
    typed_call!(
        FAMILY,
        0x008b_28a0,
        set_byte_c0(e, Ptr::new(package), u8::from(option_d))
    );
    e.with_stack(0xc4, |e, frame| {
        let (first, second) = (frame.addr() + 0x90, frame.addr() + 0x9c);
        e.call(PACKAGE_LOCATION_CONSTRUCTOR, &args![first]);
        if !location.is_null() {
            e.call(PACKAGE_LOCATION_COPY, &args![first, location, 1u32]);
        }
        e.call(PACKAGE_LOCATION_SET_REFERENCE, &args![first, actor]);
        typed_call!(
            forms::FAMILY,
            0x0067_1d30,
            forms::package::set_location(e, package, first)
        );
        e.call(PACKAGE_LOCATION_CONSTRUCTOR, &args![second]);
        if !second_location.is_null() {
            e.call(PACKAGE_LOCATION_COPY, &args![second, second_location, 1u32]);
        }
        let result = scripted_package_run(
            e, actor, partner, package, second, option_a, option_b, option_c, option_d,
        );
        e.call(PACKAGE_LOCATION_DESTRUCTOR, &args![second]);
        e.call(PACKAGE_LOCATION_DESTRUCTOR, &args![first]);
        result
    })
}

/// [`start_scripted_conversation`] from the second location's radius on: the target, the
/// package's run by this actor and the partner's; false when the partner doesn't take it.
#[allow(clippy::too_many_arguments)]
fn scripted_package_run(
    e: &mut Engine,
    actor: u32,
    partner: u32,
    package: u32,
    second: u32,
    option_a: bool,
    option_b: bool,
    option_c: bool,
    option_d: bool,
) -> bool {
    let count = typed_call!(
        forms::FAMILY,
        0x0067_6280,
        forms::package_place::location_radius_for(e, package, actor)
    );
    let added = setting(e, RADIUS_SETTING);
    let sum = x87_add(x87_load32(added), f64::from(count as u32));
    let [b0, b1, b2, b3, ..] = fistp_chop64(sum).to_le_bytes();
    let radius = u32::from_le_bytes([b0, b1, b2, b3]);
    e.call(PACKAGE_LOCATION_SET_RADIUS, &args![second, radius]);
    typed_call!(
        forms::FAMILY,
        0x0067_1e10,
        forms::package::set_second_location(e, package, second)
    );
    let target = new_package_target(e);
    set_target_and_release(e, package, target);
    e.call(SET_PACKAGE_PRIORITY, &args![package, 10u32]);
    let holder = target_holder(e, package);
    typed_call!(
        forms::FAMILY,
        0x0068_00b0,
        forms::package_target::set_targ_type(e, holder, 0)
    );
    let holder = target_holder(e, package);
    typed_call!(
        forms::FAMILY,
        0x0068_0110,
        forms::package_target::set_targ_reference(e, holder, partner)
    );
    let kind = process_slot(e, actor, 0x4bc, &[]);
    let holder = target_holder(e, package);
    let value = if kind == 4 { 0xc8 } else { 0x5a };
    typed_call!(
        cell_refs::FAMILY,
        0x0040_3550,
        cell_refs::extra_list::set_next(e, holder, value)
    );
    process_slot(e, actor, 0x28, &[]);
    e.vcall(actor, 0x2f4, &args![package, 1u32, 1u32]);
    e.call(SET_DIALOGUE_PARTNER, &args![actor, partner]);
    if option_a {
        let process = process_of(e, actor);
        e.vcall(process, 0x288, &args![actor, 2u32]);
    } else if option_b {
        let process = process_of(e, actor);
        e.vcall(process, 0x288, &args![actor, 1u32]);
    }
    for _ in 0..2 {
        let process = process_of(e, actor);
        typed_call!(
            dispatch::FAMILY,
            0x0048_3710,
            dispatch::refs::nothing_1(e, process)
        );
    }
    if partner != e.mem.u32(PLAYER) && partner != actor && (!option_c || option_d) {
        e.vcall(partner, 0x2f4, &args![package, 1u32, 1u32]);
        if typed_call!(
            ai_queries::FAMILY,
            0x0093_44a0,
            ai_queries::queries::current_package(e, partner)
        ) != package
        {
            e.vcall(actor, 0x288, &[]);
            return false;
        }
        e.call(SET_DIALOGUE_PARTNER, &args![partner, actor]);
        let state = if option_a { 2u32 } else { 1 };
        process_slot(e, partner, 0x288, &args![partner, state]);
    }
    true
}

// Typed from 008b2860
/// The dialogue package's byte +0xbe set (`thiscall`, `RET 4`).
pub fn set_byte_be(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr().wrapping_add(0xbe), value);
}

// Typed from 008b2880
/// The dialogue package's byte +0xbf set (`thiscall`, `RET 4`).
pub fn set_byte_bf(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr().wrapping_add(0xbf), value);
}

// Typed from 008b28a0
/// The dialogue package's byte +0xc0 set (`thiscall`, `RET 4`).
pub fn set_byte_c0(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr().wrapping_add(0xc0), value);
}

// Typed from 008b28c0
/// Plays the animation group `anim_group` on `animation` (`thiscall`, `RET 8`): for an attack or
/// aim group (`005f2540`, `005f2630`) the group and the two after it, else the one. With the iron
/// sights (`008bbc10`) an attack or aim group is first stepped by [`iron_sights_group`]. The first
/// is looked up with `Actor::GetAnimGroup` (`00897910`; an iron sights type whose found group is
/// three below steps both back by three), the later ones continue from the best found
/// (`00495740`); one whose type (`005f2440`) is not the group's is none. A group found is played
/// (`00494740`), none clears the layer `i + 4` (`00496080`); unless `animation` is the player's
/// first-person one the process's slot 0x424 is told each. Then the process's slot 0x428.
pub fn play_anim_group(e: &mut Engine, this: Ptr, anim_group: u32, animation: Ptr) {
    let actor = this.addr();
    let mut anim_group = anim_group;
    let mut best: u16 = 0xff;
    let attack_or_aim = typed_call!(
        animation::FAMILY,
        0x005f_2540,
        animation::anim_group::is_attack(e, low_half(anim_group))
    ) || typed_call!(
        animation::FAMILY,
        0x005f_2630,
        animation::anim_group::is_aim(e, low_half(anim_group))
    );
    let count = if attack_or_aim { 3i32 } else { 1 };
    for i in 0..count {
        let index = i as u32;
        let mut group = anim_group;
        let mut found: u16 = 0xff;
        let process = process_of(e, actor);
        let item_value = if e.vcall(process, 0x148, &[]).u32() != 0 {
            let process = process_of(e, actor);
            process_item_value(e, process)
        } else {
            0
        };
        if group != 0xff {
            if attack_or_aim
                && (typed_call!(
                    FAMILY,
                    0x008b_bc10,
                    actor_p6::iron_sights(e, Ptr::new(actor))
                ) != 0)
            {
                group = typed_call!(
                    FAMILY,
                    0x008b_2b60,
                    iron_sights_group(
                        e,
                        this,
                        animation.addr(),
                        anim_group as i32,
                        Ptr::new(item_value)
                    )
                ) as u32;
                group = group.wrapping_add(index);
            } else {
                group = anim_group.wrapping_add(index);
            }
            if i == 0 {
                found = typed_call!(
                    FAMILY,
                    0x0089_7910,
                    actor_p3::actor_get_anim_group(
                        e,
                        Ptr::new(actor),
                        word_as(group),
                        0u32,
                        0u8,
                        animation
                    )
                );
                best = found;
                if attack_or_aim
                    && typed_call!(
                        animation::FAMILY,
                        0x005f_2750,
                        animation::anim_group::is_iron_sights_type(e, group)
                    )
                {
                    let kind = typed_call!(
                        animation::FAMILY,
                        0x005f_2440,
                        animation::anim_group::type_of(e, found)
                    );
                    if kind == group.wrapping_sub(3) {
                        group = group.wrapping_sub(3);
                        anim_group = anim_group.wrapping_sub(3);
                    }
                }
            } else if best != 0xff {
                best = best.wrapping_add(1);
                found = e
                    .call(
                        PICK_BEST_ANIMATION,
                        &args![animation, u32::from(best), 0u32],
                    )
                    .u16();
            }
            if typed_call!(
                animation::FAMILY,
                0x005f_2440,
                animation::anim_group::type_of(e, found)
            ) != group
            {
                found = 0xff;
            }
        }
        if found != 0xff {
            let played = e
                .call(
                    PLAY_GROUP,
                    &args![animation, u32::from(found), 1u32, -1i32, -1i32],
                )
                .u32();
            if animation.addr() != first_person_animation(e) {
                let process = process_of(e, actor);
                e.vcall(process, 0x424, &args![i, played]);
            }
        } else {
            e.call(CLEAR_GROUP, &args![animation, i + 4, 0.0f32]);
            if animation.addr() != first_person_animation(e) {
                let process = process_of(e, actor);
                e.vcall(process, 0x424, &args![i, 0u32]);
            }
        }
    }
    let process = process_of(e, actor);
    e.vcall(process, 0x428, &args![actor]);
}

// Typed from 008b2b60
/// The iron sights group (`thiscall`, `RET 0xc`; `this` unread): `base + 3` when `animation` is
/// the player's first-person animation and `item` is null or passes [`sights_flag_clear`], or when
/// it is another animation and `item` is null or passes [`sights_word_clear`]; else `base`. An
/// item whose value (`00508070`) is 0.0 or below (the exe's `FCOMP`, a NaN going on) gives `base`.
pub fn iron_sights_group(e: &mut Engine, _this: Ptr, animation: u32, base: i32, item: Ptr) -> i32 {
    if !item.is_null() {
        let value = e.call(ITEM_VALUE, &args![item]).f64();
        let zero = f64::from_bits(e.mem.u64(ZERO_DOUBLE));
        if matches!(
            value.partial_cmp(&zero),
            Some(Ordering::Less | Ordering::Equal)
        ) {
            return base;
        }
    }
    if animation == first_person_animation(e)
        && (item.is_null() || typed_call!(FAMILY, 0x008b_2bf0, sights_flag_clear(e, item)))
    {
        return base.wrapping_add(3);
    }
    if animation != first_person_animation(e)
        && (item.is_null() || typed_call!(FAMILY, 0x008b_2c10, sights_word_clear(e, item)))
    {
        return base.wrapping_add(3);
    }
    base
}

// Typed from 008b2bf0
/// Whether bit 0x40 of the byte +0x100 is clear (`AL`).
pub fn sights_flag_clear(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u8(this.addr().wrapping_add(0x100)) & 0x40 == 0
}

// Typed from 008b2c10
/// Whether bit 0x100 of the word +0x12c is clear (`AL`).
pub fn sights_word_clear(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr().wrapping_add(0x12c)) & 0x100 == 0
}

/// A new `bhkBlendCollisionObjectAddRotation` (0x50 bytes, `00aa13e0`, built by `00c8ffd0`), or
/// null when the allocation fails.
fn new_add_rotation(e: &mut Engine) -> u32 {
    let memory = e.call(NI_NEW, &args![0x50u32]).u32();
    if memory == 0 {
        return 0;
    }
    e.call(ADD_ROTATION_CONSTRUCTOR, &args![memory]).u32()
}

// Typed from 008b2c30
/// The player's weapon node rotation scaled: only for the player with a process whose item
/// (slot 0x148) answers slot 0x454. The node named for the item's kind (`008d6970`, with the
/// animation's time and the rotation matrix it fills) is found in the 3D (`004aae30`) and given a
/// `bhkBlendCollisionObjectAddRotation` (a new one, or a copy of a blend collision object that is
/// not one yet); the matrix's Euler angles times the scale (the gun skill cache `008b0dd0` of
/// selector 2, times a setting unless attacking) make the rotation, multiplied into the identity
/// and set on the collision object (`004f0110`).
pub fn scale_weapon_node(e: &mut Engine, this: Ptr) {
    let actor = this.addr();
    if actor != e.mem.u32(PLAYER) {
        return;
    }
    if process_of(e, actor) == 0 {
        return;
    }
    let process = process_of(e, actor);
    if e.vcall(process, 0x148, &[]).u32() == 0 {
        return;
    }
    let process = process_of(e, actor);
    if !e.vcall(process, 0x454, &[]).bool() {
        return;
    }
    let process = process_of(e, actor);
    let item_value = process_item_value(e, process);
    e.with_stack(0x78, |e, block| {
        let matrix = block.addr();
        let constant = matrix + 0x24;
        let product = matrix + 0x48;
        let angles = matrix + 0x6c;
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix));
        let animation = typed_call!(FAMILY, 0x008b_70d0, actor_frame::actor_animation(e, this));
        let time = e.call(ANIMATION_TIME, &args![animation]).f32();
        let kind = e.call(ITEM_KIND, &args![item_value]).u32();
        let name = e.mem.u32(NODE_NAMES.wrapping_add(kind.wrapping_mul(4)));
        let name = e.call(WEAPON_NODE_NAME, &args![name, time, matrix]).u32();
        if name == 0 {
            return;
        }
        let root = typed_call!(
            dispatch::FAMILY,
            0x0043_fcd0,
            dispatch::scene::reference_3d(e, this)
        )
        .addr();
        let node = e.call(FIND_NODE, &args![root, name]).u32();
        if node == 0 {
            return;
        }
        let mut scale = typed_call!(
            FAMILY,
            0x008b_0dd0,
            actor_reactions::gun_skill(e, Ptr::new(actor), 2)
        )
        .to_bits();
        if !typed_call!(FAMILY, 0x0089_4900, actor_steps::is_attacking(e, this)) {
            let factor = setting(e, SCALE_SETTING);
            scale = x87_mul_store32(scale, factor);
        }
        let collision = typed_call!(
            dispatch::FAMILY,
            0x0068_38b0,
            dispatch::scene::collision_word(e, Ptr::new(node))
        );
        if collision == 0 {
            let created = new_add_rotation(e);
            e.call(SET_COLLISION_OBJECT, &args![node, created]);
        } else {
            let collision = typed_call!(
                dispatch::FAMILY,
                0x0068_38b0,
                dispatch::scene::collision_word(e, Ptr::new(node))
            );
            let source = typed_call!(
                dispatch::FAMILY,
                0x0065_3270,
                dispatch::scene::cast_if(e, BLEND_COLLISION, collision)
            );
            if source != 0
                && typed_call!(
                    dispatch::FAMILY,
                    0x0065_3270,
                    dispatch::scene::cast_if(e, ADD_ROTATION, source)
                ) == 0
            {
                let created = new_add_rotation(e);
                e.call(ADD_ROTATION_COPY, &args![created, source]);
                e.call(SET_COLLISION_OBJECT, &args![node, created]);
            }
        }
        let collision = typed_call!(
            dispatch::FAMILY,
            0x0068_38b0,
            dispatch::scene::collision_word(e, Ptr::new(node))
        );
        let blend = typed_call!(
            dispatch::FAMILY,
            0x0065_3270,
            dispatch::scene::cast_if(e, ADD_ROTATION, collision)
        );
        if blend == 0 {
            return;
        }
        for word in 0..9 {
            let value = e.mem.u32(IDENTITY + 4 * word);
            e.mem.set_u32(constant + 4 * word, value);
        }
        e.call(
            TO_EULER_ANGLES,
            &args![matrix, angles, angles + 4, angles + 8],
        );
        let [first, second, third] =
            [0u32, 4, 8].map(|at| f32::from_bits(x87_mul_store32(e.mem.u32(angles + at), scale)));
        e.call(FROM_EULER_ANGLES, &args![matrix, first, second, third]);
        let result = typed_call!(
            dispatch::FAMILY,
            0x0043_f8d0,
            dispatch::math::multiply(e, Ptr::new(constant), Ptr::new(product), Ptr::new(matrix))
        )
        .addr();
        for word in 0..9 {
            let value = e.mem.u32(result + 4 * word);
            e.mem.set_u32(constant + 4 * word, value);
        }
        e.call(SET_ROTATION, &args![blend, constant]);
    });
}
