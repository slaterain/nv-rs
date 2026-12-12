//! Differential tests of `Actor`'s crimes, alarms and small members (`engine_typed::ai::actor_p7`)
//! against their translations, each at its exe address.
//!
//! The world: four actors (the one under test, the player, another and a witness), each with a
//! vtable of its own whose slots are stand-ins answering a word the test sets (in EAX, and as a
//! float in ST0), a process with the same, and its actor value and cached values owners; a record
//! shaped like an alarm record or crime, a package, a faction, an `NPC_` form, the exe's constants
//! and the player and calendar globals. Every callee outside the leaves is a stand-in: most answer
//! a word the test sets; the readers read the field the exe's body reads; the constructors answer
//! their block (a crime's keeps its victim at +8 and criminal at +0xc); the cast answers the object
//! for the targets the test lists; the faction, script variable, entry point and `sprintf` stand-ins
//! write what the exe's would.
//!
//! Only the leaves are named: the AI family's other members, this part's own functions and the
//! other families' typed callees go by address, so the stand-ins can stay over the callees that the
//! claim's other batches make native, and this part's functions reached from another run as their
//! translations. The tests where floats are computed (the stolen weight's product and the speeds)
//! run under both control words, with the inputs where one rounding per step and one rounding at
//! the end disagree; the rest run under the main thread's.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_core::typed::{MAIN_THREAD, OTHER_THREADS};
use engine_typed::ai::actor_p7;

const VT_FN: u32 = 0x00ff_4000;
/// A vtable's slot answers sit this far past it.
const ANSWERS: u32 = 0x800;
/// The stand-ins' answers, one word each in [`TABLE`]'s order.
const CONTROL: u32 = 0x0300_0000;
/// Whether `operator new` fails, the variable `Script::FindVariable` finds, the value the entry
/// point writes, the faction actors are in, and the count and factions the faction lists give.
const FAIL_NEW: u32 = CONTROL + 0x2000;
const FOUND: u32 = CONTROL + 0x2004;
const ENTRY_VALUE: u32 = CONTROL + 0x2008;
const MEMBER_FACTION: u32 = CONTROL + 0x200c;
const FACTIONS_OUT: u32 = CONTROL + 0x2010;
/// The casts that succeed: a count, then object and target pairs.
const CASTS: u32 = CONTROL + 0x3000;
/// The settings' values, a word each by the setting's low 12 bits.
const SETTINGS: u32 = CONTROL + 0x4000;

const PLAYER: u32 = 0x011d_ea3c;
const FLOAT_MINUS_ONE: u32 = 0x0101_2054;
const DOUBLE_MINUS_ONE: u32 = 0x0101_a6b0;
const HALF_FLOAT: u32 = 0x0101_6248;
const NAME_STRING: u32 = 0x0108_4fe0;

const TO_ACTOR: u32 = 0x0118_46d4;
const TO_NPC: u32 = 0x0118_3a1c;
const TO_FLEE_PACKAGE: u32 = 0x0118_c6f4;
const TO_PROCESS_TYPE: u32 = 0x011a_3328;

const STEAL_REPORT_LIMIT: u32 = 0x011c_d6fc;
const ALARM_ESCALATION_LIMIT: u32 = 0x011c_d808;
const STEAL_WEIGHT_FACTOR: u32 = 0x011c_df84;
const STEAL_KARMA_PENALTY: u32 = 0x011c_de20;
const SPEED_BASE: u32 = 0x011d_0d68;
const SPEED_FACTOR: u32 = 0x011c_ff58;

/// The stand-ins answering a word of [`CONTROL`].
const PLAYER_CRIME_LIST: u32 = 0x0041_cf00;
const PACKAGE_EXTRA: u32 = 0x0041_cb10;
const FACTION_CHANGES: u32 = 0x0042_e800;
const FACTION_LIST_OF: u32 = 0x005d_8a70;
const IS_FLEEING: u32 = 0x008a_6650;
const IS_IN_COMBATANT_FACTION: u32 = 0x008a_c6f0;
const ACTOR_GET_CLASS: u32 = 0x0088_4350;
const CLASS_IS_GUARD: u32 = 0x005f_6e60;
const SET_AS_CURRENT: u32 = 0x0088_1510;
const RUN_ONCE: u32 = 0x0088_1570;
const PROCESS_TYPE: u32 = 0x0093_1850;
const CURRENT_PACKAGE: u32 = 0x0093_44a0;
const IS_WALKING: u32 = 0x0049_97b0;
const FORCE_NEXT_UPDATE: u32 = 0x0056_6950;
const GET_OWNER: u32 = 0x0056_7790;
const REF_PERSISTS: u32 = 0x0056_53d0;
const GET_TOPIC: u32 = 0x0061_a2d0;
const FORM_WEIGHT: u32 = 0x0048_ebc0;
const FACTION_FLAG_2: u32 = 0x0047_d7c0;
const ALIGNMENT: u32 = 0x0047_e040;
const PLAYER_ACTION: u32 = 0x0096_4100;
const PLAYER_BYTE_7C4: u32 = 0x008a_08c0;
const PLAYER_ANIMATION: u32 = 0x0095_0a60;
const RECORD_BYTE_10: u32 = 0x0083_3c20;
const ACTOR_REF_IN_HIGH: u32 = 0x0097_0a20;
const WITNESSES: u32 = 0x0097_0f60;
const FIND_ACTOR_REF: u32 = 0x0097_0b30;
const FIND_ENTRY: u32 = 0x0097_1c30;
const ENTRY_COUNT: u32 = 0x005a_e380;
const ACTOR_ARRAY: u32 = 0x0087_1a30;
const ACTOR_COUNT: u32 = 0x0047_2380;
const WITNESS_COUNT: u32 = 0x009e_bab0;
const HAS_WITNESS: u32 = 0x009e_c810;
const IS_INTERRUPT: u32 = 0x0067_8610;
const FLAG_800000: u32 = 0x0067_a460;
const FLAG_200000: u32 = 0x0044_1b00;
const FLAG_400000: u32 = 0x0067_a3f0;
const FORM_SCRIPT: u32 = 0x0048_26d0;
const SCRIPT_VARIABLES: u32 = 0x0056_73e0;
const GET_VARIABLE: u32 = 0x005a_9140;
const CALENDAR_MONTH: u32 = 0x0086_7d20;
const CALENDAR_DAY: u32 = 0x0086_7d60;
const CALENDAR_HOUR: u32 = 0x0086_7da0;
const CALENDAR_YEAR: u32 = 0x0086_7c60;
const MAJOR_COUNT: u32 = 0x005a_4c00;
const WORD_2C_SET: u32 = 0x0088_4920;
const FLAGS_CLEAR: u32 = 0x0088_4e90;
const ARRAY_FIND: u32 = 0x0071_9b20;
const CONTROLLER_WORD: u32 = 0x0040_30b0;
const CONTROLLER_FLAG: u32 = 0x0098_1420;
const CONTROLLER_GROUP: u32 = 0x004f_b070;
const FIRST_COLLISION: u32 = 0x004b_5260;
const HELD_AT_10: u32 = 0x006f_a820;
const OBJECT_KIND: u32 = 0x0062_05a0;
const SAVE_FORM: u32 = 0x0041_81e0;

