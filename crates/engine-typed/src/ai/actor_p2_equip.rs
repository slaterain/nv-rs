//! The equipment and furniture functions of the `Actor` source unit's part 2 (batch ai-004): what
//! equips and takes off an actor's items and what puts it on furniture and takes it off at once.
//!
//! - `Actor::QueueEquipObject` (`0088c650`) and `Actor::QueueUnEquipObject` (`0088c790`): the
//!   equip or removal made at once or queued in the process (its slot 0x178).
//! - `Actor::EquipObject` (`0088c830`): by the item's form type, the broken and locked items'
//!   refusals with the player's messages, the book's read, the food's eating, the potion's drink
//!   (or the player's poison choice and the statistics it counts), the ammo's swap, and the worn
//!   items' (armor, light, type 0x1a) use test, the torch's sound and the notifications; with the
//!   player's power armour training byte (`0088d2d0`).
//! - `Actor::AddWornItem` (`0088db20`): the items in the biped slots the new one fills taken off
//!   (each through `UnEquipObject`), the held weapon or ammo replaced, the inventory changes'
//!   equip, the NPC's worn object, the enchantment's preload and the refraction; with the biped
//!   data's slot entry (`0088e0f0`).
//! - `Actor::UnEquipObject` (`0088d7d0`): the refusal of an item that cannot be taken off, the
//!   armor's magic effects and the player's queued enchantment, the weapon's sounds and the
//!   process's held items; with the container changes' removal and the enchantment's unload
//!   (`0088e110`).
//! - `Actor::PutActorInChairBedQuick` (`0088d2f0`) and `Actor::GetOutofFurnitureQuick`
//!   (`0088d640`).
//!
//! **Seams.** Each extender test the translation makes stays at its point: JIP LN NVSE's
//! `EquipAidItem` after an aid item's equip (`0x88C74E`) and `LockEquipment` at the first type test
//! (`0x88C87A`), both behind their hook's users; xNVSE's three `AddWornItem` calls (`0x88CAEB`,
//! `0x88CB97`, `0x88CD11`); JIP's G14 word for a worn item's removal (`0x88DCDC`), behind the fixes
//! bit. The calls to `SetActionFlag` (`005ac750`, overridable: by address) keep the item as the
//! caller word JIP's `MarkScriptEvent` reads.
//!
//! **Native.** Between these and the AI family's other functions the calls are typed calls; the
//! other families' typed functions are typed calls too (the leaves, the extra data's lists and
//! sound handles, the inventory count, the extra data lookup, the C runtime's dynamic cast, the
//! magic target's dispel and update, the potions' tests, the matrix and point maths, the player's
//! readers and animation, the animation group's type). Every other callee is called by address
//! (the two equip steps that hold an extender's seam, `008c1940` and `008c17c0`, among them),
//! every slot through the slot, as the exe calls them.
//!
//! **Threads and floats.** These run on main and on the AI threads. Their floats are moved or
//! compared, never computed: the item's health against the exe's double 0.0, a callee's `ST0`
//! answer handed on as a float word, the message's duration and the refraction value loaded and
//! stored as the exe's `FLD`/`FSTP` does (a signalling NaN quieted).

use super::{
    actor_life_state, actor_magic, actor_melee, actor_p2_speed, actor_p3, actor_p6,
    actor_reactions, actor_steps, mobile_object, movement, word_as, FAMILY,
};
use crate::culling::layout::{NiMatrix3, NiPoint3};
use crate::magic::{self, alchemy_item, effect_item_list, magic_target};
use crate::{animation, crt, dispatch, draw, extra_data, game_update, pathing};
use engine_core::extend::{jip_patches, Hook};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// The player.
const PLAYER: u32 = 0x011d_ea3c;
/// The save/load game object, the combat object and the data handler (their pointers).
const SAVE_LOAD_GAME: u32 = 0x011d_df38;
const COMBAT_OBJECT: u32 = 0x011d_e45c;
const DATA_HANDLER: u32 = 0x011c_3f2c;
/// The exe's 0.0 as a double, the message's duration (a float) and the icon's path.
const ZERO_DOUBLE: u32 = 0x0101_2060;
const MESSAGE_DURATION: u32 = 0x0101_62c0;
const MESSAGE_ICON: u32 = 0x0102_08a0;
/// The message settings.
const POWER_ARMOR_MESSAGE: u32 = 0x011d_3540;
const CANNOT_WEAR_MESSAGE: u32 = 0x011d_42ac;
const BROKEN_ITEM_MESSAGE: u32 = 0x011d_213c;
const CANNOT_USE_MESSAGE: u32 = 0x011d_39fc;
const EQUIP_FAILED_MESSAGE: u32 = 0x011d_201c;
const CANNOT_REMOVE_MESSAGE: u32 = 0x011d_3864;
/// The sound name `ITMTorchHeldEquip`, the format of the furniture's missing animation and the two
/// run-time type descriptors `AddWornItem` casts between.
const TORCH_EQUIP_SOUND_NAME: u32 = 0x0108_48d8;
const NO_ANIMATION_FORMAT: u32 = 0x0108_48ec;
const CAST_SOURCE_TYPE: u32 = 0x0118_3028;
const CAST_TARGET_TYPE: u32 = 0x0118_3978;

/// The form types the equip code switches on: armor, book, 0x1a, food, light, weapon, ammo,
/// potion, 0x33.
const ARMOR: u32 = 0x18;
const BOOK: u32 = 0x19;
const TYPE_1A: u32 = 0x1a;
const FOOD: u32 = 0x1d;
const LIGHT: u32 = 0x1e;
const WEAPON: u32 = 0x28;
const AMMO: u32 = 0x29;
const POTION: u32 = 0x2f;
const TYPE_33: u32 = 0x33;
/// The action flags set for a used item and a removed one.
const USED: u32 = 2;
const REMOVED: u32 = 8;
/// The biped slots the equip code walks.
const BIPED_SLOTS: u32 = 0x14;

/// The actor's process (+0x68), its magic target (+0x94).
const PROCESS: u32 = 0x68;
const MAGIC_TARGET: u32 = 0x94;

