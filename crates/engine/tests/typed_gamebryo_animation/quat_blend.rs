//! The differential tests of the quaternion blend interpolator
//! (`engine_typed::animation::quat_blend`) against its translation: the correct-type test, the
//! factory, the binary methods, the clone, equality, the single-value store, the weighted blend of
//! several, the update and the viewer strings.
//!
//! The world: the exe's constants the interpolator reads (the default quaternion, the invalid
//! time, the class RTTI, the quaternion value's name), a stand-in child interpolator whose vtable
//! slots answer its own words and write its quaternion, and doubles of the base-class methods,
//! the quaternion helpers and the allocator the code calls by address.
//!
//! The blend's float maths is the exe's x87 arithmetic in both versions, so every comparison runs
//! bit for bit under both control words (the animation family is [`Threads::Both`]).
//!
//! [`Threads::Both`]: engine_core::typed::Threads::Both

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::animation::quat_blend;

const VT_SLOTS: u32 = 0x100;
const LOG: u32 = 0x0300_0000;
const MAX_CALLS: usize = 5_000;
const FLOAT_SWEEP: usize = 24;

const ONE: u32 = 0x3f80_0000;
const HALF: u32 = 0x3f00_0000;
const THIRD: u32 = 0x3eaa_aaab;
const MINUS_ONE: u32 = 0xbf80_0000;
/// `-FLT_MAX`, the invalid marker; a quiet and a signalling NaN.
const LOWEST: u32 = 0xff7f_ffff;
const NAN: u32 = 0x7fc0_0000;
const SNAN: u32 = 0x7f80_0001;

/// The exe's data the interpolator reads: the default quaternion, the invalid time and the class
/// RTTI.
const DEFAULT_QUATERNION: u32 = 0x011f_4208;
const INVALID_FLOAT: u32 = 0x0109_696c;
const RTTI: u32 = 0x011f_4064;
/// The child interpolator's vtable and the slots the code calls: the quaternion support test
/// (+0xac) and the quaternion update (+0x98).
const CHILD_VTABLE: u32 = 0x7400_0000;
const SLOT_UPDATE: u32 = 0x98;
const SLOT_SUPPORTED: u32 = 0xac;
/// `_CIsqrt` (typed in the C runtime family, which these tests leave out: it goes by address to
/// the stand-in on both sides).
const SQRT: u32 = 0x00ec_6040;

