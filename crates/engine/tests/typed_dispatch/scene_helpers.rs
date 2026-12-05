//! Batch 10 of the scene lane: the matrix and vector maths (`engine_typed::scene::maths`), the shared
//! helpers the render set-up, the culling walk and the update call (`engine_typed::scene::helpers`),
//! `NiObjectNET::GetExtraData` (`engine_typed::scene::extra`) and SpeedTree's leaves
//! (`engine_typed::scene::speedtree`), each against its translation.
//!
//! One world ([`helpers_world`]): the log, the pages of the constants these read (the singular
//! determinant, the player, the empty name, the discrete leaf flag, the extra data's lock), the
//! imports they call (the critical section and the interlocked count) and a logging vtable whose
//! allocator slot (+4) hands out a fresh block. Nothing else stands in: every callee runs, translated
//! on one side and typed on the other. The pathing family's point maths goes by address to its
//! translations ([`PATHING_CALLED`]), as in the dispatch file.

use super::*;
use engine_typed::scene::{extra, helpers, maths, speedtree};

/// The singular determinant (`01017cf8`, the float 1e-6 as a double), the player (`011dea3c`), the
/// empty name's handle (`0109b220`), the discrete leaf flag (`011f8b78`).
const SINGULAR: u32 = 0x0101_7cf8;
const PLAYER: u32 = 0x011d_ea3c;
const EMPTY_NAME: u32 = 0x0109_b220;
const DISCRETE_LEAF_FLAG: u32 = 0x011f_8b78;