/// Callees by address.
const FORM_TYPE: u32 = 0x0040_1170;
const IS_IN_MENU_MODE: u32 = 0x0070_2360;
const SET_ACTION_FLAG: u32 = 0x005a_c750;
const EXTRA_LIST_OF: u32 = 0x005d_43c0;
const SHOW_MESSAGE: u32 = 0x0070_52f0;
const CREATE_MESSAGE: u32 = 0x0040_3df0;
const CREATE_MESSAGE_ALT: u32 = 0x004c_69f0;
const BIPED_IS_POWER_ARMOR: u32 = 0x0048_0d10;
const EXTRA_LIST_CAN_NOT_WEAR: u32 = 0x0041_8b10;
const INVENTORY_CHANGES_OF: u32 = 0x004b_f220;
const BIPED_MODEL_OF: u32 = 0x0048_0db0;
const FORM_HEALTH: u32 = 0x0048_73d0;
const FORM_FLAG_TEST: u32 = 0x004c_0bf0;
const PLAYER_EQUIP_STEP: u32 = 0x0096_27f0;
const PLAYER_AMMO_SWAP_HELPER: u32 = 0x0094_62c0;
const ACTOR_EQUIP_STEP_C: u32 = 0x008c_1940;
const ACTOR_EQUIP_STEP_D: u32 = 0x008c_17c0;
const ITEM_GROUP_INDEX: u32 = 0x0044_6390;
const ITEM_HAS_MOD_EFFECT_ACTIVE: u32 = 0x004b_da70;
const FORM_CLIP_ROUNDS: u32 = 0x004f_e160;
const COUNT_FOR_CLIPS: u32 = 0x004a_8f20;
const AMMO_NOTIFY_LEVEL: u32 = 0x0057_0f60;
const AMMO_NOTIFY: u32 = 0x008c_e180;
const OPERATOR_NEW: u32 = 0x0040_1000;
const ITEM_CHANGE_CONSTRUCT: u32 = 0x004b_c550;
const BOOK_SKILL_NUMBER: u32 = 0x0051_4fd0;
const BOOK_READ: u32 = 0x0051_5040;
const MISC_STAT_INCREMENT: u32 = 0x004d_5c60;
const GET_DEFAULT_OBJECT: u32 = 0x0058_db10;
const POTION_NOTIFY: u32 = 0x005f_5950;
const PLAYER_POISON_CHOICE: u32 = 0x0095_e6f0;
const ACTOR_DRINK_POTION: u32 = 0x008c_1f80;
const ACTOR_CAN_USE_FORM: u32 = 0x0080_f7d0;
const PLAYER_NOTIFY_EQUIPPED: u32 = 0x0095_ea30;
const BIPED_FILLS_SLOT: u32 = 0x0048_0af0;
const GET_PIPBOY: u32 = 0x0070_5990;
const PIPBOY_REFRESH: u32 = 0x007f_a990;
const DATA_HANDLER_GET_SOUND: u32 = 0x0046_16c0;
const PLAYER_STATE_SET: u32 = 0x005c_4210;
const FURNITURE_CAN_SIT_ON: u32 = 0x0050_93f0;
const FURNITURE_CAN_SLEEP_ON: u32 = 0x0050_9420;
const MARKER_ANGLE: u32 = 0x0056_8650;
const GET_SCALE: u32 = 0x0056_7400;
const MARKER_NUMBER: u32 = 0x0050_94b0;
const FURNITURE_MARKER_TARGET_OFFSET: u32 = 0x0050_9920;
const MATRIX_MAKE_ROTATION: u32 = 0x004a_0c90;
const SET_MARKER_USED: u32 = 0x0056_8020;
const CONTROLLER_SET_POSITION: u32 = 0x0056_20e0;
const ANIMATION_CLEAR_GROUP: u32 = 0x0049_6080;
const FURNITURE_MARKER_HEIGHT: u32 = 0x0050_99c0;
const REFERENCE_FULL_NAME: u32 = 0x0055_d520;
const LOG_MESSAGE: u32 = 0x005b_5e40;
const ANIMATION_STEP: u32 = 0x0049_74a0;
const ANIMATION_BLEND_OUT: u32 = 0x0049_94f0;
const ANIMATION_PLAY_GROUP: u32 = 0x0049_4740;
const PLAYER_REMOVE_QUEUED_ENCHANTMENT: u32 = 0x0095_eb10;
const SOUND_HANDLE_IS_PLAYING: u32 = 0x00ad_8930;
const SOUND_HANDLE_FADE_OUT_AND_RELEASE: u32 = 0x00ad_8da0;
const SOUND_HANDLE_RELEASE: u32 = 0x00ad_8d10;
const PLAYER_GET_BIPED: u32 = 0x0095_0b00;
const INVENTORY_WORN_ITEM: u32 = 0x004c_8c10;
const BIPED_CLEAR_SLOT: u32 = 0x004a_aff0;
const ITEM_RELEASE: u32 = 0x0044_59e0;
const FORM_WEAPON_MOD_KIND: u32 = 0x004b_d880;
const INVENTORY_APPLY_EQUIP: u32 = 0x004b_ffe0;
const NPC_INIT_WORN_OBJECT: u32 = 0x0060_61b0;
const FORM_ENCHANTING: u32 = 0x004b_e330;
const MAGIC_ITEM_PRELOAD: u32 = 0x0040_a420;
const MAGIC_ITEM_UNLOAD: u32 = 0x0040_b800;
const REFRACTION_CONDITION: u32 = 0x005b_9b00;
const INVENTORY_REMOVE: u32 = 0x004c_0cf0;

/// A word's low byte (a byte argument or answer).
#[allow(clippy::cast_possible_truncation)]
fn low_byte(word: u32) -> u8 {
    word as u8
}

/// A word as the exe's signed integer.
fn signed(word: u32) -> i32 {
    i32::from_le_bytes(word.to_le_bytes())
}

/// The form's type (`00401170`, by address).
fn form_type(e: &mut Engine, form: u32) -> u32 {
    e.call(FORM_TYPE, &args![form]).u32()
}

/// The actor's process (its word +0x68, read afresh where the exe reads it).
fn process_of(e: &Engine, actor: u32) -> u32 {
    e.mem.u32(actor.wrapping_add(PROCESS))
}

/// The reference's extra data list (`005d43c0`, by address).
fn extra_list(e: &mut Engine, reference: u32) -> u32 {
    e.call(EXTRA_LIST_OF, &args![reference]).u32()
}

/// Whether the combat object answers its test (`0047c850`, the draw family's: false).
fn combat_test(e: &mut Engine) -> bool {
    let combat_object = e.mem.u32(COMBAT_OBJECT);
    typed_call!(
        draw::FAMILY,
        0x0047_c850,
        draw::shapes::answers_false(e, combat_object)
    )
}

/// `SetActionFlag` (`005ac750`, overridable: by address) on `target` with `list`, the item as the
/// caller word JIP LN NVSE's `MarkScriptEvent` reads while it has users.
fn set_action_flag(e: &mut Engine, item: u32, target: u32, list: u32, flag: u32) {
    let _caller = e.mark_caller_word(Hook::MarkScriptEvent, item);
    e.call(SET_ACTION_FLAG, &args![target, list, flag]);
}

/// Shows a message: `creator` (`00403df0`, typed, or `004c69f0`) makes it from the setting, then
/// `QueueUIMessage` (`007052f0`, overridable: by address) shows it with the icon and the duration
/// (`FLD`/`FSTP`: a signalling NaN quieted).
fn show_message(e: &mut Engine, creator: u32, setting: u32, icon: u32) {
    let duration = x87_quiet_bits(e.mem.u32(MESSAGE_DURATION));
    let message = if creator == CREATE_MESSAGE {
        typed_call!(
            game_update::FAMILY,
            0x0040_3df0,
            game_update::readers::setting_string(e, setting)
        )
    } else {
        e.call(creator, &args![setting]).u32()
    };
    e.call(
        SHOW_MESSAGE,
        &args![message, 0u32, icon, 0u32, duration, 0u32],
    );
}

