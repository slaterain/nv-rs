//! The player's per-frame steps that `PlayerCharacter::Update` (`0093e860`) asks every frame: its
//! animations and their movement (`00950a60`, `00950930`, `Actor::UpdateAnimationMovement`
//! `008885e0`), its 3D (`00950b60`), the temporary first and third person and the view switch
//! (`00950530`, `009503d0`, `PlayerCharacter::SetFirstPerson` `00950110`), the action list
//! (`00963e00`, `00963bf0`), the picked and dropped references (`00962d00`, `00962350`,
//! `00954910`), the character controller's bodies (`00967950`, `00967a00`, `009678a0`), the border
//! region (`00947b10`, `00947c90`), the combat state (`009444d0`), the greeting timer (`00953ce0`,
//! `00953d00`, `00953d40`), the actor value owner's sum (`0093ac20`) and the health test
//! (`00954cc0`), the player mover's side vector, turn timer and move mode (`009ea570`,
//! `009ea2f0`, `009ea3e0`), and the player's small readers (`009442a0`, `00944320`, `009443a0`,
//! `00944430`). See the family's documentation ([`super`]) for the rules.
//!
//! **Native.** The exe's order of work and every call that does work stay the exe's; the player's
//! and the mover's fields are read and written in place. The one-instruction readers are read in
//! place: the character controller's bodies (`00c6fd20`, `00c6fd40`, `00c6fd60`), a body's flags
//! (`00621270`), a NiPointer's target (`00559450`), a list's item, next and end test (`006815c0`,
//! `00726070`, `008256d0`), a form's word at +8 (`0044ddc0`), a reference's cell (`008d6f30`), the
//! frame timer's seconds (`0084d030`), a float setting's address (`00403e20`, `00408d60`, `0043d4d0`:
//! the setting +4). A word the exe reads twice with nothing written between, or that no callee
//! between writes (the player singleton `011dea3c`, re-read after calls in `008885e0` and
//! `009ea3e0`; the combat group +0xd64 after `005a4320`), is read once. The family's own
//! functions and the other families' typed functions (an actor's animation `008b70d0` and
//! character controller `009306d0`, a reference's 3D `0043fcd0` and position `00436aa0`, the
//! scene graph update `00493bd0`, the islands' consolidation `0062c430`, a world translate
//! `0045bb80`, a sequence's group `004301b0`, an animation's group `0047d3b0`, the extra data's
//! save form `004181e0`, the array readers `00658930` and `00877a30`, a region's list `00441110`,
//! the float truncation `00ec62c0`) are typed calls.
//!
//! What stays by address: the AI crate's functions not typed (the model switch `00951a10`, the
//! return to the last good position `0094dbe0`, the iron sights `008bbc10`, the picker's test
//! `00962950`, the actor's movement step `008bcdf0`, the update multipliers `009c8cc0`
//! `009c8d60`...), the Havok calls, the list removals (`00905330`), the free (`00401030`), every
//! virtual call, and every function of the engine below.
//!
//! **JIP LN NVSE and the other extenders.** None of them wraps or patches one of these functions or
//! puts a site inside one; JIP's commands call `PlayerCharacter::SetFirstPerson` (`00950110`) by
//! address, which reaches the registration.
//!
//! **Floats.** Main only (24-bit x87 precision). A single sum or difference of two floats is the
//! translation's step: widened to `f64` and rounded once to the `f32` the exe stores, which is the
//! x87's result for every input but two NaNs: then `f64` keeps the first operand's payload where
//! the x87 keeps the larger one (no input in play makes both operands NaN: the frame seconds never
//! are). The steps where that is not so go through the x87 helpers at the running thread's
//! precision, in the translations too: the animation movement's offset (a product kept on
//! the x87 stack, then a difference), the products with the update multipliers (which can fall
//! below the float's normal range), and the turn timer's subtraction. A float the exe copies
//! through the x87 (`FLD`/`FSTP`) is quieted, except the constant -1.0 (`01012054`) that `00950930`
//! hands on, which is passed raw (it is never a NaN).

use super::{frame, node_is_end, readers, FAMILY};
use crate::{ai, animation, collision, crt, dispatch, draw, extra_data, forms, pathing};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_load32, x87_m32, x87_mul, x87_quiet, x87_store32, x87_sub};
use engine_core::{args, typed_call, Engine};

/// The player's fields (the AI crate's `PlayerCharacter` and `Actor` layouts).
const F_PROCESS: u32 = 0x68;
const F_ACTIONS: u32 = 0x60c;
const F_THIRD_PERSON: u32 = 0x64a;
const F_WANT_THIRD_PERSON: u32 = 0x64c;
const F_TEMP_THIRD_PERSON: u32 = 0x64d;
const F_TEMP_THIRD_SWITCH_BACK: u32 = 0x64e;
const F_TEMP_FIRST_PERSON: u32 = 0x64f;
const F_TEMP_FIRST_SWITCH_BACK: u32 = 0x650;
const F_WORD_688: u32 = 0x688;
const F_FIRST_PERSON_ANIMATION: u32 = 0x690;
const F_FIRST_PERSON_3D: u32 = 0x694;
const F_GREETING: u32 = 0x6cc;
const F_GREET_TIMER: u32 = 0x6d0;
const F_IN_BORDER_CELL: u32 = 0x79c;
const F_LAST_GOOD_POSITION: u32 = 0x7a0;
const F_LAST_GOOD_LOCATION: u32 = 0x7ac;
const F_BORDER_REGIONS: u32 = 0x7b0;
const F_DROPPED_REFS: u32 = 0x84c;
const F_COMBAT_GROUP: u32 = 0xd64;
const F_COMBAT_TIMER: u32 = 0xd6c;
const F_IN_COMBAT: u32 = 0xdf0;
const F_ALL_SEARCHING: u32 = 0xdf1;
const F_COUNTER_ATTACK_TIMER: u32 = 0xe28;
/// The float at +0x10c, the flags word at +0x414 (`00621270` on +0x410 reads its +4).
const F_FLOAT_10C: u32 = 0x10c;
const F_FLAGS_414: u32 = 0x414;
/// The player's actor value owner (+0xa4).
const ACTOR_VALUE_OWNER: u32 = 0xa4;
/// The player mover's fields: its actor, the side vector, the move mode, the last turn bits and
/// the minimum turn time.
const M_ACTOR: u32 = 0x28;
const M_SIDE: u32 = 0x88;
const M_MODE: u32 = 0x94;
const M_LAST_TURN: u32 = 0x98;
const M_MIN_TURN_TIME: u32 = 0x9c;
/// A character controller's bodies (`00c6fd20` +0x60c then +0xc, `00c6fd40` +0x630 then +0xc,
/// `00c6fd60` +0x638 then +0xc0).
const C_SUPPORT: u32 = 0x60c;
const C_STANDING: u32 = 0x630;
const C_BUMPED: u32 = 0x638;