const TABLE: &[u32] = &[
    PLAYER_CRIME_LIST,
    PACKAGE_EXTRA,
    FACTION_CHANGES,
    FACTION_LIST_OF,
    IS_FLEEING,
    IS_IN_COMBATANT_FACTION,
    ACTOR_GET_CLASS,
    CLASS_IS_GUARD,
    SET_AS_CURRENT,
    RUN_ONCE,
    PROCESS_TYPE,
    CURRENT_PACKAGE,
    IS_WALKING,
    FORCE_NEXT_UPDATE,
    GET_OWNER,
    REF_PERSISTS,
    GET_TOPIC,
    FORM_WEIGHT,
    FACTION_FLAG_2,
    ALIGNMENT,
    PLAYER_ACTION,
    PLAYER_BYTE_7C4,
    PLAYER_ANIMATION,
    RECORD_BYTE_10,
    ACTOR_REF_IN_HIGH,
    WITNESSES,
    FIND_ACTOR_REF,
    FIND_ENTRY,
    ENTRY_COUNT,
    ACTOR_ARRAY,
    ACTOR_COUNT,
    WITNESS_COUNT,
    HAS_WITNESS,
    IS_INTERRUPT,
    FLAG_800000,
    FLAG_200000,
    FLAG_400000,
    FORM_SCRIPT,
    SCRIPT_VARIABLES,
    GET_VARIABLE,
    CALENDAR_MONTH,
    CALENDAR_DAY,
    CALENDAR_HOUR,
    CALENDAR_YEAR,
    MAJOR_COUNT,
    WORD_2C_SET,
    FLAGS_CLEAR,
    ARRAY_FIND,
    CONTROLLER_WORD,
    CONTROLLER_FLAG,
    CONTROLLER_GROUP,
    FIRST_COLLISION,
    HELD_AT_10,
    OBJECT_KIND,
    SAVE_FORM,
    // The callees whose answer no test reads.
    0x0040_1030,
    0x0041_ce50,
    0x00ec_62c0,
    0x0040_fbf0,
    0x0040_fba0,
    0x008b_7c00,
    0x008b_7d20,
    0x0088_1680,
    0x0087_fd20,
    0x0057_85e0,
    0x0055_d520,
    0x0057_bd60,
    0x004d_1360,
    0x0094_fd30,
    0x0052_24e0,
    0x0096_6e50,
    0x0096_6e00,
    0x0047_0470,
    0x0047_02f0,
    0x0097_21f0,
    0x009e_b9c0,
    0x009e_c830,
    0x009f_1310,
    0x0070_3c00,
    0x0067_0fc0,
    0x0067_1d30,
    0x0067_2fc0,
    0x0067_1a20,
    0x0067_a640,
    0x0082_6b40,
    0x0082_6b90,
    0x0067_f3c0,
    0x0067_0b30,
    0x0068_00b0,
    0x0068_0110,
    0x0040_3550,
    0x007b_3fa0,
    0x0098_4f60,
    0x005a_9290,
    0x0086_76d0,
    0x0087_adf0,
    0x0087_cea0,
    0x006b_3eb0,
    0x008c_1cb0,
    0x0098_6760,
    0x0098_6b00,
    0x0062_40d0,
    0x004a_e6a0,
    0x0083_7550,
];

/// The stand-ins answering a word of their first word's object (the witness's answer).
const SET_FACTIONS_THAT_CARE: u32 = 0x008b_8360;
const SHOULD_HELP: u32 = 0x008b_0970;
const SHOULD_ATTACK: u32 = 0x008b_06d0;
const LEVEL_TOWARD: u32 = 0x008a_8230;
const DETECTION: u32 = 0x008a_0d10;
const FIELDS: &[(u32, u32)] = &[
    (SET_FACTIONS_THAT_CARE, 0x7c0),
    (SHOULD_HELP, 0x7c4),
    (SHOULD_ATTACK, 0x7c8),
    (LEVEL_TOWARD, 0x7cc),
    (DETECTION, 0x7d0),
];

/// The slots the code calls.
const SLOTS: &[u32] = &[
    0, 0x8, 0xc, 0x18, 0x28, 0x100, 0x114, 0x128, 0x148, 0x1d0, 0x1e4, 0x20c, 0x214, 0x218, 0x22c,
    0x27c, 0x284, 0x288, 0x2a4, 0x2f4, 0x304, 0x320, 0x33c, 0x344, 0x348, 0x408, 0x410, 0x418,
    0x424, 0x428, 0x448, 0x4a4, 0x4d4, 0x504, 0x508, 0x5c0, 0x5c4, 0x644, 0x710,
];

/// The typed callees outside the leaves: by address in these tests, each running as its
/// stand-in or, for this part's own functions and `008bffa0`, as its translation.
const BY_ADDRESS: &[u32] = &[
    0x008b_06d0,
    0x008b_0970,
    0x008b_ecf0,
    0x008b_f4e0,
    0x008b_f500,
    0x008b_f7b0,
    0x008b_ff30,
    0x008b_ff50,
    0x008b_ff70,
    0x008c_09b0,
    0x008c_1010,
    0x008c_1210,
    0x008c_1920,
    0x008c_1aa0,
    0x008c_1c00,
    0x0088_4920,
    0x0088_4e90,
    0x0056_6950,
    0x0086_7d60,
    0x008b_8e90,
    0x0093_1850,
    0x008b_ffa0,
    0x0040_1000,
    0x0040_1030,
    0x00ec_43fb,
    0x00ec_62c0,
    0x0040_30b0,
    0x0040_3550,
    0x0048_26d0,
    0x0040_3e20,
    0x0049_97b0,
    0x004d_1360,
    0x0095_0a60,
    0x0040_fbf0,
    0x0040_fba0,
    0x0071_9b20,
    0x0041_81e0,
    0x0041_cb10,
    0x0041_cf00,
    0x0042_e800,
    0x0043_d4d0,
    0x0041_ca90,
    0x0049_3bb0,
    0x0088_1570,
    0x008a_6650,
    0x0093_44a0,
    0x0047_d7c0,
    0x0047_e040,
    0x0067_0b90,
    0x0067_0fc0,
    0x0067_1a20,
    0x0067_1d30,
    0x0067_2fc0,
    0x0067_8610,
    0x0067_a3f0,
    0x0067_a460,
    0x0067_a640,
    0x0067_ff70,
    0x0068_00b0,
    0x0068_0110,
    0x005a_9140,
    0x005a_9290,
    0x006b_3eb0,
    0x006f_a820,
    0x0087_fd20,
    0x0088_1510,
    0x0088_1680,
    0x0088_4350,
    0x008a_08c0,
    0x008a_c6f0,
    0x008b_7c00,
    0x008b_7d20,
    0x008b_8360,
    0x008b_8ca0,
];

