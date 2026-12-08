//! The reference's script, scale, ownership and encounter zone members (`005673c0` to
//! `00567f40`) against their translations.
//!
//! The world of a seed: three references filled with `0x6b` (the first the one under test), each
//! with a base form (none, an NPC, a creature, a faction, types 0x1c, 0x15, 4 or another), a scale,
//! a parent cell or none, a link to another of the three (or an empty link, or none), the words its
//! extra data list's getters answer (script, locals, owner, global, rank, zone, actor cause), and
//! the answers of its slots and stand-ins (actor, actor base, 3D, furniture, world space, the scale
//! gate, the character controller, the player's two 3Ds and level). Two encounter zones (owner,
//! signed rank byte, level word and its fallback), cells and world spaces with their owner, global,
//! rank and zone, the default zone, the player (one of the three) and `GetCalcLevel`'s counter and
//! settings around its limit vary by seed.
//!
//! What stands in: the extra data list's getters and setters (a setter keeps its word where the
//! getter reads it), every function with no native body, the forms' faction tests, the scale
//! setter's scrap heap, text and node calls, and every virtual slot but the actor test's two exe
//! bodies.

use super::{answer_of, float_ret, ret, Draw};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::cell_refs::{refr_ownership, CELL_REFS};

const R_VT_FN: u32 = 0x00ff_c800;
const R_CONTROL: u32 = 0x0341_0000;
const DEFAULT_ZONE_AT: u32 = R_CONTROL;
const SETTING_LIMIT: u32 = R_CONTROL + 0x10;
const SETTING_RESTART: u32 = R_CONTROL + 0x20;
const MANAGER: u32 = R_CONTROL + 0x40;
const HEAP: u32 = R_CONTROL + 0x80;

const SIZE: u32 = 0x140;
const BASE: u32 = 0x20;
const SCALE: u32 = 0x3c;
const CELL: u32 = 0x40;
const LIST: u32 = 0x44;
const PROCESS: u32 = 0x68;
/// The extra data list's words (from the list).
const L_SCRIPT: u32 = 0x60;
const L_LOCALS: u32 = 0x64;
const L_OWNER: u32 = 0x68;
const L_GLOBAL: u32 = 0x6c;
const L_RANK: u32 = 0x70;
const L_ZONE: u32 = 0x74;
const L_CAUSE: u32 = 0x78;
/// The answers of the reference's slots and stand-ins.
const A_IS_ACTOR: u32 = 0x100;
const A_ACTOR_BASE: u32 = 0x104;
const A_3D: u32 = 0x108;
const A_LINK: u32 = 0x10c;
const A_FURNITURE: u32 = 0x110;
const A_WORLD: u32 = 0x114;
const A_GATE: u32 = 0x118;
const A_CONTROLLER: u32 = 0x11c;
const A_3D_THIRD: u32 = 0x120;
const A_3D_FIRST: u32 = 0x124;
const A_LEVEL: u32 = 0x128;
/// A form's type, faction flags (+0x34), its NPC data's evil answer (+0x38), the NPC scale (+0x10)
/// and the creature scale (+0x13c).
const F_TYPE: u32 = 4;
const F_NPC_SCALE: u32 = 0x10;
const F_FACTION_FLAGS: u32 = 0x34;
const F_EVIL: u32 = 0x38;
const F_CREATURE_SCALE: u32 = 0x13c;
/// A cell's owner, global, rank and zone; a world space's zone.
const C_OWNER: u32 = 0;
const C_GLOBAL: u32 = 4;
const C_RANK: u32 = 8;
const C_ZONE: u32 = 0xc;
/// A controller's two floats and a zone's level fallback.
const CONTROLLER_550: u32 = 0x550;
const CONTROLLER_554: u32 = 0x554;
const Z_FALLBACK: u32 = 0x30;

const PLAYER_POINTER: u32 = 0x011d_ea3c;
const CALC_LEVEL_COUNTER: u32 = 0x011c_a420;

