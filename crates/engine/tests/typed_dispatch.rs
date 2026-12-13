//! The differential test of every typed function of the dispatch family (`engine_typed::dispatch`)
//! against its translation: here because the translations live in the part crates, and this crate
//! registers them all. The tests share one kind of world: a node with a vtable whose slots log, a
//! controller chain, a property list, children with bounds, a reference with loaded 3D, lists,
//! arrays, an inventory and an actor; transforms, matrices and points from the case's floats, swept
//! under both control words (the family's row is `Threads::Both`).
//!
//! What stands in: the callees outside the family that reach far (the list walk, the bound copy's
//! helper, the frustum's planes and stamp, the inventory's container and extra lists, the water and
//! height of an actor, D3DX's inverse, the arrays' element destructors and set-ups, the square root)
//! and the imports (interlocked operations, the thread id, `Sleep`). Everything else runs translated.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input, Value};
use engine_core::typed::{MAIN_THREAD, OTHER_THREADS};
use engine_typed::culling;
use engine_typed::dispatch::{self, math, misc_018, refs, scene};
use engine_typed::main_unit;
use engine_typed::particles;
use engine_typed::scene::passes;

// Batch 11 of the scene lane: the set-up's, the culling walk's and the scene update's small by-address
// callees.
#[path = "typed_dispatch/scene_frame.rs"]
mod scene_frame;
// Batch 10 of the scene lane: the maths, the shared helpers, `GetExtraData` and SpeedTree's leaves.
#[path = "typed_dispatch/scene_helpers.rs"]
mod scene_helpers;
// Batch 9 of the scene lane: the SpeedTree trees' per-frame update and their culling.
#[path = "typed_dispatch/scene_trees.rs"]
mod scene_trees;
// Batch 7 of the scene lane: the other classes' update slots, the compound frustum's program and
// the shadow scene node's shared compound frustum.
#[path = "typed_dispatch/scene_classes.rs"]
mod scene_classes;
// Batch 6 of the scene lane: the scene family's property passes, children and node lifetime, and
// the culling process and camera constructors.
#[path = "typed_dispatch/scene_nodes.rs"]
mod scene_nodes;

/// Where the test's virtual functions are registered: past `.text`, one per vtable slot.
const VT_FN: u32 = 0x00ff_2000;
/// The log the stand-ins write (a count, then `(tag, word)` pairs).
const LOG: u32 = 0x0300_0000;
const MAX_CALLS: usize = 5_000;
const FLOAT_SWEEP: usize = 32;

const ONE: u32 = 0x3f80_0000;
const TWO: u32 = 0x4000_0000;
const HALF: u32 = 0x3f00_0000;
const MINUS_ONE: u32 = 0xbf80_0000;
const THIRD: u32 = 0x3eaa_aaab;

/// The RTTI the cast looks for, and the chain an object's slot 8 answers with.
const RTTI: u32 = 0x0120_43f8;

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

/// A new block holding `w`.
fn block(e: &mut Engine, size: u32, w: &[u32]) -> u32 {
    let a = e.mem.alloc(size.max(4 * w.len() as u32));
    words(e, a, w);
    a
}

/// `__getptd_noexit` (`00ed1165`, in the crt family) finding `block` in the FLS slot: the getter in
/// the TLS slot (`TlsGetValue`, which `___set_flsgetvalue`, the crt family's, reads) hands it back,
/// and `GetLastError` and `SetLastError` keep the last error. Without a block, `__calloc_crt`
/// (`00ed0d24`) has no memory for a new one, so the thread has no data (0).
fn thread_data(e: &mut Engine, block: u32) {
    const FLS_GETTER: u32 = 0x0e7f_0000;
    e.map(0x011c_1000, 0x1000);
    e.register(0x00fd_f094, |_, _| ret(0));
    e.register(0x00fd_f1dc, |_, _| ret(0));
    e.register(0x00fd_f044, |_, _| ret(FLS_GETTER));
    e.register_double(FLS_GETTER, move |_, _| ret(block));
    if block == 0 {
        e.register(0x00ed_0d24, |_, _| ret(0));
    }
}

/// The exe's data these functions read, and the stand-ins.
fn stand_ins(e: &mut Engine) {
    e.map(LOG, 0x4000);
    for page in [
        0x0101_7000,
        0x0101_d000,
        0x0102_0000,
        0x0102_4000,
        0x0118_9000,
        0x011a_3000,
        0x011a_9000,
        0x011c_1000,
        0x011c_5000,
        0x011c_6000,
        0x011d_e000,
        0x011d_f000,
        0x011e_0000,
        0x011f_4000,
        0x011f_6000,
        0x0126_7000,
    ] {
        e.map(page, 0x1000);
    }
    // The shared zero vector `00458b20` hands out (`01267e30`), marked so a read of it shows.
    words(e, 0x0126_7e30, &[0x1111_0001, 0x1111_0002, 0x1111_0003, 0]);
    e.mem.set_u64(0x0101_7cf8, 0.001f64.to_bits());
    e.mem.set_u64(0x0102_41b0, f64::from(f32::MIN).to_bits());
    e.mem.set_u64(0x0102_0998, 5.0f64.to_bits());
    e.mem.set_u64(0x0101_de30, 0.75f64.to_bits());
    // The unit axes, the havok scale, the fixed translation.
    words(e, 0x011a_946c, &[ONE, 0, 0, 0, ONE, 0, 0, 0, ONE]);
    e.mem.set_u32(0x011c_582c, 0x3e12_4925);
    words(e, 0x011f_474c, &[ONE, TWO, HALF]);
    // The null bound.
    words(e, 0x011f_4288, &[ONE, TWO, HALF, TWO]);
    // The calendar and the player.
    words(e, 0x011e_0358, &[0x4140_0000, 0x7c2, 0xff]);
    e.mem.set_u32(0x011a_39c4, 7);
    // The imports.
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
    e.register(0x00fd_f1bc, |e, a| {
        let old = e.mem.u32(a[0]);
        if old == a[2] {
            e.mem.set_u32(a[0], a[1]);
        }
        ret(old)
    });
    e.register(0x00fd_f1d0, |_, _| ret(0x1234));
    // The C runtime's thread data (the float routines' error path), as the pathing test has it.
    thread_data(e, 0);
    // The arrays' vtable in the exe's data, each slot the stand-in for it.
    e.map(0x0106_b000, 0x1000);
    for slot in (0..0x20).step_by(4) {
        e.mem.set_u32(0x0106_b1a4 + slot, VT_FN + slot);
    }
    e.register(0x0040_fca0, |e, a| {
        // The other owner gives the lock back after a sleep; with `LOG + 0x3ff4` set, only after a
        // `Sleep(1)`, which comes after 10,000 tries (the calls compare in the harness's own log).
        if e.mem.u32(LOG + 0x3ff4) == 0 || a[0] == 1 {
            log(e, 0xfca0, a[0]);
            let lock = e.mem.u32(LOG + 0x3ff0);
            e.mem.set_u32(lock, 0);
        }
        ret(0)
    });
    // The square root (its tables aren't mapped here).
    e.register(0x00ec_6054, |_, a| {
        ret_f(f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32).sqrt())
    });
    // The frustum: its constructor, its set-up from a camera, the camera's stamp.
    e.register(0x0045_c620, |e, a| {
        log(e, 0xc620, a[0]);
        ret(a[0])
    });
    e.register(0x00a7_55d0, |e, a| {
        log(e, 0x55d0, a[1]);
        // Six planes whose constant comes from the camera: a bound far on one side of the third.
        for i in 0..6u32 {
            let c = if i == 2 {
                e.mem.u32(a[1] + 4)
            } else {
                0xc2c8_0000
            };
            words(e, a[0] + 16 * i, &[ONE, 0, 0, c]);
        }
        ret(0)
    });
    // The inventory: a reference's container, a container's count, an extra list's reference.
    e.register(0x0055_d310, |e, a| ret(e.mem.u32(a[0] + 0x20)));
    e.register(
        0x0048_2a90,
        |e, a| ret(e.mem.u32(a[0]) ^ a[1] & 0x8000_0003),
    );
    e.register(0x0041_c8d0, |e, a| ret(e.mem.u32(a[0] + 8)));
    e.register(0x0071_7e50, |e, a| ret(e.mem.u32(a[0] + 0x10)));
    // An actor's water height, parent cell and height (the cell's water bit is read at +0x24).
    e.register(0x0057_b0a0, |e, a| {
        ret_f(f64::from(f32::from_bits(e.mem.u32(a[0] + 0x150))))
    });
    e.register(0x008d_6f30, |e, a| ret(e.mem.u32(a[0] + 0x40)));
    e.register(0x0088_53a0, |e, a| {
        ret_f(f64::from(f32::from_bits(e.mem.u32(a[0] + 0x154))))
    });
    e.register(0x00fd_f428, |e, a| {
        log(e, 0x6dda, e.mem.u32(a[2] + 0x30));
        ret(a[0])
    });
    // The arrays' element destructors (their buffer free and set-up are the pathing family's).
    e.register(0x0072_ba80, |e, a| {
        log(e, 0xba80, a[2]);
        ret(0)
    });
    // A vtable's slots: each logs its slot, `this` and its words, and answers by slot.
    let slots: [(u32, AbiFn); 13] = [
        (4, slot::<4>),
        (8, slot::<8>),
        (0x90, slot::<0x90>),
        (0x94, slot::<0x94>),
        (0xa4, slot::<0xa4>),
        (0xa8, slot::<0xa8>),
        (0xac, slot::<0xac>),
        (0xb8, slot::<0xb8>),
        (0xc0, slot::<0xc0>),
        (0x100, slot::<0x100>),
        (0x1b8, slot::<0x1b8>),
        (0x1f4, slot::<0x1f4>),
        (0x420, slot::<0x420>),
    ];
    for s in (0..0x440).step_by(4) {
        e.register(VT_FN + s, any_slot);
    }
    for (s, f) in slots {
        e.register(VT_FN + s, f);
    }
}

/// The stand-in for any other slot: logs `this`.
fn any_slot(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0xffff, a.first().copied().unwrap_or(0));
    ret(0)
}

/// The stand-in for vtable slot `S`.
fn slot<const S: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, S, a[0]);
    for w in &a[1..] {
        log(e, S | 0x8000, *w);
    }
    match S {
        // The RTTI: a chain in the object's word at +0x40.
        8 => ret(e.mem.u32(a[0] + 0x40)),
        // An actor's position.
        0x1f4 => ret(a[0] + 0x30),
        0x100 => ret(e.mem.u32(a[0] + 0x44) & 1),
        0x420 => ret_f(1.5),
        _ => ret(0),
    }
}

/// A vtable whose every slot is the logging stand-in for it.
fn vtable(e: &mut Engine) -> u32 {
    let vt = e.mem.alloc(0x440);
    for slot in (0..0x440).step_by(4) {
        e.mem.set_u32(vt + slot, VT_FN + slot);
    }
    vt
}

/// An object with a vtable, `size` bytes.
fn object(e: &mut Engine, size: u32) -> u32 {
    let o = e.mem.alloc(size);
    let vt = vtable(e);
    e.mem.set_u32(o, vt);
    o
}

/// A list of `items`, the node of the first.
fn list(e: &mut Engine, items: &[u32]) -> u32 {
    let mut next = 0;
    for &item in items.iter().rev() {
        next = block(e, 8, &[item, next]);
    }
    next
}

/// A `NiTList` of `items` (a node is next, previous, item, as the list step `0057cbe0` reads it), the
/// node of the first.
fn tlist(e: &mut Engine, items: &[u32]) -> u32 {
    let mut next = 0;
    for &item in items.iter().rev() {
        let node = block(e, 12, &[next, 0, item]);
        if next != 0 {
            e.mem.set_u32(next + 4, node);
        }
        next = node;
    }
    next
}

/// A node (0xd0 bytes, room for the billboard and fade nodes' fields and a reference at +0xcc) with flags, `children` children (one of them null) with bounds whose radius
/// comes from `radius`, two controllers and a property list with one property with controllers.
fn node(e: &mut Engine, flags: u32, children: u32, radius: u32) -> u32 {
    let n = object(e, 0xd0);
    e.mem.set_u32(n + 0x30, flags);
    let bound = block(e, 0x10, &[ONE, TWO, HALF, THIRD]);
    e.mem.set_u32(n + 0x20, bound);
    let c2 = object(e, 0x40);
    let c1 = object(e, 0x40);
    e.mem.set_u32(c1 + 0x30, c2);
    e.mem.set_u32(n + 0xc, c1);
    let property = object(e, 0x40);
    let pc = object(e, 0x40);
    e.mem.set_u32(property + 0xc, pc);
    let other = object(e, 0x40);
    let props = tlist(e, &[property, other, 0]);
    e.mem.set_u32(n + 0x24, props);
    let base = e.mem.alloc(4 * children.max(1));
    for i in 0..children {
        let child = if i == 1 {
            0
        } else {
            let c = object(e, 0xc4);
            e.mem
                .set_u32(c + 0x30, [2, 0x12, 0x16, 0][(i & 3) as usize]);
            let r = if i == 0 { radius } else { TWO };
            let b = block(e, 0x10, &[TWO, ONE, HALF, r]);
            e.mem.set_u32(c + 0x20, b);
            c
        };
        e.mem.set_u32(base + 4 * i, child);
    }
    let vt = vtable(e);
    e.mem.set_u32(n + 0x9c, vt);
    e.mem.set_u32(n + 0xa0, base);
    e.mem.set_u16(n + 0xa4, children as u16);
    e.mem.set_u16(n + 0xa6, children as u16);
    e.mem.set_u16(n + 0xa8, children.saturating_sub(1) as u16);
    n
}

/// Update data: the flags at +4 and +5.
fn data(e: &mut Engine, case: &Case, i: usize) -> u32 {
    block(e, 8, &[ONE, case.word(i) & 0xffff])
}

/// A transform of 13 floats: the case's at `i` (scale) and `i + 1` (first entry), the rest from a
/// table.
fn transform(e: &mut Engine, case: &Case, i: usize) -> u32 {
    let table = [
        ONE, HALF, 0, THIRD, ONE, MINUS_ONE, 0, TWO, ONE, TWO, MINUS_ONE, HALF,
    ];
    let t = e.mem.alloc(0x34);
    words(e, t + 4, &table[1..9]);
    words(e, t + 0x24, &table[9..12]);
    e.mem.set_u32(t, bits(case, i + 1));
    e.mem.set_u32(t + 0x30, bits(case, i));
    t
}

/// A point of three case floats from `i`.
fn point(e: &mut Engine, case: &Case, i: usize) -> u32 {
    block(
        e,
        0xc,
        &[bits(case, i), bits(case, i + 1), bits(case, i + 2)],
    )
}

/// Three floats: one from the operand classes, two swept.
const P3: [Input; 3] = [Input::F32, Input::F32Swept(ONE), Input::F32Swept(MINUS_ONE)];

fn inputs(parts: &[&[Input]]) -> Vec<Input> {
    parts.iter().flat_map(|p| p.iter().copied()).collect()
}

/// The callees the translations a test reaches call plainly (a Rust call, not logged), by the
/// function under test: the typed side's calls to them are left out of its log.
const PLAIN: &[(u32, &[u32])] = &[
    (0x0047_68c0, &[0x0047_6930, 0x0047_6980, 0x0047_69c0]),
    (0x0047_6980, &[0x0047_69c0]),
    (0x004b_4880, &[0x0047_6930, 0x0047_6980, 0x0047_69c0]),
    (0x00c4_c2d0, &[0x0047_6930, 0x0047_6980, 0x0047_69c0]),
    (
        0x0043_b4f0,
        &[
            0x0043_b560,
            0x0043_b540,
            0x0043_b5b0,
            0x0043_b5f0,
            0x0043_b5d0,
        ],
    ),
    (0x0043_b560, &[0x0043_b5b0, 0x0043_b5f0, 0x0043_b5d0]),
    (0x0043_b5b0, &[0x0043_b5d0]),
    (0x0043_b5f0, &[0x0043_b5d0]),
    (0x004e_ff50, &[0x004f_0000]),
    // The scene family: what reaches the controllers or `NiNode`'s pass.
    (0x00a5_9f90, &[0x004f_0000]),
    (0x00b4_ded0, &[0x004f_0000]),
    (0x00c1_ad90, &[0x004f_0000]),
    (0x00a5_9c60, &[0x004f_0000]),
    (0x00a5_dd70, &[0x004f_0000]),
    (0x00a5_ded0, &[0x004f_0000]),
    (0x00a5_9fd0, &[0x004f_0000]),
    (0x00a5_e1f0, &[0x004f_0000]),
    (0x00a5_e280, &[0x004f_0000]),
    (0x00a5_a030, &[0x004f_0000]),
    (0x00a7_da80, &[0x004f_0000]),
    (0x00a7_dae0, &[0x004f_0000]),
    (0x00a7_dab0, &[0x004f_0000]),
    (0x00b4_ea20, &[0x004f_0000]),
    (0x00a5_9cc0, &[0x004f_0000]),
    // BSMasterParticleSystem's three passes reach `NiNode`'s.
    (0x00c5_e350, &[0x004f_0000]),
    (0x00c5_e3d0, &[0x004f_0000]),
    (0x00c5_e450, &[0x004f_0000]),
    (0x00c1_af20, &[0x004f_0000]),
    (0x00c3_a5b0, &[0x004f_0000]),
    (0x00c4_4e40, &[0x004f_0000]),
    (0x00c4_4e70, &[0x004f_0000]),
    (0x00c4_4ea0, &[0x004f_0000]),
    (0x004b_5fc0, &[0x004b_5ff0, 0x004b_6100]),
    (0x004b_5ff0, &[0x004b_6100]),
    (0x004c_8f30, &[0x004b_ffb0, 0x004b_fba0]),
    (0x0065_3270, &[0x0065_3290]),
    (0x0043_b610, &[0x0065_3290]),
    (0x0056_0e10, &[0x0056_0e50]),
    (0x004a_3e00, &[0x004a_3e90]),
];

/// What every test adds to its comparison: the families, the plain callees, the call budget.
/// The culling family's functions other families call (by `typed_call!` or a vtable slot): the plane
/// side, the world transform and data, the frustum's set-up, the bounds' merge and updates, the
/// geometry's world bound, the box's frustum test and the compound frustum's camera.
const CULLING_CALLED: &[u32] = &[
    0x004b_6100,
    0x00a6_8bf0,
    0x00a6_8c60,
    0x00a6_94a0,
    0x00a7_f3f0,
    0x00a7_fdd0,
    0x00a7_fea0,
    0x00a8_0710,
    0x00a9_2660,
    0x00c3_87f0,
    0x00c4_7980,
];

/// The pathing family's functions the dispatch and scene families call: the point helpers, the
/// absolute value, and the word maps' key test and hash.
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

trait Common {
    fn common(self, function: u32) -> Diff;
    /// [`Common::common`] with the culling family's functions by address, to their translations on
    /// both sides. Its maths is native: the frustum planes and the plane constructor round each step as
    /// the exe's 24-bit code does, but the bounds' transforms and merges still round a sum of products
    /// once, so on the main thread's control word those can part from the exe in the last bits (the
    /// culling family's own tests compare them there, within their tolerance). The scene family's maths,
    /// compared on that word, runs it translated.
    fn culling_translated(self, function: u32) -> Diff;
    /// [`Common::culling_translated`] with this family's functions the scene family calls by address too
    /// ([`SCENE_DISPATCH_CALLED`]), so the scene family's own work compares bit for bit on the main
    /// thread's word: this family's native rotate (004b4500) and transform product round a sum of
    /// products once where the exe's 24-bit code rounds each step (their own tests compare them there).
    /// Found when the Diff harness began seeding the control word's thread-block copy: before, a C
    /// runtime call drifted these runs to 53 bits.
    fn scene_alone(self, function: u32) -> Diff;
}

impl Common for Diff {
    fn common(self, function: u32) -> Diff {
        families(self.family(&culling::CULLING), function)
    }

    fn culling_translated(self, function: u32) -> Diff {
        families(self.goes_by_address(CULLING_CALLED), function)
    }

    fn scene_alone(self, function: u32) -> Diff {
        scene_families(
            self.goes_by_address(CULLING_CALLED)
                .goes_by_address(SCENE_DISPATCH_CALLED),
            function,
        )
    }
}

/// This family's functions the scene family calls: the spin lock, the controller and children walks'
/// getters, the rotate and the transform product, and the rest of its calls into this family.
const SCENE_DISPATCH_CALLED: &[u32] = &[
    0x0040_fba0,
    0x0040_fbf0,
    0x0043_b480,
    0x0043_b4a0,
    0x0045_cec0,
    0x004b_4500,
    0x004e_ff50,
    0x0062_c250,
    0x00a5_dd70,
];

/// [`Common`]'s families but culling, the plain callees of `function`'s translation, and the rest.
fn families(d: Diff, function: u32) -> Diff {
    scene_families(d.family(&dispatch::DISPATCH), function)
}

/// [`families`] but this one.
fn scene_families(d: Diff, function: u32) -> Diff {
    let mut callees = vec![0x0040_19d0];
    if let Some((_, more)) = PLAIN.iter().find(|(f, _)| *f == function) {
        callees.extend_from_slice(more);
    }
    callees.retain(|c| *c != function);
    d.family(&engine_typed::scene::SCENE)
        // The pathing family's functions this family calls, by address to their translations: their maths
        // is native, and its own tests compare it on both words (NaN payloads and the main thread's last
        // bit within their tolerance), which these comparisons, bit for bit, would not allow.
        .goes_by_address(PATHING_CALLED)
        .family(&leaf::LEAVES)
        .translation_calls_plainly(&callees)
        // The draw family's `D3DXMatrixInverse` thunk, which the 4x4 inverse calls.
        .goes_by_address(&[0x00ee_6dda])
        // The animation family's absolute value (`00408820`), which the 3x3 inverse calls.
        .goes_by_address(&[0x0040_8820])
        .max_calls(MAX_CALLS)
        .float_sweep(FLOAT_SWEEP)
}

// ---- Native float maths ----
//
// The family's maths is native (ADR-0014's float rule; `engine_typed::dispatch`, "Floats"): `f64`
// locals rounded where the exe stores a float, and a single operation on two floats in plain `f32`,
// which rounds to the same float. Under the other threads' control word (53-bit precision) that is the
// exe's arithmetic bit for bit, so those comparisons take every input. Under the main thread's (24-bit
// precision, with the x87's wider exponent) the exe rounds every operation to 24 bits: a single
// operation gives the float `f32` gives while the result is a normal float, and a sum of products (the
// matrix and vector products) can differ in its last bits, by more ulps where it cancels to near zero.
// Where a function's result differs there, its main-thread comparison takes the floats play has
// ([`play`], [`unit`]) and says its tolerance; with `--nocapture` it prints what it let through. A
// function that gives the exe's floats under both words for every input is compared under both.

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

/// A float as play has it: its magnitude in 2^-12 to 2^12, so that no product of two leaves the
/// float's normal range (where the x87 keeps a wider exponent); a NaN the quiet NaN (play has no
/// signalling NaNs or payloads: the exe quiets a signalling NaN it copies through the x87 stack, native
/// code copies it as it is).
fn play(bits: u32) -> u32 {
    fold(bits, 115, 24)
}

/// A float as a rotation's entry, a scale or a short vector's component has it in play: its
/// magnitude in 2^-4 to 4 (otherwise as [`play`]).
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

// ---- The arithmetic ----

/// `compose`'s words: two transforms of the case's floats, the first's translation x and the
/// second's y the case's too.
fn compose_words(e: &mut Engine, case: &Case) -> Vec<u32> {
    stand_ins(e);
    let a = transform(e, case, 0);
    let b = transform(e, case, 3);
    e.mem.set_u32(a + 0x24, bits(case, 2));
    e.mem.set_u32(b + 0x28, bits(case, 5));
    vec![a, e.mem.alloc(0x34), b]
}

