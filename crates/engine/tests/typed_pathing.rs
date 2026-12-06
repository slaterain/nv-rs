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
use engine_fallout_pathfinding::units::fallout_shared_pathfinding::navmesh_util;
use engine_typed::pathing::{
    self, area_point_test, array_destructors, avoid_node, builder_accessors, builder_nodes,
    builder_run, cover_request, location, los, los_grid, los_map, los_request, manager_events,
    manager_messages, manager_result, manager_state, max_cost, mesh_util, navmesh, navmesh_arrays,
    navmesh_bounds, navmesh_misc, navmesh_records, ni_pointer_map, obstacle, obstacle_build,
    obstacle_containers, obstacle_data, obstacle_debug, obstacle_geometry, obstacle_listener_ctors,
    obstacle_listeners, obstacle_manager, obstacle_manager_life, obstacle_ops, obstacle_portals,
    obstacle_update, path_arrays, path_holders, pathfind, pathfind_accessors, point,
    portal_edge_swap, pov, pov_arrays, pov_search, pov_search_misc, request, scrap_records, search,
    search_variants, smoother_arrays, smoother_pov, task_messages, triangle,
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
    (0x006c_09f0, &HOLDER),
    (0x0069_ad00, &HOLDER),
    (0x006d_d610, &HOLDER),
    (0x006d_d640, &HOLDER),
    (0x006c_3ba0, &HOLDER),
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
    (0x006d_b4f0, &[0x006d_bbb0]),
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
    (0x006c_09f0, &[0x0069_0890]),
    (0x006c_9920, &[0x006c_ef10]),
    (0x006c_99c0, &[0x006c_ef10]),
    (0x006c_9a70, &[0x006c_ef10]),
    (0x006c_9fc0, &[0x006e_8f40]),
    (0x006e_9c90, &[0x006e_9e20]),
    (
        0x006c_3ba0,
        &[0x0068_efd0, 0x0068_f0a0, 0x0068_f1d0, 0x0068_f2c0],
    ),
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
            e.register_double(0x00b0_0ae0, move |_, _| ret(start));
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
            e.register(0x00b0_0bc0, |_, _| ret(0));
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
        e.register(0x006d_3b20, |_, _| Ret::default());
        e.register(0x00aa_1460, |_, _| Ret::default());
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
        0x0049_f8f0,
        0x006d_c590,
        0x0072_ba80,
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
        .goes_by_address(&[0x0084_54f0])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            stand_ins(e);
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
        e.register(0x006d_ad70, |_, _| Ret::default());
        e.register(0x00aa_1460, |_, _| Ret::default());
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

/// A manager block (`0x1a4` bytes) with both listener pointers from the case's word.
fn manager(e: &mut Engine, word: u32) -> u32 {
    let m = e.mem.alloc(0x1a4);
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

/// The vtable slots that stand in for a map's hash (one per setup, reading the case's cells) and
/// its key compare.
const MAP_HASH_OM: u32 = 0x7100_0004;
const MAP_HASH_OP: u32 = 0x7200_0004;
const MAP_EQUAL: u32 = 0x7300_0008;

/// The key the obstacle code looks up, and one that hashes to its bucket.
const MAP_KEY: u32 = 0x44;
const MAP_COLLIDING_KEY: u32 = 0x48;

/// The key compare (a hit answers AL 1, a miss AL 0 with the rest of EAX set, as a compare that
/// writes only AL leaves it) and the `NiPointer` assignment of the maps `map_stand_in` makes.
fn map_stand_in_stubs(e: &mut Engine) {
    e.register(MAP_EQUAL, |e, a| {
        log(e, 0x7308, a[2]);
        ret(if a[1] == a[2] { 0xab01 } else { 0x0100 })
    });
    e.register(0x006e_5cc0, |e, a| {
        log(e, 0x006e_5cc0, a[0]);
        let value = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], value);
        ret(0)
    });
}

/// A map hash: the key modulo the four buckets; the values of the items are the prepared cell's.
fn map_hash(e: &mut Engine, this: u32, key: u32, prepared_cell: u32) -> Ret {
    let table = e.mem.u32(this + 8);
    let prepared = e.mem.u32(prepared_cell);
    for bucket in 0..4 {
        let mut item = e.mem.u32(table + 4 * bucket);
        while item != 0 {
            e.mem.set_u32(item + 8, prepared);
            item = e.mem.u32(item);
        }
    }
    ret(key % 4)
}

