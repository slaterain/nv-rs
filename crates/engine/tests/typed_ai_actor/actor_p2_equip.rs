//! `actor_p2_equip` (batch ai-004): the equip and furniture functions of `fallout/ai/actor.cpp`
//! part 2 against their translations.
//!
//! The world of a case word: an actor (its own vtable of stand-in slots, each answering the
//! object's word for it), its process, the player (the actor itself or another), the item (a form
//! with slots, its type the case's low byte), its extra list, the actor's own list, the biped data
//! with an occupant in slot 0, a held entry with its worn list, a furniture reference and its
//! marker. The case's bits pick the stand-ins' answers (each named below). Every callee that is
//! no AI member is a stand-in answering its word; the speed flags' clear (`00884f80`), the AI
//! family's members (but [`SIBLING_STAND_INS`] in the tests that leave the family unnamed), the
//! form type, the leaves and the trivial bodies run as the translations on both sides. A case with [`SEAMS`] puts a handler at each of the six seams (the hooks' users and
//! JIP's fixes bit on): with [`TAKES`] each answers [`SEAM_WORD`]'s word, else passes; JIP's
//! `LockEquipment` seam takes the call only when the item is not held, so a held item reaches the
//! three `AddWornItem` seams.

use engine_core::extend::{jip_patches, Hook, Owner, SiteSlot};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::ai::{actor_p2_equip, AI};

const VT_FN: u32 = 0x00ff_4000;
const VT_SLOTS: u32 = 0x800;
/// The stand-ins' answers (one word a tag) and the seams' answer.
const ANSWERS: u32 = 0x0300_0000;
const SEAM_WORD: u32 = ANSWERS + 0xffc;
const LOCK_WORD: u32 = ANSWERS + 0xff8;
const PLAYER: u32 = 0x011d_ea3c;

/// The case word: the item's form type in the low byte, then these.
const MANY: u32 = 1 << 7;
const IS_PLAYER: u32 = 1 << 8;
const NO_PROCESS: u32 = 1 << 9;
const EXTRA: u32 = 1 << 10;
const SEAMS: u32 = 1 << 11;
const TAKES: u32 = 1 << 12;
const FLAG_C: u32 = 1 << 15;
/// In menu mode (and the actor's slot 0x22c, the third-person byte).
const A_MENU: u32 = 1 << 16;
/// The save/load object's flag 2 (and the player sleeping, a default object the potion).
const A_SAVE: u32 = 1 << 17;
/// The item's extra list cannot be worn or taken off.
const A_REFUSE: u32 = 1 << 18;
/// The item's extra list is worn.
const A_WORN: u32 = 1 << 19;
/// The actor holds the item (count 3) and the process holds an entry.
const A_HELD: u32 = 1 << 20;
/// The item's health above 0.
const A_HEALTH: u32 = 1 << 21;
/// The use tests answer yes (can use, read, drink, flag tests, slot 0x360, state 7, mod kind 2).
const A_USE: u32 = 1 << 22;
/// The potion tests answer yes (poison, food, water), the ammo's group is 11, the health a NaN.
const A_POISON: u32 = 1 << 23;
/// The process's level 2.
const A_LEVEL: u32 = 1 << 24;
/// The furniture can be sat on and its animation is ready.
const A_SITS: u32 = 1 << 25;
/// A sound is playing, the refraction is on, the leaving group's type is 0.
const A_PLAYING: u32 = 1 << 26;
/// The player's power armour training byte.
const A_TRAINED: u32 = 1 << 27;
/// The biped model fills slots 0 and 6, and slot 0's occupant is worn.
const A_SLOTS: u32 = 1 << 28;
/// The worn lists cannot be taken off, the item's slot 0x94 answers yes, the actor is off furniture.
const A_BLOCK: u32 = 1 << 29;
/// The stand-ins answering an object answer none.
const A_NONE: u32 = 1 << 30;
/// No item.
const NO_ITEM: u32 = 1 << 31;

/// The stand-ins' tags (their answer at `ANSWERS + 4 * tag`).
const T_MENU: u32 = 1;
const T_SAVE: u32 = 2;
const T_LIST_OF: u32 = 3;
const T_ITEM_COUNT: u32 = 4;
const T_BIPED: u32 = 5;
const T_HEALTH_DATA: u32 = 6;
const T_FORM_HEALTH: u32 = 7;
const T_USE: u32 = 8;
const T_POISON: u32 = 9;
const T_GROUP: u32 = 10;
const T_NEW: u32 = 11;
const T_BOOK_SKILL: u32 = 12;
const T_DEFAULT: u32 = 13;
const T_PIPBOY: u32 = 14;
const T_SOUND: u32 = 15;
const T_SITS: u32 = 16;
const T_TYPE: u32 = 17;
const T_PLAYING: u32 = 18;
const T_BIPED_DATA: u32 = 19;
const T_CHANGES: u32 = 20;
const T_WORN_ITEM: u32 = 21;
const T_MOD_KIND: u32 = 22;
const T_ENCHANTING: u32 = 23;
const T_PROPERTY: u32 = 24;
const T_ONE: u32 = 25;
const T_ZERO: u32 = 26;
const T_FACE: u32 = 27;
const T_ANIMATION: u32 = 28;
const T_GROUP_WORD: u32 = 29;
const T_NAME: u32 = 30;
const T_MESSAGE: u32 = 31;
const T_CLIPS: u32 = 32;
const T_SIX: u32 = 33;
const T_TWO: u32 = 34;
const T_MARKER_ANGLE: u32 = 35;
const T_SCALE: u32 = 36;
const T_HEIGHT: u32 = 37;