/// The singletons and globals.
const PLAYER_SINGLETON: u32 = 0x011d_ea3c;
const TES_SINGLETON: u32 = 0x011d_ea10;
const VATS_OBJECT: u32 = 0x011f_2250;
const VATS_TARGET_ACTOR: u32 = 0x011f_21cc;
const GAME_TIMER: u32 = 0x011f_6394;
const COMBAT_MANAGER: u32 = 0x011f_1958;
const PICKER_LIST: u32 = 0x011e_0ae8;
const UPDATE_NESTING: u32 = 0x011e_07a8;
const SCOPE_OBJECT: u32 = 0x011d_f71d;
const SCALE_VECTOR: u32 = 0x011f_426c;
const IRON_SIGHTS_SKIP: u32 = 0x011e_0780;
const TEMP_FIRST_PERSON_ENDED: u32 = 0x011a_3b32;
const VANITY_ACTIVE: u32 = 0x011e_07b8;
const VANITY_SAVED: u32 = 0x011e_07b9;
const VANITY_RESTORED_VALUE: u32 = 0x011e_0b5c;
const CAMERA_1ST: u32 = 0x011e_07d0;
const CAMERA_POSITION_COPY: u32 = 0x011e_0808;
const CAMERA_SWITCH_A: u32 = 0x011f_21d0;
const CAMERA_SWITCH_B: u32 = 0x011f_21d1;
/// The values of the settings read in place: the border regions' switch (`011e08e0`), the restored
/// camera distance (`011cd614`), the turn animation's minimum time (`fPCTurnAnimMinTime`,
/// `011cdf28`), the movement mode (`011c3ea4`).
const BORDER_SWITCH_VALUE: u32 = 0x011e_08e4;
const RESTORED_DISTANCE_VALUE: u32 = 0x011c_d618;
const TURN_MIN_TIME_VALUE: u32 = 0x011c_df2c;
const MOVEMENT_MODE_VALUE: u32 = 0x011c_3ea8;
/// The constants: 0.0, the greeting's timeout (5.0), -1.0.
const ZERO_DOUBLE: u32 = 0x0101_2060;
const GREET_TIMEOUT: u32 = 0x0102_0998;
const MINUS_ONE_FLOAT: u32 = 0x0101_2054;

/// The functions called by address.
const OPERATOR_DELETE: u32 = 0x0040_1030;
const LIST_REMOVE: u32 = 0x0090_5330;
const FIND_REFERENCE_FOR_3D: u32 = 0x0056_f930;
const REFERENCE_IS_FURNITURE: u32 = 0x0056_8680;
const BODY_OWNER: u32 = 0x004b_5a20;
const BODY_SCENE_OBJECT: u32 = 0x0081_0660;
const PICKER_KEEPS: u32 = 0x0096_2950;
const NODE_DETACH: u32 = 0x0045_0f90;
const BODY_DEACTIVATE: u32 = 0x00c6_a0b0;
const BODY_SET_MOTION: u32 = 0x00c6_a350;
const BODY_ACTIVATE: u32 = 0x00c6_a270;
const BORDER_CONTAINS: u32 = 0x004f_8360;
const PLAYER_WORLD_SPACE: u32 = 0x0057_5d70;
const WORLD_HAS_BORDER: u32 = 0x0058_6260;
const RETURN_TO_GOOD_POSITION: u32 = 0x0094_dbe0;
const GROUP_IS_ALIVE: u32 = 0x005a_4320;
const GROUP_REMOVE: u32 = 0x0098_69a0;
const COMBATANT_COUNT: u32 = 0x0099_31c0;
const PIPBOY_ACTIVE: u32 = 0x0096_7ae0;
const IRON_SIGHTS: u32 = 0x008b_bc10;
const WEAPON_DATA: u32 = 0x0050_4e60;
const WEAPON_KEEPS_FIRST_PERSON: u32 = 0x0048_cee0;
const MODEL_SWITCH: u32 = 0x0095_1a10;
const GOD_MODE: u32 = 0x0095_26b0;
const HEALTH_VALUE: u32 = 0x008a_0c20;
const VALUE_PART: u32 = 0x0094_c3d0;
const PLAYER_UPDATE_MULT: u32 = 0x009c_8cc0;
const TARGET_UPDATE_MULT: u32 = 0x009c_8d60;
const ANIMATION_UPDATE: u32 = 0x0049_1180;
const IS_AIM_GROUP: u32 = 0x005f_2630;
const ANIMATION_SEQUENCE: u32 = 0x0049_1040;
const ANIMATION_GROUP: u32 = 0x0089_7910;
const SEQUENCE_DATA: u32 = 0x0048_f7f0;
const BLEND_OUT: u32 = 0x0049_94f0;
const UPDATE_MOVEMENT_NO_WORLD: u32 = 0x0049_39d0;
const ACTOR_BLOCKED: u32 = 0x0043_7bd0;
const SITS_OR_SLEEPS: u32 = 0x0057_9670;
const PICK_COUNT_OVERRIDE: u32 = 0x0088_8960;
const SET_PICK_COUNT_OVERRIDE: u32 = 0x00c6_6230;
const MOVEMENT_STEP: u32 = 0x008b_cdf0;
const RAGDOLL_FACE_STEP: u32 = 0x0088_8970;
const SCALE_ANIMATION_VECTOR: u32 = 0x0049_4390;
const SET_POSITION_Z: u32 = 0x0057_5b70;

/// An `f64` the exe stores as a float (the translation's widened step), rounded once.
#[inline]
#[allow(clippy::cast_possible_truncation)]
fn narrow(value: f64) -> f32 {
    value as f32
}

/// A body of the character controller: the word at `slot`, then its word at `at` (0 without one).
#[inline]
fn controller_body(e: &Engine, controller: u32, slot: u32, at: u32) -> u32 {
    match e.mem.u32(controller.wrapping_add(slot)) {
        0 => 0,
        holder => e.mem.u32(holder.wrapping_add(at)),
    }
}

