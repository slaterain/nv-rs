//! The differential test of the face morphs' classes (`engine_typed::facegen::morph`) against the
//! translations: `BSFaceGenMorph` and its differential and statistical kinds (constructors,
//! destructors, the count's minimum), `BSFaceGenMorphData` with its head and hair kinds (the sort of
//! a FaceGen model's morphs into the head's tables, the hair's morph and its apply),
//! `BSFaceGenBaseMorphExtraData`, the morph collections' entries and size, and the `"FOD"` name.
//!
//! A FaceGen model is built in the test: its differential collection (+0xc0: 0x34-byte entries, a
//! name and a vertex list at +0x1c) and statistical collection (+0xd8: 0x38-byte entries, a name,
//! a basis at +0x1c and an index vector at +0x20), with names that land in each of the head's
//! tables, names that land nowhere and names met twice. The morphs' vtables are the real ones (their
//! deleting destructors and `ApplyMorph`), so the head's and hair's deletes and the hair's apply run
//! the class's own functions on both sides. Doubles stand in for the allocator, the names and their
//! compare, the collections' vertex lists, the geometry's lock and the extra data's base.
//!
//! The coordinates are copied through `FLD`/`FSTP` pairs: they try a signalling NaN too.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::leaf;
use engine_typed::facegen::{self, morph};

