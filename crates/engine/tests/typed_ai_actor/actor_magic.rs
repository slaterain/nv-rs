//! `Actor`'s magic half (`engine_typed::ai::actor_magic`): eating and the alchemy items, a hit's
//! casts and the enchantments, the permanent magic, the spells, the magic caster's and the magic
//! target's virtuals, the radiation resistance, the alpha, the cast powers and the refraction.
//!
//! The world of a variant (bit 0: the actor is the player; bit 1: the gates and lists answer yes;
//! bit 2: no process): an actor with vtables of stand-in slots that answer a word each (at +0 and
//! at its magic caster, magic target and actor value owner), its process, base form, light, cast
//! powers' list and radiation multiplier; a second actor (a hit's source and target, and the
//! player of even variants); a form with vtables at +0, +0x18 and +0x3c, an enchantment and a
//! worn item of it; two-node lists and the exe's constants. Every callee of another unit is a
//! stand-in that answers the world's word for it; the dynamic cast answers the object itself when
//! the casts succeed. The translations of `008bcdd0` and `008a7d50` run on both sides.

use engine_core::abi::AbiFn;
use engine_core::extend::Hook;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::{leaf, MAIN_THREAD};
use engine_typed::ai::{actor_magic, AI};

/// The stand-in slots (slot `s` at `VT_FN + s`) and a vtable's size; a vtable's answers follow it.
const VT_FN: u32 = 0x00ff_4000;
const VT_SLOTS: u32 = 0x620;
/// The callees' answers (a word each, by the address's bits 4 to 15), the type the dynamic casts
/// succeed for (all for `u32::MAX`, none for 0) and whether the action flag's call ran marked for
/// JIP LN NVSE's OnHitEvent.
const ANSWERS: u32 = 0x0300_0000;
const CAST_TO: u32 = ANSWERS + 0x4000;
const MARKED: u32 = CAST_TO + 4;

/// The variants' bits.
const PLAYER_BIT: u32 = 1;
const YES: u32 = 2;
const NO_PROCESS: u32 = 4;
const BOTH: &[u32] = &[0, YES];
const PLAYERS: &[u32] = &[0, PLAYER_BIT, YES, PLAYER_BIT | YES];
const PROCESSES: &[u32] = &[0, YES, NO_PROCESS];
const ALL: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7];

/// The exe's words the functions read.
const PLAYER: u32 = 0x011d_ea3c;
const ACTION_FLAG_OBJECT: u32 = 0x011d_e45c;
const MESSAGE_SECONDS: u32 = 0x0101_62c0;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const RADIATION_RESET: u32 = 0x0101_2054;
const RADIATION_LIMIT: u32 = 0x0101_6410;
const RADIATION_FACTOR: u32 = 0x0101_6408;
const LIGHT_FADE: u32 = 0x0108_5350;
const LIGHT_SCALE: u32 = 0x0101_de30;
const PLAYER_ALPHA_SCALE: u32 = 0x011a_3b38;
const WORN_SLOT_TABLE: u32 = 0x011a_337c;
const HIT_SHADER_3584: u32 = 0x011c_3584;
const HIT_SHADER_3580: u32 = 0x011c_3580;
const PAGES: [u32; 7] = [
    0x0101_2000,
    0x0101_6000,
    0x0101_d000,
    0x0108_5000,
    0x011a_3000,
    0x011c_3000,
    0x011d_e000,
];

/// Floats' bits.
const HALF: u32 = 0x3f00_0000;
const QUARTER: u32 = 0x3e80_0000;
const THREE_QUARTERS: u32 = 0x3f40_0000;
const ONE_AND_HALF: u32 = 0x3fc0_0000;
const TWO: u32 = 0x4000_0000;
const MINUS_ONE: u32 = 0xbf80_0000;
const SIGNALLING: u32 = 0x7f80_0001;
const FLOATS: &[u32] = &[HALF, 0, MINUS_ONE, SIGNALLING];

/// The callees by address used below.
const TYPE_BYTE: u32 = 0x0040_1170;
const EXTRA_LIST: u32 = 0x005d_43c0;
const FLAG_TEST: u32 = 0x0040_e210;
const SPELL_TARGET: u32 = 0x0082_2b90;
const FLOAT_MIN: u32 = 0x0040_ebd0;
const LIGHT_HOLDER: u32 = 0x004f_d380;
const WEAPON_OF: u32 = 0x0047_6c90;
const REFRACTIVE: u32 = 0x005b_9b00;

/// The typed callees of other families, by address in this test.
const BY_ADDRESS: &[u32] = &[
    0x0040_1000,
    0x0040_1030,
    0x0040_3df0,
    0x0040_3e20,
    0x0040_5d80,
    0x0040_5da0,
    0x0040_65e0,
    FLOAT_MIN,
    0x0041_81e0,
    0x0042_2750,
    0x0042_2820,
    0x0043_b230,
    0x0043_b480,
    0x0043_b4a0,
    0x0043_fcd0,
    0x0045_3470,
    WEAPON_OF,
    0x0047_aa40,
    0x0047_c850,
    0x004a_8ae0,
    0x0055_b980,
    0x005f_2420,
    0x0065_3270,
    0x007d_f1d0,
    SPELL_TARGET,
    0x0082_4400,
    0x0082_48e0,
    0x0082_5c00,
    0x0095_0a60,
    0x00ec_43fb,
];

