//! `Actor`'s crime and alarm code and the small accessors after it (`Actor`'s source unit, part 7
//! of its translation: `008bec80` to `008c1c80`, with `Actor::FakeWeaponHitSound` and the process's
//! word +0x3f0 setter):
//!
//! - The actor's cached value through its process's cached values (`008bec80`, `008becf0`).
//! - The alarm package (`008bed50`, package type 0x15, its record's byte +0x2c set for guards by
//!   `008bf4e0`) and the two packages aimed at a reference that the crimes start (`008bf500`, type
//!   0x23; `008bf7b0`, type 0x22).
//! - The crimes: `Actor::StealAlarm` (`008bfa40`, a crime of kind 0), the crime of kind 1 against a
//!   victim (`008c00e0`), `Actor::AttackAlarm` (`008c0460`, kind 3) and the crime of kind 4
//!   (`008c09e0`), with the thread's word +0x26c they set around a witness's line (`008bff30`), the
//!   minor and major crime counts (`008bff50`, `008c09b0`), the player's counters +0x744
//!   (`008bff70`), `Actor::IsAngryWithPlayer` (`008bffc0`) and the faction's attack on the player
//!   under the alarm lock (`008c0ec0`) with `IsActorOfFaction` (`008c1010`) and its list walk
//!   (`008c1210`).
//! - The process-dependent refresh (`008c1270`), the combat links (`008c1320`, `008c1470`,
//!   `008c1680`), `Actor::IsTryingToEnterFurniture` (`008c13d0`), the script variable setter and
//!   getter (`008c16c0`, `008c1740`), the reload and equip speeds (`008c17c0`, `008c1940`, with
//!   their animation objects' float setters `008c1920`, `008c1aa0`), the bits of `iMajorCrimes`
//!   (`008c1ac0` to `008c1bc0`), a word's mask (`008c1be0`), `BSSimpleArray<Actor *, 1024>`'s
//!   constructor and deleting destructor (`008c1c00`, `008c1c80`), `NiPointer<HitData>`'s
//!   constructor and destructor (`008c1c30`, `008c1c60`), `Actor::FakeWeaponHitSound` (`008cfad0`)
//!   and the word +0x3f0 setter (`008e2680`).
//!
//! **Native.** Between these the calls are typed calls, and so are the calls to the other typed
//! functions (the leaves, the AI family's and the other families'); `0041ce50` stays a call by
//! address, as the exe pushes the hour it does not read. Every slot is called through the slot and
//! every other callee by address, as the exe calls them; JIP LN's Agility seams in the reload and
//! equip speeds (`008c17d9`, `008c1959`) are kept at the same point.
//!
//! **Threads and floats.** The family runs on main and on the AI threads. The few computed floats
//! are the exe's x87 steps at the running thread's precision (`engine_core::x87`: the stolen weight's
//! product, the speeds' difference, product and sum); a float or double the exe moves through
//! `FLD`/`FSTP` is quieted as that pair quiets a signalling NaN.

use super::{
    actor_core_packages, actor_core_values, actor_factions, actor_p3, actor_reactions,
    actor_save_buffer, actor_steps, middle_low_process, mobile_object, movement, word_as, FAMILY,
};
use crate::{
    ai_queries, cell_refs, crt, dispatch, distant_terrain, draw_f, extra_data, forms, game_update,
    magic, multibound, pathing, scripts,
};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_load32, x87_load64, x87_m32, x87_mul, x87_mul_store32, x87_quiet, x87_quiet_bits,
    x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// The player, the process lists, the calendar and the alarm broadcast's lock.
const PLAYER: u32 = 0x011d_ea3c;
const PROCESS_LISTS: u32 = 0x011e_0e80;
const CALENDAR: u32 = 0x011d_e7b8;
const BROADCAST_LOCK: u32 = 0x011f_1180;

/// The actor's process (+0x68), its actor value owner (+0xa4) and cached values owner (+0xa8), its
/// killer (+0xc0), its combat search byte (+0x127), combat target (+0x128) and the two combat arrays
/// (+0x12c, +0x130), its theft byte and stamp (+0x134, +0x138) and its crime counts (+0x13c, +0x140).
const PROCESS: u32 = 0x68;
const VALUE_OWNER: u32 = 0xa4;
const CACHED_OWNER: u32 = 0xa8;
const KILLER: u32 = 0xc0;
const SEARCHING_IN_COMBAT: u32 = 0x127;
const COMBAT_TARGET: u32 = 0x128;
const TARGET_ARRAY: u32 = 0x12c;
const MEMBER_ARRAY: u32 = 0x130;
const ATTACK_ON_NEXT_THEFT: u32 = 0x134;
const THIEF_STAMP: u32 = 0x138;
const MINOR_CRIMES: u32 = 0x13c;
const MAJOR_CRIMES: u32 = 0x140;

/// The alarm package's type.
const ALARM_PACKAGE: i32 = 0x15;

/// The reference's extra data list (`005d43c0`), `ExtraDataList::AddToPlayerCrimeList`
/// (`0041ce50`: the list, the crime and the hour), a form's type byte (`00401170`).
const EXTRA_LIST_OF_REFERENCE: u32 = 0x005d_43c0;
const ADD_TO_PLAYER_CRIME_LIST: u32 = 0x0041_ce50;
const FORM_TYPE: u32 = 0x0040_1170;
/// The faction list of a base form at its +0x30 (`005d8a70`).
const FACTION_LIST_OF: u32 = 0x005d_8a70;
/// `Actor::IsInCombatantFaction`, `IntegrateFactionLists`, `AddFactionMinorCrime`,
/// `AddFactionMajorCrime`, `SetFactionsThatCareAboutCrime`, `GetShouldAttackActor`,
/// `GetShouldHelp`, `GetDetectionLevelAgainstActor`, `GetClass`, `GetPackageSetAsPcurrent`,
/// `EndInterruptPackage` and `ClearDispositionModifiers` (Xbox PDB), and `TESClass::IsGuard`.
const GET_DETECTION_LEVEL: u32 = 0x008a_0d10;
const CLASS_IS_GUARD: u32 = 0x005f_6e60;
/// `TESObjectREFR::GetOwner`, `IsAnOwner` and `GetRefPersists` (Xbox PDB), the reference's name (`0055d520`) and its word +0x70's setter
/// (`0057bd60`), `TESTopic::GetTopic` (`cdecl`) and `TESWeightForm::GetFormWeight` (`cdecl`).
const GET_OWNER: u32 = 0x0056_7790;
const IS_AN_OWNER: u32 = 0x0057_85e0;
const GET_REF_PERSISTS: u32 = 0x0056_53d0;
const REFERENCE_NAME: u32 = 0x0055_d520;
const SET_WORD_AT_0X70: u32 = 0x0057_bd60;
const GET_TOPIC: u32 = 0x0061_a2d0;
const GET_FORM_WEIGHT: u32 = 0x0048_ebc0;
/// `PlayerCharacter::RewardKarma` and `GetPlayerAction` (Xbox PDB), the player's byte +0x7c4
/// (`008a08c0`) and word +0x230 (`005224e0`), and its counter bumps for the packages of type 0x23
/// (`00966e50`) and 0x22 (`00966e00`).
const REWARD_KARMA: u32 = 0x0094_fd30;
const GET_PLAYER_ACTION: u32 = 0x0096_4100;
const PLAYER_WORD_AT_0X230: u32 = 0x0052_24e0;
const PLAYER_COUNTER_23: u32 = 0x0096_6e50;
const PLAYER_COUNTER_22: u32 = 0x0096_6e00;
/// `BGSEntryPoint::HandleEntryPoint` (Xbox PDB, `cdecl`).
const HANDLE_ENTRY_POINT: u32 = 0x005e_58f0;
/// The alarm record's byte +0x10 (`00833c20`).
const RECORD_BYTE_AT_0X10: u32 = 0x0083_3c20;
/// A list's clear (`00470470`) and deleting destructor (`004702f0`, one word: 1).
const LIST_CLEAR: u32 = 0x0047_0470;
const LIST_DESTROY: u32 = 0x0047_02f0;
/// The process lists' actor lookups (`ProcessLists::GetActorRefInHigh`, `00970b30`), the crime's
/// witnesses (`00970f60`), the entry of a reference and package type (`00971c30`) and its count
/// (`005ae380`), the crime's registration (`009721f0`), the actor array (`00871a30`) and its
/// count (`00472380`).
const PROCESS_LISTS_GET_ACTOR_REF_IN_HIGH: u32 = 0x0097_0a20;
const PROCESS_LISTS_FIND_ACTOR_REF: u32 = 0x0097_0b30;
const PROCESS_LISTS_WITNESSES: u32 = 0x0097_0f60;
const PROCESS_LISTS_FIND_ENTRY: u32 = 0x0097_1c30;
const ENTRY_COUNT: u32 = 0x005a_e380;
const PROCESS_LISTS_ADD_CRIME: u32 = 0x0097_21f0;
const PROCESS_LISTS_ACTOR_ARRAY: u32 = 0x0087_1a30;
const PROCESS_LISTS_ACTOR_COUNT: u32 = 0x0047_2380;
/// The actor's level toward another (`008a8230`).
const LEVEL_TOWARD_ACTOR: u32 = 0x008a_8230;
/// `Crime::Crime` (Xbox PDB, 0x3c bytes), the crime's witness count (`009ebab0`), its witness
/// added unless present (`009eb9c0`), the test and the append of an alarm package's records
/// (`009ec810`, `009ec830`) and the alarm package's constructor (`009ec670`, 0x88 bytes).
const CRIME_CONSTRUCTOR: u32 = 0x009e_b500;
const CRIME_WITNESS_COUNT: u32 = 0x009e_bab0;
const CRIME_ADD_WITNESS: u32 = 0x009e_b9c0;
const CRIME_HAS_WITNESS: u32 = 0x009e_c810;
const CRIME_APPEND_WITNESS: u32 = 0x009e_c830;
const ALARM_PACKAGE_CONSTRUCTOR: u32 = 0x009e_c670;
/// `FleePackage::AddAvoidedRef` (Xbox PDB) and the log line (`00703c00`, `cdecl`) with `_sprintf`.
const FLEE_PACKAGE_ADD_AVOIDED_REF: u32 = 0x009f_1310;
const LOG_MESSAGE: u32 = 0x0070_3c00;
const SPRINTF: u32 = 0x00ec_623a;
/// The package's flag 0x200000 (`00441b00`), the setters of its flags 2 and 4 (`00826b40`,
/// `00826b90`) and of its word +0x18 (`00984f60`).
const PACKAGE_GET_FLAG_200000: u32 = 0x0044_1b00;
const PACKAGE_SET_FLAG_2: u32 = 0x0082_6b40;
const PACKAGE_SET_FLAG_4: u32 = 0x0082_6b90;
const SET_PACKAGE_WORD_AT_0X18: u32 = 0x0098_4f60;
/// `PackageLocation`'s constructor (0xc bytes), `SetLocReference` and deleting destructor, and
/// the package target's deleting destructor (`007b3fa0`).
const PACKAGE_LOCATION_CONSTRUCTOR: u32 = 0x0067_f030;
const SET_LOC_REFERENCE: u32 = 0x0067_f3c0;
const PACKAGE_LOCATION_DESTRUCTOR: u32 = 0x0067_0b30;
const PACKAGE_TARGET_DESTRUCTOR: u32 = 0x007b_3fa0;
/// The reference's script variables (`005673e0`) and `Script::FindVariable` (Xbox PDB).
const GET_SCRIPT_VARIABLES: u32 = 0x0056_73e0;
const SCRIPT_FIND_VARIABLE: u32 = 0x005a_c6a0;
/// `Calendar::GetMonth` and `GetHour` (Xbox PDB) and the calendar's year (`00867c60`).
const CALENDAR_GET_MONTH: u32 = 0x0086_7d20;
const CALENDAR_GET_HOUR: u32 = 0x0086_7da0;
const CALENDAR_GET_YEAR: u32 = 0x0086_7c60;
/// The major crime count (`005a4c00`), the cached values owner's refresh (`008676d0`).
const MAJOR_CRIME_COUNT: u32 = 0x005a_4c00;
const CACHED_VALUES_OWNER_REFRESH: u32 = 0x0086_76d0;
/// The comparison `008c1680` searches the member array with.
const ARRAY_COMPARE_CALLBACK: u32 = 0x009a_3830;
/// `NiPointer<HitData>`'s reference bump and release, `BSSimpleArray<Actor *, 1024>`'s destructor
/// body (`008c1cb0`) and vtable.
const HIT_DATA_ADD_REFERENCE: u32 = 0x0087_adf0;
const HIT_DATA_RELEASE: u32 = 0x0087_cea0;
const SIMPLE_ARRAY_DESTRUCTOR_BODY: u32 = 0x008c_1cb0;
const SIMPLE_ARRAY_VTABLE: u32 = 0x0108_4fec;
/// The combat controller's flag (`00981420`) and group (`004fb070`), and the group's fills of the
/// target and member arrays (`00986760`, `00986b00`).
const COMBAT_CONTROLLER_GET_FLAG: u32 = 0x0098_1420;
const COMBAT_CONTROLLER_GET_GROUP: u32 = 0x004f_b070;
const COMBAT_GROUP_FILL_TARGET_ARRAY: u32 = 0x0098_6760;
const COMBAT_GROUP_FILL_MEMBER_ARRAY: u32 = 0x0098_6b00;
/// `Actor::FakeWeaponHitSound`'s callees: the first collision object under a node (`cdecl`), the
/// sound request's constructor, the target's object and its kind, and the impact mixer's play.
const FIND_FIRST_COLLISION_OBJECT: u32 = 0x004b_5260;
const HIT_SOUND_REQUEST_CONSTRUCTOR: u32 = 0x0062_40d0;
const TARGET_OBJECT_GET_OBJECT: u32 = 0x004a_e6a0;
const OBJECT_GET_KIND: u32 = 0x0062_05a0;
const IMPACT_MIXER_PLAY_COLLISION_SOUND: u32 = 0x0083_7550;

