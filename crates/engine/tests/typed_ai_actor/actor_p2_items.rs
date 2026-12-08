//! Batch ai-004, the actor's items (`engine_typed::ai::actor_p2_items`) against their
//! translations: the trap record's vector and flag helpers, the weapon condition effects and their
//! node key, `Actor::DamageEquipment` with the weapon's flag 8, and the container changes' queries
//! (the worn armor, the item's weight, the item query with JIP's LockEquipment seam off and on, the
//! base form query and the best food).
//!
//! One world: an actor and its process (each with its own vtable of stand-in slots answering the
//! word the world sets), the player, a weapon and an armor form, a worn entry and the exe's
//! constants. The callees that are not native are stand-ins answering the words a table holds,
//! except the cheap translations (the flag word's helpers, the vector spread, the extra data list's
//! address, `IsWeaponDrawn`, the step after an equipment change and `UnEquipObject`'s refusal),
//! which run for real. Each test's cases are scenarios, one per branch; only `DamageEquipment`, whose
//! x87 difference and compares follow the precision, runs under both control words.

use engine_core::extend::Hook;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::OTHER_THREADS;
use engine_typed::ai::{actor_p2_items, AI};
use engine_typed::{ai_queries, crt, dispatch, draw, game_update};

/// The stand-in slots' code addresses (`VT_FN + slot`) and where an object's answers sit after
/// its vtable.
const VT_FN: u32 = 0x0500_0000;
const VT_SLOTS: u32 = 0x800;
/// The stand-ins' answers, one word an id.
const ANSWERS: u32 = 0x0300_0000;
const FORM_FLAG: u32 = 0;
const AMMO: u32 = 1;
const AMMO_FLAG: u32 = 2;
const NOT_80: u32 = 3;
const FLAG_20: u32 = 4;
const ENTRY_DAMAGE: u32 = 5;
const DEBUG: u32 = 6;
const MATRIX: u32 = 7;
const NODE: u32 = 8;
const BACKPACK: u32 = 9;
const OVERRIDE: u32 = 10;
const ACTOR_WEIGHT: u32 = 11;
const FORM_WEIGHT: u32 = 12;
const CAN_NOT_WEAR: u32 = 13;
const QUERY: u32 = 14;
/// `ItemChange::GetItemHealth`'s answers: the health (argument 0) and the percentage (1).
const HEALTH: u32 = 16;
const PERCENT: u32 = 17;

const PLAYER: u32 = 0x011d_ea3c;
const VATS_STATE: u32 = 0x011f_2258;
const LOCKED: u32 = 0x10c4_ed00;

/// The other families' typed callees these tests leave by address: the extra data's container
/// changes (a stand-in) and base form, and the dropped item (a stand-in).
const BY_ADDRESS: &[u32] = &[0x0041_8520, 0x0041_81e0, 0x0056_acb0];

fn ret(word: u32) -> Ret {
    Ret {
        eax: word,
        st0: f64::from(f32::from_bits(word)),
        ..Ret::default()
    }
}

fn answer(e: &Engine, id: u32) -> u32 {
    e.mem.u32(ANSWERS + 4 * id)
}

fn set(e: &mut Engine, id: u32, word: u32) {
    e.mem.set_u32(ANSWERS + 4 * id, word);
}

fn answered<const ID: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    ret(answer(e, ID))
}

/// A slot's stand-in: the word the object's answers hold for the slot.
fn slot<const SLOT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    let vt = e.mem.u32(a[0]);
    ret(e.mem.u32(vt + VT_SLOTS + SLOT))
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

fn answer_slot(e: &mut Engine, object: u32, slot: u32, word: u32) {
    let vt = e.mem.u32(object);
    e.mem.set_u32(vt + VT_SLOTS + slot, word);
}

struct World {
    actor: u32,
    process: u32,
    weapon: u32,
    armor: u32,
    entry: u32,
    source: u32,
    acquired: u32,
}

