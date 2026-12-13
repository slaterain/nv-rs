//! The differential tests of the animation family's `TESAnimGroup` (`engine_typed::animation::
//! anim_group`) against its translations.
//!
//! The world: the type table (each type's name and category, the category a pattern of the type),
//! the sections' names (a category's names empty from a row that depends on it), the movement and
//! weapon names, the power armour prefix, the bone names, the priority scale 250 and the zero point
//! (here 1, 2, 3, so the copy shows); groups with their id, times, notes and speed and sequences' items from the
//! case. What stands in (on both sides): `MemoryManager::Allocate` under the C runtime family's
//! `operator new` (a fresh block), `operator delete` and the sized free, the invalid actions log, a
//! sequence's bone priority, the reallocation (`0042f5d0`: a fresh block with the old words) and
//! three imports (the interlocked count and `GetLastError`).
//! Everything else runs: translated on one side, native on the other, but for `strlen` and the
//! point's length, which run their translations on both sides.
//!
//! The note priority's product runs at the thread's precision, so its comparison runs under both
//! control words; the rest has no float maths. Floats compare bit for bit.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::{MAIN_THREAD, OTHER_THREADS};
use engine_typed::animation::{self, anim_group};
use engine_typed::{crt, dispatch};

/// The type table's first name and its row; the sections' names; the movement, weapon and bone
/// names; the power armour prefix; the vtable page's priority scale; the zero point.
const TYPE_NAMES: u32 = 0x0119_77d8;
const TYPE_ROW: u32 = 0x24;
const SECTION_NAMES: u32 = 0x0119_9a50;
const MOVE_NAMES: u32 = 0x0119_7794;
const WEAPON_NAMES: u32 = 0x0119_77a4;
const PRIORITY_BONES: u32 = 0x0119_9bcc;
const PA_PREFIX: u32 = 0x0104_85c4;
const NOTE_PRIORITY_SCALE: u32 = 0x0104_84f0;
const ZERO_POINT: u32 = 0x011f_426c;

/// The stand-ins, first `MemoryManager::allocate`, which `operator new` calls (`operator new`
/// itself is native in the CRT family).
const ALLOCATE: u32 = 0x00aa_3e40;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const LOG: u32 = 0x005b_5e40;
const SEQUENCE_PRIORITY: u32 = 0x004e_f9a0;
const REALLOCATE: u32 = 0x0042_f5d0;
const INCREMENT: u32 = 0x00fd_f1c0;
const DECREMENT: u32 = 0x00fd_f1c4;
const LAST_ERROR: u32 = 0x00fd_f094;
/// What the translations call and the typed versions do in place: the family's own id getters and
/// tests, the point's constructor (a leaf that does nothing), `_isnan`, and what the C runtime
/// family's `sqrt` does in place under the point's length (`__fload_withFB` and the shared body).
const IN_PLACE: [u32; 11] = [
    0x005f_2440,
    0x005f_23c0,
    0x005f_2400,
    0x005f_2610,
    0x005f_26b0,
    0x005f_25a0,
    0x005f_2750,
    0x0068_15c0,
    0x00ec_75b1,
    0x00ed_27c5,
    0x00ec_605d,
];
/// `strlen` (the forms family's) goes by address: the forms family's own tests run its direct
/// branch.
const STRLEN: u32 = 0x0044_a670;
/// `NiPoint3::Length` (the pathing family's) goes by address too, to its translation on both sides:
/// its maths is native and the pathing family's own tests compare it.
const LENGTH: u32 = 0x0045_7990;

const ONE: u32 = 0x3f80_0000;
const TWO: u32 = 0x4000_0000;
const THREE: u32 = 0x4040_0000;
const SNAN: u32 = 0x7f80_0001;

