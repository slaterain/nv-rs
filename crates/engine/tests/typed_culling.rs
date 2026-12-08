//! The differential test of every typed function of the culling family (`engine_typed::culling`)
//! against its translation: here because the translations live in the part crates, and this crate
//! registers them all. One scene serves every test: a culling process with six frustum planes (the
//! box `|x|, |y|, |z| <= 10`, normals inward), objects with world bounds and transforms, a node with
//! children (one slot empty), a multi-bound node and box, a compound frustum with a short program.
//! The float cases sweep the harness's operand classes (NaN, infinities, zeros, denormals, huge,
//! values that round) through centres, radii, plane constants, scales and matrix entries, under both
//! control words (the family's row is `Threads::Both`).
//!
//! What stands in: virtual functions the walk calls on objects, processes, accumulators and shapes
//! (test functions past `.text` that log what they get), the bound pool, the thread's scrap heap,
//! the skin instance's bound update and the interlocked imports. Everything else runs translated.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input, Value};
use engine_core::typed::{MAIN_THREAD, OTHER_THREADS};
use engine_typed::culling::{self, bound, compound, particles, planes, process, update, visible};
use engine_typed::dispatch;

/// The scene family's functions this file's code calls typed (the scene lane's switched callers): by
/// address to their translations here (`typed_dispatch`'s `scene_helpers` and `scene_frame` Diffs run
/// them).
const SCENE_HELPERS: &[u32] = engine_typed::scene::SWITCHED_CALLEES;

/// Where the test's virtual functions are registered: past `.text`, one per vtable slot.
const VT_FN: u32 = 0x00ff_2000;
/// The log the stand-ins write (a count, then `(tag, word)` pairs), at a fixed guest address.
const LOG: u32 = 0x0300_0000;
/// The thread's scrap heap the stand-in answers.
const HEAP: u32 = 0x0300_2000;

/// Callees and imports.
const POOL_ALLOCATE: u32 = 0x00aa_3e40;
const SCRAP_HEAP: u32 = 0x00aa_42e0;
const SCRAP_ALLOCATE: u32 = 0x00aa_54a0;
const SCRAP_FREE: u32 = 0x00aa_5610;
const SKIN_BOUND: u32 = 0x00a8_6530;
const INCREMENT: u32 = 0x00fd_f1c0;
const DECREMENT: u32 = 0x00fd_f1c4;
const GETPTD_NOEXIT: u32 = 0x00ed_1165;

/// The real functions the scene's vtables point at.
const PROCESS: u32 = 0x00c4_ee90;
const APPEND_VIRTUAL: u32 = 0x00c4_f1d0;
const NODE_ON_VISIBLE: u32 = 0x00a5_dbe0;
const GEOMETRY_ON_VISIBLE: u32 = 0x00a7_fd90;
/// `NiPlane::NiPlane(normal, point)`: the typed `NiFrustumPlanes::Set` does its work in place.
const PLANE_THROUGH: u32 = 0x00a6_9990;

/// The most calls one run makes here is a few hundred: a version that loops stops at this many.
const MAX_CALLS: usize = 5_000;

/// Cases each test adds with every float argument at once a random float with a full mantissa (the
/// harness's float sweep): the ordinary cases vary one at a time against plain others, which misses a
/// rounding that only shows when several operands carry low bits (batch 2's Merge mutant).
const FLOAT_SWEEP: usize = 64;

/// Argument `i` of the case, a float, as its bits.
fn bits(case: &Case, i: usize) -> u32 {
    case.f32(i).to_bits()
}

/// The float bit patterns a scene value takes in the cases that don't sweep all of them: an
/// ordinary value, zero, a NaN.
const FEW_FLOATS: &[u32] = &[0x3f80_0000, 0, 0x7fc0_0000, 0xc120_0000];

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// Logs `(tag, word)`.
fn log(e: &mut Engine, tag: u32, word: u32) {
    let n = e.mem.u32(LOG);
    e.mem.set_u32(LOG + 4 + 8 * n, tag);
    e.mem.set_u32(LOG + 8 + 8 * n, word);
    e.mem.set_u32(LOG, n + 1);
}

/// The stand-ins and the constants the code reads from the exe's data.
fn stand_ins(e: &mut Engine) {
    e.map(LOG, 0x3000);
    // OnVisible, Process, AppendVirtual: logged.
    e.register(VT_FN + 0xd4, |e, a| {
        log(e, 0xd4, a[0]);
        ret(0)
    });
    e.register(VT_FN + 0x44, |e, a| {
        log(e, 0x44, a[1]);
        ret(0)
    });
    e.register(VT_FN + 0x4c, |e, a| {
        log(e, 0x4c, a[1]);
        ret(0)
    });
    // SetWorldBound: the word into +0x20.
    e.register(VT_FN + 0x78, |e, a| {
        e.mem.set_u32(a[0] + 0x20, a[1]);
        ret(0)
    });
    // The collision object's update, the accumulator's camera, a deleting destructor: logged.
    e.register(VT_FN + 0x90, |e, a| {
        log(e, 0x90, a[1]);
        ret(0)
    });
    e.register(VT_FN + 0x8c, |e, a| {
        log(e, 0x8c, a[1]);
        ret(0)
    });
    e.register(VT_FN + 0x04, |e, a| {
        log(e, 0x04, a[0]);
        ret(0)
    });
    // The accumulator's RegisterObject: its word at +0x10 says whether it accepts.
    e.register(VT_FN + 0x98, |e, a| {
        log(e, 0x98, a[1]);
        ret(e.mem.u32(a[0] + 0x10))
    });
    // A reference's fade node: its word at +0x10.
    e.register(VT_FN + 0x10, |e, a| ret(e.mem.u32(a[0] + 0x10)));
    // A shape's WithinFrustum: its word at +0x24 (past a box), garbage in the high bytes.
    e.register(VT_FN + 0x9c, |e, a| {
        log(e, 0x9c, a[1]);
        ret(e.mem.u32(a[0] + 0x24) | 0x5a00)
    });
    e.register(POOL_ALLOCATE, |e, a| ret(e.mem.alloc(a[1])));
    e.register(SCRAP_HEAP, |_, _| ret(HEAP));
    e.register(SCRAP_ALLOCATE, |e, a| {
        let block = e.mem.alloc(a[1].max(4));
        // What the heap leaves in a new block.
        for i in 0..a[1] / 4 {
            e.mem.set_u32(block + 4 * i, 0xcdcd_cdcd);
        }
        ret(block)
    });
    e.register(SCRAP_FREE, |e, a| {
        log(e, 0x5610, a[1]);
        ret(0)
    });
    // The skin's update: logged, and the bound's radius doubled as words so it shows.
    e.register(SKIN_BOUND, |e, a| {
        log(e, 0x6530, a[1]);
        let r = e.mem.u32(a[1] + 0xc);
        e.mem.set_u32(a[1] + 0xc, r ^ 0x0080_0000);
        ret(0)
    });
    e.register(INCREMENT, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    e.register(DECREMENT, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    // The square root's error path (an infinite or NaN operand) sets `errno`: the thread has no
    // CRT data block here, so it goes to the static slot.
    e.register(GETPTD_NOEXIT, |_, _| ret(0));
    e.map(0x011c_1000, 0x1000);
    // The exe's constants: 0.5 and 0.0 as doubles, the merge threshold 1e-6, the scrap alignment;
    // the empty bound and the zero point are zero.
    e.map(0x0101_1000, 0x2000);
    e.mem.set_u64(0x0101_1588, 0.5f64.to_bits());
    e.mem.set_u64(0x0101_2060, 0);
    e.map(0x011a_b000, 0x1000);
    e.mem.set_u32(0x011a_b3c0, 0x3586_37bd);
    // The unit axes the box's corners are made from (`011a946c`, three points).
    e.map(0x011a_9000, 0x1000);
    for (i, w) in [ONE, 0, 0, 0, ONE, 0, 0, 0, ONE].iter().enumerate() {
        e.mem.set_u32(0x011a_946c + 4 * i as u32, *w);
    }
    // The double 1.0 the perspective planes add.
    e.mem.set_u64(0x0101_2070, 1.0f64.to_bits());
    e.map(0x010a_2000, 0x1000);
    e.mem.set_u32(0x010a_2720, 0x10);
    e.map(0x011f_4000, 0x3000);
    e.map(0x0101_f000, 0x1000);
    e.map(0x0109_c000, 0x1000);
}

/// A vtable of 0x100 slots, each the stand-in for its slot unless `real` says otherwise.
fn vtable(e: &mut Engine, real: &[(u32, u32)]) -> u32 {
    let vt = e.mem.alloc(0x100);
    for slot in (0..0x100).step_by(4) {
        let target = real
            .iter()
            .find(|(s, _)| *s == slot)
            .map_or(VT_FN + slot, |(_, a)| *a);
        e.mem.set_u32(vt + slot, target);
    }
    vt
}

/// A bound of four float bit patterns.
fn bound_of(e: &mut Engine, x: u32, y: u32, z: u32, r: u32) -> u32 {
    let b = e.mem.alloc(0x10);
    e.mem.set_u32(b, x);
    e.mem.set_u32(b + 4, y);
    e.mem.set_u32(b + 8, z);
    e.mem.set_u32(b + 0xc, r);
    b
}

/// A transform: rotation `m` (nine float patterns), translation, scale.
fn transform_at(e: &mut Engine, at: u32, m: [u32; 9], t: [u32; 3], s: u32) {
    for (i, w) in m.iter().enumerate() {
        e.mem.set_u32(at + 4 * i as u32, *w);
    }
    for (i, w) in t.iter().enumerate() {
        e.mem.set_u32(at + 0x24 + 4 * i as u32, *w);
    }
    e.mem.set_u32(at + 0x30, s);
}

/// A rotation of a few degrees about z, as float patterns (cos, sin of 0.1).
const ROTATION: [u32; 9] = [
    0x3f7e_8a6e,
    0xbdcc_6c67,
    0,
    0x3dcc_6c67,
    0x3f7e_8a6e,
    0,
    0,
    0,
    0x3f80_0000,
];
const ONE: u32 = 0x3f80_0000;
const TWO: u32 = 0x4000_0000;
const HALF_F: u32 = 0x3f00_0000;
const MINUS_TEN: u32 = 0xc120_0000;

/// The rotation's entries but `skip`, for the sweep to fill (the ordinary cases keep [`ROTATION`]).
fn swept_rotation(skip: usize) -> impl Iterator<Item = Input> {
    ROTATION
        .into_iter()
        .enumerate()
        .filter(move |(i, _)| *i != skip)
        .map(|(_, b)| Input::F32Swept(b))
}

/// The rotation from the case: entry `skip` from argument `at`, the other eight from argument `from`
/// on ([`swept_rotation`]).
fn rotation_from(case: &Case, skip: usize, at: usize, from: usize) -> [u32; 9] {
    let mut k = from;
    std::array::from_fn(|i| {
        if i == skip {
            bits(case, at)
        } else {
            k += 1;
            bits(case, k - 1)
        }
    })
}

/// The bound update tests' inputs: the centre's x, the radius, the scale, rotation entry `skip`
/// (arguments 0-3); swept: the centre's y and z (4, 5), the other rotation entries (6-13), the
/// translation (14-16).
fn bound_inputs(skip: usize) -> Vec<Input> {
    [Input::F32, Input::F32, Input::F32, Input::F32]
        .into_iter()
        .chain([TWO, MINUS_TEN].map(Input::F32Swept))
        .chain(swept_rotation(skip))
        .chain([ONE, 0x3dcc_cccd, MINUS_TEN].map(Input::F32Swept))
        .collect()
}

/// A transform from [`bound_inputs`]' arguments at `t`.
fn bound_transform_at(e: &mut Engine, t: u32, case: &Case, skip: usize) {
    let m = rotation_from(case, skip, 3, 6);
    let translation = [bits(case, 14), bits(case, 15), bits(case, 16)];
    transform_at(e, t, m, translation, bits(case, 2));
}

/// An object: `size` bytes, vtable `vt`, world bound `bound`, flags; its local transform the
/// rotation, its world transform scaled by 2 and moved.
fn object(e: &mut Engine, size: u32, vt: u32, bound: u32, flags: u32) -> u32 {
    let o = e.mem.alloc(size);
    e.mem.set_u32(o, vt);
    e.mem.set_u32(o + 4, 1);
    e.mem.set_u32(o + 0x20, bound);
    e.mem.set_u32(o + 0x30, flags);
    transform_at(e, o + 0x34, ROTATION, [ONE, TWO, HALF_F], ONE);
    transform_at(e, o + 0x68, ROTATION, [TWO, ONE, MINUS_TEN], TWO);
    o
}

/// Six planes, the box `|x|, |y|, |z| <= 10` with inward normals, and an active mask, at `at`.
fn planes_at(e: &mut Engine, at: u32, active: u32) {
    let normals: [[u32; 3]; 6] = [
        [ONE, 0, 0],
        [0xbf80_0000, 0, 0],
        [0, ONE, 0],
        [0, 0xbf80_0000, 0],
        [0, 0, ONE],
        [0, 0, 0xbf80_0000],
    ];
    for (i, n) in normals.iter().enumerate() {
        let p = at + 0x10 * i as u32;
        e.mem.set_u32(p, n[0]);
        e.mem.set_u32(p + 4, n[1]);
        e.mem.set_u32(p + 8, n[2]);
        e.mem.set_u32(p + 0xc, MINUS_TEN);
    }
    e.mem.set_u32(at + 0x60, active);
}

/// The scene's parts.
#[derive(Clone, Copy)]
#[allow(dead_code)]
struct Scene {
    /// A `BSCullingProcess` (0xc8 bytes): mode 0, all planes active, no compound frustum, an
    /// accumulator that accepts.
    process: u32,
    accumulator: u32,
    /// A node (0xac bytes) with four child slots: two geometries, an empty slot, a node.
    node: u32,
    children: [u32; 4],
    /// A geometry (0xc8 bytes) with model data.
    geometry: u32,
    /// The vtables: a node's, a geometry's (both real `OnVisible`), and plain stand-ins.
    node_vt: u32,
    geometry_vt: u32,
    stand_in_vt: u32,
}

fn scene(e: &mut Engine) -> Scene {
    stand_ins(e);
    let stand_in_vt = vtable(e, &[]);
    let node_vt = vtable(e, &[(0xd4, NODE_ON_VISIBLE)]);
    let geometry_vt = vtable(e, &[(0xd4, GEOMETRY_ON_VISIBLE)]);
    let process_vt = vtable(e, &[(0x44, PROCESS), (0x4c, APPEND_VIRTUAL)]);
    let accumulator = e.mem.alloc(0x20);
    e.mem.set_u32(accumulator, stand_in_vt);
    e.mem.set_u32(accumulator + 4, 1);
    e.mem.set_u32(accumulator + 0x10, 1);
    let process = e.mem.alloc(0xc8);
    e.mem.set_u32(process, process_vt);
    planes_at(e, process + 0x2c, 0x3f);
    e.mem.set_u32(process + 0xc4, accumulator);
    let g1_bound = bound_of(e, ONE, ONE, ONE, ONE);
    let g1 = object(e, 0xc8, geometry_vt, g1_bound, 0);
    let g2_bound = bound_of(e, 0x41a0_0000, 0, 0, ONE);
    let g2 = object(e, 0xc8, geometry_vt, g2_bound, 0);
    let inner_bound = bound_of(e, 0, 0, 0, TWO);
    let inner = object(e, 0xac, node_vt, inner_bound, 0);
    let node_bound = bound_of(e, 0, 0, 0, 0x4120_0000);
    let node = object(e, 0xac, node_vt, node_bound, 0);
    let slots = e.mem.alloc(0x10);
    let children = [g1, g2, 0, inner];
    for (i, c) in children.iter().enumerate() {
        e.mem.set_u32(slots + 4 * i as u32, *c);
    }
    e.mem.set_u32(node + 0x9c, stand_in_vt);
    e.mem.set_u32(node + 0xa0, slots);
    e.mem.set_u16(node + 0xa4, 4);
    e.mem.set_u16(node + 0xa6, 4);
    e.mem.set_u16(node + 0xa8, 3);
    for child in [g1, g2, inner] {
        e.mem.set_u32(child + 0x18, node);
    }
    // The geometry's model data: its bound at +0x10.
    let data = e.mem.alloc(0x40);
    e.mem.set_u32(data + 0x10, ONE);
    e.mem.set_u32(data + 0x14, TWO);
    e.mem.set_u32(data + 0x18, MINUS_TEN);
    e.mem.set_u32(data + 0x1c, HALF_F);
    e.mem.set_u32(g1 + 0xb8, data);
    e.mem.set_u32(g2 + 0xb8, data);
    Scene {
        process,
        accumulator,
        node,
        children,
        geometry: g1,
        node_vt,
        geometry_vt,
        stand_in_vt,
    }
}

// ---- Native float maths ----
//
// The family's maths is native (ADR-0014's float rule; `engine_typed::culling`, "Floats"): what also
// runs off the main thread in `f64` locals rounded where the exe stores a float, a single operation on
// two floats in plain `f32` (which rounds to the same float), the fade-node culler, which only the main
// thread runs, in `f32`. Under the other threads' control word (53-bit precision) the `f64` code is the
// exe's arithmetic bit for bit, so those comparisons take every input. Under the main thread's (24-bit
// precision, with the x87's wider exponent) the exe rounds every operation to 24 bits: a sum of products
// can differ from the native one in its last bits, by more ulps where it cancels to near zero. Those
// comparisons take the floats play has ([`unit`]) and say their tolerance; with `--nocapture` they print
// what they let through. A function that gives the exe's floats under both words for every input is
// compared under both.

/// `bits` with its magnitude folded into the binades `low` to `low + span` (sign and mantissa kept);
/// zeros and infinities as they come; a NaN the quiet NaN 0x7fc00000.
fn fold(bits: u32, low: u32, span: u32) -> u32 {
    let exponent = (bits >> 23) & 0xff;
    if exponent == 0xff && bits & 0x007f_ffff != 0 {
        return 0x7fc0_0000;
    }
    if exponent == 0xff || bits & 0x7fff_ffff == 0 || (low..low + span).contains(&exponent) {
        return bits;
    }
    (bits & 0x807f_ffff) | ((low + exponent % span) << 23)
}

/// A float as a bound's centre and radius, a rotation's entry, a scale, a plane's normal or a frustum's
/// edge has it in play, scaled down: its magnitude in 2^-4 to 4 (sign and mantissa kept), so that a
/// tolerance in value means something; a NaN the quiet NaN (play has no signalling NaNs or payloads:
/// the exe quiets a signalling NaN it copies through the x87 stack, native code copies it as it is).
fn unit(bits: u32) -> u32 {
    fold(bits, 123, 6)
}

/// The case with its floats folded by `f`, its words as they came.
fn folded(case: &Case, f: fn(u32) -> u32) -> Case {
    Case(
        case.0
            .iter()
            .map(|v| match *v {
                Value::F32(b) => Value::F32(f(b)),
                other => other,
            })
            .collect(),
    )
}

/// How the native maths is compared with its translation.
trait Native {
    /// Under the other threads' control word: bit for bit, NaN payloads aside (x87 and SSE pick a
    /// result NaN's payload differently, and the exe quiets a signalling NaN it copies).
    fn other_threads(self) -> Diff;
    /// Under the main thread's: floats within `ulps`, or bit for bit (NaN payloads aside) with 0.
    fn main_thread(self, ulps: u32) -> Diff;
}

impl Native for Diff {
    fn other_threads(self) -> Diff {
        self.control_words(&[OTHER_THREADS]).allow_nan_payloads()
    }

    fn main_thread(self, ulps: u32) -> Diff {
        let d = self.control_words(&[MAIN_THREAD]);
        if ulps == 0 {
            d.allow_nan_payloads()
        } else {
            d.float_ulps(ulps)
        }
    }
}

/// The pathing family's functions the dispatch family calls: the point helpers, the absolute value,
/// and the word maps' key test and hash.
const PATHING_CALLED: &[u32] = &[
    0x0040_8840,
    0x0043_9e90,
    0x0043_9ef0,
    0x0045_7990,
    0x004a_0bd0,
    0x004a_3760,
    0x004a_7290,
    0x006b_81d0,
    0x006c_6a60,
];

/// What every test adds to its comparison: the families and the call budget.
trait Common {
    fn common(self) -> Diff;
    /// The same with the dispatch family on too: the walk's calls into dispatch (the transform product
    /// `0062c250`, the box's corners `00c39270`) go direct, as in play with every family on. The
    /// pathing functions dispatch calls go by address to their translations ([`PATHING_CALLED`]):
    /// their maths is native, and their own tests compare it (NaN payloads, where two NaNs meet,
    /// within the float rule). The translations dispatch reaches call its two counted helpers plainly.
    fn with_dispatch(self) -> Diff;
}

impl Common for Diff {
    fn common(self) -> Diff {
        self.family(&culling::CULLING)
            .goes_by_address(crate::SCENE_HELPERS)
            .family(&leaf::LEAVES)
            // The transform product and the box's corners are the dispatch family's, the skinned
            // bound the scene family's (their own tests).
            .goes_by_address(&[0x0062_c250, 0x00c3_9270, 0x00a8_6530])
            .max_calls(MAX_CALLS)
            .float_sweep(FLOAT_SWEEP)
    }

    fn with_dispatch(self) -> Diff {
        self.family(&culling::CULLING)
            .goes_by_address(crate::SCENE_HELPERS)
            .family(&leaf::LEAVES)
            .family(&dispatch::DISPATCH)
            .goes_by_address(PATHING_CALLED)
            .translation_calls_plainly(&[0x0040_19d0])
            .max_calls(MAX_CALLS)
            .float_sweep(FLOAT_SWEEP)
    }
}

#[test]
fn plane_distance() {
    // Normal x, the constant, the point's x; the sweep also fills the normal's y and z and the
    // point's.
    Diff::new(entry!(
        0x004b_6160,
        bound::plane_distance(Ptr<_>, Ptr<_>) -> f32
    ))
    .common()
    // A NaN's payload as x87 and SSE pick it differently, and a signalling NaN copied as it is.
    .allow_nan_payloads()
    .inputs(&[
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32Swept(HALF_F),
        Input::F32Swept(0xbfc0_0000),
        Input::F32Swept(TWO),
        Input::F32Swept(ONE),
    ])
    .max_cases(256)
    .setup(|e, case| {
        stand_ins(e);
        let plane = bound_of(
            e,
            bits(case, 0),
            bits(case, 3),
            bits(case, 4),
            bits(case, 1),
        );
        let point = bound_of(e, bits(case, 2), bits(case, 5), bits(case, 6), 0);
        vec![plane, point]
    })
    .run()
    .assert_same();
}

#[test]
fn which_side() {
    // The centre's x, the radius, the plane's constant; the sweep also fills the centre's y and z
    // and the plane's normal.
    Diff::new(entry!(
        0x004b_6100,
        bound::which_side(Ptr<_>, Ptr<_>) -> u32
    ))
    .common()
    .inputs(&[
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32Swept(ONE),
        Input::F32Swept(0),
        Input::F32Swept(ONE),
        Input::F32Swept(0),
        Input::F32Swept(0),
    ])
    .max_cases(256)
    .setup(|e, case| {
        stand_ins(e);
        let b = bound_of(
            e,
            bits(case, 0),
            bits(case, 3),
            bits(case, 4),
            bits(case, 1),
        );
        let plane = bound_of(
            e,
            bits(case, 5),
            bits(case, 6),
            bits(case, 7),
            bits(case, 2),
        );
        vec![b, plane]
    })
    .run()
    .assert_same();
}

/// `merge`'s inputs: this centre's x, this radius, the other's centre x, the other's radius; swept:
/// both centres' y and z, so all three differences carry low bits at once.
const MERGE_INPUTS: [Input; 8] = [
    Input::F32,
    Input::F32,
    Input::F32,
    Input::F32,
    Input::F32Swept(ONE),
    Input::F32Swept(0),
    Input::F32Swept(0),
    Input::F32Swept(HALF_F),
];

/// A NaN as the one quiet NaN 0x7fc00000, any other float as it is. The merge hands the squared
/// distance of NaN centres to the square root, whose error path copies it through memory the
/// comparison reads byte for byte; x87 and SSE pick the payload of a NaN made from two differently, and
/// with one NaN in the inputs both pick the same.
fn quiet_nans(bits: u32) -> u32 {
    if (bits >> 23) & 0xff == 0xff && bits & 0x007f_ffff != 0 {
        0x7fc0_0000
    } else {
        bits
    }
}

/// A float as an integer from -64 to 64 (its bits modulo 129): centres whose differences square and
/// sum exactly at 24 bits, so a merge's squared distance, which goes to the square root as a call's
/// words (compared exactly), is the exe's on the main thread too.
fn small_int(bits: u32) -> u32 {
    (f32::from(u16::try_from(bits % 129).unwrap_or(0)) - 64.0).to_bits()
}

/// `merge`'s words for the main thread's comparison: the centres as [`small_int`]s, the radii in 2^-4
/// to 4 ([`unit`]).
fn merge_main_words(e: &mut Engine, case: &Case) -> Vec<u32> {
    stand_ins(e);
    let c = |i: usize| small_int(bits(case, i));
    let r = |i: usize| unit(bits(case, i));
    let a = bound_of(e, c(0), c(4), c(5), r(1));
    let b = bound_of(e, c(2), c(6), c(7), r(3));
    vec![a, b]
}

/// `merge`'s words for a case of [`MERGE_INPUTS`].
fn merge_words(e: &mut Engine, case: &Case) -> Vec<u32> {
    stand_ins(e);
    let a = bound_of(
        e,
        bits(case, 0),
        bits(case, 4),
        bits(case, 5),
        bits(case, 1),
    );
    let b = bound_of(
        e,
        bits(case, 2),
        bits(case, 6),
        bits(case, 7),
        bits(case, 3),
    );
    vec![a, b]
}

#[test]
fn merge() {
    // Under the other threads' control word bit for bit, every input (a NaN the one quiet NaN:
    // [`quiet_nans`]).
    Diff::new(entry!(0x00a7_f3f0, bound::merge(Ptr<_>, Ptr<_>)))
        .common()
        .other_threads()
        .inputs(&MERGE_INPUTS)
        .max_cases(384)
        .setup(|e, case| merge_words(e, &folded(case, quiet_nans)))
        .run()
        .assert_same();
    // Under the main thread's, the centres small integers and the radii in 2^-4 to 4
    // ([`merge_main_words`]): the parameter and the radius are sums and quotients the exe rounds at each
    // step and native code once, so the centre and the radius part by a few ulps of their size (up to
    // 256). Within 4 ulps, or 2^-14 in value.
    let report = Diff::new(entry!(0x00a7_f3f0, bound::merge(Ptr<_>, Ptr<_>)))
        .common()
        .main_thread(4)
        .float_abs(2f32.powi(-14))
        .inputs(&MERGE_INPUTS)
        .max_cases(384)
        .setup(merge_main_words)
        .run();
    println!("merge on the main thread: {report}");
    report.assert_same();
}

#[test]
fn do_culling() {
    // The bound: none, or its centre's x and radius; the active planes; the object's `OnVisible`: a stand-in, or the typed
    // node's or geometry's in its slot.
    Diff::new(entry!(0x00a6_94e0, process::do_culling(Ptr<_>, Ptr<_>)))
        .common()
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::F32,
            Input::F32,
            Input::Of(&[0x3f, 0x2a, 0]),
            Input::Of(&[0, 1, 2]),
        ])
        .max_cases(256)
        .setup(|e, case| {
            let s = scene(e);
            let b = if case.word(0) == 0 {
                0
            } else {
                bound_of(e, case.f32(1).to_bits(), ONE, 0, case.f32(2).to_bits())
            };
            let vt = [s.stand_in_vt, s.node_vt, s.geometry_vt][case.word(4) as usize];
            let o = object(e, 0xc8, vt, b, 0);
            e.mem.set_u32(s.process + 0x8c, case.word(3));
            vec![s.process, o]
        })
        .run()
        .assert_same();
}