fn word_ret(word: u32) -> Ret {
    Ret {
        eax: word,
        st0: f64::from(f32::from_bits(word)),
        ..Ret::default()
    }
}

/// The stand-ins, the stand-in slots and the exe's pages.
fn stand_ins(e: &mut Engine) {
    e.map(0, 0x1000);
    e.map(CONTROL, 0x9000);
    for page in [0x0101_2000, 0x0101_6000, 0x0101_a000, 0x011d_e000] {
        e.map(page, 0x1000);
    }
    e.mem.set_u32(FLOAT_MINUS_ONE, 0xbf80_0000);
    e.mem.set_u64(DOUBLE_MINUS_ONE, (-1.0f64).to_bits());
    e.mem.set_u32(HALF_FLOAT, 0x3f00_0000);
    for &slot in SLOTS {
        e.register_double(VT_FN + slot, move |e, a| {
            let vt = e.mem.u32(a[0]);
            word_ret(e.mem.u32(vt + ANSWERS + slot))
        });
    }
    for (k, &addr) in (0u32..).zip(TABLE) {
        e.register_double(addr, move |e, _| word_ret(e.mem.u32(CONTROL + 4 * k)));
    }
    for &(addr, field) in FIELDS {
        e.register_double(addr, move |e, a| word_ret(e.mem.u32(a[0] + field)));
    }
    // The readers: a form's type byte, a package's type (sign-extended), the in-combat byte, the
    // reference's extra data list.
    e.register_double(0x0040_1170, |e, a| word_ret(u32::from(e.mem.u8(a[0] + 4))));
    e.register_double(0x0041_ca90, |e, a| {
        word_ret(i32::from(e.mem.u8(a[0] + 0x20) as i8) as u32)
    });
    e.register_double(0x0049_3bb0, |e, a| {
        word_ret(u32::from(e.mem.u8(a[0] + 0x104)))
    });
    e.register_double(0x005d_43c0, |_, a| word_ret(a[0] + 0x44));
    // The settings' value addresses.
    for addr in [0x0043_d4d0, 0x0040_3e20] {
        e.register_double(addr, |_, a| word_ret(SETTINGS + 4 * (a[0] & 0xfff)));
    }
    e.register_double(0x0040_1000, |e, a| {
        let block = if e.mem.u32(FAIL_NEW) == 0 {
            e.mem.alloc(a[0])
        } else {
            0
        };
        word_ret(block)
    });
    // `Crime::Crime`: the victim at +8, the criminal at +0xc.
    e.register_double(0x009e_b500, |e, a| {
        e.mem.set_u32(a[0] + 8, a[2]);
        e.mem.set_u32(a[0] + 0xc, a[3]);
        word_ret(a[0])
    });
    for addr in [0x009e_c670, 0x0067_f030, 0x0067_ff70] {
        e.register_double(addr, |_, a| word_ret(a[0]));
    }
    e.register_double(0x0067_0b90, |e, a| {
        let package = e.mem.alloc(0x40);
        e.mem.set_u8(package + 0x20, a[0] as u8);
        word_ret(package)
    });
    e.register_double(0x00ec_43fb, |e, a| {
        let n = e.mem.u32(CASTS);
        let found = (0..n)
            .any(|i| e.mem.u32(CASTS + 4 + 8 * i) == a[0] && e.mem.u32(CASTS + 8 + 8 * i) == a[3]);
        word_ret(if found && a[0] != 0 { a[0] } else { 0 })
    });
    e.register_double(0x008b_8e90, |e, a| {
        word_ret(u32::from(a[1] != 0 && a[1] == e.mem.u32(MEMBER_FACTION)))
    });
    e.register_double(0x008b_8ca0, |e, a| {
        let n = e.mem.u32(FACTIONS_OUT);
        for i in 0..n.min(2) {
            let faction = e.mem.u32(FACTIONS_OUT + 4 + 4 * i);
            e.mem.set_u32(a[1] + 4 * i, faction);
        }
        word_ret(n)
    });
    e.register_double(0x005a_c6a0, |e, a| {
        let found = e.mem.u32(FOUND);
        e.mem.set_u32(a[2], found);
        word_ret(0)
    });
    e.register_double(0x005e_58f0, |e, a| {
        let value = e.mem.u32(ENTRY_VALUE);
        if value != 0 {
            e.mem.set_u32(a[3], value);
        }
        word_ret(0)
    });
    e.register_double(0x00ec_623a, |e, a| {
        e.mem.set_u32(a[0], a[2] ^ a[3]);
        word_ret(4)
    });
}

fn set(e: &mut Engine, addr: u32, word: u32) {
    let k = TABLE
        .iter()
        .position(|a| *a == addr)
        .expect("a stand-in of the table");
    e.mem.set_u32(CONTROL + 4 * k as u32, word);
}

fn setting(e: &mut Engine, setting: u32, word: u32) {
    e.mem.set_u32(SETTINGS + 4 * (setting & 0xfff), word);
}

fn cast_to(e: &mut Engine, object: u32, target: u32) {
    let n = e.mem.u32(CASTS);
    e.mem.set_u32(CASTS + 4 + 8 * n, object);
    e.mem.set_u32(CASTS + 8 + 8 * n, target);
    e.mem.set_u32(CASTS, n + 1);
}

/// A vtable of stand-in slots answering 0.
fn vtable(e: &mut Engine) -> u32 {
    let vt = e.mem.alloc(2 * ANSWERS);
    for &slot in SLOTS {
        e.mem.set_u32(vt + slot, VT_FN + slot);
    }
    vt
}

/// An object of `size` bytes with a vtable of its own.
fn object(e: &mut Engine, size: u32) -> u32 {
    let vt = vtable(e);
    let o = e.mem.alloc(size);
    e.mem.set_u32(o, vt);
    o
}

/// What slot `slot` of the object (or of the subobject at `object`) answers.
fn answer(e: &mut Engine, object: u32, slot: u32, word: u32) {
    let vt = e.mem.u32(object);
    e.mem.set_u32(vt + ANSWERS + slot, word);
}

fn process_of(e: &Engine, actor: u32) -> u32 {
    e.mem.u32(actor + 0x68)
}