/// What a stand-in answers: `word` in `EAX`, and as a float in `ST0`.
fn answers(word: u32) -> Ret {
    Ret {
        eax: word,
        st0: f64::from(f32::from_bits(word)),
        ..Ret::default()
    }
}

const fn answer_at(addr: u32) -> u32 {
    ANSWERS + 4 * ((addr >> 4) & 0xfff)
}

fn answer(e: &mut Engine, addr: u32, word: u32) {
    e.mem.set_u32(answer_at(addr), word);
}

/// A callee's stand-in: answers its word.
fn callee<const ADDR: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    answers(e.mem.u32(answer_at(ADDR)))
}

/// A slot's stand-in: answers the word its vtable holds for it.
fn slot<const SLOT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    let vt = e.mem.u32(a[0]);
    answers(e.mem.u32(vt + VT_SLOTS + SLOT))
}

/// `MagicCaster::CanCast` (slot 0x28): stores the refusal's kind, answers the slot's word.
fn can_cast(e: &mut Engine, a: &[u32]) -> Ret {
    if a[3] != 0 {
        e.mem.set_u32(a[3], 5);
    }
    slot::<0x28>(e, a)
}

/// `Script::SetActionFlag` for the target's apply: notes whether it runs marked for OnHitEvent
/// (the seam `0x8C49B7`).
fn action_flag(e: &mut Engine, _: &[u32]) -> Ret {
    let marked = e.caller_marked(0x008c_49b7);
    e.mem.set_u32(MARKED, u32::from(marked));
    Ret::default()
}

/// `__RTDynamicCast(object, 0, source, target, 0)`: the object itself when the casts succeed.
fn dynamic_cast(e: &mut Engine, a: &[u32]) -> Ret {
    let to = e.mem.u32(CAST_TO);
    answers(if to == u32::MAX || to == a[3] {
        a[0]
    } else {
        0
    })
}

macro_rules! stand_ins {
    ($name:ident, $f:ident, $($addr:literal),* $(,)?) => {
        const $name: &[(u32, AbiFn)] = &[$(($addr, $f::<$addr> as AbiFn)),*];
    };
}

stand_ins!(
    CALLEES,
    callee,
    0x0040_1000,
    0x0040_1030,
    0x0040_1170,
    0x0040_37d0,
    0x0040_3df0,
    0x0040_3e20,
    0x0040_3e60,
    0x0040_4710,
    0x0040_5d80,
    0x0040_5da0,
    0x0040_65e0,
    0x0040_a300,
    0x0040_a420,
    0x0040_b800,
    0x0040_bef0,
    0x0040_ca30,
    0x0040_df90,
    0x0040_e210,
    0x0040_ebd0,
    0x0041_81e0,
    0x0042_2750,
    0x0042_2820,
    0x0043_b230,
    0x0043_b480,
    0x0043_b4a0,
    0x0043_fcd0,
    0x0044_59e0,
    0x0045_3470,
    0x0045_6610,
    0x0047_0470,
    0x0047_6c90,
    0x0047_a520,
    0x0047_aa40,
    0x0047_aab0,
    0x0047_c850,
    0x0048_cee0,
    0x0048_d170,
    0x0048_d830,
    0x0048_d8d0,
    0x0048_f7f0,
    0x0048_fef0,
    0x0049_1040,
    0x0049_6940,
    0x0049_9b70,
    0x0049_9b80,
    0x004a_8ae0,
    0x004b_dcc0,
    0x004b_dd80,
    0x004b_f220,
    0x004c_8c10,
    0x004d_ef90,
    0x004f_d380,
    0x004f_d3c0,
    0x0050_8100,
    0x0050_8120,
    0x0052_5420,
    0x0053_7bd0,
    0x0055_b980,
    0x0058_db10,
    0x005a_c750,
    0x005a_e380,
    0x005b_9b00,
    0x005d_43c0,
    0x005f_2420,
    0x0063_9b40,
    0x0064_92a0,
    0x0065_3270,
    0x006e_cd40,
    0x0070_38b0,
    0x0070_52f0,
    0x0071_7e50,
    0x007d_f1d0,
    0x0080_4b30,
    0x0080_4b60,
    0x0080_5650,
    0x0080_f7d0,
    0x0080_fcc0,
    0x0081_5870,
    0x0081_53a0,
    0x0081_bf80,
    0x0081_c320,
    0x0081_c470,
    0x0081_e440,
    0x0081_f580,
    0x0082_2b90,
    0x0082_30f0,
    0x0082_4400,
    0x0082_48e0,
    0x0082_5c00,
    0x008c_1f80,
    0x0090_5330,
    0x0095_0a60,
    0x0095_d0b0,
    0x0096_2030,
    0x0097_3fd0,
    0x0097_4e90,
    0x0098_adb0,
    0x00aa_13e0,
    0x00b6_8770,
);