/// The player's character controller (`009306d0`, the AI family's).
#[inline]
fn char_controller(e: &mut Engine, this: u32) -> u32 {
    typed_call!(
        ai::FAMILY,
        0x0093_06d0,
        ai::mobile_object::char_controller(e, Ptr::new(this))
    )
}

/// The word a body's owner holds at +8: the body's character proxy (`004ae750`), its owner
/// (`004b5a20`), then the owner's word (`0044ddc0`, in place); 0 without a body or an owner.
fn body_reference_word(e: &mut Engine, body: u32) -> u32 {
    if body == 0 {
        return 0;
    }
    let proxy = typed_call!(
        dispatch::FAMILY,
        0x004a_e750,
        dispatch::scene::character_proxy(e, Ptr::new(body))
    );
    match e.call(BODY_OWNER, &args![proxy]).u32() {
        0 => 0,
        owner => e.mem.u32(owner.wrapping_add(8)),
    }
}

/// Removes `item` from the list at `list` (`00905330`, which takes the item through a pointer).
fn list_remove(e: &mut Engine, list: u32, item: u32) {
    e.with_stack(4, |e, cell| {
        e.mem.set_u32(cell.addr(), item);
        e.call(LIST_REMOVE, &args![list, cell]);
    });
}

/// The frame timer's seconds (`0084d030`, in place: the float at +0xc as `FLD` loads it).
#[inline]
fn frame_seconds(e: &Engine) -> f64 {
    x87_load32(e.mem.u32(GAME_TIMER.wrapping_add(0xc)))
}

// Typed from 00950a60
/// `PlayerCharacter::GetAnimation`: the first-person animation (+0x690) when `first_person` is
/// set, else the actor's (`008b70d0`).
pub fn animation(e: &mut Engine, this: u32, first_person: u8) -> u32 {
    if first_person != 0 {
        return e.mem.u32(this.wrapping_add(F_FIRST_PERSON_ANIMATION));
    }
    typed_call!(
        ai::FAMILY,
        0x008b_70d0,
        ai::actor_frame::actor_animation(e, Ptr::new(this))
    )
}

// Typed from 00950b60
/// The player's 3D (its slot 0x1d0): the first-person model (the NiPointer at +0x694) in the first
/// person when there is one, else `TESObjectREFR::Get3D` (`0043fcd0`).
pub fn player_3d(e: &mut Engine, this: u32) -> u32 {
    let model = e.mem.u32(this.wrapping_add(F_FIRST_PERSON_3D));
    if e.mem.u8(this.wrapping_add(F_THIRD_PERSON)) == 0 && model != 0 {
        return model;
    }
    typed_call!(
        dispatch::FAMILY,
        0x0043_fcd0,
        dispatch::scene::reference_3d(e, Ptr::new(this))
    )
    .addr()
}

// Typed from 009442a0
/// The float at +0x10c.
pub fn float_10c(e: &mut Engine, this: u32) -> f32 {
    e.mem.f32(this.wrapping_add(F_FLOAT_10C))
}

// Typed from 00944320
/// The player's word at +0x688.
pub fn word_688(e: &mut Engine, this: u32) -> u32 {
    e.mem.u32(this.wrapping_add(F_WORD_688))
}

// Typed from 009443a0
/// `fCounterAttackTimer` (+0xe28).
pub fn counter_attack_timer(e: &mut Engine, this: u32) -> f32 {
    e.mem.f32(this.wrapping_add(F_COUNTER_ATTACK_TIMER))
}

// Typed from 00944430
/// Whether bit 0x20000 of the flags at +0x410 is set (`00621270` reads the word +4 of +0x410).
pub fn flag_20000(e: &mut Engine, this: u32) -> bool {
    e.mem.u32(this.wrapping_add(F_FLAGS_414)) & 0x2_0000 != 0
}

// Typed from 00963e00
/// `PlayerCharacter::RemovePlayerAction`: removes and frees the first action of the list (+0x60c)
/// of type `kind` whose object (+8) is `object` (any object when `object` is 0).
pub fn remove_player_action(e: &mut Engine, this: u32, kind: u32, object: u32) {
    let mut node = e.mem.u32(this.wrapping_add(F_ACTIONS));
    while node != 0 {
        let action = e.mem.u32(node);
        if action == 0 {
            return;
        }
        if e.mem.u32(action) == kind && (object == 0 || object == e.mem.u32(action.wrapping_add(8)))
        {
            list_remove(e, node, action);
            e.call(OPERATOR_DELETE, &args![action]);
            return;
        }
        node = e.mem.u32(node.wrapping_add(4));
    }
}

// Typed from 00963bf0
/// Ages the action list (+0x60c): an action whose timer (+4) is not positive and whose type is
/// not 5 or 8 is removed and freed, and the walk starts again at the head; then every timer left
/// loses the frame's seconds.
pub fn age_actions(e: &mut Engine, this: u32) {
    let mut node = e.mem.u32(this.wrapping_add(F_ACTIONS));
    while node != 0 {
        let action = e.mem.u32(node);
        if action == 0 {
            break;
        }
        let timer = e.mem.f32(action.wrapping_add(4));
        let kind = e.mem.u32(action);
        if timer > 0.0 || timer.is_nan() || kind == 5 || kind == 8 {
            node = e.mem.u32(node.wrapping_add(4));
        } else {
            list_remove(e, node, action);
            e.call(OPERATOR_DELETE, &args![action]);
            node = e.mem.u32(this.wrapping_add(F_ACTIONS));
        }
    }
    let mut node = e.mem.u32(this.wrapping_add(F_ACTIONS));
    while node != 0 {
        let action = e.mem.u32(node);
        if action == 0 {
            break;
        }
        let elapsed = frame_seconds(e);
        let timer = f64::from(e.mem.f32(action.wrapping_add(4)));
        e.mem
            .set_f32(action.wrapping_add(4), narrow(timer - elapsed));
        node = e.mem.u32(node.wrapping_add(4));
    }
}

// Typed from 00967950
/// The reference of the body the player's character controller stands on (`00c6fd40`), when it
/// is not the support body (`00c6fd20`) and its owner has a reference word; else 0.
pub fn standing_reference(e: &mut Engine, this: u32) -> u32 {
    let controller = char_controller(e, this);
    if controller == 0 {
        return 0;
    }
    let support = controller_body(e, controller, C_SUPPORT, 0xc);
    let standing = controller_body(e, controller, C_STANDING, 0xc);
    if support == standing {
        return 0;
    }
    match body_reference_word(e, standing) {
        0 => 0,
        word => e.call(FIND_REFERENCE_FOR_3D, &args![word]).u32(),
    }
}

