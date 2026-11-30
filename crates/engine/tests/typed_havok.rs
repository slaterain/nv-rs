//! The differential test of every typed function of the Havok family (`engine_typed::havok`) against
//! its translation. The world: the exe's constants these read (the sign masks, the unit vector, the
//! triangle's vertex tables, the collision filter's layer and part tables, the bodies' default
//! vectors), stand-in objects whose vtable slots log their words and answer from the object (a
//! stand-in at `o` answers the word at `o + 4`; a height field's height slot the float at `o + 4`
//! plus the grid x, its split slot the byte at `o + 8`, its box slot the eight words from `o +
//! 0x40`), and real objects that put the real function in a slot.
//!
//! The family's maths is SSE (`f32` lane by lane) and single x87 sums of two floats, the same on
//! every thread, so each comparison runs under both control words with the floats as they come,
//! except the sphere's box, whose translation sums through the x87 at the thread's precision: its
//! radius and tolerance are ordinary floats.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input, MAIN_THREAD, OTHER_THREADS};
use engine_typed::havok::{
    self, agents, bodies, filter, height_field, maths, motion, objects, shapes,
};
use std::cell::Cell;

const VT_FN: u32 = 0x00ff_2000;
const VT_SLOTS: u32 = 0x100;
const LOG: u32 = 0x0300_0000;
const MAX_CALLS: usize = 2_000;
const FLOAT_SWEEP: usize = 24;

const ONE: u32 = 0x3f80_0000;
const HALF: u32 = 0x3f00_0000;
const MINUS_ONE: u32 = 0xbf80_0000;
const NAN: u32 = 0x7fc0_0000;
const INF: u32 = 0x7f80_0000;
const SIGN: u32 = 0x8000_0000;

/// `__allshl`, `00624070` and its layer read `0043b4d0`: what `IsCollisionEnabled` does in place.
const FILTER_IN_PLACE: [u32; 3] = [0x00ec_7810, 0x0062_4070, 0x0043_b4d0];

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

fn log(e: &mut Engine, tag: u32, word: u32) {
    let n = e.mem.u32(LOG);
    if n >= 0x7f0 {
        return;
    }
    e.mem.set_u32(LOG + 4 + 8 * n, tag);
    e.mem.set_u32(LOG + 8 + 8 * n, word);
    e.mem.set_u32(LOG, n + 1);
}

fn bits(case: &Case, i: usize) -> u32 {
    case.f32(i).to_bits()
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

/// Any slot of a stand-in: logs `this` and its words, answers the word at `this + 4`.
fn any_slot(e: &mut Engine, a: &[u32]) -> Ret {
    let this = a.first().copied().unwrap_or(0);
    log(e, 0xffff, this);
    for w in a.iter().skip(1) {
        log(e, 0xfffe, *w);
    }
    ret(e.mem.u32(this + 4))
}

/// A height field's height slot (+0x34): the float at `this + 4` plus the grid x.
fn height_slot(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x34, a[1]);
    log(e, 0x35, a[2]);
    let base = f32::from_bits(e.mem.u32(a[0] + 4));
    ret_f(f64::from(base + a[1] as i32 as f32))
}

/// A height field's split slot (+0x38): the byte at `this + 8` to its word.
fn flip_slot(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x38, a[1]);
    let b = e.mem.u8(a[0] + 8);
    e.mem.set_u8(a[1], b);
    ret(a[1])
}

/// A height field's box slot (+0x1c, `(transform, tolerance, &aabb)`): the eight words from `this +
/// 0x40` to the box.
fn aabb_slot(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x1c, a[1]);
    log(e, 0x1d, a[2]);
    for k in 0..8 {
        let w = e.mem.u32(a[0] + 0x40 + 4 * k);
        e.mem.set_u32(a[3] + 4 * k, w);
    }
    ret(0)
}

/// A vtable of stand-in slots with `real` slots holding the given functions.
fn vtable(e: &mut Engine, real: &[(u32, u32)]) -> u32 {
    let vt = e.mem.alloc(VT_SLOTS);
    for slot in (0..VT_SLOTS).step_by(4) {
        e.mem.set_u32(vt + slot, VT_FN + slot);
    }
    for (slot, f) in real {
        e.mem.set_u32(vt + slot, *f);
    }
    vt
}

/// An object of `size` bytes with its own [`vtable`] and its words from +4.
fn object(e: &mut Engine, size: u32, real: &[(u32, u32)], w: &[u32]) -> u32 {
    let vt = vtable(e, real);
    let o = e.mem.alloc(size.max(4 + 4 * w.len() as u32));
    e.mem.set_u32(o, vt);
    words(e, o + 4, w);
    o
}

/// The layer table's (43 entries, then what follows) and the part table's words.
fn table_word(i: u32) -> u32 {
    (0x9e37_79b9u32.wrapping_mul(i + 1)).rotate_left(i % 13)
}