stand_ins!(
    SLOTS, slot, 0x00, 0x04, 0x08, 0x0c, 0x10, 0x14, 0x18, 0x30, 0x34, 0x38, 0x40, 0x48, 0x8c,
    0x94, 0xc4, 0xdc, 0xec, 0xf0, 0x17c, 0x1d0, 0x1e4, 0x22c, 0x304, 0x360, 0x37c, 0x384, 0x3c0,
    0x3c4, 0x3cc, 0x3d0, 0x3d4, 0x3dc, 0x3e8, 0x41c, 0x4bc, 0x5ac, 0x5b0, 0x5b4, 0x5c8, 0x5cc,
    0x610,
);

/// A zeroed block of `size` bytes with a vtable of stand-in slots at each of `bases`.
fn object(e: &mut Engine, size: u32, bases: &[u32]) -> u32 {
    let at = e.mem.alloc(size);
    for &base in bases {
        let vt = e.mem.alloc(2 * VT_SLOTS);
        for s in (0..VT_SLOTS).step_by(4) {
            e.mem.set_u32(vt + s, VT_FN + s);
        }
        e.mem.set_u32(at + base, vt);
    }
    at
}

/// A block that starts with `words`.
fn block(e: &mut Engine, words: &[u32]) -> u32 {
    let at = e.mem.alloc(0x80);
    for (k, word) in (0u32..).zip(words) {
        e.mem.set_u32(at + 4 * k, *word);
    }
    at
}

/// Sets what slot `s` of the vtable at `object + base` answers.
fn answer_slot(e: &mut Engine, object: u32, base: u32, s: u32, word: u32) {
    let vt = e.mem.u32(object + base);
    e.mem.set_u32(vt + VT_SLOTS + s, word);
}

struct World {
    actor: u32,
    other: u32,
    process: u32,
    form: u32,
    worn: u32,
    extra: u32,
    effect: u32,
    flag: u32,
}