// Typed from 00967a00
/// `PlayerCharacter::GetBumpedRef`: the reference of the body the character controller bumped
/// (`00c6fd60`, then its scene object `00810660`) when its slot 0x100 answers true; else 0.
pub fn bumped_reference(e: &mut Engine, this: u32) -> u32 {
    let controller = char_controller(e, this);
    if controller == 0 {
        return 0;
    }
    let body = controller_body(e, controller, C_BUMPED, 0xc0);
    let node = if body != 0 {
        e.call(BODY_SCENE_OBJECT, &args![body]).u32()
    } else {
        0
    };
    let reference = e.call(FIND_REFERENCE_FOR_3D, &args![node]).u32();
    if reference != 0 && e.vcall(reference, 0x100, &args![]).bool() {
        reference
    } else {
        0
    }
}

// Typed from 009678a0
/// `PlayerCharacter::IsStandingOnFurniture`: whether the reference of the character controller's
/// support body (`00c6fd20`) is furniture (`00568680`).
pub fn standing_on_furniture(e: &mut Engine, this: u32) -> bool {
    let controller = char_controller(e, this);
    if controller == 0 {
        return false;
    }
    let body = controller_body(e, controller, C_SUPPORT, 0xc);
    let word = body_reference_word(e, body);
    let reference = e.call(FIND_REFERENCE_FOR_3D, &args![word]).u32();
    reference != 0 && e.call(REFERENCE_IS_FURNITURE, &args![reference]).bool()
}

// Typed from 00962d00
/// Walks the picked references (`011e0ae8`): one without a 3D (slot 0x1d0), or whose 3D the
/// picker no longer keeps (`00962950`; then detached `00450f90` and deactivated `00c6a0b0`), is
/// removed, and the walk starts again at the head until the list is empty.
pub fn update_picked(e: &mut Engine, this: u32) {
    if node_is_end(e, PICKER_LIST) {
        return;
    }
    let mut node = PICKER_LIST;
    while node != 0 {
        let entry = e.mem.u32(node);
        let root = e.vcall(entry, 0x1d0, &args![]).u32();
        let remove = if root == 0 {
            true
        } else if !e.call(PICKER_KEEPS, &args![this, root]).bool() {
            e.call(NODE_DETACH, &args![root, 0u32]);
            e.call(BODY_DEACTIVATE, &args![root, 1u32, 1u32, 0u32]);
            true
        } else {
            false
        };
        if remove {
            list_remove(e, PICKER_LIST, entry);
            if node_is_end(e, PICKER_LIST) {
                return;
            }
            node = PICKER_LIST;
        } else {
            node = e.mem.u32(node.wrapping_add(4));
        }
    }
}

// Typed from 00962350
/// `PlayerCharacter::HavokActivateDroppedReference`: every dropped reference (+0x84c) with a 3D
/// gets its motion set (`00c6a350`), is activated (`00c6a270`), leaves the list and loses its
/// flag 0x400000 (`00954910`); the walk goes on after the last node kept.
pub fn activate_dropped(e: &mut Engine, this: u32) {
    let list = this.wrapping_add(F_DROPPED_REFS);
    if node_is_end(e, list) {
        return;
    }
    let mut previous = list;
    let mut node = list;
    while node != 0 && !node_is_end(e, node) {
        let reference = e.mem.u32(node);
        if reference != 0 && e.vcall(reference, 0x1d0, &args![]).u32() != 0 {
            let root = e.vcall(reference, 0x1d0, &args![]).u32();
            e.call(BODY_SET_MOTION, &args![root, 1u32, 1u32, 1u32, 1u32]);
            let root = e.vcall(reference, 0x1d0, &args![]).u32();
            e.call(BODY_ACTIVATE, &args![root, 1u32, 1u32, 0u32]);
            list_remove(e, list, reference);
            typed_call!(FAMILY, 0x0095_4910, set_flag_400000(e, reference, 0));
            node = e.mem.u32(previous.wrapping_add(4));
        } else {
            previous = node;
            node = e.mem.u32(node.wrapping_add(4));
        }
    }
}

// Typed from 00954910
/// Sets (`set` non-zero) or clears bit 0x400000 of the form flags at +8.
pub fn set_flag_400000(e: &mut Engine, this: u32, set: u8) {
    let at = this.wrapping_add(8);
    let flags = e.mem.u32(at);
    let flags = if set != 0 {
        flags | 0x0040_0000
    } else {
        flags & 0xffbf_ffff
    };
    e.mem.set_u32(at, flags);
}

// Typed from 00947b10
/// `PlayerCharacter::CheckBorderRegion`: with the border regions' switch on (`011e08e0`) and
/// `TES`'s cell tests (`00451530`) false, whether the player stands inside the playable area: a
/// border-contained cell counts as inside; with border regions (+0x7b0) the player's position as a
/// 2D point (`004f7030`) is tested against each region's borders (`004f8360`); without them the
/// player is inside unless the world space (`00575d70`) has a border (`00586260`). Inside records
/// the position (`00947c90`), outside returns to the last good one (`0094dbe0`).
pub fn check_border_region(e: &mut Engine, this: u32) {
    if e.mem.u8(BORDER_SWITCH_VALUE) == 0 {
        return;
    }
    let tes = e.mem.u32(TES_SINGLETON);
    if typed_call!(FAMILY, 0x0045_1530, frame::tes_running_cell_tests(e, tes)) {
        return;
    }
    let mut inside = false;
    if e.mem.u8(this.wrapping_add(F_IN_BORDER_CELL)) != 0 {
        inside = true;
    } else if e.mem.u32(this.wrapping_add(F_BORDER_REGIONS)) != 0 {
        let position = typed_call!(
            dispatch::FAMILY,
            0x0043_6aa0,
            dispatch::refs::position(e, Ptr::new(this))
        )
        .addr();
        inside = e.with_stack(8, |e, point| {
            typed_call!(
                forms::FAMILY,
                0x004f_7030,
                forms::region::construct_point_from_floats(e, point, Ptr::new(position))
            );
            let regions = e.mem.u32(this.wrapping_add(F_BORDER_REGIONS));
            let count = u32::from(typed_call!(
                dispatch::FAMILY,
                0x0065_8930,
                dispatch::scene::array_size(e, Ptr::new(regions))
            ));
            for index in 0..count {
                let regions = e.mem.u32(this.wrapping_add(F_BORDER_REGIONS));
                let entry = typed_call!(
                    leaf::FAMILY,
                    0x0087_7a30,
                    leaf::array_element(e, regions, index)
                );
                let region = e.mem.u32(entry);
                if typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, region)) {
                    continue;
                }
                let mut list = typed_call!(
                    pathing::FAMILY,
                    0x0044_1110,
                    pathing::location::world_space(e, Ptr::new(region))
                );
                while list != 0 && !node_is_end(e, list) {
                    let border = e.mem.u32(list);
                    if e.call(BORDER_CONTAINS, &args![border, point]).u8() != 0 {
                        return true;
                    }
                    list = e.mem.u32(list.wrapping_add(4));
                }
            }
            false
        });
    } else {
        let world_space = e.call(PLAYER_WORLD_SPACE, &args![this]).u32();
        if world_space == 0 || e.call(WORLD_HAS_BORDER, &args![world_space]).u8() == 0 {
            inside = true;
        }
    }
    if inside {
        typed_call!(FAMILY, 0x0094_7c90, set_last_good_position(e, this));
    } else {
        e.call(RETURN_TO_GOOD_POSITION, &args![this, 0u32]);
    }
}