/// The exe's data these read and the stand-ins.
fn world(e: &mut Engine) {
    e.map(LOG, 0x4000);
    for page in [
        0x0101_1000,
        0x010c_4000,
        0x010c_7000,
        0x010c_8000,
        0x011b_3000,
        0x0126_7000,
        0x0126_8000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_u32(0x0101_1d78, 0);
    words(e, 0x010c_44d0, &[SIGN; 4]);
    words(e, 0x010c_7180, &[ONE, 0, 0, 0]);
    words(e, 0x010c_8770, &[SIGN, 0, SIGN, SIGN]);
    words(e, 0x010c_8780, &[0, SIGN, SIGN, SIGN]);
    // The triangle's vertex index (ids 0 to 5: the corners twice) and extrusion factor tables.
    words(e, 0x011b_3b4c, &[0, 1, 2, 0, 1, 2]);
    words(e, 0x011b_3b20, &[0, 0, 0, ONE, ONE, ONE]);
    // The layer table and the part table after it, and the words past them.
    for i in 0..0x120u32 {
        e.mem.set_u32(0x0126_7f20 + 4 * i, table_word(i));
    }
    // The bodies' default position and rotation.
    words(e, 0x0126_7e30, &[0, 0, 0, 0]);
    words(e, 0x0126_83b0, &[0, 0, 0, ONE]);
    for s in (0..VT_SLOTS).step_by(4) {
        e.register(VT_FN + s, any_slot);
    }
    e.register(VT_FN + 0x34, height_slot);
    e.register(VT_FN + 0x38, flip_slot);
    e.register(VT_FN + 0x1c, aabb_slot);
}

fn inputs(parts: &[&[Input]]) -> Vec<Input> {
    parts.iter().flat_map(|p| p.iter().copied()).collect()
}

/// What every test adds: the family, NaN payloads (the x87 copies quiet a signalling NaN, the SSE
/// maths picks NaN operands its own way), the call budget and the float sweep.
/// A set-up two functions share, as a step of the comparison's chain.
trait With {
    fn with(self, step: fn(Diff) -> Diff) -> Diff;
}

impl With for Diff {
    fn with(self, step: fn(Diff) -> Diff) -> Diff {
        step(self)
    }
}

trait Hk {
    fn hk(self) -> Diff;
}

impl Hk for Diff {
    fn hk(self) -> Diff {
        self.family(&havok::HAVOK)
            .allow_nan_payloads()
            .max_calls(MAX_CALLS)
            .float_sweep(FLOAT_SWEEP)
    }
}

/// Floats a test sweeps.
const SWEPT8: [Input; 8] = [
    Input::F32Swept(0x3f9d_70a4),
    Input::F32Swept(0xbf40_0000),
    Input::F32Swept(0x3eaa_aaab),
    Input::F32Swept(0x4049_0fdb),
    Input::F32Swept(0xbe4c_cccd),
    Input::F32Swept(0x3f35_04f3),
    Input::F32Swept(0xc120_0000),
    Input::F32Swept(0x3dcc_cccd),
];

/// The case's float `k` of the eight at `f` (wrapping round within them).
fn eight(case: &Case, f: usize, k: usize) -> u32 {
    bits(case, f + k % 8)
}

/// `n` words of the case's floats from the eight at `f`, starting `shift` places in.
fn floats(case: &Case, f: usize, shift: usize, n: usize) -> Vec<u32> {
    (0..n).map(|k| eight(case, f, shift + k)).collect()
}

// ---- The collision filter ----

/// Filter infos: layers 0x28 (with and without "no collision"), 8 and 0x1d with parts, linked parts
/// one apart and further, plain layers in two groups, no group, layers past the table and past 63.
const INFOS: &[u32] = &[
    0x0001_0028,
    0x0001_4028,
    0x0001_0308,
    0x0001_0408,
    0x0002_0308,
    0x0001_1f1d,
    0x0001_8305,
    0x0001_8405,
    0x0001_8705,
    0x0001_0005,
    0x0002_000c,
    0x0000_0005,
    0x0001_4005,
    0x0001_0030,
    0x0002_0045,
    0x0001_007f,
    0x0003_0000,
    0x0001_041d,
    0xffff_ffff,
    0x0001_0001,
];

#[test]
fn havok_is_collision_enabled() {
    Diff::new(entry!(
        0x00c8_4740,
        filter::is_collision_enabled(u32, u32) -> bool
    ))
    .hk()
    .ignore_calls(&FILTER_IN_PLACE)
    .inputs(&[Input::Of(INFOS), Input::Of(INFOS)])
    .max_cases(400)
    .setup(|e, c| {
        world(e);
        vec![c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

/// A collidable (0x20 bytes) whose filter info is `info`.
fn collidable(e: &mut Engine, info: u32) -> u32 {
    let c = block(e, 0x20, &[0x5555_5555; 8]);
    e.mem.set_u32(c + 0x1c, info);
    c
}

#[test]
fn havok_filter_collidables() {
    Diff::new(entry!(
        0x00c8_4880,
        filter::collidables(Ptr, Ptr, Ptr, Ptr) -> Ptr
    ))
    .hk()
    .ignore_calls(&FILTER_IN_PLACE)
    .inputs(&[Input::Of(INFOS), Input::Of(INFOS)])
    .max_cases(200)
    .setup(|e, c| {
        world(e);
        let out = block(e, 4, &[0x6666_6666]);
        let (a, b) = (collidable(e, c.word(0)), collidable(e, c.word(1)));
        vec![0x1234, out, a, b]
    })
    .run()
    .assert_same();
}

/// A body whose root is `depth` parents up (+0xc), the root's filter info `info`.
fn body_chain(e: &mut Engine, info: u32, depth: u32) -> u32 {
    let mut body = collidable(e, info);
    e.mem.set_u32(body + 0xc, 0);
    for _ in 0..depth {
        let child = collidable(e, 0x0007_0001);
        e.mem.set_u32(child + 0xc, body);
        body = child;
    }
    body
}

#[test]
fn havok_filter_bodies() {
    // The two infos; how far up each body's root is.
    Diff::new(entry!(
        0x00c8_48b0,
        filter::bodies(Ptr, Ptr, u32, Ptr, Ptr, u32, u32) -> Ptr
    ))
    .hk()
    .ignore_calls(&FILTER_IN_PLACE)
    .inputs(&[
        Input::Of(INFOS),
        Input::Of(INFOS),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[2, 0, 1]),
    ])
    .max_cases(300)
    .setup(|e, c| {
        world(e);
        let out = block(e, 4, &[0x6666_6666]);
        let a = body_chain(e, c.word(0), c.word(2));
        let b = body_chain(e, c.word(1), c.word(3));
        vec![0x1234, out, 1, a, b, 2, 3]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_filter_ray_and_shape() {
    // The ray's info; the info the container answers for the key.
    Diff::new(entry!(
        0x00c8_4900,
        filter::ray_and_shape(Ptr, Ptr, Ptr, u32, Ptr, u32) -> Ptr
    ))
    .hk()
    .ignore_calls(&FILTER_IN_PLACE)
    .inputs(&[Input::Of(INFOS), Input::Of(INFOS)])
    .max_cases(200)
    .setup(|e, c| {
        world(e);
        let out = block(e, 4, &[0x6666_6666]);
        let input = block(e, 0x30, &[0x5555_5555; 12]);
        e.mem.set_u32(input + 0x20, c.word(0));
        let container = object(e, 0x10, &[], &[c.word(1)]);
        vec![0x1234, out, input, 0, container, 7]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_filter_world_ray() {
    // The ray's info; the collidable's.
    Diff::new(entry!(
        0x00c8_4930,
        filter::world_ray(Ptr, Ptr, Ptr, Ptr) -> Ptr
    ))
    .hk()
    .ignore_calls(&FILTER_IN_PLACE)
    .inputs(&[Input::Of(INFOS), Input::Of(INFOS)])
    .max_cases(200)
    .setup(|e, c| {
        world(e);
        let out = block(e, 4, &[0x6666_6666]);
        let input = block(e, 0x30, &[0x5555_5555; 12]);
        e.mem.set_u32(input + 0x24, c.word(0));
        let b = collidable(e, c.word(1));
        vec![0x1234, out, input, b]
    })
    .run()
    .assert_same();
}

// ---- The height field ----

/// A height field (0x70 bytes) of grid width 4 and 4 rows, its scale and bias and its 20 samples
/// from the case's floats at `f`, its height and split slots real (`real` bit 0 and bit 1) or
/// stand-ins (the stand-in's height base at +4, split byte at +8, box from +0x40).
fn height_field(e: &mut Engine, c: &Case, f: usize, real: u32) -> u32 {
    let mut slots = vec![];
    if real & 1 != 0 {
        slots.push((0x34, 0x00ca_fec0));
    }
    if real & 2 != 0 {
        slots.push((0x38, 0x00cb_0020));
    }
    let hf = object(e, 0x70, &slots, &[eight(c, f, 3), 1]);
    e.mem.set_u32(hf + 0x10, 4);
    words(e, hf + 0x20, &floats(c, f, 0, 4));
    let samples = e.mem.alloc(20 * 12);
    for k in 0..20u32 {
        e.mem.set_u32(samples + 12 * k + 8, eight(c, f, k as usize));
    }
    e.mem.set_u32(hf + 0x60, samples);
    e.mem.set_u32(hf + 0x64, 4);
    e.mem.set_u32(hf + 0x68, eight(c, f, 5));
    words(e, hf + 0x40, &floats(c, f, 2, 8));
    hf
}

#[test]
fn havok_height_at() {
    // The grid point; the floats.
    Diff::new(entry!(
        0x00ca_fec0,
        height_field::height_at(Ptr, i32, i32) -> f32
    ))
    .hk()
    .inputs(&inputs(&[
        &[Input::Of(&[0, 1, 3]), Input::Of(&[0, 1, 2, 4])],
        &SWEPT8,
    ]))
    .max_cases(200)
    .setup(|e, c| {
        world(e);
        let hf = height_field(e, c, 2, 3);
        vec![hf, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_triangle_flip() {
    Diff::new(entry!(
        0x00cb_0020,
        height_field::triangle_flip(Ptr, Ptr) -> Ptr
    ))
    .hk()
    .inputs(&[Input::Of(&[0xff, 1, 0])])
    .setup(|e, c| {
        world(e);
        let flag = block(e, 4, &[c.word(0)]);
        vec![0x1234, flag]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_height_field_of() {
    Diff::new(entry!(
        0x00d2_6450,
        height_field::height_field_of(Ptr) -> Ptr
    ))
    .hk()
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        let collection = block(e, 0x40, &[0x5555_5555; 16]);
        e.mem.set_u32(collection + 0x18, c.word(0));
        vec![collection]
    })
    .run()
    .assert_same();
}

/// A triangle height field collection (0x40 bytes) on a [`height_field`]: its radius, welding array
/// (`welding` entries, none for 0) and extrusion from the case's floats at `f`.
fn collection(e: &mut Engine, c: &Case, f: usize, real: u32, welding: u32) -> u32 {
    let hf = height_field(e, c, f, real);
    let collection = block(e, 0x40, &[0x5555_5555; 16]);
    e.mem.set_u32(collection + 0x18, hf);
    e.mem.set_u32(collection + 0x20, eight(c, f, 6));
    let array = e.mem.alloc(0x80);
    for k in 0..0x20u32 {
        e.mem
            .set_u32(array + 4 * k, 0x1357_9bdf ^ k.wrapping_mul(0x0101_0101));
    }
    words(e, collection + 0x24, &[array, welding]);
    words(e, collection + 0x30, &floats(c, f, 4, 4));
    collection
}

/// Tolerances: ordinary floats and a NaN.
const TOLERANCES: &[u32] = &[0x3dcc_cccd, 0, HALF, NAN, 0x4120_0000];

#[test]
fn havok_collection_aabb() {
    // The tolerance; the floats.
    Diff::new(entry!(
        0x00d2_6460,
        height_field::collection_aabb(Ptr, Ptr, f32, Ptr)
    ))
    .hk()
    .inputs(&inputs(&[&[Input::Of(TOLERANCES)], &SWEPT8]))
    .max_cases(200)
    .setup(|e, c| {
        world(e);
        let collection = collection(e, c, 1, 0, 0);
        let transform = block(e, 0x40, &[0x4444_4444; 16]);
        let aabb = block(e, 0x20, &[0x6666_6666; 8]);
        vec![collection, transform, c.word(0), aabb]
    })
    .run()
    .assert_same();
}

/// Keys: cell (x, z) and triangle: (0, 0) both, (2, 1) both, (5, 3) and (1, 2).
const KEYS: &[u32] = &[0, 1, 0x0001_0004, 0x0001_0005, 0x0003_000a, 0x0002_0003];

#[test]
fn havok_set_welding_info() {
    Diff::new(entry!(
        0x00d2_64d0,
        height_field::set_welding_info(Ptr, u32, u16)
    ))
    .hk()
    .inputs(&inputs(&[
        &[
            Input::Of(&[0, 1, 0x0001_0004, 0x0002_0003, 0x0003_0005]),
            Input::Of(&[0x1234, 0xffff_abcd]),
        ],
        &SWEPT8,
    ]))
    .max_cases(100)
    .setup(|e, c| {
        world(e);
        let collection = collection(e, c, 2, 0, 0x10);
        vec![collection, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_child_shape() {
    // The key (cells within the grid); the height and split slots real or stand-ins (with the split
    // set or not); the welding array empty or not; the floats.
    Diff::new(entry!(
        0x00d2_6510,
        height_field::child_shape(Ptr, u32, Ptr) -> Ptr
    ))
    .hk()
    // The split slot's known body answers 0 in place.
    .ignore_calls(&[0x00cb_0020])
    .inputs(&inputs(&[
        &[
            Input::Of(KEYS),
            Input::Of(&[3, 0, 1, 2]),
            Input::Of(&[0, 1]),
            Input::Of(&[0x10, 0]),
        ],
        &SWEPT8,
    ]))
    .max_cases(400)
    .setup(|e, c| {
        world(e);
        let collection = collection(e, c, 4, c.word(1), c.word(3));
        let hf = e.mem.u32(collection + 0x18);
        e.mem.set_u32(hf + 8, c.word(2));
        let buffer = block(e, 0x60, &[0x7777_7777; 24]);
        vec![collection + 0x10, c.word(0), buffer]
    })
    .run()
    .assert_same();
}

// ---- The shapes ----

/// A transform (four columns) from the case's floats at `f`, with room after it for a box written
/// onto its translation.
fn transform(e: &mut Engine, c: &Case, f: usize) -> u32 {
    let w = floats(c, f, 1, 16);
    block(e, 0x50, &w)
}

#[test]
fn havok_capsule_aabb() {
    // The tolerance; the floats (radius, end points, transform).
    Diff::new(entry!(
        0x00d2_25e0,
        shapes::capsule_aabb(Ptr, Ptr, f32, Ptr)
    ))
    .hk()
    .inputs(&inputs(&[&[Input::Of(TOLERANCES)], &SWEPT8]))
    .max_cases(200)
    .setup(|e, c| {
        world(e);
        let capsule = block(e, 0x40, &[0x5555_5555; 16]);
        e.mem.set_u32(capsule + 0x10, eight(c, 1, 2));
        words(e, capsule + 0x20, &floats(c, 1, 3, 8));
        let t = transform(e, c, 1);
        let aabb = block(e, 0x20, &[0x6666_6666; 8]);
        vec![capsule, t, c.word(0), aabb]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_sphere_aabb() {
    // The radius and the tolerance (ordinary floats: the translation sums them at the thread's
    // precision), a NaN and an infinity; the transform's floats; the box aliasing the translation.
    Diff::new(entry!(0x00cd_8100, shapes::sphere_aabb(Ptr, Ptr, f32, Ptr)))
        .hk()
        .inputs(&inputs(&[
            &[
                Input::Of(&[HALF, 0x4120_0000, NAN, INF, 0]),
                Input::Of(TOLERANCES),
                Input::Of(&[0, 1]),
            ],
            &SWEPT8,
        ]))
        .max_cases(200)
        .setup(|e, c| {
            world(e);
            let sphere = block(e, 0x20, &[0x5555_5555; 8]);
            e.mem.set_u32(sphere + 0x10, c.word(0));
            let t = transform(e, c, 3);
            let aabb = if c.word(2) == 1 {
                t + 0x30
            } else {
                block(e, 0x20, &[0x6666_6666; 8])
            };
            vec![sphere, t, c.word(1), aabb]
        })
        .run()
        .assert_same();
}

/// Counts of vertices asked for: none, one, three, six, negative.
const COUNTS: &[u32] = &[3, 1, 0, 6, 0xffff_ffff];

/// `n` 16-bit ids from the pattern `pattern` (each id below `below`).
fn ids(e: &mut Engine, pattern: u32, below: u32) -> u32 {
    let a = e.mem.alloc(0x10);
    for k in 0..6u32 {
        let id = (pattern.wrapping_mul(k + 3) >> 2).wrapping_add(k) % below;
        e.mem.set_u16(a + 2 * k, id as u16);
    }
    a
}

#[test]
fn havok_sphere_vertices() {
    Diff::new(entry!(
        0x00cd_8080,
        shapes::sphere_vertices(Ptr, Ptr, i32, Ptr)
    ))
    .hk()
    .inputs(&[Input::Of(COUNTS)])
    .setup(|e, c| {
        world(e);
        let sphere = block(e, 0x20, &[0x5555_5555; 8]);
        let ids = ids(e, 5, 6);
        let out = block(e, 0x80, &[0x7777_7777; 32]);
        vec![sphere, ids, c.word(0), out]
    })
    .run()
    .assert_same();
}

/// A triangle shape (0x60 bytes): corners and extrusion from the case's floats at `f`.
fn triangle(e: &mut Engine, c: &Case, f: usize) -> u32 {
    let t = block(e, 0x60, &[0x5555_5555; 24]);
    words(e, t + 0x20, &floats(c, f, 0, 16));
    t
}

#[test]
fn havok_triangle_vertices() {
    // The count; the ids' pattern; the floats.
    Diff::new(entry!(
        0x00d2_0370,
        shapes::triangle_vertices(Ptr, Ptr, i32, Ptr)
    ))
    .hk()
    .inputs(&inputs(&[
        &[Input::Of(COUNTS), Input::Of(&[5, 1, 0x77])],
        &SWEPT8,
    ]))
    .max_cases(200)
    .setup(|e, c| {
        world(e);
        let t = triangle(e, c, 2);
        let ids = ids(e, c.word(1), 6);
        let out = block(e, 0x80, &[0x7777_7777; 32]);
        vec![t, ids, c.word(0), out]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_triangle_supporting_vertex() {
    // Directions: each axis both ways, the floats' own, along the extrusion, a NaN; the floats.
    Diff::new(entry!(
        0x00d2_0270,
        shapes::triangle_supporting_vertex(Ptr, Ptr, Ptr)
    ))
    .hk()
    .inputs(&inputs(&[&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])], &SWEPT8]))
    .max_cases(300)
    .setup(|e, c| {
        world(e);
        let t = triangle(e, c, 1);
        let direction = match c.word(0) {
            0 => vec![ONE, 0, 0, 0],
            1 => vec![MINUS_ONE, 0, 0, 0],
            2 => vec![0, ONE, 0, 0],
            3 => vec![0, 0, MINUS_ONE, 0],
            4 => vec![NAN, ONE, 0, 0],
            5 => floats(c, 1, 0, 4),
            6 => vec![0, 0, 0, 0],
            _ => floats(c, 1, 5, 4),
        };
        let d = block(e, 0x10, &direction);
        let out = block(e, 0x10, &[0x7777_7777; 4]);
        vec![t, d, out]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_convex_vertices() {
    // The count; the ids' pattern; the floats (a signalling NaN among them).
    Diff::new(entry!(
        0x00d5_9060,
        shapes::convex_vertices(Ptr, Ptr, i32, Ptr)
    ))
    .hk()
    .inputs(&inputs(&[
        &[Input::Of(COUNTS), Input::Of(&[5, 1, 0x77])],
        &SWEPT8,
    ]))
    .max_cases(200)
    .setup(|e, c| {
        world(e);
        let rotated = e.mem.alloc(0x60);
        for k in 0..24u32 {
            let w = if k == 7 {
                0x7f80_0001
            } else {
                eight(c, 2, k as usize)
            };
            e.mem.set_u32(rotated + 4 * k, w);
        }
        let shape = block(e, 0x50, &[0x5555_5555; 20]);
        e.mem.set_u32(shape + 0x40, rotated);
        let ids = ids(e, c.word(1), 8);
        let out = block(e, 0x80, &[0x7777_7777; 32]);
        vec![shape, ids, c.word(0), out]
    })
    .run()
    .assert_same();
}

// ---- The maths ----

/// Where a result goes: its own block, or onto the first or second operand.
fn result_at(e: &mut Engine, alias: u32, first: u32, second: u32) -> u32 {
    match alias {
        1 => first,
        2 => second,
        _ => block(e, 0x40, &[0x7777_7777; 16]),
    }
}

#[test]
fn havok_set_transpose() {
    // The result apart or onto the source (with a signalling NaN in it); the floats.
    Diff::new(entry!(0x00cd_4ba0, maths::set_transpose(Ptr, Ptr)))
        .hk()
        .inputs(&inputs(&[&[Input::Of(&[0, 1])], &SWEPT8]))
        .max_cases(100)
        .setup(|e, c| {
            world(e);
            let mut w = floats(c, 1, 0, 12);
            w[4] = 0x7f80_0001;
            let source = block(e, 0x40, &w);
            let this = result_at(e, c.word(0), source, 0);
            vec![this, source]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_set_inverse() {
    // The result apart or onto the other; the floats.
    Diff::new(entry!(0x00cb_21e0, maths::set_inverse(Ptr, Ptr)))
        .hk()
        .inputs(&inputs(&[&[Input::Of(&[0, 1])], &SWEPT8]))
        .max_cases(100)
        .setup(|e, c| {
            world(e);
            let other = transform(e, c, 1);
            let this = result_at(e, c.word(0), other, 0);
            vec![this, other]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_set_mul() {
    // The result apart, onto a or onto b; the floats.
    Diff::new(entry!(0x00cb_2240, maths::set_mul(Ptr, Ptr, Ptr)))
        .hk()
        .inputs(&inputs(&[&[Input::Of(&[0, 1, 2])], &SWEPT8]))
        .max_cases(150)
        .setup(|e, c| {
            world(e);
            let a = transform(e, c, 1);
            let b = block(e, 0x40, &floats(c, 1, 3, 16));
            let this = result_at(e, c.word(0), a, b);
            vec![this, a, b]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_set_mul_inverse_mul() {
    // The result apart, onto a or onto b; the floats.
    Diff::new(entry!(
        0x00cb_22f0,
        maths::set_mul_inverse_mul(Ptr, Ptr, Ptr)
    ))
    .hk()
    .inputs(&inputs(&[&[Input::Of(&[0, 1, 2])], &SWEPT8]))
    .max_cases(150)
    .setup(|e, c| {
        world(e);
        let a = transform(e, c, 1);
        let b = block(e, 0x40, &floats(c, 1, 5, 16));
        let this = result_at(e, c.word(0), a, b);
        vec![this, a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_quaternion_set_mul() {
    // The result apart, onto the left or onto the right; the floats.
    Diff::new(entry!(
        0x00c6_6320,
        maths::quaternion_set_mul(Ptr, Ptr, Ptr)
    ))
    .hk()
    .inputs(&inputs(&[&[Input::Of(&[0, 1, 2])], &SWEPT8]))
    .max_cases(150)
    .setup(|e, c| {
        world(e);
        let left = block(e, 0x10, &floats(c, 1, 0, 4));
        let right = block(e, 0x10, &floats(c, 1, 3, 4));
        let this = result_at(e, c.word(0), left, right);
        vec![this, left, right]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_rotation_from_quaternion() {
    // A unit quaternion, the identity, a half turn, the floats; the result apart or onto it.
    Diff::new(entry!(
        0x00cb_2d90,
        maths::rotation_from_quaternion(Ptr, Ptr)
    ))
    .hk()
    .inputs(&inputs(&[
        &[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1])],
        &SWEPT8,
    ]))
    .max_cases(200)
    .setup(|e, c| {
        world(e);
        let q = match c.word(0) {
            0 => vec![HALF, HALF, HALF, HALF],
            1 => vec![0, 0, 0, ONE],
            2 => vec![0, ONE, 0, 0],
            _ => floats(c, 2, 0, 4),
        };
        let quaternion = block(e, 0x10, &q);
        let this = result_at(e, c.word(1), quaternion, 0);
        vec![this, quaternion]
    })
    .run()
    .assert_same();
}

// ---- The bodies ----

/// A `bhkRigidBody` (0x20 bytes) with a Havok body (0x180 bytes, its position and rotation from the
/// case's floats at `f`), without one (1), or none at all (2).
fn rigid_body(e: &mut Engine, c: &Case, kind: u32, f: usize) -> u32 {
    if kind == 2 {
        return 0;
    }
    let body = block(e, 0x20, &[0x5555_5555; 8]);
    if kind == 0 {
        let havok = block(e, 0x180, &[0x4444_4444; 96]);
        words(e, havok + 0x120, &floats(c, f, 0, 4));
        words(e, havok + 0x160, &floats(c, f, 4, 4));
        e.mem.set_u32(body + 8, havok);
    } else {
        e.mem.set_u32(body + 8, 0);
    }
    body
}

#[test]
fn havok_body_position() {
    Diff::new(entry!(0x00c8_d0f0, bodies::position(Ptr, Ptr) -> Ptr))
        .hk()
        .inputs(&inputs(&[&[Input::Of(&[0, 1, 2])], &SWEPT8]))
        .max_cases(60)
        .setup(|e, c| {
            world(e);
            let body = rigid_body(e, c, c.word(0), 1);
            let out = block(e, 0x10, &[0x7777_7777; 4]);
            vec![body, out]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_body_rotation() {
    Diff::new(entry!(0x00c8_d130, bodies::rotation(Ptr, Ptr) -> Ptr))
        .hk()
        .inputs(&inputs(&[&[Input::Of(&[0, 1, 2])], &SWEPT8]))
        .max_cases(60)
        .setup(|e, c| {
            world(e);
            let body = rigid_body(e, c, c.word(0), 1);
            let out = block(e, 0x10, &[0x7777_7777; 4]);
            vec![body, out]
        })
        .run()
        .assert_same();
}

// ---- The integrator ----

/// `_CIsqrt` (the C runtime family's; by address here) and the callees the family does in place
/// under the integrator's calls: the rows times a vector's body, the normalisation's body and what
/// it calls.
const SQRT: u32 = 0x00ec_6040;
/// Where the integrator's and the predictive agent's floats start among their inputs.
const MF: usize = 5;
const MOTION_IN_PLACE: [u32; 5] = [
    0x004b_4ad0,
    0x0056_11e0,
    0x0056_1440,
    0x0068_15c0,
    0x004a_3c90,
];

thread_local! {
    /// Whether the comparison running on this thread takes the case's floats in play ([`fold`]).
    static PLAY: Cell<bool> = const { Cell::new(false) };
}

/// A float in play: its sign and mantissa kept, its exponent folded into 2^-8 .. 1; zeros,
/// infinities and NaNs as they come. On main the x87 rounds to a float's 24 bits with a wider
/// exponent, where `f32` overflows: values in play keep every product in range.
fn fold(bits: u32) -> u32 {
    let exponent = (bits >> 23) & 0xff;
    if exponent == 0xff || bits & 0x7fff_ffff == 0 {
        return bits;
    }
    (bits & 0x807f_ffff) | ((119 + exponent % 8) << 23)
}

/// The case's float `k` of the eight at `f`, in play when the running comparison says so.
fn played(case: &Case, f: usize, k: usize) -> u32 {
    let b = eight(case, f, k);
    if PLAY.with(Cell::get) {
        fold(b)
    } else {
        b
    }
}

/// `n` of [`played`] from the eight at `f`, starting `shift` places in.
fn played_n(case: &Case, f: usize, shift: usize, n: usize) -> Vec<u32> {
    (0..n).map(|k| played(case, f, shift + k)).collect()
}

/// Runs `test` under the other threads' word with the case's floats as they come, then under the
/// main thread's with them in play.
fn on_both(test: impl Fn(u16)) {
    for (word, play) in [(OTHER_THREADS, false), (MAIN_THREAD, true)] {
        PLAY.with(|p| p.set(play));
        test(word);
        PLAY.with(|p| p.set(false));
    }
}

/// The constants the integrator, the normalisation, the packing and the arc cosine read, as the exe
/// holds them; the quality table (`010c7948`) as `i / 4`; the reset vector (`01268370`, `.data`).
fn motion_world(e: &mut Engine) {
    world(e);
    for page in [
        0x0101_2000,
        0x0101_6000,
        0x0101_7000,
        0x0101_f000,
        0x0102_b000,
        0x0106_b000,
        0x010c_b000,
        0x010c_e000,
        0x010d_4000,
        0x010e_c000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_u64(0x0101_1588, 0x3fe0_0000_0000_0000);
    e.mem.set_u64(0x010c_e4b0, 0x3fd9_f02f_49ea_9737);
    e.mem.set_u64(0x0106_b9e8, 0x3fec_cccc_c000_0000);
    e.mem.set_u32(0x0101_77e8, 0x3f66_6666);
    e.mem.set_u64(0x010c_e4a8, 0x3fea_5597_0000_0000);
    e.mem.set_u64(0x010c_e4a0, 0x3fc0_b52c_a000_0000);
    e.mem.set_u64(0x010c_e498, 0x3fa6_bca5_4000_0000);
    e.mem.set_u64(0x0101_ff40, 0x4009_21fb_6000_0000);
    e.mem.set_u64(0x010c_e488, 0x3f81_9999_a000_0000);
    e.mem.set_u64(0x0101_2070, 0x3ff0_0000_0000_0000);
    words(e, 0x010e_c7f0, &[ONE; 4]);
    words(e, 0x010c_bfc0, &[!0, !0, !0, 0]);
    words(e, 0x010d_4020, &[0x42e8_ba2e; 4]);
    words(e, 0x010d_4010, &[0x4840_2020; 4]);
    words(e, 0x0101_7d10, &[0x7fff_ffff; 4]);
    words(e, 0x010c_bf80, &[0x4974_2400; 4]);
    for i in 0..0x100u32 {
        e.mem.set_f32(0x010c_7948 + 4 * i, i as f32 / 4.0);
    }
    words(e, 0x0126_8370, &[0x3dcc_cccd, 0, 0xbdcc_cccd, 0x1234_5678]);
    words(e, 0x0101_6248, &[HALF]);
    words(e, 0x0101_7718, &[0x4040_0000]);
    words(e, 0x0101_2068, &[ONE, 0]);
    words(e, 0x0102_b3c8, &[0x4049_0fdb]);
    // The square root (its double in two words, the answer in ST0), by address on both sides: the C
    // runtime's own reaches `GetLastError` on a NaN or a negative.
    e.register(SQRT, |e, a| {
        log(e, 0x6040, a[1]);
        let x = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
        ret_f(x.sqrt())
    });
}

/// Motion types: rigid (0), the box inertia (2, 3), keyframed (4), fixed (5), the thin box (6), a
/// character (7) and one no branch names (1).
const KINDS: &[u32] = &[6, 0, 7, 4, 5, 2, 3, 1];
/// The deactivation counter before the step: a check of index 0, of index 1, the wrap at 256 and
/// none.
const COUNTERS: &[u32] = &[3, 15, 0xff, 4];
/// The linear and the angular quality: limits a few times the speeds, none (every speed over its
/// limit, every turn too fast), and far above (the angle capped at 0.9).
const QUALITIES: &[(u32, u32); 3] = &[(6, 4), (0, 0), (40, 200)];

/// A listed object (0x150 bytes) whose motion (+0x20) has type `kind`, the deactivation `counter`
/// and the qualities `quality`, everything else from the case's floats at `f` (the rotation, both
/// velocities, the inverse inertia, the columns, the centres, the radius, the references); the
/// deactivation class `class`.
fn motion_object(
    e: &mut Engine,
    c: &Case,
    kind: u32,
    counter: u32,
    quality: u32,
    class: u32,
) -> u32 {
    let object = e.mem.alloc(0x150);
    words(e, object, &[0x5555_5555; 8]);
    let m = object + 0x20;
    e.mem.set_u8(m + 8, kind as u8);
    e.mem.set_u8(m + 9, counter as u8);
    e.mem.set_u16(m + 0xa, 0x3f);
    e.mem.set_u16(m + 0xc, 0x41);
    for (k, at) in [0x10u32, 0x20, 0x30].into_iter().enumerate() {
        words(e, m + at, &played_n(c, MF, 4 + k, 4));
    }
    words(e, m + 0x40, &played_n(c, MF, 1, 4));
    words(e, m + 0x50, &played_n(c, MF, 6, 4));
    words(e, m + 0x60, &played_n(c, MF, 7, 4));
    words(e, m + 0x70, &played_n(c, MF, 3, 4));
    words(e, m + 0x80, &played_n(c, MF, 0, 4));
    words(e, m + 0x90, &played_n(c, MF, 2, 4));
    words(e, m + 0xa0, &played_n(c, MF, 5, 4));
    let (linear, angular) = QUALITIES[quality as usize];
    words(
        e,
        m + 0xb0,
        &[played(c, MF, 2), 0x3dcc_cccd, played(c, MF, 5)],
    );
    e.mem.set_u8(m + 0xbc, linear as u8);
    e.mem.set_u8(m + 0xbd, angular as u8);
    e.mem.set_u8(m + 0xbe, class as u8);
    e.mem.set_u8(m + 0xbf, 0x77);
    words(e, m + 0xc0, &played_n(c, MF, 3, 4));
    words(e, m + 0xd0, &played_n(c, MF, 1, 4));
    words(e, m + 0xe0, &played_n(c, MF, 2, 4));
    words(e, m + 0xf0, &played_n(c, MF, 6, 4));
    words(e, m + 0x100, &played_n(c, MF, 7, 4));
    words(e, m + 0x110, &[0x8080_80ff, 0x7f80_017f, 0x3f80_0000]);
    e.mem.set_u16(m + 0x11e, 0x3f80);
    object
}

/// The solver info (0x130 bytes): the deactivation limits of classes 0 and 1 (distances and
/// rotations large when `wide`, zero otherwise) and the select flags.
fn solver_info(e: &mut Engine, wide: bool) -> u32 {
    let solver = block(e, 0x130, &[0x1111_1111; 76]);
    for class in 0..2u32 {
        let limits = solver + 0x64 + 0x1c * class;
        let (distance, rotation) = if wide { (0x447a_0000, 0x447a) } else { (0, 0) };
        words(e, limits + 0x10, &[distance, distance]);
        e.mem.set_u16(limits + 0x18, rotation);
        e.mem.set_u16(limits + 0x1a, rotation);
    }
    e.mem.set_u8(solver + 0x125, 1);
    e.mem.set_u8(solver + 0x126, 0x83);
    solver
}

/// The step info: the start time from the case, the step 0.5 and its inverse.
fn step_info(e: &mut Engine, c: &Case) -> u32 {
    block(e, 0x10, &[played(c, MF, 4), 0, HALF, 0x4000_0000])
}

/// The motion list of the case: `count` objects (0 to 2), the first of `KINDS[word 0]`, the second
/// the thin box (or rigid after a thin box) with the other class.
fn motion_list(e: &mut Engine, c: &Case) -> (u32, u32) {
    let count = c.word(4);
    let first = motion_object(e, c, c.word(0), c.word(1), c.word(2), 0);
    let second_kind = if c.word(0) == 6 { 0 } else { 6 };
    let second = motion_object(e, c, second_kind, c.word(1) ^ 0xc, 0, 1);
    (block(e, 8, &[first, second]), count)
}

fn motion_inputs() -> Vec<Input> {
    inputs(&[
        &[
            Input::Of(KINDS),
            Input::Of(COUNTERS),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[1, 0]),
            Input::Of(&[2, 1, 0]),
        ],
        &SWEPT8,
    ])
}

#[test]
fn havok_apply_forces_and_step() {
    on_both(|word| {
        Diff::new(entry!(
            0x00d2_8a30,
            motion::apply_forces_and_step(Ptr, Ptr, Ptr, Ptr, i32, u32) -> i32
        ))
        .hk()
        .control_words(&[word])
        .goes_by_address(&[SQRT])
        .ignore_calls(&MOTION_IN_PLACE)
        .inputs(&motion_inputs())
        .max_cases(300)
        .setup(|e, c| {
            motion_world(e);
            let solver = solver_info(e, c.word(3) == 1);
            let info = step_info(e, c);
            let gravity = block(e, 0x10, &[0, 0, 0xc11c_cccd, 0]);
            let (list, count) = motion_list(e, c);
            vec![solver, info, gravity, list, count, 0x20]
        })
        .run()
        .assert_same();
    });
}

/// The accumulators (0x80 bytes each) of the motions in [`motion_list`], from the case's floats.
fn accumulators(e: &mut Engine, c: &Case) -> u32 {
    let first = e.mem.alloc(0x100);
    for n in 0..2u32 {
        for k in 0..8u32 {
            let shift = (k + n) as usize;
            words(e, first + 0x80 * n + 0x10 * k, &played_n(c, MF, shift, 4));
        }
    }
    first
}

#[test]
fn havok_apply_accumulators() {
    on_both(|word| {
        Diff::new(entry!(
            0x00d2_9bf0,
            motion::apply_accumulators(Ptr, Ptr, Ptr, Ptr, i32, u32) -> i32
        ))
        .hk()
        .control_words(&[word])
        .goes_by_address(&[SQRT])
        .ignore_calls(&MOTION_IN_PLACE)
        .inputs(&motion_inputs())
        .max_cases(300)
        .setup(|e, c| {
            motion_world(e);
            let solver = solver_info(e, c.word(3) == 1);
            let info = step_info(e, c);
            let accumulators = accumulators(e, c);
            let (list, count) = motion_list(e, c);
            vec![solver, info, accumulators, list, count, 0x20]
        })
        .run()
        .assert_same();
    });
}

#[test]
fn havok_build_accumulators() {
    // The types; the count; the floats (the blend and the damping are in `f64` on both sides).
    Diff::new(entry!(
        0x00d2_9830,
        motion::apply_forces_and_build_accumulators(Ptr, Ptr, i32, u32, Ptr) -> Ptr
    ))
    .hk()
    .ignore_calls(&MOTION_IN_PLACE)
    .inputs(&motion_inputs())
    .max_cases(200)
    .setup(|e, c| {
        motion_world(e);
        let info = step_info(e, c);
        let (list, count) = motion_list(e, c);
        let out = block(e, 0x100, &[0x6666_6666; 64]);
        vec![info, list, count, 0x20, out]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_set_rotated_dir() {
    // The result apart or onto the vector; the floats.
    Diff::new(entry!(0x00c7_f700, maths::set_rotated_dir(Ptr, Ptr, Ptr)))
        .hk()
        .inputs(&inputs(&[&[Input::Of(&[0, 2])], &SWEPT8]))
        .max_cases(100)
        .setup(|e, c| {
            world(e);
            let rotation = block(e, 0x30, &floats(c, 1, 0, 12));
            let vector = block(e, 0x10, &floats(c, 1, 3, 4));
            let this = result_at(e, c.word(0), rotation, vector);
            vec![this, rotation, vector]
        })
        .run()
        .assert_same();
}

/// The rows times a vector's comparison: the result apart or onto the vector; the floats.
fn rows_times_vector(diff: Diff) -> Diff {
    diff.hk()
        .inputs(&inputs(&[&[Input::Of(&[0, 2])], &SWEPT8]))
        .max_cases(100)
        .setup(|e, c| {
            world(e);
            let rows = block(e, 0x30, &floats(c, 1, 1, 12));
            let vector = block(e, 0x10, &floats(c, 1, 4, 4));
            let this = result_at(e, c.word(0), rows, vector);
            vec![this, rows, vector]
        })
}

#[test]
fn havok_rows_times_vector() {
    // The wrapper, its body in place.
    Diff::new(entry!(0x004b_4ab0, maths::rows_times_vector(Ptr, Ptr, Ptr)))
        .ignore_calls(&[0x004b_4ad0])
        .with(rows_times_vector)
        .run()
        .assert_same();
}

#[test]
fn havok_rows_times_vector_body() {
    Diff::new(entry!(
        0x004b_4ad0,
        maths::rows_times_vector_body(Ptr, Ptr, Ptr)
    ))
    .with(rows_times_vector)
    .run()
    .assert_same();
}

/// Quaternions: a unit one, the identity, zero (the factor 0), a long one and the floats.
fn quaternion(e: &mut Engine, c: &Case, which: u32) -> u32 {
    let q = match which {
        0 => vec![HALF, HALF, HALF, HALF],
        1 => vec![0, 0, 0, ONE],
        2 => vec![0, SIGN, 0, 0],
        3 => vec![0x4120_0000, 0, 0xc0a0_0000, ONE],
        _ => floats(c, 1, 0, 4),
    };
    block(e, 0x10, &q)
}

/// The normalisation's comparison: the quaternions; the floats.
fn normalize(diff: Diff) -> Diff {
    diff.inputs(&inputs(&[&[Input::Of(&[4, 0, 1, 2, 3])], &SWEPT8]))
        .max_cases(150)
        .setup(|e, c| {
            motion_world(e);
            vec![quaternion(e, c, c.word(0))]
        })
}

#[test]
fn havok_normalize() {
    // The wrapper: its body and what that calls in place.
    Diff::new(entry!(0x0056_11c0, maths::normalize(Ptr)))
        .hk()
        .ignore_calls(&MOTION_IN_PLACE[1..])
        .with(normalize)
        .run()
        .assert_same();
}

#[test]
fn havok_normalize_body() {
    Diff::new(entry!(0x0056_11e0, maths::normalize_body(Ptr)))
        .hk()
        .ignore_calls(&MOTION_IN_PLACE[2..])
        .with(normalize)
        .run()
        .assert_same();
}

#[test]
fn havok_pack_quaternion() {
    Diff::new(entry!(0x00d9_75d0, maths::pack_quaternion(Ptr) -> u32))
        .hk()
        .inputs(&inputs(&[&[Input::Of(&[4, 0, 1, 2, 3])], &SWEPT8]))
        .max_cases(150)
        .setup(|e, c| {
            motion_world(e);
            vec![quaternion(e, c, c.word(0))]
        })
        .run()
        .assert_same();
}

/// A function called by address: logs its words, answers 0.
fn words_slot(e: &mut Engine, a: &[u32]) -> Ret {
    for w in a {
        log(e, 0xfffd, *w);
    }
    ret(0)
}

/// `acos` (`00eca1d0`): logs its argument (as a float) and answers the host's arc cosine.
fn acos_slot(e: &mut Engine, a: &[u32]) -> Ret {
    let x = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
    log(e, 0xac, a[1]);
    ret_f(x.acos())
}

#[test]
fn havok_acos() {
    // Below 1 in magnitude (the C runtime's), exactly 1 and -1, beyond, and the swept float.
    Diff::new(entry!(0x00c7_4a70, maths::acos(f32) -> f32))
        .hk()
        .inputs(&[Input::F32Swept(HALF)])
        .setup(|e, c| {
            motion_world(e);
            e.register(0x00ec_a1d0, acos_slot);
            vec![bits(c, 0)]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_quaternion_angle() {
    Diff::new(entry!(0x00c7_4c20, maths::quaternion_angle(Ptr) -> f32))
        .hk()
        .inputs(&inputs(&[&[Input::Of(&[4, 0, 1, 2, 3])], &SWEPT8]))
        .max_cases(150)
        .setup(|e, c| {
            motion_world(e);
            e.register(0x00ec_a1d0, acos_slot);
            vec![quaternion(e, c, c.word(0))]
        })
        .run()
        .assert_same();
}

// ---- The bodies' accessors ----

/// The centre of mass getters' comparison: a body with a Havok body, without one, or none; the
/// floats.
fn centre_of_mass(diff: Diff) -> Diff {
    diff.hk()
        .inputs(&inputs(&[&[Input::Of(&[0, 1, 2])], &SWEPT8]))
        .max_cases(60)
        .setup(|e, c| {
            world(e);
            let body = rigid_body(e, c, c.word(0), 1);
            if c.word(0) == 0 {
                let havok = e.mem.u32(body + 8);
                words(e, havok + 0x140, &floats(c, 1, 2, 4));
                words(e, havok + 0x170, &floats(c, 1, 5, 4));
            }
            let out = block(e, 0x10, &[0x7777_7777; 4]);
            vec![body, out]
        })
}

#[test]
fn havok_centre_of_mass_local() {
    Diff::new(entry!(
        0x00c8_d200,
        bodies::centre_of_mass_local(Ptr, Ptr) -> Ptr
    ))
    .with(centre_of_mass)
    .run()
    .assert_same();
}

#[test]
fn havok_centre_of_mass_in_world() {
    Diff::new(entry!(
        0x00c8_d240,
        bodies::centre_of_mass_in_world(Ptr, Ptr) -> Ptr
    ))
    .with(centre_of_mass)
    .run()
    .assert_same();
}

/// The velocity setters' comparison: the floats.
fn velocity_setter(diff: Diff) -> Diff {
    diff.hk().inputs(&SWEPT8).max_cases(40).setup(|e, c| {
        world(e);
        let motion = block(e, 0x100, &[0x5555_5555; 64]);
        let velocity = block(e, 0x10, &floats(c, 0, 0, 4));
        vec![motion, velocity]
    })
}

#[test]
fn havok_set_linear_velocity() {
    Diff::new(entry!(0x00c8_64b0, bodies::set_linear_velocity(Ptr, Ptr)))
        .with(velocity_setter)
        .run()
        .assert_same();
}

#[test]
fn havok_set_angular_velocity() {
    Diff::new(entry!(0x00c8_64d0, bodies::set_angular_velocity(Ptr, Ptr)))
        .with(velocity_setter)
        .run()
        .assert_same();
}

#[test]
fn havok_keyframed_word() {
    Diff::new(entry!(0x00ca_86c0, bodies::keyframed_word(Ptr) -> u32))
        .hk()
        .inputs(&[Input::Of(&[4, 5, 0, 6, 3, 0xff])])
        .setup(|e, c| {
            world(e);
            let body = block(e, 0x200, &[0x5555_5555; 128]);
            e.mem.set_u8(body + 0xe8, c.word(0) as u8);
            e.mem.set_u32(body + 0x1f8, 0x1234_5678);
            vec![body]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_world_of_and_proxy_phantom() {
    Diff::new(entry!(0x00c8_7a40, bodies::world_of(Ptr) -> u32))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            world(e);
            let object = block(e, 0x10, &[0x5555_5555, 0, 0xabcd_0123, 0]);
            let this = block(e, 0x10, &[0x4444_4444, 0, c.word(0) * object, 0]);
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ca_c980, bodies::proxy_phantom(Ptr) -> u32))
        .hk()
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            let this = block(e, 0x40, &[0x5555_5555; 16]);
            e.mem.set_u32(this + 0x30, c.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

/// Where the entity under test and the world the island's activation moves it to are kept, for
/// [`activate_island`].
const SWAP: u32 = LOG + 0x3ff0;

/// `00cb5500` (cdecl `(world, island)`): logs its words and moves the entity at [`SWAP`] to the
/// world after it, so the bytes read after the call are the new world's.
fn activate_island(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x55, a[0]);
    log(e, 0x56, a[1]);
    let entity = e.mem.u32(SWAP);
    let next = e.mem.u32(SWAP + 4);
    e.mem.set_u32(entity + 8, next);
    ret(0)
}

#[test]
fn havok_entity_activate() {
    // The island (none, inactive, active in either bit); the motion type; the world.
    Diff::new(entry!(0x00c9_c1d0, bodies::activate(Ptr)))
        .hk()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 5, 4]),
            Input::Of(&[1, 0]),
        ])
        .setup(|e, c| {
            world(e);
            let entity = block(e, 0x100, &[0x5555_5555; 64]);
            let island = match c.word(0) {
                0 => 0,
                k => {
                    let island = block(e, 0x30, &[0x3333_3333; 12]);
                    e.mem
                        .set_u8(island + 0x26, [0, 0x43, 0x04, 0x08][k as usize]);
                    island
                }
            };
            e.mem.set_u32(entity + 0xcc, island);
            e.mem.set_u8(entity + 0xe8, c.word(1) as u8);
            let worlds: Vec<u32> = (0..2u32)
                .map(|k| {
                    let w = block(e, 0x310, &[0x2222_2222; 196]);
                    words(e, w + 0x304, &[0x0302_0100 + k * 0x0404_0404]);
                    w
                })
                .collect();
            e.mem.set_u32(entity + 8, c.word(2) * worlds[0]);
            words(e, SWAP, &[entity, worlds[1]]);
            e.register(0x00cb_5500, activate_island);
            e.register(0x00c9_0ed0, words_slot);
            vec![entity]
        })
        .run()
        .assert_same();
}

/// `InterlockedDecrement` and `InterlockedIncrement` (the imports): the word down or up by one, its
/// new value.
fn interlocked<const UP: bool>(e: &mut Engine, a: &[u32]) -> Ret {
    let v = e.mem.u32(a[0]);
    let n = if UP {
        v.wrapping_add(1)
    } else {
        v.wrapping_sub(1)
    };
    e.mem.set_u32(a[0], n);
    ret(n)
}

#[test]
fn havok_ref_assign() {
    // The held object (none, one at one reference, one at two); the source (the same, another,
    // none).
    Diff::new(entry!(0x00c6_63d0, bodies::ref_assign(Ptr, Ptr) -> Ptr))
        .hk()
        .inputs(&[Input::Of(&[1, 2, 0]), Input::Of(&[1, 2, 0])])
        .setup(|e, c| {
            world(e);
            let objects: Vec<u32> = [1u32, 2]
                .iter()
                .map(|count| object(e, 0x10, &[], &[*count]))
                .collect();
            let held = match c.word(0) {
                0 => 0,
                k => objects[k as usize - 1],
            };
            let source = match c.word(1) {
                0 => 0,
                1 => held,
                _ => objects[1],
            };
            let this = block(e, 4, &[held]);
            let from = block(e, 4, &[source]);
            e.register(0x00fd_f1c4, interlocked::<false>);
            e.register(0x00fd_f1c0, interlocked::<true>);
            vec![this, from]
        })
        .run()
        .assert_same();
}

// ---- The collision objects ----

/// A collision object (0x20 bytes) whose body (+0x10) is none (0), without a Havok object (1) or
/// with one of motion type `kind` (2); the body's flags word `body_flags`; a scene object (+8) or
/// none; its vtable's `QKeyframe` slot real when `real`; its own flags (+0xC) `flags`; its +4 word
/// (what a stand-in slot answers) `answer`.
#[allow(clippy::too_many_arguments)]
fn collision_object(
    e: &mut Engine,
    body: u32,
    kind: u32,
    body_flags: u32,
    scene: bool,
    real: bool,
    flags: u32,
    answer: u32,
) -> u32 {
    let slots: &[(u32, u32)] = if real { &[(0xb4, 0x00c6_59a0)] } else { &[] };
    let o = object(e, 0x20, slots, &[answer]);
    let scene_object = if scene {
        block(e, 0x40, &[0x4444_4444; 16])
    } else {
        0
    };
    e.mem.set_u32(o + 8, scene_object);
    e.mem.set_u32(o + 0xc, flags);
    let body = match body {
        0 => 0,
        k => {
            let b = block(e, 0x20, &[0x3333_3333; 8]);
            e.mem.set_u32(b + 0x10, body_flags);
            let havok = if k == 2 {
                let h = block(e, 0x100, &[0x1111_1111; 64]);
                e.mem.set_u8(h + 0xe8, kind as u8);
                h
            } else {
                0
            };
            e.mem.set_u32(b + 8, havok);
            b
        }
    };
    e.mem.set_u32(o + 0x10, body);
    o
}

#[test]
fn havok_q_keyframe() {
    Diff::new(entry!(0x00c6_59a0, objects::q_keyframe(Ptr) -> bool))
        .hk()
        .inputs(&[Input::Of(&[2, 1, 0]), Input::Of(&[4, 5, 0, 6])])
        .setup(|e, c| {
            world(e);
            vec![collision_object(
                e,
                c.word(0),
                c.word(1),
                0,
                false,
                false,
                0,
                0,
            )]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_collision_update_world_data() {
    Diff::new(entry!(0x00c6_5890, objects::update_world_data(Ptr, u32)))
        .with(update_world_data)
        .run()
        .assert_same();
}

#[test]
fn havok_ni_collision_update_world_data() {
    Diff::new(entry!(0x00c6_b670, objects::ni_update_world_data(Ptr, u32)))
        .with(update_world_data)
        .run()
        .assert_same();
}

/// The world-data updates' comparison: the body (none, without, with a Havok object); its flags
/// (bit 6 or not); a scene object; the object's flags (reset, active, both, neither); the thread's
/// synchronize word; the keyframe slot real or a stand-in answering true or false.
fn update_world_data(diff: Diff) -> Diff {
    diff.hk()
        .goes_by_address(&[0x00a6_8bf0])
        .inputs(&[
            Input::Of(&[2, 1, 0]),
            Input::Of(&[0, 0x40, 0x41]),
            Input::Of(&[1, 0]),
            Input::Of(&[1, 0x40, 0x41, 0, 0x8001]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .max_cases(400)
        .setup(|e, c| {
            world(e);
            e.register(0x00a6_8bf0, words_slot);
            // The keyframe slot: real (a rigid body, a keyframed one) or a stand-in (false, true).
            let (real, answer, kind) =
                [(true, 0, 6), (false, 0x100, 4), (false, 1, 5), (true, 0, 4)][c.word(5) as usize];
            let o = collision_object(
                e,
                c.word(0),
                kind,
                c.word(1),
                c.word(2) == 1,
                real,
                c.word(3),
                answer,
            );
            let synchronize = e.tls() + 0x2c0;
            e.mem.set_u32(synchronize, c.word(4));
            vec![o, 0x1234]
        })
}

// ---- The packed triangle strips ----

#[test]
fn havok_welding_enabled_and_nothing() {
    Diff::new(entry!(0x00ca_3b10, shapes::welding_enabled(Ptr) -> bool))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 0x80])])
        .setup(|e, c| {
            world(e);
            let container = block(e, 0x10, &[0x5555_5555; 4]);
            e.mem.set_u8(container + 4, c.word(0) as u8);
            vec![container]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_70a0, shapes::nothing(Ptr, u32, u32)))
        .hk()
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            vec![block(e, 4, &[1]), c.word(0), 2]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_triangle_construct() {
    Diff::new(entry!(0x00ca_39a0, shapes::triangle_construct(Ptr, f32) -> Ptr))
        .hk()
        .inputs(&[Input::F32Swept(HALF)])
        .setup(|e, c| {
            world(e);
            vec![block(e, 0x60, &[0x7777_7777; 24]), bits(c, 0)]
        })
        .run()
        .assert_same();
}

/// A packed triangle strips shape's container (the shape + 0x10): four triangles over six vertices
/// from the case's floats, its scale (the first lane 1, or the floats) and radius.
fn strips(e: &mut Engine, c: &Case, unit_scale: bool) -> u32 {
    let shape = block(e, 0xb0, &[0x5555_5555; 44]);
    let container = shape + 0x10;
    let triangles = block(
        e,
        0x20,
        &[
            0x0001_0000,
            0x0002,
            0x0003_0002,
            0x0004,
            0x0005_0004,
            0x0000,
            0x0000_0005,
            0x0003,
        ],
    );
    let vertices = block(e, 0x48, &floats(c, 2, 0, 18));
    let data = block(e, 0x20, &[0x6666_6666, 0, 4, 0, 0, triangles, vertices, 0]);
    e.mem.set_u32(container + 0x74, data);
    let scale = if unit_scale {
        vec![ONE, eight(c, 2, 1), eight(c, 2, 2), eight(c, 2, 3)]
    } else {
        floats(c, 2, 4, 4)
    };
    words(e, container + 0x80, &scale);
    e.mem.set_u32(container + 0x90, eight(c, 2, 7));
    container
}

#[test]
fn havok_strips_child_shape() {
    // The key (a triangle, one past the count, high bits set); the scale (1 or not); the floats.
    Diff::new(entry!(
        0x00ca_3c40,
        shapes::strips_child_shape(Ptr, u32, Ptr) -> Ptr
    ))
    .hk()
    .inputs(&inputs(&[
        &[
            Input::Of(&[0, 1, 3, 4, 0x0100_0002, 0xff00_0003, 5]),
            Input::Of(&[1, 0]),
        ],
        &SWEPT8,
    ]))
    .max_cases(200)
    .setup(|e, c| {
        world(e);
        let container = strips(e, c, c.word(1) == 1);
        let buffer = block(e, 0x60, &[0x7777_7777; 24]);
        vec![container, c.word(0), buffer]
    })
    .run()
    .assert_same();
}

// ---- The agents ----

/// The TLS indices of the memory router and the profiling stream, and their values.
const ROUTER_INDEX: u32 = 7;
const PROFILE_INDEX: u32 = 9;
const TLS_GET_VALUE: u32 = 0x00fd_f044;

/// `TlsGetValue`: logs the index; the router's block at `LOG + 0x3f00` for its index, the stream's
/// at `LOG + 0x3f40` for its own, else 0.
fn tls_slot(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x7150, a[0]);
    ret(match a[0] {
        ROUTER_INDEX => LOG + 0x3f00,
        PROFILE_INDEX => LOG + 0x3f40,
        _ => 0,
    })
}

/// The memory router (its buffer cursor) and a profiling stream without room (a record would hold
/// the time stamp, which differs between runs).
fn agent_world(e: &mut Engine) {
    world(e);
    e.mem.set_u32(0x0126_8108, ROUTER_INDEX);
    e.mem.set_u32(0x0126_835c, PROFILE_INDEX);
    words(e, LOG + 0x3f00, &[0x4000_0000]);
    words(e, LOG + 0x3f40, &[0, 0x0300_3f80, 0, 0x0300_3f80]);
    e.register(TLS_GET_VALUE, tls_slot);
}

#[test]
fn havok_memory_router() {
    Diff::new(entry!(0x00c8_5750, agents::memory_router() -> u32))
        .hk()
        .inputs(&[Input::Of(&[ROUTER_INDEX, 3])])
        .setup(|e, c| {
            agent_world(e);
            e.mem.set_u32(0x0126_8108, c.word(0));
            vec![]
        })
        .run()
        .assert_same();
}

/// `calcAabbAndQueryTree` (`00d2d4f0`): logs its words, answers the count at `LOG + 0x3f80`.
fn query_tree(e: &mut Engine, a: &[u32]) -> Ret {
    for w in a.iter().take(8) {
        log(e, 0xd4f0, *w);
    }
    ret(e.mem.u32(LOG + 0x3f80))
}

#[test]
fn havok_bv_tree_process() {
    // The tree's hit count (some, none, the overflow's -1); the floats of the transform.
    Diff::new(entry!(
        0x00d2_d890,
        agents::bv_tree_process(Ptr, u32, u32, u32, u32) -> u32
    ))
    .hk()
    .inputs(&inputs(&[&[Input::Of(&[5, 0, u32::MAX])], &SWEPT8]))
    .max_cases(60)
    .setup(|e, c| {
        agent_world(e);
        e.mem.set_u32(LOG + 0x3f80, c.word(0));
        e.register(0x00d2_d4f0, query_tree);
        e.register(0x00da_4aa0, words_slot);
        let leaf_source = object(e, 0x10, &[], &[0x0bad_cafe]);
        let second = block(e, 0x10, &[leaf_source, 0, 0, 0]);
        let first = block(e, 0x10, &[0x1111_1111; 4]);
        let agent = block(e, 0x80, &[first, second, 0, 0x2222_2222]);
        words(e, agent + 0x20, &floats(c, 1, 0, 16));
        words(e, agent + 0x70, &floats(c, 1, 4, 4));
        vec![agent, 0x11, 0x0600_0000, 0x22, 0x0700_0000]
    })
    .run()
    .assert_same();
}

/// `00dae3a0` (cdecl `(cache, points, 0, collector, manager)`): logs its words and the first
/// point, and sets the cache's entry count to the byte after it (the points it kept).
fn add_points(e: &mut Engine, a: &[u32]) -> Ret {
    for w in a.iter().take(5) {
        log(e, 0xe3a0, *w);
    }
    let first = e.mem.u32(a[1]);
    log(e, 0xe3a1, first);
    let kept = e.mem.u8(a[0] + 3);
    e.mem.set_u8(a[0] + 2, kept);
    ret(0)
}

/// A body (0x50 bytes) on `shape`, with a motion transform from the case's floats at `f` and the
/// float +0x4C, its parent `parent`.
fn gsk_body(e: &mut Engine, c: &Case, shape: u32, f: usize, parent: u32) -> u32 {
    let transform = block(e, 0x40, &played_n(c, MF, f, 16));
    let body = block(e, 0x50, &[shape, 0, transform, parent]);
    e.mem.set_u32(body + 0x4c, played(c, MF, f + 3));
    body
}

/// A convex shape (0x60 bytes) whose vertices slot (0x3C) is the sphere's (0), the triangle's (1)
/// or a stand-in (2); its radius and corners from the case's floats.
fn gsk_shape(e: &mut Engine, c: &Case, kind: u32) -> u32 {
    let slots: &[(u32, u32)] = match kind {
        0 => &[(0x3c, 0x00cd_8080)],
        1 => &[(0x3c, 0x00d2_0370)],
        _ => &[],
    };
    let shape = object(e, 0x60, slots, &[0x0bad_0001]);
    e.mem.set_u32(shape + 0x10, played(c, MF, 5));
    for k in 0..4u32 {
        words(e, shape + 0x20 + 0x10 * k, &played_n(c, MF, k as usize, 4));
    }
    shape
}

#[test]
fn havok_pred_gsk_process() {
    // The settings' time-of-impact switch; the vertex counts and entries (a, b, entries, kept); the
    // shapes' kinds; the data's flag byte; the collector's list; the floats (the time of impact,
    // the settings' bounds, the transforms).
    on_both(|word| {
        Diff::new(entry!(
            0x00d4_1a30,
            agents::pred_gsk_process(Ptr, Ptr, Ptr, Ptr, Ptr) -> u32
        ))
        .hk()
        .control_words(&[word])
        .inputs(&inputs(&[
            &[
                Input::Of(&[0, 1]),
                Input::Of(&[
                    0x0102_0102,
                    0x0003_0101,
                    0x0101_0003,
                    0x0002_0302,
                    0x0001_0001,
                    0x0100_0101,
                ]),
                Input::Of(&[0x0100, 0x0001, 0x0202, 0x0000]),
                Input::Of(&[0, 0x10]),
                Input::Of(&[1, 0]),
            ],
            &SWEPT8,
        ]))
        .max_cases(400)
        .setup(|e, c| {
            agent_world(e);
            e.register(0x00db_60c0, words_slot);
            e.register(0x00db_4180, words_slot);
            e.register(0x00da_e3a0, add_points);
            let kinds = c.word(2);
            let shape_a = gsk_shape(e, c, kinds & 0xff);
            let shape_b = gsk_shape(e, c, kinds >> 8);
            let root = gsk_body(e, c, shape_b, 6, 0);
            let body_a = gsk_body(e, c, shape_a, 0, 0);
            let body_b = gsk_body(e, c, shape_b, 2, root);
            let settings = block(e, 0x30, &played_n(c, MF, 1, 12));
            e.mem.set_u32(settings + 0x10, c.word(0));
            // The threshold apart from the time of impact, so either side of it comes up.
            e.mem.set_u32(settings + 0xc, played(c, MF, 6));
            let owner = block(e, 0x70, &[0x5555_5555; 28]);
            words(e, owner + 8, &[played(c, MF, 7)]);
            e.mem.set_u32(owner + 0x60, settings);
            let pair = block(e, 0x70, &[body_a, body_b, 0, owner, 0x0bad_0002]);
            e.mem.set_u32(pair + 0x60, played(c, MF, 4));
            let counts = c.word(1);
            let data = block(e, 0x60, &[0x4444_4444; 24]);
            e.mem.set_u8(data + 0xb, c.word(3) as u8);
            words(e, data + 0xc, &[counts]);
            for k in 0..8u32 {
                e.mem
                    .set_u32(data + 0x10 + 4 * k, 0x0003_0001 + k * 0x0001_0001);
            }
            let entry = block(e, 4, &[0x9999_9999]);
            let input = block(e, 0x10, &played_n(c, MF, 3, 4));
            let collector = e.mem.alloc(0x3100);
            e.mem.set_u32(collector, 0x0123_4560);
            let list = if c.word(4) == 1 {
                let records = block(e, 0x10, &[0; 4]);
                block(e, 8, &[0, records])
            } else {
                0
            };
            e.mem.set_u32(collector + 0x3080, list);
            vec![pair, entry, data, input, collector]
        })
        .run()
        .assert_same();
    });
}

// ---- What is answered in place ----

/// The bodies answered in place (or called directly) because a vtable slot holds them, with their
/// last instruction's address in the exe: the height field's height and split slots (the child
/// shape), `bhkRigidBody::GetPosition` (the collision family's world-data update), the path
/// interpolator's update (the animation family's blends), `bhkCollisionObject::QKeyframe` (the base
/// world-data update) and the sphere's, the triangle's and the convex vertices shape's vertices (the
/// predictive agent).
const ANSWERED_IN_PLACE: [(u32, u32); 8] = [
    (0x00ca_fec0, 0x00ca_fee4),
    (0x00cb_0020, 0x00cb_0027),
    (0x00c8_d0f0, 0x00c8_d12a),
    (0x00a3_f120, 0x00a3_f2ed),
    (0x00c6_59a0, 0x00c6_59ca),
    (0x00cd_8080, 0x00cd_80b2),
    (0x00d2_0370, 0x00d2_03e5),
    (0x00d5_9060, 0x00d5_91c4),
];

/// The callees the family does in place, with no call: the filter's `__allshl`, `00624070` and its
/// layer read `0043b4d0`; the normalisation's `005611e0` and what it calls (`005612a0`, the dot
/// product `00561440`, the splat `00561240`, `006815c0` and the 16-byte copy `004a3c90`); the rows
/// times a vector `004b4ad0` with its row getter `004b4cf0`; the tree agent's jump `00d2d4b0`.
const DONE_IN_PLACE: [(u32, u32); 13] = [
    (0x00ec_7810, 0x00ec_782e),
    (0x0062_4070, 0x0062_40a6),
    (0x0043_b4d0, 0x0043_b4e2),
    (0x0056_11e0, 0x0056_123f),
    (0x0056_12a0, 0x0056_1438),
    (0x0056_1440, 0x0056_14f0),
    (0x0056_1240, 0x0056_1290),
    (0x0068_15c0, 0x0068_15cd),
    (0x004a_3c90, 0x004a_3cba),
    (0x004b_4ad0, 0x004b_4ce6),
    (0x004b_4cf0, 0x004b_4d05),
    (0x00d2_d4b0, 0x00d2_d4bc),
    (0x00cb_0020, 0x00cb_0027),
];

/// None of those bodies is one an extender wraps (`all_wraps`: extend.rs's and the game patches'
/// rows; JIP LN models its vtable hooks as wraps, so the slot still holds the plain body), holds an
/// extender's patch site (`all_sites`, the game patches' included), or is one a fix or plugin
/// registers over (`overridable.tsv`): an answer in place would skip what the game expects to run.
#[test]
fn havok_slot_answers_are_not_wrapped() {
    use engine_core::extend::{all_sites, all_wraps};
    let wrapped: Vec<u32> = all_wraps().map(|w| w.addr).collect();
    let sites: Vec<u32> = all_sites().map(|s| s.addr).collect();
    let overridable: Vec<u32> = include_str!("../../engine-core/data/overridable.tsv")
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .filter_map(|l| u32::from_str_radix(l.split('\t').next().unwrap_or_default(), 16).ok())
        .collect();
    for (start, last) in ANSWERED_IN_PLACE.iter().chain(DONE_IN_PLACE.iter()) {
        assert!(!wrapped.contains(start), "{start:08x} is wrapped");
        assert!(!overridable.contains(start), "{start:08x} is overridable");
        let site = sites.iter().find(|s| (*start..=*last).contains(s));
        assert!(site.is_none(), "{start:08x} holds a site: {site:x?}");
    }
}
