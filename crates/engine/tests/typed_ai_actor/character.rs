//! `Character` (batch ai-016, `engine_typed::ai::character`) against its translations, in one
//! world: the actor (its fields junk-filled, its process, its form and parent cell), the process,
//! a package, the worn items (two pieces of the same armour, a clothing piece, a piece that is
//! both and one that is neither, in the 20 slots of a container changes object), the face objects
//! and their target, a controller list whose names reach every family the update's switch picks,
//! the load buffer, the Pipboy, and the globals the code reads (the player, the floats and
//! doubles, the settings, the animation words, the AI task manager's gate and flags).
//!
//! What stands in: every slot (a stand-in answering the word kept beside its vtable) and every
//! callee outside the AI family the code calls by address, each answering a word of the table at
//! `TABLE` (in EAX, and as a float in ST0); the worn items, casts, item values, the name string's
//! helpers and the buffer's reads act on the world. The AI family, the leaves and the AI queries run as
//! themselves (`Actor`'s update without a parent cell, its package queries and its interrupt
//! package's end); the other families' typed callees go by address, to their stand-ins or
//! translations. The constructors, the destructors, the save and load and the forwarders hand
//! the actor to `Actor`'s own (its constructor, destructor, save and load), each a tree of its
//! own: their comparisons leave the AI family out and stand those in.

use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input, MAIN_THREAD};
use engine_typed::ai::{character, AI};
use engine_typed::ai_queries::AI_QUERIES;

/// Where the stand-in slots are registered: `VT_FN + slot`.
const VT_FN: u32 = 0x00ff_4000;
/// A vtable's slot answers sit this far past it, at the same slot offset.
const SLOT_ANSWERS: u32 = 0x800;
/// The answers of the callees' stand-ins, one word each in `DOUBLES` order.
const TABLE: u32 = 0x0300_0000;
/// The float the hand-to-hand damage's stand-in writes, and the type its frozen test answers
/// true for.
const HAND_TO_HAND: u32 = TABLE + 0x800;
const FROZEN: u32 = TABLE + 0x804;

/// The player and the save/load game (global words), and a player that is no actor here (its
/// page mapped, its words 0).
const PLAYER: u32 = 0x011d_ea3c;
const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
const NOT_PLAYER: u32 = 0x0bad_0000;
/// The float -1.0, the clothing value's cap (a double) and the float it becomes.
const MINUS_ONE: u32 = 0x0101_2054;
const CLOTHING_CAP_COMPARE: u32 = 0x0101_7a40;
const CLOTHING_CAP_VALUE: u32 = 0x0101_6410;
/// The settings and their values: the armour cap, the armour value's scale and base, the
/// clothing value's, and `008d3290`'s.
const SETTINGS: [(u32, f32); 6] = [
    (0x011d_1020, 6.5),
    (0x011d_0ca8, 0.3),
    (0x011d_1104, 1.1),
    (0x011d_0d14, 0.7),
    (0x011d_043c, 0.9),
    (0x011c_d0fc, 42.25),
];
const ARMOUR_CAP: u32 = 0x011d_1024;
const SETTING_8D3290: u32 = 0x011c_d100;
/// The animation globals.
const ANIMATION_WORDS: [u32; 3] = [0x011c_6240, 0x011c_6244, 0x011c_6248];
/// The AI task manager's gate value, its flags, its current object and the procedure owner.
const GATE: u32 = 0x011c_3ea8;
const SECOND_FLAG: u32 = 0x011d_fa18;
const ENABLED_FLAG: u32 = 0x011d_fa19;
const CURRENT_OBJECT: u32 = 0x011d_f1a8;
const PROCEDURE_OWNER: u32 = 0x011d_ea0c;
/// The globals' pages.
const PAGES: [u32; 10] = [
    0x0101_2000,
    0x0101_6000,
    0x0101_7000,
    0x011c_3000,
    0x011c_6000,
    0x011c_d000,
    0x011d_0000,
    0x011d_1000,
    0x011d_e000,
    0x011d_f000,
];

/// The type the third face object has.
const FACE_TYPE: u32 = 0x77;
/// `TESObjectARMO` and `TESObjectCLOT` (the casts' target types).
const TYPE_ARMOUR: u32 = 0x0118_3a34;
const TYPE_CLOTHING: u32 = 0x0118_6fcc;

/// The typed callees of other families (and the AI family's, in the tests that leave it unnamed):
/// by address here, to their stand-ins or translations
/// (`008c7aa0`'s own reach the setting's value, the thread id and the procedure owner's word;
/// `Actor`'s reach the package flags, the data handler's clearing test, the sound handle and its
/// end).
const BY_ADDRESS: &[u32] = &[
    0x0040_77c0,
    0x0041_8520,
    0x0040_3e20,
    0x0040_ebd0,
    0x00ec_62c0,
    0x0067_8610,
    0x0067_a1b0,
    0x0067_0b90,
    0x0067_1d30,
    0x0067_ff70,
    0x0067_2fc0,
    0x0068_00b0,
    0x0068_0110,
    0x0040_3550,
    0x0041_c930,
    0x004e_af60,
    0x0065_3270,
    0x004f_0140,
    0x00a5_c570,
    0x0045_bad0,
    0x0043_fcd0,
    0x0070_5990,
    0x0043_d4d0,
    0x0040_fc90,
    0x0044_edb0,
    0x0067_a380,
    0x0067_a950,
    0x0042_26e0,
    0x0048_3710,
    0x0041_a250,
    0x0087_d4a0,
    0x008a_9020,
    0x008a_9380,
    0x008a_9940,
    0x008a_a210,
    0x008a_a4c0,
    0x008a_af40,
    0x008a_bc40,
    0x008a_bfe0,
    0x008a_c1e0,
    0x008d_3f70,
    0x008d_3f80,
    0x008d_3f90,
];

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        st0: f64::from(f32::from_bits(eax)),
        ..Ret::default()
    }
}

