//! The class-hierarchy searches and the `std::bad_cast` constructor (`engine_typed::crt::rtti`),
//! each against its translation.
//!
//! The RTTI records are the test's own ([`records`]): six type descriptors (`A`, `B`, `C`, `D`, a
//! second `A` with the same name at another address, and `E` in no hierarchy) and seven class
//! hierarchies of `D`, with bases at several offsets (some through a virtual base table), attribute
//! bits 0, 1, 2 and 0x40 (a base with its own hierarchy). `strcmp` and `PMDtoOffset` run as the
//! family's. What stands in, besides the family's [`world`]: the `std::exception` constructor,
//! logging its `this` and the text behind its word.

use super::*;
use engine_typed::crt::rtti;

/// This file's page: the records and the complete object.
const OWN: u32 = 0x050e_0000;
/// The type descriptors (0x40 bytes apart, the name at +8).
const TYPES: u32 = OWN;
/// The base class descriptors (0x20 bytes each), the class hierarchy descriptors (0x10 each), their
/// base arrays (0x40 each) and the complete object locators (0x20 each).
const BASES: u32 = OWN + 0x200;
const HIERARCHIES: u32 = OWN + 0x800;
const ARRAYS: u32 = OWN + 0x900;
const LOCATORS: u32 = OWN + 0xc00;
/// The complete object (its virtual base table pointer at +0) and the table.
const OBJECT: u32 = OWN + 0xe00;
const VBTABLE: u32 = OWN + 0xf00;

/// A type's descriptor.
fn ty(i: u32) -> u32 {
    TYPES + 0x40 * i
}

/// A base: its type, the bases it contains, its `PMD` (member offset, virtual base pointer offset,
/// offset in the virtual base table), its attributes, and its own hierarchy (an index into the
/// bases' own hierarchies, or none).
#[derive(Clone, Copy)]
struct Base(u32, u32, u32, i32, u32, u32, Option<usize>);

const A: u32 = 0;
const B: u32 = 1;
const C: u32 = 2;
const D: u32 = 3;
const A2: u32 = 4;

/// The hierarchies of `D`: single inheritance, single with a base past a bit-2 one, multiple with
/// `A` twice, multiple with a base that has its own hierarchy, virtual, virtual with its own, and
/// `A` twice (at 0 and 4) over one virtual `C` (at 8), which leaves a virtual-inheritance search
/// from that `C` to `A` ambiguous.
const HIERARCHY_BASES: &[&[Base]] = &[
    &[
        Base(D, 2, 0, -1, 0, 0, None),
        Base(C, 1, 0, -1, 0, 0, None),
        Base(A, 0, 0, -1, 0, 0, None),
    ],
    &[
        Base(D, 2, 0, -1, 0, 0, None),
        Base(B, 1, 0, -1, 0, 4, None),
        Base(A, 0, 0, -1, 0, 0, None),
    ],
    &[
        Base(D, 4, 0, -1, 0, 0, None),
        Base(B, 1, 0, -1, 0, 0, None),
        Base(A, 0, 0, -1, 0, 0, None),
        Base(C, 1, 8, -1, 0, 0, None),
        Base(A2, 0, 8, -1, 0, 1, None),
    ],
    &[
        Base(D, 3, 0, -1, 0, 0, None),
        Base(B, 1, 0, -1, 0, 0x40, Some(0)),
        Base(A, 0, 0, -1, 0, 0, None),
        Base(C, 0, 4, -1, 0, 2, None),
    ],
    &[
        Base(D, 3, 0, -1, 0, 0, None),
        Base(B, 1, 0, 0, 4, 0, None),
        Base(A, 0, 0, 0, 4, 1, None),
        Base(C, 0, 4, -1, 0, 2, None),
        Base(A, 0, 0xc, -1, 0, 0, None),
    ],
    &[
        Base(D, 3, 0, -1, 0, 0, None),
        Base(B, 2, 0, -1, 0, 0x40, Some(1)),
        Base(A, 0, 0, 0, 4, 0, None),
        Base(C, 0, 4, -1, 0, 0, None),
        Base(A2, 0, 8, -1, 0, 5, None),
    ],
    &[
        Base(D, 4, 0, -1, 0, 0, None),
        Base(A, 1, 0, -1, 0, 0, None),
        Base(C, 0, 0, 0, 4, 0, None),
        Base(A, 1, 4, -1, 0, 0, None),
        Base(C, 0, 0, 0, 4, 0, None),
    ],
];

/// The bases' own hierarchies: `B` over `A` (bit 0 set), and `B` over `A` (bit 2) and `C` (bit 0).
const OWN_BASES: &[&[Base]] = &[
    &[Base(B, 1, 0, -1, 0, 0, None), Base(A, 0, 0, -1, 0, 1, None)],
    &[
        Base(B, 2, 0, -1, 0, 0, None),
        Base(A, 0, 0, -1, 0, 4, None),
        Base(C, 0, 4, -1, 0, 1, None),
    ],
];