/// The stand-ins outside the AI family's members, as (address, tag).
const STAND_INS: &[(u32, u32)] = &[
    (0x0070_2360, T_MENU),
    (0x0042_ce10, T_SAVE),
    (0x0040_3df0, T_MESSAGE),
    (0x004c_69f0, T_MESSAGE),
    (0x0070_52f0, T_ZERO),
    (0x005a_c750, T_ZERO),
    (0x005d_43c0, T_LIST_OF),
    (0x0048_0d10, T_ONE),
    (0x004b_f220, T_CHANGES),
    (0x004c_8f30, T_ITEM_COUNT),
    (0x0048_0db0, T_BIPED),
    (0x0041_0220, T_HEALTH_DATA),
    (0x0048_73d0, T_FORM_HEALTH),
    (0x004c_0bf0, T_USE),
    (0x0096_27f0, T_ZERO),
    (0x0094_62c0, T_ZERO),
    (0x0044_6390, T_GROUP),
    (0x004b_da70, T_ONE),
    (0x004f_e160, T_SIX),
    (0x004a_8f20, T_CLIPS),
    (0x0057_0f60, T_USE),
    (0x008c_e180, T_ZERO),
    (0x0040_1000, T_NEW),
    (0x004b_c550, T_NEW),
    (0x0051_4fd0, T_BOOK_SKILL),
    (0x0051_5040, T_USE),
    (0x0040_30b0, T_POISON),
    (0x004d_5c60, T_ZERO),
    (0x0058_db10, T_DEFAULT),
    (0x0040_36d0, T_POISON),
    (0x0040_5da0, T_POISON),
    (0x005f_5950, T_ZERO),
    (0x0095_e6f0, T_ZERO),
    (0x0080_f7d0, T_USE),
    (0x0095_ea30, T_ZERO),
    (0x0070_5990, T_PIPBOY),
    (0x007f_a990, T_ZERO),
    (0x0046_16c0, T_SOUND),
    (0x0041_a250, T_ZERO),
    (0x004e_af60, T_MENU),
    (0x005c_4210, T_ZERO),
    (0x0050_93f0, T_SITS),
    (0x0050_9420, T_USE),
    (0x0050_94b0, T_TWO),
    (0x0050_9920, T_ZERO),
    (0x004a_0c90, T_ZERO),
    (0x0056_8020, T_ZERO),
    (0x0056_20e0, T_ZERO),
    (0x0049_6080, T_ZERO),
    (0x0095_0a60, T_ANIMATION),
    (0x0055_d520, T_NAME),
    (0x005b_5e40, T_ZERO),
    (0x0049_74a0, T_ZERO),
    (0x0049_94f0, T_ZERO),
    (0x005f_2440, T_TYPE),
    (0x0049_4740, T_ZERO),
    (0x0082_48e0, T_ZERO),
    (0x0082_3c40, T_ZERO),
    (0x0095_eb10, T_ZERO),
    (0x0041_89c0, T_ZERO),
    (0x0041_a3e0, T_ZERO),
    (0x0041_8a00, T_ZERO),
    (0x0041_a540, T_ZERO),
    (0x00ad_8930, T_PLAYING),
    (0x00ad_8da0, T_ZERO),
    (0x00ad_8d10, T_ZERO),
    (0x0095_0b00, T_BIPED_DATA),
    (0x0041_8520, T_CHANGES),
    (0x004c_8c10, T_WORN_ITEM),
    (0x004a_aff0, T_ZERO),
    (0x0044_59e0, T_ZERO),
    (0x004b_d880, T_MOD_KIND),
    (0x0041_8c00, T_POISON),
    (0x004b_ffe0, T_ZERO),
    (0x0060_61b0, T_ZERO),
    (0x004b_e330, T_ENCHANTING),
    (0x0040_a420, T_ZERO),
    (0x0040_b800, T_ZERO),
    (0x005b_9b00, T_PLAYING),
    (0x0042_2820, T_PROPERTY),
    (0x004c_0cf0, T_ONE),
];

