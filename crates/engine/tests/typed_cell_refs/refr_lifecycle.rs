//! The reference's lifecycle members (`00563d80` to `00565050`) against their translations.
//!
//! The world of a seed: a reference filled with `0x6b`, with form flags, an id, a base form (none,
//! or one of the types the members test, with its slots 0xa8 and 0xb0 and its `004fd4f0` value), a
//! 3D node or none, and the words its stand-ins answer (actor, temporary, light, extra data 0x92). A
//! controller manager holds up to four sequences (now and then a null one) named from a small set
//! of names, each with its offset time, other limit, duration and generic location word; a load
//! buffer holds up to three names, the last one now and then no sequence's, and answers its
//! reference. The data handler and the game loader answer their flags from words of their own.
//!
//! What stands in: every callee the members call by address, the manager's count, sequence, switch
//! and finish, the reference's 3D, the sequence's generic location and end, the 3D's update, the
//! scope guard, `operator new`, the 3D's reference, the light and shadow scene node, and the tests
//! `SetDelete` makes. A sequence's name holder, the update data's constructor and `strcmp` run as
//! their translations.

use super::{answer_of, float_ret, ret, Draw};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::cell_refs::{refr_lifecycle, CELL_REFS};

/// Where the stand-in slots are registered (`L_VT_FN + slot`) and where the stand-ins count.
const L_VT_FN: u32 = 0x00ff_e000;
const L_CONTROL: u32 = 0x0350_0000;
const C_OFFSET_BRANCH: u32 = 0;
const C_LIMIT_BRANCH: u32 = 1;
const C_UPDATE_ADD: u32 = 2;
const C_TEMPORARY: u32 = 3;
const C_SAVED: u32 = 4;
const C_CREATED: u32 = 5;
const C_NOTED: u32 = 6;
const C_LIGHT_SET: u32 = 7;

/// Every object's size, and the fields and answers a reference, a base form, a sequence, a manager,
/// a buffer and a node keep.
const OBJECT_SIZE: u32 = 0x140;
const FLAGS: u32 = 8;
const ID: u32 = 0xc;
const BASE: u32 = 0x20;
const TYPE: u32 = 4;
const A_IS_ACTOR: u32 = 0x100;
const A_3D: u32 = 0x104;
const A_TEMPORARY: u32 = 0x108;
const A_LIGHT: u32 = 0x10c;
const A_EXTRA_92: u32 = 0x110;
const B_A8: u32 = 0x100;
const B_B0: u32 = 0x104;
const B_KIND: u32 = 0x108;
const S_HOLDER: u32 = 8;
const S_GENERIC: u32 = 0x44;
const S_OFFSET: u32 = 0x100;
const S_LIMIT: u32 = 0x104;
const S_DURATION: u32 = 0x108;
const M_COUNT: u32 = 0x100;
const M_ITEMS: u32 = 0x104;
const M_ACTIVE: u32 = 0x108;
const F_OWNER: u32 = 0x100;
const F_COUNT: u32 = 0x104;
const F_NEXT: u32 = 0x108;
const F_START: u32 = 0x10c;
const F_NAMES: u32 = 0x110;
const N_ACTOR: u32 = 0x100;
const N_REFERENCE: u32 = 0x104;
const H_CLEARING: u32 = 0x100;
const G_FLAG: u32 = 0x100;

/// The globals and exe constants the members read.
const DATA_HANDLER_POINTER: u32 = 0x011c_3f2c;
const GAME_LOADER_POINTER: u32 = 0x011d_df38;
const DEFAULT_BLEND_TIME: u32 = 0x011c_3c08;
const FLOAT_MAX: u32 = 0x0102_f510;
const MINUS_ONE_DOUBLE: u32 = 0x0101_a6b0;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const STEP_DIVISOR: u32 = 0x0102_fc70;
const MIN_STEP_DOUBLE: u32 = 0x0102_fc68;
const MIN_STEP_FLOAT: u32 = 0x0102_fc64;