/// Group ids: the invalid one, each range's edges, the iron sights table's edges, ids with the
/// upper bits set.
const GROUPS: Input = Input::Of(&[
    0, 1, 2, 0xff, 0x11, 0x16, 0x17, 0x10, 0x13, 0x14, 0x16, 0x1c, 0x1d, 0x20, 0x49, 0x4a, 0x4f,
    0x50, 0x5b, 0x5c, 0x5f, 0x65, 0x66, 0x68, 0x69, 0x6c, 0x95, 0x96, 0xa9, 0xaa, 0xab, 0xb0, 0xb1,
    0xc7, 0xc8, 0xfe, 0x1ff, 0x7aff, 0x81f0, 0xffff, 0x3a14, 0x8c5c, 0x12b1, 0x0f4d,
]);

/// Words: a category or a type in a signed range test, around each range.
const SMALL: Input = Input::Of(&[
    0,
    4,
    5,
    6,
    7,
    9,
    10,
    0x13,
    0x14,
    0x16,
    0x1d,
    0x5b,
    0x5c,
    0x69,
    0x95,
    0x96,
    0xb0,
    0xb1,
    0xc7,
    0xc8,
    0x96 + 0x81,
    0xffff_ffff,
    0x8000_0000,
    0x7fff_ffff,
    0x100,
]);

/// The Gamebryo heap behind `00aa13e0` and `00aa1460` (native in the CRT family): the allocator
/// reference at `011f6080`, through a word to an allocator whose vtable's +4 and +8 are `allocate`
/// and `free` (thiscall: after the allocator, allocate's first word points at the size; free's are block, 3, size).
fn gamebryo_heap(e: &mut Engine, allocate: AbiFn, free: AbiFn) {
    if !e.mem.is_mapped(0x011f_6080) {
        e.map(0x011f_6000, 0x1000);
    }
    let vtable = e.mem.alloc(0xc);
    e.mem.set_u32(vtable + 4, 0x00ff_e100);
    e.mem.set_u32(vtable + 8, 0x00ff_e104);
    let allocator = e.mem.alloc(4);
    e.mem.set_u32(allocator, vtable);
    let holder = e.mem.alloc(4);
    e.mem.set_u32(holder, allocator);
    e.mem.set_u32(0x011f_6080, holder);
    e.register(0x00ff_e100, allocate);
    e.register(0x00ff_e104, free);
}

fn words(e: &mut Engine, at: u32, w: &[u32]) {
    for (i, v) in (0u32..).zip(w) {
        e.mem.set_u32(at + 4 * i, *v);
    }
}

fn block(e: &mut Engine, size: u32, w: &[u32]) -> u32 {
    let a = e.mem.alloc(size.max(4 * w.len() as u32));
    words(e, a, w);
    a
}

/// A string in guest memory.
fn text(e: &mut Engine, s: &str) -> u32 {
    let a = e.mem.alloc(s.len() as u32 + 4);
    for (i, b) in (0u32..).zip(s.bytes()) {
        e.mem.set_u8(a + i, b);
    }
    e.mem.set_u8(a + s.len() as u32, 0);
    a
}

const MOVES: [&str; 4] = ["", "mt", "sneak", "run"];
const WEAPONS: [&str; 12] = [
    "", "h2h", "1hm", "2hm", "1hp", "2hr", "2ha", "2hh", "2hl", "1gt", "1md", "1lm",
];

