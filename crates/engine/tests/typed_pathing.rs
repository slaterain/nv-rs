//! The differential test of every typed function of the pathing family (`engine_typed::pathing`)
//! against its translation: here because the translations live in the part crates, and this crate
//! registers them all. One world serves the tests: two navmeshes (six vertices and four triangles, one
//! edge leading to the other mesh, whose triangle leads back), their infos and grid, a search with a
//! goal, pathing locations, arrays with a vtable, spheres and arcs. The float cases sweep the
//! harness's operand classes through coordinates, radii and scales under both control words (the
//! family's row is `Threads::Both`).
//!
//! What stands in: the callees that reach far outside the family (the info's mesh, the heights in a
//! triangle, the water, the map lookups, the pathing singleton's map, the dynamic cast, the cell and
//! world-space getters, the heap, the scrap heap) and the interlocked imports. Everything else runs
//! translated.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::{MAIN_THREAD, OTHER_THREADS};
use engine_typed::pathing::{
    self, avoid_node, builder_accessors, builder_nodes, builder_run, cover_request, location, los,
    los_grid, los_map, los_request, manager_events, manager_messages, manager_result,
    manager_state, max_cost, mesh_util, navmesh, navmesh_misc, navmesh_records, obstacle,
    obstacle_data, obstacle_listener_ctors, obstacle_listeners, obstacle_manager, obstacle_ops,
    pathfind, pathfind_accessors, pathfind_array_deleters, pathfind_array_entries, pathfind_cover,
    pathfind_cover_arrays, pathfind_cover_objects, pathfind_los_fields, pathfind_misc,
    pathfind_request_fields, pathfind_solvers_a, pathfind_solvers_b, pathfind_solvers_c, point,
    pov, pov_arrays, pov_search, pov_search_misc, request, search, search_variants,
    smoother_arrays, smoother_pov, task_messages, triangle,
};
use std::cell::Cell;

/// Where the test's virtual functions are registered: past `.text`, one per vtable slot.
const VT_FN: u32 = 0x00ff_2000;
/// The log the stand-ins write (a count, then `(tag, word)` pairs).
const LOG: u32 = 0x0300_0000;
/// The most calls one run makes here is a few hundred.
const MAX_CALLS: usize = 5_000;
/// Swept cases per float test.
const FLOAT_SWEEP: usize = 32;

const ONE: u32 = 0x3f80_0000;
const TWO: u32 = 0x4000_0000;
const TEN: u32 = 0x4120_0000;
const HALF: u32 = 0x3f00_0000;
const MINUS_ONE: u32 = 0xbf80_0000;
const FOUR: u32 = 0x4080_0000;
const EIGHT: u32 = 0x4100_0000;

/// The request or path object (`0x60` bytes, empty) and the case's flags. The destructors run for
/// real (`006cb410`, `006cb4a0` and its `006abfc0` are pathing members); their array, location and
/// array-clear callees and the delete stand in.
fn task_data_delete_args(e: &mut Engine, case: &Case) -> Vec<u32> {
    for callee in [0x006c_f230, 0x004f_f7e0, 0x006a_c010, 0x0040_1030] {
        e.register(callee, |_, _| ret(0));
    }
    vec![e.mem.alloc(0x60), case.word(0)]
}

#[test]
fn task_data_request_delete() {
    Diff::new(entry!(0x006e_9f60, pathing::task_data::request_delete(Ptr, u32) -> Ptr))
        .family(&pathing::PATHING)
        .inputs(&[Input::Of(&[0, 1, 2, 3, u32::MAX])])
        .setup(task_data_delete_args)
        .run()
        .assert_same();
}

#[test]
fn task_data_ray_cast_path_delete() {
    Diff::new(entry!(0x006e_9f90, pathing::task_data::ray_cast_path_delete(Ptr, u32) -> Ptr))
        .family(&pathing::PATHING)
        .inputs(&[Input::Of(&[0, 1, 2, 3, u32::MAX])])
        .setup(task_data_delete_args)
        .run()
        .assert_same();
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

fn log(e: &mut Engine, tag: u32, word: u32) {
    let n = e.mem.u32(LOG);
    e.mem.set_u32(LOG + 4 + 8 * n, tag);
    e.mem.set_u32(LOG + 8 + 8 * n, word);
    e.mem.set_u32(LOG, n + 1);
}

thread_local! {
    /// Whether the comparison being run feeds its floats as play has them ([`play`]): set by
    /// [`BY_THREAD`]'s main thread run, cleared by every other ([`Common::common`] clears it first).
    /// Each comparison is built and run on one thread, one after the other, so the setup it runs
    /// reads the setting its own chain made.
    static AS_PLAY: Cell<bool> = const { Cell::new(false) };
}

/// The case's float `i`, as the comparison feeds it: a NaN is the quiet NaN 0x7fc00000 (the exe quiets
/// a signalling NaN it moves through the x87 stack where native code copies it as it is, and two NaNs
/// meeting keep the larger payload on the x87 and the first on native code: the float rule accepts
/// both, and a NaN in a stack word or local compares by its bits), and under [`AS_PLAY`] the float as
/// play has it ([`play`]).
fn bits(case: &Case, i: usize) -> u32 {
    let b = case.f32(i).to_bits();
    if AS_PLAY.with(Cell::get) {
        play(b)
    } else if f32::from_bits(b).is_nan() {
        0x7fc0_0000
    } else {
        b
    }
}

/// A float as play has it, as the shader family's tests take it: its magnitude folded into 2^-12 to
/// 2^12, its sign and mantissa kept; zeros and infinities as they come; a NaN the quiet NaN
/// 0x7fc00000. On the main thread the native maths is plain `f32`, which rounds as the exe's 24-bit
/// x87 code does while every step stays inside the float range, where the x87 keeps a wider exponent
/// (a product overflowing a float, or a result rounded twice into a denormal, would part): from these
/// values no step of the family leaves it.
fn play(bits: u32) -> u32 {
    let exponent = (bits >> 23) & 0xff;
    if exponent == 0xff && bits & 0x007f_ffff != 0 {
        return 0x7fc0_0000;
    }
    if exponent == 0xff || bits & 0x7fff_ffff == 0 || (115..139).contains(&exponent) {
        return bits;
    }
    (bits & 0x807f_ffff) | ((115 + exponent % 24) << 23)
}

/// The exe's constants these functions read, and the stand-ins.
fn stand_ins(e: &mut Engine) {
    e.map(LOG, 0x3000);
    for page in [
        0x0101_1000,
        0x0101_2000,
        0x0101_5000,
        0x0101_6000,
        0x0101_7000,
        0x0101_e000,
        0x0102_4000,
        0x0102_9000,
        0x0102_f000,
        0x0103_5000,
        0x0106_b000,
        0x010a_2000,
        0x011d_e000,
        0x011c_1000,
        0x011f_6000,
        0x0106_a000,
    ] {
        e.map(page, 0x1000);
    }
    let doubles: [(u32, f64); 9] = [
        (0x0103_56e8, 19.0),
        (0x0101_7a40, 100.0),
        (0x0102_90b0, 0.25),
        (0x0101_2060, 0.0),
        (0x0101_e2c0, 50.0),
        (0x0106_b160, -180.0),
        (0x0102_40c0, 64.0),
        (0x0103_5810, 40.0),
        (0x0101_6978, f64::from(0.001f32)),
    ];
    for (a, v) in doubles {
        e.mem.set_u64(a, v.to_bits());
    }
    let floats: [(u32, u32); 6] = [
        (0x0102_f200, 0x3eaa_aa9f),
        (0x0101_6970, 0x7f7f_ffff),
        (0x0101_5f5c, 0xff7f_ffff),
        (0x0101_2054, MINUS_ONE),
        (0x0101_e6ec, 0x4280_0000),
        (0x0106_b158, 0x4334_0000),
    ];
    for (a, v) in floats {
        e.mem.set_u32(a, v);
    }
    e.mem.set_u32(0x010a_2720, 4);
    // The pathing singleton and its info map.
    let map = e.mem.alloc(0x40);
    let pathing = e.mem.alloc(0x40);
    e.mem.set_u32(pathing + 0x10, map);
    e.mem.set_u32(0x011d_ea10, pathing);
    e.register(0x0045_af00, |e, a| ret(e.mem.u32(a[0] + 0x10)));
    // An info's mesh: its word at +0x54 into the slot.
    e.register(0x0068_f2e0, |e, a| {
        let m = e.mem.u32(a[0] + 0x54);
        e.mem.set_u32(a[1], m);
        ret(u32::from(m != 0))
    });
    // The heights in and near a triangle: a float from the triangle's index, found for all but every
    // third.
    e.register(0x0069_7810, |e, a| height(e, a[1] & 0xffff, a[3]));
    e.register(0x0069_7730, |e, a| height(e, (a[1] & 0xffff) + 1, a[3]));
    // The water's height.
    e.register(0x0054_7250, |e, a| {
        e.mem.set_u32(a[2], TEN);
        ret(1)
    });
    // A map lookup: the map's word at +0x10 is the value, found when the key is odd.
    e.register(0x0085_3130, |e, a| {
        log(e, 0x3130, a[1]);
        e.mem.set_u32(a[2], e.mem.u32(a[0] + 0x10));
        ret(a[1] & 1)
    });
    e.register(0x0046_4f30, |_, a| ret(a[0] | 1));
    e.register(0x00ec_43fb, |_, a| ret(a[0]));
    e.register(0x0048_39c0, |_, a| ret(a[0] ^ 0x100));
    e.register(0x0058_7630, |e, a| {
        log(e, 0x7630, a[1]);
        ret(a[1] & 0xff0)
    });
    e.register(0x006b_77b0, |_, a| ret(a[0] + 0x40));
    e.register(0x0054_4c60, |_, a| ret(a[0] & 0xff));
    e.register(0x0054_4c30, |_, a| ret(a[0] >> 8 & 0xff));
    e.register(0x0058_7410, |_, a| ret(a[0] << 16 | a[1] | 1));
    e.register(0x0054_ddd0, |e, a| ret(e.mem.u32(a[0] + 0x20)));
    e.register(0x0042_5fd0, |e, a| ret(e.mem.u32(a[0] + 0x24) & 1));
    // The scrap heap, the location set-up and the open list's heap.
    e.register(0x006d_d280, |e, a| {
        log(e, 0xd280, a[1]);
        ret(a[0])
    });
    // The open list's scrap heap set-up (it reserves memory from the system), logged.
    e.register(0x00aa_5410, |e, a| {
        log(e, 0x5410, a[1]);
        ret(a[0])
    });
    e.register(0x00aa_54a0, |e, a| {
        log(e, 0x54a0, a[2]);
        ret(e.mem.alloc(a[1].max(4)))
    });
    interlocked_imports(e);
    e.register(0x00ed_1165, |_, _| ret(0));
    // A vtable's slots: allocate (slot 1) and free (slot 2), logged.
    e.register(VT_FN + 4, |e, a| {
        log(e, 4, a[1]);
        ret(e.mem.alloc(a[1].max(1) * 4))
    });
    e.register(VT_FN + 8, |e, a| {
        log(e, 8, a[1]);
        ret(0)
    });
    // A vtable's slot 3 (a reallocation), logged.
    e.register(VT_FN + 0xc, |e, a| {
        log(e, 0xc, a[1]);
        ret(e.mem.alloc(0x100))
    });
    // The arrays' vtables in the exe's data, each slot the stand-in for it.
    for vt in [
        0x0106_abe4u32,
        0x0106_b1e0,
        0x0106_ba1c,
        0x0106_ba30,
        0x0106_ba44,
        0x0106_ba58,
        0x0106_ba6c,
    ] {
        for slot in (0..0x20).step_by(4) {
            e.mem.set_u32(vt + slot, VT_FN + slot);
        }
    }
    // The C runtime's square root, sine and cosine (their tables aren't mapped here).
    e.register(0x00ec_6054, |_, a| {
        ret_f(f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32).sqrt())
    });
    e.register(0x004e_4470, |_, a| {
        ret_f(f64::from(f32::from_bits(a[0])).sin())
    });
    e.register(0x004e_44b0, |_, a| {
        ret_f(f64::from(f32::from_bits(a[0])).cos())
    });
    // The request's radius.
    e.register(0x009b_0bd0, |e, a| {
        ret_f(f64::from(f32::from_bits(e.mem.u32(a[0] + 0x74))))
    });
}

/// A height for triangle `t` into `out`: a float from its index, found for all but every third.
fn height(e: &mut Engine, t: u32, out: u32) -> Ret {
    let h = [0x4100_0000u32, 0xc348_0000, 0x4220_0000, 0x42a0_0000][(t & 3) as usize];
    e.mem.set_u32(out, h);
    ret(u32::from(t % 3 != 2))
}

/// A vtable of 0x40 slots, each the stand-in for its slot.
fn vtable(e: &mut Engine) -> u32 {
    let vt = e.mem.alloc(0x40);
    for slot in (0..0x40).step_by(4) {
        e.mem.set_u32(vt + slot, VT_FN + slot);
    }
    vt
}

/// An array header: vtable, data, size, capacity.
fn array(e: &mut Engine, data: u32, size: u32, capacity: u32) -> u32 {
    let a = e.mem.alloc(0x10);
    let vt = vtable(e);
    e.mem.set_u32(a, vt);
    e.mem.set_u32(a + 4, data);
    e.mem.set_u32(a + 8, size);
    e.mem.set_u32(a + 0xc, capacity);
    a
}

fn point_at(e: &mut Engine, at: u32, p: [u32; 3]) {
    for (i, w) in p.iter().enumerate() {
        e.mem.set_u32(at + 4 * i as u32, *w);
    }
}

fn point(e: &mut Engine, p: [u32; 3]) -> u32 {
    let a = e.mem.alloc(0x10);
    point_at(e, a, p);
    a
}

/// The world's parts.
#[derive(Clone, Copy)]
#[allow(dead_code)]
struct World {
    mesh: u32,
    other: u32,
    info: u32,
    other_info: u32,
    /// A triangle list of the grid (triangles 0 to 3).
    list: u32,
    /// The pathing location on triangle 1 of `mesh`.
    location: u32,
    /// A search whose goal is triangle 2 of `mesh`, with a request.
    search: u32,
    /// A node whose location (at +8) is on triangle `n` of `mesh`.
    node: u32,
}

/// Vertex floats of the first mesh (x, y, z).
const VERTICES: [[f32; 3]; 6] = [
    [0.0, 0.0, 0.0],
    [10.0, 0.0, 1.0],
    [0.0, 10.0, 2.0],
    [10.0, 10.0, 3.0],
    [20.0, 0.0, 0.0],
    [20.0, 10.0, 1.0],
];

/// Builds a mesh: vertices, triangles `(vertices, links, flags)`, edge infos `(info, triangle)`.
fn mesh(
    e: &mut Engine,
    vertices: &[[f32; 3]],
    triangles: &[([u16; 3], [u16; 3], u32)],
    infos: &[(u32, u16)],
    info: u32,
) -> u32 {
    let m = e.mem.alloc(0x108);
    let vt = vtable(e);
    let vdata = e.mem.alloc(0xc * vertices.len() as u32);
    for (i, v) in vertices.iter().enumerate() {
        point_at(e, vdata + 0xc * i as u32, v.map(f32::to_bits));
    }
    let tdata = e.mem.alloc(0x10 * triangles.len() as u32);
    for (i, (vs, ls, flags)) in triangles.iter().enumerate() {
        let t = tdata + 0x10 * i as u32;
        for j in 0..3 {
            e.mem.set_u16(t + 2 * j as u32, vs[j]);
            e.mem.set_u16(t + 6 + 2 * j as u32, ls[j]);
        }
        e.mem.set_u32(t + 0xc, *flags);
    }
    let idata = e.mem.alloc(0xc * infos.len().max(1) as u32);
    for (i, (inf, t)) in infos.iter().enumerate() {
        e.mem.set_u32(idata + 0xc * i as u32 + 4, *inf);
        e.mem.set_u16(idata + 0xc * i as u32 + 8, *t);
    }
    for (off, data, n) in [
        (0x28, vdata, vertices.len()),
        (0x38, tdata, triangles.len()),
        (0x48, idata, infos.len()),
    ] {
        e.mem.set_u32(m + off, vt);
        e.mem.set_u32(m + off + 4, data);
        e.mem.set_u32(m + off + 8, n as u32);
        e.mem.set_u32(m + off + 0xc, n as u32);
    }
    // The grid: 2 x 2 cells of 10, from (0, 0) to (20, 20); every cell lists triangles 0 to 3.
    let g = m + 0xa8;
    e.mem.set_u32(g, 2);
    point_at(e, g + 4, [TEN, TEN, 0]);
    point_at(e, g + 0x10, [0, 0, 0]);
    point_at(e, g + 0x18, [0x41a0_0000, 0x41a0_0000, TEN]);
    let cells = e.mem.alloc(0x40);
    let entries = e.mem.alloc(8);
    for i in 0..4 {
        e.mem.set_u16(entries + 2 * i, i as u16);
    }
    for c in 0..4 {
        e.mem.set_u32(cells + 0x10 * c, vt);
        e.mem.set_u32(cells + 0x10 * c + 4, entries);
        e.mem.set_u32(cells + 0x10 * c + 8, 4 - c);
        e.mem.set_u32(cells + 0x10 * c + 0xc, 4);
    }
    e.mem.set_u32(g + 0x24, cells);
    e.mem.set_u32(m + 0x104, info);
    // The mesh's form id (+0xc) for the node keys.
    e.mem.set_u32(m + 0xc, 0x0012_3456);
    m
}

fn world(e: &mut Engine) -> World {
    stand_ins(e);
    let info = e.mem.alloc(0x58);
    let other_info = e.mem.alloc(0x58);
    let mesh_a = mesh(
        e,
        &VERTICES,
        &[
            ([0, 1, 2], [0xffff, 1, 0xffff], 0),
            ([1, 3, 2], [2, 0xffff, 0], 0x20),
            ([1, 4, 3], [0xffff, 3, 1], 0x10),
            ([4, 5, 3], [0, 0xffff, 2], 0x1),
        ],
        &[(other_info, 0)],
        info,
    );
    let mesh_b = mesh(
        e,
        &[[20.0, 0.0, 0.0], [30.0, 0.0, 0.0], [20.0, 10.0, 0.0]],
        &[([0, 1, 2], [0xffff, 0xffff, 0], 0x4)],
        &[(info, 3)],
        other_info,
    );
    e.mem.set_u32(info + 0x54, mesh_a);
    e.mem.set_u32(info + 0x4, 0x0001_0203);
    e.mem.set_u32(info + 0xc, 0x0000_0506);
    e.mem.set_u32(other_info + 0x54, mesh_b);
    e.mem.set_u32(other_info + 0x1c, 0x0400_0000);
    let list = e.mem.u32(mesh_a + 0xa8 + 0x24);
    let location = e.mem.alloc(0x28);
    e.mem.set_u32(location, 0x0102_583c);
    point_at(e, location + 4, [ONE, TWO, HALF]);
    e.mem.set_u32(location + 0x10, info);
    e.mem.set_u32(location + 0x1c, 0x0400_0000);
    e.mem.set_u32(location + 0x20, 0x0000_0123);
    e.mem.set_u16(location + 0x24, 1);
    e.mem.set_u8(location + 0x26, 2);
    let search = e.mem.alloc(0x2084);
    let request = e.mem.alloc(0x80);
    e.mem.set_u32(request + 0x68, 0x42c8_0000 + 0x0010_0000);
    e.mem.set_u32(request + 0x74, 0x4120_0000);
    e.mem.set_u32(search + 0x2058, request);
    e.mem.set_u32(search + 0x2070, mesh_a);
    e.mem.set_u16(search + 0x2074, 2);
    point_at(e, search + 0x2078, [ONE, ONE, ONE]);
    let node = e.mem.alloc(0x20);
    e.mem.set_u32(node + 8, mesh_a);
    e.mem.set_u16(node + 0xc, 2);
    point_at(e, node + 0x10, [TWO, HALF, TEN]);
    World {
        mesh: mesh_a,
        other: mesh_b,
        info,
        other_info,
        list,
        location,
        search,
        node,
    }
}

/// Functions whose translations compute in plain `f64` (the other threads' rounding), so they differ from
/// the exe under the main thread's 24-bit word: compared under the other threads' word only, and checked
/// on the main thread against hand-worked bits (`*_main_thread` tests). The typed versions round as the
/// exe does under both. Translation bugs, each checkable in the exe's x87 code, which rounds every
/// step to the thread's precision:
/// - the crossing test `006b9e90`: the side tests' FSUB/FMULP/FSUBP and FSTP float (006b9e9e..006b9ec8,
///   006b9ed3..006b9efd, 006b9f1f..006b9f49), the sum FADD/FSUB (006b9f4f, 006b9f52) and the fraction
///   FSUB/FDIVR (006b9fbf, 006b9fc2), where the translation takes each in `f64` and rounds once;
/// - the triangle edge test `00698060`: through the crossing test;
/// - the relative direction `00698620`: FMUL, FMUL, FADDP and FSTP float (00698639..00698649), likewise
///   the second (00698655..00698664);
/// - `Arc::Contains` `006a0660`: through the relative direction;
/// - the goal test `006a79c0`: FMUL float (006a7a37), FMUL double 0.25 (006a7a4b) and FMUL double
///   (006a7a62) before the FCOMPP (006a7a68);
/// - the crossed edge `00698320`: the side tests' FSUB/FMULP/FSUBP and FSTP float (00698409..00698440,
///   00698450..00698487), found by `crossed_edge_rounding`.
const MAIN_WORD_DIFFERS: &[u32] = &[
    0x006b_9e90,
    0x0069_8060,
    0x0069_8620,
    0x006a_0660,
    0x006a_79c0,
    0x0069_8320,
];

/// Functions whose translations pick another NaN than the exe's x87 (a signalling one passed on
/// unquieted, the sign of a NaN): translation bugs, listed in the batch notes.
const NAN_PAYLOADS_DIFFER: &[u32] = &[0x0045_79e0, 0x0069_8620];

/// The holder locals of the counted-pointer helpers.
const HOLDER: [LocalAt; 6] = [
    (0x0042_fdc0, 1, 4),
    (0x0042_fd70, 0, 4),
    (0x0046_4ff0, 0, 4),
    (0x0042_f4c0, 1, 4),
    (0x0042_fa40, 0, 4),
    (0x0042_fda0, 0, 4),
];

/// Stack locals the typed version places in other frames than the translation, by function under
/// test: `(callee, word, size)`.
/// `(callee, word, size)` of a `local_at`.
type LocalAt = (u32, usize, u32);

const LOCALS: &[(u32, &[LocalAt])] = &[
    (0x0069_0860, &HOLDER),
    (0x0069_0890, &HOLDER),
    (0x0069_ad00, &HOLDER),
    (0x006d_d610, &HOLDER),
    (0x006d_d640, &HOLDER),
    (0x006d_7350, &HOLDER),
    (0x006d_9830, &HOLDER),
    (
        0x0069_6a50,
        &[
            (0x0069_d370, 2, 4),
            (0x0069_7810, 3, 4),
            (0x0054_7250, 2, 4),
        ],
    ),
    (
        0x006b_9b10,
        &[
            (0x0041_6870, 0, 0xc),
            (0x0043_9ef0, 0, 0xc),
            (0x0043_9ef0, 1, 0xc),
            (0x0043_9ef0, 2, 0xc),
            (0x004b_6190, 0, 0xc),
            (0x004b_6190, 1, 0xc),
            (0x004a_3760, 0, 0xc),
            (0x004a_3760, 2, 0xc),
            (0x0043_9e90, 1, 0xc),
            (0x0043_9e90, 2, 0xc),
            (0x0045_7990, 0, 0xc),
        ],
    ),
    (
        0x006b_ab00,
        &[
            (0x0041_6870, 0, 0xc),
            (0x0043_9ef0, 0, 0xc),
            (0x0043_9ef0, 1, 0xc),
            (0x0043_9ef0, 2, 0xc),
            (0x004b_6190, 0, 0xc),
            (0x004b_6190, 1, 0xc),
            (0x004a_3760, 0, 0xc),
            (0x004a_3760, 2, 0xc),
            (0x0043_9e90, 1, 0xc),
            (0x0043_9e90, 2, 0xc),
            (0x0068_15c0, 0, 0xc),
            (0x004a_7290, 0, 0xc),
        ],
    ),
    (
        0x006b_b570,
        &[
            (0x0041_6870, 0, 0xc),
            (0x0043_9ef0, 1, 0xc),
            (0x0049_41c0, 0, 0xc),
            (0x0059_5c80, 0, 0xc),
        ],
    ),
    (
        0x006b_a240,
        &[
            (0x0041_6870, 0, 0xc),
            (0x0043_9ef0, 1, 0xc),
            (0x004a_3760, 0, 0xc),
            (0x004a_3760, 2, 0xc),
            (0x0043_9e90, 1, 0xc),
            (0x0043_9e90, 2, 0xc),
        ],
    ),
    (
        0x006b_9e90,
        &[
            (0x004e_8880, 1, 8),
            (0x0053_2fd0, 0, 8),
            (0x0053_2fd0, 2, 8),
            (0x004d_fe30, 1, 8),
            (0x004d_fe30, 2, 8),
        ],
    ),
    (0x0055_8220, &[(0x0063_c8a0, 0, 0xc), (0x0043_9180, 0, 0xc)]),
    (
        0x0069_71e0,
        &[
            (0x0041_6870, 0, 0xc),
            (0x0043_9ef0, 1, 0xc),
            (0x0053_d1a0, 0, 0xc),
            (0x0053_d1a0, 2, 0xc),
        ],
    ),
    (
        0x006a_79c0,
        &[
            (0x0041_6870, 0, 0xc),
            (0x006a_6eb0, 1, 0xc),
            (0x0043_9ef0, 0, 0xc),
            (0x0043_9ef0, 1, 0xc),
            (0x0043_9ef0, 2, 0xc),
            (0x0059_5c80, 0, 0xc),
        ],
    ),
    (0x0068_f040, &[(0x0068_efd0, 1, 4)]),
    (0x0068_f460, &[(0x0068_f2e0, 1, 4)]),
    (0x0068_f670, &[(0x0068_f2e0, 1, 4)]),
    (0x006b_77e0, &[(0x0085_3130, 2, 4)]),
    (0x006b_7850, &[(0x0085_3130, 2, 4)]),
    (0x006d_6f40, &[(0x0085_3130, 2, 4)]),
    (0x006d_6f60, &[(0x0085_3130, 2, 4)]),
    (0x0069_3d70, &[(0x0085_3130, 2, 4)]),
    (
        0x006a_0660,
        &[
            (0x0069_8620, 1, 8),
            (0x006a_06f0, 0, 8),
            (0x006a_06f0, 1, 8),
        ],
    ),
    (0x0069_8620, &[(0x0069_85f0, 1, 8)]),
    (0x006a_0e90, &[(0x0069_85f0, 1, 8)]),
    (0x0069_8060, &[(0x006b_9e90, 0, 8), (0x006b_9e90, 1, 8)]),
];

/// The callees the translations a test reaches call plainly (a Rust call, not logged), by the
/// function under test: the typed side's calls to them are left out of its log.
const PLAIN: &[(u32, &[u32])] = &[
    (0x0040_19b0, &[0x0040_19d0]),
    (0x0040_8840, &[0x0040_8860]),
    (0x0045_7990, &[0x0040_19d0]),
    (0x0045_79e0, &[0x0040_19d0]),
    (0x0055_8220, &[0x0055_82d0, 0x0055_82f0]),
    (0x0058_9850, &[0x0040_19d0]),
    (0x0068_f040, &[0x0068_efd0, 0x0068_f0a0]),
    (0x0068_f0c0, &[0x0068_f0a0]),
    (0x0068_f230, &[0x0068_f1d0, 0x0068_f2c0]),
    (
        0x0068_f3b0,
        &[
            0x0068_efb0,
            0x0068_f1d0,
            0x0068_f200,
            0x0068_f230,
            0x0068_f2c0,
            0x0068_f460,
        ],
    ),
    (
        0x0068_f460,
        &[
            0x0068_efb0,
            0x0068_f1d0,
            0x0068_f200,
            0x0068_f230,
            0x0068_f2c0,
        ],
    ),
    (
        0x0068_f670,
        &[
            0x0068_efb0,
            0x0068_f1d0,
            0x0068_f200,
            0x0068_f230,
            0x0068_f2c0,
            0x0068_f460,
        ],
    ),
    (0x0069_0800, &[0x0069_0830]),
    (0x0069_6a50, &[0x0040_8860]),
    (0x0069_6cf0, &[0x0040_8860, 0x0055_82d0, 0x0055_82f0]),
    (0x0069_8620, &[0x0069_85f0]),
    (0x0069_d370, &[]),
    (0x006a_0660, &[0x0069_85f0, 0x006a_06f0]),
    (0x006a_79c0, &[0x006a_6eb0]),
    (0x006a_7b10, &[0x006a_8380]),
    (0x006a_9cb0, &[0x006a_8380]),
    (0x006a_9200, &[0x006a_8380]),
    (0x006a_6a40, &[0x006a_8380]),
    (0x006a_a620, &[0x006a_8380]),
    (0x006b_40f0, &[0x006a_eb70]),
    (0x006b_77e0, &[0x006b_7850, 0x006b_78b0]),
    (0x006b_9b10, &[0x0040_19d0]),
    (0x006b_9e90, &[0x0040_8860]),
    (0x006b_b570, &[0x0040_19d0]),
    (0x006d_6f40, &[0x006b_7850, 0x006b_78b0]),
    (0x006d_7350, &[0x006d_74c0]),
    (0x006d_33c0, &[0x006d_34d0]),
    (0x006d_cf20, &[0x0069_0830, 0x006d_cfe0]),
    (0x006e_78b0, &[0x006e_8f40]),
    (0x006c_87c0, &[0x006c_8c70]),
    (0x006c_87f0, &[0x006c_8a30]),
    (0x006c_79a0, &[0x006c_8a30]),
    (0x006c_7970, &[0x006c_8a30]),
    (0x006c_89b0, &[0x006c_8a30]),
    (0x006b_3570, &[0x006b_3eb0]),
    (0x006b_3730, &[0x006a_eb70]),
    (0x006b_3800, &[0x006b_3eb0]),
    (0x0069_6c30, &[0x0069_6ca0]),
    (0x0069_6c60, &[0x0069_6ca0]),
    (0x0069_0860, &[0x0069_0890]),
    (0x0069_0e90, &[0x0068_f1d0, 0x0068_f2c0]),
    (0x0069_f920, &[0x006a_1920]),
    (0x006c_b480, &[0x006c_f180]),
    (0x006c_1190, &[0x006c_1480]),
    (0x006c_1590, &[0x0063_1620]),
    (0x006c_0dc0, &[0x006c_0c30]),
    (0x006c_1060, &[0x006c_0c80]),
    (0x006c_1920, &[0x0063_1620]),
    (0x006c_2210, &[0x006c_2650]),
    (0x006c_2550, &[0x006c_2650]),
    (0x006c_9920, &[0x006c_ef10]),
    (0x006c_99c0, &[0x006c_ef10]),
    (0x006c_9a70, &[0x006c_ef10]),
    (0x006c_9fc0, &[0x006e_8f40]),
    (0x006e_9c90, &[0x006e_9e20]),
    // The low path builder is a plain Rust call in the translation.
    (0x006d_6200, &[0x006d_4f70]),
];

trait Common {
    fn common(self) -> Diff;
    fn plain(self, function: u32) -> Diff;
    /// One of [`BY_THREAD`]'s settings, kept in the comparison's own chain.
    fn by(self, run: fn(Diff) -> Diff) -> Diff;
}

/// Each comparison of a function with floats runs twice, split by thread as the dispatch and particles
/// families' tests (ADR-0014): under the other threads' control word bit for bit (NaN payloads aside:
/// the family copies floats plain where the exe moved them through the x87, and native operations pick
/// another NaN than the x87 where two meet), and under the main thread's within one ulp: plain `f32`
/// rounds each step to 24 bits as the exe's code does there, but the x87's wider exponent can part in
/// the last bit (a double rounding into a denormal). A function in [`MAIN_WORD_DIFFERS`] keeps its one
/// word ([`Common::plain`] sets it after this).
const BY_THREAD: [fn(Diff) -> Diff; 2] = [other_threads, main_thread];

/// [`BY_THREAD`]'s run under the other threads' control word.
fn other_threads(d: Diff) -> Diff {
    AS_PLAY.with(|p| p.set(false));
    d.control_words(&[OTHER_THREADS]).allow_nan_payloads()
}

/// [`BY_THREAD`]'s run under the main thread's control word, with the floats as play has them
/// ([`AS_PLAY`]).
fn main_thread(d: Diff) -> Diff {
    AS_PLAY.with(|p| p.set(true));
    d.control_words(&[MAIN_THREAD]).float_ulps(1)
}

/// The fixed rounding checks run under both control words bit for bit, without the float sweep:
/// each input is one where rounding every step to a float (the main thread's 24 bits) and rounding
/// once (the other threads' 53) part, so maths in the wrong precision for the thread fails there,
/// where [`BY_THREAD`]'s main thread run would let its last bit through.
const ROUNDING_BY_THREAD: [fn(Diff) -> Diff; 2] = [other_threads_fixed, main_thread_exact];

/// [`ROUNDING_BY_THREAD`]'s run under the other threads' control word.
fn other_threads_fixed(d: Diff) -> Diff {
    other_threads(d).float_sweep(0)
}

/// [`ROUNDING_BY_THREAD`]'s run under the main thread's control word, bit for bit.
fn main_thread_exact(d: Diff) -> Diff {
    AS_PLAY.with(|p| p.set(false));
    d.control_words(&[MAIN_THREAD]).float_sweep(0)
}

impl Common for Diff {
    fn by(self, run: fn(Diff) -> Diff) -> Diff {
        run(self)
    }

    fn common(self) -> Diff {
        AS_PLAY.with(|p| p.set(false));
        self.family(&pathing::PATHING)
            .family(&leaf::LEAVES)
            // The native square root takes `FSQRT` where the translation calls the C runtime's `sqrt`.
            .ignore_calls(&[0x00ec_6054])
            .max_calls(MAX_CALLS)
    }

    fn plain(self, function: u32) -> Diff {
        let mut callees = vec![0x0040_19d0, 0x0040_8860];
        if let Some((_, more)) = PLAIN.iter().find(|(f, _)| *f == function) {
            callees.extend_from_slice(more);
        }
        callees.retain(|c| *c != function);
        let mut d = self.translation_calls_plainly(&callees);
        if MAIN_WORD_DIFFERS.contains(&function) {
            d = d.control_words(&[0x027f]);
        }
        if NAN_PAYLOADS_DIFFER.contains(&function) {
            d = d.allow_nan_payloads();
        }
        if let Some((_, locals)) = LOCALS.iter().find(|(f, _)| *f == function) {
            for &(callee, word, size) in locals.iter() {
                d = d.local_at(callee, word, size);
            }
        }
        d
    }
}

/// A point of three case floats from argument `i`.
fn case_point(e: &mut Engine, case: &Case, i: usize) -> u32 {
    point(e, [bits(case, i), bits(case, i + 1), bits(case, i + 2)])
}

/// Three float inputs: one from the operand classes, two swept.
const P3: [Input; 3] = [Input::F32, Input::F32Swept(ONE), Input::F32Swept(MINUS_ONE)];

fn inputs(parts: &[&[Input]]) -> Vec<Input> {
    parts.iter().flat_map(|p| p.iter().copied()).collect()
}

// ---- Point helpers ----

#[test]
fn subtract() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x0043_9ef0,
            point::subtract(Ptr<_>, Ptr<_>, Ptr<_>) -> Ptr<_>
        ))
        .common()
        .by(base)
        .plain(0x0043_9ef0)
        .inputs(&inputs(&[&P3, &P3]))
        .max_cases(128)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            stand_ins(e);
            let (a, b, out) = (
                case_point(e, case, 0),
                case_point(e, case, 3),
                e.mem.alloc(0xc),
            );
            vec![a, out, b]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn add() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x0043_9e90,
            point::add(Ptr<_>, Ptr<_>, Ptr<_>) -> Ptr<_>
        ))
        .common()
        .by(base)
        .plain(0x0043_9e90)
        .inputs(&inputs(&[&P3, &P3]))
        .max_cases(128)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            stand_ins(e);
            let (a, b, out) = (
                case_point(e, case, 0),
                case_point(e, case, 3),
                e.mem.alloc(0xc),
            );
            vec![a, out, b]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn scaled() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x004a_3760,
            point::scaled(Ptr<_>, f32, Ptr<_>) -> Ptr<_>
        ))
        .common()
        .by(base)
        .plain(0x004a_3760)
        .inputs(&inputs(&[&[Input::F32], &P3]))
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            stand_ins(e);
            let (p, out) = (case_point(e, case, 1), e.mem.alloc(0xc));
            vec![out, bits(case, 0), p]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn scale_by() {
    for base in BY_THREAD {
        Diff::new(entry!(0x0043_9180, point::scale_by(Ptr<_>, f32) -> Ptr<_>))
            .common()
            .by(base)
            .plain(0x0043_9180)
            .inputs(&inputs(&[&[Input::F32], &P3]))
            .float_sweep(FLOAT_SWEEP)
            .setup(|e, case| {
                stand_ins(e);
                vec![case_point(e, case, 1), bits(case, 0)]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn add_to() {
    for base in BY_THREAD {
        Diff::new(entry!(0x0063_c8a0, point::add_to(Ptr<_>, Ptr<_>) -> Ptr<_>))
            .common()
            .by(base)
            .plain(0x0063_c8a0)
            .inputs(&inputs(&[&P3, &P3, &[Input::Flag]]))
            .max_cases(128)
            .float_sweep(FLOAT_SWEEP)
            .setup(|e, case| {
                stand_ins(e);
                let a = case_point(e, case, 0);
                // Also onto itself.
                let b = if case.word(6) == 1 {
                    a
                } else {
                    case_point(e, case, 3)
                };
                vec![a, b]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn length_xy_squared() {
    for base in BY_THREAD {
        Diff::new(entry!(0x0059_5c80, point::length_xy_squared(Ptr<_>) -> f32))
            .common()
            .by(base)
            .plain(0x0059_5c80)
            .inputs(&P3)
            .float_sweep(FLOAT_SWEEP)
            .setup(|e, case| {
                stand_ins(e);
                vec![case_point(e, case, 0)]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn length_squared() {
    for base in BY_THREAD {
        Diff::new(entry!(0x004a_7290, point::length_squared(Ptr<_>) -> f32))
            .common()
            .by(base)
            .plain(0x004a_7290)
            .inputs(&P3)
            .float_sweep(FLOAT_SWEEP)
            .setup(|e, case| {
                stand_ins(e);
                vec![case_point(e, case, 0)]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn length() {
    for base in BY_THREAD {
        Diff::new(entry!(0x0045_7990, point::length(Ptr<_>) -> f32))
            .common()
            .by(base)
            .plain(0x0045_7990)
            .inputs(&P3)
            .float_sweep(FLOAT_SWEEP)
            .setup(|e, case| {
                stand_ins(e);
                vec![case_point(e, case, 0)]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn length_2d() {
    for base in BY_THREAD {
        Diff::new(entry!(0x0058_9850, point::length_2d(Ptr<_>) -> f32))
            .common()
            .by(base)
            .plain(0x0058_9850)
            .inputs(&P3)
            .float_sweep(FLOAT_SWEEP)
            .setup(|e, case| {
                stand_ins(e);
                vec![case_point(e, case, 0)]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn abs() {
    for base in BY_THREAD {
        Diff::new(entry!(0x0040_8840, point::abs(f32) -> f32))
            .common()
            .by(base)
            .plain(0x0040_8840)
            .inputs(&[Input::F32])
            .setup(|e, case| {
                stand_ins(e);
                vec![bits(case, 0)]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn root() {
    for base in BY_THREAD {
        Diff::new(entry!(0x0040_19b0, point::root(f32) -> f32))
            .common()
            .by(base)
            .plain(0x0040_19b0)
            .inputs(&[Input::F32])
            .setup(|e, case| {
                stand_ins(e);
                vec![bits(case, 0)]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn root_of() {
    for base in BY_THREAD {
        Diff::new(entry!(0x0045_79e0, point::root_of(f32) -> f32))
            .common()
            .by(base)
            .plain(0x0045_79e0)
            .inputs(&[Input::F32])
            .setup(|e, case| {
                stand_ins(e);
                vec![bits(case, 0)]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn root_rounded() {
    for base in BY_THREAD {
        Diff::new(entry!(0x0040_19d0, point::root_rounded(f32) -> f32))
            .common()
            .by(base)
            .plain(0x0040_19d0)
            .inputs(&[Input::F32])
            .setup(|e, case| {
                stand_ins(e);
                vec![bits(case, 0)]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn negated() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x004a_0bd0,
            point::negated(Ptr<_>, Ptr<_>) -> Ptr<_>
        ))
        .common()
        .by(base)
        .plain(0x004a_0bd0)
        .inputs(&P3)
        .setup(|e, case| {
            stand_ins(e);
            let out = e.mem.alloc(0xc);
            vec![case_point(e, case, 0), out]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn on_circle() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x0069_e0c0,
            point::on_circle(Ptr<_>, Ptr<_>, f32) -> Ptr<_>
        ))
        .common()
        .by(base)
        .plain(0x0069_e0c0)
        .inputs(&inputs(&[&[Input::F32], &P3]))
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            stand_ins(e);
            let (d, out) = (case_point(e, case, 1), e.mem.alloc(0xc));
            vec![d, out, bits(case, 0)]
        })
        .run()
        .assert_same();
    }
}

// ---- The navmesh ----

const TRIANGLES: &[u32] = &[0, 1, 2, 3];
const EDGES: &[u32] = &[0, 1, 2, 3, 0xffff_ffff];

#[test]
fn triangle() {
    Diff::new(entry!(
        0x0055_82f0,
        navmesh::triangle(Ptr<_>, u16) -> Ptr<_>
    ))
    .common()
    .plain(0x0055_82f0)
    .inputs(&[Input::Of(TRIANGLES)])
    .setup(|e, case| vec![world(e).mesh, case.word(0)])
    .run()
    .assert_same();
}

#[test]
fn triangle_at() {
    Diff::new(entry!(
        0x0055_8dd0,
        navmesh::triangle_at(Ptr<_>, u32) -> Ptr<_>
    ))
    .common()
    .plain(0x0055_8dd0)
    .inputs(&[Input::Word])
    .setup(|e, case| vec![world(e).mesh + 0x38, case.word(0)])
    .run()
    .assert_same();
}

#[test]
fn vertex() {
    Diff::new(entry!(0x0055_82d0, navmesh::vertex(Ptr<_>, u32) -> u16))
        .common()
        .plain(0x0055_82d0)
        .inputs(&[Input::Of(TRIANGLES), Input::Of(&[0, 1, 2, 4, 5])])
        .setup(|e, case| {
            let w = world(e);
            let t = e.mem.u32(w.mesh + 0x3c) + 0x10 * case.word(0);
            vec![t, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn edge_info_count() {
    Diff::new(entry!(0x0069_5370, navmesh::edge_info_count(Ptr<_>) -> u32))
        .family(&pathing::PATHING)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let mesh = e.mem.alloc(0x108);
            e.mem.set_u32(mesh + 0x40, 3);
            e.mem.set_u32(mesh + 0x50, case.word(0));
            vec![mesh]
        })
        .run()
        .assert_same();
}

#[test]
fn fill_bytes() {
    Diff::new(entry!(0x0069_5390, navmesh::fill_bytes(Ptr, i32, u32) -> Ptr))
        .family(&pathing::PATHING)
        .family(&engine_typed::crt::CRT)
        .inputs(&[Input::Of(&[0, 1, 7, 32]), Input::Of(&[0, 0x1234, u32::MAX])])
        .setup(|e, case| {
            let buffer = e.mem.alloc(40);
            for offset in 0..40 {
                e.mem.set_u8(buffer + offset, 0x76);
            }
            vec![buffer + 3, case.word(1), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn triangle_count() {
    Diff::new(entry!(0x0055_8200, navmesh::triangle_count(Ptr<_>) -> u32))
        .common()
        .plain(0x0055_8200)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let w = world(e);
            vec![if case.word(0) == 1 { w.mesh } else { w.other }]
        })
        .run()
        .assert_same();
}

/// Sets vertex `v` of `mesh` from the case's floats at `i`.
fn vertex_from(e: &mut Engine, mesh: u32, v: u32, case: &Case, i: usize) {
    let data = e.mem.u32(mesh + 0x2c);
    point_at(
        e,
        data + 0xc * v,
        [bits(case, i), bits(case, i + 1), bits(case, i + 2)],
    );
}

#[test]
fn center() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x0055_8220,
            navmesh::center(Ptr<_>, Ptr<_>, u16) -> Ptr<_>
        ))
        .common()
        .by(base)
        .plain(0x0055_8220)
        .inputs(&inputs(&[&P3, &[Input::Of(TRIANGLES)]]))
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            let w = world(e);
            vertex_from(e, w.mesh, 1, case, 0);
            let out = e.mem.alloc(0xc);
            vec![w.mesh, out, case.word(3)]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn vertex_point() {
    Diff::new(entry!(
        0x0068_f0a0,
        navmesh::vertex_point(Ptr<_>, u16) -> Ptr<_>
    ))
    .common()
    .plain(0x0068_f0a0)
    .inputs(&[Input::Word])
    .setup(|e, case| vec![world(e).mesh, case.word(0)])
    .run()
    .assert_same();
}

#[test]
fn entry_12() {
    Diff::new(entry!(0x006a_1440, navmesh::entry_12(Ptr<_>, u32) -> u32))
        .common()
        .plain(0x006a_1440)
        .inputs(&[Input::Word])
        .setup(|e, case| vec![world(e).mesh + 0x48, case.word(0)])
        .run()
        .assert_same();
}

#[test]
fn entry_12_of() {
    Diff::new(entry!(
        0x006a_7af0,
        navmesh::entry_12_of(Ptr<_>, u32) -> u32
    ))
    .common()
    .plain(0x006a_7af0)
    .inputs(&[Input::Word])
    .setup(|e, case| vec![world(e).mesh + 0x28, case.word(0)])
    .run()
    .assert_same();
}

/// A triangle whose flags are the case's word 0.
fn flagged(e: &mut Engine, case: &Case) -> u32 {
    let t = e.mem.alloc(0x10);
    e.mem.set_u32(t + 0xc, case.word(0));
    for i in 0..6 {
        e.mem.set_u16(t + 2 * i, (i as u16) * 3 + 1);
    }
    t
}

const FLAGS: &[u32] = &[
    0,
    1,
    2,
    4,
    0x10,
    0x20,
    0x40,
    0x200,
    0x1000,
    0x8000_0000,
    0xffff_ffff,
];

#[test]
fn has_flags() {
    Diff::new(entry!(0x0069_1140, navmesh::has_flags(Ptr<_>, u32) -> bool))
        .common()
        .plain(0x0069_1140)
        .inputs(&[Input::Of(FLAGS), Input::Of(FLAGS)])
        .setup(|e, case| vec![flagged(e, case), case.word(1)])
        .run()
        .assert_same();
}

#[test]
fn add_edge_triangle() {
    Diff::new(entry!(
        0x006b_cfe0,
        navmesh::add_edge_triangle(Ptr<_>, u16, u16)
    ))
    .family(&pathing::PATHING)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 0x8001, 0xffff])])
    .setup(|e, case| {
        let edge = e.mem.alloc(0x10);
        let occupied = case.word(0);
        e.mem
            .set_u16(edge + 8, if occupied & 1 == 0 { 0xffff } else { 7 });
        e.mem
            .set_u16(edge + 10, if occupied & 2 == 0 { 0xffff } else { 13 });
        e.mem.set_u32(edge + 12, 0x4321_abcd);
        vec![edge, case.word(1), 0x9002]
    })
    .run()
    .assert_same();
}

#[test]
fn edge_flag() {
    Diff::new(entry!(0x0068_f1d0, navmesh::edge_flag(Ptr<_>, u32) -> bool))
        .common()
        .plain(0x0068_f1d0)
        .inputs(&[Input::Of(FLAGS), Input::Of(&[0, 1, 2, 31, 32, 33])])
        .setup(|e, case| vec![flagged(e, case), case.word(1)])
        .run()
        .assert_same();
}

#[test]
fn flag_40() {
    Diff::new(entry!(0x0069_3b70, navmesh::flag_40(Ptr<_>) -> bool))
        .common()
        .plain(0x0069_3b70)
        .inputs(&[Input::Of(FLAGS)])
        .setup(|e, case| vec![flagged(e, case)])
        .run()
        .assert_same();
}

#[test]
fn flag_10() {
    Diff::new(entry!(0x0069_3b90, navmesh::flag_10(Ptr<_>) -> bool))
        .common()
        .plain(0x0069_3b90)
        .inputs(&[Input::Of(FLAGS)])
        .setup(|e, case| vec![flagged(e, case)])
        .run()
        .assert_same();
}

#[test]
fn flag_200() {
    Diff::new(entry!(0x006a_5ec0, navmesh::flag_200(Ptr<_>) -> bool))
        .common()
        .plain(0x006a_5ec0)
        .inputs(&[Input::Of(FLAGS)])
        .setup(|e, case| vec![flagged(e, case)])
        .run()
        .assert_same();
}

#[test]
fn has_link() {
    Diff::new(entry!(0x0068_f200, navmesh::has_link(Ptr<_>, i32) -> bool))
        .common()
        .plain(0x0068_f200)
        .inputs(&[Input::Of(TRIANGLES), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let w = world(e);
            let t = e.mem.u32(w.mesh + 0x3c) + 0x10 * case.word(0);
            vec![t, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn link() {
    Diff::new(entry!(0x0068_f2c0, navmesh::link(Ptr<_>, i32) -> u16))
        .common()
        .plain(0x0068_f2c0)
        .inputs(&[Input::Of(TRIANGLES), Input::Of(&[0, 1, 2, 0xffff_fffd])])
        .setup(|e, case| {
            let w = world(e);
            let t = e.mem.u32(w.mesh + 0x3c) + 0x10 * case.word(0);
            vec![t, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn edge_info() {
    Diff::new(entry!(
        0x0068_f230,
        navmesh::edge_info(Ptr<_>, u16, i32) -> u32
    ))
    .common()
    .plain(0x0068_f230)
    .inputs(&[Input::Of(TRIANGLES), Input::Of(&[0, 1, 2])])
    .setup(|e, case| vec![world(e).mesh, case.word(0), case.word(1)])
    .run()
    .assert_same();
}

#[test]
fn edge_info_at() {
    Diff::new(entry!(
        0x0069_3d30,
        navmesh::edge_info_at(Ptr<_>, u16) -> u32
    ))
    .common()
    .plain(0x0069_3d30)
    .inputs(&[Input::Word])
    .setup(|e, case| vec![world(e).mesh, case.word(0)])
    .run()
    .assert_same();
}

#[test]
fn info() {
    Diff::new(entry!(0x0068_efb0, navmesh::info(Ptr<_>) -> u32))
        .common()
        .plain(0x0068_efb0)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let w = world(e);
            vec![if case.word(0) == 1 { w.mesh } else { w.other }]
        })
        .run()
        .assert_same();
}

/// Out slots for a matching edge: mesh, triangle, edge, filled with a pattern.
fn outs(e: &mut Engine) -> u32 {
    let o = e.mem.alloc(0x10);
    for i in 0..4 {
        e.mem.set_u32(o + 4 * i, 0x5a5a_5a5a);
    }
    o
}

#[test]
fn matching_edge() {
    Diff::new(entry!(
        0x0068_f460,
        navmesh::matching_edge(Ptr<_>, u16, i32, Ptr, Ptr, Ptr) -> bool
    ))
    .common()
    .plain(0x0068_f460)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[0, 1, 2]),
        Input::Flag,
    ])
    .setup(|e, case| {
        let w = world(e);
        let mesh = if case.word(2) == 1 { w.mesh } else { w.other };
        let o = outs(e);
        vec![mesh, case.word(0), case.word(1), o, o + 4, o + 8]
    })
    .run()
    .assert_same();
}

#[test]
fn matching_edge_of() {
    Diff::new(entry!(
        0x0068_f670,
        navmesh::matching_edge_of(Ptr<_>, Ptr<_>, Ptr) -> bool
    ))
    .common()
    .plain(0x0068_f670)
    .inputs(&[Input::Of(TRIANGLES), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let w = world(e);
        let edge = e.mem.alloc(0xc);
        e.mem.set_u16(edge + 4, case.word(0) as u16);
        e.mem.set_u32(edge + 8, case.word(1));
        let o = outs(e);
        vec![w.mesh, edge, o]
    })
    .run()
    .assert_same();
}

#[test]
fn matching_edge_held() {
    Diff::new(entry!(
        0x0068_f3b0,
        navmesh::matching_edge_held(Ptr<_>, u16, i32, Ptr, Ptr, Ptr) -> bool
    ))
    .common()
    .plain(0x0068_f3b0)
    .inputs(&[Input::Of(TRIANGLES), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let w = world(e);
        let o = outs(e);
        e.mem.set_u32(o, 0);
        vec![w.mesh, case.word(0), case.word(1), o, o + 4, o + 8]
    })
    .run()
    .assert_same();
}

#[test]
fn edge_points() {
    Diff::new(entry!(
        0x0068_f0c0,
        navmesh::edge_points(Ptr<_>, u16, i32, Ptr<_>, Ptr<_>) -> bool
    ))
    .common()
    .plain(0x0068_f0c0)
    .inputs(&[Input::Of(TRIANGLES), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let w = world(e);
        let (a, b) = (e.mem.alloc(0xc), e.mem.alloc(0xc));
        vec![w.mesh, case.word(0), case.word(1), a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn edge() {
    Diff::new(entry!(
        0x0068_efd0,
        navmesh::edge(Ptr<_>, Ptr, u16, i32) -> Ptr
    ))
    .common()
    .plain(0x0068_efd0)
    .inputs(&[Input::Of(TRIANGLES), Input::Of(EDGES)])
    .setup(|e, case| {
        let w = world(e);
        let out = e.mem.alloc(4);
        vec![w.mesh, out, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn edge_vertices() {
    Diff::new(entry!(
        0x0068_f040,
        navmesh::edge_vertices(Ptr<_>, Ptr, u16, i32) -> Ptr
    ))
    .common()
    .plain(0x0068_f040)
    .inputs(&[Input::Of(TRIANGLES), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let w = world(e);
        let out = e.mem.alloc(8);
        vec![w.mesh, out, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

/// Inputs of the height tests: the point (3), above, below, one vertex (3).
fn height_inputs() -> Vec<Input> {
    inputs(&[
        &P3,
        &[Input::F32Swept(TEN), Input::F32Swept(TEN)],
        &[
            Input::F32Swept(ONE),
            Input::F32Swept(TWO),
            Input::F32Swept(HALF),
        ],
    ])
}

#[test]
fn triangle_z() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x0069_7980,
            navmesh::triangle_z(Ptr<_>, u16, Ptr<_>, f32, f32, Ptr) -> bool
        ))
        .common()
        .by(base)
        .plain(0x0069_7980)
        .inputs(&height_inputs())
        .max_cases(256)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            let w = world(e);
            vertex_from(e, w.mesh, 1, case, 5);
            let p = case_point(e, case, 0);
            let out = e.mem.alloc(4);
            vec![w.mesh, 0, p, bits(case, 3), bits(case, 4), out]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn crossed_edge() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x0069_8320,
            navmesh::crossed_edge(Ptr<_>, u16, i32, Ptr<_>, Ptr<_>) -> i32
        ))
        .common()
        .by(base)
        .plain(0x0069_8320)
        .inputs(&inputs(&[
            &P3,
            &[Input::F32Swept(0x40a0_0000), Input::F32Swept(0xc0a0_0000)],
            &[Input::Of(&[0, 1, 0xffff_ffff])],
        ]))
        .max_cases(256)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            let w = world(e);
            let a = point(e, [bits(case, 0), bits(case, 1), 0]);
            let b = point(e, [bits(case, 3), bits(case, 4), 0]);
            vertex_from(e, w.mesh, 2, case, 1);
            vec![w.mesh, 0, case.word(5), a, b]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn triangle_edge() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x0069_8060,
            navmesh::triangle_edge(Ptr<_>, u16, i32, Ptr<_>, Ptr<_>, Ptr<_>) -> i32
        ))
        .common()
        .by(base)
        .plain(0x0069_8060)
        .inputs(&inputs(&[
            &P3,
            &[Input::F32Swept(0x40a0_0000), Input::F32Swept(0xc0a0_0000)],
            &[Input::Of(&[0, 1, 0xffff_ffff])],
        ]))
        .max_cases(256)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            let w = world(e);
            let a = point(e, [bits(case, 0), bits(case, 1), 0]);
            let b = point(e, [bits(case, 3), bits(case, 4), 0]);
            vertex_from(e, w.mesh, 2, case, 1);
            let out = e.mem.alloc(8);
            vec![w.mesh, 0, case.word(5), a, b, out]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn triangle_for() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x0069_6a50,
            navmesh::triangle_for(Ptr<_>, Ptr<_>, u32) -> u16
        ))
        .common()
        .by(base)
        .plain(0x0069_6a50)
        .inputs(&inputs(&[&P3, &[Input::Flag]]))
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            let w = world(e);
            if case.word(3) == 0 {
                e.mem.set_u32(w.mesh + 0x24, 0);
            } else {
                e.mem.set_u32(w.mesh + 0x24, w.info);
            }
            let p = case_point(e, case, 0);
            vec![w.mesh, p, 0x1234]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn closest_triangle() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x0069_6cf0,
            navmesh::closest_triangle(Ptr<_>, Ptr<_>, Ptr, Ptr) -> bool
        ))
        .common()
        .by(base)
        .plain(0x0069_6cf0)
        .inputs(&inputs(&[&P3, &[Input::Flag]]))
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            let w = world(e);
            let p = case_point(e, case, 0);
            if case.word(3) == 0 {
                // No grid cell: every triangle.
                e.mem.set_u32(w.mesh + 0xa8 + 0x18, 0);
            }
            let o = outs(e);
            vec![w.mesh, p, o, o + 4]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn grid_range() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x0069_69e0,
            navmesh::grid_range(Ptr<_>, Ptr, Ptr) -> bool
        ))
        .common()
        .by(base)
        .plain(0x0069_69e0)
        .inputs(&P3)
        .setup(|e, case| {
            let w = world(e);
            let a = point(e, [0, 0, 0]);
            let b = case_point(e, case, 0);
            let out_list = e.mem.alloc(0x40);
            let _ = out_list;
            vec![w.mesh, a, b]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn grid_cell() {
    Diff::new(entry!(
        0x0069_67c0,
        navmesh::grid_cell(Ptr<_>, u32, u32) -> u32
    ))
    .common()
    .plain(0x0069_67c0)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 7])])
    .setup(|e, case| vec![world(e).mesh + 0xa8, case.word(0), case.word(1)])
    .run()
    .assert_same();
}

#[test]
fn grid_cell_at() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x0069_d370,
            navmesh::grid_cell_at(Ptr<_>, Ptr<_>, Ptr)
        ))
        .common()
        .by(base)
        .plain(0x0069_d370)
        .inputs(&inputs(&[
            &[Input::F32, Input::F32Swept(0x40a0_0000)],
            &[Input::F32Swept(0)],
        ]))
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            let w = world(e);
            let p = case_point(e, case, 0);
            let out = outs(e);
            vec![w.mesh + 0xa8, p, out]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn plane_normal() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x0069_71e0,
            navmesh::plane_normal(Ptr<_>, Ptr<_>, u16) -> Ptr<_>
        ))
        .common()
        .by(base)
        .plain(0x0069_71e0)
        .inputs(&inputs(&[&P3, &[Input::Of(TRIANGLES)]]))
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            let w = world(e);
            vertex_from(e, w.mesh, 3, case, 0);
            let out = e.mem.alloc(0xc);
            vec![w.mesh, out, case.word(3)]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn water_can_cross() {
    Diff::new(entry!(
        0x006c_d5c0,
        navmesh::water_can_cross(Ptr, u32, u32, u32, Ptr<_>, u16, u32) -> bool
    ))
    .common()
    .plain(0x006c_d5c0)
    .inputs(&[Input::Of(FLAGS), Input::Flag])
    .setup(|e, case| {
        let w = world(e);
        let t = e.mem.u32(w.mesh + 0x3c);
        e.mem.set_u32(t + 0xc, case.word(0));
        let filter = e.mem.alloc(8);
        e.mem.set_u8(filter + 4, case.word(1) as u8);
        vec![filter, 1, 2, 3, w.mesh, 0, 4]
    })
    .run()
    .assert_same();
}

#[test]
fn referenced_triangle() {
    Diff::new(entry!(
        0x006a_78d0,
        navmesh::referenced_triangle(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .plain(0x006a_78d0)
    .inputs(&[Input::Of(TRIANGLES)])
    .setup(|e, case| {
        let w = world(e);
        let r = e.mem.alloc(0xc);
        e.mem.set_u32(r, w.mesh);
        e.mem.set_u16(r + 4, case.word(0) as u16);
        vec![r]
    })
    .run()
    .assert_same();
}

/// A counted holder slot, empty.
fn holder(e: &mut Engine) -> u32 {
    e.mem.alloc(4)
}

#[test]
fn resolve() {
    Diff::new(entry!(0x0069_ad00, navmesh::resolve(Ptr<_>, Ptr) -> bool))
        .common()
        .plain(0x0069_ad00)
        .inputs(&[Input::Of(&[0, 0x10]), Input::Flag])
        .setup(|e, case| {
            let w = world(e);
            e.mem.set_u32(w.info + 8, case.word(0));
            if case.word(1) == 0 {
                e.mem.set_u32(w.info + 0x54, 0);
            }
            let h = holder(e);
            vec![w.info, h]
        })
        .run()
        .assert_same();
}

#[test]
fn hold() {
    Diff::new(entry!(0x0069_0890, navmesh::hold(Ptr, u32)))
        .common()
        .plain(0x0069_0890)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let w = world(e);
            let h = holder(e);
            vec![h, if case.word(0) == 1 { w.mesh } else { 0 }]
        })
        .run()
        .assert_same();
}

#[test]
fn info_world_space() {
    Diff::new(entry!(
        0x0069_0830,
        navmesh::info_world_space(Ptr<_>) -> u32
    ))
    .common()
    .plain(0x0069_0830)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let w = world(e);
        vec![if case.word(0) == 1 {
            w.info
        } else {
            w.other_info
        }]
    })
    .run()
    .assert_same();
}

#[test]
fn parent_world_space() {
    Diff::new(entry!(
        0x0069_0800,
        navmesh::parent_world_space(Ptr<_>) -> u32
    ))
    .common()
    .plain(0x0069_0800)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let w = world(e);
        vec![if case.word(0) == 1 {
            w.info
        } else {
            w.other_info
        }]
    })
    .run()
    .assert_same();
}

#[test]
fn is_loaded() {
    Diff::new(entry!(0x0069_dfb0, navmesh::is_loaded(Ptr<_>) -> bool))
        .common()
        .plain(0x0069_dfb0)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let w = world(e);
            e.mem.set_u32(w.info + 0x54, case.word(0));
            vec![w.info]
        })
        .run()
        .assert_same();
}

#[test]
fn info_mesh() {
    Diff::new(entry!(0x006a_1b60, navmesh::info_mesh(Ptr<_>) -> u32))
        .common()
        .plain(0x006a_1b60)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let w = world(e);
            e.mem.set_u32(w.info + 0x54, case.word(0));
            vec![w.info]
        })
        .run()
        .assert_same();
}

#[test]
fn reference_by_id() {
    Diff::new(entry!(0x0069_3d70, navmesh::reference_by_id(Ptr, u32) -> u32))
        .common()
        .plain(0x0069_3d70)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            let p = e.mem.alloc(0x40);
            e.mem.set_u32(p + 0x1c + 0x10, 0x0abc_0000);
            vec![p, case.word(0)]
        })
        .run()
        .assert_same();
}

/// A cell: interior when the flag is set; its world space at +0x20.
fn cell(e: &mut Engine, interior: bool) -> u32 {
    let c = e.mem.alloc(0x40);
    e.mem.set_u32(c + 0x24, u32::from(interior));
    let world_space = e.mem.alloc(0x20);
    e.mem.set_u32(world_space + 0xc, 0x0000_3c01);
    e.mem.set_u32(c + 0x20, world_space);
    c
}

#[test]
fn info_for_cell() {
    Diff::new(entry!(0x006b_77e0, navmesh::info_for_cell(Ptr, Ptr) -> u32))
        .common()
        .plain(0x006b_77e0)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            stand_ins(e);
            let map = e.mem.alloc(0x40);
            let inner = e.mem.alloc(0x40);
            e.mem.set_u32(map + 0x2c + 0x10, inner);
            e.mem.set_u32(inner + 0x10, 0x0777_0000);
            let c = match case.word(0) {
                0 => 0,
                1 => cell(e, true),
                _ => cell(e, false),
            };
            vec![map, c]
        })
        .run()
        .assert_same();
}

#[test]
fn info_in_world() {
    Diff::new(entry!(0x006b_7850, navmesh::info_in_world(Ptr, Ptr, u32) -> u32))
        .common()
        .plain(0x006b_7850)
        .inputs(&[Input::Of(&[0x3c01, 0x3c02]), Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            let map = e.mem.alloc(0x40);
            let inner = e.mem.alloc(0x40);
            e.mem.set_u32(map + 0x2c + 0x10, inner);
            e.mem.set_u32(inner + 0x10, 0x0777_0000);
            let world_space = e.mem.alloc(0x20);
            e.mem.set_u32(world_space + 0xc, case.word(0));
            vec![map, world_space, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn potential_info() {
    Diff::new(entry!(0x006d_6f40, navmesh::potential_info(u32) -> u32))
        .common()
        .plain(0x006d_6f40)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            stand_ins(e);
            let pathing = e.mem.u32(0x011d_ea10);
            let map = e.mem.u32(pathing + 0x10);
            let inner = e.mem.alloc(0x40);
            e.mem.set_u32(map + 0x2c + 0x10, inner);
            let c = match case.word(0) {
                0 => 0,
                1 => cell(e, true),
                _ => cell(e, false),
            };
            vec![c]
        })
        .run()
        .assert_same();
}

#[test]
fn potential_info_in_world() {
    Diff::new(entry!(0x006d_6f60, navmesh::potential_info_in_world(u32, u32) -> u32))
        .common()
        .plain(0x006d_6f60)
        .inputs(&[Input::Of(&[0x3c01, 0x3c02]), Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            let pathing = e.mem.u32(0x011d_ea10);
            let map = e.mem.u32(pathing + 0x10);
            let inner = e.mem.alloc(0x40);
            e.mem.set_u32(map + 0x2c + 0x10, inner);
            let world_space = e.mem.alloc(0x20);
            e.mem.set_u32(world_space + 0xc, case.word(0));
            vec![world_space, case.word(1)]
        })
        .run()
        .assert_same();
}

// ---- The search ----

/// Two floats from the case at `i`.
fn pair(e: &mut Engine, case: &Case, i: usize) -> u32 {
    let p = e.mem.alloc(8);
    e.mem.set_u32(p, bits(case, i));
    e.mem.set_u32(p + 4, bits(case, i + 1));
    p
}

const F2: [Input; 2] = [Input::F32, Input::F32Swept(HALF)];

#[test]
fn sort_key() {
    for base in BY_THREAD {
        Diff::new(entry!(0x006b_9710, search::sort_key(Ptr<_>) -> f32))
            .common()
            .by(base)
            .plain(0x006b_9710)
            .inputs(&[Input::F32, Input::F32])
            .float_sweep(FLOAT_SWEEP)
            .setup(|e, case| {
                stand_ins(e);
                vec![pair(e, case, 0)]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn second_float() {
    for base in BY_THREAD {
        Diff::new(entry!(0x006b_9130, search::second_float(Ptr<_>) -> f64))
            .common()
            .by(base)
            .plain(0x006b_9130)
            .inputs(&[Input::F32Swept(ONE), Input::F32])
            .setup(|e, case| {
                stand_ins(e);
                vec![pair(e, case, 0)]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn first_float() {
    for base in BY_THREAD {
        Diff::new(entry!(0x006a_7f50, search::first_float(Ptr<_>) -> f64))
            .common()
            .by(base)
            .plain(0x006a_7f50)
            .inputs(&F2)
            .setup(|e, case| {
                stand_ins(e);
                vec![pair(e, case, 0)]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn request_radius() {
    for base in BY_THREAD {
        Diff::new(entry!(0x0069_ef80, search::request_radius(Ptr) -> f64))
            .common()
            .by(base)
            .plain(0x0069_ef80)
            .inputs(&[Input::F32])
            .setup(|e, case| {
                stand_ins(e);
                let r = e.mem.alloc(0x80);
                e.mem.set_u32(r + 0x68, bits(case, 0));
                vec![r]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn keys_equal() {
    Diff::new(entry!(0x006b_81d0, search::keys_equal(Ptr, u32, u32) -> u8))
        .common()
        .plain(0x006b_81d0)
        .inputs(&[Input::Word, Input::Word])
        .setup(|_, case| vec![0x1000, case.word(0), case.word(1)])
        .run()
        .assert_same();
}

#[test]
fn keys_equal_16() {
    Diff::new(entry!(0x0069_1e50, search::keys_equal_16(Ptr, u16, u16) -> bool))
        .common()
        .plain(0x0069_1e50)
        .inputs(&[Input::Word, Input::Of(&[0, 1, 0x1_0001, 0xffff])])
        .setup(|_, case| vec![0x1000, case.word(0), case.word(1)])
        .run()
        .assert_same();
}

#[test]
fn hash() {
    Diff::new(entry!(0x006c_6a60, search::hash(Ptr<_>, u32) -> u32))
        .common()
        .plain(0x006c_6a60)
        .inputs(&[Input::Word, Input::Of(&[1, 7, 0x25, 0xffff_ffff])])
        .setup(|e, case| {
            stand_ins(e);
            let m = e.mem.alloc(8);
            e.mem.set_u32(m + 4, case.word(1));
            vec![m, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn hash_16() {
    Diff::new(entry!(0x0049_c4c0, search::hash_16(Ptr<_>, u16) -> u32))
        .common()
        .plain(0x0049_c4c0)
        .inputs(&[Input::Word, Input::Of(&[1, 7, 0x25, 0xffff_ffff])])
        .setup(|e, case| {
            stand_ins(e);
            let m = e.mem.alloc(8);
            e.mem.set_u32(m + 4, case.word(1));
            vec![m, case.word(0)]
        })
        .run()
        .assert_same();
}

fn interlocked_imports(e: &mut Engine) {
    // The holders' interlocked counts.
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
}

#[test]
fn assign_token() {
    Diff::new(entry!(0x006e_bfb0, search::assign_token(Ptr, Ptr) -> Ptr))
        .family(&pathing::PATHING)
        .family(&engine_typed::dispatch::DISPATCH)
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[1, 2]),
        ])
        .setup(|e, case| {
            interlocked_imports(e);
            let vt = e.mem.alloc(8);
            let delete = VT_FN + 0x40;
            e.mem.set_u32(vt + 4, delete);
            // The source slot lives at +0 of the releasing object. Its virtual
            // destructor clears that slot, exercising the reload after release.
            e.register(delete, |e, args| {
                e.mem.set_u32(args[0] - 0x14, 0);
                ret(0)
            });
            let tokens = [0, e.mem.alloc(0x1c), e.mem.alloc(0x1c)];
            for token in &tokens[1..] {
                e.mem.set_u32(*token + 0x14, vt);
                e.mem.set_u32(*token + 0x18, case.word(2));
            }
            let dest = e.mem.alloc(4);
            let held = tokens[case.word(0) as usize];
            let src = if held == 0 { e.mem.alloc(4) } else { held };
            e.mem.set_u32(dest, held);
            e.mem.set_u32(src, tokens[case.word(1) as usize]);
            vec![dest, src]
        })
        .run()
        .assert_same();
}

#[test]
fn node_key() {
    Diff::new(entry!(0x006a_94f0, search::node_key(Ptr, Ptr, u16) -> u32))
        .common()
        .plain(0x006a_94f0)
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            let m = e.mem.alloc(0x10);
            e.mem.set_u32(m + 0xc, case.word(0));
            vec![0x1000, m, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn first_word_at_94() {
    Diff::new(entry!(0x0069_e390, search::first_word_at_94(Ptr) -> u32))
        .common()
        .plain(0x0069_e390)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            let o = e.mem.alloc(0x98);
            e.mem.set_u32(o + 0x94, case.word(0));
            vec![o]
        })
        .run()
        .assert_same();
}

#[test]
fn scaled_cost() {
    for base in BY_THREAD {
        Diff::new(entry!(0x006f_4790, search::scaled_cost(Ptr, Ptr<_>) -> u32))
            .common()
            .by(base)
            .plain(0x006f_4790)
            .inputs(&[Input::F32, Input::F32, Input::F32Swept(ONE)])
            .float_sweep(FLOAT_SWEEP)
            .setup(|e, case| {
                stand_ins(e);
                let s = e.mem.alloc(4);
                e.mem.set_u32(s, bits(case, 0));
                vec![s, pair(e, case, 1)]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn scrap_new() {
    Diff::new(entry!(0x006a_1f90, search::scrap_new(u32, Ptr) -> u32))
        .common()
        .plain(0x006a_1f90)
        .inputs(&[Input::Of(&[0, 4, 0x24])])
        .setup(|e, case| {
            stand_ins(e);
            vec![case.word(0), 0x0300_2000]
        })
        .run()
        .assert_same();
}

#[test]
fn is_goal() {
    for base in BY_THREAD {
        Diff::new(entry!(0x006a_79c0, search::is_goal(Ptr<_>, Ptr) -> bool))
            .common()
            .by(base)
            .plain(0x006a_79c0)
            .inputs(&inputs(&[
                &P3,
                &[Input::F32Swept(0x4348_0000)],
                &[Input::Of(&[0, 1, 2])],
            ]))
            .max_cases(256)
            .float_sweep(FLOAT_SWEEP)
            .setup(|e, case| {
                let w = world(e);
                point_at(
                    e,
                    w.node + 0x10,
                    [bits(case, 0), bits(case, 1), bits(case, 2)],
                );
                let request = e.mem.u32(w.search + 0x2058);
                e.mem.set_u32(request + 0x68, bits(case, 3));
                match case.word(4) {
                    0 => e.mem.set_u32(w.search + 0x2058, 0),
                    1 => e.mem.set_u16(w.node + 0xc, 1),
                    _ => {}
                }
                vec![w.search, w.node]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn info_is_goal() {
    Diff::new(entry!(0x006b_8c20, search::info_is_goal(Ptr, Ptr) -> u32))
        .common()
        .plain(0x006b_8c20)
        .inputs(&[Input::Of(&[0, 5, 6])])
        .setup(|e, case| {
            stand_ins(e);
            let s = e.mem.alloc(0x2078);
            e.mem.set_u32(s + 0x2074, 5);
            let n = e.mem.alloc(0xc);
            e.mem.set_u32(n + 8, case.word(0));
            vec![s, n]
        })
        .run()
        .assert_same();
}

#[test]
fn location_center() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006a_6eb0,
            search::location_center(Ptr<_>, Ptr<_>) -> Ptr<_>
        ))
        .common()
        .by(base)
        .plain(0x006a_6eb0)
        .inputs(&P3)
        .setup(|e, case| {
            stand_ins(e);
            let l = e.mem.alloc(0x14);
            point_at(e, l + 8, [bits(case, 0), bits(case, 1), bits(case, 2)]);
            let out = e.mem.alloc(0xc);
            vec![l, out]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn first_element() {
    Diff::new(entry!(0x006d_f160, search::first_element(Ptr<_>) -> u32))
        .family(&pathing::PATHING)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let block = e.mem.alloc(8);
            e.mem.set_u32(block, 0x7654_3210);
            let (data, size, capacity) =
                [(0, 0, 0), (block, 0, 2), (block, 1, 2)][case.word(0) as usize];
            vec![array(e, data, size, capacity)]
        })
        .run()
        .assert_same();
}

#[test]
fn element() {
    Diff::new(entry!(0x006a_7ad0, search::element(Ptr, u32) -> u32))
        .common()
        .plain(0x006a_7ad0)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let w = world(e);
            vec![w.list, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn list_element() {
    Diff::new(entry!(0x0069_dec0, search::list_element(Ptr, u32) -> u32))
        .common()
        .plain(0x0069_dec0)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let w = world(e);
            vec![w.list, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn entry_8() {
    Diff::new(entry!(0x0069_50d0, search::entry_8(Ptr<_>, u32) -> u32))
        .common()
        .plain(0x0069_50d0)
        .inputs(&[Input::Word])
        .setup(|e, case| vec![world(e).list, case.word(0)])
        .run()
        .assert_same();
}

#[test]
fn entry_14() {
    Diff::new(entry!(0x006b_3160, search::entry_14(Ptr<_>, u32) -> u32))
        .common()
        .plain(0x006b_3160)
        .inputs(&[Input::Word])
        .setup(|e, case| vec![world(e).list, case.word(0)])
        .run()
        .assert_same();
}

#[test]
fn entry_14_of() {
    Diff::new(entry!(0x006d_ad90, search::entry_14_of(Ptr<_>, u32) -> u32))
        .common()
        .plain(0x006d_ad90)
        .inputs(&[Input::Word])
        .setup(|e, case| vec![world(e).list, case.word(0)])
        .run()
        .assert_same();
}

#[test]
fn build_pending() {
    Diff::new(entry!(0x006e_a350, pathing::ray_build::build_pending(Ptr) -> i32))
        .family(&pathing::PATHING)
        .family(&leaf::LEAVES)
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_typed::multibound::MULTIBOUND)
        .inputs(&[
            Input::Of(&[0, 1, 4]),
            Input::Of(&[0, 1, 15]),
            Input::Of(&[5, 11, 0xffff_ffff, 0x8000_0000]),
        ])
        .setup(|e, case| {
            let task = e.mem.alloc(0x60);
            let requests = e.mem.alloc(16);
            let paths = e.mem.alloc(16);
            e.mem.set_u32(task + 0x20, 0x1234);
            e.mem.set_u32(task + 0x24, 1);
            e.mem.set_u32(task + 0x44, requests);
            e.mem.set_u32(task + 0x48, case.word(0));
            e.mem.set_u32(task + 0x54, paths);
            for i in 0..4 {
                let path = e.mem.alloc(8);
                e.mem.set_u32(path + 4, case.word(1) & (1 << i));
                e.mem.set_u32(paths + 4 * i, path);
                let request = e.mem.alloc(8);
                e.mem.set_u32(request, case.word(2));
                e.mem.set_u32(requests + 4 * i, request);
            }
            e.register(engine_core::sync_direct::GET_CURRENT_THREAD_ID, |_, _| {
                ret(0x1234)
            });
            let replacement = e.mem.alloc(8);
            e.register_double(0x006e_61a0, move |e, a| {
                // If this started as a single pending path, construction grows
                // the request array and changes the path in its first slot.
                if e.mem.u32(task + 0x48) == 1 {
                    e.mem.set_u32(task + 0x48, 4);
                    e.mem.set_u32(paths, replacement);
                }
                e.mem.set_u32(a[0] + 0x90, 1);
                ret(a[0])
            });
            e.register(0x006e_6320, |e, a| {
                let contribution = e.mem.u32(a[1]);
                e.mem.set_u32(a[0] + 0x88, contribution);
                e.mem.set_u32(a[2] + 4, 1);
                ret(0)
            });
            e.register(0x006e_62b0, |e, a| {
                e.mem.set_u32(a[0] + 0x90, 0);
                ret(0)
            });
            vec![task]
        })
        .run()
        .assert_same();
}

#[test]
fn free_data() {
    Diff::new(entry!(0x006a_8500, search::free_data(Ptr<_>)))
        .common()
        .plain(0x006a_8500)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            vec![array(e, case.word(0), 3, 4)]
        })
        .run()
        .assert_same();
}

const SIZES: &[u32] = &[0, 1, 3];

#[test]
fn smoother_path_edge_array() {
    Diff::new(entry!(
        0x006f_30e0,
        search::smoother_path_edge_array(Ptr<_>) -> Ptr<_>
    ))
    .family(&pathing::PATHING)
    .setup(|e, _| vec![array(e, 0xfeed, 3, 7)])
    .run()
    .assert_same();
}

#[test]
fn smoother_unique_vertex_array() {
    Diff::new(entry!(
        0x006f_3110,
        search::smoother_unique_vertex_array(Ptr<_>) -> Ptr<_>
    ))
    .family(&pathing::PATHING)
    .setup(|e, _| vec![array(e, 0xfeed, 3, 7)])
    .run()
    .assert_same();
}

#[test]
fn smoother_bounds_edge_array() {
    Diff::new(entry!(
        0x006f_3140,
        search::smoother_bounds_edge_array(Ptr<_>) -> Ptr<_>
    ))
    .family(&pathing::PATHING)
    .setup(|e, _| vec![array(e, 0xfeed, 3, 7)])
    .run()
    .assert_same();
}

#[test]
fn smoother_array_should_shrink() {
    Diff::new(entry!(
        0x006f_3170,
        search::smoother_array_should_shrink(Ptr<_>) -> bool
    ))
    .family(&pathing::PATHING)
    .inputs(&[
        Input::Of(&[0, 7, 0x400, 0x401, 0x7ff, 0x800, 0x801, u32::MAX]),
        Input::Of(&[0, 1, 2, 0x100, 0x101, 0xffff_fc01, 0xffff_fc02, u32::MAX]),
    ])
    .setup(|e, case| vec![array(e, 0, case.word(1), case.word(0))])
    .run()
    .assert_same();
}

#[test]
fn init_vertices() {
    Diff::new(entry!(0x006b_3eb0, search::init_vertices(Ptr<_>, u32, u32)))
        .common()
        .plain(0x006b_3eb0)
        .inputs(&[Input::Of(SIZES), Input::Of(SIZES)])
        .setup(|e, case| {
            stand_ins(e);
            vec![array(e, 0x77, 0x77, 0x77), case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn init_nodes() {
    Diff::new(entry!(0x006b_3f40, search::init_nodes(Ptr<_>, u32, u32)))
        .common()
        .plain(0x006b_3f40)
        .inputs(&[Input::Of(SIZES), Input::Of(SIZES)])
        .setup(|e, case| {
            stand_ins(e);
            vec![array(e, 0x77, 0x77, 0x77), case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn init_indices() {
    Diff::new(entry!(0x0069_2290, search::init_indices(Ptr<_>, u32, u32)))
        .common()
        .plain(0x0069_2290)
        .inputs(&[Input::Of(SIZES), Input::Of(SIZES)])
        .setup(|e, case| {
            stand_ins(e);
            vec![array(e, 0x77, 0x77, 0x77), case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

/// An array of `size` of `capacity` 32-byte elements (word 0 of the case says which shape).
fn growing(e: &mut Engine, case: &Case) -> u32 {
    let (size, capacity) =
        [(0, 0), (2, 4), (4, 4), (3, 0x400), (0x401, 0x401)][case.word(0) as usize];
    let data = e.mem.alloc(0x20 * capacity.max(1));
    array(e, data, size, capacity)
}

#[test]
fn next_index() {
    Diff::new(entry!(0x0069_2200, search::next_index(Ptr<_>) -> u32))
        .common()
        .plain(0x0069_2200)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            stand_ins(e);
            vec![growing(e, case)]
        })
        .run()
        .assert_same();
}

#[test]
fn next_slot() {
    Diff::new(entry!(0x006b_4060, search::next_slot(Ptr<_>) -> u32))
        .common()
        .plain(0x006b_4060)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            stand_ins(e);
            vec![growing(e, case)]
        })
        .run()
        .assert_same();
}

#[test]
fn push_index() {
    Diff::new(entry!(0x0069_1820, search::push_index(Ptr<_>, Ptr) -> u32))
        .common()
        .plain(0x0069_1820)
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            let a = growing(e, case);
            let v = e.mem.alloc(4);
            e.mem.set_u32(v, case.word(1));
            vec![a, v]
        })
        .run()
        .assert_same();
}

#[test]
fn copy_indices() {
    Diff::new(entry!(
        0x0069_18a0,
        search::copy_indices(Ptr<_>, u32, u32) -> u32
    ))
    .common()
    .plain(0x0069_18a0)
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, case| {
        stand_ins(e);
        let block = e.call(0x0040_1000, &[0x10]).u32();
        vec![0x1000, block, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn allocate_indices() {
    Diff::new(entry!(
        0x0069_1870,
        search::allocate_indices(Ptr<_>, u32) -> u32
    ))
    .common()
    .plain(0x0069_1870)
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, case| {
        stand_ins(e);
        vec![0x1000, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn copy_entry_12() {
    Diff::new(entry!(0x0069_1c60, search::copy_entry_12(Ptr, Ptr) -> Ptr))
        .family(&pathing::PATHING)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            let data = e.mem.alloc(32);
            for offset in 0..32 {
                e.mem.set_u8(data + offset, (offset + 1) as u8);
            }
            let (dest, source) = [(16, 0), (4, 0), (0, 4), (0, 0)][case.word(0) as usize];
            vec![data + dest, data + source]
        })
        .run()
        .assert_same();
}

#[test]
fn remove_entries_12() {
    Diff::new(entry!(
        0x0069_1c90,
        search::remove_entries_12(Ptr<_>, u32, u32)
    ))
    .family(&pathing::PATHING)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Flag])
    .setup(|e, case| {
        let data = e.mem.alloc(8 * 12);
        for offset in 0..8 * 12 {
            e.mem.set_u8(data + offset, (offset + 1) as u8);
        }
        let (size, index, count) = [
            (0, 0, 0),
            (8, 2, 0),
            (8, 1, 2),
            (8, 4, 3),
            (8, 5, 3),
            (8, 0, 8),
        ][case.word(0) as usize];
        if case.word(1) != 0 {
            // Change the header at each call boundary to exercise the original's reloads.
            e.register(0x0072_ba80, |e, args| {
                let replacement = e.mem.alloc(10 * 12);
                e.mem.set_u32(args[0] + 4, replacement);
                e.mem.set_u32(args[0] + 8, 10);
                Ret::default()
            });
            e.register(0x006d_c6e0, |e, args| {
                e.mem.set_u32(args[0] + 8, 3);
                Ret::default()
            });
        }
        vec![array(e, data, size, 8), index, count]
    })
    .run()
    .assert_same();
}

#[test]
fn reallocate_entries_12() {
    Diff::new(entry!(
        0x0069_1d20,
        search::reallocate_entries_12(Ptr<_>, u32, u32) -> u32
    ))
    .family(&pathing::PATHING)
    .inputs(&[Input::Of(&[0, 1, 3, 0x1555_5556, u32::MAX])])
    .setup(|e, case| {
        e.register(0x0042_f5d0, |_, args| ret(args[0].wrapping_add(args[1])));
        vec![0, 0x5000, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn allocate_entries() {
    Diff::new(entry!(
        0x0069_af80,
        search::allocate_entries(Ptr<_>, u32) -> u32
    ))
    .common()
    .plain(0x0069_af80)
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, case| {
        stand_ins(e);
        vec![0x1000, case.word(0)]
    })
    .run()
    .assert_same();
}

/// Run the translated clear on a null bucket array, an empty bucket or a two-entry chain.
fn render_map(e: &mut Engine, shape: u32, vtable: u32) -> Vec<u32> {
    let map = e.mem.alloc(16);
    let buckets = if shape == 0 { 0 } else { e.mem.alloc(4) };
    e.mem.set_u32(map, 0x1234);
    e.mem.set_u32(map + 4, u32::from(shape != 0));
    e.mem.set_u32(map + 8, buckets);
    if shape >= 2 {
        let first = e.mem.alloc(8);
        e.mem.set_u32(buckets, first);
        e.mem.set_u32(first, first + 4);
        e.mem.set_u32(map + 12, 2);
    }
    e.map(vtable & !0xfff, 0x1000);
    e.mem.set_u32(vtable + 0x10, VT_FN);
    e.mem.set_u32(vtable + 0x18, VT_FN + 4);
    e.register(VT_FN, |_, _| Ret::default());
    if shape == 3 {
        // Entry cleanup can replace the bucket array before the destructor frees it.
        e.register(VT_FN + 4, |e, args| {
            let replacement = e.mem.alloc(4);
            e.mem.set_u32(args[0] + 8, replacement);
            Ret::default()
        });
    } else {
        e.register(VT_FN + 4, |_, _| Ret::default());
    }
    e.register(0x00aa_10f0, |_, _| Ret::default());
    vec![map]
}

#[test]
fn mesh_node_map_drop() {
    Diff::new(entry!(0x006a_64b0, search::mesh_node_map_drop(Ptr<_>)))
        .family(&pathing::PATHING)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| render_map(e, case.word(0), 0x0106_b56c))
        .run()
        .assert_same();
}

#[test]
fn cell_node_map_drop() {
    Diff::new(entry!(0x006a_65b0, search::cell_node_map_drop(Ptr<_>)))
        .family(&pathing::PATHING)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| render_map(e, case.word(0), 0x0106_b58c))
        .run()
        .assert_same();
}

#[test]
fn free_block() {
    Diff::new(entry!(0x006d_b090, search::free_block(Ptr<_>, u32)))
        .common()
        .plain(0x006d_b090)
        .inputs(&[Input::Of(&[0x10, 0x40])])
        .setup(|e, case| {
            stand_ins(e);
            let block = e.call(0x0040_1000, &[case.word(0)]).u32();
            vec![0x1000, block]
        })
        .run()
        .assert_same();
}

#[test]
fn search_node_array_new() {
    Diff::new(entry!(
        0x006a_bf60,
        search::search_node_array_new(Ptr<_>) -> Ptr<_>
    ))
    .family(&pathing::PATHING)
    // The native constructor clears the three words itself (009a3d00 with no buffer and no size).
    .ignore_calls(&[0x009a_3d00])
    .setup(|e, _| vec![array(e, 0xfeed, 3, 7)])
    .run()
    .assert_same();
}

#[test]
fn search_link_array_new() {
    Diff::new(entry!(
        0x006a_bf90,
        search::search_link_array_new(Ptr<_>) -> Ptr<_>
    ))
    .family(&pathing::PATHING)
    .setup(|e, _| vec![array(e, 0xfeed, 3, 7)])
    .run()
    .assert_same();
}

#[test]
fn location_array_drop() {
    Diff::new(entry!(0x006a_bfc0, search::location_array_drop(Ptr<_>)))
        .family(&pathing::PATHING)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            stand_ins(e);
            // Observe the frees through the vtable installed by the destructor.
            e.mem.set_u32(0x0106_b91c + 8, VT_FN + 8);
            e.register(0x004f_f7e0, |e, args| {
                log(e, 0x004f_f7e0, args[0]);
                ret(0)
            });
            let buffer = if case.word(0) == 0 {
                0
            } else {
                e.mem.alloc(0x50)
            };
            let size = if case.word(0) == 2 { 2 } else { 0 };
            let header = array(e, buffer, size, 2);
            // If the old vtable is used for release, it dispatches to a different logged slot.
            let old_vtable = e.mem.u32(header);
            e.mem.set_u32(old_vtable + 8, VT_FN + 0xc);
            vec![header]
        })
        .run()
        .assert_same();
}

#[test]
fn index_array_new() {
    Diff::new(entry!(
        0x0069_17d0,
        search::index_array_new(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .plain(0x0069_17d0)
    .inputs(&[Input::Flag])
    .setup(|e, _| {
        stand_ins(e);
        vec![array(e, 0x77, 0x77, 0x77)]
    })
    .run()
    .assert_same();
}

#[test]
fn index_array_drop() {
    Diff::new(entry!(0x0069_1800, search::index_array_drop(Ptr<_>)))
        .common()
        .plain(0x0069_1800)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            stand_ins(e);
            vec![growing(e, case)]
        })
        .run()
        .assert_same();
}

#[test]
fn edge_array_new() {
    Diff::new(entry!(
        0x0069_b2c0,
        search::edge_array_new(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .plain(0x0069_b2c0)
    .inputs(&[Input::Flag])
    .setup(|e, _| {
        stand_ins(e);
        vec![array(e, 0x77, 0x77, 0x77)]
    })
    .run()
    .assert_same();
}

#[test]
fn edge_array_drop() {
    Diff::new(entry!(0x0069_b2f0, search::edge_array_drop(Ptr<_>)))
        .common()
        .plain(0x0069_b2f0)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            stand_ins(e);
            vec![growing(e, case)]
        })
        .run()
        .assert_same();
}

#[test]
fn construct_20s() {
    Diff::new(entry!(0x006a_8a30, search::construct_20s(Ptr, u32, u32)))
        .common()
        .plain(0x006a_8a30)
        .inputs(&[Input::Of(SIZES)])
        .setup(|e, case| {
            stand_ins(e);
            let block = e.mem.alloc(0x80);
            vec![0x1000, block, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn construct_12s() {
    Diff::new(entry!(0x006d_03d0, search::construct_12s(Ptr, u32, u32)))
        .common()
        .plain(0x006d_03d0)
        .inputs(&[Input::Of(SIZES)])
        .setup(|e, case| {
            stand_ins(e);
            let block = e.mem.alloc(0x80);
            vec![0x1000, block, case.word(0)]
        })
        .run()
        .assert_same();
}

fn node_array_storage(e: &mut Engine, case: &Case, stride: u32) -> Vec<u32> {
    stand_ins(e);
    let data = e.mem.alloc(stride * 3);
    for offset in (0..stride * 3).step_by(4) {
        e.mem.set_u32(data + offset, 0x7575_7575);
    }
    let count = case.word(0);
    if case.word(1) == 0 {
        return vec![0, data, count];
    }
    // Wrap the requested address through zero on the second placement. Construct the
    // others in real storage so the comparison checks both the address and the writes.
    e.mem.set_u32(LOG + 0x2000, data);
    e.register(0x006e_6da0, |e, args| {
        if args[1] == 0 {
            return ret(0);
        }
        let slot = if args[1] == args[0] { 2 } else { 0 };
        ret(e.mem.u32(LOG + 0x2000) + slot * args[0])
    });
    vec![0, 0u32.wrapping_sub(stride), count]
}

#[test]
fn construct_virtual_nodes() {
    Diff::new(entry!(
        0x006e_95d0,
        search::construct_virtual_nodes(Ptr, u32, u32)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
    .setup(|e, case| node_array_storage(e, case, 0x30))
    .run()
    .assert_same();
}

#[test]
fn construct_current_nodes() {
    Diff::new(entry!(
        0x006e_9700,
        search::construct_current_nodes(Ptr, u32, u32)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
    .setup(|e, case| node_array_storage(e, case, 0x3c))
    .run()
    .assert_same();
}

#[test]
fn construct_32s() {
    Diff::new(entry!(0x006b_40f0, search::construct_32s(Ptr, u32, u32)))
        .common()
        .plain(0x006b_40f0)
        .inputs(&[Input::Of(SIZES)])
        .setup(|e, case| {
            stand_ins(e);
            let block = e.mem.alloc(0x80);
            vec![0x1000, block, case.word(0)]
        })
        .run()
        .assert_same();
}

fn static_queue_case(e: &mut Engine, count: u32, index: u32) -> (u32, u32) {
    let queue = e.mem.alloc(0x414);
    let pointer = e.mem.alloc(4);
    e.mem.set_u32(pointer, 0x1234);
    e.mem.set_u32(queue + 0x408, count);
    e.mem.set_u32(queue + 0x40c, index);
    e.mem.set_u32(queue + 0x410, index);
    e.mem.set_u32(queue + 8 + index.wrapping_mul(4), 0x5678);
    (queue, pointer)
}

#[test]
fn static_queue_push() {
    Diff::new(entry!(
        0x006e_c4b0,
        pathing::static_queue::try_push(Ptr<_>, u32) -> bool
    ))
    .family(&pathing::PATHING)
    .inputs(&[
        Input::Of(&[0, 255, 256, u32::MAX]),
        Input::Of(&[0, 255, 0x4000_0000]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        let (queue, source) = static_queue_case(e, case.word(0), case.word(1));
        let mode = case.word(2);
        e.register_double(0x006e_6da0, move |_, a| {
            ret(if mode == 0 { 0 } else { a[1] })
        });
        e.register_double(0x0055_9a40, move |e, a| {
            e.mem.set_u32(a[0], e.mem.u32(a[1]));
            if mode == 2 {
                e.mem.set_u32(queue + 0x40c, 11);
                e.mem.set_u32(queue + 0x408, 5);
            }
            ret(a[0])
        });
        vec![queue, source]
    })
    .run()
    .assert_same();
}

#[test]
fn static_queue_pop() {
    Diff::new(entry!(
        0x006e_c5b0,
        pathing::static_queue::try_pop(Ptr<_>, Ptr) -> bool
    ))
    .family(&pathing::PATHING)
    .inputs(&[
        Input::Of(&[0, 1, 256]),
        Input::Of(&[0, 255, 0x4000_0000]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        let (queue, output) = static_queue_case(e, case.word(0), case.word(1));
        let change = case.word(2) != 0;
        e.register_double(0x006e_5cc0, move |e, a| {
            e.mem.set_u32(a[0], e.mem.u32(a[1]));
            if change {
                e.mem.set_u32(queue + 0x410, 7);
                e.mem.set_u32(queue + 0x408, 4);
            }
            ret(a[0])
        });
        e.register(0x0082_28f0, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            ret(a[0])
        });
        vec![queue, output]
    })
    .run()
    .assert_same();
}

#[test]
fn task_group_initialize() {
    Diff::new(entry!(0x006e_abe0, pathing::task_group::initialize(Ptr) -> bool))
        .family(&pathing::PATHING)
        .inputs(&[Input::Of(&[0x100, 0xff]), Input::Of(&[0x100, 0xff])])
        .setup(|e, case| {
            let task = e.mem.alloc(0xc38);
            for offset in [0xc24, 0xc28, 0xc34] {
                e.mem.set_u32(task + offset, 0x1234_5678);
            }
            let create = case.word(0);
            let start = case.word(1);
            e.register(0x00b0_0a00, |_, _| ret(0x1234));
            e.register_double(0x00b0_0a80, move |_, _| ret(create));
            e.register_double(0x006c_08e0, move |_, _| ret(start));
            vec![task]
        })
        .run()
        .assert_same();
}

#[test]
fn task_group_destroy() {
    Diff::new(entry!(0x006e_ac40, pathing::task_group::destroy(Ptr)))
        .family(&pathing::PATHING)
        .setup(|e, _| {
            e.register(0x006c_09d0, |_, _| ret(0));
            e.register(0x00b0_0a00, |_, _| ret(0x2345));
            e.register(0x00b0_0c20, |_, _| ret(0));
            vec![0x4567]
        })
        .run()
        .assert_same();
}

#[test]
fn slots_new() {
    Diff::new(entry!(0x006b_3de0, search::slots_new(Ptr) -> Ptr))
        .common()
        .plain(0x006b_3de0)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            stand_ins(e);
            let s = e.mem.alloc(0x1fe0);
            for i in 0..0x7f8 {
                e.mem.set_u32(s + 4 * i, 0x6b6b_6b6b);
            }
            vec![s]
        })
        .run()
        .assert_same();
}

#[test]
fn linked_message_queue_push() {
    Diff::new(entry!(
        0x006e_c260,
        pathing::message_queue::try_push(Ptr<_>, u32) -> bool
    ))
    .family(&pathing::PATHING)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        let queue = e.mem.alloc(0x14);
        let head = e.mem.alloc(12);
        let pool = e.mem.alloc(8);
        let node = e.mem.alloc(12);
        e.mem.set_u32(node + 8, 0xaabbccdd);
        e.mem.set_u32(pool, node);
        e.mem.set_u32(pool + 4, u32::from(case.word(0) == 2));
        e.mem
            .set_u32(queue + 8, if case.word(0) == 0 { 0 } else { pool });
        e.mem
            .set_u32(queue + 12, if case.word(1) == 0 { 0 } else { head });
        e.mem.set_u32(queue + 16, head + 8);
        e.register(0x006e_cd00, |e, a| {
            e.mem.set_u32(a[1], e.mem.u32(a[0]));
            ret(e.mem.u32(a[0] + 4))
        });
        vec![queue, 0x1234]
    })
    .run()
    .assert_same();
}

#[test]
fn linked_message_queue_pop() {
    Diff::new(entry!(
        0x006e_c2e0,
        pathing::message_queue::try_pop(Ptr<_>, Ptr) -> bool
    ))
    .family(&pathing::PATHING)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let queue = e.mem.alloc(0x14);
        let head = e.mem.alloc(12);
        let next = if case.word(0) == 2 {
            e.mem.alloc(12)
        } else {
            0
        };
        let pool = e.mem.alloc(4);
        e.mem.set_u32(queue + 8, pool);
        e.mem
            .set_u32(queue + 12, if case.word(0) == 0 { 0 } else { head });
        e.mem.set_u32(queue + 16, head + 8);
        e.mem.set_u32(head, 0x87654321);
        e.mem.set_u32(head + 4, 0x12345678);
        e.mem.set_u32(head + 8, next);
        e.register(0x006e_cb10, |e, a| {
            e.mem.set_u32(a[0], e.mem.u32(a[1]));
            ret(0)
        });
        vec![queue, e.mem.alloc(8)]
    })
    .run()
    .assert_same();
}

#[test]
fn queue_new() {
    for base in BY_THREAD {
        Diff::new(entry!(0x006b_9470, search::queue_new(Ptr<_>) -> Ptr<_>))
            .common()
            .by(base)
            .plain(0x006b_9470)
            .inputs(&[Input::Flag])
            .setup(|e, _| {
                stand_ins(e);
                let q = e.mem.alloc(0x54);
                for i in 0..0x15 {
                    e.mem.set_u32(q + 4 * i, 0x6b6b_6b6b);
                }
                vec![q]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn max_cost_search_new() {
    Diff::new(entry!(
        0x006a_b410,
        search::max_cost_search_new(Ptr<_>) -> Ptr<_>
    ))
    .common()
    // The translated A* base constructor calls its heap constructor directly.
    .translation_calls_plainly(&[0x006a_8380])
    .inputs(&[Input::Flag])
    .setup(|e, _| {
        stand_ins(e);
        let search = e.mem.alloc(0x20ac);
        for offset in (0..0x20ac).step_by(4) {
            e.mem.set_u32(search + offset, 0x7575_7575);
        }
        // The base constructor 006a6a40 is the family's (#1216): it runs on both sides.
        vec![search]
    })
    .run()
    .assert_same();
}

#[test]
fn all_paths_ready() {
    Diff::new(entry!(0x006e_a490, search::all_paths_ready(Ptr) -> bool))
        .family(&pathing::PATHING)
        .family(&leaf::LEAVES)
        .family(&engine_typed::dispatch::DISPATCH)
        .inputs(&[Input::Of(&[0, 3]), Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            let task = e.mem.alloc(0x60);
            let slots = e.mem.alloc(12);
            e.mem.set_u32(task + 0x20, 0x1234);
            e.mem.set_u32(task + 0x24, 1);
            e.mem.set_u32(task + 0x54, slots);
            e.mem.set_u32(task + 0x58, case.word(0));
            for index in 0..3 {
                let path = e.mem.alloc(8);
                e.mem.set_u32(slots + index * 4, path);
                e.mem.set_u32(path + 4, u32::from(index != case.word(1)));
            }
            e.register(engine_core::sync_direct::GET_CURRENT_THREAD_ID, |_, _| {
                ret(0x1234)
            });
            vec![task]
        })
        .run()
        .assert_same();
}

#[test]
fn search_new() {
    Diff::new(entry!(0x006a_7b10, search::search_new(Ptr<_>) -> Ptr<_>))
        .common()
        .plain(0x006a_7b10)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            stand_ins(e);
            let s = e.mem.alloc(0x2084);
            for i in 0..0x821 {
                e.mem.set_u32(s + 4 * i, 0x6b6b_6b6b);
            }
            vec![s]
        })
        .run()
        .assert_same();
}

#[test]
fn nav_search_new() {
    Diff::new(entry!(
        0x006a_6a40,
        search::nav_search_new(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .plain(0x006a_6a40)
    .inputs(&[Input::Flag])
    .setup(|e, _| {
        stand_ins(e);
        let s = e.mem.alloc(0x2100);
        for i in 0..0x840 {
            e.mem.set_u32(s + 4 * i, 0x6b6b_6b6b);
        }
        vec![s]
    })
    .run()
    .assert_same();
}

#[test]
fn los_search_new() {
    Diff::new(entry!(
        0x006a_a620,
        search::los_search_new(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .plain(0x006a_a620)
    .inputs(&[Input::Flag])
    .setup(|e, _| {
        stand_ins(e);
        // The initial distance the constructor copies lives at `0106b7f0`.
        e.mem.set_u32(0x0106_b7f0, 0x7f7f_ffff);
        let s = e.mem.alloc(0x20a0);
        for i in 0..0x828 {
            e.mem.set_u32(s + 4 * i, 0x6b6b_6b6b);
        }
        vec![s]
    })
    .run()
    .assert_same();
}

#[test]
fn segment_point() {
    Diff::new(entry!(0x006e_9ab0, search::segment_point(Ptr, Ptr, f32) -> Ptr))
        .common()
        .plain(0x006e_9ab0)
        .inputs(&[Input::Word, Input::Word, Input::F32])
        .setup(|e, case| {
            stand_ins(e);
            // The curve weights' doubles: -2 at `0106d4c8`, 3 at `01021928`, 1 at `01012070`.
            e.map(0x0106_d000, 0x1000);
            e.map(0x0102_1000, 0x1000);
            e.mem.set_u64(0x0106_d4c8, (-2.0f64).to_bits());
            e.mem.set_u64(0x0102_1928, 3.0f64.to_bits());
            e.mem.set_u64(0x0101_2070, 1.0f64.to_bits());
            let segment = e.mem.alloc(0x44);
            for i in 0..0x11 {
                e.mem.set_u32(segment + 4 * i, 0x6b6b_6b6b);
            }
            let out = e.mem.alloc(0xc);
            for i in 0..3 {
                e.mem.set_u32(out + 4 * i, 0x6b6b_6b6b);
            }
            vec![segment, out, bits(case, 2)]
        })
        .run()
        .assert_same();
}

#[test]
fn free_item() {
    Diff::new(entry!(0x006b_8310, search::free_item(Ptr, Ptr)))
        .common()
        .plain(0x006b_8310)
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x0040_1030, |_, _| Ret::default());
            vec![case.word(0), e.mem.alloc(0x10)]
        })
        .run()
        .assert_same();
}

#[test]
fn info_search_new() {
    Diff::new(entry!(
        0x006b_8340,
        search::info_search_new(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .plain(0x006b_8340)
    .inputs(&[Input::Flag])
    .setup(|e, _| {
        stand_ins(e);
        let s = e.mem.alloc(0x20a0);
        for i in 0..0x828 {
            e.mem.set_u32(s + 4 * i, 0x6b6b_6b6b);
        }
        vec![s]
    })
    .run()
    .assert_same();
}

#[test]
fn at_5c() {
    Diff::new(entry!(0x006c_9900, search::at_5c(u32) -> u32))
        .common()
        .plain(0x006c_9900)
        .inputs(&[Input::Word])
        .setup(|_, case| vec![case.word(0)])
        .run()
        .assert_same();
}

#[test]
fn at_34() {
    Diff::new(entry!(0x006a_9540, search::at_34(Ptr) -> u32))
        .common()
        .plain(0x006a_9540)
        .inputs(&[Input::Word])
        .setup(|_, case| vec![case.word(0)])
        .run()
        .assert_same();
}

#[test]
fn byte_at_40() {
    Diff::new(entry!(0x006b_05d0, search::byte_at_40(Ptr) -> u8))
        .common()
        .plain(0x006b_05d0)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            let n = e.mem.alloc(0x44);
            e.mem.set_u32(n + 0x40, case.word(0));
            vec![n]
        })
        .run()
        .assert_same();
}

#[test]
fn edges_equal() {
    Diff::new(entry!(
        0x006d_4ca0,
        search::edges_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .common()
    .plain(0x006d_4ca0)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 0x1_0000])])
    .setup(|e, case| {
        stand_ins(e);
        let (a, b) = (e.mem.alloc(0xc), e.mem.alloc(0xc));
        e.mem.set_u32(a, 0x10);
        e.mem.set_u32(b, 0x10 + case.word(0));
        e.mem.set_u32(a + 4, 0x0005_0003);
        e.mem.set_u32(b + 4, 0x0007_0003 + case.word(1));
        vec![a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn append_edge() {
    Diff::new(entry!(0x006d_b4f0, search::append_edge(Ptr<_>, u32) -> u32))
        .common()
        .plain(0x006d_b4f0)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            stand_ins(e);
            let a = growing(e, case);
            let item = e.mem.alloc(0xc);
            e.mem.set_u32(item, 0x1234);
            e.mem.set_u32(item + 4, 0x0000_0002);
            e.mem.set_u32(item + 8, 0x0000_0001);
            vec![a, item]
        })
        .run()
        .assert_same();
}

#[test]
fn solution_node() {
    Diff::new(entry!(0x006e_78b0, search::solution_node(Ptr, u32) -> u32))
        .common()
        .plain(0x006e_78b0)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            stand_ins(e);
            let s = e.mem.alloc(0x20);
            let data = e.mem.alloc(0x100);
            e.mem.set_u32(s + 8 + 4, data);
            e.mem.set_u32(s + 8 + 8, 3);
            e.mem.set_u32(s + 8 + 0xc, 4);
            vec![s, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn tagged_new() {
    Diff::new(entry!(0x006e_cba0, search::tagged_new(Ptr, u8, u32) -> Ptr))
        .common()
        .plain(0x006e_cba0)
        .inputs(&[Input::Of(&[0, 1, 0x101]), Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            let t = e.mem.alloc(8);
            vec![t, case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

// ---- The point-of-view search ----

#[test]
fn copy_pair() {
    Diff::new(entry!(
        0x0069_85f0,
        pov::copy_pair(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .common()
    .plain(0x0069_85f0)
    .inputs(&F2)
    .setup(|e, case| {
        stand_ins(e);
        let out = e.mem.alloc(8);
        vec![out, pair(e, case, 0)]
    })
    .run()
    .assert_same();
}

#[test]
fn relative() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x0069_8620,
            pov::relative(Ptr<_>, Ptr<_>, Ptr<_>) -> Ptr<_>
        ))
        .common()
        .by(base)
        .plain(0x0069_8620)
        .inputs(&inputs(&[&F2, &F2]))
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            stand_ins(e);
            let out = e.mem.alloc(8);
            vec![pair(e, case, 0), out, pair(e, case, 2)]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn rotated() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006a_0e90,
            pov::rotated(Ptr<_>, Ptr<_>, Ptr<_>) -> Ptr<_>
        ))
        .common()
        .by(base)
        .plain(0x006a_0e90)
        .inputs(&inputs(&[&F2, &F2]))
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            stand_ins(e);
            let out = e.mem.alloc(8);
            vec![pair(e, case, 0), out, pair(e, case, 2)]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn quadrant() {
    for base in BY_THREAD {
        Diff::new(entry!(0x0069_8680, pov::quadrant(Ptr<_>) -> u32))
            .common()
            .by(base)
            .plain(0x0069_8680)
            .inputs(&[Input::F32, Input::F32])
            .setup(|e, case| {
                stand_ins(e);
                vec![pair(e, case, 0)]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn arc_contains() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006a_0660,
            pov::arc_contains(Ptr<_>, Ptr<_>) -> bool
        ))
        .common()
        .by(base)
        .plain(0x006a_0660)
        .inputs(&inputs(&[&F2, &[Input::Flag]]))
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            stand_ins(e);
            let arc = e.mem.alloc(0x14);
            point_at(e, arc, [ONE, 0, 0]);
            e.mem.set_u32(arc + 8, 0x3f35_04f3);
            e.mem.set_u32(arc + 0xc, 0x3f35_04f3);
            e.mem.set_u32(arc + 0x10, case.word(2));
            vec![arc, pair(e, case, 0)]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn sphere_new() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006a_04b0,
            pov::sphere_new(Ptr<_>, Ptr<_>, f32) -> Ptr<_>
        ))
        .common()
        .by(base)
        .plain(0x006a_04b0)
        .inputs(&[Input::F32, Input::F32])
        .setup(|e, case| {
            stand_ins(e);
            let s = e.mem.alloc(0x10);
            let c = point(e, [bits(case, 1), ONE, TWO]);
            vec![s, c, bits(case, 0)]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn angle_new() {
    for base in BY_THREAD {
        Diff::new(entry!(0x006a_04e0, pov::angle_new(Ptr<_>, f32) -> Ptr<_>))
            .common()
            .by(base)
            .plain(0x006a_04e0)
            .inputs(&[Input::F32])
            .setup(|e, case| {
                stand_ins(e);
                let a = e.mem.alloc(8);
                vec![a, bits(case, 0)]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn arc_new() {
    Diff::new(entry!(
        0x006a_05e0,
        pov::arc_new(Ptr<_>, Ptr<_>, Ptr<_>, u32) -> Ptr<_>
    ))
    .common()
    .plain(0x006a_05e0)
    .inputs(&inputs(&[&F2, &[Input::Word]]))
    .setup(|e, case| {
        stand_ins(e);
        let arc = e.mem.alloc(0x14);
        let (a, b) = (pair(e, case, 0), point(e, [TWO, HALF, 0]));
        vec![arc, a, b, case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn arc_assign() {
    Diff::new(entry!(
        0x006a_0620,
        pov::arc_assign(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .common()
    .plain(0x006a_0620)
    .inputs(&inputs(&[&F2, &[Input::Word]]))
    .setup(|e, case| {
        stand_ins(e);
        let arc = e.mem.alloc(0x14);
        let other = e.mem.alloc(0x14);
        point_at(e, other, [bits(case, 0), bits(case, 1), TWO]);
        e.mem.set_u32(other + 0xc, HALF);
        e.mem.set_u32(other + 0x10, case.word(2));
        vec![arc, other]
    })
    .run()
    .assert_same();
}

#[test]
fn vertex_new() {
    Diff::new(entry!(0x006a_0480, pov::vertex_new(Ptr) -> Ptr))
        .common()
        .plain(0x006a_0480)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            stand_ins(e);
            vec![e.mem.alloc(0x20)]
        })
        .run()
        .assert_same();
}

#[test]
fn tangents_new() {
    Diff::new(entry!(0x006a_0870, pov::tangents_new(Ptr) -> Ptr))
        .common()
        .plain(0x006a_0870)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            stand_ins(e);
            vec![e.mem.alloc(0x30)]
        })
        .run()
        .assert_same();
}

/// A mesh edge of three words from the case.
fn mesh_edge(e: &mut Engine, case: &Case) -> u32 {
    let m = e.mem.alloc(0xc);
    for i in 0..3 {
        e.mem
            .set_u32(m + 4 * i, case.word(0).rotate_left(8 * i) ^ i);
    }
    m
}

#[test]
fn mesh_edge_new() {
    Diff::new(entry!(
        0x006c_4350,
        pov::mesh_edge_new(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .common()
    .plain(0x006c_4350)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        let out = e.mem.alloc(0xc);
        vec![out, mesh_edge(e, case)]
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_edge_copy() {
    Diff::new(entry!(
        0x006b_c870,
        pov::mesh_edge_copy(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .common()
    .plain(0x006b_c870)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        let out = e.mem.alloc(0xc);
        vec![out, mesh_edge(e, case)]
    })
    .run()
    .assert_same();
}

#[test]
fn triangle_ref_copy() {
    Diff::new(entry!(
        0x0069_a690,
        pov::triangle_ref_copy(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .common()
    .plain(0x0069_a690)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        let out = e.mem.alloc(0xc);
        vec![out, mesh_edge(e, case)]
    })
    .run()
    .assert_same();
}

#[test]
fn triangle_ref_set() {
    Diff::new(entry!(
        0x0069_a660,
        pov::triangle_ref_set(Ptr<_>, u32, u16) -> Ptr<_>
    ))
    .common()
    .plain(0x0069_a660)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        let out = e.mem.alloc(0xc);
        vec![out, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_edge_set() {
    Diff::new(entry!(
        0x0069_a6c0,
        pov::mesh_edge_set(Ptr<_>, u32, u16, u32) -> Ptr<_>
    ))
    .common()
    .plain(0x0069_a6c0)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        let out = e.mem.alloc(0xc);
        vec![out, case.word(0), case.word(1), case.word(0) ^ 0x55]
    })
    .run()
    .assert_same();
}

#[test]
fn edge_pair_copy() {
    Diff::new(entry!(
        0x006b_39a0,
        pov::edge_pair_copy(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .common()
    .plain(0x006b_39a0)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        let (out, from) = (e.mem.alloc(0x20), e.mem.alloc(0x20));
        for i in 0..8 {
            e.mem
                .set_u32(from + 4 * i, case.word(0).wrapping_mul(i + 1));
        }
        vec![out, from]
    })
    .run()
    .assert_same();
}

#[test]
fn edge_location_new() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006a_0c10,
            pov::edge_location_new(Ptr<_>, Ptr<_>, Ptr<_>) -> Ptr<_>
        ))
        .common()
        .by(base)
        .plain(0x006a_0c10)
        .inputs(&inputs(&[&[Input::Word], &P3]))
        .setup(|e, case| {
            stand_ins(e);
            let out = e.mem.alloc(0x18);
            vec![out, mesh_edge(e, case), case_point(e, case, 1)]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn edge_location_copy() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006a_0e50,
            pov::edge_location_copy(Ptr<_>, Ptr<_>) -> Ptr<_>
        ))
        .common()
        .by(base)
        .plain(0x006a_0e50)
        .inputs(&inputs(&[&[Input::Word], &P3]))
        .setup(|e, case| {
            stand_ins(e);
            let (out, from) = (e.mem.alloc(0x18), e.mem.alloc(0x18));
            let m = mesh_edge(e, case);
            for i in 0..3 {
                let w = e.mem.u32(m + 4 * i);
                e.mem.set_u32(from + 4 * i, w);
            }
            point_at(e, from + 0xc, [bits(case, 1), bits(case, 2), bits(case, 3)]);
            vec![out, from]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn distance_to_segment() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006b_9b10,
            pov::distance_to_segment(Ptr<_>, Ptr<_>, Ptr<_>, Ptr) -> f32
        ))
        .common()
        .by(base)
        .plain(0x006b_9b10)
        .inputs(&inputs(&[
            &P3,
            &[Input::F32Swept(TEN), Input::F32Swept(ONE)],
            &[Input::Flag],
        ]))
        .max_cases(256)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            stand_ins(e);
            let p = case_point(e, case, 0);
            let s = point(e, [0, 0, 0]);
            let end = point(e, [bits(case, 3), bits(case, 4), ONE]);
            let inside = if case.word(5) == 1 { e.mem.alloc(4) } else { 0 };
            vec![p, s, end, inside]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn intersection() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006b_a240,
            pov::intersection(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>) -> bool
        ))
        .common()
        .by(base)
        .plain(0x006b_a240)
        .inputs(&inputs(&[
            &P3,
            &[Input::F32Swept(TEN), Input::F32Swept(0xc120_0000)],
        ]))
        .max_cases(256)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            stand_ins(e);
            let a = point(e, [0, 0, 0]);
            let b = case_point(e, case, 0);
            let c = point(e, [bits(case, 3), bits(case, 4), ONE]);
            let d = point(e, [0xc120_0000, TEN, ONE]);
            let out = e.mem.alloc(0xc);
            vec![a, b, c, d, out]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn crossing() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006b_9e90,
            pov::crossing(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>) -> bool
        ))
        .common()
        .by(base)
        .plain(0x006b_9e90)
        .inputs(&inputs(&[
            &P3,
            &[Input::F32Swept(TEN), Input::F32Swept(0xc120_0000)],
        ]))
        .max_cases(256)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            stand_ins(e);
            let p1 = point(e, [0, 0, 0]);
            let p2 = case_point(e, case, 0);
            let p3 = point(e, [bits(case, 3), bits(case, 4), 0]);
            let p4 = point(e, [0xc120_0000, TEN, 0]);
            let out = e.mem.alloc(8);
            vec![p1, p2, p3, p4, out]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn height_in() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006b_9cf0,
            pov::height_in(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>, Ptr, f32, f32) -> bool
        ))
        .common()
        .by(base)
        .plain(0x006b_9cf0)
        .inputs(&height_inputs())
        .max_cases(256)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            stand_ins(e);
            let p1 = point(e, [0, 0, 0]);
            let p2 = case_point(e, case, 5);
            let p3 = point(e, [0, TEN, TWO]);
            let p = case_point(e, case, 0);
            let out = e.mem.alloc(4);
            vec![p1, p2, p3, p, out, bits(case, 3), bits(case, 4)]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn segment_within() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006b_ab00,
            pov::segment_within(Ptr<_>, f32, Ptr<_>, Ptr<_>) -> bool
        ))
        .common()
        .by(base)
        .plain(0x006b_ab00)
        .inputs(&inputs(&[&P3, &[Input::F32Swept(TWO)]]))
        .max_cases(256)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            stand_ins(e);
            let c = case_point(e, case, 0);
            let a = point(e, [0, 0, 0]);
            let b = point(e, [TEN, ONE, 0]);
            vec![c, bits(case, 3), a, b]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn sphere_tangents() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006b_b570,
            pov::sphere_tangents(Ptr<_>, Ptr<_>, u32, Ptr) -> u32
        ))
        .common()
        .by(base)
        .plain(0x006b_b570)
        .inputs(&inputs(&[
            &P3,
            &[Input::F32Swept(ONE), Input::F32Swept(HALF)],
            &[Input::Flag],
        ]))
        .max_cases(256)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            stand_ins(e);
            let a = e.mem.alloc(0x10);
            point_at(e, a, [0, 0, 0]);
            e.mem.set_u32(a + 0xc, bits(case, 3));
            let b = e.mem.alloc(0x10);
            point_at(e, b, [bits(case, 0), bits(case, 1), bits(case, 2)]);
            e.mem.set_u32(b + 0xc, bits(case, 4));
            let out = e.mem.alloc(0x40);
            vec![a, b, case.word(5), out]
        })
        .run()
        .assert_same();
    }
}

// ---- Pathing locations ----

#[test]
fn world_space() {
    Diff::new(entry!(0x0044_1110, location::world_space(Ptr<_>) -> u32))
        .common()
        .plain(0x0044_1110)
        .inputs(&[Input::Flag])
        .setup(|e, _| vec![world(e).location])
        .run()
        .assert_same();
}

#[test]
fn is_valid() {
    Diff::new(entry!(0x006a_9520, location::is_valid(Ptr<_>) -> bool))
        .common()
        .plain(0x006a_9520)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 0x82])])
        .setup(|e, case| {
            let w = world(e);
            e.mem.set_u8(w.location + 0x26, case.word(0) as u8);
            vec![w.location]
        })
        .run()
        .assert_same();
}

/// The world's location with no info (0), no triangle (1), an unloaded mesh (2), or as made (3).
fn located(e: &mut Engine, case: &Case) -> World {
    let w = world(e);
    match case.word(0) {
        0 => e.mem.set_u32(w.location + 0x10, 0),
        1 => e.mem.set_u16(w.location + 0x24, 0xffff),
        2 => e.mem.set_u32(w.info + 0x54, 0),
        _ => {}
    }
    w
}

#[test]
fn mesh_and_triangle() {
    Diff::new(entry!(
        0x006d_d640,
        location::mesh_and_triangle(Ptr<_>, Ptr, Ptr) -> bool
    ))
    .common()
    .plain(0x006d_d640)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let w = located(e, case);
        let (h, t) = (holder(e), outs(e));
        vec![w.location, h, t]
    })
    .run()
    .assert_same();
}

#[test]
fn location_mesh() {
    Diff::new(entry!(0x006d_d610, location::mesh(Ptr<_>, Ptr) -> bool))
        .common()
        .plain(0x006d_d610)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            let w = located(e, case);
            let h = holder(e);
            vec![w.location, h]
        })
        .run()
        .assert_same();
}

#[test]
fn has_triangle() {
    Diff::new(entry!(0x006d_d6a0, location::has_triangle(Ptr<_>) -> bool))
        .common()
        .plain(0x006d_d6a0)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| vec![located(e, case).location])
        .run()
        .assert_same();
}

#[test]
fn location_cell() {
    Diff::new(entry!(0x006d_d4f0, location::cell(Ptr<_>) -> u32))
        .common()
        .plain(0x006d_d4f0)
        .inputs(&[
            Input::Of(&[0, 0x40]),
            Input::Of(&[0, 0x0400_0000]),
            Input::Of(&[0, 0x123]),
        ])
        .setup(|e, case| {
            let w = world(e);
            e.mem.set_u32(w.location + 0x18, case.word(0));
            e.mem.set_u32(w.location + 0x1c, case.word(1));
            e.mem.set_u32(w.location + 0x20, case.word(2));
            vec![w.location]
        })
        .run()
        .assert_same();
}

fn ray_array_storage(e: &mut Engine, case: &Case) -> u32 {
    e.register(0x0072_ba80, |_, _| ret(0));
    // The arrays' vtables live in the exe's data.
    e.map(0x0106_d000, 0x1000);
    for vtable in [0x0106_d650, 0x0106_d664] {
        e.mem.set_u32(vtable + 8, VT_FN + 8);
    }
    e.register(VT_FN + 8, |_, _| ret(0));
    e.register(0x0040_1030, |_, _| ret(0));
    let buffer = if case.word(0) == 0 {
        0
    } else {
        e.mem.alloc(16)
    };
    array(e, buffer, 2, 4)
}

#[test]
fn ray_request_array_new() {
    Diff::new(entry!(
        0x006e_be90,
        pathing::ray_arrays::ray_request_array_new(Ptr<_>) -> Ptr<_>
    ))
    .family(&pathing::PATHING)
    .family(&engine_typed::dispatch::DISPATCH)
    .inputs(&[Input::Flag])
    .setup(|e, case| vec![ray_array_storage(e, case)])
    .run()
    .assert_same();
}

#[test]
fn ray_request_array_destruct() {
    Diff::new(entry!(
        0x006e_bec0,
        pathing::ray_arrays::ray_request_array_destruct(Ptr<_>)
    ))
    .family(&pathing::PATHING)
    .family(&engine_typed::dispatch::DISPATCH)
    .inputs(&[Input::Flag])
    .setup(|e, case| vec![ray_array_storage(e, case)])
    .run()
    .assert_same();
}

#[test]
fn ray_request_array_delete() {
    Diff::new(entry!(
        0x006e_ca20,
        pathing::ray_arrays::ray_request_array_delete(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&pathing::PATHING)
    .family(&engine_typed::dispatch::DISPATCH)
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| vec![ray_array_storage(e, case), case.word(1)])
    .run()
    .assert_same();
}

#[test]
fn ray_result_array_new() {
    Diff::new(entry!(
        0x006e_bee0,
        pathing::ray_arrays::ray_result_array_new(Ptr<_>) -> Ptr<_>
    ))
    .family(&pathing::PATHING)
    .family(&engine_typed::dispatch::DISPATCH)
    .inputs(&[Input::Flag])
    .setup(|e, case| vec![ray_array_storage(e, case)])
    .run()
    .assert_same();
}

#[test]
fn ray_result_array_destruct() {
    Diff::new(entry!(
        0x006e_bf10,
        pathing::ray_arrays::ray_result_array_destruct(Ptr<_>)
    ))
    .family(&pathing::PATHING)
    .family(&engine_typed::dispatch::DISPATCH)
    .inputs(&[Input::Flag])
    .setup(|e, case| vec![ray_array_storage(e, case)])
    .run()
    .assert_same();
}

#[test]
fn ray_result_array_delete() {
    Diff::new(entry!(
        0x006e_ca50,
        pathing::ray_arrays::ray_result_array_delete(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&pathing::PATHING)
    .family(&engine_typed::dispatch::DISPATCH)
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| vec![ray_array_storage(e, case), case.word(1)])
    .run()
    .assert_same();
}

/// A location's bytes before construction.
fn raw_location(e: &mut Engine) -> u32 {
    let l = e.mem.alloc(0x28);
    for i in 0..10 {
        e.mem.set_u32(l + 4 * i, 0x6b6b_6b6b);
    }
    l
}

fn virtual_node_storage(e: &mut Engine) -> u32 {
    let node = e.mem.alloc(0x30);
    for offset in (0..0x30).step_by(4) {
        e.mem.set_u32(node + offset, 0x7575_7575);
    }
    node
}

#[test]
fn virtual_node_new() {
    Diff::new(entry!(
        0x006f_4cd0,
        location::virtual_node_new(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .setup(|e, _| {
        stand_ins(e);
        vec![virtual_node_storage(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn virtual_node_from_location() {
    Diff::new(entry!(
        0x006f_4d00,
        location::virtual_node_from_location(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let w = world(e);
        e.mem.set_u8(w.location + 0x26, 0);
        e.mem.set_u32(w.location + 0x14, 0);
        if case.word(0) == 0 {
            e.mem.set_u32(w.location + 0x10, 0);
        } else if case.word(0) == 2 {
            // The success bit is added to the flags present after resolution.
            e.register(0x006d_d6f0, |e, args| {
                e.mem.set_u32(args[0] - 4, 0x42);
                ret(1)
            });
        }
        vec![virtual_node_storage(e), w.location]
    })
    .run()
    .assert_same();
}

#[test]
fn location_new() {
    Diff::new(entry!(0x006d_cbb0, location::new(Ptr<_>) -> Ptr<_>))
        .common()
        .plain(0x006d_cbb0)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            stand_ins(e);
            vec![raw_location(e)]
        })
        .run()
        .assert_same();
}

#[test]
fn location_new_at() {
    Diff::new(entry!(
        0x006d_cee0,
        location::new_at(Ptr<_>, u32, u32, u32) -> Ptr<_>
    ))
    .common()
    .plain(0x006d_cee0)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        let p = point(e, [case.word(0), ONE, TWO]);
        let c = cell(e, case.word(0) & 1 == 1);
        let ws = e.mem.u32(c + 0x20);
        vec![raw_location(e), p, c, ws]
    })
    .run()
    .assert_same();
}

#[test]
fn location_new_in() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006d_cf20,
            location::new_in(Ptr<_>, Ptr<_>, Ptr<_>) -> Ptr<_>
        ))
        .common()
        .by(base)
        .plain(0x006d_cf20)
        .inputs(&inputs(&[&P3, &[Input::Flag]]))
        .setup(|e, case| {
            let w = world(e);
            let p = case_point(e, case, 0);
            let info = if case.word(3) == 1 {
                w.info
            } else {
                w.other_info
            };
            vec![raw_location(e), p, info]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn location_copy() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006d_cc40,
            location::copy(Ptr<_>, Ptr<_>) -> Ptr<_>
        ))
        .common()
        .by(base)
        .plain(0x006d_cc40)
        .inputs(&P3)
        .setup(|e, case| {
            let w = world(e);
            point_at(
                e,
                w.location + 4,
                [bits(case, 0), bits(case, 1), bits(case, 2)],
            );
            vec![raw_location(e), w.location]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn location_assign() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006d_cce0,
            location::assign(Ptr<_>, Ptr<_>) -> Ptr<_>
        ))
        .common()
        .by(base)
        .plain(0x006d_cce0)
        .inputs(&P3)
        .setup(|e, case| {
            let w = world(e);
            point_at(
                e,
                w.location + 4,
                [bits(case, 0), bits(case, 1), bits(case, 2)],
            );
            vec![raw_location(e), w.location]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn world_location_new() {
    Diff::new(entry!(0x006d_5320, location::world_location_new(Ptr) -> Ptr))
        .common()
        .plain(0x006d_5320)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            stand_ins(e);
            vec![raw_location(e)]
        })
        .run()
        .assert_same();
}

// ---- Fixed rounding checks ----
//
// Each runs one input under both control words bit for bit ([`ROUNDING_BY_THREAD`]): an input where
// rounding every step to a float (the main thread) and rounding once (the other threads) part, found
// beforehand with a float emulation, so a function computed in the wrong precision for its thread
// fails. Each precision choice of the family has one.

/// The fixed checks' one case: the setups place their own floats.
const FIXED: [Input; 1] = [Input::F32Swept(ONE)];

#[test]
fn rounding_length_xy_squared() {
    // 1.533 squared plus 1.888 squared: 0x40bd398a rounded each step, 0x40bd3989 once.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(0x0059_5c80, point::length_xy_squared(Ptr<_>) -> f32))
            .common()
            .by(base)
            .plain(0x0059_5c80)
            .inputs(&FIXED)
            .setup(|e, _| {
                stand_ins(e);
                vec![point(e, [0x3fc4_318a, 0x3ff1_a486, 0])]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn rounding_length_squared() {
    // The x and y part agrees at either precision; adding z squared parts: 0x40d5df04 against
    // 0x40d5df05.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(0x004a_7290, point::length_squared(Ptr<_>) -> f32))
            .common()
            .by(base)
            .plain(0x004a_7290)
            .inputs(&FIXED)
            .setup(|e, _| {
                stand_ins(e);
                vec![point(e, [0x3fd5_a0d5, 0x3f8e_fe57, 0x3fd0_5e9a])]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn rounding_rotated() {
    // Both components part: (0x3da186e0, 0x40b0060e) rounded each step, (0x3da186d9, 0x40b0060d)
    // once. The same pair parts in both of the relative direction's components too (the shared body).
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x006a_0e90,
            pov::rotated(Ptr<_>, Ptr<_>, Ptr<_>) -> Ptr<_>
        ))
        .common()
        .by(base)
        .plain(0x006a_0e90)
        .inputs(&FIXED)
        .setup(|e, _| {
            stand_ins(e);
            let a = e.mem.alloc(8);
            e.mem.set_u32(a, 0x3fd2_2d47);
            e.mem.set_u32(a + 4, 0x3ff3_0ccc);
            let b = e.mem.alloc(8);
            e.mem.set_u32(b, 0x3fd6_c980);
            e.mem.set_u32(b + 4, 0x3fb4_6b82);
            let out = e.mem.alloc(8);
            vec![a, out, b]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn rounding_segment_within() {
    // A segment of one point at the origin, the centre at (r, 0, 0) and the radius r = 0x3fb500ff:
    // the squared distance is r * r stored, 0x3ffff4d1, and the radius squared unstored is that float
    // on the main thread (not above it: outside) and the exact product on the others (above: within).
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x006b_ab00,
            pov::segment_within(Ptr<_>, f32, Ptr<_>, Ptr<_>) -> bool
        ))
        .common()
        .by(base)
        .plain(0x006b_ab00)
        .inputs(&FIXED)
        .setup(|e, _| {
            stand_ins(e);
            let c = point(e, [0x3fb5_00ff, 0, 0]);
            let a = point(e, [0, 0, 0]);
            let b = point(e, [0, 0, 0]);
            vec![c, 0x3fb5_00ff, a, b]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn rounding_scaled_cost() {
    // The key 0x3fd53d52 times 19 over the scale 0x3fee5398: 17 when the product rounds to a float
    // first, 16 (16.9999...) when the quotient rounds once.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(0x006f_4790, search::scaled_cost(Ptr, Ptr<_>) -> u32))
            .common()
            .by(base)
            .plain(0x006f_4790)
            .inputs(&FIXED)
            .setup(|e, _| {
                stand_ins(e);
                let s = e.mem.alloc(4);
                e.mem.set_u32(s, 0x3fee_5398);
                let node = e.mem.alloc(8);
                e.mem.set_u32(node, 0x3fd5_3d52);
                e.mem.set_u32(node + 4, 0);
                vec![s, node]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn rounding_intersection() {
    // Four points whose side tests and crossing fraction each part between the precisions: either
    // swapped alone moves the crossing point on both words.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x006b_a240,
            pov::intersection(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>) -> bool
        ))
        .common()
        .by(base)
        .plain(0x006b_a240)
        .inputs(&FIXED)
        .setup(|e, _| {
            stand_ins(e);
            let a = point(e, [0x40c9_66e0, 0xc058_d9c0, ONE]);
            let b = point(e, [0x408f_f60a, 0x4179_a51e, ONE]);
            let c = point(e, [0xbfdd_d014, 0x40a4_fc26, ONE]);
            let d = point(e, [0x4159_daf2, 0x4093_e441, ONE]);
            let out = e.mem.alloc(0xc);
            vec![a, b, c, d, out]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn rounding_height_in() {
    // A triangle with full-mantissa corners and a point inside it: the barycentric height is
    // 0x40b80a01 rounded each step and 0x40b80a02 once (the limits wide, so it passes either way).
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x006b_9cf0,
            pov::height_in(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>, Ptr, f32, f32) -> bool
        ))
        .common()
        .by(base)
        .plain(0x006b_9cf0)
        .inputs(&FIXED)
        .setup(|e, _| {
            stand_ins(e);
            let p1 = point(e, [0, 0, 0x40d8_a203]);
            let p2 = point(e, [0x413d_b3e7, 0, 0x40b3_0129]);
            let p3 = point(e, [0, 0x4135_1928, 0x4083_a809]);
            let p = point(e, [0x405b_e8b6, 0x4038_e393, 0]);
            let out = e.mem.alloc(4);
            vec![p1, p2, p3, p, out, 0x42c8_0000, 0x42c8_0000]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn rounding_sphere_tangents() {
    // Two spheres of radius 0 (no division) whose centres differ by (0x3f83778e, 0x3fb97894): the
    // outer tangent's first direction is 0x3f50da81 rounded each step and 0x3f50da82 once.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x006b_b570,
            pov::sphere_tangents(Ptr<_>, Ptr<_>, u32, Ptr) -> u32
        ))
        .common()
        .by(base)
        .plain(0x006b_b570)
        .inputs(&FIXED)
        .setup(|e, _| {
            stand_ins(e);
            let a = e.mem.alloc(0x10);
            point_at(e, a, [0, 0, 0]);
            let b = e.mem.alloc(0x10);
            point_at(e, b, [0x3f83_778e, 0x3fb9_7894, 0]);
            let out = e.mem.alloc(0x40);
            vec![a, b, 0, out]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn rounding_is_goal() {
    // The request's radius t = 0x4317a791 (above 100) and a node t / 2 from the goal in x on another
    // triangle: its squared distance is (t / 2)^2 stored, and the limit t * (t * 0.25) is that float
    // on the main thread (not below it: no goal) and the exact product on the others (below: the
    // goal).
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(0x006a_79c0, search::is_goal(Ptr<_>, Ptr) -> bool))
            .common()
            .by(base)
            .plain(0x006a_79c0)
            .inputs(&FIXED)
            .setup(|e, _| {
                let w = world(e);
                let half = f32::from_bits(0x4317_a791) / 2.0;
                point_at(e, w.node + 0x10, [(1.0 - half).to_bits(), ONE, ONE]);
                e.mem.set_u16(w.node + 0xc, 1);
                let request = e.mem.u32(w.search + 0x2058);
                e.mem.set_u32(request + 0x68, 0x4317_a791);
                e.mem.set_u32(request + 0x74, 0x4317_a791);
                vec![w.search, w.node]
            })
            .run()
            .assert_same();
    }
}

/// Four directions' points for the crossing test: `(x, y)` pairs.
fn crossing_points(e: &mut Engine, p: [[u32; 2]; 4]) -> [u32; 4] {
    p.map(|[x, y]| {
        let a = e.mem.alloc(8);
        e.mem.set_u32(a, x);
        e.mem.set_u32(a + 4, y);
        a
    })
}

#[test]
fn rounding_crossing() {
    // The other threads' word ([`MAIN_WORD_DIFFERS`] keeps the crossing test there): four points
    // where the sum `s1 + s3 - s4` rounded each step moves the crossing's y by one ulp (0x40899c66
    // against 0x40899c67).
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x006b_9e90,
            pov::crossing(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>) -> bool
        ))
        .common()
        .by(base)
        .plain(0x006b_9e90)
        .inputs(&FIXED)
        .setup(|e, _| {
            stand_ins(e);
            let [p1, p2, p3, p4] = crossing_points(
                e,
                [
                    [0x40f7_a5b3, 0xbe11_a480],
                    [0x40db_6219, 0x417c_368d],
                    [0xbf38_e610, 0x408f_b46d],
                    [0x4151_d1aa, 0x4085_70d6],
                ],
            );
            let out = e.mem.alloc(8);
            vec![p1, p2, p3, p4, out]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn rounding_crossing_main_thread() {
    // The crossing test's translation computes in doubles under the main thread's word too (a
    // translation bug, [`MAIN_WORD_DIFFERS`]), so there is no comparison there: the typed version is
    // checked against the exe's arithmetic worked out by hand instead (each step rounded to a float,
    // found with a float emulation). With the sum `s1 + s3 - s4` in doubles the crossing's y would be
    // 0x4090236c.
    let mut e = Engine::new_untyped_for_test();
    stand_ins(&mut e);
    let [p1, p2, p3, p4] = crossing_points(
        &mut e,
        [
            [0x40ea_5d07, 0xbd22_a280],
            [0x40e5_99f6, 0x4177_44ee],
            [0xbf52_63a0, 0x40ab_6c23],
            [0x4140_2d0e, 0x4080_350d],
        ],
    );
    let out = e.mem.alloc(8);
    // The engine's copy of the word too: `fabs` (the absolute value) saves and restores it.
    engine_core::units::crt::set_x87_control_word(&mut e, MAIN_THREAD);
    let hit = pov::crossing(
        &mut e,
        Ptr::new(p1),
        Ptr::new(p2),
        Ptr::new(p3),
        Ptr::new(p4),
        Ptr::new(out),
    );
    engine_core::units::crt::set_x87_control_word(&mut e, OTHER_THREADS);
    assert!(hit);
    assert_eq!(
        [e.mem.u32(out), e.mem.u32(out + 4)],
        [0x40e8_f781, 0x4090_236d]
    );
}

#[test]
fn rounding_is_goal_main_thread() {
    // The goal test's translation computes in doubles under the main thread's word too (a translation
    // bug, [`MAIN_WORD_DIFFERS`]), so there is no comparison there: [`rounding_is_goal`]'s node checked
    // against the exe's arithmetic worked out by hand instead. Rounded to a float, the limit
    // t * (t * 0.25) is the node's squared distance itself, which is not below it: no goal (the node is
    // on another triangle). With the limit in doubles it would be the goal.
    let mut e = Engine::new_untyped_for_test();
    let w = world(&mut e);
    let half = f32::from_bits(0x4317_a791) / 2.0;
    point_at(&mut e, w.node + 0x10, [(1.0 - half).to_bits(), ONE, ONE]);
    e.mem.set_u16(w.node + 0xc, 1);
    let request = e.mem.u32(w.search + 0x2058);
    e.mem.set_u32(request + 0x68, 0x4317_a791);
    e.mem.set_u32(request + 0x74, 0x4317_a791);
    engine_core::units::crt::set_x87_control_word(&mut e, MAIN_THREAD);
    let goal = search::is_goal(&mut e, Ptr::new(w.search), Ptr::new(w.node));
    engine_core::units::crt::set_x87_control_word(&mut e, OTHER_THREADS);
    assert!(!goal);
}

// ---- Branches the swept cases do not reach ----
//
// Each a fixed input, bit for bit under both control words ([`ROUNDING_BY_THREAD`]: the values are
// exact or rounded alike at either precision), reaching one branch of the family's logic.

#[test]
fn closest_triangle_by_centre() {
    // No triangle's height is found, so the search falls back to the nearest centre: the point (14.5,
    // 6.5) lies in grid cell (1, 0), whose list holds triangles 0 to 2 (1 skipped, flagged), and
    // triangle 2's centre (13.3, 3.3) is nearer than triangle 0's.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x0069_6cf0,
            navmesh::closest_triangle(Ptr<_>, Ptr<_>, Ptr, Ptr) -> bool
        ))
        .common()
        .by(base)
        .plain(0x0069_6cf0)
        .inputs(&FIXED)
        .setup(|e, _| {
            let w = world(e);
            e.register(0x0069_7730, |_, _| ret(0));
            let p = point(e, [0x4168_0000, 0x40d0_0000, 0]);
            let o = outs(e);
            vec![w.mesh, p, o, o + 4]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn triangle_for_under_water() {
    // A mesh with water (its height 10, so the limit is 60) and the point at height 0, under it: the
    // only found height, triangle 0's -190 (below -180), counts there; above the water it would not.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x0069_6a50,
            navmesh::triangle_for(Ptr<_>, Ptr<_>, u32) -> u16
        ))
        .common()
        .by(base)
        .plain(0x0069_6a50)
        .inputs(&FIXED)
        .setup(|e, _| {
            let w = world(e);
            e.mem.set_u32(w.mesh + 0x24, w.info);
            e.register(0x0069_7810, |e, a| {
                if a[1] & 0xffff == 0 {
                    e.mem.set_u32(a[3], 0xc33e_0000);
                    ret(1)
                } else {
                    ret(0)
                }
            });
            let p = point(e, [TWO, TWO, 0]);
            vec![w.mesh, p, 0x1234]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn intersection_far_end_on_line() {
    // b = (0, 5) lies exactly on the line through c = (10, 0) and d = (-10, 10) (its side test is an
    // exact zero) while a = (0, 0) does not: no intersection.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x006b_a240,
            pov::intersection(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>) -> bool
        ))
        .common()
        .by(base)
        .plain(0x006b_a240)
        .inputs(&FIXED)
        .setup(|e, _| {
            stand_ins(e);
            let a = point(e, [0, 0, 0]);
            let b = point(e, [0, 0x40a0_0000, 0]);
            let c = point(e, [TEN, 0, ONE]);
            let d = point(e, [0xc120_0000, TEN, ONE]);
            let out = e.mem.alloc(0xc);
            vec![a, b, c, d, out]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn crossing_measured_again() {
    // p2 = (5, -5) lies exactly on the line through p3 = (-10, 10) and p4 = (10, -10): the sum of the
    // other side tests comes out a little off zero, below 0.001, so the side is measured again, an
    // exact zero, and there is no crossing (with the sum kept it would cross at p2). Under the other
    // threads' word ([`MAIN_WORD_DIFFERS`]).
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x006b_9e90,
            pov::crossing(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>) -> bool
        ))
        .common()
        .by(base)
        .plain(0x006b_9e90)
        .inputs(&FIXED)
        .setup(|e, _| {
            stand_ins(e);
            let [p1, p2, p3, p4] = crossing_points(
                e,
                [
                    [0x4168_c03f, 0xc0f1_0369],
                    [0x40a0_0000, 0xc0a0_0000],
                    [0xc120_0000, TEN],
                    [TEN, 0xc120_0000],
                ],
            );
            let out = e.mem.alloc(8);
            vec![p1, p2, p3, p4, out]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn triangle_z_one_sided() {
    // Triangle 0 (heights 0, 1 and 2 at its corners) under the point (2, 2, 5.6): the point is about 5
    // above it, inside 10 above and 1 below; the other way round it would be 5 below, outside.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x0069_7980,
            navmesh::triangle_z(Ptr<_>, u16, Ptr<_>, f32, f32, Ptr) -> bool
        ))
        .common()
        .by(base)
        .plain(0x0069_7980)
        .inputs(&FIXED)
        .setup(|e, _| {
            let w = world(e);
            let p = point(e, [TWO, TWO, 0x40b3_3333]);
            let out = e.mem.alloc(4);
            vec![w.mesh, 0, p, TEN, ONE, out]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn crossed_edge_end_on_corner() {
    // The segment from (10, -5) to (10, 5) passes through triangle 0's corner (10, 0): on the first
    // edge that corner lies exactly on the segment's line, so it is not the crossed edge; the second
    // edge is.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x0069_8320,
            navmesh::crossed_edge(Ptr<_>, u16, i32, Ptr<_>, Ptr<_>) -> i32
        ))
        .common()
        .by(base)
        .plain(0x0069_8320)
        .inputs(&FIXED)
        .setup(|e, _| {
            let w = world(e);
            let a = point(e, [TEN, 0xc0a0_0000, 0]);
            let b = point(e, [TEN, 0x40a0_0000, 0]);
            vec![w.mesh, 0, 0xffff_ffff, a, b]
        })
        .run()
        .assert_same();
    }
}

// ---- The review's cases (#521): more main-thread checks, and game sizes ----

/// The crossing test run directly under the main thread's control word (both copies of it): whether
/// it crosses, and the point it writes. Its translation computes in doubles there ([`MAIN_WORD_DIFFERS`]),
/// so these cases check the typed version against the exe's arithmetic worked out by hand (each step
/// rounded to a float, found with a float emulation).
fn crossing_on_main(points: [[u32; 2]; 4]) -> (bool, [u32; 2]) {
    let mut e = Engine::new_untyped_for_test();
    stand_ins(&mut e);
    let [p1, p2, p3, p4] = crossing_points(&mut e, points);
    let out = e.mem.alloc(8);
    engine_core::units::crt::set_x87_control_word(&mut e, MAIN_THREAD);
    let hit = pov::crossing(
        &mut e,
        Ptr::new(p1),
        Ptr::new(p2),
        Ptr::new(p3),
        Ptr::new(p4),
        Ptr::new(out),
    );
    engine_core::units::crt::set_x87_control_word(&mut e, OTHER_THREADS);
    (hit, [e.mem.u32(out), e.mem.u32(out + 4)])
}

#[test]
fn rounding_crossing_fraction_main_thread() {
    // Four points whose crossing fraction alone, taken as a double and rounded once, would move the
    // crossing's y by one ulp (0x4088b83e): rounded each step it is 0x4088b83f.
    let (hit, at) = crossing_on_main([
        [0x40ce_5cd2, 0xc03e_724c],
        [0x4084_a8fd, 0x417b_eadb],
        [0xc014_78c0, 0x4084_32fa],
        [0x4178_1583, 0x408e_6dd0],
    ]);
    assert!(hit);
    assert_eq!(at, [0x40b1_d396, 0x4088_b83f]);
}

#[test]
fn crossing_measured_again_main_thread() {
    // p2 = (3, -3) exactly on the line through p3 = (-10, 10) and p4 = (10, -10): on the main thread
    // the sum of the other side tests comes out a little off zero, below 0.001, so the side is measured
    // again, an exact zero: no crossing (kept, the sum would cross at p2).
    let (hit, _) = crossing_on_main([
        [0x402e_c163, 0xc18f_f364],
        [0x4040_0000, 0xc040_0000],
        [0xc120_0000, TEN],
        [TEN, 0xc120_0000],
    ]);
    assert!(!hit);
}

#[test]
fn crossed_edge_rounding() {
    // A segment past triangle 0's corner (10, 0) where a side test rounds differently step by step
    // than once: on the other threads' word no edge is crossed (-1), against the translation; on the
    // main thread's the second edge, checked by hand in [`crossed_edge_rounding_main_thread`] (the
    // translation is plain `f64` there: [`MAIN_WORD_DIFFERS`]).
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x0069_8320,
            navmesh::crossed_edge(Ptr<_>, u16, i32, Ptr<_>, Ptr<_>) -> i32
        ))
        .common()
        .by(base)
        .plain(0x0069_8320)
        .inputs(&FIXED)
        .setup(|e, _| {
            let w = world(e);
            let a = point(e, [0x4115_90a8, 0xc09c_14de, 0]);
            let b = point(e, [0x412b_cd2c, 0x40b0_8574, 0]);
            vec![w.mesh, 0, 0xffff_ffff, a, b]
        })
        .run()
        .assert_same();
    }
}

/// Coordinates of the size the game's navmeshes have (about 1e5, with fractional parts).
const FAR_X: f32 = 100_001.37;
const FAR_Y: f32 = 50_003.81;

#[test]
fn triangle_for_game_size() {
    // The grid moved out to (99990.5, 49990.25) and the point at (100001.37, 50003.81): its offsets and
    // cell indices at that size, under both words bit for bit.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x0069_6a50,
            navmesh::triangle_for(Ptr<_>, Ptr<_>, u32) -> u16
        ))
        .common()
        .by(base)
        .plain(0x0069_6a50)
        .inputs(&FIXED)
        .setup(|e, _| {
            let w = world(e);
            let g = w.mesh + 0xa8;
            let (min_x, min_y) = (99_990.5f32, 49_990.25f32);
            point_at(e, g + 0x10, [min_x.to_bits(), min_y.to_bits(), 0]);
            point_at(
                e,
                g + 0x18,
                [(min_x + 20.0).to_bits(), (min_y + 20.0).to_bits(), TEN],
            );
            e.mem.set_u32(w.mesh + 0x24, w.info);
            let p = point(e, [FAR_X.to_bits(), FAR_Y.to_bits(), 0x3e99_999a]);
            vec![w.mesh, p, 0x1234]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn closest_triangle_game_size() {
    // The point at (100001.37, 50003.81, 5.5), outside the grid, so every triangle; no height found, so
    // the nearest centre by squared distances of about 1e10, under both words bit for bit.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x0069_6cf0,
            navmesh::closest_triangle(Ptr<_>, Ptr<_>, Ptr, Ptr) -> bool
        ))
        .common()
        .by(base)
        .plain(0x0069_6cf0)
        .inputs(&FIXED)
        .setup(|e, _| {
            let w = world(e);
            e.register(0x0069_7730, |_, _| ret(0));
            let p = point(e, [FAR_X.to_bits(), FAR_Y.to_bits(), 0x40b0_0000]);
            let o = outs(e);
            vec![w.mesh, p, o, o + 4]
        })
        .run()
        .assert_same();
    }
}

/// The crossing case at game size: two segments crossing near (100005, 50003).
const FAR_CROSSING: [[u32; 2]; 4] = [
    [0x47c3_4d90, 0x4743_4b60],
    [0x47c3_52d0, 0x4743_54e0],
    [0x47c3_4b40, 0x4743_5a40],
    [0x47c3_5560, 0x4743_4680],
];

#[test]
fn crossing_game_size() {
    // Under the other threads' word against the translation ([`MAIN_WORD_DIFFERS`]); under the main
    // thread's against the exe's arithmetic by hand: (0x47c35052, 0x4743505d) on both.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x006b_9e90,
            pov::crossing(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>) -> bool
        ))
        .common()
        .by(base)
        .plain(0x006b_9e90)
        .inputs(&FIXED)
        .setup(|e, _| {
            stand_ins(e);
            let [p1, p2, p3, p4] = crossing_points(e, FAR_CROSSING);
            let out = e.mem.alloc(8);
            vec![p1, p2, p3, p4, out]
        })
        .run()
        .assert_same();
    }
    assert_eq!(
        crossing_on_main(FAR_CROSSING),
        (true, [0x47c3_5052, 0x4743_505d])
    );
}

/// The goal test with the node about 1e5 from the goal in x (on another triangle) and the request's
/// radius `t`: whether it is the goal under `word`, run directly.
fn far_goal_on(word: u16, t: u32) -> bool {
    let mut e = Engine::new_untyped_for_test();
    let w = world(&mut e);
    far_goal_setup(&mut e, &w, t);
    engine_core::units::crt::set_x87_control_word(&mut e, word);
    let goal = search::is_goal(&mut e, Ptr::new(w.search), Ptr::new(w.node));
    engine_core::units::crt::set_x87_control_word(&mut e, OTHER_THREADS);
    goal
}

/// [`far_goal_on`]'s node and request: the node at x = 1 - 100000.37 (the goal at 1), y 1.5.
fn far_goal_setup(e: &mut Engine, w: &World, t: u32) {
    point_at(e, w.node + 0x10, [0xc7c3_4faf, 0x3fc0_0000, ONE]);
    e.mem.set_u16(w.node + 0xc, 1);
    let request = e.mem.u32(w.search + 0x2058);
    e.mem.set_u32(request + 0x68, t);
    e.mem.set_u32(request + 0x74, t);
}

#[test]
fn is_goal_game_size() {
    // The squared distance is about 1e10 (0x50150341). With t = 200000.75 the limit t * (t * 0.25) is
    // above it on both words (the goal); with t = 2 * 100000.37 rounded down, the limit rounds onto it
    // on the main thread (not below: no goal), and is not above it on the others either. Under the
    // other threads' word against the translation, under the main thread's by hand.
    for t in [0x4843_5030u32, 0x4843_502f] {
        for base in ROUNDING_BY_THREAD {
            Diff::new(entry!(0x006a_79c0, search::is_goal(Ptr<_>, Ptr) -> bool))
                .common()
                .by(base)
                .plain(0x006a_79c0)
                .inputs(&FIXED)
                .setup(move |e, _| {
                    let w = world(e);
                    far_goal_setup(e, &w, t);
                    vec![w.search, w.node]
                })
                .run()
                .assert_same();
        }
    }
    assert!(far_goal_on(MAIN_THREAD, 0x4843_5030));
    assert!(!far_goal_on(MAIN_THREAD, 0x4843_502f));
}

#[test]
fn crossed_edge_rounding_main_thread() {
    // [`crossed_edge_rounding`]'s segment under the main thread's word, run directly: the crossed edge's
    // translation computes its side tests in doubles there too ([`MAIN_WORD_DIFFERS`]: one rounding
    // where the exe's FSUB/FMULP/FSUBP at 00698409..00698440 round each step to 24 bits), so the
    // typed version is checked against the exe's arithmetic worked out by hand: the second edge (1),
    // where the translation's doubles say none.
    let mut e = Engine::new_untyped_for_test();
    let w = world(&mut e);
    let a = point(&mut e, [0x4115_90a8, 0xc09c_14de, 0]);
    let b = point(&mut e, [0x412b_cd2c, 0x40b0_8574, 0]);
    engine_core::units::crt::set_x87_control_word(&mut e, MAIN_THREAD);
    let edge = navmesh::crossed_edge(&mut e, Ptr::new(w.mesh), 0, -1, Ptr::new(a), Ptr::new(b));
    engine_core::units::crt::set_x87_control_word(&mut e, OTHER_THREADS);
    assert_eq!(edge, 1);
}

#[test]
fn member_b4() {
    Diff::new(entry!(0x006a_b360, point::member_b4(Ptr) -> Ptr))
        .family(&pathing::PATHING)
        .inputs(&[Input::Word])
        .run()
        .assert_same();
}

#[test]
fn copy_member_point() {
    Diff::new(entry!(
        0x006a_b380,
        point::copy_member_point(Ptr, Ptr<_>) -> Ptr<_>
    ))
    .family(&pathing::PATHING)
    // Disjoint, self-copy, and partial overlaps in both directions.
    .inputs(&[Input::Of(&[0x10, 0x3c, 0x38, 0x40])])
    .setup(|e, case| {
        let object = e.mem.alloc(0x50);
        point_at(e, object + 0x3c, [0x8000_0000, 0x7f80_0001, 0xdead_beef]);
        vec![object, object + case.word(0)]
    })
    .run()
    .assert_same();
}

// ---- The avoid nodes ----

/// An avoid node at `n`: the start point, the segment's end, the radius, the cost and the kind.
fn avoid_node_at(
    e: &mut Engine,
    n: u32,
    start: [u32; 3],
    end: [u32; 3],
    radius: u32,
    cost: u32,
    kind: u32,
) {
    point_at(e, n, start);
    point_at(e, n + 0xc, end);
    e.mem.set_u32(n + 0x18, radius);
    e.mem.set_u32(n + 0x1c, cost);
    e.mem.set_u32(n + 0x20, kind);
}

/// The exe's `FLT_MAX` the avoid node's cost reads, at `0106ccd0`.
fn avoid_node_constants(e: &mut Engine) {
    e.map(0x0106_c000, 0x1000);
    e.mem.set_u32(0x0106_ccd0, 0x7f7f_ffff);
}

#[test]
fn avoid_node_cost_for_point() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006d_c780,
            avoid_node::cost_for_point(Ptr, Ptr) -> f32
        ))
        .common()
        .by(base)
        .plain(0x006d_c780)
        .inputs(&inputs(&[
            &[Input::Of(&[0, 1, 2, 3, 0xffff_ffff])],
            &P3,
            &P3,
            &P3,
            &[Input::F32Swept(FOUR)],
            &[Input::F32Swept(EIGHT)],
        ]))
        .max_cases(256)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            stand_ins(e);
            avoid_node_constants(e);
            let p = case_point(e, case, 1);
            let node = e.mem.alloc(0x24);
            avoid_node_at(
                e,
                node,
                [bits(case, 4), bits(case, 5), bits(case, 6)],
                [bits(case, 7), bits(case, 8), bits(case, 9)],
                bits(case, 10),
                bits(case, 11),
                case.word(0),
            );
            vec![node, p]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn avoid_node_array_cost_for_point() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006d_c990,
            avoid_node::array_cost_for_point(Ptr, Ptr) -> f32
        ))
        .common()
        .by(base)
        .plain(0x006d_c990)
        .inputs(&inputs(&[&P3, &[Input::Of(&[0, 1, 2, 3])]]))
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            stand_ins(e);
            avoid_node_constants(e);
            let p = case_point(e, case, 0);
            // The array's elements are the nodes themselves (0x24 bytes each, the buffer at +4).
            let data = e.mem.alloc(0x24 * 3);
            avoid_node_at(e, data, [0, 0, 0], [TEN, 0, 0], FOUR, EIGHT, 0);
            avoid_node_at(e, data + 0x24, [0, 0, 0], [TEN, 0, 0], FOUR, EIGHT, 1);
            avoid_node_at(e, data + 0x48, [0, 0, 0], [TEN, 0, 0], FOUR, EIGHT, 2);
            let a = array(e, data, case.word(3), 3);
            vec![a, p]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn avoid_node_boundary_cost() {
    // Endpoints, before and beyond the segment, on the radius, a degenerate segment,
    // unordered comparisons and a projection whose intermediate values require rounding.
    let cases: &[(u32, f32, f32, f32)] = &[
        (0, 4.0, 0.0, 0.0),
        (2, 4.0, 1.0, 2.0),
        (3, 4.0, 1.0, 1.0),
        (1, 4.0, -1.0, 1.0),
        (1, 4.0, 5.0, 1.0),
        (1, 4.0, 0.0, 1.0),
        (1, 4.0, 4.0, 1.0),
        (1, 4.0, 2.0, 4.0),
        (1, 0.0, 0.0, 0.0),
        (1, 4.0, f32::NAN, 1.0),
        (1, 3.71, 2.07, 1.439),
        (1, 1.0e18, 1.0e18, 0.0),
    ];
    for &(kind, end, x, y) in cases {
        Diff::new(entry!(0x006d_c780, avoid_node::cost_for_point(Ptr, Ptr) -> f32))
            .family(&pathing::PATHING)
            .family(&leaf::LEAVES)
            .setup(move |e, _| {
                stand_ins(e);
                avoid_node_constants(e);
                let node = e.mem.alloc(0x24);
                avoid_node_at(
                    e,
                    node,
                    [0; 3],
                    [end.to_bits(), 0, 0],
                    FOUR,
                    7.319_f32.to_bits(),
                    kind,
                );
                let p = point(e, [x.to_bits(), y.to_bits(), 0]);
                vec![node, p]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn avoid_array_cost_rounding() {
    Diff::new(entry!(
        0x006d_c990,
        avoid_node::array_cost_for_point(Ptr, Ptr) -> f32
    ))
    .family(&pathing::PATHING)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        stand_ins(e);
        avoid_node_constants(e);
        let nodes = e.mem.alloc(4 * 0x24);
        for (i, cost) in (0..4).zip([16_777_216.0_f32, 1.0, -16_777_216.0, 3.5]) {
            avoid_node_at(e, nodes + i * 0x24, [0; 3], [0; 3], FOUR, cost.to_bits(), 0);
        }
        let header = array(e, nodes, case.word(0), 4);
        vec![header, point(e, [0; 3])]
    })
    .run()
    .assert_same();
}

// ---- The LOS search's small functions ----

#[test]
fn los_flag_byte() {
    Diff::new(entry!(0x006a_abf0, los::flag_byte(Ptr) -> u8))
        .family(&pathing::PATHING)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let this = e.mem.alloc(0x40);
            e.mem.set_u8(this + 0x39, case.word(0) as u8);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn los_location_position() {
    Diff::new(entry!(0x006a_abd0, los::location_position(Ptr, Ptr) -> Ptr))
        .family(&pathing::PATHING)
        .inputs(&[Input::Word, Input::Word, Input::Word])
        .setup(|e, case| {
            // The location's position into `out`: three words copied.
            e.register(0x005c_3420, |e, a| {
                for i in 0..3u32 {
                    let w = e.mem.u32(a[0] + 4 * i);
                    e.mem.set_u32(a[1] + 4 * i, w);
                }
                a[1].into_ret()
            });
            let this = e.mem.alloc(0x40);
            point_at(e, this + 0x1c, [case.word(0), case.word(1), case.word(2)]);
            let out = e.mem.alloc(0x10);
            vec![this, out]
        })
        .run()
        .assert_same();
}

#[test]
fn los_copy_member_c8() {
    Diff::new(entry!(0x006a_b150, los::copy_member_c8(Ptr, Ptr) -> Ptr))
        .family(&pathing::PATHING)
        // Disjoint, self-copy, and partial overlaps in both directions.
        .inputs(&[Input::Of(&[0, 0xc4, 0xc8, 0xcc])])
        .setup(|e, case| {
            let object = e.mem.alloc(0xe0);
            point_at(e, object + 0xc8, [0x8000_0000, 0x7f80_0001, 0xdead_beef]);
            vec![object, object + case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn los_score() {
    Diff::new(entry!(0x006a_b3b0, los::los_score(Ptr, u32, u32) -> u8))
        .family(&pathing::PATHING)
        .inputs(&[
            Input::Of(&[7, 8, 0xdead]),
            Input::Of(&[0, 1, 5, 0x1_0003, 0xffff]),
            Input::Word,
            Input::Word,
        ])
        .setup(|e, case| {
            // The map lookup: found unless the key is 0xdead; the value is the word at map+0x34.
            e.register(0x0085_3130, |e, a| {
                if a[1] == 0xdead {
                    return Ret::default();
                }
                let base = e.mem.u32(a[0] + 0x34);
                e.mem.set_u32(a[2], base);
                1u32.into_ret()
            });
            let this = e.mem.alloc(0x40);
            let buffer = e.mem.alloc(0x40);
            for i in 0..0x40u32 {
                e.mem.set_u8(buffer + i, case.word(2).wrapping_add(i) as u8);
            }
            e.mem.set_u32(this + 0x18, buffer);
            e.mem.set_u32(this + 0x2c, 0x20);
            e.mem.set_u32(this + 0x3c, case.word(3) & 3);
            vec![this, case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

// ---- The safe straight-line request ----

/// A safe straight-line request: 0xbc bytes, the target at +0xb8.
fn safe_straight_line(e: &mut Engine, target: u32) -> u32 {
    let this = e.mem.alloc(0xbc);
    e.mem.set_u32(this + 0xb8, target);
    this
}

#[test]
fn ssl_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x006e_5fd0,
        request::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&pathing::PATHING)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        e.register(0x00aa_1460, |_, _| Ret::default());
        e.register(0x00fd_f1c4, |_, _| Ret::default());
        vec![safe_straight_line(e, 0x1234), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn ssl_new() {
    Diff::new(entry!(0x006e_5fa0, request::new(Ptr<_>) -> Ptr<_>))
        .family(&pathing::PATHING)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            e.register(0x006e_3f30, |_, _| Ret::default());
            // A dirty target: the constructor clears it.
            vec![safe_straight_line(e, case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn ssl_copy_new() {
    Diff::new(entry!(
        0x006e_6010,
        request::copy_new(Ptr<_>, Ptr) -> Ptr<_>
    ))
    .family(&pathing::PATHING)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        e.register(0x006e_3fb0, |_, _| Ret::default());
        e.register(0x0040_36b0, |e, a| e.mem.u32(a[0] + 0xb8).into_ret());
        let other = safe_straight_line(e, case.word(0));
        vec![safe_straight_line(e, 0), other]
    })
    .run()
    .assert_same();
}

#[test]
fn ssl_copy_to() {
    Diff::new(entry!(0x006e_6080, request::copy_to(Ptr<_>, Ptr)))
        .family(&pathing::PATHING)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            e.register(0x006e_2750, |_, _| Ret::default());
            vec![
                safe_straight_line(e, case.word(0)),
                safe_straight_line(e, 0),
            ]
        })
        .run()
        .assert_same();
}

#[test]
fn ssl_set_target() {
    Diff::new(entry!(0x006e_60c0, request::set_target(Ptr<_>, u32)))
        .family(&pathing::PATHING)
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, case| vec![safe_straight_line(e, case.word(0)), case.word(1)])
        .run()
        .assert_same();
}

#[test]
fn ssl_save_game() {
    Diff::new(entry!(0x006e_60e0, request::save_game(Ptr<_>, u32)))
        .family(&pathing::PATHING)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            e.register(0x006e_5f00, |_, _| Ret::default());
            e.register(0x0086_5df0, |_, _| Ret::default());
            let buffer = e.mem.alloc(0x10);
            vec![safe_straight_line(e, case.word(0)), buffer]
        })
        .run()
        .assert_same();
}

#[test]
fn ssl_load_game() {
    Diff::new(entry!(0x006e_6110, request::load_game(Ptr<_>, u32)))
        .family(&pathing::PATHING)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            e.register(0x006e_5f50, |_, _| Ret::default());
            // The form id read from the buffer's second word.
            e.register(0x0086_48e0, |e, a| {
                e.mem.set_u32(a[1], e.mem.u32(a[0] + 4));
                Ret::default()
            });
            let buffer = e.mem.alloc(0x10);
            e.mem.set_u32(buffer + 4, case.word(0));
            vec![safe_straight_line(e, 0), buffer]
        })
        .run()
        .assert_same();
}

#[test]
fn ssl_init_load_game() {
    Diff::new(entry!(0x006e_6140, request::init_load_game(Ptr<_>, u32)))
        .family(&pathing::PATHING)
        .inputs(&[Input::Of(&[0, 0x1234, 0xffff_ffff]), Input::Word])
        .setup(|e, case| {
            let form = e.mem.alloc(0x40);
            e.register_double(0x0048_39c0, move |_, _| form.into_ret());
            e.register(0x00ec_43fb, |_, a| a[0].into_ret());
            vec![safe_straight_line(e, case.word(0)), case.word(1)]
        })
        .run()
        .assert_same();
}

// ---- The LOS request ----

/// A `PathingRequestLOS`: 0xd8 bytes, the ignore array headered at +0xb4 (data, size, capacity).
fn los_request(e: &mut Engine, data: u32, size: u32) -> u32 {
    let t = e.mem.alloc(0xd8);
    let vt = vtable(e);
    e.mem.set_u32(t + 0xb4, vt);
    e.mem.set_u32(t + 0xb8, data);
    e.mem.set_u32(t + 0xbc, size);
    e.mem.set_u32(t + 0xc0, 4);
    t
}

/// The LOS request's foreign callees, stubbed; `00979260` reads the search radius and
/// `01013d84` holds the constructor's ignore radius (500.0).
fn los_request_stubs(e: &mut Engine) {
    for a in [
        0x006e_2420,
        0x006e_26a0,
        0x006e_2620,
        0x006e_2750,
        0x006e_3230,
        0x006e_34f0,
        0x0063_3c90,
        0x0055_9a40,
        0x0045_cec0,
        0x006e_5cc0,
        0x0049_f1c0,
        0x0049_f1f0,
        0x0069_cfe0,
        0x0069_cea0,
        0x0086_5e50,
        0x0086_5f60,
        0x0086_4980,
        0x0086_4a60,
        0x00aa_1460,
    ] {
        e.register(a, |_, _| Ret::default());
    }
    // `00979260(request)`: `fSearchCenterRadius` (+0xD4), in ST0.
    e.register(0x0097_9260, |e, a| ret_f(f64::from(e.mem.f32(a[0] + 0xd4))));
    // `00864a60(buffer)`: the count, from the buffer's first word.
    e.register(0x0086_4a60, |e, a| e.mem.u32(a[0]).into_ret());
    e.map(0x0101_3000, 0x1000);
    e.mem.set_u32(0x0101_3d84, 500.0f32.to_bits());
}

#[test]
fn los_request_new() {
    Diff::new(entry!(0x006e_57e0, los_request::new(Ptr<_>) -> Ptr<_>))
        .family(&pathing::PATHING)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            los_request_stubs(e);
            let t = los_request(e, 0, 0);
            // A dirty ignore radius: the constructor overwrites it.
            e.mem.set_u32(t + 0xc4, case.word(0));
            vec![t]
        })
        .run()
        .assert_same();
}

#[test]
fn los_request_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x006e_5890,
        los_request::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&pathing::PATHING)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        los_request_stubs(e);
        vec![los_request(e, 0, 0), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn los_request_destructor() {
    Diff::new(entry!(0x006e_58d0, los_request::destructor(Ptr<_>)))
        .family(&pathing::PATHING)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            los_request_stubs(e);
            vec![los_request(e, 0, 0)]
        })
        .run()
        .assert_same();
}

#[test]
fn los_request_copy_new() {
    Diff::new(entry!(
        0x006e_5940,
        los_request::copy_new(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .family(&pathing::PATHING)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word, Input::Word, Input::Word, Input::Word])
    .setup(|e, case| {
        los_request_stubs(e);
        let source = los_request(e, 0, 0);
        e.mem.set_u32(source + 0xc4, case.word(0));
        e.mem.set_u32(source + 0xd4, case.word(1));
        point_at(e, source + 0xc8, [case.word(2), case.word(3), ONE]);
        vec![los_request(e, 0, 0), source]
    })
    .run()
    .assert_same();
}

#[test]
fn los_request_set_search_center() {
    Diff::new(entry!(
        0x006e_5a40,
        los_request::set_search_center(Ptr<_>, u32, u32, u32, f32)
    ))
    .family(&pathing::PATHING)
    .family(&leaf::LEAVES)
    .inputs(&[
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Word,
        Input::F32,
    ])
    .setup(|e, case| {
        los_request_stubs(e);
        let t = los_request(e, 0, 0);
        let mut words = vec![t];
        words.extend(case.words()[..4].iter().copied());
        words.extend(case.words()[4..].iter().copied());
        words
    })
    .run()
    .assert_same();
}

#[test]
fn los_request_copy_to() {
    Diff::new(entry!(0x006e_5a80, los_request::copy_to(Ptr<_>, Ptr<_>)))
        .family(&pathing::PATHING)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word, Input::Word, Input::Word, Input::Word])
        .setup(|e, case| {
            los_request_stubs(e);
            let this = los_request(e, 0, 0);
            e.mem.set_u32(this + 0xc4, case.word(0));
            e.mem.set_u32(this + 0xd4, case.word(1));
            point_at(e, this + 0xc8, [case.word(2), case.word(3), ONE]);
            vec![this, los_request(e, 0, 0)]
        })
        .run()
        .assert_same();
}

#[test]
fn los_request_save_game() {
    Diff::new(entry!(0x006e_5b20, los_request::save_game(Ptr<_>, Ptr)))
        .family(&pathing::PATHING)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            los_request_stubs(e);
            let data = e.mem.alloc(0xc * 3);
            let this = los_request(e, data, case.word(0));
            let buffer = e.mem.alloc(0x40);
            vec![this, buffer]
        })
        .run()
        .assert_same();
}

#[test]
fn los_request_load_game() {
    Diff::new(entry!(0x006e_5c00, los_request::load_game(Ptr<_>, Ptr)))
        .family(&pathing::PATHING)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            los_request_stubs(e);
            let data = e.mem.alloc(0xc * 3);
            let this = los_request(e, data, 0);
            let buffer = e.mem.alloc(0x40);
            e.mem.set_u32(buffer, case.word(0));
            vec![this, buffer]
        })
        .run()
        .assert_same();
}

// ---- The cover request's destructor and setters ----

/// A `PathingRequestCover`: 0xec bytes.
fn cover_request(e: &mut Engine) -> u32 {
    e.mem.alloc(0xec)
}

#[test]
fn cover_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x006e_41e0,
        cover_request::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&pathing::PATHING)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        e.register(0x00aa_1460, |_, _| Ret::default());
        e.register(0x00fd_f1c4, |_, _| Ret::default());
        vec![cover_request(e), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn cover_set_max_cover_distance() {
    Diff::new(entry!(
        0x006e_4320,
        cover_request::set_max_cover_distance(Ptr<_>, f32)
    ))
    .family(&pathing::PATHING)
    .allow_nan_payloads()
    .inputs(&[Input::F32])
    .setup(|e, case| {
        let t = cover_request(e);
        e.mem.set_u32(t + 0xbc, 0xdead_beef);
        vec![t, case.words()[0]]
    })
    .run()
    .assert_same();
}

#[test]
fn cover_set_max_height_change() {
    Diff::new(entry!(
        0x006e_4340,
        cover_request::set_max_height_change(Ptr<_>, f32)
    ))
    .family(&pathing::PATHING)
    .allow_nan_payloads()
    .inputs(&[Input::F32])
    .setup(|e, case| {
        let t = cover_request(e);
        e.mem.set_u32(t + 0xc4, 0xdead_beef);
        vec![t, case.words()[0]]
    })
    .run()
    .assert_same();
}

#[test]
fn cover_set_find_both_sides() {
    Diff::new(entry!(
        0x006e_4360,
        cover_request::set_find_both_sides(Ptr<_>, u8)
    ))
    .family(&pathing::PATHING)
    .inputs(&[Input::Of(&[0, 1, 0x80, 0xff])])
    .setup(|e, case| {
        let t = cover_request(e);
        e.mem.set_u8(t + 0xcd, 0xa5);
        vec![t, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn cover_set_find_behind_target() {
    Diff::new(entry!(
        0x006e_4380,
        cover_request::set_find_behind_target(Ptr<_>, u8)
    ))
    .family(&pathing::PATHING)
    .inputs(&[Input::Of(&[0, 1, 0x80, 0xff])])
    .setup(|e, case| {
        let t = cover_request(e);
        e.mem.set_u8(t + 0xce, 0xa5);
        vec![t, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn cover_set_sort_farthest_first() {
    Diff::new(entry!(
        0x006e_43a0,
        cover_request::set_sort_farthest_first(Ptr<_>, u8)
    ))
    .family(&pathing::PATHING)
    .inputs(&[Input::Of(&[0, 1, 0x80, 0xff])])
    .setup(|e, case| {
        let t = cover_request(e);
        e.mem.set_u8(t + 0xcf, 0xa5);
        vec![t, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn cover_set_sort_distance_from_target() {
    Diff::new(entry!(
        0x006e_43c0,
        cover_request::set_sort_distance_from_target(Ptr<_>, u8)
    ))
    .family(&pathing::PATHING)
    .inputs(&[Input::Of(&[0, 1, 0x80, 0xff])])
    .setup(|e, case| {
        let t = cover_request(e);
        e.mem.set_u8(t + 0xd0, 0xa5);
        vec![t, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn cover_set_hide_cover() {
    Diff::new(entry!(
        0x006e_43e0,
        cover_request::set_hide_cover(Ptr<_>, u8)
    ))
    .family(&pathing::PATHING)
    .inputs(&[Input::Of(&[0, 1, 0x80, 0xff])])
    .setup(|e, case| {
        let t = cover_request(e);
        e.mem.set_u8(t + 0xd1, 0xa5);
        vec![t, case.word(0)]
    })
    .run()
    .assert_same();
}
#[test]
fn cover_set_projection_vector() {
    Diff::new(entry!(
        0x006e_4400,
        cover_request::set_projection_vector(Ptr<_>, u32)
    ))
    .family(&pathing::PATHING)
    .inputs(&[Input::Word, Input::Word, Input::Word])
    .setup(|e, case| {
        let vector = e.mem.alloc(0xc);
        point_at(e, vector, [case.word(0), case.word(1), case.word(2)]);
        let t = cover_request(e);
        point_at(e, t + 0xd4, [0xdead_beef, 0xdead_beef, 0xdead_beef]);
        vec![t, vector]
    })
    .run()
    .assert_same();
}

// ---- The max-cost search ----

#[test]
fn max_cost_dtor_body() {
    Diff::new(entry!(0x006a_b480, max_cost::dtor_body(Ptr)))
        .common()
        .plain(0x006a_b480)
        .inputs(&[Input::Of(&[0, 0x0106_b650, 0xdead_beef])])
        .setup(|e, case| {
            stand_ins(e);
            // The `NavMeshSearch` base constructor, logged.
            e.register(0x006a_6b00, |e, a| {
                log(e, 0x6b00, a[0]);
                ret(a[0])
            });
            let this = e.mem.alloc(0x2100);
            e.mem.set_u32(this, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn max_cost_simple_array_dtor() {
    Diff::new(entry!(0x006a_bc30, max_cost::simple_array_dtor(Ptr)))
        .common()
        .plain(0x006a_bc30)
        .inputs(&[Input::Of(&[0, 0x0106_abe4, 0xdead_beef])])
        .setup(|e, case| {
            stand_ins(e);
            // The array's release, logged with both words.
            e.register(0x0084_54f0, |e, a| {
                log(e, 0x54f0, a[0]);
                log(e, 0x54f1, a[1]);
                ret(0)
            });
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn max_cost_scrap_array_dtor() {
    Diff::new(entry!(0x006a_bc50, max_cost::scrap_array_dtor(Ptr)))
        .common()
        .plain(0x006a_bc50)
        .inputs(&[Input::Of(&[0, 0x0106_b1e0, 0xdead_beef])])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x0084_54f0, |e, a| {
                log(e, 0x54f0, a[0]);
                log(e, 0x54f1, a[1]);
                ret(0)
            });
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn max_cost_scalar_deleting_dtor() {
    Diff::new(entry!(
        0x006a_b450,
        max_cost::scalar_deleting_dtor(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006a_b450)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x006a_6b00, |e, a| {
            log(e, 0x6b00, a[0]);
            ret(a[0])
        });
        // `operator delete`, logged.
        e.register(0x0040_1030, |e, a| {
            log(e, 0x1030, a[0]);
            ret(0)
        });
        let this = e.mem.alloc(0x2100);
        e.mem.set_u32(this, case.word(0));
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn max_cost_is_goal_node() {
    Diff::new(entry!(0x006a_bb60, max_cost::is_goal_node(Ptr, Ptr) -> bool))
        .common()
        .plain(0x006a_bb60)
        .inputs(&inputs(&[
            &[Input::Of(&[0, 1, 0xff])],
            &[Input::Word],
            &[Input::Of(&[0, 2, 0xffff])],
        ]))
        .setup(|e, case| {
            stand_ins(e);
            // No request (zeroed): the nested `NavMeshSearch::IsGoalNode` (`006a79c0`, a family
            // member, run for real) compares the node's mesh and triangle with the zeroed goal.
            let this = e.mem.alloc(0x2100);
            e.mem.set_u8(this + 0x20a8, case.word(0) as u8);
            let node = e.mem.alloc(0x20);
            e.mem.set_u32(node + 8, case.word(1));
            e.mem.set_u16(node + 0xc, case.word(2) as u16);
            vec![this, node]
        })
        .run()
        .assert_same();
}

#[test]
fn max_cost_best_node_so_far() {
    Diff::new(entry!(0x006a_bb90, max_cost::best_node_so_far(Ptr) -> u32))
        .common()
        .plain(0x006a_bb90)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            let this = e.mem.alloc(0x2100);
            e.mem.set_u32(this + 0x2048, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

// ---- The LOS map's folded NiTMap ----

/// The map callees as logged stand-ins: the bucket-table allocation and clear, removing every
/// item, freeing the table, and `operator delete`.
fn map_stubs(e: &mut Engine) {
    e.register(0x00aa_1070, |e, a| {
        log(e, 0x1070, a[0]);
        ret(e.mem.alloc(a[0].max(4)))
    });
    e.register(0x0040_3d30, |e, a| {
        log(e, 0x3d30, a[0]);
        log(e, 0x3d31, a[1]);
        log(e, 0x3d32, a[2]);
        ret(0)
    });
    e.register(0x0043_8af0, |e, a| {
        log(e, 0x8af0, a[0]);
        ret(0)
    });
    e.register(0x00aa_10f0, |e, a| {
        log(e, 0x10f0, a[0]);
        ret(0)
    });
    e.register(0x0040_1030, |e, a| {
        log(e, 0x1030, a[0]);
        ret(0)
    });
}

#[test]
fn los_map_construct_base() {
    Diff::new(entry!(0x006e_20e0, los_map::construct_base(Ptr, u32) -> Ptr))
        .common()
        .plain(0x006e_20e0)
        .inputs(&[
            Input::Of(&[0, 0x0106_cf68, 0xdead_beef]),
            Input::Of(&[0, 1, 3, 0x40]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            map_stubs(e);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this, case.word(0));
            vec![this, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn los_map_construct() {
    Diff::new(entry!(0x006e_2080, los_map::construct(Ptr, u32) -> Ptr))
        .common()
        .plain(0x006e_2080)
        .inputs(&[
            Input::Of(&[0, 0x0106_cf88, 0xdead_beef]),
            Input::Of(&[0, 1, 3, 0x40]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            map_stubs(e);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this, case.word(0));
            vec![this, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn los_map_ni_t_map_dtor() {
    Diff::new(entry!(0x006e_2150, los_map::ni_t_map_dtor(Ptr)))
        .common()
        .plain(0x006e_2150)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            map_stubs(e);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this, case.word(0));
            e.mem.set_u32(this + 8, case.word(0).wrapping_mul(2));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn los_map_ni_t_map_base_dtor() {
    Diff::new(entry!(0x006e_21b0, los_map::ni_t_map_base_dtor(Ptr)))
        .common()
        .plain(0x006e_21b0)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            map_stubs(e);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this, case.word(0));
            e.mem.set_u32(this + 8, case.word(0).wrapping_mul(2));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn los_map_ni_t_map_scalar_deleting_dtor() {
    Diff::new(entry!(
        0x006e_20b0,
        los_map::ni_t_map_scalar_deleting_dtor(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006e_20b0)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        map_stubs(e);
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this, case.word(0));
        e.mem.set_u32(this + 8, case.word(0).wrapping_mul(2));
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn los_map_ni_t_map_base_scalar_deleting_dtor() {
    Diff::new(entry!(
        0x006e_21e0,
        los_map::ni_t_map_base_scalar_deleting_dtor(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006e_21e0)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        map_stubs(e);
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this, case.word(0));
        e.mem.set_u32(this + 8, case.word(0).wrapping_mul(2));
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn los_map_min_byte() {
    Diff::new(entry!(0x006e_1f80, los_map::min_byte(i8, i8) -> i8))
        .common()
        .plain(0x006e_1f80)
        .inputs(&[
            Input::Of(&[0, 1, 0x7f, 0x80, 0xff, 0x81]),
            Input::Of(&[0, 1, 0x7f, 0x80, 0xff, 0x81]),
        ])
        .run()
        .assert_same();
}

#[test]
fn los_map_max_byte() {
    Diff::new(entry!(0x006e_1fb0, los_map::max_byte(i8, i8) -> i8))
        .common()
        .plain(0x006e_1fb0)
        .inputs(&[
            Input::Of(&[0, 1, 0x7f, 0x80, 0xff, 0x81]),
            Input::Of(&[0, 1, 0x7f, 0x80, 0xff, 0x81]),
        ])
        .run()
        .assert_same();
}

#[test]
fn los_map_children_set_size() {
    Diff::new(entry!(0x006e_1fe0, los_map::children_set_size(Ptr, u32)))
        .common()
        .plain(0x006e_1fe0)
        .inputs(&[Input::Of(&[0, 1, 0xa, 0xffffffff])])
        .setup(|e, case| {
            stand_ins(e);
            // The children array's sizing, logged with both words.
            e.register(0x0060_bef0, |e, a| {
                log(e, 0xbef0, a[0]);
                log(e, 0xbef1, a[1]);
                ret(0)
            });
            let node = e.mem.alloc(0xa0);
            vec![node, case.word(0)]
        })
        .run()
        .assert_same();
}

// ---- The LOS grid map's table and arrays ----

/// The grid callees as logged stand-ins: the element-offset target, the bucket-table allocation
/// and clear, removing every item, freeing the table, `operator delete`, the array release, and
/// the char array's init.
fn grid_stubs(e: &mut Engine) {
    e.register(0x006a_62f0, |e, a| {
        log(e, 0x62f0, a[0]);
        log(e, 0x62f1, a[1]);
        ret(e.mem.u32(a[0] + 4).wrapping_add(a[1]))
    });
    e.register(0x00aa_1070, |e, a| {
        log(e, 0x1070, a[0]);
        ret(e.mem.alloc(a[0].max(4)))
    });
    e.register(0x0040_3d30, |e, a| {
        log(e, 0x3d30, a[0]);
        log(e, 0x3d31, a[1]);
        log(e, 0x3d32, a[2]);
        ret(0)
    });
    e.register(0x0043_8af0, |e, a| {
        log(e, 0x8af0, a[0]);
        ret(0)
    });
    e.register(0x00aa_10f0, |e, a| {
        log(e, 0x10f0, a[0]);
        ret(0)
    });
    e.register(0x0040_1030, |e, a| {
        log(e, 0x1030, a[0]);
        ret(0)
    });
    e.register(0x0084_54f0, |e, a| {
        log(e, 0x54f0, a[0]);
        log(e, 0x54f1, a[1]);
        ret(0)
    });
    e.register(0x0069_b940, |e, a| {
        log(e, 0xb940, a[0]);
        log(e, 0xb941, a[1]);
        log(e, 0xb942, a[2]);
        ret(a[0])
    });
}

#[test]
fn los_grid_element_at() {
    Diff::new(entry!(0x006e_0ed0, los_grid::element_at(Ptr, u32) -> Ptr))
        .common()
        .plain(0x006e_0ed0)
        .inputs(&[Input::Of(&[0, 1, 0x10]), Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            grid_stubs(e);
            let list = e.mem.alloc(0x10);
            e.mem.set_u32(list + 4, case.word(1));
            vec![list, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn los_grid_table_base_ctor() {
    Diff::new(entry!(0x006e_0f20, los_grid::table_base_ctor(Ptr, u32) -> Ptr))
        .common()
        .plain(0x006e_0f20)
        .inputs(&[
            Input::Of(&[0, 0x0106_ceb8, 0xdead_beef]),
            Input::Of(&[0, 1, 0x25, 0x40]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            grid_stubs(e);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this, case.word(0));
            vec![this, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn los_grid_table_ctor() {
    Diff::new(entry!(0x006e_0ea0, los_grid::table_ctor(Ptr, u32) -> Ptr))
        .common()
        .plain(0x006e_0ea0)
        .inputs(&[
            Input::Of(&[0, 0x0106_ced8, 0xdead_beef]),
            Input::Of(&[0, 1, 0x25, 0x40]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            grid_stubs(e);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this, case.word(0));
            vec![this, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn los_grid_table_dtor() {
    Diff::new(entry!(0x006e_0f90, los_grid::table_dtor(Ptr)))
        .common()
        .plain(0x006e_0f90)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            grid_stubs(e);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this, case.word(0));
            e.mem.set_u32(this + 8, case.word(0).wrapping_mul(2));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn los_grid_table_base_dtor() {
    Diff::new(entry!(0x006e_0ff0, los_grid::table_base_dtor(Ptr)))
        .common()
        .plain(0x006e_0ff0)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            grid_stubs(e);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this, case.word(0));
            e.mem.set_u32(this + 8, case.word(0).wrapping_mul(2));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn los_grid_table_scalar_deleting_dtor() {
    Diff::new(entry!(
        0x006e_0ef0,
        los_grid::table_scalar_deleting_dtor(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006e_0ef0)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        grid_stubs(e);
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this, case.word(0));
        e.mem.set_u32(this + 8, case.word(0).wrapping_mul(2));
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn los_grid_char_array_ctor() {
    Diff::new(entry!(0x006e_1070, los_grid::char_array_ctor(Ptr) -> Ptr))
        .common()
        .plain(0x006e_1070)
        .inputs(&[Input::Of(&[0, 0x0106_cef8, 0xdead_beef])])
        .setup(|e, case| {
            stand_ins(e);
            grid_stubs(e);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn los_grid_word_array_dtor() {
    Diff::new(entry!(0x006e_10a0, los_grid::word_array_dtor(Ptr)))
        .common()
        .plain(0x006e_10a0)
        .inputs(&[Input::Of(&[0, 0x0106_cef8, 0xdead_beef])])
        .setup(|e, case| {
            stand_ins(e);
            grid_stubs(e);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn los_grid_cell_array_dtor() {
    Diff::new(entry!(0x006e_1050, los_grid::cell_array_dtor(Ptr)))
        .common()
        .plain(0x006e_1050)
        .inputs(&[Input::Of(&[0, 0x0106_cf0c, 0xdead_beef])])
        .setup(|e, case| {
            stand_ins(e);
            grid_stubs(e);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

// ---- The obstacle task's tasklet data and operations array ----

/// The obstacle callees as logged stand-ins: the task base destructor, the portal-swaps and
/// holder destructors, `operator delete`, and the operations array's init and destroy-all.
fn obstacle_stubs(e: &mut Engine) {
    e.register(0x00b0_0ec0, |e, a| {
        log(e, 0x0ec0, a[0]);
        ret(0)
    });
    e.register(0x0069_94b0, |e, a| {
        log(e, 0x94b0, a[0]);
        ret(0)
    });
    e.register(0x0042_fa40, |e, a| {
        log(e, 0xfa40, a[0]);
        ret(0)
    });
    e.register(0x0040_1030, |e, a| {
        log(e, 0x1030, a[0]);
        ret(0)
    });
    // `006c8c70` (init) and `006c8a30` (destroy all) the translations reach plainly run for
    // real on both sides; they are not doubled here.
}

#[test]
fn obstacle_timer_byte() {
    Diff::new(entry!(0x006c_85c0, obstacle::timer_byte(u32) -> u32))
        .common()
        .plain(0x006c_85c0)
        .inputs(&[Input::Word])
        .run()
        .assert_same();
}

#[test]
fn obstacle_tasklet_vtable() {
    Diff::new(entry!(0x006c_78f0, obstacle::tasklet_vtable(Ptr)))
        .common()
        .plain(0x006c_78f0)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn obstacle_tasklet_data_scalar_deleting_dtor() {
    Diff::new(entry!(
        0x006c_7910,
        obstacle::tasklet_data_scalar_deleting_dtor(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006c_7910)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        obstacle_stubs(e);
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this, case.word(0));
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn obstacle_task_base_deleting_dtor() {
    Diff::new(entry!(
        0x006c_7940,
        obstacle::task_base_deleting_dtor(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006c_7940)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        obstacle_stubs(e);
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this, case.word(0));
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn obstacle_operations_array_ctor() {
    Diff::new(entry!(0x006c_87c0, obstacle::operations_array_ctor(Ptr) -> Ptr))
        .common()
        .plain(0x006c_87c0)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            obstacle_stubs(e);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn obstacle_operations_array_dtor() {
    Diff::new(entry!(0x006c_87f0, obstacle::operations_array_dtor(u32)))
        .common()
        .plain(0x006c_87f0)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            obstacle_stubs(e);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn obstacle_operations_array_scalar_deleting_dtor() {
    Diff::new(entry!(
        0x006c_89b0,
        obstacle::operations_array_scalar_deleting_dtor(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006c_89b0)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        obstacle_stubs(e);
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this, case.word(0));
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn obstacle_task_data_dtor() {
    Diff::new(entry!(0x006c_79a0, obstacle::obstacle_task_data_dtor(Ptr)))
        .common()
        .plain(0x006c_79a0)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            obstacle_stubs(e);
            let this = e.mem.alloc(0x40);
            e.mem.set_u32(this, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn obstacle_task_data_scalar_deleting_dtor() {
    Diff::new(entry!(
        0x006c_7970,
        obstacle::obstacle_task_data_scalar_deleting_dtor(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006c_7970)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        obstacle_stubs(e);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this, case.word(0));
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

// ---- The smoother's POV arrays and holder ----

/// The smoother callees as logged stand-ins: the array release, the buffer allocation, the link
/// array's init, and the interlocked reference count. (`006b3eb0`/`006b3f40` are family members
/// and run for real on both sides.)
fn smoother_stubs(e: &mut Engine) {
    e.register(0x0084_54f0, |e, a| {
        log(e, 0x54f0, a[0]);
        log(e, 0x54f1, a[1]);
        ret(0)
    });
    e.register(0x0040_1000, |e, a| {
        log(e, 0x1000, a[0]);
        ret(e.mem.alloc(a[0].max(4)))
    });
    e.register(0x006a_2130, |e, a| {
        log(e, 0x2130, a[0]);
        log(e, 0x2131, a[1]);
        log(e, 0x2132, a[2]);
        ret(a[0])
    });
    e.register(0x0040_f6e0, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], n);
        log(e, 0xf6e0, a[0]);
        ret(n)
    });
    e.register(0x0040_1970, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], n);
        log(e, 0x1970, a[0]);
        ret(n)
    });
}

#[test]
fn smoother_pov_array_ctor() {
    Diff::new(entry!(0x006b_3570, smoother_pov::pov_array_ctor(Ptr) -> Ptr))
        .common()
        .plain(0x006b_3570)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            smoother_stubs(e);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn smoother_pov_array_dtor() {
    Diff::new(entry!(0x006b_35a0, smoother_pov::pov_array_dtor(Ptr)))
        .common()
        .plain(0x006b_35a0)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            smoother_stubs(e);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn smoother_node_array_ctor() {
    Diff::new(entry!(0x006b_35c0, smoother_pov::node_array_ctor(Ptr) -> Ptr))
        .common()
        .plain(0x006b_35c0)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            smoother_stubs(e);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn smoother_node_array_dtor() {
    Diff::new(entry!(0x006b_35f0, smoother_pov::node_array_dtor(Ptr)))
        .common()
        .plain(0x006b_35f0)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            smoother_stubs(e);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn smoother_link_array_ctor() {
    Diff::new(entry!(0x006b_3610, smoother_pov::link_array_ctor(Ptr) -> Ptr))
        .common()
        .plain(0x006b_3610)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            smoother_stubs(e);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn smoother_link_array_dtor() {
    Diff::new(entry!(0x006b_3640, smoother_pov::link_array_dtor(Ptr)))
        .common()
        .plain(0x006b_3640)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            smoother_stubs(e);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn smoother_link_buffer_allocate() {
    Diff::new(entry!(
        0x006b_36b0,
        smoother_pov::link_buffer_allocate(Ptr, u32) -> u32
    ))
    .common()
    .plain(0x006b_36b0)
    .inputs(&[Input::Of(&[0, 1, 3, 0x100, 0x0400_0000])])
    .setup(|e, case| {
        stand_ins(e);
        smoother_stubs(e);
        let this = e.mem.alloc(0x10);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn smoother_edge_vert_buffer_allocate() {
    Diff::new(entry!(
        0x006b_3780,
        smoother_pov::edge_vert_buffer_allocate(Ptr, u32) -> u32
    ))
    .common()
    .plain(0x006b_3780)
    .inputs(&[Input::Of(&[0, 1, 3, 0x100, 0x0800_0000])])
    .setup(|e, case| {
        stand_ins(e);
        smoother_stubs(e);
        let this = e.mem.alloc(0x10);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn smoother_holder_new() {
    Diff::new(entry!(0x006b_37b0, smoother_pov::holder_new(Ptr, u32) -> Ptr))
        .common()
        .plain(0x006b_37b0)
        .inputs(&[Input::Word, Input::Of(&[0, 0x2000])])
        .setup(|e, case| {
            stand_ins(e);
            smoother_stubs(e);
            let held = e.mem.alloc(0x14);
            e.mem.set_u32(held + 0x10, case.word(0));
            let this = e.mem.alloc(0x10);
            vec![this, if case.word(1) == 0 { 0 } else { held }]
        })
        .run()
        .assert_same();
}

#[test]
fn smoother_holder_drop() {
    Diff::new(entry!(0x006b_37e0, smoother_pov::holder_drop(Ptr)))
        .common()
        .plain(0x006b_37e0)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            smoother_stubs(e);
            let held = e.mem.alloc(0x14);
            e.mem.set_u32(held + 0x10, case.word(0));
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this, held);
            vec![this]
        })
        .run()
        .assert_same();
}

// ---- The hide, LOS and flee searches' small members ----

#[test]
fn hide_ctor_body() {
    Diff::new(entry!(0x006a_9d60, search_variants::hide_ctor_body(Ptr)))
        .common()
        .plain(0x006a_9d60)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            // The `NavMeshSearch` base constructor, logged.
            e.register(0x006a_6b00, |e, a| {
                log(e, 0x6b00, a[0]);
                ret(a[0])
            });
            let this = e.mem.alloc(0x2100);
            e.mem.set_u32(this, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn hide_scalar_deleting_dtor() {
    Diff::new(entry!(
        0x006a_9d30,
        search_variants::hide_scalar_deleting_dtor(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006a_9d30)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x006a_6b00, |e, a| {
            log(e, 0x6b00, a[0]);
            ret(a[0])
        });
        e.register(0x0040_1030, |e, a| {
            log(e, 0x1030, a[0]);
            ret(0)
        });
        let this = e.mem.alloc(0x2100);
        e.mem.set_u32(this, case.word(0));
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn los_dtor_body() {
    Diff::new(entry!(0x006a_a710, search_variants::los_dtor_body(Ptr)))
        .common()
        .plain(0x006a_a710)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            // Releasing the held LOS map and the `AStarSearch` base, logged.
            e.register(0x0045_cec0, |e, a| {
                log(e, 0xcec0, a[0]);
                ret(0)
            });
            e.register(0x006a_7bc0, |e, a| {
                log(e, 0x7bc0, a[0]);
                ret(0)
            });
            let this = e.mem.alloc(0x2100);
            e.mem.set_u32(this, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn los_scalar_deleting_dtor() {
    Diff::new(entry!(
        0x006a_a6e0,
        search_variants::los_scalar_deleting_dtor(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006a_a6e0)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x0045_cec0, |e, a| {
            log(e, 0xcec0, a[0]);
            ret(0)
        });
        e.register(0x006a_7bc0, |e, a| {
            log(e, 0x7bc0, a[0]);
            ret(0)
        });
        e.register(0x0040_1030, |e, a| {
            log(e, 0x1030, a[0]);
            ret(0)
        });
        let this = e.mem.alloc(0x2100);
        e.mem.set_u32(this, case.word(0));
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn flee_allow_incomplete_path() {
    Diff::new(entry!(
        0x006a_9560,
        search_variants::allow_incomplete_path(Ptr) -> u8
    ))
    .common()
    .plain(0x006a_9560)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        let request = e.mem.alloc(0xa0);
        e.mem.set_u8(request + 0x9b, case.word(0) as u8);
        vec![request]
    })
    .run()
    .assert_same();
}

// ---- The POV search's small members ----

#[test]
fn pov_search_low_14() {
    Diff::new(entry!(0x0069_ef40, pov_search::low_14(Ptr) -> u32))
        .common()
        .plain(0x0069_ef40)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            let this = e.mem.alloc(4);
            e.mem.set_u16(this, case.word(0) as u16);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn pov_search_top_2() {
    Diff::new(entry!(0x0069_ef60, pov_search::top_2(Ptr) -> u32))
        .common()
        .plain(0x0069_ef60)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            let this = e.mem.alloc(4);
            e.mem.set_u16(this, case.word(0) as u16);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn pov_search_wrapping_add() {
    Diff::new(entry!(
        0x0069_f900,
        pov_search::wrapping_add(Ptr, u32, u32) -> u32
    ))
    .common()
    .plain(0x0069_f900)
    .inputs(&[Input::Word, Input::Word, Input::Word])
    .setup(|e, _| {
        stand_ins(e);
        vec![e.mem.alloc(4), 0, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn pov_search_element_24() {
    Diff::new(entry!(0x006a_1490, pov_search::element_24(Ptr, u32) -> u32))
        .common()
        .plain(0x006a_1490)
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this + 4, case.word(0));
            vec![this, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn pov_search_element_24_forward() {
    Diff::new(entry!(
        0x006a_1400,
        pov_search::element_24_forward(Ptr, u32) -> u32
    ))
    .common()
    .plain(0x006a_1400)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this + 4, case.word(0));
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn pov_search_first_triangle() {
    Diff::new(entry!(0x006a_1420, pov_search::first_triangle(Ptr) -> u32))
        .common()
        .plain(0x006a_1420)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this + 4, case.word(0));
            e.mem.set_u32(this + 8, 3);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn pov_search_scrap_init() {
    Diff::new(entry!(0x006a_1f70, pov_search::scrap_init(Ptr) -> Ptr))
        .common()
        .plain(0x006a_1f70)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            // `stand_ins` already logs the scrap-heap set-up (`00aa5410`).
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn pov_search_byte_span() {
    Diff::new(entry!(
        0x006a_28b0,
        pov_search::byte_span(Ptr, u32, u32) -> u32
    ))
    .common()
    .plain(0x006a_28b0)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 0x100])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x0042_f5d0, |e, a| {
            log(e, 0xf5d0, a[0]);
            log(e, 0xf5d1, a[1]);
            ret(e.mem.u32(a[0]).wrapping_add(a[1]))
        });
        let first = e.mem.alloc(4);
        e.mem.set_u32(first, case.word(0));
        vec![e.mem.alloc(4), first, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn pov_search_node_array_dtor() {
    Diff::new(entry!(0x006a_2580, pov_search::node_array_dtor(Ptr)))
        .common()
        .plain(0x006a_2580)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x0084_54f0, |e, a| {
                log(e, 0x54f0, a[0]);
                log(e, 0x54f1, a[1]);
                ret(0)
            });
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn pov_search_vert_handle_array_dtor() {
    Diff::new(entry!(0x006a_2900, pov_search::vert_handle_array_dtor(Ptr)))
        .common()
        .plain(0x006a_2900)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x0084_54f0, |e, a| {
                log(e, 0x54f0, a[0]);
                log(e, 0x54f1, a[1]);
                ret(0)
            });
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

// ---- The POV search's array destructor bodies ----

/// The POV array dtors' callees as logged stand-ins: the plain and nested array releases.
fn pov_array_stubs(e: &mut Engine) {
    e.register(0x0084_54f0, |e, a| {
        log(e, 0x54f0, a[0]);
        log(e, 0x54f1, a[1]);
        ret(0)
    });
    e.register(0x0049_faf0, |e, a| {
        log(e, 0xfaf0, a[0]);
        log(e, 0xfaf1, a[1]);
        ret(0)
    });
}

#[test]
fn pov_array_dtor() {
    Diff::new(entry!(0x006a_14e0, pov_arrays::pov_array_dtor(Ptr)))
        .common()
        .plain(0x006a_14e0)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            pov_array_stubs(e);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn pov_list_array_dtor() {
    Diff::new(entry!(0x006a_1700, pov_arrays::pov_list_array_dtor(Ptr)))
        .common()
        .plain(0x006a_1700)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            pov_array_stubs(e);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn pov_arrays_search_node_array_dtor() {
    Diff::new(entry!(0x006a_1890, pov_arrays::search_node_array_dtor(Ptr)))
        .common()
        .plain(0x006a_1890)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            pov_array_stubs(e);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn pov_search_link_array_dtor() {
    Diff::new(entry!(0x006a_18e0, pov_arrays::search_link_array_dtor(Ptr)))
        .common()
        .plain(0x006a_18e0)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            pov_array_stubs(e);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn pov_vert_handle_list_array_dtor() {
    Diff::new(entry!(
        0x006a_19e0,
        pov_arrays::vert_handle_list_array_dtor(Ptr)
    ))
    .common()
    .plain(0x006a_19e0)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        pov_array_stubs(e);
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this, case.word(0));
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn pov_remove_index_array_dtor() {
    Diff::new(entry!(
        0x006a_1a30,
        pov_arrays::remove_index_array_dtor(Ptr)
    ))
    .common()
    .plain(0x006a_1a30)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        pov_array_stubs(e);
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this, case.word(0));
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn pov_release_member() {
    Diff::new(entry!(0x0069_efd0, pov_arrays::release_member(Ptr)))
        .common()
        .plain(0x0069_efd0)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            stand_ins(e);
            // The member's scalar deleting destructor (vtable slot 0), logged.
            e.register(VT_FN, |e, a| {
                log(e, 0x1000, a[0]);
                ret(a[0])
            });
            let member = e.mem.alloc(4);
            let vt = vtable(e);
            e.mem.set_u32(member, vt);
            let this = e.mem.alloc(0x34);
            if case.word(0) != 0 {
                e.mem.set_u32(this + 0x30, member);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

// ---- The navmesh triangle's accessors ----

#[test]
fn triangle_has_cover_flags() {
    Diff::new(entry!(
        0x0069_0770,
        triangle::has_cover_flags(Ptr<_>) -> bool
    ))
    .common()
    .plain(0x0069_0770)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        let tri = e.mem.alloc(0x10);
        e.mem.set_u32(tri + 0xc, case.word(0));
        vec![tri]
    })
    .run()
    .assert_same();
}

#[test]
fn triangle_has_edge_info() {
    Diff::new(entry!(0x0069_0e10, triangle::has_edge_info(Ptr<_>) -> bool))
        .common()
        .plain(0x0069_0e10)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            let tri = e.mem.alloc(0x10);
            e.mem.set_u32(tri + 0xc, case.word(0));
            vec![tri]
        })
        .run()
        .assert_same();
}

#[test]
fn triangle_flag_0x400() {
    Diff::new(entry!(0x0069_0e70, triangle::flag_0x400(Ptr<_>) -> bool))
        .common()
        .plain(0x0069_0e70)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            let tri = e.mem.alloc(0x10);
            e.mem.set_u32(tri + 0xc, case.word(0));
            vec![tri]
        })
        .run()
        .assert_same();
}

#[test]
fn triangle_set_vertex() {
    Diff::new(entry!(0x0069_0df0, triangle::set_vertex(Ptr<_>, u32, u16)))
        .common()
        .plain(0x0069_0df0)
        .inputs(&[Input::Of(&[0, 1, 2, 0x20]), Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            let tri = e.mem.alloc(0x10);
            vec![tri, case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn triangle_clear_edge_info() {
    Diff::new(entry!(0x0069_0790, triangle::clear_edge_info(Ptr<_>, u32)))
        .common()
        .plain(0x0069_0790)
        .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 31, 32])])
        .setup(|e, case| {
            stand_ins(e);
            let tri = e.mem.alloc(0x10);
            e.mem.set_u32(tri + 0xc, case.word(0));
            e.mem.set_u16(tri + 6, 0x1234);
            vec![tri, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn triangle_clear_edge_info_to() {
    Diff::new(entry!(
        0x0069_07d0,
        triangle::clear_edge_info_to(Ptr<_>, u32, u16)
    ))
    .common()
    .plain(0x0069_07d0)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 31, 32]), Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        let tri = e.mem.alloc(0x10);
        e.mem.set_u32(tri + 0xc, case.word(0));
        vec![tri, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn triangle_set_edge_info() {
    Diff::new(entry!(
        0x0069_0e30,
        triangle::set_edge_info(Ptr<_>, u32, u16)
    ))
    .common()
    .plain(0x0069_0e30)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 31, 32]), Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        let tri = e.mem.alloc(0x10);
        e.mem.set_u32(tri + 0xc, case.word(0));
        vec![tri, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn navmesh_add_vertex() {
    Diff::new(entry!(
        0x0069_0fe0,
        triangle::add_vertex(Ptr<_>, Ptr) -> u32
    ))
    .common()
    .plain(0x0069_0fe0)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        // The vertex array's append, logged with both words.
        e.register(0x0069_1ab0, |e, a| {
            log(e, 0x1ab0, a[0]);
            log(e, 0x1ab1, a[1]);
            ret(7)
        });
        let mesh = e.mem.alloc(0x108);
        let vertices = e.mem.alloc(0x10);
        e.mem.set_u32(mesh + 0x28, vertices);
        let vertex = point(e, [case.word(0), ONE, TWO]);
        vec![mesh, vertex]
    })
    .run()
    .assert_same();
}

// ---- The navmesh utilities ----

#[test]
fn mesh_util_has_packed_edge_bits() {
    Diff::new(entry!(
        0x0069_57d0,
        mesh_util::has_packed_edge_bits(Ptr<_>) -> bool
    ))
    .common()
    .plain(0x0069_57d0)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        let tri = e.mem.alloc(0x10);
        e.mem.set_u32(tri + 0xc, case.word(0));
        vec![tri]
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_util_packed_edge_bits() {
    Diff::new(entry!(
        0x0069_8030,
        mesh_util::packed_edge_bits(Ptr<_>, u16) -> u32
    ))
    .common()
    .plain(0x0069_8030)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3, 0xffff])])
    .setup(|e, case| {
        stand_ins(e);
        let tri = e.mem.alloc(0x10);
        e.mem.set_u32(tri + 0xc, case.word(0));
        vec![tri, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_util_max_word() {
    Diff::new(entry!(0x0069_9760, mesh_util::max_word(u32, u16) -> u32))
        .common()
        .plain(0x0069_9760)
        .inputs(&[Input::Word, Input::Word])
        .run()
        .assert_same();
}

#[test]
fn mesh_util_triangle_type() {
    Diff::new(entry!(0x0069_9790, mesh_util::triangle_type(Ptr) -> u32))
        .common()
        .plain(0x0069_9790)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            let tri = e.mem.alloc(0x10);
            e.mem.set_u32(tri + 0xc, case.word(0));
            vec![tri]
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_util_undo_remove() {
    Diff::new(entry!(0x0069_9590, mesh_util::undo_remove(Ptr, u32)))
        .common()
        .plain(0x0069_9590)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x0069_b120, |e, a| {
                log(e, 0xb120, a[0]);
                log(e, 0xb121, a[1]);
                log(e, 0xb122, a[2]);
                ret(0)
            });
            let mesh = e.mem.alloc(0xd4);
            vec![mesh, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_util_drop_embedded_lists() {
    Diff::new(entry!(0x0069_a7d0, mesh_util::drop_embedded_lists(Ptr)))
        .common()
        .plain(0x0069_a7d0)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            // `0069b2f0` is a family member (`search::edge_array_drop`) and runs for real.
            let this = e.mem.alloc(0x1c);
            e.mem.set_u32(this, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn edge_vert_array_new() {
    Diff::new(entry!(
        0x006b_36e0,
        smoother_arrays::edge_vert_array_new(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .plain(0x006b_36e0)
    .inputs(&[Input::Flag])
    .setup(|e, _| {
        stand_ins(e);
        e.register(0x006b_4190, |e, a| {
            log(e, 0x006b_4190, a[0]);
            e.mem.set_u32(a[0] + 4, 0);
            e.mem.set_u32(a[0] + 8, 0);
            e.mem.set_u32(a[0] + 0xc, 0);
            ret(a[0])
        });
        vec![array(e, 0x77, 0x77, 0x77)]
    })
    .run()
    .assert_same();
}

#[test]
fn edge_vert_array_drop() {
    Diff::new(entry!(
        0x006b_3710,
        smoother_arrays::edge_vert_array_drop(Ptr<_>)
    ))
    .common()
    .plain(0x006b_3710)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        stand_ins(e);
        vec![growing(e, case)]
    })
    .run()
    .assert_same();
}

#[test]
fn navmesh_array_new() {
    Diff::new(entry!(
        0x006b_3800,
        smoother_arrays::navmesh_array_new(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .plain(0x006b_3800)
    .inputs(&[Input::Flag])
    .setup(|e, _| {
        stand_ins(e);
        vec![array(e, 0x77, 0x77, 0x77)]
    })
    .run()
    .assert_same();
}

#[test]
fn navmesh_array_drop() {
    Diff::new(entry!(
        0x006b_3830,
        smoother_arrays::navmesh_array_drop(Ptr<_>)
    ))
    .common()
    .plain(0x006b_3830)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        stand_ins(e);
        vec![growing(e, case)]
    })
    .run()
    .assert_same();
}

/// The link array's append stand-ins: the new index is the size, the prepare grows to the slot's
/// index plus one, the copy copies the 0x40-byte link.
fn link_append_stubs(e: &mut Engine) {
    e.register(0x006b_3fd0, |e, a| {
        log(e, 0x006b_3fd0, a[0]);
        ret(e.mem.u32(a[0] + 8))
    });
    e.register(0x006a_2630, |e, a| {
        log(e, 0x006a_2630, a[1]);
        let i = a[1] >> 6;
        if i + 1 > e.mem.u32(a[0] + 8) {
            e.mem.set_u32(a[0] + 8, i + 1);
        }
        ret(0)
    });
    e.register(0x006b_3910, |e, a| {
        log(e, 0x006b_3910, a[0]);
        for i in 0..0x10 {
            let w = e.mem.u32(a[1] + 4 * i);
            e.mem.set_u32(a[0] + 4 * i, w);
        }
        ret(a[0])
    });
}

#[test]
fn link_array_append() {
    Diff::new(entry!(
        0x006b_3660,
        smoother_arrays::link_array_append(Ptr<_>, Ptr) -> u32
    ))
    .common()
    .plain(0x006b_3660)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        link_append_stubs(e);
        let data = e.mem.alloc(0x40 * 8);
        let size = [0u32, 1, 3, 7][case.word(0) as usize];
        let link = e.mem.alloc(0x40);
        for i in 0..0x10 {
            e.mem
                .set_u32(link + 4 * i, case.word(1).wrapping_mul(i + 1));
        }
        vec![array(e, data, size, 8), link]
    })
    .run()
    .assert_same();
}

#[test]
fn vert_array_append() {
    Diff::new(entry!(
        0x006b_3730,
        smoother_arrays::vert_array_append(Ptr<_>, Ptr) -> u32
    ))
    .common()
    .plain(0x006b_3730)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        let a = growing(e, case);
        let vert = e.mem.alloc(0x20);
        for i in 0..8 {
            e.mem
                .set_u32(vert + 4 * i, case.word(1).wrapping_mul(i + 1));
        }
        vec![a, vert]
    })
    .run()
    .assert_same();
}

#[test]
fn pov_array_scalar_delete() {
    Diff::new(entry!(
        0x006b_3880,
        smoother_arrays::pov_array_scalar_delete(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006b_3880)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 2, 0xffff_fffe])])
    .setup(|e, case| {
        stand_ins(e);
        vec![growing(e, case), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn node_array_scalar_delete() {
    Diff::new(entry!(
        0x006b_38b0,
        smoother_arrays::node_array_scalar_delete(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006b_38b0)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 2, 0xffff_fffe])])
    .setup(|e, case| {
        stand_ins(e);
        vec![growing(e, case), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn link_array_scalar_delete() {
    Diff::new(entry!(
        0x006b_38e0,
        smoother_arrays::link_array_scalar_delete(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006b_38e0)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 2, 0xffff_fffe])])
    .setup(|e, case| {
        stand_ins(e);
        vec![growing(e, case), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn grid_bounds_copy() {
    Diff::new(entry!(
        0x0069_6a10,
        navmesh_misc::grid_bounds_copy(Ptr<_>, Ptr, Ptr)
    ))
    .common()
    .plain(0x0069_6a10)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        let grid = e.mem.alloc(0x28);
        for i in 0..0xa {
            e.mem
                .set_u32(grid + 4 * i, case.word(0).wrapping_mul(i + 1));
        }
        vec![grid, e.mem.alloc(0xc), e.mem.alloc(0xc)]
    })
    .run()
    .assert_same();
}

#[test]
fn grid_forward() {
    Diff::new(entry!(
        0x0069_6c00,
        navmesh_misc::grid_forward(Ptr<_>, u32, u32, u32)
    ))
    .common()
    .plain(0x0069_6c00)
    .inputs(&[Input::Word, Input::Word, Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x0069_d4b0, |e, a| {
            log(e, 0x0069_d4b0, a[1]);
            log(e, 0x0069_d4b0 + 1, a[2]);
            log(e, 0x0069_d4b0 + 2, a[3]);
            ret(0)
        });
        vec![e.mem.alloc(0x108), case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

/// Two 0x54-byte blocks filled from the case's word.
fn pair_54(e: &mut Engine, word: u32) -> Vec<u32> {
    let (a, b) = (e.mem.alloc(0x54), e.mem.alloc(0x54));
    for i in 0..0x15 {
        e.mem.set_u32(b + 4 * i, word.wrapping_mul(i + 1));
    }
    vec![a, b]
}

#[test]
fn copy_assign_54() {
    Diff::new(entry!(
        0x0069_6c30,
        navmesh_misc::copy_assign_54(Ptr, Ptr) -> Ptr
    ))
    .common()
    .plain(0x0069_6c30)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        pair_54(e, case.word(0))
    })
    .run()
    .assert_same();
}

#[test]
fn copy_44() {
    Diff::new(entry!(0x0069_6c60, navmesh_misc::copy_44(Ptr, Ptr) -> Ptr))
        .common()
        .plain(0x0069_6c60)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            pair_54(e, case.word(0))
        })
        .run()
        .assert_same();
}

#[test]
fn obstacle_map_lookup() {
    Diff::new(entry!(
        0x0069_97b0,
        navmesh_misc::obstacle_map_lookup(Ptr, u16, Ptr) -> bool
    ))
    .common()
    .plain(0x0069_97b0)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 3])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x0069_afb0, |e, a| {
            log(e, 0x0069_afb0, a[1]);
            e.mem.set_u32(a[2], a[1].wrapping_mul(0x100));
            ret(a[1] & 1)
        });
        let this = e.mem.alloc(0xe4);
        e.mem.set_u32(this + 0xe0, 0x2000_0000);
        vec![this, case.word(0) & 0xffff, e.mem.alloc(4)]
    })
    .run()
    .assert_same();
}

#[test]
fn embedded_lists_new() {
    Diff::new(entry!(
        0x0069_a730,
        navmesh_misc::embedded_lists_new(Ptr) -> Ptr
    ))
    .common()
    .plain(0x0069_a730)
    .inputs(&[Input::Flag])
    .setup(|e, _| {
        stand_ins(e);
        vec![e.mem.alloc(0x28)]
    })
    .run()
    .assert_same();
}

#[test]
fn pack_edge_descriptor() {
    Diff::new(entry!(
        0x0069_a700,
        navmesh_misc::pack_edge_descriptor(Ptr, Ptr)
    ))
    .common()
    .plain(0x0069_a700)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        let record = e.mem.alloc(0xc);
        for i in 0..3 {
            e.mem
                .set_u32(record + 4 * i, case.word(0).wrapping_mul(i + 1));
        }
        vec![e.mem.alloc(2), record]
    })
    .run()
    .assert_same();
}

#[test]
fn compare_keys() {
    Diff::new(entry!(
        0x0069_ae60,
        navmesh_misc::compare_keys(Ptr, Ptr) -> u32
    ))
    .common()
    .plain(0x0069_ae60)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        let (a, b) = (e.mem.alloc(2), e.mem.alloc(2));
        e.mem.set_u16(a, case.word(0) as u16);
        e.mem.set_u16(b, case.word(1) as u16);
        vec![a, b]
    })
    .run()
    .assert_same();
}

/// A mesh with two vertices, two triangles and two edge infos, for the record helpers.
fn record_mesh(e: &mut Engine) -> u32 {
    mesh(
        e,
        &[[0.0, 0.0, 0.0], [1.0, 1.0, 1.0]],
        &[
            ([0, 1, 1], [0, 1, 0xffff], 0x3),
            ([1, 0, 0], [2, 0xffff, 0xffff], 0x5),
        ],
        &[(0x5000, 3), (0x6000, 5)],
        0,
    )
}

#[test]
fn get_save_parent_cell() {
    Diff::new(entry!(
        0x0068_ef50,
        navmesh_records::get_save_parent_cell(Ptr) -> u32
    ))
    .common()
    .plain(0x0068_ef50)
    .inputs(&[Input::Flag])
    .setup(|e, _| {
        stand_ins(e);
        e.register(0x0059_bb30, |e, a| {
            log(e, 0x0059_bb30, a[0]);
            ret(a[0])
        });
        vec![record_mesh(e) + 0x18]
    })
    .run()
    .assert_same();
}

#[test]
fn info_get_mesh() {
    Diff::new(entry!(
        0x0069_0860,
        navmesh_records::info_get_mesh(Ptr, Ptr) -> bool
    ))
    .common()
    .plain(0x0069_0860)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let w = world(e);
        if case.word(0) == 0 {
            e.mem.set_u32(w.info + 0x54, 0);
        }
        vec![w.info, holder(e)]
    })
    .run()
    .assert_same();
}

/// Stands in for one of the array-append callees: logs the element and answers the array's size.
macro_rules! append_stub {
    ($e:ident, $addr:expr) => {
        $e.register($addr, |e, a| {
            log(e, $addr, a[1]);
            ret(e.mem.u32(a[0] + 8))
        })
    };
}

#[test]
fn append_triangle() {
    Diff::new(entry!(
        0x0069_1000,
        navmesh_records::append_triangle(Ptr<_>, Ptr) -> u32
    ))
    .common()
    .plain(0x0069_1000)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        append_stub!(e, 0x0069_1b60);
        let t = e.mem.alloc(0x10);
        for i in 0..4 {
            e.mem.set_u32(t + 4 * i, case.word(0).wrapping_mul(i + 1));
        }
        vec![record_mesh(e), t]
    })
    .run()
    .assert_same();
}

#[test]
fn append_edge_info() {
    Diff::new(entry!(
        0x0069_1020,
        navmesh_records::append_edge_info(Ptr<_>, Ptr) -> u32
    ))
    .common()
    .plain(0x0069_1020)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        append_stub!(e, 0x0069_1c10);
        let info = e.mem.alloc(0xc);
        for i in 0..3 {
            e.mem
                .set_u32(info + 4 * i, case.word(0).wrapping_mul(i + 1));
        }
        vec![record_mesh(e), info]
    })
    .run()
    .assert_same();
}

#[test]
fn delete_extra_edge_info() {
    Diff::new(entry!(
        0x0069_0e90,
        navmesh_records::delete_extra_edge_info(Ptr<_>, u16)
    ))
    .common()
    .plain(0x0069_0e90)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        stand_ins(e);
        vec![record_mesh(e), case.word(0) & 0xffff]
    })
    .run()
    .assert_same();
}

#[test]
fn set_embedded_location() {
    Diff::new(entry!(
        0x006d_1bc0,
        pathfind_accessors::set_embedded_location(Ptr, Ptr)
    ))
    .common()
    .plain(0x006d_1bc0)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        let loc = e.mem.alloc(0x28);
        for i in 0..0xa {
            e.mem.set_u32(loc + 4 * i, case.word(0).wrapping_mul(i + 1));
        }
        vec![e.mem.alloc(0x40), loc]
    })
    .run()
    .assert_same();
}

/// The LOS search's node words at +0x2090, +0x2094 and +0x2098, from the case's word.
fn los_search(e: &mut Engine, case: &Case) -> u32 {
    let s = e.mem.alloc(0x20a0);
    for (off, i) in [(0x2090u32, 0usize), (0x2094, 1), (0x2098, 2), (0x2070, 3)] {
        e.mem
            .set_u32(s + off, case.word(0).wrapping_mul(i as u32 + 1));
    }
    s
}

#[test]
fn first_ignored_goal() {
    Diff::new(entry!(
        0x006d_1be0,
        pathfind_accessors::first_ignored_goal(Ptr) -> u32
    ))
    .common()
    .plain(0x006d_1be0)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        vec![los_search(e, case)]
    })
    .run()
    .assert_same();
}

#[test]
fn last_valid_node() {
    Diff::new(entry!(
        0x006d_1c00,
        pathfind_accessors::last_valid_node(Ptr) -> u32
    ))
    .common()
    .plain(0x006d_1c00)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        vec![los_search(e, case)]
    })
    .run()
    .assert_same();
}

#[test]
fn closest_node() {
    Diff::new(entry!(
        0x006d_1c20,
        pathfind_accessors::closest_node(Ptr) -> u32
    ))
    .common()
    .plain(0x006d_1c20)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        vec![los_search(e, case)]
    })
    .run()
    .assert_same();
}

#[test]
fn los_map() {
    Diff::new(entry!(
        0x006d_1c40,
        pathfind_accessors::los_map(Ptr) -> u32
    ))
    .common()
    .plain(0x006d_1c40)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        let s = los_search(e, case);
        let holder = e.mem.alloc(4);
        e.mem.set_u32(holder, case.word(0).wrapping_add(0x1000));
        e.mem.set_u32(s + 0x2070, holder);
        vec![s]
    })
    .run()
    .assert_same();
}

#[test]
fn location_set_flag_2() {
    Diff::new(entry!(
        0x006d_2c00,
        pathfind_accessors::location_set_flag_2(Ptr<_>)
    ))
    .common()
    .plain(0x006d_2c00)
    .inputs(&[Input::Of(&[0, 1, 2, 0xfd, 0xff])])
    .setup(|e, case| {
        stand_ins(e);
        let l = e.mem.alloc(0x28);
        e.mem.set_u8(l + 0x26, case.word(0) as u8);
        vec![l]
    })
    .run()
    .assert_same();
}

#[test]
fn min_distance() {
    Diff::new(entry!(
        0x006d_2c20,
        pathfind_accessors::min_distance(Ptr) -> f32
    ))
    .common()
    .plain(0x006d_2c20)
    .inputs(&[Input::F32])
    .float_sweep(FLOAT_SWEEP)
    .setup(|e, case| {
        stand_ins(e);
        let r = e.mem.alloc(0xb4);
        e.mem.set_u32(r + 0xb0, bits(case, 0));
        vec![r]
    })
    .run()
    .assert_same();
}

#[test]
fn max_distance() {
    Diff::new(entry!(
        0x006d_2c40,
        pathfind_accessors::max_distance(Ptr) -> f32
    ))
    .common()
    .plain(0x006d_2c40)
    .inputs(&[Input::F32])
    .float_sweep(FLOAT_SWEEP)
    .setup(|e, case| {
        stand_ins(e);
        let r = e.mem.alloc(0xb8);
        e.mem.set_u32(r + 0xb4, bits(case, 0));
        vec![r]
    })
    .run()
    .assert_same();
}

#[test]
fn set_cost_limit() {
    Diff::new(entry!(
        0x006d_2c60,
        pathfind_accessors::set_cost_limit(Ptr, f32)
    ))
    .common()
    .plain(0x006d_2c60)
    .inputs(&[Input::F32])
    .float_sweep(FLOAT_SWEEP)
    .setup(|e, case| {
        stand_ins(e);
        vec![e.mem.alloc(0x20a8), bits(case, 0)]
    })
    .run()
    .assert_same();
}

// ---- Pathfind LOS fields ----

/// A `PathingRequestCover` whose flag bytes hold the case's word, each offset a different value.
fn cover_request_flags(e: &mut Engine, case: &Case) -> u32 {
    let r = e.mem.alloc(0xe0);
    for (off, i) in [(0xcdu32, 0u32), (0xce, 1), (0xcf, 2), (0xd1, 3)] {
        e.mem.set_u8(r + off, case.word(0).wrapping_add(i) as u8);
    }
    r
}

#[test]
fn find_both_sides() {
    Diff::new(entry!(
        0x006d_6dd0,
        pathfind_los_fields::find_both_sides(Ptr<_>) -> u8
    ))
    .common()
    .plain(0x006d_6dd0)
    .inputs(&[Input::Of(&[0, 1, 2, 0xfd, 0xff])])
    .setup(|e, case| {
        stand_ins(e);
        vec![cover_request_flags(e, case)]
    })
    .run()
    .assert_same();
}

#[test]
fn find_behind_target() {
    Diff::new(entry!(
        0x006d_6df0,
        pathfind_los_fields::find_behind_target(Ptr<_>) -> u8
    ))
    .common()
    .plain(0x006d_6df0)
    .inputs(&[Input::Of(&[0, 1, 2, 0xfd, 0xff])])
    .setup(|e, case| {
        stand_ins(e);
        vec![cover_request_flags(e, case)]
    })
    .run()
    .assert_same();
}

#[test]
fn sort_farthest_first() {
    Diff::new(entry!(
        0x006d_6e10,
        pathfind_los_fields::sort_farthest_first(Ptr<_>) -> u8
    ))
    .common()
    .plain(0x006d_6e10)
    .inputs(&[Input::Of(&[0, 1, 2, 0xfd, 0xff])])
    .setup(|e, case| {
        stand_ins(e);
        vec![cover_request_flags(e, case)]
    })
    .run()
    .assert_same();
}

#[test]
fn hide_cover() {
    Diff::new(entry!(
        0x006d_6e30,
        pathfind_los_fields::hide_cover(Ptr<_>) -> u8
    ))
    .common()
    .plain(0x006d_6e30)
    .inputs(&[Input::Of(&[0, 1, 2, 0xfd, 0xff])])
    .setup(|e, case| {
        stand_ins(e);
        vec![cover_request_flags(e, case)]
    })
    .run()
    .assert_same();
}

/// A `PathingLOSMap` with a score buffer of `len` bytes at +0x18 (byte `i` is `i * 7 + 1`) and the
/// navmesh array's size word at +0x24.
fn los_map_world(e: &mut Engine, len: u32, size: u32) -> u32 {
    let map = e.mem.alloc(0x40);
    let buffer = e.mem.alloc(len);
    for i in 0..len {
        e.mem
            .set_u8(buffer + i, i.wrapping_mul(7).wrapping_add(1) as u8);
    }
    e.mem.set_u32(map + 0x18, buffer);
    e.mem.set_u32(map + 0x24, size);
    map
}

#[test]
fn triangle_score() {
    Diff::new(entry!(
        0x006d_7ee0,
        pathfind_los_fields::triangle_score(Ptr<_>, u32) -> u8
    ))
    .common()
    .plain(0x006d_7ee0)
    .inputs(&[Input::Of(&[0, 1, 0x7f, 0x100, 0x3ff])])
    .setup(|e, case| {
        stand_ins(e);
        vec![los_map_world(e, 0x400, 0), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn set_triangle_score() {
    Diff::new(entry!(
        0x006d_8970,
        pathfind_los_fields::set_triangle_score(Ptr<_>, u32, u8)
    ))
    .common()
    .plain(0x006d_8970)
    .inputs(&[
        Input::Of(&[0, 1, 0x7f, 0x100, 0x3ff]),
        Input::Of(&[0, 1, 0x7f, 0x80, 0xff]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        vec![los_map_world(e, 0x400, 0), case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn radius_above_zero() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006d_7f00,
            pathfind_los_fields::radius_above_zero(Ptr<_>) -> bool
        ))
        .common()
        .by(base)
        .plain(0x006d_7f00)
        .inputs(&[Input::F32])
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            stand_ins(e);
            let g = e.mem.alloc(0x48);
            e.mem.set_u32(g + 0x44, bits(case, 0));
            vec![g]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn navmesh_count() {
    Diff::new(entry!(
        0x006d_8990,
        pathfind_los_fields::navmesh_count(Ptr<_>) -> u32
    ))
    .common()
    .plain(0x006d_8990)
    .inputs(&[Input::Of(&[0, 1, 3, 0x7f, 0xffff_ffff])])
    .setup(|e, case| {
        stand_ins(e);
        vec![los_map_world(e, 0x10, case.word(0))]
    })
    .run()
    .assert_same();
}

// ---- The pathing request's radii, points and cover fields ----

#[test]
fn request_set_actor_radius() {
    Diff::new(entry!(
        0x006d_3ae0,
        pathfind_request_fields::set_actor_radius(Ptr<_>, f32)
    ))
    .common()
    .plain(0x006d_3ae0)
    .inputs(&[Input::F32])
    .float_sweep(FLOAT_SWEEP)
    .setup(|e, case| {
        stand_ins(e);
        let request = e.mem.alloc(0x78);
        e.mem.set_u32(request + 0x68, 0xdead_beef);
        e.mem.set_u32(request + 0x74, 0xfeed_face);
        vec![request, bits(case, 0)]
    })
    .run()
    .assert_same();
}

#[test]
fn request_set_target_radius() {
    Diff::new(entry!(
        0x006d_3b00,
        pathfind_request_fields::set_target_radius(Ptr<_>, f32)
    ))
    .common()
    .plain(0x006d_3b00)
    .inputs(&[Input::F32])
    .float_sweep(FLOAT_SWEEP)
    .setup(|e, case| {
        stand_ins(e);
        let request = e.mem.alloc(0x78);
        e.mem.set_u32(request + 0x68, 0xdead_beef);
        e.mem.set_u32(request + 0x74, 0xfeed_face);
        vec![request, bits(case, 0)]
    })
    .run()
    .assert_same();
}

#[test]
fn pathfind_copy_search_point() {
    Diff::new(entry!(
        0x006d_3ff0,
        pathfind_request_fields::copy_search_point(Ptr, Ptr)
    ))
    .common()
    .plain(0x006d_3ff0)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        let this = e.mem.alloc(0x2100);
        for i in 0..5u32 {
            e.mem
                .set_u32(this + 0x20c8 + 4 * i, case.word(0).wrapping_add(i));
        }
        let out = e.mem.alloc(0x10);
        for i in 0..4u32 {
            e.mem.set_u32(out + 4 * i, 0xdead_beef);
        }
        vec![this, out]
    })
    .run()
    .assert_same();
}

#[test]
fn pathfind_store_point() {
    Diff::new(entry!(
        0x006d_61b0,
        pathfind_request_fields::store_point(Ptr, Ptr)
    ))
    .common()
    .plain(0x006d_61b0)
    .inputs(&[Input::F32, Input::F32, Input::F32])
    .max_cases(64)
    .setup(|e, case| {
        stand_ins(e);
        let this = e.mem.alloc(0x20);
        for i in 0..8u32 {
            e.mem.set_u32(this + 4 * i, 0xdead_beef);
        }
        let point = e.mem.alloc(0x10);
        for i in 0..3 {
            e.mem.set_u32(point + 4 * i as u32, case.words()[i]);
        }
        vec![this, point]
    })
    .run()
    .assert_same();
}

#[test]
fn pathfind_compute_path() {
    Diff::new(entry!(
        0x006d_62c0,
        pathfind_request_fields::compute_path(Ptr, Ptr, Ptr) -> bool
    ))
    .common()
    // The translation calls the real solver as a Rust function; the typed version calls it by
    // address, so that one call is left out of the comparison (its own calls still compare).
    .translation_calls_plainly(&[0x006d_5490])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        stand_ins(e);
        e.map(0x011c_3000, 0x1000);
        let from = e.mem.alloc(0x28);
        let to = e.mem.alloc(0x28);
        let request = e.mem.alloc(0x120);
        for callee in [0x0042_f800u32, 0x005e_0510] {
            e.register(callee, |e, a| {
                for i in 0..4 {
                    e.mem.set_u32(a[0] + 4 * i, 0);
                }
                ret(a[0])
            });
        }
        for callee in [0x0042_f830u32, 0x005e_0540] {
            e.register(callee, |_, _| Ret::default());
        }
        let which = case.word(0);
        e.register_double(0x006d_dc00, move |_, a| {
            ret(u32::from(
                (a[0] == from && which >= 1) || (a[0] == to && which >= 2),
            ))
        });
        vec![from, to, request]
    })
    .run()
    .assert_same();
}

#[test]
fn pathfind_copy_threat() {
    Diff::new(entry!(
        0x006d_6d60,
        pathfind_request_fields::copy_threat(Ptr<_>, Ptr) -> Ptr
    ))
    .common()
    .plain(0x006d_6d60)
    .inputs(&[Input::F32, Input::F32, Input::F32])
    .max_cases(64)
    .setup(|e, case| {
        stand_ins(e);
        let request = e.mem.alloc(0x120);
        for i in 0..3 {
            e.mem
                .set_u32(request + 0xb0 + 4 * i as u32, case.words()[i]);
        }
        let out = e.mem.alloc(0x10);
        for i in 0..4u32 {
            e.mem.set_u32(out + 4 * i, 0xdead_beef);
        }
        vec![request, out]
    })
    .run()
    .assert_same();
}

#[test]
fn pathfind_crouch_height() {
    Diff::new(entry!(
        0x006d_6d90,
        pathfind_request_fields::crouch_height(Ptr<_>) -> f32
    ))
    .common()
    .plain(0x006d_6d90)
    .inputs(&[Input::F32])
    .float_sweep(FLOAT_SWEEP)
    .setup(|e, case| {
        stand_ins(e);
        let request = e.mem.alloc(0xc4);
        e.mem.set_u32(request + 0xc0, bits(case, 0));
        vec![request]
    })
    .run()
    .assert_same();
}

#[test]
fn pathfind_can_crouch() {
    Diff::new(entry!(
        0x006d_6db0,
        pathfind_request_fields::can_crouch(Ptr<_>) -> u8
    ))
    .common()
    .plain(0x006d_6db0)
    .inputs(&[Input::Of(&[0, 1, 0x80, 0xff])])
    .setup(|e, case| {
        stand_ins(e);
        let request = e.mem.alloc(0xcd);
        e.mem.set_u8(request + 0xcc, case.word(0) as u8);
        vec![request]
    })
    .run()
    .assert_same();
}

// ---- The cover records of pathfind ----

/// A covered-move request whose every word comes from `word`.
fn covered_move(e: &mut Engine, word: u32) -> u32 {
    let r = e.mem.alloc(0x10c);
    for off in (0..0x10c).step_by(4) {
        e.mem
            .set_u32(r + off, word ^ 0x0101_0101u32.wrapping_mul(off / 4 + 1));
    }
    r
}

#[test]
fn set_cover_location_point() {
    Diff::new(entry!(
        0x006d_30b0,
        pathfind_cover::set_cover_location_point(Ptr, Ptr)
    ))
    .common()
    .plain(0x006d_30b0)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        let request = covered_move(e, case.word(0));
        let p = point(e, [case.word(0), ONE, TWO]);
        vec![request, p]
    })
    .run()
    .assert_same();
}

#[test]
fn set_cover_search_info() {
    Diff::new(entry!(
        0x006d_30e0,
        pathfind_cover::set_cover_search_info(Ptr<_>, u32)
    ))
    .common()
    .plain(0x006d_30e0)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        vec![covered_move(e, case.word(0)), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn set_cover_location() {
    Diff::new(entry!(
        0x006d_3100,
        pathfind_cover::set_cover_location(Ptr<_>, u32)
    ))
    .common()
    .plain(0x006d_3100)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        vec![covered_move(e, case.word(0)), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn clear_cover() {
    Diff::new(entry!(0x006d_3120, pathfind_cover::clear_cover(Ptr<_>)))
        .common()
        .plain(0x006d_3120)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            vec![covered_move(e, case.word(0) | 0x8000_0000)]
        })
        .run()
        .assert_same();
}

#[test]
fn combat_cover_location_new() {
    Diff::new(entry!(
        0x006d_3150,
        pathfind_cover::combat_cover_location_new(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .plain(0x006d_3150)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        // The zero vector the constructor copies, with words that tell a wrong source apart.
        e.map(0x011f_4000, 0x1000);
        for i in 0..3u32 {
            e.mem.set_u32(
                0x011f_426c + 4 * i,
                case.word(0)
                    .wrapping_add(0x1111_1111u32.wrapping_mul(i + 1)),
            );
        }
        let this = e.mem.alloc(0x78);
        for off in (0..0x78).step_by(4) {
            e.mem.set_u32(this + off, 0x6b6b_6b6bu32 ^ case.word(0));
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn cover_reservation_info_new() {
    Diff::new(entry!(
        0x006d_3280,
        pathfind_cover::cover_reservation_info_new(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .plain(0x006d_3280)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        let this = e.mem.alloc(8);
        for off in 0..8 {
            e.mem.set_u8(this + off, 0xa5 ^ case.word(0) as u8);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn combat_cover_location_destruct() {
    Diff::new(entry!(
        0x006d_33a0,
        pathfind_cover::combat_cover_location_destruct(Ptr<_>)
    ))
    .common()
    .plain(0x006d_33a0)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x004f_f7e0, |e, a| {
            log(e, 0x004f_f7e0, a[0]);
            ret(0)
        });
        let this = e.mem.alloc(0x78);
        for off in (0..0x78).step_by(4) {
            e.mem.set_u32(this + off, case.word(0).wrapping_add(off));
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn set_cover_points() {
    Diff::new(entry!(
        0x006d_6ee0,
        pathfind_cover::set_cover_points(Ptr<_>, Ptr, Ptr, Ptr)
    ))
    .common()
    .plain(0x006d_6ee0)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        let this = e.mem.alloc(0x54);
        for off in (0..0x54).step_by(4) {
            e.mem.set_u32(this + off, 0x6b6b_6b6b);
        }
        let w = case.word(0);
        let left = point(e, [w, w.wrapping_add(1), w.wrapping_add(2)]);
        let right = point(e, [w.wrapping_add(3), w.wrapping_add(4), w.wrapping_add(5)]);
        let direction = point(e, [w.wrapping_add(6), w.wrapping_add(7), w.wrapping_add(8)]);
        vec![this, left, right, direction]
    })
    .run()
    .assert_same();
}

// ---- The cover-location and path arrays of pathfind ----

/// The callees of the cover-location and path arrays: each logs its arguments and answers
/// deterministically.
fn cover_array_stubs(e: &mut Engine) {
    // 006f31f0: reserve a slot; the index is the old size, which grows.
    e.register(0x006f_31f0, |e, a| {
        log(e, 0x31f0, a[0]);
        let index = e.mem.u32(a[0] + 8);
        e.mem.set_u32(a[0] + 8, index + 1);
        ret(index)
    });
    // 006dc070: initialize the cover-location array.
    e.register(0x006d_c070, |e, a| {
        log(e, 0xc070, a[0]);
        log(e, 0xc071, a[1]);
        log(e, 0xc072, a[2]);
        ret(0)
    });
    // 006dbde0: clear the cover-location array.
    e.register(0x006d_bde0, |e, a| {
        log(e, 0xbde0, a[0]);
        log(e, 0xbde1, a[1]);
        ret(0)
    });
    // 006dbee0: destroy a range of cover locations.
    e.register(0x006d_bee0, |e, a| {
        log(e, 0xbee0, a[0]);
        log(e, 0xbee1, a[1]);
        log(e, 0xbee2, a[2]);
        ret(0)
    });
    // 006dbfc0: move the cover-location array to a new buffer.
    e.register(0x006d_bfc0, |e, a| {
        log(e, 0xbfc0, a[0]);
        log(e, 0xbfc1, a[1]);
        log(e, 0xbfc2, a[2]);
        ret(0)
    });
    // 00401000: allocate.
    e.register(0x0040_1000, |e, a| {
        log(e, 0x1000, a[0]);
        ret(e.mem.alloc(a[0].max(4)))
    });
    // 0042f5d0: reallocate a block.
    e.register(0x0042_f5d0, |e, a| {
        log(e, 0xf5d0, a[0]);
        log(e, 0xf5d1, a[1]);
        ret(e.mem.alloc(a[1].max(4)))
    });
    // 0072ba80: destroy a range of path entries.
    e.register(0x0072_ba80, |e, a| {
        log(e, 0xba80, a[0]);
        log(e, 0xba81, a[1]);
        log(e, 0xba82, a[2]);
        ret(0)
    });
    // 009a3c50: move the path array to a new buffer.
    e.register(0x009a_3c50, |e, a| {
        log(e, 0x3c50, a[0]);
        log(e, 0x3c51, a[1]);
        log(e, 0x3c52, a[2]);
        ret(0)
    });
    // 006dc1d0: initialize the candidate array.
    e.register(0x006d_c1d0, |e, a| {
        log(e, 0xc1d0, a[0]);
        log(e, 0xc1d1, a[1]);
        log(e, 0xc1d2, a[2]);
        ret(0)
    });
    // 008454f0: clear an array.
    e.register(0x0084_54f0, |e, a| {
        log(e, 0x54f0, a[0]);
        log(e, 0x54f1, a[1]);
        ret(0)
    });
    // 0069ba70: initialize the tri-fan array.
    e.register(0x0069_ba70, |e, a| {
        log(e, 0xba70, a[0]);
        log(e, 0xba71, a[1]);
        log(e, 0xba72, a[2]);
        ret(0)
    });
}

#[test]
fn add_entry_16() {
    Diff::new(entry!(
        0x006d_ae00,
        pathfind_cover_arrays::add_entry_16(Ptr<_>, Ptr) -> u32
    ))
    .common()
    .plain(0x006d_ae00)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        cover_array_stubs(e);
        let buffer = e.mem.alloc(0x100);
        for off in (0..0x100).step_by(4) {
            e.mem.set_u32(buffer + off, 0xa5a5_0000 ^ off);
        }
        let array = array(e, buffer, case.word(0), 4);
        let item = e.mem.alloc(0x10);
        for off in (0..0x10).step_by(4) {
            e.mem.set_u32(item + off, case.word(0).wrapping_add(off));
        }
        vec![array, item]
    })
    .run()
    .assert_same();
}

#[test]
fn cover_location_array_ctor() {
    Diff::new(entry!(
        0x006d_ae60,
        pathfind_cover_arrays::cover_location_array_ctor(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .plain(0x006d_ae60)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        cover_array_stubs(e);
        let this = e.mem.alloc(0x10);
        for off in (0..0x10).step_by(4) {
            e.mem.set_u32(this + off, case.word(0).wrapping_add(off));
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn cover_location_array_dtor() {
    Diff::new(entry!(
        0x006d_ae90,
        pathfind_cover_arrays::cover_location_array_dtor(Ptr<_>)
    ))
    .common()
    .plain(0x006d_ae90)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        cover_array_stubs(e);
        let buffer = e.mem.alloc(0x40);
        vec![array(e, buffer, 2, 4 + (case.word(0) & 1))]
    })
    .run()
    .assert_same();
}

#[test]
fn cover_location_array_set_reserved_size() {
    Diff::new(entry!(
        0x006d_aeb0,
        pathfind_cover_arrays::cover_location_array_set_reserved_size(Ptr<_>, u32)
    ))
    .common()
    .plain(0x006d_aeb0)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 8, 10, u32::MAX])])
    .setup(|e, case| {
        stand_ins(e);
        cover_array_stubs(e);
        let buffer = e.mem.alloc(0x200);
        for off in (0..0x200).step_by(4) {
            e.mem.set_u32(buffer + off, 0x5a5a_0000 ^ off);
        }
        vec![array(e, buffer, 3, 4), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn cover_location_array_allocate() {
    Diff::new(entry!(
        0x006d_b060,
        pathfind_cover_arrays::cover_location_array_allocate(Ptr<_>, u32) -> Ptr
    ))
    .common()
    .plain(0x006d_b060)
    .inputs(&[Input::Of(&[0, 1, 3, 0x100])])
    .setup(|e, case| {
        stand_ins(e);
        cover_array_stubs(e);
        vec![e.mem.alloc(0x10), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn cover_location_array_reallocate() {
    Diff::new(entry!(
        0x006d_b0b0,
        pathfind_cover_arrays::cover_location_array_reallocate(Ptr<_>, Ptr, u32) -> u32
    ))
    .common()
    .plain(0x006d_b0b0)
    .inputs(&[Input::Of(&[0, 1, 2, 5, 0x10])])
    .setup(|e, case| {
        stand_ins(e);
        cover_array_stubs(e);
        let block = e.mem.alloc(0x200);
        vec![e.mem.alloc(0x10), block, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn path_array_set_reserved_size() {
    Diff::new(entry!(
        0x006d_b0d0,
        pathfind_cover_arrays::path_array_set_reserved_size(Ptr<_>, u32)
    ))
    .common()
    .plain(0x006d_b0d0)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 8, 10, u32::MAX])])
    .setup(|e, case| {
        stand_ins(e);
        cover_array_stubs(e);
        let buffer = e.mem.alloc(0x200);
        for off in (0..0x200).step_by(4) {
            e.mem.set_u32(buffer + off, 0x6c6c_0000 ^ off);
        }
        vec![array(e, buffer, 3, 4), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn candidate_array_ctor() {
    Diff::new(entry!(
        0x006d_b3b0,
        pathfind_cover_arrays::candidate_array_ctor(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .plain(0x006d_b3b0)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        cover_array_stubs(e);
        let this = e.mem.alloc(0x10);
        for off in (0..0x10).step_by(4) {
            e.mem.set_u32(this + off, case.word(0).wrapping_add(off));
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn candidate_array_dtor() {
    Diff::new(entry!(
        0x006d_b3e0,
        pathfind_cover_arrays::candidate_array_dtor(Ptr<_>)
    ))
    .common()
    .plain(0x006d_b3e0)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        cover_array_stubs(e);
        let buffer = e.mem.alloc(0x80);
        vec![array(e, buffer, 2, 4 + (case.word(0) & 1))]
    })
    .run()
    .assert_same();
}

#[test]
fn tri_fan_array_ctor() {
    Diff::new(entry!(
        0x006d_b4a0,
        pathfind_cover_arrays::tri_fan_array_ctor(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .plain(0x006d_b4a0)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        cover_array_stubs(e);
        let this = e.mem.alloc(0x10);
        for off in (0..0x10).step_by(4) {
            e.mem.set_u32(this + off, case.word(0).wrapping_add(off));
        }
        vec![this]
    })
    .run()
    .assert_same();
}

// ---- The pathfind helpers ----

#[test]
fn navmesh_slot() {
    Diff::new(entry!(
        0x006d_89b0,
        pathfind_misc::navmesh_slot(Ptr<_>, u32) -> Ptr
    ))
    .common()
    .plain(0x006d_89b0)
    .inputs(&[Input::Of(&[0, 1, 0x100, u32::MAX])])
    .setup(|e, case| {
        let map = e.mem.alloc(0x40);
        let block = e.mem.alloc(0x40);
        for i in 0..4 {
            e.mem.set_u32(block + 4 * i, 0x1000 + i);
        }
        let array = map + 0x1c;
        e.mem.set_u32(array + 4, block);
        e.mem.set_u32(array + 8, 4);
        e.mem.set_u32(array + 0xc, 4);
        vec![map, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn fill_score_entry() {
    Diff::new(entry!(
        0x006d_89d0,
        pathfind_misc::fill_score_entry(Ptr, u32, u8) -> Ptr
    ))
    .common()
    .plain(0x006d_89d0)
    .inputs(&[
        Input::Of(&[0, 1, 0x1234, u32::MAX]),
        Input::Of(&[0, 1, 0x7f, 0xff]),
    ])
    .setup(|e, case| {
        let entry = e.mem.alloc(8);
        e.mem.set_u32(entry, 0xdead_beef);
        e.mem.set_u32(entry + 4, 0xcafe_babe);
        vec![entry, case.word(0), case.word(1) & 0xff]
    })
    .run()
    .assert_same();
}

/// Four corners of three floats for one box-overlap case: overlapping, disjoint, touching, and a
/// NaN in each box.
fn box_corners(case: u32) -> [[u32; 3]; 4] {
    const Z: u32 = 0;
    const H: u32 = 0x3f00_0000;
    const O: u32 = 0x3f80_0000;
    const T: u32 = 0x4000_0000;
    const R: u32 = 0x4040_0000;
    const N: u32 = 0x7fc0_0000;
    match case {
        0 => [[Z; 3], [O; 3], [H; 3], [T; 3]],
        1 => [[Z; 3], [O; 3], [T; 3], [R; 3]],
        2 => [[Z; 3], [O; 3], [O; 3], [T; 3]],
        3 => [[Z; 3], [O; 3], [N, H, H], [T; 3]],
        4 => [[Z; 3], [O; 3], [H; 3], [N, T, T]],
        _ => [[Z; 3], [O; 3], [H; 3], [T; 3]],
    }
}

#[test]
fn boxes_overlap() {
    Diff::new(entry!(
        0x006d_93d0,
        pathfind_misc::boxes_overlap(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>) -> bool
    ))
    .common()
    .plain(0x006d_93d0)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        box_corners(case.word(0))
            .iter()
            .map(|corner| point(e, *corner))
            .collect()
    })
    .run()
    .assert_same();
}

#[test]
fn check_line_of_sight() {
    Diff::new(entry!(
        0x006d_7490,
        pathfind_misc::check_line_of_sight(Ptr, Ptr, Ptr, Ptr) -> bool
    ))
    .common()
    .plain(0x006d_7490)
    .translation_calls_plainly(&[0x006d_74c0])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let resolvable = case.word(0) != 0;
        if resolvable {
            e.register(0x006d_d6f0, |_, _| ret(1));
        } else {
            e.register(0x006d_d6f0, |_, _| ret(0));
        }
        e.register(0x0042_fb00, |_, _| ret(0));
        e.register(0x0042_fa40, |_, _| ret(0));
        let start = e.mem.alloc(0x28);
        e.mem.set_u32(start + 0x10, 0);
        e.mem.set_u16(start + 0x24, 0xffff);
        let end = e.mem.alloc(0x28);
        vec![start, end, 0, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn collect_navmeshes() {
    Diff::new(entry!(
        0x006d_8a00,
        pathfind_misc::collect_navmeshes(Ptr, f32, Ptr) -> bool
    ))
    .common()
    .plain(0x006d_8a00)
    .translation_calls_plainly(&[0x006d_8a40])
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _case| {
        stand_ins(e);
        e.register(0x005c_3420, |_, _| ret(0));
        e.register(0x0042_5fd0, |_, _| ret(1));
        e.register(0x007c_b2e0, |_, _| ret(0));
        e.register(0x0076_b610, |_, _| ret(1));
        e.register(0x006c_6de0, |_, _| ret(0));
        let location = e.mem.alloc(0x28);
        e.mem.set_u32(location + 0x10, 0);
        e.mem.set_u32(location + 0x18, 0x1000);
        e.mem.set_u16(location + 0x24, 0xffff);
        let list = e.mem.alloc(0x10);
        vec![location, ONE, list]
    })
    .run()
    .assert_same();
}

#[test]
fn collect_own_navmesh() {
    Diff::new(entry!(
        0x006d_8a20,
        pathfind_misc::collect_own_navmesh(Ptr, f32, Ptr) -> bool
    ))
    .common()
    .plain(0x006d_8a20)
    .translation_calls_plainly(&[0x006d_8a40])
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _case| {
        stand_ins(e);
        e.register(0x005c_3420, |_, _| ret(0));
        e.register(0x006d_d6f0, |_, _| ret(1));
        e.register(0x0042_fb00, |_, _| ret(0));
        e.register(0x0042_fa40, |_, _| ret(0));
        let location = e.mem.alloc(0x28);
        e.mem.set_u32(location + 0x10, 0);
        e.mem.set_u32(location + 0x18, 0x1000);
        e.mem.set_u16(location + 0x24, 0xffff);
        let list = e.mem.alloc(0x10);
        vec![location, ONE, list]
    })
    .run()
    .assert_same();
}

#[test]
fn copy_point_to_b0() {
    Diff::new(entry!(
        0x006d_ad40,
        pathfind_misc::copy_point_to_b0(Ptr, Ptr<_>)
    ))
    .common()
    .plain(0x006d_ad40)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        let this = e.mem.alloc(0xc0);
        for i in 0..0x30 {
            e.mem.set_u32(this + 4 * i, case.word(0).wrapping_add(i));
        }
        let p = point(
            e,
            [
                case.word(0),
                case.word(0).wrapping_add(1),
                case.word(0).wrapping_add(2),
            ],
        );
        vec![this, p]
    })
    .run()
    .assert_same();
}

// ---- The small arrays of pathfind ----

/// An array object (0x14 bytes) whose words come from `word`, with no buffer: the array-clearing
/// callees it reaches return at once.
fn array_object(e: &mut Engine, word: u32) -> u32 {
    let this = e.mem.alloc(0x14);
    for off in (0..0x14).step_by(4) {
        e.mem
            .set_u32(this + off, word ^ 0x1111_1111u32.wrapping_mul(off / 4 + 1));
    }
    e.mem.set_u32(this + 4, 0);
    this
}

/// A stand-in for `operator delete` that logs the block instead of freeing it.
fn log_free(e: &mut Engine) {
    e.register(0x0040_1030, |e, a| {
        log(e, 0x0040_1030, a[0]);
        ret(0)
    });
}

#[test]
fn tri_fan_array_dtor() {
    Diff::new(entry!(
        0x006d_b4d0,
        pathfind_array_deleters::tri_fan_array_dtor(Ptr)
    ))
    .common()
    .plain(0x006d_b4d0)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        vec![array_object(e, case.word(0))]
    })
    .run()
    .assert_same();
}

#[test]
fn crossed_triangle_scrap_array_dtor() {
    Diff::new(entry!(
        0x006d_b950,
        pathfind_array_deleters::crossed_triangle_scrap_array_dtor(Ptr)
    ))
    .common()
    .plain(0x006d_b950)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        vec![array_object(e, case.word(0))]
    })
    .run()
    .assert_same();
}

#[test]
fn tri_handle_array_ctor() {
    Diff::new(entry!(
        0x006d_b9e0,
        pathfind_array_deleters::tri_handle_array_ctor(Ptr) -> Ptr
    ))
    .common()
    .plain(0x006d_b9e0)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        vec![array_object(e, case.word(0))]
    })
    .run()
    .assert_same();
}

#[test]
fn tri_handle_array_dtor() {
    Diff::new(entry!(
        0x006d_ba10,
        pathfind_array_deleters::tri_handle_array_dtor(Ptr)
    ))
    .common()
    .plain(0x006d_ba10)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        vec![array_object(e, case.word(0))]
    })
    .run()
    .assert_same();
}

#[test]
fn pathing_cover_location_array_delete() {
    Diff::new(entry!(
        0x006d_ba80,
        pathfind_array_deleters::pathing_cover_location_array_delete(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006d_ba80)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        stand_ins(e);
        log_free(e);
        vec![array_object(e, case.word(0)), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn pathing_node_array_delete() {
    Diff::new(entry!(
        0x006d_bab0,
        pathfind_array_deleters::pathing_node_array_delete(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006d_bab0)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        stand_ins(e);
        log_free(e);
        vec![array_object(e, case.word(0)), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn pathing_node_scrap_array_delete() {
    Diff::new(entry!(
        0x006d_bae0,
        pathfind_array_deleters::pathing_node_scrap_array_delete(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006d_bae0)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        stand_ins(e);
        log_free(e);
        vec![array_object(e, case.word(0)), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn fast_navmesh_edge_proxy_array_delete() {
    Diff::new(entry!(
        0x006d_bb10,
        pathfind_array_deleters::fast_navmesh_edge_proxy_array_delete(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006d_bb10)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        stand_ins(e);
        log_free(e);
        vec![array_object(e, case.word(0)), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn navmesh_tri_handle_array_delete() {
    Diff::new(entry!(
        0x006d_bcc0,
        pathfind_array_deleters::navmesh_tri_handle_array_delete(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006d_bcc0)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        stand_ins(e);
        log_free(e);
        vec![array_object(e, case.word(0)), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn candidate_entry_assign() {
    Diff::new(entry!(
        0x006d_bb40,
        pathfind_array_deleters::candidate_entry_assign(Ptr, Ptr) -> Ptr
    ))
    .common()
    .plain(0x006d_bb40)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        let this = e.mem.alloc(0x20);
        let other = e.mem.alloc(0x20);
        for off in (0..0x20).step_by(4) {
            e.mem.set_u32(this + off, case.word(0) ^ 0xaa00_0000 ^ off);
            e.mem
                .set_u32(other + off, case.word(0).wrapping_add(0x5500_0000) ^ off);
        }
        vec![this, other]
    })
    .run()
    .assert_same();
}

// ---- The cover objects of pathfind ----

#[test]
fn cover_location_destruct() {
    Diff::new(entry!(
        0x006d_32c0,
        pathfind_cover_objects::cover_location_destruct(Ptr<_>)
    ))
    .common()
    .plain(0x006d_32c0)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x004f_f7e0, |e, a| {
            log(e, 0x004f_f7e0, a[0]);
            ret(0)
        });
        let this = e.mem.alloc(0x54);
        for off in (0..0x54).step_by(4) {
            e.mem.set_u32(this + off, case.word(0).wrapping_add(off));
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn cover_location_new() {
    Diff::new(entry!(
        0x006d_3200,
        pathfind_cover_objects::cover_location_new(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .plain(0x006d_3200)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        let this = e.mem.alloc(0x54);
        for off in (0..0x54).step_by(4) {
            e.mem.set_u32(this + off, 0x6b6b_6b6b ^ case.word(0));
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn combat_cover_search_info_new() {
    Diff::new(entry!(
        0x006d_32e0,
        pathfind_cover_objects::combat_cover_search_info_new(Ptr) -> Ptr
    ))
    .common()
    .plain(0x006d_32e0)
    .inputs(&[Input::Word, Input::F32])
    .setup(|e, case| {
        stand_ins(e);
        e.map(0x011f_4000, 0x1000);
        for i in 0..3u32 {
            e.mem.set_u32(
                0x011f_426c + 4 * i,
                case.word(0)
                    .wrapping_add(0x1111_1111u32.wrapping_mul(i + 1)),
            );
        }
        e.map(0x0106_c000, 0x1000);
        e.mem.set_u32(0x0106_cb30, bits(case, 1));
        e.register(0x0043_5de0, |e, a| {
            log(e, 0x0043_5de0, a[0]);
            log(e, 0x0043_5de0, a[1]);
            ret(a[0])
        });
        // 006dae60 is native now: its own cover-location array init is stubbed instead.
        e.register(0x006d_c070, |e, a| {
            log(e, 0x006d_c070, a[0]);
            log(e, 0x006d_c070, a[1]);
            log(e, 0x006d_c070, a[2]);
            ret(a[0])
        });
        let this = e.mem.alloc(0x3c);
        for off in (0..0x3c).step_by(4) {
            e.mem.set_u32(this + off, 0xdead_beef ^ case.word(0));
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn combat_cover_location_scalar_deleting_dtor() {
    Diff::new(entry!(
        0x006d_3370,
        pathfind_cover_objects::combat_cover_location_scalar_deleting_dtor(Ptr<_>, u32) -> Ptr<_>
    ))
    .common()
    .plain(0x006d_3370)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x004f_f7e0, |e, a| {
            log(e, 0x004f_f7e0, a[0]);
            ret(0)
        });
        e.register(0x0040_1030, |e, a| {
            log(e, 0x0040_1030, a[0]);
            ret(0)
        });
        let this = e.mem.alloc(0x78);
        for off in (0..0x78).step_by(4) {
            e.mem.set_u32(this + off, case.word(0).wrapping_add(off));
        }
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn cover_location_new_at() {
    Diff::new(entry!(
        0x006d_6e50,
        pathfind_cover_objects::cover_location_new_at(Ptr<_>, u32, u32, u16) -> Ptr<_>
    ))
    .common()
    .plain(0x006d_6e50)
    .inputs(&[Input::Word, Input::Word, Input::Word, Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x006d_d010, |e, a| {
            for word in a.iter().take(4) {
                log(e, 0x006d_d010, *word);
            }
            ret(a[0])
        });
        let this = e.mem.alloc(0x54);
        for off in (0..0x54).step_by(4) {
            e.mem.set_u32(this + off, 0x5a5a_5a5a ^ case.word(0));
        }
        vec![this, case.word(1), case.word(2), case.word(3)]
    })
    .run()
    .assert_same();
}

#[test]
fn open_edge_count() {
    Diff::new(entry!(
        0x006d_8910,
        pathfind_cover_objects::open_edge_count(Ptr, u16) -> u8
    ))
    .common()
    .plain(0x006d_8910)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        let mesh = e.mem.alloc(0x108);
        let data = e.mem.alloc(0x40);
        e.mem.set_u32(mesh + 0x3c, data);
        // Triangle i has a neighbour on edge e exactly when e < i (mod 4): the counts 0 to 3.
        for i in 0..4u32 {
            let record = data + 0x10 * i;
            for edge in 0..3u32 {
                let link = if edge < i % 4 { 0u16 } else { 0xffff };
                e.mem.set_u16(record + 6 + 2 * edge, link);
            }
        }
        vec![mesh, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn holder_differs() {
    Diff::new(entry!(
        0x006d_7a20,
        pathfind_cover_objects::holder_differs(Ptr, Ptr) -> bool
    ))
    .common()
    .plain(0x006d_7a20)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        let a = e.mem.alloc(8);
        let b = e.mem.alloc(8);
        e.mem.set_u32(a, case.word(0));
        e.mem.set_u32(b, case.word(1));
        vec![a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn assign_triangle_record() {
    Diff::new(entry!(
        0x006d_4ce0,
        pathfind_cover_objects::assign_triangle_record(Ptr, Ptr) -> Ptr
    ))
    .common()
    .plain(0x006d_4ce0)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        let this = e.mem.alloc(0x10);
        let other = e.mem.alloc(0x10);
        for off in 0..0x10u32 {
            e.mem.set_u8(this + off, 0xa5 ^ case.word(0) as u8);
            e.mem.set_u8(other + off, 0x5a ^ case.word(1) as u8);
        }
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn set_avoid_node_array() {
    Diff::new(entry!(
        0x006d_61e0,
        pathfind_cover_objects::set_avoid_node_array(Ptr, u32)
    ))
    .common()
    .plain(0x006d_61e0)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x0040_1970, |e, a| {
            log(e, 0x0040_1970, a[0]);
            ret(0)
        });
        e.register(0x0040_f6e0, |e, a| {
            log(e, 0x0040_f6e0, a[0]);
            ret(0)
        });
        let old = e.mem.alloc(0x20);
        let new = e.mem.alloc(0x20);
        for off in (0..0x20).step_by(4) {
            e.mem.set_u32(old + off, 0xaaaa_0000 ^ off);
            e.mem.set_u32(new + off, 0xbbbb_0000 ^ off);
        }
        let this = e.mem.alloc(0x100);
        for off in (0..0x100).step_by(4) {
            e.mem.set_u32(this + off, 0x1234_5678 ^ off);
        }
        let (held, given) = match case.word(0) {
            0 => (0, 0),
            1 => (old, 0),
            2 => (old, new),
            _ => (0, new),
        };
        e.mem.set_u32(this + 0x94, held);
        vec![this, given]
    })
    .run()
    .assert_same();
}

#[test]
fn avoid_node_array_assign() {
    Diff::new(entry!(
        0x006d_adb0,
        pathfind_cover_objects::avoid_node_array_assign(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006d_adb0)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x0040_1970, |e, a| {
            log(e, 0x0040_1970, a[0]);
            ret(0)
        });
        e.register(0x0040_f6e0, |e, a| {
            log(e, 0x0040_f6e0, a[0]);
            ret(0)
        });
        let old = e.mem.alloc(0x20);
        let new = e.mem.alloc(0x20);
        for off in (0..0x20).step_by(4) {
            e.mem.set_u32(old + off, 0xaaaa_0000 ^ off);
            e.mem.set_u32(new + off, 0xbbbb_0000 ^ off);
        }
        let slot = e.mem.alloc(8);
        let (held, given) = match case.word(0) {
            0 => (0, 0),
            1 => (old, 0),
            2 => (old, new),
            _ => (0, new),
        };
        e.mem.set_u32(slot, held);
        vec![slot, given]
    })
    .run()
    .assert_same();
}

#[test]
fn append_node() {
    Diff::new(entry!(
        0x0069_f920,
        pov_search_misc::append_node(Ptr, u32, u32) -> u32
    ))
    .common()
    .plain(0x0069_f920)
    .inputs(&[Input::Word, Input::Word, Input::Of(&[0, 1, 3])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x006e_8f80, |e, a| {
            log(e, 0x006e_8f80, a[1]);
            ret(a[0] + 0x100)
        });
        e.register(0x006e_6da0, |e, a| {
            log(e, 0x006e_6da0, a[0]);
            let flag = e.mem.u32(e.mem.u32(0x0300_2ff8));
            ret(if flag == 0 { a[1] } else { 0 })
        });
        e.register(0x006e_2280, |e, a| {
            log(e, 0x006e_2280, a[0]);
            log(e, 0x006e_2280 + 1, a[1]);
            ret(a[0])
        });
        let this = e.mem.alloc(0x30);
        let a = this + 0x20;
        let vt = vtable(e);
        e.mem.set_u32(a, vt);
        e.mem.set_u32(a + 4, 0);
        e.mem.set_u32(a + 8, case.word(2) & 3);
        e.mem.set_u32(a + 0xc, 0);
        let flag = e.mem.alloc(4);
        e.mem.set_u32(flag, case.word(2) & 1);
        e.mem.set_u32(0x0300_2ff8, flag);
        vec![this, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

/// Stands in for the rigid body's Havok entity getter: the entity, or null when the case's flag
/// word (held through the cell at 0x03002ff8) says so.
fn entity_stub(e: &mut Engine) {
    e.register(0x004a_e750, |e, a| {
        log(e, 0x004a_e750, a[0]);
        let flag = e.mem.u32(e.mem.u32(0x0300_2ff8));
        ret(if flag == 0 { 0x5000 } else { 0 })
    });
}

/// Stands in for one of the listener callees: logs the entity and the listener.
fn listener_stub(e: &mut Engine, addr: u32) {
    match addr {
        0x00c9_c5b0 => e.register(addr, |e, a| {
            log(e, 0x00c9_c5b0, a[0]);
            log(e, 0x00c9_c5b0 + 1, a[1]);
            ret(0)
        }),
        0x00c9_c700 => e.register(addr, |e, a| {
            log(e, 0x00c9_c700, a[0]);
            log(e, 0x00c9_c700 + 1, a[1]);
            ret(0)
        }),
        0x00c9_c670 => e.register(addr, |e, a| {
            log(e, 0x00c9_c670, a[0]);
            log(e, 0x00c9_c670 + 1, a[1]);
            ret(0)
        }),
        _ => e.register(addr, |e, a| {
            log(e, 0x00c9_c0f0, a[0]);
            log(e, 0x00c9_c0f0 + 1, a[1]);
            ret(0)
        }),
    }
}

/// The case's flag word in the cell at 0x03002ff8.
fn flag_cell(e: &mut Engine, flag: u32) {
    let cell = e.mem.alloc(4);
    e.mem.set_u32(cell, flag);
    e.mem.set_u32(0x0300_2ff8, cell);
}

#[test]
fn queue_obstacle_add() {
    Diff::new(entry!(
        0x006c_1c70,
        obstacle_listeners::queue_obstacle_add(Ptr, u32)
    ))
    .common()
    .plain(0x006c_1c70)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x006c_5ff0, |e, a| {
            log(e, 0x006c_5ff0, a[0]);
            log(e, 0x006c_5ff0 + 1, e.mem.u32(a[1]));
            ret(0)
        });
        vec![e.mem.alloc(0x128), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn queue_obstacle_remove() {
    Diff::new(entry!(
        0x006c_1c90,
        obstacle_listeners::queue_obstacle_remove(Ptr, u32)
    ))
    .common()
    .plain(0x006c_1c90)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x006c_5ff0, |e, a| {
            log(e, 0x006c_5ff0, a[0]);
            log(e, 0x006c_5ff0 + 1, e.mem.u32(a[1]));
            ret(0)
        });
        vec![e.mem.alloc(0x128), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn add_entity_listener() {
    Diff::new(entry!(
        0x006c_1da0,
        obstacle_listeners::add_entity_listener(Ptr, u32)
    ))
    .common()
    .plain(0x006c_1da0)
    .inputs(&[Input::Of(&[0, 1]), Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        entity_stub(e);
        listener_stub(e, 0x00c9_c5b0);
        flag_cell(e, case.word(0));
        vec![e.mem.alloc(8), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn add_activation_listener() {
    Diff::new(entry!(
        0x006c_1dd0,
        obstacle_listeners::add_activation_listener(Ptr, u32)
    ))
    .common()
    .plain(0x006c_1dd0)
    .inputs(&[Input::Of(&[0, 1]), Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        entity_stub(e);
        listener_stub(e, 0x00c9_c700);
        flag_cell(e, case.word(0));
        vec![e.mem.alloc(8), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn remove_entity_listener() {
    Diff::new(entry!(
        0x006c_1e40,
        obstacle_listeners::remove_entity_listener(Ptr, u32)
    ))
    .common()
    .plain(0x006c_1e40)
    .inputs(&[Input::Of(&[0, 1]), Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        entity_stub(e);
        listener_stub(e, 0x00c9_c670);
        flag_cell(e, case.word(0));
        vec![e.mem.alloc(8), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn remove_activation_listener() {
    Diff::new(entry!(
        0x006c_1e70,
        obstacle_listeners::remove_activation_listener(Ptr, u32)
    ))
    .common()
    .plain(0x006c_1e70)
    .inputs(&[Input::Of(&[0, 1]), Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        entity_stub(e);
        listener_stub(e, 0x00c9_c0f0);
        flag_cell(e, case.word(0));
        vec![e.mem.alloc(8), case.word(1)]
    })
    .run()
    .assert_same();
}

/// A manager block with both listener pointers from the case's word.
fn manager(e: &mut Engine, word: u32) -> u32 {
    let m = e.mem.alloc(0x128);
    e.mem.set_u32(m + 0x120, word.wrapping_mul(3));
    e.mem.set_u32(m + 0x124, word.wrapping_add(0x1000));
    m
}

#[test]
fn register_listeners() {
    Diff::new(entry!(
        0x006c_1d60,
        obstacle_listeners::register_listeners(Ptr, u32)
    ))
    .common()
    .plain(0x006c_1d60)
    .inputs(&[Input::Of(&[0, 1]), Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        entity_stub(e);
        listener_stub(e, 0x00c9_c5b0);
        listener_stub(e, 0x00c9_c700);
        flag_cell(e, case.word(0));
        vec![manager(e, case.word(1)), 0x501]
    })
    .run()
    .assert_same();
}

#[test]
fn unregister_listeners() {
    Diff::new(entry!(
        0x006c_1e00,
        obstacle_listeners::unregister_listeners(Ptr, u32)
    ))
    .common()
    .plain(0x006c_1e00)
    .inputs(&[Input::Of(&[0, 1]), Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        entity_stub(e);
        listener_stub(e, 0x00c9_c670);
        listener_stub(e, 0x00c9_c0f0);
        flag_cell(e, case.word(0));
        vec![manager(e, case.word(1)), 0x501]
    })
    .run()
    .assert_same();
}

#[test]
fn message_new() {
    Diff::new(entry!(
        0x006e_9c00,
        task_messages::message_new(Ptr, u32, u32) -> Ptr
    ))
    .common()
    .plain(0x006e_9c00)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x0055_9a40, |e, a| {
            log(e, 0x0055_9a40, a[0]);
            log(e, 0x0055_9a40 + 1, a[1]);
            e.mem.set_u32(a[0], a[1]);
            ret(0)
        });
        vec![e.mem.alloc(8), case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn message_copy() {
    Diff::new(entry!(
        0x006e_9c30,
        task_messages::message_copy(Ptr, Ptr) -> Ptr
    ))
    .common()
    .plain(0x006e_9c30)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x0055_9a40, |e, a| {
            log(e, 0x0055_9a40, a[0]);
            e.mem.set_u32(a[0], e.mem.u32(a[1]));
            ret(0)
        });
        let source = e.mem.alloc(8);
        e.mem.set_u32(source, case.word(0).wrapping_mul(3));
        e.mem.set_u32(source + 4, case.word(0).wrapping_add(0x77));
        vec![e.mem.alloc(8), source]
    })
    .run()
    .assert_same();
}

#[test]
fn debug_data_copy() {
    Diff::new(entry!(
        0x006e_9c60,
        task_messages::debug_data_copy(Ptr, Ptr) -> Ptr
    ))
    .common()
    .plain(0x006e_9c60)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x006e_5cc0, |e, a| {
            log(e, 0x006e_5cc0, a[0]);
            e.mem.set_u32(a[0], e.mem.u32(a[1]));
            ret(0)
        });
        let source = e.mem.alloc(8);
        e.mem.set_u32(source, case.word(0).wrapping_mul(5));
        e.mem.set_u32(source + 4, case.word(0).wrapping_add(0x99));
        vec![e.mem.alloc(8), source]
    })
    .run()
    .assert_same();
}

#[test]
fn task_data_set_cancelled() {
    Diff::new(entry!(
        0x006e_a330,
        task_messages::task_data_set_cancelled(Ptr)
    ))
    .common()
    .plain(0x006e_a330)
    .inputs(&[Input::Of(&[0, 1, 0xff])])
    .setup(|e, case| {
        stand_ins(e);
        let t = e.mem.alloc(8);
        e.mem.set_u8(t + 4, case.word(0) as u8);
        vec![t]
    })
    .run()
    .assert_same();
}

#[test]
fn set_incomplete() {
    Diff::new(entry!(
        0x006c_9fa0,
        builder_accessors::set_incomplete(u32, u8)
    ))
    .common()
    .plain(0x006c_9fa0)
    .inputs(&[Input::Of(&[0, 1, 0xff])])
    .setup(|e, case| {
        stand_ins(e);
        let s = e.mem.alloc(0x44);
        e.mem.set_u8(s + 0x40, 0);
        vec![s, u32::from(case.word(0) as u8)]
    })
    .run()
    .assert_same();
}

#[test]
fn first_tangent_uses_heading() {
    Diff::new(entry!(
        0x006c_a4c0,
        builder_accessors::first_tangent_uses_heading(u32) -> bool
    ))
    .common()
    .plain(0x006c_a4c0)
    .inputs(&[Input::Of(&[0, 1, 0xff])])
    .setup(|e, case| {
        stand_ins(e);
        let r = e.mem.alloc(0xa4);
        e.mem.set_u8(r + 0xa0, case.word(0) as u8);
        vec![r]
    })
    .run()
    .assert_same();
}

#[test]
fn initial_heading() {
    Diff::new(entry!(
        0x006c_a4e0,
        builder_accessors::initial_heading(u32) -> f32
    ))
    .common()
    .plain(0x006c_a4e0)
    .inputs(&[Input::F32])
    .float_sweep(FLOAT_SWEEP)
    .setup(|e, case| {
        stand_ins(e);
        let r = e.mem.alloc(0x94);
        e.mem.set_u32(r + 0x90, bits(case, 0));
        vec![r]
    })
    .run()
    .assert_same();
}

#[test]
fn node_has_flag_1() {
    Diff::new(entry!(
        0x006c_a830,
        builder_accessors::node_has_flag_1(u32) -> bool
    ))
    .common()
    .plain(0x006c_a830)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        let n = e.mem.alloc(4);
        e.mem.set_u32(n, case.word(0));
        vec![n]
    })
    .run()
    .assert_same();
}

#[test]
fn request_byte_a1() {
    Diff::new(entry!(
        0x006c_aa20,
        builder_accessors::request_byte_a1(u32) -> bool
    ))
    .common()
    .plain(0x006c_aa20)
    .inputs(&[Input::Of(&[0, 1, 0xff])])
    .setup(|e, case| {
        stand_ins(e);
        let r = e.mem.alloc(0xa4);
        e.mem.set_u8(r + 0xa1, case.word(0) as u8);
        vec![r]
    })
    .run()
    .assert_same();
}

#[test]
fn ray_cast_request_drop() {
    Diff::new(entry!(
        0x006c_b410,
        builder_accessors::ray_cast_request_drop(u32)
    ))
    .common()
    .plain(0x006c_b410)
    .inputs(&[Input::Flag])
    .setup(|e, _| {
        stand_ins(e);
        e.register(0x006c_f230, |e, a| {
            log(e, 0x006c_f230, a[0]);
            ret(0)
        });
        e.register(0x004f_f7e0, |e, a| {
            log(e, 0x004f_f7e0, a[0]);
            ret(0)
        });
        vec![e.mem.alloc(0x60)]
    })
    .run()
    .assert_same();
}

#[test]
fn ray_cast_path_new() {
    Diff::new(entry!(
        0x006c_b480,
        builder_accessors::ray_cast_path_new(u32) -> u32
    ))
    .common()
    .plain(0x006c_b480)
    .inputs(&[Input::Flag])
    .setup(|e, _| {
        stand_ins(e);
        vec![e.mem.alloc(0x20)]
    })
    .run()
    .assert_same();
}

#[test]
fn ray_cast_path_drop() {
    Diff::new(entry!(
        0x006c_b4a0,
        builder_accessors::ray_cast_path_drop(u32)
    ))
    .common()
    .plain(0x006c_b4a0)
    .inputs(&[Input::Flag])
    .setup(|e, _| {
        stand_ins(e);
        vec![e.mem.alloc(0x20)]
    })
    .run()
    .assert_same();
}

/// A manager impl block with the state word from the case.
fn impl_block(e: &mut Engine, state: u32) -> u32 {
    let m = e.mem.alloc(0xc40);
    e.mem.set_u32(m + 0x0c24, state);
    m
}

/// Stands in for the lock enter/leave pair: logs the tag.
fn lock_stubs(e: &mut Engine) {
    e.register(0x0045_38a0, |e, a| {
        log(e, 0x0045_38a0, a[1]);
        ret(0)
    });
    e.register(0x0045_38c0, |e, a| {
        log(e, 0x0045_38c0, a[0]);
        ret(0)
    });
}

#[test]
fn manager_pause() {
    Diff::new(entry!(0x006e_b310, manager_state::pause(Ptr)))
        .common()
        .plain(0x006e_b310)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 7])])
        .setup(|e, case| {
            stand_ins(e);
            lock_stubs(e);
            vec![impl_block(e, case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn manager_is_paused() {
    Diff::new(entry!(0x006e_b390, manager_state::is_paused(Ptr) -> bool))
        .common()
        .plain(0x006e_b390)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            stand_ins(e);
            vec![impl_block(e, case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn manager_resume() {
    Diff::new(entry!(0x006e_b3b0, manager_state::resume(Ptr)))
        .common()
        .plain(0x006e_b3b0)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 7])])
        .setup(|e, case| {
            stand_ins(e);
            lock_stubs(e);
            vec![impl_block(e, case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn manager_is_running() {
    Diff::new(entry!(0x006e_b420, manager_state::is_running(Ptr) -> bool))
        .common()
        .plain(0x006e_b420)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            stand_ins(e);
            vec![impl_block(e, case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn cancel_unless_complete() {
    Diff::new(entry!(
        0x006e_b670,
        manager_state::cancel_unless_complete(Ptr, u8)
    ))
    .common()
    .plain(0x006e_b670)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 0xff])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x004f_1540, |e, a| {
            log(e, 0x004f_1540, a[0]);
            ret(case_flag(e) & 1)
        });
        let this = e.mem.alloc(4);
        let cancellation = if case.word(0) == 0 {
            0
        } else {
            let c = e.mem.alloc(0x40);
            let vt = vtable(e);
            e.mem.set_u32(c, vt);
            c
        };
        e.mem.set_u32(this, cancellation);
        let cell = e.mem.alloc(4);
        e.mem.set_u32(0x0300_2ff8, cell);
        e.mem.set_u32(e.mem.u32(0x0300_2ff8), case.word(1));
        vec![this, u32::from(case.word(1) as u8)]
    })
    .run()
    .assert_same();
}

/// Reads the flag cell at 0x03002ff8.
fn case_flag(e: &mut Engine) -> u32 {
    e.mem.u32(e.mem.u32(0x0300_2ff8))
}

#[test]
fn try_read_lock() {
    Diff::new(entry!(
        0x006e_b790,
        manager_state::try_read_lock(Ptr) -> bool
    ))
    .common()
    .plain(0x006e_b790)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x00aa_6120, |e, a| {
            log(e, 0x00aa_6120, a[0]);
            ret(case_flag(e))
        });
        let m = impl_block(e, 0);
        let cell = e.mem.alloc(4);
        e.mem.set_u32(0x0300_2ff8, cell);
        e.mem.set_u32(e.mem.u32(0x0300_2ff8), case.word(0));
        vec![m]
    })
    .run()
    .assert_same();
}

#[test]
fn read_unlock() {
    Diff::new(entry!(0x006e_b7b0, manager_messages::read_unlock(Ptr)))
        .common()
        .plain(0x006e_b7b0)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            stand_ins(e);
            e.register(0x00aa_62c0, |e, a| {
                log(e, 0x00aa_62c0, a[0]);
                ret(0)
            });
            vec![e.mem.alloc(0xc40)]
        })
        .run()
        .assert_same();
}

#[test]
fn cancel_flag() {
    Diff::new(entry!(
        0x006e_b7d0,
        manager_messages::cancel_flag(Ptr) -> u8
    ))
    .common()
    .plain(0x006e_b7d0)
    .inputs(&[Input::Of(&[0, 1, 0xff])])
    .setup(|e, case| {
        stand_ins(e);
        let m = e.mem.alloc(0xc40);
        e.mem.set_u8(m + 0x0c34, case.word(0) as u8);
        vec![m]
    })
    .run()
    .assert_same();
}

#[test]
fn enqueue_message() {
    Diff::new(entry!(
        0x006e_b7f0,
        manager_messages::enqueue_message(Ptr, u32)
    ))
    .common()
    .plain(0x006e_b7f0)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x00ff_3000, |e, a| {
            log(e, 0x3000, a[0]);
            ret(0)
        });
        let m = e.mem.alloc(0xc40);
        let queue = m + 0x0c10;
        let vt = vtable(e);
        e.mem.set_u32(vt + 4, 0x00ff_3000);
        e.mem.set_u32(queue, vt);
        vec![m, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn build_path_message_new() {
    Diff::new(entry!(
        0x006e_b820,
        manager_messages::build_path_message_new(Ptr) -> Ptr
    ))
    .common()
    .plain(0x006e_b820)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x0045_d260, |e, a| {
            log(e, 0x0045_d260, a[1]);
            log(e, 0x0045_d260 + 1, a[2]);
            ret(0)
        });
        let m = e.mem.alloc(8);
        e.mem.set_u32(m, case.word(0));
        vec![m]
    })
    .run()
    .assert_same();
}

#[test]
fn stop_task() {
    Diff::new(entry!(0x006e_b850, manager_messages::stop_task(Ptr)))
        .common()
        .plain(0x006e_b850)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x006e_b890, |e, a| {
                log(e, 0x006e_b890, a[0]);
                log(e, 0x006e_b890 + 1, a[1]);
                ret(a[0])
            });
            let m = e.mem.alloc(4);
            let task = if case.word(0) == 0 { 0 } else { e.mem.alloc(4) };
            e.mem.set_u32(m, task);
            vec![m]
        })
        .run()
        .assert_same();
}

#[test]
fn deactivation_listener_new() {
    Diff::new(entry!(
        0x006c_00b0,
        obstacle_listener_ctors::deactivation_listener_new(Ptr) -> Ptr
    ))
    .common()
    .plain(0x006c_00b0)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x006c_0100, |e, a| {
            log(e, 0x006c_0100, a[0]);
            ret(a[0])
        });
        let o = e.mem.alloc(0x10);
        e.mem.set_u32(o, case.word(0));
        vec![o]
    })
    .run()
    .assert_same();
}

#[test]
fn removal_listener_new() {
    Diff::new(entry!(
        0x006c_0210,
        obstacle_listener_ctors::removal_listener_new(Ptr) -> Ptr
    ))
    .common()
    .plain(0x006c_0210)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x0061_f580, |e, a| {
            log(e, 0x0061_f580, a[0]);
            ret(a[0])
        });
        let o = e.mem.alloc(0x10);
        e.mem.set_u32(o, case.word(0));
        vec![o]
    })
    .run()
    .assert_same();
}

#[test]
fn removal_listener_drop() {
    Diff::new(entry!(
        0x006c_0260,
        obstacle_listener_ctors::removal_listener_drop(Ptr)
    ))
    .common()
    .plain(0x006c_0260)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x0055_4650, |e, a| {
            log(e, 0x0055_4650, a[0]);
            ret(0)
        });
        let o = e.mem.alloc(0x10);
        e.mem.set_u32(o, case.word(0));
        vec![o]
    })
    .run()
    .assert_same();
}

#[test]
fn removal_listener_scalar_delete() {
    Diff::new(entry!(
        0x006c_0230,
        obstacle_listener_ctors::removal_listener_scalar_delete(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006c_0230)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 0xffff_fffe])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x0055_4650, |e, a| {
            log(e, 0x0055_4650, a[0]);
            ret(0)
        });
        let o = e.mem.alloc(0x10);
        e.mem.set_u32(o, case.word(0));
        vec![o, case.word(1)]
    })
    .run()
    .assert_same();
}

/// Stands in for the ObstacleData callees: each logs its first word.
fn obstacle_data_stubs(e: &mut Engine) {
    e.register(0x0049_68b0, |e, a| {
        log(e, 0x0049_68b0, a[0]);
        ret(0)
    });
    e.register(0x0063_3c90, |e, a| {
        log(e, 0x0063_3c90, a[0]);
        log(e, 0x0063_3c90 + 1, a[1]);
        e.mem.set_u32(a[0], a[1]);
        ret(0)
    });
    e.register(0x0069_aee0, |e, a| {
        log(e, 0x0069_aee0, a[0]);
        ret(0)
    });
    e.register(0x0045_cec0, |e, a| {
        log(e, 0x0045_cec0, a[0]);
        ret(0)
    });
    e.register(0x0069_af10, |e, a| {
        log(e, 0x0069_af10, a[0]);
        ret(0)
    });
    e.register(0x0049_6910, |e, a| {
        log(e, 0x0049_6910, a[0]);
        ret(0)
    });
    e.register(0x00aa_1460, |e, a| {
        log(e, 0x00aa_1460, a[0]);
        log(e, 0x00aa_1460 + 1, a[1]);
        ret(0)
    });
}

#[test]
fn obstacle_data_new() {
    Diff::new(entry!(
        0x006c_23c0,
        obstacle_data::obstacle_data_new(Ptr) -> Ptr
    ))
    .common()
    .plain(0x006c_23c0)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        obstacle_data_stubs(e);
        let o = e.mem.alloc(0x8c);
        e.mem.set_u32(o, case.word(0));
        vec![o]
    })
    .run()
    .assert_same();
}

#[test]
fn obstacle_data_drop() {
    Diff::new(entry!(0x006c_24d0, obstacle_data::obstacle_data_drop(Ptr)))
        .common()
        .plain(0x006c_24d0)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            obstacle_data_stubs(e);
            let o = e.mem.alloc(0x8c);
            e.mem.set_u32(o, case.word(0));
            vec![o]
        })
        .run()
        .assert_same();
}

#[test]
fn obstacle_data_scalar_delete() {
    Diff::new(entry!(
        0x006c_2490,
        obstacle_data::obstacle_data_scalar_delete(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006c_2490)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 0xffff_fffe])])
    .setup(|e, case| {
        stand_ins(e);
        obstacle_data_stubs(e);
        let o = e.mem.alloc(0x8c);
        e.mem.set_u32(o, case.word(0));
        vec![o, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn cell_array_base_new() {
    Diff::new(entry!(
        0x006c_7530,
        search::cell_array_base_new(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .plain(0x006c_7530)
    .inputs(&[Input::Flag])
    .setup(|e, _| {
        stand_ins(e);
        vec![array(e, 0x77, 0x77, 0x77)]
    })
    .run()
    .assert_same();
}

#[test]
fn construct_16s() {
    Diff::new(entry!(0x006d_bcf0, search::construct_16s(Ptr, u32, u32)))
        .common()
        .plain(0x006d_bcf0)
        .inputs(&[Input::Of(SIZES)])
        .setup(|e, case| {
            stand_ins(e);
            let block = e.mem.alloc(0x80);
            vec![0x1000, block, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn hide_search_new() {
    Diff::new(entry!(0x006a_9cb0, search::hide_search_new(Ptr) -> Ptr))
        .common()
        .plain(0x006a_9cb0)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            stand_ins(e);
            let s = e.mem.alloc(0x20d0);
            for i in 0..0x834 {
                e.mem.set_u32(s + 4 * i, 0x6b6b_6b6b);
            }
            vec![s]
        })
        .run()
        .assert_same();
}

/// The destructor-body object of `run_006919a0`: a vtable word, the bucket count zero (the
/// clean-up walks no buckets) and the block word `0x7000` (released through a logged stand-in).
fn dtor_body_object(e: &mut Engine) -> u32 {
    e.register(0x00aa_10f0, |_, a| ret(a[0]));
    let a = e.mem.alloc(0x10);
    e.mem.set_u32(a, 0x6b6b_6b6b);
    e.mem.set_u32(a + 4, 0);
    e.mem.set_u32(a + 8, 0x7000);
    e.mem.set_u32(a + 0xc, 0x6b6b_6b6b);
    a
}

#[test]
fn array_dtor() {
    Diff::new(entry!(0x0069_19a0, search::array_dtor(Ptr)))
        .common()
        .plain(0x0069_19a0)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            stand_ins(e);
            vec![dtor_body_object(e)]
        })
        .run()
        .assert_same();
}

#[test]
fn array_dtor_body() {
    Diff::new(entry!(0x0069_1a00, search::array_dtor_body(Ptr)))
        .common()
        .plain(0x0069_1a00)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            stand_ins(e);
            vec![dtor_body_object(e)]
        })
        .run()
        .assert_same();
}

// ---- NavMeshObstacleManager queues and bookkeeping ----

/// The case's cells the obstacle-manager stubs read.
const OM_CELL_MAP: u32 = 0x0300_2ff0;
const OM_CELL_ACTIVE: u32 = 0x0300_2ff4;
const OM_CELL_OVERLAP: u32 = 0x0300_2ff8;
const OM_CELL_PREPARED: u32 = 0x0300_2ffc;

/// Stands in for the obstacle manager's direct callees: each logs its words; the map lookup, the
/// rigid-body activity and the overlap query read the case's cells.
fn obstacle_manager_stubs(e: &mut Engine) {
    navmeshes_clear_stand_in(e);
    e.register(0x0063_3c90, |e, a| {
        log(e, 0x0063_3c90, a[0]);
        log(e, 0x0063_3c90 + 1, a[1]);
        e.mem.set_u32(a[0], a[1]);
        ret(0)
    });
    e.register(0x0045_cec0, |e, a| {
        log(e, 0x0045_cec0, a[0]);
        ret(0)
    });
    e.register(0x0055_9a40, |e, a| {
        log(e, 0x0055_9a40, a[0]);
        log(e, 0x0055_9a40 + 1, a[1]);
        let value = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], value);
        ret(0)
    });
    e.register(0x0066_b0d0, |e, a| {
        log(e, 0x0066_b0d0, a[0]);
        log(e, 0x0066_b0d0 + 1, a[1]);
        e.mem.set_u32(a[0], a[1]);
        ret(0)
    });
    e.register(0x005a_e3d0, |e, a| {
        log(e, 0x005a_e3d0, a[0]);
        log(e, 0x005a_e3d0 + 1, e.mem.u32(a[1]));
        ret(0)
    });
    e.register(0x007c_b2e0, |e, a| {
        log(e, 0x007c_b2e0, a[0]);
        log(e, 0x007c_b2e0 + 1, e.mem.u32(a[1]));
        ret(0)
    });
    e.register(0x006c_62d0, |e, a| {
        log(e, 0x006c_62d0, a[0]);
        log(e, 0x006c_62d0 + 1, a[1]);
        log(e, 0x006c_62d0 + 2, a[2]);
        if e.mem.u32(OM_CELL_MAP) != 0 {
            let prepared = e.mem.u32(OM_CELL_PREPARED);
            e.mem.set_u32(a[2], prepared);
            ret(1)
        } else {
            ret(0)
        }
    });
    e.register(0x006c_6920, |e, a| {
        log(e, 0x006c_6920, a[0]);
        log(e, 0x006c_6920 + 1, a[1]);
        log(e, 0x006c_6920 + 2, a[2]);
        ret(0)
    });
    e.register(0x0040_5430, |e, a| {
        log(e, 0x0040_5430, a[0]);
        log(e, 0x0040_5430 + 1, a[1]);
        ret(0)
    });
    e.register(0x00aa_13e0, |e, a| {
        log(e, 0x00aa_13e0, a[0]);
        let memory = e.mem.alloc(a[0]);
        ret(memory)
    });
    e.register(0x006c_34f0, |e, a| {
        log(e, 0x006c_34f0, a[0]);
        log(e, 0x006c_34f0 + 1, a[1]);
        ret(0)
    });
    e.register(0x0056_09b0, |e, a| {
        log(e, 0x0056_09b0, a[0]);
        ret(e.mem.u32(OM_CELL_ACTIVE))
    });
    e.register(0x006c_3440, |e, a| {
        log(e, 0x006c_3440, a[0]);
        ret(0)
    });
    e.register(0x006c_2650, |e, a| {
        log(e, 0x006c_2650, a[0]);
        ret(0)
    });
    e.register(0x006c_5b20, |e, a| {
        log(e, 0x006c_5b20, a[0]);
        log(e, 0x006c_5b20 + 1, a[1]);
        ret(0)
    });
    e.register(0x006c_5c50, |e, a| {
        log(e, 0x006c_5c50, a[0]);
        log(e, 0x006c_5c50 + 1, a[1]);
        ret(0)
    });
    e.register(0x0076_b610, |e, a| {
        log(e, 0x0076_b610, a[0]);
        ret(u32::from(e.mem.u32(a[0] + 8) == 0))
    });
    e.register(0x006c_6c60, |e, a| {
        log(e, 0x006c_6c60, a[0]);
        e.mem.set_u32(a[0] + 4, 0);
        e.mem.set_u32(a[0] + 8, 0);
        e.mem.set_u32(a[0] + 0xc, 0);
        ret(0)
    });
    e.register(0x006c_6ce0, |e, a| {
        log(e, 0x006c_6ce0, a[0]);
        ret(0)
    });
    e.register(0x006c_2050, |e, a| {
        log(e, 0x006c_2050, a[0]);
        log(e, 0x006c_2050 + 1, a[1]);
        overlapping_navmeshes(e, a[1], e.mem.u32(OM_CELL_OVERLAP))
    });
    e.register(0x006c_5ef0, |e, a| {
        log(e, 0x006c_5ef0, a[0]);
        log(e, 0x006c_5ef0 + 1, a[1]);
        ret(0x9000)
    });
    e.register(0x006c_7a30, |e, a| {
        log(e, 0x006c_7a30, a[0]);
        log(e, 0x006c_7a30 + 1, a[1]);
        log(e, 0x006c_7a30 + 2, a[2]);
        ret(0)
    });
    // The callees the plain-listed functions reach.
    e.register(0x004a_e750, |e, a| {
        log(e, 0x004a_e750, a[0]);
        ret(0)
    });
    e.register(0x006c_5ff0, |e, a| {
        log(e, 0x006c_5ff0, a[0]);
        log(e, 0x006c_5ff0 + 1, e.mem.u32(a[1]));
        ret(0)
    });
    e.register(0x0049_68b0, |e, a| {
        log(e, 0x0049_68b0, a[0]);
        ret(0)
    });
    e.register(0x006c_6160, |e, a| {
        log(e, 0x006c_6160, a[0]);
        ret(0)
    });
    e.register(0x0082_2510, |e, a| {
        log(e, 0x0082_2510, a[0]);
        log(e, 0x0082_2510 + 1, a[1]);
        ret(0)
    });
    e.register(0x004a_4460, |e, a| {
        log(e, 0x004a_4460, a[0]);
        ret(1)
    });
}

/// A manager block of `0x1a4` bytes with the case's draw flag and fixed listener pointers.
fn obstacle_manager(e: &mut Engine, draw: u8) -> u32 {
    let m = e.mem.alloc(0x1a4);
    e.mem.set_u8(m + 0x198, draw);
    e.mem.set_u32(m + 0x120, 0x1111);
    e.mem.set_u32(m + 0x124, 0x2222);
    m
}

/// An `ObstacleData` block: a rigid-body cell holding `0x5000 + index`, the active flag and
/// `navmeshes` (0 to 2) recorded `NavMeshInfo`s (`0x6000 + 0x10 * index + k`). `Navmeshes` is the
/// `BSSimpleArray<NavMeshInfo*>` embedded at +0x78 (vtable, data +0x7c, size +0x80, capacity
/// +0x84), as both versions read it, so the loops over the record run.
fn obstacle_data_block(e: &mut Engine, index: u32, active: u8, navmeshes: u32) -> u32 {
    let o = e.mem.alloc(0x8c);
    let rb = e.mem.alloc(4);
    e.mem.set_u32(rb, 0x5000 + index);
    e.mem.set_u32(o + 0x0c, rb);
    e.mem.set_u8(o + 0x74, active);
    let data = e.mem.alloc(8);
    for k in 0..navmeshes {
        e.mem.set_u32(data + 4 * k, 0x6000 + 0x10 * index + k);
    }
    let vt = vtable(e);
    e.mem.set_u32(o + 0x78, vt);
    e.mem.set_u32(o + 0x7c, data);
    e.mem.set_u32(o + 0x80, navmeshes);
    e.mem.set_u32(o + 0x84, 2);
    o
}

/// A prepared `ReferenceObstacleArray` of two obstacles (`(active, navmeshes)` each, as
/// [`obstacle_data_block`]), put in the map stand-in's `cell`. Its `Obstacles` is the
/// `BSSimpleArray<NiPointer<ObstacleData>>` embedded at +0x0c (vtable, data, size, capacity), each
/// element the obstacle itself, as both versions read it, so the per-obstacle loops run.
fn reference_obstacle_array(e: &mut Engine, cell: u32, obstacles: [(u8, u32); 2]) -> u32 {
    let data = e.mem.alloc(8);
    for (i, (active, navmeshes)) in (0..).zip(obstacles) {
        let o = obstacle_data_block(e, i, active, navmeshes);
        e.mem.set_u32(data + 4 * i, o);
    }
    let parr = e.mem.alloc(0x1c);
    let vt = vtable(e);
    e.mem.set_u32(parr + 0x0c, vt);
    e.mem.set_u32(parr + 0x10, data);
    e.mem.set_u32(parr + 0x14, 2);
    e.mem.set_u32(parr + 0x18, 2);
    e.mem.set_u32(parr + 8, 0x44);
    e.mem.set_u32(cell, parr);
    parr
}

/// The overlap query's (`006c2050`) answer: `count` navmeshes (their info at +0x104 is
/// `0x777 + k`) put in the found array, true; none, false.
fn overlapping_navmeshes(e: &mut Engine, found: u32, count: u32) -> Ret {
    if count == 0 {
        return ret(0);
    }
    let data = e.mem.alloc(4 * count);
    for k in 0..count {
        let navmesh = e.mem.alloc(0x108);
        e.mem.set_u32(navmesh + 0x104, 0x777 + k);
        e.mem.set_u32(data + 4 * k, navmesh);
    }
    e.mem.set_u32(found + 4, data);
    e.mem.set_u32(found + 8, count);
    e.mem.set_u32(found + 0xc, count);
    ret(1)
}

/// The `Navmeshes` clear (`BSSimpleArray::Clear`, the dispatch family's, which no obstacle test
/// names): logged, and the size set to 0.
fn navmeshes_clear_stand_in(e: &mut Engine) {
    e.register(0x0084_54f0, |e, a| {
        log(e, 0x0084_54f0, a[0]);
        log(e, 0x0084_54f0 + 1, a[1]);
        e.mem.set_u32(a[0] + 8, 0);
        ret(0)
    });
}

#[test]
fn queue_navmesh_enable() {
    Diff::new(entry!(
        0x006c_1130,
        obstacle_manager::queue_navmesh_enable(Ptr, u32)
    ))
    .common()
    .plain(0x006c_1130)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x005a_e3d0, |e, a| {
            log(e, 0x005a_e3d0, a[0]);
            log(e, 0x005a_e3d0 + 1, e.mem.u32(a[1]));
            ret(0)
        });
        vec![e.mem.alloc(0x1a4), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn queue_navmesh_disable() {
    Diff::new(entry!(
        0x006c_1150,
        obstacle_manager::queue_navmesh_disable(Ptr, u32)
    ))
    .common()
    .plain(0x006c_1150)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x005a_e3d0, |e, a| {
            log(e, 0x005a_e3d0, a[0]);
            log(e, 0x005a_e3d0 + 1, e.mem.u32(a[1]));
            ret(0)
        });
        vec![e.mem.alloc(0x1a4), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn request_update_all() {
    Diff::new(entry!(
        0x006c_1170,
        obstacle_manager::request_update_all(Ptr)
    ))
    .common()
    .plain(0x006c_1170)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        stand_ins(e);
        let m = e.mem.alloc(0x1a4);
        e.mem.set_u8(m + 0x18, case.word(0) as u8);
        vec![m]
    })
    .run()
    .assert_same();
}

#[test]
fn add_reference_obstacles() {
    Diff::new(entry!(
        0x006c_1190,
        obstacle_manager::add_reference_obstacles(Ptr, u32)
    ))
    .common()
    .plain(0x006c_1190)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        obstacle_manager_stubs(e);
        e.mem.set_u32(OM_CELL_MAP, case.word(0));
        e.mem.set_u32(OM_CELL_ACTIVE, case.word(1));
        e.mem.set_u32(OM_CELL_OVERLAP, case.word(2));
        let manager = obstacle_manager(e, case.word(3) as u8);
        reference_obstacle_array(e, OM_CELL_PREPARED, [(1, 0), (0, 1)]);
        let reference = e.mem.alloc(0x20);
        e.mem.set_u32(reference + 0xc, 0x44);
        vec![manager, reference]
    })
    .run()
    .assert_same();
}

#[test]
fn remove_reference_obstacles() {
    Diff::new(entry!(
        0x006c_1590,
        obstacle_manager::remove_reference_obstacles(Ptr, u32)
    ))
    .common()
    .plain(0x006c_1590)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        obstacle_manager_stubs(e);
        e.mem.set_u32(OM_CELL_MAP, case.word(0));
        let manager = obstacle_manager(e, case.word(2) as u8);
        // The two obstacles record 0+2, 1+1 or 2+0 navmeshes: an empty record skips the queueing.
        let navmeshes = case.word(1);
        reference_obstacle_array(e, OM_CELL_PREPARED, [(1, navmeshes), (0, 2 - navmeshes)]);
        vec![manager, 0x44]
    })
    .run()
    .assert_same();
}

#[test]
fn reregister_obstacle() {
    Diff::new(entry!(
        0x006c_1760,
        obstacle_manager::reregister_obstacle(Ptr, u32)
    ))
    .common()
    .plain(0x006c_1760)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        obstacle_manager_stubs(e);
        e.mem.set_u32(OM_CELL_OVERLAP, case.word(1));
        let manager = obstacle_manager(e, case.word(2) as u8);
        let o = obstacle_data_block(e, 0, case.word(0) as u8, case.word(3));
        let slot = e.mem.alloc(4);
        e.mem.set_u32(slot, o);
        vec![manager, slot]
    })
    .run()
    .assert_same();
}

#[test]
fn flee_search_new() {
    Diff::new(entry!(0x006a_9200, search::flee_search_new(Ptr) -> Ptr))
        .common()
        .plain(0x006a_9200)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            stand_ins(e);
            let s = e.mem.alloc(0x2090);
            for i in 0..0x824 {
                e.mem.set_u32(s + 4 * i, 0x6b6b_6b6b);
            }
            vec![s]
        })
        .run()
        .assert_same();
}

#[test]
fn flee_dtor() {
    Diff::new(entry!(0x006a_92c0, search::flee_dtor(Ptr)))
        .common()
        .plain(0x006a_92c0)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            stand_ins(e);
            // The `AStarSearch` destructor the body calls runs as a logged stand-in.
            e.register(0x006a_7bc0, |_, a| ret(a[0]));
            let s = e.mem.alloc(0x10);
            e.mem.set_u32(s, 0x6b6b_6b6b);
            vec![s]
        })
        .run()
        .assert_same();
}

#[test]
fn flee_deleting_dtor() {
    Diff::new(entry!(
        0x006a_9290,
        search::flee_deleting_dtor(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006a_9290)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x006a_7bc0, |_, a| ret(a[0]));
        e.register(0x0040_1030, |_, _| ret(0));
        let s = e.mem.alloc(0x10);
        e.mem.set_u32(s, 0x6b6b_6b6b);
        vec![s, case.word(0)]
    })
    .run()
    .assert_same();
}

// ---- NavMeshObstacleManager door handlers, reference replacement, node-tree builders ----

/// The case's cells the obstacle-ops stubs read.
const OP_MAP: u32 = 0x0300_2fe0;
const OP_PREPARED: u32 = 0x0300_2fe4;
const OP_OVERLAP: u32 = 0x0300_2fe8;
const OP_ACTIVE: u32 = 0x0300_2fec;
const OP_FORM_TYPE: u32 = 0x0300_2ff0;
const OP_SLIDING: u32 = 0x0300_2ff4;
const OP_MOTION: u32 = 0x0300_2ff8;
const OP_RIGID: u32 = 0x0300_2ffc;
const OP_COLLISION: u32 = 0x0300_2f10;
const OP_CHILD_COUNT: u32 = 0x0300_2f14;
const OP_CHILD0: u32 = 0x0300_2f18;
const OP_CHILD1: u32 = 0x0300_2f1c;
const OP_CONTAINS: u32 = 0x0300_2f20;
/// The collision object of the first child (`OP_COLLISION` is the root's).
const OP_CHILD_COLLISION: u32 = 0x0300_2f40;
/// A vtable slot stand-in that returns null (a node with no children).
const VT_NULL: u32 = 0x00ff_2020;
/// A vtable slot stand-in that returns the children object in the `OP_CHILDREN` cell.
const VT_CHILDREN: u32 = 0x00ff_2010;
const OP_CHILDREN: u32 = 0x0300_2f24;

/// Stands in for the obstacle-ops callees: each logs its words; the queries read the case's
/// cells.
fn obstacle_ops_stubs(e: &mut Engine) {
    navmeshes_clear_stand_in(e);
    e.register(0x0063_3c90, |e, a| {
        log(e, 0x0063_3c90, a[0]);
        log(e, 0x0063_3c90 + 1, a[1]);
        e.mem.set_u32(a[0], a[1]);
        ret(0)
    });
    e.register(0x0045_cec0, |e, a| {
        log(e, 0x0045_cec0, a[0]);
        ret(0)
    });
    e.register(0x0055_9a40, |e, a| {
        log(e, 0x0055_9a40, a[0]);
        log(e, 0x0055_9a40 + 1, a[1]);
        let value = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], value);
        ret(0)
    });
    e.register(0x0066_b0d0, |e, a| {
        log(e, 0x0066_b0d0, a[0]);
        log(e, 0x0066_b0d0 + 1, a[1]);
        e.mem.set_u32(a[0], a[1]);
        ret(0)
    });
    e.register(0x005a_e3d0, |e, a| {
        log(e, 0x005a_e3d0, a[0]);
        log(e, 0x005a_e3d0 + 1, e.mem.u32(a[1]));
        ret(0)
    });
    e.register(0x007c_b2e0, |e, a| {
        log(e, 0x007c_b2e0, a[0]);
        log(e, 0x007c_b2e0 + 1, e.mem.u32(a[1]));
        ret(0)
    });
    e.register(0x0090_5330, |e, a| {
        log(e, 0x0090_5330, a[0]);
        log(e, 0x0090_5330 + 1, e.mem.u32(a[1]));
        ret(0)
    });
    e.register(0x005f_65d0, |e, a| {
        log(e, 0x005f_65d0, a[0]);
        log(e, 0x005f_65d0 + 1, e.mem.u32(a[1]));
        // Bit 0 answers for the reference, bit 1 for its form id (0x44): the door lists apart.
        let bit = u32::from(e.mem.u32(a[1]) == 0x44);
        ret((e.mem.u32(OP_CONTAINS) >> bit) & 1)
    });
    e.register(0x006c_62d0, |e, a| {
        log(e, 0x006c_62d0, a[0]);
        log(e, 0x006c_62d0 + 1, a[1]);
        log(e, 0x006c_62d0 + 2, a[2]);
        if e.mem.u32(OP_MAP) != 0 {
            let prepared = e.mem.u32(OP_PREPARED);
            e.mem.set_u32(a[2], prepared);
            ret(1)
        } else {
            ret(0)
        }
    });
    e.register(0x0040_5430, |e, a| {
        log(e, 0x0040_5430, a[0]);
        log(e, 0x0040_5430 + 1, a[1]);
        ret(0)
    });
    e.register(0x00aa_13e0, |e, a| {
        log(e, 0x00aa_13e0, a[0]);
        let memory = e.mem.alloc(a[0]);
        ret(memory)
    });
    e.register(0x00aa_1460, |e, a| {
        log(e, 0x00aa_1460, a[0]);
        log(e, 0x00aa_1460 + 1, a[1]);
        ret(0)
    });
    e.register(0x0056_09b0, |e, a| {
        log(e, 0x0056_09b0, a[0]);
        ret(e.mem.u32(OP_ACTIVE))
    });
    e.register(0x006c_3440, |e, a| {
        log(e, 0x006c_3440, a[0]);
        ret(0)
    });
    e.register(0x006c_5b20, |e, a| {
        log(e, 0x006c_5b20, a[0]);
        log(e, 0x006c_5b20 + 1, a[1]);
        ret(0)
    });
    e.register(0x006c_5c50, |e, a| {
        log(e, 0x006c_5c50, a[0]);
        log(e, 0x006c_5c50 + 1, a[1]);
        ret(0)
    });
    e.register(0x006c_3520, |e, a| {
        log(e, 0x006c_3520, a[0]);
        log(e, 0x006c_3520 + 1, a[1]);
        ret(0)
    });
    e.register(0x006c_61b0, |e, a| {
        log(e, 0x006c_61b0, a[0]);
        log(e, 0x006c_61b0 + 1, a[1]);
        ret(0)
    });
    e.register(0x006c_6c60, |e, a| {
        log(e, 0x006c_6c60, a[0]);
        e.mem.set_u32(a[0] + 4, 0);
        e.mem.set_u32(a[0] + 8, 0);
        e.mem.set_u32(a[0] + 0xc, 0);
        ret(0)
    });
    e.register(0x006c_6ce0, |e, a| {
        log(e, 0x006c_6ce0, a[0]);
        ret(0)
    });
    e.register(0x006c_2050, |e, a| {
        log(e, 0x006c_2050, a[0]);
        log(e, 0x006c_2050 + 1, a[1]);
        overlapping_navmeshes(e, a[1], e.mem.u32(OP_OVERLAP))
    });
    e.register(0x006c_5ef0, |e, a| {
        log(e, 0x006c_5ef0, a[0]);
        log(e, 0x006c_5ef0 + 1, a[1]);
        ret(0x9000)
    });
    e.register(0x006c_7a30, |e, a| {
        log(e, 0x006c_7a30, a[0]);
        log(e, 0x006c_7a30 + 1, a[1]);
        log(e, 0x006c_7a30 + 2, a[2]);
        ret(0)
    });
    // The door test's callees.
    e.register(0x0040_1170, |e, a| {
        log(e, 0x0040_1170, a[0]);
        ret(e.mem.u32(OP_FORM_TYPE))
    });
    e.register(0x0051_8080, |e, a| {
        log(e, 0x0051_8080, a[0]);
        ret(e.mem.u32(OP_SLIDING))
    });
    // The node-tree callees.
    e.register(0x0043_b610, |e, a| {
        log(e, 0x0043_b610, a[0]);
        if a[0] != 0 && a[0] == e.mem.u32(OP_CHILD0) {
            ret(e.mem.u32(OP_CHILD_COLLISION))
        } else {
            ret(e.mem.u32(OP_COLLISION))
        }
    });
    e.register(0x006f_a820, |e, a| {
        log(e, 0x006f_a820, a[0]);
        ret(e.mem.u32(OP_RIGID))
    });
    e.register(0x0043_b4f0, |e, a| {
        log(e, 0x0043_b4f0, a[0]);
        log(e, 0x0043_b4f0 + 1, a[1]);
        ret(0x7000)
    });
    e.register(0x0043_b4d0, |e, a| {
        log(e, 0x0043_b4d0, a[0]);
        ret(e.mem.u32(OP_MOTION))
    });
    e.register(0x0043_b480, |e, a| {
        log(e, 0x0043_b480, a[0]);
        ret(e.mem.u32(OP_CHILD_COUNT))
    });
    e.register(0x0045_3470, |e, a| {
        log(e, 0x0045_3470, a[0]);
        ret(e.mem.u32(OP_CHILD_COUNT))
    });
    e.register(0x0043_b4a0, |e, a| {
        log(e, 0x0043_b4a0, a[0]);
        log(e, 0x0043_b4a0 + 1, a[1]);
        if a[1] == 0 {
            ret(e.mem.u32(OP_CHILD0))
        } else {
            ret(e.mem.u32(OP_CHILD1))
        }
    });
    e.register(VT_NULL, |_, _| ret(0));
    e.register(VT_CHILDREN, |e, _| ret(e.mem.u32(OP_CHILDREN)));
    // The callees the plain-listed functions reach.
    e.register(0x004a_e750, |e, a| {
        log(e, 0x004a_e750, a[0]);
        ret(0)
    });
    e.register(0x006c_5ff0, |e, a| {
        log(e, 0x006c_5ff0, a[0]);
        log(e, 0x006c_5ff0 + 1, e.mem.u32(a[1]));
        ret(0)
    });
    e.register(0x0049_68b0, |e, a| {
        log(e, 0x0049_68b0, a[0]);
        ret(0)
    });
    e.register(0x0049_6910, |e, a| {
        log(e, 0x0049_6910, a[0]);
        ret(0)
    });
    e.register(0x0069_aee0, |e, a| {
        log(e, 0x0069_aee0, a[0]);
        ret(0)
    });
    e.register(0x0069_af10, |e, a| {
        log(e, 0x0069_af10, a[0]);
        ret(0)
    });
    e.register(0x0082_2510, |e, a| {
        log(e, 0x0082_2510, a[0]);
        log(e, 0x0082_2510 + 1, a[1]);
        ret(0)
    });
    e.register(0x004a_4460, |e, a| {
        log(e, 0x004a_4460, a[0]);
        ret(1)
    });
    e.register(0x0062_0b80, |e, a| {
        log(e, 0x0062_0b80, a[0]);
        ret(e.mem.u32(a[0] + 8))
    });
}

/// A manager block of `0x1a4` bytes with the case's draw flag.
fn ops_manager(e: &mut Engine, draw: u8) -> u32 {
    let m = e.mem.alloc(0x1a4);
    e.mem.set_u8(m + 0x198, draw);
    e.mem.set_u32(m + 0x120, 0x1111);
    e.mem.set_u32(m + 0x124, 0x2222);
    m
}

/// A prepared `ReferenceObstacleArray` of two obstacles in the map cell ([`reference_obstacle_array`]):
/// the first active, recording `navmeshes` navmeshes, the second inactive, recording 1.
fn ops_prepared_array(e: &mut Engine, navmeshes: u32) -> u32 {
    reference_obstacle_array(e, OP_PREPARED, [(1, navmeshes), (0, 1)])
}

/// A reference block: form id `0x44` at `+0xc`, a base form at `+0x20`.
fn ops_reference(e: &mut Engine) -> u32 {
    let reference = e.mem.alloc(0x24);
    e.mem.set_u32(reference + 0xc, 0x44);
    let form = e.mem.alloc(8);
    e.mem.set_u32(reference + 0x20, form);
    reference
}

/// Maps the obstacle setting's page and turns the setting on (the real `006c0c30`/`006c0c80`
/// read it through `00408d60`).
fn ops_obstacles_enabled(e: &mut Engine) {
    e.map(0x011d_7000, 0x1000);
    e.mem.set_u32(0x011d_73e8, 0x011d_73f0);
    e.mem.set_u8(0x011d_73f0, 1);
}

/// A node with a fresh vtable (slot `0x0c` overridden to `VT_NULL` when `children` is false).
fn ops_node(e: &mut Engine, children: bool) -> u32 {
    let node = e.mem.alloc(0x20);
    let vt = vtable(e);
    if children {
        e.mem.set_u32(vt + 0xc, VT_CHILDREN);
    } else {
        e.mem.set_u32(vt + 0xc, VT_NULL);
    }
    e.mem.set_u32(node, vt);
    node
}

#[test]
fn door_opened() {
    Diff::new(entry!(0x006c_0dc0, obstacle_ops::door_opened(Ptr, u32)))
        .common()
        .plain(0x006c_0dc0)
        .inputs(&[
            Input::Of(&[0, 0x1c]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            obstacle_ops_stubs(e);
            ops_obstacles_enabled(e);
            e.mem.set_u32(OP_FORM_TYPE, case.word(0));
            e.mem.set_u32(OP_SLIDING, case.word(1));
            e.mem.set_u32(OP_CONTAINS, case.word(2));
            e.mem.set_u32(OP_MAP, case.word(3));
            vec![ops_manager(e, 0), ops_reference(e)]
        })
        .run()
        .assert_same();
}

#[test]
fn door_gone() {
    Diff::new(entry!(0x006c_1060, obstacle_ops::door_gone(Ptr, u32)))
        .common()
        .plain(0x006c_1060)
        .inputs(&[
            Input::Of(&[0, 0x1c]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            obstacle_ops_stubs(e);
            ops_obstacles_enabled(e);
            e.mem.set_u32(OP_FORM_TYPE, case.word(0));
            e.mem.set_u32(OP_SLIDING, case.word(1));
            e.mem.set_u32(OP_CONTAINS, case.word(2));
            vec![ops_manager(e, 0), ops_reference(e)]
        })
        .run()
        .assert_same();
}

#[test]
fn replace_reference_obstacles() {
    Diff::new(entry!(
        0x006c_1920,
        obstacle_ops::replace_reference_obstacles(Ptr, u32, u32) -> bool
    ))
    .common()
    .plain(0x006c_1920)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        obstacle_ops_stubs(e);
        e.mem.set_u32(OP_MAP, case.word(0));
        e.mem.set_u32(OP_OVERLAP, case.word(1));
        let manager = ops_manager(e, case.word(2) as u8);
        ops_prepared_array(e, case.word(3));
        vec![manager, 0x44, 0xabcd]
    })
    .run()
    .assert_same();
}

#[test]
fn collect_node_obstacles() {
    Diff::new(entry!(
        0x006c_2210,
        obstacle_ops::collect_node_obstacles(u32, u32) -> bool
    ))
    .common()
    .plain(0x006c_2210)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2, 4, 0x0a, 0x14, 0x1c]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        obstacle_ops_stubs(e);
        // A collision object whose rigid body has no Havok object (word at +8 is 0), so
        // `006c2650` stops early.
        let rigid = e.mem.alloc(0x10);
        e.mem
            .set_u32(OP_COLLISION, if case.word(0) != 0 { 0x6000 } else { 0 });
        e.mem
            .set_u32(OP_RIGID, if case.word(1) != 0 { rigid } else { 0 });
        e.mem.set_u32(OP_MOTION, case.word(2));
        let child = ops_node(e, false);
        // No child, one, or two with the second null; the child has a collision object of its own.
        e.mem.set_u32(OP_CHILD_COUNT, case.word(3));
        e.mem.set_u32(OP_CHILD0, child);
        e.mem.set_u32(OP_CHILD_COLLISION, 0x6000);
        e.mem.set_u32(OP_CHILD1, 0);
        let children = e.mem.alloc(0x10);
        e.mem.set_u32(OP_CHILDREN, children);
        let node = ops_node(e, true);
        let parr = ops_prepared_array(e, 1);
        let array_slot = e.mem.alloc(4);
        e.mem.set_u32(array_slot, parr);
        vec![node, array_slot]
    })
    .run()
    .assert_same();
}

#[test]
fn fill_obstacle_from_node() {
    Diff::new(entry!(
        0x006c_2550,
        obstacle_ops::fill_obstacle_from_node(u32, u32) -> bool
    ))
    .common()
    .plain(0x006c_2550)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2, 3, 4, 0x0a, 0x14, 0x1c]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        obstacle_ops_stubs(e);
        let rigid = e.mem.alloc(0x10);
        e.mem
            .set_u32(OP_COLLISION, if case.word(0) != 0 { 0x6000 } else { 0 });
        e.mem
            .set_u32(OP_RIGID, if case.word(1) != 0 { rigid } else { 0 });
        e.mem.set_u32(OP_MOTION, case.word(2));
        let child = ops_node(e, false);
        // No child, one, or two with the second null; the child has a collision object of its own.
        e.mem.set_u32(OP_CHILD_COUNT, case.word(3));
        e.mem.set_u32(OP_CHILD0, child);
        e.mem.set_u32(OP_CHILD_COLLISION, 0x6000);
        e.mem.set_u32(OP_CHILD1, 0);
        let children = e.mem.alloc(0x10);
        e.mem.set_u32(OP_CHILDREN, children);
        let node = ops_node(e, true);
        let data = e.mem.alloc(0x8c);
        vec![node, data]
    })
    .run()
    .assert_same();
}

// ---- PathBuilder virtual-node appenders, door-flag test, request heading accessors ----

/// Stands in for the virtual-node appender's callees: each logs its words; the element slot is
/// `data + 4 * index` and the placement-new returns a fresh block.
fn builder_nodes_stubs(e: &mut Engine) {
    e.register(0x006e_8f40, |e, a| {
        log(e, 0x006e_8f40, a[0]);
        log(e, 0x006e_8f40 + 1, a[1]);
        let data = e.mem.u32(a[0] + 4);
        ret(data + 4 * a[1])
    });
    e.register(0x006e_6da0, |e, a| {
        log(e, 0x006e_6da0, a[0]);
        log(e, 0x006e_6da0 + 1, a[1]);
        let place = e.mem.alloc(a[0]);
        ret(place)
    });
    e.register(0x006f_4e40, |e, a| {
        for (i, w) in a.iter().enumerate() {
            log(e, 0x006f_4e40 + i as u32, *w);
        }
        ret(0)
    });
    e.register(0x006f_4f90, |e, a| {
        for (i, w) in a.iter().enumerate() {
            log(e, 0x006f_4f90 + i as u32, *w);
        }
        ret(0)
    });
    e.register(0x006f_4f00, |e, a| {
        for (i, w) in a.iter().enumerate() {
            log(e, 0x006f_4f00 + i as u32, *w);
        }
        ret(0)
    });
}

/// A `PathingSolution` block whose `VirtualNodes` array (inline at +8) has `size` elements.
fn builder_solution(e: &mut Engine, size: u32) -> u32 {
    let sol = e.mem.alloc(0x100);
    let data = e.mem.alloc(0x40);
    let vt = vtable(e);
    e.mem.set_u32(sol + 8, vt);
    e.mem.set_u32(sol + 8 + 4, data);
    e.mem.set_u32(sol + 8 + 8, size);
    e.mem.set_u32(sol + 8 + 0xc, 0x10);
    sol
}

#[test]
fn add_virtual_node_info() {
    Diff::new(entry!(
        0x006c_9920,
        builder_nodes::add_virtual_node_info(u32, u32) -> u32
    ))
    .common()
    .plain(0x006c_9920)
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        builder_nodes_stubs(e);
        vec![builder_solution(e, case.word(0)), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn add_virtual_node_point_info() {
    Diff::new(entry!(
        0x006c_99c0,
        builder_nodes::add_virtual_node_point_info(u32, u32, u32) -> u32
    ))
    .common()
    .plain(0x006c_99c0)
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Word, Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        builder_nodes_stubs(e);
        vec![
            builder_solution(e, case.word(0)),
            case.word(1),
            case.word(2),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn add_virtual_node_info_point_door() {
    Diff::new(entry!(
        0x006c_9a70,
        builder_nodes::add_virtual_node_info_point_door(u32, u32, u32, u32) -> u32
    ))
    .common()
    .plain(0x006c_9a70)
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Word, Input::Word, Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        builder_nodes_stubs(e);
        vec![
            builder_solution(e, case.word(0)),
            case.word(1),
            case.word(2),
            case.word(3),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn virtual_node_is_door() {
    Diff::new(entry!(
        0x006c_a0c0,
        builder_nodes::virtual_node_is_door(u32) -> bool
    ))
    .common()
    .plain(0x006c_a0c0)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        let node = e.mem.alloc(4);
        e.mem.set_u32(node, case.word(0));
        vec![node]
    })
    .run()
    .assert_same();
}

#[test]
fn info_new() {
    Diff::new(entry!(0x006b_46a0, navmesh::info_new(Ptr<_>) -> Ptr<_>))
        .common()
        .plain(0x006b_46a0)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            stand_ins(e);
            // The zero point the constructor copies lives at `011f426c`.
            e.map(0x011f_4000, 0x1000);
            for i in 0..3 {
                e.mem.set_u32(0x011f_426c + 4 * i, 0x1100 + i);
            }
            let info = e.mem.alloc(0x5c);
            for i in 0..0x17 {
                e.mem.set_u32(info + 4 * i, 0x6b6b_6b6b);
            }
            vec![info]
        })
        .run()
        .assert_same();
}

// ---- PathBuilder virtual-node run finder and flag accessors ----

/// Stands in for the run finder's callees: each logs its words; the node slot is
/// `data + 4 * index`, the node count is the array's size, the node's location is the node
/// itself (its cell word at +0x18) and the cell test passes nonzero cells.
fn builder_run_stubs(e: &mut Engine) {
    e.register(0x005a_4320, |e, a| {
        log(e, 0x005a_4320, a[0]);
        ret(e.mem.u32(a[0] + 8))
    });
    e.register(0x0071_7e50, |e, a| {
        log(e, 0x0071_7e50, a[0]);
        ret(a[0])
    });
    e.register(0x0045_0ff0, |e, a| {
        log(e, 0x0045_0ff0, a[0]);
        ret(u32::from(a[0] != 0))
    });
}

/// A builder whose solution has three virtual nodes (inline `0x30`-byte elements at `+8`'s
/// data): `flags` on each, cells `0x6000`, `0x6001`, `0` (the last fails the cell test).
fn builder_with_nodes(e: &mut Engine, flags: u32) -> u32 {
    let builder = e.mem.alloc(0x34);
    let sol = e.mem.alloc(0x100);
    e.mem.set_u32(builder + 4, sol);
    let data = e.mem.alloc(0x90);
    let vt = vtable(e);
    e.mem.set_u32(sol + 8, vt);
    e.mem.set_u32(sol + 8 + 4, data);
    e.mem.set_u32(sol + 8 + 8, 3);
    e.mem.set_u32(sol + 8 + 0xc, 0x10);
    for (i, cell) in [0x6000u32, 0x6001, 0].iter().enumerate() {
        let node = data + 0x30 * i as u32;
        e.mem.set_u32(node, flags);
        e.mem.set_u32(node + 0x18, *cell);
    }
    builder
}

#[test]
fn find_virtual_node_run() {
    Diff::new(entry!(
        0x006c_9fc0,
        builder_run::find_virtual_node_run(Ptr, i32, u32, u32) -> bool
    ))
    .common()
    .plain(0x006c_9fc0)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 4, 5])])
    .setup(|e, case| {
        stand_ins(e);
        builder_run_stubs(e);
        let builder = builder_with_nodes(e, case.word(1));
        let first = e.mem.alloc(4);
        let last = e.mem.alloc(4);
        vec![builder, case.word(0), first, last]
    })
    .run()
    .assert_same();
}

#[test]
fn request_byte_0xa3() {
    Diff::new(entry!(
        0x006c_d1d0,
        builder_run::request_byte_0xa3(u32) -> bool
    ))
    .common()
    .plain(0x006c_d1d0)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        stand_ins(e);
        let req = e.mem.alloc(0xa4);
        e.mem.set_u8(req + 0xa3, case.word(0) as u8);
        vec![req]
    })
    .run()
    .assert_same();
}

// ---- Pathfind random-angle helpers ----

/// The random angle's data pages and doubles, the exe's (both hold float values): the scale at
/// `0101e5a0` (`(float)2pi / 2^32`) and pi at `0101ff40` (`(float)pi`).
fn random_angle_globals(e: &mut Engine) {
    e.map(0x0101_f000, 0x1000);
    e.mem.set_u64(0x0101_e5a0, 0x3e19_21fb_6000_0000);
    e.mem.set_u64(0x0101_ff40, 0x4009_21fb_6000_0000);
}

/// Stands in for the random generator: the object getter returns the `RNG` cell's object, the
/// unsigned draw returns the object's first word.
const RNG: u32 = 0x0300_2f28;

fn random_stubs(e: &mut Engine) {
    e.register(0x0047_6c00, |e, _a| {
        log(e, 0x0047_6c00, 0);
        ret(e.mem.u32(RNG))
    });
    e.register(0x0047_6be0, |e, a| {
        log(e, 0x0047_6be0, a[0]);
        ret(e.mem.u32(a[0]))
    });
}

/// [`pathfind::random_angle_on`]'s arguments: a generator whose draw is the case's word.
fn random_angle_on_args(e: &mut Engine, case: &Case) -> Vec<u32> {
    stand_ins(e);
    random_angle_globals(e);
    random_stubs(e);
    let rng = e.mem.alloc(4);
    e.mem.set_u32(rng, case.word(0));
    vec![rng]
}

#[test]
fn random_angle_on() {
    for base in BY_THREAD {
        Diff::new(entry!(0x006d_1620, pathfind::random_angle_on(Ptr) -> f32))
            .common()
            .by(base)
            .plain(0x006d_1620)
            .inputs(&[Input::Word])
            .setup(random_angle_on_args)
            .run()
            .assert_same();
    }
}

#[test]
fn rounding_random_angle_on() {
    // Draws where rounding each step to 24 bits (main) and rounding once (the other threads) part:
    // 0x80000001 gives +0.0 against 1.46291823e-09, 0xc0000003 1.57079625 against 1.57079637.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(0x006d_1620, pathfind::random_angle_on(Ptr) -> f32))
            .common()
            .by(base)
            .plain(0x006d_1620)
            .inputs(&[Input::Of(&[
                0,
                1,
                0x8000_0000,
                0x8000_0001,
                0xc000_0003,
                0x1234_5679,
                u32::MAX,
            ])])
            .setup(random_angle_on_args)
            .run()
            .assert_same();
    }
}

#[test]
fn random_angle() {
    Diff::new(entry!(0x006d_1600, pathfind::random_angle() -> f32))
        .common()
        .plain(0x006d_1600)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            random_angle_globals(e);
            random_stubs(e);
            let rng = e.mem.alloc(4);
            e.mem.set_u32(rng, case.word(0));
            e.mem.set_u32(RNG, rng);
            vec![]
        })
        .run()
        .assert_same();
}

// ---- Pathfind array entries and destructors, comparison, init and origin ----

/// The open height band's bounds, -64.0 and 180.0, at `0106b9f0` and `0104ed58`.
fn height_band_globals(e: &mut Engine) {
    e.map(0x0104_e000, 0x1000);
    e.mem.set_u64(0x0106_b9f0, (-64.0f64).to_bits());
    e.mem.set_u64(0x0104_ed58, 180.0f64.to_bits());
}

#[test]
fn compare_path_points() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006d_4020,
            pathfind_array_entries::compare_path_points(Ptr, Ptr) -> i32
        ))
        .common()
        .by(base)
        .plain(0x006d_4020)
        .inputs(&[Input::F32, Input::F32, Input::F32, Input::F32])
        .max_cases(128)
        .setup(|e, case| {
            stand_ins(e);
            height_band_globals(e);
            let first = e.mem.alloc(0x20);
            let second = e.mem.alloc(0x20);
            // The height at +0x1c decides the band, the distance at +0x18 the order in it.
            e.mem.set_u32(first + 0x1c, bits(case, 0));
            e.mem.set_u32(second + 0x1c, bits(case, 1));
            e.mem.set_u32(first + 0x18, bits(case, 2));
            e.mem.set_u32(second + 0x18, bits(case, 3));
            vec![first, second]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn pathing_init() {
    for base in BY_THREAD {
        Diff::new(entry!(0x006d_0870, pathfind_array_entries::pathing_init() -> bool))
            .common()
            .by(base)
            .plain(0x006d_0870)
            .inputs(&[Input::F32, Input::F32, Input::F32])
            .max_cases(128)
            .setup(|e, case| {
                stand_ins(e);
                e.map(0x0102_3000, 0x1000);
                e.map(0x011a_5000, 0x1000);
                e.map(0x011f_2000, 0x1000);
                e.mem
                    .set_u64(0x0102_3128, (std::f64::consts::PI / 180.0).to_bits());
                for (i, setting) in [0x011f_2ba8u32, 0x011f_2af8, 0x011f_2b04]
                    .iter()
                    .enumerate()
                {
                    e.mem.set_u32(*setting, bits(case, i));
                }
                // The setting's float address is the setting itself.
                e.register(0x0040_3e20, |e, a| {
                    log(e, 0x0040_3e20, a[0]);
                    ret(a[0])
                });
                // The angle function: log the radians it is given, answer a float.
                e.register(0x005b_9e80, |e, a| {
                    log(e, 0x005b_9e80, a[0]);
                    ret_f(f64::from(f32::from_bits(a[0])) + 1.0)
                });
                vec![]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn set_origin() {
    Diff::new(entry!(
        0x006d_3ac0,
        pathfind_array_entries::set_origin(Ptr, Ptr)
    ))
    .common()
    .plain(0x006d_3ac0)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        // The request: canaries around the origin at +0xC.
        let request = e.mem.alloc(0x78);
        for i in 0..0x1e {
            e.mem.set_u32(request + 4 * i, 0xdead_beef);
        }
        // The location: every field of a `PathingLocation`.
        let location = e.mem.alloc(0x28);
        for i in 0..0xa {
            e.mem
                .set_u32(location + 4 * i, case.word(0).wrapping_add(i));
        }
        vec![request, location]
    })
    .run()
    .assert_same();
}

#[test]
fn assign_tri_fan() {
    Diff::new(entry!(
        0x006d_bbb0,
        pathfind_array_entries::assign_tri_fan(Ptr, Ptr) -> Ptr
    ))
    .common()
    .plain(0x006d_bbb0)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        let this = e.mem.alloc(0xc);
        let other = e.mem.alloc(0xc);
        for i in 0..3 {
            e.mem
                .set_u32(this + 4 * i, 0x1111_1111u32.wrapping_mul(i + 1));
            e.mem
                .set_u32(other + 4 * i, case.word(0).wrapping_mul(i + 1));
        }
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn parent_space_node_add() {
    // Where the add's stand-ins read their switch and where the moved buffer lands.
    const BUFFER_FLAG: u32 = 0x0300_4000;
    const SECOND_BUFFER: u32 = 0x0300_5000;
    Diff::new(entry!(
        0x0049_f210,
        pathfind_array_entries::parent_space_node_add(Ptr<_>, Ptr) -> i32
    ))
    .common()
    .plain(0x0049_f210)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        e.map(BUFFER_FLAG, 0x1000);
        e.map(SECOND_BUFFER, 0x1000);
        e.mem.set_u32(BUFFER_FLAG, u32::from(case.word(0) != 0));
        let first_buffer = e.mem.alloc(0x40);
        let array = e.mem.alloc(0x10);
        e.mem.set_u32(array + 4, first_buffer);
        e.mem.set_u32(array + 8, 2);
        e.mem.set_u32(array + 0xc, 4);
        let item = e.mem.alloc(0xc);
        for i in 0..3 {
            e.mem.set_u32(item + 4 * i, case.word(1).wrapping_add(i));
        }
        // Reserves a slot: bumps the size, returns the old one, and may move the buffer.
        e.register(0x0097_8bc0, |e, a| {
            log(e, 0x0097_8bc0, a[0]);
            let size = e.mem.u32(a[0] + 8);
            e.mem.set_u32(a[0] + 8, size.wrapping_add(1));
            if e.mem.u32(BUFFER_FLAG) != 0 {
                e.mem.set_u32(a[0] + 4, SECOND_BUFFER);
            }
            ret(size)
        });
        // Constructs the element in its slot.
        e.register(0x0049_f8f0, |e, a| {
            for word in [a[0], a[1], a[2]] {
                log(e, 0x0049_f8f0, word);
            }
            for i in 0..3 {
                e.mem.set_u32(a[1] + 4 * i, 0xaaaa_aaaa);
            }
            ret(0)
        });
        vec![array, item]
    })
    .run()
    .assert_same();
}

#[test]
fn tri_fan_array_scalar_deleting_dtor() {
    Diff::new(entry!(
        0x006d_bb80,
        pathfind_array_entries::tri_fan_array_scalar_deleting_dtor(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006d_bb80)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x0084_54f0, |e, a| {
            log(e, 0x0084_54f0, a[0]);
            ret(0)
        });
        e.register(0x0040_1030, |e, a| {
            log(e, 0x0040_1030, a[0]);
            ret(0)
        });
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this, 0x0106_cc3c);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn float_simple_array_scalar_deleting_dtor() {
    Diff::new(entry!(
        0x006d_bc00,
        pathfind_array_entries::float_simple_array_scalar_deleting_dtor(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006d_bc00)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x006d_b720, |e, a| {
            log(e, 0x006d_b720, a[0]);
            ret(0)
        });
        e.register(0x0040_1030, |e, a| {
            log(e, 0x0040_1030, a[0]);
            ret(0)
        });
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this, 0x0106_c6e0);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn float_scrap_array_scalar_deleting_dtor() {
    Diff::new(entry!(
        0x006d_bc30,
        pathfind_array_entries::float_scrap_array_scalar_deleting_dtor(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006d_bc30)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x006d_b740, |e, a| {
            log(e, 0x006d_b740, a[0]);
            ret(0)
        });
        e.register(0x0040_1030, |e, a| {
            log(e, 0x0040_1030, a[0]);
            ret(0)
        });
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this, 0x0106_c6e0);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn crossed_triangle_array_scalar_deleting_dtor() {
    Diff::new(entry!(
        0x006d_bc60,
        pathfind_array_entries::crossed_triangle_array_scalar_deleting_dtor(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006d_bc60)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x006d_b930, |e, a| {
            log(e, 0x006d_b930, a[0]);
            ret(0)
        });
        e.register(0x0040_1030, |e, a| {
            log(e, 0x0040_1030, a[0]);
            ret(0)
        });
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this, 0x0106_cc78);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn crossed_triangle_scrap_array_scalar_deleting_dtor() {
    Diff::new(entry!(
        0x006d_bc90,
        pathfind_array_entries::crossed_triangle_scrap_array_scalar_deleting_dtor(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006d_bc90)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x0084_54f0, |e, a| {
            log(e, 0x0084_54f0, a[0]);
            ret(0)
        });
        e.register(0x006d_b930, |e, a| {
            log(e, 0x006d_b930, a[0]);
            ret(0)
        });
        e.register(0x0040_1030, |e, a| {
            log(e, 0x0040_1030, a[0]);
            ret(0)
        });
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this, 0x0106_cc78);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

// ---- Path manager task-data delete, task read lock, message queue, message lifecycle ----

/// The signalled cell the event stub reads.
const EV_SIGNALLED: u32 = 0x0300_2f30;

/// Stands in for the manager-events callees: each logs its words; the signalled query reads the
/// case's cell.
fn manager_events_stubs(e: &mut Engine) {
    e.register(0x00aa_6120, |e, a| {
        log(e, 0x00aa_6120, a[0]);
        ret(e.mem.u32(EV_SIGNALLED))
    });
    e.register(0x00aa_62c0, |e, a| {
        log(e, 0x00aa_62c0, a[0]);
        ret(0)
    });
    e.register(0x0045_d260, |e, a| {
        for (i, w) in a.iter().enumerate() {
            log(e, 0x0045_d260 + i as u32, *w);
        }
        ret(0)
    });
    e.register(0x006e_b890, |e, a| {
        log(e, 0x006e_b890, a[0]);
        log(e, 0x006e_b890 + 1, a[1]);
        ret(0)
    });
    // The task-data destructor's callees (it runs for real on the typed side). Its two pathing
    // array destructors (`006ebf10`, `006ebec0`) run for real; their array clear stands in.
    e.register(0x006e_bf90, |e, a| {
        log(e, 0x006e_bf90, a[0]);
        ret(0)
    });
    e.register(0x0084_54f0, |e, a| {
        log(e, 0x54f0, a[0]);
        log(e, 0x54f1, a[1]);
        ret(0)
    });
    e.register(0x0045_cec0, |e, a| {
        log(e, 0x0045_cec0, a[0]);
        ret(0)
    });
    e.register(0x00b0_0ec0, |e, a| {
        log(e, 0x00b0_0ec0, a[0]);
        ret(0)
    });
}

#[test]
fn task_data_scalar_delete() {
    Diff::new(entry!(
        0x006e_9c90,
        manager_events::task_data_scalar_delete(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006e_9c90)
    // The array destructors' array clear (the dispatch family's, run in the ray array tests).
    .goes_by_address(&[0x0084_54f0])
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_fffe])])
    .setup(|e, case| {
        stand_ins(e);
        manager_events_stubs(e);
        // Empty request and path arrays at +0x40 and +0x50.
        let data = e.mem.alloc(0x68);
        let req_data = e.mem.alloc(4);
        let path_data = e.mem.alloc(4);
        let requests = array(e, req_data, 0, 1);
        let paths = array(e, path_data, 0, 1);
        e.mem.set_u32(data + 0x40, requests);
        e.mem.set_u32(data + 0x50, paths);
        vec![data, case.word(0)]
    })
    .run()
    .assert_same();
}

// ---- Path manager yield flag and completion result ----

#[test]
fn completion_init() {
    Diff::new(entry!(
        0x006e_a9d0,
        manager_result::completion_init(Ptr) -> Ptr
    ))
    .common()
    .plain(0x006e_a9d0)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        let m = e.mem.alloc(8);
        e.mem.set_u32(m, case.word(0));
        e.mem.set_u32(m + 4, case.word(1));
        vec![m]
    })
    .run()
    .assert_same();
}

#[test]
fn completion_copy() {
    Diff::new(entry!(
        0x006e_aa00,
        manager_result::completion_copy(Ptr, Ptr) -> Ptr
    ))
    .common()
    .plain(0x006e_aa00)
    .inputs(&[Input::Word, Input::Word, Input::Word, Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        let dst = e.mem.alloc(8);
        e.mem.set_u32(dst, case.word(0));
        e.mem.set_u32(dst + 4, case.word(1));
        let src = e.mem.alloc(8);
        e.mem.set_u32(src, case.word(2));
        e.mem.set_u32(src + 4, case.word(3));
        vec![dst, src]
    })
    .run()
    .assert_same();
}

fn queue_storage(e: &mut Engine, _: &Case) -> Vec<u32> {
    let queue = e.mem.alloc(12);
    for offset in [0, 4, 8] {
        e.mem.set_u32(queue + offset, 0xabab_abab);
    }
    vec![queue]
}

#[test]
fn linked_queue_new() {
    Diff::new(entry!(
        0x006e_cb40,
        pathing::queue::linked_queue_new(Ptr<_>) -> Ptr<_>
    ))
    .family(&pathing::PATHING)
    .inputs(&FIXED)
    .setup(queue_storage)
    .run()
    .assert_same();
}

#[test]
fn static_queue_new() {
    Diff::new(entry!(
        0x006e_cb70,
        pathing::queue::static_queue_new(Ptr<_>) -> Ptr<_>
    ))
    .family(&pathing::PATHING)
    .inputs(&FIXED)
    .setup(queue_storage)
    .run()
    .assert_same();
}

fn storage_base(e: &mut Engine) -> u32 {
    let object = e.mem.alloc(8);
    e.mem.set_u32(object, 0x1122_3344);
    e.mem.set_u32(object + 4, 0x5566_7788);
    object
}

#[test]
fn free_list_base_destruct() {
    Diff::new(entry!(
        0x006e_bda0,
        pathing::storage::free_list_base_destruct(Ptr)
    ))
    .family(&pathing::PATHING)
    .inputs(&FIXED)
    .setup(|e, _| vec![storage_base(e)])
    .run()
    .assert_same();
}

#[test]
fn free_list_base_delete() {
    Diff::new(entry!(0x006e_be30, pathing::storage::free_list_base_delete(Ptr, u32) -> Ptr))
        .family(&pathing::PATHING)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            e.register(0x0040_1030, |e, a| {
                let vtable = e.mem.u32(a[0]);
                e.mem.set_u32(a[0] + 4, vtable);
                Ret::default()
            });
            vec![storage_base(e), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn task_stack_base_destruct() {
    Diff::new(entry!(
        0x006e_bdc0,
        pathing::storage::task_stack_base_destruct(Ptr)
    ))
    .family(&pathing::PATHING)
    .inputs(&FIXED)
    .setup(|e, _| vec![storage_base(e)])
    .run()
    .assert_same();
}

#[test]
fn task_stack_base_delete() {
    Diff::new(entry!(0x006e_be60, pathing::storage::task_stack_base_delete(Ptr, u32) -> Ptr))
        .family(&pathing::PATHING)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            e.register(0x0040_1030, |e, a| {
                let vtable = e.mem.u32(a[0]);
                e.mem.set_u32(a[0] + 4, vtable);
                Ret::default()
            });
            vec![storage_base(e), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn request_scan_match_item() {
    // The callback can shorten the array. Its low return byte is the actual
    // result, including noncanonical true values; the upper bits are ignored.
    Diff::new(entry!(
        0x006e_c900,
        pathing::request_scan::match_item(Ptr<_>, u32) -> u8
    ))
    .family(&pathing::PATHING)
    .family(&engine_typed::dispatch::DISPATCH)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 3]), Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        let scanner = e.mem.alloc(0x28);
        let vtable = e.mem.alloc(0x1c);
        e.mem.set_u32(scanner, vtable);
        e.mem.set_u32(vtable + 0x18, VT_FN);
        e.mem.set_u32(scanner + 8, case.word(0));
        e.mem.set_u32(scanner + 0x20, 0x1234);
        e.mem.set_u32(scanner + 0x24, 1);
        e.register(engine_core::sync_direct::GET_CURRENT_THREAD_ID, |_, _| {
            ret(0x1234)
        });
        e.register(VT_FN, |e, a| {
            assert_eq!(e.mem.u32(a[0] + 0x24), 2);
            if a[2] == 4 {
                e.mem.set_u32(a[0] + 8, 1);
            }
            ret(if a[1] == a[2] {
                0x1234_0085
            } else {
                0x1234_0000
            })
        });
        vec![scanner, case.word(1)]
    })
    .run()
    .assert_same();
}

fn message_routing_args(e: &mut Engine, case: &Case, through_owner: bool) -> Vec<u32> {
    let manager = e.mem.alloc(0x1068);
    for (offset, target) in [(0xc50, VT_FN), (0x1064, VT_FN + 4)] {
        let table = e.mem.alloc(8);
        e.mem.set_u32(manager + offset, table);
        e.mem.set_u32(table + 4, target);
        e.register(target, |_, _| ret(0));
    }
    let receiver = if through_owner {
        let owner = e.mem.alloc(4);
        e.mem.set_u32(owner, manager);
        owner
    } else {
        manager
    };
    vec![receiver, case.word(0), case.word(1)]
}

#[test]
fn message_routing_enqueue() {
    Diff::new(entry!(0x006e_b200, pathing::routing::enqueue(Ptr, u32, u8) -> bool))
        .family(&pathing::PATHING)
        .inputs(&[
            Input::Of(&[0, 0x8123_4567]),
            Input::Of(&[0, 1, 2, 0xff, 0x100]),
        ])
        .setup(|e, case| message_routing_args(e, case, false))
        .run()
        .assert_same();
}

#[test]
fn message_routing_enqueue_from_owner() {
    Diff::new(entry!(0x006e_bbd0, pathing::routing::enqueue_from_owner(Ptr, u32, u8) -> bool))
        .family(&pathing::PATHING)
        .inputs(&[
            Input::Of(&[0, 0x8123_4567]),
            Input::Of(&[0, 1, 2, 0xff, 0x100]),
        ])
        .setup(|e, case| message_routing_args(e, case, true))
        .run()
        .assert_same();
}

fn ray_lookup_args(e: &mut Engine, case: &Case) -> Vec<u32> {
    let manager = e.mem.alloc(0x1484);
    let table = e.mem.alloc(12);
    e.mem.set_u32(manager + 0x1480, table);
    e.mem.set_u32(table + 8, VT_FN);
    e.register(VT_FN, |e, args| {
        assert_eq!(e.mem.u32(args[2]), 0);
        e.mem.set_u32(args[2], 0x1234);
        ret(0x100 | args[1])
    });
    e.register(0x006e_a510, |_, _| ret(0xffff_fffb));
    e.register(0x006e_a780, |_, _| ret(0xffff_fff9));
    vec![manager, case.word(0), 0x1100, 0x2200, 0x3300]
}

#[test]
fn ray_lookup_path() {
    Diff::new(entry!(0x006e_b2b0, pathing::ray_lookup::ray_path(Ptr, u32, Ptr, Ptr, u32) -> i32))
        .family(&pathing::PATHING)
        .inputs(&[Input::Of(&[0, 0x80])])
        .setup(ray_lookup_args)
        .run()
        .assert_same();
}

#[test]
fn ray_lookup_to_navmesh() {
    Diff::new(entry!(0x006e_b250, pathing::ray_lookup::ray_to_navmesh(Ptr, u32, Ptr, Ptr, u32, u8) -> i32))
        .family(&pathing::PATHING)
        .inputs(&[Input::Of(&[0, 0x80]), Input::Of(&[0, 1, 0x1fe])])
        .setup(|e, case| {
            let mut args = ray_lookup_args(e, case);
            args.push(case.word(1));
            args
        })
        .run()
        .assert_same();
}

#[test]
fn get_ray_path() {
    Diff::new(
        entry!(0x006e_bc20, pathing::ray_query::get_ray_path(Ptr, u32, Ptr, Ptr, u32) -> i32),
    )
    .family(&pathing::PATHING)
    .inputs(&[Input::Of(&[0, 0x8123_4567])])
    .setup(|e, case| {
        // 006eb2b0 is the family's (#1241): it runs on the ray lookup's manager.
        let mut args = ray_lookup_args(e, case);
        let owner = e.mem.alloc(4);
        e.mem.set_u32(owner, args[0]);
        args[0] = owner;
        args
    })
    .run()
    .assert_same();
}

#[test]
fn get_ray_path_to_navmesh() {
    Diff::new(entry!(0x006e_bbf0, pathing::ray_query::get_ray_path_to_navmesh(Ptr, u32, Ptr, Ptr, u32, u8) -> i32))
        .family(&pathing::PATHING)
        .inputs(&[Input::Of(&[0, 0x8123_4567]), Input::Of(&[0, 1, 0x1fe])])
        .setup(|e, case| {
            // 006eb250 is the family's (#1241): it runs on the ray lookup's manager.
            let mut args = ray_lookup_args(e, case);
            let owner = e.mem.alloc(4);
            e.mem.set_u32(owner, args[0]);
            args[0] = owner;
            args.push(case.word(1));
            args
        })
        .run()
        .assert_same();
}

fn pause_control_args(e: &mut Engine, case: &Case) -> Vec<u32> {
    let manager = e.mem.alloc(0xc40);
    let owner = e.mem.alloc(4);
    e.mem.set_u32(owner, manager);
    e.mem.set_u32(manager + 0xc24, case.word(0));
    e.mem.set_u32(manager + 0xc28, 17);
    e.register(0x0045_38a0, |_, _| ret(0));
    e.register(0x0045_38c0, |_, _| ret(0));
    vec![owner]
}

#[test]
fn pause_control_pause() {
    Diff::new(entry!(0x006e_bc70, pathing::pause_control::pause(Ptr)))
        .family(&pathing::PATHING)
        .inputs(&[Input::Of(&[0, 1, 2, 3, u32::MAX])])
        .setup(pause_control_args)
        .run()
        .assert_same();
}

#[test]
fn pause_control_is_paused() {
    Diff::new(entry!(0x006e_bc90, pathing::pause_control::is_paused(Ptr) -> bool))
        .family(&pathing::PATHING)
        .inputs(&[Input::Of(&[0, 1, 2, 3, u32::MAX])])
        .setup(pause_control_args)
        .run()
        .assert_same();
}

#[test]
fn pause_control_is_running() {
    Diff::new(entry!(0x006e_bcb0, pathing::pause_control::is_running(Ptr) -> bool))
        .family(&pathing::PATHING)
        .inputs(&[Input::Of(&[0, 1, 2, 3, u32::MAX])])
        .setup(pause_control_args)
        .run()
        .assert_same();
}

#[test]
fn pause_control_resume() {
    Diff::new(entry!(0x006e_bcd0, pathing::pause_control::resume(Ptr)))
        .family(&pathing::PATHING)
        .inputs(&[Input::Of(&[0, 1, 2, 3, u32::MAX])])
        .setup(pause_control_args)
        .run()
        .assert_same();
}

#[test]
fn navmesh_portal_constructor() {
    Diff::new(entry!(0x0069_2870, navmesh::portal_new(Ptr<_>) -> Ptr<_>))
        .family(&pathing::PATHING)
        .setup(|e, _| {
            let portal = e.mem.alloc(8);
            e.mem.set_u32(portal, 0x1234_5678);
            e.mem.set_u32(portal + 4, 0xabcd_4321);
            vec![portal]
        })
        .run()
        .assert_same();
}

#[test]
fn delete_from_secondary_base() {
    Diff::new(entry!(0x0069_2940, navmesh::delete_from_secondary_base(Ptr, u32) -> Ptr))
        .family(&pathing::PATHING)
        .inputs(&[
            Input::Of(&[0, 0x1c, 0x40001c]),
            Input::Of(&[0, 1, 0xffff_fffe]),
        ])
        .setup(|e, case| {
            e.register(0x0068_ed30, |_, _| ret(0x1234));
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn move_elements_40() {
    for (dst, src, count) in [(0, 7, 3), (7, 0, 3), (3, 3, 3), (1, 0, 0), (1, 0, u32::MAX)] {
        Diff::new(entry!(
            0x0069_28a0,
            search::move_elements_40(Ptr<_>, u32, u32, u32)
        ))
        .family(&pathing::PATHING)
        .family(&engine_typed::crt::CRT)
        .setup(move |e, _| {
            let block = e.mem.alloc(128);
            for i in 0..128 {
                e.mem.set_u8(block + i, i as u8);
            }
            vec![0, block + dst, block + src, count]
        })
        .run()
        .assert_same();
    }
}

fn record_member_setup(e: &mut Engine) -> u32 {
    let record = e.mem.alloc(12);
    e.mem.set_u32(record + 8, 0xaaaa_5555);
    e.register(0x0063_3c90, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    record
}

#[test]
fn allocate_record() {
    Diff::new(entry!(0x006c_72f0, search::allocate_record(Ptr) -> Ptr))
        .family(&pathing::PATHING)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let record = record_member_setup(e);
            let result = if case.word(0) == 0 { 0 } else { record };
            e.register_double(0x0040_1000, move |_, _| ret(result));
            vec![0]
        })
        .run()
        .assert_same();
}

#[test]
fn construct_record() {
    Diff::new(entry!(0x006c_7370, search::construct_record(Ptr) -> Ptr))
        .family(&pathing::PATHING)
        .setup(|e, _| vec![record_member_setup(e)])
        .run()
        .assert_same();
}

#[test]
fn construct_record_member() {
    Diff::new(entry!(0x006c_7390, search::construct_record_member(Ptr) -> Ptr))
        .family(&pathing::PATHING)
        .setup(|e, _| vec![record_member_setup(e)])
        .run()
        .assert_same();
}

// ---- The pathfind solvers' dispatch, base solver and arrays ----

#[test]
fn pathfind_solve_request() {
    Diff::new(entry!(
        0x006d_0900,
        pathfind_solvers_a::solve_request(Ptr<_>, Ptr) -> bool
    ))
    .common()
    // Kinds 3 to 8 run whole translated solvers as plain Rust calls; they need the pathing
    // world, so only the base solver's kind and the kinds that do nothing are run here.
    .inputs(&[Input::Of(&[0, 1, 2, 9])])
    .setup(|e, case| {
        stand_ins(e);
        // The scope timer.
        e.register(0x0040_4eb0, |_, _| ret(0));
        e.register(0x0040_4ee0, |_, _| ret(0));
        // The request's virtual `GetType`: the kind kept at +0x10.
        e.register(VT_FN + 0x10, |e, a| ret(e.mem.u32(a[0] + 0x10)));
        // Each solver, and the base solver's parts.
        for addr in [
            0x006d_0be0u32,
            0x006d_1c60,
            0x006d_1660,
            0x006d_1f80,
            0x006d_23d0,
            0x006d_2c80,
        ] {
            e.register(addr, |_, _| ret(1));
        }
        e.register(0x006c_8d30, |_, _| ret(0));
        e.register(0x006c_8e10, |_, _| ret(1));
        e.register(0x0042_f830, |_, _| Ret::default());
        e.register(0x005e_0540, |_, _| Ret::default());
        let vt = vtable(e);
        let request = e.mem.alloc(0x80);
        e.mem.set_u32(request, vt);
        e.mem.set_u32(request + 0x10, case.word(0));
        let solution = e.mem.alloc(0x100);
        vec![request, solution]
    })
    .run()
    .assert_same();
}

#[test]
fn pathfind_solve_base() {
    Diff::new(entry!(
        0x006d_0b10,
        pathfind_solvers_a::solve_base(Ptr<_>, Ptr) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        stand_ins(e);
        let run_result = case.word(0) & 1;
        e.register(0x006c_8d30, |_, _| ret(0));
        e.register_double(0x006c_8e10, move |_, _| ret(run_result));
        e.register(0x0042_f830, |_, _| Ret::default());
        e.register(0x005e_0540, |_, _| Ret::default());
        vec![e.mem.alloc(0x80), e.mem.alloc(0x100)]
    })
    .run()
    .assert_same();
}

#[test]
fn pathfind_base_solver_destruct() {
    Diff::new(entry!(
        0x006d_0b80,
        pathfind_solvers_a::base_solver_destruct(Ptr)
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x0042_f830, |e, a| {
            log(e, 0xf830, a[0]);
            Ret::default()
        });
        e.register(0x005e_0540, |e, a| {
            log(e, 0x0540, a[0]);
            Ret::default()
        });
        let this = e.mem.alloc(0x40);
        for i in 0..0x10 {
            e.mem.set_u32(this + 4 * i, case.word(0).wrapping_add(i));
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn pathfind_safe_straight_line_destruct() {
    Diff::new(entry!(
        0x006d_3b20,
        pathfind_solvers_a::safe_straight_line_destruct(Ptr<_>)
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x006e_2620, |e, a| {
            log(e, 0x2620, a[0]);
            Ret::default()
        });
        let this = e.mem.alloc(0x80);
        for i in 0..0x20 {
            e.mem.set_u32(this + 4 * i, case.word(0).wrapping_add(i));
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn pathfind_path_point_construct() {
    Diff::new(entry!(
        0x006d_4550,
        pathfind_solvers_a::path_point_construct(Ptr) -> Ptr
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x0062_40d0, |e, a| {
            log(e, 0x40d0, a[0]);
            ret(0)
        });
        let this = e.mem.alloc(0x40);
        for i in 0..0x10 {
            e.mem.set_u32(this + 4 * i, case.word(0).wrapping_add(i));
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn pathfind_scrap_array_destruct() {
    Diff::new(entry!(
        0x006d_b350,
        pathfind_solvers_a::scrap_array_destruct(Ptr)
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x0084_54f0, |e, a| {
            log(e, 0x54f0, a[1]);
            Ret::default()
        });
        e.register(0x006d_b330, |e, a| {
            log(e, 0xb330, a[0]);
            Ret::default()
        });
        let this = e.mem.alloc(0x20);
        for i in 0..8 {
            e.mem.set_u32(this + 4 * i, case.word(0).wrapping_add(i));
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn pathfind_solve_base_with_arguments() {
    Diff::new(entry!(
        0x006d_5340,
        pathfind_solvers_a::solve_base_with_arguments(Ptr<_>, Ptr, u32, u32) -> u32
    ))
    .common()
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0x1234, u32::MAX]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x006c_8d30, |_, _| ret(0));
        e.register(0x006c_9170, |_, a| ret(a[1] ^ a[2]));
        e.register(0x0042_f830, |_, _| Ret::default());
        e.register(0x005e_0540, |_, _| Ret::default());
        vec![
            e.mem.alloc(0x80),
            e.mem.alloc(0x100),
            case.word(0),
            case.word(1),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn pathfind_solve_base_no_arguments() {
    Diff::new(entry!(
        0x006d_53b0,
        pathfind_solvers_a::solve_base_no_arguments(Ptr<_>, Ptr) -> u32
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        let method_result = case.word(0);
        e.register(0x006c_8d30, |_, _| ret(0));
        e.register_double(0x006c_93d0, move |_, _| ret(method_result));
        e.register(0x0042_f830, |_, _| Ret::default());
        e.register(0x005e_0540, |_, _| Ret::default());
        vec![e.mem.alloc(0x80), e.mem.alloc(0x100)]
    })
    .run()
    .assert_same();
}

#[test]
fn pathfind_request_base_destruct() {
    Diff::new(entry!(
        0x006d_ad70,
        pathfind_solvers_a::request_base_destruct(Ptr)
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x006e_2620, |e, a| {
            log(e, 0x2620, a[0]);
            Ret::default()
        });
        let this = e.mem.alloc(0x80);
        for i in 0..0x20 {
            e.mem.set_u32(this + 4 * i, case.word(0).wrapping_add(i));
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn pathfind_path_point_array_add() {
    Diff::new(entry!(
        0x006d_b450,
        pathfind_solvers_a::path_point_array_add(Ptr, Ptr) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        stand_ins(e);
        let index = case.word(0);
        e.register_double(0x006d_c260, move |_, _| ret(index));
        // Construct the entry, and on odd indices move the array's buffer: the second read sees it.
        e.register_double(0x006d_05e0, move |e, a| {
            for i in 0..3 {
                e.mem.set_u32(a[1] + 4 * i, 0xabc0_0000 ^ (4 * i));
            }
            if index & 1 != 0 {
                let fresh = e.mem.alloc(0x40);
                e.mem.set_u32(a[0] + 4, fresh);
            }
            Ret::default()
        });
        e.register(0x006c_f900, |e, a| {
            log(e, 0xf900, a[0]);
            log(e, 0xf901, a[1]);
            ret(a[0])
        });
        let buffer = e.mem.alloc(0x40);
        for off in (0..0x40).step_by(4) {
            e.mem.set_u32(buffer + off, 0x1111_0000 ^ off);
        }
        let array = e.mem.alloc(0x10);
        e.mem.set_u32(array + 4, buffer);
        let item = e.mem.alloc(0x18);
        for i in 0..6 {
            e.mem.set_u32(item + 4 * i, case.word(0).wrapping_add(i));
        }
        vec![array, item]
    })
    .run()
    .assert_same();
}

// ---- The pathfind solvers' third group ----

#[test]
fn base_solver_run_with_word() {
    Diff::new(entry!(
        0x006d_5420,
        pathfind_solvers_c::base_solver_run_with_word(Ptr, Ptr, u32) -> u32
    ))
    .common()
    .plain(0x006d_5420)
    .inputs(&[Input::Word, Input::Word, Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x006c_8d30, |e, a| {
            log(e, 0x8d30, a[0]);
            ret(0)
        });
        e.register(0x006c_93f0, |e, a| {
            log(e, 0x93f0, a[1]);
            ret(a[1] ^ 0xa5a5)
        });
        // The solver's destructor calls these by address.
        e.register(0x0042_f830, |_, _| ret(0));
        e.register(0x005e_0540, |_, _| ret(0));
        vec![case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

/// An array header for the navmesh-list test: a count at +0 and a base at +4.
fn navmesh_array(e: &mut Engine, count: u32, base: u32) -> u32 {
    let a = e.mem.alloc(0x20);
    e.mem.set_u32(a, count);
    e.mem.set_u32(a + 4, base);
    a
}

#[test]
fn fill_navmesh_list() {
    Diff::new(entry!(
        0x006d_91d0,
        pathfind_solvers_c::fill_navmesh_list(Ptr) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        let tes = e.mem.alloc(0x80);
        e.mem.set_u32(0x011d_ea10, tes);
        let list = e.mem.alloc(0x10);
        e.register(0x005f_36f0, |e, a| ret(e.mem.u32(a[0] + 0x34)));
        e.register(0x0070_ec90, |e, a| ret(e.mem.u32(a[0] + 0x64)));
        e.register(0x0045_3980, |e, a| ret(e.mem.u32(a[0] + 0x38)));
        e.register(0x0045_9470, |e, a| ret(e.mem.u32(a[0] + 0x40 + 4 * a[1])));
        e.register(0x0062_0b80, |e, a| ret(e.mem.u32(a[0])));
        e.register(0x0046_4f60, |e, a| {
            let holder = e.mem.u32(a[0] + 4).wrapping_add(a[2]);
            e.mem.set_u32(a[1], holder);
            ret(holder)
        });
        e.register(0x0042_f850, |e, a| {
            log(e, 0xf850, a[1]);
            ret(0)
        });
        e.register(0x0042_fa40, |e, a| {
            log(e, 0xfa40, a[0]);
            ret(0)
        });
        match case.word(0) {
            0 => {
                let cell = e.mem.alloc(0x80);
                let navmeshes = navmesh_array(e, 2, 0x7000);
                e.mem.set_u32(cell + 0x64, navmeshes);
                e.mem.set_u32(tes + 0x34, cell);
            }
            1 => {
                let cell = e.mem.alloc(0x80);
                e.mem.set_u32(tes + 0x34, cell);
            }
            2 => {
                e.mem.set_u32(tes + 0x34, 0);
                e.mem.set_u32(tes + 0x38, 2);
                e.mem.set_u32(tes + 0x40, 0);
                let cell = e.mem.alloc(0x80);
                let navmeshes = navmesh_array(e, 1, 0x7100);
                e.mem.set_u32(cell + 0x64, navmeshes);
                e.mem.set_u32(tes + 0x44, cell);
            }
            _ => {
                e.mem.set_u32(tes + 0x34, 0);
                e.mem.set_u32(tes + 0x38, 0);
            }
        }
        vec![list]
    })
    .run()
    .assert_same();
}

#[test]
fn append_virtual_node() {
    Diff::new(entry!(
        0x006d_1520,
        pathfind_solvers_c::append_virtual_node(Ptr, Ptr, u32, u32) -> u32
    ))
    .common()
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0]),
        Input::Of(&[0x1000]),
        Input::Of(&[0x2000]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        let this = e.mem.alloc(0x20);
        let element = e.mem.alloc(0x30);
        e.mem.set_u32(0x0300_0800, element);
        e.mem.set_u32(0x0300_0804, case.word(0) & 1);
        e.register(0x006d_d6f0, |e, a| {
            log(e, 0xd6f0, a[1]);
            ret(1)
        });
        e.register(0x006c_ef10, |e, a| {
            log(e, 0xef10, a[0]);
            ret(5)
        });
        e.register(0x006e_8f40, |e, a| {
            log(e, 0x8f40, a[1]);
            ret(e.mem.u32(0x0300_0800))
        });
        e.register(0x006e_6da0, |e, a| {
            log(e, 0x6da0, a[1]);
            if e.mem.u32(0x0300_0804) != 0 {
                ret(0)
            } else {
                ret(e.mem.u32(0x0300_0800))
            }
        });
        e.register(0x004f_f7e0, |e, a| {
            log(e, 0xf7e0, a[0]);
            ret(0)
        });
        vec![this, element, case.word(0), case.word(0) ^ 0x55]
    })
    .run()
    .assert_same();
}

#[test]
fn pathing_check_line_of_sight() {
    Diff::new(entry!(
        0x006d_7350,
        pathfind_solvers_c::check_line_of_sight(Ptr, Ptr, Ptr, Ptr) -> bool
    ))
    .common()
    .plain(0x006d_7350)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        let from = e.mem.alloc(0x28);
        let to = e.mem.alloc(0x28);
        let result = e.mem.alloc(0x28);
        let filter = e.mem.alloc(0x10);
        let info = e.mem.alloc(0x58);
        let scenario = case.word(0);
        e.mem
            .set_u32(from + 0x10, if scenario == 1 { 0x1000 } else { 0 });
        if scenario >= 2 {
            e.mem.set_u32(to + 0x10, info);
            e.mem.set_u16(to + 0x24, 3);
        } else {
            e.mem.set_u32(to + 0x10, 0);
            e.mem.set_u16(to + 0x24, 0xffff);
        }
        if scenario == 3 {
            e.mem.set_u32(info + 8, 0);
            e.mem.set_u32(info + 0x54, 0x5000);
        }
        e.register(0x006d_d6f0, |e, a| {
            ret(u32::from(e.mem.u32(a[0] + 0x10) != 0))
        });
        e.register(0x0042_fb00, |e, a| {
            log(e, 0xfb00, a[0]);
            ret(0)
        });
        e.register(0x0042_fa40, |e, a| {
            log(e, 0xfa40, a[0]);
            ret(0)
        });
        e.register(0x005c_3420, |e, a| {
            let out = a[1];
            for i in 0..3 {
                e.mem.set_u32(out + 4 * i, 0x3f80_0000 + i);
            }
            ret(out)
        });
        // The counted holder `0069ad00` fills through `00690890`.
        e.register(0x0046_4ff0, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            ret(a[0])
        });
        e.register(0x0042_f4c0, |e, a| {
            e.mem.set_u32(a[0], e.mem.u32(a[1]));
            ret(a[0])
        });
        vec![from, to, if scenario == 0 { 0 } else { result }, filter]
    })
    .run()
    .assert_same();
}

#[test]
fn build_teleport_door_path() {
    Diff::new(entry!(
        0x006d_4d20,
        pathfind_solvers_c::build_teleport_door_path(Ptr, Ptr, Ptr, u32, f32, u32, u32) -> bool
    ))
    .common()
    .inputs(&[
        Input::Of(&[0]),
        Input::Of(&[0]),
        Input::Of(&[0]),
        Input::Of(&[0, 1]),
        Input::Of(&[0x3f80_0000, 0xc000_0000]),
        Input::Of(&[0]),
        Input::Of(&[0]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        let from = e.mem.alloc(0x28);
        let to = e.mem.alloc(0x28);
        let path = e.mem.alloc(0x40);
        e.register(0x0040_4eb0, |e, a| {
            log(e, 0x4eb0, a[4]);
            ret(0)
        });
        e.register(0x0040_4ee0, |e, a| {
            log(e, 0x4ee0, a[0]);
            ret(0)
        });
        e.register(0x006f_33b0, |e, a| {
            log(e, 0x33b0, a[0]);
            ret(0)
        });
        e.register(0x006f_4990, |e, a| {
            log(e, 0x4990, a[0]);
            ret(0)
        });
        e.register(0x006c_ee30, |e, a| {
            log(e, 0xee30, a[1]);
            ret(0)
        });
        e.register(0x006c_eea0, |e, a| {
            log(e, 0xeea0, a[1]);
            ret(0)
        });
        e.register(0x006f_34e0, |e, a| {
            for (i, word) in a.iter().enumerate() {
                log(e, 0x34e0 + i as u32, *word);
            }
            ret(a[4] & 1)
        });
        e.register(0x005c_3420, |e, a| {
            let out = a[1];
            for i in 0..3 {
                e.mem.set_u32(out + 4 * i, 0x4040_0000 + i);
            }
            ret(out)
        });
        e.register(0x006f_3460, |e, a| {
            log(e, 0x3460, a[0]);
            ret(0)
        });
        vec![
            from,
            to,
            path,
            case.word(0),
            case.word(1),
            case.word(2),
            case.word(3),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn nav_mesh_z_for_location() {
    Diff::new(entry!(
        0x006d_9830,
        pathfind_solvers_c::nav_mesh_z_for_location(Ptr, Ptr) -> bool
    ))
    .common()
    .plain(0x006d_9830)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        let w = world(e);
        let location = e.mem.alloc(0x28);
        let out = e.mem.alloc(4);
        let scenario = case.word(0);
        e.mem
            .set_u32(location + 0x10, if scenario == 1 { 0 } else { w.info });
        e.mem.set_u16(location + 0x24, 0);
        e.mem
            .set_u32(w.info + 8, if scenario == 2 { 0x10 } else { 0 });
        // The resolve succeeds in every scenario but the first.
        e.mem.set_u32(0x0300_0804, u32::from(scenario != 0));
        // The position the location reports: outside the triangle in scenario 3.
        let position = if scenario == 3 {
            point(e, [0x42c8_0000, 0x42c8_0000, 0])
        } else {
            point(e, [TWO, TWO, 0x40b3_3333])
        };
        e.mem.set_u32(0x0300_0800, position);
        e.register(0x006d_d6f0, |e, a| {
            log(e, 0xd6f0, a[1]);
            ret(e.mem.u32(0x0300_0804))
        });
        e.register(0x0042_fb00, |e, a| {
            log(e, 0xfb00, a[0]);
            ret(0)
        });
        e.register(0x0042_fa40, |e, a| {
            log(e, 0xfa40, a[0]);
            ret(0)
        });
        e.register(0x005c_3420, |e, a| {
            let source = e.mem.u32(0x0300_0800);
            let out = a[1];
            for i in 0..3 {
                let word = e.mem.u32(source + 4 * i);
                e.mem.set_u32(out + 4 * i, word);
            }
            ret(out)
        });
        vec![location, out]
    })
    .run()
    .assert_same();
}

#[test]
fn random_point_near_origin() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006d_33c0,
            pathfind_solvers_c::random_point_near_origin(Ptr, Ptr)
        ))
        .common()
        .by(base)
        .plain(0x006d_33c0)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            stand_ins(e);
            let request = e.mem.alloc(0x80);
            let out = e.mem.alloc(0x10);
            let origin = e.mem.alloc(0x28);
            let scenario = case.word(0);
            e.mem
                .set_u32(origin + 0x18, if scenario == 1 { 0 } else { 0x4000 });
            e.mem.set_u32(0x0300_0800, u32::from(scenario != 0));
            e.mem.set_u32(0x0300_0804, u32::from(scenario == 2));
            e.register(0x006d_dc00, |_, _| ret(0));
            e.register(0x004a_4240, |_, _| ret_f(0.5));
            e.mem.set_u32(request + 0xb0, 0x4000_0000);
            e.mem.set_u32(request + 0xb4, 0x4120_0000);
            e.register(0x0047_6b70, |_, a| {
                ret_f((f64::from(f32::from_bits(a[0])) + f64::from(f32::from_bits(a[1]))) * 0.5)
            });
            e.register(0x004e_44d0, |_, _| ret_f(0.5));
            e.register(0x004e_4490, |_, _| ret_f(0.25));
            e.mem.set_u32(0x0300_0808, origin);
            e.register(0x0048_d150, |e, _| ret(e.mem.u32(0x0300_0808)));
            e.register(0x005c_3420, |e, a| {
                let out = a[1];
                for i in 0..3 {
                    e.mem.set_u32(out + 4 * i, 0x3f80_0000 + i);
                }
                ret(out)
            });
            e.register(0x0055_47c0, |e, a| {
                if e.mem.u32(0x0300_0804) != 0 {
                    e.mem.set_u32(a[2], 0x40a0_0000);
                    ret(1)
                } else {
                    ret(0)
                }
            });
            vec![request, out]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn find_closest_point_on_navmesh() {
    Diff::new(entry!(
        0x006d_6f80,
        pathfind_solvers_c::find_closest_point_on_navmesh(u32, u32, Ptr, Ptr) -> bool
    ))
    .common()
    .inputs(&[
        Input::Of(&[0, 0x1000]),
        Input::Of(&[0, 0x2000]),
        Input::Of(&[0]),
        Input::Of(&[0]),
    ])
    .setup(|e, case| {
        let w = world(e);
        let location_scenario = case.word(0);
        let point_at_arg = point(e, [ONE, TWO, HALF]);
        let out = e.mem.alloc(0x10);
        e.mem.set_u32(w.location + 0x10, w.info);
        e.mem.set_u16(w.location + 0x24, 0);
        e.mem
            .set_u32(0x0300_0800, u32::from(location_scenario != 1));
        e.mem
            .set_u32(0x0300_0804, u32::from(location_scenario >= 2));
        if location_scenario >= 2 {
            e.mem.set_u32(w.location + 0x10, 0);
        }
        e.register(0x004f_f7e0, |e, a| {
            log(e, 0xf7e0, a[0]);
            ret(0)
        });
        e.register(0x006d_d6f0, |e, a| {
            log(e, 0xd6f0, a[1]);
            ret(e.mem.u32(0x0300_0800))
        });
        e.register(0x006d_dc00, |e, a| {
            log(e, 0xdc00, a[0]);
            ret(e.mem.u32(0x0300_0804))
        });
        e.register(0x0042_fb00, |e, a| {
            log(e, 0xfb00, a[0]);
            ret(0)
        });
        e.register(0x0042_fa40, |e, a| {
            log(e, 0xfa40, a[0]);
            ret(0)
        });
        vec![case.word(0), case.word(1), point_at_arg, out]
    })
    .run()
    .assert_same();
}

#[test]
fn float_array_insert() {
    Diff::new(entry!(
        0x006d_b540,
        pathfind_solvers_c::float_array_insert(Ptr, u32, Ptr)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 3]), Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        let data = e.mem.alloc(0x20);
        for i in 0..8 {
            e.mem.set_u32(data + 4 * i, 0x3f00_0000 + i);
        }
        let size = if case.word(0) == 0 { 1 } else { 4 };
        let this = array(e, data, size, 4);
        let item = e.mem.alloc(4);
        e.mem.set_u32(item, case.word(2));
        e.mem.set_u32(0x0300_0800, u32::from(case.word(0) == 1));
        e.register(0x006d_c320, |e, a| {
            log(e, 0xc320, a[1]);
            ret(0)
        });
        e.register(0x0043_8b90, |e, a| {
            ret(e.mem.u32(0x0300_0800) | u32::from(a[0] == 0))
        });
        e.register(0x009a_3910, |_, _| ret(8));
        e.register(0x0042_fb60, |e, a| {
            log(e, 0xfb60, a[1]);
            log(e, 0xfb61, a[2]);
            log(e, 0xfb62, a[3]);
            ret(0)
        });
        e.register(0x0072_6bf0, |e, a| {
            log(e, 0x6bf0, a[1]);
            ret(0)
        });
        vec![this, case.word(1), item]
    })
    .run()
    .assert_same();
}

// ---- The solvers and arrays of pathfind (pathfind_solvers_b) ----

/// The cell the stand-ins read their switch from, and the word they pass on.
const SOLVER_CONTROL: u32 = LOG + 0x1000;
const SOLVER_VALUE: u32 = LOG + 0x1004;

#[test]
fn solver_compute_teleport_door_path_length() {
    Diff::new(entry!(
        0x006d_4eb0,
        pathfind_solvers_b::compute_teleport_door_path_length(Ptr, Ptr, f32, u32, u32) -> f32
    ))
    .common()
    .plain(0x006d_4eb0)
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::F32,
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 0x3f80_0000, 0x4000_0000]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        let from = e.mem.alloc(0x20);
        let to = e.mem.alloc(0x20);
        e.mem.set_u32(SOLVER_CONTROL, case.word(3));
        e.mem.set_u32(SOLVER_VALUE, case.word(4) & 0x7f7f_ffff);
        e.register(0x006f_48b0, |e, a| {
            log(e, 0x48b0, a[0]);
            e.mem.set_u32(a[0], e.mem.u32(SOLVER_VALUE));
            ret(0)
        });
        // The teleport-door path builder is a family member (006d4d20), so it runs for real: the
        // world is the one its own test builds.
        e.register(0x0040_4eb0, |e, a| {
            log(e, 0x4eb0, a[4]);
            ret(0)
        });
        e.register(0x0040_4ee0, |e, a| {
            log(e, 0x4ee0, a[0]);
            ret(0)
        });
        e.register(0x006f_33b0, |e, a| {
            log(e, 0x33b0, a[0]);
            ret(0)
        });
        e.register(0x006f_4990, |e, a| {
            log(e, 0x4990, a[0]);
            ret(0)
        });
        e.register(0x006c_ee30, |e, a| {
            log(e, 0xee30, a[1]);
            ret(0)
        });
        e.register(0x006c_eea0, |e, a| {
            log(e, 0xeea0, a[1]);
            ret(0)
        });
        e.register(0x006f_34e0, |e, a| {
            for (i, word) in a.iter().enumerate() {
                log(e, 0x34e0 + i as u32, *word);
            }
            ret(e.mem.u32(SOLVER_CONTROL) & 1)
        });
        e.register(0x005c_3420, |e, a| {
            let out = a[1];
            for i in 0..3 {
                e.mem.set_u32(out + 4 * i, 0x4040_0000 + i);
            }
            ret(out)
        });
        e.register(0x006f_3460, |e, a| {
            log(e, 0x3460, a[0]);
            ret(0)
        });
        e.register(0x006f_49c0, |e, a| {
            log(e, 0x49c0, a[0]);
            ret_f(f64::from(f32::from_bits(e.mem.u32(a[0]))))
        });
        e.register(0x006f_4930, |e, a| {
            log(e, 0x4930, a[0]);
            ret(0)
        });
        vec![from, to, bits(case, 2), case.word(3), case.word(4)]
    })
    .run()
    .assert_same();
}

#[test]
fn solver_compute_low_path_distance() {
    Diff::new(entry!(
        0x006d_6200,
        pathfind_solvers_b::compute_low_path_distance(Ptr, Ptr, Ptr) -> bool
    ))
    .common()
    .plain(0x006d_6200)
    .inputs(&[
        Input::Word,
        Input::Word,
        Input::Of(&[0, 0x3f80_0000, 0x4000_0000]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        let from = e.mem.alloc(0x20);
        let to = e.mem.alloc(0x20);
        let out = e.mem.alloc(0x10);
        for i in 0..4 {
            e.mem.set_u32(out + 4 * i, 0xdead_beef);
        }
        e.mem.set_u32(SOLVER_CONTROL, case.word(0));
        e.mem.set_u32(SOLVER_VALUE, case.word(2) & 0x7f7f_ffff);
        e.register(0x006f_48b0, |e, a| {
            log(e, 0x48b0, a[0]);
            e.mem.set_u32(a[0], e.mem.u32(SOLVER_VALUE));
            ret(0)
        });
        e.register(0x00fd_f1d0, |_, _| ret(0));
        e.register(0x006f_49c0, |e, a| {
            log(e, 0x49c0, a[0]);
            ret_f(f64::from(f32::from_bits(e.mem.u32(a[0]))))
        });
        e.register(0x006f_4930, |e, a| {
            log(e, 0x4930, a[0]);
            ret(0)
        });
        vec![from, to, out]
    })
    .run()
    .assert_same();
}

#[test]
fn solver_get_navmesh_normal_for_location() {
    Diff::new(entry!(
        0x006d_9100,
        pathfind_solvers_b::get_navmesh_normal_for_location(Ptr, Ptr) -> bool
    ))
    .common()
    .plain(0x006d_9100)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let w = located(e, case);
        let out = outs(e);
        vec![w.location, out]
    })
    .run()
    .assert_same();
}

#[test]
fn solver_query_cell_form() {
    Diff::new(entry!(
        0x006d_9350,
        pathfind_solvers_b::query_cell_form(Ptr, u32, f32, Ptr) -> u32
    ))
    .common()
    .plain(0x006d_9350)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 7, 8, 15, 16, 23, 31]),
        Input::Of(&[0, 0x1234]),
        Input::F32,
        Input::Of(&[0]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        let control = case.word(0);
        let form = if control & 1 == 0 {
            0
        } else {
            e.mem.alloc(0x40)
        };
        let results = if control & 2 == 0 {
            0
        } else {
            let a = e.mem.alloc(0x20);
            e.mem
                .set_u32(a + 0xc, if control & 4 != 0 { 1 } else { 0x40 });
            a
        };
        e.mem.set_u32(SOLVER_CONTROL, control);
        e.register(0x0084_b5c0, |e, a| {
            log(e, 0xb5c0, a[0]);
            log(e, 0xb5c1, a[1]);
            ret(0)
        });
        e.register(0x0040_1170, |e, a| {
            log(e, 0x1170, a[0]);
            ret(if e.mem.u32(SOLVER_CONTROL) & 8 != 0 {
                0x41
            } else {
                0
            })
        });
        e.register(0x005f_36f0, |e, a| {
            log(e, 0x36f0, a[0]);
            ret(if e.mem.u32(SOLVER_CONTROL) & 16 != 0 {
                0x700
            } else {
                0
            })
        });
        e.register(0x0054_dc00, |e, a| {
            for w in [a[0], a[1], a[2], a[3]] {
                log(e, 0xdc00, w);
            }
            ret(0x1234)
        });
        vec![form, case.word(1), bits(case, 2), results]
    })
    .run()
    .assert_same();
}

#[test]
fn solver_get_nav_mesh_z_for_location() {
    Diff::new(entry!(
        0x006d_97b0,
        pathfind_solvers_b::get_nav_mesh_z_for_location(Ptr, Ptr, Ptr, Ptr) -> bool
    ))
    .common()
    .plain(0x006d_97b0)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        let w = world(e);
        let out = outs(e);
        let cell = e.mem.u32(w.location + 0x18);
        let world_space = e.mem.u32(w.location + 0x1c);
        vec![w.location + 4, cell, world_space, out]
    })
    .run()
    .assert_same();
}

#[test]
fn solver_scrap_array_ctor() {
    Diff::new(entry!(
        0x006d_b290,
        pathfind_solvers_b::scrap_array_ctor(Ptr, u32, u32, u32) -> Ptr
    ))
    .common()
    .plain(0x006d_b290)
    .inputs(&[
        Input::Word,
        Input::Of(&[0, 1]),
        Input::Of(&[0]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        let this = e.mem.alloc(0x20);
        for off in (0..0x20).step_by(4) {
            e.mem.set_u32(this + off, 0xdead_beef ^ off);
        }
        let vt = vtable(e);
        e.mem.set_u32(this, vt);
        e.register(0x006d_c100, |e, a| {
            log(e, 0xc100, a[0]);
            ret(0)
        });
        // The scrap array's own vtable, its allocate slot a stand-in like the others.
        e.map(0x0106_c000, 0x1000);
        for slot in (0..0x20).step_by(4) {
            e.mem.set_u32(0x0106_cc00 + slot, VT_FN + slot);
        }
        e.register(0x0040_1020, |_, _| ret(0x7700));
        e.register(0x00aa_42e0, |e, a| {
            log(e, 0x42e0, a[0]);
            ret(0x7710)
        });
        vec![this, case.word(1), case.word(2), case.word(3)]
    })
    .run()
    .assert_same();
}

#[test]
fn solver_candidate_array_add() {
    Diff::new(entry!(
        0x006d_b400,
        pathfind_solvers_b::candidate_array_add(Ptr, Ptr) -> u32
    ))
    .common()
    .plain(0x006d_b400)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        let buffer = e.mem.alloc(0x100);
        for off in (0..0x100).step_by(4) {
            e.mem.set_u32(buffer + off, 0x5a5a_0000 ^ off);
        }
        let this = array(e, buffer, 1, 4);
        let item = e.mem.alloc(0x20);
        for off in (0..0x20).step_by(4) {
            e.mem.set_u32(item + off, case.word(1) ^ 0xaa00_0000 ^ off);
        }
        e.register(0x006d_c130, |e, a| {
            for w in [a[0], a[1], a[2]] {
                log(e, 0xc130, w);
            }
            for i in 0..8 {
                e.mem.set_u32(a[1] + 4 * i, 0x1111_1111);
            }
            ret(0)
        });
        vec![this, item]
    })
    .run()
    .assert_same();
}

#[test]
fn solver_float_scrap_array_ctor() {
    Diff::new(entry!(
        0x006d_b7a0,
        pathfind_solvers_b::float_scrap_array_ctor(Ptr, u32, u32, u32) -> Ptr
    ))
    .common()
    .plain(0x006d_b7a0)
    .inputs(&[Input::Word, Input::Word, Input::Word, Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        stand_ins(e);
        let this = e.mem.alloc(0x20);
        for off in (0..0x20).step_by(4) {
            e.mem.set_u32(this + off, 0xfeed_face ^ off);
        }
        e.register(0x0042_f800, |e, a| {
            log(e, 0xf800, a[0]);
            ret(0)
        });
        e.register(0x0042_fcb0, |e, a| {
            for w in [a[0], a[1], a[2]] {
                log(e, 0xfcb0, w);
            }
            ret(0)
        });
        e.register(0x0040_1020, |_, _| ret(0x7700));
        e.register(0x00aa_42e0, |e, a| {
            log(e, 0x42e0, a[0]);
            ret(0x7710)
        });
        vec![this, case.word(1), case.word(2), case.word(3)]
    })
    .run()
    .assert_same();
}

#[test]
fn solver_crossed_triangle_scrap_array_ctor() {
    Diff::new(entry!(
        0x006d_b890,
        pathfind_solvers_b::crossed_triangle_scrap_array_ctor(Ptr, u32, u32, u32) -> Ptr
    ))
    .common()
    .plain(0x006d_b890)
    .inputs(&[Input::Word, Input::Word, Input::Word, Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        stand_ins(e);
        let this = e.mem.alloc(0x20);
        for off in (0..0x20).step_by(4) {
            e.mem.set_u32(this + off, 0xcafe_0000 ^ off);
        }
        e.register(0x006d_c370, |e, a| {
            log(e, 0xc370, a[0]);
            ret(0)
        });
        e.register(0x006d_c440, |e, a| {
            for w in [a[0], a[1], a[2]] {
                log(e, 0xc440, w);
            }
            ret(0)
        });
        e.register(0x0040_1020, |_, _| ret(0x7700));
        e.register(0x00aa_42e0, |e, a| {
            log(e, 0x42e0, a[0]);
            ret(0x7710)
        });
        vec![this, case.word(1), case.word(2), case.word(3)]
    })
    .run()
    .assert_same();
}

#[test]
fn solver_cover_location_array_add() {
    Diff::new(entry!(
        0x006d_bd90,
        pathfind_solvers_b::cover_location_array_add(Ptr, Ptr) -> u32
    ))
    .common()
    .plain(0x006d_bd90)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        let buffer = e.mem.alloc(0x200);
        for off in (0..0x200).step_by(4) {
            e.mem.set_u32(buffer + off, 0x1234_0000 ^ off);
        }
        let this = array(e, buffer, 1, 4);
        let item = e.mem.alloc(0x54);
        for off in (0..0x54).step_by(4) {
            e.mem.set_u32(item + off, case.word(1) ^ 0x5500_0000 ^ off);
        }
        e.register(0x006d_c500, |e, a| {
            log(e, 0xc500, a[0]);
            let index = e.mem.u32(a[0] + 8);
            e.mem.set_u32(a[0] + 8, index + 1);
            ret(index)
        });
        e.register(0x006d_be40, |e, a| {
            for w in [a[0], a[1], a[2]] {
                log(e, 0xbe40, w);
            }
            for i in 0..0x15 {
                e.mem.set_u32(a[1] + 4 * i, 0x2222_2222);
            }
            ret(0)
        });
        e.register(0x006e_4430, |e, a| {
            log(e, 0x4430, a[0]);
            log(e, 0x4431, a[1]);
            ret(0)
        });
        vec![this, item]
    })
    .run()
    .assert_same();
}