const TEST: u32 = 0x0300_0000;
/// The case's words the doubles answer: the allocation of this size fails; the geometry locks.
const FAILING_SIZE: u32 = TEST;
const LOCKS: u32 = TEST + 4;
/// Counters: the CRT's invalid-index reports.
const INVALID: u32 = TEST + 8;
/// An "other" morph vtable, its `ApplyMorph` and deleting destructor (doubles).
const OTHER_VTABLE: u32 = TEST + 0x100;
const D_OTHER_APPLY: u32 = TEST + 0x800;
const D_OTHER_DELETE: u32 = TEST + 0x804;
/// The morphs' vtables and their functions (slot 0 the deleting destructor, slot +4 `ApplyMorph`).
const MORPH_VTABLE: u32 = 0x0106_5cb8;
const DIFFERENTIAL_VTABLE: u32 = 0x0106_5cc4;
const STATISTICAL_VTABLE: u32 = 0x0106_5cd0;
/// The custom morph names and the extra data's name word.
const CUSTOM_NAMES: u32 = 0x0119_b49c;
const EXTRA_DATA_NAME: u32 = 0x011d_5b8c;
/// The names the name doubles give: expressions, modifiers, phonemes, and the custom ones.
const EXPRESSION: u32 = 0x1000;
const MODIFIER: u32 = 0x2000;
const PHONEME: u32 = 0x3000;
const CUSTOM: u32 = 0x4000;
/// `"HairMorph"`.
const HAIR_MORPH: u32 = 0x0106_5f4c;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// The world every case starts from: the exe's pages read, the vtables and the doubles.
fn world(e: &mut Engine) {
    e.map(TEST, 0x1000);
    e.map(0x0101_2000, 0x1000);
    e.mem.set_f64(0x0101_2060, 0.0);
    e.mem.set_f64(0x0101_2070, 1.0);
    e.map(0x0106_5000, 0x1000);
    e.map(0x0119_b000, 0x1000);
    e.map(0x011d_5000, 0x1000);
    for (vtable, slots) in [
        (MORPH_VTABLE, [0x0066_06b0, 0]),
        (DIFFERENTIAL_VTABLE, [0x0066_07f0, 0x0066_0860]),
        (STATISTICAL_VTABLE, [0x0066_0a20, 0x0066_0a90]),
        (OTHER_VTABLE, [D_OTHER_DELETE, D_OTHER_APPLY]),
    ] {
        e.mem.set_u32(vtable, slots[0]);
        e.mem.set_u32(vtable + 4, slots[1]);
    }
    e.mem.set_u32(CUSTOM_NAMES, CUSTOM);
    e.mem.set_u32(CUSTOM_NAMES + 4, CUSTOM + 1);
    e.mem.set_u32(EXTRA_DATA_NAME, 0x0700_0000);
    e.mem.set_u32(FAILING_SIZE, 0xffff_ffff);

    e.register(D_OTHER_APPLY, |_, _| ret(0));
    e.register(D_OTHER_DELETE, |_, a| ret(a[0]));
    // The allocator: the case's failing size, and anything past 64 KiB, fail.
    e.register(0x0040_1000, |e, a| {
        if a[0] == e.mem.u32(FAILING_SIZE) || a[0] > 0x1_0000 {
            ret(0)
        } else {
            ret(e.mem.alloc(a[0].max(1)))
        }
    });
    for nothing in [
        0x0040_1030, // operator delete
        0x00aa_1460, // the sized delete
        0x0040_1050, // the vector constructor
        0x005b_5e40, // the log print
        0x00a7_b300, // the extra data's base destructor
        0x00a6_73d0, // the geometry's unlock
        0x004b_9900, // the name's deleting destructor
    ] {
        e.register(nothing, |_, _| ret(0));
    }
    e.register(0x0040_3d30, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u8(a[0] + i, a[1] as u8);
        }
        ret(a[0])
    });
    e.register(0x0040_1460, |e, a| {
        for i in 0..a[2] {
            let b = e.mem.u8(a[1] + i);
            e.mem.set_u8(a[0] + i, b);
        }
        ret(a[0])
    });
    e.register(0x00ec_7c56, |e, _| {
        let n = e.mem.u32(INVALID);
        e.mem.set_u32(INVALID, n + 1);
        ret(0)
    });
    // The bases: the morph data's writes a vtable and a count, the extra data's its name.
    e.register(0x0049_68b0, |e, a| {
        e.mem.set_u32(a[0], 0x0300_0300);
        e.mem.set_u32(a[0] + 4, 0);
        ret(a[0])
    });
    e.register(0x0049_6910, |e, a| {
        e.mem.set_u32(a[0] + 4, 0xdead);
        ret(0)
    });
    e.register(0x00a7_b440, |e, a| {
        e.mem.set_u32(a[0], 0x0300_0310);
        e.mem.set_u32(a[0] + 4, a[1]);
        ret(a[0])
    });
    // The names: the entry's first word, the category's name by index, the compare, the text.
    e.register(0x0044_a560, |e, a| ret(e.mem.u32(a[0])));
    e.register(0x005d_d830, |_, a| ret(EXPRESSION + a[0]));
    e.register(0x005d_d840, |_, a| ret(MODIFIER + a[0]));
    e.register(0x005d_d850, |_, a| ret(PHONEME + a[0]));
    e.register(0x0040_4dc0, |_, a| ret(u32::from(a[0] != a[1])));
    e.register(0x0046_4f30, |_, a| ret(a[0] + 0x10));
    // The statistical collection's size, a vertex list's count (its first word) and vertex (its
    // array at +4).
    e.register(0x0065_cc30, |e, a| {
        let begin = e.mem.u32(a[0] + 0xc);
        let end = e.mem.u32(a[0] + 0x10);
        ret(end.wrapping_sub(begin) / 0x38)
    });
    e.register(0x0065_c700, |e, a| ret(e.mem.u32(a[0])));
    e.register(0x0065_c720, |e, a| ret(e.mem.u32(a[0] + 4) + 12 * a[1]));
    // The geometry: the object's (its first word), the lock (the case's), the locked array's start
    // (the geometry's points at +4, 12 bytes apart), the object's vertex count (its word +4).
    e.register(0x0054_95f0, |e, a| ret(e.mem.u32(a[0])));
    e.register(0x00a6_7360, |e, _| ret(e.mem.u32(LOCKS)));
    e.register(0x00a6_7410, |e, a| {
        let points = e.mem.u32(a[0] + 4);
        e.mem.set_u32(a[1], points);
        e.mem.set_u32(a[1] + 4, 12);
        ret(0)
    });
    e.register(0x0045_6650, |e, a| ret(e.mem.u32(a[0] + 4) | 0xabcd_0000));
    // The cursor's constructor: its two words and byte cleared.
    e.register(0x0053_4550, |e, a| {
        e.mem.set_u32(a[0], 0);
        e.mem.set_u32(a[0] + 4, 0);
        e.mem.set_u8(a[0] + 8, 0);
        ret(a[0])
    });
    e.register(0x0043_8170, |_, a| ret(a[0] + 1));
}