/// The world: the pages, the imports, the vtable slots (each logs its slot and `this`; +4 allocates
/// `4 * n` bytes and answers them; +0x10 answers the object's word at +0x44, a node's owner).
pub(super) fn helpers_world(e: &mut Engine) {
    e.map(LOG, 0x4000);
    for page in [
        0x0101_2000,
        0x0101_7000,
        0x0101_a000,
        0x0109_b000,
        0x011c_1000,
        0x011d_e000,
        0x011f_4000,
        0x011f_8000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_u64(SINGULAR, f64::from(1e-6f32).to_bits());
    // The double -1 the discrete level's translation compares with (`0101a6b0`).
    e.mem.set_u64(0x0101_a6b0, (-1.0f64).to_bits());
    // The float -1 `GetLodLevel` starts from (`01012054`); the C runtime's data (`011c1xxx`) is mapped for
    // `fabs`'s error path.
    e.mem.set_u32(0x0101_2054, MINUS_ONE);
    // The C runtime's thread data (the float routines' error path), as the dispatch file has it.
    e.register(0x00ed_1165, |_, _| ret(0));
    e.mem.set_u32(EMPTY_NAME, 0x0bad_0000);
    // `InterlockedIncrement`, `InterlockedDecrement`; `EnterCriticalSection`, `LeaveCriticalSection`.
    e.register(0x00fd_f1c0, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    e.register(0x00fd_f1c4, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    e.register(0x00fd_f05c, |e, a| {
        log(e, 0xf05c, a[0]);
        ret(0)
    });
    e.register(0x00fd_f100, |e, a| {
        log(e, 0xf100, a[0]);
        ret(0)
    });
    for s in (0..0x440).step_by(4) {
        e.register(VT_FN + s, any_slot);
    }
    // Slot +4: an array's allocator (with a count) or a counted object's `DeleteThis` (without).
    e.register(VT_FN + 4, |e, a| {
        log(e, 4, a[0]);
        match a.get(1) {
            Some(&n) => {
                log(e, 0x8004, n);
                ret(e.mem.alloc(4 * n.clamp(1, 0x1000)))
            }
            None => ret(0),
        }
    });
    e.register(VT_FN + 0x10, |e, a| {
        log(e, 0x10, a[0]);
        ret(e.mem.u32(a[0] + 0x44))
    });
}

/// What every comparison here names: the scene family with the families it calls, the pathing
/// family's maths by address.
pub(super) trait Helpers {
    fn helpers(self) -> Diff;
}

impl Helpers for Diff {
    fn helpers(self) -> Diff {
        self.family(&engine_typed::scene::SCENE)
            .family(&dispatch::DISPATCH)
            .family(&leaf::LEAVES)
            .goes_by_address(PATHING_CALLED)
            .max_calls(MAX_CALLS)
            .float_sweep(FLOAT_SWEEP)
    }
}

// ---- The maths ----

/// A matrix by the case's choice (word 3) from its floats `a` (0), `x` (1), `y` (2): 0 a general
/// one, rows (a, x, y), (y, a, x), (x, y, a); 1 a singular one (its first two rows equal); 2 the
/// general one inverted into itself; 3 the diagonal (0.25, 1, 1) against a limit of 0.25 (the
/// determinant equal to it); 4 the diagonal (a, 1, 1) against that limit. Returns `this` and `out`.
fn matrix_words(e: &mut Engine, case: &Case) -> Vec<u32> {
    helpers_world(e);
    let (a, x, y) = (bits(case, 0), bits(case, 1), bits(case, 2));
    let rows = match case.word(3) {
        1 => [a, x, y, a, x, y, x, y, a],
        3 => [0x3e80_0000, 0, 0, 0, ONE, 0, 0, 0, ONE],
        4 => [a, 0, 0, 0, ONE, 0, 0, 0, ONE],
        _ => [a, x, y, y, a, x, x, y, a],
    };
    if case.word(3) >= 3 {
        e.mem.set_u64(SINGULAR, 0.25f64.to_bits());
    }
    let m = block(e, 0x24, &rows);
    let out = if case.word(3) == 2 {
        m
    } else {
        block(e, 0x24, &[0x7f80_0001; 9])
    };
    vec![m, out]
}

const MATRIX_INPUTS: [Input; 4] = [
    Input::F32,
    Input::F32Swept(HALF),
    Input::F32Swept(TWO),
    Input::Of(&[0, 1, 2, 3, 4]),
];

#[test]
fn maths_inverse_into() {
    Diff::new(entry!(
        0x004b_46a0,
        maths::inverse_into(Ptr<_>, Ptr<_>) -> bool
    ))
    .helpers()
    .family(&engine_typed::animation::ANIMATION)
    .inputs(&MATRIX_INPUTS)
    .setup(matrix_words)
    .run()
    .assert_same();
}

#[test]
fn maths_inverse() {
    // Done in place: the zeroing's column setter (004b4660) and the local's empty
    // constructor (006815c0).
    Diff::new(entry!(
        0x004b_45b0,
        maths::inverse(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .helpers()
    .family(&engine_typed::animation::ANIMATION)
    .ignore_calls(&[0x004b_4660, 0x0068_15c0])
    .inputs(&MATRIX_INPUTS)
    .setup(matrix_words)
    .run()
    .assert_same();
}

#[test]
fn maths_zero() {
    Diff::new(entry!(0x004b_4600, maths::zero(Ptr<_>)))
        .helpers()
        .ignore_calls(&[0x004b_4660])
        .inputs(&[Input::Word])
        .setup(|e, case| {
            helpers_world(e);
            vec![block(e, 0x24, &[case.word(0); 9])]
        })
        .run()
        .assert_same();
}

#[test]
fn maths_row_times() {
    // The vector's floats (any, then swept) times a matrix of swept floats; `out` the vector itself.
    Diff::new(entry!(
        0x004b_3ae0,
        maths::row_times(Ptr<_>, Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .helpers()
    .inputs(&[
        Input::F32,
        Input::F32Swept(ONE),
        Input::F32Swept(MINUS_ONE),
        Input::F32Swept(THIRD),
        Input::Flag,
    ])
    .setup(|e, case| {
        helpers_world(e);
        let v = point(e, case, 0);
        let k = bits(case, 3);
        let m = block(e, 0x24, &[k, HALF, TWO, MINUS_ONE, k, THIRD, ONE, TWO, k]);
        let out = if case.word(4) == 1 {
            v
        } else {
            e.mem.alloc(12)
        };
        vec![out, v, m]
    })
    .run()
    .assert_same();
}

#[test]
fn maths_lerp() {
    // `a` any float; `t1` equal to `t0` or not (a zero denominator), the others swept.
    Diff::new(entry!(
        0x004b_3ab0,
        maths::lerp(f32, f32, f32, f32, f32) -> f32
    ))
    .helpers()
    .inputs(&[
        Input::F32,
        Input::F32Swept(TWO),
        Input::F32Swept(0),
        Input::Of(&[ONE, 0]),
        Input::F32Swept(HALF),
    ])
    .run()
    .assert_same();
}

/// Points and a radius: the vector (3, 4, 0) against 5 (equal squares), or the case's floats.
fn radius_words(e: &mut Engine, case: &Case, two_points: bool) -> Vec<u32> {
    helpers_world(e);
    let exact = case.word(3) == 1;
    let v = if exact {
        block(e, 12, &[0x4040_0000, 0x4080_0000, 0])
    } else {
        point(e, case, 0)
    };
    let radius = if exact { 0x40a0_0000 } else { bits(case, 4) };
    if two_points {
        let origin = block(e, 12, &[0, 0, 0]);
        vec![v, origin, radius]
    } else {
        vec![v, radius]
    }
}

const RADIUS_INPUTS: [Input; 5] = [
    Input::F32,
    Input::F32Swept(ONE),
    Input::F32Swept(TWO),
    Input::Flag,
    Input::F32,
];

#[test]
fn maths_distance_against() {
    Diff::new(entry!(
        0x004b_5440,
        maths::distance_against(Ptr<_>, Ptr<_>, f32) -> i32
    ))
    .helpers()
    .inputs(&RADIUS_INPUTS)
    .setup(|e, case| radius_words(e, case, true))
    .run()
    .assert_same();
}

#[test]
fn maths_length_against() {
    Diff::new(entry!(
        0x004b_5470,
        maths::length_against(Ptr<_>, f32) -> i32
    ))
    .helpers()
    .inputs(&RADIUS_INPUTS)
    .setup(|e, case| radius_words(e, case, false))
    .run()
    .assert_same();
}

#[test]
fn maths_map_first() {
    // Bucket counts 0, 1 and 4; the first non-empty bucket 0, 2 or none.
    Diff::new(entry!(0x004b_9ba0, maths::map_first(Ptr<_>) -> u32))
        .helpers()
        .inputs(&[Input::Of(&[4, 0, 1]), Input::Of(&[0, 2, 9])])
        .setup(|e, case| {
            helpers_world(e);
            let mut buckets = [0u32; 4];
            if let Some(b) = buckets.get_mut(case.word(1) as usize) {
                *b = 0x1234_5678;
            }
            buckets[3] = 0x0abc_0000;
            let table = block(e, 0x10, &buckets);
            vec![block(e, 0xc, &[0, case.word(0), table])]
        })
        .run()
        .assert_same();
}

// ---- The helpers ----

/// A counted object (+4 its count, the logging vtable): `count` references.
pub(super) fn counted(e: &mut Engine, count: u32) -> u32 {
    let o = object(e, 0x48);
    e.mem.set_u32(o + 4, count);
    o
}

#[test]
fn helpers_getters() {
    // The one-word getters over a block of the case's word.
    let check = |d: Diff| {
        d.helpers().inputs(&[Input::Word]).setup(|e, case| {
            helpers_world(e);
            vec![block(e, 0x200, &[case.word(0); 0x80])]
        })
    };
    Diff::new(entry!(0x0076_b610, helpers::word_8_is_zero(Ptr<_>) -> bool))
        .then_helpers(check)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_9bf0, helpers::word_at_ac(Ptr<_>) -> u32))
        .then_helpers(check)
        .run()
        .assert_same();
    Diff::new(entry!(0x00a7_b850, helpers::tri_list(Ptr<_>) -> u32))
        .then_helpers(check)
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_8b90, helpers::array_is_full(Ptr<_>) -> bool))
        .then_helpers(check)
        .run()
        .assert_same();
    Diff::new(entry!(0x0056_c7f0, helpers::held_at_2c(Ptr<_>) -> u32))
        .then_helpers(check)
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_6e70, helpers::held_at_13c(Ptr<_>) -> u32))
        .then_helpers(check)
        .run()
        .assert_same();
}

/// Passes a comparison through `f`.
trait ThenHelpers {
    fn then_helpers(self, f: impl FnOnce(Diff) -> Diff) -> Diff;
}

impl ThenHelpers for Diff {
    fn then_helpers(self, f: impl FnOnce(Diff) -> Diff) -> Diff {
        f(self)
    }
}

#[test]
fn helpers_rtti_and_nothing() {
    Diff::new(entry!(0x00a7_b860, helpers::tri_shape_data_rtti() -> Ptr<_>))
        .helpers()
        .setup(|e, _| {
            helpers_world(e);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a8_9af0, helpers::nothing(Ptr<_>, u32)))
        .helpers()
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, case| {
            helpers_world(e);
            case.words()
        })
        .run()
        .assert_same();
}

#[test]
fn helpers_pointer_copy() {
    // The other's object none, counted once or with a count about to wrap.
    Diff::new(entry!(
        0x0055_9a40,
        helpers::pointer_copy(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .helpers()
    .inputs(&[Input::Of(&[1, 0, u32::MAX])])
    .setup(|e, case| {
        helpers_world(e);
        let object = if case.word(0) == 0 {
            0
        } else {
            counted(e, case.word(0))
        };
        let other = block(e, 4, &[object]);
        vec![block(e, 4, &[0x5555_5555]), other]
    })
    .run()
    .assert_same();
}

#[test]
fn helpers_pointer_assign() {
    // The held object: none, the one assigned, or another (its last reference, so it deletes itself
    // through slot +4, or not); the one assigned: none or an object.
    Diff::new(entry!(
        0x0066_b0d0,
        helpers::pointer_assign(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .helpers()
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, case| {
        helpers_world(e);
        let new = if case.word(1) == 1 { counted(e, 2) } else { 0 };
        let held = match case.word(0) {
            1 => new,
            2 => counted(e, 1),
            3 => counted(e, 5),
            _ => 0,
        };
        vec![block(e, 4, &[held]), new]
    })
    .run()
    .assert_same();
}

#[test]
fn helpers_blend_interpolator_at() {
    // One interpolator at index 1 or several items; the index asked for 0, 1, 2 or a word's low byte.
    Diff::new(entry!(
        0x0049_5d50,
        helpers::blend_interpolator_at(Ptr<_>, u8) -> Ptr<_>
    ))
    .helpers()
    .inputs(&[Input::Of(&[1, 0, 2]), Input::Of(&[1, 0, 2, 0x101])])
    .setup(|e, case| {
        helpers_world(e);
        let items = e.mem.alloc(0x18 * 3);
        for i in 0..3 {
            e.mem.set_u32(items + 0x18 * i, 0x0a00_0000 + i);
        }
        let b = e.mem.alloc(0x20);
        e.mem.set_u8(b + 0xe, case.word(0) as u8);
        e.mem.set_u8(b + 0xf, 1);
        e.mem.set_u32(b + 0x14, items);
        e.mem.set_u32(b + 0x18, 0x0b00_0000);
        vec![b, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn helpers_array() {
    // The count and capacity: below it, full without a buffer, full with one (moved by the extra
    // data family's reallocation), and the next capacity at the doubling's edge.
    let check = |d: Diff| {
        d.helpers()
            .family(&engine_typed::extra_data::EXTRA_DATA)
            .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
            .setup(|e, case| {
                helpers_world(e);
                let (count, capacity) = match case.word(0) {
                    1 => (0, 0),
                    2 => (2, 2),
                    3 => (0x400, 0x400),
                    4 => (0x401, 0x401),
                    _ => (1, 4),
                };
                let a = object(e, 0x10);
                let buffer = if capacity == 0 {
                    0
                } else {
                    let b = e.mem.alloc(4 * capacity);
                    words(e, b, &[0x11, 0x22]);
                    b
                };
                words(e, a + 4, &[buffer, count, capacity]);
                vec![a]
            })
    };
    Diff::new(entry!(0x0076_1540, helpers::array_add_slot(Ptr<_>) -> u32))
        .then_helpers(check)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009a_3910,
        helpers::array_next_capacity(Ptr<_>) -> u32
    ))
    .then_helpers(check)
    .run()
    .assert_same();
}

#[test]
fn helpers_heap_context() {
    // The running thread's context word, the scope's value and its mode's byte.
    Diff::new(entry!(0x0040_4f50, helpers::heap_context() -> u32))
        .helpers()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            helpers_world(e);
            let block = e.tls();
            e.mem.set_u32(block + 0x2b4, case.word(0));
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_4f30, helpers::set_heap_context(u32)))
        .helpers()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            helpers_world(e);
            e.tls();
            case.words()
        })
        .run()
        .assert_same();
}

/// A scope (its kept word marked), the thread's context set, the value and the mode's word.
fn scope_words(e: &mut Engine, case: &Case) -> Vec<u32> {
    helpers_world(e);
    let block = e.tls();
    e.mem.set_u32(block + 0x2b4, 0x77);
    let scope = block_of(e, case.word(0));
    vec![scope, case.word(0), case.word(1), 0x0106_6a30, 0x223]
}

fn block_of(e: &mut Engine, word: u32) -> u32 {
    block(e, 4, &[word])
}

#[test]
fn helpers_scope() {
    let inputs = [Input::Word, Input::Of(&[1, 0, 2, 0x101])];
    Diff::new(entry!(
        0x0040_4eb0,
        helpers::scope_enter(Ptr<_>, u32, u8, u32, u32) -> Ptr<_>
    ))
    .helpers()
    .inputs(&inputs)
    .setup(scope_words)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0040_4f00,
        helpers::scope_start(Ptr<_>, u32, u8, u32, u32)
    ))
    .helpers()
    .inputs(&inputs)
    .setup(scope_words)
    .run()
    .assert_same();
    Diff::new(entry!(0x0040_4ee0, helpers::scope_leave(Ptr<_>)))
        .helpers()
        .inputs(&inputs)
        .setup(|e, case| scope_words(e, case)[..1].to_vec())
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_4f70, helpers::scope_restore(Ptr<_>)))
        .helpers()
        .inputs(&inputs)
        .setup(|e, case| scope_words(e, case)[..1].to_vec())
        .run()
        .assert_same();
}

#[test]
fn helpers_rendered_texture() {
    // No texture object (the counted local), or one with textures at +0x30 (one null); index 0 to 2.
    Diff::new(entry!(
        0x004b_c320,
        helpers::rendered_texture(Ptr<_>, u32) -> u32
    ))
    .helpers()
    .family(&engine_typed::animation::ANIMATION)
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        helpers_world(e);
        let this = if case.word(0) == 1 {
            let t = object(e, 0x40);
            let texture = counted(e, 1);
            words(e, t + 0x30, &[texture, 0, texture]);
            t
        } else {
            0
        };
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

/// Three nodes up a chain (`n0`, its parent `n1` at +0x18, its parent `n2`), each node's owner its
/// word +0x44 (slot +0x10). By the case: which node has an owner with a reference (+0xcc), whether
/// the reference's base (+0x20) is of form type 0x29 (+4), whether the player's first-person root
/// (+0x694) is `n1`.
fn reference_words(e: &mut Engine, case: &Case) -> Vec<u32> {
    helpers_world(e);
    let n2 = object(e, 0x48);
    let n1 = object(e, 0x48);
    let n0 = object(e, 0x48);
    e.mem.set_u32(n0 + 0x18, n1);
    e.mem.set_u32(n1 + 0x18, n2);
    let nodes = [n0, n1, n2];
    let reference = |e: &mut Engine, kind: u32| {
        let base = block(e, 8, &[0, kind]);
        let r = block(e, 0x24, &[0; 9]);
        e.mem.set_u32(r + 0x20, base);
        let owner = block(e, 0xd0, &[]);
        e.mem.set_u32(owner + 0xcc, r);
        owner
    };
    let at = case.word(0);
    if let Some(&node) = nodes.get(at as usize) {
        let kind = if case.word(1) == 1 { 0x29 } else { 0x1b };
        let owner = reference(e, kind);
        e.mem.set_u32(node + 0x44, owner);
    }
    // An owner without a reference below it.
    let empty = block(e, 0xd0, &[]);
    if at != 0 {
        e.mem.set_u32(n0 + 0x44, empty);
    }
    // The base object's search further up finds the owner of `n2` when there is one.
    if case.word(1) == 1 && at == 0 {
        let owner = reference(e, 0x1b);
        e.mem.set_u32(n2 + 0x44, owner);
    }
    if case.word(2) == 1 {
        let player = e.mem.alloc(0x6a0);
        e.mem.set_u32(player + 0x694, n1);
        e.mem.set_u32(PLAYER, player);
    }
    vec![n0]
}

#[test]
fn helpers_reference_for_3d() {
    Diff::new(entry!(
        0x0056_f930,
        helpers::reference_for_3d(u32) -> u32
    ))
    .helpers()
    .family(&engine_typed::ai::AI)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag, Input::Flag])
    .setup(reference_words)
    .run()
    .assert_same();
}

