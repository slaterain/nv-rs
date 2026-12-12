//! The actor's hit effects (batch ai-004, `engine_typed::ai::actor_p2_hit`) against their
//! translations: the impact sounds (`0088e1e0`) and the hit effects (`0088e8d0`), the latter with
//! JIP LN NVSE's G120 seam (`0088ebaa`) off and on.
//!
//! The world of a case: an actor with its base form, process and cell, a target with its process,
//! actor value owner and second object, the impact data with its sound member, a collidable whose
//! Havok property names a node of the actor, the pick's results and the globals the bodies read.
//! Each callee by address outside the families a test names is a stand-in answering the case's
//! word from a table in guest memory; each vtable slot answers its object's word for the slot.
//! The functions those families hold, and the translations of `0056f930` and `00c7fa90`, run on
//! both sides.

use engine_core::extend::{jip_patches, Owner, SiteSlot};
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::leaf::LEAVES;
use engine_typed::ai::{actor_p2_hit, AI};
use engine_typed::{
    ai_queries::AI_QUERIES, crt::CRT, dispatch::DISPATCH, draw::DRAW, game_update::GAME_UPDATE,
    multibound::MULTIBOUND, pathing::PATHING,
};

/// The extra data family's typed callees, left by address: its base form (`004181e0`) reads
/// `007af430`'s word in place where the translation calls it, so its translations run on both
/// sides.
const EXTRA_DATA_BY_ADDRESS: &[u32] = &[0x0041_81e0, 0x0041_8900, 0x0041_a250, 0x0041_3f40];
/// The float root (`004019d0`), which the translation of `004019b0` under the vector length calls
/// plainly; the native root takes the square root in place, not through the C runtime's `sqrt`
/// ([`SQRT`]).
const ROOT: u32 = 0x0040_19d0;
const SQRT: u32 = 0x00ec_6054;
/// The game update family reads `TESObjectCELL::spExteriorWorld` in place where its translations
/// call `00559450`.
const EXTERIOR_WORLD_READ: u32 = 0x0055_9450;

/// The vtables' stand-in slots (`VT_FN + slot`) and where each vtable keeps its answers.
const VT_FN: u32 = 0x00ff_4000;
const VT_SLOTS: u32 = 0x800;
/// The stand-ins' answers, one word a tag.
const ANSWERS: u32 = 0x0300_0000;

/// The globals and constants the bodies read.
const PLAYER: u32 = 0x011d_ea3c;
const TES: u32 = 0x011d_ea10;
const SCALE_VECTOR: u32 = 0x011f_426c;
const IMPACT_DEFAULT_SOURCE: u32 = 0x011c_a278;
const EXTERIOR_WORLD: u32 = 0x011c_a0d8;
const AUDIO: u32 = 0x011f_6d98;
const COMBAT_MANAGER_POINTER: u32 = 0x011f_1958;
const COMBATANT_LIMIT: u32 = 0x011d_f784;
const HIT_EFFECT_RANGE: u32 = 0x011c_e270;
const HIT_SECOND_RANGE: u32 = 0x011c_ef90;
const SSE2_AVAILABLE: u32 = 0x0127_0a6c;
const SCENE_OBJECT_KEY: u32 = 0x0126_7b70;
const PAGES: [u32; 17] = [
    ANSWERS,
    0x011d_e000,
    0x011f_4000,
    0x011c_a000,
    0x011f_6000,
    0x011f_1000,
    0x011d_f000,
    0x011c_e000,
    0x0127_0000,
    0x0101_1000,
    0x0101_2000,
    0x0101_6000,
    0x0101_7000,
    0x0101_e000,
    0x0102_3000,
    0x0103_0000,
    0x0107_5000,
];
/// The exe's doubles (0.0, 0.5, 255.0, 1.5, the least length) and floats (32.0, 4.0, 48.0,
/// -0.8, 0.8, 2.0, 512.0) at their addresses.
const DOUBLES: [(u32, u64); 5] = [
    (0x0101_2060, 0),
    (0x0101_1588, 0x3fe0_0000_0000_0000),
    (0x0101_e568, 0x406f_e000_0000_0000),
    (0x0101_6ff0, 0x3ff8_0000_0000_0000),
    (0x0101_7cf8, 0x3eb0_c6f7_a000_0000),
];
const FLOATS: [(u32, u32); 7] = [
    (0x0101_e340, 0x4200_0000),
    (0x0101_e570, 0x4080_0000),
    (0x0101_e574, 0x4240_0000),
    (0x0107_5a9c, 0xbf4c_cccd),
    (0x0103_0ff0, 0x3f4c_cccd),
    (0x0101_62c0, 0x4000_0000),
    (0x0102_31a0, 0x4400_0000),
];