fn stand_ins(e: &mut Engine) {
    e.map(ANSWERS, 0x1000);
    macro_rules! slots {
        ($($s:literal)*) => { $( e.register(VT_FN + $s, slot::<$s>); )* };
    }
    slots!(0x94 0x148 0x17c 0x190 0x198 0x1d0 0x1e4 0x1e8 0x1f4 0x21c 0x22c 0x27c 0x360 0x368
        0x3c4 0x3cc 0x428 0x450 0x454 0x6b8 0x788 0x78c);
    macro_rules! answered_at {
        ($($a:literal => $id:ident),* $(,)?) => { $( e.register($a, answered::<$id>); )* };
    }
    answered_at!(
        0x004c_0bf0 => FORM_FLAG, 0x0052_5a90 => AMMO, 0x004f_d360 => AMMO_FLAG,
        0x0047_bcf0 => NOT_80, 0x0046_e8c0 => FLAG_20, 0x005b_6f70 => DEBUG,
        0x0046_1130 => MATRIX, 0x004a_de00 => NODE, 0x004a_ae30 => BACKPACK,
        0x0052_5420 => OVERRIDE, 0x0082_1660 => ACTOR_WEIGHT, 0x0048_ebc0 => FORM_WEIGHT,
        0x0041_8b10 => CAN_NOT_WEAR, 0x004c_8c10 => QUERY, 0x004c_7400 => QUERY,
        0x004c_6f60 => QUERY, 0x004c_afe0 => QUERY,
    );
    for quiet in [
        0x0047_6ec0,
        0x004f_d3c0,
        0x0040_8da0,
        0x0055_d520,
        0x0070_3c00,
        0x0070_52f0,
        0x00ad_8570,
        0x009c_8a90,
        0x00a5_9400,
        0x009a_c9c0,
        0x0097_f6d0,
        0x008d_5cb0,
        0x0049_94f0,
        0x0056_acb0,
    ] {
        e.register(quiet, |_, _| ret(0));
    }
    e.register(0x0040_1170, |e, a| ret(u32::from(e.mem.u8(a[0] + 4))));
    e.register(0x0041_8520, |e, a| ret(e.mem.u32(a[0])));
    e.register(0x004b_cdb0, |e, a| ret(answer(e, HEALTH + a[1])));
    e.register(0x004b_d030, |e, a| {
        set(e, PERCENT, a[1]);
        ret(0)
    });
    e.register(0x005e_58f0, |e, a| {
        let damage = answer(e, ENTRY_DAMAGE);
        if damage != 0 {
            e.mem.set_u32(a[2], damage);
        }
        ret(0)
    });
}