#[test]
fn bs_process() {
    // Mode; flags; compound frustum (none, in use, no operations); active planes.
    Diff::new(entry!(0x00c4_ee90, process::bs_process(Ptr<_>, Ptr<_>)))
        .common()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Of(&[0, 0x1000, 0x0010_1000, 0x800, 0x0010_0000]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0x3f, 0]),
        ])
        .setup(|e, case| {
            let s = scene(e);
            e.mem.set_u32(s.process + 0x90, case.word(0));
            let b = bound_of(e, ONE, 0, 0, ONE);
            let o = object(e, 0xc8, s.stand_in_vt, b, case.word(1));
            let frustum = match case.word(2) {
                0 => 0,
                n => compound_frustum(e, if n == 1 { 6 } else { 0 }, 0, 0x3f),
            };
            e.mem.set_u32(s.process + 0xc0, frustum);
            e.mem.set_u32(s.process + 0x8c, case.word(3));
            vec![s.process, o]
        })
        .run()
        .assert_same();
}

/// A compound frustum: the view frustum (the scene's box, `active` planes), two plane sets (the
/// box moved by 5 along x, and a small occluder box at the origin), and a program: a portal test on
/// set 0 (pass to 2, fail to 5), an occluder test on set 1 (pass to 4, fail to 5), pass, fail.
/// `ops` operations are in use (0: none); `skip` skips the view frustum.
fn compound_frustum(e: &mut Engine, ops: i32, skip: u8, active: u32) -> u32 {
    let f = e.mem.alloc(0xa4);
    let sets = e.mem.alloc(0x64 * 2);
    planes_at(e, sets, 0x3f);
    e.mem.set_u32(sets + 0xc, 0xc0a0_0000);
    planes_at(e, sets + 0x64, 0x3f);
    for i in 0..6 {
        e.mem.set_u32(sets + 0x64 + 0x10 * i + 0xc, 0xbf80_0000);
    }
    e.mem.set_u32(f + 8, sets);
    e.mem.set_u32(f + 0xc, 2);
    e.mem.set_u32(f + 0x10, 2);
    let program: [[u32; 3]; 6] = [
        [7, 2, 5],
        [0, 0, 0],
        [8, 4, 5],
        [1, 0, 0],
        [2, 0, 0],
        [3, 0, 0],
    ];
    let code = e.mem.alloc(0xc * 6);
    for (i, op) in program.iter().enumerate() {
        for (j, w) in op.iter().enumerate() {
            e.mem.set_u32(code + 0xc * i as u32 + 4 * j as u32, *w);
        }
    }
    e.mem.set_u32(f + 0x18, code);
    e.mem.set_u32(f + 0x1c, 6);
    e.mem.set_u32(f + 0x20, 6);
    e.mem.set_u32(f + 0x24, 1);
    e.mem.set_u32(f + 0x28, ops as u32);
    e.mem.set_u32(f + 0x2c, 0);
    planes_at(e, f + 0x30, active);
    e.mem.set_u8(f + 0xa0, skip);
    f
}

#[test]
fn append_virtual() {
    // Accumulator: none, accepts, refuses; the geometry's name: none or one.
    Diff::new(entry!(0x00c4_f1d0, process::append_virtual(Ptr<_>, Ptr<_>)))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
        .setup(|e, case| {
            let s = scene(e);
            match case.word(0) {
                0 => e.mem.set_u32(s.process + 0xc4, 0),
                2 => e.mem.set_u32(s.accumulator + 0x10, 0),
                _ => {}
            }
            let name = if case.word(1) != 0 { 0x0101_f7b0 } else { 0 };
            e.mem.set_u32(s.geometry + 8, name);
            vec![s.process, s.geometry]
        })
        .goes_by_address(&[0x00a2_9680])
        .run()
        .assert_same();
}

/// A camera: its world transform at +0x68 (the object's), its frustum at +0xdc, its position at
/// +0x8c.
fn camera(e: &mut Engine, s: &Scene, left: u32) -> u32 {
    let c = object(e, 0x120, s.stand_in_vt, 0, 0);
    let frustum = [left, ONE, ONE, 0xbf80_0000, ONE, 0x447a_0000, 0];
    for (i, w) in frustum.iter().enumerate() {
        e.mem.set_u32(c + 0xdc + 4 * i as u32, *w);
    }
    e.mem.set_u32(c + 0x8c, TWO);
    e.mem.set_u32(c + 0x90, ONE);
    e.mem.set_u32(c + 0x94, MINUS_TEN);
    c
}

#[test]
fn set_frustum() {
    // No camera or one; the frustum's left edge.
    // Under the other threads' control word bit for bit, every input.
    Diff::new(entry!(0x00a6_94a0, process::set_frustum(Ptr<_>, Ptr<_>)))
        .common()
        .other_threads()
        .ignore_calls(&[PLANE_THROUGH])
        .inputs(&[Input::Flag, Input::F32])
        .setup(|e, case| {
            let s = scene(e);
            let c = camera(e, &s, case.f32(1).to_bits());
            e.mem
                .set_u32(s.process + 0xc, if case.word(0) != 0 { c } else { 0 });
            e.mem.set_u32(s.process + 0x8c, 0x5);
            vec![s.process, c + 0xdc]
        })
        .run()
        .assert_same();
    // Under the main thread's, the floats in 2^-4 to 4 ([`unit`]): the planes as in
    // `frustum_planes_set`. Within 4 ulps, or 2^-12 in value.
    let report = Diff::new(entry!(0x00a6_94a0, process::set_frustum(Ptr<_>, Ptr<_>)))
        .common()
        .main_thread(4)
        .float_abs(2f32.powi(-12))
        .ignore_calls(&[PLANE_THROUGH])
        .inputs(&[Input::Flag, Input::F32])
        .setup(|e, case| {
            let case = &folded(case, unit);
            let s = scene(e);
            let c = camera(e, &s, case.f32(1).to_bits());
            e.mem
                .set_u32(s.process + 0xc, if case.word(0) != 0 { c } else { 0 });
            e.mem.set_u32(s.process + 0x8c, 0x5);
            vec![s.process, c + 0xdc]
        })
        .run();
    println!("set_frustum on the main thread: {report}");
    report.assert_same();
}

#[test]
fn bs_process_scene() {
    // Camera; scene; visible set; the accumulator: the process's, none (the default one), none at all.
    Diff::new(entry!(
        0x00c4_f070,
        process::bs_process_scene(Ptr<_>, u32, Ptr<_>, u32)
    ))
    .common()
    .ignore_calls(&[PLANE_THROUGH])
    .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let s = scene(e);
        let c = camera(e, &s, 0xbf80_0000);
        let default = e.mem.alloc(0x10);
        e.mem.set_u32(0x011f_4748, default);
        match case.word(3) {
            1 => {
                e.mem.set_u32(s.process + 0xc4, 0);
                e.mem.set_u32(default + 8, s.accumulator);
            }
            2 => e.mem.set_u32(s.process + 0xc4, 0),
            _ => {}
        }
        let visible_set = e.mem.alloc(0x10);
        e.mem.set_u32(s.process + 8, 0x1234);
        vec![
            s.process,
            if case.word(0) != 0 { c } else { 0 },
            if case.word(1) != 0 { s.node } else { 0 },
            if case.word(2) != 0 { visible_set } else { 0 },
        ]
    })
    .goes_by_address(&[0x00a2_9680])
    .run()
    .assert_same();
}

/// A float as play has it: its magnitude in 2^-12 to 2^12, so no product or sum of the fade culler
/// leaves the float's normal range (otherwise as [`unit`]).
fn play(bits: u32) -> u32 {
    fold(bits, 115, 24)
}

/// The fade culler's planes: general normals (no two mirror images, every component with a full
/// mantissa) and constants all different, the first the case's.
const FADE_NORMALS: [[f32; 3]; 6] = [
    [0.8, 0.36, 0.48],
    [-0.6, 0.48, 0.64],
    [0.0, -0.8, 0.6],
    [-0.48, -0.36, -0.8],
    [0.36, -0.48, 0.8],
    [-0.64, 0.6, -0.48],
];
const FADE_CONSTANTS: [f32; 5] = [-9.5, -8.25, -10.75, -7.0, -11.5];

/// The fade culler's inputs: a fade node or none; its bound's centre (x, y, z) and radius; the first
/// plane's constant; the bound as it comes or at the edge of its nearest plane.
const FADE: &[Input] = &[
    Input::Flag,
    Input::F32,
    Input::F32Swept(TWO),
    Input::F32Swept(MINUS_TEN),
    Input::F32,
    Input::F32Swept(0xc120_0000),
    Input::Of(&[0, 1]),
];

/// The fade culler's words: the scene's process with [`FADE_NORMALS`] and the constants, the fade node's
/// bound from the case (as play has its floats). At the edge, the radius is minus the smallest of the
/// six distances, each worked out in `f32` as the exe does on the main thread (`(ny cy + nx cx) + cz nz`
/// less the constant): that plane's test is then exactly an equality.
fn fade_words(e: &mut Engine, case: &Case) -> Vec<u32> {
    let s = scene(e);
    let f = |i: usize| f32::from_bits(play(bits(case, i)));
    let constant0 = f(5);
    let planes = s.process + 0x2c;
    for (k, normal) in (0u32..).zip(FADE_NORMALS) {
        let plane = planes + 0x10 * k;
        for (c, v) in (0u32..).zip(normal) {
            e.mem.set_f32(plane + 4 * c, v);
        }
        let constant = if k == 0 {
            constant0
        } else {
            FADE_CONSTANTS[k as usize - 1]
        };
        e.mem.set_f32(plane + 0xc, constant);
    }
    let (cx, cy, cz) = (f(1), f(2), f(3));
    let mut radius = f(4);
    if case.word(6) != 0 {
        let smallest = (0..6)
            .map(|k| {
                let n = FADE_NORMALS[k];
                let constant = if k == 0 {
                    constant0
                } else {
                    FADE_CONSTANTS[k - 1]
                };
                ((n[1] * cy + n[0] * cx) + cz * n[2]) - constant
            })
            .fold(f32::INFINITY, f32::min);
        radius = -smallest;
    }
    let b = bound_of(
        e,
        cx.to_bits(),
        cy.to_bits(),
        cz.to_bits(),
        radius.to_bits(),
    );
    let node = object(e, 0xac, s.stand_in_vt, b, 0x0010_0001);
    let reference = e.mem.alloc(0x20);
    e.mem.set_u32(reference, s.stand_in_vt);
    e.mem
        .set_u32(reference + 0x10, if case.word(0) != 0 { node } else { 0 });
    vec![s.process, reference]
}

/// `BSFadeNodeCuller::Process`: main-thread code in plain `f32`, the exe's 24-bit arithmetic there,
/// so on the main thread's word only, bit for bit (NaN payloads aside), with play's floats. General
/// planes (a symmetric box would mirror a wrong sign away) and bounds at a plane's edge (the behind test
/// an exact equality, which a `>` or a distance rounded otherwise breaks).
#[test]
fn fade_culler_process() {
    Diff::new(entry!(
        0x00bc_2b30,
        process::fade_culler_process(Ptr<_>, u32)
    ))
    .common()
    .main_thread(0)
    .inputs(FADE)
    .max_cases(256)
    .setup(fade_words)
    .run()
    .assert_same();
}

/// A multi-bound box: centre `(cx, 0, 0)`, half extents `(1, 1, hz)`; `answer` is what its
/// `WithinFrustum` stand-in says.
fn aabb(e: &mut Engine, s: &Scene, cx: u32, hz: u32, result: u32, answer: u32) -> u32 {
    let b = e.mem.alloc(0x28);
    e.mem.set_u32(b, s.stand_in_vt);
    e.mem.set_u32(b + 4, 1);
    e.mem.set_u32(b + 8, result);
    e.mem.set_u32(b + 0xc, cx);
    e.mem.set_u32(b + 0x18, ONE);
    e.mem.set_u32(b + 0x1c, ONE);
    e.mem.set_u32(b + 0x20, hz);
    e.mem.set_u32(b + 0x24, answer);
    b
}

/// The box test's callees, whose work the typed version does in place: the corners (`00c39270`) and
/// a point's side of a plane (`0049da80`).
const BOX_CALLEES: &[u32] = &[0x00c3_9270, 0x0049_da80];

/// A real multi-bound box (`WithinFrustum` the exe's, `00c387f0`): centre `(cx, cy, 0)`, half extents
/// `(hx, 1, hz)`, last verdict `result`.
fn real_aabb(e: &mut Engine, cx: u32, cy: u32, hx: u32, hz: u32, result: u32) -> u32 {
    let vt = vtable(e, &[(0x9c, 0x00c3_87f0)]);
    let b = e.mem.alloc(0x24);
    for (i, w) in [vt, 1, result, cx, cy, 0, hx, ONE, hz].iter().enumerate() {
        e.mem.set_u32(b + 4 * i as u32, *w);
    }
    b
}

/// The box against the planes at `|x| = 10` at the edge: a corner exactly on a plane (centre 9 or
/// 11 with half extent 1: inside, a distance of zero is not behind), a float either side of it (11's
/// neighbours: the far corner just in or just out), centres far out, at a plane, NaN and infinite,
/// half extents zero, negative zero, NaN and infinite (the third one zero tests the odd corners only),
/// with every plane, one plane, two or none active.
#[test]
fn within_frustum_near_planes() {
    const CENTRES: &[u32] = &[
        0x4110_0000, // 9
        0x4130_0000, // 11
        0x4130_0001, // just above 11: the near corner just past 10
        0x412f_ffff, // just below 11
        0xc130_0001, // just below -11
        0x41a0_0000, // 20: out
        0x4120_0000, // 10: the centre on the plane
        0,
        0x7fc0_0000,
        0x7f80_0000,
        0xff80_0000,
    ];
    const EXTENTS: &[u32] = &[ONE, 0, 0x8000_0000, 0x7fc0_0000, 0x7f80_0000, 0x3f80_0001];
    Diff::new(entry!(
        0x00c3_87f0,
        process::within_frustum(Ptr<_>, Ptr<_>) -> bool
    ))
    .common()
    .ignore_calls(BOX_CALLEES)
    .inputs(&[
        Input::Of(CENTRES),
        Input::Of(&[0, 0x4130_0000, 0x7fc0_0000]),
        Input::Of(EXTENTS),
        Input::Of(EXTENTS),
        Input::Of(&[0x3f, 0x2, 0x3, 0x1, 0]),
    ])
    .max_cases(512)
    .setup(|e, case| {
        let s = scene(e);
        let b = real_aabb(e, case.word(0), case.word(1), case.word(2), case.word(3), 0);
        e.mem.set_u32(s.process + 0x8c, case.word(4));
        vec![b, s.process + 0x2c]
    })
    .run()
    .assert_same();
}