fn slot(offset: u32) -> u32 {
    0x7500_0000 + offset
}

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn ret_f(st0: f64) -> Ret {
    Ret {
        st0,
        ..Ret::default()
    }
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

fn inputs(parts: &[&[Input]]) -> Vec<Input> {
    parts.iter().flat_map(|p| p.iter().copied()).collect()
}

/// Eight floats swept along by the float sweep, plain in the ordinary cases.
const SWEPT8: [Input; 8] = [
    Input::F32Swept(0x3f9d_70a4),
    Input::F32Swept(0xbf40_0000),
    Input::F32Swept(THIRD),
    Input::F32Swept(0x4049_0fdb),
    Input::F32Swept(0xbe4c_cccd),
    Input::F32Swept(0x3f35_04f3),
    Input::F32Swept(HALF),
    Input::F32Swept(MINUS_ONE),
];

/// Four quaternion words for the child of item `shift`, from the eight floats at `f`, wrapping.
fn quat_at(case: &Case, f: usize, shift: usize) -> [u32; 4] {
    std::array::from_fn(|k| case.f32(f + (shift + k) % 8).to_bits())
}

/// The exe's data.
fn world(e: &mut Engine) {
    e.map(LOG, 0x4000);
    for page in [0x0109_6000, 0x0109_8000, 0x011f_4000] {
        e.map(page, 0x1000);
    }
    e.mem.set_u32(INVALID_FLOAT, LOWEST);
    words(e, DEFAULT_QUATERNION, &[ONE, 0, 0, 0]);
    e.mem.set_u32(RTTI, 0x0109_a000);
}

/// The quaternion update stand-in (slot +0x98): when the child's answer word (+4) has a set low
/// byte it writes the child's quaternion (+8) to the value (its fourth word), and answers that
/// word.
fn child_update(e: &mut Engine, a: &[u32]) -> Ret {
    let ok = e.mem.u32(a[0] + 4);
    if ok & 0xff != 0 {
        for i in 0..4 {
            let v = e.mem.u32(a[0] + 8 + 4 * i);
            e.mem.set_u32(a[3] + 4 * i, v);
        }
    }
    ret(ok)
}

/// The quaternion support stand-in (slot +0xac): the child's answer word.
fn child_supported(e: &mut Engine, a: &[u32]) -> Ret {
    ret(e.mem.u32(a[0] + 4))
}

/// A child interpolator (0x20 bytes): its vtable, its answer word (+4) and its quaternion (+8).
fn child(e: &mut Engine, quaternion: [u32; 4], ok: u32) -> u32 {
    let object = e.mem.alloc(0x20);
    e.mem.set_u32(object, CHILD_VTABLE);
    e.mem.set_u32(object + 4, ok);
    words(e, object + 8, &quaternion);
    object
}

/// The world and the stand-ins.
fn stand_ins(e: &mut Engine) {
    world(e);
    let slots: Vec<u32> = (0..VT_SLOTS / 4).map(|i| slot(4 * i)).collect();
    e.put_vtable(CHILD_VTABLE, &slots);
    e.register(slot(SLOT_UPDATE), child_update);
    e.register(slot(SLOT_SUPPORTED), child_supported);
    // The square root (its double argument in two words, the result in ST0).
    e.register(SQRT, |_, a| {
        let x = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
        ret_f(x.sqrt())
    });
}

/// A blend interpolator (0x40 bytes): the flags, array size and interpolator count; items of
/// `kinds` (a nibble each: none, gives, gives nothing, gives a non-zero answer), weights (two bits
/// each: 0.5, 0, -0.25, NaN) and update times (a bit each: 0.5 or -FLT_MAX), each item's child
/// quaternion from the case's floats at `f`.
fn blend_object(e: &mut Engine, case: &Case, setup: [u32; 6], f: usize) -> u32 {
    let [flags, size, count, kinds, weights, times] = setup;
    let b = block(e, 0x40, &[0x5555_5555; 16]);
    e.mem.set_u8(b + 0xc, flags as u8);
    e.mem.set_u8(b + 0xd, size as u8);
    e.mem.set_u8(b + 0xe, count as u8);
    let items = e.mem.alloc(4 * 0x18);
    for i in 0..4u32 {
        let item = items + 0x18 * i;
        let kind = (kinds >> (4 * i)) & 0xf;
        let interpolator = match kind {
            0 => 0,
            1 => child(e, quat_at(case, f, i as usize), 1),
            2 => child(e, quat_at(case, f, i as usize), 0),
            _ => child(e, quat_at(case, f, i as usize), 0x100),
        };
        let weight = [HALF, 0, MINUS_ONE, NAN][((weights >> (2 * i)) & 3) as usize];
        let time = if (times >> i) & 1 != 0 { LOWEST } else { HALF };
        words(e, item, &[interpolator, 0x7777_7777, weight, 0, 0, time]);
    }
    e.mem.set_u32(b + 0x14, items);
    b
}

/// Item kinds (a nibble each), weights (two bits each) and update times (a bit each).
const KINDS: &[u32] = &[0x1111, 0x0213, 0x4120, 0x2222, 0x0001, 0x3331];
const WEIGHTS: &[u32] = &[0x55, 0x00, 0x1b, 0xe4, 0x33, 0xc0];
const TIMES: &[u32] = &[0, 0b0100, 0b1111];

/// What every test adds: the animation family (its typed calls' direct branches), the call budget
/// and the float sweep.
trait Qb {
    fn qb(self) -> Diff;
}

impl Qb for Diff {
    fn qb(self) -> Diff {
        self.goes_by_address(&[0x00a3_8560, 0x00a5_55c0, 0x00a5_56b0])
            .max_calls(MAX_CALLS)
            .float_sweep(FLOAT_SWEEP)
    }
}

#[test]
fn quat_blend_interpolator_is_correct_type() {
    // The (unread) blend; the child's answer.
    Diff::new(entry!(
        0x00a5_5450,
        quat_blend::interpolator_is_correct_type(Ptr, u32) -> bool
    ))
    .qb()
    .inputs(&[Input::Of(&[0, 0x1000]), Input::Of(&[0, 1, 0x100])])
    .setup(|e, c| {
        stand_ins(e);
        let interpolator = child(e, [0; 4], c.word(1));
        vec![c.word(0), interpolator]
    })
    .run()
    .assert_same();
}

#[test]
fn quat_blend_create() {
    // The allocator's answer: a block, or null.
    Diff::new(entry!(0x00a55470, quat_blend::create() -> Ptr))
        .qb()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            stand_ins(e);
            e.mem.set_u32(LOG, c.word(0));
            e.register(0x00aa_13e0, |e, a| {
                if e.mem.u32(LOG) != 0 {
                    return ret(0);
                }
                ret(e.mem.alloc(a[0]))
            });
            // The constructor writes junk the default quaternion must replace.
            e.register(0x00a3_6890, |e, a| {
                for i in 0..4 {
                    e.mem.set_u32(a[0] + 0x30 + 4 * i, 0xdead_beef);
                }
                Ret::default()
            });
            vec![]
        })
        .goes_by_address(&[0x00aa_13e0])
        .run()
        .assert_same();
}