fn world(e: &mut Engine, variant: u32) -> World {
    let yes = variant & YES != 0;
    let bit = |b: bool| u32::from(b);
    e.map(0, 0x1000);
    e.map(ANSWERS, 0x5000);
    for page in PAGES {
        e.map(page, 0x1000);
    }
    let mut buckets: Vec<u32> = CALLEES.iter().map(|(addr, _)| answer_at(*addr)).collect();
    buckets.sort_unstable();
    buckets.dedup();
    assert_eq!(buckets.len(), CALLEES.len(), "two callees share an answer");
    for &(addr, f) in CALLEES {
        e.register(addr, f);
    }
    e.register(0x00ec_43fb, dynamic_cast);
    for &(s, f) in SLOTS {
        e.register(VT_FN + s, f);
    }
    e.register(VT_FN + 0x28, can_cast);
    e.mem.set_u32(CAST_TO, if yes { u32::MAX } else { 0 });

    let actor = object(e, 0x400, &[0, 0x88, 0x94, 0xa4]);
    let other = object(e, 0x400, &[0, 0x88, 0x94, 0xa4]);
    let process = object(e, 0x400, &[0]);
    let base = object(e, 0x100, &[0]);
    let form = object(e, 0x100, &[0, 0x18, 0x3c]);
    let enchantment = block(e, &[]);
    let node2 = block(e, &[0, 0]);
    let node1 = block(e, &[form, node2]);
    let worn_node = block(e, &[0x55]);
    let worn = block(e, &[if yes { worn_node } else { 0 }, 0, form]);
    let anim = block(e, &[]);
    let state = block(e, &[]);
    e.mem.set_u32(state + 0x44, bit(yes));
    let third = object(e, 0x40, &[0]);
    answer_slot(e, third, 0, 0xc, 0x77);
    let second = object(e, 0x40, &[0]);
    answer_slot(e, second, 0, 0x8c, third);
    let shader = object(e, 0x80, &[0]);
    answer_slot(e, shader, 0, 0xc4, bit(yes));
    let setting = block(e, &[QUARTER]);
    let refraction = block(e, &[0, 0, 0, HALF]);
    let resolved = block(e, &[]);
    e.mem.set_u32(resolved + 0x68, 0x14);
    let owner = block(e, &[]);
    let source_owner = block(e, &[]);
    e.mem.set_u32(source_owner + 0x58, enchantment);
    let power2 = block(e, &[other]);
    let power1 = block(e, &[form]);
    let powers_next = block(e, &[power2, 0]);
    let flag_object = block(e, &[]);
    let old_light = block(e, &[]);
    let spell_node = if yes { block(e, &[]) } else { 0 };

    e.mem.set_u32(
        PLAYER,
        if variant & PLAYER_BIT != 0 {
            actor
        } else {
            other
        },
    );
    e.mem.set_u32(ACTION_FLAG_OBJECT, flag_object);
    e.mem
        .set_u32(MESSAGE_SECONDS, if yes { SIGNALLING } else { TWO });
    e.mem.set_u64(ZERO_DOUBLE, 0.0f64.to_bits());
    e.mem.set_u32(RADIATION_RESET, MINUS_ONE);
    e.mem.set_u32(RADIATION_LIMIT, THREE_QUARTERS);
    e.mem.set_u64(RADIATION_FACTOR, 0.25f64.to_bits());
    e.mem.set_u32(LIGHT_FADE, ONE_AND_HALF);
    e.mem.set_u64(LIGHT_SCALE, 0.5f64.to_bits());
    e.mem.set_u32(PLAYER_ALPHA_SCALE, HALF);
    for (k, worn_slot) in (0u32..).zip([2u32, 4, 5, 6, 0xe]) {
        e.mem.set_u32(WORN_SLOT_TABLE + 4 * k, worn_slot);
    }
    e.mem.set_u32(HIT_SHADER_3584, 0x0001_2345);
    e.mem.set_u32(HIT_SHADER_3580, 0x0001_2346);

    if variant & NO_PROCESS == 0 {
        e.mem.set_u32(actor + 0x68, process);
    }
    e.mem.set_u32(actor + 0x8c, old_light);
    if yes {
        e.mem.set_u32(actor + 0xf4, power1);
        e.mem.set_u32(actor + 0xf8, powers_next);
    }
    for (s, word) in [
        (0x1d0, if yes { anim } else { 0 }),
        (0x1e4, anim),
        (0x22c, 1),
        (0x360, bit(yes)),
        (0x37c, if yes { owner } else { 0 }),
    ] {
        answer_slot(e, actor, 0, s, word);
    }
    answer_slot(e, actor, 0x88, 0x28, bit(!yes));
    answer_slot(e, actor, 0x94, 8, if yes { node1 } else { 0 });
    answer_slot(e, actor, 0xa4, 0xc, HALF);
    e.mem.set_u32(process + 0x2b0, SIGNALLING);
    e.mem.set_u32(process + 0x3ec, THREE_QUARTERS);
    for (s, word) in [
        (0x3d0, 0x1234),
        (0x3e8, anim),
        (0x5ac, HALF),
        (0x5b4, QUARTER),
        (0x5c8, bit(yes)),
        (0x610, 2),
    ] {
        answer_slot(e, process, 0, s, word);
    }
    e.mem.set_u32(base + 0x74, spell_node);
    e.mem.set_u32(form + 4, enchantment);
    e.mem.set_u32(form + 8, form);
    e.mem
        .set_u32(form + 0x78, if yes { enchantment } else { 0 });
    answer_slot(e, form, 0, 0xec, bit(yes));
    answer_slot(e, form, 0, 0x18, 7);
    answer_slot(e, form, 0x18, 0x18, 2);
    answer_slot(e, form, 0x3c, 4, bit(yes));

    for (addr, word) in [
        (0x0040_1000, block(e, &[])),
        (TYPE_BYTE, 0x28),
        (0x0040_3df0, 0x0102_0000),
        (0x0040_3e20, setting),
        (0x0040_4710, bit(yes)),
        (0x0040_5d80, 1),
        (0x0040_5da0, bit(yes)),
        (0x0040_65e0, 0x20),
        (0x0040_a300, block(e, &[])),
        (0x0040_bef0, block(e, &[0x1111])),
        (0x0040_ca30, 0x99),
        (0x0040_df90, if yes { 0x40 } else { 0 }),
        (FLAG_TEST, bit(yes)),
        (FLOAT_MIN, HALF),
        (0x0041_81e0, base),
        (0x0042_2820, if yes { refraction } else { 0 }),
        (0x0043_b230, block(e, &[])),
        (0x0043_b480, 2),
        (0x0043_b4a0, block(e, &[])),
        (0x0043_fcd0, block(e, &[])),
        (0x0045_3470, if yes { 2 } else { 0 }),
        (0x0045_6610, 1),
        (WEAPON_OF, form),
        (0x0047_a520, block(e, &[])),
        (0x0048_cee0, 1),
        (0x0048_d170, bit(yes)),
        (0x0048_d830, bit(yes)),
        (0x0048_f7f0, block(e, &[])),
        (0x0049_1040, state),
        (0x0049_6940, block(e, &[])),
        (0x0049_9b70, 0x33),
        (0x0049_9b80, 0x34),
        (
            0x004a_8ae0,
            if variant & PLAYER_BIT != 0 { 0xff } else { 7 },
        ),
        (0x004b_dcc0, if yes { block(e, &[]) } else { 0 }),
        (0x004b_f220, block(e, &[])),
        (0x004c_8c10, if yes { worn } else { 0 }),
        (0x004f_d3c0, source_owner),
        (0x0050_8100, ONE_AND_HALF),
        (0x0050_8120, TWO),
        (0x0053_7bd0, second),
        (0x0055_b980, if yes { 5 } else { 4 }),
        (0x0058_db10, if yes { form } else { 0 }),
        (0x005a_e380, 1),
        (REFRACTIVE, bit(yes)),
        (EXTRA_LIST, block(e, &[])),
        (0x005f_2420, 7),
        (0x0064_92a0, HALF),
        (0x0065_3270, block(e, &[])),
        (0x0071_7e50, node1),
        (0x007d_f1d0, block(e, &[])),
        (0x0080_4b30, bit(yes)),
        (0x0080_f7d0, 1),
        (0x0081_53a0, THREE_QUARTERS),
        (0x0081_bf80, block(e, &[])),
        (0x0081_e440, block(e, &[])),
        (0x0081_f580, shader),
        (SPELL_TARGET, bit(!yes)),
        (0x0082_5c00, resolved),
        (0x0095_0a60, anim),
        (0x0095_d0b0, bit(yes)),
        (0x0097_4e90, 1),
        (0x00aa_13e0, block(e, &[])),
        (0x008c_1f80, 1),
    ] {
        answer(e, addr, word);
    }

    World {
        actor,
        other,
        process,
        form,
        worn,
        extra: block(e, &[]),
        effect: block(e, &[0, 0, form, setting]),
        flag: block(e, &[0xffff_ffff]),
    }
}