/// A stand-in slot: the answer its object's vtable keeps for it.
fn slot_answer<const SLOT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    let vt = e.mem.u32(a[0]);
    ret(e.mem.u32(vt + SLOT_ANSWERS + SLOT))
}

macro_rules! slots {
    ($($slot:literal),* $(,)?) => {
        /// The slots every object's vtable holds a stand-in for.
        const SLOTS: &[u32] = &[$($slot),*];
        fn register_slots(e: &mut Engine) {
            $(e.register(VT_FN + $slot, slot_answer::<$slot>);)*
        }
    };
}

slots!(
    0x0, 0x24, 0x28, 0x4c, 0xc4, 0xdc, 0xe0, 0xe4, 0x100, 0x11c, 0x128, 0x144, 0x148, 0x1d0, 0x1e4,
    0x20c, 0x210, 0x214, 0x21c, 0x22c, 0x234, 0x23c, 0x27c, 0x280, 0x284, 0x288, 0x294, 0x2c8,
    0x2f4, 0x360, 0x418, 0x428, 0x448, 0x464, 0x468, 0x4bc, 0x4e8, 0x540, 0x5a4, 0x644, 0x710,
    0x714, 0x790, 0x794, 0x798, 0x79c, 0x7a0, 0x7a4,
);

/// A callee's stand-in: its word of the table.
fn answer<const ADDR: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    ret(e.mem.u32(table_at(ADDR)))
}

macro_rules! doubles {
    ($($addr:literal),* $(,)?) => {
        /// The callees that answer a word of the table (`Actor`'s parts only where
        /// [`stand_in_actor_parts`] puts them).
        const DOUBLES: &[u32] = &[$($addr),*];
        fn register_doubles(e: &mut Engine) {
            $(if !ACTOR_PARTS.contains(&$addr) {
                e.register($addr, answer::<$addr>);
            })*
        }
    };
}

/// `Actor`'s constructor, destructor, save and load parts (members of the AI family) the
/// constructors, the destructors, the save and load and the forwarders hand the actor to.
const ACTOR_PARTS: &[u32] = &[
    0x0087_d4a0,
    0x0087_dcb0,
    0x008a_9020,
    0x008a_9380,
    0x008a_9940,
    0x008a_a210,
    0x008a_a4c0,
    0x008a_af40,
    0x008a_b3a0,
    0x008a_bc40,
    0x008a_bfe0,
    0x008a_c1e0,
];

/// `Actor`'s parts stand in, each answering its word of the table: for the comparisons that leave
/// the AI family out ([`InWorld::apart`]).
fn stand_in_actor_parts(e: &mut Engine) {
    for &addr in ACTOR_PARTS {
        let at = table_at(addr);
        e.register_double(addr, move |e, _| ret(e.mem.u32(at)));
    }
}

doubles!(
    0x0087_d4a0,
    0x004f_15a0,
    0x008d_4e80,
    0x0087_dcb0,
    0x0057_02e0,
    0x0040_1030,
    0x0040_1000,
    0x0040_77c0,
    0x005d_43c0,
    0x0041_8520,
    0x0044_59e0,
    0x0057_9670,
    0x0081_0fd0,
    0x0041_8e00,
    0x0086_8560,
    0x0054_6da0,
    0x0082_6b40,
    0x0082_6b90,
    0x0067_f140,
    0x0067_f3c0,
    0x0067_1d30,
    0x0067_0b30,
    0x0067_2fc0,
    0x007b_3fa0,
    0x0098_4f60,
    0x0068_00b0,
    0x0068_0110,
    0x0040_3550,
    0x0041_c930,
    0x0067_a1b0,
    0x0067_8610,
    0x0067_0b90,
    0x008a_9020,
    0x008a_9380,
    0x008a_9940,
    0x008a_a210,
    0x0055_f5b0,
    0x008a_a4c0,
    0x008a_af40,
    0x0086_5e50,
    0x008a_b3a0,
    0x008a_bc40,
    0x008a_bfe0,
    0x008a_c1e0,
    0x004e_af60,
    0x004a_de00,
    0x0064_cc90,
    0x0050_8100,
    0x004f_0140,
    0x00a5_c570,
    0x0045_bad0,
    0x0043_81b0,
    0x0043_fcd0,
    0x0070_5990,
    0x0087_b5c0,
    0x0087_a730,
    0x0042_26e0,
);

/// Where a callee's answer is kept.
fn table_at(addr: u32) -> u32 {
    let index = DOUBLES
        .iter()
        .position(|a| *a == addr)
        .expect("a callee with a stand-in");
    TABLE + 4 * index as u32
}

/// A callee's stand-in answers `word`.
fn set_answer(e: &mut Engine, addr: u32, word: u32) {
    e.mem.set_u32(table_at(addr), word);
}