/// One plane of the box test set by hand (plane 0 alone active: normal `(nx, 0, 0)`, constant `c`)
/// against a box at `(cx, 0, 0)` with half extents `(hx, 1, 1)`: a distance below the float's range
/// (2^-80 times -2^-80) is stored as a negative zero, which is not behind; a distance of exactly zero
/// either way; a NaN or infinite normal.
#[test]
fn within_frustum_distance_stored() {
    Diff::new(entry!(
        0x00c3_87f0,
        process::within_frustum(Ptr<_>, Ptr<_>) -> bool
    ))
    .common()
    .ignore_calls(BOX_CALLEES)
    .inputs(&[
        Input::Of(&[0x1780_0000, ONE, 0xbf80_0000, 0x7fc0_0000, 0x7f80_0000]),
        Input::Of(&[0, 0x8000_0000, MINUS_TEN, 0x0000_0001]),
        Input::Of(&[0x9780_0000, 0, 0x1780_0000, 0xc120_0000]),
        Input::Of(&[0, ONE]),
    ])
    .max_cases(256)
    .setup(|e, case| {
        let s = scene(e);
        let planes = s.process + 0x2c;
        e.mem.set_u32(planes, case.word(0));
        e.mem.set_u32(planes + 0xc, case.word(1));
        e.mem.set_u32(planes + 0x60, 1);
        let b = real_aabb(e, case.word(2), 0, case.word(3), ONE, 0);
        vec![b, planes]
    })
    .run()
    .assert_same();
}

/// The flat box (third half extent zero or negative zero: the odd corners only) against boxes
/// whose odd corners alone are behind a plane: a centre at -11 with half extent 1 has its corners
/// that subtract x behind `x = -10` and those that add x on it; a third half extent of 20 has its
/// odd corners behind `z = -10` and its even ones behind `z = 10`; a second half extent of zero
/// with a third that isn't (only the third one makes a box flat). Every combination.
#[test]
fn within_frustum_flat() {
    Diff::new(entry!(
        0x00c3_87f0,
        process::within_frustum(Ptr<_>, Ptr<_>) -> bool
    ))
    .common()
    .ignore_calls(BOX_CALLEES)
    .inputs(&[
        Input::Of(&[0xc130_0000, 0x4130_0000, 0, 0x4110_0000]),
        Input::Of(&[ONE, 0]),
        Input::Of(&[0, 0x8000_0000, 0x41a0_0000, ONE]),
    ])
    .setup(|e, case| {
        let s = scene(e);
        let b = real_aabb(e, case.word(0), 0, ONE, case.word(2), 0);
        e.mem.set_u32(b + 0x1c, case.word(1));
        vec![b, s.process + 0x2c]
    })
    .run()
    .assert_same();
}

/// The float next to `x`, up or down the number line.
fn next_float(x: f32, up: bool) -> f32 {
    if x == 0.0 {
        let tiny = f32::from_bits(1);
        return if up { tiny } else { -tiny };
    }
    let b = x.to_bits();
    f32::from_bits(if (x > 0.0) == up { b + 1 } else { b - 1 })
}

/// `x` moved `k` floats along the number line.
fn float_steps(x: f32, k: i32) -> f32 {
    (0..k.abs()).fold(x, |v, _| next_float(v, k > 0))
}

/// `n . p` as the exe's 53-bit code sums it: `(n0 p0 + n1 p1) + n2 p2` in `f64`.
fn dot_f64(n: [f32; 3], p: [f32; 3]) -> f64 {
    (f64::from(n[0]) * f64::from(p[0]) + f64::from(n[1]) * f64::from(p[1]))
        + f64::from(n[2]) * f64::from(p[2])
}

/// Tilted plane normals, normalised in `f64` and stored as floats: in the plane `z = 0`, a general
/// direction, and one with a z component of 1e-4.
fn tilted_normals() -> [[f32; 3]; 3] {
    [[0.6, 0.8, 0.0], [0.267, 0.535, 0.802], [0.6, 0.8, 1e-4]].map(|n: [f64; 3]| {
        let length = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        #[allow(clippy::cast_possible_truncation)]
        n.map(|v| (v / length) as f32)
    })
}

/// The box test against one tilted plane (plane 0 alone active) through a point: the box's half
/// extents are 1e-30, so its eight corners round to its centre and the answer is the side of that one
/// point. The plane's constant is the centre's `f64` distance stored as a float, moved -3 to +3
/// floats, so the 53-bit distance lands within a few ulps of zero on either side (and at exactly the
/// rounding of the stored constant). The last two points make the first two products cancel exactly
/// (`(n1 1024, -n0 1024, 2^-30)` and `(n1 4096, -n0 4096, -3 2^-31)`) beside a third one whose low
/// bits lie below the second product's last bit, so the other summation order rounds them away. Under the other threads' control word, bit for bit with the translation.
#[test]
fn within_frustum_tilted_planes() {
    Diff::new(entry!(
        0x00c3_87f0,
        process::within_frustum(Ptr<_>, Ptr<_>) -> bool
    ))
    .common()
    .ignore_calls(BOX_CALLEES)
    .other_threads()
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
        Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
        Input::Flag,
    ])
    .setup(|e, case| {
        let s = scene(e);
        let n0 = tilted_normals()[case.word(0) as usize];
        let sign = if case.word(3) != 0 { -1.0 } else { 1.0 };
        let n = n0.map(|v| v * sign);
        let points: [[f32; 3]; 5] = [
            [1234.567, -876.5432, 100.25],
            [-32_500.0, 17_000.3, -2_500.7],
            [0.1234, 0.5678, -0.9012],
            [96_000.5, -48_000.25, 4_096.125],
            [7.0, -11.0, 13.0],
        ];
        let p = match case.word(1) as usize {
            5 => [n[1] * 1024.0, -n[0] * 1024.0, 2f32.powi(-30)],
            6 => [n[1] * 4096.0, -n[0] * 4096.0, -3.0 * 2f32.powi(-31)],
            i => points[i],
        };
        #[allow(clippy::cast_possible_truncation)]
        let at = dot_f64(n, p) as f32;
        let constant = float_steps(at, case.word(2) as i32 - 3);
        let planes = s.process + 0x2c;
        for (i, v) in n.iter().enumerate() {
            e.mem.set_u32(planes + 4 * i as u32, v.to_bits());
        }
        e.mem.set_u32(planes + 0xc, constant.to_bits());
        e.mem.set_u32(planes + 0x60, 1);
        let tiny = 1e-30f32.to_bits();
        let b = real_aabb(e, p[0].to_bits(), p[1].to_bits(), tiny, tiny, 0);
        e.mem.set_u32(b + 0x14, p[2].to_bits());
        e.mem.set_u32(b + 0x1c, tiny);
        vec![b, planes]
    })
    .run()
    .assert_same();
}

/// A tiny pseudo-random sequence (xorshift), so the census repeats.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    /// Uniform in `[lo, hi)`.
    #[allow(clippy::cast_precision_loss)]
    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * ((self.next() >> 11) as f64 / (1u64 << 53) as f64)
    }
}

/// How far from a plane a corner may be where the main thread's exe and the native box test may
/// answer differently: the exe rounds each product, sum and the difference to 24 bits, at most
/// `2^-24` of each partial result, so within four times `2^-24` of the sum of the terms' sizes.
fn main_thread_margin(n: [f32; 3], p: [f32; 3], constant: f32) -> f64 {
    let size: f64 = (0..3)
        .map(|i| (f64::from(n[i]) * f64::from(p[i])).abs())
        .sum::<f64>()
        + f64::from(constant).abs();
    4.0 * size / f64::from(1u32 << 24)
}

/// The main thread's difference, measured: 4,000 random boxes and planes in game sizes (centres
/// within 100,000 units, half extents 1 to 2,000, a tenth of them flat, planes in any direction)
/// under the main thread's control word, the translation (the exe's 24-bit arithmetic) against the
/// native box test. Half the planes pass through the box's corner farthest in front, moved -2 to +2
/// floats, where the two may part; the rest lie anywhere. Every case where they answer differently
/// must have its deciding corner within [`main_thread_margin`] of the plane: that is the only kind of
/// difference. The count and the largest such distance in game units are printed (`--nocapture`).
#[test]
fn within_frustum_main_thread_differences() {
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    let (mut differences, mut largest, mut largest_at) = (0u32, 0.0f64, 0.0f64);
    for i in 0..4_000 {
        let mut e = Engine::new_untyped_for_test();
        let s = scene(&mut e);
        #[allow(clippy::cast_possible_truncation)]
        let f = |v: f64| v as f32;
        let raw = [0; 3].map(|_| rng.range(-1.0, 1.0));
        let length = raw.iter().map(|v| v * v).sum::<f64>().sqrt().max(1e-9);
        let n = raw.map(|v| f(v / length));
        let centre = [0; 3].map(|_| f(rng.range(-100_000.0, 100_000.0)));
        let mut half = [0; 3].map(|_| f(rng.range(1.0, 2_000.0)));
        if i % 10 == 0 {
            half[2] = 0.0;
        }
        // The corners as the exe makes them (each step one float operation).
        let corners: Vec<[f32; 3]> = (0..8)
            .filter(|k| half[2] != 0.0 || k & 1 != 0)
            .map(|k| {
                std::array::from_fn(|a| {
                    let mut v = centre[a];
                    for (axis, h) in half.iter().enumerate() {
                        if axis == a {
                            v = if k >> (2 - axis) & 1 != 0 {
                                v - h
                            } else {
                                v + h
                            };
                        } else {
                            // The other axes' points add or subtract zero.
                            v = if k >> (2 - axis) & 1 != 0 {
                                v - 0.0
                            } else {
                                v + 0.0
                            };
                        }
                    }
                    v
                })
            })
            .collect();
        let front = *corners
            .iter()
            .max_by(|a, b| dot_f64(n, **a).total_cmp(&dot_f64(n, **b)))
            .expect("corners");
        #[allow(clippy::cast_possible_truncation)]
        let constant = if i % 2 == 0 {
            float_steps(dot_f64(n, front) as f32, (rng.next() % 5) as i32 - 2)
        } else {
            f(rng.range(-150_000.0, 150_000.0))
        };
        let planes = s.process + 0x2c;
        for (a, v) in n.iter().enumerate() {
            e.mem.set_u32(planes + 4 * a as u32, v.to_bits());
        }
        e.mem.set_u32(planes + 0xc, constant.to_bits());
        e.mem.set_u32(planes + 0x60, 1);
        let b = real_aabb(
            &mut e,
            centre[0].to_bits(),
            centre[1].to_bits(),
            half[0].to_bits(),
            half[2].to_bits(),
            0,
        );
        e.mem.set_u32(b + 0x14, centre[2].to_bits());
        e.mem.set_u32(b + 0x1c, half[1].to_bits());
        let exe = under(&mut e, MAIN_THREAD, |e| {
            e.call(0x00c3_87f0, &engine_core::args![b, planes]).eax & 0xff
        });
        let native = under(&mut e, MAIN_THREAD, |e| {
            u32::from(process::within_frustum(e, Ptr::new(b), Ptr::new(planes)))
        });
        if exe != native {
            differences += 1;
            let distance = (dot_f64(n, front) - f64::from(constant)).abs();
            let margin = main_thread_margin(n, front, constant);
            assert!(
                distance <= margin,
                "case {i}: answers differ with the deciding corner {distance} from the plane, past {margin}"
            );
            if distance > largest {
                largest = distance;
                largest_at = front.iter().map(|v| f64::from(v.abs())).fold(0.0, f64::max);
            }
        }
    }
    println!(
        "main thread: {differences} of 4000 boxes answered differently; the deciding corner at most \
         {largest} units from the plane (coordinates there up to {largest_at})"
    );
    assert!(
        differences > 0,
        "the census should find the main thread's rounding cases"
    );
}

#[test]
fn within_frustum() {
    // The box's centre x, its third half extent, the active planes.
    Diff::new(entry!(
        0x00c3_87f0,
        process::within_frustum(Ptr<_>, Ptr<_>) -> bool
    ))
    .common()
    .ignore_calls(BOX_CALLEES)
    .inputs(&[Input::F32, Input::F32, Input::Of(&[0x3f, 0x2, 0])])
    .max_cases(192)
    .setup(|e, case| {
        let s = scene(e);
        let b = aabb(e, &s, case.f32(0).to_bits(), case.f32(1).to_bits(), 0, 0);
        e.mem.set_u32(s.process + 0x8c, case.word(2));
        vec![b, s.process + 0x2c]
    })
    .run()
    .assert_same();
}

#[test]
fn cull() {
    // Flags: app-culled or not; the process: a stand-in, the real one, or one whose `Process` slot
    // (+0x44) holds `NiCullingProcess`'s (`00a69640`, called directly) with no active planes or all six.
    Diff::new(entry!(0x00a5_9e00, visible::cull(Ptr<_>, Ptr<_>)))
        .common()
        .inputs(&[Input::Of(&[0, 1, 0x1001, 0x800]), Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            let s = scene(e);
            e.mem.set_u32(s.geometry + 0x30, case.word(0));
            let process = match case.word(1) {
                1 => s.process,
                0 => {
                    let p = e.mem.alloc(0xc8);
                    e.mem.set_u32(p, s.stand_in_vt);
                    p
                }
                planes => {
                    let p = e.mem.alloc(0xc8);
                    let vt = e.mem.alloc(0x100);
                    let slots = e.mem.bytes(s.stand_in_vt, 0x100);
                    e.mem.write(vt, &slots);
                    e.mem.set_u32(vt + 0x44, 0x00a6_9640);
                    e.mem.set_u32(p, vt);
                    e.mem.set_u32(p + 0x8c, if planes == 3 { 0x3f } else { 0 });
                    p
                }
            };
            vec![s.geometry, process]
        })
        .run()
        .assert_same();
}

#[test]
fn node_on_visible() {
    // The node's bound: none or with a radius; the real process or a stand-in.
    Diff::new(entry!(
        0x00a5_dbe0,
        visible::node_on_visible(Ptr<_>, Ptr<_>)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1]), Input::F32, Input::Flag])
    .setup(|e, case| {
        let s = scene(e);
        let b = if case.word(0) != 0 {
            bound_of(e, 0, 0, 0, case.f32(1).to_bits())
        } else {
            0
        };
        e.mem.set_u32(s.node + 0x20, b);
        let process = if case.word(2) != 0 {
            s.process
        } else {
            let p = e.mem.alloc(0xc8);
            e.mem.set_u32(p, s.stand_in_vt);
            p
        };
        vec![s.node, process]
    })
    .run()
    .assert_same();
}

/// The read-ahead before the children are walked reads only what is mapped: an app-culled child (its walk
/// reads its flags and stops) whose bound, vtable or both point at unmapped memory, in the slot that is
/// empty in the scene, changes nothing and stops nothing; nor does a node with no slot in use whose
/// children's storage is unmapped. The node in each of its two walks, with the read-ahead on and off.
#[test]
fn children_read_ahead_skips_dangling_words() {
    const UNMAPPED: u32 = 0xffff_0040;
    let setup = |e: &mut Engine, case: &Case| {
        let s = scene(e);
        assert!(
            !e.mem.is_mapped(UNMAPPED),
            "the dangling words point at unmapped memory"
        );
        let (bound, vt) = match case.word(0) {
            0 => (bound_of(e, 0, 0, 0, ONE), s.node_vt),
            1 => (UNMAPPED, s.node_vt),
            2 => (bound_of(e, 0, 0, 0, ONE), UNMAPPED),
            _ => (UNMAPPED, UNMAPPED),
        };
        let culled = object(e, 0xac, vt, bound, culling::FLAG_APP_CULLED);
        let slots = e.mem.u32(s.node + 0xa0);
        e.mem.set_u32(slots + 8, culled);
        if case.word(0) == 4 {
            // No slot in use, and the children's storage at unmapped memory: the walk reads neither.
            e.mem.set_u16(s.node + 0xa6, 0);
            e.mem.set_u32(s.node + 0xa0, UNMAPPED);
        }
        (s, culled)
    };
    // With the read-ahead and without it (the same comparison with the translation both times).
    for on in [true, false] {
        culling::read_ahead_set_for_tests(on);
        Diff::new(entry!(
            0x00a5_dbe0,
            visible::node_on_visible(Ptr<_>, Ptr<_>)
        ))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(move |e, case| {
            let (s, _) = setup(e, case);
            vec![s.node, s.process]
        })
        .run()
        .assert_same();
        // The same node as a multi-bound node's base (no multi-bound: its children walked in mode 0).
        Diff::new(entry!(
            0x00c4_6f60,
            visible::multibound_node_on_visible(Ptr<_>, Ptr<_>)
        ))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(move |e, case| {
            let (s, _) = setup(e, case);
            let node = e.mem.alloc(0xb4);
            let bytes = e.mem.bytes(s.node, 0xac).to_vec();
            for (i, b) in bytes.iter().enumerate() {
                e.mem.set_u8(node + i as u32, *b);
            }
            e.mem.set_u32(node + 0xac, 0);
            e.mem.set_u32(node + 0xb0, 0);
            vec![node, s.process]
        })
        .run()
        .assert_same();
    }
    culling::read_ahead_set_for_tests(true);
}

#[test]
fn geometry_on_visible() {
    Diff::new(entry!(
        0x00a7_fd90,
        visible::geometry_on_visible(Ptr<_>, Ptr<_>)
    ))
    .common()
    // The accumulator's answer; the process: the real one (`AppendVirtual` typed in its slot) or a stand-in.
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        let s = scene(e);
        e.mem.set_u32(s.accumulator + 0x10, case.word(0));
        let process = if case.word(1) != 0 {
            s.process
        } else {
            let p = e.mem.alloc(0xc8);
            e.mem.set_u32(p, s.stand_in_vt);
            p
        };
        vec![s.geometry, process]
    })
    .goes_by_address(&[0x00a2_9680])
    .run()
    .assert_same();
}

#[test]
fn multibound_node_on_visible() {
    // Process mode; non-null children; a multi-bound; the shape's last verdict; its answer; the shape:
    // a stand-in, or the real box (its test typed, called directly) inside, outside or with a NaN
    // centre; the last child a multi-bound node of its own (nested) with a real box, inside or outside.
    Diff::new(entry!(
        0x00c4_6f60,
        visible::multibound_node_on_visible(Ptr<_>, Ptr<_>)
    ))
    .common()
    .ignore_calls(BOX_CALLEES)
    .inputs(&[
        Input::Of(&[0, 1, 3, 4, 5]),
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 1, 2, 7]),
        Input::Flag,
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        let s = scene(e);
        let node = e.mem.alloc(0xb4);
        let bytes = e.mem.bytes(s.node, 0xac).to_vec();
        for (i, b) in bytes.iter().enumerate() {
            e.mem.set_u8(node + i as u32, *b);
        }
        e.mem
            .set_u16(node + 0xa8, if case.word(1) != 0 { 3 } else { 0 });
        let shape = match case.word(5) {
            0 => aabb(e, &s, 0, ONE, case.word(3), case.word(4)),
            1 => real_aabb(e, 0, 0, ONE, ONE, case.word(3)),
            2 => real_aabb(e, 0x41a0_0000, 0, ONE, ONE, case.word(3)),
            _ => real_aabb(e, 0x7fc0_0000, 0, ONE, ONE, case.word(3)),
        };
        let multibound = e.mem.alloc(0x10);
        e.mem.set_u32(multibound + 0xc, shape);
        e.mem
            .set_u32(node + 0xac, if case.word(2) != 0 { multibound } else { 0 });
        e.mem.set_u32(node + 0xb0, 2);
        if case.word(6) != 0 {
            // A multi-bound node of its own as the last child (its `OnVisible` the exe's), with one
            // geometry, a real box in or out and mode 0; the outer node culls its children in mode 4.
            let vt = vtable(e, &[(0xd4, 0x00c4_6f60)]);
            let bound = bound_of(e, 0, 0, 0, TWO);
            let nested = object(e, 0xb4, vt, bound, 0);
            let slots = e.mem.alloc(4);
            e.mem.set_u32(slots, s.children[0]);
            e.mem.set_u32(nested + 0xa0, slots);
            e.mem.set_u16(nested + 0xa4, 1);
            e.mem.set_u16(nested + 0xa6, 1);
            e.mem.set_u16(nested + 0xa8, 1);
            let cx = if case.word(6) == 1 { 0 } else { 0x41a0_0000 };
            let inner_shape = real_aabb(e, cx, 0, ONE, ONE, 0);
            let inner_bound = e.mem.alloc(0x10);
            e.mem.set_u32(inner_bound + 0xc, inner_shape);
            e.mem.set_u32(nested + 0xac, inner_bound);
            e.mem.set_u32(nested + 0xb0, 0);
            let outer_slots = e.mem.alloc(0x10);
            for (i, c) in [s.children[0], s.children[1], 0, nested].iter().enumerate() {
                e.mem.set_u32(outer_slots + 4 * i as u32, *c);
            }
            e.mem.set_u32(node + 0xa0, outer_slots);
            e.mem.set_u32(node + 0xb0, 4);
        }
        e.mem.set_u32(s.process + 0x90, case.word(0));
        vec![node, s.process]
    })
    .run()
    .assert_same();
}

/// `bound_update`'s words for a case of [`bound_inputs`]`(4)`: the source bound, its transform, the
/// bound written.
fn bound_update_words(e: &mut Engine, case: &Case) -> Vec<u32> {
    stand_ins(e);
    let from = bound_of(
        e,
        bits(case, 0),
        bits(case, 4),
        bits(case, 5),
        bits(case, 1),
    );
    let t = e.mem.alloc(0x34);
    bound_transform_at(e, t, case, 4);
    let out = bound_of(e, 0, 0, 0, 0);
    vec![out, from, t]
}