type Words = fn(&mut Engine, &World, &Case) -> Vec<u32>;

trait Common {
    /// One comparison over the world's `variants` (the case's first word): `words` gives the call's
    /// words from the world and the case's further inputs.
    fn on_world(self, variants: &'static [u32], extra: &[Input], words: Words) -> Diff;
}

impl Common for Diff {
    fn on_world(self, variants: &'static [u32], extra: &[Input], words: Words) -> Diff {
        let mut inputs = vec![Input::Of(variants)];
        inputs.extend_from_slice(extra);
        self.family(&AI)
            .family(&leaf::LEAVES)
            .goes_by_address(BY_ADDRESS)
            .inputs(&inputs)
            .setup(move |e, case| {
                let w = world(e, case.word(0));
                words(e, &w, case)
            })
    }
}

#[test]
fn actor_magic_eating_and_alchemy() {
    Diff::new(entry!(0x008c_1cd0, actor_magic::cast_worn_item(Ptr, Ptr) -> bool))
        .on_world(BOTH, &[], |_, w, _| vec![w.actor, w.worn])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    // The item: none, one its slot 0x94 refuses, one it takes.
    Diff::new(entry!(0x008c_1de0, actor_magic::eat(Ptr, Ptr, Ptr, bool)))
        .on_world(
            PLAYERS,
            &[Input::Of(&[0, 1, 2]), Input::Flag],
            |e, w, case| {
                answer_slot(e, w.form, 0, 0x94, u32::from(case.word(1) == 1));
                let item = if case.word(1) == 0 { 0 } else { w.form };
                vec![w.actor, item, w.extra, case.word(2)]
            },
        )
        .run()
        .assert_same();
    // The item's type: neither alchemy type, a potion, an ingredient.
    Diff::new(entry!(
        0x008c_2090,
        actor_magic::cast_alchemy(Ptr, Ptr, bool)
    ))
    .on_world(BOTH, &[Input::Of(&[5, 7, 8]), Input::Flag], |e, w, case| {
        answer_slot(e, w.form, 0, 0x18, case.word(1));
        vec![w.actor, w.form, case.word(2)]
    })
    .control_words(&[MAIN_THREAD])
    .run()
    .assert_same();
}

#[test]
fn actor_magic_hit_and_enchantment_casts() {
    // The hit: the actor's own spell (no item change), the item change's weapon, its non-weapon
    // with the projectile's weapon and the source's object's enchantment, a source of kind 3.
    Diff::new(entry!(
        0x008c_2190,
        actor_magic::cast_on_hit(Ptr, Ptr, Ptr, Ptr, Ptr) -> bool
    ))
    .on_world(PLAYERS, &[Input::Of(&[0, 1, 2, 3])], |e, w, case| {
        let shape = case.word(1);
        let change = if shape == 1 || shape == 2 {
            block(e, &[0, 0, w.form])
        } else {
            0
        };
        if shape == 2 {
            answer(e, TYPE_BYTE, 0x18);
            e.mem.set_u32(w.form + 0x78, 0);
        }
        answer_slot(e, w.other, 0, 0x304, if shape == 3 { 3 } else { 0 });
        let source = if shape == 1 { 0 } else { w.other };
        vec![w.actor, change, w.other, source, w.flag]
    })
    .control_words(&[MAIN_THREAD])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008c_2630,
        actor_magic::cast_enchantment(Ptr, Ptr, u32)
    ))
    .on_world(BOTH, &[Input::Of(&[0x18, 0x1a, 0x28])], |e, w, case| {
        answer(e, TYPE_BYTE, case.word(1));
        vec![w.actor, w.form, 0]
    })
    .control_words(&[MAIN_THREAD])
    .run()
    .assert_same();
}

#[test]
fn actor_magic_permanent_magic() {
    Diff::new(entry!(
        0x008c_26e0,
        actor_magic::cast_permanent_magic(Ptr, bool)
    ))
    .on_world(BOTH, &[Input::Flag], |_, w, case| {
        vec![w.actor, case.word(1)]
    })
    .control_words(&[MAIN_THREAD])
    .run()
    .assert_same();
    // The flag byte's bit 4 decides the first list's dispel.
    Diff::new(entry!(
        0x008c_2b60,
        actor_magic::dispel_permanent_magic(Ptr)
    ))
    .on_world(BOTH, &[Input::Flag], |e, w, case| {
        answer(e, FLAG_TEST, case.word(1));
        vec![w.actor]
    })
    .control_words(&[MAIN_THREAD])
    .run()
    .assert_same();
    Diff::new(entry!(0x008c_2e30, actor_magic::flag_byte_40_bit_4(Ptr) -> bool))
        .on_world(BOTH, &[], |_, w, _| vec![w.form])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008c_2e50,
        actor_magic::preload_permanent_magic(Ptr)
    ))
    .on_world(BOTH, &[], |_, w, _| vec![w.actor])
    .control_words(&[MAIN_THREAD])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008c_30a0,
        actor_magic::unload_permanent_magic(Ptr)
    ))
    .on_world(BOTH, &[], |_, w, _| vec![w.actor])
    .control_words(&[MAIN_THREAD])
    .run()
    .assert_same();
}