/// The exe's data and the stand-ins.
fn world(e: &mut Engine) {
    for (page, size) in [
        (0x0104_8000, 0x1000),
        (0x0119_7000, 0x3000),
        (0x011f_4000, 0x1000),
    ] {
        e.map(page, size);
    }
    let empty = text(e, "");
    let names = [text(e, "Idle"), text(e, "Attack"), text(e, "Reload")];
    for t in 0..0x100u32 {
        let row = TYPE_NAMES + TYPE_ROW * t;
        e.mem.set_u32(row, names[(t % 3) as usize]);
        // The category: the type mod 12, so the ids of the tests reach every category (6 and 9
        // both ways, the attack range's edges 4, 5, 9 and 10).
        e.mem.set_u32(row + 0xc, t % 12);
    }
    let section = text(e, "Loop");
    // A category's names: c % 6 of them, and six for category 11, so the cap of five is reached
    // (categories 5 and 11) and holds (11).
    for r in 0..7u32 {
        for c in 0..12u32 {
            let named = r < c % 6 || (c == 11 && r < 6);
            let name = if named { section } else { empty };
            e.mem.set_u32(SECTION_NAMES + 0x2c * r + 4 * c, name);
        }
    }
    for (i, m) in (0u32..).zip(MOVES) {
        let t = text(e, m);
        e.mem.set_u32(MOVE_NAMES + 4 * i, t);
    }
    for (i, w) in (0u32..).zip(WEAPONS) {
        let t = text(e, w);
        e.mem.set_u32(WEAPON_NAMES + 4 * i, t);
    }
    for (i, b) in (0u32..).zip(b"pa\0") {
        e.mem.set_u8(PA_PREFIX + i, *b);
    }
    for i in 0..8u32 {
        let name = if i % 3 == 1 { 0 } else { text(e, "Bip01") };
        e.mem.set_u32(PRIORITY_BONES + 4 * i, name);
    }
    e.mem.set_u64(NOTE_PRIORITY_SCALE, 250.0f64.to_bits());
    words(e, ZERO_POINT, &[ONE, TWO, THREE]);
    e.register(ALLOCATE, |e, a| {
        let p = e.mem.alloc(a[1].clamp(4, 0x400));
        e.mem.set_u32(p, 0x5a5a_5a5a);
        Ret {
            eax: p,
            ..Ret::default()
        }
    });
    e.register(OPERATOR_DELETE, |_, _| Ret::default());
    gamebryo_heap(e, |_, _| Ret::default(), |_, _| Ret::default());
    e.register(LOG, |_, _| Ret::default());
    // A bone's priority: from the name's address and the sequence.
    e.register(SEQUENCE_PRIORITY, |_, a| Ret {
        eax: a[0] ^ a[1].rotate_left(5) ^ 0x1234_5600,
        ..Ret::default()
    });
    // The reallocation: a fresh block holding the old block's words (up to its new size).
    e.register(REALLOCATE, |e, a| {
        let size = a[1].clamp(4, 0x400);
        let p = e.mem.alloc(size);
        if a[0] != 0 {
            for i in (0..size).step_by(4) {
                let w = e.mem.u32(a[0] + i);
                e.mem.set_u32(p + i, w);
            }
        }
        Ret {
            eax: p,
            ..Ret::default()
        }
    });
    // The imports a Diff can't run: `InterlockedIncrement` and `InterlockedDecrement` (the ref
    // object's count) and `GetLastError` (the square root's NaN path).
    e.register(INCREMENT, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], n);
        Ret {
            eax: n,
            ..Ret::default()
        }
    });
    e.register(DECREMENT, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], n);
        Ret {
            eax: n,
            ..Ret::default()
        }
    });
    e.register(LAST_ERROR, |_, _| Ret::default());
}

/// What every test adds: the families the functions reach and the stand-ins' addresses.
trait Common {
    fn common(self) -> Diff;
    /// The same for a function the others do in place: its own call is not left out.
    fn common_but(self, tested: u32) -> Diff;
}

impl Common for Diff {
    fn common(self) -> Diff {
        self.common_but(0)
    }

    fn common_but(self, tested: u32) -> Diff {
        let in_place: Vec<u32> = IN_PLACE.into_iter().filter(|a| *a != tested).collect();
        self.family_with_doubles(&animation::ANIMATION)
            .family_with_doubles(&crt::CRT)
            .family_with_doubles(&dispatch::DISPATCH)
            .family(&leaf::LEAVES)
            .goes_by_address(&[STRLEN, LENGTH, REALLOCATE])
            .ignore_calls(&in_place)
    }
}