/// A real `NiTMap` at `at` of four buckets: the bucket of [`MAP_KEY`] holds a colliding key first,
/// then [`MAP_KEY`] itself when `hit`.
fn map_stand_in(e: &mut Engine, at: u32, hash: u32, hit: bool) {
    let vt = e.mem.alloc(0xc);
    e.mem.set_u32(vt + 4, hash);
    e.mem.set_u32(vt + 8, MAP_EQUAL);
    let table = e.mem.alloc(0x10);
    let mut chain = 0;
    if hit {
        chain = e.mem.alloc(0xc);
        e.mem.set_u32(chain + 4, MAP_KEY);
    }
    let colliding = e.mem.alloc(0xc);
    e.mem.set_u32(colliding, chain);
    e.mem.set_u32(colliding + 4, MAP_COLLIDING_KEY);
    e.mem.set_u32(table + 4 * (MAP_KEY % 4), colliding);
    e.mem.set_u32(at, vt);
    e.mem.set_u32(at + 8, table);
}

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
    array_add_stand_in(e);
    map_stand_in_stubs(e);
    debug_box_stubs(e);
    e.register(MAP_HASH_OM, |e, a| {
        map_hash(e, a[0], a[1], OM_CELL_PREPARED)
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
    e.register(0x0056_09b0, |e, a| {
        log(e, 0x0056_09b0, a[0]);
        ret(e.mem.u32(OM_CELL_ACTIVE))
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
    overlap_stand_ins(e, OM_CELL_OVERLAP);
    e.register(VT_NULL, |_, _| ret(0));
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

/// A manager block of `0x1a4` bytes with the case's draw flag, fixed listener pointers and a
/// [`debug_node`] as the obstacle root node.
fn obstacle_manager(e: &mut Engine, draw: u8) -> u32 {
    let m = e.mem.alloc(0x1a4);
    let hit = e.mem.u32(OM_CELL_MAP) != 0;
    map_stand_in(e, m + 0x1c, MAP_HASH_OM, hit);
    e.mem.set_u8(m + 0x198, draw);
    let root = debug_node(e);
    e.mem.set_u32(m + 0x19c, root);
    e.mem.set_u32(m + 0x120, 0x1111);
    e.mem.set_u32(m + 0x124, 0x2222);
    m
}

/// An `ObstacleData` block: a rigid body holding `0x5000 + index` and no Havok object (its word at
/// +8 is 0, so `006c2650` stops at once), the active flag and world bounds that keep it (`006c3440`
/// sets it again: 100 high when active, flat otherwise), and `navmeshes` (0 to 2) recorded
/// `NavMeshInfo`s (`0x6000 + 0x10 * index + k`). `Navmeshes` is the `BSSimpleArray<NavMeshInfo*>`
/// embedded at +0x78 (vtable, data +0x7c, size +0x80, capacity +0x84), as both versions read it, so
/// the loops over the record run.
fn obstacle_data_block(e: &mut Engine, index: u32, active: u8, navmeshes: u32) -> u32 {
    obstacle_constants(e);
    let o = e.mem.alloc(0x8c);
    let rb = e.mem.alloc(0x10);
    e.mem.set_u32(rb, 0x5000 + index);
    e.mem.set_u32(o + 0x0c, rb);
    e.mem.set_u8(o + 0x74, active);
    if active != 0 {
        e.mem.set_u32(o + 0x6c, 0x42c8_0000);
    }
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
    let data = e.mem.alloc(0x20);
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

/// The exe's constants the obstacle build and tests read: the thresholds 48, 16 and 15
/// (`0106c3a4`..`0106c3ac`), the doubles 4096 (`01017a10`) and 128 (`0102e430`), the float 4096
/// (`01017a3c`), the up vector (`011a9484`) and the C runtime's SSE2 flag (`01270a6c`, set).
fn obstacle_constants(e: &mut Engine) {
    for page in [0x0106_c000, 0x0102_e000, 0x011a_9000, 0x0127_0000] {
        e.map(page, 0x1000);
    }
    e.mem.set_u32(0x0127_0a6c, 1);
    for (a, v) in [
        (0x0106_c3a4, 0x4240_0000),
        (0x0106_c3a8, 0x4180_0000),
        (0x0106_c3ac, 0x4170_0000),
        (0x0101_7a3c, 0x4580_0000),
    ] {
        e.mem.set_u32(a, v);
    }
    e.mem.set_u64(0x0101_7a10, 4096.0f64.to_bits());
    e.mem.set_u64(0x0102_e430, 128.0f64.to_bits());
    point_at(e, 0x011a_9484, [0, 0, ONE]);
}

/// `BSSimpleArray::Add` (`007cb2e0`): logged, and the word appended when the array has room.
fn array_add_stand_in(e: &mut Engine) {
    e.register(0x007c_b2e0, |e, a| {
        log(e, 0x007c_b2e0, a[0]);
        let value = e.mem.u32(a[1]);
        log(e, 0x007c_b2e0 + 1, value);
        let size = e.mem.u32(a[0] + 8);
        if size < e.mem.u32(a[0] + 0xc) {
            let data = e.mem.u32(a[0] + 4);
            e.mem.set_u32(data + 4 * size, value);
            e.mem.set_u32(a[0] + 8, size + 1);
        }
        ret(0)
    });
}

/// A growing array's next slot (`00761540`) as the exe takes it, over the older stand-in of
/// [`obstacle_ops_stubs`] that only counts: a full array (`00438b90`) without a capacity gets a
/// first buffer of 4 from its allocator (vtable +4), a full one with a capacity grows (`009a3910`,
/// `0042fc00`, whose reallocation through vtable +0xc of a [`vtable`] keeps the old capacity's
/// words, as the allocator's does); then the count one more. Logged; answers the new slot's index.
fn array_add_slot_stand_in(e: &mut Engine) {
    e.register(VT_FN + 0xc, |e, a| {
        log(e, 0xc, a[1]);
        let fresh = e.mem.alloc(a[2].max(1) * 4);
        let kept = e.mem.u32(a[0] + 0xc).min(a[2]);
        for k in 0..kept {
            let word = e.mem.u32(a[1] + 4 * k);
            e.mem.set_u32(fresh + 4 * k, word);
        }
        ret(fresh)
    });
    e.register(0x0076_1540, |e, a| {
        log(e, 0x0076_1540, a[0]);
        let array = a[0];
        if e.call(0x0043_8b90, &args![array]).u32() & 0xff != 0 {
            if e.mem.u32(array + 0xc) == 0 {
                let buffer = e.vcall(array, 4, &args![4u32]).u32();
                e.mem.set_u32(array + 4, buffer);
                e.mem.set_u32(array + 0xc, 4);
            } else {
                let capacity = e.call(0x009a_3910, &args![array]).u32();
                let count = e.mem.u32(array + 8);
                e.call(0x0042_fc00, &args![array, capacity, count]);
                e.mem.set_u32(array + 0xc, capacity);
            }
        }
        let count = e.mem.u32(array + 8);
        e.mem.set_u32(array + 8, count + 1);
        ret(count)
    });
}

/// The cell [`overlap_stand_ins`]' current cell answers (its interior cell unless a test puts
/// another), the address of the word holding the navmesh count, and the navmesh array.
const OVERLAP_CELL: u32 = 0x0300_2fd0;
const OVERLAP_COUNT: u32 = 0x0300_2fd4;
const OVERLAP_NAVMESHES: u32 = 0x0300_2fdc;

/// The callees of the overlap query (`006c2050`) outside the families: the current cell
/// (`00457070`), an interior cell whose navmesh array (`+0x64`) holds as many navmeshes as the
/// word at `count` says when asked (their infos at +0x104 are `0x777 + k`), the cell array's
/// constructor and destructor, the holder of a navmesh (`00464f60`), the box test (true), the
/// holder's drop and the add to the found array, which appends the navmesh. All logged.
fn overlap_stand_ins(e: &mut Engine, count: u32) {
    obstacle_constants(e);
    let navmeshes = e.mem.alloc(0x10);
    let list = e.mem.alloc(8);
    for k in 0..2 {
        let navmesh = e.mem.alloc(0x108);
        e.mem.set_u32(navmesh + 0x104, 0x777 + k);
        e.mem.set_u32(list + 4 * k, navmesh);
    }
    e.mem.set_u32(navmeshes + 4, list);
    let cell = e.mem.alloc(0x68);
    e.mem.set_u32(cell + 0x24, 1);
    e.mem.set_u32(cell + 0x64, navmeshes);
    e.mem.set_u32(OVERLAP_CELL, cell);
    e.mem.set_u32(OVERLAP_COUNT, count);
    e.mem.set_u32(OVERLAP_NAVMESHES, navmeshes);
    e.register(0x0045_7070, |e, a| {
        log(e, 0x0045_7070, a[0]);
        let n = e.mem.u32(e.mem.u32(OVERLAP_COUNT));
        e.mem.set_u32(e.mem.u32(OVERLAP_NAVMESHES) + 8, n);
        ret(e.mem.u32(OVERLAP_CELL))
    });
    e.register(0x006c_6d40, |e, a| {
        log(e, 0x006c_6d40, a[1]);
        let data = e.mem.alloc(0x80);
        e.mem.set_u32(a[0] + 4, data);
        e.mem.set_u32(a[0] + 8, 0);
        e.mem.set_u32(a[0] + 0xc, 0x20);
        ret(a[0])
    });
    e.register(0x006c_6e00, |e, a| {
        log(e, 0x006c_6e00, e.mem.u32(a[0] + 8));
        ret(0)
    });
    e.register(0x0046_4f60, |e, a| {
        log(e, 0x0046_4f60, a[2]);
        let navmesh = e.mem.u32(e.mem.u32(a[0] + 4) + 4 * a[2]);
        e.mem.set_u32(a[1], navmesh);
        ret(a[1])
    });
    e.register(0x006d_93d0, |e, a| {
        log(e, 0x006d_93d0, e.mem.u32(a[1] + 8));
        ret(1)
    });
    e.register(0x0042_fa40, |e, a| {
        log(e, 0x0042_fa40, e.mem.u32(a[0]));
        ret(0)
    });
    e.register(0x0042_f850, |e, a| {
        let navmesh = e.mem.u32(a[1]);
        log(e, 0x0042_f850, navmesh);
        let n = e.mem.u32(a[0] + 8);
        let data = e.mem.alloc(4 * (n + 1));
        for k in 0..n {
            let w = e.mem.u32(e.mem.u32(a[0] + 4) + 4 * k);
            e.mem.set_u32(data + 4 * k, w);
        }
        e.mem.set_u32(data + 4 * n, navmesh);
        e.mem.set_u32(a[0] + 4, data);
        e.mem.set_u32(a[0] + 8, n + 1);
        e.mem.set_u32(a[0] + 0xc, n + 1);
        ret(0)
    });
}

/// The `typed_call!`s of the obstacle code into families the obstacle tests don't name: the
/// dispatch, game update, multibound, extra data, C runtime, float helper, scene, AI, animation and
/// forms functions, each run directly by its own family's tests (the container and
/// `ReferenceObstacleArray` tests here name the AI, scene and dispatch families).
const OBSTACLE_BY_ADDRESS: &[u32] = &[
    0x0084_54f0,
    0x0042_5fd0,
    0x0045_0ff0,
    0x0070_ec90,
    0x0062_0b80,
    0x0042_fa40,
    0x0042_f850,
    0x00ec_62c0,
    0x0040_1050,
    0x0047_6a80,
    0x0047_69c0,
    0x0047_68c0,
    0x0043_f8d0,
    0x004b_4500,
    0x0040_ebd0,
    0x0040_4010,
    0x004b_3ae0,
    0x0082_5c00,
    0x0040_1970,
    0x0040_f6e0,
    0x0040_8d60,
    0x006e_5cc0,
    0x0066_b0d0,
    0x0045_cec0,
    0x0082_2510,
    0x004a_4460,
    0x0049_68b0,
    0x0049_6910,
    0x0048_39c0,
    0x0040_4eb0,
    0x0040_4ee0,
    0x004b_9ba0,
    0x0048_3710,
    0x0042_fb00,
    0x0040_3e20,
    0x004a_3c90,
    0x0041_4430,
    0x0044_0460,
    0x0043_d410,
    0x00a5_ecb0,
    0x00a5_a040,
    0x00a5_9c60,
];

/// A reference whose 3D node (virtual slot `0x1d0`) is null: form id `0x44` at `+0xc`, a base form
/// at `+0x20`.
fn reference_without_3d(e: &mut Engine) -> u32 {
    let reference = e.mem.alloc(0x24);
    let vt = e.mem.alloc(0x1d4);
    e.mem.set_u32(vt + 0x1d0, VT_NULL);
    e.mem.set_u32(reference, vt);
    e.mem.set_u32(reference + 0xc, 0x44);
    let form = e.mem.alloc(8);
    e.mem.set_u32(reference + 0x20, form);
    reference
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
    .goes_by_address(OBSTACLE_BY_ADDRESS)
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
        vec![manager, reference_without_3d(e)]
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
    .goes_by_address(OBSTACLE_BY_ADDRESS)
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
    .goes_by_address(OBSTACLE_BY_ADDRESS)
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
    array_add_stand_in(e);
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
    map_stand_in_stubs(e);
    debug_box_stubs(e);
    e.register(MAP_HASH_OP, |e, a| map_hash(e, a[0], a[1], OP_PREPARED));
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
    e.register(0x006c_5c50, |e, a| {
        log(e, 0x006c_5c50, a[0]);
        log(e, 0x006c_5c50 + 1, a[1]);
        ret(0)
    });
    e.register(0x0076_1540, |e, a| {
        log(e, 0x0076_1540, a[0]);
        let count = e.mem.u32(a[0] + 8);
        e.mem.set_u32(a[0] + 8, count + 1);
        ret(count)
    });
    e.register(0x0082_2780, |e, a| {
        log(e, 0x0082_2780, a[1]);
        log(e, 0x0082_2781, a[2]);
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
    overlap_stand_ins(e, OP_OVERLAP);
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

/// A manager block of `0x1a4` bytes with the case's draw flag and a [`debug_node`] as the
/// obstacle root node.
fn ops_manager(e: &mut Engine, draw: u8) -> u32 {
    let m = e.mem.alloc(0x1a4);
    let cell = e.mem.u32(OP_MAP);
    for (map, hit) in [
        (0x1c, cell != 0),
        (0x100, cell & 2 != 0),
        (0x110, cell & 1 != 0),
    ] {
        map_stand_in(e, m + map, MAP_HASH_OP, hit);
    }
    e.mem.set_u8(m + 0x198, draw);
    e.mem.set_u32(m + 0x120, 0x1111);
    e.mem.set_u32(m + 0x124, 0x2222);
    let root = debug_node(e);
    e.mem.set_u32(m + 0x19c, root);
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
        .goes_by_address(OBSTACLE_BY_ADDRESS)
        .plain(0x006c_0dc0)
        .inputs(&[
            Input::Of(&[0, 0x1c]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            obstacle_ops_stubs(e);
            ops_obstacles_enabled(e);
            e.mem.set_u32(OP_FORM_TYPE, case.word(0));
            e.mem.set_u32(OP_SLIDING, case.word(1));
            e.mem.set_u32(OP_CONTAINS, case.word(2));
            e.mem.set_u32(OP_MAP, case.word(3));
            vec![ops_manager(e, 0), reference_without_3d(e)]
        })
        .run()
        .assert_same();
}

#[test]
fn door_gone() {
    Diff::new(entry!(0x006c_1060, obstacle_ops::door_gone(Ptr, u32)))
        .common()
        .goes_by_address(OBSTACLE_BY_ADDRESS)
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
            vec![ops_manager(e, 0), reference_without_3d(e)]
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
    .goes_by_address(OBSTACLE_BY_ADDRESS)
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
        vec![manager, 0x44, reference_without_3d(e)]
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
    .goes_by_address(OBSTACLE_BY_ADDRESS)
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
    .goes_by_address(OBSTACLE_BY_ADDRESS)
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

// ---- The search link, obstacle and portal edge swap arrays, the obstacle records and the debug geometry map ----

#[test]
fn search_link_array_drop() {
    Diff::new(entry!(
        0x006a_bdc0,
        array_destructors::search_link_array_drop(Ptr<_>)
    ))
    .common()
    .plain(0x006a_bdc0)
    .inputs(&[Input::Of(&[0, 0x0106_b8c8])])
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
fn search_link_scrap_array_drop() {
    Diff::new(entry!(
        0x006a_bde0,
        array_destructors::search_link_scrap_array_drop(Ptr<_>)
    ))
    .common()
    .plain(0x006a_bde0)
    .inputs(&[Input::Of(&[0, 0x0106_b8b4])])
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
fn obstacle_vertex_array_drop() {
    Diff::new(entry!(
        0x006b_f870,
        array_destructors::obstacle_vertex_array_drop(Ptr<_>)
    ))
    .common()
    .plain(0x006b_f870)
    .inputs(&[Input::Of(&[0, 0x0106_c324])])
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
fn obstacle_edge_array_drop() {
    Diff::new(entry!(
        0x006b_fab0,
        array_destructors::obstacle_edge_array_drop(Ptr<_>)
    ))
    .common()
    .plain(0x006b_fab0)
    .inputs(&[Input::Of(&[0, 0x0106_c34c])])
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
fn any_element_contains() {
    Diff::new(entry!(0x006b_f2d0, area_point_test::any_element_contains(Ptr, Ptr) -> bool))
        .common()
        .plain(0x006b_f2d0)
        .goes_by_address(OBSTACLE_BY_ADDRESS)
        .inputs(&[
            Input::Of(&[0, 1, 3]),
            Input::Flag,
            Input::Of(&[0x4348_0000, 0x7fa0_0001]),
            Input::Of(&[0x4200_0000, 0x7f80_0001]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            e.map(0x0102_226c, 4);
            e.mem.set_u32(0x0102_226c, case.word(2));
            e.mem.set_u32(0x0101_e340, case.word(3));
            let this = e.mem.alloc(0x20);
            let owner = e.mem.alloc(0x30);
            e.mem.set_u32(this + 8, owner);
            e.mem.set_u32(owner + 0x28, case.word(0));
            point_test_obstacle(e, this + 4, case.word(1));
            vec![this, point(e, [ONE, TWO, HALF])]
        })
        .run()
        .assert_same();
}

/// The stand-ins of the scrap heap allocators: the block is the one the setup put at `heap + 8`
/// and the placement step answers it.
fn scrap_record_stubs(e: &mut Engine) {
    e.register(0x00aa_54a0, |e, a| {
        log(e, 0x54a0, a[1]);
        log(e, 0x54a1, a[2]);
        ret(e.mem.u32(a[0] + 8))
    });
    e.register(0x006e_6da0, |e, a| {
        log(e, 0x6da0, a[0]);
        ret(a[1])
    });
    e.register(0x0063_3c90, |e, a| {
        log(e, 0x3c90, a[0]);
        log(e, 0x3c91, a[1]);
        e.mem.set_u32(a[0], 0x3c90_3c90);
        ret(a[0])
    });
    e.register(0x0062_40d0, |e, a| {
        log(e, 0x40d0, a[0]);
        e.mem.set_u32(a[0], 0x40d0_40d0);
        ret(a[0])
    });
}

/// A 0x40-byte block of 0x5a bytes for the scrap heap at `this + 0xC` to hand out (null when
/// `null` is set).
fn scrap_block(e: &mut Engine, this: u32, null: u32) {
    scrap_record_stubs(e);
    e.mem.set_u32(0x010a_2720, 0x40);
    let block = e.mem.alloc(0x40);
    for i in 0..0x40 {
        e.mem.set_u8(block + i, 0x5a);
    }
    e.mem
        .set_u32(this + 0xc + 8, if null != 0 { 0 } else { block });
}

#[test]
fn obstacle_vertex_new() {
    Diff::new(entry!(0x006b_f480, scrap_records::vertex_new(Ptr, u16, u8, u8, u8) -> Ptr))
        .common()
        .plain(0x006b_f480)
        .inputs(&[
            Input::Of(&[0, 0x1234, 0xffff]),
            Input::Of(&[0, 1, 0xff]),
            Input::Of(&[0, 7]),
            Input::Of(&[3, 0x80]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            let this = e.mem.alloc(0x10);
            for i in 0..0x10 {
                e.mem.set_u8(this + i, 0x6b);
            }
            vec![this, case.word(0), case.word(1), case.word(2), case.word(3)]
        })
        .run()
        .assert_same();
}

/// The vertex record of the cutter mesh's vertex 0 or 4, its flags at +3 and +4 unset (settled by the triangle
/// list) or either set.
#[test]
fn vertex_alloc() {
    Diff::new(entry!(0x006b_f3c0, scrap_records::vertex_alloc(Ptr, u16, u8, u8, u8) -> Ptr))
        .common()
        .reached()
        .plain(0x006b_f3c0)
        .inputs(&[
            Input::Of(&[0, 4]),
            Input::Of(&[0, 0xff]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, case| {
            let c = cutter(e, [0, 0, 0], 0, [0; 4], LISTS[case.word(3) as usize]);
            scrap_block(e, c.this, 0);
            let (flag_3, flag_4) = [(0, 0), (7, 0), (0, 3)][case.word(2) as usize];
            vec![c.this, case.word(0), case.word(1), flag_3, flag_4]
        })
        .run()
        .assert_same();
}

#[test]
fn edge_new() {
    Diff::new(entry!(0x006b_f570, scrap_records::edge_new(Ptr, u32, u32, u32) -> Ptr))
        .common()
        .plain(0x006b_f570)
        .inputs(&[
            Input::Of(&[0, 0x1234_5678]),
            Input::Of(&[1, 0xffff_ffff]),
            Input::Of(&[0xdead_beef]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            scrap_record_stubs(e);
            let this = e.mem.alloc(0x30);
            for i in 0..0x30 {
                e.mem.set_u8(this + i, 0x6b);
            }
            vec![this, case.word(0), case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn edge_alloc() {
    Diff::new(entry!(0x006b_f4d0, scrap_records::edge_alloc(Ptr, u32, u32, u32) -> Ptr))
        .common()
        .plain(0x006b_f4d0)
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0x1234_5678]),
            Input::Of(&[9]),
            Input::Of(&[5]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            let this = e.mem.alloc(0x20);
            scrap_block(e, this, case.word(0));
            vec![this, case.word(1), case.word(2), case.word(3)]
        })
        .run()
        .assert_same();
}

#[test]
fn portal_edge_swap_element_at() {
    Diff::new(entry!(
        0x006b_f670,
        portal_edge_swap::element_at(Ptr<_>, u32) -> u32
    ))
    .common()
    .plain(0x006b_f670)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        vec![array(e, 0x4000, 0, 0), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn portal_edge_swap_append() {
    Diff::new(entry!(
        0x006b_f730,
        portal_edge_swap::append(Ptr<_>, u32) -> u32
    ))
    .common()
    .plain(0x006b_f730)
    .inputs(&[Input::Of(&[0, 2, 0x4000_0001]), Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x006b_fd40, |e, a| {
            log(e, 0xfd40, a[0]);
            e.mem.set_u32(a[0] + 4, 0x8000);
            ret(e.mem.u32(a[0] + 8))
        });
        e.register(0x006b_fdd0, |e, a| {
            log(e, 0xfdd0, a[1]);
            log(e, 0xfdd1, a[2]);
            ret(0)
        });
        e.register(0x006b_fc40, |e, a| {
            log(e, 0xfc40, a[0]);
            log(e, 0xfc41, a[1]);
            ret(a[0])
        });
        vec![array(e, 0x4000, case.word(0), 0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn portal_edge_swap_allocate() {
    Diff::new(entry!(0x006b_f780, portal_edge_swap::allocate(Ptr, u32) -> u32))
        .common()
        .plain(0x006b_f780)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x0040_1000, |e, a| {
                log(e, 0x1000, a[0]);
                ret(a[0] ^ 0x55)
            });
            vec![0, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn portal_edge_swap_reallocate() {
    Diff::new(entry!(0x006b_f7b0, portal_edge_swap::reallocate(Ptr, u32, u32) -> u32))
        .common()
        .plain(0x006b_f7b0)
        .inputs(&[Input::Of(&[0, 0x1000]), Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x0042_f5d0, |e, a| {
                log(e, 0xf5d0, a[0]);
                log(e, 0xf5d1, a[1]);
                ret(a[0] ^ a[1])
            });
            vec![0, case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn compare_words() {
    Diff::new(entry!(0x006b_fb30, portal_edge_swap::compare_words(u32, u32) -> i32))
        .common()
        .plain(0x006b_fb30)
        .inputs(&[
            Input::Of(&[0, 1, 0xffff_0000, 0xffff_ffff]),
            Input::Of(&[0, 1, 0xffff_0000, 0xffff_ffff]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            let (a, b) = (e.mem.alloc(4), e.mem.alloc(4));
            e.mem.set_u32(a, case.word(0));
            e.mem.set_u32(b, case.word(1));
            vec![a, b]
        })
        .run()
        .assert_same();
}

fn handles(e: &mut Engine, case: &Case) -> Vec<u32> {
    stand_ins(e);
    let (a, b) = (e.mem.alloc(0x10), e.mem.alloc(0x10));
    for (at, word) in [(0, 7), (4, 0x0001_0005), (8, 9)] {
        e.mem.set_u32(a + at, word);
        e.mem.set_u32(b + at, word);
    }
    e.mem.set_u16(b + 6, 0x7777);
    match case.word(0) {
        1 => e.mem.set_u32(b, 8),
        2 => e.mem.set_u16(b + 4, 6),
        3 => e.mem.set_u32(b + 8, 1),
        _ => {}
    }
    vec![a, b]
}

#[test]
fn handles_equal_callback() {
    Diff::new(entry!(0x006b_fb70, portal_edge_swap::handles_equal_callback(u32, u32) -> u8))
        .common()
        .plain(0x006b_fb70)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(handles)
        .run()
        .assert_same();
}

#[test]
fn handles_equal() {
    Diff::new(entry!(0x006b_fb90, portal_edge_swap::handles_equal(Ptr, Ptr) -> u8))
        .common()
        .plain(0x006b_fb90)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(handles)
        .run()
        .assert_same();
}

#[test]
fn pointer_array_add() {
    Diff::new(entry!(
        0x006c_61b0,
        ni_pointer_map::array_add(Ptr<_>, u32) -> u32
    ))
    .common()
    .plain(0x006c_61b0)
    .inputs(&[Input::Of(&[0, 3, 0x4000_0001]), Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x0076_1540, |e, a| {
            log(e, 0x1540, a[0]);
            ret(e.mem.u32(a[0] + 8))
        });
        e.register(0x0082_2780, |e, a| {
            log(e, 0x2780, a[1]);
            log(e, 0x2781, a[2]);
            e.mem.set_u32(a[0] + 4, 0x9000);
            ret(0)
        });
        e.register(0x006e_5cc0, |e, a| {
            log(e, 0x5cc0, a[0]);
            log(e, 0x5cc1, a[1]);
            ret(0)
        });
        vec![array(e, 0x5000, case.word(0), 0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn pointer_map_get() {
    Diff::new(entry!(0x006c_62d0, ni_pointer_map::map_get(Ptr, u32, Ptr) -> bool))
        .common()
        .plain(0x006c_62d0)
        .inputs(&[Input::Of(&[5, 9, 13, 17, 6, 8, 0])])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x7000_0004, |e, a| {
                log(e, 0x7004, a[1]);
                ret(a[1] % 4)
            });
            e.register(0x7000_0008, |e, a| {
                log(e, 0x7008, a[2]);
                ret(if a[1] == a[2] { 0xab01 } else { 0x0100 })
            });
            e.register(0x006e_5cc0, |e, a| {
                log(e, 0x5cc0, a[0]);
                let value = e.mem.u32(a[1]);
                e.mem.set_u32(a[0], value);
                ret(0)
            });
            e.put_vtable(0x9100_0000, &[0, 0x7000_0004, 0x7000_0008]);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this, 0x9100_0000);
            let table = e.mem.alloc(0x10);
            e.mem.set_u32(this + 8, table);
            let third = e.mem.alloc(0xc);
            e.mem.set_u32(third + 4, 13);
            e.mem.set_u32(third + 8, 0x0ddd);
            let second = e.mem.alloc(0xc);
            e.mem.set_u32(second, third);
            e.mem.set_u32(second + 4, 9);
            e.mem.set_u32(second + 8, 0x0999);
            let first = e.mem.alloc(0xc);
            e.mem.set_u32(first, second);
            e.mem.set_u32(first + 4, 5);
            e.mem.set_u32(first + 8, 0x0555);
            e.mem.set_u32(table + 4, first);
            let other = e.mem.alloc(0xc);
            e.mem.set_u32(other + 4, 8);
            e.mem.set_u32(other + 8, 0x0888);
            e.mem.set_u32(table, other);
            let out = e.mem.alloc(4);
            e.mem.set_u32(out, 0x1111);
            vec![this, case.word(0), out]
        })
        .run()
        .assert_same();
}

#[test]
fn pointer_map_drop() {
    Diff::new(entry!(0x006c_63b0, ni_pointer_map::map_drop(Ptr)))
        .common()
        .plain(0x006c_63b0)
        .inputs(&[Input::Of(&[0, 0x0106_c654]), Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x0043_8af0, |e, a| {
                log(e, 0x8af0, a[0]);
                ret(0)
            });
            e.register(0x00aa_10f0, |e, a| {
                log(e, 0x10f0, a[0]);
                ret(0)
            });
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this, case.word(0));
            e.mem.set_u32(this + 8, case.word(1));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn pointer_map_member_allocate_record() {
    Diff::new(entry!(0x006c_63e0, ni_pointer_map::member_allocate_record(Ptr) -> Ptr))
        .family(&pathing::PATHING)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let record = record_member_setup(e);
            let result = if case.word(0) == 0 { 0 } else { record };
            e.register_double(0x0040_1000, move |_, _| ret(result));
            vec![e.mem.alloc(0x20)]
        })
        .run()
        .assert_same();
}

// ---- The path arrays, the path object holder and the message queue destructors ----

/// Registers each callee as a stand-in that logs its address and three words, answering 0.
macro_rules! logged_stubs {
    ($e:expr, [$($callee:literal),*]) => {
        {$($e.register($callee, |e, a| {
            for i in 0..3 {
                log(e, $callee + i as u32, a.get(i).copied().unwrap_or(0));
            }
            ret(0)
        });)*}
    };
}

/// An object whose first word is the case's, so a destructor's store is seen.
fn object_with_word(e: &mut Engine, case: &Case) -> u32 {
    let object = e.mem.alloc(0x14);
    e.mem.set_u32(object, case.word(0));
    object
}

/// The copies' resize stand-in: logs its words and gives the destination header room for `count`
/// elements, as the real resize does.
fn resize_destination(e: &mut Engine, a: &[u32]) {
    for (i, word) in a.iter().enumerate().take(3) {
        log(e, 0x0600_0000 + i as u32, *word);
    }
    let data = e.mem.alloc(0x400);
    e.mem.set_u32(a[0] + 4, data);
    e.mem.set_u32(a[0] + 8, a[1]);
    e.mem.set_u32(a[0] + 0xc, a[1]);
}

trait PathShapes {
    fn array_dtor(self, address: u32, stubs: fn(&mut Engine)) -> Diff;
    fn append(self, address: u32, words: u32) -> Diff;
    fn copy(self, address: u32, resize: fn(&mut Engine), element_at: (u32, AbiFn)) -> Diff;
    fn queue_dtor(self, address: u32) -> Diff;
    fn queue_delete(self, address: u32) -> Diff;
}

impl PathShapes for Diff {
    fn array_dtor(self, address: u32, stubs: fn(&mut Engine)) -> Diff {
        let function = self;
        function
            .common()
            .plain(address)
            .inputs(&[Input::Word])
            .setup(move |e, case| {
                stand_ins(e);
                pov_array_stubs(e);
                stubs(e);
                vec![object_with_word(e, case)]
            })
    }
    fn append(self, address: u32, words: u32) -> Diff {
        let function = self;
        function
            .common()
            .plain(address)
            .inputs(&[Input::Of(&[0, 1, 3]), Input::Word])
            .setup(move |e, case| {
                stand_ins(e);
                append_stubs(e);
                let data = e.mem.alloc(0x80);
                let value = e.mem.alloc(0x10);
                for i in 0..words {
                    e.mem
                        .set_u32(value + 4 * i, case.word(1).wrapping_mul(i + 1));
                }
                vec![array(e, data, case.word(0), 8), value]
            })
    }
    fn copy(self, address: u32, resize: fn(&mut Engine), element_at: (u32, AbiFn)) -> Diff {
        let function = self;
        function
            .common()
            .plain(address)
            .inputs(&[Input::Of(&[0, 1, 3]), Input::Word])
            .setup(move |e, case| {
                stand_ins(e);
                resize(e);
                let destination = array(e, 0, 0, 0);
                e.register(element_at.0, element_at.1);
                let source = e.mem.alloc(0x100);
                for i in 0..0x40 {
                    e.mem
                        .set_u32(source + 4 * i, case.word(1).wrapping_mul(i + 1));
                }
                vec![array(e, source, case.word(0), 8), destination]
            })
    }
    fn queue_dtor(self, address: u32) -> Diff {
        let function = self;
        function
            .common()
            .plain(address)
            .inputs(&[Input::Word])
            .setup(|e, case| {
                stand_ins(e);
                vec![object_with_word(e, case)]
            })
    }
    fn queue_delete(self, address: u32) -> Diff {
        let function = self;
        function
            .common()
            .plain(address)
            .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 0xffff_fffe])])
            .setup(|e, case| {
                stand_ins(e);
                logged_stubs!(e, [0x0040_1030]);
                vec![object_with_word(e, case), case.word(1)]
            })
    }
}

#[test]
fn array_drop_with_base() {
    Diff::new(entry!(
        0x006c_f340,
        path_arrays::array_drop_with_base(Ptr<_>)
    ))
    .array_dtor(0x006c_f340, |e| logged_stubs!(e, [0x005e_0540]))
    .run()
    .assert_same();
}

#[test]
fn scrap_bool_array_drop() {
    Diff::new(entry!(
        0x006c_f610,
        path_arrays::scrap_bool_array_drop(Ptr<_>)
    ))
    .array_dtor(0x006c_f610, |e| logged_stubs!(e, [0x0069_b1d0]))
    .run()
    .assert_same();
}

#[test]
fn virtual_node_segment_array_drop() {
    Diff::new(entry!(
        0x006c_f820,
        path_arrays::virtual_node_segment_array_drop(Ptr<_>)
    ))
    .array_dtor(0x006c_f820, |_| {})
    .run()
    .assert_same();
}

#[test]
fn tri_handle_array_drop() {
    Diff::new(entry!(
        0x006c_faa0,
        path_arrays::tri_handle_array_drop(Ptr<_>)
    ))
    .array_dtor(0x006c_faa0, |_| {})
    .run()
    .assert_same();
}

#[test]
fn pathing_node_array_drop() {
    Diff::new(entry!(
        0x006d_b330,
        path_arrays::pathing_node_array_drop(Ptr<_>)
    ))
    .array_dtor(0x006d_b330, |_| {})
    .run()
    .assert_same();
}

#[test]
fn crossed_triangle_array_drop() {
    Diff::new(entry!(
        0x006d_b930,
        path_arrays::crossed_triangle_array_drop(Ptr<_>)
    ))
    .array_dtor(0x006d_b930, |_| {})
    .run()
    .assert_same();
}

#[test]
fn scrap_float_array_drop() {
    Diff::new(entry!(
        0x006d_b740,
        path_arrays::scrap_float_array_drop(Ptr<_>)
    ))
    .common()
    .family(&engine_typed::scene::SCENE)
    .plain(0x006d_b740)
    .goes_by_address(&[0x0084_54f0])
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        pov_array_stubs(e);
        vec![object_with_word(e, case)]
    })
    .run()
    .assert_same();
}

#[test]
fn scrap_float_array_new() {
    Diff::new(entry!(
        0x006d_b680,
        path_arrays::scrap_float_array_new(Ptr<_>, u32, u32, u32) -> Ptr<_>
    ))
    .common()
    .plain(0x006d_b680)
    .inputs(&[
        Input::Of(&[0, 2]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 0x0abc_0000]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        e.map(0x0106_c000, 0x1000);
        for slot in (0..0x20).step_by(4) {
            e.mem.set_u32(0x0106_cc50 + slot, VT_FN + slot);
        }
        logged_stubs!(e, [0x006d_c2f0]);
        e.register(0x0040_1020, |e, _| {
            log(e, 0x0040_1020, 1);
            ret(0x0123_4560)
        });
        e.register(0x00aa_42e0, |e, a| {
            log(e, 0x00aa_42e0, a[0]);
            ret(a[0] + 0x10)
        });
        let this = e.mem.alloc(0x20);
        let table = vtable(e);
        e.mem.set_u32(this, table);
        for offset in [4, 8, 0xc, 0x10] {
            e.mem.set_u32(this + offset, 0x77);
        }
        vec![this, case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

/// The appends' callees: the next index is the size (which then grows), and the element
/// constructors log.
fn append_stubs(e: &mut Engine) {
    e.register(0x0097_8bc0, |e, a| {
        log(e, 0x0097_8bc0, a[0]);
        let size = e.mem.u32(a[0] + 8);
        e.mem.set_u32(a[0] + 8, size + 1);
        ret(size)
    });
    e.register(0x0084_5460, |e, a| {
        log(e, 0x0084_5460, a[0]);
        let size = e.mem.u32(a[0] + 8);
        e.mem.set_u32(a[0] + 8, size + 1);
        ret(size)
    });
    logged_stubs!(e, [0x006d_c3a0]);
}

#[test]
fn append_12() {
    Diff::new(entry!(
        0x006c_f4c0,
        path_arrays::append_12(Ptr<_>, Ptr) -> u32
    ))
    .append(0x006c_f4c0, 3)
    .run()
    .assert_same();
}

#[test]
fn append_8() {
    Diff::new(entry!(
        0x006d_b840,
        path_arrays::append_8(Ptr<_>, Ptr) -> u32
    ))
    .append(0x006d_b840, 2)
    .run()
    .assert_same();
}

#[test]
fn append_triangle_ref() {
    Diff::new(entry!(
        0x006d_ba30,
        path_arrays::append_triangle_ref(Ptr<_>, u32) -> u32
    ))
    .common()
    .plain(0x006d_ba30)
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        append_stubs(e);
        let data = e.mem.alloc(0x80);
        let reference = e.mem.alloc(8);
        e.mem.set_u32(reference, case.word(1));
        e.mem.set_u32(reference + 4, case.word(1) >> 3);
        vec![array(e, data, case.word(0), 8), reference]
    })
    .run()
    .assert_same();
}

#[test]
fn byte_array_find() {
    Diff::new(entry!(
        0x006c_f700,
        path_arrays::byte_array_find(Ptr<_>, u32, u32, u32) -> u32
    ))
    .common()
    .plain(0x006c_f700)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2, 4, 5, 6]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x00ff_3000, |_, a| ret(u32::from(a[0] & 1 == 1)));
        let buffer = e.mem.alloc(8);
        e.mem.write(buffer, &[1, 0, 1, 0, 1, 1, 0, 0]);
        let item = e.mem.alloc(4);
        e.mem.set_u8(item, case.word(0) as u8);
        let compare = [0x006c_f760, 0x00ff_3000][case.word(2) as usize];
        let data = [buffer, 0][case.word(3) as usize];
        vec![array(e, data, 6, 8), item, case.word(1), compare]
    })
    .run()
    .assert_same();
}

#[test]
fn bytes_equal() {
    Diff::new(entry!(0x006c_f760, path_arrays::bytes_equal(Ptr, Ptr) -> bool))
        .common()
        .plain(0x006c_f760)
        .inputs(&[Input::Of(&[0, 1, 0x80]), Input::Of(&[0, 1, 0x80])])
        .setup(|e, case| {
            let a = e.mem.alloc(4);
            let b = e.mem.alloc(4);
            e.mem.set_u8(a, case.word(0) as u8);
            e.mem.set_u8(b, case.word(1) as u8);
            vec![a, b]
        })
        .run()
        .assert_same();
}

#[test]
fn path_point_assign() {
    Diff::new(entry!(0x006c_f900, path_arrays::path_point_assign(Ptr, Ptr) -> Ptr))
        .common()
        .plain(0x006c_f900)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            let this = e.mem.alloc(0x18);
            let other = e.mem.alloc(0x18);
            for i in 0..6 {
                e.mem.set_u32(this + 4 * i, 0x1111_0000 + i);
                e.mem
                    .set_u32(other + 4 * i, case.word(0).wrapping_mul(i + 1));
            }
            vec![this, other]
        })
        .run()
        .assert_same();
}

/// A source array of `element`-byte elements with the case's count, and a destination whose
/// element address stand-in `element_at` answers.

#[test]
fn copy_path_points() {
    Diff::new(entry!(
        0x006c_f8a0,
        path_arrays::copy_path_points(Ptr<_>, u32)
    ))
    .copy(
        0x006c_f8a0,
        |e| {
            e.register(0x006d_01d0, |e, a| {
                resize_destination(e, a);
                ret(0)
            })
        },
        (0x006c_ee10, |e, a| {
            log(e, 0x006c_ee10, a[1]);
            ret(e.mem.u32(a[0] + 4) + a[1] * 0x18)
        }),
    )
    .run()
    .assert_same();
}

#[test]
fn copy_locations() {
    Diff::new(entry!(
        0x006c_f940,
        path_arrays::copy_locations(Ptr<_>, u32)
    ))
    .copy(
        0x006c_f940,
        |e| {
            e.register(0x006c_ff60, |e, a| {
                resize_destination(e, a);
                ret(0)
            })
        },
        (0x0069_1750, |e, a| {
            log(e, 0x0069_1750, a[1]);
            ret(e.mem.u32(a[0] + 4) + a[1] * 0x28)
        }),
    )
    .run()
    .assert_same();
}

/// A held object whose member (+0x14) has the vtable whose slot 1 is the logged delete, and the
/// count (+4 of the member) the case gives.
fn held_object(e: &mut Engine, count: u32) -> u32 {
    e.map(LOG, 0x3000);
    let object = e.mem.alloc(0x20);
    let table = e.mem.alloc(8);
    e.mem.set_u32(table + 4, VT_FN + 0x40);
    e.mem.set_u32(object + 0x14, table);
    e.mem.set_u32(object + 0x18, count);
    e.register(VT_FN + 0x40, |e, a| {
        log(e, 0x0de1, a[0]);
        ret(0)
    });
    object
}

#[test]
fn holder_new() {
    Diff::new(entry!(0x006e_bf60, path_holders::holder_new(Ptr, u32) -> Ptr))
        .common()
        .family(&engine_typed::dispatch::DISPATCH)
        .plain(0x006e_bf60)
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 5])])
        .setup(|e, case| {
            interlocked_imports(e);
            let this = e.mem.alloc(8);
            let held = held_object(e, case.word(1));
            vec![this, [0, held][case.word(0) as usize]]
        })
        .run()
        .assert_same();
}

#[test]
fn holder_copy() {
    Diff::new(entry!(0x006e_bf30, path_holders::holder_copy(Ptr, Ptr) -> Ptr))
        .common()
        .family(&engine_typed::dispatch::DISPATCH)
        .plain(0x006e_bf30)
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 5])])
        .setup(|e, case| {
            interlocked_imports(e);
            let this = e.mem.alloc(8);
            let other = e.mem.alloc(8);
            let held = held_object(e, case.word(1));
            e.mem.set_u32(other, [0, held][case.word(0) as usize]);
            vec![this, other]
        })
        .run()
        .assert_same();
}

#[test]
fn holder_drop() {
    Diff::new(entry!(0x006e_bf90, path_holders::holder_drop(Ptr)))
        .common()
        .family(&engine_typed::dispatch::DISPATCH)
        .plain(0x006e_bf90)
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[1, 2, 5])])
        .setup(|e, case| {
            interlocked_imports(e);
            let this = e.mem.alloc(8);
            let held = held_object(e, case.word(1));
            e.mem.set_u32(this, [0, held][case.word(0) as usize]);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn pathing_message_queue_drop() {
    Diff::new(entry!(
        0x006e_c1c0,
        path_holders::pathing_message_queue_drop(Ptr)
    ))
    .queue_dtor(0x006e_c1c0)
    .run()
    .assert_same();
}

#[test]
fn pathing_message_queue_base_drop() {
    Diff::new(entry!(
        0x006e_c1e0,
        path_holders::pathing_message_queue_base_drop(Ptr)
    ))
    .queue_dtor(0x006e_c1e0)
    .run()
    .assert_same();
}

#[test]
fn pathing_message_queue_scalar_delete() {
    Diff::new(entry!(
        0x006e_c200,
        path_holders::pathing_message_queue_scalar_delete(Ptr, u32) -> Ptr
    ))
    .queue_delete(0x006e_c200)
    .run()
    .assert_same();
}

#[test]
fn av_object_queue_drop() {
    Diff::new(entry!(0x006e_c410, path_holders::av_object_queue_drop(Ptr)))
        .queue_dtor(0x006e_c410)
        .run()
        .assert_same();
}

#[test]
fn av_object_queue_base_drop() {
    Diff::new(entry!(
        0x006e_c430,
        path_holders::av_object_queue_base_drop(Ptr)
    ))
    .queue_dtor(0x006e_c430)
    .run()
    .assert_same();
}

#[test]
fn av_object_queue_scalar_delete() {
    Diff::new(entry!(
        0x006e_c450,
        path_holders::av_object_queue_scalar_delete(Ptr, u32) -> Ptr
    ))
    .queue_delete(0x006e_c450)
    .run()
    .assert_same();
}

#[test]
fn av_object_queue_base_scalar_delete() {
    Diff::new(entry!(
        0x006e_c480,
        path_holders::av_object_queue_base_scalar_delete(Ptr, u32) -> Ptr
    ))
    .queue_delete(0x006e_c480)
    .run()
    .assert_same();
}

// ---- The navmesh's small arrays, NavMeshBounds and the obstacle cutter's geometry ----

/// The flag the save stand-in answers.
const SAVE_SWAPS: u32 = LOG + 0x2f00;
/// The bounds arrays' allocate slot: 16 bytes an element.
const BOUNDS_ALLOCATE: u32 = VT_FN + 0x100;

const FIVE: u32 = 0x40a0_0000;

/// Stand-ins that log their first four words and answer 0.
fn logged(e: &mut Engine, callees: &[u32]) {
    for &at in callees {
        e.register_double(at, move |e, a| {
            for w in a.iter().take(4) {
                log(e, at, *w);
            }
            ret(0)
        });
    }
}

/// An array header at `at` whose allocate slot is [`BOUNDS_ALLOCATE`] and free slot logs.
fn bounds_array(e: &mut Engine, at: u32, data: u32, size: u32, capacity: u32) {
    let vt = e.mem.alloc(0x10);
    e.mem.set_u32(vt + 4, BOUNDS_ALLOCATE);
    e.mem.set_u32(vt + 8, VT_FN + 8);
    for (offset, word) in [(0, vt), (4, data), (8, size), (0xc, capacity)] {
        e.mem.set_u32(at + offset, word);
    }
}

/// The callees outside the family: logged element and array helpers, a copying `memcpy` and
/// `memcpy_s`, byte swaps in place, the swap flags, an edge point that is the edge's start, a
/// placement `new` that answers null at every other slot and the list's element.
fn bounds_stubs(e: &mut Engine) {
    stand_ins(e);
    e.map(0x0104_e000, 0x1000);
    e.map(0x011f_4000, 0x1000);
    e.mem.set_u64(0x0104_ed58, 180.0f64.to_bits());
    point_at(e, 0x011f_426c, [0, 0x8000_0000, 0]);
    for slot in (0..0x20).step_by(4) {
        e.mem.set_u32(0x0106_b28c + slot, VT_FN + slot);
    }
    e.map(0x0106_c000, 0x1000);
    for (a, v) in [
        (0x0106_c2dc, 0x3eaa_aa3b),
        (0x0106_c2e0, 0x3eaa_aaab),
        (0x0101_6248, HALF),
        (0x0101_e704, 0x4300_0000),
    ] {
        e.mem.set_u32(a, v);
    }
    logged(
        e,
        &[
            0x0049_f1c0,
            0x0049_f1f0,
            0x0069_d140,
            0x005e_fc90,
            0x0069_d0f0,
            0x0072_ba80,
            0x006d_c590,
            0x0049_f8f0,
            0x0069_cfe0,
            0x0040_1030,
            0x0086_8790,
            0x006e_1280,
            0x0062_40d0,
            0x0069_67f0,
        ],
    );
    e.register(BOUNDS_ALLOCATE, |e, a| {
        log(e, BOUNDS_ALLOCATE, a[1]);
        ret(e.mem.alloc(a[1].max(1) * 16))
    });
    e.register(0x0040_1000, |e, a| {
        log(e, 0x0040_1000, a[0]);
        ret(e.mem.alloc(a[0].max(4)))
    });
    e.register(0x0040_1460, |e, a| {
        for i in 0..a[2] {
            let b = e.mem.u8(a[1] + i);
            e.mem.set_u8(a[0] + i, b);
        }
        ret(a[0])
    });
    e.register(0x004b_7580, |e, a| {
        for i in 0..a[3] {
            let b = e.mem.u8(a[2] + i);
            e.mem.set_u8(a[0] + i, b);
        }
        ret(0)
    });
    e.register(0x0040_1080, |e, a| {
        let w = e.mem.u32(a[0]).swap_bytes();
        e.mem.set_u32(a[0], w);
        ret(0)
    });
    e.register(0x0040_7a90, |e, a| {
        let w = e.mem.u16(a[0]).swap_bytes();
        e.mem.set_u16(a[0], w);
        ret(0)
    });
    e.register(0x0040_1500, |e, _| ret(e.mem.u32(SAVE_SWAPS)));
    e.register(0x0040_1680, |e, a| ret(u32::from(e.mem.u8(a[0] + 0x299))));
    e.register(0x006b_9c20, |e, a| {
        for i in 0..3 {
            let w = e.mem.u32(a[2] + 4 * i);
            e.mem.set_u32(a[0] + 4 * i, w);
        }
        log(e, 0x006b_9c20, a[1]);
        ret(a[0])
    });
    e.register(0x006e_6da0, |e, a| {
        log(e, 0x006e_6da0, a[1]);
        ret(if (a[1] / 0xc) % 2 == 1 { 0 } else { a[1] })
    });
    e.register(0x005e_eda0, |e, a| ret(e.mem.u32(a[0] + 4) + 2 * a[1]));
    interlocked_imports(e);
}

/// The bounds' vertices: a square of side 5 at height 0 in two triangles.
const BOUNDS_VERTICES: [[u32; 3]; 4] = [[0, 0, 0], [FIVE, 0, 0], [0, FIVE, 0], [FIVE, FIVE, 0]];
const BOUNDS_TRIANGLES: [[u16; 3]; 2] = [[0, 1, 2], [1, 3, 2]];

/// Bounds from `min` to `max`, with the square's triangles or none.
fn bounds_at(e: &mut Engine, min: [u32; 3], max: [u32; 3], with_vertices: bool) -> u32 {
    let b = e.mem.alloc(0x38);
    point_at(e, b, min);
    point_at(e, b + 0xc, max);
    let n = if with_vertices { 4 } else { 0 };
    let vertices = e.mem.alloc(0x30);
    for (i, v) in BOUNDS_VERTICES.iter().enumerate() {
        point_at(e, vertices + 0xc * i as u32, *v);
    }
    let triangles = e.mem.alloc(0xc);
    for (i, t) in BOUNDS_TRIANGLES.iter().flatten().enumerate() {
        e.mem.set_u16(triangles + 2 * i as u32, *t);
    }
    bounds_array(e, b + 0x28, vertices, n, 4);
    bounds_array(e, b + 0x18, triangles, n / 2, 2);
    b
}

/// The positions the fixed bounds cases try: on the first triangle, on the second, in the box off
/// the triangles, out of the box below and above in x, in y, and below and above in z.
const BOUNDS_POSITIONS: [[u32; 3]; 9] = [
    [ONE, ONE, 0],
    [FOUR, FOUR, 0],
    [0x4110_0000, 0x4110_0000, 0],
    [MINUS_ONE, ONE, 0],
    [0x4130_0000, ONE, 0],
    [ONE, MINUS_ONE, 0],
    [ONE, 0x4130_0000, 0],
    [ONE, ONE, 0xc335_0000],
    [ONE, ONE, 0x4339_0000],
];

/// The fixed bounds: the box from (0, 0, 0) to (10, 10, 4) and position `position` of
/// [`BOUNDS_POSITIONS`].
fn fixed_bounds(e: &mut Engine, position: u32, with_vertices: bool) -> (u32, u32) {
    bounds_stubs(e);
    let b = bounds_at(e, [0, 0, 0], [TEN, TEN, FOUR], with_vertices);
    let p = point(e, BOUNDS_POSITIONS[position as usize]);
    (b, p)
}

/// The swept bounds: the box from (-1, -1, case 3) to (10, 10, case 4) and the position (cases 0 to
/// 2); vertices unless word 5 is 0.
fn swept_bounds(e: &mut Engine, case: &Case) -> (u32, u32) {
    bounds_stubs(e);
    let b = bounds_at(
        e,
        [MINUS_ONE, MINUS_ONE, bits(case, 3)],
        [TEN, TEN, bits(case, 4)],
        case.word(5) != 0,
    );
    (b, case_point(e, case, 0))
}

const BOUNDS_SWEEP: [Input; 6] = [
    Input::F32,
    Input::F32Swept(ONE),
    Input::F32Swept(MINUS_ONE),
    Input::F32Swept(MINUS_ONE),
    Input::F32Swept(TEN),
    Input::Flag,
];

const BOUNDS_FIXED: [Input; 2] = [Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8]), Input::Flag];

/// The families the bounds, the arrays and the cutter reach beyond [`Common::common`]'s.
trait Reached {
    fn reached(self) -> Diff;
}

impl Reached for Diff {
    fn reached(self) -> Diff {
        self.goes_by_address(&[
            0x0070_37c0,
            0x0084_54f0,
            0x0045_bb20,
            0x0045_2dc0,
            0x0042_fa20,
            0x0042_fa40,
            0x0042_ff30,
            0x0042_f8a0,
            0x0042_f9c0,
        ])
        .family(&engine_typed::scene::SCENE)
    }
}

#[test]
fn door_entry_new() {
    Diff::new(entry!(0x0069_b920, navmesh_arrays::door_entry_new(Ptr) -> Ptr))
        .common()
        .setup(|e, _| {
            bounds_stubs(e);
            vec![e.mem.alloc(0x10)]
        })
        .run()
        .assert_same();
}

fn array_init_args(e: &mut Engine, case: &Case) -> Vec<u32> {
    bounds_stubs(e);
    let a = array(e, 0xdead_0000, 7, 9);
    vec![a, case.word(0), case.word(1)]
}

#[test]
fn byte_array_init() {
    Diff::new(entry!(
        0x0069_b940,
        navmesh_arrays::byte_array_init(Ptr<_>, u32, u32)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 4]), Input::Of(&[0, 2, 5])])
    .setup(array_init_args)
    .run()
    .assert_same();
}

#[test]
fn entry_array_init() {
    Diff::new(entry!(
        0x0069_ba70,
        navmesh_arrays::entry_array_init(Ptr<_>, u32, u32)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 4]), Input::Of(&[0, 2, 5])])
    .setup(array_init_args)
    .run()
    .assert_same();
}

#[test]
fn construct_entries() {
    Diff::new(entry!(
        0x0069_b9d0,
        navmesh_arrays::construct_entries(Ptr, u32, u32)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 4])])
    .setup(|e, case| {
        bounds_stubs(e);
        vec![0, e.mem.alloc(0x30), case.word(0)]
    })
    .run()
    .assert_same();
}

/// A navmesh pointer array holding `size` of three counted navmeshes (each with 5 references at
/// +0x20) in `capacity` slots; and a pointer: navmesh `which`, one not held (3), or null (4).
fn pointer_array(e: &mut Engine, size: u32, capacity: u32, which: u32) -> (u32, u32) {
    bounds_stubs(e);
    let mut meshes = Vec::new();
    for _ in 0..4 {
        let vt = vtable(e);
        let m = e.mem.alloc(0x40);
        e.mem.set_u32(m, vt);
        e.mem.set_u32(m + 0x20, 5);
        meshes.push(m);
    }
    let data = e.mem.alloc(4 * capacity.max(3));
    for (i, m) in meshes.iter().take(3).enumerate() {
        e.mem.set_u32(data + 4 * i as u32, *m);
    }
    let a = array(e, data, size, capacity);
    let pointer = meshes.get(which as usize).copied().unwrap_or(0);
    (a, pointer)
}

#[test]
fn navmesh_array_find() {
    Diff::new(entry!(
        0x0069_bb90,
        navmesh_arrays::find(Ptr<_>, u32) -> u32
    ))
    .common()
    .reached()
    .inputs(&[Input::Of(&[0, 3]), Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        let (a, p) = pointer_array(e, case.word(0), 4, case.word(1));
        vec![a, p]
    })
    .run()
    .assert_same();
}

#[test]
fn navmesh_array_remove() {
    Diff::new(entry!(0x0069_bb00, navmesh_arrays::remove(Ptr<_>, u32)))
        .common()
        .reached()
        .inputs(&[Input::Of(&[0, 3]), Input::Of(&[0, 2, 3, 4])])
        .setup(|e, case| {
            let (a, p) = pointer_array(e, case.word(0), 4, case.word(1));
            vec![a, p]
        })
        .run()
        .assert_same();
}

#[test]
fn navmesh_array_remove_at() {
    Diff::new(entry!(0x0069_bc50, navmesh_arrays::remove_at(Ptr<_>, u32)))
        .common()
        .reached()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[3, 16])])
        .setup(|e, case| {
            let (a, _) = pointer_array(e, 3, case.word(1), 0);
            vec![a, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn navmesh_array_clear() {
    Diff::new(entry!(0x0069_bca0, navmesh_arrays::clear(Ptr<_>)))
        .common()
        .reached()
        .inputs(&[Input::Of(&[0, 3])])
        .setup(|e, case| {
            let (a, _) = pointer_array(e, case.word(0), 4, 0);
            vec![a]
        })
        .run()
        .assert_same();
}

#[test]
fn bounds_new() {
    Diff::new(entry!(0x0069_bcf0, navmesh_bounds::new(Ptr<_>) -> Ptr<_>))
        .common()
        .reached()
        .setup(|e, _| {
            bounds_stubs(e);
            vec![e.mem.alloc(0x38)]
        })
        .run()
        .assert_same();
}

#[test]
fn bounds_destroy() {
    Diff::new(entry!(0x0069_bda0, navmesh_bounds::destroy(Ptr<_>)))
        .common()
        .reached()
        .setup(|e, _| {
            bounds_stubs(e);
            vec![bounds_at(e, [0, 0, 0], [TEN, TEN, FOUR], true)]
        })
        .run()
        .assert_same();
}

#[test]
fn bounds_reset() {
    Diff::new(entry!(0x0069_be00, navmesh_bounds::reset(Ptr<_>)))
        .common()
        .reached()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            bounds_stubs(e);
            vec![bounds_at(e, [0, 0, 0], [TEN, TEN, FOUR], case.word(0) != 0)]
        })
        .run()
        .assert_same();
}

#[test]
fn bounds_contains() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x0069_bea0,
            navmesh_bounds::contains(Ptr<_>, Ptr<_>) -> bool
        ))
        .common()
        .reached()
        .by(base)
        .plain(0x0069_bea0)
        .inputs(&BOUNDS_SWEEP)
        .max_cases(128)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            let (b, p) = swept_bounds(e, case);
            vec![b, p]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn bounds_contains_fixed() {
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x0069_bea0,
            navmesh_bounds::contains(Ptr<_>, Ptr<_>) -> bool
        ))
        .common()
        .reached()
        .by(base)
        .plain(0x0069_bea0)
        .inputs(&BOUNDS_FIXED)
        .setup(|e, case| {
            let (b, p) = fixed_bounds(e, case.word(0), case.word(1) != 0);
            vec![b, p]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn bounds_offset() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x0069_c070,
            navmesh_bounds::offset(Ptr<_>, Ptr<_>, Ptr<_>) -> Ptr<_>
        ))
        .common()
        .reached()
        .by(base)
        .plain(0x0069_c070)
        .inputs(&BOUNDS_SWEEP)
        .max_cases(128)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            let (b, p) = swept_bounds(e, case);
            vec![b, e.mem.alloc(0xc), p]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn bounds_offset_fixed() {
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x0069_c070,
            navmesh_bounds::offset(Ptr<_>, Ptr<_>, Ptr<_>) -> Ptr<_>
        ))
        .common()
        .reached()
        .by(base)
        .plain(0x0069_c070)
        .inputs(&BOUNDS_FIXED)
        .setup(|e, case| {
            let (b, p) = fixed_bounds(e, case.word(0), case.word(1) != 0);
            vec![b, e.mem.alloc(0xc), p]
        })
        .run()
        .assert_same();
    }
}