fn world(e: &mut Engine) -> World {
    stand_ins(e);
    e.tls();
    for page in [
        0x0101_2000,
        0x0101_e000,
        0x0104_f000,
        0x011a_9000,
        0x011c_6000,
        0x011d_2000,
        0x011d_3000,
        0x011d_4000,
        0x011d_e000,
        0x011f_2000,
        0x011f_6000,
        0x0127_0000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_u64(0x0101_2060, 0f64.to_bits());
    e.mem.set_u64(0x0101_2070, 1f64.to_bits());
    e.mem.set_u32(0x0101_2054, (-1f32).to_bits());
    e.mem.set_u32(0x0101_e570, 2f32.to_bits());
    e.mem.set_u64(0x0104_f2f0, 25f64.to_bits());
    e.mem.set_u32(0x011c_61ec, 0x6161);
    e.mem.set_u32(0x011f_6d98, 0x0a0d_0000);
    e.mem.set_u32(0x0127_0a6c, 1);
    for (setting, text) in [
        (0x011d_45c4, 0x0101_0001),
        (0x011d_3234, 0x0101_0002),
        (0x011d_291c, 0x0101_0003),
    ] {
        e.mem.set_u32(setting + 4, text);
    }
    for (i, word) in (0..9u32).zip([1f32, 0., 0., 0., 1., 0., 0., 0., 1.]) {
        e.mem.set_u32(0x011a_9448 + 4 * i, word.to_bits());
    }
    let actor = object(e, 0x700);
    let process = object(e, 0x800);
    let player = object(e, 0x800);
    let weapon = object(e, 0x110);
    let armor = object(e, 0x40);
    e.mem.set_u8(weapon + 4, 0x28);
    e.mem.set_u8(armor + 4, 0x18);
    let extra = e.mem.alloc(0x20);
    let holder = e.mem.alloc(4);
    e.mem.set_u32(holder, extra);
    let entry = e.mem.alloc(0x10);
    e.mem.set_u32(entry, holder);
    e.mem.set_u32(entry + 8, weapon);
    let base = e.mem.alloc(0x40);
    e.mem.set_u32(actor + 0x20, base);
    e.mem.set_u32(actor + 0x40, 0x0ce1_0000);
    e.mem.set_u32(actor + 0x68, process);
    e.mem.set_u32(player + 0x694, 0x0f1f_0000);
    e.mem.set_u32(player + 0x7bc, 1);
    e.mem.set_u32(PLAYER, player);
    let stage = e.mem.alloc(0x20);
    e.mem.set_u32(stage + 0xc, 0x0c0c_0000);
    let source = e.mem.alloc(0x100);
    for (i, word) in (0..3u32).zip([0.5f32, 1.5, 2.5]) {
        e.mem.set_u32(source + 0x8c + 4 * i, word.to_bits());
    }
    let matrix = e.mem.alloc(0x24);
    for (i, word) in (0..9u32).zip([0f32, 0.25, 0.5, 0.75, 1., 1.25, 1.5, 1.75, 2.]) {
        e.mem.set_u32(matrix + 4 * i, word.to_bits());
    }
    set(e, MATRIX, matrix);
    let position = e.mem.alloc(0x10);
    e.mem.set_u32(position + 8, 7f32.to_bits());
    answer_slot(e, actor, 0x1f4, position);
    answer_slot(e, actor, 0x1d0, 0x0d3d_0000);
    answer_slot(e, process, 0x148, entry);
    answer_slot(e, process, 0x368, 3);
    answer_slot(e, process, 0x788, 2);
    answer_slot(e, process, 0x6b8, stage);
    let acquired = e.mem.alloc(0x30);
    set(e, NOT_80, 1);
    set(e, AMMO, 0x0a33_0000);
    set(e, CAN_NOT_WEAR, 1);
    World {
        actor,
        process,
        weapon,
        armor,
        entry,
        source,
        acquired,
    }
}

trait Families {
    /// The families the bodies' typed calls reach, with the ones left by address.
    fn families(self) -> Diff;
}

impl Families for Diff {
    fn families(self) -> Diff {
        self.family(&AI)
            .family(&leaf::LEAVES)
            .family(&dispatch::DISPATCH)
            .family(&ai_queries::AI_QUERIES)
            .family(&game_update::GAME_UPDATE)
            .family(&draw::DRAW)
            .family(&crt::CRT)
            .goes_by_address(BY_ADDRESS)
    }
}

const VECTORS: [[f32; 4]; 3] = [
    [1.5, -2.0, 3.25, 0.0],
    [f32::NAN, 1e-40, f32::INFINITY, -0.0],
    [3.0e38, 7.0, -1.0e-3, 100.0],
];

fn vector(e: &mut Engine, values: [f32; 4]) -> u32 {
    let at = e.mem.alloc(0x10);
    for (i, value) in (0..4).zip(values) {
        e.mem.set_u32(at + 4 * i, value.to_bits());
    }
    at
}

#[test]
fn actor_p2_items_trap_vectors_and_flags() {
    Diff::new(entry!(
        0x0089_1060,
        actor_p2_items::first_lane_product(Ptr, Ptr, Ptr) -> Ptr
    ))
    .family(&AI)
    .control_words(&[OTHER_THREADS])
    .family(&leaf::LEAVES)
    .family(&dispatch::DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let i = case.word(0) as usize;
        let out = e.mem.alloc(0x10);
        let a = vector(e, VECTORS[i]);
        let b = vector(e, VECTORS[(i + 1) % 3]);
        vec![out, a, b]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0089_10c0,
        actor_p2_items::subtract_spread_product(Ptr, Ptr, Ptr)
    ))
    .family(&AI)
    .control_words(&[OTHER_THREADS])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let i = case.word(0) as usize;
        let this = vector(e, VECTORS[i]);
        let x = vector(e, VECTORS[(i + 1) % 3]);
        let y = vector(e, VECTORS[(i + 2) % 3]);
        vec![this, x, y]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0089_1130, actor_p2_items::set_flag_1(Ptr, u8)))
        .family(&AI)
        .control_words(&[OTHER_THREADS])
        .inputs(&[Input::Of(&[0, 1, 0x100]), Input::Of(&[6, 0xffff_ffff])])
        .setup(|e, case| {
            let record = e.mem.alloc(0x20);
            e.mem.set_u32(record + 0x10, case.word(1));
            vec![record, case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0089_1150, actor_p2_items::flag_1(Ptr) -> bool))
        .family(&AI)
        .control_words(&[OTHER_THREADS])
        .inputs(&[Input::Of(&[6, 0xffff_ffff])])
        .setup(|e, case| {
            let record = e.mem.alloc(0x20);
            e.mem.set_u32(record + 0x10, case.word(0));
            vec![record]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0089_1350, actor_p2_items::node_key() -> u32))
        .family(&AI)
        .control_words(&[OTHER_THREADS])
        .setup(|e, _| {
            e.map(0x011c_6000, 0x1000);
            e.mem.set_u32(0x011c_61ec, 0x6161);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0089_1b70,
        actor_p2_items::flag_8_at_100(Ptr) -> bool
    ))
    .family(&AI)
    .control_words(&[OTHER_THREADS])
    .inputs(&[Input::Of(&[0, 8, 0xf7])])
    .setup(|e, case| {
        let weapon = e.mem.alloc(0x110);
        e.mem.set_u8(weapon + 0x100, case.word(0) as u8);
        vec![weapon]
    })
    .run()
    .assert_same();
}