/// The stand-ins' tags.
const LISTENER: u32 = 1;
const SOUND_SET: u32 = 2;
const RECORD: u32 = 3;
const MADE: u32 = 4;
const ALLOWED: u32 = 5;
const MELEE: u32 = 6;
const WEIGHT: u32 = 7;
const COMBATANTS: u32 = 8;
const HIDDEN: u32 = 9;
const ANGLE: u32 = 10;
const ENTRY: u32 = 11;
const SCALE_MIN: u32 = 12;
const SCALE_MAX: u32 = 13;
const COUNT: u32 = 14;
const COLLISION_RECORD: u32 = 15;
const DISTANCE: u32 = 16;
const HOLDER: u32 = 17;
const TES_OBJECT: u32 = 18;
const SITE: u32 = 19;
const LIST: u32 = 20;
const RESULTS: u32 = 24;
const WORD: u32 = 0x40;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn st0(bits: u32) -> Ret {
    Ret {
        st0: f64::from(f32::from_bits(bits)),
        ..Ret::default()
    }
}

fn answer(e: &Engine, tag: u32) -> u32 {
    e.mem.u32(ANSWERS + 4 * tag)
}

fn set_answer(e: &mut Engine, tag: u32, word: u32) {
    e.mem.set_u32(ANSWERS + 4 * tag, word);
}

/// Answers the tag's word.
fn word<const TAG: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    ret(answer(e, TAG))
}

/// Answers the tag's word as a float in `ST0`.
fn float<const TAG: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    st0(answer(e, TAG))
}

fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

/// A slot's stand-in: answers the object's word for the slot.
fn slot<const SLOT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    let vt = e.mem.u32(a[0]);
    ret(e.mem.u32(vt + VT_SLOTS + SLOT))
}

/// A vtable of stand-in slots answering 0.
fn vtable(e: &mut Engine) -> u32 {
    let vt = e.mem.alloc(2 * VT_SLOTS);
    for at in (0..VT_SLOTS).step_by(4) {
        e.mem.set_u32(vt + at, VT_FN + at);
    }
    vt
}

/// An object of `size` bytes with its own vtable.
fn object(e: &mut Engine, size: u32) -> u32 {
    let vt = vtable(e);
    let o = e.mem.alloc(size);
    e.mem.set_u32(o, vt);
    o
}

fn answer_slot(e: &mut Engine, object: u32, slot: u32, word: u32) {
    let vt = e.mem.u32(object);
    e.mem.set_u32(vt + VT_SLOTS + slot, word);
}

/// The pages, constants and slots both worlds use.
fn common(e: &mut Engine) {
    for page in PAGES {
        if !e.mem.is_mapped(page) {
            e.map(page, 0x1000);
        }
    }
    for (at, bits) in DOUBLES {
        e.mem.set_u64(at, bits);
    }
    for (at, bits) in FLOATS {
        e.mem.set_u32(at, bits);
    }
    e.mem.set_u32(SSE2_AVAILABLE, 1);
    let slots: [(u32, AbiFn); 15] = [
        (0x08, slot::<0x08>),
        (0x10, slot::<0x10>),
        (0x14, slot::<0x14>),
        (0x58, slot::<0x58>),
        (0x148, slot::<0x148>),
        (0x180, slot::<0x180>),
        (0x1d0, slot::<0x1d0>),
        (0x1f4, slot::<0x1f4>),
        (0x218, slot::<0x218>),
        (0x21c, slot::<0x21c>),
        (0x224, slot::<0x224>),
        (0x360, slot::<0x360>),
        (0x6ec, slot::<0x6ec>),
        (0xc8, slot::<0xc8>),
        (0x6f0, slot::<0x6f0>),
    ];
    for (at, f) in slots {
        e.register(VT_FN + at, f);
    }
    e.register(0x0052_4c90, word::<LISTENER>);
    let listener = e.mem.alloc(0x100);
    set_answer(e, LISTENER, listener);
}