// Typed from 0088c650
/// `Actor::QueueEquipObject`: form types 0x19, 0x1d and 0x2f are equipped at once (then JIP's
/// `EquipAidItem` seam, while the hook has users); for 0x18, 0x28, 0x29 and 0x33 the equip is made
/// at once when the actor has no process, its process level is above 1, it is the player in a
/// menu or the save/load object's flag 2 is set, and is queued in the process (slot 0x178)
/// otherwise. Other types do nothing.
#[allow(clippy::too_many_arguments)]
pub fn queue_equip_object(
    e: &mut Engine,
    this: Ptr,
    item: Ptr,
    count: i32,
    extra: Ptr,
    flag_a: u8,
    flag_b: u8,
    flag_c: u8,
) {
    let actor = this.addr();
    match form_type(e, item.addr()) {
        ARMOR | WEAPON | AMMO | TYPE_33 => {
            let process = process_of(e, actor);
            let at_once = process == 0
                || signed(typed_call!(
                    leaf::FAMILY,
                    0x0045_cd60,
                    leaf::word_at_28(e, process)
                )) > 1
                || (actor == e.mem.u32(PLAYER) && e.call(IS_IN_MENU_MODE, &[]).bool())
                || {
                    let save_load = e.mem.u32(SAVE_LOAD_GAME);
                    typed_call!(
                        extra_data::FAMILY,
                        0x0042_ce10,
                        extra_data::classes::flag_2_of_244(e, save_load)
                    )
                };
            if at_once {
                typed_call!(
                    FAMILY,
                    0x0088_c830,
                    equip_object(e, this, item, count, extra, flag_a, flag_b, flag_c)
                );
            } else {
                e.vcall(
                    process,
                    0x178,
                    &args![
                        actor, 1u32, item, count, extra, flag_a, flag_b, 0u32, 0u32, 0u32, flag_c
                    ],
                );
            }
        }
        BOOK | FOOD | POTION => {
            typed_call!(
                FAMILY,
                0x0088_c830,
                equip_object(e, this, item, count, extra, flag_a, flag_b, flag_c)
            );
            if e.hook_users(Hook::EquipAidItem) != 0 {
                e.site(0x0088_c74e, &[item.addr(), actor]);
            }
        }
        _ => {}
    }
}

// Typed from 0088c790
/// `Actor::QueueUnEquipObject`: queues the removal in the process (slot 0x178) when the actor has
/// a process at level 0 or 1 and is not the player in a menu; otherwise removes at once.
#[allow(clippy::too_many_arguments)]
pub fn queue_un_equip_object(
    e: &mut Engine,
    this: Ptr,
    item: Ptr,
    count: i32,
    extra: Ptr,
    flag_a: u8,
    flag_b: u8,
    flag_c: u8,
) {
    let actor = this.addr();
    let process = process_of(e, actor);
    if process != 0
        && signed(typed_call!(
            leaf::FAMILY,
            0x0045_cd60,
            leaf::word_at_28(e, process)
        )) <= 1
        && (actor != e.mem.u32(PLAYER) || !e.call(IS_IN_MENU_MODE, &[]).bool())
    {
        e.vcall(
            process,
            0x178,
            &args![actor, 0u32, item, count, extra, 0u32, 0u32, 0u32, flag_a, flag_b, flag_c],
        );
        return;
    }
    typed_call!(
        FAMILY,
        0x0088_d7d0,
        un_equip_object(e, this, item, count, extra, flag_a, flag_b, flag_c)
    );
}

/// The words of `AddWornItem`'s seams: the actor, the item, the count, the extra list, the flag.
fn worn_words(actor: u32, form: u32, count: i32, extra: u32, flag: u8) -> [u32; 5] {
    [
        actor,
        form,
        u32::from_le_bytes(count.to_le_bytes()),
        extra,
        u32::from(flag),
    ]
}

/// `AddWornItem` at one of `EquipObject`'s calls: the seam's answer there, or the call.
fn add_worn_item_unless(
    e: &mut Engine,
    answer: Option<u32>,
    [actor, form, count, extra, flag]: [u32; 5],
) -> u8 {
    match answer {
        Some(answer) => low_byte(answer),
        None => typed_call!(
            FAMILY,
            0x0088_db20,
            add_worn_item(
                e,
                Ptr::new(actor),
                Ptr::new(form),
                signed(count),
                Ptr::new(extra),
                low_byte(flag)
            )
        ),
    }
}

/// The torch part of `EquipObject`: for a form of type 0x1e whose sound `ITMTorchHeldEquip`
/// exists, plays it (flags 0x120 when the player is in a menu, 0x102 otherwise).
fn equip_torch_sound(e: &mut Engine, actor: u32, form: u32, is_player: bool) {
    if form_type(e, form) != LIGHT {
        return;
    }
    let handler = e.mem.u32(DATA_HANDLER);
    let sound = e
        .call(
            DATA_HANDLER_GET_SOUND,
            &args![handler, TORCH_EQUIP_SOUND_NAME],
        )
        .u32();
    if sound == 0 {
        return;
    }
    e.with_stack(0x40, |e, frame| {
        let handle = frame.addr();
        let out = handle + 0x20;
        typed_call!(
            extra_data::FAMILY,
            0x0041_a250,
            extra_data::access::sound_handle_init(e, handle)
        );
        let flags = if is_player && e.call(IS_IN_MENU_MODE, &[]).bool() {
            0x120u32
        } else {
            0x102u32
        };
        let argument = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sound));
        typed_call!(
            FAMILY,
            0x0093_3150,
            mobile_object::play_sound_id(
                e,
                Ptr::new(actor),
                word_as(out),
                word_as(argument),
                0u8,
                word_as(flags),
                1u32
            )
        );
        typed_call!(
            dispatch::FAMILY,
            0x0048_3710,
            dispatch::refs::nothing_1(e, out)
        );
        typed_call!(
            dispatch::FAMILY,
            0x0048_3710,
            dispatch::refs::nothing_1(e, handle)
        );
    });
}

/// The statistics `EquipObject` counts for a potion an actor with slot 0x360 uses: 9 for a food
/// item, else 6, 8, 7 or 0x1a when the potion is one of four default objects (0, 3, 2, 0x15), else
/// 0x13 for water.
fn count_potion_statistic(e: &mut Engine, potion: u32) {
    if typed_call!(
        magic::FAMILY,
        0x0040_30b0,
        alchemy_item::addiction_item(e, Ptr::new(potion))
    ) != 0
    {
        e.call(MISC_STAT_INCREMENT, &args![9u32]);
        return;
    }
    for (default_object, statistic) in [(0u32, 6u32), (3, 8), (2, 7), (0x15, 0x1a)] {
        if potion == e.call(GET_DEFAULT_OBJECT, &args![default_object]).u32() {
            e.call(MISC_STAT_INCREMENT, &args![statistic]);
            return;
        }
    }
    if typed_call!(
        magic::FAMILY,
        0x0040_36d0,
        alchemy_item::is_water(e, Ptr::new(potion))
    ) {
        e.call(MISC_STAT_INCREMENT, &args![0x13u32]);
    }
}