#[test]
fn bound_update() {
    // The source centre's x, its radius, the scale, a matrix entry; the sweep fills the rest of the
    // centre, the matrix and the translation. Under the other threads' control word bit for bit, every
    // input.
    Diff::new(entry!(
        0x00a7_fdd0,
        update::bound_update(Ptr<_>, Ptr<_>, Ptr<_>)
    ))
    .common()
    .other_threads()
    .inputs(&bound_inputs(4))
    .max_cases(384)
    .setup(bound_update_words)
    .run()
    .assert_same();
    // Under the main thread's, every float in 2^-4 to 4 ([`unit`]): each row's dot product is a sum of
    // three products the exe rounds at each step, at most 4 * 2^-24 of the products' sizes (below 48)
    // from the native sum, then times the scale (below 4) and plus the translation. Within 4 ulps, or
    // 2^-13 in value.
    let report = Diff::new(entry!(
        0x00a7_fdd0,
        update::bound_update(Ptr<_>, Ptr<_>, Ptr<_>)
    ))
    .common()
    .main_thread(4)
    .float_abs(2f32.powi(-13))
    .inputs(&bound_inputs(4))
    .max_cases(384)
    .setup(|e, case| bound_update_words(e, &folded(case, unit)))
    .run();
    println!("bound_update on the main thread: {report}");
    report.assert_same();
}

/// `bound_transform`'s words for a case of [`bound_inputs`]`(1)`: the bound, its transform.
fn bound_transform_words(e: &mut Engine, case: &Case) -> Vec<u32> {
    stand_ins(e);
    let b = bound_of(
        e,
        bits(case, 0),
        bits(case, 4),
        bits(case, 5),
        bits(case, 1),
    );
    let t = e.mem.alloc(0x34);
    bound_transform_at(e, t, case, 1);
    vec![b, t]
}

#[test]
fn bound_transform() {
    // The centre's x, the radius, the scale, a matrix entry; the sweep fills the rest of the centre,
    // the matrix and the translation. Under the other threads' control word bit for bit, every input.
    Diff::new(entry!(0x00a7_fea0, update::bound_transform(Ptr<_>, Ptr<_>)))
        .common()
        .other_threads()
        .inputs(&bound_inputs(1))
        .max_cases(384)
        .setup(bound_transform_words)
        .run()
        .assert_same();
    // Under the main thread's, as `bound_update`'s. Within 4 ulps, or 2^-13 in value.
    let report = Diff::new(entry!(0x00a7_fea0, update::bound_transform(Ptr<_>, Ptr<_>)))
        .common()
        .main_thread(4)
        .float_abs(2f32.powi(-13))
        .inputs(&bound_inputs(1))
        .max_cases(384)
        .setup(|e, case| bound_transform_words(e, &folded(case, unit)))
        .run();
    println!("bound_transform on the main thread: {report}");
    report.assert_same();
}

#[test]
fn geometry_update_world_bound() {
    // A world bound or none; flags; the bound's radius; a skin.
    Diff::new(entry!(
        0x00a8_0710,
        update::geometry_update_world_bound(Ptr<_>)
    ))
    .common()
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 0x0008_0000, 0x0008_2000, 0x0040_0000, 0x0048_0000]),
        Input::Of(FEW_FLOATS),
        Input::Flag,
    ])
    .setup(|e, case| {
        let s = scene(e);
        let g = s.geometry;
        let b = if case.word(0) != 0 {
            bound_of(e, ONE, ONE, ONE, case.word(2))
        } else {
            0
        };
        e.mem.set_u32(g + 0x20, b);
        e.mem.set_u32(g + 0x30, case.word(1));
        e.mem
            .set_u32(g + 0xbc, if case.word(3) != 0 { 0x0300_1000 } else { 0 });
        vec![g]
    })
    .run()
    .assert_same();
}

#[test]
fn set_center_and_radius() {
    // The radius, the centre's x.
    Diff::new(entry!(
        0x004a_51d0,
        update::set_center_and_radius(Ptr<_>, Ptr<_>, f32)
    ))
    .common()
    // A NaN's payload as x87 and SSE pick it differently, and a signalling NaN copied as it is.
    .allow_nan_payloads()
    .inputs(&[
        Input::F32,
        Input::F32,
        Input::F32Swept(ONE),
        Input::F32Swept(TWO),
    ])
    .setup(|e, case| {
        stand_ins(e);
        let b = bound_of(e, 0, 0, 0, 0);
        let c = bound_of(e, bits(case, 1), bits(case, 2), bits(case, 3), 0);
        vec![b, c, case.f32(0).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn ensure_world_bound() {
    Diff::new(entry!(0x0054_67e0, update::ensure_world_bound(Ptr<_>)))
        .common()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let s = scene(e);
            if case.word(0) == 0 {
                e.mem.set_u32(s.geometry + 0x20, 0);
            }
            vec![s.geometry]
        })
        .run()
        .assert_same();
}

#[test]
fn node_update_world_bound() {
    // Flags; the first child's radius; the last child's radius; the node's own bound or none.
    // Under the other threads' control word bit for bit, every input.
    Diff::new(entry!(0x00a5_e2d0, update::node_update_world_bound(Ptr<_>)))
        .common()
        .other_threads()
        .inputs(&[
            Input::Of(&[0x0008_0000, 0, 0x0008_2000]),
            Input::F32,
            Input::Of(FEW_FLOATS),
            Input::Flag,
        ])
        .max_cases(256)
        .setup(|e, case| {
            let s = scene(e);
            e.mem.set_u32(s.node + 0x30, case.word(0));
            let first = e.mem.u32(s.children[0] + 0x20);
            e.mem.set_u32(first + 0xc, case.f32(1).to_bits());
            let last = e.mem.u32(s.children[3] + 0x20);
            e.mem.set_u32(last + 0xc, case.word(2));
            if case.word(3) == 0 {
                e.mem.set_u32(s.node + 0x20, 0);
            }
            vec![s.node]
        })
        .run()
        .assert_same();
    // Under the main thread's, the floats in 2^-4 to 4 ([`unit`]), the children's centres small
    // integers and the last child's radius 0, so one merge runs (see `merge`: its squared distance
    // exact, the rest within the tolerance; a second merge would hand the root the first's moved centre,
    // whose last bits are native, as the call's words). Within 4 ulps, or 2^-14 in value.
    let report = Diff::new(entry!(0x00a5_e2d0, update::node_update_world_bound(Ptr<_>)))
        .common()
        .main_thread(4)
        .float_abs(2f32.powi(-14))
        .inputs(&[
            Input::Of(&[0x0008_0000, 0, 0x0008_2000]),
            Input::F32,
            Input::Of(FEW_FLOATS),
            Input::Flag,
        ])
        .max_cases(256)
        .setup(|e, case| {
            let case = &folded(case, unit);
            let s = scene(e);
            e.mem.set_u32(s.node + 0x30, case.word(0));
            let first = e.mem.u32(s.children[0] + 0x20);
            e.mem.set_u32(first + 0xc, case.f32(1).to_bits());
            let last = e.mem.u32(s.children[3] + 0x20);
            e.mem.set_u32(last + 0xc, case.word(2));
            if case.word(3) == 0 {
                e.mem.set_u32(s.node + 0x20, 0);
            }
            e.mem.set_u32(last + 0xc, 0);
            for (child, centre) in [
                (0, [1.0f32, 2.0, 3.0]),
                (1, [4.0, -2.0, 1.0]),
                (3, [-3.0, 5.0, 2.0]),
            ] {
                let bound = e.mem.u32(s.children[child] + 0x20);
                for (k, v) in (0u32..).zip(centre) {
                    e.mem.set_f32(bound + 4 * k, v);
                }
            }
            vec![s.node]
        })
        .run();
    println!("node_update_world_bound on the main thread: {report}");
    report.assert_same();
}

#[test]
fn update_world_transform() {
    // A parent or none; flags; a parent's matrix entry.
    Diff::new(entry!(0x00a6_8bf0, update::update_world_transform(Ptr<_>)))
        .common()
        .inputs(&[Input::Flag, Input::Of(&[0, 0x200]), Input::F32])
        .setup(|e, case| {
            let s = scene(e);
            let g = s.geometry;
            e.mem.set_u32(s.node + 0x68 + 4, case.f32(2).to_bits());
            if case.word(0) == 0 {
                e.mem.set_u32(g + 0x18, 0);
            }
            e.mem.set_u32(g + 0x30, case.word(1));
            vec![g]
        })
        .run()
        .assert_same();
}

#[test]
fn update_world_data() {
    // A collision object or none.
    Diff::new(entry!(0x00a6_8c60, update::update_world_data(Ptr<_>, u32)))
        .common()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let s = scene(e);
            if case.word(0) != 0 {
                let collision = e.mem.alloc(0x10);
                e.mem.set_u32(collision, s.stand_in_vt);
                e.mem.set_u32(s.geometry + 0x1c, collision);
            }
            vec![s.geometry, 0x77]
        })
        .run()
        .assert_same();
}

#[test]
fn plane_through() {
    // The normal's y, the point's x.
    // Under the other threads' control word bit for bit, every input.
    Diff::new(entry!(
        0x00a6_9990,
        update::plane_through(Ptr<_>, Ptr<_>, Ptr<_>) -> Ptr
    ))
    .common()
    .other_threads()
    .inputs(&[
        Input::F32,
        Input::F32,
        Input::F32Swept(HALF_F),
        Input::F32Swept(0xbf80_0000),
        Input::F32Swept(TWO),
        Input::F32Swept(MINUS_TEN),
    ])
    .setup(|e, case| {
        stand_ins(e);
        let plane = bound_of(e, 0, 0, 0, 0);
        let n = bound_of(e, bits(case, 2), bits(case, 0), bits(case, 3), 0);
        let p = bound_of(e, bits(case, 1), bits(case, 4), bits(case, 5), 0);
        vec![plane, n, p]
    })
    .run()
    .assert_same();
    // Under the main thread's, the floats in 2^-4 to 4 ([`unit`]): the constant is a sum of three
    // products the exe rounds at each step, at most 4 * 2^-24 of the products' sizes (below 48) from
    // the native sum. Within 4 ulps, or 2^-16 in value.
    let report = Diff::new(entry!(
        0x00a6_9990,
        update::plane_through(Ptr<_>, Ptr<_>, Ptr<_>) -> Ptr
    ))
    .common()
    .main_thread(4)
    .float_abs(2f32.powi(-16))
    .inputs(&[
        Input::F32,
        Input::F32,
        Input::F32Swept(HALF_F),
        Input::F32Swept(0xbf80_0000),
        Input::F32Swept(TWO),
        Input::F32Swept(MINUS_TEN),
    ])
    .setup(|e, case| {
        let case = &folded(case, unit);
        stand_ins(e);
        let plane = bound_of(e, 0, 0, 0, 0);
        let n = bound_of(e, bits(case, 2), bits(case, 0), bits(case, 3), 0);
        let p = bound_of(e, bits(case, 1), bits(case, 4), bits(case, 5), 0);
        vec![plane, n, p]
    })
    .run();
    println!("plane_through on the main thread: {report}");
    report.assert_same();
}

#[test]
fn active_state() {
    // The last plane set in use; the reserved size.
    Diff::new(entry!(0x00c4_9050, compound::active_state(Ptr<_>) -> u32))
        .common()
        .inputs(&[Input::Of(&[0xffff_ffff, 0, 1, 5]), Input::Of(&[0, 1, 2, 8])])
        .setup(|e, case| {
            stand_ins(e);
            let f = compound_frustum(e, 6, 0, 0x2b);
            e.mem.set_u32(f + 0x24, case.word(0));
            e.mem.set_u32(f + 0x10, case.word(1));
            e.mem.set_u32(e.mem.u32(f + 8) + 0x60, 0x11);
            vec![f]
        })
        .run()
        .assert_same();
}

#[test]
fn set_active_state() {
    Diff::new(entry!(0x00c4_9100, compound::set_active_state(Ptr<_>, u32)))
        .common()
        .inputs(&[Input::Of(&[0xffff_ffff, 0, 1, 5]), Input::Of(&[0, 1, 2, 8])])
        .setup(|e, case| {
            stand_ins(e);
            let f = compound_frustum(e, 6, 0, 0x2b);
            e.mem.set_u32(f + 0x24, case.word(0));
            e.mem.set_u32(f + 0x10, case.word(1));
            let state = e.mem.alloc(0x20);
            for i in 0..8 {
                e.mem.set_u32(state + 4 * i, 0x100 + i);
            }
            vec![f, state]
        })
        .run()
        .assert_same();
}