/// A list node holding `item`, then `next`.
fn node(e: &mut Engine, item: u32, next: u32) -> u32 {
    let node = e.mem.alloc(8);
    e.mem.set_u32(node, item);
    e.mem.set_u32(node + 4, next);
    node
}

/// A list of `items` ending at a node with no item (`ends_empty`) or at no node.
fn list(e: &mut Engine, items: &[u32], ends_empty: bool) -> u32 {
    let mut next = if ends_empty { node(e, 0, 0) } else { 0 };
    for &item in items.iter().rev() {
        next = node(e, item, next);
    }
    next
}

/// An actor (0x800 bytes) with its process and its two owners' vtables.
fn new_actor(e: &mut Engine) -> u32 {
    let actor = object(e, 0x800);
    let process = object(e, 0x40);
    e.mem.set_u32(actor + 0x68, process);
    for owner in [0xa4, 0xa8] {
        let vt = vtable(e);
        e.mem.set_u32(actor + owner, vt);
    }
    cast_to(e, actor, TO_ACTOR);
    answer(e, actor, 0x100, 1);
    answer(e, actor, 0x214, 0x10);
    answer(e, actor, 0x218, 1);
    actor
}

struct World {
    actor: u32,
    player: u32,
    other: u32,
    witness: u32,
    /// An alarm record or crime: its victim (+8) and reference (+0xc) the other actor.
    record: u32,
    /// A package of type 3.
    package: u32,
    faction: u32,
    /// An `NPC_` form (0x200 bytes) with a karma owner's vtable at +0x100.
    npc: u32,
}

fn world(e: &mut Engine) -> World {
    stand_ins(e);
    let actor = new_actor(e);
    let player = new_actor(e);
    let other = new_actor(e);
    let witness = new_actor(e);
    e.mem.set_u32(PLAYER, player);
    let record = object(e, 0x40);
    e.mem.set_u32(record + 8, other);
    e.mem.set_u32(record + 0xc, other);
    let package = e.mem.alloc(0x40);
    e.mem.set_u8(package + 0x20, 3);
    let faction = e.mem.alloc(0x40);
    e.mem.set_u8(faction + 4, 8);
    let npc = e.mem.alloc(0x200);
    e.mem.set_u8(npc + 4, 0x2a);
    let karma = vtable(e);
    e.mem.set_u32(npc + 0x100, karma);
    setting(e, ALARM_ESCALATION_LIMIT, 2);
    set(e, GET_TOPIC, 0x70c);
    World {
        actor,
        player,
        other,
        witness,
        record,
        package,
        faction,
        npc,
    }
}

/// A package of `kind`.
fn package(e: &mut Engine, kind: u8) -> u32 {
    let package = e.mem.alloc(0x40);
    e.mem.set_u8(package + 0x20, kind);
    package
}

/// The words of a case's call, after setting the case up in the world.
type Words = fn(&mut Engine, &World, u32) -> Vec<u32>;

/// The common part of every Diff here.
trait OnWorld {
    /// The leaves named, the other typed callees by address, the main thread's control word, one
    /// case for each of `cases` and the world before `words`.
    fn on_world(self, cases: &'static [u32], words: Words) -> Diff;
}

impl OnWorld for Diff {
    fn on_world(self, cases: &'static [u32], words: Words) -> Diff {
        self.family(&leaf::LEAVES)
            .goes_by_address(BY_ADDRESS)
            .control_words(&[MAIN_THREAD])
            .inputs(&[Input::Of(cases)])
            .setup(move |e, case| {
                let w = world(e);
                words(e, &w, case.word(0))
            })
    }
}

const TWO: &[u32] = &[0, 1];
const THREE: &[u32] = &[0, 1, 2];
const FOUR: &[u32] = &[0, 1, 2, 3];
const SIX: &[u32] = &[0, 1, 2, 3, 4, 5];
const SEVEN: &[u32] = &[0, 1, 2, 3, 4, 5, 6];
const EIGHT: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7];

/// No process; a process without cached values; cached values with the flag clear (the owner's
/// slot); with it set (the cached float, a signalling NaN).
fn cached_case(e: &mut Engine, w: &World, case: u32) {
    answer(e, w.actor + 0xa8, 0x18, 0x3fc0_0000);
    if case == 0 {
        e.mem.set_u32(w.actor + 0x68, 0);
        return;
    }
    let cached = e.mem.alloc(0x20);
    e.mem.set_u32(cached + 0x18, 0x7f80_0001);
    let process = process_of(e, w.actor);
    e.mem.set_u32(process + 0x2c, cached);
    set(e, WORD_2C_SET, u32::from(case >= 2));
    set(e, FLAGS_CLEAR, u32::from(case == 2));
}

#[test]
fn actor_p7_cached_value_from_the_process_or_the_owner() {
    Diff::new(entry!(0x008b_ec80, actor_p7::cached_value(Ptr<_>) -> f32))
        .on_world(FOUR, |e, w, case| {
            cached_case(e, w, case);
            vec![w.actor]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008b_ecf0,
        actor_p7::process_cached_value(Ptr<_>, Ptr<_>) -> f32
    ))
    .on_world(FOUR, |e, w, case| {
        cached_case(e, w, case);
        vec![process_of(e, w.actor), w.actor + 0xa8]
    })
    .run()
    .assert_same();
}

/// `iMajorCrimes` with neither flag bit, bit 31 or bit 30.
fn crime_bit_read_case(e: &mut Engine, w: &World, case: u32) -> Vec<u32> {
    e.mem.set_u32(
        w.actor + 0x140,
        [5, 0x8000_0005, 0x4000_0005][case as usize],
    );
    vec![w.actor]
}

/// `iMajorCrimes` with both flag bits or neither, and the bit set or cleared.
fn crime_bit_set_case(e: &mut Engine, w: &World, case: u32) -> Vec<u32> {
    e.mem
        .set_u32(w.actor + 0x140, [0xc000_0001, 1][(case >> 1) as usize]);
    vec![w.actor, case & 1]
}