/// An actor (base form +0x20 with its part +0x30 answering material 7, process +0x68 answering
/// `power_armor` from slot 0x6ec).
fn actor(e: &mut Engine, power_armor: u32) -> (u32, u32) {
    let actor = object(e, 0x100);
    let base = object(e, 0x40);
    let part = vtable(e);
    e.mem.set_u32(base + 0x30, part);
    e.mem.set_u32(part + VT_SLOTS + 0x58, 7);
    e.mem.set_u32(actor + 0x20, base);
    let process = object(e, 0x10);
    answer_slot(e, process, 0x6ec, power_armor);
    e.mem.set_u32(actor + 0x68, process);
    (actor, base)
}

/// The impact sounds' world. Cases: 0 an explicit source within range; 1 a creature target with
/// the power armor flag (the material-4 sounds); 2 a target that is no creature (the default
/// source) hit by the player at the player's position (a signalling NaN in it); 3 neither source
/// nor target; 4 an explicit source out of range.
fn impact_world(e: &mut Engine, case: &Case) -> Vec<u32> {
    let variant = case.word(0);
    common(e);
    e.register(0x008d_8ac0, word::<SOUND_SET>);
    e.register(0x0058_e9d0, |_, a| ret(a[1] + 0x100));
    e.register(0x0068_a810, |_, a| ret(a[0] + 0x1000));
    e.register(0x0068_a830, |_, a| ret(a[0] + 0x2000));
    e.register(0x005f_92d0, |_, a| ret(a[1] + 0x3000));
    e.register(0x005f_9b30, word::<SOUND_SET>);
    e.register(0x004e_75d0, word::<RECORD>);
    e.register(0x0051_1840, |_, a| ret(a[0] + 0x1_0000));
    e.register(0x00ad_7480, word::<MADE>);
    e.register(0x00ad_8b60, nothing);
    e.register(0x00ad_8830, nothing);
    set_answer(e, SOUND_SET, 0x7400);
    let record = e.mem.alloc(0x10);
    e.mem.set_u8(record + 1, 3);
    set_answer(e, RECORD, record);
    let made = e.mem.alloc(0x10);
    e.mem.set_u32(made, 0x55);
    e.mem.set_u8(made + 4, 1);
    set_answer(e, MADE, made);
    e.mem.set_u32(AUDIO, 0x7800);
    e.mem.set_u32(IMPACT_DEFAULT_SOURCE, 0x7600);
    for (at, value) in (0u32..).step_by(4).zip([1.0f32, 2.0, 3.0]) {
        e.mem.set_f32(SCALE_VECTOR + at, value);
    }
    let (actor, _) = actor(e, u32::from(variant == 1));
    let target = object(e, 0x40);
    e.mem.set_u32(target + 0x20, 0x5000);
    answer_slot(e, target, 0x21c, u32::from(variant == 1));
    let hit = e.mem.alloc(0x50);
    e.mem.set_u32(hit + 4, 0x1234);
    e.mem
        .set_f32(hit + 0x38, if variant == 4 { 1000.0 } else { 100.0 });
    e.mem.set_f32(hit + 0x3c, 20.0);
    match variant {
        0 | 4 => e.mem.set_u32(hit + 0x30, 0x7500),
        1 => e.mem.set_u32(hit, target),
        2 => {
            e.mem.set_u32(hit, target);
            let player = object(e, 0x10);
            let position = e.mem.alloc(0x10);
            e.mem.set_f32(position, 5.0);
            e.mem.set_u32(position + 4, 0x7f80_0001);
            answer_slot(e, player, 0x1f4, position);
            e.mem.set_u32(PLAYER, player);
            e.mem.set_u32(hit + 4, player);
        }
        _ => {}
    }
    vec![actor, hit]
}

#[test]
fn actor_p2_hit_impact_sounds_match_the_translation() {
    Diff::new(entry!(0x0088_e1e0, actor_p2_hit::impact_sounds(Ptr, Ptr)))
        .family(&AI)
        .family(&PATHING)
        .family(&DRAW)
        .family(&GAME_UPDATE)
        .family(&DISPATCH)
        .family(&LEAVES)
        .goes_by_address(EXTRA_DATA_BY_ADDRESS)
        .translation_calls_plainly(&[ROOT])
        .ignore_calls(&[SQRT])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .max_cases(5)
        .setup(impact_world)
        .run()
        .assert_same();
}