/// The type descriptors of the casts: a reference to `Actor`, a form or a reference to `NPC_`, a
/// package to `FleePackage` and to the type `008c0050` tests.
const CAST_FROM_REFERENCE: u32 = 0x0118_41cc;
const CAST_TO_ACTOR: u32 = 0x0118_46d4;
const CAST_TO_NPC: u32 = 0x0118_3a1c;
const CAST_FROM_FORM: u32 = 0x0118_3108;
const CAST_FROM_PACKAGE: u32 = 0x0118_46a0;
const CAST_TO_FLEE_PACKAGE: u32 = 0x0118_c6f4;
const CAST_TO_PROCESS_TYPE: u32 = 0x011a_3328;

/// The exe's data: the format of the "no one cared" log line, the name strings `008c1010` hands
/// its list walk, the half float of the hit sound, `0.0` and `-1.0` as doubles and `-1.0` as a
/// float.
const NO_ONE_CARED_FORMAT: u32 = 0x0108_4fb0;
const NAME_STRING_NPC_ID: u32 = 0x0108_4fe0;
const NAME_STRING_REFERENCE_NPC_ID: u32 = 0x0108_4fd0;
const HALF_FLOAT: u32 = 0x0101_6248;
const DOUBLE_ZERO: u32 = 0x0101_2060;
const DOUBLE_MINUS_ONE: u32 = 0x0101_a6b0;
const FLOAT_MINUS_ONE: u32 = 0x0101_2054;

/// The settings the crimes read: the steal report limit, the attack alarm's, the alarm escalation
/// limit, the stolen weight's factor, the steal karma penalty, and the speeds' base and factor.
const SETTING_STEAL_REPORT_LIMIT: u32 = 0x011c_d6fc;
const SETTING_ATTACK_ALARM_LIMIT: u32 = 0x011c_d9f4;
const SETTING_ALARM_ESCALATION_LIMIT: u32 = 0x011c_d808;
const SETTING_STEAL_WEIGHT_FACTOR: u32 = 0x011c_df84;
const SETTING_STEAL_KARMA_PENALTY: u32 = 0x011c_de20;
const SETTING_SPEED_BASE: u32 = 0x011d_0d68;
const SETTING_SPEED_FACTOR: u32 = 0x011c_ff58;

// ---- Shared steps ------------------------------------------------------------------------------

/// A word as the signed integer it holds.
fn signed(word: u32) -> i32 {
    i32::from_le_bytes(word.to_le_bytes())
}

/// A signed integer as its word.
fn unsigned(value: i32) -> u32 {
    u32::from_le_bytes(value.to_le_bytes())
}

/// The actor's process (+0x68, read where the exe reads it in place).
fn process_field(e: &Engine, actor: u32) -> u32 {
    e.mem.u32(actor.wrapping_add(PROCESS))
}

/// The actor's process through `008d8520`.
fn process(e: &mut Engine, actor: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor))
}

/// A record's or crime's reference (`0084e3a0`, its word +0xc).
fn record_reference(e: &mut Engine, record: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, record))
}

/// An object's word +8 (`0044ddc0`).
fn word_8(e: &mut Engine, object: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, object))
}

/// A reference's base form (`007af430`, its word +0x20).
fn base_form(e: &mut Engine, reference: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference))
}

/// A package's target (`00671d10`, its word +0x30).
fn package_target(e: &mut Engine, package: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package))
}

/// An integer setting's value (`0043d4d0`, the address of its value).
fn setting_int(e: &mut Engine, setting: u32) -> i32 {
    let at = typed_call!(
        multibound::FAMILY,
        0x0043_d4d0,
        multibound::getters::setting_value(e, Ptr::new(setting))
    );
    e.mem.i32(at)
}

/// A float setting's value as its bits (`00403e20`, the address of its value).
fn setting_float_bits(e: &mut Engine, setting: u32) -> u32 {
    let at = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, setting)
    );
    e.mem.u32(at)
}

/// `__RTDynamicCast(object, 0, source, target, 0)`.
fn cast(e: &mut Engine, object: u32, source: u32, target: u32) -> u32 {
    typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(e, object, 0, source, target, 0)
    )
}

/// A reference cast to `Actor`.
fn cast_to_actor(e: &mut Engine, reference: u32) -> u32 {
    cast(e, reference, CAST_FROM_REFERENCE, CAST_TO_ACTOR)
}

/// `operator new(size)`.
fn allocate(e: &mut Engine, size: u32) -> u32 {
    typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, size)).addr()
}

/// The actor's in-combat byte (`00493bb0`, +0x104) as a test.
fn in_combat(e: &mut Engine, actor: u32) -> bool {
    typed_call!(
        ai_queries::FAMILY,
        0x0049_3bb0,
        ai_queries::queries::byte_at_104(e, actor)
    ) != 0
}

/// `Actor::IsFleeing(0)`.
fn is_fleeing(e: &mut Engine, actor: u32) -> bool {
    typed_call!(
        ai_queries::FAMILY,
        0x008a_6650,
        ai_queries::queries::is_fleeing(e, actor, 0)
    )
}

/// `MobileObject::GetCurrentPackage`.
fn current_package(e: &mut Engine, actor: u32) -> u32 {
    typed_call!(
        ai_queries::FAMILY,
        0x0093_44a0,
        ai_queries::queries::current_package(e, actor)
    )
}

/// A package's type (`0041ca90`, its byte +0x20 sign-extended).
fn package_type(e: &mut Engine, package: u32) -> i32 {
    typed_call!(
        ai_queries::FAMILY,
        0x0041_ca90,
        ai_queries::queries::package_type(e, package)
    )
}

/// `TESPackage::IsInterruptPackage`.
fn is_interrupt_package(e: &mut Engine, package: u32) -> bool {
    typed_call!(
        forms::FAMILY,
        0x0067_8610,
        forms::package::is_interrupt_package(e, package)
    )
}

/// The calendar's hour as the float the exe pushes.
fn calendar_hour(e: &mut Engine) -> f32 {
    e.call(CALENDAR_GET_HOUR, &args![CALENDAR]).f32()
}

/// The calendar's day as the exe reads it: `AL`, sign-extended.
fn calendar_day(e: &mut Engine) -> i32 {
    let day = typed_call!(
        FAMILY,
        0x0086_7d60,
        middle_low_process::calendar_day(e, Ptr::new(CALENDAR))
    );
    i32::from(i8::from_le_bytes([day.to_le_bytes()[0]]))
}

/// The theft stamp of today: the month shifted by 9, the day, the year shifted by 13.
fn theft_date_stamp(e: &mut Engine) -> u32 {
    let month = e.call(CALENDAR_GET_MONTH, &args![CALENDAR]).u32();
    let day = unsigned(calendar_day(e));
    let year = e.call(CALENDAR_GET_YEAR, &args![CALENDAR]).u32();
    (month << 9) | day | (year << 13)
}

/// Whether the actor's theft stamp is still of today: a stamp above 0 whose day (its low nine bits)
/// is not the calendar's clears the theft byte and is not.
fn theft_stamp_is_today(e: &mut Engine, actor: u32) -> bool {
    let stamp = e.mem.u32(actor.wrapping_add(THIEF_STAMP));
    if signed(stamp) > 0 && signed(stamp & 0x1ff) != calendar_day(e) {
        e.mem.set_u8(actor.wrapping_add(ATTACK_ON_NEXT_THEFT), 0);
        return false;
    }
    true
}

/// The theft byte's step after a crime against the player's victim: with the byte set and the
/// stamp of today, `attacked` attacks the player (slot 0x424) and the crime ends (true); with it
/// clear and `stamp_when` true, the byte is set and the stamp made.
fn theft_step(e: &mut Engine, actor: u32, attacked: u32, stamp_when: bool) -> bool {
    let player = e.mem.u32(PLAYER);
    if e.mem.u8(actor.wrapping_add(ATTACK_ON_NEXT_THEFT)) != 0 {
        if theft_stamp_is_today(e, actor) {
            e.vcall(
                attacked,
                0x424,
                &args![player, 0u32, 1u32, 0u32, 0u32, 0u32, 1u32, 0u32],
            );
            return true;
        }
    } else if stamp_when {
        e.mem.set_u8(actor.wrapping_add(ATTACK_ON_NEXT_THEFT), 1);
        let stamp = theft_date_stamp(e);
        e.mem.set_u32(actor.wrapping_add(THIEF_STAMP), stamp);
    }
    false
}

/// A new `Crime` of `kind` with its five words (`operator new(0x3c)` and `Crime::Crime`), or 0.
fn new_crime(e: &mut Engine, kind: u32, words: [u32; 5]) -> u32 {
    let block = allocate(e, 0x3c);
    if block == 0 {
        return 0;
    }
    e.call(
        CRIME_CONSTRUCTOR,
        &args![block, kind, words[0], words[1], words[2], words[3], words[4]],
    )
    .u32()
}

