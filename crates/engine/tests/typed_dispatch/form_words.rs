//! The small form functions at the start of the exe (`dispatch::form_words`) and the game setting
//! collection's string map (`dispatch::string_map`) against their translations.
//!
//! What stands in, each answering a word of its own: the constructors and the destructor body
//! these call, the allocator and the fill, `TESForm`'s constructor and `operator delete` (other
//! families', so they go by address to the stand-ins), and a vtable slot. Objects are filled with
//! 0x6b6b6b6b so every field read is a distinct non-zero word.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::dispatch::{self, form_words, string_map};

const FILL: u32 = 0x6b6b_6b6b;
/// The vtable [`object`] stores, its slots `SLOTS + 4 * k`.
const VTABLE: u32 = 0x0710_0000;
const SLOTS: u32 = 0x0720_0000;

/// A block of `size` bytes filled with [`FILL`], its first word the test vtable.
fn object(e: &mut Engine, size: u32) -> u32 {
    let at = e.mem.alloc(size);
    for k in 0..size / 4 {
        e.mem.set_u32(at + 4 * k, FILL);
    }
    e.mem.set_u32(at, VTABLE);
    at
}

/// The test vtable, each slot a stand-in answering its own offset plus one.
fn vtable(e: &mut Engine) {
    e.map(VTABLE, 0x1000);
    for k in 0..0x80u32 {
        e.mem.set_u32(VTABLE + 4 * k, SLOTS + 4 * k);
        e.register_double(SLOTS + 4 * k, move |_, _| (4 * k + 1).into_ret());
    }
}

/// Stand-ins at `addresses`, each answering a word made from its address.
fn stand_ins(e: &mut Engine, addresses: &[u32]) {
    for &at in addresses {
        e.register_double(at, move |_, _| (at ^ 0x5a5a).into_ret());
    }
}

#[test]
fn dehydration_stage_new() {
    Diff::new(entry!(0x0040_10b0, form_words::dehydration_stage_new(Ptr) -> Ptr))
        .family(&dispatch::DISPATCH)
        .goes_by_address(&[0x0048_3370])
        .inputs(&[Input::Of(&[0x40])])
        .setup(|e, c| {
            stand_ins(e, &[0x0048_3370, 0x0040_19f0, 0x004f_15a0, 0x0040_1b20]);
            vec![object(e, c.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn forward_to_slot_20() {
    Diff::new(entry!(
        0x0040_1130,
        form_words::forward_to_slot_20(Ptr, u32)
    ))
    .family(&dispatch::DISPATCH)
    .inputs(&[Input::Of(&[0x1234_5678, 0, 0xffff_ffff])])
    .setup(|e, c| {
        vtable(e);
        vec![object(e, 0x20), c.word(0)]
    })
    .run()
    .assert_same();
}

/// Each byte the getters can read: zero, one, the sign bit, all bits.
const BYTES: &[u32] = &[0, 1, 0x80, 0xff, 0x6b];

#[test]
fn byte_at_4() {
    Diff::new(entry!(0x0040_1170, form_words::byte_at_4(Ptr) -> u8))
        .byte_getter()
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_1150, form_words::byte_at_4_forwarded(Ptr) -> u8))
        .byte_getter()
        .run()
        .assert_same();
}

/// The flag words: none, each mask alone, all but each, all.
const FLAG_WORDS: &[u32] = &[
    0,
    8,
    0x200,
    0x400,
    0x0001_0000,
    0x0002_0000,
    0x0008_0000,
    0x0200_0000,
    0x4000_0000,
    !8,
    !0x200,
    !0x400,
    !0x0001_0000,
    !0x0002_0000,
    !0x0008_0000,
    !0x0200_0000,
    !0x4000_0000,
    0xffff_ffff,
    FILL,
];

#[test]
fn flag_tests() {
    Diff::new(entry!(0x0040_1190, form_words::flag_400(Ptr) -> bool))
        .flag_test()
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_11b0, form_words::flag_10000(Ptr) -> bool))
        .flag_test()
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_11d0, form_words::flag_20000(Ptr) -> bool))
        .flag_test()
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_11f0, form_words::flag_80000(Ptr) -> bool))
        .flag_test()
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_1210, form_words::flag_2000000(Ptr) -> bool))
        .flag_test()
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_1230, form_words::flag_40000000(Ptr) -> bool))
        .flag_test()
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_1250, form_words::flag_200(Ptr) -> bool))
        .flag_test()
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_13e0, form_words::flag_8(Ptr) -> bool))
        .flag_test()
        .run()
        .assert_same();
}