/// The z margins' cases, `[min.z, max.z, z]`: `1 + 2^-23 - 180` rounds to -179 at a float's
/// precision only, as `1 - 2^-24 + 180` rounds to 181; the position on that bound, then one float
/// past it.
const BOUNDS_MARGINS: [[u32; 3]; 4] = [
    [0x3f80_0001, FOUR, 0xc333_0000],
    [0x3f80_0001, FOUR, 0xc333_0001],
    [0, 0x3f7f_ffff, 0x4335_0000],
    [0, 0x3f7f_ffff, 0x4335_0001],
];

#[test]
fn bounds_contains_at_the_margins() {
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x0069_bea0,
            navmesh_bounds::contains(Ptr<_>, Ptr<_>) -> bool
        ))
        .common()
        .reached()
        .by(base)
        .plain(0x0069_bea0)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            bounds_stubs(e);
            let [low, high, z] = BOUNDS_MARGINS[case.word(0) as usize];
            let b = bounds_at(e, [0, 0, low], [TEN, TEN, high], false);
            vec![b, point(e, [ONE, ONE, z])]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn bounds_offset_over_its_position() {
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x0069_c070,
            navmesh_bounds::offset(Ptr<_>, Ptr<_>, Ptr<_>) -> Ptr<_>
        ))
        .common()
        .reached()
        .by(base)
        .plain(0x0069_c070)
        .inputs(&[Input::Of(&[3, 4, 5, 6, 7, 8]), Input::Of(&[4, 8])])
        .setup(|e, case| {
            bounds_stubs(e);
            let b = bounds_at(e, [0, 0, 0], [TEN, TEN, FOUR], false);
            let p = e.mem.alloc(0x14);
            point_at(e, p, BOUNDS_POSITIONS[case.word(0) as usize]);
            vec![b, p + case.word(1), p]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn bounds_save_size() {
    Diff::new(entry!(
        0x0069_c460,
        navmesh_bounds::save_size(Ptr<_>) -> u32
    ))
    .common()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        bounds_stubs(e);
        vec![bounds_at(e, [0, 0, 0], [TEN, TEN, FOUR], case.word(0) != 0)]
    })
    .run()
    .assert_same();
}

#[test]
fn bounds_save() {
    Diff::new(entry!(0x0069_c4c0, navmesh_bounds::save(Ptr<_>, u32)))
        .common()
        .reached()
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, case| {
            bounds_stubs(e);
            e.mem.set_u32(SAVE_SWAPS, case.word(0));
            let b = bounds_at(e, [ONE, TWO, 0], [TEN, TEN, FOUR], case.word(1) != 0);
            vec![b, e.mem.alloc(0x80)]
        })
        .run()
        .assert_same();
}

/// Saved bounds: the box, the counts (4 vertices and 2 triangles, or no vertices) and the square,
/// each word and half byte-swapped when the stream swaps.
fn saved_bounds(e: &mut Engine, swaps: bool, with_vertices: bool) -> u32 {
    let data = e.mem.alloc(0x80);
    let word = |w: u32| if swaps { w.swap_bytes() } else { w };
    let half = |h: u16| if swaps { h.swap_bytes() } else { h };
    let mut at = data;
    for w in [ONE, TWO, 0, TEN, TEN, FOUR] {
        e.mem.set_u32(at, word(w));
        at += 4;
    }
    let vertices = if with_vertices { 4u16 } else { 0 };
    e.mem.set_u16(at, half(vertices));
    e.mem.set_u16(at + 2, half(2));
    at += 4;
    for v in BOUNDS_VERTICES.iter().flatten() {
        e.mem.set_u32(at, word(*v));
        at += 4;
    }
    for t in BOUNDS_TRIANGLES.iter().flatten() {
        e.mem.set_u16(at, half(*t));
        at += 2;
    }
    data
}

#[test]
fn bounds_load() {
    Diff::new(entry!(
        0x0069_c8f0,
        navmesh_bounds::load(Ptr<_>, u32, Ptr, u32)
    ))
    .common()
    .reached()
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        bounds_stubs(e);
        let swaps = case.word(0) != 0;
        let b = bounds_at(e, [0, 0, 0], [0, 0, 0], false);
        let data = saved_bounds(e, swaps, case.word(1) != 0);
        let stream = e.mem.alloc(0x2a0);
        e.mem.set_u8(stream + 0x299, u8::from(swaps));
        vec![b, data, stream, 0x1234]
    })
    .run()
    .assert_same();
}

#[test]
fn bounds_copy() {
    Diff::new(entry!(0x0069_cc80, navmesh_bounds::copy(Ptr<_>, Ptr<_>)))
        .common()
        .reached()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            bounds_stubs(e);
            let from = bounds_at(e, [ONE, TWO, 0], [TEN, TEN, FOUR], case.word(0) != 0);
            let to = bounds_at(e, [0, 0, 0], [0, 0, 0], false);
            vec![from, to]
        })
        .run()
        .assert_same();
}

#[test]
fn bounds_triangle_at() {
    Diff::new(entry!(
        0x0069_ccf0,
        navmesh_bounds::triangle_at(Ptr<_>, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 5, 0x8000_0000])])
    .setup(|e, case| {
        let a = array(e, 0x0012_3450, 2, 2);
        vec![a, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn bounds_triangle_array_new() {
    Diff::new(entry!(
        0x0069_cd10,
        navmesh_bounds::triangle_array_new(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .setup(|e, _| {
        bounds_stubs(e);
        vec![e.mem.alloc(0x10)]
    })
    .run()
    .assert_same();
}

#[test]
fn bounds_triangle_array_drop() {
    Diff::new(entry!(
        0x0069_cd40,
        navmesh_bounds::triangle_array_drop(Ptr<_>)
    ))
    .common()
    .reached()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        bounds_stubs(e);
        let a = e.mem.alloc(0x10);
        let data = if case.word(0) != 0 {
            e.mem.alloc(0xc)
        } else {
            0
        };
        bounds_array(e, a, data, 2, 2);
        vec![a]
    })
    .run()
    .assert_same();
}

/// The `SetSize` cases: the count, whether to shrink, and the array's size and capacity before
/// (empty, half full, full, sparse).
const SET_SIZE_INPUTS: [Input; 3] = [
    Input::Of(&[0, 1, 3, 4, 6]),
    Input::Flag,
    Input::Of(&[0, 1, 2, 3]),
];

fn set_size_args(e: &mut Engine, case: &Case) -> Vec<u32> {
    bounds_stubs(e);
    let (size, capacity) = [(0, 0), (2, 4), (4, 4), (3, 16)][case.word(2) as usize];
    let a = e.mem.alloc(0x10);
    let data = if capacity == 0 {
        0
    } else {
        e.mem.alloc(16 * capacity)
    };
    bounds_array(e, a, data, size, capacity);
    vec![a, case.word(0), case.word(1)]
}

#[test]
fn bounds_triangle_array_set_size() {
    Diff::new(entry!(
        0x0069_cd60,
        navmesh_bounds::triangle_array_set_size(Ptr<_>, u32, u8)
    ))
    .common()
    .reached()
    .inputs(&SET_SIZE_INPUTS)
    .setup(set_size_args)
    .run()
    .assert_same();
}

#[test]
fn bounds_vertex_array_set_size() {
    Diff::new(entry!(
        0x0069_cea0,
        navmesh_bounds::vertex_array_set_size(Ptr<_>, u32, u8)
    ))
    .common()
    .reached()
    .inputs(&SET_SIZE_INPUTS)
    .setup(set_size_args)
    .run()
    .assert_same();
}

#[test]
fn bounds_triangle_array_copy() {
    Diff::new(entry!(
        0x0069_d050,
        navmesh_bounds::triangle_array_copy(Ptr<_>, Ptr<_>)
    ))
    .common()
    .reached()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        bounds_stubs(e);
        let from = bounds_at(e, [0, 0, 0], [0, 0, 0], true) + 0x18;
        e.mem.set_u32(from + 8, case.word(0));
        let to = e.mem.alloc(0x10);
        let data = e.mem.alloc(0x20);
        bounds_array(e, to, data, 0, 2);
        vec![from, to]
    })
    .run()
    .assert_same();
}

#[test]
fn obstacle_edge_has_room() {
    Diff::new(entry!(0x006b_e0c0, obstacle_geometry::edge_has_room(Ptr) -> bool))
        .common()
        .inputs(&[
            Input::Of(&[0, 0xffff]),
            Input::Of(&[0, 0xffff]),
            Input::Of(&[0, 1, 2, 3, 4, 5]),
        ])
        .setup(|e, case| {
            let r = e.mem.alloc(0x14);
            e.mem.set_u16(r + 8, case.word(0) as u16);
            e.mem.set_u16(r + 0xa, case.word(1) as u16);
            e.mem.set_u32(r + 0x10, case.word(2));
            vec![r]
        })
        .run()
        .assert_same();
}

#[test]
fn obstacle_set_three() {
    Diff::new(entry!(
        0x006b_e630,
        obstacle_geometry::set_three(Ptr, u16, u16, u16)
    ))
    .common()
    .inputs(&[Input::Word, Input::Of(&[0, 0x1_8001]), Input::Of(&[7])])
    .setup(|e, case| vec![e.mem.alloc(8), case.word(0), case.word(1), case.word(2)])
    .run()
    .assert_same();
}

#[test]
fn obstacle_hand_range() {
    Diff::new(entry!(0x006b_ebd0, obstacle_geometry::hand_range(Ptr)))
        .common()
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[0, 0x0001_0005])])
        .setup(|e, case| {
            bounds_stubs(e);
            let record = e.mem.alloc(0x20);
            e.mem.set_u32(record + 0x18, case.word(1));
            e.mem.set_u32(record + 0x1c, case.word(0));
            let this = e.mem.alloc(0xc);
            e.mem.set_u32(this, 0x0042_0000);
            e.mem.set_u32(this + 8, record);
            vec![this]
        })
        .run()
        .assert_same();
}

/// An `ObstacleData` for the point test (`006c3570`) put in the pointer at `slot`: a zero
/// `Orientation`, so every finite point is the origin in its frame, and a box that holds the origin
/// when `passes` is set (from x 1 otherwise).
fn point_test_obstacle(e: &mut Engine, slot: u32, passes: u32) {
    let o = e.mem.alloc(0x8c);
    if passes == 0 {
        e.mem.set_u32(o + 0x40, ONE);
    }
    e.mem.set_u32(slot, o);
}

/// An obstacle cutter and its vertex records.
struct Cutter {
    this: u32,
    records: [u32; 5],
}

/// A cutter on a mesh of five vertices: a right triangle of side 10 (0, 1, 2), vertex 3 (`fourth`)
/// and (20, 20, 0), the mesh's triangles (0, 1, 2) and (1, 4, 2); a vertex record for each (`flags` at +2, +3, +4 and +6 of record `flagged`),
/// the edges (0, 1), (2, 3) and (1, 4), the triangle list `listed` and an obstacle the point test
/// fails for ([`point_test_obstacle`]). The triangle test `00697730`
/// is its translation again over [`stand_ins`]' stand-in, and the crossing test `006ba010` the
/// registered translation.
fn cutter(
    e: &mut Engine,
    fourth: [u32; 3],
    flagged: usize,
    flags: [u8; 4],
    listed: &[u16],
) -> Cutter {
    bounds_stubs(e);
    let (addr, triangle_test) = entry!(
        0x0069_7730,
        navmesh_util::fn_00697730(Ptr<_>, u16, Ptr, Ptr, f32, f32) -> bool
    );
    e.register(addr, triangle_test);
    let info = e.mem.alloc(0x58);
    let mesh = mesh(
        e,
        &[
            [0.0, 0.0, 0.0],
            [10.0, 0.0, 0.0],
            [0.0, 10.0, 0.0],
            [0.0; 3],
            [20.0, 20.0, 0.0],
        ],
        &[([0, 1, 2], [0xffff; 3], 0), ([1, 4, 2], [0xffff; 3], 0)],
        &[],
        info,
    );
    let vertices = e.mem.u32(mesh + 0x2c);
    point_at(e, vertices + 0x24, fourth);
    let records = [0u16, 1, 2, 3, 4].map(|v| {
        let r = e.mem.alloc(8);
        e.mem.set_u16(r, v);
        r
    });
    for (offset, flag) in [2u32, 3, 4, 6].into_iter().zip(flags) {
        e.mem.set_u8(records[flagged] + offset, flag);
    }
    let record_words = e.mem.alloc(0x14);
    for (i, r) in records.iter().enumerate() {
        e.mem.set_u32(record_words + 4 * i as u32, *r);
    }
    let edges = e.mem.alloc(0xc);
    for (i, (a, b)) in [(0, 1), (2, 3), (1, 4)].into_iter().enumerate() {
        let edge = e.mem.alloc(8);
        e.mem.set_u32(edge, records[a]);
        e.mem.set_u32(edge + 4, records[b]);
        e.mem.set_u32(edges + 4 * i as u32, edge);
    }
    let list = e.mem.alloc(2 * listed.len().max(1) as u32);
    for (i, t) in listed.iter().enumerate() {
        e.mem.set_u16(list + 2 * i as u32, *t);
    }
    let n = listed.len() as u32;
    let holder = e.mem.alloc(0x30);
    bounds_array(e, holder + 0x20, list, n, n);
    let this = e.mem.alloc(0x40);
    e.mem.set_u32(this, mesh);
    point_test_obstacle(e, this + 4, 0);
    e.mem.set_u32(this + 8, holder);
    bounds_array(e, this + 0x1c, record_words, 5, 5);
    bounds_array(e, this + 0x30, edges, 3, 3);
    Cutter { this, records }
}

/// The triangle lists the cutter cases try: none, the second triangle, then the second and the
/// first.
const LISTS: [&[u16]; 3] = [&[], &[1], &[1, 0]];