/// `InventoryChanges::GetWornItem(slot)`: the changes object's word for the slot.
fn worn_item(e: &mut Engine, a: &[u32]) -> Ret {
    ret(e.mem.u32(a[0] + 4 * a[1]))
}

/// `__RTDynamicCast` of a worn item's form: its armour (+0) or clothing (+4) word.
fn cast(e: &mut Engine, a: &[u32]) -> Ret {
    match a[3] {
        TYPE_ARMOUR => ret(e.mem.u32(a[0])),
        TYPE_CLOTHING => ret(e.mem.u32(a[0] + 4)),
        _ => ret(0),
    }
}

/// A worn item's threshold, rating or value: the double at its +0x10.
fn item_value(e: &mut Engine, a: &[u32]) -> Ret {
    Ret {
        st0: e.mem.f64(a[0] + 0x10),
        ..Ret::default()
    }
}

/// `CombatFormulas::CalcHandToHandDamage`: its two outputs written.
fn hand_to_hand(e: &mut Engine, a: &[u32]) -> Ret {
    let value = e.mem.u32(HAND_TO_HAND);
    e.mem.set_u32(a[2], value);
    e.mem.set_u32(a[3], value ^ 0x8000_0000);
    ret(0)
}

/// The name string's text: its word.
fn first_word_at(e: &mut Engine, a: &[u32]) -> Ret {
    ret(e.mem.u32(a[0]))
}

/// The name string's copy: the source's text kept.
fn name_copy(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.set_u32(a[0], a[1]);
    ret(a[0])
}

/// A constructor or cast that answers its first or second word.
fn first_word(_: &mut Engine, a: &[u32]) -> Ret {
    ret(a[0])
}

fn second_word(_: &mut Engine, a: &[u32]) -> Ret {
    ret(a[1])
}

/// The load buffer's read: the low bytes of its answer, `size` of them.
fn buffer_read(e: &mut Engine, a: &[u32]) -> Ret {
    let word = e.mem.u32(TABLE + 0x808);
    for i in 0..a[2] {
        e.mem.set_u8(a[1] + i, (word >> (8 * (i % 4))) as u8);
    }
    ret(a[2])
}

/// `00456610`: true for the word at `FROZEN`.
fn frozen_test(e: &mut Engine, a: &[u32]) -> Ret {
    ret(u32::from(a[0] == e.mem.u32(FROZEN)))
}

/// An object of `size` bytes with a vtable of its own, every stand-in slot a stand-in answering 0.
fn object(e: &mut Engine, size: u32) -> u32 {
    let vt = e.mem.alloc(2 * SLOT_ANSWERS);
    for slot in SLOTS {
        e.mem.set_u32(vt + slot, VT_FN + slot);
    }
    let o = e.mem.alloc(size);
    e.mem.set_u32(o, vt);
    o
}

/// `object`'s stand-in slot answers `word`.
fn slot(e: &mut Engine, object: u32, slot: u32, word: u32) {
    let vt = e.mem.u32(object);
    e.mem.set_u32(vt + SLOT_ANSWERS + slot, word);
}

/// An object of `size` bytes sharing `of`'s vtable (and its answers).
fn sibling(e: &mut Engine, of: u32, size: u32) -> u32 {
    let vt = e.mem.u32(of);
    let o = e.mem.alloc(size);
    e.mem.set_u32(o, vt);
    o
}

/// A plain object (no slot is called on it) whose type (+0x18) is `kind`, its package type
/// (+0x20) and behaviour flags (+0x22) 0.
fn typed_object(e: &mut Engine, kind: u32) -> u32 {
    let o = e.mem.alloc(0x24);
    e.mem.set_u32(o + 0x18, kind);
    o
}

/// The names the controllers carry: each family of the switch, its near misses and names it
/// leaves alone.
const NAMES: &[&[u8]] = &[
    b"Anger",
    b"Agility",
    b"BMouth",
    b"Bite",
    b"BlinkLeft",
    b"BlinkRight",
    b"BrowDownL",
    b"BrowDownR",
    b"BrowInL",
    b"BrowInR",
    b"BrowUpL",
    b"BrowUpR",
    b"BrowZ",
    b"Bz",
    b"CombatRun",
    b"Cheek",
    b"Disgust",
    b"EeEe",
    b"Ear",
    b"Fear",
    b"Frown",
    b"HeadPitch",
    b"HeadRoll",
    b"HeadYaw",
    b"Heayy",
    b"HeadZ",
    b"Idle",
    b"Kiss",
    b"LookDown",
    b"LookLeft",
    b"LookRight",
    b"LookUp",
    b"LookZ",
    b"Mood_a",
    b"Mood_e",
    b"Mood_f",
    b"Mood_l",
    b"Mood_nn",
    b"Mood_nx",
    b"Mood_o",
    b"Mood_r",
    b"Mood_z",
    b"Nose",
    b"Oh",
    b"Ooh",
    b"Pain",
    b"Rage",
    b"Sad",
    b"SquintL",
    b"SquintR",
    b"Surprise",
    b"Sz",
    b"Teeth",
    b"Wink",
    b"Grin",
    b"anger",
    b"@",
    b"",
];
/// The first index past the controllers.
const PAST_THE_END: u32 = NAMES.len() as u32;