/// A group (0x3c bytes) of id `group`: `times` times (the low byte; bit 8: an array even for 0;
/// bit 9: a NaN at 1; bit 10: no array even with a count), their words from `floats`; `notes` notes
/// (the low byte; bit 8: no array);
/// the speed `floats`.
fn group_at(e: &mut Engine, floats: [u32; 3], group: u32, times: u32, notes: u32) -> u32 {
    let g = block(e, 0x3c, &[0x6161_6161; 15]);
    e.mem.set_u16(g + 0x10, group as u16);
    e.mem.set_u32(g + 0x14, times & 0xff);
    let array = if (times & 0xff == 0 && times & 0x100 == 0) || times & 0x400 != 0 {
        0
    } else {
        let a = e.mem.alloc(0x20);
        for i in 0..8u32 {
            let b = floats[i as usize % 3] ^ (i << 3);
            e.mem.set_u32(a + 4 * i, b);
        }
        if times & 0x200 != 0 {
            e.mem.set_u32(a + 4, 0x7fc0_0000);
        }
        a
    };
    e.mem.set_u32(g + 0x18, array);
    let notes_array = if notes & 0x100 != 0 {
        0
    } else {
        let a = e.mem.alloc(0x80);
        for i in 0..0x20u32 {
            e.mem.set_u32(a + 4 * i, 0x2000_0000 | i);
        }
        a
    };
    e.mem.set_u32(g + 0x34, notes & 0xff);
    e.mem.set_u32(g + 0x38, notes_array);
    words(e, g + 0x1c, &floats);
    g
}

/// The case's floats `at`.
fn floats(case: &Case, at: usize) -> [u32; 3] {
    [at, at + 1, at + 2].map(|i| case.f32(i).to_bits())
}

/// Fixed floats.
const FIXED: [u32; 3] = [ONE, TWO, THREE];

// ---- The id's parts and the type table's tests ----

#[test]
fn anim9_pack() {
    Diff::new(entry!(
        0x005f_2370,
        anim_group::pack(u32, u32, u32, u8) -> u32
    ))
    .common()
    .inputs(&[
        Input::Of(&[0, 1, 3, 7, 0x10, 0xffff_ffff]),
        Input::Of(&[0, 1, 0xb, 0xff, 0x1ff, 0xffff_0102]),
        Input::Of(&[0, 0x14, 0xff, 0x100, 0xffff, 0x1_0000, 0xfff0_00aa]),
        Input::Of(&[0, 1, 2, 0xff, 0x100]),
    ])
    .run()
    .assert_same();
}

/// What the tests of a kind share: the inputs and the set-up.
trait Kinds {
    /// A group id, the upper half of its word as the callers' pushes leave it, for the function at
    /// `tested`.
    fn ids(self, tested: u32) -> Diff;
    /// A category or type word, for the function at `tested`.
    fn small(self, tested: u32) -> Diff;
    /// A group of the case's id.
    fn of_group(self) -> Diff;
    /// A note of a group, the value a word.
    fn note_words(self) -> Diff;
    /// A setter of a group, the value a word.
    fn setter(self) -> Diff;
}

impl Kinds for Diff {
    fn ids(self, tested: u32) -> Diff {
        self.common_but(tested).inputs(&[GROUPS]).setup(|e, case| {
            world(e);
            vec![case.word(0) | 0x00ab_0000]
        })
    }

    fn small(self, tested: u32) -> Diff {
        self.common_but(tested).inputs(&[SMALL])
    }

    fn of_group(self) -> Diff {
        self.common().inputs(&[GROUPS]).setup(|e, case| {
            world(e);
            let g = block(e, 0x3c, &[0x6161_6161; 15]);
            e.mem.set_u16(g + 0x10, case.word(0) as u16);
            vec![g]
        })
    }

    fn note_words(self) -> Diff {
        self.common()
            .inputs(&[
                NOTE_WORDS[0],
                NOTE_WORDS[1],
                Input::Of(&[ONE, SNAN, 0xffc0_0001, 0x1234_5678]),
            ])
            .setup(|e, case| note_case(e, case, case.word(2)))
    }

    fn setter(self) -> Diff {
        self.common()
            .inputs(&[Input::Of(&[0, 7, 0x1ff, 0xdead_beef])])
            .setup(|e, case| {
                world(e);
                let g = block(e, 0x3c, &[0x6161_6161; 15]);
                vec![g, case.word(0)]
            })
    }
}