/// The stand-ins at addresses of the claim's other pieces' members (`actor_magic.rs`, `actor_p3.rs`
/// on) and one callee outside the family: a test with them does not name the AI family.
const SIBLING_STAND_INS: &[(u32, u32)] = &[
    (0x008b_be00, T_ZERO),
    (0x008a_cba0, T_ZERO),
    (0x008c_1940, T_ZERO),
    (0x008c_17c0, T_ZERO),
    (0x008c_1de0, T_ZERO),
    (0x008a_ded0, T_ZERO),
    (0x008c_1f80, T_USE),
    (0x008c_2630, T_ZERO),
    (0x0093_3150, T_ZERO),
    (0x0093_1d30, T_ZERO),
    (0x008a_dcb0, T_FACE),
    (0x0089_7910, T_GROUP_WORD),
    (0x0093_1fb0, T_ZERO),
    (0x008b_0b00, T_ZERO),
    (0x008c_51c0, T_ONE),
    (0x0089_4940, T_ZERO),
];

/// The AI family's `typed_call!`s these tests leave by address where the family is not named: this
/// piece's own and the family's others (their stand-ins above, or the translations).
const AI_BY_ADDRESS: &[u32] = &[
    0x0088_c830,
    0x0088_d2d0,
    0x0088_d7d0,
    0x0088_db20,
    0x0088_e0f0,
    0x0088_e110,
    0x0089_4cc0,
    0x0093_06d0,
    0x0094_df60,
    0x0088_4f80,
    0x008a_cba0,
    0x008a_ded0,
    0x008b_be00,
    0x008c_1de0,
    0x008c_2630,
    0x008b_0b00,
    0x008c_51c0,
    0x008a_dcb0,
    0x0093_1d30,
    0x0089_7910,
    0x0093_1fb0,
    0x0093_3150,
];

/// The other families' `typed_call!`s these tests leave by address (their stand-ins above, or the
/// translations).
const BY_ADDRESS: &[u32] = &[
    0x0040_3df0,
    0x0042_ce10,
    0x004c_8f30,
    0x0041_8ab0,
    0x0041_0220,
    0x0047_c850,
    0x0041_8520,
    0x00ec_43fb,
    0x0041_8c00,
    0x0042_2820,
    0x0082_48e0,
    0x0082_3c40,
    0x0048_3710,
    0x0040_30b0,
    0x0040_36d0,
    0x0040_5da0,
    0x0041_a250,
    0x0041_89c0,
    0x0041_a3e0,
    0x0041_8a00,
    0x0041_a540,
    0x004e_af60,
    0x004b_4500,
    0x0043_9e90,
    0x0095_0a60,
    0x005f_2440,
];

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn answer_of(e: &Engine, tag: u32) -> u32 {
    e.mem.u32(ANSWERS + 4 * tag)
}

fn set_answer(e: &mut Engine, tag: u32, word: u32) {
    e.mem.set_u32(ANSWERS + 4 * tag, word);
}

/// A stand-in answering its tag's word.
fn answer<const TAG: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    ret(answer_of(e, TAG))
}

/// A stand-in answering its tag's word as a float in `ST0`.
fn float<const TAG: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    Ret {
        st0: f64::from(f32::from_bits(answer_of(e, TAG))),
        ..Ret::default()
    }
}

/// A slot's stand-in: answers the object's word for it.
fn slot<const SLOT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    let vt = e.mem.u32(a[0]);
    ret(e.mem.u32(vt + VT_SLOTS + SLOT))
}

/// A seam's handler: [`SEAM_WORD`]'s word, or none for `u32::MAX`.
fn seam(e: &mut Engine, _: &[u32]) -> Option<u32> {
    Some(e.mem.u32(SEAM_WORD)).filter(|w| *w != u32::MAX)
}

/// `LockEquipment`'s handler: [`LOCK_WORD`]'s word, or none for `u32::MAX`.
fn lock(e: &mut Engine, _: &[u32]) -> Option<u32> {
    Some(e.mem.u32(LOCK_WORD)).filter(|w| *w != u32::MAX)
}

/// An object of `size` bytes with its own vtable of stand-in slots answering 0.
fn object(e: &mut Engine, size: u32) -> u32 {
    let vt = e.mem.alloc(2 * VT_SLOTS);
    for at in (0..VT_SLOTS).step_by(4) {
        e.mem.set_u32(vt + at, VT_FN + at);
    }
    let o = e.mem.alloc(size);
    e.mem.set_u32(o, vt);
    o
}

fn set_slot(e: &mut Engine, object: u32, slot: u32, word: u32) {
    let vt = e.mem.u32(object);
    e.mem.set_u32(vt + VT_SLOTS + slot, word);
}

