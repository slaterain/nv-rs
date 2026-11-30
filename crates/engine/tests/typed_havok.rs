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
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::havok::{self, bodies, filter, height_field, maths, shapes};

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

/// Keys: cell (x, z) and triangle: (0, 0) both, (2, 1), (5, 3) and a high x.
const KEYS: &[u32] = &[
    0,
    1,
    0x0001_0004,
    0x0001_0005,
    0x0003_000a,
    0x0002_0003,
    0x0000_fffe,
];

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
    .inputs(&inputs(&[
        &[
            Input::Of(&KEYS[..6]),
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

// ---- What is answered in place ----

/// The bodies answered in place (or called directly) because a vtable slot holds them, with their
/// last instruction's address in the exe: the height field's height and split slots (the child
/// shape), `bhkRigidBody::GetPosition` (the collision family's world-data update) and the path
/// interpolator's update (the animation family's blends).
const ANSWERED_IN_PLACE: [(u32, u32); 4] = [
    (0x00ca_fec0, 0x00ca_fee4),
    (0x00cb_0020, 0x00cb_0027),
    (0x00c8_d0f0, 0x00c8_d12a),
    (0x00a3_f120, 0x00a3_f2ed),
];

/// None of those bodies is one an extender wraps (`WRAPS`, the game patches' `PATCH_WRAPS`: JIP LN
/// models its vtable hooks as wraps, so the slot still holds the plain body), holds an extender's
/// patch site, or is one a fix or plugin registers over (`overridable.tsv`): an answer in place
/// would skip what the game expects to run.
#[test]
fn havok_slot_answers_are_not_wrapped() {
    use engine_core::extend::{PATCH_WRAPS, SITES, WRAPS};
    let wrapped: Vec<u32> = WRAPS
        .iter()
        .chain(PATCH_WRAPS.iter().copied().flatten())
        .map(|w| w.addr)
        .collect();
    let overridable: Vec<u32> = include_str!("../../engine-core/data/overridable.tsv")
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .filter_map(|l| u32::from_str_radix(l.split('\t').next().unwrap_or_default(), 16).ok())
        .collect();
    for (start, last) in ANSWERED_IN_PLACE {
        assert!(!wrapped.contains(&start), "{start:08x} is wrapped");
        assert!(!overridable.contains(&start), "{start:08x} is overridable");
        let site = SITES.iter().find(|s| (start..=last).contains(&s.addr));
        assert!(site.is_none(), "{start:08x} holds a site: {site:x?}");
    }
}