#[test]
fn actor_p2_items_weapon_condition_effects() {
    Diff::new(entry!(
        0x0089_1190,
        actor_p2_items::update_weapon_condition_effects(Ptr, u8)
    ))
    .families()
    .control_words(&[OTHER_THREADS])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        let w = world(e);
        let mut force = 0;
        match case.word(0) {
            0 => e.mem.set_u32(w.actor + 0x68, 0),
            1 => answer_slot(e, w.process, 0x148, 0),
            2 => answer_slot(e, w.process, 0x788, 3),
            3 => {
                force = 1;
                set(e, NODE, 0x0d0d_0000);
                set(e, BACKPACK, 0x0bac_0000);
            }
            _ => {
                e.mem.set_u32(PLAYER, w.actor);
                answer_slot(e, w.process, 0x6b8, 0);
                set(e, BACKPACK, 0x0bac_0000);
            }
        }
        vec![w.actor, force]
    })
    .run()
    .assert_same();
}

/// `DamageEquipment`'s scenarios: no entry, no damage, an acquired object of type 0x10, the
/// player's explosive weapon, a weapon without flag 0x80; an armor that survives (the entry point's
/// damage, the debug line) and one that drops below 25 percent (its message); the player's weapon
/// destroyed in VATS, an armor destroyed; weapons removed by flag 8, by the form's slot 0x94 and by
/// flag 0x20 (the unequip refused); an explosive weapon dropped (its projectile, put away), a drawn
/// weapon dropped without a source (placed, the controller and the barks told) and one not drawn.
#[test]
fn actor_p2_items_damage_equipment() {
    Diff::new(entry!(
        0x0089_1360,
        actor_p2_items::damage_equipment(Ptr, Ptr, f32, u32) -> u8
    ))
    .families()
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14,
    ])])
    .setup(|e, case| {
        let w = world(e);
        let mut entry = w.entry;
        let (mut health, mut amount) = (50f32, 5f32);
        let weapon_or_armor = |e: &mut Engine, armor: bool| {
            e.mem
                .set_u32(w.entry + 8, if armor { w.armor } else { w.weapon });
        };
        match case.word(0) {
            0 => entry = 0,
            1 => amount = 0.0,
            2 => {
                e.mem.set_u8(w.acquired + 0x20, 0x10);
                answer_slot(e, w.process, 0x27c, w.acquired);
            }
            3 => {
                answer_slot(e, w.actor, 0x360, 1);
                set(e, FORM_FLAG, 1);
                set(e, AMMO_FLAG, 1);
            }
            4 => set(e, NOT_80, 0),
            5 => {
                weapon_or_armor(e, true);
                set(e, DEBUG, 1);
                set(e, ENTRY_DAMAGE, 7.5f32.to_bits());
            }
            6 => {
                weapon_or_armor(e, true);
                answer_slot(e, w.actor, 0x360, 1);
                (health, amount) = (30.0, 10.0);
            }
            7 => {
                e.mem.set_u32(PLAYER, w.actor);
                answer_slot(e, w.actor, 0x360, 1);
                e.mem.set_u32(VATS_STATE, 4);
                (health, amount) = (30.0, 40.0);
            }
            8 => {
                weapon_or_armor(e, true);
                (health, amount) = (5.0, 10.0);
            }
            9 => {
                e.mem.set_u8(w.weapon + 0x100, 8);
                (health, amount) = (5.0, 10.0);
            }
            10 => {
                answer_slot(e, w.weapon, 0x94, 1);
                (health, amount) = (5.0, 10.0);
            }
            11 => {
                set(e, FLAG_20, 1);
                (health, amount) = (5.0, 10.0);
            }
            12 => {
                set(e, FORM_FLAG, 1);
                set(e, AMMO_FLAG, 1);
                answer_slot(e, w.process, 0x190, w.source);
                answer_slot(e, w.process, 0x454, 1);
                answer_slot(e, w.actor, 0x1e4, 0x0a1e_0000);
            }
            13 => {
                answer_slot(e, w.process, 0x454, 1);
                answer_slot(e, w.actor, 0x428, 0x0c0e_0000);
                e.mem.set_u8(w.actor + 0x18d, 1);
                (health, amount) = (5.0, 10.0);
            }
            _ => {
                answer_slot(e, w.process, 0x190, w.source);
                (health, amount) = (5.0, 10.0);
            }
        }
        set(e, HEALTH, health.to_bits());
        set(e, PERCENT, health.to_bits());
        vec![w.actor, entry, amount.to_bits(), 0]
    })
    .run()
    .assert_same();
}