/// The stand-ins, the exe's pages and the slots; with `siblings`, [`SIBLING_STAND_INS`].
fn stand_ins(e: &mut Engine, siblings: bool) {
    e.map(ANSWERS, 0x1000);
    e.map(0, 0x1000);
    for page in [
        0x0101_2000,
        0x0101_6000,
        0x011c_3000,
        0x011d_d000,
        0x011d_e000,
    ] {
        e.map(page, 0x1000);
    }
    macro_rules! tagged {
        ($($t:ident)*) => {
            for &(addr, tag) in STAND_INS
                .iter()
                .chain(if siblings { SIBLING_STAND_INS } else { &[] })
            {
                $( if tag == $t { e.register(addr, answer::<$t>); } )*
            }
        };
    }
    tagged!(T_MENU T_SAVE T_LIST_OF T_ITEM_COUNT T_BIPED T_HEALTH_DATA T_FORM_HEALTH T_USE
        T_POISON T_GROUP T_NEW T_BOOK_SKILL T_DEFAULT T_PIPBOY T_SOUND T_SITS T_TYPE T_PLAYING
        T_BIPED_DATA T_CHANGES T_WORN_ITEM T_MOD_KIND T_ENCHANTING T_PROPERTY T_ONE T_ZERO T_FACE
        T_ANIMATION T_GROUP_WORD T_NAME T_MESSAGE T_CLIPS T_SIX T_TWO);
    e.register(0x0056_8650, float::<T_MARKER_ANGLE>);
    e.register(0x0056_7400, float::<T_SCALE>);
    e.register(0x0050_99c0, float::<T_HEIGHT>);
    // The dynamic cast answers the object it is given.
    e.register(0x00ec_43fb, |_, a| ret(a[0]));
    // The worn test (`00418ab0`) and the can-not-wear test (`00418b10`): the list's bytes +0x11
    // and +0x10.
    e.register(0x0041_8ab0, |e, a| ret(u32::from(e.mem.u8(a[0] + 0x11))));
    e.register(0x0041_8b10, |e, a| ret(u32::from(e.mem.u8(a[0] + 0x10))));
    // Whether the biped model fills a slot (`00480af0`): the slot's bit of its word +0x10.
    e.register(0x0048_0af0, |e, a| {
        ret((e.mem.u32(a[0] + 0x10) >> (a[1] & 31)) & 1)
    });
    macro_rules! slots {
        ($($s:literal)*) => { $( e.register(VT_FN + $s, slot::<$s>); )* };
    }
    slots!(0x84 0x94 0xd8 0x148 0x14c 0x168 0x178 0x17c 0x1e4 0x1e8 0x218 0x22c 0x284 0x28c
        0x2a8 0x2c4 0x360 0x384 0x390 0x3c4 0x3e4 0x3ec 0x428 0x458 0x4bc 0x4c0 0x4d8 0x614
        0x71c);
}

/// The objects of a case's world.
struct World {
    actor: u32,
    item: u32,
    list: u32,
    furniture: u32,
    marker: u32,
}

fn bit(case: u32, flag: u32) -> u32 {
    u32::from(case & flag != 0)
}