// Typed from 0088c830
/// `Actor::EquipObject`: uses or equips `item` by its form type. Armor and weapons refuse broken
/// items (the health from the extra data 0x25 or the form), books are read, food eaten, potions
/// drunk (or offered as poison to the player), ammo swapped, and light, 0x1a and armor go through
/// `AddWornItem` after the use test. The player gets a message for each refusal. `flag_b` lets an
/// item that cannot be worn through, `flag_a` picks the other notify step for the player and
/// `flag_c` asks for the final notification.
#[allow(clippy::too_many_arguments)]
pub fn equip_object(
    e: &mut Engine,
    this: Ptr,
    item: Ptr,
    count: i32,
    extra: Ptr,
    flag_a: u8,
    flag_b: u8,
    flag_c: u8,
) {
    let (actor, form, list) = (this.addr(), item.addr(), extra.addr());
    let mut count = count;
    let player = e.mem.u32(PLAYER);
    let is_player = actor == player;
    let mut unsupported = false;
    let mut action_flag_pending = true;
    let mut notify_flag = 0u32;
    typed_call!(
        FAMILY,
        0x0088_4f80,
        actor_p2_speed::clear_cached_speeds(e, Ptr::new(actor))
    );
    if e.hook_users(Hook::LockEquipment) != 0 && e.site(0x0088_c87a, &[form, actor]).is_some() {
        return;
    }
    if form_type(e, form) == AMMO && e.vcall(form, 0x94, &[]).bool() {
        set_action_flag(e, form, actor, list, USED);
        let own = extra_list(e, actor);
        set_action_flag(e, form, form, own, USED);
        return;
    }
    if is_player
        && typed_call!(
            FAMILY,
            0x0088_d2d0,
            power_armor_training(e, Ptr::new(player))
        ) == 0
        && form != 0
        && form_type(e, form) == ARMOR
        && e.call(BIPED_IS_POWER_ARMOR, &args![form.wrapping_add(0x70)])
            .bool()
    {
        show_message(e, CREATE_MESSAGE, POWER_ARMOR_MESSAGE, MESSAGE_ICON);
        return;
    }
    if list != 0 && e.call(EXTRA_LIST_CAN_NOT_WEAR, &args![list]).bool() && flag_b == 0 {
        if is_player {
            show_message(e, CREATE_MESSAGE, CANNOT_WEAR_MESSAGE, MESSAGE_ICON);
        }
        return;
    }
    let changes = e.call(INVENTORY_CHANGES_OF, &args![actor]).u32();
    let held_count = typed_call!(
        dispatch::FAMILY,
        0x004c_8f30,
        dispatch::refs::item_count(e, Ptr::new(changes), form)
    );
    if form_type(e, form) != AMMO
        && form_type(e, form) != WEAPON
        && list != 0
        && typed_call!(
            extra_data::FAMILY,
            0x0041_8ab0,
            extra_data::access::worn(e, list, false)
        )
    {
        return;
    }
    e.call(BIPED_MODEL_OF, &args![form]);
    if held_count < 1 {
        return;
    }
    if count < 1 && form_type(e, form) == AMMO {
        count = held_count;
    }
    let mut health_data = 0u32;
    if list != 0 {
        health_data = typed_call!(
            dispatch::FAMILY,
            0x0041_0220,
            dispatch::extra::get_extra_data(e, extra, 0x25)
        )
        .addr();
    }
    let health = if health_data != 0 {
        f64::from(e.mem.f32(health_data.wrapping_add(0xc)))
    } else {
        f64::from(e.call(FORM_HEALTH, &args![form]).u32())
    };
    let zero = f64::from_bits(e.mem.u64(ZERO_DOUBLE));
    let mut equip_step = false;
    match form_type(e, form) {
        WEAPON => {
            if count > 1 && !e.call(FORM_FLAG_TEST, &args![form]).bool() {
                count = 1;
            }
            if health > zero {
                let words = worn_words(actor, form, count, list, flag_b);
                let answer = e.site(0x0088_caeb, &words);
                add_worn_item_unless(e, answer, words);
            } else if is_player {
                show_message(e, CREATE_MESSAGE, BROKEN_ITEM_MESSAGE, MESSAGE_ICON);
                action_flag_pending = false;
            }
            if is_player {
                e.call(PLAYER_EQUIP_STEP, &args![player]);
                e.call(PLAYER_AMMO_SWAP_HELPER, &args![player, 0u32, 1u32]);
            }
            e.vcall(actor, 0x3c4, &[]);
            typed_call!(
                FAMILY,
                0x008b_be00,
                actor_p6::reset_float_188(e, Ptr::new(actor))
            );
            typed_call!(
                FAMILY,
                0x008a_cba0,
                actor_life_state::clear_cached_flag_8(e, Ptr::new(actor))
            );
            e.call(ACTOR_EQUIP_STEP_C, &args![actor]);
            e.call(ACTOR_EQUIP_STEP_D, &args![actor]);
        }
        TYPE_33 => {
            let words = worn_words(actor, form, count, list, flag_b);
            let answer = e.site(0x0088_cb97, &words);
            add_worn_item_unless(e, answer, words);
            e.call(PLAYER_EQUIP_STEP, &args![player]);
            e.vcall(actor, 0x3c4, &[]);
        }
        ARMOR => {
            // `test ah, 0x41` / `JP`: above 0.0, or unordered.
            if health > zero || health.is_nan() {
                e.vcall(actor, 0x3c4, &[]);
                equip_torch_sound(e, actor, form, is_player);
                equip_step = true;
            } else {
                if e.vcall(actor, 0x360, &[]).bool() {
                    show_message(e, CREATE_MESSAGE, BROKEN_ITEM_MESSAGE, MESSAGE_ICON);
                }
                action_flag_pending = false;
            }
        }
        LIGHT => {
            equip_torch_sound(e, actor, form, is_player);
            equip_step = true;
        }
        TYPE_1A => equip_step = true,
        AMMO => {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            let held = e.vcall(process, 0x148, &[]).u32();
            let held_form = if held == 0 {
                0
            } else {
                typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, held))
            };
            if held_form != 0
                && !(10..=13).contains(&e.call(ITEM_GROUP_INDEX, &args![held_form]).u32())
            {
                let mod_active =
                    u32::from(e.call(ITEM_HAS_MOD_EFFECT_ACTIVE, &args![held, 2u32]).u8());
                let rounds = e
                    .call(FORM_CLIP_ROUNDS, &args![held_form, mod_active])
                    .u32();
                count = e.call(COUNT_FOR_CLIPS, &args![rounds, count]).i32();
            }
            if e.call(AMMO_NOTIFY_LEVEL, &[]).i32() > 0 {
                e.call(AMMO_NOTIFY, &args![form, count, actor, 1u32, 1u32]);
            }
            let storage = e.call(OPERATOR_NEW, &args![0xcu32]).u32();
            let change = if storage == 0 {
                0
            } else {
                e.call(ITEM_CHANGE_CONSTRUCT, &args![storage, form, count])
                    .u32()
            };
            let process = process_of(e, actor);
            e.vcall(process, 0x168, &args![change]);
        }
        FOOD => {
            set_action_flag(e, form, actor, list, USED);
            if !e.vcall(form, 0x94, &[]).bool() {
                typed_call!(
                    FAMILY,
                    0x008c_1de0,
                    actor_magic::eat(
                        e,
                        Ptr::new(actor),
                        Ptr::new(form),
                        Ptr::new(list),
                        !is_player
                    )
                );
                typed_call!(
                    FAMILY,
                    0x008a_ded0,
                    actor_melee::play_pickup_sound(e, Ptr::new(actor), Ptr::new(form), 1u8, 1u8)
                );
            } else if is_player {
                show_message(e, CREATE_MESSAGE, CANNOT_USE_MESSAGE, MESSAGE_ICON);
            }
            return;
        }
        BOOK => {
            if e.vcall(actor, 0x360, &[]).bool()
                && e.call(BOOK_SKILL_NUMBER, &args![form]).i32() != -1
                && e.call(BOOK_READ, &args![form, actor]).bool()
            {
                e.vcall(
                    actor,
                    0x17c,
                    &args![form, list, 1u32, 0u32, 0u32, 0u32, 0u32, 0u32, 1u32, 0u32],
                );
                typed_call!(
                    FAMILY,
                    0x008a_ded0,
                    actor_melee::play_pickup_sound(e, Ptr::new(actor), Ptr::new(form), 1u8, 1u8)
                );
                return;
            }
        }
        POTION => {
            notify_flag = 1;
            if form != 0 {
                if e.vcall(actor, 0x360, &[]).bool() {
                    count_potion_statistic(e, form);
                }
                if typed_call!(
                    magic::FAMILY,
                    0x0040_5da0,
                    effect_item_list::can_be_poison(e, Ptr::new(form.wrapping_add(0x3c)))
                ) {
                    if is_player {
                        e.call(PLAYER_POISON_CHOICE, &args![player, form]);
                        return;
                    }
                } else {
                    for notification in [5u32, 9] {
                        e.call(
                            POTION_NOTIFY,
                            &args![notification, 1u32, form, 0u32, 0u32, 0u32, 0u32],
                        );
                    }
                    set_action_flag(e, form, actor, list, USED);
                    if e.call(ACTOR_DRINK_POTION, &args![actor, form, list, !is_player])
                        .bool()
                    {
                        typed_call!(
                            FAMILY,
                            0x008a_ded0,
                            actor_melee::play_pickup_sound(
                                e,
                                Ptr::new(actor),
                                Ptr::new(form),
                                1u8,
                                word_as(notify_flag)
                            )
                        );
                    }
                    return;
                }
            }
        }
        _ => unsupported = true,
    }
    if equip_step {
        if e.call(ACTOR_CAN_USE_FORM, &args![actor, form, list]).bool() {
            if count > 1 {
                count = 1;
            }
            let words = worn_words(actor, form, count, list, flag_b);
            let answer = e.site(0x0088_cd11, &words);
            if add_worn_item_unless(e, answer, words) != 0 {
                if is_player && flag_a == 0 {
                    e.call(PLAYER_NOTIFY_EQUIPPED, &args![player, form, list]);
                } else {
                    typed_call!(
                        FAMILY,
                        0x008c_2630,
                        actor_magic::cast_enchantment(e, Ptr::new(actor), Ptr::new(form), list)
                    );
                }
                let biped = e.call(BIPED_MODEL_OF, &args![form]).u32();
                if biped != 0
                    && e.call(BIPED_FILLS_SLOT, &args![biped, 6u32, 0u32, 0u32])
                        .bool()
                {
                    let pipboy = e.call(GET_PIPBOY, &[]).u32();
                    if pipboy != 0 {
                        e.call(PIPBOY_REFRESH, &args![pipboy]);
                    }
                }
            }
        } else if is_player {
            show_message(e, CREATE_MESSAGE, EQUIP_FAILED_MESSAGE, 0);
            return;
        }
    }
    if unsupported && is_player {
        show_message(e, CREATE_MESSAGE, CANNOT_WEAR_MESSAGE, MESSAGE_ICON);
    }
    if is_player && flag_c != 0 {
        typed_call!(
            FAMILY,
            0x008a_ded0,
            actor_melee::play_pickup_sound(
                e,
                Ptr::new(actor),
                Ptr::new(form),
                1u8,
                word_as(notify_flag)
            )
        );
    }
    if !combat_test(e) && action_flag_pending {
        set_action_flag(e, form, actor, list, USED);
        let own = extra_list(e, actor);
        set_action_flag(e, form, form, own, USED);
    }
}