/// The swept cutter: vertex 3 from cases 0 to 2, the point test's answer (word 3), the triangle
/// list (word 4), vertex 0's x and y (cases 5 and 6) and vertex 1's z (case 7).
const CUTTER_SWEEP: [Input; 8] = [
    Input::F32,
    Input::F32Swept(TWO),
    Input::F32Swept(0),
    Input::Flag,
    Input::Of(&[0, 1, 2]),
    Input::F32Swept(0),
    Input::F32,
    Input::F32Swept(0),
];

fn swept_cutter(e: &mut Engine, case: &Case) -> Cutter {
    let fourth = [bits(case, 0), bits(case, 1), bits(case, 2)];
    let c = cutter(e, fourth, 0, [0; 4], LISTS[case.word(4) as usize]);
    point_test_obstacle(e, c.this + 4, case.word(3));
    let vertices = e.mem.u32(e.mem.u32(c.this) + 0x2c);
    point_at(e, vertices, [bits(case, 5), bits(case, 6), 0]);
    e.mem.set_u32(vertices + 0x14, bits(case, 7));
    c
}

/// Vertex 3 for the fixed cutter cases: on the first triangle's left edge, a denormal past it,
/// just past the shared hypotenuse, a NaN x, a NaN y and an infinite x.
const CUTTER_FOURTHS: [[u32; 3]; 6] = [
    [0, 0x40a0_0000, 0],
    [0x8000_0001, 0x40a0_0000, 0],
    [TEN, TEN, 0],
    [0x7fc0_0000, 0x40a0_0000, 0],
    [0x40a0_0000, 0x7f80_0001, 0],
    [0x7f80_0000, 0x40a0_0000, 0],
];

#[test]
fn obstacle_centroid_on_mesh_fixed() {
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x006b_ede0,
            obstacle_geometry::centroid_on_mesh(Ptr, Ptr, Ptr, Ptr) -> bool
        ))
        .common()
        .reached()
        .by(base)
        .plain(0x006b_ede0)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let fourth = CUTTER_FOURTHS[case.word(0) as usize];
            let c = cutter(e, fourth, 0, [0; 4], LISTS[case.word(1) as usize]);
            let r = c.records;
            vec![c.this, r[0], r[3], r[2]]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn obstacle_triangle_is_clear_fixed() {
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x006b_ec40,
            obstacle_geometry::triangle_is_clear(Ptr, Ptr, Ptr, Ptr) -> bool
        ))
        .common()
        .reached()
        .by(base)
        .plain(0x006b_ec40)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Flag])
        .setup(|e, case| {
            let fourth = CUTTER_FOURTHS[case.word(0) as usize];
            let c = cutter(e, fourth, 0, [0; 4], &[]);
            point_test_obstacle(e, c.this + 4, case.word(1));
            let r = c.records;
            vec![c.this, r[0], r[1], r[2]]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn obstacle_triangle_is_clear() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006b_ec40,
            obstacle_geometry::triangle_is_clear(Ptr, Ptr, Ptr, Ptr) -> bool
        ))
        .common()
        .reached()
        .by(base)
        .plain(0x006b_ec40)
        .inputs(&CUTTER_SWEEP)
        .max_cases(128)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            let c = swept_cutter(e, case);
            let r = c.records;
            vec![c.this, r[0], r[1], r[2]]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn obstacle_centroid_on_mesh() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006b_ede0,
            obstacle_geometry::centroid_on_mesh(Ptr, Ptr, Ptr, Ptr) -> bool
        ))
        .common()
        .reached()
        .by(base)
        .plain(0x006b_ede0)
        .inputs(&CUTTER_SWEEP)
        .max_cases(128)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            let c = swept_cutter(e, case);
            let r = c.records;
            vec![c.this, r[0], r[3], r[2]]
        })
        .run()
        .assert_same();
    }
}

/// Vertex 3 for the fixed edge cases: its edge from vertex 0 clear of edge (1, 4), crossing it,
/// touching its midpoint (15, 10), and a signalling NaN x (quieted on its way to the 2-D point).
const EDGE_FOURTHS: [[u32; 3]; 4] = [
    [TWO, TWO, 0],
    [0x41a0_0000, TEN, 0],
    [0x4170_0000, TEN, 0],
    [0x7f80_0001, TEN, 0],
];

/// The edge cases' words: the pair (word 0: records 0 and 1, 1 and 0, 0 and 2, 0 and 3, 3 and 0),
/// record 0's flags (word 1: none, +2, +6, both), the other record's (word 2: none, +2, +6), vertex
/// 3 (word 3, [`EDGE_FOURTHS`]) and the triangle list (word 4).
fn edge_case_args(e: &mut Engine, case: &Case) -> Vec<u32> {
    let fourth = EDGE_FOURTHS[case.word(3) as usize];
    let pairs = [(0, 1), (1, 0), (0, 2), (0, 3), (3, 0)];
    let first_flags = [[0, 0, 0, 0], [1, 0, 0, 0], [0, 0, 0, 1], [1, 0, 0, 1]];
    let (a, b) = pairs[case.word(0) as usize];
    let c = cutter(
        e,
        fourth,
        0,
        first_flags[case.word(1) as usize],
        LISTS[case.word(4) as usize],
    );
    let other = c.records[if a == 0 { b } else { a }];
    match case.word(2) {
        1 => e.mem.set_u8(other + 2, 1),
        2 => e.mem.set_u8(other + 6, 1),
        _ => {}
    }
    vec![c.this, c.records[a], c.records[b]]
}

#[test]
fn obstacle_edge_is_clear() {
    Diff::new(entry!(0x006b_eea0, obstacle_geometry::edge_is_clear(Ptr, Ptr, Ptr) -> bool))
        .common()
        .reached()
        .plain(0x006b_eea0)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[1, 2]),
        ])
        .max_cases(512)
        .setup(edge_case_args)
        .run()
        .assert_same();
}

#[test]
fn obstacle_edge_is_clear_swept() {
    for base in BY_THREAD {
        Diff::new(entry!(0x006b_eea0, obstacle_geometry::edge_is_clear(Ptr, Ptr, Ptr) -> bool))
            .common()
            .reached()
            .by(base)
            .plain(0x006b_eea0)
            .inputs(&[
                Input::F32,
                Input::F32Swept(TWO),
                Input::F32Swept(0),
                Input::Of(&[1, 2]),
            ])
            .max_cases(128)
            .float_sweep(FLOAT_SWEEP)
            .setup(|e, case| {
                let fourth = [bits(case, 0), bits(case, 1), bits(case, 2)];
                let c = cutter(e, fourth, 0, [1, 0, 0, 0], LISTS[case.word(3) as usize]);
                vec![c.this, c.records[0], c.records[3]]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn obstacle_record_index() {
    Diff::new(entry!(0x006b_f170, obstacle_geometry::record_index(Ptr, u16) -> u32))
        .common()
        .inputs(&[Input::Of(&[0, 3, 4, 9, 0x1_0002])])
        .setup(|e, case| {
            let c = cutter(e, [0, 0, 0], 0, [0; 4], &[]);
            vec![c.this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn obstacle_record_is_settled() {
    Diff::new(entry!(0x006b_f1d0, obstacle_geometry::record_is_settled(Ptr, Ptr) -> bool))
        .common()
        .reached()
        .plain(0x006b_f1d0)
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let flags = [[0, 0, 0, 0], [0, 1, 0, 0], [0, 0, 1, 0]][case.word(0) as usize];
            let c = cutter(e, [0, 0, 0], 1, flags, LISTS[case.word(1) as usize]);
            vec![c.this, c.records[1]]
        })
        .run()
        .assert_same();
}

#[test]
fn obstacle_on_listed_triangle() {
    Diff::new(entry!(0x006b_f220, obstacle_geometry::on_listed_triangle(Ptr, Ptr) -> bool))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let c = cutter(e, [0, 0, 0], 0, [0; 4], LISTS[case.word(0) as usize]);
            let p = point(e, [ONE, TWO, HALF]);
            vec![c.this, p]
        })
        .run()
        .assert_same();
}

/// The bounds' and the cutter's fixed cases reach every branch: each run here on the translation,
/// its answer and how many triangle height tests (`006b9cf0`) it made checked.
#[test]
fn bounds_and_cutter_branches_are_reached() {
    fn run(addr: u32, setup: impl FnOnce(&mut Engine) -> Vec<u32>) -> (u32, usize) {
        let mut e = Engine::new_untyped_for_test();
        let args = setup(&mut e);
        e.call_log = Some(vec![]);
        let answer = e.call(addr, &args).eax & 0xff;
        let log = e.call_log.take().unwrap_or_default();
        let tests = log
            .iter()
            .filter(|(callee, _)| *callee == 0x006b_9cf0)
            .count();
        (answer, tests)
    }
    let contains = |position: u32, with_vertices: bool| {
        run(0x0069_bea0, |e| {
            let (b, p) = fixed_bounds(e, position, with_vertices);
            vec![b, p]
        })
    };
    assert_eq!(contains(0, true), (1, 1), "on the first triangle");
    assert_eq!(contains(1, true), (1, 2), "on the second triangle");
    assert_eq!(contains(2, true), (0, 2), "off the triangles");
    assert_eq!(contains(2, false), (1, 0), "no vertices");
    for (position, side) in [(3, "x low"), (4, "x high"), (5, "y low"), (6, "y high")] {
        assert_eq!(contains(position, true), (0, 0), "{side}");
    }
    assert_eq!(contains(7, true), (0, 0), "below the floor");
    assert_eq!(contains(8, true), (0, 0), "above the ceiling");

    let offset = |position: u32, with_vertices: bool| {
        run(0x0069_c070, |e| {
            let (b, p) = fixed_bounds(e, position, with_vertices);
            vec![b, LOG + 0x2f10, p]
        })
        .1
    };
    assert_eq!(offset(0, true), 1, "the first triangle's height");
    assert_eq!(offset(2, true), 2, "the nearest edge point");
    assert_eq!(offset(4, false), 0, "out of the empty box");

    let clear = |fourth: [u32; 3], passes: u32| {
        run(0x006b_ec40, |e| {
            let c = cutter(e, fourth, 0, [0; 4], &[]);
            point_test_obstacle(e, c.this + 4, passes);
            vec![c.this, c.records[0], c.records[1], c.records[2]]
        })
    };
    assert_eq!(clear([TWO, TWO, 0], 0), (0, 1), "a vertex inside");
    assert_eq!(
        clear([EIGHT, EIGHT, 0], 0),
        (1, 2),
        "none inside, the point test fails"
    );
    assert_eq!(
        clear([EIGHT, EIGHT, 0], 1),
        (0, 2),
        "none inside, the point test passes"
    );
}

// ---- pathfinding-006 group C: the shared map and list bodies, ReferenceObstacleArray, the debug boxes ----

/// The hash of [`container_map`] and the case's cell that sets its answer: 0 hashes the key to
/// one of the four buckets (the key modulo 4), any other value is the answer itself.
const CONTAINER_HASH: u32 = 0x7400_0004;
const CONTAINER_HASH_ANSWER: u32 = 0x0300_2f80;
/// The debug nodes' vtable slots: the child attach (`0xdc`) and detach (`0xe8`).
const VT_ATTACH: u32 = 0x00ff_20dc;
const VT_DETACH: u32 = 0x00ff_20e8;

/// Stands in for the list and map callees: the `NiPointer` operations (logged, each doing its
/// store), the first-word test and the list's empty test (both as the exe's bodies answer), and
/// [`container_callee_stubs`]. For the translation runs of the branch test, which name no family.
fn container_stubs(e: &mut Engine) {
    map_stand_in_stubs(e);
    e.register(0x0066_b0d0, |e, a| {
        log(e, 0x0066_b0d0, a[0]);
        log(e, 0x0066_b0d0 + 1, a[1]);
        e.mem.set_u32(a[0], a[1]);
        ret(0)
    });
    e.register(0x0045_cec0, |e, a| {
        log(e, 0x0045_cec0, e.mem.u32(a[0]));
        ret(0)
    });
    e.register(0x0082_2510, |e, a| ret(u32::from(e.mem.u32(a[0]) == a[1])));
    e.register(0x004a_4460, |e, a| {
        ret(u32::from(e.mem.u32(a[0] + 4) == 0 && e.mem.u32(a[0]) == 0))
    });
    container_callee_stubs(e);
}

/// The deleting destructor (vtable slot 1) of a [`ref_object`].
const REF_OBJECT_DELETE: u32 = 0x7400_0010;

/// An `NiRefObject` holding `count` references, whose deleting destructor is [`REF_OBJECT_DELETE`].
fn ref_object(e: &mut Engine, count: u32) -> u32 {
    let vt = e.mem.alloc(8);
    e.mem.set_u32(vt + 4, REF_OBJECT_DELETE);
    let object = e.mem.alloc(8);
    e.mem.set_u32(object, vt);
    e.mem.set_u32(object + 4, count);
    object
}

/// The list and map callees outside the `NiPointer` operations' families: the node's item test (the
/// node's item against the value at the argument), the node delete, the map allocator's free, the
/// map's hash and [`REF_OBJECT_DELETE`] (logged).
fn container_callee_stubs(e: &mut Engine) {
    e.register(REF_OBJECT_DELETE, |e, a| {
        log(e, REF_OBJECT_DELETE, a[0]);
        ret(a[0])
    });
    e.register(0x0063_1820, |e, a| {
        log(e, 0x0063_1820, a[0]);
        ret(u32::from(e.mem.u32(a[0]) != e.mem.u32(a[1])))
    });
    e.register(0x004e_e360, |e, a| {
        log(e, 0x004e_e360, a[0]);
        log(e, 0x004e_e360 + 1, a[1]);
        ret(a[0])
    });
    e.register(0x0065_9080, |e, a| {
        log(e, 0x0065_9080, a[0]);
        log(e, 0x0065_9080 + 1, a[1]);
        ret(0)
    });
    e.register(CONTAINER_HASH, |e, a| {
        log(e, CONTAINER_HASH, a[1]);
        match e.mem.u32(CONTAINER_HASH_ANSWER) {
            0 => ret(a[1] % 4),
            answer => ret(answer),
        }
    });
}

/// A map of four buckets hashed by [`CONTAINER_HASH`]: bucket 0 chains the items of keys `0x10`
/// and `0x20`, bucket 2 holds key `0x32`, buckets 1 and 3 are empty; each value is a [`ref_object`]
/// of one reference. Returns the map and its three items in that order.
fn container_map(e: &mut Engine) -> (u32, [u32; 3]) {
    let vt = e.mem.alloc(0x10);
    e.mem.set_u32(vt + 4, CONTAINER_HASH);
    let table = e.mem.alloc(0x10);
    let map = e.mem.alloc(0x10);
    e.mem.set_u32(map, vt);
    e.mem.set_u32(map + 4, 4);
    e.mem.set_u32(map + 8, table);
    let items = [0x10u32, 0x20, 0x32].map(|key| {
        let item = e.mem.alloc(0xc);
        e.mem.set_u32(item + 4, key);
        let value = ref_object(e, 1);
        e.mem.set_u32(item + 8, value);
        item
    });
    e.mem.set_u32(items[0], items[1]);
    e.mem.set_u32(table, items[0]);
    e.mem.set_u32(table + 8, items[2]);
    (map, items)
}

/// What a container test naming the `NiPointer` operations' families stands in for: the log, the
/// interlocked imports and [`container_callee_stubs`].
fn container_family_stubs(e: &mut Engine) {
    e.map(LOG, 0x3000);
    interlocked_imports(e);
    container_callee_stubs(e);
}

#[test]
fn map_get_next() {
    Diff::new(entry!(
        0x0055_9120,
        obstacle_containers::map_get_next(Ptr, Ptr, Ptr, Ptr)
    ))
    .common()
    .family(&engine_typed::ai::AI)
    .plain(0x0055_9120)
    .goes_by_address(OBSTACLE_BY_ADDRESS)
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 3, 0xffff_ffff, 0x8000_0000]),
    ])
    .setup(|e, case| {
        container_family_stubs(e);
        e.mem.set_u32(CONTAINER_HASH_ANSWER, case.word(1));
        let (map, items) = container_map(e);
        let position = e.mem.alloc(4);
        e.mem.set_u32(position, items[case.word(0) as usize]);
        let key = e.mem.alloc(4);
        let value = e.mem.alloc(4);
        let held = ref_object(e, 1);
        e.mem.set_u32(value, held);
        vec![map, position, key, value]
    })
    .run()
    .assert_same();
}

/// A `BSSimpleList` of `len` nodes (none: the empty list), the first the head itself; node `k`
/// holds the item `0x0c00 + k`.
fn simple_list(e: &mut Engine, len: u32) -> u32 {
    let head = e.mem.alloc(8);
    let mut previous = head;
    for k in 0..len {
        let node = if k == 0 { head } else { e.mem.alloc(8) };
        if k != 0 {
            e.mem.set_u32(previous + 4, node);
        }
        e.mem.set_u32(node, 0x0c00 + k);
        previous = node;
    }
    head
}

#[test]
fn ni_pointer_list_remove() {
    Diff::new(entry!(
        0x0063_1620,
        obstacle_containers::ni_pointer_list_remove(Ptr, Ptr)
    ))
    .common()
    .family(&engine_typed::scene::SCENE)
    .family(&engine_typed::ai::AI)
    .plain(0x0063_1620)
    .goes_by_address(OBSTACLE_BY_ADDRESS)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        container_family_stubs(e);
        let head = simple_list(e, case.word(0));
        let mut objects = vec![];
        let mut node = head;
        while case.word(0) != 0 && node != 0 {
            let object = ref_object(e, 1);
            e.mem.set_u32(node, object);
            objects.push(object);
            node = e.mem.u32(node + 4);
        }
        // The item: that of node 0 (the head), 1 or 2, one no node holds, or null.
        let item = e.mem.alloc(4);
        let value = match case.word(1) {
            4 => 0,
            which => match objects.get(which as usize) {
                Some(object) => *object,
                None => ref_object(e, 1),
            },
        };
        e.mem.set_u32(item, value);
        vec![head, item]
    })
    .run()
    .assert_same();
}

#[test]
fn map_delete_item() {
    Diff::new(entry!(
        0x0069_1a30,
        obstacle_containers::map_delete_item(Ptr, Ptr)
    ))
    .common()
    .family(&engine_typed::scene::SCENE)
    .plain(0x0069_1a30)
    .goes_by_address(OBSTACLE_BY_ADDRESS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        container_family_stubs(e);
        let (map, items) = container_map(e);
        // The value: null, or an object of one reference (deleted) or two.
        let value = match case.word(0) {
            0 => 0,
            count => ref_object(e, count),
        };
        e.mem.set_u32(items[1] + 8, value);
        vec![map, items[1]]
    })
    .run()
    .assert_same();
}

#[test]
fn map_set_value() {
    Diff::new(entry!(
        0x006a_63e0,
        obstacle_containers::map_set_value(Ptr, Ptr, u32, u32)
    ))
    .common()
    .family(&engine_typed::ai::AI)
    .family(&engine_typed::dispatch::DISPATCH)
    .plain(0x006a_63e0)
    .goes_by_address(OBSTACLE_BY_ADDRESS)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        container_family_stubs(e);
        let (map, items) = container_map(e);
        // The new value: null, an object of one reference or two, or the item's own value.
        let value = match case.word(1) {
            0 => 0,
            3 => e.mem.u32(items[2] + 8),
            count => ref_object(e, count),
        };
        vec![map, items[2], case.word(0), value]
    })
    .run()
    .assert_same();
}

/// The `Obstacles` array's constructor and destructor and the sized `operator delete`, logged, for
/// a test naming the dispatch family: with the log, the interlocked imports and the count of live
/// `NiRefObject`s (`011f4400`) mapped.
fn reference_obstacle_array_stubs(e: &mut Engine) {
    e.map(LOG, 0x3000);
    e.map(0x011f_4000, 0x1000);
    interlocked_imports(e);
    e.register(0x00aa_1460, |e, a| {
        log(e, 0x00aa_1460, a[0]);
        log(e, 0x00aa_1460 + 1, a[1]);
        ret(0)
    });
    e.register(0x006c_6160, |e, a| {
        log(e, 0x006c_6160, a[0]);
        ret(0)
    });
    e.register(0x006c_6190, |e, a| {
        log(e, 0x006c_6190, a[0]);
        ret(0)
    });
}

#[test]
fn reference_obstacle_array_new() {
    Diff::new(entry!(
        0x006c_1480,
        obstacle_data::reference_obstacle_array_new(Ptr) -> Ptr
    ))
    .common()
    .family(&engine_typed::dispatch::DISPATCH)
    .plain(0x006c_1480)
    .goes_by_address(OBSTACLE_BY_ADDRESS)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        reference_obstacle_array_stubs(e);
        let o = e.mem.alloc(0x1c);
        for k in 0..7 {
            e.mem.set_u32(o + 4 * k, case.word(0));
        }
        vec![o]
    })
    .run()
    .assert_same();
}

#[test]
fn reference_obstacle_array_drop() {
    Diff::new(entry!(
        0x006c_1520,
        obstacle_data::reference_obstacle_array_drop(Ptr)
    ))
    .common()
    .family(&engine_typed::dispatch::DISPATCH)
    .plain(0x006c_1520)
    .goes_by_address(OBSTACLE_BY_ADDRESS)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        reference_obstacle_array_stubs(e);
        let o = e.mem.alloc(0x1c);
        for k in 0..7 {
            e.mem.set_u32(o + 4 * k, case.word(0));
        }
        vec![o]
    })
    .run()
    .assert_same();
}

#[test]
fn reference_obstacle_array_scalar_delete() {
    Diff::new(entry!(
        0x006c_14f0,
        obstacle_data::reference_obstacle_array_scalar_delete(Ptr, u32) -> Ptr
    ))
    .common()
    .family(&engine_typed::dispatch::DISPATCH)
    .plain(0x006c_14f0)
    .goes_by_address(OBSTACLE_BY_ADDRESS)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 0xffff_fffe])])
    .setup(|e, case| {
        reference_obstacle_array_stubs(e);
        let o = e.mem.alloc(0x1c);
        e.mem.set_u32(o + 8, case.word(0));
        vec![o, case.word(1)]
    })
    .run()
    .assert_same();
}

/// A vtable whose child attach and detach slots are [`VT_ATTACH`] and [`VT_DETACH`].
fn debug_vtable(e: &mut Engine) -> u32 {
    let vt = e.mem.alloc(0x100);
    e.mem.set_u32(vt + 0xdc, VT_ATTACH);
    e.mem.set_u32(vt + 0xe8, VT_DETACH);
    vt
}

/// A scene node with a [`debug_vtable`].
fn debug_node(e: &mut Engine) -> u32 {
    let node = e.mem.alloc(0x10);
    let vt = debug_vtable(e);
    e.mem.set_u32(node, vt);
    node
}

/// Stands in for the debug drawing's callees outside the family: each logs its words (a colour,
/// a point or an update record by its words), the constructors answer their memory (a node gets
/// a [`debug_vtable`]), and `MakeQuadBox` answers a shape of its own (`0x100` bytes). The colour,
/// the shape's translation, the update record and the map's first item are the exe's own. Puts a
/// [`debug_node`] as the scene root (`+0x0c` of the object at `011dea10`, which [`stand_ins`]
/// made) and the exe's alpha constants in place. After [`stand_ins`].
fn debug_box_stubs(e: &mut Engine) {
    let tes = e.mem.u32(0x011d_ea10);
    let scene = debug_node(e);
    e.mem.set_u32(tes + 0x0c, scene);
    e.mem.set_u32(0x0101_622c, 0x3e80_0000);
    e.mem.set_u32(0x0101_6248, HALF);
    e.register(VT_ATTACH, |e, a| {
        for (k, word) in a.iter().take(3).enumerate() {
            log(e, VT_ATTACH + k as u32, *word);
        }
        ret(0)
    });
    e.register(VT_DETACH, |e, a| {
        log(e, VT_DETACH, a[0]);
        log(e, VT_DETACH + 1, a[1]);
        ret(0)
    });
    e.register(0x0043_91c0, |e, a| {
        log(e, 0x0043_91c0, a[0]);
        ret(a[0])
    });
    e.register(0x00a7_5650, |e, a| {
        log(e, 0x00a7_5650, a[0]);
        ret(a[0])
    });
    e.register(0x00a5_ecb0, |e, a| {
        log(e, 0x00a5_ecb0, a[0]);
        log(e, 0x00a5_ecb0 + 1, a[1]);
        let vt = debug_vtable(e);
        e.mem.set_u32(a[0], vt);
        ret(a[0])
    });
    e.register(0x0049_ed90, |e, a| {
        log(e, 0x0049_ed90, a[0]);
        log(e, 0x0049_ed90 + 1, a[1]);
        ret(0)
    });
    e.register(0x0068_c9f0, |e, a| {
        log(e, 0x0068_c9f0, a[0]);
        log(e, 0x0068_c9f0 + 1, a[1]);
        ret(0)
    });
    e.register(0x0043_9410, |e, a| {
        log(e, 0x0043_9410, a[0]);
        log(e, 0x0043_9410 + 1, a[1]);
        ret(0)
    });
    e.register(0x0043_fa80, |e, a| {
        log(e, 0x0043_fa80, a[0]);
        log(e, 0x0043_fa80 + 1, a[1]);
        ret(0)
    });
    e.register(0x00a5_a040, |e, a| {
        log(e, 0x00a5_a040, a[0]);
        ret(0)
    });
    e.register(0x004d_ef90, |e, a| {
        log(e, 0x004d_ef90, a[0]);
        ret(0)
    });
    e.register(0x004b_c450, |e, a| {
        log(e, 0x004b_c450, a[0]);
        for k in 0..3 {
            log(e, 0x004b_c451, e.mem.u32(a[1] + 4 * k));
        }
        ret(0)
    });
    e.register(0x00a5_9c60, |e, a| {
        log(e, 0x00a5_9c60, a[0]);
        for k in 0..3 {
            log(e, 0x00a5_9c61, e.mem.u32(a[1] + 4 * k));
        }
        ret(0)
    });
    e.register(0x004b_2eb0, |e, a| {
        for corner in a.iter().take(8) {
            for k in 0..3 {
                log(e, 0x004b_2eb0, e.mem.u32(corner + 4 * k));
            }
        }
        for k in 0..4 {
            log(e, 0x004b_2eb1, e.mem.u32(a[8] + 4 * k));
        }
        log(e, 0x004b_2eb2, a[9]);
        ret(e.mem.alloc(0x100))
    });
}

