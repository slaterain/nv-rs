//! The allocators (`engine_typed::crt::ni_alloc`), each against its translation.
//!
//! The world of a case: a page filled with `0x6b` that holds the size and alignment words, the
//! blocks the stand-ins answer and an allocator with its vtable, and a page for the small-object
//! allocator. What stands in, each logging its words and answering a control word the case sets:
//! the memory manager's members, the large-block heap, the `NiFixedAllocator`'s members, the
//! critical-section imports and the allocator's two slots. The memory manager's allocate and
//! reallocate grow the size word by one when control word [`GROWS`] is set, so a size the exe
//! reads again after them shows. `memset` and `memcpy` run as the family's.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::crt::{ni_alloc, CRT};

const LOG: u32 = 0x0620_0000;
const CONTROL: u32 = 0x0621_0000;
const AREA: u32 = 0x0622_0000;
const AREA_SIZE: u32 = 0x2000;
const SIZES: u32 = AREA + 0x900;
const THIS: u32 = AREA + 0xa00;
const VTABLE: u32 = AREA + 0xa40;
/// The blocks the stand-ins answer: one aligned to 16, one three bytes past, the old block.
const BLOCK: u32 = AREA + 0x1000;
const OLD: u32 = AREA + 0x1800;
/// The small-object allocator's page.
const SMALL: u32 = 0x0630_0000;
const SMALL_SIZE: u32 = 0x10100;
const GLOBALS: u32 = 0x011f_6000;
const SMALL_ALLOCATOR: u32 = 0x011f_622c;
const SLOT_ALLOCATE: u32 = 0x00ff_e104;
const SLOT_FREE: u32 = 0x00ff_e108;
const SLOT_INITIALIZE: u32 = 0x00ff_e11c;

/// Control words: what each stand-in answers.
const MEMORY_ALLOCATE: u32 = 0;
const TRACKED_ALLOCATE: u32 = 1;
const MEMORY_REALLOCATE: u32 = 2;
const TRACKED_REALLOCATE: u32 = 3;
const MEMORY_FREE: u32 = 4;
const GROWS: u32 = 5;
const LARGE: u32 = 6;
const FIXED: u32 = 7;
const CHUNK: u32 = 8;
const SLOT: u32 = 9;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn log(e: &mut Engine, tag: u32, words: &[u32]) {
    for w in std::iter::once(&tag).chain(words) {
        let n = e.mem.u32(LOG);
        e.mem.set_u32(LOG + 4 + 4 * n, *w);
        e.mem.set_u32(LOG, n + 1);
    }
}

fn control(e: &Engine, word: u32) -> u32 {
    e.mem.u32(CONTROL + 4 * word)
}

/// A stand-in at `at` logging its words and answering control word `answer`; `grows` adds one to
/// the size word first when [`GROWS`] is set.
fn stand_in(e: &mut Engine, at: u32, answer: u32, grows: bool) {
    e.register_double(at, move |e, a| {
        log(e, at, a);
        if grows && control(e, GROWS) != 0 {
            let size = e.mem.u32(SIZES);
            e.mem.set_u32(SIZES, size + 1);
        }
        ret(control(e, answer))
    });
}