#[test]
fn compose() {
    // Under the other threads' control word bit for bit, every input.
    Diff::new(entry!(
        0x0062_c250,
        math::compose(Ptr<_>, Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .common(0x0062_c250)
    .other_threads()
    .inputs(&inputs(&[&P3, &P3]))
    .max_cases(128)
    .setup(compose_words)
    .run()
    .assert_same();
    // Under the main thread's, the case's floats in 2^-4 to 4 ([`unit`]): the rotation's entries and
    // the rotated translation are sums of three products, which the exe rounds at each step, at most
    // 4 * 2^-24 of the products' sizes (below 48 here) from the native sum; the translation scales
    // that by up to 4. Within 4 ulps, or 2^-13 in value.
    let report = Diff::new(entry!(
        0x0062_c250,
        math::compose(Ptr<_>, Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .common(0x0062_c250)
    .main_thread(4)
    .float_abs(2f32.powi(-13))
    .inputs(&inputs(&[&P3, &P3]))
    .max_cases(128)
    .setup(|e, case| compose_words(e, &folded(case, unit)))
    .run();
    println!("compose on the main thread: {report}");
    report.assert_same();
}

/// `invert_non_uniform`'s words: a transform of the case's floats, its translation y the case's too.
fn invert_words(e: &mut Engine, case: &Case) -> Vec<u32> {
    stand_ins(e);
    let t = transform(e, case, 0);
    e.mem.set_u32(t + 0x28, bits(case, 2));
    vec![t, e.mem.alloc(0x34)]
}

#[test]
fn invert_non_uniform() {
    // Under the other threads' control word bit for bit, every input.
    Diff::new(entry!(
        0x004b_4880,
        math::invert_non_uniform(Ptr<_>, Ptr<_>)
    ))
    .common(0x004b_4880)
    .other_threads()
    .inputs(&P3)
    .setup(invert_words)
    .run()
    .assert_same();
    // Under the main thread's, in 2^-4 to 4 ([`unit`]): the translation is the rotated vector (sums
    // of three products, as in `rotate`) times the inverse scale, up to 16. Within 4 ulps, or 2^-12 in
    // value.
    let report = Diff::new(entry!(
        0x004b_4880,
        math::invert_non_uniform(Ptr<_>, Ptr<_>)
    ))
    .common(0x004b_4880)
    .main_thread(4)
    .float_abs(2f32.powi(-12))
    .inputs(&P3)
    .setup(|e, case| invert_words(e, &folded(case, unit)))
    .run();
    println!("invert_non_uniform on the main thread: {report}");
    report.assert_same();
}

/// `rotate`'s words: a matrix and a vector of the case's floats.
fn rotate_words(e: &mut Engine, case: &Case) -> Vec<u32> {
    stand_ins(e);
    let m = transform(e, case, 0);
    e.mem.set_u32(m + 0x14, bits(case, 2));
    vec![m, e.mem.alloc(0xc), point(e, case, 3)]
}

#[test]
fn rotate() {
    // Under the other threads' control word bit for bit, every input.
    Diff::new(entry!(
        0x004b_4500,
        math::rotate(Ptr<_>, Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .common(0x004b_4500)
    .other_threads()
    .inputs(&inputs(&[&P3, &P3]))
    .max_cases(128)
    .setup(rotate_words)
    .run()
    .assert_same();
    // Under the main thread's, in 2^-4 to 4 ([`unit`]): each component a sum of three products the
    // exe rounds at each step, at most 4 * 2^-24 of the products' sizes (below 48) from the native
    // sum. Within 4 ulps, or 2^-16 in value.
    let report = Diff::new(entry!(
        0x004b_4500,
        math::rotate(Ptr<_>, Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .common(0x004b_4500)
    .main_thread(4)
    .float_abs(2f32.powi(-16))
    .inputs(&inputs(&[&P3, &P3]))
    .max_cases(128)
    .setup(|e, case| rotate_words(e, &folded(case, unit)))
    .run();
    println!("rotate on the main thread: {report}");
    report.assert_same();
}

/// `multiply`'s words: two matrices of the case's floats.
fn multiply_words(e: &mut Engine, case: &Case) -> Vec<u32> {
    stand_ins(e);
    let a = transform(e, case, 0);
    let b = transform(e, case, 3);
    e.mem.set_u32(a + 0x20, bits(case, 2));
    e.mem.set_u32(b + 0x10, bits(case, 5));
    vec![a, e.mem.alloc(0x24), b]
}

#[test]
fn multiply() {
    // Under the other threads' control word bit for bit, every input.
    Diff::new(entry!(
        0x0043_f8d0,
        math::multiply(Ptr<_>, Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .common(0x0043_f8d0)
    .other_threads()
    .inputs(&inputs(&[&P3, &P3]))
    .max_cases(128)
    .setup(multiply_words)
    .run()
    .assert_same();
    // Under the main thread's, in 2^-4 to 4 ([`unit`]): each entry as `rotate`'s components. Within 4
    // ulps, or 2^-16 in value.
    let report = Diff::new(entry!(
        0x0043_f8d0,
        math::multiply(Ptr<_>, Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .common(0x0043_f8d0)
    .main_thread(4)
    .float_abs(2f32.powi(-16))
    .inputs(&inputs(&[&P3, &P3]))
    .max_cases(128)
    .setup(|e, case| multiply_words(e, &folded(case, unit)))
    .run();
    println!("multiply on the main thread: {report}");
    report.assert_same();
}

#[test]
fn transpose() {
    // Copies only: bit for bit under both control words, NaN payloads aside.
    Diff::new(entry!(
        0x0047_68c0,
        math::transpose(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .common(0x0047_68c0)
    .allow_nan_payloads()
    .inputs(&P3)
    .setup(|e, case| {
        stand_ins(e);
        let m = transform(e, case, 0);
        e.mem.set_u32(m + 0x1c, bits(case, 2));
        vec![m, e.mem.alloc(0x24)]
    })
    .run()
    .assert_same();
}

#[test]
fn row() {
    Diff::new(entry!(0x0047_6930, math::row(Ptr<_>, u32, Ptr<_>)))
        .common(0x0047_6930)
        .allow_nan_payloads()
        .inputs(&inputs(&[&P3, &[Input::Of(&[0, 1, 2])]]))
        .setup(|e, case| {
            stand_ins(e);
            let m = transform(e, case, 0);
            e.mem.set_u32(m + 0x18, bits(case, 2));
            vec![m, case.word(3), e.mem.alloc(0xc)]
        })
        .run()
        .assert_same();
}

#[test]
fn set_columns() {
    Diff::new(entry!(
        0x0047_6980,
        math::set_columns(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .common(0x0047_6980)
    .allow_nan_payloads()
    .inputs(&P3)
    .setup(|e, case| {
        stand_ins(e);
        let a = point(e, case, 0);
        let b = block(e, 0xc, &[bits(case, 2), ONE, bits(case, 0)]);
        vec![e.mem.alloc(0x24), a, b, a]
    })
    .run()
    .assert_same();
}

#[test]
fn set_column() {
    Diff::new(entry!(0x0047_69c0, math::set_column(Ptr<_>, u32, Ptr<_>)))
        .common(0x0047_69c0)
        .allow_nan_payloads()
        .inputs(&inputs(&[&P3, &[Input::Of(&[0, 1, 2])]]))
        .setup(|e, case| {
            stand_ins(e);
            let p = point(e, case, 0);
            vec![e.mem.alloc(0x24), case.word(3), p]
        })
        .run()
        .assert_same();
}

#[test]
fn transform_new() {
    Diff::new(entry!(0x0047_6a80, math::transform_new(Ptr<_>) -> Ptr<_>))
        .common(0x0047_6a80)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            stand_ins(e);
            vec![e.mem.alloc(0x34)]
        })
        .run()
        .assert_same();
}

/// `times`' words: a point and a scale of the case's floats.
fn times_words(e: &mut Engine, case: &Case) -> Vec<u32> {
    stand_ins(e);
    let p = point(e, case, 0);
    vec![p, e.mem.alloc(0xc), bits(case, 3)]
}

#[test]
fn times() {
    // Under the other threads' control word bit for bit, every input.
    Diff::new(entry!(
        0x0045_bb20,
        math::times(Ptr<_>, Ptr<_>, f32) -> Ptr<_>
    ))
    .common(0x0045_bb20)
    .other_threads()
    .inputs(&inputs(&[&P3, &[Input::F32]]))
    .max_cases(128)
    .setup(times_words)
    .run()
    .assert_same();
    // Under the main thread's, as play has the floats ([`play`]): each product of two floats rounds as
    // the exe's while it is a normal float (below that the exe rounds to 24 bits first, then to the
    // float). Bit for bit.
    Diff::new(entry!(
        0x0045_bb20,
        math::times(Ptr<_>, Ptr<_>, f32) -> Ptr<_>
    ))
    .common(0x0045_bb20)
    .main_thread(0)
    .inputs(&inputs(&[&P3, &[Input::F32]]))
    .max_cases(128)
    .setup(|e, case| times_words(e, &folded(case, play)))
    .run()
    .assert_same();
}

/// `normalize`'s words: a point of the case's floats, by the case's word 3 as it came, or scaled by
/// 2^-14 (the ordinary cases' (x, 1, -1) then has a length below the minimum, 0.001, which zeroes it)
/// or by 2^-9 (just above it).
fn normalize_words(e: &mut Engine, case: &Case) -> Vec<u32> {
    stand_ins(e);
    let p = point(e, case, 0);
    let scale = match case.word(3) {
        1 => 2f32.powi(-14),
        2 => 2f32.powi(-9),
        _ => return vec![p],
    };
    for i in 0..3 {
        let v = f32::from_bits(e.mem.u32(p + 4 * i)) * scale;
        e.mem.set_u32(p + 4 * i, v.to_bits());
    }
    vec![p]
}

/// `normalize`'s inputs: three floats and the scale of [`normalize_words`].
fn normalize_inputs() -> Vec<Input> {
    inputs(&[&P3, &[Input::Of(&[0, 1, 2])]])
}

#[test]
fn normalize() {
    // Under the other threads' control word bit for bit, every input.
    Diff::new(entry!(0x004a_0c10, math::normalize(Ptr<_>)))
        .common(0x004a_0c10)
        .other_threads()
        .inputs(&normalize_inputs())
        .setup(normalize_words)
        .run()
        .assert_same();
    // Under the main thread's, as play has the floats ([`play`]): the inverse length and each
    // product round as the exe's (normal floats). Bit for bit.
    Diff::new(entry!(0x004a_0c10, math::normalize(Ptr<_>)))
        .common(0x004a_0c10)
        .main_thread(0)
        .inputs(&normalize_inputs())
        .setup(|e, case| normalize_words(e, &folded(case, play)))
        .run()
        .assert_same();
}

#[test]
fn box_corners() {
    // The half extents times the unit axes (exact) and the corners' sums (the pathing family's):
    // bit for bit under both control words, NaN payloads aside.
    Diff::new(entry!(0x00c3_9270, math::box_corners(Ptr<_>, Ptr<_>)))
        .common(0x00c3_9270)
        .allow_nan_payloads()
        .inputs(&inputs(&[&P3, &P3]))
        .max_cases(128)
        .setup(|e, case| {
            stand_ins(e);
            let b = e.mem.alloc(0x24);
            words(e, b + 0xc, &[bits(case, 0), bits(case, 1), bits(case, 2)]);
            words(e, b + 0x18, &[bits(case, 3), bits(case, 4), bits(case, 5)]);
            vec![b, e.mem.alloc(0x60)]
        })
        .run()
        .assert_same();
}

/// `inverse_4x4`'s words: a transform of the case's floats, its translation z the case's too, and
/// whether the inverse is the fixed one.
fn inverse_4x4_words(e: &mut Engine, case: &Case) -> Vec<u32> {
    stand_ins(e);
    let t = transform(e, case, 0);
    e.mem.set_u32(t + 0x2c, bits(case, 2));
    vec![t, case.word(3), e.mem.alloc(0x40)]
}

#[test]
fn inverse_4x4() {
    // Under the other threads' control word bit for bit, every input.
    Diff::new(entry!(0x00c4_c2d0, math::inverse_4x4(Ptr<_>, u32, Ptr<_>)))
        .common(0x00c4_c2d0)
        .other_threads()
        .inputs(&inputs(&[&P3, &[Input::Of(&[0, 1])]]))
        .setup(inverse_4x4_words)
        .run()
        .assert_same();
    // Under the main thread's, in 2^-4 to 4 ([`unit`]): the inverse's translation as
    // `invert_non_uniform`'s; each rotation entry times the inverse scale rounds as the exe's. Within
    // 4 ulps, or 2^-12 in value.
    let report = Diff::new(entry!(0x00c4_c2d0, math::inverse_4x4(Ptr<_>, u32, Ptr<_>)))
        .common(0x00c4_c2d0)
        .main_thread(4)
        .float_abs(2f32.powi(-12))
        .inputs(&inputs(&[&P3, &[Input::Of(&[0, 1])]]))
        .setup(|e, case| inverse_4x4_words(e, &folded(case, unit)))
        .run();
    println!("inverse_4x4 on the main thread: {report}");
    report.assert_same();
}

/// `havok_vector`'s words: a point of the case's floats.
fn havok_vector_words(e: &mut Engine, case: &Case) -> Vec<u32> {
    stand_ins(e);
    let p = point(e, case, 0);
    vec![e.mem.alloc(0x10), p]
}

#[test]
fn havok_vector() {
    // Under the other threads' control word bit for bit, every input.
    Diff::new(entry!(
        0x004a_3e00,
        math::havok_vector(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .common(0x004a_3e00)
    .other_threads()
    .inputs(&P3)
    .setup(havok_vector_words)
    .run()
    .assert_same();
    // Under the main thread's, as play has the floats ([`play`]): each product rounds as the exe's.
    // Bit for bit.
    Diff::new(entry!(
        0x004a_3e00,
        math::havok_vector(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .common(0x004a_3e00)
    .main_thread(0)
    .inputs(&P3)
    .setup(|e, case| havok_vector_words(e, &folded(case, play)))
    .run()
    .assert_same();
}

/// `havok_scale`'s words: the scale (at `011c582c`) and the value, the case's floats.
fn havok_scale_words(e: &mut Engine, case: &Case) -> Vec<u32> {
    stand_ins(e);
    e.mem.set_u32(0x011c_582c, bits(case, 1));
    vec![bits(case, 0)]
}

#[test]
fn havok_scale() {
    Diff::new(entry!(0x004a_3e90, math::havok_scale(f32) -> f32))
        .common(0x004a_3e90)
        .other_threads()
        .inputs(&[Input::F32, Input::F32])
        .setup(havok_scale_words)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_3e90, math::havok_scale(f32) -> f32))
        .common(0x004a_3e90)
        .main_thread(0)
        .inputs(&[Input::F32, Input::F32])
        .setup(havok_scale_words)
        .run()
        .assert_same();
}

#[test]
fn lane() {
    Diff::new(entry!(0x0056_0d30, math::lane(Ptr<_>, u32) -> Ptr<_>))
        .common(0x0056_0d30)
        .inputs(&[Input::Word, Input::Word])
        .run()
        .assert_same();
}

#[test]
fn copy_16() {
    Diff::new(entry!(0x004a_3c90, math::copy_16(Ptr<_>, Ptr<_>) -> Ptr<_>))
        .common(0x004a_3c90)
        .inputs(&[Input::F32, Input::Word])
        .setup(|e, case| {
            let s = block(e, 0x10, &[bits(case, 0), case.word(1), 0xffff_ffff, 7]);
            vec![e.mem.alloc(0x10), s]
        })
        .run()
        .assert_same();
}

#[test]
fn point2_new() {
    Diff::new(entry!(
        0x0045_2dc0,
        math::point2_new(Ptr<_>, f32, f32) -> Ptr<_>
    ))
    .common(0x0045_2dc0)
    .allow_nan_payloads()
    .inputs(&[Input::F32, Input::F32])
    .setup(|e, case| vec![e.mem.alloc(8), bits(case, 0), bits(case, 1)])
    .run()
    .assert_same();
}

#[test]
fn points_close() {
    // A difference of two floats rounds as the exe's under both control words (one that falls below
    // the normal range is exact): bit for bit under both, NaN payloads aside.
    Diff::new(entry!(
        0x0049_e2f0,
        math::points_close(Ptr<_>, Ptr<_>, f32) -> bool
    ))
    .common(0x0049_e2f0)
    .allow_nan_payloads()
    .inputs(&inputs(&[&P3, &[Input::F32, Input::F32Swept(HALF)]]))
    .max_cases(128)
    .setup(|e, case| {
        stand_ins(e);
        let a = point(e, case, 0);
        let b = block(e, 0xc, &[bits(case, 3), bits(case, 1), MINUS_ONE]);
        vec![a, b, bits(case, 4)]
    })
    .run()
    .assert_same();
}

#[test]
fn floats_close() {
    // As `points_close`: bit for bit under both control words, NaN payloads aside.
    Diff::new(entry!(0x0049_e390, math::floats_close(f32, f32, f32) -> bool))
        .common(0x0049_e390)
        .allow_nan_payloads()
        .inputs(&[Input::F32, Input::F32Swept(ONE), Input::F32])
        .max_cases(128)
        .setup(|e, case| {
            stand_ins(e);
            vec![bits(case, 0), bits(case, 1), bits(case, 2)]
        })
        .run()
        .assert_same();
}

// ---- The scene graph ----

#[test]
fn first_controller() {
    Diff::new(entry!(
        0x0043_b230,
        scene::first_controller(Ptr<_>) -> Ptr<_>
    ))
    .common(0x0043_b230)
    .inputs(&[Input::Word])
    .setup(|e, case| vec![block(e, 0x40, &[0, 0, 0, case.word(0)])])
    .run()
    .assert_same();
}

#[test]
fn next_controller() {
    Diff::new(entry!(0x004a_8a90, scene::next_controller(Ptr<_>) -> u32))
        .common(0x004a_8a90)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let c = e.mem.alloc(0x40);
            e.mem.set_u32(c + 0x30, case.word(0));
            vec![c]
        })
        .run()
        .assert_same();
}

/// Flags for the controller and child tests: with and without 0x40000, bits 0 to 4, 0xd and 0x13.
const NODE_FLAGS: &[u32] = &[
    0x0004_0000,
    0,
    0x0008_0004,
    0x0008_2005,
    0x0004_001f,
    0x0008_0002,
];

#[test]
fn update_object_controllers() {
    Diff::new(entry!(
        0x004e_ff50,
        scene::update_object_controllers(Ptr<_>, Ptr<_>, u8)
    ))
    .common(0x004e_ff50)
    .inputs(&[Input::Of(NODE_FLAGS), Input::Flag])
    .setup(|e, case| {
        stand_ins(e);
        let n = node(e, case.word(0), 0, ONE);
        let d = block(e, 8, &[ONE, 0]);
        vec![n, d, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn has_property_controllers() {
    Diff::new(entry!(
        0x004f_0000,
        scene::has_property_controllers(Ptr<_>) -> bool
    ))
    .common(0x004f_0000)
    .inputs(&[Input::Of(NODE_FLAGS)])
    .setup(|e, case| {
        let n = block(e, 0x40, &[0; 16]);
        e.mem.set_u32(n + 0x30, case.word(0));
        vec![n]
    })
    .run()
    .assert_same();
}

#[test]
fn child_count() {
    Diff::new(entry!(0x0043_b480, scene::child_count(Ptr<_>) -> u16))
        .common(0x0043_b480)
        .inputs(&[Input::Of(&[0, 1, 3, 0xffff])])
        .setup(|e, case| {
            stand_ins(e);
            let n = node(e, 0, 0, ONE);
            e.mem.set_u16(n + 0xa6, case.word(0) as u16);
            vec![n]
        })
        .run()
        .assert_same();
}

#[test]
fn child() {
    Diff::new(entry!(0x0043_b4a0, scene::child(Ptr<_>, u32) -> Ptr<_>))
        .common(0x0043_b4a0)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            stand_ins(e);
            vec![node(e, 0, 3, ONE), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn array_size() {
    Diff::new(entry!(0x0065_8930, scene::array_size(Ptr<_>) -> u16))
        .common(0x0065_8930)
        .inputs(&[Input::Word])
        .setup(|e, case| vec![block(e, 0x10, &[0, 0, case.word(0) << 16])])
        .run()
        .assert_same();
}

/// The children and radius inputs of the downward passes.
const PASS: [Input; 4] = [
    Input::Of(NODE_FLAGS),
    Input::Of(&[3, 0, 1, 4]),
    Input::Of(&[ONE, 0, 0x7fc0_0000, 0x8000_0000]),
    Input::Of(&[0x0001, 0, 0x0100, 0x0101]),
];

#[test]
fn update_downward() {
    Diff::new(entry!(
        0x00a5_dd70,
        scene::update_downward(Ptr<_>, u32, u32)
    ))
    .common(0x00a5_dd70)
    .inputs(&inputs(&[&PASS, &[Input::Of(&[0, 1, 6])]]))
    .setup(|e, case| {
        stand_ins(e);
        let n = node(e, case.word(0), case.word(1), case.word(2));
        vec![n, data(e, case, 3), case.word(4)]
    })
    .run()
    .assert_same();
}

/// `update_downward` with the node's slot 0xb8 holding the typed `UpdateWorldData` (`00a68c60`) and each child's
/// slot 0xa4 holding the typed `UpdateDownwardPass` (`00a5dd70`): both calls made direct (the plain test has
/// stand-ins there).
#[test]
fn update_downward_typed_slots() {
    Diff::new(entry!(
        0x00a5_dd70,
        scene::update_downward(Ptr<_>, u32, u32)
    ))
    .common(0x00a5_dd70)
    .inputs(&inputs(&[&PASS, &[Input::Of(&[0, 1, 6])]]))
    .setup(|e, case| {
        stand_ins(e);
        let n = node(e, case.word(0), case.word(1), case.word(2));
        let vt = e.mem.u32(n);
        e.mem.set_u32(vt + 0xb8, 0x00a6_8c60);
        let base = e.mem.u32(n + 0xa0);
        for i in 0..case.word(1) {
            let child = e.mem.u32(base + 4 * i);
            if child != 0 {
                let vt = e.mem.u32(child);
                e.mem.set_u32(vt + 0xa4, 0x00a5_dd70);
                e.mem.set_u32(vt + 0xb8, 0x00a6_8c60);
            }
        }
        vec![n, data(e, case, 3), case.word(4)]
    })
    .run()
    .assert_same();
}

#[test]
fn update_selected_downward() {
    Diff::new(entry!(
        0x00a5_ded0,
        scene::update_selected_downward(Ptr<_>, u32, u32)
    ))
    .common(0x00a5_ded0)
    .inputs(&inputs(&[&PASS, &[Input::Of(&[0, 1, 6])]]))
    .setup(|e, case| {
        stand_ins(e);
        let n = node(e, case.word(0) | 8, case.word(1), case.word(2));
        vec![n, data(e, case, 3), case.word(4)]
    })
    .run()
    .assert_same();
}

#[test]
fn update_transform_and_bounds() {
    Diff::new(entry!(
        0x00a5_e0b0,
        scene::update_transform_and_bounds(Ptr<_>, u32)
    ))
    .common(0x00a5_e0b0)
    .inputs(&PASS)
    .setup(|e, case| {
        stand_ins(e);
        let n = node(e, case.word(0), case.word(1), case.word(2));
        vec![n, data(e, case, 3)]
    })
    .run()
    .assert_same();
}

/// A renderer: mode at +0x200, immediate flag at +0x208.
fn renderer(e: &mut Engine, case: &Case) -> u32 {
    let r = object(e, 0x210);
    e.mem.set_u32(r + 0x200, case.word(0));
    e.mem.set_u32(r + 0x208, case.word(1));
    r
}

#[test]
fn geometry_render_immediate() {
    Diff::new(entry!(
        0x00a8_0610,
        scene::geometry_render_immediate(Ptr<_>, Ptr<_>)
    ))
    .common(0x00a8_0610)
    .inputs(&[Input::Of(&[1, 2, 0]), Input::Flag])
    .setup(|e, case| {
        stand_ins(e);
        let n = node(e, 0, 0, ONE);
        vec![n, renderer(e, case)]
    })
    .run()
    .assert_same();
}

#[test]
fn tri_strips_render_immediate() {
    Diff::new(entry!(
        0x00a7_1d70,
        scene::tri_strips_render_immediate(Ptr<_>, Ptr<_>)
    ))
    .common(0x00a7_1d70)
    .inputs(&[Input::Of(&[1, 2, 0, 3]), Input::Of(&[1, 0, 0x101])])
    .setup(|e, case| {
        stand_ins(e);
        let n = node(e, 0, 0, ONE);
        vec![n, renderer(e, case)]
    })
    .run()
    .assert_same();
}

#[test]
fn reference_3d() {
    Diff::new(entry!(0x0043_fcd0, scene::reference_3d(Ptr<_>) -> Ptr<_>))
        .common(0x0043_fcd0)
        .inputs(&[Input::Of(&[1, 0, 2])])
        .setup(|e, case| {
            let r = e.mem.alloc(0x70);
            if case.word(0) == 1 {
                let loaded = block(e, 0x18, &[0, 0, 0, 0, 0, 0x0abc_0000]);
                e.mem.set_u32(r + 0x64, loaded);
            }
            let tls = e.tls();
            e.mem.set_u32(tls + 0x260, 0x0def_0000);
            if case.word(0) == 2 {
                e.mem.set_u32(tls + 0x264, r);
            }
            vec![r]
        })
        .run()
        .assert_same();
}

/// A model handle: a holder whose entry (+8) holds its value at +0x10, the value's node at +0x1c.
fn handle(e: &mut Engine, case: &Case) -> u32 {
    let entry = block(e, 0x80, &[0; 32]);
    e.mem.set_u32(entry + 0x2c, 0x0aaa_0000);
    block(e, 0x10, &[0, 0, if case.word(0) == 0 { 0 } else { entry }])
}

#[test]
fn loaded_3d() {
    Diff::new(entry!(
        0x0043_b4f0,
        scene::loaded_3d(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .common(0x0043_b4f0)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let h = handle(e, case);
        vec![h, e.mem.alloc(4)]
    })
    .run()
    .assert_same();
}

#[test]
fn handle_3d() {
    Diff::new(entry!(0x0043_b540, scene::handle_3d(Ptr<_>) -> u32))
        .common(0x0043_b540)
        .inputs(&[Input::Word])
        .setup(|e, case| vec![block(e, 0x20, &[0, 0, 0, 0, 0, 0, 0, case.word(0)])])
        .run()
        .assert_same();
}

#[test]
fn loaded_handle() {
    Diff::new(entry!(0x0043_b560, scene::loaded_handle(Ptr<_>) -> u32))
        .common(0x0043_b560)
        .inputs(&[Input::Flag])
        .setup(|e, case| vec![handle(e, case)])
        .run()
        .assert_same();
}

#[test]
fn lock_loaded() {
    Diff::new(entry!(0x0043_b5b0, scene::lock_loaded(Ptr<_>)))
        .common(0x0043_b5b0)
        .inputs(&[Input::Word])
        .run()
        .assert_same();
}

#[test]
fn loaded_lock() {
    Diff::new(entry!(0x0043_b5d0, scene::loaded_lock(Ptr<_>) -> Ptr<_>))
        .common(0x0043_b5d0)
        .inputs(&[Input::Word])
        .run()
        .assert_same();
}

#[test]
fn unlock_loaded() {
    Diff::new(entry!(0x0043_b5f0, scene::unlock_loaded(Ptr<_>)))
        .common(0x0043_b5f0)
        .inputs(&[Input::Word])
        .run()
        .assert_same();
}

/// An object whose RTTI chain (slot 8, its word at +0x40) holds `rtti` or not, with a collision
/// object at +0x1c of the same kind.
fn kinded(e: &mut Engine, case: &Case, i: usize) -> u32 {
    let base = block(e, 8, &[0, if case.word(i) == 1 { RTTI } else { 0 }]);
    let own = block(e, 8, &[0, base]);
    let o = object(e, 0x48);
    e.mem
        .set_u32(o + 0x40, if case.word(i) == 2 { RTTI } else { own });
    o
}

#[test]
fn collision_object() {
    Diff::new(entry!(
        0x0043_b610,
        scene::collision_object(Ptr<_>) -> Ptr<_>
    ))
    .common(0x0043_b610)
    .inputs(&[Input::Of(&[1, 0, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        let o = e.mem.alloc(0x20);
        let c = if case.word(0) == 3 {
            0
        } else {
            kinded(e, case, 0)
        };
        e.mem.set_u32(o + 0x1c, c);
        vec![o]
    })
    .run()
    .assert_same();
}

#[test]
fn collision_word() {
    Diff::new(entry!(0x0068_38b0, scene::collision_word(Ptr<_>) -> u32))
        .common(0x0068_38b0)
        .inputs(&[Input::Word])
        .setup(|e, case| vec![block(e, 0x20, &[0, 0, 0, 0, 0, 0, 0, case.word(0)])])
        .run()
        .assert_same();
}

#[test]
fn cast_if() {
    Diff::new(entry!(0x0065_3270, scene::cast_if(u32, u32) -> u32))
        .common(0x0065_3270)
        .inputs(&[Input::Of(&[1, 0, 2, 3])])
        .setup(|e, case| {
            stand_ins(e);
            let o = if case.word(0) == 3 {
                0
            } else {
                kinded(e, case, 0)
            };
            vec![RTTI, o]
        })
        .run()
        .assert_same();
}

#[test]
fn cast() {
    Diff::new(entry!(0x0065_3290, scene::cast(Ptr<_>, u32) -> Ptr<_>))
        .common(0x0065_3290)
        .inputs(&[Input::Of(&[1, 0, 2])])
        .setup(|e, case| {
            stand_ins(e);
            vec![kinded(e, case, 0), RTTI]
        })
        .run()
        .assert_same();
}

#[test]
fn is_kind_of() {
    Diff::new(entry!(0x0065_32c0, scene::is_kind_of(Ptr<_>, u32) -> bool))
        .common(0x0065_32c0)
        .inputs(&[Input::Of(&[1, 0, 2])])
        .setup(|e, case| {
            stand_ins(e);
            vec![kinded(e, case, 0), RTTI]
        })
        .run()
        .assert_same();
}

#[test]
fn esize_of_children() {
    Diff::new(entry!(0x0045_3470, scene::esize_of_children(Ptr<_>) -> u32))
        .common(0x0045_3470)
        .inputs(&[Input::Of(&[0, 1, 3, 4])])
        .setup(|e, case| {
            stand_ins(e);
            vec![node(e, 0, case.word(0), ONE)]
        })
        .run()
        .assert_same();
}

#[test]
fn esize() {
    Diff::new(entry!(0x0099_38b0, scene::esize(Ptr<_>) -> u16))
        .common(0x0099_38b0)
        .inputs(&[Input::Word])
        .setup(|e, case| vec![block(e, 0x10, &[0, 0, 0, case.word(0)])])
        .run()
        .assert_same();
}

/// A camera at a given stamp; the frustum kept for it or another.
fn camera(e: &mut Engine, case: &Case) -> u32 {
    let c = block(e, 0x10, &[0, case.f32(0).to_bits()]);
    let owner = 0x011f_6394;
    e.mem.set_u32(owner + 0x14, 5);
    e.mem.set_u32(0x011c_6394, case.word(1));
    if case.word(1) & 1 != 0 {
        e.mem
            .set_u32(0x011c_632c, if case.word(2) == 0 { c } else { 0x1234 });
        e.mem.set_u32(0x0118_90e0, case.word(2) & 5);
        for i in 0..6u32 {
            words(e, 0x011c_6330 + 16 * i, &[ONE, 0, 0, MINUS_ONE]);
        }
    }
    c
}

/// A bound from case floats: centre x and radius.
fn bound(e: &mut Engine, case: &Case) -> u32 {
    block(e, 0x10, &[bits(case, 3), ONE, HALF, bits(case, 4)])
}

/// The frustum inputs: the camera's constant, the guard, the stamp, the bound's x and radius.
const FRUSTUM: [Input; 5] = [
    Input::F32Swept(0xc120_0000),
    Input::Of(&[1, 0]),
    Input::Of(&[0, 5, 1]),
    Input::F32,
    Input::F32Swept(TWO),
];

#[test]
fn in_frustum() {
    Diff::new(entry!(
        0x004b_5ff0,
        scene::in_frustum(Ptr<_>, Ptr<_>) -> bool
    ))
    .common(0x004b_5ff0)
    .inputs(&inputs(&[&FRUSTUM, &[Input::Flag]]))
    .setup(|e, case| {
        stand_ins(e);
        let c = if case.word(5) == 1 {
            camera(e, case)
        } else {
            0
        };
        vec![bound(e, case), c]
    })
    .run()
    .assert_same();
}

#[test]
fn bound_in_frustum() {
    Diff::new(entry!(
        0x004b_5fc0,
        scene::bound_in_frustum(Ptr<_>, Ptr<_>) -> bool
    ))
    .common(0x004b_5fc0)
    .inputs(&inputs(&[&FRUSTUM, &[Input::Flag]]))
    .setup(|e, case| {
        stand_ins(e);
        let o = if case.word(5) == 1 {
            let n = node(e, 0, 0, ONE);
            let b = bound(e, case);
            e.mem.set_u32(n + 0x20, b);
            n
        } else {
            0
        };
        vec![o, camera(e, case)]
    })
    .run()
    .assert_same();
}

#[test]
fn plane() {
    Diff::new(entry!(0x004b_4cf0, scene::plane(Ptr<_>, u32) -> Ptr<_>))
        .common(0x004b_4cf0)
        .inputs(&[Input::Word, Input::Word])
        .run()
        .assert_same();
}

#[test]
fn word_8() {
    Diff::new(entry!(0x0062_0b80, scene::word_8(u32) -> u32))
        .common(0x0062_0b80)
        .inputs(&[Input::Word])
        .setup(|e, case| vec![block(e, 0xc, &[0, 0, case.word(0)])])
        .run()
        .assert_same();
}

#[test]
fn character_proxy() {
    Diff::new(entry!(0x004a_e750, scene::character_proxy(Ptr<_>) -> u32))
        .common(0x004a_e750)
        .inputs(&[Input::Word, Input::Flag])
        .setup(|e, case| {
            let o = block(e, 0xc, &[0, 0, case.word(0)]);
            vec![if case.word(1) == 1 { o } else { 0 }]
        })
        .run()
        .assert_same();
}

#[test]
fn body_vector() {
    Diff::new(entry!(0x0056_0e10, scene::body_vector(Ptr<_>) -> Ptr<_>))
        .common(0x0056_0e10)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            stand_ins(e);
            let entity = e.mem.alloc(0x200);
            vec![block(
                e,
                0xc,
                &[0, 0, if case.word(0) == 1 { entity } else { 0 }],
            )]
        })
        .run()
        .assert_same();
}

#[test]
fn body_vector_of() {
    Diff::new(entry!(0x0056_0e50, scene::body_vector_of(Ptr<_>) -> Ptr<_>))
        .common(0x0056_0e50)
        .inputs(&[Input::Word])
        .run()
        .assert_same();
}

#[test]
fn part_e0() {
    Diff::new(entry!(0x009d_9f40, scene::part_e0(Ptr<_>) -> Ptr<_>))
        .common(0x009d_9f40)
        .inputs(&[Input::Word])
        .run()
        .assert_same();
}

// ---- References, locks, lists and getters ----

#[test]
fn increment() {
    Diff::new(entry!(0x0040_b460, refs::increment(Ptr<_>) -> i32))
        .common(0x0040_b460)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            vec![block(e, 4, &[case.word(0)])]
        })
        .run()
        .assert_same();
}

#[test]
fn decrement() {
    Diff::new(entry!(0x0040_19a0, refs::decrement(Ptr<_>) -> i32))
        .common(0x0040_19a0)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            vec![block(e, 4, &[case.word(0)])]
        })
        .run()
        .assert_same();
}

#[test]
fn add_reference() {
    Diff::new(entry!(0x0040_f6e0, refs::add_reference(Ptr<_>)))
        .common(0x0040_f6e0)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            let o = object(e, 8);
            e.mem.set_u32(o + 4, case.word(0));
            vec![o]
        })
        .run()
        .assert_same();
}

#[test]
fn release() {
    Diff::new(entry!(0x0040_1970, refs::release(Ptr<_>)))
        .common(0x0040_1970)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            let o = object(e, 8);
            e.mem.set_u32(o + 4, case.word(0));
            vec![o]
        })
        .run()
        .assert_same();
}

#[test]
fn release_held() {
    Diff::new(entry!(0x0045_cec0, refs::release_held(Ptr<_>)))
        .common(0x0045_cec0)
        .inputs(&[Input::Of(&[1, 2, 0])])
        .setup(|e, case| {
            stand_ins(e);
            let o = object(e, 8);
            e.mem.set_u32(o + 4, case.word(0));
            vec![block(e, 4, &[if case.word(0) == 0 { 0 } else { o }])]
        })
        .run()
        .assert_same();
}

#[test]
fn ref_object_new() {
    Diff::new(entry!(0x0049_68b0, refs::ref_object_new(Ptr<_>) -> Ptr<_>))
        .common(0x0049_68b0)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            e.mem.set_u32(0x011f_4400, case.word(0));
            vec![block(e, 8, &[0xdead, 0xbeef])]
        })
        .run()
        .assert_same();
}

#[test]
fn ref_object_drop() {
    Diff::new(entry!(0x0049_6910, refs::ref_object_drop(Ptr<_>)))
        .common(0x0049_6910)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            e.mem.set_u32(0x011f_4400, case.word(0));
            vec![block(e, 8, &[0xdead, 0xbeef])]
        })
        .run()
        .assert_same();
}

#[test]
fn current_thread() {
    Diff::new(entry!(0x0040_fc90, refs::current_thread() -> u32))
        .common(0x0040_fc90)
        .inputs(&[])
        .setup(|e, _| {
            stand_ins(e);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn compare_exchange() {
    Diff::new(entry!(
        0x0043_b460,
        refs::compare_exchange(Ptr<_>, i32, i32) -> i32
    ))
    .common(0x0043_b460)
    .inputs(&[Input::Of(&[0, 5]), Input::Of(&[0, 5]), Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        vec![block(e, 4, &[case.word(0)]), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn lock() {
    Diff::new(entry!(0x0040_fbf0, refs::lock(Ptr<_>, u32)))
        .common(0x0040_fbf0)
        .inputs(&[Input::Of(&[0x1234, 0, 0x99]), Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            let l = block(e, 8, &[case.word(0), case.word(1)]);
            // `Sleep` lets the other owner go at once (the long wait: `lock_sleeps_a_millisecond_after_ten_thousand_tries`).
            e.mem.set_u32(LOG + 0x3ff0, l);
            vec![l, 0]
        })
        .run()
        .assert_same();
}

#[test]
fn unlock() {
    Diff::new(entry!(0x0040_fba0, refs::unlock(Ptr<_>)))
        .common(0x0040_fba0)
        .inputs(&[Input::Word])
        .setup(|e, case| vec![block(e, 8, &[0x1234, case.word(0)])])
        .run()
        .assert_same();
}

#[test]
fn nothing_2() {
    Diff::new(entry!(0x0045_34f0, refs::nothing_2(u32, u32)))
        .common(0x0045_34f0)
        .inputs(&[Input::Word, Input::Word])
        .run()
        .assert_same();
}

#[test]
fn nothing_1() {
    Diff::new(entry!(0x0048_3710, refs::nothing_1(u32)))
        .common(0x0048_3710)
        .inputs(&[Input::Word])
        .run()
        .assert_same();
}

#[test]
fn at_10() {
    Diff::new(entry!(0x0046_0140, refs::at_10(Ptr<_>) -> Ptr<_>))
        .common(0x0046_0140)
        .inputs(&[Input::Word])
        .run()
        .assert_same();
}

#[test]
fn store_word() {
    Diff::new(entry!(0x008c_71b0, refs::store_word(Ptr<_>, u32) -> Ptr<_>))
        .common(0x008c_71b0)
        .inputs(&[Input::Word])
        .setup(|e, case| vec![e.mem.alloc(4), case.word(0)])
        .run()
        .assert_same();
}

/// A list of three entries whose first words are 7, `form` and 9 (the middle one null when `hole`),
/// each with a word at +4 and +8.
fn entries(e: &mut Engine, form: u32, hole: bool) -> u32 {
    let a = block(e, 0xc, &[7, 0xffff_fffe, 0x70]);
    let b = block(e, 0xc, &[form, 3, 0x80]);
    let c = block(e, 0xc, &[9, 0, 0x90]);
    list(e, &[a, if hole { 0 } else { b }, c])
}

#[test]
fn reaction() {
    Diff::new(entry!(0x0048_c1b0, refs::reaction(Ptr<_>, u32) -> u32))
        .common(0x0048_c1b0)
        .inputs(&[Input::Of(&[0x55, 0, 9, 0x66]), Input::Flag])
        .setup(|e, case| {
            stand_ins(e);
            let l = entries(e, 0x55, case.word(1) == 0);
            vec![block(e, 0x14, &[0, 0, 0, 0, l]), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn detection_state() {
    Diff::new(entry!(
        0x008f_6650,
        refs::detection_state(Ptr<_>, u32, i32) -> Ptr<_>
    ))
    .common(0x008f_6650)
    .inputs(&[
        Input::Of(&[0x55, 7, 9, 0x66]),
        Input::Of(&[0, 1]),
        Input::Flag,
    ])
    .setup(|e, case| {
        stand_ins(e);
        let p = e.mem.alloc(0x264);
        let l = entries(e, 0x55, case.word(2) == 0);
        let m = entries(e, 0x66, false);
        e.mem.set_u32(p + 0x25c, l);
        e.mem.set_u32(p + 0x260, m);
        vec![p, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn array_item() {
    Diff::new(entry!(0x0096_8670, refs::array_item(Ptr<_>, u32) -> u32))
        .common(0x0096_8670)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let data = block(e, 0xc, &[0x11, 0x22, 0x33]);
            vec![block(e, 0x10, &[0, data, 3, 3]), case.word(0)]
        })
        .run()
        .assert_same();
}

/// Inventory changes: their list of entries (one for `0x55` with a count and extra lists whose
/// references have ids), their reference with a container whose count depends on the form.
fn inventory(e: &mut Engine, case: &Case) -> u32 {
    let reference = block(e, 0x10, &[0, 0, 0, 0x4242]);
    let other = block(e, 0x10, &[0, 0, 0, 0x4343]);
    let x1 = block(e, 0xc, &[0, 0, other]);
    let x2 = block(e, 0xc, &[0, 0, reference]);
    let x0 = block(e, 0xc, &[0, 0, 0]);
    let extras = list(e, &[x0, x1, 0, x2]);
    let entry = block(e, 0xc, &[extras, case.word(1), 0x55]);
    let first = block(e, 0xc, &[0, 2, 0x66]);
    let changes = list(e, &[first, 0, entry]);
    let container = block(e, 4, &[case.word(2)]);
    let owner = block(e, 0x24, &[0; 9]);
    e.mem.set_u32(owner + 0x20, container);
    block(
        e,
        0x14,
        &[changes, if case.word(3) == 1 { owner } else { 0 }],
    )
}

const INVENTORY: [Input; 4] = [
    Input::Of(&[0x55, 0x66, 0x77]),
    Input::Of(&[0, 3, 0xffff_fffe]),
    Input::Of(&[0, 0x55, 0xffff_ffaa]),
    Input::Flag,
];

#[test]
fn item_count() {
    Diff::new(entry!(0x004c_8f30, refs::item_count(Ptr<_>, u32) -> i32))
        .common(0x004c_8f30)
        .inputs(&INVENTORY)
        .setup(|e, case| {
            stand_ins(e);
            vec![inventory(e, case), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn container_of() {
    Diff::new(entry!(0x004b_ffb0, refs::container_of(Ptr<_>) -> u32))
        .common(0x004b_ffb0)
        .inputs(&INVENTORY)
        .setup(|e, case| {
            stand_ins(e);
            vec![inventory(e, case)]
        })
        .run()
        .assert_same();
}

#[test]
fn entry_for() {
    Diff::new(entry!(
        0x004b_fba0,
        refs::entry_for(Ptr<_>, u32, u32, u32) -> u32
    ))
    .common(0x004b_fba0)
    .inputs(&inputs(&[
        &INVENTORY,
        &[Input::Of(&[0, 0x4242, 0x4343, 0x9999])],
    ]))
    .setup(|e, case| {
        stand_ins(e);
        vec![inventory(e, case), case.word(0), 1, case.word(4)]
    })
    .run()
    .assert_same();
}

/// An actor: the flag at +0x14d, the water height (+0x150) and its height (+0x154), its position,
/// its cell (+0x40) and whether the cell has water.
fn actor(e: &mut Engine, case: &Case) -> u32 {
    let a = object(e, 0x160);
    e.mem.set_u8(a + 0x14d, case.word(0) as u8);
    e.mem.set_u32(a + 0x150, bits(case, 1));
    e.mem.set_u32(a + 0x154, bits(case, 2));
    words(e, a + 0x30, &[ONE, TWO, bits(case, 3)]);
    // The cell's flag byte at +0x24: the water bit (2) only for word 1; the other bits
    // are set too (0xfd without water), so only the water bit may count.
    let cell = e.mem.alloc(0x28);
    e.mem
        .set_u8(cell + 0x24, if case.word(4) == 1 { 0x03 } else { 0xfd });
    e.mem
        .set_u32(a + 0x40, if case.word(4) == 2 { 0 } else { cell });
    e.mem.set_u32(a + 0x108, case.word(5));
    e.mem.set_u32(0x011d_f880, case.word(6));
    a
}

const ACTOR: [Input; 7] = [
    Input::Of(&[1, 0, 0x100]),
    Input::F32,
    Input::F32Swept(0x42c8_0000),
    Input::F32Swept(0x4248_0000),
    Input::Of(&[1, 0, 2]),
    Input::Of(&[2, 1, 6, 0]),
    Input::Of(&[0, 3, 4, 0xffff_ffff]),
];

/// `location_on_reference`'s words: an actor of the case's floats.
fn location_words(e: &mut Engine, case: &Case) -> Vec<u32> {
    stand_ins(e);
    vec![actor(e, case)]
}

#[test]
fn location_on_reference() {
    // Under the other threads' control word bit for bit, every input.
    Diff::new(entry!(
        0x008a_e4c0,
        refs::location_on_reference(Ptr<_>) -> u32
    ))
    .common(0x008a_e4c0)
    .other_threads()
    .inputs(&ACTOR)
    .max_cases(128)
    .setup(location_words)
    .run()
    .assert_same();
    // Under the main thread's, as play has the floats ([`play`]): the ceiling and the rise are a
    // `double` step rounded to a float, which native code rounds twice (to 53 bits, then to 24) where
    // the exe rounds once: one ulp where the first rounding lands exactly halfway; the raised height
    // is the exe's from those. Within 1 ulp.
    let report = Diff::new(entry!(
        0x008a_e4c0,
        refs::location_on_reference(Ptr<_>) -> u32
    ))
    .common(0x008a_e4c0)
    .main_thread(1)
    .inputs(&ACTOR)
    .max_cases(128)
    .setup(|e, case| location_words(e, &folded(case, play)))
    .run();
    println!("location_on_reference on the main thread: {report}");
    report.assert_same();
}

#[test]
fn position() {
    Diff::new(entry!(0x0043_6aa0, refs::position(Ptr<_>) -> Ptr<_>))
        .common(0x0043_6aa0)
        .inputs(&[Input::Word])
        .run()
        .assert_same();
}

#[test]
fn byte_14d() {
    Diff::new(entry!(0x005a_2030, refs::byte_14d(Ptr<_>) -> u8))
        .common(0x005a_2030)
        .inputs(&ACTOR)
        .max_cases(16)
        .setup(|e, case| {
            stand_ins(e);
            vec![actor(e, case)]
        })
        .run()
        .assert_same();
}

#[test]
fn in_state() {
    Diff::new(entry!(0x0088_44f0, refs::in_state(Ptr<_>, bool) -> bool))
        .common(0x0088_44f0)
        .inputs(&inputs(&[&ACTOR, &[Input::Flag]]))
        .max_cases(32)
        .setup(|e, case| {
            stand_ins(e);
            vec![actor(e, case), case.word(7)]
        })
        .run()
        .assert_same();
}

#[test]
fn word_108() {
    Diff::new(entry!(0x004f_8960, refs::word_108(Ptr<_>) -> u32))
        .common(0x004f_8960)
        .inputs(&ACTOR)
        .max_cases(16)
        .setup(|e, case| {
            stand_ins(e);
            vec![actor(e, case)]
        })
        .run()
        .assert_same();
}

#[test]
fn compute_last_time_processed() {
    Diff::new(entry!(
        0x0090_7650,
        refs::compute_last_time_processed(Ptr<_>)
    ))
    .common(0x0090_7650)
    .allow_nan_payloads()
    .inputs(&[Input::F32, Input::Of(&[0x7f, 0x80, 0xff, 1])])
    .setup(|e, case| {
        stand_ins(e);
        e.mem.set_u32(0x011e_0358, bits(case, 0));
        e.mem.set_u8(0x011e_0360, case.word(1) as u8);
        vec![e.mem.alloc(0x28)]
    })
    .run()
    .assert_same();
}

#[test]
fn set_hour() {
    Diff::new(entry!(0x0069_3d50, refs::set_hour(Ptr<_>, f32)))
        .common(0x0069_3d50)
        .allow_nan_payloads()
        .inputs(&[Input::F32])
        .setup(|e, case| vec![e.mem.alloc(0x28), bits(case, 0)])
        .run()
        .assert_same();
}

#[test]
fn set_date() {
    Diff::new(entry!(0x0070_37c0, refs::set_date(Ptr<_>, u32)))
        .common(0x0070_37c0)
        .inputs(&[Input::Word])
        .setup(|e, case| vec![e.mem.alloc(0x28), case.word(0)])
        .run()
        .assert_same();
}

#[test]
fn compass_order() {
    Diff::new(entry!(
        0x0077_b300,
        refs::compass_order(Ptr<_>, Ptr<_>) -> i32
    ))
    .common(0x0077_b300)
    .inputs(&inputs(&[&P3, &[Input::F32, Input::Of(&[1, 0, 2, 3])]]))
    .max_cases(128)
    .setup(|e, case| {
        stand_ins(e);
        let actor_at = |e: &mut Engine, p: [u32; 3]| {
            let a = object(e, 0x40);
            words(e, a + 0x30, &p);
            a
        };
        let player = actor_at(e, [0, 0, 0]);
        e.mem.set_u32(0x011d_ea3c, player);
        let first = actor_at(e, [bits(case, 0), bits(case, 1), bits(case, 2)]);
        let second = actor_at(e, [bits(case, 3), bits(case, 1), MINUS_ONE]);
        let s1 = block(e, 4, &[if case.word(4) == 2 { 0 } else { first }]);
        let s2 = block(e, 4, &[second]);
        match case.word(4) {
            0 => vec![0, s2],
            3 => vec![s1, 0],
            _ => vec![s1, s2],
        }
    })
    .run()
    .assert_same();
}

#[test]
fn object_factor() {
    Diff::new(entry!(0x0086_a050, refs::object_factor(u32) -> f64))
        .common(0x0086_a050)
        .inputs(&[Input::Of(&[1, 0, 2])])
        .setup(|e, case| {
            stand_ins(e);
            let o = object(e, 0x48);
            e.mem.set_u32(o + 0x44, case.word(0));
            let s = e.mem.alloc(0xd0);
            e.mem
                .set_u32(s + 0xcc, if case.word(0) == 2 { 0 } else { o });
            vec![s]
        })
        .run()
        .assert_same();
}

#[test]
fn word_cc() {
    Diff::new(entry!(0x009a_d610, refs::word_cc(Ptr<_>) -> Ptr<_>))
        .common(0x009a_d610)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let s = e.mem.alloc(0xd0);
            e.mem.set_u32(s + 0xcc, case.word(0));
            vec![s]
        })
        .run()
        .assert_same();
}

#[test]
fn array_clear() {
    Diff::new(entry!(0x0084_54f0, refs::array_clear(Ptr<_>, u8)))
        .common(0x0084_54f0)
        .inputs(&[Input::Of(&[0x40, 0]), Input::Of(&[1, 0, 0x100])])
        .setup(|e, case| {
            stand_ins(e);
            vec![
                block(e, 0x10, &[0x0106_b1a4, case.word(0), 3, 8]),
                case.word(1),
            ]
        })
        .run()
        .assert_same();
}

#[test]
fn order_array_new() {
    Diff::new(entry!(0x0069_aee0, refs::order_array_new(Ptr<_>) -> Ptr<_>))
        .common(0x0069_aee0)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            stand_ins(e);
            vec![e.mem.alloc(0x10)]
        })
        .run()
        .assert_same();
}

#[test]
fn info_array_drop() {
    Diff::new(entry!(0x0069_af10, refs::info_array_drop(Ptr<_>) -> Ptr<_>))
        .common(0x0069_af10)
        .inputs(&[Input::Of(&[0x40, 0])])
        .setup(|e, case| {
            stand_ins(e);
            vec![block(e, 0x10, &[0, case.word(0), 3, 8])]
        })
        .run()
        .assert_same();
}

#[test]
fn extra_kind() {
    Diff::new(entry!(0x004f_1540, refs::extra_kind(Ptr<_>) -> u8))
        .common(0x004f_1540)
        .inputs(&[Input::Word])
        .setup(|e, case| vec![block(e, 8, &[0, case.word(0)])])
        .run()
        .assert_same();
}

// ---- Fixed values at the main thread's 24-bit precision ----
//
// The differential tests compare the typed versions with their translations, so a reading of the exe
// both share would pass them. These check the three sums the batch's translation fixes are about
// against values worked out by hand from the x87's rules: under 24-bit precision each `FADD` and `FMUL`
// rounds to 24 bits (ties to even) before the next, under 53-bit to 53 bits, and `FSTP` to a float.
// The typed versions are native maths (`f64` locals rounded where the exe stores a float): they give
// the 53-bit results under both control words, one ulp from the exe's on the main thread here, where
// the float rule accepts it (ADR-0014). The engine has the translations only
// ([`Engine::new_untyped_for_test`]): with the family on, as it is by default, a call by address would
// reach the typed version.

/// 2^-24 as a float.
const TWO_POW_M24: u32 = 0x3380_0000;

/// Runs `f` under the control word `word` (the thread's, as the CRT keeps it), then back to 53 bits.
fn under(e: &mut Engine, word: u16, f: impl FnOnce(&mut Engine) -> u32) -> u32 {
    engine_core::units::crt::set_x87_control_word(e, word);
    let r = f(e);
    engine_core::units::crt::set_x87_control_word(e, 0x027f);
    r
}

/// `(1 + 2^-24) + 2^-24`: at 24 bits each sum is a tie that goes to the even 1.0; at 53 bits the sum
/// is exact, 1 + 2^-23, the float after 1.0.
const TIE_SUM: [(u16, u32); 2] = [(0x007f, ONE), (0x027f, ONE + 1)];

#[test]
fn multiply_at_24_bits_rounds_each_sum() {
    let mut e = Engine::new_untyped_for_test();
    stand_ins(&mut e);
    let a = block(
        &mut e,
        0x24,
        &[ONE, TWO_POW_M24, TWO_POW_M24, 0, 0, 0, 0, 0, 0],
    );
    let b = block(&mut e, 0x24, &[ONE, 0, 0, ONE, 0, 0, ONE, 0, 0]);
    for (word, expected) in TIE_SUM {
        let out = e.mem.alloc(0x24);
        let got = under(&mut e, word, |e| {
            e.call(0x0043_f8d0, &engine_core::args![a, out, b]);
            e.mem.u32(out)
        });
        assert_eq!(got, expected, "translation, control word {word:04x}");
        let out = e.mem.alloc(0x24);
        let got = under(&mut e, word, |e| {
            math::multiply(e, Ptr::new(a), Ptr::new(out), Ptr::new(b));
            e.mem.u32(out)
        });
        assert_eq!(got, ONE + 1, "typed, control word {word:04x}");
    }
}

#[test]
fn rotate_at_24_bits_rounds_each_sum() {
    let mut e = Engine::new_untyped_for_test();
    stand_ins(&mut e);
    let m = block(
        &mut e,
        0x24,
        &[ONE, TWO_POW_M24, TWO_POW_M24, 0, 0, 0, 0, 0, 0],
    );
    let v = block(&mut e, 0xc, &[ONE, ONE, ONE]);
    for (word, expected) in TIE_SUM {
        let out = e.mem.alloc(0xc);
        let got = under(&mut e, word, |e| {
            e.call(0x004b_4500, &engine_core::args![m, out, v]);
            e.mem.u32(out)
        });
        assert_eq!(got, expected, "translation, control word {word:04x}");
        let out = e.mem.alloc(0xc);
        let got = under(&mut e, word, |e| {
            math::rotate(e, Ptr::new(m), Ptr::new(out), Ptr::new(v));
            e.mem.u32(out)
        });
        assert_eq!(got, ONE + 1, "typed, control word {word:04x}");
    }
}

/// The products' sums in the exe's order, `(a0 b0 + a1 b1) + a2 b2`, under both control words: with the
/// row (2^31, -2^31, 1 + 2^-23) and the vector (1, 1, 1) the first sum cancels exactly to 0, so the
/// entry is 1 + 2^-23, where `a0 b0 + (a1 b1 + a2 b2)` rounds -2^31 + 1 + 2^-23 to 53 bits (a tie that
/// goes to the even -(2^31 - 1)) and gives 1.0. The matrix product's first entry is the same sum, with
/// the column (1, 1, 1).
#[test]
fn products_sum_in_the_exe_order() {
    let mut e = Engine::new_untyped_for_test();
    stand_ins(&mut e);
    let row = [0x4f00_0000, 0xcf00_0000, ONE + 1];
    let m = block(&mut e, 0x24, &[row[0], row[1], row[2], 0, 0, 0, 0, 0, 0]);
    let v = block(&mut e, 0xc, &[ONE, ONE, ONE]);
    let b = block(&mut e, 0x24, &[ONE, 0, 0, ONE, 0, 0, ONE, 0, 0]);
    for word in [0x007f, 0x027f] {
        let out = e.mem.alloc(0xc);
        let got = under(&mut e, word, |e| {
            e.call(0x004b_4500, &engine_core::args![m, out, v]);
            e.mem.u32(out)
        });
        assert_eq!(got, ONE + 1, "rotate, translation, control word {word:04x}");
        let out = e.mem.alloc(0xc);
        let got = under(&mut e, word, |e| {
            math::rotate(e, Ptr::new(m), Ptr::new(out), Ptr::new(v));
            e.mem.u32(out)
        });
        assert_eq!(got, ONE + 1, "rotate, typed, control word {word:04x}");
        let out = e.mem.alloc(0x24);
        let got = under(&mut e, word, |e| {
            e.call(0x0043_f8d0, &engine_core::args![m, out, b]);
            e.mem.u32(out)
        });
        assert_eq!(
            got,
            ONE + 1,
            "multiply, translation, control word {word:04x}"
        );
        let out = e.mem.alloc(0x24);
        let got = under(&mut e, word, |e| {
            math::multiply(e, Ptr::new(m), Ptr::new(out), Ptr::new(b));
            e.mem.u32(out)
        });
        assert_eq!(got, ONE + 1, "multiply, typed, control word {word:04x}");
    }
}

/// An actor's height `h = k * 2^-52` with `k = (2^54 + 2^30 + 1) / 3`, so `0.75 * h` is exactly
/// `1 + 2^-24 + 2^-54`. Under 24 bits `FMUL` rounds that up (above the tie) to 1 + 2^-23; under
/// 53 bits it rounds to 1 + 2^-24 (a quarter of a unit is dropped) and `FSTP` then breaks the tie to
/// the even 1.0. The typed version's `f64` product rounds as the 53-bit one: 1.0 under both words.
#[test]
fn location_on_reference_at_24_bits_rounds_the_rise_once() {
    let mut e = Engine::new_untyped_for_test();
    stand_ins(&mut e);
    e.register(0x0057_b0a0, |_, _| ret_f(1000.0));
    e.register(0x0088_53a0, |_, _| {
        let k = ((1u64 << 54) + (1 << 30) + 1) / 3;
        ret_f(k as f64 * f64::powi(2.0, -52))
    });
    e.register(0x0045_18e0, |_, _| ret(1));
    let actor = e.mem.alloc(0x160);
    e.mem.set_u8(actor + 0x14d, 1);
    let cell = e.mem.alloc(4);
    e.mem.set_u32(actor + 0x40, cell);
    for (word, expected) in [(0x007f, ONE + 1), (0x027f, ONE)] {
        let got = under(&mut e, word, |e| {
            let slot = e.call(0x008a_e4c0, &engine_core::args![actor]).u32();
            e.mem.u32(slot + 8)
        });
        assert_eq!(got, expected, "translation, control word {word:04x}");
        let got = under(&mut e, word, |e| {
            let slot = refs::location_on_reference(e, Ptr::new(actor));
            e.mem.u32(slot + 8)
        });
        assert_eq!(got, ONE, "typed, control word {word:04x}");
    }
}

/// The lock's long wait, which the differential test leaves out (10,000 tries, each call compared
/// with a hash of memory, is too slow there): an owner that lets go only at a `Sleep(1)` gets 10,000
/// `Sleep(0)`s, then one `Sleep(1)`, then the lock is this thread's with a count of 1. The translation
/// and the typed version, counted the same way, on an engine with the translations only
/// ([`Engine::new_untyped_for_test`]): with the family on, as it is by default, the call by address
/// would reach the typed version.
#[test]
fn lock_sleeps_a_millisecond_after_ten_thousand_tries() {
    fn run(typed: bool) -> (u32, u32, u32, u32) {
        let mut e = Engine::new_untyped_for_test();
        stand_ins(&mut e);
        // `Sleep`: counts by its argument; the owner lets go at a `Sleep(1)`.
        e.register(0x0040_fca0, |e, a| {
            let at = LOG + 0x3f00 + 4 * a[0].min(1);
            e.mem.set_u32(at, e.mem.u32(at) + 1);
            if a[0] == 1 {
                let lock = e.mem.u32(LOG + 0x3ff0);
                e.mem.set_u32(lock, 0);
            }
            ret(0)
        });
        let l = block(&mut e, 8, &[0x98, 5]);
        e.mem.set_u32(LOG + 0x3ff0, l);
        if typed {
            refs::lock(&mut e, Ptr::new(l), 0);
        } else {
            e.call(0x0040_fbf0, &engine_core::args![l, 0u32]);
        }
        let sleeps = (e.mem.u32(LOG + 0x3f00), e.mem.u32(LOG + 0x3f04));
        (sleeps.0, sleeps.1, e.mem.u32(l), e.mem.u32(l + 4))
    }
    let expected = (10_000, 1, 0x1234, 1);
    assert_eq!(run(false), expected, "translation");
    assert_eq!(run(true), expected, "typed");
}

// ---- The word map's lookup (the save's references map) ----

/// A word map (`NiTMapBase<UInt32, ..>`, 0x10 bytes and a word at +0x40 for the stand-ins' compare)
/// with vtable `vt`, `buckets` buckets and a node (next, key, value) for each of `keys` put at the
/// head of its key's bucket chain, as the map's insert does; the value of a key is key ^ 0x5a5a.
fn word_map(e: &mut Engine, vt: u32, buckets: u32, keys: &[u32]) -> u32 {
    let map = e.mem.alloc(0x44);
    let table = e.mem.alloc(4 * buckets.max(1));
    words(e, map, &[vt, buckets, table, keys.len() as u32]);
    for &k in keys {
        let at = table + 4 * (k % buckets.max(1));
        let head = e.mem.u32(at);
        let node = block(e, 0xc, &[head, k, k ^ 0x5a5a]);
        e.mem.set_u32(at, node);
    }
    map
}

const MAP_KEYS: &[u32] = &[0, 1, 5, 36, 37, 38, 74, 111, 0xffff_ffff];

/// The word map's inputs: the bucket count, the key looked up, how many of [`MAP_KEYS`] the map holds.
fn word_map_inputs() -> Vec<Input> {
    vec![
        Input::Of(&[1, 5, 37]),
        Input::Of(&[0, 1, 37, 74, 111, 2, 0xffff_ffff]),
        Input::Of(&[0, 4, 9]),
    ]
}

/// The word map's words: slots 4 and 8 hold the word map's hash and compare (`006c6a60`,
/// `006b81d0`).
fn word_map_words(e: &mut Engine, case: &Case) -> Vec<u32> {
    stand_ins(e);
    let vt = vtable(e);
    e.mem.set_u32(vt + 4, 0x006c_6a60);
    e.mem.set_u32(vt + 8, 0x006b_81d0);
    let n = case.word(2) as usize;
    let map = word_map(e, vt, case.word(0), &MAP_KEYS[..n]);
    vec![map, case.word(1), block(e, 4, &[0x1234_5678])]
}

/// Any other map's words: the stand-ins' hash and compare in the slots (bucket 0, and "equal" by the
/// map's word at +0x40), with 0, 1 or 3 nodes in the bucket.
fn other_map_words(e: &mut Engine, case: &Case) -> Vec<u32> {
    stand_ins(e);
    let vt = vtable(e);
    let keys: Vec<u32> = (0..case.word(0)).map(|i| 7 * i).collect();
    let map = word_map(e, vt, 1, &keys);
    e.mem.set_u32(map + 0x40, case.word(1));
    vec![map, case.word(2), block(e, 4, &[0x1234_5678])]
}

/// The save's references map: the word map's hash and compare, both called directly; found or not,
/// at the head, inside or at the end of a chain, one bucket or 37.
#[test]
fn map_lookup_word_map() {
    Diff::new(entry!(
        0x0085_3130,
        refs::map_lookup(Ptr<_>, u32, Ptr<u32>) -> u8
    ))
    .common(0x0085_3130)
    .inputs(&word_map_inputs())
    .setup(word_map_words)
    .run()
    .assert_same();
}

/// Any other map: the hash and the compare by address through the vtable, in the exe's order.
#[test]
fn map_lookup_other_slots() {
    Diff::new(entry!(
        0x0085_3130,
        refs::map_lookup(Ptr<_>, u32, Ptr<u32>) -> u8
    ))
    .common(0x0085_3130)
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag, Input::Word])
    .setup(other_map_words)
    .run()
    .assert_same();
}

/// The exe's second copy of the lookup (`00a1e380`: the menus' maps, the sound manager's, the
/// threads' scrap heaps), instruction for instruction the same body: the same typed function against
/// that address's own translation, on the word map.
#[test]
fn map_lookup_second_copy_word_map() {
    Diff::new(entry!(
        0x00a1_e380,
        refs::map_lookup(Ptr<_>, u32, Ptr<u32>) -> u8
    ))
    .common(0x00a1_e380)
    .inputs(&word_map_inputs())
    .setup(word_map_words)
    .run()
    .assert_same();
}

/// The second copy on any other map: the hash and the compare by address, in the exe's order.
#[test]
fn map_lookup_second_copy_other_slots() {
    Diff::new(entry!(
        0x00a1_e380,
        refs::map_lookup(Ptr<_>, u32, Ptr<u32>) -> u8
    ))
    .common(0x00a1_e380)
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag, Input::Word])
    .setup(other_map_words)
    .run()
    .assert_same();
}

// ---- The scene family (engine_typed::scene) ----

/// A geometry (0xc0 bytes) with flags, a world bound, a local transform from the case's floats at
/// `f`, model data with a bound (+0xb8) and no skin.
fn geometry(e: &mut Engine, case: &Case, flags: u32, f: usize) -> u32 {
    let g = object(e, 0xc0);
    e.mem.set_u32(g + 0x30, flags);
    let bound = block(e, 0x10, &[ONE, TWO, HALF, THIRD]);
    e.mem.set_u32(g + 0x20, bound);
    let t = transform(e, case, f);
    let local = e.mem.bytes(t, 0x34);
    e.mem.write(g + 0x34, &local);
    let model = block(e, 0x20, &[0, 0, 0, 0, HALF, ONE, TWO, bits(case, f + 2)]);
    e.mem.set_u32(g + 0xb8, model);
    g
}

/// Slot `slot` of `object`'s vtable set to `target`.
fn set_slot(e: &mut Engine, object: u32, slot: u32, target: u32) {
    let vt = e.mem.u32(object);
    e.mem.set_u32(vt + slot, target);
}

/// The update data's flag words: controllers (+4), particles skipped (+5).
const DATA_FLAGS: &[u32] = &[0, 1, 0x100, 0x101];

#[test]
fn scene_object_update_downward() {
    // The object's flags, the data's, the world data and bound slots stand-ins or the typed ones.
    // Under the other threads' control word bit for bit, every input.
    Diff::new(entry!(
        0x00a5_9f90,
        engine_typed::scene::walk::object_update_downward(Ptr<_>, Ptr<_>, u32)
    ))
    .common(0x00a5_9f90)
    .other_threads()
    .inputs(&inputs(&[
        &[
            Input::Of(NODE_FLAGS),
            Input::Of(DATA_FLAGS),
            Input::Of(&[0, 1, 2, 3]),
        ],
        &P3,
    ]))
    .max_cases(256)
    .setup(|e, case| {
        stand_ins(e);
        let g = geometry(e, case, case.word(0), 3);
        if case.word(2) & 1 != 0 {
            set_slot(e, g, 0xb8, 0x00a6_8c60);
        }
        if case.word(2) & 2 != 0 {
            set_slot(e, g, 0xbc, 0x00a8_0710);
        }
        vec![g, block(e, 8, &[ONE, case.word(1)]), 0x55]
    })
    .run()
    .assert_same();
    // Under the main thread's with the culling family by address ([`Common::culling_translated`]): bit for bit.
    let report = Diff::new(entry!(
        0x00a5_9f90,
        engine_typed::scene::walk::object_update_downward(Ptr<_>, Ptr<_>, u32)
    ))
    .culling_translated(0x00a5_9f90)
    .main_thread(0)
    .inputs(&inputs(&[
        &[
            Input::Of(NODE_FLAGS),
            Input::Of(DATA_FLAGS),
            Input::Of(&[0, 1, 2, 3]),
        ],
        &P3,
    ]))
    .max_cases(256)
    .setup(|e, case| {
        stand_ins(e);
        let g = geometry(e, case, case.word(0), 3);
        if case.word(2) & 1 != 0 {
            set_slot(e, g, 0xb8, 0x00a6_8c60);
        }
        if case.word(2) & 2 != 0 {
            set_slot(e, g, 0xbc, 0x00a8_0710);
        }
        vec![g, block(e, 8, &[ONE, case.word(1)]), 0x55]
    })
    .run();
    println!("scene_object_update_downward on the main thread: {report}");
    report.assert_same();
}

#[test]
fn scene_fade_update_downward() {
    Diff::new(entry!(
        0x00b4_ded0,
        engine_typed::scene::walk::fade_update_downward(Ptr<_>, u32, u32)
    ))
    .common(0x00b4_ded0)
    .inputs(&inputs(&[&PASS, &[Input::Of(&[0, 1, 6])]]))
    .setup(|e, case| {
        stand_ins(e);
        let n = node(e, case.word(0), case.word(1), case.word(2));
        vec![n, data(e, case, 3), case.word(4)]
    })
    .run()
    .assert_same();
}

#[test]
fn scene_particles_update_downward() {
    Diff::new(entry!(
        0x00c1_ad90,
        engine_typed::scene::walk::particles_update_downward(Ptr<_>, Ptr<_>, u32)
    ))
    .common(0x00c1_ad90)
    .inputs(&inputs(&[
        &[Input::Of(NODE_FLAGS), Input::Of(DATA_FLAGS), Input::Flag],
        &P3,
    ]))
    .max_cases(128)
    .setup(|e, case| {
        stand_ins(e);
        let g = geometry(e, case, case.word(0), 3);
        if case.word(2) != 0 {
            set_slot(e, g, 0xbc, 0x00a8_0710);
        }
        vec![g, block(e, 8, &[ONE, case.word(1)]), 7]
    })
    .run()
    .assert_same();
}

/// The classes a downward pass reaches by slot +0xa4: a stand-in, `NiNode`'s, a plain object's, the
/// fade node's, the particle system's, the billboard node's.
const DOWNWARD_SLOTS: &[u32] = &[
    0,
    0x00a5_dd70,
    0x00a5_9f90,
    0x00b4_ded0,
    0x00c1_ad90,
    0x00a7_dae0,
];

/// A downward pass stand-in (registered at [`CHANGES_AFTER`]) that gives the object a new object at
/// +0x18 while it runs: the update's entry reads +0x18 after the pass.
const CHANGES_AFTER: u32 = 0x00ff_1e00;

fn changes_after(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x1e00, a[0]);
    let after = object(e, 0x40);
    e.mem.set_u32(a[0] + 0x18, after);
    ret(0)
}

/// The classes the update's entry meets by slot +0xa4: those of [`DOWNWARD_SLOTS`] and the stand-in
/// that changes +0x18.
const UPDATE_SLOTS: &[u32] = &[
    0,
    0x00a5_dd70,
    0x00a5_9f90,
    0x00b4_ded0,
    0x00c1_ad90,
    0x00a7_dae0,
    CHANGES_AFTER,
];

#[test]
fn scene_update() {
    // The object's class (slot +0xa4), its flags, the data's flags, an object at +0x18 or none.
    Diff::new(entry!(
        0x00a5_9c60,
        engine_typed::scene::walk::update(Ptr<_>, u32)
    ))
    .common(0x00a5_9c60)
    .inputs(&[
        Input::Of(UPDATE_SLOTS),
        Input::Of(NODE_FLAGS),
        Input::Of(DATA_FLAGS),
        Input::Flag,
    ])
    .setup(|e, case| {
        stand_ins(e);
        e.register(CHANGES_AFTER, changes_after);
        let n = node(e, case.word(1), 3, ONE);
        if case.word(0) != 0 {
            set_slot(e, n, 0xa4, case.word(0));
        }
        if case.word(3) != 0 {
            let after = object(e, 0x40);
            e.mem.set_u32(n + 0x18, after);
        }
        vec![n, block(e, 8, &[ONE, case.word(2)])]
    })
    .run()
    .assert_same();
}

/// `NiNode`'s typed pass with children of every class the scene family takes (child `i` gets
/// `DOWNWARD_SLOTS[(i + shift) % 6]`): each child's pass a Rust call when the family is on.
#[test]
fn update_downward_scene_children() {
    Diff::new(entry!(
        0x00a5_dd70,
        scene::update_downward(Ptr<_>, u32, u32)
    ))
    .common(0x00a5_dd70)
    .inputs(&inputs(&[
        &PASS,
        &[Input::Of(&[0, 1, 6]), Input::Of(&[0, 1, 2, 3, 4, 5])],
    ]))
    .setup(|e, case| {
        stand_ins(e);
        let n = node(e, case.word(0), case.word(1), case.word(2));
        let base = e.mem.u32(n + 0xa0);
        for i in 0..case.word(1) {
            let child = e.mem.u32(base + 4 * i);
            let class = DOWNWARD_SLOTS[((i + case.word(5)) % 6) as usize];
            if child != 0 && class != 0 {
                set_slot(e, child, 0xa4, class);
            }
        }
        vec![n, data(e, case, 3), case.word(4)]
    })
    .run()
    .assert_same();
}

/// A skin instance with `bones` bones (at least one in the list, which the bound always reads): the
/// skin data (+8) with the root-to-skin transform (+0xc, the case's floats at `f`: scale, first
/// entry), the bone data (+0x40, each 0x4c bytes with its bound at +0x34: bone 0's radius the case's
/// float at `f + 2`, bone 1's `radius1`, the others 2.0) and the count (+0x44); the root parent
/// (+0x10) and the bones (+0x14), objects with world transforms (scale at +0x98): bone 1's `scale`,
/// bone 2's 1.0, the others 2.0.
fn skin(e: &mut Engine, case: &Case, bones: u32, scale: u32, radius1: u32, f: usize) -> u32 {
    let n = bones.max(1);
    let data = e.mem.alloc(0x48);
    let to_skin = transform(e, case, f);
    let to_skin = e.mem.bytes(to_skin, 0x34);
    e.mem.write(data + 0xc, &to_skin);
    let bone_data = e.mem.alloc(0x4c * n);
    for i in 0..n {
        let r = match i {
            0 => bits(case, f + 2),
            1 => radius1,
            _ => TWO,
        };
        words(e, bone_data + 0x4c * i + 0x34, &[HALF, ONE, MINUS_ONE, r]);
    }
    e.mem.set_u32(data + 0x40, bone_data);
    e.mem.set_u32(data + 0x44, bones);
    let with_world = |e: &mut Engine, scale: u32, at: usize| {
        let o = object(e, 0xb0);
        let t = transform(e, case, at);
        let w = e.mem.bytes(t, 0x34);
        e.mem.write(o + 0x68, &w);
        e.mem.set_u32(o + 0x98, scale);
        o
    };
    let root = with_world(e, TWO, f + 1);
    let list = e.mem.alloc(4 * n);
    for i in 0..n {
        let s = match i {
            1 => scale,
            2 => ONE,
            _ => TWO,
        };
        let b = with_world(e, s, f);
        e.mem.set_u32(list + 4 * i, b);
    }
    block(e, 0x1c, &[0, 0, data, 0, root, list, 0])
}

/// The merge's constants in the exe's data: 0.5 and 0.0 as doubles, the threshold 1e-6.
fn merge_constants(e: &mut Engine) {
    e.map(0x0101_1000, 0x2000);
    e.mem.set_u64(0x0101_1588, 0.5f64.to_bits());
    e.mem.set_u64(0x0101_2060, 0);
    e.map(0x011a_b000, 0x1000);
    e.mem.set_u32(0x011a_b3c0, 0x3586_37bd);
}

/// The bone-1 radii the skin tests try: an ordinary one, a quiet and a signalling NaN (the fast path
/// copies the radius through the x87).
const RADII: &[u32] = &[TWO, 0x7fc0_0000, 0x7f80_0001];

#[test]
fn scene_skin_bound() {
    // The bones (0: only the first bone's bound); bone 1's world scale (1.0 among the values takes
    // the fast path); bone 1's radius; the root-to-skin scale, the transforms' first entries and bone
    // 0's radius.
    // Under the other threads' control word bit for bit, every input; under the main thread's with the
    // culling family's merge and bound updates by address ([`Common::culling_translated`]): their native sums
    // part from the exe in the last bits there, which their own tests compare.
    Diff::new(entry!(
        0x00a8_6530,
        engine_typed::scene::skin::skin_bound(Ptr<_>, Ptr<_>)
    ))
    .common(0x00a8_6530)
    .control_words(&[OTHER_THREADS])
    // The transform product copies the scale as it is (a signalling NaN radius's scale keeps its payload).
    .allow_nan_payloads()
    .inputs(&inputs(&[
        &[
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[ONE, TWO, HALF, 0x7fc0_0000, 0]),
            Input::Of(RADII),
        ],
        &P3,
    ]))
    .max_cases(256)
    .setup(|e, case| {
        stand_ins(e);
        merge_constants(e);
        let s = skin(e, case, case.word(0), case.word(1), case.word(2), 3);
        let bound = block(e, 0x10, &[ONE, TWO, HALF, THIRD]);
        vec![s, bound]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a8_6530,
        engine_typed::scene::skin::skin_bound(Ptr<_>, Ptr<_>)
    ))
    // This family's rotate (004b4500) and transform product by address too ([`Common::scene_alone`]).
    .scene_alone(0x00a8_6530)
    // The transform product copies the scale as it is (a signalling NaN radius's scale keeps its payload).
    .main_thread(0)
    .inputs(&inputs(&[
        &[
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[ONE, TWO, HALF, 0x7fc0_0000, 0]),
            Input::Of(RADII),
        ],
        &P3,
    ]))
    .max_cases(256)
    .setup(|e, case| {
        stand_ins(e);
        merge_constants(e);
        let s = skin(e, case, case.word(0), case.word(1), case.word(2), 3);
        let bound = block(e, 0x10, &[ONE, TWO, HALF, THIRD]);
        vec![s, bound]
    })
    .run()
    .assert_same();
}

/// The culling family's `NiGeometry::UpdateWorldBound` of a skinned geometry: with the scene family
/// on, its call of the skin instance's bound is a Rust call.
#[test]
fn scene_skin_bound_from_culling() {
    // The bones; bone 1's world scale; the geometry's flags (bit 19 forces the update; without it
    // the old radius decides); the case's floats.
    // Under the other threads' control word bit for bit, every input.
    Diff::new(entry!(
        0x00a8_0710,
        culling::update::geometry_update_world_bound(Ptr<_>)
    ))
    .common(0x00a8_0710)
    .other_threads()
    .inputs(&inputs(&[
        &[
            Input::Of(&[1, 2, 3]),
            Input::Of(&[ONE, TWO]),
            Input::Of(&[0, 0x0008_0000, 0x0048_0000]),
        ],
        &P3,
    ]))
    .max_cases(96)
    .setup(|e, case| {
        stand_ins(e);
        merge_constants(e);
        let g = geometry(e, case, case.word(2), 3);
        let s = skin(e, case, case.word(0), case.word(1), TWO, 3);
        e.mem.set_u32(g + 0xbc, s);
        vec![g]
    })
    .run()
    .assert_same();
    // Under the main thread's with the culling family's other functions and this family's rotate
    // (004b4500) and transform product by address ([`Common::scene_alone`]): the bound moved by the world
    // transform, the skin's merges and the transform inverse's rotate run translated (their native sums
    // part from the exe in the last bits there, which their own tests compare); this function's own work,
    // bit for bit.
    let report = Diff::new(entry!(
        0x00a8_0710,
        culling::update::geometry_update_world_bound(Ptr<_>)
    ))
    .scene_alone(0x00a8_0710)
    .main_thread(0)
    .inputs(&inputs(&[
        &[
            Input::Of(&[1, 2, 3]),
            Input::Of(&[ONE, TWO]),
            Input::Of(&[0, 0x0008_0000, 0x0048_0000]),
        ],
        &P3,
    ]))
    .max_cases(96)
    .setup(|e, case| {
        stand_ins(e);
        merge_constants(e);
        let g = geometry(e, case, case.word(2), 3);
        let s = skin(e, case, case.word(0), case.word(1), TWO, 3);
        e.mem.set_u32(g + 0xbc, s);
        vec![g]
    })
    .run();
    println!("scene_skin_bound_from_culling on the main thread: {report}");
    report.assert_same();
}

#[test]
fn scene_transform_inverse() {
    // Under the other threads' control word bit for bit, NaN payloads aside.
    Diff::new(entry!(
        0x008b_42e0,
        engine_typed::scene::skin::transform_inverse(Ptr<_>, Ptr<_>)
    ))
    .common(0x008b_42e0)
    .other_threads()
    .inputs(&inputs(&[&P3, &[Input::F32Swept(TWO)]]))
    .max_cases(128)
    .setup(|e, case| {
        stand_ins(e);
        let t = transform(e, case, 0);
        e.mem.set_u32(t + 0x28, bits(case, 2));
        e.mem.set_u32(t + 0x2c, bits(case, 3));
        vec![t, e.mem.alloc(0x34)]
    })
    .run()
    .assert_same();
    // Under the main thread's with this family's rotate (004b4500) by address ([`Common::scene_alone`]):
    // its sum of products rounds once where the exe rounds each step to 24 bits (its own tests compare it
    // there); the scene family's own work, bit for bit (NaN payloads aside).
    Diff::new(entry!(
        0x008b_42e0,
        engine_typed::scene::skin::transform_inverse(Ptr<_>, Ptr<_>)
    ))
    .scene_alone(0x008b_42e0)
    .main_thread(0)
    .inputs(&inputs(&[&P3, &[Input::F32Swept(TWO)]]))
    .max_cases(128)
    .setup(|e, case| {
        stand_ins(e);
        let t = transform(e, case, 0);
        e.mem.set_u32(t + 0x28, bits(case, 2));
        e.mem.set_u32(t + 0x2c, bits(case, 3));
        vec![t, e.mem.alloc(0x34)]
    })
    .run()
    .assert_same();
}

// ---- The scene family: the queued node updates (engine_typed::scene::queue) ----

/// The pending list (an item and the next node, inline) and its lock, the update time.
const PENDING_LIST: u32 = 0x011c_a174;
const PENDING_LOCK: u32 = 0x011c_a1a0;
const UPDATE_TIME: u32 = 0x011c_3c08;
/// A slot function answering `this`: an object's "as a node", "as a geometry" or "parent" for the
/// classes that have one.
const AS_SELF: u32 = 0x00ff_1f00;

/// The queue's world: the list's `IsEmpty` and `RemoveHead` over the inline list, the smart pointer's
/// copy, the reference of a node (the word at the node's +0x40), the cell's update for it.
fn queue_world(e: &mut Engine) {
    stand_ins(e);
    e.map(0x011c_a000, 0x1000);
    e.map(0x011c_3000, 0x1000);
    e.mem.set_u32(UPDATE_TIME, HALF);
    e.register(AS_SELF, |e, a| {
        log(e, 0x1f00, a[0]);
        ret(a[0])
    });
    e.register(0x004e_e8a0, |e, a| {
        log(e, 0xe8a0, e.mem.u32(a[0]));
        let next = e.mem.u32(a[0] + 4);
        if next != 0 {
            let (item, after) = (e.mem.u32(next), e.mem.u32(next + 4));
            words(e, a[0], &[item, after]);
        } else {
            e.mem.set_u32(a[0], 0);
        }
        ret(0)
    });
    e.register(0x0054_a070, |e, a| {
        log(e, 0xa070, a[1]);
        ret(0)
    });
}

/// A queued object of `kind`: 0 a plain object, 1 a geometry (its "as a geometry" slot answers
/// it), 2 a node (its "as a node" slot answers it) whose children are a geometry, a null slot and a
/// plain object; with `parent` its parent slot answers it; its flags; with `reference` the reference
/// its node finds (whose word +0x40 is a cell when `cell` is set).
fn queued(e: &mut Engine, kind: u32, parent: bool, flags: u32, reference: bool, cell: bool) -> u32 {
    let o = if kind == 2 {
        let n = node(e, flags, 3, ONE);
        let base = e.mem.u32(n + 0xa0);
        let first = e.mem.u32(base);
        set_slot(e, first, 0x30, AS_SELF);
        set_slot(e, n, 0x0c, AS_SELF);
        n
    } else {
        let o = object(e, 0xd0);
        e.mem.set_u32(o + 0x30, flags);
        if kind == 1 {
            set_slot(e, o, 0x30, AS_SELF);
        }
        o
    };
    if parent {
        set_slot(e, o, 0x10, AS_SELF);
    }
    e.mem.set_u32(o + 4, 1);
    if reference {
        let r = object(e, 0x80);
        let c = if cell { object(e, 0x40) } else { 0 };
        e.mem.set_u32(r + 0x40, c);
        // `FindReferenceFor3D` (the scene family's): the node's +0x10 slot answers its owner, the node
        // itself with `parent`, whose reference is its +0xcc.
        e.mem.set_u32(o + 0xcc, r);
    }
    o
}

#[test]
fn scene_run_queued() {
    // The queued count; the first's kind; parents; the waiting flag; a reference; its cell.
    Diff::new(entry!(
        0x0055_2570,
        engine_typed::scene::queue::run_queued()
    ))
    .common(0x0055_2570)
    // `FindReferenceFor3D`'s step to a node's parent: the AI family's getter, by address.
    .goes_by_address(&[0x0096_11e0])
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
        Input::Flag,
        Input::Of(&[0, 0x0040_0000, 0x0040_0002]),
        Input::Flag,
        Input::Flag,
    ])
    .max_cases(192)
    .setup(|e, case| {
        queue_world(e);
        let count = case.word(0);
        let parent = case.word(2) != 0;
        let (reference, cell) = (case.word(4) != 0, case.word(5) != 0);
        let first = queued(e, case.word(1), parent, case.word(3), reference, cell);
        let second = queued(e, 1, true, 0x0040_0000, true, true);
        match count {
            0 => words(e, PENDING_LIST, &[0, 0]),
            1 => words(e, PENDING_LIST, &[first, 0]),
            _ => {
                let next = block(e, 8, &[second, 0]);
                words(e, PENDING_LIST, &[first, next]);
            }
        }
        words(e, PENDING_LOCK, &[0, 0]);
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn scene_update_geometries() {
    // A null node, a plain object, a geometry, a node with children.
    Diff::new(entry!(
        0x0055_26f0,
        engine_typed::scene::queue::update_geometries(Ptr<_>)
    ))
    .common(0x0055_26f0)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(NODE_FLAGS)])
    .setup(|e, case| {
        queue_world(e);
        let o = match case.word(0) {
            0 => 0,
            k => queued(e, k - 1, false, case.word(1), false, false),
        };
        vec![o]
    })
    .run()
    .assert_same();
}

#[test]
fn scene_waiting() {
    Diff::new(entry!(
        0x0055_26b0,
        engine_typed::scene::queue::waiting(Ptr<_>) -> bool
    ))
    .common(0x0055_26b0)
    .inputs(&[Input::Of(&[0, 0x0040_0000, 0x0080_0000, 0xffff_ffff])])
    .setup(|e, case| {
        let o = block(e, 0x40, &[0; 16]);
        e.mem.set_u32(o + 0x30, case.word(0));
        vec![o]
    })
    .run()
    .assert_same();
}

#[test]
fn scene_set_waiting() {
    Diff::new(entry!(
        0x0055_26d0,
        engine_typed::scene::queue::set_waiting(Ptr<_>, bool)
    ))
    .common(0x0055_26d0)
    .inputs(&[
        Input::Of(&[0, 0x0040_0000, 0x0080_0001]),
        Input::Of(&[0, 1, 0x100]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        let o = object(e, 0x40);
        e.mem.set_u32(o + 0x30, case.word(0));
        vec![o, case.word(1)]
    })
    .run()
    .assert_same();
}

// ---- The extra data lookup and its getters ----

/// The extra data chains the lookup walks: none, followers alone, four types, a type twice, and two
/// types past the cache's 0x93 entries (0xa0 still has a bit in the bitmap, so it is walked and cached
/// past the entries; 0xa8 has none).
const EXTRA_CHAINS: &[&[u32]] = &[
    &[],
    &[0x1d],
    &[0x46, 0x19, 0x70, 0x1d],
    &[0x19, 0x19, 0x1d],
    &[0x93, 0xa0, 0x46],
];

/// An extra data list for the lookup: its chain from [`EXTRA_CHAINS`] (`chain`), its type bitmap as
/// the chain says, empty, or full (bits for types the chain lacks), and the thread's cache holding
/// another list, this list with the asked type's entry (the extra data the walk would find, or a
/// decoy when there is none), this list from before the dirty count moved, or this list with no
/// entries. The extra lock is free; the dirty count is 5.
fn extra_world(e: &mut Engine, chain: u32, bitmap: u32, cache_state: u32, asked: u8) -> u32 {
    stand_ins(e);
    e.map(0x011c_3000, 0x1000);
    e.mem.set_u32(0x011c_38e4, 5);
    let list = e.mem.alloc(0x20);
    let mut next = 0;
    let mut found = 0;
    for (i, kind) in EXTRA_CHAINS[chain as usize].iter().enumerate().rev() {
        let i = i as u32;
        let extra = block(
            e,
            0x18,
            &[0x0101_0000, *kind, next, 0x1000 + i, 0, 0x2000 + i],
        );
        if *kind == u32::from(asked) {
            found = extra;
        }
        next = extra;
    }
    e.mem.set_u32(list + 4, next);
    for kind in EXTRA_CHAINS[chain as usize] {
        let byte = list + 8 + (kind >> 3);
        if kind >> 3 < 0x15 {
            let flags = e.mem.u8(byte) | 1 << (kind & 7);
            e.mem.set_u8(byte, flags);
        }
    }
    match bitmap {
        1 => {
            for i in 0..0x15 {
                e.mem.set_u8(list + 8 + i, 0);
            }
        }
        2 => {
            for i in 0..0x15 {
                e.mem.set_u8(list + 8 + i, 0xff);
            }
        }
        _ => {}
    }
    let cache = e.tls();
    // Every entry holds a decoy extra data the walk never finds, and so does the word after the last
    // entry (type 0x93), which the lookup must not read.
    let decoy = block(e, 0x18, &[0x0101_0000, 0xee, 0, 0xdec1, 0, 0xdec2]);
    for i in 0..0x94 {
        e.mem.set_u32(cache + 0x10 + 4 * i, decoy);
    }
    let entry = cache + 0x10 + 4 * u32::from(asked);
    match cache_state {
        0 => {
            let other = block(e, 0x20, &[]);
            words(e, cache + 8, &[other, 5]);
        }
        1 => {
            words(e, cache + 8, &[list, 5]);
            if asked < 0x93 && found != 0 {
                e.mem.set_u32(entry, found);
            }
        }
        2 => words(e, cache + 8, &[list, 4]),
        _ => {
            words(e, cache + 8, &[list, 5]);
            for i in 0..0x93 {
                e.mem.set_u32(cache + 0x10 + 4 * i, 0);
            }
        }
    }
    list
}

fn extra_inputs() -> Vec<Input> {
    vec![
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2, 3]),
    ]
}

/// `BaseExtraList::GetExtraData` (`00410220`): every chain, bitmap and cache state, for types in the
/// chain, twice in it, absent, at the cache's end and past it, and past the bitmap.
#[test]
fn extra_get_extra_data() {
    let mut inputs = extra_inputs();
    inputs.push(Input::Of(&[
        0x1d, 0x46, 0x19, 0x70, 0x92, 0x93, 0xa0, 0xa8, 0xff, 0,
    ]));
    Diff::new(entry!(
        0x0041_0220,
        dispatch::extra::get_extra_data(Ptr<_>, u8) -> Ptr<_>
    ))
    .common(0x0041_0220)
    // Every combination: 5 chains x 3 bitmaps x 4 cache states x 10 types.
    .max_cases(600)
    // The cache's memset wrapper, a C runtime family member: translated on both sides here (this
    // file stands in for that family's square root).
    .goes_by_address(&[0x0040_3d30])
    .inputs(&inputs)
    .setup(|e, case| {
        let asked = case.word(3) as u8;
        let list = extra_world(e, case.word(0), case.word(1), case.word(2), asked);
        vec![list, case.word(3)]
    })
    .run()
    .assert_same();
}

/// The four getters over the lookup: each the typed getter against its translation, which calls the
/// lookup by address too, with the type it asks for.
trait ExtraGetter {
    fn extra_getter(self, address: u32, asked: u8) -> Diff;
}

impl ExtraGetter for Diff {
    fn extra_getter(self, address: u32, asked: u8) -> Diff {
        self.common(address)
            // The cache's memset wrapper, a C runtime family member: translated on both sides
            // here (this file stands in for that family's square root).
            .goes_by_address(&[0x0040_3d30])
            .inputs(&extra_inputs())
            .setup(move |e, case| {
                vec![extra_world(
                    e,
                    case.word(0),
                    case.word(1),
                    case.word(2),
                    asked,
                )]
            })
    }
}

#[test]
fn extra_followers() {
    Diff::new(entry!(
        0x0042_2700,
        dispatch::extra::followers(Ptr<_>) -> Ptr<_>
    ))
    .extra_getter(0x0042_2700, 0x1d)
    .run()
    .assert_same();
}

#[test]
fn extra_head_track_target() {
    Diff::new(entry!(
        0x0041_9ea0,
        dispatch::extra::head_track_target(Ptr<_>) -> u32
    ))
    .extra_getter(0x0041_9ea0, 0x46)
    .run()
    .assert_same();
}

#[test]
fn extra_actor_package_data() {
    Diff::new(entry!(
        0x0042_12b0,
        dispatch::extra::actor_package_data(Ptr<_>) -> u32
    ))
    .extra_getter(0x0042_12b0, 0x70)
    .run()
    .assert_same();
}

#[test]
fn extra_package_target() {
    Diff::new(entry!(
        0x0041_cb70,
        dispatch::extra::package_target(Ptr<_>) -> u32
    ))
    .extra_getter(0x0041_cb70, 0x19)
    .run()
    .assert_same();
}

/// A simple list (head, tail, count; a node is next, previous, item) of the first `n` of
/// [10, 20, 30, 20, 40], the item wanted (by index into them, past them a missing 99) and where
/// the walk starts (0: the list's first node; k: the k-th node, 0 when there is none).
fn list_find_words(e: &mut Engine, case: &Case) -> Vec<u32> {
    let items = [10, 20, 30, 20, 40];
    let n = case.word(0) as usize;
    let mut nodes = vec![0u32; n];
    for i in (0..n).rev() {
        let next = nodes.get(i + 1).copied().unwrap_or(0);
        nodes[i] = block(e, 12, &[next, 0, items[i]]);
    }
    for i in 1..n {
        e.mem.set_u32(nodes[i] + 4, nodes[i - 1]);
    }
    let head = nodes.first().copied().unwrap_or(0);
    let tail = nodes.last().copied().unwrap_or(0);
    let list = block(e, 12, &[head, tail, n as u32]);
    let i = case.word(1) as usize;
    let wanted = block(e, 4, &[if i < n { items[i] } else { 99 }]);
    let k = case.word(2) as usize;
    let start = if k == 0 {
        0
    } else {
        nodes.get(k - 1).copied().unwrap_or(0)
    };
    vec![list, wanted, start]
}

/// The simple list's find (`0049c680`, the hibernating tiles' list every deleted tile asks): found at
/// the head, inside, at the end, the first of two equal items, or not; an empty list; from the first
/// node or a later one.
#[test]
fn list_find() {
    Diff::new(entry!(
        0x0049_c680,
        refs::list_find(Ptr<_>, Ptr<u32>, u32) -> u32
    ))
    .common(0x0049_c680)
    // The list's step (`0057cbe0`): the typed find does its two reads in place.
    .ignore_calls(&[0x0057_cbe0])
    .inputs(&[
        Input::Of(&[0, 1, 2, 5]),
        Input::Of(&[0, 1, 2, 3, 4, 9]),
        Input::Of(&[0, 1, 2, 4, 6]),
    ])
    .setup(list_find_words)
    .run()
    .assert_same();
}

/// A word array (vtable, buffer, size, capacity) of the first `n` of [7, 9, 7, 11, 13] (no buffer
/// for `n` = 6), the word looked for (by index into them, past them a missing 99), the start index,
/// and the compare: the word compare (`009a3830`) or a stand-in that accepts a word above the
/// argument's (`00fd_0400`, logging its words).
fn array_find_words(e: &mut Engine, case: &Case) -> Vec<u32> {
    e.map(LOG, 0x4000);
    e.register(0x00fd_0400, |e, a| {
        log(e, 0x0400, a[0]);
        ret(u32::from(e.mem.u32(a[0]) > e.mem.u32(a[1])))
    });
    let items = [7, 9, 7, 11, 13];
    let n = case.word(0) as usize;
    let buffer = if n == 6 {
        0
    } else {
        block(e, 4 * 5, &items[..n])
    };
    let size = if n == 6 { 3 } else { n as u32 };
    let array = block(e, 16, &[0, buffer, size, 5]);
    let i = case.word(1) as usize;
    let wanted = block(e, 4, &[if i < n.min(5) { items[i] } else { 99 }]);
    let compare = if case.word(3) == 0 {
        0x009a_3830
    } else {
        0x00fd_0400
    };
    vec![array, wanted, case.word(2), compare]
}

/// A word array's search (`00719b20`, what `Interface::TileIsBeingDeleted` asks for every deleted
/// tile): found first, later, twice (the first wins), from a later start, not at all, an empty array,
/// no buffer; the word compare done in place, any other compare called by address.
#[test]
fn array_find() {
    Diff::new(entry!(
        0x0071_9b20,
        refs::array_find(Ptr<_>, u32, u32, u32) -> i32
    ))
    .common(0x0071_9b20)
    // The word compare (`009a3830`): the typed search compares the two words in place.
    .ignore_calls(&[0x009a_3830])
    .inputs(&[
        Input::Of(&[0, 1, 3, 5, 6]),
        Input::Of(&[0, 1, 2, 3, 4, 9]),
        Input::Of(&[0, 1, 3, 7]),
        Input::Of(&[0, 1]),
    ])
    .setup(array_find_words)
    .run()
    .assert_same();
}

// ---- The scene family's other update passes (`engine_typed::scene::passes`) ----

/// Update times (the float at the data's +0): a signalling NaN among them, which the billboard and
/// fade nodes move through the x87.
const TIMES: &[u32] = &[ONE, 0x7fa0_0001, MINUS_ONE, 0, 0x8000_0000];
/// A master particle system's own time (+0xdc): 0 for 0.5, a NaN, a signalling NaN.
const SYSTEM_TIMES: &[u32] = &[0, 0x7fc0_0000, 0x7fa0_0002];
/// The classes a child's selected (+0xa8), rigid (+0xac), transform-and-bounds (+0xc0) and
/// controllers' (+0x8c) passes meet: a stand-in (0), then the typed ones.
const SELECTED_SLOTS: &[u32] = &[0, 0x00a5_ded0, 0x00a5_9fd0, 0x00a7_da80, 0x00b4_ea20];
const RIGID_SLOTS: &[u32] = &[0, 0x00a5_e1f0, 0x00a5_9fd0, 0x00a7_dab0];
const BOUNDS_SLOTS: &[u32] = &[0, 0x00a5_e0b0, 0x00a5_9d80];
const CONTROLLER_SLOTS: &[u32] = &[0, 0x00a5_e280, 0x00a5_a030];
/// A slot stand-in that answers 1 (a transform controller's `IsTransformController`).
const YES_FN: u32 = 0x00ff_1d00;
/// The fade node's check (`00c80090`): its answer is the node's word at +0xb4.
const FADE_CHECK: u32 = 0x00c8_0090;

fn yes(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x1d00, a[0]);
    ret(1)
}

fn fade_check(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0xc80, a[0]);
    ret(e.mem.u32(a[0] + 0xb4))
}

/// [`stand_ins`] with what the passes reach besides: the fading byte's page (`011ad7b4`), the
/// fade node's check, and the slot that answers yes.
fn pass_stand_ins(e: &mut Engine) {
    stand_ins(e);
    e.map(0x011a_d000, 0x1000);
    e.register(YES_FN, yes);
    e.register(FADE_CHECK, fade_check);
}

/// Each non-null child of `n` (of `count`) gets `table[(i + shift) % len]` at `slot` (0 leaves the
/// stand-in).
fn child_classes(e: &mut Engine, n: u32, count: u32, slot: u32, table: &[u32], shift: u32) {
    let base = e.mem.u32(n + 0xa0);
    for i in 0..count {
        let child = e.mem.u32(base + 4 * i);
        let class = table[((i + shift) as usize) % table.len()];
        if child != 0 && class != 0 {
            set_slot(e, child, slot, class);
        }
    }
}

#[test]
fn scene_object_transform_and_bounds() {
    // The flags (bit 2 or not), the world data slot a stand-in or `NiAVObject`'s.
    Diff::new(entry!(
        0x00a5_9d80,
        passes::object_transform_and_bounds(Ptr<_>, Ptr<_>)
    ))
    .common(0x00a5_9d80)
    .inputs(&[Input::Of(NODE_FLAGS), Input::Flag])
    .setup(|e, case| {
        pass_stand_ins(e);
        let n = node(e, case.word(0), 0, ONE);
        if case.word(1) != 0 {
            set_slot(e, n, 0xb8, 0x00a6_8c60);
        }
        vec![n, block(e, 8, &[ONE, 0])]
    })
    .run()
    .assert_same();
}

#[test]
fn scene_object_update_selected() {
    Diff::new(entry!(
        0x00a5_9fd0,
        passes::object_update_selected(Ptr<_>, Ptr<_>, u32)
    ))
    .common(0x00a5_9fd0)
    .inputs(&[Input::Of(NODE_FLAGS), Input::Of(DATA_FLAGS), Input::Flag])
    .setup(|e, case| {
        pass_stand_ins(e);
        let n = node(e, case.word(0), 0, ONE);
        if case.word(2) != 0 {
            set_slot(e, n, 0xb8, 0x00a6_8c60);
        }
        vec![n, block(e, 8, &[ONE, case.word(1)]), 3]
    })
    .run()
    .assert_same();
}

#[test]
fn scene_node_update_upward() {
    // The node's flags, children and radius; bit 0 of the last word: its bound slot `NiNode`'s;
    // bit 1: a parent, whose upward slot is `NiNode`'s (with a grandparent) when bit 2 is set too.
    Diff::new(entry!(0x00a5_db30, passes::node_update_upward(Ptr<_>)))
        .common(0x00a5_db30)
        .inputs(&[
            Input::Of(NODE_FLAGS),
            Input::Of(&[3, 0, 1]),
            Input::Of(&[ONE, 0, 0x7fc0_0000]),
            Input::Of(&[0, 1, 2, 3, 6, 7]),
        ])
        .setup(|e, case| {
            pass_stand_ins(e);
            let n = node(e, case.word(0), case.word(1), case.word(2));
            let how = case.word(3);
            if how & 1 != 0 {
                set_slot(e, n, 0xbc, 0x00a5_e2d0);
            }
            if how & 2 != 0 {
                let parent = node(e, 0x0008_0000, 2, ONE);
                e.mem.set_u32(n + 0x18, parent);
                if how & 4 != 0 {
                    set_slot(e, parent, 0xfc, 0x00a5_db30);
                    set_slot(e, parent, 0xbc, 0x00a5_e2d0);
                    let grandparent = node(e, 0, 0, ONE);
                    e.mem.set_u32(parent + 0x18, grandparent);
                }
            }
            vec![n]
        })
        .run()
        .assert_same();
}

#[test]
fn scene_node_update_rigid() {
    // The node's flags, children, radius and data flags, the flags word, the children's classes.
    Diff::new(entry!(
        0x00a5_e1f0,
        passes::node_update_rigid(Ptr<_>, u32, u32)
    ))
    .common(0x00a5_e1f0)
    .inputs(&inputs(&[
        &PASS,
        &[Input::Of(&[0, 1, 6]), Input::Of(&[0, 1, 2, 3])],
    ]))
    .setup(|e, case| {
        pass_stand_ins(e);
        let n = node(e, case.word(0) | 8, case.word(1), case.word(2));
        child_classes(e, n, case.word(1), 0xac, RIGID_SLOTS, case.word(5));
        vec![n, data(e, case, 3), case.word(4)]
    })
    .run()
    .assert_same();
}

#[test]
fn scene_node_update_controllers() {
    Diff::new(entry!(
        0x00a5_e280,
        passes::node_update_controllers(Ptr<_>, u32)
    ))
    .common(0x00a5_e280)
    .inputs(&[
        Input::Of(NODE_FLAGS),
        Input::Of(&[3, 0, 1, 4]),
        Input::Of(DATA_FLAGS),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        pass_stand_ins(e);
        let n = node(e, case.word(0), case.word(1), ONE);
        child_classes(e, n, case.word(1), 0x8c, CONTROLLER_SLOTS, case.word(3));
        vec![n, block(e, 8, &[ONE, case.word(2)])]
    })
    .run()
    .assert_same();
}

#[test]
fn scene_object_update_controllers() {
    Diff::new(entry!(
        0x00a5_a030,
        passes::object_update_controllers(Ptr<_>, Ptr<_>)
    ))
    .common(0x00a5_a030)
    .inputs(&[Input::Of(NODE_FLAGS), Input::Of(DATA_FLAGS)])
    .setup(|e, case| {
        pass_stand_ins(e);
        let n = node(e, case.word(0), 0, ONE);
        vec![n, block(e, 8, &[ONE, case.word(1)])]
    })
    .run()
    .assert_same();
}

#[test]
fn scene_has_transform_controller() {
    // Bit 0: the first controller answers yes; bit 1: the second; 4: no controllers.
    Diff::new(entry!(
        0x00a5_a0e0,
        passes::has_transform_controller(Ptr<_>) -> bool
    ))
    .common(0x00a5_a0e0)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        pass_stand_ins(e);
        let n = node(e, 0, 0, ONE);
        let c1 = e.mem.u32(n + 0xc);
        let c2 = e.mem.u32(c1 + 0x30);
        if case.word(0) & 1 != 0 {
            set_slot(e, c1, 0x9c, YES_FN);
        }
        if case.word(0) & 2 != 0 {
            set_slot(e, c2, 0x9c, YES_FN);
        }
        if case.word(0) == 4 {
            e.mem.set_u32(n + 0xc, 0);
        }
        vec![n]
    })
    .run()
    .assert_same();
}

#[test]
fn scene_has_property_controller() {
    // The property list (an `NiTPointerList` at +0x24: items of next, previous, property) of two
    // properties: 0: the second has a controller; 1: neither has; 2: an empty list; 3: a null
    // property first, then one with a controller.
    Diff::new(entry!(
        0x00a5_a110,
        passes::has_property_controller(Ptr<_>) -> bool
    ))
    .common(0x00a5_a110)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        pass_stand_ins(e);
        let n = object(e, 0x40);
        let controller = object(e, 0x40);
        let with = object(e, 0x40);
        let without = object(e, 0x40);
        if case.word(0) != 1 {
            e.mem.set_u32(with + 0xc, controller);
        }
        let first = if case.word(0) == 3 { 0 } else { without };
        let second = block(e, 0xc, &[0, 0, with]);
        let head = block(e, 0xc, &[second, 0, first]);
        e.mem.set_u32(second + 4, head);
        if case.word(0) != 2 {
            words(e, n + 0x24, &[head, second, 2]);
        }
        vec![n]
    })
    .run()
    .assert_same();
}

#[test]
fn scene_get_controller() {
    // Two controllers whose classes (slot 8: the word at +0x40) are a two-deep chain and a lone
    // record; the class asked for: the base, the derived, the lone, an unrelated one. Or none.
    Diff::new(entry!(
        0x00a5_c570,
        passes::get_controller(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .common(0x00a5_c570)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, case| {
        pass_stand_ins(e);
        let base = block(e, 8, &[0x5100, 0]);
        let derived = block(e, 8, &[0x5200, base]);
        let lone = block(e, 8, &[0x5300, 0]);
        let unrelated = block(e, 8, &[0x5400, 0]);
        let c2 = object(e, 0x48);
        e.mem.set_u32(c2 + 0x40, lone);
        let c1 = object(e, 0x48);
        e.mem.set_u32(c1 + 0x40, derived);
        e.mem.set_u32(c1 + 0x30, c2);
        let n = object(e, 0x40);
        if case.word(1) == 0 {
            e.mem.set_u32(n + 0xc, c1);
        }
        vec![n, [base, derived, lone, unrelated][case.word(0) as usize]]
    })
    .run()
    .assert_same();
}

#[test]
fn scene_property_update() {
    // A property with two controllers, one, or none.
    Diff::new(entry!(0x00a5_d7c0, passes::property_update(Ptr<_>, u32)))
        .common(0x00a5_d7c0)
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Word])
        .setup(|e, case| {
            pass_stand_ins(e);
            let n = node(e, 0, 0, ONE);
            let property = object(e, 0x40);
            match case.word(0) {
                0 => {
                    let c1 = e.mem.u32(n + 0xc);
                    e.mem.set_u32(property + 0xc, c1);
                }
                1 => {
                    let c = object(e, 0x40);
                    e.mem.set_u32(property + 0xc, c);
                }
                _ => {}
            }
            vec![property, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn scene_property_update_particle_controller() {
    // A property whose first controller is the particle system's update controller (slot +0x94
    // holds `NiPSysUpdateCtlr::Update` 00c271c0: the direct arm, the particles family on), a plain
    // one after it; the controller's flags (bit 3 active); the time.
    Diff::new(entry!(0x00a5_d7c0, passes::property_update(Ptr<_>, u32)))
        .common(0x00a5_d7c0)
        .family(&particles::PARTICLES)
        // The update controller's `DontDoUpdate` (the animation family's; `typed_animation` runs it).
        .goes_by_address(&[0x00a3_6250])
        .inputs(&[
            Input::Of(&[0x08, 0, 0x0c, 0x0a]),
            Input::Of(&[ONE, 0, HALF, TWO]),
        ])
        .setup(|e, case| {
            pass_stand_ins(e);
            // The key times' start values the update reads.
            e.map(0x0101_5000, 0x1000);
            e.map(0x010b_e000, 0x1000);
            e.mem.set_u32(0x0101_5f5c, HALF);
            e.mem.set_u32(0x010b_e6a8, TWO);
            // The target (its controller list empty: no emitter controller).
            let target = object(e, 0x100);
            let c = object(e, 0x40);
            set_slot(e, c, 0x94, 0x00c2_71c0);
            e.mem.set_u16(c + 8, case.word(0) as u16);
            e.mem.set_u32(c + 0xc, ONE);
            e.mem.set_u32(c + 0x20, ONE);
            e.mem.set_u32(c + 0x28, THIRD);
            e.mem.set_u32(c + 0x2c, target);
            let plain = object(e, 0x40);
            e.mem.set_u32(c + 0x30, plain);
            let property = object(e, 0x40);
            e.mem.set_u32(property + 0xc, c);
            let time = block(e, 8, &[case.word(1), 0]);
            vec![property, time]
        })
        .run()
        .assert_same();
}

/// The billboard passes' inputs: the node's flags and children, the update's time and flags, the
/// node's own flag word (+0xac), the world bound slot the exe's or a stand-in.
const BILLBOARD: [Input; 6] = [
    Input::Of(NODE_FLAGS),
    Input::Of(&[3, 0]),
    Input::Of(TIMES),
    Input::Of(DATA_FLAGS),
    Input::Of(&[0, 8, 0xffff, 0x0101]),
    Input::Flag,
];

/// A billboard node from [`BILLBOARD`]'s inputs, and its update data.
fn billboard(e: &mut Engine, case: &Case) -> (u32, u32) {
    pass_stand_ins(e);
    let n = node(e, case.word(0), case.word(1), ONE);
    e.mem.set_u16(n + 0xac, case.word(4) as u16);
    e.mem.set_u32(n + 0xb0, 0x1234_5678);
    // The world bound slot (+0xbc) the exe's, which the passes call directly.
    if case.word(5) != 0 {
        set_slot(e, n, 0xbc, 0x00a7_e630);
    }
    (n, block(e, 8, &[case.word(2), case.word(3)]))
}

#[test]
fn scene_billboard_update_selected() {
    Diff::new(entry!(
        0x00a7_da80,
        passes::billboard_update_selected(Ptr<_>, Ptr<_>, u32)
    ))
    .common(0x00a7_da80)
    // The exe's world bound (one input) reaches the C runtime's square root, run in its own tests.
    .goes_by_address(&[0x00ec_6040])
    .inputs(&BILLBOARD)
    .setup(|e, case| {
        let (n, d) = billboard(e, case);
        vec![n, d, 1]
    })
    .run()
    .assert_same();
}

#[test]
fn scene_billboard_update_downward() {
    Diff::new(entry!(
        0x00a7_dae0,
        passes::billboard_update_downward(Ptr<_>, Ptr<_>, u32)
    ))
    .common(0x00a7_dae0)
    // The exe's world bound (one input) reaches the C runtime's square root, run in its own tests.
    .goes_by_address(&[0x00ec_6040])
    .inputs(&BILLBOARD)
    .setup(|e, case| {
        let (n, d) = billboard(e, case);
        vec![n, d, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn scene_billboard_update_rigid() {
    Diff::new(entry!(
        0x00a7_dab0,
        passes::billboard_update_rigid(Ptr<_>, Ptr<_>, u32)
    ))
    .common(0x00a7_dab0)
    // The exe's world bound (one input) reaches the C runtime's square root, run in its own tests.
    .goes_by_address(&[0x00ec_6040])
    .inputs(&BILLBOARD)
    .setup(|e, case| {
        let (n, d) = billboard(e, case);
        vec![n, d, 6]
    })
    .run()
    .assert_same();
}

#[test]
fn scene_fade_update_selected() {
    // The node's flags and children, the time, the fading byte, the check's answer, the first
    // child's controller: none, one of the cast's class (a chain to `011f36ac`), one of another.
    Diff::new(entry!(
        0x00b4_ea20,
        passes::fade_update_selected(Ptr<_>, Ptr<_>, u32)
    ))
    .common(0x00b4_ea20)
    .inputs(&[
        Input::Of(NODE_FLAGS),
        Input::Of(&[3, 0, 1]),
        Input::Of(TIMES),
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 1, 2]),
    ])
    .max_cases(400)
    .setup(|e, case| {
        pass_stand_ins(e);
        let n = node(e, case.word(0) | 8, case.word(1), ONE);
        e.mem.set_u8(0x011a_d7b4, case.word(3) as u8);
        e.mem.set_u32(n + 0xb4, case.word(4));
        e.mem.set_u32(n + 0xc0, 0x1234_5678);
        let first = e.mem.u32(e.mem.u32(n + 0xa0));
        if first != 0 && case.word(5) != 0 {
            let class = if case.word(5) == 1 {
                block(e, 8, &[0x5500, 0x011f_36ac])
            } else {
                block(e, 8, &[0x5600, 0])
            };
            let c = object(e, 0x48);
            e.mem.set_u32(c + 0x40, class);
            e.mem.set_u32(first + 0xc, c);
        }
        vec![n, block(e, 8, &[case.word(2), 0]), 2]
    })
    .run()
    .assert_same();
}

#[test]
fn scene_pre_attach_update() {
    // The object's downward class (slot +0xa4) and flags, the data's flags.
    Diff::new(entry!(
        0x00a5_9cc0,
        passes::pre_attach_update(Ptr<_>, Ptr<_>, Ptr<_>)
    ))
    .common(0x00a5_9cc0)
    .inputs(&[
        Input::Of(DOWNWARD_SLOTS),
        Input::Of(NODE_FLAGS),
        Input::Of(DATA_FLAGS),
    ])
    .setup(|e, case| {
        pass_stand_ins(e);
        let n = node(e, case.word(1), 2, ONE);
        if case.word(0) != 0 {
            set_slot(e, n, 0xa4, case.word(0));
        }
        let parent = node(e, 0, 0, ONE);
        vec![n, parent, block(e, 8, &[ONE, case.word(2)])]
    })
    .run()
    .assert_same();
}

#[test]
fn scene_post_attach_update() {
    // The parent's upward slot a stand-in or `NiNode`'s (with a parent of its own or none).
    Diff::new(entry!(0x00a5_9cf0, passes::post_attach_update(Ptr<_>)))
        .common(0x00a5_9cf0)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            pass_stand_ins(e);
            let n = node(e, 0, 0, ONE);
            let parent = node(e, 0x0008_0000, 3, ONE);
            e.mem.set_u32(n + 0x18, parent);
            if case.word(0) != 0 {
                set_slot(e, parent, 0xfc, 0x00a5_db30);
            }
            if case.word(0) == 2 {
                let grandparent = node(e, 0, 0, ONE);
                e.mem.set_u32(parent + 0x18, grandparent);
            }
            vec![n]
        })
        .run()
        .assert_same();
}

#[test]
fn scene_attach_parent() {
    // An old parent or none; the new parent.
    Diff::new(entry!(0x00a5_9d00, passes::attach_parent(Ptr<_>, Ptr<_>)))
        .common(0x00a5_9d00)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            pass_stand_ins(e);
            let n = node(e, 0, 0, ONE);
            if case.word(0) != 0 {
                let old = node(e, 0, 0, ONE);
                e.mem.set_u32(n + 0x18, old);
            }
            let parent = node(e, 0, 0, ONE);
            vec![n, parent]
        })
        .run()
        .assert_same();
}

/// `NiNode`'s selected pass with children of every class the scene family takes on slots +0xa8
/// and +0xac: each child's pass a Rust call when the family is on.
#[test]
fn update_selected_downward_scene_children() {
    Diff::new(entry!(
        0x00a5_ded0,
        scene::update_selected_downward(Ptr<_>, u32, u32)
    ))
    .common(0x00a5_ded0)
    .inputs(&inputs(&[
        &PASS,
        &[Input::Of(&[0, 1, 6]), Input::Of(&[0, 1, 2, 3, 4])],
    ]))
    .setup(|e, case| {
        pass_stand_ins(e);
        let n = node(e, case.word(0) | 8, case.word(1), case.word(2));
        child_classes(e, n, case.word(1), 0xa8, SELECTED_SLOTS, case.word(5));
        child_classes(e, n, case.word(1), 0xac, RIGID_SLOTS, case.word(5));
        vec![n, data(e, case, 3), case.word(4)]
    })
    .run()
    .assert_same();
}

/// `NiNode`'s transform-and-bounds pass with children of every class the scene family takes on
/// slot +0xc0, and its own world data slot `NiAVObject`'s or not.
#[test]
fn update_transform_and_bounds_scene_children() {
    Diff::new(entry!(
        0x00a5_e0b0,
        scene::update_transform_and_bounds(Ptr<_>, u32)
    ))
    .common(0x00a5_e0b0)
    .inputs(&inputs(&[&PASS, &[Input::Of(&[0, 1, 2]), Input::Flag]]))
    .setup(|e, case| {
        pass_stand_ins(e);
        let n = node(e, case.word(0), case.word(1), case.word(2));
        child_classes(e, n, case.word(1), 0xc0, BOUNDS_SLOTS, case.word(4));
        if case.word(5) != 0 {
            set_slot(e, n, 0xb8, 0x00a6_8c60);
        }
        vec![n, data(e, case, 3)]
    })
    .run()
    .assert_same();
}

// ---- The scene lane's third batch: the point helpers and BSMasterParticleSystem ----

#[test]
fn divided() {
    // One operation on two floats at a time: bit for bit on both words, every input.
    for word in [OTHER_THREADS, MAIN_THREAD] {
        Diff::new(entry!(
            0x0053_d280,
            math::divided(Ptr<_>, Ptr<_>, f32) -> Ptr<_>
        ))
        .common(0x0053_d280)
        .control_words(&[word])
        .allow_nan_payloads()
        .inputs(&inputs(&[&P3, &[Input::F32]]))
        .setup(|e, case| {
            stand_ins(e);
            vec![point(e, case, 0), e.mem.alloc(0xc), bits(case, 3)]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn make_identity() {
    Diff::new(entry!(0x00a8_6bf0, math::make_identity(Ptr<_>)))
        .common(0x00a8_6bf0)
        .inputs(&[Input::F32, Input::F32])
        .setup(|e, case| {
            stand_ins(e);
            words(e, 0x011f_426c, &[bits(case, 0), HALF, MINUS_ONE]);
            vec![transform(e, case, 0)]
        })
        .run()
        .assert_same();
}

#[test]
fn clamped_acos() {
    // Below, at and above both ends, NaNs, and values inside; pi a signalling NaN or not.
    Diff::new(entry!(0x00a5_8510, math::clamped_acos(f32) -> f32))
        .common(0x00a5_8510)
        .allow_nan_payloads()
        .inputs(&[
            Input::Of(&[
                ONE,
                MINUS_ONE,
                0,
                HALF,
                0xbf00_0000,
                0x3f7f_ffff,
                0xbf7f_ffff,
                0x3f80_0001,
                0xbf80_0001,
                0x7fc0_0000,
                0x7fa0_0000,
                0xffc0_0000,
                0x7f80_0000,
                0xff80_0000,
            ]),
            Input::Flag,
        ])
        .setup(|e, case| {
            stand_ins(e);
            e.map(0x0101_a000, 0x1000);
            e.map(0x0109_a000, 0x1000);
            e.mem.set_u64(0x0101_a6b0, (-1.0f64).to_bits());
            let pi = if case.word(1) != 0 {
                0x7fa0_0001
            } else {
                0x4049_0fdb
            };
            e.mem.set_u32(0x0109_afc0, pi);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

/// `00c5bfb0` (`thiscall(list, out, cursor)`) standing in: the cursor's node unlinked from the list
/// (head, tail and count kept), its item into `out`, the cursor moved to the next node.
const LIST_REMOVE_AT: u32 = 0x00c5_bfb0;
/// `005e03d0` and `00c4c8d0` on the child array: logged.
const ARRAY_RESET: u32 = 0x005e_03d0;
const ARRAY_ADD: u32 = 0x00c4_c8d0;

fn list_remove_at(e: &mut Engine, a: &[u32]) -> Ret {
    let (list, out, cursor) = (a[0], a[1], a[2]);
    let node = e.mem.u32(cursor);
    log(e, 0xbfb0, node);
    let (next, previous) = (e.mem.u32(node), e.mem.u32(node + 4));
    if previous != 0 {
        e.mem.set_u32(previous, next);
    } else {
        e.mem.set_u32(list, next);
    }
    if next != 0 {
        e.mem.set_u32(next + 4, previous);
    } else {
        e.mem.set_u32(list + 4, previous);
    }
    let count = e.mem.u32(list + 8).wrapping_sub(1);
    e.mem.set_u32(list + 8, count);
    e.mem.set_u32(out, e.mem.u32(node + 8));
    e.mem.set_u32(cursor, next);
    ret(out)
}

/// The shape of a master system's world ([`master_system`]).
#[derive(Clone, Copy, Default)]
struct Master {
    /// The node's flags.
    flags: u32,
    /// How many emitters the list holds (0-3) and their kinds (two bits each: bit 0 held only by the
    /// list, bit 1 flag bit 0 set).
    emitters: u32,
    kinds: u32,
    /// The most kept, and the cursor: unset, at the head or at the second node.
    maximum: u32,
    cursor: u32,
    /// The child systems (one null) and their data: bit `i` an active count of 2 (else 0), bit
    /// `i + 2` the particles' slot 0x90 (`00a923a0`, else a stand-in answering 0).
    children: u32,
    active: u32,
    /// The system's time (+0xdc): 0 for 0.5.
    time: u32,
}

/// `BSMasterParticleSystem`'s world: a node of 0xe0 bytes (its node part from [`node`]) with an
/// emitter list, the active count 7 before the clearing, a child array, its time 0.5.
fn master_system(e: &mut Engine, s: Master) -> u32 {
    pass_stand_ins(e);
    e.register(LIST_REMOVE_AT, list_remove_at);
    e.register(ARRAY_RESET, |e, a| {
        log(e, 0x03d0, a[0]);
        ret(0)
    });
    e.register(ARRAY_ADD, |e, a| {
        log(e, 0xc8d0, a[0]);
        let element = e.mem.u32(a[1]);
        log(e, 0xc8d1, element);
        ret(0)
    });
    let n = node(e, s.flags, 3, ONE);
    let m = e.mem.alloc(0xe0);
    for k in (0..0xc4).step_by(4) {
        let w = e.mem.u32(n + k);
        e.mem.set_u32(m + k, w);
    }
    let mut nodes = Vec::new();
    for i in 0..s.emitters {
        let emitter = object(e, 0x40);
        let kind = (s.kinds >> (2 * i)) & 3;
        e.mem
            .set_u32(emitter + 4, if kind & 1 != 0 { 1 } else { 2 });
        e.mem.set_u32(emitter + 0x30, kind >> 1);
        nodes.push(block(e, 0xc, &[0, 0, emitter]));
    }
    for i in 0..nodes.len() {
        let next = nodes.get(i + 1).copied().unwrap_or(0);
        let previous = if i == 0 { 0 } else { nodes[i - 1] };
        e.mem.set_u32(nodes[i], next);
        e.mem.set_u32(nodes[i] + 4, previous);
    }
    e.mem.set_u32(m + 0xac, nodes.first().copied().unwrap_or(0));
    e.mem.set_u32(m + 0xb0, nodes.last().copied().unwrap_or(0));
    e.mem.set_u32(m + 0xb4, s.emitters);
    e.mem.set_u16(m + 0xb8, 7);
    e.mem.set_u16(m + 0xba, s.maximum as u16);
    let start = match s.cursor {
        1 => nodes.first().copied().unwrap_or(0),
        2 => nodes.get(1).copied().unwrap_or(0),
        _ => 0,
    };
    e.mem.set_u32(m + 0xc0, start);
    let base = e.mem.alloc(4 * s.children.max(1));
    for i in 0..s.children {
        let child = if i == 1 {
            0
        } else {
            let c = object(e, 0xe0);
            let data = object(e, 0x60);
            if (s.active >> (i + 2)) & 1 != 0 {
                set_slot(e, data, 0x90, 0x00a9_23a0);
            }
            let count = if (s.active >> i) & 1 != 0 { 2 } else { 0 };
            e.mem.set_u16(data + 0x50, count);
            e.mem.set_u16(data + 8, 5 + i as u16);
            e.mem.set_u32(c + 0xb8, data);
            e.mem.set_u32(c + 0xd0, 0x1000 + i);
            c
        };
        e.mem.set_u32(base + 4 * i, child);
    }
    e.mem.set_u32(m + 0xd0, base);
    e.mem.set_u16(m + 0xd6, s.children as u16);
    e.mem
        .set_u32(m + 0xdc, if s.time != 0 { s.time } else { HALF });
    m
}

trait MasterSystem {
    /// The master system's tests' families: [`Common::common`]'s, with the particles' active count
    /// (the draw family's) and the pointer list's `RemoveAll` (the scene node family's) by address
    /// to their translations.
    fn master(self, function: u32) -> Diff;
}

impl MasterSystem for Diff {
    fn master(self, function: u32) -> Diff {
        self.common(function)
            .goes_by_address(&[0x00a9_23a0, 0x00a6_69e0, 0x00e7_4d40])
    }
}

/// The emitters (0-3), their kinds, the most kept, the cursor.
const EMITTERS: [Input; 4] = [
    Input::Of(&[0, 1, 2, 3]),
    Input::Of(&[
        0, 0b01_01_01, 0b10_00_11, 0b00_10_01, 0b11_11_11, 0b01_00_10,
    ]),
    Input::Of(&[0, 1, 2]),
    Input::Of(&[0, 1, 2]),
];
/// The children (0-4) and their active counts and slots.
const CHILDREN: [Input; 2] = [
    Input::Of(&[0, 1, 3, 4]),
    Input::Of(&[0, 0b11_1101, 0b100, 0b01_0001, 0b1101, 0b10_0101, 0b11_1111]),
];

#[test]
fn master_child_has_active_particles() {
    Diff::new(entry!(
        0x00c5_eb90,
        engine_typed::scene::master::child_has_active_particles(Ptr<_>) -> bool
    ))
    .master(0x00c5_eb90)
    .inputs(&CHILDREN)
    .setup(|e, case| {
        let s = Master {
            children: case.word(0),
            active: case.word(1),
            ..Master::default()
        };
        vec![master_system(e, s)]
    })
    .run()
    .assert_same();
}

#[test]
fn master_clear_unreferenced_emitters() {
    Diff::new(entry!(
        0x00c5_e080,
        engine_typed::scene::master::clear_unreferenced_emitters(Ptr<_>)
    ))
    .master(0x00c5_e080)
    .inputs(&EMITTERS)
    .setup(|e, case| {
        let s = Master {
            emitters: case.word(0),
            kinds: case.word(1),
            maximum: case.word(2),
            cursor: case.word(3),
            ..Master::default()
        };
        vec![master_system(e, s)]
    })
    .run()
    .assert_same();
}

/// The three passes' world: every emitter and child shape, the node's flags, the data's flags.
fn master_pass_world(e: &mut Engine, case: &Case) -> Vec<u32> {
    let s = Master {
        emitters: case.word(0),
        kinds: case.word(1),
        maximum: case.word(2),
        cursor: case.word(3),
        children: case.word(4),
        active: case.word(5),
        flags: case.word(6),
        time: case.word(9),
    };
    let m = master_system(e, s);
    // The update time from [`TIMES`] (a signalling NaN among them), the data's flags.
    let d = block(e, 8, &[case.word(8), case.word(7) & 0xffff]);
    vec![m, d, 0x11]
}

fn master_pass_inputs() -> Vec<Input> {
    inputs(&[
        &EMITTERS,
        &CHILDREN,
        &[Input::Of(NODE_FLAGS), Input::Of(DATA_FLAGS)],
        &[Input::Of(TIMES), Input::Of(SYSTEM_TIMES)],
    ])
}

#[test]
fn master_update_downward() {
    Diff::new(entry!(
        0x00c5_e350,
        engine_typed::scene::master::update_downward(Ptr<_>, Ptr<_>, u32)
    ))
    .master(0x00c5_e350)
    .inputs(&master_pass_inputs())
    .max_cases(300)
    .setup(master_pass_world)
    .run()
    .assert_same();
}

#[test]
fn master_update_selected() {
    Diff::new(entry!(
        0x00c5_e3d0,
        engine_typed::scene::master::update_selected(Ptr<_>, Ptr<_>, u32)
    ))
    .master(0x00c5_e3d0)
    .inputs(&master_pass_inputs())
    .max_cases(300)
    .setup(master_pass_world)
    .run()
    .assert_same();
}

#[test]
fn master_update_rigid() {
    Diff::new(entry!(
        0x00c5_e450,
        engine_typed::scene::master::update_rigid(Ptr<_>, Ptr<_>, u32)
    ))
    .master(0x00c5_e450)
    .inputs(&master_pass_inputs())
    .max_cases(300)
    .setup(master_pass_world)
    .run()
    .assert_same();
}

/// The master's children (from [`node`]) made, two bits of `shape` each, particle geometries (slot
/// 0x30 answering 1) or nodes (slot 0xc answering themselves) with two children of their own, the
/// first a particle geometry, the second null.
fn particle_tree(e: &mut Engine, m: u32, shape: u32) {
    e.register(AS_SELF, |e, a| {
        log(e, 0x1f00, a[0]);
        ret(a[0])
    });
    let base = e.mem.u32(m + 0xa0);
    let count = u32::from(e.mem.u16(m + 0xa6));
    for i in 0..count {
        let child = e.mem.u32(base + 4 * i);
        if child == 0 {
            continue;
        }
        match (shape >> (2 * i)) & 3 {
            1 => set_slot(e, child, 0x30, YES_FN),
            2 => {
                set_slot(e, child, 0xc, AS_SELF);
                let leaf = object(e, 0xc4);
                set_slot(e, leaf, 0x30, YES_FN);
                let inner = block(e, 8, &[leaf, 0]);
                e.mem.set_u32(child + 0xa0, inner);
                e.mem.set_u16(child + 0xa6, 2);
            }
            _ => {}
        }
    }
}

/// The child list's shapes ([`particle_tree`]).
const TREES: &[u32] = &[0, 0b01, 0b10_00_01, 0b10_10_10, 0b01_00_10];

#[test]
fn master_particle_system_list() {
    Diff::new(entry!(
        0x00c5_de70,
        engine_typed::scene::master::update_particle_system_list(Ptr<_>)
    ))
    .master(0x00c5_de70)
    .inputs(&[Input::Of(TREES)])
    .setup(|e, case| {
        let m = master_system(e, Master::default());
        particle_tree(e, m, case.word(0));
        set_slot(e, m, 0xc, AS_SELF);
        vec![m]
    })
    .run()
    .assert_same();
}

#[test]
fn master_collect() {
    // The tree; the walk from nothing, the master itself, or its first child.
    Diff::new(entry!(
        0x00c5_e280,
        engine_typed::scene::master::collect(Ptr<_>, Ptr<_>, Ptr<_>)
    ))
    .master(0x00c5_e280)
    .inputs(&[Input::Of(TREES), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let m = master_system(e, Master::default());
        particle_tree(e, m, case.word(0));
        set_slot(e, m, 0xc, AS_SELF);
        let start = match case.word(1) {
            0 => 0,
            1 => m,
            _ => e.mem.u32(e.mem.u32(m + 0xa0)),
        };
        vec![m, start, m + 0xcc]
    })
    .run()
    .assert_same();
}

/// The children marks' and counts' world: emitters and children as the case says.
fn master_counts_world(e: &mut Engine, case: &Case) -> u32 {
    let s = Master {
        emitters: case.word(0),
        children: case.word(1),
        active: case.word(2),
        ..Master::default()
    };
    master_system(e, s)
}

#[test]
fn master_mark_children() {
    Diff::new(entry!(
        0x00c5_dea0,
        engine_typed::scene::master::mark_children(Ptr<_>)
    ))
    .master(0x00c5_dea0)
    .inputs(&inputs(&[&EMITTERS[..1], &CHILDREN]))
    .setup(|e, case| vec![master_counts_world(e, case)])
    .run()
    .assert_same();
}

#[test]
fn master_counts() {
    Diff::new(entry!(
        0x00c5_df00,
        engine_typed::scene::master::counts(Ptr<_>, Ptr<_>)
    ))
    .master(0x00c5_df00)
    .inputs(&inputs(&[&EMITTERS[..1], &CHILDREN]))
    .setup(|e, case| {
        let m = master_counts_world(e, case);
        vec![m, e.mem.alloc(0x18)]
    })
    .run()
    .assert_same();
}

#[test]
fn master_multi_target_emitter() {
    // The controllers: none, one, three; which one (if any) is the multi-target emitter.
    Diff::new(entry!(
        0x00c5_e010,
        engine_typed::scene::master::has_multi_target_emitter(Ptr<_>) -> bool
    ))
    .master(0x00c5_e010)
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        let o = object(e, 0x40);
        let mut next = 0;
        for i in (0..case.word(0)).rev() {
            let c = object(e, 0x44);
            let rtti = if i + 1 == case.word(1) {
                0x0120_3340
            } else {
                0x0120_3344
            };
            e.mem.set_u32(c + 0x40, rtti);
            e.mem.set_u32(c + 0x30, next);
            next = c;
        }
        e.mem.set_u32(o + 0xc, next);
        vec![o]
    })
    .run()
    .assert_same();
}

/// The master system in the scene family's slot dispatch: a node whose children's downward,
/// selected and rigid slots hold the master system's passes.
#[test]
fn master_in_the_walk() {
    // NiNode's downward pass, its selected pass and its rigid pass over a master system child (its
    // flags: selective, selective and rigid, neither), each reaching the master's own pass directly.
    Diff::new(entry!(
        0x00a5_dd70,
        scene::update_downward(Ptr<_>, u32, u32)
    ))
    .common(0x00a5_dd70)
    .goes_by_address(&[0x00a9_23a0, 0x00a6_69e0])
    .inputs(&master_walk_inputs())
    .max_cases(120)
    .setup(master_walk_world)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a5_ded0,
        scene::update_selected_downward(Ptr<_>, u32, u32)
    ))
    .common(0x00a5_ded0)
    .goes_by_address(&[0x00a9_23a0, 0x00a6_69e0])
    .inputs(&master_walk_inputs())
    .max_cases(120)
    .setup(master_walk_world)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a5_e1f0,
        passes::node_update_rigid(Ptr<_>, u32, u32)
    ))
    .common(0x00a5_e1f0)
    .goes_by_address(&[0x00a9_23a0, 0x00a6_69e0])
    .inputs(&master_walk_inputs())
    .max_cases(120)
    .setup(master_walk_world)
    .run()
    .assert_same();
}

/// [`master_in_the_walk`]'s inputs: two emitters, the children, the data's flags, the master's flags.
fn master_walk_inputs() -> Vec<Input> {
    inputs(&[
        &EMITTERS[..2],
        &CHILDREN,
        &[Input::Of(DATA_FLAGS), Input::Of(&[2, 0x12, 0])],
    ])
}

/// A node whose second child is a master particle system with the exe's three passes in its slots.
fn master_walk_world(e: &mut Engine, case: &Case) -> Vec<u32> {
    let s = Master {
        emitters: case.word(0),
        kinds: case.word(1),
        children: case.word(2),
        active: case.word(3),
        flags: case.word(5),
        ..Master::default()
    };
    let m = master_system(e, s);
    for (slot, pass) in [
        (0xa4, 0x00c5_e350),
        (0xa8, 0x00c5_e3d0),
        (0xac, 0x00c5_e450),
    ] {
        set_slot(e, m, slot, pass);
    }
    let n = node(e, 0, 3, ONE);
    let base = e.mem.u32(n + 0xa0);
    e.mem.set_u32(base + 4, m);
    vec![n, data(e, case, 4), 0]
}

/// The block allocation and frees the child array and the destructors call: logged, the allocation
/// a new block; and what `NiNode`'s destructor body (the scene family's `00a5e930`) calls past this
/// family: the child block's free, the property list's `RemoveAll`, `NiObjectNET`'s body, and
/// `NiNode`'s vtable.
fn master_frees(e: &mut Engine) {
    e.register(0x00aa_1070, |e, a| {
        log(e, 0x1070, a[0]);
        ret(e.mem.alloc(a[0].max(4)))
    });
    e.register(0x00aa_10f0, logged_free::<0x10f0>);
    e.register(0x00aa_4060, logged_free::<0x4060>);
    e.register(0x00aa_1460, logged_free::<0x1460>);
    e.register(0x004b_0220, logged_free::<0x0220>);
    e.register(0x004a_4650, logged_free::<0x4650>);
    e.register(0x00a5_c240, logged_free::<0xc240>);
    // `NiNode`'s vtable, which that body stores before it detaches each child through +0xec: the
    // slots stand-ins.
    e.map(0x0109_b000, 0x1000);
    for s in (0..0x120).step_by(4) {
        e.mem.set_u32(0x0109_b5ac + s, VT_FN + s);
    }
}

/// A free (or a destructor body): its first two arguments logged under `TAG`, answers 0.
fn logged_free<const TAG: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, TAG, a[0]);
    log(e, TAG | 0x8000, a.get(1).copied().unwrap_or(0));
    ret(0)
}

#[test]
fn master_child_array() {
    // The constructor's most and growth (none, some, the top bit), the destructors' flags.
    Diff::new(entry!(
        0x00c5_ec10,
        engine_typed::scene::master::array_new(Ptr<_>, u16, u16) -> Ptr<_>
    ))
    .master(0x00c5_ec10)
    .inputs(&[Input::Of(&[0, 1, 5, 0x8001]), Input::Of(&[0, 2, 0xffff])])
    .setup(|e, case| {
        stand_ins(e);
        master_frees(e);
        vec![block(e, 0x10, &[7, 7, 7, 7]), case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
    let array = |e: &mut Engine| {
        stand_ins(e);
        master_frees(e);
        let elements = e.mem.alloc(8);
        block(e, 0x10, &[7, elements, 0x0002_0004, 0x0001_0001])
    };
    Diff::new(entry!(
        0x00c5_eb60,
        engine_typed::scene::master::array_drop(Ptr<_>)
    ))
    .master(0x00c5_eb60)
    .inputs(&[Input::Flag])
    .setup(move |e, _| vec![array(e)])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c5_eca0,
        engine_typed::scene::master::array_delete(Ptr<_>, u32) -> Ptr<_>
    ))
    .master(0x00c5_eca0)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(move |e, case| vec![array(e), case.word(0)])
    .run()
    .assert_same();
}

#[test]
fn master_destructors() {
    // The children (their slots nulled), the deleting destructor's flags.
    let world = |e: &mut Engine, case: &Case| {
        let s = Master {
            children: case.word(0),
            active: 0b11_1101,
            ..Master::default()
        };
        let m = master_system(e, s);
        master_frees(e);
        m
    };
    Diff::new(entry!(
        0x00c5_db90,
        engine_typed::scene::master::destruct(Ptr<_>)
    ))
    .master(0x00c5_db90)
    .inputs(&CHILDREN[..1])
    .setup(move |e, case| vec![world(e, case)])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c5_eb20,
        engine_typed::scene::master::delete(Ptr<_>, u32) -> Ptr<_>
    ))
    .master(0x00c5_eb20)
    .inputs(&[CHILDREN[0], Input::Of(&[0, 1, 3])])
    .setup(move |e, case| vec![world(e, case), case.word(1)])
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

// ---- misc-018: the array adds, the calendar, the game settings and a folded identity ----

/// The array `Add`s read the 16-bit count at `+0xa` and pass it to their instance's set-at-grow.
#[test]
fn misc_018_array_adds() {
    let add = |callee: u32| {
        move |e: &mut Engine, case: &Case| {
            e.register_double(callee, |_, a| ret(a[1]));
            let this = e.mem.alloc(0x10);
            e.mem.set_u16(this + 0xa, case.word(0) as u16);
            vec![this, case.word(1)]
        }
    };
    Diff::new(entry!(
        0x0086_93c0,
        misc_018::fn_008693c0(Ptr<_>, u32) -> u32
    ))
    .family(&dispatch::DISPATCH)
    .inputs(&[Input::Word, Input::Word])
    .max_cases(16)
    .setup(add(0x0086_9640))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0086_93f0,
        misc_018::fn_008693f0(Ptr<_>, u32) -> u32
    ))
    .family(&dispatch::DISPATCH)
    .inputs(&[Input::Word, Input::Word])
    .max_cases(16)
    .setup(add(0x0086_9680))
    .run()
    .assert_same();
}

/// The calendar's getters: a days-passed global (or none), the two double constants, the floor
/// helper, the weekday table and the setting string.
#[test]
fn misc_018_calendar() {
    let world = |e: &mut Engine, case: &Case| {
        let global = e.mem.alloc(0x28);
        e.mem.set_f32(global + 0x24, case.f32(0));
        let calendar = e.mem.alloc(0x20);
        if case.word(1) & 1 != 0 {
            e.mem.set_u32(calendar + 0x10, global);
        }
        e.register_double(0x0052_6ac0, |e, a| e.mem.f32(a[0] + 0x24).into_ret());
        e.map(0x0103_56d8, 8);
        e.mem.set_f64(0x0103_56d8, 24.0);
        e.map(0x0101_2638, 8);
        e.mem.set_f64(0x0101_2638, 60.0);
        e.register_double(0x0040_6cc0, |_, a| f32::from_bits(a[0]).floor().into_ret());
        e.map(0x0118_95b8, 28);
        for day in 0..7u32 {
            e.mem.set_u32(0x0118_95b8 + 4 * day, 0x0900_0000 + day);
        }
        e.register_double(0x0040_3df0, |_, a| ret(a[0] + 0x100));
        vec![calendar]
    };
    let inputs = &[Input::F32, Input::Flag];
    Diff::new(entry!(0x0086_7de0, misc_018::fn_00867de0(Ptr<_>) -> u32))
        .family(&dispatch::DISPATCH)
        .inputs(inputs)
        .max_cases(16)
        .setup(world)
        .run()
        .assert_same();
    Diff::new(entry!(0x0086_7e30, misc_018::fn_00867e30(Ptr<_>) -> u32))
        .family(&dispatch::DISPATCH)
        .other_threads()
        .inputs(inputs)
        .max_cases(16)
        .setup(world)
        .run()
        .assert_same();
    Diff::new(entry!(0x0086_7ea0, misc_018::fn_00867ea0(Ptr<_>) -> f32))
        .family(&dispatch::DISPATCH)
        .other_threads()
        .inputs(inputs)
        .max_cases(16)
        .setup(world)
        .run()
        .assert_same();
    Diff::new(entry!(0x0086_7ef0, misc_018::fn_00867ef0(Ptr<_>) -> u32))
        .family(&dispatch::DISPATCH)
        .inputs(inputs)
        .max_cases(16)
        .setup(world)
        .run()
        .assert_same();
    Diff::new(entry!(0x0086_7f10, misc_018::fn_00867f10(Ptr<_>) -> u32))
        .family(&dispatch::DISPATCH)
        .inputs(inputs)
        .max_cases(16)
        .setup(world)
        .run()
        .assert_same();
}

/// The `NiTArray` set-at-grow: it grows only past the size, with the growth step.
#[test]
fn misc_018_set_at_grow() {
    Diff::new(entry!(
        0x0047_0000,
        misc_018::ni_t_array_set_at_grow(Ptr<_>, u32, u32) -> u32
    ))
    .family(&dispatch::DISPATCH)
    .inputs(&[Input::Word, Input::Word])
    .max_cases(16)
    .setup(|e, case| {
        e.register_double(0x0096_ad30, |_, _| Ret::default());
        e.register_double(0x0096_ae90, |_, _| Ret::default());
        let this = e.mem.alloc(0x10);
        e.mem.set_u16(this + 8, (case.word(0) & 7) as u16);
        e.mem.set_u16(this + 0xe, (case.word(1) & 3) as u16);
        vec![this, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

/// The setting collection's file word: kept, cleared, tested, reset.
#[test]
fn misc_018_setting_file_word() {
    Diff::new(entry!(0x004f_8a60, misc_018::fn_004f8a60(Ptr<_>, u32)))
        .family(&dispatch::DISPATCH)
        .inputs(&[Input::Word])
        .max_cases(16)
        .setup(|e, case| {
            e.register_double(0x004f_8ac0, |_, _| Ret::default());
            vec![e.mem.alloc(0x110), case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004f_89a0,
        misc_018::game_setting_collection_close(Ptr<_>) -> bool
    ))
    .family(&dispatch::DISPATCH)
    .inputs(&[Input::Word])
    .max_cases(8)
    .setup(|e, case| {
        let this = e.mem.alloc(0x110);
        e.mem.set_u32(this + 0x108, case.word(0));
        vec![this]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004f_8980,
        misc_018::fn_004f8980(Ptr<_>, u32) -> bool
    ))
    .family(&dispatch::DISPATCH)
    .inputs(&[Input::Word, Input::Word])
    .max_cases(16)
    .setup(|e, case| {
        let this = e.mem.alloc(0x110);
        e.mem.set_u32(this + 0x108, case.word(0));
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x004f_8940, misc_018::fn_004f8940(Ptr<_>) -> u32))
        .family(&dispatch::DISPATCH)
        .inputs(&[Input::Word])
        .max_cases(16)
        .setup(|e, case| {
            e.register_double(0x00c3_3090, |_, a| a[0].into_ret());
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this + 8, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

/// `ReadSetting`: a file or none, the `DATA` chunk or another, each setting type.
#[test]
fn misc_018_read_setting() {
    let world = |e: &mut Engine, case: &Case| {
        let chunk = case.word(1);
        let kind = case.word(2);
        e.register_double(0x0047_26f0, |_, _| Ret::default());
        e.register_double(0x0047_26b0, move |_, _| {
            if chunk & 1 != 0 {
                0x4154_4144u32
            } else {
                0x4c4c_554eu32
            }
            .into_ret()
        });
        e.register_double(0x00c3_3090, move |_, _| (kind % 8).into_ret());
        e.register_double(0x0047_27f0, |_, _| 1u32.into_ret());
        e.register_double(0x0040_1660, |_, _| 0x20u32.into_ret());
        e.register_double(0x0047_2890, |e, a| {
            e.mem.set_cstr(a[1], b"text");
            1u32.into_ret()
        });
        e.register_double(0x00c3_3170, |_, _| Ret::default());
        let this = e.mem.alloc(0x110);
        if case.word(0) & 1 != 0 {
            e.mem.set_u32(this + 0x108, 0x5000);
        }
        vec![this, e.mem.alloc(0xc)]
    };
    Diff::new(entry!(
        0x004f_8860,
        misc_018::game_setting_collection_read_setting(Ptr<_>, Ptr<_>) -> u8
    ))
    .family(&dispatch::DISPATCH)
    .inputs(&[Input::Flag, Input::Flag, Input::Word])
    .max_cases(32)
    .setup(world)
    .run()
    .assert_same();
}

/// `ReadSetting_ov2`: a found setting is read through the vtable, then the done slot runs.
#[test]
fn misc_018_read_setting_ov2() {
    Diff::new(entry!(
        0x004f_89c0,
        misc_018::game_setting_collection_read_setting_ov2(Ptr<_>, u32, u32) -> u8
    ))
    .family(&dispatch::DISPATCH)
    .inputs(&[Input::Word, Input::Word])
    .max_cases(16)
    .setup(|e, case| {
        e.register_double(0x004f_8ac0, |_, _| Ret::default());
        e.register_double(0x0046_4f30, |_, a| a[0].into_ret());
        e.register_double(0x004f_8a30, move |_, a| {
            if a[1] & 1 != 0 { 0x4440u32 } else { 0 }.into_ret()
        });
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x14, 0x0123_9000);
        e.mem.set_u32(vtable + 0x1c, 0x0123_9010);
        e.register_double(0x0123_9000, |_, _| 1u32.into_ret());
        e.register_double(0x0123_9010, |_, _| Ret::default());
        let this = e.mem.alloc(0x110);
        e.mem.set_u32(this, vtable);
        vec![this, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

/// `GetViewerStrings`: the title and the total, each added through its stack word.
#[test]
fn misc_018_get_viewer_strings() {
    Diff::new(entry!(
        0x004f_8800,
        misc_018::game_setting_collection_get_viewer_strings(Ptr<_>, u32) -> u32
    ))
    .family(&dispatch::DISPATCH)
    .inputs(&[Input::Word])
    .max_cases(8)
    .setup(|e, _| {
        e.register_double(0x00a7_d330, |_, a| (a[0] + 1).into_ret());
        e.register_double(0x00a7_d510, |_, a| (a[0] + a[1]).into_ret());
        e.register_double(0x0040_4fd0, |_, _| 0x30u32.into_ret());
        e.register_double(0x0096_a610, |e, a| {
            let string = e.mem.u32(a[1]);
            let n = e.mem.u32(a[0]);
            e.mem.set_u32(a[0] + 4 + n * 4, string);
            e.mem.set_u32(a[0], n + 1);
            Ret::default()
        });
        vec![e.mem.alloc(0x110), e.mem.alloc(0x10)]
    })
    .run()
    .assert_same();
}

/// The folded identity body answers its word.
#[test]
fn misc_018_folded_identity() {
    Diff::new(entry!(
        0x00dc_1660,
        misc_018::fn_00dc1660(Ptr<_>, u32) -> u32
    ))
    .family(&dispatch::DISPATCH)
    .inputs(&[Input::Word, Input::Word])
    .max_cases(16)
    .setup(|e, case| vec![e.mem.alloc(4), case.word(0)])
    .run()
    .assert_same();
}

// ---- misc-018: the scene graph's constructor, RTTI, destructors and far distance ----

/// The scene graph: the base constructor, the RTTI, the deleting destructor and the destructor.
#[test]
fn misc_018_scene_graph() {
    Diff::new(entry!(
        0x0087_8610,
        misc_018::scene_graph_construct(Ptr<_>, u32, u8, u32) -> Ptr<_>
    ))
    .family(&dispatch::DISPATCH)
    .inputs(&[Input::Word, Input::Word, Input::Word])
    .max_cases(16)
    .setup(|e, c| {
        e.register_double(0x00c5_17b0, |_, _| Ret::default());
        vec![e.mem.alloc(0xc0), c.word(0), c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0087_8640,
        misc_018::scene_graph_get_rtti(Ptr<_>) -> u32
    ))
    .family(&dispatch::DISPATCH)
    .inputs(&[Input::Word])
    .setup(|e, _| vec![e.mem.alloc(0xc0)])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0087_8650,
        misc_018::scene_graph_scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&dispatch::DISPATCH)
    .inputs(&[Input::Word, Input::Word])
    .max_cases(16)
    .setup(|e, c| {
        e.register_double(0x00c5_1df0, |_, _| Ret::default());
        e.register_double(0x00aa_1460, |_, _| Ret::default());
        vec![e.mem.alloc(0xc0), c.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0087_8690, misc_018::fn_00878690(Ptr<_>)))
        .family(&dispatch::DISPATCH)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            e.register_double(0x00c5_1df0, |_, _| Ret::default());
            vec![e.mem.alloc(0xc0)]
        })
        .run()
        .assert_same();
}

// ---- misc-018: the seen bits and the interior seen-data sections ----

/// The seen-data globals: square size 256, 256 bits, FLT_MAX, the page of 60.
fn m18_seen_world(e: &mut Engine) {
    e.map(0x011a_3000, 0x1000);
    e.set_global(0x011a_31e8, 256.0f32);
    e.set_global(0x011a_31ec, 0x100u32);
    e.map(0x0101_6000, 0x1000);
    e.set_global(0x0101_6970, f32::MAX);
}

/// The bit indices the seen-bits tests try: within the 0x20 bytes of bits.
const M18_BITS: Input = Input::Of(&[0, 1, 31, 32, 33, 34, 35, 0xff, 0x100]);

/// The seen bits' word and bit: read, set and cleared.
#[test]
fn misc_018_seen_bits() {
    Diff::new(entry!(0x0087_99c0, misc_018::seen_data_is_seen_bit_true(Ptr, u32, u32) -> bool))
        .family(&dispatch::DISPATCH)
        .inputs(&[Input::Word, M18_BITS, M18_BITS])
        .max_cases(16)
        .setup(|e, c| {
            let this = e.mem.alloc(0x24);
            e.mem.set_u32(this + 4, c.word(0));
            e.mem.set_u32(this + 8, c.word(1));
            vec![this, c.word(1), c.word(2)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_99f0, misc_018::seen_data_is_seen_bit_true_ov2(Ptr, u32) -> bool))
        .family(&dispatch::DISPATCH)
        .inputs(&[Input::Word, M18_BITS])
        .max_cases(16)
        .setup(|e, c| {
            let this = e.mem.alloc(0x24);
            e.mem.set_u32(this + 4, c.word(0));
            vec![this, c.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_9a40, misc_018::fn_00879a40(Ptr, u32, u8) -> bool))
        .family(&dispatch::DISPATCH)
        .inputs(&[Input::Word, M18_BITS, Input::Flag])
        .max_cases(16)
        .setup(|e, c| {
            let this = e.mem.alloc(0x24);
            e.mem.set_u32(this + 4, c.word(0));
            vec![this, c.word(1), c.word(2)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0087_9970,
        misc_018::seen_data_scalar_deleting_destructor(Ptr, u32) -> Ptr<_>
    ))
    .family(&dispatch::DISPATCH)
    .inputs(&[Input::Word, Input::Word])
    .max_cases(8)
    .setup(|e, c| {
        e.register_double(0x0040_1030, |_, _| Ret::default());
        vec![e.mem.alloc(0x24), c.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0087_99a0, misc_018::fn_008799a0(Ptr)))
        .family(&dispatch::DISPATCH)
        .inputs(&[Input::Word])
        .setup(|e, _| vec![e.mem.alloc(0x24)])
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_a030, misc_018::fn_0087a030(Ptr, u32) -> u16))
        .family(&dispatch::DISPATCH)
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, _| vec![e.mem.alloc(0x2c), 0])
        .run()
        .assert_same();
}

/// The near-piece marking loop, the square size and the bit point.
#[test]
fn misc_018_seen_geometry() {
    Diff::new(entry!(0x0087_9bb0, misc_018::fn_00879bb0() -> f32))
        .family(&dispatch::DISPATCH)
        .inputs(&[])
        .setup(|e, _| {
            m18_seen_world(e);
            let value = e.mem.alloc(4);
            e.mem.set_f32(value, 512.0);
            e.register_double(0x0040_3e20, move |_, _| ret(value));
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_9bd0, misc_018::fn_00879bd0(u32, u32)))
        .family(&dispatch::DISPATCH)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .max_cases(16)
        .setup(|e, c| {
            m18_seen_world(e);
            vec![c.word(0), e.mem.alloc(0xc)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_9d90, misc_018::fn_00879d90() -> f32))
        .family(&dispatch::DISPATCH)
        .inputs(&[])
        .setup(|e, _| {
            m18_seen_world(e);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_9ad0, misc_018::fn_00879ad0(Ptr, u32, u32) -> bool))
        .family(&dispatch::DISPATCH)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word, Input::Word, Input::Word])
        .max_cases(16)
        .setup(|e, c| {
            m18_seen_world(e);
            let this = e.mem.alloc(0x24);
            e.mem.set_u32(this + 4, c.word(0));
            let distance = e.mem.alloc(4);
            e.mem.set_f32(distance, 300.0);
            let needed = e.mem.alloc(4);
            e.mem.set_u32(needed, 3);
            e.register_double(0x0040_3e20, move |_, _| ret(distance));
            e.register_double(0x0043_d4d0, move |_, _| ret(needed));
            e.register_double(0x0063_c8a0, |_, _| Ret::default());
            e.register_double(0x0043_9ef0, |e, a| {
                let x = e.mem.u32(a[0]);
                e.mem.set_u32(a[1], x);
                ret(a[1])
            });
            e.register_double(0x0045_7990, |e, a| f64::from(e.mem.f32(a[0])).into_ret());
            vec![this, c.word(1), c.word(2)]
        })
        .run()
        .assert_same();
}

/// The point snapping and the section square of a point.
#[test]
fn misc_018_seen_snapping() {
    Diff::new(entry!(0x0087_9ca0, misc_018::fn_00879ca0(u32)))
        .family(&dispatch::DISPATCH)
        .inputs(&[Input::Word, Input::Word, Input::Word])
        .max_cases(16)
        .setup(|e, c| {
            m18_snap_world(e);
            let point = e.mem.alloc(0xc);
            e.mem.set_f32(point, f32::from_bits(c.word(0)));
            e.mem.set_f32(point + 4, f32::from_bits(c.word(1)));
            e.mem.set_u32(point + 8, c.word(2));
            vec![point]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0087_9da0,
        misc_018::fn_00879da0(u32, u8, u32, u32)
    ))
    .family(&dispatch::DISPATCH)
    .inputs(&[Input::Flag])
    .max_cases(4)
    .setup(|e, c| {
        m18_snap_world(e);
        let point = e.mem.alloc(0xc);
        e.mem.set_f32(point, 5000.0);
        e.mem.set_f32(point + 4, -1000.0);
        let out = e.mem.alloc(8);
        vec![point, c.word(0), out, out + 4]
    })
    .run()
    .assert_same();
}

/// The float-to-int helpers and the square size for the snapping test.
fn m18_snap_world(e: &mut Engine) {
    e.map(0x011a_3000, 0x1000);
    e.set_global(0x011a_31e8, 256.0f32);
    e.register_double(0x0040_6d90, |_, a| (f32::from_bits(a[0]) as i32).into_ret());
    e.register_double(0x00ec_62c0, |_, a| {
        let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
        (value as i32).into_ret()
    });
}

/// Drawing the seen data: a node draws a rectangle per seen bit.
#[test]
fn misc_018_seen_draw() {
    Diff::new(entry!(
        0x0087_9f20,
        misc_018::seen_data_draw_seen_data(Ptr, u32, u32, u32)
    ))
    .family(&dispatch::DISPATCH)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word, Input::Flag])
    .max_cases(8)
    .setup(|e, c| {
        e.map(0x011a_3000, 0x1000);
        e.set_global(0x011a_31e8, 256.0f32);
        e.set_global(0x011a_31ec, 0x100u32);
        e.map(0x0101_1000, 0x1000);
        e.set_global(0x0101_1590, 2.0f64);
        e.register_double(0x0041_4430, |_, _| Ret::default());
        e.register_double(0x004b_3b90, |_, _| 0x7700u32.into_ret());
        e.register_double(0x004b_c1f0, |_, _| Ret::default());
        e.register_double(0x0063_c8a0, |_, _| Ret::default());
        let this = e.mem.alloc(0x24);
        // Bit 17: column 1, row 1.
        e.mem.set_u32(this + 4, 1 << 17);
        let node = if c.word(1) & 1 != 0 {
            e.put_vtable(0x0150_0000, &[0; 0x38]);
            e.mem.set_u32(0x0150_0000 + 0xdc, 0x0150_10dc);
            e.register_double(0x0150_10dc, |_, _| Ret::default());
            let node = e.mem.alloc(4);
            e.mem.set_u32(node, 0x0150_0000);
            node
        } else {
            0
        };
        vec![this, node, e.mem.alloc(0x10), c.word(0)]
    })
    .run()
    .assert_same();
}

/// An `IntSeenData` section of 0x2c bytes with its vtable, bytes and next section.
fn m18_section(e: &mut Engine, x: u8, y: u8, next: u32) -> u32 {
    let s = e.mem.alloc(0x2c);
    e.mem.set_u32(s, 0x0108_3fe4);
    e.mem.set_u8(s + 0x24, x);
    e.mem.set_u8(s + 0x25, y);
    e.mem.set_u32(s + 0x28, next);
    s
}

/// The interior section: constructor, deleting destructor, destructor body and draw.
#[test]
fn misc_018_int_seen_sections() {
    Diff::new(entry!(
        0x0087_a100,
        misc_018::fn_0087a100(Ptr<_>, u8, u8) -> Ptr<_>
    ))
    .family(&dispatch::DISPATCH)
    .family(&main_unit::MAIN)
    .inputs(&[Input::Word, Input::Word])
    .max_cases(8)
    .setup(|e, c| {
        let this = e.mem.alloc(0x2c);
        e.mem.set_u32(this + 0x28, 0x1234);
        vec![this, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0087_a140,
        misc_018::int_seen_data_scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&dispatch::DISPATCH)
    .inputs(&[Input::Word, Input::Flag])
    .max_cases(8)
    .setup(|e, c| {
        let this = e.mem.alloc(0x2c);
        let next = e.mem.alloc(0x2c);
        e.put_vtable(0x0300_0000, &[0x0300_1000]);
        e.mem.set_u32(next, 0x0300_0000);
        e.mem
            .set_u32(this + 0x28, if c.word(1) & 1 != 0 { next } else { 0 });
        e.register_double(0x0300_1000, |_, a| ret(a[0]));
        e.register_double(0x0040_1030, |_, _| Ret::default());
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0087_a170, misc_018::fn_0087a170(Ptr<_>)))
        .family(&dispatch::DISPATCH)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let this = e.mem.alloc(0x2c);
            let next = e.mem.alloc(0x2c);
            e.put_vtable(0x0300_0000, &[0x0300_1000]);
            e.mem.set_u32(next, 0x0300_0000);
            e.mem
                .set_u32(this + 0x28, if c.word(0) & 1 != 0 { next } else { 0 });
            e.register_double(0x0300_1000, |_, a| ret(a[0]));
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0087_a200,
        misc_018::int_seen_data_draw_seen_data(Ptr<_>, u32, u32, u8)
    ))
    .family(&dispatch::DISPATCH)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        e.map(0x011a_3000, 0x1000);
        e.set_global(0x011a_31e8, 256.0f32);
        e.set_global(0x011a_31ec, 0x100u32);
        e.map(0x0101_1000, 0x1000);
        e.map(0x0101_6000, 0x1000);
        e.set_global(0x0101_1590, 2.0f64);
        e.set_global(0x0101_6970, f32::MAX);
        let point = e.mem.alloc(0xc);
        e.mem.set_f32(point + 8, 7.0);
        let second = m18_section(e, 0xff, 2, 0);
        e.put_vtable(0x0300_0000, &[0, 0]);
        e.mem.set_u32(second, 0x0300_0000);
        e.mem.set_u32(0x0300_0000 + 4, 0x0300_1004);
        e.register_double(0x0300_1004, |_, _| Ret::default());
        let first = m18_section(e, 1, 0, second);
        // A node: the section's own draw runs too.
        let node = if c.word(0) & 1 != 0 {
            e.put_vtable(0x0150_0000, &[0; 0x38]);
            e.mem.set_u32(0x0150_0000 + 0xdc, 0x0150_10dc);
            e.register_double(0x0150_10dc, |_, _| Ret::default());
            e.register_double(0x0041_4430, |_, _| Ret::default());
            e.register_double(0x004b_3b90, |_, _| 0x7700u32.into_ret());
            e.register_double(0x004b_c1f0, |_, _| Ret::default());
            e.register_double(0x0063_c8a0, |_, _| Ret::default());
            let node = e.mem.alloc(4);
            e.mem.set_u32(node, 0x0150_0000);
            node
        } else {
            0
        };
        vec![first, node, point, 0]
    })
    .run()
    .assert_same();
}