// Typed from 0088d2d0
/// The byte +0x7c7 (the player's power armour training, in `EquipObject`).
pub fn power_armor_training(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(0x7c7))
}

// Typed from 0088d2f0
/// `Actor::PutActorInChairBedQuick`: puts the actor on the marker of `furniture` at once (`marker`:
/// the position at +0, the angle in thousandths at +0xc, the marker's number at +0xe). Answers 0
/// without an animation or a character controller, or when the furniture can be neither sat nor
/// slept on; 0 too (after the furniture state's reset) when the process has no animation for it;
/// else 1. With `sleeping` the actor goes to state 6 and then 9, else 1 and then 4.
pub fn put_in_chair_bed_quick(
    e: &mut Engine,
    this: Ptr,
    furniture: Ptr,
    marker: Ptr,
    marker_user: u32,
    sleeping: u8,
) -> u8 {
    let (actor, reference, at) = (this.addr(), furniture.addr(), marker.addr());
    let player = e.mem.u32(PLAYER);
    let is_player = actor == player;
    let saved_state = typed_call!(
        game_update::FAMILY,
        0x004e_af60,
        game_update::readers::third_person(e, player)
    );
    if is_player {
        e.call(PLAYER_STATE_SET, &args![player, 1u32]);
    }
    let animation = e.vcall(actor, 0x1e4, &[]).u32();
    if animation == 0
        || typed_call!(FAMILY, 0x0093_06d0, mobile_object::char_controller(e, this)) == 0
    {
        return 0;
    }
    let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
    if !e.call(FURNITURE_CAN_SIT_ON, &args![form]).bool()
        && !e.call(FURNITURE_CAN_SLEEP_ON, &args![form]).bool()
    {
        return 0;
    }
    let angle = e.call(MARKER_ANGLE, &args![at]).f32();
    e.vcall(actor, 0x2c4, &args![angle]);
    let scale = e.call(GET_SCALE, &args![actor]).f32();
    let marker_number = e.call(MARKER_NUMBER, &args![at]).u32();
    e.with_stack(0x60, |e, frame| {
        let matrix = frame.addr();
        let offset = matrix + 0x30;
        let rotated = matrix + 0x40;
        let sum = matrix + 0x50;
        e.call(
            FURNITURE_MARKER_TARGET_OFFSET,
            &args![form, offset, marker_number, scale],
        );
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix));
        let angle = e.call(MARKER_ANGLE, &args![at]).f32();
        e.call(MATRIX_MAKE_ROTATION, &args![matrix, angle]);
        let result = typed_call!(
            dispatch::FAMILY,
            0x004b_4500,
            dispatch::math::rotate(
                e,
                Ptr::<NiMatrix3>::new(matrix),
                Ptr::<NiPoint3>::new(rotated),
                Ptr::<NiPoint3>::new(offset)
            )
        )
        .addr();
        for word in 0..3 {
            let value = e.mem.u32(result.wrapping_add(4 * word));
            e.mem.set_u32(offset + 4 * word, value);
        }
        let process = process_of(e, actor);
        e.vcall(process, 0x284, &args![2u32]);
        e.call(SET_MARKER_USED, &args![reference, marker_user, 1u32]);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, at));
        let position = typed_call!(
            pathing::FAMILY,
            0x0043_9e90,
            pathing::point::add(
                e,
                Ptr::<NiPoint3>::new(at),
                Ptr::<NiPoint3>::new(sum),
                Ptr::<NiPoint3>::new(offset)
            )
        )
        .addr();
        e.vcall(actor, 0x2a8, &args![position]);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, at));
        let controller = typed_call!(FAMILY, 0x0093_06d0, mobile_object::char_controller(e, this));
        e.call(CONTROLLER_SET_POSITION, &args![controller, at]);
        let animation = e.vcall(actor, 0x1e4, &[]).u32();
        e.call(ANIMATION_CLEAR_GROUP, &args![animation, 0x14u32, 0.0f32]);
        if is_player {
            let animation = typed_call!(
                game_update::FAMILY,
                0x0095_0a60,
                game_update::player_steps::animation(e, player, 1)
            );
            e.call(ANIMATION_CLEAR_GROUP, &args![animation, 0x14u32, 0.0f32]);
        }
        let marker_number = e.call(MARKER_NUMBER, &args![at]).u32();
        let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
        let height = e
            .call(FURNITURE_MARKER_HEIGHT, &args![form, marker_number])
            .f32();
        typed_call!(
            FAMILY,
            0x0093_1d30,
            mobile_object::turn_by(e, Ptr::new(actor), word_as(height))
        );
        let user_byte = marker_user & 0xff;
        let process = process_of(e, actor);
        if sleeping != 0 {
            e.vcall(process, 0x4c0, &args![actor, 6u32, reference, user_byte]);
            let process = process_of(e, actor);
            e.vcall(process, 0x284, &args![1u32]);
        } else {
            e.vcall(process, 0x4c0, &args![actor, 1u32, reference, user_byte]);
        }
        let process = process_of(e, actor);
        let placed = if e.vcall(process, 0x4d8, &args![actor]).bool() {
            let process = process_of(e, actor);
            if sleeping != 0 {
                let face = typed_call!(
                    FAMILY,
                    0x008a_dcb0,
                    actor_life_state::face_animation_data(e, Ptr::new(actor))
                );
                if face != 0 {
                    e.vcall(face, 0xd8, &args![1u32, 0u32]);
                }
                e.vcall(process, 0x4c0, &args![actor, 9u32, reference, user_byte]);
            } else {
                e.vcall(process, 0x4c0, &args![actor, 4u32, reference, user_byte]);
            }
            1
        } else {
            let furniture_name = e.call(REFERENCE_FULL_NAME, &args![reference]).u32();
            let actor_name = e.call(REFERENCE_FULL_NAME, &args![actor]).u32();
            e.call(
                LOG_MESSAGE,
                &args![NO_ANIMATION_FORMAT, actor_name, furniture_name],
            );
            let process = process_of(e, actor);
            e.vcall(process, 0x4c0, &args![actor, 0u32, 0u32, 0x7fu32]);
            0
        };
        if is_player && saved_state == 0 {
            e.call(PLAYER_STATE_SET, &args![player, 0u32]);
        }
        placed
    })
}