/// A hierarchy descriptor at `at` over `bases`, its base descriptors from the `next`th on; answers
/// the next free base descriptor.
fn hierarchy(
    e: &mut Engine,
    at: u32,
    array: u32,
    bases: &[Base],
    mut next: u32,
    owns: &[u32],
) -> u32 {
    e.mem.set_u32(at + 8, bases.len() as u32);
    e.mem.set_u32(at + 0xc, array);
    for (i, b) in bases.iter().enumerate() {
        let base = BASES + 0x20 * next;
        next += 1;
        e.mem.set_u32(array + 4 * i as u32, base);
        e.mem.set_u32(base, ty(b.0));
        e.mem.set_u32(base + 4, b.1);
        e.mem.set_u32(base + 8, b.2);
        e.mem.set_u32(base + 0xc, b.3 as u32);
        e.mem.set_u32(base + 0x10, b.4);
        e.mem.set_u32(base + 0x14, b.5);
        e.mem.set_u32(base + 0x18, b.6.map_or(0, |o| owns[o]));
    }
    next
}

/// The records, the complete object and its virtual base table (the base at +8).
fn records(e: &mut Engine) {
    e.map(OWN, 0x1000);
    for (i, name) in [
        ".?AVA@@", ".?AVB@@", ".?AVC@@", ".?AVD@@", ".?AVA@@", ".?AVE@@",
    ]
    .into_iter()
    .enumerate()
    {
        e.mem.write(ty(i as u32) + 8, name.as_bytes());
    }
    e.mem.set_u32(OBJECT, VBTABLE);
    e.mem.set_u32(VBTABLE + 4, 8);
    let mut next = 0;
    let mut owns = Vec::new();
    for (h, bases) in OWN_BASES.iter().enumerate() {
        let at = HIERARCHIES + 0x10 * (8 + h as u32);
        next = hierarchy(e, at, ARRAYS + 0x40 * (8 + h as u32), bases, next, &[]);
        owns.push(at);
    }
    for (h, bases) in HIERARCHY_BASES.iter().enumerate() {
        let at = HIERARCHIES + 0x10 * h as u32;
        next = hierarchy(e, at, ARRAYS + 0x40 * h as u32, bases, next, &owns);
        e.mem.set_u32(LOCATORS + 0x20 * h as u32 + 0x10, at);
    }
}

/// The world and the records; the case's words as a locator, types and an offset.
fn search(e: &mut Engine, case: &Case, with_object: bool) -> Vec<u32> {
    world(e);
    records(e);
    let locator = LOCATORS + 0x20 * case.word(0);
    if with_object {
        vec![
            locator,
            OBJECT,
            ty(case.word(1)),
            case.word(2),
            ty(case.word(3)),
        ]
    } else {
        vec![locator, ty(case.word(1)), ty(case.word(2))]
    }
}

const HIERARCHY: &[u32] = &[0, 1, 2, 3, 4, 5, 6];
const TYPE: &[u32] = &[0, 1, 2, 3, 4, 5];
const OFFSET: &[u32] = &[0, 4, 8, 0xc];

/// Every hierarchy, source and target.
#[test]
fn find_si_target_type_instance() {
    Diff::new(entry!(
        0x00ec_4102,
        rtti::find_si_target_type_instance(u32, u32, u32) -> u32
    ))
    .common()
    .max_cases(252)
    .inputs(&[Input::Of(HIERARCHY), Input::Of(TYPE), Input::Of(TYPE)])
    .setup(|e, case| search(e, case, false))
    .run()
    .assert_same();
}

/// Every hierarchy, source, source offset and target.
#[test]
fn find_mi_target_type_instance() {
    Diff::new(entry!(
        0x00ec_419d,
        rtti::find_mi_target_type_instance(u32, u32, u32, u32, u32) -> u32
    ))
    .common()
    .max_cases(1008)
    .inputs(&[
        Input::Of(HIERARCHY),
        Input::Of(TYPE),
        Input::Of(OFFSET),
        Input::Of(TYPE),
    ])
    .setup(|e, case| search(e, case, true))
    .run()
    .assert_same();
}

/// Every hierarchy, source, source offset and target.
#[test]
fn find_vi_target_type_instance() {
    Diff::new(entry!(
        0x00ec_42a5,
        rtti::find_vi_target_type_instance(u32, u32, u32, u32, u32) -> u32
    ))
    .common()
    .max_cases(1008)
    .inputs(&[
        Input::Of(HIERARCHY),
        Input::Of(TYPE),
        Input::Of(OFFSET),
        Input::Of(TYPE),
    ])
    .setup(|e, case| search(e, case, true))
    .run()
    .assert_same();
}

/// A text and none, at two objects.
#[test]
fn bad_cast_from_text() {
    Diff::new(entry!(0x00ec_79c4, rtti::bad_cast_from_text(u32, u32) -> u32))
        .common()
        .inputs(&[Input::Of(&[OUT, OUT + 0x10]), Input::Of(&[PAGE, 0])])
        .setup(|e, case| {
            world(e);
            e.register(0x00ec_78f1, |e, a| {
                log(e, 0x78f1, a[0]);
                let text = e.mem.u32(a[1]);
                log(e, 0x78f1, text);
                ret(a[0])
            });
            case.words()
        })
        .run()
        .assert_same();
}