/// The crime added to `victim`'s player crime list at the calendar's hour (the hour read first).
fn add_to_crime_list(e: &mut Engine, victim: u32, crime: u32) {
    let hour = calendar_hour(e);
    let list = e.call(EXTRA_LIST_OF_REFERENCE, &args![victim]).u32();
    e.call(ADD_TO_PLAYER_CRIME_LIST, &args![list, crime, hour]);
}

/// A witness list emptied and deleted (none for a null list).
fn destroy_list(e: &mut Engine, list: u32) {
    if list != 0 {
        e.call(LIST_CLEAR, &args![list]);
        e.call(LIST_DESTROY, &args![list, 1u32]);
    }
}

/// The witness says the topic: slot 0x2a4 of its process.
fn witness_says(e: &mut Engine, witness: u32, topic: u32) {
    let witness_process = process(e, witness);
    e.vcall(
        witness_process,
        0x2a4,
        &args![witness, topic, 0u32, 0u32, 1u32, 0u32],
    );
}

/// The witness reacts against `target` (its slot 0x424).
fn witness_reacts(e: &mut Engine, witness: u32, target: u32) {
    e.vcall(
        witness,
        0x424,
        &args![target, 0u32, 0u32, 0u32, 0u32, 0u32, 1u32, 0u32],
    );
}

/// A witness's line begun: the victim's base form in the thread's word +0x26c, the crime's
/// reference given to the witness (`0057bd60`) and the topic `(2, topic_id)`.
fn begin_witness_line(e: &mut Engine, victim: u32, crime: u32, witness: u32, topic_id: u32) -> u32 {
    let form = base_form(e, victim);
    typed_call!(FAMILY, 0x008b_ff30, set_thread_word_26c(e, form));
    let speaker = record_reference(e, crime);
    e.call(SET_WORD_AT_0X70, &args![witness, speaker]);
    e.call(GET_TOPIC, &args![2u32, topic_id]).u32()
}

/// Whether the witness would attack the crime's reference: a reference, and
/// `Actor::GetShouldAttackActor` with a zeroed local for its out word.
fn should_attack(e: &mut Engine, witness: u32, crime: u32) -> bool {
    if record_reference(e, crime) == 0 {
        return false;
    }
    let target = record_reference(e, crime);
    e.with_stack(4, |e, out| {
        e.mem.set_u32(out.addr(), 0);
        typed_call!(
            FAMILY,
            0x008b_06d0,
            actor_reactions::should_attack_actor(
                e,
                Ptr::new(witness),
                Ptr::new(target),
                false,
                word_as(out),
                false
            )
        )
    })
}

/// Whether the witness would help `victim` and is not in combat.
fn would_help(e: &mut Engine, witness: u32, victim: u32) -> bool {
    typed_call!(
        FAMILY,
        0x008b_0970,
        actor_reactions::should_help(e, Ptr::new(witness), Ptr::new(victim))
    ) && !in_combat(e, witness)
}

/// The next living, unoccupied witness of a list walk: `None` at the end (no node, or a node with
/// no actor); `Some(None)` for one that is dead or whose slot 0x22c answers.
fn witness_at(e: &mut Engine, node: u32) -> Option<Option<u32>> {
    if node == 0 {
        return None;
    }
    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    if e.mem.u32(slot) == 0 {
        return None;
    }
    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    let witness = e.mem.u32(slot);
    let busy = e.vcall(witness, 0x22c, &args![0u32]).bool() || e.vcall(witness, 0x320, &[]).bool();
    Some((!busy).then_some(witness))
}

/// A list node's next node (`00726070`).
fn next_node(e: &mut Engine, node: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node))
}

/// A new `PackageLocation` (`operator new(0xc)` and its constructor), or 0.
fn new_location(e: &mut Engine) -> u32 {
    let block = allocate(e, 0xc);
    if block == 0 {
        return 0;
    }
    e.call(PACKAGE_LOCATION_CONSTRUCTOR, &args![block]).u32()
}

/// A new `PackageTarget` (`operator new(0x10)` and its constructor), or 0.
fn new_target(e: &mut Engine) -> u32 {
    let block = allocate(e, 0x10);
    if block == 0 {
        return 0;
    }
    typed_call!(
        forms::FAMILY,
        0x0067_ff70,
        forms::package_target::construct(e, block)
    )
}

/// The record's reference, or `reference` without a record.
fn place_of(e: &mut Engine, record: u32, reference: u32) -> u32 {
    if record == 0 {
        reference
    } else {
        record_reference(e, record)
    }
}

/// The package's location set to a new `PackageLocation` of [`place_of`] the record, which is then
/// deleted.
fn locate_package(e: &mut Engine, package: u32, record: u32, reference: u32) {
    let location = new_location(e);
    let place = place_of(e, record, reference);
    e.call(SET_LOC_REFERENCE, &args![location, place]);
    typed_call!(
        forms::FAMILY,
        0x0067_1d30,
        forms::package::set_location(e, package, location)
    );
    if location != 0 {
        e.call(PACKAGE_LOCATION_DESTRUCTOR, &args![location, 1u32]);
    }
}

/// The package's target set from a new `PackageTarget`, which is then deleted.
fn target_package(e: &mut Engine, package: u32) {
    let target = new_target(e);
    typed_call!(
        forms::FAMILY,
        0x0067_2fc0,
        forms::package::set_target(e, package, target)
    );
    if target != 0 {
        e.call(PACKAGE_TARGET_DESTRUCTOR, &args![target, 1u32]);
    }
}

/// The package's target aimed at `reference` (`PackageTarget::SetTargReference`).
fn aim_package(e: &mut Engine, package: u32, reference: u32) {
    let target = package_target(e, package);
    typed_call!(
        forms::FAMILY,
        0x0068_0110,
        forms::package_target::set_targ_reference(e, target, reference)
    );
}

/// The package's target's type set to 0.
fn clear_target_type(e: &mut Engine, package: u32) {
    let target = package_target(e, package);
    typed_call!(
        forms::FAMILY,
        0x0068_00b0,
        forms::package_target::set_targ_type(e, target, 0)
    );
}

/// The package's type set.
fn set_pack_type(e: &mut Engine, package: u32, kind: i32) {
    typed_call!(
        forms::FAMILY,
        0x0067_0fc0,
        forms::package::set_pack_type(e, package, kind)
    );
}

/// The package's flag 0x200000 set to `value`.
fn set_flag_200000(e: &mut Engine, package: u32, value: u8) {
    typed_call!(
        forms::FAMILY,
        0x0067_a640,
        forms::package_flags::set_pack_flag_200000(e, package, value)
    );
}

/// The new package handed to the actor: its process's slot 0x28 and 0x710, then the actor's slot
/// 0x2f4.
fn hand_package(e: &mut Engine, actor: u32, package: u32) {
    let own = process(e, actor);
    e.vcall(own, 0x28, &[]);
    let own = process(e, actor);
    e.vcall(own, 0x710, &args![actor]);
    e.vcall(actor, 0x2f4, &args![package, 0u32, 1u32]);
}

// ---- The cached value --------------------------------------------------------------------------

// Typed from 008bec80
/// The actor's cached value: with a process that has cached values (`00884920`), the process's
/// value for the cached values owner (+0xa8, none for a null actor); otherwise that owner's slot
/// 0x18.
pub fn cached_value(e: &mut Engine, this: Ptr) -> f32 {
    let actor = this.addr();
    let own = process_field(e, actor);
    if own != 0 && typed_call!(FAMILY, 0x0088_4920, movement::word_2c_set(e, Ptr::new(own))) {
        let owner = if actor == 0 {
            0
        } else {
            actor.wrapping_add(CACHED_OWNER)
        };
        return typed_call!(
            FAMILY,
            0x008b_ecf0,
            process_cached_value(e, Ptr::new(own), Ptr::new(owner))
        );
    }
    e.vcall(actor.wrapping_add(CACHED_OWNER), 0x18, &[]).f32()
}

// Typed from 008becf0
/// The process's cached value (`thiscall`, `RET 4`): 0 without cached values (+0x2c); `owner`'s
/// slot 0x18 when their flag 0x80000000 is clear (`00884e90`); else their float +0x18 (`FLD`).
pub fn process_cached_value(e: &mut Engine, this: Ptr, owner: Ptr) -> f32 {
    let cached = e.mem.u32(this.addr().wrapping_add(0x2c));
    if cached == 0 {
        return 0.0;
    }
    if typed_call!(
        FAMILY,
        0x0088_4e90,
        movement::flags_clear(e, Ptr::new(cached), 0x8000_0000)
    ) {
        e.vcall(owner.addr(), 0x18, &[]).f32()
    } else {
        x87_quiet(e.mem.f32(cached.wrapping_add(0x18)))
    }
}

// ---- The alarm package and the packages the crimes start -----------------------------------------

// Typed from 008bed50
/// The alarm package (type 0x15) about `record` (`reference` when it has none): nothing when the
/// process already runs one. An actor that reacts (slot 0x304) first tells the reference's process
/// (slot 0x348 with the process lists' count of its alarms), stops at the alarm escalation limit,
/// lets a player with its byte +0x7c4 attack it, or raises the reference's alarm (slot 0x5c4).
/// Then, unless busy (in combat, slot 0x22c, fleeing, or a package with flag 0x400000 about another
/// record), a guard marks the record and makes a persisting, living target avoid it, and the
/// package is built and handed over, or the record joins the alarm package the actor runs. A busy
/// actor given `flag` only hands the record to its process (slot 0x344).
pub fn start_alarm(
    e: &mut Engine,
    this: Ptr,
    record: Ptr,
    process_argument: u32,
    flag: bool,
    reference: Ptr,
) {
    let actor = this.addr();
    let record = record.addr();
    let mut reference = reference.addr();
    let own = process_field(e, actor);
    if own != 0 && e.vcall(own, 0x22c, &[]).u32() != 0 {
        let running = e.vcall(own, 0x22c, &[]).u32();
        if package_type(e, running) == ALARM_PACKAGE {
            return;
        }
    }
    if e.vcall(actor, 0x304, &[]).bool() {
        if record != 0 && reference == 0 {
            reference = record_reference(e, record);
        }
        let entry = e
            .call(
                PROCESS_LISTS_FIND_ENTRY,
                &args![PROCESS_LISTS, reference, 0x15u32, 0u32],
            )
            .u32();
        let reference_process = process(e, reference);
        let count = if entry == 0 {
            0
        } else {
            e.call(ENTRY_COUNT, &args![entry]).u32()
        };
        e.vcall(reference_process, 0x348, &args![count]);
        if reference != 0 {
            let reference_process = process(e, reference);
            let level = e.vcall(reference_process, 0x5c0, &[]).i32();
            if level >= setting_int(e, SETTING_ALARM_ESCALATION_LIMIT) {
                return;
            }
            let player = e.mem.u32(PLAYER);
            if reference == player
                && (typed_call!(
                    FAMILY,
                    0x008a_08c0,
                    actor_p3::fn_008a08c0(e, Ptr::new(player))
                ) != 0)
            {
                let own = process_field(e, actor);
                e.vcall(
                    own,
                    0x33c,
                    &args![
                        actor, reference, 1u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32,
                        1u32, 0u32
                    ],
                );
                return;
            }
            let reference_process = process(e, reference);
            e.vcall(reference_process, 0x5c4, &args![1u32]);
        }
    }
    if e.vcall(actor, 0x214, &[]).u32() == 9 {
        e.vcall(actor, 0x418, &[]);
    }
    let mut package = typed_call!(
        FAMILY,
        0x0088_1510,
        actor_core_packages::package_set_as_current(e, Ptr::new(actor))
    );
    if package != 0 && is_interrupt_package(e, package) {
        let list = e.call(EXTRA_LIST_OF_REFERENCE, &args![actor]).u32();
        package = typed_call!(
            extra_data::FAMILY,
            0x0041_cb10,
            extra_data::packages::package(e, list)
        );
    }
    let mut busy =
        in_combat(e, actor) || e.vcall(actor, 0x22c, &args![0u32]).bool() || is_fleeing(e, actor);
    if !busy
        && package != 0
        && typed_call!(
            forms::FAMILY,
            0x0067_a3f0,
            forms::package_flags::pack_flag_400000(e, package)
        )
        && record != 0
    {
        let record_word = word_8(e, record);
        let own = process_field(e, actor);
        busy = record_word != e.vcall(own, 0x128, &[]).u32();
    }
    if busy && flag {
        if !e.vcall(actor, 0x22c, &args![0u32]).bool()
            && !e.call(RECORD_BYTE_AT_0X10, &args![record]).bool()
        {
            let target = record_reference(e, record);
            let own = process_field(e, actor);
            e.vcall(own, 0x344, &args![actor, target, record]);
        }
        return;
    }
    let own = process_field(e, actor);
    e.vcall(own, 0x214, &[]);
    let mut existing = 0;
    if current_package(e, actor) != 0 {
        let running = current_package(e, actor);
        if package_type(e, running) == ALARM_PACKAGE {
            existing = current_package(e, actor);
        } else {
            let running = current_package(e, actor);
            if is_interrupt_package(e, running) {
                typed_call!(
                    FAMILY,
                    0x0088_1680,
                    actor_core_packages::end_interrupt_package(e, Ptr::new(actor), false)
                );
            }
        }
    }
    if record != 0 {
        let class = typed_call!(
            FAMILY,
            0x0088_4350,
            actor_core_packages::class(e, Ptr::new(actor))
        );
        if e.call(CLASS_IS_GUARD, &args![class]).bool() {
            typed_call!(FAMILY, 0x008b_f4e0, set_byte_2c(e, Ptr::new(record), 1));
            guard_alarm_target(e, actor, record);
        }
    }
    if existing == 0 {
        build_alarm_package(e, actor, record, reference, process_argument);
    } else if record != 0 {
        let own = process_field(e, actor);
        let handled = e.vcall(own, 0x128, &[]).u32();
        if handled == record_reference(e, record)
            && !e.call(CRIME_HAS_WITNESS, &args![existing, record]).bool()
        {
            e.call(CRIME_APPEND_WITNESS, &args![existing, record]);
        }
    }
}