/// A world of `case` (see the module's doc); with `siblings`, [`SIBLING_STAND_INS`].
fn world(e: &mut Engine, case: u32, siblings: bool) -> World {
    stand_ins(e, siblings);
    let none = case & A_NONE != 0;
    let actor = object(e, 0x900);
    let process = object(e, 0x200);
    let player = if case & IS_PLAYER != 0 {
        actor
    } else {
        object(e, 0x900)
    };
    e.mem.set_u32(PLAYER, player);
    let base = e.mem.alloc(0x40);
    e.mem.set_u32(actor + 0x20, base);
    if case & NO_PROCESS == 0 {
        e.mem.set_u32(actor + 0x68, process);
    }
    e.mem
        .set_u32(process + 0x28, if case & A_LEVEL != 0 { 2 } else { 1 });
    e.mem.set_u8(player + 0x7c7, bit(case, A_TRAINED) as u8);
    e.mem.set_u32(player + 0x654, bit(case, A_SAVE));
    let save_load = e.mem.alloc(0x300);
    e.mem.set_u32(0x011d_df38, save_load);
    for global in [0x011d_e45c, 0x011c_3f2c] {
        let held = e.mem.alloc(0x10);
        e.mem.set_u32(global, held);
    }
    e.mem.set_f64(0x0101_2060, 0.0);
    e.mem.set_f32(0x0101_62c0, 2.0);
    // The item and its extra list.
    let item = if case & NO_ITEM != 0 {
        0
    } else {
        object(e, 0x100)
    };
    if item != 0 {
        e.mem.set_u8(item + 4, (case & 0x7f) as u8);
        set_slot(e, item, 0x94, bit(case, A_BLOCK));
    }
    let list = if case & EXTRA != 0 {
        e.mem.alloc(0x20)
    } else {
        0
    };
    if list != 0 {
        e.mem.set_u8(list + 0x10, bit(case, A_REFUSE) as u8);
        e.mem.set_u8(list + 0x11, bit(case, A_WORN) as u8);
    }
    let own_list = e.mem.alloc(0x20);
    // A worn entry: its word 0 points at a word holding its list (one that cannot be taken off
    // with `A_BLOCK`); its form at +8 (the item with `A_SAVE`, else a weapon).
    let worn_entry = |e: &mut Engine| {
        let worn_list = e.mem.alloc(0x20);
        e.mem.set_u8(worn_list + 0x10, bit(case, A_BLOCK) as u8);
        let holder = e.mem.alloc(4);
        e.mem.set_u32(holder, worn_list);
        let form = if case & A_SAVE != 0 && item != 0 {
            item
        } else {
            let weapon = object(e, 0x40);
            e.mem.set_u8(weapon + 4, 0x28);
            weapon
        };
        let entry = e.mem.alloc(0x10);
        e.mem.set_u32(entry, holder);
        e.mem.set_u32(entry + 8, form);
        entry
    };
    let held = if case & A_HELD != 0 { worn_entry(e) } else { 0 };
    let worn = if case & A_SLOTS != 0 {
        worn_entry(e)
    } else {
        0
    };
    // The biped model (slots 0 and 6 with `A_SLOTS`) and the biped data, slot 0's occupant an
    // armor filling slot 0.
    let biped = e.mem.alloc(0x20);
    e.mem
        .set_u32(biped + 0x10, if case & A_SLOTS != 0 { 0x41 } else { 0 });
    let biped_data = e.mem.alloc(0x200);
    let occupant = object(e, 0x40);
    e.mem.set_u8(occupant + 4, 0x18);
    e.mem.set_u32(occupant + 0x10, 1);
    e.mem.set_u32(biped_data + 0x2c, occupant);
    // The health data, the refraction property (a signalling NaN) and the sound.
    let health = e.mem.alloc(0x10);
    let value: f32 = if case & A_HEALTH != 0 {
        0.75
    } else if case & A_POISON != 0 {
        f32::NAN
    } else {
        0.0
    };
    e.mem.set_f32(health + 0xc, value);
    let property = e.mem.alloc(0x10);
    e.mem.set_u32(property + 0xc, 0x7f80_0001);
    let sound = e.mem.alloc(0x10);
    e.mem.set_u32(sound + 0xc, 0x77);
    // The furniture and its marker (a point, the angle at +0xc, the number at +0xe).
    let furniture = e.mem.alloc(0x40);
    let furniture_base = e.mem.alloc(0x40);
    e.mem.set_u32(furniture + 0x20, furniture_base);
    let marker = e.mem.alloc(0x10);
    for (i, v) in [1.0f32, 2.5, -3.0].iter().enumerate() {
        e.mem.set_f32(marker + 4 * i as u32, *v);
    }
    e.mem.set_u16(marker + 0xc, 1500);
    e.mem.set_u8(marker + 0xe, 2);
    // The stand-ins' answers.
    let maybe = |e: &mut Engine, size: u32| if none { 0 } else { e.mem.alloc(size) };
    let answers = [
        (T_MENU, bit(case, A_MENU)),
        (T_SAVE, bit(case, A_SAVE)),
        (T_LIST_OF, own_list),
        (T_ITEM_COUNT, if case & A_HELD != 0 { 3 } else { 0 }),
        (T_BIPED, if none { 0 } else { biped }),
        (T_HEALTH_DATA, if list != 0 { health } else { 0 }),
        (T_FORM_HEALTH, if case & A_HEALTH != 0 { 100 } else { 0 }),
        (T_USE, bit(case, A_USE)),
        (T_POISON, bit(case, A_POISON)),
        (T_GROUP, if case & A_POISON != 0 { 11 } else { 0 }),
        (T_BOOK_SKILL, if case & A_USE != 0 { 3 } else { u32::MAX }),
        (T_DEFAULT, if case & A_SAVE != 0 { item } else { 0 }),
        (T_SOUND, if none { 0 } else { sound }),
        (T_SITS, bit(case, A_SITS)),
        (T_TYPE, u32::from(case & A_PLAYING == 0)),
        (T_PLAYING, bit(case, A_PLAYING)),
        (T_BIPED_DATA, biped_data),
        (T_WORN_ITEM, worn),
        (T_MOD_KIND, if case & A_USE != 0 { 2 } else { 0 }),
        (T_ENCHANTING, if none { 0 } else { 0x6000 }),
        (T_PROPERTY, property),
        (T_ONE, 1),
        (T_GROUP_WORD, 0x0001_0045),
        (T_NAME, 0x1234),
        (T_MESSAGE, 0x5151),
        (T_CLIPS, 12),
        (T_SIX, 6),
        (T_TWO, 2),
        (T_MARKER_ANGLE, 1.5f32.to_bits()),
        (T_SCALE, 1.0f32.to_bits()),
        (T_HEIGHT, 0.25f32.to_bits()),
    ];
    for (tag, word) in answers {
        set_answer(e, tag, word);
    }
    for tag in [T_NEW, T_PIPBOY, T_CHANGES, T_FACE, T_ANIMATION] {
        let made = maybe(e, 0x40);
        set_answer(e, tag, made);
    }
    let face = answer_of(e, T_FACE);
    if face != 0 {
        let with_slots = object(e, 0x20);
        set_answer(e, T_FACE, with_slots);
    }
    // The slots' answers.
    let animation = maybe(e, 0x40);
    set_slot(e, actor, 0x1e4, animation);
    set_slot(e, actor, 0x1e8, biped_data);
    set_slot(e, actor, 0x218, bit(case, A_USE));
    set_slot(e, actor, 0x22c, bit(case, A_MENU));
    set_slot(e, actor, 0x360, bit(case, A_USE));
    set_slot(e, process, 0x148, held);
    set_slot(e, process, 0x14c, held);
    set_slot(e, process, 0x3e4, if case & A_USE != 0 { 7 } else { 0 });
    set_slot(e, process, 0x4bc, u32::from(case & A_BLOCK == 0));
    set_slot(e, process, 0x4d8, bit(case, A_SITS));
    let controller = maybe(e, 0x10);
    set_slot(e, process, 0x28c, controller);
    // The seams.
    if case & SEAMS != 0 {
        e.set_hook_users(Hook::EquipAidItem, 1);
        e.set_hook_users(Hook::LockEquipment, 1);
        e.set_jip_patches(jip_patches::FIXES);
        e.on_site(SiteSlot::new(Owner::Jip, 0x0088_c87a), lock);
        for slot in [
            SiteSlot::new(Owner::Jip, 0x0088_c74e),
            SiteSlot::new(Owner::Nvse, 0x0088_caeb),
            SiteSlot::new(Owner::Nvse, 0x0088_cb97),
            SiteSlot::new(Owner::Nvse, 0x0088_cd11),
            SiteSlot::new(Owner::Jip, 0x0088_dcdc),
        ] {
            e.on_site(slot, seam);
        }
    }
    let word = if case & TAKES != 0 {
        bit(case, A_USE)
    } else {
        u32::MAX
    };
    e.mem.set_u32(SEAM_WORD, word);
    let locked = if case & A_HELD == 0 { word } else { u32::MAX };
    e.mem.set_u32(LOCK_WORD, locked);
    World {
        actor,
        item,
        list,
        furniture,
        marker,
    }
}

