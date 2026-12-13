//! The differential tests of the AI family's `PlayerCharacter` part 3 (`engine_typed::ai::
//! playercharacter_p3`) against their translations in `engine-fallout-ai`'s `playercharacter_p3`:
//! the player's charge message, door-space map, picker, gun wobble, perks, action list, image space
//! instances, notes, perceived actors, terminal access and aim offsets, each run against the
//! translation it replaces.
//!
//! The world: a `PlayerCharacter` block (0xe50 bytes) with its fields from the seed, a process, a
//! perceived-actors list, an action list, a vtable of stand-in slots (each logs its words and
//! answers the object's word for it), and every callee the native code reaches registered as a
//! stand-in that logs its words and answers 0 unless a test says otherwise. The globals the code
//! reads are mapped pages, zeroed except what a test writes.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::ai::{playercharacter_p3, AI};

/// The player singleton, the frame timer's float and the player's extra data.
const PLAYER: u32 = 0x011d_ea3c;
const FRAME_TIME: u32 = 0x011f_6394 + 0xc;

/// A vtable of stand-in slots: slot `s` holds `VT_FN + s`, whose stand-in answers the object's
/// word at `VT_SLOTS + s`.
const VT_FN: u32 = 0x00ff_4000;
const VT_SLOTS: u32 = 0x800;

/// The log (a count, then tag and word pairs) and the stand-ins' answers (one word a tag).
const LOG: u32 = 0x0300_0000;
const ANSWERS: u32 = LOG + 0x3f00;

/// The pages the native code reads globals from: every data constant of the module.
const PAGES: &[u32] = &[
    0x0101_2000,
    0x0101_3000,
    0x0101_6000,
    0x0101_a000,
    0x0101_e000,
    0x0101_f000,
    0x0102_0000,
    0x0102_1000,
    0x0102_3000,
    0x0102_9000,
    0x0102_c000,
    0x0102_e000,
    0x0104_e000,
    0x0107_2000,
    0x0107_7000,
    0x0108_4000,
    0x0108_a000,
    0x0108_b000,
    0x0118_3000,
    0x0118_9000,
    0x0118_a000,
    0x011a_3000,
    0x011a_9000,
    0x011c_5000,
    0x011c_d000,
    0x011c_e000,
    0x011c_f000,
    0x011d_3000,
    0x011d_e000,
    0x011e_0000,
    0x011f_1000,
    0x011f_2000,
    0x011f_4000,
    0x011f_6000,
    0x011f_9000,
    0x0126_7000,
    0x0126_8000,
];

/// The seeds every test sweeps.
const SEEDS: [u32; 64] = seeds();

const fn seeds() -> [u32; 64] {
    let mut s = [0u32; 64];
    let mut i = 0;
    while i < 64 {
        s[i] = i as u32 + 1;
        i += 1;
    }
    s
}

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn log(e: &mut Engine, tag: u32, word: u32) {
    let n = e.mem.u32(LOG);
    if n >= 0x7c0 {
        return;
    }
    e.mem.set_u32(LOG + 4 + 8 * n, tag);
    e.mem.set_u32(LOG + 8 + 8 * n, word);
    e.mem.set_u32(LOG, n + 1);
}

fn log_words(e: &mut Engine, tag: u32, a: &[u32]) {
    for (i, w) in (0u32..).zip(a) {
        log(e, tag | (i << 16), *w);
    }
}

/// A stand-in that logs its words and answers 0.
fn generic(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, 0x400, a);
    Ret::default()
}

/// A stand-in for a vtable slot: logs the slot and its words, answers the object's word for it.
fn slot<const SLOT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, 0x8000 | SLOT, a);
    let vt = e.mem.u32(a[0]);
    ret(e.mem.u32(vt + VT_SLOTS + SLOT))
}

/// An object of `size` bytes with its own vtable of stand-in slots.
fn object(e: &mut Engine, size: u32) -> u32 {
    let vt = e.mem.alloc(2 * VT_SLOTS);
    for at in (0..VT_SLOTS).step_by(4) {
        e.mem.set_u32(vt + at, VT_FN + at);
    }
    let o = e.mem.alloc(size);
    e.mem.set_u32(o, vt);
    o
}

fn answer(e: &mut Engine, object: u32, slot: u32, word: u32) {
    let vt = e.mem.u32(object);
    e.mem.set_u32(vt + VT_SLOTS + slot, word);
}

/// A `BSSimpleList` node holding `item` and `next`.
fn node(e: &mut Engine, item: u32, next: u32) -> u32 {
    let n = e.mem.alloc(8);
    e.mem.set_u32(n, item);
    e.mem.set_u32(n + 4, next);
    n
}

/// The world of a seed: the player, its process, lists and objects, the globals mapped, and every
/// callee the module reaches registered as a stand-in.
struct World {
    player: u32,
    process: u32,
    actor: u32,
    entry: u32,
    action: u32,
    extra: u32,
    perceived: u32,
    actions: u32,
}