/// A guard's step in [`start_alarm`]: the record's reference, when it reacts (slot 0x218), is not
/// the player, not in combat and persists, is told to flee the guard (slot 0x410) unless it already
/// flees, and a flee package it runs avoids the guard.
fn guard_alarm_target(e: &mut Engine, guard: u32, record: u32) {
    let target = record_reference(e, record);
    if !e.vcall(target, 0x218, &[]).bool() || record_reference(e, record) == e.mem.u32(PLAYER) {
        return;
    }
    let target = record_reference(e, record);
    if in_combat(e, target) {
        return;
    }
    let target = record_reference(e, record);
    if !e.call(GET_REF_PERSISTS, &args![target]).bool() {
        return;
    }
    let target = record_reference(e, record);
    if !is_fleeing(e, target) {
        let minus_one = f32::from_bits(x87_quiet_bits(e.mem.u32(FLOAT_MINUS_ONE)));
        e.vcall(
            target,
            0x410,
            &args![guard, 0u32, 1u32, 1u32, 0u32, 0u32, minus_one, minus_one],
        );
    }
    let running = current_package(e, target);
    let flee = cast(e, running, CAST_FROM_PACKAGE, CAST_TO_FLEE_PACKAGE);
    if flee != 0 {
        e.call(FLEE_PACKAGE_ADD_AVOIDED_REF, &args![flee, guard]);
    }
}

/// [`start_alarm`]'s new package: the alarm package of the record, its flags 0x800000 and 0x200000
/// from the process's package, flags 2 and 4, located at and aimed at the record's reference (or
/// `reference`), procedure word 0xb, handed to the actor; the actor joins the record's witnesses
/// and its process gets `process_argument` (slot 0x284).
fn build_alarm_package(
    e: &mut Engine,
    actor: u32,
    record: u32,
    reference: u32,
    process_argument: u32,
) {
    let own = process(e, actor);
    let process_package = e.vcall(own, 0x22c, &[]).u32();
    let block = allocate(e, 0x88);
    let alarm = if block == 0 {
        0
    } else {
        e.call(ALARM_PACKAGE_CONSTRUCTOR, &args![block, record])
            .u32()
    };
    set_pack_type(e, alarm, ALARM_PACKAGE);
    if process_package != 0 {
        let bit = typed_call!(
            forms::FAMILY,
            0x0067_a460,
            forms::package_flags::pack_flag_800000(e, process_package)
        );
        typed_call!(
            forms::FAMILY,
            0x0067_1a20,
            forms::package::set_pack_flag_800000(e, alarm, u8::from(bit))
        );
        let bit = e
            .call(PACKAGE_GET_FLAG_200000, &args![process_package])
            .u8();
        set_flag_200000(e, alarm, bit);
    }
    e.call(PACKAGE_SET_FLAG_2, &args![alarm, 1u32]);
    e.call(PACKAGE_SET_FLAG_4, &args![alarm, 1u32]);
    locate_package(e, alarm, record, reference);
    target_package(e, alarm);
    e.call(SET_PACKAGE_WORD_AT_0X18, &args![alarm, 0xbu32]);
    clear_target_type(e, alarm);
    let aimed = place_of(e, record, reference);
    aim_package(e, alarm, aimed);
    hand_package(e, actor, alarm);
    if record != 0 {
        e.call(CRIME_ADD_WITNESS, &args![record, actor]);
    }
    let own = process_field(e, actor);
    e.vcall(own, 0x284, &args![process_argument]);
}

// Typed from 008bf4e0
/// The alarm record's byte +0x2c set (`thiscall`, `RET 4`).
pub fn set_byte_2c(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr().wrapping_add(0x2c), value);
}

/// The package `008bf500` and `008bf7b0` start, unless the actor is in combat: its process's slot
/// 0x214 and 0x644, an interrupt package it runs ended (slot 0x288), a new package of
/// `package_kind` (flags 2 and 4) located at, aimed at and with its target's word +8 cleared for
/// `target`, procedure word `procedure`, flag 0x200000 copied from the process's package when
/// `copy_flag`, handed to the actor; then the player's `counter`.
fn start_target_package(
    e: &mut Engine,
    actor: u32,
    target: u32,
    package_kind: i32,
    procedure: u32,
    copy_flag: bool,
    counter: u32,
) {
    if in_combat(e, actor) {
        return;
    }
    let own = process_field(e, actor);
    e.vcall(own, 0x214, &[]);
    let own = process(e, actor);
    e.vcall(own, 0x644, &args![1u32]);
    let own = process(e, actor);
    let process_package = e.vcall(own, 0x22c, &[]).u32();
    if current_package(e, actor) != 0 {
        let running = current_package(e, actor);
        if is_interrupt_package(e, running) {
            e.vcall(actor, 0x288, &[]);
        }
    }
    let package = typed_call!(
        forms::FAMILY,
        0x0067_0b90,
        forms::package::create_package(e, package_kind)
    );
    set_pack_type(e, package, package_kind);
    e.call(PACKAGE_SET_FLAG_2, &args![package, 1u32]);
    e.call(PACKAGE_SET_FLAG_4, &args![package, 1u32]);
    locate_package(e, package, 0, target);
    target_package(e, package);
    e.call(SET_PACKAGE_WORD_AT_0X18, &args![package, procedure]);
    clear_target_type(e, package);
    aim_package(e, package, target);
    let package_target = package_target(e, package);
    typed_call!(
        cell_refs::FAMILY,
        0x0040_3550,
        cell_refs::extra_list::set_next(e, package_target, 0)
    );
    if copy_flag && process_package != 0 {
        let bit = e
            .call(PACKAGE_GET_FLAG_200000, &args![process_package])
            .u8();
        set_flag_200000(e, package, bit);
    }
    hand_package(e, actor, package);
    let player = e.mem.u32(PLAYER);
    e.call(counter, &args![player]);
}

// Typed from 008bf500
/// The package of type 0x23 (procedure word 0x2b) at `target` ([`start_target_package`], with the
/// flag 0x200000 copied; `thiscall`, `RET 4`), then the player's counter `00966e50`.
pub fn start_package_23(e: &mut Engine, this: Ptr, target: Ptr) {
    start_target_package(
        e,
        this.addr(),
        target.addr(),
        0x23,
        0x2b,
        true,
        PLAYER_COUNTER_23,
    );
}

// Typed from 008bf7b0
/// The package of type 0x22 (procedure word 0x2a) at `target` ([`start_target_package`], no flag
/// copied; `thiscall`, `RET 8`, the second word never read), then the player's counter `00966e00`.
pub fn start_package_22(e: &mut Engine, this: Ptr, target: Ptr, _unread: u32) {
    start_target_package(
        e,
        this.addr(),
        target.addr(),
        0x22,
        0x2a,
        false,
        PLAYER_COUNTER_22,
    );
}

// ---- The crimes --------------------------------------------------------------------------------