#[test]
fn actor_magic_spells() {
    // Whether the target holds the spell already.
    Diff::new(entry!(0x008c_32f0, actor_magic::add_spell(Ptr, Ptr) -> bool))
        .on_world(BOTH, &[Input::Flag], |e, w, case| {
            answer(e, SPELL_TARGET, case.word(1));
            vec![w.actor, w.form]
        })
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    // The spell's kind: a power (2) or not.
    Diff::new(entry!(0x008c_3400, actor_magic::remove_spell(Ptr, Ptr) -> bool))
        .on_world(BOTH, &[Input::Flag, Input::Of(&[2, 0])], |e, w, case| {
            answer(e, SPELL_TARGET, case.word(1));
            answer_slot(e, w.form, 0x18, 0x18, case.word(2));
            vec![w.actor, w.form]
        })
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
}

#[test]
fn actor_magic_caster_virtuals() {
    Diff::new(entry!(0x008c_3530, actor_magic::caster_check_cast(Ptr)))
        .on_world(PLAYERS, &[], |e, w, _| {
            answer_slot(e, w.actor, 0x88, 0x34, w.form);
            vec![w.actor + 0x88]
        })
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(0x008c_3650, actor_magic::caster_casting_object(Ptr) -> u32))
        .on_world(PLAYERS, &[], |_, w, _| vec![w.actor + 0x88])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    // The caster's item or none; its target (an item without children, so the target starts
    // when the process is ready) or none (the item's children are walked).
    Diff::new(entry!(0x008c_3790, actor_magic::caster_step(Ptr)))
        .on_world(BOTH, &[Input::Flag, Input::Flag], |e, w, case| {
            let item = if case.word(1) != 0 { w.form } else { 0 };
            answer_slot(e, w.actor, 0x88, 0x30, item);
            if case.word(2) != 0 {
                answer_slot(e, w.actor, 0x88, 0x34, w.other);
                answer(e, 0x0045_3470, 0);
            }
            vec![w.actor]
        })
        .run()
        .assert_same();
    // A light holder (a new light) or none (the old light is scaled); a target or none.
    Diff::new(entry!(
        0x008c_39b0,
        actor_magic::caster_start_target(Ptr, Ptr)
    ))
    .on_world(BOTH, &[Input::Flag, Input::Flag], |e, w, case| {
        answer_slot(e, w.actor, 0x88, 0x30, w.form);
        let holder = if case.word(1) != 0 {
            block(e, &[0, 0, 0, 0x40])
        } else {
            0
        };
        answer(e, LIGHT_HOLDER, holder);
        let target = if case.word(2) != 0 { w.other } else { 0 };
        vec![w.actor, target]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008c_3fb0,
        actor_magic::caster_process_slot_3c0(Ptr, u32, u8)
    ))
    .on_world(PROCESSES, &[], |_, w, _| vec![w.actor + 0x88, 0x11, 1])
    .control_words(&[MAIN_THREAD])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008c_4020,
        actor_magic::caster_process_slot_3c4(Ptr, u32, u32, u8)
    ))
    .on_world(PROCESSES, &[], |_, w, _| {
        vec![w.actor + 0x88, 0x11, 0x22, 1]
    })
    .control_words(&[MAIN_THREAD])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008c_4470,
        actor_magic::caster_process_slot_3cc(Ptr, u32)
    ))
    .on_world(PROCESSES, &[], |_, w, _| vec![w.actor + 0x88, 0x11])
    .control_words(&[MAIN_THREAD])
    .run()
    .assert_same();
    Diff::new(entry!(0x008c_44c0, actor_magic::caster_process_slot_3d0(Ptr) -> u32))
        .on_world(PROCESSES, &[], |_, w, _| vec![w.actor + 0x88])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008c_4510,
        actor_magic::caster_process_slot_3d4(Ptr, u32)
    ))
    .on_world(PROCESSES, &[], |_, w, _| vec![w.actor + 0x88, 0x11])
    .control_words(&[MAIN_THREAD])
    .run()
    .assert_same();
    Diff::new(entry!(0x008c_45a0, actor_magic::process_slot_3dc(Ptr, u8)))
        .on_world(PROCESSES, &[], |_, w, _| vec![w.actor, 1])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008c_45e0,
        actor_magic::caster_can_cast(Ptr, u32, Ptr, Ptr, u32) -> bool
    ))
    .on_world(&[0], &[Input::Flag], |e, w, case| {
        let out = if case.word(1) != 0 { block(e, &[7]) } else { 0 };
        let count = if case.word(1) != 0 { block(e, &[7]) } else { 0 };
        vec![w.actor + 0x88, w.form, out, count, 0]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008c_4610,
        actor_magic::caster_effectiveness(Ptr, u8, f32) -> f64
    ))
    .on_world(
        &[0],
        &[Input::Flag, Input::Of(&[HALF, SIGNALLING])],
        |_, w, case| vec![w.actor + 0x88, case.word(1), case.word(2)],
    )
    .run()
    .assert_same();
}