#[test]
fn actor_p2_items_container_queries() {
    Diff::new(entry!(
        0x0089_1b90,
        actor_p2_items::armor_being_worn(Ptr, u32) -> u32
    ))
    .family(&AI)
    .family(&leaf::LEAVES)
    .control_words(&[OTHER_THREADS])
    .goes_by_address(BY_ADDRESS)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let w = world(e);
        e.mem.set_u32(w.actor + 0x44, case.word(0) * 0x0c4a_0000);
        set(e, QUERY, 0x0a40_0000);
        vec![w.actor, 3]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0089_1ce0, actor_p2_items::query_base(Ptr) -> u32))
        .family(&AI)
        .family(&leaf::LEAVES)
        .control_words(&[OTHER_THREADS])
        .goes_by_address(BY_ADDRESS)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let w = world(e);
            e.mem.set_u32(w.actor + 0x44, case.word(0) * 0x0c4a_0000);
            set(e, QUERY, 9);
            vec![w.actor]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0089_1d30,
        actor_p2_items::best_food_item(Ptr) -> u32
    ))
    .family(&AI)
    .family(&leaf::LEAVES)
    .control_words(&[OTHER_THREADS])
    .goes_by_address(BY_ADDRESS)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let w = world(e);
        e.mem.set_u32(w.actor + 0x44, case.word(0) * 0x0c4a_0000);
        set(e, QUERY, 0x0f00_d000);
        vec![w.actor]
    })
    .run()
    .assert_same();
}

/// The item query without changes and with them, the seam's hook without users, and with a user
/// whose handler answers (a locked item) and one that lets the call through.
#[test]
fn actor_p2_items_item_query_and_lock_equipment_seam() {
    Diff::new(entry!(
        0x0089_1c80,
        actor_p2_items::query_item(Ptr, Ptr) -> u32
    ))
    .family(&AI)
    .family(&leaf::LEAVES)
    .control_words(&[OTHER_THREADS])
    .goes_by_address(BY_ADDRESS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let w = world(e);
        let scenario = case.word(0);
        e.mem
            .set_u32(w.actor + 0x44, u32::from(scenario != 0) * 0x0c4a_0000);
        set(e, QUERY, 4);
        if scenario >= 2 {
            e.set_hook_users(Hook::LockEquipment, 1);
            e.on_site_for_test(0x0089_1c86, |e, a| {
                (e.mem.u32(a[1]) == LOCKED).then_some(0x5151)
            });
        }
        if scenario == 2 {
            e.mem.set_u32(w.weapon, LOCKED);
        }
        vec![w.actor, w.weapon]
    })
    .run()
    .assert_same();
}

/// The weight: the override flag, an actor's base form missing and weighed, no item, an item
/// weighed with the player's weight mode.
#[test]
fn actor_p2_items_item_weight() {
    Diff::new(entry!(
        0x0089_1be0,
        actor_p2_items::item_weight(Ptr, Ptr) -> u32
    ))
    .family(&AI)
    .control_words(&[OTHER_THREADS])
    .family(&leaf::LEAVES)
    .family(&game_update::GAME_UPDATE)
    .family(&crt::CRT)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        let w = world(e);
        let mut item = w.entry;
        set(e, ACTOR_WEIGHT, 12.75f32.to_bits());
        set(e, FORM_WEIGHT, 3.5f32.to_bits());
        match case.word(0) {
            0 => set(e, OVERRIDE, 1),
            1 => {
                answer_slot(e, w.actor, 0x21c, 1);
                e.mem.set_u32(w.actor + 0x20, 0);
            }
            2 => answer_slot(e, w.actor, 0x21c, 1),
            3 => item = 0,
            _ => {}
        }
        vec![w.actor, item]
    })
    .run()
    .assert_same();
}