/// The `typed_call!`s into families these Diffs do not name; each has its own test, here they go to
/// their stand-ins or translations.
const BY_ADDRESS: &[u32] = &[
    0x0048_4530,
    0x0043_fcd0,
    0x0049_5d00,
    0x0049_5d20,
    0x0041_3f40,
    0x0047_aa40,
    0x0080_41a0,
    0x004f_05a0,
    0x0043_d410,
    0x00a5_9c60,
    // The animation family's BSAnimGroupSequence constructor (`typed_animation_idles` runs it).
    0x0049_baa0,
    0x0056_72c0,
    0x0047_b220,
    0x00ec_6da0,
    0x0056_f930,
    0x0040_4eb0,
    0x0040_4ee0,
    0x0040_1000,
    0x0042_26e0,
    0x0046_9860,
    0x0040_77c0,
    0x0042_ce10,
    0x0057_25f0,
    0x0045_0b80,
    0x00b5_c450,
];

/// Read in place: a form's type.
const IN_PLACE: &[u32] = &[0x0040_1170];

fn count(e: &mut Engine, k: u32) {
    let at = L_CONTROL + 4 * k;
    let n = e.mem.u32(at);
    e.mem.set_u32(at, n + 1);
}

fn counted<const K: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    count(e, K);
    Ret::default()
}

fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

/// A float getter of a sequence: its float at `AT`.
fn float_of<const AT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    float_ret(e.mem.u32(a[0] + AT))
}

/// The length of the C string at `at`, its terminator included.
fn c_len(e: &Engine, at: u32) -> u32 {
    let mut n = 0;
    while e.mem.u8(at + n) != 0 {
        n += 1;
    }
    n + 1
}