// Typed from 00947c90
/// `PlayerCharacter::SetLastKnownGoodPosition`: the player's position (`00436aa0`) into +0x7a0,
/// and into +0x7ac the parent cell's world space (`0054ddd0`, asked twice as the exe does) or,
/// without one, the parent cell (`008d6f30`, +0x40, in place).
pub fn set_last_good_position(e: &mut Engine, this: u32) {
    let position = typed_call!(
        dispatch::FAMILY,
        0x0043_6aa0,
        dispatch::refs::position(e, Ptr::new(this))
    )
    .addr();
    for word in 0..3u32 {
        let value = e.mem.u32(position.wrapping_add(4 * word));
        e.mem
            .set_u32(this.wrapping_add(F_LAST_GOOD_POSITION + 4 * word), value);
    }
    let cell = e.mem.u32(this.wrapping_add(0x40));
    let location = if cell != 0
        && typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_ddd0,
            crate::cell_refs::cell_members::world_space(e, cell)
        ) != 0
    {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_ddd0,
            crate::cell_refs::cell_members::world_space(e, cell)
        )
    } else {
        cell
    };
    e.mem
        .set_u32(this.wrapping_add(F_LAST_GOOD_LOCATION), location);
}

// Typed from 009444d0
/// `PlayerCharacter::UpdatePlayerCombat`: drops a combat group that is no longer live
/// (`005a4320`, `009869a0`), advances or clears the combat timer, and sets whether the player is in
/// combat and whether all its combat targets are searching from the combat manager's count
/// (`009931c0`).
pub fn update_player_combat(e: &mut Engine, this: u32, time_step: f32) {
    let group = e.mem.u32(this.wrapping_add(F_COMBAT_GROUP));
    if group != 0 && e.call(GROUP_IS_ALIVE, &args![group]).u32() == 0 {
        e.call(GROUP_REMOVE, &args![group, this]);
        e.mem.set_u32(this.wrapping_add(F_COMBAT_GROUP), 0);
    }
    let timer_at = this.wrapping_add(F_COMBAT_TIMER);
    if e.mem.u32(this.wrapping_add(F_COMBAT_GROUP)) == 0 {
        e.mem.set_f32(timer_at, 0.0);
    } else {
        let timer = e.mem.f32(timer_at);
        e.mem
            .set_f32(timer_at, narrow(f64::from(timer) + f64::from(time_step)));
    }
    let manager = e.mem.u32(COMBAT_MANAGER);
    let target = e.mem.u32(PLAYER_SINGLETON);
    let (count, searching) = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), 0);
        let count = e.call(COMBATANT_COUNT, &args![manager, target, slot]).u32();
        (count, e.mem.u32(slot.addr()))
    });
    let in_combat = count > 0;
    e.mem
        .set_u8(this.wrapping_add(F_IN_COMBAT), u8::from(in_combat));
    e.mem.set_u8(
        this.wrapping_add(F_ALL_SEARCHING),
        u8::from(in_combat && count == searching),
    );
}

// Typed from 00953ce0
/// `PlayerCharacter::ResetPlayerGreetFlag`: clears the greeting flag (+0x6cc) and its timer.
pub fn reset_greet(e: &mut Engine, this: u32) {
    e.mem.set_u8(this.wrapping_add(F_GREETING), 0);
    e.mem.set_f32(this.wrapping_add(F_GREET_TIMER), 0.0);
}

// Typed from 00953d00
/// Resets the greeting once its timer (+0x6d0) is past the timeout (`01020998`, 5.0) while the
/// flag is set.
pub fn greet_timeout(e: &mut Engine, this: u32) {
    if e.mem.u8(this.wrapping_add(F_GREETING)) != 0
        && f64::from(e.mem.f32(this.wrapping_add(F_GREET_TIMER))) > e.mem.f64(GREET_TIMEOUT)
    {
        typed_call!(FAMILY, 0x0095_3ce0, reset_greet(e, this));
    }
}

// Typed from 00953d40
/// While the greeting flag is set, adds the frame's seconds to its timer.
pub fn greet_timer(e: &mut Engine, this: u32) {
    if e.mem.u8(this.wrapping_add(F_GREETING)) != 0 {
        let seconds = frame_seconds(e);
        let at = this.wrapping_add(F_GREET_TIMER);
        let timer = e.mem.f32(at);
        e.mem.set_f32(at, narrow(seconds + f64::from(timer)));
    }
}