// Typed from 0088d640
/// `Actor::GetOutofFurnitureQuick`: when the process's slot 0x4bc says the actor is on furniture,
/// clears (on a load, or with the player sleeping or resting) or blends out the furniture's
/// animation group, plays the group the actor leaves with (not for the player), resets the
/// process (slots 0x71c and 0x84) and the chase bip.
pub fn get_out_of_furniture_quick(e: &mut Engine, this: Ptr) {
    let actor = this.addr();
    let process = process_of(e, actor);
    if e.vcall(process, 0x4bc, &[]).u32() == 0 {
        return;
    }
    let player = e.mem.u32(PLAYER);
    let is_player = actor == player;
    let saved_state = typed_call!(
        game_update::FAMILY,
        0x004e_af60,
        game_update::readers::third_person(e, player)
    );
    if is_player {
        e.call(PLAYER_STATE_SET, &args![player, 1u32]);
    }
    let animation = e.vcall(actor, 0x1e4, &[]).u32();
    if animation != 0 {
        let save_load = e.mem.u32(SAVE_LOAD_GAME);
        if typed_call!(
            extra_data::FAMILY,
            0x0042_ce10,
            extra_data::classes::flag_2_of_244(e, save_load)
        ) || typed_call!(
            FAMILY,
            0x0094_df60,
            movement::is_sleeping_or_resting(e, Ptr::new(player))
        ) {
            e.call(ANIMATION_STEP, &args![animation]);
            e.call(ANIMATION_CLEAR_GROUP, &args![animation, 0x14u32, 0.0f32]);
        } else {
            e.call(ANIMATION_BLEND_OUT, &args![animation, 0x14u32, 0u32]);
        }
        let process = process_of(e, actor);
        let held = e.vcall(process, 0x148, &[]).u32();
        let group = typed_call!(
            FAMILY,
            0x0089_7910,
            actor_p3::actor_get_anim_group(
                e,
                Ptr::new(actor),
                0u32,
                held,
                1u8,
                Ptr::new(animation)
            )
        );
        if is_player {
            let player_animation = typed_call!(
                game_update::FAMILY,
                0x0095_0a60,
                game_update::player_steps::animation(e, player, 1)
            );
            e.call(
                ANIMATION_CLEAR_GROUP,
                &args![player_animation, 0x14u32, 0.0f32],
            );
        } else if typed_call!(
            animation::FAMILY,
            0x005f_2440,
            animation::anim_group::type_of(e, group)
        ) == 0
        {
            e.call(
                ANIMATION_PLAY_GROUP,
                &args![
                    animation,
                    u32::from(group),
                    1u32,
                    0xffff_ffffu32,
                    0xffff_ffffu32
                ],
            );
        }
        let process = process_of(e, actor);
        e.vcall(process, 0x71c, &args![0u32]);
    }
    let process = process_of(e, actor);
    e.vcall(process, 0x84, &args![actor]);
    typed_call!(
        FAMILY,
        0x0093_1fb0,
        mobile_object::set_chase_bip(e, Ptr::new(actor), 0u8)
    );
    if is_player && saved_state == 0 {
        e.call(PLAYER_STATE_SET, &args![player, 0u32]);
    }
}