fn stand_ins(e: &mut Engine) {
    e.map(L_CONTROL, 0x1000);
    for page in [
        0x011c_3000,
        0x011d_d000,
        0x0101_a000,
        0x0101_2000,
        0x0102_f000,
    ] {
        e.map(page, 0x1000);
    }
    e.set_global(FLOAT_MAX, f32::MAX);
    e.set_global(MINUS_ONE_DOUBLE, -1.0f64);
    e.set_global(ZERO_DOUBLE, 0.0f64);
    e.set_global(STEP_DIVISOR, 20.0f64);
    e.set_global(MIN_STEP_DOUBLE, f64::from_bits(0x3f91_110c_a000_0000));
    e.set_global(MIN_STEP_FLOAT, 0x3c88_8865u32);
    e.register(L_VT_FN + 8, answer_of::<F_OWNER>);
    e.register(L_VT_FN + 0xa8, answer_of::<B_A8>);
    e.register(L_VT_FN + 0xb0, answer_of::<B_B0>);
    e.register(L_VT_FN + 0x100, answer_of::<A_IS_ACTOR>);
    e.register(0x0043_fcd0, answer_of::<A_3D>);
    e.register(0x0049_5d00, answer_of::<M_COUNT>);
    e.register(0x0049_5d20, |e, a| {
        let items = e.mem.u32(a[0] + M_ITEMS);
        ret(e.mem.u32(items + 4 * a[1]))
    });
    e.register(0x004f_05a0, answer_of::<M_ACTIVE>);
    e.register(0x0080_41a0, answer_of::<S_GENERIC>);
    e.register(0x0043_b1b0, |e, a| ret(e.mem.u32(a[0])));
    e.register(0x0075_9450, float_of::<S_OFFSET>);
    e.register(0x0050_8100, float_of::<S_LIMIT>);
    e.register(0x0063_9aa0, float_of::<S_DURATION>);
    e.register(0x0086_5f20, answer_of::<F_START>);
    e.register(0x0086_4a60, answer_of::<F_COUNT>);
    // The load of a name: the buffer's next name copied into the text.
    e.register(0x0086_49a0, |e, a| {
        let next = e.mem.u32(a[0] + F_NEXT);
        e.mem.set_u32(a[0] + F_NEXT, next + 1);
        let name = e.mem.u32(a[0] + F_NAMES + 4 * next);
        for i in 0..c_len(e, name) {
            let b = e.mem.u8(name + i);
            e.mem.set_u8(a[1] + i, b);
        }
        Ret::default()
    });
    // The exe's compare: 0 when equal, else the first text's first byte.
    e.register(0x0040_8b20, |e, a| {
        let n = c_len(e, a[0]);
        let same = n == c_len(e, a[1]) && (0..n).all(|i| e.mem.u8(a[0] + i) == e.mem.u8(a[1] + i));
        ret(if same {
            0
        } else {
            0x100 | u32::from(e.mem.u8(a[0]))
        })
    });
    e.register(0x004b_5c80, answer_of::<N_ACTOR>);
    e.register(0x0056_f930, answer_of::<N_REFERENCE>);
    e.register(0x004e_fc90, counted::<C_SAVED>);
    e.register(0x00a5_9c90, counted::<C_UPDATE_ADD>);
    e.register(0x0049_baa0, counted::<C_TEMPORARY>);
    e.register(0x0098_adb0, |e, a| {
        let offset = f32::from_bits(a[1]);
        if offset == -f32::MAX {
            count(e, C_OFFSET_BRANCH);
        }
        let limit = f32::from_bits(e.mem.u32(a[0] + S_LIMIT));
        if offset.to_bits() == limit.to_bits() {
            count(e, C_LIMIT_BRANCH);
        }
        Ret::default()
    });
    for addr in [
        0x0048_fef0,
        0x0047_aab0,
        0x0047_aa40,
        0x0047_b220,
        0x0056_72c0,
        0x00c6_bd00,
        0x00a5_9c60,
        0x0086_5e70,
        0x0086_5ff0,
        0x004e_fd10,
        0x004e_eb00,
        0x0040_4eb0,
        0x0040_4ee0,
        0x0048_4530,
        0x00b4_f9a0,
    ] {
        e.register(addr, nothing);
    }
    // `operator new`: a block of the size filled with `0x6b`, or none for a size the handler's
    // word names.
    e.register(0x0040_1000, |e, a| {
        let refuse = e.mem.u32(e.mem.u32(DATA_HANDLER_POINTER) + 0x104);
        if refuse == a[0] {
            return ret(0);
        }
        ret(block(e, a[0]))
    });
    // The constructors: the block they were handed, its first word the flag they were handed.
    for constructor in [
        0x0092_eb50,
        0x0055_a2f0,
        0x008d_1f40,
        0x008d_4500,
        0x009b_7a50,
        0x009b_3fa0,
        0x0097_8fd0,
        0x009b_3160,
        0x009a_aff0,
    ] {
        e.register(constructor, |e, a| {
            count(e, C_CREATED);
            e.mem.set_u32(a[0], a.get(1).copied().unwrap_or(0xc0de));
            ret(a[0] + 4)
        });
    }
    e.register(0x004f_d4f0, answer_of::<B_KIND>);
    e.register(0x0042_26e0, answer_of::<H_CLEARING>);
    e.register(0x0046_9860, |_, a| ret(u32::from(a[1] >= 0xff00_0000)));
    e.register(0x0040_77c0, answer_of::<A_TEMPORARY>);
    e.register(0x0042_ce10, answer_of::<G_FLAG>);
    e.register(0x0084_a7c0, counted::<C_NOTED>);
    e.register(0x0057_25f0, answer_of::<A_LIGHT>);
    e.register(0x0045_0b80, |e, _| {
        ret(e.mem.u32(e.mem.u32(DATA_HANDLER_POINTER) + 0x108))
    });
    e.register(0x00b5_c450, counted::<C_LIGHT_SET>);
    e.register(0x0052_7080, |e, a| {
        ret(if a[1] == 0x92 {
            e.mem.u32(a[0] + A_EXTRA_92)
        } else {
            0xbad
        })
    });
}

/// `n` bytes of `0x6b`.
fn block(e: &mut Engine, n: u32) -> u32 {
    let b = e.mem.alloc(n);
    for i in 0..n {
        e.mem.set_u8(b + i, 0x6b);
    }
    b
}

/// A C string in memory.
fn text(e: &mut Engine, s: &str) -> u32 {
    let at = e.mem.alloc(s.len() as u32 + 1);
    for (i, b) in (0u32..).zip(s.bytes()) {
        e.mem.set_u8(at + i, b);
    }
    e.mem.set_u8(at + s.len() as u32, 0);
    at
}

/// A vtable whose slots 8, 0xa8, 0xb0 and 0x100 are the stand-ins.
fn vtable(e: &mut Engine) -> u32 {
    let vt = e.mem.alloc(0x200);
    for slot in [8, 0xa8, 0xb0, 0x100] {
        e.mem.set_u32(vt + slot, L_VT_FN + slot);
    }
    vt
}