/// Float words the coordinates try.
const FLOATS: [u32; 6] = [
    0x3f00_0000, // 0.5
    0x8000_0000, // -0.0
    0x7f7f_ffff, // the largest float
    0x0000_0001, // the smallest subnormal
    0x7fc0_0000, // a quiet NaN
    0x7f80_0001, // a signalling NaN
];

/// `count` points from `salt`.
fn points(e: &mut Engine, count: u32, salt: u32) -> u32 {
    let p = e.mem.alloc(12 * count.max(1));
    for i in 0..3 * count {
        e.mem.set_u32(p + 4 * i, FLOATS[((i + salt) % 6) as usize]);
    }
    p
}

trait Common {
    fn common(self) -> Self;
}

impl Common for Diff {
    fn common(self) -> Diff {
        self.family(&facegen::FACEGEN)
            .family(&leaf::LEAVES)
            .allow_nan_payloads()
            .max_cases(120)
    }
}

/// Flags for the deleting destructors: none, delete, another bit, both.
const FLAGS: [u32; 4] = [0, 1, 2, 3];

/// A morph of `kind` (0 the base, 1 differential, 2 statistical) with an array or none.
fn a_morph(e: &mut Engine, kind: u32, with_array: bool) -> u32 {
    let m = e.mem.alloc(0x10);
    let vtable = [MORPH_VTABLE, DIFFERENTIAL_VTABLE, STATISTICAL_VTABLE][kind as usize];
    e.mem.set_u32(m, vtable);
    if with_array {
        let array = e.mem.alloc(0x24);
        e.mem.set_u32(m + 4, array);
    }
    e.mem.set_u32(m + 8, 3);
    m
}