// Typed from 008bfa40
/// `Actor::StealAlarm` (Xbox PDB; `thiscall`, `RET 0x14`): the player took `count` of `item` from
/// `taken_from` (`extra_value` stands for the count without an item). Only for the player: its
/// theft counter grows; the stolen weight (above 0) times its factor goes to the process (slot
/// 0x4a4). The witness is the reference itself when it is an actor that reacts (slot 0x218), else
/// the owner's actor (an `NPC_` owner, through the process lists: karma lost unless its faction
/// flag 2; a faction: karma lost unless its alignment is 2 or 4). A living witness that detects the
/// player gets a crime of kind 0 on its crime list, its minor crimes and faction's minor crime;
/// then it attacks (theft byte set and stamped today), or, under the report limit, starts the
/// package of type 0x22, or says the topic 9.
pub fn steal_alarm(
    e: &mut Engine,
    this: Ptr,
    taken_from: Ptr,
    item: u32,
    count: u32,
    extra_value: u32,
    owner_argument: u32,
) {
    let actor = this.addr();
    let player = e.mem.u32(PLAYER);
    if actor != player {
        return;
    }
    let thefts = typed_call!(
        FAMILY,
        0x008b_ffa0,
        actor_steps::word_228(e, Ptr::new(player))
    );
    let under_report_limit = signed(thefts) < setting_int(e, SETTING_STEAL_REPORT_LIMIT);
    typed_call!(
        FAMILY,
        0x008b_ff70,
        add_to_counter(e, Ptr::new(player), 0, signed(count))
    );
    let taken_from = taken_from.addr();
    let stolen_from_actor = if e.vcall(taken_from, 0x100, &[]).bool() {
        taken_from
    } else {
        0
    };
    let mut owner = owner_argument;
    if owner == 0 && stolen_from_actor != 0 {
        owner = e.call(GET_OWNER, &args![stolen_from_actor]).u32();
    }
    let weight_mode = typed_call!(
        game_update::FAMILY,
        0x004d_1360,
        game_update::readers::weight_mode_one(e, player)
    );
    let weight = e
        .call(GET_FORM_WEIGHT, &args![item, u8::from(weight_mode)])
        .f32();
    let zero = f64::from_bits(e.mem.u64(DOUBLE_ZERO));
    if x87_load32(weight.to_bits()) > zero {
        let factor = setting_float_bits(e, SETTING_STEAL_WEIGHT_FACTOR);
        let weighed = f32::from_bits(x87_mul_store32(weight.to_bits(), factor));
        let own = process(e, actor);
        e.vcall(own, 0x4a4, &args![weighed]);
    }
    let mut karma_penalty = false;
    let witness = if stolen_from_actor != 0 && e.vcall(stolen_from_actor, 0x218, &[]).bool() {
        stolen_from_actor
    } else if e.call(FORM_TYPE, &args![owner]).u32() == 8 {
        if !typed_call!(
            forms::FAMILY,
            0x0047_d7c0,
            forms::actor_base_data::faction_flag_2(e, owner)
        ) {
            karma_penalty = true;
        }
        e.call(
            PROCESS_LISTS_FIND_ACTOR_REF,
            &args![PROCESS_LISTS, owner, 1u32, 0u32],
        )
        .u32()
    } else if owner != 0 {
        let karma = e
            .vcall(owner.wrapping_add(0x100), 0xc, &args![0x17u32])
            .f32();
        let alignment = typed_call!(
            forms::FAMILY,
            0x0047_e040,
            forms::actor_base_data::alignment_for_karma(e, karma)
        );
        if alignment != 2 && alignment != 4 {
            karma_penalty = true;
        }
        e.call(
            PROCESS_LISTS_GET_ACTOR_REF_IN_HIGH,
            &args![PROCESS_LISTS, owner, 1u32],
        )
        .u32()
    } else {
        0
    };
    if karma_penalty {
        let penalty = setting_float_bits(e, SETTING_STEAL_KARMA_PENALTY);
        let amount = middle_low_process::truncate(e, x87_load32(penalty));
        e.call(REWARD_KARMA, &args![player, amount]);
    }
    if witness == 0 || e.vcall(witness, 0x320, &[]).bool() {
        return;
    }
    let detection = e.with_stack(4, |e, out| {
        e.call(
            GET_DETECTION_LEVEL,
            &args![witness, 0u32, actor, out, 0u32, 0u32, 0u32, 0u32],
        )
        .i32()
    });
    if detection <= 0 {
        return;
    }
    let amount = if item == 0 { extra_value } else { count };
    let crime = new_crime(e, 0, [taken_from, actor, item, amount, owner_argument]);
    add_to_crime_list(e, witness, crime);
    typed_call!(FAMILY, 0x008b_ff50, add_minor_crime(e, Ptr::new(witness)));
    typed_call!(
        FAMILY,
        0x008b_7c00,
        actor_factions::add_faction_minor_crime(e, word_as(witness), 1u32, 1u8)
    );
    e.call(PROCESS_LISTS_ADD_CRIME, &args![PROCESS_LISTS, crime]);
    e.call(CRIME_ADD_WITNESS, &args![crime, witness]);
    let stamp_when = e.mem.u8(actor.wrapping_add(ATTACK_ON_NEXT_THEFT)) != 0
        || e.call(GET_PLAYER_ACTION, &args![player, 5u32]).u32() == 0;
    if theft_step(e, actor, witness, stamp_when) {
        return;
    }
    if under_report_limit {
        typed_call!(
            FAMILY,
            0x008b_f7b0,
            start_package_22(e, Ptr::new(witness), this, owner_argument)
        );
        return;
    }
    typed_call!(FAMILY, 0x008b_ff30, set_thread_word_26c(e, owner));
    let speaker = record_reference(e, crime);
    e.call(SET_WORD_AT_0X70, &args![actor, speaker]);
    let topic = e.call(GET_TOPIC, &args![2u32, 9u32]).u32();
    witness_says(e, witness, topic);
    typed_call!(FAMILY, 0x008b_ff30, set_thread_word_26c(e, 0));
}

// Typed from 008bff30
/// The running thread's word +0x26c set (`cdecl`).
pub fn set_thread_word_26c(e: &mut Engine, value: u32) {
    let block = e.tls();
    e.mem.set_u32(block.wrapping_add(0x26c), value);
}

// Typed from 008bff50
/// One more minor crime (`iMinorCrimes`, +0x13c).
pub fn add_minor_crime(e: &mut Engine, this: Ptr) {
    let at = this.addr().wrapping_add(MINOR_CRIMES);
    let count = e.mem.u32(at);
    e.mem.set_u32(at, count.wrapping_add(1));
}

// Typed from 008bff70
/// The player's counter `index` (+0x744, a word each) moved by `delta` (`thiscall`, `RET 8`).
pub fn add_to_counter(e: &mut Engine, this: Ptr, index: u32, delta: i32) {
    let at = this
        .addr()
        .wrapping_add(0x744)
        .wrapping_add(index.wrapping_mul(4));
    let value = e.mem.u32(at);
    e.mem.set_u32(at, value.wrapping_add(unsigned(delta)));
}

// Typed from 008bffc0
/// `Actor::IsAngryWithPlayer` (Xbox PDB): a player crime list that holds a crime, and no process,
/// or no package in it (slot 0x22c), or one of neither type 0x22 nor 0x23 (each test its own
/// `0041ca90`).
pub fn is_angry_with_player(e: &mut Engine, this: Ptr) -> bool {
    let actor = this.addr();
    let list = e.call(EXTRA_LIST_OF_REFERENCE, &args![actor]).u32();
    let crimes = typed_call!(
        extra_data::FAMILY,
        0x0041_cf00,
        extra_data::packages::player_crime_list(e, list)
    );
    if crimes == 0 || typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, crimes)) {
        return false;
    }
    if process(e, actor) == 0 {
        return true;
    }
    let own = process(e, actor);
    let package = e.vcall(own, 0x22c, &[]).u32();
    if package == 0 {
        return true;
    }
    package_type(e, package) != 0x22 && package_type(e, package) != 0x23
}

// Typed from 008c0050
/// Whether the package of the process's slot 0x27c casts to the type `011a3328`, or, while the
/// actor runs a run-once package (`00881570`), is of type 1.
pub fn process_package_test(e: &mut Engine, this: Ptr) -> bool {
    let actor = this.addr();
    let own = process(e, actor);
    let package = e.vcall(own, 0x27c, &[]).u32();
    if cast(e, package, CAST_FROM_PACKAGE, CAST_TO_PROCESS_TYPE) != 0 {
        return true;
    }
    if typed_call!(
        ai_queries::FAMILY,
        0x0088_1570,
        ai_queries::queries::is_running_run_once(e, actor)
    ) == 0
    {
        return false;
    }
    let own = process(e, actor);
    let package = e.vcall(own, 0x27c, &[]).u32();
    package_type(e, package) == 1
}

// Typed from 008c00e0
/// The crime of kind 1 by the player (`this`) against `victim` (`thiscall`, `RET 0xc`; `first` and
/// `second` go into the crime). Only for the player; it reads its word +0x230 and the attack alarm
/// limit and uses neither. A victim actor that is dead (slot 0x320) or answers slot 0x448 only
/// flags its process (slot 0x114). Otherwise: the crime, the owner test of a victim that is not the
/// crime's word +8 (`TESObjectREFR::IsAnOwner`), the victim's entry for the crime's reference set to
/// 3 (slot 0x504, or slot 0x508 without one), the victim flagged, its crime list, the player as
/// witness, the crime registered, the victim's minor crimes; then the player attacks (theft byte
/// set and stamped today), or the theft byte is set and stamped, and the victim starts the package
/// of type 0x23 at the player.
pub fn alarm_crime_1(e: &mut Engine, this: Ptr, victim: Ptr, first: u32, second: u32) {
    let actor = this.addr();
    let victim = victim.addr();
    let player = e.mem.u32(PLAYER);
    if actor != player {
        return;
    }
    e.call(PLAYER_WORD_AT_0X230, &args![player]);
    setting_int(e, SETTING_ATTACK_ALARM_LIMIT);
    let victim_actor = cast_to_actor(e, victim);
    if e.vcall(victim_actor, 0x320, &[]).bool() || e.vcall(victim_actor, 0x448, &[]).bool() {
        let victim_process = process(e, victim_actor);
        e.vcall(victim_process, 0x114, &args![1u32]);
        return;
    }
    let crime = new_crime(e, 1, [victim, actor, first, second, 0]);
    if crime == 0 || victim != word_8(e, crime) {
        let owner = word_8(e, crime);
        e.call(IS_AN_OWNER, &args![owner, victim, 1u32]);
    }
    let victim_process = process(e, victim);
    let reference = record_reference(e, crime);
    let entry = e
        .vcall(victim_process, 0x504, &args![reference, 0u32])
        .u32();
    if entry == 0 {
        let victim_process = process(e, victim);
        e.vcall(victim_process, 0x508, &args![victim, 3u32]);
    } else {
        e.mem.set_u32(entry.wrapping_add(4), 3);
    }
    let form = base_form(e, victim);
    cast(e, form, CAST_FROM_FORM, CAST_TO_NPC);
    let victim_process = process(e, victim_actor);
    e.vcall(victim_process, 0x114, &args![1u32]);
    add_to_crime_list(e, victim, crime);
    e.call(CRIME_ADD_WITNESS, &args![crime, actor]);
    e.call(PROCESS_LISTS_ADD_CRIME, &args![PROCESS_LISTS, crime]);
    typed_call!(FAMILY, 0x008b_ff50, add_minor_crime(e, Ptr::new(victim)));
    typed_call!(
        FAMILY,
        0x008b_7c00,
        actor_factions::add_faction_minor_crime(e, Ptr::new(victim), 1u32, 1u8)
    );
    if theft_step(e, actor, actor, true) {
        return;
    }
    typed_call!(
        FAMILY,
        0x008b_f500,
        start_package_23(e, Ptr::new(victim), this)
    );
}

/// The crime's start the two crime broadcasts share: unless `attacker` is the player or an actor
/// whose process forces its next update, both are in a combatant faction, the attacker's actor
/// answers slot 0x304, or (`value_test`) the attacker is an actor other than the player with
/// actor value 0x2a at 100 or more and the flag test `004997b0`: the attacker's actor, or `None`.
fn crime_attacker(e: &mut Engine, victim: u32, attacker: u32, forced_counts: bool) -> Option<u32> {
    let player = e.mem.u32(PLAYER);
    let attacker_actor = cast_to_actor(e, attacker);
    if forced_counts {
        let forced = attacker_actor != 0
            && typed_call!(
                FAMILY,
                0x0056_6950,
                movement::force_next_update(e, Ptr::new(attacker_actor))
            ) != 0;
        if attacker != player && !forced {
            return None;
        }
    }
    if typed_call!(
        FAMILY,
        0x008a_c6f0,
        actor_save_buffer::is_in_combatant_faction(e, Ptr::new(victim))
    ) && attacker_actor != 0
        && typed_call!(
            FAMILY,
            0x008a_c6f0,
            actor_save_buffer::is_in_combatant_faction(e, Ptr::new(attacker_actor))
        )
    {
        return None;
    }
    if e.vcall(attacker_actor, 0x304, &[]).bool() {
        return None;
    }
    if forced_counts
        && attacker_actor != 0
        && attacker_actor != player
        && e.vcall(attacker_actor.wrapping_add(VALUE_OWNER), 8, &args![0x2au32])
            .i32()
            >= 100
        && typed_call!(
            game_update::FAMILY,
            0x0049_97b0,
            game_update::readers::is_walking(e, attacker_actor)
        )
    {
        return None;
    }
    Some(attacker_actor)
}