fn world(e: &mut Engine, seed: u32) -> World {
    stand_ins(e);
    let player = e.mem.alloc(0xe50);
    let own_vt = e.mem.alloc(2 * VT_SLOTS);
    e.mem.set_u32(player, own_vt);
    let vt = e.mem.u32(player);
    for at in (0..VT_SLOTS).step_by(4) {
        e.mem.set_u32(vt + at, VT_FN + at);
    }
    let process = object(e, 0x100);
    let actor = object(e, 0x100);
    let entry = e.mem.alloc(8);
    e.mem.set_u32(entry, actor);
    let action = e.mem.alloc(0x10);
    let extra = e.mem.alloc(0x20);
    let perceived = e.mem.alloc(8);
    let actions = e.mem.alloc(8);
    e.mem.set_u32(perceived, entry);
    e.mem.set_u32(actions, action);
    e.mem.set_u32(extra + 0xc, perceived);
    e.mem.set_u32(player + 0x68, process);
    let mover = object(e, 0x80);
    e.mem.set_u32(player + 0x190, mover);
    e.mem.set_u32(player + 0x60c, actions);
    let ironsights = object(e, 0x40);
    e.mem.set_u32(player + 0x5ec, ironsights);
    let vats_dof = object(e, 0x40);
    e.mem.set_u32(player + 0x5f0, vats_dof);
    let vats_drb = object(e, 0x40);
    e.mem.set_u32(player + 0x5f4, vats_drb);
    e.mem.set_u32(player + 0xd2c, actor);
    e.mem.set_u32(player + 0xd48, perceived);
    let caster = object(e, 0x20);
    e.mem.set_u32(player + 0x88, caster);
    let animation = object(e, 0x40);
    e.mem.set_u32(player + 0x690, animation);
    e.mem.set_u8(player + 0x86c, (seed & 1) as u8);
    e.mem.set_u8(player + 0x64a, ((seed >> 1) & 1) as u8);
    e.mem.set_u32(player + 0x228, seed);
    e.mem.set_u32(player + 0x22c, seed | 1);
    e.mem.set_u32(player + 0x230, seed.wrapping_mul(3));
    e.mem.set_u32(player + 0x234, seed.wrapping_mul(5));
    e.mem.set_u32(player + 0xd4c, seed);
    e.mem.set_u8(player + 0xd54, (seed & 1) as u8);
    e.mem.set_u32(PLAYER, player);
    e.mem.set_u32(
        FRAME_TIME,
        [0x3c88_8889, 0x3dcc_cccd, 0, 0x7fc0_0000][(seed % 4) as usize],
    );
    // The stand-ins' answers: a word a tag, from the seed.
    for tag in 0u32..0x40 {
        e.mem.set_u32(
            ANSWERS + 4 * tag,
            seed.wrapping_mul(0x9e37).wrapping_add(tag),
        );
    }
    World {
        player,
        process,
        actor,
        entry,
        action,
        extra,
        perceived,
        actions,
    }
}

/// The addresses of this batch's functions: registered by the AI family, never doubled.
const FAMILY: &[u32] = &[
    0x0096_27f0,
    0x0096_2810,
    0x0096_2850,
    0x0096_2880,
    0x0096_2950,
    0x0096_2cb0,
    0x0096_2cd0,
    0x0096_2de0,
    0x0096_3730,
    0x0096_3790,
    0x0096_3900,
    0x0096_39e0,
    0x0096_3a50,
    0x0096_3b00,
    0x0096_3b20,
    0x0096_3ba0,
    0x0096_3ce0,
    0x0096_3d60,
    0x0096_3eb0,
    0x0096_4100,
    0x0096_4190,
    0x0096_50a0,
    0x0096_5240,
    0x0096_5250,
    0x0096_5270,
    0x0096_5580,
    0x0096_55a0,
    0x0096_55e0,
    0x0096_5620,
    0x0096_6980,
    0x0096_69c0,
    0x0096_6a00,
    0x0096_6a20,
    0x0096_6a40,
    0x0096_6a50,
    0x0096_6a70,
    0x0096_6b80,
    0x0096_6bb0,
    0x0096_6c10,
    0x0096_6c60,
    0x0096_6d70,
    0x0096_6e00,
    0x0096_6e50,
    0x0096_6ea0,
    0x0096_6f20,
    0x0096_7090,
    0x0096_70f0,
    0x0096_7160,
    0x0096_7220,
    0x0096_7290,
    0x0096_7350,
    0x0096_73d0,
    0x0096_7700,
    0x0096_7730,
];

/// The members of the leaf family: registered by it, never doubled.
const LEAF: &[u32] = &[
    0x0055_9450,
    0x0072_6070,
    0x0044_ddc0,
    0x0084_e3a0,
    0x007a_f430,
    0x0045_cd60,
    0x0067_1d10,
    0x008d_8520,
    0x0043_7bb0,
    0x0068_15c0,
    0x0040_fbe0,
    0x00ac_bb70,
    0x00e7_cd40,
    0x0041_6870,
    0x0043_d450,
    0x0087_7a30,
    0x0044_0d80,
    0x0044_0da0,
    0x0057_6d30,
    0x0045_6630,
    0x0082_56d0,
    0x004e_20c0,
    0x004b_6190,
    0x0049_da80,
    0x00ed_5abb,
    0x00ed_2795,
    0x00ed_5ae4,
    0x00ed_2808,
    0x00e8_90c0,
];

