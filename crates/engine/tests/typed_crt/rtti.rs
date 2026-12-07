//! `__RTDynamicCast`, the class-hierarchy searches and the `std::bad_cast` constructor
//! (`engine_typed::crt::rtti`), each against its translation.
//!
//! The RTTI records are the test's own ([`records`]): six type descriptors (`A`, `B`, `C`, `D`, a
//! second `A` with the same name at another address, and `E` in no hierarchy) and seven class
//! hierarchies of `D` (two of single, two of multiple and three of virtual inheritance), with bases
//! at several offsets (some through a virtual base table), attribute bits 0, 1, 2 and 0x40 (a base
//! with its own hierarchy). The casts' objects ([`objects`]) are a complete object of each
//! hierarchy with a vtable and a complete object locator at each of its first three words, one
//! found through a constructor displacement, and one whose vtable has no locator. `strcmp`,
//! `PMDtoOffset`, `FindCompleteObject` and the `std::exception` constructor (with its `strlen` and
//! `strcpy_s`) run as the family's. What stands in, besides the family's [`world`]: `malloc`,
//! logging its size and answering a block of this file's page or none, and `_CxxThrowException`,
//! logging its words.

use super::*;
use engine_typed::crt::rtti;

/// This file's pages: the records and the complete object, then the casts' objects.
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
/// The casts' complete objects (0x40 apart, one per hierarchy, a vtable pointer in each of their
/// first three words), their vtables (0x10 a slot: the locator, then the vtable, whose second word
/// 8 is also the virtual base table's), their locators (0x20 each), the complete object reached
/// through a constructor displacement, the object without RTTI, the block `malloc` answers and
/// whether it fails.
const CASTS: u32 = OWN + 0x1000;
const VTABLES: u32 = OWN + 0x1200;
const CAST_LOCATORS: u32 = OWN + 0x1400;
const DISPLACED: u32 = OWN + 0x1800;
const NO_RTTI: u32 = OWN + 0x1840;
const HEAP: u32 = OWN + 0x1a00;
const MALLOC_FAILS: u32 = OWN + 0x1b00;
/// The text a failed reference cast's exception is made from ("Bad dynamic_cast!").
const BAD_CAST_TEXT: u32 = 0x010f_1f08;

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

/// The hierarchies' attributes (`+4`): bit 0 multiple, bit 1 virtual inheritance.
const KINDS: &[u32] = &[0, 0, 1, 1, 3, 3, 3];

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
        e.mem.set_u32(at + 4, KINDS[h]);
        e.mem.set_u32(LOCATORS + 0x20 * h as u32 + 0x10, at);
    }
}

/// The `slot`th vtable: its locator at -4, and 8 in its second word (the virtual base table's
/// entry `PMDtoOffset` reads at +4).
fn vtable(slot: u32) -> u32 {
    VTABLES + 0x10 * slot + 4
}

/// The `slot`th vtable over a new locator of hierarchy `h`: the subobject's offset and the
/// constructor displacement offset.
fn locator(e: &mut Engine, slot: u32, h: u32, offset: u32, displacement: u32) -> u32 {
    let locator = CAST_LOCATORS + 0x20 * slot;
    e.mem.set_u32(locator + 4, offset);
    e.mem.set_u32(locator + 8, displacement);
    e.mem.set_u32(locator + 0x10, HIERARCHIES + 0x10 * h);
    let vtable = vtable(slot);
    e.mem.set_u32(vtable - 4, locator);
    e.mem.set_u32(vtable + 4, 8);
    vtable
}

/// The object at word `word` of hierarchy `h`'s complete object.
const fn cast_object(h: u32, word: u32) -> u32 {
    CASTS + 0x40 * h + 4 * word
}