/// An `ObstacleData` slot (as [`obstacle_data_block`]) whose `BoxMin` and `BoxMax` are `floats`
/// and whose `sp3DNode` is `node`.
fn debug_obstacle(e: &mut Engine, floats: [u32; 6], node: u32) -> u32 {
    let o = obstacle_data_block(e, 0, 1, 0);
    for (i, float) in (0..).zip(floats) {
        e.mem.set_u32(o + 0x40 + 4 * i, float);
    }
    e.mem.set_u32(o + 0x10, 0x0c10);
    e.mem.set_u32(o + 0x88, node);
    let slot = e.mem.alloc(4);
    e.mem.set_u32(slot, o);
    slot
}

#[test]
fn create_bounding_box_node() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006c_5840,
            obstacle_debug::create_bounding_box_node(Ptr, u32, u32)
        ))
        .common()
        .goes_by_address(OBSTACLE_BY_ADDRESS)
        .by(base)
        .plain(0x006c_5840)
        .inputs(&inputs(&[&P3, &P3]))
        .max_cases(128)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            stand_ins(e);
            obstacle_manager_stubs(e);
            let manager = obstacle_manager(e, 1);
            let obstacle = debug_obstacle(e, std::array::from_fn(|i| bits(case, i)), 0);
            let node = e.mem.alloc(4);
            vec![manager, obstacle, node]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn add_bounding_box_node() {
    Diff::new(entry!(
        0x006c_5b20,
        obstacle_debug::add_bounding_box_node(Ptr, u32)
    ))
    .common()
    .goes_by_address(OBSTACLE_BY_ADDRESS)
    .plain(0x006c_5b20)
    .inputs(&[Input::Of(&[0, 0xb400])])
    .setup(|e, case| {
        stand_ins(e);
        obstacle_manager_stubs(e);
        let manager = obstacle_manager(e, 1);
        let floats = [MINUS_ONE, ONE, TWO, FOUR, EIGHT, TEN];
        let obstacle = debug_obstacle(e, floats, case.word(0));
        vec![manager, obstacle]
    })
    .run()
    .assert_same();
}

/// A manager for `DrawObstacles`: its draw flag the opposite of `draw`, a [`debug_node`] root or
/// none, and a `FormIDMap` ([`map_stand_in`], four buckets) of `entries` items (0 to 2), each
/// holding a prepared [`reference_obstacle_array`] of two obstacles.
fn draw_manager(e: &mut Engine, draw: u32, root: bool, entries: u32) -> u32 {
    e.mem.set_u32(OM_CELL_MAP, u32::from(entries == 2));
    let m = obstacle_manager(e, u8::from(draw == 0));
    if !root {
        e.mem.set_u32(m + 0x19c, 0);
    }
    let map = m + 0x1c;
    e.mem.set_u32(map + 4, 4);
    if entries == 0 {
        let table = e.mem.u32(map + 8);
        e.mem.set_u32(table + 4 * (MAP_KEY % 4), 0);
    }
    reference_obstacle_array(e, OM_CELL_PREPARED, [(1, 0), (0, 1)]);
    map_hash(e, map, 0, OM_CELL_PREPARED);
    m
}

#[test]
fn draw_obstacles() {
    Diff::new(entry!(0x006c_5460, obstacle_debug::draw_obstacles(Ptr, u8)))
        .common()
        .goes_by_address(OBSTACLE_BY_ADDRESS)
        .plain(0x006c_5460)
        .inputs(&[
            Input::Of(&[0, 1, 0x100]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            obstacle_manager_stubs(e);
            let manager = draw_manager(e, case.word(0) & 0xff, case.word(1) != 0, case.word(2));
            vec![manager, case.word(0)]
        })
        .run()
        .assert_same();
}

/// The group's fixtures reach what the comparisons need: the map walk's three ends, the list's
/// removals (the head's two cases among them) and a box for every obstacle of every map entry.
#[test]
fn group_c_fixtures_reach_their_branches() {
    fn run(addr: u32, setup: impl FnOnce(&mut Engine) -> Vec<u32>) -> (Engine, Vec<u32>) {
        let mut e = Engine::new_untyped_for_test();
        let args = setup(&mut e);
        e.call(addr, &args);
        (e, args)
    }
    let next = |which: usize, answer: u32| {
        let (e, args) = run(0x0055_9120, |e| {
            stand_ins(e);
            container_stubs(e);
            e.mem.set_u32(CONTAINER_HASH_ANSWER, answer);
            let (map, items) = container_map(e);
            let position = e.mem.alloc(4);
            e.mem.set_u32(position, items[which]);
            vec![map, position, e.mem.alloc(4), e.mem.alloc(4)]
        });
        match e.mem.u32(args[1]) {
            0 => 0,
            position => e.mem.u32(position + 4),
        }
    };
    assert_eq!(next(0, 0), 0x20, "the next item of the bucket");
    assert_eq!(next(1, 0), 0x32, "a later bucket's item");
    assert_eq!(next(2, 0), 0, "past the last bucket");
    assert_eq!(
        next(1, 0xffff_ffff),
        0x10,
        "a hash of -1 starts at bucket 0"
    );
    assert_eq!(
        next(1, 0x8000_0000),
        0,
        "a large hash ends the walk (unsigned)"
    );

    let remove = |len: u32, which: u32| {
        let (e, args) = run(0x0063_1620, |e| {
            stand_ins(e);
            container_stubs(e);
            let head = simple_list(e, len);
            let item = e.mem.alloc(4);
            e.mem.set_u32(item, 0x0c00 + which);
            vec![head, item]
        });
        let mut items = vec![];
        let mut node = args[0];
        while node != 0 {
            items.push(e.mem.u32(node));
            node = e.mem.u32(node + 4);
        }
        items
    };
    assert_eq!(remove(1, 0), vec![0], "a lone head is cleared");
    assert_eq!(
        remove(3, 0),
        vec![0x0c01, 0x0c02],
        "the head takes the second item"
    );
    assert_eq!(
        remove(3, 1),
        vec![0x0c00, 0x0c02],
        "a middle node is unlinked"
    );
    assert_eq!(
        remove(3, 2),
        vec![0x0c00, 0x0c01],
        "the last node is unlinked"
    );
    assert_eq!(remove(3, 3), vec![0x0c00, 0x0c01, 0x0c02], "no match");

    let boxes = |entries: u32| {
        let (e, _) = run(0x006c_5460, |e| {
            stand_ins(e);
            obstacle_manager_stubs(e);
            vec![draw_manager(e, 1, true, entries), 1]
        });
        (0..e.mem.u32(LOG))
            .filter(|n| e.mem.u32(LOG + 4 + 8 * n) == 0x004b_2eb2)
            .count()
    };
    assert_eq!(boxes(0), 0, "an empty map");
    assert_eq!(boxes(1), 2, "one entry of two obstacles");
    assert_eq!(boxes(2), 4, "two entries of two obstacles");
}

// ---- pathfinding-006 group B: an obstacle's cells, navmeshes, build, activity and point test ----

/// The words the group's stand-ins read: the reference's 3D node, the base of the exterior's nine
/// cells ([`outside_cells`]), and the rigid body's rotation and translation (twelve floats) and
/// local aabb (six) ([`build_stand_ins`]).
const REFERENCE_NODE: u32 = 0x0300_2fcc;
const OUTSIDE_CELLS: u32 = 0x0300_2fd8;
const BUILD_TRANSFORM: u32 = 0x0300_2f80;
const BUILD_AABB: u32 = 0x0300_2fb0;
/// The virtual function answering [`REFERENCE_NODE`].
const VT_REFERENCE_NODE: u32 = VT_FN + 0x1d0;

/// An `ObstacleData` whose `Center` is `(x, y, 0)` and whose world bounds reach `spread` from it in
/// x and y and `0` to `1` in z, held in a fresh pointer: the pointer's address.
fn cell_obstacle(e: &mut Engine, x: f32, y: f32, spread: f32) -> u32 {
    let o = e.mem.alloc(0x8c);
    point_at(e, o + 0x10, [x.to_bits(), y.to_bits(), 0]);
    point_at(
        e,
        o + 0x58,
        [(x - spread).to_bits(), (y - spread).to_bits(), 0],
    );
    point_at(
        e,
        o + 0x64,
        [(x + spread).to_bits(), (y + spread).to_bits(), ONE],
    );
    let slot = e.mem.alloc(4);
    e.mem.set_u32(slot, o);
    slot
}

/// The box test (`006d93d0`): logs the box's six floats and answers whether it meets the bounds
/// `min`..`max`, every axis by ordered comparisons (a NaN misses).
fn box_overlap_stand_in(e: &mut Engine) {
    e.register(0x006d_93d0, |e, a| {
        for corner in [a[0], a[1]] {
            for axis in 0..3 {
                let w = e.mem.u32(corner + 4 * axis);
                log(e, 0x006d_93d0, w);
            }
        }
        let meets = (0..3).all(|axis| {
            let f = |at: u32| e.mem.f32(at + 4 * axis);
            f(a[0]) <= f(a[3]) && f(a[2]) <= f(a[1])
        });
        ret(u32::from(meets))
    });
}

/// An exterior current cell (world space at +0x20, not interior) put in [`OVERLAP_CELL`], and its
/// world space's cells: the lookup (`005875a0`, logged) answers none when both coordinates are odd
/// and otherwise one of nine cells by `3x + y` (mod 9), each holding [`overlap_stand_ins`]' navmesh
/// array; every fourth from the third is not loaded (`00450ff0`, its word at +0x68).
fn outside_cells(e: &mut Engine) {
    let cells = e.mem.alloc(9 * 0x70);
    let navmeshes = e.mem.u32(OVERLAP_NAVMESHES);
    for k in 0..9 {
        let cell = cells + 0x70 * k;
        e.mem.set_u32(cell + 0x64, navmeshes);
        e.mem.set_u32(cell + 0x68, u32::from(k % 4 != 2));
    }
    e.mem.set_u32(OUTSIDE_CELLS, cells);
    let current = e.mem.alloc(0x70);
    let world_space = e.mem.alloc(8);
    e.mem.set_u32(current + 0x20, world_space);
    e.mem.set_u32(OVERLAP_CELL, current);
    e.register(0x0058_75a0, |e, a| {
        log(e, 0x0058_75a0, a[1]);
        log(e, 0x0058_75a0 + 1, a[2]);
        if a[1] & a[2] & 1 == 1 {
            return ret(0);
        }
        let k = a[1].wrapping_mul(3).wrapping_add(a[2]) % 9;
        ret(e.mem.u32(OUTSIDE_CELLS) + 0x70 * k)
    });
    e.register(0x0045_0ff0, |e, a| {
        log(e, 0x0045_0ff0, a[0]);
        ret(e.mem.u32(a[0] + 0x68))
    });
}

/// The current cell of the case's kind: an interior (1), none (0) or an exterior cell (2).
fn current_cell(e: &mut Engine, kind: u32) {
    match kind {
        0 => e.mem.set_u32(OVERLAP_CELL, 0),
        2 => outside_cells(e),
        _ => {}
    }
}

/// Obstacle centres around the cell borders (4096 a side): inside a cell, a hair under a border,
/// negative, on a border, NaN, beyond the integer range (`_ftol2_sse`'s 0x80000000), infinite, tiny
/// and huge.
const CELL_CENTERS: [[f32; 2]; 9] = [
    [100.0, 200.0],
    [4095.9, -0.5],
    [-4096.5, 8191.0],
    [-1.0, 4096.0],
    [f32::NAN, 10.0],
    [3.0e9, -3.0e9],
    [f32::INFINITY, f32::NEG_INFINITY],
    [-1.0e-30, 12288.0],
    [2047.0, -2048.0],
];

#[test]
fn cell_list_for_obstacle() {
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x006c_1ea0,
            obstacle_build::cell_list_for_obstacle(u32, u32) -> bool
        ))
        .common()
        .by(base)
        .plain(0x006c_1ea0)
        .goes_by_address(OBSTACLE_BY_ADDRESS)
        .inputs(&[
            Input::Of(&[2, 0, 1]),
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8]),
            Input::Of(&[0x4120_0000, 0x459c_4000, 0x7fc0_0000]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            overlap_stand_ins(e, OM_CELL_OVERLAP);
            navmeshes_clear_stand_in(e);
            array_add_stand_in(e);
            box_overlap_stand_in(e);
            current_cell(e, case.word(0));
            let [x, y] = CELL_CENTERS[case.word(1) as usize];
            let slot = cell_obstacle(e, x, y, f32::from_bits(case.word(2)));
            let data = e.mem.alloc(0x40);
            vec![slot, array(e, data, 0, 0x10)]
        })
        .run()
        .assert_same();
    }
}

/// Navmesh grid bounds (`min`, `max`) against [`cell_obstacle`]'s bounds about `(100, 200)`: met
/// once the top is raised by 128, missed by 2 after it, missed in x, a NaN top, and a top that
/// rounds when raised.
const GRID_BOUNDS: [[[f32; 3]; 2]; 5] = [
    [[0.0, 0.0, -200.0], [4096.0, 4096.0, -100.0]],
    [[0.0, 0.0, -200.0], [4096.0, 4096.0, -130.0]],
    [[200.0, 0.0, -200.0], [300.0, 4096.0, 50.0]],
    [[0.0, 0.0, -200.0], [4096.0, 4096.0, f32::NAN]],
    [[0.0, 0.0, -200.0], [4096.0, 4096.0, -127.99999]],
];

/// [`overlap_stand_ins`]' navmeshes with grid bounds from [`GRID_BOUNDS`] (navmesh `k` takes
/// `first + k`) and `top` for the first one's top when given.
fn grid_navmeshes(e: &mut Engine, first: u32, top: Option<u32>) {
    let list = e.mem.u32(e.mem.u32(OVERLAP_NAVMESHES) + 4);
    for k in 0..2 {
        let navmesh = e.mem.u32(list + 4 * k);
        let [min, max] = GRID_BOUNDS[((first + k) % 5) as usize];
        point_at(e, navmesh + 0xb4, min.map(f32::to_bits));
        point_at(e, navmesh + 0xc0, max.map(f32::to_bits));
        if let (0, Some(top)) = (k, top) {
            e.mem.set_u32(navmesh + 0xc8, top);
        }
    }
}

#[test]
fn overlapping_navmeshes() {
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x006c_2050,
            obstacle_build::overlapping_navmeshes(u32, u32) -> bool
        ))
        .common()
        .by(base)
        .plain(0x006c_2050)
        .goes_by_address(OBSTACLE_BY_ADDRESS)
        .inputs(&[
            Input::Of(&[1, 0, 2]),
            Input::Of(&[2, 0, 1]),
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Of(&[0x4120_0000, 0x7fc0_0000]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            overlap_stand_ins(e, OM_CELL_OVERLAP);
            navmeshes_clear_stand_in(e);
            array_add_stand_in(e);
            box_overlap_stand_in(e);
            e.mem.set_u32(OM_CELL_OVERLAP, case.word(1));
            current_cell(e, case.word(0));
            grid_navmeshes(e, case.word(2), None);
            let slot = cell_obstacle(e, 100.0, 200.0, f32::from_bits(case.word(3)));
            vec![slot, array(e, 0, 0, 0)]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn overlapping_navmeshes_swept() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006c_2050,
            obstacle_build::overlapping_navmeshes(u32, u32) -> bool
        ))
        .common()
        .by(base)
        .plain(0x006c_2050)
        .goes_by_address(OBSTACLE_BY_ADDRESS)
        .inputs(&[Input::F32, Input::F32Swept(0x42c8_0000)])
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            stand_ins(e);
            overlap_stand_ins(e, OM_CELL_OVERLAP);
            navmeshes_clear_stand_in(e);
            array_add_stand_in(e);
            box_overlap_stand_in(e);
            e.mem.set_u32(OM_CELL_OVERLAP, 1);
            grid_navmeshes(e, 0, Some(bits(case, 0)));
            let slot = cell_obstacle(e, 100.0, 200.0, f32::from_bits(bits(case, 1)));
            vec![slot, array(e, 0, 0, 0)]
        })
        .run()
        .assert_same();
    }
}

/// An `ObstacleData` with world bounds `min`..`max` and `bActive` `active`, in a fresh pointer: the
/// pointer's address.
fn bounded_obstacle(e: &mut Engine, min: [u32; 3], max: [u32; 3], active: u8) -> u32 {
    let o = e.mem.alloc(0x8c);
    point_at(e, o + 0x58, min);
    point_at(e, o + 0x64, max);
    e.mem.set_u8(o + 0x74, active);
    let slot = e.mem.alloc(4);
    e.mem.set_u32(slot, o);
    slot
}

#[test]
fn update_active() {
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(0x006c_3440, obstacle_build::update_active(u32)))
            .common()
            .by(base)
            .plain(0x006c_3440)
            .inputs(&[
                Input::Of(&[
                    0x4240_0000,
                    0x423f_ffff,
                    0x42c0_0000,
                    0x42bf_ffff,
                    0x7fc0_0000,
                    0x8000_0000,
                    0x7f80_0000,
                ]),
                Input::Of(&[0x4180_0000, 0x417f_ffff, 0x7fc0_0000]),
                Input::Of(&[0x4180_0000, 0x417f_ffff, 0x7fc0_0000]),
                Input::Flag,
            ])
            .setup(|e, case| {
                stand_ins(e);
                obstacle_constants(e);
                let max = [case.word(1), case.word(2), case.word(0)];
                vec![bounded_obstacle(e, [0; 3], max, case.word(3) as u8)]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn update_active_swept() {
    for base in BY_THREAD {
        Diff::new(entry!(0x006c_3440, obstacle_build::update_active(u32)))
            .common()
            .by(base)
            .plain(0x006c_3440)
            .inputs(&inputs(&[&P3, &P3]))
            .max_cases(128)
            .float_sweep(FLOAT_SWEEP)
            .setup(|e, case| {
                stand_ins(e);
                obstacle_constants(e);
                let min = [bits(case, 0), bits(case, 1), bits(case, 2)];
                let max = [bits(case, 3), bits(case, 4), bits(case, 5)];
                vec![bounded_obstacle(e, min, max, 1)]
            })
            .run()
            .assert_same();
    }
}

/// Orientations (row-major): the identity, a quarter turn about z, a tilt about x and zero.
const ORIENTATIONS: [[f32; 9]; 4] = [
    [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
    [0.0, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0],
    [1.0, 0.0, 0.0, 0.0, 0.6, -0.8, 0.0, 0.8, 0.6],
    [0.0; 9],
];

/// An `ObstacleData` for the point test centred on `(1, 2, 0.5)` with one of [`ORIENTATIONS`] and the
/// box from `(-1, -2)` to `(1, 2)`, in a fresh pointer: the pointer's address.
fn boxed_obstacle(e: &mut Engine, orientation: usize) -> u32 {
    let o = e.mem.alloc(0x8c);
    point_at(e, o + 0x10, [ONE, TWO, HALF]);
    for (i, f) in (0..).zip(ORIENTATIONS[orientation]) {
        e.mem.set_u32(o + 0x1c + 4 * i, f.to_bits());
    }
    point_at(e, o + 0x40, [MINUS_ONE, 0xc000_0000, 0]);
    point_at(e, o + 0x4c, [ONE, TWO, 0]);
    let slot = e.mem.alloc(4);
    e.mem.set_u32(slot, o);
    slot
}

/// Points about [`boxed_obstacle`]: its centre, on each edge of its box and a hair outside, at its
/// height range's ends for a half below and above, a NaN and far above.
const BOX_POINTS: [[f32; 3]; 9] = [
    [1.0, 2.0, 0.5],
    [0.0, 2.0, 0.5],
    [2.0, 4.0, 0.5],
    [-1.0e-7, 2.0, 0.5],
    [1.0, -0.000_000_1, 0.5],
    [1.0, 2.0, 0.0],
    [1.0, 2.0, 1.0],
    [f32::NAN, 2.0, 0.5],
    [1.0, 2.0, 1.0e30],
];

#[test]
fn contains_point() {
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x006c_3570,
            obstacle_build::contains_point(u32, u32, f32, f32) -> bool
        ))
        .common()
        .by(base)
        .plain(0x006c_3570)
        .goes_by_address(OBSTACLE_BY_ADDRESS)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8]),
            Input::Of(&[HALF, 0, 0x7fc0_0000]),
            Input::Of(&[HALF, 0, 0x7fc0_0000]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            let p = point(e, BOX_POINTS[case.word(0) as usize].map(f32::to_bits));
            let slot = boxed_obstacle(e, case.word(3) as usize);
            vec![p, slot, case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn contains_point_swept() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006c_3570,
            obstacle_build::contains_point(u32, u32, f32, f32) -> bool
        ))
        .common()
        .by(base)
        .plain(0x006c_3570)
        .goes_by_address(OBSTACLE_BY_ADDRESS)
        .inputs(&inputs(&[
            &P3,
            &[Input::F32Swept(TWO), Input::F32Swept(ONE)],
            &[Input::Of(&[0, 1, 2, 3])],
        ]))
        .max_cases(256)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            stand_ins(e);
            let p = case_point(e, case, 0);
            let slot = boxed_obstacle(e, case.word(5) as usize);
            vec![p, slot, bits(case, 3), bits(case, 4)]
        })
        .run()
        .assert_same();
    }
}

/// The rigid body's callees outside the families: the Havok transform's source (`004b4f00`) and
/// build (`00632b40`), the transform read (`00624ad0`, the rotation and translation from
/// [`BUILD_TRANSFORM`]), the aabb's constructor (`00437c10`) and local aabb (`00c8d390`, from
/// [`BUILD_AABB`]), the Euler angles (`00a592c0`), the vector's copy to a point (`00458620`) and
/// `fmodf` (`004b1500`, Rust's remainder, as the C runtime's exact one). All logged; the clock's
/// time (`011f63a8`) is `0x1234`.
fn build_stand_ins(e: &mut Engine) {
    obstacle_constants(e);
    e.mem.set_u32(0x011f_63a8, 0x1234);
    e.register(0x004b_4f00, |e, a| {
        log(e, 0x004b_4f00, a[0]);
        ret(a[0] + 0x40)
    });
    e.register(0x0063_2b40, |e, a| {
        log(e, 0x0063_2b40, a[1]);
        ret(a[0])
    });
    e.register(0x0062_4ad0, |e, a| {
        log(e, 0x0062_4ad0, a[1]);
        for word in 0..12 {
            let w = e.mem.u32(BUILD_TRANSFORM + 4 * word);
            e.mem.set_u32(a[0] + 4 * word, w);
        }
        ret(a[0])
    });
    e.register(0x0043_7c10, |e, a| {
        log(e, 0x0043_7c10, 0);
        ret(a[0])
    });
    e.register(0x00c8_d390, |e, a| {
        log(e, 0x00c8_d390, a[0]);
        for word in 0..3 {
            let low = e.mem.u32(BUILD_AABB + 4 * word);
            let high = e.mem.u32(BUILD_AABB + 0xc + 4 * word);
            e.mem.set_u32(a[1] + 4 * word, low);
            e.mem.set_u32(a[1] + 0x10 + 4 * word, high);
        }
        ret(0)
    });
    e.register(0x00a5_92c0, |e, _| {
        log(e, 0x00a5_92c0, 0);
        ret(1)
    });
    e.register(0x0045_8620, |e, a| {
        for word in 0..3 {
            let w = e.mem.u32(a[1] + 4 * word);
            e.mem.set_u32(a[0] + 4 * word, w);
        }
        ret(a[0])
    });
    e.register(0x004b_1500, |e, a| {
        log(e, 0x004b_1500, a[0]);
        ret_f(f64::from(f32::from_bits(a[0]) % f32::from_bits(a[1])))
    });
}