/// The names sequences and entries have; "Idle" and "idle" differ.
const NAMES: [&str; 4] = ["Idle", "Walk", "idle", "Run"];
/// Floats of times and limits: 1, 2.5, 0.5, a NaN, -1, the next float above 1.
const TIMES: [u32; 6] = [
    0x3f80_0000,
    0x4020_0000,
    0x3f00_0000,
    0x7fc0_0000,
    0xbf80_0000,
    0x3f80_0001,
];
/// Durations: 0.5, 2, -0.25, 0.01, -0.7, a NaN.
const DURATIONS: [u32; 6] = [
    0x3f00_0000,
    0x4000_0000,
    0xbe80_0000,
    0x3c23_d70a,
    0xbf33_3333,
    0x7fc0_0000,
];

struct World {
    r: u32,
    manager: u32,
    buffer: u32,
    names: [u32; 4],
}

fn world(e: &mut Engine, seed: u32) -> World {
    stand_ins(e);
    let mut d = Draw(seed.wrapping_mul(0x2c1b_3c6d) ^ 0x0056_3d80);
    let vt = vtable(e);
    let names = NAMES.map(|s| text(e, s));
    let handler = block(e, OBJECT_SIZE);
    e.mem
        .set_u32(handler + H_CLEARING, [0, 1, 0x100][d.next(3) as usize]);
    e.mem
        .set_u32(handler + 0x104, [0, 0x68, 0x1c8, 0x158][d.next(4) as usize]);
    e.mem.set_u32(handler + 0x108, 0x0a00_0000 + seed);
    e.set_global(DATA_HANDLER_POINTER, handler);
    let loader = block(e, OBJECT_SIZE);
    e.mem
        .set_u32(loader + G_FLAG, [0, 0, 1, 0x100][d.next(4) as usize]);
    e.set_global(GAME_LOADER_POINTER, loader);
    e.set_global(DEFAULT_BLEND_TIME, [0.5f32, 1.25][d.next(2) as usize]);

    let r = block(e, OBJECT_SIZE);
    e.mem.set_u32(r, vt);
    e.mem.set_u32(
        r + FLAGS,
        [
            0,
            0x200,
            0x100,
            0x10_0000,
            0x4_0000,
            u32::MAX,
            0x6b6b_6b6b,
            0x0014_0300,
        ][d.next(8) as usize],
    );
    e.mem.set_u32(
        r + ID,
        [0x0001_2345, 0xff00_0001, 0xfeff_ffff][d.next(3) as usize],
    );
    let base = match d.next(9) {
        0 => 0,
        k => {
            let b = block(e, OBJECT_SIZE);
            e.mem.set_u32(b, vt);
            e.mem.set_u8(
                b + TYPE,
                [0x1e, 0x22, 0x1c, 0x2a, 0x2b, 0x33, 0x33, 0x15][k as usize - 1],
            );
            e.mem
                .set_u32(b + B_A8, [0, 1, 0x100, 0x6b6b_6b6b][d.next(4) as usize]);
            e.mem
                .set_u32(b + B_B0, [0, 1, 0x100, 0x6b6b_6b6b][d.next(4) as usize]);
            e.mem.set_u32(
                b + B_KIND,
                [
                    0x1_0000,
                    0x2_0000,
                    0x4_0000,
                    0x8_0000,
                    0x10_0000,
                    0x3_0000,
                    u32::MAX,
                    0,
                ][d.next(8) as usize],
            );
            b
        }
    };
    e.mem.set_u32(r + BASE, base);
    e.mem
        .set_u32(r + A_IS_ACTOR, [0, 1, 0x100][d.next(3) as usize]);
    e.mem.set_u32(r + A_TEMPORARY, d.next(2));
    let light = if d.next(3) == 0 {
        0
    } else {
        let l = block(e, 0x10);
        e.mem.set_u32(l, 0x0b00_0000 + seed);
        l
    };
    e.mem.set_u32(r + A_LIGHT, light);
    let extra = if d.next(4) == 0 {
        0
    } else {
        let x = block(e, 0x10);
        e.mem.set_u32(
            x + 0xc,
            [4, 0xffff_fffb, 0x6b6b_6b6b, 0][d.next(4) as usize],
        );
        x
    };
    e.mem.set_u32(r + A_EXTRA_92, extra);
    let node = if d.next(5) == 0 {
        0
    } else {
        let n = block(e, OBJECT_SIZE);
        e.mem
            .set_u32(n + N_ACTOR, [0, 1, 0x100][d.next(3) as usize]);
        n
    };
    e.mem.set_u32(r + A_3D, node);

    let manager = block(e, OBJECT_SIZE);
    let n = d.next(5);
    let items = block(e, 4 * n.max(1));
    for i in 0..n {
        let sequence = if d.next(6) == 0 {
            0
        } else {
            let s = block(e, OBJECT_SIZE);
            e.mem.set_u32(s + S_HOLDER, names[d.next(4) as usize]);
            e.mem
                .set_u32(s + S_GENERIC, [0, 1, 0x100][d.next(3) as usize]);
            e.mem.set_u32(s + S_OFFSET, TIMES[d.next(6) as usize]);
            e.mem.set_u32(s + S_LIMIT, TIMES[d.next(6) as usize]);
            e.mem.set_u32(s + S_DURATION, DURATIONS[d.next(6) as usize]);
            s
        };
        e.mem.set_u32(items + 4 * i, sequence);
    }
    e.mem.set_u32(manager + M_COUNT, n);
    e.mem.set_u32(manager + M_ITEMS, items);
    e.mem
        .set_u32(manager + M_ACTIVE, [0, 1, 0x100][d.next(3) as usize]);

    let buffer = block(e, OBJECT_SIZE);
    e.mem.set_u32(buffer, vt);
    e.mem
        .set_u32(buffer + F_OWNER, [0, r, r, manager][d.next(4) as usize]);
    let entries = d.next(4);
    e.mem.set_u32(buffer + F_COUNT, entries);
    e.mem.set_u32(buffer + F_NEXT, 0);
    e.mem.set_u32(buffer + F_START, 0x0c00_0000 + seed);
    for i in 0..entries {
        e.mem
            .set_u32(buffer + F_NAMES + 4 * i, names[d.next(4) as usize]);
    }
    World {
        r,
        manager,
        buffer,
        names,
    }
}