/// The `typed_call!`s into families these Diffs do not name.
const BY_ADDRESS: &[u32] = &[
    0x0041_8800,
    0x0041_8830,
    0x0041_8660,
    0x0041_8690,
    0x0041_86c0,
    0x0041_9700,
    0x0041_97d0,
    0x0041_98a0,
    0x0042_1c30,
    0x0042_1c60,
    0x0042_e910,
    0x0042_e930,
    0x0043_b230,
    0x0096_11e0,
    0x008d_6f30,
    0x0043_d4d0,
    0x0047_d7c0,
    0x0047_d740,
    0x0044_0490,
    0x0063_3c90,
    0x0043_d410,
    0x00a5_9c60,
    0x0040_1020,
    0x00ec_a573,
    0x0093_06d0,
    0x0095_0bb0,
    0x0047_c850,
];

/// Read in place: the reference's extra data list.
const IN_PLACE: &[u32] = &[0x005d_43c0];

fn list_word<const AT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    ret(e.mem.u32(a[0] + AT))
}

fn list_set<const AT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.set_u32(a[0] + AT, a[1]);
    Ret::default()
}

fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

fn stand_ins(e: &mut Engine) {
    e.map(R_CONTROL, 0x1000);
    for page in [
        0x011c_a000,
        0x011d_e000,
        0x0101_3000,
        0x0101_6000,
        0x0101_7000,
        0x0102_0000,
        0x010a_2000,
        0x0103_0000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_u64(0x0101_6408, 0x3f84_7ae1_4000_0000);
    e.mem.set_u32(0x0101_3ea4, 0x3c23_d70a);
    e.mem.set_f64(0x0102_0758, 10.0);
    e.mem.set_u32(0x0101_7b78, 10.0f32.to_bits());
    e.mem.set_u32(0x010a_2720, 4);
    e.mem.set_cstr(0x0103_0018, b"%.2f");
    e.register(R_VT_FN + 0x48, nothing);
    e.register(R_VT_FN + 0x100, answer_of::<A_IS_ACTOR>);
    e.register(R_VT_FN + 0x1a4, answer_of::<A_ACTOR_BASE>);
    e.register(R_VT_FN + 0x1d0, answer_of::<A_3D>);
    e.register(R_VT_FN + 0x1c4, nothing);
    e.register(R_VT_FN + 0x290, nothing);
    // The rebuild clobbers the controller's floats.
    e.register(R_VT_FN + 0x2a0, |e, a| {
        let c = e.mem.u32(a[0] + A_CONTROLLER);
        if c != 0 {
            e.mem.set_u32(c + CONTROLLER_550, 0x6b6b_6b6b);
            e.mem.set_u32(c + CONTROLLER_554, 0x6c6c_6c6c);
        }
        Ret::default()
    });
    e.register(0x0041_8800, list_word::<L_SCRIPT>);
    e.register(0x0041_8830, list_word::<L_LOCALS>);
    e.register(0x0041_8660, list_word::<L_OWNER>);
    e.register(0x0041_8690, list_word::<L_GLOBAL>);
    e.register(0x0041_86c0, list_word::<L_RANK>);
    e.register(0x0042_1c30, list_word::<L_ZONE>);
    e.register(0x0042_e910, list_word::<L_CAUSE>);
    e.register(0x0041_9700, list_set::<L_OWNER>);
    e.register(0x0041_97d0, list_set::<L_GLOBAL>);
    e.register(0x0041_98a0, list_set::<L_RANK>);
    e.register(0x0042_1c60, list_set::<L_ZONE>);
    e.register(0x0042_e930, list_set::<L_CAUSE>);
    e.register(0x0043_b230, |e, a| ret(e.mem.u32(a[0] + 0xc)));
    e.register(0x0056_8e50, answer_of::<A_LINK>);
    e.register(0x0056_8680, answer_of::<A_FURNITURE>);
    e.register(0x0057_5d70, answer_of::<A_WORLD>);
    e.register(0x0044_4ed0, answer_of::<A_GATE>);
    e.register(0x0093_06d0, answer_of::<A_CONTROLLER>);
    e.register(0x0087_f9f0, answer_of::<A_LEVEL>);
    e.register(0x0095_0bb0, |e, a| {
        let at = if a[1] & 0xff != 0 {
            A_3D_FIRST
        } else {
            A_3D_THIRD
        };
        ret(e.mem.u32(a[0] + at))
    });
    e.register(0x008d_6f30, |e, a| ret(e.mem.u32(a[0] + CELL)));
    e.register(0x0054_6a40, |e, a| ret(e.mem.u32(a[0] + C_OWNER)));
    e.register(0x0054_6aa0, |e, a| ret(e.mem.u32(a[0] + C_GLOBAL)));
    e.register(0x0054_6ac0, |e, a| ret(e.mem.u32(a[0] + C_RANK)));
    e.register(0x0054_6c20, |e, a| ret(e.mem.u32(a[0] + C_ZONE)));
    e.register(0x0045_8400, |e, a| ret(e.mem.u32(a[0])));
    e.register(0x0054_6a90, |e, _| ret(e.mem.u32(DEFAULT_ZONE_AT)));
    e.register(0x0096_11e0, |e, a| ret(e.mem.u32(a[0] + 0x18)));
    e.register(0x0052_6190, |e, a| ret(e.mem.u32(a[0] + Z_FALLBACK)));
    e.register(0x0043_d4d0, |_, a| ret(a[0] - 0x011c_a2b0 + SETTING_LIMIT));
    e.register(0x0047_d7c0, |e, a| {
        ret(u32::from(e.mem.u32(a[0] + F_FACTION_FLAGS) & 2 != 0))
    });
    e.register(0x0047_d740, |e, a| ret(e.mem.u32(a[0] - 0x30 + F_EVIL) & 1));
    e.register(0x0094_4300, |e, a| float_ret(e.mem.u32(a[0] + F_NPC_SCALE)));
    e.register(0x0040_1020, |_, _| ret(MANAGER));
    e.register(0x00aa_42e0, |_, _| ret(HEAP));
    e.register(0x00aa_54a0, |e, _| ret(block(e, 0x20)));
    e.register(0x00aa_5610, nothing);
    e.register(0x0040_6d00, |e, a| {
        let value = f64::from_bits(u64::from(a[3]) | u64::from(a[4]) << 32);
        e.mem.set_cstr(a[0], format!("{value:.2}").as_bytes());
        Ret::default()
    });
    e.register(0x00ec_a573, |e, a| {
        let text = String::from_utf8(e.mem.cstr(a[0])).unwrap();
        Ret {
            st0: text.parse::<f64>().unwrap(),
            ..Ret::default()
        }
    });
    e.register(0x0044_0490, nothing);
    e.register(0x0043_d410, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    e.register(0x00a5_9c60, nothing);
    e.register(0x0063_3c90, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    e.register(0x0096_2450, nothing);
}

fn block(e: &mut Engine, n: u32) -> u32 {
    let b = e.mem.alloc(n);
    for i in 0..n {
        e.mem.set_u8(b + i, 0x6b);
    }
    b
}

fn vtable(e: &mut Engine, actor_slot: u32) -> u32 {
    let vt = e.mem.alloc(0x300);
    for slot in [0x48, 0x100, 0x1a4, 0x1c4, 0x1d0, 0x290, 0x2a0] {
        e.mem.set_u32(vt + slot, R_VT_FN + slot);
    }
    e.mem.set_u32(vt + 0x100, actor_slot);
    vt
}

/// Floats the scales take (none a NaN: the translation hands them on as Rust floats).
const FLOATS: [u32; 4] = [0x3f80_0000, 0x3fa0_0001, 0x3e99_999a, 0x40f0_0000];

fn form(e: &mut Engine, d: &mut Draw, kind: u8) -> u32 {
    let f = block(e, SIZE);
    e.mem.set_u8(f + F_TYPE, kind);
    e.mem.set_u32(f + F_NPC_SCALE, FLOATS[d.next(4) as usize]);
    e.mem
        .set_u32(f + F_CREATURE_SCALE, FLOATS[d.next(4) as usize]);
    e.mem
        .set_u32(f + F_FACTION_FLAGS, [0, 2, 0xfffd, 3][d.next(4) as usize]);
    e.mem.set_u32(f + F_EVIL, d.next(2));
    f
}

struct World {
    pool: [u32; 3],
}

fn world(e: &mut Engine, seed: u32) -> World {
    stand_ins(e);
    let mut d = Draw(seed.wrapping_mul(0x2c1b_3c6d) ^ 0x0056_73c0);
    let vts = [
        vtable(e, R_VT_FN + 0x100),
        vtable(e, 0x0047_c850),
        vtable(e, 0x008d_0360),
    ];
    let forms: Vec<u32> = [8u8, 0x2a, 0x2b, 0x1c, 0x15, 4, 0x27]
        .iter()
        .map(|&k| form(e, &mut d, k))
        .collect();
    let mut zones = [0u32; 2];
    for z in &mut zones {
        let b = block(e, 0x40);
        e.mem.set_u32(
            b + 0x18,
            [0, forms[0], forms[1], forms[6]][d.next(4) as usize],
        );
        e.mem
            .set_u8(b + 0x1c, [0xff, 5, 0x80, 0][d.next(4) as usize]);
        e.mem
            .set_u16(b + 0x2c, [0, 1, 9, 0xffff][d.next(4) as usize]);
        e.mem
            .set_u32(b + Z_FALLBACK, [0, 7, 0x0001_0003][d.next(3) as usize]);
        *z = b;
    }
    let zone = |d: &mut Draw| [0, zones[0], zones[1]][d.next(3) as usize];
    e.mem
        .set_u32(DEFAULT_ZONE_AT, [0, zones[0]][d.next(2) as usize]);
    let mut pool = [0u32; 3];
    for r in &mut pool {
        let b = block(e, SIZE);
        e.mem.set_u32(b, vts[d.next(3) as usize]);
        let base = [0, 1, 2, 3, 4, 5, 6, 7][d.next(8) as usize];
        e.mem
            .set_u32(b + BASE, if base == 0 { 0 } else { forms[base - 1] });
        e.mem.set_u32(b + SCALE, FLOATS[d.next(4) as usize]);
        let cell = if d.next(3) == 0 {
            0
        } else {
            let c = block(e, 0x20);
            e.mem
                .set_u32(c + C_OWNER, [0, forms[0], forms[1]][d.next(3) as usize]);
            e.mem
                .set_u32(c + C_GLOBAL, [0, 0x0c00_0001][d.next(2) as usize]);
            e.mem
                .set_u32(c + C_RANK, [u32::MAX, 2, 0xffff_fffe][d.next(3) as usize]);
            e.mem.set_u32(c + C_ZONE, zone(&mut d));
            c
        };
        e.mem.set_u32(b + CELL, cell);
        let list = b + LIST;
        e.mem.set_u32(list + L_SCRIPT, 0x0a00_0000 + d.next(0x100));
        e.mem.set_u32(list + L_LOCALS, 0x0a10_0000 + d.next(0x100));
        e.mem.set_u32(
            list + L_OWNER,
            [0, 0, forms[0], forms[1], forms[6]][d.next(5) as usize],
        );
        e.mem.set_u32(
            list + L_GLOBAL,
            [0, 0, 0x0b00_0001 + d.next(0x10)][d.next(3) as usize],
        );
        e.mem.set_u32(
            list + L_RANK,
            [u32::MAX, u32::MAX, 0, 4][d.next(4) as usize],
        );
        e.mem.set_u32(
            list + L_ZONE,
            [0, 0, zones[0], zones[1]][d.next(4) as usize],
        );
        let cause = if d.next(3) == 0 { 0 } else { block(e, 0x10) };
        e.mem.set_u32(list + L_CAUSE, cause);
        e.mem.set_u32(b + A_IS_ACTOR, u32::from(d.next(3) == 0));
        e.mem.set_u32(
            b + A_ACTOR_BASE,
            [0, forms[1], forms[2]][d.next(3) as usize],
        );
        e.mem.set_u32(b + A_FURNITURE, u32::from(d.next(4) == 0));
        let world_space = if d.next(3) == 0 { 0 } else { block(e, 4) };
        if world_space != 0 {
            e.mem.set_u32(world_space, zone(&mut d));
        }
        e.mem.set_u32(b + A_WORLD, world_space);
        e.mem.set_u32(b + A_GATE, u32::from(d.next(3) == 0));
        let controller = if d.next(3) == 0 { 0 } else { block(e, 0x560) };
        if controller != 0 {
            e.mem
                .set_u32(controller + CONTROLLER_550, FLOATS[d.next(4) as usize]);
            e.mem.set_u32(
                controller + CONTROLLER_554,
                FLOATS[d.next(4) as usize] ^ 0x8000_0000,
            );
        }
        e.mem.set_u32(b + A_CONTROLLER, controller);
        e.mem
            .set_u32(b + A_3D_THIRD, [0, 0x0d00_0010][d.next(2) as usize]);
        e.mem
            .set_u32(b + A_3D_FIRST, [0, 0x0d00_0020][d.next(2) as usize]);
        e.mem
            .set_u32(b + A_3D, [0, 0x0d00_0030][d.next(4).min(1) as usize]);
        e.mem.set_u32(
            b + A_LEVEL,
            [0x0001_0014, 0, 0xffff_0002][d.next(3) as usize],
        );
        *r = b;
    }
    // The links, and the acquire object of the process word.
    for &r in &pool {
        let link = match d.next(4) {
            0 => 0,
            1 => block(e, 4).max(1),
            k => {
                let l = block(e, 4);
                e.mem.set_u32(l, pool[k as usize % 3]);
                l
            }
        };
        if link != 0 && e.mem.u32(link) == 0x6b6b_6b6b {
            e.mem.set_u32(link, 0);
        }
        e.mem.set_u32(r + A_LINK, link);
        let acquire = if d.next(2) == 0 {
            0
        } else {
            let a = block(e, 8);
            e.mem.set_u32(a, vts[0]);
            a
        };
        e.mem.set_u32(r + PROCESS, acquire);
    }
    e.set_global(PLAYER_POINTER, pool[d.next(3) as usize]);
    // The counter just below, at and past its limit.
    let limit = 2 + d.next(3) as i32;
    e.mem.set_i32(SETTING_LIMIT, limit);
    e.mem
        .set_i32(SETTING_RESTART, [2, 0, 5][d.next(3) as usize]);
    e.mem
        .set_i32(CALC_LEVEL_COUNTER, limit - 2 + d.next(3) as i32);
    World { pool }
}

const SEEDS: &[u32] = &[
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
    26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49,
    50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63,
];
const WORDS: &[u32] = &[0, 1, 0x1234_5678, u32::MAX];
const RANKS: &[u32] = &[0, 3, u32::MAX, 0x80];
const BYTES: &[u32] = &[0, 1, 0x80, 0x100];
/// Scales: rounded down and up through text, below 0.01, at 0.01 and 10.00, above 10, negative.
const SCALES: &[u32] = &[
    0x3f9e_04b6, // 1.2345
    0x3a83_126f, // 0.001
    0x3c23_d70a, // 0.01
    0x3c74_bc6a, // 0.0149
    0x4248_0000, // 50.0
    0x4120_0831, // 10.002
    0x4120_189d, // 10.006
    0x4040_0000, // 3.0
    0xc000_0000, // -2.0
    0x0000_0000,
];

trait OwnershipCase {
    fn case(self) -> Diff;
    fn on_reference(self) -> Diff;
    fn with(self, words: &'static [u32]) -> Diff;
}

impl OwnershipCase for Diff {
    fn case(self) -> Diff {
        self.family(&CELL_REFS)
            .family(&leaf::LEAVES)
            .goes_by_address(BY_ADDRESS)
            .ignore_calls(IN_PLACE)
    }

    fn on_reference(self) -> Diff {
        self.case()
            .inputs(&[Input::Of(SEEDS)])
            .setup(|e, case| vec![world(e, case.word(0)).pool[0]])
    }

    fn with(self, words: &'static [u32]) -> Diff {
        self.case()
            .inputs(&[Input::Of(SEEDS), Input::Of(words)])
            .max_cases(SEEDS.len() * words.len())
            .setup(|e, case| vec![world(e, case.word(0)).pool[0], case.word(1)])
    }
}

macro_rules! on_reference {
    ($($name:ident: $addr:literal $f:ident ($($t:ty),*) $(-> $r:ty)?;)*) => {$(
        #[test]
        fn $name() {
            Diff::new(entry!($addr, refr_ownership::$f($($t),*) $(-> $r)?))
                .on_reference()
                .run()
                .assert_same();
        }
    )*};
}

on_reference! {
    script_pointer: 0x0056_73c0 script_pointer(u32) -> u32;
    script_variables: 0x0056_73e0 script_variables(u32) -> u32;
    scale: 0x0056_7400 scale(u32) -> f32;
    own_owner: 0x0056_7770 own_owner(u32) -> u32;
    owner: 0x0056_7790 owner(u32) -> u32;
    is_part_of_evil_faction: 0x0056_78a0 is_part_of_evil_faction(u32) -> bool;
    ownership_global: 0x0056_7960 ownership_global(u32) -> u32;
    ownership_rank: 0x0056_79f0 ownership_rank(u32) -> i32;
    clear_ownership: 0x0056_7c50 clear_ownership(u32);
    encounter_zone: 0x0056_7d20 encounter_zone(u32) -> u32;
    cell_encounter_zone: 0x0056_7d90 cell_encounter_zone(u32) -> u32;
    actor_cause_controller: 0x0056_7f00 actor_cause_controller(u32) -> u32;
}

/// The field getters on the pool's forms, zones and controllers.
fn on_object(entry: (u32, AbiFn), at: u32) -> Diff {
    Diff::new(entry)
        .case()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&FLOATS),
            Input::Of(&[0, 5, 0x80, 0xff]),
        ])
        .setup(move |e, case| {
            stand_ins(e);
            let b = block(e, 0x600);
            e.mem.set_u32(b + at, case.word(1));
            e.mem.set_u8(b + 0x1c, case.word(2) as u8);
            e.mem
                .set_u16(b + 0x2c, [0, 1, 0xffff, 9][case.word(0) as usize]);
            e.mem.set_u32(b + Z_FALLBACK, 0x0003_0000 + case.word(0));
            vec![b]
        })
}

#[test]
fn base_scale() {
    on_object(
        entry!(0x0056_7470, refr_ownership::base_scale(u32) -> f32),
        0x13c,
    )
    .run()
    .assert_same();
}

#[test]
fn controller_floats() {
    on_object(
        entry!(0x0056_7730, refr_ownership::controller_float_550(u32) -> f32),
        0x550,
    )
    .run()
    .assert_same();
    on_object(
        entry!(0x0056_7750, refr_ownership::controller_float_554(u32) -> f32),
        0x554,
    )
    .run()
    .assert_same();
}

#[test]
fn zone_rank_and_level() {
    on_object(
        entry!(0x0056_7ab0, refr_ownership::zone_rank(u32) -> i32),
        0,
    )
    .run()
    .assert_same();
    on_object(
        entry!(0x0056_7ec0, refr_ownership::zone_level(u32) -> u16),
        0,
    )
    .run()
    .assert_same();
}

#[test]
fn set_scale() {
    Diff::new(entry!(0x0056_7490, refr_ownership::set_scale(u32, f32)))
        .with(SCALES)
        .run()
        .assert_same();
}

#[test]
fn set_owner() {
    Diff::new(entry!(0x0056_7ad0, refr_ownership::set_owner(u32, u32)))
        .with(WORDS)
        .run()
        .assert_same();
}

#[test]
fn set_global() {
    Diff::new(entry!(0x0056_7b50, refr_ownership::set_global(u32, u32)))
        .with(WORDS)
        .run()
        .assert_same();
}

#[test]
fn set_rank() {
    Diff::new(entry!(0x0056_7bd0, refr_ownership::set_rank(u32, i32)))
        .with(RANKS)
        .run()
        .assert_same();
}

#[test]
fn set_encounter_zone() {
    Diff::new(entry!(
        0x0056_7dd0,
        refr_ownership::set_encounter_zone(u32, u32)
    ))
    .with(WORDS)
    .run()
    .assert_same();
}

#[test]
fn set_actor_cause() {
    Diff::new(entry!(
        0x0056_7f40,
        refr_ownership::set_actor_cause(u32, u32)
    ))
    .with(WORDS)
    .run()
    .assert_same();
}

#[test]
fn calc_level() {
    Diff::new(entry!(0x0056_7e10, refr_ownership::calc_level(u32, u8) -> u32))
        .with(BYTES)
        .run()
        .assert_same();
}