#[test]
fn quat_blend_load_binary() {
    // The quaternion's four floats (the stream's words).
    Diff::new(entry!(0x00a554c0, quat_blend::load_binary(Ptr, Ptr)))
        .qb()
        .inputs(&[Input::F32, Input::F32, Input::F32, Input::F32])
        .setup(|e, c| {
            stand_ins(e);
            e.register(0x00a3_7980, |_, _| Ret::default());
            e.register(0x00a6_9800, |e, a| {
                for i in 0..4 {
                    let w = e.mem.u32(a[1] + 4 * i);
                    e.mem.set_u32(a[0] + 4 * i, w);
                }
                Ret::default()
            });
            let this = block(e, 0x40, &[0x5555_5555; 16]);
            let stream = block(
                e,
                0x20,
                &[
                    c.f32(0).to_bits(),
                    c.f32(1).to_bits(),
                    c.f32(2).to_bits(),
                    c.f32(3).to_bits(),
                    0x7777_7777,
                    0x7777_7777,
                    0x7777_7777,
                    0x7777_7777,
                ],
            );
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn quat_blend_save_binary() {
    // The quaternion's four floats.
    Diff::new(entry!(0x00a554e0, quat_blend::save_binary(Ptr, Ptr)))
        .qb()
        .inputs(&[Input::F32, Input::F32, Input::F32, Input::F32])
        .setup(|e, c| {
            stand_ins(e);
            e.register(0x00a3_7ec0, |_, _| Ret::default());
            e.register(0x00a6_e4a0, |e, a| {
                for i in 0..4 {
                    let w = e.mem.u32(a[0] + 4 * i);
                    e.mem.set_u32(a[1] + 4 * i, w);
                }
                Ret::default()
            });
            let this = block(e, 0x40, &[0x5555_5555; 16]);
            words(
                e,
                this + 0x30,
                &[
                    c.f32(0).to_bits(),
                    c.f32(1).to_bits(),
                    c.f32(2).to_bits(),
                    c.f32(3).to_bits(),
                ],
            );
            let stream = block(e, 0x20, &[0x7777_7777; 8]);
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn quat_blend_create_clone() {
    // The allocator's answer (a block, or null); the cloning word; the quaternion.
    Diff::new(entry!(
        0x00a55510,
        quat_blend::create_clone(Ptr, u32) -> Ptr
    ))
    .qb()
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Word,
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
    ])
    .setup(|e, c| {
        stand_ins(e);
        // The clone's writes when the allocation fails reach the null page, as in the exe.
        e.map(0, 0x1000);
        e.mem.set_u32(LOG, c.word(0));
        e.register(0x00aa_13e0, |e, a| {
            if e.mem.u32(LOG) != 0 {
                return ret(0);
            }
            ret(e.mem.alloc(a[0]))
        });
        e.register(0x00a3_6890, |_, _| Ret::default());
        e.register(0x00a3_7510, |e, a| {
            e.mem.set_u32(a[1] + 0x10, 0xabcdef);
            Ret::default()
        });
        let this = block(e, 0x40, &[0x5555_5555; 16]);
        words(
            e,
            this + 0x30,
            &[
                c.f32(2).to_bits(),
                c.f32(3).to_bits(),
                c.f32(4).to_bits(),
                c.f32(5).to_bits(),
            ],
        );
        vec![this, c.word(1)]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn quat_blend_is_equal() {
    // The base class's answer; whether the quaternions match; two floats.
    Diff::new(entry!(0x00a55590, quat_blend::is_equal(Ptr, Ptr) -> bool))
        .qb()
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::F32,
            Input::F32,
        ])
        .setup(|e, c| {
            stand_ins(e);
            e.register(0x00a3_6fd0, |e, a| ret(e.mem.u32(a[0] + 8)));
            e.register(0x0064_a290, |e, a| {
                let differs = (0..4).any(|i| e.mem.u32(a[0] + 4 * i) != e.mem.u32(a[1] + 4 * i));
                ret(u32::from(differs))
            });
            let this = block(e, 0x40, &[0x5555_5555; 16]);
            let other = block(e, 0x40, &[0x5555_5555; 16]);
            e.mem.set_u32(this + 8, c.word(0));
            for i in 0..4 {
                let w = if i % 2 == 0 {
                    c.f32(2).to_bits()
                } else {
                    c.f32(3).to_bits()
                };
                e.mem.set_u32(this + 0x30 + 4 * i, w);
                let o = if c.word(1) == 1 { w } else { w ^ 1 };
                e.mem.set_u32(other + 0x30 + 4 * i, o);
            }
            vec![this, other]
        })
        .run()
        .assert_same();
}

#[test]
fn quat_blend_store_single_value() {
    // The flags (manager controlled); the child's answer; its time (the invalid marker, NaNs);
    // the time; the quaternion.
    Diff::new(entry!(
        0x00a5_55c0,
        quat_blend::store_single_value(Ptr, f32, u32, Ptr) -> bool
    ))
    .qb()
    .inputs(&inputs(&[
        &[
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 0x100]),
            Input::Of(&[HALF, LOWEST, NAN, SNAN]),
            Input::F32,
        ],
        &SWEPT8[..4],
    ]))
    .max_cases(600)
    .setup(|e, c| {
        stand_ins(e);
        let this = block(e, 0x40, &[0x5555_5555; 16]);
        e.mem.set_u8(this + 0xc, c.word(0) as u8);
        e.mem.set_u32(this + 0x20, c.word(2));
        let interpolator = child(
            e,
            [
                c.f32(4).to_bits(),
                c.f32(5).to_bits(),
                c.f32(6).to_bits(),
                c.f32(7).to_bits(),
            ],
            c.word(1),
        );
        e.mem.set_u32(this + 0x18, interpolator);
        let target = block(e, 0x10, &[0x7777_7777; 4]);
        let value = block(e, 0x10, &[0x6666_6666; 4]);
        vec![this, c.f32(3).to_bits(), target, value]
    })
    .run()
    .assert_same();
}

#[test]
fn quat_blend_blend_values() {
    // The items' kinds, weights and times; the flags; the array size; the time; the quaternions.
    Diff::new(entry!(
        0x00a5_56b0,
        quat_blend::blend_values(Ptr, f32, u32, Ptr) -> bool
    ))
    .qb()
    // The normalisation's square root, in the direct run, is the C runtime family's, not named
    // here: it goes by address to the stand-in in both runs.
    .goes_by_address(&[SQRT])
    .inputs(&inputs(&[
        &[
            Input::Of(KINDS),
            Input::Of(WEIGHTS),
            Input::Of(TIMES),
            Input::Of(&[0, 1]),
            Input::Of(&[4, 2, 0]),
            Input::Of(&[HALF, LOWEST, ONE]),
        ],
        &SWEPT8,
    ]))
    .max_cases(800)
    .setup(|e, c| {
        stand_ins(e);
        let b = blend_object(
            e,
            c,
            [c.word(3), c.word(4), 2, c.word(0), c.word(1), c.word(2)],
            6,
        );
        let target = block(e, 0x10, &[0x7777_7777; 4]);
        let out = block(e, 0x10, &[0x6666_6666; 4]);
        vec![b, c.word(5), target, out]
    })
    .run()
    .assert_same();
}

#[test]
fn quat_blend_update() {
    // The count (none, one, several); the flags; the single's answer; its time; the time; the
    // items' quaternions.
    Diff::new(entry!(
        0x00a5_5920,
        quat_blend::update(Ptr, f32, u32, Ptr) -> bool
    ))
    .qb()
    .translation_calls_plainly(&[0x00a5_55c0, 0x00a5_56b0])
    // Until quat_blend's entries are registered in animation/mod.rs, these typed calls have no
    // family member to run directly in the direct run.
    .goes_by_address(&[0x00a5_55c0, 0x00a5_56b0, SQRT])
    .inputs(&inputs(&[
        &[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 0x100]),
            Input::Of(&[HALF, LOWEST, NAN]),
            Input::Of(&[HALF, LOWEST, ONE]),
        ],
        &SWEPT8,
    ]))
    .max_cases(800)
    .setup(|e, c| {
        stand_ins(e);
        let b = blend_object(e, c, [c.word(1), 4, c.word(0), 0x1111, 0x55, 0], 5);
        let single = child(e, quat_at(c, 5, 0), c.word(2));
        e.mem.set_u32(b + 0x18, single);
        e.mem.set_u32(b + 0x20, c.word(3));
        let target = block(e, 0x10, &[0x7777_7777; 4]);
        let out = block(e, 0x10, &[0x6666_6666; 4]);
        vec![b, c.word(4), target, out]
    })
    .run()
    .assert_same();
}

#[test]
fn quat_blend_get_viewer_strings() {
    // The strings array's size, capacity and step; the quaternion.
    Diff::new(entry!(
        0x00a5_5980,
        quat_blend::get_viewer_strings(Ptr, Ptr)
    ))
    .qb()
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 4, 0xffff]),
        Input::Of(&[0, 2]),
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
    ])
    .setup(|e, c| {
        stand_ins(e);
        e.register(0x00a3_8080, |_, _| Ret::default());
        e.register(0x00a7_d330, |_, a| ret(a[0]));
        e.register(0x00a6_e190, |_, a| ret(a[1]));
        e.register(0x0096_ad30, |_, _| Ret::default());
        e.register(0x0096_ae90, |e, a| {
            let size = e.mem.u16(a[0] + 0xa);
            e.mem.set_u16(a[0] + 0xa, size + 1);
            Ret::default()
        });
        let this = block(e, 0x40, &[0x5555_5555; 16]);
        words(
            e,
            this + 0x30,
            &[
                c.f32(3).to_bits(),
                c.f32(4).to_bits(),
                c.f32(5).to_bits(),
                c.f32(6).to_bits(),
            ],
        );
        let strings = block(e, 0x20, &[0x7777_7777; 8]);
        e.mem.set_u16(strings + 8, (c.word(1) & 0xffff) as u16);
        e.mem.set_u16(strings + 0xa, c.word(0) as u16 * 2);
        e.mem.set_u16(strings + 0xe, c.word(2) as u16);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