#[derive(Clone, Copy)]
struct World {
    actor: u32,
    process: u32,
    package: u32,
    face_a: u32,
    face_b: u32,
    face_c: u32,
    controllers: u32,
    buffer: u32,
}

/// The world every test starts from.
fn world(e: &mut Engine) -> World {
    register_slots(e);
    register_doubles(e);
    e.register(0x004c_8c10, worn_item);
    e.register(0x00ec_43fb, cast);
    // `GetCurrentThreadId`, for the process lists' lock.
    e.register(0x00fd_f1d0, |_, _| ret(0x1234));
    e.register(0x004b_e0b0, item_value);
    e.register(0x004b_df90, item_value);
    e.register(0x004b_d400, item_value);
    e.register(0x0064_6310, hand_to_hand);
    e.register(0x0043_b1b0, first_word_at);
    e.register(0x00a4_1590, first_word_at);
    e.register(0x0048_af40, name_copy);
    e.register(0x009f_72f0, first_word);
    e.register(0x0067_f030, first_word);
    e.register(0x0067_ff70, first_word);
    e.register(0x0065_3270, second_word);
    e.register(0x0086_4980, buffer_read);
    e.register(0x0045_6610, frozen_test);
    e.map(TABLE, 0x1000);
    for page in PAGES {
        e.map(page, 0x1000);
    }
    e.map(NOT_PLAYER, 0x1000);
    e.mem.set_u32(PLAYER, NOT_PLAYER);
    e.mem.set_u32(SAVE_LOAD_GAME, 0x5150_0000);
    e.mem.set_f32(MINUS_ONE, -1.0);
    e.mem.set_f64(CLOTHING_CAP_COMPARE, 100.0);
    e.mem.set_f32(CLOTHING_CAP_VALUE, 99.5);
    for (setting, value) in SETTINGS {
        e.mem.set_f32(setting + 4, value);
    }
    for (i, at) in (1u32..).zip(ANIMATION_WORDS) {
        e.mem.set_u32(at, 0x1100 * i);
    }
    e.mem.set_u8(ENABLED_FLAG, 1);
    e.mem.set_u8(SECOND_FLAG, 1);
    let current = e.mem.alloc(0x20);
    e.mem.set_u32(CURRENT_OBJECT, current);
    let owner = e.mem.alloc(0x20);
    e.mem.set_u32(PROCEDURE_OWNER, owner);
    set_answer(e, 0x0087_a730, 1);

    let actor = object(e, 0x200);
    for at in 0x100..0x1c8 {
        e.mem.set_u8(actor + at, 0xa5);
    }
    let process = object(e, 0x800);
    e.mem.set_u32(actor + 0x68, process);
    e.mem.set_u8(actor + 0x104, 0);
    e.mem.set_u32(actor + 0x40, 0);
    let form = e.mem.alloc(0x200);
    e.mem.set_u32(form + 0x110, 0x1234_5678);
    e.mem.set_u32(actor + 0x20, form);
    let package = e.mem.alloc(0x40);
    for (offset, word) in [
        (0x5a4, 0x1234_56ff),
        (0x4e8, 0x8001),
        (0x11c, 0x7f),
        (0x128, 0xcafe),
        (0x23c, 0xffff_fffe),
    ] {
        slot(e, process, offset, word);
    }

    // The worn items: slot 0 and 2 the same armour, slot 3 clothing, slot 5 both, slot 7 neither.
    let changes = e.mem.alloc(0x50);
    for (slot_index, armour, clothing, value) in [
        (0u32, 0x0a01u32, 0u32, 1.1f64),
        (2, 0x0a01, 0, 2.2),
        (3, 0, 0x0c01, 3.3),
        (5, 0x0a02, 0x0c02, 0.7),
        (7, 0, 0, 5.0),
    ] {
        let form = e.mem.alloc(8);
        e.mem.set_u32(form, armour);
        e.mem.set_u32(form + 4, clothing);
        let item = e.mem.alloc(0x20);
        e.mem.set_u32(item + 8, form);
        e.mem.set_f64(item + 0x10, value);
        e.mem.set_u32(changes + 4 * slot_index, item);
    }
    set_answer(e, 0x0041_8520, changes);

    // The face objects and their target, and the third's controllers.
    let face_a = object(e, 0x40);
    let face_b = sibling(e, face_a, 0x40);
    let face_c = sibling(e, face_a, 0x40);
    e.mem.set_u32(face_c + 0x18, FACE_TYPE);
    let target = sibling(e, face_a, 0x40);
    slot(e, face_a, 0x100, target);
    let controllers = object(e, 0x40);
    let head = e.mem.alloc(0x20);
    let entries = e.mem.alloc(0x10 * NAMES.len() as u32);
    for (i, name) in (0u32..).zip(NAMES) {
        let text = e.mem.alloc(0x10);
        e.mem.set_cstr(text, name);
        e.mem.set_u32(entries + 0x10 * i, text);
    }
    e.mem.set_u32(head + 8, NAMES.len() as u32);
    e.mem.set_u32(head + 0x10, entries);
    e.mem.set_u32(controllers + 0x38, head);
    let element = e.mem.alloc(0x20);
    slot(e, controllers, 0xc4, element);
    set_answer(e, 0x00a5_c570, controllers);
    set_answer(e, 0x0045_bad0, 1);
    set_answer(e, 0x0050_8100, 1.25f32.to_bits());
    set_answer(e, 0x004f_0140, 1);
    e.mem.set_u32(FROZEN, 0xdead_beef);

    let buffer = object(e, 0x40);
    World {
        actor,
        process,
        package,
        face_a,
        face_b,
        face_c,
        controllers,
        buffer,
    }
}

