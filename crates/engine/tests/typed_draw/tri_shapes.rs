//! The tri shapes' other members and `NiAccumulator`'s (`engine_typed::draw::tri_shapes`) against
//! their translations.
//!
//! The world: objects filled with `0x6b6b6b6b`, every callee outside the family a stand-in that
//! marks its words and answers a table word set from the seed (the allocators a fresh patterned
//! block or null), the streams' read and write functions stand-ins that mark the element size in
//! their stack word, write a sequence of counts (zeros among them) and answer a byte count.

use super::{
    answer_at, geometry_with, mark, renderer_world, ret, set, stand_ins, vtable, Common, RETS,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::{entry, Engine};
use engine_typed::draw::tri_shapes;
use engine_typed::process;

const SEEDS: &[u32] = &[0, 1, 2, 3];
const FLAGS: &[u32] = &[0, 1, 2, 3, 0xffff_fffe, 0xffff_ffff];
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const STRINGS_SET_SIZE: u32 = 0x0096_ad30;
/// The callees by address (`NiBound::Update`, `00a7fdd0`, is the culling family's and runs), each
/// answering the table word at `RETS + 0x800 + 4·i`. Gamebryo's allocate and sized free
/// (`00aa13e0`, `00aa1460`) are the CRT family's and run; the allocator's vtable under them stands in.
const MARKED: &[u32] = &[
    0x00a9_8eb0,
    0x00a7_4500,
    0x00a7_4510,
    0x00a7_45c0,
    0x00a8_9760,
    0x00a7_4480,
    0x00a7_44a0,
    0x00a7_44c0,
    0x00a7_4690,
    0x00a7_1d10,
    0x00a9_8ea0,
    0x00a5_d3d0,
    0x00aa_4060,
    0x00a7_d330,
    0x00a7_d510,
];
/// The stream functions and the sequence state their reads write from.
const STREAM_FN: u32 = 0x00ff_3100;
/// The stream's write function: it records what it is handed and changes nothing it reads.
const WRITE_FN: u32 = 0x00ff_3120;
/// The transfers' log: its count, then per transfer the buffer, the size word's address, the size
/// word and the bytes moved (a word, or a byte for one-byte elements).
const TRANSFERS: u32 = RETS + 0xa00;
const TRANSFER_WORDS: u32 = 4;
const SEQUENCE: u32 = RETS + 0x900;
/// An object's slot 0x78 stand-in: stores its block as the world bound.
const SET_BOUND_FN: u32 = 0x00ff_3110;

fn patterned(e: &mut Engine, n: u32) -> u32 {
    let at = e.mem.alloc(n);
    for i in (0..n).step_by(4) {
        set(e, at + i, 0x6b6b_6b6b);
    }
    at
}

/// An allocator's stand-in: a patterned block of `size` bytes, or null when the world says so.
fn allocate(e: &mut Engine, a: &[u32], size: u32) -> Ret {
    mark(e, a);
    if e.mem.u32(RETS + 0x904) != 0 {
        return ret(0);
    }
    ret(patterned(e, size.clamp(4, 0x400)))
}

/// The stand-ins of a seed. `null_alloc` makes both allocators answer null.
fn world(e: &mut Engine, seed: u32, null_alloc: bool) {
    stand_ins(e);
    // The Gamebryo heap under the CRT family's allocate and sized free: allocate's first word
    // after the allocator points at the size; the free marks the allocator, block, 3 and size.
    super::gamebryo_heap(
        e,
        |e, a| {
            let size = e.mem.u32(a[1]);
            allocate(e, &[size], size)
        },
        |e, a| {
            mark(e, a);
            ret(0)
        },
    );
    macro_rules! reg {
        ($($i:literal),*) => { $( e.register(MARKED[$i], answer_at::<{ 0x800 + 4 * $i }>); )* };
    }
    reg!(0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14);
    for i in 0..MARKED.len() as u32 {
        set(
            e,
            RETS + 0x800 + 4 * i,
            0x0c00_0000 + 0x100 * seed + i + (seed & 1),
        );
    }
    set(e, RETS + 0x904, u32::from(null_alloc));
    e.register(MEMORY_ALLOCATE, |e, a| allocate(e, a, a[1]));
    // The string array's `SetSize`: grown as the real one does (its `SetAt` is the process
    // family's, which runs).
    e.register(STRINGS_SET_SIZE, |e, a| {
        mark(e, a);
        let base = e.mem.alloc(4 * a[1].max(1));
        set(e, a[0] + 4, base);
        e.mem.set_u16(a[0] + 8, a[1] as u16);
        ret(0)
    });
    e.register(WRITE_FN, |e, a| {
        let size_word = e.mem.u32(a[3]);
        mark(e, &[a[0], a[1], a[2], size_word, a[4]]);
        let moved = match a[2] {
            1 => u32::from(e.mem.u8(a[1])),
            _ => e.mem.u32(a[1]),
        };
        log_transfer(e, [a[1], a[3], size_word, moved]);
        ret(a[2] + e.mem.u32(RETS + 0x908))
    });
    e.register(STREAM_FN, |e, a| {
        let size_word = e.mem.u32(a[3]);
        mark(e, &[a[0], a[1], a[2], size_word, a[4]]);
        log_transfer(e, [a[1], a[3], size_word, 0]);
        let state = e.mem.u32(SEQUENCE);
        match a[2] {
            1 => e.mem.set_u8(a[1], state as u8 | 0x80),
            _ => set(e, a[1], state),
        }
        set(e, SEQUENCE, (state * 3 + 1) % 5);
        ret(a[2] + e.mem.u32(RETS + 0x908))
    });
    set(e, RETS + 0x908, seed);
    e.register(SET_BOUND_FN, |e, a| {
        mark(e, a);
        set(e, a[0] + 0x20, a[1]);
        ret(0)
    });
}

/// One transfer appended to [`TRANSFERS`].
fn log_transfer(e: &mut Engine, words: [u32; TRANSFER_WORDS as usize]) {
    let n = e.mem.u32(TRANSFERS);
    for (i, w) in (0..).zip(words) {
        set(e, TRANSFERS + 4 + 4 * (TRANSFER_WORDS * n + i), w);
    }
    set(e, TRANSFERS, n + 1);
}

fn transfers(e: &Engine) -> Vec<[u32; TRANSFER_WORDS as usize]> {
    (0..e.mem.u32(TRANSFERS))
        .map(|n| {
            std::array::from_fn(|i| {
                e.mem
                    .u32(TRANSFERS + 4 + 4 * (TRANSFER_WORDS * n + i as u32))
            })
        })
        .collect()
}

/// A stream whose input reads through [`STREAM_FN`] and whose output writes through [`WRITE_FN`]; the read sequence starts at `first`.
fn stream(e: &mut Engine, first: u32) -> u32 {
    let binary = patterned(e, 0x10);
    set(e, binary + 4, 0x40);
    set(e, binary + 8, STREAM_FN);
    set(e, binary + 0xc, WRITE_FN);
    let s = patterned(e, 0x260);
    set(e, s + 0x24c, binary);
    set(e, s + 0x250, binary);
    set(e, SEQUENCE, first);
    s
}

/// A resizable shape: its bound words distinct (the radius a signalling NaN on odd seeds), its
/// count, a world bound or none.
fn resizable(e: &mut Engine, seed: u32, bound: bool) -> u32 {
    let vt = vtable(e, &[(0x78, SET_BOUND_FN)]);
    let this = patterned(e, 0xd8);
    set(e, this, vt);
    set(e, this + 0xc4, 0x30 + seed);
    for i in 0..3 {
        set(e, this + 0xc8 + 4 * i, 0x4100_0000 + 0x1000 * seed + i);
    }
    set(
        e,
        this + 0xd4,
        if seed & 1 != 0 {
            0x7f80_0001
        } else {
            0x3f80_0000 + seed
        },
    );
    let world_bound = if bound { patterned(e, 0x10) } else { 0 };
    set(e, this + 0x20, world_bound);
    this
}

/// A segmented shape of `count` segments: segment i enabled by bit i of `enabled`, primitives
/// (3 + i) by bit i of `primitives`, every other word distinct; the array null when `count` is
/// `u32::MAX` (then 0 segments).
fn segmented(e: &mut Engine, count: u32, enabled: u32, primitives: u32, changed: u32) -> u32 {
    let vt = vtable(e, &[]);
    let this = patterned(e, 0xd0);
    set(e, this, vt);
    let data = patterned(e, 0x50);
    e.mem.set_u16(data + 0x40, 0x1234);
    set(e, this + 0xb8, data);
    if count == u32::MAX {
        set(e, this + 0xc4, 0);
        set(e, this + 0xc8, 2);
    } else {
        let array = patterned(e, 0x14 * count.max(1));
        for i in 0..count {
            let s = array + 0x14 * i;
            set(e, s, 0x100 + i);
            set(e, s + 4, if primitives >> i & 1 != 0 { 3 + i } else { 0 });
            e.mem.set_u8(s + 8, (enabled >> i & 1) as u8);
            set(e, s + 0xc, 0x55 + i);
            set(e, s + 0x10, 0x6b6b_6b00 | ((enabled >> i) ^ 1) & 1);
        }
        set(e, this + 0xc4, array);
        set(e, this + 0xc8, count);
    }
    e.mem.set_u8(this + 0xcc, changed as u8);
    this
}

fn strings(e: &mut Engine, capacity: u32) -> u32 {
    let s = patterned(e, 0x10);
    let base = e.mem.alloc(0x40);
    set(e, s + 4, base);
    e.mem.set_u16(s + 8, capacity as u16);
    e.mem.set_u16(s + 0xa, 1);
    e.mem.set_u16(s + 0xe, 4);
    s
}

fn class_names(e: &mut Engine) {
    e.map(0x011f_5000, 0x2000);
    set(e, 0x011f_5b34, 0x0109_e700);
    set(e, 0x011f_5b40, 0x0109_e830);
}

/// The thunks' inputs: the seed and the word the jump target answers (its low byte and high bits).
const THUNK_INPUTS: &[Input] = &[Input::Of(SEEDS), Input::Of(&[0, 1, 0x100, 0xffff_ff01])];

/// The thunks' world: their two words distinct, the targets answering the case's word.
fn thunk_words(e: &mut Engine, c: &Case) -> Vec<u32> {
    world(e, c.word(0), false);
    for i in 0..3 {
        set(e, RETS + 0x800 + 4 * i, c.word(1));
    }
    vec![0x0a00_0000 + c.word(0), 0x0b00_0000 ^ c.word(1)]
}

/// A save or load of the primitive count: the stream answering a byte count from the seed.
fn count_stream_words(e: &mut Engine, c: &Case) -> Vec<u32> {
    world(e, c.word(0), false);
    let s = stream(e, c.word(0));
    vec![resizable(e, c.word(0), true), s]
}

/// A segment switched: each index of four, the segments' primitives and enabled bytes, changed or
/// not.
const SWITCH_INPUTS: &[Input] = &[
    Input::Of(&[0, 1, 2, 3]),
    Input::Of(&[0, 0b0101, 0b1111]),
    Input::Flag,
];

fn switch_words(e: &mut Engine, c: &Case) -> Vec<u32> {
    world(e, 0, false);
    vec![
        segmented(e, 4, c.word(1) ^ 0b1010, c.word(1), c.word(2)),
        c.word(0),
    ]
}

/// A getter of a constant: any receiver word.
fn receiver(_: &mut Engine, c: &Case) -> Vec<u32> {
    vec![c.word(0)]
}

#[test]
fn resizable_rtti() {
    Diff::new(entry!(0x00a8_6d20, tri_shapes::resizable_rtti() -> u32))
        .common()
        .inputs(&[Input::Word])
        .setup(receiver)
        .run()
        .assert_same();
}

#[test]
fn segmented_rtti() {
    Diff::new(entry!(0x00a8_6fe0, tri_shapes::segmented_rtti() -> u32))
        .common()
        .inputs(&[Input::Word])
        .setup(receiver)
        .run()
        .assert_same();
}

#[test]
fn accumulator_rtti() {
    Diff::new(entry!(0x00aa_0b00, tri_shapes::accumulator_rtti() -> u32))
        .common()
        .inputs(&[Input::Word])
        .setup(receiver)
        .run()
        .assert_same();
}

#[test]
fn resizable_world_bound() {
    Diff::new(entry!(
        0x00a8_6d30,
        tri_shapes::resizable_world_bound(Ptr<_>) -> u32
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn resizable_link_object() {
    Diff::new(entry!(
        0x00a8_6d40,
        tri_shapes::resizable_link_object(Ptr<_>, Ptr<_>)
    ))
    .common()
    .inputs(THUNK_INPUTS)
    .setup(thunk_words)
    .run()
    .assert_same();
}

#[test]
fn resizable_register_streamables() {
    Diff::new(entry!(
        0x00a8_7190,
        tri_shapes::resizable_register_streamables(Ptr<_>, Ptr<_>) -> bool
    ))
    .common()
    .inputs(THUNK_INPUTS)
    .setup(thunk_words)
    .run()
    .assert_same();
}

#[test]
fn resizable_is_equal() {
    Diff::new(entry!(
        0x00a8_77f0,
        tri_shapes::resizable_is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .common()
    .inputs(THUNK_INPUTS)
    .setup(thunk_words)
    .run()
    .assert_same();
}

#[test]
fn resizable_set_local_bound() {
    Diff::new(entry!(
        0x00a8_6d50,
        tri_shapes::resizable_set_local_bound(Ptr<_>, u32, u32, u32, u32)
    ))
    .common()
    .inputs(&[
        Input::Of(SEEDS),
        Input::Of(&[0x4100_0001, 0x7f80_0001]),
        Input::Of(&[0x4200_0002, 0xffc0_0000]),
        Input::Of(&[0x3f80_0000, 0x7f80_0001, 0xff80_0002, 1]),
    ])
    .setup(|e, c| {
        world(e, c.word(0), false);
        let this = resizable(e, c.word(0), true);
        vec![
            this,
            c.word(1),
            c.word(2),
            0x4300_0003 + c.word(0),
            c.word(3),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn resizable_delete() {
    Diff::new(entry!(
        0x00a8_6da0,
        tri_shapes::resizable_delete(Ptr<_>, u32) -> Ptr<_>
    ))
    .common()
    .inputs(&[Input::Of(SEEDS), Input::Of(FLAGS)])
    .setup(|e, c| {
        world(e, c.word(0), false);
        vec![resizable(e, c.word(0), true), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn segmented_delete() {
    Diff::new(entry!(
        0x00a8_7290,
        tri_shapes::segmented_delete(Ptr<_>, u32) -> Ptr<_>
    ))
    .common()
    .inputs(&[
        Input::Of(SEEDS),
        Input::Of(FLAGS),
        Input::Of(&[2, u32::MAX]),
    ])
    .setup(|e, c| {
        world(e, c.word(0), false);
        vec![segmented(e, c.word(2), 1, 3, 1), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn accumulator_delete() {
    Diff::new(entry!(
        0x00aa_0b10,
        tri_shapes::accumulator_delete(Ptr<_>, u32) -> Ptr<_>
    ))
    .common()
    .inputs(&[Input::Of(SEEDS), Input::Of(FLAGS)])
    .setup(|e, c| {
        world(e, c.word(0), false);
        vec![patterned(e, 0xc), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn resizable_new_with_data() {
    Diff::new(entry!(
        0x00a8_6dd0,
        tri_shapes::resizable_new_with_data(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .common()
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, c| {
        world(e, c.word(0), false);
        vec![resizable(e, c.word(0), true), 0x0d00_0000 + c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn resizable_render_immediate() {
    Diff::new(entry!(
        0x00a8_6e00,
        tri_shapes::resizable_render_immediate(Ptr<_>, Ptr<_>)
    ))
    .common()
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, c| {
        world(e, c.word(0), false);
        vec![resizable(e, c.word(0), true), 0x0e00_0000 + c.word(0)]
    })
    .run()
    .assert_same();
}

/// The typed `NiTriShape::OnlyRenderImmediate` runs behind it: the renderer drawing now or not.
#[test]
fn resizable_only_render_immediate() {
    Diff::new(entry!(
        0x00a8_6e40,
        tri_shapes::resizable_only_render_immediate(Ptr<_>, Ptr<_>)
    ))
    .common()
    .inputs(&[Input::Of(SEEDS), Input::Of(&[0, 1, 2]), Input::Of(&[0, 2])])
    .setup(|e, c| {
        world(e, c.word(0), false);
        let r = renderer_world(e, &[]);
        set(e, r.renderer + 0x200, c.word(1));
        e.mem.set_u8(r.renderer + 0x208, 1);
        let this = resizable(e, c.word(0), true);
        let shape = geometry_with(e, 0xd8, e.mem.u32(this), c.word(2));
        for at in (0x20..0xd8).step_by(4) {
            let w = e.mem.u32(this + at);
            set(e, shape + at, w);
        }
        vec![shape, r.renderer]
    })
    .run()
    .assert_same();
}

#[test]
fn resizable_create_clone() {
    Diff::new(entry!(
        0x00a8_6e80,
        tri_shapes::resizable_create_clone(Ptr<_>, Ptr<_>) -> u32
    ))
    .common()
    .inputs(&[Input::Of(SEEDS), Input::Flag])
    // A failed allocation stores the count through null: a fault both sides make.
    .expect_stops(|c| c.word(1) != 0)
    .setup(|e, c| {
        world(e, c.word(0), c.word(1) != 0);
        vec![resizable(e, c.word(0), true), 0x0f00_0000 + c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn resizable_save_binary() {
    Diff::new(entry!(
        0x00a8_6ed0,
        tri_shapes::resizable_save_binary(Ptr<_>, Ptr<_>)
    ))
    .common()
    .inputs(&[Input::Of(SEEDS)])
    .setup(count_stream_words)
    .run()
    .assert_same();
}

#[test]
fn resizable_load_binary() {
    Diff::new(entry!(
        0x00a8_6f10,
        tri_shapes::resizable_load_binary(Ptr<_>, Ptr<_>)
    ))
    .common()
    .inputs(&[Input::Of(SEEDS)])
    .setup(count_stream_words)
    .run()
    .assert_same();
}

#[test]
fn resizable_viewer_strings() {
    Diff::new(entry!(
        0x00a8_6f50,
        tri_shapes::resizable_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .common()
    .family(&process::PROCESS)
    .inputs(&[Input::Of(SEEDS), Input::Of(&[1, 2, 8])])
    .setup(|e, c| {
        world(e, c.word(0), false);
        class_names(e);
        let s = strings(e, c.word(1));
        vec![resizable(e, c.word(0), true), s]
    })
    .run()
    .assert_same();
}

#[test]
fn resizable_update_world_bound() {
    Diff::new(entry!(
        0x00c1_a4a0,
        tri_shapes::resizable_update_world_bound(Ptr<_>)
    ))
    .common()
    .inputs(&[Input::Of(SEEDS), Input::Flag])
    .setup(|e, c| {
        world(e, c.word(0), false);
        e.map(0x011f_4000, 0x1000);
        for i in 0..3 {
            set(e, 0x011f_426c + 4 * i, 0x3e00_0000 + 0x10 * c.word(0) + i);
        }
        vec![resizable(e, c.word(0), c.word(1) != 0)]
    })
    .run()
    .assert_same();
}

#[test]
fn enable_segment() {
    Diff::new(entry!(0x00a8_6ff0, tri_shapes::enable_segment(Ptr<_>, u32)))
        .common()
        .inputs(SWITCH_INPUTS)
        .setup(switch_words)
        .run()
        .assert_same();
}

#[test]
fn disable_segment() {
    Diff::new(entry!(
        0x00a8_7020,
        tri_shapes::disable_segment(Ptr<_>, u32)
    ))
    .common()
    .inputs(SWITCH_INPUTS)
    .setup(switch_words)
    .run()
    .assert_same();
}

#[test]
fn segmented_render_immediate() {
    Diff::new(entry!(
        0x00a8_7120,
        tri_shapes::segmented_render_immediate(Ptr<_>, Ptr<_>)
    ))
    .common()
    .inputs(&[
        Input::Of(&[1, 3, 5]),
        Input::Of(&[0, 0b10110, 0b11111]),
        Input::Of(&[0b11111, 0b10101, 0b01110]),
        Input::Flag,
    ])
    .setup(|e, c| {
        world(e, 0, false);
        vec![
            segmented(e, c.word(0), c.word(1), c.word(2), c.word(3)),
            0x0e10_0000,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn segmented_new() {
    Diff::new(entry!(0x00a8_7140, tri_shapes::segmented_new() -> u32))
        .common()
        .inputs(&[Input::Of(SEEDS), Input::Flag])
        .setup(|e, c| {
            world(e, c.word(0), c.word(1) != 0);
            vec![]
        })
        .run()
        .assert_same();
}

/// The member copy and the clone: the source with segments (0, 1, 3, 5) or none, the clone with
/// old segments or none, the allocation failing (the clone: the copy into null faults both sides).
#[test]
fn segmented_copy_members() {
    Diff::new(entry!(
        0x00a8_71a0,
        tri_shapes::segmented_copy_members(Ptr<_>, Ptr<_>, Ptr<_>)
    ))
    .common()
    .inputs(&[
        Input::Of(SEEDS),
        Input::Of(&[0, 1, 3, 5, u32::MAX]),
        Input::Flag,
    ])
    .setup(|e, c| {
        world(e, c.word(0), false);
        let this = segmented(e, c.word(1), 0b10101, 0b01101, c.word(0) & 1);
        let clone = segmented(e, if c.word(2) != 0 { 2 } else { u32::MAX }, 3, 3, 0);
        vec![this, clone, 0x0c10_0000 + c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn segmented_create_clone() {
    Diff::new(entry!(
        0x00a8_7340,
        tri_shapes::segmented_create_clone(Ptr<_>, Ptr<_>) -> u32
    ))
    .common()
    .inputs(&[Input::Of(SEEDS), Input::Of(&[0, 3, u32::MAX]), Input::Flag])
    .expect_stops(|c| c.word(2) != 0)
    .setup(|e, c| {
        world(e, c.word(0), c.word(2) != 0);
        vec![segmented(e, c.word(1), 0b101, 0b110, 1), 0x0c20_0000]
    })
    .run()
    .assert_same();
}

/// The load: old segments or none; the count read 0, 1, 3 or 4 (the sequence then gives primitive
/// counts with zeros among them).
#[test]
fn segmented_load_binary() {
    Diff::new(entry!(
        0x00a8_73b0,
        tri_shapes::segmented_load_binary(Ptr<_>, Ptr<_>)
    ))
    .common()
    .inputs(&[
        Input::Of(&[0, 1, 3, 4]),
        Input::Of(&[2, u32::MAX]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, c| {
        world(e, c.word(2), false);
        let s = stream(e, c.word(0));
        vec![segmented(e, c.word(1), 1, 3, 0), s]
    })
    .run()
    .assert_same();
}

#[test]
fn segmented_save_binary() {
    Diff::new(entry!(
        0x00a8_7520,
        tri_shapes::segmented_save_binary(Ptr<_>, Ptr<_>)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 3, 5]), Input::Of(&[0, 1])])
    .setup(|e, c| {
        world(e, c.word(1), false);
        let s = stream(e, 0);
        vec![segmented(e, c.word(0), 0b101, 0b11011, 1), s]
    })
    .run()
    .assert_same();
}

/// The load's stack words, natively: the count's size word is the word each dropped byte is read
/// into, and the three per-segment reads share one other size word (00a873e3, 00a87452, 00a8744b,
/// 00a87476, 00a8749f).
#[test]
fn segmented_load_binary_stack_words() {
    let mut e = Engine::new_untyped_for_test();
    world(&mut e, 0, false);
    let s = stream(&mut e, 3);
    let this = segmented(&mut e, 2, 1, 3, 0);
    tri_shapes::segmented_load_binary(&mut e, Ptr::new(this), Ptr::new(s));
    let log = transfers(&e);
    // The sequence from 3 reads a count of 3 segments.
    assert_eq!(log.len(), 1 + 3 * 3);
    let argument = log[0][1];
    assert_eq!(log[0][2], 4);
    let shared = log[1][1];
    assert_eq!(argument, shared + 8);
    for (k, read) in log[1..].chunks(3).enumerate() {
        assert_eq!(read[0][0], argument, "segment {k}: the dropped byte");
        assert!(
            read.iter().all(|r| r[1] == shared),
            "segment {k}: {read:x?}"
        );
        assert_eq!([read[0][2], read[1][2], read[2][2]], [1, 4, 4]);
    }
}

/// The save writes the count, then per segment a zero byte, the start index and the primitive count.
#[test]
fn segmented_save_binary_writes_each_segment() {
    let mut e = Engine::new_untyped_for_test();
    world(&mut e, 0, false);
    let s = stream(&mut e, 0);
    let this = segmented(&mut e, 3, 0b101, 0b011, 1);
    tri_shapes::segmented_save_binary(&mut e, Ptr::new(this), Ptr::new(s));
    let moved: Vec<(u32, u32)> = transfers(&e).iter().map(|t| (t[2], t[3])).collect();
    assert_eq!(
        moved,
        vec![
            (4, 3),
            (1, 0),
            (4, 0x100),
            (4, 3),
            (1, 0),
            (4, 0x101),
            (4, 4),
            (1, 0),
            (4, 0x102),
            (4, 0),
        ]
    );
}

#[test]
fn segmented_viewer_strings() {
    Diff::new(entry!(
        0x00a8_7620,
        tri_shapes::segmented_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .common()
    .family(&process::PROCESS)
    .inputs(&[
        Input::Of(&[0, 1, 4, 6, u32::MAX]),
        Input::Of(&[0b100101, 0b011010]),
        Input::Of(&[1, 2, 16]),
    ])
    .setup(|e, c| {
        world(e, 0, false);
        class_names(e);
        let s = strings(e, c.word(2));
        vec![segmented(e, c.word(0), c.word(1), 0b110110, 1), s]
    })
    .run()
    .assert_same();
}

#[test]
fn enable_all_segments() {
    Diff::new(entry!(0x00a8_72d0, tri_shapes::enable_all_segments(Ptr<_>)))
        .common()
        .inputs(&[
            Input::Of(&[1, 2, 5]),
            Input::Of(&[0, 0b10110]),
            Input::Of(&[0b11111, 0b01010]),
        ])
        .setup(|e, c| {
            world(e, 0, false);
            vec![segmented(e, c.word(0), c.word(1), c.word(2), 1)]
        })
        .run()
        .assert_same();
}