// Typed from 00950530
/// `PlayerCharacter::UpdateTemp1stPerson`: ends the temporary first person unless the Pip-Boy is
/// up (`00967ae0`), V.A.T.S.'s mode is 4, or the iron sights are up (`008bbc10`) with a weapon that
/// keeps it (`00504e60`, `0048cee0`); then marks it ended and switches back if it was remembered.
pub fn update_temp_first_person(e: &mut Engine, this: u32) {
    if e.mem.u8(this.wrapping_add(F_TEMP_FIRST_PERSON)) == 0
        || e.call(PIPBOY_ACTIVE, &args![this]).bool()
        || e.mem.u32(VATS_OBJECT.wrapping_add(8)) == 4
    {
        return;
    }
    if e.mem.u8(IRON_SIGHTS_SKIP) == 0 && e.call(IRON_SIGHTS, &args![this]).bool() {
        let process = e.mem.u32(this.wrapping_add(F_PROCESS));
        if e.vcall(process, 0x148, &args![]).u32() != 0 {
            let process = e.mem.u32(this.wrapping_add(F_PROCESS));
            let item = e.vcall(process, 0x148, &args![]).u32();
            let form = e.mem.u32(item.wrapping_add(8));
            let data = e.call(WEAPON_DATA, &args![form]).u32();
            if e.call(WEAPON_KEEPS_FIRST_PERSON, &args![data]).u32() != 0 {
                return;
            }
        }
    }
    e.mem.set_u8(this.wrapping_add(F_TEMP_FIRST_PERSON), 0);
    e.mem.set_u8(TEMP_FIRST_PERSON_ENDED, 1);
    if e.mem.u8(this.wrapping_add(F_TEMP_FIRST_SWITCH_BACK)) != 0 {
        typed_call!(FAMILY, 0x0095_0110, set_first_person(e, this, 0));
    }
    e.mem.set_u8(this.wrapping_add(F_TEMP_FIRST_SWITCH_BACK), 0);
}

// Typed from 009503d0
/// `PlayerCharacter::UpdateTemp3rdPerson`: ends the temporary third person when the process's
/// slot 0x3e4 answers -1, its slot 0x40c answers 0 and neither vanity flag is set; switches back
/// to the first person if it was remembered.
pub fn update_temp_third_person(e: &mut Engine, this: u32) {
    if e.mem.u8(this.wrapping_add(F_TEMP_THIRD_PERSON)) == 0 {
        return;
    }
    let process = e.mem.u32(this.wrapping_add(F_PROCESS));
    if e.vcall(process, 0x3e4, &args![]).i32() != -1 {
        return;
    }
    let process = e.mem.u32(this.wrapping_add(F_PROCESS));
    if e.vcall(process, 0x40c, &args![]).u32() == 0
        && e.mem.u8(VANITY_ACTIVE) == 0
        && e.mem.u8(VANITY_SAVED) == 0
    {
        e.mem.set_u8(this.wrapping_add(F_TEMP_THIRD_PERSON), 0);
        if e.mem.u8(this.wrapping_add(F_TEMP_THIRD_SWITCH_BACK)) != 0 {
            typed_call!(FAMILY, 0x0095_0110, set_first_person(e, this, 1));
        }
        e.mem.set_u8(this.wrapping_add(F_TEMP_THIRD_SWITCH_BACK), 0);
    }
}

// Typed from 00950110
/// `PlayerCharacter::SetFirstPerson`: `first_person` set asks for the first person
/// (`bWant3rdPerson` 0, else 1); answers whether the wanted view changed. Wanting the third person
/// while slot 0x22c answers true copies the restored camera distance (`011cd614`, through the x87)
/// to `011e0b5c`. Outside vanity, with a first-person model, a changed request for the third
/// person copies the first-person camera's position (`0045bb80`) and switches the model
/// (`00951a10`); otherwise a model in the state `00456610` tests while the first person is wanted
/// marks the third person. A changed request with both camera-switch flags set applies at once.
pub fn set_first_person(e: &mut Engine, this: u32, first_person: u8) -> bool {
    let want_at = this.wrapping_add(F_WANT_THIRD_PERSON);
    let changed = e.mem.u8(want_at) == first_person;
    let want_third = u8::from(first_person == 0);
    e.mem.set_u8(want_at, want_third);
    if want_third != 0 && e.vcall(this, 0x22c, &args![0u32]).bool() {
        let value = x87_quiet(e.mem.f32(RESTORED_DISTANCE_VALUE));
        e.mem.set_f32(VANITY_RESTORED_VALUE, value);
    }
    let model = e.mem.u32(this.wrapping_add(F_FIRST_PERSON_3D));
    let mut applied = false;
    if e.mem.u8(VANITY_ACTIVE) == 0 && model != 0 && e.mem.u8(want_at) != 0 && changed {
        let camera = e.mem.u32(CAMERA_1ST);
        let at = typed_call!(
            draw::FAMILY,
            0x0045_bb80,
            draw::packet::world_translate(e, camera)
        );
        for word in 0..3u32 {
            let value = e.mem.u32(at.wrapping_add(4 * word));
            e.mem.set_u32(CAMERA_POSITION_COPY + 4 * word, value);
        }
        let hide = u32::from(e.mem.u8(want_at) == 0);
        e.call(MODEL_SWITCH, &args![this, hide]);
        applied = true;
    }
    if !applied && e.mem.u8(VANITY_ACTIVE) == 0 {
        let model = e.mem.u32(this.wrapping_add(F_FIRST_PERSON_3D));
        if model != 0
            && typed_call!(
                forms::FAMILY,
                0x0045_6610,
                forms::unplaced_members::flag_bit_0(e, model)
            )
            && e.mem.u8(want_at) == 0
        {
            e.mem.set_u8(this.wrapping_add(F_THIRD_PERSON), 1);
        }
    }
    if changed && e.mem.u8(CAMERA_SWITCH_A) != 0 && e.mem.u8(CAMERA_SWITCH_B) != 0 {
        let wanted = e.mem.u8(want_at);
        e.mem.set_u8(this.wrapping_add(F_THIRD_PERSON), wanted);
        e.call(MODEL_SWITCH, &args![this, 1u32]);
    }
    changed
}

// Typed from 00954cc0
/// Whether the player's value `008a0c20` is below its actor value 0x2e (slot 8 of the owner at
/// +0xa4); false in god mode (`009526b0`).
pub fn below_value_2e(e: &mut Engine, this: u32) -> bool {
    if e.call(GOD_MODE, &args![]).bool() {
        return false;
    }
    let limit = e
        .vcall(this.wrapping_add(ACTOR_VALUE_OWNER), 8, &args![0x2eu32])
        .i32();
    let value = e.call(HEALTH_VALUE, &args![this]).f64();
    value < f64::from(limit)
}