const SEEDS: &[u32] = &[
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
    26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49,
    50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63,
];
/// A byte argument: 0, 1, a byte with its high bit, and a word whose low byte is 0.
const BYTES: &[u32] = &[0, 1, 0x80, 0x100];
/// The time or blend argument: [`TIMES`]' floats, `-1.0` that stands for the default among them,
/// and a signalling NaN that the exe's float copies quiet.
const BLENDS: &[u32] = &[
    0x3f80_0000,
    0x4020_0000,
    0x3f00_0000,
    0x7fc0_0000,
    0xbf80_0000,
    0x3f80_0001,
    0x4040_0000,
    0x3f40_0000,
    0x7fa0_0001,
];
/// Which manager: the world's, or none.
const MANAGERS: &[u32] = &[0, 1, 1, 1];

/// What every member's Diff names and leaves to stand-ins, and the cases it runs on.
trait LifecycleCase {
    fn lifecycle_case(self) -> Diff;
    /// The member on the world's reference, over the seeds.
    fn on_reference(self) -> Diff;
    /// A setter of the world's reference with a byte.
    fn with_byte(self) -> Diff;
    /// The save or load of the world's manager (or none) and buffer with a blend.
    fn save_load(self) -> Diff;
}

impl LifecycleCase for Diff {
    fn lifecycle_case(self) -> Diff {
        self.family(&CELL_REFS)
            .family(&leaf::LEAVES)
            .goes_by_address(BY_ADDRESS)
            .ignore_calls(IN_PLACE)
    }

    fn on_reference(self) -> Diff {
        self.lifecycle_case()
            .inputs(&[Input::Of(SEEDS)])
            .setup(|e, c| vec![world(e, c.word(0)).r])
    }

    fn with_byte(self) -> Diff {
        self.lifecycle_case()
            .inputs(&[Input::Of(SEEDS), Input::Of(BYTES)])
            .max_cases(SEEDS.len() * BYTES.len())
            .setup(|e, c| vec![world(e, c.word(0)).r, c.word(1)])
    }

    fn save_load(self) -> Diff {
        self.lifecycle_case()
            .inputs(&[Input::Of(SEEDS), Input::Of(MANAGERS), Input::Of(BLENDS)])
            .max_cases(SEEDS.len() * MANAGERS.len() * BLENDS.len())
            .setup(|e, c| {
                let w = world(e, c.word(0));
                vec![manager_of(&w, c.word(1)), w.buffer, c.word(2)]
            })
    }
}