/// Rotations (row-major) whose bottom row picks each column for `u`: the identity (z), a quarter
/// turn about x (y) and about y (x), a half turn about x (`u.z` below 0), ties of the first two and
/// of the first and last, a NaN, a general rotation and a negative pick.
const BUILD_ROTATIONS: [[f32; 9]; 9] = [
    [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
    [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, -1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0],
    [1.0, 0.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, -1.0],
    [0.6, 0.0, 0.8, 0.0, 1.0, 0.0, 0.7, 0.7, 0.1],
    [0.6, 0.0, 0.8, 0.0, 1.0, 0.0, 0.7, 0.1, -0.7],
    [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, f32::NAN, 0.5, 0.2],
    [0.36, 0.48, -0.8, -0.8, 0.6, 0.0, 0.48, 0.64, 0.6],
    [1.0, 0.0, 0.0, 0.0, 0.3, 0.9, 0.2, -0.9, 0.3],
];

/// Translations putting corners of [`BUILD_AABBS`]' first box at, inside and outside the 15 units
/// from a cell border: well inside a cell, 15 and 13 past one in x, 15 and 11 under 0 in y, a
/// negative border, a NaN and far out.
const BUILD_TRANSLATIONS: [[f32; 3]; 6] = [
    [100.0, 200.0, 0.0],
    [4112.0, 300.0, 5.0],
    [4110.0, -13.0, 0.0],
    [-8180.5, 12290.25, -3.0],
    [f32::NAN, 50.0, 0.0],
    [1.0e9, -1.0e9, 5.0],
];

/// Local aabbs (`lower`, `upper`): a small box, a large one and a point.
const BUILD_AABBS: [[f32; 6]; 3] = [
    [-1.0, -2.0, -0.5, 1.0, 2.0, 0.5],
    [-20.0, -20.0, 0.0, 20.0, 20.0, 100.0],
    [0.0; 6],
];

/// An `ObstacleData` whose rigid body is there unless `kind` is 0 and has a Havok object unless it
/// is 1.
fn rigid_obstacle(e: &mut Engine, kind: u32) -> u32 {
    let o = e.mem.alloc(0x8c);
    if kind != 0 {
        let rigid_body = e.mem.alloc(0x10);
        if kind != 1 {
            let havok = e.mem.alloc(0x80);
            e.mem.set_u32(rigid_body + 8, havok);
        }
        e.mem.set_u32(o + 0x0c, rigid_body);
    }
    o
}

#[test]
fn build_from_rigid_body() {
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x006c_2650,
            obstacle_build::build_from_rigid_body(u32) -> bool
        ))
        .common()
        .by(base)
        .plain(0x006c_2650)
        .goes_by_address(OBSTACLE_BY_ADDRESS)
        .inputs(&[
            Input::Of(&[2, 0, 1]),
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8]),
            Input::Of(&[0, 1, 2, 3, 4, 5]),
            Input::Of(&[0, 1, 2]),
        ])
        .max_cases(128)
        .setup(|e, case| {
            stand_ins(e);
            build_stand_ins(e);
            let rotation = BUILD_ROTATIONS[case.word(1) as usize];
            let translation = BUILD_TRANSLATIONS[case.word(2) as usize];
            for (i, f) in (0..).zip(rotation.iter().chain(&translation)) {
                e.mem.set_u32(BUILD_TRANSFORM + 4 * i, f.to_bits());
            }
            for (i, f) in (0..).zip(BUILD_AABBS[case.word(3) as usize]) {
                e.mem.set_u32(BUILD_AABB + 4 * i, f.to_bits());
            }
            vec![rigid_obstacle(e, case.word(0))]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn build_from_rigid_body_swept() {
    Diff::new(entry!(
        0x006c_2650,
        obstacle_build::build_from_rigid_body(u32) -> bool
    ))
    .common()
    .by(other_threads)
    .plain(0x006c_2650)
    .goes_by_address(OBSTACLE_BY_ADDRESS)
    .inputs(&inputs(&[
        &P3,
        &[Input::Of(&[0, 1, 7, 8])],
        &[Input::F32Swept(ONE), Input::F32Swept(MINUS_ONE)],
    ]))
    .max_cases(64)
    .float_sweep(FLOAT_SWEEP)
    .setup(|e, case| {
        stand_ins(e);
        build_stand_ins(e);
        let rotation = BUILD_ROTATIONS[case.word(3) as usize];
        for (i, f) in (0..).zip(rotation) {
            e.mem.set_u32(BUILD_TRANSFORM + 4 * i, f.to_bits());
        }
        for i in 0..3 {
            e.mem
                .set_u32(BUILD_TRANSFORM + 0x24 + 4 * i, bits(case, i as usize));
        }
        let (low, high) = (bits(case, 4), bits(case, 5));
        for (i, w) in (0..).zip([low, low, low, high, high, high]) {
            e.mem.set_u32(BUILD_AABB + 4 * i, w);
        }
        vec![rigid_obstacle(e, 2)]
    })
    .run()
    .assert_same();
}

/// A reference whose 3D node (virtual slot `0x1d0`) is `node` (the word at [`REFERENCE_NODE`]):
/// form id `0x55` at `+0xc`.
fn reference_with_node(e: &mut Engine, node: u32) -> u32 {
    let reference = e.mem.alloc(0x24);
    let vt = e.mem.alloc(0x1d4);
    e.mem.set_u32(vt + 0x1d0, VT_REFERENCE_NODE);
    e.mem.set_u32(reference, vt);
    e.mem.set_u32(reference + 0xc, 0x55);
    e.mem.set_u32(REFERENCE_NODE, node);
    e.register(VT_REFERENCE_NODE, |e, _| ret(e.mem.u32(REFERENCE_NODE)));
    reference
}

/// The reference obstacle tests' arguments: a reference with a node with children ([`ops_node`])
/// unless the case's first word is 0, whose collision object is there when the second is set (its
/// rigid body's motion type the third: 2 builds an obstacle, `006c2650` stopping early), and a
/// prepared array ([`ops_prepared_array`]) in a pointer.
fn reference_obstacles_args(e: &mut Engine, case: &Case) -> Vec<u32> {
    stand_ins(e);
    obstacle_ops_stubs(e);
    array_add_slot_stand_in(e);
    let rigid = e.mem.alloc(0x10);
    e.mem
        .set_u32(OP_COLLISION, if case.word(1) != 0 { 0x6000 } else { 0 });
    e.mem.set_u32(OP_RIGID, rigid);
    e.mem.set_u32(OP_MOTION, case.word(2));
    e.mem.set_u32(OP_CHILD_COUNT, 0);
    let children = e.mem.alloc(0x10);
    e.mem.set_u32(OP_CHILDREN, children);
    let node = if case.word(0) != 0 {
        ops_node(e, true)
    } else {
        0
    };
    let reference = reference_with_node(e, node);
    let parr = ops_prepared_array(e, 1);
    let array_slot = e.mem.alloc(4);
    e.mem.set_u32(array_slot, parr);
    vec![reference, array_slot]
}

#[test]
fn fill_reference_obstacles() {
    Diff::new(entry!(
        0x006c_34f0,
        obstacle_build::fill_reference_obstacles(u32, u32) -> bool
    ))
    .common()
    .plain(0x006c_34f0)
    .goes_by_address(OBSTACLE_BY_ADDRESS)
    .inputs(&[Input::Of(&[1, 0]), Input::Flag, Input::Of(&[0, 2])])
    .setup(reference_obstacles_args)
    .run()
    .assert_same();
}

#[test]
fn refill_reference_obstacles() {
    Diff::new(entry!(
        0x006c_3520,
        obstacle_build::refill_reference_obstacles(u32, u32) -> bool
    ))
    .common()
    .plain(0x006c_3520)
    .goes_by_address(OBSTACLE_BY_ADDRESS)
    .inputs(&[
        Input::Of(&[1, 0]),
        Input::Flag,
        Input::Of(&[0, 2]),
        Input::Flag,
    ])
    .setup(|e, case| {
        let args = reference_obstacles_args(e, case);
        // Four children with collision objects besides the node's: five obstacles, the fifth
        // growing the array past its first four.
        if case.word(3) != 0 {
            let first = ops_node(e, false);
            let other = ops_node(e, false);
            e.mem.set_u32(OP_CHILD0, first);
            e.mem.set_u32(OP_CHILD1, other);
            e.mem.set_u32(OP_CHILD_COLLISION, 0x6000);
            e.mem.set_u32(OP_CHILD_COUNT, 4);
        }
        args
    })
    .run()
    .assert_same();
}

// ---- pathfinding-006 group L: the obstacle manager's life, Havok callbacks, reference queues ----

/// The case's cells the manager-life stubs read.
const L_CREATE: u32 = 0x0300_2f60;
const L_CHECK: u32 = 0x0300_2f64;
const L_NEW: u32 = 0x0300_2f68;
const L_USER: u32 = 0x0300_2f6c;
const L_FORM: u32 = 0x0300_2f70;
const L_RB_HIT: u32 = 0x0300_2f74;
const L_RB_PREPARED: u32 = 0x0300_2f78;
const L_NEW_COUNT: u32 = 0x0300_2f7c;
/// The rigid-body map's hash (reading [`L_RB_PREPARED`]) and a plain key-modulo-4 hash.
const L_HASH_RB: u32 = 0x7400_0004;
const L_HASH_KEY: u32 = 0x7500_0004;
/// The manager instance, the word whose bit 0 says it is built, and `fTimeToNextSwap`'s first value.
const L_INSTANCE: u32 = 0x011d_71e0;
const L_INSTANCE_GUARD: u32 = 0x011d_73a0;
const L_TIME_TO_NEXT_SWAP: u32 = 0x0106_c398;

/// The maps a manager at `base` holds: `FormIDMap` and the door maps as [`ops_manager`] makes
/// them (from `OP_MAP`), the rigid body map hitting [`MAP_KEY`] when [`L_RB_HIT`] is set.
fn life_map_at(e: &mut Engine, at: u32, base: u32) {
    let cell = e.mem.u32(OP_MAP);
    match at.wrapping_sub(base) {
        0xe0 => {
            let hit = e.mem.u32(L_RB_HIT) != 0;
            map_stand_in(e, at, L_HASH_RB, hit);
        }
        0x1c => map_stand_in(e, at, MAP_HASH_OP, cell != 0),
        0x100 => map_stand_in(e, at, MAP_HASH_OP, cell & 2 != 0),
        0x110 => map_stand_in(e, at, MAP_HASH_OP, cell & 1 != 0),
        _ => map_stand_in(e, at, MAP_HASH_OP, false),
    }
}

/// Stands in for the manager-life callees on top of [`obstacle_ops_stubs`]: each logs its words;
/// the map constructors build [`life_map_at`]'s maps (for the instance), the tasklet group's
/// creation and check, the allocations, the entity's user data and the form lookup read the case's
/// cells.
fn life_stubs(e: &mut Engine) {
    obstacle_ops_stubs(e);
    ops_obstacles_enabled(e);
    e.map(0x0106_c000, 0x1000);
    e.mem.set_u32(L_TIME_TO_NEXT_SWAP, 0x3f40_0000);
    e.register(L_HASH_RB, |e, a| map_hash(e, a[0], a[1], L_RB_PREPARED));
    e.register(L_HASH_KEY, |_, a| ret(a[1] % 4));
    logged(
        e,
        &[
            0x0044_fae0,
            0x0096_a2d0,
            0x004e_e810,
            0x006c_6450,
            0x0044_dee0,
            0x006c_60a0,
            0x006c_6c10,
            0x0045_d260,
            0x0046_ffb0,
            0x006c_6c40,
            0x006c_6b80,
            0x006c_6350,
            0x006c_6a80,
            0x006c_6680,
            0x004e_e840,
            0x0044_fb00,
            0x0040_4eb0,
            0x0040_4ee0,
            0x00ec_658f,
            0x00b0_0bc0,
            0x00b0_0c20,
            0x006c_0100,
            0x0061_f580,
            0x0043_8af0,
            0x0047_0470,
            0x004e_e920,
            0x006c_6700,
            0x0042_fa40,
            0x0069_93c0,
            0x004d_ef90,
        ],
    );
    e.register(0x006c_5fc0, |e, a| {
        log(e, 0x006c_5fc0, a[0]);
        log(e, 0x006c_5fc1, a[1]);
        life_map_at(e, a[0], L_INSTANCE);
        ret(a[0])
    });
    e.register(0x006c_6070, |e, a| {
        log(e, 0x006c_6070, a[0]);
        log(e, 0x006c_6071, a[1]);
        life_map_at(e, a[0], L_INSTANCE);
        ret(a[0])
    });
    e.register(0x00b0_0a00, |_, _| ret(0x5150));
    e.register(0x00b0_0a80, |e, a| {
        log(e, 0x00b0_0a80, a[0]);
        log(e, 0x00b0_0a81, a[1]);
        ret(0xab00 | e.mem.u32(L_CREATE))
    });
    e.register(0x00b0_0ae0, |e, a| {
        log(e, 0x00b0_0ae0, a[0]);
        log(e, 0x00b0_0ae1, a[1]);
        ret(0xab00 | e.mem.u32(L_CHECK))
    });
    // `operator new`: the case's bit for the nth allocation says whether it fails.
    e.register(0x0040_1000, |e, a| {
        log(e, 0x0040_1000, a[0]);
        let n = e.mem.u32(L_NEW_COUNT);
        e.mem.set_u32(L_NEW_COUNT, n + 1);
        if e.mem.u32(L_NEW) >> n & 1 != 0 {
            ret(0)
        } else {
            ret(e.mem.alloc(a[0]))
        }
    });
    // A listener's deleting destructor (virtual slot 0).
    e.register(VT_FN, |e, a| {
        log(e, VT_FN, a[0]);
        log(e, VT_FN + 1, a[1]);
        ret(a[0])
    });
    e.register(0x004b_5a80, |e, a| {
        log(e, 0x004b_5a80, a[0]);
        ret(e.mem.u32(L_USER))
    });
    e.register(0x0048_39c0, |e, a| {
        log(e, 0x0048_39c0, a[0]);
        ret(e.mem.u32(L_FORM))
    });
    e.register(0x0090_5820, |e, a| {
        log(e, 0x0090_5820, a[0]);
        log(e, 0x0090_5821, e.mem.u32(a[1]));
        ret(0)
    });
    // The navmesh holder: made empty, filled by the temporary of `00690890`, assigned.
    e.register(0x0042_fb00, |e, a| {
        log(e, 0x0042_fb00, a[0]);
        e.mem.set_u32(a[0], 0);
        ret(a[0])
    });
    e.register(0x0046_4ff0, |e, a| {
        log(e, 0x0046_4ff0, a[1]);
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    e.register(0x0042_f4c0, |e, a| {
        let value = e.mem.u32(a[1]);
        log(e, 0x0042_f4c0, value);
        e.mem.set_u32(a[0], value);
        ret(a[0])
    });
}

/// A manager block of `0x1c0` bytes at `base` (`0x6b` bytes) with [`life_map_at`]'s maps, the case's
/// draw flag, and listeners (objects with a vtable, or null).
fn life_manager_at(e: &mut Engine, base: u32, draw: u32, listeners: u32) {
    for i in 0..0x70 {
        e.mem.set_u32(base + 4 * i, 0x6b6b_6b6b);
    }
    for map in [0x1c, 0x100, 0x110, 0xe0] {
        life_map_at(e, base + map, base);
    }
    e.mem.set_u8(base + 0x198, draw as u8);
    e.mem.set_u32(base + 0x19c, 0);
    for (i, field) in [0x120u32, 0x124].into_iter().enumerate() {
        let listener = if listeners >> i & 1 != 0 {
            let l = e.mem.alloc(4);
            let vt = vtable(e);
            e.mem.set_u32(l, vt);
            l
        } else {
            0
        };
        e.mem.set_u32(base + field, listener);
    }
}

/// A fresh manager block ([`life_manager_at`]).
fn life_manager(e: &mut Engine, draw: u32, listeners: u32) -> u32 {
    let base = e.mem.alloc(0x1c0);
    life_manager_at(e, base, draw, listeners);
    base
}

/// The instance's guard word: bit 0 set means built, so [`life_manager_at`] lays it out; clear, the
/// constructor runs on it (with [`life_stubs`]' member constructors).
fn life_instance(e: &mut Engine, guard: u32) {
    e.mem.set_u32(L_INSTANCE_GUARD, guard);
    if guard & 1 != 0 {
        life_manager_at(e, L_INSTANCE, 0, 3);
    }
}

/// The obstacle the rigid body map finds: its parent array is the prepared `ReferenceObstacleArray`
/// (form id `0x44`).
fn life_lost_obstacle(e: &mut Engine) {
    let parr = ops_prepared_array(e, 1);
    let o = e.mem.alloc(0x8c);
    e.mem.set_u32(o + 8, parr);
    e.mem.set_u32(L_RB_PREPARED, o);
}

#[test]
fn entity_deactivated() {
    Diff::new(entry!(
        0x006c_0190,
        obstacle_listeners::entity_deactivated(Ptr, u32)
    ))
    .common()
    .goes_by_address(OBSTACLE_BY_ADDRESS)
    .plain(0x006c_0190)
    .inputs(&[Input::Of(&[0, 0x4321]), Input::Of(&[0, 1, 0xffff_fffe])])
    .setup(|e, case| {
        stand_ins(e);
        life_stubs(e);
        e.mem.set_u32(L_USER, case.word(0));
        life_instance(e, case.word(1));
        vec![0x8000, 0x99]
    })
    .run()
    .assert_same();
}

#[test]
fn entity_activated() {
    Diff::new(entry!(
        0x006c_01d0,
        obstacle_listeners::entity_activated(Ptr, u32)
    ))
    .common()
    .goes_by_address(OBSTACLE_BY_ADDRESS)
    .plain(0x006c_01d0)
    .inputs(&[Input::Of(&[0, 0x4321]), Input::Of(&[0, 1, 0xffff_fffe])])
    .setup(|e, case| {
        stand_ins(e);
        life_stubs(e);
        e.mem.set_u32(L_USER, case.word(0));
        life_instance(e, case.word(1));
        vec![0x8000, 0x99]
    })
    .run()
    .assert_same();
}

#[test]
fn entity_removed() {
    Diff::new(entry!(
        0x006c_0280,
        obstacle_listeners::entity_removed(Ptr, u32)
    ))
    .common()
    .goes_by_address(OBSTACLE_BY_ADDRESS)
    .plain(0x006c_0280)
    .inputs(&[
        Input::Of(&[0, MAP_KEY]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 2]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        life_stubs(e);
        e.mem.set_u32(L_USER, case.word(0));
        e.mem.set_u32(L_RB_HIT, case.word(2));
        let form = if case.word(3) != 0 {
            ops_reference(e)
        } else {
            0
        };
        e.mem.set_u32(L_FORM, form);
        e.mem.set_u32(OP_CONTAINS, case.word(4));
        e.mem.set_u32(OP_MAP, 1);
        life_lost_obstacle(e);
        life_instance(e, case.word(1));
        vec![0x8000, 0x99]
    })
    .run()
    .assert_same();
}

#[test]
fn manager_new() {
    Diff::new(entry!(
        0x006c_02c0,
        obstacle_manager_life::manager_new(Ptr) -> Ptr
    ))
    .common()
    .goes_by_address(OBSTACLE_BY_ADDRESS)
    .plain(0x006c_02c0)
    .inputs(&[Input::Of(&[0, 0x3f40_0000, 0xc2c8_0000])])
    .setup(|e, case| {
        stand_ins(e);
        life_stubs(e);
        e.mem.set_u32(L_TIME_TO_NEXT_SWAP, case.word(0));
        let m = e.mem.alloc(0x1c0);
        for i in 0..0x70 {
            e.mem.set_u32(m + 4 * i, 0x6b6b_6b6b);
        }
        vec![m]
    })
    .run()
    .assert_same();
}

#[test]
fn manager_drop() {
    Diff::new(entry!(
        0x006c_0510,
        obstacle_manager_life::manager_drop(Ptr)
    ))
    .common()
    .goes_by_address(OBSTACLE_BY_ADDRESS)
    .plain(0x006c_0510)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, case| {
        stand_ins(e);
        life_stubs(e);
        let m = life_manager(e, case.word(1), case.word(0));
        life_form_map(e, m + 0x1c, 0);
        vec![m]
    })
    .run()
    .assert_same();
}

#[test]
fn instance() {
    Diff::new(entry!(0x006c_0720, obstacle_manager_life::instance() -> Ptr))
        .common()
        .goes_by_address(OBSTACLE_BY_ADDRESS)
        .plain(0x006c_0720)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_fffe, 0xffff_ffff])])
        .setup(|e, case| {
            stand_ins(e);
            life_stubs(e);
            life_instance(e, case.word(0));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn initialize() {
    Diff::new(entry!(
        0x006c_07d0,
        obstacle_manager_life::initialize(Ptr) -> bool
    ))
    .common()
    .plain(0x006c_07d0)
    .inputs(&[Input::Flag, Input::Flag, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        life_stubs(e);
        e.mem.set_u32(L_CREATE, case.word(0));
        e.mem.set_u32(L_CHECK, case.word(1));
        e.mem.set_u32(L_NEW, case.word(2));
        vec![life_manager(e, 0, 3)]
    })
    .run()
    .assert_same();
}

#[test]
fn group_check() {
    Diff::new(entry!(
        0x006c_08e0,
        obstacle_manager_life::group_check(Ptr) -> bool
    ))
    .common()
    .plain(0x006c_08e0)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        stand_ins(e);
        life_stubs(e);
        e.mem.set_u32(L_CHECK, case.word(0));
        vec![e.mem.alloc(4)]
    })
    .run()
    .assert_same();
}

#[test]
fn release() {
    Diff::new(entry!(0x006c_0900, obstacle_manager_life::release(Ptr)))
        .common()
        .goes_by_address(OBSTACLE_BY_ADDRESS)
        .plain(0x006c_0900)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(|e, case| {
            stand_ins(e);
            life_stubs(e);
            let m = life_manager(e, case.word(1), case.word(0));
            life_form_map(e, m + 0x1c, 0);
            vec![m]
        })
        .run()
        .assert_same();
}

#[test]
fn group_flush() {
    Diff::new(entry!(0x006c_09d0, obstacle_manager_life::group_flush(Ptr)))
        .common()
        .plain(0x006c_09d0)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            stand_ins(e);
            life_stubs(e);
            vec![e.mem.alloc(4)]
        })
        .run()
        .assert_same();
}

/// A `NavMeshInfo` whose navmesh (`+0x54`) is a fresh block, or null.
fn life_info(e: &mut Engine, with_mesh: bool) -> u32 {
    let info = e.mem.alloc(0x60);
    if with_mesh {
        let mesh = e.mem.alloc(0x108);
        e.mem.set_u32(info + 0x54, mesh);
    }
    info
}

/// A `ReferenceObstacleArray` of two obstacles ([`obstacle_data_block`]) whose recorded navmeshes
/// are real infos: the first two (one with a navmesh, one without), the second one (with).
fn life_reference_array(e: &mut Engine) -> u32 {
    let parr = reference_obstacle_array(e, L_RB_PREPARED, [(1, 2), (0, 1)]);
    let data = e.mem.u32(parr + 0x10);
    for (i, meshes) in [[true, false], [true, true]].into_iter().enumerate() {
        let o = e.mem.u32(data + 4 * i as u32);
        let infos = e.mem.u32(o + 0x7c);
        let count = e.mem.u32(o + 0x80);
        for k in 0..count {
            let info = life_info(e, meshes[k as usize]);
            e.mem.set_u32(infos + 4 * k, info);
        }
    }
    parr
}

/// `FormIDMap` as `GetNext` walks it: four buckets (the key modulo 4), `entries` (0 to 3) items:
/// bucket 0 holds `0x44` then `0x48`, bucket 2 holds `0x4a`; each item's value one of two arrays.
fn life_form_map(e: &mut Engine, at: u32, entries: u32) {
    let vt = e.mem.alloc(0xc);
    e.mem.set_u32(vt + 4, L_HASH_KEY);
    e.mem.set_u32(vt + 8, MAP_EQUAL);
    let table = e.mem.alloc(0x10);
    let first = life_reference_array(e);
    let second = life_reference_array(e);
    let items = [(0u32, 0x44u32, first), (0, 0x48, second), (2, 0x4a, first)];
    let mut tails = [0u32; 4];
    for &(bucket, key, value) in items.iter().take(entries as usize) {
        let item = e.mem.alloc(0xc);
        e.mem.set_u32(item + 4, key);
        e.mem.set_u32(item + 8, value);
        if tails[bucket as usize] == 0 {
            e.mem.set_u32(table + 4 * bucket, item);
        } else {
            e.mem.set_u32(tails[bucket as usize], item);
        }
        tails[bucket as usize] = item;
    }
    e.mem.set_u32(at, vt);
    e.mem.set_u32(at + 4, 4);
    e.mem.set_u32(at + 8, table);
}

#[test]
fn clear_all_obstacles() {
    Diff::new(entry!(
        0x006c_09f0,
        obstacle_manager_life::clear_all_obstacles(Ptr)
    ))
    .common()
    .goes_by_address(OBSTACLE_BY_ADDRESS)
    .plain(0x006c_09f0)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, case| {
        stand_ins(e);
        life_stubs(e);
        e.mem.set_u32(OP_CONTAINS, case.word(1));
        let m = life_manager(e, case.word(2), 3);
        life_form_map(e, m + 0x1c, case.word(0));
        if case.word(3) != 0 {
            let root = e.mem.alloc(0x20);
            e.mem.set_u32(m + 0x19c, root);
        }
        vec![m]
    })
    .run()
    .assert_same();
}