// Typed from 0093ac20
/// The player's actor value owner (`this` = the player + 0xa4): with the player's save form
/// (`004181e0`), the base's slot 0 for `actor_value` plus the three parts `0094c3d0` gives (kinds
/// 0, 1 and 2), each truncated (`00ec62c0`); else 0.
pub fn actor_value_sum(e: &mut Engine, this: u32, actor_value: u32) -> i32 {
    let player = this.wrapping_sub(ACTOR_VALUE_OWNER);
    if typed_call!(
        extra_data::FAMILY,
        0x0041_81e0,
        extra_data::access::save_form(e, player)
    ) == 0
    {
        return 0;
    }
    let mut sum = e.vcall(this, 0, &args![actor_value]).u32();
    for kind in 0..3u32 {
        let part = e.call(VALUE_PART, &args![player, kind, actor_value]).f64();
        let whole = typed_call!(crt::FAMILY, 0x00ec_62c0, crt::math::ftol2_sse(e, part));
        sum = sum.wrapping_add(crt::low_word(whole));
    }
    i32::from_ne_bytes(sum.to_ne_bytes())
}

// Typed from 00950930
/// The player's animations for one frame: the frame's seconds times the player's update
/// multiplier (`009c8cc0`), both animations (`00950a60(0)`, the first-person one at +0x690) through
/// `00491180` with -1.0, the process's slot 0x740 with the delta, then the player's slot 0x178;
/// the update nesting byte (`011e07a8`) is raised meanwhile.
pub fn update_animations(e: &mut Engine, this: u32) {
    let depth = e.mem.u8(UPDATE_NESTING);
    e.mem.set_u8(UPDATE_NESTING, depth.wrapping_add(1));
    let seconds = frame_seconds(e);
    let multiplier = e.call(PLAYER_UPDATE_MULT, &args![VATS_OBJECT]).f64();
    // `FMUL` the seconds (a double) at the thread's precision, then `FSTP`.
    let delta = f32::from_bits(x87_store32(x87_mul(multiplier, seconds)));
    let minus_one = e.mem.f32(MINUS_ONE_FLOAT);
    let third = typed_call!(FAMILY, 0x0095_0a60, animation(e, this, 0));
    if third != 0 {
        e.call(ANIMATION_UPDATE, &args![third, this, delta, minus_one]);
    }
    let first = e.mem.u32(this.wrapping_add(F_FIRST_PERSON_ANIMATION));
    if first != 0 {
        e.call(ANIMATION_UPDATE, &args![first, this, delta, minus_one]);
    }
    let process = e.mem.u32(this.wrapping_add(F_PROCESS));
    if process != 0 {
        e.vcall(process, 0x740, &args![this, delta]);
    }
    e.vcall(this, 0x178, &args![]);
    let depth = e.mem.u8(UPDATE_NESTING);
    e.mem.set_u8(UPDATE_NESTING, depth.wrapping_sub(1));
}

// Typed from 009ea570
/// The player mover's side vector (+0x88): the three words at `side`.
pub fn set_side(e: &mut Engine, this: u32, side: u32) {
    for word in 0..3u32 {
        let value = e.mem.u32(side.wrapping_add(4 * word));
        e.mem.set_u32(this.wrapping_add(M_SIDE + 4 * word), value);
    }
}

// Typed from 009ea2f0
/// `PlayerMover::UpdateTurnTimer`: while the minimum turn time is positive, counts it down by
/// `seconds`; while the actor's slot 0x214 answers 0, the last turn bits stay in the move mode.
pub fn update_turn_timer(e: &mut Engine, this: u32, seconds: f32) {
    let at = this.wrapping_add(M_MIN_TURN_TIME);
    let time = e.mem.f32(at);
    if f64::from(time) <= e.mem.f64(ZERO_DOUBLE) || time.is_nan() {
        return;
    }
    e.mem.set_f32(
        at,
        narrow(x87_sub(
            x87_load32(time.to_bits()),
            x87_m32(seconds.to_bits()),
        )),
    );
    let actor = e.mem.u32(this.wrapping_add(M_ACTOR));
    if e.vcall(actor, 0x214, &args![]).u32() == 0 {
        let mode = e.mem.u32(this.wrapping_add(M_MODE));
        let turn = e.mem.u32(this.wrapping_add(M_LAST_TURN));
        e.mem.set_u32(this.wrapping_add(M_MODE), mode | turn);
    }
}

/// Blends out sequence 4 of the player's animation `which` unless it already plays `group`
/// (`00491040`, `Actor::GetAnimGroup` `00897910`, `0048f7f0`, `0047d3b0`, `Animation::BlendOut`
/// `004994f0`).
fn blend_out_unless_playing(e: &mut Engine, player: u32, which: u8, group: u32) {
    let animation = typed_call!(FAMILY, 0x0095_0a60, animation(e, player, which));
    let sequence = e.call(ANIMATION_SEQUENCE, &args![animation, 4u32]).u32();
    let wanted = e
        .call(
            ANIMATION_GROUP,
            &args![player, group, 0u32, 0u32, animation],
        )
        .u16();
    if sequence != 0 {
        let data = e.call(SEQUENCE_DATA, &args![sequence]).u32();
        let playing = typed_call!(
            forms::FAMILY,
            0x0047_d3b0,
            forms::actor_base_data::calc_level_max(e, data)
        );
        if wanted == playing {
            return;
        }
    }
    e.call(BLEND_OUT, &args![animation, 4u32, 0u32]);
}

// Typed from 009ea3e0
/// `PlayerMover::ForceMoveMode`: the move mode becomes `mode`; a turn bit (0x30) starts the minimum
/// turn time (`fPCTurnAnimMinTime`, through the x87) and keeps the bits. When bit 0x400 changes and
/// the player's animation's group (`004301b0(4)`) is an aim action (`005f2630`), both animations'
/// sequence 4 blend out unless they play the aim group (0x11, or 0x14 with the iron sights).
pub fn force_move_mode(e: &mut Engine, this: u32, mode: u32) {
    let mode_at = this.wrapping_add(M_MODE);
    let changed = e.mem.u32(mode_at) & 0x400 != mode & 0x400;
    if mode & 0x30 != 0 {
        let time = x87_quiet(e.mem.f32(TURN_MIN_TIME_VALUE));
        e.mem.set_f32(this.wrapping_add(M_MIN_TURN_TIME), time);
        e.mem.set_u32(this.wrapping_add(M_LAST_TURN), mode & 0x30);
    }
    e.mem.set_u32(mode_at, mode);
    if !changed {
        return;
    }
    let player = e.mem.u32(PLAYER_SINGLETON);
    let animation = typed_call!(FAMILY, 0x0095_0a60, animation(e, player, 0));
    let group = typed_call!(
        extra_data::FAMILY,
        0x0043_01b0,
        extra_data::objects::sequence_word(e, animation, 4)
    );
    if !e.call(IS_AIM_GROUP, &args![u32::from(group)]).bool() {
        return;
    }
    let aim_group = if e.call(IRON_SIGHTS, &args![player]).bool() {
        0x14
    } else {
        0x11
    };
    blend_out_unless_playing(e, player, 0, aim_group);
    blend_out_unless_playing(e, player, 1, aim_group);
}