// Typed from 008c0460
/// `Actor::AttackAlarm` (Xbox PDB; `thiscall`, `RET 0xc`, the third word never read): the player
/// (`attacker`) attacked the living `this`. Unless both are of a combatant faction or the player's
/// actor answers slot 0x304: a crime of kind 3, the player's counter 3, the witnesses, the victim's
/// crime list and witness, the crime registered. Each living, unoccupied witness that is angry (the
/// victim itself when `minor`, else one whose factions care) says the topic 0xd and joins the
/// witnesses; another says the topic 0xf, or attacks the crime's reference (slot 0x33c, the victim
/// flag when it is the crime's word +8) when it should. With no witness left the "no one cared"
/// line is logged; else a major (with the player's major crime count) or minor faction crime.
pub fn attack_alarm(e: &mut Engine, this: Ptr, attacker: Ptr, minor: bool, _unread: u32) {
    let actor = this.addr();
    let attacker = attacker.addr();
    let player = e.mem.u32(PLAYER);
    if attacker != player || e.vcall(actor, 0x320, &[]).bool() {
        return;
    }
    if crime_attacker(e, actor, attacker, false).is_none() {
        return;
    }
    let crime = new_crime(e, 3, [actor, attacker, 0, 0, 0]);
    typed_call!(
        FAMILY,
        0x008b_ff70,
        add_to_counter(e, Ptr::new(player), 3, 1)
    );
    let witnesses = e
        .call(PROCESS_LISTS_WITNESSES, &args![PROCESS_LISTS, crime])
        .u32();
    add_to_crime_list(e, actor, crime);
    e.call(CRIME_ADD_WITNESS, &args![crime, actor]);
    e.call(PROCESS_LISTS_ADD_CRIME, &args![PROCESS_LISTS, crime]);
    let mut node = witnesses;
    if witnesses != 0 {
        while let Some(witness) = witness_at(e, node) {
            if let Some(witness) = witness {
                let angry = if minor {
                    witness == actor
                } else {
                    typed_call!(
                        FAMILY,
                        0x008b_8360,
                        actor_factions::set_factions_that_care_about_crime(
                            e,
                            word_as(witness),
                            Ptr::new(actor),
                            word_as(crime)
                        )
                    ) != 0
                };
                if angry {
                    let topic = begin_witness_line(e, actor, crime, witness, 0xd);
                    witness_says(e, witness, topic);
                    e.call(CRIME_ADD_WITNESS, &args![crime, witness]);
                } else {
                    let topic = begin_witness_line(e, actor, crime, witness, 0xf);
                    let is_victim = actor == word_8(e, crime);
                    if should_attack(e, witness, crime) {
                        let witness_process = process(e, witness);
                        let target = record_reference(e, crime);
                        e.vcall(
                            witness_process,
                            0x33c,
                            &args![
                                witness,
                                target,
                                u32::from(is_victim),
                                0u32,
                                0u32,
                                0u32,
                                0u32,
                                0u32,
                                0u32,
                                0u32,
                                0u32,
                                1u32,
                                0u32
                            ],
                        );
                    } else {
                        witness_says(e, witness, topic);
                    }
                }
                typed_call!(FAMILY, 0x008b_ff30, set_thread_word_26c(e, 0));
            }
            node = next_node(e, node);
        }
        destroy_list(e, witnesses);
        if e.call(CRIME_WITNESS_COUNT, &args![crime]).i32() == 0 {
            let attacker_name = e.call(REFERENCE_NAME, &args![attacker]).u32();
            let victim_name = e.call(REFERENCE_NAME, &args![actor]).u32();
            e.with_stack(0x134, |e, buffer| {
                e.call(
                    SPRINTF,
                    &args![buffer, NO_ONE_CARED_FORMAT, victim_name, attacker_name],
                );
                e.call(LOG_MESSAGE, &args![buffer]);
            });
        } else if minor {
            typed_call!(
                FAMILY,
                0x008b_7c00,
                actor_factions::add_faction_minor_crime(e, Ptr::new(actor), 1u32, 0u8)
            );
        } else {
            typed_call!(FAMILY, 0x008c_09b0, add_major_crime(e, Ptr::new(player)));
            typed_call!(
                FAMILY,
                0x008b_7d20,
                actor_factions::add_faction_major_crime(e, Ptr::new(actor), 1u32, 0u8)
            );
        }
    }
    destroy_list(e, node);
}

// Typed from 008c09b0
/// One more major crime: the count (`005a4c00`, the low 30 bits of `iMajorCrimes`) plus one, the
/// two flag bits kept.
pub fn add_major_crime(e: &mut Engine, this: Ptr) {
    let count = e.call(MAJOR_CRIME_COUNT, &args![this]).u32();
    let at = this.addr().wrapping_add(MAJOR_CRIMES);
    let flags = e.mem.u32(at) & 0xc000_0000;
    e.mem.set_u32(at, count.wrapping_add(1) | flags);
}

// Typed from 008c09e0
/// The crime of kind 4 by `other` against `this` (`thiscall`, `RET 4`): only the player or an
/// actor whose process forces its next update, not both of a combatant faction, not an attacker
/// answering slot 0x304, nor one other than the player with actor value 0x2a at 100 or more and
/// the flag test `004997b0`. The crime, the player's counter 4, the victim's crime list, the crime
/// registered, the victim as witness and its factions told; each living, unoccupied witness adds
/// the victim as witness again, then, when its factions care, says the topic 0xe, joins the
/// witnesses and helps (slot 0x424) when it would; else says the topic 0x10, or reacts when it
/// should attack or would help. With witnesses, the player's major crime count and a major faction
/// crime.
pub fn alarm_crime_4(e: &mut Engine, this: Ptr, other: Ptr) {
    let actor = this.addr();
    let other = other.addr();
    if other == 0 {
        return;
    }
    if crime_attacker(e, actor, other, true).is_none() {
        return;
    }
    let player = e.mem.u32(PLAYER);
    let crime = new_crime(e, 4, [actor, other, 0, 0, 0]);
    typed_call!(
        FAMILY,
        0x008b_ff70,
        add_to_counter(e, Ptr::new(player), 4, 1)
    );
    add_to_crime_list(e, actor, crime);
    e.call(PROCESS_LISTS_ADD_CRIME, &args![PROCESS_LISTS, crime]);
    e.call(CRIME_ADD_WITNESS, &args![crime, actor]);
    typed_call!(
        FAMILY,
        0x008b_8360,
        actor_factions::set_factions_that_care_about_crime(
            e,
            Ptr::new(actor),
            Ptr::new(actor),
            word_as(crime)
        )
    );
    let witnesses = e
        .call(PROCESS_LISTS_WITNESSES, &args![PROCESS_LISTS, crime])
        .u32();
    let mut node = witnesses;
    if witnesses != 0 {
        while let Some(witness) = witness_at(e, node) {
            if let Some(witness) = witness {
                e.call(CRIME_ADD_WITNESS, &args![crime, actor]);
                if typed_call!(
                    FAMILY,
                    0x008b_8360,
                    actor_factions::set_factions_that_care_about_crime(
                        e,
                        word_as(witness),
                        Ptr::new(actor),
                        word_as(crime)
                    )
                ) != 0
                {
                    let topic = begin_witness_line(e, actor, crime, witness, 0xe);
                    witness_says(e, witness, topic);
                    e.call(CRIME_ADD_WITNESS, &args![crime, witness]);
                    if would_help(e, witness, actor) {
                        let target = record_reference(e, crime);
                        witness_reacts(e, witness, target);
                    }
                } else {
                    let topic = begin_witness_line(e, actor, crime, witness, 0x10);
                    if should_attack(e, witness, crime) || would_help(e, witness, actor) {
                        let target = record_reference(e, crime);
                        witness_reacts(e, witness, target);
                    } else {
                        witness_says(e, witness, topic);
                    }
                }
                typed_call!(FAMILY, 0x008b_ff30, set_thread_word_26c(e, 0));
            }
            node = next_node(e, node);
        }
        destroy_list(e, witnesses);
        if e.call(CRIME_WITNESS_COUNT, &args![crime]).i32() > 0 {
            typed_call!(FAMILY, 0x008c_09b0, add_major_crime(e, Ptr::new(player)));
            typed_call!(
                FAMILY,
                0x008b_7d20,
                actor_factions::add_faction_major_crime(e, Ptr::new(actor), 1u32, 1u8)
            );
        }
    }
    destroy_list(e, node);
}

// Typed from 008c0ec0
/// Under the alarm lock (`thiscall`, `RET 0xc`, the third word never read), each actor of the
/// process lists' array asks its level toward the player and [`is_actor_of_faction`] (both
/// answers dropped); a living one with a level above 0 of the faction or form (`reference`,
/// `form`) attacks the player (slot 0x33c of its process), and the first such one is charged a
/// minor faction crime; then the player's minor crimes once. Answers -1.
pub fn faction_attacks_player(
    e: &mut Engine,
    _this: u32,
    reference: Ptr,
    form: Ptr,
    _unread: u32,
) -> u32 {
    typed_call!(
        dispatch::FAMILY,
        0x0040_fbf0,
        dispatch::refs::lock(e, Ptr::new(BROADCAST_LOCK), 0)
    );
    let mut charged = false;
    let actors = e
        .call(PROCESS_LISTS_ACTOR_ARRAY, &args![PROCESS_LISTS])
        .u32();
    let count = e
        .call(PROCESS_LISTS_ACTOR_COUNT, &args![PROCESS_LISTS])
        .i32();
    let mut index = 0i32;
    while index < count {
        let actor = e
            .mem
            .u32(actors.wrapping_add(unsigned(index).wrapping_mul(4)));
        let player = e.mem.u32(PLAYER);
        e.call(LEVEL_TOWARD_ACTOR, &args![actor, player]);
        typed_call!(
            FAMILY,
            0x008c_1010,
            is_actor_of_faction(e, reference, form, Ptr::new(actor))
        );
        if !e.vcall(actor, 0x320, &[]).bool() {
            let player = e.mem.u32(PLAYER);
            if e.call(LEVEL_TOWARD_ACTOR, &args![actor, player]).i32() > 0
                && typed_call!(
                    FAMILY,
                    0x008c_1010,
                    is_actor_of_faction(e, reference, form, Ptr::new(actor))
                )
            {
                let actor_process = process(e, actor);
                let player = e.mem.u32(PLAYER);
                e.vcall(
                    actor_process,
                    0x33c,
                    &args![
                        actor, player, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 1u32,
                        0u32
                    ],
                );
                if !charged {
                    typed_call!(
                        FAMILY,
                        0x008b_7c00,
                        actor_factions::add_faction_minor_crime(e, Ptr::new(actor), 1u32, 1u8)
                    );
                    charged = true;
                }
            }
        }
        index += 1;
    }
    if charged {
        let player = e.mem.u32(PLAYER);
        typed_call!(FAMILY, 0x008b_ff50, add_minor_crime(e, Ptr::new(player)));
    }
    typed_call!(
        dispatch::FAMILY,
        0x0040_fba0,
        dispatch::refs::unlock(e, Ptr::new(BROADCAST_LOCK))
    );
    0xffff_ffff
}