#[test]
fn no_five() {
    Diff::new(entry!(
        0x0040_1270,
        form_words::no_five(Ptr, u32, u32, u32, u32, u32) -> bool
    ))
    .family(&dispatch::DISPATCH)
    .inputs(&[
        Input::Of(&[1, 0xffff_ffff]),
        Input::Of(&[2]),
        Input::Of(&[3]),
        Input::Of(&[4]),
        Input::Of(&[5]),
    ])
    .setup(|e, c| {
        let this = object(e, 0x10);
        vec![this, c.word(0), c.word(1), c.word(2), c.word(3), c.word(4)]
    })
    .run()
    .assert_same();
}

/// The string map's stand-ins: the allocator hands out a fresh block, the fill writes its value
/// over its size, the destructor body and `operator delete` answer a word of their own.
fn map_world(e: &mut Engine) {
    e.register(0x00aa_1070, |e, a| {
        let block = e.mem.alloc(a[0].max(4));
        for k in 0..a[0] {
            e.mem.set_u8(block + k, 0x6b);
        }
        block.into_ret()
    });
    e.register(0x0040_3d30, |e, a| {
        for k in 0..a[2] {
            e.mem.set_u8(a[0] + k, a[1] as u8);
        }
        a[0].into_ret()
    });
    stand_ins(e, &[0x0040_5230, 0x0040_1030]);
}

/// `memset`'s wrapper (`crt`), stood in for above.
const MEMSET_WRAPPER: &[u32] = &[0x0040_3d30];

/// Bucket counts: none, one, a prime the collection uses.
const BUCKETS: &[u32] = &[0, 1, 37];

#[test]
fn string_map_constructors() {
    Diff::new(entry!(0x0040_5570, string_map::map_new(Ptr, u32, u8) -> Ptr))
        .family(&dispatch::DISPATCH)
        .goes_by_address(MEMSET_WRAPPER)
        .inputs(&[Input::Of(BUCKETS), Input::Of(&[0, 1, 0xff])])
        .setup(|e, c| {
            map_world(e);
            vec![object(e, 0x20), c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_55d0, string_map::string_map_new(Ptr, u32, u8) -> Ptr))
        .family(&dispatch::DISPATCH)
        .goes_by_address(MEMSET_WRAPPER)
        .inputs(&[Input::Of(BUCKETS), Input::Of(&[0, 1, 0xff])])
        .setup(|e, c| {
            map_world(e);
            vec![object(e, 0x20), c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn map_base_new() {
    Diff::new(entry!(0x0040_5600, string_map::map_base_new(Ptr, u32) -> Ptr))
        .base_constructor()
        .run()
        .assert_same();
}

#[test]
fn hash_map_new() {
    Diff::new(entry!(0x0040_5630, string_map::hash_map_new(Ptr, u32) -> Ptr))
        .base_constructor()
        .run()
        .assert_same();
}

#[test]
fn string_map_delete() {
    Diff::new(entry!(0x0040_55a0, string_map::map_delete(Ptr, u32) -> Ptr))
        .family(&dispatch::DISPATCH)
        .goes_by_address(&[0x0040_1030])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 0xffff_fffe, 0xffff_ffff])])
        .setup(|e, c| {
            map_world(e);
            vec![object(e, 0x20), c.word(0)]
        })
        .run()
        .assert_same();
}

trait ByteGetter {
    fn byte_getter(self) -> Diff;
}

impl ByteGetter for Diff {
    fn byte_getter(self) -> Diff {
        self.family(&dispatch::DISPATCH)
            .inputs(&[Input::Of(BYTES)])
            .setup(|e, c| {
                let this = object(e, 0x10);
                e.mem.set_u8(this + 4, c.word(0) as u8);
                vec![this]
            })
    }
}

trait FlagTest {
    fn flag_test(self) -> Diff;
}

impl FlagTest for Diff {
    fn flag_test(self) -> Diff {
        self.family(&dispatch::DISPATCH)
            .inputs(&[Input::Of(FLAG_WORDS)])
            .setup(|e, c| {
                let this = object(e, 0x10);
                e.mem.set_u32(this + 8, c.word(0));
                vec![this]
            })
    }
}

/// The comparison of a constructor that takes only the bucket count.
trait BaseConstructor {
    fn base_constructor(self) -> Diff;
}

impl BaseConstructor for Diff {
    fn base_constructor(self) -> Diff {
        self.family(&dispatch::DISPATCH)
            .goes_by_address(MEMSET_WRAPPER)
            .inputs(&[Input::Of(BUCKETS)])
            .setup(|e, c| {
                map_world(e);
                vec![object(e, 0x20), c.word(0)]
            })
    }
}