#[test]
fn actor_p7_one_store_members_and_crime_bits() {
    Diff::new(entry!(0x008b_f4e0, actor_p7::set_byte_2c(Ptr<_>, u8)))
        .on_world(TWO, |_, w, case| vec![w.record, case])
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_ff30, actor_p7::set_thread_word_26c(u32)))
        .on_world(TWO, |_, _, case| vec![case * 0x1234])
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_ff50, actor_p7::add_minor_crime(Ptr<_>)))
        .on_world(TWO, |e, w, case| {
            e.mem.set_u32(w.actor + 0x13c, [4, u32::MAX][case as usize]);
            vec![w.actor]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008b_ff70,
        actor_p7::add_to_counter(Ptr<_>, u32, i32)
    ))
    .on_world(TWO, |e, w, case| {
        e.mem.set_u32(w.player + 0x750, 2);
        vec![w.player, case * 3, [5, u32::MAX][case as usize]]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x008c_09b0, actor_p7::add_major_crime(Ptr<_>)))
        .on_world(TWO, |e, w, case| {
            e.mem.set_u32(w.actor + 0x140, 0xc000_0007);
            set(e, MAJOR_COUNT, [7, 0x3fff_ffff][case as usize]);
            vec![w.actor]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008c_1ac0,
        actor_p7::set_major_crimes_bit_31(Ptr<_>, bool)
    ))
    .on_world(FOUR, crime_bit_set_case)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008c_1b50,
        actor_p7::set_always_show_subtitles(Ptr<_>, bool)
    ))
    .on_world(FOUR, crime_bit_set_case)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008c_1b30,
        actor_p7::major_crimes_bit_31(Ptr<_>) -> bool
    ))
    .on_world(THREE, crime_bit_read_case)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008c_1bc0,
        actor_p7::always_show_subtitles(Ptr<_>) -> bool
    ))
    .on_world(THREE, crime_bit_read_case)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008c_1be0,
        actor_p7::masked_word(Ptr<_>, u32) -> u32
    ))
    .on_world(TWO, |e, w, case| {
        e.mem.set_u32(w.package, 0xf0f0_1234);
        vec![w.package, [0xffff, 0x8000_0000][case as usize]]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x008e_2680, actor_p7::set_word_3f0(Ptr<_>, u32)))
        .on_world(TWO, |_, w, case| vec![w.actor, case * 0x55])
        .run()
        .assert_same();
}

/// An animation object and a plain float or a signalling NaN.
fn float_setter_case(_: &mut Engine, w: &World, case: u32) -> Vec<u32> {
    vec![w.npc, [0x3fc0_0000, 0x7f80_0001][case as usize]]
}

#[test]
fn actor_p7_animation_float_setters_quiet_a_signalling_nan() {
    Diff::new(entry!(0x008c_1920, actor_p7::set_float_118(Ptr<_>, f32)))
        .on_world(TWO, float_setter_case)
        .run()
        .assert_same();
    Diff::new(entry!(0x008c_1aa0, actor_p7::set_float_11c(Ptr<_>, f32)))
        .on_world(TWO, float_setter_case)
        .run()
        .assert_same();
}

#[test]
fn actor_p7_actor_array_and_hit_data_pointer() {
    Diff::new(entry!(
        0x008c_1c00,
        actor_p7::construct_actor_array(Ptr<_>) -> Ptr<_>
    ))
    .on_world(&[0], |e, _, _| vec![e.mem.alloc(0x10)])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008c_1c80,
        actor_p7::delete_actor_array(Ptr<_>, u32) -> Ptr<_>
    ))
    .on_world(THREE, |e, _, case| {
        vec![e.mem.alloc(0x10), [0, 1, 3][case as usize]]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008c_1c30,
        actor_p7::construct_hit_data_pointer(Ptr<_>, u32) -> Ptr<_>
    ))
    .on_world(TWO, |e, w, case| vec![e.mem.alloc(4), case * w.record])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008c_1c60,
        actor_p7::release_hit_data_pointer(Ptr<_>)
    ))
    .on_world(TWO, |e, w, case| {
        let pointer = e.mem.alloc(4);
        e.mem.set_u32(pointer, case * w.record);
        vec![pointer]
    })
    .run()
    .assert_same();
}

/// `008bed50`'s cases: an alarm package already running; the escalation limit reached; the
/// player with its byte +0x7c4 attacked; a busy actor (an interrupt package's package with flag
/// 0x400000 about another record) told about the record; a guard building the package (the
/// target told to flee and avoid the guard); an alarm package that gets the record; no record, the
/// reference argument and `operator new` failing; a busy actor with the flag that has a package.
#[test]
fn actor_p7_alarm_package_paths() {
    Diff::new(entry!(
        0x008b_ed50,
        actor_p7::start_alarm(Ptr<_>, Ptr<_>, u32, bool, Ptr<_>)
    ))
    .on_world(EIGHT, |e, w, case| {
        let process = process_of(e, w.actor);
        let mut words = vec![w.actor, w.record, 7, 0, 0];
        match case {
            0 => {
                let running = package(e, 0x15);
                answer(e, process, 0x22c, running);
            }
            1 => {
                answer(e, w.actor, 0x304, 1);
                set(e, FIND_ENTRY, w.package);
                set(e, ENTRY_COUNT, 3);
                let other_process = process_of(e, w.other);
                answer(e, other_process, 0x5c0, 2);
            }
            2 => {
                answer(e, w.actor, 0x304, 1);
                e.mem.set_u32(w.record + 0xc, w.player);
                set(e, PLAYER_BYTE_7C4, 1);
            }
            3 => {
                answer(e, w.actor, 0x304, 1);
                words[3] = 1;
                words[4] = w.other;
                set(e, SET_AS_CURRENT, w.package);
                set(e, IS_INTERRUPT, 1);
                set(e, PACKAGE_EXTRA, w.package);
                set(e, FLAG_400000, 1);
                answer(e, process, 0x128, w.witness);
            }
            4 => {
                answer(e, w.actor, 0x214, 9);
                set(e, CURRENT_PACKAGE, w.package);
                set(e, IS_INTERRUPT, 1);
                set(e, ACTOR_GET_CLASS, w.npc);
                set(e, CLASS_IS_GUARD, 1);
                set(e, REF_PERSISTS, 1);
                cast_to(e, w.package, TO_FLEE_PACKAGE);
                let held = package(e, 3);
                answer(e, process, 0x22c, held);
                set(e, FLAG_800000, 1);
                set(e, FLAG_200000, 1);
            }
            5 => {
                let alarm = package(e, 0x15);
                set(e, CURRENT_PACKAGE, alarm);
                answer(e, process, 0x128, w.other);
            }
            6 => {
                answer(e, w.actor, 0x304, 1);
                set(e, FIND_ENTRY, w.package);
                set(e, ENTRY_COUNT, 1);
                e.mem.set_u32(FAIL_NEW, 1);
                words[1] = 0;
                words[4] = w.witness;
            }
            _ => {
                e.mem.set_u8(w.actor + 0x104, 1);
                answer(e, w.actor, 0x22c, 1);
                words[3] = 1;
            }
        }
        words
    })
    .run()
    .assert_same();
}