#[test]
fn compound_process() {
    // The object's radius (or no bound); skipping the view frustum; operations in use; the
    // object's centre x.
    Diff::new(entry!(
        0x00c4_91a0,
        compound::process(Ptr<_>, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[
        Input::Of(&[0x3f80_0000, 0, 0x7fc0_0000, 0xffff_ffff]),
        Input::Flag,
        Input::Of(&[0, 6, 4]),
        Input::F32,
    ])
    .max_cases(256)
    .setup(|e, case| {
        let s = scene(e);
        let b = if case.word(0) == 0xffff_ffff {
            0
        } else {
            bound_of(e, case.f32(3).to_bits(), 0, 0, case.word(0))
        };
        let o = object(e, 0xc8, s.stand_in_vt, b, 0);
        let ops = i32::try_from(case.word(2)).unwrap_or(0);
        let f = compound_frustum(e, ops, u8::from(case.word(1) != 0), 0x3f);
        if ops == 4 {
            // The program starts at the occluder test.
            e.mem.set_u32(f + 0x2c, 2);
        }
        vec![f, o]
    })
    .run()
    .assert_same();
}

#[test]
fn set_camera() {
    // Under the other threads' control word bit for bit, every input.
    Diff::new(entry!(0x00c4_7980, compound::set_camera(Ptr<_>, u32)))
        .common()
        .other_threads()
        .ignore_calls(&[PLANE_THROUGH])
        .inputs(&[Input::Flag, Input::F32])
        .setup(|e, case| {
            let s = scene(e);
            let f = compound_frustum(e, 6, 1, 0x3f);
            e.mem.set_u8(f, 1);
            let c = camera(e, &s, case.f32(1).to_bits());
            vec![f, if case.word(0) != 0 { c } else { 0 }]
        })
        .run()
        .assert_same();
    // Under the main thread's, the floats in 2^-4 to 4 ([`unit`]): the planes as in
    // `frustum_planes_set`. Within 4 ulps, or 2^-12 in value.
    let report = Diff::new(entry!(0x00c4_7980, compound::set_camera(Ptr<_>, u32)))
        .common()
        .main_thread(4)
        .float_abs(2f32.powi(-12))
        .ignore_calls(&[PLANE_THROUGH])
        .inputs(&[Input::Flag, Input::F32])
        .setup(|e, case| {
            let case = &folded(case, unit);
            let s = scene(e);
            let f = compound_frustum(e, 6, 1, 0x3f);
            e.mem.set_u8(f, 1);
            let c = camera(e, &s, case.f32(1).to_bits());
            vec![f, if case.word(0) != 0 { c } else { 0 }]
        })
        .run();
    println!("set_camera on the main thread: {report}");
    report.assert_same();
}

#[test]
fn walk_of_the_scene() {
    // The whole walk from the scene form of Process: every function of the path at once, the
    // node's children inside, outside and on the frustum, with the left edge swept.
    // Under the other threads' control word bit for bit, every input.
    Diff::new(entry!(
        0x00c4_f070,
        process::bs_process_scene(Ptr<_>, u32, Ptr<_>, u32)
    ))
    .common()
    .other_threads()
    .ignore_calls(&[PLANE_THROUGH])
    .inputs(&[Input::F32, Input::Of(FEW_FLOATS)])
    .max_cases(64)
    .setup(|e, case| {
        let s = scene(e);
        let c = camera(e, &s, case.f32(0).to_bits());
        let inner = s.children[3];
        let b = e.mem.u32(inner + 0x20);
        e.mem.set_u32(b + 0xc, case.word(1));
        vec![s.process, c, s.node, 0]
    })
    .run()
    .assert_same();
    // Under the main thread's, the floats in 2^-4 to 4 ([`unit`]): the planes as in
    // `frustum_planes_set`; the walk's verdicts read them. Bit for bit (0 ulps): the planes are exact on main.
    let report = Diff::new(entry!(
        0x00c4_f070,
        process::bs_process_scene(Ptr<_>, u32, Ptr<_>, u32)
    ))
    .common()
    .main_thread(0)
    .ignore_calls(&[PLANE_THROUGH])
    .inputs(&[Input::F32, Input::Of(FEW_FLOATS)])
    .max_cases(64)
    .setup(|e, case| {
        let case = &folded(case, unit);
        let s = scene(e);
        let c = camera(e, &s, case.f32(0).to_bits());
        let inner = s.children[3];
        let b = e.mem.u32(inner + 0x20);
        e.mem.set_u32(b + 0xc, case.word(1));
        vec![s.process, c, s.node, 0]
    })
    .run();
    println!("walk_of_the_scene on the main thread: {report}");
    report.assert_same();
}

#[test]
fn frustum_planes_set() {
    // Orthographic or not; one edge (left, also the near distance); a rotation entry; the
    // translation's x. The plane constructor is done in place. The sweep fills the other edges
    // (arguments 4-7), the other rotation entries (8-15) and the translation's y and z (16, 17).
    // Under the other threads' control word bit for bit, every input.
    Diff::new(entry!(
        0x00a7_4e10,
        planes::frustum_planes_set(Ptr<_>, Ptr<_>, Ptr<_>)
    ))
    .common()
    .other_threads()
    .ignore_calls(&[PLANE_THROUGH])
    .inputs(
        &[Input::Flag, Input::F32, Input::F32, Input::F32]
            .into_iter()
            .chain([ONE, 0x3f40_0000, 0xbf40_0000, 0x447a_0000].map(Input::F32Swept))
            .chain(swept_rotation(0))
            .chain([TWO, MINUS_TEN].map(Input::F32Swept))
            .collect::<Vec<_>>(),
    )
    .max_cases(320)
    .setup(|e, case| {
        stand_ins(e);
        let planes = e.mem.alloc(0x64);
        let frustum = e.mem.alloc(0x1c);
        let edges = [
            bits(case, 1),
            bits(case, 4),
            bits(case, 5),
            bits(case, 6),
            bits(case, 1),
            bits(case, 7),
        ];
        for (i, w) in edges.iter().enumerate() {
            e.mem.set_u32(frustum + 4 * i as u32, *w);
        }
        e.mem.set_u8(frustum + 0x18, u8::from(case.word(0) != 0));
        let t = e.mem.alloc(0x34);
        let m = rotation_from(case, 0, 2, 8);
        transform_at(
            e,
            t,
            m,
            [bits(case, 3), bits(case, 16), bits(case, 17)],
            ONE,
        );
        vec![planes, frustum, t]
    })
    .run()
    .assert_same();
    // Under the main thread's, the floats in 2^-4 to 4 ([`unit`]), which keep every step normal: each
    // plane's constant (a sum of three products) and each edge's length (a `double` step) round at each
    // step as the exe's 24-bit code does (`planes::step`), so bit for bit (`sums_in_the_exe_order` pins
    // a case where rounding once differs).
    let report = Diff::new(entry!(
        0x00a7_4e10,
        planes::frustum_planes_set(Ptr<_>, Ptr<_>, Ptr<_>)
    ))
    .common()
    .main_thread(0)
    .ignore_calls(&[PLANE_THROUGH])
    .inputs(
        &[Input::Flag, Input::F32, Input::F32, Input::F32]
            .into_iter()
            .chain([ONE, 0x3f40_0000, 0xbf40_0000, 0x447a_0000].map(Input::F32Swept))
            .chain(swept_rotation(0))
            .chain([TWO, MINUS_TEN].map(Input::F32Swept))
            .collect::<Vec<_>>(),
    )
    .max_cases(320)
    .setup(|e, case| {
        let case = &folded(case, unit);
        stand_ins(e);
        let planes = e.mem.alloc(0x64);
        let frustum = e.mem.alloc(0x1c);
        let edges = [
            bits(case, 1),
            bits(case, 4),
            bits(case, 5),
            bits(case, 6),
            bits(case, 1),
            bits(case, 7),
        ];
        for (i, w) in edges.iter().enumerate() {
            e.mem.set_u32(frustum + 4 * i as u32, *w);
        }
        e.mem.set_u8(frustum + 0x18, u8::from(case.word(0) != 0));
        let t = e.mem.alloc(0x34);
        let m = rotation_from(case, 0, 2, 8);
        transform_at(
            e,
            t,
            m,
            [bits(case, 3), bits(case, 16), bits(case, 17)],
            ONE,
        );
        vec![planes, frustum, t]
    })
    .run();
    println!("frustum_planes_set on the main thread: {report}");
    report.assert_same();
}

/// `within_frustum` with the dispatch family on: its call of the box's corners (`00c39270`) is a Rust
/// call on the direct run. The box's corners copy the half extents as they are (native maths: a
/// signalling NaN keeps its payload).
#[test]
fn within_frustum_with_dispatch() {
    Diff::new(entry!(
        0x00c3_87f0,
        process::within_frustum(Ptr<_>, Ptr<_>) -> bool
    ))
    .with_dispatch()
    .ignore_calls(BOX_CALLEES)
    .allow_nan_payloads()
    .inputs(&[Input::F32, Input::F32, Input::Of(&[0x3f, 0x2, 0])])
    .max_cases(192)
    .setup(|e, case| {
        let s = scene(e);
        let b = aabb(e, &s, case.f32(0).to_bits(), case.f32(1).to_bits(), 0, 0);
        e.mem.set_u32(s.process + 0x8c, case.word(2));
        vec![b, s.process + 0x2c]
    })
    .run()
    .assert_same();
}

/// `update_world_transform` with the dispatch family on: its call of the transform product
/// (`0062c250`) is a Rust call on the direct run. Under the other threads' control word only: the
/// product is native maths, whose sums of products round once where the exe's 24-bit code rounds each
/// step, so on the main thread's word it parts from the exe in the last bits (the dispatch family's own
/// tests compare it there, within their tolerance); `update_world_transform` runs this function on both
/// words with the product by address.
#[test]
fn update_world_transform_with_dispatch() {
    Diff::new(entry!(0x00a6_8bf0, update::update_world_transform(Ptr<_>)))
        .with_dispatch()
        .control_words(&[0x027f])
        .allow_nan_payloads()
        .inputs(&[Input::Flag, Input::Of(&[0, 0x200]), Input::F32])
        .setup(|e, case| {
            let s = scene(e);
            let g = s.geometry;
            e.mem.set_u32(s.node + 0x68 + 4, case.f32(2).to_bits());
            if case.word(0) == 0 {
                e.mem.set_u32(g + 0x18, 0);
            }
            e.mem.set_u32(g + 0x30, case.word(1));
            vec![g]
        })
        .run()
        .assert_same();
}

// ---- The sums of products in the exe's order ----
//
// The differential tests compare the typed versions with their translations on generated floats, where
// another order of an `f64` sum of float products almost never rounds to another float. These check the
// order with values worked out by hand: the terms 2^31, -2^31 and 1 + 2^-23 cancel exactly to 1 + 2^-23
// when the first two are summed first, and give 1.0 when the last two are (-2^31 + 1 + 2^-23 rounds to
// 53 bits as a tie, to the even -(2^31 - 1)). On an engine with the translations only
// ([`Engine::new_untyped_for_test`]): with the family on, as it is by default, a call by address would
// reach the typed version.

/// Runs `f` under the control word `word` (the thread's, as the CRT keeps it), then back to 53 bits.
fn under(e: &mut Engine, word: u16, f: impl FnOnce(&mut Engine) -> u32) -> u32 {
    engine_core::units::crt::set_x87_control_word(e, word);
    let r = f(e);
    engine_core::units::crt::set_x87_control_word(e, 0x027f);
    r
}

/// 2^31, -2^31 and 1 + 2^-23 as floats.
const CANCEL: [u32; 3] = [0x4f00_0000, 0xcf00_0000, 0x3f80_0001];

/// `plane_through` sums `(ny py + nx px) + nz pz`; `bound_transform` its first row `(e01 y + e00 x) + e02 z`
/// and its others in order, `bound_update` its first row `(e01 y + x e00) + e02 z` (each centre component
/// checked); `frustum_planes_set` the near plane's constant `(n1 t1 + n0 t0) + n2 t2`
/// (its normal the rotation's first column, its point the translation with a near distance of 0).
#[test]
fn sums_in_the_exe_order() {
    let mut e = Engine::new_untyped_for_test();
    stand_ins(&mut e);
    let [big, minus_big, one_up] = CANCEL;
    // The plane through (1, 1, 1) with the normal (nx, ny, nz) = (-2^31, 2^31, 1 + 2^-23).
    let normal = bound_of(&mut e, minus_big, big, one_up, 0);
    let point = bound_of(&mut e, ONE, ONE, ONE, 0);
    // The bound at (1, 1, 1) moved by rows (e00, e01, e02) = (-2^31, 2^31, 1 + 2^-23), (2^31, -2^31,
    // 1 + 2^-23), (2^31, -2^31, 1 + 2^-23), scale 1, no translation.
    let t = e.mem.alloc(0x34);
    transform_at(
        &mut e,
        t,
        [
            minus_big, big, one_up, big, minus_big, one_up, big, minus_big, one_up,
        ],
        [0, 0, 0],
        ONE,
    );
    // The frustum: perspective, edges 1, near 0 (the near plane through the translation (1, 1, 1)); its
    // transform's first column (m00, m10, m20) = (-2^31, 2^31, 1 + 2^-23).
    let frustum = e.mem.alloc(0x1c);
    for (i, w) in [ONE, ONE, ONE, ONE, 0, ONE].iter().enumerate() {
        e.mem.set_u32(frustum + 4 * i as u32, *w);
    }
    let ft = e.mem.alloc(0x34);
    transform_at(
        &mut e,
        ft,
        [minus_big, 0, 0, big, ONE, 0, one_up, 0, ONE],
        [ONE, ONE, ONE],
        ONE,
    );
    for word in [0x007f, 0x027f] {
        let plane = bound_of(&mut e, 0, 0, 0, 0);
        let got = under(&mut e, word, |e| {
            e.call(PLANE_THROUGH, &engine_core::args![plane, normal, point]);
            e.mem.u32(plane + 0xc)
        });
        assert_eq!(
            got, one_up,
            "plane_through, translation, control word {word:04x}"
        );
        let plane = bound_of(&mut e, 0, 0, 0, 0);
        let got = under(&mut e, word, |e| {
            update::plane_through(e, Ptr::new(plane), Ptr::new(normal), Ptr::new(point));
            e.mem.u32(plane + 0xc)
        });
        assert_eq!(got, one_up, "plane_through, typed, control word {word:04x}");
        for typed in [false, true] {
            let b = bound_of(&mut e, ONE, ONE, ONE, ONE);
            under(&mut e, word, |e| {
                if typed {
                    update::bound_transform(e, Ptr::new(b), Ptr::new(t));
                } else {
                    e.call(0x00a7_fea0, &engine_core::args![b, t]);
                }
                0
            });
            for k in 0..3u32 {
                assert_eq!(
                    e.mem.u32(b + 4 * k),
                    one_up,
                    "bound_transform's centre {k}, typed {typed}, control word {word:04x}"
                );
            }
            // `bound_update` from the same bound into another: its first row sums `e01 y + x e00`
            // first.
            let from = bound_of(&mut e, ONE, ONE, ONE, ONE);
            let out = bound_of(&mut e, 0, 0, 0, 0);
            under(&mut e, word, |e| {
                if typed {
                    update::bound_update(e, Ptr::new(out), Ptr::new(from), Ptr::new(t));
                } else {
                    e.call(0x00a7_fdd0, &engine_core::args![out, from, t]);
                }
                0
            });
            for k in 0..3u32 {
                assert_eq!(
                    e.mem.u32(out + 4 * k),
                    one_up,
                    "bound_update's centre {k}, typed {typed}, control word {word:04x}"
                );
            }
            let planes = e.mem.alloc(0x64);
            let constant = under(&mut e, word, |e| {
                if typed {
                    planes::frustum_planes_set(
                        e,
                        Ptr::new(planes),
                        Ptr::new(frustum),
                        Ptr::new(ft),
                    );
                } else {
                    e.call(0x00a7_4e10, &engine_core::args![planes, frustum, ft]);
                }
                e.mem.u32(planes + 0xc)
            });
            assert_eq!(
                constant, one_up,
                "frustum_planes_set, typed {typed}, control word {word:04x}"
            );
        }
    }
    // The near plane (near 0) of the first column (1 + 2^-23, 0, -1) through the translation
    // (1 + 2^-22, 0, 1), and the same plane from its constructor: the product 1 + 2^-22 + 2^-23 + 2^-45
    // rounds to 24 bits before the -1 under the main thread's word (0x34c00000), and only the sum
    // rounds under the other threads' (0x34c00001). Rounding once natively gives the second on both.
    let near_frustum = e.mem.alloc(0x1c);
    for (i, w) in [ONE, ONE, ONE, ONE, 0, ONE].iter().enumerate() {
        e.mem.set_u32(near_frustum + 4 * i as u32, *w);
    }
    let near_t = e.mem.alloc(0x34);
    transform_at(
        &mut e,
        near_t,
        [0x3f80_0001, 0, 0, 0, ONE, 0, 0xbf80_0000, 0, ONE],
        [0x3f80_0002, 0, ONE],
        ONE,
    );
    let near_normal = bound_of(&mut e, 0x3f80_0001, 0, 0xbf80_0000, 0);
    let near_point = bound_of(&mut e, 0x3f80_0002, 0, ONE, 0);
    for (word, want) in [(0x007f, 0x34c0_0000), (0x027f, 0x34c0_0001)] {
        for typed in [false, true] {
            let planes = e.mem.alloc(0x64);
            let constant = under(&mut e, word, |e| {
                if typed {
                    planes::frustum_planes_set(
                        e,
                        Ptr::new(planes),
                        Ptr::new(near_frustum),
                        Ptr::new(near_t),
                    );
                } else {
                    e.call(
                        0x00a7_4e10,
                        &engine_core::args![planes, near_frustum, near_t],
                    );
                }
                e.mem.u32(planes + 0xc)
            });
            assert_eq!(
                constant, want,
                "frustum_planes_set's near plane, typed {typed}, control word {word:04x}"
            );
            let plane = bound_of(&mut e, 0, 0, 0, 0);
            let constant = under(&mut e, word, |e| {
                if typed {
                    update::plane_through(
                        e,
                        Ptr::new(plane),
                        Ptr::new(near_normal),
                        Ptr::new(near_point),
                    );
                } else {
                    e.call(
                        PLANE_THROUGH,
                        &engine_core::args![plane, near_normal, near_point],
                    );
                }
                e.mem.u32(plane + 0xc)
            });
            assert_eq!(
                constant, want,
                "plane_through's near plane, typed {typed}, control word {word:04x}"
            );
        }
    }
}

// ---- Around the shadow scene node's walk (`culling::shared`) ----

/// The culling process with its own accumulator (0x40 bytes) whose word at +0x24 is `answer`: the
/// shared add's slot (+0x9c, the stand-in answers that word with garbage above the low byte).
fn shared_process(e: &mut Engine, answer: u32) -> Scene {
    let s = scene(e);
    let accumulator = e.mem.alloc(0x40);
    e.mem.set_u32(accumulator, s.stand_in_vt);
    e.mem.set_u32(accumulator + 4, 1);
    e.mem.set_u32(accumulator + 0x24, answer);
    e.mem.set_u32(s.process + 0xc4, accumulator);
    s
}

#[test]
fn add_shared() {
    Diff::new(entry!(
        0x00c4_f320,
        culling::shared::add_shared(Ptr<_>, u32) -> u8
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 0x100, 0xff]), Input::Word])
    .setup(|e, case| {
        let s = shared_process(e, case.word(0));
        vec![s.process, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn culling_begin() {
    Diff::new(entry!(0x00c4_f360, culling::shared::begin(Ptr<_>)))
        .common()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let s = shared_process(e, 0);
            e.register(VT_FN + 0xa0, |e, a| {
                log(e, 0xa0, a[0]);
                ret(0x77)
            });
            if case.word(0) != 0 {
                e.mem.set_u32(s.process + 0xc4, s.accumulator);
            }
            vec![s.process]
        })
        .run()
        .assert_same();
}

/// A portal graph whose always-rendered objects (`NiTArray` at +0x3c) are `count` words from
/// `first` on, `esize` of them counted.
fn portal_graph(e: &mut Engine, count: u32, esize: u16) -> u32 {
    let graph = e.mem.alloc(0x60);
    let base = e.mem.alloc(4 * count.max(1));
    for i in 0..count {
        e.mem.set_u32(base + 4 * i, 0x0dd0_0000 + i);
    }
    e.mem.set_u32(graph + 0x40, base);
    e.mem.set_u16(graph + 0x44, count as u16);
    e.mem.set_u16(graph + 0x46, count as u16);
    e.mem.set_u16(graph + 0x48, esize);
    graph
}

#[test]
fn always_render_at() {
    Diff::new(entry!(
        0x00c5_b5a0,
        culling::shared::always_render_at(Ptr<_>, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, case| {
        stand_ins(e);
        vec![portal_graph(e, 4, 3), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn always_render_count() {
    Diff::new(entry!(
        0x00c5_b5d0,
        culling::shared::always_render_count(Ptr<_>) -> u16
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 0xffff])])
    .setup(|e, case| {
        stand_ins(e);
        vec![portal_graph(e, 2, case.word(0) as u16)]
    })
    .run()
    .assert_same();
}

// ---- The particle sort: `NiParticles::OnVisible`, `SortParticles` and its quicksort ----
//
// The sort's order has to be the exe's exactly: the cases tie depths (repeated positions, a
// direction with zeros, +0 against -0), give NaN depths (a NaN or signalling NaN coordinate, an
// infinity times zero, a NaN direction) and sort 0 to 33 particles. The depths compare bit for bit
// under both control words (NaN payloads aside): positions and directions stay where a float
// product or sum neither overflows nor leaves the normal range, where the main thread's 24-bit x87
// arithmetic is plain `f32` arithmetic.

/// The coordinates a particle takes: repeats (depths tie), zeros of both signs, values that round,
/// a quiet and a signalling NaN and an infinity.
const PARTICLE_COORDS: [u32; 14] = [
    ONE,
    ONE,
    0,
    0x8000_0000,
    0xbf80_0000,
    TWO,
    HALF_F,
    0x4049_0fdb,
    0xc020_0000,
    0x447a_0000,
    0x3dcc_cccd,
    0x7fc0_0000,
    0x7fa0_0000,
    0x7f80_0000,
];

/// A mixed word from the pattern, the particle and the coordinate.
fn particle_hash(pattern: u32, i: u32, k: u32) -> u32 {
    let mut h = pattern.wrapping_mul(0x9e37_79b1)
        ^ i.wrapping_mul(0x85eb_ca6b)
        ^ (k + 1).wrapping_mul(0xc2b2_ae35);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^ (h >> 12)
}

/// Coordinate `k` of particle `i` by `pattern`: 0 all at one point, 1 two points alternating, 2 and 3
/// x rising and falling with `i`, 4 any of [`PARTICLE_COORDS`], 5 the ordinary ones only, 6 every
/// third particle's coordinates NaN, 7 x among three small integers (many ties).
fn particle_coordinate(pattern: u32, i: u32, k: u32) -> u32 {
    let h = particle_hash(pattern, i, k);
    #[allow(clippy::cast_precision_loss)] // small particle indices
    let index = i as f32;
    match pattern {
        0 => [ONE, TWO, HALF_F][k as usize],
        1 => [[ONE, TWO, HALF_F], [0xbf80_0000, ONE, TWO]][(i % 2) as usize][k as usize],
        2 if k == 0 => index.to_bits(),
        3 if k == 0 => (-index).to_bits(),
        2 | 3 => [HALF_F, ONE][(i % 2) as usize],
        4 => PARTICLE_COORDS[(h % 14) as usize],
        6 if i % 3 == 0 => 0x7fc0_0000,
        5 | 6 => PARTICLE_COORDS[(h % 11) as usize],
        _ if k == 0 => [0, ONE, TWO][(h % 3) as usize],
        _ => PARTICLE_COORDS[(h % 11) as usize],
    }
}

/// Particle data (`NiParticlesData`, 0x60 bytes) with `vertices` vertices of which `active` are
/// active, positioned by `pattern`; its render order and depth arrays made with leftover words when
/// `arrays` (else none: the sort makes them); the geometry data's bound at +0x10.
fn particle_data(e: &mut Engine, vertices: u32, active: u32, pattern: u32, arrays: bool) -> u32 {
    let data = e.mem.alloc(0x60);
    e.mem.set_u16(data + 8, vertices as u16);
    for (k, w) in (0u32..).zip([ONE, TWO, MINUS_TEN, HALF_F]) {
        e.mem.set_u32(data + 0x10 + 4 * k, w);
    }
    let positions = e.mem.alloc(12 * vertices.max(1));
    for i in 0..vertices {
        for k in 0..3 {
            let w = particle_coordinate(pattern, i, k);
            e.mem.set_u32(positions + 12 * i + 4 * k, w);
        }
    }
    e.mem.set_u32(data + 0x20, positions);
    if arrays {
        let order = e.mem.alloc(2 * vertices.max(1));
        let depths = e.mem.alloc(4 * vertices.max(1));
        for i in 0..vertices {
            e.mem.set_u16(order + 2 * i, 0xbeef);
            e.mem.set_u32(depths + 4 * i, 0xdead_0000 | i);
        }
        e.mem.set_u32(data + 0x44, order);
        e.mem.set_u32(data + 0x48, depths);
    }
    e.mem.set_u16(data + 0x50, active as u16);
    data
}

/// The directions a camera looks along in the cases that don't take the swept floats: an axis, the
/// negative z axis, a NaN with zeros (every depth NaN or a tie), and a skewed one.
const DIRECTIONS: [[u32; 3]; 4] = [
    [ONE, 0, 0],
    [0, 0, 0xbf80_0000],
    [0x7fc0_0000, ONE, 0],
    [0xbf00_0000, 0x3e80_0000, TWO],
];

/// A camera (0x120 bytes) looking along its direction (+0x68, +0x74, +0x80): direction `choice` of
/// [`DIRECTIONS`] (from 1), or with 0 the case's floats `at..at + 3` as play has them ([`unit`]).
fn particle_camera(e: &mut Engine, case: &Case, choice: u32, at: usize) -> u32 {
    let direction = match choice {
        0 => [0, 1, 2].map(|k| unit(bits(case, at + k))),
        n => DIRECTIONS[(n - 1) as usize % 4],
    };
    let camera = e.mem.alloc(0x120);
    for (offset, w) in [0x68, 0x74, 0x80].into_iter().zip(direction) {
        e.mem.set_u32(camera + offset, w);
    }
    camera
}

#[test]
fn particles_sort() {
    // The active count; spare vertices; arrays there or made; the positions; the direction (0: the
    // swept floats).
    Diff::new(entry!(0x00a9_6910, particles::sort(Ptr<_>, Ptr<_>)))
        .common()
        .allow_nan_payloads()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 7, 16, 33]),
            Input::Of(&[0, 3]),
            Input::Flag,
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::F32Swept(ONE),
            Input::F32Swept(HALF_F),
            Input::F32Swept(0xbf80_0000),
        ])
        .max_cases(1300)
        .setup(|e, case| {
            stand_ins(e);
            let active = case.word(0);
            let vertices = active + case.word(1);
            let data = particle_data(e, vertices, active, case.word(3), case.word(2) != 0);
            let camera = particle_camera(e, case, case.word(4), 5);
            vec![data, camera]
        })
        .run()
        .assert_same();
}

/// Depths a quicksort meets: ties, +0 against -0, a denormal, infinities, NaNs of both signs.
const SORT_DEPTHS: [u32; 12] = [
    ONE,
    ONE,
    0,
    0x8000_0000,
    TWO,
    0xbf80_0000,
    0x7fc0_0000,
    0x7f80_0000,
    0xff80_0000,
    0x0000_0001,
    HALF_F,
    0xffc0_0000,
];

#[test]
fn particles_quick_sort() {
    // The particle count; the range (all, the inner part, one entry, empty); the depths (ties only,
    // two values, rising, falling, any, any but NaN and infinities, NaN every third); the order's
    // start (the identity, reversed, shuffled: no permutation when 7 divides the count, but every
    // entry names a depth).
    Diff::new(entry!(0x00a9_66c0, particles::quick_sort(Ptr<_>, i32, i32)))
        .common()
        .inputs(&[
            Input::Of(&[1, 2, 3, 5, 9, 20]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            let n = case.word(0);
            let data = particle_data(e, n, n, 0, true);
            let (order, depths) = (e.mem.u32(data + 0x44), e.mem.u32(data + 0x48));
            let pattern = case.word(2);
            for i in 0..n {
                let h = particle_hash(pattern, i, 9);
                #[allow(clippy::cast_precision_loss)] // small particle indices
                let rising = (i as f32).to_bits();
                let depth = match pattern {
                    0 => ONE,
                    1 => [ONE, TWO][(h % 2) as usize],
                    2 => rising,
                    3 => rising ^ 0x8000_0000,
                    4 => SORT_DEPTHS[(h % 12) as usize],
                    5 => SORT_DEPTHS[(h % 6) as usize],
                    _ if i % 3 == 0 => 0x7fc0_0000,
                    _ => SORT_DEPTHS[(h % 6) as usize],
                };
                e.mem.set_u32(depths + 4 * i, depth);
                let entry = match case.word(3) {
                    0 => i,
                    1 => n - 1 - i,
                    _ => (i * 7 + 3) % n,
                };
                e.mem.set_u16(order + 2 * i, entry as u16);
            }
            let (left, right) = match case.word(1) {
                0 => (0, n - 1),
                1 => (n.min(1), n.saturating_sub(2)),
                2 => (n / 2, n / 2),
                _ => (n.min(2), n.min(2).saturating_sub(1)),
            };
            vec![data, left, right]
        })
        .run()
        .assert_same();
}

#[test]
fn particles_on_visible() {
    // The sort's property: none, or its flags (bit 0 and any of bits 5-8 both needed; bit 16 sits past
    // the 16-bit word and must not count); the active count; the real process or a stand-in, each
    // with a camera; the positions.
    Diff::new(entry!(0x00a9_b2a0, particles::on_visible(Ptr<_>, Ptr<_>)))
        .common()
        .allow_nan_payloads()
        .inputs(&[
            Input::Of(&[
                0, 0x1_0000, 1, 0x20, 0x21, 0x101, 0x1e1, 0x201, 0x41, 0x1_0001,
            ]),
            Input::Of(&[0, 1, 2, 5]),
            Input::Flag,
            Input::Of(&[0, 4]),
        ])
        .setup(|e, case| {
            let s = scene(e);
            let property = if case.word(0) != 0 {
                let p = e.mem.alloc(0x20);
                e.mem.set_u32(p + 0x18, case.word(0));
                p
            } else {
                0
            };
            let g = s.geometry;
            e.mem.set_u32(g + 0x9c, property);
            let active = case.word(1);
            let data = particle_data(e, active + 1, active, case.word(3), false);
            e.mem.set_u32(g + 0xb8, data);
            let process = if case.word(2) != 0 {
                s.process
            } else {
                let p = e.mem.alloc(0xc8);
                e.mem.set_u32(p, s.stand_in_vt);
                p
            };
            let camera = particle_camera(e, case, 4, 0);
            e.mem.set_u32(process + 0xc, camera);
            vec![g, process]
        })
        .run()
        .assert_same();
}

#[test]
fn particles_in_the_walk() {
    // A node whose empty slot holds a particle object (`OnVisible` 00a9b2a0 in its slot: the walk's
    // direct arm): the sort's property set or not, its active count, inside the frustum or not, its
    // positions.
    Diff::new(entry!(
        0x00a5_dbe0,
        visible::node_on_visible(Ptr<_>, Ptr<_>)
    ))
    .common()
    .allow_nan_payloads()
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 1, 3, 6]),
        Input::Flag,
        Input::Of(&[1, 4, 7]),
    ])
    .setup(|e, case| {
        let s = scene(e);
        let particle_vt = vtable(e, &[(0xd4, 0x00a9_b2a0)]);
        let centre = if case.word(2) != 0 { 0 } else { 0x41f0_0000 };
        let b = bound_of(e, centre, 0, 0, ONE);
        let p = object(e, 0xc8, particle_vt, b, 0);
        e.mem.set_u32(p + 0x18, s.node);
        if case.word(0) != 0 {
            let property = e.mem.alloc(0x20);
            e.mem.set_u32(property + 0x18, 0x41);
            e.mem.set_u32(p + 0x9c, property);
        }
        let active = case.word(1);
        let data = particle_data(e, active, active, case.word(3), false);
        e.mem.set_u32(p + 0xb8, data);
        let slots = e.mem.u32(s.node + 0xa0);
        e.mem.set_u32(slots + 8, p);
        let camera = particle_camera(e, case, 3, 0);
        e.mem.set_u32(s.process + 0xc, camera);
        vec![s.node, s.process]
    })
    .run()
    .assert_same();
}