/// The equip functions' seven words: the actor, the item, the count (2 with [`MANY`], else 0),
/// the extra list and the flags (`flag_a` 0, `flag_b` 0, `flag_c` with [`FLAG_C`]).
fn equip_words(w: &World, case: u32) -> Vec<u32> {
    let count = if case & MANY != 0 { 2 } else { 0 };
    vec![w.actor, w.item, count, w.list, 0, 0, bit(case, FLAG_C)]
}

trait OnWorld {
    /// The setup every Diff here shares: the world of the case word, outside the AI family (the
    /// [`SIBLING_STAND_INS`] in), one control word unless `floats`.
    fn on_world(
        self,
        cases: &'static [u32],
        floats: bool,
        words: fn(&World, u32) -> Vec<u32>,
    ) -> Diff;
    /// The queues' setup: the world of the case word in the AI family, one control word.
    fn queued(self, cases: &'static [u32]) -> Diff;
}

impl OnWorld for Diff {
    fn on_world(
        self,
        cases: &'static [u32],
        floats: bool,
        words: fn(&World, u32) -> Vec<u32>,
    ) -> Diff {
        let d = self
            .family(&leaf::LEAVES)
            .goes_by_address(AI_BY_ADDRESS)
            .goes_by_address(BY_ADDRESS)
            .inputs(&[Input::Of(cases)])
            .max_cases(cases.len())
            .setup(move |e, case| {
                let w = world(e, case.word(0), true);
                words(&w, case.word(0))
            });
        if floats {
            d
        } else {
            d.control_words(&[MAIN_THREAD])
        }
    }