/// The families every comparison here names, and the typed calls that go by address.
trait InWorld {
    fn in_world(self) -> Diff;
    /// Without the AI family, for a function that hands the actor to one of `Actor`'s parts
    /// (standing in: [`world_apart`]).
    fn apart(self) -> Diff;
    /// [`InWorld::in_world`] under the main thread's control word only, for the package starts:
    /// no float is computed on their way.
    fn packages(self) -> Diff;
}

impl InWorld for Diff {
    fn in_world(self) -> Diff {
        self.apart().family(&AI)
    }

    fn packages(self) -> Diff {
        self.in_world().control_words(&[MAIN_THREAD])
    }

    fn apart(self) -> Diff {
        self.family(&leaf::LEAVES)
            .family(&AI_QUERIES)
            .goes_by_address(BY_ADDRESS)
    }
}

/// The world with `Actor`'s parts standing in.
fn world_apart(e: &mut Engine) -> World {
    let w = world(e);
    stand_in_actor_parts(e);
    w
}

/// The actor's float field at `offset` holds `bits`.
fn set_float_field(e: &mut Engine, actor: u32, offset: u32, bits: u32) {
    e.mem.set_u32(actor + offset, bits);
}

const FLOAT_FIELDS: &[u32] = &[0x3f80_0000, 0xbf80_0000, 0, 0x7f80_0001, 0x7fc0_0000];

#[test]
fn character_constructors_and_field_accessors() {
    Diff::new(entry!(0x008d_1d30, character::construct(Ptr) -> Ptr))
        .apart()
        .setup(|e, _| vec![world_apart(e).actor])
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_1f40, character::construct_2(Ptr, u8) -> Ptr))
        .apart()
        .inputs(&[Input::Of(&[0, 1, 0x80])])
        .setup(|e, case| vec![world_apart(e).actor, case.word(0)])
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_1e50, character::form_data_word(Ptr) -> u32))
        .in_world()
        .setup(|e, _| vec![world(e).actor])
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_1e70, character::trespassing(Ptr) -> u8))
        .in_world()
        .inputs(&[Input::Of(&[0, 1, 0xff])])
        .setup(|e, case| {
            let w = world(e);
            e.mem.set_u8(w.actor + 0x1c0, case.word(0) as u8);
            vec![w.actor]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_1ed0, character::guard(Ptr) -> u8))
        .in_world()
        .inputs(&[Input::Of(&[0, 1, 0xff])])
        .setup(|e, case| {
            let w = world(e);
            e.mem.set_u8(w.actor + 0x1c1, case.word(0) as u8);
            vec![w.actor]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_1ef0, character::set_guard(Ptr, u8)))
        .in_world()
        .inputs(&[Input::Of(&[0, 1, 0xff, 0x100])])
        .setup(|e, case| vec![world(e).actor, case.word(0)])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_1e90,
        character::set_equipped_weight(Ptr, f32)
    ))
    .in_world()
    .inputs(&[Input::F32])
    .setup(|e, case| vec![world(e).actor, case.f32(0).to_bits()])
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_1eb0, character::equipped_weight(Ptr) -> f32))
        .in_world()
        .inputs(&[Input::Of(FLOAT_FIELDS)])
        .setup(|e, case| {
            let w = world(e);
            set_float_field(e, w.actor, 0x1c4, case.word(0));
            vec![w.actor]
        })
        .run()
        .assert_same();
}

#[test]
fn character_destructors_release_the_3d_and_free_with_bit_0() {
    Diff::new(entry!(0x008d_2060, character::destructor(Ptr)))
        .apart()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let w = world_apart(e);
            set_answer(e, 0x0040_77c0, case.word(0));
            vec![w.actor]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_1f10,
        character::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .apart()
    .goes_by_address(&[0x008d_2060])
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let w = world_apart(e);
        set_answer(e, 0x0040_77c0, case.word(0));
        vec![w.actor, case.word(1)]
    })
    .run()
    .assert_same();
}

/// The armour cap settings tried: a cap, none, a negative one, one below the sums, a NaN.
const CAPS: &[u32] = &[0x40d0_0000, 0, 0xbf80_0000, 0x4000_0000, 0x7fc0_0000];
/// The armour fields tried: unset (-1.0), zero, a cached value.
const ARMOUR_FIELDS: &[u32] = &[0xbf80_0000, 0, 0x4040_0000];

/// The world with the container changes there (`1`) or not.
fn with_changes(e: &mut Engine, present: u32) -> World {
    let w = world(e);
    if present == 0 {
        set_answer(e, 0x0041_8520, 0);
    }
    w
}