/// Every address the module calls by address, minus the family members.
const CALLEES: &[u32] = &[
    0x0040_1000,
    0x0040_1030,
    0x0040_1170,
    0x0040_19b0,
    0x0040_37b0,
    0x0040_37d0,
    0x0040_3df0,
    0x0040_3e20,
    0x0040_6f60,
    0x0040_8840,
    0x0040_8da0,
    0x0041_81e0,
    0x0041_8520,
    0x0042_2700,
    0x0043_01b0,
    0x0043_9090,
    0x0043_9e90,
    0x0043_9ef0,
    0x0043_9f50,
    0x0043_b230,
    0x0043_f8d0,
    0x0043_fcd0,
    0x0044_6390,
    0x0045_0410,
    0x0045_2dc0,
    0x0045_3700,
    0x0045_3a70,
    0x0045_7990,
    0x0045_79e0,
    0x0045_8b30,
    0x0045_8b50,
    0x0045_bad0,
    0x0045_bb80,
    0x0046_10d0,
    0x0046_1130,
    0x0047_02f0,
    0x0047_6b70,
    0x0047_81b0,
    0x0048_3710,
    0x0048_cee0,
    0x0049_94f0,
    0x004a_0c10,
    0x004a_ae30,
    0x004a_d010,
    0x004a_d030,
    0x004b_13c0,
    0x004b_1460,
    0x004b_4500,
    0x004b_45b0,
    0x004b_5530,
    0x004b_9ba0,
    0x004b_d8d0,
    0x004b_da70,
    0x004e_4470,
    0x004e_44b0,
    0x004e_4600,
    0x004f_0110,
    0x004f_d400,
    0x004f_d420,
    0x0050_0940,
    0x0050_1760,
    0x0050_1870,
    0x0050_1990,
    0x0050_1a10,
    0x0050_1a30,
    0x0050_1ae0,
    0x0050_4e60,
    0x0050_7d80,
    0x0052_4c40,
    0x0052_4d10,
    0x0052_5b20,
    0x0052_93f0,
    0x0052_a150,
    0x0052_a780,
    0x0053_30e0,
    0x0056_4db0,
    0x0057_23b0,
    0x0057_c850,
    0x005a_03f0,
    0x005a_e380,
    0x005a_e3d0,
    0x005b_5e40,
    0x005b_bd60,
    0x005d_43c0,
    0x005e_5130,
    0x005e_b6a0,
    0x005e_b800,
    0x005f_2440,
    0x005f_65d0,
    0x0062_bc90,
    0x0062_bfb0,
    0x0062_f2f0,
    0x0063_2d20,
    0x0063_f790,
    0x0063_f7b0,
    0x0064_50c0,
    0x0065_3270,
    0x0066_b0d0,
    0x0066_ef50,
    0x0068_38b0,
    0x0069_3d50,
    0x0069_ef80,
    0x006b_7f20,
    0x0070_3c00,
    0x0070_4470,
    0x0070_52f0,
    0x0070_5990,
    0x0070_5fc0,
    0x0078_d900,
    0x007a_7eb0,
    0x007d_d710,
    0x007f_a310,
    0x0082_2b90,
    0x0082_4400,
    0x0084_d030,
    0x0084_d310,
    0x0087_7720,
    0x0088_b880,
    0x008a_0d10,
    0x008b_0dd0,
    0x008b_bc10,
    0x008c_17c0,
    0x008d_6970,
    0x008d_80e0,
    0x008d_8b80,
    0x0090_5330,
    0x0093_1d30,
    0x0093_1e50,
    0x0093_ccd0,
    0x0095_0a60,
    0x0096_8670,
    0x009a_6e90,
    0x009a_7d50,
    0x009a_8f00,
    0x009c_3f50,
    0x009c_71c0,
    0x009e_9d00,
    0x009e_a360,
    0x009e_e040,
    0x00a2_4660,
    0x00a5_92c0,
    0x00a5_9540,
    0x00aa_13e0,
    0x00ad_7550,
    0x00ad_8830,
    0x00c6_fa20,
    0x00c8_ffd0,
    0x00c9_0090,
    0x00e9_8e10,
    0x00e9_8e20,
    0x00ec_43fb,
];

/// Maps the pages and registers the stand-ins, once per engine.
fn stand_ins(e: &mut Engine) {
    e.map(LOG, 0x4000);
    // The zero page: a null pointer reads (and writes) zeros, as the doubles' answers leave it.
    e.map(0, 0x1000);
    for page in PAGES {
        e.map(*page, 0x1000);
    }
    for addr in CALLEES {
        e.register(*addr, generic);
    }
    // Every slot of a stand-in vtable is a stand-in too; the zero page's first word is a vtable,
    // so a slot call on a null object lands on one as well.
    for at in (0..VT_SLOTS).step_by(4) {
        e.register(VT_FN + at, generic);
    }
    e.mem.set_u32(0, VT_FN);
    macro_rules! slots {
        ($($s:literal)*) => { $( e.register(VT_FN + $s, slot::<$s>); )* };
    }
    slots!(0x0 0xc 0x10 0x20 0x24 0x100 0x148 0x180 0x1d0 0x1e4 0x1f4 0x22c 0x2bc 0x454);
}

/// The common part of every test here: this family and the leaf family on, nothing by address.
trait Common {
    fn common(self) -> Diff;
}

impl Common for Diff {
    fn common(self) -> Diff {
        self.family_with_doubles(&AI).family(&leaf::LEAVES)
    }
}

#[test]
fn pc_p3_stand_ins_do_not_double_family_members() {
    for addr in CALLEES {
        assert!(!FAMILY.contains(addr), "{addr:08x} is this family's");
        assert!(!LEAF.contains(addr), "{addr:08x} is the leaf family's");
    }
}

#[test]
fn pc_p3_charge_message_and_door_space() {
    Diff::new(entry!(0x0096_27f0, playercharacter_p3::fn_009627f0(Ptr<_>)))
        .common()
        .inputs(&[Input::Of(&SEEDS)])
        .setup(|e, case| vec![world(e, case.word(0)).player])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x0096_2810,
        playercharacter_p3::fn_00962810(Ptr<_>, Ptr) -> u8
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Flag])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        let form = if case.word(1) != 0 {
            let form = object(e, 0x20);
            e.mem.set_u32(form + 0xc, case.word(0));
            form
        } else {
            0
        };
        e.register(0x0057_c850, |e: &mut Engine, a| {
            log_words(e, 0x501, a);
            e.mem.set_u8(a[2], (e.mem.u32(a[1]) & 0xff) as u8);
            Ret::default()
        });
        vec![w.player, form]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0096_2850,
        playercharacter_p3::fn_00962850(Ptr<_>, Ptr, u8)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Flag])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        let form = if case.word(1) != 0 {
            let form = object(e, 0x20);
            e.mem.set_u32(form + 0xc, case.word(0));
            form
        } else {
            0
        };
        vec![w.player, form, u32::from((case.word(0) & 0x7f) as u8)]
    })
    .run()
    .assert_same();
}

