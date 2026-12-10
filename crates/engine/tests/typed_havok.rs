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
    self, agents, arrays, bodies, bounds, bv_shape, bv_tree_agent, bv_tree_agent3,
    caching_shape_phantom, capsule_capsule_agent, capsule_shape, capsule_triangle_agent,
    capsule_triangle_agent3, casts, chain_jacobian, character_context, constraint_motor, filter,
    gsk, height_field, hkdataobject_a, hkdataobject_b, hkdataobject_c, hkdataobject_d,
    hkdataobjectdict_a, hkdataobjectdict_b, hkdataobjectdict_c, hkdataobjectdict_d,
    hkdataobjectdict_e, hkdataobjectdict_f, hkdataobjectdict_g, hkdataobjectdict_h,
    hkdataobjectdict_i, hkdataobjectdict_j, hkdataobjectdict_k, hkdataobjectdict_l, hkpworld_a,
    hkpworld_b, hkpworld_c, hkpworld_d, hkpworld_e, hkpworld_f, hkpworld_g, hkpworld_h, hkpworld_i,
    hkpworld_j, hkpworld_k, keyframe, maths, mopp, motion, objects, shapes, solver, world,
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
    // Some objects share this vtable slot with a method of fewer arguments.
    let (x, y) = (
        a.get(1).copied().unwrap_or(0),
        a.get(2).copied().unwrap_or(0),
    );
    log(e, 0x34, x);
    log(e, 0x35, y);
    let base = f32::from_bits(e.mem.u32(a[0] + 4));
    ret_f(f64::from(base + x as i32 as f32))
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
    // Some objects share this vtable slot with a method of fewer arguments.
    let (x, y) = (
        a.get(1).copied().unwrap_or(0),
        a.get(2).copied().unwrap_or(0),
    );
    log(e, 0x1c, x);
    log(e, 0x1d, y);
    if let Some(&out) = a.get(3) {
        for k in 0..8 {
            let w = e.mem.u32(a[0] + 0x40 + 4 * k);
            e.mem.set_u32(out + 4 * k, w);
        }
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
    // The types; the count; the floats (the blend and the damping at the thread's precision; the
    // precisions round them apart only in havok_build_accumulators_rounding).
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

/// The memory router (its buffer cursor) and a profiling stream without room: a record would hold
/// the time stamp, the host's clock, which differs between runs, so the records' layouts (labels,
/// cursor steps) are not compared here; they are read against the exe instead.
fn agent_world(e: &mut Engine) {
    world(e);
    agent_bits(e);
}

/// [`agent_world`] past the common world: the router's and the stream's indices and blocks and
/// `TlsGetValue`.
fn agent_bits(e: &mut Engine) {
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
    .allow_nan_payloads()
    .max_calls(MAX_CALLS)
    .float_sweep(FLOAT_SWEEP)
    .goes_by_address(&[0x00c8_5750, 0x00cb_21e0])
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

/// A convex shape (0x60 bytes) whose vertices slot (0x3C) is the sphere's (0), the triangle's (1),
/// a stand-in (2) or the convex vertices shape's (3: its rotated vertices, three blocks of four, at
/// +0x40); its radius and corners from the case's floats.
fn gsk_shape(e: &mut Engine, c: &Case, kind: u32) -> u32 {
    let slots: &[(u32, u32)] = match kind {
        0 => &[(0x3c, 0x00cd_8080)],
        1 => &[(0x3c, 0x00d2_0370)],
        3 => &[(0x3c, 0x00d5_9060)],
        _ => &[],
    };
    let shape = object(e, 0x60, slots, &[0x0bad_0001]);
    e.mem.set_u32(shape + 0x10, played(c, MF, 5));
    for k in 0..4u32 {
        words(e, shape + 0x20 + 0x10 * k, &played_n(c, MF, k as usize, 4));
    }
    if kind == 3 {
        let rotated = block(e, 0x90, &played_n(c, MF, 2, 36));
        e.mem.set_u32(shape + 0x40, rotated);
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
                Input::Of(&[0x0100, 0x0001, 0x0202, 0x0000, 0x0300, 0x0003]),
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

// ---- Batch 5: the keyframed bodies, the collision object's transform, the shapes, the casts ----

/// The pages and constants the batch's functions read on top of [`motion_world`]'s: the keyframe's
/// scale (1), near distance (0.01), rotation and velocity tolerances (0.001), step (1/60) and the
/// vector of four -0.5; the collision object's translation tolerance; the strips' unset box value
/// (`FLT_MAX` as a double) and the empty box's fills; the supporting vertex's static (unset), its
/// lane numbers and step; the C runtime's SSE2 flag (the truncation's path) and its page at
/// `011c1000` (what its maths reads on a NaN).
fn body_world(e: &mut Engine) {
    motion_world(e);
    for page in [
        0x0101_3000,
        0x0104_d000,
        0x0104_e000,
        0x0109_5000,
        0x010c_6000,
        0x010d_0000,
        0x010d_9000,
        0x011a_f000,
        0x011c_1000,
        0x0127_0000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_u32(0x0126_81c8, ONE);
    e.mem.set_u32(0x010c_6090, 0x3c23_d70a);
    e.mem.set_u32(0x0109_59f4, 0x3a83_126f);
    e.mem.set_u32(0x0101_7d00, 0x3a83_126f);
    e.mem.set_u32(0x011a_fe64, 0x3c88_8889);
    e.mem.set_u64(0x0106_b798, 1.0e9f64.to_bits());
    words(e, 0x010c_71e0, &[0xbf00_0000; 4]);
    e.mem.set_u32(0x0101_3ea4, 0x3a83_126f);
    e.mem.set_u64(0x0104_e138, f64::from(f32::MAX).to_bits());
    e.mem.set_u32(0x0104_da48, 0x7f7f_ffff);
    e.mem.set_u32(0x0104_e148, 0xff7f_ffff);
    e.mem.set_u32(0x0126_8fb0, 0);
    words(
        e,
        0x010d_9fe0,
        &[HALF, 0x3fc0_0000, 0x4020_0000, 0x4060_0000],
    );
    words(e, 0x010d_0fa0, &[0x4080_0000; 4]);
    e.mem.set_u32(0x0127_0a6c, 1);
    e.register(0x00ec_a1d0, acos_slot);
    // `GetLastError`, which the C runtime's maths reaches on a NaN: no import runs in a Diff.
    e.register(0x00fd_f094, |_, _| ret(0));
    // The absolute value of a float (`00408840`, the rows' comparison): on a NaN the C runtime's
    // `fabs` sets `errno` through the thread's data, which no Diff engine has.
    e.register(0x0040_8840, |_, a| {
        ret_f(f64::from(f32::from_bits(a[0]).abs()))
    });
}

/// What the velocity setters' within test (`00561730`) calls, done in place: `006815c0`, the
/// subtraction, the absolute value, the splat, `CMPLEPS` and the sign mask test.
const VECTOR_OPS: [u32; 6] = [
    0x0068_15c0,
    0x0045_8a10,
    0x0045_8ad0,
    0x0045_89c0,
    0x0045_8a60,
    0x0045_8990,
];

/// The keyframe's in-place callees: the normalisation's ([`MOTION_IN_PLACE`]), the empty lock
/// (`00a29680`) and the within test's.
const KEYFRAME_IN_PLACE: [u32; 11] = [
    0x004b_4ad0,
    0x0056_11e0,
    0x0056_1440,
    0x0068_15c0,
    0x004a_3c90,
    0x00a2_9680,
    0x0045_8a10,
    0x0045_8ad0,
    0x0045_89c0,
    0x0045_8a60,
    0x0045_8990,
];

/// The other families' functions the keyframe's code calls (by address in these tests): the
/// character proxy (and the word at +8 its translation reads by a leaf call), the part at +0xE0, the linear and angular velocities, the relative rotation and
/// the Havok vector.
const KEYFRAME_FOREIGN: [u32; 7] = [
    0x0044_ddc0,
    0x004a_e750,
    0x009d_9f40,
    0x0056_0dc0,
    0x0056_0e50,
    0x00c7_4ac0,
    0x004a_3e00,
];

/// An `hkpRigidBody` (0x300 bytes): its world (with the keyframe word at +0x350 when `flag`, none
/// for `world` false), position, rotation (a unit quaternion), centres and velocities from the
/// floats at `f` (still: zero velocities), an island that is already active or not (`active`; not:
/// a world and motion type 0, so the island is activated) and its motion's vtable (`hkpMotion`'s
/// velocity setters, or stand-ins).
#[allow(clippy::too_many_arguments)]
fn entity(
    e: &mut Engine,
    c: &Case,
    f: usize,
    world: bool,
    flag: bool,
    still: bool,
    active: bool,
    real_motion: bool,
) -> u32 {
    let h = e.mem.alloc(0x300);
    let w = if world {
        let w = e.mem.alloc(0x360);
        e.mem.set_u32(w + 0x350, u32::from(flag));
        words(e, w + 0x305, &[0x0001_0203]);
        w
    } else {
        0
    };
    e.mem.set_u32(h + 8, w);
    words(e, h + 0x120, &played_n(c, f, 0, 4));
    words(e, h + 0x160, &[HALF; 4]);
    words(e, h + 0x140, &played_n(c, f, 2, 4));
    words(e, h + 0x170, &played_n(c, f, 4, 4));
    let velocity = if still {
        vec![0; 4]
    } else {
        played_n(c, f, 6, 4)
    };
    words(e, h + 0x1b0, &velocity);
    words(e, h + 0x1c0, &velocity);
    let island = block(e, 0x30, &[0; 12]);
    e.mem.set_u8(island + 0x26, if active { 4 } else { 0 });
    e.mem.set_u32(h + 0xcc, island);
    e.mem.set_u8(h + 0xe8, 0);
    let motion: &[(u32, u32)] = if real_motion {
        &[(0x40, 0x00c8_64b0), (0x44, 0x00c8_64d0)]
    } else {
        &[]
    };
    let vt = vtable(e, motion);
    e.mem.set_u32(h + 0xe0, vt);
    h
}

/// A `bhkRigidBody` (0x40 bytes) over `havok`: its getters' slots `bhkRigidBody`'s (0),
/// `bhkRigidBodyT`'s (1) or stand-ins answering a centre block (2); the local rotation (+0x20) and
/// offset (+0x30) from the floats at `f`.
fn rigid(e: &mut Engine, c: &Case, class: u32, havok: u32, f: usize) -> u32 {
    let slots: &[(u32, u32)] = match class {
        0 => &[
            (0xd4, 0x00c8_d0f0),
            (0xd8, 0x00c8_d130),
            (0xec, 0x00c8_d200),
            (0xf0, 0x00c8_d240),
        ],
        1 => &[
            (0xd4, 0x00cb_3370),
            (0xd8, 0x00cb_3200),
            (0xec, 0x00c8_d200),
            (0xf0, 0x00cb_32a0),
        ],
        _ => &[],
    };
    let centre = block(e, 0x10, &played_n(c, f, 3, 4));
    let body = object(e, 0x40, slots, &[centre, havok]);
    words(e, body + 0x20, &[0, 0, HALF, 0x3f5d_b3d7]);
    words(e, body + 0x30, &played_n(c, f, 5, 4));
    body
}

/// `GethkMaxLinearVelocity` (`00577b50`): logs the body, answers the float at `LOG + 0x3f90`.
fn max_velocity(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x7b50, a[0]);
    ret_f(f64::from(e.mem.f32(LOG + 0x3f90)))
}

#[test]
fn havok_apply_hard_keyframe() {
    // The body's class; its world (with the word, without, none); the keyframe far, near, near
    // and still, or with no step; the largest velocity (big, tiny); the speed limit (big, tiny);
    // the guard (none, its count 1 or 2); the floats.
    on_both(|word| {
        Diff::new(entry!(
            0x00c8_e160,
            keyframe::apply_hard_keyframe(Ptr, Ptr, Ptr, Ptr)
        ))
        .hk()
        .control_words(&[word])
        .goes_by_address(&KEYFRAME_FOREIGN)
        .ignore_calls(&KEYFRAME_IN_PLACE)
        .inputs(&inputs(&[
            &[
                Input::Of(&[0, 1, 2]),
                Input::Of(&[0, 1, 2]),
                Input::Of(&[0, 1, 2, 3]),
                Input::Of(&[0x4974_2400, 0x3a83_126f]),
                Input::Of(&[0, 1]),
                Input::Of(&[0, 1, 2]),
            ],
            &SWEPT8,
        ]))
        .max_cases(500)
        .setup(|e, c| {
            body_world(e);
            e.register(0x0057_7b50, max_velocity);
            e.register(0x0056_10f0, words_slot);
            e.register(0x0040_fbf0, words_slot);
            e.register(0x004a_3e00, words_slot);
            e.mem.set_u32(LOG + 0x3f90, c.word(3));
            if c.word(4) == 1 {
                e.mem.set_u64(0x0106_b798, 1.0e-6f64.to_bits());
            }
            let scenario = c.word(2);
            if scenario == 3 {
                e.mem.set_u32(0x011a_fe64, 0);
            }
            let world = c.word(1) != 2;
            let havok = entity(e, c, 6, world, c.word(1) == 0, scenario == 2, true, true);
            let body = rigid(e, c, c.word(0), havok, 6);
            let (position, rotation) = if scenario == 1 || scenario == 2 {
                (played_n(c, 6, 0, 4), vec![HALF; 4])
            } else {
                (played_n(c, 6, 1, 4), played_n(c, 6, 2, 4))
            };
            let position = block(e, 0x10, &position);
            let rotation = block(e, 0x10, &rotation);
            let guard = match c.word(5) {
                0 => 0,
                n => block(e, 8, &[0x1111, n]),
            };
            vec![body, position, rotation, guard]
        })
        .run()
        .assert_same();
    });
}

#[test]
fn havok_quaternion_axis() {
    // The quaternions (a negative fourth lane among them); the floats.
    Diff::new(entry!(0x00c7_4c90, keyframe::quaternion_axis(Ptr, Ptr)))
        .hk()
        .inputs(&inputs(&[&[Input::Of(&[4, 0, 1, 2, 3, 5])], &SWEPT8]))
        .max_cases(150)
        .setup(|e, c| {
            motion_world(e);
            let q = if c.word(0) == 5 {
                block(e, 0x10, &[HALF, MINUS_ONE, 0, 0xbf00_0000])
            } else {
                quaternion(e, c, c.word(0))
            };
            let out = block(e, 0x10, &[0x7777_7777; 4]);
            vec![q, out]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_within() {
    // The second vector the same, other floats or one lane a little off; the tolerance (0.001, 0, a
    // NaN); the floats.
    Diff::new(entry!(0x0056_1730, keyframe::within(Ptr, Ptr, f32) -> u32))
        .hk()
        .ignore_calls(&VECTOR_OPS)
        .inputs(&inputs(&[
            &[Input::Of(&[0, 1, 2]), Input::Of(&[0x3a83_126f, 0, NAN])],
            &SWEPT8,
        ]))
        .max_cases(150)
        .setup(|e, c| {
            motion_world(e);
            let a = floats(c, 2, 0, 4);
            let b = match c.word(0) {
                0 => a.clone(),
                1 => floats(c, 2, 4, 4),
                _ => {
                    let mut b = a.clone();
                    b[2] = (f32::from_bits(b[2]) + 0.0005).to_bits();
                    b
                }
            };
            vec![block(e, 0x10, &a), block(e, 0x10, &b), c.word(1)]
        })
        .run()
        .assert_same();
}

/// The rigid bodies' velocity setters' comparison: the new velocity the same as the current one,
/// other floats or a NaN; the island already active or activated (its world operation and the
/// motion's flags by address); the motion's setters real or stand-ins; the floats.
fn rigid_setter(diff: Diff) -> Diff {
    diff.hk()
        .goes_by_address(&KEYFRAME_FOREIGN)
        .ignore_calls(&VECTOR_OPS)
        .inputs(&inputs(&[
            &[
                Input::Of(&[0, 1, 2]),
                Input::Of(&[1, 0]),
                Input::Of(&[1, 0]),
            ],
            &SWEPT8,
        ]))
        .max_cases(150)
        .setup(|e, c| {
            body_world(e);
            e.register(0x00cb_5500, words_slot);
            let h = entity(e, c, 3, true, true, false, c.word(1) == 1, c.word(2) == 1);
            let v = match c.word(0) {
                0 => floats(c, 3, 6, 4),
                1 => floats(c, 3, 1, 4),
                _ => vec![NAN, 0, ONE, 0],
            };
            vec![h, block(e, 0x10, &v)]
        })
}

#[test]
fn havok_rigid_set_linear_velocity() {
    Diff::new(entry!(
        0x0056_16d0,
        keyframe::rigid_set_linear_velocity(Ptr, Ptr)
    ))
    .with(rigid_setter)
    .run()
    .assert_same();
}

#[test]
fn havok_rigid_set_angular_velocity() {
    Diff::new(entry!(
        0x0056_1800,
        keyframe::rigid_set_angular_velocity(Ptr, Ptr)
    ))
    .with(rigid_setter)
    .run()
    .assert_same();
}

/// The bodies' velocity setters' comparison: a body with an entity or none (its word +8 0); the
/// velocity the current one or other floats; the floats.
fn object_setter(diff: Diff) -> Diff {
    diff.hk()
        .goes_by_address(&KEYFRAME_FOREIGN)
        .ignore_calls(&KEYFRAME_IN_PLACE)
        .inputs(&inputs(&[
            &[Input::Of(&[1, 0]), Input::Of(&[1, 0])],
            &SWEPT8,
        ]))
        .max_cases(100)
        .setup(|e, c| {
            body_world(e);
            let h = entity(e, c, 2, true, true, false, true, true);
            let body = block(
                e,
                0x10,
                &[0x5555_5555, 0, if c.word(0) == 1 { h } else { 0 }],
            );
            let v = if c.word(1) == 1 {
                floats(c, 2, 6, 4)
            } else {
                floats(c, 2, 3, 4)
            };
            vec![body, block(e, 0x10, &v)]
        })
}

#[test]
fn havok_object_set_linear_velocity() {
    Diff::new(entry!(
        0x0056_1690,
        keyframe::object_set_linear_velocity(Ptr, Ptr)
    ))
    .with(object_setter)
    .run()
    .assert_same();
}

#[test]
fn havok_object_set_angular_velocity() {
    Diff::new(entry!(
        0x0056_17c0,
        keyframe::object_set_angular_velocity(Ptr, Ptr)
    ))
    .with(object_setter)
    .run()
    .assert_same();
}

/// `bhkRigidBodyT`'s getters' comparison: a body with a Havok body, without one, or none; its
/// rotation slot the class's own or a stand-in; the floats.
fn rigid_t(diff: Diff) -> Diff {
    diff.hk()
        .goes_by_address(&[0x00c7_4ac0])
        .inputs(&inputs(&[
            &[Input::Of(&[0, 1, 2]), Input::Of(&[1, 2])],
            &SWEPT8,
        ]))
        .max_cases(100)
        .setup(|e, c| {
            body_world(e);
            let havok = entity(e, c, 2, true, true, false, true, true);
            let body = match c.word(0) {
                2 => 0,
                k => {
                    let b = rigid(e, c, c.word(1), havok, 2);
                    if k == 1 {
                        e.mem.set_u32(b + 8, 0);
                    }
                    b
                }
            };
            vec![body, block(e, 0x10, &[0x7777_7777; 4])]
        })
}

#[test]
fn havok_rigid_t_rotation() {
    Diff::new(entry!(
        0x00cb_3200,
        bodies::rigid_t_rotation(Ptr, Ptr) -> Ptr
    ))
    .with(rigid_t)
    // Not without a body: the exe reads its local rotation (+0x20) anyway.
    .inputs(&inputs(&[
        &[Input::Of(&[0, 1]), Input::Of(&[1, 2])],
        &SWEPT8,
    ]))
    .run()
    .assert_same();
}

#[test]
fn havok_rigid_t_position() {
    Diff::new(entry!(
        0x00cb_3370,
        bodies::rigid_t_position(Ptr, Ptr) -> Ptr
    ))
    .with(rigid_t)
    .run()
    .assert_same();
}

/// An `NiNode`-like scene object (0xA0 bytes) with its parent (+0x18, a world transform at +0x68
/// from the floats at `f`, or none) and its world transform (+0x68 rotation, +0x8C translation).
fn scene_object(e: &mut Engine, c: &Case, f: usize, parent: bool) -> u32 {
    let scene = block(e, 0xa0, &[0x3333_3333; 40]);
    let parent = if parent {
        let p = block(e, 0xa0, &[0; 40]);
        words(e, p + 0x68, &[ONE, 0, 0, 0, ONE, 0, 0, 0, ONE]);
        words(e, p + 0x8c, &floats(c, f, 0, 3));
        words(e, p + 0x98, &[ONE]);
        p
    } else {
        0
    };
    e.mem.set_u32(scene + 0x18, parent);
    words(e, scene + 0x68, &[ONE, 0, 0, 0, ONE, 0, 0, 0, ONE]);
    words(e, scene + 0x8c, &floats(c, f, 3, 3));
    scene
}

/// The transform hook (`01267b68`'s target): logs its words.
const HOOK: u32 = 0x00ff_1000;

#[test]
fn havok_set_transform() {
    // A scene object or none; the flags (local and notify bits); the parent; every transform
    // reported or not; the rotation and the translation the same or not; the hook; the floats.
    Diff::new(entry!(0x00c6_bbb0, objects::set_transform(Ptr, Ptr)))
        .hk()
        // The dispatch family's transform maths and the leaves their translations call.
        .goes_by_address(&[
            0x004b_4880,
            0x0062_c250,
            0x0049_e2f0,
            0x0041_6870,
            0x0068_15c0,
        ])
        .inputs(&inputs(&[
            &[
                Input::Of(&[1, 0]),
                Input::Of(&[0x0c, 0x04, 0x08, 0]),
                Input::Of(&[1, 0]),
                Input::Of(&[0, 1]),
                Input::Of(&[0, 1, 2, 3]),
                Input::Of(&[1, 0]),
            ],
            &SWEPT8,
        ]))
        .max_cases(300)
        .setup(|e, c| {
            body_world(e);
            e.register(HOOK, words_slot);
            e.mem
                .set_u32(0x0126_7b68, if c.word(5) == 1 { HOOK } else { 0 });
            e.mem.set_u8(0x0126_7b6c, c.word(3) as u8);
            let scene = if c.word(0) == 1 {
                scene_object(e, c, 6, c.word(2) == 1)
            } else {
                0
            };
            let o = object(e, 0x20, &[], &[0, scene, c.word(1)]);
            let changed = c.word(4);
            let rotation = if changed & 1 == 0 {
                vec![ONE, 0, 0, 0, ONE, 0, 0, 0, ONE]
            } else {
                played_n(c, 6, 0, 9)
            };
            let translation = if changed & 2 == 0 && scene != 0 {
                (0..3).map(|k| e.mem.u32(scene + 0x8c + 4 * k)).collect()
            } else {
                floats(c, 6, 5, 3)
            };
            let t = block(e, 0x34, &rotation);
            words(e, t + 0x24, &translation);
            words(e, t + 0x30, &[ONE]);
            vec![o, t]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_rotations_match() {
    // The second rotation the same, a little off in one row, or other floats; the tolerance; the
    // floats.
    Diff::new(entry!(
        0x00c6_b5f0,
        objects::rotations_match(Ptr, Ptr, f32) -> bool
    ))
    .hk()
    .goes_by_address(&[0x0049_e2f0])
    .inputs(&inputs(&[
        &[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0x3a83_126f, 0])],
        &SWEPT8,
    ]))
    .max_cases(150)
    .setup(|e, c| {
        body_world(e);
        let a = played_n(c, 2, 0, 9);
        let mut b = a.clone();
        match c.word(0) {
            1 => b[7] = (f32::from_bits(b[7]) + 0.5).to_bits(),
            2 => b[1] = (f32::from_bits(b[1]) + 0.0001).to_bits(),
            3 => b = played_n(c, 2, 3, 9),
            _ => {}
        }
        vec![block(e, 0x24, &a), block(e, 0x24, &b), c.word(1)]
    })
    .run()
    .assert_same();
}

/// A world object with three properties (keys 5, 7 and 5; values from the floats) at +0x78 and
/// their count at +0x7C (`count`).
fn properties(e: &mut Engine, c: &Case, count: u32) -> u32 {
    let o = block(e, 0x80, &[0x5555_5555; 32]);
    let data = e.mem.alloc(0x30);
    for (k, key) in (0u32..).zip([5u32, 7, 5]) {
        words(
            e,
            data + 0x10 * k,
            &[
                key,
                0xdead,
                eight(c, 2, k as usize),
                eight(c, 2, k as usize + 3),
            ],
        );
    }
    e.mem.set_u32(o + 0x78, data);
    e.mem.set_u32(o + 0x7c, count);
    o
}

#[test]
fn havok_get_property() {
    // The count (some, none, negative); the key (found first, found later, missing); the floats.
    Diff::new(entry!(
        0x00c6_d840,
        bodies::get_property(Ptr, Ptr, u32, u32) -> Ptr
    ))
    .hk()
    .inputs(&inputs(&[
        &[Input::Of(&[3, 0, u32::MAX, 2]), Input::Of(&[5, 7, 9])],
        &SWEPT8,
    ]))
    .max_cases(100)
    .setup(|e, c| {
        world(e);
        let o = properties(e, c, c.word(0));
        let out = block(e, 8, &[0x7777_7777; 2]);
        vec![o, out, c.word(1), 0x1234]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_world_object_property() {
    // An object or none; the key; the floats (negative values sign-extend).
    Diff::new(entry!(
        0x00c8_5ef0,
        bodies::world_object_property(Ptr, u32, u32) -> Ptr
    ))
    .hk()
    .inputs(&inputs(&[
        &[Input::Of(&[1, 0]), Input::Of(&[5, 7, 9])],
        &SWEPT8,
    ]))
    .max_cases(100)
    .setup(|e, c| {
        world(e);
        let o = if c.word(0) == 1 {
            properties(e, c, 3)
        } else {
            0
        };
        let out = block(e, 8, &[0x7777_7777; 2]);
        vec![out, o, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_proxy_world() {
    // A proxy or none; its phantom (+0x30) or none.
    Diff::new(entry!(0x00ca_c0f0, bodies::proxy_world(Ptr) -> u32))
        .hk()
        .inputs(&[Input::Of(&[1, 0]), Input::Of(&[1, 0])])
        .setup(|e, c| {
            world(e);
            let phantom = block(e, 0x10, &[0, 0, 0x0bad_0003]);
            let proxy = block(e, 0x40, &[0x5555_5555; 16]);
            e.mem
                .set_u32(proxy + 0x30, if c.word(1) == 1 { phantom } else { 0 });
            let this = block(e, 0x10, &[0, 0, if c.word(0) == 1 { proxy } else { 0 }]);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_un_mark_write_and_release() {
    // The object's slots answer its word +4; release's null.
    Diff::new(entry!(0x00ca_c110, bodies::un_mark_write(Ptr) -> u32))
        .hk()
        .inputs(&[Input::Of(&[0x1234, 0])])
        .setup(|e, c| {
            world(e);
            vec![object(e, 0x10, &[], &[c.word(0)])]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00cf_cc20, bodies::release(Ptr)))
        .hk()
        .inputs(&[Input::Of(&[1, 0])])
        .setup(|e, c| {
            world(e);
            let o = object(e, 0x10, &[], &[0x55]);
            vec![if c.word(0) == 1 { o } else { 0 }]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_flags_masked() {
    Diff::new(entry!(0x0062_1270, bodies::flags_masked(u32, u32) -> u32))
        .hk()
        .inputs(&[
            Input::Of(&[0x0800, 0xffff_ffff, 0]),
            Input::Of(&[0x800, 0x7f]),
        ])
        .setup(|e, c| {
            world(e);
            vec![block(e, 8, &[0x1111, c.word(0)]), c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_clear_count() {
    // The list's count; the empty loop over it done in place.
    Diff::new(entry!(0x0062_6870, bodies::clear_count(Ptr)))
        .hk()
        .ignore_calls(&[0x0062_6790])
        .inputs(&[Input::Of(&[3, 0, 0x8000_0000])])
        .setup(|e, c| {
            world(e);
            vec![block(e, 8, &[0x1234_5678, c.word(0)])]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_empty_loop() {
    Diff::new(entry!(0x0062_6790, bodies::empty_loop(u32, i32)))
        .hk()
        .inputs(&[Input::Word, Input::Of(&[3, 0, u32::MAX])])
        .run()
        .assert_same();
}

#[test]
fn havok_set_transformed_pos() {
    Diff::new(entry!(
        0x00c7_f640,
        maths::set_transformed_pos(Ptr, Ptr, Ptr)
    ))
    .hk()
    .inputs(&SWEPT8)
    .max_cases(80)
    .setup(|e, c| {
        world(e);
        let transform = block(e, 0x40, &floats(c, 0, 1, 16));
        let vector = block(e, 0x10, &floats(c, 0, 3, 4));
        vec![block(e, 0x10, &[0x7777_7777; 4]), transform, vector]
    })
    .run()
    .assert_same();
}

/// The approximate comparisons' set-up: a transform from the floats, the second the same, a little
/// off in one column's lane, off in a fourth lane only, or off in the translation; the epsilon.
fn approximately(diff: Diff) -> Diff {
    diff.hk()
        .inputs(&inputs(&[
            &[
                Input::Of(&[0, 1, 2, 3, 4]),
                Input::Of(&[0x3a83_126f, 0, NAN]),
            ],
            &SWEPT8,
        ]))
        .max_cases(200)
        .setup(|e, c| {
            motion_world(e);
            let a = floats(c, 2, 0, 16);
            let mut b = a.clone();
            let nudge = |w: u32, by: f32| (f32::from_bits(w) + by).to_bits();
            match c.word(0) {
                1 => b[5] = nudge(b[5], 0.0005),
                2 => b[3] = nudge(b[3], 0.5),
                3 => b[13] = nudge(b[13], 0.5),
                4 => b[9] = nudge(b[9], 0.5),
                _ => {}
            }
            let out = block(e, 4, &[0x7777_7777]);
            vec![block(e, 0x40, &a), out, block(e, 0x40, &b), c.word(1)]
        })
}

#[test]
fn havok_matrix_approximately_equal() {
    Diff::new(entry!(
        0x00cd_4e00,
        maths::matrix_approximately_equal(Ptr, Ptr, Ptr, f32) -> Ptr
    ))
    .with(approximately)
    .run()
    .assert_same();
}

#[test]
fn havok_transform_approximately_equal() {
    Diff::new(entry!(
        0x00cb_2160,
        maths::transform_approximately_equal(Ptr, Ptr, Ptr, f32) -> Ptr
    ))
    .ignore_calls(&[0x00cd_4e00])
    .with(approximately)
    .run()
    .assert_same();
}

#[test]
fn havok_strips_aabb() {
    // The box made before or not; its transform the same or not; its scale the same or not; the
    // vertex count (some, none); the floats.
    Diff::new(entry!(0x00ca_37e0, shapes::strips_aabb(Ptr, Ptr, f32, Ptr)))
        .hk()
        .ignore_calls(&[0x00c7_f640, 0x00cd_4e00])
        .inputs(&inputs(&[
            &[
                Input::Of(&[1, 0]),
                Input::Of(&[1, 0]),
                Input::Of(&[1, 0]),
                Input::Of(&[4, 0, 1]),
            ],
            &SWEPT8,
        ]))
        .max_cases(250)
        .setup(|e, c| {
            body_world(e);
            let shape = block(e, 0xb0, &[0x5555_5555; 44]);
            let transform = floats(c, 4, 0, 16);
            let stored = if c.word(1) == 1 {
                transform.clone()
            } else {
                floats(c, 4, 3, 16)
            };
            words(e, shape + 0x20, &stored);
            let made = if c.word(0) == 1 {
                floats(c, 4, 5, 8)
            } else {
                vec![0x7f7f_ffff; 8]
            };
            words(e, shape + 0x60, &made);
            words(e, shape + 0x90, &floats(c, 4, 1, 4));
            let box_scale = if c.word(2) == 1 {
                eight(c, 4, 1)
            } else {
                eight(c, 4, 6)
            };
            e.mem.set_u32(shape + 0x80, box_scale);
            e.mem.set_u32(shape + 0xa0, eight(c, 4, 7));
            let count = c.word(3);
            let vertices = e.mem.alloc(0x40);
            for k in 0..12u32 {
                let w = if k == 4 {
                    0x7f80_0001
                } else {
                    eight(c, 4, k as usize + 2)
                };
                e.mem.set_u32(vertices + 4 * k, w);
            }
            let data = block(e, 0x30, &[0x4444_4444; 12]);
            e.mem.set_u32(data + 0xc, count);
            e.mem.set_u32(data + 0x18, vertices);
            e.mem.set_u32(shape + 0x84, data);
            let out = block(e, 0x20, &[0x7777_7777; 8]);
            vec![shape, block(e, 0x40, &transform), eight(c, 4, 3), out]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_convex_supporting_vertex() {
    // The blocks (none, one, two, three); the static made before or not; the floats.
    Diff::new(entry!(
        0x00d5_8ee0,
        shapes::convex_supporting_vertex(Ptr, Ptr, Ptr)
    ))
    .hk()
    .goes_by_address(&[0x00ec_62c0])
    .inputs(&inputs(&[
        &[Input::Of(&[2, 0, 1, 3]), Input::Of(&[0, 1])],
        &SWEPT8,
    ]))
    .max_cases(200)
    .setup(|e, c| {
        body_world(e);
        if c.word(1) == 1 {
            e.mem.set_u32(0x0126_8fb0, 1);
            words(e, 0x0126_8fa0, &[MINUS_ONE; 4]);
        }
        let rotated = e.mem.alloc(0x90);
        for k in 0..36u32 {
            e.mem
                .set_u32(rotated + 4 * k, eight(c, 2, k as usize * 3 % 8));
        }
        let shape = block(e, 0x70, &[0x5555_5555; 28]);
        e.mem.set_u32(shape + 0x40, rotated);
        e.mem.set_u32(shape + 0x44, c.word(0));
        let direction = block(e, 0x10, &floats(c, 2, 1, 4));
        vec![shape, direction, block(e, 0x10, &[0x7777_7777; 4])]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_convex_sphere_count() {
    Diff::new(entry!(0x00d5_8d10, shapes::convex_sphere_count(Ptr) -> u32))
        .hk()
        .inputs(&[Input::Of(&[7, 0])])
        .setup(|e, c| {
            world(e);
            let shape = block(e, 0x70, &[0x5555_5555; 28]);
            e.mem.set_u32(shape + 0x4c, c.word(0));
            vec![shape]
        })
        .run()
        .assert_same();
}

// ---- The agent dispatch ----

/// `hkAgentMachine_processTransformedShapes` (`00cfe1d0`): logs its words, answers the body.
fn first_word(e: &mut Engine, a: &[u32]) -> Ret {
    for w in a.iter().take(5) {
        log(e, 0xe1d0, *w);
    }
    ret(a[0])
}

/// A motion (0x100 bytes) from the floats at `f` (its sweep at +0x40, +0x50, +0x5C, +0x9C, +0xA0).
fn motion(e: &mut Engine, c: &Case, f: usize, shift: usize) -> u32 {
    let m = e.mem.alloc(0x100);
    for k in 0..64u32 {
        e.mem
            .set_u32(m + 4 * k, played(c, f, shift + k as usize * 5));
    }
    m
}

#[test]
fn havok_process_agent() {
    // The entry's type (2, 4, 6, 10, 12, none); its time against the input's; the restart state;
    // the input's limit (low, high); the pass-on byte; the agent (a stand-in, the tree agent, the
    // predictive agent, REVIEW-1291 N2); the floats.
    on_both(|word| {
        Diff::new(entry!(0x00cf_edd0, agents::process_agent(Ptr, Ptr, Ptr)))
            .allow_nan_payloads()
            .max_calls(MAX_CALLS)
            .float_sweep(FLOAT_SWEEP)
            .goes_by_address(&[0x00cb_22f0, 0x00d2_d890, 0x00d4_1a30])
            .control_words(&[word])
            .inputs(&inputs(&[
                &[
                    Input::Of(&[4, 2, 6, 10, 12, 3]),
                    Input::Of(&[1, 0]),
                    Input::Of(&[1, 0]),
                    Input::Of(&[0xc2c8_0000, 0x42c8_0000]),
                    Input::Of(&[1, 0]),
                    Input::Of(&[0, 1, 2]),
                ],
                &SWEPT8,
            ]))
            .max_cases(600)
            .setup(|e, c| {
                body_world(e);
                agent_bits(e);
                e.register(0x00cf_e1d0, first_word);
                e.register(0x00cf_1510, words_slot);
                e.register(0x00d2_d4f0, query_tree);
                e.register(0x00db_60c0, words_slot);
                e.register(0x00db_4180, words_slot);
                e.register(0x00da_4aa0, words_slot);
                e.mem.set_u32(LOG + 0x3f80, 3);
                let dispatcher = e.mem.alloc(0x1800);
                // The predictive agent runs from a swept entry (types 4 and 12), with a collision input.
                let swept = c.word(0) == 4 || c.word(0) == 12;
                let agent = match c.word(5) {
                    1 => 0x00d2_d890,
                    2 if swept => 0x00d4_1a30,
                    _ => VT_FN + 0x40,
                };
                for record in [0u32, 0x50] {
                    words(e, dispatcher + record + 0x16b8, &[VT_FN + 0x48]);
                    words(e, dispatcher + record + 0x16d8, &[VT_FN + 0x44]);
                    words(e, dispatcher + record + 0x16dc, &[agent]);
                }
                let leaves = object(e, 0x10, &[], &[0x0bad_cafe]);
                let (motion_a, motion_b) = (motion(e, c, 6, 0), motion(e, c, 6, 1));
                let first = block(e, 0x10, &[leaves, 0, motion_a, 0]);
                let second = block(e, 0x10, &[leaves, 0, motion_b, 0]);
                let entry = e.mem.alloc(0x80);
                e.mem.set_u8(entry, c.word(0) as u8);
                e.mem.set_u8(entry + 1, 1);
                e.mem.set_u8(entry + 2, c.word(4) as u8);
                words(e, entry + 8, &[0x0bad_0004, 0, first, second]);
                let time = played(c, 6, 2);
                e.mem
                    .set_u32(entry + 0x18, if c.word(1) == 1 { time } else { ONE });
                words(e, entry + 0x20, &played_n(c, 6, 3, 4));
                e.mem.set_u32(entry + 0x2c, played(c, 6, 4));
                let object6 = object(e, 0x10, &[], &[0x66]);
                e.mem.set_u32(
                    entry + 0x20,
                    if c.word(0) == 6 {
                        object6
                    } else {
                        played(c, 6, 3)
                    },
                );
                let state = block(e, 0x20, &[0; 8]);
                e.mem.set_u32(state + 0x10, c.word(2));
                let ctx = e.mem.alloc(0x70);
                e.mem.set_u32(ctx, dispatcher);
                e.mem.set_u32(ctx + 8, c.word(3));
                words(e, ctx + 0x50, &[time, played(c, 6, 5), played(c, 6, 6)]);
                e.mem.set_u32(ctx + 0x60, state);
                let output = block(e, 0x10, &[0x0300_3f00, 0x0bad_0005]);
                vec![entry, ctx, output]
            })
            .run()
            .assert_same();
    });
}

// ---- The ray casts ----

/// A shape's own ray cast (slot 0x20, `(&hit, input, &output)`): logs its words; with the word +4
/// set, a hit: the flag byte 1, the normal and the fraction from the shape's +0x20 and +0x30.
fn cast_slot(e: &mut Engine, a: &[u32]) -> Ret {
    for w in a.iter().take(4) {
        log(e, 0x2020, *w);
    }
    if e.mem.u32(a[0] + 4) != 0 {
        e.mem.set_u8(a[1], 1);
        for k in 0..5u32 {
            let w = e.mem.u32(a[0] + 0x20 + 4 * k);
            e.mem.set_u32(a[3] + 4 * k, w);
        }
    }
    ret(0)
}

/// A shape for the casts: a convex shape (`00c9e2a0` in its slot 0x24, its own cast [`cast_slot`]
/// hitting or not), the terrain's tree (`00d26b30`, its collection's height field `00d260d0`) or a
/// stand-in; the hit's normal and fraction from the floats at `f`.
fn cast_shape(e: &mut Engine, c: &Case, kind: u32, f: usize) -> u32 {
    let field = object(e, 0x20, &[(0x24, 0x00d2_60d0)], &[0x7f]);
    let collection = block(e, 0x20, &[0x5555_5555; 8]);
    e.mem.set_u32(collection + 0x18, field);
    let (slots, hit): (&[(u32, u32)], u32) = match kind {
        0 => (&[(0x24, 0x00c9_e2a0), (0x20, VT_FN + 0x80)], 1),
        1 => (&[(0x24, 0x00c9_e2a0), (0x20, VT_FN + 0x80)], 0),
        2 => (&[(0x24, 0x00d2_6b30)], 0),
        _ => (&[], 0),
    };
    let shape = object(e, 0x40, slots, &[hit]);
    e.mem.set_u32(shape + 0x18, collection);
    words(e, shape + 0x20, &played_n(c, f, 0, 4));
    e.mem.set_u32(shape + 0x30, played(c, f, 4));
    shape
}

/// A collidable (0x20 bytes) on `shape` with a transform from the floats at `f` and a parent chain
/// `depth` long (their shape keys 0x100 + level).
fn cast_collidable(e: &mut Engine, c: &Case, shape: u32, f: usize, depth: u32) -> u32 {
    let transform = block(e, 0x40, &played_n(c, f, 1, 16));
    let mut parent = 0;
    for level in 0..depth {
        parent = block(e, 0x10, &[0x5555_5555, 0x100 + level, 0, parent]);
    }
    block(e, 0x20, &[shape, 0x0bad_0006, transform, parent])
}

/// A collector: the closest-hit collector's `addRayHit` in slot 0 or a stand-in; its fraction
/// (+4, +0x20) from `fraction`.
fn collector(e: &mut Engine, real: bool, fraction: u32) -> u32 {
    let slots: &[(u32, u32)] = if real { &[(0, 0x00ca_9440)] } else { &[] };
    let c = object(e, 0x70, slots, &[fraction]);
    e.mem.set_u32(c + 0x20, fraction);
    c
}

/// The casts' common set-up: the stand-ins of what stays by address.
fn cast_world(e: &mut Engine) {
    body_world(e);
    agent_bits(e);
    e.register(VT_FN + 0x80, cast_slot);
    e.register(0x00d2_4b50, words_slot);
}

/// The casts' inputs: the shape's kind; the collector real or not; the parent chain; the floats.
const CAST_KINDS: [Input; 3] = [
    Input::Of(&[0, 1, 2, 3]),
    Input::Of(&[1, 0]),
    Input::Of(&[0, 1, 3]),
];

#[test]
fn havok_add_broad_phase_handle() {
    // The handle's offset to its collidable; no shape; the filter's answer; the shape's kind.
    Diff::new(entry!(
        0x00cb_f710,
        casts::add_broad_phase_handle(Ptr, Ptr, u32) -> f32
    ))
    .hk()
    .inputs(&inputs(&[
        &[
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[1, 0]),
            Input::Of(&[0, 1, 3]),
            Input::Of(&[1, 0]),
            Input::Of(&[0, 1]),
            Input::Of(&[0x10, 0xe0]),
        ],
        &SWEPT8,
    ]))
    .max_cases(300)
    .setup(|e, c| {
        cast_world(e);
        let shape = cast_shape(e, c, c.word(0), 6);
        let source = cast_collidable(e, c, shape, 6, c.word(2));
        // The handle at +0x20 of an area, its collidable 0x10 after it or 0x20 before it.
        let area = e.mem.alloc(0x60);
        let handle = area + 0x20;
        let offset = c.word(5);
        let collidable = handle.wrapping_add(offset as u8 as i8 as i32 as u32);
        for k in 0..4u32 {
            let w = e.mem.u32(source + 4 * k);
            e.mem.set_u32(collidable + 4 * k, w);
        }
        if c.word(4) == 1 {
            e.mem.set_u32(collidable, 0);
        }
        e.mem.set_u8(handle + 5, offset as u8);
        let answer = block(e, 4, &[c.word(3)]);
        let filter = object(e, 0x10, &[], &[answer]);
        let rays = block(e, 0x60, &played_n(c, 6, 2, 24));
        words(e, rays + 0x50, &[0x1234, 0x5678]);
        // Ray 1's result: the collector, 0x80 past the results' base.
        let result = collector(e, c.word(1) == 1, played(c, 6, 5));
        let caster = block(e, 0x50, &[0x5555_5555, rays, filter, result - 0x80, 0x80]);
        vec![caster, handle, 1]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_phantom_cast_ray() {
    // The shape's kind (one collidable, then one with no shape); the collector; the input's filter
    // flag and the world's filter; the floats.
    Diff::new(entry!(0x00cf_2510, casts::phantom_cast_ray(Ptr, Ptr, u32)))
        .hk()
        .inputs(&inputs(&[
            &CAST_KINDS,
            &[
                Input::Of(&[1, 0]),
                Input::Of(&[1, 0]),
                Input::Of(&[2, 0, 1]),
            ],
            &SWEPT8,
        ]))
        .max_cases(250)
        .setup(|e, c| {
            cast_world(e);
            let shape = cast_shape(e, c, c.word(0), 6);
            let a = cast_collidable(e, c, shape, 6, c.word(2));
            let b = cast_collidable(e, c, 0, 6, 0);
            let list = block(e, 8, &[a, b]);
            let filter = block(e, 0x20, &[0x0bad_0007]);
            let world = block(e, 0x80, &[0; 32]);
            e.mem
                .set_u32(world + 0x7c, if c.word(4) == 1 { filter } else { 0 });
            let phantom = block(e, 0x100, &[0x5555_5555; 64]);
            e.mem.set_u32(phantom + 8, world);
            e.mem.set_u32(phantom + 0xd0, list);
            e.mem.set_u32(phantom + 0xd4, c.word(5));
            let input = block(e, 0x28, &played_n(c, 6, 3, 8));
            e.mem.set_u8(input + 0x20, c.word(3) as u8);
            e.mem.set_u32(input + 0x24, 0x0001_0203);
            let collector = collector(e, c.word(1) == 1, played(c, 6, 6));
            vec![phantom, input, collector]
        })
        .run()
        .assert_same();
}

/// The shapes' casts with a collector: the shape's kind, the collector, the body's chain; the
/// floats.
fn shape_cast(diff: Diff) -> Diff {
    diff.hk()
        .inputs(&inputs(&[&CAST_KINDS, &SWEPT8]))
        .max_cases(150)
        .setup(|e, c| {
            cast_world(e);
            let shape = cast_shape(e, c, c.word(0), 3);
            let body = cast_collidable(e, c, shape, 3, c.word(2));
            let input = block(e, 0x28, &played_n(c, 3, 2, 10));
            let collector = collector(e, c.word(1) == 1, played(c, 3, 6));
            vec![shape, input, body, collector]
        })
}

#[test]
fn havok_tree_cast() {
    Diff::new(entry!(0x00d2_6b30, casts::tree_cast(Ptr, u32, u32, u32)))
        .with(shape_cast)
        .run()
        .assert_same();
}

#[test]
fn havok_field_cast() {
    Diff::new(entry!(0x00d2_60d0, casts::field_cast(Ptr, Ptr, u32, Ptr)))
        .with(shape_cast)
        .run()
        .assert_same();
}

#[test]
fn havok_convex_cast() {
    Diff::new(entry!(0x00c9_e2a0, casts::convex_cast(Ptr, u32, Ptr, Ptr)))
        .with(shape_cast)
        .run()
        .assert_same();
}

/// The closest-hit collector's stored fraction choices that name the hit's own fraction and both at
/// +0 (markers, not floats).
const TIE: u32 = 1;
const BOTH_ZERO: u32 = 2;

#[test]
fn havok_closest_add_hit() {
    // The stored fraction above, below, a NaN, the hit's own (a tie: the first hit stays) or both at
    // +0 (REVIEW-1291 L1); the body chain; the floats.
    Diff::new(entry!(0x00ca_9440, casts::closest_add_hit(Ptr, Ptr, Ptr)))
        .hk()
        .inputs(&inputs(&[
            &[
                Input::Of(&[0x7f7f_ffff, 0, NAN, TIE, BOTH_ZERO]),
                Input::Of(&[0, 1, 3]),
            ],
            &SWEPT8,
        ]))
        .max_cases(150)
        .setup(|e, c| {
            world(e);
            let own = match c.word(0) {
                BOTH_ZERO => 0,
                _ => played(c, 2, 1) & 0x7fff_ffff,
            };
            let stored = match c.word(0) {
                TIE => own,
                BOTH_ZERO => 0,
                w => w,
            };
            let collector = collector(e, true, stored);
            let body = cast_collidable(e, c, 0, 2, c.word(1));
            let hit = block(e, 0x20, &played_n(c, 2, 0, 8));
            e.mem.set_u32(hit + 0x10, own);
            vec![collector, body, hit]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_shape_keys() {
    // The chain's depth; the most keys.
    Diff::new(entry!(
        0x00cf_0860,
        casts::shape_keys(Ptr, i32, Ptr) -> i32
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 2, 5]), Input::Of(&[8, 2, 1, 0])])
    .setup(|e, c| {
        world(e);
        let mut parent = 0;
        for level in 0..c.word(0) {
            parent = block(e, 0x10, &[0x5555_5555, 0x100 + level, 0, parent]);
        }
        let body = block(e, 0x10, &[0, 0x99, 0, parent]);
        let keys = block(e, 0x28, &[0x7777_7777; 10]);
        vec![keys, c.word(1), body]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_layer_of_and_biped_layer() {
    Diff::new(entry!(0x0043_b4d0, filter::layer_of(Ptr) -> u32))
        .hk()
        .inputs(&[Input::Of(INFOS)])
        .setup(|e, c| {
            world(e);
            vec![block(e, 4, &[c.word(0)])]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0062_4070, filter::biped_layer(Ptr) -> bool))
        .hk()
        .ignore_calls(&[0x0043_b4d0])
        .inputs(&[Input::Of(INFOS)])
        .setup(|e, c| {
            world(e);
            vec![block(e, 4, &[c.word(0)])]
        })
        .run()
        .assert_same();
}

// ---- What is answered in place ----

/// The bodies answered in place (or called directly) because a vtable slot holds them, with their
/// last instruction's address in the exe: the height field's height and split slots (the child
/// shape), `bhkRigidBody::GetPosition` (the collision family's world-data update), the path
/// interpolator's update (the animation family's blends), `bhkCollisionObject::QKeyframe` (the base
/// world-data update) and the sphere's, the triangle's and the convex vertices shape's vertices (the
/// predictive agent).
const ANSWERED_IN_PLACE: [(u32, u32); 28] = [
    (0x00ca_fec0, 0x00ca_fee4),
    (0x00cb_0020, 0x00cb_0027),
    (0x00c8_d0f0, 0x00c8_d12a),
    (0x00a3_f120, 0x00a3_f2ed),
    (0x00c6_59a0, 0x00c6_59ca),
    (0x00cd_8080, 0x00cd_80b2),
    (0x00d2_0370, 0x00d2_03e5),
    (0x00d5_9060, 0x00d5_91c4),
    // Batch 5: the bodies' getters (the keyframe, `bhkRigidBodyT`'s position), the motions'
    // velocity setters, the shapes' casts and the closest-hit collector, the agents in the
    // dispatcher's table.
    (0x00c8_d130, 0x00c8_d16c),
    (0x00cb_3370, 0x00cb_3476),
    (0x00cb_3200, 0x00cb_3249),
    (0x00c8_d200, 0x00c8_d23c),
    (0x00c8_d240, 0x00c8_d27c),
    (0x00c8_64b0, 0x00c8_64c8),
    (0x00c8_64d0, 0x00c8_64e8),
    (0x00d2_6b30, 0x00d2_6b40),
    (0x00d2_60d0, 0x00d2_6110),
    (0x00c9_e2a0, 0x00c9_e336),
    (0x00ca_9440, 0x00ca_94b2),
    (0x00d4_1a30, 0x00d4_1ebf),
    (0x00d2_d890, 0x00d2_d9c1),
    // Batch 6: the height field's box, the entity listener's body test, the motion's position setter,
    // the triangle's and the convex vertices shape's supporting vertex, the MOPP shape's cast and
    // `bhkRigidBodyT`'s world centre of mass.
    (0x00d2_49f0, 0x00d2_4b41),
    (0x00c9_a430, 0x00c9_a45d),
    (0x00c8_63e0, 0x00c8_63f8),
    (0x00d2_0270, 0x00d2_036d),
    (0x00d5_8ee0, 0x00d5_9051),
    (0x00d5_4720, 0x00d5_4803),
    (0x00cb_32a0, 0x00cb_3301),
];

/// The callees the family does in place, with no call: the filter's `__allshl`, `00624070` and its
/// layer read `0043b4d0`; the normalisation's `005611e0` and what it calls (`005612a0`, the dot
/// product `00561440`, the splat `00561240`, `006815c0` and the 16-byte copy `004a3c90`); the rows
/// times a vector `004b4ad0` with its row getter `004b4cf0`; the tree agent's jump `00d2d4b0`.
const DONE_IN_PLACE: [(u32, u32); 28] = [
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
    // Batch 5: the empty lock, the within test's vector steps, the matrix comparison, the empty
    // loop and `setTransformedPos` (the strips' box).
    (0x00a2_9680, 0x00a2_9680),
    (0x0045_8a10, 0x0045_8a5c),
    (0x0045_8ad0, 0x0045_8b1d),
    (0x0045_89c0, 0x0045_8a06),
    (0x0045_8a60, 0x0045_8ac8),
    (0x0045_8990, 0x0045_89bf),
    (0x00cd_4e00, 0x00cd_4e86),
    (0x0062_6790, 0x0062_67b3),
    (0x00c7_f640, 0x00c7_f68d),
    // Batch 7: the solver's vector callees (`00c6ccc0`, `00c6cce0`, `00891060`, `005dbf20`,
    // `hkVector4::setMul3`) and its byte copy and table byte (`00d921c0`, `00d921d0`).
    (0x00c6_ccc0, 0x00c6_ccdf),
    (0x00c6_cce0, 0x00c6_ccff),
    (0x0089_1060, 0x0089_10bf),
    (0x005d_bf20, 0x005d_bf65),
    (0x00c7_f750, 0x00c7_f796),
    (0x00d9_21c0, 0x00d9_21cc),
    (0x00d9_21d0, 0x00d9_21de),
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

// ---- Batch 6: the boxes, the terrain tree's query, the MOPP entries, the GSK pieces, the bodies'
// setters and the world's casts ----

/// A page the batch's stand-ins read their answers from (set by each test).
const KNOBS: u32 = 0x0310_0000;

/// The batch's common world: [`body_world`], the profiling and router bits, the knobs' page, the
/// half lanes (`010c71d0`), the unit vector (`010c7170`), the lane mask (`012684b0`, `.data`), the
/// mantissa bias (`011b3ce0`, `.data`), the default capsule radius (`010c72bc`) and the camera point
/// (`011f4288`).
fn batch_world(e: &mut Engine) {
    body_world(e);
    agent_bits(e);
    e.map(KNOBS, 0x1000);
    e.map(0x011f_4000, 0x1000);
    // The force controller's first step and "no delay" (`010c8ae4`, `010241b0`) and the MOPP range (`01091c00`).
    e.map(0x0102_4000, 0x1000);
    e.map(0x0109_1000, 0x1000);
    e.mem.set_u32(0x010c_8ae4, 0x3c83_126f);
    e.mem.set_u64(0x0102_41b0, 0xc7ef_ffff_e000_0000);
    e.mem.set_u64(0x0109_1c00, 0x4170_0000_0000_0000);
    words(e, 0x010c_71d0, &[HALF; 4]);
    words(e, 0x010c_7170, &[ONE; 4]);
    words(e, 0x0126_84b0, &[!0, !0, !0, 0]);
    words(e, 0x011b_3ce0, &[0x4780_0000; 4]);
    words(e, 0x010c_72bc, &[0x3e4c_cccd]);
    words(
        e,
        0x011f_4288,
        &[0x3f00_0000, 0xbf00_0000, ONE, 0x3e80_0000],
    );
    // The router's allocator (the router's block +0x10).
    let allocator = allocator(e);
    e.mem.set_u32(LOG + 0x3f10, allocator);
}

/// A function called by address: logs its words and the eight words at its second (a record on
/// the stack, compared by what it holds); answers 0.
fn record_slot(e: &mut Engine, a: &[u32]) -> Ret {
    for w in a {
        log(e, 0xfffc, *w);
    }
    if let Some(r) = a.get(1) {
        for k in 0..8 {
            let w = e.mem.u32(r.wrapping_add(4 * k));
            log(e, 0xfffb, w);
        }
    }
    ret(0)
}

/// An allocator: reallocation (slot 0x14, `(data, old bytes, &bytes)`) grants 8 bytes more and
/// answers the block at `KNOBS + 0x100`; allocation (slot 0xc, `(&bytes)`) grants what was asked and
/// answers the block at `KNOBS + 0x200`; free (slot 0x10) logs.
fn allocator(e: &mut Engine) -> u32 {
    let o = object(e, 0x20, &[], &[]);
    let vt = e.mem.u32(o);
    e.mem.set_u32(vt + 0x14, 0x00ff_3014);
    e.mem.set_u32(vt + 0xc, 0x00ff_300c);
    e.register(0x00ff_3014, |e, a| {
        for w in a {
            log(e, 0x3014, *w);
        }
        let asked = e.mem.u32(a[3]);
        e.mem.set_u32(a[3], asked.wrapping_add(8));
        ret(KNOBS + 0x100)
    });
    e.register(0x00ff_300c, |e, a| {
        for w in a {
            log(e, 0x300c, *w);
        }
        ret(KNOBS + 0x200)
    });
    o
}

#[test]
fn havok_calc_aabb() {
    // The box written over its own centre or apart; the floats.
    Diff::new(entry!(
        0x00d2_6230,
        bounds::calc_aabb(Ptr, Ptr, Ptr, f32, Ptr)
    ))
    .hk()
    .inputs(&inputs(&[&[Input::Of(&[0, 1])], &SWEPT8]))
    .max_cases(60)
    .setup(|e, c| {
        motion_world(e);
        let transform = block(e, 0x40, &played_n(c, 1, 0, 16));
        let half = block(e, 0x10, &played_n(c, 1, 3, 4));
        let centre = block(e, 0x20, &played_n(c, 1, 5, 4));
        let out = if c.word(0) == 1 {
            centre
        } else {
            block(e, 0x20, &[0x5555_5555; 8])
        };
        vec![transform, half, centre, played(c, 1, 7), out]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_convex_aabb() {
    // The floats: the radius, the box, the transform and the tolerance.
    Diff::new(entry!(0x00d5_91d0, bounds::convex_aabb(Ptr, Ptr, f32, Ptr)))
        .hk()
        .inputs(&SWEPT8)
        .max_cases(40)
        .setup(|e, c| {
            motion_world(e);
            let shape = block(e, 0x40, &[0x5555_5555; 16]);
            e.mem.set_u32(shape + 0x10, played(c, 0, 2));
            words(e, shape + 0x20, &played_n(c, 0, 4, 8));
            let transform = block(e, 0x40, &played_n(c, 0, 1, 16));
            let out = block(e, 0x20, &[0x5555_5555; 8]);
            vec![shape, transform, played(c, 0, 6), out]
        })
        .run()
        .assert_same();
}

/// A height field for the boxes and the tree: the height slot real (`00cafec0`, its samples from
/// the floats at `f`) or a stand-in ([`height_slot`]), the box slot real (`00d249f0`) or a stand-in
/// copying the eight words at +0x80; `columns` by `rows` samples, the height scale (+0x24), the
/// middle (+0x18), the extents (+0x50) with the range (+0x54) negative or not, the cell scale
/// (+0x30, 2.0) and offset (+0x40, the floats).
#[allow(clippy::too_many_arguments)]
fn height_field_object(
    e: &mut Engine,
    c: &Case,
    f: usize,
    real_height: bool,
    real_box: bool,
    columns: u32,
    rows: u32,
    computed: bool,
) -> u32 {
    let mut slots = vec![];
    if real_height {
        slots.push((0x34, 0x00ca_fec0));
    }
    if real_box {
        slots.push((0x1c, 0x00d2_49f0));
    }
    let o = object(e, 0xa0, &slots, &[played(c, f, 0)]);
    e.mem.set_u32(o + 0x10, columns);
    e.mem.set_u32(o + 0x14, rows);
    e.mem.set_u32(o + 0x18, played(c, f, 1));
    e.mem
        .set_u32(o + 0x24, (played(c, f, 2) & 0x807f_ffff) | 0x3f80_0000);
    words(e, o + 0x30, &[0x4000_0000, ONE, 0x4000_0000, ONE]);
    words(e, o + 0x40, &played_n(c, f, 3, 4));
    words(e, o + 0x50, &played_n(c, f, 4, 4));
    let range = if computed {
        played(c, f, 5) & !SIGN
    } else {
        MINUS_ONE
    };
    e.mem.set_u32(o + 0x54, range);
    // The real height's samples (12 bytes, the height +8), rows + 2 by columns + 1, and its rows and
    // bias.
    let count = (rows + 2) * (columns + 1);
    let samples = e.mem.alloc(12 * count + 12);
    for k in 0..count {
        e.mem
            .set_u32(samples + 12 * k + 8, played(c, f, k as usize % 7));
    }
    e.mem.set_u32(o + 0x60, samples);
    e.mem.set_u32(o + 0x64, rows);
    e.mem.set_u32(o + 0x68, played(c, f, 6));
    // The stand-in box.
    words(e, o + 0x80, &played_n(c, f, 1, 8));
    o
}

/// The box stand-in of [`height_field_object`]: logs its words, copies the eight words at +0x80.
fn field_box_slot(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x1c1c, a[1]);
    log(e, 0x1c1d, a[2]);
    for k in 0..8 {
        let w = e.mem.u32(a[0] + 0x80 + 4 * k);
        e.mem.set_u32(a[3] + 4 * k, w);
    }
    ret(0)
}

#[test]
fn havok_field_aabb() {
    // The height real or a stand-in; the columns and rows; the range computed or not; the floats.
    Diff::new(entry!(0x00d2_49f0, bounds::field_aabb(Ptr, Ptr, f32, Ptr)))
        .hk()
        .inputs(&inputs(&[
            &[
                Input::Of(&[1, 0]),
                Input::Of(&[3, 0, 1]),
                Input::Of(&[2, 0, 4]),
                Input::Of(&[0, 1]),
            ],
            &SWEPT8,
        ]))
        .max_cases(150)
        .setup(|e, c| {
            batch_world(e);
            let field = height_field_object(
                e,
                c,
                4,
                c.word(0) == 1,
                false,
                c.word(1),
                c.word(2),
                c.word(3) == 1,
            );
            let transform = block(e, 0x40, &played_n(c, 4, 2, 16));
            let out = block(e, 0x20, &[0x5555_5555; 8]);
            vec![field, transform, played(c, 4, 7), out]
        })
        .run()
        .assert_same();
}

/// Box corners for the terrain's query: below the grid, inside it, past it, a NaN.
const CORNERS: &[u32] = &[0xc040_0000, 0x3e80_0000, 0x3fe0_0000, 0x4020_0000, NAN];
const FAR_CORNERS: &[u32] = &[0x3f00_0000, 0x4010_0000, ONE, 0x4110_0000];

/// A terrain collection (radius +0x20 from the floats, its height field +0x18) and a query box; the
/// height field's own box real (`boxes` 0), a stand-in around the whole grid (1) or from the floats
/// (2).
fn terrain(e: &mut Engine, c: &Case, f: usize, real_height: bool, boxes: u32) -> (u32, u32) {
    e.register(VT_FN + 0x1c, field_box_slot);
    let field = height_field_object(e, c, f, real_height, boxes == 0, 6, 5, false);
    if boxes == 1 {
        let (low, high) = (0xc2c8_0000, 0x42c8_0000);
        words(e, field + 0x80, &[low, low, low, 0, high, high, high, 0]);
    }
    let collection = block(e, 0x40, &[0x5555_5555; 16]);
    e.mem.set_u32(collection + 0x18, field);
    e.mem.set_u32(collection + 0x20, played(c, f, 6) & !SIGN);
    let low = c.word(0);
    let high = c.word(1);
    let aabb = block(e, 0x20, &[low, MINUS_ONE, low, 0, high, ONE, high, 0]);
    (collection, aabb)
}

#[test]
fn havok_query_extents() {
    // The box's low and high corners; the height field's box ([`terrain`]); the lane mask; the floats.
    Diff::new(entry!(
        0x00d2_6940,
        bounds::query_extents(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> Ptr
    ))
    .hk()
    .inputs(&inputs(&[
        &[
            Input::Of(CORNERS),
            Input::Of(FAR_CORNERS),
            Input::Of(&[1, 0, 2]),
            Input::Of(&[0, 1]),
        ],
        &SWEPT8,
    ]))
    .max_cases(200)
    .setup(|e, c| {
        batch_world(e);
        if c.word(3) == 1 {
            words(e, 0x0126_84b0, &[!0, 0, !0, !0]);
        }
        let (collection, aabb) = terrain(e, c, 4, false, c.word(2));
        let found = block(e, 4, &[0x5555_5555]);
        let cells = block(e, 0x10, &[0x7777_7777; 4]);
        vec![
            found,
            aabb,
            collection,
            cells,
            cells + 4,
            cells + 8,
            cells + 12,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_tree_query_aabb() {
    // The corners; the height real or a stand-in; the rejection test on or off; the most keys; the
    // height field's box; the floats.
    Diff::new(entry!(
        0x00d2_6ba0,
        bounds::tree_query_aabb(Ptr, Ptr, Ptr, i32) -> i32
    ))
    .hk()
    .inputs(&inputs(&[
        &[
            Input::Of(CORNERS),
            Input::Of(FAR_CORNERS),
            Input::Of(&[1, 0]),
            Input::Of(&[1, 0]),
            Input::Of(&[40, 0, 3, u32::MAX]),
            Input::Of(&[1, 0, 2]),
        ],
        &SWEPT8,
    ]))
    .max_cases(250)
    .setup(|e, c| {
        batch_world(e);
        let (collection, aabb) = terrain(e, c, 6, c.word(2) == 1, c.word(5));
        // The box's bottom and top against the samples: some above, some below.
        e.mem.set_u32(aabb + 4, played(c, 6, 2));
        e.mem.set_u32(aabb + 0x14, played(c, 6, 3));
        let tree = block(e, 0x30, &[0x5555_5555; 12]);
        e.mem.set_u32(tree + 0x18, collection);
        e.mem.set_u8(tree + 0x20, c.word(3) as u8);
        let keys = block(e, 0x100, &[0x7777_7777; 64]);
        vec![tree, aabb, keys, c.word(4)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_next_key() {
    // Keys: even, odd inside, at the last column, at the last row; columns and rows.
    Diff::new(entry!(0x00d2_63a0, bounds::next_key(Ptr, u32) -> u32))
        .hk()
        .inputs(&[
            Input::Of(&[
                0x0000_0000,
                0x0000_0001,
                0x0000_0009,
                0x0004_0009,
                0x0003_0009,
                0x0004_0003,
                0xffff_ffff,
                0x0002_000a,
            ]),
            Input::Of(&[6, 1, 0]),
            Input::Of(&[5, 1, 0]),
        ])
        .setup(|e, c| {
            world(e);
            let field = block(e, 0x20, &[0; 8]);
            e.mem.set_u32(field + 0x10, c.word(1));
            e.mem.set_u32(field + 0x14, c.word(2));
            let container = block(e, 0x10, &[0x5555_5555, 0, field, 0]);
            vec![container, c.word(0)]
        })
        .run()
        .assert_same();
}

/// A MOPP code description: the origin (+0x10, from the floats at `f`), the scale (+0x1c), the code
/// (+0x20; its first byte the marker 0x0d or not) and its size.
fn mopp_code(e: &mut Engine, c: &Case, f: usize, marker: bool) -> u32 {
    let bytes = block(e, 0x10, &[if marker { 0x0d } else { 0x0201 }]);
    let code = block(e, 0x30, &[0; 12]);
    words(e, code + 0x10, &played_n(c, f, 0, 3));
    e.mem
        .set_u32(code + 0x1c, (played(c, f, 3) & 0x007f_ffff) | 0x4100_0000);
    e.mem.set_u32(code + 0x20, bytes);
    e.mem.set_u32(code + 0x24, 0x40);
    code
}

#[test]
fn havok_obb_query_aabb() {
    // The marker; REVIEW-1299 L1's fixed case (origin 0x33000001, scale 11.5, corner
    // 1.0: the low bound 10 at 24 bits, 11 at 53) or not; the floats (the corners' integers at the
    // thread's precision).
    on_both(|word| {
        Diff::new(entry!(
            0x00dd_1da0,
            mopp::obb_query_aabb(Ptr, Ptr, Ptr, Ptr)
        ))
        .hk()
        .control_words(&[word])
        .inputs(&inputs(&[
            &[Input::Of(&[1, 0]), Input::Of(&[0, 1])],
            &SWEPT8,
        ]))
        .max_cases(80)
        .setup(|e, c| {
            world(e);
            e.register(0x00dd_1400, record_slot);
            let code = mopp_code(e, c, 2, c.word(0) == 1);
            let bounds = block(e, 0x20, &played_n(c, 2, 2, 8));
            if c.word(1) == 1 {
                e.mem.set_u32(code + 0x10, 0x3300_0001);
                e.mem.set_u32(code + 0x1c, 0x4138_0000);
                e.mem.set_u32(bounds, ONE);
            }
            let machine = block(e, 0x40, &[0x5555_5555; 16]);
            vec![machine, code, bounds, 0x0bad_0001]
        })
        .run()
        .assert_same();
    });
}

/// The tree walk of the box query (`00dd1400`): logs [`record_slot`]'s way, gives the output array
/// (`[this]`) the size at `KNOBS` and clears its "don't free" flag when `KNOBS + 4` says so.
fn walk_slot(e: &mut Engine, a: &[u32]) -> Ret {
    record_slot(e, a);
    let array = e.mem.u32(a[0]);
    let size = e.mem.u32(KNOBS);
    e.mem.set_u32(array + 4, size);
    if e.mem.u32(KNOBS + 4) == 1 {
        let flags = e.mem.u32(array + 8);
        e.mem.set_u32(array + 8, flags & 0x7fff_ffff);
    }
    ret(0)
}

#[test]
fn havok_shape_query_aabb() {
    // The hits' count; the flag cleared (the block freed) or not; the floats.
    on_both(|word| {
        Diff::new(entry!(
            0x00d5_4810,
            mopp::shape_query_aabb(Ptr, Ptr, u32, u32) -> u32
        ))
        .hk()
        .control_words(&[word])
        .inputs(&inputs(&[
            &[Input::Of(&[2, 0]), Input::Of(&[1, 0])],
            &SWEPT8,
        ]))
        .max_cases(80)
        .setup(|e, c| {
            batch_world(e);
            e.register(0x00dd_1400, walk_slot);
            e.mem.set_u32(KNOBS, c.word(0));
            e.mem.set_u32(KNOBS + 4, c.word(1));
            let bytes = block(e, 0x10, &[0x0d]);
            let shape = block(e, 0x40, &[0x5555_5555; 16]);
            e.mem.set_u32(shape + 0x18, bytes);
            e.mem.set_u32(shape + 0x1c, 0x40);
            words(e, shape + 0x20, &played_n(c, 2, 0, 3));
            e.mem
                .set_u32(shape + 0x2c, (played(c, 2, 3) & 0x007f_ffff) | 0x4100_0000);
            let aabb = block(e, 0x20, &played_n(c, 2, 4, 8));
            let buffer = block(e, 0x40, &[0; 16]);
            vec![shape, aabb, buffer, 0x10]
        })
        .run()
        .assert_same();
    });
}

/// The ray walk (`00dd1f30`): logs its words and the twelve words of the segment record
/// (`[a1]`, its scale +0x14 and the segment from +0x20).
fn ray_walk_slot(e: &mut Engine, a: &[u32]) -> Ret {
    for w in a {
        log(e, 0x1f30, *w);
    }
    for k in 0..12 {
        let w = e.mem.u32(a[1] + 0x14 + 4 * k);
        log(e, 0x1f31, w);
    }
    ret(0)
}

#[test]
fn havok_long_ray() {
    // The marker; the floats.
    Diff::new(entry!(
        0x00dd_2ed0,
        mopp::long_ray(Ptr, u32, Ptr, Ptr, u32, Ptr)
    ))
    .hk()
    .inputs(&inputs(&[&[Input::Of(&[1, 0])], &SWEPT8]))
    .max_cases(60)
    .setup(|e, c| {
        world(e);
        e.register(0x00dd_1f30, ray_walk_slot);
        let code = mopp_code(e, c, 1, c.word(0) == 1);
        let ray = block(e, 0x28, &played_n(c, 1, 1, 8));
        words(e, ray + 0x20, &[0x0102_0304, 0x0001_0203]);
        let collector = block(e, 0x10, &[0x5555_5555, played(c, 1, 6)]);
        let machine = block(e, 0x70, &[0x5555_5555; 28]);
        vec![machine, 0x0bad_0002, code, ray, 0x0bad_0003, collector]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_shape_cast_ray() {
    // A child or none; the floats.
    Diff::new(entry!(
        0x00d5_4720,
        mopp::shape_cast_ray(Ptr, u32, Ptr, u32)
    ))
    .hk()
    .inputs(&inputs(&[&[Input::Of(&[1, 0])], &SWEPT8]))
    .max_cases(60)
    .setup(|e, c| {
        batch_world(e);
        e.register(0x00dd_1f30, ray_walk_slot);
        let bytes = block(e, 0x10, &[0x0d]);
        let child = if c.word(0) == 1 {
            block(e, 0x20, &[0x5555_5555; 8])
        } else {
            0
        };
        let shape = block(e, 0x40, &[0x5555_5555; 16]);
        e.mem.set_u32(shape + 0x18, bytes);
        e.mem.set_u32(shape + 0x1c, 0x40);
        words(e, shape + 0x20, &played_n(c, 1, 0, 3));
        e.mem
            .set_u32(shape + 0x2c, (played(c, 1, 3) & 0x007f_ffff) | 0x4100_0000);
        e.mem.set_u32(shape + 0x34, child);
        let input = block(e, 0x28, &played_n(c, 1, 2, 8));
        let body = block(e, 0x10, &[0x5555_5555, 0, 0x0bad_0004, 0]);
        let collector = block(e, 0x10, &[0x5555_5555, played(c, 1, 5)]);
        vec![shape, input, body, collector]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_convert_feature() {
    // The simplices' sizes; the floats.
    Diff::new(entry!(0x00da_9880, gsk::convert_feature(Ptr, Ptr, Ptr)))
        .hk()
        .inputs(&inputs(&[
            &[Input::Of(&[1, 2, 3]), Input::Of(&[1, 2])],
            &SWEPT8,
        ]))
        .max_cases(60)
        .setup(|e, c| {
            world(e);
            let gsk = block(e, 0x140, &[0x5555_5555; 80]);
            words(e, gsk, &[c.word(0), c.word(1)]);
            words(e, gsk + 0x20, &played_n(c, 2, 0, 4));
            words(e, gsk + 0xa0, &played_n(c, 2, 2, 4));
            words(e, gsk + 0x130, &played_n(c, 2, 4, 4));
            let feature = block(e, 0x10, &played_n(c, 2, 5, 4));
            let out = block(e, 0x30, &[0x7777_7777; 12]);
            vec![gsk, feature, out]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_export_cache() {
    // The simplices' sizes (0 to 4); the ids from the case's words.
    Diff::new(entry!(0x00da_9790, gsk::export_cache(Ptr, Ptr)))
        .hk()
        .inputs(&[
            Input::Of(&[1, 2, 3, 0, 4]),
            Input::Of(&[3, 1, 2, 0]),
            Input::Of(&[0x0003_0001, 0x0001_0003, 0x0002_0002, 0x0007_0005]),
            Input::Of(&[0x0000_0009, 0x0004_0004, 0x0001_0008]),
        ])
        .setup(|e, c| {
            world(e);
            let gsk = block(e, 0x140, &[0x5555_5555; 80]);
            words(e, gsk, &[c.word(0), c.word(1)]);
            for k in 0..4u32 {
                let a = c.word(2).rotate_left(5 * k) & 0x000f_000f;
                let b = c.word(3).rotate_left(3 * k) & 0x000f_000f;
                e.mem.set_u16(gsk + 0x2c + 0x10 * k, (a ^ (a >> 16)) as u16);
                e.mem.set_u16(gsk + 0xec + 0x10 * k, (b ^ (b >> 16)) as u16);
            }
            let cache = block(e, 0x10, &[0x7777_7777; 4]);
            vec![gsk, cache]
        })
        .run()
        .assert_same();
}

/// The GSK solver (`00daad40`, `(object, A, B, transform, result)`): logs its words, writes the
/// result (the four words at `KNOBS + 0x10`), the object's simplex sizes and changed flag (the
/// words at `KNOBS`, `+4`, `+8`) and the two simplex vectors the closest point's second and third
/// arms read (object `+0xa0` and `+0x130`, from `KNOBS + 0x20` and `+0x30`), so that each arm reads
/// words of its own.
fn feature_slot(e: &mut Engine, a: &[u32]) -> Ret {
    for w in a {
        log(e, 0xad40, *w);
    }
    for k in 0..4 {
        let w = e.mem.u32(KNOBS + 0x10 + 4 * k);
        e.mem.set_u32(a[4] + 4 * k, w);
        let second = e.mem.u32(KNOBS + 0x20 + 4 * k);
        e.mem.set_u32(a[0] + 0xa0 + 4 * k, second);
        let third = e.mem.u32(KNOBS + 0x30 + 4 * k);
        e.mem.set_u32(a[0] + 0x130 + 4 * k, third);
    }
    let [first, second, changed] = [0u32, 4, 8].map(|k| e.mem.u32(KNOBS + k));
    words(e, a[0], &[first, second]);
    e.mem.set_u32(a[0] + 0x14, changed);
    ret(0)
}

/// A shape's vertices stand-in (slot 0x3c, `(this, ids, count, out)`): logs its words and writes, for
/// each id, the four words at `KNOBS + 0x80` plus 0x10 times the id's low three bits (REVIEW-1299 N3:
/// the first arm's vertex is not zero, so an offset moved onto another zero area shows).
fn vertices_slot(e: &mut Engine, a: &[u32]) -> Ret {
    for w in a {
        log(e, 0x3c3c, *w);
    }
    let count = a[2].min(8);
    for i in 0..count {
        let id = u32::from(e.mem.u16(a[1] + 2 * i)) & 7;
        for k in 0..4 {
            let w = e.mem.u32(KNOBS + 0x80 + 0x10 * id + 4 * k);
            e.mem.set_u32(a[3] + 0x10 * i + 4 * k, w);
        }
    }
    ret(0)
}

/// A convex shape for the GSK pieces: the sphere's vertices (`00cd8080`) or a stand-in in slot 0x3c;
/// the radius (+0x10) from `radius`.
fn closest_shape(e: &mut Engine, real: bool, radius: u32) -> u32 {
    let slots: &[(u32, u32)] = if real { &[(0x3c, 0x00cd_8080)] } else { &[] };
    let o = object(e, 0x40, slots, &[1]);
    e.mem.set_u32(o + 0x10, radius);
    o
}

#[test]
fn havok_closest_point() {
    // The cache's sizes; the solved sizes; the cache changed or not; the shapes' vertices real or
    // stand-ins; the limit above the gap or not; REVIEW-1299 L1's fixed gap or not; the floats
    // (the gap at the thread's precision; the stand-ins' vertices, N3).
    on_both(|word| {
        Diff::new(entry!(
            0x00da_bca0,
            gsk::closest_point(Ptr, Ptr, Ptr, Ptr) -> u32
        ))
        .hk()
        .control_words(&[word])
        .inputs(&inputs(&[
            &[
                Input::Of(&[0x0201, 0x0103, 0x0301]),
                Input::Of(&[1, 2, 3]),
                Input::Of(&[1, 2]),
                Input::Of(&[1, 0]),
                Input::Of(&[1, 0]),
                Input::Of(&[0x4120_0000, 0xc120_0000, NAN]),
                Input::Of(&[0, 1]),
            ],
            &SWEPT8,
        ]))
        .max_cases(250)
        .setup(|e, c| {
            batch_world(e);
            e.register(0x00da_ad40, feature_slot);
            e.register(VT_FN + 0x3c, vertices_slot);
            for k in 0..8u32 {
                words(e, KNOBS + 0x80 + 0x10 * k, &played_n(c, 7, k as usize, 4));
            }
            words(e, KNOBS, &[c.word(1), c.word(2), c.word(3)]);
            words(e, KNOBS + 0x10, &played_n(c, 7, 0, 4));
            words(e, KNOBS + 0x20, &played_n(c, 7, 3, 8));
            let real = c.word(4) == 1;
            let a = closest_shape(e, real, played(c, 7, 4) & !SIGN);
            let b = closest_shape(e, real, played(c, 7, 5) & !SIGN);
            let transform = block(e, 0x40, &played_n(c, 7, 1, 16));
            let motion = block(e, 0x40, &played_n(c, 7, 2, 16));
            let record = block(e, 0x14, &[transform, motion, a, b, c.word(5)]);
            if c.word(6) == 1 {
                // REVIEW-1299 L1: the gap ((1.0 - 0x33000001) - 0x33000000) is 0x3f7ffffe at 24
                // bits, 0x3f7fffff at 53; the limit 10.0 above it.
                e.mem.set_u32(KNOBS + 0x1c, ONE);
                e.mem.set_u32(a + 0x10, 0x3300_0001);
                e.mem.set_u32(b + 0x10, 0x3300_0000);
                e.mem.set_u32(record + 0x10, 0x4120_0000);
            }
            let cache = block(e, 0x10, &[0x0002_0001, 0x0004_0003, 0, 0]);
            let sizes = c.word(0);
            e.mem.set_u8(cache + 8, sizes as u8);
            e.mem.set_u8(cache + 9, (sizes >> 8) as u8);
            e.mem.set_u8(cache + 0xa, 0x31);
            let normal = block(e, 0x10, &[0x7777_7777; 4]);
            let point = block(e, 0x10, &[0x7777_7777; 4]);
            vec![record, cache, normal, point]
        })
        .run()
        .assert_same();
    });
}

#[test]
fn havok_init_triangle() {
    // The triangle as a general shape or not; shape A a real triangle (its vertices and supporting
    // vertex) or stand-ins; A's dimension count; the floats.
    Diff::new(entry!(0x00da_fe70, gsk::init_triangle(Ptr, Ptr, Ptr, Ptr)))
        .hk()
        .inputs(&inputs(&[
            &[
                Input::Of(&[0, 1]),
                Input::Of(&[1, 0]),
                Input::Of(&[2, 3, 4, 9]),
            ],
            &SWEPT8,
        ]))
        .max_cases(120)
        .setup(|e, c| {
            batch_world(e);
            e.register(0x00da_fcd0, words_slot);
            let triangle = block(e, 0x50, &[0x5555_5555; 20]);
            e.mem.set_u8(triangle + 0x17, c.word(0) as u8);
            for k in 0..3u32 {
                words(
                    e,
                    triangle + 0x20 + 0x10 * k,
                    &played_n(c, 3, k as usize, 4),
                );
            }
            let slots: &[(u32, u32)] = if c.word(1) == 1 {
                &[(0x3c, 0x00d2_0370), (0x38, 0x00d2_0270)]
            } else {
                &[]
            };
            // Shape A: a triangle (its corners from the floats, no extrusion) answering its dimension
            // count from +4.
            let a = object(e, 0x70, slots, &[c.word(2)]);
            e.mem.set_u32(a + 0x10, played(c, 3, 5) & !SIGN);
            e.mem.set_u32(a + 0x14, 0);
            for k in 0..3u32 {
                words(e, a + 0x20 + 0x10 * k, &played_n(c, 3, k as usize + 3, 4));
            }
            words(e, a + 0x50, &[0, 0, 0, 0]);
            let transform = block(e, 0x40, &played_n(c, 3, 2, 16));
            let cache = block(e, 0x10, &[0x7777_7777; 4]);
            vec![cache, a, triangle, transform]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_closest_segments() {
    // The second segment as it comes, parallel to the first or a point; the floats (the parameters
    // at the thread's precision).
    on_both(|word| {
        Diff::new(entry!(
            0x00d2_2e40,
            gsk::closest_segments(Ptr, Ptr, Ptr, Ptr, Ptr) -> u32
        ))
        .hk()
        .control_words(&[word])
        .inputs(&inputs(&[&[Input::Of(&[0, 1, 2])], &SWEPT8]))
        .max_cases(80)
        .setup(|e, c| {
            world(e);
            let a = block(e, 0x10, &played_n(c, 1, 0, 4));
            let u = block(e, 0x10, &played_n(c, 1, 2, 4));
            let start = block(e, 0x10, &played_n(c, 1, 4, 4));
            let v = match c.word(0) {
                0 => block(e, 0x10, &played_n(c, 1, 5, 4)),
                1 => u,
                _ => block(e, 0x10, &[0; 4]),
            };
            let out = block(e, 0x30, &[0x7777_7777; 12]);
            vec![a, u, start, v, out]
        })
        .run()
        .assert_same();
    });
}

#[test]
fn havok_force_update() {
    // Active or not; a target or none; a delay or none; the end time the controller's answer (0)
    // or not; the floats.
    Diff::new(entry!(0x00cb_9770, world::force_update(Ptr, u32)))
        .hk()
        .inputs(&inputs(&[
            &[
                Input::Of(&[0x0008, 0x0000, 0xfff8]),
                Input::Of(&[1, 0]),
                Input::Of(&[0xff7f_ffff, 0]),
                Input::Of(&[0, 1]),
            ],
            &SWEPT8,
        ]))
        .max_cases(120)
        .setup(|e, c| {
            batch_world(e);
            e.register(0x00cb_9290, words_slot);
            let controller = object(e, 0x60, &[], &[0x1234]);
            e.mem.set_u16(controller + 8, c.word(0) as u16);
            e.mem.set_u32(controller + 0x2c, c.word(1));
            let delay = if c.word(2) == 0 {
                played(c, 4, 0)
            } else {
                c.word(2)
            };
            e.mem.set_u32(controller + 0x20, delay);
            let end = if c.word(3) == 0 { 0 } else { played(c, 4, 1) };
            e.mem.set_u32(controller + 0x18, end);
            let time = block(e, 4, &[played(c, 4, 2)]);
            vec![controller, time]
        })
        .run()
        .assert_same();
}

/// A world object with the scene property (key `01267b70`) or another key, and its other owner
/// (+0xc).
fn scene_world(e: &mut Engine, key: u32, other: u32) -> u32 {
    let o = block(e, 0x80, &[0x5555_5555; 32]);
    let property = block(e, 0x10, &[0x5555_5555, 0, 0x0bad_0005, 0]);
    let data = block(e, 0x10, &[key, 0xdead, property, 0]);
    e.mem.set_u32(o + 0x78, data);
    e.mem.set_u32(o + 0x7c, 1);
    e.mem.set_u32(o + 0xc, other);
    o
}

#[test]
fn havok_scene_object_of() {
    // The owner's kind; the offset to it (none); the property found or not; another owner or none.
    Diff::new(entry!(0x00c7_fa90, world::scene_object_of(Ptr) -> u32))
        .hk()
        .inputs(&[
            Input::Of(&[1, 2, 0, 3]),
            Input::Of(&[0x40, 0xc0, 0]),
            Input::Of(&[0x0126_7b70, 5]),
            Input::Of(&[0x0bad_0006, 0]),
        ])
        .setup(|e, c| {
            world(e);
            e.register(0x00c8_5c80, any_slot);
            let area = e.mem.alloc(0x200);
            let collidable = area + 0x100;
            let offset = c.word(1);
            let owner = collidable.wrapping_add(offset as u8 as i8 as i32 as u32);
            let source = scene_world(e, c.word(2), c.word(3));
            for k in 0..0x20u32 {
                let w = e.mem.u32(source + 4 * k);
                e.mem.set_u32(owner + 4 * k, w);
            }
            // The other owner (+0xc) answers its word +4 through the stand-in.
            if c.word(3) != 0 {
                let other = block(e, 8, &[0x5555_5555, 0x0bad_0007]);
                e.mem.set_u32(owner + 0xc, other);
            }
            e.mem.set_u8(collidable + 0x10, offset as u8);
            e.mem.set_u8(collidable + 0x18, c.word(0) as u8);
            vec![collidable]
        })
        .run()
        .assert_same();
}

/// An `hkArray` (data, size, capacity and flags) with `capacity` words owned or not.
fn array(e: &mut Engine, size: u32, capacity: u32, owned: bool) -> u32 {
    let data = block(e, 0x40, &[0x6666_6666; 16]);
    let flags = if owned {
        capacity
    } else {
        capacity | 0x8000_0000
    };
    block(e, 0x10, &[data, size, flags])
}

#[test]
fn havok_reserve() {
    // Owned or not; the count; the element size.
    Diff::new(entry!(0x00c9_08c0, world::reserve(Ptr, Ptr, i32, i32)))
        .hk()
        .inputs(&[
            Input::Of(&[1, 0]),
            Input::Of(&[6, 0, 1]),
            Input::Of(&[4, 0x10, 0x30]),
        ])
        .setup(|e, c| {
            batch_world(e);
            e.register(0x00ec_44d0, words_slot);
            let allocator = e.mem.u32(LOG + 0x3f10);
            let array = array(e, 2, 3, c.word(0) == 1);
            vec![allocator, array, c.word(1), c.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_reserve_more() {
    // Owned or not; the size (empty); the element size.
    Diff::new(entry!(0x00c9_0940, world::reserve_more(Ptr, Ptr, i32)))
        .hk()
        .inputs(&[
            Input::Of(&[1, 0]),
            Input::Of(&[2, 0]),
            Input::Of(&[4, 0x10, 0x30]),
        ])
        .setup(|e, c| {
            batch_world(e);
            e.register(0x00ec_44d0, words_slot);
            let allocator = e.mem.u32(LOG + 0x3f10);
            let array = array(e, c.word(1), 3, c.word(0) == 1);
            vec![allocator, array, c.word(2)]
        })
        .run()
        .assert_same();
}

/// `_CIsin` and `_CIcos` (a double in `ST0`, passed as its two words): log it, answer the host's.
fn sine_slot(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x5150, a[1]);
    ret_f(f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32).sin())
}

fn cosine_slot(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0xc050, a[1]);
    ret_f(f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32).cos())
}

#[test]
fn havok_set_axis_angle() {
    // The axis written over the quaternion or apart; the floats.
    Diff::new(entry!(0x00cb_2450, world::set_axis_angle(Ptr, Ptr, f32)))
        .hk()
        .inputs(&inputs(&[&[Input::Of(&[0, 1])], &SWEPT8]))
        .max_cases(60)
        .setup(|e, c| {
            motion_world(e);
            e.register(0x00ec_a0a0, sine_slot);
            e.register(0x00ec_9f70, cosine_slot);
            let axis = block(e, 0x10, &played_n(c, 1, 0, 4));
            let this = if c.word(0) == 1 {
                axis
            } else {
                block(e, 0x10, &[0x7777_7777; 4])
            };
            vec![this, axis, played(c, 1, 5)]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_qs_from_transform() {
    // The floats.
    Diff::new(entry!(0x00ce_5070, world::qs_from_transform(Ptr, Ptr)))
        .hk()
        .inputs(&SWEPT8)
        .max_cases(30)
        .setup(|e, c| {
            batch_world(e);
            e.register(0x00cb_26e0, words_slot);
            let transform = block(e, 0x40, &played_n(c, 0, 1, 16));
            let this = block(e, 0x30, &[0x7777_7777; 12]);
            vec![this, transform]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_to_lower() {
    // Around `A` and `Z`, lower case, high bits above the byte.
    Diff::new(entry!(0x00cb_0f30, world::to_lower(u32) -> u8))
        .hk()
        .inputs(&[Input::Of(&[
            0x40,
            0x41,
            0x4d,
            0x5a,
            0x5b,
            0x61,
            0x7a,
            0,
            0xff,
            0x141,
            0xffff_ff5a,
            0x1234_5600,
        ])])
        .run()
        .assert_same();
}

/// The run-time type test (`00653290`, `(object, &type)`): logs, answers the object when its word +4
/// is 1, else 0.
fn kind_slot(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x3290, a[0]);
    log(e, 0x3291, a[1]);
    ret(if e.mem.u32(a[0] + 4) == 1 { a[0] } else { 0 })
}

/// An entity (its owner +0xc: none, not a rigid body, a rigid body with layer bits `bits`).
fn listener_entity(e: &mut Engine, owner: u32, bits: u32) -> u32 {
    let body = match owner {
        0 => 0,
        _ => block(e, 0x20, &[0x5555_5555, owner, 0, 0, bits]),
    };
    if owner == 3 {
        return 0;
    }
    block(e, 0x10, &[0x5555_5555, 0, 0, body])
}

#[test]
fn havok_listener_body() {
    // No entity, no owner, not a body, a body; the bits met or not.
    Diff::new(entry!(0x00c9_a430, world::listener_body(Ptr, u32) -> u32))
        .hk()
        .inputs(&[Input::Of(&[1, 0, 2, 3]), Input::Of(&[0x0f0, 0x100])])
        .setup(|e, c| {
            world(e);
            e.register(0x0065_3290, kind_slot);
            let this = block(e, 8, &[0x5555_5555, 0x01f0]);
            let entity = listener_entity(e, c.word(0), c.word(1));
            vec![this, entity]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_entity_added() {
    // The listener's slot real or a stand-in; the entity's owner.
    Diff::new(entry!(0x00c9_a600, world::entity_added(Ptr, u32)))
        .hk()
        .inputs(&[Input::Of(&[1, 0]), Input::Of(&[1, 0, 2])])
        .setup(|e, c| {
            world(e);
            e.register(0x0065_3290, kind_slot);
            e.register(0x00c9_a460, words_slot);
            let slots: &[(u32, u32)] = if c.word(0) == 1 {
                &[(0x24, 0x00c9_a430)]
            } else {
                &[]
            };
            let this = object(e, 0x20, slots, &[0x01f0]);
            let entity = listener_entity(e, c.word(1), 0x10);
            vec![this, entity]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_world_rw() {
    // An object or none; its Havok object or none.
    Diff::new(entry!(0x00c8_7a50, world::world_rw(Ptr) -> u32))
        .hk()
        .inputs(&[Input::Of(&[2, 1, 0])])
        .setup(|e, c| {
            world(e);
            let havok = block(e, 0x10, &[0, 0, 0x0bad_0008, 0]);
            let this = match c.word(0) {
                2 => block(e, 0x10, &[0, 0, havok, 0]),
                1 => block(e, 0x10, &[0; 4]),
                _ => 0,
            };
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_motion_set_position_and_rotation() {
    Diff::new(entry!(
        0x00c8_63e0,
        world::motion_set_position_and_rotation(Ptr, u32, u32)
    ))
    .hk()
    .setup(|e, _| {
        world(e);
        e.register(0x00cf_1f80, words_slot);
        let motion = block(e, 0x40, &[0x5555_5555; 16]);
        vec![motion, 0x0bad_0009, 0x0bad_000a]
    })
    .run()
    .assert_same();
}

/// A rigid body (0x200 bytes) whose motion (+0xe0, embedded) has the motion's setter (`00c863e0`)
/// in slot 0x38 or a stand-in.
fn warp_body(e: &mut Engine, real: bool) -> u32 {
    let body = block(e, 0x200, &[0x5555_5555; 128]);
    let slots: &[(u32, u32)] = if real { &[(0x38, 0x00c8_63e0)] } else { &[] };
    let vt = vtable(e, slots);
    e.mem.set_u32(body + 0xe0, vt);
    body
}

#[test]
fn havok_body_set_position_and_rotation() {
    // The motion's slot real or a stand-in.
    Diff::new(entry!(
        0x00ca_8860,
        world::body_set_position_and_rotation(Ptr, Ptr, Ptr)
    ))
    .hk()
    .inputs(&[Input::Of(&[1, 0])])
    .setup(|e, c| {
        world(e);
        e.register(0x00cf_1f80, words_slot);
        e.register(0x00ca_8700, words_slot);
        e.register(VT_FN + 0x38, any_slot);
        let body = warp_body(e, c.word(0) == 1);
        vec![body, 0x0bad_000b, 0x0bad_000c]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_set_pos_rot() {
    // A body or none; its Havok body or none; the motion's slot real or a stand-in.
    Diff::new(entry!(0x00c8_d1d0, world::set_pos_rot(Ptr, Ptr, Ptr)))
        .hk()
        .inputs(&[Input::Of(&[2, 1, 0]), Input::Of(&[1, 0])])
        .setup(|e, c| {
            world(e);
            e.register(0x00cf_1f80, words_slot);
            e.register(0x00ca_8700, words_slot);
            e.register(VT_FN + 0x38, any_slot);
            let body = warp_body(e, c.word(1) == 1);
            e.mem.set_u32(body + 8, 0x0bad_000d);
            let this = match c.word(0) {
                2 => block(e, 0x10, &[0x5555_5555, 0, body, 0]),
                1 => block(e, 0x10, &[0; 4]),
                _ => 0,
            };
            vec![this, 0x0bad_000e, 0x0bad_000f]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_proxy_set_velocity() {
    Diff::new(entry!(0x00ca_c960, world::proxy_set_velocity(Ptr, Ptr)))
        .hk()
        .inputs(&SWEPT8)
        .max_cases(10)
        .setup(|e, c| {
            world(e);
            let velocity = block(e, 0x10, &played_n(c, 0, 0, 4));
            let proxy = block(e, 0x30, &[0x5555_5555; 12]);
            vec![proxy, velocity]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_bone_bodies() {
    // A list or none; its count against the array's capacity (grown to the count or twice); owned or
    // not.
    Diff::new(entry!(0x00c7_be20, world::bone_bodies(Ptr, Ptr)))
        .hk()
        .inputs(&[
            Input::Of(&[1, 0]),
            Input::Of(&[3, 0, 5, 9]),
            Input::Of(&[1, 0]),
        ])
        .setup(|e, c| {
            batch_world(e);
            e.register(0x00ec_44d0, words_slot);
            let bones = block(
                e,
                0x40,
                &(0..16).map(|k| 0x0b0d_0000 + k).collect::<Vec<_>>(),
            );
            let list = block(e, 0x10, &[0x5555_5555, 0, bones, c.word(1)]);
            let controller = block(e, 0x50, &[0x5555_5555; 20]);
            e.mem
                .set_u32(controller + 0x48, if c.word(0) == 1 { list } else { 0 });
            // The array: three words of room, two used.
            let out = array(e, 2, 3, c.word(2) == 1);
            vec![controller, out]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_controller_radius() {
    // A shape or none; a capsule or not; its Havok shape or none.
    Diff::new(entry!(0x00c6_e280, world::controller_radius(Ptr) -> f32))
        .hk()
        .inputs(&inputs(&[
            &[Input::Of(&[1, 0]), Input::Of(&[1, 0]), Input::Of(&[1, 0])],
            &SWEPT8,
        ]))
        .max_cases(40)
        .setup(|e, c| {
            batch_world(e);
            e.register(0x0065_3290, kind_slot);
            let havok = block(e, 0x20, &[0, 0, 0, 0, played(c, 3, 0)]);
            let shape = block(
                e,
                0x10,
                &[
                    0x5555_5555,
                    c.word(1),
                    if c.word(2) == 1 { havok } else { 0 },
                ],
            );
            let controller = block(e, 0x600, &[0x5555_5555; 0x180]);
            e.mem
                .set_u32(controller + 0x5a4, if c.word(0) == 1 { shape } else { 0 });
            e.mem.set_u32(controller + 0x5f0, played(c, 3, 1));
            vec![controller]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_controller_distance() {
    // A reference or none; its point or none; REVIEW-1299 L1's fixed point or not; the floats
    // (the squares' sum at the thread's precision).
    on_both(|word| {
        Diff::new(entry!(
            0x00c6_d6b0,
            world::controller_distance(Ptr, Ptr, u32)
        ))
        .hk()
        .control_words(&[word])
        .inputs(&inputs(&[
            &[Input::Of(&[1, 0]), Input::Of(&[1, 0]), Input::Of(&[0, 1])],
            &SWEPT8,
        ]))
        .max_cases(80)
        .setup(|e, c| {
            batch_world(e);
            let point = block(e, 0x10, &played_n(c, 3, 0, 4));
            let vector = block(e, 0x10, &played_n(c, 3, 3, 4));
            if c.word(2) == 1 {
                // (1 + 2^-23, 2^-12, 0) from the origin: the squares' sum is 0x3f800002 at 24 bits,
                // 0x3f800003 at 53.
                words(e, point, &[0x3f80_0001, 0x3980_0000, 0, 0]);
                words(e, vector, &[0; 4]);
            }
            let reference = block(e, 0x30, &[0x5555_5555; 12]);
            e.mem
                .set_u32(reference + 0x20, if c.word(1) == 1 { vector } else { 0 });
            let controller = block(e, 0x600, &[0x5555_5555; 0x180]);
            let reference = if c.word(0) == 1 { reference } else { 0 };
            vec![controller, point, reference]
        })
        .run()
        .assert_same();
    });
}

/// A collector's `addRayHit` stand-in: logs the body and the eight words of the hit record.
fn hit_slot(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0xa0a0, a[1]);
    for k in 0..8 {
        let w = e.mem.u32(a[2] + 4 * k);
        log(e, 0xa0a1, w);
    }
    ret(0)
}

#[test]
fn havok_rotate_normal_add_hit() {
    // The floats.
    Diff::new(entry!(
        0x00d2_6310,
        casts::rotate_normal_add_hit(Ptr, Ptr, Ptr)
    ))
    .hk()
    .inputs(&SWEPT8)
    .max_cases(40)
    .setup(|e, c| {
        world(e);
        e.register(VT_FN, hit_slot);
        let inner = object(e, 0x10, &[], &[]);
        let this = block(e, 0x10, &[0x5555_5555, 0, inner]);
        let transform = block(e, 0x40, &played_n(c, 0, 1, 16));
        let body = block(e, 0x10, &[0x5555_5555, 0, transform]);
        let hit = block(e, 0x20, &played_n(c, 0, 3, 8));
        vec![this, body, hit]
    })
    .run()
    .assert_same();
}

/// A broad phase's ray cast stand-in (slot 0x5c, `(&cast, caster, 0)`): logs its words and the
/// cast record's eight words.
fn broad_cast_slot(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x5c5c, a[2]);
    log(e, 0x5c5d, a[3]);
    for k in 0..8 {
        let w = e.mem.u32(a[1] + 4 * k);
        log(e, 0x5c5e, w);
    }
    ret(0)
}

#[test]
fn havok_caster_cast_ray() {
    // A filter or none; the input's flag; the floats.
    Diff::new(entry!(
        0x00cb_f860,
        casts::caster_cast_ray(Ptr, Ptr, Ptr, Ptr, u32, u32)
    ))
    .hk()
    .inputs(&inputs(&[
        &[Input::Of(&[1, 0]), Input::Of(&[1, 0])],
        &SWEPT8,
    ]))
    .max_cases(40)
    .setup(|e, c| {
        batch_world(e);
        e.register(VT_FN + 0x5c, broad_cast_slot);
        let broad = object(e, 0x20, &[], &[]);
        let input = block(e, 0x28, &played_n(c, 2, 0, 8));
        e.mem.set_u8(input + 0x20, c.word(1) as u8);
        let filter = if c.word(0) == 1 {
            block(e, 0x20, &[0x5555_5555; 8])
        } else {
            0
        };
        let caster = block(e, 0x50, &[0x7777_7777; 20]);
        vec![caster, broad, input, filter, 0x0bad_0010, 0x0bad_0011]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_world_cast_ray() {
    // A kd-tree manager in use, not in use or none; the floats.
    Diff::new(entry!(0x00c9_1f70, casts::world_cast_ray(Ptr, u32, u32)))
        .hk()
        .inputs(&inputs(&[&[Input::Of(&[2, 1, 0])], &SWEPT8]))
        .max_cases(30)
        .setup(|e, c| {
            batch_world(e);
            e.register(VT_FN + 0x5c, broad_cast_slot);
            let broad = object(e, 0x20, &[], &[]);
            let tree = match c.word(0) {
                0 => 0,
                in_use => object(e, 0x20, &[], &[in_use - 1]),
            };
            let world = block(e, 0x100, &[0x5555_5555; 64]);
            e.mem.set_u32(world + 0x58, broad);
            e.mem.set_u32(world + 0x5c, tree);
            let filter = block(e, 0x20, &[0x5555_5555; 8]);
            e.mem.set_u32(world + 0x7c, filter);
            let input = block(e, 0x28, &played_n(c, 1, 0, 8));
            vec![world, input, 0x0bad_0012]
        })
        .run()
        .assert_same();
}

/// A shape's cast with a collector stand-in for the ragdoll's cast: hands the collector (`a[3]`)
/// the hits table at `KNOBS + 0x400` with the count at `KNOBS + 8` on the forward pass and at `KNOBS +
/// 0xc` on the reverse one (REVIEW-1299 L2): the phantom hands the shape its filter (+0x24, the world's
/// filter + 0x10) on the reverse pass only.
fn hits_slot(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x2424, a[2]);
    for k in 0..10 {
        let w = e.mem.u32(a[1] + 4 * k);
        log(e, 0x2425, w);
    }
    let reverse = e.mem.u32(a[1] + 0x24) != 0;
    let count = e.mem.u32(KNOBS + if reverse { 0xc } else { 8 });
    e.mem.set_u32(a[3] + 0x10, KNOBS + 0x400);
    e.mem.set_u32(a[3] + 0x14, count);
    ret(0)
}

#[test]
fn havok_ragdoll_cast_ray() {
    // The forward pass's hits count; the first hit's collidable kind and layer; the reverse pass's
    // count (REVIEW-1299 L2: with none on the forward pass, the reverse one finds its hit); the floats.
    Diff::new(entry!(
        0x00ca_1c50,
        casts::ragdoll_cast_ray(Ptr, Ptr, u32, Ptr, Ptr, Ptr, Ptr) -> Ptr
    ))
    .hk()
    .inputs(&inputs(&[
        &[
            Input::Of(&[2, 0, 1]),
            Input::Of(&[1, 0]),
            Input::Of(&[0x05, 0x08, 0x1d, 0x9d]),
            Input::Of(&[2, 0, 1]),
        ],
        &SWEPT8,
    ]))
    .max_cases(120)
    .setup(|e, c| {
        batch_world(e);
        e.register(0x004a_3a70, words_slot);
        e.register(0x004a_3bc0, words_slot);
        e.register(VT_FN + 0x24, hits_slot);
        e.mem.set_u32(KNOBS + 8, c.word(0));
        e.mem.set_u32(KNOBS + 0xc, c.word(3));
        // Two hits: the first's collidable of the case's kind and layer, the second's a plain entity.
        for k in 0..2u32 {
            // The owner 0x40 before its collidable (the signed offset 0xc0).
            let owner = block(e, 0x80, &[0x5555_5555; 32]);
            let layer = if k == 0 { c.word(2) } else { 5 };
            e.mem.set_u32(owner + 0x2c, layer);
            let collidable = owner + 0x40;
            let kind = if k == 0 { c.word(1) as u8 } else { 1 };
            e.mem.set_u8(collidable + 0x18, kind);
            e.mem.set_u8(collidable + 0x10, 0xc0);
            let entry = KNOBS + 0x400 + 0x60 * k;
            words(e, entry, &played_n(c, 4, k as usize, 4));
            e.mem
                .set_u32(entry + 0x10, played(c, 4, 4 + k as usize) & !SIGN);
            e.mem.set_u32(entry + 0x50, collidable);
        }
        // The phantom: one overlapping collidable whose shape answers the hits.
        let shape = object(e, 0x20, &[], &[]);
        let transform = block(
            e,
            0x40,
            &[ONE, 0, 0, 0, 0, ONE, 0, 0, 0, 0, ONE, 0, 0, 0, 0, ONE],
        );
        let collidable = block(e, 0x20, &[shape, 0, transform, 0]);
        let list = block(e, 4, &[collidable]);
        let world = block(e, 0x80, &[0; 32]);
        // The world's collision filter, which the reverse pass hands the shape.
        let filter = block(e, 0x20, &[0x5555_5555; 8]);
        e.mem.set_u32(world + 0x7c, filter);
        let phantom = block(e, 0x100, &[0x5555_5555; 64]);
        e.mem.set_u32(phantom + 8, world);
        e.mem.set_u32(phantom + 0xd0, list);
        e.mem.set_u32(phantom + 0xd4, 1);
        let util = block(e, 0x20, &[0x5555_5555, 0, 0, 0, 0, 0x0007]);
        let result = block(e, 4, &[0x7777_7777]);
        let from = block(e, 0x10, &played_n(c, 4, 1, 4));
        let to = block(e, 0x10, &played_n(c, 4, 5, 4));
        let point = block(e, 0x10, &[0x7777_7777; 4]);
        let normal = block(e, 0x10, &[0x7777_7777; 4]);
        vec![util, result, phantom, from, to, point, normal]
    })
    .run()
    .assert_same();
}

// ---- REVIEW-1291's cases ----

#[test]
fn havok_set_mul3() {
    // The result apart or onto the vector; the floats.
    Diff::new(entry!(0x00c7_f750, maths::set_mul3(Ptr, Ptr, Ptr)))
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

#[test]
fn havok_rigid_t_centre_in_world() {
    // A body, one without its Havok body, none; the floats (the Havok body's rotation +0xf0 among
    // them).
    Diff::new(entry!(
        0x00cb_32a0,
        bodies::rigid_t_centre_in_world(Ptr, Ptr) -> Ptr
    ))
    .hk()
    .inputs(&inputs(&[&[Input::Of(&[0, 1, 2])], &SWEPT8]))
    .max_cases(80)
    .setup(|e, c| {
        body_world(e);
        let havok = entity(e, c, 1, true, true, false, true, true);
        words(e, havok + 0xf0, &played_n(c, 1, 3, 12));
        let body = match c.word(0) {
            2 => 0,
            k => {
                let b = rigid(e, c, 1, havok, 1);
                if k == 1 {
                    e.mem.set_u32(b + 8, 0);
                }
                b
            }
        };
        vec![body, block(e, 0x10, &[0x7777_7777; 4])]
    })
    .run()
    .assert_same();
}

/// The damping and the step whose factor `1 - d s` rounds apart at 24 and 53 bits (`0x3f7fa96a`
/// and `0x3f7fa96b`), and a blend `(start - previous) * rate` that does too (`3.0` against
/// `0x40400001`): REVIEW-1291 L2.
const DAMPING: u32 = 0x3da2_584f;
const ROUNDING_STEP: u32 = 0x3c88_8889;
const BLEND_START: u32 = 0x3f80_0001;
const BLEND_PREVIOUS: u32 = 0x3380_0000;
const BLEND_RATE: u32 = 0x4040_0000;

#[test]
fn havok_build_accumulators_rounding() {
    // The types; the count; the damping, the step and the blend fixed where the two precisions
    // round apart; the floats.
    on_both(|word| {
        Diff::new(entry!(
            0x00d2_9830,
            motion::apply_forces_and_build_accumulators(Ptr, Ptr, i32, u32, Ptr) -> Ptr
        ))
        .hk()
        .control_words(&[word])
        .ignore_calls(&MOTION_IN_PLACE)
        .inputs(&motion_inputs())
        .max_cases(60)
        .setup(|e, c| {
            motion_world(e);
            let info = block(e, 0x10, &[BLEND_START, 0, ROUNDING_STEP, 0x4000_0000]);
            let (list, count) = motion_list(e, c);
            for k in 0..2u32 {
                let m = e.mem.u32(list + 4 * k) + 0x20;
                e.mem.set_u32(m + 0xb4, DAMPING);
                e.mem.set_u32(m + 0xb8, DAMPING);
                e.mem.set_u32(m + 0x5c, BLEND_PREVIOUS);
                e.mem.set_u32(m + 0x6c, BLEND_RATE);
            }
            let out = block(e, 0x100, &[0x6666_6666; 64]);
            vec![info, list, count, 0x20, out]
        })
        .run()
        .assert_same();
    });
}

/// The largest velocity whose square rounds up at 24 bits (`0x3f801cea`, the speed's own square)
/// and not at 53: REVIEW-1291 L2.
const LIMIT_SPEED: u32 = 0x3f80_0e74;

#[test]
fn havok_apply_hard_keyframe_edges() {
    // Scenario 4: a stand-in body (centre 0) moved by exactly the largest velocity over a unit step:
    // teleported at 53 bits, not at 24 (L2). Scenario 5: far, with the body's own rotation: the
    // turn is below the tolerance and the axis is zero (N1). The guard (none, count 1); the floats.
    on_both(|word| {
        Diff::new(entry!(
            0x00c8_e160,
            keyframe::apply_hard_keyframe(Ptr, Ptr, Ptr, Ptr)
        ))
        .hk()
        .control_words(&[word])
        .goes_by_address(&KEYFRAME_FOREIGN)
        .ignore_calls(&KEYFRAME_IN_PLACE)
        .inputs(&inputs(&[
            &[Input::Of(&[4, 5]), Input::Of(&[0, 1])],
            &SWEPT8,
        ]))
        .max_cases(60)
        .setup(|e, c| {
            body_world(e);
            e.register(0x0057_7b50, max_velocity);
            e.register(0x0056_10f0, words_slot);
            e.register(0x0040_fbf0, words_slot);
            e.register(0x004a_3e00, words_slot);
            let limit = c.word(0) == 4;
            e.mem
                .set_u32(LOG + 0x3f90, if limit { LIMIT_SPEED } else { 0x4974_2400 });
            if limit {
                e.mem.set_u32(0x011a_fe64, ONE);
            }
            let havok = entity(e, c, 2, true, true, false, true, true);
            let body = rigid(e, c, if limit { 2 } else { 0 }, havok, 2);
            if limit {
                let centre = e.mem.u32(body + 4);
                words(e, centre, &[0; 4]);
            }
            let (position, rotation) = if limit {
                (vec![LIMIT_SPEED, 0, 0, 0], played_n(c, 2, 2, 4))
            } else {
                (played_n(c, 2, 1, 4), vec![HALF; 4])
            };
            let position = block(e, 0x10, &position);
            let rotation = block(e, 0x10, &rotation);
            let guard = if c.word(1) == 1 {
                block(e, 8, &[0x1111, 1])
            } else {
                0
            };
            vec![body, position, rotation, guard]
        })
        .run()
        .assert_same();
    });
}

// ---- The constraint solver ----

/// The chain solvers, by address on both sides (their words compare; the chain block they get is a
/// local each side places in its own frame: `local_at`).
const SOLVER_CHAINS: [u32; 3] = [0x00d8_93a0, 0x00d8_9690, 0x00d8_a3a0];
/// The exe's vector callees the typed solver does in place: `00c6ccc0`, `00c6cce0`, `00891060`
/// (with its word reads `006815c0` and its store `004a3c90`), `005dbf20` and `hkVector4::setMul3`.
const SOLVER_IN_PLACE: [u32; 7] = [
    0x00c6_ccc0,
    0x00c6_cce0,
    0x0089_1060,
    0x0068_15c0,
    0x004a_3c90,
    0x005d_bf20,
    0x00c7_f750,
];
/// The C runtime's root and the typed calls it makes on the way (the exponent test, the
/// special values' paths).
const SOLVER_ROOT: [u32; 5] = [SQRT, 0x00ed_2808, 0x00ed_2795, 0x00ed_5ae4, 0x00ed_5abb];
/// The license check's answer the stand-in sets the flag to.
const LICENSE_ANSWER: u32 = LOG + 0x3ffc;
/// Where the solver test's floats start among its inputs.
const SF: usize = 8;
/// The accumulator floats of each record type (`011b9434`, as the exe holds it).
const SOLVER_TABLE: [u8; 32] = [
    255, 255, 255, 255, 255, 1, 1, 1, 1, 2, 3, 1, 1, 1, 2, 3, 1, 1, 1, 1, 2, 2, 3, 4, 3, 0, 0, 0,
    255, 255, 255, 255,
];
/// The records after the first (which selects two bodies); `0` alone: the first record ends the
/// schema. Patterns 9 and 10 give each type the exe's compiler loops back into its own body (5-10,
/// 12-16, 18) two records in a row, so the loops run (10's through `frame + 0x10` advanced under
/// six pushes, 15's through `[esp + 0x30]`, 16's and 18's past their set-up); 11 runs the second
/// contact copy on into 23, 12 runs 24 on into a type other than 23 and 22. The chains of pattern 6
/// have one link each, so they read the parameter block, the chain block, the elements and the
/// accumulators, and the type 6 row after them reads the accumulator their strides moved to.
const SOLVER_PATTERNS: [&[u8]; 13] = [
    &[5, 6, 16, 18, 12],
    &[7, 8, 9, 10],
    &[11, 13, 14, 15, 17, 19],
    &[20, 20, 21, 20, 22],
    &[23, 24, 23, 24, 22, 20],
    &[25, 26, 27, 2, 3, 1, 5, 26],
    &[29, 30, 31, 6],
    &[22, 1, 20, 23, 1, 6, 9, 14, 21, 8, 13],
    &[0],
    &[5, 5, 6, 6, 16, 16, 18, 18, 12, 12],
    &[7, 7, 8, 8, 9, 9, 10, 10, 13, 13, 14, 14, 15, 15],
    &[20, 20, 23],
    &[24, 5],
];
/// The element types of the four elements (a type 3 ends them).
const SOLVER_KINDS: [[u8; 4]; 4] = [[0, 1, 2, 0], [2, 2, 2, 2], [0, 0, 0, 0], [1, 2, 0, 1]];

/// `hkpProcessFlyingColors`' stand-in: logs the flag's address and sets the flag to the answer.
fn license_check(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x22f0, a[0]);
    let answer = e.mem.u8(LICENSE_ANSWER);
    e.mem.set_u8(a[0], answer);
    ret(u32::from(answer))
}

/// The solver's constants as the exe holds them (the zero vector, the sign mask, the velocity
/// limit, the accumulator table), an acceleration and a reset vector in `.data`, and the license
/// check's stand-in.
fn solver_world(e: &mut Engine) {
    world(e);
    for page in [0x0101_7000, 0x010d_3000, 0x011b_9000, 0x0126_9000] {
        e.map(page, 0x1000);
    }
    words(e, 0x0101_7d10, &[0x7fff_ffff; 4]);
    words(e, 0x010d_3da0, &[0x4974_2400; 4]);
    words(e, 0x010c_7160, &[0; 4]);
    for (i, b) in (0u32..).zip(SOLVER_TABLE) {
        e.mem.set_u8(0x011b_9434 + i, b);
    }
    words(e, 0x0126_7e30, &[HALF, MINUS_ONE, 0x3e80_0000, 0]);
    // What the powered chain's routines read: the smallest block entry (`0104da4c`), the output's bias
    // (`010c9300`, a double) and the limits' scale (`010d5288`, a double), as the exe holds them.
    for page in [0x0104_d000, 0x010c_9000, 0x010d_5000] {
        e.map(page, 0x1000);
    }
    e.mem.set_u32(0x0104_da4c, 0x3400_0000);
    e.mem.set_u64(0x010c_9300, 0x3e80_0000_0000_0000);
    e.mem.set_u64(0x010d_5288, 0x3ff0_cccc_c000_0000);
    words(e, 0x0126_8370, &[0x3dcc_cccd, 0, 0xbdcc_cccd, ONE]);
    e.register(0x00df_22f0, license_check);
}

/// The solver test's float number `k`: the case's eight in turn (in play when the comparison
/// says so), scaled by a power of two from 1/4 to 4 by `k`, every other round negated.
fn solver_float(c: &Case, k: usize) -> u32 {
    let b = played(c, SF, k);
    let exponent = (b >> 23) & 0xff;
    let scaled = if exponent == 0 || exponent == 0xff {
        b
    } else {
        let shift = (k * 7 % 5) as u32;
        let moved = (exponent + shift).saturating_sub(2).clamp(1, 0xfe);
        (b & 0x807f_ffff) | (moved << 23)
    };
    if (k / 8) % 2 == 1 {
        scaled ^ SIGN
    } else {
        scaled
    }
}

/// The record sizes of the row types.
fn row_size(kind: u8) -> u32 {
    match kind {
        12 | 25 | 26 => 0x20,
        5 | 6 | 13 | 14 | 16..=19 => 0x30,
        7..=9 | 11 | 15 => 0x40,
        10 | 24 => 0x50,
        27 => 0x60,
        20..=22 => 0x70,
        23 => 0x90,
        _ => unreachable!("row type {kind}"),
    }
}

/// The solver's inputs: the parameter block, the schema of the case's pattern, four elements of
/// the case's types and the accumulators, filled with the case's floats; ties zero the velocities and
/// every right-hand side, and make the bounds, thresholds and radii signed zeros against
/// accumulators of the other sign (1: +0 bounds, -0 accumulators; 2: the reverse); 3 and 4 are 1
/// with a contact pair (types 20, 21) tying only one of its two compares (3: the first impulse is
/// +0, the second positive; 4: the reverse), so each strict compare is seen on its own; a NaN goes
/// to a velocity, a right-hand side, an accumulator or the pseudo velocities' rate.
fn solver_setup(e: &mut Engine, c: &Case) -> Vec<u32> {
    solver_world(e);
    let ties = c.word(7) != 0;
    // Ties 1, 3, 4: -0 accumulators against +0 bounds; ties 2: +0 accumulators against -0 bounds.
    let tie_bound = if c.word(7) == 2 { SIGN } else { 0 };
    let mut k = 0usize;
    let mut next = || {
        k += 1;
        solver_float(c, k)
    };
    let license = c.word(5);
    e.mem.set_u8(0x0126_9204, u8::from(license == 1));
    e.mem.set_u8(LICENSE_ANSWER, u8::from(license == 0));
    let info = e.mem.alloc(0x200);
    words(e, info, &[0; 0x80]);
    let limit = next() & 0x7fff_ffff;
    words(e, info, &[limit, 0, next(), 0, next(), next(), next(), 0]);
    words(e, info + 0x30, &[next()]);
    words(e, info + 0x40, &[next()]);
    for q in 0..3 {
        words(e, info + 0x64 + 0x1c * q, &[next(), next(), next(), next()]);
    }
    words(e, info + 0x114, &[c.word(3), c.word(4), 0, next()]);
    let elements = e.mem.alloc(0x280);
    words(e, elements, &[0; 0xa0]);
    let kinds = SOLVER_KINDS[c.word(1) as usize];
    for (i, kind) in (0u32..).zip(kinds) {
        let at = elements + 0x80 * i;
        e.mem.set_u32(at, u32::from(kind));
        e.mem.set_u32(at + 4, i % 3);
        e.mem.set_u32(at + 8, next());
        for w in 4..0x18 {
            let value = if ties { 0 } else { next() };
            e.mem.set_u32(at + 4 * w, value);
        }
    }
    e.mem.set_u32(elements + 0x200, 3);
    let accumulators = e.mem.alloc(0x100);
    for w in 0..0x40 {
        let value = if ties { tie_bound ^ SIGN } else { next() };
        e.mem.set_u32(accumulators + 4 * w, value);
    }
    let schema = e.mem.alloc(0x800);
    words(e, schema, &[0; 0x200]);
    let pair = c.word(2);
    let pattern = SOLVER_PATTERNS[c.word(0) as usize];
    let mut at = schema;
    if pattern.first() != Some(&0) {
        words(e, at, &[1, pair]);
        at += 0x10;
    }
    let mut first_row = 0;
    for (n, &kind) in (0u32..).zip(pattern) {
        let size = match kind {
            0 => break,
            1 => {
                words(e, at, &[1, 0x0003_0001]);
                0x10
            }
            2 => {
                words(e, at, &[2, 0x20]);
                0x20
            }
            3 => {
                words(e, at, &[3]);
                0x10
            }
            29 => {
                // One link: `a`, `b`, the Jacobian (three vectors), the three coefficients, the
                // solution (`T[-1]`, `T[0]`, which the chain writes) and the bodies' offsets.
                words(e, at, &[29 | 1 << 16, 0x60]);
                for w in 2..0x13 {
                    e.mem.set_u32(at + 4 * w, next());
                }
                words(e, at + 0x54, &[0, 0x80]);
                0x60
            }
            30 => {
                // One link: the two floats, the link's nine vectors and its nine factors, the
                // right-hand sides (`t[0]`, which the chain clears, and `t[1]`) and the offsets.
                words(e, at, &[30 | 1 << 16, 0x160]);
                for w in 2..0x54 {
                    e.mem.set_u32(at + 4 * w, next());
                }
                words(e, at + 0x150, &[0x80, 0x100]);
                0x160
            }
            31 => {
                // One link (the count at +4; +6, which the stride does not read, 0): the two
                // floats, the link, second, matrix and vector records, the rows, the bodies'
                // offsets and the flag record (its three modes 0, its three sources floats).
                words(e, at, &[31, 1, next(), next(), 0x580, next()]);
                for w in 6..0x14c {
                    e.mem.set_u32(at + 4 * w, next());
                }
                words(e, at + 0x530, &[0, 0x100]);
                for w in 0x14e..0x15e {
                    e.mem.set_u32(at + 4 * w, next());
                }
                e.mem.set_u32(at + 0x538, 0);
                0x580
            }
            _ => {
                let size = row_size(kind);
                for w in 0..size / 4 {
                    e.mem.set_u32(at + 4 * w, next());
                }
                if ties {
                    // The right-hand sides zero, the bounds, thresholds and radii signed zeros,
                    // so the strict compares and MINPS see equal operands.
                    e.mem.set_u32(at + 0xc, 0);
                    let rhs: &[u32] = match kind {
                        12..=15 => &[0x1c],
                        20..=22 => &[0x3c],
                        23 => &[0x3c, 0x7c],
                        24 => &[0x1c, 0x3c],
                        _ => &[],
                    };
                    for &offset in rhs {
                        e.mem.set_u32(at + offset, 0);
                    }
                    let bounds: &[u32] = match kind {
                        6 | 18 | 19 => &[0x2c],
                        8 | 10 => &[0x30, 0x34],
                        9 => &[0x30],
                        13 | 15 => &[0x20, 0x24],
                        14 => &[0x20],
                        22 => &[0x64],
                        23 => &[0x84],
                        24 => &[0x40],
                        _ => &[],
                    };
                    for &offset in bounds {
                        e.mem.set_u32(at + offset, tie_bound);
                    }
                }
                if matches!(kind, 20 | 21) && matches!(c.word(7), 3 | 4) {
                    // One compare of the pair tied, the other not: the right-hand sides 0 and 1
                    // (3) or 1 and 0 (4), no shared mass, the pair's masses 1/2 and the lone ones
                    // 1. With the bodies still, one impulse is +0, equal to its -0 accumulator
                    // negated, and the other 1/2, above it.
                    let (rhs1, rhs2) = if c.word(7) == 3 { (0, ONE) } else { (ONE, 0) };
                    for (offset, value) in [
                        (0xc, rhs1),
                        (0x3c, rhs2),
                        (0x60, 0),
                        (0x2c, HALF),
                        (0x5c, HALF),
                        (0x1c, ONE),
                        (0x4c, ONE),
                    ] {
                        e.mem.set_u32(at + offset, value);
                    }
                }
                if kind == 26 {
                    e.mem
                        .set_u32(at + 0x10, [0, 1, 0xffff_ff81][n as usize % 3]);
                }
                let first = e.mem.u32(at);
                e.mem.set_u32(at, (first & !0xff) | u32::from(kind));
                if first_row == 0 {
                    first_row = at;
                }
                size
            }
        };
        at += size;
    }
    e.mem.set_u32(at, 0);
    let nan = 0x7fc0_1234;
    match c.word(6) {
        1 => e.mem.set_u32(elements + 0x10, nan),
        2 if first_row != 0 => e.mem.set_u32(first_row + 0xc, nan),
        3 => e.mem.set_u32(accumulators, nan),
        4 => e.mem.set_u32(info + 0x30, nan),
        _ => {}
    }
    vec![info, schema, elements, accumulators]
}

/// The solver's inputs for `patterns`, with the tie modes `ties` ([`solver_setup`]).
fn solver_inputs(patterns: &'static [u32], ties: &'static [u32]) -> Vec<Input> {
    inputs(&[
        &[
            Input::Of(patterns),
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0x0001_0000, 0x0002_0002, 0x0000_0003]),
            Input::Of(&[1, 2, 0, 3]),
            Input::Of(&[1, 2, 0]),
            Input::Of(&[1, 0, 2]),
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Of(ties),
        ],
        &SWEPT8,
    ])
}

/// What the solver's comparisons share: the family, the C runtime's root by address, the vector
/// callees done in place, the chain solvers the translation calls as functions, the set-up.
fn solver_steps(d: Diff) -> Diff {
    d.hk()
        .goes_by_address(&SOLVER_ROOT)
        .ignore_calls(&SOLVER_IN_PLACE)
        .local_at(SOLVER_CHAINS[0], 1, 8)
        .local_at(SOLVER_CHAINS[1], 1, 8)
        .local_at(SOLVER_CHAINS[2], 1, 8)
        .max_cases(400)
        .setup(solver_setup)
}

#[test]
fn havok_solve_constraints_rows() {
    on_both(|word| {
        Diff::new(entry!(0x00d8_d030, solver::solve_constraints(u32, u32, u32, u32) -> u32))
            .with(solver_steps)
            .control_words(&[word])
            .inputs(&solver_inputs(&[0, 1, 2, 9, 10], &[0, 1, 2]))
            .run()
            .assert_same();
    });
}

#[test]
fn havok_solve_constraints_contacts() {
    on_both(|word| {
        Diff::new(entry!(0x00d8_d030, solver::solve_constraints(u32, u32, u32, u32) -> u32))
            .with(solver_steps)
            .control_words(&[word])
            .inputs(&solver_inputs(&[3, 4, 7, 11, 12], &[0, 1, 2, 3, 4]))
            .run()
            .assert_same();
    });
}

#[test]
fn havok_solve_constraints_others() {
    on_both(|word| {
        Diff::new(entry!(0x00d8_d030, solver::solve_constraints(u32, u32, u32, u32) -> u32))
            .with(solver_steps)
            .control_words(&[word])
            .inputs(&solver_inputs(&[5, 6, 8], &[0, 1, 2]))
            .run()
            .assert_same();
    });
}

/// 1 + 2^-23: a type 13 or 15 row's tau and right-hand side (or motor offset) in the rounding case.
const ROUNDING_TAU: u32 = 0x3f80_0001;

/// One row of type 13 (`c.word(0)`) or 15 whose `tau * rhs - p` rounds apart at 24 and 53 bits
/// (REVIEW-1300 L4): tau and the right-hand side (15: the offset, with no velocity and the third
/// accumulator 0) 1 + 2^-23, A's angular velocity -2^-24 on lane 1 against the row's 1.0 there and
/// nothing else, the factor (`solver_info + 8`; 15: `+0x30`) and the mass 1, the accumulators +0
/// (15: the bounds 2 and -2). So `p` is -2^-24 and `d` 0x3f800002 at 24 bits (main) and 0x3f800003
/// at 53; the first impulse is `d` and the accumulator becomes it. Written into memory as they are
/// (no `played` folding), one iteration of one sub-step, the license flag already set.
fn solver_rounding_setup(e: &mut Engine, c: &Case) -> Vec<u32> {
    solver_world(e);
    e.mem.set_u8(0x0126_9204, 1);
    let info = e.mem.alloc(0x200);
    words(e, info, &[0; 0x80]);
    e.mem.set_u32(info + 8, ONE);
    words(e, info + 0x114, &[1, 1, 0, ONE]);
    let elements = e.mem.alloc(0x280);
    words(e, elements, &[0; 0xa0]);
    for i in 0..4 {
        e.mem.set_u32(elements + 0x80 * i, 1);
    }
    e.mem.set_u32(elements + 0x24, 0xb380_0000);
    e.mem.set_u32(elements + 0x200, 3);
    let accumulators = e.mem.alloc(0x40);
    words(e, accumulators, &[0; 0x10]);
    let schema = e.mem.alloc(0x100);
    words(e, schema, &[0; 0x40]);
    words(e, schema, &[1, 0x0001_0000]);
    let row = schema + 0x10;
    let tau = ROUNDING_TAU;
    if c.word(0) == 13 {
        words(e, row, &[13, ONE, 0, ONE, 0, 0, 0, tau, 0, 0, tau, 0]);
    } else {
        let two = 0x4000_0000;
        words(
            e,
            row,
            &[
                15,
                ONE,
                0,
                ONE,
                0,
                0,
                0,
                tau,
                two,
                two | SIGN,
                0,
                tau,
                ONE,
                0,
                0,
                0,
            ],
        );
    }
    vec![info, schema, elements, accumulators]
}

#[test]
fn havok_solve_constraints_rounding() {
    on_both(|word| {
        Diff::new(entry!(0x00d8_d030, solver::solve_constraints(u32, u32, u32, u32) -> u32))
            .with(solver_steps)
            .setup(solver_rounding_setup)
            .control_words(&[word])
            .inputs(&[Input::Of(&[13, 15])])
            .run()
            .assert_same();
    });
}

/// The array code's callees by address: the capacity (the word at +8, low 30 bits), the elements'
/// destruction (logs its words and resets the size at +4, as `0062a14b` does), the element
/// constructor (logs its words and copies the 16 bytes at its word to the element, as `004a3f2c`
/// does), the allocator lookup (logs its stack byte and answers the router's allocator) and the
/// allocator's free slot (0x10, `00ff3010`; answers a nonzero word).
fn array_world(e: &mut Engine) {
    batch_world(e);
    e.register(0x00ec_44d0, words_slot);
    e.register(0x0062_a100, |e, a| ret(e.mem.u32(a[0] + 8) & 0x3fff_ffff));
    e.register(0x0062_a120, |e, a| {
        words_slot(e, a);
        e.mem.set_u32(a[0] + 4, 0);
        ret(0)
    });
    e.register(0x004a_3f10, |e, a| {
        words_slot(e, a);
        for k in 0..4 {
            let word = e.mem.u32(a[1] + 4 * k);
            e.mem.set_u32(a[0] + 4 * k, word);
        }
        ret(0)
    });
    e.register(0x004a_4840, |e, a| {
        let byte = u32::from(e.mem.u8(a[0]));
        log(e, 0x4a48, byte);
        log(e, 0x4a49, a[1]);
        ret(e.mem.u32(LOG + 0x3f10))
    });
    let allocator = e.mem.u32(LOG + 0x3f10);
    let vtable = e.mem.u32(allocator);
    e.mem.set_u32(vtable + 0x10, 0x00ff_3010);
    e.register(0x00ff_3010, |e, a| {
        words_slot(e, a);
        ret(0x7700_0001)
    });
}

/// A 16-byte element value.
fn element_value(e: &mut Engine) -> u32 {
    block(
        e,
        0x10,
        &[0xa1a1_0001, 0xa1a1_0002, 0xa1a1_0003, 0xa1a1_0004],
    )
}

#[test]
fn havok_array_append_element() {
    // Size, capacity (full when equal, an empty array full at 0), owned or not.
    Diff::new(entry!(0x0066_d9e0, arrays::append_element(Ptr, u32, u32) -> Ptr))
        .hk()
        .inputs(&[Input::Of(&[0, 3]), Input::Of(&[0, 3]), Input::Of(&[0, 1])])
        .setup(|e, c| {
            array_world(e);
            let allocator = e.mem.u32(LOG + 0x3f10);
            let array = array(e, c.word(0), c.word(1), c.word(2) == 1);
            let value = element_value(e);
            vec![array, allocator, value]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_array_construct_elements() {
    // No elements, one, several, a negative count; the unread tag.
    Diff::new(entry!(
        0x0066_db30,
        arrays::construct_elements(u32, i32, u32, u32)
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 3, 0xffff_fffe]), Input::Of(&[0, 9])])
    .setup(|e, c| {
        array_world(e);
        let first = block(e, 0x40, &[0x5555_5555; 16]);
        let value = element_value(e);
        vec![first, c.word(0), value, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_array_free_block() {
    // The count in sixteen-byte units, including one whose shift loses bits.
    Diff::new(entry!(0x0066_db70, arrays::free_block(Ptr, u32, u32) -> u32))
        .hk()
        .inputs(&[Input::Of(&[0x7000]), Input::Of(&[0, 3, 0x1000_0001])])
        .setup(|e, c| {
            array_world(e);
            let allocator = e.mem.u32(LOG + 0x3f10);
            vec![allocator, c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_array_release() {
    // Owned or not.
    Diff::new(entry!(0x0066_dae0, arrays::release(Ptr, u32)))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            array_world(e);
            let allocator = e.mem.u32(LOG + 0x3f10);
            let array = array(e, 2, 5, c.word(0) == 1);
            vec![array, allocator]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_array_release_with_allocator() {
    Diff::new(entry!(0x0066_dab0, arrays::release_with_allocator(Ptr)))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            array_world(e);
            vec![array(e, 2, 5, c.word(0) == 1)]
        })
        .run()
        .assert_same();
}
// ---- The data object handles ----

/// A one-word handle holding `implementation`.
fn handle(e: &mut Engine, implementation: u32) -> u32 {
    block(e, 4, &[implementation])
}

/// An implementation with the reference counts used by the handle constructors and destructor.
fn counted_implementation(e: &mut Engine, small: u16, big: u32) -> u32 {
    let o = object(e, 0x20, &[], &[0x5678, big]);
    e.mem.set_u16(o + 6, small);
    o
}

#[test]
fn havok_data_class_constructor() {
    Diff::new(entry!(
        0x00db_a650,
        hkdataobject_a::hk_data_class_constructor(Ptr, u32) -> Ptr
    ))
    .hk()
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        let this = block(e, 8, &[0x1111_1111, 0x2222_2222]);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_class_destructor() {
    Diff::new(entry!(
        0x00db_a660,
        hkdataobject_a::hk_data_class_destructor(Ptr)
    ))
    .hk()
    .setup(|e, _| {
        world(e);
        vec![handle(e, 0x0bad_0001)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_class_is_null() {
    Diff::new(entry!(
        0x00db_a670,
        hkdataobject_a::hk_data_class_is_null(Ptr) -> bool
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 0xffff_ffff])])
    .setup(|e, c| {
        world(e);
        vec![handle(e, c.word(0))]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_class_get_name() {
    Diff::new(entry!(
        0x00db_a680,
        hkdataobject_a::hk_data_class_get_name(Ptr) -> u32
    ))
    .hk()
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        let implementation = object(e, 0x20, &[], &[c.word(0)]);
        vec![handle(e, implementation)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_class_get_version() {
    Diff::new(entry!(
        0x00db_a690,
        hkdataobject_a::hk_data_class_get_version(Ptr) -> u32
    ))
    .hk()
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        let implementation = object(e, 0x20, &[], &[c.word(0)]);
        vec![handle(e, implementation)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_class_get_parent() {
    Diff::new(entry!(
        0x00db_a6a0,
        hkdataobject_a::hk_data_class_get_parent(Ptr, Ptr) -> Ptr
    ))
    .hk()
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        let implementation = object(e, 0x20, &[], &[c.word(0)]);
        let this = handle(e, implementation);
        let out = block(e, 8, &[0x7777_7777; 2]);
        vec![this, out]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_class_get_world() {
    Diff::new(entry!(
        0x00db_a6c0,
        hkdataobject_a::hk_data_class_get_world(Ptr) -> u32
    ))
    .hk()
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        let implementation = object(e, 0x20, &[], &[c.word(0)]);
        vec![handle(e, implementation)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_class_get_num_declared_members() {
    Diff::new(entry!(
        0x00db_a6f0,
        hkdataobject_a::hk_data_class_get_num_declared_members(Ptr) -> i32
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 0x7fff_ffff, 0x8000_0000, 0xffff_ffff])])
    .setup(|e, c| {
        world(e);
        let implementation = object(e, 0x20, &[], &[c.word(0)]);
        vec![handle(e, implementation)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_object_member_at() {
    // The index; the record the slot fills.
    Diff::new(entry!(
        0x00db_a720,
        hkdataobject_a::fn_00dba720(Ptr, u32, u32) -> u32
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 0xffff_ffff])])
    .setup(|e, c| {
        world(e);
        let implementation = object(e, 0x20, &[], &[0x1234_5678]);
        let this = handle(e, implementation);
        let record = block(e, 0x14, &[0x5555_5555; 5]);
        vec![this, c.word(0), record]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_class_get_num_members() {
    Diff::new(entry!(
        0x00db_a730,
        hkdataobject_a::hk_data_class_get_num_members(Ptr) -> i32
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 0x7fff_ffff, 0x8000_0000, 0xffff_ffff])])
    .setup(|e, c| {
        world(e);
        let implementation = object(e, 0x20, &[], &[c.word(0)]);
        vec![handle(e, implementation)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_class_word_at() {
    Diff::new(entry!(
        0x00db_a740,
        hkdataobject_a::fn_00dba740(Ptr, u32) -> u32
    ))
    .hk()
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        let implementation = object(e, 0x20, &[], &[0x1234_5678]);
        let this = handle(e, implementation);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_object_constructor() {
    // No implementation or one; its 32-bit count (the wrap included) and its 16-bit count.
    Diff::new(entry!(
        0x00db_a760,
        hkdataobject_a::hk_data_object_constructor(Ptr, u32) -> Ptr
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 0xffff_ffff]),
        Input::Of(&[0, 0xffff]),
    ])
    .setup(|e, c| {
        world(e);
        let implementation = if c.word(0) == 0 {
            0
        } else {
            counted_implementation(e, c.word(2) as u16, c.word(1))
        };
        vec![handle(e, 0x9999_9999), implementation]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_object_constructor_copy() {
    // The other handle's implementation: none or one; its counts.
    Diff::new(entry!(
        0x00db_a780,
        hkdataobject_a::hk_data_object_constructor_ov2(Ptr, Ptr) -> Ptr
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 0xffff_ffff]),
        Input::Of(&[0, 0xffff]),
    ])
    .setup(|e, c| {
        world(e);
        let implementation = if c.word(0) == 0 {
            0
        } else {
            counted_implementation(e, c.word(2) as u16, c.word(1))
        };
        vec![handle(e, 0x9999_9999), handle(e, implementation)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_object_destructor() {
    // No implementation or one; its 32-bit count (zero runs the deleting destructor, the wrap and
    // two do not) and its 16-bit count.
    Diff::new(entry!(
        0x00db_a7f0,
        hkdataobject_a::hk_data_object_destructor(Ptr)
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2, 0xffff_ffff]),
        Input::Of(&[0, 0xffff]),
    ])
    .setup(|e, c| {
        world(e);
        let implementation = if c.word(0) == 0 {
            0
        } else {
            counted_implementation(e, c.word(2) as u16, c.word(1))
        };
        vec![handle(e, implementation)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_object_get_handle() {
    // A null implementation, a separate returned record, or a record overlapping the output.
    Diff::new(entry!(
        0x00db_a810,
        hkdataobject_a::hk_data_object_get_handle(Ptr, Ptr) -> Ptr
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Word, Input::Word])
    .setup(|e, c| {
        world(e);
        let buffer = block(e, 12, &[0x7777_7777, c.word(1), c.word(2)]);
        let record = buffer + 4;
        let implementation = if c.word(0) == 0 {
            0
        } else {
            object(e, 0x20, &[], &[record])
        };
        let this = handle(e, implementation);
        let out = if c.word(0) == 2 {
            buffer
        } else {
            block(e, 8, &[0x7777_7777; 2])
        };
        vec![this, out]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_object_get_class() {
    Diff::new(entry!(
        0x00db_a850,
        hkdataobject_a::hk_data_object_get_class(Ptr, Ptr) -> Ptr
    ))
    .hk()
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        let implementation = object(e, 0x20, &[], &[c.word(0)]);
        let this = handle(e, implementation);
        let out = block(e, 8, &[0x7777_7777; 2]);
        vec![this, out]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_object_operator() {
    // The key; the record the slot gets.
    Diff::new(entry!(
        0x00db_a870,
        hkdataobject_a::hk_data_object_operator(Ptr, Ptr, u32) -> Ptr
    ))
    .hk()
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        let implementation = object(e, 0x20, &[], &[0x1234_5678]);
        let this = handle(e, implementation);
        let out = block(e, 0x14, &[0x7777_7777; 5]);
        vec![this, out, c.word(0)]
    })
    .run()
    .assert_same();
}

// ---- The data object handles (second group) ----

/// The member selector of a `hkDataObject::Value` handle (its word +4).
const DATA_MEMBER: u32 = 0x77;

/// A two-word `hkDataObject::Value` handle whose implementation is a stand-in object: its slots
/// log their arguments and return a full-width word distinct from the member selector.
fn value_handle(e: &mut Engine) -> u32 {
    let implementation = object(e, 0x40, &[], &[0x8765_4321]);
    block(e, 8, &[implementation, DATA_MEMBER])
}

/// A 0x10-byte result record for the functions that return one.
fn result_record(e: &mut Engine) -> u32 {
    block(e, 0x10, &[0xaaaa_aaaa; 4])
}

/// The member-info slot logs the index and copies the class fixture's type into the record.
fn member_info_slot(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x28, a[1]);
    e.mem.set_u32(a[2] + 8, e.mem.u32(a[0] + 8));
    ret(0)
}

/// A value's real slot (+0x3c): logs the member and answers 2.5 in `ST0`.
fn real_slot(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x3c, a[1]);
    ret_f(2.5)
}

#[test]
fn havok_data_object_operator_ov2() {
    Diff::new(entry!(
        0x00db_a890,
        hkdataobject_b::hk_data_object_operator_ov2(Ptr, Ptr, u32) -> Ptr
    ))
    .hk()
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        vec![value_handle(e), result_record(e), c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_object_fn_00dba8b0() {
    Diff::new(entry!(0x00db_a8b0, hkdataobject_b::fn_00dba8b0(Ptr) -> u32))
        .hk()
        .setup(|e, _| {
            world(e);
            vec![value_handle(e)]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_data_object_fn_00dba8c0() {
    Diff::new(entry!(0x00db_a8c0, hkdataobject_b::fn_00dba8c0(Ptr, u32) -> u32))
        .hk()
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            vec![value_handle(e), c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_data_object_fn_00dba8d0() {
    Diff::new(entry!(0x00db_a8d0, hkdataobject_b::fn_00dba8d0(Ptr, u32) -> u32))
        .hk()
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            e.register(VT_FN + 0x1c, any_slot);
            vec![value_handle(e), c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_data_object_fn_00dba8e0() {
    Diff::new(entry!(0x00db_a8e0, hkdataobject_b::fn_00dba8e0(Ptr, u32) -> u32))
        .hk()
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            vec![value_handle(e), c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_data_object_fn_00dba8f0() {
    Diff::new(entry!(
        0x00db_a8f0,
        hkdataobject_b::fn_00dba8f0(Ptr, Ptr, u32) -> Ptr
    ))
    .hk()
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        vec![value_handle(e), result_record(e), c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_object_has_member() {
    Diff::new(entry!(
        0x00db_a910,
        hkdataobject_b::hk_data_object_has_member(Ptr, u32) -> u32
    ))
    .hk()
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        vec![value_handle(e), c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_object_value_get_type() {
    // No implementation (0), or one whose class's member-info slot fills the record.
    Diff::new(entry!(
        0x00db_a920,
        hkdataobject_b::hk_data_object_value_get_type(Ptr) -> u32
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 3, 0x10])])
    .local_at(VT_FN + 0x28, 2, 0x14)
    .setup(|e, c| {
        world(e);
        e.register(VT_FN + 0x28, member_info_slot);
        if c.word(0) == 0 {
            vec![block(e, 8, &[0, DATA_MEMBER])]
        } else {
            let class = object(e, 0x40, &[], &[5, c.word(1)]);
            let implementation = object(e, 0x40, &[], &[class]);
            vec![block(e, 8, &[implementation, DATA_MEMBER])]
        }
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_object_is_null() {
    Diff::new(entry!(
        0x00db_a980,
        hkdataobject_b::hk_data_object_is_null(Ptr) -> bool
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 0x1234])])
    .setup(|e, c| vec![block(e, 8, &[c.word(0), DATA_MEMBER])])
    .run()
    .assert_same();
}

#[test]
fn havok_data_object_value_as_int() {
    Diff::new(entry!(
        0x00db_a990,
        hkdataobject_b::hk_data_object_value_as_int(Ptr) -> u32
    ))
    .hk()
    .setup(|e, _| {
        world(e);
        vec![value_handle(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_object_value_as_vec() {
    Diff::new(entry!(
        0x00db_a9a0,
        hkdataobject_b::hk_data_object_value_as_vec(Ptr, u32) -> u32
    ))
    .hk()
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        let vector = block(e, 16, &[ONE, HALF, SIGN, 0]);
        e.register(VT_FN + 0x38, any_slot);
        vec![data_handle_from(e, &[vector], DATA_MEMBER), c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_object_value_as_string() {
    Diff::new(entry!(
        0x00db_a9c0,
        hkdataobject_b::hk_data_object_value_as_string(Ptr) -> u32
    ))
    .hk()
    .setup(|e, _| {
        world(e);
        vec![value_handle(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_object_value_as_object() {
    // The slot's object: none (the constructor's null branch), or an implementation whose
    // reference counts both go up.
    Diff::new(entry!(
        0x00db_a9d0,
        hkdataobject_b::hk_data_object_value_as_object(Ptr, Ptr) -> Ptr
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        world(e);
        // This object returns a pointer in slot 0x34.
        e.register(VT_FN + 0x34, any_slot);
        let target = if c.word(0) == 0 {
            0
        } else {
            let target = block(e, 0x10, &[0; 4]);
            e.mem.set_u16(target + 6, 3);
            e.mem.set_u32(target + 8, 4);
            target
        };
        let implementation = object(e, 0x40, &[], &[target]);
        let holder = block(e, 8, &[implementation, DATA_MEMBER]);
        vec![holder, block(e, 8, &[0; 2])]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_object_value_as_real() {
    Diff::new(entry!(
        0x00db_aa00,
        hkdataobject_b::hk_data_object_value_as_real(Ptr) -> f32
    ))
    .hk()
    .setup(|e, _| {
        world(e);
        e.register(VT_FN + 0x3c, real_slot);
        vec![value_handle(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_object_fn_00dbaa10() {
    Diff::new(entry!(0x00db_aa10, hkdataobject_b::fn_00dbaa10(Ptr, u32)))
        .hk()
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            vec![value_handle(e), c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_data_object_value_operator() {
    // Positive and negative ints: the high word is the sign extension.
    Diff::new(entry!(
        0x00db_aa30,
        hkdataobject_b::hk_data_object_value_operator(Ptr, i32)
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 0x7fff_ffff, 0xffff_fffe, 0x8000_0000])])
    .setup(|e, c| {
        world(e);
        vec![value_handle(e), c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_object_value_operator_ov2() {
    Diff::new(entry!(
        0x00db_aa50,
        hkdataobject_b::hk_data_object_value_operator_ov2(Ptr, Ptr)
    ))
    .hk()
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, c| {
        world(e);
        vec![value_handle(e), block(e, 8, &[c.word(0), c.word(1)])]
    })
    .run()
    .assert_same();
}

// ---- The data handles ----

/// The stand-in vtable's slots and the call log, for the data handles.
fn data_world(e: &mut Engine) {
    e.map(LOG, 0x4000);
    for s in (0..VT_SLOTS).step_by(4) {
        e.register(VT_FN + s, any_slot);
    }
}

/// A two-word handle: the implementation at +0 and the member or element at +4.
fn data_handle(e: &mut Engine, implementation: u32, member: u32) -> u32 {
    let handle = e.mem.alloc(8);
    e.mem.set_u32(handle, implementation);
    e.mem.set_u32(handle + 4, member);
    handle
}

/// An implementation object with a stand-in vtable and the reference counts at +6 and +8.
fn data_implementation(e: &mut Engine, small: u16, big: u32) -> u32 {
    let vt = vtable(e, &[]);
    let implementation = e.mem.alloc(0x40);
    e.mem.set_u32(implementation, vt);
    e.mem.set_u16(implementation + 6, small);
    e.mem.set_u32(implementation + 8, big);
    implementation
}

/// A stand-in slot answering a float in `ST0`.
fn float_slot(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x99, a.first().copied().unwrap_or(0));
    ret_f(1.5)
}

#[test]
fn havok_data_object_value_fn_aa90() {
    Diff::new(entry!(
        0x00db_aa90,
        hkdataobject_c::fn_00dbaa90(Ptr, u32, u32)
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0, 0x77, 0xffff_ffff]),
        Input::Of(&[1, 2]),
        Input::Of(&[3, 4]),
    ])
    .setup(|e, c| {
        data_world(e);
        let implementation = data_implementation(e, 0, 0);
        let handle = data_handle(e, implementation, c.word(0));
        vec![handle, c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_object_value_operator_ov3() {
    Diff::new(entry!(
        0x00db_aab0,
        hkdataobject_c::hk_data_object_value_operator_ov3(Ptr, f32)
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 0x55]), Input::F32])
    .setup(|e, c| {
        data_world(e);
        let implementation = data_implementation(e, 0, 0);
        let handle = data_handle(e, implementation, c.word(0));
        vec![handle, c.f32(1).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_object_value_set_vec() {
    Diff::new(entry!(
        0x00db_ab10,
        hkdataobject_c::hk_data_object_value_set_vec(Ptr, u32, u32)
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0, 0x66]),
        Input::Of(&[0x1000, 0x2000]),
        Input::Of(&[0, 3]),
    ])
    .setup(|e, c| {
        data_world(e);
        let implementation = data_implementation(e, 0, 0);
        let handle = data_handle(e, implementation, c.word(0));
        vec![handle, c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_object_value_operator_ov4() {
    Diff::new(entry!(
        0x00db_ab30,
        hkdataobject_c::hk_data_object_value_operator_ov4(Ptr, u32)
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 0x88]), Input::Word])
    .setup(|e, c| {
        data_world(e);
        let implementation = data_implementation(e, 0, 0);
        let handle = data_handle(e, implementation, c.word(0));
        vec![handle, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_array_constructor() {
    // No implementation, counts that wrap, and ordinary counts.
    Diff::new(entry!(
        0x00db_ab50,
        hkdataobject_c::hk_data_array_constructor(Ptr, u32) -> Ptr
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        data_world(e);
        let implementation = match c.word(0) {
            0 => 0,
            1 => data_implementation(e, 0xffff, 0xffff_ffff),
            2 => data_implementation(e, 0, 1),
            _ => data_implementation(e, 7, 9),
        };
        let this = e.mem.alloc(4);
        vec![this, implementation]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_array_destructor() {
    // No implementation, a count reaching zero (its slot 0 runs), one left, and a wrapping one.
    Diff::new(entry!(
        0x00db_ab70,
        hkdataobject_c::hk_data_array_destructor(Ptr)
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        data_world(e);
        let implementation = match c.word(0) {
            0 => 0,
            1 => data_implementation(e, 0, 1),
            2 => data_implementation(e, 0xffff, 2),
            _ => data_implementation(e, 5, 0),
        };
        vec![data_handle(e, implementation, 0x1234)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_array_operator() {
    Diff::new(entry!(
        0x00db_ab90,
        hkdataobject_c::hk_data_array_operator(Ptr, Ptr, u32) -> Ptr
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 0x99, 0xffff_ffff])])
    .setup(|e, c| {
        data_world(e);
        let implementation = data_implementation(e, 0, 0);
        let handle = data_handle(e, implementation, 0x11);
        let out = block(e, 8, &[0x1111_1111; 2]);
        vec![handle, out, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_array_operator_ov2() {
    Diff::new(entry!(
        0x00db_abb0,
        hkdataobject_c::hk_data_array_operator_ov2(Ptr, Ptr, u32) -> Ptr
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 0xaa, 0xffff_ffff])])
    .setup(|e, c| {
        data_world(e);
        let implementation = data_implementation(e, 0, 0);
        let handle = data_handle(e, implementation, 0x22);
        let out = block(e, 8, &[0x2222_2222; 2]);
        vec![handle, out, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_array_set_size() {
    Diff::new(entry!(
        0x00db_abe0,
        hkdataobject_c::hk_data_array_set_size(Ptr, u32) -> u32
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 0xffff_ffff])])
    .setup(|e, c| {
        data_world(e);
        let implementation = data_implementation(e, 0, 0);
        let handle = data_handle(e, implementation, 0x33);
        vec![handle, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_array_get_size() {
    Diff::new(entry!(
        0x00db_ac00,
        hkdataobject_c::hk_data_array_get_size(Ptr) -> i32
    ))
    .hk()
    .inputs(&[])
    .setup(|e, _| {
        data_world(e);
        let implementation = data_implementation(e, 0, 0);
        e.mem.set_u32(implementation + 4, 0x8000_0001);
        vec![data_handle(e, implementation, 0x44)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_array_get_type() {
    Diff::new(entry!(
        0x00db_ac10,
        hkdataobject_c::hk_data_array_get_type(Ptr) -> u32
    ))
    .hk()
    .inputs(&[])
    .setup(|e, _| {
        data_world(e);
        let implementation = data_implementation(e, 0, 0);
        e.mem.set_u32(implementation + 4, 0x1234_5678);
        vec![data_handle(e, implementation, 0x55)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_array_get_class() {
    Diff::new(entry!(
        0x00db_ac20,
        hkdataobject_c::hk_data_array_get_class(Ptr, Ptr) -> Ptr
    ))
    .hk()
    .inputs(&[])
    .setup(|e, _| {
        data_world(e);
        let implementation = data_implementation(e, 0, 0);
        e.mem.set_u32(implementation + 4, 0x00aa_bbcc);
        let handle = data_handle(e, implementation, 0x66);
        let out = block(e, 4, &[0x3333_3333]);
        vec![handle, out]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_array_value_get_type() {
    Diff::new(entry!(
        0x00db_ac40,
        hkdataobject_c::hk_data_array_value_get_type(Ptr) -> u32
    ))
    .hk()
    .inputs(&[])
    .setup(|e, _| {
        data_world(e);
        let implementation = data_implementation(e, 0, 0);
        e.mem.set_u32(implementation + 4, 0x4242);
        vec![data_handle(e, implementation, 0x77)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_array_value_as_vec() {
    Diff::new(entry!(
        0x00db_ac50,
        hkdataobject_c::hk_data_array_value_as_vec(Ptr, u32) -> u32
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 0xdead, 0xffff_ffff])])
    .setup(|e, c| {
        data_world(e);
        let implementation = data_implementation(e, 0, 0);
        let handle = data_handle(e, implementation, 0x88);
        vec![handle, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_array_value_as_string() {
    Diff::new(entry!(
        0x00db_ac70,
        hkdataobject_c::hk_data_array_value_as_string(Ptr) -> u32
    ))
    .hk()
    .inputs(&[])
    .setup(|e, _| {
        data_world(e);
        let implementation = data_implementation(e, 0, 0);
        e.mem.set_u32(implementation + 4, 0x5151);
        vec![data_handle(e, implementation, 0x99)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_array_value_as_real() {
    Diff::new(entry!(
        0x00db_ac80,
        hkdataobject_c::hk_data_array_value_as_real(Ptr) -> f32
    ))
    .hk()
    .inputs(&[])
    .setup(|e, _| {
        data_world(e);
        e.register(VT_FN + 0x30, float_slot);
        let implementation = data_implementation(e, 0, 0);
        vec![data_handle(e, implementation, 0xaa)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_array_value_as_int() {
    Diff::new(entry!(
        0x00db_ac90,
        hkdataobject_c::hk_data_array_value_as_int(Ptr) -> u32
    ))
    .hk()
    .inputs(&[])
    .setup(|e, _| {
        data_world(e);
        let implementation = data_implementation(e, 0, 0);
        e.mem.set_u32(implementation + 4, 0x6161);
        vec![data_handle(e, implementation, 0xbb)]
    })
    .run()
    .assert_same();
}
// ---- The Havok data objects' array implementations ----

/// A `this` object (0x20 bytes) whose embedded `hkArray` at `+0xc` is `data`/`size`/`flags`; the
/// words around it a pattern.
fn this_array(e: &mut Engine, size: u32, capacity: u32, owned: bool) -> u32 {
    let data = block(e, 0x40, &[0x6666_6666; 16]);
    let flags = if owned {
        capacity
    } else {
        capacity | 0x8000_0000
    };
    let this = block(e, 0x20, &[0x5555_5555; 8]);
    e.mem.set_u32(this + 0xc, data);
    e.mem.set_u32(this + 0x10, size);
    e.mem.set_u32(this + 0x14, flags);
    this
}

#[test]
fn havok_vec_array_clear() {
    // What the count held.
    Diff::new(entry!(
        0x00dc_9b10,
        hkdataobjectdict_a::vec_array_implementation_clear(u32)
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 0x1234_5678, u32::MAX])])
    .setup(|e, c| {
        world(e);
        let this = block(e, 0x20, &[0x5555_5555; 8]);
        e.mem.set_u32(this + 0x10, c.word(0));
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_fn_00dc9bc0() {
    Diff::new(entry!(0x00dc_9bc0, hkdataobjectdict_a::fn_00dc9bc0() -> u32))
        .hk()
        .run()
        .assert_same();
}

#[test]
fn havok_array_of_tuples_view_get_size() {
    // The array's tuple size.
    Diff::new(entry!(
        0x00dc_6fe0,
        hkdataobjectdict_a::array_of_tuples_view_get_size(Ptr) -> i32
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 7, 0xffff_ffff])])
    .setup(|e, c| {
        world(e);
        let tuples = block(e, 0x28, &[0x5555_5555; 10]);
        e.mem.set_i32(tuples + 0x24, c.word(0) as i32);
        let view = block(e, 0x14, &[0x4444_4444; 5]);
        e.mem.set_u32(view + 0xc, tuples);
        vec![view]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_object_array_set_size() {
    // The starting size; the capacity word (owned or not); the new size.
    Diff::new(entry!(
        0x00dc_9bd0,
        hkdataobjectdict_a::basic_array_implementation_object_set_size(u32, i32)
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0, 2, 5]),
        Input::Of(&[0x8000_0004, 2, 8]),
        Input::Of(&[1, 4, 6]),
    ])
    .setup(|e, c| {
        batch_world(e);
        e.register(0x00ec_44d0, words_slot);
        let this = this_array(
            e,
            c.word(0),
            c.word(1) & 0x3fff_ffff,
            c.word(1) & 0x8000_0000 == 0,
        );
        vec![this, c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_u8_array_reserve() {
    // The capacity word (owned or not); the count.
    Diff::new(entry!(
        0x00dc_9cd0,
        hkdataobjectdict_a::basic_array_implementation_u8_reserve(u32, i32)
    ))
    .hk()
    .inputs(&[Input::Of(&[0x8000_0004, 2, 8]), Input::Of(&[0, 3, 6])])
    .setup(|e, c| {
        batch_world(e);
        e.register(0x00ec_44d0, words_slot);
        let this = this_array(e, 1, c.word(0) & 0x3fff_ffff, c.word(0) & 0x8000_0000 == 0);
        vec![this, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_i64_array_reserve() {
    // The capacity word (owned or not); the count.
    Diff::new(entry!(
        0x00dc_9d70,
        hkdataobjectdict_a::basic_array_implementation_i64_reserve(u32, i32)
    ))
    .hk()
    .inputs(&[Input::Of(&[0x8000_0004, 2, 8]), Input::Of(&[0, 3, 6])])
    .setup(|e, c| {
        batch_world(e);
        e.register(0x00ec_44d0, words_slot);
        let this = this_array(e, 1, c.word(0) & 0x3fff_ffff, c.word(0) & 0x8000_0000 == 0);
        vec![this, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_object_array_reserve() {
    // The capacity word (owned or not); the count.
    Diff::new(entry!(
        0x00dc_9e20,
        hkdataobjectdict_a::basic_array_implementation_object_reserve(u32, i32)
    ))
    .hk()
    .inputs(&[Input::Of(&[0x8000_0004, 2, 8]), Input::Of(&[0, 3, 6])])
    .setup(|e, c| {
        batch_world(e);
        e.register(0x00ec_44d0, words_slot);
        let this = this_array(e, 1, c.word(0) & 0x3fff_ffff, c.word(0) & 0x8000_0000 == 0);
        vec![this, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_pointer_array_as_object() {
    // The element index.
    Diff::new(entry!(
        0x00dc_a080,
        hkdataobjectdict_a::pointer_array_implementation_as_object(u32, i32) -> u32
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, c| {
        world(e);
        let data = block(
            e,
            0x10,
            &[0x1111_1111, 0x2222_2222, 0x3333_3333, 0x4444_4444],
        );
        let this = block(e, 0x10, &[0x5555_5555, 0, 0, 0]);
        e.mem.set_u32(this + 0xc, data);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_byte_array_as_int() {
    // The element index.
    Diff::new(entry!(
        0x00dc_a1e0,
        hkdataobjectdict_a::byte_array_implementation_as_int(u32, i32) -> u32
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, c| {
        world(e);
        let data = block(e, 4, &[0x807f_ff00]);
        let this = block(e, 0x10, &[0x5555_5555, 0, 0, 0]);
        e.mem.set_u32(this + 0xc, data);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_byte_array_set_int() {
    // The element index; the value (its low byte).
    Diff::new(entry!(
        0x00dc_a1f0,
        hkdataobjectdict_a::byte_array_implementation_set_int(u32, i32, u8)
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[0, 0x80, 0xffff_ff12])])
    .setup(|e, c| {
        world(e);
        let data = block(e, 4, &[0x807f_ff00]);
        let this = block(e, 0x10, &[0x5555_5555, 0, 0, 0]);
        e.mem.set_u32(this + 0xc, data);
        vec![this, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_int_array_as_int() {
    // The element index.
    Diff::new(entry!(
        0x00dc_a280,
        hkdataobjectdict_a::int_array_implementation_as_int(u32, i32) -> u32
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        world(e);
        let data = block(
            e,
            0x18,
            &[
                0x1111_1111,
                0xaaaa_aaaa,
                0x2222_2222,
                0xbbbb_bbbb,
                0x3333_3333,
                0xcccc_cccc,
            ],
        );
        let this = block(e, 0x10, &[0x5555_5555, 0, 0, 0]);
        e.mem.set_u32(this + 0xc, data);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

// ---- The data object dictionary, part B ----

/// The string-map doubles' state, in the map block: the entry count and the address of the
/// entries' values.
const MAP_COUNT: u32 = 0x90;
const MAP_VALUES: u32 = 0x94;

/// The string map's iteration, as a real map would run it over `MAP_COUNT` entries: the iterator
/// starts at 0, is valid below the count, names the value at `MAP_VALUES + 4 * iterator`, and
/// moves on by one.
fn string_map_slots(e: &mut Engine) {
    e.register(0x00d8_7410, |e, a| {
        log(e, 0x7410, a[0]);
        ret(0)
    });
    e.register(0x00d8_74b0, |e, a| {
        log(e, 0x74b0, a[2]);
        let count = e.mem.u32(a[0] + MAP_COUNT);
        e.mem.set_u8(a[1], u8::from(a[2] < count));
        ret(0)
    });
    e.register(0x00d8_7440, |e, a| {
        log(e, 0x7440, a[1]);
        let values = e.mem.u32(a[0] + MAP_VALUES);
        ret(e.mem.u32(values.wrapping_add(a[1].wrapping_mul(4))))
    });
    e.register(0x00d8_7480, |e, a| {
        log(e, 0x7480, a[1]);
        ret(a[1].wrapping_add(1))
    });
}

/// A string map of `count` entries, their values `0xa1`, `0xb2`, ...
fn string_map(e: &mut Engine, count: u32) -> u32 {
    let values = block(e, 0x20, &[0xa1, 0xb2, 0xc3, 0xd4, 0xe5, 0xf6, 0, 0]);
    let map = block(e, 0x100, &[0; 64]);
    e.mem.set_u32(map + MAP_COUNT, count);
    e.mem.set_u32(map + MAP_VALUES, values);
    map
}

/// A word `hkArray` (data, size, capacity): room for eight when `room` is 1, otherwise none.
fn word_array(e: &mut Engine, room: u32) -> u32 {
    let data = block(e, 0x40, &[0xeeee_eeee; 16]);
    let capacity = if room == 1 { 8 } else { 0 };
    block(e, 0x10, &[data, 0, capacity, 0])
}

#[test]
fn havok_int_array_set_all() {
    // The count: none, below the capacity, past it (a grow), negative.
    Diff::new(entry!(
        0x00dc_a2f0,
        hkdataobjectdict_b::int_array_implementation_set_all(u32, u32, i32)
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 3, 0xffff_ffff, 5])])
    .setup(|e, c| {
        batch_world(e);
        let source = block(e, 8, &[0x01, 0x00, 0x7f, 0x80, 0xff, 0x1234, 0, 0]);
        let data = block(e, 0x80, &[0xaaaa_aaaa; 32]);
        let this = block(e, 0x20, &[0, 0, 0, data, 2, 2]);
        vec![this, source, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_hk_data_world_dict_get_type() {
    // A world or a null one (it is never read).
    Diff::new(entry!(
        0x00dc_72f0,
        hkdataobjectdict_b::hk_data_world_dict_get_type(Ptr, u32) -> u32
    ))
    .hk()
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let this = if c.word(0) == 0 {
            0
        } else {
            block(e, 0x10, &[0x1234_5678; 4])
        };
        let out = block(e, 4, &[0xdead_beef]);
        vec![this, out]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_hk_data_world_dict_find_all_classes() {
    // The class map's entries (none, two); the result array's room (full, some).
    Diff::new(entry!(
        0x00dc_7390,
        hkdataobjectdict_b::hk_data_world_dict_find_all_classes(Ptr, u32)
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 2]), Input::Of(&[1, 0])])
    .setup(|e, c| {
        batch_world(e);
        string_map_slots(e);
        let map = string_map(e, c.word(0));
        let world = block(e, 0x10, &[0, 0, map, 0]);
        let out = word_array(e, c.word(1));
        vec![world, out]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_unnamed_73e0() {
    Diff::new(entry!(0x00dc_73e0, hkdataobjectdict_b::fn_00dc73e0(u32) -> u32))
        .hk()
        .inputs(&[Input::Word])
        .run()
        .assert_same();
}

#[test]
fn havok_vec_array_reserve() {
    // The count and the stride, both signed: the product wraps.
    Diff::new(entry!(
        0x00dc_9b20,
        hkdataobjectdict_b::vec_array_implementation_reserve(u32, i32)
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0, 1, 3, 0xffff_ffff, 6]),
        Input::Of(&[4, 0x10, 0, 0xffff_ffff, 0x4000_0000]),
    ])
    .setup(|e, c| {
        batch_world(e);
        let data = block(e, 0x80, &[0xaaaa_aaaa; 32]);
        let this = block(e, 0x20, &[0, 0, 0, data, 0, 2, c.word(1)]);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_vec_array_set_size() {
    // The count and the stride; the array starts with two elements of capacity two.
    Diff::new(entry!(
        0x00dc_9b60,
        hkdataobjectdict_b::vec_array_implementation_set_size(u32, i32)
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 3, 0xffff_ffff]), Input::Of(&[1, 4])])
    .setup(|e, c| {
        batch_world(e);
        let data = block(e, 0x80, &[0xaaaa_aaaa; 32]);
        let this = block(e, 0x20, &[0, 0, 0, data, 2, 2, c.word(1)]);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_struct_array_object_is_valid() {
    // The index: below, at and past the count (two), and the extremes.
    Diff::new(entry!(
        0x00dc_b170,
        hkdataobjectdict_b::struct_array_object_is_valid(u32, i32) -> bool
    ))
    .hk()
    .inputs(&[Input::Of(&[
        0,
        1,
        2,
        3,
        0xffff_ffff,
        0x8000_0000,
        0x7fff_ffff,
    ])])
    .setup(|e, c| {
        let array = block(e, 0x20, &[0, 0, 0, 0, 2]);
        let this = block(e, 0x10, &[0, 0, 0, array]);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_object_tracker_find_tracked_classes() {
    // The class map's entries (none, one, three); the result array's room (full, some).
    Diff::new(entry!(
        0x00dc_9240,
        hkdataobjectdict_b::object_tracker_find_tracked_classes(u32, u32)
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[1, 0])])
    .setup(|e, c| {
        batch_world(e);
        string_map_slots(e);
        let map = string_map(e, c.word(0));
        let out = word_array(e, c.word(1));
        vec![map, out]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_vec_array_as_vec() {
    // The index and the stride, both signed: the product wraps.
    Diff::new(entry!(
        0x00dc_9ab0,
        hkdataobjectdict_b::vec_array_implementation_as_vec(u32, i32) -> u32
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0, 1, 0xffff_ffff, 2, 0x4000_0000, 0x8000_0000, 0x7fff_ffff]),
        Input::Of(&[0, 4, 0xffff_ffff, 0x10]),
    ])
    .setup(|e, c| {
        let data = block(e, 0x40, &[0xaaaa_aaaa; 16]);
        let this = block(e, 0x20, &[0, 0, 0, data, 0, 0, c.word(1)]);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_real_array_as_real() {
    // The stored float (NaNs included: the x87 load quiets them); which element.
    Diff::new(entry!(
        0x00dc_a5c0,
        hkdataobjectdict_b::real_array_implementation_as_real(u32, i32) -> f64
    ))
    .hk()
    .inputs(&[Input::F32, Input::Of(&[0, 1])])
    .setup(|e, c| {
        let data = block(e, 8, &[bits(c, 0), 0x3f80_0000]);
        let this = block(e, 0x20, &[0, 0, 0, data]);
        vec![this, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_hk_data_class_dict_get_name() {
    // The name in the class-name handle.
    Diff::new(entry!(
        0x00dc_ac10,
        hkdataobjectdict_b::hk_data_class_dict_get_name(Ptr) -> u32
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 0x1234, 0xffff_ffff])])
    .setup(|e, c| {
        let handle = block(e, 0x10, &[0, 0, c.word(0), 0]);
        let this = block(e, 0x40, &[0, 0, 0, 0, handle]);
        vec![this]
    })
    .run()
    .assert_same();
}

// ---- hkDataObjectDict and the array implementations ----

/// `TlsGetValue` for these tests: the router at `LOG + 0x3f20`, whose `+0x10` word is the
/// allocator a caller hands on. The router itself (`00c85750`) is a family member, so it is not
/// replaced; its TLS index is set and this plain callee answers the lookup.
fn router_tls(_: &mut Engine, a: &[u32]) -> Ret {
    ret(if a[0] == ROUTER_INDEX {
        LOG + 0x3f20
    } else {
        0
    })
}

#[test]
fn havok_data_object_dict_is_valid() {
    // The index: below the count, at it and above (signed, including -1 and the minimum).
    Diff::new(entry!(
        0x00dc_9530,
        hkdataobjectdict_c::hk_data_object_dict_is_valid(
            Ptr<hkdataobjectdict_c::HkDataObjectDict>,
            i32,
        ) -> bool
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 0xffff_ffff, 0x8000_0000])])
    .setup(|e, c| {
        world(e);
        let dict = block(e, 0x1c, &[0x1111_1111; 7]);
        e.mem.set_i32(dict + 0x14, 2);
        vec![dict, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_object_dict_get_member_name() {
    // The record index: two records, past them, and -1 (whose shifted index wraps to 0).
    Diff::new(entry!(
        0x00dc_9540,
        hkdataobjectdict_c::hk_data_object_dict_get_member_name(
            Ptr<hkdataobjectdict_c::HkDataObjectDict>,
            i32,
        ) -> u32
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 2, 0x8000_0000])])
    .setup(|e, c| {
        world(e);
        let records = block(
            e,
            0x40,
            &[
                0x1111_2222,
                0,
                0,
                0,
                0x3333_4444,
                0,
                0,
                0,
                0x5555_6666,
                0,
                0,
                0,
            ],
        );
        let dict = block(e, 0x1c, &[0; 7]);
        e.mem.set_u32(dict + 0x10, records);
        vec![dict, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_int_array_set_int() {
    // The element index (0, 1, 3 and the minimum, whose product wraps to 0); the value stored
    // (0, 1, the largest int and the smallest, -1).
    Diff::new(entry!(
        0x00dc_a290,
        hkdataobjectdict_c::int_array_implementation_set_int(u32, i32, i32)
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0, 1, 3, 0x8000_0000]),
        Input::Of(&[0, 1, 0x7fff_ffff, 0x8000_0000, 0xffff_ffff]),
    ])
    .setup(|e, c| {
        world(e);
        let data = block(e, 0x40, &[0xaaaa_aaaa; 16]);
        let this = block(e, 0x10, &[0, 0, 0, data]);
        vec![this, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_int_array_as_int64() {
    // The element index: 0, 1, 3 and the minimum (wrapped to 0).
    Diff::new(entry!(
        0x00dc_a2b0,
        hkdataobjectdict_c::int_array_implementation_as_int64(u32, i32) -> u64
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 3, 0x8000_0000])])
    .setup(|e, c| {
        world(e);
        let data = block(
            e,
            0x40,
            &[
                0x1111_2222,
                0x3333_4444,
                0x5555_6666,
                0x7777_8888,
                0x9999_aaaa,
                0xbbbb_cccc,
                0xdddd_eeee,
                0xffff_0001,
                0x1234_5678,
                0x9abc_def0,
            ],
        );
        let this = block(e, 0x10, &[0, 0, 0, data]);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_int_array_set_all_ov2() {
    // The count (empty, one, three and -1, which loops not at all) and the capacity (full, which
    // asks the allocator to grow, or roomy).
    Diff::new(entry!(
        0x00dc_a360,
        hkdataobjectdict_c::int_array_implementation_set_all_ov2(u32, u32, i32)
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 3, 0xffff_ffff]), Input::Of(&[0, 4])])
    .setup(|e, c| {
        world(e);
        e.mem.set_u32(0x0126_8108, ROUTER_INDEX);
        e.register(TLS_GET_VALUE, router_tls);
        // The reserve is a family member too, so it runs for real: its allocator is a stand-in
        // object and its blocks land in mapped memory.
        e.map(KNOBS, 0x1000);
        let allocator = allocator(e);
        words(e, LOG + 0x3f20, &[0, 0, 0, 0, allocator]);
        let data = block(e, 0x40, &[0xaaaa_aaaa; 16]);
        let source = block(e, 8, &[0x80, 0xff, 0x7f, 0x01, 0x00, 0x7e, 0x81, 0xfe]);
        let this = block(e, 0x18, &[0x1111_1111, 0, 0, data, 0, c.word(1)]);
        vec![this, source, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_real_array_set_real() {
    // The element index (0, 1, 3 and the minimum) and the float stored (swept).
    Diff::new(entry!(
        0x00dc_a5d0,
        hkdataobjectdict_c::real_array_implementation_set_real(u32, i32, f32)
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 3, 0x8000_0000]), Input::F32])
    .setup(|e, c| {
        world(e);
        let data = block(e, 0x40, &[0xaaaa_aaaa; 16]);
        let this = block(e, 0x10, &[0, 0, 0, data]);
        vec![this, c.word(0), bits(c, 1)]
    })
    .run()
    .assert_same();
}

/// The deleting destructor of a byte (element size 1) or int (8) array: the array owns its buffer
/// or not, and the flags ask for the block to be freed or not.
fn deleting_destructor(diff: Diff) -> Diff {
    diff.hk()
        .inputs(&[Input::Of(&[1, 0]), Input::Of(&[0, 1])])
        .setup(|e, c| {
            world(e);
            e.mem.set_u32(0x0126_8108, ROUTER_INDEX);
            e.register(TLS_GET_VALUE, router_tls);
            let allocator = object(e, 0x10, &[], &[0xdead_beef]);
            words(e, LOG + 0x3f20, &[0, 0, 0, 0, allocator]);
            let data = block(e, 0x40, &[0xaaaa_aaaa; 16]);
            let capacity = if c.word(0) == 1 { 4 } else { 4 | 0x8000_0000 };
            let this = block(e, 0x18, &[0x1111_2222, 0x14, 0, data, 2, capacity]);
            vec![this, c.word(1)]
        })
}

#[test]
fn havok_byte_array_deleting_destructor() {
    Diff::new(entry!(
        0x00dc_a750,
        hkdataobjectdict_c::byte_array_implementation_deleting_destructor(u32, u8) -> u32
    ))
    .with(deleting_destructor)
    .run()
    .assert_same();
}

#[test]
fn havok_int_array_deleting_destructor() {
    Diff::new(entry!(
        0x00dc_a7b0,
        hkdataobjectdict_c::int_array_implementation_deleting_destructor(u32, u8) -> u32
    ))
    .with(deleting_destructor)
    .run()
    .assert_same();
}

#[test]
fn havok_data_object_dict_get_handle() {
    // The handle's value: a word, and the largest (stored, never read).
    Diff::new(entry!(
        0x00dc_b0d0,
        hkdataobjectdict_c::hk_data_object_dict_get_handle(u32, u32) -> u32
    ))
    .hk()
    .inputs(&[Input::Of(&[0x1234, 0xffff_ffff])])
    .setup(|e, c| {
        world(e);
        let out = block(e, 0x10, &[0xaaaa_aaaa; 4]);
        vec![c.word(0), out]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_struct_array_object_get_member_name() {
    // The record index: two records, past them and the minimum (wrapped to 0).
    Diff::new(entry!(
        0x00dc_b190,
        hkdataobjectdict_c::struct_array_object_get_member_name(u32, i32) -> u32
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 2, 0x8000_0000])])
    .setup(|e, c| {
        world(e);
        let records = block(
            e,
            0x40,
            &[
                0x1111_2222,
                0,
                0x3333_4444,
                0,
                0x5555_6666,
                0,
                0x7777_8888,
                0,
            ],
        );
        let array = block(e, 0x10, &[0, 0, 0, records]);
        let this = block(e, 0x10, &[0, 0, 0, array]);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_object_dict_as_array() {
    // The member found among the records, no member info at all, and a member info with no
    // record yet (appended with a null value, or a zero one).
    const NAME: u32 = 0x1234_5678;
    Diff::new(entry!(
        0x00dc_bbf0,
        hkdataobjectdict_c::hk_data_object_dict_as_array(
            Ptr<hkdataobjectdict_c::HkDataObjectDict>,
            u32,
        ) -> u32
    ))
    .hk()
    .translation_calls_plainly(&[0x00dc_ba40])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        world(e);
        e.mem.set_u32(0x0126_8108, ROUTER_INDEX);
        e.register(TLS_GET_VALUE, router_tls);
        words(e, LOG + 0x3f20, &[0, 0, 0, 0, 0x0bad_0002]);
        let mode = c.word(0);
        let class = block(e, 0x40, &[0; 16]);
        let class_members = block(e, 0x18, &[0; 6]);
        e.mem.set_u32(class_members, NAME);
        e.mem
            .set_u32(class_members + 0x10, if mode == 2 { 8 } else { 0 });
        e.mem.set_u32(class + 0x28, class_members);
        e.mem.set_i32(class + 0x2c, if mode == 0 { 0 } else { 1 });
        // The dict's records start 0x10 into their block, so the -1 index's slot (records - 8)
        // stays mapped.
        let records = block(e, 0x80, &[0xaaaa_aaaa; 32]) + 0x10;
        if mode == 1 {
            e.mem.set_u32(records, 0x9999);
            e.mem.set_u32(records + 0x10, NAME);
            e.mem.set_u32(records + 0x18, 0x5555);
        }
        let count = if mode == 1 { 2 } else { 0 };
        let capacity = if mode >= 2 { 1 } else { 0x8000_0000 };
        let dict = block(e, 0x1c, &[0; 7]);
        e.mem.set_u32(dict + 0xc, class);
        e.mem.set_u32(dict + 0x10, records);
        e.mem.set_u32(dict + 0x14, count);
        e.mem.set_u32(dict + 0x18, capacity);
        vec![dict, NAME]
    })
    .run()
    .assert_same();
}

// ---- The data object, array and class handles ----

/// A handle whose implementation is a fresh stand-in object with `words` at `+4`.
fn data_handle_from(e: &mut Engine, words: &[u32], member: u32) -> u32 {
    let implementation = data_words_implementation(e, words);
    data_handle(e, implementation, member)
}

/// An implementation object whose slots answer from its words (the default stand-in at `+4`).
fn data_words_implementation(e: &mut Engine, words: &[u32]) -> u32 {
    object(e, 0x40, &[], words)
}

/// The class's info slot `0x1c` for the declared member iteration, `(this, index, record)`: logs
/// its words and writes `index` into the record.
fn data_record_slot(e: &mut Engine, a: &[u32]) -> Ret {
    for w in a {
        log(e, 0x1c00, *w);
    }
    e.mem.set_u32(a[2], a[1]);
    ret(0)
}

/// The class's parent slot `0x10`: the word at `this + 0x20`.
fn data_parent_slot(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x1000, a[0]);
    ret(e.mem.u32(a[0].wrapping_add(0x20)))
}

/// The class's member count slot `0x18`: the word at `this + 0x24`.
fn data_count_slot(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x1800, a[0]);
    ret(e.mem.u32(a[0].wrapping_add(0x24)))
}

/// The class's info slot `0x1c` for `getCinfo`, `(this, index, record)`: copies the five words of
/// the member's info from `this + 0x40 + index * 0x14` into the record.
fn data_info_slot(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x1c01, a[1]);
    let base = a[0]
        .wrapping_add(0x40)
        .wrapping_add(a[1].wrapping_mul(0x14));
    for k in 0..5 {
        let w = e.mem.u32(base.wrapping_add(4 * k));
        e.mem.set_u32(a[2].wrapping_add(4 * k), w);
    }
    ret(0)
}

#[test]
fn havok_data_array_value_as_object() {
    // The element; whether the slot's answer is an implementation to take a reference on.
    Diff::new(entry!(
        0x00db_aca0,
        hkdataobject_d::data_array_value_as_object(Ptr, Ptr) -> Ptr
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 0x77]), Input::Of(&[0, 1])])
    .setup(|e, c| {
        world(e);
        let target = object(e, 0x20, &[], &[0x1111_1111]);
        let answer = if c.word(1) == 1 { target } else { 0 };
        let this = data_handle_from(e, &[answer], c.word(0));
        let out = block(e, 8, &[0x7777_7777; 2]);
        vec![this, out]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_array_value_as_array() {
    // The element; whether the slot's answer is an implementation to take a reference on.
    Diff::new(entry!(
        0x00db_acd0,
        hkdataobject_d::data_array_value_as_array(Ptr, Ptr) -> Ptr
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 0x77]), Input::Of(&[0, 1])])
    .setup(|e, c| {
        world(e);
        let target = object(e, 0x20, &[], &[0x2222_2222]);
        let answer = if c.word(1) == 1 { target } else { 0 };
        let this = data_handle_from(e, &[answer], c.word(0));
        let out = block(e, 8, &[0x7777_7777; 2]);
        vec![this, out]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_array_value_operator() {
    // The element; the first word of the other handle.
    Diff::new(entry!(
        0x00db_ad00,
        hkdataobject_d::data_array_value_operator(Ptr, Ptr)
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0, 1, 0x77]),
        Input::Of(&[0, 0x1234, 0xffff_ffff]),
    ])
    .setup(|e, c| {
        world(e);
        let this = data_handle_from(e, &[0x5555_5555], c.word(0));
        let other = block(e, 4, &[c.word(1)]);
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_array_value_operator_ov2() {
    // The element; the float (a signalling NaN is quieted on the way).
    Diff::new(entry!(
        0x00db_ad20,
        hkdataobject_d::data_array_value_operator_ov2(Ptr, f32)
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 0x77]), Input::F32])
    .setup(|e, c| {
        world(e);
        e.register(VT_FN + 0x34, any_slot);
        let this = data_handle_from(e, &[0x5555_5555], c.word(0));
        vec![this, bits(c, 1)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_array_value_set_vec() {
    // The element; the vector's word; the word the function never reads.
    Diff::new(entry!(
        0x00db_ad60,
        hkdataobject_d::data_array_value_set_vec(Ptr, u32, u32)
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 0x77]), Input::Word, Input::Word])
    .setup(|e, c| {
        world(e);
        let this = data_handle_from(e, &[0x5555_5555], c.word(0));
        vec![this, c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_array_value_operator_ov3() {
    // The element; the value.
    Diff::new(entry!(
        0x00db_ada0,
        hkdataobject_d::data_array_value_operator_ov3(Ptr, u32)
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 0x77]), Input::Word])
    .setup(|e, c| {
        world(e);
        let this = data_handle_from(e, &[0x5555_5555], c.word(0));
        vec![this, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_array_value_operator_ov4() {
    // The element; the value.
    Diff::new(entry!(
        0x00db_adc0,
        hkdataobject_d::data_array_value_operator_ov4(Ptr, u32)
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 0x77]), Input::Word])
    .setup(|e, c| {
        world(e);
        let this = data_handle_from(e, &[0x5555_5555], c.word(0));
        vec![this, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_forward_80() {
    // The two words; the slot's answer.
    Diff::new(entry!(
        0x00db_ae10,
        hkdataobject_d::forward_80(Ptr, u32, u32) -> u32
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1]), Input::Word, Input::Word])
    .setup(|e, c| {
        world(e);
        let this = data_handle_from(e, &[0x1234_5678], c.word(0));
        vec![this, c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_forward_64() {
    // The two words; the slot's answer.
    Diff::new(entry!(
        0x00db_ae80,
        hkdataobject_d::forward_64(Ptr, u32, u32) -> u32
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1]), Input::Word, Input::Word])
    .setup(|e, c| {
        world(e);
        let this = data_handle_from(e, &[0x8765_4321], c.word(0));
        vec![this, c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_array_slot_1c_handle() {
    // The argument; whether the slot's answer is an implementation to take a reference on.
    Diff::new(entry!(
        0x00db_aea0,
        hkdataobject_d::array_slot_1c_handle(Ptr, Ptr, u32) -> Ptr
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .setup(|e, c| {
        world(e);
        e.register(VT_FN + 0x1c, any_slot);
        let target = object(e, 0x20, &[], &[0x3333_3333]);
        let answer = if c.word(1) == 1 { target } else { 0 };
        let this = data_handle_from(e, &[answer], 0);
        let out = block(e, 8, &[0x7777_7777; 2]);
        vec![this, out, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_class_get_all_member_info() {
    // The member count (none, one, three).
    Diff::new(entry!(
        0x00db_aed0,
        hkdataobject_d::class_get_all_member_info(Ptr, Ptr)
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, c| {
        world(e);
        e.register(VT_FN + 0x28, data_record_slot);
        let count = c.word(0);
        e.register(VT_FN + 0x24, data_count_slot);
        let mut words = [0u32; 9];
        words[8] = count;
        let implementation = data_words_implementation(e, &words);
        let this = block(e, 4, &[implementation]);
        let base = block(e, 0x60, &[0x8888_8888; 0x18]);
        let records = block(e, 4, &[base]);
        vec![this, records]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_class_get_all_declared_member_info() {
    // The declared member count (none, one, three).
    Diff::new(entry!(
        0x00db_af10,
        hkdataobject_d::class_get_all_declared_member_info(Ptr, Ptr)
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, c| {
        world(e);
        e.register(VT_FN + 0x1c, data_record_slot);
        let count = c.word(0);
        e.register(VT_FN + 0x18, data_count_slot);
        let mut words = [0u32; 9];
        words[8] = count;
        let implementation = data_words_implementation(e, &words);
        let this = block(e, 4, &[implementation]);
        let base = block(e, 0x60, &[0x8888_8888; 0x18]);
        let records = block(e, 4, &[base]);
        vec![this, records]
    })
    .run()
    .assert_same();
}

/// A null implementation or a handle whose slot 0x4 returns a two-word record.
/// Records 1 and 2 share their low word. Records 1 and 3 share their high word.
fn data_equal_operand(e: &mut Engine, which: u32) -> u32 {
    let words: &[u32] = match which {
        0 => return data_handle(e, 0, 0),
        1 => &[0x1111_1111, 0xaaaa_aaaa],
        2 => &[0x1111_1111, 0xbbbb_bbbb],
        _ => &[0x2222_2222, 0xaaaa_aaaa],
    };
    let record = block(e, 8, words);
    let implementation = object(e, 0x40, &[], &[record]);
    data_handle(e, implementation, 0)
}

#[test]
fn havok_object_equal() {
    Diff::new(entry!(
        0x00db_af50,
        hkdataobject_d::object_equal(Ptr, Ptr) -> bool
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        world(e);
        vec![
            data_equal_operand(e, c.word(0)),
            data_equal_operand(e, c.word(1)),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_object_not_equal() {
    Diff::new(entry!(
        0x00db_af90,
        hkdataobject_d::object_not_equal(Ptr, Ptr) -> bool
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        world(e);
        vec![
            data_equal_operand(e, c.word(0)),
            data_equal_operand(e, c.word(1)),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_object_value_as_array() {
    // The member; whether the slot's answer is an implementation to take a reference on.
    Diff::new(entry!(
        0x00db_afb0,
        hkdataobject_d::object_value_as_array(Ptr, Ptr) -> Ptr
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 0x77]), Input::Of(&[0, 1])])
    .setup(|e, c| {
        world(e);
        let target = object(e, 0x20, &[], &[0x4444_4444]);
        let answer = if c.word(1) == 1 { target } else { 0 };
        let this = data_handle_from(e, &[answer], c.word(0));
        let out = block(e, 8, &[0x7777_7777; 2]);
        vec![this, out]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_class_get_cinfo() {
    // The member count; the array's capacity; whether there is a parent; whether a member's
    // object is null. The class's implementation answers through its words: parent +0x20, count
    // +0x24, info table +0x40.
    Diff::new(entry!(
        0x00db_afe0,
        hkdataobject_d::class_get_cinfo(Ptr, Ptr)
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0, 1, 3]),
        Input::Of(&[0, 2, 5]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, c| {
        world(e);
        batch_world(e);
        e.register(0x00ec_44d0, words_slot);
        e.register(VT_FN + 0x10, data_parent_slot);
        e.register(VT_FN + 0x18, data_count_slot);
        e.register(VT_FN + 0x1c, data_info_slot);
        let count = c.word(0);
        let parent = if c.word(2) == 1 {
            object(e, 0x10, &[], &[0x2222_2222])
        } else {
            0
        };
        let member_object = object(e, 0x10, &[], &[0x3333_3333]);
        let implementation = object(e, 0x40 + 0x14 * count, &[], &[0x1111_1111]);
        let this = data_handle(e, implementation, 0);
        e.mem.set_u32(implementation + 0x20, parent);
        e.mem.set_u32(implementation + 0x24, count);
        for i in 0..count {
            let at = implementation + 0x40 + 0x14 * i;
            e.mem.set_u32(at, 0xa000 + i);
            e.mem.set_u32(at + 4, 0xb000 + i);
            e.mem.set_u32(at + 8, 0xc000 + i);
            e.mem.set_u32(
                at + 0xc,
                if c.word(3) == 1 && i % 2 == 0 {
                    0
                } else {
                    member_object
                },
            );
            e.mem.set_u32(at + 0x10, 0xd000 + i);
        }
        let out = block(e, 0x20, &[0x7777_7777; 8]);
        let records = block(e, 0x80, &[0x6666_6666; 0x20]);
        e.mem.set_u32(out + 0xc, records);
        e.mem.set_u32(out + 0x10, 0);
        e.mem.set_u32(out + 0x14, c.word(1));
        vec![this, out]
    })
    .run()
    .assert_same();
}

// ---- hkpWorld's accessors and no-ops (hkpworld_a) ----

/// An `hkpWorld` (0x350 bytes) with the words at `fields` (offset, value) set.
fn hkp_world(e: &mut Engine, fields: &[(u32, u32)]) -> u32 {
    let world = block(e, 0x350, &[0x5555_5555; 0xd4]);
    for (offset, value) in fields {
        e.mem.set_u32(world + offset, *value);
    }
    world
}

#[test]
fn havok_world_copy_gravity() {
    // The source's words; the world's gravity vector is overwritten with them.
    Diff::new(entry!(0x00c9_1000, hkpworld_a::copy_gravity(Ptr, Ptr)))
        .hk()
        .inputs(&[
            Input::Of(&[0, ONE, SIGN, 0x7f80_0001]),
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, c| {
            let world = hkp_world(
                e,
                &[
                    (0x10, 0x1111_1111),
                    (0x14, 0x2222_2222),
                    (0x18, 0x3333_3333),
                    (0x1c, 0x4444_4444),
                ],
            );
            // Include overlap in both directions. Each copy reads the whole vector first.
            let source = match c.word(1) {
                1 => world + 0x0c,
                2 => world + 0x14,
                _ => block(e, 0x10, &[c.word(0), 0x1234_5678, !c.word(0), 0x9abc_def0]),
            };
            vec![world, source]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_world_current_time() {
    // The simulation's float at +0x14, through the x87 (a signalling NaN is quieted).
    Diff::new(entry!(0x00c9_1020, hkpworld_a::current_time(Ptr) -> f32))
        .hk()
        .inputs(&[Input::F32])
        .setup(|e, c| {
            let simulation = block(e, 0x20, &[0x5555_5555; 8]);
            e.mem.set_u32(simulation + 0x14, bits(c, 0));
            e.mem.set_u32(simulation + 0x18, 0x4242_4242);
            vec![hkp_world(e, &[(0x08, simulation)])]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_world_current_psi_time() {
    // The simulation's float at +0x18, through the x87 (a signalling NaN is quieted).
    Diff::new(entry!(0x00c9_1030, hkpworld_a::current_psi_time(Ptr) -> f32))
        .hk()
        .inputs(&[Input::F32])
        .setup(|e, c| {
            let simulation = block(e, 0x20, &[0x5555_5555; 8]);
            e.mem.set_u32(simulation + 0x14, 0x4242_4242);
            e.mem.set_u32(simulation + 0x18, bits(c, 0));
            vec![hkp_world(e, &[(0x08, simulation)])]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_world_nothing_10a0() {
    // Does nothing, whatever the world and the stack word.
    Diff::new(entry!(0x00c9_10a0, hkpworld_a::nothing_10a0(Ptr, u32)))
        .hk()
        .inputs(&[Input::Word, Input::Of(&[0, 1, u32::MAX])])
        .setup(|_e, c| vec![c.word(0), c.word(1)])
        .run()
        .assert_same();
}

#[test]
fn havok_world_check_determinism() {
    // Does nothing, whatever the world.
    Diff::new(entry!(0x00c9_10b0, hkpworld_a::check_determinism(Ptr)))
        .hk()
        .inputs(&[Input::Word])
        .setup(|_e, c| vec![c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn havok_world_broad_phase_border() {
    // The border at +0x1bc: a word or none.
    Diff::new(entry!(0x00c9_1110, hkpworld_a::broad_phase_border(Ptr) -> Ptr))
        .hk()
        .inputs(&[Input::Of(&[0, 0x1000, 0xffff_ffff])])
        .setup(|e, c| vec![hkp_world(e, &[(0x1bc, c.word(0))])])
        .run()
        .assert_same();
}

#[test]
fn havok_world_nothing_11a0() {
    // Does nothing, whatever the world.
    Diff::new(entry!(0x00c9_11a0, hkpworld_a::nothing_11a0(Ptr)))
        .hk()
        .inputs(&[Input::Word])
        .setup(|_e, c| vec![c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn havok_world_lock_island_constraint_update() {
    // The critical section at +0xb8: there or none; the unused stack word covered too.
    Diff::new(entry!(
        0x00c9_11f0,
        hkpworld_a::lock_island_constraint_update(Ptr, u32)
    ))
    .hk()
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let section = if c.word(0) == 1 {
            block(e, 0x20, &[0; 8])
        } else {
            0
        };
        e.map(LOG, 0x4000);
        e.register(ENTER_CRITICAL_SECTION, words_slot);
        vec![hkp_world(e, &[(0xb8, section)]), 0x1234]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_world_unlock_island_constraint_update() {
    // The critical section at +0xb8: there or none; the unused stack word covered too.
    Diff::new(entry!(
        0x00c9_1230,
        hkpworld_a::unlock_island_constraint_update(Ptr, u32)
    ))
    .hk()
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let section = if c.word(0) == 1 {
            block(e, 0x20, &[0; 8])
        } else {
            0
        };
        e.map(LOG, 0x4000);
        e.register(LEAVE_CRITICAL_SECTION, words_slot);
        vec![hkp_world(e, &[(0xb8, section)]), 0x1234]
    })
    .run()
    .assert_same();
}

/// The listener removal's set-up for the array at `data_offset`: a match at the first, middle and
/// last entry, no match (the word before the array cleared), an empty array, and a duplicate
/// (the first one nulled).
fn listener_setup(data_offset: u32) -> impl Fn(&mut Engine, &Case) -> Vec<u32> + 'static {
    move |e, c| {
        let (entries, size, listener): (&[u32], u32, u32) = match c.word(0) {
            0 => (&[0x10, 0x20, 0x30], 3, 0x10),
            1 => (&[0x10, 0x20, 0x30], 3, 0x20),
            2 => (&[0x10, 0x20, 0x30], 3, 0x30),
            3 => (&[0x10, 0x20, 0x30], 3, 0x99),
            4 => (&[0x10, 0x20, 0x30], 0, 0x10),
            _ => (&[0x20, 0x20], 2, 0x20),
        };
        // One word of room before the data, where the no-match case writes.
        let data = block(e, 0x10, &[0xdead_beef, 0, 0, 0]) + 4;
        words(e, data, entries);
        let world = hkp_world(e, &[(data_offset, data), (data_offset + 4, size)]);
        vec![world, listener]
    }
}

/// The cases the listener removals take: one per branch of [`listener_setup`].
const LISTENER_CASES: &[u32] = &[0, 1, 2, 3, 4, 5];

#[test]
fn havok_world_null_action_listener() {
    Diff::new(entry!(
        0x00c9_1700,
        hkpworld_a::null_action_listener(Ptr, u32)
    ))
    .hk()
    .inputs(&[Input::Of(LISTENER_CASES)])
    .setup(listener_setup(0x11c))
    .run()
    .assert_same();
}

#[test]
fn havok_world_null_constraint_listener() {
    Diff::new(entry!(
        0x00c9_1750,
        hkpworld_a::null_constraint_listener(Ptr, u32)
    ))
    .hk()
    .inputs(&[Input::Of(LISTENER_CASES)])
    .setup(listener_setup(0x140))
    .run()
    .assert_same();
}

#[test]
fn havok_world_null_entity_listener() {
    Diff::new(entry!(
        0x00c9_17a0,
        hkpworld_a::null_entity_listener(Ptr, u32)
    ))
    .hk()
    .inputs(&[Input::Of(LISTENER_CASES)])
    .setup(listener_setup(0x128))
    .run()
    .assert_same();
}

#[test]
fn havok_world_null_phantom_listener() {
    Diff::new(entry!(
        0x00c9_17f0,
        hkpworld_a::null_phantom_listener(Ptr, u32)
    ))
    .hk()
    .inputs(&[Input::Of(LISTENER_CASES)])
    .setup(listener_setup(0x134))
    .run()
    .assert_same();
}

#[test]
fn havok_world_null_island_activation_listener() {
    Diff::new(entry!(
        0x00c9_1840,
        hkpworld_a::null_island_activation_listener(Ptr, u32)
    ))
    .hk()
    .inputs(&[Input::Of(LISTENER_CASES)])
    .setup(listener_setup(0x158))
    .run()
    .assert_same();
}

#[test]
fn havok_world_memory_watch_dog() {
    // The watch dog at +0x50: a word or none.
    Diff::new(entry!(0x00c9_3570, hkpworld_a::memory_watch_dog(Ptr) -> Ptr))
        .hk()
        .inputs(&[Input::Of(&[0, 0x6000, 0xffff_ffff])])
        .setup(|e, c| vec![hkp_world(e, &[(0x50, c.word(0))])])
        .run()
        .assert_same();
}

// ---- hkpWorld's listener arrays, lock and small accessors ----

/// A zeroed `hkpWorld` block (0x350 bytes) for the listener, lock and accessor functions.
fn hkpworld(e: &mut Engine) -> u32 {
    block(e, 0x350, &[0; 0xd4])
}

/// The `EnterCriticalSection` and `LeaveCriticalSection` import slots.
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

/// Nulls a listener in the array at `offset`: an empty array, a match at each index, no match, and
/// the array's word before its storage when nothing matches.
fn remove_listener_setup(offset: u32) -> impl Fn(&mut Engine, &Case) -> Vec<u32> {
    move |e, c| {
        let world = hkpworld(e);
        // The word before the array's storage (index -1 of the original) is a sentinel.
        let base = block(e, 0x40, &[0xaaaa_aaaa; 16]);
        let data = base + 4;
        for k in 0..3u32 {
            e.mem.set_u32(data + 4 * k, 0x101 + k);
        }
        e.mem.set_u32(world + offset, data);
        e.mem.set_u32(world + offset + 4, c.word(1));
        e.mem.set_u32(world + offset + 8, 3);
        vec![world, c.word(0)]
    }
}

/// Appends a listener to the array at `offset`: room to spare, a full array grown through the
/// allocator (owned and not), an empty one, and the value pushed.
fn push_listener_setup(offset: u32) -> impl Fn(&mut Engine, &Case) -> Vec<u32> {
    move |e, c| {
        batch_world(e);
        e.register(0x00ec_44d0, words_slot);
        let world = hkpworld(e);
        let data = block(e, 0x40, &[0x6666_6666; 16]);
        let flags = if c.word(3) == 1 {
            c.word(2)
        } else {
            c.word(2) | 0x8000_0000
        };
        e.mem.set_u32(world + offset, data);
        e.mem.set_u32(world + offset + 4, c.word(1));
        e.mem.set_u32(world + offset + 8, flags);
        vec![world, c.word(0)]
    }
}

/// Calls the import at `import_slot` on the critical section at +0xb8 when it is set, or does
/// nothing when it is not.
fn critical_section_setup(import_slot: u32) -> impl Fn(&mut Engine, &Case) -> Vec<u32> {
    move |e, c| {
        let world = hkpworld(e);
        let section = block(e, 4, &[0x1234_5678]);
        e.mem
            .set_u32(world + 0xb8, if c.word(0) == 1 { section } else { 0 });
        e.map(LOG, 0x4000);
        e.register(import_slot, words_slot);
        vec![world, 0]
    }
}

#[test]
fn havok_hkpworld_b_multithread_config_new() {
    Diff::new(entry!(
        0x00c9_0f30,
        hkpworld_b::multithread_config_new(Ptr) -> Ptr
    ))
    .hk()
    .inputs(&[])
    .setup(|e, _| {
        let this = hkpworld(e);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_hkpworld_b_lock_island_for_constraint_update() {
    Diff::new(entry!(
        0x00c9_11d0,
        hkpworld_b::lock_island_for_constraint_update(Ptr, u32)
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(critical_section_setup(ENTER_CRITICAL_SECTION))
    .run()
    .assert_same();
}

#[test]
fn havok_hkpworld_b_unlock_island_for_constraint_update() {
    Diff::new(entry!(
        0x00c9_1210,
        hkpworld_b::unlock_island_for_constraint_update(Ptr, u32)
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(critical_section_setup(LEAVE_CRITICAL_SECTION))
    .run()
    .assert_same();
}

#[test]
fn havok_hkpworld_b_remove_world_post_simulation_listener() {
    Diff::new(entry!(
        0x00c9_18e0,
        hkpworld_b::remove_world_post_simulation_listener(Ptr, u32)
    ))
    .hk()
    .inputs(&[Input::Of(&[0x102, 0x999, 0x101]), Input::Of(&[0, 1, 3])])
    .setup(remove_listener_setup(0x164))
    .run()
    .assert_same();
}

#[test]
fn havok_hkpworld_b_remove_contact_listener() {
    Diff::new(entry!(
        0x00c9_1a20,
        hkpworld_b::remove_contact_listener(Ptr, u32)
    ))
    .hk()
    .inputs(&[Input::Of(&[0x102, 0x999, 0x101]), Input::Of(&[0, 1, 3])])
    .setup(remove_listener_setup(0x1a0))
    .run()
    .assert_same();
}

#[test]
fn havok_hkpworld_b_remove_world_deletion_listener() {
    Diff::new(entry!(
        0x00c9_1a70,
        hkpworld_b::remove_world_deletion_listener(Ptr, u32)
    ))
    .hk()
    .inputs(&[Input::Of(&[0x102, 0x999, 0x101]), Input::Of(&[0, 1, 3])])
    .setup(remove_listener_setup(0x14c))
    .run()
    .assert_same();
}

#[test]
fn havok_hkpworld_b_push_action_listener() {
    Diff::new(entry!(
        0x00c9_37a0,
        hkpworld_b::push_action_listener(Ptr, u32)
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0, 0x1234_5678, 0xffff_ffff]),
        Input::Of(&[0, 2, 3]),
        Input::Of(&[0, 3, 4]),
        Input::Of(&[1, 0]),
    ])
    .setup(push_listener_setup(0x11c))
    .run()
    .assert_same();
}

#[test]
fn havok_hkpworld_b_push_constraint_listener() {
    Diff::new(entry!(
        0x00c9_37e0,
        hkpworld_b::push_constraint_listener(Ptr, u32)
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0, 0x1234_5678, 0xffff_ffff]),
        Input::Of(&[0, 2, 3]),
        Input::Of(&[0, 3, 4]),
        Input::Of(&[1, 0]),
    ])
    .setup(push_listener_setup(0x140))
    .run()
    .assert_same();
}

#[test]
fn havok_hkpworld_b_push_entity_listener() {
    Diff::new(entry!(
        0x00c9_3820,
        hkpworld_b::push_entity_listener(Ptr, u32)
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0, 0x1234_5678, 0xffff_ffff]),
        Input::Of(&[0, 2, 3]),
        Input::Of(&[0, 3, 4]),
        Input::Of(&[1, 0]),
    ])
    .setup(push_listener_setup(0x128))
    .run()
    .assert_same();
}

#[test]
fn havok_hkpworld_b_push_phantom_listener() {
    Diff::new(entry!(
        0x00c9_3860,
        hkpworld_b::push_phantom_listener(Ptr, u32)
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0, 0x1234_5678, 0xffff_ffff]),
        Input::Of(&[0, 2, 3]),
        Input::Of(&[0, 3, 4]),
        Input::Of(&[1, 0]),
    ])
    .setup(push_listener_setup(0x134))
    .run()
    .assert_same();
}

#[test]
fn havok_hkpworld_b_push_island_activation_listener() {
    Diff::new(entry!(
        0x00c9_38a0,
        hkpworld_b::push_island_activation_listener(Ptr, u32)
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0, 0x1234_5678, 0xffff_ffff]),
        Input::Of(&[0, 2, 3]),
        Input::Of(&[0, 3, 4]),
        Input::Of(&[1, 0]),
    ])
    .setup(push_listener_setup(0x158))
    .run()
    .assert_same();
}

#[test]
fn havok_hkpworld_b_add_world_post_simulation_listener() {
    Diff::new(entry!(
        0x00c9_3920,
        hkpworld_b::add_world_post_simulation_listener(Ptr, u32)
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0, 0x1234_5678, 0xffff_ffff]),
        Input::Of(&[0, 2, 3]),
        Input::Of(&[0, 3, 4]),
        Input::Of(&[1, 0]),
    ])
    .setup(push_listener_setup(0x164))
    .run()
    .assert_same();
}

#[test]
fn havok_hkpworld_b_push_collision_listener() {
    Diff::new(entry!(
        0x00c9_3a20,
        hkpworld_b::push_collision_listener(Ptr, u32)
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0, 0x1234_5678, 0xffff_ffff]),
        Input::Of(&[0, 2, 3]),
        Input::Of(&[0, 3, 4]),
        Input::Of(&[1, 0]),
    ])
    .setup(push_listener_setup(0x1a0))
    .run()
    .assert_same();
}

#[test]
fn havok_hkpworld_b_push_world_deletion_listener() {
    Diff::new(entry!(
        0x00c9_3a60,
        hkpworld_b::push_world_deletion_listener(Ptr, u32)
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0, 0x1234_5678, 0xffff_ffff]),
        Input::Of(&[0, 2, 3]),
        Input::Of(&[0, 3, 4]),
        Input::Of(&[1, 0]),
    ])
    .setup(push_listener_setup(0x14c))
    .run()
    .assert_same();
}

#[test]
fn havok_hkpworld_b_bool_out() {
    // The byte written at either word of the output block.
    Diff::new(entry!(
        0x00c9_82d0,
        hkpworld_b::bool_out(Ptr, u32, u32, u32) -> u32
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        let this = hkpworld(e);
        let out = block(e, 8, &[0xaaaa_aaaa, 0xbbbb_bbbb]);
        vec![this, out + 4 * c.word(0), 0x1111, 0x2222]
    })
    .run()
    .assert_same();
}

// ---- hkpWorld's bookkeeping (hkpworld_c) ----

/// A callee that does nothing and answers zero.
fn answer_zero(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

/// A callee that answers its first word.
fn answer_first(_: &mut Engine, a: &[u32]) -> Ret {
    ret(a.first().copied().unwrap_or(0))
}

/// The thread's memory router (a native family member): its TLS index and `TlsGetValue`,
/// which hands the router's block at `LOG + 0x3f00`; the allocator is the word at +0x10.
fn router_world(e: &mut Engine) {
    e.mem.set_u32(0x0126_8108, ROUTER_INDEX);
    e.register(TLS_GET_VALUE, tls_slot);
}

#[test]
fn hkpworld_c_set_simulation_time_diff() {
    Diff::new(entry!(
        0x00c9_1040,
        hkpworld_c::set_simulation_time(Ptr, f32)
    ))
    .hk()
    .inputs(&[Input::F32])
    .setup(|e, c| {
        world(e);
        e.register(0x00cf_86e0, answer_zero);
        let this = block(e, 0x350, &[0; 0xd4]);
        e.mem.set_u32(this + 8, 0x1234_5678);
        vec![this, bits(c, 0)]
    })
    .run()
    .assert_same();
}

#[test]
fn hkpworld_c_simulation_test_diff() {
    Diff::new(entry!(0x00c9_1060, hkpworld_c::simulation_test(Ptr) -> u32))
        .hk()
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            e.register(0x00cf_86f0, answer_first);
            let this = block(e, 0x350, &[0; 0xd4]);
            e.mem.set_u32(this + 8, c.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn hkpworld_c_flush_pending_operations_diff() {
    Diff::new(entry!(
        0x00c9_1120,
        hkpworld_c::flush_pending_operations(Ptr)
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 7, 0xffff_ffff])])
    .setup(|e, c| {
        world(e);
        e.register(0x00cf_7c10, answer_zero);
        let this = block(e, 0x350, &[0; 0xd4]);
        let queue = block(e, 0x10, &[0x1111_1111, 0x2222_2222, 0x3333_3333]);
        e.mem.set_u32(this + 0x88, queue);
        e.mem.set_i32(this + 0x8c, c.word(0) as i32);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn hkpworld_c_flush_body_operations_diff() {
    Diff::new(entry!(0x00c9_1140, hkpworld_c::flush_body_operations(Ptr)))
        .hk()
        .inputs(&[Input::Of(&[0, 7, 0xffff_ffff])])
        .setup(|e, c| {
            world(e);
            e.register(0x00cf_7ae0, answer_zero);
            let this = block(e, 0x350, &[0; 0xd4]);
            let queue = block(e, 0x10, &[0x1111_1111, 0x2222_2222, 0x3333_3333]);
            e.mem.set_u32(this + 0x88, queue);
            e.mem.set_i32(this + 0x90, c.word(0) as i32);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn hkpworld_c_enqueue_operation_diff() {
    Diff::new(entry!(0x00c9_1160, hkpworld_c::enqueue_operation(Ptr, Ptr)))
        .hk()
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            e.register(0x00cf_7690, answer_zero);
            let this = block(e, 0x350, &[0; 0xd4]);
            let queue = block(e, 0x10, &[0x1111_1111, 0x2222_2222]);
            e.mem.set_u32(this + 0x88, queue);
            let operation = block(e, 0x20, &[c.word(0), 0xaaaa_aaaa, 0xbbbb_bbbb]);
            vec![this, operation]
        })
        .run()
        .assert_same();
}

#[test]
fn hkpworld_c_lock_world_diff() {
    Diff::new(entry!(0x00c9_1180, hkpworld_c::lock_world(Ptr)))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 0x7fff_ffff, 0x8000_0000, 0xffff_ffff])])
        .setup(|e, c| {
            world(e);
            e.register(0x00c9_0490, answer_zero);
            let this = block(e, 0x350, &[0; 0xd4]);
            e.mem.set_i32(this + 0xbc, c.word(0) as i32);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn hkpworld_c_unlock_world_diff() {
    Diff::new(entry!(0x00c9_1190, hkpworld_c::unlock_world(Ptr)))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 0x7fff_ffff, 0x8000_0000, 0xffff_ffff])])
        .setup(|e, c| {
            world(e);
            e.register(0x00c9_04e0, answer_zero);
            let this = block(e, 0x350, &[0; 0xd4]);
            e.mem.set_i32(this + 0xbc, c.word(0) as i32);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn hkpworld_c_update_tree_diff() {
    Diff::new(entry!(0x00c9_1270, hkpworld_c::update_tree(Ptr, u32, u32)))
        .hk()
        .inputs(&[
            Input::Of(&[0, 1, 0xffff_ffff]),
            Input::Of(&[0, 2, 0x8000_0000]),
        ])
        .setup(|e, c| {
            world(e);
            let tree = object(e, 0x20, &[], &[0x1234_5678]);
            let this = block(e, 0x350, &[0; 0xd4]);
            e.mem.set_u32(this + 0x5c, tree);
            vec![this, c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn hkpworld_c_step_simulation_time_diff() {
    Diff::new(entry!(
        0x00c9_1b70,
        hkpworld_c::step_simulation_time(Ptr, f32) -> u32
    ))
    .hk()
    .inputs(&[Input::F32Swept(HALF), Input::Of(&[0, 1, 0xffff_ffff])])
    .setup(|e, c| {
        world(e);
        e.register(0x00c9_0490, answer_zero);
        e.register(0x00c9_04e0, answer_zero);
        let simulation = object(e, 0x20, &[], &[0x1234_5678]);
        let this = block(e, 0x350, &[0; 0xd4]);
        e.mem.set_u32(this + 8, simulation);
        e.mem.set_i32(this + 0xbc, c.word(1) as i32);
        vec![this, bits(c, 0)]
    })
    .run()
    .assert_same();
}

#[test]
fn hkpworld_c_remove_action_diff() {
    Diff::new(entry!(0x00c9_7f50, hkpworld_c::remove_action(Ptr, u32)))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            world(e);
            let this = block(e, 0x350, &[0; 0xd4]);
            if c.word(0) != 0 {
                let queue = block(e, 0x10, &[0x1111_1111, 0x2222_2222]);
                e.mem.set_u32(this + 0x88, queue);
                e.mem.set_i32(this + 0x94, 1);
                e.register(0x00cf_7690, answer_zero);
                vec![this, 0x1234]
            } else {
                e.register(0x00c9_0510, answer_zero);
                e.register(0x00d0_0460, answer_zero);
                e.register(0x00d0_7130, answer_zero);
                e.register(0x00c9_05b0, answer_zero);
                router_world(e);
                let island = block(e, 0x30, &[0; 0xc]);
                let action = object(e, 0x20, &[], &[0, 0, island]);
                vec![this, action]
            }
        })
        .run()
        .assert_same();
}

#[test]
fn hkpworld_c_null_contact_mgr_factory_deleting_destructor_diff() {
    Diff::new(entry!(
        0x00c9_8260,
        hkpworld_c::null_contact_mgr_factory_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 0xffff_ffff])])
    .setup(|e, c| {
        world(e);
        router_world(e);
        let allocator = object(e, 0x20, &[], &[0x9999_9999]);
        e.mem.set_u32(LOG + 0x3f10, allocator);
        let object = block(e, 0x20, &[0x5555_5555; 8]);
        e.mem.set_u16(object + 4, 0x24);
        vec![object, c.word(0)]
    })
    .run()
    .assert_same();
}

/// A ray caster object for the deleting-destructor thunks: a mapped block whose 16-bit size at
/// +4 is set, the base destructor doubled, and the router's allocator set up. Answers the
/// pointer the thunk's `this` should be (the block plus the thunk's offset).
fn ray_caster_this(e: &mut Engine, offset: u32) -> u32 {
    let base = block(e, 0x40, &[0x5555_5555; 16]);
    e.mem.set_u16(base + 4, 0x30);
    e.register(0x00cf_a860, words_slot);
    let allocator = object(e, 0x20, &[], &[]);
    e.mem.set_u32(0x0126_8108, ROUTER_INDEX);
    words(e, LOG + 0x3f00, &[0]);
    words(e, LOG + 0x3f10, &[allocator]);
    e.register(TLS_GET_VALUE, tls_slot);
    base + offset
}

#[test]
fn hkpworld_c_ray_caster_deleting_destructor_14_diff() {
    Diff::new(entry!(
        0x00c9_8310,
        hkpworld_c::ray_caster_deleting_destructor_14(Ptr, u32) -> u32
    ))
    .hk()
    .inputs(&[Input::Word])
    .max_cases(100)
    .setup(|e, c| {
        world(e);
        let this = ray_caster_this(e, 0x14);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn hkpworld_c_ray_caster_deleting_destructor_8_diff() {
    Diff::new(entry!(
        0x00c9_8320,
        hkpworld_c::ray_caster_deleting_destructor_8(Ptr, u32) -> u32
    ))
    .hk()
    .inputs(&[Input::Word])
    .max_cases(100)
    .setup(|e, c| {
        world(e);
        let this = ray_caster_this(e, 0x8);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn hkpworld_c_ray_caster_deleting_destructor_c_diff() {
    Diff::new(entry!(
        0x00c9_8330,
        hkpworld_c::ray_caster_deleting_destructor_c(Ptr, u32) -> u32
    ))
    .hk()
    .inputs(&[Input::Word])
    .max_cases(100)
    .setup(|e, c| {
        world(e);
        let this = ray_caster_this(e, 0xc);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn hkpworld_c_filter_deleting_destructor_diff() {
    Diff::new(entry!(
        0x00c9_8370,
        hkpworld_c::filter_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 0xffff_ffff])])
    .setup(|e, c| {
        world(e);
        router_world(e);
        let allocator = object(e, 0x20, &[], &[0x9999_9999]);
        e.mem.set_u32(LOG + 0x3f10, allocator);
        let object = block(e, 0x20, &[0x5555_5555; 8]);
        e.mem.set_u16(object + 4, 0x24);
        vec![object, c.word(0)]
    })
    .run()
    .assert_same();
}

// ---- hkpworld_d: more of the world, the islands, the queue and the ray casters' destructors ----

#[test]
fn havok_solver_info() {
    // The two floats; every pair of the value table.
    Diff::new(entry!(0x00c9_0e60, hkpworld_d::solver_info(Ptr, f32, f32)))
        .hk()
        .inputs(&[Input::F32, Input::F32])
        .max_cases(700)
        .setup(|e, c| {
            world(e);
            e.set_global(0x0101_1588, 0.5f64);
            vec![block(e, 0x60, &[0x5555_5555; 24]), bits(c, 0), bits(c, 1)]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_motion_filter_bits() {
    // The two arguments; c; the motion's byte at +9.
    Diff::new(entry!(
        0x00c9_0ed0,
        hkpworld_d::motion_filter_bits(Ptr, u32, u32, i32)
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0, 1, 0x8000_0000, 0xffff_ffff]),
        Input::Of(&[0, 2, 0x7fff_ffff, 0xffff_ffff]),
        Input::Of(&[0, 1, 2, 3, 0x7fff_ffff, 0x8000_0000, 0xffff_ffff]),
        Input::Of(&[0, 1, 2, 3, 0xff]),
    ])
    .max_cases(500)
    .setup(|e, c| {
        world(e);
        let this = block(e, 0x20, &[0x5555_5555; 8]);
        e.mem.set_u8(this + 9, c.word(3) as u8);
        e.mem.set_u16(this + 0xa, 0x1234);
        e.mem.set_u16(this + 0xc, 0xabcd);
        vec![this, c.word(0), c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_unlock_read_only() {
    Diff::new(entry!(0x00c9_11b0, hkpworld_d::unlock_read_only(Ptr)))
        .hk()
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            vec![block(e, 0x100, &[c.word(0); 64])]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_kd_tree_clear() {
    // The world has a kd-tree manager or not.
    Diff::new(entry!(0x00c9_1250, hkpworld_d::kd_tree_clear(Ptr)))
        .hk()
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            let tree = object(e, 0x20, &[], &[0x1234]);
            let w = block(e, 0x100, &[0x2222_2222; 64]);
            e.mem.set_u32(w + 0x5c, c.word(0) * tree);
            vec![w]
        })
        .run()
        .assert_same();
}

/// The world and a simulation for the two locked calls: the lock count from the case, the
/// simulation's answer at +4, the lock and unlock imports as stand-ins.
fn locked_world(e: &mut Engine, c: &Case) -> Vec<u32> {
    world(e);
    let simulation = object(e, 0x40, &[], &[c.word(1)]);
    let w = block(e, 0x100, &[0x2222_2222; 64]);
    e.mem.set_u32(w + 8, simulation);
    e.mem.set_u32(w + 0xbc, c.word(0));
    e.register(0x00c9_0490, words_slot);
    e.register(0x00c9_04e0, words_slot);
    vec![w]
}

#[test]
fn havok_simulation_slot_14() {
    // The lock count; the stand-in's answer.
    Diff::new(entry!(0x00c9_1ba0, hkpworld_d::simulation_slot_14(Ptr) -> u32))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 0xffff_ffff]), Input::Word])
        .setup(locked_world)
        .run()
        .assert_same();
}

#[test]
fn havok_simulation_slot_18() {
    Diff::new(entry!(0x00c9_1bd0, hkpworld_d::simulation_slot_18(Ptr) -> u32))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 0xffff_ffff]), Input::Word])
        .setup(locked_world)
        .run()
        .assert_same();
}

#[test]
fn havok_active_island_bodies() {
    // How many active islands; how many bodies each.
    Diff::new(entry!(
        0x00c9_2760,
        hkpworld_d::active_island_bodies(Ptr, Ptr, Ptr) -> Ptr
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[0, 1, 2])])
    .max_cases(20)
    .setup(|e, c| {
        world(e);
        e.register(0x00d0_64a0, words_slot);
        let out = block(e, 4, &[0x6666_6666]);
        let mut islands = Vec::new();
        for k in 0..c.word(0) {
            let entities: Vec<u32> = (0..c.word(1))
                .map(|j| block(e, 4, &[0x1000 + k * 0x10 + j]))
                .collect();
            let data = block(e, 4 * c.word(1).max(1), &entities);
            let island = block(e, 0x60, &[0x3333_3333; 24]);
            e.mem.set_u32(island + 0x48, data);
            e.mem.set_i32(island + 0x4c, c.word(1) as i32);
            islands.push(island);
        }
        let array = block(e, 4 * c.word(0).max(1), &islands);
        let w = block(e, 0x100, &[0x2222_2222; 64]);
        e.mem.set_u32(w + 0x28, array);
        e.mem.set_i32(w + 0x2c, c.word(0) as i32);
        vec![out, w, 0x5000]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_all_island_actions() {
    // How many active islands; how many actions each; how many inactive islands.
    Diff::new(entry!(
        0x00c9_28c0,
        hkpworld_d::all_island_actions(Ptr, Ptr)
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
    ])
    .max_cases(30)
    .setup(|e, c| {
        world(e);
        e.register(0x00d0_6590, words_slot);
        let w = block(e, 0x100, &[0x2222_2222; 64]);
        for (slot, count) in [(0x28, c.word(0)), (0x34, c.word(2))] {
            let mut islands = Vec::new();
            for k in 0..count {
                let items: Vec<u32> = (0..c.word(1))
                    .map(|j| block(e, 4, &[0x2000 + k * 0x10 + j]))
                    .collect();
                let data = block(e, 4 * c.word(1).max(1), &items);
                let island = block(e, 0x60, &[0x3333_3333; 24]);
                e.mem.set_u32(island + 0x38, data);
                e.mem.set_i32(island + 0x3c, c.word(1) as i32);
                islands.push(island);
            }
            let array = block(e, 4 * count.max(1), &islands);
            e.mem.set_u32(w + slot, array);
            e.mem.set_i32(w + slot + 4, count as i32);
        }
        vec![w, 0x5000]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_object_call_or_queue() {
    // Locked or not; the stand-in's answer; the argument.
    Diff::new(entry!(
        0x00c9_2a30,
        hkpworld_d::object_call_or_queue(Ptr, u32, u32) -> u32
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0x4444, 0x7777]),
        Input::Word,
    ])
    .max_cases(60)
    .local_at(0x00cf_7690, 1, 0x20)
    .setup(|e, c| {
        world(e);
        let w = block(e, 0x100, &[0x2222_2222; 64]);
        e.mem.set_u32(w + 0x94, c.word(0));
        let object = object(e, 0x20, &[], &[c.word(1)]);
        e.register(0x00cf_7690, words_slot);
        vec![w, object, c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_island_span_calls() {
    // How many active islands; how many inactive; the simulation's time float.
    Diff::new(entry!(0x00c9_2b00, hkpworld_d::island_span_calls(Ptr)))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2]), Input::F32])
        .max_cases(40)
        .local_at(0x00ff_201c, 3, 0x10)
        .setup(|e, c| {
            world(e);
            // The simulation's time-span slot: log its words and answer 0.
            e.register(0x00ff_201c, words_slot);
            let simulation = object(e, 0x40, &[], &[]);
            e.mem.set_u32(simulation + 0x18, bits(c, 2));
            let w = block(e, 0x100, &[0x2222_2222; 64]);
            e.mem.set_u32(w + 8, simulation);
            for (slot, count) in [(0x28, c.word(0)), (0x34, c.word(1))] {
                let mut islands = Vec::new();
                for k in 0..count {
                    let island = block(e, 0x60, &[0x3333_3333; 24]);
                    e.mem.set_u32(island + 0x48, 0x100 + k);
                    e.mem.set_u32(island + 0x4c, 0x200 + k);
                    islands.push(island);
                }
                let array = block(e, 4 * count.max(1), &islands);
                e.mem.set_u32(w + slot, array);
                e.mem.set_i32(w + slot + 4, count as i32);
            }
            vec![w]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_accepts_pair_18() {
    // The byte's old value; an unused word.
    Diff::new(entry!(
        0x00c9_82a0,
        hkpworld_d::accepts_pair_18(Ptr, u32, u32, u32, u32, u32, u32) -> u32
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 0xffff_ffff]), Input::Word])
    .setup(|e, c| {
        world(e);
        let out = block(e, 4, &[c.word(0)]);
        vec![0x1234, out, c.word(1), 2, 3, 4, 5]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_accepts_pair_20() {
    Diff::new(entry!(
        0x00c9_82b0,
        hkpworld_d::accepts_pair_20(Ptr, u32, u32, u32, u32, u32, u32, u32, u32) -> u32
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 0xffff_ffff]), Input::Word])
    .setup(|e, c| {
        world(e);
        let out = block(e, 4, &[c.word(0)]);
        vec![0x1234, out, c.word(1), 2, 3, 4, 5, 6, 7]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_accepts_pair_14() {
    Diff::new(entry!(
        0x00c9_82c0,
        hkpworld_d::accepts_pair_14(Ptr, u32, u32, u32, u32, u32) -> u32
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 0xffff_ffff]), Input::Word])
    .setup(|e, c| {
        world(e);
        let out = block(e, 4, &[c.word(0)]);
        vec![0x1234, out, c.word(1), 2, 3, 4]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_ray_caster_deleting_destructor() {
    // The flags; the object's size word.
    Diff::new(entry!(
        0x00c9_82e0,
        hkpworld_d::ray_caster_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 0xffff])])
    .setup(|e, c| {
        world(e);
        e.register(0x00cf_a860, words_slot);
        let allocator = object(e, 0x20, &[], &[]);
        e.mem.set_u32(0x0126_8108, ROUTER_INDEX);
        words(e, LOG + 0x3f00, &[0]);
        words(e, LOG + 0x3f10, &[allocator]);
        e.register(TLS_GET_VALUE, tls_slot);
        let object = block(e, 0x20, &[0x5555_5555; 8]);
        e.mem.set_u16(object + 4, c.word(1) as u16);
        vec![object, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_simple_world_ray_caster_deleting_destructor() {
    // The flags.
    Diff::new(entry!(
        0x00c9_8350,
        hkpworld_d::simple_world_ray_caster_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        world(e);
        e.register(0x0040_1030, words_slot);
        let this = block(e, 0x20, &[0x5555_5555; 8]);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

// ---- Batch 8: the physics world's own pieces (`hkpworld_e`) ----

/// `hkpWorld`'s fields the batch reads.
const W_SIMULATION: u32 = 8;
const W_FIXED_ISLAND: u32 = 0x20;
const W_ACTIVE_ISLANDS: u32 = 0x28;
const W_ACTIVE_SIZE: u32 = 0x2c;
const W_INACTIVE_ISLANDS: u32 = 0x34;
const W_INACTIVE_SIZE: u32 = 0x38;
const W_BROAD_PHASE: u32 = 0x58;
const W_KD_TREE: u32 = 0x5c;
const W_AUTO_UPDATE: u32 = 0x60;
const W_COLLISION_INPUT: u32 = 0x78;
const W_LOCK: u32 = 0x94;
const W_BORDER: u32 = 0x1bc;

/// A world block (0x360 bytes, every field a stand-in word a test overwrites).
fn hk_world(e: &mut Engine) -> u32 {
    block(e, 0x360, &[0x2222_2222; 0xd8])
}

/// An island (0x60 bytes) whose entity array holds `count` bodies.
fn hk_island(e: &mut Engine, count: u32) -> u32 {
    let island = block(e, 0x60, &[0x3333_3333; 24]);
    let data = e.mem.alloc(4 * count.max(1));
    for k in 0..count {
        let body = block(e, 0xb4, &[0x4444_4444; 0x2d]);
        e.mem.set_u32(body + 0xac, 0);
        e.mem.set_u16(body + 0xb0, 0);
        e.mem.set_u32(data + 4 * k, body);
    }
    e.mem.set_u32(island + 0x38, 0);
    e.mem.set_u32(island + 0x3c, 0);
    e.mem.set_u32(island + 0x48, data);
    e.mem.set_i32(island + 0x4c, count as i32);
    island
}

/// A callee that logs its words and answers the word at `KNOBS`.
fn knob_slot(e: &mut Engine, a: &[u32]) -> Ret {
    for w in a {
        log(e, 0xfff0, *w);
    }
    ret(e.mem.u32(KNOBS))
}

/// A callee that logs its words and answers the word at `KNOBS + 4`.
fn knob_slot_second(e: &mut Engine, a: &[u32]) -> Ret {
    for w in a {
        log(e, 0xfff1, *w);
    }
    ret(e.mem.u32(KNOBS + 4))
}

/// A broad phase's box query (slot 0x44, `(aabb, &found)`): fills `found` with the table at
/// `KNOBS + 0x100` and the count at `KNOBS`.
fn overlaps_slot(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x4444, a[1]);
    let found = a[2];
    let count = e.mem.u32(KNOBS);
    e.mem.set_u32(found, KNOBS + 0x100);
    e.mem.set_u32(found + 4, count);
    ret(0)
}

#[test]
fn havok_contact_mgr_stats() {
    // The unused second stack word.
    Diff::new(entry!(
        0x00c9_0e40,
        hkpworld_e::contact_mgr_factory_calc_content_statistics(Ptr, Ptr, u32)
    ))
    .hk()
    .inputs(&[Input::Word])
    .setup(|e, c| {
        batch_world(e);
        e.register(VT_FN + 0x1c, words_slot);
        let collector = object(e, 0x20, &[], &[0x1234]);
        vec![0, collector, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_set_broad_phase_border() {
    // A border before or none; a border after or none.
    Diff::new(entry!(
        0x00c9_10d0,
        hkpworld_e::set_broad_phase_border(Ptr, Ptr)
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .setup(|e, c| {
        batch_world(e);
        e.register(0x00c9_05b0, words_slot);
        e.register(0x00c9_0510, words_slot);
        let world = block(e, 0x1c0, &[0x2222_2222; 0x70]);
        let old = if c.word(0) == 1 {
            object(e, 0x20, &[], &[0x1111])
        } else {
            0
        };
        e.mem.set_u32(world + W_BORDER, old);
        let border = if c.word(1) == 1 {
            object(e, 0x20, &[], &[0x2222])
        } else {
            0
        };
        vec![world, border]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_queue_simulation_operation() {
    // The lock count; the first, second and third words.
    Diff::new(entry!(
        0x00c9_1470,
        hkpworld_e::queue_simulation_operation(Ptr, u32, u32, u32)
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0, 1, 0xffff_ffff]),
        Input::Of(&[0x1234_5678, 0xffff_abcd]),
        Input::Of(&[0x42, 0x1ff]),
        Input::Of(&[7, 0x8000_0001]),
    ])
    .max_cases(120)
    .setup(|e, c| {
        batch_world(e);
        e.register(0x00cf_7690, words_slot);
        let world = block(e, 0x100, &[0x2222_2222; 64]);
        e.mem.set_u32(world + W_LOCK, c.word(0));
        e.mem.set_u32(world + 0x88, 0x0bad_0001);
        let simulation = object(e, 0x40, &[], &[0x5a5a]);
        e.mem.set_u32(world + W_SIMULATION, simulation);
        vec![world, c.word(1), c.word(2), c.word(3)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_step_delta_time() {
    // The kd-tree manager (none, in use, not in use); the lock count before; the time.
    Diff::new(entry!(
        0x00c9_1b10,
        hkpworld_e::step_delta_time(Ptr, f32) -> u32
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 3]),
        Input::F32Swept(HALF),
    ])
    .max_cases(80)
    .setup(|e, c| {
        batch_world(e);
        e.register(0x00d0_1d20, words_slot);
        e.register(0x00c9_0490, words_slot);
        e.register(0x00c9_04e0, words_slot);
        let world = hk_world(e);
        e.mem.set_u32(world + W_LOCK, c.word(1));
        let tree = match c.word(0) {
            0 => 0,
            k => object(e, 0x40, &[], &[k - 1]),
        };
        e.mem.set_u32(world + W_KD_TREE, tree);
        e.mem
            .set_u8(world + W_AUTO_UPDATE, u8::from(c.word(0) == 1));
        let simulation = object(e, 0x40, &[], &[0x77]);
        e.mem.set_u32(world + W_SIMULATION, simulation);
        vec![world, eight(c, 2, 0)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_finish_mt_step() {
    // The simulation's result (none, some); the kd-tree manager (none, in use, not in use); the
    // two words.
    Diff::new(entry!(
        0x00c9_1c00,
        hkpworld_e::finish_mt_step(Ptr, u32, u32) -> u32
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0, 0x1234]),
        Input::Of(&[0, 1, 2]),
        Input::Word,
        Input::Word,
    ])
    .max_cases(80)
    .setup(|e, c| {
        batch_world(e);
        e.mem.set_u32(KNOBS, c.word(0));
        e.register(0x00d0_3290, knob_slot);
        let world = hk_world(e);
        let tree = match c.word(1) {
            0 => 0,
            k => object(e, 0x40, &[], &[k - 1]),
        };
        e.mem.set_u32(world + W_KD_TREE, tree);
        e.mem
            .set_u8(world + W_AUTO_UPDATE, u8::from(c.word(1) == 1));
        let simulation = object(e, 0x40, &[], &[0x66]);
        e.mem.set_u32(world + W_SIMULATION, simulation);
        vec![world, c.word(2), c.word(3)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_dispatch_batched_jobs() {
    // The element count; the batch size; the kd-tree manager (none, in use, not in use).
    Diff::new(entry!(
        0x00c9_2110,
        hkpworld_e::dispatch_batched_jobs(Ptr, u32, i32, u32, u32, u32, i32)
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0, 1, 5, 64, 65, 0xffff_ffff]),
        Input::Of(&[1, 5, 64]),
        Input::Of(&[0, 1, 2]),
    ])
    .max_cases(120)
    .setup(|e, c| {
        batch_world(e);
        e.register(JOB_QUEUE_ADD_JOB, job_add::<20>);
        e.register(0x00d0_4380, words_slot);
        let allocator = e.mem.u32(LOG + 0x3f10);
        e.mem.set_u32(allocator + 4, KNOBS + 0x200);
        let world = block(e, 0x100, &[0x2222_2222; 64]);
        let collision_input = block(e, 0x80, &[0x3333_3333; 32]);
        e.mem.set_u32(world + W_COLLISION_INPUT, collision_input);
        let broad_phase = block(e, 0x20, &[0x4444_4444; 8]);
        e.mem.set_u32(world + W_BROAD_PHASE, broad_phase);
        let tree = match c.word(2) {
            0 => 0,
            k => object(e, 0x40, &[], &[k - 1]),
        };
        e.mem.set_u32(world + W_KD_TREE, tree);
        let notifier = object(e, 0x40, &[], &[0x99]);
        let array = block(e, 0x100, &[0x5555_5555; 64]);
        vec![
            world,
            array,
            c.word(0),
            0x0bad_0002,
            notifier,
            0x0bad_0003,
            c.word(1),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_add_inactive_island_bodies() {
    // The fixed island (none, first body's +0x10 clear, set); its entity count; the inactive
    // islands' count.
    Diff::new(entry!(
        0x00c9_26a0,
        hkpworld_e::add_inactive_island_bodies(Ptr, Ptr, Ptr) -> Ptr
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
    ])
    .max_cases(80)
    .setup(|e, c| {
        batch_world(e);
        e.register(0x00d0_64a0, words_slot);
        let world = block(e, 0x60, &[0x2222_2222; 24]);
        let fixed = match c.word(0) {
            0 => 0,
            k => {
                let island = hk_island(e, c.word(1));
                if c.word(1) > 0 {
                    let first = e.mem.u32(e.mem.u32(island + 0x48));
                    e.mem.set_u32(first + 0x10, k - 1);
                }
                island
            }
        };
        e.mem.set_u32(world + W_FIXED_ISLAND, fixed);
        let inactive_count = c.word(2);
        let inactive = e.mem.alloc(4 * inactive_count.max(1));
        for k in 0..inactive_count {
            let island = hk_island(e, 1);
            e.mem.set_u32(inactive + 4 * k, island);
        }
        e.mem.set_u32(world + W_INACTIVE_ISLANDS, inactive);
        e.mem
            .set_i32(world + W_INACTIVE_SIZE, inactive_count as i32);
        let out = block(e, 4, &[0x7777_7777]);
        vec![out, world, 0x0bad_0004]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_add_island_constraints() {
    // The entity count; the constraint entries per entity; the chain's end (0x16, another word,
    // a 0x17 link then 0x16).
    Diff::new(entry!(
        0x00c9_27f0,
        hkpworld_e::add_island_constraints(Ptr, Ptr)
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 3]),
        Input::Of(&[0, 1, 2]),
    ])
    .max_cases(60)
    .setup(|e, c| {
        batch_world(e);
        e.register(0x00d0_6540, words_slot);
        let island = block(e, 0x60, &[0x3333_3333; 24]);
        let entity_count = c.word(0);
        let entities = e.mem.alloc(4 * entity_count.max(1));
        for k in 0..entity_count {
            let entity = block(e, 0x100, &[0x4444_4444; 64]);
            let constraint_count = c.word(1);
            let data = e.mem.alloc(0x30 * constraint_count.max(1));
            for j in 0..constraint_count {
                let entry = data + 0x30 * j;
                e.mem.set_u32(entry, 0x1000 + j);
                let chain = match c.word(2) {
                    0 => block(e, 8, &[0x16, 0]),
                    1 => block(e, 8, &[0x10, 0]),
                    _ => {
                        let last = block(e, 8, &[0x16, 0]);
                        block(e, 8, &[0x17, 0, 0, 0, 0, last])
                    }
                };
                e.mem.set_u32(entry + 0xc, chain);
            }
            e.mem.set_u32(entity + 0xac, data);
            e.mem.set_u16(entity + 0xb0, constraint_count as u16);
            e.mem.set_u32(entities + 4 * k, entity);
        }
        e.mem.set_u32(island + 0x48, entities);
        e.mem.set_i32(island + 0x4c, entity_count as i32);
        vec![island, 0x0bad_0005]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_simulation_time_record() {
    // The two words; the simulation's time float.
    Diff::new(entry!(
        0x00c9_2a80,
        hkpworld_e::simulation_time_record(Ptr, u32, u32)
    ))
    .hk()
    .inputs(&inputs(&[&[Input::Word, Input::Word], &SWEPT8]))
    .max_cases(60)
    .setup(|e, c| {
        batch_world(e);
        let world = block(e, 0x40, &[0x2222_2222; 16]);
        let simulation = object(e, 0x40, &[], &[0x1234]);
        e.mem.set_u32(simulation + 0x18, eight(c, 2, 0));
        e.mem.set_u32(world + W_SIMULATION, simulation);
        vec![world, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_mem_usage_for_integration() {
    // The island count; the size word; the entity word.
    Diff::new(entry!(
        0x00c9_2b50,
        hkpworld_e::mem_usage_for_integration(Ptr, u32)
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0, 1, 3]),
        Input::Of(&[0, 0x50, 0x100, 0xffff_ffff]),
        Input::Of(&[0, 0x10, 8]),
    ])
    .setup(|e, c| {
        batch_world(e);
        let count = c.word(0);
        let world = block(e, 0x40, &[0x2222_2222; 16]);
        let data = e.mem.alloc(4 * count.max(1));
        for k in 0..count {
            let island = block(e, 0x60, &[0x3333_3333; 24]);
            e.mem.set_u32(island + 0x1c, c.word(1));
            e.mem.set_u32(island + 0x14, c.word(2));
            e.mem.set_u32(island + 0x4c, c.word(1) >> 3);
            e.mem.set_u32(island + 0xc, c.word(2) << 2);
            e.mem.set_u32(data + 4 * k, island);
        }
        e.mem.set_u32(world + W_ACTIVE_ISLANDS, data);
        e.mem.set_i32(world + W_ACTIVE_SIZE, count as i32);
        let usage = block(e, 0x10, &[0x7777_7777; 4]);
        vec![world, usage]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_add_entity_action() {
    // The action list full or not; the action island's word; the entity's motion byte; the
    // entity's island the action's or another.
    Diff::new(entry!(
        0x00c9_2bd0,
        hkpworld_e::add_entity_action(Ptr, u32, u32)
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0xffff, 0x1234]),
        Input::Of(&[5, 4]),
        Input::Of(&[0, 1]),
    ])
    .max_cases(80)
    .setup(|e, c| {
        batch_world(e);
        e.register(0x00d0_6cb0, words_slot);
        e.register(0x00d0_7130, words_slot);
        e.register(0x00d0_7470, words_slot);
        e.register(0x00cb_5570, words_slot);
        let world = block(e, 0x40, &[0x2222_2222; 16]);
        let entity_island = block(e, 0x60, &[0x3333_3333; 24]);
        let action_island = block(e, 0x60, &[0x4444_4444; 24]);
        e.mem.set_u16(action_island + 0x20, c.word(1) as u16);
        let first_entity = block(e, 0x20, &[0x5555_5555; 8]);
        let first_entities = block(e, 4, &[first_entity]);
        e.mem.set_u32(action_island + 0x48, first_entities);
        let list_data = block(e, 0x40, &[0x6666_6666; 16]);
        let entity = block(e, 0x300, &[0x7777_7777; 0xc0]);
        e.mem.set_u32(entity + 0x208, list_data);
        e.mem.set_u16(entity + 0x20c, 3);
        e.mem
            .set_u16(entity + 0x20e, if c.word(0) == 1 { 3 } else { 8 });
        e.mem.set_u8(entity + 0xe8, c.word(2) as u8);
        e.mem.set_u32(
            entity + 0xcc,
            if c.word(3) == 1 {
                action_island
            } else {
                entity_island
            },
        );
        let action = block(e, 0x20, &[0x8888_8888; 8]);
        e.mem.set_u32(action + 0xc, action_island);
        vec![world, action, entity]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_step_multithreaded() {
    // The simulation's step begin result (none, some); the kd-tree manager (none, in use, not in
    // use); the finish result (none, some); the time.
    Diff::new(entry!(
        0x00c9_3ae0,
        hkpworld_e::step_multithreaded(Ptr, u32, u32, f32) -> u32
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0, 0x55]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 0x77]),
        Input::F32Swept(HALF),
    ])
    .max_cases(60)
    .setup(|e, c| {
        batch_world(e);
        e.mem.set_u32(KNOBS, c.word(0));
        e.mem.set_u32(KNOBS + 4, c.word(2));
        e.register(0x00d0_22b0, knob_slot);
        e.register(0x00d0_3290, knob_slot_second);
        e.register(0x00d0_51b0, words_slot);
        let world = hk_world(e);
        e.mem.set_u32(world + 0x50, 0);
        let tree = match c.word(1) {
            0 => 0,
            k => object(e, 0x40, &[], &[k - 1]),
        };
        e.mem.set_u32(world + W_KD_TREE, tree);
        e.mem
            .set_u8(world + W_AUTO_UPDATE, u8::from(c.word(1) == 1));
        let simulation = object(e, 0x40, &[], &[0x66]);
        e.mem.set_u32(world + W_SIMULATION, simulation);
        let listener = object(e, 0x40, &[], &[0x88]);
        vec![world, 0x0bad_0006, listener, eight(c, 3, 0)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_build_physics_systems() {
    // The constructed system (none, some); whether the fixed and inactive islands hold bodies.
    Diff::new(entry!(
        0x00c9_3b30,
        hkpworld_e::build_physics_systems(Ptr, u32)
    ))
    .hk()
    .translation_calls_plainly(&[0x00c9_2950, 0x00c9_2860])
    .inputs(&[Input::Of(&[0, 0x1234]), Input::Of(&[0, 1])])
    .max_cases(20)
    .setup(|e, c| {
        batch_world(e);
        e.map(0x1000, 0x1000);
        let allocator = e.mem.u32(LOG + 0x3f10);
        e.mem.set_u32(allocator + 4, KNOBS + 0x200);
        e.mem
            .set_u32(KNOBS, if c.word(1) == 0 { c.word(0) } else { 0x1234 });
        e.register(0x00d0_65e0, knob_slot);
        e.register(0x00d0_64a0, words_slot);
        e.register(0x00d0_6540, words_slot);
        e.register(0x00d0_64f0, words_slot);
        e.register(0x00d0_6590, words_slot);
        let world = hk_world(e);
        e.mem.set_u32(world + W_BORDER, 0);
        let fixed = if c.word(1) == 1 { hk_island(e, 1) } else { 0 };
        e.mem.set_u32(world + W_FIXED_ISLAND, fixed);
        let active_count = 1;
        let active = e.mem.alloc(4 * active_count);
        for k in 0..active_count {
            let island = hk_island(e, 1);
            e.mem.set_u32(active + 4 * k, island);
        }
        e.mem.set_u32(world + W_ACTIVE_ISLANDS, active);
        e.mem.set_i32(world + W_ACTIVE_SIZE, active_count as i32);
        let inactive_count = c.word(1);
        let inactive = e.mem.alloc(4 * inactive_count.max(1));
        for k in 0..inactive_count {
            let island = hk_island(e, 1);
            e.mem.set_u32(inactive + 4 * k, island);
        }
        e.mem.set_u32(world + W_INACTIVE_ISLANDS, inactive);
        e.mem
            .set_i32(world + W_INACTIVE_SIZE, inactive_count as i32);
        let phantoms = block(e, 4, &[0x0bad_0007]);
        e.mem.set_u32(world + 0x110, phantoms);
        e.mem.set_u32(world + 0x114, 1);
        let systems_data = block(e, 0x20, &[0x5555_5555; 8]);
        let systems = block(e, 0xc, &[systems_data, 0, 4]);
        vec![world, systems]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_activate_region() {
    // The lock count; the overlapping owner's kind; the overlap count; the owner's body offset
    // zero or not.
    Diff::new(entry!(0x00c9_3c30, hkpworld_e::activate_region(Ptr, u32)))
        .hk()
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[1, 2]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1]),
        ])
        .max_cases(100)
        .setup(|e, c| {
            batch_world(e);
            e.map(0, 0x1000);
            e.register(0x00cb_1260, words_slot);
            e.register(0x00cf_7690, words_slot);
            e.register(0x00cb_5500, words_slot);
            let allocator = e.mem.u32(LOG + 0x3f10);
            e.mem.set_u32(allocator + 4, KNOBS + 0x200);
            let world = block(e, 0x100, &[0x2222_2222; 64]);
            e.mem.set_u32(world + W_LOCK, c.word(0));
            e.mem.set_u32(KNOBS, c.word(2));
            let broad = object(e, 0x40, &[(0x44, 0x00ff_4000)], &[]);
            e.map(0x00ff_4000, 0x1000);
            e.register(0x00ff_4000, overlaps_slot);
            e.mem.set_u32(world + W_BROAD_PHASE, broad);
            for k in 0..c.word(2) {
                let entry = KNOBS + 0x100 + 8 * k;
                let collidable = if k == 0 && c.word(3) == 0 {
                    // The owner at 0x80, its body offset -128: the body is null.
                    e.mem.set_u8(0x90, 0x80);
                    e.mem.set_u8(0x105, 0x80);
                    e.mem.set_u8(0x98, 1);
                    0x100
                } else {
                    let owner = block(e, 0x120, &[0x3333_3333; 0x48]);
                    let collidable = owner + 0x40;
                    e.mem.set_u8(collidable + 5, 0xc0);
                    e.mem.set_u8(owner + 0x18, c.word(1) as u8);
                    e.mem.set_u8(owner + 0x10, if k == 0 { 0x20 } else { 0 });
                    // The body `activate` sees is fixed with no island, so it returns before
                    // reading a world: this test is the owner-kind test, not the body's.
                    for body in [owner, owner + 0x20] {
                        e.mem.set_u32(body + 0xcc, 0);
                        e.mem.set_u8(body + 0xe8, 5);
                    }
                    collidable
                };
                e.mem.set_u32(entry, 0);
                e.mem.set_u32(entry + 4, collidable);
            }
            let aabb = block(e, 0x20, &[0x4444_4444; 8]);
            vec![world, aabb]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_create_and_add_constraint_instance() {
    // The three words.
    Diff::new(entry!(
        0x00c9_7e30,
        hkpworld_e::create_and_add_constraint_instance(Ptr, u32, u32, u32) -> Ptr
    ))
    .hk()
    .inputs(&[Input::Word, Input::Word, Input::Word])
    .setup(|e, c| {
        batch_world(e);
        e.map(0x0bad_0000, 0x1000);
        let allocator = e.mem.u32(LOG + 0x3f10);
        e.mem.set_u32(allocator + 4, KNOBS + 0x200);
        e.mem.set_u32(KNOBS, KNOBS + 0x300);
        e.register(0x00cf_3ea0, knob_slot);
        e.register(0x00cf_3e60, words_slot);
        e.register(0x00cb_3ca0, words_slot);
        let data = block(e, 0x20, &[0x1111_1111, 0x2222_2222, c.word(2), 0x3333_3333]);
        let instance = KNOBS + 0x300;
        let constraint_data = block(e, 0x20, &[0; 8]);
        let data_vt = vtable(e, &[(0x20, VT_FN + 0x20)]);
        e.mem.set_u32(constraint_data, data_vt);
        let instance_vt = vtable(e, &[(0x18, VT_FN + 0x20)]);
        e.mem.set_u32(instance, instance_vt);
        e.mem.set_u32(instance + 0xc, constraint_data);
        vec![0x0bad_0008, c.word(0), c.word(1), data]
    })
    .run()
    .assert_same();
}

// ---- The hkpWorld construction and bookkeeping ----

/// What the address-called stubs answer and the scripts they read.
const HP_ANSWER: u32 = LOG + 0x3f80;
const HP_SCRIPT: u32 = LOG + 0x3e00;
const HP_OVERLAP_VALUE: u32 = LOG + 0x3e80;
const HP_FILTER_ANSWER: u32 = 0x00ff_4000;
const HP_OVERLAP: u32 = 0x00ff_4010;
const HP_ACTION_ENTITIES: u32 = 0x00ff_4020;
const HP_PHANTOM_OVERLAPS: u32 = 0x00ff_4030;
const HP_MADE: u32 = 0x00ff_4040;

/// A callee called by address: logs its words, answers the word at [`HP_ANSWER`].
fn hp_answer(e: &mut Engine, a: &[u32]) -> Ret {
    for w in a {
        log(e, 0xfffa, *w);
    }
    ret(e.mem.u32(HP_ANSWER))
}

/// The collision filter's pair test (slot 4 of the object at `filter + 8`): copies the byte at
/// `base + 0x10` to the result pointer the caller gave and answers it.
fn hp_filter_answer(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0xfa, a[0]);
    let answer = e.mem.u8(a[0] + 0x10);
    e.mem.set_u8(a[1], answer);
    ret(a[1])
}

/// An overlap callback `(out, other)`: writes the scripted byte to the out pointer.
fn hp_overlap(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x20, a[1]);
    let value = e.mem.u8(HP_OVERLAP_VALUE);
    e.mem.set_u8(a[1], value);
    ret(0)
}

/// A phantom's broad-phase overlap query (`(handle, found)`): fills `found` from the script at
/// [`HP_SCRIPT`] (a count, then `[junk, collidable]` pairs).
fn hp_phantom_overlaps(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x48, a[1]);
    let found = a[2];
    let count = e.mem.u32(HP_SCRIPT);
    e.mem.set_u32(found, HP_SCRIPT + 4);
    e.mem.set_u32(found + 4, count);
    ret(0)
}

/// The action's entity list (`hkArray` out): the count and entries kept at the action's +0x14
/// and +0x18.
fn hp_action_entities(e: &mut Engine, a: &[u32]) -> Ret {
    let this = a[0];
    let array = a[1];
    let count = e.mem.u32(this + 0x14);
    let data = array + 0xc;
    e.mem.set_u32(array, data);
    for k in 0..count {
        let entity = e.mem.u32(this + 0x18 + 4 * k);
        e.mem.set_u32(data + 4 * k, entity);
    }
    e.mem.set_u32(array + 4, count);
    ret(0)
}

#[test]
fn havok_finish_loading() {
    Diff::new(entry!(
        0x00c9_3d10,
        hkpworld_f::finish_loading(Ptr, u32) -> Ptr
    ))
    .hk()
    .setup(|e, _| {
        let world = block(e, 0x350, &[0x5555_5555; 0xd4]);
        vec![world, 0x1234]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_reenable_collision_between_entity_pair() {
    // Only the low byte of the broad-phase result is a boolean. Exercise both answers with
    // nonzero upper bits, along with lock, filter, existing-agent and null-filter cases.
    Diff::new(entry!(
        0x00c9_13b0,
        hkpworld_f::reenable_collision_between_entity_pair(Ptr, Ptr, Ptr)
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 0x100, 0x101]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
    ])
    .max_cases(64)
    .setup(|e, c| {
        world(e);
        e.register(HP_FILTER_ANSWER, hp_filter_answer);
        e.register(0x00cf_dd70, hp_answer);
        e.register(0x00cf_7080, words_slot);
        e.register(0x00cf_7690, words_slot);
        let world = block(e, 0x350, &[0x5555_5555; 0xd4]);
        e.mem
            .set_i32(world + 0x94, if c.word(0) == 1 { 1 } else { 0 });
        let broad = object(e, 0x10, &[], &[c.word(1)]);
        e.mem.set_u32(world + 0x58, broad);
        e.mem.set_u32(world + 0x64, 0x0bad_0064);
        let vt = vtable(e, &[(4, HP_FILTER_ANSWER)]);
        if c.word(4) == 1 {
            e.map(0, 0x1000);
            e.mem.set_u32(world + 0x7c, 0);
            e.mem.set_u32(8, vt);
            e.mem.set_u8(0x18, c.word(2) as u8);
        } else {
            let filter = block(e, 0x20, &[0x5555_5555; 8]);
            e.mem.set_u32(filter + 8, vt);
            e.mem.set_u8(filter + 0x18, c.word(2) as u8);
            e.mem.set_u32(world + 0x7c, filter);
        }
        e.mem.set_u32(HP_ANSWER, c.word(3));
        let a = block(e, 0x40, &[0x1111_1111; 0x10]);
        let b = block(e, 0x40, &[0x2222_2222; 0x10]);
        vec![world, a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_add_phantom() {
    // Locked by which count (none, critical, phantom); the phantom's object present or not; the
    // phantom array full or not (never full: the grow is another function's test); pending
    // operations to flush; blocked or not.
    Diff::new(entry!(0x00c9_36a0, hkpworld_f::add_phantom(Ptr, u32) -> u32))
        .hk()
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
        ])
        .max_cases(48)
        .setup(|e, c| {
            agent_world(e);
            e.register(HP_MADE, words_slot);
            e.register(0x00c9_0510, words_slot);
            e.register(0x00cb_5b10, words_slot);
            e.register(0x00d0_0780, words_slot);
            e.register(0x00d0_7b90, words_slot);
            e.register(0x00cf_7690, words_slot);
            e.register(0x00cf_7c10, words_slot);
            e.register(0x00cf_7ae0, words_slot);
            let world = block(e, 0x350, &[0x5555_5555; 0xd4]);
            e.mem.set_i32(world + 0x94, 0);
            e.mem.set_i32(world + 0x98, 0);
            match c.word(0) {
                1 => e.mem.set_i32(world + 0x94, 1),
                2 => e.mem.set_i32(world + 0x98, 1),
                _ => {}
            }
            let phantom = object(e, 0x40, &[(0x10, HP_MADE)], &[0x1234]);
            if c.word(1) == 1 {
                e.mem.set_u32(phantom + 0x18, 0x0bad_0018);
            }
            let data = block(e, 0x40, &[0x6666_6666; 16]);
            let capacity = 4u32;
            let size = if c.word(2) == 1 { capacity - 1 } else { 0 };
            e.mem.set_u32(world + 0x110, data);
            e.mem.set_u32(world + 0x114, size);
            e.mem.set_u32(world + 0x118, capacity | 0x8000_0000);
            let pending = if c.word(3) == 1 { 1 } else { 0 };
            e.mem.set_i32(world + 0x8c, pending);
            e.mem.set_i32(world + 0x90, pending);
            e.mem.set_i32(world + 0xa4, 1);
            e.mem.set_u8(world + 0x9c, c.word(4) as u8);
            vec![world, phantom]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_update_collision_filter_on_phantom() {
    // Locked or not; how many overlap entries (none, the phantom's own handle, others); the
    // filter's answer; the other owner's kind; the overlap answers; the flag; pending operations;
    // blocked or not.
    Diff::new(entry!(
        0x00c9_44a0,
        hkpworld_f::update_collision_filter_on_phantom(Ptr, u32, u32)
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
    ])
    .max_cases(160)
    .setup(|e, c| {
        agent_world(e);
        e.register(VT_FN + 0x1c, words_slot);
        e.register(VT_FN + 0x24, words_slot);
        e.register(HP_FILTER_ANSWER, hp_filter_answer);
        e.register(HP_OVERLAP, hp_overlap);
        e.register(HP_PHANTOM_OVERLAPS, hp_phantom_overlaps);
        e.register(0x00cf_7690, words_slot);
        e.register(0x00cf_7c10, words_slot);
        e.register(0x00cf_7ae0, words_slot);
        let world = block(e, 0x350, &[0x5555_5555; 0xd4]);
        e.mem.set_u32(world + 0x338, 2);
        e.mem
            .set_i32(world + 0x94, if c.word(0) == 1 { 1 } else { 0 });
        let phantom = object(e, 0x60, &[(0x20, HP_OVERLAP)], &[0x1234]);
        let broad = object(e, 0x10, &[(0x48, HP_PHANTOM_OVERLAPS)], &[]);
        e.mem.set_u32(world + 0x58, broad);
        let vt = vtable(e, &[(4, HP_FILTER_ANSWER)]);
        let filter = block(e, 0x20, &[0x5555_5555; 8]);
        e.mem.set_u32(filter + 8, vt);
        e.mem.set_u8(filter + 0x18, c.word(2) as u8);
        e.mem.set_u32(world + 0x7c, filter);
        let first = object(e, 0x40, &[(0x20, HP_OVERLAP)], &[0xaaaa]);
        let second = object(e, 0x40, &[(0x20, HP_OVERLAP)], &[0xbbbb]);
        for (o, kind) in [(first, c.word(3)), (second, 2)] {
            e.mem.set_u8(o + 5, 0);
            e.mem.set_u8(o + 0x10, 0);
            e.mem.set_u8(o + 0x18, kind as u8);
        }
        e.mem.set_u32(HP_SCRIPT, c.word(1));
        words(
            e,
            HP_SCRIPT + 4,
            &[0x1111, first, 0x2222, phantom + 0x24, 0x3333, second],
        );
        e.mem.set_u8(HP_OVERLAP_VALUE, c.word(4) as u8);
        let pending = if c.word(6) == 1 { 1 } else { 0 };
        e.mem.set_i32(world + 0x8c, pending);
        e.mem.set_i32(world + 0x90, pending);
        e.mem.set_i32(world + 0xa4, 1);
        e.mem.set_u8(world + 0x9c, c.word(7) as u8);
        vec![world, phantom, c.word(5)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_move_action_to_island() {
    // The action in the list or not; the entity itself in the action's list or not; how many other
    // entities; the first other's island word at +0x20 (0xFFFF or not); the picked island equal
    // to the action's or not; the action's island null or not.
    Diff::new(entry!(
        0x00c9_76a0,
        hkpworld_f::move_action_to_island(u32, u32)
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0xffff, 0]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
    ])
    .max_cases(96)
    .setup(|e, c| {
        agent_world(e);
        e.map(0, 0x1000);
        e.mem.set_u16(0x20, 0);
        e.register(HP_ACTION_ENTITIES, hp_action_entities);
        e.register(0x00d0_7130, words_slot);
        e.register(0x00d0_7470, words_slot);
        let main_island = block(e, 0x40, &[0x5555_5555; 16]);
        e.mem.set_u8(main_island + 0x25, 0x02);
        let action_island = if c.word(5) == 1 {
            0
        } else {
            block(e, 0x40, &[0x6666_6666; 16])
        };
        let first_island = block(e, 0x40, &[0x7777_7777; 16]);
        let second_island = block(e, 0x40, &[0x8888_8888; 16]);
        e.mem.set_u16(first_island + 0x20, c.word(3) as u16);
        e.mem.set_u16(second_island + 0x20, 0);
        let other0 = block(e, 0x100, &[0x9999_9999; 0x40]);
        let other1 = block(e, 0x100, &[0xaaaa_aaaa; 0x40]);
        // The island pointer is at +0xCC: use the island itself when the case wants equality.
        let island0 = if c.word(4) == 1 && action_island != 0 {
            action_island
        } else {
            first_island
        };
        let island1 = if c.word(4) == 1 && action_island != 0 {
            action_island
        } else {
            second_island
        };
        e.mem.set_u32(other0 + 0xcc, island0);
        e.mem.set_u32(other1 + 0xcc, island1);
        let entity = block(e, 0x220, &[0xbbbb_bbbb; 0x88]);
        e.mem.set_u32(entity + 0xcc, main_island);
        let base = block(e, 0x40, &[0xcccc_cccc; 16]);
        let data = base + 4;
        let action = object(e, 0x40, &[(0x10, HP_ACTION_ENTITIES)], &[0x1234]);
        e.mem.set_u32(action + 0xc, action_island);
        e.mem
            .set_u32(data, if c.word(0) == 1 { action } else { 0xdead });
        e.mem.set_u32(data + 4, 0xdead);
        e.mem.set_u32(data + 8, 0xbeef);
        e.mem.set_u32(entity + 0x208, data);
        e.mem.set_u16(entity + 0x20c, 3);
        let mut list = vec![];
        if c.word(1) == 1 {
            list.push(entity);
        }
        for other in [other0, other1].into_iter().take(c.word(2) as usize) {
            list.push(other);
        }
        e.mem.set_u32(action + 0x14, list.len() as u32);
        for (k, entry) in list.into_iter().enumerate() {
            e.mem.set_u32(action + 0x18 + 4 * k as u32, entry);
        }
        vec![action, entity]
    })
    .run()
    .assert_same();
}

// ---- The world's job dispatchers, casts and constraint removal ----

const JOB_QUEUE_ADD_JOB: u32 = 0x00d0_4b90;
const SEMAPHORE_ACQUIRE: u32 = 0x00d0_4380;
const LINEAR_CASTER_LINEAR_CAST: u32 = 0x00cf_aed0;
const QUEUE_ENQUEUE: u32 = 0x00cf_7690;
const FIRE_ACTION_REMOVED: u32 = 0x00d0_0460;
const ISLAND_REMOVE_ACTION: u32 = 0x00d0_7130;
const FLUSH_PENDING: u32 = 0x00cf_7c10;
const FLUSH_BODY_PENDING: u32 = 0x00cf_7ae0;
const REMOVE_CONSTRAINT_SI: u32 = 0x00cb_3dd0;
const CONSTRAINT_DETACH: u32 = 0x00cf_3040;

/// An `hkpWorld` (0x350 bytes) with these fields.
fn world_with_fields(e: &mut Engine, fields: &[(u32, u32)]) -> u32 {
    let w = e.mem.alloc(0x350);
    words(e, w, &[0; 0xd4]);
    for &(offset, value) in fields {
        e.mem.set_u32(w + offset, value);
    }
    w
}

/// The queue's add: logs the queue and the flag, and the copy's words (never its stack address).
fn job_add<const WORDS: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x4b90, a[0]);
    log(e, 0x4b92, a[2]);
    for k in 0..WORDS {
        log(e, 0x4b91, e.mem.u32(a[1].wrapping_add(4 * k)));
    }
    ret(0)
}

/// The dispatchers' world: the router's allocator and the profiling stream (no room), a collision
/// input and broad phase, and the kd-tree manager (none, not in use, in use).
fn job_world(e: &mut Engine, tree_mode: u32) -> u32 {
    world(e);
    agent_bits(e);
    e.register(JOB_QUEUE_ADD_JOB, job_add::<16>);
    e.register(SEMAPHORE_ACQUIRE, |e, a| {
        log(e, 0x4380, a[0]);
        ret(0)
    });
    let allocator = object(e, 0x20, &[], &[LOG + 0x3000]);
    e.mem.set_u32(LOG + 0x3f10, allocator);
    let collision_input = e.mem.alloc(0x80);
    e.mem.set_u32(collision_input + 8, 0x3f9d_70a4);
    let broad_phase = e.mem.alloc(0x10);
    let tree = match tree_mode {
        0 => 0,
        1 => object(e, 0x20, &[], &[0, 0, 0x1111_1111, 0x2222_2222]),
        _ => object(e, 0x20, &[], &[1, 0, 0x1111_1111, 0x2222_2222]),
    };
    world_with_fields(
        e,
        &[(0x58, broad_phase), (0x5c, tree), (0x78, collision_input)],
    )
}

#[test]
fn havok_hkp_world_dispatch_40() {
    // The element count (-1, 0, 1, 2, 6, 7); the batch (1, 2, 3, 0x40); the tree (none, idle, in use).
    Diff::new(entry!(
        0x00c9_2290,
        hkpworld_g::fn_00c92290(Ptr, u32, i32, u32, u32, u32, i32)
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0xffff_ffff, 0, 1, 2, 6, 7]),
        Input::Of(&[1, 2, 3, 0x40]),
        Input::Of(&[0, 1, 2]),
    ])
    .max_cases(400)
    .setup(|e, c| {
        let array = LOG + 0x1000;
        let world = job_world(e, c.word(2));
        let notifier = object(e, 0x20, &[], &[0x3333_3333]);
        vec![
            world,
            array,
            c.word(0),
            LOG + 0x2000,
            notifier,
            LOG + 0x2100,
            c.word(1),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_hkp_world_dispatch_linear_cast_jobs() {
    // The element count (-1, 0, 1, 2, 6, 7); the batch (1, 2, 3, 0x40); the tree (none, idle, in use).
    Diff::new(entry!(
        0x00c9_2540,
        hkpworld_g::fn_00c92540(Ptr, u32, i32, u32, u32, u32, i32)
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0xffff_ffff, 0, 1, 2, 6, 7]),
        Input::Of(&[1, 2, 3, 0x40]),
        Input::Of(&[0, 1, 2]),
    ])
    .max_cases(400)
    .setup(|e, c| {
        let array = LOG + 0x1000;
        let world = job_world(e, c.word(2));
        let notifier = object(e, 0x20, &[], &[0x3333_3333]);
        vec![
            world,
            array,
            c.word(0),
            LOG + 0x2000,
            notifier,
            LOG + 0x2100,
            c.word(1),
        ]
    })
    .run()
    .assert_same();
}

/// The linear caster's `linearCast`: logs the words after the caster and what the caster holds.
fn linear_caster(e: &mut Engine, a: &[u32]) -> Ret {
    for w in a.iter().skip(1) {
        log(e, 0xaed0, *w);
    }
    for offset in [0u32, 0x24, 0x80] {
        log(e, 0xaed1, e.mem.u32(a[0].wrapping_add(offset)));
    }
    ret(0)
}

#[test]
fn havok_hkp_world_linear_cast() {
    // The four words; the tree (none, idle, in use); the filter (none, present).
    Diff::new(entry!(
        0x00c9_2430,
        hkpworld_g::linear_cast(Ptr, u32, u32, u32, u32)
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0x1111_1111, 0x2222_2222]),
        Input::Of(&[0x3333_3333, 0x4444_4444]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1]),
    ])
    .max_cases(200)
    .setup(|e, c| {
        world(e);
        agent_bits(e);
        e.map(0x0104_d000, 0x1000);
        e.mem.set_u32(0x0104_da4c, 0x3f9d_70a4);
        e.register(LINEAR_CASTER_LINEAR_CAST, linear_caster);
        let collision_input = e.mem.alloc(0x80);
        e.mem.set_u32(collision_input + 0x70, 0x5555_5555);
        let broad_phase = e.mem.alloc(0x10);
        let filter = if c.word(3) == 0 {
            0
        } else {
            object(e, 0x30, &[], &[0x6666_6666])
        };
        let tree = match c.word(2) {
            0 => 0,
            1 => object(e, 0x20, &[], &[0, 0, 0x7777_7777, 0x8888_8888]),
            _ => object(e, 0x20, &[], &[1, 0, 0x7777_7777, 0x8888_8888]),
        };
        let world = world_with_fields(
            e,
            &[
                (0x58, broad_phase),
                (0x5c, tree),
                (0x78, collision_input),
                (0x7c, filter),
            ],
        );
        vec![world, c.word(0), c.word(0), c.word(1), c.word(1)]
    })
    .run()
    .assert_same();
}

/// A shape's bounding box slot: logs the transform and the tolerance bits, writes eight words.
fn penetration_shape(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x1c01, a[1]);
    log(e, 0x1c02, a[2]);
    for k in 0..8u32 {
        e.mem.set_u32(a[3].wrapping_add(4 * k), 0x0101_0000 + k);
    }
    ret(0)
}

/// The broad phase's pair query: writes the case's pair count and handles into the local array.
fn penetration_pairs(e: &mut Engine, a: &[u32]) -> Ret {
    let pairs = a[2];
    let data = e.mem.u32(pairs);
    let count = e.mem.u32(LOG + 0x2700) as i32;
    e.mem.set_i32(pairs.wrapping_add(4), count);
    for k in 0..count.max(0) as u32 {
        let handle = e.mem.u32(LOG + 0x2710 + 4 * k);
        e.mem.set_u32(data.wrapping_add(4 + 8 * k), handle);
    }
    ret(0)
}

/// The filter's pair test: logs the two collidables, answers the heap byte's address.
fn penetration_filter(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x0f01, a[2]);
    log(e, 0x0f02, a[3]);
    ret(LOG + 0x2600)
}

/// The dispatcher's chosen function: logs its four words.
fn penetration_dispatch(e: &mut Engine, a: &[u32]) -> Ret {
    for w in a {
        log(e, 0x9a4, *w);
    }
    ret(0)
}

#[test]
fn havok_hkp_world_get_penetrations() {
    // The query and collision-input floats; the pair count (0, 1, 2); what the first pair is
    // (itself, no shape, a candidate); the filter's answer; the collector's stop byte.
    Diff::new(entry!(
        0x00c9_6df0,
        hkpworld_g::get_penetrations(Ptr, u32, u32, u32)
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0x3f80_0000, 0xbf80_0000, 0]),
        Input::Of(&[0, 0x3f80_0000]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
    ])
    .max_cases(400)
    .setup(|e, c| {
        world(e);
        agent_bits(e);
        e.map(0x0101_2000, 0x1000);
        words(e, 0x0101_2060, &[0, 0]);
        let filter_vt = vtable(e, &[(4, 0x00ff_4100)]);
        e.register(0x00ff_4100, penetration_filter);
        let broad_vt = vtable(e, &[(0x44, 0x00ff_4120)]);
        e.register(0x00ff_4120, penetration_pairs);
        e.register(0x00ff_4110, penetration_shape);
        e.register(0x00ff_4130, penetration_dispatch);
        e.mem.set_u8(LOG + 0x2600, c.word(4) as u8);
        // The pairs: count, and each handle's collidable.
        e.mem.set_u32(LOG + 0x2700, c.word(2));
        let collidable = e.mem.alloc(0x20);
        let other = e.mem.alloc(0x20);
        let bare = e.mem.alloc(0x20);
        let shape = object(e, 0x20, &[(0x1c, 0x00ff_4110)], &[0x99, 0, 0]);
        e.mem.set_u32(shape + 0xc, 0);
        e.mem.set_u32(collidable, shape);
        let transform = e.mem.alloc(0x40);
        e.mem.set_u32(collidable + 8, transform);
        e.mem.set_u32(other, shape);
        let other_transform = e.mem.alloc(0x40);
        e.mem.set_u32(other + 8, other_transform);
        e.mem.set_u32(bare, 0);
        let second = match c.word(3) {
            0 => collidable,
            1 => bare,
            _ => other,
        };
        // The handle's collidable is the pair's second member.
        words(e, LOG + 0x2710, &[second, second]);
        let query = e.mem.alloc(0x10);
        let table = e.mem.alloc(0x2000);
        words(e, table, &[0; 0x800]);
        e.mem.set_u32(query, table);
        e.mem.set_u32(query + 8, c.word(0));
        e.mem.set_u32(table + 0x1a0, 1);
        e.mem.set_u32(table + 0x9b8, 0x00ff_4130);
        let filter = e.mem.alloc(0x20);
        e.mem.set_u32(filter + 8, filter_vt);
        let broad = e.mem.alloc(0x20);
        e.mem.set_u32(broad, broad_vt);
        let collector = e.mem.alloc(0x10);
        e.mem.set_u8(collector + 4, c.word(5) as u8);
        let collision_input = e.mem.alloc(0x80);
        e.mem.set_u32(collision_input + 8, c.word(1));
        let world = world_with_fields(e, &[(0x58, broad), (0x78, collision_input), (0x7c, filter)]);
        vec![world, collidable, query, collector]
    })
    .run()
    .assert_same();
}

/// The pending queue's enqueue: logs the queue and the operation's first words.
fn enqueue(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x7690, a[0]);
    log(e, 0x7691, e.mem.u8(a[1]) as u32);
    log(e, 0x7692, e.mem.u32(a[1].wrapping_add(4)));
    ret(0)
}

/// The constraint's kind slot: logs and answers the word at `LOG + 0x2a00`.
fn constraint_kind(e: &mut Engine, _a: &[u32]) -> Ret {
    let kind = e.mem.u32(LOG + 0x2a00);
    log(e, 0x4200, kind);
    ret(kind)
}

#[test]
fn havok_hkp_world_remove_constraint() {
    // The lock (free, held); the constraint's kind (1, other); the action's world (this, another);
    // the block flag; the pending operations and body operations counts; the queue count.
    Diff::new(entry!(
        0x00c9_7e80,
        hkpworld_g::remove_constraint(Ptr, Ptr, u32) -> Ptr
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
    ])
    .max_cases(200)
    .setup(|e, c| {
        world(e);
        agent_bits(e);
        e.register(QUEUE_ENQUEUE, enqueue);
        e.register(FIRE_ACTION_REMOVED, |_, _| ret(0));
        e.register(ISLAND_REMOVE_ACTION, |_, _| ret(0));
        e.register(REMOVE_CONSTRAINT_SI, |_, _| ret(0));
        e.register(CONSTRAINT_DETACH, |_, _| ret(0));
        e.register(FLUSH_PENDING, |_, _| ret(0));
        e.register(FLUSH_BODY_PENDING, |_, _| ret(0));
        let allocator = object(e, 0x20, &[], &[LOG + 0x3000]);
        e.mem.set_u32(LOG + 0x3f10, allocator);
        let world = world_with_fields(
            e,
            &[
                (0x88, LOG + 0x2800),
                (0x8c, c.word(4)),
                (0x90, c.word(5)),
                (0x94, c.word(0)),
                (0x9c, c.word(3)),
                (0xa4, c.word(6)),
            ],
        );
        let island = e.mem.alloc(0x60);
        words(e, island, &[0; 24]);
        e.mem.set_u16(island + 0x22, 0x1234);
        let action = object(e, 0x60, &[], &[0; 23]);
        e.mem.set_u32(
            action + 8,
            if c.word(2) == 0 { world } else { LOG + 0x2900 },
        );
        e.mem.set_u32(action + 0xc, island);
        let constraint = object(e, 0x60, &[(0x18, 0x00ff_4200)], &[0, 0, 0, 0]);
        e.register(0x00ff_4200, constraint_kind);
        e.mem.set_u32(LOG + 0x2a00, c.word(1));
        e.mem.set_u32(constraint + 0x44, action);
        let result = e.mem.alloc(0x10);
        vec![world, result, constraint]
    })
    .run()
    .assert_same();
}

// ---- hkpWorld's bookkeeping ----

/// A deterministic word pattern at `at`, `n` words.
fn pattern(e: &mut Engine, at: u32, n: u32, seed: u32) {
    let mut x = seed;
    for i in 0..n {
        x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        e.mem.set_u32(at.wrapping_add(4 * i), x);
    }
}

/// A stand-in object the vtable of [`world`] answers: its slot words are logged, and it answers
/// the word at +4.
fn tiny(e: &mut Engine) -> u32 {
    object(e, 0x10, &[], &[])
}

#[test]
fn havok_hkpworld_apply_cinfo() {
    // A border or none; a kd-tree manager or none; a callback util or none; an old reference in
    // the info or none; a new filter/convex/watchdog or none.
    Diff::new(entry!(0x00c9_1c50, hkpworld_h::apply_cinfo(Ptr, Ptr)))
        .hk()
        .goes_by_address(&[0x00ed_2808, 0x00ed_2795, 0x00ed_5ae4, 0x00ed_5abb])
        .inputs(&inputs(&[
            &[
                Input::Of(&[0, 1]),
                Input::Of(&[0, 1]),
                Input::Of(&[0, 1]),
                Input::Of(&[0, 1]),
                Input::Of(&[0, 1]),
            ],
            &SWEPT8,
        ]))
        .max_cases(120)
        .setup(|e, c| {
            world(e);
            // The C runtime's square-root body reads its tables in this page.
            e.map(0x011c_1000, 0x1000);
            e.mem.set_u64(0x011c_1d00, 0xc000_0000_0000_0000);
            e.mem.set_u16(0x011c_1d08, 0xffff);
            // `GetLastError`, which the C runtime's maths reaches on a NaN.
            e.register(0x00fd_f094, |_, _| ret(0));
            e.register(TLS_GET_VALUE, |_, _| ret(0));
            e.register(0x00fd_f04c, |_, _| ret(0));
            let world_block = e.mem.alloc(0x350);
            pattern(e, world_block, 0x350 / 4, 0x1234_5678);
            let info = e.mem.alloc(0x100);
            pattern(e, info, 0x100 / 4, 0x9abc_def0);

            let collision_input = e.mem.alloc(0x80);
            pattern(e, collision_input, 0x80 / 4, 0x0bad_1234);
            let extra = e.mem.alloc(8);
            pattern(e, extra, 2, 0x5555_aaaa);
            let dispatcher = e.mem.alloc(0x1e50);
            pattern(e, dispatcher, 0x1e50 / 4, 0x7777_1111);
            let simulation = e.mem.alloc(0x30);
            pattern(e, simulation, 0x30 / 4, 0x3333_2222);
            let border = e.mem.alloc(0x40);
            pattern(e, border, 0x40 / 4, 0x4444_3333);

            let filter = tiny(e);
            let convex = tiny(e);
            let watchdog = tiny(e);
            let old = tiny(e);

            e.mem.set_u32(
                world_block + 0x50,
                if c.word(4) == 1 { watchdog } else { 0 },
            );
            e.mem
                .set_u32(world_block + 0x5c, if c.word(1) == 1 { 0x1111 } else { 0 });
            e.mem.set_u32(world_block + 0x78, collision_input);
            e.mem
                .set_u32(world_block + 0x7c, if c.word(4) == 1 { filter } else { 0 });
            e.mem.set_u32(world_block + 0x80, dispatcher);
            e.mem
                .set_u32(world_block + 0x84, if c.word(4) == 1 { convex } else { 0 });
            e.mem
                .set_u32(world_block + 0x1bc, if c.word(0) == 1 { border } else { 0 });
            e.mem
                .set_u32(world_block + 0x1c0, if c.word(2) == 1 { 0x2222 } else { 0 });
            e.mem.set_u32(world_block + 8, simulation);
            e.mem.set_u32(collision_input + 0x70, extra);
            e.mem.set_f32(world_block + 0x308, 4.0);
            e.mem.set_f32(world_block + 0xcc, c.f32(6));
            e.mem.set_f32(world_block + 0xd0, c.f32(7));
            e.mem.set_f32(world_block + 0xd8, c.f32(8));
            e.mem.set_f32(world_block + 0xdc, c.f32(9));
            e.mem.set_f32(world_block + 0xf4, c.f32(10));
            e.mem.set_f32(world_block + 0xf8, c.f32(11));
            e.mem.set_f32(world_block + 0xfc, c.f32(12));
            e.mem.set_f32(dispatcher + 0x1e40, c.f32(5));
            e.mem.set_f32(dispatcher + 0x1e44, c.f32(6));
            e.mem.set_f32(collision_input + 8, c.f32(7));
            e.mem.set_f32(extra, c.f32(8));
            e.mem.set_f32(simulation + 0x24, c.f32(9));
            if c.word(3) == 1 {
                e.mem.set_u32(info + 0x58, old);
                e.mem.set_u32(info + 0x5c, old);
                e.mem.set_u32(info + 0x6c, old);
            } else {
                e.mem.set_u32(info + 0x58, 0);
                e.mem.set_u32(info + 0x5c, 0);
                e.mem.set_u32(info + 0x6c, 0);
            }
            vec![world_block, info]
        })
        .run()
        .assert_same();
}

/// The memory router and the profiling stream (without room) of a Havok test: `TlsGetValue`
/// answers the router for its index and the stream for the profile index.
fn hk_router(e: &mut Engine) -> u32 {
    e.mem.set_u32(0x0126_8108, ROUTER_INDEX);
    e.mem.set_u32(0x0126_835c, PROFILE_INDEX);
    words(e, LOG + 0x3f40, &[0, 0x0300_3f80, 0, 0x0300_3f80]);
    e.register(TLS_GET_VALUE, tls_slot);
    // The router object is the block `TlsGetValue` answers for its index.
    let router = LOG + 0x3f00;
    e.mem.set_u32(router, 0);
    e.mem.set_u32(router + 0x10, 0);
    e.mem.set_u32(router + 0x18, 0);
    router
}

#[test]
fn havok_hkpworld_set_collision_filter() {
    // A filter given or made; the update asked or not; an old filter or none; the two words.
    Diff::new(entry!(
        0x00c9_77c0,
        hkpworld_h::set_collision_filter(Ptr, u32, u8, u32, u32)
    ))
    .hk()
    .expect_stops(|c| c.word(2) == 0)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0x11, 0x22]),
        Input::Of(&[0x33, 0x44]),
    ])
    .max_cases(40)
    .setup(|e, c| {
        world(e);
        let router = hk_router(e);
        let block = e.mem.alloc(0x40);
        let allocator = object(e, 0x20, &[], &[block]);
        e.mem.set_u32(router + 0x10, allocator);
        let world_block = e.mem.alloc(0x350);
        let input = e.mem.alloc(0x40);
        e.mem.set_u32(input + 0xc, 0xdead_beef);
        e.mem.set_u32(world_block + 0x78, input);
        let old = if c.word(2) == 1 { tiny(e) } else { 0 };
        e.mem.set_u32(world_block + 0x7c, old);
        e.mem.set_u32(world_block + 0x94, 0);
        e.mem.set_u32(world_block + 0x8c, 0);
        e.mem.set_u32(world_block + 0x90, 0);
        e.mem.set_u32(world_block + 0xa4, 0);
        e.mem.set_u32(world_block + 0x110, 0);
        e.mem.set_u32(world_block + 0x114, 0);
        let filter = if c.word(0) == 1 { tiny(e) } else { 0 };
        vec![world_block, filter, c.word(1), c.word(3), c.word(4)]
    })
    .run()
    .assert_same();
}

/// A vtable slot that only logs and answers zero (the phantom's deleting destructor).
fn delete_slot(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x34, a.first().copied().unwrap_or(0));
    ret(0)
}

#[test]
fn havok_hkpworld_remove_phantom() {
    // Queued or not; which phantom (the third is not in the list); its size-and-flags word (0
    // deletes it); the list's size (0 when it is not there).
    Diff::new(entry!(0x00c9_2c70, hkpworld_h::remove_phantom(Ptr, u32)))
        .hk()
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 2]),
            Input::Of(&[0, 3]),
        ])
        .max_cases(80)
        .setup(|e, c| {
            world(e);
            let router = hk_router(e);
            let cursor = e.mem.alloc(0x100);
            words(e, router, &[cursor]);
            let alloc_block = e.mem.alloc(0x40);
            let allocator = object(e, 0x20, &[], &[alloc_block]);
            e.mem.set_u32(router + 0x10, allocator);
            let lock = e.mem.alloc(0x40);
            e.mem.set_u32(0x0126_81d4, lock);
            e.mem.set_u32(0x0126_81d8, 0);
            e.register(0x00fd_f05c, |_, _| ret(0));
            e.register(0x00fd_f100, |_, _| ret(0));
            e.register(0x00fd_f04c, |_, _| ret(0));

            e.register(0x00ff_2100, delete_slot);
            let world_block = e.mem.alloc(0x350);
            let broad_phase = object(e, 0x20, &[(0x1c, VT_FN + 0x20)], &[]);
            e.mem.set_u32(world_block + 0x58, broad_phase);
            e.mem.set_u32(world_block + 0x338, 4);
            e.mem.set_u32(world_block + 0x134, 0);
            e.mem.set_u32(world_block + 0x138, 0);
            e.mem.set_u32(world_block + 0x94, c.word(0));
            e.mem.set_u32(world_block + 0x98, 0);
            e.mem.set_u32(world_block + 0x9c, 0);
            e.mem.set_u32(world_block + 0x8c, 0);
            e.mem.set_u32(world_block + 0x90, 0);
            e.mem.set_u32(world_block + 0xa4, 0);

            let records = e.mem.alloc(8 * 0x14);
            let queue = e.mem.alloc(0x40);
            words(e, queue, &[records, 0, 0x8000_0008, world_block]);
            e.mem.set_u32(world_block + 0x88, queue);

            let data_block = e.mem.alloc(0x20);
            let data = data_block + 4;
            let mut phantom = [0u32; 3];
            for (i, p) in phantom.iter_mut().enumerate() {
                let block = e.mem.alloc(0x120);
                let vt = if c.word(2) == 0 {
                    vtable(e, &[(0x34, 0x00ff_2100)])
                } else {
                    vtable(e, &[])
                };
                e.mem.set_u32(block, vt);
                e.mem.set_u16(block + 4, c.word(2) as u16);
                e.mem.set_u16(block + 6, 2);
                e.mem.set_u32(block + 8, 0x1234_5678);
                e.mem.set_u32(block + 0x98, 0);
                e.mem.set_u32(block + 0x9c, 0);
                e.mem.set_u32(data + 4 * i as u32, block);
                *p = block;
            }
            let absent = e.mem.alloc(0x120);
            let absent_vt = vtable(e, &[]);
            e.mem.set_u32(absent, absent_vt);
            e.mem.set_u16(absent + 4, 2);
            e.mem.set_u16(absent + 6, 2);
            e.mem.set_u32(absent + 0x98, 0);
            e.mem.set_u32(absent + 0x9c, 0);
            e.mem.set_u32(world_block + 0x110, data);
            e.mem.set_u32(world_block + 0x114, c.word(3));
            let which = c.word(1) as usize;
            let removed = if which < 3 { phantom[which] } else { absent };
            vec![world_block, removed]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_hkpworld_init_mt_step() {
    // A memory watch dog or none; the queue; the step's time.
    Diff::new(entry!(0x00c9_2d70, hkpworld_h::init_mt_step(Ptr, u32, f32) -> u32))
        .hk()
        .inputs(&inputs(&[
            &[Input::Of(&[0, 1]), Input::Of(&[0x1234])],
            &SWEPT8,
        ]))
        .max_cases(40)
        .setup(|e, c| {
            world(e);
            e.map(0x0126_9000, 0x1000);
            e.mem.set_u32(0x0126_9200, 0);
            let router = hk_router(e);
            let allocator = object(e, 0x20, &[], &[1]);
            e.mem.set_u32(router + 0x10, allocator);
            let lock = e.mem.alloc(0x40);
            e.mem.set_u32(0x0126_81d4, lock);
            e.mem.set_u32(0x0126_81d8, 0);
            e.register(0x00fd_f05c, |_, _| ret(0));
            e.register(0x00fd_f100, |_, _| ret(0));
            e.register(0x00fd_f04c, |_, _| ret(0));
            e.register(0x00d0_1d20, words_slot);
            // The step's beginning answers a word of its own, which `initMtStep` returns.
            e.register(0x00d0_22b0, |e, a| {
                let _ = words_slot(e, a);
                ret(0x22b0_0001)
            });
            let world_block = e.mem.alloc(0x350);
            let simulation = e.mem.alloc(0x100);
            e.mem.set_u32(simulation + 0xc, world_block);
            let watchdog = object(e, 0x20, &[], &[0]);
            e.mem.set_u32(
                world_block + 0x50,
                if c.word(0) == 1 { watchdog } else { 0 },
            );
            e.mem.set_u32(world_block + 8, simulation);
            vec![world_block, c.word(1), c.f32(2).to_bits()]
        })
        .run()
        .assert_same();
}

/// The owner's slot 0x24: writes two halfwords into the local it is given.
fn owner_slot(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.set_u16(a[1], 0x1111);
    e.mem.set_u16(a[1] + 4, 0x2222);
    ret(0)
}

#[test]
fn havok_hkpworld_add_constraint() {
    // Locked (queued) or not; the data's type (0xC or another); its +0x1C word set or not; the
    // constraint's kind; its action already in the world or not (then `addAction` runs, with one
    // entity in a real island).
    Diff::new(entry!(0x00c9_7d30, hkpworld_h::add_constraint(Ptr, u32) -> u32))
        .hk()
        .local_at(HW_ENTITIES_SLOT, 1, 0x20)
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0xc, 0xd]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[1, 0]),
        ])
        .max_cases(40)
        .setup(|e, c| {
            world(e);
            let router = hk_router(e);
            let cursor = e.mem.alloc(0x100);
            words(e, router, &[cursor]);
            let alloc_block = e.mem.alloc(0x40);
            let allocator = object(e, 0x20, &[], &[alloc_block]);
            e.mem.set_u32(router + 0x10, allocator);
            let lock = e.mem.alloc(0x40);
            e.mem.set_u32(0x0126_81d4, lock);
            e.mem.set_u32(0x0126_81d8, 0);
            e.register(0x00fd_f05c, |_, _| ret(0));
            e.register(0x00fd_f100, |_, _| ret(0));
            e.register(0x00fd_f04c, |_, _| ret(0));
            e.register(0x00ff_2108, owner_slot);
            e.register(0x00cf_3e60, words_slot);
            // Adding to the islands answers a word of its own, which `addConstraint` returns.
            e.register(0x00cb_3ca0, |e, a| {
                let _ = words_slot(e, a);
                ret(0x3ca0_0001)
            });
            e.map(HW_ENTITIES, 0x1000);
            e.register(HW_ENTITIES_SLOT, hw_entities_slot);
            let island = hw_island(e, true, 0);
            let entity = hw_entity(e, island, &[0x1111_1111], 1, 4);
            e.mem.set_u32(HW_ENTITIES, entity);
            e.mem.set_i32(HW_ENTITY_COUNT, 1);
            for addr in [
                0x00c9_0510,
                0x00d0_6cb0,
                0x00d0_7470,
                0x00cb_5570,
                0x00d0_03c0,
            ] {
                e.register(addr, hw_slot);
            }

            let world_block = e.mem.alloc(0x350);
            e.mem.set_u32(world_block + 0x94, c.word(0));
            let records = e.mem.alloc(8 * 0x14);
            let queue = e.mem.alloc(0x40);
            words(e, queue, &[records, 0, 0x8000_0008, world_block]);
            e.mem.set_u32(world_block + 0x88, queue);

            let data = e.mem.alloc(0x60);
            let data_vt = vtable(e, &[(0x20, VT_FN + 0x20), (0x40, VT_FN + 0x20)]);
            e.mem.set_u32(data, data_vt);
            e.mem.set_u32(data + 4, c.word(1));
            e.mem.set_u16(data + 0x1c, c.word(2) as u16);
            let owner = e.mem.alloc(0x20);
            let owner_vt = vtable(e, &[(0x24, 0x00ff_2108)]);
            e.mem.set_u32(owner, owner_vt);
            e.mem.set_u32(data + 0x18, owner);

            let constraint = e.mem.alloc(0x60);
            let constraint_vt = vtable(e, &[(0x18, VT_FN + 0x20)]);
            e.mem.set_u32(constraint, constraint_vt);
            e.mem
                .set_u32(constraint + 4, if c.word(0) == 1 { 0 } else { c.word(3) });
            e.mem.set_u32(constraint + 0xc, data);
            let atoms = e.mem.alloc(0x20);
            e.mem.set_u32(constraint + 0x10, atoms);
            let action = object(e, 0x20, &[(0x10, HW_ENTITIES_SLOT)], &[]);
            if c.word(4) == 1 {
                e.mem.set_u32(action + 8, world_block);
            }
            e.mem.set_u32(constraint + 0x44, action);
            vec![world_block, constraint]
        })
        .run()
        .assert_same();
}

// ---- The `hkpWorld` bookkeeping (batch 6) ----

/// A callee these tests double: logs its words, answers 0.
fn hw_slot(e: &mut Engine, a: &[u32]) -> Ret {
    for w in a {
        log(e, 0x9d00, *w);
    }
    ret(0)
}

/// Where an action's entity list is kept for [`hw_entities_slot`]: the pointers and their count,
/// on their own page so the call log can't reach them.
const HW_ENTITIES: u32 = 0x0320_0000;
const HW_ENTITY_COUNT: u32 = 0x0320_0800;
/// The stand-in for an action's `getEntities` slot (+0x10).
const HW_ENTITIES_SLOT: u32 = 0x00ff_4000;
/// The stand-in for a kd-tree manager's cast slot (+0x1c), which the shared world otherwise
/// fills with the height field's box slot.
const HW_TREE_SLOT: u32 = 0x00ff_4010;

/// An action's `getEntities` slot (+0x10): copies the entities at [`HW_ENTITIES`] into the frame
/// it is handed (data at +0x10), with their count at +4.
fn hw_entities_slot(e: &mut Engine, a: &[u32]) -> Ret {
    let frame = a[1];
    let count = e.mem.i32(HW_ENTITY_COUNT);
    e.mem.set_i32(frame.wrapping_add(4), count);
    for index in 0..count {
        let entity = e.mem.u32(HW_ENTITIES.wrapping_add((index as u32) * 4));
        e.mem.set_u32(
            frame.wrapping_add(0x10).wrapping_add((index as u32) * 4),
            entity,
        );
    }
    ret(0)
}

/// A `hkpWorld` block (0x350 bytes) with its pending queue pointer set.
fn hw_world(e: &mut Engine) -> u32 {
    let world = block(e, 0x350, &[0; 0xd4]);
    let queue = block(e, 0x10, &[0; 4]);
    e.mem.set_u32(world.wrapping_add(0x88), queue);
    world
}

/// The data pointer of an `hkArray` list with `entries`, kept four bytes into its block so the
/// action removal's -1 slot has a word to read and write.
fn hw_list_data(e: &mut Engine, entries: &[u32]) -> u32 {
    if entries.is_empty() {
        // The removal of an empty list still reads and writes at -1 and 0xffff entries: give it
        // room for both.
        let base = e.mem.alloc(0x40010);
        return base.wrapping_add(4);
    }
    let base = block(e, 0x40, &[0x9999_9999; 16]);
    for (index, word) in entries.iter().enumerate() {
        e.mem
            .set_u32(base.wrapping_add(4 + 4 * index as u32), *word);
    }
    base.wrapping_add(4)
}

/// An entity (0x230 bytes) whose action list (+0x208) is `entries` with `size`/`capacity`, on
/// `island` (+0xcc).
fn hw_entity(e: &mut Engine, island: u32, entries: &[u32], size: u16, capacity: u16) -> u32 {
    let data = hw_list_data(e, entries);
    let entity = block(e, 0x230, &[0x5555_5555; 0x8c]);
    e.mem.set_u32(entity.wrapping_add(0x208), data);
    e.mem.set_u16(entity.wrapping_add(0x20c), size);
    e.mem.set_u16(entity.wrapping_add(0x20e), capacity);
    e.mem.set_u32(entity.wrapping_add(0xcc), island);
    entity
}

/// A simulation island (0x40 bytes): its word +0x20 says it is a real one (`0`) or not
/// (`0xffff`), its owner is at +0x18.
fn hw_island(e: &mut Engine, real: bool, owner: u32) -> u32 {
    let island = block(e, 0x40, &[0; 0x10]);
    e.mem
        .set_u16(island.wrapping_add(0x20), if real { 0 } else { 0xffff });
    e.mem.set_u32(island.wrapping_add(0x18), owner);
    island
}

/// An island's owner (0x60 bytes) with its action list at +0x40: `data`, `size`, `capacity`.
fn hw_owner(e: &mut Engine, size: u32, capacity: u32) -> u32 {
    let data = block(e, 0x40, &[0x7777_7777; 16]);
    let owner = block(e, 0x60, &[0x5555_5555; 24]);
    e.mem.set_u32(owner.wrapping_add(0x40), data);
    e.mem.set_u32(owner.wrapping_add(0x44), size);
    e.mem.set_u32(owner.wrapping_add(0x48), capacity);
    owner
}

#[test]
fn havok_hkp_world_remove_entity() {
    // The critical lock; the pending counts and block flag; the bounding data; the mem size.
    Diff::new(entry!(
        0x00c9_1620,
        hkpworld_i::remove_entity(Ptr, Ptr, Ptr) -> Ptr
    ))
    .hk()
    .local_at(0x00cf_7690, 1, 0x10)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
    ])
    .max_cases(128)
    .setup(|e, c| {
        world(e);
        let world = hw_world(e);
        e.mem.set_i32(world.wrapping_add(0x94), c.word(0) as i32);
        e.mem.set_i32(world.wrapping_add(0x8c), c.word(1) as i32);
        e.mem.set_i32(world.wrapping_add(0xa4), c.word(2) as i32);
        e.mem.set_i32(world.wrapping_add(0x90), c.word(3) as i32);
        e.mem.set_u8(world.wrapping_add(0x9c), c.word(4) as u8);
        let entity = object(e, 0x60, &[], &[]);
        e.mem.set_u16(entity.wrapping_add(4), c.word(6) as u16);
        e.mem.set_u16(entity.wrapping_add(6), 2);
        e.mem.set_u32(
            entity.wrapping_add(0x54),
            if c.word(5) == 1 { LOG + 0x3f00 } else { 0 },
        );
        let result = block(e, 4, &[0x5555_5555]);
        for addr in [
            0x00cb_5c10,
            0x00d0_05a0,
            0x00cf_fab0,
            0x00cb_4740,
            0x00d0_1a80,
            0x00c9_05b0,
            0x00cf_7690,
            0x00cf_7c10,
            0x00cf_7ae0,
        ] {
            e.register(addr, hw_slot);
        }
        vec![world, result, entity]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_hkp_world_cast_ray_ov2() {
    // The kd-tree manager (none, not in use, in use); the input and output.
    Diff::new(entry!(0x00c9_2040, hkpworld_i::cast_ray_ov2(Ptr, u32, u32)))
        .hk()
        .local_at(0x00cf_ab30, 0, 4)
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0x1111_1111, 0x2222_2222]),
            Input::Of(&[0x3333_3333]),
        ])
        .max_cases(24)
        .setup(|e, c| {
            batch_world(e);
            let world = hw_world(e);
            let filter = block(e, 0x20, &[0x5555_5555; 8]);
            e.mem.set_u32(world.wrapping_add(0x7c), filter);
            let broad = object(e, 0x20, &[], &[]);
            e.mem.set_u32(world.wrapping_add(0x58), broad);
            let tree = match c.word(0) {
                0 => 0,
                1 => object(e, 0x20, &[(0x1c, HW_TREE_SLOT)], &[0]),
                _ => object(e, 0x20, &[(0x1c, HW_TREE_SLOT)], &[1]),
            };
            e.mem.set_u32(world.wrapping_add(0x5c), tree);
            e.register(HW_TREE_SLOT, hw_slot);
            e.register(0x00cf_ab30, hw_slot);
            vec![world, c.word(1), c.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_hkp_world_add_action() {
    // The critical lock; the first entity's list full; whether each island is a real one; whether
    // the two entities share it; whether the pending counts flush on the way out.
    Diff::new(entry!(0x00c9_7370, hkpworld_i::add_action(Ptr, u32) -> u32))
        .hk()
        .local_at(HW_ENTITIES_SLOT, 1, 0x20)
        .local_at(0x00cf_7690, 1, 0x10)
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
        ])
        .max_cases(64)
        .setup(|e, c| {
            batch_world(e);
            e.map(HW_ENTITIES, 0x1000);
            e.register(HW_ENTITIES_SLOT, hw_entities_slot);
            let world = hw_world(e);
            e.mem.set_i32(world.wrapping_add(0x94), c.word(0) as i32);
            e.mem.set_i32(world.wrapping_add(0x8c), c.word(5) as i32);
            e.mem.set_i32(world.wrapping_add(0x90), c.word(5) as i32);
            e.mem.set_i32(world.wrapping_add(0xa4), c.word(5) as i32);
            let action = object(e, 0x20, &[(0x10, HW_ENTITIES_SLOT)], &[]);
            let first_island = hw_island(e, c.word(2) == 1, 0);
            let second_island = if c.word(4) == 1 {
                first_island
            } else {
                hw_island(e, c.word(3) == 1, 0)
            };
            let first = hw_entity(
                e,
                first_island,
                &[0x1111_1111],
                1,
                if c.word(1) == 1 { 1 } else { 4 },
            );
            let second = hw_entity(e, second_island, &[0x2222_2222], 0, 4);
            e.mem.set_u32(HW_ENTITIES, first);
            e.mem.set_u32(HW_ENTITIES.wrapping_add(4), second);
            e.mem.set_i32(HW_ENTITY_COUNT, 2);
            for addr in [
                0x00c9_0510,
                0x00d0_6cb0,
                0x00d0_7470,
                0x00cb_5570,
                0x00d0_03c0,
                0x00cf_7690,
                0x00cf_7c10,
                0x00cf_7ae0,
            ] {
                e.register(addr, hw_slot);
            }
            vec![world, action]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_hkp_world_remove_action_immediately() {
    // Where the action is in the list (absent, first, second, empty list); whether its island is
    // recorded; whether the owner list is full; whether the pending counts flush.
    Diff::new(entry!(
        0x00c9_7510,
        hkpworld_i::remove_action_immediately(Ptr, u32)
    ))
    .hk()
    .local_at(HW_ENTITIES_SLOT, 1, 0x20)
    .local_at(0x00ff_3014, 3, 4)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
    ])
    .max_cases(32)
    .setup(|e, c| {
        batch_world(e);
        e.map(HW_ENTITIES, 0x1000);
        e.register(HW_ENTITIES_SLOT, hw_entities_slot);
        let world = hw_world(e);
        e.mem.set_i32(world.wrapping_add(0x94), 0);
        e.mem.set_i32(world.wrapping_add(0x8c), c.word(3) as i32);
        e.mem.set_i32(world.wrapping_add(0x90), c.word(3) as i32);
        e.mem.set_i32(world.wrapping_add(0xa4), c.word(3) as i32);
        let action = object(e, 0x20, &[(0x10, HW_ENTITIES_SLOT)], &[]);
        let owner = hw_owner(
            e,
            if c.word(2) == 1 { 2 } else { 1 },
            if c.word(2) == 1 { 2 } else { 4 },
        );
        let island = hw_island(e, true, owner);
        e.mem.set_u16(
            island.wrapping_add(0x22),
            if c.word(1) == 1 { 0xffff } else { 0 },
        );
        e.mem.set_u32(action.wrapping_add(0xc), island);
        let entries: Vec<u32> = match c.word(0) {
            0 => vec![0xaaaa_aaaa, 0xbbbb_bbbb],
            1 => vec![action, 0xbbbb_bbbb],
            2 => vec![0xaaaa_aaaa, action],
            _ => Vec::new(),
        };
        let size = entries.len() as u16;
        let entity = hw_entity(e, 0, &entries, size, 4);
        e.mem.set_u32(HW_ENTITIES, entity);
        e.mem.set_i32(HW_ENTITY_COUNT, 1);
        for addr in [
            0x00c9_0510,
            0x00c9_05b0,
            0x00d0_0460,
            0x00d0_7130,
            0x00cf_7c10,
            0x00cf_7ae0,
        ] {
            e.register(addr, hw_slot);
        }
        vec![world, action]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_hkp_world_add_physics_system() {
    // The entity list (empty, all present, one null); the phantoms likewise; the actions (none,
    // present, one null); the constraints (none, live, dead, one null); the system flag; the lock.
    Diff::new(entry!(
        0x00c9_7f80,
        hkpworld_i::add_physics_system(Ptr, u32)
    ))
    .hk()
    .local_at(HW_ENTITIES_SLOT, 1, 0x20)
    .local_at(0x00cf_7690, 1, 0x10)
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
    ])
    .max_cases(64)
    .setup(|e, c| {
        batch_world(e);
        e.map(HW_ENTITIES, 0x1000);
        e.register(HW_ENTITIES_SLOT, hw_entities_slot);
        let world = hw_world(e);
        e.mem.set_u32(LOG + 0x3f00, KNOBS + 0x400);
        e.mem.set_u32(world.wrapping_add(0x338), 2);
        let broad_phase = object(e, 0x10, &[], &[0]);
        e.mem.set_u32(world.wrapping_add(0x58), broad_phase);
        e.mem.set_u32(world.wrapping_add(0x64), 0x1234_5678);
        let filter_inner = object(e, 0x10, &[], &[1]);
        let filter = block(e, 0x10, &[0, 0, filter_inner, 0]);
        e.mem.set_u32(world.wrapping_add(0x7c), filter);
        let phantom_array = block(e, 0x20, &[0x6666_6666; 8]);
        e.mem.set_u32(world.wrapping_add(0x110), phantom_array);
        e.mem.set_u32(world.wrapping_add(0x114), 0);
        e.mem.set_u32(world.wrapping_add(0x118), 0x8000_0008);
        e.mem.set_i32(world.wrapping_add(0x94), c.word(5) as i32);
        let system = block(e, 0x80, &[0; 0x20]);
        e.mem.set_u8(system.wrapping_add(0x40), c.word(4) as u8);
        let entity_data = block(e, 0x20, &[0; 8]);
        let entity = object(e, 0x220, &[], &[0x3333_3333; 0x87]);
        e.mem.set_u32(entity.wrapping_add(0x10), 0x7777_0000);
        let motion = e.mem.alloc(0x10);
        e.mem.set_u32(entity.wrapping_add(0x18), motion);
        let entities: Vec<u32> = match c.word(0) {
            0 => Vec::new(),
            1 => vec![entity, entity],
            2 => vec![entity, 0],
            _ => vec![0],
        };
        for (index, item) in entities.iter().enumerate() {
            e.mem
                .set_u32(entity_data.wrapping_add(4 * index as u32), *item);
        }
        e.mem.set_u32(system.wrapping_add(8), entity_data);
        e.mem
            .set_i32(system.wrapping_add(0xc), entities.len() as i32);
        let phantom_data = block(e, 0x20, &[0; 8]);
        let phantom_a = object(e, 0x40, &[], &[0x4444_4444; 0xf]);
        let made_a = e.mem.alloc(0x10);
        e.mem.set_u32(phantom_a.wrapping_add(0x18), made_a);
        let phantom_b = object(e, 0x40, &[], &[0x5555_5555; 0xf]);
        let made_b = e.mem.alloc(0x10);
        e.mem.set_u32(phantom_b.wrapping_add(0x18), made_b);
        let phantoms: Vec<u32> = match c.word(1) {
            0 => Vec::new(),
            1 => vec![phantom_a, phantom_b],
            2 => vec![phantom_a, 0],
            _ => vec![0],
        };
        for (index, item) in phantoms.iter().enumerate() {
            e.mem
                .set_u32(phantom_data.wrapping_add(4 * index as u32), *item);
        }
        e.mem.set_u32(system.wrapping_add(0x2c), phantom_data);
        e.mem
            .set_i32(system.wrapping_add(0x30), phantoms.len() as i32);
        let action = object(e, 0x20, &[(0x10, HW_ENTITIES_SLOT)], &[]);
        let action_island = hw_island(e, false, 0);
        let action_entity = hw_entity(e, action_island, &[], 0, 4);
        e.mem.set_u32(HW_ENTITIES, action_entity);
        e.mem.set_i32(HW_ENTITY_COUNT, 1);
        let action_data = block(e, 0x10, &[0; 4]);
        let actions: Vec<u32> = match c.word(2) {
            0 => Vec::new(),
            1 => vec![action],
            2 => vec![0],
            _ => vec![0],
        };
        for (index, item) in actions.iter().enumerate() {
            e.mem
                .set_u32(action_data.wrapping_add(4 * index as u32), *item);
        }
        e.mem.set_u32(system.wrapping_add(0x20), action_data);
        e.mem
            .set_i32(system.wrapping_add(0x24), actions.len() as i32);
        let constraint_data = block(e, 0x30, &[0; 0xc]);
        let constraint_vt = vtable(e, &[(0x18, VT_FN + 0x20)]);
        let data_vt = vtable(e, &[(0x20, VT_FN + 0x20)]);
        let constraints: Vec<u32> = match c.word(3) {
            0 => Vec::new(),
            1 => {
                let live = block(e, 0x40, &[0; 0x10]);
                e.mem.set_u32(live.wrapping_add(0x14), 1);
                let data = block(e, 0x40, &[0; 0x10]);
                e.mem.set_u32(data, data_vt);
                e.mem.set_u32(live, constraint_vt);
                e.mem.set_u32(live.wrapping_add(0xc), data);
                let dead = block(e, 0x40, &[0; 0x10]);
                vec![live, dead]
            }
            2 => {
                let live = block(e, 0x40, &[0; 0x10]);
                e.mem.set_u32(live.wrapping_add(0x18), 1);
                let data = block(e, 0x40, &[0; 0x10]);
                e.mem.set_u32(data, data_vt);
                e.mem.set_u32(live, constraint_vt);
                e.mem.set_u32(live.wrapping_add(0xc), data);
                let dead = block(e, 0x40, &[0; 0x10]);
                vec![0, live, dead]
            }
            _ => vec![0],
        };
        for (index, item) in constraints.iter().enumerate() {
            e.mem
                .set_u32(constraint_data.wrapping_add(4 * index as u32), *item);
        }
        e.mem.set_u32(system.wrapping_add(0x14), constraint_data);
        e.mem
            .set_i32(system.wrapping_add(0x18), constraints.len() as i32);
        for addr in [
            0x00c9_4bd0,
            0x00c9_0510,
            0x00cb_5b10,
            0x00d0_0780,
            0x00d0_7b90,
            0x00cf_3e60,
            0x00cb_3ca0,
            0x00d0_6cb0,
            0x00d0_7470,
            0x00d0_03c0,
            0x00cf_7690,
            0x00c9_c040,
            0x00cf_1480,
            0x00cb_4640,
            0x00cb_59f0,
            0x00d0_0500,
            0x00cf_fa00,
            0x00cf_7c10,
            0x00cf_7ae0,
            0x00d0_7950,
            0x00cf_7080,
        ] {
            e.register(addr, hw_slot);
        }
        vec![world, system]
    })
    .run()
    .assert_same();
}

// ---- The world's entity and phantom bookkeeping (hkpworld_j) ----

/// A 0x350-byte world with its two critical-section lock counts (the rest zero).
fn book_world(e: &mut Engine, lock: i32, phantom_lock: i32) -> u32 {
    let w = block(e, 0x350, &[0x2222_2222; 0xd4]);
    e.mem.set_i32(w + 0x94, lock);
    e.mem.set_i32(w + 0x98, phantom_lock);
    w
}

#[test]
fn havok_world_add_entity() {
    // Whether critical operations are locked; the second argument; whether the collidable has
    // its motion; what ending the critical section finds (nothing, pending operations, body
    // operations, or execution blocked).
    Diff::new(entry!(0x00c9_14d0, hkpworld_j::add_entity(Ptr, Ptr, u32) -> Ptr))
        .hk()
        .inputs(&[
            Input::Of(&[1, 0]),
            Input::Of(&[7, 0]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, c| {
            world(e);
            let w = book_world(e, c.word(0) as i32, 0);
            e.mem.set_u8(w + 0x305, 0x21);
            e.mem.set_u8(w + 0x306, 0x43);
            e.mem.set_u8(w + 0x307, 0x65);
            match c.word(3) {
                0 => {}
                1 => e.mem.set_i32(w + 0x8c, 1),
                2 => {
                    e.mem.set_i32(w + 0xa4, 1);
                    e.mem.set_i32(w + 0x90, 1);
                }
                _ => e.mem.set_u8(w + 0x9c, 1),
            }
            let entity = object(e, 0x220, &[], &[0x3333_3333; 0x87]);
            e.mem.set_u32(entity + 0x10, 0x7777_0000);
            if c.word(2) != 0 {
                let motion = e.mem.alloc(0x10);
                e.mem.set_u32(entity + 0x18, motion);
            }
            for at in [
                0x00c9_c040,
                0x00cf_1480,
                0x00c9_0510,
                0x00cb_4640,
                0x00cb_59f0,
                0x00d0_0500,
                0x00cf_fa00,
                0x00cf_7690,
                0x00cf_7c10,
                0x00cf_7ae0,
            ] {
                e.register(at, words_slot);
            }
            vec![w, entity, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_world_add_phantom_batch() {
    // Either lock count set (queued) or not; the count; whether the first phantom has its
    // motion-like object.
    Diff::new(entry!(
        0x00c9_54e0,
        hkpworld_j::add_phantom_batch(Ptr, u32, i32)
    ))
    .hk()
    .inputs(&[
        Input::Of(&[1, 0]),
        Input::Of(&[1, 2, 0]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, c| {
        batch_world(e);
        let w = book_world(e, c.word(0) as i32, 0);
        // The bump cursor points into mapped memory (the knobs' page).
        e.mem.set_u32(LOG + 0x3f00, KNOBS + 0x400);
        e.mem.set_u32(w + 0x338, 2);
        let broad_phase = object(e, 0x10, &[], &[0]);
        e.mem.set_u32(w + 0x58, broad_phase);
        e.mem.set_u32(w + 0x64, 0x1234_5678);
        let filter_inner = object(e, 0x10, &[], &[1]);
        let filter = block(e, 0x10, &[0, 0, filter_inner, 0]);
        e.mem.set_u32(w + 0x7c, filter);
        let phantom_array = block(e, 0x20, &[0x6666_6666; 8]);
        e.mem.set_u32(w + 0x110, phantom_array);
        e.mem.set_u32(w + 0x114, 0);
        e.mem.set_u32(w + 0x118, 0x8000_0008);
        let count = c.word(1);
        let mut phantoms = Vec::new();
        for k in 0..count.max(1) {
            let p = object(e, 0x40, &[], &[0x4444_4444; 0xf]);
            if c.word(2) == 1 || k != 0 {
                let made = e.mem.alloc(0x10);
                e.mem.set_u32(p + 0x18, made);
            }
            phantoms.push(p);
        }
        let data = block(e, 0x10, &phantoms);
        for at in [
            0x00d0_7950,
            0x00c9_0510,
            0x00d0_0780,
            0x00d0_7b90,
            0x00cf_7080,
            0x00cf_7690,
        ] {
            e.register(at, words_slot);
        }
        vec![w, data, count]
    })
    .run()
    .assert_same();
}

/// `00cb5c10` (removeEntity from the simulation islands): drains one island or body count so the
/// remove-all loops end.
fn remove_entity_slot(e: &mut Engine, a: &[u32]) -> Ret {
    for w in a {
        log(e, 0xfff0, *w);
    }
    let w = a[0];
    let active = e.mem.i32(w + 0x2c);
    if active > 0 {
        let island = e.mem.u32(e.mem.u32(w + 0x28));
        let n = e.mem.i32(island + 0x4c);
        if n > 0 {
            e.mem.set_i32(island + 0x4c, n - 1);
            return ret(0);
        }
    }
    let inactive = e.mem.i32(w + 0x38);
    if inactive > 0 {
        e.mem.set_i32(w + 0x38, inactive - 1);
        return ret(0);
    }
    let fixed = e.mem.u32(w + 0x20);
    let n = e.mem.i32(fixed + 0x4c);
    if n > 0 {
        e.mem.set_i32(fixed + 0x4c, n - 1);
    }
    ret(0)
}

#[test]
fn havok_world_remove_all() {
    // Whether the active islands stay; the active count; the inactive count; the fixed
    // island's body count; phantoms present.
    Diff::new(entry!(0x00c9_3580, hkpworld_j::remove_all(Ptr)))
        .hk()
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[1, 2]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, c| {
            world(e);
            hk_router(e);
            let w = book_world(e, 0, 0);
            e.mem.set_u8(w + 0xc8, c.word(0) as u8);
            let active = c.word(1);
            let islands: Vec<u32> = (0..active)
                .map(|_| {
                    let island = object(e, 0x60, &[], &[0, 0, 0, 0]);
                    let entity = object(e, 0x220, &[], &[0; 0x87]);
                    e.mem.set_u16(entity + 4, 1);
                    let entities = block(e, 0x10, &[entity, 0, 0, 0]);
                    e.mem.set_u32(island + 0x48, entities);
                    e.mem.set_i32(island + 0x4c, 1);
                    island
                })
                .collect();
            let active_data = block(e, 0x10, &islands);
            e.mem.set_u32(w + 0x28, active_data);
            e.mem.set_i32(w + 0x2c, active as i32);
            let inactive = c.word(2);
            let inactive_islands: Vec<u32> = (0..inactive.max(1))
                .map(|_| {
                    let island = object(e, 0x60, &[], &[0, 0, 0, 0]);
                    let entity = object(e, 0x220, &[], &[0; 0x87]);
                    e.mem.set_u16(entity + 4, 1);
                    let entities = block(e, 0x10, &[entity, 0, 0, 0]);
                    e.mem.set_u32(island + 0x48, entities);
                    island
                })
                .collect();
            let inactive_data = block(e, 0x10, &inactive_islands);
            e.mem.set_u32(w + 0x34, inactive_data);
            e.mem.set_i32(w + 0x38, inactive as i32);
            let fixed_island = object(e, 0x60, &[], &[0, 0, 0, 0]);
            let fixed_entity = object(e, 0x220, &[], &[0; 0x87]);
            e.mem.set_u16(fixed_entity + 4, 1);
            let fixed_entities = block(e, 0x10, &[fixed_entity, 0, 0, 0]);
            e.mem.set_u32(fixed_island + 0x48, fixed_entities);
            e.mem.set_i32(fixed_island + 0x4c, c.word(3) as i32);
            e.mem.set_u32(w + 0x20, fixed_island);
            let body = object(e, 0x220, &[], &[0x5555_5555; 0x87]);
            e.mem.set_u32(body + 0x10, 0x7777_0000);
            e.mem.set_u32(body + 0x54, 0);
            let motion = e.mem.alloc(0x10);
            e.mem.set_u32(body + 0x18, motion);
            e.mem.set_u32(w + 0x24, body);
            let phantom = object(e, 0x40, &[], &[0; 0xf]);
            e.mem.set_u32(phantom + 4, 1);
            let phantom_data = block(e, 0x10, &[phantom, 0, 0, 0]);
            e.mem.set_u32(w + 0x110, phantom_data);
            e.mem.set_i32(w + 0x114, c.word(4) as i32);
            e.register(0x00cb_5c10, remove_entity_slot);
            for at in [
                0x00c9_0510,
                0x00c9_05b0,
                0x00cb_3fd0,
                0x00d0_0f30,
                0x00c9_c040,
                0x00cf_1480,
                0x00cb_4640,
                0x00cb_59f0,
                0x00d0_0500,
                0x00cf_fa00,
                0x00d0_0820,
                0x00d0_7b50,
                0x00cb_5d00,
                0x00d0_05a0,
                0x00cf_fab0,
                0x00cb_4740,
            ] {
                e.register(at, words_slot);
            }
            vec![w]
        })
        .run()
        .assert_same();
}

/// A tree query (`00d1d4a0`, `00d1b850`): logs its words and puts one collidable in the array
/// (the value at `KNOBS + 0x18`, the count at `KNOBS + 0x14`).
fn tree_query_slot(e: &mut Engine, a: &[u32]) -> Ret {
    for w in a {
        log(e, 0x1d4a, *w);
    }
    let array = a[2];
    let data = e.mem.u32(KNOBS + 0x10);
    e.mem.set_u32(array, data);
    e.mem.set_u32(array + 4, e.mem.u32(KNOBS + 0x14));
    let second = e.mem.u32(KNOBS + 0x18);
    e.mem.set_u32(data, second);
    e.mem.set_u32(data + 4, second);
    ret(0)
}

/// The broad phase's pair query (slot 0x44): logs its words and puts its pairs in the array, as
/// many as the count at `KNOBS + 0x14` (at least one). The second handle of the first pair, the one
/// the game reads (`00c97c4a`), is the value at `KNOBS + 0x18`; that of pair `k` after it, the
/// value at `KNOBS + 0x40 + 4 * (k - 1)`. Every first handle is a decoy, the value at `KNOBS +
/// 0x48`, so reading the wrong word differs.
fn broad_phase_slot(e: &mut Engine, a: &[u32]) -> Ret {
    for w in a {
        log(e, 0xbf44, *w);
    }
    let pairs = a[2];
    let data = e.mem.u32(KNOBS + 0x10);
    let count = e.mem.u32(KNOBS + 0x14);
    let decoy = e.mem.u32(KNOBS + 0x48);
    e.mem.set_u32(pairs, data);
    e.mem.set_u32(pairs + 4, count);
    for k in 0..count.max(1) {
        let handle = match k {
            0 => e.mem.u32(KNOBS + 0x18),
            _ => e.mem.u32(KNOBS + 0x40 + 4 * (k - 1)),
        };
        e.mem.set_u32(data + 8 * k, decoy);
        e.mem.set_u32(data + 8 * k + 4, handle);
    }
    ret(0)
}

/// The dispatcher's narrow-phase function: logs its words.
fn pair_slot(e: &mut Engine, a: &[u32]) -> Ret {
    for w in a {
        log(e, 0x9a8, *w);
    }
    ret(0)
}

/// The agent removal (`00cc1160`): logs its words and shrinks the entry array at
/// `KNOBS + 0x24`, as removing an agent takes it out of the collidable's list.
fn world_k_remove_agent_slot(e: &mut Engine, a: &[u32]) -> Ret {
    for w in a {
        log(e, 0xcc11, *w);
    }
    let entries = e.mem.u32(KNOBS + 0x24);
    let size = e.mem.u32(entries + 4);
    if size > 0 {
        e.mem.set_u32(entries + 4, size - 1);
    }
    ret(0)
}

/// The collision filter's pair test (slot 4): logs its words, writes the answer at `KNOBS +
/// 0x1c` to the caller's byte and answers that byte's address.
fn filter_slot(e: &mut Engine, a: &[u32]) -> Ret {
    for w in a {
        log(e, 0xbf04, *w);
    }
    let answer = e.mem.u32(KNOBS + 0x1c);
    e.mem.set_u8(a[1], answer as u8);
    ret(a[1])
}

#[test]
fn havok_world_get_closest_points() {
    // The kd tree in use or the broad phase; the dispatcher's outcome (same collidable, the
    // filter refuses, no shape, a function); which tree is present (none, AABB, kd).
    Diff::new(entry!(
        0x00c9_7850,
        hkpworld_j::get_closest_points(Ptr, u32, u32, u32)
    ))
    .hk()
    .inputs(&[
        Input::Of(&[1, 0]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, c| {
        batch_world(e);
        let w = book_world(e, 0, 0);
        let input = block(e, 0x10, &[0, 0x3f80_0000, 0, 0]);
        e.mem.set_u32(w + 0x78, input);
        let outcome = c.word(1);
        let answer = u32::from(outcome != 1);
        e.mem.set_u32(KNOBS + 0x1c, answer);
        let filter_vt = vtable(e, &[(4, 0x00ff_4200)]);
        e.register(0x00ff_4200, filter_slot);
        let filter = block(e, 0x20, &[0, 0, filter_vt, answer, 0, 0, 0, 0]);
        e.mem.set_u32(w + 0x7c, filter);
        let shape_first = object(e, 0x10, &[], &[0, 0, 0]);
        let collidable = block(e, 0x10, &[shape_first, 0, 0x1234, 0]);
        let shape_other = block(e, 0x10, &[0, 0, 0, 0]);
        let other = block(e, 0x10, &[shape_other, 0, 0x5678, 0]);
        if outcome == 2 {
            e.mem.set_u32(other, 0);
        }
        let second = if outcome == 0 { collidable } else { other };
        let table = e.mem.alloc(0xb00);
        e.mem.set_u8(table + 0x1a0, 0);
        e.mem.set_u32(table + 0x9a8, 0x00ff_4000);
        let query = block(e, 0x10, &[table, 0, 0x4000_0000, 0]);
        e.register(0x00ff_4000, pair_slot);
        let query_data = block(e, 0x18, &[0; 6]);
        e.mem.set_u32(KNOBS + 0x10, query_data);
        // The broad phase answers three pairs, each with its own collidable, so that its loop's
        // 8-byte stride is compared; the trees answer one entry.
        e.mem
            .set_u32(KNOBS + 0x14, if c.word(0) == 1 { 1 } else { 3 });
        e.mem.set_u32(KNOBS + 0x18, second);
        // A collidable of its own in every pair's first word, which the game doesn't read.
        let decoy_shape = block(e, 0x10, &[0; 4]);
        let decoy = block(e, 0x10, &[decoy_shape, 0, 0xdec0, 0]);
        e.mem.set_u32(KNOBS + 0x48, decoy);
        for (k, tag) in [0x9abc, 0xdef0].into_iter().enumerate() {
            let shape = block(e, 0x10, &[0; 4]);
            let more = block(e, 0x10, &[shape, 0, tag, 0]);
            e.mem.set_u32(KNOBS + 0x40 + 4 * k as u32, more);
        }
        e.register(0x00d1_d4a0, tree_query_slot);
        e.register(0x00d1_b850, tree_query_slot);
        let broad_phase = object(e, 0x10, &[(0x44, 0x00ff_4100)], &[0]);
        e.register(0x00ff_4100, broad_phase_slot);
        e.mem.set_u32(w + 0x58, broad_phase);
        e.mem.set_u32(w + 0x5c, 0);
        if c.word(0) == 1 {
            let manager = object(e, 0x20, &[], &[1, 0, 0, 0]);
            match c.word(2) {
                1 => e.mem.set_u32(manager + 0xc, 0x1000),
                2 => e.mem.set_u32(manager + 0x10, 0x2000),
                _ => {}
            }
            e.mem.set_u32(w + 0x5c, manager);
        }
        vec![w, collidable, query, 0x3333]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_deleting_destructor_thunk() {
    // The object and the flags.
    Diff::new(entry!(0x00c9_8340, hkpworld_j::deleting_destructor_thunk(Ptr, u32) -> u32))
        .hk()
        .inputs(&[Input::Of(&[0x10, 0x20]), Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            let router = hk_router(e);
            let allocator = object(e, 0x20, &[(8, VT_FN + 0x20)], &[]);
            e.mem.set_u32(router + 0x10, allocator);
            let object = block(e, 0x40, &[0x7777_7777; 0x10]);
            e.register(0x00cf_a860, words_slot);
            vec![object + c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
}

// ---- The world's filter updates, batch removal, statistics and destructor (hkpworld_k) ----

const WORLD_K_REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const WORLD_K_ARRAY_RESERVE: u32 = 0x00c9_08c0;
const WORLD_K_QUEUE_ENQUEUE: u32 = 0x00cf_7690;
const WORLD_K_REMOVE_PAIRS: u32 = 0x00cf_70f0;
const WORLD_K_ADD_PAIRS: u32 = 0x00cf_7080;
const WORLD_K_FIRE_WORLD_ENTITY_REMOVED: u32 = 0x00d0_05a0;
const WORLD_K_FIRE_ENTITY_REMOVED: u32 = 0x00cf_fab0;
const WORLD_K_REMOVE_ENTITY_BP: u32 = 0x00cb_4740;
const WORLD_K_ENTITY_RELEASE_BOUNDING_DATA: u32 = 0x00d0_1a80;
const WORLD_K_COLLIDABLE_RESET_AGENTS: u32 = 0x00d0_8210;
const WORLD_K_COLLIDABLE_AGENT_ENTRIES: u32 = 0x00d0_81e0;
const WORLD_K_REMOVE_DUPLICATE_PAIRS: u32 = 0x00cf_7130;
const WORLD_K_REMOVE_AGENT: u32 = 0x00cc_1160;
const WORLD_K_UPDATE_SHAPE_COLLECTION_FILTER: u32 = 0x00cf_eba0;
const WORLD_K_DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;
const WORLD_K_REMOVE_ALL: u32 = 0x00c9_3580;
const WORLD_K_REMOVE_ENTITY: u32 = 0x00c9_1620;
const WORLD_K_REMOVE_ISLAND_FROM_DIRTY_LIST: u32 = 0x00cb_3fd0;
const WORLD_K_FIRE_WORLD_DELETED: u32 = 0x00d0_0e80;
const WORLD_K_DISPATCH_RECORD_DESTRUCT: u32 = 0x00cf_7060;
const WORLD_K_OPERATION_QUEUE_DESTRUCT: u32 = 0x00cf_75f0;
const WORLD_K_GET_ALLOCATED_SIZE: u32 = 0x00d0_6f80;
const WORLD_K_ADD_NORMAL_CHUNK: u32 = 0x00d0_6fb0;

/// The broad phase's pair query used by the filter updates (slot 0x48): logs its words and returns
/// the pair data and count prepared by the fixture.
fn world_k_pair_query_slot(e: &mut Engine, a: &[u32]) -> Ret {
    for w in a {
        log(e, 0xbf48, *w);
    }
    let pairs = a[2];
    let data = e.mem.u32(KNOBS + 0x10);
    let count = e.mem.u32(KNOBS + 0x14);
    e.mem.set_u32(pairs, data);
    e.mem.set_u32(pairs + 4, count);
    ret(0)
}

/// The broad phase's removal (slot 0x20): logs its words and fills the result array from
/// `KNOBS + 0x1c` (the count; the data is `KNOBS + 0x800`).
fn world_k_remove_query_slot(e: &mut Engine, a: &[u32]) -> Ret {
    for w in a {
        log(e, 0xbf20, *w);
    }
    let found = a[2];
    e.mem.set_u32(found, KNOBS + 0x800);
    e.mem.set_u32(found + 4, e.mem.u32(KNOBS + 0x1c));
    ret(0)
}

/// `hkArray::reserve` (`00c908c0`): logs its words and gives the array `KNOBS + 0x800` as data
/// with the wanted capacity.
fn world_k_reserve_slot(e: &mut Engine, a: &[u32]) -> Ret {
    for w in a {
        log(e, 0xc908, *w);
    }
    let array = a[1];
    let count = a[2];
    e.mem.set_u32(array, KNOBS + 0x800);
    e.mem.set_u32(array + 8, count | 0x8000_0000);
    ret(0)
}

/// The collision filter's pair test (slot 4): logs its words, writes the answer at
/// `KNOBS + 0x1c` to `KNOBS + 0x30` and answers that address.
fn world_k_filter_slot(e: &mut Engine, a: &[u32]) -> Ret {
    for w in a {
        log(e, 0xbf04, *w);
    }
    let answer = e.mem.u32(KNOBS + 0x1c);
    e.mem.set_u8(KNOBS + 0x30, answer as u8);
    ret(KNOBS + 0x30)
}

/// The collidable's agent entries (`00d081e0`): the array kept at `KNOBS + 0x24`.
fn world_k_entries_slot(e: &mut Engine, _: &[u32]) -> Ret {
    ret(e.mem.u32(KNOBS + 0x24))
}

/// A world with a broad phase, a collision filter, its group table and the pair array of the
/// filter updates.
fn world_k_filter_world(e: &mut Engine, lock: i32) -> u32 {
    world(e);
    e.map(KNOBS, 0x1000);
    hk_router(e);
    let w = book_world(e, lock, 0);
    for field in [0x8c, 0xa4, 0x90, 0x9c] {
        e.mem.set_u32(w + field, 0);
    }
    e.mem.set_u32(w + 0x338, 2);
    let broad_phase = object(e, 0x10, &[(0x48, VT_FN + 0x48)], &[0]);
    e.register(VT_FN + 0x48, world_k_pair_query_slot);
    e.mem.set_u32(w + 0x58, broad_phase);
    e.mem.set_u32(w + 0x64, 0x1234_5678);
    let filter_vt = vtable(e, &[(4, VT_FN + 4)]);
    e.register(VT_FN + 4, world_k_filter_slot);
    let filter = block(e, 0x10, &[0, 0, filter_vt, 0]);
    e.mem.set_u32(w + 0x7c, filter);
    let dispatcher = block(e, 0x1bc0, &[0; 0x1bc0 / 4]);
    e.mem.set_u32(w + 0x80, dispatcher);
    let pair_data = block(e, 0x20, &[0; 8]);
    e.mem.set_u32(KNOBS + 0x10, pair_data);
    e.mem.set_u32(KNOBS + 0x14, 2);
    w
}

/// The entity the filter update walks: its collidable leads to a phantom, its agent entries to
/// one partner. The filter's answer, the group table's byte and the entry count are arguments.
fn world_k_filter_entity(
    e: &mut Engine,
    w: u32,
    entity_type: u8,
    filter_answer: u32,
    group: u8,
    entry_count: u32,
) -> u32 {
    e.mem.set_u32(KNOBS + 0x1c, filter_answer);
    let dispatcher = e.mem.u32(w + 0x80);
    e.mem.set_u8(dispatcher + 0x1bb0, group);
    let pair_data = e.mem.u32(KNOBS + 0x10);
    let collidable = block(e, 0x200, &[0; 0x80]);
    e.mem.set_u8(collidable + 5, 0x20);
    e.mem.set_u8(collidable + 0x20 + 0x18, 2);
    e.mem.set_u8(collidable + 0x20 + 0x10, 0x20);
    let phantom = collidable + 0x40;
    let phantom_vt = vtable(e, &[]);
    e.mem.set_u32(phantom, phantom_vt);
    // Removing the phantom must move both words of the surviving non-phantom pair.
    let other = block(e, 0x40, &[0; 0x10]);
    e.mem.set_u32(pair_data + 4, collidable);
    e.mem.set_u32(pair_data + 8, 0xabcd);
    e.mem.set_u32(pair_data + 12, other);
    let entity = object(e, 0x220, &[], &[0x3333_3333; 0x87]);
    e.mem.set_u8(entity + 0xe8, entity_type);
    e.mem.set_u32(entity + 0x10, collidable);
    e.mem.set_u8(entity + 0x2a, 0);
    e.mem.set_u32(entity + 0x24, 0x1234);
    let island = block(e, 0x60, &[0; 0x18]);
    e.mem.set_u32(entity + 0xcc, island);
    let partner = block(e, 0x220, &[0; 0x88]);
    e.mem.set_u8(partner + 0x1a, 0);
    e.mem.set_u32(partner + 0xcc, island);
    let entry = block(e, 0x20, &[0x1111, partner, 0, 0, 0x100, 0x200, 0, 0]);
    let entry_data = block(e, 0x10, &[entry, partner, 0, 0]);
    let entries = block(e, 0x10, &[entry_data, entry_count, 0, 0]);
    e.mem.set_u32(KNOBS + 0x24, entries);
    e.register(WORLD_K_COLLIDABLE_AGENT_ENTRIES, world_k_entries_slot);
    e.register(WORLD_K_REMOVE_AGENT, world_k_remove_agent_slot);
    e.register(WORLD_K_QUEUE_ENQUEUE, words_slot);
    for at in [
        WORLD_K_COLLIDABLE_RESET_AGENTS,
        WORLD_K_REMOVE_DUPLICATE_PAIRS,
        WORLD_K_UPDATE_SHAPE_COLLECTION_FILTER,
        WORLD_K_ADD_PAIRS,
    ] {
        e.register(at, words_slot);
    }
    entity
}

#[test]
fn havok_world_update_collision_filter_on_entity() {
    // Whether critical operations are locked; the entity's type; the mode and flag; the filter's
    // answer and the group table's byte; the agent entry count.
    Diff::new(entry!(
        0x00c9_46e0,
        hkpworld_k::update_collision_filter_on_entity(Ptr, u32, i32, u32)
    ))
    .allow_nan_payloads()
    .max_calls(MAX_CALLS)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 5]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, c| {
        let w = world_k_filter_world(e, c.word(0) as i32);
        let entity =
            world_k_filter_entity(e, w, c.word(1) as u8, c.word(4), c.word(5) as u8, c.word(6));
        vec![w, entity, c.word(2), c.word(3)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_world_remove_entity_batch() {
    // Whether critical operations are locked; the count; whether the first entity has a shape,
    // bounding data, and its `m_memSizeAndFlags`; what the broad phase finds.
    Diff::new(entry!(
        0x00c9_51b0,
        hkpworld_k::remove_entity_batch(Ptr, u32, i32)
    ))
    .allow_nan_payloads()
    .max_calls(MAX_CALLS)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, c| {
        world(e);
        e.map(KNOBS, 0x1000);
        hk_router(e);
        e.mem.set_u32(LOG + 0x3f00, KNOBS + 0x400);
        let w = book_world(e, c.word(0) as i32, 0);
        e.mem.set_u32(w + 0x338, 2);
        e.mem.set_u32(KNOBS + 0x1c, c.word(5));
        let simulation = object(e, 0x10, &[(0x20, VT_FN + 0x20)], &[0]);
        e.register(VT_FN + 0x20, words_slot);
        e.mem.set_u32(w + 8, simulation);
        let broad_phase = object(e, 0x10, &[(0x20, VT_FN + 0x40)], &[0]);
        e.register(VT_FN + 0x40, world_k_remove_query_slot);
        e.mem.set_u32(w + 0x58, broad_phase);
        e.mem.set_u32(w + 0x64, 0x1234_5678);
        let mut entities = Vec::new();
        for index in 0..2u32 {
            let entity = object(e, 0x220, &[], &[0x4444_4444; 0x87]);
            let first = index == 0;
            e.mem.set_u32(
                entity + 0x10,
                if first && c.word(2) != 0 { 0x7777 } else { 0 },
            );
            e.mem.set_u32(entity + 0x24, 0x1000 + index);
            e.mem
                .set_u32(entity + 0x54, if first && c.word(3) != 0 { 1 } else { 0 });
            e.mem
                .set_u16(entity + 4, if first && c.word(4) != 0 { 1 } else { 0 });
            entities.push(entity);
        }
        let list = block(e, 0x10, &entities);
        e.register(WORLD_K_ARRAY_RESERVE, world_k_reserve_slot);
        e.register(WORLD_K_QUEUE_ENQUEUE, words_slot);
        for at in [
            WORLD_K_REMOVE_PAIRS,
            WORLD_K_FIRE_WORLD_ENTITY_REMOVED,
            WORLD_K_FIRE_ENTITY_REMOVED,
            WORLD_K_REMOVE_ENTITY_BP,
            WORLD_K_ENTITY_RELEASE_BOUNDING_DATA,
            WORLD_K_REMOVE_REFERENCE,
        ] {
            e.register(at, words_slot);
        }
        vec![w, list, c.word(1)]
    })
    .run()
    .assert_same();
}

/// An island for the world filter update: `blocks` blocks of agent entries; `kind` is the
/// entries' outcome (0 accepted, 1 the filter refuses, 2 the group pair is disabled).
fn world_k_filter_island(e: &mut Engine, blocks: u32, kind: u32) -> u32 {
    let island = block(e, 0x80, &[0; 0x20]);
    let filter_answer = u32::from(kind != 1);
    let group = u8::from(kind != 2);
    e.mem.set_u32(KNOBS + 0x1c, filter_answer);
    let dispatcher = e.mem.u32(KNOBS + 0x20);
    e.mem.set_u8(dispatcher + 0x1bb0, group);
    let first = block(e, 0x40, &[0; 0x10]);
    let second = block(e, 0x40, &[0; 0x10]);
    let base = e.mem.alloc(0x400);
    let mut starts = Vec::new();
    let mut at = base;
    for block_index in 0..blocks {
        starts.push(at);
        if block_index == 0 {
            if blocks == 1 {
                let entry = at;
                e.mem.set_u32(entry + 0x10, first);
                e.mem.set_u32(entry + 0x14, second);
                e.mem.set_u8(entry + 3, 0x20);
                e.mem.set_u32(island + 0x58, 0x20);
            } else {
                for step in 0..4u32 {
                    let entry = at + 0x80 * step;
                    e.mem.set_u32(entry + 0x10, first);
                    e.mem.set_u32(entry + 0x14, second);
                    e.mem.set_u8(entry + 3, 0x80);
                }
            }
        } else {
            let entry = at;
            e.mem.set_u32(entry + 0x10, first);
            e.mem.set_u32(entry + 0x14, second);
            e.mem.set_u8(entry + 3, 0x10);
            e.mem.set_u32(island + 0x58, 0x10);
        }
        at += 0x200;
    }
    let start_data = block(e, 0x10, &starts);
    e.mem.set_u32(island + 0x5c, start_data);
    e.mem.set_i32(island + 0x60, blocks as i32);
    island
}

#[test]
fn havok_world_update_collision_filter_on_world() {
    // Whether critical operations are locked; the mode and flag; the active island's body count;
    // the entries' outcome and the island's block count (the non-zero mode).
    Diff::new(entry!(
        0x00c9_6ff0,
        hkpworld_k::update_collision_filter_on_world(Ptr, i32, u32)
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[1, 2]),
    ])
    .setup(|e, c| {
        let w = world_k_filter_world(e, c.word(0) as i32);
        let mode = c.word(1);
        let island = block(e, 0x80, &[0; 0x20]);
        let active_data = block(e, 0x10, &[island, 0, 0, 0]);
        e.mem.set_u32(w + 0x28, active_data);
        e.mem.set_i32(w + 0x2c, 1);
        let inactive_data = block(e, 0x10, &[0, 0, 0, 0]);
        e.mem.set_u32(w + 0x34, inactive_data);
        e.mem.set_i32(w + 0x38, 0);
        let phantom_data = block(e, 0x10, &[0, 0, 0, 0]);
        e.mem.set_u32(w + 0x110, phantom_data);
        e.mem.set_i32(w + 0x114, 0);
        e.register(WORLD_K_QUEUE_ENQUEUE, words_slot);
        if mode == 0 {
            let entity = world_k_filter_entity(e, w, 0, 1, 1, 0);
            let bodies = block(e, 0x10, &[entity, 0, 0, 0]);
            e.mem.set_u32(island + 0x48, bodies);
            e.mem.set_i32(island + 0x4c, c.word(3) as i32);
        } else {
            e.mem.set_u32(KNOBS + 0x20, e.mem.u32(w + 0x80));
            let built = world_k_filter_island(e, c.word(5), c.word(4));
            let active_data = block(e, 0x10, &[built, 0, 0, 0]);
            e.mem.set_u32(w + 0x28, active_data);
            e.mem.set_i32(w + 0x2c, 1);
            for at in [WORLD_K_UPDATE_SHAPE_COLLECTION_FILTER, WORLD_K_REMOVE_AGENT] {
                e.register(at, words_slot);
            }
        }
        vec![w, mode, c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_world_calc_content_statistics() {
    // The active island count; whether the inactive islands, phantoms, the two sections, the
    // pending queue and its array, the collision input's agent config and an owned capacity are
    // present.
    Diff::new(entry!(
        0x00c9_2db0,
        hkpworld_k::calc_content_statistics(Ptr, u32, u32)
    ))
    .allow_nan_payloads()
    .max_calls(MAX_CALLS)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, c| {
        world(e);
        let w = block(e, 0x350, &[0; 0xd4]);
        e.register(0x00ff_5000, words_slot);
        let collector = object(
            e,
            0x40,
            &[
                (0x14, 0x00ff_5000),
                (0x18, 0x00ff_5000),
                (0x1c, 0x00ff_5000),
            ],
            &[0; 0x10],
        );
        e.mem.set_u8(collector + 0x10, c.word(8) as u8);
        let active = c.word(0);
        let islands = block(e, 0x10, &[0x1111, 0x2222, 0, 0]);
        e.mem.set_u32(w + 0x28, islands);
        e.mem.set_i32(w + 0x2c, active as i32);
        e.mem.set_u32(
            w + 0x28 + 8,
            if c.word(8) != 0 {
                active
            } else {
                0x8000_0000 | active
            },
        );
        let inactive = c.word(1);
        let inactive_data = block(e, 0x10, &[0x3333, 0, 0, 0]);
        e.mem.set_u32(w + 0x34, inactive_data);
        e.mem.set_i32(w + 0x38, inactive as i32);
        e.mem.set_u32(w + 0x20, 0x4444);
        let phantoms = c.word(2);
        let phantom_data = block(e, 0x10, &[0x5555, 0, 0, 0]);
        e.mem.set_u32(w + 0x110, phantom_data);
        e.mem.set_i32(w + 0x114, phantoms as i32);
        if c.word(3) != 0 {
            e.mem.set_u32(w + 0xb8, 0x6666);
        }
        e.mem.set_u32(w + 0xc0, 0x7777);
        if c.word(4) != 0 {
            e.mem.set_u32(w + 0xc4, 0x8888);
        }
        e.mem.set_u32(w + 0x74, 0x9999);
        if c.word(5) != 0 {
            let queue = block(e, 0x10, &[0, 0, 0, 0]);
            if c.word(6) != 0 {
                let array = block(e, 0x20, &[0; 8]);
                e.mem.set_u32(queue, array);
            }
            e.mem.set_u32(w + 0xa0, queue);
        }
        e.mem.set_u32(w + 8, 0xaaaa);
        e.mem.set_u32(w + 0x4c, 0xbbbb);
        let operations = block(e, 0x40, &[0; 0x10]);
        e.mem.set_u32(w + 0x88, operations);
        e.mem.set_u32(w + 0x58, 0xcccc);
        for offset in [0x64u32, 0x6c, 0x68, 0x70] {
            e.mem.set_u32(w + offset, 0xdddd);
        }
        if c.word(7) != 0 {
            let input = block(e, 0x80, &[0; 0x20]);
            let config = block(e, 0x10, &[0; 4]);
            e.mem.set_u32(input + 0x70, config);
            e.mem.set_u32(w + 0x78, input);
        }
        e.mem.set_u32(w + 0x7c, 0xeeee);
        e.mem.set_u32(w + 0x84, 0xffff);
        e.mem.set_u32(w + 0x80, 0x1234);
        e.mem.set_u32(w + 0x1bc, 0x5678);
        e.register(WORLD_K_GET_ALLOCATED_SIZE, words_slot);
        e.register(WORLD_K_ADD_NORMAL_CHUNK, words_slot);
        vec![w, collector, 0x3333]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_world_destructor() {
    // The job data block (none, without and with its buffer); the three critical sections; the
    // watch dog; the dispatch record; the collision input's agent config; the operation queue
    // and the kd-tree manager.
    Diff::new(entry!(0x00c9_3e50, hkpworld_k::destructor(Ptr)))
        .allow_nan_payloads()
        .max_calls(MAX_CALLS)
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, c| {
            world(e);
            e.map(KNOBS, 0x1000);
            let router = hk_router(e);
            let allocator = object(e, 0x20, &[(8, VT_FN + 8)], &[]);
            e.mem.set_u32(router + 0x10, allocator);
            e.register(VT_FN + 8, words_slot);
            let w = block(e, 0x350, &[0x2222_2222; 0xd4]);
            for field in [0x50u32, 0x5c, 0x64, 0x74, 0x88] {
                e.mem.set_u32(w + field, 0);
            }
            match c.word(0) {
                0 => {}
                kind => {
                    let job = block(e, 0x120, &[0x3333_3333; 0x48]);
                    if kind == 2 {
                        let buffer = block(e, 0x200, &[0x4444_4444; 0x80]);
                        e.mem.set_u32(job + 0xf4, buffer);
                    }
                    e.mem.set_u32(w + 0x74, job);
                }
            }
            if c.word(1) != 0 {
                for slot in [0xb8u32, 0xc4, 0xc0] {
                    let section = block(e, 0x18, &[0x5555_5555; 6]);
                    e.mem.set_u32(w + slot, section);
                }
            }
            if c.word(2) != 0 {
                e.mem.set_u32(w + 0x50, 0x6666);
            }
            let fixed_island = object(e, 0x60, &[], &[0; 0x10]);
            e.mem.set_u32(w + 0x20, fixed_island);
            e.mem.set_u32(w + 0x24, 0x7777);
            if c.word(3) != 0 {
                let dispatch = block(e, 0x10c, &[0x8888_8888; 0x43]);
                e.mem.set_u32(w + 0x64, dispatch);
            }
            e.mem.set_u32(w + 0x1bc, 0x9999);
            let record_68 = object(e, 0x20, &[], &[0; 4]);
            e.mem.set_u32(w + 0x68, record_68);
            e.mem.set_u32(w + 0x6c, 0);
            let record_70 = object(e, 0x20, &[], &[0; 4]);
            e.mem.set_u32(w + 0x70, record_70);
            e.mem.set_u32(w + 0x7c, 0xaaaa);
            e.mem.set_u32(w + 0x84, 0xbbbb);
            let input = block(e, 0x80, &[0; 0x20]);
            if c.word(4) != 0 {
                let config = block(e, 0x10, &[0; 4]);
                e.mem.set_u32(input + 0x70, config);
            }
            let buffer = block(e, 0x200, &[0xcccc_cccc; 0x80]);
            e.mem.set_u32(input + 0x64, buffer);
            e.mem.set_u32(w + 0x78, input);
            e.mem.set_u32(w + 8, 0xdddd);
            if c.word(5) != 0 {
                let operations = block(e, 0x28, &[0; 0xa]);
                e.mem.set_u32(w + 0x88, operations);
            }
            if c.word(6) != 0 {
                e.mem.set_u32(w + 0x5c, 0xeeee);
            }
            let buffer = block(e, 0x204, &[0xffff_ffff; 0x81]);
            e.mem.set_u32(w + 0x1b8, buffer);
            for array in [
                0x1ac, 0x1a0, 0x194, 0x188, 0x17c, 0x170, 0x164, 0x158, 0x14c, 0x140, 0x134, 0x128,
                0x11c, 0x110, 0x40, 0x34, 0x28,
            ] {
                e.mem.set_u32(w + array, 0);
                e.mem.set_u32(w + array + 4, 0);
                e.mem.set_u32(w + array + 8, 0x8000_0000);
            }
            for at in [
                WORLD_K_DELETE_CRITICAL_SECTION,
                WORLD_K_REMOVE_ALL,
                WORLD_K_REMOVE_ENTITY,
                WORLD_K_REMOVE_ISLAND_FROM_DIRTY_LIST,
                WORLD_K_FIRE_WORLD_DELETED,
                WORLD_K_REMOVE_REFERENCE,
                WORLD_K_DISPATCH_RECORD_DESTRUCT,
                WORLD_K_OPERATION_QUEUE_DESTRUCT,
            ] {
                e.register(at, words_slot);
            }
            vec![w]
        })
        .run()
        .assert_same();
}

// ---- The StructArrayImplementation::Object accessors ----

/// The array a struct object forwards to (0x20 bytes): its record array at +0xc with `count`
/// records, and the class chain at +0x18 (class -> world -> tracker) that the member search reads.
fn struct_array(e: &mut Engine, records: u32, count: u32) -> u32 {
    let world = block(e, 0x10, &[0; 4]);
    let class = block(e, 0x10, &[0; 4]);
    e.mem.set_u32(class + 0xc, world);
    let array = block(e, 0x20, &[0x5555_5555; 8]);
    e.mem.set_u32(array + 0xc, records);
    e.mem.set_u32(array + 0x10, count);
    e.mem.set_u32(array + 0x18, class);
    array
}

/// A `StructArrayImplementation::Object` (0x14 bytes) over `array` at index `index`.
fn struct_object_at(e: &mut Engine, array: u32, index: u32) -> u32 {
    let object = block(e, 0x14, &[0x5555_5555; 5]);
    e.mem.set_u32(object + 0xc, array);
    e.mem.set_u32(object + 0x10, index);
    object
}

/// A record array with one record per implementation: the record whose name word matches the
/// interned name (0) is `found` (none when negative), and record `i`'s array is `impls[i]`. The
/// word before the first record is `impls[0]`, for a search that gives -1.
fn record_array(e: &mut Engine, found: i32, impls: &[u32]) -> u32 {
    let raw = block(e, 0x40, &[0x7777_7777; 16]);
    let records = raw + 8;
    e.mem.set_u32(raw + 4, impls[0]);
    for (i, implementation) in impls.iter().enumerate() {
        let word = if i as i32 == found {
            0
        } else {
            0x1111_0000 + i as u32
        };
        e.mem.set_u32(records + 8 * i as u32, word);
        e.mem.set_u32(records + 8 * i as u32 + 4, *implementation);
    }
    records
}

/// The struct object over an array of one record per implementation, the record `found` matching
/// the name, at `index`.
fn forwarding_object(e: &mut Engine, found: i32, impls: &[u32], index: u32) -> u32 {
    let records = record_array(e, found, impls);
    let array = struct_array(e, records, impls.len() as u32);
    struct_object_at(e, array, index)
}

/// Three implementation arrays carrying `words(i)` at +4 each.
fn implementations(e: &mut Engine, values: &[u32]) -> Vec<u32> {
    values
        .iter()
        .map(|value| object(e, 0x20, &[], &[*value]))
        .collect()
}

/// A slot at 0x30 (`asReal`): the `f64` made of the two words at `this + 4`.
fn real_slot_d(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x30, a[1]);
    let low = u64::from(e.mem.u32(a[0] + 4));
    let high = u64::from(e.mem.u32(a[0] + 8));
    ret_f(f64::from_bits(high << 32 | low))
}

/// A slot at 0x38 (the half setter): stores `this + 4` at `out`.
fn half_slot(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x38, a[1]);
    log(e, 0x39, a[2]);
    let value = e.mem.u32(a[0] + 4);
    e.mem.set_u32(a[1], value);
    ret(a[1])
}

#[test]
fn havok_hkdataobjectdict_as_vec() {
    Diff::new(entry!(
        0x00dc_b340,
        hkdataobjectdict_f::as_vec(u32, u32, u32) -> u32
    ))
    .hk()
    .translation_calls_plainly(&[])
    .inputs(&[Input::Of(&[0, 1, 0xffff_ffff])])
    .setup(|e, c| {
        world(e);
        let impls = implementations(e, &[0xaa, 0xbb, 0xcc]);
        let this = forwarding_object(e, c.word(0) as i32, &impls, 7);
        vec![this, 0, 0xdead]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_hkdataobjectdict_as_int() {
    Diff::new(entry!(
        0x00dc_b3d0,
        hkdataobjectdict_f::as_int(u32, u32) -> u64
    ))
    .hk()
    .translation_calls_plainly(&[])
    .inputs(&[Input::Of(&[0, 1, 0xffff_ffff])])
    .setup(|e, c| {
        world(e);
        let impls = implementations(e, &[0x8000_0001, 0x7fff_ffff, 0xffff_ffff]);
        let this = forwarding_object(e, c.word(0) as i32, &impls, 5);
        vec![this, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_hkdataobjectdict_as_real() {
    Diff::new(entry!(
        0x00dc_b400,
        hkdataobjectdict_f::as_real(u32, u32) -> f64
    ))
    .hk()
    .translation_calls_plainly(&[])
    .inputs(&[Input::Of(&[0, 1, 0xffff_ffff])])
    .setup(|e, c| {
        world(e);
        e.register(VT_FN + 0x30, real_slot_d);
        let impls: Vec<u32> = [0x3ff0_0000u32, 0xbff0_0000, 0x7fe0_0000]
            .iter()
            .map(|high| object(e, 0x20, &[], &[0x1234_5678, *high]))
            .collect();
        let this = forwarding_object(e, c.word(0) as i32, &impls, 3);
        vec![this, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_hkdataobjectdict_as_half() {
    Diff::new(entry!(
        0x00dc_b430,
        hkdataobjectdict_f::as_half(u32, u32, u32) -> u32
    ))
    .hk()
    .translation_calls_plainly(&[])
    .inputs(&[Input::Of(&[0, 1, 0xffff_ffff])])
    .setup(|e, c| {
        world(e);
        e.register(VT_FN + 0x38, half_slot);
        let impls = implementations(e, &[0x1111_2222, 0x3333_4444, 0x5555_6666]);
        let this = forwarding_object(e, c.word(0) as i32, &impls, 9);
        let out = block(e, 4, &[0xdead_beef]);
        vec![this, out, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_hkdataobjectdict_as_object() {
    Diff::new(entry!(
        0x00dc_b460,
        hkdataobjectdict_f::as_object(u32, u32) -> u32
    ))
    .hk()
    .translation_calls_plainly(&[])
    .inputs(&[Input::Of(&[0, 1, 0xffff_ffff])])
    .setup(|e, c| {
        world(e);
        let impls = implementations(e, &[0x1234_5678, 0x9abc_def0, 0x0f1e_2d3c]);
        let this = forwarding_object(e, c.word(0) as i32, &impls, 11);
        vec![this, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_hkdataobjectdict_assign_ov2() {
    Diff::new(entry!(
        0x00dc_b690,
        hkdataobjectdict_f::assign_ov2(u32, u32, u32)
    ))
    .hk()
    .translation_calls_plainly(&[0x00dc_b5d0])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        world(e);
        let impls = implementations(e, &[0xaa, 0xbb, 0xcc]);
        let this = forwarding_object(e, c.word(0) as i32, &impls, 4);
        vec![this, 0, 0x1234_5678]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_hkdataobjectdict_assign_ov3() {
    Diff::new(entry!(
        0x00dc_b6c0,
        hkdataobjectdict_f::assign_ov3(u32, u32, u32)
    ))
    .hk()
    .translation_calls_plainly(&[0x00dc_b5d0])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        world(e);
        let impls = implementations(e, &[0xaa, 0xbb, 0xcc]);
        let this = forwarding_object(e, c.word(0) as i32, &impls, 6);
        vec![this, 0, 0x2345_6789]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_hkdataobjectdict_assign_ov4() {
    Diff::new(entry!(
        0x00dc_b6f0,
        hkdataobjectdict_f::assign_ov4(u32, u32, u32)
    ))
    .hk()
    .translation_calls_plainly(&[0x00dc_b5d0])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        world(e);
        let impls = implementations(e, &[0xaa, 0xbb, 0xcc]);
        let this = forwarding_object(e, c.word(0) as i32, &impls, 8);
        vec![this, 0, 0x3456_789a]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_hkdataobjectdict_assign_ov6() {
    Diff::new(entry!(
        0x00dc_b760,
        hkdataobjectdict_f::assign_ov6(u32, u32, u32)
    ))
    .hk()
    .translation_calls_plainly(&[0x00dc_b5d0])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        world(e);
        let impls = implementations(e, &[0xaa, 0xbb, 0xcc]);
        let this = forwarding_object(e, c.word(0) as i32, &impls, 10);
        vec![this, 0, 0x4567_89ab]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_hkdataobjectdict_assign_ov10() {
    Diff::new(entry!(
        0x00dc_b820,
        hkdataobjectdict_f::assign_ov10(u32, u32, u32)
    ))
    .hk()
    .translation_calls_plainly(&[0x00dc_b5d0])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        world(e);
        let impls = implementations(e, &[0xaa, 0xbb, 0xcc]);
        let this = forwarding_object(e, c.word(0) as i32, &impls, 12);
        vec![this, 0, 0x5678_9abc]
    })
    .run()
    .assert_same();
}

// ---- The data-object dictionary and struct-array accessors ----

/// Registers every stand-in vtable slot of [`VT_FN`] to [`any_slot`].
fn stand_ins(e: &mut Engine) {
    e.map(LOG, 0x4000);
    for slot in (0..VT_SLOTS).step_by(4) {
        e.register(VT_FN + slot, any_slot);
    }
}

/// An `ArrayOfTuplesImplementation` (0x28 bytes) whose element array is a stand-in answering
/// `word` from its `+4`, with the element array at `+0x20`.
fn tuple_implementation(e: &mut Engine, word: u32) -> u32 {
    stand_ins(e);
    let elements = object(e, 8, &[], &[word]);
    let this = block(e, 0x28, &[0; 10]);
    e.mem.set_u32(this + 0x20, elements);
    this
}

#[test]
fn havok_array_of_tuples_get_type() {
    // The element array's type word, with the array bit set.
    Diff::new(entry!(
        0x00dc_89d0,
        hkdataobjectdict_g::array_of_tuples_get_type(Ptr) -> u32
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 0x20, 0x1234, 0xffff_ffff])])
    .setup(|e, c| vec![tuple_implementation(e, c.word(0))])
    .run()
    .assert_same();
}

#[test]
fn havok_array_of_tuples_get_class() {
    // The element array's class word, passed through.
    Diff::new(entry!(
        0x00dc_89e0,
        hkdataobjectdict_g::array_of_tuples_get_class(Ptr) -> u32
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 0x18, 0x1234, 0xffff_ffff])])
    .setup(|e, c| vec![tuple_implementation(e, c.word(0))])
    .run()
    .assert_same();
}

#[test]
fn havok_array_of_tuples_clear() {
    // The element array's slot 8 is called, whatever it answers.
    Diff::new(entry!(
        0x00dc_89f0,
        hkdataobjectdict_g::array_of_tuples_clear(Ptr)
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 0x1234])])
    .setup(|e, c| vec![tuple_implementation(e, c.word(0))])
    .run()
    .assert_same();
}

#[test]
fn havok_multi_map_clear() {
    // The map's hash mask: one slot, four, or none (0xffffffff wraps to zero slots).
    Diff::new(entry!(
        0x00dc_8fc0,
        hkdataobjectdict_g::multi_map_clear(u32)
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 3, 0xffff_ffff])])
    .setup(|e, c| {
        let table = block(e, 0x20, &[0x1234_5678; 8]);
        let this = block(e, 0x1c, &[0, 0x99, 0, table, 0, c.word(0), 7]);
        vec![this]
    })
    .run()
    .assert_same();
}

/// A `hkDataObjectDict` (0x1c bytes) whose class has one 0x18-byte member record
/// `{name, ..., type}` and whose 0x10-byte value record is also named `name`, holding `value`.
/// The member array has room to spare, so a missing record would grow nothing.
fn object_dict(e: &mut Engine, name: u32, member_type: u32, value: [u32; 2]) -> u32 {
    let class = block(e, 0x40, &[0; 16]);
    let class_members = block(e, 0x18, &[name, 0, 0, 0, member_type, 0]);
    e.mem.set_u32(class + 0x28, class_members);
    e.mem.set_u32(class + 0x2c, 1);
    let records = block(e, 0x20, &[name, 0, value[0], value[1]]);
    block(e, 0x1c, &[0, 0, 0, class, records, 1, 4])
}

#[test]
fn havok_data_object_dict_assign_ov5() {
    // The short (zero, positive, negative, 0x8000, -1), the member name and its type 5.
    Diff::new(entry!(
        0x00dc_9910,
        hkdataobjectdict_g::data_object_dict_assign_ov5(Ptr, u32, i16)
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0, 1, 0x7fff, 0x8000, 0xffff]),
        Input::Of(&[0x1234, 0]),
    ])
    .max_cases(20)
    .setup(|e, c| {
        let this = object_dict(e, c.word(1), 5, [0x1111_2222, 0x3333_4444]);
        vec![this, c.word(1), c.word(0)]
    })
    .translation_calls_plainly(&[0x00dc_9710])
    .run()
    .assert_same();
}

#[test]
fn havok_data_object_dict_as_vec() {
    // The count (zero, one, four, wrapping), the member name, the value words at the record.
    Diff::new(entry!(
        0x00dc_bcd0,
        hkdataobjectdict_g::data_object_dict_as_vec(Ptr, u32, u32) -> u32
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0, 1, 3, 4, 0xffff_ffff]),
        Input::Of(&[0x1234, 0]),
    ])
    .max_cases(20)
    .setup(|e, c| {
        let this = object_dict(e, c.word(1), 5, [0x1111_2222, 0x3333_4444]);
        vec![this, c.word(1), c.word(0)]
    })
    .translation_calls_plainly(&[0x00dc_ba40])
    .run()
    .assert_same();
}

/// A `StructArrayImplementation::Object` (0x14 bytes) whose array has one record named 0 holding
/// `implementation`, at `object_index`. Returns `(this, implementation)`.
fn struct_object(e: &mut Engine, object_index: u32, implementation_word: u32) -> (u32, u32) {
    stand_ins(e);
    let implementation = object(e, 0x10, &[], &[implementation_word]);
    let world = block(e, 0x10, &[0, 0, 0x0bad_0001, 0]);
    let class = block(e, 0x40, &[0; 16]);
    e.mem.set_u32(class + 0xc, world);
    let records = block(e, 0x10, &[0, implementation]);
    let array = block(e, 0x1c, &[0, 0, 0, records, 1, 0, class]);
    let this = block(e, 0x14, &[0, 0, 0, array, object_index]);
    (this, implementation)
}

#[test]
fn havok_struct_array_object_assign() {
    // The object's index (zero and not) and the two value words; the array's type is 0, so the
    // setter stores nothing after asking for it.
    Diff::new(entry!(
        0x00dc_b650,
        hkdataobjectdict_g::struct_array_object_assign(u32, u32, u32)
    ))
    .hk()
    .inputs(&[
        Input::Of(&[1, 7]),
        Input::Of(&[0]),
        Input::Of(&[0x31, 0x32, 0, 0xffff_ffff]),
        Input::Of(&[0x41, 0x42, 0xffff_ffff]),
    ])
    .max_cases(16)
    .setup(|e, c| {
        let (this, _) = struct_object(e, c.word(0), 0);
        let value = block(e, 8, &[c.word(2), c.word(3)]);
        vec![this, 0, value]
    })
    .translation_calls_plainly(&[0x00dc_b5d0, 0x00dc_af70])
    .run()
    .assert_same();
}

#[test]
fn havok_struct_array_object_assign_ov5() {
    // The float (ordinary, signed, NaN, infinity) goes through slot 0x34 quieted.
    Diff::new(entry!(
        0x00dc_b720,
        hkdataobjectdict_g::struct_array_object_assign_ov5(u32, u32, f32)
    ))
    .hk()
    .inputs(&[Input::Of(&[1, 7]), Input::Of(&[0]), Input::F32])
    .max_cases(16)
    .setup(|e, c| {
        let (this, _) = struct_object(e, c.word(0), 0);
        vec![this, 0, bits(c, 2)]
    })
    .translation_calls_plainly(&[0x00dc_b5d0])
    .run()
    .assert_same();
}

#[test]
fn havok_struct_array_object_assign_ov8() {
    // The byte (zero, positive, negative) sign-extends into slot 0x44.
    Diff::new(entry!(
        0x00dc_b7c0,
        hkdataobjectdict_g::struct_array_object_assign_ov8(u32, u32, i8)
    ))
    .hk()
    .inputs(&[
        Input::Of(&[1, 7]),
        Input::Of(&[0]),
        Input::Of(&[0, 0x7f, 0x80, 0xff]),
    ])
    .max_cases(16)
    .setup(|e, c| {
        let (this, _) = struct_object(e, c.word(0), 0);
        vec![this, 0, c.word(2)]
    })
    .translation_calls_plainly(&[0x00dc_b5d0])
    .run()
    .assert_same();
}

#[test]
fn havok_struct_array_object_assign_ov9() {
    // The short (zero, positive, negative) sign-extends into slot 0x44.
    Diff::new(entry!(
        0x00dc_b7f0,
        hkdataobjectdict_g::struct_array_object_assign_ov9(u32, u32, i16)
    ))
    .hk()
    .inputs(&[
        Input::Of(&[1, 7]),
        Input::Of(&[0]),
        Input::Of(&[0, 0x7fff, 0x8000, 0xffff]),
    ])
    .max_cases(16)
    .setup(|e, c| {
        let (this, _) = struct_object(e, c.word(0), 0);
        vec![this, 0, c.word(2)]
    })
    .translation_calls_plainly(&[0x00dc_b5d0])
    .run()
    .assert_same();
}

// ---- Batch 7: the data object dictionary's arrays and accessors ----

/// A tuple view at `+0xc` of an array of tuples whose element array is `elements`; answers
/// `(view, tuples)`.
fn tuple_view(e: &mut Engine, elements: u32) -> (u32, u32) {
    let tuples = object(e, 0x28, &[], &[0; 8]);
    e.mem.set_u32(tuples + 0x20, elements);
    let view = block(e, 0x14, &[0; 5]);
    e.mem.set_u32(view + 0xc, tuples);
    (view, tuples)
}

/// A class dict with `(name, type)` member records (0x18 bytes each), no parent.
fn data_class(e: &mut Engine, members: &[(u32, u32)]) -> u32 {
    let class = block(e, 0x40, &[0; 16]);
    let slots = members.len().max(1) as u32;
    let zeros = vec![0u32; 6 * slots as usize];
    let data = block(e, 0x18 * slots, &zeros);
    for (i, (name, member_type)) in members.iter().enumerate() {
        let record = data + 0x18 * i as u32;
        e.mem.set_u32(record, *name);
        e.mem.set_u32(record + 0x10, *member_type);
    }
    e.mem.set_u32(class + 0x28, data);
    e.mem.set_u32(class + 0x2c, members.len() as u32);
    class
}

/// An `hkDataObjectDict`-shaped object of `class` with `(name, value)` records and `capacity`.
/// The record array starts 8 bytes into its block, so a missing member's index `-1` slot
/// (`records - 8`) is mapped.
fn data_object(e: &mut Engine, class: u32, records: &[(u32, u32)], capacity: u32) -> u32 {
    let object = block(e, 0x1c, &[0; 7]);
    e.mem.set_u32(object + 8, 1);
    e.mem.set_u32(object + 0xc, class);
    let slots = records.len().max(1) as u32;
    let zeros = vec![0u32; 2 + 4 * slots as usize];
    let base = block(e, 8 + 0x10 * slots, &zeros);
    let data = base + 8;
    for (i, (name, value)) in records.iter().enumerate() {
        let record = data + 0x10 * i as u32;
        e.mem.set_u32(record, *name);
        e.mem.set_u32(record + 8, *value);
    }
    e.mem.set_u32(object + 0x10, data);
    e.mem.set_u32(object + 0x14, records.len() as u32);
    e.mem.set_u32(object + 0x18, capacity);
    object
}

/// A struct array over one record `{name, implementation}`; the record array starts 8 bytes
/// into its block, so index `-1` reads `before` at `base + 4`. Its class's world and tracker are
/// made, so the name interns.
fn struct_array_for_find(e: &mut Engine, name: u32, implementation: u32, before: u32) -> u32 {
    let this = block(e, 0x20, &[0; 8]);
    let class = block(e, 0x40, &[0; 16]);
    let world = block(e, 0x0c, &[0; 3]);
    let tracker = block(e, 0x88, &[0; 34]);
    e.mem.set_u32(class + 0xc, world);
    e.mem.set_u32(world + 8, tracker);
    e.mem.set_u32(this + 0x18, class);
    let base = block(e, 0x18, &[0; 6]);
    e.mem.set_u32(base + 4, before);
    let records = base + 8;
    e.mem.set_u32(records, name);
    e.mem.set_u32(records + 4, implementation);
    e.mem.set_u32(this + 0xc, records);
    e.mem.set_u32(this + 0x10, 1);
    this
}

#[test]
fn havok_data_object_dict_view_get_type() {
    Diff::new(entry!(
        0x00dc_6fc0,
        hkdataobjectdict_e::array_of_tuples_view_get_type(Ptr) -> u32
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 0x20, 0xffff_ffff])])
    .setup(|e, c| {
        world(e);
        let (view, tuples) = tuple_view(e, 0);
        e.mem.set_u32(tuples + 4, c.word(0));
        vec![view]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_object_dict_view_clear() {
    Diff::new(entry!(
        0x00dc_6fd0,
        hkdataobjectdict_e::array_of_tuples_view_clear(Ptr)
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 0x1234])])
    .setup(|e, c| {
        world(e);
        let elements = object(e, 0x10, &[], &[c.word(0)]);
        let (view, _) = tuple_view(e, elements);
        vec![view]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_object_dict_get_member_value() {
    Diff::new(entry!(
        0x00dc_9550,
        hkdataobjectdict_e::hk_data_object_dict_get_member_value(Ptr, u32, i32) -> u32
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, c| {
        let object = block(e, 0x1c, &[0x5555_5555; 7]);
        let records = block(e, 0x80, &[0; 32]);
        for i in 0..8u32 {
            e.mem.set_u32(records + i * 0x10, 0x1000 + i);
        }
        e.mem.set_u32(object + 0x10, records);
        let out = block(e, 8, &[0x6666_6666; 2]);
        vec![object, out, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_object_dict_destruct() {
    // The array owns its buffer or not; the class present or null (its count one, so its
    // deleting destructor runs, or two, so it does not).
    Diff::new(entry!(
        0x00dc_96a0,
        hkdataobjectdict_e::hk_data_object_dict_destruct(Ptr)
    ))
    .hk()
    .inputs(&[Input::Flag, Input::Flag, Input::Of(&[1, 2])])
    .setup(|e, c| {
        batch_world(e);
        let dict = block(e, 0x1c, &[0x5555_5555; 7]);
        let data = block(e, 0x20, &[0x7777_7777; 8]);
        e.mem.set_u32(dict + 0x10, data);
        e.mem.set_u32(dict + 0x14, 0);
        e.mem
            .set_u32(dict + 0x18, if c.word(0) != 0 { 2 } else { 0x8000_0000 });
        let class = if c.word(1) != 0 {
            let class = object(e, 0x10, &[], &[0]);
            e.mem.set_u32(class + 8, c.word(2));
            class
        } else {
            0
        };
        e.mem.set_u32(dict + 0xc, class);
        vec![dict]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_object_dict_assign_ov4() {
    // The member record present or not (the record array has room, so no growth); the float.
    Diff::new(entry!(
        0x00dc_98d0,
        hkdataobjectdict_e::hk_data_object_dict_assign_ov4(Ptr, u32, f32)
    ))
    .hk()
    .translation_calls_plainly(&[0x00dc_9710])
    .inputs(&[Input::Flag, Input::F32])
    .setup(|e, c| {
        batch_world(e);
        let class = data_class(e, &[(0xa0, 3)]);
        let records: &[(u32, u32)] = if c.word(0) != 0 { &[(0xa0, 0)] } else { &[] };
        let object = data_object(e, class, records, 1);
        vec![object, 0xa0, c.f32(1).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_vec_array_construct() {
    Diff::new(entry!(
        0x00dc_9a50,
        hkdataobjectdict_e::vec_array_implementation_construct(u32, i32) -> u32
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 4, 0xc, 0x10, u32::MAX])])
    .setup(|e, c| {
        let this = block(e, 0x20, &[0x5555_5555; 8]);
        e.mem.set_u32(this + 8, c.word(0));
        vec![this, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_pointer_array_set_object() {
    // The new object present or null; the old element's count one (freed), two, or zero.
    Diff::new(entry!(
        0x00dc_a090,
        hkdataobjectdict_e::pointer_array_implementation_set_object(u32, i32, u32)
    ))
    .hk()
    .inputs(&[Input::Flag, Input::Of(&[1, 2, 0])])
    .setup(|e, c| {
        world(e);
        let this = block(e, 0x20, &[0x5555_5555; 8]);
        let data = block(e, 8, &[0; 2]);
        let old = object(e, 0x10, &[], &[0]);
        e.mem.set_u32(old + 8, c.word(1));
        let fresh = if c.word(0) != 0 {
            object(e, 0x10, &[], &[0])
        } else {
            0
        };
        e.mem.set_u32(data, old);
        e.mem.set_u32(this + 0xc, data);
        vec![this, 0, fresh]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_int_array_construct() {
    Diff::new(entry!(
        0x00dc_a260,
        hkdataobjectdict_e::int_array_implementation_construct(u32) -> u32
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        let this = block(e, 0x20, &[0x5555_5555; 8]);
        e.mem.set_u32(this + 4, 0xaaaa_aaaa);
        e.mem.set_u32(this + 8, c.word(0));
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_real_array_construct() {
    Diff::new(entry!(
        0x00dc_a5a0,
        hkdataobjectdict_e::real_array_implementation_construct(u32) -> u32
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        let this = block(e, 0x20, &[0x5555_5555; 8]);
        e.mem.set_u32(this + 4, 0xaaaa_aaaa);
        e.mem.set_u32(this + 8, c.word(0));
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_cstring_array_construct() {
    Diff::new(entry!(
        0x00dc_a650,
        hkdataobjectdict_e::cstring_array_implementation_construct(u32) -> u32
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        let this = block(e, 0x20, &[0x5555_5555; 8]);
        e.mem.set_u32(this + 4, 0xaaaa_aaaa);
        e.mem.set_u32(this + 8, c.word(0));
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_struct_array_object_as_string() {
    // The record found (name 0) or not (found -1 reads the word before the records).
    Diff::new(entry!(
        0x00dc_b370,
        hkdataobjectdict_e::struct_array_object_as_string(u32, u32) -> u32
    ))
    .hk()
    .translation_calls_plainly(&[])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        world(e);
        let found = object(e, 0x10, &[], &[0x1234]);
        let missing = object(e, 0x10, &[], &[0x5678]);
        let name = if c.word(0) != 0 { 0 } else { 0x1234 };
        let array = struct_array_for_find(e, name, found, missing);
        let this = struct_object_at(e, array, 0);
        vec![this, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_struct_array_object_as_array() {
    Diff::new(entry!(
        0x00dc_b3a0,
        hkdataobjectdict_e::struct_array_object_as_array(u32, u32) -> u32
    ))
    .hk()
    .translation_calls_plainly(&[])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        world(e);
        let found = object(e, 0x10, &[], &[0x1234]);
        let missing = object(e, 0x10, &[], &[0x5678]);
        let name = if c.word(0) != 0 { 0 } else { 0x1234 };
        let array = struct_array_for_find(e, name, found, missing);
        let this = struct_object_at(e, array, 0);
        vec![this, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_struct_array_swizzle_object_member() {
    // The record found (name 0) or not (found -1 reads the word before the records).
    Diff::new(entry!(
        0x00dc_b490,
        hkdataobjectdict_e::struct_array_implementation_swizzle_object_member(u32, u32) -> u32
    ))
    .hk()
    .translation_calls_plainly(&[])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let name = if c.word(0) != 0 { 0 } else { 0x1234 };
        let this = struct_array_for_find(e, name, 0xaa00, 0xbb00);
        vec![this, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_object_dict_as_string() {
    // The member record present or not (a missing one's index -1 slot is mapped).
    Diff::new(entry!(
        0x00dc_bc20,
        hkdataobjectdict_e::hk_data_object_dict_as_string(Ptr, u32) -> u32
    ))
    .hk()
    .translation_calls_plainly(&[0x00dc_ba40])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let present = c.word(0) != 0;
        let class = data_class(e, if present { &[(0xa0, 8)] } else { &[] });
        let records: &[(u32, u32)] = if present { &[(0xa0, 0xa77a)] } else { &[] };
        let object = data_object(e, class, records, 1);
        vec![object, 0xa0]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_object_dict_as_object() {
    Diff::new(entry!(
        0x00dc_bca0,
        hkdataobjectdict_e::hk_data_object_dict_as_object(Ptr, u32) -> u32
    ))
    .hk()
    .translation_calls_plainly(&[0x00dc_ba40])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let present = c.word(0) != 0;
        let class = data_class(e, if present { &[(0xa0, 8)] } else { &[] });
        let records: &[(u32, u32)] = if present { &[(0xa0, 0xa77a)] } else { &[] };
        let object = data_object(e, class, records, 1);
        vec![object, 0xa0]
    })
    .run()
    .assert_same();
}
// ---- Batch 7: the data object dictionary's arrays and accessors ----

/// The empty slot word of an `hkCachedHashMap` (`hkStringMapOperations::EMPTY`).
const MAP_EMPTY: u32 = 0xffff_ffff;

/// An empty `hkCachedHashMap` at `at` (0x10 bytes): a table of one empty hash slot and `m_hashMod`
/// 0, so a lookup ends at the first slot and answers `hashMod + 1`.
fn empty_string_map(e: &mut Engine, at: u32) {
    let slots = e.mem.alloc(0xc);
    e.mem.set_u32(slots, MAP_EMPTY);
    e.mem.set_u32(at, slots);
    e.mem.set_u32(at + 4, 0);
    e.mem.set_u32(at + 8, 0);
}

/// The string map's hash of the C string at `address`: each byte (signed) added to 31 times the
/// running hash.
fn string_hash(e: &Engine, address: u32) -> u32 {
    let mut hash = 0u32;
    let mut at = address;
    loop {
        let byte = e.mem.u8(at);
        if byte == 0 {
            break;
        }
        hash = (byte as i8 as i32 as u32).wrapping_add(hash.wrapping_mul(31));
        at = at.wrapping_add(1);
    }
    hash
}

/// A string map at `at` holding one entry, `key` -> `value`, in eight slots (the three parallel
/// tables of hashes, keys and values).
fn filled_string_map(e: &mut Engine, at: u32, key: u32, value: u32) {
    const SLOTS: u32 = 8;
    let table = e.mem.alloc(SLOTS * 12);
    for k in 0..SLOTS * 3 {
        e.mem.set_u32(table + 4 * k, MAP_EMPTY);
    }
    let hash = string_hash(e, key) & 0x7fff_ffff;
    let slot = hash & (SLOTS - 1);
    e.mem.set_u32(table + 4 * slot, hash);
    e.mem.set_u32(table + 4 * (SLOTS + slot), key);
    e.mem.set_u32(table + 4 * (2 * SLOTS + slot), value);
    e.mem.set_u32(at, table);
    e.mem.set_u32(at + 4, 1);
    e.mem.set_u32(at + 8, SLOTS - 1);
}

#[test]
fn havok_array_of_tuples_as_array() {
    // The tuple size; the index.
    Diff::new(entry!(0x00dc_8a60, hkdataobjectdict_d::as_array(Ptr, i32) -> u32))
        .hk()
        .inputs(&[
            Input::Of(&[0, 1, 4, 0x10, 0x7fff_ffff]),
            Input::Of(&[0, 1, 0xffff_ffff, 3, 0x7fff_ffff]),
        ])
        .setup(|e, c| {
            batch_world(e);
            let object = block(e, 0x40, &[0; 0x10]);
            e.mem.set_i32(object + 0x24, c.word(0) as i32);
            vec![object, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_vec_array_get_type() {
    // The stride: each mapped code and others.
    Diff::new(entry!(0x00dc_9a80, hkdataobjectdict_d::vec_get_type(u32) -> u32))
        .hk()
        .inputs(&[Input::Of(&[0, 4, 0xc, 0x10, 8, 0xffff_ffff])])
        .setup(|e, c| {
            batch_world(e);
            let object = block(e, 0x40, &[0; 0x10]);
            e.mem.set_u32(object + 0x18, c.word(0));
            vec![object]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_vec_array_get_size() {
    // The element count; the stride, 0 and -1 with i32::MIN among the divide faults.
    Diff::new(entry!(0x00dc_9b00, hkdataobjectdict_d::vec_get_size(u32) -> i32))
        .hk()
        .expect_stops(|c| c.word(1) == 0 || (c.word(0) == 0x8000_0000 && c.word(1) == 0xffff_ffff))
        .inputs(&[
            Input::Of(&[0, 1, 0x10, 0x8000_0000, 0xffff_ffff]),
            Input::Of(&[1, 2, 4, 0, 0xffff_ffff]),
        ])
        .setup(|e, c| {
            batch_world(e);
            let object = block(e, 0x40, &[0; 0x10]);
            e.mem.set_i32(object + 0x10, c.word(0) as i32);
            e.mem.set_i32(object + 0x18, c.word(1) as i32);
            vec![object]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_byte_array_construct() {
    Diff::new(entry!(
        0x00dc_a1c0,
        hkdataobjectdict_d::byte_array_construct(u32) -> u32
    ))
    .hk()
    .inputs(&[Input::Word])
    .setup(|e, _c| {
        batch_world(e);
        let object = block(e, 0x40, &[0x5555_5555; 0x10]);
        vec![object]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_set_class_version() {
    // The (unread) this; the class handle; the version.
    Diff::new(entry!(
        0x00dc_72e0,
        hkdataobjectdict_d::set_class_version(Ptr, u32, i32)
    ))
    .hk()
    .inputs(&[
        Input::Word,
        Input::Word,
        Input::Of(&[0, 1, 0xffff_ffff, 0x7fff_ffff]),
    ])
    .setup(|e, c| {
        batch_world(e);
        let class = block(e, 0x40, &[0x5a5a_5a5a; 0x10]);
        let handle = block(e, 4, &[class]);
        vec![c.word(0), handle, c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_find_objects_by_exact_class() {
    // The this; the class name, null or a string; the out array.
    Diff::new(entry!(
        0x00dc_73a0,
        hkdataobjectdict_d::find_objects_by_exact_class(Ptr, u32, u32)
    ))
    .hk()
    .translation_calls_plainly(&[0x00dc_92d0])
    .inputs(&[Input::Word, Input::Word, Input::Of(&[0, 1])])
    .setup(|e, c| {
        batch_world(e);
        let world = block(e, 0x10, &[0; 4]);
        let tracker = block(e, 0x88, &[0; 0x22]);
        let out = block(e, 8, &[0x3333_3333; 2]);
        let name = block(e, 8, &[0x41, 0]);
        e.mem.set_u32(world + 8, tracker);
        empty_string_map(e, tracker);
        vec![world, if c.word(2) == 0 { 0 } else { name }, out]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_find_objects_by_base_class() {
    // The this; the class name, null or a string; the out array.
    Diff::new(entry!(
        0x00dc_73c0,
        hkdataobjectdict_d::find_objects_by_base_class(Ptr, u32, u32)
    ))
    .hk()
    .translation_calls_plainly(&[0x00dc_92d0])
    .inputs(&[Input::Word, Input::Word, Input::Of(&[0, 1])])
    .setup(|e, c| {
        batch_world(e);
        let world = block(e, 0x10, &[0; 4]);
        let tracker = block(e, 0x88, &[0; 0x22]);
        let out = block(e, 8, &[0x3333_3333; 2]);
        let name = block(e, 8, &[0x41, 0]);
        e.mem.set_u32(world + 8, tracker);
        empty_string_map(e, tracker);
        vec![world, if c.word(2) == 0 { 0 } else { name }, out]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_object_dict_intern() {
    // The this; the out word; null name or one already in the interned-name map.
    Diff::new(entry!(0x00dc_9570, hkdataobjectdict_d::intern(Ptr, u32, u32) -> u32))
        .hk()
        .inputs(&[Input::Word, Input::Word, Input::Of(&[0, 1])])
        .setup(|e, c| {
            batch_world(e);
            let class = block(e, 0x40, &[0x1111_1111; 0x10]);
            let world = block(e, 0x10, &[0; 4]);
            let tracker = block(e, 0x88, &[0; 0x22]);
            let out = block(e, 8, &[0x2222_2222; 2]);
            let name = block(e, 8, &[0x41, 0]);
            e.mem.set_u32(class + 0xc, world);
            e.mem.set_u32(world + 8, tracker);
            if c.word(2) == 0 {
                empty_string_map(e, tracker + 0x4c);
                vec![class, out, 0]
            } else {
                filled_string_map(e, tracker + 0x4c, name, 0x1234_5678);
                vec![class, out, name]
            }
        })
        .run()
        .assert_same();
}

#[test]
fn havok_class_dict_get_num_members() {
    // The chain's length: none, one, two, three parents.
    Diff::new(entry!(
        0x00dc_ad80,
        hkdataobjectdict_d::get_num_members(Ptr) -> i32
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        batch_world(e);
        let mut chain = Vec::new();
        for k in 0..4u32 {
            let class = block(e, 0x40, &[0; 0x10]);
            let count = (k as i32).wrapping_mul(0x1111_1111).wrapping_add(1);
            e.mem.set_i32(class + 0x2c, count);
            chain.push(class);
        }
        let depth = (c.word(0) as usize) % 4;
        for k in 0..depth {
            e.mem.set_u32(chain[k] + 0x18, chain[k + 1]);
        }
        vec![chain[0]]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_data_object_dict_as_real() {
    // The this; the name; the stored float's bits; a class that has the member or none.
    Diff::new(entry!(0x00dc_bd10, hkdataobjectdict_d::as_real(Ptr, u32) -> f64))
        .hk()
        .translation_calls_plainly(&[0x00dc_ba40])
        .inputs(&[
            Input::Word,
            Input::Word,
            Input::Of(&[0, 0x3f80_0000, 0x7fc0_0001, 0x8000_0000, 0x4120_0000]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, c| {
            batch_world(e);
            let base = block(e, 0x60, &[0; 0x18]);
            let object = block(e, 0x40, &[0; 0x10]);
            let name = block(e, 8, &[0x42, 0]);
            // The value slot is `(index << 4) + members + 8`: for index 0 at base + 0x18, for the
            // missing record's -1 at base + 8.
            let members = base + 0x10;
            e.mem.set_u32(base + 8, 0x1111_1111);
            e.mem.set_u32(base + 0x18, c.word(2));
            e.mem.set_u32(object + 0x10, members);
            e.mem.set_u32(object + 0x14, 1);
            e.mem.set_u32(members, name);
            if c.word(3) == 0 {
                e.mem.set_u32(object + 0xc, 0);
            } else {
                let class = block(e, 0x40, &[0; 0x10]);
                let records = block(e, 0x40, &[0; 0x10]);
                e.mem.set_u32(class + 0x28, records);
                e.mem.set_u32(class + 0x2c, 1);
                e.mem.set_u32(records, name);
                e.mem.set_u32(object + 0xc, class);
            }
            vec![object, name]
        })
        .run()
        .assert_same();
}

/// Counts for the int array setters: negative, zero, one, two and three.
const SET_ALL_COUNTS: &[u32] = &[0xffff_ffff, 0, 1, 2, 3];
/// Capacity words for the int array setters: not owning, empty owning, room for three.
const SET_ALL_CAPACITY: &[u32] = &[0x8000_0000, 0, 8];

/// What the four int array setters share: the this, the source, the count and the capacity word.
fn set_all_steps(d: Diff) -> Diff {
    d.hk()
        .inputs(&[
            Input::Word,
            Input::Word,
            Input::Of(SET_ALL_COUNTS),
            Input::Of(SET_ALL_CAPACITY),
        ])
        .setup(|e, c| {
            batch_world(e);
            let object = block(e, 0x40, &[0x4444_4444; 0x10]);
            let data = e.mem.alloc(0x100);
            let source = block(
                e,
                0x40,
                &[
                    0x1122_3344,
                    0x5566_7788,
                    0x99aa_bbcc,
                    0xddee_ff00,
                    0x0f1e_2d3c,
                    0x4b5a_6978,
                    0x8796_a5b4,
                    0xc3d2_e1f0,
                    0x1357_9bdf,
                    0x2468_ace0,
                    0xdead_beef,
                    0xcafe_babe,
                    0x0102_0304,
                    0x0506_0708,
                    0x090a_0b0c,
                    0x0d0e_0f10,
                ],
            );
            e.mem.set_u32(object + 0xc, data);
            e.mem.set_u32(object + 0x10, 0);
            e.mem.set_u32(object + 0x14, c.word(3));
            vec![object, source, c.word(2)]
        })
}

#[test]
fn havok_int_array_set_all_ov4() {
    Diff::new(entry!(
        0x00dc_a420,
        hkdataobjectdict_d::int_array_set_all_ov4(u32, u32, i32)
    ))
    .with(set_all_steps)
    .run()
    .assert_same();
}

#[test]
fn havok_int_array_set_all_ov5() {
    Diff::new(entry!(
        0x00dc_a480,
        hkdataobjectdict_d::int_array_set_all_ov5(u32, u32, i32)
    ))
    .with(set_all_steps)
    .run()
    .assert_same();
}

#[test]
fn havok_int_array_set_all_ov6() {
    Diff::new(entry!(
        0x00dc_a4e0,
        hkdataobjectdict_d::int_array_set_all_ov6(u32, u32, i32)
    ))
    .with(set_all_steps)
    .run()
    .assert_same();
}

#[test]
fn havok_int_array_set_all_ov7() {
    Diff::new(entry!(
        0x00dc_a540,
        hkdataobjectdict_d::int_array_set_all_ov7(u32, u32, i32)
    ))
    .with(set_all_steps)
    .run()
    .assert_same();
}

#[test]
fn havok_cast_object() {
    // The this; the new class (unused while the object's class is null).
    Diff::new(entry!(
        0x00dc_7dc0,
        hkdataobjectdict_d::cast_object(Ptr, u32, u32)
    ))
    .hk()
    .translation_calls_plainly(&[0x00dc_ab50])
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, c| {
        batch_world(e);
        let world = block(e, 0x10, &[0; 4]);
        let tracker = block(e, 0x88, &[0; 0x22]);
        // A stand-in whose class slot (8) answers the word at +4, here 0.
        let object = object(e, 0x10, &[], &[0]);
        let first = block(e, 8, &[object, 0]);
        let second = block(e, 8, &[c.word(0), 0]);
        e.mem.set_u32(world + 8, tracker);
        vec![world, first, second]
    })
    .run()
    .assert_same();
}
// ---- Batch 7: the data object dictionary's pieces ----

/// The tuple view's first index, added to the element index.
const TUPLE_FIRST: &[u32] = &[0, 1, 3, 0x7fff_ffff, 0xffff_ffff];

#[test]
fn havok_array_of_tuples_view_as_vec() {
    Diff::new(entry!(
        0x00dc_7070,
        hkdataobjectdict_h::array_of_tuples_view_as_vec(Ptr, i32) -> u32
    ))
    .hk()
    .inputs(&[Input::Of(TUPLE_FIRST), Input::Word])
    .setup(|e, c| {
        world(e);
        let elements = object(e, 0x10, &[], &[0x1234_5678]);
        let tuples = block(e, 0x28, &[0; 10]);
        e.mem.set_u32(tuples + 0x20, elements);
        let view = block(e, 0x14, &[0; 5]);
        e.mem.set_u32(view + 0xc, tuples);
        e.mem.set_i32(view + 0x10, c.word(0) as i32);
        vec![view, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_array_of_tuples_view_as_string() {
    Diff::new(entry!(
        0x00dc_70c0,
        hkdataobjectdict_h::array_of_tuples_view_as_string(Ptr, i32) -> u32
    ))
    .hk()
    .inputs(&[Input::Of(TUPLE_FIRST), Input::Word])
    .setup(|e, c| {
        world(e);
        let elements = object(e, 0x10, &[], &[0x8765_4321]);
        let tuples = block(e, 0x28, &[0; 10]);
        e.mem.set_u32(tuples + 0x20, elements);
        let view = block(e, 0x14, &[0; 5]);
        e.mem.set_u32(view + 0xc, tuples);
        e.mem.set_i32(view + 0x10, c.word(0) as i32);
        vec![view, c.word(1)]
    })
    .run()
    .assert_same();
}

/// The pointer map's lookup, as the multi-map's index map reaches it: answers a word made from
/// both arguments, so a wrong index map or key shows in the call's words and result.
fn map_get_default(_e: &mut Engine, a: &[u32]) -> Ret {
    ret(a[0].wrapping_add(a[1].wrapping_mul(3)))
}

#[test]
fn havok_fn_00dc8e30() {
    Diff::new(entry!(
        0x00dc_8e30,
        hkdataobjectdict_h::fn_00dc8e30(u32, u32) -> i32
    ))
    .hk()
    .inputs(&[Input::Word])
    .setup(|e, c| {
        let this = block(e, 0x40, &[0x1111_2222; 16]);
        e.register(0x00cb_1930, map_get_default);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

/// The string map's lookup: the name itself when it is odd, a miss (0) when it is even.
fn string_get_default(_e: &mut Engine, a: &[u32]) -> Ret {
    ret(if a[1] & 1 != 0 { a[1] } else { 0 })
}

fn string_dup(_e: &mut Engine, a: &[u32]) -> Ret {
    ret(a[0].wrapping_add(0x1000))
}

fn string_insert(_e: &mut Engine, _a: &[u32]) -> Ret {
    Ret::default()
}

/// The names tried: null, a hit (odd), misses (even).
const ACCESS_NAMES: &[u32] = &[0, 2, 3, 0x100];

#[test]
fn havok_hk_data_object_dict_access_by_name() {
    Diff::new(entry!(
        0x00dc_9640,
        hkdataobjectdict_h::hk_data_object_dict_access_by_name(Ptr, u32, u32) -> u32
    ))
    .hk()
    .inputs(&[Input::Of(ACCESS_NAMES)])
    .setup(|e, c| {
        let world_object = e.mem.alloc(0xc);
        let tracker = e.mem.alloc(0x88);
        e.mem.set_u32(world_object + 8, tracker);
        let class = e.mem.alloc(0x40);
        e.mem.set_u32(class + 0xc, world_object);
        let this = e.mem.alloc(0x1c);
        e.mem.set_u32(this + 0xc, class);
        let out = e.mem.alloc(8);
        e.mem.set_u32(out, 0xdead_beef);
        e.mem.set_u32(out + 4, 0xfeed_face);
        e.register(0x00d8_7800, string_get_default);
        e.register(0x00cb_1410, string_dup);
        e.register(0x00d8_74d0, string_insert);
        vec![this, out, c.word(0)]
    })
    .run()
    .assert_same();
}

/// A class dict (0x40 bytes) whose member records are `{name, type at +0x10}`.
fn dict_class(e: &mut Engine, members: &[(u32, u32)]) -> u32 {
    let class = e.mem.alloc(0x40);
    let records = e.mem.alloc((members.len() as u32).max(1) * 0x18);
    for (i, (name, member_type)) in members.iter().enumerate() {
        let record = records + 0x18 * i as u32;
        e.mem.set_u32(record, *name);
        e.mem.set_u32(record + 0x10, *member_type);
    }
    e.mem.set_u32(class + 0x28, records);
    e.mem.set_u32(class + 0x2c, members.len() as u32);
    class
}

/// An object dict (0x1c bytes) over `records` (four words each), `size` of them used and
/// `capacity` elements owned.
fn dict_object(e: &mut Engine, class: u32, records: &[u32], size: u32, capacity: u32) -> u32 {
    let data = e.mem.alloc(0x40);
    words(e, data, records);
    let dict = e.mem.alloc(0x1c);
    e.mem.set_u32(dict + 0xc, class);
    e.mem.set_u32(dict + 0x10, data);
    e.mem.set_u32(dict + 0x14, size);
    e.mem.set_u32(dict + 0x18, capacity);
    dict
}

/// The names tried: an existing record and a missing one.
const ASSIGN_NAMES: &[u32] = &[0x2222, 0x3333];
/// A null object and one with a reference count.
const ASSIGN_OBJECTS: &[u32] = &[0, 1];

#[test]
fn havok_hk_data_object_dict_assign() {
    Diff::new(entry!(
        0x00dc_97f0,
        hkdataobjectdict_h::hk_data_object_dict_assign(Ptr, u32, u32)
    ))
    .hk()
    .translation_calls_plainly(&[0x00dc_9710])
    .inputs(&[Input::Of(ASSIGN_NAMES), Input::Of(ASSIGN_OBJECTS)])
    .setup(|e, c| {
        batch_world(e);
        let class = dict_class(e, &[(0x2222, 0)]);
        let dict = dict_object(e, class, &[0x2222, 0, 0xaaaa_bbbb, 0xcccc_dddd], 1, 4);
        let object = if c.word(1) == 0 {
            0
        } else {
            let object = e.mem.alloc(0x10);
            e.mem.set_u32(object + 8, 5);
            object
        };
        vec![dict, c.word(0), object]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_pointer_array_implementation_construct() {
    Diff::new(entry!(
        0x00dc_a040,
        hkdataobjectdict_h::pointer_array_implementation_construct(u32, u32) -> u32
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        let class = if c.word(0) == 0 {
            0
        } else {
            block(e, 0x10, &[0xaaaa_bbbb, 0, 0xcccc_dddd, 0])
        };
        let object = block(e, 0x20, &[0x5555_5555; 8]);
        vec![object, class]
    })
    .run()
    .assert_same();
}

/// The counts tried; the second word says whether the array has room (0: none).
const SET_ALL_COUNTS_H: &[u32] = &[0, 1, 2, 4, 8];

#[test]
fn havok_byte_array_implementation_set_all() {
    Diff::new(entry!(
        0x00dc_a210,
        hkdataobjectdict_h::byte_array_implementation_set_all(u32, u32, i32)
    ))
    .hk()
    .inputs(&[Input::Of(SET_ALL_COUNTS_H), Input::Of(&[0, 1])])
    .setup(|e, c| {
        batch_world(e);
        let data = e.mem.alloc(0x40);
        let source = e.mem.alloc(0x40);
        for i in 0..0x40u32 {
            e.mem.set_u8(source + i, (i.wrapping_mul(7) + 3) as u8);
            e.mem.set_u8(data + i, 0xa5);
        }
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 0xc, data);
        e.mem
            .set_u32(this + 0x14, if c.word(1) == 0 { 0 } else { 0x40 });
        vec![this, source, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_real_array_implementation_set_all() {
    Diff::new(entry!(
        0x00dc_a5f0,
        hkdataobjectdict_h::real_array_implementation_set_all(u32, u32, i32)
    ))
    .hk()
    .inputs(&[Input::Of(SET_ALL_COUNTS_H), Input::Of(&[0, 1])])
    .setup(|e, c| {
        batch_world(e);
        let data = e.mem.alloc(0x40);
        let source = e.mem.alloc(0x40);
        for i in 0..0x10u32 {
            e.mem
                .set_u32(source + 4 * i, 0x3f80_0000u32.wrapping_add(i));
            e.mem.set_u32(data + 4 * i, 0xdead_beef);
        }
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 0xc, data);
        e.mem
            .set_u32(this + 0x14, if c.word(1) == 0 { 0 } else { 0x10 });
        vec![this, source, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_struct_array_object_get_member_value() {
    Diff::new(entry!(
        0x00dc_b1a0,
        hkdataobjectdict_h::struct_array_object_get_member_value(u32, u32, i32) -> u32
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 3, 7])])
    .setup(|e, c| {
        let records = e.mem.alloc(0x40);
        words(
            e,
            records,
            &[0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18],
        );
        let array = e.mem.alloc(0x10);
        e.mem.set_u32(array + 0xc, records);
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this + 0xc, array);
        let out = e.mem.alloc(8);
        e.mem.set_u32(out, 0xdead_beef);
        e.mem.set_u32(out + 4, 0xfeed_face);
        vec![this, out, c.word(0)]
    })
    .run()
    .assert_same();
}

/// The member's type; whether a matching value record exists.
const AS_INT_TYPES: &[u32] = &[1, 2, 3, 8];

#[test]
fn havok_hk_data_object_dict_as_int() {
    Diff::new(entry!(
        0x00dc_bc50,
        hkdataobjectdict_h::hk_data_object_dict_as_int(Ptr, u32) -> u64
    ))
    .hk()
    .translation_calls_plainly(&[0x00dc_ba40])
    .inputs(&[Input::Of(AS_INT_TYPES), Input::Of(&[0, 1])])
    .setup(|e, c| {
        batch_world(e);
        let class = dict_class(e, &[(0x2222, c.word(0))]);
        let dict = dict_object(
            e,
            class,
            &[0x2222, 0, 0x1234_5678, 0x9abc_def0],
            c.word(1),
            4,
        );
        vec![dict, 0x2222]
    })
    .run()
    .assert_same();
}

// ---- Batch 8: the data object dictionary's remaining pieces ----

/// Counts tried by the tuple view's `setAll` overloads: none, a negative one, and a few.
const DICT_L_COUNTS: &[u32] = &[0, 1, 3, 0xffff_ffff];

#[test]
fn havok_array_of_tuples_view_set_all() {
    Diff::new(entry!(
        0x00dc_6ff0,
        hkdataobjectdict_l::array_of_tuples_view_set_all(Ptr, u32, i32)
    ))
    .hk()
    .inputs(&[Input::Of(DICT_L_COUNTS), Input::Of(TUPLE_FIRST)])
    .setup(|e, c| {
        world(e);
        let elements = object(e, 0x10, &[], &[0]);
        let tuples = block(e, 0x28, &[0; 10]);
        e.mem.set_u32(tuples + 0x20, elements);
        let view = block(e, 0x14, &[0; 5]);
        e.mem.set_u32(view + 0xc, tuples);
        e.mem.set_i32(view + 0x10, c.word(1) as i32);
        let values = e.mem.alloc(0x10);
        for i in 0..0x10u32 {
            e.mem.set_u8(values + i, (i.wrapping_mul(5) + 1) as u8);
        }
        vec![view, values, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_array_of_tuples_view_set_all_ov2() {
    Diff::new(entry!(
        0x00dc_7030,
        hkdataobjectdict_l::array_of_tuples_view_set_all_ov2(Ptr, u32, i32)
    ))
    .hk()
    .inputs(&[Input::Of(DICT_L_COUNTS), Input::Of(TUPLE_FIRST)])
    .setup(|e, c| {
        world(e);
        let elements = object(e, 0x10, &[], &[0]);
        let tuples = block(e, 0x28, &[0; 10]);
        e.mem.set_u32(tuples + 0x20, elements);
        let view = block(e, 0x14, &[0; 5]);
        e.mem.set_u32(view + 0xc, tuples);
        e.mem.set_i32(view + 0x10, c.word(1) as i32);
        let values = block(
            e,
            0x10,
            &[NAN, ONE, SIGN, HALF, 0x7f80_0001, 0x0000_0001, 0xbf80_0000],
        );
        vec![view, values, c.word(0)]
    })
    .run()
    .assert_same();
}

/// The member names tried: two in the class, one in its parent, and a miss.
const DICT_L_MEMBER_NAMES: &[u32] = &[0x11, 0x22, 0x33, 0x44];

#[test]
fn havok_hk_data_class_dict_get_member_info_by_name() {
    Diff::new(entry!(
        0x00dc_8e50,
        hkdataobjectdict_l::hk_data_class_dict_get_member_info_by_name(Ptr, u32) -> u32
    ))
    .hk()
    .inputs(&[Input::Of(DICT_L_MEMBER_NAMES), Input::Of(&[0, 1])])
    .setup(|e, c| {
        let parent = e.mem.alloc(0x40);
        let parent_records = e.mem.alloc(0x18);
        e.mem.set_u32(parent_records, 0x33);
        e.mem.set_u32(parent + 0x28, parent_records);
        e.mem.set_u32(parent + 0x2c, 1);
        let child = e.mem.alloc(0x40);
        let records = e.mem.alloc(0x30);
        e.mem.set_u32(records, 0x11);
        e.mem.set_u32(records + 0x18, 0x22);
        e.mem.set_u32(child + 0x28, records);
        e.mem.set_u32(child + 0x2c, 2);
        e.mem.set_u32(child + 0x18, parent);
        if c.word(1) == 1 {
            vec![0, c.word(0)]
        } else {
            vec![child, c.word(0)]
        }
    })
    .run()
    .assert_same();
}

/// The multi-map's index lookup: an odd key gives a small entry index, an even one a miss.
fn dict_l_index_map(_e: &mut Engine, a: &[u32]) -> Ret {
    ret(if a[1] & 1 != 0 {
        (a[1] >> 1) & 3
    } else {
        0xffff_ffff
    })
}

/// The index map's `findKey`: the head sits in the table's first slot.
fn dict_l_find_key(_e: &mut Engine, _a: &[u32]) -> Ret {
    ret(0)
}

/// The keys tried: one per entry of the chain, and a miss.
const DICT_L_KEYS: &[u32] = &[1, 3, 5, 7, 2];
/// The values tried: each entry's value and a miss.
const DICT_L_VALUES: &[u32] = &[0x10, 0x20, 0x30, 0x40, 0x99];
/// The index map's head for the chain's last entry: itself, its predecessor, and the first entry.
const DICT_L_HEADS: &[u32] = &[3, 2, 0];

#[test]
fn havok_fn_00dc8fe0() {
    Diff::new(entry!(
        0x00dc_8fe0,
        hkdataobjectdict_l::fn_00dc8fe0(u32, u32, u32)
    ))
    .hk()
    .inputs(&[
        Input::Of(DICT_L_KEYS),
        Input::Of(DICT_L_VALUES),
        Input::Of(DICT_L_HEADS),
    ])
    .setup(|e, c| {
        let this = e.mem.alloc(0x40);
        let entries = e.mem.alloc(0x40);
        words(e, entries, &[0x10, 1, 0x20, 2, 0x30, 3, 0x40, 0xffff_ffff]);
        e.mem.set_u32(this, entries);
        let table = e.mem.alloc(0x10);
        e.mem.set_u32(this + 0xc, table);
        e.mem.set_u32(table + 4, c.word(2));
        e.mem.set_u32(this + 0x18, 0x99);
        let value = e.mem.alloc(4);
        e.mem.set_u32(value, c.word(1));
        e.register(0x00cb_1930, dict_l_index_map);
        e.register(0x00cb_18f0, dict_l_find_key);
        vec![this, c.word(0), value]
    })
    .run()
    .assert_same();
}

/// The names tried: null, a miss, and two hits (odd names survive interning).
const DICT_L_NAMES: &[u32] = &[0, 2, 3, 0x101];

/// A class dict whose `+0xc` world's tracker is `tracker`, with member records `names`.
fn dict_l_class_with_world(e: &mut Engine, tracker: u32, names: &[u32]) -> u32 {
    let world = e.mem.alloc(0xc);
    e.mem.set_u32(world + 8, tracker);
    let class = e.mem.alloc(0x40);
    e.mem.set_u32(class + 0xc, world);
    let records = e.mem.alloc((names.len() as u32).max(1) * 0x18);
    for (i, name) in names.iter().enumerate() {
        e.mem.set_u32(records + 0x18 * i as u32, *name);
    }
    e.mem.set_u32(class + 0x28, records);
    e.mem.set_u32(class + 0x2c, names.len() as u32);
    class
}

#[test]
fn havok_hk_data_object_dict_has_member() {
    Diff::new(entry!(
        0x00dc_95d0,
        hkdataobjectdict_l::hk_data_object_dict_has_member(Ptr, u32) -> bool
    ))
    .hk()
    .inputs(&[Input::Of(DICT_L_NAMES), Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let tracker = e.mem.alloc(0x88);
        let class = dict_l_class_with_world(e, tracker, &[3, 0x101]);
        let records = e.mem.alloc(0x30);
        e.mem.set_u32(records, 3);
        e.mem.set_u32(records + 0x10, 0x101);
        let dict = e.mem.alloc(0x1c);
        e.mem.set_u32(dict + 0xc, class);
        e.mem.set_u32(dict + 0x10, records);
        e.mem.set_u32(dict + 0x14, c.word(1));
        e.register(0x00d8_7800, string_get_default);
        e.register(0x00cb_1410, string_dup);
        e.register(0x00d8_74d0, string_insert);
        vec![dict, c.word(0)]
    })
    .run()
    .assert_same();
}

/// The array's type (vtable slot 4).
fn dict_l_array_type(_e: &mut Engine, _a: &[u32]) -> Ret {
    ret(6)
}

/// The member names tried: one existing and one missing.
const DICT_L_ASSIGN_NAMES: &[u32] = &[0x2222, 0x3333];

#[test]
fn havok_hk_data_object_dict_assign_ov2() {
    Diff::new(entry!(
        0x00dc_9830,
        hkdataobjectdict_l::hk_data_object_dict_assign_ov2(Ptr, u32, u32)
    ))
    .hk()
    .translation_calls_plainly(&[0x00dc_9710])
    .inputs(&[Input::Of(DICT_L_ASSIGN_NAMES), Input::Of(&[1, 2])])
    .setup(|e, c| {
        batch_world(e);
        let class = dict_class(e, &[(0x2222, 0)]);
        let dict = dict_object(e, class, &[0x2222, 0, 0xaaaa_bbbb, 0xcccc_dddd], 1, 4);
        let array = object(e, 0x10, &[], &[c.word(1)]);
        e.register(VT_FN + 4, dict_l_array_type);
        vec![dict, c.word(0), array]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_hk_data_class_dict_get_declared_member_index_by_name() {
    Diff::new(entry!(
        0x00dc_ad10,
        hkdataobjectdict_l::hk_data_class_dict_get_declared_member_index_by_name(Ptr, u32) -> i32
    ))
    .hk()
    .inputs(&[Input::Of(DICT_L_NAMES)])
    .setup(|e, c| {
        let tracker = e.mem.alloc(0x88);
        let class = dict_l_class_with_world(e, tracker, &[3, 0x101]);
        e.register(0x00d8_7800, string_get_default);
        e.register(0x00cb_1410, string_dup);
        e.register(0x00d8_74d0, string_insert);
        vec![class, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_struct_array_object_intern() {
    Diff::new(entry!(
        0x00dc_b320,
        hkdataobjectdict_l::struct_array_object_intern(u32, u32, u32) -> u32
    ))
    .hk()
    .inputs(&[Input::Of(DICT_L_NAMES)])
    .setup(|e, c| {
        let tracker = e.mem.alloc(0x88);
        let class = dict_l_class_with_world(e, tracker, &[]);
        let array = e.mem.alloc(0x20);
        e.mem.set_u32(array + 0x18, class);
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this + 0xc, array);
        let out = e.mem.alloc(4);
        e.mem.set_u32(out, 0xdead_beef);
        e.register(0x00d8_7800, string_get_default);
        e.register(0x00cb_1410, string_dup);
        e.register(0x00d8_74d0, string_insert);
        vec![this, out, c.word(0)]
    })
    .run()
    .assert_same();
}

/// The sizes tried for the byte array, and its old size and capacity choice.
const DICT_L_BYTE_SIZES: &[u32] = &[0, 1, 2, 4, 8];

#[test]
fn havok_basic_array_implementation_u8_set_size() {
    Diff::new(entry!(
        0x00dc_9d10,
        hkdataobjectdict_l::basic_array_implementation_u8_set_size(u32, i32)
    ))
    .hk()
    .inputs(&[
        Input::Of(DICT_L_BYTE_SIZES),
        Input::Of(&[0, 1, 4]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, c| {
        batch_world(e);
        let data = e.mem.alloc(0x40);
        for i in 0..0x40u32 {
            e.mem.set_u8(data + i, 0xa5);
        }
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 0xc, data);
        e.mem.set_i32(this + 0x10, c.word(1) as i32);
        e.mem
            .set_u32(this + 0x14, if c.word(2) == 0 { 0 } else { 0x40 });
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

/// The sizes tried for the 64-bit array, and its old size and capacity choice.
const DICT_L_I64_SIZES: &[u32] = &[0, 1, 2, 3, 5];

#[test]
fn havok_basic_array_implementation_i64_set_size() {
    Diff::new(entry!(
        0x00dc_9db0,
        hkdataobjectdict_l::basic_array_implementation_i64_set_size(u32, i32)
    ))
    .hk()
    .inputs(&[
        Input::Of(DICT_L_I64_SIZES),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, c| {
        batch_world(e);
        let data = e.mem.alloc(0x100);
        for i in 0..0x100u32 {
            e.mem.set_u8(data + i, 0xa5);
        }
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 0xc, data);
        e.mem.set_i32(this + 0x10, c.word(1) as i32);
        e.mem
            .set_u32(this + 0x14, if c.word(2) == 0 { 0 } else { 0x100 });
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

// ---- Batch 8: the data object dictionary's tuple view setters and getters ----

/// The tuple view's first index, added to the element index.
const DICT_I_TUPLE_FIRST: &[u32] = &[0, 1, 3, 0x7fff_ffff, 0xffff_ffff];
/// The element index added to the first index.
const DICT_I_TUPLE_INDEX: &[u32] = &[0, 1, 2, 0x7fff_ffff, 0xffff_ffff];
/// Two words of a 64-bit value.
const DICT_I_WORDS: &[u32] = &[0, 1, 0x7fff_ffff, 0x8000_0000, 0xffff_ffff, 0x1234_5678];

/// A tuple view (0x14 bytes) over an element array at `tuples + 0x20`, with `first` at `+0x10`.
fn dict_i_view(e: &mut Engine, first: u32, elements: u32) -> u32 {
    let tuples = block(e, 0x28, &[0; 10]);
    e.mem.set_u32(tuples + 0x20, elements);
    let view = block(e, 0x14, &[0; 5]);
    e.mem.set_u32(view + 0xc, tuples);
    e.mem.set_i32(view + 0x10, first as i32);
    view
}

#[test]
fn havok_array_of_tuples_view_set_vec() {
    Diff::new(entry!(
        0x00dc_7090,
        hkdataobjectdict_i::array_of_tuples_view_set_vec(Ptr, i32, u32)
    ))
    .hk()
    .inputs(&[
        Input::Of(DICT_I_TUPLE_FIRST),
        Input::Of(DICT_I_TUPLE_INDEX),
        Input::Word,
    ])
    .setup(|e, c| {
        world(e);
        let elements = object(e, 0x10, &[], &[0x1234_5678]);
        let view = dict_i_view(e, c.word(0), elements);
        vec![view, c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_array_of_tuples_view_set_string() {
    Diff::new(entry!(
        0x00dc_70e0,
        hkdataobjectdict_i::array_of_tuples_view_set_string(Ptr, i32, u32)
    ))
    .hk()
    .inputs(&[
        Input::Of(DICT_I_TUPLE_FIRST),
        Input::Of(DICT_I_TUPLE_INDEX),
        Input::Word,
    ])
    .setup(|e, c| {
        world(e);
        let elements = object(e, 0x10, &[], &[0x8765_4321]);
        let view = dict_i_view(e, c.word(0), elements);
        vec![view, c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_array_of_tuples_view_as_real() {
    // Slot 0x30 answers an f64 made of the two words at the element array's +4 and +8.
    Diff::new(entry!(
        0x00dc_7110,
        hkdataobjectdict_i::array_of_tuples_view_as_real(Ptr, i32) -> f64
    ))
    .hk()
    .inputs(&[
        Input::Of(DICT_I_TUPLE_FIRST),
        Input::Of(DICT_I_TUPLE_INDEX),
        Input::Of(DICT_I_WORDS),
        Input::Of(DICT_I_WORDS),
    ])
    .setup(|e, c| {
        world(e);
        e.register(VT_FN + 0x30, real_slot_d);
        let elements = object(e, 0x10, &[(0x30, VT_FN + 0x30)], &[c.word(2), c.word(3)]);
        let view = dict_i_view(e, c.word(0), elements);
        vec![view, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_array_of_tuples_view_as_int() {
    Diff::new(entry!(
        0x00dc_7160,
        hkdataobjectdict_i::array_of_tuples_view_as_int(Ptr, i32) -> u32
    ))
    .hk()
    .inputs(&[
        Input::Of(DICT_I_TUPLE_FIRST),
        Input::Of(DICT_I_TUPLE_INDEX),
        Input::Word,
    ])
    .setup(|e, c| {
        world(e);
        let elements = object(e, 0x10, &[], &[c.word(2)]);
        let view = dict_i_view(e, c.word(0), elements);
        vec![view, c.word(1)]
    })
    .run()
    .assert_same();
}

/// A slot at 0x48 (`asInt64`): the two words at `this + 4` as `EDX:EAX`.
fn dict_i_int64_slot(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x48, a[1]);
    Ret {
        eax: e.mem.u32(a[0] + 4),
        edx: e.mem.u32(a[0] + 8),
        ..Ret::default()
    }
}

#[test]
fn havok_array_of_tuples_view_as_int64() {
    Diff::new(entry!(
        0x00dc_71b0,
        hkdataobjectdict_i::array_of_tuples_view_as_int64(Ptr, i32) -> u64
    ))
    .hk()
    .inputs(&[
        Input::Of(DICT_I_TUPLE_FIRST),
        Input::Of(DICT_I_TUPLE_INDEX),
        Input::Of(DICT_I_WORDS),
        Input::Of(DICT_I_WORDS),
    ])
    .setup(|e, c| {
        world(e);
        e.register(VT_FN + 0x48, dict_i_int64_slot);
        let elements = object(e, 0x10, &[(0x48, VT_FN + 0x48)], &[c.word(2), c.word(3)]);
        let view = dict_i_view(e, c.word(0), elements);
        vec![view, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_array_of_tuples_view_as_object() {
    Diff::new(entry!(
        0x00dc_7200,
        hkdataobjectdict_i::array_of_tuples_view_as_object(Ptr, i32) -> u32
    ))
    .hk()
    .inputs(&[
        Input::Of(DICT_I_TUPLE_FIRST),
        Input::Of(DICT_I_TUPLE_INDEX),
        Input::Word,
    ])
    .setup(|e, c| {
        world(e);
        let elements = object(e, 0x10, &[], &[c.word(2)]);
        let view = dict_i_view(e, c.word(0), elements);
        vec![view, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_array_of_tuples_view_as_array() {
    Diff::new(entry!(
        0x00dc_7250,
        hkdataobjectdict_i::array_of_tuples_view_as_array(Ptr, i32) -> u32
    ))
    .hk()
    .inputs(&[
        Input::Of(DICT_I_TUPLE_FIRST),
        Input::Of(DICT_I_TUPLE_INDEX),
        Input::Word,
    ])
    .setup(|e, c| {
        world(e);
        let elements = object(e, 0x10, &[], &[c.word(2)]);
        let view = dict_i_view(e, c.word(0), elements);
        vec![view, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_array_of_tuples_implementation_reserve() {
    // The element array's reserve slot 0xc gets `tuple_size * count`.
    Diff::new(entry!(
        0x00dc_8a00,
        hkdataobjectdict_i::array_of_tuples_implementation_reserve(Ptr, i32)
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 2, 4, 0xffff_ffff]), Input::Word])
    .setup(|e, c| {
        let this = tuple_implementation(e, 0x1234);
        e.mem.set_i32(this + 0x24, c.word(0) as i32);
        vec![this, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_array_of_tuples_implementation_set_size() {
    // The element array's setSize slot 0x10 gets `tuple_size * count`.
    Diff::new(entry!(
        0x00dc_8a20,
        hkdataobjectdict_i::array_of_tuples_implementation_set_size(Ptr, i32)
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 2, 4, 0xffff_ffff]), Input::Word])
    .setup(|e, c| {
        let this = tuple_implementation(e, 0x1234);
        e.mem.set_i32(this + 0x24, c.word(0) as i32);
        vec![this, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_struct_array_object_assign_ov11() {
    // The object's index and the two words of the 64-bit value reach slot 0x4c (`setInt64`).
    Diff::new(entry!(
        0x00dc_b850,
        hkdataobjectdict_i::struct_array_object_assign_ov11(u32, u32, u64)
    ))
    .hk()
    .inputs(&[
        Input::Of(&[1, 7]),
        Input::Of(&[0]),
        Input::Of(DICT_I_WORDS),
        Input::Of(DICT_I_WORDS),
    ])
    .setup(|e, c| {
        let (this, _) = struct_object(e, c.word(0), 0);
        vec![this, 0, c.word(2), c.word(3)]
    })
    .translation_calls_plainly(&[0x00dc_b5d0])
    .run()
    .assert_same();
}

// ---- Batch 8: the tuple view's setters, the world dictionary's lookups, the object dictionary's
// self-destruct, the vector array's setVec and the pointer array's destructor ----

/// The tuple view's first index.
const DICT_J_FIRST: &[u32] = &[0, 1, 3, 0x7fff_ffff, 0xffff_ffff];
/// The vector array's stride.
const DICT_J_STRIDES: &[u32] = &[0, 1, 2, 3, 4, 0xffff_ffff];
/// The vector array's element index.
const DICT_J_INDICES: &[u32] = &[0, 1, 2, 3];

/// The address of [`dict_j_slot`] in the view's element array.
const DICT_J_SLOT: u32 = 0x00ff_4000;

/// A slot of the element array: logs its words and answers 0.
fn dict_j_slot(e: &mut Engine, a: &[u32]) -> Ret {
    for w in a {
        log(e, 0xfffd, *w);
    }
    ret(0)
}

/// A tuple view at `+0xc` of an array of tuples whose element array is a stand-in at `slot`; the
/// view's first index is `first`.
fn dict_j_view(e: &mut Engine, first: i32, slot: u32) -> u32 {
    e.register(DICT_J_SLOT, dict_j_slot);
    let elements = object(e, 0x10, &[(slot, DICT_J_SLOT)], &[0]);
    let tuples = block(e, 0x28, &[0; 10]);
    e.mem.set_u32(tuples + 0x20, elements);
    let view = block(e, 0x14, &[0; 5]);
    e.mem.set_u32(view + 0xc, tuples);
    e.mem.set_i32(view + 0x10, first);
    view
}

#[test]
fn havok_dict_j_array_of_tuples_view_set_real() {
    Diff::new(entry!(
        0x00dc_7130,
        hkdataobjectdict_j::array_of_tuples_view_set_real(Ptr, i32, f32)
    ))
    .hk()
    .inputs(&[Input::Of(DICT_J_FIRST), Input::Word, Input::F32])
    .setup(|e, c| {
        world(e);
        let view = dict_j_view(e, c.word(0) as i32, 0x34);
        vec![view, c.word(1), c.f32(2).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_dict_j_array_of_tuples_view_set_int() {
    Diff::new(entry!(
        0x00dc_7180,
        hkdataobjectdict_j::array_of_tuples_view_set_int(Ptr, i32, u32)
    ))
    .hk()
    .inputs(&[Input::Of(DICT_J_FIRST), Input::Word, Input::Word])
    .setup(|e, c| {
        world(e);
        let view = dict_j_view(e, c.word(0) as i32, 0x44);
        vec![view, c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_dict_j_array_of_tuples_view_set_int64() {
    Diff::new(entry!(
        0x00dc_71d0,
        hkdataobjectdict_j::array_of_tuples_view_set_int64(Ptr, i32, u32, u32)
    ))
    .hk()
    .inputs(&[
        Input::Of(DICT_J_FIRST),
        Input::Word,
        Input::Word,
        Input::Word,
    ])
    .setup(|e, c| {
        world(e);
        let view = dict_j_view(e, c.word(0) as i32, 0x4c);
        vec![view, c.word(1), c.word(2), c.word(3)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_dict_j_array_of_tuples_view_set_object() {
    Diff::new(entry!(
        0x00dc_7220,
        hkdataobjectdict_j::array_of_tuples_view_set_object(Ptr, i32, u32)
    ))
    .hk()
    .inputs(&[Input::Of(DICT_J_FIRST), Input::Word, Input::Word])
    .setup(|e, c| {
        world(e);
        let view = dict_j_view(e, c.word(0) as i32, 0x54);
        vec![view, c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_dict_j_array_of_tuples_view_set_array() {
    Diff::new(entry!(
        0x00dc_7270,
        hkdataobjectdict_j::array_of_tuples_view_set_array(Ptr, i32, u32)
    ))
    .hk()
    .inputs(&[Input::Of(DICT_J_FIRST), Input::Word, Input::Word])
    .setup(|e, c| {
        world(e);
        let view = dict_j_view(e, c.word(0) as i32, 0x5c);
        vec![view, c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_dict_j_hk_data_world_dict_get_contents() {
    Diff::new(entry!(
        0x00dc_72a0,
        hkdataobjectdict_j::hk_data_world_dict_get_contents(Ptr, u32) -> u32
    ))
    .hk()
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        world(e);
        let tracker = block(e, 0x40, &[0; 16]);
        let contents = if c.word(0) != 0 {
            block(e, 0x1c, &[0; 7])
        } else {
            0
        };
        e.mem.set_u32(tracker + 0x2c, contents);
        let dict = block(e, 0x0c, &[0; 3]);
        e.mem.set_u32(dict + 8, tracker);
        let out = block(e, 0x20, &[0xdead_beef; 8]);
        vec![dict, out]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_dict_j_hk_data_world_dict_find_object() {
    Diff::new(entry!(
        0x00dc_72c0,
        hkdataobjectdict_j::hk_data_world_dict_find_object(Ptr, u32, u32) -> u32
    ))
    .hk()
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        world(e);
        let handle = block(e, 4, &[0]);
        let implementation = if c.word(0) != 0 {
            block(e, 0x1c, &[0; 7])
        } else {
            0
        };
        e.mem.set_u32(handle, implementation);
        let this = block(e, 0x0c, &[0; 3]);
        let out = block(e, 0x20, &[0xdead_beef; 8]);
        vec![this, out, handle]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_dict_j_hk_data_object_dict_self_destruct() {
    // The object empty, or with a vector, an object, a missing name and an array of tuples.
    Diff::new(entry!(
        0x00dc_90a0,
        hkdataobjectdict_j::hk_data_object_dict_self_destruct(Ptr)
    ))
    .hk()
    .translation_calls_plainly(&[0x00dc_88c0])
    .inputs(&[Input::Of(&[0])])
    .setup(|e, c| {
        world(e);
        batch_world(e);
        e.map(0xaaaa_b000, 0x1000);
        e.map(0xcccc_d000, 0x1000);
        let class = data_class(e, &[(0x2222, 4), (0x3333, 8), (0x5555, 0x10)]);
        if c.word(0) == 0 {
            return vec![data_object(e, class, &[], 2)];
        }
        let vector = block(e, 0x10, &[0x1111_2222, 0, 0, 0]);
        let object_ref = block(e, 0x10, &[0xaaaa_bbbb, 0, 1, 0]);
        let array_ref = block(e, 0x10, &[0xcccc_dddd, 0, 1, 0]);
        let object = data_object(
            e,
            class,
            &[
                (0x2222, vector),
                (0x3333, object_ref),
                (0x4444, 0xdead_beef),
                (0x5555, array_ref),
            ],
            4,
        );
        vec![object]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_dict_j_vec_array_implementation_set_vec() {
    Diff::new(entry!(
        0x00dc_9ad0,
        hkdataobjectdict_j::vec_array_implementation_set_vec(u32, i32, u32)
    ))
    .hk()
    .inputs(&[Input::Of(DICT_J_STRIDES), Input::Of(DICT_J_INDICES)])
    .setup(|e, c| {
        world(e);
        let data = block(e, 0x40, &[0xdead_beef; 16]);
        let values = block(
            e,
            0x40,
            &[
                0x3f80_0000,
                0x7fc0_0001,
                0xbf80_0000,
                0x0000_0001,
                0x8000_0000,
                0x7f80_0000,
                0xffc0_0002,
                0x3f00_0000,
                0x4000_0000,
                0,
                0x1234_5678,
                0x9abc_def0,
                0x1111_1111,
                0x2222_2222,
                0x3333_3333,
                0x4444_4444,
            ],
        );
        let this = block(e, 0x20, &[0; 8]);
        e.mem.set_u32(this + 0xc, data);
        e.mem.set_i32(this + 0x18, c.word(0) as i32);
        vec![this, c.word(1), values]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_dict_j_pointer_array_destruct() {
    // The element count empty or two; the array owning its buffer or not.
    Diff::new(entry!(
        0x00dc_a0f0,
        hkdataobjectdict_j::pointer_array_destruct(u32)
    ))
    .hk()
    .inputs(&[Input::Flag, Input::Of(&[0x8000_0000, 2])])
    .setup(|e, c| {
        world(e);
        batch_world(e);
        let this = block(e, 0x20, &[0; 8]);
        let data = block(e, 0x10, &[0; 4]);
        let first = object(e, 0x10, &[], &[0]);
        e.mem.set_u32(first + 8, 1);
        let second = object(e, 0x10, &[], &[0]);
        e.mem.set_u32(second + 8, 2);
        e.mem.set_u32(data, first);
        e.mem.set_u32(data + 4, second);
        e.mem.set_u32(this + 0xc, data);
        e.mem
            .set_u32(this + 0x10, if c.word(0) != 0 { 2 } else { 0 });
        e.mem.set_u32(this + 0x14, c.word(1));
        let class = object(e, 0x10, &[], &[0]);
        e.mem.set_u32(class + 8, 1);
        e.mem.set_u32(this + 0x18, class);
        vec![this]
    })
    .run()
    .assert_same();
}

// ---- Batch 8: the data object dictionary's size, destructors, world dictionary and struct
// array pieces ----

/// The string map's lookup for these tests: the key itself (an identity interning).
fn dict_k_string_identity(_e: &mut Engine, a: &[u32]) -> Ret {
    ret(a[1])
}

/// The rename test's string map lookup: the key for the interned names, a record for the class
/// handles (the tracker and the record are kept at `LOG + 0x3f80` / `+0x3f84`).
fn dict_k_rename_map_get(e: &mut Engine, a: &[u32]) -> Ret {
    let tracker = e.mem.u32(LOG + 0x3f80);
    if a[0] == tracker.wrapping_add(0x5c) {
        ret(e.mem.u32(LOG + 0x3f84))
    } else {
        ret(a[1])
    }
}

/// A callee with nothing to do.
fn dict_k_noop(_e: &mut Engine, _a: &[u32]) -> Ret {
    Ret::default()
}

/// The allocator's object slot, answering the block kept at `LOG + 0x3f8c`.
fn dict_k_alloc_object(e: &mut Engine, _a: &[u32]) -> Ret {
    ret(e.mem.u32(LOG + 0x3f8c))
}

/// A struct array (0x20 bytes): `records` (eight-byte `{name, array}` records), `count` of them
/// at `+0x10`, `class` at `+0x18` and `size` at `+0x1c`.
fn dict_k_struct_array(e: &mut Engine, records: u32, count: u32, class: u32, size: u32) -> u32 {
    let this = e.mem.alloc(0x20);
    e.mem.set_u32(this + 0xc, records);
    e.mem.set_u32(this + 0x10, count);
    e.mem.set_u32(this + 0x18, class);
    e.mem.set_u32(this + 0x1c, size);
    this
}

/// A class (0x40 bytes) whose `+0xc` is `world`.
fn dict_k_class(e: &mut Engine, world: u32) -> u32 {
    let class = e.mem.alloc(0x40);
    e.mem.set_u32(class + 0xc, world);
    class
}

/// A world (0x10 bytes) whose tracker (`+8`) is `tracker`.
fn dict_k_world(e: &mut Engine, tracker: u32) -> u32 {
    let world = e.mem.alloc(0x10);
    e.mem.set_u32(world + 8, tracker);
    world
}

/// The sizes divided by the tuple sizes (no zero divisor, no `i32::MIN / -1`).
const DICT_K_SIZES: &[u32] = &[0, 1, 7, 0xffff_fff8, 0x7fff_ffff];
const DICT_K_TUPLE_SIZES: &[u32] = &[1, 2, 3, 4, 0x4000_0000];

#[test]
fn havok_dict_k_array_of_tuples_get_size() {
    Diff::new(entry!(
        0x00dc_8a40,
        hkdataobjectdict_k::array_of_tuples_implementation_get_size(Ptr) -> i32
    ))
    .hk()
    .inputs(&[Input::Of(DICT_K_SIZES), Input::Of(DICT_K_TUPLE_SIZES)])
    .setup(|e, c| {
        world(e);
        let elements = object(e, 0x10, &[], &[c.word(0)]);
        let this = block(e, 0x28, &[0; 10]);
        e.mem.set_u32(this + 0x20, elements);
        e.mem.set_i32(this + 0x24, c.word(1) as i32);
        vec![this]
    })
    .run()
    .assert_same();
}

/// The deleter's flags and the element array's capacity word.
const DICT_K_FLAGS: &[u32] = &[0, 1, 2, 3];
const DICT_K_CAPACITIES: &[u32] = &[0, 4, 0x8000_0000, 0x8000_0004];

#[test]
fn havok_dict_k_vec_array_deleting_destructor() {
    Diff::new(entry!(
        0x00dc_9fd0,
        hkdataobjectdict_k::vec_array_implementation_deleting_destructor(u32, u8) -> u32
    ))
    .hk()
    .inputs(&[Input::Of(DICT_K_FLAGS), Input::Of(DICT_K_CAPACITIES)])
    .setup(|e, c| {
        batch_world(e);
        let data = block(e, 0x20, &[0x1111_1111; 8]);
        let this = block(e, 0x20, &[0x5555_5555; 8]);
        e.mem.set_u16(this + 4, 0x1234);
        e.mem.set_u32(this + 0xc, data);
        e.mem.set_u32(this + 0x10, 3);
        e.mem.set_u32(this + 0x14, c.word(1));
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

/// The class names looked up: null, and present or not in an identity map.
const DICT_K_NAMES: &[u32] = &[0, 1, 2, 0x1234];

#[test]
fn havok_dict_k_hk_data_world_dict_find_class() {
    Diff::new(entry!(
        0x00dc_7300,
        hkdataobjectdict_k::hk_data_world_dict_find_class(Ptr, u32) -> u32
    ))
    .hk()
    .inputs(&[Input::Of(DICT_K_NAMES)])
    .setup(|e, c| {
        let tracker = block(e, 0x88, &[0; 0x22]);
        let this = block(e, 0xc, &[0; 3]);
        e.mem.set_u32(this + 8, tracker);
        e.register(0x00d8_7800, dict_k_string_identity);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

/// The class's current name; the new name; the class handle (only passed on).
const DICT_K_OLD_NAMES: &[u32] = &[0, 2, 3, 0x100];
const DICT_K_NEW_NAMES: &[u32] = &[0, 3, 0x200];

#[test]
fn havok_dict_k_hk_data_world_dict_rename_class() {
    Diff::new(entry!(
        0x00dc_7320,
        hkdataobjectdict_k::hk_data_world_dict_rename_class(Ptr, u32, u32)
    ))
    .hk()
    .translation_calls_plainly(&[0x00dc_8f20])
    .inputs(&[
        Input::Of(DICT_K_OLD_NAMES),
        Input::Of(DICT_K_NEW_NAMES),
        Input::Of(&[0x1234]),
    ])
    .setup(|e, c| {
        world(e);
        let tracker = block(e, 0x88, &[0; 0x22]);
        let record = block(e, 0x10, &[0; 4]);
        e.mem.set_u32(LOG + 0x3f80, tracker);
        e.mem.set_u32(LOG + 0x3f84, record);
        let this = block(e, 0xc, &[0; 3]);
        e.mem.set_u32(this + 8, tracker);
        // A class whose implementation's name slot answers the old name.
        let implementation = object(e, 0x10, &[], &[c.word(0)]);
        let class_handle = block(e, 4, &[implementation]);
        e.register(0x00d8_7800, dict_k_rename_map_get);
        e.register(0x00cb_1410, string_dup);
        e.register(0x00d8_74d0, string_insert);
        e.register(0x00d8_7820, dict_k_noop);
        vec![this, class_handle, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_dict_k_hk_data_world_dict_destruct() {
    Diff::new(entry!(
        0x00dc_8080,
        hkdataobjectdict_k::hk_data_world_dict_destruct(Ptr)
    ))
    .hk()
    .translation_calls_plainly(&[0x00dc_7750])
    .inputs(&[Input::Of(&[0])])
    .setup(|e, c| {
        batch_world(e);
        let tracker = block(e, 0x88, &[0; 0x22]);
        let this = block(e, 0xc, &[0; 3]);
        if c.word(0) != 0 {
            e.mem.set_u32(this + 8, tracker);
        }
        e.register(0x00cb_1a60, dict_k_noop);
        e.register(0x00d8_7410, |_, _| ret(0));
        e.register(0x00d8_74b0, |_, _| ret(0));
        e.register(0x00d8_7440, |_, _| ret(0));
        e.register(0x00d8_7480, |_, _| ret(0));
        e.register(0x00cb_1a90, dict_k_noop);
        e.register(0x00a2_9680, dict_k_noop);
        e.register(0x00d8_77d0, dict_k_noop);
        vec![this]
    })
    .run()
    .assert_same();
}

/// The object indices.
const DICT_K_INDICES: &[u32] = &[0, 1, 0x7fff_ffff, 0xffff_ffff];

#[test]
fn havok_dict_k_struct_array_as_object() {
    Diff::new(entry!(
        0x00dc_b0e0,
        hkdataobjectdict_k::struct_array_implementation_as_object(u32, i32) -> u32
    ))
    .hk()
    .inputs(&[Input::Of(DICT_K_INDICES)])
    .setup(|e, c| {
        batch_world(e);
        let object_block = block(e, 0x20, &[0xaaaa_aaaa; 8]);
        let allocator = e.mem.u32(LOG + 0x3f10);
        let vt = e.mem.u32(allocator);
        e.mem.set_u32(vt + 4, 0x00ff_4000);
        e.mem.set_u32(LOG + 0x3f8c, object_block);
        e.register(0x00ff_4000, dict_k_alloc_object);
        let this = block(e, 0x20, &[0x5555_5555; 8]);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

/// The record counts of a struct array.
const DICT_K_RECORD_COUNTS: &[u32] = &[0, 1, 3];

#[test]
fn havok_dict_k_struct_array_clear() {
    Diff::new(entry!(
        0x00dc_b210,
        hkdataobjectdict_k::struct_array_implementation_clear(u32)
    ))
    .hk()
    .inputs(&[Input::Of(DICT_K_RECORD_COUNTS)])
    .setup(|e, c| {
        world(e);
        let records = block(e, 0x40, &[0; 16]);
        for i in 0..3u32 {
            let array = object(e, 0x10, &[], &[0x1000 + i]);
            e.mem.set_u32(records + 8 * i, 0x2000 + i);
            e.mem.set_u32(records + 8 * i + 4, array);
        }
        let this = dict_k_struct_array(e, records, c.word(0), 0, 0xdead_beef);
        vec![this]
    })
    .run()
    .assert_same();
}

/// The counts reserved.
const DICT_K_RESERVE_COUNTS: &[u32] = &[0, 1, 4, 0xffff_ffff];

#[test]
fn havok_dict_k_struct_array_reserve() {
    Diff::new(entry!(
        0x00dc_b250,
        hkdataobjectdict_k::struct_array_implementation_reserve(u32, i32)
    ))
    .hk()
    .inputs(&[
        Input::Of(DICT_K_RECORD_COUNTS),
        Input::Of(DICT_K_RESERVE_COUNTS),
    ])
    .setup(|e, c| {
        world(e);
        let records = block(e, 0x40, &[0; 16]);
        for i in 0..3u32 {
            let array = object(e, 0x10, &[], &[0x1000 + i]);
            e.mem.set_u32(records + 8 * i, 0x2000 + i);
            e.mem.set_u32(records + 8 * i + 4, array);
        }
        let this = dict_k_struct_array(e, records, c.word(0), 0, 0);
        vec![this, c.word(1)]
    })
    .run()
    .assert_same();
}

/// The names searched: found first, found later, missing, null.
const DICT_K_FIND_NAMES: &[u32] = &[0, 2, 3, 5];

#[test]
fn havok_dict_k_struct_array_find() {
    Diff::new(entry!(
        0x00dc_b2b0,
        hkdataobjectdict_k::struct_array_implementation_find(u32, u32) -> i32
    ))
    .hk()
    .inputs(&[Input::Of(DICT_K_FIND_NAMES), Input::Flag])
    .setup(|e, c| {
        let tracker = block(e, 0x88, &[0; 0x22]);
        let world = dict_k_world(e, tracker);
        let class = dict_k_class(e, world);
        let records = block(e, 0x20, &[0, 2, 3, 0, 0, 0]);
        let count = if c.word(1) != 0 { 3 } else { 0 };
        let this = dict_k_struct_array(e, records, count, class, 0);
        e.register(0x00d8_7800, dict_k_string_identity);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_dict_k_struct_array_object_assign_ov7() {
    Diff::new(entry!(
        0x00dc_b790,
        hkdataobjectdict_k::struct_array_object_assign_ov7(u32, u32, u32, u32)
    ))
    .hk()
    .translation_calls_plainly(&[0x00dc_b5d0])
    .inputs(&[
        Input::Of(&[0x1234]),
        Input::Of(&[0xaaaa, 0xbbbb]),
        Input::Of(&[0, 5]),
    ])
    .setup(|e, c| {
        world(e);
        let tracker = block(e, 0x88, &[0; 0x22]);
        let world = dict_k_world(e, tracker);
        let class = dict_k_class(e, world);
        let implementation = object(e, 0x20, &[], &[0x1000]);
        let records = block(e, 0x20, &[0x1234, implementation, 0, 0]);
        let array = dict_k_struct_array(e, records, 1, class, 0);
        let this = block(e, 0x20, &[0; 8]);
        e.mem.set_u32(this + 0xc, array);
        e.mem.set_u32(this + 0x10, c.word(2));
        e.register(0x00d8_7800, dict_k_string_identity);
        vec![this, c.word(0), c.word(1), 0]
    })
    .run()
    .assert_same();
}

// ---- hkpBvShape ----

const BV_ADD_REFERENCE: u32 = 0x00c9_0510;
const BV_REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const BV_OBJECT_STATS: u32 = 0x00c9_0360;

/// The exe's data pages, the memory router and a monitor stream without room (a record would
/// hold the host clock, which differs between runs, so only the stream-less branch is compared
/// here; the records' layouts are read against the exe).
fn bv_profile(e: &mut Engine) {
    agent_world(e);
}

/// An object of `size` bytes whose vtable holds the given `(slot, target)` entries.
fn bv_object(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
    let table = e.mem.alloc(0x80);
    for &(offset, target) in slots {
        e.mem.set_u32(table + offset, target);
    }
    let object = e.mem.alloc(size);
    e.mem.set_u32(object, table);
    object
}

#[test]
fn havok_bv_shape_container_deleting_destructor() {
    // Whether the container holds a shape.
    Diff::new(entry!(
        0x00c9_d8c0,
        bv_shape::container_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .hk()
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        world(e);
        e.register(BV_REMOVE_REFERENCE, |_, _| ret(0));
        let container = e.mem.alloc(0x10);
        e.mem
            .set_u32(container + 4, if c.word(0) != 0 { 0x4444 } else { 0 });
        vec![container, 1]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_bv_shape_content_statistics() {
    // The contained shape.
    Diff::new(entry!(
        0x00c9_d8f0,
        bv_shape::calc_content_statistics(Ptr, u32, u32)
    ))
    .hk()
    .inputs(&[Input::Of(&[0x1111, 0])])
    .setup(|e, c| {
        world(e);
        e.register(BV_OBJECT_STATS, |_, _| ret(0));
        e.register(0x0900_0c0c, |_, _| ret(0));
        let collector = bv_object(e, 0x20, &[(0xc, 0x0900_0c0c)]);
        let shape = e.mem.alloc(0x20);
        e.mem.set_u32(shape + 0x18, c.word(0));
        vec![shape, collector, 0x9999]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_bv_shape_get_container() {
    Diff::new(entry!(0x00c9_d920, bv_shape::get_container(Ptr) -> u32))
        .hk()
        .inputs(&[Input::Of(&[0, 0x1000, 0x7fff_fff0])])
        .setup(|_e, c| vec![c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn havok_bv_shape_destructor() {
    // The bounding shape and the contained shape (present or not).
    Diff::new(entry!(0x00c9_d930, bv_shape::destructor(Ptr)))
        .hk()
        .inputs(&[Input::Of(&[0x3333, 0]), Input::Of(&[0x4444, 0])])
        .setup(|e, c| {
            world(e);
            e.register(BV_REMOVE_REFERENCE, |_, _| ret(0));
            let shape = e.mem.alloc(0x20);
            e.mem.set_u32(shape + 0x10, c.word(0));
            e.mem.set_u32(shape + 0x18, c.word(1));
            vec![shape]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_bv_shape_get_aabb_impl() {
    // The transform and output words; the tolerance, swept.
    Diff::new(entry!(
        0x00c9_d970,
        bv_shape::get_aabb_impl(Ptr, u32, f32, u32)
    ))
    .hk()
    .inputs(&[Input::Of(&[0x1111]), SWEPT8[0], Input::Of(&[0x2222])])
    .setup(|e, c| {
        world(e);
        e.register(0x0900_001c, |_, _| ret(0));
        let bounding = bv_object(e, 0x20, &[(0x1c, 0x0900_001c)]);
        let shape = e.mem.alloc(0x20);
        e.mem.set_u32(shape + 0x10, bounding);
        vec![shape, c.word(0), c.f32(1).to_bits(), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_bv_shape_construct() {
    Diff::new(entry!(0x00c9_d990, bv_shape::construct(Ptr, u32, u32) -> Ptr))
        .hk()
        .inputs(&[Input::Of(&[0x3333]), Input::Of(&[0x4444])])
        .setup(|e, c| {
            world(e);
            e.register(BV_ADD_REFERENCE, |_, _| ret(0));
            let shape = e.mem.alloc(0x20);
            vec![shape, c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_bv_shape_cast_ray() {
    // The hit flag; the output's level, which the child's slot moves on.
    Diff::new(entry!(
        0x00c9_d9e0,
        bv_shape::cast_ray_impl(Ptr, Ptr, u32, Ptr) -> Ptr
    ))
    .hk()
    .inputs(&[Input::Flag, Input::Of(&[0, 2])])
    .setup(|e, c| {
        world(e);
        bv_profile(e);
        let output = e.mem.alloc(0x80);
        e.mem.set_u32(output + 0x40, c.word(1));
        for key in 0..8u32 {
            e.mem.set_u32(output + 0x20 + 4 * key, 0xaaaa_0000 + key);
        }
        let hit = e.mem.alloc(4);
        e.mem.set_u8(hit, u8::try_from(c.word(0)).unwrap());
        e.register(0x0900_0020, move |e, a| {
            // Counts another level while it runs, as nested shapes do.
            let level = e.mem.u32(a[3] + 0x40);
            e.mem.set_u32(a[3] + 0x40, level + 1);
            ret(0)
        });
        let child = bv_object(e, 0x20, &[(0x20, 0x0900_0020)]);
        let shape = e.mem.alloc(0x20);
        e.mem.set_u32(shape + 0x18, child);
        vec![shape, hit, 0x7777, output]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_bv_shape_cast_ray_with_collector() {
    // The result word; the collector's word at +8; the third word.
    Diff::new(entry!(
        0x00c9_da80,
        bv_shape::cast_ray_with_collector_impl(Ptr, u32, u32, u32)
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0x1111]),
        Input::Of(&[0x6666]),
        Input::Of(&[0x2222]),
    ])
    .setup(|e, c| {
        world(e);
        bv_profile(e);
        e.register(0x0900_0024, |_, _| ret(0));
        let child = bv_object(e, 0x20, &[(0x24, 0x0900_0024)]);
        let shape = e.mem.alloc(0x20);
        e.mem.set_u32(shape + 0x18, child);
        let collector = e.mem.alloc(0x10);
        e.mem.set_u32(collector + 8, c.word(1));
        vec![shape, c.word(0), collector, c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_bv_shape_deleting_destructor() {
    // Bit 0 of the flags; the size kept at +4.
    Diff::new(entry!(
        0x00c9_db30,
        bv_shape::deleting_destructor(Ptr, u8) -> Ptr
    ))
    .hk()
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        agent_world(e);
        e.register(BV_REMOVE_REFERENCE, |_, _| ret(0));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 8, 0x0900_0008);
        e.register(0x0900_0008, |_, _| ret(0));
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        // The memory router (a native of this family) reads its allocator at +0x10.
        e.mem.set_u32(LOG + 0x3f10, allocator);
        let this = e.mem.alloc(0x40);
        e.mem.set_u16(this + 4, 0x1234);
        e.mem.set_u32(this + 0x10, 0x3333);
        e.mem.set_u32(this + 0x18, 0x4444);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

// ---- hkpCallbackConstraintMotor ----

#[test]
fn havok_constraint_motor_copy_constructor() {
    // The two float words of the source (the second one swept).
    Diff::new(entry!(
        0x00e4_8400,
        constraint_motor::copy_constructor(Ptr, Ptr) -> u32
    ))
    .hk()
    .inputs(&[Input::Of(&[0x7f80_0001, 0x3f80_0000, 0xbf80_0000])])
    .setup(|e, c| {
        world(e);
        let source = e.mem.alloc(0x28);
        e.mem.set_u8(source + 8, 0x5a);
        e.mem.set_u32(source + 0xc, c.word(0));
        e.mem.set_u32(source + 0x10, 0x4000_0000);
        for (index, offset) in [0x14, 0x18, 0x1c, 0x20, 0x24].into_iter().enumerate() {
            e.mem.set_u32(source + offset, 0x1000 + index as u32);
        }
        let target = e.mem.alloc(0x28);
        vec![target, source]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_constraint_motor_clone() {
    // The source's float at +0xC (a signalling NaN swept).
    Diff::new(entry!(0x00e4_83d0, constraint_motor::clone_motor(Ptr) -> u32))
        .hk()
        .translation_calls_plainly(&[0x00e4_8400])
        .inputs(&[Input::Of(&[0x7f80_0001, 0x3f80_0000])])
        .setup(|e, c| {
            agent_world(e);
            let router = hk_router(e);
            let block = e.mem.alloc(0x40);
            let allocator = object(e, 0x20, &[], &[block]);
            e.mem.set_u32(router + 0x10, allocator);
            let source = e.mem.alloc(0x28);
            e.mem.set_u32(source + 0xc, c.word(0));
            e.mem.set_u32(source + 0x10, 0x4000_0000);
            for (index, offset) in [0x14, 0x18, 0x1c, 0x20, 0x24].into_iter().enumerate() {
                e.mem.set_u32(source + offset, 0x1000 + index as u32);
            }
            vec![source]
        })
        .run()
        .assert_same();
}

// ---- hkpCharacterContext ----

#[test]
fn havok_character_context_deleting_destructor() {
    // Bit 0 of the flags; the size kept at +4.
    Diff::new(entry!(
        0x00ca_9810,
        character_context::deleting_destructor(Ptr, u8) -> Ptr
    ))
    .hk()
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        agent_world(e);
        let router = hk_router(e);
        e.register(0x00ca_95e0, |_, _| ret(0));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 8, 0x0900_0008);
        e.register(0x0900_0008, |_, _| ret(0));
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        e.mem.set_u32(router + 0x10, allocator);
        let this = e.mem.alloc(0x40);
        e.mem.set_u16(this + 4, 0x1234);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

// ---- hkpchainbuildjacobian ----

/// Fills three blocks of matrices (small entries in -1..=2, or all zero), the bodies
/// (0x40 bytes each, the 4-vector at +0x30) and the links' byte offsets.
fn chain_world(e: &mut Engine) {
    e.map(0x0101_1000, 0x1000);
    e.map(0x0104_d000, 0x1000);
    e.map(0x010c_4000, 0x1000);
    e.map(0x010c_9000, 0x1000);
    e.map(0x010c_b000, 0x1000);
    e.mem.set_f64(0x010c_b418, 1e-30);
    e.mem.set_f32(0x010c_b414, 1e-7);
    e.mem
        .set_f64(0x010c_b420, f64::from_bits(0x3eb0_0000_0000_0000));
    e.mem.set_f32(0x0101_1d78, 0.0);
    e.mem.set_f32(0x010c_4990, f32::from_bits(0x8000_0000));
    e.mem.set_f32(0x0104_da4c, f32::from_bits(0x3400_0000));
    e.mem
        .set_f64(0x010c_9300, f64::from(f32::from_bits(0x3400_0000)));
}

fn chain_fill(e: &mut Engine, matrices: u32, links: u32, bodies: u32, zero: bool) {
    for block in 0..3u32 {
        for matrix in 0..3u32 {
            for row in 0..3u32 {
                let lanes: [f32; 4] = std::array::from_fn(|lane| {
                    if zero {
                        0.0
                    } else {
                        ((block * 5 + matrix * 3 + row * 2 + lane as u32 * 7) % 4) as f32 - 1.0
                    }
                });
                let at = matrices + 0x90 * block + 0x30 * matrix + 0x10 * row;
                for (lane, value) in lanes.into_iter().enumerate() {
                    e.mem.set_f32(at + 4 * lane as u32, value);
                }
            }
        }
    }
    for body in 0..4u32 {
        let at = bodies + 0x40 * body + 0x30;
        for lane in 0..4u32 {
            let value = if zero {
                0.0
            } else if lane == 3 {
                2.0 + body as f32
            } else {
                0.5 * (body + lane + 1) as f32
            };
            e.mem.set_f32(at + 4 * lane, value);
        }
        e.mem.set_u32(links + 4 * body, 0x40 * body);
    }
}

#[test]
fn havok_chain_build_constraint_matrix() {
    // The number of blocks (none when it is 0 or negative); the diagonal added; whether the
    // matrices and body factors are all zero (so the diagonal is clamped to epsilon).
    Diff::new(entry!(
        0x00dd_0660,
        chain_jacobian::build_constraint_matrix_lu_decomposition_for_ball_and_socket_chain(
            Ptr, i32, f32, Ptr, Ptr, Ptr
        )
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, u32::MAX]),
        Input::F32Swept(0x3f80_0000),
        Input::Of(&[0, 1]),
    ])
    .max_cases(24)
    .setup(|e, c| {
        chain_world(e);
        let rows = e.mem.alloc(0x90 * 3);
        let matrices = e.mem.alloc(0x90 * 3);
        let links = e.mem.alloc(16);
        let bodies = e.mem.alloc(0x100);
        chain_fill(e, matrices, links, bodies, c.word(2) == 1);
        vec![rows, c.word(0), c.f32(1).to_bits(), matrices, links, bodies]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_ball_socket_chain_build_jacobian() {
    // The number of blocks; the two header floats; the diagonal added.
    Diff::new(entry!(
        0x00dd_0ad0,
        chain_jacobian::hk_ball_socket_chain_build_jacobian(
            i32, f32, f32, f32, Ptr, Ptr, u32, u32, Ptr
        )
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0, 1, 2, u32::MAX]),
        Input::F32Swept(0x7f80_0001),
        Input::F32Swept(0x3f40_0000),
        Input::F32Swept(0x3f80_0000),
    ])
    .max_cases(20)
    .setup(|e, c| {
        chain_world(e);
        let buffer = e.mem.alloc(0x1000);
        let cell = e.mem.alloc(4);
        e.mem.set_u32(cell, buffer);
        // A float whose second byte is not 0, as the game's record header starts.
        e.mem.set_u32(buffer, 0x3f80_0200);
        let links = e.mem.alloc(16);
        let bodies = e.mem.alloc(0x100);
        chain_fill(e, buffer + 0x10, links, bodies, false);
        vec![
            c.word(0),
            c.f32(1).to_bits(),
            c.f32(2).to_bits(),
            c.f32(3).to_bits(),
            links,
            bodies,
            0x1111,
            0x2222,
            cell,
        ]
    })
    .run()
    .assert_same();
}

// ---- hkpCapsuleShape ----

/// The capsule's `float` constants and exe pages on top of the agent world.
fn capsule_world(e: &mut Engine) {
    agent_world(e);
    for page in [
        0x0101_2000,
        0x0101_6000,
        0x0101_7000,
        0x0104_d000,
        0x010c_b000,
        0x010c_e000,
        0x010e_c000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem
        .set_f64(0x010c_b420, f64::from_bits(0x3eb0_0000_0000_0000));
    // The flip collectors' vtables (the exe's data), every slot a logging stand-in.
    for table in [0x010c_e7fc, 0x010c_e80c, 0x010c_e81c] {
        for offset in (0..0x100u32).step_by(4) {
            e.mem.set_u32(table + offset, 0x0900_0180);
        }
    }
    e.register(0x0900_0180, |e, a| {
        for w in a.iter().take(4) {
            log(e, 0x180, *w);
        }
        ret(0)
    });
    e.mem.set_f32(0x0101_6248, 0.5);
    e.mem.set_f32(0x0101_7718, 3.0);
    e.mem.set_f32(0x0101_2054, -1.0);
    e.mem.set_f32(0x0104_da4c, f32::from_bits(0x3400_0000));
    words(e, 0x010e_c7f0, &[ONE; 4]);
    words(e, 0x010c_7160, &[0; 4]);
}

/// A capsule (0x40 bytes) with `radius` and the two end points.
fn capsule_shape(e: &mut Engine, radius: u32, a: [u32; 4], b: [u32; 4]) -> u32 {
    let shape = e.mem.alloc(0x40);
    e.mem.set_f32(shape + 0x10, f32::from_bits(radius));
    words(e, shape + 0x20, &a);
    words(e, shape + 0x30, &b);
    shape
}

#[test]
fn havok_capsule_shape_num_collision_spheres() {
    Diff::new(entry!(
        0x00d2_2350,
        capsule_shape::get_num_collision_spheres_impl(Ptr) -> u32
    ))
    .hk()
    .inputs(&[Input::Of(&[0x1234])])
    .setup(|e, c| {
        capsule_world(e);
        vec![c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_capsule_shape_content_statistics() {
    // The collector; the word the function never reads.
    Diff::new(entry!(
        0x00d2_2360,
        capsule_shape::calc_content_statistics(Ptr, u32, u32)
    ))
    .hk()
    .inputs(&[Input::Of(&[0x1111, 0])])
    .setup(|e, c| {
        capsule_world(e);
        e.register(0x00c9_0360, |e, a| {
            log(e, 0x360, a[0]);
            log(e, 0x361, a[1]);
            log(e, 0x362, a[2]);
            ret(0)
        });
        let shape = capsule_shape(e, ONE, [ONE; 4], [HALF; 4]);
        vec![shape, c.word(0), 0x9999]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_capsule_shape_supporting_vertex() {
    // The direction's lanes.
    Diff::new(entry!(
        0x00d2_2370,
        capsule_shape::get_supporting_vertex_impl(Ptr, Ptr, Ptr)
    ))
    .hk()
    .inputs(&SWEPT8)
    .setup(|e, c| {
        capsule_world(e);
        let shape = capsule_shape(e, ONE, [ONE, HALF, MINUS_ONE, ONE], [0, ONE, HALF, ONE]);
        let direction = block(e, 0x10, &floats(c, 0, 0, 4));
        let out = e.mem.alloc(0x10);
        vec![shape, direction, out]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_capsule_shape_convert_ids() {
    // The count; the id written each time.
    Diff::new(entry!(
        0x00d2_23f0,
        capsule_shape::convert_vertex_ids_to_vertices_impl(Ptr, Ptr, i32, Ptr)
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 2, u32::MAX]), Input::Of(&[0, 0x10])])
    .setup(|e, c| {
        capsule_world(e);
        let shape = capsule_shape(e, ONE, [ONE, HALF, MINUS_ONE, ONE], [0, ONE, HALF, ONE]);
        let ids = block(e, 8, &[c.word(1), c.word(1), c.word(1)]);
        let out = e.mem.alloc(0x40);
        vec![shape, ids, c.word(0), out]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_capsule_shape_centre() {
    Diff::new(entry!(
        0x00d2_2440,
        capsule_shape::get_centre_impl(Ptr, Ptr)
    ))
    .hk()
    .inputs(&SWEPT8)
    .setup(|e, c| {
        capsule_world(e);
        let shape = capsule_shape(
            e,
            ONE,
            floats(c, 0, 0, 4).try_into().unwrap(),
            floats(c, 0, 4, 4).try_into().unwrap(),
        );
        let out = e.mem.alloc(0x10);
        vec![shape, out]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_capsule_shape_first_vertex() {
    Diff::new(entry!(
        0x00d2_2480,
        capsule_shape::get_first_vertex(Ptr, Ptr)
    ))
    .hk()
    .inputs(&[Input::Of(&[0x1234])])
    .setup(|e, c| {
        capsule_world(e);
        let shape = capsule_shape(e, HALF, [ONE; 4], [HALF; 4]);
        let out = e.mem.alloc(0x10);
        let _ = c.word(0);
        vec![shape, out]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_capsule_shape_collision_spheres() {
    Diff::new(entry!(
        0x00d2_24a0,
        capsule_shape::get_collision_spheres_impl(Ptr, Ptr) -> Ptr
    ))
    .hk()
    .inputs(&[Input::Of(&[0x1234])])
    .setup(|e, c| {
        capsule_world(e);
        let shape = capsule_shape(e, HALF, [ONE; 4], [HALF; 4]);
        // The two spheres (0x20 bytes) go to `out` and `out + 0x10`.
        let out = e.mem.alloc(0x20);
        let _ = c.word(0);
        vec![shape, out]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_capsule_closest_point_on_segment() {
    // The point's and the segment's end points' lanes.
    Diff::new(entry!(
        0x00d2_24c0,
        capsule_shape::closest_point_on_segment(Ptr, Ptr, Ptr, Ptr)
    ))
    .hk()
    .inputs(&SWEPT8)
    .setup(|e, c| {
        world(e);
        let point = block(e, 0x10, &floats(c, 0, 0, 4));
        let a = block(e, 0x10, &floats(c, 0, 4, 4));
        let b = block(e, 0x10, &floats(c, 4, 0, 4));
        let out = e.mem.alloc(0x10);
        vec![point, a, b, out]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_capsule_shape_construct() {
    // The radius; the two vertices' w lanes.
    Diff::new(entry!(
        0x00d2_2590,
        capsule_shape::construct(Ptr, Ptr, Ptr, f32) -> Ptr
    ))
    .hk()
    .inputs(&[Input::Of(&[0x7f80_0001, 0x3f80_0000]), Input::Of(&[0, 1])])
    .setup(|e, c| {
        capsule_world(e);
        let shape = e.mem.alloc(0x40);
        let a = block(e, 0x10, &[ONE, HALF, MINUS_ONE, c.word(1)]);
        let b = block(e, 0x10, &[0, ONE, HALF, c.word(1)]);
        vec![shape, a, b, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_capsule_closest_points_wrapper() {
    // The four input pointers' first words; the helper's result words.
    Diff::new(entry!(
        0x00d2_2700,
        capsule_shape::closest_points_wrapper(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .hk()
    .inputs(&[Input::Of(&[0x1111, 0x2222]), Input::Of(&[0x3333])])
    .setup(|e, c| {
        world(e);
        // The helper writes its 0x30-byte result: three floats (the first a signalling
        // NaN), then two vectors.
        e.register(0x00d2_31b0, move |e, a| {
            let out = a[4];
            e.mem.set_u32(out, 0x7f80_0001);
            e.mem.set_u32(out + 4, a[0]);
            e.mem.set_u32(out + 8, a[1]);
            for lane in 0..4u32 {
                e.mem.set_u32(out + 0x10 + 4 * lane, a[2] + lane);
                e.mem.set_u32(out + 0x20 + 4 * lane, a[3] + lane);
            }
            ret(0)
        });
        let first = block(e, 0x10, &[c.word(0), 1, 2, 3]);
        let second = block(e, 0x10, &[c.word(1), 5, 6, 7]);
        let third = block(e, 0x10, &[9, 10, 11, 12]);
        let fourth = block(e, 0x10, &[13, 14, 15, 16]);
        let outs: Vec<u32> = (0..5).map(|_| e.mem.alloc(0x10)).collect();
        let mut words_in = vec![first, second, third, fourth];
        words_in.extend(outs);
        words_in
    })
    .run()
    .assert_same();
}

/// The closest points of two lines (`from + s*d` and `other + t*w`), laid out as `00d231b0`
/// does: the distance at +0, `s` at +4, `t` at +8, the points at +0x10 and +0x20. Answers
/// whether the directions are parallel.
fn closest_lines(e: &mut Engine, a: &[u32]) -> Ret {
    let v =
        |e: &Engine, base: u32| -> [f64; 3] { [0, 4, 8].map(|k| f64::from(e.mem.f32(base + k))) };
    let (p, u) = (v(e, a[0]), v(e, a[1]));
    let (q, w) = (v(e, a[2]), v(e, a[3]));
    let out = a[4];
    let dot = |x: [f64; 3], y: [f64; 3]| x[0] * y[0] + x[1] * y[1] + x[2] * y[2];
    let pq = [q[0] - p[0], q[1] - p[1], q[2] - p[2]];
    let (uu, uw, ww) = (dot(u, u), dot(u, w), dot(w, w));
    let denominator = uu * ww - uw * uw;
    let parallel = denominator == 0.0;
    let (s, t) = if parallel {
        (0.0, dot(w, pq) / ww)
    } else {
        let (pu, pw) = (dot(pq, u), dot(pq, w));
        (
            (uw * pw - ww * pu) / denominator,
            (uu * pw - uw * pu) / denominator,
        )
    };
    let first = [p[0] + s * u[0], p[1] + s * u[1], p[2] + s * u[2]];
    let second = [q[0] + t * w[0], q[1] + t * w[1], q[2] + t * w[2]];
    let gap = [
        first[0] - second[0],
        first[1] - second[1],
        first[2] - second[2],
    ];
    e.mem.set_f32(out, dot(gap, gap).sqrt() as f32);
    e.mem.set_f32(out + 4, s as f32);
    e.mem.set_f32(out + 8, t as f32);
    for k in 0..3u32 {
        e.mem.set_f32(out + 0x10 + 4 * k, first[k as usize] as f32);
        e.mem.set_f32(out + 0x20 + 4 * k, second[k as usize] as f32);
    }
    Ret {
        eax: u32::from(parallel),
        ..Ret::default()
    }
}

/// A sphere ray cast as `hkpSphereUtil::castRayUtil` does: the rays hold the start and the end
/// relative to the sphere's centre; a segment that comes within the radius updates the output's
/// hit fraction and answers a hit in the result byte.
fn sphere_cast(e: &mut Engine, a: &[u32]) -> Ret {
    let (result, radius, rays, output) = (a[0], f32::from_bits(a[1]), a[2], a[3]);
    let start = [0, 4, 8].map(|k| f64::from(e.mem.f32(rays + k)));
    let end = [0, 4, 8].map(|k| f64::from(e.mem.f32(rays + 0x10 + k)));
    let d = [end[0] - start[0], end[1] - start[1], end[2] - start[2]];
    let r = f64::from(radius);
    let a2 = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
    let b = 2.0 * (start[0] * d[0] + start[1] * d[1] + start[2] * d[2]);
    let c = start[0] * start[0] + start[1] * start[1] + start[2] * start[2] - r * r;
    let discriminant = b * b - 4.0 * a2 * c;
    let mut hit = false;
    if a2 != 0.0 && discriminant >= 0.0 {
        let t = (-b - discriminant.sqrt()) / (2.0 * a2);
        if (0.0..=1.0).contains(&t) && t < f64::from(e.mem.f32(output + 0x10)) {
            e.mem.set_f32(output + 0x10, t as f32);
            hit = true;
        }
    }
    e.mem.set_u8(result, u8::from(hit));
    ret(result)
}

#[test]
fn havok_capsule_shape_cast_ray() {
    // The capsule's two vertices, the ray's from and to, the radius, the output's hit
    // fraction and its shape key index.
    Diff::new(entry!(
        0x00d2_2760,
        capsule_shape::cast_ray_impl(Ptr, Ptr, Ptr, Ptr) -> Ptr
    ))
    .hk()
    .translation_calls_plainly(&[0x00d2_24c0, 0x00d2_2700])
    .inputs(&inputs(&[
        &SWEPT8,
        &SWEPT8,
        &SWEPT8,
        &[Input::Of(&[0, 1, 2])],
    ]))
    .max_cases(24)
    .setup(|e, c| {
        capsule_world(e);
        e.register(0x00d2_31b0, closest_lines);
        e.register(0x00cd_85c0, sphere_cast);
        e.register(0x00ec_6040, |_, a| {
            let bits = u64::from(a[0]) | (u64::from(a[1]) << 32);
            Ret {
                st0: f64::from_bits(bits).sqrt(),
                ..Ret::default()
            }
        });
        let shape = capsule_shape(
            e,
            c.f32(16).to_bits(),
            floats(c, 0, 0, 4).try_into().unwrap(),
            floats(c, 0, 4, 4).try_into().unwrap(),
        );
        let input = e.mem.alloc(0x20);
        words(e, input, &floats(c, 8, 0, 4));
        words(e, input + 0x10, &floats(c, 8, 4, 4));
        let output = e.mem.alloc(0x50);
        e.mem.set_f32(output + 0x10, c.f32(17));
        e.mem.set_u32(output + 0x40, c.word(24));
        let result = e.mem.alloc(4);
        vec![shape, result, input, output]
    })
    .run()
    .assert_same();
}

// ---- hkpCapsuleCapsuleAgent ----

/// A body (0x10 bytes): the shape at +0 and the motion at +8.
fn capsule_body(e: &mut Engine, shape: u32, motion: u32) -> u32 {
    let body = e.mem.alloc(0x10);
    e.mem.set_u32(body, shape);
    e.mem.set_u32(body + 8, motion);
    body
}

/// A motion: a 4-vector matrix of the given words (three rotation rows and the translation).
fn capsule_motion(e: &mut Engine, lanes: &[u32]) -> u32 {
    let motion = e.mem.alloc(0x40);
    words(e, motion, lanes);
    motion
}

/// A capsule body on a capsule shape of `radius` with a matrix from `lanes`.
fn capsule_pair_body(e: &mut Engine, radius: u32, lanes: &[u32]) -> u32 {
    let shape = capsule_shape(e, radius, [ONE, HALF, MINUS_ONE, ONE], [0, ONE, HALF, ONE]);
    let motion = capsule_motion(e, lanes);
    capsule_body(e, shape, motion)
}

#[test]
fn havok_capsule_capsule_cleanup() {
    // The id (none or some, on every other contact) and the second argument.
    Diff::new(entry!(
        0x00d3_b3d0,
        capsule_capsule_agent::cleanup(Ptr, u32)
    ))
    .hk()
    .inputs(&[Input::Of(&[0xffff, 0x1234]), Input::Of(&[0x7777])])
    .setup(|e, c| {
        world(e);
        e.register(0x0900_0014, |e, a| {
            log(e, 0x14, a[0]);
            log(e, 0x15, a[1]);
            ret(0)
        });
        e.register(0x0900_0000, |_, _| ret(0));
        let manager = object(e, 0x20, &[(0x14, 0x0900_0014)], &[]);
        let agent = object(e, 0x20, &[(0, 0x0900_0000)], &[]);
        e.mem.set_u32(agent + 8, manager);
        for index in 0..3u32 {
            let id = if index == 1 { 0xffff } else { c.word(0) as u16 };
            e.mem.set_u16(agent + 0xc + 2 * index, id);
        }
        vec![agent, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_capsule_capsule_static_get_penetrations() {
    // The two radii; the matrix lanes; the word the function ignores.
    Diff::new(entry!(
        0x00d3_b420,
        capsule_capsule_agent::static_get_penetrations(Ptr, Ptr, u32, Ptr)
    ))
    .hk()
    .inputs(&inputs(&[
        &[Input::Of(&[0x3f80_0000, 0x4000_0000])],
        &SWEPT8,
        &[Input::Of(&[0x9999])],
    ]))
    .setup(|e, c| {
        capsule_world(e);
        e.register(0x0900_0104, |e, a| {
            log(e, 0x104, a[0]);
            log(e, 0x105, a[1]);
            ret(0)
        });
        let collector = object(e, 0x10, &[(4, 0x0900_0104)], &[]);
        let lanes = floats(c, 1, 0, 16);
        let first = capsule_pair_body(e, c.word(0), &lanes[0..16]);
        let second = capsule_pair_body(e, c.word(0), &lanes[0..16]);
        vec![first, second, c.word(9), collector]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_capsule_capsule_get_penetrations() {
    // The two radii; the matrix lanes; the word the function ignores.
    Diff::new(entry!(
        0x00d3_b6d0,
        capsule_capsule_agent::get_penetrations(Ptr, Ptr, Ptr, u32, Ptr)
    ))
    .hk()
    .inputs(&inputs(&[
        &[Input::Of(&[0x3f80_0000, 0x4000_0000])],
        &SWEPT8,
        &[Input::Of(&[0x9999])],
    ]))
    .setup(|e, c| {
        capsule_world(e);
        e.register(0x0900_0104, |_, _| ret(0));
        let collector = object(e, 0x10, &[(4, 0x0900_0104)], &[]);
        let lanes = floats(c, 1, 0, 16);
        let first = capsule_pair_body(e, c.word(0), &lanes[0..16]);
        let second = capsule_pair_body(e, c.word(0), &lanes[0..16]);
        let input = block(e, 0x10, &[0, 0, c.word(9), 0]);
        vec![0x1234, first, second, input, collector]
    })
    .run()
    .assert_same();
}

/// Fills the three contacts of a manifold array: distances around the tolerance already
/// stored (below it for the first, at it for the second, above for the third), the contact
/// words numbered by slot, and answers 0.
fn manifold_caps(e: &mut Engine, a: &[u32]) -> Ret {
    let contacts = a[4];
    for slot in 0..3u32 {
        let at = contacts + 0x20 * slot;
        let tolerance = e.mem.f32(at + 0x1c);
        let distance = match slot {
            0 => tolerance - 1.0,
            1 => tolerance,
            _ => tolerance + 1.0,
        };
        e.mem.set_f32(at + 0x1c, distance);
        for word in 0..8u32 {
            e.mem.set_u32(at + 4 * word, 0x1000 * slot + word);
        }
    }
    ret(0)
}

#[test]
fn havok_capsule_capsule_manifold_fragment() {
    // The tolerance word; the radius words; the matrix lanes.
    Diff::new(entry!(
        0x00d3_b6f0,
        capsule_capsule_agent::manifold_fragment(Ptr, Ptr, Ptr, Ptr) -> u32
    ))
    .hk()
    .inputs(&inputs(&[
        &[Input::Of(&[0x3f80_0000, 0x7f80_0001])],
        &[Input::Of(&[0x3f00_0000])],
        &SWEPT8,
    ]))
    .setup(|e, c| {
        capsule_world(e);
        e.register(0x00cd_58b0, manifold_caps);
        let input = block(e, 0x10, &[0, 0, c.word(0), 0]);
        let first = capsule_pair_body(e, c.word(1), &floats(c, 2, 0, 16));
        let second = capsule_pair_body(e, c.word(1), &floats(c, 2, 0, 16));
        let contacts = e.mem.alloc(0x60);
        vec![first, input, contacts, second]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_capsule_capsule_closest_point_fragment() {
    // The tolerance word; the radius words; the matrix lanes.
    Diff::new(entry!(
        0x00d3_b8e0,
        capsule_capsule_agent::closest_point_fragment(Ptr, Ptr, Ptr, Ptr) -> u32
    ))
    .hk()
    .inputs(&inputs(&[
        &[Input::Of(&[0x3f80_0000, 0x7f80_0001])],
        &[Input::Of(&[0x3f00_0000])],
        &SWEPT8,
    ]))
    .setup(|e, c| {
        capsule_world(e);
        e.register(0x00cd_6260, |e, a| {
            let out = a[5];
            e.mem.set_u32(out, a[4]);
            ret(a[0] & 1)
        });
        let input = block(e, 0x10, &[0, 0, c.word(0), 0]);
        let first = capsule_pair_body(e, c.word(1), &floats(c, 2, 0, 16));
        let second = capsule_pair_body(e, c.word(1), &floats(c, 2, 0, 16));
        let out = e.mem.alloc(0x30);
        vec![first, second, input, out]
    })
    .run()
    .assert_same();
}

/// The closest point helper stand-in: writes the tolerance into the contact and answers a
/// status the frame's first word decides (even: found, odd: not).
fn closest_point_caps(e: &mut Engine, a: &[u32]) -> Ret {
    let frame = a[0];
    e.mem.set_u32(a[5], a[4]);
    ret(e.mem.u32(frame) & 1)
}

#[test]
fn havok_capsule_capsule_get_closest_points() {
    // The tolerance word; the radius words; the matrix lanes; the first frame word.
    Diff::new(entry!(
        0x00d3_baf0,
        capsule_capsule_agent::get_closest_points_agent(Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .hk()
    .inputs(&inputs(&[
        &[Input::Of(&[0x3f80_0000, 0x7f80_0001])],
        &[Input::Of(&[0x3f00_0000])],
        &SWEPT8,
    ]))
    .setup(|e, c| {
        capsule_world(e);
        e.register(0x00cd_6260, closest_point_caps);
        e.register(0x0900_0104, |e, a| {
            log(e, 0x104, a[0]);
            log(e, 0x105, e.mem.u32(a[0] + 0x20));
            log(e, 0x106, e.mem.u32(a[0] + 0x24));
            ret(0)
        });
        let collector = object(e, 0x10, &[(4, 0x0900_0104)], &[]);
        let input = block(e, 0x10, &[c.f32(2).to_bits(), 0, c.word(0), 0]);
        let first = capsule_pair_body(e, c.word(1), &floats(c, 2, 0, 16));
        let second = capsule_pair_body(e, c.word(1), &floats(c, 2, 0, 16));
        vec![0x1234, first, second, input, collector]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_capsule_capsule_get_closest_points_static() {
    // The tolerance word; the radius words; the matrix lanes; the first frame word.
    Diff::new(entry!(
        0x00d3_bd80,
        capsule_capsule_agent::get_closest_points_static(Ptr, Ptr, Ptr, Ptr)
    ))
    .hk()
    .inputs(&inputs(&[
        &[Input::Of(&[0x3f80_0000, 0x7f80_0001])],
        &[Input::Of(&[0x3f00_0000])],
        &SWEPT8,
    ]))
    .setup(|e, c| {
        capsule_world(e);
        e.register(0x00cd_6260, closest_point_caps);
        e.register(0x0900_0104, |_, _| ret(0));
        let collector = object(e, 0x10, &[(4, 0x0900_0104)], &[]);
        let input = block(e, 0x10, &[c.f32(2).to_bits(), 0, c.word(0), 0]);
        let first = capsule_pair_body(e, c.word(1), &floats(c, 2, 0, 16));
        let second = capsule_pair_body(e, c.word(1), &floats(c, 2, 0, 16));
        vec![first, second, input, collector]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_capsule_capsule_register_agent() {
    // The dispatcher.
    Diff::new(entry!(
        0x00d3_c010,
        capsule_capsule_agent::register_agent(Ptr)
    ))
    .hk()
    .inputs(&[Input::Of(&[0x1234])])
    .setup(|e, c| {
        world(e);
        e.register(0x00cf_bbe0, |e, a| {
            log(e, 0xbbe0, a[0]);
            log(e, 0xbbe1, a[2]);
            log(e, 0xbbe2, a[3]);
            for word in 0..6u32 {
                log(e, 0xbbe3, e.mem.u32(a[1] + 4 * word));
            }
            ret(0)
        });
        vec![c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_capsule_capsule_process_collision() {
    // The tolerance word; the radius words; the matrix lanes; the ids of the three contacts.
    Diff::new(entry!(
        0x00d3_c060,
        capsule_capsule_agent::process_collision(Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .hk()
    .inputs(&inputs(&[
        &[Input::Of(&[0x3f80_0000, 0x7f80_0001])],
        &[Input::Of(&[0x3f00_0000])],
        &SWEPT8,
        &[Input::Of(&[0xffff, 0x0042])],
    ]))
    .setup(|e, c| {
        capsule_world(e);
        e.register(0x00cd_58b0, manifold_caps);
        e.register(0x0900_0030, |e, a| {
            log(e, 0x30, a[0]);
            log(e, 0x31, a[1]);
            log(e, 0x32, a[2]);
            log(e, 0x33, a[3]);
            log(e, 0x34, a[4]);
            log(e, 0x35, a[5]);
            ret(0x0042)
        });
        e.register(0x0900_0050, |e, a| {
            log(e, 0x50, a[0]);
            log(e, 0x51, a[1]);
            ret(0)
        });
        let manager = object(e, 0x40, &[(0x30, 0x0900_0030), (0x50, 0x0900_0050)], &[]);
        e.register(0x0900_0000, |_, _| ret(0));
        let agent = object(e, 0x20, &[(0, 0x0900_0000)], &[]);
        e.mem.set_u32(agent + 8, manager);
        for index in 0..3u32 {
            e.mem.set_u16(agent + 0xc + 2 * index, c.word(10) as u16);
        }
        let input = block(e, 0x10, &[0, 0, c.word(0), 0]);
        let first = capsule_pair_body(e, c.word(1), &floats(c, 2, 0, 16));
        let second = capsule_pair_body(e, c.word(1), &floats(c, 2, 0, 16));
        let free = e.mem.alloc(0x100);
        let output = block(e, 8, &[free, 0x7777]);
        vec![agent, first, second, input, output]
    })
    .run()
    .assert_same();
}

// ---- hkCapsuleTriangleAgent3 ----

#[test]
fn havok_capsule_triangle_agent3_process() {
    // The tolerance; whether the output has a request list; the contact manager's slot
    // 0x10 and 0xC answers; the triangle shape's slot 0x40 answer; the three ids.
    Diff::new(entry!(
        0x00d3_9390,
        capsule_triangle_agent3::process(Ptr, Ptr, Ptr, Ptr, Ptr) -> u32
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0x3f00_0000, 0x4000_0000, 0xbf80_0000]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0x0042, 0xffff]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0xffff, 0x0042]),
    ])
    .max_cases(32)
    .setup(|e, c| {
        capsule_world(e);
        let manager_ten = c.word(2);
        let manager_twelve = c.word(3);
        let shape_answer = c.word(4);
        // The tolerance the utility's stand-in reads back, at a fixed word.
        e.mem.set_f32(LOG + 0x3f90, f32::from_bits(c.word(0)));
        e.register(0x00cd_6520, |e, a| {
            let (contacts, cache_out) = (a[7], a[8]);
            let tolerance = e.mem.f32(LOG + 0x3f90);
            for n in 0..3u32 {
                let at = contacts + 0x20 * n;
                for k in 0..4u32 {
                    e.mem.set_u32(at + 4 * k, 0x1000 * n + k);
                    e.mem.set_u32(at + 0x10 + 4 * k, 0x2000 * n + k);
                }
                let gap = tolerance * (0.5 + 0.5 * n as f32);
                e.mem.set_f32(at + 0x1c, gap);
                e.mem.set_u8(cache_out + 8 * n, 2 * n as u8);
                e.mem.set_u16(cache_out + 8 * n + 2, 0x77);
            }
            ret(0)
        });
        e.mem.set_u32(LOG + 0x3f94, manager_ten);
        e.mem.set_u32(LOG + 0x3f98, manager_twelve);
        e.mem.set_u32(LOG + 0x3f9c, shape_answer);
        e.register(0x0900_0010, |e, _| ret(e.mem.u32(LOG + 0x3f94)));
        e.register(0x0900_000c, |e, _| ret(e.mem.u32(LOG + 0x3f98)));
        e.register(0x0900_0014, |e, a| {
            log(e, 0x14, a[0]);
            log(e, 0x15, a[1]);
            ret(0)
        });
        e.register(0x0900_0040, |e, _| ret((e.mem.u32(LOG + 0x3f90) >> 1) & 3));
        let manager = object(
            e,
            0x40,
            &[(0x10, 0x0900_0010), (0xc, 0x0900_000c), (0x14, 0x0900_0014)],
            &[],
        );
        let shape_a = capsule_shape(e, ONE, [ONE; 4], [0; 4]);
        let shape_b = object(e, 0x80, &[(0x40, 0x0900_0040)], &[]);
        words(e, shape_b + 0x20, &[ONE, HALF, MINUS_ONE, 0]);
        words(e, shape_b + 0x30, &[0, ONE, HALF, 0]);
        words(e, shape_b + 0x40, &[MINUS_ONE, 0, ONE, 0]);
        let body = |e: &mut Engine, shape: u32| {
            let motion = e.mem.alloc(0x40);
            for at in [0, 0x10, 0x20] {
                words(e, motion + at, &[ONE, 0, 0, 0]);
            }
            words(e, motion + 0x30, &[0, 0, 0, ONE]);
            capsule_body(e, shape, motion)
        };
        let first = body(e, shape_a);
        let second = body(e, shape_b);
        let object = e.mem.alloc(0x20);
        e.mem.set_f32(object + 8, f32::from_bits(c.word(0)));
        let input = block(e, 0x20, &[first, second, 0, object]);
        e.mem.set_u32(input + 0x10, manager);
        let counts = block(e, 8, &[0, 0, 0xaa, 0]);
        let ids = block(e, 0x20, &[c.word(5), c.word(5), c.word(5)]);
        let closest = e.mem.alloc(0x10);
        let output = e.mem.alloc(0x4000);
        let records = e.mem.alloc(0x200);
        e.mem.set_u32(output, records);
        e.mem.set_u32(output + 4, 0x3333);
        if c.word(1) == 1 {
            let list = e.mem.alloc(0x40);
            let request = e.mem.alloc(0x40);
            let slot = e.mem.alloc(0x20);
            e.mem.set_u32(list, request);
            e.mem.set_u32(list + 4, slot);
            e.mem.set_u32(output + 0x3080, list);
        }
        vec![input, counts, ids, closest, output]
    })
    .run()
    .assert_same();
}

// ---- hkpCapsuleTriangleAgent ----

/// A body on `shape` with a motion whose four rows are `lanes`.
fn triangle_body(e: &mut Engine, shape: u32, lanes: &[u32]) -> u32 {
    let motion = e.mem.alloc(0x40);
    for (row, at) in [0u32, 0x10, 0x20, 0x30].into_iter().enumerate() {
        words(e, motion + at, &lanes[4 * row..4 * row + 4]);
    }
    capsule_body(e, shape, motion)
}

/// A triangle shape (0x60 bytes) with the given real vtable slots and its vertices.
fn triangle_shape(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let shape = object(e, 0x60, slots, &[]);
    words(e, shape + 0x20, &[ONE, HALF, MINUS_ONE, 0]);
    words(e, shape + 0x30, &[0, ONE, HALF, 0]);
    words(e, shape + 0x40, &[MINUS_ONE, 0, ONE, 0]);
    e.mem.set_f32(shape + 0x10, 0.5);
    shape
}

/// The capsule-vs-triangle utility stand-in: three contacts (gaps below, at and above the
/// tolerance at `LOG + 0x3f90`, the first one's normal lane 3 the smallest), feature kinds
/// 2, 1 and 0, and the feature entries' words.
fn caps_vs_tri(e: &mut Engine, a: &[u32]) -> Ret {
    let (out, features) = (a[7], a[8]);
    let tolerance = e.mem.f32(LOG + 0x3f90);
    for n in 0..3u32 {
        let at = out + 0x20 * n;
        for k in 0..4u32 {
            e.mem.set_u32(at + 4 * k, 0x1000 * n + k);
            e.mem.set_u32(at + 0x10 + 4 * k, 0x2000 * n + k);
        }
        let gap = tolerance * (n as f32 - 1.0);
        e.mem.set_f32(at + 0x1c, gap);
        if features != 0 {
            e.mem.set_u8(features + 8 * n, 2 - n as u8);
            e.mem.set_u16(features + 8 * n + 2, 0x33);
        }
    }
    ret(0)
}

/// The pair fixture: input block (two bodies, a word, the manager), the two bodies and a
/// triangle shape whose slot 0x40 answers the word at `LOG + 0x3f9c`.
fn triangle_pair(e: &mut Engine, c: &Case) -> (u32, u32, u32) {
    let manager = object(e, 0x40, &[(0x30, 0x0900_0030), (0x50, 0x0900_0050)], &[]);
    let shape_a = capsule_shape(e, ONE, [ONE, HALF, MINUS_ONE, ONE], [0, ONE, HALF, ONE]);
    let shape_b = triangle_shape(e, &[(0x40, 0x0900_0040)]);
    let first = triangle_body(e, shape_a, &floats(c, 1, 0, 16));
    let second = triangle_body(e, shape_b, &floats(c, 1, 0, 16));
    let input = block(e, 0x20, &[first, second, c.word(0), manager]);
    (input, first, second)
}

/// The contact manager's doubles and the triangle shape's: the slot addresses are those of
/// the objects `triangle_pair` and the tests make.
fn triangle_doubles(e: &mut Engine, word: u32) {
    // The tolerance the utility's stand-in reads back, and the words it derives.
    e.mem.set_u32(LOG + 0x3f90, word);
    e.register(0x00cd_6520, caps_vs_tri);
    e.register(0x0900_0030, |e, a| {
        log(e, 0x30, a[0]);
        log(e, 0x31, a[1]);
        log(e, 0x32, a[2]);
        log(e, 0x33, a[3]);
        log(e, 0x34, a[4]);
        log(e, 0x35, a[5]);
        ret(0x0042)
    });
    e.register(0x0900_0050, |e, a| {
        log(e, 0x50, a[0]);
        log(e, 0x51, a[1]);
        ret(0)
    });
    e.register(0x0900_0040, |e, a| {
        for w in a.iter().take(7) {
            log(e, 0x40, *w);
        }
        for k in 0..4u32 {
            log(e, 0x41, e.mem.u32(a[7] + 4 * k));
        }
        ret(e.mem.u32(LOG + 0x3f9c))
    });
}

#[test]
fn havok_capsule_triangle_cleanup() {
    // The id (none or some, on every other contact) and the second argument.
    Diff::new(entry!(
        0x00d3_9930,
        capsule_triangle_agent::cleanup(Ptr, u32)
    ))
    .hk()
    .translation_calls_plainly(&[0x00d3_b3d0])
    .inputs(&[Input::Of(&[0xffff, 0x1234]), Input::Of(&[0x7777])])
    .setup(|e, c| {
        world(e);
        e.register(0x0900_0014, |e, a| {
            log(e, 0x14, a[0]);
            log(e, 0x15, a[1]);
            ret(0)
        });
        e.register(0x0900_0000, |_, _| ret(0));
        let manager = object(e, 0x20, &[(0x14, 0x0900_0014)], &[]);
        let agent = object(e, 0x20, &[(0, 0x0900_0000)], &[]);
        e.mem.set_u32(agent + 8, manager);
        for index in 0..3u32 {
            let id = if index == 1 { 0xffff } else { c.word(0) as u16 };
            e.mem.set_u16(agent + 0xc + 2 * index, id);
        }
        vec![agent, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_capsule_triangle_collide_fragment() {
    // The tolerance; the matrix lanes; the cache and the search flag.
    Diff::new(entry!(
        0x00d3_99f0,
        capsule_triangle_agent::collide_fragment(Ptr, Ptr, Ptr, u32, u32, u32)
    ))
    .hk()
    .inputs(&inputs(&[
        &[Input::Of(&[0x3f00_0000, 0x7f80_0001])],
        &SWEPT8,
    ]))
    .setup(|e, c| {
        capsule_world(e);
        e.register(0x00cd_6520, caps_vs_tri);
        let manager = e.mem.alloc(0x10);
        let shape_a = capsule_shape(e, ONE, [ONE, HALF, MINUS_ONE, ONE], [0, ONE, HALF, ONE]);
        let shape_b = triangle_shape(e, &[]);
        let first = triangle_body(e, shape_a, &floats(c, 1, 0, 16));
        let second = triangle_body(e, shape_b, &floats(c, 1, 0, 16));
        let input = block(e, 0x20, &[first, second, c.word(0), manager]);
        let cache = e.mem.alloc(0x20);
        vec![first, second, input, cache, 1, e.mem.alloc(0x60)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_capsule_triangle_create_agent() {
    // The manager; the collidable.
    Diff::new(entry!(
        0x00d3_9980,
        capsule_triangle_agent::create_agent(u32, u32, u32, u32) -> u32
    ))
    .hk()
    .inputs(&[Input::Of(&[0x1234, 0x5678]), Input::Of(&[0x9999])])
    .setup(|e, c| {
        world(e);
        let router = hk_router(e);
        let block = e.mem.alloc(0x40);
        let allocator = object(e, 0x20, &[], &[block]);
        e.mem.set_u32(router + 0x10, allocator);
        e.register(0x00cd_72a0, |e, a| {
            log(e, 0x72a0, a[0]);
            log(e, 0x72a1, a[1]);
            ret(0)
        });
        let body = e.mem.alloc(0x10);
        e.mem.set_u32(body, c.word(0));
        vec![body, 0x1111, 0x2222, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_capsule_triangle_closest_point_fragment() {
    // The tolerance; the matrix lanes; the input's flag word.
    Diff::new(entry!(
        0x00d3_9bf0,
        capsule_triangle_agent::closest_point_fragment(Ptr, Ptr, Ptr, u32, Ptr) -> u32
    ))
    .hk()
    .inputs(&inputs(&[
        &[Input::Of(&[0x3f00_0000, 0x7f80_0001])],
        &SWEPT8,
        &[Input::Of(&[0, 1])],
    ]))
    .setup(|e, c| {
        capsule_world(e);
        triangle_doubles(e, c.word(0));
        let (input, first, second) = triangle_pair(e, c);
        let capsule = e.mem.u32(first);
        let capsule_table = vtable(e, &[(0x40, 0x0900_0040)]);
        e.mem.set_u32(capsule, capsule_table);
        e.mem.set_u32(input + 4, c.word(9));
        let cache = e.mem.alloc(0x20);
        let out = e.mem.alloc(0x20);
        vec![first, second, input, cache, out]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_capsule_triangle_get_closest_points() {
    // The tolerance; the matrix lanes; the input's flag word.
    Diff::new(entry!(
        0x00d3_9ef0,
        capsule_triangle_agent::get_closest_points(Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .hk()
    .inputs(&inputs(&[
        &[Input::Of(&[0x3f00_0000, 0x7f80_0001])],
        &SWEPT8,
        &[Input::Of(&[0, 1])],
    ]))
    .setup(|e, c| {
        capsule_world(e);
        triangle_doubles(e, c.word(0));
        let (input, first, second) = triangle_pair(e, c);
        let capsule = e.mem.u32(first);
        let capsule_table = vtable(e, &[(0x40, 0x0900_0040)]);
        e.mem.set_u32(capsule, capsule_table);
        e.mem.set_u32(input + 4, c.word(9));
        e.register(0x0900_0104, |e, a| {
            for k in 0..8u32 {
                log(e, 0x104, e.mem.u32(a[0] + 4 * k));
            }
            ret(0)
        });
        let collector = object(e, 0x10, &[(4, 0x0900_0104)], &[]);
        let agent = e.mem.alloc(0x40);
        vec![agent, first, second, input, collector]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_capsule_triangle_get_closest_points_static() {
    // The tolerance; the matrix lanes; the input's flag word.
    Diff::new(entry!(
        0x00d3_a280,
        capsule_triangle_agent::closest_points_static(Ptr, Ptr, Ptr, Ptr)
    ))
    .hk()
    .inputs(&inputs(&[
        &[Input::Of(&[0x3f00_0000, 0x7f80_0001])],
        &SWEPT8,
        &[Input::Of(&[0, 1])],
    ]))
    .setup(|e, c| {
        capsule_world(e);
        triangle_doubles(e, c.word(0));
        let (input, first, second) = triangle_pair(e, c);
        let capsule = e.mem.u32(first);
        let capsule_table = vtable(e, &[(0x40, 0x0900_0040)]);
        e.mem.set_u32(capsule, capsule_table);
        e.mem.set_u32(input + 4, c.word(9));
        e.register(0x00cd_72a0, |_, _| ret(0));
        e.register(0x0900_0104, |_, _| ret(0));
        let collector = object(e, 0x10, &[(4, 0x0900_0104)], &[]);
        vec![first, second, input, collector]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_capsule_triangle_get_penetrations() {
    // The tolerance; the matrix lanes.
    Diff::new(entry!(
        0x00d3_a620,
        capsule_triangle_agent::get_penetrations(Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .hk()
    .inputs(&inputs(&[
        &[Input::Of(&[0x3f00_0000, 0xbf00_0000])],
        &SWEPT8,
    ]))
    .setup(|e, c| {
        capsule_world(e);
        triangle_doubles(e, c.word(0));
        let (input, first, second) = triangle_pair(e, c);
        e.register(0x0900_0104, |e, a| {
            log(e, 0x104, a[0]);
            log(e, 0x105, a[1]);
            ret(0)
        });
        let collector = object(e, 0x10, &[(4, 0x0900_0104)], &[]);
        let agent = e.mem.alloc(0x40);
        vec![agent, first, second, input, collector]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_capsule_triangle_get_penetrations_static() {
    // The tolerance; the matrix lanes.
    Diff::new(entry!(
        0x00d3_a8c0,
        capsule_triangle_agent::penetrations_static(Ptr, Ptr, Ptr, Ptr)
    ))
    .hk()
    .inputs(&inputs(&[
        &[Input::Of(&[0x3f00_0000, 0xbf00_0000])],
        &SWEPT8,
    ]))
    .setup(|e, c| {
        capsule_world(e);
        triangle_doubles(e, c.word(0));
        let (input, first, second) = triangle_pair(e, c);
        e.register(0x00cd_72a0, |_, _| ret(0));
        e.register(0x0900_0104, |_, _| ret(0));
        let collector = object(e, 0x10, &[(4, 0x0900_0104)], &[]);
        vec![first, second, input, collector]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_capsule_triangle_fill_entries() {
    // The entry's words before it is filled.
    Diff::new(entry!(
        0x00d3_ab60,
        capsule_triangle_agent::fill_direct_entry(Ptr)
    ))
    .hk()
    .inputs(&[Input::Of(&[0x1111])])
    .setup(|e, c| {
        world(e);
        let entry = block(e, 0x14, &[0xaaaa_aaaa; 5]);
        let _ = c.word(0);
        vec![entry]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d3_ab90,
        capsule_triangle_agent::fill_symmetric_entry(Ptr)
    ))
    .hk()
    .inputs(&[Input::Of(&[0x1111])])
    .setup(|e, c| {
        world(e);
        let entry = block(e, 0x14, &[0xaaaa_aaaa; 5]);
        let _ = c.word(0);
        vec![entry]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_capsule_triangle_register_agents() {
    // The dispatcher.
    Diff::new(entry!(
        0x00d3_abc0,
        capsule_triangle_agent::register_agent(Ptr)
    ))
    .hk()
    .inputs(&[Input::Of(&[0x1234])])
    .setup(|e, c| {
        world(e);
        e.register(0x00cf_bbe0, |e, a| {
            log(e, 0xbbe0, a[0]);
            log(e, 0xbbe1, a[2]);
            log(e, 0xbbe2, a[3]);
            for word in 0..6u32 {
                log(e, 0xbbe3, e.mem.u32(a[1] + 4 * word));
            }
            ret(0)
        });
        vec![c.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d3_ac20,
        capsule_triangle_agent::register_agent_other(Ptr)
    ))
    .hk()
    .inputs(&[Input::Of(&[0x1234])])
    .setup(|e, c| {
        world(e);
        e.register(0x00cf_bcc0, |e, a| {
            log(e, 0xbcc0, a[0]);
            log(e, 0xbcc1, a[2]);
            log(e, 0xbcc2, a[3]);
            for word in 0..6u32 {
                log(e, 0xbcc3, e.mem.u32(a[1] + 4 * word));
            }
            ret(0)
        });
        vec![c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_capsule_triangle_symmetric_linear_cast() {
    // The path vector's lanes; whether the start collector is null.
    Diff::new(entry!(
        0x00d3_ac80,
        capsule_triangle_agent::symmetric_linear_cast_capsule_triangle(Ptr, Ptr, Ptr, u32, u32)
    ))
    .hk()
    .inputs(&inputs(&[&SWEPT8, &[Input::Of(&[0, 1])]]))
    .setup(|e, c| {
        capsule_world(e);
        e.register(0x00da_f8e0, |e, a| {
            for w in a.iter().take(5) {
                log(e, 0xf8e0, *w);
            }
            // The copy's path vector and the two collectors' words.
            for lane in 0..4u32 {
                log(e, 0xf8e1, e.mem.u32(a[2] + 0x50 + 4 * lane));
                log(e, 0xf8e2, e.mem.u32(a[3] + 4 * lane));
            }
            log(e, 0xf8e3, e.mem.u32(a[3] + 0x20));
            if a[4] != 0 {
                log(e, 0xf8e4, e.mem.u32(a[4] + 0x20));
            }
            ret(0)
        });
        let body = |e: &mut Engine| {
            let shape = capsule_shape(e, ONE, [ONE; 4], [0; 4]);
            let motion =
                capsule_motion(e, &[ONE, 0, 0, 0, 0, ONE, 0, 0, 0, 0, ONE, 0, 0, 0, 0, ONE]);
            capsule_body(e, shape, motion)
        };
        let first = body(e);
        let second = body(e);
        let input = block(e, 0x70, &floats(c, 0, 0, 16));
        let start = if c.word(8) == 1 { e.mem.alloc(0x10) } else { 0 };
        vec![first, second, input, 0x5555, start]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_capsule_triangle_process_collision() {
    // The tolerance; the matrix lanes; the ids of the three contacts.
    Diff::new(entry!(
        0x00d3_ad70,
        capsule_triangle_agent::process_collision(Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .hk()
    .inputs(&inputs(&[
        &[Input::Of(&[0x3f00_0000, 0x7f80_0001])],
        &SWEPT8,
        &[Input::Of(&[0xffff, 0x0042])],
    ]))
    .setup(|e, c| {
        capsule_world(e);
        triangle_doubles(e, c.word(0));
        let (input, first, second) = triangle_pair(e, c);
        e.register(0x0900_0000, |_, _| ret(0));
        let agent = object(e, 0x20, &[(0, 0x0900_0000)], &[]);
        e.mem.set_u32(agent + 8, e.mem.u32(input + 0xc));
        for index in 0..3u32 {
            e.mem.set_u16(agent + 0xc + 2 * index, c.word(9) as u16);
        }
        let output = e.mem.alloc(0x4000);
        let free = e.mem.alloc(0x200);
        e.mem.set_u32(output, free);
        e.mem.set_u32(output + 4, 0x3333);
        vec![agent, first, second, input, output]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_capsule_triangle_symmetric_queries() {
    // The tolerance; the matrix lanes.
    Diff::new(entry!(
        0x00d3_b160,
        capsule_triangle_agent::symmetric_get_penetrations(Ptr, Ptr, Ptr, Ptr, u32)
    ))
    .hk()
    .inputs(&inputs(&[
        &[Input::Of(&[0x3f00_0000, 0xbf00_0000])],
        &SWEPT8,
    ]))
    .setup(|e, c| {
        capsule_world(e);
        triangle_doubles(e, c.word(0));
        let (input, first, second) = triangle_pair(e, c);
        let agent = e.mem.alloc(0x40);
        vec![agent, first, second, input, 0x4444]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d3_b1a0,
        capsule_triangle_agent::symmetric_penetrations_static(Ptr, Ptr, Ptr, u32)
    ))
    .hk()
    .inputs(&inputs(&[
        &[Input::Of(&[0x3f00_0000, 0xbf00_0000])],
        &SWEPT8,
    ]))
    .setup(|e, c| {
        capsule_world(e);
        triangle_doubles(e, c.word(0));
        let (input, first, second) = triangle_pair(e, c);
        e.register(0x00cd_72a0, |_, _| ret(0));
        vec![first, second, input, 0x4444]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d3_b1e0,
        capsule_triangle_agent::symmetric_get_closest_points(Ptr, Ptr, Ptr, Ptr, u32)
    ))
    .hk()
    .inputs(&inputs(&[
        &[Input::Of(&[0x3f00_0000, 0x7f80_0001])],
        &SWEPT8,
        &[Input::Of(&[0, 1])],
    ]))
    .setup(|e, c| {
        capsule_world(e);
        triangle_doubles(e, c.word(0));
        let (input, first, second) = triangle_pair(e, c);
        let capsule = e.mem.u32(first);
        let capsule_table = vtable(e, &[(0x40, 0x0900_0040)]);
        e.mem.set_u32(capsule, capsule_table);
        e.mem.set_u32(input + 4, c.word(9));
        let agent = e.mem.alloc(0x40);
        vec![agent, first, second, input, 0x4444]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d3_b220,
        capsule_triangle_agent::symmetric_closest_points_static(Ptr, Ptr, Ptr, u32)
    ))
    .hk()
    .inputs(&inputs(&[
        &[Input::Of(&[0x3f00_0000, 0x7f80_0001])],
        &SWEPT8,
        &[Input::Of(&[0, 1])],
    ]))
    .setup(|e, c| {
        capsule_world(e);
        triangle_doubles(e, c.word(0));
        let (input, first, second) = triangle_pair(e, c);
        let capsule = e.mem.u32(first);
        let capsule_table = vtable(e, &[(0x40, 0x0900_0040)]);
        e.mem.set_u32(capsule, capsule_table);
        e.mem.set_u32(input + 4, c.word(9));
        e.register(0x00cd_72a0, |_, _| ret(0));
        vec![first, second, input, 0x4444]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_capsule_triangle_symmetric_process_collision() {
    // The tolerance; the matrix lanes; the ids of the three contacts.
    Diff::new(entry!(
        0x00d3_b260,
        capsule_triangle_agent::symmetric_process_collision(Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .hk()
    .inputs(&inputs(&[
        &[Input::Of(&[0x3f00_0000, 0x7f80_0001])],
        &SWEPT8,
        &[Input::Of(&[0xffff, 0x0042])],
    ]))
    .setup(|e, c| {
        capsule_world(e);
        triangle_doubles(e, c.word(0));
        let (input, first, second) = triangle_pair(e, c);
        e.register(0x0900_0000, |_, _| ret(0));
        let agent = object(e, 0x20, &[(0, 0x0900_0000)], &[]);
        e.mem.set_u32(agent + 8, e.mem.u32(input + 0xc));
        for index in 0..3u32 {
            e.mem.set_u16(agent + 0xc + 2 * index, c.word(9) as u16);
        }
        let output = e.mem.alloc(0x4000);
        let free = e.mem.alloc(0x200);
        e.mem.set_u32(output, free);
        e.mem.set_u32(output + 4, 0x3333);
        // The symmetric wrapper hands the bodies to the direct agent swapped.
        vec![agent, second, first, input, output]
    })
    .run()
    .assert_same();
}

// ---- hkBvTreeAgent3 ----

#[test]
fn havok_bv_tree_agent3_calc_statistics() {
    // The second and third words; the collector.
    Diff::new(entry!(
        0x00d2_d430,
        bv_tree_agent3::calc_statistics(u32, u32, u32, Ptr)
    ))
    .hk()
    .inputs(&[Input::Of(&[0x1111]), Input::Of(&[0x2222])])
    .setup(|e, c| {
        world(e);
        e.register(0x00d9_7250, |e, a| {
            log(e, 0x7250, a[0]);
            log(e, 0x7251, a[1]);
            log(e, 0x7252, a[2]);
            ret(0)
        });
        e.register(0x0900_0218, |_, _| ret(0));
        e.register(0x0900_021c, |_, _| ret(0));
        let collector = object(e, 0x20, &[(0x18, 0x0900_0218), (0x1c, 0x0900_021c)], &[]);
        vec![0x9999, c.word(0), c.word(1), collector]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_bv_tree_agent3_table_entries() {
    // The words of each call.
    Diff::new(entry!(
        0x00d2_d460,
        bv_tree_agent3::table_entry_20(u32, u32, u32) -> u32
    ))
    .hk()
    .inputs(&[Input::Of(&[0x1111, 0x3333]), Input::Of(&[0x2222])])
    .setup(|e, c| {
        world(e);
        e.register(0x00da_3510, |e, a| {
            log(e, 0x3510, a[0]);
            log(e, 0x3511, a[1]);
            ret(0x1234)
        });
        vec![0x9999, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d2_d480,
        bv_tree_agent3::table_entry_24(u32, u32, f32, f32, u32) -> u32
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0x1111]),
        Input::F32Swept(0x7f80_0001),
        Input::F32Swept(0x3f80_0000),
        Input::Of(&[0x2222]),
    ])
    .setup(|e, c| {
        world(e);
        e.register(0x00da_35f0, |e, a| {
            for w in a.iter().take(4) {
                log(e, 0x35f0, *w);
            }
            ret(0x4321)
        });
        vec![
            0x9999,
            c.word(0),
            c.f32(1).to_bits(),
            c.f32(2).to_bits(),
            c.word(3),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_bv_tree_agent3_jump_through_first() {
    // The inner object's slot answer and the object's first word.
    Diff::new(entry!(
        0x00d2_d4b0,
        bv_tree_agent3::jump_through_first(Ptr, u32) -> u32
    ))
    .hk()
    .inputs(&[Input::Of(&[0x1111]), Input::Of(&[0x2222, 0x3333])])
    .setup(|e, c| {
        world(e);
        e.register(0x0900_0110, |e, a| {
            log(e, 0x110, a[0]);
            log(e, 0x111, a[1]);
            ret(0x4567)
        });
        let inner = object(e, 0x20, &[(0x10, 0x0900_0110)], &[]);
        let object = block(e, 8, &[inner, c.word(1)]);
        vec![object, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_bv_tree_agent3_shape_type_word() {
    // The shape's type word and its byte at +0x10.
    Diff::new(entry!(0x00d2_d4c0, bv_tree_agent3::shape_type_word(Ptr) -> u32))
        .hk()
        .inputs(&[Input::Of(&[8, 10, 9, 0]), Input::Of(&[1, 0, 2])])
        .setup(|e, c| {
            world(e);
            let shape = e.mem.alloc(0x40);
            e.mem.set_u32(shape + 0xc, c.word(0));
            e.mem.set_u8(shape + 0x10, u8::try_from(c.word(1)).unwrap());
            e.mem.set_u32(shape + 0x18, 0x1818_1818);
            e.mem.set_u32(shape + 0x34, 0x3434_3434);
            let collidable = block(e, 8, &[shape, 0x7777]);
            vec![collidable]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_bv_tree_agent3_calc_aabb_and_query_tree() {
    // The swept floats; whether the input sweeps; whether a cached box is given and
    // contains; the hit count and limit; the buffers' owner.
    Diff::new(entry!(
        0x00d2_d4f0,
        bv_tree_agent3::calc_aabb_and_query_tree(Ptr, Ptr, u32, Ptr, Ptr, Ptr, u32, i32) -> i32
    ))
    .hk()
    .inputs(&inputs(&[
        &SWEPT8,
        &[
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1, 5, 0x1000]),
            Input::Of(&[0, 2]),
        ],
    ]))
    .max_cases(40)
    .setup(|e, c| {
        agent_world(e);
        e.map(0x0102_3000, 0x1000);
        e.map(0x0104_a000, 0x1000);
        e.mem.set_f64(0x0101_1588, 0.5);
        e.mem.set_f32(0x0102_31a8, 0.4);
        e.mem.set_f32(0x0104_a494, -2.0);
        // A's shape: its box slot writes fixed bounds.
        e.register(0x0900_001c, |e, a| {
            log(e, 0x1c, a[2]);
            log(e, 0x1c0, a[3]);
            for k in 0..8u32 {
                e.mem.set_f32(
                    a[3] + 4 * k,
                    if k < 4 {
                        1.0 + k as f32
                    } else {
                        5.0 + k as f32
                    },
                );
            }
            ret(0)
        });
        // B's shape: the tree query writes hits and answers a count.
        e.register(0x0900_0034, |e, a| {
            let count = e.mem.u32(LOG + 0x3f80);
            for k in 0..count.min(8) {
                e.mem.set_u32(a[2] + 4 * k, 100 - k);
            }
            log(e, 0x34, a[3]);
            ret(count)
        });
        // The input owner's fallback.
        e.register(0x0900_0008, |e, a| {
            for w in a.iter().take(7) {
                log(e, 0x8, *w);
            }
            ret(3)
        });
        let a_shape = object(e, 0x100, &[(0x1c, 0x0900_001c)], &[]);
        let b_shape = object(e, 0x100, &[(0x34, 0x0900_0034)], &[]);
        let a_state = block(e, 0x100, &floats(c, 0, 0, 32));
        let b_state = block(e, 0x100, &floats(c, 0, 8, 32));
        e.mem.set_f32(a_state + 0x9c, c.f32(0));
        e.mem.set_f32(a_state + 0xa0, c.f32(1));
        e.mem.set_f32(a_state + 0x50, 1.0);
        e.mem.set_f32(b_state + 0x9c, c.f32(2));
        e.mem.set_f32(b_state + 0xa0, c.f32(3));
        e.mem.set_f32(b_state + 0x5c, 0.25);
        e.mem.set_f32(b_state + 0x30, 0.5);
        e.mem.set_f32(b_state + 0x80, 1.5);
        e.mem.set_f32(b_state + 0x90, -0.5);
        let entity_a = block(e, 8, &[a_shape, 0, a_state]);
        let entity_b = block(e, 8, &[b_shape, 0, b_state]);
        let velocity = block(e, 0x10, &floats(c, 0, 16, 4));
        let owner_table = e.mem.alloc(0x40);
        e.mem.set_u32(owner_table + 8, 0x0900_0008);
        let owner = block(e, 0x20, &[0, 0, 0, owner_table]);
        let input = block(e, 0x64, &[0; 25]);
        let input_owner = if c.word(8) == 1 {
            block(e, 0x20, &[0, 0, 0, 0, 1])
        } else {
            block(e, 0x20, &[0; 8])
        };
        e.mem.set_u32(input + 0x60, input_owner);
        e.mem.set_f32(input + 8, c.f32(4));
        e.mem.set_f32(input + 0x58, 0.75);
        e.mem.set_u32(input + 0xc, owner);
        e.mem.set_u32(LOG + 0x3f80, c.word(9));
        let cached = match c.word(10) {
            0 => 0,
            1 => block(
                e,
                0x20,
                &[
                    0x0000_0000,
                    0,
                    0,
                    0,
                    0x4200_0000,
                    0x4200_0000,
                    0x4200_0000,
                    0x4200_0000,
                ],
            ),
            _ => block(
                e,
                0x20,
                &[
                    0x4000_0000,
                    0,
                    0,
                    0,
                    0x4200_0000,
                    0x4200_0000,
                    0x4200_0000,
                    0x4200_0000,
                ],
            ),
        };
        let hits = e.mem.alloc(0x100);
        vec![
            entity_a,
            entity_b,
            0x4444,
            velocity,
            input,
            cached,
            hits,
            c.word(11),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_bv_tree_agent3_fill_table() {
    // The table's bytes before it is filled.
    Diff::new(entry!(0x00d2_d9d0, bv_tree_agent3::fill_table(Ptr)))
        .hk()
        .inputs(&[Input::Of(&[0x1111])])
        .setup(|e, c| {
            world(e);
            let table = block(e, 0x40, &[0xaaaa_aaaa; 16]);
            let _ = c.word(0);
            vec![table]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_bv_tree_agent3_register_agent() {
    // The dispatcher.
    Diff::new(entry!(0x00d2_da20, bv_tree_agent3::register_agent(u32)))
        .hk()
        .inputs(&[Input::Of(&[0x1234])])
        .setup(|e, c| {
            world(e);
            e.register(0x00cf_bd60, |e, a| {
                log(e, 0xbd60, a[0]);
                log(e, 0xbd61, a[1]);
                log(e, 0xbd62, a[2]);
                log(e, 0xbd63, a[3]);
                for word in 0..13u32 {
                    log(e, 0xbd64, e.mem.u32(a[1] + 4 * word));
                }
                ret(0)
            });
            vec![c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_bv_tree_agent3_quick_sort() {
    // The array's words; the first and last index.
    Diff::new(entry!(
        0x00d2_da70,
        bv_tree_agent3::quick_sort_recursive_u32(u32, i32, i32, u32)
    ))
    .hk()
    .inputs(&[
        Input::Of(&[
            3,
            1,
            2,
            0x8000_0000,
            0xffff_ffff,
            2,
            2,
            7,
            0,
            5,
            4,
            9,
            1,
            6,
            8,
        ]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[13, 7, 5]),
        Input::Of(&[0x9999]),
    ])
    .max_cases(40)
    .setup(|e, c| {
        world(e);
        let array = e.mem.alloc(0x40);
        for index in 0..15u32 {
            let word = if c.word(0) & (1 << (index % 15)) != 0 {
                0x1000 + index
            } else {
                (index * 7) % 5
            };
            e.mem.set_u32(array + 4 * index, word);
        }
        vec![array, c.word(1), c.word(2), c.word(3)]
    })
    .run()
    .assert_same();
}

// ---- hkpCachingShapePhantom ----

/// A caching phantom (0x180 bytes) whose overlapping list holds `entries` (agent,
/// collidable) with the given capacity word and changed byte.
fn phantom(e: &mut Engine, entries: &[(u32, u32)], capacity: u32, changed: u8) -> u32 {
    let p = e.mem.alloc(0x180);
    let data = if entries.is_empty() {
        0
    } else {
        e.mem.alloc(8 * entries.len() as u32)
    };
    for (index, (agent, collidable)) in entries.iter().enumerate() {
        e.mem.set_u32(data + 8 * index as u32, *agent);
        e.mem.set_u32(data + 8 * index as u32 + 4, *collidable);
    }
    e.mem.set_u32(p + 0x160, data);
    e.mem.set_u32(p + 0x164, entries.len() as u32);
    e.mem.set_u32(p + 0x168, capacity);
    e.mem.set_u8(p + 0x16c, changed);
    p
}

/// An agent whose slots log their words.
fn logging_agent(e: &mut Engine) -> u32 {
    let mut slots = Vec::new();
    for slot in [0u32, 0xc, 0x10, 0x14, 0x1c, 0x20, 0x24, 0x28] {
        let target = 0x0900_0300 + slot;
        e.register(target, |e, a| {
            log(e, 0x300, a.first().copied().unwrap_or(0));
            log(e, 0x400, a.get(1).copied().unwrap_or(0));
            Ret::default()
        });
        slots.push((slot, target));
    }
    object(e, 0x20, &slots, &[])
}

#[test]
fn havok_caching_shape_phantom_get_type() {
    Diff::new(entry!(0x00d4_c910, caching_shape_phantom::get_type(Ptr) -> u32))
        .hk()
        .inputs(&[Input::Of(&[0x1234])])
        .setup(|_e, c| vec![c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn havok_caching_shape_phantom_get_closest_points() {
    // The collector; the input (zero means the record in the phantom).
    Diff::new(entry!(
        0x00d4_c920,
        caching_shape_phantom::get_closest_points(Ptr, Ptr, Ptr)
    ))
    .hk()
    .inputs(&[Input::Of(&[0x1111]), Input::Of(&[0, 1])])
    .setup(|e, c| {
        world(e);
        let manager = e.mem.alloc(0x100);
        e.mem.set_u32(manager + 0x78, 0x7890);
        let agent = logging_agent(e);
        let p = phantom(e, &[(agent, 0xaaaa), (agent, 0xbbbb)], 0x8000_0004, 0);
        e.mem.set_u32(p + 8, manager);
        let input = if c.word(1) == 0 { 0 } else { 0x2222 };
        vec![p, c.word(0), input]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_caching_shape_phantom_get_penetrations() {
    // The collector's stop byte after the first agent; the input.
    Diff::new(entry!(
        0x00d4_c980,
        caching_shape_phantom::get_penetrations(Ptr, Ptr, Ptr)
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .setup(|e, c| {
        world(e);
        let manager = e.mem.alloc(0x100);
        e.mem.set_u32(manager + 0x78, 0x7890);
        // The agent's slot 0xC sets the collector's stop byte for the odd case.
        e.mem.set_u32(LOG + 0x3f8c, c.word(0));
        e.register(0x0900_030c, |e, a| {
            if e.mem.u32(LOG + 0x3f8c) == 1 {
                e.mem.set_u8(a[4] + 4, 1);
            }
            ret(0)
        });
        let agent = object(e, 0x20, &[(0xc, 0x0900_030c)], &[]);
        let p = phantom(e, &[(agent, 0xaaaa), (agent, 0xbbbb)], 0x8000_0004, 0);
        e.mem.set_u32(p + 8, manager);
        let collector = e.mem.alloc(0x10);
        let input = if c.word(1) == 0 { 0 } else { e.mem.alloc(0x10) };
        vec![p, collector, input]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_caching_shape_phantom_is_overlapping_collidable_added() {
    // The collidable looked for; the list's entries.
    Diff::new(entry!(
        0x00d4_c9e0,
        caching_shape_phantom::is_overlapping_collidable_added(Ptr, Ptr, u32) -> Ptr
    ))
    .hk()
    .inputs(&[Input::Of(&[0xbbbb, 0xcccc])])
    .setup(|e, c| {
        world(e);
        let agent = e.mem.alloc(0x20);
        let p = phantom(e, &[(agent, 0xaaaa), (agent, 0xbbbb)], 0x8000_0004, 0);
        let result = e.mem.alloc(4);
        vec![p, result, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_caching_shape_phantom_update_shape_collection_filter() {
    // Whether the list is empty; the manager's record word.
    Diff::new(entry!(
        0x00d4_ca30,
        caching_shape_phantom::update_shape_collection_filter(Ptr)
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 4])])
    .setup(|e, c| {
        world(e);
        let count = c.word(0);
        let manager = e.mem.alloc(0x100);
        let record = e.mem.alloc(0x80);
        e.mem.set_u32(manager + 0x78, record);
        for word in 0..0x14u32 {
            e.mem.set_u32(record + 4 * word, 0x5000 + word);
        }
        let agent = logging_agent(e);
        let entries: Vec<(u32, u32)> = (0..count).map(|i| (agent, 0x1000 + i)).collect();
        let p = phantom(e, &entries, 0x8000_0008, 0);
        e.mem.set_u32(p + 8, manager);
        vec![p]
    })
    .run()
    .assert_same();
}

/// The exe's data the phantom's linear casts read and the stand-ins of a cast world.
fn phantom_world(e: &mut Engine) {
    agent_world(e);
    e.map(0x0104_d000, 0x1000);
    e.mem.set_f64(0x0101_1588, 0.5);
    e.mem.set_f32(0x0104_da4c, f32::from_bits(0x3400_0000));
    e.register(0x00d0_7ec0, |e, a| {
        log(e, 0x7ec0, a[0]);
        for k in 0..8u32 {
            log(e, 0x7ec1, e.mem.u32(a[1] + 4 * k));
        }
        ret(0)
    });
}

/// A phantom ready for the linear casts: the owner record, the shape owner and the two
/// vtable objects, with `agents` in the list.
fn cast_phantom(e: &mut Engine, agents: &[u32]) -> u32 {
    let record = e.mem.alloc(0x80);
    for word in 0..0x20u32 {
        e.mem.set_u32(record + 4 * word, 0x6000 + word);
    }
    e.mem.set_f32(record + 8, 1.5);
    let shape_owner = e.mem.alloc(0x80);
    e.mem.set_u32(shape_owner + 0x78, record);
    let entries: Vec<(u32, u32)> = agents
        .iter()
        .enumerate()
        .map(|(i, a)| (*a, 0x2000 + i as u32))
        .collect();
    let p = phantom(e, &entries, 0x8000_0008, 0);
    e.mem.set_u32(p + 8, shape_owner);
    let owner = object(e, 0x40, &[(0x1c, 0x0900_031c)], &[]);
    e.mem.set_u32(p + 0x10, owner);
    p
}

#[test]
fn havok_caching_shape_phantom_set_position_and_linear_cast() {
    // The from and to lanes; the two words handed on.
    Diff::new(entry!(
        0x00d4_cab0,
        caching_shape_phantom::set_position_and_linear_cast(Ptr, Ptr, Ptr, u32, u32)
    ))
    .hk()
    .inputs(&inputs(&[
        &SWEPT8,
        &SWEPT8,
        &[Input::Of(&[0x1111]), Input::Of(&[0x2222])],
    ]))
    .setup(|e, c| {
        phantom_world(e);
        e.register(0x0900_031c, |e, a| {
            log(e, 0x31c, a[1]);
            ret(0)
        });
        let agent = logging_agent(e);
        let p = cast_phantom(e, &[agent, agent]);
        let from = block(e, 0x10, &floats(c, 0, 0, 4));
        let to = block(e, 0x20, &floats(c, 0, 4, 8));
        vec![p, from, to, c.word(16), c.word(17)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_caching_shape_phantom_set_transform_and_linear_cast() {
    // The transform's twelve words; the to lanes; the two words handed on.
    Diff::new(entry!(
        0x00d4_cc50,
        caching_shape_phantom::set_transform_and_linear_cast(Ptr, Ptr, Ptr, u32, u32)
    ))
    .hk()
    .translation_calls_plainly(&[0x00d4_cab0])
    .inputs(&inputs(&[
        &SWEPT8,
        &SWEPT8,
        &[Input::Of(&[0x1111]), Input::Of(&[0x2222])],
    ]))
    .setup(|e, c| {
        phantom_world(e);
        e.register(0x0900_031c, |_, _| ret(0));
        let agent = logging_agent(e);
        let p = cast_phantom(e, &[agent]);
        let transform = block(e, 0x40, &floats(c, 0, 0, 16));
        let to = block(e, 0x20, &floats(c, 0, 16, 8));
        vec![p, transform, to, c.word(16), c.word(17)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_caching_shape_phantom_remove_overlapping_collidable() {
    // The collidable's first word; which list entry holds it (none, first, second).
    Diff::new(entry!(
        0x00d4_cca0,
        caching_shape_phantom::remove_overlapping_collidable(Ptr, Ptr)
    ))
    .hk()
    .inputs(&[Input::Of(&[0x1111, 0]), Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        world(e);
        e.register(0x00ca_9520, |e, a| {
            log(e, 0x9520, a[0]);
            log(e, 0x9521, a[1]);
            log(e, 0x9522, a[2]);
            ret(0)
        });
        let agent = logging_agent(e);
        let collidable = block(e, 0x20, &[c.word(0), 0x1234]);
        let aimed = e.mem.alloc(0x20);
        let entries = match c.word(1) {
            0 => vec![(agent, aimed), (agent, 0x7777)],
            1 => vec![(collidable, 0x7777), (agent, 0x8888)],
            _ => vec![(agent, 0x7777), (collidable, 0x8888)],
        };
        let p = phantom(e, &entries, 0x8000_0004, 0);
        vec![p, collidable]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_caching_shape_phantom_content_statistics() {
    // The collector's byte at +0x10; the capacity word's sign; the list's size.
    Diff::new(entry!(
        0x00d4_cd60,
        caching_shape_phantom::calc_content_statistics(Ptr, Ptr, u32)
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 4])])
    .setup(|e, c| {
        world(e);
        e.register(0x00d0_7cf0, |e, a| {
            log(e, 0x7cf0, a[0]);
            log(e, 0x7cf1, a[1]);
            log(e, 0x7cf2, a[2]);
            ret(0)
        });
        e.register(0x00d0_6f80, |e, a| {
            log(e, 0x6f80, a[0]);
            log(e, 0x6f81, a[1]);
            ret(0x9999)
        });
        let agent = e.mem.alloc(0x20);
        let count = c.word(0);
        let entries: Vec<(u32, u32)> = (0..count).map(|i| (agent, 0x1000 + i)).collect();
        let capacity = if c.word(0) == 1 {
            0x0000_0004
        } else {
            0x8000_0004
        };
        let p = phantom(e, &entries, capacity, 0);
        let mut slots = Vec::new();
        for slot in [0x14u32, 0x18, 0xc, 0x1c] {
            let target = 0x0900_0500 + slot;
            e.register(target, |e, a| {
                for w in a.iter().take(5) {
                    log(e, 0x500, *w);
                }
                ret(0)
            });
            slots.push((slot, target));
        }
        let collector = object(e, 0x20, &slots, &[]);
        e.mem
            .set_u8(collector + 0x10, u8::try_from(c.word(0) & 1).unwrap());
        vec![p, collector, 0x7777]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_caching_shape_phantom_construct() {
    // The shape, transform and user word.
    Diff::new(entry!(
        0x00d4_ce10,
        caching_shape_phantom::construct(Ptr, u32, u32, u32) -> Ptr
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0x1111]),
        Input::Of(&[0x2222]),
        Input::Of(&[0x3333]),
    ])
    .setup(|e, c| {
        world(e);
        e.register(0x00c9_ea40, |e, a| {
            log(e, 0xea40, a[0]);
            log(e, 0xea41, a[1]);
            log(e, 0xea42, a[2]);
            ret(0)
        });
        let p = e.mem.alloc(0x180);
        vec![p, c.word(0), c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_caching_shape_phantom_destructor() {
    // The list's size; the capacity word's sign; the allocator's answer.
    Diff::new(entry!(0x00d4_ce60, caching_shape_phantom::destructor(Ptr)))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[0, 1])])
        .setup(|e, c| {
            agent_world(e);
            e.register(0x00d0_8130, |_, _| ret(0));
            let agent = logging_agent(e);
            let count = c.word(0);
            let entries: Vec<(u32, u32)> = (0..count).map(|i| (agent, 0x1000 + i)).collect();
            let capacity = if c.word(1) == 1 {
                0x0000_0004
            } else {
                0x8000_0004
            };
            let p = phantom(e, &entries, capacity, 0);
            let allocator = object(e, 0x20, &[(0x10, 0x0900_0210)], &[]);
            e.register(0x0900_0210, |e, a| {
                log(e, 0x210, a[0]);
                log(e, 0x211, a[1]);
                ret(0)
            });
            e.mem.set_u32(LOG + 0x3f00 + 0x10, allocator);
            vec![p]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_caching_shape_phantom_add_overlapping_collidable() {
    // The collidable's first word; whether the list is full; the local's buffer word.
    Diff::new(entry!(
        0x00d4_cf10,
        caching_shape_phantom::add_overlapping_collidable(Ptr, Ptr)
    ))
    .hk()
    .inputs(&[Input::Of(&[0x1111, 0]), Input::Of(&[0, 1])])
    .setup(|e, c| {
        agent_world(e);
        e.register(0x00ca_94c0, |_, _| ret(0));
        e.register(0x00cf_a7d0, |e, a| {
            let table = 0x0700_0000;
            e.mem.set_u32(a[0], table);
            if e.mem.u32(LOG + 0x3f84) == 1 {
                e.mem.set_u32(a[0] + 0x64, 0x5000);
            }
            log(e, 0xa7d0, a[1]);
            ret(0)
        });
        // The table: the index byte and the five-word entries.
        e.map(0x0700_0000, 0x4000);
        let first = e.mem.alloc(0x40);
        let other = e.mem.alloc(0x40);
        e.mem.set_u32(first + 0xc, 1);
        e.mem.set_u32(other + 0xc, 2);
        let index_at = 0x0700_0000 + 0x1a0 + (2 << 5) + 1;
        e.mem.set_u8(index_at, 3);
        e.mem.set_u32(0x0700_0000 + 3 * 20 + 0x9a0, 0x00da_1234);
        e.register(0x00da_1234, |e, a| {
            for w in a.iter().take(4) {
                log(e, 0x1234, *w);
            }
            // The local's buffer word, which the caller frees.
            let buffer = e.mem.u32(a[2] + 0x64);
            log(e, 0x1235, buffer);
            ret(0xabcd)
        });
        let collidable = block(e, 0x20, &[first, 0, 0, other]);
        let manager = e.mem.alloc(0x100);
        let record = e.mem.alloc(0x80);
        e.mem.set_u32(manager + 0x78, record);
        let capacity = if c.word(1) == 1 {
            0x8000_0001
        } else {
            0x8000_0004
        };
        let p = phantom(e, &[(0x1111, 0x2222)], capacity, 0);
        e.mem.set_u32(p + 8, manager);
        e.mem.set_u32(p + 0x10, other);
        // The local's word at +0x84 is read after the record set-up: give it 0 or a block.
        e.mem.set_u32(LOG + 0x3f84, c.word(1));
        let allocator = object(
            e,
            0x40,
            &[
                (4, 0x0900_0704),
                (0xc, 0x0900_070c),
                (0x10, 0x0900_0710),
                (8, 0x0900_0208),
            ],
            &[],
        );
        e.register(0x0900_0704, |e, a| ret(e.mem.alloc(a[1])));
        e.register(0x0900_070c, |e, a| {
            let block = e.mem.alloc(e.mem.u32(a[1]));
            ret(block)
        });
        e.register(0x0900_0710, |_, _| ret(0));
        e.register(0x0900_0208, |_, _| ret(0));
        e.mem.set_u32(LOG + 0x3f00 + 0x10, allocator);
        vec![p, collidable]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_caching_shape_phantom_deallocate_internal_arrays() {
    // The list's size; the capacity word's sign.
    Diff::new(entry!(
        0x00d4_d030,
        caching_shape_phantom::deallocate_internal_arrays(Ptr)
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[0, 1])])
    .setup(|e, c| {
        agent_world(e);
        e.register(0x00c9_e820, |e, a| {
            log(e, 0xe820, a[0]);
            ret(0)
        });
        let count = c.word(0);
        let entries: Vec<(u32, u32)> = (0..count).map(|i| (0x1111, 0x1000 + i)).collect();
        let capacity = if c.word(1) == 1 {
            0x0000_0004
        } else {
            0x8000_0004
        };
        let p = phantom(e, &entries, capacity, 0);
        let allocator = object(e, 0x20, &[(0x10, 0x0900_0210)], &[]);
        e.register(0x0900_0210, |e, a| {
            log(e, 0x210, a[0]);
            log(e, 0x211, a[1]);
            ret(0)
        });
        e.mem.set_u32(LOG + 0x3f00 + 0x10, allocator);
        vec![p]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_caching_shape_phantom_ensure_deterministic_order() {
    // The changed byte; the list's uids.
    Diff::new(entry!(
        0x00d4_d090,
        caching_shape_phantom::ensure_deterministic_order(Ptr)
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0x10, 0x20, 0x30])])
    .setup(|e, c| {
        world(e);
        let mut entries = Vec::new();
        for index in 0..3u32 {
            let collidable = e.mem.alloc(0x20);
            let uid = match c.word(1) {
                0x10 => 3 - index,
                0x20 => (index * 2) % 3,
                _ => 1,
            };
            e.mem.set_u32(collidable + 0x14, uid);
            entries.push((0x1111 + index, collidable));
        }
        let p = phantom(e, &entries, 0x8000_0004, u8::try_from(c.word(0)).unwrap());
        vec![p]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_caching_shape_phantom_clone() {
    // The two arrays' sizes and capacities; the allocator's answers.
    Diff::new(entry!(
        0x00d4_d0d0,
        caching_shape_phantom::clone_phantom(Ptr) -> Ptr
    ))
    .hk()
    .translation_calls_plainly(&[0x00d4_ce10])
    .inputs(&[Input::Of(&[0, 2, 5])])
    .setup(|e, c| {
        agent_world(e);
        let count = c.word(0);
        let p = phantom(e, &[(0x1111, 0x2222)], 0x8000_0004, 0);
        for offset in [0x8c, 0x98] {
            let data = e.mem.alloc(0x40);
            for word in 0..count {
                e.mem.set_u32(data + 4 * word, 0x7000 + offset + word);
            }
            e.mem.set_u32(p + offset, data);
            e.mem.set_u32(p + offset + 4, count);
            e.mem.set_u32(p + offset + 8, 0x8000_0004);
        }
        let allocator = object(
            e,
            0x40,
            &[(0x10, 0x0900_0210), (0xc, 0x0900_020c), (4, 0x0900_0204)],
            &[],
        );
        e.register(0x0900_0210, |_, _| ret(0));
        e.register(0x0900_020c, |e, a| {
            let bytes = e.mem.u32(a[1]);
            e.mem.set_u32(a[1], 0x80);
            let block = e.mem.alloc(0x80);
            log(e, 0x20c, bytes);
            ret(block)
        });
        e.register(0x0900_0204, |e, _| ret(e.mem.alloc(0x170)));
        e.register(0x00c9_ea40, |_, _| ret(0));
        e.register(0x00ca_92a0, |e, a| {
            log(e, 0x92a0, a[0]);
            log(e, 0x92a1, a[1]);
            ret(0)
        });
        e.mem.set_u32(LOG + 0x3f00 + 0x10, allocator);
        vec![p]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_caching_shape_phantom_quick_sort_by_uid() {
    // The uids of the entries; the low and high index.
    Diff::new(entry!(
        0x00d4_d250,
        caching_shape_phantom::quick_sort_recursive_order_by_uid(u32, i32, i32, u32)
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 0, 2, 1, 0]),
        Input::Of(&[0, 1]),
        Input::Of(&[7, 5, 3]),
        Input::Of(&[0x9999]),
    ])
    .max_cases(40)
    .setup(|e, c| {
        world(e);
        let array = e.mem.alloc(0x40);
        for index in 0..8u32 {
            let collidable = e.mem.alloc(0x20);
            let uid = (c.word(0) >> (2 * (index % 8))) & 3;
            e.mem.set_u32(collidable + 0x14, uid);
            e.mem.set_u32(array + 8 * index, 0x100 + index);
            e.mem.set_u32(array + 8 * index + 4, collidable);
        }
        vec![array, c.word(1), c.word(2), c.word(3)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_caching_shape_phantom_deleting_destructor() {
    // Bit 0 of the flags; the list's size.
    Diff::new(entry!(
        0x00d4_d310,
        caching_shape_phantom::deleting_destructor(Ptr, u8) -> Ptr
    ))
    .hk()
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        agent_world(e);
        e.register(0x00d0_8130, |_, _| ret(0));
        let count = c.word(0);
        let agent = logging_agent(e);
        let entries: Vec<(u32, u32)> = (0..count).map(|i| (agent, 0x1000 + i)).collect();
        let p = phantom(e, &entries, 0x8000_0004, 0);
        e.mem.set_u16(p + 4, 0x1234);
        let allocator = object(e, 0x20, &[(8, 0x0900_0208)], &[]);
        e.register(0x0900_0208, |e, a| {
            log(e, 0x208, a[0]);
            log(e, 0x209, a[1]);
            ret(0)
        });
        e.mem.set_u32(LOG + 0x3f00 + 0x10, allocator);
        vec![p, c.word(0)]
    })
    .run()
    .assert_same();
}

// ---- hkpBvTreeAgent ----

/// The exe's data the bv-tree agent reads and the flags.
fn bv_world(e: &mut Engine) {
    agent_world(e);
    for page in [
        0x0102_3000,
        0x0104_a000,
        0x0104_d000,
        0x011b_4000,
        0x0126_9000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_f64(0x0101_1588, 0.5);
    e.mem.set_f32(0x0102_31a8, 0.4);
    e.mem.set_f32(0x0104_a494, -2.0);
    e.mem.set_u32(0x0104_da48, 0x7f7f_ffff);
    e.mem.set_u8(0x011b_4284, 0);
    e.mem.set_u8(0x0126_8ad4, 0);
}

/// A bv-tree agent (0x40 bytes) with `entries` (key, word, agent) at +0xC and a capacity word.
fn bv_agent(e: &mut Engine, entries: &[(u32, u32, u32)], capacity: u32) -> u32 {
    let agent = e.mem.alloc(0x40);
    // Its vtable's slot 0 (the deleting destructor `cleanup` runs).
    let table = e.mem.alloc(0x10);
    e.mem.set_u32(table, 0x0900_0000);
    e.mem.set_u32(agent, table);
    e.register(0x0900_0000, |_, _| ret(0));
    let data = if entries.is_empty() {
        0
    } else {
        e.mem.alloc(12 * entries.len() as u32)
    };
    for (index, (key, word, child)) in entries.iter().enumerate() {
        e.mem.set_u32(data + 12 * index as u32, *key);
        e.mem.set_u32(data + 12 * index as u32 + 4, *word);
        e.mem.set_u32(data + 12 * index as u32 + 8, *child);
    }
    e.mem.set_u32(agent + 0xc, data);
    e.mem.set_u32(agent + 0x10, entries.len() as u32);
    e.mem.set_u32(agent + 0x14, capacity);
    agent
}

#[test]
fn havok_bv_tree_agent_cleanup() {
    // The number of entries (every other agent null) and the argument.
    Diff::new(entry!(0x00d2_f550, bv_tree_agent::cleanup(Ptr, u32)))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[0x1111])])
        .setup(|e, c| {
            world(e);
            let agent = logging_agent(e);
            let count = c.word(0);
            let entries: Vec<(u32, u32, u32)> = (0..count)
                .map(|i| (i, i, if i % 2 == 0 { agent } else { 0 }))
                .collect();
            let a = bv_agent(e, &entries, 0x8000_0004);
            vec![a, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_bv_tree_agent_invalidate_tim() {
    // The number of entries (every other agent null) and the argument.
    Diff::new(entry!(0x00d2_f5a0, bv_tree_agent::invalidate_tim(Ptr, u32)))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[0x1111])])
        .setup(|e, c| {
            world(e);
            let agent = logging_agent(e);
            let count = c.word(0);
            let entries: Vec<(u32, u32, u32)> = (0..count)
                .map(|i| (i, i, if i % 2 == 0 { agent } else { 0 }))
                .collect();
            let a = bv_agent(e, &entries, 0x8000_0004);
            vec![a, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_bv_tree_agent_warp_time() {
    // The two times (the second swept) and the third word.
    Diff::new(entry!(
        0x00d2_f5e0,
        bv_tree_agent::warp_time(Ptr, f32, f32, u32)
    ))
    .hk()
    .inputs(&[
        Input::F32Swept(0x7f80_0001),
        Input::Of(&[0, 2]),
        Input::Of(&[0x3333]),
    ])
    .setup(|e, c| {
        world(e);
        let agent = logging_agent(e);
        let count = c.word(1);
        let entries: Vec<(u32, u32, u32)> = (0..count).map(|i| (i, i, agent)).collect();
        let a = bv_agent(e, &entries, 0x8000_0004);
        vec![a, c.f32(0).to_bits(), 0x4000_0000, c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_bv_tree_agent_calc_aabb_linear_cast() {
    // The tolerance; the matrix lanes; the sweep vector's lanes.
    Diff::new(entry!(
        0x00d2_f690,
        bv_tree_agent::calc_aabb_linear_cast(Ptr, Ptr, Ptr, Ptr)
    ))
    .hk()
    .ignore_calls(&[0x004b_4ad0])
    .inputs(&inputs(&[&[Input::Of(&[0x3f00_0000])], &SWEPT8, &SWEPT8]))
    .setup(|e, c| {
        bv_world(e);
        e.register(0x0900_001c, |e, a| {
            log(e, 0x1c, a[1]);
            for k in 0..4u32 {
                e.mem.set_f32(a[3] + 4 * k, 0.5 * k as f32);
                e.mem.set_f32(a[3] + 0x10 + 4 * k, 4.0 + k as f32);
            }
            ret(0)
        });
        let shape = object(e, 0x60, &[(0x1c, 0x0900_001c)], &[]);
        let body = |e: &mut Engine| {
            let motion = e.mem.alloc(0x40);
            capsule_body(e, shape, motion)
        };
        let first = body(e);
        let second = body(e);
        let input = block(e, 0x60, &[0; 24]);
        e.mem.set_f32(input + 8, f32::from_bits(c.word(0)));
        words(e, input + 0x50, &floats(c, 9, 0, 4));
        let aabb = e.mem.alloc(0x20);
        vec![first, second, input, aabb]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_bv_tree_agent_aabb_of_pair() {
    // The tolerance; the matrix lanes.
    Diff::new(entry!(
        0x00d2_f710,
        bv_tree_agent::aabb_of_pair(Ptr, Ptr, Ptr, Ptr)
    ))
    .hk()
    .inputs(&inputs(&[&[Input::Of(&[0x3f00_0000])], &SWEPT8]))
    .setup(|e, c| {
        bv_world(e);
        e.register(0x0900_001c, |e, a| {
            log(e, 0x1c, a[1]);
            for k in 0..4u32 {
                e.mem.set_f32(a[3] + 4 * k, 0.5 * k as f32);
                e.mem.set_f32(a[3] + 0x10 + 4 * k, 4.0 + k as f32);
            }
            ret(0)
        });
        let shape = object(e, 0x60, &[(0x1c, 0x0900_001c)], &[]);
        let body = |e: &mut Engine| {
            let motion = e.mem.alloc(0x40);
            capsule_body(e, shape, motion)
        };
        let first = body(e);
        let second = body(e);
        let input = block(e, 0x60, &[0; 24]);
        e.mem.set_f32(input + 8, f32::from_bits(c.word(0)));
        let aabb = e.mem.alloc(0x20);
        vec![first, second, input, aabb]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_bv_tree_agent_construct() {
    // The owner word.
    Diff::new(entry!(
        0x00d2_f980,
        bv_tree_agent::construct_agent(Ptr, u32) -> Ptr
    ))
    .hk()
    .inputs(&[Input::Of(&[0x1234])])
    .setup(|e, c| {
        bv_world(e);
        let agent = e.mem.alloc(0x40);
        vec![agent, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_bv_tree_agent_create() {
    // The owner; the two motion floats (the second above the first or not).
    Diff::new(entry!(
        0x00d2_f9d0,
        bv_tree_agent::create_agent(u32, u32, u32, u32) -> u32
    ))
    .hk()
    .inputs(&[Input::Of(&[0x1234])])
    .setup(|e, c| {
        bv_world(e);
        let router = hk_router(e);
        let allocator = object(e, 0x20, &[(4, 0x0900_0204)], &[]);
        e.register(0x0900_0204, |e, _| ret(e.mem.alloc(0x40)));
        e.mem.set_u32(router + 0x10, allocator);
        vec![0x1111, 0x2222, 0x3333, c.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d2_fa00,
        bv_tree_agent::create_flipped_agent(u32, u32, u32, u32) -> u32
    ))
    .hk()
    .inputs(&[Input::Of(&[0x1234])])
    .setup(|e, c| {
        bv_world(e);
        let router = hk_router(e);
        let allocator = object(e, 0x20, &[(4, 0x0900_0204)], &[]);
        e.register(0x0900_0204, |e, _| ret(e.mem.alloc(0x40)));
        e.mem.set_u32(router + 0x10, allocator);
        vec![0x1111, 0x2222, 0x3333, c.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d2_fa40,
        bv_tree_agent::create_agent_for_pair(Ptr, Ptr, u32, u32) -> u32
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0x3f80_0000, 0xbf80_0000, 0x7f80_0001]),
        Input::Of(&[0x4000_0000, 0x0000_0000]),
    ])
    .setup(|e, c| {
        bv_world(e);
        let router = hk_router(e);
        let allocator = object(e, 0x20, &[(4, 0x0900_0204)], &[]);
        e.register(0x0900_0204, |e, _| ret(e.mem.alloc(0x40)));
        e.mem.set_u32(router + 0x10, allocator);
        let state = |e: &mut Engine, value: u32| {
            let s = e.mem.alloc(0x100);
            e.mem.set_u32(s + 0xa0, value);
            s
        };
        let state_a = state(e, c.word(0));
        let state_b = state(e, c.word(1));
        let first = block(e, 0x10, &[0x1111, 0, state_a, 0]);
        let second = block(e, 0x10, &[0x2222, 0, state_b, 0]);
        vec![first, second, 0x3333, 0x4444]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_bv_tree_agent_calc_content_statistics() {
    // The number of entries; the capacity word's sign; the collector's byte at +0x10.
    Diff::new(entry!(
        0x00d2_f8f0,
        bv_tree_agent::calc_content_statistics(Ptr, Ptr, u32)
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[0, 1])])
    .setup(|e, c| {
        world(e);
        e.register(0x00d0_6f80, |e, a| {
            log(e, 0x6f80, a[0]);
            log(e, 0x6f81, a[1]);
            ret(0x9999)
        });
        let count = c.word(0);
        let entries: Vec<(u32, u32, u32)> = (0..count)
            .map(|i| (i, i, if i % 2 == 0 { 0x1111 } else { 0 }))
            .collect();
        let capacity = if c.word(1) == 1 {
            0x0000_0004
        } else {
            0x8000_0004
        };
        let a = bv_agent(e, &entries, capacity);
        let mut slots = Vec::new();
        for slot in [0x14u32, 0xc] {
            let target = 0x0900_0500 + slot;
            e.register(target, |e, a| {
                for w in a.iter().take(5) {
                    log(e, 0x500, *w);
                }
                ret(0)
            });
            slots.push((slot, target));
        }
        let collector = object(e, 0x20, &slots, &[]);
        e.mem
            .set_u8(collector + 0x10, u8::try_from(c.word(1) & 1).unwrap());
        vec![a, collector, 0x7777]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_bv_tree_agent_register() {
    // The dispatcher.
    Diff::new(entry!(0x00d3_14e0, bv_tree_agent::register_agent(Ptr)))
        .hk()
        .inputs(&[Input::Of(&[0x1234])])
        .setup(|e, c| {
            world(e);
            e.register(0x00cf_bbe0, |e, a| {
                log(e, 0xbbe0, a[0]);
                log(e, 0xbbe1, a[2]);
                log(e, 0xbbe2, a[3]);
                for word in 0..6u32 {
                    log(e, 0xbbe3, e.mem.u32(a[1] + 4 * word));
                }
                ret(0)
            });
            vec![c.word(0)]
        })
        .run()
        .assert_same();
}

/// A dispatcher table at `TABLE` with the entry for `kind` at `offset + kind * 0x14`, and the
/// agent function at `FUNCTION` logging its words.
const TABLE: u32 = 0x0800_0000;
const TABLE_FUNCTION: u32 = 0x0900_0700;
const KIND: u8 = 3;

/// The static tree query world: A and B bodies whose shapes answer through their vtables, a
/// dispatcher whose table holds the cast function, and a filter that accepts when the word at
/// `LOG + 0x3f88` says so. Returns (first, second, input, collector).
fn tree_query_world(e: &mut Engine, c: &Case) -> (u32, u32, u32, u32) {
    bv_world(e);
    e.map(TABLE, 0x2000);
    e.mem.set_u32(LOG + 0x3f88, c.word(0));
    // A's shape: its data word at +0xC is 0, so the kind byte is at TABLE + 0x1A0.
    let shape_a = object(e, 0x80, &[], &[]);
    e.mem.set_u32(shape_a + 0xc, 0);
    e.mem.set_u32(shape_a + 0x10, 0x1111);
    // B's shape: the tree query (slot 0x30), the container getter (slot 0x10).
    let shape_b = object(e, 0x80, &[(0x30, 0x0900_0030), (0x10, 0x0900_0010)], &[]);
    e.mem.set_u32(shape_b + 0xc, 0);
    e.register(0x0900_0030, |e, a| {
        let keys = a[2];
        let data = e.mem.u32(keys);
        e.mem.set_u32(data, 0x101);
        e.mem.set_u32(data + 4, 0x102);
        e.mem.set_u32(keys + 4, 2);
        ret(0)
    });
    let container = object(e, 0x40, &[(0x14, 0x0900_0014)], &[]);
    e.register(0x0900_0010, |e, _| ret(e.mem.u32(LOG + 0x3f84)));
    e.mem.set_u32(LOG + 0x3f84, container);
    let child = object(e, 0x40, &[], &[]);
    e.mem.set_u32(child + 0xc, 0);
    e.register(0x0900_0014, |e, a| {
        log(e, 0x14, a[0]);
        ret(e.mem.u32(LOG + 0x3f90))
    });
    e.mem.set_u32(LOG + 0x3f90, child);
    // The dispatcher's table entry for KIND and the function it calls.
    e.mem.set_u8(TABLE + 0x1a0, KIND);
    for offset in [0x9a4u32, 0x9a8, 0x9ac] {
        e.mem.set_u32(
            TABLE + offset + u32::from(KIND) * 0x14,
            TABLE_FUNCTION + offset,
        );
        e.register(TABLE_FUNCTION + offset, |e, a| {
            for w in a.iter().take(5) {
                log(e, 0x700, *w);
            }
            ret(0)
        });
    }
    // The filter: [input + 0xC] is the owner, its +0xC the filter object.
    e.register(0x0900_0004, |e, a| {
        e.mem
            .set_u8(a[1], u8::try_from(e.mem.u32(LOG + 0x3f88) & 1).unwrap());
        ret(a[1])
    });
    let filter_table = e.mem.alloc(0x20);
    e.mem.set_u32(filter_table + 4, 0x0900_0004);
    let filter_owner = e.mem.alloc(0x20);
    e.mem.set_u32(filter_owner + 0xc, filter_table);
    let input = block(e, 0x64, &[0; 25]);
    e.mem.set_u32(input, TABLE);
    e.mem.set_u32(input + 0xc, filter_owner);
    e.mem.set_u32(input + 8, c.f32(1).to_bits());
    let motion = e.mem.alloc(0x100);
    let first = capsule_body(e, shape_a, motion);
    let motion = e.mem.alloc(0x100);
    let second = capsule_body(e, shape_b, motion);
    let collector = block(e, 0x10, &[0, 0, 0, 0]);
    (first, second, input, collector)
}

#[test]
fn havok_bv_tree_agent_static_get_closest_points() {
    // The filter's answer; the tolerance.
    Diff::new(entry!(
        0x00d3_1110,
        bv_tree_agent::static_get_closest_points(Ptr, Ptr, Ptr, u32)
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1]), Input::F32Swept(0x3f00_0000)])
    .setup(|e, c| {
        world(e);
        let (first, second, input, collector) = tree_query_world(e, c);
        vec![first, second, input, collector]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_bv_tree_agent_static_get_penetrations() {
    // The filter's answer; the tolerance; the collector's stop byte.
    Diff::new(entry!(
        0x00d3_12f0,
        bv_tree_agent::static_get_penetrations(Ptr, Ptr, Ptr, Ptr)
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1]), Input::F32Swept(0x3f00_0000)])
    .setup(|e, c| {
        world(e);
        let (first, second, input, collector) = tree_query_world(e, c);
        e.mem
            .set_u8(collector + 4, u8::try_from(c.word(0) & 1).unwrap());
        vec![first, second, input, collector]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_bv_tree_agent_static_linear_cast() {
    // The filter's answer; the tolerance.
    Diff::new(entry!(
        0x00d3_0f50,
        bv_tree_agent::static_linear_cast(Ptr, Ptr, Ptr, u32, u32)
    ))
    .hk()
    .ignore_calls(&[0x004b_4ad0])
    .inputs(&[Input::Of(&[0, 1]), Input::F32Swept(0x3f00_0000)])
    .setup(|e, c| {
        world(e);
        let (first, second, input, _) = tree_query_world(e, c);
        vec![first, second, input, 0x5555, 0x6666]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_bv_tree_agent_forwards() {
    // The filter's answer; the tolerance.
    Diff::new(entry!(
        0x00d3_15d0,
        bv_tree_agent::get_closest_points(Ptr, Ptr, Ptr, Ptr, u32)
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1]), Input::F32Swept(0x3f00_0000)])
    .setup(|e, c| {
        world(e);
        let (first, second, input, collector) = tree_query_world(e, c);
        vec![0x1234, first, second, input, collector]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d3_15f0,
        bv_tree_agent::get_penetrations(Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .hk()
    .inputs(&[Input::Of(&[0, 1]), Input::F32Swept(0x3f00_0000)])
    .setup(|e, c| {
        world(e);
        let (first, second, input, collector) = tree_query_world(e, c);
        vec![0x1234, first, second, input, collector]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d3_15a0,
        bv_tree_agent::linear_cast(u32, Ptr, Ptr, Ptr, u32, u32)
    ))
    .hk()
    .ignore_calls(&[0x004b_4ad0])
    .inputs(&[Input::Of(&[0, 1]), Input::F32Swept(0x3f00_0000)])
    .setup(|e, c| {
        world(e);
        let (first, second, input, _) = tree_query_world(e, c);
        vec![0x1234, first, second, input, 0x5555, 0x6666]
    })
    .run()
    .assert_same();
}

/// A world for the agent's entry array work: the second body's container and tree shape, the
/// dispatcher's create table and the filter, all on fixed heap objects.
fn agent_world_for(
    e: &mut Engine,
    c: &Case,
    entries: &[(u32, u32, u32)],
) -> (u32, u32, u32, u32, u32) {
    bv_world(e);
    // The memory router's scratch stack (its word at +0 holds this base).
    e.map(0x4000_0000, 0x1000);
    e.map(TABLE, 0x2000);
    e.mem.set_u32(LOG + 0x3f88, c.word(0));
    e.mem.set_u8(0x0126_8ad4, u8::try_from(c.word(1)).unwrap());
    e.mem.set_u8(0x011b_4284, u8::try_from(c.word(2)).unwrap());
    // The agent: entries, the two bodies, the input and the output.
    let agent = bv_agent(e, entries, 0x8000_0008);
    let shape_a = object(e, 0x80, &[], &[]);
    e.mem.set_u32(shape_a + 0xc, 0);
    let shape_b = object(e, 0x80, &[(0x30, 0x0900_0030), (0x10, 0x0900_0010)], &[]);
    e.mem.set_u32(shape_b + 0xc, 0);
    let container = object(e, 0x40, &[(0x14, 0x0900_0014)], &[]);
    e.mem.set_u32(LOG + 0x3f84, container);
    let child = object(e, 0x40, &[], &[]);
    e.mem.set_u32(child + 0xc, 0);
    e.mem.set_u32(LOG + 0x3f90, child);
    e.register(0x0900_0030, |e, a| {
        let keys = a[2];
        let data = e.mem.u32(keys);
        e.mem.set_u32(data, 0x101);
        e.mem.set_u32(data + 4, 0x102);
        e.mem.set_u32(data + 8, 0x103);
        e.mem.set_u32(keys + 4, 3);
        ret(0)
    });
    e.register(0x0900_0010, |e, _| ret(e.mem.u32(LOG + 0x3f84)));
    e.register(0x0900_0014, |e, a| {
        log(e, 0x14, a[0]);
        ret(e.mem.u32(LOG + 0x3f90))
    });
    e.mem.set_u8(TABLE + 0x1a0, KIND);
    let created_agent = object(e, 0x20, &[], &[]);
    for offset in [0x9a0u32, 0x9a4, 0x9a8, 0x9ac] {
        e.mem.set_u32(
            TABLE + offset + u32::from(KIND) * 0x14,
            TABLE_FUNCTION + offset,
        );
        e.register_double(TABLE_FUNCTION + offset, move |e, a| {
            for w in a.iter().take(4) {
                log(e, 0x700, *w);
            }
            if offset == 0x9a0 {
                // The create function answers an agent the caller later calls.
                ret(created_agent)
            } else {
                ret(0x9000 + a.len() as u32)
            }
        });
    }
    e.register(0x0900_0004, |e, a| {
        e.mem
            .set_u8(a[1], u8::try_from(e.mem.u32(LOG + 0x3f88) & 1).unwrap());
        ret(a[1])
    });
    let filter_table = e.mem.alloc(0x20);
    e.mem.set_u32(filter_table + 4, 0x0900_0004);
    let filter_owner = e.mem.alloc(0x20);
    e.mem.set_u32(filter_owner + 0xc, filter_table);
    // The memory router's allocator: allocate (4), reserve (0xC), free (0x10) and the
    // availability test (0x24), which answers the word at LOG + 0x3f98 (non-zero: enough).
    let allocator = object(
        e,
        0x40,
        &[
            (4, 0x0900_0704),
            (0xc, 0x0900_070c),
            (0x10, 0x0900_0710),
            (0x24, 0x0900_0724),
        ],
        &[],
    );
    e.mem.set_u32(LOG + 0x3f00 + 0x10, allocator);
    e.register(0x0900_0704, |e, a| ret(e.mem.alloc(a[1])));
    e.register(0x0900_070c, |e, a| {
        let block = e.mem.alloc(e.mem.u32(a[1]));
        ret(block)
    });
    e.register(0x0900_0710, |_, _| ret(0));
    e.register(0x0900_0724, |e, _| ret(e.mem.u32(LOG + 0x3f98)));
    let input = block(e, 0x64, &[0; 25]);
    e.mem.set_u32(input, TABLE);
    e.mem.set_u32(input + 0xc, filter_owner);
    e.mem.set_u32(input + 8, c.f32(3).to_bits());
    let sweep_source = block(e, 0x20, &[0; 8]);
    e.mem.set_u32(input + 0x60, sweep_source);
    let motion = e.mem.alloc(0x100);
    let first = capsule_body(e, shape_a, motion);
    let motion = e.mem.alloc(0x100);
    let second = capsule_body(e, shape_b, motion);
    let output = e.mem.alloc(0x4000);
    let records = e.mem.alloc(0x400);
    e.mem.set_u32(output, records);
    e.mem.set_u32(output + 4, 0x3333);
    e.mem.set_u32(LOG + 0x3f80, agent);
    (first, second, input, output, agent)
}

#[test]
fn havok_bv_tree_agent_update_shape_collection_filter() {
    // The filter's answer; the merge flag; the cached box flag; the tolerance; the entries'
    // agents (null or real).
    Diff::new(entry!(
        0x00d2_f760,
        bv_tree_agent::update_shape_collection_filter(Ptr, Ptr, Ptr, Ptr, u32)
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::F32Swept(0x3f00_0000),
    ])
    .setup(|e, c| {
        world(e);
        let null_agent = object(e, 0x20, &[], &[]);
        e.mem.set_u32(LOG + 0x3f94, null_agent);
        e.register(0x00d1_07a0, |e, _| Ret {
            eax: e.mem.u32(LOG + 0x3f94),
            ..Ret::default()
        });
        let real_agent = logging_agent(e);
        let entries = [
            (
                1u32,
                0u32,
                if c.word(0) == 1 {
                    real_agent
                } else {
                    null_agent
                },
            ),
            (2, 0, null_agent),
            (3, 0, real_agent),
        ];
        let (first, second, input, _, agent) = agent_world_for(e, c, &entries);
        vec![agent, first, second, input, 0x7777]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_bv_tree_agent_prepare_collision_partners() {
    // The filter's answer; the merge flag; the cached box flag; the tolerance; whether the
    // allocator has room.
    Diff::new(entry!(
        0x00d2_fac0,
        bv_tree_agent::prepare_collision_partners(Ptr, Ptr, Ptr, Ptr, u32)
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::F32Swept(0x3f00_0000),
    ])
    .setup(|e, c| {
        world(e);
        let null_agent = object(e, 0x20, &[], &[]);
        e.mem.set_u32(LOG + 0x3f94, null_agent);
        e.register(0x00d1_07a0, |e, _| Ret {
            eax: e.mem.u32(LOG + 0x3f94),
            ..Ret::default()
        });
        let real_agent = logging_agent(e);
        let entries = [
            (
                1u32,
                0u32,
                if c.word(0) == 1 {
                    real_agent
                } else {
                    null_agent
                },
            ),
            (5, 0, real_agent),
        ];
        let (first, second, input, _, agent) = agent_world_for(e, c, &entries);
        e.register(0x0900_001c, |e, a| {
            log(e, 0x1c, a[1]);
            for k in 0..8u32 {
                e.mem
                    .set_f32(a[3] + 4 * k, if k < 4 { k as f32 } else { 10.0 + k as f32 });
            }
            ret(0)
        });
        e.mem.set_u32(LOG + 0x3f98, c.word(2));
        // The cached box holds the new box in the first three lanes or not.
        words(e, agent + 0x20, &[0, 0, 0, 0]);
        words(e, agent + 0x30, &[0x4200_0000; 4]);
        vec![agent, first, second, input, 0x7777]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_bv_tree_agent_process_collision() {
    // The filter's answer; the merge flag; the cached box flag; the tolerance; whether the
    // allocator has room.
    Diff::new(entry!(
        0x00d3_02d0,
        bv_tree_agent::process_collision(Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .hk()
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::F32Swept(0x3f00_0000),
    ])
    .max_cases(16)
    .setup(|e, c| {
        world(e);
        let null_agent = object(e, 0x20, &[], &[]);
        e.mem.set_u32(LOG + 0x3f94, null_agent);
        e.register(0x00d1_07a0, |e, _| Ret {
            eax: e.mem.u32(LOG + 0x3f94),
            ..Ret::default()
        });
        let real_agent = logging_agent(e);
        let entries = [
            (
                1u32,
                0u32,
                if c.word(0) == 1 {
                    real_agent
                } else {
                    null_agent
                },
            ),
            (5, 0, real_agent),
        ];
        let (first, second, input, output, agent) = agent_world_for(e, c, &entries);
        e.register(0x0900_001c, |e, a| {
            log(e, 0x1c, a[1]);
            for k in 0..8u32 {
                e.mem
                    .set_f32(a[3] + 4 * k, if k < 4 { k as f32 } else { 10.0 + k as f32 });
            }
            ret(0)
        });
        e.mem.set_u32(LOG + 0x3f98, c.word(2));
        words(e, agent + 0x20, &[0, 0, 0, 0]);
        words(e, agent + 0x30, &[0x4200_0000; 4]);
        e.mem.set_f32(input + 0x58, c.f32(3));
        vec![agent, first, second, input, output]
    })
    .run()
    .assert_same();
}