#[test]
fn actor_magic_target_virtuals() {
    // The item's type: an ingredient, a potion, a spell of type 5 or another.
    Diff::new(entry!(
        0x008c_40e0,
        actor_magic::target_effect_multiplier(Ptr, Ptr, Ptr, Ptr) -> f32
    ))
    .on_world(BOTH, &[Input::Of(&[8, 7, 5, 1])], |e, w, case| {
        answer_slot(e, w.form, 0, 0x18, case.word(1));
        vec![w.actor + 0x94, w.other + 0x88, w.form, w.effect]
    })
    .run()
    .assert_same();
    // The apply: a ghost with an item of type 5 and of type 4 (its list not hostile), a permanent
    // type, a caster that is no actor, the same `007af430` word, the apply to the player's hit
    // with an OnHitEvent user, an item of type 7, and an enchantment of kind 2 without a holder,
    // with one of type 0x28, of type 0x29 without and with the flag, then of kind 1.
    Diff::new(entry!(
        0x008c_48d0,
        actor_magic::target_apply_effect(Ptr, Ptr, Ptr, Ptr, bool) -> bool
    ))
    .on_world(
        &[YES],
        &[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11])],
        |e, w, case| {
            let c = case.word(1);
            if c < 2 {
                let ghost = block(e, &[]);
                e.mem.set_u32(ghost + 0x44, 0x1000_0000);
                e.mem.set_u32(w.process + 0x2c, ghost);
            }
            let kind = match c {
                1 => 4,
                6 => 7,
                7.. => 6,
                _ => 5,
            };
            answer_slot(e, w.form, 0, 0x18, kind);
            answer(e, 0x0082_30f0, c & 1);
            answer(e, 0x0040_5d80, u32::from(c != 1));
            answer(e, 0x0080_4b30, u32::from(c == 2));
            if c == 3 {
                e.mem.set_u32(CAST_TO, 0);
            }
            e.mem.set_u32(w.actor + 0x20, if c == 4 { 0 } else { 0x33 });
            let caster = w.other + 0x88;
            e.mem.set_u32(PLAYER, if c == 5 { caster } else { w.actor });
            e.mem.set_u32(w.form + 0x34, if c == 11 { 1 } else { 2 });
            let holder = if c == 7 { 0 } else { block(e, &[]) };
            answer(e, 0x0063_9b40, holder);
            answer(e, TYPE_BYTE, if c >= 9 { 0x29 } else { 0x28 });
            e.register(0x005a_c750, action_flag);
            if c == 5 {
                e.add_hook_user(Hook::OnHitEvent, true);
            }
            vec![w.actor + 0x94, caster, w.form, w.effect, u32::from(c == 10)]
        },
    )
    .control_words(&[MAIN_THREAD])
    .run()
    .assert_same();
    // No effect, an ingestible one, one that is not (the pain).
    Diff::new(entry!(0x008c_4ab0, actor_magic::effect_added(Ptr, Ptr)))
        .on_world(PROCESSES, &[Input::Of(&[0, 1, 2])], |e, w, case| {
            answer_slot(e, w.form, 0x3c, 4, u32::from(case.word(1) == 1));
            let effect = if case.word(1) == 0 { 0 } else { w.effect };
            vec![w.actor + 0x94, effect]
        })
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008c_4cb0,
        actor_magic::target_process_slot_5cc(Ptr, Ptr)
    ))
    .on_world(PROCESSES, &[Input::Flag], |_, w, case| {
        let effect = if case.word(1) != 0 { w.effect } else { 0 };
        vec![w.actor + 0x94, effect]
    })
    .control_words(&[MAIN_THREAD])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008c_4d10,
        actor_magic::add_hit_shader_3584(Ptr, u32, u32)
    ))
    .on_world(BOTH, &[], |_, w, _| vec![w.actor + 0x94, 0x11, 0x22])
    .control_words(&[MAIN_THREAD])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008c_4e10,
        actor_magic::add_hit_shader_3580(Ptr, u32, u32)
    ))
    .on_world(BOTH, &[], |_, w, _| vec![w.actor + 0x94, 0x11, 0x22])
    .control_words(&[MAIN_THREAD])
    .run()
    .assert_same();
    Diff::new(entry!(0x008c_4e00, actor_magic::hit_shader_id_3584() -> u32))
        .on_world(&[0], &[], |_, _, _| vec![])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(0x008c_4f00, actor_magic::hit_shader_id_3580() -> u32))
        .on_world(&[0], &[], |_, _, _| vec![])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008c_4f10,
        actor_magic::target_list_slot_38(Ptr, u32)
    ))
    .on_world(BOTH, &[Input::Of(&[5, 0])], |_, w, case| {
        vec![w.actor, case.word(1)]
    })
    .control_words(&[MAIN_THREAD])
    .run()
    .assert_same();
}