/// G120's handler: the tag's word as the impact data, none for `u32::MAX`.
fn g120(e: &mut Engine, _: &[u32]) -> Option<u32> {
    let entry = answer(e, SITE);
    (entry != u32::MAX).then_some(entry)
}

/// The hit effects' callees by address that answer a word, a float or nothing.
fn hit_stand_ins(e: &mut Engine) {
    let words: [(u32, AbiFn); 22] = [
        (0x008b_a470, word::<MELEE>),
        (0x0087_f260, word::<ALLOWED>),
        (0x0064_7ae0, word::<{ WORD }>),
        (0x0099_31c0, word::<COMBATANTS>),
        (0x0052_5420, word::<WEIGHT>),
        (0x004b_61d0, word::<HIDDEN>),
        (0x005c_02f0, word::<{ WORD + 1 }>),
        (0x008d_8ac0, word::<{ WORD + 2 }>),
        (0x0058_e9d0, word::<ENTRY>),
        (0x0062_2a70, word::<{ WORD + 3 }>),
        (0x008b_3ef0, word::<{ WORD + 4 }>),
        (0x009c_3ee0, word::<COLLISION_RECORD>),
        (0x004b_5820, word::<{ WORD + 5 }>),
        (0x005e_50f0, word::<{ WORD + 6 }>),
        (0x004f_d400, word::<{ WORD + 7 }>),
        (0x008c_dd90, word::<HOLDER>),
        (0x0045_7620, word::<TES_OBJECT>),
        (0x004a_1060, word::<{ WORD + 8 }>),
        (0x0045_19d0, word::<{ WORD + 9 }>),
        (0x004a_4220, word::<{ WORD + 10 }>),
        (0x004a_4100, word::<{ WORD + 11 }>),
        (0x004a_41e0, word::<{ WORD + 12 }>),
    ];
    for (at, f) in words {
        e.register(at, f);
    }
    let more: [(u32, AbiFn); 9] = [
        (0x004a_4180, word::<{ WORD + 13 }>),
        (0x004a_4140, word::<{ WORD + 14 }>),
        (0x004a_4240, float::<ANGLE>),
        (0x004a_40a0, float::<SCALE_MIN>),
        (0x004a_40c0, float::<SCALE_MAX>),
        (0x005c_5420, float::<DISTANCE>),
        (0x004a_41c0, float::<{ WORD + 15 }>),
        (0x004a_40e0, float::<{ WORD + 16 }>),
        (0x009a_9350, float::<{ WORD + 17 }>),
    ];
    for (at, f) in more {
        e.register(at, f);
    }
    e.register(0x0059_8040, float::<{ WORD + 18 }>);
    for at in [
        0x0040_4ee0,
        0x004e_0330,
        0x0062_33c0,
        0x0062_31a0,
        0x0062_d350,
        0x0062_d4b0,
        0x004a_37b0,
        0x004a_3fe0,
        0x0068_90b0,
        0x004a_3c20,
        0x004a_39f0,
        0x004a_3f70,
        0x004a_3da0,
        0x004a_3eb0,
        0x004a_3a70,
        0x004a_3bc0,
        0x004a_3fb0,
        0x004a_3970,
    ] {
        e.register(at, nothing);
    }
    e.register(0x0040_4eb0, |_, a| ret(a[0]));
    e.register(0x0047_6b70, |_, a| st0(a[1]));
    e.register(0x0040_6cc0, |_, a| st0(a[0]));
    e.register(0x0062_3090, |e, a| {
        e.mem.set_u32(a[2] + 0xc, answer(e, COUNT));
        Ret::default()
    });
    e.register(0x0062_e150, |e, a| ret(answer(e, LIST + a[1])));
    e.register(0x004a_46b0, |e, a| ret(answer(e, RESULTS + a[1])));
    e.register(0x004a_3a20, |e, a| ret(e.mem.u32(a[0]) >> 16));
    let values: [(u32, u32); 19] = [
        (WORD, 3),
        (WORD + 1, 0x7a00),
        (WORD + 2, 0x7b00),
        (WORD + 3, 0x7c00),
        (WORD + 4, 3),
        (WORD + 5, 0x6400),
        (WORD + 6, 0x7d00),
        (WORD + 7, 0x7e00),
        (WORD + 8, 0),
        (WORD + 9, 0x6500),
        (WORD + 10, 0x00ff_8040),
        (WORD + 11, 0x101),
        (WORD + 12, 2),
        (WORD + 13, 3),
        (WORD + 14, 4),
        (WORD + 15, 0x3f00_0000),
        (WORD + 16, 0x3fc0_0000),
        (WORD + 17, 0x4020_0000),
        (WORD + 18, 0x4060_0000),
    ];
    for (tag, value) in values {
        set_answer(e, tag, value);
    }
}