#[test]
fn bound_equal() {
    // A bound's four floats (the base, 1, the base negated, 2) against the same with component `k` (4:
    // none) changed: kept, the other zero or the next float, a NaN, negated.
    Diff::new(entry!(
        0x00a9_2660,
        update::bound_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[
        Input::F32,
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[0, 1, 2, 3]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        let base = bits(case, 0);
        let words = [base, ONE, base ^ 0x8000_0000, TWO];
        let a = bound_of(e, words[0], words[1], words[2], words[3]);
        let mut changed = words;
        if let Some(w) = changed.get_mut(case.word(1) as usize) {
            *w = match case.word(2) {
                0 => *w,
                1 if *w & 0x7fff_ffff == 0 => *w ^ 0x8000_0000,
                1 => w.wrapping_add(1),
                2 => 0x7fc0_0000,
                _ => *w ^ 0x8000_0000,
            };
        }
        let b = bound_of(e, changed[0], changed[1], changed[2], changed[3]);
        vec![a, b]
    })
    .run()
    .assert_same();
}

// ---- The billboard node turned to the camera, the camera's matrix, frustum and projection, the
// frustum's and the plane's constructors (the scene lane's third batch) ----
//
// The arithmetic is written over `native::Real`: the exe's at either thread's precision. Their
// translations (but the projection's) work with the x87 helpers, also the exe's on either word, so
// these compare bit for bit (NaN payloads aside) under both control words, with the floats folded
// into the range play has ([`unit`]): no product or sum overflows or leaves the normal range, where
// the x87's wider exponent would part from a float. The dispatch, CRT and extra-data functions they
// call go by address to their translations on both sides ([`BILLBOARD_CALLED`]): their own tests
// compare them.

/// The dispatch family's transform, matrix and point helpers, the CRT's square root and the
/// extra-data family's rotation the billboard calls.
const BILLBOARD_CALLED: &[u32] = &[
    0x0062_c250,
    0x0043_f8d0,
    0x004a_0c10,
    0x004b_4500,
    0x0053_d280,
    0x00a5_8510,
    0x00a8_6bf0,
    0x00ec_6040,
    0x0041_68a0,
];

trait Billboard {
    /// [`Common::common`] with [`BILLBOARD_CALLED`] by address and NaN payloads aside.
    fn billboard(self) -> Diff;
}

impl Billboard for Diff {
    fn billboard(self) -> Diff {
        self.common()
            .goes_by_address(BILLBOARD_CALLED)
            .allow_nan_payloads()
    }
}

/// The constants the billboard reads: the rotation it starts from (`011a9448`, a few degrees about
/// z), the lengths it compares with (`010959f4`, `0109deb8`, `01017d00` floats; `0109deb0` a double),
/// the clamped arc cosine's -1.0 and pi, `NiPoint3::ZERO`.
fn billboard_constants(e: &mut Engine) {
    // The children's `UpdateDownwardPass` (slot 0xa4): the child and the flags logged; the harness
    // compares the update record's bytes.
    e.register(VT_FN + 0xa4, |e, a| {
        log(e, 0xa4, a[0]);
        log(e, 0xa5, a[2]);
        ret(0)
    });
    for page in [
        0x0109_5000,
        0x0109_d000,
        0x0101_7000,
        0x0101_a000,
        0x0109_a000,
    ] {
        e.map(page, 0x1000);
    }
    for (i, w) in ROTATION.iter().enumerate() {
        e.mem.set_u32(0x011a_9448 + 4 * i as u32, *w);
    }
    e.mem.set_u32(0x0109_59f4, 0x3a83_126f);
    e.mem.set_u32(0x0109_deb8, 0x3a83_126f);
    e.mem.set_u32(0x0101_7d00, 0x3c23_d70a);
    e.mem.set_u64(0x0109_deb0, 0.5f64.to_bits());
    e.mem.set_u64(0x0101_a6b0, (-1.0f64).to_bits());
    e.mem.set_u32(0x0109_afc0, 0x4049_0fdb);
    e.mem.set_u64(0x0101_7cf8, 1e-6f64.to_bits());
    for k in 0..3 {
        e.mem.set_u32(0x011f_426c + 4 * k, 0);
    }
}

/// Camera rotations: [`ROTATION`], one about x, and the swept floats (folded into play's range).
fn camera_rotation(case: &Case, choice: u32, at: usize) -> [u32; 9] {
    match choice {
        0 => ROTATION,
        1 => [
            ONE,
            0,
            0,
            0,
            0x3f7e_8a6e,
            0xbdcc_6c67,
            0,
            0x3dcc_6c67,
            0x3f7e_8a6e,
        ],
        _ => std::array::from_fn(|i| unit(bits(case, at + i))),
    }
}

/// A camera (0x120 bytes): its world rotation from [`camera_rotation`], its translation the case's
/// three floats from `at` (folded), or the node's own position when `near` (inside the near distance).
fn billboard_camera(e: &mut Engine, rotation: [u32; 9], position: [u32; 3]) -> u32 {
    let camera = e.mem.alloc(0x120);
    transform_at(e, camera + 0x68, rotation, position, ONE);
    camera
}

/// A billboard node (0xc0 bytes): its mode and bit 3 from `flags`, the time `time`, a parent with a
/// world transform or none, the local transform the rotation and a move, two children (one slot
/// empty) with stand-in vtables, a world bound or none.
fn billboard_node(
    e: &mut Engine,
    flags: u32,
    parent: bool,
    position: [u32; 3],
    bound: bool,
) -> u32 {
    let vt = vtable(e, &[]);
    let b = if bound {
        bound_of(e, ONE, TWO, HALF_F, TWO)
    } else {
        0
    };
    let n = object(e, 0xc0, vt, b, 0);
    transform_at(e, n + 0x34, ROTATION, position, ONE);
    if parent {
        let p = object(e, 0xc0, vt, 0, 0);
        transform_at(e, p + 0x68, ROTATION, [ONE, MINUS_TEN, HALF_F], TWO);
        e.mem.set_u32(n + 0x18, p);
    }
    let slots = e.mem.alloc(0xc);
    let first_bound = bound_of(e, ONE, 0, 0, ONE);
    let first = object(e, 0xc0, vt, first_bound, 0);
    let third_bound = bound_of(e, 0x41f0_0000, 0, 0, ONE);
    let third = object(e, 0xc0, vt, third_bound, 0);
    for (i, c) in [first, 0, third].iter().enumerate() {
        e.mem.set_u32(slots + 4 * i as u32, *c);
    }
    e.mem.set_u32(n + 0xa0, slots);
    e.mem.set_u16(n + 0xa4, 3);
    e.mem.set_u16(n + 0xa6, 3);
    e.mem.set_u16(n + 0xa8, 2);
    e.mem.set_u16(n + 0xac, flags as u16);
    e.mem.set_u32(n + 0xb0, 0x3dcc_cccd);
    n
}

/// `RotateToCamera`'s inputs: the mode and bit 3; a parent; the camera's rotation (2: swept); the
/// camera near the node or not; swept: the camera's position (3), the node's (3), the camera's
/// rotation (9).
fn rotate_inputs() -> Vec<Input> {
    let mut v = vec![
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 8, 0xb, 0xc, 0xd]),
        Input::Flag,
        Input::Of(&[0, 1, 2]),
        Input::Flag,
    ];
    v.extend([TWO, MINUS_TEN, HALF_F, ONE, HALF_F, 0].map(Input::F32Swept));
    v.extend(ROTATION.map(Input::F32Swept));
    v
}

/// `RotateToCamera`'s world from [`rotate_inputs`]: the node and the camera.
fn rotate_world(e: &mut Engine, case: &Case) -> (u32, u32) {
    stand_ins(e);
    billboard_constants(e);
    let node_at = [7, 8, 9].map(|i| unit(bits(case, i)));
    let n = billboard_node(e, case.word(0), case.word(1) != 0, node_at, true);
    let rotation = camera_rotation(case, case.word(2), 10);
    let camera_at = if case.word(3) != 0 {
        node_at
    } else {
        [4, 5, 6].map(|i| unit(bits(case, i)))
    };
    // The camera relative to the node's world position, which the parent moves.
    (n, billboard_camera(e, rotation, camera_at))
}

#[test]
fn billboard_rotate_to_camera() {
    Diff::new(entry!(
        0x00a7_de40,
        culling::billboard::rotate_to_camera(Ptr<_>, Ptr<_>)
    ))
    .billboard()
    .inputs(&rotate_inputs())
    .max_cases(600)
    .setup(|e, case| {
        let (n, camera) = rotate_world(e, case);
        vec![n, camera]
    })
    .run()
    .assert_same();
}

#[test]
fn billboard_on_visible() {
    // The node turned to the process's camera (the real process or a stand-in), then walked.
    Diff::new(entry!(
        0x00a7_e610,
        culling::shared::billboard_on_visible(Ptr<_>, Ptr<_>)
    ))
    .billboard()
    .inputs(&[Input::Of(&[0, 1, 4, 5]), Input::Flag])
    .setup(|e, case| {
        let s = scene(e);
        billboard_constants(e);
        let n = billboard_node(e, case.word(0), false, [ONE, TWO, HALF_F], true);
        e.mem.set_u32(n, s.node_vt);
        let process = if case.word(1) != 0 {
            s.process
        } else {
            let p = e.mem.alloc(0xc8);
            e.mem.set_u32(p, s.stand_in_vt);
            p
        };
        let camera = billboard_camera(e, ROTATION, [MINUS_TEN, ONE, TWO]);
        e.mem.set_u32(process + 0xc, camera);
        vec![n, process]
    })
    .run()
    .assert_same();
}

#[test]
fn billboard_camera_frame() {
    // The camera's rotation; near or not; the camera's and the position's floats (folded).
    Diff::new(entry!(
        0x00a7_dc40,
        culling::billboard::camera_frame(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>) -> bool
    ))
    .billboard()
    .inputs(&rotate_inputs()[2..])
    .max_cases(300)
    .setup(|e, case| {
        stand_ins(e);
        billboard_constants(e);
        let position = [5, 6, 7].map(|i| unit(bits(case, i)));
        let rotation = camera_rotation(case, case.word(0), 8);
        let camera_at = if case.word(1) != 0 {
            position
        } else {
            [2, 3, 4].map(|i| unit(bits(case, i)))
        };
        let camera = billboard_camera(e, rotation, camera_at);
        let at = e.mem.alloc(0xc);
        for (k, w) in (0u32..).zip(position) {
            e.mem.set_u32(at + 4 * k, w);
        }
        let out = e.mem.alloc(0x24);
        vec![camera, at, out, out + 0xc, out + 0x18]
    })
    .run()
    .assert_same();
}

#[test]
fn billboard_update_world_bound() {
    // Children in use or none; a bound or none; the bound's and the translation's floats.
    Diff::new(entry!(
        0x00a7_e630,
        culling::billboard::update_world_bound(Ptr<_>)
    ))
    .billboard()
    .inputs(&[
        Input::Of(&[0, 2]),
        Input::Flag,
        Input::F32,
        Input::F32Swept(ONE),
        Input::F32Swept(MINUS_TEN),
        Input::F32Swept(TWO),
    ])
    .setup(|e, case| {
        stand_ins(e);
        billboard_constants(e);
        let position = [3, 4, 5].map(|i| unit(bits(case, i)));
        let n = billboard_node(e, 0, false, position, case.word(1) != 0);
        e.mem.set_u16(n + 0xa8, case.word(0) as u16);
        transform_at(e, n + 0x68, ROTATION, position, ONE);
        let b = e.mem.u32(n + 0x20);
        if b != 0 {
            e.mem.set_u32(b, unit(bits(case, 2)));
        }
        vec![n]
    })
    .run()
    .assert_same();
}

/// A camera (0x114 bytes) with a world transform (the rotation from [`camera_rotation`]), a frustum
/// (left, right, top, bottom, near, far from `frustum`), the ortho byte, the near-plane limits and a
/// port.
fn camera_object(
    e: &mut Engine,
    rotation: [u32; 9],
    position: [u32; 3],
    frustum: [u32; 6],
    ortho: u32,
) -> u32 {
    let vt = vtable(e, &[]);
    let c = object(e, 0x114, vt, 0, 0);
    transform_at(e, c + 0x68, rotation, position, ONE);
    for (k, w) in (0u32..).zip(frustum) {
        e.mem.set_u32(c + 0xdc + 4 * k, w);
    }
    e.mem.set_u8(c + 0xf4, ortho as u8);
    e.mem.set_u32(c + 0xf8, ONE);
    e.mem.set_u32(c + 0xfc, 0x4680_0000);
    for (k, w) in (0u32..).zip([0, ONE, ONE, 0]) {
        e.mem.set_u32(c + 0x100 + 4 * k, w);
    }
    c
}

/// The frustums a camera has: a perspective one, a narrow one, one with a zero width, a NaN edge.
const FRUSTUMS: [[u32; 6]; 4] = [
    [
        0xbf80_0000,
        ONE,
        0x3f40_0000,
        0xbf40_0000,
        0x40a0_0000,
        0x4680_0000,
    ],
    [0xbe80_0000, 0x3e80_0000, ONE, 0xbf80_0000, ONE, 0x4120_0000],
    [ONE, ONE, ONE, 0xbf80_0000, ONE, TWO],
    [0x7fc0_0000, ONE, ONE, 0xbf80_0000, ONE, TWO],
];

/// The camera tests' constants: the doubles 0.5 and 2.0.
fn camera_constants(e: &mut Engine) {
    stand_ins(e);
    e.mem.set_u64(0x0101_1590, 2.0f64.to_bits());
}

/// The matrix's inputs: the frustum (4: the swept floats); ortho; the rotation (2: swept); swept: the
/// translation (3), the rotation (9), the frustum (6).
fn matrix_inputs() -> Vec<Input> {
    let mut v = vec![
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Flag,
        Input::Of(&[0, 1, 2]),
    ];
    v.extend([ONE, TWO, MINUS_TEN].map(Input::F32Swept));
    v.extend(ROTATION.map(Input::F32Swept));
    v.extend(FRUSTUMS[0].map(Input::F32Swept));
    v
}

/// A camera from [`matrix_inputs`].
fn matrix_camera(e: &mut Engine, case: &Case) -> u32 {
    camera_constants(e);
    let rotation = camera_rotation(case, case.word(2), 6);
    let position = [3, 4, 5].map(|i| unit(bits(case, i)));
    let frustum = match case.word(0) {
        4 => std::array::from_fn(|i| unit(bits(case, 15 + i))),
        n => FRUSTUMS[n as usize],
    };
    camera_object(e, rotation, position, frustum, case.word(1))
}

#[test]
fn camera_world_to_camera() {
    Diff::new(entry!(
        0x00a7_0ba0,
        culling::camera::world_to_camera(Ptr<_>)
    ))
    .common()
    .allow_nan_payloads()
    .inputs(&matrix_inputs())
    .max_cases(400)
    .setup(|e, case| vec![matrix_camera(e, case)])
    .run()
    .assert_same();
}