#[test]
fn pc_p3_picker_bytes() {
    Diff::new(entry!(
        0x0096_2cb0,
        playercharacter_p3::fn_00962cb0(Ptr, u8)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Flag])
    .setup(|e, case| {
        stand_ins(e);
        let o = object(e, 0x40);
        vec![o, u32::from((case.word(0) & 1) as u8)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0096_2cd0,
        playercharacter_p3::fn_00962cd0(Ptr, u32)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Flag])
    .setup(|e, case| {
        stand_ins(e);
        let o = object(e, 0x40);
        vec![o, if case.word(1) != 0 { case.word(0) } else { 0 }]
    })
    .run()
    .assert_same();
}

#[test]
fn pc_p3_small_getters_and_setters() {
    Diff::new(entry!(0x0096_3b00, playercharacter_p3::fn_00963b00(Ptr)))
        .common()
        .inputs(&[Input::Of(&SEEDS)])
        .setup(|e, case| {
            stand_ins(e);
            let o = object(e, 0x20);
            e.mem.set_u32(0x0101_2054, case.word(0));
            vec![o]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x0096_5240, playercharacter_p3::fn_00965240(u8)))
        .common()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            stand_ins(e);
            vec![(case.word(0) & 1) as u8 as u32]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x0096_5250,
        playercharacter_p3::fn_00965250(Ptr, f32)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::F32])
    .setup(|e, case| {
        stand_ins(e);
        let o = object(e, 0x40);
        vec![o, case.f32(1).to_bits()]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0096_5580,
        playercharacter_p3::fn_00965580(Ptr, f32)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::F32])
    .setup(|e, case| {
        stand_ins(e);
        let o = object(e, 0x40);
        vec![o, case.f32(1).to_bits()]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0096_6a00,
        playercharacter_p3::fn_00966a00(Ptr, f32)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::F32])
    .setup(|e, case| {
        stand_ins(e);
        let o = object(e, 0x40);
        vec![o, case.f32(1).to_bits()]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0096_6a20,
        playercharacter_p3::fn_00966a20(Ptr) -> f32
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS)])
    .setup(|e, case| {
        stand_ins(e);
        let o = object(e, 0x100);
        e.mem.set_u32(o + 0xec, case.word(0));
        vec![o]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x0096_6a40, playercharacter_p3::fn_00966a40() -> f32))
        .common()
        .inputs(&[Input::Of(&SEEDS)])
        .setup(|e, case| {
            stand_ins(e);
            e.mem.set_u32(0x011f_1c00, case.word(0));
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x0096_7700, playercharacter_p3::fn_00967700(Ptr) -> bool))
        .common()
        .inputs(&[Input::Of(&SEEDS)])
        .setup(|e, case| {
            stand_ins(e);
            let o = object(e, 0x200);
            e.mem.set_u8(o + 0x160, (case.word(0) & 1) as u8);
            e.mem.set_u8(o + 0x161, ((case.word(0) >> 1) & 1) as u8);
            vec![o]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x0096_6980,
        playercharacter_p3::fn_00966980(Ptr) -> f32
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS)])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        let o = object(e, 0x100);
        e.mem.set_u32(o + 0x64, case.word(0));
        e.mem.set_u32(ANSWERS + 4 * 0x3f, case.word(0) & 1);
        e.register(0x004f_d420, |e: &mut Engine, a| {
            log_words(e, 0x502, a);
            ret(e.mem.u32(ANSWERS + 4 * 0x3f))
        });
        let _ = w;
        vec![o]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0096_3ba0,
        playercharacter_p3::fn_00963ba0(Ptr<_>, u8, u8) -> Ptr
    ))
    .common()
    .inputs(&[
        Input::Of(&SEEDS),
        Input::Of(&[0, 1, 0x49, 0x4a]),
        Input::Flag,
    ])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        vec![w.player, case.word(1) as u8 as u32, case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn pc_p3_perceived_list() {
    Diff::new(entry!(
        0x0096_7090,
        playercharacter_p3::player_character_is_actor_perceived(Ptr<_>, u32) -> Ptr
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Flag])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        let entry = e.mem.alloc(8);
        e.mem.set_u32(entry, w.actor);
        e.mem.set_u32(w.perceived, entry);
        vec![w.player, if case.word(1) != 0 { w.actor } else { 0 }]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0096_70f0,
        playercharacter_p3::fn_009670f0(Ptr<_>, u32) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Flag])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        e.mem.set_u8(w.entry + 5, (case.word(1) & 1) as u8);
        vec![w.player, w.actor]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0096_7220,
        playercharacter_p3::player_character_change_perceived_actor_hostile_status(Ptr<_>, u32, u8)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Flag])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        vec![w.player, w.actor, (case.word(1) & 1) as u8 as u32]
    })
    .run()
    .assert_same();
}

/// The list node of a perk entry, from the player's perk list `at`.
fn perk_entry(e: &mut Engine, at: u32, perk: u32, rank: u8) -> u32 {
    let data = e.mem.alloc(8);
    e.mem.set_u32(data, perk);
    e.mem.set_u8(data + 4, rank);
    let node = node(e, data, 0);
    e.mem.set_u32(at, e.mem.u32(node));
    e.mem.set_u32(at + 4, e.mem.u32(node + 4));
    data
}

#[test]
fn pc_p3_perk_lists() {
    Diff::new(entry!(
        0x0096_3790,
        playercharacter_p3::fn_00963790(Ptr<_>, u32, u8, u8)
    ))
    .common()
    .inputs(&[
        Input::Of(&SEEDS),
        Input::Of(&[0, 7]),
        Input::Of(&[0, 1, 2]),
        Input::Flag,
    ])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        let companion = (case.word(3) & 1) as u8;
        let at = w.player + if companion != 0 { 0xad4 } else { 0x87c };
        if case.word(2) != 0 {
            perk_entry(e, at, case.word(1), (case.word(2) & 3) as u8);
        }
        vec![w.player, case.word(1), case.word(2), u32::from(companion)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0096_3900,
        playercharacter_p3::fn_00963900(Ptr<_>, u32, u8)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Of(&[0, 7]), Input::Flag])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        let companion = (case.word(2) & 1) as u8;
        let at = w.player + if companion != 0 { 0xad4 } else { 0x87c };
        if case.word(0) & 1 != 0 {
            perk_entry(e, at, case.word(1), 3);
        }
        vec![w.player, case.word(1), u32::from(companion)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0096_39e0,
        playercharacter_p3::fn_009639e0(Ptr<_>, u32, u8) -> u8
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Of(&[0, 7]), Input::Flag])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        let companion = (case.word(2) & 1) as u8;
        let at = w.player + if companion != 0 { 0xad4 } else { 0x87c };
        if case.word(0) & 1 != 0 {
            perk_entry(e, at, case.word(1), (case.word(0) & 3) as u8);
        }
        vec![w.player, case.word(1), u32::from(companion)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0096_3a50,
        playercharacter_p3::fn_00963a50(Ptr<_>, Ptr, u8)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Flag, Input::Flag])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        let form = if case.word(1) != 0 {
            let form = object(e, 0x20);
            answer(e, form, 0x10, case.word(2) & 3);
            form
        } else {
            0
        };
        vec![w.player, form, (case.word(2) & 1) as u32]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0096_3b20,
        playercharacter_p3::fn_00963b20(Ptr<_>, Ptr, u8)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Flag, Input::Flag])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        let form = if case.word(1) != 0 {
            let form = object(e, 0x20);
            answer(e, form, 0x10, case.word(2) & 3);
            form
        } else {
            0
        };
        vec![w.player, form, (case.word(2) & 1) as u32]
    })
    .run()
    .assert_same();
}