#[test]
fn anim9_parts_of_an_id() {
    Diff::new(entry!(0x005f_23c0, anim_group::movement_of(u16) -> u32))
        .ids(0x005f_23c0)
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_2400, anim_group::weapon_of(u16) -> u32))
        .ids(0x005f_2400)
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_2440, anim_group::type_of(u16) -> u32))
        .ids(0x005f_2440)
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_25d0, anim_group::category_9(u16) -> bool))
        .ids(0x005f_25d0)
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_2540, anim_group::is_attack(u16) -> bool))
        .ids(0x005f_2540)
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_2630, anim_group::is_aim(u16) -> bool))
        .ids(0x005f_2630)
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_2670, anim_group::category_6(u16) -> bool))
        .ids(0x005f_2670)
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_2720, anim_group::is_iron_sights(u16) -> bool))
        .ids(0x005f_2720)
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_4cc0, anim_group::is_idle_type(u16) -> bool))
        .ids(0x005f_4cc0)
        .run()
        .assert_same();
}

#[test]
fn anim9_range_tests() {
    Diff::new(entry!(0x005f_2610, anim_group::category_is_9(u32) -> bool))
        .small(0x005f_2610)
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_26b0, anim_group::category_is_6(u32) -> bool))
        .small(0x005f_26b0)
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_25a0, anim_group::category_5_to_9(i32) -> bool))
        .small(0x005f_25a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_2700, anim_group::is_reload_type(i32) -> bool))
        .small(0x005f_2700)
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_2750, anim_group::is_iron_sights_type(u32) -> bool))
        .small(0x005f_2750)
        .run()
        .assert_same();
}

/// The iron sights table read whole: every type from 0 to 0x1ff.
#[test]
fn anim9_iron_sights_every_type() {
    const EVERY: [u32; 0x200] = {
        let mut a = [0u32; 0x200];
        let mut i = 0;
        while i < 0x200 {
            a[i] = i as u32;
            i += 1;
        }
        a
    };
    Diff::new(entry!(
        0x005f_2750,
        anim_group::is_iron_sights_type(u32) -> bool
    ))
    .common_but(0x005f_2750)
    .inputs(&[Input::Of(&EVERY)])
    .max_cases(0x200)
    .run()
    .assert_same();
}

#[test]
fn anim9_parts_of_a_group() {
    Diff::new(entry!(0x005f_23a0, anim_group::movement(Ptr<_>) -> u32))
        .of_group()
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_23e0, anim_group::weapon(Ptr<_>) -> u32))
        .of_group()
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_2420, anim_group::kind(Ptr<_>) -> u32))
        .of_group()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005f_26c0,
        anim_group::kind_5c_to_65(Ptr<_>) -> bool
    ))
    .of_group()
    .run()
    .assert_same();
}

// ---- Construction ----

#[test]
fn anim9_set_type() {
    Diff::new(entry!(0x005f_2450, anim_group::set_type(Ptr<_>, u32)))
        .common()
        .inputs(&[GROUPS, Input::Flag])
        .setup(|e, case| {
            world(e);
            let g = block(e, 0x3c, &[0x6161_6161; 15]);
            // Old times or none.
            let old = if case.word(1) == 1 {
                block(e, 8, &[1, 2])
            } else {
                0
            };
            e.mem.set_u32(g + 0x18, old);
            vec![g, case.word(0) | 0x7700_0000]
        })
        .run()
        .assert_same();
}