#[test]
fn actor_magic_radiation_and_alpha() {
    // The cached multiplier (below 0.0: computed again) and the smaller of the limit and the
    // resistance.
    Diff::new(entry!(
        0x008c_4330,
        actor_magic::radiation_resistance_mult(Ptr) -> f32
    ))
    .on_world(
        BOTH,
        &[
            Input::Of(&[MINUS_ONE, HALF, SIGNALLING]),
            Input::Of(&[HALF, MINUS_ONE]),
        ],
        |e, w, case| {
            e.mem.set_u32(w.actor + 0x19c, case.word(1));
            answer(e, FLOAT_MIN, case.word(2));
            vec![w.actor]
        },
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008c_4400,
        actor_magic::reset_radiation_resistance_mult(Ptr)
    ))
    .on_world(
        &[0],
        &[Input::Of(&[MINUS_ONE, SIGNALLING])],
        |e, w, case| {
            e.mem.set_u32(RADIATION_RESET, case.word(1));
            vec![w.actor]
        },
    )
    .run()
    .assert_same();
    // Refractive or not; the process busy (its word at +0x28) or not.
    Diff::new(entry!(0x008c_4640, actor_magic::update_alpha(Ptr)))
        .on_world(ALL, &[Input::Flag, Input::Flag], |e, w, case| {
            answer(e, REFRACTIVE, case.word(1));
            e.mem.set_u32(w.process + 0x28, case.word(2));
            vec![w.actor]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008c_4790,
        actor_magic::set_process_alpha(Ptr, f32)
    ))
    .on_world(
        &[0, NO_PROCESS],
        &[Input::Flag, Input::Of(&[HALF, SIGNALLING])],
        |e, w, case| {
            e.mem.set_u32(w.process + 0x28, case.word(1));
            vec![w.actor, case.word(2)]
        },
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x008c_47d0, actor_magic::set_alpha_2b0(Ptr, f32)))
        .on_world(&[0], &[Input::Of(&[HALF, SIGNALLING])], |_, w, case| {
            vec![w.process, case.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x008c_47f0, actor_magic::process_alpha(Ptr) -> f32))
        .on_world(&[0, NO_PROCESS], &[Input::Flag], |e, w, case| {
            e.mem.set_u32(w.process + 0x28, case.word(1));
            vec![w.actor]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x008c_4830, actor_magic::alpha_2b0(Ptr) -> f32))
        .on_world(&[0], &[], |_, w, _| vec![w.process])
        .run()
        .assert_same();
    Diff::new(entry!(0x008c_4850, actor_magic::alpha_mult(Ptr) -> f32))
        .on_world(&[0, NO_PROCESS], &[], |_, w, _| vec![w.actor])
        .run()
        .assert_same();
    Diff::new(entry!(0x008c_4890, actor_magic::set_alpha_mult(Ptr, f32)))
        .on_world(
            &[0, NO_PROCESS],
            &[Input::Of(&[HALF, SIGNALLING])],
            |_, w, case| vec![w.actor, case.word(1)],
        )
        .run()
        .assert_same();
}

/// The cast power key: none, the first power's, the second power's.
fn key(w: &World, case: &Case) -> u32 {
    [0, w.form, w.other][case.word(1) as usize]
}

#[test]
fn actor_magic_cast_powers_and_refraction() {
    Diff::new(entry!(0x008c_5000, actor_magic::find_cast_power(Ptr, Ptr) -> u32))
        .on_world(BOTH, &[Input::Of(&[0, 1, 2])], |_, w, case| {
            vec![w.actor, key(w, case)]
        })
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(0x008c_4fe0, actor_magic::has_cast_power(Ptr, Ptr) -> bool))
        .on_world(BOTH, &[Input::Of(&[0, 1, 2])], |_, w, case| {
            vec![w.actor, key(w, case)]
        })
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008c_4f90,
        actor_magic::remove_cast_power(Ptr, Ptr)
    ))
    .on_world(BOTH, &[Input::Of(&[0, 1, 2])], |_, w, case| {
        vec![w.actor, key(w, case)]
    })
    .control_words(&[MAIN_THREAD])
    .run()
    .assert_same();
    Diff::new(entry!(0x008c_5090, actor_magic::delete_cast_powers(Ptr)))
        .on_world(BOTH, &[], |_, w, _| vec![w.actor])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008c_50f0,
        actor_magic::set_refraction(Ptr, u8, f32)
    ))
    .on_world(
        PROCESSES,
        &[Input::Flag, Input::Of(FLOATS)],
        |_, w, case| vec![w.actor, case.word(1), case.word(2)],
    )
    .run()
    .assert_same();
    // The extra data list: none or one.
    Diff::new(entry!(0x008c_51c0, actor_magic::is_refractive(Ptr) -> bool))
        .on_world(BOTH, &[Input::Flag], |e, w, case| {
            if case.word(1) == 0 {
                answer(e, EXTRA_LIST, 0);
            }
            vec![w.actor]
        })
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
}