/// A list of `count` actions (type `kind`, timer, object), the last entry's next node null;
/// answers the list and its first action.
fn action_list(e: &mut Engine, count: u32, kind: u32, object: u32) -> (u32, u32) {
    let list = e.mem.alloc(8);
    let mut head = list;
    let mut first = 0;
    for i in 0..count.max(1) {
        let action = e.mem.alloc(0x10);
        e.mem.set_u32(action, kind.wrapping_add(i));
        e.mem.set_f32(action + 4, if i == 0 { 1.0 } else { 0.0 });
        e.mem.set_u32(action + 8, object.wrapping_add(i));
        let n = node(e, action, 0);
        if i == 0 {
            first = action;
            e.mem.set_u32(head, e.mem.u32(n));
            e.mem.set_u32(head + 4, e.mem.u32(n + 4));
            head = n;
        } else {
            e.mem.set_u32(head + 4, n);
            head = n;
        }
    }
    (list, first)
}

#[test]
fn pc_p3_action_list() {
    Diff::new(entry!(
        0x0096_3ce0,
        playercharacter_p3::fn_00963ce0(Ptr<_>, u32) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        let (list, _) = action_list(e, (case.word(0) % 3) + 1, case.word(1), 0x4000);
        e.mem.set_u32(w.player + 0x60c, list);
        vec![w.player, case.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0096_3d60,
        playercharacter_p3::fn_00963d60(Ptr<_>, u32)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Flag])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        let (list, first) = action_list(e, (case.word(0) % 3) + 1, 1, 0x4000);
        e.mem.set_u32(w.player + 0x60c, list);
        vec![w.player, if case.word(1) != 0 { first } else { 0 }]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0096_4100,
        playercharacter_p3::player_character_get_player_action(Ptr<_>, u32) -> Ptr
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        let (list, _) = action_list(e, (case.word(0) % 3) + 1, 1, 0x4000);
        e.mem.set_u32(w.player + 0x60c, list);
        vec![w.player, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn pc_p3_action_list_add() {
    Diff::new(entry!(
        0x0096_3eb0,
        playercharacter_p3::fn_00963eb0(Ptr<_>, u32, f32, u32)
    ))
    .common()
    .inputs(&[
        Input::Of(&SEEDS),
        Input::Of(&[0, 1]),
        Input::F32,
        Input::Flag,
    ])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        e.mem.set_u32(ANSWERS + 4 * 0x3e, case.word(1) & 1);
        if case.word(3) != 0 {
            e.register(0x0040_1000, |e: &mut Engine, a| {
                log_words(e, 0x504, a);
                ret(e.mem.alloc(a[0].max(4)))
            });
        }
        vec![w.player, case.word(1), case.f32(2).to_bits(), 0x4000]
    })
    .run()
    .assert_same();
}

#[test]
fn pc_p3_extra_data_walk() {
    Diff::new(entry!(0x0096_2880, playercharacter_p3::fn_00962880(Ptr<_>)))
        .common()
        .inputs(&[Input::Of(&SEEDS)])
        .setup(|e, case| {
            let w = world(e, case.word(0));
            let extra = e.mem.alloc(0x20);
            let item = e.mem.alloc(0x80);
            e.mem.set_u32(item + 0x68, w.process);
            let second = node(e, item, 0);
            let first = node(e, item, second);
            e.mem.set_u32(extra + 0xc, first);
            e.register(0x005d_43c0, |e: &mut Engine, a| {
                log_words(e, 0x506, a);
                ret(e.mem.u32(ANSWERS + 4 * 0x3d))
            });
            e.mem.set_u32(ANSWERS + 4 * 0x3d, extra);
            e.register(0x0042_2700, |e: &mut Engine, a| {
                log_words(e, 0x507, a);
                ret(a[0])
            });
            vec![w.player]
        })
        .run()
        .assert_same();
}

#[test]
fn pc_p3_picker_pick() {
    Diff::new(entry!(
        0x0096_2950,
        playercharacter_p3::fn_00962950(Ptr<_>, u32) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Flag])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        e.mem.set_u32(0x011e_0d64, 0);
        e.mem.set_u32(0x0104_e0e8, 0x3f80_0000);
        e.mem.set_u32(0x0108_b3f0, 0x4000_0000);
        e.mem.set_u32(ANSWERS + 4 * 0x3e, case.word(1) & 1);
        e.register(0x00e9_8e20, |e: &mut Engine, a| {
            log_words(e, 0x508, a);
            ret(e.mem.u32(ANSWERS + 4 * 0x3e))
        });
        let target = object(e, 0x80);
        vec![w.player, if case.word(1) != 0 { target } else { 0 }]
    })
    .run()
    .assert_same();
}