/// An actor in combat; an interrupt package ended and the process's package's flag copied; no
/// package and `operator new` failing.
fn target_package_case(e: &mut Engine, w: &World, case: u32) {
    match case {
        0 => e.mem.set_u8(w.actor + 0x104, 1),
        1 => {
            set(e, CURRENT_PACKAGE, w.package);
            set(e, IS_INTERRUPT, 1);
            let process = process_of(e, w.actor);
            answer(e, process, 0x22c, w.package);
            set(e, FLAG_200000, 1);
        }
        _ => e.mem.set_u32(FAIL_NEW, 1),
    }
}

/// The packages of types 0x23 and 0x22: an actor in combat; an interrupt package ended and the
/// process's package's flag copied; no package and `operator new` failing.
#[test]
fn actor_p7_packages_the_crimes_start() {
    Diff::new(entry!(
        0x008b_f500,
        actor_p7::start_package_23(Ptr<_>, Ptr<_>)
    ))
    .on_world(THREE, |e, w, case| {
        target_package_case(e, w, case);
        vec![w.actor, w.other]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_f7b0,
        actor_p7::start_package_22(Ptr<_>, Ptr<_>, u32)
    ))
    .on_world(THREE, |e, w, case| {
        target_package_case(e, w, case);
        vec![w.actor, w.other, 0x55]
    })
    .run()
    .assert_same();
}

/// `Actor::StealAlarm`: not the player; a witness actor that detects the theft, the weight times
/// its factor (inputs where the product rounded to 24 bits and then to a float differs from one
/// rounding) and the package of type 0x22; a faction owner with a karma penalty, a NaN weight and
/// no detection; an `NPC_` owner of good alignment whose witness is dead; the second theft of the
/// day attacking; a stamp of another day, over the report limit, with the witness's line.
#[test]
fn actor_p7_steal_alarm_paths() {
    Diff::new(entry!(
        0x008b_fa40,
        actor_p7::steal_alarm(Ptr<_>, Ptr<_>, u32, u32, u32, u32)
    ))
    .on_world(SIX, |e, w, case| {
        setting(e, STEAL_REPORT_LIMIT, 1);
        setting(e, STEAL_WEIGHT_FACTOR, 0x2180_1f00);
        setting(e, STEAL_KARMA_PENALTY, 0x40a0_0000);
        set(e, FORM_WEIGHT, 0x1c80_0a55);
        set(e, GET_OWNER, w.faction);
        set(e, CALENDAR_MONTH, 5);
        set(e, CALENDAR_DAY, 15);
        set(e, CALENDAR_YEAR, 2);
        e.mem.set_u32(w.other + 0x7d0, 1);
        if case != 0 {
            e.mem.set_u32(PLAYER, w.actor);
        }
        let mut words = vec![w.actor, w.other, 0x1111, 2, 9, 0];
        match case {
            2 => {
                words[1] = w.record;
                words[5] = w.faction;
                set(e, FIND_ACTOR_REF, w.other);
                set(e, FORM_WEIGHT, 0x7f80_0001);
                e.mem.set_u32(w.other + 0x7d0, 0);
            }
            3 => {
                words[1] = w.record;
                words[2] = 0;
                words[5] = w.npc;
                answer(e, w.npc + 0x100, 0xc, 0x42c8_0000);
                set(e, ALIGNMENT, 2);
                set(e, ACTOR_REF_IN_HIGH, w.other);
                answer(e, w.other, 0x320, 1);
            }
            4 => {
                e.mem.set_u8(w.actor + 0x134, 1);
                e.mem.set_u32(w.actor + 0x138, (5 << 9) | 15);
            }
            5 => {
                words[2] = 0;
                e.mem.set_u8(w.actor + 0x134, 1);
                e.mem.set_u32(w.actor + 0x138, (5 << 9) | 14);
                e.mem.set_u32(w.actor + 0x228, 1);
            }
            _ => {}
        }
        words
    })
    .control_words(&[MAIN_THREAD, OTHER_THREADS])
    .run()
    .assert_same();
}

/// The crime of kind 1 (not the player; a dead victim; the crime with the victim's entry, a first
/// theft stamped and the package of type 0x23; no crime, no entry and the second theft attacking),
/// `Actor::IsAngryWithPlayer` (no list, an empty one, no process, no package, packages of types
/// 0x22, 0x23 and 3) and the process package's test (the cast, no run-once package, types 1 and 3).
#[test]
fn actor_p7_crime_against_a_victim_and_its_tests() {
    Diff::new(entry!(
        0x008c_00e0,
        actor_p7::alarm_crime_1(Ptr<_>, Ptr<_>, u32, u32)
    ))
    .on_world(FOUR, |e, w, case| {
        if case != 0 {
            e.mem.set_u32(PLAYER, w.actor);
        }
        set(e, CALENDAR_DAY, 15);
        let victim_process = process_of(e, w.other);
        match case {
            1 => answer(e, w.other, 0x320, 1),
            2 => {
                let entry = e.mem.alloc(8);
                answer(e, victim_process, 0x504, entry);
                e.mem.set_u32(w.other + 0x20, w.npc);
                cast_to(e, w.npc, TO_NPC);
            }
            3 => {
                e.mem.set_u32(FAIL_NEW, 1);
                e.mem.set_u8(w.actor + 0x134, 1);
                e.mem.set_u32(w.actor + 0x138, 15);
            }
            _ => {}
        }
        vec![w.actor, w.other, 0x11, 0x22]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_ffc0,
        actor_p7::is_angry_with_player(Ptr<_>) -> bool
    ))
    .on_world(SEVEN, |e, w, case| {
        let crimes = e.mem.alloc(8);
        e.mem.set_u32(crimes, u32::from(case != 1));
        set(e, PLAYER_CRIME_LIST, if case == 0 { 0 } else { crimes });
        let process = process_of(e, w.actor);
        match case {
            2 => e.mem.set_u32(w.actor + 0x68, 0),
            4..=6 => {
                let held = package(e, [0x22, 0x23, 3][case as usize - 4]);
                answer(e, process, 0x22c, held);
            }
            _ => {}
        }
        vec![w.actor]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008c_0050,
        actor_p7::process_package_test(Ptr<_>) -> bool
    ))
    .on_world(FOUR, |e, w, case| {
        let held = package(e, [1, 1, 1, 3][case as usize]);
        let process = process_of(e, w.actor);
        answer(e, process, 0x27c, held);
        if case == 0 {
            cast_to(e, held, TO_PROCESS_TYPE);
        }
        set(e, RUN_ONCE, u32::from(case >= 2));
        vec![w.actor]
    })
    .run()
    .assert_same();
}