#[test]
fn add_obstacle_for_reference() {
    Diff::new(entry!(
        0x006c_0c30,
        obstacle_ops::add_obstacle_for_reference(Ptr, u32)
    ))
    .common()
    .goes_by_address(OBSTACLE_BY_ADDRESS)
    .plain(0x006c_0c30)
    .inputs(&[Input::Of(&[0, 1, 0x100]), Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        life_stubs(e);
        e.mem.set_u32(0x011d_73e8, case.word(0));
        e.mem.set_u32(OP_CONTAINS, case.word(1));
        vec![life_manager(e, 0, 3), ops_reference(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn remove_obstacle_for_reference() {
    Diff::new(entry!(
        0x006c_0c80,
        obstacle_ops::remove_obstacle_for_reference(Ptr, u32)
    ))
    .common()
    .goes_by_address(OBSTACLE_BY_ADDRESS)
    .plain(0x006c_0c80)
    .inputs(&[
        Input::Of(&[0, 1, 0x100]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Flag,
    ])
    .setup(|e, case| {
        stand_ins(e);
        life_stubs(e);
        e.mem.set_u32(0x011d_73e8, case.word(0));
        e.mem.set_u32(OP_CONTAINS, case.word(1));
        e.mem.set_u32(OP_MAP, case.word(2));
        ops_prepared_array(e, 1);
        vec![life_manager(e, 0, 3), ops_reference(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn door_closed() {
    Diff::new(entry!(0x006c_0f10, obstacle_ops::door_closed(Ptr, u32)))
        .common()
        .goes_by_address(OBSTACLE_BY_ADDRESS)
        .plain(0x006c_0f10)
        .inputs(&[
            Input::Of(&[0, 0x1c]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            life_stubs(e);
            e.mem.set_u32(OP_FORM_TYPE, case.word(0));
            e.mem.set_u32(OP_SLIDING, case.word(1));
            e.mem.set_u32(OP_CONTAINS, case.word(2));
            e.mem.set_u32(OP_MAP, case.word(3));
            ops_prepared_array(e, 1);
            vec![life_manager(e, 0, 3), ops_reference(e)]
        })
        .run()
        .assert_same();
}

#[test]
fn obstacle_lost_3d() {
    Diff::new(entry!(
        0x006c_1cb0,
        obstacle_ops::obstacle_lost_3d(Ptr, u32)
    ))
    .common()
    .goes_by_address(OBSTACLE_BY_ADDRESS)
    .plain(0x006c_1cb0)
    .inputs(&[Input::Flag, Input::Flag, Input::Of(&[0, 2]), Input::Flag])
    .setup(|e, case| {
        stand_ins(e);
        life_stubs(e);
        e.mem.set_u32(L_RB_HIT, case.word(0));
        let form = if case.word(1) != 0 {
            ops_reference(e)
        } else {
            0
        };
        e.mem.set_u32(L_FORM, form);
        e.mem.set_u32(OP_CONTAINS, case.word(2));
        e.mem.set_u32(OP_MAP, case.word(3));
        life_lost_obstacle(e);
        vec![life_manager(e, 0, 3), MAP_KEY]
    })
    .run()
    .assert_same();
}

// ---- pathfinding-006 group Q: NavMeshObstacleManager queue steps ----

/// The case's cells the queue-step stubs read: the pops made so far, the queue's count, the
/// obstacle list's contains answer, the rigid body's slot `0x94` answer, whether the node the fill
/// walks has a collision object (with a rigid body of motion type 2) and the Havok object of a
/// popped map key.
const QS_POPPED: u32 = 0x0300_2e80;
const QS_COUNT: u32 = 0x0300_2e84;
const QS_CONTAINS: u32 = 0x0300_2e88;
const QS_SLOT_94: u32 = 0x0300_2e8c;
const QS_FILL: u32 = 0x0300_2e90;
const QS_HAVOK: u32 = 0x0300_2e94;
/// The refresh delay in seconds (the float of the setting at `011d71b0`) and the clock's
/// milliseconds (`+0x14` of the clock at `011f6394`), where the exe reads them.
const QS_SECONDS: u32 = 0x011d_71b4;
const QS_CLOCK: u32 = 0x011f_63a8;
/// The rigid body of the node's collision object ([`qs_node_tree_stubs`]).
const QS_RIGID_BODY: u32 = 0x0300_2ea0;

/// Virtual function stand-ins: a reference's 3D node (its word at +0x10), a rigid body's slot
/// `0x94`, a queue's count and a node's children (none).
const QS_VT_NODE: u32 = 0x00ff_2400;
const QS_VT_94: u32 = 0x00ff_2404;
const QS_VT_COUNT: u32 = 0x00ff_2408;
const QS_VT_CHILDREN: u32 = 0x00ff_240c;

/// What the pops give, in turn: a key the maps hold when they hit, one they never hold, the key
/// that collides with the first (always held).
const QS_POPS: [u32; 3] = [MAP_KEY, 0x41, MAP_COLLIDING_KEY];

/// Rigid-body positions as float bits (each obstacle's `Center` is the origin): none, exactly `5`
/// away (not moved: `25.0 <` fails), just over `5`, `6` back, and a NaN (not moved).
const QS_POSITIONS: [[u32; 3]; 5] = [
    [0, 0, 0],
    [0x40a0_0000, 0, 0],
    [0x4040_0000, 0x4080_0000, 0x3c23_d70a],
    [0xc0c0_0000, 0, 0],
    [0x7fc0_0000, 0, 0],
];

/// Stands in for the queue steps' own callees, after the obstacle-manager or obstacle-ops stubs and
/// with the obstacle build's ([`build_stand_ins`]):
/// each logs its words; the list removal really unlinks (the door walk starts again at the head),
/// the pops and queries read the case's cells; an obstacle array is made with room for eight and a
/// [`vtable`] (`006c6160`), and its next slot taken as the exe takes it
/// ([`array_add_slot_stand_in`]); an add (`007cb2e0`) takes that slot, constructs it (`00726bf0`)
/// and stores the item, as the exe's does. The arrays' clears, and the Havok object and navmesh
/// count reads (`00620b80`), are the exe's own.
fn queue_step_stubs(e: &mut Engine) {
    build_stand_ins(e);
    e.map(0x0106_c000, 0x1000);
    e.map(0x011d_7000, 0x1000);
    e.mem.set_f32(0x0106_c39c, 25.0);
    e.mem.set_u64(0x0101_7b70, 1000.0f64.to_bits());
    e.register(0x005e_04c0, |e, a| {
        log(e, 0x005e_04c0, a[0]);
        let data = e.mem.alloc(0x20);
        e.mem.set_u32(a[0] + 4, data);
        e.mem.set_u32(a[0] + 8, 0);
        e.mem.set_u32(a[0] + 0xc, 8);
        ret(a[0])
    });
    e.register(0x005e_04f0, |e, a| {
        log(e, 0x005e_04f0, a[0]);
        ret(0)
    });
    e.register(0x0090_5330, |e, a| {
        log(e, 0x0090_5330, a[0]);
        let value = e.mem.u32(a[1]);
        log(e, 0x0090_5330 + 1, value);
        qs_list_remove(e, a[0], value);
        ret(0)
    });
    e.register(0x0047_0470, |e, a| {
        log(e, 0x0047_0470, a[0]);
        ret(0)
    });
    e.register(0x0069_4500, |e, a| {
        log(e, 0x0069_4500, a[0]);
        log(e, 0x0069_4500 + 1, a[1]);
        ret(1)
    });
    e.register(0x006c_6030, |e, a| {
        log(e, 0x006c_6030, a[0]);
        let n = e.mem.u32(QS_POPPED);
        e.mem.set_u32(QS_POPPED, n + 1);
        e.mem.set_u32(a[1], QS_POPS[n as usize % QS_POPS.len()]);
        ret(1)
    });
    e.register(0x006c_6400, |e, a| {
        log(e, 0x006c_6400, a[0]);
        log(e, 0x006c_6400 + 1, e.mem.u32(a[1]));
        ret(e.mem.u32(QS_CONTAINS))
    });
    e.register(0x0063_1540, |e, a| {
        log(e, 0x0063_1540, a[0]);
        log(e, 0x0063_1540 + 1, e.mem.u32(a[1]));
        ret(0)
    });
    e.register(0x006c_6920, |e, a| {
        log(e, 0x006c_6920, a[0]);
        log(e, 0x006c_6920 + 1, a[1]);
        log(e, 0x006c_6920 + 2, a[2]);
        ret(0)
    });
    e.register(0x006c_6160, |e, a| {
        log(e, 0x006c_6160, a[0]);
        let vt = vtable(e);
        let data = e.mem.alloc(0x20);
        e.mem.set_u32(a[0], vt);
        e.mem.set_u32(a[0] + 4, data);
        e.mem.set_u32(a[0] + 8, 0);
        e.mem.set_u32(a[0] + 0xc, 8);
        ret(a[0])
    });
    array_add_slot_stand_in(e);
    e.register(0x007c_b2e0, |e, a| {
        log(e, 0x007c_b2e0, a[0]);
        let value = e.mem.u32(a[1]);
        log(e, 0x007c_b2e0 + 1, value);
        let index = e.call(0x0076_1540, &args![a[0]]).u32();
        let slot = e.mem.u32(a[0] + 4) + 4 * index;
        e.call(0x0072_6bf0, &args![a[0], slot, 1u32]);
        let buffer = e.mem.u32(a[0] + 4);
        e.mem.set_u32(buffer + 4 * index, value);
        ret(index)
    });
    e.register(0x004b_4ec0, |e, a| {
        log(e, 0x004b_4ec0, a[0]);
        ret(a[0])
    });
    e.register(0x0045_8620, |e, a| {
        log(e, 0x0045_8620, a[0]);
        log(e, 0x0045_8620 + 1, a[1]);
        for word in 0..3 {
            let value = e.mem.u32(a[1] + 4 * word);
            e.mem.set_u32(a[0] + 4 * word, value);
        }
        ret(a[0])
    });
    e.register(QS_VT_NODE, |e, a| ret(e.mem.u32(a[0] + 0x10)));
    e.register(QS_VT_94, |e, _| ret(e.mem.u32(QS_SLOT_94)));
    e.register(QS_VT_COUNT, |e, _| ret(e.mem.u32(QS_COUNT)));
    e.register(QS_VT_CHILDREN, |_, _| ret(0));
}

/// `BSSimpleList::Remove` of the first node holding `value`: the head takes the next node's item
/// and link, or empties; a later node is unlinked.
fn qs_list_remove(e: &mut Engine, head: u32, value: u32) {
    let mut previous = 0;
    let mut node = head;
    while node != 0 && e.mem.u32(node) != value {
        previous = node;
        node = e.mem.u32(node + 4);
    }
    if node == 0 {
        return;
    }
    let next = e.mem.u32(node + 4);
    if previous != 0 {
        e.mem.set_u32(previous + 4, next);
    } else if next != 0 {
        let item = e.mem.u32(next);
        let after = e.mem.u32(next + 4);
        e.mem.set_u32(head, item);
        e.mem.set_u32(head + 4, after);
    } else {
        e.mem.set_u32(head, 0);
    }
}

/// A `BSSimpleList` at `head` holding `items`: the head node inline, the others fresh; both words
/// of the head zero for none.
fn qs_list(e: &mut Engine, head: u32, items: &[u32]) {
    let mut node = head;
    for (i, item) in items.iter().enumerate() {
        e.mem.set_u32(node, *item);
        let next = if i + 1 < items.len() {
            e.mem.alloc(8)
        } else {
            0
        };
        e.mem.set_u32(node + 4, next);
        node = next;
    }
}

/// An object whose vtable's `slot` (a byte offset) is `function`.
fn qs_object(e: &mut Engine, slot: u32, function: u32) -> u32 {
    let vt = e.mem.alloc(slot + 4);
    e.mem.set_u32(vt + slot, function);
    let object = e.mem.alloc(0x20);
    e.mem.set_u32(object, vt);
    object
}

/// A reference with form id `form_id` whose 3D node (virtual slot `0x1d0`) is `node`.
fn qs_reference(e: &mut Engine, form_id: u32, node: u32) -> u32 {
    let reference = qs_object(e, 0x1d0, QS_VT_NODE);
    e.mem.set_u32(reference + 0x0c, form_id);
    e.mem.set_u32(reference + 0x10, node);
    reference
}

/// The manager's lock-free queue at `queue` reporting [`QS_COUNT`] entries (virtual slot `0x10`).
fn qs_queue(e: &mut Engine, queue: u32) {
    let vt = e.mem.alloc(0x14);
    e.mem.set_u32(vt + 0x10, QS_VT_COUNT);
    e.mem.set_u32(queue, vt);
}

/// The callees of the real fill's node-tree build (`006c2210`) and obstacle add (`006c61b0`): the
/// node's collision object ([`QS_FILL`]), its rigid body (no Havok object, so `006c2650` stops
/// early) and motion type 2, the free slot (the size, then one more) and the slot's preparation.
/// All logged.
fn qs_node_tree_stubs(e: &mut Engine) {
    let rigid_body = e.mem.alloc(0x10);
    e.mem.set_u32(QS_RIGID_BODY, rigid_body);
    e.register(0x0043_b610, |e, a| {
        log(e, 0x0043_b610, a[0]);
        ret(if e.mem.u32(QS_FILL) != 0 { 0x6000 } else { 0 })
    });
    e.register(0x006f_a820, |e, a| {
        log(e, 0x006f_a820, a[0]);
        ret(e.mem.u32(QS_RIGID_BODY))
    });
    e.register(0x0043_b4f0, |e, a| {
        log(e, 0x0043_b4f0, a[0]);
        ret(0x7000)
    });
    e.register(0x0043_b4d0, |e, a| {
        log(e, 0x0043_b4d0, a[0]);
        ret(2)
    });
    e.register(0x0069_aee0, |e, a| {
        log(e, 0x0069_aee0, a[0]);
        let vt = vtable(e);
        e.mem.set_u32(a[0], vt);
        for word in 1..4 {
            e.mem.set_u32(a[0] + 4 * word, 0);
        }
        ret(a[0])
    });
    e.register(0x0082_2780, |e, a| {
        log(e, 0x0082_2780, a[1]);
        ret(0)
    });
}

/// A rigid body whose Havok object (`00620b80`, the word at +8) is an `hkVector4` at `position`.
fn qs_rigid_body(e: &mut Engine, position: [u32; 3]) -> u32 {
    let vector = e.mem.alloc(0x10);
    point_at(e, vector, position);
    let rigid_body = e.mem.alloc(0x10);
    e.mem.set_u32(rigid_body + 8, vector);
    rigid_body
}

#[test]
fn add_queued_references() {
    Diff::new(entry!(
        0x006c_45e0,
        pathing::obstacle_queues::add_queued_references(Ptr)
    ))
    .common()
    .goes_by_address(OBSTACLE_BY_ADDRESS)
    .plain(0x006c_45e0)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        obstacle_ops_stubs(e);
        queue_step_stubs(e);
        // The form-id map holds the first reference's id or not; the 3D node's tree fills the
        // scratch obstacle or not; the rigid body answers slot 0x94 or not.
        e.mem.set_u32(OP_MAP, case.word(0));
        let manager = ops_manager(e, 0);
        ops_prepared_array(e, 1);
        let node = if case.word(1) != 0 {
            ops_node(e, false)
        } else {
            0
        };
        let rigid = qs_object(e, 0x94, QS_VT_94);
        e.mem
            .set_u32(OP_COLLISION, if case.word(2) != 0 { 0x6000 } else { 0 });
        e.mem.set_u32(OP_RIGID, rigid);
        e.mem.set_u32(OP_MOTION, 2);
        e.mem.set_u32(QS_SLOT_94, case.word(3));
        let references = [qs_reference(e, MAP_KEY, node), qs_reference(e, 0x41, node)];
        qs_list(e, manager + 0x2c, &references[..case.word(4) as usize]);
        vec![manager]
    })
    .run()
    .assert_same();
}

#[test]
fn remove_queued_references() {
    Diff::new(entry!(
        0x006c_47e0,
        pathing::obstacle_queues::remove_queued_references(Ptr)
    ))
    .common()
    .goes_by_address(OBSTACLE_BY_ADDRESS)
    .plain(0x006c_47e0)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        stand_ins(e);
        obstacle_manager_stubs(e);
        queue_step_stubs(e);
        e.mem.set_u32(OM_CELL_MAP, case.word(0));
        let manager = obstacle_manager(e, 0);
        reference_obstacle_array(e, OM_CELL_PREPARED, [(1, 1), (0, 2)]);
        qs_list(e, manager + 0x34, &[MAP_KEY, 0x41][..case.word(1) as usize]);
        vec![manager]
    })
    .run()
    .assert_same();
}

#[test]
fn enable_queued_navmeshes() {
    Diff::new(entry!(
        0x006c_4900,
        pathing::obstacle_queues::enable_queued_navmeshes(Ptr) -> bool
    ))
    .common()
    .goes_by_address(OBSTACLE_BY_ADDRESS)
    .plain(0x006c_4900)
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, case| {
        stand_ins(e);
        queue_step_stubs(e);
        let manager = e.mem.alloc(0x1a4);
        qs_list(
            e,
            manager + 0x180,
            &[0x1001, 0x1002, 0x1003][..case.word(0) as usize],
        );
        vec![manager]
    })
    .run()
    .assert_same();
}

#[test]
fn disable_queued_navmeshes() {
    Diff::new(entry!(
        0x006c_4970,
        pathing::obstacle_queues::disable_queued_navmeshes(Ptr) -> bool
    ))
    .common()
    .goes_by_address(OBSTACLE_BY_ADDRESS)
    .plain(0x006c_4970)
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, case| {
        stand_ins(e);
        queue_step_stubs(e);
        let manager = e.mem.alloc(0x1a4);
        qs_list(
            e,
            manager + 0x188,
            &[0x1001, 0x1002, 0x1003][..case.word(0) as usize],
        );
        vec![manager]
    })
    .run()
    .assert_same();
}

#[test]
fn drain_obstacles_to_add() {
    Diff::new(entry!(
        0x006c_49e0,
        pathing::obstacle_queues::drain_obstacles_to_add(Ptr)
    ))
    .common()
    .goes_by_address(OBSTACLE_BY_ADDRESS)
    .plain(0x006c_49e0)
    .inputs(&[
        Input::Of(&[0, 1, 3]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        obstacle_manager_stubs(e);
        queue_step_stubs(e);
        e.mem.set_u32(QS_COUNT, case.word(0));
        e.mem.set_u32(QS_CONTAINS, case.word(2));
        let manager = obstacle_manager(e, 0);
        map_stand_in(e, manager + 0xe0, MAP_HASH_OM, case.word(1) != 0);
        qs_queue(e, manager + 0x60);
        let obstacle = obstacle_data_block(e, 0, 1, 1);
        e.mem.set_u32(OM_CELL_PREPARED, obstacle);
        vec![manager]
    })
    .run()
    .assert_same();
}

#[test]
fn drain_obstacles_to_remove() {
    Diff::new(entry!(
        0x006c_4ad0,
        pathing::obstacle_queues::drain_obstacles_to_remove(Ptr)
    ))
    .common()
    .goes_by_address(OBSTACLE_BY_ADDRESS)
    .plain(0x006c_4ad0)
    .inputs(&[
        Input::Of(&[0, 1, 3]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        obstacle_manager_stubs(e);
        queue_step_stubs(e);
        e.mem.set_u32(QS_COUNT, case.word(0));
        e.mem.set_u32(OM_CELL_OVERLAP, case.word(3));
        let manager = obstacle_manager(e, 0);
        map_stand_in(e, manager + 0xe0, MAP_HASH_OM, case.word(1) != 0);
        qs_queue(e, manager + 0xa0);
        let vector = e.mem.alloc(0x10);
        point_at(e, vector, QS_POSITIONS[case.word(2) as usize]);
        e.mem.set_u32(QS_HAVOK, vector);
        // The popped rigid bodies are the maps' keys, not objects: their Havok object is the case's.
        e.register(0x0062_0b80, |e, a| {
            log(e, 0x0062_0b80, a[0]);
            match a[0] {
                MAP_KEY | MAP_COLLIDING_KEY => ret(e.mem.u32(QS_HAVOK)),
                object => ret(e.mem.u32(object + 8)),
            }
        });
        let obstacle = obstacle_data_block(e, 0, 1, 1);
        e.mem.set_u32(OM_CELL_PREPARED, obstacle);
        vec![manager]
    })
    .run()
    .assert_same();
}

#[test]
fn reregister_all() {
    Diff::new(entry!(
        0x006c_4c30,
        pathing::obstacle_queues::reregister_all(Ptr)
    ))
    .common()
    .goes_by_address(OBSTACLE_BY_ADDRESS)
    .plain(0x006c_4c30)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        stand_ins(e);
        obstacle_manager_stubs(e);
        queue_step_stubs(e);
        // A hit puts a second item in the bucket's chain; each item holds the prepared array.
        e.mem.set_u32(OM_CELL_MAP, case.word(0));
        e.mem.set_u32(OM_CELL_OVERLAP, case.word(2));
        let manager = obstacle_manager(e, 0);
        e.mem.set_u32(manager + 0x1c + 4, 4);
        reference_obstacle_array(e, OM_CELL_PREPARED, [(1, 1), (case.word(1) as u8, 0)]);
        map_hash(e, manager + 0x1c, MAP_KEY, OM_CELL_PREPARED);
        vec![manager]
    })
    .run()
    .assert_same();
}

#[test]
fn reregister_moved() {
    // The delays: 500 ms; 1.499 s, 1499 ms on the main thread's 24-bit FMUL and 1498 on the
    // other threads' (the first obstacle waited 1498); a NaN, a negative and a huge one (the
    // integer indefinite, low word 0); 5e6 s, whose milliseconds pass 2^32.
    const SECONDS: [u32; 6] = [
        0x3f00_0000,
        0x3fbf_df3b,
        0x7fc0_0000,
        0xbf80_0000,
        0x6000_0000,
        0x4a98_9680,
    ];
    // The second obstacle's last update: 1499 or 500 ms ago, 1 ms ahead of the clock (the
    // difference wraps) or at 0.
    const LAST: [u32; 4] = [10_000 - 1499, 10_000 - 500, 10_001, 0];
    Diff::new(entry!(
        0x006c_4d30,
        pathing::obstacle_queues::reregister_moved(Ptr)
    ))
    .common()
    .goes_by_address(OBSTACLE_BY_ADDRESS)
    .plain(0x006c_4d30)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2, 3, 4]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        obstacle_manager_stubs(e);
        queue_step_stubs(e);
        e.register(0x004a_4460, |e, a| {
            log(e, 0x004a_4460, a[0]);
            ret(u32::from(e.mem.u32(a[0]) == 0 && e.mem.u32(a[0] + 4) == 0))
        });
        e.mem.set_u32(QS_SECONDS, SECONDS[case.word(0) as usize]);
        e.mem.set_u32(QS_CLOCK, 10_000);
        e.mem.set_u32(OM_CELL_OVERLAP, 1);
        let manager = obstacle_manager(e, 0);
        let moved = [0x40c0_0000, 0, 0];
        let obstacles: Vec<u32> = [
            (moved, 10_000 - 1498),
            (moved, LAST[case.word(1) as usize]),
            (QS_POSITIONS[case.word(2) as usize], 0),
        ]
        .into_iter()
        .zip(0..)
        .map(|((position, last), i)| {
            let obstacle = obstacle_data_block(e, i, 1, 1);
            let rigid_body = qs_rigid_body(e, position);
            e.mem.set_u32(obstacle + 0x0c, rigid_body);
            e.mem.set_u32(obstacle + 0x70, last);
            obstacle
        })
        .collect();
        qs_list(e, manager + 0x3c, &obstacles);
        vec![manager]
    })
    .run()
    .assert_same();
}

#[test]
fn open_queued_doors() {
    Diff::new(entry!(
        0x006c_4fb0,
        pathing::obstacle_queues::open_queued_doors(Ptr) -> bool
    ))
    .common()
    .goes_by_address(OBSTACLE_BY_ADDRESS)
    .plain(0x006c_4fb0)
    .inputs(&[
        Input::Of(&[0, 1, 3]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        obstacle_manager_stubs(e);
        queue_step_stubs(e);
        let manager = obstacle_manager(e, 0);
        map_stand_in(e, manager + 0x110, MAP_HASH_OM, case.word(1) != 0);
        map_stand_in(e, manager + 0x100, MAP_HASH_OM, false);
        reference_obstacle_array(e, OM_CELL_PREPARED, [(1, case.word(2)), (0, 1)]);
        qs_list(
            e,
            manager + 0xf8,
            &[MAP_KEY, 0x41, MAP_COLLIDING_KEY][..case.word(0) as usize],
        );
        vec![manager]
    })
    .run()
    .assert_same();
}

#[test]
fn close_queued_doors() {
    Diff::new(entry!(
        0x006c_5190,
        pathing::obstacle_queues::close_queued_doors(Ptr) -> bool
    ))
    .common()
    .goes_by_address(OBSTACLE_BY_ADDRESS)
    .plain(0x006c_5190)
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        obstacle_manager_stubs(e);
        queue_step_stubs(e);
        // Bit 0 gives the first reference a 3D node, bit 1 the second; the real fill builds an
        // obstacle from the node's collision object or finds none; the overlap query finds 0 to 2
        // navmeshes.
        e.mem.set_u32(QS_FILL, case.word(2));
        qs_node_tree_stubs(e);
        e.mem.set_u32(OM_CELL_OVERLAP, case.word(3));
        let manager = obstacle_manager(e, 0);
        map_stand_in(e, manager + 0x100, MAP_HASH_OM, true);
        map_stand_in(e, manager + 0x110, MAP_HASH_OM, false);
        let nodes = case.word(1);
        let node = qs_object(e, 0x0c, QS_VT_CHILDREN);
        let first = qs_reference(e, MAP_KEY, if nodes & 1 != 0 { node } else { 0 });
        let second = qs_reference(e, 0x41, if nodes & 2 != 0 { node } else { 0 });
        qs_list(e, manager + 0xf0, &[first, second][..case.word(0) as usize]);
        vec![manager]
    })
    .run()
    .assert_same();
}

// ---- pathfinding-006 group P: the obstacle manager's update round and portal reconnection ----

/// The manager the round's stand-ins work on.
const ROUND_MANAGER: u32 = 0x0300_2f80;
/// The `NavMeshInfo`s the matching-edge stand-in answers, by the record's word (bits 1 and 2).
const ROUND_INFOS: u32 = 0x0300_2f90;
/// Whether navmesh drawing is on.
const ROUND_RENDER: u32 = 0x0300_2f88;
/// An obstacle task's vtable functions: slot 0 (the deleting destructor) and slot 2 (the start).
const TASK_DELETE: u32 = 0x00ff_4000;
const TASK_START: u32 = 0x00ff_4008;
/// The path manager's owner (holding its impl) and its guard bit.
const PATH_MANAGER_OWNER: u32 = 0x011c_5290;
const PATH_MANAGER_GUARD: u32 = 0x011c_5298;
/// The settings' value bytes: obstacles on, tasks handed to the tasklet group.
const OBSTACLES_ON: u32 = 0x011d_73e8;
const TASKLETS_ON: u32 = 0x011d_71a4;
/// The extra-data holders the portal reconnection reaches, stood in for.
const ROUND_HOLDERS: [u32; 3] = [0x0042_fb00, 0x0042_f4c0, 0x0042_fa40];

/// The pages and data the round reads: the swap time (0.75), the portal distance (2500.0), the
/// frame time (0.25 s), the settings and a made path manager whose impl is in `state`.
fn round_globals(e: &mut Engine, state: u32, obstacles: u32, tasklets: u32) {
    e.map(0x0106_c000, 0x1000);
    e.map(0x011d_7000, 0x1000);
    e.map(0x011c_5000, 0x1000);
    e.mem.set_u32(0x0106_c398, 0x3f40_0000);
    e.mem.set_u32(0x0106_c3a0, 0x451c_4000);
    e.mem.set_u32(0x011f_6394 + 0xc, 0x3e80_0000);
    e.mem.set_u8(OBSTACLES_ON, obstacles as u8);
    e.mem.set_u8(TASKLETS_ON, tasklets as u8);
    e.mem.set_u32(PATH_MANAGER_GUARD, 1);
    let block = impl_block(e, state);
    e.mem.set_u32(PATH_MANAGER_OWNER, block);
}

/// A 12-byte portal record's `(word, triangle, edge)`.
type PortalRecord = (u32, u16, u32);

/// `records` as an array of 12-byte records at `at`.
fn record_array_at(e: &mut Engine, at: u32, records: &[PortalRecord]) {
    let data = e.mem.alloc(0xc * records.len().max(1) as u32);
    for (i, (word, triangle, edge)) in (0..).zip(records) {
        e.mem.set_u32(data + 0xc * i, *word);
        e.mem.set_u16(data + 0xc * i + 4, *triangle);
        e.mem.set_u32(data + 0xc * i + 8, *edge);
    }
    let vt = vtable(e);
    e.mem.set_u32(at, vt);
    e.mem.set_u32(at + 4, data);
    e.mem.set_u32(at + 8, records.len() as u32);
    e.mem.set_u32(at + 0xc, records.len() as u32);
}

/// An obstacle task: its vtable, `pInfo`, the source and new navmeshes, the portal records of
/// `PortalSwaps` and of its second array, and what its finish answers (at +0x58).
fn obstacle_task(
    e: &mut Engine,
    meshes: (u32, u32, u32),
    swaps: &[PortalRecord],
    seconds: &[PortalRecord],
    finish: u32,
) -> u32 {
    let (info, source, new_mesh) = meshes;
    let t = e.mem.alloc(0x60);
    let vt = e.mem.alloc(0x10);
    e.mem.set_u32(vt, TASK_DELETE);
    e.mem.set_u32(vt + 8, TASK_START);
    e.mem.set_u32(t, vt);
    e.mem.set_u32(t + 0x18, info);
    e.mem.set_u32(t + 0x1c, source);
    e.mem.set_u32(t + 0x20, new_mesh);
    record_array_at(e, t + 0x34, swaps);
    record_array_at(e, t + 0x44, seconds);
    e.mem.set_u32(t + 0x58, finish);
    t
}

/// `tasks` in the task array at `at` (room for eight).
fn task_array_at(e: &mut Engine, at: u32, tasks: &[u32]) {
    let data = e.mem.alloc(0x20);
    for (i, t) in (0..).zip(tasks) {
        e.mem.set_u32(data + 4 * i, *t);
    }
    let vt = vtable(e);
    e.mem.set_u32(at, vt);
    e.mem.set_u32(at + 4, data);
    e.mem.set_u32(at + 8, tasks.len() as u32);
    e.mem.set_u32(at + 0xc, 8);
}

/// `tasks` in the `CurrentNavMeshTaskMap` at `at`: four buckets, task `k` under key `0x100 + k`
/// in bucket `k % 3` (bucket 0 chains two when there are four).
fn task_map_at(e: &mut Engine, at: u32, tasks: &[u32]) {
    let buckets = e.mem.alloc(0x10);
    for (k, t) in (0..).zip(tasks) {
        let bucket = buckets + 4 * (k % 3);
        let item = e.mem.alloc(0xc);
        let head = e.mem.u32(bucket);
        e.mem.set_u32(item, head);
        e.mem.set_u32(item + 4, 0x100 + k);
        e.mem.set_u32(item + 8, *t);
        e.mem.set_u32(bucket, item);
    }
    e.mem.set_u32(at + 4, 4);
    e.mem.set_u32(at + 8, buckets);
    e.mem.set_u32(at + 0xc, tasks.len() as u32);
}

/// A manager ([`manager`]) with its processed and background tasks and the tasks of its map.
fn round_manager(e: &mut Engine, processed: &[u32], background: &[u32], queued: &[u32]) -> u32 {
    let m = manager(e, 0);
    task_array_at(e, m + 0x14c, processed);
    task_array_at(e, m + 0x13c, background);
    task_map_at(e, m + 0x12c, queued);
    qs_queue(e, m + 0x60);
    qs_queue(e, m + 0xa0);
    e.mem.set_u32(ROUND_MANAGER, m);
    m
}

/// The callees the real queue steps reach on the round's manager, whose queues and lists are
/// empty ([`round_manager`]): the reference array's constructor (empty) and destructor, the list
/// clear and the lock-free queues' count ([`QS_COUNT`]), each logged.
fn round_queue_step_stubs(e: &mut Engine) {
    e.register(0x005e_04c0, |e, a| {
        log(e, 0x005e_04c0, a[0]);
        for word in 0..4 {
            e.mem.set_u32(a[0] + 4 * word, 0);
        }
        ret(a[0])
    });
    e.register(0x005e_04f0, |e, a| {
        log(e, 0x005e_04f0, a[0]);
        ret(0)
    });
    e.register(0x0047_0470, |e, a| {
        log(e, 0x0047_0470, a[0]);
        ret(0)
    });
    e.register(QS_VT_COUNT, |e, _| ret(e.mem.u32(QS_COUNT)));
}

/// The round's callees as logged stand-ins: the critical section ([`lock_stubs`]), the other
/// families' functions ([`cross_family_stubs`]), `Sleep(0)`
/// (which hands the background tasks over as processed), the path manager's wait (which makes it
/// ready), the navmesh display, the array add (a real append), a task's finish (its +0x58), its
/// destructor and start, the map's `GetNext` and clear, the tasklet hand-over, the elements'
/// destroy and the queue steps of the other group.
fn round_stubs(e: &mut Engine) {
    lock_stubs(e);
    cross_family_stubs(e);
    e.register(0x0040_fca0, |e, a| {
        log(e, 0x0040_fca0, a[0]);
        let m = e.mem.u32(ROUND_MANAGER);
        let size = e.mem.u32(m + 0x13c + 8);
        let source = e.mem.u32(m + 0x13c + 4);
        let data = e.mem.alloc(0x20);
        for i in 0..size {
            let t = e.mem.u32(source + 4 * i);
            e.mem.set_u32(data + 4 * i, t);
        }
        e.mem.set_u32(m + 0x14c + 4, data);
        e.mem.set_u32(m + 0x14c + 8, size);
        e.mem.set_u32(m + 0x14c + 0xc, 8);
        ret(0)
    });
    e.register(0x006e_bc50, |e, a| {
        log(e, 0x006e_bc50, a[0]);
        let block = e.mem.u32(PATH_MANAGER_OWNER);
        e.mem.set_u32(block + 0x0c24, 2);
        ret(0)
    });
    e.register(0x0055_2ba0, |_, _| ret(0x7300));
    e.register(0x0055_2bb0, |e, a| {
        log(e, 0x0055_2bb0, a[0]);
        ret(e.mem.u32(ROUND_RENDER))
    });
    e.register(0x006a_5ca0, |e, a| {
        log(e, 0x006a_5ca0, a[0]);
        ret(0)
    });
    e.register(0x007c_b2e0, |e, a| {
        let value = e.mem.u32(a[1]);
        log(e, 0x007c_b2e0, a[0]);
        log(e, 0x007c_b2e0 + 1, value);
        let size = e.mem.u32(a[0] + 8);
        let mut data = e.mem.u32(a[0] + 4);
        if data == 0 {
            data = e.mem.alloc(0x20);
            e.mem.set_u32(a[0] + 4, data);
            e.mem.set_u32(a[0] + 0xc, 8);
        }
        e.mem.set_u32(data + 4 * size, value);
        e.mem.set_u32(a[0] + 8, size + 1);
        ret(size)
    });
    e.register(0x006c_85e0, |e, a| {
        log(e, 0x006c_85e0, a[0]);
        ret(e.mem.u32(a[0] + 0x58))
    });
    e.register(TASK_DELETE, |e, a| {
        log(e, TASK_DELETE, a[0]);
        log(e, TASK_DELETE + 1, a[1]);
        ret(a[0])
    });
    e.register(TASK_START, |e, a| {
        log(e, TASK_START, a[0]);
        ret(0)
    });
    e.register(0x006b_7f20, |e, a| {
        let item = e.mem.u32(a[1]);
        let key = e.mem.u32(item + 4);
        log(e, 0x006b_7f20, key);
        e.mem.set_u32(a[2], key);
        let value = e.mem.u32(item + 8);
        e.mem.set_u32(a[3], value);
        let mut next = e.mem.u32(item);
        if next == 0 {
            let count = e.mem.u32(a[0] + 4);
            let buckets = e.mem.u32(a[0] + 8);
            for bucket in (key - 0x100) % 3 + 1..count {
                next = e.mem.u32(buckets + 4 * bucket);
                if next != 0 {
                    break;
                }
            }
        }
        e.mem.set_u32(a[1], next);
        ret(0)
    });
    e.register(0x0043_8af0, |e, a| {
        log(e, 0x0043_8af0, a[0]);
        let buckets = e.mem.u32(a[0] + 8);
        for bucket in 0..e.mem.u32(a[0] + 4) {
            e.mem.set_u32(buckets + 4 * bucket, 0);
        }
        e.mem.set_u32(a[0] + 0xc, 0);
        ret(0)
    });
    e.register(0x006c_5ce0, |e, a| {
        log(e, 0x006c_5ce0, a[1]);
        ret(0)
    });
    e.register(0x0072_ba80, |e, a| {
        log(e, 0x0072_ba80, a[1]);
        log(e, 0x0072_ba80 + 1, a[2]);
        ret(0)
    });
    round_queue_step_stubs(e);
}

/// The portal callees as logged stand-ins: the task's new navmesh, the bad-index log, the edge
/// records' default constructors, the extra edge information's add (the record's words logged, the
/// next index answered), the matching edge (a record whose word has bit 0 matches the info its bits
/// 1 and 2 pick from [`ROUND_INFOS`], or itself for 3), an info's formless test (its +8) and the
/// navmesh holders.
fn portal_stubs(e: &mut Engine) {
    e.register(0x0045_8b50, |e, a| ret(e.mem.u32(a[0])));
    e.register(0x005b_5e40, |e, a| {
        log(e, 0x005b_5e40, a[0]);
        ret(0)
    });
    e.register(0x0069_23c0, |e, a| {
        log(e, 0x0069_23c0, a[0]);
        e.mem.set_u32(a[0], u32::MAX);
        ret(a[0])
    });
    e.register(0x0062_40d0, |e, a| {
        log(e, 0x0062_40d0, a[0]);
        for word in 0..3 {
            e.mem.set_u32(a[0] + 4 * word, 0);
        }
        ret(a[0])
    });
    e.register(0x0069_1c10, |e, a| {
        log(e, 0x0069_1c10, e.mem.u32(a[1] + 4));
        log(e, 0x0069_1c10 + 1, u32::from(e.mem.u16(a[1] + 8)));
        let size = e.mem.u32(a[0] + 8);
        e.mem.set_u32(a[0] + 8, size + 1);
        ret(size | 0xabcd_0000)
    });
    e.register(0x0068_f340, |e, a| {
        let word = e.mem.u32(a[1]);
        log(e, 0x0068_f340, word);
        if word & 1 == 0 {
            return ret(0x100);
        }
        let pick = word >> 1 & 3;
        let info = if pick == 3 {
            word
        } else {
            e.mem.u32(ROUND_INFOS + 4 * pick)
        };
        e.mem.set_u32(a[2], info);
        let triangle = e.mem.u16(a[1] + 4);
        e.mem.set_u16(a[2] + 4, triangle);
        let edge = e.mem.u32(a[1] + 8);
        e.mem.set_u32(a[2] + 8, edge);
        ret(1)
    });
    e.register(0x0068_f320, |e, a| {
        log(e, 0x0068_f320, a[0]);
        ret(e.mem.u32(a[0] + 8))
    });
    e.register(0x0046_4ff0, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    e.register(0x0042_fb00, |e, a| {
        e.mem.set_u32(a[0], 0);
        ret(a[0])
    });
    e.register(0x0042_f4c0, |e, a| {
        log(e, 0x0042_f4c0, e.mem.u32(a[1]));
        let held = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], held);
        ret(a[0])
    });
    e.register(0x0042_fa40, |e, a| {
        log(e, 0x0042_fa40, e.mem.u32(a[0]));
        ret(0)
    });
}

/// The other families' functions the round reaches, stood in for ([`cross_family_stubs`]).
const ROUND_CROSS: [u32; 10] = [
    0x0040_4eb0,
    0x0040_4ee0,
    0x0040_8d60,
    0x0084_d030,
    0x0047_d0b0,
    0x0048_3710,
    0x0040_fbf0,
    0x0040_fba0,
    0x0084_54f0,
    0x004b_9ba0,
];

/// The round's calls into other families go by address: to [`cross_family_stubs`], or to the exe's
/// own byte setting (`00408d60`), tasklet group destructor (`00483710`) and map's first item
/// (`004b9ba0`).
fn round_reached(d: Diff) -> Diff {
    d.goes_by_address(&ROUND_CROSS)
}

/// Stands in for the other families' functions the round reaches: the debug scope, the frame
/// clock's float, the path manager's owner, the timer step, the spin lock and the array clear
/// ([`navmeshes_clear_stand_in`]), each logged.
fn cross_family_stubs(e: &mut Engine) {
    e.register(0x0040_4eb0, |e, a| {
        log(e, 0x0040_4eb0, a[4]);
        ret(a[0])
    });
    e.register(0x0040_4ee0, |e, a| {
        log(e, 0x0040_4ee0, a[0]);
        ret(0)
    });
    e.register(0x0084_d030, |e, a| ret_f(f64::from(e.mem.f32(a[0] + 0xc))));
    e.register(0x0047_d0b0, |_, _| ret(PATH_MANAGER_OWNER));
    e.register(0x0040_fbf0, |e, a| {
        log(e, 0x0040_fbf0, a[1]);
        ret(0)
    });
    e.register(0x0040_fba0, |e, a| {
        log(e, 0x0040_fba0, a[0]);
        ret(0)
    });
    navmeshes_clear_stand_in(e);
}

/// Two tasks the counts and the round use: neither has a new navmesh, so the reconnection only
/// looks; the first one's finish answers `finish`.
fn round_tasks(e: &mut Engine, finish: u32) -> [u32; 2] {
    let first = obstacle_task(e, (0x6100, 0, 0), &[], &[], finish);
    let second = obstacle_task(e, (0x6200, 0, 0), &[], &[], 0);
    [first, second]
}

#[test]
fn obstacle_processed_task_count() {
    Diff::new(entry!(
        0x006c_3920,
        obstacle_update::processed_task_count(Ptr) -> u32
    ))
    .common()
    .plain(0x006c_3920)
    .by(round_reached)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 2])])
    .setup(|e, case| {
        stand_ins(e);
        round_globals(e, 0, 1, 0);
        round_stubs(e);
        let tasks = round_tasks(e, 0);
        let processed = &tasks[..case.word(0) as usize];
        let background = &tasks[..case.word(1) as usize];
        vec![round_manager(e, processed, background, &[])]
    })
    .run()
    .assert_same();
}