#[test]
fn pc_p3_auto_aim_actor() {
    Diff::new(entry!(
        0x0096_3730,
        playercharacter_p3::fn_00963730(Ptr<_>) -> Ptr
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Flag])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        let actor = object(e, 0x100);
        answer(e, actor, 0x1d0, case.word(1) & 1);
        e.mem
            .set_u32(w.player + 0xd2c, if case.word(1) != 0 { actor } else { 0 });
        vec![w.player]
    })
    .run()
    .assert_same();
}

#[test]
fn pc_p3_mover_and_image_space_instances() {
    Diff::new(entry!(0x0096_4190, playercharacter_p3::fn_00964190(Ptr<_>)))
        .common()
        .inputs(&[Input::Of(&SEEDS), Input::Flag])
        .setup(|e, case| {
            let w = world(e, case.word(0));
            if case.word(1) == 0 {
                e.mem.set_u32(w.player + 0x190, 0);
            }
            vec![w.player]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x0096_55a0,
        playercharacter_p3::player_character_stop_iron_sights_image_space(Ptr<_>)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Flag])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        if case.word(1) == 0 {
            e.mem.set_u32(w.player + 0x5ec, 0);
        }
        vec![w.player]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x0096_55e0, playercharacter_p3::fn_009655e0(Ptr<_>)))
        .common()
        .inputs(&[Input::Of(&SEEDS), Input::Flag])
        .setup(|e, case| {
            let w = world(e, case.word(0));
            if case.word(1) == 0 {
                e.mem.set_u32(w.player + 0x5f0, 0);
            }
            vec![w.player]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x0096_69c0,
        playercharacter_p3::fn_009669c0(Ptr) -> f32
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS)])
    .setup(|e, case| {
        stand_ins(e);
        let o = object(e, 0x100);
        e.mem.set_u32(o + 0xcc, case.word(0));
        e.mem.set_u32(o + 0xd0, case.word(0).wrapping_mul(3));
        vec![o]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0096_6a50,
        playercharacter_p3::fn_00966a50(Ptr<_>) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS)])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        vec![w.player]
    })
    .run()
    .assert_same();
}

#[test]
fn pc_p3_image_space_updates() {
    Diff::new(entry!(
        0x0096_50a0,
        playercharacter_p3::player_character_update_image_space_ironsights(Ptr<_>)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Flag])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        if case.word(1) == 0 {
            e.mem.set_u32(w.player + 0x5ec, 0);
        }
        e.mem.set_u32(ANSWERS + 4 * 0x3e, case.word(0) & 1);
        e.register(0x008b_bc10, |e: &mut Engine, a| {
            log_words(e, 0x509, a);
            ret(e.mem.u32(ANSWERS + 4 * 0x3e))
        });
        e.register(0x0084_d030, |e: &mut Engine, a| {
            log_words(e, 0x50a, a);
            Ret {
                st0: f64::from(f32::from_bits(e.mem.u32(FRAME_TIME))),
                ..Ret::default()
            }
        });
        vec![w.player]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0096_5270,
        playercharacter_p3::player_character_update_image_space_vats(Ptr<_>)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Flag])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        if case.word(1) == 0 {
            e.mem.set_u32(w.player + 0x5f0, 0);
            e.mem.set_u32(w.player + 0x5f4, 0);
        }
        e.mem.set_u32(0x011f_2250 + 8, case.word(0) % 5);
        let target = object(e, 0x100);
        answer(e, target, 0x1f4, 0x4000);
        e.mem
            .set_u32(0x011f_21cc, if case.word(1) != 0 { target } else { 0 });
        vec![w.player]
    })
    .run()
    .assert_same();
}

/// The x87 angle constants the aim code reads, as the exe holds them: without them the wrap
/// loops spin (a zero turn while the angle is below the low limit).
fn aim_constants(e: &mut Engine) {
    let pi = std::f64::consts::PI;
    e.mem.set_u64(0x0101_ff40, pi.to_bits());
    e.mem.set_u64(0x0101_ff48, (2.0 * pi).to_bits());
    e.mem.set_u64(0x0101_ff58, (-pi).to_bits());
    e.mem.set_u32(0x0101_ff50, (2.0 * pi) as f32 as u32);
    e.mem.set_u64(0x0108_b3f8, 1.553_343_034_f64.to_bits());
    e.mem.set_u32(0x0108_a7f8, 1.553_343_034_f32.to_bits());
    e.mem.set_u64(0x0108_a7f0, (-1.553_343_034_f64).to_bits());
    e.mem.set_u32(0x0108_a7ec, (-1.553_343_034_f32).to_bits());
    e.mem.set_u64(0x0107_7e90, f64::MIN_POSITIVE.to_bits());
    e.mem.set_u64(0x0102_3128, (pi / 180.0).to_bits());
    e.mem.set_u64(0x0102_1798, 1.25f64.to_bits());
    e.mem.set_u64(0x0107_2758, 0.1f64.to_bits());
    e.mem.set_u64(0x0102_0758, 0.5f64.to_bits());
    e.mem.set_u32(0x0101_e57c, 16.0f32.to_bits());
}