// Typed from 0088d7d0
/// `Actor::UnEquipObject`: takes `item` off. Refuses (with a message for the player) an extra list
/// that cannot be taken off while the actor's slot 0x22c is false; armor (after slot 0x3c4) and
/// type 0x1a drop their magic effects, tell the player's menu and go through the removal
/// (`0088e110`); a weapon goes through it too, then releases the idle and attack sounds, resets
/// the process (slots 0x458, 0x14c, 0x168, 0x3e4) and runs the actor's steps. Answers the
/// removal's answer, 0 when refused or for other types. The fifth stack word is not read.
#[allow(clippy::too_many_arguments)]
pub fn un_equip_object(
    e: &mut Engine,
    this: Ptr,
    item: Ptr,
    count: i32,
    extra: Ptr,
    flag_a: u8,
    _unused: u8,
    flag_c: u8,
) -> u8 {
    let (actor, form, list) = (this.addr(), item.addr(), extra.addr());
    let player = e.mem.u32(PLAYER);
    let is_player = actor == player;
    typed_call!(
        FAMILY,
        0x0088_4f80,
        actor_p2_speed::clear_cached_speeds(e, Ptr::new(actor))
    );
    if list != 0
        && e.call(EXTRA_LIST_CAN_NOT_WEAR, &args![list]).bool()
        && !e.vcall(actor, 0x22c, &args![0u32]).bool()
    {
        if is_player {
            show_message(e, CREATE_MESSAGE_ALT, CANNOT_REMOVE_MESSAGE, 0);
        }
        return 0;
    }
    let worn = list != 0
        && typed_call!(
            extra_data::FAMILY,
            0x0041_8ab0,
            extra_data::access::worn(e, list, true)
        );
    if form == 0 {
        return 0;
    }
    let kind = form_type(e, form);
    match kind {
        ARMOR | TYPE_1A => {
            if kind == ARMOR {
                e.vcall(actor, 0x3c4, &[]);
            }
            typed_call!(
                magic::FAMILY,
                0x0082_48e0,
                magic_target::dispel_source(
                    e,
                    Ptr::new(actor.wrapping_add(MAGIC_TARGET)),
                    form,
                    true
                )
            );
            if is_player {
                if e.call(IS_IN_MENU_MODE, &[]).bool()
                    && !typed_call!(
                        FAMILY,
                        0x0094_df60,
                        movement::is_sleeping_or_resting(e, Ptr::new(player))
                    )
                {
                    typed_call!(
                        magic::FAMILY,
                        0x0082_3c40,
                        magic_target::update_target(
                            e,
                            Ptr::new(player.wrapping_add(MAGIC_TARGET)),
                            0.0
                        )
                    );
                }
                e.call(PLAYER_REMOVE_QUEUED_ENCHANTMENT, &args![player, form, list]);
                if flag_c != 0 {
                    typed_call!(
                        FAMILY,
                        0x008a_ded0,
                        actor_melee::play_pickup_sound(e, Ptr::new(actor), word_as(form), 0u8, 0u8)
                    );
                }
            }
            typed_call!(
                FAMILY,
                0x0088_e110,
                remove_item(e, this, item, count, extra, u8::from(worn), flag_a)
            )
        }
        WEAPON => {
            let result = typed_call!(
                FAMILY,
                0x0088_e110,
                remove_item(e, this, item, count, extra, u8::from(worn), flag_a)
            );
            e.with_stack(0x20, |e, handle| {
                let handle = handle.addr();
                typed_call!(
                    extra_data::FAMILY,
                    0x0041_a250,
                    extra_data::access::sound_handle_init(e, handle)
                );
                let own = extra_list(e, actor);
                typed_call!(
                    extra_data::FAMILY,
                    0x0041_89c0,
                    extra_data::access::weapon_idle_sound(e, own, handle)
                );
                release_sound_handle(e, handle);
                let own = extra_list(e, actor);
                typed_call!(
                    extra_data::FAMILY,
                    0x0041_a3e0,
                    extra_data::access::set_weapon_idle_sound(e, own, handle)
                );
                let own = extra_list(e, actor);
                typed_call!(
                    extra_data::FAMILY,
                    0x0041_8a00,
                    extra_data::access::weapon_attack_sound(e, own, handle)
                );
                release_sound_handle(e, handle);
                let own = extra_list(e, actor);
                typed_call!(
                    extra_data::FAMILY,
                    0x0041_a540,
                    extra_data::access::set_weapon_attack_sound(e, own, handle)
                );
                let process = process_of(e, actor);
                if process != 0 {
                    e.vcall(process, 0x458, &args![actor, 0u32]);
                    if e.vcall(process, 0x14c, &[]).u32() != 0 {
                        e.vcall(process, 0x168, &args![0u32]);
                    }
                    if e.vcall(process, 0x3e4, &[]).u32() == 7 {
                        typed_call!(FAMILY, 0x0089_4cc0, actor_steps::set_block(e, this, 0));
                    }
                }
                typed_call!(
                    FAMILY,
                    0x008b_be00,
                    actor_p6::reset_float_188(e, Ptr::new(actor))
                );
                e.call(ACTOR_EQUIP_STEP_C, &args![actor]);
                e.call(ACTOR_EQUIP_STEP_D, &args![actor]);
                if is_player && flag_c != 0 {
                    typed_call!(
                        FAMILY,
                        0x008a_ded0,
                        actor_melee::play_pickup_sound(e, Ptr::new(actor), word_as(form), 0u8, 0u8)
                    );
                }
                typed_call!(
                    dispatch::FAMILY,
                    0x0048_3710,
                    dispatch::refs::nothing_1(e, handle)
                );
            });
            result
        }
        _ => 0,
    }
}

/// Releases a sound handle: fades it out (500) when it is playing, else releases it at once.
fn release_sound_handle(e: &mut Engine, handle: u32) {
    if e.call(SOUND_HANDLE_IS_PLAYING, &args![handle]).bool() {
        e.call(SOUND_HANDLE_FADE_OUT_AND_RELEASE, &args![handle, 500u32]);
    } else {
        e.call(SOUND_HANDLE_RELEASE, &args![handle]);
    }
}

/// The first word of the worn entry, then the word it points to (`00559450`, then the identity
/// `006815c0`).
fn worn_entry_word(e: &mut Engine, worn: u32) -> u32 {
    let first = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, worn));
    let pointer = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, first));
    e.mem.u32(pointer)
}