// ---- NiObjectNET::GetExtraData ----

#[test]
fn extra_get_extra_data() {
    // Entries 0, 1, 2 or 5, their names' handles sorted by the signed difference (across
    // 0x80000000); the name asked: the empty one, each entry's, or one between or past them.
    const HANDLES: [u32; 5] = [
        0x9000_0000,
        0xf000_0000,
        0x1000_0000,
        0x4000_0000,
        0x7000_0000,
    ];
    Diff::new(entry!(
        0x00a5_bdd0,
        extra::get_extra_data(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .helpers()
    .family(&engine_typed::animation::ANIMATION)
    .inputs(&[
        Input::Of(&[5, 0, 1, 2]),
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
    ])
    .setup(|e, case| {
        helpers_world(e);
        let count = case.word(0);
        let entries: Vec<u32> = HANDLES[..count as usize]
            .iter()
            .map(|&h| block(e, 0xc, &[0, 0, h]))
            .collect();
        let array = block(e, 0x18, &entries);
        let o = object(e, 0x18);
        e.mem.set_u32(o + 0x10, array);
        e.mem.set_u16(o + 0x14, count as u16);
        let key = match case.word(1) {
            0 => 0x0bad_0000,
            6 => 0x2000_0000,
            7 => 0x8000_0000,
            i => HANDLES[(i - 1) as usize],
        };
        vec![o, block(e, 4, &[key])]
    })
    .run()
    .assert_same();
}

// ---- SpeedTree's leaves ----

/// A leaf geometry: its fields by the case's choice (word 0: 0 all there, 1 to 7 one of the seven
/// checks failing), the level count 2, the levels' 15 words marked.
fn leaf_geometry(e: &mut Engine, missing: u32) -> u32 {
    let g = e.mem.alloc(0x30);
    let levels = e.mem.alloc(0x44 * 2);
    for i in 0..0x22 {
        e.mem.set_u32(levels + 4 * i, 0x0100_0000 + i);
    }
    let first = block(e, 0x200, &[]);
    for i in 0..0x80 {
        e.mem.set_u32(first + 4 * i, 0x0200_0000 + i);
    }
    let vertexes = block(e, 4, &[first]);
    let fields = [
        (0x2cu32, levels),
        (0x10, vertexes),
        (0x24, 0x10),
        (0x20, 0x20),
        (4, 0x40),
        (0xc, 0x80),
    ];
    for (i, (at, value)) in (1u32..).zip(fields) {
        e.mem.set_u32(g + at, if missing == i { 0 } else { value });
    }
    e.mem.set_u16(g + 0x28, if missing == 7 { 0 } else { 2 });
    e.mem.set_u16(g + 8, 2);
    e.mem.set_u16(g + 0x1c, 1);
    let table = if missing == 8 { 0 } else { e.mem.alloc(0x100) };
    e.mem.set_u32(g + 0x18, table);
    g
}

#[test]
fn speedtree_leaf_lod_record() {
    Diff::new(entry!(
        0x00b2_8e40,
        speedtree::leaf_lod_record(Ptr<_>, Ptr<_>, u16, u32, u32, u32)
    ))
    .helpers()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
        Input::Of(&[1, 0, 2, 0x1_0001]),
    ])
    .setup(|e, case| {
        helpers_world(e);
        let g = leaf_geometry(e, case.word(0));
        let out = block(e, 0x3c, &[0x5555_5555; 15]);
        vec![g, out, case.word(1), 7, 8, 9]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_vertex_program_table() {
    // The table, the vertex pointers and their first entry there or not (choices 2, 8 and 9).
    let check = |d: Diff| {
        d.helpers()
            .family(&engine_typed::crt::CRT)
            .inputs(&[Input::Of(&[0, 2, 8, 9])])
    };
    Diff::new(entry!(
        0x00b2_7870,
        speedtree::vertex_program_table(Ptr<_>, Ptr<_>) -> u32
    ))
    .then_helpers(|d| {
        check(d).setup(|e, case| {
            helpers_world(e);
            let g = leaf_geometry(e, case.word(0).min(8));
            if case.word(0) == 9 {
                let vertexes = e.mem.u32(g + 0x10);
                e.mem.set_u32(vertexes, 0);
            }
            vec![g, block(e, 4, &[0x3333_3333])]
        })
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b0_8af0,
        speedtree::leaf_billboard_table(Ptr<_>, Ptr<_>) -> u32
    ))
    .then_helpers(|d| {
        check(d).setup(|e, case| {
            helpers_world(e);
            let g = leaf_geometry(e, case.word(0).min(8));
            if case.word(0) == 9 {
                let vertexes = e.mem.u32(g + 0x10);
                e.mem.set_u32(vertexes, 0);
            }
            let tree = block(e, 0xc, &[0, 0, g]);
            vec![tree, block(e, 4, &[0x3333_3333])]
        })
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_discrete_leaf_lod_level() {
    // The level (any float, or exactly -1: the tree's own, from its instance data or its engine);
    // the discrete flag; the leaf level count 0, 3 or 0x8000.
    Diff::new(entry!(
        0x00b0_8610,
        speedtree::discrete_leaf_lod_level(Ptr<_>, f32) -> u16
    ))
    .helpers()
    .inputs(&[
        Input::F32,
        Input::Of(&[0, 1, 2]),
        Input::Flag,
        Input::Of(&[3, 0, 0x8000]),
    ])
    .setup(|e, case| {
        helpers_world(e);
        let engine = e.mem.alloc(0xdc);
        e.mem.set_u32(engine + 0x14, HALF);
        e.mem.set_u32(engine + 0xd8, case.word(3) | 0x1234_0000);
        let data = block(e, 0x14, &[0, 0, 0, 0, THIRD]);
        let instance = if case.word(1) == 2 { data } else { 0 };
        let tree = block(e, 0x38, &[engine]);
        e.mem.set_u32(tree + 0x34, instance);
        e.mem.set_u8(DISCRETE_LEAF_FLAG, case.word(2) as u8);
        let lod = if case.word(1) == 0 {
            bits(case, 0)
        } else {
            MINUS_ONE
        };
        vec![tree, lod]
    })
    .run()
    .assert_same();
}

/// The bodies batch 10 answers in place or calls directly beyond the family's members, with their
/// sizes (Ghidra): `004b4660` (the column setter, in the zeroing),
/// `006815c0` (the empty point constructor, in `NiMatrix3::Inverse`), and the members' own.
const BATCH10_BODIES: &[(u32, u32)] = &[
    (0x004b_4660, 0x33),
    (0x0068_15c0, 0xe),
    (0x004b_46a0, 0x1d4),
    (0x004b_45b0, 0x46),
    (0x004b_4600, 0x5f),
    (0x004b_3ae0, 0xa7),
    (0x004b_3ab0, 0x27),
    (0x004b_5440, 0x2a),
    (0x004b_5470, 0x4e),
    (0x004b_9ba0, 0x4b),
    (0x0076_b610, 0x19),
    (0x004f_9bf0, 0x14),
    (0x0056_c7f0, 0x16),
    (0x004b_6e70, 0x19),
    (0x0055_9a40, 0x2c),
    (0x0066_b0d0, 0x46),
    (0x00a7_b850, 4),
    (0x00a7_b860, 6),
    (0x0049_5d50, 0x42),
    (0x00a8_9af0, 3),
    (0x0043_8b90, 0x1f),
    (0x009a_3910, 0x38),
    (0x0076_1540, 0x8d),
    (0x0040_4f50, 0x1a),
    (0x0040_4f30, 0x1d),
    (0x0040_4f00, 0x23),
    (0x0040_4eb0, 0x29),
    (0x0040_4f70, 0x19),
    (0x0040_4ee0, 0x13),
    (0x004b_c320, 0xad),
    (0x0056_f930, 0xcc),
    (0x00a5_bdd0, 0xb1),
    (0x00b0_8610, 0xde),
    (0x00b2_8e40, 0x85),
    (0x00b2_7870, 0x96),
    (0x00b0_8af0, 0x185),
];

/// None of batch 10's bodies, the in-place ones included, holds an extender's wrap or site or is
/// overridable (`all_wraps`, `all_sites`, `overridable.tsv`).
#[test]
fn helpers_bodies_are_not_wrapped() {
    use engine_core::extend::{all_sites, all_wraps};
    let wrapped: Vec<u32> = all_wraps().map(|w| w.addr).collect();
    let sites: Vec<u32> = all_sites().map(|s| s.addr).collect();
    let overridable: Vec<u32> = include_str!("../../../engine-core/data/overridable.tsv")
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .filter_map(|l| u32::from_str_radix(l.split('\t').next().unwrap_or_default(), 16).ok())
        .collect();
    for &(body, size) in BATCH10_BODIES {
        let inside = |x: u32| (body..body + size).contains(&x);
        assert!(!wrapped.iter().any(|&w| inside(w)), "{body:08x} is wrapped");
        assert!(!sites.iter().any(|&s| inside(s)), "{body:08x} holds a site");
        assert!(
            !overridable.iter().any(|&o| inside(o)),
            "{body:08x} is overridable"
        );
    }
}