#[test]
fn character_armour_clothing_and_damage_values() {
    Diff::new(entry!(0x008d_2110, character::armor_threshold(Ptr) -> f32))
        .in_world()
        .inputs(&[Input::Of(ARMOUR_FIELDS), Input::Flag])
        .setup(|e, case| {
            let w = with_changes(e, case.word(1));
            set_float_field(e, w.actor, 0x1bc, case.word(0));
            vec![w.actor]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_22b0, character::armor_rating(Ptr) -> f32))
        .in_world()
        .inputs(&[Input::Of(ARMOUR_FIELDS), Input::Flag, Input::Of(CAPS)])
        .setup(|e, case| {
            let w = with_changes(e, case.word(1));
            set_float_field(e, w.actor, 0x1b8, case.word(0));
            e.mem.set_u32(ARMOUR_CAP, case.word(2));
            vec![w.actor]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_3110, character::clothing_value(Ptr) -> f32))
        .in_world()
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let w = with_changes(e, case.word(0));
            let cap = [100.0, 1.0, f64::NAN][case.word(1) as usize];
            e.mem.set_f64(CLOTHING_CAP_COMPARE, cap);
            vec![w.actor]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_24a0, character::hand_to_hand_damage(Ptr) -> i32))
        .in_world()
        .inputs(&[
            Input::Flag,
            Input::Of(&[0x3fc0_0000, 0xc030_0000, 0x4f40_0000, 0x7fc0_0000]),
        ])
        .setup(|e, case| {
            let w = world(e);
            e.mem.set_u32(HAND_TO_HAND, case.word(1));
            vec![if case.word(0) != 0 { w.actor } else { 0 }]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_3290, character::default_turning_speed(Ptr) -> f32))
        .in_world()
        .inputs(&[Input::Of(&[0x4229_0000, 0x7f80_0001])])
        .setup(|e, case| {
            let w = world(e);
            e.mem.set_u32(SETTING_8D3290, case.word(0));
            vec![w.actor]
        })
        .run()
        .assert_same();
}

/// The process's slot 0x27c answers the package (`1`) or none, its type byte `kind`.
fn current_package(e: &mut Engine, w: World, present: u32, kind: u32) {
    slot(
        e,
        w.process,
        0x27c,
        if present != 0 { w.package } else { 0 },
    );
    e.mem.set_u8(w.package + 0x20, kind as u8);
}

/// The actor's state (slot 0x214).
const STATES: &[u32] = &[0, 4, 9, 1];
/// The process objects' types: none, a plain one, and the three that stop the spectator package.
const OBJECT_TYPES: &[u32] = &[0, 1, 0xf, 0x13, 0x20];

#[test]
fn character_spectator_and_requested_packages() {
    Diff::new(entry!(0x008d_24f0, character::start_spectator_package(Ptr)))
        .packages()
        .inputs(&[
            Input::Flag,
            Input::Of(&[0, 0x16, 0x1c]),
            Input::Of(&[0, 1]),
            Input::Flag,
            Input::Of(STATES),
            Input::Flag,
            Input::Of(OBJECT_TYPES),
            Input::Of(OBJECT_TYPES),
            Input::Of(&[0, 4]),
            Input::Of(&[0, 1]),
            Input::Flag,
            Input::Of(&[0, 1]),
        ])
        .max_cases(48)
        .setup(|e, case| {
            let w = world(e);
            current_package(e, w, case.word(0), case.word(1));
            e.mem.set_u8(w.actor + 0x104, case.word(2) as u8);
            let speaker = if case.word(3) != 0 {
                NOT_PLAYER
            } else {
                0x1234
            };
            slot(e, w.actor, 0x2c8, speaker);
            slot(e, w.actor, 0x214, case.word(4));
            for (offset, kind) in [(0x20c, case.word(6)), (0x22c, case.word(7))] {
                let held = if kind == 0 { 0 } else { typed_object(e, kind) };
                // The process's package (slot 0x22c) with the flag 0x1000 and its behaviour flag
                // 4 clear: the fall-out behaviour is skipped.
                if offset == 0x22c && held != 0 && case.word(5) != 0 {
                    e.mem.set_u32(held + 0x1c, 0x1000);
                }
                slot(e, w.process, offset, held);
            }
            slot(e, w.process, 0x4bc, case.word(8));
            set_answer(e, 0x0057_9670, case.word(9));
            let block = if case.word(10) != 0 {
                e.mem.alloc(0xb4)
            } else {
                0
            };
            set_answer(e, 0x0040_1000, block);
            set_answer(e, 0x0067_8610, case.word(11));
            vec![w.actor]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_2800, character::request_package(Ptr, Ptr) -> bool))
        .packages()
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Flag,
            Input::Of(&[0, 0x16, 0xa, 0x13]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Flag,
            Input::Of(&[0, 1, 2]),
            Input::Of(STATES),
            Input::Of(&[0, 1]),
        ])
        .max_cases(48)
        .setup(|e, case| {
            let w = world(e);
            e.mem.set_u8(w.actor + 0x104, case.word(0) as u8);
            slot(e, w.actor, 0x22c, case.word(1));
            if case.word(2) != 0 {
                // Alarmed: the process runs a package of type 0x15.
                let alarm = typed_object(e, 0);
                e.mem.set_u8(alarm + 0x20, 0x15);
                slot(e, w.process, 0x22c, alarm);
            }
            current_package(e, w, case.word(3), case.word(4));
            slot(e, w.process, 0x280, case.word(5));
            slot(e, w.actor, 0x448, case.word(6));
            let requested = if case.word(7) != 0 {
                e.mem.alloc(0xa0)
            } else {
                0
            };
            set_answer(e, 0x0081_0fd0, case.word(8));
            slot(e, w.actor, 0x214, case.word(9));
            set_answer(e, 0x0067_8610, case.word(10));
            vec![w.actor, requested]
        })
        .run()
        .assert_same();
}