/// The actor's update step scaled for V.A.T.S.: in V.A.T.S.'s mode 4 for its target actor
/// (`011f21cc`), times the target's update multiplier (`009c8d60`).
fn vats_scaled(e: &mut Engine, this: u32, value: f32) -> f32 {
    if e.mem.u32(VATS_OBJECT.wrapping_add(8)) == 4 && this == e.mem.u32(VATS_TARGET_ACTOR) {
        let multiplier = e.call(TARGET_UPDATE_MULT, &args![VATS_OBJECT]).f32();
        // `FMUL` the float at the thread's precision, then `FSTP`.
        return f32::from_bits(x87_store32(x87_mul(
            f64::from(multiplier),
            x87_m32(value.to_bits()),
        )));
    }
    value
}

// Typed from 008885e0
/// `Actor::UpdateAnimationMovement`: moves the actor by its animation's movement (nothing without
/// one), counting the player in the update nesting byte (`011e07a8`) meanwhile. The player, or any
/// actor in movement mode 1, has its animation's movement taken (`004939d0`) and its movement step
/// (`008bcdf0`) under the pick-count override (`00888960`, `00c66230`, then the islands'
/// consolidation `0062c430` for the player); then the animation's scene graph (`00493bd0`), and a
/// scaled actor in a sitting or sleeping state has its height corrected. The frame time the caller
/// passes is not read.
pub fn update_animation_movement(e: &mut Engine, this: u32, anim: u32, _unused: f32) {
    let player = e.mem.u32(PLAYER_SINGLETON);
    typed_call!(
        dispatch::FAMILY,
        0x0048_3710,
        dispatch::refs::nothing_1(e, SCOPE_OBJECT)
    );
    if this == player {
        let count = e.mem.u8(UPDATE_NESTING);
        e.mem.set_u8(UPDATE_NESTING, count.wrapping_add(1));
    }
    if anim != 0 {
        animation_movement(e, this, anim, player);
    }
    if this == player {
        let count = e.mem.u8(UPDATE_NESTING);
        e.mem.set_u8(UPDATE_NESTING, count.wrapping_sub(1));
    }
    typed_call!(
        dispatch::FAMILY,
        0x0048_3710,
        dispatch::refs::nothing_1(e, SCOPE_OBJECT)
    );
}

/// [`update_animation_movement`]'s work with an animation.
fn animation_movement(e: &mut Engine, this: u32, anim: u32, player: u32) {
    let is_player = this == player;
    let free_player =
        is_player && typed_call!(FAMILY, 0x004e_af60, readers::third_person(e, player)) == 0;
    // The movement mode setting (`0043d4d0`: its value, read in place) at each test the exe makes.
    if is_player || e.mem.u32(MOVEMENT_MODE_VALUE) == 1 {
        e.call(UPDATE_MOVEMENT_NO_WORLD, &args![anim, this]);
    }
    let blocked = e.call(ACTOR_BLOCKED, &args![this]).bool()
        || e.vcall(this, 0x22c, &args![0u32]).bool()
        || e.vcall(this, 0x2e8, &args![]).bool()
        || e.vcall(this, 0x230, &args![]).bool();
    let updates = !blocked && !e.call(SITS_OR_SLEEPS, &args![this]).bool() && !free_player;
    let step = vats_scaled(e, this, narrow(frame_seconds(e)));
    if updates {
        e.vcall(this, 0x4c8, &args![step]);
        e.vcall(this, 0x4cc, &args![step]);
        e.vcall(this, 0x494, &args![]);
    }
    if is_player || e.mem.u32(MOVEMENT_MODE_VALUE) == 1 {
        let saved = e.call(PICK_COUNT_OVERRIDE, &args![]).u8();
        if is_player {
            e.call(SET_PICK_COUNT_OVERRIDE, &args![1u32]);
        }
        if !free_player
            && e.call(MOVEMENT_STEP, &args![this, u32::from(updates), step])
                .bool()
        {
            e.call(RAGDOLL_FACE_STEP, &args![this, 1u32]);
        }
        if is_player {
            e.call(SET_PICK_COUNT_OVERRIDE, &args![u32::from(saved)]);
            typed_call!(
                collision::FAMILY,
                0x0062_c430,
                collision::islands::consolidate_sim_islands(e, Ptr::new(this))
            );
        }
    } else {
        e.call(MOVEMENT_STEP, &args![this, u32::from(updates), step]);
    }
    typed_call!(
        animation::FAMILY,
        0x0049_3bd0,
        animation::queued::update_scene_graph_no_controller(e, Ptr::new(anim))
    );
    let kind = e.vcall(this, 0x214, &args![]).u32();
    if !matches!(kind.wrapping_sub(3), 0 | 2 | 5 | 7) {
        return;
    }
    if anim == typed_call!(FAMILY, 0x0095_0a60, animation(e, player, 1)) {
        return;
    }
    let scale = typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_7400,
        crate::cell_refs::refr_ownership::scale(e, this)
    );
    if scale == 1.0 {
        return;
    }
    let flag = typed_call!(FAMILY, 0x0050_d4a0, readers::flag_10(e, this));
    let z = e.with_stack(12, |e, slot| {
        for word in 0..3u32 {
            let value = e.mem.u32(SCALE_VECTOR + 4 * word);
            e.mem.set_u32(slot.addr() + 4 * word, value);
        }
        e.call(
            SCALE_ANIMATION_VECTOR,
            &args![anim, slot, this, u32::from(flag), 0u32],
        );
        e.mem.f32(slot.addr() + 8)
    });
    if z != 0.0 {
        // `FLD z; FMUL scale; FSUBR z`: the product rounded at the thread's precision first.
        let product = x87_mul(x87_load32(z.to_bits()), x87_m32(scale.to_bits()));
        let offset = f32::from_bits(x87_store32(x87_sub(x87_m32(z.to_bits()), product)));
        let position = e.vcall(this, 0x1f4, &args![]).u32();
        let height = e.mem.f32(position.wrapping_add(8));
        let new_height = narrow(f64::from(height) - f64::from(offset));
        e.call(SET_POSITION_Z, &args![this, new_height]);
    }
}