    fn queued(self, cases: &'static [u32]) -> Diff {
        self.family(&AI)
            .family(&leaf::LEAVES)
            .goes_by_address(BY_ADDRESS)
            .control_words(&[MAIN_THREAD])
            .inputs(&[Input::Of(cases)])
            .max_cases(cases.len())
            .setup(|e, case| {
                let w = world(e, case.word(0), false);
                equip_words(&w, case.word(0))
            })
    }
}

const SMALL: [u32; 3] = [0, 1, 0xff];
const SLOTS: [u32; 3] = [0, 3, 0x13];

#[test]
fn actor_p2_equip_reads_the_training_byte_and_a_biped_slot() {
    Diff::new(entry!(
        0x0088_d2d0,
        actor_p2_equip::power_armor_training(Ptr) -> u8
    ))
    .family(&AI)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&SMALL)])
    .setup(|e, case| {
        let o = e.mem.alloc(0x800);
        e.mem.set_u8(o + 0x7c7, case.word(0) as u8);
        vec![o]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_e0f0,
        actor_p2_equip::biped_slot_entry(Ptr, u32) -> u32
    ))
    .family(&AI)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&SLOTS)])
    .setup(|e, case| {
        let o = e.mem.alloc(0x200);
        for slot in 0..0x14 {
            e.mem.set_u32(o + 0x2c + 16 * slot, 0x100 + slot);
        }
        vec![o, case.word(0)]
    })
    .run()
    .assert_same();
}

/// The queues' cases: queued, or equipped at once for each reason, the aid items with JIP's
/// `EquipAidItem` seam off and on; the items equipped at once are not held, so `EquipObject`
/// ends early and no [`SIBLING_STAND_INS`] member is reached.
const QUEUE_EQUIP: [u32; 10] = [
    0x18,
    0x18 | NO_PROCESS,
    0x28 | A_LEVEL,
    0x29 | IS_PLAYER | A_MENU,
    0x33 | A_SAVE,
    0x33 | IS_PLAYER,
    0x19,
    0x1d | SEAMS,
    0x2f | SEAMS | TAKES,
    0x10,
];
const QUEUE_UN_EQUIP: [u32; 6] = [
    0x18,
    0x18 | IS_PLAYER,
    0x18 | A_LEVEL,
    0x18 | IS_PLAYER | A_MENU,
    0x10 | IS_PLAYER | A_MENU,
    0x10 | NO_PROCESS,
];

#[test]
fn actor_p2_equip_queues_or_equips_at_once() {
    Diff::new(entry!(
        0x0088_c650,
        actor_p2_equip::queue_equip_object(Ptr, Ptr, i32, Ptr, u8, u8, u8)
    ))
    .queued(&QUEUE_EQUIP)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_c790,
        actor_p2_equip::queue_un_equip_object(Ptr, Ptr, i32, Ptr, u8, u8, u8)
    ))
    .queued(&QUEUE_UN_EQUIP)
    .run()
    .assert_same();
}

/// `EquipObject`'s cases, by form type: the locked equipment and the restricted ammo; armor's
/// power armour, cannot-wear and worn refusals, the broken, NaN and good health, the use test
/// refused, and `AddWornItem`'s seam off and taking the call; the torch; type 0x1a; the weapon's
/// count, broken and good health and its seam; type 0x33 and its seam; the ammo's clip count, its
/// notification and no storage; food eaten or refused; the book read or not; the potion's poison
/// choice, drink and statistic; an unsupported type with the player's notification.
const EQUIP: [u32; 29] = [
    0x18 | SEAMS | TAKES,
    0x29 | A_BLOCK,
    0x18 | IS_PLAYER,
    0x18 | EXTRA | A_REFUSE | IS_PLAYER | A_TRAINED,
    0x18 | EXTRA | A_WORN,
    0x18 | A_HELD | EXTRA,
    0x18 | A_HELD | EXTRA | A_POISON | IS_PLAYER | A_TRAINED,
    0x18 | A_HELD | A_HEALTH | A_USE,
    0x18 | A_HELD | A_HEALTH | A_USE | IS_PLAYER | A_TRAINED | A_NONE,
    0x18 | A_HELD | A_HEALTH | A_USE | SEAMS,
    0x18 | A_HELD | A_HEALTH | A_USE | SEAMS | TAKES | IS_PLAYER | A_TRAINED,
    0x1e | A_HELD | A_USE | IS_PLAYER | A_MENU | A_TRAINED,
    0x1e | A_HELD | IS_PLAYER | A_TRAINED,
    0x1a | A_HELD | A_USE | A_NONE,
    0x28 | MANY | A_HELD | A_HEALTH,
    0x28 | A_HELD | IS_PLAYER | A_TRAINED | FLAG_C,
    0x28 | A_HELD | A_HEALTH | SEAMS | TAKES,
    0x33 | A_HELD,
    0x33 | A_HELD | SEAMS | TAKES | A_USE,
    0x29 | A_HELD | A_USE,
    0x29 | MANY | A_HELD | A_POISON | A_NONE,
    0x1d | A_HELD,
    0x1d | A_HELD | A_BLOCK | IS_PLAYER | A_TRAINED,
    0x19 | A_HELD | A_USE,
    0x19 | A_HELD,
    0x2f | A_HELD | A_USE | A_POISON | IS_PLAYER | A_TRAINED,
    0x2f | A_HELD | A_USE | A_SAVE,
    0x2f | A_HELD | A_POISON,
    0x10 | A_HELD | IS_PLAYER | A_TRAINED | FLAG_C,
];