/// The hit effects' world. Cases: 0 a melee hit the actor does not allow; 1 no damage; 2 the
/// player's hit, hidden by the visibility test; 3 the whole path (the weapon's impact data, the
/// decal with a hit body part, the spurt with the collision record's object, the second decal
/// on the third result after one without a node and one the form test turns down, on armor) with
/// G120's handler there but JIP's fixes off; 4 a melee hit with the material flag on a crowded
/// combat (the default sound set, no decal for the melee test, the spurt, no second decal); 5
/// the handler's impact data within range (no 3D, no name: nothing more); 6 the handler
/// declining (the weapon's impact data; the spurt, the second distance too far); 7 the handler's
/// null impact data (the default sound set, no collected objects, no body part data).
fn hit_world(e: &mut Engine, case: &Case) -> Vec<u32> {
    let variant = case.word(0);
    common(e);
    hit_stand_ins(e);
    let fixes = matches!(variant, 5..=7);
    e.set_jip_patches(if fixes {
        jip_patches::INSTALLED | jip_patches::FIXES
    } else {
        jip_patches::INSTALLED
    });
    e.on_site(SiteSlot::new(Owner::Jip, 0x0088_ebaa), g120);
    let (actor, base) = actor(e, 0);
    let target = object(e, 0x100);
    let owner = vtable(e);
    e.mem.set_u32(target + 0xa4, owner);
    e.mem
        .set_u32(owner + VT_SLOTS + 0x08, u32::from(variant == 3));
    answer_slot(e, target, 0x360, u32::from(variant == 3));
    let weapon_entry = e.mem.alloc(0x10);
    e.mem.set_u32(weapon_entry + 8, 0x6200);
    if variant != 4 {
        let process = object(e, 0x10);
        answer_slot(e, process, 0x148, weapon_entry);
        e.mem.set_u32(target + 0x68, process);
    }
    let impact = e.mem.alloc(0x60);
    e.mem.set_u32(impact + 0x48, 0x6300);
    let member = vtable(e);
    e.mem.set_u32(impact + 0x18, member);
    let name = e.mem.alloc(0x10);
    if variant != 5 {
        e.mem.set_u8(name, b'b');
    }
    e.mem.set_u32(member + VT_SLOTS + 0x14, name);
    set_answer(e, ENTRY, impact);
    set_answer(
        e,
        SITE,
        match variant {
            6 => u32::MAX,
            7 => 0,
            _ => impact,
        },
    );
    let cell = e.mem.alloc(0x40);
    e.mem.set_u32(actor + 0x40, cell);
    let cell_object = object(e, 0x10);
    e.mem.set_u32(EXTERIOR_WORLD, cell_object);
    answer_slot(
        e,
        actor,
        0x1d0,
        if matches!(variant, 5 | 6) { 0 } else { 0x6600 },
    );
    answer_slot(e, actor, 0x218, u32::from(variant == 4));
    answer_slot(e, base, 0x180, if variant == 7 { 0 } else { 0x6100 });
    // The collidable: its Havok world object (+0x20) has the scene object property, a node whose
    // owner's reference is the actor.
    let node = object(e, 0x20);
    let node_owner = e.mem.alloc(0x100);
    e.mem.set_u32(node_owner + 0xcc, actor);
    answer_slot(e, node, 0x10, node_owner);
    let property = e.mem.alloc(0x10);
    e.mem.set_u32(property + 8, node);
    let data = e.mem.alloc(0x10);
    e.mem.set_u32(data, SCENE_OBJECT_KEY);
    e.mem.set_u32(data + 8, property);
    let collidable = e.mem.alloc(0x100);
    e.mem.set_u8(collidable + 0x10, 0x20);
    e.mem.set_u8(collidable + 0x18, 1);
    e.mem.set_u32(collidable + 0x1c, 0x0002_0000);
    e.mem.set_u32(collidable + 0x98, data);
    e.mem.set_u32(collidable + 0x9c, 1);
    let first = e.mem.alloc(0x10);
    e.mem.set_u32(first + 8, collidable);
    let second = e.mem.alloc(0x10);
    set_answer(e, LIST, first);
    set_answer(e, LIST + 1, second);
    set_answer(e, COUNT, if variant == 7 { 0 } else { 2 });
    // The hit's second object and its collision record.
    let second_object = object(e, 0x10);
    answer_slot(e, second_object, 0x224, u32::from(variant == 3));
    let inner = e.mem.alloc(0x20);
    let collision = e.mem.alloc(0x20);
    e.mem.set_u32(collision + 0x1c, inner);
    set_answer(e, COLLISION_RECORD, collision);
    // The pick's results: no node, the collidable (no actor node, turned down), an actor node.
    let holder = e.mem.alloc(0x20);
    e.mem.set_u32(holder + 0x14, 3);
    set_answer(e, HOLDER, holder);
    let actor_node = e.mem.alloc(0x40);
    e.mem.set_u32(actor_node + 0x1c, 0x0001_0000);
    for (i, (node, fraction)) in (0u32..).zip([(0, 0.0f32), (collidable, 0.5), (actor_node, 0.25)])
    {
        let result = e.mem.alloc(0x60);
        e.mem.set_u32(result + 0x50, node);
        e.mem.set_f32(result + 0x10, fraction);
        set_answer(e, RESULTS + i, result);
    }
    let found = e.mem.alloc(0x20);
    e.mem.set_u32(found + 0x18, node);
    set_answer(e, TES_OBJECT, found);
    e.mem.set_u32(TES, 0x7700);
    e.mem.set_u32(COMBAT_MANAGER_POINTER, 0x7100);
    e.mem.set_u32(COMBATANT_LIMIT, 4);
    e.mem
        .set_f32(HIT_EFFECT_RANGE, if variant == 5 { 200.0 } else { 50.0 });
    e.mem.set_f32(HIT_SECOND_RANGE, 100.0);
    set_answer(e, ALLOWED, u32::from(variant != 0));
    set_answer(e, MELEE, u32::from(variant == 4));
    set_answer(e, WEIGHT, u32::from(matches!(variant, 3 | 6 | 7)));
    set_answer(e, COMBATANTS, if variant == 4 { 5 } else { 1 });
    set_answer(e, HIDDEN, u32::from(variant == 2));
    set_answer(e, ANGLE, 0x3e80_0000);
    set_answer(e, SCALE_MIN, 0x3fc0_0000);
    set_answer(e, SCALE_MAX, 0x4020_0000);
    set_answer(
        e,
        DISTANCE,
        if variant == 6 {
            0x447a_0000
        } else {
            0x4120_0000
        },
    );
    if variant == 2 {
        e.mem.set_u32(PLAYER, actor);
    }
    let hit = e.mem.alloc(0x60);
    e.mem.set_u32(hit, target);
    if variant != 6 {
        e.mem.set_u32(hit + 8, second_object);
    }
    e.mem
        .set_u32(hit + 0x10, if matches!(variant, 0 | 4) { 1 } else { 3 });
    e.mem.set_f32(hit + 0x14, 7.5);
    e.mem.set_f32(hit + 0x38, 100.0);
    e.mem.set_f32(hit + 0x44, 1.0);
    let damage = if variant == 1 { 0.0f32 } else { 5.0 };
    vec![actor, damage.to_bits(), hit]
}

#[test]
fn actor_p2_hit_hit_effects_and_the_g120_seam_match_the_translation() {
    Diff::new(entry!(
        0x0088_e8d0,
        actor_p2_hit::hit_effects(Ptr, f32, Ptr)
    ))
    .family(&PATHING)
    .family(&DRAW)
    .family(&GAME_UPDATE)
    .family(&DISPATCH)
    .family(&LEAVES)
    .family(&MULTIBOUND)
    .family(&AI_QUERIES)
    .family(&CRT)
    .goes_by_address(EXTRA_DATA_BY_ADDRESS)
    .translation_calls_plainly(&[ROOT])
    .ignore_calls(&[SQRT, EXTERIOR_WORLD_READ])
    .goes_by_address(&[
        0x008b_a410,
        0x008a_1710,
        0x0096_11e0,
        0x0040_4eb0,
        0x0040_4ee0,
        0x0056_f930,
        0x00c7_fa90,
        0x0087_f260,
        0x008b_3ef0,
        0x008b_a470,
    ])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .max_cases(8)
    .stack_bytes(0x80)
    .setup(hit_world)
    .run()
    .assert_same();
}