/// The records and the casts' objects: each hierarchy's complete object with a vtable at each of
/// its first three words (the locators' offsets 0, 4 and 8); a complete object of the first virtual
/// hierarchy whose object at +0xc has offset 8 and a constructor displacement 4 (the word before it
/// 4); an object whose vtable's locator is null. The bad cast's text, `malloc` and
/// `_CxxThrowException`.
fn objects(e: &mut Engine) {
    records(e);
    e.map(CASTS, 0x1000);
    for h in 0..HIERARCHY_BASES.len() as u32 {
        for word in 0..3 {
            let vtable = locator(e, 3 * h + word, h, 4 * word, 0);
            e.mem.set_u32(cast_object(h, word), vtable);
        }
    }
    e.mem.set_u32(DISPLACED, vtable(3 * 4));
    e.mem.set_u32(DISPLACED + 8, 4);
    let displaced = locator(e, 21, 4, 8, 4);
    e.mem.set_u32(DISPLACED + 0xc, displaced);
    e.mem.set_u32(NO_RTTI, vtable(22));
    e.mem.set_u32(vtable(22) - 4, 0);
    e.mem.write(BAD_CAST_TEXT, b"Bad dynamic_cast!\0");
    e.register(0x00ec_d1c7, |e, a| {
        log(e, 0xd1c7, a[0]);
        ret(if e.mem.u32(MALLOC_FAILS) != 0 {
            0
        } else {
            HEAP
        })
    });
    e.register(0x00ec_7894, |e, a| {
        log(e, 0x7894, a[0]);
        log(e, 0x7894, a[1]);
        ret(0)
    });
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

/// Two texts and none, at two objects, with `malloc` answering a block or none.
#[test]
fn bad_cast_from_text() {
    Diff::new(entry!(0x00ec_79c4, rtti::bad_cast_from_text(u32, u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(&[OUT, OUT + 0x10]),
            Input::Of(&[PAGE, PAGE + 0x10, 0]),
            Input::Flag,
        ])
        .setup(|e, case| {
            world(e);
            objects(e);
            e.mem.set_u32(MALLOC_FAILS, case.word(2));
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

/// The casts' objects: null, each hierarchy's at its three words, the displaced one and the one
/// without RTTI.
const OBJECTS: &[u32] = &[
    0,
    cast_object(0, 0),
    cast_object(0, 1),
    cast_object(0, 2),
    cast_object(1, 0),
    cast_object(1, 1),
    cast_object(1, 2),
    cast_object(2, 0),
    cast_object(2, 1),
    cast_object(2, 2),
    cast_object(3, 0),
    cast_object(3, 1),
    cast_object(3, 2),
    cast_object(4, 0),
    cast_object(4, 1),
    cast_object(4, 2),
    cast_object(5, 0),
    cast_object(5, 1),
    cast_object(5, 2),
    cast_object(6, 0),
    cast_object(6, 1),
    cast_object(6, 2),
    DISPLACED + 0xc,
    NO_RTTI,
];

/// A cast's setup: the world, the records and objects; its words (object, the vftable's
/// displacement, source type, target type, reference).
fn cast(e: &mut Engine, object: u32, delta: u32, types: (u32, u32), reference: u32) -> Vec<u32> {
    world(e);
    objects(e);
    vec![object, delta, ty(types.0), ty(types.1), reference]
}

/// Pointer casts: every object, displacement 0 or 4 (which moves the source's offset), source and
/// target: up, down, across and failing. The object without RTTI reads through its null locator
/// and stops both runs, where the exe would throw `std::__non_rtti_object`.
#[test]
fn rt_dynamic_cast() {
    Diff::new(entry!(
        0x00ec_43fb,
        rtti::rt_dynamic_cast(u32, u32, u32, u32, u32) -> u32
    ))
    .common()
    .max_cases(1728)
    .inputs(&[
        Input::Of(OBJECTS),
        Input::Of(&[0, 4]),
        Input::Of(TYPE),
        Input::Of(TYPE),
    ])
    .expect_stops(|case| case.word(0) == NO_RTTI)
    .setup(|e, case| {
        cast(
            e,
            case.word(0),
            case.word(1),
            (case.word(2), case.word(3)),
            0,
        )
    })
    .run()
    .assert_same();
}

/// A reference cast: the object, source and target types, and whether it fails (a `std::bad_cast`
/// is then thrown, and the run stops when `_CxxThrowException` returns).
struct ReferenceCast(u32, u32, u32, bool);

const E: u32 = 5;

/// Reference casts through each kind of hierarchy and the displaced object, found and not, and the
/// object without RTTI.
const REFERENCE_CASTS: &[ReferenceCast] = &[
    ReferenceCast(cast_object(0, 0), A, C, false),
    ReferenceCast(cast_object(0, 0), A, E, true),
    ReferenceCast(cast_object(2, 0), D, A, false),
    ReferenceCast(cast_object(2, 0), D, E, true),
    ReferenceCast(cast_object(4, 0), D, B, false),
    ReferenceCast(cast_object(4, 0), D, E, true),
    ReferenceCast(DISPLACED + 0xc, A, B, false),
    ReferenceCast(DISPLACED + 0xc, A, E, true),
    ReferenceCast(NO_RTTI, A, A, true),
];

static REFERENCE_CASES: [u32; 9] = indexes();

/// Each reference cast, with `malloc` answering the exception's text a block or none.
#[test]
fn rt_dynamic_cast_reference() {
    Diff::new(entry!(
        0x00ec_43fb,
        rtti::rt_dynamic_cast(u32, u32, u32, u32, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&REFERENCE_CASES), Input::Flag])
    .expect_stops(|case| REFERENCE_CASTS[case.word(0) as usize].3)
    .setup(|e, case| {
        let c = &REFERENCE_CASTS[case.word(0) as usize];
        let words = cast(e, c.0, 0, (c.1, c.2), 1);
        e.mem.set_u32(MALLOC_FAILS, case.word(1));
        words
    })
    .run()
    .assert_same();
}