/// The pages, the allocator and every stand-in, with the control words.
fn world(e: &mut Engine, words: &[(u32, u32)]) {
    e.map(LOG, 0x10000);
    e.map(CONTROL, 0x1000);
    e.map(AREA, AREA_SIZE);
    e.map(SMALL, SMALL_SIZE);
    e.map(GLOBALS, 0x1000);
    e.mem.write(AREA, &[0x6b; AREA_SIZE as usize]);
    for (i, b) in (0..0x40u8).enumerate() {
        e.mem.set_u8(OLD + 4 + i as u32, b + 1);
    }
    for (word, value) in words {
        e.mem.set_u32(CONTROL + 4 * word, *value);
    }
    e.mem.set_u32(THIS, VTABLE);
    e.mem.set_u32(VTABLE + 4, SLOT_ALLOCATE);
    e.mem.set_u32(VTABLE + 8, SLOT_FREE);
    e.mem.set_u32(VTABLE + 0x1c, SLOT_INITIALIZE);
    stand_in(e, 0x00aa_3e40, MEMORY_ALLOCATE, true);
    stand_in(e, 0x00aa_4030, TRACKED_ALLOCATE, true);
    stand_in(e, 0x00aa_4150, MEMORY_REALLOCATE, true);
    stand_in(e, 0x00aa_4200, TRACKED_REALLOCATE, true);
    stand_in(e, 0x00aa_4060, MEMORY_FREE, false);
    stand_in(e, 0x00aa_1130, LARGE, false);
    stand_in(e, 0x00aa_1250, LARGE, false);
    stand_in(e, 0x00aa_35a0, FIXED, false);
    stand_in(e, 0x00aa_34b0, CHUNK, false);
    stand_in(e, SLOT_ALLOCATE, SLOT, false);
    for at in [
        0x00aa_1190,
        0x00aa_1170,
        0x00aa_36f0,
        0x00fd_f054,
        0x00fd_f058,
        0x00fd_f05c,
        0x00fd_f100,
        SLOT_FREE,
        SLOT_INITIALIZE,
    ] {
        stand_in(e, at, MEMORY_FREE, false);
    }
}

/// The size and alignment words.
fn sizes(e: &mut Engine, size: u32, alignment: u32) {
    e.mem.set_u32(SIZES, size);
    e.mem.set_u32(SIZES + 4, alignment);
}