#[test]
fn obstacle_background_task_count() {
    Diff::new(entry!(
        0x006c_3970,
        obstacle_update::background_task_count(Ptr) -> u32
    ))
    .common()
    .plain(0x006c_3970)
    .by(round_reached)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 2])])
    .setup(|e, case| {
        stand_ins(e);
        round_globals(e, 0, 1, 0);
        round_stubs(e);
        let tasks = round_tasks(e, 0);
        let processed = &tasks[..case.word(1) as usize];
        let background = &tasks[..case.word(0) as usize];
        vec![round_manager(e, processed, background, &[])]
    })
    .run()
    .assert_same();
}

#[test]
fn obstacle_add_processed_task() {
    Diff::new(entry!(
        0x006c_4f70,
        obstacle_update::add_processed_task(Ptr, u32)
    ))
    .common()
    .plain(0x006c_4f70)
    .by(round_reached)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        round_globals(e, 0, 1, 0);
        round_stubs(e);
        let tasks = round_tasks(e, 0);
        let m = round_manager(e, &tasks[..case.word(0) as usize], &[], &[]);
        vec![m, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn obstacle_finish_processed_tasks() {
    Diff::new(entry!(
        0x006c_44d0,
        obstacle_update::finish_processed_tasks(Ptr) -> bool
    ))
    .common()
    .plain(0x006c_44d0)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 2, 4, 7])])
    .setup(|e, case| {
        stand_ins(e);
        round_stubs(e);
        let answers = case.word(1);
        let tasks: Vec<u32> = (0..case.word(0))
            .map(|k| obstacle_task(e, (0x6100 + k, 0, 0), &[], &[], answers >> k & 1))
            .collect();
        vec![round_manager(e, &tasks, &[], &[])]
    })
    .run()
    .assert_same();
}

#[test]
fn obstacle_free_processed_tasks() {
    Diff::new(entry!(
        0x006c_4540,
        obstacle_update::free_processed_tasks(Ptr) -> bool
    ))
    .common()
    .plain(0x006c_4540)
    .by(round_reached)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2, 5]),
        Input::Flag,
    ])
    .setup(|e, case| {
        stand_ins(e);
        round_stubs(e);
        let nulls = case.word(1);
        let tasks: Vec<u32> = (0..case.word(0))
            .map(|k| {
                if nulls >> k & 1 == 1 {
                    0
                } else {
                    obstacle_task(e, (0x6100 + k, 0, 0), &[], &[], 0)
                }
            })
            .collect();
        let m = round_manager(e, &tasks, &tasks, &[]);
        if case.word(2) == 0 {
            e.mem.set_u32(m + 0x13c + 4, 0);
        }
        vec![m]
    })
    .run()
    .assert_same();
}

#[test]
fn obstacle_start_queued_tasks() {
    Diff::new(entry!(
        0x006c_4ec0,
        obstacle_update::start_queued_tasks(Ptr)
    ))
    .common()
    .plain(0x006c_4ec0)
    .by(round_reached)
    .inputs(&[Input::Of(&[0, 1, 2, 4]), Input::Flag, Input::Of(&[0, 1])])
    .setup(|e, case| {
        stand_ins(e);
        round_globals(e, 0, 1, case.word(1));
        round_stubs(e);
        let queued: Vec<u32> = (0..case.word(0))
            .map(|k| obstacle_task(e, (0x6100 + k, 0, 0), &[], &[], 0))
            .collect();
        let background = &queued[..case.word(2).min(case.word(0)) as usize];
        vec![round_manager(e, &[], background, &queued)]
    })
    .run()
    .assert_same();
}

/// Triangles of the portal meshes: `(vertices, links, flags)`, the flags `flags` on every one;
/// the links of the flagged edges index [`PORTAL_EDGE_INFOS`].
fn portal_triangles(flags: u32) -> [([u16; 3], [u16; 3], u32); 4] {
    [
        ([0, 1, 2], [0, 0xffff, 1], flags),
        ([1, 3, 2], [1, 0, 0xffff], flags),
        ([1, 4, 3], [0xffff, 0, 1], flags),
        ([4, 5, 3], [0, 0xffff, 0xffff], flags),
    ]
}

/// The extra edge information of the portal meshes: `(info, triangle)`.
const PORTAL_EDGE_INFOS: [(u32, u16); 2] = [(0x5001, 2), (0x5002, 3)];

/// A portal mesh: [`VERTICES`] moved `shift` along x, [`portal_triangles`] with `flags`.
fn portal_mesh(e: &mut Engine, shift: f32, flags: u32, info: u32) -> u32 {
    let vertices = VERTICES.map(|[x, y, z]| [x + shift, y, z]);
    mesh(
        e,
        &vertices,
        &portal_triangles(flags),
        &PORTAL_EDGE_INFOS,
        info,
    )
}

/// A `NiPointer<NavMesh>` slot holding `mesh`.
fn mesh_slot(e: &mut Engine, mesh: u32) -> u32 {
    let slot = e.mem.alloc(4);
    e.mem.set_u32(slot, mesh);
    slot
}

/// A 12-byte portal record.
fn portal_record(e: &mut Engine, word: u32, triangle: u16, edge: u32) -> u32 {
    let r = e.mem.alloc(0xc);
    e.mem.set_u32(r, word);
    e.mem.set_u16(r + 4, triangle);
    e.mem.set_u32(r + 8, edge);
    r
}

#[test]
fn obstacle_join_portals() {
    Diff::new(entry!(
        0x006c_4390,
        obstacle_portals::join_portals(Ptr, u32, u32, u32, u32) -> bool
    ))
    .common()
    .plain(0x006c_4390)
    .inputs(&[
        Input::Of(&[0, 1, 3]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 2, 3]),
        Input::Of(&[0, 2]),
        Input::Word,
    ])
    .setup(|e, case| {
        stand_ins(e);
        portal_stubs(e);
        let first = portal_mesh(e, 0.0, 0, 0x7001);
        let second = portal_mesh(e, 40.0, 1, 0x7002);
        let first_slot = mesh_slot(e, first);
        let second_slot = mesh_slot(e, second);
        let first_portal = portal_record(e, case.word(4), case.word(0) as u16, case.word(1));
        let second_portal = portal_record(e, 0x7777, case.word(2) as u16, case.word(3));
        vec![
            manager(e, 0),
            first_slot,
            first_portal,
            second_slot,
            second_portal,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn obstacle_link_portal() {
    Diff::new(entry!(
        0x006c_4460,
        obstacle_portals::link_portal(Ptr, u32, u32, u32) -> bool
    ))
    .common()
    .plain(0x006c_4460)
    .inputs(&[Input::Of(&[0, 2, 3]), Input::Of(&[0, 1, 2]), Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        portal_stubs(e);
        let navmesh = portal_mesh(e, 0.0, 4, 0x7001);
        let slot = mesh_slot(e, navmesh);
        let portal = portal_record(e, 0x1234, case.word(0) as u16, case.word(1));
        let other = portal_record(e, case.word(2), 1, 2);
        vec![manager(e, 0), slot, portal, other]
    })
    .run()
    .assert_same();
}

/// The `PortalSwaps` records of the reconnection's three tasks, by scenario: matched pairs, a bad
/// triangle index on either side, several records left at one index after a removal, none.
const PORTAL_SWAPS: [[&[PortalRecord]; 3]; 5] = [
    [&[(0, 0, 0)], &[(0, 0, 0)], &[]],
    [
        &[(0, 1, 1), (0, 9, 0), (0, 0, 0)],
        &[(0, 0, 0), (0, 2, 2)],
        &[(0, 0, 0)],
    ],
    [&[], &[(0, 0, 0)], &[(0, 3, 2)]],
    [
        &[(0, 0, 2), (0, 0, 0), (0, 2, 1)],
        &[(0, 7, 0), (0, 0, 0), (0, 3, 1)],
        &[(0, 3, 1), (0, 1, 0)],
    ],
    [&[(0, 3, 0)], &[], &[(0, 0, 1), (0, 2, 0)]],
];

/// The second-array records of the first task, by scenario: no match, the info of the second task
/// (found among the tasks), the info only its own navmesh holds, an info with no navmesh (the extra
/// edge information then), the record's own info (skipped), a bad partner triangle.
const SECOND_PORTALS: [&[PortalRecord]; 6] = [
    &[],
    &[(1, 0, 0), (1, 1, 2)],
    &[(0, 0, 0), (7, 0, 0), (3, 2, 1)],
    &[(5, 0, 0), (5, 1, 1), (5, 2, 2)],
    &[(1, 9, 0), (3, 0, 1)],
    &[(5, 3, 0), (1, 2, 2), (3, 3, 1)],
];

#[test]
fn obstacle_reconnect_portals() {
    Diff::new(entry!(
        0x006c_3ba0,
        obstacle_portals::reconnect_portals(Ptr) -> bool
    ))
    .common()
    .plain(0x006c_3ba0)
    .goes_by_address(&ROUND_HOLDERS)
    .by(round_reached)
    .inputs(&[
        Input::Of(&[3, 1, 2]),
        Input::Of(&[7, 3, 5, 6]),
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[0x4220_0000, 0, 0x4234_0000, 0x4270_0000]),
        Input::Of(&[0, 7, 0x20, 0x27, 2]),
        Input::Of(&[0, 1, 2, 3, 4, 5]),
        Input::Flag,
    ])
    .max_cases(128)
    .setup(|e, case| {
        stand_ins(e);
        round_globals(e, 0, 1, 0);
        round_stubs(e);
        portal_stubs(e);
        let shift = f32::from_bits(case.word(3));
        let flags = case.word(4);
        let first = portal_mesh(e, 0.0, flags, 0x7001);
        let second = portal_mesh(e, shift, flags, 0x7002);
        let third = portal_mesh(e, -shift, flags & 7, 0x7003);
        let loaded = portal_mesh(e, shift, flags ^ 0x20, 0x7004);
        let infos: Vec<u32> = (0..4).map(|_| e.mem.alloc(0x58)).collect();
        e.mem.set_u32(infos[1] + 0x54, second);
        e.mem.set_u32(infos[2] + 0x54, loaded);
        e.mem.set_u32(infos[2] + 8, case.word(6));
        e.mem.set_u32(ROUND_INFOS, infos[1]);
        e.mem.set_u32(ROUND_INFOS + 4, infos[2]);
        e.mem.set_u32(ROUND_INFOS + 8, infos[3]);
        let present = case.word(1);
        let swaps = PORTAL_SWAPS[case.word(2) as usize];
        let meshes = [first, second, third];
        let tasks: Vec<u32> = (0..case.word(0) as usize)
            .map(|k| {
                let new_mesh = if present >> k & 1 == 1 { meshes[k] } else { 0 };
                let seconds = if k == 0 {
                    SECOND_PORTALS[case.word(5) as usize]
                } else {
                    &[(1, 0, 0)][..]
                };
                obstacle_task(e, (infos[k], meshes[k], new_mesh), swaps[k], seconds, 0)
            })
            .collect();
        vec![round_manager(e, &tasks, &[], &[])]
    })
    .run()
    .assert_same();
}

#[test]
fn obstacle_update() {
    Diff::new(entry!(0x006c_3640, obstacle_update::update(Ptr)))
        .common()
        .goes_by_address(OBSTACLE_BY_ADDRESS)
        .plain(0x006c_3640)
        .by(round_reached)
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[1, 0]),
            Input::Flag,
            Input::Of(&[2, 0, 1]),
            Input::Of(&[2, 0, 1]),
            Input::Of(&[0, 2]),
            Input::Of(&[
                0x3e80_0000,
                0x3f00_0000,
                0x3e00_0000,
                0x7fc0_0000,
                0x3e80_0001,
                0x3e7f_ffff,
            ]),
            Input::Of(&[3, 0, 2]),
            Input::Flag,
            Input::Flag,
            Input::Flag,
        ])
        .setup(|e, case| {
            stand_ins(e);
            round_globals(e, case.word(7), case.word(1), case.word(10));
            round_stubs(e);
            portal_stubs(e);
            e.mem.set_u32(ROUND_RENDER, case.word(9));
            let tasks = round_tasks(e, case.word(8));
            let queued: Vec<u32> = (0..case.word(5))
                .map(|k| obstacle_task(e, (0x6300 + k, 0, 0), &[], &[], 0))
                .collect();
            let m = round_manager(
                e,
                &tasks[..case.word(3) as usize],
                &tasks[..case.word(4) as usize],
                &queued,
            );
            e.mem.set_u32(m + 0x190, case.word(0));
            e.mem.set_u8(m + 0x18, case.word(2) as u8);
            e.mem.set_u32(m + 0x194, case.word(6));
            vec![m]
        })
        .run()
        .assert_same();
}

#[test]
fn obstacle_flush() {
    Diff::new(entry!(0x006c_39c0, obstacle_update::flush(Ptr)))
        .common()
        .goes_by_address(OBSTACLE_BY_ADDRESS)
        .plain(0x006c_39c0)
        .by(round_reached)
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[2, 0]),
            Input::Of(&[0, 1, 3]),
            Input::Of(&[2, 0]),
            Input::Flag,
            Input::Flag,
            Input::Flag,
        ])
        .setup(|e, case| {
            stand_ins(e);
            round_globals(e, case.word(2), 1, case.word(4));
            round_stubs(e);
            portal_stubs(e);
            e.mem.set_u32(ROUND_RENDER, case.word(5));
            let tasks = round_tasks(e, case.word(6));
            let queued: Vec<u32> = (0..case.word(3))
                .map(|k| obstacle_task(e, (0x6300 + k, 0, 0), &[], &[], k & 1))
                .collect();
            let m = round_manager(
                e,
                &tasks[..case.word(0) as usize],
                &tasks[..case.word(1) as usize],
                &queued,
            );
            e.mem.set_u32(m + 0x194, 0x4000_0000);
            vec![m]
        })
        .run()
        .assert_same();
}