/// The target packages' world: the actor's byte at +0x104, its current package and whether it is
/// an interrupt package, whether `operator new` gives a block, and whether the process runs a
/// package (its slot 0x22c). The new package's target sits at its +0x30.
fn target_package_world(e: &mut Engine, case: &Case) -> World {
    let w = world(e);
    e.mem.set_u8(w.actor + 0x104, case.word(0) as u8);
    current_package(e, w, case.word(1), 0);
    set_answer(e, 0x0067_8610, case.word(2));
    let block = if case.word(3) != 0 {
        e.mem.alloc(0x10)
    } else {
        0
    };
    set_answer(e, 0x0040_1000, block);
    slot(e, w.process, 0x22c, case.word(4).wrapping_mul(0x4321));
    let created = e.mem.alloc(0x40);
    let package_target = e.mem.alloc(0x10);
    e.mem.set_u32(created + 0x30, package_target);
    set_answer(e, 0x0067_0b90, created);
    set_answer(e, 0x005d_43c0, 0x0e00_0044);
    w
}

/// The packages' target: an actor whose process is at level 2, for which `008a8060` starts no
/// package.
fn target_actor(e: &mut Engine) -> u32 {
    let target = object(e, 0x80);
    let process = object(e, 0x40);
    e.mem.set_u32(process + 0x28, 2);
    e.mem.set_u32(target + 0x68, process);
    target
}

const TARGET_PACKAGE_INPUTS: [Input; 5] = [
    Input::Of(&[0, 1]),
    Input::Flag,
    Input::Of(&[0, 1]),
    Input::Flag,
    Input::Flag,
];

#[test]
fn character_target_packages() {
    Diff::new(entry!(0x008d_2a80, character::start_package_0x26(Ptr, Ptr)))
        .packages()
        .inputs(&TARGET_PACKAGE_INPUTS)
        .setup(|e, case| {
            let w = target_package_world(e, case);
            vec![w.actor, target_actor(e)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_2db0,
        character::start_package_0x25(Ptr, Ptr, u32, u32, u8)
    ))
    .packages()
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Flag,
        Input::Of(&[0, 1]),
        Input::Flag,
        Input::Flag,
        Input::Of(&[1, 0xff, 0x100]),
    ])
    .setup(|e, case| {
        let w = target_package_world(e, case);
        vec![w.actor, target_actor(e), 0x1111, 0x2222, case.word(5)]
    })
    .run()
    .assert_same();
}

const OLD_BIPED: u32 = 0x1111_0000;
const NEW_BIPED: u32 = 0x2222_0000;

#[test]
fn character_biped_trespassing_and_forwarders() {
    Diff::new(entry!(0x008d_29b0, character::set_biped(Ptr, Ptr)))
        .in_world()
        .inputs(&[
            Input::Of(&[0, OLD_BIPED, NEW_BIPED]),
            Input::Of(&[NEW_BIPED, 0]),
            Input::Flag,
        ])
        .setup(|e, case| {
            let w = world(e);
            e.mem.set_u32(w.actor + 0x1b4, case.word(0));
            if case.word(2) != 0 {
                e.mem.set_u32(PLAYER, w.actor);
            }
            vec![w.actor, case.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_2a40, character::update_trespassing(Ptr)))
        .in_world()
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 0x100])])
        .setup(|e, case| {
            let w = world(e);
            e.mem.set_u32(w.actor + 0x40, case.word(0) * 0x0e00_0000);
            set_answer(e, 0x0054_6da0, case.word(1));
            vec![w.actor]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_32b0, character::forward_8a9020(Ptr, u32) -> u16))
        .apart()
        .inputs(&[Input::Of(&[0x1234_5678, 0xffff, 0])])
        .setup(|e, case| {
            let w = world_apart(e);
            set_answer(e, 0x008a_9020, case.word(0));
            vec![w.actor, 7]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_32f0, character::forward_8a9380(Ptr, u32)))
        .apart()
        .inputs(&[Input::Of(&[0, u32::MAX])])
        .setup(|e, case| vec![world_apart(e).actor, case.word(0)])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_3310,
        character::forward_8a9940(Ptr, u32, u32)
    ))
    .apart()
    .inputs(&[Input::Of(&[0, u32::MAX]), Input::Of(&[3])])
    .setup(|e, case| vec![world_apart(e).actor, case.word(0), case.word(1)])
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_3330, character::forward_8aa210(Ptr, u32)))
        .apart()
        .inputs(&[Input::Flag, Input::Of(&[0, 0x100])])
        .setup(|e, case| {
            let w = world_apart(e);
            set_answer(e, 0x0055_f5b0, case.word(1) | case.word(0));
            vec![w.actor, 5]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_3380,
        character::forward_8aa4c0(Ptr, u32, u32)
    ))
    .apart()
    .inputs(&[Input::Of(&[0, u32::MAX]), Input::Of(&[9])])
    .setup(|e, case| vec![world_apart(e).actor, case.word(0), case.word(1)])
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_34b0, character::forward_8abc40(Ptr, u32)))
        .apart()
        .inputs(&[Input::Of(&[0, u32::MAX])])
        .setup(|e, case| vec![world_apart(e).actor, case.word(0)])
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_34d0, character::forward_8abfe0(Ptr, u32)))
        .apart()
        .inputs(&[Input::Of(&[0, u32::MAX])])
        .setup(|e, case| vec![world_apart(e).actor, case.word(0)])
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_34f0, character::reset(Ptr, u32)))
        .apart()
        .inputs(&[Input::Of(&[0, 9])])
        .setup(|e, case| vec![world_apart(e).actor, case.word(0)])
        .run()
        .assert_same();
}