/// `Actor::AttackAlarm` and the crime of kind 4 over a list of witnesses: the early returns (not
/// the player, both of a combatant faction, an attacker answering slot 0x304, a forced attacker
/// with actor value 0x2a at 100 walking), then witnesses that attack, help, say their line, are
/// angry or busy, with no one caring (the log line), a minor and a major faction crime.
#[test]
fn actor_p7_crimes_seen_by_witnesses() {
    Diff::new(entry!(
        0x008c_0460,
        actor_p7::attack_alarm(Ptr<_>, Ptr<_>, bool, u32)
    ))
    .on_world(SIX, |e, w, case| {
        let mut words = vec![w.actor, w.player, 0, 0];
        match case {
            0 => words[1] = w.other,
            1 => set(e, IS_IN_COMBATANT_FACTION, 1),
            2 => {
                words[2] = 1;
                answer(e, w.other, 0x22c, 1);
                e.mem.set_u32(w.witness + 0x7c8, 1);
                let witnesses = list(e, &[w.witness, w.actor, w.other], true);
                set(e, WITNESSES, witnesses);
                set(e, WITNESS_COUNT, 1);
            }
            3 | 4 => {
                e.mem.set_u32(w.witness + 0x7c0, 1);
                let witnesses = list(e, &[w.witness, w.actor], false);
                set(e, WITNESSES, witnesses);
                set(e, WITNESS_COUNT, case - 3);
            }
            _ => answer(e, w.player, 0x304, 1),
        }
        words
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x008c_09e0, actor_p7::alarm_crime_4(Ptr<_>, Ptr<_>)))
        .on_world(SEVEN, |e, w, case| {
            let mut words = vec![w.actor, w.player];
            match case {
                0 => words[1] = 0,
                1 => words[1] = w.other,
                2 => answer(e, w.player, 0x304, 1),
                3 | 5 => {
                    words[1] = w.other;
                    set(e, FORCE_NEXT_UPDATE, 1);
                    set(e, IS_WALKING, 1);
                    answer(e, w.other + 0xa4, 8, [100, 5][(case == 5) as usize]);
                    e.mem.set_u32(w.witness + 0x7c4, 1);
                    let witnesses = list(e, &[w.witness], true);
                    set(e, WITNESSES, witnesses);
                }
                4 => {
                    e.mem.set_u32(w.witness + 0x7c0, 1);
                    e.mem.set_u32(w.witness + 0x7c4, 1);
                    let witnesses = list(e, &[w.witness, w.other], true);
                    set(e, WITNESSES, witnesses);
                    set(e, WITNESS_COUNT, 1);
                }
                _ => set(e, IS_IN_COMBATANT_FACTION, 1),
            }
            words
        })
        .run()
        .assert_same();
}

/// The faction's attack on the player over the process lists' actors (all of the faction, the
/// second dead, none of it), `IsActorOfFaction` (an `NPC_` form's list, a faction the actor is not
/// in, an actor reference's integrated lists, an `NPC_` reference's list, a faction reference, an
/// `NPC_` with no list) and the list walk (a member faction, a node with no entry, the end).
#[test]
fn actor_p7_factions_and_the_attack_on_the_player() {
    Diff::new(entry!(
        0x008c_0ec0,
        actor_p7::faction_attacks_player(u32, Ptr<_>, Ptr<_>, u32) -> u32
    ))
    .on_world(THREE, |e, w, case| {
        let actors = e.mem.alloc(12);
        for (i, actor) in (0u32..).zip([w.actor, w.other, w.witness]) {
            e.mem.set_u32(actors + 4 * i, actor);
        }
        set(e, ACTOR_ARRAY, actors);
        set(e, ACTOR_COUNT, 3);
        e.mem.set_u32(w.actor + 0x7cc, 1);
        e.mem.set_u32(w.other + 0x7cc, 1);
        e.mem.set_u32(MEMBER_FACTION, w.faction);
        if case == 2 {
            answer(e, w.other, 0x320, 1);
        }
        let form = if case == 1 { 0 } else { w.faction };
        vec![0, 0, form, 0]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008c_1010,
        actor_p7::is_actor_of_faction(Ptr<_>, Ptr<_>, Ptr<_>) -> bool
    ))
    .on_world(SIX, |e, w, case| {
        let entry = e.mem.alloc(4);
        e.mem.set_u32(entry, w.faction);
        let factions = list(e, &[entry], false);
        set(e, FACTION_LIST_OF, if case == 5 { 0 } else { factions });
        e.mem
            .set_u32(MEMBER_FACTION, if case == 1 { w.other } else { w.faction });
        cast_to(e, w.npc, TO_NPC);
        let (reference, form) = match case {
            0 => (0, w.npc),
            1 => (0, w.faction),
            2 => {
                set(e, SAVE_FORM, w.npc);
                let changes = e.mem.alloc(0x10);
                e.mem.set_u32(changes + 0xc, 0x77);
                set(e, FACTION_CHANGES, changes);
                e.mem.set_u32(FACTIONS_OUT, 2);
                e.mem.set_u32(FACTIONS_OUT + 4, w.record);
                e.mem.set_u32(FACTIONS_OUT + 8, w.faction);
                (w.other, 0)
            }
            3 => (w.npc, 0),
            4 => (w.faction, 0),
            _ => (w.npc, w.npc),
        };
        vec![reference, form, w.actor]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008c_1210,
        actor_p7::list_holds_faction(Ptr<_>, Ptr<_>, u32) -> bool
    ))
    .on_world(THREE, |e, w, case| {
        let entry = e.mem.alloc(4);
        e.mem.set_u32(entry, w.record);
        let member = e.mem.alloc(4);
        e.mem.set_u32(member, w.faction);
        e.mem.set_u32(MEMBER_FACTION, w.faction);
        let factions = match case {
            0 => list(e, &[entry, member], false),
            1 => list(e, &[entry], true),
            _ => list(e, &[entry], false),
        };
        vec![factions, w.actor, NAME_STRING]
    })
    .run()
    .assert_same();
}