/// The manager argument of a case: the world's or none.
fn manager_of(w: &World, pick: u32) -> u32 {
    if pick == 0 {
        0
    } else {
        w.manager
    }
}

#[test]
fn restart_sequence() {
    Diff::new(entry!(
        0x0056_3d80,
        refr_lifecycle::restart_sequence(u32, u32, u32, f32) -> bool
    ))
    .lifecycle_case()
    .inputs(&[
        Input::Of(SEEDS),
        Input::Of(MANAGERS),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(BLENDS),
    ])
    .max_cases(SEEDS.len() * 4 * BLENDS.len())
    .setup(|e, c| {
        let w = world(e, c.word(0));
        vec![
            w.r,
            manager_of(&w, c.word(1)),
            w.names[c.word(2) as usize],
            c.word(3),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn save_controller_manager() {
    Diff::new(entry!(
        0x0056_3f30,
        refr_lifecycle::save_controller_manager(u32, u32, f32)
    ))
    .save_load()
    .run()
    .assert_same();
}

#[test]
fn load_controller_manager() {
    Diff::new(entry!(
        0x0056_4010,
        refr_lifecycle::load_controller_manager(u32, u32, f32)
    ))
    .save_load()
    .run()
    .assert_same();
}

/// The counts of the branches the save, load and restart cases reach, over the Diffs' own cases, on
/// the translations.
fn branch_counts() -> [u32; 5] {
    let mut hits = [0u32; 5];
    for &seed in SEEDS {
        for &pick in MANAGERS {
            for &blend in BLENDS {
                for name in 0..4 {
                    let mut e = Engine::new_untyped_for_test();
                    let w = world(&mut e, seed);
                    let manager = manager_of(&w, pick);
                    e.call(0x0056_3d80, &args![w.r, manager, w.names[name], blend]);
                    e.call(0x0056_4010, &args![manager, w.buffer, blend]);
                    e.mem.set_u32(w.buffer + F_NEXT, 0);
                    e.call(0x0056_3f30, &args![manager, w.buffer, blend]);
                    for (k, hit) in (0u32..).zip(hits.iter_mut()) {
                        *hit += e.mem.u32(L_CONTROL + 4 * k);
                    }
                }
            }
        }
    }
    hits
}

#[test]
fn the_sequence_cases_reach_every_branch() {
    let [offset, limit, added, temporary, saved] = branch_counts();
    assert!(offset > 0, "no time under the offset time");
    assert!(limit > 0, "no time past the other limit");
    assert!(added > 0, "no update run");
    assert!(temporary > 0, "no entry without a sequence");
    assert!(saved > 0, "no sequence saved");
}

#[test]
fn class_of_3d() {
    // The node's reference: none, then the world's reference, its base form's type replaced by
    // each type around the exe's table (and none).
    const TYPES: &[u32] = &[
        0x100, 0x101, 0x102, 0, 0x14, 0x15, 0x16, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f,
        0x20, 0x21, 0x22, 0x27, 0x28, 0x29, 0x2a, 0x2b, 0x2c, 0x2e, 0x32, 0x33, 0x66, 0x67, 0x6c,
        0x73, 0x74, 0x75, 0xff,
    ];
    Diff::new(entry!(0x0056_4360, refr_lifecycle::class_of_3d(u32) -> u32))
        .lifecycle_case()
        .inputs(&[Input::Of(TYPES)])
        .setup(|e, c| {
            let w = world(e, 5);
            let node = block(e, OBJECT_SIZE);
            let t = c.word(0);
            if t == 0x100 {
                return vec![0];
            }
            e.mem
                .set_u32(node + N_REFERENCE, if t == 0x101 { 0 } else { w.r });
            let base = if t == 0x102 { 0 } else { block(e, OBJECT_SIZE) };
            if base != 0 {
                e.mem.set_u8(base + TYPE, t as u8);
            }
            e.mem.set_u32(w.r + BASE, base);
            vec![node]
        })
        .run()
        .assert_same();
}

#[test]
fn create_reference() {
    const KINDS: &[u32] = &[
        0x15, 0x16, 0x17, 0x39, 0x3a, 0x3b, 0x3c, 0x3d, 0x3e, 0x3f, 0x40, 0x41, 0x68, 0x69, 0x6a,
        0xff, 0x13a,
    ];
    Diff::new(entry!(
        0x0056_4480,
        refr_lifecycle::create_reference(u8, u8) -> u32
    ))
    .lifecycle_case()
    .inputs(&[Input::Of(SEEDS), Input::Of(KINDS), Input::Of(BYTES)])
    .max_cases(SEEDS.len() * KINDS.len())
    .setup(|e, c| {
        world(e, c.word(0));
        vec![c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn reference_kind() {
    Diff::new(entry!(
        0x0056_4820,
        refr_lifecycle::reference_kind(u32) -> u32
    ))
    .on_reference()
    .run()
    .assert_same();
}

#[test]
fn is_reference_kind() {
    Diff::new(entry!(0x0056_4900, refr_lifecycle::is_reference_kind(i32) -> bool))
        .family(&CELL_REFS)
        .inputs(&[Input::Of(&[
            0,
            0x39,
            0x3a,
            0x3b,
            0x40,
            0x41,
            0x68,
            0x69,
            0x6a,
            0x8000_003a,
            u32::MAX,
            0x13a,
        ])])
        .run()
        .assert_same();
}

#[test]
fn set_delete() {
    Diff::new(entry!(0x0056_4930, refr_lifecycle::set_delete(u32, u8)))
        .with_byte()
        .run()
        .assert_same();
}

#[test]
fn persistent_1e() {
    Diff::new(entry!(0x0056_49b0, refr_lifecycle::persistent_1e(u32) -> bool))
        .on_reference()
        .run()
        .assert_same();
}

#[test]
fn set_persistent_1e() {
    Diff::new(entry!(
        0x0056_4a00,
        refr_lifecycle::set_persistent_1e(u32, u8)
    ))
    .with_byte()
    .run()
    .assert_same();
}

#[test]
fn persistent_22() {
    Diff::new(entry!(0x0056_4ab0, refr_lifecycle::persistent_22(u32) -> bool))
        .on_reference()
        .run()
        .assert_same();
}

#[test]
fn set_persistent_22() {
    Diff::new(entry!(
        0x0056_4b00,
        refr_lifecycle::set_persistent_22(u32, u8)
    ))
    .with_byte()
    .run()
    .assert_same();
}

#[test]
fn base_slot_a8() {
    Diff::new(entry!(0x0056_4b70, refr_lifecycle::base_slot_a8(u32) -> bool))
        .on_reference()
        .run()
        .assert_same();
}

#[test]
fn base_slot_b0() {
    Diff::new(entry!(0x0056_4bc0, refr_lifecycle::base_slot_b0(u32) -> bool))
        .on_reference()
        .run()
        .assert_same();
}

#[test]
fn form_flag_100() {
    Diff::new(entry!(0x0056_4c10, refr_lifecycle::form_flag_100(u32) -> bool))
        .on_reference()
        .run()
        .assert_same();
}

#[test]
fn set_form_flag_100() {
    Diff::new(entry!(
        0x0056_4c60,
        refr_lifecycle::set_form_flag_100(u32, u8)
    ))
    .with_byte()
    .run()
    .assert_same();
}

#[test]
fn form_flag_100000() {
    Diff::new(entry!(0x0056_4cd0, refr_lifecycle::form_flag_100000(u32) -> bool))
        .on_reference()
        .run()
        .assert_same();
}

#[test]
fn set_form_flag_100000() {
    Diff::new(entry!(
        0x0056_4d20,
        refr_lifecycle::set_form_flag_100000(u32, u8)
    ))
    .with_byte()
    .run()
    .assert_same();
}

#[test]
fn targeted() {
    Diff::new(entry!(0x0056_4d80, refr_lifecycle::targeted(u32) -> bool))
        .on_reference()
        .run()
        .assert_same();
}

#[test]
fn set_targeted() {
    Diff::new(entry!(0x0056_4db0, refr_lifecycle::set_targeted(u32, u8)))
        .with_byte()
        .run()
        .assert_same();
}

#[test]
fn extra_92_flag_4() {
    Diff::new(entry!(0x0056_5050, refr_lifecycle::extra_92_flag_4(u32) -> bool))
        .on_reference()
        .run()
        .assert_same();
}