#[test]
fn camera_update_world_data() {
    // `NiAVObject`'s update (the parent's world times the local transform), then the matrix.
    Diff::new(entry!(
        0x00a7_11b0,
        culling::camera::update_world_data(Ptr<_>, u32)
    ))
    .common()
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag, Input::Flag])
    .setup(|e, case| {
        camera_constants(e);
        let c = camera_object(
            e,
            ROTATION,
            [ONE, TWO, HALF_F],
            FRUSTUMS[case.word(0) as usize],
            case.word(1),
        );
        if case.word(2) != 0 {
            let vt = vtable(e, &[]);
            let p = object(e, 0xc0, vt, 0, 0);
            e.mem.set_u32(c + 0x18, p);
        }
        vec![c, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn camera_update_world_bound() {
    Diff::new(entry!(
        0x00a7_0b40,
        culling::camera::update_world_bound(Ptr<_>)
    ))
    .common()
    .inputs(&[Input::Flag, Input::F32])
    .setup(|e, case| {
        camera_constants(e);
        let c = camera_object(e, ROTATION, [bits(case, 1), TWO, HALF_F], FRUSTUMS[0], 0);
        if case.word(0) != 0 {
            let b = bound_of(e, ONE, ONE, ONE, TWO);
            e.mem.set_u32(c + 0x20, b);
        }
        vec![c]
    })
    .run()
    .assert_same();
}

#[test]
fn camera_set_view_frustum() {
    // The frustum's near and far planes, the camera's far-near ratio and least near plane: each case
    // or swept, so every order of the two raises (and NaNs) is met.
    Diff::new(entry!(
        0x00a6_faf0,
        culling::camera::set_view_frustum(Ptr<_>, Ptr<_>)
    ))
    .common()
    .inputs(&[
        Input::Of(&[ONE, 0x3dcc_cccd, 0x4120_0000, 0x7fc0_0000, 0]),
        Input::Of(&[0x4680_0000, 0x447a_0000, 0x7fa0_0000, ONE]),
        Input::Of(&[0x4680_0000, 0x42c8_0000, ONE, 0]),
        Input::Of(&[ONE, 0x40a0_0000, 0x7fc0_0000, 0]),
        Input::Flag,
        Input::F32Swept(0xbf80_0000),
    ])
    .setup(|e, case| {
        camera_constants(e);
        let c = camera_object(e, ROTATION, [ONE, TWO, HALF_F], FRUSTUMS[1], 0);
        e.mem.set_u32(c + 0xfc, case.word(2));
        e.mem.set_u32(c + 0xf8, case.word(3));
        let f = e.mem.alloc(0x1c);
        let planes = [
            bits(case, 5),
            ONE,
            ONE,
            0x7fa0_0000,
            case.word(0),
            case.word(1),
        ];
        for (k, w) in (0u32..).zip(planes) {
            e.mem.set_u32(f + 4 * k, w);
        }
        e.mem.set_u32(f + 0x18, case.word(4) | 0x5a00);
        vec![c, f]
    })
    .run()
    .assert_same();
}

#[test]
fn camera_fit_aspect() {
    // The frustum, the ratio, which way.
    Diff::new(entry!(
        0x00a6_fb90,
        culling::camera::fit_aspect(Ptr<_>, f32, bool)
    ))
    .common()
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::F32, Input::Flag])
    .setup(|e, case| {
        camera_constants(e);
        let c = camera_object(
            e,
            ROTATION,
            [ONE, TWO, HALF_F],
            FRUSTUMS[case.word(0) as usize],
            0,
        );
        vec![c, unit(bits(case, 1)), case.word(2)]
    })
    .run()
    .assert_same();
}

/// The projection's world: a camera whose matrix holds the case's floats (folded), the point's floats,
/// the port's, `min_w`.
fn project_world(e: &mut Engine, case: &Case) -> Vec<u32> {
    let c = matrix_camera(e, case);
    for k in 0..16u32 {
        let w = unit(bits(case, 3 + k as usize));
        e.mem.set_u32(c + 0x9c + 4 * k, w);
    }
    let point = e.mem.alloc(0xc);
    for (k, i) in (0u32..).zip([21, 22, 23]) {
        e.mem.set_u32(point + 4 * k, unit(bits(case, i)));
    }
    for (k, i) in (0u32..).zip([24, 25, 26, 27]) {
        e.mem.set_u32(c + 0x100 + 4 * k, unit(bits(case, i)));
    }
    let out = e.mem.alloc(0xc);
    vec![c, point, out, out + 4, out + 8, case.word(28)]
}

fn project_inputs() -> Vec<Input> {
    let mut v = matrix_inputs();
    v.extend([ONE, MINUS_TEN, TWO, 0, ONE, ONE, 0].map(Input::F32Swept));
    v.push(Input::Of(&[0, 0x3a83_126f, 0x7fc0_0000, 0x4120_0000]));
    v
}

#[test]
fn camera_project() {
    // Under the other threads' control word bit for bit.
    Diff::new(entry!(
        0x00a6_fdb0,
        culling::camera::project(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>, f32) -> bool
    ))
    .common()
    .inputs(&project_inputs())
    .max_cases(300)
    .setup(project_world)
    .other_threads()
    .run()
    .assert_same();
    // Under the main thread's, the translation sums in `f64` and rounds once where the exe and the
    // native code round each step: within 4 ulps or 2^-12 in value (the port positions are below 16).
    let report = Diff::new(entry!(
        0x00a6_fdb0,
        culling::camera::project(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>, f32) -> bool
    ))
    .common()
    .inputs(&project_inputs())
    .max_cases(300)
    .setup(project_world)
    .main_thread(4)
    .float_abs(2f32.powi(-12))
    .run();
    println!("camera_project on the main thread: {report}");
    report.assert_same();
}

#[test]
fn frustum_and_plane_constructors() {
    // The floats as they come (a signalling NaN arrives quiet: compared bit for bit), the ortho
    // word's low byte.
    Diff::new(entry!(
        0x00a7_1b70,
        culling::camera::frustum_new(Ptr<_>, u32) -> Ptr<_>
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 0x1234_5601])])
    .setup(|e, case| {
        stand_ins(e);
        vec![e.mem.alloc(0x1c), case.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a7_1b80,
        culling::camera::frustum_from_planes(Ptr<_>, f32, f32, f32, f32, f32, f32, u32) -> Ptr<_>
    ))
    .common()
    .inputs(&[
        Input::F32,
        Input::F32Swept(ONE),
        Input::F32Swept(0x7fa0_0000),
        Input::F32Swept(MINUS_TEN),
        Input::F32Swept(HALF_F),
        Input::F32Swept(TWO),
        Input::Of(&[0, 1, 0x1234_5601]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        let mut v = vec![e.mem.alloc(0x1c)];
        v.extend((0..6).map(|i| bits(case, i)));
        v.push(case.word(6));
        v
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a6_9940,
        culling::camera::plane_new(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .inputs(&[Input::F32])
    .setup(|e, case| {
        stand_ins(e);
        e.mem.set_u32(0x011f_426c, bits(case, 0));
        vec![e.mem.alloc(0x10)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a6_9970,
        culling::camera::plane_from_normal(Ptr<_>, Ptr<_>, f32) -> Ptr<_>
    ))
    .common()
    .inputs(&[Input::F32, Input::F32])
    .setup(|e, case| {
        stand_ins(e);
        let normal = bound_of(e, bits(case, 0), ONE, 0x7fa0_0000, 0);
        vec![e.mem.alloc(0x10), normal, bits(case, 1)]
    })
    .run()
    .assert_same();
}

#[test]
fn plane_through_points() {
    // Three points of the case's floats (folded), two of them the same when `case.word(9)`.
    Diff::new(entry!(
        0x00a6_99d0,
        culling::camera::plane_through_points(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .billboard()
    .inputs(&[
        Input::F32,
        Input::F32Swept(ONE),
        Input::F32Swept(TWO),
        Input::F32Swept(MINUS_TEN),
        Input::F32Swept(HALF_F),
        Input::F32Swept(ONE),
        Input::F32Swept(0),
        Input::F32Swept(TWO),
        Input::F32Swept(ONE),
        Input::Flag,
    ])
    .setup(|e, case| {
        stand_ins(e);
        billboard_constants(e);
        let point = |e: &mut Engine, at: usize| {
            bound_of(
                e,
                unit(bits(case, at)),
                unit(bits(case, at + 1)),
                unit(bits(case, at + 2)),
                0,
            )
        };
        let p0 = point(e, 0);
        let p1 = point(e, 3);
        let p2 = if case.word(9) != 0 { p1 } else { point(e, 6) };
        vec![e.mem.alloc(0x10), p0, p1, p2]
    })
    .run()
    .assert_same();
}

// ---- The scene graph's camera (scene_graph.rs) ----------------------------------------------------

/// The scene graph's stand-ins: a `GetFarDistance` other than the two the port types (answers the
/// graph's float +0xc4), the update `00a59c60` (logs the object and the update data), the renderer's
/// two counts (its words +0x10 and +0x14), its targets (+0x18 current, +0x1c default: slots 0xcc and
/// 0xc8), a target's buffer (slot 0xb0: its word +0x18), a node's `AttachChild` (slot 0xdc), the
/// terrain manager (`00586170`: the world space's +0x3c), a cell's distance (`00544bd0`: its float
/// +0x20).
const SG_FAR: u32 = 0x00ff_2800;

fn scene_graph_constants(e: &mut Engine) {
    stand_ins(e);
    for page in [
        0x0120_3000,
        0x0108_3000,
        0x0102_3000,
        0x0101_d000,
        0x0102_0000,
        0x010c_2000,
        0x011d_e000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_u32(0x0108_3c64, 20480f32.to_bits());
    e.mem
        .set_u64(0x0102_3128, f64::from(0.017_453_292_f32).to_bits());
    e.mem.set_u64(0x0101_de30, 0.75f64.to_bits());
    e.mem.set_u64(0x0102_0758, 10.0f64.to_bits());
    e.mem.set_u32(0x010c_26d8, 353_840f32.to_bits());
    // The C runtime's tangent (a double in two words): the host's, the same on both sides.
    e.register(0x00ec_a590, |_, a| Ret {
        st0: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32).tan(),
        ..Ret::default()
    });
    e.register(SG_FAR, |e, a| {
        log(e, 0x2800, a[0]);
        Ret {
            st0: f64::from(f32::from_bits(e.mem.u32(a[0] + 0xc4))),
            ..Ret::default()
        }
    });
    e.register(0x00a5_9c60, |e, a| {
        log(e, 0x9c60, a[0]);
        log(e, 0x9c61, e.mem.u32(a[1]));
        log(e, 0x9c62, e.mem.u32(a[1] + 4));
        log(e, 0x9c63, u32::from(e.mem.u8(a[1] + 8)));
        ret(0)
    });
    e.register(0x004d_ee70, |e, a| {
        log(e, 0xee70, a[0]);
        ret(e.mem.u32(a[0] + 0x10))
    });
    e.register(0x004d_ee10, |e, a| {
        log(e, 0xee10, a[0]);
        ret(e.mem.u32(a[0] + 0x14))
    });
    e.register(VT_FN + 0xcc, |e, a| {
        log(e, 0xcc, a[0]);
        ret(e.mem.u32(a[0] + 0x18))
    });
    e.register(VT_FN + 0xc8, |e, a| {
        log(e, 0xc8, a[0]);
        ret(e.mem.u32(a[0] + 0x1c))
    });
    e.register(VT_FN + 0xb0, |e, a| {
        log(e, 0xb0, a[1]);
        ret(e.mem.u32(a[0] + 0x18))
    });
    e.register(VT_FN + 0xdc, |e, a| {
        log(e, 0xdc, a[1]);
        log(e, 0xdd, a[2]);
        ret(0)
    });
    e.register(0x0058_6170, |e, a| {
        log(e, 0x6170, a[0]);
        ret(e.mem.u32(a[0] + 0x3c))
    });
    e.register(0x0054_4bd0, |e, a| {
        log(e, 0x4bd0, a[0]);
        Ret {
            st0: f64::from(f32::from_bits(e.mem.u32(a[0] + 0x20))),
            ..Ret::default()
        }
    });
}

/// A scene graph (0xd0 bytes): its `GetFarDistance` slot (`far`: 0 `BSSceneGraph`'s, 1 a stand-in, 2
/// `SceneGraph`'s), its own camera, the menu byte, the current field of view, the stand-in's answer.
fn scene_graph(e: &mut Engine, far: u32, menu: u32, current: u32, answer: u32) -> u32 {
    let vt = vtable(e, &[]);
    let graph_vt = e.mem.alloc(0x110);
    for slot in (0..0x100).step_by(4) {
        let w = e.mem.u32(vt + slot);
        e.mem.set_u32(graph_vt + slot, w);
    }
    let slot = [0x00c5_2450, SG_FAR, 0x0087_86b0][far as usize % 3];
    e.mem.set_u32(graph_vt + 0x100, slot);
    let g = object(e, 0xd0, graph_vt, 0, 0);
    let camera = camera_object(e, ROTATION, [ONE, TWO, HALF_F], FRUSTUMS[1], 0);
    e.mem.set_u32(g + 0xac, camera);
    e.mem.set_u8(g + 0xb8, menu as u8);
    e.mem.set_u32(g + 0xbc, current);
    e.mem.set_u32(g + 0xc4, answer);
    g
}

/// The renderer (`011f4748`) for mode 0 (none), 1 (no current target), 2 (the current target the
/// default one), 3 (another target, its buffer 0 sized `width` by `height`), with `rows` and `columns`
/// as its counts.
fn renderer(e: &mut Engine, mode: u32, rows: u32, columns: u32, width: u32, height: u32) {
    if mode == 0 {
        e.mem.set_u32(0x011f_4748, 0);
        return;
    }
    let vt = vtable(e, &[]);
    let r = e.mem.alloc(0x40);
    e.mem.set_u32(r, vt);
    e.mem.set_u32(r + 0x10, rows);
    e.mem.set_u32(r + 0x14, columns);
    let buffer = e.mem.alloc(0x10);
    e.mem.set_u32(buffer + 8, width);
    e.mem.set_u32(buffer + 0xc, height);
    let target = e.mem.alloc(0x40);
    e.mem.set_u32(target, vt);
    e.mem.set_u32(target + 0x18, buffer);
    let default = e.mem.alloc(0x40);
    e.mem.set_u32(default, vt);
    let current = match mode {
        1 => 0,
        2 => default,
        _ => target,
    };
    e.mem.set_u32(r + 0x18, current);
    e.mem.set_u32(r + 0x1c, default);
    e.mem.set_u32(0x011f_4748, r);
}

/// `SetCameraFOV`'s inputs: a given camera, force, the field of view equal to the current one, the LOD
/// adjustment, the renderer's mode, the far slot, the menu byte, the renderer's counts and the
/// buffer's size; swept: the field of view, the port (4), the near distance, the default field of
/// view, the far settings (min, max, pct), the stand-in's far distance.
fn camera_fov_inputs() -> Vec<Input> {
    let mut v = vec![
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2]),
        Input::Flag,
        Input::Of(&[600, 0, 0x8000_0001]),
        Input::Of(&[800, 0, 3]),
        Input::Of(&[512, 0, 0xffff_ffff]),
        Input::Of(&[256, 7, 0]),
    ];
    v.extend(
        [
            0x4296_0000,
            0,
            ONE,
            ONE,
            0,
            0x40a0_0000,
            0x4296_0000,
            0x44fa_0000,
            0x4680_0000,
            HALF_F,
            0x4580_0000,
        ]
        .map(Input::F32Swept),
    );
    v
}

/// The sweep's signalling NaN (`F32_VALUES`).
const SIGNALLING_NAN: u32 = 0x7f80_0001;

/// A field of view as play has one: its magnitude in 4 to 256 degrees (sign and mantissa kept), an
/// infinity 75 degrees, a NaN quiet; but the sweep's signalling NaN passes as it is, so the quieting
/// store of `fCurrentFOV` meets one ([`scene_graph_set_camera_fov`]'s exact case).
fn degrees(bits: u32) -> u32 {
    if bits == SIGNALLING_NAN {
        return bits;
    }
    if bits & 0x7fff_ffff == 0x7f80_0000 {
        return 0x4296_0000;
    }
    fold(bits, 129, 6)
}

/// The scene graph and camera from [`camera_fov_inputs`]: answers the call's words.
fn camera_fov_world(e: &mut Engine, case: &Case) -> Vec<u32> {
    scene_graph_constants(e);
    let f = |i: usize| bits(case, 11 + i);
    let fov = degrees(f(0));
    let current = if case.word(2) != 0 { fov } else { fov ^ 1 };
    let g = scene_graph(e, case.word(5), case.word(6), current, unit(f(10)));
    let own = e.mem.u32(g + 0xac);
    let camera = if case.word(0) != 0 {
        camera_object(e, ROTATION, [TWO, ONE, HALF_F], FRUSTUMS[0], 0)
    } else {
        own
    };
    for (k, i) in (0u32..).zip(1..5) {
        e.mem.set_u32(camera + 0x100 + 4 * k, unit(f(i)));
    }
    e.mem.set_u32(0x0120_3148, unit(f(5)));
    e.mem.set_u32(0x0120_3154, f(6));
    e.mem.set_u32(0x0120_3124, f(7));
    e.mem.set_u32(0x0120_3130, f(8));
    e.mem.set_u32(0x0120_313c, unit(f(9)));
    e.mem.set_u32(0x011d_ea10, 0);
    renderer(
        e,
        case.word(4),
        case.word(7),
        case.word(8),
        case.word(9),
        case.word(10),
    );
    let given = if case.word(0) != 0 { camera } else { 0 };
    vec![g, fov, case.word(1), given, case.word(3)]
}

/// What the scene graph's Diffs add: the culling family, the update by address to its stand-in.
trait SceneGraph {
    fn scene_graph(self) -> Diff;
}

impl SceneGraph for Diff {
    fn scene_graph(self) -> Diff {
        self.common().goes_by_address(&[0x00a5_9c60])
    }
}

#[test]
fn scene_graph_set_camera_fov() {
    // Under the other threads' word bit for bit with the translation; under the main thread's the
    // native code rounds each step to a float as the exe does where the translation keeps doubles.
    Diff::new(entry!(
        0x00c5_2020,
        culling::scene_graph::set_camera_fov(Ptr<_>, f32, bool, Ptr<_>, bool)
    ))
    .scene_graph()
    .other_threads()
    .inputs(&camera_fov_inputs())
    .max_cases(700)
    .setup(camera_fov_world)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c5_2020,
        culling::scene_graph::set_camera_fov(Ptr<_>, f32, bool, Ptr<_>, bool)
    ))
    .scene_graph()
    .main_thread(16)
    .inputs(&camera_fov_inputs())
    .max_cases(700)
    .setup(camera_fov_world)
    .run()
    .assert_same();
    // A signalling NaN field of view, forced, under the other threads' word with NaN payloads
    // compared exactly: `fCurrentFOV` (+0xbc) is stored quiet, as the exe's `FLD`/`FSTP` stores it.
    // The world's other floats are kept finite so no second NaN meets the field of view's.
    Diff::new(entry!(
        0x00c5_2020,
        culling::scene_graph::set_camera_fov(Ptr<_>, f32, bool, Ptr<_>, bool)
    ))
    .scene_graph()
    .control_words(&[OTHER_THREADS])
    .inputs(&camera_fov_inputs())
    .max_cases(64)
    .setup(|e, case| {
        let finite = folded(case, |b| if (b >> 23) & 0xff == 0xff { ONE } else { b });
        let mut words = camera_fov_world(e, &finite);
        words[1] = SIGNALLING_NAN;
        words[2] = 1;
        words
    })
    .run()
    .assert_same();
}

/// JohnnyGuitar NVSE's camera copy (`0xC5244A`, where both of `SetCameraFOV`'s exits meet), with the
/// culling family on: the typed `SetCameraFOV` registered at `00c52020` asks it once per call, the
/// unchanged field of view's early exit too, with the camera set (the scene graph's own for a null
/// one, else the one given) and the field of view as passed.
#[test]
fn scene_graph_set_camera_fov_asks_the_jg_camera_seam_at_both_exits() {
    use engine_core::extend::{Owner, SiteSlot};
    const SEAM: u32 = 0x244a;
    let mut e = Engine::new_untyped_for_test();
    e.typed_apply_for_test(&[&culling::CULLING, &leaf::LEAVES], "");
    assert!(e.typed_direct(culling::FAMILY, 0x00c5_2020));
    scene_graph_constants(&mut e);
    let fov = 0x4296_0000;
    let g = scene_graph(&mut e, 0, 0, fov, 0);
    let own = e.mem.u32(g + 0xac);
    let given = camera_object(&mut e, ROTATION, [TWO, ONE, HALF_F], FRUSTUMS[0], 0);
    e.mem.set_u32(0x0120_3148, ONE);
    e.mem.set_u32(0x0120_3154, fov);
    e.mem.set_u32(0x0120_3124, 0x44fa_0000);
    e.mem.set_u32(0x0120_3130, 0x4680_0000);
    e.mem.set_u32(0x0120_313c, HALF_F);
    renderer(&mut e, 0, 0, 0, 0, 0);
    e.on_site(SiteSlot::new(Owner::JohnnyGuitar, 0x00c5_244a), |e, a| {
        for w in a {
            log(e, SEAM, *w);
        }
        None
    });
    let wider = 0x428c_0000;
    // The own camera, the field of view unchanged: the early exit (the LOD adjustment set).
    e.call(0x00c5_2020, &args![g, fov, 0u32, 0u32, 1u32]);
    // The own camera, another field of view: the whole frustum, then the end.
    e.call(0x00c5_2020, &args![g, wider, 0u32, 0u32, 0u32]);
    // A camera given, the field of view equal to the current one: no early exit for it.
    e.call(0x00c5_2020, &args![g, wider, 0u32, given, 0u32]);
    assert_eq!(
        e.mem.u32(g + 0xbc),
        wider,
        "the second call rebuilt the frustum"
    );
    let seen: Vec<u32> = (0..e.mem.u32(LOG))
        .filter(|n| e.mem.u32(LOG + 4 + 8 * n) == SEAM)
        .map(|n| e.mem.u32(LOG + 8 + 8 * n))
        .collect();
    assert_eq!(seen, [own, fov, own, wider, given, wider]);
}

#[test]
fn scene_graph_reset_port() {
    // The port reset and the forced field of view on the own camera, in each world of SetCameraFOV.
    Diff::new(entry!(
        0x00c5_2520,
        culling::scene_graph::reset_port(Ptr<_>)
    ))
    .scene_graph()
    .other_threads()
    .inputs(&camera_fov_inputs())
    .setup(|e, case| vec![camera_fov_world(e, case)[0]])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c5_2520,
        culling::scene_graph::reset_port(Ptr<_>)
    ))
    .scene_graph()
    .main_thread(16)
    .inputs(&camera_fov_inputs())
    .setup(|e, case| vec![camera_fov_world(e, case)[0]])
    .run()
    .assert_same();
}

/// `BSSceneGraph::GetFarDistance`'s inputs: the menu byte; swept: min, max, pct.
fn far_distance_inputs() -> Vec<Input> {
    vec![
        Input::Flag,
        Input::F32Swept(0x44fa_0000),
        Input::F32Swept(0x4680_0000),
        Input::F32Swept(HALF_F),
    ]
}

fn far_distance_world(e: &mut Engine, case: &Case) -> Vec<u32> {
    scene_graph_constants(e);
    let g = scene_graph(e, 0, case.word(0), 0, 0);
    e.mem.set_u32(0x0120_3124, bits(case, 1));
    e.mem.set_u32(0x0120_3130, bits(case, 2));
    e.mem.set_u32(0x0120_313c, bits(case, 3));
    vec![g]
}

#[test]
fn scene_graph_far_distance() {
    Diff::new(entry!(
        0x00c5_2450,
        culling::scene_graph::far_distance(Ptr<_>) -> f32
    ))
    .scene_graph()
    .other_threads()
    .inputs(&far_distance_inputs())
    .setup(far_distance_world)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c5_2450,
        culling::scene_graph::far_distance(Ptr<_>) -> f32
    ))
    .scene_graph()
    .main_thread(4)
    .inputs(&far_distance_inputs())
    .setup(far_distance_world)
    .run()
    .assert_same();
}

#[test]
fn scene_graph_game_far_distance() {
    // The menu byte; the TES (0 none, 1 no world space, 2 a terrain manager whose word +4 is set, 3
    // clear); the interior cell (0 none, 1 with the patched test 1, 2 with it 0); swept: the cell's
    // distance, the far settings (min, max, pct). The getters read in place are left out.
    Diff::new(entry!(
        0x0087_86b0,
        culling::scene_graph::game_far_distance(Ptr<_>) -> f32
    ))
    .scene_graph()
    .ignore_calls(&[
        0x004f_d3e0,
        0x0045_4b70,
        0x005f_36f0,
        0x008d_8520,
        0x0040_3e20,
    ])
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2]),
        Input::F32Swept(0x4500_0000),
        Input::F32Swept(0x44fa_0000),
        Input::F32Swept(0x4680_0000),
        Input::F32Swept(HALF_F),
    ])
    .setup(|e, case| {
        scene_graph_constants(e);
        let g = scene_graph(e, 2, case.word(0), 0, 0);
        e.mem.set_u32(0x0120_3124, bits(case, 4));
        e.mem.set_u32(0x0120_3130, bits(case, 5));
        e.mem.set_u32(0x0120_313c, bits(case, 6));
        let tes = if case.word(1) == 0 {
            0
        } else {
            e.mem.alloc(0x100)
        };
        e.mem.set_u32(0x011d_ea10, tes);
        if case.word(1) >= 2 {
            let world_space = e.mem.alloc(0x40);
            let terrain = e.mem.alloc(0x10);
            e.mem
                .set_u32(terrain + 4, u32::from(case.word(1) == 2) * 0x55);
            e.mem.set_u32(world_space + 0x3c, terrain);
            e.mem.set_u32(tes + 0x88, world_space);
        }
        if tes != 0 && case.word(2) != 0 {
            let cell = e.mem.alloc(0x40);
            e.mem.set_u32(cell + 0x20, bits(case, 3));
            e.mem.set_u32(tes + 0x34, cell);
            let object = e.mem.alloc(0x100);
            e.mem.set_u32(object + 0xf8, u32::from(case.word(2) == 1));
            e.mem.set_u32(tes + 0x68, object);
        }
        vec![g]
    })
    .run()
    .assert_same();
}