// Typed from 008c1010
/// `IsActorOfFaction` (Xbox PDB, `cdecl`): whether `actor` is of `form` (an `NPC_`: a faction of
/// its list, [`list_holds_faction`]; a faction: `Actor::IsInFaction`), or else of a faction of
/// `reference` (an actor: its integrated faction lists, at most 0x80; an `NPC_`-typed reference
/// cast to `NPC_`: its list).
pub fn is_actor_of_faction(e: &mut Engine, reference: Ptr, form: Ptr, actor: Ptr) -> bool {
    let form = form.addr();
    let reference = reference.addr();
    if form != 0 {
        if e.call(FORM_TYPE, &args![form]).u32() == 0x2a {
            let list = e
                .call(FACTION_LIST_OF, &args![form.wrapping_add(0x30)])
                .u32();
            if list != 0
                && typed_call!(
                    FAMILY,
                    0x008c_1210,
                    list_holds_faction(e, Ptr::new(list), actor, NAME_STRING_NPC_ID)
                )
            {
                return true;
            }
        } else if e.call(FORM_TYPE, &args![form]).u32() == 8
            && typed_call!(FAMILY, 0x008b_8e90, movement::is_in_faction(e, actor, form))
        {
            return true;
        }
    }
    if reference == 0 {
        return false;
    }
    let as_actor = cast_to_actor(e, reference);
    if as_actor != 0 {
        let base = typed_call!(
            extra_data::FAMILY,
            0x0041_81e0,
            extra_data::access::save_form(e, as_actor)
        );
        let faction_list = e
            .call(FACTION_LIST_OF, &args![base.wrapping_add(0x30)])
            .u32();
        let list = e.call(EXTRA_LIST_OF_REFERENCE, &args![as_actor]).u32();
        let changes = typed_call!(
            extra_data::FAMILY,
            0x0042_e800,
            extra_data::more_setters::faction_changes(e, list)
        );
        let changes_word = if changes == 0 {
            0
        } else {
            e.mem.u32(changes.wrapping_add(0xc))
        };
        return e.with_stack(0x200, |e, buffer| {
            let count = typed_call!(
                FAMILY,
                0x008b_8ca0,
                actor_factions::integrate_faction_lists(
                    e,
                    Ptr::new(as_actor),
                    word_as(buffer),
                    0x80u32,
                    faction_list,
                    word_as(changes_word)
                )
            );
            (0..count).any(|i| {
                let faction = e.mem.u32(buffer.addr().wrapping_add(i.wrapping_mul(4)));
                typed_call!(
                    FAMILY,
                    0x008b_8e90,
                    movement::is_in_faction(e, actor, faction)
                )
            })
        });
    }
    if e.call(FORM_TYPE, &args![reference]).u32() != 0x2a {
        return false;
    }
    let npc = cast(e, reference, CAST_FROM_REFERENCE, CAST_TO_NPC);
    if npc == 0 {
        return false;
    }
    let list = e
        .call(FACTION_LIST_OF, &args![npc.wrapping_add(0x30)])
        .u32();
    list != 0
        && typed_call!(
            FAMILY,
            0x008c_1210,
            list_holds_faction(e, Ptr::new(list), actor, NAME_STRING_REFERENCE_NPC_ID)
        )
}

// Typed from 008c1210
/// `cdecl`, three words (the third a name string, never read): whether a node of the list from
/// `node` holds an entry whose faction (the word the entry points at) `actor` is in. A node with no
/// entry ends the walk with `006815c0`'s answer in `EAX`, so the answer (`AL`) is the low byte of
/// that node's address; past the last node, false. The callers never pass a null list.
pub fn list_holds_faction(e: &mut Engine, node: Ptr, actor: Ptr, _name: u32) -> bool {
    let mut node = node.addr();
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(slot) == 0 {
            return slot.to_le_bytes()[0] != 0;
        }
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let entry = e.mem.u32(slot);
        if entry != 0 {
            let faction = e.mem.u32(entry);
            if typed_call!(
                FAMILY,
                0x008b_8e90,
                movement::is_in_faction(e, actor, faction)
            ) {
                return true;
            }
        }
        node = next_node(e, node);
    }
    false
}

// ---- The process-dependent state and the combat links -------------------------------------------

// Typed from 008c1270
/// The actor's process-dependent state refreshed: the cached values owner (`008676d0`) with a
/// process, slot 0x20c, and for a process of level 0 the 0x4d actor values read (slot 0xc of the
/// actor value owner, the answers dropped) and the process's slot 0x408 for 3 to 15.
pub fn refresh_process_values(e: &mut Engine, this: Ptr) {
    let actor = this.addr();
    if process_field(e, actor) != 0 {
        e.call(
            CACHED_VALUES_OWNER_REFRESH,
            &args![actor.wrapping_add(CACHED_OWNER)],
        );
    }
    e.vcall(actor, 0x20c, &[]);
    if typed_call!(
        FAMILY,
        0x0093_1850,
        mobile_object::current_process_type(e, this)
    ) != 0
    {
        return;
    }
    for value in 0..0x4du32 {
        e.vcall(actor.wrapping_add(VALUE_OWNER), 0xc, &args![value]);
    }
    for value in 3..0x10u32 {
        let own = process(e, actor);
        e.vcall(own, 0x408, &args![value]);
    }
}

/// The two combat arrays deleted (slot 0 with the delete flag) and forgotten.
fn drop_combat_arrays(e: &mut Engine, actor: u32) {
    for field in [TARGET_ARRAY, MEMBER_ARRAY] {
        let array = e.mem.u32(actor.wrapping_add(field));
        if array != 0 {
            e.vcall(array, 0, &args![1u32]);
        }
        e.mem.set_u32(actor.wrapping_add(field), 0);
    }
}

// Typed from 008c1320
/// The actor's killer, disposition modifiers, combat target and combat arrays forgotten.
pub fn clear_combat_state(e: &mut Engine, this: Ptr) {
    let actor = this.addr();
    e.mem.set_u32(actor.wrapping_add(KILLER), 0);
    typed_call!(
        FAMILY,
        0x0087_fd20,
        actor_core_values::clear_disposition_modifiers(e, Ptr::new(actor))
    );
    e.mem.set_u32(actor.wrapping_add(COMBAT_TARGET), 0);
    drop_combat_arrays(e, actor);
}

// Typed from 008c13d0
/// `Actor::IsTryingToEnterFurniture` (Xbox PDB): slot 0x214 none of 0, 4 and 9 (asked each time),
/// and the process's slot 0x4d4 an object whose byte +0xe is at most 0x14.
pub fn is_trying_to_enter_furniture(e: &mut Engine, this: Ptr) -> bool {
    let actor = this.addr();
    for not in [0, 4, 9] {
        if e.vcall(actor, 0x214, &[]).u32() == not {
            return false;
        }
    }
    let own = process(e, actor);
    if e.vcall(own, 0x4d4, &[]).u32() == 0 {
        return false;
    }
    let own = process(e, actor);
    let object = e.vcall(own, 0x4d4, &[]).u32();
    e.mem.u8(object.wrapping_add(0xe)) <= 0x14
}

/// A new `BSSimpleArray<Actor *, 1024>` (`operator new(0x10)` and [`construct_actor_array`]), or
/// 0.
fn new_actor_array(e: &mut Engine) -> u32 {
    let block = allocate(e, 0x10);
    if block == 0 {
        return 0;
    }
    typed_call!(
        FAMILY,
        0x008c_1c00,
        construct_actor_array(e, Ptr::new(block))
    )
    .addr()
}

// Typed from 008c1470
/// The actor's combat links: in combat, with a combat controller (slot 0x428), its word +0xc0
/// (`004030b0`) as the combat target and its flag as the search byte, and with its group the two
/// arrays (made when missing) filled from the group; out of combat, all of it cleared.
pub fn update_combat_links(e: &mut Engine, this: Ptr) {
    let actor = this.addr();
    if !in_combat(e, actor) {
        e.mem.set_u8(actor.wrapping_add(SEARCHING_IN_COMBAT), 0);
        e.mem.set_u32(actor.wrapping_add(COMBAT_TARGET), 0);
        drop_combat_arrays(e, actor);
        return;
    }
    let controller = e.vcall(actor, 0x428, &[]).u32();
    if controller == 0 {
        return;
    }
    let target = typed_call!(
        magic::FAMILY,
        0x0040_30b0,
        magic::alchemy_item::addiction_item(e, Ptr::new(controller))
    );
    e.mem.set_u32(actor.wrapping_add(COMBAT_TARGET), target);
    let searching = e
        .call(COMBAT_CONTROLLER_GET_FLAG, &args![controller])
        .bool();
    e.mem
        .set_u8(actor.wrapping_add(SEARCHING_IN_COMBAT), u8::from(searching));
    if e.call(COMBAT_CONTROLLER_GET_GROUP, &args![controller])
        .u32()
        == 0
    {
        return;
    }
    for (field, fill) in [
        (TARGET_ARRAY, COMBAT_GROUP_FILL_TARGET_ARRAY),
        (MEMBER_ARRAY, COMBAT_GROUP_FILL_MEMBER_ARRAY),
    ] {
        if e.mem.u32(actor.wrapping_add(field)) == 0 {
            let array = new_actor_array(e);
            e.mem.set_u32(actor.wrapping_add(field), array);
        }
        let array = e.mem.u32(actor.wrapping_add(field));
        let group = e
            .call(COMBAT_CONTROLLER_GET_GROUP, &args![controller])
            .u32();
        e.call(fill, &args![group, array]);
    }
}

// Typed from 008c1680
/// Whether `value` is in the combat member array (`thiscall`, `RET 4`): its search (`00719b20`)
/// with the comparison `009a3830`, the key passed by address.
pub fn is_combat_member(e: &mut Engine, this: Ptr, value: u32) -> bool {
    let array = e.mem.u32(this.addr().wrapping_add(MEMBER_ARRAY));
    if array == 0 {
        return false;
    }
    let index = e.with_stack(4, |e, key| {
        e.mem.set_u32(key.addr(), value);
        typed_call!(
            dispatch::FAMILY,
            0x0071_9b20,
            dispatch::refs::array_find(e, Ptr::new(array), key.addr(), 0, ARRAY_COMPARE_CALLBACK)
        )
    });
    index != -1
}

// ---- The script variables ------------------------------------------------------------------------

/// The reference's script variables and the variable `variable` of its base form's script, when
/// the reference, the script, the variables and the variable are there.
fn script_variable_of(e: &mut Engine, reference: u32, variable: u32) -> Option<(u32, u32)> {
    if reference == 0 {
        return None;
    }
    let form = base_form(e, reference);
    let script = typed_call!(
        cell_refs::FAMILY,
        0x0048_26d0,
        cell_refs::script::form_script(e, form)
    );
    let variables = e.call(GET_SCRIPT_VARIABLES, &args![reference]).u32();
    if script == 0 || variables == 0 {
        return None;
    }
    let found = e.with_stack(4, |e, out| {
        e.mem.set_u32(out.addr(), 0);
        e.call(SCRIPT_FIND_VARIABLE, &args![script, variable, out]);
        e.mem.u32(out.addr())
    });
    (found != 0).then_some((variables, found))
}

// Typed from 008c16c0
/// The reference's script variable `variable` set to `value` (`thiscall`, `RET 0xc`; the double
/// pushed through `FLD`/`FSTP`); false without the reference, its script, its variables or the
/// variable.
pub fn set_script_variable(e: &mut Engine, this: Ptr, variable: u32, value: f64) -> bool {
    let Some((variables, found)) = script_variable_of(e, this.addr(), variable) else {
        return false;
    };
    let value = x87_load64(value.to_bits());
    typed_call!(
        scripts::FAMILY,
        0x005a_9290,
        scripts::run::set_variable(e, Ptr::new(variables), found, value)
    );
    true
}

// Typed from 008c1740
/// The reference's script variable `variable` (`thiscall`, `RET 4`), or the exe's `-1.0` without
/// the reference, its script, its variables or the variable.
pub fn script_variable(e: &mut Engine, this: Ptr, variable: u32) -> f64 {
    match script_variable_of(e, this.addr(), variable) {
        Some((variables, found)) => typed_call!(
            scripts::FAMILY,
            0x005a_9140,
            scripts::value::get_variable(e, Ptr::new(variables), found, Ptr::NULL)
        ),
        None => x87_load64(e.mem.u64(DOUBLE_MINUS_ONE)),
    }
}