#[test]
fn facegen_morph_base() {
    Diff::new(entry!(
        0x0066_0690,
        morph::morph_construct(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        world(e);
        vec![e.mem.alloc(8)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0066_06e0, morph::morph_destruct(Ptr<_>)))
        .common()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            world(e);
            vec![a_morph(e, 1, true)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0066_06b0,
        morph::morph_scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .common()
    .inputs(&[Input::Of(&FLAGS)])
    .setup(|e, case: &Case| {
        world(e);
        vec![a_morph(e, 0, false), case.word(0)]
    })
    .run()
    .assert_same();
}

/// Counts for the constructors: none, one, three, one whose bytes pass 4 GiB (the allocation is
/// asked for `u32::MAX`), and the count whose allocation the case fails.
const COUNTS: [u32; 5] = [0, 1, 3, 0x4000_0001, 5];

#[test]
fn facegen_morph_differential() {
    Diff::new(entry!(
        0x0066_0700,
        morph::differential_construct(Ptr<_>, u32) -> Ptr<_>
    ))
    .common()
    .inputs(&[Input::Of(&COUNTS), Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        world(e);
        if case.word(1) != 0 {
            e.mem.set_u32(FAILING_SIZE, 5 * 12);
        }
        let m = e.mem.alloc(0x10);
        e.mem.write(m, &[0x5au8; 0x10]);
        vec![m, case.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0066_0820, morph::differential_destruct(Ptr<_>)))
        .common()
        .inputs(&[Input::Flag])
        .setup(|e, case: &Case| {
            world(e);
            vec![a_morph(e, 1, case.word(0) != 0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0066_07f0,
        morph::differential_scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .common()
    .inputs(&[Input::Of(&FLAGS), Input::Flag])
    .setup(|e, case: &Case| {
        world(e);
        vec![a_morph(e, 1, case.word(1) != 0), case.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0066_0940, morph::min_count(u16, u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(&[0, 1, 5, 0xffff, 0x1_0005, 0xffff_0000]),
            Input::Of(&[0, 1, 5, 0xffff, 0x1_0000, 0xffff_ffff]),
        ])
        .run()
        .assert_same();
}

#[test]
fn facegen_morph_statistical() {
    Diff::new(entry!(
        0x0066_0970,
        morph::statistical_construct(Ptr<_>, u32, u32) -> Ptr<_>
    ))
    .common()
    .inputs(&[
        Input::Of(&COUNTS),
        Input::Of(&[0, 0x0300_0040]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case: &Case| {
        world(e);
        if case.word(2) != 0 {
            e.mem.set_u32(FAILING_SIZE, 5 * 4);
        }
        let m = e.mem.alloc(0x10);
        e.mem.write(m, &[0x5au8; 0x10]);
        vec![m, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0066_0a50, morph::statistical_destruct(Ptr<_>)))
        .common()
        .inputs(&[Input::Flag])
        .setup(|e, case: &Case| {
            world(e);
            vec![a_morph(e, 2, case.word(0) != 0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0066_0a20,
        morph::statistical_scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .common()
    .inputs(&[Input::Of(&FLAGS), Input::Flag])
    .setup(|e, case: &Case| {
        world(e);
        vec![a_morph(e, 2, case.word(1) != 0), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_morph_data_base() {
    Diff::new(entry!(0x0066_1d10, morph::data_construct(Ptr<_>) -> Ptr<_>))
        .common()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            world(e);
            vec![e.mem.alloc(0x18)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0066_1d40, morph::data_destruct(Ptr<_>)))
        .common()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            world(e);
            vec![e.mem.alloc(0x18)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0066_1d60,
        morph::data_scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .common()
    .inputs(&[Input::Of(&FLAGS)])
    .setup(|e, case: &Case| {
        world(e);
        vec![e.mem.alloc(0x18), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_morph_rtti_and_names() {
    Diff::new(entry!(0x0066_1d30, morph::data_rtti(Ptr<_>) -> u32))
        .common()
        .inputs(&[Input::Of(&[0, 0x0300_0040])])
        .run()
        .assert_same();
    Diff::new(entry!(0x0066_1d90, morph::head_rtti(Ptr<_>) -> u32))
        .common()
        .inputs(&[Input::Of(&[0, 0x0300_0040])])
        .run()
        .assert_same();
    Diff::new(entry!(0x0066_2390, morph::hair_rtti(Ptr<_>) -> u32))
        .common()
        .inputs(&[Input::Of(&[0, 0x0300_0040])])
        .run()
        .assert_same();
    Diff::new(entry!(0x0066_26e0, morph::extra_data_rtti(Ptr<_>) -> u32))
        .common()
        .inputs(&[Input::Of(&[0, 0x0300_0040])])
        .run()
        .assert_same();
    Diff::new(entry!(0x0066_1da0, morph::custom_morph_name(u32) -> u32))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case: &Case| {
            world(e);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

/// Collection spans for the size and entry getters: (begin, end).
const SPANS: [(u32, u32); 5] = [
    (0x1000, 0x1000),
    (0x1000, 0x1000 + 0x34 * 3),
    (0x1000, 0x1000 + 0x34 * 3 + 0x20),
    (0x1000, 0x0fcb),
    (0x8000_0000, 0x7fff_fff0),
];

#[test]
fn facegen_morph_collections() {
    Diff::new(entry!(
        0x0066_2840,
        morph::differential_count(Ptr<_>) -> i32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case: &Case| {
        world(e);
        let (begin, end) = SPANS[case.word(0) as usize];
        let c = e.mem.alloc(0x14);
        e.mem.set_u32(c + 0xc, begin);
        e.mem.set_u32(c + 0x10, end);
        vec![c]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0066_2860,
        morph::differential_entry(Ptr<_>, u32) -> u32
    ))
    .common()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[0, 2, 3, 0xffff_ffff]),
    ])
    .setup(|e, case: &Case| {
        world(e);
        let (begin, end) = SPANS[case.word(0) as usize];
        let c = e.mem.alloc(0x14);
        e.mem.set_u32(c + 0xc, begin);
        e.mem.set_u32(c + 0x10, end);
        vec![c, case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0066_2890,
        morph::statistical_entry(Ptr<_>, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 2, 3, 0xffff_ffff])])
    .setup(|e, case: &Case| {
        world(e);
        let c = e.mem.alloc(0x14);
        e.mem.set_u32(c + 0xc, 0x2000);
        e.mem.set_u32(c + 0x10, 0x2000 + 0x38 * case.word(0) * 2);
        vec![c, case.word(1)]
    })
    .run()
    .assert_same();
}

/// The differential entries' names by pattern: an expression, a modifier, nothing, a phoneme, the
/// custom morph, the hair, the same expression again.
const DIFFERENTIAL_NAMES: [u32; 7] = [
    EXPRESSION,
    MODIFIER + 3,
    0x9999,
    PHONEME + 15,
    CUSTOM,
    HAIR_MORPH,
    EXPRESSION,
];
/// The statistical entries' names: the expression again (replacing the differential), the last
/// modifier, the custom morph, nothing, a phoneme met only here.
const STATISTICAL_NAMES: [u32; 5] = [EXPRESSION, MODIFIER + 16, CUSTOM, 0x7777, PHONEME + 2];

/// A FaceGen model with `differential` entries named from `first` on (vertex counts 0, 1 or 3)
/// and `statistical` entries (index counts 0, 2, 3, ...).
fn model(e: &mut Engine, differential: u32, statistical: u32, first: u32) -> u32 {
    let m = e.mem.alloc(0x100);
    let entries = e.mem.alloc(0x34 * differential.max(1));
    for i in 0..differential {
        let entry = entries + 0x34 * i;
        let name = DIFFERENTIAL_NAMES[((first + i) % 7) as usize];
        e.mem.set_u32(entry, name);
        let count = [0, 1, 3][((first + i) % 3) as usize];
        e.mem.set_u32(entry + 0x1c, count);
        let p = points(e, count, i);
        e.mem.set_u32(entry + 0x20, p);
    }
    e.mem.set_u32(m + 0xc0 + 0xc, entries);
    e.mem
        .set_u32(m + 0xc0 + 0x10, entries + 0x34 * differential);
    let entries = e.mem.alloc(0x38 * statistical.max(1));
    for i in 0..statistical {
        let entry = entries + 0x38 * i;
        e.mem.set_u32(entry, STATISTICAL_NAMES[(i % 5) as usize]);
        e.mem.set_u32(entry + 0x1c, 0x0300_0500 + i);
        let count = [0, 2, 3][(i % 3) as usize];
        let indices = e.mem.alloc(4 * count.max(1));
        for k in 0..count {
            e.mem.set_u32(indices + 4 * k, 7 * k + i);
        }
        e.mem.set_u32(entry + 0x20 + 0xc, indices);
        e.mem.set_u32(entry + 0x20 + 0x10, indices + 4 * count);
    }
    e.mem.set_u32(m + 0xd8 + 0xc, entries);
    e.mem.set_u32(m + 0xd8 + 0x10, entries + 0x38 * statistical);
    m
}

#[test]
fn facegen_morph_head() {
    Diff::new(entry!(
        0x0066_0ba0,
        morph::head_construct(Ptr<_>, u32) -> Ptr<_>
    ))
    .common()
    .inputs(&[
        Input::Of(&[7, 0, 1, 3]),
        Input::Of(&[5, 0, 1]),
        Input::Of(&[0, 2]),
        Input::Of(&[1, 0]),
    ])
    .setup(|e, case: &Case| {
        world(e);
        let head = e.mem.alloc(0x18);
        e.mem.write(head, &[0x5au8; 0x18]);
        let m = if case.word(3) != 0 {
            model(e, case.word(0), case.word(1), case.word(2))
        } else {
            0
        };
        vec![head, m]
    })
    .max_calls(400_000)
    .run()
    .assert_same();
    Diff::new(entry!(0x0066_1de0, morph::head_destruct(Ptr<_>)))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case: &Case| {
            world(e);
            let head = e.mem.alloc(0x18);
            head_tables(e, head, case.word(0));
            vec![head]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0066_1db0,
        morph::head_scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .common()
    .inputs(&[Input::Of(&FLAGS), Input::Of(&[0, 3])])
    .setup(|e, case: &Case| {
        world(e);
        let head = e.mem.alloc(0x18);
        head_tables(e, head, case.word(1));
        vec![head, case.word(0)]
    })
    .run()
    .assert_same();
}

/// The head's four tables by pattern: none, the expressions only (with a morph in two slots), all
/// four with morphs of each kind and empty slots, and all four empty.
fn head_tables(e: &mut Engine, head: u32, pattern: u32) {
    let sizes = [15u32, 17, 16, 1];
    for (k, size) in sizes.iter().enumerate() {
        let wanted = match pattern {
            0 => false,
            1 => k == 0,
            _ => true,
        };
        if !wanted {
            continue;
        }
        let table = e.mem.alloc(4 * size);
        if pattern != 2 || k == 0 {
            for slot in 0..*size {
                let kind = (slot + k as u32) % 4;
                let m = match kind {
                    0 => 0,
                    1 => a_morph(e, 1, slot % 2 == 0),
                    2 => a_morph(e, 2, true),
                    _ => {
                        let m = e.mem.alloc(0x10);
                        e.mem.set_u32(m, OTHER_VTABLE);
                        m
                    }
                };
                e.mem.set_u32(table + 4 * slot, m);
            }
        }
        e.mem.set_u32(head + 8 + 4 * k as u32, table);
    }
}

#[test]
fn facegen_morph_hair() {
    Diff::new(entry!(
        0x0066_21d0,
        morph::hair_construct(Ptr<_>, u32) -> Ptr<_>
    ))
    .common()
    .inputs(&[
        Input::Of(&[5, 0, 2]),
        Input::Of(&[1, 2, 3]),
        Input::Of(&[1, 0]),
    ])
    .setup(|e, case: &Case| {
        world(e);
        let hair = e.mem.alloc(0xc);
        e.mem.write(hair, &[0x5au8; 0xc]);
        let m = if case.word(2) != 0 {
            model(e, case.word(1), 0, case.word(0))
        } else {
            0
        };
        vec![hair, m]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0066_23d0, morph::hair_destruct(Ptr<_>)))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case: &Case| {
            world(e);
            vec![hair(e, case.word(0))]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0066_23a0,
        morph::hair_scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .common()
    .inputs(&[Input::Of(&FLAGS), Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        world(e);
        vec![hair(e, case.word(1)), case.word(0)]
    })
    .run()
    .assert_same();
    // The hair's apply: the class's own `ApplyMorph` only with weights it leaves at once (zero or
    // above one; the vertex loop is compared in `typed_facegen.rs`), the other one with any.
    Diff::new(entry!(
        0x0066_2460,
        morph::hair_apply(Ptr<_>, u32, u32, f32)
    ))
    .common()
    .inputs(&[
        Input::Of(&[2, 0, 1]),
        Input::Of(&[0x0300_0600, 0]),
        Input::Of(&[
            0x3f00_0000,
            0,
            0x8000_0000,
            0xbf80_0000,
            0x3fc0_0000,
            0x7fc0_0000,
            0x7f80_0001,
            0xff80_0000,
        ]),
    ])
    .setup(|e, case: &Case| {
        world(e);
        let mut weight = case.word(2);
        if case.word(0) == 1 && weight != 0 && weight != 0x8000_0000 {
            weight = 0x3fc0_0000;
        }
        vec![hair(e, case.word(0)), case.word(1), 0x0300_0700, weight]
    })
    .run()
    .assert_same();
}

/// A hair morph data with no morph, a differential one, or another kind's.
fn hair(e: &mut Engine, kind: u32) -> u32 {
    let h = e.mem.alloc(0xc);
    let m = match kind {
        0 => 0,
        1 => a_morph(e, 1, true),
        _ => {
            let m = e.mem.alloc(0x10);
            e.mem.set_u32(m, OTHER_VTABLE);
            m
        }
    };
    e.mem.set_u32(h + 8, m);
    h
}

#[test]
fn facegen_morph_extra_data() {
    Diff::new(entry!(
        0x0066_24c0,
        morph::extra_data_construct(Ptr<_>, u32, u32, u32) -> Ptr<_>
    ))
    .common()
    .inputs(&[
        Input::Of(&[3, 0, 1, 2]),
        Input::Of(&[1, 0]),
        Input::Of(&[1, 0]),
        Input::Of(&[2, 0, 5]),
    ])
    .setup(|e, case: &Case| {
        world(e);
        e.mem.set_u32(LOCKS, case.word(1));
        let object = match case.word(0) {
            0 => 0,
            1 => e.mem.alloc(8),
            n => {
                let geometry = e.mem.alloc(8);
                let p = points(e, n, 1);
                e.mem.set_u32(geometry + 4, p);
                let object = e.mem.alloc(8);
                e.mem.set_u32(object, geometry);
                e.mem.set_u32(object + 4, n);
                object
            }
        };
        let extra = if case.word(2) != 0 {
            points(e, 5, 3)
        } else {
            0
        };
        let data = e.mem.alloc(0x18);
        e.mem.write(data, &[0x5au8; 0x18]);
        vec![data, object, extra, case.word(3)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0066_2720, morph::extra_data_destruct(Ptr<_>)))
        .common()
        .inputs(&[Input::Flag])
        .setup(|e, case: &Case| {
            world(e);
            vec![extra_data(e, case.word(0) != 0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0066_26f0,
        morph::extra_data_scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .common()
    .inputs(&[Input::Of(&FLAGS), Input::Flag])
    .setup(|e, case: &Case| {
        world(e);
        vec![extra_data(e, case.word(1) != 0), case.word(0)]
    })
    .run()
    .assert_same();
}

/// A morph extra data with its point array or none.
fn extra_data(e: &mut Engine, with_points: bool) -> u32 {
    let d = e.mem.alloc(0x18);
    if with_points {
        let p = points(e, 3, 0);
        e.mem.set_u32(d + 0xc, p);
    }
    d
}

#[test]
fn facegen_morph_extra_data_name() {
    Diff::new(entry!(0x0066_2760, morph::make_extra_data_name()))
        .common()
        .inputs(&[Input::Flag])
        .setup(|e, case: &Case| {
            world(e);
            if case.word(0) != 0 {
                e.mem.set_u32(FAILING_SIZE, 4);
            }
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0066_27e0, morph::destroy_extra_data_name()))
        .common()
        .inputs(&[Input::Flag])
        .setup(|e, case: &Case| {
            world(e);
            e.mem.set_u32(EXTRA_DATA_NAME, case.word(0) * 0x0300_0040);
            vec![]
        })
        .run()
        .assert_same();
}