// Typed from 0088db20
/// `Actor::AddWornItem`: takes off whatever holds the biped slots `item` fills (each through
/// `UnEquipObject`), then replaces the held items (a weapon or type 0x33: the held item taken off
/// and the weapon equipped through slot 0x3ec; ammo: the held ammo taken off), applies the equip
/// to the inventory changes (`004bffe0`) and finishes with the NPC's worn object, the enchantment's
/// preload and the refraction. Answers 0 when a worn item that cannot be taken off blocks it
/// (unless the combat object's test holds), else 1.
pub fn add_worn_item(e: &mut Engine, this: Ptr, item: Ptr, count: i32, extra: Ptr, flag: u8) -> u8 {
    let (actor, form, list) = (this.addr(), item.addr(), extra.addr());
    let player = e.mem.u32(PLAYER);
    let is_player = actor == player;
    let biped_data = if is_player {
        e.call(PLAYER_GET_BIPED, &args![player, 0u32]).u32()
    } else {
        e.vcall(actor, 0x1e8, &[]).u32()
    };
    let biped = e.call(BIPED_MODEL_OF, &args![form]).u32();
    e.call(INVENTORY_CHANGES_OF, &args![actor]);
    let mut blocked = false;
    if biped != 0 && biped_data != 0 {
        for slot in 0..BIPED_SLOTS {
            if !e
                .call(BIPED_FILLS_SLOT, &args![biped, slot, 0u32, 0u32])
                .bool()
            {
                continue;
            }
            for inner in 0..BIPED_SLOTS {
                let equipped = typed_call!(
                    FAMILY,
                    0x0088_e0f0,
                    biped_slot_entry(e, Ptr::new(biped_data), inner)
                );
                let cast = typed_call!(
                    crt::FAMILY,
                    0x00ec_43fb,
                    crt::rtti::rt_dyn_cast(e, equipped, 0, CAST_SOURCE_TYPE, CAST_TARGET_TYPE, 0)
                );
                if cast == 0
                    || !e
                        .call(BIPED_FILLS_SLOT, &args![cast, slot, 0u32, 0u32])
                        .bool()
                    || form_type(e, equipped) == 0xc
                {
                    continue;
                }
                let own = extra_list(e, actor);
                let changes = typed_call!(
                    extra_data::FAMILY,
                    0x0041_8520,
                    extra_data::access::container_changes(e, own)
                );
                let worn = e
                    .call(INVENTORY_WORN_ITEM, &args![changes, slot, 0u32])
                    .u32();
                let mut worn_extra = 0u32;
                if worn != 0
                    && typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, worn)) != 0
                    && worn_entry_word(e, worn) != 0
                {
                    let worn_list = worn_entry_word(e, worn);
                    if e.call(EXTRA_LIST_CAN_NOT_WEAR, &args![worn_list]).bool() {
                        blocked = true;
                    }
                    worn_extra = worn_entry_word(e, worn);
                }
                if !blocked {
                    let notice = worn_take_off_word(e);
                    typed_call!(
                        FAMILY,
                        0x0088_d7d0,
                        un_equip_object(
                            e,
                            this,
                            Ptr::new(equipped),
                            1,
                            Ptr::new(worn_extra),
                            0,
                            0,
                            notice
                        )
                    );
                    for removed_slot in 0..BIPED_SLOTS {
                        if e.call(BIPED_FILLS_SLOT, &args![cast, removed_slot, 0u32, 0u32])
                            .bool()
                        {
                            e.call(
                                BIPED_CLEAR_SLOT,
                                &args![biped_data, removed_slot, 1u32, 0u32],
                            );
                        }
                    }
                }
                if worn != 0 {
                    e.call(ITEM_RELEASE, &args![worn, 1u32]);
                }
            }
        }
    }
    if blocked && !combat_test(e) {
        return 0;
    }
    let process = process_of(e, actor);
    if process != 0 {
        match form_type(e, form) {
            WEAPON | TYPE_33 => {
                let held = e.vcall(process, 0x148, &[]).u32();
                if held == 0 {
                    if is_player {
                        e.vcall(process, 0x458, &args![actor, 0u32]);
                    }
                } else {
                    let mut held_blocks = false;
                    if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, held)) != form
                        && typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, held)) != 0
                        && worn_entry_word(e, held) != 0
                    {
                        let held_list = worn_entry_word(e, held);
                        if e.call(EXTRA_LIST_CAN_NOT_WEAR, &args![held_list]).bool() {
                            held_blocks = true;
                        }
                    }
                    let held_extra = worn_entry_word(e, held);
                    let held_item =
                        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, held));
                    typed_call!(
                        FAMILY,
                        0x0088_d7d0,
                        un_equip_object(
                            e,
                            this,
                            Ptr::new(held_item),
                            1,
                            Ptr::new(held_extra),
                            0,
                            0,
                            0
                        )
                    );
                    if held_blocks && !combat_test(e) {
                        return 0;
                    }
                    if e.vcall(actor, 0x390, &[]).u32() == 0 {
                        typed_call!(
                            FAMILY,
                            0x008b_0b00,
                            actor_reactions::reload_targets(e, Ptr::new(actor), 0u8)
                        );
                    }
                }
                let mut mod_active = 0u32;
                if list != 0 {
                    for mask in [1u8, 2, 4] {
                        if e.call(FORM_WEAPON_MOD_KIND, &args![form, mask]).u32() == 2
                            && typed_call!(
                                extra_data::FAMILY,
                                0x0041_8c00,
                                extra_data::access::weapon_mod_slot_active(e, list, mask)
                            )
                        {
                            mod_active = 1;
                            break;
                        }
                    }
                }
                e.vcall(actor, 0x3ec, &args![form, 0u32, mod_active, 1u32]);
            }
            AMMO => {
                let held = e.vcall(process, 0x14c, &[]).u32();
                if held != 0
                    && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, held)) != form
                {
                    let held_extra = worn_entry_word(e, held);
                    let held_item =
                        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, held));
                    typed_call!(
                        FAMILY,
                        0x0088_d7d0,
                        un_equip_object(
                            e,
                            this,
                            Ptr::new(held_item),
                            1,
                            Ptr::new(held_extra),
                            0,
                            0,
                            1
                        )
                    );
                }
            }
            _ => {}
        }
    }
    let changes = e.call(INVENTORY_CHANGES_OF, &args![actor]).u32();
    e.call(
        INVENTORY_APPLY_EQUIP,
        &args![changes, form, count, actor, list, 0u32, flag],
    );
    if e.vcall(actor, 0x218, &[]).bool() && !is_player && form_type(e, form) != WEAPON {
        let data = e.vcall(actor, 0x1e8, &[]).u32();
        if data != 0 {
            let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, actor));
            e.call(NPC_INIT_WORN_OBJECT, &args![base, actor, data, form]);
        }
    }
    form_type(e, form);
    let enchanting = e.call(FORM_ENCHANTING, &args![form]).u32();
    if enchanting != 0 {
        e.call(
            MAGIC_ITEM_PRELOAD,
            &args![enchanting.wrapping_add(0x18), 0u32],
        );
    }
    if e.call(REFRACTION_CONDITION, &[]).bool()
        && typed_call!(
            FAMILY,
            0x008c_51c0,
            actor_magic::is_refractive(e, Ptr::new(actor))
        )
    {
        let own = extra_list(e, actor);
        let property = typed_call!(
            extra_data::FAMILY,
            0x0042_2820,
            extra_data::followers::refraction_property_extra(e, own)
        );
        let value = x87_quiet_bits(e.mem.u32(property.wrapping_add(0xc)));
        e.vcall(actor, 0x384, &args![1u32, value]);
    }
    1
}

/// The last word of `UnEquipObject` for a worn item [`add_worn_item`] takes off (its `push 1` at
/// `0x88DCDB`). JIP LN NVSE's G14 (a fix, the row `NV_JIP_GAME_PATCHES`) writes 0 there (no
/// un-equip notice): the seam at `0x88DCDC` answers the word. With the word's fixes bit clear: one
/// load, then 1.
#[inline]
fn worn_take_off_word(e: &mut Engine) -> u8 {
    if e.jip_patches() & jip_patches::FIXES != 0 {
        if let Some(word) = e.site(0x0088_dcdc, &[]) {
            return low_byte(word);
        }
    }
    1
}

// Typed from 0088e0f0
/// The entry of slot `slot` of the biped data: the word at `this + 0x2c + 16 * slot`.
pub fn biped_slot_entry(e: &mut Engine, this: Ptr, slot: u32) -> u32 {
    e.mem.u32(
        this.addr()
            .wrapping_add(0x2c)
            .wrapping_add(slot.wrapping_shl(4)),
    )
}

// Typed from 0088e110
/// Removes `item` from the actor's container changes (`004c0cf0`) after setting the removal action
/// flag on the actor and the item (unless the combat object's test holds), and unloads the item's
/// enchantment. Answers 1 for no item, else what `004c0cf0` answers (0 without container changes).
pub fn remove_item(
    e: &mut Engine,
    this: Ptr,
    item: Ptr,
    count: i32,
    extra: Ptr,
    worn: u8,
    flag: u8,
) -> u8 {
    let (actor, form, list) = (this.addr(), item.addr(), extra.addr());
    if form == 0 {
        return 1;
    }
    let mut result = 0u8;
    let own = extra_list(e, actor);
    let changes = typed_call!(
        extra_data::FAMILY,
        0x0041_8520,
        extra_data::access::container_changes(e, own)
    );
    if changes != 0 {
        if !combat_test(e) {
            set_action_flag(e, form, actor, list, REMOVED);
            let own = extra_list(e, actor);
            set_action_flag(e, form, form, own, REMOVED);
        }
        result = e.with_stack(4, |e, local| {
            e.mem.set_u8(local.addr(), 1);
            e.call(
                INVENTORY_REMOVE,
                &args![changes, local, form, count, actor, list, worn, flag, 0u32, 0u32],
            )
            .u8()
        });
    }
    let enchanting = e.call(FORM_ENCHANTING, &args![form]).u32();
    if enchanting != 0 {
        e.call(
            MAGIC_ITEM_UNLOAD,
            &args![enchanting.wrapping_add(0x18), 1u32],
        );
    }
    result
}