// ---- The reload and equip speeds ----------------------------------------------------------------

/// The speed both `008c17c0` and `008c1940` set: 1 plus (Agility, the actor value 0xa, minus the
/// base setting) times the factor setting, each step stored as a float, through the perk entry
/// point `entry_point` (with the process's slot 0x148's word +8 as the perk argument), set on the
/// player's two animation objects or the one of the actor's slot 0x1e4 by `setter` (each value
/// pushed through `FLD`/`FSTP`). JIP LN's Agility cap answers the Agility at `agility_site` when its
/// fixes are on.
fn apply_speed(e: &mut Engine, agility_site: u32, this: Ptr, entry_point: u32, setter: u32) {
    let actor = this.addr();
    let jip = if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        e.site(agility_site, &[actor.wrapping_add(VALUE_OWNER)])
    } else {
        None
    };
    let agility = match jip {
        Some(bits) => bits,
        None => e
            .vcall(actor.wrapping_add(VALUE_OWNER), 0xc, &args![10u32])
            .f32()
            .to_bits(),
    };
    let base = setting_float_bits(e, SETTING_SPEED_BASE);
    let difference = x87_store32(x87_sub(x87_load32(agility), x87_m32(base)));
    let factor = setting_float_bits(e, SETTING_SPEED_FACTOR);
    let speed = x87_store32(x87_add(
        x87_mul(x87_load32(difference), x87_m32(factor)),
        x87_m32(1.0f32.to_bits()),
    ));
    let mut perk_argument = 0;
    if process(e, actor) != 0 {
        let own = process(e, actor);
        if e.vcall(own, 0x148, &[]).u32() != 0 {
            let own = process(e, actor);
            let entry = e.vcall(own, 0x148, &[]).u32();
            perk_argument = word_8(e, entry);
        }
    }
    let speed = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), speed);
        e.call(
            HANDLE_ENTRY_POINT,
            &args![entry_point, actor, perk_argument, slot],
        );
        e.mem.u32(slot.addr())
    });
    let speed = f32::from_bits(x87_quiet_bits(speed));
    let player = e.mem.u32(PLAYER);
    if actor == player {
        for first_person in [1u8, 0] {
            let animation = typed_call!(
                game_update::FAMILY,
                0x0095_0a60,
                game_update::player_steps::animation(e, player, first_person)
            );
            if animation != 0 {
                let animation = typed_call!(
                    game_update::FAMILY,
                    0x0095_0a60,
                    game_update::player_steps::animation(e, player, first_person)
                );
                set_speed(e, setter, animation, speed);
            }
        }
    } else if e.vcall(actor, 0x1e4, &[]).u32() != 0 {
        let animation = e.vcall(actor, 0x1e4, &[]).u32();
        set_speed(e, setter, animation, speed);
    }
}

/// [`apply_speed`]'s setter: [`set_float_118`] or [`set_float_11c`].
fn set_speed(e: &mut Engine, setter: u32, animation: u32, speed: f32) {
    if setter == 0x008c_1920 {
        typed_call!(
            FAMILY,
            0x008c_1920,
            set_float_118(e, Ptr::new(animation), speed)
        );
    } else {
        typed_call!(
            FAMILY,
            0x008c_1aa0,
            set_float_11c(e, Ptr::new(animation), speed)
        );
    }
}

// Typed from 008c17c0
/// The reload speed ([`apply_speed`] with the perk entry point 0x25 and JIP LN's seam at
/// `008c17d9`), on each animation object's float +0x118.
pub fn update_reload_speed(e: &mut Engine, this: Ptr) {
    apply_speed(e, 0x008c_17d9, this, 0x25, 0x008c_1920);
}

// Typed from 008c1920
/// The animation object's float +0x118 set (`thiscall`, `RET 4`; `FLD`/`FSTP`).
pub fn set_float_118(e: &mut Engine, this: Ptr, value: f32) {
    e.mem
        .set_f32(this.addr().wrapping_add(0x118), x87_quiet(value));
}

// Typed from 008c1940
/// The equip speed ([`apply_speed`] with the perk entry point 0x26 and JIP LN's seam at
/// `008c1959`), on each animation object's float +0x11c.
pub fn update_equip_speed(e: &mut Engine, this: Ptr) {
    apply_speed(e, 0x008c_1959, this, 0x26, 0x008c_1aa0);
}

// Typed from 008c1aa0
/// The animation object's float +0x11c set (`thiscall`, `RET 4`; `FLD`/`FSTP`).
pub fn set_float_11c(e: &mut Engine, this: Ptr, value: f32) {
    e.mem
        .set_f32(this.addr().wrapping_add(0x11c), x87_quiet(value));
}

// ---- The bits of iMajorCrimes and the small members ---------------------------------------------

/// `iMajorCrimes` (+0x140) with `bit` set or cleared.
fn set_major_crimes_bit(e: &mut Engine, actor: u32, bit: u32, set: bool) {
    let at = actor.wrapping_add(MAJOR_CRIMES);
    let word = e.mem.u32(at);
    e.mem
        .set_u32(at, if set { word | bit } else { word & !bit });
}

// Typed from 008c1ac0
/// `iMajorCrimes`'s bit 31 set or cleared (`thiscall`, `RET 4`).
pub fn set_major_crimes_bit_31(e: &mut Engine, this: Ptr, set: bool) {
    set_major_crimes_bit(e, this.addr(), 0x8000_0000, set);
}

// Typed from 008c1b30
/// Whether `iMajorCrimes`'s bit 31 is set.
pub fn major_crimes_bit_31(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr().wrapping_add(MAJOR_CRIMES)) & 0x8000_0000 != 0
}

// Typed from 008c1b50
/// `iMajorCrimes`'s bit 30 set or cleared (`thiscall`, `RET 4`).
pub fn set_always_show_subtitles(e: &mut Engine, this: Ptr, set: bool) {
    set_major_crimes_bit(e, this.addr(), 0x4000_0000, set);
}

// Typed from 008c1bc0
/// `Actor::AlwaysShowSubtitles` (Xbox PDB): whether `iMajorCrimes`'s bit 30 is set.
pub fn always_show_subtitles(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr().wrapping_add(MAJOR_CRIMES)) & 0x4000_0000 != 0
}

// Typed from 008c1be0
/// The word at `this` masked with `mask` (`thiscall`, `RET 4`).
pub fn masked_word(e: &mut Engine, this: Ptr, mask: u32) -> u32 {
    e.mem.u32(this.addr()) & mask
}

// Typed from 008c1c00
/// `BSSimpleArray<Actor *, 1024>`'s constructor: its vtable, then the array's initialiser
/// (`006b3eb0`) with no capacity and no size; answers `this`.
pub fn construct_actor_array(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), SIMPLE_ARRAY_VTABLE);
    typed_call!(
        pathing::FAMILY,
        0x006b_3eb0,
        pathing::search::init_vertices(e, Ptr::new(this.addr()), 0, 0)
    );
    this
}

// Typed from 008c1c30
/// `NiPointer<HitData>`'s constructor from a pointer (`thiscall`, `RET 4`): stored, and its
/// reference count bumped when not null (`0087adf0`); answers `this`.
pub fn construct_hit_data_pointer(e: &mut Engine, this: Ptr, pointer: u32) -> Ptr {
    e.mem.set_u32(this.addr(), pointer);
    if pointer != 0 {
        e.call(HIT_DATA_ADD_REFERENCE, &args![pointer]);
    }
    this
}

// Typed from 008c1c60
/// `NiPointer<HitData>::~NiPointer<HitData>` (Xbox PDB): the held object released (`0087cea0`)
/// when not null.
pub fn release_hit_data_pointer(e: &mut Engine, this: Ptr) {
    let held = e.mem.u32(this.addr());
    if held != 0 {
        e.call(HIT_DATA_RELEASE, &args![held]);
    }
}

// Typed from 008c1c80
/// `BSSimpleArray<Actor *, 1024>`'s deleting destructor (`thiscall`, `RET 4`): its body
/// (`008c1cb0`), and the block freed when bit 0 of `flags` is set; answers `this`.
pub fn delete_actor_array(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(SIMPLE_ARRAY_DESTRUCTOR_BODY, &args![this]);
    if flags & 1 != 0 {
        typed_call!(
            draw_f::FAMILY,
            0x0040_1030,
            draw_f::memory::operator_delete(e, Ptr::new(this.addr()))
        );
    }
    this
}

// Typed from 008cfad0
/// `Actor::FakeWeaponHitSound` (Xbox PDB; `thiscall`, `RET 0x18`): with a 3D node (slot 0x1d0) and
/// a word +0x88 pointing at a 1, the first collision object under the node and its target; with a
/// target, a sound request on the stack (0x24 bytes: the position, the strength and the half float
/// through `FLD`/`FSTP`, the target's object kind, `flag`, the actor plus `offset`, the target and
/// `offset`) played by the impact mixer.
#[allow(clippy::too_many_arguments)]
pub fn fake_weapon_hit_sound(
    e: &mut Engine,
    this: Ptr,
    strength: f32,
    x: u32,
    y: u32,
    z: u32,
    offset: u32,
    flag: u8,
) {
    let actor = this.addr();
    let node = e.vcall(actor, 0x1d0, &[]).u32();
    if node == 0 {
        return;
    }
    let record = e.mem.u32(actor.wrapping_add(0x88));
    if record == 0 || e.mem.u32(record) != 1 {
        return;
    }
    let collision = e.call(FIND_FIRST_COLLISION_OBJECT, &args![node]).u32();
    let target = if collision == 0 {
        0
    } else {
        typed_call!(
            distant_terrain::FAMILY,
            0x006f_a820,
            distant_terrain::runs::held_at_10(e, Ptr::new(collision))
        )
    };
    if target == 0 {
        return;
    }
    e.with_stack(0x24, |e, request| {
        let at = request.addr();
        e.call(HIT_SOUND_REQUEST_CONSTRUCTOR, &args![at]);
        let half = x87_quiet_bits(e.mem.u32(HALF_FLOAT));
        e.mem.set_u32(at.wrapping_add(0x10), half);
        e.mem.set_u32(at.wrapping_add(0x1c), target);
        e.mem.set_u32(at.wrapping_add(0x20), offset);
        let object = e.call(TARGET_OBJECT_GET_OBJECT, &args![target]).u32();
        let kind = e.call(OBJECT_GET_KIND, &args![object]).u8();
        e.mem.set_u8(at.wrapping_add(0x14), kind);
        e.mem.set_u8(at.wrapping_add(0x15), flag);
        e.mem.set_u32(at, x);
        e.mem.set_u32(at.wrapping_add(4), y);
        e.mem.set_u32(at.wrapping_add(8), z);
        e.mem.set_f32(at.wrapping_add(0xc), x87_quiet(strength));
        e.mem
            .set_u32(at.wrapping_add(0x18), actor.wrapping_add(offset));
        e.call(IMPACT_MIXER_PLAY_COLLISION_SOUND, &args![at]);
    });
}

// Typed from 008e2680
/// The word +0x3f0 set (`thiscall`, `RET 4`; the map's `Actor::DoesFly` is a folded name, the
/// callers pass a process).
pub fn set_word_3f0(e: &mut Engine, this: Ptr, value: u32) {
    e.mem.set_u32(this.addr().wrapping_add(0x3f0), value);
}