#[test]
fn pc_p3_aim_offsets() {
    Diff::new(entry!(
        0x0096_5620,
        playercharacter_p3::fn_00965620(Ptr<_>, u32, u32, Ptr, Ptr, u32, f32, f32)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Flag])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        let heading = e.mem.alloc(0x10);
        let pitch = e.mem.alloc(0x10);
        e.mem.set_u32(heading, case.word(0));
        e.mem.set_u32(pitch, case.word(0).wrapping_mul(3));
        e.mem.set_u32(0x011f_2250 + 8, case.word(0) % 5);
        let actor = object(e, 0x100);
        vec![
            w.player,
            if case.word(1) != 0 { actor } else { 0 },
            0,
            heading,
            pitch,
            0,
            0f32.to_bits(),
            0f32.to_bits(),
        ]
    })
    .run()
    .assert_same();

    // The same, past the early return: the angles are computed and stored.
    Diff::new(entry!(
        0x0096_5620,
        playercharacter_p3::fn_00965620(Ptr<_>, u32, u32, Ptr, Ptr, u32, f32, f32)
    ))
    .common()
    // `Actor::GetCurrentWeapon` (008a1710, native) does 00430830's work in place.
    .ignore_calls(&[0x0043_0830])
    // The 3D getter a family callee asks: its direct branch runs in the game_update family's test.
    .goes_by_address(&[0x0043_fcd0])
    .inputs(&[Input::Of(&SEEDS), Input::Flag])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        let heading = e.mem.alloc(0x10);
        let pitch = e.mem.alloc(0x10);
        e.mem.set_u32(heading, case.word(0));
        e.mem.set_u32(pitch, case.word(0).wrapping_mul(3));
        e.mem.set_u32(0x011f_2250 + 8, case.word(0) % 5);
        aim_constants(e);
        e.register(0x0043_9090, |e: &mut Engine, a| {
            log_words(e, 0x519, a);
            ret(1)
        });

        let actor = object(e, 0x100);
        vec![
            w.player,
            if case.word(1) != 0 { actor } else { 0 },
            0,
            heading,
            pitch,
            0,
            0f32.to_bits(),
            0f32.to_bits(),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn pc_p3_gun_wobble() {
    Diff::new(entry!(
        0x0096_2de0,
        playercharacter_p3::player_character_add_gun_wobble(Ptr<_>)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Flag])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        if case.word(1) == 0 {
            e.mem.set_u32(w.player + 0x68, 0);
        }
        e.mem.set_u32(ANSWERS + 4 * 0x3e, case.word(0) & 1);
        vec![w.player]
    })
    .run()
    .assert_same();
}

#[test]
fn pc_p3_notes() {
    Diff::new(entry!(
        0x0096_6a70,
        playercharacter_p3::player_character_add_note(Ptr<_>, u32, u8)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Flag, Input::Flag])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        vec![
            w.player,
            if case.word(1) != 0 { 0x4000 } else { 0 },
            case.word(2) & 1,
        ]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0096_6b80,
        playercharacter_p3::fn_00966b80(Ptr<_>, u32)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Flag])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        vec![w.player, if case.word(1) != 0 { 0x4000 } else { 0 }]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0096_6bb0,
        playercharacter_p3::fn_00966bb0(Ptr<_>, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Of(&[0, 1, 2, 9])])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        let third = node(e, 0x3333, 0);
        let second = node(e, 0x2222, third);
        let first = node(e, 0x1111, second);
        e.mem.set_u32(w.player + 0x5e4, e.mem.u32(first));
        e.mem.set_u32(w.player + 0x5e8, e.mem.u32(first + 4));
        vec![w.player, case.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0096_6c10,
        playercharacter_p3::fn_00966c10(Ptr<_>, u32) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Flag])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        e.mem.set_u32(ANSWERS + 4 * 0x3e, case.word(0) & 1);
        e.register(0x005f_65d0, |e: &mut Engine, a| {
            log_words(e, 0x50c, a);
            ret(e.mem.u32(ANSWERS + 4 * 0x3e))
        });
        vec![w.player, if case.word(1) != 0 { 0x4000 } else { 0 }]
    })
    .run()
    .assert_same();
}

#[test]
fn pc_p3_terminal_access() {
    Diff::new(entry!(
        0x0096_6c60,
        playercharacter_p3::player_character_get_terminal_access(Ptr<_>, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Flag])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        let terminal = if case.word(1) != 0 {
            let terminal = object(e, 0x80);
            let terminal_form = object(e, 0x40);
            e.mem.set_u32(terminal + 0x20, terminal_form);
            terminal
        } else {
            0
        };
        e.mem.set_u32(ANSWERS + 4 * 0x3e, case.word(0) & 1);
        e.register(0x00ec_43fb, |e: &mut Engine, a| {
            log_words(e, 0x50d, a);
            ret(e.mem.u32(ANSWERS + 4 * 0x3e) * a[3])
        });
        vec![w.player, terminal]
    })
    .run()
    .assert_same();
}

#[test]
fn pc_p3_form_map_walk() {
    Diff::new(entry!(0x0096_6d70, playercharacter_p3::fn_00966d70(Ptr)))
        .common()
        .inputs(&[Input::Of(&SEEDS)])
        .setup(|e, case| {
            stand_ins(e);
            let form = object(e, 0x40);
            e.mem.set_u32(ANSWERS + 4 * 0x3d, form);
            e.mem.set_u32(ANSWERS + 4 * 0x3e, case.word(0) % 3);
            e.register(0x004b_9ba0, |e: &mut Engine, a| {
                log_words(e, 0x50e, a);
                ret(0x1234)
            });
            e.register(0x006b_7f20, |e: &mut Engine, a| {
                log_words(e, 0x50f, a);
                let rounds = e.mem.u32(ANSWERS + 4 * 0x3e);
                if rounds > 0 {
                    e.mem.set_u32(a[3], e.mem.u32(ANSWERS + 4 * 0x3d));
                    e.mem.set_u32(ANSWERS + 4 * 0x3e, rounds - 1);
                } else {
                    e.mem.set_u32(a[1], 0);
                }
                Ret::default()
            });
            e.register(0x0040_1170, |e: &mut Engine, a| {
                log_words(e, 0x510, a);
                ret(if a[0] == e.mem.u32(ANSWERS + 4 * 0x3d) {
                    0x3a
                } else {
                    0x17
                })
            });
            let base = object(e, 0x40);
            e.mem.set_u32(form + 0x20, base);
            vec![object(e, 0x10)]
        })
        .run()
        .assert_same();
}

/// The warning timer: -1.0 (the value reset) when `flag` is clear, else -2.0; the -1.0 double the
/// check compares with is written too.
fn warning_timer(e: &mut Engine, flag: u32) -> u32 {
    e.mem.set_u32(0x0101_a6b0, 0);
    e.mem.set_u32(0x0101_a6b4, 0xbff0_0000);
    if flag != 0 {
        0xc000_0000
    } else {
        0xbf80_0000
    }
}