#[test]
fn character_save_and_load_the_flag_bytes() {
    Diff::new(entry!(0x008d_33a0, character::save_game(Ptr, Ptr)))
        .apart()
        .setup(|e, _| {
            let w = world_apart(e);
            vec![w.actor, w.buffer]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_33f0, character::load_game(Ptr, Ptr)))
        .apart()
        .inputs(&[Input::Of(&[8, 9, 0x108]), Input::Of(&[0x0102_0304, 0])])
        .setup(|e, case| {
            let w = world_apart(e);
            slot(e, w.buffer, 0, case.word(0));
            e.mem.set_u32(TABLE + 0x808, case.word(1));
            vec![w.actor, w.buffer]
        })
        .run()
        .assert_same();
}

/// The update's world: who the player is (`0` another actor; `1` this one in third person; `2`
/// this one in first person), the base form, the process, the face objects (`0` there; `1` all
/// made, `004ade00` answering the third face; `2` all missing and none made), the first's flag 2,
/// what is frozen (`0` nothing; `1` the third face's type; `2` the second face), the controllers'
/// class test and their value.
fn update_world(e: &mut Engine, case: &Case) -> World {
    let w = world(e);
    match case.word(0) {
        0 => {}
        player => {
            e.mem.set_u32(PLAYER, w.actor);
            set_answer(e, 0x004e_af60, u32::from(player == 1));
        }
    }
    slot(e, w.actor, 0x1d0, case.word(1) * 0x0e00_1d00);
    if case.word(2) == 0 {
        e.mem.set_u32(w.actor + 0x68, 0);
    }
    let (b, made) = match case.word(3) {
        0 => {
            slot(e, w.process, 0x790, w.face_a);
            slot(e, w.process, 0x798, w.face_b);
            slot(e, w.process, 0x7a0, w.face_c);
            (w.face_b, 0)
        }
        1 => (w.face_c, w.face_c),
        _ => (0, 0),
    };
    set_answer(e, 0x004a_de00, made);
    set_answer(e, 0x004f_0140, case.word(4));
    let frozen = [0xdead_beef, FACE_TYPE, b][case.word(5) as usize];
    e.mem.set_u32(FROZEN, frozen);
    set_answer(e, 0x0045_bad0, case.word(6));
    set_answer(e, 0x0050_8100, case.word(7));
    w
}

#[test]
fn character_update_hands_the_named_values_to_the_face() {
    Diff::new(entry!(0x008d_3550, character::update(Ptr, f32)))
        .in_world()
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Flag,
            Input::Flag,
            Input::Of(&[0, 1, 2]),
            Input::Flag,
            Input::Of(&[0, 1, 2]),
            Input::Flag,
            Input::Of(&[0x3fa0_0000, 0xbf00_0000, 0, 0x7fc0_0000]),
            // The step: a signalling NaN reaches `Actor`'s update quiet.
            Input::Of(&[0x3f00_0000, 0x7f80_0001]),
        ])
        .max_cases(24)
        .setup(|e, case| vec![update_world(e, case).actor, case.word(8)])
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_3ed0, character::controller_count(Ptr) -> u32))
        .in_world()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let w = world(e);
            if case.word(0) == 0 {
                e.mem.set_u32(w.controllers + 0x38, 0);
            }
            vec![w.controllers]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_3f10, character::controller_entry(Ptr, u32) -> Ptr))
        .in_world()
        .inputs(&[Input::Of(&[0, 1, PAST_THE_END, u32::MAX])])
        .setup(|e, case| vec![world(e).controllers, case.word(0)])
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_3f40, character::array_element(Ptr, u32) -> Ptr))
        .in_world()
        .inputs(&[Input::Of(&[0, 2, PAST_THE_END, 0x1000_0001])])
        .setup(|e, case| {
            let w = world(e);
            vec![e.mem.u32(w.controllers + 0x38), case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_3f70, character::animation_word_a() -> u32))
        .in_world()
        .setup(|e, _| {
            world(e);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_3f80, character::animation_word_b() -> u32))
        .in_world()
        .setup(|e, _| {
            world(e);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_3f90, character::animation_word_c() -> u32))
        .in_world()
        .setup(|e, _| {
            world(e);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn character_reset_3d_queues_or_runs_through_the_process() {
    Diff::new(entry!(0x008d_3fa0, character::reset_3d(Ptr)))
        .in_world()
        .inputs(&[
            Input::Flag,
            Input::Of(&[0, 2]),
            Input::Flag,
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            let w = world(e);
            set_answer(e, 0x0043_fcd0, case.word(0) * 0x0e00_3d00);
            e.mem.set_i32(GATE, case.word(1) as i32);
            if case.word(2) != 0 {
                e.mem.set_u32(PLAYER, w.actor);
            }
            let pipboy = sibling(e, w.face_a, 0x40);
            set_answer(e, 0x0070_5990, pipboy);
            e.mem.set_u32(w.process + 0x28, case.word(3));
            vec![w.actor]
        })
        .run()
        .assert_same();
}