#[test]
fn anim9_construct() {
    Diff::new(entry!(
        0x005f_21c0,
        anim_group::construct(Ptr<_>, u16) -> Ptr<_>
    ))
    .common()
    .inputs(&[GROUPS])
    .setup(|e, case| {
        world(e);
        let g = block(e, 0x3c, &[0x6161_6161; 15]);
        vec![g, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn anim9_destruct() {
    Diff::new(entry!(0x005f_22d0, anim_group::destruct(Ptr<_>)))
        .common()
        .inputs(&[Input::Of(&[0, 3, 0x101])])
        .setup(|e, case| {
            world(e);
            let g = block(e, 0x3c, &[0x6161_6161; 15]);
            let times = if case.word(0) == 0 {
                0
            } else {
                block(e, 8, &[1, 2])
            };
            words(e, g + 0x18, &[times]);
            let notes = if case.word(0) & 0x100 != 0 {
                0
            } else {
                block(e, 0x10, &[3])
            };
            words(e, g + 0x34, &[case.word(0) & 0xff, notes]);
            vec![g]
        })
        .run()
        .assert_same();
}

#[test]
fn anim9_delete() {
    Diff::new(entry!(
        0x005f_22a0,
        anim_group::delete(Ptr<_>, u32) -> Ptr<_>
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 0xffff_fffe])])
    .setup(|e, case| {
        world(e);
        let g = block(e, 0x3c, &[0x6161_6161; 15]);
        let times = block(e, 8, &[1, 2]);
        words(e, g + 0x18, &[times]);
        vec![g, case.word(0)]
    })
    .run()
    .assert_same();
}

// ---- Notes ----

/// The note tests' words: the count of notes (bit 8: no array), the index.
const NOTE_WORDS: [Input; 2] = [
    Input::Of(&[0, 1, 3, 4, 0x103, 0x100]),
    Input::Of(&[0, 1, 2, 3, 4, 0xffff_ffff]),
];

fn note_case(e: &mut Engine, case: &Case, value: u32) -> Vec<u32> {
    world(e);
    let g = group_at(e, FIXED, 0x14, 0, case.word(0));
    vec![g, case.word(1), value]
}

#[test]
fn anim9_set_note_count() {
    Diff::new(entry!(0x005f_2820, anim_group::set_note_count(Ptr<_>, u32)))
        .common()
        .inputs(&[NOTE_WORDS[0], Input::Of(&[0, 1, 2, 3, 5, 8])])
        .setup(|e, case| {
            world(e);
            let notes = case.word(0);
            let g = block(e, 0x3c, &[0x6161_6161; 15]);
            // A count of notes with their array (never a count without one).
            let array = if notes & 0xff == 0 {
                0
            } else {
                let a = e.mem.alloc(0x80);
                for i in 0..0x20u32 {
                    e.mem.set_u32(a + 4 * i, 0x2000_0000 | i);
                }
                a
            };
            words(e, g + 0x34, &[notes & 0xff, array]);
            vec![g, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn anim9_set_note_words() {
    Diff::new(entry!(
        0x005f_2a30,
        anim_group::set_note_word(Ptr<_>, u32, u32)
    ))
    .note_words()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005f_2b20,
        anim_group::set_note_weight(Ptr<_>, u32, u32)
    ))
    .note_words()
    .run()
    .assert_same();
}

#[test]
fn anim9_set_note_time() {
    Diff::new(entry!(
        0x005f_29f0,
        anim_group::set_note_time(Ptr<_>, u32, f32)
    ))
    .common()
    .inputs(&[NOTE_WORDS[0], NOTE_WORDS[1], Input::F32])
    .setup(|e, case| {
        let value = case.f32(2).to_bits();
        note_case(e, case, value)
    })
    .run()
    .assert_same();
}

#[test]
fn anim9_set_note_priority_weight() {
    Diff::new(entry!(
        0x005f_2a70,
        anim_group::set_note_priority_weight(Ptr<_>, u32, u8, u32)
    ))
    .common()
    .inputs(&[
        NOTE_WORDS[0],
        NOTE_WORDS[1],
        Input::Of(&[0, 0xfa, 0x1ff]),
        Input::Of(&[ONE, SNAN]),
    ])
    .setup(|e, case| {
        let mut w = note_case(e, case, case.word(2));
        w.push(case.word(3));
        w
    })
    .run()
    .assert_same();
}

/// The priority from a float: values whose product with 250 rounds differently at 24 and 53
/// bits (near an integer), NaNs, huge values, negatives; under both control words.
#[test]
fn anim9_set_note_priority() {
    for word in [OTHER_THREADS, MAIN_THREAD] {
        Diff::new(entry!(
            0x005f_2ac0,
            anim_group::set_note_priority(Ptr<_>, u32, f32)
        ))
        .common()
        .inputs(&[
            NOTE_WORDS[0],
            NOTE_WORDS[1],
            Input::Of(&[
                0x3ca3_d70a,
                0x3d13_74bc,
                0x3d23_d70a,
                0x3d34_3958,
                0x3d75_c28f,
                0x3f7f_ffff,
                0x3e4c_cccd,
                0x3f80_0000,
                0xbf00_0001,
                0x7f7f_ffff,
                0x7fc0_0000,
                SNAN,
                0x4f00_0000,
                0x3f00_0000,
                0x4149_0fdb,
            ]),
        ])
        .setup(|e, case| note_case(e, case, case.word(2)))
        .control_words(&[word])
        .run()
        .assert_same();
    }
}

// ---- Times ----

/// The time tests' words: the count of times (bit 8: an array with a count of 0, bit 9: a NaN at
/// 1, bit 10: no array with a count), the index.
const TIME_WORDS: [Input; 2] = [
    Input::Of(&[0, 1, 2, 4, 0x100, 0x204, 0x202, 0x404]),
    Input::Of(&[0, 1, 3, 4, 0x7fff_ffff, 0x8000_0000, 0xffff_ffff]),
];

#[test]
fn anim9_time_at() {
    Diff::new(entry!(0x005f_3780, anim_group::time_at(Ptr<_>, u32) -> f32))
        .common()
        .inputs(&[
            TIME_WORDS[0],
            TIME_WORDS[1],
            GROUPS,
            Input::F32,
            Input::F32,
            Input::F32,
        ])
        .setup(|e, case| {
            world(e);
            let g = group_at(e, floats(case, 3), case.word(2), case.word(0), 0);
            vec![g, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn anim9_set_time() {
    Diff::new(entry!(
        0x005f_3740,
        anim_group::set_time(Ptr<_>, u32, f32) -> bool
    ))
    .common()
    .inputs(&[
        TIME_WORDS[0],
        TIME_WORDS[1],
        Input::Of(&[ONE, SNAN, 0xff80_0000]),
    ])
    .setup(|e, case| {
        world(e);
        let g = group_at(e, FIXED, 0x14, case.word(0), 0);
        vec![g, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

// ---- Blend frames, parent, item priorities, speed, bone priorities ----

#[test]
fn anim9_setters() {
    Diff::new(entry!(
        0x005f_4b70,
        anim_group::set_blend_frames(Ptr<_>, u8)
    ))
    .setter()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005f_4b90,
        anim_group::set_blend_out_frames(Ptr<_>, u8)
    ))
    .setter()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005f_4bb0,
        anim_group::set_parent_name(Ptr<_>, u32)
    ))
    .setter()
    .run()
    .assert_same();
}

/// A controller sequence: its item count (+0xc) and 16-byte items (+0x14).
fn items_case(e: &mut Engine, case: &Case) -> Vec<u32> {
    world(e);
    let s = block(e, 0x20, &[0x7171_7171; 8]);
    let entries = e.mem.alloc(0x40);
    for i in 0..0x10u32 {
        e.mem.set_u32(entries + 4 * i, 0x0302_0100 + i);
    }
    words(e, s + 0xc, &[case.word(0)]);
    words(e, s + 0x14, &[entries]);
    vec![s, case.word(1), case.word(2)]
}

const ITEM_WORDS: [Input; 3] = [
    Input::Of(&[0, 1, 4]),
    Input::Of(&[0, 1, 3, 4, 0xffff_ffff]),
    Input::Of(&[0, 0x5a, 0x1ff]),
];

#[test]
fn anim9_item_priorities() {
    Diff::new(entry!(
        0x005f_4bd0,
        anim_group::set_item_priority(Ptr<_>, u32, u8)
    ))
    .common()
    .inputs(&ITEM_WORDS)
    .setup(items_case)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005f_4c00,
        anim_group::item_priority(Ptr<_>, u32) -> u8
    ))
    .common()
    .inputs(&ITEM_WORDS)
    .setup(|e, case| {
        let w = items_case(e, case);
        vec![w[0], w[1]]
    })
    .run()
    .assert_same();
}

#[test]
fn anim9_speed() {
    Diff::new(entry!(0x005f_4c40, anim_group::set_speed(Ptr<_>, Ptr<_>)))
        .common()
        .inputs(&[Input::F32, Input::F32, Input::F32])
        .setup(|e, case| {
            world(e);
            let g = block(e, 0x3c, &[0x6161_6161; 15]);
            let p = block(e, 0xc, &[0; 3]);
            for i in 0..3u32 {
                let b = case.f32(i as usize).to_bits();
                e.mem.set_u32(p + 4 * i, b);
            }
            vec![g, p]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005f_4c90,
        anim_group::speed(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .common()
    .inputs(&[Input::F32, Input::F32, Input::F32])
    .setup(|e, case| {
        world(e);
        let g = group_at(e, floats(case, 0), 0x14, 0, 0);
        vec![g, block(e, 0xc, &[0x5a5a_5a5a; 3])]
    })
    .run()
    .assert_same();
}

/// The speed's components: no NaN, whose root takes the C runtime's error path (`errno` through the
/// thread's data, which no Diff engine has); the length's own tests are the pathing family's.
const SPEED_WORDS: Input = Input::Of(&[
    0,
    0x8000_0000,
    ONE,
    0xbf80_0000,
    0x3f8c_cccd,
    0x4049_0fdb,
    0xc2c8_0000,
    0x0000_0001,
    0x7f7f_ffff,
    0xff80_0000,
]);

#[test]
fn anim9_speed_length() {
    for word in [OTHER_THREADS, MAIN_THREAD] {
        Diff::new(entry!(0x005f_4c70, anim_group::speed_length(Ptr<_>) -> f32))
            .common()
            .inputs(&[SPEED_WORDS, SPEED_WORDS, SPEED_WORDS])
            .setup(|e, case| {
                world(e);
                let speed = [case.word(0), case.word(1), case.word(2)];
                vec![group_at(e, speed, 0x14, 0, 0)]
            })
            .control_words(&[word])
            .run()
            .assert_same();
    }
}

#[test]
fn anim9_fill_priorities() {
    Diff::new(entry!(
        0x005f_4d00,
        anim_group::fill_priorities(Ptr<_>, Ptr<_>)
    ))
    .common()
    .inputs(&[Input::Of(&[0x0abc_0000, 0x0def_0004])])
    .setup(|e, case| {
        world(e);
        let g = block(e, 0x3c, &[0x6161_6161; 15]);
        vec![g, case.word(0)]
    })
    .run()
    .assert_same();
}

// ---- Texts ----

/// Texts by pattern: line feeds and carriage returns in runs, at the end, none.
const LINES: [&str; 7] = [
    "first\nsecond",
    "first\r\n\r\nsecond",
    "no line feed",
    "ends\n",
    "ends\n\r\n",
    "\n\nthird",
    "",
];

#[test]
fn anim9_next_line() {
    Diff::new(entry!(0x005f_3870, anim_group::next_line(Ptr<_>) -> Ptr<_>))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .setup(|e, case| {
            world(e);
            vec![text(e, LINES[case.word(0) as usize])]
        })
        .run()
        .assert_same();
}

/// A file name from the case: a folder or none, the power armour prefix (lower, upper or none),
/// a movement (or none), a weapon (or none).
#[test]
fn anim9_parse_file_name() {
    Diff::new(entry!(
        0x005f_38d0,
        anim_group::parse_file_name(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>)
    ))
    .common()
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 4, 7, 11]),
    ])
    .max_cases(256)
    .setup(|e, case| {
        world(e);
        let folder = if case.word(0) == 1 {
            "meshes\\characters\\"
        } else {
            ""
        };
        let prefix = ["", "pa", "PA"][case.word(1) as usize];
        let name = format!(
            "{folder}{prefix}{}{}attackleft.kf",
            MOVES[case.word(2) as usize],
            WEAPONS[case.word(3) as usize].to_uppercase()
        );
        let n = text(e, &name);
        let out = block(e, 0xc, &[0x4545_4545; 3]);
        vec![n, out, out + 4, out + 8]
    })
    .run()
    .assert_same();
}