#[test]
fn actor_p2_equip_equips_each_form_type() {
    Diff::new(entry!(
        0x0088_c830,
        actor_p2_equip::equip_object(Ptr, Ptr, i32, Ptr, u8, u8, u8)
    ))
    .on_world(&EQUIP, true, equip_words)
    .run()
    .assert_same();
}

/// `UnEquipObject`'s cases: the refusal (for the player), armor taken off with the player's menu
/// update, notification or sleep, type 0x1a, the weapon with its sounds (playing or not), the
/// process's ammo and block state, no process; another type; no item.
const UN_EQUIP: [u32; 10] = [
    0x18 | EXTRA | A_REFUSE | IS_PLAYER,
    0x18 | EXTRA | A_REFUSE | A_MENU | A_WORN,
    0x18 | IS_PLAYER | A_MENU | FLAG_C,
    0x18 | IS_PLAYER | A_MENU | A_SAVE | A_NONE,
    0x1a | IS_PLAYER,
    0x28 | A_USE | A_PLAYING,
    0x28 | IS_PLAYER | FLAG_C | A_HELD | A_USE,
    0x28 | NO_PROCESS,
    0x10,
    NO_ITEM,
];
/// The removal's cases: with container changes and an enchantment, without either, no item.
const REMOVE: [u32; 3] = [0x18 | EXTRA, 0x18 | A_NONE, NO_ITEM];
/// `AddWornItem`'s cases: an occupant taken off (the player's with JIP's G14 seam off, passing
/// and answering), blocked; the weapon replacing a held one (with its mods), blocked, none held
/// for the player, the same one held; the ammo; the NPC's worn object with the refraction; no
/// biped model.
const ADD_WORN: [u32; 12] = [
    0x18 | A_SLOTS,
    0x18 | A_SLOTS | A_BLOCK,
    0x18 | A_SLOTS | IS_PLAYER | SEAMS,
    0x18 | A_SLOTS | IS_PLAYER | SEAMS | TAKES,
    0x18 | A_SLOTS | IS_PLAYER | SEAMS | TAKES | A_USE,
    0x28 | A_HELD | EXTRA | A_USE | A_POISON,
    0x28 | A_HELD | A_BLOCK,
    0x28 | IS_PLAYER,
    0x33 | A_HELD | A_SAVE,
    0x29 | A_HELD,
    0x18 | A_USE | A_PLAYING,
    0x18 | A_NONE,
];

#[test]
fn actor_p2_equip_takes_items_off_and_adds_worn_ones() {
    Diff::new(entry!(
        0x0088_d7d0,
        actor_p2_equip::un_equip_object(Ptr, Ptr, i32, Ptr, u8, u8, u8) -> u8
    ))
    .on_world(&UN_EQUIP, false, equip_words)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_e110,
        actor_p2_equip::remove_item(Ptr, Ptr, i32, Ptr, u8, u8) -> u8
    ))
    .on_world(&REMOVE, false, |w, _| {
        vec![w.actor, w.item, 2, w.list, 1, 1]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_db20,
        actor_p2_equip::add_worn_item(Ptr, Ptr, i32, Ptr, u8) -> u8
    ))
    .on_world(&ADD_WORN, false, |w, _| vec![w.actor, w.item, 1, w.list, 1])
    .run()
    .assert_same();
}

/// The furniture's cases (the low byte unused; [`MANY`] for the bed): no animation, a furniture
/// that can be neither sat nor slept on, the chair, the bed (the player's, with the face data),
/// the missing animation; off the furniture, on it (blending out, or cleared on a load or in the
/// player's sleep), the player's, the leaving group played.
const PUT_IN_CHAIR: [u32; 6] = [
    A_NONE,
    0,
    A_SITS,
    A_SITS | MANY | IS_PLAYER,
    A_SITS | MANY | IS_PLAYER | A_MENU | A_NONE,
    A_USE | MANY,
];
const GET_OUT: [u32; 6] = [A_BLOCK, A_NONE, 0, A_SAVE, IS_PLAYER | A_MENU, A_PLAYING];

#[test]
fn actor_p2_equip_puts_on_and_takes_off_furniture_quick() {
    Diff::new(entry!(
        0x0088_d2f0,
        actor_p2_equip::put_in_chair_bed_quick(Ptr, Ptr, Ptr, u32, u8) -> u8
    ))
    .on_world(&PUT_IN_CHAIR, true, |w, case| {
        vec![w.actor, w.furniture, w.marker, 0x1_0005, bit(case, MANY)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_d640,
        actor_p2_equip::get_out_of_furniture_quick(Ptr)
    ))
    .on_world(&GET_OUT, false, |w, _| vec![w.actor])
    .run()
    .assert_same();
}