/// The process-dependent refresh (no process and another level; a process of level 0), the combat
/// state's clear, `Actor::IsTryingToEnterFurniture` (slot 0x214 at 0, 4 and 9; no furniture; its
/// byte at 0x14 and 0x15), the combat links (out of combat; no controller; no group; arrays made,
/// kept and not made) and the member array's search.
#[test]
fn actor_p7_process_refresh_and_combat_links() {
    Diff::new(entry!(
        0x008c_1270,
        actor_p7::refresh_process_values(Ptr<_>)
    ))
    .on_world(TWO, |e, w, case| {
        if case == 0 {
            e.mem.set_u32(w.actor + 0x68, 0);
            set(e, PROCESS_TYPE, 1);
        }
        vec![w.actor]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x008c_1320, actor_p7::clear_combat_state(Ptr<_>)))
        .on_world(TWO, |e, w, case| {
            e.mem.set_u32(w.actor + 0xc0, w.other);
            e.mem.set_u32(w.actor + 0x128, w.other);
            if case == 1 {
                for field in [0x12c, 0x130] {
                    let array = object(e, 0x10);
                    e.mem.set_u32(w.actor + field, array);
                }
            }
            vec![w.actor]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008c_13d0,
        actor_p7::is_trying_to_enter_furniture(Ptr<_>) -> bool
    ))
    .on_world(SIX, |e, w, case| {
        answer(
            e,
            w.actor,
            0x214,
            [0, 4, 9, 0x10, 0x10, 0x10][case as usize],
        );
        if case >= 4 {
            let furniture = e.mem.alloc(0x10);
            e.mem
                .set_u8(furniture + 0xe, [0x14, 0x15][case as usize - 4]);
            let process = process_of(e, w.actor);
            answer(e, process, 0x4d4, furniture);
        }
        vec![w.actor]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x008c_1470, actor_p7::update_combat_links(Ptr<_>)))
        .on_world(SIX, |e, w, case| {
            e.mem.set_u8(w.actor + 0x127, 1);
            e.mem.set_u32(w.actor + 0x128, w.other);
            if case == 0 || case == 4 {
                for field in [0x12c, 0x130] {
                    let array = object(e, 0x10);
                    e.mem.set_u32(w.actor + field, array);
                }
            }
            if case != 0 {
                e.mem.set_u8(w.actor + 0x104, 1);
            }
            if case >= 2 {
                answer(e, w.actor, 0x428, w.record);
                set(e, CONTROLLER_WORD, w.witness);
                set(e, CONTROLLER_FLAG, 1);
            }
            if case >= 3 {
                set(e, CONTROLLER_GROUP, w.package);
            }
            if case == 5 {
                e.mem.set_u32(FAIL_NEW, 1);
            }
            vec![w.actor]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008c_1680,
        actor_p7::is_combat_member(Ptr<_>, u32) -> bool
    ))
    .on_world(THREE, |e, w, case| {
        if case != 0 {
            let array = e.mem.alloc(0x10);
            e.mem.set_u32(w.actor + 0x130, array);
        }
        set(e, ARRAY_FIND, [0, u32::MAX, 2][case as usize]);
        vec![w.actor, w.witness]
    })
    .run()
    .assert_same();
}

/// A reference whose base form has a script (none in case 1) with variables, and the variable
/// found (none in case 2).
fn script_case(e: &mut Engine, w: &World, case: u32) {
    e.mem.set_u32(w.other + 0x20, w.npc);
    let script = e.mem.alloc(0x10);
    set(e, FORM_SCRIPT, if case == 1 { 0 } else { script });
    set(e, SCRIPT_VARIABLES, w.package);
    e.mem.set_u32(FOUND, if case == 2 { 0 } else { 0x55 });
    set(e, GET_VARIABLE, 0x3fc0_0000);
}

/// The script variable's setter (no reference, no script, no variable, a signalling NaN and a
/// plain double) and getter (no reference: the exe's -1.0; the variable; no variables).
#[test]
fn actor_p7_script_variables() {
    Diff::new(entry!(
        0x008c_16c0,
        actor_p7::set_script_variable(Ptr<_>, u32, f64) -> bool
    ))
    .on_world(&[0, 1, 2, 3, 4], |e, w, case| {
        script_case(e, w, case);
        let value: u64 = if case == 4 {
            1.5f64.to_bits()
        } else {
            0x7ff0_0000_0000_0001
        };
        let reference = if case == 0 { 0 } else { w.other };
        vec![reference, 3, value as u32, (value >> 32) as u32]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008c_1740,
        actor_p7::script_variable(Ptr<_>, u32) -> f64
    ))
    .on_world(THREE, |e, w, case| {
        script_case(e, w, 3);
        if case == 2 {
            set(e, SCRIPT_VARIABLES, 0);
        }
        vec![if case == 0 { 0 } else { w.other }, 3]
    })
    .run()
    .assert_same();
}

/// The player's two animation objects; another actor's object with the entry point writing a
/// signalling NaN; no object and no process.
fn speed_case(e: &mut Engine, w: &World, case: u32) -> Vec<u32> {
    setting(e, SPEED_BASE, 0);
    setting(e, SPEED_FACTOR, 0x3f80_0003);
    answer(e, w.actor + 0xa4, 0xc, 0x3f80_0002);
    let process = process_of(e, w.actor);
    match case {
        0 => {
            e.mem.set_u32(PLAYER, w.actor);
            answer(e, process, 0x148, w.record);
            set(e, PLAYER_ANIMATION, w.npc);
        }
        1 => {
            answer(e, w.actor + 0xa4, 0xc, 0x4120_0000);
            answer(e, w.actor, 0x1e4, w.npc);
            e.mem.set_u32(ENTRY_VALUE, 0x7f80_0001);
        }
        _ => e.mem.set_u32(w.actor + 0x68, 0),
    }
    vec![w.actor]
}

/// The reload and equip speeds: the player's two animation objects with Agility, base and factor
/// where the difference times the factor plus 1 rounds apart at 24 and 53 bits; another actor's
/// object with the entry point writing a signalling NaN; no object and no process.
#[test]
fn actor_p7_reload_and_equip_speeds() {
    Diff::new(entry!(0x008c_17c0, actor_p7::update_reload_speed(Ptr<_>)))
        .on_world(THREE, speed_case)
        .control_words(&[MAIN_THREAD, OTHER_THREADS])
        .run()
        .assert_same();
    Diff::new(entry!(0x008c_1940, actor_p7::update_equip_speed(Ptr<_>)))
        .on_world(THREE, speed_case)
        .control_words(&[MAIN_THREAD, OTHER_THREADS])
        .run()
        .assert_same();
}

/// `Actor::FakeWeaponHitSound`: no 3D; no record; a record not of kind 1; no collision object; no
/// target; the request made and played with a signalling NaN strength.
#[test]
fn actor_p7_fake_weapon_hit_sound() {
    Diff::new(entry!(
        0x008c_fad0,
        actor_p7::fake_weapon_hit_sound(Ptr<_>, f32, u32, u32, u32, u32, u8)
    ))
    .on_world(SIX, |e, w, case| {
        if case >= 1 {
            answer(e, w.actor, 0x1d0, w.package);
        }
        if case >= 2 {
            let record = e.mem.alloc(4);
            e.mem.set_u32(record, if case >= 3 { 1 } else { 2 });
            e.mem.set_u32(w.actor + 0x88, record);
        }
        if case >= 4 {
            set(e, FIRST_COLLISION, w.record);
        }
        if case >= 5 {
            set(e, HELD_AT_10, w.other);
            set(e, OBJECT_KIND, 0x1234_5605);
        }
        vec![w.actor, 0x7f80_0001, 0x4120_0000, 2, 3, 0x10, 1]
    })
    .run()
    .assert_same();
}