/// The settings every test here shares, and the two shapes several functions share.
trait Allocators {
    fn allocators(self) -> Diff;
    fn frees(self, kinds: &'static [u32]) -> Diff;
    fn reallocations(self, kinds: &'static [u32], clears_null: bool) -> Diff;
}

impl Allocators for Diff {
    fn allocators(self) -> Diff {
        self.family(&CRT).max_calls(4_000)
    }

    /// The aligned kind and another, a block or null, the adjustment byte.
    fn frees(self, kinds: &'static [u32]) -> Diff {
        self.allocators()
            .inputs(&[
                Input::Of(kinds),
                Input::Of(&[BLOCK + 0x10, 0]),
                Input::Of(&[5, 0x10]),
            ])
            .setup(|e, case| {
                world(e, &[(MEMORY_FREE, 0x5a5a)]);
                e.mem.set_u8(BLOCK + 0xf, case.word(2) as u8);
                vec![THIS, case.word(1), case.word(0), 0x99]
            })
    }

    /// The aligned kind and another, a block or null, sizes, alignments, the raw answer aligned
    /// or not, the size reloaded or not. `clears_null`: the aligned kind clears `*size` bytes at a
    /// null block, which faults as in the exe.
    fn reallocations(self, kinds: &'static [u32], clears_null: bool) -> Diff {
        let aligned = kinds[0];
        self.allocators()
            .expect_stops(move |case| clears_null && case.word(0) == aligned && case.word(1) == 0)
            .inputs(&[
                Input::Of(kinds),
                Input::Of(&[BLOCK + 0x10, 0]),
                Input::Of(&[0x20, 0x31]),
                Input::Of(&[0x7710, 8]),
                Input::Of(&[BLOCK + 0x200, BLOCK + 0x203]),
                Input::Flag,
            ])
            .setup(|e, case| {
                world(
                    e,
                    &[
                        (MEMORY_REALLOCATE, case.word(4)),
                        (TRACKED_REALLOCATE, case.word(4) + 0x100),
                        (GROWS, case.word(5)),
                    ],
                );
                e.mem.set_u8(BLOCK + 0xf, 6);
                sizes(e, case.word(2), case.word(3));
                vec![
                    THIS,
                    case.word(1),
                    SIZES,
                    SIZES + 4,
                    case.word(0),
                    0x55,
                    0x66,
                    0x11,
                    0x22,
                    0x33,
                ]
            })
    }
}

/// Kind 7 and another; sizes; alignments 16, 4 and 1 (byte 0x10 over a high byte); the raw block
/// aligned or not; the size reloaded or not.
#[test]
fn bs_ni_allocator_allocate() {
    Diff::new(entry!(
        0x00aa_2240,
        ni_alloc::bs_ni_allocator_allocate(Ptr, Ptr, Ptr, u32, u32, u32, u32, u32) -> Ptr
    ))
    .allocators()
    .inputs(&[
        Input::Of(&[7, 3]),
        Input::Of(&[0x20, 0x31]),
        Input::Of(&[0x7710, 4, 1]),
        Input::Of(&[BLOCK, BLOCK + 3]),
        Input::Flag,
    ])
    .setup(|e, case| {
        world(
            e,
            &[
                (MEMORY_ALLOCATE, case.word(3)),
                (TRACKED_ALLOCATE, case.word(3) + 0x100),
                (GROWS, case.word(4)),
            ],
        );
        sizes(e, case.word(1), case.word(2));
        vec![THIS, SIZES, SIZES + 4, case.word(0), 0x11, 0x22, 0x33, 0x44]
    })
    .run()
    .assert_same();
}

/// As [`bs_ni_allocator_allocate`], aligned kind 0xd.
#[test]
fn bs_ni_allocator_allocate_external() {
    Diff::new(entry!(
        0x00aa_2370,
        ni_alloc::bs_ni_allocator_allocate_external(Ptr, Ptr, Ptr, u32, u32, u32, u32, u32) -> u32
    ))
    .allocators()
    .inputs(&[
        Input::Of(&[0xd, 7]),
        Input::Of(&[0x20, 0x31]),
        Input::Of(&[0x7710, 4]),
        Input::Of(&[BLOCK, BLOCK + 3]),
        Input::Flag,
    ])
    .setup(|e, case| {
        world(
            e,
            &[
                (MEMORY_ALLOCATE, case.word(3)),
                (TRACKED_ALLOCATE, case.word(3) + 0x100),
                (GROWS, case.word(4)),
            ],
        );
        sizes(e, case.word(1), case.word(2));
        vec![THIS, SIZES, SIZES + 4, case.word(0), 0x11, 0x22, 0x33, 0x44]
    })
    .run()
    .assert_same();
}

#[test]
fn bs_ni_allocator_deallocate() {
    Diff::new(entry!(
        0x00aa_22b0,
        ni_alloc::bs_ni_allocator_deallocate(Ptr, Ptr, u32, u32)
    ))
    .frees(&[10, 0x10])
    .run()
    .assert_same();
}

#[test]
fn bs_ni_allocator_deallocate_external() {
    Diff::new(entry!(
        0x00aa_23e0,
        ni_alloc::bs_ni_allocator_deallocate_external(Ptr, u32, u32, u32) -> u32
    ))
    .frees(&[0x10, 10])
    .run()
    .assert_same();
}

#[test]
fn ni_standard_allocator_deallocate_external() {
    Diff::new(entry!(
        0x00aa_3370,
        ni_alloc::ni_standard_allocator_deallocate_external(Ptr, Ptr, u32, u32)
    ))
    .frees(&[0x10, 10])
    .run()
    .assert_same();
}

#[test]
fn bs_ni_allocator_reallocate() {
    Diff::new(entry!(
            0x00aa_22f0,
            ni_alloc::bs_ni_allocator_reallocate(Ptr, u32, Ptr, Ptr, u32, u32, u32, u32, u32, u32) -> u32
        ))
        .reallocations(&[8, 0xe], false)
        .run()
        .assert_same();
}

#[test]
fn bs_ni_allocator_reallocate_external() {
    Diff::new(entry!(
            0x00aa_2420,
            ni_alloc::bs_ni_allocator_reallocate_external(Ptr, u32, Ptr, Ptr, u32, u32, u32, u32, u32, u32) -> u32
        ))
        .reallocations(&[0xe, 8], false)
        .run()
        .assert_same();
}

#[test]
fn ni_standard_allocator_reallocate_external() {
    Diff::new(entry!(
            0x00aa_33a0,
            ni_alloc::ni_standard_allocator_reallocate_external(Ptr, Ptr, Ptr, Ptr, u32, u8, u32, u32, u32, u32) -> Ptr
        ))
        .reallocations(&[0xe, 8], true)
        .run()
        .assert_same();
}

/// Event 0xd and another, sizes, alignments, the raw block aligned or not, the size reloaded.
#[test]
fn ni_standard_allocator_allocate_external() {
    Diff::new(entry!(
        0x00aa_3300,
        ni_alloc::ni_standard_allocator_allocate_external(Ptr, Ptr, Ptr, u32, u8, u32, u32, u32) -> Ptr
    ))
.allocators()
    .inputs(&[
        Input::Of(&[0xd, 7]),
        Input::Of(&[0x20, 0x31]),
        Input::Of(&[0x7710, 4]),
        Input::Of(&[BLOCK, BLOCK + 3]),
        Input::Flag,
    ])
    .setup(|e, case| {
        world(
            e,
            &[(MEMORY_ALLOCATE, case.word(3)), (GROWS, case.word(4))],
        );
        sizes(e, case.word(1), case.word(2));
        vec![THIS, SIZES, SIZES + 4, case.word(0), 0, 0x11, 0x22, 0x33]
    })
    .run()
    .assert_same();
}

#[test]
fn get_size_from_address() {
    Diff::new(entry!(0x00aa_3090, ni_alloc::get_size_from_address(Ptr) -> u32))
        .allocators()
        .inputs(&[Input::Of(&[0x1234_5678, 0x100, 0xffff_ffff])])
        .setup(|e, case| {
            world(e, &[]);
            e.mem.set_u32(BLOCK + 1, case.word(0));
            vec![BLOCK + 1]
        })
        .run()
        .assert_same();
}

/// Event types 1, 7 and 8; sizes on both sides of 0x100 with the header (0xfc, 0xfd); alignment 4
/// or 8; the size given back or not (a flag over a high byte); the block or null.
#[test]
fn ni_standard_allocator_allocate() {
    Diff::new(entry!(
        0x00aa_30c0,
        ni_alloc::ni_standard_allocator_allocate(Ptr, Ptr, Ptr, u32, u8, u32, u32, u32) -> Ptr
    ))
    .allocators()
    .inputs(&[
        Input::Of(&[1, 7, 8]),
        Input::Of(&[0xfc, 0xfd, 0x100, 0x101]),
        Input::Of(&[4, 8]),
        Input::Of(&[0, 0x100, 1]),
        Input::Of(&[BLOCK + 0x20, 0]),
    ])
    .setup(|e, case| {
        world(
            e,
            &[
                (LARGE, case.word(4)),
                (FIXED, case.word(4) + 0x100 * u32::from(case.word(4) != 0)),
            ],
        );
        e.mem.set_u32(SMALL_ALLOCATOR, SMALL);
        sizes(e, case.word(1), case.word(2));
        vec![
            THIS,
            SIZES,
            SIZES + 4,
            case.word(0),
            case.word(3),
            0x11,
            0x22,
            0x33,
        ]
    })
    .run()
    .assert_same();
}

/// Null or a block; events 1, 10 and 8; a known size on both sides of 0x100 or -1 with a header
/// on both sides.
#[test]
fn ni_standard_allocator_deallocate() {
    Diff::new(entry!(
        0x00aa_3150,
        ni_alloc::ni_standard_allocator_deallocate(Ptr, Ptr, u32, u32)
    ))
    .allocators()
    .inputs(&[
        Input::Of(&[OLD + 4, 0]),
        Input::Of(&[1, 10, 8]),
        Input::Of(&[0x40, 0x100, 0x101, 0xffff_ffff]),
        Input::Of(&[0x30, 0x100, 0x101]),
    ])
    .setup(|e, case| {
        world(e, &[(CHUNK, 0x4321)]);
        e.mem.set_u32(SMALL_ALLOCATOR, SMALL);
        e.mem.set_u32(OLD, case.word(3));
        vec![THIS, case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

/// Events 1, 7, 8 and 10; the size flag 0, 1 or only a high byte; a previous size known (small,
/// large) or -1 with a header (small, large); the new size fitting or not, small or large;
/// alignment 4 or 8; the answers a block or null.
#[test]
fn ni_standard_allocator_reallocate() {
    Diff::new(entry!(
        0x00aa_31b0,
        ni_alloc::ni_standard_allocator_reallocate(Ptr, Ptr, Ptr, Ptr, u32, u32, u32, u32, u32, u32) -> Ptr
    ))
.allocators()
    .inputs(&[
        Input::Of(&[1, 7, 8, 10]),
        Input::Of(&[0, 1, 0x1200]),
        Input::Of(&[0xffff_ffff, 0x40, 0x200]),
        Input::Of(&[0x30, 0x400]),
        Input::Of(&[0x20, 0x3c, 0x180]),
        Input::Of(&[4, 8]),
        Input::Of(&[BLOCK + 0x40, 0]),
    ])
    .setup(|e, case| {
        world(e, &[(LARGE, case.word(6)), (SLOT, BLOCK + 0x80)]);
        e.mem.set_u32(OLD, case.word(3));
        sizes(e, case.word(4), case.word(5));
        vec![
            THIS,
            OLD + 4,
            SIZES,
            SIZES + 4,
            case.word(0),
            case.word(1),
            case.word(2),
            0x11,
            0x22,
            0x33,
        ]
    })
    .max_cases(1_000)
    .run()
    .assert_same();
}

/// The allocation gives the small-object allocator's page or fails.
#[test]
fn ni_standard_allocator_initialize() {
    Diff::new(entry!(
        0x00aa_3430,
        ni_alloc::ni_standard_allocator_initialize(Ptr)
    ))
    .allocators()
    .inputs(&[Input::Of(&[SMALL, 0])])
    .setup(|e, case| {
        world(e, &[(MEMORY_ALLOCATE, case.word(0))]);
        e.mem.set_u32(SMALL_ALLOCATOR, 0x7777);
        e.mem.write(SMALL, &[0x6b; 0x400]);
        vec![THIS]
    })
    .run()
    .assert_same();
}

/// The small-object allocator there or not; its first and last allocators with chunks.
#[test]
fn ni_standard_allocator_shutdown() {
    Diff::new(entry!(
        0x00aa_3460,
        ni_alloc::ni_standard_allocator_shutdown(Ptr)
    ))
    .allocators()
    .inputs(&[Input::Of(&[SMALL, 0])])
    .setup(|e, case| {
        world(e, &[]);
        e.mem.set_u32(SMALL_ALLOCATOR, case.word(0));
        chunks(e, SMALL, 2);
        chunks(e, SMALL + 0xff00, 1);
        vec![THIS]
    })
    .run()
    .assert_same();
}

/// `count` chunks with distinct data words in the `NiFixedAllocator` at `fixed`.
fn chunks(e: &mut Engine, fixed: u32, count: u32) {
    let array = AREA + 0x100 + 0x20 * (fixed & 1 | fixed >> 15 & 1);
    for i in 0..count {
        e.mem.set_u32(array + 8 * i, 0xd0 + i + fixed);
    }
    e.mem.set_u32(fixed + 8, array);
    e.mem.set_u32(fixed + 0xc, count);
}

#[test]
fn destroy_fixed_allocator() {
    Diff::new(entry!(0x00aa_3560, ni_alloc::destroy_fixed_allocator(Ptr)))
        .allocators()
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, case| {
            world(e, &[]);
            e.mem.write(SMALL, &[0x6b; 0x100]);
            chunks(e, SMALL, case.word(0));
            vec![SMALL]
        })
        .run()
        .assert_same();
}

#[test]
fn construct_small_allocator() {
    Diff::new(entry!(0x00aa_3760, ni_alloc::construct_small_allocator(Ptr, u32) -> Ptr))
        .allocators()
        .inputs(&[Input::Of(&[0x6400, 0x1234])])
        .setup(|e, case| {
            world(e, &[]);
            e.mem.write(SMALL, &[0x6b; SMALL_SIZE as usize]);
            vec![SMALL, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn small_allocate() {
    Diff::new(entry!(0x00aa_3810, ni_alloc::small_allocate(Ptr, u32) -> Ptr))
        .allocators()
        .inputs(&[Input::Of(&[1, 0x40, 0x100])])
        .setup(|e, case| {
            world(e, &[(FIXED, BLOCK + case.word(0))]);
            vec![SMALL, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn small_deallocate() {
    Diff::new(entry!(
        0x00aa_3830,
        ni_alloc::small_deallocate(Ptr, Ptr, u32)
    ))
    .allocators()
    .inputs(&[Input::Of(&[1, 0x40, 0x100]), Input::Of(&[0x4321, 0x8765])])
    .setup(|e, case| {
        world(e, &[(CHUNK, case.word(1))]);
        e.mem.write(SMALL, &[0x6b; SMALL_SIZE as usize]);
        vec![SMALL, BLOCK + 8, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn held_allocator() {
    Diff::new(entry!(0x009f_d0f0, ni_alloc::held_allocator(Ptr) -> Ptr))
        .allocators()
        .inputs(&[Input::Of(&[0x1234_5678, 0])])
        .setup(|e, case| {
            world(e, &[]);
            e.mem.set_u32(AREA, case.word(0));
            vec![AREA]
        })
        .run()
        .assert_same();
}

#[test]
fn construct_holder() {
    Diff::new(entry!(0x00aa_21d0, ni_alloc::construct_holder(Ptr, Ptr) -> Ptr))
        .allocators()
        .inputs(&[Input::Of(&[0x1234_5678, 0])])
        .setup(|e, case| {
            world(e, &[]);
            vec![AREA, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn construct_allocator() {
    Diff::new(entry!(0x00aa_2230, ni_alloc::construct_allocator(Ptr) -> Ptr))
        .allocators()
        .setup(|e, _| {
            world(e, &[]);
            vec![AREA]
        })
        .run()
        .assert_same();
}

/// No words, a receiver, and several words pushed.
#[test]
fn empty() {
    Diff::new(entry!(0x00a2_9680, ni_alloc::empty()))
        .allocators()
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, case| {
            world(e, &[]);
            (0..case.word(0)).map(|i| AREA + 4 * i).collect()
        })
        .run()
        .assert_same();
}

/// The holder's block from the memory manager; the getter's holder; the allocator's
/// `Initialize` slot. The memory manager answers either of two holder blocks.
#[test]
fn initialize_allocator() {
    Diff::new(entry!(0x00aa_2020, ni_alloc::initialize_allocator()))
        .allocators()
        .inputs(&[Input::Of(&[AREA + 0x40, AREA + 0x80])])
        .setup(|e, case| {
            world(e, &[(MEMORY_ALLOCATE, case.word(0))]);
            e.mem.set_u32(AREA + 0x20, THIS);
            e.mem.set_u32(0x011f_6118, AREA + 0x20);
            vec![]
        })
        .run()
        .assert_same();
}