#[test]
fn scene_graph_camera_under_first_child() {
    // The children in use (0, 1, 2), the camera's parent (0 none, 1 the first child, 2 another node).
    Diff::new(entry!(
        0x00c5_1f20,
        culling::scene_graph::camera_under_first_child(Ptr<_>)
    ))
    .scene_graph()
    // No children but a parent: the first child is null, and its `AttachChild` stops both.
    .expect_stops(|c| c.word(0) == 0 && c.word(1) != 0)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        scene_graph_constants(e);
        let g = scene_graph(e, 0, 0, 0, 0);
        let vt = vtable(e, &[]);
        let first = object(e, 0xc0, vt, 0, 0);
        let other = object(e, 0xc0, vt, 0, 0);
        let slots = e.mem.alloc(8);
        e.mem.set_u32(slots, first);
        e.mem.set_u32(slots + 4, other);
        e.mem.set_u32(g + 0xa0, slots);
        e.mem.set_u16(g + 0xa6, case.word(0) as u16);
        let camera = e.mem.u32(g + 0xac);
        let parent = [0, first, other][case.word(1) as usize];
        e.mem.set_u32(camera + 0x18, parent);
        vec![g]
    })
    .run()
    .assert_same();
}

/// `SetViewDistanceBasedOnFrameRate`'s inputs: the setting on, the guard set, the frame time (a
/// [`FRAME_TIMES`] entry, 5 the swept float), the low and high rates, the least distance, the far
/// slot, the held far distance the least distance; swept: the frame time, the held distance, the
/// stand-in's far distance.
fn view_distance_inputs() -> Vec<Input> {
    vec![
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 1, 2, 3, 4, 5]),
        Input::Of(&[20, 0, 0xffff_fffd]),
        Input::Of(&[40, 0, 25]),
        Input::Of(&[2000, 0, 0xffff_fffb]),
        Input::Of(&[1, 0, 2]),
        Input::Flag,
        Input::F32Swept(0x3c88_8889),
        Input::F32Swept(0x4500_0000),
        Input::F32Swept(0x4580_0000),
    ]
}

/// Frame times that reach each branch with the rates 20 and 40: 0.01 (above 1: the far distance),
/// 0.02 (between), 0.03 (neither test passes), 0.1 (at most 0: the least distance), a NaN.
const FRAME_TIMES: [u32; 5] = [
    0x3c23_d70a,
    0x3ca3_d70a,
    0x3cf5_c28f,
    0x3dcc_cccd,
    0x7fc0_0000,
];

fn view_distance_world(e: &mut Engine, case: &Case) -> Vec<u32> {
    scene_graph_constants(e);
    let g = scene_graph(e, case.word(6), 0, 0, bits(case, 10));
    e.mem.set_u8(0x0120_318c, case.word(0) as u8);
    e.mem.set_u32(0x0120_311c, case.word(1) | 0x40);
    e.mem.set_u32(0x0120_3198, case.word(3));
    e.mem.set_u32(0x0120_31a4, case.word(4));
    e.mem.set_u32(0x0120_31b0, case.word(5));
    let held = if case.word(7) != 0 {
        (case.word(5) as i32 as f32).to_bits()
    } else {
        bits(case, 9)
    };
    e.mem.set_u32(0x0120_3118, held);
    e.mem.set_u32(0x0120_3124, 0x44fa_0000);
    e.mem.set_u32(0x0120_3130, 0x4680_0000);
    e.mem.set_u32(0x0120_313c, HALF_F);
    let time = match case.word(2) {
        5 => bits(case, 8),
        k => FRAME_TIMES[k as usize],
    };
    vec![g, time]
}

#[test]
fn scene_graph_view_distance_by_frame_rate() {
    Diff::new(entry!(
        0x00c5_2590,
        culling::scene_graph::view_distance_by_frame_rate(Ptr<_>, f32)
    ))
    .scene_graph()
    .other_threads()
    .ignore_calls(&[0x00ec_6cde])
    .inputs(&view_distance_inputs())
    .max_cases(600)
    .setup(view_distance_world)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c5_2590,
        culling::scene_graph::view_distance_by_frame_rate(Ptr<_>, f32)
    ))
    .scene_graph()
    .main_thread(16)
    .ignore_calls(&[0x00ec_6cde])
    .inputs(&view_distance_inputs())
    .max_cases(600)
    .setup(view_distance_world)
    .run()
    .assert_same();
}

// ---- The compound frustum's life and its arrays (compound_arrays.rs) -----------------------------

/// The arrays' vtables (plane sets, operations) and the stand-in memory slots of a vtable that holds
/// other functions: allocate `count` items of 0x10 bytes, free, reallocate (logged).
const PLANES_VT: u32 = 0x010c_1e88;
const OPS_VT: u32 = 0x010c_1e9c;
const ARRAY_ALLOCATE: u32 = 0x00ff_2a04;
const ARRAY_FREE: u32 = 0x00ff_2a08;
const ARRAY_REALLOCATE: u32 = 0x00ff_2a0c;
/// The memory manager's free and reallocate, and the shared move of operations.
const MEMORY_FREE: u32 = 0x00aa_4060;
const MEMORY_REALLOCATE: u32 = 0x00aa_4150;

/// The arrays' constants and stand-ins; `real` puts the exe's slot functions in the two vtables,
/// otherwise the stand-ins.
fn array_constants(e: &mut Engine, real: bool) {
    stand_ins(e);
    e.map(0x010c_1000, 0x1000);
    if real {
        e.put_vtable(
            PLANES_VT,
            &[0x00c4_a960, 0x00c4_a860, 0x00c4_a890, 0x00c4_a8b0],
        );
        e.put_vtable(
            OPS_VT,
            &[0x00c4_a990, 0x00c4_a900, 0x00c4_a890, 0x00c4_a930],
        );
    } else {
        for vt in [PLANES_VT, OPS_VT] {
            e.put_vtable(vt, &[0, ARRAY_ALLOCATE, ARRAY_FREE, ARRAY_REALLOCATE]);
        }
    }
    e.register(ARRAY_ALLOCATE, |e, a| {
        log(e, 0x2a04, a[1]);
        ret(e.mem.alloc(a[1].min(0x40) * 0x64 + 0x10))
    });
    e.register(ARRAY_FREE, |e, a| {
        log(e, 0x2a08, a[1]);
        ret(0)
    });
    e.register(ARRAY_REALLOCATE, |e, a| {
        log(e, 0x2a0c, a[1]);
        log(e, 0x2a0d, a[2]);
        ret(e.mem.alloc(a[2].min(0x40) * 0x64 + 0x10))
    });
    e.register(MEMORY_FREE, |e, a| {
        log(e, 0x4060, a[1]);
        ret(0)
    });
    e.register(MEMORY_REALLOCATE, |e, a| {
        log(e, 0x4150, a[1]);
        log(e, 0x4151, a[2]);
        let new = e.mem.alloc(a[2].max(4));
        let kept = e.mem.block_size(a[1]).unwrap_or(0).min(a[2]);
        let bytes = e.mem.bytes(a[1], kept);
        e.mem.write(new, &bytes);
        ret(new)
    });
    // The camera position the frustum starts from.
    for (k, w) in (0u32..).zip([ONE, MINUS_TEN, HALF_F]) {
        e.mem.set_u32(0x011f_426c + 4 * k, w);
    }
}

/// An array at `at`: vtable `vt`, a buffer of `reserved` items of `item` bytes (each word its own
/// address's low bits) or none, `size` in use.
fn array_at(e: &mut Engine, at: u32, vt: u32, reserved: u32, size: u32, item: u32) {
    e.mem.set_u32(at, vt);
    let buffer = if reserved == 0 {
        0
    } else {
        let b = e.mem.alloc(reserved * item);
        for k in 0..reserved * item / 4 {
            e.mem.set_u32(b + 4 * k, 0x5a00_0000 | k);
        }
        b
    };
    e.mem.set_u32(at + 4, buffer);
    e.mem.set_u32(at + 8, size);
    e.mem.set_u32(at + 0xc, reserved);
}

/// A compound frustum (0xa4 bytes, its words patterned): its plane-set array of `planes` (reserved,
/// in use) and operation array of `ops`, the counters and the view frustum and position.
fn compound_of(e: &mut Engine, planes: (u32, u32), ops: (u32, u32)) -> u32 {
    let f = e.mem.alloc(0xa4);
    for k in 0..0xa4 / 4 {
        e.mem.set_u32(f + 4 * k, 0x3c00_0000 | k);
    }
    array_at(e, f + 4, PLANES_VT, planes.0, planes.1, 0x64);
    array_at(e, f + 0x14, OPS_VT, ops.0, ops.1, 0xc);
    e.mem.set_u8(f, 1);
    f
}

/// The array tests' common part: the culling family, the memory slots' functions by address where a
/// stand-in replaces them, the `memmove` the plane move does in place.
trait Arrays {
    fn arrays(self) -> Diff;
}

impl Arrays for Diff {
    fn arrays(self) -> Diff {
        self.common().ignore_calls(&[0x00ec_7230])
    }
}

#[test]
fn compound_new_and_destroy() {
    // The exe's slot functions or stand-ins; the frustum's memory as the allocator left it.
    Diff::new(entry!(
        0x00c4_7660,
        culling::compound_arrays::new(Ptr<_>) -> Ptr<_>
    ))
    .arrays()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        array_constants(e, case.word(0) != 0);
        vec![compound_of(e, (0, 0), (0, 0))]
    })
    .run()
    .assert_same();
    // Each array with no buffer, an empty one or one in use.
    Diff::new(entry!(
        0x00c4_7770,
        culling::compound_arrays::destroy(Ptr<_>)
    ))
    .arrays()
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        array_constants(e, case.word(0) != 0);
        let shape = |k: u32| [(0, 0), (4, 0), (6, 3)][k as usize];
        vec![compound_of(e, shape(case.word(1)), shape(case.word(2)))]
    })
    .run()
    .assert_same();
}

#[test]
fn compound_copy_members() {
    // The source's and the target's capacities: none, fewer, the same, more (both arrays).
    let shapes: [(u32, u32); 4] = [(0, 0), (2, 1), (4, 4), (9, 5)];
    Diff::new(entry!(
        0x00c4_77f0,
        culling::compound_arrays::copy_members(Ptr<_>, Ptr<_>)
    ))
    .arrays()
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2, 3]),
    ])
    .setup(move |e, case| {
        array_constants(e, case.word(0) != 0);
        let s = |i: usize| shapes[case.word(i) as usize];
        let from = compound_of(e, s(1), s(2));
        let to = compound_of(e, s(3), s(4));
        vec![from, to]
    })
    .run()
    .assert_same();
}

/// `SetSize`'s inputs: the slot functions real; the array's reserved and in-use counts; the count
/// asked; shrink.
fn set_size_inputs() -> Vec<Input> {
    vec![
        Input::Flag,
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[0, 3, 5, 8, 0x8000_0002]),
        Input::Flag,
    ]
}

/// The array of [`set_size_inputs`]: (reserved, in use) of none, (8, 8), (8, 2), (8, 5), (4, 4).
fn set_size_world(e: &mut Engine, case: &Case, vt: u32, item: u32) -> Vec<u32> {
    array_constants(e, case.word(0) != 0);
    let (reserved, size) = [(0, 0), (8, 8), (8, 2), (8, 5), (4, 4)][case.word(1) as usize];
    let a = e.mem.alloc(0x10);
    array_at(e, a, vt, reserved, size, item);
    let count = case.word(2).min(0x40);
    vec![a, count, case.word(3)]
}

#[test]
fn array_set_size() {
    Diff::new(entry!(
        0x00c4_a070,
        culling::compound_arrays::planes_set_size(Ptr<_>, u32, bool)
    ))
    .arrays()
    .inputs(&set_size_inputs())
    .setup(|e, case| set_size_world(e, case, PLANES_VT, 0x64))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c4_a1e0,
        culling::compound_arrays::ops_set_size(Ptr<_>, u32, bool)
    ))
    .arrays()
    .inputs(&set_size_inputs())
    .setup(|e, case| set_size_world(e, case, OPS_VT, 0xc))
    .run()
    .assert_same();
}

/// `_ReallocateBuffer`'s inputs: the slot functions real; the array (none, (8, 8), (8, 2)); the new
/// count; the old count (the in-use count, the capacity, another).
fn reallocate_inputs() -> Vec<Input> {
    vec![
        Input::Flag,
        Input::Of(&[0, 1, 2]),
        Input::Of(&[12, 2, 0]),
        Input::Of(&[0, 1, 2]),
    ]
}

fn reallocate_world(e: &mut Engine, case: &Case, vt: u32, item: u32) -> Vec<u32> {
    array_constants(e, case.word(0) != 0);
    let (reserved, size) = [(0, 0), (8, 8), (8, 2)][case.word(1) as usize];
    let a = e.mem.alloc(0x10);
    array_at(e, a, vt, reserved, size, item);
    let old = [size, reserved, 3][case.word(3) as usize];
    vec![a, case.word(2), old]
}

#[test]
fn array_reallocate_buffer() {
    Diff::new(entry!(
        0x00c4_a420,
        culling::compound_arrays::planes_reallocate_buffer(Ptr<_>, u32, u32)
    ))
    .arrays()
    .inputs(&reallocate_inputs())
    .setup(|e, case| reallocate_world(e, case, PLANES_VT, 0x64))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c4_a4e0,
        culling::compound_arrays::ops_reallocate_buffer(Ptr<_>, u32, u32)
    ))
    .arrays()
    .inputs(&reallocate_inputs())
    .setup(|e, case| reallocate_world(e, case, OPS_VT, 0xc))
    .run()
    .assert_same();
}

#[test]
fn array_items() {
    // Constructed plane sets: at a block or from address 0 (the null item skipped), 0 to 3 of them.
    Diff::new(entry!(
        0x00c4_a360,
        culling::compound_arrays::planes_construct_items(Ptr<_>, u32, u32)
    ))
    .arrays()
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 3])])
    .setup(|e, case| {
        array_constants(e, true);
        let a = e.mem.alloc(0x10);
        let first = if case.word(0) != 0 {
            e.mem.alloc(0x64 * 3)
        } else {
            0
        };
        // From address 0 only the null item (more would write at 0x64).
        let count = if first == 0 {
            case.word(1).min(1)
        } else {
            case.word(1)
        };
        vec![a, first, count]
    })
    .run()
    .assert_same();
    // Moved plane sets: the target below, above or at the source (overlapping by one set), 0 to 3.
    Diff::new(entry!(
        0x00c4_a640,
        culling::compound_arrays::planes_move_items(Ptr<_>, u32, u32, u32)
    ))
    .arrays()
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 3])])
    .setup(|e, case| {
        array_constants(e, true);
        let a = e.mem.alloc(0x10);
        let block = e.mem.alloc(0x64 * 8);
        for k in 0..0x64 * 8 / 4 {
            e.mem.set_u32(block + 4 * k, 0x7700_0000 | k);
        }
        let (target, source) = match case.word(0) {
            0 => (block, block + 0x64 * 4),
            1 => (block + 0x64 * 4, block),
            2 => (block + 0x64, block),
            _ => (block, block),
        };
        vec![a, target, source, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn array_construct_init_and_clear() {
    let fresh = |e: &mut Engine, case: &Case| {
        array_constants(e, case.word(0) != 0);
        let a = e.mem.alloc(0x10);
        for k in 0..4 {
            e.mem.set_u32(a + 4 * k, 0x1234_0000 | k);
        }
        a
    };
    Diff::new(entry!(
        0x00c4_9fe0,
        culling::compound_arrays::planes_array_new(Ptr<_>) -> Ptr<_>
    ))
    .arrays()
    .inputs(&[Input::Flag])
    .setup(move |e, case| vec![fresh(e, case)])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c4_a1b0,
        culling::compound_arrays::ops_array_new(Ptr<_>) -> Ptr<_>
    ))
    .arrays()
    .inputs(&[Input::Flag])
    .setup(move |e, case| vec![fresh(e, case)])
    .run()
    .assert_same();
    // The capacity and the size: either larger, equal, zero.
    Diff::new(entry!(
        0x00c4_a5a0,
        culling::compound_arrays::ops_init(Ptr<_>, u32, u32)
    ))
    .arrays()
    .inputs(&[Input::Flag, Input::Of(&[0, 2, 5]), Input::Of(&[0, 2, 7])])
    .setup(move |e, case| {
        let a = fresh(e, case);
        e.mem.set_u32(a, OPS_VT);
        vec![a, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
    // A buffer or none, freed or kept, with each vtable's slots.
    Diff::new(entry!(
        0x00c4_a9c0,
        culling::compound_arrays::clear(Ptr<_>, bool)
    ))
    .arrays()
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, case| {
        array_constants(e, case.word(0) != 0);
        let a = e.mem.alloc(0x10);
        match case.word(1) {
            0 => array_at(e, a, PLANES_VT, 0, 3, 0x64),
            1 => array_at(e, a, PLANES_VT, 4, 2, 0x64),
            _ => array_at(e, a, OPS_VT, 6, 6, 0xc),
        }
        vec![a, case.word(2)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c4_a840,
        culling::compound_arrays::planes_array_destroy(Ptr<_>)
    ))
    .arrays()
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        array_constants(e, case.word(0) != 0);
        let a = e.mem.alloc(0x10);
        array_at(e, a, OPS_VT, 4 * case.word(1), 1, 0x64);
        vec![a]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c4_a8e0,
        culling::compound_arrays::ops_array_destroy(Ptr<_>)
    ))
    .arrays()
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        array_constants(e, case.word(0) != 0);
        let a = e.mem.alloc(0x10);
        array_at(e, a, PLANES_VT, 4 * case.word(1), 1, 0xc);
        vec![a]
    })
    .run()
    .assert_same();
}

#[test]
fn array_memory_slots() {
    // The slot functions on their own: counts and blocks as words.
    let words = [Input::Of(&[0, 1, 7, 3])];
    let world = |e: &mut Engine, case: &Case| {
        array_constants(e, true);
        let a = e.mem.alloc(0x10);
        let block = e.mem.alloc(0x40);
        vec![a, block, case.word(0)]
    };
    Diff::new(entry!(
        0x00c4_a860,
        culling::compound_arrays::planes_allocate(Ptr<_>, u32) -> u32
    ))
    .arrays()
    .inputs(&words)
    .setup(move |e, case| {
        let w = world(e, case);
        vec![w[0], w[2]]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c4_a900,
        culling::compound_arrays::ops_allocate(Ptr<_>, u32) -> u32
    ))
    .arrays()
    .inputs(&words)
    .setup(move |e, case| {
        let w = world(e, case);
        vec![w[0], w[2]]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c4_a890,
        culling::compound_arrays::array_free(Ptr<_>, u32)
    ))
    .arrays()
    .inputs(&words)
    .setup(move |e, case| {
        let w = world(e, case);
        vec![w[0], w[1]]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c4_a8b0,
        culling::compound_arrays::planes_reallocate(Ptr<_>, u32, u32) -> u32
    ))
    .arrays()
    .inputs(&words)
    .setup(move |e, case| {
        let w = world(e, case);
        vec![w[0], w[1], w[2] & 0xff]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c4_a930,
        culling::compound_arrays::ops_reallocate(Ptr<_>, u32, u32) -> u32
    ))
    .arrays()
    .inputs(&words)
    .setup(move |e, case| {
        let w = world(e, case);
        vec![w[0], w[1], w[2] & 0xff]
    })
    .run()
    .assert_same();
}

// ---- What is answered in place ----

/// The scene lane's bodies the culling and shader families answer in place or call directly
/// because a slot or a table word holds them, each with its last byte in the exe: the scene
/// graphs' `GetFarDistance` (`BSSceneGraph`'s and `SceneGraph`'s, slot 0x100), the compound
/// frustum's arrays' allocate, free and reallocate slots, and the render mode's register function
/// in the table at `011f9f80` (Ghidra made no function there; the next starts at `00b65ae0`).
const ANSWERED_IN_PLACE: [(u32, u32); 8] = [
    (0x00c5_2450, 0x00c5_251f),
    (0x0087_86b0, 0x0087_885c),
    (0x00c4_a860, 0x00c4_a885),
    (0x00c4_a900, 0x00c4_a925),
    (0x00c4_a890, 0x00c4_a8aa),
    (0x00c4_a8b0, 0x00c4_a8d1),
    (0x00c4_a930, 0x00c4_a951),
    (0x00b6_5a90, 0x00b6_5adf),
];

/// None of those bodies is one an extender wraps (`WRAPS`, the game patches' `PATCH_WRAPS`: JIP LN
/// models its vtable hooks as wraps, so the slot still holds the plain body), holds an extender's
/// patch site (`all_sites`: the main table and the game patches' `PATCH_SITES`), or is one a
/// fix or plugin registers over (`overridable.tsv`): an answer in place would skip what the game
/// expects to run.
#[test]
fn scene_slot_answers_are_not_wrapped() {
    use engine_core::extend::{all_sites, all_wraps};
    let wrapped: Vec<u32> = all_wraps().map(|w| w.addr).collect();
    let overridable: Vec<u32> = include_str!("../../engine-core/data/overridable.tsv")
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .filter_map(|l| u32::from_str_radix(l.split('\t').next().unwrap_or_default(), 16).ok())
        .collect();
    for (start, last) in ANSWERED_IN_PLACE {
        let inside = |a: u32| (start..=last).contains(&a);
        assert!(
            !wrapped.iter().any(|&a| inside(a)),
            "{start:08x} is wrapped"
        );
        assert!(
            !overridable.iter().any(|&a| inside(a)),
            "{start:08x} is overridable"
        );
        let site = all_sites().find(|s| inside(s.addr));
        assert!(site.is_none(), "{start:08x} holds a site: {site:x?}");
    }
}