#[test]
fn pc_p3_warning_counts() {
    Diff::new(entry!(0x0096_6e00, playercharacter_p3::fn_00966e00(Ptr<_>)))
        .common()
        .inputs(&[Input::Of(&SEEDS), Input::Flag])
        .setup(|e, case| {
            let w = world(e, case.word(0));
            let timer = warning_timer(e, case.word(1));
            e.mem.set_u32(w.player + 0x22c, timer);
            vec![w.player]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x0096_6e50, playercharacter_p3::fn_00966e50(Ptr<_>)))
        .common()
        .inputs(&[Input::Of(&SEEDS), Input::Flag])
        .setup(|e, case| {
            let w = world(e, case.word(0));
            let timer = warning_timer(e, case.word(1));
            e.mem.set_u32(w.player + 0x234, timer);
            vec![w.player]
        })
        .run()
        .assert_same();
}

#[test]
fn pc_p3_mover_flags() {
    Diff::new(entry!(
        0x0096_6ea0,
        playercharacter_p3::fn_00966ea0(Ptr<_>, u32, u8)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Of(&[0, 0x400, 0x401])])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        e.mem.set_u32(ANSWERS + 4 * 0x3e, case.word(0) & 1);
        e.register(0x0095_0a60, |e: &mut Engine, a| {
            log_words(e, 0x512, a);
            ret(e.mem.u32(ANSWERS + 4 * 0x3e))
        });
        let holder = object(e, 0x40);
        answer(e, w.player, 0x1e4, holder);
        vec![w.player, case.word(1), (case.word(0) & 1) as u32]
    })
    .run()
    .assert_same();
}

#[test]
fn pc_p3_perceived_notes() {
    Diff::new(entry!(
        0x0096_6f20,
        playercharacter_p3::fn_00966f20(Ptr<_>, u32, u8, u8)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Flag, Input::Flag])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        // A fixed vtable in a mapped page, so nothing else can share its bytes.
        e.map(0x0200_0000, 0x2000);
        e.mem.set_u32(0x0200_0020, VT_FN + 0x20);
        let base = 0x0200_1000;
        e.mem.set_u32(base + 0x30, 0x0200_0000);
        e.register(0x0041_81e0, |e: &mut Engine, a| {
            log_words(e, 0x513, a);
            ret(0x0200_1000)
        });
        if case.word(2) == 0 {
            e.mem.set_u32(w.player + 0xd48, 0);
        }
        vec![
            w.player,
            w.actor,
            (case.word(1) & 1) as u32,
            (case.word(2) & 1) as u32,
        ]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0096_7160,
        playercharacter_p3::player_character_is_player_detected_by_non_teammates(
            Ptr<_>,
            u32,
        ) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Flag])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        e.mem.set_u32(ANSWERS + 4 * 0x3e, case.word(0) % 3);
        e.mem.set_u8(w.actor + 0x18d, (case.word(0) & 1) as u8);
        e.register(0x008a_0d10, |e: &mut Engine, a| {
            log_words(e, 0x515, a);
            e.mem
                .set_u8(a[3], (e.mem.u32(ANSWERS + 4 * 0x3e) & 0xff) as u8);
            ret(e.mem.u32(ANSWERS + 4 * 0x3e))
        });
        vec![w.player, if case.word(1) != 0 { w.actor } else { 0 }]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x0096_7290, playercharacter_p3::fn_00967290(Ptr<_>)))
        .common()
        .inputs(&[Input::Of(&SEEDS), Input::Flag])
        .setup(|e, case| {
            let w = world(e, case.word(0));
            if case.word(1) == 0 {
                e.mem.set_u32(w.player + 0xd48, 0);
            }
            e.register(0x0063_f7b0, |e: &mut Engine, a| {
                log_words(e, 0x516, a);
                let list = a[0];
                let next = e.mem.u32(list + 4);
                if next != 0 {
                    e.mem.set_u32(list, e.mem.u32(next));
                    e.mem.set_u32(list + 4, e.mem.u32(next + 4));
                } else {
                    e.mem.set_u32(list, 0);
                }
                Ret::default()
            });
            vec![w.player]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x0096_7350,
        playercharacter_p3::player_character_remove_perceived_actor(Ptr<_>, u32)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Flag])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        vec![w.player, if case.word(1) != 0 { w.actor } else { 0xdead }]
    })
    .run()
    .assert_same();
}

#[test]
fn pc_p3_menu_mode_button() {
    Diff::new(entry!(
        0x0096_73d0,
        playercharacter_p3::player_character_update_menu_mode_button(Ptr<_>, f32)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::F32])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        e.mem.set_u8(0x011e_0d70, (case.word(0) & 1) as u8);
        e.mem.set_u32(ANSWERS + 4 * 0x3e, case.word(0) % 3);
        e.register(0x00a2_4660, |e: &mut Engine, a| {
            log_words(e, 0x517, a);
            ret(e.mem.u32(ANSWERS + 4 * 0x3e))
        });
        vec![w.player, case.f32(1).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn pc_p3_closest_conversation() {
    Diff::new(entry!(
        0x0096_7730,
        playercharacter_p3::player_character_check_for_closes_conversation(Ptr<_>, u32, u32, u32)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Flag, Input::Flag])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        e.mem.set_u32(0x0108_b468, 0); // the low word
        e.mem.set_u32(0x0108_b46c, 0x4092_c000); // 1200.0
        e.mem.set_u32(0x0101_6970, 0x7f7f_ffff);
        if case.word(1) != 0 {
            let conversation = object(e, 0x20);
            e.mem.set_u32(w.player + 0x208, conversation);
        }
        e.mem.set_u32(ANSWERS + 4 * 0x3e, case.word(0) & 1);
        e.register(0x0057_23b0, |e: &mut Engine, a| {
            log_words(e, 0x518, a);
            Ret {
                st0: f64::from(f32::from_bits(e.mem.u32(ANSWERS + 4 * 0x3e))),
                ..Ret::default()
            }
        });
        let first = if case.word(2) != 0 { w.actor } else { 0x1000 };
        vec![w.player, first, 0x2000, 0x3000]
    })
    .run()
    .assert_same();
}
