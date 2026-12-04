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
    self, activation_listener, arrays, avoid_node, builder_accessors, builder_nodes, builder_run,
    circle, cover_request, covered_move, element_array, geometry, loadsave, location, los,
    los_grid, los_map, los_request, manager_events, manager_messages, manager_result,
    manager_state, mark_set, max_cost, mesh_util, navmesh, navmesh_misc, navmesh_records,
    navmeshmath, navsearch, obstacle, obstacle_data, obstacle_listener_ctors, obstacle_listeners,
    obstacle_manager, obstacle_ops, pathbuilder, pathfind, pathfind_accessors, point, pov,
    pov_arrays, pov_search, pov_search_misc, raycast, request, requests, search, search_variants,
    slpoint, smoother, smoother_arrays, smoother_pov, solution, task_messages, teleport,
    teleport_door, triangle, virtual_node, info_search, pathfind_cover, pathfind_dispatch, pathfind_paths, pathfind_points, pathfind_query, pathfind_solvers};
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
    // `006ac010` (`array_clear_sized`) is a pathing member now: it runs for real, and on the
    // zeroed array (no data) it returns at once.
    for callee in [0x006c_f230, 0x004f_f7e0, 0x0040_1030] {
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
/// The memory maps and globals the stand-ins assume (no registrations).
fn stand_ins_maps(e: &mut Engine) {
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
        0x011c_4000,
        0x011f_6000,
        0x0106_a000,
        0x0101_f000,
        0x011a_c000,
        0x011d_7000,
        0x011f_8000,
        0x00ff_2000, // VT_FN's page, for a vtable pointer used as an object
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
    embed_array(e, a, data, size, capacity);
    a
}

/// An array header embedded at `at` in the object holding it: vtable, data, size, capacity.
fn embed_array(e: &mut Engine, at: u32, data: u32, size: u32, capacity: u32) {
    let vt = vtable(e);
    e.mem.set_u32(at, vt);
    e.mem.set_u32(at + 4, data);
    e.mem.set_u32(at + 8, size);
    e.mem.set_u32(at + 0xc, capacity);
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
    (0x0049_f210, &HOLDER),
    (0x006d_0870, &HOLDER),
    (0x006d_0900, &HOLDER),
    (0x006d_0b10, &HOLDER),
    (0x006d_0b80, &HOLDER),
    (0x006d_0be0, &HOLDER),
    (0x006d_12a0, &HOLDER),
    (0x006d_1520, &HOLDER),
    (0x006d_1660, &HOLDER),
    (0x006d_1c60, &HOLDER),
    (0x006d_1f80, &HOLDER),
    (0x006d_23d0, &HOLDER),
    (0x006d_2c80, &HOLDER),
    (0x006d_30b0, &HOLDER),
    (0x006d_30e0, &HOLDER),
    (0x006d_3100, &HOLDER),
    (0x006d_3120, &HOLDER),
    (0x006d_3150, &HOLDER),
    (0x006d_3200, &HOLDER),
    (0x006d_3280, &HOLDER),
    (0x006d_32c0, &HOLDER),
    (0x006d_32e0, &HOLDER),
    (0x006d_3370, &HOLDER),
    (0x006d_33a0, &HOLDER),
    (0x006d_33c0, &HOLDER),
    (0x006d_34d0, &HOLDER),
    (0x006d_3780, &HOLDER),
    (0x006d_3ac0, &HOLDER),
    (0x006d_3ae0, &HOLDER),
    (0x006d_3b00, &HOLDER),
    (0x006d_3b20, &HOLDER),
    (0x006d_3b40, &HOLDER),
    (0x006d_3ff0, &HOLDER),
    (0x006d_4020, &HOLDER),
    (0x006d_4120, &HOLDER),
    (0x006d_4550, &HOLDER),
    (0x006d_4570, &HOLDER),
    (0x006d_4ce0, &HOLDER),
    (0x006d_4d20, &HOLDER),
    (0x006d_4eb0, &HOLDER),
    (0x006d_4f70, &HOLDER),
    (0x006d_5340, &HOLDER),
    (0x006d_53b0, &HOLDER),
    (0x006d_5420, &HOLDER),
    (0x006d_5490, &HOLDER),
    (0x006d_61b0, &HOLDER),
    (0x006d_61e0, &HOLDER),
    (0x006d_6200, &HOLDER),
    (0x006d_62c0, &HOLDER),
    (0x006d_62e0, &HOLDER),
    (0x006d_6d60, &HOLDER),
    (0x006d_6d90, &HOLDER),
    (0x006d_6db0, &HOLDER),
    (0x006d_6dd0, &HOLDER),
    (0x006d_6df0, &HOLDER),
    (0x006d_6e10, &HOLDER),
    (0x006d_6e30, &HOLDER),
    (0x006d_6e50, &HOLDER),
    (0x006d_6ee0, &HOLDER),
    (0x006d_6f80, &HOLDER),
    (0x006d_7110, &HOLDER),
    (0x006d_7350, &HOLDER),
    (0x006d_7490, &HOLDER),
    (0x006d_74c0, &HOLDER),
    (0x0069_0860, &HOLDER),
    (0x0069_0890, &HOLDER),
    (0x0069_ad00, &HOLDER),
    (0x006d_d610, &HOLDER),
    (0x006d_d640, &HOLDER),
    (0x006d_f230, &HOLDER),
    (0x006d_f440, &HOLDER),
    (0x006d_f5f0, &HOLDER),
    (0x006d_f780, &HOLDER),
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
    // The mesh holder's temporary stack local lands in another frame than the translation's.
    (0x006b_4e80, &HOLDER),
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
    (0x006e_6320, &RC_LOCALS),
    (
        0x006b_9790,
        &[
            (0x0045_2dc0, 0, 8),
            (0x006b_9820, 0, 8),
            (0x006b_9820, 1, 8),
            (0x006b_9820, 2, 8),
            (0x006b_9820, 3, 8),
        ],
    ),
    (
        0x006b_9940,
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
        ],
    ),
    (
        0x006b_9a10,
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
        ],
    ),
    (
        0x006b_9c20,
        &[
            (0x0041_6870, 0, 0xc),
            (0x0043_9ef0, 0, 0xc),
            (0x0043_9ef0, 1, 0xc),
            (0x0043_9ef0, 2, 0xc),
            (0x004b_6190, 0, 0xc),
            (0x004b_6190, 1, 0xc),
            (0x004a_3760, 0, 0xc),
            (0x004a_3760, 2, 0xc),
            (0x0043_9e90, 2, 0xc),
        ],
    ),
    (
        0x006b_a100,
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
        0x006b_a3d0,
        &[
            (0x004e_8880, 1, 8),
            (0x0053_2fd0, 0, 8),
            (0x0053_2fd0, 2, 8),
            (0x004d_fe30, 1, 8),
            (0x004d_fe30, 2, 8),
            (0x0059_5c80, 0, 8),
        ],
    ),
    (
        0x006b_a550,
        &[
            (0x0041_6870, 0, 0xc),
            (0x0043_9ef0, 1, 0xc),
            (0x004a_3760, 0, 0xc),
            (0x004a_3760, 2, 0xc),
            (0x0043_9e90, 1, 0xc),
            (0x0043_9e90, 2, 0xc),
            (0x004a_7290, 0, 0xc),
        ],
    ),
    (
        0x006b_a6e0,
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
        0x006b_a7e0,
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
        0x006b_a8c0,
        &[
            (0x0041_6870, 0, 0xc),
            (0x0043_9ef0, 1, 0xc),
            (0x0059_5c80, 0, 0xc),
        ],
    ),
    (
        0x006b_a9e0,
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
    // The straight-line point test and `IsGoalNode` reach the counted holder through the native
    // `hold`, whose 4-byte frame differs from the translation's 8-byte one.
    (0x006a_c8b0, &HOLDER),
    (0x006a_c3f0, &HOLDER),
    // The segment-circle test's stack locals.
    (
        0x006b_ac20,
        &[
            (0x006e_7d10, 0, 0x18),
            (0x004a_0bd0, 1, 0xc),
            (0x0041_6870, 0, 0xc),
            (0x006b_b510, 0, 0x18),
            (0x006b_b510, 1, 0xc),
            (0x0063_c8a0, 0, 0xc),
            (0x0063_c8a0, 1, 0xc),
            (0x0049_41c0, 0, 0xc),
            (0x006b_b540, 0, 0x18),
            (0x006b_b540, 1, 0xc),
            (0x0043_9ef0, 0, 0xc),
            (0x0043_9ef0, 1, 0xc),
            (0x0043_9ef0, 2, 0xc),
            (0x0069_85f0, 1, 8),
            (0x0068_15c0, 0, 0xc),
            (0x0059_5c80, 0, 0xc),
        ],
    ),
    // The random-point-in-a-triangle test's stack locals.
    (
        0x006b_bad0,
        &[
            (0x0043_9ef0, 1, 0xc),
            (0x0041_6870, 0, 0xc),
            (0x0045_bb20, 0, 0xc),
            (0x0045_bb20, 1, 0xc),
            (0x0043_9e90, 0, 0xc),
            (0x0043_9e90, 1, 0xc),
            (0x0043_9e90, 2, 0xc),
        ],
    ),
    // The circle test's stack locals, through `006a0660` (`arc_contains`) too.
    (
        0x006b_b8b0,
        &[
            (0x0043_9ef0, 1, 0xc),
            (0x0041_6870, 0, 0xc),
            (0x004a_7290, 0, 0xc),
            (0x0059_5c80, 0, 0xc),
            (0x0068_15c0, 0, 0xc),
            (0x006a_0660, 1, 8),
            (0x0069_8620, 1, 8),
            (0x006a_06f0, 0, 8),
            (0x006a_06f0, 1, 8),
        ],
    ),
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
    // The matching-edge translations reach `0068efb0`, `0068f1d0`, `0068f200` and `0068f2c0`
    // plainly; the typed one `typed_call!`s them.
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
    // The edge-reference and held overloads reach `0068f460` (overload 3) plainly; the typed
    // ones `typed_call!` it.
    (
        0x0068_f670,
        &[
            0x0068_f460,
            0x0068_efb0,
            0x0068_f1d0,
            0x0068_f200,
            0x0068_f230,
            0x0068_f2c0,
        ],
    ),
    (
        0x0068_f3b0,
        &[
            0x0068_f460,
            0x0068_efb0,
            0x0068_f1d0,
            0x0068_f200,
            0x0068_f230,
            0x0068_f2c0,
        ],
    ),
    // The `NavMeshSearchSLPoint` constructor's translation reaches the node heap `006a8380`
    // plainly (through the `NavMeshSearch` base).
    (0x006a_c0e0, &[0x006a_8380]),
    // The POV search's translation reaches the POV array's set-up `006b3eb0` plainly.
    (0x006a_d4c0, &[0x006b_3eb0]),
    // The node scrap array's base constructor `006abf60`: the translation's base calls the
    // set-up inside it, the typed base does the work in place.
    (0x006a_d1b0, &[0x006a_bf60]),
    // `save_connections`'s translation reaches the mesh holder `00690890` plainly.
    (0x006b_4e80, &[0x0069_0890]),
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
    (0x006c_9170, &[0x006e_8f40]),
    (0x006c_93f0, &[0x006e_8f40]),
    (0x006e_6320, &[0x0055_82d0, 0x0055_82f0]),
    (0x006a_c8b0, &[0x0069_0830, 0x006d_cfe0]),
    (0x006a_c3f0, &[0x0069_0830, 0x006d_cfe0]),
    (0x006b_b8b0, &[0x0069_85f0, 0x006a_06f0]),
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
            .family(&engine_typed::extra_data::EXTRA_DATA)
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
        // PATHING is not named: the 006e61a0 / 006e6320 / 006e62b0 doubles below sit over its
        // members now, and the members have their own Diffs.
        .family(&leaf::LEAVES)
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_typed::multibound::MULTIBOUND)
        .plain(0x006e_a350)
        // The three members the loop drives through their doubles: by address on every run.
        .goes_by_address(&[0x006e_61a0, 0x006e_6320, 0x006e_62b0])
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
        .goes_by_address(&[0x0072_6bf0])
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
    .goes_by_address(&[0x0042_f5d0])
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
    .family(&engine_typed::crt::CRT)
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
            // `006dc6e0` (`move_dc6e0`) is a pathing member now: it runs for real on the
            // array's own memory.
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
    .goes_by_address(&[0x0042_f5d0])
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
        .goes_by_address(&[0x0084_54f0])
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
        .goes_by_address(&[0x0084_54f0])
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
    // The first placement lands on address 0, which the placement new (`006e6da0`, a pathing
    // member now, running for real) answers with 0, so the constructor is skipped there; the
    // rest construct in page 0, mapped so the comparison checks the writes.
    e.mem.map(0, 0x1000);
    vec![0, 0, count]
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
        .goes_by_address(&[0x0040_3d30])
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
            .goes_by_address(&[0x0040_3d30])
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
    .goes_by_address(&[0x0040_3d30])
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
        .goes_by_address(&[0x0040_3d30])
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
    .goes_by_address(&[0x0040_3d30])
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
    .goes_by_address(&[0x0040_3d30])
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
    .goes_by_address(&[0x0040_3d30])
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
        }
        // `006dd6f0` is `location::resolve_info` already, so it runs for real on both sides: with
        // the info set and a triangle present it answers true, and the success bit is added to the
        // flags present after resolution.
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
        // `006dd280` (`location::setup_data`) runs for real now: the key-for-coord call is stood
        // in, and the pathing singleton's info map gets its inner table as in
        // `potential_info_in_world`.
        e.register(0x0058_7440, |_, _| ret(0x3c01));
        let pathing = e.mem.u32(0x011d_ea10);
        let map = e.mem.u32(pathing + 0x10);
        let inner = e.mem.alloc(0x40);
        e.mem.set_u32(map + 0x2c + 0x10, inner);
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
            .family(&engine_typed::extra_data::EXTRA_DATA)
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

// ---- Fixed rounding checks for the geometry, navmesh-math and circle units ----
//
// One case each, run under both control words bit for bit ([`ROUNDING_BY_THREAD`]): an input
// where rounding every step to a float (the main thread) and rounding once (the other threads)
// part, found beforehand with a float emulation, so a chain computed in the wrong precision for
// its thread fails there. Each of the 19 float functions of `geometry`, `navmeshmath` and
// `circle` has one.

/// A 2D point of two fixed words.
fn fixed_point2(e: &mut Engine, x: u32, y: u32) -> u32 {
    let a = e.mem.alloc(8);
    e.mem.set_u32(a, x);
    e.mem.set_u32(a + 4, y);
    a
}

/// A 3D point of three fixed words.
fn fixed_point3(e: &mut Engine, x: u32, y: u32, z: u32) -> u32 {
    let a = e.mem.alloc(0xc);
    e.mem.set_u32(a, x);
    e.mem.set_u32(a + 4, y);
    e.mem.set_u32(a + 8, z);
    a
}

#[test]
fn rounding_geo_dot_2d() {
    // x*x' + y*y': 0x40a7dbbd rounded each step, 0x40a7dbbc once.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(0x006b_99e0, geometry::dot_2d(Ptr<_>, Ptr<_>) -> f32))
            .common()
            .by(base)
            .plain(0x006b_99e0)
            .inputs(&FIXED)
            .setup(|e, _| {
                stand_ins(e);
                vec![
                    fixed_point2(e, 0x3f9d_d5fc, 0x4053_3333),
                    fixed_point2(e, 0x3f81_47ae, 0x3f9b_2846),
                ]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn rounding_geo_barycentric_2d() {
    // The first weight parts: 0xc02d0d66 rounded each step, 0xc02d0d65 once.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x006b_9820,
            geometry::barycentric_2d(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>, Ptr) -> bool
        ))
        .common()
        .by(base)
        .plain(0x006b_9820)
        .inputs(&FIXED)
        .setup(|e, _| {
            stand_ins(e);
            let out = e.mem.alloc(0xc);
            vec![
                fixed_point2(e, 0x3fce_51ec, 0x3fdf_2970),
                fixed_point2(e, 0x3fc2_4fde, 0x3f9b_e783),
                fixed_point2(e, 0x3fc4_c4e0, 0x3fe7_a183),
                fixed_point2(e, 0x3fa8_26dd, 0x3fa8_7b73),
                out,
            ]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn rounding_geo_barycentric_copied() {
    // The same weights through the local 2D copies: the first parts the same way.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x006b_9790,
            geometry::barycentric_copied(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>, Ptr) -> bool
        ))
        .common()
        .by(base)
        // The 2D point constructor `00452dc0` (dispatch family) goes by address.
        .goes_by_address(&[0x0045_2dc0])
        .plain(0x006b_9790)
        .inputs(&FIXED)
        .setup(|e, _| {
            stand_ins(e);
            e.register(0x0045_2dc0, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                e.mem.set_u32(a[0] + 4, a[2]);
                ret(a[0])
            });
            let out = e.mem.alloc(0xc);
            vec![
                fixed_point3(e, 0x3fce_51ec, 0x3fdf_2970, 0),
                fixed_point3(e, 0x3fc2_4fde, 0x3f9b_e783, 0),
                fixed_point3(e, 0x3fc4_c4e0, 0x3fe7_a183, 0),
                fixed_point3(e, 0x3fa8_26dd, 0x3fa8_7b73, 0),
                out,
            ]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn rounding_geo_distance_to_line() {
    // The squared distance's root: 0x3f98559e rounded each step, 0x3f98559d once.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x006b_9940,
            geometry::distance_to_line(Ptr<_>, Ptr<_>, Ptr<_>) -> f32
        ))
        .common()
        .by(base)
        .plain(0x006b_9940)
        .inputs(&FIXED)
        .setup(|e, _| {
            stand_ins(e);
            vec![
                fixed_point3(e, 0x4053_3333, 0x3fe4_2b57, 0x3fb3_0e15),
                fixed_point3(e, 0x3fd6_a941, 0x3ff8_6c55, 0x3fa9_a655),
                fixed_point3(e, 0x3fb6_eb2d, 0x3ffe_b396, 0x3f84_3ce8),
            ]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn rounding_geo_segment_plane() {
    // The crossing point's x: 0x4020e518 rounded each step, 0x4020e517 once.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x006b_9a10,
            geometry::segment_plane(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>) -> i32
        ))
        .common()
        .by(base)
        .plain(0x006b_9a10)
        .inputs(&FIXED)
        .setup(|e, _| {
            stand_ins(e);
            // The float `1e-7` at `0106c288` and the double `1.0` at `01012070`.
            e.map(0x0106_c000, 0x1000);
            e.mem.set_u32(0x0106_c288, 1e-7f32.to_bits());
            e.mem.set_u64(0x0101_2070, 1.0f64.to_bits());
            let out = e.mem.alloc(0xc);
            vec![
                fixed_point3(e, 0x408c_cccd, 0x3f7d_70a4, 0x3fd7_d859),
                fixed_point3(e, 0x3fa8_8c57, 0x3f9b_4b1b, 0x3fdf_2c2c),
                fixed_point3(e, 0x4026_6666, 0x3f8c_830a, 0x3fd6_fe12),
                fixed_point3(e, 0x3f9c_99fe, 0x3fbe_cd4b, 0x3fbf_587c),
                out,
            ]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn rounding_geo_closest_on_segment() {
    // The closest point's x and y part: 0x3fb284b1 / 0x3f8be311 each step against 0x3fb284b2 /
    // 0x3f8be310 once.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x006b_9c20,
            geometry::closest_on_segment(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>) -> Ptr<_>
        ))
        .common()
        .by(base)
        .plain(0x006b_9c20)
        .inputs(&FIXED)
        .setup(|e, _| {
            stand_ins(e);
            let out = e.mem.alloc(0xc);
            vec![
                out,
                fixed_point3(e, 0x3ff8_6c55, 0x3f8b_fa88, 0x3f82_6e91),
                fixed_point3(e, 0x3f8a_226f, 0x3fa9_0640, 0x3f86_6666),
                fixed_point3(e, 0x3fb3_0e15, 0x3f8b_7ff0, 0x3fba_3d69),
            ]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn rounding_geo_segments_cross() {
    // The areas' sign test parts: false rounded each step, true once.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x006b_a010,
            geometry::segments_cross(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>) -> bool
        ))
        .common()
        .by(base)
        .plain(0x006b_a010)
        .inputs(&FIXED)
        .setup(|e, _| {
            stand_ins(e);
            vec![
                fixed_point3(e, 0, 0, 0),
                fixed_point3(e, 0x3f2a_aaab, 0x3f80_0000, 0),
                fixed_point3(e, 0x4080_0000, 0x3f92_4925, 0),
                fixed_point3(e, 0xc0e0_0000, 0xc000_0000, 0),
            ]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn rounding_geo_crossing_at() {
    // The crossing point's x and z part: 0x3fa89ac0 / 0x3fc10373 each step against 0x3fa89abf /
    // 0x3fc10374 once.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x006b_a100,
            geometry::crossing_at(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>) -> bool
        ))
        .common()
        .by(base)
        .plain(0x006b_a100)
        .inputs(&FIXED)
        .setup(|e, _| {
            stand_ins(e);
            let out = e.mem.alloc(0xc);
            vec![
                fixed_point3(e, 0x3fa3_7637, 0x3f9d_5946, 0x3ff1_a9fc),
                fixed_point3(e, 0x3fb6_eb2d, 0x3ffc_47fc, 0x3ee6_6666),
                fixed_point3(e, 0x3fdf_277b, 0x3fd6_c9ac, 0x3f9d_fb3d),
                fixed_point3(e, 0x3f91_2d32, 0x3fa8_8c57, 0x3faf_194a),
                out,
            ]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn rounding_nm_segment_line_2d() {
    // The meeting point's y: 0x3f7fb07e rounded each step, 0x3f7fb07f once.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x006b_a3d0,
            navmeshmath::segment_line_2d(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>) -> Ptr<_>
        ))
        .common()
        .by(base)
        .plain(0x006b_a3d0)
        .inputs(&FIXED)
        .setup(|e, _| {
            stand_ins(e);
            let result = e.mem.alloc(8);
            vec![
                result,
                fixed_point3(e, 0x3fd2_c0f3, 0x3f85_8bce, 0),
                fixed_point3(e, 0x3ffe_b396, 0x3f8e_7cc9, 0),
                fixed_point3(e, 0x3fa8_179b, 0x3f89_97ca, 0),
                fixed_point3(e, 0x3e57_0a3d, 0x3fe7_a183, 0),
            ]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn rounding_nm_segment_line() {
    // The meeting point's x: 0x3f61ae51 rounded each step, 0x3f61ae53 once.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x006b_a550,
            navmeshmath::segment_line(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>) -> Ptr<_>
        ))
        .common()
        .by(base)
        .plain(0x006b_a550)
        .inputs(&FIXED)
        .setup(|e, _| {
            stand_ins(e);
            let result = e.mem.alloc(0xc);
            vec![
                result,
                fixed_point3(e, 0x3fc2_4fde, 0x3fc0_808b, 0x3fa7_aef7),
                fixed_point3(e, 0x3ffc_47fc, 0x3fc9_d7b7, 0x3fba_3d69),
                fixed_point3(e, 0x3fad_3a49, 0x3fd6_56fe, 0x3fd6_56fe),
                fixed_point3(e, 0x3f82_6e91, 0x3fbd_8f77, 0x3fe1_9745),
            ]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn rounding_nm_line_hit_by_segment() {
    // The crossing point's z: 0x403d88ee rounded each step, 0x403d88ed once.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x006b_a6e0,
            navmeshmath::line_hit_by_segment(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>) -> bool
        ))
        .common()
        .by(base)
        .plain(0x006b_a6e0)
        .inputs(&FIXED)
        .setup(|e, _| {
            stand_ins(e);
            // The exe's `1.0` double the translation's range test compares with.
            e.mem.set_u64(0x0101_2070, 1.0f64.to_bits());
            let out = e.mem.alloc(0xc);
            vec![
                fixed_point3(e, 0x3f8c_830a, 0x3fd6_c9ac, 0x4026_6666),
                fixed_point3(e, 0x3f97_be02, 0x3f96_7a79, 0x3fcd_d1ac),
                fixed_point3(e, 0x3fba_3d69, 0x3fcd_30d3, 0x4019_999a),
                fixed_point3(e, 0x3f88_1f56, 0x3fee_6b0d, 0x3fe9_a133),
                out,
            ]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn rounding_nm_segment_hit_by_line() {
    // The crossing point's z: 0x402de606 rounded each step, 0x402de605 once.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x006b_a7e0,
            navmeshmath::segment_hit_by_line(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>) -> bool
        ))
        .common()
        .by(base)
        .plain(0x006b_a7e0)
        .inputs(&FIXED)
        .setup(|e, _| {
            stand_ins(e);
            // The exe's `1.0` double the translation's range test compares with.
            e.mem.set_u64(0x0101_2070, 1.0f64.to_bits());
            let out = e.mem.alloc(0xc);
            vec![
                fixed_point3(e, 0x3fa7_aef7, 0x3fa1_217f, 0x3fdd_1141),
                fixed_point3(e, 0x3fce_e47c, 0x3f9d_d5fc, 0x40d3_3333),
                fixed_point3(e, 0x3fac_167b, 0x3fa1_e4ae, 0x3fac_e1a2),
                fixed_point3(e, 0x3fe7_a183, 0x3f89_f543, 0x3fc4_c4e0),
                out,
            ]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn rounding_nm_circle_tangents() {
    // The first tangent's x and y part: 0x402f9008 / 0x40a34b34 each step against 0x402f9007 /
    // 0x40a34b33 once.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x006b_a8c0,
            navmeshmath::circle_tangents(Ptr<_>, f32, Ptr<_>, Ptr<_>, Ptr<_>) -> bool
        ))
        .common()
        .by(base)
        .plain(0x006b_a8c0)
        .inputs(&FIXED)
        .setup(|e, _| {
            stand_ins(e);
            let first = e.mem.alloc(0xc);
            let second = e.mem.alloc(0xc);
            vec![
                fixed_point3(e, 0x3fc5_116d, 0x40b0_0000, 0x40d3_3333),
                0x3fa2_3979,
                fixed_point3(e, 0x3fba_de81, 0x3f9b_4b1b, 0x3fa8_7b73),
                first,
                second,
            ]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn rounding_nm_segment_circle_intersection() {
    // The squared distance against the squared radius parts: false rounded each step, true once.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x006b_a9e0,
            navmeshmath::segment_circle_intersection(Ptr<_>, Ptr<_>, Ptr<_>, f32) -> bool
        ))
        .common()
        .by(base)
        .plain(0x006b_a9e0)
        .inputs(&FIXED)
        .setup(|e, _| {
            stand_ins(e);
            vec![
                fixed_point3(e, 0, 0, 0),
                fixed_point3(e, 0x3fa0_0000, 0xc010_0000, 0xc000_0000),
                fixed_point3(e, 0x4000_0000, 0x4015_5555, 0x4000_0000),
                0x406a_aaab,
            ]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn rounding_circle_segment_circle() {
    // Solved along y (|dy| > |dx|): the crossings' y coordinates part (0xbc533f85 each step against
    // 0xbc533f86 once).
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x006b_ac20,
            circle::segment_circle(Ptr<_>, Ptr<_>, Ptr) -> bool
        ))
        .common()
        .by(base)
        .plain(0x006b_ac20)
        .inputs(&FIXED)
        .setup(|e, _| {
            stand_ins(e);
            circle_globals(e);
            let circle = e.mem.alloc(0x10);
            point_at(e, circle, [0, 0, 0]);
            e.mem.set_u32(circle + 0xc, ONE);
            let segment = e.mem.alloc(0x18);
            point_at(e, segment, [0, 0, 0]);
            point_at(e, segment + 0xc, [0x3d08_ff04, 0xc026_0119, 0]);
            let out = e.mem.alloc(0x24);
            vec![circle, segment, out]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn rounding_circle_circle_test() {
    // The flat squared distance of the centres parts by one ulp between the words (found with a
    // float emulation), so the sum test's input differs per word.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x006b_b8b0,
            circle::circle_test(Ptr<_>, Ptr, Ptr<_>) -> bool
        ))
        .common()
        .by(base)
        .plain(0x006b_b8b0)
        .inputs(&FIXED)
        .setup(|e, _| {
            stand_ins(e);
            circle_globals(e);
            let first = e.mem.alloc(0x10);
            point_at(e, first, [0, 0, 0]);
            e.mem.set_u32(first + 0xc, 0x3d4c_cccd); // 0.05
            let second = e.mem.alloc(0x10);
            point_at(e, second, [0xbce8_b358, 0x3e12_75bc, 0]);
            e.mem.set_u32(second + 0xc, 0x3d4c_cccd);
            let other = e.mem.alloc(0x14);
            vec![first, other, second]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn rounding_circle_random_in_triangle() {
    // The first two draws are 0x3f000001 and 0x3f000000: their sum is 1 + 2^-24, above 1 in a
    // double but rounding to exactly 1.0 as a float, so the redraw happens on the other threads'
    // word only and the point parts.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x006b_bad0,
            circle::random_in_triangle(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>) -> Ptr
        ))
        .common()
        .by(base)
        // The `0045bb20` scaler's `typed_call!` (dispatch family) goes by address.
        .goes_by_address(&[0x0045_bb20])
        .plain(0x006b_bad0)
        .inputs(&FIXED)
        .setup(|e, _| {
            stand_ins(e);
            circle_globals(e);
            let draws = [f32::from_bits(0x3f00_0001) as f64, 0.5, 0.3, 0.4];
            let at = Cell::new(0usize);
            e.register_double(0x005c_5420, move |_, _| {
                let v = draws[at.get().min(draws.len() - 1)];
                at.set(at.get() + 1);
                ret_f(v)
            });
            let a = fixed_point3(e, 0, 0, 0);
            let b = fixed_point3(e, TEN, 0, 0);
            let c = fixed_point3(e, 0, TEN, 0);
            let out = e.mem.alloc(0xc);
            vec![out, a, b, c]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn rounding_circle_add_offset() {
    // The offset add is one float operation per axis, the same on both words; the case still runs
    // under both bit for bit.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(0x006b_b510, circle::add_offset(Ptr<_>, Ptr<_>)))
            .common()
            .by(base)
            .plain(0x006b_b510)
            .inputs(&FIXED)
            .setup(|e, _| {
                stand_ins(e);
                let segment = e.mem.alloc(0x18);
                point_at(e, segment, [0x3f9d_d5fc, 0x4053_3333, ONE]);
                point_at(e, segment + 0xc, [0x3f81_47ae, 0x3f9b_2846, TWO]);
                let offset = fixed_point3(e, 0x3fc2_4fde, 0x3f9b_e783, HALF);
                vec![segment, offset]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn rounding_circle_direction() {
    // The direction is one float subtraction per axis, the same on both words; the case still runs
    // under both bit for bit.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x006b_b540,
            circle::direction(Ptr<_>, Ptr<_>) -> Ptr
        ))
        .common()
        .by(base)
        .plain(0x006b_b540)
        .inputs(&FIXED)
        .setup(|e, _| {
            stand_ins(e);
            let segment = e.mem.alloc(0x18);
            point_at(e, segment, [0x3f9d_d5fc, 0x4053_3333, ONE]);
            point_at(e, segment + 0xc, [0x3f81_47ae, 0x3f9b_2846, TWO]);
            let out = e.mem.alloc(0xc);
            vec![segment, out]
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
                .family(&engine_typed::extra_data::EXTRA_DATA)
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
        vec![safe_straight_line(e, 0x1234), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn ssl_new() {
    Diff::new(entry!(0x006e_5fa0, request::new(Ptr<_>) -> Ptr<_>))
        .family(&pathing::PATHING)
        // The base constructor's `typed_call!`s of the leaf family (the members' `same_word`).
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            // `006e3f30` (`close_point_new`) is a pathing member now: it runs for real on the
            // request; its base constructor reaches the interlocked import and reads the
            // exe's globals and the zero point (the stand-in maps plus the radius pages).
            interlocked_imports(e);
            stand_ins_maps(e);
            e.map(0x0101_8000, 0x1000);
            e.map(0x0104_e000, 0x1000);
            e.map(0x0119_e000, 0x1000);
            e.map(0x011f_4000, 0x1000);
            vec![safe_straight_line(e, case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn ssl_copy_new() {
    // Distinct min/max on the other, one case with a signalling NaN: swapping the two distances
    // must not pass. `this` starts filled with 0x6b6b6b6b.
    for (min, max) in [(0x4300_0000u32, 0x4500_0000), (0x7f80_0001, 0x4300_0000)] {
        Diff::new(entry!(
            0x006e_6010,
            request::copy_new(Ptr<_>, Ptr) -> Ptr<_>
        ))
        .family(&pathing::PATHING)
        // The base copy constructor's `typed_call!`s of the leaf family.
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(move |e, case| {
            // `006e3fb0` (`close_point_copy_new`) is a pathing member now: it runs for real; its
            // min/max getters read the other's +0xb0/+0xb4. Its base constructor reaches the
            // interlocked import and the exe's default-radius globals.
            interlocked_imports(e);
            stand_ins_maps(e);
            e.map(0x0101_8000, 0x1000);
            e.map(0x0104_e000, 0x1000);
            e.map(0x0119_e000, 0x1000);
            e.map(0x011f_4000, 0x1000);
            e.register(0x0040_36b0, |e, a| e.mem.u32(a[0] + 0xb8).into_ret());
            let this = safe_straight_line(e, 0);
            for i in 0..0xbc / 4 {
                e.mem.set_u32(this + 4 * i, 0x6b6b_6b6b);
            }
            let other = safe_straight_line(e, case.word(0));
            e.mem.set_u32(other + 0xb0, min);
            e.mem.set_u32(other + 0xb4, max);
            vec![this, other]
        })
        .run()
        .assert_same();
    }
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
        // The request save's `typed_call!`s of the leaf family (`word_at_0`).
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            // `006e5f00` (`opt_save`) is a pathing member now: it runs for real; the byte-save
            // and sized-value callees of the request's save stay stand-ins.
            e.register(0x0086_5e50, |_, _| Ret::default());
            e.register(0x0086_5f60, |_, _| Ret::default());
            e.register(0x0086_5df0, |_, _| Ret::default());
            // The request's save vcall on its two locations (slot 0), so they get real
            // vtables and the slot's stand-in.
            e.register(VT_FN, |_, _| Ret::default());
            let this = safe_straight_line(e, case.word(0));
            // The two embedded locations' vtable for the save vcall (slot 0).
            let vt = vtable(e);
            e.mem.set_u32(this + 0xc, vt);
            e.mem.set_u32(this + 0x34, vt);
            let buffer = e.mem.alloc(0x10);
            vec![this, buffer]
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
            // `006e5f50` (`opt_load`) is a pathing member now: it runs for real; the byte-load
            // and sized-value callees of the request's load stay stand-ins (the load of the
            // ignore array answers a zero count).
            e.register(0x0086_4980, |_, _| Ret::default());
            e.register(0x0086_4a60, |_, _| ret(0));
            e.register(0x0086_48e0, |e, a| {
                e.mem.set_u32(a[1], e.mem.u32(a[0] + 4));
                Ret::default()
            });
            // The request's load vcall on its two locations (slot 4) and the buffer's version
            // read (slot 0, answered 0): real vtables and the slots' stand-ins.
            e.register(VT_FN, |_, _| ret(0));
            e.register(VT_FN + 4, |_, _| Ret::default());
            let this = safe_straight_line(e, 0);
            // The two embedded locations' vtable for the load vcall (slot 4), and the
            // buffer's for the version read (slot 0, answered 0).
            let vt = vtable(e);
            e.mem.set_u32(this + 0xc, vt);
            e.mem.set_u32(this + 0x34, vt);
            let buffer = e.mem.alloc(0x10);
            e.mem.set_u32(buffer, vt);
            e.mem.set_u32(buffer + 4, case.word(0));
            vec![this, buffer]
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
        .family(&engine_typed::extra_data::EXTRA_DATA)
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
        .goes_by_address(&[0x0084_54f0])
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
    .goes_by_address(&[0x00ec_7230])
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
        .goes_by_address(&[0x0040_3d30])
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
    // `006c7a30` (`obstacle::add_operation`) is a family member now, so it runs for real on both
    // sides; the task `006c5ef0` answers gets an empty `Operations` array and a `pInfo` with no
    // navmesh, so it runs to its false answer without deeper callees.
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
        .goes_by_address(&[0x0040_3d30])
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
    // `006c7a30` (`obstacle::add_operation`) is a family member now, so it runs for real on both
    // sides.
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

use engine_typed::extra_data::EXTRA_DATA;
use engine_typed::pathing::layout::SimpleArray;

/// The scalar deleting destructor runs the array's destructor body, then frees only with bit 0.
#[test]
fn bounds_triangle_array_delete() {
    Diff::new(entry!(
        0x0069_d0c0,
        search::bounds_triangle_array_delete(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x0069_d0c0)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3, 0xffff_ffff])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x0069_cd40, |_, _| Ret::default());
        e.register(0x0040_1030, |_, _| Ret::default());
        vec![e.mem.alloc(0x10), case.word(1)]
    })
    .run()
    .assert_same();
}

/// The pathing-location array's scalar deleting destructor: `006abfc0`, then free with bit 0.
#[test]
fn location_array_delete() {
    Diff::new(entry!(
        0x006a_bfe0,
        search::location_array_delete(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006a_bfe0)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3, 0xffff_ffff])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x006a_bfc0, |_, _| Ret::default());
        e.register(0x0040_1030, |_, _| Ret::default());
        vec![e.mem.alloc(0x10), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn tasklet_data_new() {
    Diff::new(entry!(0x006c_78d0, search::tasklet_data_new(Ptr) -> Ptr))
        .common()
        .plain(0x006c_78d0)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            stand_ins(e);
            let this = e.mem.alloc(8);
            e.mem.set_u32(this + 4, 0xffff_ffff);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn win32_tasklet_data_new() {
    Diff::new(entry!(0x006c_7850, search::win32_tasklet_data_new(Ptr) -> Ptr))
        .common()
        .plain(0x006c_7850)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            stand_ins(e);
            e.register(0x0044_dee0, |_, _| Ret::default());
            let this = e.mem.alloc(0x20);
            for i in 0..8 {
                e.mem.set_u32(this + i * 4, 0xffff_ffff);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

/// The thread-heap allocate rounds the size up to 0x80 before `005e0ad0`.
#[test]
fn thread_heap_alloc() {
    Diff::new(entry!(0x006e_7620, search::thread_heap_alloc(u32, u32) -> u32))
        .common()
        .plain(0x006e_7620)
        .inputs(&[
            Input::Of(&[0, 1, 0x7f, 0x80, 0x81, 0xffff_ff80, 0xffff_ffff]),
            Input::Word,
        ])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x00c8_5750, |_, _| ret(0x4000));
            e.register(0x005e_0ad0, |_, a| ret(0x9000u32.wrapping_add(a[1])));
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn cache_new() {
    Diff::new(entry!(0x006e_7650, search::cache_new(Ptr) -> Ptr))
        .common()
        .goes_by_address(&[0x0049_68b0])
        .plain(0x006e_7650)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            stand_ins(e);
            for callee in [0x0049_68b0, 0x006e_9050, 0x006e_9230, 0x0043_8660] {
                e.register(callee, |_, _| Ret::default());
            }
            let this = e.mem.alloc(0x44);
            e.mem.set_u8(this + 0x40, 9);
            vec![this]
        })
        .run()
        .assert_same();
}

/// `006240d0` runs on both halves of the pair.
#[test]
fn queue_pair_new() {
    Diff::new(entry!(0x006b_c8b0, pov::queue_pair_new(Ptr) -> Ptr))
        .common()
        .plain(0x006b_c8b0)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            stand_ins(e);
            e.register(0x0062_40d0, |_, _| Ret::default());
            vec![e.mem.alloc(0x20)]
        })
        .run()
        .assert_same();
}

#[test]
fn fwd_68d0() {
    Diff::new(entry!(0x006a_68b0, search::fwd_68d0(Ptr)))
        .common()
        .goes_by_address(&[0x0045_cec0])
        .plain(0x006a_68b0)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x0045_cec0, |_, _| Ret::default());
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn member_8_ctor() {
    Diff::new(entry!(0x006a_68d0, search::member_8_ctor(Ptr)))
        .common()
        .goes_by_address(&[0x0045_cec0])
        .plain(0x006a_68d0)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x0045_cec0, |_, _| Ret::default());
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn construct_zeroed_fours() {
    Diff::new(entry!(
        0x006a_68f0,
        search::construct_zeroed_fours(Ptr, u32, u32)
    ))
    .common()
    .goes_by_address(&[0x0041_4430])
    .plain(0x006a_68f0)
    .inputs(&[Input::Word, Input::Word, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x0041_4430, |_, _| Ret::default());
        vec![case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn placement_new_ones() {
    Diff::new(entry!(
        0x006e_1280,
        search::placement_new_ones(Ptr, u32, u32)
    ))
    .common()
    .plain(0x006e_1280)
    .inputs(&[Input::Word, Input::Word, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        vec![case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

/// The grow takes each of its three branches: null buffer, `count == capacity`, and move + free.
#[test]
fn array_grow() {
    Diff::new(entry!(0x006e_12c0, search::array_grow(Ptr<_>, u32, u32)))
        .common()
        .goes_by_address(&[0x00ec_7230])
        .plain(0x006e_12c0)
        .inputs(&[
            Input::Of(&[0, 0x2000]),
            Input::Of(&[0, 4]),
            Input::Of(&[0, 2, 4]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x00ec_7230, memmove);
            e.map(0x2000, 0x1000);
            for i in 0..0x400 {
                e.mem.set_u32(0x2000 + 4 * i, 0x7007_0000 + i);
            }
            let a = array(e, case.word(0), 3, case.word(1));
            vec![a, case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn los_map_new() {
    Diff::new(entry!(
        0x006e_1370,
        search::los_map_new(Ptr, u32, u32, u32, f32) -> Ptr
    ))
    .common()
    .goes_by_address(&[0x0042_f800, 0x0049_68b0])
    .plain(0x006e_1370)
    .inputs(&[
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Of(&[0x3f80_0000, 0x7f80_0001, 0, 0xbf80_0000]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        for callee in [0x0049_68b0, 0x006e_2080, 0x0042_f800] {
            e.register(callee, |_, _| Ret::default());
        }
        let this = e.mem.alloc(0x50);
        for i in 0..0x14 {
            e.mem.set_u32(this + 4 * i, 0x6b6b_6b6b);
        }
        vec![this, case.word(1), case.word(2), case.word(3), case.word(4)]
    })
    .run()
    .assert_same();
}

#[test]
fn delete_fwd_3a50() {
    Diff::new(entry!(0x006e_3f10, search::delete_fwd_3a50(Ptr, u32) -> u32))
        .common()
        .plain(0x006e_3f10)
        .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x006e_3a50, |_, _| ret(0xdead_beef));
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn delete_fwd_3880() {
    Diff::new(entry!(0x006e_3f20, search::delete_fwd_3880(Ptr, u32) -> u32))
        .common()
        .plain(0x006e_3f20)
        .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x006e_3880, |_, _| ret(0xdead_beef));
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

/// A `memmove` that really copies, so the written memory compares.
fn memmove(e: &mut Engine, a: &[u32]) -> Ret {
    let (dst, src, n) = (a[0], a[1], a[2]);
    let bytes = e.mem.bytes(src, n);
    e.mem.write(dst, &bytes);
    Ret::default()
}

/// The 0x24-byte element move: forward, backward, equal and zero count.
#[test]
fn move_elements_24() {
    Diff::new(entry!(
        0x006e_3e70,
        search::move_elements_24(Ptr, u32, u32, u32)
    ))
    .common()
    .goes_by_address(&[0x00ec_7230])
    .plain(0x006e_3e70)
    .inputs(&[
        Input::Word,
        Input::Of(&[0x3000, 0x4000]),
        Input::Of(&[0x3000, 0x4000, 0x5000]),
        Input::Of(&[0, 1, 2, 3]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x00ec_7230, memmove);
        for page in [0x3000u32, 0x4000, 0x5000] {
            e.map(page, 0x1000);
            for i in 0..0x400 {
                e.mem.set_u32(page + 4 * i, 0x2424_0000 + page + i);
            }
        }
        vec![case.word(0), case.word(1), case.word(2), case.word(3)]
    })
    .run()
    .assert_same();
}

/// The push grows through slot 1 with capacity 4 when empty, else takes the next capacity and
/// resizes; the old count is returned either way.
#[test]
fn array_push() {
    Diff::new(entry!(0x006f_31f0, search::array_push(Ptr<_>) -> u32))
        .common()
        .plain(0x006f_31f0)
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 4])])
        .setup(|e, case| {
            stand_ins(e);
            // `register` takes fn pointers, so the flag goes through memory.
            e.map(0x3000_0000, 0x1000);
            e.mem.set_u32(0x3000_0000, case.word(0));
            e.register(0x0043_8b90, |e, _| ret(e.mem.u32(0x3000_0000)));
            e.register(0x009a_3910, |_, _| ret(8));
            e.register(0x009f_6540, |_, _| Ret::default());
            let capacity = case.word(1);
            let a = array(e, u32::from(capacity > 0) * 0x2000, 2, capacity);
            vec![a]
        })
        .run()
        .assert_same();
}

#[test]
fn construct_elements_10() {
    Diff::new(entry!(
        0x006f_3280,
        search::construct_elements_10(Ptr, u32, u32)
    ))
    .common()
    .plain(0x006f_3280)
    .inputs(&[Input::Word, Input::Word, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x0062_40d0, |_, _| Ret::default());
        vec![case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

/// The sized init zeroes the header, reserves `max(reserve, size)` and constructs `size` elements.
#[test]
fn array_init_sized() {
    Diff::new(entry!(
        0x006f_3320,
        search::array_init_sized(Ptr<_>, u32, u32)
    ))
    .common()
    .plain(0x006f_3320)
    .inputs(&[Input::Of(&[0, 4, 8]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x0062_40d0, |_, _| Ret::default());
        let a = array(e, 0x6b6b_6b6b, 0x6b6b_6b6b, 0x6b6b_6b6b);
        vec![a, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn construct_elements_24() {
    Diff::new(entry!(
        0x006e_3c90,
        search::construct_elements_24(Ptr, u32, u32)
    ))
    .common()
    .plain(0x006e_3c90)
    .inputs(&[
        Input::Word,
        Input::Of(&[0, 0x4000, 0x5000]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        // The placement new (`006e6da0`, a pathing member now) runs for real: map the pages
        // the placed addresses land in.
        e.mem.map(0, 0x1000);
        e.mem.map(0x4000, 0x8000);
        vec![case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

/// Like `array_grow`, but moving with `006e3e70`.
#[test]
fn array_grow_3d30() {
    Diff::new(entry!(
        0x006e_3d30,
        search::array_grow_3d30(Ptr<_>, u32, u32)
    ))
    .common()
    .goes_by_address(&[0x00ec_7230])
    .plain(0x006e_3d30)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 64]),
        Input::Of(&[0, 2, 4]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x00ec_7230, memmove);
        let data = u32::from(case.word(0) != 0) * e.mem.alloc(0x100);
        let a = array(e, data, 3, case.word(1));
        vec![a, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn construct_small_elements() {
    Diff::new(entry!(
        0x006927d0,
        search::construct_small_elements(Ptr, u32, u32)
    ))
    .common()
    .plain(0x006927d0)
    .inputs(&[
        Input::Word,
        Input::Of(&[0, 0x4000, 0x5000]),
        Input::Of(&[0, 1, 2, 3]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        // The placement new (`006e6da0`, a pathing member now) runs for real: map the pages
        // the placed addresses land in.
        e.mem.map(0, 0x1000);
        e.mem.map(0x4000, 0x8000);
        vec![case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn element_28_delete() {
    Diff::new(entry!(0x006a_c0b0, search::element_28_delete(Ptr, u32) -> Ptr))
        .common()
        .plain(0x006a_c0b0)
        .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x004f_f7e0, |_, _| Ret::default());
            e.register(0x0040_1030, |_, _| Ret::default());
            vec![e.mem.alloc(0x28), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn destruct_elements_28() {
    Diff::new(entry!(
        0x006a_c070,
        search::destruct_elements_28(Ptr, u32, u32)
    ))
    .common()
    .plain(0x006a_c070)
    .inputs(&[Input::Word, Input::Word, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x004f_f7e0, |_, _| Ret::default());
        e.register(0x0040_1030, |_, _| Ret::default());
        vec![case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

/// The clear destructs the elements, and frees the buffer only when asked.
#[test]
fn array_clear_sized() {
    Diff::new(entry!(0x006a_c010, search::array_clear_sized(Ptr<_>, u8)))
        .common()
        .plain(0x006a_c010)
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 0x2000])])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x004f_f7e0, |_, _| Ret::default());
            e.register(0x0040_1030, |_, _| Ret::default());
            let a = array(e, case.word(1), 2, 4);
            vec![a, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn sl_point_search_new() {
    Diff::new(entry!(0x006a_c0e0, search::sl_point_search_new(Ptr) -> Ptr))
        .common()
        .goes_by_address(&[0x0040_3d30])
        .plain(0x006a_c0e0)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            stand_ins(e);
            // `006dcbb0` is `location::new` already, so it is not stood in.
            e.register(0x006a_6a40, |_, _| Ret::default());
            let this = e.mem.alloc(0x20f0);
            for i in 0..0x83c {
                e.mem.set_u32(this + 4 * i, 0x6b6b_6b6b);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

/// Placement `new` that refuses the slot at 0x4000, so the construct loops' skip branch runs too.
fn placement_new_refusing_4000(e: &mut Engine, a: &[u32]) -> Ret {
    ret(if a[1] == 0x4000 {
        0
    } else {
        e.mem.alloc(a[0].max(1))
    })
}

/// The 0x10-byte element move: forward, backward, equal and zero count.
#[test]
fn move_8bd0() {
    Diff::new(entry!(0x006c_8bd0, arrays::move_8bd0(Ptr, u32, u32, u32)))
        .common()
        .goes_by_address(&[0x00ec_7230])
        .plain(0x006c_8bd0)
        .inputs(&[
            Input::Word,
            Input::Of(&[0x3000, 0x4000]),
            Input::Of(&[0x3000, 0x4000, 0x5000]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x00ec_7230, memmove);
            for page in [0x3000u32, 0x4000, 0x5000] {
                e.map(page, 0x1000);
                for i in 0..0x400 {
                    e.mem.set_u32(page + 4 * i, 0x1010_0000 + page + i);
                }
            }
            vec![case.word(0), case.word(1), case.word(2), case.word(3)]
        })
        .run()
        .assert_same();
}

/// The 0x10-byte element constructor: `00633c90(this, 0)`, then `0042fb00(this + 0xc)`.
#[test]
fn element_ctor_8b30() {
    Diff::new(entry!(0x006c_8b30, arrays::element_ctor_8b30(Ptr) -> Ptr))
        .common()
        .family(&EXTRA_DATA)
        // The native `0042fb00` writes the null directly where its translation calls `0042fd70`.
        .ignore_calls(&[0x0042_fd70])
        .plain(0x006c_8b30)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            stand_ins(e);
            e.register(0x0063_3c90, |_, _| Ret::default());
            vec![e.mem.alloc(0x10)]
        })
        .run()
        .assert_same();
}

/// The 0x10-byte construct loop skips a refused placement new.
#[test]
fn construct_8a90() {
    Diff::new(entry!(0x006c_8a90, arrays::construct_8a90(Ptr, u32, u32)))
        .common()
        .family(&EXTRA_DATA)
        // The native `0042fb00` writes the null directly where its translation calls `0042fd70`.
        .ignore_calls(&[0x0042_fd70])
        .plain(0x006c_8a90)
        .inputs(&[
            Input::Word,
            Input::Of(&[0, 0x4000, 0x5000]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x0063_3c90, |_, _| Ret::default());
            // The placement new (`006e6da0`, a pathing member now) runs for real: map the pages
            // the placed addresses land in.
            e.mem.map(0, 0x1000);
            e.mem.map(0x4000, 0x8000);
            vec![case.word(0), case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

/// The 0x10-byte destroy loop runs `006c8d00` with flags 0 on each; `006c8d00` and its destructor
/// body `006c7e00` are family members now, so they run for real.
#[test]
fn destruct_8b90() {
    Diff::new(entry!(0x006c_8b90, arrays::destruct_8b90(Ptr, u32, u32)))
        .common()
        .plain(0x006c_8b90)
        .inputs(&[
            Input::Word,
            Input::Of(&[0x4000, 0x5000]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            // The destructor body `006c7e00` runs for real: it reads the element's +0xc, so the
            // case's element pages are mapped.
            e.map(0x4000, 0x2000);
            vec![case.word(0), case.word(1), case.word(2)]
        })
        .family(&EXTRA_DATA)
        .run()
        .assert_same();
}

/// The `0106c9b8` array constructor: vtable, then `006b3f40(this, 0, 0)`.
#[test]
fn array_a_new() {
    Diff::new(entry!(0x006d_03a0, arrays::array_a_new(Ptr<_>) -> Ptr<_>))
        .common()
        .plain(0x006d_03a0)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            stand_ins(e);
            vec![e.mem.alloc(0x10)]
        })
        .run()
        .assert_same();
}

/// The `0106b1cc` array constructor: vtable, then `0069b940(this, 0, 0)`.
#[test]
fn array_b_new() {
    Diff::new(entry!(0x006d_0420, arrays::array_b_new(Ptr<_>) -> Ptr<_>))
        .common()
        .plain(0x006d_0420)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            stand_ins(e);
            e.register(0x0069_b940, |_, _| Ret::default());
            vec![e.mem.alloc(0x10)]
        })
        .run()
        .assert_same();
}

/// The next slot grows through slot 1 with capacity 4 when empty, else takes the next capacity and
/// grows through `006e12c0`; the old count is returned either way.
#[test]
fn next_slot_0450() {
    Diff::new(entry!(0x006d_0450, arrays::next_slot_0450(Ptr<_>) -> u32))
        .common()
        .goes_by_address(&[0x00ec_7230])
        .plain(0x006d_0450)
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 4])])
        .setup(|e, case| {
            stand_ins(e);
            e.map(0x3000_0000, 0x1000);
            e.mem.set_u32(0x3000_0000, case.word(0));
            e.register(0x0043_8b90, |e, _| ret(e.mem.u32(0x3000_0000)));
            e.register(0x009a_3910, |_, _| ret(8));
            e.register(0x00ec_7230, memmove);
            e.map(0x2000, 0x1000);
            for i in 0..0x400 {
                e.mem.set_u32(0x2000 + 4 * i, 0x5005_0000 + i);
            }
            let capacity = case.word(1);
            let a = array(e, u32::from(capacity > 0) * 0x2000, 2, capacity);
            vec![a]
        })
        .run()
        .assert_same();
}

/// The element's deleting destructor frees only on bit 0 of the flags.
#[test]
fn element_delete_0510() {
    Diff::new(entry!(0x006d_0510, arrays::element_delete_0510(Ptr, u32) -> Ptr))
        .common()
        .plain(0x006d_0510)
        .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x004f_f7e0, |_, _| Ret::default());
            e.register(0x0040_1030, |_, _| Ret::default());
            vec![e.mem.alloc(0x18), case.word(1)]
        })
        .run()
        .assert_same();
}

/// The fast-tri-handle array's destructor body: the `0106c9e0` vtable, then `006dc440(this, 0, 0)`.
#[test]
fn array_dtor_04e0() {
    Diff::new(entry!(
        0x006d_04e0,
        arrays::array_dtor_04e0(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .plain(0x006d_04e0)
    .inputs(&[Input::Word])
    .setup(|e, _| {
        stand_ins(e);
        vec![e.mem.alloc(0x10)]
    })
    .run()
    .assert_same();
}

/// The 0x30-byte element move: forward, backward, equal and zero count.
#[test]
fn move_0540() {
    Diff::new(entry!(0x006d_0540, arrays::move_0540(Ptr, u32, u32, u32)))
        .common()
        .goes_by_address(&[0x00ec_7230])
        .plain(0x006d_0540)
        .inputs(&[
            Input::Word,
            Input::Of(&[0x3000, 0x4000]),
            Input::Of(&[0x3000, 0x4000, 0x5000]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x00ec_7230, memmove);
            for page in [0x3000u32, 0x4000, 0x5000] {
                e.map(page, 0x1000);
                for i in 0..0x400 {
                    e.mem.set_u32(page + 4 * i, 0x3030_0000 + page + i);
                }
            }
            vec![case.word(0), case.word(1), case.word(2), case.word(3)]
        })
        .run()
        .assert_same();
}

/// The 0x18-byte construct loop skips a refused placement new.
#[test]
fn construct_05e0() {
    Diff::new(entry!(0x006d_05e0, arrays::construct_05e0(Ptr, u32, u32)))
        .common()
        .plain(0x006d_05e0)
        .inputs(&[
            Input::Word,
            Input::Of(&[0x4000, 0x5000]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x0062_40d0, |_, _| Ret::default());
            vec![case.word(0), case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

/// The 0x18-byte array's grow: allocate, reallocate through slot 0xc, or allocate and move.
#[test]
fn grow_0680() {
    Diff::new(entry!(0x006d_0680, arrays::grow_0680(Ptr<_>, u32, u32)))
        .common()
        .goes_by_address(&[0x00ec_7230])
        .plain(0x006d_0680)
        .inputs(&[
            Input::Of(&[0, 0x2000]),
            Input::Of(&[0, 4, 6]),
            Input::Of(&[0, 2, 4]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x00ec_7230, memmove);
            e.map(0x2000, 0x1000);
            for i in 0..0x400 {
                e.mem.set_u32(0x2000 + 4 * i, 0x1818_0000 + i);
            }
            let a = array(e, case.word(0), 3, case.word(1));
            vec![a, case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

/// The 0x18-byte element move: forward, backward, equal and zero count.
#[test]
fn move_0730() {
    Diff::new(entry!(0x006d_0730, arrays::move_0730(Ptr, u32, u32, u32)))
        .common()
        .goes_by_address(&[0x00ec_7230])
        .plain(0x006d_0730)
        .inputs(&[
            Input::Word,
            Input::Of(&[0x3000, 0x4000]),
            Input::Of(&[0x3000, 0x4000, 0x5000]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x00ec_7230, memmove);
            for page in [0x3000u32, 0x4000, 0x5000] {
                e.map(page, 0x1000);
                for i in 0..0x400 {
                    e.mem.set_u32(page + 4 * i, 0x1818_0000 + page + i);
                }
            }
            vec![case.word(0), case.word(1), case.word(2), case.word(3)]
        })
        .run()
        .assert_same();
}

/// The 1-byte element move: forward, backward, equal and zero count.
#[test]
fn move_07d0() {
    Diff::new(entry!(0x006d_07d0, arrays::move_07d0(Ptr, u32, u32, u32)))
        .common()
        .goes_by_address(&[0x00ec_7230])
        .plain(0x006d_07d0)
        .inputs(&[
            Input::Word,
            Input::Of(&[0x3000, 0x4000]),
            Input::Of(&[0x3000, 0x4000, 0x5000]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x00ec_7230, memmove);
            for page in [0x3000u32, 0x4000, 0x5000] {
                e.map(page, 0x1000);
                for i in 0..0x400 {
                    e.mem.set_u32(page + 4 * i, 0x0101_0000 + page + i);
                }
            }
            vec![case.word(0), case.word(1), case.word(2), case.word(3)]
        })
        .run()
        .assert_same();
}

/// The 0xc-byte construct loop skips a refused placement new.
#[test]
fn construct_2320() {
    Diff::new(entry!(0x0069_2320, arrays::construct_2320(Ptr, u32, u32)))
        .common()
        .plain(0x0069_2320)
        .inputs(&[
            Input::Word,
            Input::Of(&[0, 0x4000, 0x5000]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            // The placement new (`006e6da0`, a pathing member now) runs for real: map the pages
            // the placed addresses land in.
            e.mem.map(0, 0x1000);
            e.mem.map(0x4000, 0x8000);
            vec![case.word(0), case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

/// The 0xc-byte element constructor: `00692870` on its +4, then -1 at +0.
#[test]
fn element_ctor_23c0() {
    Diff::new(entry!(0x0069_23c0, arrays::element_ctor_23c0(Ptr) -> Ptr))
        .common()
        .plain(0x0069_23c0)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            stand_ins(e);
            vec![e.mem.alloc(0xc)]
        })
        .run()
        .assert_same();
}

/// The sized init zeroes the header, reserves `max(capacity, count)` and constructs `count`
/// 0xc-byte elements.
#[test]
fn init_23f0() {
    Diff::new(entry!(0x0069_23f0, arrays::init_23f0(Ptr<_>, u32, u32)))
        .common()
        .plain(0x0069_23f0)
        .inputs(&[Input::Of(&[0, 4, 8]), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            stand_ins(e);
            let a = array(e, 0x6b6b_6b6b, 0x6b6b_6b6b, 0x6b6b_6b6b);
            vec![a, case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

/// The 8-byte element move: forward, backward, equal and zero count.
#[test]
fn move_2480() {
    Diff::new(entry!(0x0069_2480, arrays::move_2480(Ptr, u32, u32, u32)))
        .common()
        .goes_by_address(&[0x00ec_7230])
        .plain(0x0069_2480)
        .inputs(&[
            Input::Word,
            Input::Of(&[0x3000, 0x4000]),
            Input::Of(&[0x3000, 0x4000, 0x5000]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x00ec_7230, memmove);
            for page in [0x3000u32, 0x4000, 0x5000] {
                e.map(page, 0x1000);
                for i in 0..0x400 {
                    e.mem.set_u32(page + 4 * i, 0x0808_0000 + page + i);
                }
            }
            vec![case.word(0), case.word(1), case.word(2), case.word(3)]
        })
        .run()
        .assert_same();
}

/// The sized init zeroes the header, reserves `max(capacity, count)` and constructs `count` 8-byte
/// elements with `006927d0`.
#[test]
fn init_2520() {
    Diff::new(entry!(0x0069_2520, arrays::init_2520(Ptr<_>, u32, u32)))
        .common()
        .plain(0x0069_2520)
        .inputs(&[Input::Of(&[0, 4, 8]), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            stand_ins(e);
            let a = array(e, 0x6b6b_6b6b, 0x6b6b_6b6b, 0x6b6b_6b6b);
            vec![a, case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

/// The push grows through slot 1 with capacity 4 when empty, else takes the next capacity and
/// grows through `005efa80`; the old count is returned either way.
#[test]
fn push_25b0() {
    Diff::new(entry!(0x0069_25b0, arrays::push_25b0(Ptr<_>) -> u32))
        .common()
        .plain(0x0069_25b0)
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 4])])
        .setup(|e, case| {
            stand_ins(e);
            e.map(0x3000_0000, 0x1000);
            e.mem.set_u32(0x3000_0000, case.word(0));
            e.register(0x0043_8b90, |e, _| ret(e.mem.u32(0x3000_0000)));
            e.register(0x009a_3910, |_, _| ret(8));
            e.register(0x005e_fa80, |_, _| Ret::default());
            let capacity = case.word(1);
            let a = array(e, u32::from(capacity > 0) * 0x2000, 2, capacity);
            vec![a]
        })
        .run()
        .assert_same();
}

/// The 0x24-byte element constructor runs `006815c0` on both halves.
#[test]
fn element_ctor_2710() {
    Diff::new(entry!(0x0069_2710, arrays::element_ctor_2710(Ptr) -> Ptr))
        .common()
        .plain(0x0069_2710)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            stand_ins(e);
            vec![e.mem.alloc(0x10)]
        })
        .run()
        .assert_same();
}

/// The 0x28-byte construct loop skips a refused placement new.
#[test]
fn construct_2640() {
    Diff::new(entry!(0x0069_2640, arrays::construct_2640(Ptr, u32, u32)))
        .common()
        .plain(0x0069_2640)
        .inputs(&[
            Input::Word,
            Input::Of(&[0, 0x4000, 0x5000]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            // The placement new (`006e6da0`, a pathing member now) runs for real: map the pages
            // the placed addresses land in.
            e.mem.map(0, 0x1000);
            e.mem.map(0x4000, 0x8000);
            vec![case.word(0), case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

/// The 0x28-byte element constructor: `00692710` on it, then 0xFFFF at +0x24.
#[test]
fn element_ctor_26e0() {
    Diff::new(entry!(0x0069_26e0, arrays::element_ctor_26e0(Ptr) -> Ptr))
        .common()
        .plain(0x0069_26e0)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            stand_ins(e);
            vec![e.mem.alloc(0x28)]
        })
        .run()
        .assert_same();
}

/// A load-buffer stand-in: fills the destination with a pattern from the buffer.
fn load_bytes(e: &mut Engine, a: &[u32]) -> Ret {
    for i in 0..a[2] {
        let b = e.mem.u8(a[0] + i);
        e.mem.set_u8(a[1] + i, b ^ 0x5a);
    }
    Ret::default()
}

/// The 0x54-byte array's clear: destructs the elements, optionally frees the buffer, empties.
#[test]
fn clear_54() {
    Diff::new(entry!(0x006d_bde0, arrays::clear_54(Ptr<_>, u8)))
        .common()
        .plain(0x006d_bde0)
        .inputs(&[Input::Of(&[0, 0x2000]), Input::Of(&[0, 1])])
        .setup(|e, case| {
            stand_ins(e);
            // The native `006dc4d0` runs the element destructor `006d32c0`.
            let a = array(e, case.word(0), 3, 8);
            vec![a, case.word(1)]
        })
        .run()
        .assert_same();
}

/// The 0x54-byte construct loop skips a refused placement new.
#[test]
fn construct_bde0() {
    Diff::new(entry!(0x006d_be40, arrays::construct_bde0(Ptr, u32, u32)))
        .common()
        .plain(0x006d_be40)
        .inputs(&[
            Input::Word,
            Input::Of(&[0x4000, 0x5000]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x006d_3200, |_, _| Ret::default());
            vec![case.word(0), case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

/// The 0x54-byte destroy loop runs `006dc4d0` with flags 0 on each.
#[test]
fn destruct_bde0() {
    Diff::new(entry!(0x006d_bee0, arrays::destruct_bde0(Ptr, u32, u32)))
        .common()
        .plain(0x006d_bee0)
        .inputs(&[
            Input::Word,
            Input::Of(&[0x4000, 0x5000]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            // The native `006dc4d0` runs the element destructor `006d32c0`.
            vec![case.word(0), case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

/// The 0x54-byte element move: forward, backward, equal and zero count.
#[test]
fn move_bf20() {
    Diff::new(entry!(0x006d_bf20, arrays::move_bf20(Ptr, u32, u32, u32)))
        .common()
        .goes_by_address(&[0x00ec_7230])
        .plain(0x006d_bf20)
        .inputs(&[
            Input::Word,
            Input::Of(&[0x3000, 0x4000]),
            Input::Of(&[0x3000, 0x4000, 0x5000]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x00ec_7230, memmove);
            for page in [0x3000u32, 0x4000, 0x5000] {
                e.map(page, 0x1000);
                for i in 0..0x400 {
                    e.mem.set_u32(page + 4 * i, 0x5454_0000 + page + i);
                }
            }
            vec![case.word(0), case.word(1), case.word(2), case.word(3)]
        })
        .run()
        .assert_same();
}

/// The 0x54-byte array's grow: allocate, reallocate through slot 0xc, or allocate and move.
#[test]
fn grow_bfc0() {
    Diff::new(entry!(0x006d_bfc0, arrays::grow_bfc0(Ptr<_>, u32, u32)))
        .common()
        .goes_by_address(&[0x00ec_7230])
        .plain(0x006d_bfc0)
        .inputs(&[
            Input::Of(&[0, 0x2000]),
            Input::Of(&[0, 4, 6]),
            Input::Of(&[0, 2, 4]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x00ec_7230, memmove);
            e.map(0x2000, 0x1000);
            for i in 0..0x400 {
                e.mem.set_u32(0x2000 + 4 * i, 0x5454_0000 + i);
            }
            let a = array(e, case.word(0), 3, case.word(1));
            vec![a, case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

/// Whether the reference at `this` is set: the word and the 16-bit index.
#[test]
fn ref_is_set() {
    Diff::new(entry!(0x0069_e090, pov::ref_is_set(Ptr) -> bool))
        .common()
        .plain(0x0069_e090)
        .inputs(&[
            Input::Of(&[0, 0x4000]),
            Input::Of(&[0x1234_ffff, 0xffff_0003, 0x0001_0000]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            let this = e.mem.alloc(8);
            e.mem.set_u32(this, case.word(0));
            e.mem.set_u32(this + 4, case.word(1));
            vec![this]
        })
        .run()
        .assert_same();
}

/// The `NavMeshPOVSearch` constructor: base, vtable, the members in order.
#[test]
fn pov_search_new() {
    Diff::new(entry!(0x0069_e110, pov::pov_search_new(Ptr) -> Ptr))
        .common()
        .plain(0x0069_e110)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            stand_ins(e);
            for a in [
                0x006a_1500u32,
                0x006a_14b0,
                0x006a_16d0,
                0x006a_1860,
                0x006a_18b0,
            ] {
                e.register(a, |_, _| Ret::default());
            }
            vec![e.mem.alloc(0x2100)]
        })
        .run()
        .assert_same();
}

/// The unnamed object's member destructor wrapper: `004ff7e0` on `this + 4`.
#[test]
fn destruct_22d0() {
    Diff::new(entry!(0x006e_22d0, requests::destruct_22d0(Ptr)))
        .common()
        .plain(0x006e_22d0)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            stand_ins(e);
            e.register(0x004f_f7e0, |_, _| Ret::default());
            vec![e.mem.alloc(0x3c)]
        })
        .run()
        .assert_same();
}

/// The unnamed object's constructor: flags, location, point copy, reference cleared.
#[test]
fn construct_2280() {
    Diff::new(entry!(0x006e_2280, requests::construct_2280(Ptr, u32, Ptr) -> Ptr))
        .common()
        .plain(0x006e_2280)
        .inputs(&[Input::Word, Input::Word, Input::Word])
        .setup(|e, _| {
            stand_ins(e);
            let this = e.mem.alloc(0x3c);
            e.mem.write(this, &[0xff; 0x3c]);
            let location = e.mem.alloc(0x40);
            e.mem.write(location, &[0x11; 0x40]);
            let point = e.mem.alloc(12);
            e.mem.set_u32(point, 1);
            e.mem.set_u32(point + 4, 2);
            e.mem.set_u32(point + 8, 3);
            vec![this, location, point]
        })
        .run()
        .assert_same();
}

/// The unnamed object activates its reference only when both flag bits are set.
#[test]
fn activate_22f0() {
    Diff::new(entry!(0x006e_22f0, requests::activate_22f0(Ptr, u32) -> bool))
        .common()
        .plain(0x006e_22f0)
        .inputs(&[Input::Of(&[0x14]), Input::Of(&[2, 3, 7])])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x0057_3170, |_, _| ret(1));
            let this = e.mem.alloc(0x3c);
            e.mem.set_u32(this, case.word(1));
            e.mem.set_u32(this + 0x38, 0x6600);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

/// The low two bits of the flags word both set.
#[test]
fn flags_2330() {
    Diff::new(entry!(0x006e_2330, requests::flags_2330(Ptr) -> bool))
        .common()
        .plain(0x006e_2330)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 7])])
        .setup(|e, case| {
            stand_ins(e);
            let this = e.mem.alloc(4);
            e.mem.set_u32(this, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

/// The unnamed object's save: flags, point, reference form id, location vtable slot 0.
#[test]
fn save_2350() {
    Diff::new(entry!(0x006e_2350, requests::save_2350(Ptr, u32)))
        .common()
        .goes_by_address(&[0x0086_5df0])
        .plain(0x006e_2350)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            stand_ins(e);
            e.register(0x0086_5e50, |_, _| Ret::default());
            e.register(0x0086_5df0, |_, _| Ret::default());
            e.register(VT_FN, |_, _| Ret::default());
            let this = e.mem.alloc(0x3c);
            e.mem.set_u32(this, 3);
            let vt = e.mem.alloc(8);
            e.mem.set_u32(vt, VT_FN);
            e.mem.set_u32(this + 4, vt);
            e.mem.set_u32(this + 0x38, 0x6600);
            vec![this, e.mem.alloc(0x40)]
        })
        .run()
        .assert_same();
}

/// The unnamed object's default constructor: location, point, flags and reference cleared.
#[test]
fn default_new_2210() {
    Diff::new(entry!(0x006e_2210, requests::default_new_2210(Ptr) -> Ptr))
        .common()
        .plain(0x006e_2210)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            stand_ins(e);
            vec![e.mem.alloc(0x40)]
        })
        .run()
        .assert_same();
}

/// The unnamed object's load: flags, point, form id looked up and cast, location vtable slot 4.
#[test]
fn load_23b0() {
    Diff::new(entry!(0x006e_23b0, requests::load_23b0(Ptr, u32)))
        .common()
        .goes_by_address(&[0x0048_39c0])
        .plain(0x006e_23b0)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            stand_ins(e);
            e.register(0x0086_4980, load_bytes);
            e.register(0x0086_48a0, |_, _| ret(0x777));
            e.register(VT_FN + 0x10, |_, _| Ret::default());
            let this = e.mem.alloc(0x40);
            let vt = e.mem.alloc(8);
            e.mem.set_u32(vt + 4, VT_FN + 0x10);
            e.mem.set_u32(this + 4, vt);
            let buffer = e.mem.alloc(0x40);
            e.mem.write(buffer, &[0xa5; 0x40]);
            vec![this, buffer]
        })
        .run()
        .assert_same();
}

/// The close-point request's constructor: base, vtable, the default distances (a plain float and a
/// signalling NaN, both quieted as the exe moves them through the x87).
#[test]
fn close_point_new() {
    for bits in [0x4300_0000u32, 0x7f80_0001] {
        Diff::new(entry!(
            0x006e_3f30,
            requests::close_point_new(Ptr<_>) -> Ptr<_>
        ))
        .common()
        .plain(0x006e_3f30)
        .inputs(&[Input::Word])
        .setup(move |e, _| {
            stand_ins(e);
            e.register(0x006e_2420, |_, _| Ret::default());
            e.map(0x0101_8000, 0x1000);
            e.mem.set_u32(0x0101_e704, bits);
            e.mem.set_u32(0x0101_8bfc, 0x4500_0000);
            vec![e.mem.alloc(0xb8)]
        })
        .run()
        .assert_same();
    }
}

/// The close-point request's deleting destructor frees only on bit 0 of the flags.
#[test]
fn close_point_delete() {
    Diff::new(entry!(
        0x006e_3f70,
        requests::close_point_delete(Ptr<_>, u32) -> Ptr<_>
    ))
    .common()
    .plain(0x006e_3f70)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x006d_ad70, |_, _| Ret::default());
        e.register(0x00aa_1460, |_, _| Ret::default());
        vec![e.mem.alloc(0xb8), case.word(1)]
    })
    .run()
    .assert_same();
}

/// The close-point request's copy constructor takes the distances through the getters.
#[test]
fn close_point_copy_new() {
    // Distinct min/max on the other, one case with a signalling NaN: swapping the two distances
    // must not pass. `this` starts filled with 0x6b6b6b6b.
    for (min, max) in [(0x4300_0000u32, 0x4500_0000), (0x7f80_0001, 0x4300_0000)] {
        Diff::new(entry!(
            0x006e_3fb0,
            requests::close_point_copy_new(Ptr<_>, Ptr<_>) -> Ptr<_>
        ))
        .common()
        .plain(0x006e_3fb0)
        .inputs(&[Input::Word, Input::Word])
        .setup(move |e, _| {
            stand_ins(e);
            e.register(0x006e_26a0, |_, _| Ret::default());
            let this = e.mem.alloc(0xb8);
            for i in 0..0xb8 / 4 {
                e.mem.set_u32(this + 4 * i, 0x6b6b_6b6b);
            }
            let other = e.mem.alloc(0xb8);
            e.mem.set_u32(other + 0xb0, min);
            e.mem.set_u32(other + 0xb4, max);
            vec![this, other]
        })
        .run()
        .assert_same();
    }
}

/// The close-point request's `CopyTo` passes the distances through the setters, quieted.
#[test]
fn close_point_copy_to() {
    for bits in [0x4300_0000u32, 0x7f80_0001] {
        Diff::new(entry!(
            0x006e_4030,
            requests::close_point_copy_to(Ptr<_>, Ptr<_>)
        ))
        .common()
        .plain(0x006e_4030)
        .inputs(&[Input::Word, Input::Word])
        .setup(move |e, _| {
            stand_ins(e);
            e.register(0x006e_2750, |_, _| Ret::default());
            e.register(0x0050_7610, |_, _| Ret::default());
            let this = e.mem.alloc(0xb8);
            e.mem.set_u32(this + 0xb0, bits);
            e.mem.set_u32(this + 0xb4, 0x4500_0000);
            vec![this, e.mem.alloc(0xb8)]
        })
        .run()
        .assert_same();
    }
}

/// The flee request's deleting destructor frees only on bit 0 of the flags.
#[test]
fn flee_delete() {
    Diff::new(entry!(0x006e_53c0, requests::flee_delete(Ptr, u32) -> Ptr))
        .common()
        .plain(0x006e_53c0)
        .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x006d_ad70, |_, _| Ret::default());
            e.register(0x00aa_1460, |_, _| Ret::default());
            vec![e.mem.alloc(0xb4), case.word(1)]
        })
        .run()
        .assert_same();
}

/// The flee request's constructor: base, vtable, the default flee distance (quieted).
#[test]
fn flee_new() {
    for bits in [0x4300_0000u32, 0x7f80_0001] {
        Diff::new(entry!(0x006e_5390, requests::flee_new(Ptr<_>) -> Ptr<_>))
            .common()
            .plain(0x006e_5390)
            .inputs(&[Input::Word])
            .setup(move |e, _| {
                stand_ins(e);
                e.register(0x006e_2420, |_, _| Ret::default());
                e.mem.set_u32(0x0101_e704, bits);
                vec![e.mem.alloc(0xb4)]
            })
            .run()
            .assert_same();
    }
}

/// The flee request's copy constructor takes the distance through the getter, stored as a float.
#[test]
fn flee_copy_new() {
    // A real distance on the other, one case a signalling NaN (quieted as the exe's FLD/FSTP
    // quiets it): copying 0 over it must not pass. `this` starts filled with 0x6b6b6b6b.
    for bits in [0x4300_0000u32, 0x7f80_0001] {
        Diff::new(entry!(
            0x006e_5400,
            requests::flee_copy_new(Ptr<_>, Ptr) -> Ptr<_>
        ))
        .common()
        .plain(0x006e_5400)
        .inputs(&[Input::Word, Input::Word])
        .setup(move |e, _| {
            stand_ins(e);
            e.register(0x006e_26a0, |_, _| Ret::default());
            let this = e.mem.alloc(0xb4);
            for i in 0..0xb4 / 4 {
                e.mem.set_u32(this + 4 * i, 0x6b6b_6b6b);
            }
            let other = e.mem.alloc(0xb4);
            e.mem.set_u32(other + 0xb0, bits);
            vec![this, other]
        })
        .run()
        .assert_same();
    }
}

/// The flee request's `CopyTo` copies the distance, quieted.
#[test]
fn flee_copy_to() {
    for bits in [0x4300_0000u32, 0x7f80_0001] {
        Diff::new(entry!(0x006e_5470, requests::flee_copy_to(Ptr<_>, Ptr)))
            .common()
            .plain(0x006e_5470)
            .inputs(&[Input::Word, Input::Word])
            .setup(move |e, _| {
                stand_ins(e);
                e.register(0x006e_2750, |_, _| Ret::default());
                let this = e.mem.alloc(0xb4);
                e.mem.set_u32(this + 0xb0, bits);
                vec![this, e.mem.alloc(0xb4)]
            })
            .run()
            .assert_same();
    }
}

/// The flee request's save: the base part, then the distance's 4 bytes.
#[test]
fn flee_save() {
    Diff::new(entry!(0x006e_54b0, requests::flee_save(Ptr<_>, u32)))
        .common()
        .plain(0x006e_54b0)
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, _| {
            stand_ins(e);
            e.register(0x006e_3230, |_, _| Ret::default());
            e.register(0x0086_5e50, |_, _| Ret::default());
            let this = e.mem.alloc(0xb4);
            e.mem.set_u32(this + 0xb0, 0x4300_0000);
            vec![this, e.mem.alloc(0x40)]
        })
        .run()
        .assert_same();
}

/// The flee request's load: the base part, then the distance's 4 bytes.
#[test]
fn flee_load() {
    Diff::new(entry!(0x006e_54e0, requests::flee_load(Ptr<_>, u32)))
        .common()
        .plain(0x006e_54e0)
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, _| {
            stand_ins(e);
            e.register(0x006e_34f0, |_, _| Ret::default());
            e.register(0x0086_4980, load_bytes);
            let this = e.mem.alloc(0xb4);
            let buffer = e.mem.alloc(0x40);
            e.mem.write(buffer, &[0xa5; 0x40]);
            vec![this, buffer]
        })
        .run()
        .assert_same();
}

/// A stand-in that hands out a fresh 0x28-byte location.
fn alloc_28(e: &mut Engine, _: &[u32]) -> Ret {
    ret(e.mem.alloc(0x28))
}

/// The hide request's deleting destructor frees only on bit 0 of the flags.
#[test]
fn hide_delete() {
    Diff::new(entry!(0x006e_55a0, requests::hide_delete(Ptr, u32) -> Ptr))
        .common()
        .plain(0x006e_55a0)
        .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x004f_f7e0, |_, _| Ret::default());
            e.register(0x006e_2620, |_, _| Ret::default());
            e.register(0x00aa_1460, |_, _| Ret::default());
            vec![e.mem.alloc(0xdc), case.word(1)]
        })
        .run()
        .assert_same();
}

/// The hide request's constructor: base, vtable, threat location, default distance (quieted), flag.
#[test]
fn hide_new() {
    for bits in [0x4300_0000u32, 0x7f80_0001] {
        Diff::new(entry!(0x006e_5510, requests::hide_new(Ptr<_>) -> Ptr<_>))
            .common()
            .plain(0x006e_5510)
            .inputs(&[Input::Word])
            .setup(move |e, _| {
                stand_ins(e);
                e.register(0x006e_2420, |_, _| Ret::default());
                e.register(0x006d_2c00, |_, _| Ret::default());
                e.mem.set_u32(0x0101_e704, bits);
                vec![e.mem.alloc(0xdc)]
            })
            .run()
            .assert_same();
    }
}

/// The hide request's destructor body: the threat location, then the request body.
#[test]
fn hide_dtor() {
    Diff::new(entry!(0x006e_55e0, requests::hide_dtor(Ptr<_>)))
        .common()
        .plain(0x006e_55e0)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            stand_ins(e);
            e.register(0x004f_f7e0, |_, _| Ret::default());
            e.register(0x006e_2620, |_, _| Ret::default());
            vec![e.mem.alloc(0xdc)]
        })
        .run()
        .assert_same();
}

/// The hide request's copy constructor: base copy, vtable, threat location assigned from the
/// other's, hide distance through the getter.
#[test]
fn hide_copy_new() {
    Diff::new(entry!(
        0x006e_5640,
        requests::hide_copy_new(Ptr<_>, Ptr) -> Ptr<_>
    ))
    .common()
    .plain(0x006e_5640)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, _| {
        stand_ins(e);
        e.register(0x006e_26a0, |_, _| Ret::default());
        e.register(0x006d_2c00, |_, _| Ret::default());
        e.register(0x0098_4230, alloc_28);
        e.register(0x0088_5bd0, |_, _| ret_f(2.5));
        vec![e.mem.alloc(0xdc), e.mem.alloc(0xdc)]
    })
    .run()
    .assert_same();
}

/// The hide request's `CopyTo`: base, threat location assigned, distance quieted.
#[test]
fn hide_copy_to() {
    for bits in [0x4300_0000u32, 0x7f80_0001] {
        Diff::new(entry!(0x006e_56f0, requests::hide_copy_to(Ptr<_>, Ptr)))
            .common()
            .plain(0x006e_56f0)
            .inputs(&[Input::Word, Input::Word])
            .setup(move |e, _| {
                stand_ins(e);
                e.register(0x006e_2750, |_, _| Ret::default());
                let this = e.mem.alloc(0xdc);
                e.mem.set_u32(this + 0xd8, bits);
                vec![this, e.mem.alloc(0xdc)]
            })
            .run()
            .assert_same();
    }
}

/// The hide request's save: base, threat location vtable slot 0, the distance.
#[test]
fn hide_save() {
    Diff::new(entry!(0x006e_5740, requests::hide_save(Ptr<_>, u32)))
        .common()
        .plain(0x006e_5740)
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, _| {
            stand_ins(e);
            e.register(0x006e_3230, |_, _| Ret::default());
            e.register(0x0086_5e50, |_, _| Ret::default());
            e.register(VT_FN, |_, _| Ret::default());
            let this = e.mem.alloc(0xdc);
            let vt = e.mem.alloc(8);
            e.mem.set_u32(vt, VT_FN);
            e.mem.set_u32(this + 0xb0, vt);
            e.mem.set_u32(this + 0xd8, 0x4300_0000);
            vec![this, e.mem.alloc(0x40)]
        })
        .run()
        .assert_same();
}

/// The hide request's load: base, threat location vtable slot 4, the distance.
#[test]
fn hide_load() {
    Diff::new(entry!(0x006e_5790, requests::hide_load(Ptr<_>, u32)))
        .common()
        .plain(0x006e_5790)
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, _| {
            stand_ins(e);
            e.register(0x006e_34f0, |_, _| Ret::default());
            e.register(0x0086_4980, load_bytes);
            e.register(VT_FN + 0x10, |_, _| Ret::default());
            let this = e.mem.alloc(0xdc);
            let vt = e.mem.alloc(8);
            e.mem.set_u32(vt + 4, VT_FN + 0x10);
            e.mem.set_u32(this + 0xb0, vt);
            let buffer = e.mem.alloc(0x40);
            e.mem.write(buffer, &[0xa5; 0x40]);
            vec![this, buffer]
        })
        .run()
        .assert_same();
}

/// The optimal-location request's deleting destructor frees only on bit 0 of the flags.
#[test]
fn opt_delete() {
    Diff::new(entry!(0x006e_5d70, requests::opt_delete(Ptr, u32) -> Ptr))
        .common()
        .plain(0x006e_5d70)
        .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x006d_ad70, |_, _| Ret::default());
            e.register(0x00aa_1460, |_, _| Ret::default());
            vec![e.mem.alloc(0xc0), case.word(1)]
        })
        .run()
        .assert_same();
}

/// The float setter at +0xB4 stores a signalling NaN quiet.
#[test]
fn opt_set_max() {
    Diff::new(entry!(0x006e_5ee0, requests::opt_set_max(Ptr, f32)))
        .common()
        .plain(0x006e_5ee0)
        .inputs(&[Input::Word, Input::Of(&[0x3f80_0000, 0x7f80_0001, 0])])
        .setup(|e, case| {
            stand_ins(e);
            vec![e.mem.alloc(0xc0), case.word(1)]
        })
        .run()
        .assert_same();
}

/// The optimal-location request's constructor: base, vtable, the four default distances (quieted).
#[test]
fn opt_new() {
    for bits in [0x4300_0000u32, 0x7f80_0001] {
        Diff::new(entry!(0x006e_5d10, requests::opt_new(Ptr<_>) -> Ptr<_>))
            .common()
            .plain(0x006e_5d10)
            .inputs(&[Input::Word])
            .setup(move |e, _| {
                stand_ins(e);
                e.register(0x006e_2420, |_, _| Ret::default());
                e.map(0x0101_8000, 0x1000);
                e.mem.set_u32(0x0101_e704, bits);
                e.mem.set_u32(0x0101_8bfc, 0x4500_0000);
                vec![e.mem.alloc(0xc0)]
            })
            .run()
            .assert_same();
    }
}

/// The optimal-location request's copy constructor takes the four distances through the getters.
#[test]
fn opt_copy_new() {
    // Distinct min/max on the other, one case with a signalling NaN: swapping the two distances
    // must not pass. `this` starts filled with 0x6b6b6b6b.
    for (min, max) in [(0x4300_0000u32, 0x4500_0000), (0x7f80_0001, 0x4300_0000)] {
        Diff::new(entry!(
            0x006e_5db0,
            requests::opt_copy_new(Ptr<_>, Ptr) -> Ptr<_>
        ))
        .common()
        .plain(0x006e_5db0)
        .inputs(&[Input::Word, Input::Word])
        .setup(move |e, _| {
            stand_ins(e);
            e.register(0x006e_26a0, |_, _| Ret::default());
            // `006d2c20`/`006d2c40` (the min/max distance getters) are pathing members now: they run
            // for real, reading the other's +0xb0/+0xb4.
            e.register(0x0048_ee50, |_, _| ret_f(3.5));
            e.register(0x0099_e040, |_, _| ret_f(4.5));
            let this = e.mem.alloc(0xc0);
            for i in 0..0xc0 / 4 {
                e.mem.set_u32(this + 4 * i, 0x6b6b_6b6b);
            }
            let other = e.mem.alloc(0xc0);
            e.mem.set_u32(other + 0xb0, min);
            e.mem.set_u32(other + 0xb4, max);
            vec![this, other]
        })
        .run()
        .assert_same();
    }
}

/// The optimal-location request's `CopyTo` passes the four distances through the setters, quieted.
#[test]
fn opt_copy_to() {
    for bits in [0x4300_0000u32, 0x7f80_0001] {
        Diff::new(entry!(0x006e_5e60, requests::opt_copy_to(Ptr<_>, Ptr)))
            .common()
            .plain(0x006e_5e60)
            .inputs(&[Input::Word, Input::Word])
            .setup(move |e, _| {
                stand_ins(e);
                e.register(0x006e_2750, |_, _| Ret::default());
                e.register(0x0050_7610, |_, _| Ret::default());
                e.register(0x006e_4320, |_, _| Ret::default());
                let this = e.mem.alloc(0xc0);
                e.mem.set_u32(this + 0xb0, 0x4300_0000);
                e.mem.set_u32(this + 0xb4, bits);
                e.mem.set_u32(this + 0xb8, 0x4400_0000);
                e.mem.set_u32(this + 0xbc, 0x4500_0000);
                vec![this, e.mem.alloc(0xc0)]
            })
            .run()
            .assert_same();
    }
}

/// The optimal-location request's save: the base part, then the two distances.
#[test]
fn opt_save() {
    Diff::new(entry!(0x006e_5f00, requests::opt_save(Ptr<_>, u32)))
        .common()
        .plain(0x006e_5f00)
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, _| {
            stand_ins(e);
            e.register(0x006e_3230, |_, _| Ret::default());
            e.register(0x0086_5e50, |_, _| Ret::default());
            vec![e.mem.alloc(0xc0), e.mem.alloc(0x40)]
        })
        .run()
        .assert_same();
}

/// The optimal-location request's load: the base part, then the two distances.
#[test]
fn opt_load() {
    Diff::new(entry!(0x006e_5f50, requests::opt_load(Ptr<_>, u32)))
        .common()
        .plain(0x006e_5f50)
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, _| {
            stand_ins(e);
            e.register(0x006e_34f0, |_, _| Ret::default());
            e.register(0x0086_4980, load_bytes);
            let buffer = e.mem.alloc(0x40);
            e.mem.write(buffer, &[0xa5; 0x40]);
            vec![e.mem.alloc(0xc0), buffer]
        })
        .run()
        .assert_same();
}

/// The sized init zeroes the header, reserves `max(reserve, size)` and fills `size` 0x1c-byte
/// elements.
#[test]
fn init_1c() {
    Diff::new(entry!(0x006b_fe70, arrays::init_1c(Ptr<_>, u32, u32)))
        .common()
        .plain(0x006b_fe70)
        .inputs(&[Input::Of(&[0, 4, 8]), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x0062_40d0, |_, _| Ret::default());
            let a = array(e, 0x6b6b_6b6b, 0x6b6b_6b6b, 0x6b6b_6b6b);
            vec![a, case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

/// The obstacle vertex array's destructor body: the `0106c324` vtable, then `006b3eb0(this, 0, 0)`.
#[test]
fn obstacle_vertex_array_dtor() {
    Diff::new(entry!(
        0x006b_ff00,
        arrays::obstacle_vertex_array_dtor(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .plain(0x006b_ff00)
    .inputs(&[Input::Word])
    .setup(|e, _| {
        stand_ins(e);
        vec![e.mem.alloc(0x10)]
    })
    .run()
    .assert_same();
}

/// The obstacle edge array's destructor body: the `0106c34c` vtable, then `006b3eb0(this, 0, 0)`.
#[test]
fn obstacle_edge_array_dtor() {
    Diff::new(entry!(
        0x006b_ff30,
        arrays::obstacle_edge_array_dtor(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .plain(0x006b_ff30)
    .inputs(&[Input::Word])
    .setup(|e, _| {
        stand_ins(e);
        vec![e.mem.alloc(0x10)]
    })
    .run()
    .assert_same();
}

/// The 0x1c-byte array's push grows through slot 1 with capacity 4 when empty, else takes the next
/// capacity and grows through `006bff60`; the old size is returned either way.
#[test]
fn push_bfd40() {
    Diff::new(entry!(0x006b_fd40, arrays::push_bfd40(Ptr<_>) -> u32))
        .common()
        .goes_by_address(&[0x00ec_7230])
        .plain(0x006b_fd40)
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 4])])
        .setup(|e, case| {
            stand_ins(e);
            e.map(0x3000_0000, 0x1000);
            e.mem.set_u32(0x3000_0000, case.word(0));
            e.register(0x0043_8b90, |e, _| ret(e.mem.u32(0x3000_0000)));
            e.register(0x009a_3910, |_, _| ret(8));
            e.register(0x00ec_7230, memmove);
            e.map(0x2000, 0x1000);
            for i in 0..0x400 {
                e.mem.set_u32(0x2000 + 4 * i, 0x1c1c_0000 + i);
            }
            let capacity = case.word(1);
            let a = array(e, u32::from(capacity > 0) * 0x2000, 2, capacity);
            vec![a]
        })
        .run()
        .assert_same();
}

/// The 0x1c-byte construct loop skips a refused placement new.
#[test]
fn construct_1c() {
    Diff::new(entry!(0x006b_fdd0, arrays::construct_1c(Ptr, u32, u32)))
        .common()
        .plain(0x006b_fdd0)
        .inputs(&[
            Input::Word,
            Input::Of(&[0x4000, 0x5000]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x0062_40d0, |_, _| Ret::default());
            vec![case.word(0), case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

/// The 0x1c-byte array's grow: allocate, reallocate through slot 0xc, or allocate and move.
#[test]
fn grow_bff60() {
    Diff::new(entry!(0x006b_ff60, arrays::grow_bff60(Ptr<_>, u32, u32)))
        .common()
        .goes_by_address(&[0x00ec_7230])
        .plain(0x006b_ff60)
        .inputs(&[
            Input::Of(&[0, 0x2000]),
            Input::Of(&[0, 4, 6]),
            Input::Of(&[0, 2, 4]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x00ec_7230, memmove);
            e.map(0x2000, 0x1000);
            for i in 0..0x400 {
                e.mem.set_u32(0x2000 + 4 * i, 0x1c1c_0000 + i);
            }
            let a = array(e, case.word(0), 3, case.word(1));
            vec![a, case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

/// The 0x1c-byte element move: forward, backward, equal and zero count.
#[test]
fn move_c0010() {
    Diff::new(entry!(0x006c_0010, arrays::move_c0010(Ptr, u32, u32, u32)))
        .common()
        .goes_by_address(&[0x00ec_7230])
        .plain(0x006c_0010)
        .inputs(&[
            Input::Word,
            Input::Of(&[0x3000, 0x4000]),
            Input::Of(&[0x3000, 0x4000, 0x5000]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x00ec_7230, memmove);
            for page in [0x3000u32, 0x4000, 0x5000] {
                e.map(page, 0x1000);
                for i in 0..0x400 {
                    e.mem.set_u32(page + 4 * i, 0x1c1c_0000 + page + i);
                }
            }
            vec![case.word(0), case.word(1), case.word(2), case.word(3)]
        })
        .run()
        .assert_same();
}

/// The 0x30-byte destroy loop runs `006d0510(element, 0)` on each.
#[test]
fn destruct_fe30() {
    Diff::new(entry!(0x006c_fe30, arrays::destruct_fe30(Ptr, u32, u32)))
        .common()
        .plain(0x006c_fe30)
        .inputs(&[
            Input::Word,
            Input::Of(&[0x4000, 0x5000]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x004f_f7e0, |_, _| Ret::default());
            vec![case.word(0), case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

/// The 0x30-byte array's grow: allocate, reallocate through slot 0xc, or allocate and move.
#[test]
fn grow_fe70() {
    Diff::new(entry!(0x006c_fe70, arrays::grow_fe70(Ptr<_>, u32, u32)))
        .common()
        .goes_by_address(&[0x00ec_7230])
        .plain(0x006c_fe70)
        .inputs(&[
            Input::Of(&[0, 0x2000]),
            Input::Of(&[0, 4, 6]),
            Input::Of(&[0, 2, 4]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x00ec_7230, memmove);
            e.map(0x2000, 0x1000);
            for i in 0..0x400 {
                e.mem.set_u32(0x2000 + 4 * i, 0x3030_0000 + i);
            }
            let a = array(e, case.word(0), 3, case.word(1));
            vec![a, case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

/// The 0x3c-byte destroy loop runs `006d0510(element, 0)` on each.
#[test]
fn destruct_ff20() {
    Diff::new(entry!(0x006c_ff20, arrays::destruct_ff20(Ptr, u32, u32)))
        .common()
        .plain(0x006c_ff20)
        .inputs(&[
            Input::Word,
            Input::Of(&[0x4000, 0x5000]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x004f_f7e0, |_, _| Ret::default());
            vec![case.word(0), case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

/// The `PathingLocation` construct loop skips a refused placement new.
#[test]
fn construct_d00a0() {
    Diff::new(entry!(0x006d_00a0, arrays::construct_d00a0(Ptr, u32, u32)))
        .common()
        .plain(0x006d_00a0)
        .inputs(&[
            Input::Word,
            Input::Of(&[0, 0x4000, 0x5000]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            // The placement new (`006e6da0`, a pathing member now) runs for real: map the pages
            // the placed addresses land in.
            e.mem.map(0, 0x1000);
            e.mem.map(0x4000, 0x8000);
            vec![case.word(0), case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

/// The `PathingLocation` array's sized init reserves `max(size, used)` and constructs `used`.
#[test]
fn init_d0140() {
    Diff::new(entry!(0x006d_0140, arrays::init_d0140(Ptr<_>, u32, u32)))
        .common()
        .plain(0x006d_0140)
        .inputs(&[Input::Of(&[0, 4, 8]), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            stand_ins(e);
            let a = array(e, 0x6b6b_6b6b, 0x6b6b_6b6b, 0x6b6b_6b6b);
            vec![a, case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

/// The `PathingLocation` array's `set_size`: empty, grow with construct, shrink with destroy and
/// optional reallocation.
#[test]
fn set_size_cff60() {
    Diff::new(entry!(0x006c_ff60, arrays::set_size_cff60(Ptr<_>, u32, u8)))
        .common()
        .plain(0x006c_ff60)
        .inputs(&[
            Input::Of(&[0, 2, 6, 9]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 4, 8]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x005e_fa80, |_, _| Ret::default());
            e.register(0x004f_f7e0, |_, _| Ret::default());
            e.map(0x2000, 0x1000);
            for i in 0..0x400 {
                e.mem.set_u32(0x2000 + 4 * i, 0x2828_0000 + i);
            }
            let capacity = case.word(2);
            let (data, size) = if capacity == 0 { (0, 0) } else { (0x2000, 3) };
            let a = array(e, data, size, capacity);
            vec![a, case.word(0), case.word(1) & 1]
        })
        .run()
        .assert_same();
}

/// The 0x18-byte array's `set_size`: empty through `008454f0`, grow through `006d0680`.
#[test]
fn set_size_d01d0() {
    Diff::new(entry!(0x006d_01d0, arrays::set_size_d01d0(Ptr<_>, u32, u8)))
        .common()
        .goes_by_address(&[0x00ec_7230])
        // The empty path's `typed_call!` at `008454f0` (dispatch family) goes by address.
        .goes_by_address(&[0x0084_54f0])
        .plain(0x006d_01d0)
        .inputs(&[
            Input::Of(&[0, 2, 6, 9]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 4, 8]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x0072_ba80, |_, _| Ret::default());
            e.register(0x00ec_7230, memmove);
            e.map(0x2000, 0x1000);
            for i in 0..0x400 {
                e.mem.set_u32(0x2000 + 4 * i, 0x1818_0000 + i);
            }
            let capacity = case.word(2);
            let (data, size) = if capacity == 0 { (0, 0) } else { (0x2000, 3) };
            let a = array(e, data, size, capacity);
            vec![a, case.word(0), case.word(1) & 1]
        })
        .run()
        .assert_same();
}

/// The `BSSimpleArray<PathingNode*,1024>` constructor: vtable `0106cc14`, then `006b3eb0(this, 0, 0)`.
#[test]
fn node_array_new() {
    Diff::new(entry!(
        0x006d_c100,
        arrays::node_array_new(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .plain(0x006d_c100)
    .inputs(&[Input::Word])
    .setup(|e, _| {
        stand_ins(e);
        vec![e.mem.alloc(0x10)]
    })
    .run()
    .assert_same();
}

/// The 0x20-byte construct loop skips a refused placement new.
#[test]
fn construct_dc130() {
    Diff::new(entry!(0x006d_c130, arrays::construct_dc130(Ptr, Ptr, u32)))
        .common()
        .plain(0x006d_c130)
        .inputs(&[
            Input::Word,
            Input::Of(&[0x4000, 0x5000]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x006d_4550, |_, _| Ret::default());
            vec![case.word(0), case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

/// The sized init reserves `max(capacity, count)` 0x20-byte elements and constructs `count`.
#[test]
fn init_dc1d0() {
    Diff::new(entry!(0x006d_c1d0, arrays::init_dc1d0(Ptr<_>, u32, u32)))
        .common()
        .plain(0x006d_c1d0)
        .inputs(&[Input::Of(&[0, 4, 8]), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x006d_4550, |_, _| Ret::default());
            let a = array(e, 0x6b6b_6b6b, 0x6b6b_6b6b, 0x6b6b_6b6b);
            vec![a, case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

/// The add-slot grows through slot 1 with capacity 4 when empty, else takes the next capacity and
/// resizes through `006d0680`; the old size is returned either way.
#[test]
fn add_slot_dc260() {
    Diff::new(entry!(0x006d_c260, arrays::add_slot_dc260(Ptr<_>) -> u32))
        .common()
        .goes_by_address(&[0x00ec_7230])
        .plain(0x006d_c260)
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 4])])
        .setup(|e, case| {
            stand_ins(e);
            e.map(0x3000_0000, 0x1000);
            e.mem.set_u32(0x3000_0000, case.word(0));
            e.register(0x0043_8b90, |e, _| ret(e.mem.u32(0x3000_0000)));
            e.register(0x009a_3910, |_, _| ret(8));
            e.register(0x00ec_7230, memmove);
            e.map(0x2000, 0x1000);
            for i in 0..0x400 {
                e.mem.set_u32(0x2000 + 4 * i, 0x2020_0000 + i);
            }
            let capacity = case.word(1);
            let a = array(e, u32::from(capacity > 0) * 0x2000, 2, capacity);
            vec![a]
        })
        .run()
        .assert_same();
}

/// The `BSSimpleArray<float,1024>` constructor: vtable `0106cc64`, then `006b3eb0(this, 0, 0)`.
#[test]
fn float_array_new() {
    Diff::new(entry!(
        0x006d_c2f0,
        arrays::float_array_new(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .plain(0x006d_c2f0)
    .inputs(&[Input::Word])
    .setup(|e, _| {
        stand_ins(e);
        vec![e.mem.alloc(0x10)]
    })
    .run()
    .assert_same();
}

/// The float push: the slot from `00761540`, initialized by `00726bf0`, then the value copied
/// quieted.
#[test]
fn push_float() {
    Diff::new(entry!(0x006d_c320, arrays::push_float(Ptr<_>, Ptr) -> u32))
        .common()
        .goes_by_address(&[0x0072_6bf0])
        .plain(0x006d_c320)
        .inputs(&[Input::Of(&[0x3f80_0000, 0x7f80_0001])])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x0076_1540, |_, _| ret(3));
            e.register(0x0072_6bf0, |_, _| Ret::default());
            e.map(0x2000, 0x1000);
            let a = array(e, 0x2000, 2, 8);
            let value = e.mem.alloc(4);
            e.mem.set_u32(value, case.word(0));
            vec![a, value]
        })
        .run()
        .assert_same();
}

/// The `BSSimpleArray<CrossedTriangle,1024>` constructor: vtable `0106cc8c`, then `006dc440(this, 0, 0)`.
#[test]
fn crossed_triangle_array_new() {
    Diff::new(entry!(
        0x006d_c370,
        arrays::crossed_triangle_array_new(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .plain(0x006d_c370)
    .inputs(&[Input::Word])
    .setup(|e, _| {
        stand_ins(e);
        vec![e.mem.alloc(0x10)]
    })
    .run()
    .assert_same();
}

/// The 8-byte construct loop skips a refused placement new.
#[test]
fn construct_dc3a0() {
    Diff::new(entry!(0x006d_c3a0, arrays::construct_dc3a0(Ptr, Ptr, u32)))
        .common()
        .plain(0x006d_c3a0)
        .inputs(&[
            Input::Word,
            Input::Of(&[0x4000, 0x5000]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            vec![case.word(0), case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

/// The sized init reserves `max(capacity, count)` 8-byte elements and constructs `count`.
#[test]
fn init_dc440() {
    Diff::new(entry!(0x006d_c440, arrays::init_dc440(Ptr<_>, u32, u32)))
        .common()
        .plain(0x006d_c440)
        .inputs(&[Input::Of(&[0, 4, 8]), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            stand_ins(e);
            let a = array(e, 0x6b6b_6b6b, 0x6b6b_6b6b, 0x6b6b_6b6b);
            vec![a, case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

/// The scalar deleting destructor frees only on bit 0 of the flags.
#[test]
fn element_dc4d0_delete() {
    Diff::new(entry!(0x006d_c4d0, arrays::element_dc4d0_delete(Ptr, u32) -> Ptr))
        .common()
        .plain(0x006d_c4d0)
        .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x0040_1030, |_, _| Ret::default());
            vec![e.mem.alloc(0x20), case.word(1)]
        })
        .run()
        .assert_same();
}

/// The add-slot grows through slot 1 with capacity 4 when empty, else takes the next capacity and
/// resizes through `006dbfc0`; the old size is returned either way.
#[test]
fn add_slot_dc500() {
    Diff::new(entry!(0x006d_c500, arrays::add_slot_dc500(Ptr<_>) -> u32))
        .common()
        .goes_by_address(&[0x00ec_7230])
        .plain(0x006d_c500)
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 4])])
        .setup(|e, case| {
            stand_ins(e);
            e.map(0x3000_0000, 0x1000);
            e.mem.set_u32(0x3000_0000, case.word(0));
            e.register(0x0043_8b90, |e, _| ret(e.mem.u32(0x3000_0000)));
            e.register(0x009a_3910, |_, _| ret(8));
            e.register(0x00ec_7230, memmove);
            e.map(0x2000, 0x1000);
            for i in 0..0x400 {
                e.mem.set_u32(0x2000 + 4 * i, 0x5454_0000 + i);
            }
            let capacity = case.word(1);
            let a = array(e, u32::from(capacity > 0) * 0x2000, 2, capacity);
            vec![a]
        })
        .run()
        .assert_same();
}

/// The 12-byte-element array's grow: allocate, reallocate through slot 0xc, or allocate and move.
#[test]
fn grow_dc590() {
    Diff::new(entry!(0x006d_c590, arrays::grow_dc590(Ptr<_>, u32, u32)))
        .common()
        .goes_by_address(&[0x00ec_7230])
        .plain(0x006d_c590)
        .inputs(&[
            Input::Of(&[0, 0x2000]),
            Input::Of(&[0, 4, 6]),
            Input::Of(&[0, 2, 4]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x00ec_7230, memmove);
            e.map(0x2000, 0x1000);
            for i in 0..0x400 {
                e.mem.set_u32(0x2000 + 4 * i, 0x0c0c_0000 + i);
            }
            let a = array(e, case.word(0), 3, case.word(1));
            vec![a, case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

/// The 0x20-byte element move: forward, backward, equal and zero count.
#[test]
fn move_dc640() {
    Diff::new(entry!(0x006d_c640, arrays::move_dc640(Ptr, u32, u32, u32)))
        .common()
        .goes_by_address(&[0x00ec_7230])
        .plain(0x006d_c640)
        .inputs(&[
            Input::Word,
            Input::Of(&[0x3000, 0x4000]),
            Input::Of(&[0x3000, 0x4000, 0x5000]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x00ec_7230, memmove);
            for page in [0x3000u32, 0x4000, 0x5000] {
                e.map(page, 0x1000);
                for i in 0..0x400 {
                    e.mem.set_u32(page + 4 * i, 0x2020_0000 + page + i);
                }
            }
            vec![case.word(0), case.word(1), case.word(2), case.word(3)]
        })
        .run()
        .assert_same();
}

/// The 0xc-byte element move: forward, backward, equal and zero count.
#[test]
fn move_dc6e0() {
    Diff::new(entry!(0x006d_c6e0, arrays::move_dc6e0(Ptr, u32, u32, u32)))
        .common()
        .goes_by_address(&[0x00ec_7230])
        .plain(0x006d_c6e0)
        .inputs(&[
            Input::Word,
            Input::Of(&[0x3000, 0x4000]),
            Input::Of(&[0x3000, 0x4000, 0x5000]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x00ec_7230, memmove);
            for page in [0x3000u32, 0x4000, 0x5000] {
                e.map(page, 0x1000);
                for i in 0..0x400 {
                    e.mem.set_u32(page + 4 * i, 0x0c0c_0000 + page + i);
                }
            }
            vec![case.word(0), case.word(1), case.word(2), case.word(3)]
        })
        .run()
        .assert_same();
}

/// The covered-move request's constructor: base, vtable, the two points, the two arrays, the
/// attacker fields, the default points, the flags and the null pointers.
#[test]
fn cm_new() {
    Diff::new(entry!(
        0x006e_4a50,
        covered_move::covered_move_new(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .plain(0x006e_4a50)
    .inputs(&[Input::Word])
    .setup(|e, _| {
        stand_ins(e);
        e.register(0x006e_2420, |_, _| Ret::default());
        e.register(0x0043_8660, |_, _| Ret::default());
        e.register(0x0049_f1c0, |_, _| Ret::default());
        e.map(0x011f_4000, 0x1000);
        for word in 0..3 {
            e.mem.set_u32(0x011f_426c + 4 * word, 0x4141_0000 + word);
        }
        vec![e.mem.alloc(0x10c)]
    })
    .run()
    .assert_same();
}

/// The `GetType` vtable slot: 8.
#[test]
fn cm_get_type() {
    Diff::new(entry!(
        0x006e_4ba0,
        covered_move::get_type_4ba0(Ptr<_>) -> u32
    ))
    .common()
    .plain(0x006e_4ba0)
    .inputs(&[Input::Word])
    .setup(|e, _| {
        stand_ins(e);
        vec![e.mem.alloc(0x10c)]
    })
    .run()
    .assert_same();
}

/// The covered-move request's scalar deleting destructor: the destructor, then the sized delete
/// when bit 0 of the flags is set; the two pointers vary.
#[test]
fn cm_delete() {
    Diff::new(entry!(
        0x006e_4bb0,
        covered_move::covered_move_delete(Ptr<_>, u32) -> Ptr<_>
    ))
    .common()
    .plain(0x006e_4bb0)
    .inputs(&[
        Input::Word,
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 0x5000]),
        Input::Of(&[0, 0x6000]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x0049_f1f0, |_, _| Ret::default());
        e.register(0x0043_8690, |_, _| Ret::default());
        e.register(0x006e_2620, |_, _| Ret::default());
        e.register(0x006d_ae90, |_, _| Ret::default());
        e.register(0x0040_1030, |_, _| Ret::default());
        e.register(0x00aa_1460, |_, _| Ret::default());
        let this = e.mem.alloc(0x10c);
        e.mem.set_u32(this + 0x104, case.word(2));
        e.mem.set_u32(this + 0x108, case.word(3));
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

/// The covered-move request's destructor: the vtable, the two pointers deleted when set, both
/// arrays destroyed, the base teardown.
#[test]
fn cm_dtor() {
    Diff::new(entry!(0x006e_4bf0, covered_move::covered_move_dtor(Ptr<_>)))
        .common()
        .plain(0x006e_4bf0)
        .inputs(&[
            Input::Word,
            Input::Of(&[0, 0x5000]),
            Input::Of(&[0, 0x6000]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x0049_f1f0, |_, _| Ret::default());
            e.register(0x0043_8690, |_, _| Ret::default());
            e.register(0x006e_2620, |_, _| Ret::default());
            e.register(0x006d_ae90, |_, _| Ret::default());
            e.register(0x0040_1030, |_, _| Ret::default());
            let this = e.mem.alloc(0x10c);
            e.mem.set_u32(this + 0x104, case.word(1));
            e.mem.set_u32(this + 0x108, case.word(2));
            vec![this]
        })
        .run()
        .assert_same();
}

/// The cover-search-info scalar deleting destructor: `006e4d00`, then `operator delete` on bit 0.
#[test]
fn cm_search_info_delete() {
    Diff::new(entry!(
        0x006e_4cd0,
        covered_move::search_info_delete(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006e_4cd0)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x006d_ae90, |_, _| Ret::default());
        e.register(0x0040_1030, |_, _| Ret::default());
        vec![e.mem.alloc(0x30), case.word(1)]
    })
    .run()
    .assert_same();
}

/// The cover-search-info member teardown: `006dae90` on `this + 0x20`.
#[test]
fn cm_search_info_dtor() {
    Diff::new(entry!(0x006e_4d00, covered_move::search_info_dtor(Ptr)))
        .common()
        .plain(0x006e_4d00)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            stand_ins(e);
            e.register(0x006d_ae90, |_, _| Ret::default());
            vec![e.mem.alloc(0x30)]
        })
        .run()
        .assert_same();
}

/// The covered-move request's copy constructor: base copy, members, then the source's `CopyTo`.
#[test]
fn cm_copy_new() {
    Diff::new(entry!(
        0x006e_4d20,
        covered_move::covered_move_copy_new(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .common()
    // The location-index setter `00705b10` (interface family) goes by address.
    .goes_by_address(&[0x0070_5b10])
    .plain(0x006e_4d20)
    .inputs(&[Input::Word, Input::Word, Input::Of(&[0, 1])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x006e_26a0, |_, _| Ret::default());
        e.register(0x0043_8660, |_, _| Ret::default());
        e.register(0x0049_f1c0, |_, _| Ret::default());
        e.register(0x006e_2750, |_, _| Ret::default());
        e.register(0x0050_7610, |_, _| Ret::default());
        e.register(0x006e_4320, |_, _| Ret::default());
        e.register(0x0050_76c0, |_, _| Ret::default());
        e.register(0x006d_30b0, |_, _| Ret::default());
        e.register(0x0061_3fb0, |_, _| Ret::default());
        e.register(0x0069_cfe0, |_, _| Ret::default());
        e.register(0x006f_2290, |_, _| Ret::default());
        e.map(0x011f_4000, 0x1000);
        for word in 0..3 {
            e.mem.set_u32(0x011f_426c + 4 * word, 0x4242_0000 + word);
        }
        let source = e.mem.alloc(0x10c);
        e.mem.set_u8(source + 0xe0, case.word(2) as u8);
        vec![e.mem.alloc(0x10c), source]
    })
    .run()
    .assert_same();
}

/// The covered-move request's `CopyTo`: the base, the five attacker floats quieted, the location
/// index, the cover location, the target location or its reset, `bFinished`, both arrays.
#[test]
fn cm_copy_to() {
    Diff::new(entry!(
        0x006e_4dd0,
        covered_move::covered_move_copy_to(Ptr<_>, Ptr<_>)
    ))
    .common()
    // The location-index setter `00705b10` (interface family) goes by address.
    .goes_by_address(&[0x0070_5b10])
    .plain(0x006e_4dd0)
    .inputs(&[Input::Word, Input::Word, Input::Of(&[0, 1])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x006e_2750, |_, _| Ret::default());
        e.register(0x0050_7610, |_, _| Ret::default());
        e.register(0x006e_4320, |_, _| Ret::default());
        e.register(0x0050_76c0, |_, _| Ret::default());
        e.register(0x006d_30b0, |_, _| Ret::default());
        e.register(0x0061_3fb0, |_, _| Ret::default());
        e.register(0x0069_cfe0, |_, _| Ret::default());
        e.register(0x006f_2290, |_, _| Ret::default());
        e.map(0x011f_4000, 0x1000);
        for word in 0..3 {
            e.mem.set_u32(0x011f_426c + 4 * word, 0x4343_0000 + word);
        }
        e.map(0x2000, 0x1000);
        e.map(0x3000, 0x1000);
        e.map(0x4000, 0x1000);
        let this = e.mem.alloc(0x10c);
        for offset in [0xb0u32, 0xb4, 0xb8, 0xbc, 0xc0] {
            e.mem.set_u32(this + offset, 0x7f80_0001);
        }
        e.mem.set_u32(this + 0xc4, 7);
        e.mem.set_u8(this + 0xe0, case.word(2) as u8);
        e.mem.set_u8(this + 0xe1, 1);
        // The two arrays are embedded at +0xe4 and +0xf4 (vtable, data, size, capacity), with
        // 2 and 1 entries: the copy loops run.
        embed_array(e, this + 0xe4, 0x2000, 2, 8);
        e.mem.set_u32(0x2000, 0x6161_0000);
        e.mem.set_u32(0x2004, 0x6262_0000);
        embed_array(e, this + 0xf4, 0x3000, 1, 4);
        for word in 0..3 {
            e.mem.set_u32(0x3000 + 4 * word, 0x6363_0000 + word);
        }
        let dest = e.mem.alloc(0x10c);
        embed_array(e, dest + 0xe4, 0x4000, 0, 8);
        embed_array(e, dest + 0xf4, 0x3000, 0, 4);
        vec![this, dest]
    })
    .run()
    .assert_same();
}

/// The attacker-height setter: stored through the x87 stack, so a signalling NaN is quieted.
#[test]
fn cm_set_height() {
    Diff::new(entry!(
        0x006e_4ef0,
        covered_move::set_height_4ef0(Ptr<_>, f32)
    ))
    .common()
    .plain(0x006e_4ef0)
    .inputs(&[Input::Word, Input::Of(&[0x3f80_0000, 0x7f80_0001, 0])])
    .setup(|e, case| {
        stand_ins(e);
        vec![e.mem.alloc(0x10c), case.word(1)]
    })
    .run()
    .assert_same();
}

/// The target-location setter: three words copied, `bHasTargetLocation` set.
#[test]
fn cm_set_target() {
    Diff::new(entry!(
        0x006e_4f10,
        covered_move::set_target_4f10(Ptr<_>, Ptr)
    ))
    .common()
    .plain(0x006e_4f10)
    .inputs(&[Input::Word, Input::Of(&[0x4000, 0x5000])])
    .setup(|e, case| {
        stand_ins(e);
        e.map(case.word(1), 0x1000);
        for word in 0..3 {
            e.mem.set_u32(case.word(1) + 4 * word, 0x5151_0000 + word);
        }
        vec![e.mem.alloc(0x10c), case.word(1)]
    })
    .run()
    .assert_same();
}

/// The target-location reset: the default point copied, `bHasTargetLocation` cleared.
#[test]
fn cm_reset_target() {
    Diff::new(entry!(0x006e_4f50, covered_move::reset_target_4f50(Ptr<_>)))
        .common()
        .plain(0x006e_4f50)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            stand_ins(e);
            e.map(0x011f_4000, 0x1000);
            for word in 0..3 {
                e.mem.set_u32(0x011f_426c + 4 * word, 0x4444_0000 + word);
            }
            vec![e.mem.alloc(0x10c)]
        })
        .run()
        .assert_same();
}

/// The address of `UnreachableCoverLocations`.
#[test]
fn cm_unreachable_array() {
    Diff::new(entry!(
        0x006e_4f90,
        covered_move::unreachable_array_4f90(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .plain(0x006e_4f90)
    .inputs(&[Input::Word])
    .setup(|e, _| {
        stand_ins(e);
        vec![e.mem.alloc(0x10c)]
    })
    .run()
    .assert_same();
}

/// The address of `TargetLocations`.
#[test]
fn cm_target_array() {
    Diff::new(entry!(
        0x006e_4fb0,
        covered_move::target_array_4fb0(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .plain(0x006e_4fb0)
    .inputs(&[Input::Word])
    .setup(|e, _| {
        stand_ins(e);
        vec![e.mem.alloc(0x10c)]
    })
    .run()
    .assert_same();
}

/// The covered-move request's save: the base, the fields, both locations and the flag, then each
/// array's size and elements.
#[test]
fn cm_save() {
    Diff::new(entry!(
        0x006e_4fd0,
        covered_move::save_game_4fd0(Ptr<_>, Ptr)
    ))
    .common()
    .plain(0x006e_4fd0)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, _| {
        stand_ins(e);
        e.register(0x006e_3230, |_, _| Ret::default());
        e.register(0x0086_5e50, |_, _| Ret::default());
        e.register(0x0086_5f60, |_, _| Ret::default());
        e.map(0x2000, 0x1000);
        e.map(0x3000, 0x1000);
        let this = e.mem.alloc(0x10c);
        // The two arrays are embedded at +0xe4 and +0xf4 (vtable, data, size, capacity), with
        // 2 and 1 entries: the save loops run.
        embed_array(e, this + 0xe4, 0x2000, 2, 8);
        e.mem.set_u32(0x2000, 0x6161_0000);
        e.mem.set_u32(0x2004, 0x6262_0000);
        embed_array(e, this + 0xf4, 0x3000, 1, 4);
        for word in 0..3 {
            e.mem.set_u32(0x3000 + 4 * word, 0x6363_0000 + word);
        }
        vec![this, e.mem.alloc(0x40)]
    })
    .run()
    .assert_same();
}

/// The covered-move request's load: the base, the fields, then each array's size and elements.
#[test]
fn cm_load() {
    Diff::new(entry!(
        0x006e_51a0,
        covered_move::load_game_51a0(Ptr<_>, Ptr)
    ))
    .common()
    .plain(0x006e_51a0)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, _| {
        stand_ins(e);
        e.register(0x006e_34f0, |_, _| Ret::default());
        e.register(0x0086_4980, |_, _| Ret::default());
        e.register(0x0086_4a60, |_, _| ret(2));
        e.register(0x006f_2290, |_, _| Ret::default());
        e.register(0x0069_cea0, |_, _| Ret::default());
        e.map(0x2000, 0x1000);
        e.map(0x3000, 0x1000);
        let this = e.mem.alloc(0x10c);
        let unreachable = array(e, 0x2000, 0, 8);
        e.mem.set_u32(this + 0xe4, unreachable);
        let targets = array(e, 0x3000, 0, 4);
        e.mem.set_u32(this + 0xf4, targets);
        vec![this, e.mem.alloc(0x40)]
    })
    .run()
    .assert_same();
}

/// `BSSimpleArray<unsigned int,1024>::CopyTo`: `dest` sized, each word copied into its element.
#[test]
fn cm_uint_array_copy_to() {
    Diff::new(entry!(
        0x006e_5330,
        covered_move::uint_array_copy_to(Ptr<_>, Ptr<_>)
    ))
    .common()
    .plain(0x006e_5330)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, _| {
        stand_ins(e);
        e.register(0x006f_2290, |_, _| Ret::default());
        e.map(0x2000, 0x1000);
        e.map(0x3000, 0x1000);
        for i in 0..0x400 {
            e.mem.set_u32(0x2000 + 4 * i, 0x7777_0000 + i);
        }
        vec![array(e, 0x2000, 3, 8), array(e, 0x3000, 0, 8)]
    })
    .run()
    .assert_same();
}

/// The `BSSimpleArray<AvoidNode>` destructor body: the vtable, then `008454f0(this, 1)`.
#[test]
fn sm_avoid_dtor_2e00() {
    Diff::new(entry!(0x006f_2e00, smoother::avoid_array_dtor_2e00(Ptr)))
        .common()
        // The release `008454f0` (dispatch family) goes by address.
        .goes_by_address(&[0x0084_54f0])
        .plain(0x006f_2e00)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            stand_ins(e);
            vec![e.mem.alloc(0x14)]
        })
        .run()
        .assert_same();
}

/// The `AvoidNode` array's buffer reallocation: `0042f5d0(buffer, count * 16)`.
#[test]
fn sm_realloc_2e20() {
    Diff::new(entry!(
        0x006f_2e20,
        smoother::avoid_buffer_realloc_2e20(Ptr, u32, u32) -> u32
    ))
    .common()
    // The reallocate `0042f5d0` (extra-data family) goes by address.
    .goes_by_address(&[0x0042_f5d0])
    .plain(0x006f_2e20)
    .inputs(&[Input::Word, Input::Word, Input::Of(&[0, 1, 5])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x0040_1020, |_, _| ret(0x4000));
        e.register(0x00aa_4150, |_, _| ret(0x2000));
        vec![e.mem.alloc(0x14), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

/// `PathSmoother::~PathSmoother`: the arrays' elements destroyed and given back to the scrap
/// heap, the arrays released, the members destroyed in reverse.
#[test]
fn sm_dtor_d220() {
    Diff::new(entry!(0x006e_d220, smoother::smoother_dtor_d220(Ptr)))
        .common()
        // The releases `008454f0` (dispatch family) go by address.
        .goes_by_address(&[0x0084_54f0])
        .plain(0x006e_d220)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            stand_ins(e);
            e.register(0x0076_b610, |_, _| ret(0));
            e.register(0x009a_4320, |_, _| Ret::default());
            e.register(0x00aa_5610, |_, _| Ret::default());
            e.register(0x006e_d510, |_, _| Ret::default());
            e.register(0x0040_1030, |_, _| Ret::default());
            for body in [
                0x006f_25b0u32,
                0x006f_25d0,
                0x006f_2810,
                0x006f_26f0,
                0x00982610,
            ] {
                e.register(body, |_, _| Ret::default());
            }
            e.register(0x006f_2bb0, |_, _| Ret::default());
            e.map(0x2000, 0x1000);
            for i in 0..8 {
                e.mem.set_u32(0x2000 + 4 * i, 0x6000 + 4 * i);
            }
            let this = e.mem.alloc(0xb0);
            // The five scrap arrays are embedded (0x14 bytes each) at +0x40..+0x90, with 2
            // entries each: the release loops run.
            for offset in [0x40u32, 0x54, 0x68, 0x7c, 0x90] {
                embed_array(e, this + offset, 0x2000, 2, 8);
                e.mem.set_u32(this + offset + 0x10, 0x5000);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

/// The scalar deleting destructor: the body `006ed510`, then the free on bit 0 of the flags.
#[test]
fn sm_element_delete_ed4e0() {
    Diff::new(entry!(
        0x006e_d4e0,
        smoother::element_delete_ed4e0(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006e_d4e0)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x006e_d510, |_, _| Ret::default());
        e.register(0x0040_1030, |_, _| Ret::default());
        vec![e.mem.alloc(0x20), case.word(1)]
    })
    .run()
    .assert_same();
}

/// `BSScrapArray<PathingLocation,1024>::_Allocate`: `count * 0x28` bytes from the scrap heap at
/// `+0x10` with the alignment word.
#[test]
fn sm_loc_alloc_2c10() {
    Diff::new(entry!(
        0x006f_2c10,
        smoother::location_scrap_allocate_2c10(Ptr, u32) -> u32
    ))
    .common()
    .plain(0x006f_2c10)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 5])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x00aa_54a0, |e, a| ret(e.mem.alloc(a[1])));
        e.mem.set_u32(0x010a_2720, 4);
        let this = e.mem.alloc(0x14);
        e.mem.set_u32(this + 0x10, 0x5000);
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

/// `BSScrapArray<PathingLocation,1024>::_Reallocate`: a new block, the used elements copied, the
/// old block given back.
#[test]
fn sm_loc_realloc_2c40() {
    Diff::new(entry!(
        0x006f_2c40,
        smoother::location_scrap_realloc_2c40(Ptr, u32, u32) -> u32
    ))
    .common()
    // The copy `00401460` and the runtime `memcpy` `00ec44d0` (crt family) go by address.
    .goes_by_address(&[0x0040_1460, 0x00ec_44d0])
    .plain(0x006f_2c40)
    .inputs(&[
        Input::Word,
        Input::Of(&[0x2000, 0x3000]),
        Input::Of(&[0, 2, 5]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x00aa_54a0, |e, a| ret(e.mem.alloc(a[1].max(1))));
        e.register(0x00aa_5610, |_, _| Ret::default());
        e.mem.set_u32(0x010a_2720, 4);
        e.map(0x2000, 0x1000);
        e.map(0x3000, 0x1000);
        for i in 0..0x100 {
            e.mem.set_u32(0x2000 + 4 * i, 0x2828_0000 + i);
            e.mem.set_u32(0x3000 + 4 * i, 0x2929_0000 + i);
        }
        let this = e.mem.alloc(0x14);
        e.mem.set_u32(this + 0x10, 0x5000);
        e.mem.set_u32(this + 8, 2);
        vec![this, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

/// The `BSScrapArray<bool,1024>` constructor: the `BSSimpleArray` part, the vtable, the thread's
/// scrap heap at `+0x10`, then `0069b940(this, size, size)`.
#[test]
fn sm_bool_new_2ca0() {
    Diff::new(entry!(
        0x006f_2ca0,
        smoother::bool_scrap_array_new_2ca0(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006f_2ca0)
    .inputs(&[Input::Word, Input::Of(&[0, 4])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x0040_1020, |_, _| ret(0x4000));
        e.register(0x00aa_42e0, |_, _| ret(0x5000));
        e.register(0x0069_b940, |_, _| Ret::default());
        vec![e.mem.alloc(0x14), case.word(1)]
    })
    .run()
    .assert_same();
}

/// The 16-byte push: a slot from `006f31f0`, the element constructed, the 16 bytes copied.
#[test]
fn sm_avoid_push_2d20() {
    Diff::new(entry!(0x006f_2d20, smoother::avoid_push_2d20(Ptr, Ptr) -> u32))
        .common()
        .plain(0x006f_2d20)
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, _| {
            stand_ins(e);
            e.register(0x0043_8b90, |e, a| {
                ret(u32::from(e.mem.u32(a[0] + 8) == e.mem.u32(a[0] + 0xc)))
            });
            e.register(0x0062_40d0, |_, _| Ret::default());
            e.map(0x2000, 0x1000);
            for i in 0..0x100 {
                e.mem.set_u32(0x2000 + 4 * i, 0x1010_0000 + i);
            }
            let item = e.mem.alloc(0x10);
            for offset in [0u32, 4, 8, 0xc] {
                e.mem.set_u32(item + offset, 0xabcd_0000 + offset);
            }
            vec![array(e, 0x2000, 2, 8), item]
        })
        .run()
        .assert_same();
}

/// `BSScrapArray<AvoidNode,1024>`'s constructor: the `BSSimpleArray` part, the vtable, the
/// thread's scrap heap, then `006f3320(this, 0, 0)`.
#[test]
fn sm_avoid_scrap_new_2d80() {
    Diff::new(entry!(0x006f_2d80, smoother::avoid_scrap_array_new_2d80(Ptr) -> Ptr))
        .common()
        .plain(0x006f_2d80)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            stand_ins(e);
            e.register(0x0040_1020, |_, _| ret(0x4000));
            e.register(0x00aa_42e0, |_, _| ret(0x5000));
            vec![e.mem.alloc(0x14)]
        })
        .run()
        .assert_same();
}

/// `BSScrapArray<AvoidNode,1024>`'s destructor body: the vtable, the release, then the
/// `BSSimpleArray` part's destructor body.
#[test]
fn sm_avoid_scrap_dtor_2e40() {
    Diff::new(entry!(
        0x006f_2e40,
        smoother::avoid_scrap_array_dtor_2e40(Ptr)
    ))
    .common()
    // The release `008454f0` (dispatch family) goes by address.
    .goes_by_address(&[0x0084_54f0])
    .plain(0x006f_2e40)
    .inputs(&[Input::Word])
    .setup(|e, _| {
        stand_ins(e);
        vec![e.mem.alloc(0x14)]
    })
    .run()
    .assert_same();
}

/// `BSScrapArray<AvoidNode,1024>::_Allocate`: `count * 16` bytes from the scrap heap.
#[test]
fn sm_avoid_alloc_2ea0() {
    Diff::new(entry!(
        0x006f_2ea0,
        smoother::avoid_scrap_allocate_2ea0(Ptr, u32) -> u32
    ))
    .common()
    .plain(0x006f_2ea0)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 5])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x00aa_54a0, |e, a| ret(e.mem.alloc(a[1])));
        e.mem.set_u32(0x010a_2720, 4);
        let this = e.mem.alloc(0x14);
        e.mem.set_u32(this + 0x10, 0x5000);
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

/// `BSScrapArray<AvoidNode,1024>::_Reallocate`: a new block for `count` 16-byte elements, the
/// used ones copied, the old block given back.
#[test]
fn sm_avoid_realloc_2ed0() {
    Diff::new(entry!(
        0x006f_2ed0,
        smoother::avoid_scrap_realloc_2ed0(Ptr, u32, u32) -> u32
    ))
    .common()
    // The copy `00401460` and the runtime `memcpy` `00ec44d0` (crt family) go by address.
    .goes_by_address(&[0x0040_1460, 0x00ec_44d0])
    .plain(0x006f_2ed0)
    .inputs(&[
        Input::Word,
        Input::Of(&[0x2000, 0x3000]),
        Input::Of(&[0, 2, 5]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x00aa_54a0, |e, a| ret(e.mem.alloc(a[1].max(1))));
        e.register(0x00aa_5610, |_, _| Ret::default());
        e.mem.set_u32(0x010a_2720, 4);
        e.map(0x2000, 0x1000);
        e.map(0x3000, 0x1000);
        for i in 0..0x100 {
            e.mem.set_u32(0x2000 + 4 * i, 0x1616_0000 + i);
            e.mem.set_u32(0x3000 + 4 * i, 0x1717_0000 + i);
        }
        let this = e.mem.alloc(0x14);
        e.mem.set_u32(this + 0x10, 0x5000);
        e.mem.set_u32(this + 8, 2);
        vec![this, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

/// The `BSSimpleArray<AvoidNode,1024>` scalar deleting destructor: `006f2e00`, then the free on
/// bit 0.
#[test]
fn sm_avoid_simple_delete_3080() {
    Diff::new(entry!(
        0x006f_3080,
        smoother::avoid_simple_delete_3080(Ptr, u32) -> Ptr
    ))
    .common()
    // The release `008454f0` (dispatch family) goes by address.
    .goes_by_address(&[0x0084_54f0])
    .plain(0x006f_3080)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x0040_1030, |_, _| Ret::default());
        vec![e.mem.alloc(0x14), case.word(1)]
    })
    .run()
    .assert_same();
}

/// The `BSScrapArray<AvoidNode,1024>` scalar deleting destructor: `006f2e40`, then the free on
/// bit 0.
#[test]
fn sm_avoid_scrap_delete_30b0() {
    Diff::new(entry!(
        0x006f_30b0,
        smoother::avoid_scrap_delete_30b0(Ptr, u32) -> Ptr
    ))
    .common()
    // The release `008454f0` (dispatch family) goes by address.
    .goes_by_address(&[0x0084_54f0])
    .plain(0x006f_30b0)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x0040_1030, |_, _| Ret::default());
        vec![e.mem.alloc(0x14), case.word(1)]
    })
    .run()
    .assert_same();
}

/// The `BSSimpleArray<AvoidNode,1024>` constructor: the vtable, then `006f3320(this, 0, 0)`.
#[test]
fn sm_avoid_simple_new_31c0() {
    Diff::new(entry!(
        0x006f_31c0,
        smoother::avoid_simple_array_new_31c0(Ptr) -> Ptr
    ))
    .common()
    .plain(0x006f_31c0)
    .inputs(&[Input::Word])
    .setup(|e, _| {
        stand_ins(e);
        vec![e.mem.alloc(0x14)]
    })
    .run()
    .assert_same();
}

/// `TeleportPath::TeleportPath`: both arrays constructed, the start and end points constructed.
#[test]
fn tp_new() {
    Diff::new(entry!(
        0x006f_48b0,
        teleport::teleport_path_new(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .plain(0x006f_48b0)
    .inputs(&[Input::Word])
    .setup(|e, _| {
        stand_ins(e);
        vec![e.mem.alloc(0x38)]
    })
    .run()
    .assert_same();
}

/// `TeleportPath::~TeleportPath`: `Doors` destroyed, then `Spaces`.
#[test]
fn tp_dtor() {
    Diff::new(entry!(0x006f_4930, teleport::teleport_path_dtor(Ptr<_>)))
        .common()
        // The release `008454f0` (dispatch family) goes by address.
        .goes_by_address(&[0x0084_54f0])
        .plain(0x006f_4930)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            stand_ins(e);
            vec![e.mem.alloc(0x38)]
        })
        .run()
        .assert_same();
}

/// `TeleportPath::Clear`: `008454f0(array, 1)` on `Spaces`, then on `Doors`.
#[test]
fn tp_clear() {
    Diff::new(entry!(0x006f_4990, teleport::teleport_path_clear(Ptr<_>)))
        .common()
        // The release `008454f0` (dispatch family) goes by address.
        .goes_by_address(&[0x0084_54f0])
        .plain(0x006f_4990)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            stand_ins(e);
            vec![e.mem.alloc(0x38)]
        })
        .run()
        .assert_same();
}

/// `TeleportPath::ComputeLength`: -1.0 without spaces, the start-end distance without doors,
/// otherwise the sum over the doors.
#[test]
fn tp_length() {
    Diff::new(entry!(
        0x006f_49c0,
        teleport::teleport_path_compute_length(Ptr<_>) -> f64
    ))
    .common()
    .plain(0x006f_49c0)
    .inputs(&[Input::Word, Input::Of(&[0, 1]), Input::Of(&[0, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x0076_b610, |e, a| ret(u32::from(e.mem.u32(a[0] + 8) == 0)));
        e.register(0x006a_1420, |e, a| ret(e.mem.u32(a[0] + 4)));
        e.register(0x006c_edb0, |e, a| {
            ret(e
                .mem
                .u32(a[0] + 4)
                .wrapping_add(e.mem.u32(a[0] + 8).wrapping_sub(1).wrapping_mul(0x10)))
        });
        e.register(0x00ff_2100, |_, _| ret(0x7000));
        e.mem.set_u32(0x0101_2054, (-1.0f32).to_bits());
        e.map(0x2000, 0x1000);
        e.map(0x7000, 0x1000);
        // Two door references, each with a vtable whose slot +0x1f4 is `00ff2100`.
        let door_vt = e.mem.alloc(0x200);
        e.mem.set_u32(door_vt + 0x1f4, 0x00ff_2100);
        let door0 = e.mem.alloc(0x10);
        e.mem.set_u32(door0, door_vt);
        let door1 = e.mem.alloc(0x10);
        e.mem.set_u32(door1, door_vt);
        let door2 = e.mem.alloc(0x10);
        e.mem.set_u32(door2, door_vt);
        e.mem.set_u32(0x2000, door0);
        e.mem.set_u32(0x2000 + 0x10, door1);
        e.mem.set_u32(0x2000 + 0x20, door2);
        let this = e.mem.alloc(0x38);
        e.mem.set_u32(this + 8, case.word(1));
        e.mem.set_u32(this + 0x14, 0x2000);
        e.mem.set_u32(this + 0x18, case.word(2));
        e.mem.set_u32(this + 0x1c, 8);
        vec![this]
    })
    .run()
    .assert_same();
}

/// The `BSSimpleArray<ParentSpaceNode,1024>` constructor: the vtable, then `006b3f40(this, 0, 0)`.
#[test]
fn tp_spaces_new() {
    Diff::new(entry!(
        0x006f_4b10,
        teleport::spaces_array_new(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .plain(0x006f_4b10)
    .inputs(&[Input::Word])
    .setup(|e, _| {
        stand_ins(e);
        vec![e.mem.alloc(0x10)]
    })
    .run()
    .assert_same();
}

/// The `BSSimpleArray<ParentSpaceNode,1024>` destructor: the vtable, then `008454f0(this, 1)`.
#[test]
fn tp_spaces_dtor() {
    Diff::new(entry!(0x006f_4b40, teleport::spaces_array_dtor(Ptr<_>)))
        .common()
        // The release `008454f0` (dispatch family) goes by address.
        .goes_by_address(&[0x0084_54f0])
        .plain(0x006f_4b40)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            stand_ins(e);
            vec![e.mem.alloc(0x10)]
        })
        .run()
        .assert_same();
}

/// The `BSSimpleArray<TeleportLink,1024>` constructor: the vtable, then `006f4c40(this, 0, 0)`.
#[test]
fn tp_doors_new() {
    Diff::new(entry!(
        0x006f_4b60,
        teleport::doors_array_new(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .plain(0x006f_4b60)
    .inputs(&[Input::Word])
    .setup(|e, _| {
        stand_ins(e);
        vec![e.mem.alloc(0x10)]
    })
    .run()
    .assert_same();
}

/// The `BSSimpleArray<TeleportLink,1024>` destructor: the vtable, then `008454f0(this, 1)`.
#[test]
fn tp_doors_dtor() {
    Diff::new(entry!(0x006f_4b90, teleport::doors_array_dtor(Ptr<_>)))
        .common()
        // The release `008454f0` (dispatch family) goes by address.
        .goes_by_address(&[0x0084_54f0])
        .plain(0x006f_4b90)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            stand_ins(e);
            vec![e.mem.alloc(0x10)]
        })
        .run()
        .assert_same();
}

/// The `TeleportLink` array's allocation (vtable slot +4): `operator new(count * 0x10)`.
#[test]
fn tp_doors_alloc() {
    Diff::new(entry!(0x006f_4bb0, teleport::doors_allocate_4bb0(Ptr, u32) -> Ptr))
        .common()
        .plain(0x006f_4bb0)
        .inputs(&[Input::Word, Input::Of(&[0, 1, 5])])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x0040_1000, |e, a| ret(e.mem.alloc(a[0])));
            vec![e.mem.alloc(0x10), case.word(1)]
        })
        .run()
        .assert_same();
}

/// The `BSSimpleArray<ParentSpaceNode,1024>` scalar deleting destructor: `006f4b40`, then the
/// free on bit 0.
#[test]
fn tp_spaces_delete() {
    Diff::new(entry!(
        0x006f_4be0,
        teleport::spaces_delete_4be0(Ptr<_>, u32) -> Ptr<_>
    ))
    .common()
    // The release `008454f0` (dispatch family) goes by address.
    .goes_by_address(&[0x0084_54f0])
    .plain(0x006f_4be0)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x0040_1030, |_, _| Ret::default());
        vec![e.mem.alloc(0x10), case.word(1)]
    })
    .run()
    .assert_same();
}

/// The `BSSimpleArray<TeleportLink,1024>` scalar deleting destructor: `006f4b90`, then the free
/// on bit 0.
#[test]
fn tp_doors_delete() {
    Diff::new(entry!(
        0x006f_4c10,
        teleport::doors_delete_4c10(Ptr<_>, u32) -> Ptr<_>
    ))
    .common()
    // The release `008454f0` (dispatch family) goes by address.
    .goes_by_address(&[0x0084_54f0])
    .plain(0x006f_4c10)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x0040_1030, |_, _| Ret::default());
        vec![e.mem.alloc(0x10), case.word(1)]
    })
    .run()
    .assert_same();
}

/// The `TeleportLink` array's initialization: clear, reserve `max(capacity, count)` through
/// slot +4, construct `count` (`006dbcf0`), set the size.
#[test]
fn tp_doors_init() {
    Diff::new(entry!(0x006f_4c40, teleport::doors_init(Ptr<_>, u32, u32)))
        .common()
        .plain(0x006f_4c40)
        .inputs(&[Input::Word, Input::Of(&[0, 4, 8]), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x006d_bcf0, |_, _| Ret::default());
            vec![array(e, 0, 0, 0), case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

/// The folded `CopyTo` body: `0069cfe0(target, this + 0xB4)`.
#[test]
fn tp_copy_to() {
    Diff::new(entry!(0x009d_9ee0, teleport::copy_to_9d9ee0(Ptr, Ptr)))
        .common()
        .plain(0x009d_9ee0)
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, _| {
            stand_ins(e);
            e.register(0x0069_cfe0, |_, _| Ret::default());
            vec![e.mem.alloc(0xc0), e.mem.alloc(0x10)]
        })
        .run()
        .assert_same();
}
/// The `BSSimpleArray<PathEdge*,1024>` scalar deleting destructor: `006f25b0`, then the free on
/// bit 0 of the flags.
#[test]
fn sm_path_edge_simple_delete_2f30() {
    Diff::new(entry!(
        0x006f_2f30,
        smoother::path_edge_simple_delete_2f30(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006f_2f30)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x006f_25b0, |_, _| Ret::default());
        e.register(0x0040_1030, |_, _| Ret::default());
        vec![e.mem.alloc(0x14), case.word(1)]
    })
    .run()
    .assert_same();
}

/// The `BSScrapArray<PathEdge*,1024>` scalar deleting destructor: `006f25d0`, then the free on
/// bit 0.
#[test]
fn sm_path_edge_scrap_delete_2f60() {
    Diff::new(entry!(
        0x006f_2f60,
        smoother::path_edge_scrap_delete_2f60(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006f_2f60)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x006f_25d0, |_, _| Ret::default());
        e.register(0x0040_1030, |_, _| Ret::default());
        vec![e.mem.alloc(0x14), case.word(1)]
    })
    .run()
    .assert_same();
}

/// The `BSSimpleArray<UniqueVert*,1024>` scalar deleting destructor: `006f26d0`, then the free
/// on bit 0.
#[test]
fn sm_unique_vert_simple_delete_2f90() {
    Diff::new(entry!(
        0x006f_2f90,
        smoother::unique_vert_simple_delete_2f90(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006f_2f90)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x006f_26d0, |_, _| Ret::default());
        e.register(0x0040_1030, |_, _| Ret::default());
        vec![e.mem.alloc(0x14), case.word(1)]
    })
    .run()
    .assert_same();
}

/// The `BSScrapArray<UniqueVert*,1024>` scalar deleting destructor: `006f26f0`, then the free
/// on bit 0.
#[test]
fn sm_unique_vert_scrap_delete_2fc0() {
    Diff::new(entry!(
        0x006f_2fc0,
        smoother::unique_vert_scrap_delete_2fc0(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006f_2fc0)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x006f_26f0, |_, _| Ret::default());
        e.register(0x0040_1030, |_, _| Ret::default());
        vec![e.mem.alloc(0x14), case.word(1)]
    })
    .run()
    .assert_same();
}

/// The `BSSimpleArray<BoundsEdge*,1024>` scalar deleting destructor: `006f27f0`, then the free
/// on bit 0.
#[test]
fn sm_bounds_edge_simple_delete_2ff0() {
    Diff::new(entry!(
        0x006f_2ff0,
        smoother::bounds_edge_simple_delete_2ff0(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006f_2ff0)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x006f_27f0, |_, _| Ret::default());
        e.register(0x0040_1030, |_, _| Ret::default());
        vec![e.mem.alloc(0x14), case.word(1)]
    })
    .run()
    .assert_same();
}

/// The `BSScrapArray<BoundsEdge*,1024>` scalar deleting destructor: `006f2810`, then the free
/// on bit 0.
#[test]
fn sm_bounds_edge_scrap_delete_3020() {
    Diff::new(entry!(
        0x006f_3020,
        smoother::bounds_edge_scrap_delete_3020(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006f_3020)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x006f_2810, |_, _| Ret::default());
        e.register(0x0040_1030, |_, _| Ret::default());
        vec![e.mem.alloc(0x14), case.word(1)]
    })
    .run()
    .assert_same();
}

/// The `BSScrapArray<PathingLocation,1024>` scalar deleting destructor: `006f2bb0`, then the
/// free on bit 0.
#[test]
fn sm_location_scrap_delete_3050() {
    Diff::new(entry!(
        0x006f_3050,
        smoother::location_scrap_delete_3050(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006f_3050)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x006f_2bb0, |_, _| Ret::default());
        e.register(0x0040_1030, |_, _| Ret::default());
        vec![e.mem.alloc(0x14), case.word(1)]
    })
    .run()
    .assert_same();
}

/// The `BSScrapArray<NavMeshSearchNode,1024>` constructor: base, vtable, the heap at `+0x10`
/// (`heap`, or the thread's when null), then `009a3d00(base, reserve, size)`.
#[test]
fn ns_node_scrap_new() {
    Diff::new(entry!(
        0x006a_d1b0,
        navsearch::node_scrap_array_new(Ptr, u32, u32, u32) -> Ptr
    ))
    .common()
    .plain(0x006a_d1b0)
    .inputs(&[
        Input::Word,
        Input::Of(&[0, 4, 8]),
        Input::Of(&[0, 2]),
        Input::Of(&[0, 0x7700]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x006a_bf60, |_, _| Ret::default());
        e.register(0x009a_3d00, |_, _| Ret::default());
        e.register(0x0040_1020, |_, _| ret(0x4400));
        e.register(0x00aa_42e0, |_, _| ret(0x4401));
        vec![e.mem.alloc(0x14), case.word(1), case.word(2), case.word(3)]
    })
    .run()
    .assert_same();
}

/// The `BSScrapArray<NavMeshSearchLink,1024>` constructor: as the node one with base `006abf90`,
/// vtable `0106b8b4` and set-up `006b3f40`.
#[test]
fn ns_link_scrap_new() {
    Diff::new(entry!(
        0x006a_d250,
        navsearch::link_scrap_array_new(Ptr, u32, u32, u32) -> Ptr
    ))
    .common()
    .plain(0x006a_d250)
    .inputs(&[
        Input::Word,
        Input::Of(&[0, 4, 8]),
        Input::Of(&[0]),
        Input::Of(&[0, 0x7700]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x006a_bf90, |_, _| Ret::default());
        e.register(0x0040_1020, |_, _| ret(0x4400));
        e.register(0x00aa_42e0, |_, _| ret(0x4401));
        // The constructor overwrites the vtable with `0106b8b4`; the set-up's slot +4 vcall
        // then reads there.
        e.mem.set_u32(0x0106_b8b4 + 4, VT_FN + 4);
        vec![array(e, 0, 0, 0), case.word(1), case.word(2), case.word(3)]
    })
    .run()
    .assert_same();
}

/// The side-field packer: clears the side's 6 bits at `+0xc`, stores the count (at most 15) and,
/// above 1, the two flag nibbles.
#[test]
fn ns_side_field() {
    Diff::new(entry!(
        0x006a_d2f0,
        navsearch::side_field_pack(Ptr, u16, u16, u8, u8)
    ))
    .common()
    .plain(0x006a_d2f0)
    .inputs(&[
        Input::Word,
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 3, 20]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this + 0xc, 0xffff_ffff);
        vec![this, case.word(1), case.word(2), case.word(3), case.word(4)]
    })
    .run()
    .assert_same();
}

/// The quantizer: `value` times the scale, rounded down/up or to nearest (fraction 0.25),
/// capped at 15.
#[test]
fn ns_quantize() {
    Diff::new(entry!(
        0x006a_d3b0,
        navsearch::quantize_scaled(f32, bool, bool) -> u32
    ))
    .common()
    .plain(0x006a_d3b0)
    .inputs(&[
        Input::Of(&[
            0x3f86_6666,
            0x3f99_999a,
            0x4220_0000,
            0xc040_0000,
            0x7fc0_0001,
        ]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        e.map(0x011d_7000, 0x1000);
        e.mem.set_f32(0x011d_7054, 2.0);
        e.mem.set_f64(0x0102_90b0, 0.25);
        e.register(0x0040_6cc0, |_, a| Ret {
            st0: f64::from(f32::from_bits(a[0])).floor(),
            ..Ret::default()
        });
        e.register(0x004e_4430, |_, a| Ret {
            st0: f64::from(f32::from_bits(a[0])).ceil(),
            ..Ret::default()
        });
        vec![case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

/// The `PathSmootherPOVSearch` constructor: base, vtable, the members, the fields cleared.
#[test]
fn ns_pov_search_new() {
    Diff::new(entry!(0x006a_d4c0, navsearch::pov_search_new(Ptr) -> Ptr))
        .common()
        .plain(0x006a_d4c0)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            stand_ins(e);
            for body in [
                0x006b_31c0u32,
                0x006b_3570,
                0x006b_35c0,
                0x006b_3610,
                0x006b_36e0,
            ] {
                e.register(body, |_, _| Ret::default());
            }
            e.map(0x011f_4000, 0x1000);
            for word in 0..3 {
                e.mem.set_u32(0x011f_426c + 4 * word, 0x5a5a_0000 + word);
            }
            vec![e.mem.alloc(0x2110)]
        })
        .run()
        .assert_same();
}

/// The 2D point scaler: each coordinate `FLD`, `FMUL`, `FSTP` (a signalling NaN stored quiet).
#[test]
fn ns_scale_point() {
    Diff::new(entry!(0x006a_d180, navsearch::scale_point_2d(Ptr, f32) -> Ptr))
        .common()
        .plain(0x006a_d180)
        .inputs(&[Input::Word, Input::Of(&[0x4000_0000, 0x3f80_0000])])
        .setup(|e, case| {
            stand_ins(e);
            let this = e.mem.alloc(0xc);
            e.mem.set_u32(this, 0x3fc0_0000);
            e.mem.set_u32(this + 4, 0x7f80_0001);
            vec![this, case.word(1)]
        })
        .run()
        .assert_same();
}

// ---- Marked-index byte map (run_006df200) ----

/// The `run_006df200` object environment: the object at `this` (byte at `+0`, byte array at
/// `+4` with storage at `+8` and count at `+0xc`, words at `+0x14` and `+0x18`), an index array
/// (16-bit indices, storage at `+4`, count at `+8`), a byte map and the `other` object (the
/// index 5 at `+0x24`). `flag` answers `0076b610`, `fills` sets the navmesh `0069ad00` resolves,
/// `with_indices` makes `006911f0` answer the index array, `zero_map` makes `006e1610` answer 0.
fn ms_case(
    e: &mut Engine,
    bytes: &[u8],
    indices: &[u16],
    flag: bool,
    fills: bool,
    with_indices: bool,
    zero_map: bool,
) -> (u32, u32, u32) {
    let this = e.mem.alloc(0x1c);
    let storage = e.mem.alloc(0x40);
    for (i, b) in bytes.iter().enumerate() {
        e.mem.set_u8(storage + i as u32, *b);
    }
    e.mem.set_u32(this + 8, storage);
    e.mem.set_u32(this + 0xc, bytes.len() as u32);
    let source = e.mem.alloc(0x58);
    e.mem.set_u32(source, 0x5151);
    // The info's navmesh at `+0x54`: `0069ad00` (`navmesh::resolve`) fills the local with it.
    e.mem.set_u32(source + 0x54, if fills { 0x4242 } else { 0 });
    e.mem.set_u32(this + 0x14, source);
    e.mem.set_u32(this + 0x18, 0x1818);
    let index_array = e.mem.alloc(0xc);
    let index_storage = e.mem.alloc(0x40);
    for (i, at) in indices.iter().enumerate() {
        e.mem.set_u16(index_storage + 2 * i as u32, *at);
    }
    e.mem.set_u32(index_array + 4, index_storage);
    e.mem.set_u32(index_array + 8, indices.len() as u32);
    let map = e.mem.alloc(0x100);
    let other = e.mem.alloc(0x28);
    // `006e1610` (`los_map::first_score`) runs for real: the object `other`'s first word points
    // at, with the key 0x5151 (odd, so the lookup stand-in finds it) and the word at +0x18
    // answering the byte map — the stand-in also answers the offset with that word, so the
    // answer is the word doubled: `map / 2`, or `0x8000_0000` to wrap the answer to 0.
    let byte_map_obj = e.mem.alloc(0x50);
    e.mem.set_u32(
        byte_map_obj + 0x18,
        if zero_map { 0x8000_0000 } else { map / 2 },
    );
    e.mem.set_u32(other, byte_map_obj);
    e.mem.set_u16(other + 0x24, 5);
    // The local's construction and destruction (`0042fb00` / `0042fa40`, extra-data family),
    // and the fill (`0069ad00`, `navmesh::resolve`: `0068f320` refuses, `00690890` holds the
    // info's navmesh into the local through `00464ff0` and `0042f4c0`).
    e.register_double(0x0042_fb00, |e, a| {
        e.mem.set_u32(a[0], 0);
        ret(a[0])
    });
    e.register(0x0042_fa40, |_, _| Ret::default());
    e.register(0x0068_f320, |_, _| ret(0));
    e.register_double(0x0046_4ff0, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    e.register_double(0x0042_f4c0, |e, a| {
        let word = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], word);
        ret(a[0])
    });
    e.register_double(0x0069_11f0, move |_, _| {
        (if with_indices { index_array } else { 0 }).into_ret()
    });
    e.register_double(0x0076_b610, move |_, _| u32::from(flag).into_ret());
    e.register(0x0042_f5a0, |_, a| a[0].min(a[1]).into_ret());
    e.register(0x006a_62f0, |e, a| (e.mem.u32(a[0] + 4) + a[1]).into_ret());
    // `0069dec0` (`search::list_element`) runs native and calls `005eeda0` for the slot.
    e.register(0x005e_eda0, |e, a| {
        (e.mem.u32(a[0] + 4) + 2 * a[1]).into_ret()
    });
    // `006e10c0` (`los_grid::char_array_set_size`) runs for real: the seen list at `+4` gets a
    // vtable whose slot 4 allocates, and the array helpers it may call stand in.
    let vt = vtable(e);
    e.mem.set_u32(this + 4, vt);
    e.register(0x0084_54f0, |e, a| {
        log(e, 0x54f0, a[0]);
        log(e, 0x54f1, a[1]);
        ret(0)
    });
    e.register(0x0072_ba80, |e, a| {
        log(e, 0xba80, a[0]);
        ret(0)
    });
    e.register(0x006e_6da0, |e, a| {
        log(e, 0x6da0, a[0]);
        ret(0)
    });
    (this, other, map)
}

/// The initializer: the byte at `+0` cleared, the two words to `+0x14` and `+0x18`.
#[test]
fn ms_init() {
    Diff::new(entry!(0x006d_f200, mark_set::mark_set_init(Ptr, u32, u32)))
        .common()
        .plain(0x006d_f200)
        .inputs(&[
            Input::Word,
            Input::Of(&[0x1111, 0x2222]),
            Input::Of(&[0x3333, 0x4444]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            let this = e.mem.alloc(0x1c);
            e.mem.set_u32(this, 0xffff_ffff);
            vec![this, case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

/// Writing the object's bytes into the other's byte map: unflagged copies the bytes for the
/// smaller count, flagged with the byte at `+0` set writes 3 at every index, flagged with it
/// clear clears the 0x7F bytes; false without the map, the fill or the index array.
#[test]
fn ms_write() {
    Diff::new(entry!(0x006d_f230, mark_set::mark_set_write(Ptr, Ptr) -> bool))
        .common()
        // The local's and the smaller's `typed_call!`s (extra-data family) go by address.
        .goes_by_address(&[0x0042_fb00, 0x0042_fa40, 0x0042_f5a0])
        .plain(0x006d_f230)
        .inputs(&[
            Input::Of(&[0, 1]), // the 0076b610 flag
            Input::Of(&[0, 1]), // the byte at +0
            Input::Of(&[0, 1]), // 0069ad00 fills
            Input::Of(&[0, 1]), // 006911f0 has an index array
            Input::Of(&[0, 1]), // 006e1610 has no byte map
        ])
        .setup(|e, case| {
            stand_ins(e);
            let (this, other, map) = ms_case(
                e,
                &[7, 8, 0x55],
                &[10, 20, 30],
                case.word(0) != 0,
                case.word(2) != 0,
                case.word(3) != 0,
                case.word(4) != 0,
            );
            e.mem.set_u8(this, case.word(1) as u8);
            e.mem.set_u8(map + 10, 0x7f);
            e.mem.set_u8(map + 20, 0x7e);
            e.mem.set_u8(map + 30, 0x42);
            vec![this, other]
        })
        .run()
        .assert_same();
}

/// Reading the object's bytes from the other's byte map: the array at `+4` is reset and sized
/// to the index count, the byte at `+0` set, each array byte gets the map byte at its index,
/// cleared when any is 0 or below (signed) or 0x7F; when it stays set the array is reset with 1.
#[test]
fn ms_read() {
    Diff::new(entry!(0x006d_f440, mark_set::mark_set_read(Ptr, Ptr) -> bool))
        .common()
        // The resets' `typed_call!` at `008454f0` (dispatch family) and the local's and the
        // smaller's (extra-data family) go by address.
        .goes_by_address(&[0x0042_fb00, 0x0042_fa40, 0x0042_f5a0, 0x0084_54f0])
        .plain(0x006d_f440)
        .inputs(&[
            Input::Of(&[0, 1]),                      // 0069ad00 fills
            Input::Of(&[0, 1]),                      // 006911f0 has an index array
            Input::Of(&[0, 1]),                      // 006e1610 has no byte map
            Input::Of(&[1, 0x7e, 0x7f, 0x80, 0xff]), // the map byte at the second index
        ])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x0084_54f0, |_, _| Ret::default());
            let (this, other, map) = ms_case(
                e,
                &[0, 0],
                &[10, 20],
                false,
                case.word(0) != 0,
                case.word(1) != 0,
                case.word(2) != 0,
            );
            e.mem.set_u8(map + 10, 4);
            e.mem.set_u8(map + 20, case.word(3) as u8);
            vec![this, other]
        })
        .run()
        .assert_same();
}

/// The marked check: true at once when the byte at `+0` is set; else false when the counts
/// differ, else whether the array byte at the first position holding the other's index (5) is
/// above 0 (signed).
#[test]
fn ms_is_marked() {
    Diff::new(entry!(0x006d_f5f0, mark_set::mark_set_is_marked(Ptr, Ptr) -> bool))
        .common()
        // The local's `typed_call!`s (extra-data family) go by address.
        .goes_by_address(&[0x0042_fb00, 0x0042_fa40])
        .plain(0x006d_f5f0)
        .inputs(&[
            Input::Of(&[0, 1]),          // the byte at +0
            Input::Of(&[0, 1]),          // 0069ad00 fills
            Input::Of(&[0, 1, 2, 0x80]), // the array byte at position 1
            Input::Of(&[0, 1, 2]),       // the index array: match, no match, counts differ
        ])
        .setup(|e, case| {
            stand_ins(e);
            let indices: &[u16] = match case.word(3) {
                1 => &[3, 4],    // no position holds the other's index
                2 => &[3, 5, 7], // one more index than bytes: the counts differ
                _ => &[3, 5],
            };
            let (this, other, _) =
                ms_case(e, &[0, 0], indices, false, case.word(1) != 0, true, false);
            e.mem.set_u8(this, case.word(0) as u8);
            let storage = e.mem.u32(this + 8);
            e.mem.set_u8(storage + 1, case.word(2) as u8);
            vec![this, other]
        })
        .run()
        .assert_same();
}

/// The 16-bit index getter: the low half of the word at `+0x24`.
#[test]
fn ms_index() {
    Diff::new(entry!(0x006d_f760, mark_set::index_getter_f760(Ptr) -> u16))
        .common()
        .plain(0x006d_f760)
        .inputs(&[Input::Of(&[0, 1, 0x1234, 0x8000, 0xffff, 0xaaaa_0000])])
        .setup(|e, case| {
            stand_ins(e);
            let this = e.mem.alloc(0x28);
            e.mem.set_u32(this + 0x24, 0xaaaa_0000 | case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

/// The mark setter: with the byte at `+0` set, true at once when `on`, else the byte is
/// cleared and every array byte becomes 0xFF at the other's index, 1 elsewhere; with it clear,
/// false when the counts differ, else the first matching byte becomes 1 (`on`) or 0xFF.
#[test]
fn ms_mark() {
    Diff::new(entry!(0x006d_f780, mark_set::mark_set_mark(Ptr, Ptr, u8) -> bool))
        .common()
        // The local's `typed_call!`s (extra-data family) go by address.
        .goes_by_address(&[0x0042_fb00, 0x0042_fa40])
        .plain(0x006d_f780)
        .inputs(&[
            Input::Of(&[0, 1]),        // the byte at +0
            Input::Of(&[0, 1, 0x100]), // on
            Input::Of(&[0, 1]),        // 0069ad00 fills
            Input::Of(&[0, 1, 2]),     // the index array: match, no match, counts differ
        ])
        .setup(|e, case| {
            stand_ins(e);
            let indices: &[u16] = match case.word(3) {
                1 => &[3, 4, 6],    // no position holds the other's index
                2 => &[5, 3, 5, 7], // one more index than bytes: the counts differ
                _ => &[5, 3, 5],
            };
            let (this, other, _) = ms_case(
                e,
                &[9, 9, 9],
                indices,
                false,
                case.word(2) != 0,
                true,
                false,
            );
            e.mem.set_u8(this, case.word(0) as u8);
            vec![this, other, case.word(1)]
        })
        .run()
        .assert_same();
}

// ---- PathBuilder (run_006c8d00) ----

/// A builder (0x34 bytes) with its request (the origin location at request+0xc, the destination
/// at request+0x34) and its solution (0x44 bytes); the request's origin getter is stood in.
fn pb_builder(e: &mut Engine) -> (u32, u32, u32) {
    stand_ins(e);
    let this = e.mem.alloc(0x34);
    let request = e.mem.alloc(0x6c);
    let solution = e.mem.alloc(0x44);
    e.mem.set_u32(this, request);
    e.mem.set_u32(this + 4, solution);
    e.register(0x0048_d150, |_, a| ret(a[0] + 0xc));
    (this, request, solution)
}

/// The builder's path environment: the stand-ins for the callees the prepare/build path reaches
/// by address, answering from the arguments: `count` the virtual-node count (`005a4320`),
/// `resolve` `006dd6f0`, `best` the navmesh info `006dd540`, `info_path` `006c94c0`, `teleport`
/// `006c9b20`, `step` `006ca0e0`. The origin and destination locations get the worldspaces
/// `from_space` and `to_space` and the cells 5 and `5 + cell_delta`.
#[allow(clippy::too_many_arguments)]
fn pb_path_case(
    e: &mut Engine,
    count: u32,
    resolve: u32,
    best: u32,
    info_path: u32,
    teleport: u32,
    step: u32,
    from_space: u32,
    to_space: u32,
    cell_delta: u32,
) -> (u32, u32, u32) {
    let (this, request, solution) = pb_builder(e);
    e.register_double(0x005a_4320, move |_, _| ret(count));
    e.register_double(0x006c_94c0, move |_, _| ret(info_path));
    e.register_double(0x006c_9b20, move |_, _| ret(teleport));
    e.register_double(0x006c_a0e0, move |_, _| ret(step));
    // `006dd6f0` (`location::resolve_info`), `006dd540` (`location::best_info`) and `006ddbe0`
    // (`location::clear_triangle`) are family members now, so they run for real on both sides.
    let _ = (resolve, best);
    e.register(0x0040_8d60, |_, _| Ret::default());
    e.register(0x006c_efa0, |_, _| Ret::default());
    // `006c9170`/`006c93f0` reach the slot adder when the infos are equal (`006c8f50`'s
    // `from == to` branch adds two virtual nodes through it).
    e.register(0x006c_ef10, |_, _| ret(0));
    e.register(0x006e_8f40, |_, a| ret(0x9000 + a[1] * 0x30));
    e.register(0x006e_6da0, |_, a| ret(a[1]));
    e.register(0x006f_4d00, |_, _| Ret::default());
    // The origin at request+0xc, the destination at request+0x34: their worldspaces (+0x1c)
    // and cells (+0x18).
    let from = request + 0xc;
    let to = request + 0x34;
    e.mem.set_u32(from + 0x1c, from_space);
    e.mem.set_u32(to + 0x1c, to_space);
    e.mem.set_u32(from + 0x18, 5);
    e.mem.set_u32(to + 0x18, 5 + cell_delta);
    (this, request, solution)
}

/// The scalar deleting destructor: `006c7e00` on `this`, then `operator delete` when bit 0 of
/// `flags` is set.
#[test]
fn pb_delete() {
    Diff::new(entry!(
        0x006c_8d00,
        pathbuilder::builder_delete(Ptr<_>, u32) -> Ptr<_>
    ))
    .common()
    .plain(0x006c_8d00)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x0040_1030, |_, _| Ret::default());
        vec![e.mem.alloc(0x34), case.word(1)]
    })
    .family(&EXTRA_DATA)
    .run()
    .assert_same();
}

/// The constructor: the water filter, the two detailed-path arrays, the thread's scrap heap, the
/// request and solution stored, `bPathUpdate` cleared.
#[test]
fn pb_new() {
    Diff::new(entry!(
        0x006c_8d30,
        pathbuilder::builder_new(Ptr<_>, Ptr, Ptr<_>) -> Ptr<_>
    ))
    .common()
    // The detailed-meshes array constructor `0042f800` (extra-data family) goes by address.
    .goes_by_address(&[0x0042_f800])
    .plain(0x006c_8d30)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x005e_0510, |_, _| Ret::default());
        e.register_double(0x0042_f800, |_, a| ret(a[0]));
        e.register(0x0040_1020, |_, _| ret(0x4400));
        e.register(0x00aa_42e0, |_, _| ret(0x4401));
        vec![e.mem.alloc(0x34), case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

/// The water filter constructor: the base filter, then its own vtable.
#[test]
fn pb_water_filter_new() {
    Diff::new(entry!(0x006c_8dd0, pathbuilder::water_filter_new(Ptr) -> Ptr))
        .common()
        .plain(0x006c_8dd0)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            stand_ins(e);
            vec![e.mem.alloc(4)]
        })
        .run()
        .assert_same();
}

/// The base filter constructor: its vtable.
#[test]
fn pb_filter_new() {
    Diff::new(entry!(0x006c_8df0, pathbuilder::filter_new(Ptr) -> Ptr))
        .common()
        .plain(0x006c_8df0)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            stand_ins(e);
            vec![e.mem.alloc(4)]
        })
        .run()
        .assert_same();
}

/// `Prepare`: clears both locations' triangle data; with no virtual nodes resolves both and
/// builds between the best infos (failing when that fails and the solution is still empty); with
/// virtual nodes only resolves; then `006ca0e0(this, 0, 0)` decides.
#[test]
fn pb_prepare() {
    Diff::new(entry!(0x006c_8e10, pathbuilder::prepare(Ptr<_>) -> bool))
        .common()
        .plain(0x006c_8e10)
        .inputs(&[
            Input::Of(&[0, 3]),    // the virtual-node count
            Input::Of(&[0, 0x77]), // the best navmesh info
            Input::Of(&[1, 0]),    // 006c94c0 builds the info path
            Input::Of(&[1, 0]),    // 006c9b20 builds the teleport door path
            Input::Of(&[1, 0]),    // 006ca0e0's answer
            Input::Of(&[0, 9]),    // the origin's worldspace
            Input::Of(&[0, 9]),    // the destination's worldspace
            Input::Of(&[0, 1]),    // the destination's cell differs
        ])
        .setup(|e, case| {
            let (this, _, _) = pb_path_case(
                e,
                case.word(0),
                1,
                case.word(1),
                case.word(2),
                case.word(3),
                case.word(4),
                case.word(5),
                case.word(6),
                case.word(7),
            );
            vec![this]
        })
        .run()
        .assert_same();
}

/// The path build between two navmesh infos: null or equal infos, the info path, else the
/// same-worldspace/cell check, then the teleport door path.
#[test]
fn pb_build() {
    Diff::new(entry!(
        0x006c_8f50,
        pathbuilder::build_between_infos(Ptr<_>, u32, u32) -> bool
    ))
    .common()
    .plain(0x006c_8f50)
    .inputs(&[
        Input::Of(&[0, 7]),       // from info
        Input::Of(&[0, 7, 0x77]), // to info (0x77: equal to `from`, the same-info branch)
        Input::Of(&[1, 0]),       // 006c94c0 builds the info path
        Input::Of(&[1, 0]),       // 006c9b20 builds the teleport door path
        Input::Of(&[0, 9]),       // the origin's worldspace
        Input::Of(&[0, 9]),       // the destination's worldspace
        Input::Of(&[0, 0x88]),    // the best navmesh info both ends have
        Input::Of(&[0, 1]),       // the destination's cell differs
    ])
    .setup(|e, case| {
        let (this, _, _) = pb_path_case(
            e,
            0,
            1,
            case.word(6),
            case.word(2),
            case.word(3),
            1,
            case.word(4),
            case.word(5),
            case.word(7),
        );
        let to_info = if case.word(1) == 0x77 {
            case.word(0)
        } else {
            case.word(1)
        };
        vec![this, case.word(0), to_info]
    })
    .run()
    .assert_same();
}

/// The virtual-node add: reserve a slot, take its address, place the 0x30-byte node there and
/// construct it unless placement failed.
#[test]
fn pb_add_node() {
    Diff::new(entry!(
        0x006c_90d0,
        pathbuilder::add_virtual_node(Ptr<_>, Ptr) -> u32
    ))
    .common()
    .plain(0x006c_90d0)
    .inputs(&[Input::Word, Input::Of(&[3, 0]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        stand_ins(e);
        let place = case.word(2) != 0;
        let slot = case.word(1);
        e.register_double(0x006c_ef10, move |_, _| ret(slot));
        e.register(0x006e_8f40, |_, a| ret(0x9000 + a[1] * 0x30));
        e.register_double(
            0x006e_6da0,
            move |_, a| {
                if place {
                    ret(a[1])
                } else {
                    ret(0)
                }
            },
        );
        e.register(0x006f_4d00, |_, _| Ret::default());
        vec![e.mem.alloc(0x44), case.word(0)]
    })
    .run()
    .assert_same();
}

/// The solution update from a virtual node: the range `006c9fc0` finds, the empty-solution and
/// already-loaded cases, and the load with its location, the range, `bPathUpdate` and the checks.
#[test]
fn pb_update() {
    Diff::new(entry!(
        0x006c_9170,
        pathbuilder::update_from_node(Ptr<_>, u32, Ptr) -> i32
    ))
    .common()
    .plain(0x006c_9170)
    .inputs(&[
        Input::Of(&[1, 2]),              // the node index
        Input::Word,                     // the point
        Input::Of(&[1, 0]),              // 006c9fc0 finds the range
        Input::Of(&[0, 5]),              // the solution's node count
        Input::Of(&[0xffff_ffff, 3, 4]), // the last loaded virtual node index
        Input::Of(&[1, 0]),              // 006ca0e0's answer
        Input::Of(&[1, 0]),              // 006ca850's answer
        Input::Of(&[0, 1]),              // the solution's incomplete-path byte at +0x40
    ])
    .setup(|e, case| {
        let (this, _, solution) = pb_builder(e);
        let found = case.word(2);
        let count = case.word(3);
        let step = case.word(5);
        let check = case.word(6);
        e.register_double(0x006c_9fc0, move |e, a| {
            e.mem.set_u32(a[2], 2);
            e.mem.set_u32(a[3], 4);
            ret(found)
        });
        e.register_double(0x008b_6800, move |_, _| ret(count));
        e.register_double(0x006c_a0e0, move |_, _| ret(step));
        e.register_double(0x006c_a850, move |_, _| ret(check));
        e.register(0x0071_7e50, |_, a| ret(a[0] + 4));
        for addr in [
            0x006d_d0d0,
            0x006f_5060,
            0x004f_f7e0,
            0x006c_f000,
            0x006c_f120,
        ] {
            e.register(addr, |_, _| Ret::default());
        }
        // The virtual nodes' buffer: the element accessor `006e8f40` runs for real (the
        // translation reaches it plainly), so it needs the array's buffer at +4.
        e.mem.set_u32(solution + 0x8 + 4, 0x9000);
        // `006c9fc0` runs for real: seed the nodes' locations (node+4) with a non-zero cell at
        // +0x18 so the run can be found, and let `00450ff0` answer from the case word.
        for i in 0..4u32 {
            e.mem.set_u32(0x9000 + i * 0x30 + 4 + 0x18, 0x1000 + i);
        }
        let passes = case.word(2);
        e.register_double(0x0045_0ff0, move |_, _| ret(passes));
        e.mem.set_u32(solution + 0x1c, case.word(4));
        e.mem.set_u8(solution + 0x40, case.word(7) as u8);
        vec![this, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

/// `006cf000(CurrentPathingNodes, size - 1, 1)` with the size the array's word at +8.
#[test]
fn pb_remove_last() {
    Diff::new(entry!(
        0x006c_9350,
        pathbuilder::remove_last_current_node(Ptr<_>)
    ))
    .common()
    .plain(0x006c_9350)
    .inputs(&[Input::Of(&[0, 6])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x006c_f000, |_, _| Ret::default());
        let solution = e.mem.alloc(0x44);
        e.mem.set_u32(solution + 0x20 + 8, case.word(0));
        vec![solution]
    })
    .run()
    .assert_same();
}

/// `006cf000(CurrentPathingNodes, index, 1)`.
#[test]
fn pb_remove_at() {
    Diff::new(entry!(
        0x006c_9380,
        pathbuilder::remove_current_node_at(Ptr<_>, u32)
    ))
    .common()
    .plain(0x006c_9380)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x006c_f000, |_, _| Ret::default());
        vec![e.mem.alloc(0x44), case.word(0)]
    })
    .run()
    .assert_same();
}

/// `006cf120(CurrentPathingNodes, 1)`, then both loaded indices become -1.
#[test]
fn pb_clear_range() {
    Diff::new(entry!(0x006c_93a0, pathbuilder::clear_loaded_range(Ptr<_>)))
        .common()
        .plain(0x006c_93a0)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            stand_ins(e);
            e.register(0x006c_f120, |_, _| Ret::default());
            let solution = e.mem.alloc(0x44);
            e.mem.set_u32(solution + 0x18, 7);
            e.mem.set_u32(solution + 0x1c, 9);
            vec![solution]
        })
        .run()
        .assert_same();
}

/// The builder's reset: clears the solution's loaded range and returns 1.
#[test]
fn pb_reset_loaded() {
    Diff::new(entry!(
        0x006c_93d0,
        pathbuilder::reset_loaded_range(Ptr<_>) -> u32
    ))
    .common()
    .plain(0x006c_93d0)
    .inputs(&[Input::Word])
    .setup(|e, _| {
        let (this, _, _) = pb_builder(e);
        e.register(0x006c_f120, |_, _| Ret::default());
        vec![this]
    })
    .run()
    .assert_same();
}

/// The node reset: the range `006c9fc0` finds, the triangle data cleared on every virtual node,
/// `006f5020` on the nodes of the range, then `006ca0e0(this, 0, index)`.
#[test]
fn pb_reset_nodes() {
    Diff::new(entry!(
        0x006c_93f0,
        pathbuilder::reset_nodes(Ptr<_>, u32) -> i32
    ))
    .common()
    .plain(0x006c_93f0)
    .inputs(&[
        Input::Of(&[1]),    // the node index
        Input::Of(&[1, 0]), // 006c9fc0 finds the range
        Input::Of(&[0, 3]), // the solution's virtual-node count
        Input::Of(&[2, 0]), // the first of the range
        Input::Of(&[4, 1]), // the last of the range
        Input::Of(&[1, 0]), // 006ca0e0's answer
    ])
    .setup(|e, case| {
        let (this, _, solution) = pb_builder(e);
        let found = case.word(1);
        let count = case.word(2);
        let first = case.word(3);
        let last = case.word(4);
        let step = case.word(5);
        e.register_double(0x006c_9fc0, move |e, a| {
            e.mem.set_u32(a[2], first);
            e.mem.set_u32(a[3], last);
            ret(found)
        });
        e.register_double(0x005a_4320, move |_, _| ret(count));
        e.register_double(0x006c_a0e0, move |_, _| ret(step));
        e.register(0x0071_7e50, |_, a| ret(a[0] + 4));
        e.register(0x006f_5020, |_, _| Ret::default());
        // The virtual nodes' buffer for the real element accessor `006e8f40`.
        e.mem.set_u32(solution + 0x8 + 4, 0x9000);
        // `006c9fc0` runs for real: seed the nodes' locations (node+4) with a non-zero cell at
        // +0x18 so the run can be found, and let `00450ff0` answer from the case word.
        for i in 0..4u32 {
            e.mem.set_u32(0x9000 + i * 0x30 + 4 + 0x18, 0x1000 + i);
        }
        let passes = case.word(1);
        e.register_double(0x0045_0ff0, move |_, _| ret(passes));
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

/// The ray-cast `BuildPath`'s locals beside the holders': the triangle-center ones.
const RC_LOCALS: [LocalAt; 8] = [
    (0x0042_fdc0, 1, 4),
    (0x0042_fd70, 0, 4),
    (0x0046_4ff0, 0, 4),
    (0x0042_f4c0, 1, 4),
    (0x0042_fa40, 0, 4),
    (0x0042_fda0, 0, 4),
    (0x0063_c8a0, 0, 0xc),
    (0x0043_9180, 0, 0xc),
];

// ---- The ray-cast search (PathingSearchRayCast, pathingsearchraycast) ----

/// Stand-ins for the ray-cast unit's callees outside the named families, mirroring their bodies,
/// the `typed_call!`ed helpers of other families, and the exe constants the unit reads.
fn rc_ins(e: &mut Engine) {
    stand_ins(e);
    for addr in [
        0x004f_f7e0, // the location destructor
        0x0040_1030, // operator delete
        0x006d_d6f0, // the location's navmesh-info resolve
        0x004a_39f0, // the filter's mark with 0x26
        0x0059_ce80, // the filter's mark with 3
        0x0055_3380, // the aligned free
        0x004a_3f70, // the pick data's filter
        0x0050_0a20, // the pick data's cache
        0x0059_ceb0, // the pick data's collector
        0x0062_a2b0, // the pick result's reset
        0x0062_a290, // the collector's reset
        0x004a_3da0, // the cast's from
        0x004a_3eb0, // the cast's to
        0x0043_7c10, // the AABB constructor
        0x0055_33c0, // the world's lock
        0x005e_0b60, // the cache's free
        0x0072_ba80, // the edges' destroy
    ] {
        e.register(addr, |_, _| Ret::default());
    }
    // The exe's constants the unit reads.
    e.mem.set_u32(0x0101_e340, 0x4200_0000); // 32.0
    e.mem.set_u32(0x0101_6248, HALF); // 0.5
    e.mem.set_u64(0x0101_1588, 0.5f64.to_bits());
    e.mem.set_u32(0x0101_e2bc, 0x3dcc_cccd); // 0.1
    e.map(0x4000, 0x1000);
    // The thread heap behind the cache's allocation.
    e.register(0x00c8_5750, |_, _| ret(0x4000));
    e.register(0x005e_0ad0, |_, a| ret(0x9000u32.wrapping_add(a[1])));
    e.register(0x00ec_7230, memmove);
    // The Havok world's vtable slots: +0x60 the cache size, +0x68 the cache build, +0xC8 the cast.
    e.register(VT_FN + 0x60, |_, _| ret(0x40));
    e.register(VT_FN + 0x68, |_, _| Ret::default());
    e.register(VT_FN + 0xc8, |e, a| ret(u32::from(e.mem.u8(a[0] + 8))));
    // The unit's callees by address.
    e.register(0x0040_3e20, |_, a| ret(a[0] + 4));
    e.register_double(0x005c_3420, |e, a| {
        for k in 0..3u32 {
            let w = e.mem.u32(a[0] + 4 + 4 * k);
            e.mem.set_u32(a[1] + 4 * k, w);
        }
        ret(a[1])
    });
    e.register_double(0x0045_7910, |e, a| {
        let p = [e.mem.f32(a[0]), e.mem.f32(a[0] + 4), e.mem.f32(a[0] + 8)];
        let length = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
        for (k, v) in p.iter().enumerate() {
            e.mem.set_f32(a[0] + 4 * k as u32, v / length);
        }
        ret_f(f64::from(length))
    });
    e.register(0x0048_d150, |_, a| ret(a[0] + 0xc));
    e.register_double(0x0054_71e0, |e, a| ret_f(f64::from(e.mem.f32(a[0] + 4))));
    e.register(0x0045_43c0, |e, a| ret(e.mem.u32(a[0])));
    e.register_double(0x006c_f1b0, |e, a| {
        let buffer = e.mem.u32(a[0] + 4);
        let size = e.mem.u32(a[0] + 8);
        let bytes = e.mem.bytes(a[1], 0x28);
        e.mem.write(buffer + 0x28 * size, &bytes);
        e.mem.set_u32(a[0] + 8, size + 1);
        ret(a[0])
    });
    e.register_double(0x006c_edd0, |e, a| {
        let buffer = e.mem.u32(a[0] + 4);
        let size = e.mem.u32(a[0] + 8);
        ret(buffer + 0x28 * (size - 1))
    });
    e.register(0x0076_b610, |e, a| ret(u32::from(e.mem.u32(a[0] + 8) == 0)));
    e.register(0x006c_edf0, |e, a| ret(e.mem.u32(a[0] + 4)));
    e.register(0x006c_ee10, |e, a| ret(e.mem.u32(a[0] + 4) + a[1] * 0x18));
    e.register_double(0x006c_b900, |e, a| {
        let bytes = e.mem.bytes(a[1], 0x18);
        e.mem.write(a[0], &bytes);
        ret(a[0])
    });
    e.register_double(0x006d_d010, |e, a| {
        for k in 0..3u32 {
            let w = e.mem.u32(a[1] + 4 * k);
            e.mem.set_u32(a[0] + 4 + 4 * k, w);
        }
        e.mem.set_u32(a[0] + 0x10, a[2]);
        e.mem.set_u16(a[0] + 0x24, a[3] as u16);
        ret(a[0])
    });
    e.register_double(0x0055_3320, |e, a| ret(e.mem.alloc(a[1])));
    e.register(0x004a_3c20, |_, a| ret(a[0]));
    let collector_vt = e.mem.alloc(0x10);
    e.mem.set_u32(collector_vt + 4, VT_FN + 8);
    e.register_double(0x0062_a220, move |e, a| {
        e.mem.set_u32(a[0], collector_vt);
        ret(a[0])
    });
    e.register(0x0054_1c80, |_, a| ret(a[0]));
    e.register(0x0062_86d0, |e, a| ret(e.mem.u32(a[0] + 0x58)));
    e.register(0x0086_9600, |e, a| ret(e.mem.u32(a[0] + 0xc) >> 1));
    // The `typed_call!`ed helpers of the families the tests do not name, by address.
    e.register_double(0x0040_4010, |_, a| {
        let (x, y) = (f32::from_bits(a[0]), f32::from_bits(a[1]));
        ret((if y < x { x } else { y }).to_bits())
    });
    e.register_double(0x0040_ebd0, |_, a| {
        let (x, y) = (f32::from_bits(a[0]), f32::from_bits(a[1]));
        ret((if y > x { x } else { y }).to_bits())
    });
    e.register_double(0x0045_bb20, |e, a| {
        let s = f32::from_bits(a[2]);
        for k in 0..3u32 {
            let v = e.mem.f32(a[0] + 4 * k) * s;
            e.mem.set_f32(a[1] + 4 * k, v);
        }
        ret(a[1])
    });
    e.register_double(0x004a_3e00, |e, a| {
        for k in 0..3u32 {
            let w = e.mem.u32(a[1] + 4 * k);
            e.mem.set_u32(a[0] + 4 * k, w);
        }
        e.mem.set_u32(a[0] + 0xc, 0);
        ret(a[0])
    });
    e.register_double(0x008c_71b0, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    e.register_double(0x0084_54f0, |e, a| {
        let buffer = e.mem.u32(a[0] + 4);
        if buffer != 0 {
            let count = e.mem.u32(a[0] + 8);
            e.call(0x0072_ba80, &[a[0], buffer, count]);
            if a[1] != 0 {
                e.vcall(a[0], 8, &[buffer]);
                e.mem.set_u32(a[0] + 4, 0);
                e.mem.set_u32(a[0] + 0xc, 0);
            }
            e.mem.set_u32(a[0] + 8, 0);
        }
        Ret::default()
    });
    e.register_double(0x0042_fb00, |e, a| {
        e.mem.set_u32(a[0], 0);
        ret(a[0])
    });
    e.register_double(0x0042_fa40, |_, _| Ret::default());
    e.register_double(0x00ec_62c0, |_, a| {
        let v = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
        Ret {
            eax: engine_core::x87::fistp_chop(v) as u32,
            ..Ret::default()
        }
    });
}

/// A cell whose Havok world reports `hit` on a cast (the virtual +0xC8) and whose water is `water`.
fn rc_cell(e: &mut Engine, water: f32, hit: bool) -> u32 {
    let wvt = e.mem.alloc(0xd0);
    for slot in (0..0xd0u32).step_by(4) {
        e.mem.set_u32(wvt + slot, VT_FN + slot);
    }
    let world = e.mem.alloc(0x60);
    e.mem.set_u32(world, wvt);
    e.mem.set_u32(world + 0x58, world);
    e.mem.set_u8(world + 8, hit as u8);
    let cell = e.mem.alloc(8);
    e.mem.set_u32(cell, world);
    e.mem.set_f32(cell + 4, water);
    cell
}

/// The constructor: the vtable, the two locations and bounds constructed, the Havok pointers and
/// the count cleared (the cache left), `max_drop` from the `Setting` and `max_step` 32.0.
#[test]
fn rc_construct() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006e_61a0,
            raycast::construct(
                Ptr<raycast::PathingSearchRayCast>,
            ) -> Ptr<raycast::PathingSearchRayCast>
        ))
        .common()
        .by(base)
        .plain(0x006e_61a0)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            rc_ins(e);
            e.map(0x011c_f000, 0x1000);
            e.mem.set_u32(0x011c_ff98, case.word(0));
            let this = e.mem.alloc(0x94);
            for off in [0x78u32, 0x7c, 0x80, 0x84, 0x88, 0x8c, 0x90] {
                e.mem.set_u32(this + off, 0x99);
            }
            vec![this]
        })
        .run()
        .assert_same();
    }
}

/// The scalar deleting destructor: the destructor, then `operator delete` with bit 0 of `flags`.
#[test]
fn rc_scalar_delete() {
    Diff::new(entry!(
        0x006e_6280,
        raycast::scalar_delete(
            Ptr<raycast::PathingSearchRayCast>,
            u32,
        ) -> Ptr<raycast::PathingSearchRayCast>
    ))
    .common()
    .plain(0x006e_6280)
    .inputs(&[Input::Word, Input::Flag])
    .setup(|e, case| {
        rc_ins(e);
        let this = e.mem.alloc(0x94);
        e.mem.set_u32(this + 4, 0x77);
        e.mem.set_u32(this + 0x2c, 0x88);
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

/// The destructor: the vtable, the goal then the start location destroyed.
#[test]
fn rc_destruct() {
    Diff::new(entry!(
        0x006e_62b0,
        raycast::destruct(Ptr<raycast::PathingSearchRayCast>)
    ))
    .common()
    .plain(0x006e_62b0)
    .inputs(&[Input::Word])
    .setup(|e, _| {
        rc_ins(e);
        let this = e.mem.alloc(0x94);
        e.mem.set_u32(this + 4, 0x77);
        e.mem.set_u32(this + 0x2c, 0x88);
        vec![this]
    })
    .run()
    .assert_same();
}

/// `BuildPath`: the type and the actor radius taken, the goal copied and the bounds set from the
/// edges for `RCRT_START`/`RCRT_GOAL`; the casts between the goal and the first edge, the hit
/// adding the goal and a point near the edge as the nodes, the miss removing the edge; the no-mesh
/// case with its bounds square and the under-water single cast or the stepped casts.
#[test]
fn rc_build_path() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006e_6320,
            raycast::build_path(
                Ptr<raycast::PathingSearchRayCast>,
                Ptr<raycast::RayCastPathRequest>,
                Ptr<raycast::RayCastPath>,
            ) -> u32
        ))
        .common()
        .by(base)
        // The min/max, scale, Havok vector, filter store, array clear, holder, ftol, memmove:
        // by address.
        .goes_by_address(&[
            0x0040_4010,
            0x0040_ebd0,
            0x0045_bb20,
            0x004a_3e00,
            0x008c_71b0,
            0x0084_54f0,
            0x0042_fb00,
            0x0042_fa40,
            0x00ec_62c0,
            0x00ec_7230,
        ])
        .plain(0x006e_6320)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3]),                               // the request's type
            Input::Of(&[0, 1]),                                     // a cast hits
            Input::Of(&[0, 0xc248_0000, 0x4248_0000]),              // the water height
            Input::Of(&[0, 0x4200_0000, 0x4280_0000, 0x7fc0_0000]), // the hit point's z offset
            Input::Of(&[0, 1, 2, 11]), // the edge count (11 reaches the 10-cast limit)
            Input::Of(&[0x4120_0000, 0x4248_0000]), // the request's radius
            Input::Of(&[0, 1]),        // the origin has a cell
            Input::Of(&[0, 1]),        // the edge's info resolves a mesh
        ])
        .max_cases(128)
        .setup(|e, case| {
            let w = world(e);
            rc_ins(e);
            let cell = if case.word(6) == 1 {
                rc_cell(e, f32::from_bits(case.word(2)), case.word(1) == 1)
            } else {
                0
            };
            let initial = e.mem.alloc(0xb0);
            e.mem.set_f32(initial + 0x68, f32::from_bits(case.word(5)));
            e.mem.set_u32(initial + 0xc + 0x18, cell);
            let request = e.mem.alloc(0x68);
            e.mem.set_u32(request, case.word(0));
            e.mem.set_u32(request + 4, initial);
            point_at(e, request + 0x08 + 4, [0, 0, 0x4120_0000]);
            e.mem.set_u32(request + 0x08 + 0x18, cell);
            point_at(
                e,
                request + 0x30 + 4,
                [0x41f0_0000, 0x4220_0000, 0x4140_0000],
            );
            e.mem.set_u32(request + 0x30 + 0x18, cell);
            let n = case.word(4);
            // The edge's info always resolves, or not when its navmesh is null.
            e.mem
                .set_u32(w.info + 0x54, if case.word(7) == 1 { w.mesh } else { 0 });
            let ebuf = e.mem.alloc(0x120);
            for i in 0..n {
                let edge = ebuf + 0x18 * i;
                e.mem.set_u32(edge, w.info);
                e.mem.set_u16(edge + 4, 1);
                point_at(
                    e,
                    edge + 0xc,
                    [
                        (f32::from_bits(0x42c8_0000) + 2.0 * i as f32).to_bits(),
                        0,
                        0,
                    ],
                );
            }
            let vt = vtable(e);
            e.mem.set_u32(request + 0x58, vt);
            e.mem.set_u32(request + 0x58 + 4, ebuf);
            e.mem.set_u32(request + 0x58 + 8, n);
            e.mem.set_u32(request + 0x58 + 0xc, n.max(2));
            let hit = case.word(1) == 1;
            let dz = f32::from_bits(case.word(3));
            e.register_double(0x006e_6f90, move |e, a| {
                let bytes = e.mem.bytes(a[2], 0xc);
                e.mem.write(a[3], &bytes);
                e.mem.set_f32(a[3] + 8, e.mem.f32(a[3] + 8) + dz);
                // The exe raises the ray's cast counter at +0x88 on every cast.
                let count = e.mem.u32(a[0] + 0x88).wrapping_add(1);
                e.mem.set_u32(a[0] + 0x88, count);
                ret(u32::from(hit))
            });
            let this = e.mem.alloc(0x94);
            let path = e.mem.alloc(0x18);
            e.mem.set_u32(path + 4, 0x55);
            let nodes = e.mem.alloc(0xa0);
            e.mem.set_u32(path + 8 + 4, nodes);
            e.mem.set_u32(path + 8 + 8, 0);
            vec![this, request, path]
        })
        .run()
        .assert_same();
    }
}

/// The cache built over the bounds' AABB on the request's origin cell's Havok world.
#[test]
fn rc_build_cache() {
    Diff::new(entry!(
        0x006e_6ae0,
        raycast::build_cache(Ptr<raycast::PathingSearchRayCast>)
    ))
    .common()
    .goes_by_address(&[0x004a_3e00])
    .plain(0x006e_6ae0)
    .inputs(&[Input::Word])
    .setup(|e, _| {
        rc_ins(e);
        let this = e.mem.alloc(0x94);
        let initial = e.mem.alloc(0xb0);
        let cell = rc_cell(e, 0.0, false);
        e.mem.set_u32(initial + 0xc + 0x18, cell);
        e.mem.set_u32(this + 0x54, initial);
        point_at(e, this + 0x5c, [ONE, TWO, HALF]);
        point_at(e, this + 0x68, [TEN, TEN, TEN]);
        vec![this]
    })
    .run()
    .assert_same();
}

/// The cache freed and cleared.
#[test]
fn rc_free_cache() {
    Diff::new(entry!(
        0x006e_6bd0,
        raycast::free_cache(Ptr<raycast::PathingSearchRayCast>)
    ))
    .common()
    .plain(0x006e_6bd0)
    .inputs(&[Input::Word, Input::Of(&[0, 0xcac0])])
    .setup(|e, case| {
        rc_ins(e);
        let this = e.mem.alloc(0x94);
        e.mem.set_u32(this + 0x78, case.word(1));
        vec![this]
    })
    .run()
    .assert_same();
}

/// `InitRayCasts`: false without a cell or without its Havok world; else the filter, the cache,
/// the pick data and the collector built, true.
#[test]
fn rc_init_ray_casts() {
    Diff::new(entry!(
        0x006e_6c00,
        raycast::init_ray_casts(Ptr<raycast::PathingSearchRayCast>) -> bool
    ))
    .common()
    .goes_by_address(&[0x008c_71b0, 0x004a_3e00])
    .plain(0x006e_6c00)
    .inputs(&[
        Input::Word,
        Input::Of(&[0, 1, 2]), // the origin's cell: none, without a world, with one
        Input::Of(&[0, 1]),    // the placement returns 0
    ])
    .setup(|e, case| {
        rc_ins(e);
        let cell = match case.word(1) {
            0 => 0,
            1 => e.mem.alloc(8),
            _ => rc_cell(e, 0.0, false),
        };
        let this = e.mem.alloc(0x94);
        let initial = e.mem.alloc(0xb0);
        e.mem.set_u32(initial + 0xc + 0x18, cell);
        e.mem.set_u32(this + 0x54, initial);
        vec![this]
    })
    .run()
    .assert_same();
}

/// The ray cast data released: the cache, the collector (virtual +4 then the aligned free) and
/// the pick data.
#[test]
fn rc_release() {
    Diff::new(entry!(
        0x006e_6db0,
        raycast::release_ray_casts(Ptr<raycast::PathingSearchRayCast>)
    ))
    .common()
    .plain(0x006e_6db0)
    .inputs(&[Input::Word, Input::Flag])
    .setup(|e, case| {
        rc_ins(e);
        let this = e.mem.alloc(0x94);
        e.mem.set_u32(this + 0x78, 0xcac0);
        if case.word(1) == 1 {
            let cvt = e.mem.alloc(0x10);
            e.mem.set_u32(cvt + 4, VT_FN + 8);
            let collector = e.mem.alloc(0x70);
            e.mem.set_u32(collector, cvt);
            e.mem.set_u32(this + 0x84, collector);
            e.mem.set_u32(this + 0x80, 0x5150);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

/// The stepped cast: the direction unitized, the step count its length over the actor radius
/// truncated at the thread's precision, each step cast, the last to the end, succeeding when the
/// hit point is less than 64.0 above or below the end.
#[test]
fn rc_stepped_cast() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006e_6e40,
            raycast::stepped_cast(Ptr<raycast::PathingSearchRayCast>, Ptr, Ptr) -> bool
        ))
        .common()
        .by(base)
        .goes_by_address(&[0x0045_bb20, 0x00ec_62c0])
        .plain(0x006e_6e40)
        .inputs(&[
            Input::Word,
            Input::Of(&[0, 1]), // a fixed quotient near the rounding boundary
            // The hit point's z offset: 65 puts the height difference exactly at the limit 64.
            Input::Of(&[0, 0x4200_0000, 0x4280_0000, 0x4281_0000, 0x7fc0_0000]),
            Input::Of(&[0, 1]), // a cast hits (a nonzero offset or the fixed quotient does too)
            Input::Of(&[0x4200_0000, 0x4248_0000, 0x42c8_0000]), // the actor radius
        ])
        .setup(|e, case| {
            rc_ins(e);
            let this = e.mem.alloc(0x94);
            if case.word(1) == 1 {
                // The quotient 3 - 1/16777215: 3.0 in 24 bits, below 3 in 53.
                e.mem
                    .set_u32(this + 0x74, (16777215.0f32 / 262144.0).to_bits());
                e.register_double(0x0045_7910, |_, _| {
                    ret_f(f64::from(50331644.0f32 / 262144.0))
                });
            } else {
                e.mem.set_u32(this + 0x74, case.word(4));
            }
            let dz = f32::from_bits(case.word(2));
            let hit = case.word(1) == 1 || case.word(2) != 0 || case.word(3) == 1;
            e.register_double(0x006e_6f90, move |e, a| {
                let bytes = e.mem.bytes(a[2], 0xc);
                e.mem.write(a[3], &bytes);
                e.mem.set_f32(a[3] + 8, e.mem.f32(a[3] + 8) + dz);
                ret(u32::from(hit))
            });
            let start = point(e, [0, 0, 0]);
            let end = point(e, [0x4348_0000, 0, 0x3f80_0000]);
            vec![this, start, end]
        })
        .run()
        .assert_same();
    }
}

/// The single cast: the pick result and collector reset, the cast counted, both points set, the
/// cast through the world's virtual +0xC8, succeeding on no hit.
#[test]
fn rc_single_cast() {
    Diff::new(entry!(
        0x006e_7190,
        raycast::single_cast(Ptr<raycast::PathingSearchRayCast>, Ptr, Ptr) -> bool
    ))
    .common()
    .plain(0x006e_7190)
    .inputs(&[Input::Word, Input::Flag])
    .setup(|e, case| {
        rc_ins(e);
        let this = e.mem.alloc(0x94);
        let cell = rc_cell(e, 0.0, case.word(1) == 1);
        e.mem.set_u32(this + 0x7c, e.mem.u32(cell));
        e.mem.set_u32(this + 0x80, 0x5100);
        e.mem.set_u32(this + 0x84, 0x5200);
        e.mem.set_u32(this + 0x88, 4);
        vec![this, 0x10, 0x20]
    })
    .run()
    .assert_same();
}

/// The bounds set around the edges' points and the goal: from FLT_MAX/-FLT_MAX through the
/// min/max of each component.
#[test]
fn rc_edge_bounds() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006e_7230,
            raycast::edge_bounds(Ptr<raycast::PathingSearchRayCast>, Ptr<SimpleArray>)
        ))
        .common()
        .by(base)
        .goes_by_address(&[0x0040_4010, 0x0040_ebd0])
        .plain(0x006e_7230)
        .inputs(&[
            Input::Word,
            Input::F32,
            Input::F32Swept(ONE),
            Input::F32Swept(MINUS_ONE),
            Input::Of(&[0, 1, 2]),
            Input::F32,
            Input::F32Swept(TEN),
            Input::F32Swept(TWO),
        ])
        .max_cases(256)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            rc_ins(e);
            let this = e.mem.alloc(0x94);
            point_at(
                e,
                this + 0x2c + 4,
                [bits(case, 1), bits(case, 2), bits(case, 3)],
            );
            let buffer = e.mem.alloc(0x30);
            point_at(
                e,
                buffer + 0xc,
                [bits(case, 5), bits(case, 6), bits(case, 7)],
            );
            point_at(e, buffer + 0x18 + 0xc, [TEN, 0x4348_0000, 0x4348_0000]);
            let edges = array(e, buffer, case.word(4), 2);
            vec![this, edges]
        })
        .run()
        .assert_same();
    }
}

/// The edge removal: in place, or into a new buffer of the shrunk capacity when the array should
/// shrink.
#[test]
fn rc_remove_edge() {
    Diff::new(entry!(
        0x006e_7500,
        raycast::remove_edge(Ptr<SimpleArray>, u32, bool)
    ))
    .common()
    .goes_by_address(&[0x00ec_7230])
    .plain(0x006e_7500)
    .inputs(&[
        Input::Word,
        Input::Of(&[0, 1, 2, 4]),
        Input::Flag,
        Input::Of(&[0x20, 0x10]),
    ])
    .setup(|e, case| {
        rc_ins(e);
        // The vtable's allocate slot makes room for 0x18-byte elements.
        e.register(VT_FN + 4, |e, a| ret(e.mem.alloc(a[1].max(1) * 0x18)));
        let buffer = e.mem.alloc(0x18 * 5);
        for i in 0..5u32 {
            e.mem.set_u32(buffer + 0x18 * i, 0x1000 + i);
        }
        let array = array(e, buffer, 5, case.word(3));
        vec![array, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

// ---- Unnamed cdecl geometry helpers (run_006b9790) ----

/// Two float inputs: one from the operand classes, one swept.
const P2: [Input; 2] = [Input::F32, Input::F32Swept(ONE)];

/// A 2D point of two case floats from argument `i`.
fn case_point2(e: &mut Engine, case: &Case, i: usize) -> u32 {
    let a = e.mem.alloc(8);
    e.mem.set_u32(a, bits(case, i));
    e.mem.set_u32(a + 4, bits(case, i + 1));
    a
}

/// The barycentric weights through local 2D copies of the four points: `00452dc0` builds each
/// local (the dispatch family's `point2_new`), then `006b9820` runs on them.
#[test]
fn geo_barycentric_copied() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006b_9790,
            geometry::barycentric_copied(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>, Ptr) -> bool
        ))
        .common()
        .by(base)
        // The 2D point constructor `00452dc0` (dispatch family) goes by address.
        .goes_by_address(&[0x0045_2dc0])
        .plain(0x006b_9790)
        .inputs(&inputs(&[&P3, &P3, &P3, &P3]))
        .max_cases(256)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x0045_2dc0, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                e.mem.set_u32(a[0] + 4, a[2]);
                ret(a[0])
            });
            let out = e.mem.alloc(0xc);
            vec![
                case_point(e, case, 0),
                case_point(e, case, 3),
                case_point(e, case, 6),
                case_point(e, case, 9),
                out,
            ]
        })
        .run()
        .assert_same();
    }
}

/// The barycentric coordinates of a 2D point in a 2D triangle: three weights times `1 / d`, or
/// false on an ordered zero area.
#[test]
fn geo_barycentric_2d() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006b_9820,
            geometry::barycentric_2d(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>, Ptr) -> bool
        ))
        .common()
        .by(base)
        .plain(0x006b_9820)
        .inputs(&inputs(&[&P2, &P2, &P2, &P2]))
        .max_cases(256)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            stand_ins(e);
            let out = e.mem.alloc(0xc);
            vec![
                case_point2(e, case, 0),
                case_point2(e, case, 2),
                case_point2(e, case, 4),
                case_point2(e, case, 6),
                out,
            ]
        })
        .run()
        .assert_same();
    }
}

/// The distance from a point to a line: the foot of the perpendicular, then the root of the
/// squared distance.
#[test]
fn geo_distance_to_line() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006b_9940,
            geometry::distance_to_line(Ptr<_>, Ptr<_>, Ptr<_>) -> f32
        ))
        .common()
        .by(base)
        .plain(0x006b_9940)
        .inputs(&inputs(&[&P3, &P3, &P3]))
        .max_cases(256)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            stand_ins(e);
            vec![
                case_point(e, case, 0),
                case_point(e, case, 3),
                case_point(e, case, 6),
            ]
        })
        .run()
        .assert_same();
    }
}

/// The 2D dot product, stored to a float.
#[test]
fn geo_dot_2d() {
    for base in BY_THREAD {
        Diff::new(entry!(0x006b_99e0, geometry::dot_2d(Ptr<_>, Ptr<_>) -> f32))
            .common()
            .by(base)
            .plain(0x006b_99e0)
            .inputs(&inputs(&[&P2, &P2]))
            .max_cases(256)
            .float_sweep(FLOAT_SWEEP)
            .setup(|e, case| {
                stand_ins(e);
                vec![case_point2(e, case, 0), case_point2(e, case, 2)]
            })
            .run()
            .assert_same();
    }
}

/// Where a segment crosses a plane: -1 parallel in the plane, 0 parallel off it or outside the
/// segment, else 1 with the crossing point written.
#[test]
fn geo_segment_plane() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006b_9a10,
            geometry::segment_plane(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>) -> i32
        ))
        .common()
        .by(base)
        .plain(0x006b_9a10)
        .inputs(&inputs(&[&P3, &P3, &P3, &P3]))
        .max_cases(256)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            stand_ins(e);
            // The float `1e-7` at `0106c288` and the double `1.0` at `01012070`.
            e.map(0x0106_c000, 0x1000);
            e.mem.set_u32(0x0106_c288, 1e-7f32.to_bits());
            e.mem.set_u64(0x0101_2070, 1.0f64.to_bits());
            let out = e.mem.alloc(0xc);
            vec![
                case_point(e, case, 0),
                case_point(e, case, 3),
                case_point(e, case, 6),
                case_point(e, case, 9),
                out,
            ]
        })
        .run()
        .assert_same();
    }
}

/// The closest point on a segment: an endpoint or `start + ratio * (end - start)`.
#[test]
fn geo_closest_on_segment() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006b_9c20,
            geometry::closest_on_segment(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>) -> Ptr<_>
        ))
        .common()
        .by(base)
        .plain(0x006b_9c20)
        .inputs(&inputs(&[&P3, &P3, &P3]))
        .max_cases(256)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            stand_ins(e);
            let out = e.mem.alloc(0xc);
            vec![
                out,
                case_point(e, case, 0),
                case_point(e, case, 3),
                case_point(e, case, 6),
            ]
        })
        .run()
        .assert_same();
    }
}

/// Whether two 2D segments cross: `a * b <= 0` and `c * (c + b - a) < 0`.
#[test]
fn geo_segments_cross() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006b_a010,
            geometry::segments_cross(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>) -> bool
        ))
        .common()
        .by(base)
        .plain(0x006b_a010)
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
            vec![p1, p2, p3, p4]
        })
        .run()
        .assert_same();
    }
}

/// The crossing test with the crossing point `p1 + t * (p2 - p1)` written to `out`.
#[test]
fn geo_crossing_at() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006b_a100,
            geometry::crossing_at(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>) -> bool
        ))
        .common()
        .by(base)
        .plain(0x006b_a100)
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
            let out = e.mem.alloc(0xc);
            vec![p1, p2, p3, p4, out]
        })
        .run()
        .assert_same();
    }
}

// ---- Navmesh maths (navmeshmath) ----

/// The 2D point where segment `a`-`b` meets line `c`-`d`, or the nearer end of `a`-`b`
/// (`cdecl(result, a, b, c, d)`).
#[test]
fn nm_segment_line_2d() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006b_a3d0,
            navmeshmath::segment_line_2d(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>) -> Ptr<_>
        ))
        .common()
        .by(base)
        .plain(0x006b_a3d0)
        .inputs(&inputs(&[
            &P3,
            &[Input::F32Swept(TEN), Input::F32Swept(0xc120_0000)],
        ]))
        .max_cases(256)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            stand_ins(e);
            let result = e.mem.alloc(8);
            let a = point(e, [0, 0, 0]);
            let b = case_point(e, case, 0);
            let c = point(e, [bits(case, 3), bits(case, 4), ONE]);
            let d = point(e, [0xc120_0000, TEN, ONE]);
            vec![result, a, b, c, d]
        })
        .run()
        .assert_same();
    }
}

/// The point where segment `a`-`b` meets line `c`-`d` in the XY plane, or the nearer end
/// (`cdecl(result, a, b, c, d)`); with `a` equal to `b`, `a`.
#[test]
fn nm_segment_line() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006b_a550,
            navmeshmath::segment_line(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>) -> Ptr<_>
        ))
        .common()
        .by(base)
        .plain(0x006b_a550)
        .inputs(&inputs(&[
            &P3,
            &[Input::F32Swept(TEN), Input::F32Swept(0xc120_0000)],
            &[Input::Flag],
        ]))
        .max_cases(256)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            stand_ins(e);
            let result = e.mem.alloc(0xc);
            let a = point(e, [0, 0, 0]);
            let b = if case.word(5) == 1 {
                a
            } else {
                case_point(e, case, 0)
            };
            let c = point(e, [bits(case, 3), bits(case, 4), ONE]);
            let d = point(e, [0xc120_0000, TEN, ONE]);
            vec![result, a, b, c, d]
        })
        .run()
        .assert_same();
    }
}

/// Where segment `c`-`d` meets the line through `a` and `b` (`cdecl(a, b, c, d, out)`); a null
/// `out` still answers, writing nothing.
#[test]
fn nm_line_hit_by_segment() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006b_a6e0,
            navmeshmath::line_hit_by_segment(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>) -> bool
        ))
        .common()
        .by(base)
        .plain(0x006b_a6e0)
        .inputs(&inputs(&[
            &P3,
            &[Input::F32Swept(TEN), Input::F32Swept(0xc120_0000)],
            &[Input::Flag],
        ]))
        .max_cases(256)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            stand_ins(e);
            // The exe's `1.0` double the translation's range test compares with.
            e.mem.set_u64(0x0101_2070, 1.0f64.to_bits());
            let a = point(e, [0, 0, 0]);
            let b = case_point(e, case, 0);
            let c = point(e, [bits(case, 3), bits(case, 4), ONE]);
            let d = point(e, [0xc120_0000, TEN, ONE]);
            let out = if case.word(5) == 1 {
                0
            } else {
                e.mem.alloc(0xc)
            };
            vec![a, b, c, d, out]
        })
        .run()
        .assert_same();
    }
}

/// Where segment `a`-`b` meets the line through `c` and `d` (`cdecl(a, b, c, d, out)`); a null
/// `out` still answers, writing nothing.
#[test]
fn nm_segment_hit_by_line() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006b_a7e0,
            navmeshmath::segment_hit_by_line(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>) -> bool
        ))
        .common()
        .by(base)
        .plain(0x006b_a7e0)
        .inputs(&inputs(&[
            &P3,
            &[Input::F32Swept(TEN), Input::F32Swept(0xc120_0000)],
            &[Input::Flag],
        ]))
        .max_cases(256)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            stand_ins(e);
            // The exe's `1.0` double the translation's range test compares with.
            e.mem.set_u64(0x0101_2070, 1.0f64.to_bits());
            let a = point(e, [0, 0, 0]);
            let b = case_point(e, case, 0);
            let c = point(e, [bits(case, 3), bits(case, 4), ONE]);
            let d = point(e, [0xc120_0000, TEN, ONE]);
            let out = if case.word(5) == 1 {
                0
            } else {
                e.mem.alloc(0xc)
            };
            vec![a, b, c, d, out]
        })
        .run()
        .assert_same();
    }
}

/// The two tangent points from `point` to the circle of `radius` around `center`
/// (`cdecl(center, radius, point, first, second)`); a point inside the circle leaves the outputs
/// untouched.
#[test]
fn nm_circle_tangents() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006b_a8c0,
            navmeshmath::circle_tangents(Ptr<_>, f32, Ptr<_>, Ptr<_>, Ptr<_>) -> bool
        ))
        .common()
        .by(base)
        .plain(0x006b_a8c0)
        .inputs(&inputs(&[&P3, &[Input::F32Swept(TWO)], &P3]))
        .max_cases(256)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            stand_ins(e);
            let center = case_point(e, case, 0);
            let from = case_point(e, case, 4);
            let first = e.mem.alloc(0xc);
            let second = e.mem.alloc(0xc);
            vec![center, bits(case, 3), from, first, second]
        })
        .run()
        .assert_same();
    }
}

/// Whether segment `a`-`b` comes closer than `radius` to `center`
/// (`cdecl(a, b, center, radius)`).
#[test]
fn nm_segment_circle_intersection() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006b_a9e0,
            navmeshmath::segment_circle_intersection(Ptr<_>, Ptr<_>, Ptr<_>, f32) -> bool
        ))
        .common()
        .by(base)
        .plain(0x006b_a9e0)
        .inputs(&inputs(&[&P3, &[Input::F32Swept(TWO)]]))
        .max_cases(256)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            stand_ins(e);
            let a = point(e, [0, 0, 0]);
            let b = point(e, [TEN, ONE, 0]);
            let center = case_point(e, case, 0);
            vec![a, b, center, bits(case, 3)]
        })
        .run()
        .assert_same();
    }
}

// ---- The 6-byte element array, the EdgeExtraInfo loaders and the grid (run_0069d0f0) ----

/// The element loop: the placement `operator new` (`006e6da0(6, element)`) on each of the `count`
/// 6-byte elements from `data`.
#[test]
fn ea_construct() {
    Diff::new(entry!(
        0x0069_d0f0,
        element_array::construct_elements(Ptr, u32, u32)
    ))
    .common()
    .plain(0x0069_d0f0)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3, 7])])
    .setup(|e, case| {
        stand_ins(e);
        let this = e.mem.alloc(8);
        let data = e.mem.alloc(0x40);
        vec![this, data, case.word(1)]
    })
    .run()
    .assert_same();
}

/// The array initializer: clears buffer, size and capacity; reserves `max(reserve, size)` through
/// the vtable's allocate slot when that is not 0, setting the capacity; constructs `size`
/// elements (`0069d0f0`) when `size` is not 0, setting the size.
#[test]
fn ea_init() {
    Diff::new(entry!(
        0x0069_d140,
        element_array::init_element_array(Ptr<_>, u32, u32)
    ))
    .common()
    .plain(0x0069_d140)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 5]), Input::Of(&[0, 1, 3, 4, 6])])
    .setup(|e, case| {
        stand_ins(e);
        let a = array(e, 0, 0, 0);
        vec![a, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

/// The `EdgeExtraInfo` loader: `eType` from the first word of the chunk (byte-reversed in place
/// when the file has the other byte order), then the portal load at `+4` with the `TES`
/// singleton's navmesh info map.
#[test]
fn ea_load() {
    Diff::new(entry!(
        0x0069_d1d0,
        element_array::edge_extra_info_load(Ptr, Ptr, u32)
    ))
    .common()
    .plain(0x0069_d1d0)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[2, 0x11223344, 0x0a0b0c0d])])
    .setup(|e, case| {
        stand_ins(e);
        let swaps = case.word(0) != 0;
        e.register_double(0x0040_1680, move |_, _| ret(u32::from(swaps)));
        e.register(0x0040_1080, |e, a| {
            let v = e.mem.u32(a[0]);
            e.mem.set_u32(a[0], v.swap_bytes());
            ret(0)
        });
        e.register(0x0069_dfd0, |_, _| Ret::default());
        let info = e.mem.alloc(0xc);
        e.mem.set_u32(info, 9);
        let file = e.mem.alloc(8);
        e.mem.set_u32(file, 0x5a5a_5a5a);
        let data = e.mem.alloc(0x10);
        e.mem.set_u32(data, case.word(1));
        vec![info, file, data]
    })
    .run()
    .assert_same();
}

/// The other `EdgeExtraInfo` loader: `eType` set to 0, the portal loaded from `data` itself.
#[test]
fn ea_load_old() {
    Diff::new(entry!(
        0x0069_d240,
        element_array::edge_extra_info_load_old(Ptr, Ptr, u32)
    ))
    .common()
    .plain(0x0069_d240)
    .inputs(&[Input::Of(&[0, 0x11223344, 0x7f800001])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x0069_dfd0, |_, _| Ret::default());
        let info = e.mem.alloc(0xc);
        e.mem.set_u32(info, 9);
        let file = e.mem.alloc(8);
        let data = e.mem.alloc(0x10);
        e.mem.set_u32(data, case.word(0));
        vec![info, file, data]
    })
    .run()
    .assert_same();
}

/// The grid constructor: `side` 0, the point constructor on both bounds, the cells null, the
/// minimum x bound the `float` at `01016970` copied through the x87 (a signalling NaN quieted).
#[test]
fn ea_grid_new() {
    Diff::new(entry!(
        0x0069_d280,
        element_array::grid_new(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .plain(0x0069_d280)
    .inputs(&[Input::Word])
    .setup(|e, _| {
        stand_ins(e);
        e.mem.set_u32(0x0101_6970, 0x7f80_0001);
        let g = e.mem.alloc(0x28);
        e.mem.set_u32(g, 4);
        e.mem.set_u32(g + 0xc, 0x1234_5678);
        e.mem.set_u32(g + 0x24, 0x1234);
        vec![g]
    })
    .run()
    .assert_same();
}

/// The grid reset: no cells, cells with no count word (operator delete on it), cells counted
/// (their vtable's slot 0 with flags 3); then `side` 0 and the minimum x bound `FLT_MAX`.
#[test]
fn ea_grid_reset() {
    Diff::new(entry!(0x0069_d2d0, element_array::grid_reset(Ptr<_>)))
        .common()
        .plain(0x0069_d2d0)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x0040_1030, |_, _| Ret::default());
            e.register(VT_FN, |_, _| Ret::default());
            let g = e.mem.alloc(0x28);
            e.mem.set_u32(g, 4);
            e.mem.set_u32(g + 0xc, 0);
            let block = e.mem.alloc(0x40);
            match case.word(0) {
                0 => e.mem.set_u32(g + 0x24, 0),
                1 => {
                    e.mem.set_u32(block, 0);
                    e.mem.set_u32(g + 0x24, block + 4);
                }
                _ => {
                    e.mem.set_u32(block, 2);
                    let vt = vtable(e);
                    e.mem.set_u32(block + 4, vt);
                    e.mem.set_u32(g + 0x24, block + 4);
                }
            }
            vec![g]
        })
        .run()
        .assert_same();
}

/// The cell collection: the triangles of the cell of `point` appended to the list (`00691820`),
/// the list sorted (`0069aeb0`), the indexes equal to the one before gathered in a local word
/// array and removed from the last to the first (`0069add0`).
#[test]
fn ea_collect() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x0069_d4b0,
            element_array::grid_collect_triangles(Ptr<_>, Ptr<_>, u32, Ptr<_>)
        ))
        .common()
        // The `_ftol2` `typed_call!` (crt family) goes by address.
        .goes_by_address(&[0x00ec_62c0])
        .by(base)
        .plain(0x0069_d4b0)
        .inputs(&inputs(&[
            &[Input::F32, Input::F32Swept(0x40a0_0000)],
            &[Input::Of(&[0, 1])],
        ]))
        // Each case runs the collect loop's calls, so the sweep is narrower than most.
        .float_sweep(8)
        .setup(|e, case| {
            let w = world(e);
            // The cell list's element slot, and the sort, duplicate-index and remove doubles.
            e.register(0x005e_eda0, |e, a| {
                (e.mem.u32(a[0] + 4) + 2 * a[1]).into_ret()
            });
            e.register(0x0069_aeb0, |e, a| {
                let size = e.mem.u32(a[0] + 8);
                let buffer = e.mem.u32(a[0] + 4);
                let mut items: Vec<u16> = (0..size).map(|i| e.mem.u16(buffer + 2 * i)).collect();
                items.sort_unstable();
                for (i, v) in items.iter().enumerate() {
                    e.mem.set_u16(buffer + 2 * i as u32, *v);
                }
                Ret::default()
            });
            e.register(0x0043_8660, |e, a| {
                let buffer = e.mem.alloc(0x20);
                e.mem.set_u32(a[0] + 4, buffer);
                e.mem.set_u32(a[0] + 8, 0);
                ret(a[0])
            });
            e.register(0x007c_b2e0, |e, a| {
                let size = e.mem.u32(a[0] + 8);
                let value = e.mem.u32(a[1]);
                let buffer = e.mem.u32(a[0] + 4);
                e.mem.set_u32(buffer + 4 * size, value);
                e.mem.set_u32(a[0] + 8, size + 1);
                ret(0)
            });
            e.register(0x0043_8690, |_, _| Ret::default());
            e.register(0x0069_add0, |e, a| {
                let size = e.mem.u32(a[0] + 8);
                let buffer = e.mem.u32(a[0] + 4);
                for i in a[1]..size.saturating_sub(1) {
                    let v = e.mem.u16(buffer + 2 * (i + 1));
                    e.mem.set_u16(buffer + 2 * i, v);
                }
                e.mem.set_u32(a[0] + 8, size.saturating_sub(1));
                Ret::default()
            });
            let grid = w.mesh + 0xa8;
            let p = point(e, [bits(case, 0), bits(case, 1), ONE]);
            let data = e.mem.alloc(0x80);
            let list = array(e, data, 0, 0x40);
            vec![grid, p, case.word(2), list]
        })
        .run()
        .assert_same();
    }
}

/// The cell corner: `column * cell_x + min.x`, `row * cell_y + min.y` and the minimum z bound
/// written to `out` by `00416870`.
#[test]
fn ea_corner() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x0069_d790,
            element_array::grid_cell_corner(Ptr<_>, Ptr<_>, u32, u32) -> Ptr
        ))
        .common()
        .by(base)
        .plain(0x0069_d790)
        .inputs(&inputs(&[
            &[Input::Of(&[0, 1, 2, 3, 12])],
            &[Input::Of(&[0, 1, 3])],
            &[Input::F32, Input::F32Swept(TEN)],
        ]))
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            let w = world(e);
            let g = w.mesh + 0xa8;
            e.mem.set_u32(g + 4, bits(case, 2)); // cell_x
            e.mem.set_u32(g + 0xc, bits(case, 3)); // min_x
            e.mem.set_u32(g + 8, bits(case, 2)); // cell_y, as cell_x
            e.mem.set_u32(g + 0x10, bits(case, 3)); // min_y, as min_x
            e.mem.set_u32(g + 0x14, TEN); // min_z
            let out = e.mem.alloc(0xc);
            e.mem.set_u32(out, 0xdead_beef);
            e.mem.set_u32(out + 4, 0x7f80_0001);
            vec![g, out, case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
    }
}

/// The grid set-up: both bounds copied, the side sized from the triangle count (1 up to 16, else
/// `count / 50 + 2` clamped to 2..12 by `00647bd0`), the box's size divided by the side
/// (`004941c0`) with the absolute x and y stored as the cell lengths, then the `side * side`
/// cells allocated behind a count word (`operator new`, `00ec782f`) — or no cells when the
/// allocation fails.
#[test]
fn ea_setup() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x0069_d800,
            element_array::grid_setup(Ptr<_>, Ptr, Ptr, u32)
        ))
        .common()
        .by(base)
        .plain(0x0069_d800)
        .inputs(&inputs(&[
            &[Input::Of(&[0, 1, 16, 17, 100, 150, 2000, 0xffff_ffff])],
            &[Input::Of(&[0, 1])],
            &[Input::F32, Input::F32Swept(0x41a0_0000), Input::F32Swept(0)],
        ]))
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            stand_ins(e);
            let fail = case.word(1) != 0;
            e.register_double(0x0040_1000, move |e, a| {
                if fail {
                    ret(0)
                } else {
                    e.mem.alloc(a[0].max(1)).into_ret()
                }
            });
            e.register(0x00ec_782f, |_, _| Ret::default());
            let g = e.mem.alloc(0x28);
            e.mem.set_u32(g, 9);
            let min = point(e, [ONE, TWO, HALF]);
            let max = case_point(e, case, 2);
            vec![g, min, max, case.word(0)]
        })
        .run()
        .assert_same();
    }
}

/// The doubles the load/save helpers of run_006b4850 call: a real `00401460` copy, the file's
/// byte `00401680` and the save flag `00401500`, the word fix-up `00401080` (byte-swapping when
/// `fix_swaps`), the allocation `00401000` (failing when `alloc_fails`), the extra object's
/// constructor `0069bcf0`, load `0069c8f0`, size `0069c460` and save `0069c4c0`, the element's
/// fill `00690860`, the local's constructor `0042fb00` and destructor `0042fa40`, and the compile
/// index `00485d50`.

/// The doubles the load/save helpers of run_006b4850 call: a real `00401460` copy, the file's
/// byte `00401680` and the save flag `00401500`, the word fix-up `00401080` (byte-swapping when
/// `fix_swaps`), the allocation `00401000` (failing when `alloc_fails`), the extra object's
/// constructor `0069bcf0`, load `0069c8f0`, size `0069c460` and save `0069c4c0`, the element's
/// fill `00690860`, the local's constructor `0042fb00` and destructor `0042fa40`, and the compile
/// index `00485d50`.
fn ls_doubles(
    e: &mut Engine,
    file_flag: bool,
    save_flag: bool,
    extra_size: u32,
    alloc_fails: bool,
    fix_swaps: bool,
) {
    e.register(0x0040_1460, |e, a| {
        let bytes = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0], &bytes);
        Ret::default()
    });
    e.register_double(0x0040_1680, move |_, _| {
        if file_flag {
            1u32.into_ret()
        } else {
            Ret::default()
        }
    });
    e.register_double(0x0040_1500, move |_, _| {
        if save_flag {
            0x101u32.into_ret()
        } else {
            0x100u32.into_ret()
        }
    });
    e.register_double(0x0040_1080, move |e, a| {
        if fix_swaps {
            let word = e.mem.u32(a[0]);
            e.mem.set_u32(a[0], word.swap_bytes());
        }
        Ret::default()
    });
    e.register_double(0x0040_1000, move |e, a| {
        if alloc_fails {
            Ret::default()
        } else {
            e.mem.alloc(a[0]).into_ret()
        }
    });
    e.register(0x0069_bcf0, |_, a| a[0].into_ret());
    e.register(0x0069_c8f0, |_, _| Ret::default());
    e.register_double(0x0069_c460, move |_, _| extra_size.into_ret());
    e.register(0x0069_c4c0, |_, _| Ret::default());
    // `00690860` (`info_get_mesh`) is a pathing member now: it runs for real, reading the info's
    // mesh word at +0x54 and holding it into the out word (the holder chain's callees are the
    // extra-data stand-ins below). The infos it is called on carry their mesh word there.
    e.register_double(0x0042_fb00, |e, a| {
        e.mem.set_u32(a[0], 0);
        ret(a[0])
    });
    e.register(0x0042_fa40, |_, _| Ret::default());
    e.register(0x0048_5d50, |_, _| Ret::default());
}

/// The scalar deleting destructor: the body `0069bda0` runs on `this`, `this` is freed with
/// `00401030` when bit 0 of `flags` is set, and `this` comes back.
#[test]
fn ls_delete() {
    Diff::new(entry!(0x006b_4850, loadsave::scalar_delete(Ptr, u32) -> Ptr))
        .common()
        .plain(0x006b_4850)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 0xffff_ffff])])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x0069_bda0, |_, _| Ret::default());
            e.register(0x0040_1030, |_, _| Ret::default());
            let this = e.mem.alloc(0x60);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

/// The fixed-part load: each field copied from the record and, when the file's byte is set,
/// fixed up word by word; the compile index `00485d50` given for +0 and +4; the 0x38-byte object
/// at +0x58 made (null when the allocation fails) and read when bit 0x20 of +8 is set, the data
/// moving on by its size; the version word read with `version` 10 or more.
#[test]
fn ls_load() {
    Diff::new(entry!(
        0x006b_4b50,
        loadsave::load_fixed_part(Ptr, u32, Ptr, i32)
    ))
    .common()
    .goes_by_address(&[0x0040_1460])
    // The compile index `00485d50` (forms family) goes by address.
    .goes_by_address(&[0x0048_5d50])
    .plain(0x006b_4b50)
    .inputs(&[
        Input::Of(&[0, 1]),                 // the file's byte
        Input::Of(&[0x1, 0x20, 0x21, 0x0]), // the flags word read to +8
        Input::Of(&[0, 1, 2]), // the extra object: allocated, allocation fails, present
        Input::Of(&[9, 10, 11]), // version
    ])
    .setup(|e, case| {
        stand_ins(e);
        ls_doubles(e, case.word(0) != 0, false, 0x10, case.word(2) == 1, false);
        let this = e.mem.alloc(0x60);
        if case.word(2) == 2 {
            // An object already at +0x58: no allocation, it just loads.
            e.mem.set_u32(this + 0x58, 0x5000);
        }
        let data = e.mem.alloc(0x40);
        e.mem.set_u32(data, case.word(1));
        for i in 1..16u32 {
            e.mem.set_u32(data + 4 * i, 0x100 + i);
        }
        let file = e.mem.alloc(0x300);
        vec![this, data, file, case.word(3)]
    })
    .run()
    .assert_same();
}

/// The fixed part's byte count: 0x1c plus 4, plus the extra object's size when there is one.
#[test]
fn ls_fixed_size() {
    Diff::new(entry!(0x006b_4880, loadsave::fixed_part_size(Ptr) -> u32))
        .common()
        .plain(0x006b_4880)
        .inputs(&[
            Input::Of(&[0, 1]),                 // an object at +0x58
            Input::Of(&[0, 0x10, 0xffff_ffff]), // its size
        ])
        .setup(|e, case| {
            stand_ins(e);
            let extra_size = case.word(1);
            e.register_double(0x0069_c460, move |_, _| extra_size.into_ret());
            let this = e.mem.alloc(0x60);
            if case.word(0) != 0 {
                e.mem.set_u32(this + 0x58, 0x5000);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

/// The fixed-part save: each field put in a local, fixed up there when the save flag is set and
/// copied out; the word at +0 replaced by `0084e3a0` of the object at +0x54 when there is one
/// and its answer differs (asked twice); the word at +4 set to `0084e3a0` of the object at
/// +0x1c; the extra object at +0x58 writing itself and moving the data on by its size; last the
/// float at +0x20, quieted through the x87.
#[test]

/// The fixed-part save: each field put in a local, fixed up there when the save flag is set and
/// copied out; the word at +0 replaced by `0084e3a0` of the object at +0x54 when there is one
/// and its answer differs (asked twice); the word at +4 set to `0084e3a0` of the object at
/// +0x1c; the extra object at +0x58 writing itself and moving the data on by its size; last the
/// float at +0x20, quieted through the x87.
#[test]
fn ls_save() {
    Diff::new(entry!(0x006b_48f0, loadsave::save_fixed_part(Ptr, u32)))
        .common()
        .goes_by_address(&[0x0040_1460])
        .plain(0x006b_48f0)
        .inputs(&[
            Input::Of(&[0, 1]), // the save flag
            Input::Of(&[0, 1]), // an owner at +0x54
            Input::Of(&[0, 1]), // the owner's id differs from +0
            Input::Of(&[0, 1]), // the extra object at +0x58
            Input::Of(&[0, 0x7f80_0001, 0x7fc0_0001, 0x3f80_0000, 0xffc0_0001]), // the float at +0x20
        ])
        .setup(|e, case| {
            stand_ins(e);
            ls_doubles(e, false, case.word(0) != 0, 0x10, false, true);
            let this = e.mem.alloc(0x60);
            for i in 0..8u32 {
                e.mem.set_u32(this + 4 * i, 0x100 + i);
            }
            e.mem.set_u32(this + 0x20, case.word(4));
            if case.word(1) != 0 {
                let owner_id = if case.word(2) != 0 { 0x555 } else { 0x100 };
                let owner = e.mem.alloc(0x10);
                e.mem.set_u32(owner + 0xc, owner_id);
                e.mem.set_u32(this + 0x54, owner);
            }
            let object = e.mem.alloc(0x10);
            e.mem.set_u32(object + 0xc, 0x777);
            e.mem.set_u32(this + 0x1c, object);
            if case.word(3) != 0 {
                e.mem.set_u32(this + 0x58, 0x6000);
            }
            let data = e.mem.alloc(0x40);
            vec![this, data]
        })
        .run()
        .assert_same();
}

/// The connection arrays' byte count: a count word and 4 bytes per element for each of the
/// arrays at +0x24, +0x34 and +0x44.
#[test]
fn ls_connections_size() {
    Diff::new(entry!(0x006b_4e10, loadsave::connections_size(Ptr) -> u32))
        .common()
        .plain(0x006b_4e10)
        .inputs(&[
            Input::Of(&[0, 1, 4]),           // the first array's count
            Input::Of(&[0, 2]),              // the second array's count
            Input::Of(&[0, 3, 0x3fff_ffff]), // the third array's count
        ])
        .setup(|e, case| {
            stand_ins(e);
            let this = e.mem.alloc(0x50);
            e.mem.set_u32(this + 0x24 + 8, case.word(0));
            e.mem.set_u32(this + 0x34 + 8, case.word(1));
            e.mem.set_u32(this + 0x44 + 8, case.word(2));
            vec![this]
        })
        .run()
        .assert_same();
}

/// The connection arrays' save: each array's count first, then for the first two one word per
/// element through the constructed local, filled by the element's `00690860` (the slot left as
/// it is when that answers false), the word `0084e3a0` of the local's object; for the third, 0
/// for a null element and the element's `0084e3a0` otherwise; every word fixed up in the local
/// when the save flag is set.
#[test]

/// The connection arrays' save: each array's count first, then for the first two one word per
/// element through the constructed local, filled by the element's `00690860` (the slot left as
/// it is when that answers false), the word `0084e3a0` of the local's object; for the third, 0
/// for a null element and the element's `0084e3a0` otherwise; every word fixed up in the local
/// when the save flag is set.
#[test]
fn ls_save_connections() {
    Diff::new(entry!(0x006b_4e80, loadsave::save_connections(Ptr, u32)))
        .common()
        // The local's constructor and destructor (`0042fb00` / `0042fa40`, extra-data family) go
        // by address.
        .goes_by_address(&[0x0042_fb00, 0x0042_fa40])
        .plain(0x006b_4e80)
        .inputs(&[
            Input::Of(&[0, 1]),    // the save flag
            Input::Of(&[0, 1, 2]), // the first array's count
            Input::Of(&[0, 1]),    // the second array's count
            Input::Of(&[0, 1, 2]), // the third array's count
            Input::Of(&[0, 1]),    // the element's fill answers true
            Input::Of(&[0, 1]),    // the third array's first element is null
        ])
        .setup(|e, case| {
            stand_ins(e);
            ls_doubles(e, false, case.word(0) != 0, 0x10, false, true);
            let this = e.mem.alloc(0x50);
            // The elements: objects with an id at +0xc and their mesh word at +0x54 (the real
            // `00690860` reads it and holds it; when the fill is to answer false it stays 0).
            let fill = case.word(4) != 0;
            let element = |e: &mut Engine, id: u32| {
                let o = e.mem.alloc(0x58);
                e.mem.set_u32(o + 0xc, id);
                if fill {
                    e.mem.set_u32(o + 0x54, o);
                }
                o
            };
            let a = element(e, 0xa1);
            let b = element(e, 0xa2);
            let c = element(e, 0xb1);
            let d = element(e, 0xc1);
            let slots = e.mem.alloc(0x20);
            e.mem.set_u32(slots, a);
            e.mem.set_u32(slots + 4, b);
            e.mem.set_u32(slots + 8, c);
            e.mem
                .set_u32(slots + 0xc, if case.word(5) != 0 { 0 } else { d });
            e.mem.set_u32(slots + 0x10, d);
            // The arrays at +0x24, +0x34 and +0x44: data at +4, count at +8.
            e.mem.set_u32(this + 0x24 + 4, slots);
            e.mem.set_u32(this + 0x24 + 8, case.word(1));
            e.mem.set_u32(this + 0x34 + 4, slots + 8);
            e.mem.set_u32(this + 0x34 + 8, case.word(2));
            e.mem.set_u32(this + 0x44 + 4, slots + 0xc);
            e.mem.set_u32(this + 0x44 + 8, case.word(3));
            let out = e.mem.alloc(0x40);
            for i in 0..16u32 {
                e.mem.set_u32(out + 4 * i, 0xeeee);
            }
            vec![this, out]
        })
        .run()
        .assert_same();
}

// ---- The navmesh search's straight-line point (navmeshsearchslpoint) ----

/// The destructor body `006ac1b0`: the vtable `0106b96c`, the target location's destructor
/// (`004ff7e0` at +0x20A4), then the `NavMeshSearch` base's (`006a6b00`).
#[test]
fn slp_dtor_c1b0() {
    Diff::new(entry!(0x006a_c1b0, slpoint::sl_point_dtor(Ptr)))
        .common()
        .plain(0x006a_c1b0)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            stand_ins(e);
            e.register(0x004f_f7e0, |_, _| Ret::default());
            e.register(0x006a_6b00, |_, _| Ret::default());
            vec![e.mem.alloc(0x2110)]
        })
        .run()
        .assert_same();
}

/// The scalar deleting destructor `006ac180`: `006ac1b0`, then `operator delete` (`00401030`)
/// when bit 0 of `flags` is set.
#[test]
fn slp_delete_c180() {
    Diff::new(entry!(0x006a_c180, slpoint::sl_point_delete(Ptr, u32) -> Ptr))
        .common()
        .plain(0x006a_c180)
        .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x004f_f7e0, |_, _| Ret::default());
            e.register(0x006a_6b00, |_, _| Ret::default());
            e.register(0x0040_1030, |_, _| Ret::default());
            vec![e.mem.alloc(0x2110), case.word(1)]
        })
        .run()
        .assert_same();
}

/// The two request-taking search runs' environment: the search at `this`, a request whose goal
/// (+0x34), radius (+0x68) and base float (+0x74) are set, the scrap arrays' bases and set-ups,
/// the search run `006a6b70` answering the case, the scrap dtors, and the request's outer and
/// inner floats (`006d2c40`, `006d2c20`).
fn slp_request_case(e: &mut Engine, case: &Case) -> (u32, u32) {
    stand_ins(e);
    e.register(0x006a_bf60, |_, _| Ret::default());
    e.register(0x009a_3d00, |_, _| Ret::default());
    e.register(0x006a_bf90, |_, _| Ret::default());
    e.register(0x0040_1020, |_, _| ret(0x4400));
    e.register(0x00aa_42e0, |_, _| ret(0x4401));
    // The link scrap constructor's set-up allocates through its vtable's slot 1.
    e.mem.set_u32(0x0106_b8b4 + 4, VT_FN + 4);
    e.register(0x006a_bde0, |_, _| Ret::default());
    e.register(0x006a_bc50, |_, _| Ret::default());
    let outer = f64::from(f32::from_bits(case.word(5)));
    let inner = f64::from(f32::from_bits(case.word(6)));
    e.register_double(0x006d_2c40, move |_, _| ret_f(outer));
    e.register_double(0x006d_2c20, move |_, _| ret_f(inner));
    let run = case.word(7);
    e.register_double(0x006a_6b70, move |_, _| ret(run));
    let this = e.mem.alloc(0x2110);
    let request = e.mem.alloc(0x80);
    let goal = e.mem.alloc(0x28);
    for i in 0..10u32 {
        e.mem.set_u32(goal + 4 * i, 0x5a5a_0000 + i);
    }
    e.mem.set_u32(request + 0x34, goal);
    e.mem.set_u32(request + 0x68, TEN);
    e.mem.set_u32(request + 0x74, case.word(4));
    (this, request)
}

/// The run `006ac220` (`RET 0xC`): takes the request, builds the local node and link scrap arrays
/// (reserve 0x20), runs `006a6b70(request, first, second, nodes, links, 0)`, destroys them and
/// returns the run's byte.
#[test]
fn slp_run_c220() {
    Diff::new(entry!(0x006a_c220, slpoint::sl_point_run(Ptr, u32, u32, u32) -> bool))
        .common()
        .plain(0x006a_c220)
        .inputs(&[
            Input::Word,                             // 0: first
            Input::Word,                             // 1: second
            Input::Word,                             // 2: (unused here)
            Input::Word,                             // 3: (unused here)
            Input::Of(&[ONE, TWO, TEN, 0]),          // 4: the request's base float (+0x74)
            Input::Of(&[0x4000_0000, 0x3f80_0000]),  // 5: outer (006d2c40)
            Input::Of(&[0x4120_0000, 0xc000_0000]),  // 6: inner (006d2c20)
            Input::Of(&[0, 1, 0x1234, 0xffff_ffff]), // 7: the run's result
        ])
        .setup(|e, case| {
            let (this, request) = slp_request_case(e, case);
            vec![this, request, case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

/// The run `006ac340` (`RET 0x14`): takes the request and returns `006a6b70`'s EAX.
#[test]
fn slp_run_word_c340() {
    Diff::new(entry!(
        0x006a_c340,
        slpoint::sl_point_run_word(Ptr, u32, u32, u32, u32, u32) -> u32
    ))
    .common()
    .plain(0x006a_c340)
    .inputs(&[
        Input::Word,                             // 0: a
        Input::Word,                             // 1: b
        Input::Word,                             // 2: c
        Input::Word,                             // 3: d
        Input::Of(&[ONE, TWO, TEN, 0]),          // 4: the request's base float (+0x74)
        Input::Of(&[0x4000_0000, 0x3f80_0000]),  // 5: outer (006d2c40)
        Input::Of(&[0x4120_0000, 0xc000_0000]),  // 6: inner (006d2c20)
        Input::Of(&[0, 1, 0x1234, 0xffff_ffff]), // 7: the run's result
    ])
    .setup(|e, case| {
        let (this, request) = slp_request_case(e, case);
        vec![
            this,
            request,
            case.word(0),
            case.word(1),
            case.word(2),
            case.word(3),
        ]
    })
    .run()
    .assert_same();
}

/// The straight-line point test's and `IsGoalNode`'s environment: the world, the exe's doubles
/// (the min length `01032980`, the nudge `01020758`, the half step `01011588`) and the up vector
/// (`011a9484`), the by-address callees' stand-ins (the straight line `006d7350` answers `clear`,
/// the height `00697730` stores `height`), the holder chain, the dispatch and crt callees, and the
/// search `this` with its request floats (far 20, near 0.5, base 2, width 2) and target location.
fn slp_case(e: &mut Engine, clear: bool, height: u32) -> (World, u32) {
    let w = world(e);
    e.map(0x0102_0000, 0x1000);
    e.map(0x0103_2000, 0x1000);
    e.map(0x011a_9000, 0x1000);
    e.mem.set_f64(0x0103_2980, 0.01);
    e.mem.set_f64(0x0102_0758, 1.0);
    e.mem.set_f64(0x0101_1588, 0.5);
    point_at(e, 0x011a_9484, [0, 0, ONE]);
    // `004578c0`: this -= other.
    e.register(0x0045_78c0, |e, a| {
        for i in 0..3u32 {
            let v = e.mem.f32(a[0] + 4 * i) - e.mem.f32(a[1] + 4 * i);
            e.mem.set_f32(a[0] + 4 * i, v);
        }
        Ret::default()
    });
    // `0053d1a0`: the unit cross with the up vector (0, 0, 1): (y, -x, 0) unitized.
    e.register(0x0053_d1a0, |e, a| {
        let (x, y) = (e.mem.f32(a[0]), e.mem.f32(a[0] + 4));
        let (cx, cy) = (y, -x);
        let len = (cx * cx + cy * cy).sqrt();
        let (cx, cy) = if len > 0.0 {
            (cx / len, cy / len)
        } else {
            (0.0, 0.0)
        };
        e.mem.set_f32(a[1], cx);
        e.mem.set_f32(a[1] + 4, cy);
        e.mem.set_f32(a[1] + 8, 0.0);
        ret(a[1])
    });
    // `006dd0d0` (`location::new_from_location`) is a family member now, so it runs for real on
    // both sides.
    e.register_double(0x006d_7350, move |_, _| ret(u32::from(clear)));
    // `005c3420`: the location's position into out.
    e.register(0x005c_3420, |e, a| {
        for i in 0..3u32 {
            let word = e.mem.u32(a[0] + 4 + 4 * i);
            e.mem.set_u32(a[1] + 4 * i, word);
        }
        ret(a[1])
    });
    // `00697440`: the triangle's center into out.
    e.register(0x0069_7440, |e, a| {
        let tdata = e.mem.u32(a[0] + 0x38 + 4) + 0x10 * (a[1] & 0xffff);
        let vdata = e.mem.u32(a[0] + 0x28 + 4);
        for axis in 0..3u32 {
            let mut sum = 0.0f32;
            for j in 0..3u32 {
                let v = e.mem.u16(tdata + 2 * j);
                sum += e.mem.f32(vdata + 0xc * u32::from(v) + 4 * axis);
            }
            e.mem.set_f32(a[2] + 4 * axis, sum / 3.0);
        }
        ret(a[2])
    });
    // `0068f160`: the addresses of the triangle's three vertex positions.
    e.register(0x0068_f160, |e, a| {
        let tdata = e.mem.u32(a[0] + 0x38 + 4) + 0x10 * (a[1] & 0xffff);
        let vdata = e.mem.u32(a[0] + 0x28 + 4);
        for j in 0..3u32 {
            let v = e.mem.u16(tdata + 2 * j);
            e.mem.set_u32(a[2] + 4 * j, vdata + 0xc * u32::from(v));
        }
        Ret::default()
    });
    // `00457910`: unitize, the length as a double.
    e.register(0x0045_7910, |e, a| {
        let v = [e.mem.f32(a[0]), e.mem.f32(a[0] + 4), e.mem.f32(a[0] + 8)];
        let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        if l > 0.0 {
            for i in 0..3u32 {
                e.mem.set_f32(a[0] + 4 * i, v[i as usize] / l);
            }
        }
        ret_f(f64::from(l))
    });
    e.register(0x004e_4450, |_, a| {
        ret_f(f64::from(f32::from_bits(a[0])).ceil())
    });
    e.register(0x004e_7560, |e, a| {
        let (x, y) = (e.mem.f32(a[0]), e.mem.f32(a[0] + 4));
        ret_f(f64::from((x * x + y * y).sqrt()))
    });
    e.register_double(0x0069_7730, move |e, a| {
        e.mem.set_u32(a[3], height);
        ret(1)
    });
    // The holder chain the navmesh lookup runs.
    e.register(0x0042_fb00, |e, a| {
        e.mem.set_u32(a[0], 0);
        ret(a[0])
    });
    e.register(0x0042_fa40, |_, _| Ret::default());
    e.register(0x0068_f320, |_, _| ret(0));
    e.register(0x0046_4ff0, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    e.register(0x0042_f4c0, |e, a| {
        let word = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], word);
        ret(a[0])
    });
    // The dispatch and crt callees the typed code reaches by address.
    e.register(0x0045_bb20, |e, a| {
        let s = f32::from_bits(a[2]);
        for i in 0..3u32 {
            let v = e.mem.f32(a[0] + 4 * i) * s;
            e.mem.set_f32(a[1] + 4 * i, v);
        }
        ret(a[1])
    });
    e.register(0x0045_2dc0, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        e.mem.set_u32(a[0] + 4, a[2]);
        ret(a[0])
    });
    e.register(0x00ec_62c0, |_, a| {
        let v = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
        let i = v as i64;
        Ret {
            eax: i as u32,
            edx: (i >> 32) as u32,
            ..Ret::default()
        }
    });
    let this = e.mem.alloc(0x2110);
    e.mem.set_u32(this + 0x20f4, 0x41a0_0000); // far 20.0
    e.mem.set_u32(this + 0x20f0, HALF); // near 0.5
    e.mem.set_u32(this + 0x20f8, TWO); // base 2.0
    e.mem.set_u32(this + 0x20fc, TWO); // width 2.0
    let target = this + 0x20a4;
    e.mem.set_u32(target, 0x0102_583c);
    e.mem.set_u32(target + 0x10, w.info);
    e.mem.set_u16(target + 0x24, 1);
    (w, this)
}

/// The straight-line point test `006ac8b0`: the segment's ranges, the side direction, the three
/// straight lines, the navmesh-and-triangle at the test point, and the height's raise (or the
/// circle move when the height is negative and `to` is above the test start).
#[test]
fn slp_test_c8b0() {
    Diff::new(entry!(
        0x006a_c8b0,
        slpoint::sl_point_test(Ptr, Ptr, Ptr, u32, Ptr) -> bool
    ))
    .common()
    // The holder and the dispatch/crt `typed_call!`s go by address.
    .goes_by_address(&[
        0x0042_fb00,
        0x0042_fa40,
        0x0045_bb20,
        0x0045_2dc0,
        0x00ec_62c0,
    ])
    .plain(0x006a_c8b0)
    .inputs(&[
        // 0..2: from (kept moderate: denormals take the x87 helpers' exact paths); 1e-5 takes the
        // segment's nudge path.
        Input::Of(&[ONE, TWO, 0xc000_0000, 0x3727_c5ac]),
        Input::Of(&[ONE, TWO, 0xc000_0000, 0x3727_c5ac]),
        Input::Of(&[ONE, TWO, 0xc000_0000, 0x3727_c5ac]),
        // 3..5: to
        Input::Of(&[ONE, TWO, 0xc000_0000, 0x3727_c5ac]),
        Input::Of(&[ONE, TWO, 0xc000_0000, 0x3727_c5ac]),
        Input::Of(&[ONE, TWO, 0xc000_0000, 0x3727_c5ac]),
        Input::Of(&[0, 1]),            // 6: the straight lines clear
        Input::Of(&[HALF, MINUS_ONE]), // 7: the height
    ])
    .setup(|e, case| {
        let (w, this) = slp_case(e, case.word(6) != 0, case.word(7));
        let from = point(e, [case.word(0), case.word(1), case.word(2)]);
        let to = point(e, [case.word(3), case.word(4), case.word(5)]);
        let out = e.mem.alloc(0xc);
        vec![this, from, to, w.mesh, out]
    })
    .run()
    .assert_same();
}

/// `IsGoalNode` `006ac3f0`: the range tests against the triangle's point, the node's center try
/// (`006ac8b0`), then the sweep across the triangle's extent at half-step offsets.
#[test]
fn slp_is_goal_c3f0() {
    Diff::new(entry!(0x006a_c3f0, slpoint::sl_point_is_goal(Ptr, Ptr) -> bool))
        .common()
        // The holder and the dispatch/crt `typed_call!`s go by address.
        .goes_by_address(&[
            0x0042_fb00,
            0x0042_fa40,
            0x0045_bb20,
            0x0045_2dc0,
            0x00ec_62c0,
        ])
        .plain(0x006a_c3f0)
        .inputs(&inputs(&[
            &[Input::F32Swept(ONE)],               // 0: the target's x
            &[Input::F32Swept(TWO)],               // 1: the target's y
            &[Input::F32Swept(HALF)],              // 2: the target's z
            &[Input::Of(&[0, 1])],                 // 3: the straight lines clear
            &[Input::Of(&[HALF, MINUS_ONE, TEN])], // 4: the height
        ]))
        // The sweep's counts stay small: the span is the triangle's extent, not the target's.
        .float_sweep(16)
        .setup(|e, case| {
            let (w, this) = slp_case(e, case.word(3) != 0, case.word(4));
            point_at(
                e,
                this + 0x20a4 + 4,
                [bits(case, 0), bits(case, 1), bits(case, 2)],
            );
            vec![this, w.node]
        })
        .run()
        .assert_same();
}

// ---- The hkpEntityActivationListener interface (run_006c00d0) ----

/// The interface object: `this` allocated with a garbage first word, so the vtable store is
/// seen. `operator delete` stands in as a no-op: the call's words compare in the call log.
fn al_case(e: &mut Engine, word: u32) -> u32 {
    e.register(0x0040_1030, |_, _| Ret::default());
    let this = e.mem.alloc(8);
    e.mem.set_u32(this, word);
    this
}

/// The constructor: the vtable `0106c3c4` stored at `+0`, `this` answered.
#[test]
fn al_new() {
    Diff::new(entry!(
        0x006c_0100,
        activation_listener::activation_listener_new(Ptr) -> Ptr
    ))
    .common()
    .plain(0x006c_0100)
    .inputs(&[Input::Word])
    .setup(|e, _| {
        stand_ins(e);
        vec![al_case(e, 0xdead_beef)]
    })
    .run()
    .assert_same();
}

/// The destructor body: the vtable `0106c3c4` re-stored at `+0`.
#[test]
fn al_destructor() {
    Diff::new(entry!(
        0x006c_0150,
        activation_listener::activation_listener_destructor(Ptr)
    ))
    .common()
    .plain(0x006c_0150)
    .inputs(&[Input::Word])
    .setup(|e, _| {
        stand_ins(e);
        vec![al_case(e, 0x1234_5678)]
    })
    .run()
    .assert_same();
}

/// The forwarder: hands `this` to the destructor body `006c0150`, which stores the vtable.
#[test]
fn al_forwarder() {
    Diff::new(entry!(
        0x006c_0170,
        activation_listener::activation_listener_forwarder(Ptr)
    ))
    .common()
    .plain(0x006c_0170)
    .inputs(&[Input::Word])
    .setup(|e, _| {
        stand_ins(e);
        vec![al_case(e, 0x1234_5678)]
    })
    .run()
    .assert_same();
}

/// The scalar deleting destructor (plain `RET`): the forwarder `006c0170` (the vtable through
/// `006c0150`), the object freed (`00401030`) when bit 0 of `flags` is set, `this` answered.
#[test]
fn al_delete_00d0() {
    Diff::new(entry!(
        0x006c_00d0,
        activation_listener::deleting_destructor_00d0(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006c_00d0)
    .inputs(&[
        Input::Word,
        Input::Of(&[0, 1, 2, 3, 0xffff_fffe, 0xffff_ffff]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        vec![al_case(e, 0x1234_5678), case.word(1)]
    })
    .run()
    .assert_same();
}

/// The scalar deleting destructor (`thiscall`, `RET 4`): the destructor body `006c0150`
/// directly (the vtable), the object freed (`00401030`) when bit 0 of `flags` is set, `this`
/// answered.
#[test]
fn al_delete_0120() {
    Diff::new(entry!(
        0x006c_0120,
        activation_listener::deleting_destructor_0120(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006c_0120)
    .inputs(&[
        Input::Word,
        Input::Of(&[0, 1, 2, 3, 0xffff_fffe, 0xffff_ffff]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        vec![al_case(e, 0x1234_5678), case.word(1)]
    })
    .run()
    .assert_same();
}

// ---- Circle geometry (run_006bab00) ----

/// The exe's constants the `run_006bab00` translations read: `1.0` at `01012070`, `0.001` at
/// `01017d00` and `0.5` at `01011588` (`0.0` at `01012060` is `stand_ins`'s).
fn circle_globals(e: &mut Engine) {
    e.set_global(0x0101_2070, 1.0f64);
    e.mem.set_f32(0x0101_7d00, 0.001);
    e.set_global(0x0101_1588, 0.5f64);
}

/// A circle (centre at the case's `i`, radius at `i + 3`).
fn circle_at(e: &mut Engine, case: &Case, i: usize) -> u32 {
    let c = e.mem.alloc(0x10);
    point_at(e, c, [bits(case, i), bits(case, i + 1), bits(case, i + 2)]);
    e.mem.set_u32(c + 0xc, bits(case, i + 3));
    c
}

/// A segment from the case at `i`.
fn segment_at(e: &mut Engine, case: &Case, i: usize) -> u32 {
    let s = e.mem.alloc(0x18);
    point_at(e, s, [bits(case, i), bits(case, i + 1), bits(case, i + 2)]);
    point_at(
        e,
        s + 0xc,
        [bits(case, i + 3), bits(case, i + 4), bits(case, i + 5)],
    );
    s
}

/// Adds the offset to both of the segment's points.
#[test]
fn circle_add_offset() {
    for base in BY_THREAD {
        Diff::new(entry!(0x006b_b510, circle::add_offset(Ptr<_>, Ptr<_>)))
            .common()
            .by(base)
            .plain(0x006b_b510)
            .inputs(&inputs(&[&P3, &P3, &P3]))
            .max_cases(256)
            .float_sweep(FLOAT_SWEEP)
            .setup(|e, case| {
                stand_ins(e);
                let segment = segment_at(e, case, 0);
                let offset = point(e, [bits(case, 6), bits(case, 7), bits(case, 8)]);
                vec![segment, offset]
            })
            .run()
            .assert_same();
    }
}

/// The segment's direction (end minus start) into `out`.
#[test]
fn circle_direction() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006b_b540,
            circle::direction(Ptr<_>, Ptr<_>) -> Ptr
        ))
        .common()
        .by(base)
        .plain(0x006b_b540)
        .inputs(&inputs(&[&P3, &P3]))
        .max_cases(256)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            stand_ins(e);
            let segment = segment_at(e, case, 0);
            let out = e.mem.alloc(0xc);
            vec![segment, out]
        })
        .run()
        .assert_same();
    }
}

/// Where the segment crosses the circle's unit circle: the kind and per crossing its end flag,
/// point and parameter.
#[test]
fn segment_circle() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006b_ac20,
            circle::segment_circle(Ptr<_>, Ptr<_>, Ptr) -> bool
        ))
        .common()
        .by(base)
        .plain(0x006b_ac20)
        .inputs(&inputs(&[&P3, &[Input::F32], &P3, &P3]))
        .max_cases(256)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            stand_ins(e);
            circle_globals(e);
            let circle = circle_at(e, case, 0);
            let segment = segment_at(e, case, 4);
            let out = e.mem.alloc(0x24);
            vec![circle, segment, out]
        })
        .run()
        .assert_same();
    }
}

/// A random point in a triangle: the draws come from a stand-in at `005c5420`, one of four
/// sequences by the case (some redraw while the sum is above 1).
#[test]
fn circle_random_in_triangle() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006b_bad0,
            circle::random_in_triangle(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>) -> Ptr
        ))
        .common()
        .by(base)
        // The `0045bb20` scaler's `typed_call!` (dispatch family) goes by address.
        .goes_by_address(&[0x0045_bb20])
        .plain(0x006b_bad0)
        .inputs(&inputs(&[&P3, &P3, &P3, &[Input::Of(&[0, 1, 2, 3])]]))
        .max_cases(256)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            stand_ins(e);
            circle_globals(e);
            let sequences: [[f64; 6]; 4] = [
                [0.8, 0.7, 0.25, 0.5, 0.1, 0.2],
                [0.25, 0.5, 0.3, 0.4, 0.1, 0.2],
                [0.9, 0.9, 0.9, 0.9, 0.2, 0.3],
                [0.5, 0.5, 0.1, 0.1, 0.6, 0.6],
            ];
            let seq = sequences[case.word(9) as usize & 3];
            let draws = Cell::new(0usize);
            e.register_double(0x005c_5420, move |_, _| {
                let v = seq[draws.get().min(seq.len() - 1)];
                draws.set(draws.get() + 1);
                ret_f(v)
            });
            let a = point(e, [bits(case, 0), bits(case, 1), bits(case, 2)]);
            let b = point(e, [bits(case, 3), bits(case, 4), bits(case, 5)]);
            let c = point(e, [bits(case, 6), bits(case, 7), bits(case, 8)]);
            let out = e.mem.alloc(0xc);
            vec![out, a, b, c]
        })
        .run()
        .assert_same();
    }
}

/// The test between two circles and the object `other` (an arc), which `006a0660` answers for the
/// two intersection points.
#[test]
fn circle_test() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006b_b8b0,
            circle::circle_test(Ptr<_>, Ptr, Ptr<_>) -> bool
        ))
        .common()
        .by(base)
        .plain(0x006b_b8b0)
        .inputs(&inputs(&[
            &P3,
            &[Input::F32],
            &P3,
            &[Input::F32],
            &F2,
            &[Input::Flag],
        ]))
        .max_cases(256)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            stand_ins(e);
            circle_globals(e);
            let first = circle_at(e, case, 0);
            let second = circle_at(e, case, 4);
            let other = e.mem.alloc(0x14);
            point_at(e, other, [bits(case, 8), bits(case, 9), 0]);
            e.mem.set_u32(other + 8, bits(case, 8));
            e.mem.set_u32(other + 0xc, bits(case, 9));
            e.mem.set_u32(other + 0x10, case.word(10));
            vec![first, other, second]
        })
        .run()
        .assert_same();
    }
}

// ---- batch 21: pathingsolution (solution.rs) ----

/// The exe constants `solution` reads, on top of [`stand_ins`]'s pages: the cubic weight doubles,
/// the search limits, the 10.0 float and the zero point.
fn sol_globals(e: &mut Engine) {
    for page in [
        0x0106_d000u32,
        0x0102_1000,
        0x0102_5000,
        0x011f_4000,
        0x011c_3000,
    ] {
        e.map(page, 0x1000);
    }
    // The `PathingLocation` vtable's first two slots, as the node save/load virtual calls read
    // them (slot 0 saves, slot 4 loads).
    e.mem.set_u32(0x0102_583c, VT_FN);
    e.mem.set_u32(0x0102_583c + 4, VT_FN + 0x40);
    let doubles: [(u32, f64); 6] = [
        (0x0106_d4c8, -2.0),
        (0x0102_1928, 3.0),
        (0x0101_2070, 1.0),
        (0x0101_1588, 0.5),
        (0x0106_d508, f64::from(0.99f32)),
        (0x0101_6408, f64::from(0.01f32)),
    ];
    for (a, v) in doubles {
        e.mem.set_u64(a, v.to_bits());
    }
    e.mem.set_u32(0x0101_7b78, TEN);
    for i in 0..3u32 {
        e.mem.set_u32(0x011f_426c + 4 * i, 0);
    }
}

/// [`stand_ins`] without the registrations that are family members once the CRT or dispatch
/// family is on (their native versions run there instead): the map lookup `00853130` and the
/// C runtime's `sqrt` `00ec6054`.
fn sol_stand_ins(e: &mut Engine) {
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
    // The float `FLT_MAX` `location::new` fills points with.
    e.mem.set_u32(0x0101_6970, 0x7f7f_ffff);
    e.register(0x0048_39c0, |_, a| ret(a[0] ^ 0x100));
    e.register(0x00ec_43fb, |_, a| ret(a[0]));
    interlocked_imports(e);
    // A vtable's slots: allocate (slot 1) and free (slot 2), and a reallocation (slot 3).
    e.register(VT_FN + 4, |e, a| {
        log(e, 4, a[1]);
        ret(e.mem.alloc(a[1].max(1) * 4))
    });
    e.register(VT_FN + 8, |e, a| {
        log(e, 8, a[1]);
        ret(0)
    });
    e.register(VT_FN + 0xc, |e, a| {
        log(e, 0xc, a[1]);
        ret(e.mem.alloc(0x100))
    });
}

/// Stand-ins for the callees outside the family the solution's code makes: the array clears and
/// the door-ids destructor log their words, `operator new` and the placement new allocate, the
/// element and member destructors and the reallocation primitive do their part.
fn sol_stubs(e: &mut Engine) {
    e.register(0x006c_efa0, |e, a| {
        log(e, 0x6cefa0, a[0]);
        log(e, 0x6cefa0 + 1, a[1]);
        ret(0)
    });
    e.register(0x006c_f120, |e, a| {
        log(e, 0x6cf120, a[0]);
        log(e, 0x6cf120 + 1, a[1]);
        ret(0)
    });
    e.register(0x0043_8690, |e, a| {
        log(e, 0x438690, a[0]);
        ret(0)
    });
    e.register(0x0040_1000, |e, a| {
        log(e, 0x401000, a[0]);
        ret(e.mem.alloc(a[0].max(4)))
    });
    e.register(0x0040_1030, |e, a| {
        log(e, 0x401030, a[0]);
        ret(0)
    });
    e.register(0x00aa_1460, |e, a| {
        log(e, 0xaa1460, a[0]);
        log(e, 0xaa1460 + 1, a[1]);
        ret(0)
    });
    // Placement new answers its second word.
    e.register(0x006e_6da0, |e, a| {
        log(e, 0x6e6da0, a[0]);
        log(e, 0x6e6da0 + 1, a[1]);
        ret(a[1])
    });
    e.register(0x004f_f7e0, |e, a| {
        log(e, 0x4ff7e0, a[0]);
        ret(0)
    });
    e.register(0x0072_ba80, |e, a| {
        log(e, 0x72ba80, a[0]);
        ret(0)
    });
    e.register(0x00aa_4150, |e, a| {
        log(e, 0xaa4150, a[1]);
        log(e, 0xaa4150 + 1, a[2]);
        ret(e.mem.alloc(a[2].max(4)))
    });
}

/// An array header with the given size and capacity, its buffer allocated when `buffer`.
fn sol_array(e: &mut Engine, size: u32, capacity: u32, buffer: bool) -> u32 {
    let a = e.mem.alloc(0x10);
    let vt = vtable(e);
    e.mem.set_u32(a, vt);
    let data = if buffer {
        e.mem.alloc(0x3c * size.max(1))
    } else {
        0
    };
    e.mem.set_u32(a + 4, data);
    e.mem.set_u32(a + 8, size);
    e.mem.set_u32(a + 0xc, capacity);
    a
}

/// Sets the words of an inline array header at `at`.
fn sol_set_array(e: &mut Engine, vt: u32, at: u32, data: u32, size: u32, capacity: u32) {
    e.mem.set_u32(at, vt);
    e.mem.set_u32(at + 4, data);
    e.mem.set_u32(at + 8, size);
    e.mem.set_u32(at + 0xc, capacity);
}

/// A `PathingSolution` (0x44 bytes) whose virtual array holds `vpts` nodes with flags `vflags`
/// and whose current array holds `cpts` nodes with flags `cflags` and tangents `ctan`; every
/// node's location point (at node+8) is set from the given bits and its vtable is `vt`-style.
fn sol_solution(
    e: &mut Engine,
    vpts: &[[u32; 3]],
    vflags: u32,
    cpts: &[[u32; 3]],
    cflags: u32,
    ctan: &[[u32; 3]],
) -> u32 {
    let sol = e.mem.alloc(0x44);
    let vt = vtable(e);
    let vn = vpts.len() as u32;
    let cn = cpts.len() as u32;
    let vdata = e.mem.alloc(0x30 * vn.max(1));
    let cdata = e.mem.alloc(0x3c * cn.max(1));
    for (i, p) in vpts.iter().enumerate() {
        let n = vdata + 0x30 * i as u32;
        e.mem.set_u32(n, vflags);
        e.mem.set_u32(n + 4, vt);
        point_at(e, n + 8, *p);
        e.mem.set_u32(n + 0x2c, 0x1000 + i as u32);
    }
    for (i, p) in cpts.iter().enumerate() {
        let n = cdata + 0x3c * i as u32;
        e.mem.set_u32(n, cflags);
        e.mem.set_u32(n + 4, vt);
        point_at(e, n + 8, *p);
        point_at(e, n + 0x2c, ctan[i]);
        e.mem.set_u32(n + 0x38, 0x2000 + i as u32);
    }
    sol_set_array(e, vt, sol + 8, vdata, vn, vn.max(1));
    sol_set_array(e, vt, sol + 0x20, cdata, cn, cn.max(1));
    let ddata = e.mem.alloc(8);
    e.mem.set_u32(ddata, 0x3000);
    e.mem.set_u32(ddata + 4, 0x3004);
    sol_set_array(e, vt, sol + 0x30, ddata, 1, 1);
    e.mem.set_u32(sol + 0x18, 3);
    e.mem.set_u32(sol + 0x1c, 7);
    e.mem.set_u8(sol + 0x40, 1);
    sol
}

/// A curve segment (0x44 bytes) with the given weight bits and start/end position-and-tangent
/// blocks.
fn sol_segment(
    e: &mut Engine,
    weights: [u32; 4],
    start: ([u32; 3], [u32; 3]),
    end: ([u32; 3], [u32; 3]),
) -> u32 {
    let s = e.mem.alloc(0x44);
    for (i, w) in weights.iter().enumerate() {
        e.mem.set_u32(s + 4 * i as u32, *w);
    }
    point_at(e, s + 0x14, start.0);
    point_at(e, s + 0x20, start.1);
    point_at(e, s + 0x2c, end.0);
    point_at(e, s + 0x38, end.1);
    s
}

/// The three current nodes the path tests use, with distinct positions and tangents.
fn sol_cpts() -> (Vec<[u32; 3]>, Vec<[u32; 3]>) {
    (
        vec![[ONE, 0, 0], [FOUR, TWO, HALF], [EIGHT, FOUR, ONE]],
        vec![[ONE, 0, 0], [HALF, ONE, 0], [0, TWO, HALF]],
    )
}

/// The families a `solution` test reaches beyond `common`'s: the CRT's truncation.
fn sol_crt(d: Diff) -> Diff {
    d.family(&engine_typed::crt::CRT)
}

/// The families for the destructor tests: the dispatch family's array clear and ref-object drop.
fn sol_dispatch(d: Diff) -> Diff {
    d.family(&engine_typed::dispatch::DISPATCH)
}

#[test]
fn sol_scalar_delete() {
    Diff::new(entry!(
        0x006e_76f0,
        solution::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .common()
    .by(sol_dispatch)
    .translation_calls_plainly(&[0x006e_7720, 0x006e_77b0, 0x006e_9260, 0x006e_9080])
    .inputs(&[Input::Of(&[0, 1, 2, 3, u32::MAX])])
    .setup(|e, case| {
        sol_stand_ins(e);
        sol_globals(e);
        sol_stubs(e);
        let (cpts, ctan) = sol_cpts();
        vec![
            sol_solution(e, &[[ONE, TWO, HALF]], 0, &cpts, 0, &ctan),
            case.word(0),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn sol_destructor() {
    Diff::new(entry!(0x006e_7720, solution::destructor(Ptr<_>)))
        .common()
        .by(sol_dispatch)
        .translation_calls_plainly(&[0x006e_77b0, 0x006e_9260, 0x006e_9080])
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            sol_stand_ins(e);
            sol_globals(e);
            sol_stubs(e);
            let (cpts, ctan) = sol_cpts();
            vec![sol_solution(e, &[[ONE, TWO, HALF]], 0, &cpts, 0, &ctan)]
        })
        .run()
        .assert_same();
}

#[test]
fn sol_clear() {
    Diff::new(entry!(0x006e_77b0, solution::clear(Ptr<_>)))
        .common()
        .by(sol_dispatch)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            sol_stand_ins(e);
            sol_globals(e);
            sol_stubs(e);
            let (cpts, ctan) = sol_cpts();
            vec![sol_solution(e, &[[ONE, TWO, HALF]], 0, &cpts, 0, &ctan)]
        })
        .run()
        .assert_same();
}

#[test]
fn sol_virtual_path_length() {
    Diff::new(entry!(
        0x006e_7800,
        solution::virtual_path_length(Ptr<_>) -> f32
    ))
    .common()
    .translation_calls_plainly(&[0x006e_78b0, 0x006e_8f40, 0x004019d0])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        stand_ins(e);
        sol_globals(e);
        sol_stubs(e);
        let (vpts, vflags): (Vec<[u32; 3]>, u32) = match case.word(0) {
            0 => (vec![[ONE, TWO, HALF]], 0),
            1 => (vec![[ONE, 0, 0], [FOUR, TWO, 0], [EIGHT, FOUR, 0]], 0),
            _ => (vec![[ONE, 0, 0], [FOUR, TWO, 0], [EIGHT, FOUR, 0]], 4),
        };
        let (cpts, ctan) = sol_cpts();
        vec![sol_solution(e, &vpts, vflags, &cpts, 0, &ctan)]
    })
    .run()
    .assert_same();
}

#[test]
fn sol_current_path_length() {
    Diff::new(entry!(
        0x006e_78d0,
        solution::current_path_length(Ptr<_>) -> f32
    ))
    .common()
    .translation_calls_plainly(&[0x006e_7970, 0x006e_8f80, 0x004019d0])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        stand_ins(e);
        sol_globals(e);
        sol_stubs(e);
        let (cpts, ctan) = sol_cpts();
        let (cpts, ctan) = if case.word(0) == 0 {
            (vec![cpts[0]], vec![ctan[0]])
        } else {
            (cpts, ctan)
        };
        vec![sol_solution(e, &[[ONE, TWO, HALF]], 0, &cpts, 0, &ctan)]
    })
    .run()
    .assert_same();
}

#[test]
fn sol_current_node() {
    Diff::new(entry!(
        0x006e_7970,
        solution::current_node(Ptr<_>, u32) -> Ptr<_>
    ))
    .common()
    .translation_calls_plainly(&[0x006e_8f80])
    .inputs(&[Input::Of(&[0, 1, 2, 3, u32::MAX])])
    .setup(|e, case| {
        stand_ins(e);
        sol_globals(e);
        sol_stubs(e);
        let (cpts, ctan) = sol_cpts();
        vec![
            sol_solution(e, &[[ONE, TWO, HALF]], 0, &cpts, 0, &ctan),
            case.word(0),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn sol_distance_to_next() {
    Diff::new(entry!(
        0x006e_7990,
        solution::distance_to_next(Ptr<_>, i32) -> f32
    ))
    .common()
    .translation_calls_plainly(&[0x006e_7970, 0x006e_8f80, 0x004019d0])
    .inputs(&[Input::Of(&[0, 1, 2, 3, u32::MAX])])
    .setup(|e, case| {
        stand_ins(e);
        sol_globals(e);
        sol_stubs(e);
        let (cpts, ctan) = sol_cpts();
        vec![
            sol_solution(e, &[[ONE, TWO, HALF]], 0, &cpts, 0, &ctan),
            case.word(0),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn sol_point_at() {
    Diff::new(entry!(0x006e_7a10, solution::point_at(Ptr<_>, f32, Ptr)))
        .common()
        .by(sol_crt)
        .max_calls(100_000)
        .translation_calls_plainly(&[
            0x006e_7970,
            0x006e_8f80,
            0x006e_7b60,
            0x006e_7bd0,
            0x006e_7c20,
            0x006e_7c40,
            0x006e_7e10,
            0x006e_7d10,
            0x006e_7cc0,
            0x006e_7d60,
            0x006e_9000,
            0x004019d0,
        ])
        .inputs(&[Input::Of(&[
            0x0000_0000, // 0.0
            0x3f00_0000, // 0.5
            0x3f80_0000, // 1.0
            0x4020_0000, // 2.5
            0x40a0_0000, // 5.0
            0xbf80_0000, // -1.0
        ])])
        .setup(|e, case| {
            sol_stand_ins(e);
            sol_globals(e);
            sol_stubs(e);
            let (cpts, ctan) = sol_cpts();
            let sol = sol_solution(e, &[[ONE, TWO, HALF]], 0, &cpts, 0, &ctan);
            let out = e.mem.alloc(0xc);
            vec![sol, case.word(0), out]
        })
        .run()
        .assert_same();
}

#[test]
fn sol_curve_new() {
    Diff::new(entry!(0x006e_7b60, solution::curve_new(Ptr<_>) -> Ptr<_>))
        .common()
        .translation_calls_plainly(&[0x006e_7bd0])
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            stand_ins(e);
            sol_globals(e);
            let seg = e.mem.alloc(0x44);
            e.mem.set_u32(seg, 0xdead_beef);
            vec![seg]
        })
        .run()
        .assert_same();
}

#[test]
fn sol_zero_block() {
    Diff::new(entry!(0x006e_7bd0, solution::zero_block(Ptr) -> Ptr))
        .common()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            stand_ins(e);
            sol_globals(e);
            let block = e.mem.alloc(0x18);
            e.mem.set_u32(block, 0xdead_beef);
            vec![block]
        })
        .run()
        .assert_same();
}

#[test]
fn sol_set_parameter() {
    Diff::new(entry!(0x006e_7c20, solution::set_parameter(Ptr<_>, f32)))
        .common()
        .translation_calls_plainly(&[0x006e_7c40])
        .inputs(&[Input::F32])
        .float_sweep(FLOAT_SWEEP)
        .max_cases(64)
        .setup(|e, case| {
            stand_ins(e);
            sol_globals(e);
            let seg = e.mem.alloc(0x44);
            vec![seg, bits(case, 0)]
        })
        .run()
        .assert_same();
}

#[test]
fn sol_set_weights() {
    Diff::new(entry!(0x006e_7c40, solution::set_weights(Ptr<_>, f32)))
        .common()
        .inputs(&[Input::F32])
        .float_sweep(FLOAT_SWEEP)
        .max_cases(64)
        .setup(|e, case| {
            stand_ins(e);
            sol_globals(e);
            let seg = e.mem.alloc(0x44);
            vec![seg, bits(case, 0)]
        })
        .run()
        .assert_same();
}

#[test]
fn sol_curve_point() {
    Diff::new(entry!(
        0x006e_7cc0,
        solution::curve_point(Ptr<_>, Ptr, Ptr, Ptr) -> Ptr
    ))
    .common()
    .translation_calls_plainly(&[0x006e_7d10, 0x006e_7d60, 0x006e_9000])
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        stand_ins(e);
        sol_globals(e);
        sol_stubs(e);
        let seg = sol_segment(
            e,
            [HALF, ONE, TWO, MINUS_ONE],
            ([ONE, 0, 0], [HALF, HALF, 0]),
            ([FOUR, TWO, 0], [ONE, ONE, HALF]),
        );
        let out = e.mem.alloc(0xc);
        let start = e.mem.alloc(0x18);
        let end = e.mem.alloc(0x18);
        point_at(e, start, [TWO, ONE, 0]);
        point_at(e, start + 0xc, [0, ONE, HALF]);
        point_at(e, end, [EIGHT, FOUR, ONE]);
        point_at(e, end + 0xc, [HALF, 0, ONE]);
        vec![seg, out, start, end]
    })
    .run()
    .assert_same();
}

#[test]
fn sol_copy_block() {
    Diff::new(entry!(0x006e_7d10, solution::copy_block(Ptr, Ptr) -> Ptr))
        .common()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            stand_ins(e);
            let this = e.mem.alloc(0x18);
            let other = e.mem.alloc(0x18);
            point_at(e, other, [ONE, TWO, HALF]);
            point_at(e, other + 0xc, [FOUR, EIGHT, TEN]);
            vec![this, other]
        })
        .run()
        .assert_same();
}

#[test]
fn sol_blend() {
    Diff::new(entry!(
        0x006e_7d60,
        solution::blend(Ptr<_>, Ptr, Ptr, Ptr) -> Ptr
    ))
    .common()
    .translation_calls_plainly(&[0x006e_9000])
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        stand_ins(e);
        sol_globals(e);
        let seg = sol_segment(
            e,
            [HALF, ONE, TWO, MINUS_ONE],
            ([ONE, 0, 0], [HALF, HALF, 0]),
            ([FOUR, TWO, 0], [ONE, ONE, HALF]),
        );
        let out = e.mem.alloc(0xc);
        let start = e.mem.alloc(0x18);
        let end = e.mem.alloc(0x18);
        point_at(e, start, [TWO, ONE, 0]);
        point_at(e, start + 0xc, [0, ONE, HALF]);
        point_at(e, end, [EIGHT, FOUR, ONE]);
        point_at(e, end + 0xc, [HALF, 0, ONE]);
        vec![seg, out, start, end]
    })
    .run()
    .assert_same();
}

#[test]
fn sol_node_block() {
    Diff::new(entry!(
        0x006e_7e10,
        solution::node_block(Ptr<_>, Ptr) -> Ptr
    ))
    .common()
    .translation_calls_plainly(&[0x006e_7bd0, 0x006e_7d10])
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        stand_ins(e);
        sol_globals(e);
        let node = e.mem.alloc(0x3c);
        e.mem.set_u32(node, 5);
        point_at(e, node + 8, [ONE, TWO, HALF]);
        point_at(e, node + 0x2c, [FOUR, 0, EIGHT]);
        e.mem.set_u32(node + 0x38, 0x2000);
        let out = e.mem.alloc(0x18);
        vec![node, out]
    })
    .run()
    .assert_same();
}

#[test]
fn sol_walk() {
    Diff::new(entry!(
        0x006e_7e70,
        solution::walk(Ptr<_>, f32, f32, bool, Ptr, Ptr) -> bool
    ))
    .common()
    .by(sol_crt)
    .max_calls(100_000)
    .translation_calls_plainly(&[
        0x006e_8f80,
        0x006e_7e10,
        0x006e_7bd0,
        0x006e_7d10,
        0x006e_8450,
        0x006e_9830,
        0x006e_9af0,
        0x006e_8480,
        0x006e_8fc0,
        0x006e_7c40,
        0x006e_9000,
        0x004019d0,
        0x006e7b60,
    ])
    .inputs(&[
        Input::Of(&[
            0x0000_0000, // 0.0
            0x3f00_0000, // 0.5
            0x3fc0_0000, // 1.5
            0x4020_0000, // 2.5
            0x40a0_0000, // 5.0
            0xbf80_0000, // -1.0
        ]),
        Input::Of(&[0x0000_0000, 0x3f80_0000, 0x4120_0000]), // 0.0, 1.0, 10.0
        Input::Flag,
    ])
    .max_cases(48)
    .setup(|e, case| {
        sol_stand_ins(e);
        sol_globals(e);
        sol_stubs(e);
        let (cpts, ctan) = sol_cpts();
        let sol = sol_solution(e, &[[ONE, TWO, HALF]], 0, &cpts, 0, &ctan);
        let out_parameter = e.mem.alloc(4);
        let out_point = e.mem.alloc(0xc);
        vec![
            sol,
            case.word(0),
            case.word(1),
            case.word(2),
            out_parameter,
            out_point,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn sol_load_blocks() {
    Diff::new(entry!(0x006e_8450, solution::load_blocks(Ptr<_>, Ptr, Ptr)))
        .common()
        .translation_calls_plainly(&[0x006e_7d10])
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            stand_ins(e);
            sol_globals(e);
            let seg = e.mem.alloc(0x44);
            let start = e.mem.alloc(0x18);
            let end = e.mem.alloc(0x18);
            point_at(e, start, [ONE, TWO, HALF]);
            point_at(e, start + 0xc, [FOUR, 0, 0]);
            point_at(e, end, [EIGHT, FOUR, ONE]);
            point_at(e, end + 0xc, [0, TWO, HALF]);
            vec![seg, start, end]
        })
        .run()
        .assert_same();
}

#[test]
fn sol_first_current_node() {
    Diff::new(entry!(
        0x006e_8480,
        solution::first_current_node(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .translation_calls_plainly(&[0x006e_8fc0, 0x006e_8f80])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        stand_ins(e);
        sol_globals(e);
        sol_stubs(e);
        let (cpts, ctan) = sol_cpts();
        let (cpts, ctan) = if case.word(0) == 0 {
            (vec![], vec![])
        } else {
            (cpts, ctan)
        };
        vec![sol_solution(e, &[[ONE, TWO, HALF]], 0, &cpts, 0, &ctan)]
    })
    .run()
    .assert_same();
}

#[test]
fn sol_length_up_to() {
    Diff::new(entry!(
        0x006e_84b0,
        solution::length_up_to(Ptr<_>, f32) -> f32
    ))
    .common()
    .by(sol_crt)
    .max_calls(100_000)
    .translation_calls_plainly(&[
        0x006e_78d0,
        0x006e_7970,
        0x006e_8f80,
        0x006e_7e10,
        0x006e_7bd0,
        0x006e_7d10,
        0x006e_8450,
        0x006e_9af0,
        0x006e_7c40,
        0x006e_9000,
        0x004019d0,
        0x006e7b60,
    ])
    .inputs(&[Input::Of(&[
        0x0000_0000, // 0.0
        0x3f00_0000, // 0.5
        0x3f80_0000, // 1.0
        0x4020_0000, // 2.5
        0x40a0_0000, // 5.0
    ])])
    .max_cases(32)
    .setup(|e, case| {
        sol_stand_ins(e);
        sol_globals(e);
        sol_stubs(e);
        let (cpts, ctan) = sol_cpts();
        let sol = sol_solution(e, &[[ONE, TWO, HALF]], 0, &cpts, 0, &ctan);
        vec![sol, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn sol_segment_at_fraction() {
    Diff::new(entry!(
        0x006e_8680,
        solution::segment_at_fraction(Ptr<_>, f32, f32, Ptr) -> f32
    ))
    .common()
    .translation_calls_plainly(&[0x006e_7990, 0x006e_7970, 0x006e_8f80, 0x004019d0])
    .inputs(&[
        Input::Of(&[
            0x0000_0000, // 0.0
            0x3f00_0000, // 0.5
            0x3f80_0000, // 1.0
            0x4000_0000, // 2.0
            0xbf80_0000, // -1.0
        ]),
        Input::Of(&[0x0000_0000, 0x4120_0000, 0x4220_0000]), // 0.0, 10.0, 40.0
    ])
    .max_cases(32)
    .setup(|e, case| {
        stand_ins(e);
        sol_globals(e);
        sol_stubs(e);
        let (cpts, ctan) = sol_cpts();
        let sol = sol_solution(e, &[[ONE, TWO, HALF]], 0, &cpts, 0, &ctan);
        let out_index = e.mem.alloc(4);
        vec![sol, case.word(0), case.word(1), out_index]
    })
    .run()
    .assert_same();
}

#[test]
fn sol_point_along() {
    Diff::new(entry!(
        0x006e_8790,
        solution::point_along(Ptr<_>, Ptr, f32, f32) -> Ptr
    ))
    .common()
    .by(sol_crt)
    .max_calls(100_000)
    .translation_calls_plainly(&[
        0x006e_7970,
        0x006e_8f80,
        0x006e_7e10,
        0x006e_7bd0,
        0x006e_7d10,
        0x006e_7b60,
        0x006e_8450,
        0x006e_9af0,
        0x006e_9830,
        0x006e_7c40,
        0x006e_9000,
        0x004019d0,
    ])
    .inputs(&[
        Input::Of(&[
            0x0000_0000, // 0.0
            0x3f00_0000, // 0.5
            0x3fc0_0000, // 1.5
            0x4020_0000, // 2.5
            0x40a0_0000, // 5.0
        ]),
        Input::Of(&[0x0000_0000, 0x3f80_0000, 0x4120_0000]), // 0.0, 1.0, 10.0
    ])
    .max_cases(48)
    .setup(|e, case| {
        sol_stand_ins(e);
        sol_globals(e);
        sol_stubs(e);
        let (cpts, ctan) = sol_cpts();
        let sol = sol_solution(e, &[[ONE, TWO, HALF]], 0, &cpts, 0, &ctan);
        let out = e.mem.alloc(0xc);
        vec![sol, out, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn sol_copy_to() {
    Diff::new(entry!(0x006e_8ab0, solution::copy_to(Ptr<_>, Ptr<_>)))
        .common()
        .translation_calls_plainly(&[
            0x006e_9410,
            0x006e_90a0,
            0x006e_8f40,
            0x006e_9530,
            0x006e_9470,
            0x006e_9280,
            0x006e_8f80,
            0x006e_9570,
        ])
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            stand_ins(e);
            sol_globals(e);
            sol_stubs(e);
            let (cpts, ctan) = sol_cpts();
            let this = sol_solution(e, &[[ONE, TWO, HALF], [FOUR, 0, EIGHT]], 2, &cpts, 1, &ctan);
            // The destination starts empty, its arrays with a vtable and no buffer.
            let other = e.mem.alloc(0x44);
            let vt = vtable(e);
            sol_set_array(e, vt, other + 8, 0, 0, 0);
            sol_set_array(e, vt, other + 0x20, 0, 0, 0);
            sol_set_array(e, vt, other + 0x30, 0, 0, 0);
            vec![this, other]
        })
        .run()
        .assert_same();
}

/// Stand-ins for the save/load buffer callees of `save_game`/`load_game`.
fn sol_save_stubs(e: &mut Engine) {
    // `BGSSaveGameBuffer::SaveBytes(buffer, data, size, flag)` and `SaveSizedValue`.
    e.register(0x0086_5e50, |e, a| {
        for (i, w) in a.iter().enumerate() {
            log(e, 0x865e50 + i as u32, *w);
        }
        ret(0)
    });
    e.register(0x0086_5f60, |e, a| {
        log(e, 0x865f60, a[1]);
        ret(0)
    });
    // `SaveFormID` (the save family is off here, so this stand-in serves both runs).
    e.register(0x0086_5db0, |e, a| {
        log(e, 0x865db0, a[1]);
        ret(0)
    });
    // The virtual node's save, the info array's constructor and destructor, the info's save.
    e.register(0x006f_50b0, |e, a| {
        log(e, 0x6f50b0, a[0]);
        log(e, 0x6f50b0 + 1, a[1]);
        ret(0)
    });
    e.register(0x006e_3850, |e, a| {
        log(e, 0x6e3850, a[0]);
        let data = e.mem.alloc(0x30);
        let vt = vtable(e);
        sol_set_array(e, vt, a[0], data, 1, 1);
        ret(a[0])
    });
    e.register(0x006e_38b0, |e, a| {
        log(e, 0x6e38b0, a[0]);
        ret(0)
    });
    e.register(0x006d_c890, |e, a| {
        log(e, 0x6dc890, a[0]);
        log(e, 0x6dc890 + 1, a[1]);
        ret(0)
    });
    // `LoadBytes`, `LoadSizedValue` (always 2), `LoadFormID`, the info array's `SetSize`, the
    // pointer array's `SetSize` and the info's load.
    e.register(0x0086_4980, |e, a| {
        for (i, w) in a.iter().enumerate() {
            log(e, 0x864980 + i as u32, *w);
        }
        ret(0)
    });
    e.register(0x0086_4a60, |e, a| {
        log(e, 0x864a60, a[0]);
        ret(2)
    });
    // `load_23b0`'s `LoadFormID` (0x008648a0): called with the buffer only, the id comes
    // back in `eax`.
    e.register(0x0086_48a0, |e, a| {
        log(e, 0x8648a0, a[0]);
        ret(0x3000)
    });
    // `load_game`'s `LoadFormID` (0x008648e0): writes the id into the slot.
    e.register(0x0086_48e0, |e, a| {
        log(e, 0x8648e0, a[0]);
        e.mem.set_u32(a[1], 0x3000);
        ret(0)
    });
    // `save_2350`'s `SaveFormID` (0x00865df0): the save family is off here, so this stand-in
    // serves both runs.
    e.register(0x0086_5df0, |e, a| {
        log(e, 0x865df0, a[1]);
        ret(0)
    });
    e.register(0x006e_3ad0, |e, a| {
        log(e, 0x6e3ad0, a[1]);
        if e.mem.u32(a[0] + 4) == 0 {
            let data = e.mem.alloc(0x40);
            e.mem.set_u32(a[0] + 4, data);
        }
        e.mem.set_u32(a[0] + 8, a[1]);
        e.mem.set_u32(a[0] + 0xc, a[1]);
        ret(0)
    });
    e.register(0x006f_2290, |e, a| {
        log(e, 0x6f2290, a[1]);
        if e.mem.u32(a[0] + 4) == 0 {
            let data = e.mem.alloc(4 * a[1].max(1));
            e.mem.set_u32(a[0] + 4, data);
        }
        e.mem.set_u32(a[0] + 8, a[1]);
        e.mem.set_u32(a[0] + 0xc, a[1]);
        ret(0)
    });
    e.register(0x006f_5100, |e, a| {
        log(e, 0x6f5100, a[0]);
        log(e, 0x6f5100 + 1, a[1]);
        ret(0)
    });
    e.register(0x006d_c910, |e, a| {
        log(e, 0x6dc910, a[0]);
        log(e, 0x6dc910 + 1, a[1]);
        ret(0)
    });
    // The buffer's first virtual function (the version byte: 0x12 reads the door ids, 0 does
    // not) and the location vtable's slot 4.
    e.register(VT_FN, |e, a| {
        log(e, 0xff2000, a[0]);
        ret(0)
    });
    e.register(VT_FN + 0x44, |e, a| {
        log(e, 0xff2044, a[0]);
        ret(0x12)
    });
    e.register(VT_FN + 0x40, |e, a| {
        log(e, 0xff2040, a[0]);
        ret(0)
    });
}

#[test]
fn sol_save_game() {
    Diff::new(entry!(0x006e_8b10, solution::save_game(Ptr<_>, Ptr)))
        .common()
        // The save family stays off: `SaveFormID` `00865db0` goes by address, stubbed.
        .goes_by_address(&[0x0086_5db0])
        .translation_calls_plainly(&[0x006e_8f60, 0x006e_8f40, 0x006e_8fa0, 0x006e_8f80])
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            stand_ins(e);
            sol_globals(e);
            sol_stubs(e);
            sol_save_stubs(e);
            let (cpts, ctan) = sol_cpts();
            let sol = sol_solution(e, &[[ONE, TWO, HALF], [FOUR, 0, EIGHT]], 2, &cpts, 1, &ctan);
            let buffer = e.mem.alloc(0x40);
            let vt = vtable(e);
            e.mem.set_u32(buffer, vt);
            vec![sol, buffer]
        })
        .run()
        .assert_same();
}

#[test]
fn sol_load_game() {
    Diff::new(entry!(0x006e_8d50, solution::load_game(Ptr<_>, Ptr)))
        .common()
        .translation_calls_plainly(&[
            0x006e_90a0,
            0x006e_8f60,
            0x006e_8f40,
            0x006e_9280,
            0x006e_8fa0,
            0x006e_8f80,
        ])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            stand_ins(e);
            sol_globals(e);
            sol_stubs(e);
            sol_save_stubs(e);
            let (_, ctan) = sol_cpts();
            let sol = sol_solution(e, &[], 0, &[], 0, &ctan);
            // The arrays start empty with no buffer.
            let vt = vtable(e);
            sol_set_array(e, vt, sol + 8, 0, 0, 0);
            sol_set_array(e, vt, sol + 0x20, 0, 0, 0);
            sol_set_array(e, vt, sol + 0x30, 0, 0, 0);
            // The buffer's version byte: slot 0 answers 0x12 (door ids read) or 0 (skipped).
            let buffer = e.mem.alloc(0x40);
            let bvt = vtable(e);
            e.mem.set_u32(
                bvt,
                if case.word(0) == 0 {
                    VT_FN + 0x44
                } else {
                    VT_FN
                },
            );
            e.mem.set_u32(buffer, bvt);
            vec![sol, buffer]
        })
        .run()
        .assert_same();
}

#[test]
fn sol_virtual_element() {
    Diff::new(entry!(
        0x006e_8f40,
        solution::virtual_element(Ptr<_>, u32) -> Ptr<_>
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 3, u32::MAX])])
    .setup(|e, case| {
        stand_ins(e);
        let data = e.mem.alloc(0x90);
        e.mem.set_u32(data, 0x1111);
        vec![array(e, data, 3, 3), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn sol_virtual_element_at() {
    Diff::new(entry!(
        0x006e_8f60,
        solution::virtual_element_at(Ptr<_>, u32) -> Ptr<_>
    ))
    .common()
    .translation_calls_plainly(&[0x006e_8f40])
    .inputs(&[Input::Of(&[0, 1, 2, 3, u32::MAX])])
    .setup(|e, case| {
        stand_ins(e);
        let data = e.mem.alloc(0x90);
        vec![array(e, data, 3, 3), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn sol_current_element() {
    Diff::new(entry!(
        0x006e_8f80,
        solution::current_element(Ptr<_>, u32) -> Ptr<_>
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 3, u32::MAX])])
    .setup(|e, case| {
        stand_ins(e);
        let data = e.mem.alloc(0xb4);
        vec![array(e, data, 3, 3), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn sol_current_element_at() {
    Diff::new(entry!(
        0x006e_8fa0,
        solution::current_element_at(Ptr<_>, u32) -> Ptr<_>
    ))
    .common()
    .translation_calls_plainly(&[0x006e_8f80])
    .inputs(&[Input::Of(&[0, 1, 2, 3, u32::MAX])])
    .setup(|e, case| {
        stand_ins(e);
        let data = e.mem.alloc(0xb4);
        vec![array(e, data, 3, 3), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn sol_current_first() {
    Diff::new(entry!(
        0x006e_8fc0,
        solution::current_first(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .translation_calls_plainly(&[0x006e_8f80])
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        stand_ins(e);
        let data = e.mem.alloc(0xb4);
        vec![array(e, data, 3, 3)]
    })
    .run()
    .assert_same();
}

#[test]
fn sol_current_last() {
    Diff::new(entry!(
        0x006e_8fe0,
        solution::current_last(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .translation_calls_plainly(&[0x006e_8f80])
    .inputs(&[Input::Of(&[0, 1, 5])])
    .setup(|e, case| {
        stand_ins(e);
        let data = e.mem.alloc(0xb4);
        vec![array(e, data, case.word(0), 3)]
    })
    .run()
    .assert_same();
}

#[test]
fn sol_curve_sum() {
    Diff::new(entry!(
        0x006e_9000,
        solution::curve_sum(Ptr<_>, Ptr, Ptr, Ptr, Ptr) -> f32
    ))
    .common()
    .inputs(&[
        Input::F32Swept(ONE),
        Input::F32Swept(TWO),
        Input::F32Swept(HALF),
        Input::F32Swept(MINUS_ONE),
        Input::F32Swept(FOUR),
        Input::F32Swept(EIGHT),
        Input::F32Swept(TEN),
        Input::F32Swept(0x3eaa_aaab),
    ])
    .float_sweep(FLOAT_SWEEP)
    .max_cases(256)
    .setup(|e, case| {
        stand_ins(e);
        let seg = e.mem.alloc(0x44);
        for i in 0..4 {
            e.mem.set_u32(seg + 4 * i as u32, bits(case, i));
        }
        let mut values = [0u32; 4];
        for (i, v) in values.iter_mut().enumerate() {
            *v = e.mem.alloc(4);
            e.mem.set_u32(*v, bits(case, 4 + i));
        }
        vec![seg, values[0], values[2], values[1], values[3]]
    })
    .run()
    .assert_same();
}

#[test]
fn sol_virtual_array_new() {
    Diff::new(entry!(
        0x006e_9050,
        solution::virtual_array_new(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .translation_calls_plainly(&[0x006e_9670])
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        stand_ins(e);
        vec![e.mem.alloc(0x10)]
    })
    .run()
    .assert_same();
}

#[test]
fn sol_virtual_array_dtor() {
    Diff::new(entry!(0x006e_9080, solution::virtual_array_dtor(Ptr<_>)))
        .common()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            stand_ins(e);
            sol_stubs(e);
            vec![sol_array(e, 2, 4, true)]
        })
        .run()
        .assert_same();
}

#[test]
fn sol_virtual_set_size() {
    Diff::new(entry!(
        0x006e_90a0,
        solution::virtual_set_size(Ptr<_>, u32, bool)
    ))
    .common()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 5, 8]),
        Input::Flag,
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        sol_globals(e);
        sol_stubs(e);
        let a = match case.word(2) {
            0 => sol_array(e, 2, 4, true),
            1 => sol_array(e, 0, 0, false),
            _ => sol_array(e, 3, 3, true),
        };
        vec![a, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn sol_virtual_allocate() {
    Diff::new(entry!(
        0x006e_91e0,
        solution::virtual_allocate(Ptr<_>, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 0x100])])
    .setup(|e, case| {
        stand_ins(e);
        sol_stubs(e);
        vec![e.mem.alloc(0x10), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn sol_virtual_reallocate() {
    Diff::new(entry!(
        0x006e_9210,
        solution::virtual_reallocate(Ptr<_>, u32, u32) -> u32
    ))
    .common()
    .goes_by_address(&[0x0042_f5d0])
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2, 0x100])])
    .setup(|e, case| {
        stand_ins(e);
        sol_stubs(e);
        e.register(0x0040_1020, |_, _| ret(0x4000));
        let from = e.mem.alloc(0x40);
        vec![e.mem.alloc(0x10), from, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn sol_current_array_new() {
    Diff::new(entry!(
        0x006e_9230,
        solution::current_array_new(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .translation_calls_plainly(&[0x006e_97a0])
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        stand_ins(e);
        vec![e.mem.alloc(0x10)]
    })
    .run()
    .assert_same();
}

#[test]
fn sol_current_array_dtor() {
    Diff::new(entry!(0x006e_9260, solution::current_array_dtor(Ptr<_>)))
        .common()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            stand_ins(e);
            sol_stubs(e);
            vec![sol_array(e, 2, 4, true)]
        })
        .run()
        .assert_same();
}

#[test]
fn sol_current_set_size() {
    Diff::new(entry!(
        0x006e_9280,
        solution::current_set_size(Ptr<_>, u32, bool)
    ))
    .common()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 5, 8]),
        Input::Flag,
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        sol_globals(e);
        sol_stubs(e);
        // The current-node reallocation `006a21c0` logs its words.
        e.register(0x006a_21c0, |e, a| {
            log(e, 0x6a21c0, a[1]);
            log(e, 0x6a21c0 + 1, a[2]);
            ret(0)
        });
        let a = match case.word(2) {
            0 => sol_array(e, 2, 4, true),
            1 => sol_array(e, 0, 0, false),
            _ => sol_array(e, 3, 3, true),
        };
        vec![a, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn sol_current_allocate() {
    Diff::new(entry!(
        0x006e_93c0,
        solution::current_allocate(Ptr<_>, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 0x100])])
    .setup(|e, case| {
        stand_ins(e);
        sol_stubs(e);
        vec![e.mem.alloc(0x10), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn sol_current_reallocate() {
    Diff::new(entry!(
        0x006e_93f0,
        solution::current_reallocate(Ptr<_>, u32, u32) -> u32
    ))
    .common()
    .goes_by_address(&[0x0042_f5d0])
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2, 0x100])])
    .setup(|e, case| {
        stand_ins(e);
        sol_stubs(e);
        e.register(0x0040_1020, |_, _| ret(0x4000));
        let from = e.mem.alloc(0x40);
        vec![e.mem.alloc(0x10), from, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn sol_copy_virtual_array() {
    Diff::new(entry!(
        0x006e_9410,
        solution::copy_virtual_array(Ptr<_>, Ptr<_>)
    ))
    .common()
    .translation_calls_plainly(&[0x006e_90a0, 0x006e_8f40, 0x006e_9530])
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        stand_ins(e);
        sol_globals(e);
        sol_stubs(e);
        let data = e.mem.alloc(0x60);
        for i in 0..2u32 {
            let n = data + 0x30 * i;
            e.mem.set_u32(n, 4 + i);
            point_at(e, n + 8, [ONE, TWO, HALF]);
            e.mem.set_u32(n + 0x2c, 0x1000 + i);
        }
        let this = array(e, data, 2, 2);
        let other = sol_array(e, 0, 0, false);
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn sol_copy_current_array() {
    Diff::new(entry!(
        0x006e_9470,
        solution::copy_current_array(Ptr<_>, Ptr<_>)
    ))
    .common()
    .translation_calls_plainly(&[0x006e_9280, 0x006e_8f80, 0x006e_9570])
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        stand_ins(e);
        sol_globals(e);
        sol_stubs(e);
        let data = e.mem.alloc(0x78);
        for i in 0..2u32 {
            let n = data + 0x3c * i;
            e.mem.set_u32(n, 8 + i);
            point_at(e, n + 8, [FOUR, TWO, HALF]);
            point_at(e, n + 0x2c, [ONE, 0, 0]);
            e.mem.set_u32(n + 0x38, 0x2000 + i);
        }
        let this = array(e, data, 2, 2);
        let other = sol_array(e, 0, 0, false);
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn sol_virtual_array_scalar_delete() {
    Diff::new(entry!(
        0x006e_94d0,
        solution::virtual_array_scalar_delete(Ptr<_>, u32) -> Ptr<_>
    ))
    .common()
    .translation_calls_plainly(&[0x006e_9080])
    .inputs(&[Input::Of(&[0, 1, 2, 3, u32::MAX])])
    .setup(|e, case| {
        stand_ins(e);
        sol_stubs(e);
        vec![sol_array(e, 2, 4, true), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn sol_current_array_scalar_delete() {
    Diff::new(entry!(
        0x006e_9500,
        solution::current_array_scalar_delete(Ptr<_>, u32) -> Ptr<_>
    ))
    .common()
    .translation_calls_plainly(&[0x006e_9260])
    .inputs(&[Input::Of(&[0, 1, 2, 3, u32::MAX])])
    .setup(|e, case| {
        stand_ins(e);
        sol_stubs(e);
        vec![sol_array(e, 2, 4, true), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn sol_virtual_node_assign() {
    Diff::new(entry!(
        0x006e_9530,
        solution::virtual_node_assign(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .common()
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        stand_ins(e);
        let this = e.mem.alloc(0x30);
        let other = e.mem.alloc(0x30);
        e.mem.set_u32(other, 7);
        point_at(e, other + 8, [ONE, TWO, HALF]);
        e.mem.set_u32(other + 0x10, 0x555);
        e.mem.set_u32(other + 0x2c, 0x1234);
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn sol_current_node_assign() {
    Diff::new(entry!(
        0x006e_9570,
        solution::current_node_assign(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .common()
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        stand_ins(e);
        let this = e.mem.alloc(0x3c);
        let other = e.mem.alloc(0x3c);
        e.mem.set_u32(other, 9);
        point_at(e, other + 8, [FOUR, TWO, HALF]);
        e.mem.set_u32(other + 0x10, 0x777);
        point_at(e, other + 0x2c, [EIGHT, 0, ONE]);
        e.mem.set_u32(other + 0x38, 0x4321);
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn sol_virtual_array_init() {
    Diff::new(entry!(
        0x006e_9670,
        solution::virtual_array_init(Ptr<_>, u32, u32)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 4]), Input::Of(&[0, 1, 2, 4])])
    .setup(|e, case| {
        stand_ins(e);
        sol_globals(e);
        sol_stubs(e);
        let a = e.mem.alloc(0x10);
        let vt = vtable(e);
        e.mem.set_u32(a, vt);
        vec![a, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn sol_current_array_init() {
    Diff::new(entry!(
        0x006e_97a0,
        solution::current_array_init(Ptr<_>, u32, u32)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 4]), Input::Of(&[0, 1, 2, 4])])
    .setup(|e, case| {
        stand_ins(e);
        sol_globals(e);
        sol_stubs(e);
        let a = e.mem.alloc(0x10);
        let vt = vtable(e);
        e.mem.set_u32(a, vt);
        vec![a, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn sol_find_on_curve() {
    Diff::new(entry!(
        0x006e_9830,
        solution::find_on_curve(Ptr<_>, f32, f32, bool, Ptr, Ptr, f32) -> bool
    ))
    .common()
    .translation_calls_plainly(&[0x006e_7c40, 0x006e_9000, 0x004019d0])
    .max_calls(20_000)
    .inputs(&[
        Input::Of(&[0x0000_0000, 0x3f00_0000, 0x3f80_0000]), // 0.0, 0.5, 1.0
        Input::Of(&[0x3f00_0000, 0x4120_0000]),              // 0.5, 10
        Input::Flag,
        Input::Of(&[0x3f00_0000, 0x4120_0000]), // 0.5, 10 (a zero tolerance never converges)
    ])
    .max_cases(12)
    .setup(|e, case| {
        stand_ins(e);
        sol_globals(e);
        sol_stubs(e);
        let seg = sol_segment(
            e,
            [ONE, 0, 0, 0],
            ([ONE, 0, 0], [ONE, 0, 0]),
            ([0x4120_0000, 0, 0], [0, ONE, 0]), // end position 10 in x
        );
        let out_parameter = e.mem.alloc(4);
        let out_point = e.mem.alloc(0xc);
        vec![
            seg,
            case.word(0),
            case.word(1),
            case.word(2),
            out_parameter,
            out_point,
            case.word(3),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn sol_curve_length() {
    Diff::new(entry!(
        0x006e_9af0,
        solution::curve_length(Ptr<_>, f32, f32, u32) -> f32
    ))
    .common()
    .translation_calls_plainly(&[0x006e_7c40, 0x006e_9000, 0x004019d0])
    .max_calls(100_000)
    .inputs(&[
        Input::F32Swept(0x0000_0000),
        Input::F32Swept(0x3f80_0000),
        Input::Of(&[0, 1, 2, 3, 5]),
    ])
    .float_sweep(FLOAT_SWEEP)
    .max_cases(64)
    .setup(|e, case| {
        stand_ins(e);
        sol_globals(e);
        sol_stubs(e);
        let seg = sol_segment(
            e,
            [ONE, 0, 0, 0],
            ([0x0000_0000, 0, 0], [ONE, 0, 0]),
            ([0x4120_0000, 0, 0], [0, ONE, 0]), // end position 10 in x
        );
        vec![seg, bits(case, 0), bits(case, 1), case.word(2)]
    })
    .run()
    .assert_same();
}

// ---- batch 21: the teleport-door search (teleportdoorsearch), the virtual pathing node
// (virtualpathingnode) and the run_006f50b0 save/load pair and distant-object block ----

/// Callees the `teleportdoorsearch` translations reach with plain Rust calls.
const TDS_PLAIN: &[u32] = &[
    0x006f_3460,
    0x006f_3bd0,
    0x006f_3c80,
    0x006f_3d00,
    0x006f_3d90,
    0x006f_3e30,
    0x006f_3fb0,
    0x006f_4230,
    0x006f_4320,
    0x006f_4340,
    0x006f_4390,
    0x006f_4430,
    0x006f_4480,
    0x006f_45c0,
    0x006f_4640,
    0x006f_4690,
    0x006f_46f0,
    0x006f_4790,
    0x006f_4880,
    0x006f_47f0,
];
/// The callee the `virtualpathingnode` translations reach with a plain Rust call.
const VPN_PLAIN: &[u32] = &[0x006f_4ed0];

/// `TDS_PLAIN` without `addr`: the function under test's own entry call must stay in the typed
/// side's log, so the list it is given never holds its address.
fn tds_plain(addr: u32) -> Vec<u32> {
    TDS_PLAIN.iter().copied().filter(|a| *a != addr).collect()
}

/// [`VPN_PLAIN`] without `addr`, for the same reason.
fn vpn_plain(addr: u32) -> Vec<u32> {
    VPN_PLAIN.iter().copied().filter(|a| *a != addr).collect()
}

/// The stand-ins the teleport-door functions' callees outside the family need. The array release
/// (`008454f0`) is a no-op: the tests pre-fill what it would clear.
fn tds_stand_ins(e: &mut Engine) {
    stand_ins(e);
    e.register(0x0084_54f0, |_, _| ret(0));
    e.register(0x0040_1020, |_, _| ret(0x011f_6238));
    e.register(0x00aa_42e0, |_, a| ret(a[0].wrapping_add(1)));
    e.register(0x0099_6840, |_, _| ret(0));
    e.register(0x009f_6540, |_, _| ret(0));
    e.register(0x0072_ba80, |_, _| ret(0));
    e.register(0x006a_8890, |e, a| {
        let array = a[0];
        if e.mem.u32(array + 4) == 0 {
            let data = e.mem.alloc(0xc * a[1].max(1));
            e.mem.set_u32(array + 4, data);
            e.mem.set_u32(array + 0xc, a[1]);
        }
        e.mem.set_u32(array + 8, a[1]);
        ret(0)
    });
    e.register(0x0048_3710, |_, _| ret(0));
    e.register(0x0098_2610, |_, _| ret(0));
    e.register(0x005e_04c0, |_, _| ret(0));
    e.register(0x005e_04f0, |_, _| ret(0));
    e.register(0x004f_f7e0, |_, _| ret(0));
    e.register(0x0058_6400, |_, _| ret(0));
    e.register(0x0040_fc90, |_, _| ret(5));
    e.register(0x0040_fca0, |_, _| ret(0));
    e.register(0x005c_3420, |_, a| ret(a[0].wrapping_add(4)));
    e.register(0x0058_8270, |_, _| ret(0));
    e.register(0x0054_db50, |_, _| ret(0));
    e.register(0x0056_8e50, |_, _| ret(0));
    e.register(0x0043_a320, |_, _| ret(0));
    e.register(0x0043_a2b0, |_, _| ret(0));
    e.register(0x0050_1d20, |_, _| ret(0));
    e.register(0x0050_2450, |_, _| ret(0));
    e.register(0x0050_1e50, |_, _| ret(0));
    e.register(0x0051_8000, |_, _| ret(0));
    e.register(0x0059_bb30, |_, _| ret(0));
    e.register(0x0071_7e50, |_, _| ret(0));
    e.register(0x007c_b2e0, |_, _| ret(0));
    e.register(0x0040_1030, |_, _| ret(0));
    // The locked-door penalty float (`0106c238`).
    e.map(0x0106_c000, 0x1000);
    e.mem.set_f32(0x0106_c238, 409600.0);
}

/// A search node (0x38 bytes) with `cost` and `estimate`.
fn tds_node(e: &mut Engine, cost: f32, estimate: f32) -> u32 {
    let node = e.mem.alloc(0x38);
    e.mem.set_f32(node, cost);
    e.mem.set_f32(node + 4, estimate);
    node
}

/// A teleport-door search object (0x20b8 bytes), its open-list limit `limit`.
fn tds_search(e: &mut Engine, limit: f32) -> u32 {
    let search = e.mem.alloc(0x20b8);
    e.mem.set_f32(search + 0x1ff4, limit);
    search
}

/// Puts `node` at the head of bucket 0 of the list at `list`.
fn tds_bucket0(e: &mut Engine, list: u32, node: u32) {
    e.mem.set_u32(list + 4, node);
    e.mem.set_u32(node + 0x28, list + 4);
}

#[test]
fn tds_simple_array_node_dtor() {
    Diff::new(entry!(
        0x006f_4640,
        teleport_door::simple_array_node_dtor(Ptr)
    ))
    .common()
    .plain(0x006f_4640)
    .translation_calls_plainly(&tds_plain(0x006f_4640))
    .inputs(&[Input::Word])
    .setup(|e, _| {
        tds_stand_ins(e);
        vec![e.mem.alloc(0x14)]
    })
    .run()
    .assert_same();
}

#[test]
fn tds_node_pool_new() {
    Diff::new(entry!(0x006f_4320, teleport_door::node_pool_new(Ptr) -> Ptr))
        .common()
        .plain(0x006f_4320)
        .translation_calls_plainly(&tds_plain(0x006f_4320))
        .inputs(&[Input::Word])
        .setup(|e, _| {
            tds_stand_ins(e);
            vec![e.mem.alloc(0x10)]
        })
        .run()
        .assert_same();
}

#[test]
fn tds_node_array_base_new() {
    Diff::new(entry!(0x006f_4880, teleport_door::node_array_base_new(Ptr) -> Ptr))
        .common()
        .plain(0x006f_4880)
        .translation_calls_plainly(&tds_plain(0x006f_4880))
        .inputs(&[Input::Word])
        .setup(|e, _| {
            tds_stand_ins(e);
            vec![e.mem.alloc(0x14)]
        })
        .run()
        .assert_same();
}

#[test]
fn tds_search_node_new() {
    Diff::new(entry!(0x006f_47f0, teleport_door::search_node_new(Ptr) -> Ptr))
        .common()
        .plain(0x006f_47f0)
        .translation_calls_plainly(&tds_plain(0x006f_47f0))
        .inputs(&[Input::Word])
        .setup(|e, _| {
            tds_stand_ins(e);
            let node = e.mem.alloc(0x38);
            for i in 0..14 {
                e.mem.set_u32(node + 4 * i, 0xffff_ffff);
            }
            vec![node]
        })
        .run()
        .assert_same();
}

#[test]
fn tds_pool_node_new() {
    Diff::new(entry!(0x006f_4340, teleport_door::pool_node_new(Ptr) -> u32))
        .common()
        .plain(0x006f_4340)
        .translation_calls_plainly(&tds_plain(0x006f_4340))
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            tds_stand_ins(e);
            if case.word(0) != 0 {
                e.register(0x00aa_54a0, |_, _| ret(0));
            }
            vec![e.mem.alloc(0x10)]
        })
        .run()
        .assert_same();
}

#[test]
fn tds_open_list_remove() {
    Diff::new(entry!(
        0x006f_4430,
        teleport_door::open_list_remove(Ptr, u32)
    ))
    .common()
    .plain(0x006f_4430)
    .translation_calls_plainly(&tds_plain(0x006f_4430))
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        tds_stand_ins(e);
        let list = e.mem.alloc(0x58);
        e.mem.set_f32(list, 100.0);
        let nodes: Vec<u32> = (0..3).map(|_| tds_node(e, 0.0, 0.0)).collect();
        e.mem.set_u32(list + 4, nodes[0]);
        for (i, node) in nodes.iter().enumerate() {
            e.mem.set_u32(
                node + 0x28,
                if i == 0 {
                    list + 4
                } else {
                    nodes[i - 1] + 0x2c
                },
            );
            e.mem
                .set_u32(node + 0x2c, if i < 2 { nodes[i + 1] } else { 0 });
        }
        vec![list, nodes[case.word(0) as usize]]
    })
    .run()
    .assert_same();
}

#[test]
fn tds_open_list_insert() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006f_4390,
            teleport_door::open_list_insert(Ptr, u32)
        ))
        .common()
        .by(base)
        .plain(0x006f_4390)
        .translation_calls_plainly(&tds_plain(0x006f_4390))
        // Non-negative limits and estimates: a negative key with a positive limit makes
        // the bucket index a wild word, and both sides would stop on the unmapped read.
        .inputs(&[
            Input::Of(&[0x42c8_0000, 0x3f80_0000, 0x0000_0000, 0x4120_0000]),
            Input::Of(&[
                0x0000_0000,
                0x3f80_0000,
                0x4120_0000,
                0x4248_0000,
                0x4348_0000,
            ]),
            Input::Flag,
        ])
        .max_cases(128)
        .setup(|e, case| {
            tds_stand_ins(e);
            let list = e.mem.alloc(0x58);
            e.mem.set_u32(list, case.word(0));
            let node = tds_node(e, 0.0, f32::from_bits(case.word(1)));
            if case.word(2) != 0 {
                // An existing node at the bucket's head, estimate 0.
                let other = tds_node(e, 0.0, 0.0);
                tds_bucket0(e, list, other);
                e.mem.set_u32(node + 0x2c, 0);
            }
            vec![list, node]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn tds_open_list_pop() {
    Diff::new(entry!(0x006f_46f0, teleport_door::open_list_pop(Ptr) -> u32))
        .common()
        .plain(0x006f_46f0)
        .translation_calls_plainly(&tds_plain(0x006f_46f0))
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            tds_stand_ins(e);
            let list = e.mem.alloc(0x58);
            e.mem.set_f32(list, 100.0);
            match case.word(0) {
                // Empty: null.
                0 => {}
                // Bucket 0 with a single node.
                1 => {
                    let node = tds_node(e, 0.0, 0.0);
                    tds_bucket0(e, list, node);
                }
                // Bucket 5 with two linked nodes.
                _ => {
                    let (a, b) = (tds_node(e, 0.0, 0.0), tds_node(e, 0.0, 0.0));
                    let slot = list + 4 + 4 * 5;
                    e.mem.set_u32(slot, a);
                    e.mem.set_u32(a + 0x28, slot);
                    e.mem.set_u32(a + 0x2c, b);
                    e.mem.set_u32(b + 0x28, a + 0x2c);
                }
            }
            vec![list]
        })
        .run()
        .assert_same();
}

#[test]
fn tds_scrap_node_array_new() {
    Diff::new(entry!(0x006f_45c0, teleport_door::scrap_node_array_new(Ptr) -> Ptr))
        .common()
        .plain(0x006f_45c0)
        .translation_calls_plainly(&tds_plain(0x006f_45c0))
        .inputs(&[Input::Word])
        .setup(|e, _| {
            tds_stand_ins(e);
            vec![e.mem.alloc(0x14)]
        })
        .run()
        .assert_same();
}

#[test]
fn tds_scrap_node_array_dtor() {
    Diff::new(entry!(
        0x006f_4690,
        teleport_door::scrap_node_array_dtor(Ptr)
    ))
    .common()
    .plain(0x006f_4690)
    .translation_calls_plainly(&tds_plain(0x006f_4690))
    .inputs(&[Input::Word])
    .setup(|e, _| {
        tds_stand_ins(e);
        vec![e.mem.alloc(0x14)]
    })
    .run()
    .assert_same();
}

#[test]
fn tds_node_array_set_size() {
    Diff::new(entry!(
        0x006f_4480,
        teleport_door::node_array_set_size(Ptr, u32, bool)
    ))
    .common()
    .plain(0x006f_4480)
    .translation_calls_plainly(&tds_plain(0x006f_4480))
    .inputs(&[Input::Of(&[0, 1, 2, 6, 8]), Input::Flag, Input::Flag])
    .setup(|e, case| {
        tds_stand_ins(e);
        let data = e.mem.alloc(0x100);
        // Variant 1 starts empty (capacity 0: the allocate slot runs).
        let (size, capacity) = if case.word(2) != 0 { (0, 0) } else { (4, 4) };
        let array = array(e, data, size, capacity);
        vec![array, case.word(0), u32::from(case.word(1) != 0)]
    })
    .run()
    .assert_same();
}

#[test]
fn tds_find_or_make_node() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006f_3e30,
            teleport_door::find_or_make_node(Ptr, u32, f32, Ptr) -> u32
        ))
        .common()
        .by(base)
        .plain(0x006f_3e30)
        .translation_calls_plainly(&tds_plain(0x006f_3e30))
        .inputs(&[Input::Of(&[7, 8]), Input::F32])
        .max_cases(64)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            tds_stand_ins(e);
            let search = tds_search(e, 100.0);
            // An existing node for key 7 in hash slot 0, on the open list.
            let existing = tds_node(e, 5.0, 0.0);
            e.mem.set_u32(existing + 0x30, 7);
            e.mem.set_u32(search + 0x14, existing);
            tds_bucket0(e, search + 0x1ff4, existing);
            let out = e.mem.alloc(4);
            vec![search, case.word(0), case.f32(1).to_bits(), out]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn tds_add_start_node() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006f_3d00,
            teleport_door::add_start_node(Ptr, u32, Ptr, f32) -> u32
        ))
        .common()
        .by(base)
        .plain(0x006f_3d00)
        .translation_calls_plainly(&tds_plain(0x006f_3d00))
        // Estimates at most the list's limit of 100, so the bucket index stays in range.
        .inputs(&[
            Input::Of(&[9, 7]),
            Input::Of(&[0x0000_0000, 0x3f80_0000, 0x4120_0000, 0x42c8_0000]),
        ])
        .max_cases(64)
        .setup(|e, case| {
            tds_stand_ins(e);
            let search = tds_search(e, 100.0);
            // Key 9 already exists with cost 5: answered as it is.
            let existing = tds_node(e, 5.0, 0.0);
            e.mem.set_u32(existing + 0x30, 9);
            e.mem.set_u32(search + 0x14, existing);
            let data = e.mem.alloc(0xc);
            for i in 0..3 {
                e.mem.set_u32(data + 4 * i, 0x100 + i);
            }
            vec![search, case.word(0), data, case.word(1)]
        })
        .run()
        .assert_same();
    }
}

/// A two-node chain (`end`'s parent is `start`), with positions and link words set.
fn tds_chain(e: &mut Engine) -> (u32, u32) {
    let (start, end) = (tds_node(e, 0.0, 0.0), tds_node(e, 1.0, 0.0));
    e.mem.set_u32(end + 0x24, start);
    for i in 0..3 {
        e.mem.set_u32(start + 8 + 4 * i, 0x10 + i);
        e.mem.set_u32(end + 8 + 4 * i, 0x20 + i);
    }
    for i in 0..4 {
        e.mem.set_u32(end + 0x14 + 4 * i, 0x30 + i);
    }
    (start, end)
}

/// The link array's allocate slot: 0x10 bytes per element.
fn tds_link_vtable(e: &mut Engine, links: u32) {
    let vt = e.mem.alloc(8);
    e.mem.set_u32(vt + 4, 0x0300_0150);
    e.register_double(0x0300_0150, |e, a| ret(e.mem.alloc(0x10 * a[1].max(1))));
    e.mem.set_u32(links, vt);
}

#[test]
fn tds_write_node_path() {
    Diff::new(entry!(
        0x006f_4230,
        teleport_door::write_node_path(Ptr, u32, Ptr, Ptr) -> bool
    ))
    .common()
    .plain(0x006f_4230)
    .translation_calls_plainly(&tds_plain(0x006f_4230))
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        tds_stand_ins(e);
        let points = array(e, 0, 0, 0);
        let links = array(e, 0, 0, 0);
        tds_link_vtable(e, links);
        let (start, end) = tds_chain(e);
        let node = match case.word(0) {
            0 => 0,
            1 => start,
            _ => end,
        };
        vec![0, node, points, links]
    })
    .run()
    .assert_same();
}

#[test]
fn tds_a_star_base_new() {
    Diff::new(entry!(0x006f_3bd0, teleport_door::a_star_base_new(Ptr) -> Ptr))
        .common()
        .plain(0x006f_3bd0)
        .translation_calls_plainly(&tds_plain(0x006f_3bd0))
        .inputs(&[Input::Word])
        .setup(|e, _| {
            tds_stand_ins(e);
            let this = e.mem.alloc(0x2058);
            e.mem.set_u8(this + 0x2054, 1);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn tds_a_star_base_dtor() {
    Diff::new(entry!(0x006f_3c80, teleport_door::a_star_base_dtor(Ptr)))
        .common()
        .plain(0x006f_3c80)
        .translation_calls_plainly(&tds_plain(0x006f_3c80))
        .inputs(&[Input::Word])
        .setup(|e, _| {
            tds_stand_ins(e);
            vec![e.mem.alloc(0x2058)]
        })
        .run()
        .assert_same();
}

#[test]
fn tds_search_new() {
    Diff::new(entry!(
        0x006f_33b0,
        teleport_door::teleport_door_search_new(Ptr) -> Ptr
    ))
    .common()
    .plain(0x006f_33b0)
    .translation_calls_plainly(&tds_plain(0x006f_33b0))
    .inputs(&[Input::Word])
    .setup(|e, _| {
        tds_stand_ins(e);
        vec![e.mem.alloc(0x20b8)]
    })
    .run()
    .assert_same();
}

#[test]
fn tds_search_dtor() {
    Diff::new(entry!(
        0x006f_3460,
        teleport_door::teleport_door_search_dtor(Ptr)
    ))
    .common()
    .plain(0x006f_3460)
    .translation_calls_plainly(&tds_plain(0x006f_3460))
    .inputs(&[Input::Word])
    .setup(|e, _| {
        tds_stand_ins(e);
        vec![e.mem.alloc(0x20b8)]
    })
    .run()
    .assert_same();
}

#[test]
fn tds_is_goal_node() {
    Diff::new(entry!(0x006f_3b00, teleport_door::is_goal_node(Ptr, u32) -> bool))
        .common()
        .plain(0x006f_3b00)
        .translation_calls_plainly(&tds_plain(0x006f_3b00))
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(|e, case| {
            tds_stand_ins(e);
            let search = tds_search(e, 100.0);
            let mode = case.word(0);
            e.mem.set_u32(search + 0x2098, mode);
            e.mem.set_u8(search + 0x208c, 1);
            e.mem.set_u32(search + 0x2090, 0x4000);
            let node = tds_node(e, 0.0, 0.0);
            e.mem.set_u8(node + 8, 1);
            e.mem.set_u32(node + 0xc, 0x4000);
            if mode == 3 {
                let map = e.mem.alloc(8);
                let words = if case.word(1) != 0 { [1u32, 1] } else { [0, 1] };
                e.mem.set_u32(map, words[0]);
                e.mem.set_u32(map + 4, words[1]);
                e.register_double(0x0058_6400, move |_, _| ret(map));
            }
            vec![search, node]
        })
        .run()
        .assert_same();
}

/// The search's vtable for the loop tests: slot +4 gathers neighbours, slot +8 is the goal test.
/// Returns the slot addresses.
fn tds_search_vtable(e: &mut Engine, search: u32, gather: u32, goal: u32) {
    let vt = e.mem.alloc(0x10);
    e.mem.set_u32(vt + 4, gather);
    e.mem.set_u32(vt + 8, goal);
    e.mem.set_u32(search, vt);
}

/// A tasklet manager whose slot +0xC answers `sliced`.
fn tds_manager(e: &mut Engine, sliced: u32) {
    let manager = e.mem.alloc(4);
    let vt = e.mem.alloc(0x10);
    e.mem.set_u32(vt + 0xc, 0x0300_0120);
    e.register_double(0x0300_0120, move |_, _| ret(sliced));
    e.mem.set_u32(manager, vt);
    e.register_double(0x00b0_0a00, move |_, _| ret(manager));
}

/// The loop's search set-up: the start node on the open list, the vtable's two doubles registered.
/// `gather` runs with `(search, current, neighbours)`; `goal` answers for `(search, node)`.
fn tds_loop_case(e: &mut Engine, _case: &Case, variant: u32) -> (u32, u32, u32) {
    tds_stand_ins(e);
    let search = tds_search(e, 100.0);
    let points = array(e, 0, 0, 0);
    let links = array(e, 0, 0, 0);
    tds_link_vtable(e, links);
    let start = tds_node(e, 2.0, 0.0);
    let other = tds_node(e, 3.0, 0.0);
    let parent = tds_node(e, 1.0, 0.0);
    e.mem
        .set_u32(start + 0x24, if variant == 2 { parent } else { 0 });
    tds_bucket0(e, search + 0x1ff4, start);
    tds_manager(e, if variant == 4 { 1 } else { 0 });
    let goal_node = match variant {
        1 => start,
        3 => other,
        _ => 0,
    };
    e.register_double(0x0300_0140, move |_, a| ret(u32::from(a[1] == goal_node)));
    let steps = Cell::new(0usize);
    e.register_double(0x0300_0130, move |e, a| {
        let neighbours = a[2];
        let data = if e.mem.u32(neighbours + 4) == 0 {
            let d = e.mem.alloc(4);
            e.mem.set_u32(neighbours + 4, d);
            e.mem.set_u32(neighbours + 0xc, 1);
            d
        } else {
            e.mem.u32(neighbours + 4)
        };
        let n = match variant {
            2 => parent,
            3 => other,
            4 => {
                steps.set(steps.get() + 1);
                if steps.get() > 50 {
                    e.mem.set_u32(neighbours + 8, 0);
                    return ret(0);
                }
                let node = tds_node(e, 0.0, 0.0);
                e.mem.set_u32(node + 0x24, 0);
                node
            }
            _ => 0,
        };
        e.mem.set_u32(data, n);
        e.mem.set_u32(neighbours + 8, u32::from(n != 0));
        ret(0)
    });
    tds_search_vtable(e, search, 0x0300_0130, 0x0300_0140);
    (search, points, links)
}

#[test]
fn tds_search_loop() {
    Diff::new(entry!(0x006f_3fb0, teleport_door::search_loop(Ptr) -> u32))
        .common()
        .plain(0x006f_3fb0)
        .translation_calls_plainly(&tds_plain(0x006f_3fb0))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            let (search, _, _) = tds_loop_case(e, case, case.word(0));
            vec![search]
        })
        .run()
        .assert_same();
}

#[test]
fn tds_search_run() {
    Diff::new(entry!(
        0x006f_3d90,
        teleport_door::search_run(Ptr, Ptr, Ptr, bool) -> bool
    ))
    .common()
    .plain(0x006f_3d90)
    .translation_calls_plainly(&tds_plain(0x006f_3d90))
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
    .setup(|e, case| {
        let (search, points, links) = tds_loop_case(e, case, case.word(0));
        vec![search, points, links, u32::from(case.word(1) != 0)]
    })
    .run()
    .assert_same();
}

#[test]
fn tds_build_node_path() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006f_34e0,
            teleport_door::build_node_path(Ptr, Ptr, Ptr, Ptr, u32, f32, u32, u32) -> bool
        ))
        .common()
        .by(base)
        .plain(0x006f_34e0)
        .translation_calls_plainly(&tds_plain(0x006f_34e0))
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 2]),
            Input::Of(&[0x42c8_0000, 0x4120_0000]),
            Input::Of(&[0, 0x1234]),
            Input::Of(&[0, 2]),
        ])
        .max_cases(64)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            let variant = case.word(0);
            let (search, _, _) = tds_loop_case(e, case, if variant == 2 { 1 } else { variant });
            let start = e.mem.alloc(0x28);
            let goal = e.mem.alloc(0x28);
            point_at(e, start + 4, [ONE, TWO, HALF]);
            point_at(e, goal + 4, [TEN, TEN, TEN]);
            match variant {
                // No worldspace and no cell: false.
                0 => {}
                // A worldspace start in mode 2: false.
                1 => e.mem.set_u32(start + 0x1c, 0x4000),
                // A cell start; the goal in another cell; the loop finds the goal at once.
                _ => {
                    e.mem.set_u32(start + 0x18, 0x5000);
                    e.mem.set_u32(goal + 0x18, 0x6000);
                }
            }
            let path = e.mem.alloc(0x40);
            tds_link_vtable(e, path + 0x10);
            vec![
                search,
                start,
                goal,
                path,
                case.word(1),
                case.word(2),
                case.word(3),
                case.word(4),
            ]
        })
        .run()
        .assert_same();
    }
}

/// A door the connection gathering runs over: its position slot, teleport data and lock answer
/// are doubles; the door list holds it.
fn tds_door(e: &mut Engine, locked: bool, worldspace: u32) -> u32 {
    let door = e.mem.alloc(0x20);
    let vt = e.mem.alloc(0x200);
    e.mem.set_u32(vt + 0x1f4, 0x0300_0160);
    e.mem.set_u32(door, vt);
    let position = e.mem.alloc(0xc);
    point_at(e, position, [0x4120_0000, 0x4120_0000, 0x4120_0000]);
    e.register_double(0x0300_0160, move |_, _| ret(position));
    let data = e.mem.alloc(0xc);
    e.register_double(0x0056_8e50, move |_, _| ret(data));
    e.register_double(0x0043_a320, move |_, _| ret(worldspace));
    e.register_double(0x0043_a2b0, |_, _| ret(0x7000));
    e.register_double(0x0050_2450, move |e, a| {
        e.mem.set_u8(a[3], 0);
        ret(u32::from(!locked))
    });
    e.register_double(0x0071_7e50, move |_, _| ret(data));
    door
}

#[test]
fn tds_get_node_connections() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006f_36d0,
            teleport_door::get_node_connections(Ptr, u32, Ptr) -> bool
        ))
        .common()
        .by(base)
        .plain(0x006f_36d0)
        .translation_calls_plainly(&tds_plain(0x006f_36d0))
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5]),
            Input::F32Swept(0x4080_0000),
            Input::F32Swept(0x42c8_0000),
            Input::Of(&[0, 1, 2]),
        ])
        .max_cases(128)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            tds_stand_ins(e);
            let search = tds_search(e, 100.0);
            let variant = case.word(0);
            let node = tds_node(e, f32::from_bits(bits(case, 1)), 0.0);
            e.mem
                .set_f32(search + 0x209c, f32::from_bits(bits(case, 2)));
            let neighbours = e.mem.alloc(0x14);
            match variant {
                // Gather only: no actor and lock mode 0, worldspace node.
                0 => {
                    e.mem.set_u8(node + 8, 1);
                    e.mem.set_u32(node + 0xc, 0x4000);
                }
                // Gather only, cell node.
                1 => {
                    e.mem.set_u8(node + 8, 0);
                    e.mem.set_u32(node + 0x10, 0x5000);
                }
                // A full door run in lock mode 2 (locked: the penalty applies).
                2..=5 => {
                    e.mem.set_u8(node + 8, 1);
                    e.mem.set_u32(node + 0xc, 0x4000);
                    e.mem.set_u32(node + 0x18, 0x4120_0000);
                    point_at(e, node + 0x18, [0x4120_0000, 0x4120_0000, 0x4120_0000]);
                    e.register(0x0059_bb30, |_, _| ret(1));
                    let locked = variant == 3;
                    let worldspace = if variant == 4 { 0x4000 } else { 0 };
                    let door = tds_door(e, locked, worldspace);
                    let doors = search + 0x20a4;
                    let data = e.mem.alloc(8);
                    e.mem.set_u32(data, door);
                    e.mem.set_u32(doors + 4, data);
                    e.mem.set_u32(doors + 8, 1);
                    e.mem.set_u32(doors + 0xc, 1);
                    e.mem.set_u32(search + 0x2098, u32::from(variant == 4));
                    e.mem.set_u32(search + 0x20a0, 0x1234);
                    e.mem.set_u32(search + 0x20b4, u32::from(variant != 5) * 2);
                    if variant == 4 {
                        e.mem.set_u32(search + 0x205c, 0x9999);
                    }
                }
                _ => {}
            }
            vec![search, node, neighbours]
        })
        .run()
        .assert_same();
    }
}

/// The four scalar deleting destructors: the destructor body, then the block freed when bit 0 of
/// `flags` is set, `this` answered.
#[test]
fn tds_search_delete_3430() {
    Diff::new(entry!(
        0x006f_3430,
        teleport_door::teleport_door_search_delete(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006f_3430)
    .translation_calls_plainly(&tds_plain(0x006f_3430))
    .inputs(&[Input::Word])
    .setup(|e, case| {
        tds_stand_ins(e);
        vec![e.mem.alloc(0x20c0), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn tds_a_star_delete_3f80() {
    Diff::new(entry!(
        0x006f_3f80,
        teleport_door::a_star_base_delete(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006f_3f80)
    .translation_calls_plainly(&tds_plain(0x006f_3f80))
    .inputs(&[Input::Word])
    .setup(|e, case| {
        tds_stand_ins(e);
        vec![e.mem.alloc(0x20c0), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn tds_simple_array_delete_4660() {
    Diff::new(entry!(
        0x006f_4660,
        teleport_door::simple_array_node_delete(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006f_4660)
    .translation_calls_plainly(&tds_plain(0x006f_4660))
    .inputs(&[Input::Word])
    .setup(|e, case| {
        tds_stand_ins(e);
        vec![e.mem.alloc(0x14), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn tds_scrap_array_delete_4850() {
    Diff::new(entry!(
        0x006f_4850,
        teleport_door::scrap_node_array_delete(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006f_4850)
    .translation_calls_plainly(&tds_plain(0x006f_4850))
    .inputs(&[Input::Word])
    .setup(|e, case| {
        tds_stand_ins(e);
        vec![e.mem.alloc(0x14), case.word(0)]
    })
    .run()
    .assert_same();
}

/// The stand-ins the virtual-pathing-node functions need: the location set-from and resolve.
fn vpn_stand_ins(e: &mut Engine, resolve: u32) {
    stand_ins(e);
    e.register(0x006d_d3e0, |_, _| ret(0));
    e.register_double(0x006d_d6f0, move |_, _| ret(resolve));
}

/// A virtual pathing node (0x30 bytes) with `flags`.
fn vpn_node(e: &mut Engine, flags: u32) -> u32 {
    let node = e.mem.alloc(0x30);
    for i in 0..12 {
        e.mem.set_u32(node + 4 * i, 0xaa);
    }
    e.mem.set_u32(node, flags);
    node
}

#[test]
fn vpn_from_location() {
    Diff::new(entry!(
        0x006f_4da0,
        virtual_node::from_location(Ptr, u32, u32) -> Ptr
    ))
    .common()
    .plain(0x006f_4da0)
    .translation_calls_plainly(&vpn_plain(0x006f_4da0))
    .inputs(&[Input::Flag, Input::Of(&[0, 0x6000])])
    .setup(|e, case| {
        vpn_stand_ins(e, case.word(0));
        let location = e.mem.alloc(0x28);
        e.mem.set_u32(location + 0x18, 0x5000);
        e.mem.set_u32(location + 0x1c, 0x4000);
        vec![vpn_node(e, 0), location, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn vpn_from_object() {
    Diff::new(entry!(0x006f_4e40, virtual_node::from_object(Ptr, u32) -> Ptr))
        .common()
        .plain(0x006f_4e40)
        .translation_calls_plainly(&vpn_plain(0x006f_4e40))
        .inputs(&inputs(&[&P3]))
        .max_cases(64)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            vpn_stand_ins(e, 0);
            let source = e.mem.alloc(0x20);
            point_at(
                e,
                source + 0x10,
                [bits(case, 0), bits(case, 1), bits(case, 2)],
            );
            vec![vpn_node(e, 9), source]
        })
        .run()
        .assert_same();
}

#[test]
fn vpn_copy_point_to_location() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006f_4ed0,
            virtual_node::copy_point_to_location(Ptr, u32)
        ))
        .common()
        .by(base)
        .plain(0x006f_4ed0)
        .translation_calls_plainly(&vpn_plain(0x006f_4ed0))
        .inputs(&inputs(&[&P3]))
        .max_cases(64)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            stand_ins(e);
            let location = e.mem.alloc(0x28);
            let p = point(e, [bits(case, 0), bits(case, 1), bits(case, 2)]);
            vec![location, p]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn vpn_from_object_point_door() {
    Diff::new(entry!(
        0x006f_4f00,
        virtual_node::from_object_point_door(Ptr, u32, u32, u32) -> Ptr
    ))
    .common()
    .plain(0x006f_4f00)
    .translation_calls_plainly(&vpn_plain(0x006f_4f00))
    .inputs(&inputs(&[&P3, &[Input::Of(&[0, 0x6000])]]))
    .max_cases(64)
    .float_sweep(FLOAT_SWEEP)
    .setup(|e, case| {
        vpn_stand_ins(e, 0);
        let source = e.mem.alloc(0x20);
        let p = point(e, [bits(case, 0), bits(case, 1), bits(case, 2)]);
        vec![vpn_node(e, 9), source, p, case.word(3)]
    })
    .run()
    .assert_same();
}

#[test]
fn vpn_from_point_object() {
    Diff::new(entry!(
        0x006f_4f90,
        virtual_node::from_point_object(Ptr, u32, u32) -> Ptr
    ))
    .common()
    .plain(0x006f_4f90)
    .translation_calls_plainly(&vpn_plain(0x006f_4f90))
    .inputs(&inputs(&[&P3]))
    .max_cases(64)
    .float_sweep(FLOAT_SWEEP)
    .setup(|e, case| {
        vpn_stand_ins(e, 0);
        let source = e.mem.alloc(0x20);
        let p = point(e, [bits(case, 0), bits(case, 1), bits(case, 2)]);
        vec![vpn_node(e, 9), p, source]
    })
    .run()
    .assert_same();
}

#[test]
fn vpn_resolve_navmesh() {
    Diff::new(entry!(0x006f_5020, virtual_node::resolve_navmesh(Ptr)))
        .common()
        .plain(0x006f_5020)
        .translation_calls_plainly(&vpn_plain(0x006f_5020))
        .inputs(&[Input::Of(&[0, 1, 2, 6]), Input::Flag])
        .setup(|e, case| {
            vpn_stand_ins(e, case.word(1));
            vec![vpn_node(e, case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn vpn_set_location() {
    Diff::new(entry!(0x006f_5060, virtual_node::set_location(Ptr, u32)))
        .common()
        .plain(0x006f_5060)
        .translation_calls_plainly(&vpn_plain(0x006f_5060))
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            vpn_stand_ins(e, case.word(0));
            let location = e.mem.alloc(0x28);
            e.mem.set_u32(location + 0x18, 0x5000);
            vec![vpn_node(e, 0xf0), location]
        })
        .run()
        .assert_same();
}

/// The stand-ins the `run_006f50b0` functions need: the save/load buffer calls, the dynamic cast
/// and the block's pointer and task callees.
fn r6f5_stand_ins(e: &mut Engine) {
    stand_ins(e);
    for addr in [
        0x0086_5e50,
        0x0086_5df0,
        0x0086_4980,
        0x0086_48a0,
        0x0040_4eb0,
        0x0040_4ee0,
        0x006f_6d10,
        0x006f_60c0,
        0x004e_a9c0,
        0x0044_ac40,
        0x00c4_5830,
        0x005b_b4d0,
        0x00a6_1cd0,
        0x0044_cbf0,
        0x0045_cec0,
    ] {
        e.register(addr, |_, _| ret(0));
    }
    // The pointer constructors and assignments store their word.
    for addr in [0x0063_3c90, 0x0052_8cb0, 0x0066_b0d0, 0x006f_74f0] {
        e.register(addr, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            ret(a[1])
        });
    }
    e.map(0x011d_8000, 0x1000);
    e.map(0x0120_2000, 0x1000);
    e.set_global(0x011d_8514, 5u32);
    e.set_global(0x0120_2d98, 0x7000u32);
    e.set_global(0x011d_ea0c, 0x7100u32);
}

/// A virtual pathing node whose location has a vtable with the save and load slots.
fn r6f5_node(e: &mut Engine) -> u32 {
    let node = e.mem.alloc(0x30);
    let vt = e.mem.alloc(8);
    e.mem.set_u32(vt, 0x0300_0170);
    e.mem.set_u32(vt + 4, 0x0300_0178);
    e.register_double(0x0300_0170, |_, _| ret(0));
    e.register_double(0x0300_0178, |_, _| ret(0));
    e.mem.set_u32(node + 4, vt);
    node
}

#[test]
fn r6f5_save_game() {
    Diff::new(entry!(
        0x006f_50b0,
        virtual_node::save_game(Ptr<pathing::layout::VirtualPathingNode>, Ptr)
    ))
    .common()
    .plain(0x006f_50b0)
    .inputs(&[Input::Of(&[0, 0x4444, 0xffff_ffff])])
    .setup(|e, case| {
        r6f5_stand_ins(e);
        let node = r6f5_node(e);
        e.mem.set_u32(node + 0x2c, case.word(0));
        let buffer = e.mem.alloc(8);
        vec![node, buffer]
    })
    .run()
    .assert_same();
}

#[test]
fn r6f5_load_game() {
    Diff::new(entry!(
        0x006f_5100,
        virtual_node::load_game(Ptr<pathing::layout::VirtualPathingNode>, Ptr)
    ))
    .common()
    .plain(0x006f_5100)
    .inputs(&[Input::Word])
    .setup(|e, _case| {
        r6f5_stand_ins(e);
        e.register(0x0086_48a0, |_, _| ret(0x1234));
        let node = r6f5_node(e);
        let buffer = e.mem.alloc(8);
        vec![node, buffer]
    })
    .run()
    .assert_same();
}

/// A terrain node whose first word points at a word holding 0x5150.
fn r6f5_terrain_node(e: &mut Engine) -> u32 {
    let inner = e.mem.alloc(4);
    e.mem.set_u32(inner, 0x5150);
    let node = e.mem.alloc(4);
    e.mem.set_u32(node, inner);
    node
}

#[test]
fn r6f5_distant_block_new() {
    Diff::new(entry!(
        0x006f_5160,
        virtual_node::distant_block_new(Ptr, Ptr, u32, i16, i16, u8) -> Ptr
    ))
    .common()
    .plain(0x006f_5160)
    .inputs(&[
        Input::Of(&[0x77, 0]),
        Input::Of(&[0, 0xffff, 5]),
        Input::Of(&[0, 3, 0xfffe]),
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, case| {
        r6f5_stand_ins(e);
        let task_vt = e.mem.alloc(0x24);
        e.mem.set_u32(task_vt + 0x20, 0x0300_0180);
        e.register_double(0x0300_0180, |_, _| ret(0));
        e.register_double(0x006f_6d10, move |e, a| {
            e.mem.set_u32(a[0], task_vt);
            ret(a[0])
        });
        if case.word(4) != 0 {
            // The allocation fails: the exe still runs slot +0x20 on the stored null, so the
            // assignment's stand-in stores a task object to give that call a target.
            e.register(0x0040_1000, |_, _| ret(0));
            let stand_in = e.mem.alloc(4);
            e.mem.set_u32(stand_in, task_vt);
            e.register_double(0x006f_74f0, move |e, a| {
                let task = if a[1] == 0 { stand_in } else { a[1] };
                e.mem.set_u32(a[0], task);
                ret(a[1])
            });
        } else {
            e.register(0x0040_1000, |e, a| ret(e.mem.alloc(a[0])));
        }
        let block = e.mem.alloc(0x2c);
        for i in 0..11 {
            e.mem.set_u32(block + 4 * i, 0xaa);
        }
        vec![
            block,
            r6f5_terrain_node(e),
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
fn r6f5_distant_block_dtor() {
    Diff::new(entry!(0x006f_5370, virtual_node::distant_block_dtor(Ptr)))
        .common()
        .plain(0x006f_5370)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]), Input::Flag])
        .setup(|e, case| {
            r6f5_stand_ins(e);
            if case.word(1) != 0 {
                e.register(0x005b_b4d0, |_, _| ret(1));
            }
            let owner_vt = e.mem.alloc(0xec);
            e.mem.set_u32(owner_vt + 0xe8, 0x0300_0190);
            e.register_double(0x0300_0190, |_, _| ret(0));
            let owner = e.mem.alloc(4);
            e.mem.set_u32(owner, owner_vt);
            e.register_double(0x004e_a9c0, move |_, _| ret(owner));
            let block = e.mem.alloc(0x2c);
            let inner = e.mem.alloc(4);
            e.mem.set_u32(inner, 0x5150);
            let node = e.mem.alloc(4);
            e.mem.set_u32(node, inner);
            e.mem.set_u32(block, node);
            let bits = case.word(0);
            if bits & 1 != 0 {
                e.mem.set_u32(block + 0x08, 0x42);
                e.mem.set_u32(block + 0x04, 0x41);
            }
            if bits & 2 != 0 {
                e.mem.set_u32(block + 0x10, 0x43);
            }
            if bits & 4 != 0 {
                e.mem.set_u32(block + 0x18, 0x44);
                e.mem.set_u32(block + 0x1c, 0x45);
            }
            vec![block]
        })
        .run()
        .assert_same();
}

// ---- batch 21: leftovers (the placement-new thunk, the path manager's list constructors) ----

/// The placement-new thunk `006e6da0` answers its second word and reads no memory.
#[test]
fn pnew_placement_new() {
    Diff::new(entry!(
        0x006e_6da0,
        pathing::placement_new::placement_new(u32, u32) -> u32
    ))
    .family(&pathing::PATHING)
    .inputs(&[Input::Word, Input::Word])
    .run()
    .assert_same();
}

/// The free-list item base constructor `006ecc00` installs its vtable (`0106d6b8`) and touches
/// nothing else.
#[test]
fn mlist_item_base_new() {
    Diff::new(entry!(
        0x006e_cc00,
        pathing::manager_lists::item_base_new(Ptr<_>) -> Ptr<_>
    ))
    .family(&pathing::PATHING)
    .inputs(&FIXED)
    .setup(|e, _| {
        let this = e.mem.alloc(0xc);
        for offset in [0, 4, 8] {
            e.mem.set_u32(this + offset, 0xabab_abab);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

/// The list-node base constructor `006ecc20` installs its vtable (`0106d710`).
#[test]
fn mlist_node_base_new() {
    Diff::new(entry!(
        0x006e_cc20,
        pathing::manager_lists::node_base_new(Ptr<_>) -> Ptr<_>
    ))
    .family(&pathing::PATHING)
    .inputs(&FIXED)
    .setup(|e, _| {
        let this = e.mem.alloc(0xc);
        for offset in [0, 4, 8] {
            e.mem.set_u32(this + offset, 0xabab_abab);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

/// The free list's constructor `006ecc40` installs the base vtable (`0106d63c`) and clears the
/// lock word and the head.
#[test]
fn mlist_free_list_new() {
    Diff::new(entry!(
        0x006e_cc40,
        pathing::manager_lists::free_list_new(Ptr<_>) -> Ptr<_>
    ))
    .family(&pathing::PATHING)
    .inputs(&FIXED)
    .setup(|e, _| {
        let this = e.mem.alloc(0xc);
        for offset in [0, 4, 8] {
            e.mem.set_u32(this + offset, 0xabab_abab);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

/// The free list's prepend `006ecc70`: under the `InterlockedCompareExchange` spin lock at +4 it
/// links the slot's item in at the head and clears the slot. The import `00fdf1bc` stands in for
/// the real compare-and-swap; on odd cases its first acquire reports contention once, so the
/// spin loop's retry branch runs too. The `0043b460` call goes by address.
#[test]
fn mlist_free_list_prepend() {
    Diff::new(entry!(
        0x006e_cc70,
        pathing::manager_lists::free_list_prepend(Ptr<_>, Ptr)
    ))
    .family(&pathing::PATHING)
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x0043_b460])
    .inputs(&[Input::Word, Input::Word, Input::Word])
    .setup(|e, case| {
        let contend = case.word(2) & 1 == 1;
        let first = Cell::new(true);
        e.register_double(0x00fd_f1bc, move |e, a| {
            let old = e.mem.u32(a[0]);
            // An acquire (`exchange` 1, `comparand` 0) reports contention once on the cases
            // that ask for it; every call then compare-and-swaps for real.
            if a[1] == 1 && a[2] == 0 && contend && first.replace(false) {
                return ret(1);
            }
            if old == a[2] {
                e.mem.set_u32(a[0], a[1]);
            }
            ret(old)
        });
        let list = e.mem.alloc(0xc);
        e.mem.set_u32(list, 0xabab_abab);
        e.mem.set_u32(list + 4, 0);
        e.mem.set_u32(list + 8, case.word(0));
        let node = e.mem.alloc(0xc);
        e.mem.set_u32(node, case.word(1));
        e.mem.set_u32(node + 8, 0xcccc_cccc);
        let slot = e.mem.alloc(4);
        e.mem.set_u32(slot, node);
        vec![list, slot]
    })
    .run()
    .assert_same();
}

/// The pathing list's thread-local data init `006ecce0` forwards to the deleting-destructor
/// thunk `007b3fa0` with flags 0.
#[test]
fn mlist_tls_data_init() {
    Diff::new(entry!(
        0x006e_cce0,
        pathing::manager_lists::tls_data_init(Ptr)
    ))
    .family(&pathing::PATHING)
    .inputs(&FIXED)
    .setup(|e, _| {
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this, 0xabab_abab);
        e.mem.set_u32(this + 4, 0xcdcd_cdcd);
        vec![this]
    })
    .run()
    .assert_same();
}

// ---- batch 22: the LOS map and the LOS grid map (losm_/losg_) ----

/// The stand-in protocol's memory: the map lookup's key table at `LOS_MAP_STUB` (count, then
/// (key, value) pairs), the load-value queue cursor at `LOS_LOAD_QUEUE`, the form-id queue
/// cursor at `LOS_FORM_QUEUE`, and the one-word answers at `LOS_WORD_STUB` (mark at +0, cell
/// index at +4, triangle cell at +8, index array at +0x14, navmeshes-in-radius found at +0x18).
const LOS_MAP_STUB: u32 = 0x0302_0000;

const LOS_LOAD_QUEUE: u32 = 0x0302_0100;

const LOS_FORM_QUEUE: u32 = 0x0302_0200;

const LOS_WORD_STUB: u32 = 0x0302_0300;

/// The LOS map/grid callees as logged stand-ins: the heap and the allocator behind the Gamebryo
/// free, the map's set/lookup and iteration, the array and NiPointer helpers, the score getters,
/// the locks, the save/load buffer and queues, and the miscellaneous engine-map callees.
fn los22_stubs(e: &mut Engine) {
    // The log region wide enough for the grid loops (the shared helpers' own `e.map(LOG, 0x3000)`
    // after this is a no-op), and the stand-in protocol's memory past it.
    e.map(LOG, 0x2_0000);
    stand_ins(e);
    map_stubs(e);
    grid_stubs(e);
    e.map(0x0302_0000, 0x1000);
    e.map(0x0102_0000, 0x1000);
    e.map(0x0103_1000, 0x1000);
    e.map(0x0104_f000, 0x1000);
    // The LOS vtables in the exe's data: each slot the stand-in for it.
    e.map(0x0106_c000, 0x1000);
    for vt in [
        0x0106_ceacu32,
        0x0106_ceb8,
        0x0106_ced8,
        0x0106_cef8,
        0x0106_cf0c,
        0x0106_cf5c,
        0x0106_cf68,
        0x0106_cf88,
    ] {
        for slot in (0..0x20).step_by(4) {
            e.mem.set_u32(vt + slot, VT_FN + slot);
        }
    }
    // The allocator behind the Gamebryo heap free `00aa1460` (a real translation): its vtable's
    // slot 8 is the deallocate stand-in.
    let vt = vtable(e);
    let allocator = e.mem.alloc(4);
    e.mem.set_u32(allocator, vt);
    let reference = e.mem.alloc(4);
    e.mem.set_u32(reference, allocator);
    e.mem.set_u32(0x011f_6080, reference);
    // `MemoryManager` allocation.
    e.register(0x0040_1000, |e, a| {
        log(e, 0x1000, a[0]);
        ret(e.mem.alloc(a[0].max(1)))
    });
    // The map lookup: the key table at LOS_MAP_STUB (count, then (key, value) pairs).
    e.register(0x0085_3130, |e, a| {
        log(e, 0x3130, a[1]);
        let n = e.mem.u32(LOS_MAP_STUB);
        let mut found = 0u32;
        let mut value = 0u32;
        for i in 0..n {
            if e.mem.u32(LOS_MAP_STUB + 4 + 8 * i) == a[1] {
                found = 1;
                value = e.mem.u32(LOS_MAP_STUB + 8 + 8 * i);
            }
        }
        e.mem.set_u32(a[2], value);
        ret(found)
    });
    // The map set: both words logged.
    e.register(0x0084_4700, |e, a| {
        log(e, 0x4700, a[1]);
        log(e, 0x4701, a[2]);
        ret(0)
    });
    // The `BSSimpleArray` release (`008454f0`, the grids' `006dfba0` calls before rebuilding).
    e.register(0x0084_54f0, |e, a| {
        log(e, 0x54f0, a[0]);
        log(e, 0x54f1, a[1]);
        ret(0)
    });
    // The NiTMap iteration: the first non-empty bucket; the bucket-of-key slot is VT_FN+0x10.
    e.register(0x004b_9ba0, |e, a| {
        log(e, 0x9ba0, a[0]);
        let buckets = e.mem.u32(a[0] + 8);
        let n = e.mem.u32(a[0] + 4);
        let mut i = 0u32;
        while i < n {
            let first = e.mem.u32(buckets + 4 * i);
            if first != 0 {
                return ret(first);
            }
            i += 1;
        }
        ret(0)
    });
    e.register(VT_FN + 0x10, |e, a| {
        log(e, 0x10, a[1]);
        ret(a[1] % e.mem.u32(a[0] + 4).max(1))
    });
    // Array emptiness, the NiPointer helpers and the navmesh-pointer array.
    e.register(0x0076_b610, |e, a| {
        log(e, 0xb610, a[0]);
        ret(u32::from(e.mem.u32(a[0] + 8) == 0))
    });
    e.register(0x0042_fb00, |e, a| {
        log(e, 0xfb00, a[0]);
        e.mem.set_u32(a[0], 0);
        ret(0)
    });
    e.register(0x0042_fa20, |e, a| {
        log(e, 0xfa20, a[0]);
        e.mem.set_u32(a[0], e.mem.u32(a[1]));
        ret(a[0])
    });
    e.register(0x0042_fa40, |e, a| {
        log(e, 0xfa40, a[0]);
        ret(0)
    });
    e.register(0x0042_f4c0, |e, a| {
        log(e, 0xf4c0, a[0]);
        e.mem.set_u32(a[0], e.mem.u32(a[1]));
        ret(a[0])
    });
    e.register(0x0042_f800, |e, a| {
        log(e, 0xf800, a[0]);
        // An empty array.
        e.mem.set_u32(a[0] + 4, 0);
        e.mem.set_u32(a[0] + 8, 0);
        e.mem.set_u32(a[0] + 0xc, 0);
        ret(a[0])
    });
    e.register(0x0042_f830, |e, a| {
        log(e, 0xf830, a[0]);
        ret(0)
    });
    e.register(0x0042_f850, |e, a| {
        log(e, 0xf850, a[0]);
        log(e, 0xf851, a[1]);
        ret(a[1])
    });
    // The LOS map's score getters, the triangle count word and the uint array helpers.
    e.register(0x0055_b980, |e, a| {
        log(e, 0xb980, a[0]);
        ret(e.mem.u32(a[0] + 0x2c))
    });
    e.register(0x006d_7ee0, |e, a| {
        log(e, 0x7ee0, a[1]);
        ret(u32::from(
            e.mem.u8(e.mem.u32(a[0] + 0x18).wrapping_add(a[1])),
        ))
    });
    e.register(0x006d_8970, |e, a| {
        log(e, 0x8970, a[1]);
        let scores = e.mem.u32(a[0] + 0x18);
        e.mem.set_u8(scores.wrapping_add(a[1]), a[2] as u8);
        ret(0)
    });
    e.register(0x0043_8660, |e, a| {
        log(e, 0x8660, a[0]);
        ret(a[0])
    });
    e.register(0x0043_8690, |e, a| {
        log(e, 0x8690, a[0]);
        ret(0)
    });
    e.register(0x007c_b2e0, |e, a| {
        log(e, 0xb2e0, a[0]);
        ret(e.mem.u32(a[1]))
    });
    e.register(0x0060_bef0, |e, a| {
        log(e, 0xbef0, a[0]);
        log(e, 0xbef1, a[1]);
        ret(0)
    });
    // The save/load buffer: the raw calls log their words; the variable-sized value and the form
    // id come from their queues.
    e.register(0x0086_5e50, |e, a| {
        log(e, 0x5e50, a[1]);
        log(e, 0x5e51, a[2]);
        log(e, 0x5e52, a[3]);
        ret(0)
    });
    e.register(0x0086_5db0, |e, a| {
        log(e, 0x5db0, a[1]);
        log(e, 0x5db1, a[2]);
        ret(0)
    });
    e.register(0x0086_5f60, |e, a| {
        log(e, 0x5f60, a[1]);
        ret(0)
    });
    e.register(0x0086_5f20, |e, a| {
        log(e, 0x5f20, a[0]);
        ret(e.mem.u32(LOS_WORD_STUB))
    });
    e.register(0x0086_5ff0, |e, a| {
        log(e, 0x5ff0, a[1]);
        log(e, 0x5ff1, a[2]);
        ret(0)
    });
    e.register(0x0086_4980, |e, a| {
        log(e, 0x4980, a[1]);
        log(e, 0x4981, a[2]);
        ret(0)
    });
    e.register(0x0086_4a60, |e, a| {
        log(e, 0x4a60, a[0]);
        let p = e.mem.u32(LOS_LOAD_QUEUE);
        let v = e.mem.u32(p);
        e.mem.set_u32(LOS_LOAD_QUEUE, p + 4);
        ret(v)
    });
    e.register(0x0086_48e0, |e, a| {
        log(e, 0x48e0, a[0]);
        let p = e.mem.u32(LOS_FORM_QUEUE);
        e.mem.set_u32(a[1], e.mem.u32(p));
        e.mem.set_u32(LOS_FORM_QUEUE, p + 4);
        ret(0)
    });
    // The location and navmesh helpers.
    e.register(0x0044_edb0, |e, a| {
        log(e, 0xedb0, a[0]);
        ret(e.mem.u32(a[0] + 0x14))
    });
    e.register(0x005c_3420, |e, a| {
        log(e, 0x3420, a[0]);
        ret(a[1])
    });
    e.register(0x0069_1240, |e, a| {
        log(e, 0x1240, a[0]);
        ret(e.mem.u32(LOS_WORD_STUB + 4))
    });
    e.register(0x0069_1350, |e, a| {
        log(e, 0x1350, a[0]);
        log(e, 0x1351, a[1]);
        // The out array gets the single index at LOS_WORD_STUB+8.
        let buffer = e.mem.alloc(4);
        e.mem.set_u32(buffer, e.mem.u32(LOS_WORD_STUB + 8));
        e.mem.set_u32(a[2] + 4, buffer);
        e.mem.set_u32(a[2] + 8, 1);
        ret(0)
    });
    e.register(0x0069_11f0, |e, a| {
        log(e, 0x11f0, a[1]);
        ret(e.mem.u32(LOS_WORD_STUB + 0x14))
    });
    e.register(0x0042_f5a0, |_, a| ret(a[0].min(a[1])));
    e.register(0x005e_eda0, |e, a| {
        log(e, 0xeda0, a[1]);
        ret(e.mem.u32(a[0] + 4).wrapping_add(2 * a[1]))
    });
    e.register(0x0068_f320, |e, a| {
        log(e, 0xf320, a[0]);
        ret(0)
    });
    e.register(0x0046_4ff0, |e, a| {
        log(e, 0x4ff0, a[0]);
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    // The locks and the remaining engine-map callees.
    for (addr, tag) in [
        (0x00aa_5fc0u32, 0x5fc0u32),
        (0x00aa_6060, 0x6060),
        (0x00aa_5ff0, 0x5ff0),
        (0x00aa_62e0, 0x62e0),
        (0x00aa_62c0, 0x62c0),
        (0x0049_68b0, 0x68b0),
        (0x0049_6910, 0x6910),
        (0x004f_f7e0, 0xf7e0),
        (0x006c_6c60, 0x6c60),
        (0x006c_6ce0, 0x6ce0),
        (0x0060_0ab0, 0x0ab0),
        (0x0084_b5c0, 0xb5c0),
        (0x0072_ba80, 0xba80),
        (0x005e_f650, 0xf650),
        (0x006e_6da0, 0x6da0),
    ] {
        e.register_double(addr, move |e, a| {
            log(e, tag, a[0]);
            ret(0)
        });
    }
    // The navmeshes-in-radius gather: the found flag at LOS_WORD_STUB+0x18.
    e.register(0x006d_8a20, |e, a| {
        log(e, 0x8a20, a[0]);
        log(e, 0x8a21, a[1]);
        ret(e.mem.u32(LOS_WORD_STUB + 0x18))
    });
    // The cell array's constructor runs for real (`006e1020` -> `006b3eb0`, all zeros here).
    // The debug geometry's callees.
    e.register(0x00aa_13e0, |e, a| {
        log(e, 0x13e0, a[0]);
        ret(e.mem.alloc(a[0].max(1)))
    });
    e.register(0x00a5_ecb0, |e, a| {
        log(e, 0xecb0, a[1]);
        let vt = e.mem.alloc(0xe0);
        for slot in (0..0xe0).step_by(4) {
            e.mem.set_u32(vt + slot, VT_FN + slot);
        }
        e.mem.set_u32(a[0], vt);
        ret(a[0])
    });
    e.register(VT_FN + 0xdc, |e, a| {
        log(e, 0xdc, a[1]);
        ret(0)
    });
    e.register(0x0043_91c0, |e, a| {
        log(e, 0x91c0, a[0]);
        ret(a[0])
    });
    e.register(0x0063_3c90, |e, a| {
        log(e, 0x3c90, a[0]);
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    e.register(0x0045_cec0, |e, a| {
        log(e, 0xcec0, a[0]);
        ret(0)
    });
    e.register(0x0049_ed90, |e, a| {
        log(e, 0xed90, a[0]);
        log(e, 0xed91, a[1]);
        ret(0)
    });
    e.register(0x00a7_5650, |e, a| {
        log(e, 0x5650, a[0]);
        ret(a[0])
    });
    e.register(0x004b_c450, |e, a| {
        log(e, 0xc450, a[0]);
        ret(0)
    });
    e.register(0x0068_c9f0, |e, a| {
        log(e, 0xc9f0, a[0]);
        log(e, 0xc9f1, a[1]);
        ret(0)
    });
    e.register(0x0043_9410, |e, a| {
        log(e, 0x9410, a[0]);
        log(e, 0x9411, a[1]);
        ret(0)
    });
    e.register(0x0041_4430, |e, a| {
        log(e, 0x4430, a[0]);
        log(e, 0x4431, a[1]);
        log(e, 0x4432, a[2]);
        log(e, 0x4433, a[3]);
        ret(a[0])
    });
    e.register(0x0040_1050, |e, a| {
        log(e, 0x1050, a[0]);
        log(e, 0x1051, a[1]);
        log(e, 0x1052, a[2]);
        ret(0)
    });
    e.register(0x004b_3570, |e, a| {
        log(e, 0x3570, a[0]);
        ret(e.mem.alloc(0x40))
    });
    e.register(0x00c5_8f00, |e, a| {
        log(e, 0x8f00, a[0]);
        log(e, 0x8f01, a[1]);
        ret(e.mem.alloc(0x40))
    });
    e.register(0x00c5_8d30, |e, a| {
        log(e, 0x8d30, a[0]);
        ret(e.mem.alloc(0x40))
    });
    e.register(0x004b_c1f0, |e, a| {
        log(e, 0xc1f0, a[0]);
        log(e, 0xc1f1, a[1]);
        log(e, 0xc1f2, a[2]);
        log(e, 0xc1f3, a[3]);
        ret(0)
    });
    e.register(0x0044_0460, |e, a| {
        log(e, 0x0460, a[0]);
        log(e, 0x0461, a[1]);
        ret(0)
    });
    e.register(0x004b_6e90, |e, a| {
        log(e, 0x6e90, a[0]);
        ret(0)
    });
    e.register(0x00b5_7e30, |e, a| {
        log(e, 0x7e30, a[0]);
        ret(0)
    });
    e.register(0x00a5_a040, |e, a| {
        log(e, 0xa040, a[0]);
        ret(0)
    });
    e.register(0x0043_d410, |e, a| {
        log(e, 0xd410, a[0]);
        ret(a[0])
    });
    e.register(0x00a5_9c60, |e, a| {
        log(e, 0x9c60, a[0]);
        log(e, 0x9c61, a[1]);
        ret(0)
    });
    // The geometry's float constants.
    e.mem.set_u32(0x0101_6264, 0.75f32.to_bits()); // ALPHA
    e.mem.set_u32(0x0101_6248, 0.5f32.to_bits()); // CIRCLE_ALPHA
    e.mem.set_u32(0x0101_e57c, 16.0f32.to_bits()); // MARKER_SIZE
    e.mem.set_u32(0x0103_11a8, 400.0f32.to_bits()); // MARKER_HEIGHT
    e.mem.set_u64(0x0101_1588, 0.5f64.to_bits()); // SCORE_SCALE
    e.mem.set_u64(0x0102_0998, 5.0f64.to_bits()); // VERTEX_RAISE
    e.mem.set_u64(0x0101_2060, 0.0f64.to_bits()); // NO_SIGHT_RADIUS
    e.mem.set_u64(0x0104_f2f0, 25.0f64.to_bits()); // CIRCLE_STEP
}

/// The counted-holder locals: `navmesh::hold` (`00690890`) makes a 4-byte frame where the
/// translation `fn_00690890` makes an 8-byte one, so the temporary it passes to the holder
/// callees compares as which local it is, not by its frame. The same `local_at` words the `HOLDER`
/// const gives the tests whose function under test reaches them directly.
fn los22_holder_locals(d: Diff) -> Diff {
    let mut d = d;
    for (callee, word, size) in [
        (0x0042_fdc0u32, 1usize, 4u32),
        (0x0042_fd70, 0, 4),
        (0x0046_4ff0, 0, 4),
        (0x0042_f4c0, 1, 4),
        (0x0042_fa40, 0, 4),
        (0x0042_fda0, 0, 4),
    ] {
        d = d.local_at(callee, word, size);
    }
    d
}

/// Chains [`los22_holder_locals`] into a test's builder.
trait Los22HolderLocals {
    fn los22_holder_locals(self) -> Diff;
}

impl Los22HolderLocals for Diff {
    fn los22_holder_locals(self) -> Diff {
        los22_holder_locals(self)
    }
}

/// The map lookup stand-in's table: count, then (key, value) pairs.
fn los22_map_table(e: &mut Engine, items: &[(u32, u32)]) {
    e.mem.set_u32(LOS_MAP_STUB, items.len() as u32);
    for (i, (k, v)) in items.iter().enumerate() {
        e.mem.set_u32(LOS_MAP_STUB + 4 + 8 * i as u32, *k);
        e.mem.set_u32(LOS_MAP_STUB + 8 + 8 * i as u32, *v);
    }
}

/// The load-value queue and the form-id queue.
fn los22_queues(e: &mut Engine, values: &[u32], forms: &[u32]) {
    let vq = e.mem.alloc(4 * values.len().max(1) as u32);
    for (i, v) in values.iter().enumerate() {
        e.mem.set_u32(vq + 4 * i as u32, *v);
    }
    e.mem.set_u32(LOS_LOAD_QUEUE, vq);
    let fq = e.mem.alloc(4 * forms.len().max(1) as u32);
    for (i, v) in forms.iter().enumerate() {
        e.mem.set_u32(fq + 4 * i as u32, *v);
    }
    e.mem.set_u32(LOS_FORM_QUEUE, fq);
}

/// A `BSSimpleArray` of word slots at `at`: the data buffer holds the slots' addresses.
fn los22_slot_array(e: &mut Engine, at: u32, slots: &[u32]) {
    let data = e.mem.alloc(4 * slots.len().max(1) as u32);
    for (i, s) in slots.iter().enumerate() {
        e.mem.set_u32(data + 4 * i as u32, *s);
    }
    let vt = vtable(e);
    e.mem.set_u32(at, vt);
    e.mem.set_u32(at + 4, data);
    e.mem.set_u32(at + 8, slots.len() as u32);
    e.mem.set_u32(at + 0xc, slots.len() as u32);
}

/// A navmesh block: key at +0xc, a triangles array at +0x38 with `triangles` entries, the grid
/// chain at +0xa8 and the info at +0x104.
fn los22_mesh(e: &mut Engine, key: u32, triangles: u32) -> u32 {
    let mesh = e.mem.alloc(0x108);
    e.mem.set_u32(mesh + 0xc, key);
    let tri_data = e.mem.alloc(0x10 * triangles.max(1));
    let tris = array(e, tri_data, triangles, triangles);
    e.mem.set_u32(mesh + 0x38, tris);
    // The search grid at +0xa8: its first word is the side length, so 0 cells (`006911c0`).
    e.mem.set_u32(mesh + 0xa8, 0);
    let info = e.mem.alloc(0x58);
    e.mem.set_u32(mesh + 0x104, info);
    mesh
}

/// A `PathingLOSMap` with a scores buffer and a navmesh array of the given mesh keys.
fn los22_los_map(e: &mut Engine, scores: &[u8], meshes: &[u32]) -> u32 {
    let map = e.mem.alloc(0x50);
    let buffer = e.mem.alloc(scores.len().max(1) as u32);
    e.mem.write(buffer, scores);
    e.mem.set_u32(map + 0x18, buffer);
    e.mem.set_u32(map + 0x2c, scores.len() as u32);
    let slots: Vec<u32> = meshes
        .iter()
        .map(|m| {
            let slot = e.mem.alloc(4);
            e.mem.set_u32(slot, *m);
            slot
        })
        .collect();
    los22_slot_array(e, map + 0x1c, &slots);
    map
}

/// An `NiTMap`-shaped table written at `at`: vtable (bucket-of-key slot VT_FN+0x10), bucket count,
/// bucket table with the entries in bucket `key % buckets`.
fn los22_nit_map_at(e: &mut Engine, at: u32, buckets: u32, items: &[(u32, u32)]) {
    let vt = vtable(e);
    e.mem.set_u32(vt + 4, VT_FN + 0x10);
    let table = e.mem.alloc(4 * buckets.max(1));
    for (key, value) in items {
        let entry = e.mem.alloc(0xc);
        e.mem.set_u32(entry + 4, *key);
        e.mem.set_u32(entry + 8, *value);
        let b = key % buckets.max(1);
        e.mem.set_u32(entry, e.mem.u32(table + 4 * b));
        e.mem.set_u32(table + 4 * b, entry);
    }
    e.mem.set_u32(at, vt);
    e.mem.set_u32(at + 4, buckets);
    e.mem.set_u32(at + 8, table);
    e.mem.set_u32(at + 0xc, items.len() as u32);
}

/// A `PathingLOSGridMap` with a grid table of the given (key, grid) items.
fn los22_grid_map(e: &mut Engine, items: &[(u32, u32)]) -> u32 {
    let map = e.mem.alloc(0x54);
    los22_nit_map_at(e, map + 8, 4, items);
    // The center location's vtable: slots 0 and 4 are the save/load stand-ins.
    let loc_vt = e.mem.alloc(8);
    e.mem.set_u32(loc_vt, VT_FN + 0x20);
    e.mem.set_u32(loc_vt + 4, VT_FN + 0x24);
    e.register(VT_FN + 0x20, |e, a| {
        log(e, 0x20, a[0]);
        ret(0)
    });
    e.register(VT_FN + 0x24, |e, a| {
        log(e, 0x24, a[0]);
        ret(0)
    });
    e.mem.set_u32(map + 0x1c, loc_vt);
    map
}

/// A `PathingLOSGrid` with the given cell pointers.
fn los22_grid(e: &mut Engine, cells: &[u32]) -> u32 {
    let grid = e.mem.alloc(0x14);
    let data = e.mem.alloc(4 * cells.len().max(1) as u32);
    for (i, c) in cells.iter().enumerate() {
        e.mem.set_u32(data + 4 * i as u32, *c);
    }
    let vt = vtable(e);
    e.mem.set_u32(grid, vt);
    e.mem.set_u32(grid + 4, data);
    e.mem.set_u32(grid + 8, cells.len() as u32);
    e.mem.set_u32(grid + 0xc, cells.len() as u32);
    grid
}

/// A `PathingLOSGridCell` with `all_seen` and an info whose navmesh is `mesh` (0 for none).
fn los22_cell(e: &mut Engine, all_seen: u8, mesh: u32) -> u32 {
    let cell = e.mem.alloc(0x1c);
    e.mem.set_u8(cell, all_seen);
    let vt = vtable(e);
    e.mem.set_u32(cell + 4, vt);
    let info = e.mem.alloc(0x58);
    e.mem.set_u32(info + 0x54, mesh);
    e.mem.set_u32(cell + 0x14, info);
    cell
}

/// A `PathingLocation` with the info at +0x10/+0x14 and the triangle at +0x24.
fn los22_location(e: &mut Engine, info: u32, triangle: u16) -> u32 {
    let loc = e.mem.alloc(0x28);
    e.mem.set_u32(loc + 0x10, info);
    e.mem.set_u32(loc + 0x14, info);
    e.mem.set_u16(loc + 0x24, triangle);
    loc
}

#[test]
fn losm_scalar_deleting_dtor() {
    Diff::new(entry!(
        0x006e_1440,
        los_map::scalar_deleting_dtor(Ptr<los_map::LosMap>, u32) -> Ptr<los_map::LosMap>
    ))
    .common()
    .translation_calls_plainly(&[0x006e_1470])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        los22_stubs(e);
        let map = los22_los_map(e, &[5, 1], &[]);
        if case.word(0) == 0 {
            e.mem.set_u32(map + 0x18, 0);
        }
        let table = e.mem.alloc(4);
        e.mem.set_u32(map + 8 + 8, table);
        vec![map, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn losm_dtor() {
    Diff::new(entry!(0x006e_1470, los_map::dtor(Ptr<los_map::LosMap>)))
        .common()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            los22_stubs(e);
            let map = los22_los_map(e, &[5, 1], &[]);
            if case.word(0) == 0 {
                e.mem.set_u32(map + 0x18, 0);
            }
            let table = e.mem.alloc(4);
            e.mem.set_u32(map + 8 + 8, table);
            vec![map]
        })
        .run()
        .assert_same();
}

#[test]
fn losm_set_up() {
    Diff::new(entry!(
        0x006e_1500,
        los_map::set_up(Ptr<los_map::LosMap>, Ptr) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        los22_stubs(e);
        let first = los22_mesh(e, 0x201, 2);
        let second = los22_mesh(e, 0x301, 3);
        let nav_meshes = e.mem.alloc(0x10);
        los22_slot_array(e, nav_meshes, &[first, second]);
        let map = e.mem.alloc(0x50);
        if case.word(0) == 1 {
            let old = e.mem.alloc(8);
            e.mem.set_u32(map + 0x18, old);
        }
        vec![map, nav_meshes]
    })
    .run()
    .assert_same();
}

#[test]
fn losm_first_score() {
    Diff::new(entry!(
        0x006e_1610,
        los_map::first_score(Ptr<los_map::LosMap>, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[9, 8, 1])])
    .setup(|e, case| {
        los22_stubs(e);
        los22_map_table(e, &[(9, 3), (1, 7)]);
        let map = los22_los_map(e, &[5, 1, 0], &[]);
        vec![map, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn losm_offset_lookup() {
    Diff::new(entry!(
        0x006e_1650,
        los_map::offset_lookup(Ptr<los_map::LosMap>, u32, Ptr) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[5, 6]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        los22_stubs(e);
        los22_map_table(e, &[(5, 0x105)]);
        let map = los22_los_map(e, &[5, 1], &[]);
        let out = e.mem.alloc(4);
        vec![map, case.word(0), out]
    })
    .run()
    .assert_same();
}

/// The locate test's map: two navmeshes (keys 0x201 and 0x301) at offsets 0 and 4.
fn los22_locate_map(e: &mut Engine, variant: u32) -> u32 {
    let first = los22_mesh(e, 0x201, 2);
    let second = los22_mesh(e, 0x301, 3);
    let map = los22_los_map(e, &[0; 8], &[first, second]);
    match variant {
        // The second key is missing from the offset map.
        1 => los22_map_table(e, &[(0x201, 0)]),
        // No navmeshes.
        2 => {
            e.mem.set_u32(map + 0x1c + 8, 0);
            los22_map_table(e, &[(0x201, 0), (0x301, 4)]);
        }
        _ => los22_map_table(e, &[(0x201, 0), (0x301, 4)]),
    }
    map
}

#[test]
fn losm_locate() {
    Diff::new(entry!(
        0x006e_1670,
        los_map::locate(Ptr<los_map::LosMap>, u32, Ptr, Ptr) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, 2, 4, 6]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        los22_stubs(e);
        let map = los22_locate_map(e, case.word(1));
        let nav_mesh = e.mem.alloc(4);
        let triangle = e.mem.alloc(4);
        vec![map, case.word(0), nav_mesh, triangle]
    })
    .run()
    .assert_same();
}

#[test]
fn losm_first_unseen() {
    Diff::new(entry!(
        0x006e_1770,
        los_map::first_unseen(Ptr<los_map::LosMap>, Ptr, Ptr) -> bool
    ))
    .common()
    .translation_calls_plainly(&[0x006e_1670])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        los22_stubs(e);
        // Scores: 5, 1, 0x80 (not positive), 0, 0x7f (no score).
        let map = los22_locate_map(e, 0);
        let scores = e.mem.alloc(5);
        e.mem.write(scores, &[5, 1, 0x80, 0, 0x7f]);
        e.mem.set_u32(map + 0x18, scores);
        e.mem.set_u32(map + 0x2c, 5);
        if case.word(0) == 1 {
            // All positive.
            e.mem.write(scores, &[5, 1, 2, 3, 4]);
        }
        if case.word(0) == 2 {
            // No navmeshes.
            e.mem.set_u32(map + 0x1c + 8, 0);
        }
        let nav_mesh = e.mem.alloc(4);
        let triangle = e.mem.alloc(4);
        vec![map, nav_mesh, triangle]
    })
    .run()
    .assert_same();
}

#[test]
fn losm_debug_geometry() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006e_1800,
            los_map::debug_geometry(Ptr<los_map::LosMap>) -> u32
        ))
        .common()
        .by(base)
        .translation_calls_plainly(&[0x006e_1670])
        .inputs(&[Input::Of(&[0, 0x4416_0000, 0x7fc0_0000])])
        .setup(|e, case| {
            los22_stubs(e);
            let mesh = los22_mesh(e, 1, 5);
            // Five triangles; the one at index 2 has flag 0x20.
            let tri_data = e.mem.alloc(5 * 0x10);
            for i in 0..5u32 {
                e.mem.set_u16(tri_data + 0x10 * i, i as u16);
                e.mem.set_u16(tri_data + 0x10 * i + 2, (i + 1) as u16);
                e.mem.set_u16(tri_data + 0x10 * i + 4, (i + 2) as u16);
                if i == 2 {
                    e.mem.set_u32(tri_data + 0x10 * i + 0xc, 0x20);
                }
            }
            let tris = array(e, tri_data, 5, 5);
            e.mem.set_u32(mesh + 0x38, tris);
            let vert_data = e.mem.alloc(3 * 0xc);
            for k in 0..3u32 {
                e.mem.set_f32(vert_data + 0xc * k, k as f32);
                e.mem.set_f32(vert_data + 0xc * k + 4, 10.0);
                e.mem.set_f32(vert_data + 0xc * k + 8, 100.0);
            }
            let verts = array(e, vert_data, 3, 3);
            e.mem.set_u32(mesh + 0x28, verts);
            los22_map_table(e, &[(1, 0)]);
            // Scores: -4 (lowest), 0x7f (none), 2 (flagged), 8 (highest), 0.
            let map = los22_los_map(e, &[0xfc, 0x7f, 2, 8, 0], &[mesh]);
            e.mem.set_f32(map + 0x3c, 1.0);
            e.mem.set_f32(map + 0x40, 2.0);
            e.mem.set_f32(map + 0x44, 3.0);
            e.mem.set_u32(map + 0x48, case.word(0));
            vec![map]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn losm_clear_scores() {
    Diff::new(entry!(
        0x006e_2000,
        los_map::clear_scores(Ptr<los_map::LosMap>)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        los22_stubs(e);
        let map = los22_los_map(e, &[5, 0, 0x81, 0x7f, 1], &[]);
        if case.word(0) == 1 {
            e.mem.set_u32(map + 0x2c, 0);
        }
        vec![map]
    })
    .run()
    .assert_same();
}

#[test]
fn losm_has_key() {
    Diff::new(entry!(
        0x006e_2050,
        los_map::has_key(Ptr<los_map::LosMap>, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[4, 5])])
    .setup(|e, case| {
        los22_stubs(e);
        los22_map_table(e, &[(4, 9)]);
        let map = los22_los_map(e, &[5], &[]);
        vec![map, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn losm_add_to_key_array() {
    Diff::new(entry!(
        0x0085_2950,
        los_map::add_to_key_array(Ptr, u32, u32)
    ))
    .common()
    .inputs(&[
        Input::Of(&[1, 2]),
        Input::Of(&[0x55, 0x66]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        los22_stubs(e);
        if case.word(2) == 1 {
            // The key 1 is already in the map with the array 0x7700.
            los22_map_table(e, &[(1, 0x7700)]);
        } else {
            los22_map_table(e, &[]);
        }
        let map = e.mem.alloc(0x20);
        vec![map, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn losg_cell_save_game() {
    Diff::new(entry!(
        0x006d_f9c0,
        los_grid::cell_save_game(Ptr<los_grid::LosGridCell>, Ptr)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        los22_stubs(e);
        let cell = los22_cell(e, case.word(0) as u8, 0);
        // The seen list: two bytes at the buffer.
        let buffer = e.mem.alloc(2);
        e.mem.write(buffer, &[0x11, 0x22]);
        e.mem.set_u32(cell + 4 + 4, buffer);
        e.mem.set_u32(cell + 4 + 8, 2);
        e.mem.set_u32(cell + 4 + 0xc, 2);
        let buf = e.mem.alloc(0x40);
        vec![cell, buf]
    })
    .run()
    .assert_same();
}

#[test]
fn losg_cell_load_game() {
    Diff::new(entry!(
        0x006d_fa70,
        los_grid::cell_load_game(Ptr<los_grid::LosGridCell>, Ptr)
    ))
    .common()
    .translation_calls_plainly(&[0x006e_10c0])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        los22_stubs(e);
        los22_queues(e, &[2], &[]);
        let cell = los22_cell(e, case.word(0) as u8, 0);
        // A reserved buffer of 4 bytes, none used.
        let cell_buf = e.mem.alloc(4);
        e.mem.set_u32(cell + 4 + 4, cell_buf);
        e.mem.set_u32(cell + 4 + 8, 0);
        e.mem.set_u32(cell + 4 + 0xc, 4);
        let buf = e.mem.alloc(0x40);
        vec![cell, buf]
    })
    .run()
    .assert_same();
}

#[test]
fn losg_set_nav_mesh_info() {
    Diff::new(entry!(
        0x006d_fb00,
        los_grid::set_nav_mesh_info(Ptr<los_grid::LosGrid>, Ptr)
    ))
    .common()
    .los22_holder_locals()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        los22_stubs(e);
        let grid = los22_grid(e, &[]);
        // The info's navmesh (info+0x54): a mesh block, or 0 when the info has none.
        let info = e.mem.alloc(0x58);
        if case.word(0) == 1 {
            let mesh = los22_mesh(e, 7, 0);
            e.mem.set_u32(info + 0x54, mesh);
        }
        vec![grid, info]
    })
    .run()
    .assert_same();
}

/// A grid whose cells are the given cell pointers, for the cell-pass tests: with an empty table
/// the passes' byte map is 0 and they return false at once.
fn losg_pass_setup(e: &mut Engine, case: &Case) -> Vec<u32> {
    los22_stubs(e);
    los22_map_table(e, &[]);
    let cell = los22_cell(e, 0, 0);
    let cells: &[u32] = if case.word(0) == 0 { &[] } else { &[cell] };
    let grid = los22_grid(e, cells);
    let argument = e.mem.alloc(4);
    let target = e.mem.alloc(4);
    e.mem.set_u32(argument, target);
    vec![grid, argument]
}

#[test]
fn losg_cell_pass_a() {
    Diff::new(entry!(
        0x006d_fd20,
        los_grid::cell_pass_a(Ptr<los_grid::LosGrid>, u32) -> bool
    ))
    .common()
    .los22_holder_locals()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(losg_pass_setup)
    .run()
    .assert_same();
}

#[test]
fn losg_cell_pass_b() {
    Diff::new(entry!(
        0x006d_fd70,
        los_grid::cell_pass_b(Ptr<los_grid::LosGrid>, u32) -> bool
    ))
    .common()
    .los22_holder_locals()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(losg_pass_setup)
    .run()
    .assert_same();
}

#[test]
fn losg_cell_test_location() {
    Diff::new(entry!(
        0x006d_fdc0,
        los_grid::cell_test_location(Ptr<los_grid::LosGrid>, Ptr) -> u8
    ))
    .common()
    .los22_holder_locals()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        los22_stubs(e);
        let cell = los22_cell(e, 1, 0);
        let grid = los22_grid(e, &[cell, cell]);
        // The location's info (info+0x54 = mesh, or 0 for none) and its triangle.
        let info = e.mem.alloc(0x58);
        if case.word(0) == 1 {
            let mesh = los22_mesh(e, 3, 0);
            e.mem.set_u32(info + 0x54, mesh);
        }
        let loc = los22_location(e, info, 1);
        // The navmesh's cell index for the location's point.
        e.mem.set_u32(
            LOS_WORD_STUB + 4,
            match case.word(0) {
                2 => 5, // outside the grid
                3 => 1, // the second cell
                _ => 0,
            },
        );
        vec![grid, loc]
    })
    .run()
    .assert_same();
}

/// The index array the `006911f0` stand-in answers: one 16-bit index `triangle`.
fn los22_index_array(e: &mut Engine, triangle: u16) -> u32 {
    let buffer = e.mem.alloc(2);
    e.mem.set_u16(buffer, triangle);
    let indices = e.mem.alloc(0x10);
    e.mem.set_u32(indices + 4, buffer);
    e.mem.set_u32(indices + 8, 1);
    e.mem.set_u32(indices + 0xc, 1);
    indices
}

#[test]
fn losg_update_location() {
    Diff::new(entry!(
        0x006d_fe90,
        los_grid::update_location(Ptr<los_grid::LosGrid>, Ptr, u8) -> bool
    ))
    .common()
    .los22_holder_locals()
    // The cell update's local `typed_call!`s (extra-data family) go by address.
    .goes_by_address(&[0x0042_fb00, 0x0042_fa40, 0x0042_f5a0, 0x0084_54f0])
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        los22_stubs(e);
        let mesh = los22_mesh(e, 3, 0);
        // The cell is all-seen; its info has the mesh, so the update pass runs its body.
        let cell = los22_cell(e, 1, if case.word(0) == 1 { mesh } else { 0 });
        // The cell's seen list: one byte.
        let byte = e.mem.alloc(1);
        e.mem.set_u32(cell + 4 + 4, byte);
        e.mem.set_u32(cell + 4 + 8, 1);
        e.mem.set_u32(cell + 4 + 0xc, 1);
        let grid = los22_grid(e, &[cell]);
        let info = e.mem.alloc(0x58);
        e.mem
            .set_u32(info + 0x54, if case.word(0) == 1 { mesh } else { 0 });
        let loc = los22_location(e, info, 7);
        // The triangle's single cell index is 0 (inside the grid); the index array holds 7.
        e.mem.set_u32(LOS_WORD_STUB + 8, 0);
        let indices = los22_index_array(e, 7);
        e.mem.set_u32(LOS_WORD_STUB + 0x14, indices);
        vec![grid, loc, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn losg_grid_save_game() {
    Diff::new(entry!(
        0x006d_ffc0,
        los_grid::grid_save_game(Ptr<los_grid::LosGrid>, Ptr)
    ))
    .common()
    .translation_calls_plainly(&[0x006d_f9c0])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        los22_stubs(e);
        let cell = los22_cell(e, 1, 0);
        let cells: &[u32] = if case.word(0) == 0 { &[] } else { &[cell] };
        let grid = los22_grid(e, cells);
        // The navmesh info: its first word is the saved form id (0 when there is none).
        if case.word(0) == 1 {
            let info = e.mem.alloc(4);
            e.mem.set_u32(info, 0x00ab_cdef);
            e.mem.set_u32(grid + 0x10, info);
        }
        let buf = e.mem.alloc(0x40);
        vec![grid, buf]
    })
    .run()
    .assert_same();
}

#[test]
fn losg_grid_load_game() {
    Diff::new(entry!(
        0x006e_0070,
        los_grid::grid_load_game(Ptr<los_grid::LosGrid>, Ptr)
    ))
    .common()
    .translation_calls_plainly(&[0x006e_0190, 0x006d_fa70, 0x006e_10c0])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        los22_stubs(e);
        // The form id 0x00123456, then the cell count (1 or 0), then the cell's seen-list count.
        let values = if case.word(0) == 0 {
            vec![0u32, 0]
        } else {
            vec![1u32, 1, 0]
        };
        los22_queues(e, &values, &[0x0012_3456]);
        // The TES singleton's info map answers the form id with an info.
        let info = e.mem.alloc(0x58);
        los22_map_table(e, &[(0x0012_3456, info)]);
        let grid = e.mem.alloc(0x14);
        let vt = vtable(e);
        e.mem.set_u32(grid, vt);
        let buf = e.mem.alloc(0x40);
        vec![grid, buf]
    })
    .run()
    .assert_same();
}

#[test]
fn losg_cell_ctor() {
    Diff::new(entry!(
        0x006e_0190,
        los_grid::cell_ctor(Ptr<los_grid::LosGridCell>) -> Ptr<los_grid::LosGridCell>
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, _case| {
        los22_stubs(e);
        let cell = e.mem.alloc(0x1c);
        e.mem.write(cell, &[0xaa; 0x1c]);
        vec![cell]
    })
    .run()
    .assert_same();
}

#[test]
fn losg_grid_map_ctor() {
    Diff::new(entry!(
        0x006e_01d0,
        los_grid::grid_map_ctor(Ptr<los_grid::LosGridMap>) -> Ptr<los_grid::LosGridMap>
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, _case| {
        los22_stubs(e);
        let map = e.mem.alloc(0x54);
        e.mem.write(map, &[0xaa; 0x54]);
        vec![map]
    })
    .run()
    .assert_same();
}

#[test]
fn losg_grid_map_scalar_deleting_dtor() {
    Diff::new(entry!(
        0x006e_0270,
        los_grid::grid_map_scalar_deleting_dtor(
            Ptr<los_grid::LosGridMap>,
            u32,
        ) -> Ptr<los_grid::LosGridMap>
    ))
    .common()
    .translation_calls_plainly(&[
        0x006e_02a0,
        0x006e_03e0,
        0x006e_0480,
        0x006e_04b0,
        0x006e_0560,
        0x006e_0590,
    ])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        los22_stubs(e);
        let grid = los22_grid(e, &[]);
        let map = los22_grid_map(e, &[(0x41, grid)]);
        vec![map, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn losg_grid_map_dtor() {
    Diff::new(entry!(
        0x006e_02a0,
        los_grid::grid_map_dtor(Ptr<los_grid::LosGridMap>)
    ))
    .common()
    .translation_calls_plainly(&[
        0x006e_03e0,
        0x006e_0480,
        0x006e_04b0,
        0x006e_0560,
        0x006e_0590,
    ])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        los22_stubs(e);
        let cell = los22_cell(e, 1, 0);
        let cells: &[u32] = if case.word(0) == 0 { &[] } else { &[cell, 0] };
        let grid = los22_grid(e, cells);
        let map = los22_grid_map(e, &[(0x41, grid)]);
        vec![map]
    })
    .run()
    .assert_same();
}

#[test]
fn losg_set_up() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006e_0320,
            los_grid::set_up(Ptr<los_grid::LosGridMap>, Ptr, f32)
        ))
        .common()
        .by(base)
        .translation_calls_plainly(&[0x006e_05f0])
        .inputs(&[Input::F32, Input::Of(&[0, 1])])
        .setup(|e, case| {
            los22_stubs(e);
            let map = los22_grid_map(e, &[]);
            let info = e.mem.alloc(0x58);
            let loc = los22_location(e, info, 1);
            e.mem.set_u32(LOS_WORD_STUB + 0x18, case.word(1));
            vec![map, loc, case.f32(0).to_bits()]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn losg_clear_grids() {
    Diff::new(entry!(
        0x006e_03e0,
        los_grid::clear_grids(Ptr<los_grid::LosGridMap>)
    ))
    .common()
    .translation_calls_plainly(&[0x006e_0480, 0x006e_04b0, 0x006e_0560, 0x006e_0590])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        los22_stubs(e);
        // One grid, then a null value.
        let cell = los22_cell(e, 1, 0);
        let grid = los22_grid(e, &[cell]);
        let map = los22_grid_map(e, &[(0x41, grid), (0x42, 0)]);
        let _ = case;
        vec![map]
    })
    .run()
    .assert_same();
}

#[test]
fn losg_grid_scalar_deleting_dtor() {
    Diff::new(entry!(
        0x006e_0480,
        los_grid::grid_scalar_deleting_dtor(Ptr<los_grid::LosGrid>, u32) -> Ptr<los_grid::LosGrid>
    ))
    .common()
    .translation_calls_plainly(&[0x006e_04b0, 0x006e_0560, 0x006e_0590])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        los22_stubs(e);
        let cell = los22_cell(e, 1, 0);
        let cells: &[u32] = if case.word(0) == 0 { &[] } else { &[cell, 0] };
        let grid = los22_grid(e, cells);
        vec![grid, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn losg_grid_dtor() {
    Diff::new(entry!(
        0x006e_04b0,
        los_grid::grid_dtor(Ptr<los_grid::LosGrid>)
    ))
    .common()
    .translation_calls_plainly(&[0x006e_0560, 0x006e_0590])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        los22_stubs(e);
        let cell = los22_cell(e, 1, 0);
        let cells: &[u32] = if case.word(0) == 0 { &[] } else { &[cell, 0] };
        let grid = los22_grid(e, cells);
        vec![grid]
    })
    .run()
    .assert_same();
}

#[test]
fn losg_cell_scalar_deleting_dtor() {
    Diff::new(entry!(
        0x006e_0560,
        los_grid::cell_scalar_deleting_dtor(
            Ptr<los_grid::LosGridCell>,
            u32,
        ) -> Ptr<los_grid::LosGridCell>
    ))
    .common()
    .translation_calls_plainly(&[0x006e_0590])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        los22_stubs(e);
        let cell = los22_cell(e, 1, 0);
        vec![cell, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn losg_cell_dtor() {
    Diff::new(entry!(
        0x006e_0590,
        los_grid::cell_dtor(Ptr<los_grid::LosGridCell>)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, _case| {
        los22_stubs(e);
        let cell = los22_cell(e, 1, 0);
        vec![cell]
    })
    .run()
    .assert_same();
}

#[test]
fn losg_reset() {
    Diff::new(entry!(
        0x006e_05b0,
        los_grid::reset(Ptr<los_grid::LosGridMap>)
    ))
    .common()
    .translation_calls_plainly(&[
        0x006e_03e0,
        0x006e_0320,
        0x006e_05f0,
        0x006e_0480,
        0x006e_04b0,
        0x006e_0560,
        0x006e_0590,
    ])
    .inputs(&[
        Input::Of(&[0x4416_0000, 0, 0x7f80_0001]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        los22_stubs(e);
        let grid = los22_grid(e, &[]);
        let map = los22_grid_map(e, &[(0x41, grid)]);
        e.mem.set_f32(map + 0x18, 0.5);
        e.mem.set_u32(map + 0x44, case.word(0));
        e.mem.set_u32(LOS_WORD_STUB + 0x18, case.word(1));
        vec![map]
    })
    .run()
    .assert_same();
}

#[test]
fn losg_add_grids() {
    Diff::new(entry!(
        0x006e_05f0,
        los_grid::add_grids(Ptr<los_grid::LosGridMap>, Ptr) -> bool
    ))
    .common()
    .translation_calls_plainly(&[0x006e_0730, 0x006e_1020])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        los22_stubs(e);
        let known = los22_grid(e, &[]);
        // Navmesh 0x200 already has a grid; 0x100 is new.
        los22_map_table(e, &[(0x201, known)]);
        let first = los22_mesh(e, 0x101, 0);
        let second = los22_mesh(e, 0x201, 0);
        let nav_meshes = e.mem.alloc(0x10);
        los22_slot_array(e, nav_meshes, &[first, second]);
        let map = los22_grid_map(e, &[]);
        let _ = case;
        vec![map, nav_meshes]
    })
    .run()
    .assert_same();
}

#[test]
fn losg_grid_ctor_from_nav_mesh() {
    Diff::new(entry!(
        0x006e_0730,
        los_grid::grid_ctor_from_nav_mesh(Ptr<los_grid::LosGrid>, Ptr) -> Ptr<los_grid::LosGrid>
    ))
    .common()
    .translation_calls_plainly(&[0x006e_1020])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, _case| {
        los22_stubs(e);
        let grid = e.mem.alloc(0x14);
        e.mem.set_u32(grid + 0x10, 9);
        let mesh = los22_mesh(e, 5, 0);
        let holder = e.mem.alloc(4);
        e.mem.set_u32(holder, mesh);
        vec![grid, holder]
    })
    .run()
    .assert_same();
}

#[test]
fn losg_fill_los_map() {
    Diff::new(entry!(
        0x006e_07a0,
        los_grid::fill_los_map(Ptr<los_grid::LosGridMap>, Ptr) -> bool
    ))
    .common()
    .los22_holder_locals()
    .translation_calls_plainly(&[0x006e_08f0, 0x006d_fd20])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        los22_stubs(e);
        let mesh = los22_mesh(e, 9, 0);
        // One grid with a navmesh, one without an info.
        let with_info = los22_grid(e, &[]);
        let info = e.mem.alloc(0x58);
        e.mem.set_u32(info + 0x54, mesh);
        e.mem.set_u32(with_info + 0x10, info);
        let without = los22_grid(e, &[]);
        let map = los22_grid_map(e, &[(0x31, with_info), (0x32, without)]);
        let _ = case;
        // The LOS map behind the NiPointer argument.
        let los_map = los22_los_map(e, &[], &[]);
        let holder = e.mem.alloc(4);
        e.mem.set_u32(holder, los_map);
        vec![map, holder]
    })
    .run()
    .assert_same();
}

#[test]
fn losg_grid_nav_mesh() {
    Diff::new(entry!(
        0x006e_08f0,
        los_grid::grid_nav_mesh(Ptr<los_grid::LosGrid>, Ptr) -> bool
    ))
    .common()
    .los22_holder_locals()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        los22_stubs(e);
        let grid = los22_grid(e, &[]);
        if case.word(0) == 1 {
            let info = e.mem.alloc(0x58);
            let mesh = los22_mesh(e, 9, 0);
            e.mem.set_u32(info + 0x54, mesh);
            e.mem.set_u32(grid + 0x10, info);
        }
        let out = e.mem.alloc(4);
        vec![grid, out]
    })
    .run()
    .assert_same();
}

#[test]
fn losg_update_from_los_map() {
    Diff::new(entry!(
        0x006e_0920,
        los_grid::update_from_los_map(Ptr<los_grid::LosGridMap>, Ptr) -> bool
    ))
    .common()
    .los22_holder_locals()
    .translation_calls_plainly(&[
        0x006d_fd70,
        0x006e_0a90,
        0x006e_0b00,
        0x006e_1020,
        0x006d_fb00,
    ])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        los22_stubs(e);
        let known = los22_grid(e, &[]);
        los22_map_table(e, &[(0x201, known)]);
        let first = los22_mesh(e, 0x101, 0);
        let second = los22_mesh(e, 0x201, 0);
        // The LOS map behind the argument: two navmesh slots, seen 1 of 4.
        let los_map = los22_los_map(e, &[1, 2, 3, 4], &[first, second]);
        e.mem.set_u32(los_map + 0x30, 1);
        e.mem.set_u32(los_map + 0x34, 3);
        e.register(0x006d_8990, |_, _| ret(2));
        e.register_double(0x006d_89b0, move |e, a| {
            log(e, 0x89b0, a[1]);
            ret(e.mem.u32(e.mem.u32(los_map + 0x1c + 4) + 4 * a[1]))
        });
        let map = los22_grid_map(e, &[]);
        let _ = case;
        let holder = e.mem.alloc(4);
        e.mem.set_u32(holder, los_map);
        vec![map, holder]
    })
    .run()
    .assert_same();
}

#[test]
fn losg_grid_ctor_from_info() {
    Diff::new(entry!(
        0x006e_0a90,
        los_grid::grid_ctor_from_info(Ptr<los_grid::LosGrid>, Ptr) -> Ptr<los_grid::LosGrid>
    ))
    .common()
    .los22_holder_locals()
    .translation_calls_plainly(&[0x006e_1020, 0x006d_fb00])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        los22_stubs(e);
        let grid = e.mem.alloc(0x14);
        let info = e.mem.alloc(0x58);
        if case.word(0) == 1 {
            let mesh = los22_mesh(e, 7, 0);
            e.mem.set_u32(info + 0x54, mesh);
        }
        vec![grid, info]
    })
    .run()
    .assert_same();
}

#[test]
fn losg_percent_seen() {
    Diff::new(entry!(0x006e_0b00, los_grid::percent_seen(Ptr) -> f32))
        .common()
        .inputs(&[
            Input::Of(&[0, 1, 3, 0x8000_0000, 0xffff_ffff, 0x7fff_ffff]),
            Input::Of(&[0, 2, 1, 0x8000_0000, 1, 0x8000_0000]),
        ])
        .setup(|e, case| {
            los22_stubs(e);
            let map = e.mem.alloc(0x38);
            e.mem.set_u32(map + 0x30, case.word(0));
            e.mem.set_u32(map + 0x34, case.word(1));
            vec![map]
        })
        .run()
        .assert_same();
}

/// The location tests' map: the location's info's first word is the key 0x42, whose grid is set.
fn losg_location_setup(e: &mut Engine, case: &Case) -> Vec<u32> {
    los22_stubs(e);
    let mesh = los22_mesh(e, 3, 0);
    let cell = los22_cell(e, 1, if case.word(0) == 1 { mesh } else { 0 });
    // The cell's seen list: one byte.
    let byte = e.mem.alloc(1);
    e.mem.set_u32(cell + 4 + 4, byte);
    e.mem.set_u32(cell + 4 + 8, 1);
    e.mem.set_u32(cell + 4 + 0xc, 1);
    let grid = los22_grid(e, &[cell]);
    los22_map_table(e, &[(0x42, grid)]);
    let map = los22_grid_map(e, &[]);
    // The location's info: word 0 the key, +0x54 the mesh, +0x24 the triangle.
    let info = e.mem.alloc(0x58);
    e.mem.set_u32(info, 0x42);
    e.mem
        .set_u32(info + 0x54, if case.word(0) == 1 { mesh } else { 0 });
    let triangle = match case.word(0) {
        2 => 0xffffu16,
        _ => 7,
    };
    let loc = los22_location(e, info, triangle);
    // The triangle's single cell index is 0; the index array holds 7.
    e.mem.set_u32(LOS_WORD_STUB + 8, 0);
    let indices = los22_index_array(e, 7);
    e.mem.set_u32(LOS_WORD_STUB + 0x14, indices);
    vec![map, loc, case.word(1)]
}

#[test]
fn losg_location_test() {
    Diff::new(entry!(
        0x006e_0b50,
        los_grid::location_test(Ptr<los_grid::LosGridMap>, Ptr) -> u8
    ))
    .common()
    .los22_holder_locals()
    .translation_calls_plainly(&[0x006d_fdc0])
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        let args = losg_location_setup(e, case);
        vec![args[0], args[1]]
    })
    .run()
    .assert_same();
}

#[test]
fn losg_location_update() {
    Diff::new(entry!(
        0x006e_0bc0,
        los_grid::location_update(Ptr<los_grid::LosGridMap>, Ptr, u8) -> bool
    ))
    .common()
    .los22_holder_locals()
    // The cell update's local `typed_call!`s (extra-data family) go by address.
    .goes_by_address(&[0x0042_fb00, 0x0042_fa40, 0x0042_f5a0, 0x0084_54f0])
    .translation_calls_plainly(&[0x006d_fe90])
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        let args = losg_location_setup(e, case);
        // The triangle's single cell index is 0; the index array holds the triangle 7, which
        // `006df780` reads through `006911f0` (its check is off, but it still uses the array).
        e.mem.set_u32(LOS_WORD_STUB + 8, 0);
        args
    })
    .run()
    .assert_same();
}

#[test]
fn losg_grid_map_save_game() {
    Diff::new(entry!(
        0x006e_0c40,
        los_grid::grid_map_save_game(Ptr<los_grid::LosGridMap>, Ptr)
    ))
    .common()
    .translation_calls_plainly(&[0x006d_ffc0, 0x006d_f9c0])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        los22_stubs(e);
        e.mem.set_u32(LOS_WORD_STUB, 0x99);
        let cell = los22_cell(e, 1, 0);
        let cells: &[u32] = if case.word(0) == 0 { &[] } else { &[cell] };
        let grid = los22_grid(e, cells);
        let map = los22_grid_map(e, &[(0x41, grid), (0x42, 0)]);
        let buf = e.mem.alloc(0x40);
        vec![map, buf]
    })
    .run()
    .assert_same();
}

#[test]
fn losg_grid_map_load_game() {
    Diff::new(entry!(
        0x006e_0d20,
        los_grid::grid_map_load_game(Ptr<los_grid::LosGridMap>, Ptr)
    ))
    .common()
    .translation_calls_plainly(&[
        0x006e_0e80,
        0x006e_0070,
        0x006e_0480,
        0x006e_04b0,
        0x006e_0560,
        0x006e_0590,
        0x006e_1020,
        0x006e_0190,
        0x006d_fa70,
        0x006e_10c0,
    ])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        los22_stubs(e);
        // Two grids: each loads its key and its info's form id, then one cell count of 0. The
        // first grid's key is 0x51 (kept), the second's is 0 (deleted).
        let forms = if case.word(0) == 0 {
            vec![0x51u32, 0x7, 0, 0x8]
        } else {
            vec![0x51u32, 0x7, 0x51, 0x8]
        };
        los22_queues(e, &[2, 0, 0], &forms);
        let info_a = e.mem.alloc(0x58);
        let info_b = e.mem.alloc(0x58);
        los22_map_table(e, &[(0x7, info_a), (0x8, info_b)]);
        let map = los22_grid_map(e, &[]);
        let buf = e.mem.alloc(0x40);
        vec![map, buf]
    })
    .run()
    .assert_same();
}

#[test]
fn losg_grid_ctor() {
    Diff::new(entry!(
        0x006e_0e80,
        los_grid::grid_ctor(Ptr<los_grid::LosGrid>) -> Ptr<los_grid::LosGrid>
    ))
    .common()
    .translation_calls_plainly(&[0x006e_1020])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, _case| {
        los22_stubs(e);
        let grid = e.mem.alloc(0x14);
        e.mem.set_u32(grid + 0x10, 5);
        vec![grid]
    })
    .run()
    .assert_same();
}

#[test]
fn losg_char_array_set_size() {
    Diff::new(entry!(
        0x006e_10c0,
        los_grid::char_array_set_size(Ptr, u32, u8)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 8, 12, 4, 2, 5]), Input::Of(&[0, 1, 0x100])])
    .setup(|e, case| {
        los22_stubs(e);
        let array = e.mem.alloc(0x10);
        let vt = vtable(e);
        e.mem.set_u32(array, vt);
        // The variant-1 cases start from a reserved buffer of 8 with 8 in use.
        if case.word(1) == 1 {
            let buffer = e.mem.alloc(8);
            e.mem.set_u32(array + 4, buffer);
            e.mem.set_u32(array + 8, 8);
            e.mem.set_u32(array + 0xc, 8);
        }
        vec![array, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn losg_table_base_scalar_deleting_dtor() {
    Diff::new(entry!(
        0x006e_11f0,
        los_grid::table_base_scalar_deleting_dtor(Ptr, u32) -> Ptr
    ))
    .common()
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        los22_stubs(e);
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this, case.word(0));
        e.mem.set_u32(this + 8, case.word(0).wrapping_mul(2));
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn losg_cell_array_scalar_deleting_dtor() {
    Diff::new(entry!(
        0x006e_1220,
        los_grid::cell_array_scalar_deleting_dtor(Ptr, u32) -> Ptr
    ))
    .common()
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        los22_stubs(e);
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this, case.word(0));
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn losg_char_array_scalar_deleting_dtor() {
    Diff::new(entry!(
        0x006e_1250,
        los_grid::char_array_scalar_deleting_dtor(Ptr, u32) -> Ptr
    ))
    .common()
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        los22_stubs(e);
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this, case.word(0));
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn losg_cell_array_ctor() {
    Diff::new(entry!(0x006e_1020, los_grid::cell_array_ctor(Ptr) -> Ptr))
        .common()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, _case| {
            los22_stubs(e);
            let this = e.mem.alloc(0x14);
            e.mem.write(this, &[0xaa; 0x14]);
            vec![this]
        })
        .run()
        .assert_same();
}

// ---- batch 22: the navmesh-info search, the max-cost search and the cover request ----

/// The batch-22 globals on the pages `stand_ins` does not map: the heuristic scale and edge scale
/// doubles, the factor floor, the door penalty and the cover request's default constants.
fn b22_globals(e: &mut Engine) {
    for page in [
        0x0101_f000,
        0x0102_1000,
        0x0106_c000,
        0x0104_e000,
        0x0102_3000,
        0x011f_4000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_f64(0x0101_ffa0, 0.1);
    e.mem.set_f64(0x0102_1928, 3.0);
    e.mem.set_u32(0x0106_c238, 409600.0f32.to_bits());
    e.mem.set_u32(0x0101_e2bc, 0.1f32.to_bits());
    e.mem.set_u32(0x0104_e0e8, 0x3f00_0000);
    e.mem.set_u32(0x0101_e704, 0x42c8_0000);
    e.mem.set_u32(0x0102_36e0, 0x43fa_0000);
    point_at(e, 0x011f_426c, [0, 0, 0]);
}

/// `00403d30` (`memset`) as a fill stand-in.
fn b22_memset(e: &mut Engine) {
    e.register(0x0040_3d30, |e, a| {
        log(e, 0x3d30, a[0]);
        log(e, 0x3d31, a[1]);
        log(e, 0x3d32, a[2]);
        for i in 0..a[2] {
            e.mem.set_u8(a[0] + i, a[1] as u8);
        }
        ret(a[0])
    });
}

/// The array release `008454f0` as a stand-in: clears the size when the word is 0.
fn b22_array_release(e: &mut Engine) {
    e.register(0x0084_54f0, |e, a| {
        log(e, 0x54f0, a[0]);
        log(e, 0x54f1, a[1]);
        if a[1] == 0 {
            e.mem.set_u32(a[0] + 8, 0);
        }
        ret(0)
    });
}

/// The thread's scrap heap stand-ins.
fn b22_scrap_heap(e: &mut Engine) {
    e.register(0x0040_1020, |_, _| ret(0x5000));
    e.register(0x00aa_42e0, |_, a| ret(a[0] + 1));
}

/// A `NavMeshInfoSearch` object (0x2088 bytes) with a stand-in vtable (its slots are `VT_FN + n`),
/// the node map's buckets by key modulo 4 and the queue's pop popping bucket 0's head.
fn infos_search_obj(e: &mut Engine) -> u32 {
    e.register(0x0099_6840, |_, a| ret(a[1] % 4));
    e.register(0x0099_6ce0, |e, a| {
        log(e, 0x6ce0, a[0]);
        let node = e.mem.u32(a[0] + 4);
        if node != 0 {
            e.mem.set_u32(a[0] + 4, e.mem.u32(node + 0x18));
        }
        ret(node)
    });
    let s = e.mem.alloc(0x2088);
    let vt = vtable(e);
    e.mem.set_u32(s, vt);
    s
}

#[test]
fn infos_simple_array_dtor_body() {
    Diff::new(entry!(
        0x006b_9610,
        info_search::simple_array_dtor_body(Ptr)
    ))
    .common()
    .plain(0x006b_9610)
    .inputs(&[Input::Of(&[0, 0x0106_c264, 0xdead_beef])])
    .setup(|e, case| {
        stand_ins(e);
        b22_array_release(e);
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this, case.word(0));
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn infos_node_ctor() {
    Diff::new(entry!(0x006b_96c0, info_search::node_ctor(Ptr) -> Ptr))
        .common()
        .plain(0x006b_96c0)
        .inputs(&[Input::Of(&[0xcd, 0xa5])])
        .setup(|e, case| {
            stand_ins(e);
            let n = e.mem.alloc(0x24);
            e.mem.write(n, &[case.word(0) as u8; 0x24]);
            vec![n]
        })
        .run()
        .assert_same();
}

#[test]
fn infos_node_new() {
    Diff::new(entry!(0x006b_9420, info_search::node_new(Ptr) -> u32))
        .common()
        .plain(0x006b_9420)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            stand_ins(e);
            // The allocation fails when the flag word is set.
            e.register(0x00aa_54a0, |e, a| {
                if e.mem.u32(LOG + 0x100) != 0 {
                    ret(0)
                } else {
                    ret(e.mem.alloc(a[1].max(4)))
                }
            });
            e.mem.set_u32(LOG + 0x100, case.word(0));
            let heap = e.mem.alloc(0x10);
            vec![heap]
        })
        .run()
        .assert_same();
}

#[test]
fn infos_heap_ctor() {
    Diff::new(entry!(0x006b_9400, info_search::heap_ctor(Ptr) -> Ptr))
        .common()
        .plain(0x006b_9400)
        .inputs(&[Input::Of(&[0, 0xa5a5_a5a5])])
        .setup(|e, case| {
            stand_ins(e);
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn infos_queue_remove() {
    Diff::new(entry!(0x006b_9540, info_search::queue_remove(Ptr, Ptr)))
        .common()
        .plain(0x006b_9540)
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
        .setup(|e, case| {
            stand_ins(e);
            let this = e.mem.alloc(0x54);
            let node = e.mem.alloc(0x24);
            let prev = e.mem.alloc(4);
            let next = e.mem.alloc(0x24);
            e.mem.set_u32(prev, 0x1111_1111);
            e.mem.set_u32(next + 0x14, 0x2222_2222);
            let p = if case.word(0) == 0 { 0 } else { prev };
            let n = if case.word(1) == 0 { 0 } else { next };
            e.mem.set_u32(node + 0x14, p);
            e.mem.set_u32(node + 0x18, n);
            vec![this, node]
        })
        .run()
        .assert_same();
}

#[test]
fn infos_queue_insert() {
    Diff::new(entry!(0x006b_94a0, info_search::queue_insert(Ptr, Ptr)))
        .common()
        .plain(0x006b_94a0)
        // 3.0: stops before the node in the bucket; 7.0: goes past it to the tail.
        .inputs(&[Input::Of(&[0x4040_0000, 0x40e0_0000])])
        .setup(|e, case| {
            stand_ins(e);
            let this = e.mem.alloc(0x54);
            // A huge scale puts every key in bucket 0.
            e.mem.set_u32(this, 0x7f7f_ffff);
            let existing = e.mem.alloc(0x24);
            e.mem.set_u32(existing, 0x40a0_0000); // fitness 5.0
            e.mem.set_u32(this + 4, existing);
            e.mem.set_u32(existing + 0x14, this + 4);
            let node = e.mem.alloc(0x24);
            e.mem.set_u32(node, case.word(0));
            vec![this, node]
        })
        .run()
        .assert_same();
}

#[test]
fn infos_node_for_key() {
    Diff::new(entry!(
        0x006b_8fe0,
        info_search::node_for_key(Ptr, u32, f32, Ptr) -> u32
    ))
    .common()
    .plain(0x006b_8fe0)
    .allow_nan_payloads()
    // key, cost, whether the bucket already holds a node with the key (cost 1.0)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::F32, Input::Of(&[0, 1])])
    .setup(|e, case| {
        stand_ins(e);
        b22_globals(e);
        let this = infos_search_obj(e);
        let key = case.word(0);
        let bucket = this + 0x14 + (key % 4) * 4;
        if case.word(2) == 1 {
            let n = e.mem.alloc(0x24);
            e.mem.set_u32(n, ONE);
            e.mem.set_u32(n + 0x1c, key);
            e.mem.set_u32(bucket, n);
        }
        let out = e.mem.alloc(4);
        vec![this, key, case.words()[1], out]
    })
    .run()
    .assert_same();
}

#[test]
fn infos_add_start_node() {
    Diff::new(entry!(
        0x006b_8ec0,
        info_search::add_start_node(Ptr, u32, Ptr, f32) -> u32
    ))
    .common()
    .plain(0x006b_8ec0)
    .allow_nan_payloads()
    // key, heuristic, whether the bucket already holds a node with the key (cost 1.0). The
    // heuristic stays below `f32::MAX / 19`: `scaled_cost`'s product then fits a float, where the
    // exe's x87 at 24 bits keeps a double's exponent and does not overflow.
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, ONE, MINUS_ONE, 0x7b00_0000, 0xfb00_0000, 0x7fc0_0000]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        b22_globals(e);
        let this = infos_search_obj(e);
        e.mem.set_u32(this + 0x1ff4, 0x7f7f_ffff); // the queue's scale: bucket 0
        let key = case.word(0);
        let bucket = this + 0x14 + (key % 4) * 4;
        if case.word(2) == 1 {
            let n = e.mem.alloc(0x24);
            e.mem.set_u32(n, ONE);
            e.mem.set_u32(n + 0x1c, key);
            e.mem.set_u32(bucket, n);
        }
        let data = e.mem.alloc(4);
        e.mem.set_u32(data, 0xaaaa);
        vec![this, key, data, case.words()[1]]
    })
    .run()
    .assert_same();
}

#[test]
fn infos_simple_array_ctor() {
    Diff::new(entry!(0x006b_9760, info_search::simple_array_ctor(Ptr) -> Ptr))
        .common()
        .plain(0x006b_9760)
        .inputs(&[Input::Of(&[0, 0xdead_beef])])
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
fn infos_scrap_array_ctor() {
    Diff::new(entry!(0x006b_9590, info_search::scrap_array_ctor(Ptr) -> Ptr))
        .common()
        .plain(0x006b_9590)
        .inputs(&[Input::Of(&[0, 0xdead_beef])])
        .setup(|e, case| {
            stand_ins(e);
            b22_scrap_heap(e);
            let this = e.mem.alloc(0x14);
            e.mem.set_u32(this, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn infos_scrap_array_dtor_body() {
    Diff::new(entry!(0x006b_9660, info_search::scrap_array_dtor_body(Ptr)))
        .common()
        .plain(0x006b_9660)
        .inputs(&[Input::Of(&[0, 0x0106_c250, 0xdead_beef])])
        .setup(|e, case| {
            stand_ins(e);
            b22_array_release(e);
            let this = e.mem.alloc(0x14);
            e.mem.set_u32(this, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn infos_astar_ctor() {
    Diff::new(entry!(0x006b_8d90, info_search::astar_ctor(Ptr) -> Ptr))
        .common()
        .plain(0x006b_8d90)
        .inputs(&[Input::Of(&[0, 0xdead_beef])])
        .setup(|e, case| {
            stand_ins(e);
            b22_globals(e);
            b22_memset(e);
            let this = e.mem.alloc(0x2088);
            e.mem.set_u32(this, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn infos_astar_dtor_body() {
    Diff::new(entry!(0x006b_8e40, info_search::astar_dtor_body(Ptr)))
        .common()
        .goes_by_address(&[0x0048_3710])
        .plain(0x006b_8e40)
        .inputs(&[Input::Of(&[0, 0x0106_c240, 0xdead_beef])])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x0098_2610, |e, a| {
                log(e, 0x2610, a[0]);
                ret(0)
            });
            let this = e.mem.alloc(0x2088);
            e.mem.set_u32(this, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn infos_info_search_dtor_body() {
    Diff::new(entry!(0x006b_8420, info_search::info_search_dtor_body(Ptr)))
        .common()
        .goes_by_address(&[0x0048_3710])
        .plain(0x006b_8420)
        .inputs(&[Input::Of(&[0, 0x0106_c22c, 0xdead_beef])])
        .setup(|e, case| {
            stand_ins(e);
            e.register(0x0050_1e50, |e, a| {
                log(e, 0x1e50, a[0]);
                ret(0)
            });
            e.register(0x0098_2610, |_, _| ret(0));
            let this = e.mem.alloc(0x2088);
            e.mem.set_u32(this, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

/// The `Search` (006b9180) cases: 0 the first popped node is the goal, 1 its connections run and
/// the queue then empties, 2 the queue is empty from the start.
fn infos_search_case(e: &mut Engine, case: &Case) -> u32 {
    stand_ins(e);
    b22_globals(e);
    b22_array_release(e);
    b22_scrap_heap(e);
    // The `GetCurrentThreadId` import, which `0040fc90` reads.
    e.register(0x00fd_f1d0, |_, _| ret(0x1234));
    let this = infos_search_obj(e);
    e.mem.set_u32(this + 0x1ff4, 0x7f7f_ffff); // the queue's scale: bucket 0
                                               // IsGoalNode (slot 8): the node's data is the goal mesh.
    e.register(VT_FN + 8, |e, a| {
        log(e, 0x9008, a[1]);
        ret(u32::from(e.mem.u32(a[1] + 8) == e.mem.u32(a[0] + 0x2074)))
    });
    // GetNodeConnections (slot 4): one fresh connection node each time. The vcall's words are
    // (this, node, out), so the array is word 2.
    e.register(VT_FN + 4, |e, a| {
        log(e, 0x9004, a[2]);
        let out = a[2];
        if e.mem.u32(out + 4) == 0 {
            let buf = e.mem.alloc(0x40);
            e.mem.set_u32(out + 4, buf);
        }
        let size = e.mem.u32(out + 8);
        let n = e.mem.alloc(0x24);
        e.mem.set_u32(n + 4, ONE);
        e.mem.set_u32(n + 0x1c, 0x77);
        e.mem.set_u32(e.mem.u32(out + 4) + 4 * size, n);
        e.mem.set_u32(out + 8, size + 1);
        ret(0)
    });
    // The pop answers the pre-linked node once, then null.
    e.register(0x0099_6ce0, |e, a| {
        log(e, 0x6ce0, a[0]);
        if e.mem.u32(LOG + 0x200) != 0 {
            return ret(0);
        }
        e.mem.set_u32(LOG + 0x200, 1);
        let node = e.mem.u32(a[0] + 4);
        if node != 0 {
            e.mem.set_u32(a[0] + 4, e.mem.u32(node + 0x18));
        }
        ret(node)
    });
    if case.word(0) != 2 {
        let node = e.mem.alloc(0x24);
        e.mem.set_u32(this + 0x2074, 0xaaaa);
        e.mem
            .set_u32(node + 8, if case.word(0) == 0 { 0xaaaa } else { 0xbbbb });
        e.mem.set_u32(node + 0x1c, 1);
        e.mem.set_u32(this + 0x1ff4 + 4, node);
        e.mem.set_u32(node + 0x14, this + 0x1ff4 + 4);
    }
    this
}

#[test]
fn infos_search() {
    Diff::new(entry!(0x006b_9180, info_search::search(Ptr) -> u32))
        .common()
        .plain(0x006b_9180)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| vec![infos_search_case(e, case)])
        .run()
        .assert_same();
}

#[test]
fn infos_run() {
    Diff::new(entry!(
        0x006b_8f40,
        info_search::run(Ptr, u32, u32, u8) -> bool
    ))
    .common()
    .goes_by_address(&[0x0040_fc90])
    .plain(0x006b_8f40)
    // the words to the path step, use_best, the best node so far
    .inputs(&[
        Input::Word,
        Input::Word,
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        let this = infos_search_case(e, case);
        // The tasklet manager's slot 0xc answers whether the thread runs in a tasklet.
        let manager = e.mem.alloc(4);
        let mvt = vtable(e);
        e.mem.set_u32(manager, mvt);
        e.mem.set_u32(LOG + 0x400, manager);
        e.register(0x00b0_0a00, |e, _| ret(e.mem.u32(LOG + 0x400)));
        e.register(VT_FN + 0xc, |_, _| ret(0));
        e.register(0x0099_6ae0, |e, a| {
            log(e, 0x6ae0, a[0]);
            log(e, 0x6ae1, a[1]);
            log(e, 0x6ae2, a[2]);
            log(e, 0x6ae3, a[3]);
            ret(0)
        });
        let best = if case.word(3) == 0 {
            0
        } else {
            e.mem.alloc(0x24)
        };
        e.mem.set_u32(this + 0x2048, best);
        vec![this, case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn infos_run_from_locations() {
    Diff::new(entry!(
        0x006b_8c50,
        info_search::run_from_locations(Ptr, u32, Ptr, u32, Ptr, u32, u32, u32, u32) -> bool
    ))
    .common()
    .goes_by_address(&[0x0040_fc90])
    .plain(0x006b_8c50)
    .allow_nan_payloads()
    // `00690800`'s translation calls `00690830` plainly, where the typed one calls it by address.
    .translation_calls_plainly(&[0x0069_0830])
    .inputs(&inputs(&[
        &[Input::Of(&[0, 1, 2])],        // 0: the search case
        &P3,                             // 1..3: the start point
        &[Input::Of(&[0, 0x4000_0000])], // 4: the start space
        &P3,                             // 5..7: the goal point
        &[Input::Of(&[0, 0x4000_0000])], // 8: the goal space
        &[Input::Word],                  // 9: first
        &[Input::Word],                  // 10: second
        &[Input::Of(&[0, 1, 2])],        // 11: the door lock disposition
    ]))
    .max_cases(64)
    .setup(|e, case| {
        let this = infos_search_case(e, case);
        let manager = e.mem.alloc(4);
        let mvt = vtable(e);
        e.mem.set_u32(manager, mvt);
        e.mem.set_u32(LOG + 0x400, manager);
        e.register(0x00b0_0a00, |e, _| ret(e.mem.u32(LOG + 0x400)));
        e.register(VT_FN + 0xc, |_, _| ret(0));
        e.register(0x0099_6ae0, |e, a| {
            log(e, 0x6ae0, a[0]);
            ret(0)
        });
        let start_mesh = e.mem.alloc(0x58);
        point_at(e, start_mesh + 0x10, [TWO, ONE, HALF]);
        e.mem.set_u32(start_mesh + 0x1c, case.word(4));
        let goal_mesh = e.mem.alloc(0x58);
        point_at(e, goal_mesh + 0x10, [EIGHT, TEN, TWO]);
        e.mem.set_u32(goal_mesh + 0x1c, case.word(8));
        let start = point(e, [bits(case, 1), bits(case, 2), bits(case, 3)]);
        let goal = point(e, [bits(case, 5), bits(case, 6), bits(case, 7)]);
        vec![
            this,
            0,
            start,
            start_mesh,
            goal,
            goal_mesh,
            case.word(9),
            case.word(10),
            case.word(11),
        ]
    })
    .run()
    .assert_same();
}

/// The `GetNodeConnections` (006b8490) case: 0 no lock data and disposition 0 (the door loop is
/// skipped), 1 the door loop runs with an unopenable door for disposition 0, 2 disposition 2 with a
/// teleporting door through to the other mesh.
fn infos_connections_case(e: &mut Engine, case: &Case) -> (u32, u32, u32) {
    stand_ins(e);
    b22_globals(e);
    b22_array_release(e);
    let this = infos_search_obj(e);
    e.mem.set_u32(this + 0x1ff4, 0x7f7f_ffff);
    // The info's cost value, the clamp, the array add.
    e.register(0x007d_f1f0, |_, _| ret_f(0.5));
    e.register(0x0053_30e0, |e, a| {
        let v = f32::from_bits(e.mem.u32(a[0]));
        let lo = f32::from_bits(a[1]);
        let hi = f32::from_bits(a[2]);
        let r = v.max(lo).min(hi);
        e.mem.set_u32(a[0], r.to_bits());
        ret(0)
    });
    e.register(0x007c_b2e0, |e, a| {
        log(e, 0xb2e0, a[0]);
        let out = a[0];
        if e.mem.u32(out + 4) == 0 {
            let buf = e.mem.alloc(0x40);
            e.mem.set_u32(out + 4, buf);
        }
        let size = e.mem.u32(out + 8);
        e.mem
            .set_u32(e.mem.u32(out + 4) + 4 * size, e.mem.u32(a[1]));
        e.mem.set_u32(out + 8, size + 1);
        ret(0)
    });
    // The info with two adjacency arrays (+0x24 scaled, +0x34 unscaled) of one other mesh each and
    // a door list at +0x44.
    let info = e.mem.alloc(0x58);
    let other = e.mem.alloc(0x58);
    point_at(e, other + 0x10, [TEN, TEN, TEN]);
    let door = e.mem.alloc(0x40);
    for (off, value) in [(0x24u32, other), (0x34, other), (0x44, door)] {
        let data = e.mem.alloc(4);
        e.mem.set_u32(data, value);
        let vt = vtable(e);
        e.mem.set_u32(info + off, vt);
        e.mem.set_u32(info + off + 4, data);
        e.mem.set_u32(info + off + 8, 1);
        e.mem.set_u32(info + off + 0xc, 1);
    }
    let node = e.mem.alloc(0x24);
    e.mem.set_u32(node, TWO); // cost
    e.mem.set_u32(node + 8, info); // data
    e.mem.set_u32(node + 0x1c, 3); // key
    e.mem.set_u32(this + 0x14 + 3 * 4, node); // map bucket 3
    let out = e.mem.alloc(0x10);
    // The door path's stand-ins.
    e.register(0x0050_1e80, |_, _| ret(0));
    e.register(0x0050_2450, |e, a| {
        let can = if e.mem.u32(LOG + 0x300) == 1 { 0 } else { 1 };
        e.mem.set_u8(a[3], 0);
        ret(can)
    });
    e.register(0x0051_8000, |_, _| ret(0));
    e.register(0x0057_b4b0, |_, _| ret(0));
    e.register(0x0056_8e50, |e, a| {
        log(e, 0x8e50, a[0]);
        if e.mem.u32(LOG + 0x300) == 2 {
            let teleport = e.mem.alloc(8);
            e.mem.set_u32(teleport, 0x7000); // the destination reference
            point_at(e, teleport + 4, [ONE, TWO, HALF]);
            ret(teleport)
        } else {
            ret(0)
        }
    });
    e.register(0x005d_43c0, |_, _| ret(0x7100));
    e.register(0x0071_7e50, |_, a| ret(a[0] + 4));
    e.register(0x0068_f320, |_, _| ret(0));
    // The portal of the destination's extra list, with the other mesh's key at +0xc (odd, so the
    // map lookup finds it), and the value the `TES`'s info map answers.
    e.register(0x0042_e2a0, |e, _| {
        if e.mem.u32(LOG + 0x300) == 2 {
            let portal = e.mem.alloc(0x10);
            e.mem.set_u32(portal + 0xc, 1);
            ret(portal)
        } else {
            ret(0)
        }
    });
    e.mem.set_u32(LOG + 0x300, case.word(0));
    // The `TES`'s nav mesh info map: an allocated block whose inner map (`+0x1c`) holds the
    // other mesh at its `+0x10` (found for the portal's odd key).
    let map = e.mem.alloc(0x40);
    e.mem.set_u32(0x011d_ea10 + 0x10, map);
    e.mem.set_u32(map + 0x2c, other);
    if case.word(0) != 0 {
        e.mem.set_u32(this + 0x2078, 0x9000); // lock data
    }
    e.mem
        .set_u32(this + 0x207c, if case.word(0) == 2 { 2 } else { 0 });
    (this, node, out)
}

#[test]
fn infos_get_node_connections() {
    Diff::new(entry!(
        0x006b_8490,
        info_search::get_node_connections(Ptr, Ptr, Ptr) -> bool
    ))
    .common()
    .goes_by_address(&[0x007d_f1f0, 0x0042_e2a0])
    .plain(0x006b_8490)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let (this, node, out) = infos_connections_case(e, case);
        vec![this, node, out]
    })
    .run()
    .assert_same();
}

#[test]
fn infos_info_search_scalar_deleting_dtor() {
    Diff::new(entry!(
        0x006b_83f0,
        info_search::info_search_scalar_deleting_dtor(Ptr, u32) -> Ptr
    ))
    .common()
    .goes_by_address(&[0x0048_3710])
    .plain(0x006b_83f0)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x0050_1e50, |_, _| ret(0));
        e.register(0x0098_2610, |_, _| ret(0));
        e.register(0x0040_1030, |e, a| {
            log(e, 0x1030, a[0]);
            ret(0)
        });
        let this = e.mem.alloc(0x2088);
        e.mem.set_u32(this, case.word(0));
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn infos_astar_scalar_deleting_dtor() {
    Diff::new(entry!(
        0x006b_9150,
        info_search::astar_scalar_deleting_dtor(Ptr, u32) -> Ptr
    ))
    .common()
    .goes_by_address(&[0x0048_3710])
    .plain(0x006b_9150)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x0098_2610, |_, _| ret(0));
        e.register(0x0040_1030, |e, a| {
            log(e, 0x1030, a[0]);
            ret(0)
        });
        let this = e.mem.alloc(0x2088);
        e.mem.set_u32(this, case.word(0));
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn infos_simple_array_scalar_deleting_dtor() {
    Diff::new(entry!(
        0x006b_9630,
        info_search::simple_array_scalar_deleting_dtor(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006b_9630)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        b22_array_release(e);
        e.register(0x0040_1030, |e, a| {
            log(e, 0x1030, a[0]);
            ret(0)
        });
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this, case.word(0));
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn infos_scrap_array_scalar_deleting_dtor() {
    Diff::new(entry!(
        0x006b_9730,
        info_search::scrap_array_scalar_deleting_dtor(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006b_9730)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        b22_array_release(e);
        e.register(0x0040_1030, |e, a| {
            log(e, 0x1030, a[0]);
            ret(0)
        });
        let this = e.mem.alloc(0x14);
        e.mem.set_u32(this, case.word(0));
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

// ---- The max-cost search's batch-22 functions ----

/// A `NavMeshSearchMaxCost` object (0x20ac bytes).
fn mc_search(e: &mut Engine) -> u32 {
    let s = e.mem.alloc(0x20ac);
    let vt = vtable(e);
    e.mem.set_u32(s, vt);
    s
}

#[test]
fn mc_scrap_node_array_ctor() {
    Diff::new(entry!(0x006a_bbb0, max_cost::scrap_node_array_ctor(Ptr) -> Ptr))
        .common()
        .plain(0x006a_bbb0)
        // The typed base constructor (`006abf60`) clears the three words itself, where the
        // translation calls `009a3d00` for them (twice with 0, 0).
        .ignore_calls(&[0x009a_3d00])
        .inputs(&[Input::Of(&[0, 0xdead_beef])])
        .setup(|e, case| {
            stand_ins(e);
            b22_scrap_heap(e);
            let this = e.mem.alloc(0x14);
            e.mem.set_u32(this, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn mc_scrap_link_array_ctor() {
    Diff::new(entry!(0x006a_bd40, max_cost::scrap_link_array_ctor(Ptr) -> Ptr))
        .common()
        .plain(0x006a_bd40)
        .inputs(&[Input::Of(&[0, 0xdead_beef])])
        .setup(|e, case| {
            stand_ins(e);
            b22_scrap_heap(e);
            let this = e.mem.alloc(0x14);
            e.mem.set_u32(this, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn mc_scrap_node_array_allocate() {
    Diff::new(entry!(
        0x006a_bcb0,
        max_cost::scrap_node_array_allocate(Ptr, u32) -> u32
    ))
    .common()
    .plain(0x006a_bcb0)
    .inputs(&[Input::Of(&[0, 1, 3, 0x100])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x00aa_54a0, |e, a| {
            log(e, 0x54a0, a[1]);
            log(e, 0x54a1, a[2]);
            ret(e.mem.alloc(a[1].max(4)))
        });
        let this = e.mem.alloc(0x14);
        e.mem.set_u32(this + 0x10, 0x5000);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn mc_scrap_node_array_reallocate() {
    Diff::new(entry!(
        0x006a_bce0,
        max_cost::scrap_node_array_reallocate(Ptr, u32, u32) -> u32
    ))
    .common()
    .plain(0x006a_bce0)
    .inputs(&[Input::Of(&[0, 1, 3, 0x100])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x00aa_54a0, |e, a| {
            log(e, 0x54a0, a[1]);
            ret(e.mem.alloc(a[1].max(4)))
        });
        e.register(0x0040_1460, |e, a| {
            log(e, 0x1460, a[0]);
            log(e, 0x1461, a[1]);
            log(e, 0x1462, a[2]);
            ret(0)
        });
        e.register(0x00aa_5610, |e, a| {
            log(e, 0x5610, a[1]);
            ret(0)
        });
        let this = e.mem.alloc(0x14);
        e.mem.set_u32(this + 0x10, 0x5000);
        e.mem.set_u32(this + 8, 2); // size: two nodes copied
        let old = e.mem.alloc(0x28);
        vec![this, old, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn mc_simple_node_array_scalar_dtor() {
    Diff::new(entry!(
        0x006a_bea0,
        max_cost::simple_node_array_scalar_dtor(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006a_bea0)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x0084_54f0, |e, a| {
            log(e, 0x54f0, a[0]);
            log(e, 0x54f1, a[1]);
            ret(0)
        });
        e.register(0x0040_1030, |e, a| {
            log(e, 0x1030, a[0]);
            ret(0)
        });
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this, case.word(0));
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn mc_simple_link_array_scalar_dtor() {
    Diff::new(entry!(
        0x006a_bed0,
        max_cost::simple_link_array_scalar_dtor(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006a_bed0)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x006a_bdc0, |e, a| {
            log(e, 0xbdc0, a[0]);
            ret(0)
        });
        e.register(0x0040_1030, |e, a| {
            log(e, 0x1030, a[0]);
            ret(0)
        });
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this, case.word(0));
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn mc_scrap_node_array_scalar_dtor() {
    Diff::new(entry!(
        0x006a_bf00,
        max_cost::scrap_node_array_scalar_dtor(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006a_bf00)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x0084_54f0, |e, a| {
            log(e, 0x54f0, a[0]);
            log(e, 0x54f1, a[1]);
            ret(0)
        });
        e.register(0x0040_1030, |e, a| {
            log(e, 0x1030, a[0]);
            ret(0)
        });
        let this = e.mem.alloc(0x14);
        e.mem.set_u32(this, case.word(0));
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn mc_scrap_link_array_scalar_dtor() {
    Diff::new(entry!(
        0x006a_bf30,
        max_cost::scrap_link_array_scalar_dtor(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006a_bf30)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x006a_bde0, |e, a| {
            log(e, 0xbde0, a[0]);
            ret(0)
        });
        e.register(0x0040_1030, |e, a| {
            log(e, 0x1030, a[0]);
            ret(0)
        });
        let this = e.mem.alloc(0x14);
        e.mem.set_u32(this, case.word(0));
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

/// `BuildNodePath` (006ab4a0): 0 a goal location that is valid (no resolve), 1 one that resolves
/// to a mesh and triangle; the search's answer swept by the same word's low bit.
fn mc_build_node_path_case(e: &mut Engine, case: &Case) -> (u32, u32, u32, u32, u32, u32) {
    let w = world(e);
    b22_globals(e);
    b22_array_release(e);
    e.register(0x0042_fb00, |e, a| {
        e.mem.set_u32(a[0], 0);
        ret(a[0])
    });
    e.register(0x0042_fa40, |_, _| ret(0));
    e.register(0x006a_7c40, |e, a| {
        log(e, 0x7c40, a[0]);
        ret(0)
    });
    e.register(0x006d_d6f0, |_, _| ret(1));
    e.register(0x006a_7c90, |e, a| {
        log(e, 0x7c90, a[0]);
        log(e, 0x7c91, a[1]);
        log(e, 0x7c92, a[2]);
        log(e, 0x7c93, a[3]);
        ret(0)
    });
    e.mem.set_u32(LOG + 0x500, case.word(0));
    e.register(0x006a_7d60, |e, a| {
        log(e, 0x7d60, a[0]);
        ret(e.mem.u32(LOG + 0x500) & 1)
    });
    let this = mc_search(e);
    let request = e.mem.alloc(0x80);
    // The start node data: mesh, triangle, center.
    let start = e.mem.alloc(0x14);
    e.mem.set_u32(start, w.mesh);
    e.mem.set_u16(start + 4, 1);
    point_at(e, start + 8, [ONE, TWO, HALF]);
    // The goal location on the world's location shape.
    let goal = e.mem.alloc(0x28);
    e.mem.set_u32(goal, 0x0102_583c);
    point_at(e, goal + 4, [ONE, ONE, ONE]);
    e.mem.set_u32(goal + 0x10, w.info);
    e.mem.set_u32(goal + 0x1c, 0x0400_0000);
    e.mem.set_u32(goal + 0x20, 0x0000_0123);
    e.mem.set_u16(goal + 0x24, 1);
    e.mem
        .set_u8(goal + 0x26, if case.word(0) == 0 { 2 } else { 0 });
    let nodes = e.mem.alloc(0x10);
    let links = e.mem.alloc(0x10);
    (this, request, start, goal, nodes, links)
}

#[test]
fn mc_build_node_path() {
    Diff::new(entry!(
        0x006a_b4a0,
        max_cost::build_node_path(Ptr, u32, Ptr, u32, u32, u32) -> bool
    ))
    .common()
    .goes_by_address(&[0x0042_fb00, 0x0042_fa40])
    .plain(0x006a_b4a0)
    // `GetCenter`'s translation calls `GetTriangle`/`GetVertex` plainly, where the typed one
    // calls them by address; in this chain they are only reached through `GetCenter`.
    .ignore_calls(&[0x0055_82f0, 0x0055_82d0, 0x0055_8dd0])
    // The navmesh holder's locals (`navmesh::hold` reserves 4 bytes where its translation
    // reserves 8).
    .local_at(0x0046_4ff0, 0, 4)
    .local_at(0x0042_f4c0, 1, 4)
    .local_at(0x0042_fa40, 0, 4)
    .local_at(0x0042_fdc0, 1, 4)
    .local_at(0x0042_fd70, 0, 4)
    .local_at(0x0042_fda0, 0, 4)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let (this, request, start, goal, nodes, links) = mc_build_node_path_case(e, case);
        vec![this, request, start, goal, nodes, links]
    })
    .run()
    .assert_same();
}

/// The point search (006ab670): 0 a goal node given, 1 a null goal (triangle 0xffff); the search's
/// answer swept by word 1.
fn mc_search_point_case(e: &mut Engine, case: &Case) -> (u32, u32, u32, u32, u32, u32, u32) {
    let w = world(e);
    b22_globals(e);
    b22_array_release(e);
    b22_scrap_heap(e);
    e.register(0x006a_7c90, |e, a| {
        log(e, 0x7c90, a[0]);
        ret(0)
    });
    e.mem.set_u32(LOG + 0x500, case.word(1));
    e.register(0x006a_7d60, |e, a| {
        log(e, 0x7d60, a[0]);
        ret(u32::from(e.mem.u32(LOG + 0x500) != 0))
    });
    e.register(0x006a_bde0, |_, _| ret(0));
    e.register(0x009a_3d00, |_, _| ret(0));
    let this = mc_search(e);
    let out = e.mem.alloc(0xc);
    let start = e.mem.alloc(0x14);
    e.mem.set_u32(start, w.mesh);
    e.mem.set_u16(start + 4, 2);
    point_at(e, start + 8, [ONE, TWO, HALF]);
    let point = point(e, [TEN, EIGHT, TWO]);
    let goal = e.mem.alloc(8);
    if case.word(0) == 0 {
        e.mem.set_u32(goal, w.other);
        e.mem.set_u16(goal + 4, 0);
        point_at(e, goal + 8, [TEN, TEN, TEN]);
    } else {
        e.mem.set_u16(goal + 4, 0xffff);
    }
    // The best node for the not-found branch.
    let best = e.mem.alloc(0x20);
    point_at(e, best + 8, [HALF, ONE, TWO]);
    e.mem.set_u32(this + 0x2048, best);
    (this, out, 0, start, point, goal, case.f32(2).to_bits())
}

#[test]
fn mc_search_point() {
    Diff::new(entry!(
        0x006a_b670,
        max_cost::search_point(Ptr, Ptr, u32, Ptr, Ptr, Ptr, f32) -> Ptr
    ))
    .common()
    .goes_by_address(&[0x0042_fb00, 0x0042_fa40])
    .plain(0x006a_b670)
    .allow_nan_payloads()
    // The local scrap node array's base constructor clears its words where the translation calls
    // `009a3d00` for them.
    .ignore_calls(&[0x009a_3d00])
    // `GetCenter`'s translation calls `GetTriangle`/`GetVertex` plainly, where the typed one
    // calls them by address; in this chain they are only reached through `GetCenter`.
    .ignore_calls(&[0x0055_82f0, 0x0055_82d0, 0x0055_8dd0])
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1]), Input::F32])
    .setup(|e, case| {
        let (this, out, unused, start, point, goal, max_dist) = mc_search_point_case(e, case);
        vec![this, out, unused, start, point, goal, max_dist]
    })
    .run()
    .assert_same();
}

/// `GetNodeConnections` (006ab8e0): the node on triangle 1 of the world's mesh; 0 the node-for-key
/// makes a new node, 1 it answers 2 (skipped).
fn mc_get_node_connections_case(e: &mut Engine, case: &Case) -> (u32, u32, u32) {
    let w = world(e);
    b22_globals(e);
    let this = mc_search(e);
    let request = e.mem.alloc(0x80);
    e.mem.set_u32(this + 0x2058, request);
    let node = e.mem.alloc(0x28);
    e.mem.set_u32(node, TWO); // cost
    e.mem.set_u32(node + 8, w.mesh);
    e.mem.set_u16(node + 0xc, 1);
    point_at(e, node + 0x10, [ONE, TWO, HALF]);
    let connections = e.mem.alloc(0x10);
    e.register(0x0073_cb80, |_, _| ret(0));
    e.register(0x0069_9af0, |_, _| ret(0x8000));
    // `006c9900` is typed (`search::at_5c`: the request's part at +0x5c), so no double: the actor
    // is the address `request + 0x5c`.
    e.register(0x0050_1d20, |_, _| ret(0));
    e.register(0x0050_2450, |_, _| ret(1));
    e.register(0x0050_1e50, |_, _| ret(0));
    e.register(0x0051_8000, |_, _| ret(0));
    e.mem.set_u32(LOG + 0x600, case.word(0));
    e.register(0x006a_7e00, |e, a| {
        log(e, 0x7e00, a[0]);
        log(e, 0x7e01, a[1]);
        log(e, 0x7e02, a[2]);
        let made = e.mem.alloc(0x28);
        e.mem.set_u32(a[3], made);
        ret(if e.mem.u32(LOG + 0x600) == 0 { 0 } else { 2 })
    });
    e.register(0x006a_6ef0, |e, a| {
        log(e, 0x6ef0, a[0]);
        log(e, 0x6ef1, a[1]);
        ret(0)
    });
    e.register(0x007c_b2e0, |e, a| {
        log(e, 0xb2e0, a[0]);
        ret(0)
    });
    (this, node, connections)
}

#[test]
fn mc_get_node_connections() {
    Diff::new(entry!(
        0x006a_b8e0,
        max_cost::get_node_connections(Ptr, Ptr, Ptr) -> bool
    ))
    .common()
    .goes_by_address(&[0x0048_39c0])
    .plain(0x006a_b8e0)
    .allow_nan_payloads()
    // `GetMatchingEdge_ov3`'s and `GetEdgeExtraInfo`'s translations call the link helpers plainly,
    // and `GetCenter`'s `GetTriangle`/`GetVertex`; the typed ones call them by address. In this
    // chain (the max distance 0 stops before the triangle record) they are only reached inside
    // those.
    .ignore_calls(&[
        0x0068_f200,
        0x0068_f1d0,
        0x0068_f2c0,
        0x0068_efb0,
        0x0055_82f0,
        0x0055_82d0,
        0x0055_8dd0,
    ])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let (this, node, connections) = mc_get_node_connections_case(e, case);
        vec![this, node, connections]
    })
    .run()
    .assert_same();
}

// ---- The cover request's batch-22 functions ----

/// A `PathingCoverLocation` (0x54 bytes).
fn cov_location(e: &mut Engine) -> u32 {
    e.mem.alloc(0x54)
}

#[test]
fn cov_request_new() {
    Diff::new(entry!(
        0x006e_4080,
        cover_request::cover_request_new(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .plain(0x006e_4080)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        stand_ins(e);
        b22_globals(e);
        e.register(0x006e_2420, |e, a| {
            log(e, 0x2420, a[0]);
            ret(0)
        });
        let this = cover_request(e);
        if case.word(0) == 1 {
            e.mem.write(this, &[0xcd; 0xec]);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn cov_copy_to() {
    Diff::new(entry!(
        0x006e_4220,
        cover_request::cover_copy_to(Ptr<_>, Ptr)
    ))
    .common()
    .plain(0x006e_4220)
    .allow_nan_payloads()
    .inputs(&[
        Input::F32,
        Input::F32,
        Input::Word,
        Input::Of(&[0, 1, 0x80]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        b22_globals(e);
        e.register(0x006e_2750, |e, a| {
            log(e, 0x2750, a[0]);
            log(e, 0x2751, a[1]);
            ret(0)
        });
        e.register(0x006d_ad40, |e, a| {
            log(e, 0xad40, a[0]);
            log(e, 0xad41, a[1]);
            ret(0)
        });
        e.register(0x0050_76c0, |e, a| {
            log(e, 0x76c0, a[0]);
            log(e, 0x76c1, a[1]);
            ret(0)
        });
        e.register(0x0040_30d0, |e, a| {
            log(e, 0x30d0, a[0]);
            log(e, 0x30d1, a[1]);
            ret(0)
        });
        let this = cover_request(e);
        e.mem.set_u32(this + 0xbc, case.words()[0]);
        e.mem.set_u32(this + 0xc0, case.words()[1]);
        e.mem.set_u32(this + 0xc4, 0x4120_0000);
        e.mem.set_u32(this + 0xc8, case.word(2));
        e.mem.set_u8(this + 0xcd, case.word(3) as u8);
        e.mem.set_u8(this + 0xce, 1);
        e.mem.set_u8(this + 0xcf, 0);
        e.mem.set_u8(this + 0xd0, 1);
        e.mem.set_u8(this + 0xd1, 0);
        point_at(e, this + 0xb0, [ONE, TWO, HALF]);
        point_at(e, this + 0xd4, [TEN, EIGHT, FOUR]);
        let other = cover_request(e);
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn cov_location_assign() {
    Diff::new(entry!(
        0x006e_4430,
        cover_request::cover_location_assign(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .common()
    .plain(0x006e_4430)
    .inputs(&[Input::Word, Input::Of(&[0, 1])])
    .setup(|e, case| {
        stand_ins(e);
        let this = cov_location(e);
        let other = cov_location(e);
        e.mem.write(other, &[case.word(1) as u8; 0x54]);
        e.mem.set_u32(other + 0x28, case.word(0));
        e.mem.set_u8(other + 0x4c, 2);
        e.mem.set_u8(other + 0x52, 7);
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn cov_location_set_heights() {
    Diff::new(entry!(
        0x006e_4500,
        cover_request::cover_location_set_heights(Ptr<_>, u16, u16, u16, u8, u8, u8)
    ))
    .common()
    .plain(0x006e_4500)
    .inputs(&[
        Input::Of(&[0, 1, 2, 0x123, 0xffff]),
        Input::Of(&[0, 1, 2, 0x123]),
        Input::Of(&[0, 1, 2, 0x123]),
        Input::Of(&[0, 1, 0x80]),
        Input::Of(&[0, 1, 0x80]),
        Input::Of(&[0, 1, 3]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        let this = cov_location(e);
        e.mem.write(this, &[0xa5; 0x54]);
        vec![
            this,
            case.word(0),
            case.word(1),
            case.word(2),
            case.word(3),
            case.word(4),
            case.word(5),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn cov_key() {
    Diff::new(entry!(0x006e_4630, cover_request::cover_key(u32, u16, u8) -> u32))
        .common()
        .plain(0x006e_4630)
        .inputs(&[
            Input::Word,
            Input::Of(&[0, 1, 0xffff]),
            Input::Of(&[0, 1, 3, 0xff]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            vec![case.word(0), case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

/// The cover-location key (006e4570): the location on the world's info, triangle 1 (the mesh key
/// read from the mesh), edge 3.
fn cov_key_case(e: &mut Engine) -> u32 {
    let w = world(e);
    b22_globals(e);
    e.register(0x0042_fb00, |e, a| {
        e.mem.set_u32(a[0], 0);
        ret(a[0])
    });
    e.register(0x0042_fa40, |_, _| ret(0));
    let this = cov_location(e);
    e.mem.set_u32(this, 0x0102_583c);
    point_at(e, this + 4, [ONE, TWO, HALF]);
    e.mem.set_u32(this + 0x10, w.info);
    e.mem.set_u32(this + 0x1c, 0x0400_0000);
    e.mem.set_u32(this + 0x20, 0x0000_0123);
    e.mem.set_u16(this + 0x24, 1);
    e.mem.set_u8(this + 0x26, 2);
    e.mem.set_u8(this + 0x51, 3);
    this
}

#[test]
fn cov_location_key() {
    Diff::new(entry!(
        0x006e_4570,
        cover_request::cover_location_key(Ptr<_>) -> u32
    ))
    .common()
    .goes_by_address(&[0x0042_fb00, 0x0042_fa40])
    .plain(0x006e_4570)
    // The navmesh holder's locals (`navmesh::hold` reserves 4 bytes where its translation
    // reserves 8).
    .local_at(0x0046_4ff0, 0, 4)
    .local_at(0x0042_f4c0, 1, 4)
    .local_at(0x0042_fa40, 0, 4)
    .local_at(0x0042_fdc0, 1, 4)
    .local_at(0x0042_fd70, 0, 4)
    .local_at(0x0042_fda0, 0, 4)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _case| vec![cov_key_case(e)])
    .run()
    .assert_same();
}

/// The cover owner tests (006e4650, 006e4740): 0 no navmesh, 1 a cover object with the owner, 2 a
/// cover object whose owner differs, 3 the map finds no cover object (even triangle).
fn cov_owner_case(e: &mut Engine, case: &Case) -> (u32, u32) {
    let w = world(e);
    b22_globals(e);
    e.register(0x0042_fb00, |e, a| {
        e.mem.set_u32(a[0], 0);
        ret(a[0])
    });
    e.register(0x0042_fa40, |_, _| ret(0));
    e.register(0x0045_cec0, |e, a| {
        log(e, 0xcec0, a[0]);
        ret(0)
    });
    e.register(0x0063_3c90, |e, a| {
        log(e, 0x3c90, a[0]);
        ret(0)
    });
    let this = cov_location(e);
    e.mem.set_u32(this, 0x0102_583c);
    point_at(e, this + 4, [ONE, TWO, HALF]);
    if case.word(0) != 0 {
        e.mem.set_u32(this + 0x10, w.info);
        e.mem.set_u32(this + 0x1c, 0x0400_0000);
        e.mem.set_u32(this + 0x20, 0x0000_0123);
        e.mem
            .set_u16(this + 0x24, if case.word(0) == 3 { 2 } else { 1 });
        e.mem.set_u8(this + 0x26, 2);
    }
    // The mesh's obstacle map (+0xe0): the map lookup (`0069afb0`) answers the cover object at
    // its `+0x10` for an odd triangle key, none for an even one.
    let map = e.mem.alloc(0x20);
    let object = e.mem.alloc(0x80);
    e.mem.set_u32(
        object + 0x70,
        if case.word(0) == 1 { 0xabcd } else { 0x1234 },
    );
    e.mem.set_u32(map + 0x10, object);
    e.mem.set_u32(w.mesh + 0xe0, map);
    e.mem.set_u32(LOG + 0x700, object);
    e.register(0x0069_afb0, |e, a| {
        log(e, 0xafb0, a[1]);
        if a[1] & 1 != 0 {
            e.mem.set_u32(a[2], e.mem.u32(LOG + 0x700));
            ret(1)
        } else {
            ret(0)
        }
    });
    (this, 0xabcd)
}

#[test]
fn cov_owner_is() {
    Diff::new(entry!(
        0x006e_4650,
        cover_request::cover_owner_is(Ptr<_>, u32) -> bool
    ))
    .common()
    .goes_by_address(&[0x0042_fb00, 0x0042_fa40, 0x0045_cec0])
    .plain(0x006e_4650)
    // The navmesh holder's locals (`navmesh::hold` reserves 4 bytes where its translation
    // reserves 8).
    .local_at(0x0046_4ff0, 0, 4)
    .local_at(0x0042_f4c0, 1, 4)
    .local_at(0x0042_fa40, 0, 4)
    .local_at(0x0042_fdc0, 1, 4)
    .local_at(0x0042_fd70, 0, 4)
    .local_at(0x0042_fda0, 0, 4)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        let (this, owner) = cov_owner_case(e, case);
        vec![this, if case.word(1) == 0 { owner } else { owner + 1 }]
    })
    .run()
    .assert_same();
}

#[test]
fn cov_owner_word() {
    Diff::new(entry!(
        0x006e_4740,
        cover_request::cover_owner_word(Ptr<_>) -> u32
    ))
    .common()
    .goes_by_address(&[0x0042_fb00, 0x0042_fa40, 0x0045_cec0])
    .plain(0x006e_4740)
    // The navmesh holder's locals (`navmesh::hold` reserves 4 bytes where its translation
    // reserves 8).
    .local_at(0x0046_4ff0, 0, 4)
    .local_at(0x0042_f4c0, 1, 4)
    .local_at(0x0042_fa40, 0, 4)
    .local_at(0x0042_fdc0, 1, 4)
    .local_at(0x0042_fd70, 0, 4)
    .local_at(0x0042_fda0, 0, 4)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let (this, _) = cov_owner_case(e, case);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn cov_height_is_2() {
    Diff::new(entry!(
        0x006e_4820,
        cover_request::cover_height_is_2(Ptr<_>) -> bool
    ))
    .common()
    .plain(0x006e_4820)
    .inputs(&[Input::Of(&[0, 1, 2, 0xff])])
    .setup(|e, case| {
        stand_ins(e);
        let this = cov_location(e);
        e.mem.set_u8(this + 0x4c, case.word(0) as u8);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn cov_right_vertex_farther() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006e_4840,
            cover_request::right_vertex_farther(Ptr<_>, u32) -> bool
        ))
        .common()
        .by(base)
        .plain(0x006e_4840)
        .allow_nan_payloads()
        .inputs(&inputs(&[&P3, &P3]))
        .max_cases(64)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            stand_ins(e);
            let this = cov_location(e);
            point_at(
                e,
                this + 0x28,
                [bits(case, 0), bits(case, 1), bits(case, 2)],
            );
            point_at(
                e,
                this + 0x34,
                [bits(case, 3), bits(case, 4), bits(case, 5)],
            );
            let point = point(e, [TEN, TWO, ONE]);
            vec![this, point]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn cov_location_save() {
    Diff::new(entry!(
        0x006e_48a0,
        cover_request::cover_location_save(Ptr<_>, u32)
    ))
    .common()
    .plain(0x006e_48a0)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x006d_ef40, |e, a| {
            log(e, 0xef40, a[0]);
            log(e, 0xef41, a[1]);
            ret(0)
        });
        e.register(0x0086_5e50, |e, a| {
            log(e, 0x5e50, a[0]);
            log(e, 0x5e51, a[1]);
            log(e, 0x5e52, a[2]);
            log(e, 0x5e53, a[3]);
            ret(0)
        });
        let this = cov_location(e);
        if case.word(0) == 1 {
            e.mem.write(this, &[0xcd; 0x54]);
        }
        let buffer = e.mem.alloc(0x80);
        vec![this, buffer]
    })
    .run()
    .assert_same();
}

#[test]
fn cov_location_load() {
    Diff::new(entry!(
        0x006e_4980,
        cover_request::cover_location_load(Ptr<_>, u32)
    ))
    .common()
    .plain(0x006e_4980)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x006d_f010, |e, a| {
            log(e, 0xf010, a[0]);
            log(e, 0xf011, a[1]);
            ret(0)
        });
        e.register(0x0086_4980, |e, a| {
            log(e, 0x4980, a[0]);
            log(e, 0x4981, a[1]);
            log(e, 0x4982, a[2]);
            ret(0)
        });
        let this = cov_location(e);
        if case.word(0) == 1 {
            e.mem.write(this, &[0xcd; 0x54]);
        }
        let buffer = e.mem.alloc(0x80);
        vec![this, buffer]
    })
    .run()
    .assert_same();
}

// ---- Batch 23: the pathing locations and the obstacle task ----

/// The batch-23 tests' case block (a page past the log's).
const CASE_BLK: u32 = 0x0300_4000;

/// The location functions' callees outside the named families, stood in (each logs its words);
/// `stand_ins`' registrations are assumed. The case block drives the answers: the words at
/// `CASE_BLK + 4 * n`.
fn loc_stubs(e: &mut Engine) {
    e.map(CASE_BLK, 0x1000);
    // The worldspace's key for a coord, and its cell for a coord.
    e.register(0x0058_7440, |e, a| {
        log(e, 0x7440, a[0]);
        ret(e.mem.u32(CASE_BLK))
    });
    e.register(0x0058_7550, |e, a| {
        log(e, 0x7550, a[0]);
        ret(e.mem.u32(CASE_BLK + 4))
    });
    // The reference's cell and worldspace.
    e.register(0x008d_6f30, |e, a| {
        log(e, 0x8d6f30, a[0]);
        ret(e.mem.u32(CASE_BLK + 8))
    });
    e.register(0x0057_5d70, |e, a| {
        log(e, 0x575d70, a[0]);
        ret(e.mem.u32(CASE_BLK + 0xc))
    });
    // The `TES` singleton's interior cell and worldspace.
    e.register(0x005f_36f0, |e, a| {
        log(e, 0x5f36f0, a[0]);
        ret(e.mem.u32(CASE_BLK + 0x10))
    });
    e.register(0x004f_d3e0, |e, a| {
        log(e, 0x4fd3e0, a[0]);
        ret(e.mem.u32(CASE_BLK + 0x14))
    });
    // `BGSWorldLocation::GetCellOrWorld(&cell, &worldspace)`.
    e.register(0x0052_7990, |e, a| {
        log(e, 0x527990, a[0]);
        e.mem.set_u32(a[1], e.mem.u32(CASE_BLK + 0x18));
        e.mem.set_u32(a[2], e.mem.u32(CASE_BLK + 0x1c));
        ret(0)
    });
    // A navmesh info's disabled flag and bounds pointer.
    e.register(0x0068_f320, |e, a| {
        log(e, 0x68f320, a[0]);
        ret(e.mem.u32(a[0] + 8) & 0x10)
    });
    e.register(0x0062_86d0, |e, a| {
        log(e, 0x6286d0, a[0]);
        ret(e.mem.u32(a[0] + 0x58))
    });
    // The bounds' tests: whether they contain the position, and the offset to it.
    e.register(0x0069_bea0, |e, a| {
        log(e, 0x69bea0, a[0]);
        log(e, 0x69bea0 + 1, a[1]);
        ret(e.mem.u32(CASE_BLK + 0x20))
    });
    e.register(0x0069_c070, |e, a| {
        log(e, 0x69c070, a[0]);
        for i in 0..3u32 {
            e.mem
                .set_u32(a[1] + 4 * i, e.mem.u32(CASE_BLK + 0x24 + 4 * i));
        }
        ret(0)
    });
    // The cell test the resolving functions ask for.
    e.register(0x0045_0ff0, |e, a| {
        log(e, 0x450ff0, a[0]);
        ret(e.mem.u32(CASE_BLK + 0x30))
    });
    // The `NiPointer` mesh test.
    e.register(0x0045_8b50, |e, a| {
        log(e, 0x458b50, a[0]);
        ret(u32::from(e.mem.u32(a[0]) != 0))
    });
    // The reference count add and release, as `smoother_stubs` sets them: the real release calls
    // the object's destructor slot when the count reaches zero.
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
    // The candidate-list test: an empty list rules the connectivity check out.
    e.register(0x0076_b610, |e, a| {
        log(e, 0x76b610, a[0]);
        ret(u32::from(e.mem.u32(a[0] + 8) == 0))
    });
    // `ArrayFind(array, &value, start, compare)`: the index of `value`, `u32::MAX` when absent.
    e.register(0x0071_9b20, |e, a| {
        let value = e.mem.u32(a[1]);
        log(e, 0x719b20, a[0]);
        log(e, 0x719b20 + 1, value);
        let buffer = e.mem.u32(a[0] + 4);
        let count = e.mem.u32(a[0] + 8);
        let start = a[2] as usize;
        let mut i = start;
        while i < count as usize {
            if e.mem.u32(buffer + 4 * i as u32) == value {
                return ret(i as u32);
            }
            i += 1;
        }
        ret(u32::MAX)
    });
    // `ArrayAdd(array, &value)`: appends, growing the buffer when full.
    e.register(0x007c_b2e0, |e, a| {
        let value = e.mem.u32(a[1]);
        log(e, 0x7cb2e0, a[0]);
        log(e, 0x7cb2e0 + 1, value);
        let array = a[0];
        let size = e.mem.u32(array + 8);
        let buffer = e.mem.u32(array + 4);
        let capacity = e.mem.u32(array + 0xc);
        let (buffer, capacity) = if buffer != 0 && size < capacity {
            (buffer, capacity)
        } else {
            let new_capacity = if capacity == 0 { 4 } else { capacity * 2 };
            let new_buffer = e.mem.alloc(new_capacity * 4);
            if buffer != 0 {
                for i in 0..size {
                    e.mem.set_u32(new_buffer + 4 * i, e.mem.u32(buffer + 4 * i));
                }
            }
            (new_buffer, new_capacity)
        };
        e.mem.set_u32(buffer + 4 * size, value);
        e.mem.set_u32(array + 4, buffer);
        e.mem.set_u32(array + 0xc, capacity);
        e.mem.set_u32(array + 8, size + 1);
        ret(0)
    });
    // `006e5330` (`covered_move::uint_array_copy_to`) is a pathing family member, so it runs for
    // real on both sides; its `006f2290` set-size call is stood in (the real one's allocation is
    // a virtual call): grow the buffer when needed, then set the size.
    e.register(0x006f_2290, |e, a| {
        log(e, 0xf2290, a[0]);
        log(e, 0xf2290 + 1, a[1]);
        let size = a[1];
        let data = e.mem.u32(a[0] + 4);
        let capacity = e.mem.u32(a[0] + 0xc);
        if data == 0 || size > capacity {
            let capacity = size.max(4);
            let new_data = e.mem.alloc(capacity * 4);
            for i in 0..e.mem.u32(a[0] + 8).min(size) {
                e.mem.set_u32(new_data + 4 * i, e.mem.u32(data + 4 * i));
            }
            e.mem.set_u32(a[0] + 4, new_data);
            e.mem.set_u32(a[0] + 0xc, capacity);
        }
        e.mem.set_u32(a[0] + 8, size);
        ret(0)
    });
    // Remove `count` items at `index`: the tail shifts down by `count`.
    e.register(0x009a_4320, |e, a| {
        log(e, 0x9a4320, a[0]);
        log(e, 0x9a4320 + 1, a[1]);
        log(e, 0x9a4320 + 2, a[2]);
        let array = a[0];
        let size = e.mem.u32(array + 8);
        let buffer = e.mem.u32(array + 4);
        let count = a[2];
        if a[1] < size {
            let mut k = a[1];
            while k + count < size {
                e.mem
                    .set_u32(buffer + 4 * k, e.mem.u32(buffer + 4 * (k + count)));
                k += 1;
            }
            e.mem.set_u32(array + 8, size - count);
        }
        ret(0)
    });
    // Empty an array.
    e.register(0x0084_54f0, |e, a| {
        log(e, 0x8454f0, a[0]);
        log(e, 0x8454f0 + 1, a[1]);
        if a[1] != 0 {
            e.mem.set_u32(a[0] + 4, 0);
            e.mem.set_u32(a[0] + 0xc, 0);
        }
        e.mem.set_u32(a[0] + 8, 0);
        ret(0)
    });
    // The plain array's constructor and destructor.
    e.register(0x005e_0510, |e, a| {
        log(e, 0x5e0510, a[0]);
        e.mem.set_u32(a[0] + 4, 0);
        e.mem.set_u32(a[0] + 8, 0);
        e.mem.set_u32(a[0] + 0xc, 0);
        ret(0)
    });
    e.register(0x005e_0540, |e, a| {
        log(e, 0x5e0540, a[0]);
        ret(0)
    });
    // The scrap-heap array's destructor.
    e.register(0x006c_f340, |e, a| {
        log(e, 0x6cf340, a[0]);
        ret(0)
    });
    // The memory manager and the thread's scrap heap.
    e.register(0x0040_1020, |_, _| ret(CASE_BLK + 0xf0));
    e.register(0x00aa_42e0, |e, a| {
        log(e, 0xaa42e0, a[0]);
        ret(CASE_BLK + 0xf4)
    });
    // The ground height query: `ST0`.
    e.register(0x0045_cbc0, |e, a| {
        log(e, 0x45cbc0, a[1]);
        ret_f(f64::from_bits(e.mem.u64(CASE_BLK + 0x40)))
    });
    // `point * scale` into `out`.
    e.register(0x0045_bb20, |e, a| {
        log(e, 0x45bb20, a[0]);
        let scale = f32::from_bits(a[2]);
        for i in 0..3u32 {
            let v = e.mem.f32(a[0] + 4 * i) * scale;
            e.mem.set_f32(a[1] + 4 * i, v);
        }
        ret(a[1])
    });
    // `FindInterectingEdge2(out, triangle, -1, centre, position)`: the edge record the case sets.
    e.register(0x0069_8160, |e, a| {
        log(e, 0x698160, a[0]);
        e.mem.set_u32(a[1], e.mem.u32(CASE_BLK + 0x48));
        if e.mem.u32(a[1]) != 0 {
            point_at(
                e,
                a[1] + 8,
                [
                    e.mem.u32(CASE_BLK + 0x4c),
                    e.mem.u32(CASE_BLK + 0x50),
                    e.mem.u32(CASE_BLK + 0x54),
                ],
            );
        }
        ret(0)
    });
    // `sprintf_s`: logged, writes nothing.
    e.register(0x0040_6d00, |e, a| {
        log(e, 0x406d00, a[0]);
        log(e, 0x406d00 + 1, a[1]);
        log(e, 0x406d00 + 2, a[2]);
        ret(0)
    });
    // The line-of-sight check.
    e.register(0x006d_7490, |e, a| {
        log(e, 0x6d7490, a[0]);
        log(e, 0x6d7490 + 1, a[1]);
        ret(e.mem.u32(CASE_BLK + 0x58))
    });
    // The location's position into `out`.
    e.register(0x005c_3420, |e, a| {
        log(e, 0x5c3420, a[0]);
        for i in 0..3u32 {
            let w = e.mem.u32(a[0] + 4 + 4 * i);
            e.mem.set_u32(a[1] + 4 * i, w);
        }
        ret(a[1])
    });
    // Save and load: the save buffer appends into the case block's image, the load reads it back.
    e.register(0x0086_5e50, |e, a| {
        log(e, 0x865e50, a[0]);
        log(e, 0x865e50 + 1, a[1]);
        log(e, 0x865e50 + 2, a[2]);
        let used = e.mem.u32(CASE_BLK + 0x60);
        let bytes = e.mem.bytes(a[1], a[2]);
        e.mem.write(CASE_BLK + 0x100 + used, &bytes);
        e.mem.set_u32(CASE_BLK + 0x60, used + a[2]);
        ret(0)
    });
    e.register(0x0086_5db0, |e, a| {
        log(e, 0x865db0, a[0]);
        log(e, 0x865db0 + 1, a[1]);
        ret(0)
    });
    e.register(0x0086_5df0, |e, a| {
        log(e, 0x865df0, a[0]);
        log(e, 0x865df0 + 1, a[1]);
        ret(0)
    });
    e.register(0x0086_4980, |e, a| {
        log(e, 0x864980, a[0]);
        log(e, 0x864980 + 1, a[1]);
        log(e, 0x864980 + 2, a[2]);
        let used = e.mem.u32(CASE_BLK + 0x64);
        let bytes = e.mem.bytes(CASE_BLK + 0x100 + used, a[2]);
        e.mem.write(a[1], &bytes);
        e.mem.set_u32(CASE_BLK + 0x64, used + a[2]);
        ret(0)
    });
    e.register(0x0086_48e0, |e, a| {
        log(e, 0x8648e0, a[0]);
        let used = e.mem.u32(CASE_BLK + 0x64);
        let w = e.mem.u32(CASE_BLK + 0x100 + used);
        e.mem.set_u32(a[1], w);
        e.mem.set_u32(CASE_BLK + 0x64, used + 4);
        ret(0)
    });
    e.register(0x0086_48a0, |e, a| {
        log(e, 0x8648a0, a[0]);
        let used = e.mem.u32(CASE_BLK + 0x64);
        let w = e.mem.u32(CASE_BLK + 0x100 + used);
        e.mem.set_u32(CASE_BLK + 0x64, used + 4);
        ret(w)
    });
}

/// The cell branch of `location::setup_data` reaches the info map's cell lookup
/// (`006b77e0`), whose translation calls `006b7850`/`006b78b0` plainly, and the map's
/// `00853130` lookup takes a stack local the native side may place differently.
fn loc_cell_branch(d: Diff) -> Diff {
    d.translation_calls_plainly(&[0x006b_7850, 0x006b_78b0])
        .local_at(0x0085_3130, 2, 4)
}

/// The paths that build a `NiPointer<NavMesh>` on the stack: the native `0042fb00` writes the null
/// directly where its translation calls `0042fd70`, and the reference count's add and release
/// go by address (the `loc_stubs` doubles answer them).
fn loc_mesh_branch(d: Diff) -> Diff {
    d.ignore_calls(&[0x0042_fd70])
        .goes_by_address(&[0x0040_f6e0, 0x0040_1970])
        .local_at(0x0046_4ff0, 0, 4)
        .local_at(0x0042_f4c0, 1, 4)
        .local_at(0x0042_fa40, 0, 4)
        .local_at(0x0042_fdc0, 1, 4)
        .local_at(0x0042_fda0, 0, 4)
}

/// A reference with a vtable whose `+0x1f4` slot answers the position the case sets.
fn loc_reference(e: &mut Engine, point: u32) -> u32 {
    let vt = e.mem.alloc(0x200);
    e.mem.set_u32(vt + 0x1f4, VT_FN + 0x1f4);
    e.register_double(VT_FN + 0x1f4, move |_, _| ret(point));
    let r = e.mem.alloc(0x40);
    e.mem.set_u32(r, vt);
    r
}

/// A cell or worldspace whose `+0x130` slot answers the name the case sets.
fn loc_named(e: &mut Engine, name: u32) -> u32 {
    let vt = e.mem.alloc(0x200);
    e.mem.set_u32(vt + 0x130, VT_FN + 0x130);
    e.register_double(VT_FN + 0x130, move |_, _| ret(name));
    let o = e.mem.alloc(0x40);
    e.mem.set_u32(o, vt);
    o
}

/// A candidate list of navmesh infos: an array of pointers to `infos`.
fn loc_list(e: &mut Engine, infos: &[u32]) -> u32 {
    let data = e.mem.alloc(4 * infos.len().max(1) as u32);
    for (i, info) in infos.iter().enumerate() {
        e.mem.set_u32(data + 4 * i as u32, *info);
    }
    array(e, data, infos.len() as u32, infos.len().max(1) as u32)
}

/// A location with the case's fields: point from `p`, info, list, cell, worldspace, key, triangle,
/// flags.
#[allow(clippy::too_many_arguments)]
fn loc_at(
    e: &mut Engine,
    p: [u32; 3],
    info: u32,
    list: u32,
    cell: u32,
    world: u32,
    key: u32,
    triangle: u16,
    flags: u8,
) -> u32 {
    let l = e.mem.alloc(0x28);
    e.mem.set_u32(l, 0x0102_583c);
    point_at(e, l + 4, p);
    e.mem.set_u32(l + 0x10, info);
    e.mem.set_u32(l + 0x14, list);
    e.mem.set_u32(l + 0x18, cell);
    e.mem.set_u32(l + 0x1c, world);
    e.mem.set_u32(l + 0x20, key);
    e.mem.set_u16(l + 0x24, triangle);
    e.mem.set_u8(l + 0x26, flags);
    l
}

/// An info with a mesh (`world`'s), a disabled flag, bounds and adjacent arrays.
fn loc_info(e: &mut Engine, mesh: u32, disabled: bool, bounds: u32, adjacent: &[u32]) -> u32 {
    let info = e.mem.alloc(0x58);
    if mesh != 0 {
        e.mem.set_u32(info + 0x54, mesh);
    }
    if disabled {
        e.mem.set_u32(info + 8, 0x10);
    }
    e.mem.set_u32(info + 0x58, bounds);
    let adj = loc_list(e, adjacent);
    e.mem.set_u32(info + 0x24, adj);
    e.mem.set_u32(info + 0x34, 0);
    info
}

/// A fresh cell's worldspace (the word at the cell's +0x20).
fn ws_of(e: &mut Engine) -> u32 {
    let c = cell(e, false);
    e.mem.u32(c + 0x20)
}

/// The exe's double constants the batch-23 location functions read, mapped and set.
fn loc_double_globals(e: &mut Engine) {
    for page in [0x0104_e000, 0x0104_f000, 0x0106_c000] {
        e.map(page, 0x1000);
    }
    e.mem.set_u64(0x0104_f2f0, 25.0f64.to_bits()); // `GROUND_MARGIN`
    e.mem.set_u64(0x0104_ed58, 180.0f64.to_bits()); // `MAX_HEIGHT_ABOVE`
    e.mem.set_u64(0x0106_b9f0, (-64.0f64).to_bits()); // `MIN_HEIGHT_BELOW`
    e.mem.set_u64(0x0106_cd60, 16384.0f64.to_bits()); // `FAR_DISTANCE`
}

/// The pathing singleton's info map gets its inner table, as in `potential_info_in_world`.
fn loc_map_inner(e: &mut Engine) {
    let pathing = e.mem.u32(0x011d_ea10);
    let map = e.mem.u32(pathing + 0x10);
    let inner = e.mem.alloc(0x40);
    e.mem.set_u32(map + 0x2c + 0x10, inner);
}

#[test]
fn loc_new_from_reference() {
    Diff::new(entry!(
        0x006d_cd70,
        location::new_from_reference(Ptr<_>, Ptr) -> Ptr<_>
    ))
    .common()
    .plain(0x006d_cd70)
    .family(&EXTRA_DATA)
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, case| {
        stand_ins(e);
        loc_stubs(e);
        loc_double_globals(e);
        loc_map_inner(e);
        let p = point(e, [ONE, TWO, TEN]);
        let r = loc_reference(e, p);
        let c = cell(e, false);
        let ws = e.mem.u32(c + 0x20);
        match case.word(0) {
            0 => {
                e.mem.set_u32(CASE_BLK + 8, c);
                e.mem.set_u32(CASE_BLK + 0xc, ws);
            }
            2 => {
                e.mem.set_u32(0x011d_ea3c, r);
                e.mem.set_u32(CASE_BLK + 0x10, c);
            }
            _ => {
                e.mem.set_u32(0x011d_ea3c, r);
                e.mem.set_u32(CASE_BLK + 0x14, ws);
            }
        }
        vec![raw_location(e), r]
    })
    .run()
    .assert_same();
}

/// The same constructor for the player character in the `TES` singleton's interior cell (the
/// set-up's cell branch).
#[test]
fn loc_new_from_reference_cell() {
    Diff::new(entry!(
        0x006d_cd70,
        location::new_from_reference(Ptr<_>, Ptr) -> Ptr<_>
    ))
    .common()
    .plain(0x006d_cd70)
    .by(loc_cell_branch)
    .family(&EXTRA_DATA)
    .inputs(&[Input::Of(&[2])])
    .setup(|e, case| {
        stand_ins(e);
        loc_stubs(e);
        loc_double_globals(e);
        loc_map_inner(e);
        let p = point(e, [ONE, TWO, TEN]);
        let r = loc_reference(e, p);
        let c = cell(e, false);
        e.mem.set_u32(0x011d_ea3c, r);
        e.mem.set_u32(CASE_BLK + 0x10, c);
        let _ = case;
        vec![raw_location(e), r]
    })
    .run()
    .assert_same();
}

#[test]
fn loc_new_at_reference() {
    Diff::new(entry!(
        0x006d_ce10,
        location::new_at_reference(Ptr<_>, u32, Ptr) -> Ptr<_>
    ))
    .common()
    .plain(0x006d_ce10)
    .family(&EXTRA_DATA)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        stand_ins(e);
        loc_stubs(e);
        loc_double_globals(e);
        loc_map_inner(e);
        let p = point(e, [ONE, TWO, TEN]);
        let r = loc_reference(e, p);
        let c = cell(e, false);
        let ws = e.mem.u32(c + 0x20);
        if case.word(0) == 0 {
            e.mem.set_u32(CASE_BLK + 8, c);
            e.mem.set_u32(CASE_BLK + 0xc, ws);
        }
        vec![raw_location(e), p, r]
    })
    .run()
    .assert_same();
}

#[test]
fn loc_new_at_cell() {
    Diff::new(entry!(
        0x006d_ce60,
        location::new_at_cell(Ptr<_>, u32, u32) -> Ptr<_>
    ))
    .common()
    .plain(0x006d_ce60)
    .by(loc_cell_branch)
    .family(&EXTRA_DATA)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        stand_ins(e);
        loc_stubs(e);
        loc_double_globals(e);
        loc_map_inner(e);
        let p = point(e, [ONE, TWO, TEN]);
        let c = if case.word(0) == 0 { 0 } else { cell(e, true) };
        vec![raw_location(e), p, c]
    })
    .run()
    .assert_same();
}

#[test]
fn loc_new_at_world_space() {
    Diff::new(entry!(
        0x006d_cea0,
        location::new_at_world_space(Ptr<_>, u32, u32) -> Ptr<_>
    ))
    .common()
    .plain(0x006d_cea0)
    .family(&EXTRA_DATA)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        stand_ins(e);
        loc_stubs(e);
        loc_double_globals(e);
        loc_map_inner(e);
        let p = point(e, [ONE, TWO, TEN]);
        let c = cell(e, false);
        let ws = if case.word(0) == 0 {
            0
        } else {
            e.mem.u32(c + 0x20)
        };
        vec![raw_location(e), p, ws]
    })
    .run()
    .assert_same();
}

#[test]
fn loc_set_chosen_by_position() {
    Diff::new(entry!(
        0x006d_cfe0,
        location::set_chosen_by_position(Ptr<_>, u32)
    ))
    .common()
    .plain(0x006d_cfe0)
    .inputs(&[Input::Of(&[0, 1, 2, 0xff])])
    .setup(|e, case| {
        stand_ins(e);
        let l = loc_at(e, [ONE, TWO, TEN], 0, 0, 0, 0, 0, 0xffff, 3);
        vec![l, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn loc_new_in_triangle() {
    Diff::new(entry!(
        0x006d_d010,
        location::new_in_triangle(Ptr<_>, u32, u32, u16) -> Ptr<_>
    ))
    .common()
    .plain(0x006d_d010)
    .family(&EXTRA_DATA)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 0xffff])])
    .setup(|e, case| {
        let w = world(e);
        let p = point(e, [ONE, TWO, HALF]);
        let info = if case.word(0) == 0 {
            w.info
        } else {
            w.other_info
        };
        vec![raw_location(e), p, info, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn loc_new_from_location() {
    Diff::new(entry!(
        0x006d_d0d0,
        location::new_from_location(Ptr<_>, u32, Ptr<_>) -> Ptr<_>
    ))
    .common()
    .plain(0x006d_d0d0)
    .by(loc_cell_branch)
    .by(loc_mesh_branch)
    .family(&EXTRA_DATA)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        stand_ins(e);
        loc_stubs(e);
        loc_double_globals(e);
        let w = world(e);
        loc_map_inner(e);
        let p = point(e, [ONE, TWO, HALF]);
        let (info, list, cell, world_, key, triangle, flags) = match case.word(0) {
            // No info: the mesh does not load, the set-up falls back.
            0 => (0, 0, cell(e, false), 0, 0, 0xffff, 0),
            // An info with a mesh and a triangle for the position.
            1 => (w.info, 0, 0, w.other_info, 0x123, 1, 2),
            // An info whose mesh does not load.
            _ => (w.other_info, 0, cell(e, true), 0, 0, 0xffff, 0),
        };
        e.mem.set_u32(w.other_info + 0x54, 0);
        let other = loc_at(
            e,
            [ONE, TWO, HALF],
            info,
            list,
            cell,
            world_,
            key,
            triangle,
            flags,
        );
        vec![raw_location(e), p, other]
    })
    .run()
    .assert_same();
}

#[test]
fn loc_new_from_world_location() {
    Diff::new(entry!(
        0x006d_d220,
        location::new_from_world_location(Ptr<_>, u32) -> Ptr<_>
    ))
    .common()
    .plain(0x006d_d220)
    .family(&EXTRA_DATA)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, case| {
        stand_ins(e);
        loc_stubs(e);
        loc_double_globals(e);
        loc_map_inner(e);
        let wl = e.mem.alloc(0x10);
        point_at(e, wl, [ONE, TWO, TEN]);
        let c = cell(e, false);
        e.mem.set_u32(CASE_BLK + 0x18, 0);
        e.mem.set_u32(CASE_BLK + 0x1c, e.mem.u32(c + 0x20));
        let _ = case;
        vec![raw_location(e), wl]
    })
    .run()
    .assert_same();
}

/// The same constructor with the world location's cell (the set-up's cell branch).
#[test]
fn loc_new_from_world_location_cell() {
    Diff::new(entry!(
        0x006d_d220,
        location::new_from_world_location(Ptr<_>, u32) -> Ptr<_>
    ))
    .common()
    .plain(0x006d_d220)
    .by(loc_cell_branch)
    .family(&EXTRA_DATA)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        stand_ins(e);
        loc_stubs(e);
        loc_double_globals(e);
        loc_map_inner(e);
        let wl = e.mem.alloc(0x10);
        point_at(e, wl, [ONE, TWO, TEN]);
        let c = cell(e, false);
        e.mem.set_u32(CASE_BLK + 0x18, c);
        e.mem.set_u32(CASE_BLK + 0x1c, 0);
        vec![raw_location(e), wl]
    })
    .run()
    .assert_same();
}

#[test]
fn loc_setup_data() {
    Diff::new(entry!(
        0x006d_d280,
        location::setup_data(Ptr<_>, u32, u32, u32)
    ))
    .common()
    .plain(0x006d_d280)
    .family(&EXTRA_DATA)
    .inputs(&[Input::Of(&[0, 3])])
    .setup(|e, case| {
        stand_ins(e);
        loc_stubs(e);
        loc_double_globals(e);
        loc_map_inner(e);
        let p = point(e, [ONE, TWO, TEN]);
        let ws = ws_of(e);
        let _ = case;
        vec![loc_at(e, [0, 0, 0], 0, 0, 0, 0, 0, 0xffff, 2), p, 0, ws]
    })
    .run()
    .assert_same();
}

/// The set-up's cell branch: a cell the test accepts, or one it rejects (the worldspace of the
/// cell is stored instead).
#[test]
fn loc_setup_data_cell() {
    Diff::new(entry!(
        0x006d_d280,
        location::setup_data(Ptr<_>, u32, u32, u32)
    ))
    .common()
    .plain(0x006d_d280)
    .by(loc_cell_branch)
    .family(&EXTRA_DATA)
    .inputs(&[Input::Of(&[1, 2])])
    .setup(|e, case| {
        stand_ins(e);
        loc_stubs(e);
        loc_double_globals(e);
        loc_map_inner(e);
        let p = point(e, [ONE, TWO, TEN]);
        let c = cell(e, case.word(0) == 2);
        vec![loc_at(e, [0, 0, 0], 0, 0, 0, 0, 0, 0xffff, 2), p, c, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn loc_set_info() {
    Diff::new(entry!(0x006d_d3e0, location::set_info(Ptr<_>, u32)))
        .common()
        .plain(0x006d_d3e0)
        .family(&EXTRA_DATA)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let w = world(e);
            let info = if case.word(0) == 0 {
                w.info
            } else {
                w.other_info
            };
            vec![loc_at(e, [ONE, TWO, TEN], 0, 0, 0, 0, 0, 0xffff, 0), info]
        })
        .run()
        .assert_same();
}

#[test]
fn loc_set_location() {
    Diff::new(entry!(0x006d_d460, location::set_location(Ptr<_>, u32)))
        .common()
        .plain(0x006d_d460)
        .family(&EXTRA_DATA)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            stand_ins(e);
            loc_stubs(e);
            loc_double_globals(e);
            loc_map_inner(e);
            let p = point(e, [ONE, TWO, TEN]);
            let ws = ws_of(e);
            // The key for coord the case's word sets; the stored key matches it for case 1.
            e.mem.set_u32(
                CASE_BLK,
                match case.word(0) {
                    0 => 0x111,
                    1 => 0x222,
                    _ => 0x333,
                },
            );
            let key = match case.word(0) {
                1 => 0x222,
                _ => 0x999,
            };
            let l = loc_at(e, [ONE, TWO, TEN], 0, 0, 0, ws, key, 1, 0);
            vec![l, p]
        })
        .run()
        .assert_same();
}

#[test]
fn loc_set_triangle() {
    Diff::new(entry!(0x006d_d4d0, location::set_triangle(Ptr<_>, u16)))
        .common()
        .plain(0x006d_d4d0)
        .inputs(&[Input::Of(&[0, 1, 0xffff])])
        .setup(|e, case| {
            stand_ins(e);
            vec![
                loc_at(e, [ONE, TWO, TEN], 0, 0, 0, 0, 0, 3, 0),
                case.word(0),
            ]
        })
        .run()
        .assert_same();
}

#[test]
fn loc_best_info() {
    Diff::new(entry!(0x006d_d540, location::best_info(Ptr<_>) -> u32))
        .common()
        .plain(0x006d_d540)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            stand_ins(e);
            let info = e.mem.alloc(0x58);
            let list = loc_list(e, &[info]);
            let (info_f, list_f, flags) = match case.word(0) {
                0 => (info, 0, 0),
                1 => (0, list, 1),
                2 => (0, list, 0),
                _ => (0, 0, 0),
            };
            vec![loc_at(
                e,
                [ONE, TWO, TEN],
                info_f,
                list_f,
                0,
                0,
                0,
                0xffff,
                flags,
            )]
        })
        .run()
        .assert_same();
}

#[test]
fn loc_chosen_by_position() {
    Diff::new(entry!(
        0x006d_d5a0,
        location::chosen_by_position(Ptr<_>) -> u32
    ))
    .common()
    .plain(0x006d_d5a0)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 0xff])])
    .setup(|e, case| {
        stand_ins(e);
        vec![loc_at(
            e,
            [ONE, TWO, TEN],
            0,
            0,
            0,
            0,
            0,
            0xffff,
            case.word(0) as u8,
        )]
    })
    .run()
    .assert_same();
}

#[test]
fn loc_nav_mesh_infos() {
    Diff::new(entry!(
        0x006d_d5c0,
        location::nav_mesh_infos(Ptr<_>, u32) -> bool
    ))
    .common()
    .plain(0x006d_d5c0)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        stand_ins(e);
        loc_stubs(e);
        let info = e.mem.alloc(0x58);
        let list = loc_list(e, &[info]);
        let out = array(e, 0, 0, 0);
        let (info_f, list_f) = match case.word(0) {
            0 => (info, 0),
            1 => (0, list),
            _ => (0, 0),
        };
        vec![
            loc_at(e, [ONE, TWO, TEN], info_f, list_f, 0, 0, 0, 0xffff, 0),
            out,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn loc_resolve_info() {
    Diff::new(entry!(
        0x006d_d6f0,
        location::resolve_info(Ptr<_>, u32) -> bool
    ))
    .common()
    .plain(0x006d_d6f0)
    .by(loc_mesh_branch)
    .family(&EXTRA_DATA)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(|e, case| {
        stand_ins(e);
        loc_stubs(e);
        loc_double_globals(e);
        let w = world(e);
        loc_map_inner(e);
        // The bounds-contain answer and the cell-kind answer the cases drive.
        e.mem.set_u32(CASE_BLK + 0x20, u32::from(case.word(0) == 5));
        e.mem.set_u32(CASE_BLK + 0x30, u32::from(case.word(0) == 4));
        // The bounds offset writes zeros, so the closest distance is 0 (within 16384).
        for i in 0..3u32 {
            e.mem.set_u32(CASE_BLK + 0x24 + 4 * i, 0);
        }
        let bounds = e.mem.alloc(0x20);
        let info_mesh = loc_info(e, w.mesh, false, bounds, &[]);
        let info_nomesh = loc_info(e, 0, false, 0, &[]);
        let info_disabled = loc_info(e, w.mesh, true, 0, &[]);
        let list = loc_list(e, &[info_mesh, info_nomesh]);
        let c = cell(e, false);
        let (info, list, cell, flags, triangle) = match case.word(0) {
            // Blocked by flag 1.
            0 => (0, 0, 0, 2, 0xffff),
            // An info with a triangle already.
            1 => (info_mesh, 0, 0, 0, 1),
            // An info without a triangle: the mesh loads and the triangle is searched.
            2 => (info_mesh, 0, 0, 0, 0xffff),
            // A disabled info.
            3 => (info_disabled, 0, 0, 0, 1),
            // No info, a list, a cell of the right kind: the first candidate is taken.
            4 => (0, list, c, 0, 0xffff),
            // No info, a list, no cell: the first candidate's bounds contain the position.
            5 => (0, list, 0, 0, 0xffff),
            // No info, a list, no cell, bounds contain nothing: the closest bounds win (distance
            // 0 < 16384).
            6 => (0, list, 0, 0, 0xffff),
            // No info and no list.
            _ => (0, 0, 0, 0, 0xffff),
        };
        vec![
            loc_at(e, [ONE, TWO, HALF], info, list, cell, 0, 0, triangle, flags),
            case.word(0),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn loc_clear_triangle() {
    Diff::new(entry!(0x006d_dbe0, location::clear_triangle(Ptr<_>)))
        .common()
        .plain(0x006d_dbe0)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            stand_ins(e);
            vec![loc_at(e, [ONE, TWO, TEN], 0, 0, 0, 0, 0, 3, 1)]
        })
        .run()
        .assert_same();
}

#[test]
fn loc_resolve_closest() {
    Diff::new(entry!(
        0x006d_dc00,
        location::resolve_closest(Ptr<_>) -> bool
    ))
    .common()
    .plain(0x006d_dc00)
    .by(loc_cell_branch)
    .by(loc_mesh_branch)
    .family(&EXTRA_DATA)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        loc_stubs(e);
        loc_double_globals(e);
        let w = world(e);
        loc_map_inner(e);
        // The ground height 8.0; the edge record present for cases 2 and 3.
        e.mem.set_u64(CASE_BLK + 0x40, 8.0f64.to_bits());
        e.mem.set_u32(CASE_BLK + 0x48, u32::from(case.word(0) >= 2));
        e.mem.set_u32(CASE_BLK + 0x4c, ONE);
        e.mem.set_u32(CASE_BLK + 0x50, TWO);
        e.mem.set_u32(CASE_BLK + 0x54, TEN);
        let info = loc_info(e, w.mesh, false, 0, &[]);
        let list = loc_list(e, &[info]);
        let (info_f, list_f, cell, ws) = match case.word(0) {
            // An info and a triangle already: true at once.
            0 => (info, 0, 0, 0),
            // An info, no triangle: the closest triangle of its navmesh.
            1 => (info, 0, 0, 0),
            // No info, a list: each candidate is searched; the best is taken and the position
            // pulled to its triangle centre.
            2 | 3 => (0, list, cell(e, false), 0),
            // Nothing to resolve.
            _ => (0, 0, 0, 0),
        };
        let triangle = if case.word(0) == 0 { 2 } else { 0xffff };
        vec![loc_at(
            e,
            [ONE, TWO, HALF],
            info_f,
            list_f,
            cell,
            ws,
            0,
            triangle,
            0,
        )]
    })
    .run()
    .assert_same();
}

#[test]
fn loc_resolve_by_position() {
    Diff::new(entry!(
        0x006d_e250,
        location::resolve_by_position(Ptr<_>) -> bool
    ))
    .common()
    .plain(0x006d_e250)
    .by(loc_mesh_branch)
    .family(&EXTRA_DATA)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        stand_ins(e);
        loc_stubs(e);
        loc_double_globals(e);
        let w = world(e);
        loc_map_inner(e);
        e.mem.set_u32(CASE_BLK + 0x20, u32::from(case.word(0) == 2));
        let bounds = e.mem.alloc(0x20);
        let with_bounds = loc_info(e, w.mesh, false, bounds, &[]);
        let no_bounds = loc_info(e, w.mesh, false, 0, &[]);
        let disabled = loc_info(e, w.mesh, true, 0, &[]);
        let list = loc_list(e, &[with_bounds, no_bounds]);
        let single = loc_list(e, &[with_bounds]);
        let (info, list, flags) = match case.word(0) {
            // Blocked by flag 1.
            0 => (0, 0, 2),
            // An info, not disabled.
            1 => (with_bounds, 0, 0),
            // A single candidate whose bounds contain the position: kept alone.
            2 => (0, single, 0),
            // The bounds contain nothing: the bounded candidate is dropped, the one without
            // bounds stays (its navmesh loads and `00440d80` is false), a single survivor.
            3 => (0, list, 0),
            // Nothing.
            _ => (0, 0, 0),
        };
        let _ = disabled;
        vec![loc_at(
            e,
            [ONE, TWO, HALF],
            info,
            list,
            0,
            0,
            0,
            0xffff,
            flags,
        )]
    })
    .run()
    .assert_same();
}

#[test]
fn loc_neighbours_reach_all() {
    Diff::new(entry!(
        0x006d_e490,
        location::neighbours_reach_all(Ptr<_>) -> bool
    ))
    .common()
    .plain(0x006d_e490)
    .family(&EXTRA_DATA)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        loc_stubs(e);
        let info_a = loc_info(e, 0, false, 0, &[]);
        let info_b = loc_info(e, 0, false, 0, &[info_a]);
        let info_c = loc_info(e, 0, false, 0, &[info_b]);
        // Case 0: an info already. Case 1: no list. Case 2: a chain a -> b -> c, all reachable.
        // Case 3: two candidates, the second unreachable from the first.
        let list = match case.word(0) {
            2 => loc_list(e, &[info_a, info_b, info_c]),
            3 => {
                let lone = loc_info(e, 0, false, 0, &[]);
                loc_list(e, &[info_a, lone])
            }
            _ => loc_list(e, &[info_a, info_b]),
        };
        let adj = match case.word(0) {
            2 => loc_list(e, &[info_b]),
            3 => loc_list(e, &[info_a]),
            _ => loc_list(e, &[info_b]),
        };
        e.mem.set_u32(info_a + 0x24, adj);
        let info_f = if case.word(0) == 0 { info_a } else { 0 };
        vec![loc_at(e, [ONE, TWO, TEN], info_f, list, 0, 0, 0, 0xffff, 0)]
    })
    .run()
    .assert_same();
}

#[test]
fn loc_print_debug_text() {
    Diff::new(entry!(
        0x006d_e790,
        location::print_debug_text(Ptr<_>, u32, u32)
    ))
    .common()
    .plain(0x006d_e790)
    .goes_by_address(&[0x00ec_62c0])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        stand_ins(e);
        loc_stubs(e);
        let name = e.mem.alloc(8);
        e.mem.set_u32(name, 0x4141_4141);
        let cell_obj = loc_named(e, name);
        let world_obj = loc_named(e, name);
        e.mem
            .set_u32(CASE_BLK + 4, if case.word(0) == 3 { cell_obj } else { 0 });
        let info = e.mem.alloc(0x58);
        let list = loc_list(e, &[info]);
        let empty = loc_list(e, &[]);
        let (info_f, list_f, cell, world, triangle) = match case.word(0) {
            // An info with a triangle: the triangle format.
            0 => (info, 0, 0, 0, 2),
            // An info without a triangle: the navmesh format.
            1 => (info, 0, 0, 0, 0xffff),
            // No info, an empty list: the cell format, the cell has a name.
            2 => (0, empty, cell_obj, 0, 0xffff),
            // No info, a list, no cell: the cell format with "NONE".
            3 => (0, list, 0, 0, 0xffff),
            // A worldspace, a cell found there: the named format.
            4 => (0, list, 0, world_obj, 0xffff),
            _ => (0, list, 0, world_obj, 0xffff),
        };
        let buffer = e.mem.alloc(0x200);
        vec![
            loc_at(
                e,
                [ONE, TWO, TEN],
                info_f,
                list_f,
                cell,
                world,
                0x123,
                triangle,
                0,
            ),
            buffer,
            0x200,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn loc_is_valid_location() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006d_ed70,
            location::is_valid_location(Ptr<_>, f32) -> bool
        ))
        .common()
        .by(base)
        .plain(0x006d_ed70)
        .family(&EXTRA_DATA)
        .inputs(&inputs(&[
            &[Input::Of(&[0, 1, 2, 3])],
            &[Input::F32, Input::F32Swept(ONE)],
        ]))
        .max_cases(64)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            stand_ins(e);
            loc_stubs(e);
            loc_double_globals(e);
            let w = world(e);
            loc_map_inner(e);
            // The line-of-sight checks hold only for case 2.
            e.mem.set_u32(CASE_BLK + 0x58, u32::from(case.word(0) == 2));
            let info = loc_info(e, w.mesh, false, 0, &[]);
            let (info_f, triangle, flags) = match case.word(0) {
                // Blocked by flag 1: resolution gives up.
                0 => (info, 1, 2),
                // Resolves, has a loaded navmesh and a triangle; the radius decides the
                // line-of-sight checks.
                _ => (info, 1, 0),
            };
            vec![
                loc_at(e, [ONE, TWO, HALF], info_f, 0, 0, 0, 0, triangle, flags),
                case.f32(1).to_bits(),
            ]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn loc_within() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006d_eeb0,
            location::within(Ptr<_>, Ptr<_>, f32) -> bool
        ))
        .common()
        .by(base)
        .plain(0x006d_eeb0)
        .inputs(&inputs(&[
            &[Input::Of(&[0, 1, 2, 3])],
            &[Input::Of(&[0, 1])],
            &[Input::F32, Input::F32Swept(TEN)],
        ]))
        .max_cases(64)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            stand_ins(e);
            let ws = ws_of(e);
            let (cell, world, key) = match case.word(0) {
                0 => (cell(e, false), 0, 0),
                1 => (0, ws, 0x123),
                _ => (0, ws, 0x123),
            };
            let other = loc_at(
                e,
                [TWO, TWO, TEN],
                0,
                0,
                if case.word(1) == 0 { cell } else { 0 },
                if case.word(1) == 0 { 0 } else { world },
                if case.word(1) == 0 { 0 } else { key },
                0xffff,
                0,
            );
            let this = loc_at(e, [ONE, TWO, HALF], 0, 0, cell, world, key, 0xffff, 0);
            vec![this, other, case.f32(2).to_bits()]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn loc_save_game() {
    Diff::new(entry!(0x006d_ef40, location::save_game(Ptr<_>, u32)))
        .common()
        .plain(0x006d_ef40)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            stand_ins(e);
            loc_stubs(e);
            let info = e.mem.alloc(0x58);
            e.mem.set_u32(info, 0x0abc_0000);
            let (info_f, list_f) = if case.word(0) == 0 {
                (info, 0)
            } else {
                (0, loc_list(e, &[info]))
            };
            let buffer = e.mem.alloc(0x40);
            let c = ws_of(e);
            vec![
                loc_at(e, [ONE, TWO, TEN], info_f, list_f, c, 0, 0x123, 2, 1),
                buffer,
            ]
        })
        .run()
        .assert_same();
}

#[test]
fn loc_load_game() {
    Diff::new(entry!(0x006d_f010, location::load_game(Ptr<_>, u32)))
        .common()
        .plain(0x006d_f010)
        .family(&EXTRA_DATA)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            stand_ins(e);
            loc_stubs(e);
            loc_double_globals(e);
            loc_map_inner(e);
            // The save image the load reads: position, the info's id, the cell and worldspace
            // form ids, the key, the triangle, the flags, the list byte.
            let mut image = Vec::new();
            for w in [ONE, TWO, TEN, 0x0abc_0000, 0x11, 0x22, 0x123, 0x0002, 0x01] {
                image.extend_from_slice(&w.to_le_bytes());
            }
            image.push(u32::from(case.word(0) != 0) as u8);
            e.mem.write(CASE_BLK + 0x100, &image);
            e.mem.set_u32(CASE_BLK + 0x60, 0);
            e.mem.set_u32(CASE_BLK + 0x64, 0);
            let buffer = e.mem.alloc(0x40);
            let l = loc_at(e, [0, 0, 0], 0, 0, 0, 0, 0, 0xffff, 0);
            vec![l, buffer]
        })
        .run()
        .assert_same();
}

#[test]
fn loc_scrap_array_new() {
    Diff::new(entry!(0x006d_f180, location::scrap_array_new(Ptr) -> Ptr))
        .common()
        .plain(0x006d_f180)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            stand_ins(e);
            loc_stubs(e);
            vec![e.mem.alloc(0x14)]
        })
        .run()
        .assert_same();
}

// ---- Batch 23: the obstacle task's operations ----

/// The obstacle-task functions' callees outside the named families, stood in (each logs its
/// words); `stand_ins`' and `loc_stubs`' registrations are assumed. The case block drives the
/// answers.
fn obt_stubs(e: &mut Engine) {
    // The fake mesh word the holders hold (0x9000): the reference count reads at +0x1c.
    e.map(0x9000, 0x1000);
    // The operations array's vtable in the exe's data, each slot the stand-in for it.
    e.map(0x0106_c000, 0x1000);
    for slot in (0..0x20).step_by(4) {
        e.mem.set_u32(0x0106_c8d4 + slot, VT_FN + slot);
    }
    // The `NiPointer` pointer member: init, assign, release.
    e.register(0x0063_3c90, |e, a| {
        log(e, 0x633c90, a[0]);
        log(e, 0x633c90 + 1, a[1]);
        e.mem.set_u32(a[0], a[1]);
        ret(0)
    });
    e.register(0x006e_5cc0, |e, a| {
        log(e, 0x6e5cc0, a[0]);
        log(e, 0x6e5cc0 + 1, a[1]);
        e.mem.set_u32(a[0], e.mem.u32(a[1]));
        ret(0)
    });
    e.register(0x0045_cec0, |e, a| {
        log(e, 0x45cec0, a[0]);
        ret(0)
    });
    // Whether two `NiPointer` slots hold the same pointer.
    e.register(0x004b_0460, |e, a| {
        log(e, 0x4b0460, a[0]);
        ret(u32::from(e.mem.u32(a[0]) == e.mem.u32(a[1])))
    });
    // The holder's mesh test.
    e.register(0x0045_8b50, |e, a| {
        log(e, 0x458b50, a[0]);
        ret(u32::from(e.mem.u32(a[0]) != 0))
    });
    // The navmesh sort key of an element: its `eType`.
    e.register(0x0069_95c0, |e, a| {
        log(e, 0x6995c0, a[0]);
        ret(e.mem.u32(a[1] + 4))
    });
    // The capacity to shrink to: half the capacity.
    e.register(0x0086_9600, |e, a| {
        log(e, 0x869600, a[0]);
        ret(e.mem.u32(a[0] + 0xc) >> 1)
    });
    // `qsort(base, count, 16, compare)`: an insertion sort calling the comparison.
    e.register(0x00ec_6f20, |e, a| {
        log(e, 0xec6f20, a[0]);
        log(e, 0xec6f20 + 1, a[1]);
        let base = a[0];
        let count = a[1];
        let compare = a[3];
        let mut i = 1u32;
        while i < count {
            let mut j = i;
            while j > 0 {
                let prev = base + (j - 1) * 0x10;
                let cur = base + j * 0x10;
                let order = e.call(compare, &[prev, cur]).i32();
                if order <= 0 {
                    break;
                }
                for k in 0..4u32 {
                    let v = e.mem.u32(prev + 4 * k);
                    e.mem.set_u32(prev + 4 * k, e.mem.u32(cur + 4 * k));
                    e.mem.set_u32(cur + 4 * k, v);
                }
                j -= 1;
            }
            i += 1;
        }
        ret(0)
    });
    // The manager, the timer step and the processed-task queue.
    e.register(0x006c_0720, |_, _| ret(CASE_BLK + 0x80));
    e.register(0x0048_3710, |e, a| {
        log(e, 0x483710, a[0]);
        ret(0)
    });
    e.register(0x006c_4f70, |e, a| {
        log(e, 0x6c4f70, a[0]);
        log(e, 0x6c4f70 + 1, a[1]);
        ret(0)
    });
    // The debug scope guard.
    e.register(0x0040_4eb0, |e, a| {
        log(e, 0x404eb0, a[0]);
        ret(0)
    });
    e.register(0x0040_4ee0, |e, a| {
        log(e, 0x404ee0, a[0]);
        ret(0)
    });
    // The allocator, the `NavMesh` constructor and the holder from a mesh.
    e.register(0x00aa_13e0, |e, a| ret(e.mem.alloc(a[0])));
    e.register(0x0068_eb80, |e, a| {
        log(e, 0x68eb80, a[0]);
        ret(a[0])
    });
    e.register(0x0046_4fc0, |e, a| {
        log(e, 0x464fc0, a[0]);
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    // The copy preparation of the new navmesh.
    e.register(0x0069_42e0, |e, a| {
        log(e, 0x6942e0, a[0]);
        log(e, 0x6942e0 + 1, a[1]);
        ret(0)
    });
    // The navmesh operations `Process` applies: the case's answer.
    for op in [0x0069_8f40, 0x0069_8fc0, 0x0069_97e0, 0x0069_9a30] {
        e.register_double(op, move |e, a| {
            log(e, op, a[0]);
            log(e, op + 1, a[1]);
            ret(e.mem.u32(CASE_BLK + 0x84))
        });
    }
    // The finishing step's callees.
    e.register(0x0059_bb30, |e, a| {
        log(e, 0x59bb30, a[0]);
        ret(e.mem.u32(CASE_BLK + 0x88))
    });
    e.register(0x0070_ec90, |e, a| {
        log(e, 0x70ec90, a[0]);
        ret(CASE_BLK + 0x90)
    });
    e.register(0x0046_9500, |e, a| {
        log(e, 0x469500, a[0]);
        log(e, 0x469500 + 1, a[1]);
        ret(0)
    });
    e.register(0x0069_bb00, |e, a| {
        log(e, 0x69bb00, a[0]);
        log(e, 0x69bb00 + 1, a[1]);
        ret(0)
    });
    e.register(0x0069_42c0, |e, a| {
        log(e, 0x6942c0, a[0]);
        log(e, 0x6942c0 + 1, a[1]);
        ret(0)
    });
    e.register(0x006d_3100, |e, a| {
        log(e, 0x6d3100, a[0]);
        log(e, 0x6d3100 + 1, a[1]);
        ret(0)
    });
    e.register(0x005a_8040, |e, a| {
        log(e, 0x5a8040, a[0]);
        log(e, 0x5a8040 + 1, a[1]);
        e.mem.set_u32(a[0] + 0x54, a[1]);
        ret(0)
    });
}

/// An operation record: the obstacle pointer in `spObstacle`, the type, the result and the
/// navmesh holder word.
fn obt_operation(e: &mut Engine, obstacle: u32, kind: u32, result: u32, mesh: u32) -> u32 {
    let op = e.mem.alloc(0x10);
    e.mem.set_u32(op, obstacle);
    e.mem.set_u32(op + 4, kind);
    e.mem.set_u32(op + 8, result);
    e.mem.set_u32(op + 0xc, mesh);
    op
}

/// An operations array holding the records.
fn obt_operations(e: &mut Engine, records: &[u32]) -> u32 {
    let data = e.mem.alloc(0x10 * records.len().max(1) as u32);
    for (i, r) in records.iter().enumerate() {
        let bytes = e.mem.bytes(*r, 0x10);
        e.mem.write(data + 0x10 * i as u32, &bytes);
    }
    array(e, data, records.len() as u32, records.len().max(1) as u32)
}

/// An obstacle task: `pInfo` at +0x18, the operations array's header inline at +0x24 (vtable
/// `0106c8d4`) and the two portal-swap array headers inline at +0x34 and +0x44.
fn obt_task(e: &mut Engine, info: u32) -> u32 {
    let t = e.mem.alloc(0x58);
    e.mem.set_u32(t + 0x18, info);
    e.mem.set_u32(t + 0x24, 0x0106_c8d4);
    let vt = vtable(e);
    for off in [0x34, 0x44] {
        e.mem.set_u32(t + off, vt);
    }
    t
}

/// Fills the task's inline operations array at +0x24 with the records.
fn obt_task_operations(e: &mut Engine, task: u32, records: &[u32]) {
    let data = e.mem.alloc(0x10 * records.len().max(1) as u32);
    for (i, r) in records.iter().enumerate() {
        let bytes = e.mem.bytes(*r, 0x10);
        e.mem.write(data + 0x10 * i as u32, &bytes);
    }
    e.mem.set_u32(task + 0x24 + 4, data);
    e.mem.set_u32(task + 0x24 + 8, records.len() as u32);
    e.mem
        .set_u32(task + 0x24 + 0xc, records.len().max(1) as u32);
}

/// An obstacle whose pointer slot holds `pointer`, with the word at +8 the compare reads.
fn obt_obstacle(e: &mut Engine, pointer: u32) -> u32 {
    let slot = e.mem.alloc(4);
    e.mem.set_u32(slot, pointer);
    let obstacle = e.mem.alloc(0x20);
    let inner = e.mem.alloc(4);
    e.mem.set_u32(obstacle + 8, inner);
    e.mem.set_u32(inner + 8, 0x77);
    slot
}

#[test]
fn obt_add_operation() {
    Diff::new(entry!(
        0x006c_7a30,
        obstacle::add_operation(Ptr, u32, u32) -> bool
    ))
    .common()
    .plain(0x006c_7a30)
    .by(loc_mesh_branch)
    .family(&EXTRA_DATA)
    .inputs(&[Input::Of(&[0x10, 0x11, 0x20, 0x21, 0x30, 0x40, 0x50, 0])])
    .setup(|e, case| {
        stand_ins(e);
        loc_stubs(e);
        obt_stubs(e);
        let w = world(e);
        let info = loc_info(e, w.mesh, false, 0, &[]);
        let obstacle_ptr = e.mem.alloc(0x20);
        e.mem.set_u32(obstacle_ptr + 8, 0);
        let slot = obt_obstacle(e, obstacle_ptr);
        // A queued add of the same obstacle, to be removed by a remove operation.
        let queued_add = obt_operation(e, obstacle_ptr, 0x11, 1, w.mesh);
        // Another operation of the same obstacle.
        let queued_other = obt_operation(e, obstacle_ptr, 0x30, 1, w.mesh);
        let task = obt_task(e, info);
        obt_task_operations(e, task, &[queued_add, queued_other]);
        vec![task, slot, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn obt_operation_new() {
    Diff::new(entry!(
        0x006c_7d70,
        obstacle::operation_new(Ptr, u32, u32, u32) -> Ptr
    ))
    .common()
    .plain(0x006c_7d70)
    .by(loc_mesh_branch)
    .family(&EXTRA_DATA)
    .inputs(&[Input::Of(&[0x10, 0x21, 0x40])])
    .setup(|e, case| {
        stand_ins(e);
        loc_stubs(e);
        obt_stubs(e);
        let obstacle_ptr = e.mem.alloc(0x20);
        let slot = obt_obstacle(e, obstacle_ptr);
        let holder = e.mem.alloc(4);
        e.mem.set_u32(holder, 0x9000);
        vec![e.mem.alloc(0x10), slot, case.word(0), holder]
    })
    .run()
    .assert_same();
}

#[test]
fn obt_operation_dtor() {
    Diff::new(entry!(0x006c_7e00, obstacle::operation_dtor(Ptr)))
        .common()
        .plain(0x006c_7e00)
        .by(loc_mesh_branch)
        .family(&EXTRA_DATA)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            stand_ins(e);
            loc_stubs(e);
            obt_stubs(e);
            let obstacle = e.mem.alloc(0x20);
            let op = obt_operation(e, obstacle, 0x11, 0, 0x9000);
            vec![op]
        })
        .run()
        .assert_same();
}

#[test]
fn obt_compare_operations() {
    Diff::new(entry!(
        0x006c_7e60,
        obstacle::compare_operations(u32, u32) -> i32
    ))
    .common()
    .plain(0x006c_7e60)
    .by(loc_mesh_branch)
    .family(&EXTRA_DATA)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(|e, case| {
        stand_ins(e);
        loc_stubs(e);
        obt_stubs(e);
        let obstacle_a = e.mem.alloc(0x20);
        let inner_a = e.mem.alloc(4);
        e.mem.set_u32(obstacle_a + 8, inner_a);
        e.mem.set_u32(inner_a + 8, 0x10 + case.word(0));
        let obstacle_b = e.mem.alloc(0x20);
        let inner_b = e.mem.alloc(4);
        e.mem.set_u32(obstacle_b + 8, inner_b);
        e.mem.set_u32(inner_b + 8, 0x20);
        // The pair's type groups: (1,1), (1,2), (2,2), (2,3), (3,3), (3,4), (4,4), (0,1).
        let kinds = [
            (0x11, 0x10),
            (0x10, 0x21),
            (0x20, 0x21),
            (0x21, 0x30),
            (0x30, 0x30),
            (0x30, 0x40),
            (0x40, 0x40),
            (0x50, 0x10),
        ];
        let (ka, kb) = kinds[case.word(0) as usize];
        let first = obt_operation(e, obstacle_a, ka, 0, 0x9000);
        let second = obt_operation(e, obstacle_b, kb, 0, 0x9000);
        vec![first, second]
    })
    .run()
    .assert_same();
}

#[test]
fn obt_sort_operations() {
    Diff::new(entry!(0x006c_8150, obstacle::sort_operations(Ptr)))
        .common()
        .plain(0x006c_8150)
        .family(&EXTRA_DATA)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            stand_ins(e);
            loc_stubs(e);
            obt_stubs(e);
            let w = world(e);
            let info = loc_info(e, w.mesh, false, 0, &[]);
            let obstacle = e.mem.alloc(0x20);
            let records = [
                obt_operation(e, obstacle, 0x40, 0, 0),
                obt_operation(e, obstacle, 0x21, 0, w.mesh),
                obt_operation(e, obstacle, 0x30, 0, 0),
                obt_operation(e, obstacle, 0x10, 0, w.mesh),
            ];
            let task = obt_task(e, info);
            obt_task_operations(e, task, &records);
            vec![task]
        })
        .run()
        .assert_same();
}

#[test]
fn obt_process() {
    Diff::new(entry!(0x006c_8170, obstacle::process(Ptr)))
        .common()
        .plain(0x006c_8170)
        .by(loc_mesh_branch)
        .family(&EXTRA_DATA)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            stand_ins(e);
            loc_stubs(e);
            obt_stubs(e);
            let w = world(e);
            // Case 0: the source navmesh loads; the operations are applied. Case 1: it does not, every
            // operation gets result 1. Case 2: it loads and the portal swaps get the info.
            let info = loc_info(e, if case.word(0) == 1 { 0 } else { w.mesh }, false, 0, &[]);
            e.mem.set_u32(CASE_BLK + 0x84, u32::from(case.word(0) != 2));
            let obstacle = e.mem.alloc(0x20);
            let inner = e.mem.alloc(4);
            e.mem.set_u32(obstacle + 8, inner);
            e.mem.set_u32(inner + 8, 0x55);
            let records = [
                obt_operation(e, obstacle, 0x11, 1, w.mesh),
                obt_operation(e, obstacle, 0x21, 1, w.mesh),
                obt_operation(e, obstacle, 0x30, 1, w.mesh),
                obt_operation(e, obstacle, 0x40, 1, w.mesh),
            ];
            let task = obt_task(e, info);
            obt_task_operations(e, task, &records);
            // The second portal-swap array holds one entry.
            let swap_entries = e.mem.alloc(0xc);
            e.mem.set_u32(swap_entries, info);
            e.mem.set_u32(task + 0x44 + 4, swap_entries);
            e.mem.set_u32(task + 0x44 + 8, 1);
            e.mem.set_u32(task + 0x44 + 0xc, 1);
            vec![task]
        })
        .run()
        .assert_same();
}

#[test]
fn obt_finish() {
    Diff::new(entry!(0x006c_85e0, obstacle::finish(Ptr) -> bool))
        .common()
        .plain(0x006c_85e0)
        .family(&EXTRA_DATA)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            stand_ins(e);
            loc_stubs(e);
            obt_stubs(e);
            let w = world(e);
            let info = loc_info(e, w.mesh, false, 0, &[]);
            e.mem.set_u32(CASE_BLK + 0x88, u32::from(case.word(0) == 3)); // the owner
            let record = obt_operation(e, 0, 0x11, u32::from(case.word(0) != 0), 0);
            let task = obt_task(e, info);
            obt_task_operations(e, task, &[record]);
            e.mem.set_u32(task + 0x1c, w.mesh); // `spSrcMesh`
            e.mem.set_u32(task + 0x20, w.other); // `spNewNavMesh`
            if case.word(0) == 2 {
                // No source mesh: false.
                e.mem.set_u32(task + 0x1c, 0);
            }
            if case.word(0) == 4 {
                // `bPortalModified` set: applied at once.
                e.mem.set_u8(task + 0x54, 1);
                e.mem.set_u32(task + 0x1c, w.mesh);
            }
            if case.word(0) == 1 {
                // No new mesh: false.
                e.mem.set_u32(task + 0x20, 0);
            }
            vec![task]
        })
        .run()
        .assert_same();
}

#[test]
fn obt_array_push_operation() {
    Diff::new(entry!(
        0x006c_8810,
        obstacle::array_push_operation(Ptr, Ptr) -> u32
    ))
    .common()
    .plain(0x006c_8810)
    .by(loc_mesh_branch)
    .family(&EXTRA_DATA)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        stand_ins(e);
        loc_stubs(e);
        obt_stubs(e);
        let obstacle = e.mem.alloc(0x20);
        let value = obt_operation(e, obstacle, 0x21, 1, 0x9000);
        // Case 0: an empty array; case 1: one element, so the push grows.
        let existing = obt_operation(e, obstacle, 0x10, 0, 0);
        let operations = if case.word(0) == 0 {
            obt_operations(e, &[])
        } else {
            obt_operations(e, &[existing])
        };
        vec![operations, value]
    })
    .run()
    .assert_same();
}

#[test]
fn obt_array_remove() {
    Diff::new(entry!(0x006c_8860, obstacle::array_remove(Ptr, u32, bool)))
        .common()
        .plain(0x006c_8860)
        .family(&EXTRA_DATA)
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2]), Input::Flag])
        .setup(|e, case| {
            stand_ins(e);
            loc_stubs(e);
            obt_stubs(e);
            let obstacle = e.mem.alloc(0x20);
            let records = [
                obt_operation(e, obstacle, 0x10, 0, 0),
                obt_operation(e, obstacle, 0x20, 1, 0),
                obt_operation(e, obstacle, 0x30, 0, 0),
                obt_operation(e, obstacle, 0x40, 1, 0),
            ];
            // A large capacity so the shrink test is false for the in-place cases.
            let data = e.mem.alloc(0x10 * 4);
            for (i, r) in records.iter().enumerate() {
                let bytes = e.mem.bytes(*r, 0x10);
                e.mem.write(data + 0x10 * i as u32, &bytes);
            }
            let operations = array(e, data, 4, if case.word(0) == 2 { 0x1000 } else { 4 });
            vec![operations, case.word(1), u32::from(case.word(2) != 0)]
        })
        .run()
        .assert_same();
}

#[test]
fn obt_array_sort() {
    Diff::new(entry!(0x006c_8980, obstacle::array_sort(Ptr, u32)))
        .common()
        .plain(0x006c_8980)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            stand_ins(e);
            loc_stubs(e);
            obt_stubs(e);
            let obstacle = e.mem.alloc(0x20);
            let records = [
                obt_operation(e, obstacle, 0x40, 0, 0),
                obt_operation(e, obstacle, 0x30, 0, 0),
                obt_operation(e, obstacle, 0x21, 0, 0),
                obt_operation(e, obstacle, 0x11, 0, 0),
            ];
            vec![obt_operations(e, &records), 0x006c_7e60]
        })
        .run()
        .assert_same();
}

#[test]
fn obt_operation_assign() {
    Diff::new(entry!(
        0x006c_89e0,
        obstacle::operation_assign(Ptr, Ptr) -> Ptr
    ))
    .common()
    .plain(0x006c_89e0)
    .by(loc_mesh_branch)
    .family(&EXTRA_DATA)
    .inputs(&[Input::Flag])
    .setup(|e, _| {
        stand_ins(e);
        loc_stubs(e);
        obt_stubs(e);
        let obstacle = e.mem.alloc(0x20);
        let other = obt_operation(e, obstacle, 0x21, 1, 0x9000);
        vec![e.mem.alloc(0x10), other]
    })
    .run()
    .assert_same();
}

#[test]
fn obt_array_clear() {
    Diff::new(entry!(0x006c_8a30, obstacle::array_clear(Ptr, bool)))
        .common()
        .plain(0x006c_8a30)
        .family(&EXTRA_DATA)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, case| {
            stand_ins(e);
            loc_stubs(e);
            obt_stubs(e);
            let obstacle = e.mem.alloc(0x20);
            let records = [obt_operation(e, obstacle, 0x10, 0, 0)];
            let operations = if case.word(0) == 0 {
                obt_operations(e, &records)
            } else {
                array(e, 0, 0, 0)
            };
            vec![operations, u32::from(case.word(1) != 0)]
        })
        .run()
        .assert_same();
}

#[test]
fn obt_array_init() {
    Diff::new(entry!(0x006c_8c70, obstacle::array_init(Ptr, u32, u32)))
        .common()
        .plain(0x006c_8c70)
        .by(loc_mesh_branch)
        .family(&EXTRA_DATA)
        .inputs(&[Input::Of(&[0, 4, 8]), Input::Of(&[0, 2])])
        .setup(|e, case| {
            stand_ins(e);
            loc_stubs(e);
            obt_stubs(e);
            // The array's vtable slot 1 allocates the buffer when the capacity is not zero.
            vec![array(e, 0, 0, 0), case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

// ---- batch 23: the PathingRequest base and avoid-node array, the LOS and flee searches ----

/// Scratch words the batch-23 stand-ins read the case's choices from (the `LOG` page `stand_ins`
/// maps).
const CASE0: u32 = LOG + 0x100;

/// Case word `i` (its bits for a float input), zero past the inputs: the batch-23 helpers read a
/// fixed field range whatever the test generated.
fn cw(case: &Case, i: usize) -> u32 {
    case.words().get(i).copied().unwrap_or(0)
}

/// The maps and globals beyond `stand_ins` the batch-23 functions read: the request base's data
/// pages (`0104ef40`, `0119e4bc`, `011f426c`), the flee search's (`01032adc`, `01020758`), and the
/// avoid-node array vtables' allocate slot (vtable slot 4, `VT_FN + 0x10`).
fn req_stand_ins(e: &mut Engine) {
    stand_ins(e);
    for page in [
        0x0104_e000,
        0x0119_e000,
        0x011f_4000,
        0x0103_2000,
        0x0102_0000,
        0x0101_3000,
        0x0101_8000,
        0x0101_2000,
        0x0106_c000,
        0x0106_d000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_u32(0x0101_8bfc, 500.0f32.to_bits()); // the default max distance
    e.mem.set_u32(0x0106_ccd0, f32::MAX.to_bits()); // the avoid nodes' float max
    e.mem.set_u64(0x0101_2060, 0.0f64.to_bits()); // the avoid nodes' zero
    e.mem.set_u32(0x0104_ef40, 0x4110_0000); // 9.0: the default actor radius
    e.mem.set_u32(0x0119_e4bc, 0x4140_0000); // 12.0: the default target radius
    point_at(e, 0x011f_426c, [0, 0, 0]); // the zero point
    e.mem.set_u64(0x0102_90b8, 0.6f64.to_bits()); // the height factor
    e.mem.set_u32(0x0103_2adc, 256.0f32.to_bits()); // the half-distance cap
    e.mem.set_u64(0x0102_0758, 10.0f64.to_bits()); // the goal weight
    e.mem.set_u32(0x0101_6410, 100.0f32.to_bits()); // the minimal-use door cost
    e.mem.set_u32(0x011d_ea3c, 0x0bad_f00d); // the player global
    e.register(VT_FN + 0x10, |e, a| ret(e.mem.alloc(a[1].max(1) * 0x24)));
    // The avoid-node array vtables' slots, each the stand-in for its slot.
    for vt in [
        0x0106_d1e4u32,
        0x0106_d218,
        0x0106_d204,
        0x0106_d1f8,
        0x0106_d1d8,
    ] {
        for slot in (0..0x20u32).step_by(4) {
            e.mem.set_u32(vt + slot, VT_FN + slot);
        }
    }
}

/// The request base's untyped callees, stubbed.
fn req_base_stubs(e: &mut Engine) {
    for a in [
        0x0049_68b0, // NiRefObject ctor
        0x0054_0720, // ActorLockData ctor
        0x0050_2630, // lock data copy
        0x0050_2670, // lock data from actor
        0x004f_f7e0, // PathingLocation dtor body
        0x0049_6910, // NiRefObject dtor body
        0x0084_54f0, // BSSimpleArray release
        0x00aa_1460, // sized operator delete
        0x0040_1030, // operator delete
    ] {
        e.register(a, |_, _| ret(0));
    }
}

/// The `CopyTo` getters and setters that are not family members, stubbed; the float getters answer
/// a float from the case.
fn req_copy_stubs(e: &mut Engine) {
    e.register(0x0048_d150, |e, a| ret(e.mem.u32(a[0] + 8) ^ 0x5a5a));
    e.register(0x006d_3ac0, |_, _| ret(0));
    e.register(0x009a_7c40, |e, _| {
        ret_f(f64::from(f32::from_bits(e.mem.u32(CASE0))))
    });
    e.register(0x0051_b840, |_, _| ret(0));
    e.register(0x006d_3ae0, |_, _| ret(0));
    e.register(0x009b_0bd0, |e, _| {
        ret_f(f64::from(f32::from_bits(e.mem.u32(CASE0 + 4))))
    });
    e.register(0x006d_3b00, |_, _| ret(0));
    e.register(0x006a_7910, |e, a| {
        for i in 0..3u32 {
            e.mem.set_u32(a[1] + 4 * i, e.mem.u32(a[0] + 0x7c + 4 * i));
        }
        ret(a[1])
    });
    e.register(0x006a_78f0, |e, _| {
        ret_f(f64::from(f32::from_bits(e.mem.u32(CASE0 + 8))))
    });
    e.register(0x0051_b860, |e, _| {
        ret_f(f64::from(f32::from_bits(e.mem.u32(CASE0 + 12))))
    });
    e.register(0x006d_61e0, |_, _| ret(0));
    e.register(0x0051_b8e0, |e, _| {
        ret_f(f64::from(f32::from_bits(e.mem.u32(CASE0 + 16))))
    });
}

/// A `PathingRequest`: 0xB0 bytes, the origin and destination locations with vtables, their
/// positions and the flag bytes from the case words.
fn req_request(e: &mut Engine, case: &Case) -> u32 {
    let r = e.mem.alloc(0xc0); // a little past 0xB0: the target member at +0xB0 is set too
    let vt = vtable(e);
    e.mem.set_u32(r + 0xc, vt);
    e.mem.set_u32(r + 0x34, vt);
    point_at(e, r + 0x10, [cw(case, 0), cw(case, 1), cw(case, 2)]);
    point_at(e, r + 0x38, [cw(case, 3), cw(case, 4), cw(case, 5)]);
    e.mem.set_u8(r + 0x34 + 0x26, cw(case, 6) as u8);
    e.mem.set_u8(r + 0x9b, cw(case, 7) as u8);
    e.mem.set_u32(r + 0x68, cw(case, 8));
    e.mem.set_u32(r + 0x74, cw(case, 9));
    r
}

#[test]
fn req_construct() {
    Diff::new(entry!(0x006e_2420, requests::request_construct(Ptr) -> Ptr))
        .common()
        .plain(0x006e_2420)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            req_stand_ins(e);
            req_base_stubs(e);
            e.mem.set_u32(0x0104_ef40, cw(case, 0));
            vec![e.mem.alloc(0xb0)]
        })
        .run()
        .assert_same();
}

#[test]
fn req_default_target_radius() {
    for bits in [0x4140_0000u32, 0x7f80_0001, 0xffc0_0000, 0x3f80_0000] {
        Diff::new(entry!(0x006e_25d0, requests::default_target_radius() -> f32))
            .common()
            .plain(0x006e_25d0)
            .inputs(&[])
            .setup(move |e, _| {
                req_stand_ins(e);
                e.mem.set_u32(0x0119_e4bc, bits);
                vec![]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn req_scalar_delete() {
    Diff::new(entry!(0x006e_25e0, requests::request_scalar_delete(Ptr, u32) -> Ptr))
        .common()
        .plain(0x006e_25e0)
        .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            req_stand_ins(e);
            req_base_stubs(e);
            vec![e.mem.alloc(0xb0), cw(case, 1)]
        })
        .run()
        .assert_same();
}

#[test]
fn req_dtor() {
    Diff::new(entry!(0x006e_2620, requests::request_dtor(Ptr)))
        .common()
        .plain(0x006e_2620)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            req_stand_ins(e);
            req_base_stubs(e);
            vec![e.mem.alloc(0xb0)]
        })
        .run()
        .assert_same();
}

#[test]
fn req_copy_construct() {
    Diff::new(entry!(
        0x006e_26a0,
        requests::request_copy_construct(Ptr, Ptr) -> Ptr
    ))
    .common()
    .plain(0x006e_26a0)
    .inputs(&[Input::Word, Input::Word, Input::Word])
    .setup(|e, case| {
        req_stand_ins(e);
        req_base_stubs(e);
        req_copy_stubs(e);
        e.mem.set_u32(CASE0, cw(case, 0));
        e.mem.set_u32(CASE0 + 4, cw(case, 1));
        let other = req_request(e, case);
        vec![e.mem.alloc(0xb0), other]
    })
    .run()
    .assert_same();
}

#[test]
fn req_copy_to() {
    Diff::new(entry!(0x006e_2750, requests::request_copy_to(Ptr, Ptr)))
        .common()
        .plain(0x006e_2750)
        .inputs(&[
            Input::Word,
            Input::Word,
            Input::Word,
            Input::Of(&[0, 1, 0x7f80_0001]),
        ])
        .setup(|e, case| {
            req_stand_ins(e);
            req_base_stubs(e);
            req_copy_stubs(e);
            e.mem.set_u32(CASE0, cw(case, 3));
            e.mem.set_u32(CASE0 + 4, cw(case, 0));
            e.mem.set_u32(CASE0 + 8, cw(case, 1));
            e.mem.set_u32(CASE0 + 12, cw(case, 2));
            e.mem.set_u32(CASE0 + 16, cw(case, 3));
            let from = req_request(e, case);
            e.mem.set_u32(from + 0x8c, cw(case, 3));
            e.mem.set_u32(from + 0x90, 0x7f80_0002);
            for (i, offset) in (0x98u32..=0xa4).enumerate() {
                e.mem.set_u8(from + offset, i as u8 + 1);
            }
            e.mem.set_u32(from + 0xa8, 0x1234_5678);
            e.mem.set_u8(from + 0xac, 0x77);
            let to = e.mem.alloc(0xb0);
            e.mem.set_u8(to + 0x9a, 0xee);
            vec![from, to]
        })
        .run()
        .assert_same();
}

#[test]
fn req_set_goal_z_delta() {
    Diff::new(entry!(0x006e_2960, requests::set_goal_z_delta(Ptr, f32)))
        .common()
        .plain(0x006e_2960)
        .inputs(&[Input::Word, Input::F32])
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            req_stand_ins(e);
            let this = e.mem.alloc(0xb0);
            e.mem.set_u32(this + 0x70, 0xcccc_cccc);
            vec![this, cw(case, 1)]
        })
        .run()
        .assert_same();
}

#[test]
fn req_set_center() {
    Diff::new(entry!(0x006e_2980, requests::set_center(Ptr, u32, f32)))
        .common()
        .plain(0x006e_2980)
        .inputs(&[Input::Word, Input::Word, Input::Word, Input::F32])
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            req_stand_ins(e);
            let this = e.mem.alloc(0xb0);
            let center = e.mem.alloc(0xc);
            point_at(e, center, [cw(case, 1), cw(case, 2), cw(case, 3)]);
            vec![this, center, cw(case, 3)]
        })
        .run()
        .assert_same();
}

#[test]
fn req_set_lock_data() {
    Diff::new(entry!(0x006e_29b0, requests::set_lock_data(Ptr, u32)))
        .common()
        .plain(0x006e_29b0)
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, case| {
            req_stand_ins(e);
            req_base_stubs(e);
            vec![e.mem.alloc(0xb0), cw(case, 1)]
        })
        .run()
        .assert_same();
}

#[test]
fn req_set_smoothing_randomness() {
    Diff::new(entry!(
        0x006e_29d0,
        requests::set_smoothing_randomness(Ptr, f32)
    ))
    .common()
    .plain(0x006e_29d0)
    .inputs(&[Input::Word, Input::F32])
    .float_sweep(FLOAT_SWEEP)
    .setup(|e, case| {
        req_stand_ins(e);
        vec![e.mem.alloc(0xb0), cw(case, 1)]
    })
    .run()
    .assert_same();
}

/// A vtable of 0x300 slots, each the stand-in for its slot (the actor's virtual slots reach 0x2bc).
fn big_vtable(e: &mut Engine) -> u32 {
    let vt = e.mem.alloc(0x300);
    for off in (0..0x300u32).step_by(4) {
        e.mem.set_u32(vt + off, VT_FN + off);
    }
    vt
}

#[test]
fn req_fill_from_actor() {
    Diff::new(entry!(0x006e_29f0, requests::fill_from_actor(Ptr, u32)))
        .common()
        .plain(0x006e_29f0)
        .inputs(&[Input::Word, Input::Flag, Input::Flag, Input::F32])
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            req_stand_ins(e);
            req_base_stubs(e);
            // The location from the actor: hands out its stack argument.
            e.register(0x006d_cd70, |_, a| ret(a[0]));
            e.register(0x006d_3ae0, |_, _| ret(0));
            e.register(0x008b_e280, |e, _| {
                ret_f(f64::from(f32::from_bits(e.mem.u32(CASE0 + 8))))
            });
            e.register(0x0087_f350, |e, _| ret(e.mem.u32(CASE0 + 12) & 0xff));
            e.register(0x0087_f390, |e, _| ret(e.mem.u32(CASE0 + 16) & 0xff));
            // The actor's process: an object whose +0x30 holds a big-vtable'd object.
            let proc = e.mem.alloc(0x80);
            let proc_vt = big_vtable(e);
            e.mem.set_u32(proc + 0x30, proc_vt);
            e.mem.set_u32(CASE0 + 32, proc);
            e.register(0x0041_81e0, |e, _| ret(e.mem.u32(CASE0 + 32)));
            e.mem.set_u32(CASE0 + 8, cw(case, 3));
            e.mem.set_u32(CASE0 + 12, cw(case, 1));
            e.mem.set_u32(CASE0 + 16, cw(case, 2));
            // The actor's virtual slots: +0x21c (door flag gate), +0x28 (cant open), +0x2bc (heading).
            e.register(VT_FN + 0x21c, |e, _| ret(e.mem.u32(CASE0 + 20) & 1));
            e.register(VT_FN + 0x28, |e, _| ret(e.mem.u32(CASE0 + 24) & 0xff));
            e.register(VT_FN + 0x2bc, |e, _| {
                ret_f(f64::from(f32::from_bits(e.mem.u32(CASE0 + 28))))
            });
            e.mem.set_u32(CASE0 + 20, cw(case, 1));
            e.mem.set_u32(CASE0 + 24, cw(case, 2));
            e.mem.set_u32(CASE0 + 28, cw(case, 3));
            let actor = e.mem.alloc(0x300);
            let actor_vt = big_vtable(e);
            e.mem.set_u32(actor, actor_vt);
            e.mem.set_u32(actor + 4, cw(case, 0)); // the process pointer's source word
            vec![e.mem.alloc(0xb0), actor]
        })
        .run()
        .assert_same();
}

#[test]
fn req_set_lock_data_from_actor() {
    Diff::new(entry!(
        0x006e_2b20,
        requests::set_lock_data_from_actor(Ptr, u32)
    ))
    .common()
    .plain(0x006e_2b20)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        req_stand_ins(e);
        req_base_stubs(e);
        e.register(0x0050_2670, |_, a| ret(a[0]));
        vec![e.mem.alloc(0xb0), cw(case, 1)]
    })
    .run()
    .assert_same();
}

#[test]
fn req_set_cant_open_doors() {
    Diff::new(entry!(0x006e_2b50, requests::set_cant_open_doors(Ptr, u8)))
        .common()
        .plain(0x006e_2b50)
        .inputs(&[Input::Word, Input::Flag])
        .setup(|e, case| {
            req_stand_ins(e);
            let this = e.mem.alloc(0xb0);
            e.mem.set_u32(this + 0x98, 0x1122_3344);
            vec![this, cw(case, 1)]
        })
        .run()
        .assert_same();
}

#[test]
fn req_set_can_swim() {
    Diff::new(entry!(0x006e_2b70, requests::set_can_swim(Ptr, u8)))
        .common()
        .plain(0x006e_2b70)
        .inputs(&[Input::Word, Input::Flag])
        .setup(|e, case| {
            req_stand_ins(e);
            let this = e.mem.alloc(0xb0);
            e.mem.set_u8(this + 0x9d, 7);
            vec![this, cw(case, 1)]
        })
        .run()
        .assert_same();
}

#[test]
fn req_set_can_fly() {
    Diff::new(entry!(0x006e_2b90, requests::set_can_fly(Ptr, u8)))
        .common()
        .plain(0x006e_2b90)
        .inputs(&[Input::Word, Input::Flag])
        .setup(|e, case| {
            req_stand_ins(e);
            let this = e.mem.alloc(0xb0);
            e.mem.set_u8(this + 0x9e, 7);
            vec![this, cw(case, 1)]
        })
        .run()
        .assert_same();
}

#[test]
fn req_set_initial_heading() {
    Diff::new(entry!(0x006e_2bb0, requests::set_initial_heading(Ptr, f32)))
        .common()
        .plain(0x006e_2bb0)
        .inputs(&[Input::Word, Input::F32])
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            req_stand_ins(e);
            let this = e.mem.alloc(0xb0);
            e.mem.set_u8(this + 0xa0, 0);
            vec![this, cw(case, 1)]
        })
        .run()
        .assert_same();
}

#[test]
fn req_print_debug_text() {
    Diff::new(entry!(0x006e_2be0, requests::print_debug_text(Ptr, u32)))
        .common()
        .plain(0x006e_2be0)
        .inputs(&[Input::Word, Input::Of(&[0, 1, 0x4080_0000, 0x7f80_0001])])
        .setup(|e, case| {
            req_stand_ins(e);
            e.register(0x006d_e790, |e, a| {
                e.mem.set_u32(a[1], 0x6162_6364);
                ret(0)
            });
            e.register(VT_FN + 0x14, |_, _| ret(0));
            let this = e.mem.alloc(0xb0);
            let vt = vtable(e);
            e.mem.set_u32(this + 0xc, vt);
            e.mem.set_u32(this + 0x34, vt);
            for (i, offset) in (0x68u32..=0x74).step_by(4).enumerate() {
                e.mem
                    .set_u32(this + offset, cw(case, 0).wrapping_add(i as u32));
            }
            e.mem.set_u32(this + 0x78, cw(case, 1)); // the center radius: 0 skips the center line
            point_at(e, this + 0x7c, [cw(case, 0), cw(case, 1), 0x4000_0000]);
            e.mem.set_u32(this + 0x8c, cw(case, 0));
            e.mem.set_u32(this + 0x90, cw(case, 1));
            for offset in 0x99u32..=0xa4 {
                e.mem
                    .set_u8(this + offset, offset.wrapping_add(cw(case, 0)) as u8);
            }
            e.mem.set_u32(this + 0xa8, cw(case, 0));
            let printer = e.mem.alloc(4);
            let printer_vt = vtable(e);
            e.mem.set_u32(printer, printer_vt);
            vec![this, printer]
        })
        .run()
        .assert_same();
}

#[test]
fn req_create_pathing_request() {
    Diff::new(entry!(
        0x006e_2f80,
        requests::create_pathing_request(u32) -> Ptr
    ))
    .common()
    .plain(0x006e_2f80)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 0xffff_ffff])])
    .setup(|e, case| {
        req_stand_ins(e);
        req_base_stubs(e);
        e.register(0x00aa_13e0, |e, a| {
            if a[0] == 0x9999 {
                ret(0)
            } else {
                ret(e.mem.alloc(a[0].max(1)))
            }
        });
        e.register(0x005b_5e40, |_, _| ret(0));
        e.register(0x006e_4080, |_, _| ret(0)); // the cover request's constructor
        e.register(0x0063_3c90, |_, _| ret(0)); // NiPointer from raw
        e.register(0x0049_f1c0, |_, _| ret(0)); // the ignore/target array ctor
        e.register(0x0043_8660, |_, _| ret(0)); // the unreachable array ctor
        e.mem.set_u32(0x0101_3d84, 500.0f32.to_bits());
        vec![cw(case, 0)]
    })
    .run()
    .assert_same();
}

#[test]
fn req_save_game() {
    Diff::new(entry!(0x006e_3230, requests::request_save_game(Ptr, u32)))
        .common()
        .plain(0x006e_3230)
        .inputs(&[Input::Word, Input::Of(&[0, 2, 3])])
        .setup(|e, case| {
            req_stand_ins(e);
            req_base_stubs(e);
            e.register(0x0086_5e50, |_, _| ret(0));
            e.register(0x0086_5f60, |e, _a| ret(e.mem.u32(CASE0)));
            e.register(0x006d_c890, |_, _| ret(0));
            e.register(VT_FN, |_, _| ret(0)); // the locations' save vcall
            let this = req_request(e, case);
            // The avoid-node array pointer at +0x94: a holder of an array when the case says so.
            let count = cw(case, 1);
            e.mem.set_u32(CASE0, count);
            if count != 0 {
                let data = e.mem.alloc(0x24 * count.max(1));
                let arr = array(e, data, count, count);
                let holder = e.mem.alloc(4);
                e.mem.set_u32(holder, arr);
                e.mem.set_u32(this + 0x94, holder);
            }
            vec![this, e.mem.alloc(0x100)]
        })
        .run()
        .assert_same();
}

#[test]
fn req_load_game() {
    Diff::new(entry!(0x006e_34f0, requests::request_load_game(Ptr, u32)))
        .common()
        .plain(0x006e_34f0)
        .inputs(&[
            Input::Word,
            Input::Of(&[0, 0xd, 0xf, 0x12, 0x14, 0x15, 0x20]),
            Input::Of(&[0, 2]),
        ])
        .setup(|e, case| {
            req_stand_ins(e);
            req_base_stubs(e);
            e.register(0x0086_4980, load_bytes);
            e.register(0x0086_4a60, |e, _| ret(e.mem.u32(CASE0 + 4)));
            e.register(0x00aa_13e0, |e, a| ret(e.mem.alloc(a[0].max(1))));
            e.register(0x006d_adb0, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                ret(a[1])
            });
            e.register(0x006d_c910, |_, _| ret(0));
            e.register(0x0040_f6e0, |_, _| ret(0));
            e.register(0x0040_1970, |_, _| ret(0));
            // The typed 006e3c90/006e3d30 run for real: placement new, memmove, a wide allocate slot.
            e.register(0x006e_6da0, |_, a| ret(if a[1] == 0 { 0 } else { a[1] }));
            e.register(0x00ec_7230, memmove);
            e.register(VT_FN + 4, |e, a| {
                log(e, 4, a[1]);
                ret(e.mem.alloc(a[1].max(1) * 0x24))
            });
            e.register(VT_FN, |e, _| ret(e.mem.u32(CASE0))); // the buffer's version
            e.register(VT_FN + 0x4, |_, _| ret(0)); // the locations' load vcall
            e.mem.set_u32(CASE0, cw(case, 1)); // version
            e.mem.set_u32(CASE0 + 4, cw(case, 2)); // the avoid-node count
            let this = req_request(e, case);
            let buffer = e.mem.alloc(0x100);
            let buffer_vt = vtable(e);
            e.mem.set_u32(buffer, buffer_vt);
            e.mem.write(buffer + 0x40, &[0xa5; 0xc0]);
            vec![this, buffer]
        })
        .run()
        .assert_same();
}

#[test]
fn req_init_load_game() {
    Diff::new(entry!(0x006e_38d0, requests::init_load_game(Ptr, u32)))
        .common()
        .plain(0x006e_38d0)
        .inputs(&[
            Input::Word,
            Input::Of(&[0, 0xd, 0xe, 0x15]),
            Input::Of(&[0, 1, 2, 8]),
        ])
        .setup(|e, case| {
            req_stand_ins(e);
            e.register(0x0093_44a0, |e, _| ret(e.mem.u32(CASE0 + 8)));
            e.register(0x0096_11e0, |e, _| ret(e.mem.u32(CASE0 + 12)));
            e.register(0x0067_80e0, |e, _| ret(e.mem.u32(CASE0 + 16)));
            e.register(VT_FN, |e, _| ret(e.mem.u32(CASE0))); // version
            e.register(VT_FN + 0xc, |e, _| ret(e.mem.u32(CASE0 + 4))); // the buffer's actor
            e.mem.set_u32(CASE0, cw(case, 1)); // version
            e.mem.set_u32(CASE0 + 4, cw(case, 0)); // actor
            e.mem.set_u32(CASE0 + 8, 0x5000); // package
            e.mem.set_u32(CASE0 + 12, cw(case, 2)); // package type
            e.mem.set_u32(CASE0 + 16, 0x0bad_f00d); // target
            let this = e.mem.alloc(0xb0);
            e.mem.set_u8(this + 0x9f, 0xcc);
            let buffer = e.mem.alloc(0x40);
            let buffer_vt = vtable(e);
            e.mem.set_u32(buffer, buffer_vt);
            vec![this, buffer]
        })
        .run()
        .assert_same();
}

#[test]
fn req_avoid_array_derived_new() {
    Diff::new(entry!(
        0x006e_3850,
        requests::avoid_array_derived_new(Ptr) -> Ptr
    ))
    .common()
    .plain(0x006e_3850)
    .inputs(&[Input::Word])
    .setup(|e, _| {
        req_stand_ins(e);
        req_base_stubs(e);
        vec![e.mem.alloc(0x18)]
    })
    .run()
    .assert_same();
}

#[test]
fn req_avoid_array_derived_delete() {
    Diff::new(entry!(
        0x006e_3880,
        requests::avoid_array_derived_delete(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006e_3880)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        req_stand_ins(e);
        req_base_stubs(e);
        vec![e.mem.alloc(0x18), cw(case, 1)]
    })
    .run()
    .assert_same();
}

#[test]
fn req_avoid_array_derived_dtor() {
    Diff::new(entry!(0x006e_38b0, requests::avoid_array_derived_dtor(Ptr)))
        .common()
        .plain(0x006e_38b0)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            req_stand_ins(e);
            req_base_stubs(e);
            vec![e.mem.alloc(0x18)]
        })
        .run()
        .assert_same();
}

#[test]
fn req_avoid_array_new() {
    Diff::new(entry!(0x006e_3960, requests::avoid_array_new(Ptr) -> Ptr))
        .common()
        .plain(0x006e_3960)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            req_stand_ins(e);
            req_base_stubs(e);
            vec![e.mem.alloc(0x18)]
        })
        .run()
        .assert_same();
}

#[test]
fn req_avoid_array_dtor() {
    Diff::new(entry!(0x006e_39d0, requests::avoid_array_dtor(Ptr)))
        .common()
        .plain(0x006e_39d0)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            req_stand_ins(e);
            req_base_stubs(e);
            vec![e.mem.alloc(0x18)]
        })
        .run()
        .assert_same();
}

#[test]
fn req_scalar_delete_3a50() {
    Diff::new(entry!(0x006e_3a50, requests::scalar_delete_3a50(Ptr, u32) -> Ptr))
        .common()
        .plain(0x006e_3a50)
        .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            req_stand_ins(e);
            req_base_stubs(e);
            vec![e.mem.alloc(0x18), cw(case, 1)]
        })
        .run()
        .assert_same();
}

#[test]
fn req_avoid_array_base_new() {
    Diff::new(entry!(
        0x006e_3a80,
        requests::avoid_array_base_new(Ptr) -> Ptr
    ))
    .common()
    .plain(0x006e_3a80)
    .inputs(&[Input::Word])
    .setup(|e, _| {
        req_stand_ins(e);
        vec![e.mem.alloc(0x10)]
    })
    .run()
    .assert_same();
}

#[test]
fn req_avoid_array_base_dtor() {
    Diff::new(entry!(0x006e_3ab0, requests::avoid_array_base_dtor(Ptr)))
        .common()
        .plain(0x006e_3ab0)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            req_stand_ins(e);
            e.register(0x0084_54f0, |_, _| ret(0));
            vec![e.mem.alloc(0x10)]
        })
        .run()
        .assert_same();
}

#[test]
fn req_avoid_array_set_size() {
    Diff::new(entry!(
        0x006e_3ad0,
        requests::avoid_array_set_size(Ptr, u32, u8)
    ))
    .common()
    .plain(0x006e_3ad0)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 7, 8, 9, 16, 32]),
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, case| {
        req_stand_ins(e);
        for a in [0x0072_ba80, 0x0084_54f0] {
            e.register(a, |_, _| ret(0));
        }
        // The typed 006e3c90/006e3d30 run for real: placement new answers its slot, memmove copies.
        e.register(0x006e_6da0, |_, a| ret(if a[1] == 0 { 0 } else { a[1] }));
        e.register(0x00ec_7230, memmove);
        // The allocate slot (byte 4) hands out room for the 0x24-byte nodes.
        e.register(VT_FN + 4, |e, a| {
            log(e, 4, a[1]);
            ret(e.mem.alloc(a[1].max(1) * 0x24))
        });
        let size = cw(case, 0);
        let capacity = if cw(case, 1) & 1 != 0 { 0 } else { 8 };
        // With no reservation there is nothing used, so the construct count `size - used` in the
        // grow branch never wraps; with a reservation, a small size takes the shrink branch.
        let used = if cw(case, 1) & 2 != 0 || capacity == 0 {
            0
        } else {
            4
        };
        let data = e.mem.alloc(0x24 * 40);
        let this = array(e, data, used, capacity);
        vec![this, size, cw(case, 2)]
    })
    .run()
    .assert_same();
}

#[test]
fn req_avoid_array_allocate() {
    Diff::new(entry!(
        0x006e_3c10,
        requests::avoid_array_allocate(Ptr, u32) -> u32
    ))
    .common()
    .plain(0x006e_3c10)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 0x100])])
    .setup(|e, case| {
        req_stand_ins(e);
        e.register(0x0040_1000, |e, a| ret(e.mem.alloc(a[0].max(4))));
        vec![e.mem.alloc(0x10), cw(case, 1)]
    })
    .run()
    .assert_same();
}

#[test]
fn req_avoid_array_reallocate() {
    Diff::new(entry!(
        0x006e_3c40,
        requests::avoid_array_reallocate(Ptr, u32, u32) -> u32
    ))
    .common()
    .plain(0x006e_3c40)
    .inputs(&[Input::Word, Input::Word, Input::Of(&[0, 1, 3])])
    .setup(|e, case| {
        req_stand_ins(e);
        e.register(0x0042_f5d0, |_, a| ret(a[0]));
        vec![e.mem.alloc(0x10), cw(case, 1), cw(case, 2)]
    })
    .run()
    .assert_same();
}

#[test]
fn req_avoid_array_base_scalar_delete() {
    Diff::new(entry!(
        0x006e_3c60,
        requests::avoid_array_base_scalar_delete(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x006e_3c60)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        req_stand_ins(e);
        e.register(0x0084_54f0, |_, _| ret(0));
        e.register(0x0040_1030, |_, _| ret(0));
        vec![e.mem.alloc(0x10), cw(case, 1)]
    })
    .run()
    .assert_same();
}

#[test]
fn req_avoid_array_init() {
    Diff::new(entry!(
        0x006e_3de0,
        requests::avoid_array_init(Ptr, u32, u32)
    ))
    .common()
    .plain(0x006e_3de0)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 4]), Input::Of(&[0, 1, 3])])
    .setup(|e, case| {
        req_stand_ins(e);
        // The typed 006e3c90 runs for real: placement new answers its slot.
        e.register(0x006e_6da0, |_, a| ret(if a[1] == 0 { 0 } else { a[1] }));
        // The allocate slot (byte 4) hands out room for the 0x24-byte nodes.
        e.register(VT_FN + 4, |e, a| {
            log(e, 4, a[1]);
            ret(e.mem.alloc(a[1].max(1) * 0x24))
        });
        let this = array(e, 0, 0, 0);
        e.mem.set_u32(this + 4, 0xdead_beef);
        e.mem.set_u32(this + 8, 0xfeed_face);
        e.mem.set_u32(this + 0xc, 0xcafe_f00d);
        vec![this, cw(case, 1), cw(case, 2)]
    })
    .run()
    .assert_same();
}

// ---- batch 23: the NavMeshSearchLOS and NavMeshSearchFlee searches ----

/// A fake navmesh for the node-key getter: the word at +0xC is the form id.
fn slos_mesh(e: &mut Engine, id: u32) -> u32 {
    let m = e.mem.alloc(0x10);
    e.mem.set_u32(m + 0xc, id);
    m
}

/// A `NavMeshSearchLOS`: 0x20A0 bytes, the request, the LOS map holder, the goal flag and the
/// start/goal nodes from the case.
fn slos_search(e: &mut Engine, case: &Case, w: &World) -> u32 {
    let s = e.mem.alloc(0x20a0);
    let request = req_request(e, case);
    e.mem.set_u32(s + 0x2058, request);
    // The LOS map holder at +0x2070 points at a map: an inner lookup object at +8 whose +0x10 is
    // the score base, a byte buffer at +0x18 and the count at +0x2c.
    let inner = e.mem.alloc(0x20);
    e.mem.set_u32(inner + 0x10, 0);
    let buffer = e.mem.alloc(0x100);
    for i in 0..0x100u32 {
        e.mem.set_u8(buffer + i, cw(case, 2) as u8);
    }
    let map = e.mem.alloc(0x40);
    e.mem.set_u32(map + 8, inner);
    e.mem.set_u32(map + 0x18, buffer);
    e.mem.set_u32(map + 0x2c, 0x100);
    let holder = e.mem.alloc(4);
    e.mem.set_u32(holder, map);
    e.mem.set_u32(s + 0x2070, holder);
    // The goal node when the case's word 3 says so.
    e.mem.set_u8(s + 0x2074, cw(case, 3) as u8 & 1);
    if cw(case, 3) & 1 != 0 {
        e.mem.set_u32(s + 0x2078, w.mesh);
        e.mem.set_u16(s + 0x2078 + 4, (cw(case, 4) & 3) as u16);
        point_at(e, s + 0x2078 + 8, [ONE, TWO, HALF]);
    }
    // The start node.
    e.mem.set_u32(s + 0x205c, w.mesh);
    e.mem.set_u16(s + 0x205c + 4, (cw(case, 4) & 3) as u16);
    point_at(e, s + 0x205c + 8, [TEN, TEN, TEN]);
    s
}

/// A search node: cost, heuristic, navmesh, triangle, center.
fn slos_node(e: &mut Engine, case: &Case, w: &World) -> u32 {
    let n = e.mem.alloc(0x28);
    e.mem.set_u32(n, cw(case, 5)); // fCost
    e.mem.set_u32(n + 4, cw(case, 6)); // fHeuristic
    e.mem.set_u32(n + 8, w.mesh);
    e.mem.set_u16(n + 0xc, (cw(case, 4) & 3) as u16);
    point_at(e, n + 0x10, [cw(case, 7), cw(case, 8), cw(case, 9)]);
    n
}

#[test]
fn slos_set_node_data() {
    Diff::new(entry!(
        0x006a_ac10,
        los::los_set_node_data(Ptr, Ptr, u32, u32)
    ))
    .common()
    .plain(0x006a_ac10)
    .translation_calls_plainly(&[0x0068_f1d0, 0x0068_f200, 0x0068_f2c0])
    .allow_nan_payloads() // 004579e0 picks another NaN than the x87
    .float_ulps(1) // the typed length rounds to f32 where the exe keeps the sqrt ST0 wider
    .inputs(&[
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Of(&[0, 1, 2, 3]),
        Input::Flag,
    ])
    .setup(|e, case| {
        let w = world(e);
        let this = slos_search(e, case, &w);
        let node = e.mem.alloc(0x28);
        vec![this, node, w.mesh, cw(case, 3)]
    })
    .run()
    .assert_same();
}

/// The stand-ins of `los_build_node_path`'s foreign callees, reading the choices from `CASE0`.
fn slos_build_stubs(e: &mut Engine) {
    // The LOS map constructor's callees: the ref-object ctor, the table allocate, the memset.
    e.register(0x0049_68b0, |_, _| ret(0));
    e.register(0x00aa_1070, |e, a| ret(e.mem.alloc(a[0].max(4))));
    e.register(0x0040_3d30, |e, a| {
        e.mem.write(a[0], &vec![0u8; a[2] as usize]);
        ret(a[0])
    });
    // The request's target holder: an object the word at +0 holds.
    e.register(0x0098_4230, |_, a| ret(a[0] + 0xb0)); // the address of the member at +0xB0
    e.register(0x00aa_13e0, |e, a| {
        if e.mem.u32(CASE0 + 20) == 0 {
            ret(0)
        } else {
            ret(e.mem.alloc(a[0].max(1)))
        }
    });
    e.register(0x0050_8050, |e, _| {
        ret_f(f64::from(f32::from_bits(e.mem.u32(CASE0 + 24))))
    });
    e.register(0x0066_b0d0, |_, _| ret(0));
    e.register(0x006e_07a0, |_, _| ret(0));
    e.register(0x0048_d150, |_, a| ret(a[0] + 0xc));
    e.register(0x005c_3420, |e, a| {
        for i in 0..3u32 {
            e.mem.set_u32(a[1] + 4 * i, e.mem.u32(a[0] + 4 + 4 * i));
        }
        ret(a[1])
    });
    e.register(0x006a_7c90, |_, _| ret(0));
    e.register(0x006d_d6f0, |e, _| ret(e.mem.u32(CASE0 + 28) & 1));
    e.register(0x004a_8f20, |e, a| {
        ret((a[0] & 0xff) & e.mem.u32(CASE0 + 32))
    });
    e.register(0x006a_7d60, |e, _| ret(e.mem.u32(CASE0 + 36) & 1));
    e.register(0x004f_f7e0, |_, _| ret(0));
    // For the goal-node resolution: not formless, and a holder-new that stores its object.
    e.register(0x0068_f320, |_, _| ret(0));
    e.register(0x0046_4ff0, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(a[1])
    });
}

#[test]
fn slos_build_node_path() {
    Diff::new(entry!(
        0x006a_a780,
        los::los_build_node_path(Ptr, u32, Ptr, u32, u32) -> bool
    ))
    .common()
    .family(&engine_typed::extra_data::EXTRA_DATA)
    .plain(0x006a_a780)
    .translation_calls_plainly(&[0x0068_f1d0, 0x0068_f200, 0x0068_f2c0])
    .allow_nan_payloads() // 004579e0 picks another NaN than the x87
    .float_ulps(1) // the typed length rounds to f32 where the exe keeps the sqrt ST0 wider
    .ignore_calls(&[0x0042_fd70]) // typed navmesh_ptr_null stores 0 itself; the translation calls this
    .local_at(0x0046_4ff0, 0, 4)
    .local_at(0x0042_f4c0, 1, 4)
    .local_at(0x0042_fa40, 0, 4)
    .inputs(&[
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 0x7f80_0001]),
    ])
    .setup(|e, case| {
        req_stand_ins(e);
        let w = world(e);
        slos_build_stubs(e);
        let this = slos_search(e, case, &w);
        // The request's target member at +0xb0: an object whose location sits at +0x1c, or null.
        let request = e.mem.u32(this + 0x2058);
        let target = e.mem.alloc(0x30);
        e.mem.set_u32(target, 0x1234_5678);
        point_at(e, target + 0x20, [ONE, TWO, HALF]); // the position at +0x1c + 4
        e.mem.set_u32(
            request + 0xb0,
            if cw(case, 3) & 1 != 0 { 0 } else { target },
        );
        e.mem.set_u32(CASE0 + 20, cw(case, 4)); // allocate ok?
        e.mem.set_u32(CASE0 + 24, cw(case, 7)); // the target's float
        e.mem.set_u32(CASE0 + 28, cw(case, 5)); // resolve ok?
        e.mem.set_u32(CASE0 + 32, 0xff);
        e.mem.set_u32(CASE0 + 36, cw(case, 6)); // search found?
        let start = e.mem.alloc(0x20);
        e.mem.set_u32(start, w.mesh);
        e.mem.set_u16(start + 4, (cw(case, 2) & 3) as u16);
        point_at(e, start + 8, [ONE, ONE, ONE]);
        // The goal location for the resolve: world info, a triangle.
        let goal_loc = e.mem.alloc(0x28);
        e.mem.set_u32(goal_loc + 0x10, w.info);
        e.mem.set_u16(goal_loc + 0x24, 1);
        let goal_vt = vtable(e);
        e.mem.set_u32(request + 0x34, goal_vt);
        // `006a9540` answers the destination (+0x34); give it the goal location's fields.
        point_at(e, request + 0x38, [TWO, TWO, TWO]);
        vec![this, request, start, cw(case, 0), cw(case, 1)]
    })
    .run()
    .assert_same();
}

/// The stand-ins of the LOS `GetNodeConnections`'s foreign callees.
fn slos_conn_stubs(e: &mut Engine) {
    e.register(0x006e_2050, |e, _| ret(e.mem.u32(CASE0 + 40) & 1)); // the map covers the navmesh?
    e.register(0x0073_cb80, |e, _| ret(e.mem.u32(CASE0 + 44) & 0xff)); // bCantOpenDoors
    e.register(0x0069_9af0, |e, _a| ret(e.mem.u32(CASE0 + 48))); // the closed door info
    e.register(0x0048_39c0, |_, a| ret(a[0] ^ 0x100)); // the door's lock
    e.register(0x0050_1d20, |_, _| ret(0));
    e.register(0x0050_1e50, |_, _| ret(0));
    e.register(0x0050_2450, |e, _| ret(e.mem.u32(CASE0 + 52) & 1)); // can unlock?
    e.register(0x0051_8000, |e, _| ret(e.mem.u32(CASE0 + 56) & 1)); // minimal use?
    e.register(0x0097_9260, |e, _| {
        ret_f(f64::from(f32::from_bits(e.mem.u32(CASE0 + 60))))
    }); // range
    e.register(0x0040_3e20, |_, _| ret(CASE0 + 64)); // the setting's value address
    e.register(0x004a_0c10, |_, _| ret(0));
    e.register(0x0040_4010, |e, a| {
        let x = f64::from(f32::from_bits(e.mem.u32(CASE0 + 72)));
        let y = f64::from(f32::from_bits(a[1]));
        ret_f(x.max(y))
    });
    e.register(0x006a_7e00, |e, a| {
        let status = e.mem.u32(CASE0 + 76);
        if status <= 1 {
            let node = e.mem.alloc(0x28);
            e.mem.set_u32(a[3], node);
        }
        ret(status)
    });
    e.register(0x007c_b2e0, |_, _| ret(0));
}

#[test]
fn slos_get_node_connections() {
    Diff::new(entry!(
        0x006a_acb0,
        los::los_get_node_connections(Ptr, Ptr, Ptr) -> bool
    ))
    .common()
    .family(&engine_typed::extra_data::EXTRA_DATA)
    .plain(0x006a_acb0)
    .translation_calls_plainly(&[0x0068_f1d0, 0x0068_f200, 0x0068_f2c0])
    .allow_nan_payloads() // 004579e0 picks another NaN than the x87
    .float_ulps(1) // the typed length rounds to f32 where the exe keeps the sqrt ST0 wider
    .inputs(&[
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 0x4120_0000]),
    ])
    .setup(|e, case| {
        let w = world(e);
        slos_conn_stubs(e);
        let this = slos_search(e, case, &w);
        let node = slos_node(e, case, &w);
        let conn_data = e.mem.alloc(0x40);
        let connections = array(e, conn_data, 0, 4);
        e.mem.set_u32(CASE0 + 40, cw(case, 4));
        e.mem.set_u32(CASE0 + 44, cw(case, 5));
        e.mem.set_u32(CASE0 + 48, 0x8000);
        e.mem.set_u32(CASE0 + 52, cw(case, 6));
        e.mem.set_u32(CASE0 + 56, cw(case, 7));
        e.mem.set_u32(CASE0 + 60, cw(case, 8));
        e.mem.set_u32(CASE0 + 64, 0x4120_0000); // the setting float: 10.0
        e.mem.set_u32(CASE0 + 68, cw(case, 8));
        e.mem.set_u32(CASE0 + 72, 0x3f80_0000);
        e.mem.set_u32(CASE0 + 76, cw(case, 3) & 3); // GetOrCreateAStarNode's status
        vec![this, node, connections]
    })
    .run()
    .assert_same();
}

#[test]
fn slos_is_goal_node() {
    Diff::new(entry!(0x006a_b180, los::los_is_goal_node(Ptr, Ptr) -> bool))
        .common()
        .plain(0x006a_b180)
        .translation_calls_plainly(&[0x0068_f1d0, 0x0068_f200, 0x0068_f2c0])
        .allow_nan_payloads() // 004579e0 picks another NaN than the x87
        .float_ulps(1) // the typed length rounds to f32 where the exe keeps the sqrt ST0 wider
        .inputs(&[
            Input::Word,
            Input::Word,
            Input::Of(&[0x80, 0x7f, 0x05, 0xff]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 0x7f80_0001]),
        ])
        .setup(|e, case| {
            let w = world(e);
            e.register(0x0064_4a50, |e, _| {
                ret_f(f64::from(f32::from_bits(e.mem.u32(CASE0 + 80))))
            }); // distance
            e.register(0x0041_3f40, |_, a| ret(a[0] + 8));
            e.mem.set_u32(CASE0 + 80, cw(case, 5));
            let this = slos_search(e, case, &w);
            // The node on a fake mesh with an odd form id, so the map lookup finds the score.
            let fake = slos_mesh(e, 0x2a);
            let node = e.mem.alloc(0x28);
            e.mem.set_u32(node + 8, fake);
            e.mem.set_u16(node + 0xc, cw(case, 3) as u16);
            point_at(e, node + 0x10, [cw(case, 0), cw(case, 1), ONE]);
            // The request's points array (+0x94 -> holder -> array), when the case says so.
            let request = e.mem.u32(this + 0x2058);
            if cw(case, 4) & 1 != 0 {
                let pt = point(e, [ONE, TWO, HALF]);
                let points = array(e, pt, 1, 1);
                let holder = e.mem.alloc(4);
                e.mem.set_u32(holder, points);
                e.mem.set_u32(request + 0x94, holder);
            }
            vec![this, node]
        })
        .run()
        .assert_same();
}

/// A `NavMeshSearchFlee`: 0x2090 bytes, the request, the avoid centre, the bound and the goal
/// flag from the case.
fn sflee_search(e: &mut Engine, case: &Case) -> u32 {
    let s = e.mem.alloc(0x2090);
    let request = e.mem.alloc(0xb4);
    let vt = vtable(e);
    e.mem.set_u32(request + 0xc, vt);
    e.mem.set_u32(request + 0x34, vt);
    point_at(e, request + 0x10, [ONE, TWO, HALF]);
    point_at(e, request + 0x38, [FOUR, EIGHT, TWO]);
    e.mem.set_u8(request + 0x34 + 0x26, cw(case, 3) as u8);
    e.mem.set_u8(request + 0x9b, cw(case, 4) as u8);
    e.mem.set_u32(request + 0x68, cw(case, 5));
    e.mem.set_u32(request + 0xb0, cw(case, 6)); // fMinFleeDistance
    e.mem.set_u32(s + 0x2058, request);
    point_at(e, s + 0x2070, [ONE, TWO, HALF]); // the avoid-node centre (real floats: no NaN into the sqrt)
    e.mem.set_u32(s + 0x207c, cw(case, 7));
    e.mem.set_u8(s + 0x2080, cw(case, 8) as u8 & 1);
    point_at(e, s + 0x2084, [TEN, TEN, TEN]);
    s
}

/// An `AStarNode<NavMeshSearchNode, NavMeshSearchLink>`: 0x3C bytes.
fn sflee_node(e: &mut Engine, case: &Case, w: &World) -> u32 {
    let n = e.mem.alloc(0x3c);
    e.mem.set_u32(n, cw(case, 9)); // fCost
    e.mem.set_u32(n + 8, w.mesh);
    e.mem.set_u16(n + 0xc, (cw(case, 3) & 3) as u16);
    point_at(e, n + 0x10, [ONE, TWO, HALF]); // real floats: no NaN into the sqrt
    n
}

/// The flee search's foreign callees, reading the choices from `CASE0`.
fn sflee_stubs(e: &mut Engine) {
    e.register(0x0048_d150, |_, a| ret(a[0] + 0xc));
    e.register(0x005c_3420, |e, a| {
        for i in 0..3u32 {
            e.mem.set_u32(a[1] + 4 * i, e.mem.u32(a[0] + 4 + 4 * i));
        }
        ret(a[1])
    });
    e.register(0x006d_c9f0, |_, _| ret(0));
    e.register(0x006a_7c90, |e, _| {
        let node = e.mem.alloc(0x3c);
        ret(node)
    });
    e.register(0x006a_7d60, |e, _| ret(e.mem.u32(CASE0 + 84) & 1)); // Search
    e.register(0x0076_b610, |e, a| ret(u32::from(e.mem.u32(a[0] + 8) == 0))); // array empty?
    e.register(0x006b_31a0, |e, a| ret(e.mem.u32(a[0] + 4))); // the path's last element
    e.register(0x0040_ebd0, |_, a| {
        ret_f(f64::from(f32::from_bits(a[0])).min(f64::from(f32::from_bits(a[1]))))
    });
    e.register(0x0053_30e0, |e, a| {
        let v = e.mem.f32(a[0]);
        let lo = a[1];
        let hi = a[2];
        let v = v.max(f32::from_bits(lo)).min(f32::from_bits(hi));
        e.mem.set_f32(a[0], v);
        ret(0)
    });
    e.register(0x004a_0c10, |_, _| ret(0));
    e.register(0x00ec_7595, |_, a| {
        ret(u32::from(
            f64::from_bits((u64::from(a[1]) << 32) | u64::from(a[0])).is_finite(),
        ))
    });
    e.register(0x0073_cb80, |e, _| ret(e.mem.u32(CASE0 + 88) & 0xff));
    e.register(0x0069_9af0, |e, _| ret(e.mem.u32(CASE0 + 92)));
    e.register(0x0048_39c0, |_, a| ret(a[0] ^ 0x100));
    e.register(0x0050_1d20, |_, _| ret(0));
    e.register(0x0050_1e50, |_, _| ret(0));
    e.register(0x0050_2450, |e, _| ret(e.mem.u32(CASE0 + 96) & 1));
    e.register(0x0051_8000, |e, _| ret(e.mem.u32(CASE0 + 100) & 1));
    e.register(0x0040_3e20, |_, _| ret(CASE0 + 104));
    e.register(0x0040_4010, |_, a| {
        ret_f(f64::from(f32::from_bits(a[0])).max(f64::from(f32::from_bits(a[1]))))
    });
    e.register(0x006a_7e00, |e, a| {
        let status = e.mem.u32(CASE0 + 112);
        if status <= 1 {
            let node = e.mem.alloc(0x3c);
            e.mem.set_u32(a[3], node);
        }
        ret(status)
    });
    e.register(0x007c_b2e0, |_, _| ret(0));
    e.register(0x0099_62d0, |e, a| ret(e.mem.u32(a[0] + 0x2050)));
    e.register(0x0068_f320, |_, _| ret(0));
    e.register(0x0046_4ff0, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(a[1])
    });
}

#[test]
fn sflee_build_node_path() {
    Diff::new(entry!(
        0x006a_92e0,
        pathing::search_flee::flee_build_node_path(
            Ptr<pathing::search_flee::NavMeshSearchFlee>,
            Ptr,
            Ptr,
            Ptr,
            u32,
        ) -> bool
    ))
    .common()
    .family(&engine_typed::extra_data::EXTRA_DATA)
    .plain(0x006a_92e0)
    .translation_calls_plainly(&[0x0068_f1d0, 0x0068_f200, 0x0068_f2c0])
    .allow_nan_payloads() // 004579e0 picks another NaN than the x87
    .float_ulps(1) // the typed length rounds to f32 where the exe keeps the sqrt ST0 wider
    .inputs(&[
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 0x7f80_0001]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        let w = world(e);
        req_stand_ins(e);
        sflee_stubs(e);
        let this = sflee_search(e, case);
        let request = e.mem.u32(this + 0x2058);
        // The avoid nodes array at +0x94 when the case says so.
        if cw(case, 3) & 1 != 0 {
            let arr_data = e.mem.alloc(0x40);
            let arr = array(e, arr_data, 1, 1);
            let holder = e.mem.alloc(4);
            e.mem.set_u32(holder, arr);
            e.mem.set_u32(request + 0x94, holder);
        }
        e.mem.set_u32(CASE0 + 84, cw(case, 4)); // Search found?
        let start = e.mem.alloc(0x20);
        e.mem.set_u32(start, w.mesh);
        e.mem.set_u16(start + 4, (cw(case, 5) & 3) as u16);
        point_at(e, start + 8, [ONE, ONE, ONE]);
        let path_data = e.mem.alloc(0x40);
        let path = array(e, path_data, cw(case, 7), 4);
        vec![this, request, start, path, cw(case, 0)]
    })
    .run()
    .assert_same();
}

#[test]
fn sflee_set_node_data() {
    Diff::new(entry!(
        0x006a_9580,
        pathing::search_flee::flee_set_node_data(
            Ptr<pathing::search_flee::NavMeshSearchFlee>,
            Ptr<pathing::search_flee::AStarNode>,
            Ptr,
            u16,
        )
    ))
    .common()
    .plain(0x006a_9580)
    .translation_calls_plainly(&[0x0068_f1d0, 0x0068_f200, 0x0068_f2c0])
    .allow_nan_payloads() // 004579e0 picks another NaN than the x87
    .float_ulps(1) // the typed length rounds to f32 where the exe keeps the sqrt ST0 wider
    .inputs(&[
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0x3f80_0000, 0x4120_0000, 0xc120_0000, 0x7f7f_ffff]),
    ])
    .setup(|e, case| {
        let w = world(e);
        req_stand_ins(e);
        sflee_stubs(e);
        let this = sflee_search(e, case);
        e.mem.set_u32(CASE0 + 108, 0x4120_0000);
        let node = e.mem.alloc(0x3c);
        vec![this, node, w.mesh, cw(case, 3) & 0xffff]
    })
    .run()
    .assert_same();
}

#[test]
fn sflee_get_node_connections() {
    Diff::new(entry!(
        0x006a_9620,
        pathing::search_flee::flee_get_node_connections(
            Ptr<pathing::search_flee::NavMeshSearchFlee>,
            Ptr<pathing::search_flee::AStarNode>,
            Ptr,
        ) -> bool
    ))
    .common()
    .family(&engine_typed::extra_data::EXTRA_DATA)
    .plain(0x006a_9620)
    .translation_calls_plainly(&[0x0068_f1d0, 0x0068_f200, 0x0068_f2c0])
    .allow_nan_payloads() // 004579e0 picks another NaN than the x87
    .float_ulps(1) // the typed length rounds to f32 where the exe keeps the sqrt ST0 wider
    .inputs(&[
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::F32,
    ])
    .float_sweep(FLOAT_SWEEP)
    .setup(|e, case| {
        let w = world(e);
        req_stand_ins(e);
        sflee_stubs(e);
        let this = sflee_search(e, case);
        let node = sflee_node(e, case, &w);
        let list_data = e.mem.alloc(0x40);
        let list = array(e, list_data, 0, 4);
        let request = e.mem.u32(this + 0x2058);
        if cw(case, 4) & 1 != 0 {
            let arr_data = e.mem.alloc(0x40);
            let arr = array(e, arr_data, 1, 1);
            let holder = e.mem.alloc(4);
            e.mem.set_u32(holder, arr);
            e.mem.set_u32(request + 0x94, holder);
        }
        e.mem.set_u32(CASE0 + 88, cw(case, 5));
        e.mem.set_u32(CASE0 + 92, 0x8000);
        e.mem.set_u32(CASE0 + 96, cw(case, 6));
        e.mem.set_u32(CASE0 + 100, cw(case, 7));
        e.mem.set_u32(CASE0 + 104, 0x4120_0000); // the radius setting: 10.0
        e.mem.set_u32(CASE0 + 108, cw(case, 8));
        e.mem.set_u32(CASE0 + 112, cw(case, 3) & 3); // GetOrCreateAStarNode's status
        vec![this, node, list]
    })
    .run()
    .assert_same();
}

#[test]
fn sflee_is_goal_node() {
    Diff::new(entry!(
        0x006a_9a70,
        pathing::search_flee::flee_is_goal_node(
            Ptr<pathing::search_flee::NavMeshSearchFlee>,
            Ptr<pathing::search_flee::AStarNode>,
        ) -> bool
    ))
    .common()
    .family(&engine_typed::extra_data::EXTRA_DATA)
    .plain(0x006a_9a70)
    .translation_calls_plainly(&[0x0068_f1d0, 0x0068_f200, 0x0068_f2c0])
    .allow_nan_payloads() // 004579e0 picks another NaN than the x87
    .float_ulps(1) // the typed length rounds to f32 where the exe keeps the sqrt ST0 wider
    .local_at(0x0046_4ff0, 0, 4)
    .local_at(0x0042_f4c0, 1, 4)
    .local_at(0x0042_fa40, 0, 4)
    .inputs(&[
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 0x7f80_0001]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        let w = world(e);
        req_stand_ins(e);
        sflee_stubs(e);
        let this = sflee_search(e, case);
        let node = sflee_node(e, case, &w);
        let request = e.mem.u32(this + 0x2058);
        // The destination location resolves to the mesh when the case says so.
        if cw(case, 3) & 1 != 0 {
            e.mem.set_u32(request + 0x34 + 0x10, w.info);
            e.mem.set_u16(request + 0x34 + 0x24, 1);
        }
        if cw(case, 4) & 1 != 0 {
            let arr_data = e.mem.alloc(0x40);
            let arr = array(e, arr_data, 1, 1);
            let holder = e.mem.alloc(4);
            e.mem.set_u32(holder, arr);
            e.mem.set_u32(request + 0x94, holder);
        }
        e.mem.set_u32(CASE0 + 108, cw(case, 6));
        // The search's word at +0x2050: the node under test when the case says so.
        if cw(case, 7) & 1 != 0 {
            e.mem.set_u32(this + 0x2050, node);
        }
        vec![this, node]
    })
    .run()
    .assert_same();
}

/// A single slice of inputs (a convenience for `.inputs(&inputs1(&[...]))`).
fn inputs1(parts: &[Input]) -> Vec<Input> {
    parts.to_vec()
}

// ---- batch 24a: the pathfind unit's dispatch, solvers, cover, points, paths and queries ----

// ---- pathfind_dispatch ----

fn scope_stubs(e: &mut Engine) {
    e.register_double(0x0040_4eb0, |e, a| {
        log(e, 0x4eb0, a[0]);
        log(e, 0x4eb0 + 1, a[4]);
        ret(0)
    });
    e.register_double(0x0040_4ee0, |e, a| {
        log(e, 0x4eb0 + 2, a[0]);
        ret(0)
    });
}

/// `BSSimpleArray<ParentSpaceNode,1024>::Add`: the add-a-slot (`00978bc0`, bumps the size and
/// returns the old) and the 12-byte element constructor (`0049f8f0`, logged) stand in. The case
/// word is the array's size before the add (so the returned index is swept) and fills the item's
/// three words. Every line of the body is reached: the slot, the construct call, the reload of
/// the buffer, the 3-word copy and the index return.
#[test]
fn bs_simple_array_parent_space_node_add() {
    Diff::new(entry!(
        0x0049_f210,
        pathfind_dispatch::bs_simple_array_parent_space_node_add(Ptr<_>, Ptr<_>) -> i32
    ))
    .common()
    .plain(0x0049_f210)
    .inputs(&inputs1(&[Input::Of(&[0, 1, 2, 3, 7, 0xffff_ffff])]))
    .setup(|e, case| {
        stand_ins(e);
        e.register_double(0x0097_8bc0, |e, a| {
            let old = e.mem.u32(a[0] + 8);
            e.mem.set_u32(a[0] + 8, old.wrapping_add(1));
            ret(old)
        });
        e.register_double(0x0049_f8f0, |e, a| {
            log(e, 0x49f8f0, a[1]);
            ret(a[0])
        });
        let data = e.mem.alloc(0x100);
        let a = array(e, data, case.word(0) & 7, 0x40);
        let item = e.mem.alloc(0xc);
        for i in 0..3u32 {
            e.mem
                .set_u32(item + 4 * i, case.word(0).wrapping_mul(0x101 + i));
        }
        vec![a, item]
    })
    .run()
    .assert_same();
}

/// `pathing_init`'s data: the `pi / 180` double at `01023128`, the three setting objects (each
/// holding the address of its `float` cell, filled from the case's three floats), the three
/// destination floats (`011a5cf4` on) and the angle function `005b9e80` stood in as sine.
fn pathing_init_setup(e: &mut Engine, case: &Case) -> Vec<u32> {
    stand_ins(e);
    e.map(0x0102_3000, 0x1000);
    e.mem
        .set_u64(0x0102_3128, (std::f64::consts::PI / 180.0).to_bits());
    e.map(0x011f_2000, 0x1000);
    e.map(0x011a_5000, 0x1000);
    // The setting object's first word is its float's address.
    e.register_double(0x0040_3e20, |e, a| ret(e.mem.u32(a[0])));
    e.register_double(0x005b_9e80, |_, a| {
        ret_f(f64::from(f32::from_bits(a[0])).sin())
    });
    for (i, setting) in [0x011f_2ba8u32, 0x011f_2af8, 0x011f_2b04]
        .iter()
        .enumerate()
    {
        let cell = e.mem.alloc(4);
        e.mem.set_u32(cell, bits(case, i));
        e.mem.set_u32(*setting, cell);
    }
    vec![]
}

/// The degrees-to-radians step (`float` widened, times the `double` `pi / 180`, stored to a
/// `float`) runs at the running thread's precision, so the operand classes sweep under both
/// control words; the three converted angles land in `011a5cf4` on.
#[test]
fn pathing_init() {
    for base in BY_THREAD {
        Diff::new(entry!(0x006d_0870, pathfind_dispatch::pathing_init() -> bool))
            .common()
            .by(base)
            .plain(0x006d_0870)
            .inputs(&[Input::F32, Input::F32, Input::F32])
            .max_cases(96)
            .float_sweep(FLOAT_SWEEP)
            .setup(pathing_init_setup)
            .run()
            .assert_same();
    }
}

/// The word the request's `GetType` (virtual slot 0x10) answers.
const KIND: u32 = 0x0300_2f38;

/// A request (0xb0 bytes, a full stand-in vtable) whose `GetType` answers the case's word, and a
/// solution. The base-solver callees that are not native stand in.
/// The base solver's vtable page (`0106d978`): each slot points at a VT_FN stand-in, so a
/// virtual call through any slot runs on both sides; +0x10 (GetType) answers KIND.
fn base_solver_vtable(e: &mut Engine) {
    e.map(0x0106_d000, 0x1000);
    for slot in (0..0x40u32).step_by(4) {
        e.mem.set_u32(0x0106_d978 + slot, VT_FN + slot);
    }
    for slot in (0..0x40u32).step_by(4) {
        e.register_double(VT_FN + slot, |_, a| ret(a[0]));
    }
    e.register_double(VT_FN + 0x10, |e, _| ret(e.mem.u32(KIND)));
}

fn dispatch_setup(e: &mut Engine, case: &Case) -> Vec<u32> {
    stand_ins(e);
    scope_stubs(e);
    base_solver_vtable(e);
    e.register(0x00fd_f1d0, |_, _| ret(0x1234)); // GetCurrentThreadId
                                                 // The base solver constructor's callees: the infos array (`005e0510`), the memory manager
                                                 // (`00401020`) and the thread's scrap heap (`00aa42e0`); its destructor's +0x14 member
                                                 // (`005e0540`) is logged.
    e.register_double(0x005e_0510, |_, a| ret(a[0]));
    e.register_double(0x0040_1020, |_, _| ret(0x4400));
    e.register_double(0x00aa_42e0, |_, a| ret(a[0]));
    e.register_double(0x005e_0540, |e, a| {
        log(e, 0x5e0540, a[0]);
        ret(0)
    });
    let request = e.mem.alloc(0xb0);
    let vt = vtable(e);
    e.mem.set_u32(request, vt);
    e.mem.set_u32(KIND, case.word(0));
    let solution = e.mem.alloc(0x44);
    vec![request, solution]
}

/// The dispatch's fail branch: types 1, 2 and anything above 8 open and close the scope timer,
/// do nothing and return false. (Type 0 is the next test; types 3 to 8 hand the request to the
/// `pathfind_solvers` batch's functions, covered by that module's own tests.)
#[test]
fn fn_006d0900_unsolved_types() {
    Diff::new(entry!(
        0x006d_0900,
        pathfind_dispatch::fn_006d0900(Ptr<_>, Ptr<_>) -> bool
    ))
    .common()
    .plain(0x006d_0900)
    .inputs(&inputs1(&[Input::Of(&[1, 2, 9, 100, u32::MAX])]))
    .setup(dispatch_setup)
    .run()
    .assert_same();
}

/// Type 0 dispatches to `fn_006d0b10`, the base solver (the heavy path: `006c8d30` and
/// `006c8e10` run native, their callees translated), then `fn_006d0b80`.
#[test]
fn fn_006d0900_type_0() {
    Diff::new(entry!(
        0x006d_0900,
        pathfind_dispatch::fn_006d0900(Ptr<_>, Ptr<_>) -> bool
    ))
    .common()
    .family(&EXTRA_DATA)
    .plain(0x006d_0900)
    .inputs(&inputs1(&[Input::Of(&[0])]))
    .setup(dispatch_setup)
    .run()
    .assert_same();
}

/// The type-0 solver: builds the 0x34-byte base solver on the frame (native `006c8d30`), runs it
/// (native `006c8e10`, the base solver's whole run), destroys it (`fn_006d0b80`) and returns what
/// the run returned.
#[test]
fn fn_006d0b10() {
    Diff::new(entry!(
        0x006d_0b10,
        pathfind_dispatch::fn_006d0b10(Ptr<_>, Ptr<_>) -> bool
    ))
    .common()
    .family(&EXTRA_DATA)
    .plain(0x006d_0b10)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        let args = dispatch_setup(e, case);
        e.mem.set_u32(KIND, 0);
        args
    })
    .run()
    .assert_same();
}

/// The base solver's destructor: the navmesh array at +0x24 through the native `0042f830` (the
/// extra_data family), then the member at +0x14 (`005e0540`, logged). The +0x24 array is empty
/// (buffer 0), so the drop writes its vtable and clears the size; the case word fills the
/// solver's other words.
#[test]
fn fn_006d0b80() {
    Diff::new(entry!(0x006d_0b80, pathfind_dispatch::fn_006d0b80(Ptr<_>)))
        .common()
        .family(&EXTRA_DATA)
        .plain(0x006d_0b80)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            e.register_double(0x005e_0540, |e, a| {
                log(e, 0x5e0540, a[0]);
                ret(0)
            });
            let solver = e.mem.alloc(0x34);
            for i in 0..0xd_u32 {
                e.mem
                    .set_u32(solver + 4 * i, case.word(0).wrapping_mul(i + 1));
            }
            let vt = vtable(e);
            e.mem.set_u32(solver + 0x24, vt);
            e.mem.set_u32(solver + 0x28, 0);
            e.mem.set_u32(solver + 0x2c, 0);
            e.mem.set_u32(solver + 0x30, 0);
            vec![solver]
        })
        .run()
        .assert_same();
}

// ---- pathfind_solvers ----

/// The translated callees every solver reaches that stand in: the location destructor
/// (`004ff7e0`), the allocator (`00401000`), the request copy constructor/destructor
/// (`006e26a0`/`006e2620`, the copy keeps the source's vtable), the second/third scrap node
/// arrays' construct/destruct (`006abde0`, `006db290`, `006db350`), the path builder's build and
/// destructor (`006ad770`, `006ad690`), the smoother's construct and smooth (`006ed100`,
/// `006ed530`), the location constructor from a point and a location (`006dd0d0`), the mesh-point
/// constructor (`006dd010`), the LOS map's find (`006e1770`), the virtual node's set-location
/// (`006f5060`), the land height (`005547c0`), the avoid push (`006dc9f0`), the placement new
/// (`006e6da0`), the virtual node array's slot and element (`006cef10`, `006e8f40`), the node
/// location (`00717e50`), the node set-position (`006b0570`), the first tangent (`006d99a0`),
/// the LOS path-from-node (`006a8290`), the solution clear/count/copy/destruct
/// (`006e77b0`, `005a4320`, `006e8ab0`, `006e7720`), the covered-move check and cover point
/// (`0099d480`, `006377e0`), the finished setter (`00613fb0`), the navmesh list fill (`006d91d0`),
/// the resolve-closest and resolve-info (`006ddc00`, `006dd6f0`), and the absolute distance
/// getters (`0099e040`, `0048ee50`, floats in ST0).
fn solver_stubs(e: &mut Engine) {
    scope_stubs(e);
    e.register_double(0x004f_f7e0, |e, a| {
        e.map(0, 0x1000); // a null pointer's read at +4 lands here and both sides continue
        log(e, 0x4ff7e0, a[0]);
        ret(0)
    });
    e.register_double(0x0040_1000, |e, a| ret(e.mem.alloc(a[0].max(4))));
    e.register_double(0x006e_26a0, |e, a| {
        let vt = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], vt);
        for i in 1..0x2c_u32 {
            let w = e.mem.u32(a[1] + 4 * i);
            e.mem.set_u32(a[0] + 4 * i, w);
        }
        ret(a[0])
    });
    e.register_double(0x006e_2620, |_, _| ret(0));
    e.register_double(0x006a_bde0, |e, x| {
        log(e, 0x6abde0, x[0]);
        ret(0)
    });
    e.register_double(0x006d_b290, |e, x| {
        log(e, 0x6db290, x[0]);
        ret(0)
    });
    e.register_double(0x006d_b350, |e, x| {
        log(e, 0x6db350, x[0]);
        ret(0)
    });
    e.register_double(0x006a_d690, |e, x| {
        log(e, 0x6ad690, x[0]);
        ret(0)
    });
    e.register_double(0x006e_d100, |e, x| {
        log(e, 0x6ed100, x[0]);
        ret(0)
    });
    // The path builder's build and the smoother's smooth answer from the case's second word.
    e.register_double(0x006a_d770, |e, a| {
        log(e, 0x6ad770, a[0]);
        ret(e.mem.u32(SOLVER_FLAG) & 1)
    });
    e.register_double(0x006e_d530, |e, a| {
        log(e, 0x6ed530, a[0]);
        ret(0)
    });
    e.register_double(0x006d_d0d0, |e, a| {
        log(e, 0x6dd0d0, a[0]);
        ret(a[0])
    });
    e.register_double(0x006d_d010, |e, a| {
        log(e, 0x6dd010, a[0]);
        ret(a[0])
    });
    e.register_double(0x006e_1770, |e, a| {
        log(e, 0x6e1770, a[0]);
        ret(e.mem.u32(SOLVER_FLAG) >> 1 & 1)
    });
    e.register_double(0x006f_5060, |e, a| {
        log(e, 0x6f5060, a[0]);
        ret(a[0])
    });
    e.register_double(0x0055_47c0, |e, a| {
        e.mem.set_u32(a[2], TEN);
        ret(u32::from(e.mem.u32(SOLVER_FLAG) >> 2 & 1))
    });
    e.register_double(0x006d_c9f0, |e, a| {
        point_at(e, a[2], [ONE, ONE, ONE]);
        ret_f(0.5)
    });
    e.register_double(0x006e_6da0, |e, a| ret(e.mem.alloc(a[1].max(4))));
    // The virtual node array: add-slot bumps the size and returns the old, the element is
    // `data + index * 0x30`.
    e.register_double(0x006c_ef10, |e, a| {
        let old = e.mem.u32(a[0] + 8);
        e.mem.set_u32(a[0] + 8, old.wrapping_add(1));
        ret(old)
    });
    e.register_double(0x006e_8f40, |e, a| {
        ret(e.mem.u32(a[0] + 4).wrapping_add(a[1].wrapping_mul(0x30)))
    });
    e.register_double(0x0071_7e50, |_, a| ret(a[0] + 4));
    e.register_double(0x006b_0570, |e, a| {
        log(e, 0x6b0570, a[0]);
        ret(a[0])
    });
    e.register_double(0x006d_99a0, |e, a| {
        point_at(e, a[0], [TWO, TWO, TWO]);
        ret(a[0])
    });
    e.register_double(0x006a_8290, |e, a| {
        log(e, 0x6a8290, a[1]);
        ret(e.mem.u32(SOLVER_FLAG) >> 3 & 1)
    });
    e.register_double(0x006e_77b0, |e, a| {
        log(e, 0x6e77b0, a[0]);
        ret(0)
    });
    e.register_double(0x005a_4320, |e, a| ret(e.mem.u32(a[0] + 8 + 8)));
    e.register_double(0x006e_8ab0, |e, a| {
        log(e, 0x6e8ab0, a[0]);
        ret(0)
    });
    e.register_double(0x006e_7720, |e, a| {
        log(e, 0x6e7720, a[0]);
        ret(0)
    });
    e.register_double(0x0099_d480, |e, a| {
        log(e, 0x99d480, a[0]);
        ret(u32::from(e.mem.u32(SOLVER_FLAG) >> 4 & 1))
    });
    e.register_double(0x0063_77e0, |_, a| ret(a[0] + 0xc8));
    e.register_double(0x0061_3fb0, |e, a| {
        e.mem.set_u8(a[0] + 0xe1, a[1] as u8);
        ret(0)
    });
    e.register_double(0x006d_91d0, |_, a| ret(a[0]));
    e.register_double(0x006d_dc00, |e, a| {
        log(e, 0x6ddc00, a[0]);
        ret(u32::from(e.mem.u32(SOLVER_FLAG) >> 5 & 1))
    });
    e.register_double(0x006d_d6f0, |e, a| {
        log(e, 0x6dd6f0, a[0]);
        ret(u32::from(e.mem.u32(SOLVER_FLAG) >> 6 & 1))
    });
    e.register_double(0x0099_e040, |e, _a| {
        ret_f(f64::from(f32::from_bits(e.mem.u32(SOLVER_F32))))
    });
    e.register_double(0x0048_ee50, |e, _a| {
        ret_f(f64::from(f32::from_bits(e.mem.u32(SOLVER_F32 + 4))))
    });
}

/// The solver flags word (which stand-in answers what) and the two absolute-distance floats.
const SOLVER_FLAG: u32 = 0x0300_2f40;

const SOLVER_F32: u32 = 0x0300_2f48;

/// The solver tests' six fixed point floats — the origin's and destination's points — held plain
/// in the ordinary cases (input indices 0..6) and swept with the float sweep; the flag word is
/// input 8, after the two distance floats at 6 and 7.
const SOLVER_POINTS: [Input; 6] = [
    Input::F32Swept(ONE),
    Input::F32Swept(0),
    Input::F32Swept(0),
    Input::F32Swept(ONE),
    Input::F32Swept(0),
    Input::F32Swept(0),
];

/// A request (0x10C bytes so the covered-move copy fits, a full stand-in vtable) with an origin
/// and a destination `PathingLocation` (each a point, an info, a worldspace, a triangle and
/// flags), the radius, the two distances and the avoid-node slot; the case's word is the flag
/// word's value and the two floats come from the case's floats.
fn solver_request(e: &mut Engine, case: &Case) -> u32 {
    let request = e.mem.alloc(0x10c);
    let vt = vtable(e);
    e.mem.set_u32(request, vt);
    for (off, base) in [(0x0cu32, 0usize), (0x34, 3)] {
        let loc = request + off;
        e.mem.set_u32(loc, 0x0102_583c);
        point_at(
            e,
            loc + 4,
            [bits(case, base), bits(case, base + 1), bits(case, base + 2)],
        );
        e.mem.set_u32(loc + 0x18, 0); // cell: null, so the land-height branch is skipped
        e.mem.set_u32(loc + 0x1c, 0x0400_0000);
        e.mem.set_u16(loc + 0x24, 1);
        e.mem.set_u8(loc + 0x26, 2); // flag 2 set: the destination is already resolved
    }
    e.mem.set_u32(request + 0x68, 0x4120_0000); // fActorRadius 10.0
    e.mem.set_u32(request + 0x74, 0x4120_0000); // fTargetRadius
    e.mem.set_u32(request + 0x90, 0x3f80_0000); // fInitialPathHeading 1.0
    e.mem.set_u32(request + 0x94, 0); // spAvoidNodeArray: null
    e.mem.set_u8(request + 0xa0, 0);
    e.mem.set_u32(request + 0xb0, 0x4120_0000); // fMinFleeDistance / fMinDistance
    e.mem.set_u32(request + 0xb4, 0x4220_0000); // fMaxDistance
    e.mem.set_u32(request + 0xb8, 0x4248_0000); // fAbsoluteMinDistance 50.0
    e.mem.set_u32(request + 0xbc, 0x42c8_0000); // fAbsoluteMaxDistance 100.0
    e.mem.set_u32(SOLVER_FLAG, case.word(8));
    e.mem.set_u32(SOLVER_F32, bits(case, 6));
    e.mem.set_u32(SOLVER_F32 + 4, bits(case, 7));
    request
}

/// A solution (0x44 bytes) whose virtual node array and current node array are real headers.
fn solver_solution(e: &mut Engine) -> u32 {
    let solution = e.mem.alloc(0x44);
    let vdata = e.mem.alloc(0x60);
    let cdata = e.mem.alloc(0x60);
    let vt = vtable(e);
    for (off, data, n) in [(0x8u32, vdata, 0u32), (0x20, cdata, 0u32)] {
        e.mem.set_u32(solution + off, vt);
        e.mem.set_u32(solution + off + 4, data);
        e.mem.set_u32(solution + off + 8, n);
        e.mem.set_u32(solution + off + 0xc, 4);
    }
    solution
}

/// The navmesh the holders hand out, and the holder getter's word: a mesh with one triangle so
/// `navmesh::center` (native) computes.
fn solver_mesh(e: &mut Engine) -> u32 {
    let info = e.mem.alloc(0x58);
    let m = mesh(
        e,
        &[[0.0, 0.0, 0.0], [10.0, 0.0, 0.0], [0.0, 10.0, 0.0]],
        &[([0, 1, 2], [0xffff, 0xffff, 0xffff], 0)],
        &[],
        info,
    );
    e.mem.set_u32(info + 0x54, m);
    m
}

/// The searches' `BuildNodePath` stand-ins: answer from a flag bit and, when asked, leave one
/// path node (the mesh, triangle 0) in the path array so the last-node copy reads it.
fn build_node_path_stub(e: &mut Engine, a: &[u32], bit: u32) -> Ret {
    log(e, 0x6a92e0, a[0]);
    let found = e.mem.u32(SOLVER_FLAG) >> bit & 1;
    if found == 1 {
        let path_nodes = a[3];
        e.mem.set_u32(path_nodes + 8, 1);
        let data = e.mem.u32(path_nodes + 4);
        let m = e.mem.u32(SOLVER_MESH);
        e.mem.set_u32(data, m);
        e.mem.set_u16(data + 4, 0);
    }
    ret(found)
}

/// Where the mesh stand-in is remembered.
const SOLVER_MESH: u32 = 0x0300_2f44;

/// The flee solver's stand-ins: resolve-closest answers flag bit 5, the flee search's build
/// answers bit 0 and leaves a path node, the path builder's build answers flag bit 8.
fn flee_setup(e: &mut Engine, case: &Case) -> Vec<u32> {
    stand_ins(e);
    solver_stubs(e);
    e.register_double(0x006a_92e0, |e, a| build_node_path_stub(e, a, 0));
    let m = solver_mesh(e);
    e.mem.set_u32(SOLVER_MESH, m);
    // The holder getter answers the mesh (the holder's word).
    e.register_double(0x0045_8b50, |e, a| {
        let v = if e.mem.u32(a[0]) == 0 {
            e.mem.u32(SOLVER_MESH)
        } else {
            e.mem.u32(a[0])
        };
        ret(v)
    });
    // The point search `006d4570` (batch, translated on both sides) answers flag bit 9.
    e.register_double(0x0069_7c10, |_, _| ret(0)); // its internals stay off this path
    let request = solver_request(e, case);
    let solution = solver_solution(e);
    vec![request, solution]
}

/// `fn_006d0be0` (flee). Cases: flag bit 5 clear (resolve fails -> the `fn_006d12a0` fallback),
/// bit 0 clear (no path built -> false), and all set (the main path: goal center, point find,
/// the two virtual nodes, the builder's build and its answer). The destination has flag 2 set,
/// so the destination-resolve block is skipped in every case.
#[test]
fn fn_006d0be0_flee() {
    Diff::new(entry!(
        0x006d_0be0,
        pathfind_solvers::fn_006d0be0(Ptr<_>, Ptr<_>) -> bool
    ))
    .common()
    .family(&EXTRA_DATA)
    .plain(0x006d_0be0)
    .ignore_calls(&[0x0042_fd70])
    .inputs(&inputs(&[
        &SOLVER_POINTS,
        &[
            Input::F32Swept(TEN),
            Input::F32Swept(0x4248_0000),
            Input::Of(&[
                0,
                1 << 5,
                1 << 5 | 1,
                1 << 5 | 1 | 1 << 8 | 1 << 9 | 1 << 10,
            ]),
        ],
    ]))
    .setup(flee_setup)
    .run()
    .assert_same();
}

/// `fn_006d12a0` (flee without a search). The case word picks the avoid-node branch (bit 0:
/// `spAvoidNodeArray` set and non-empty) or the circle branch (the random angle's functions are
/// the stand_ins sine/cosine), and the cell branch (the origin's cell set, flag bit 2).
#[test]
fn fn_006d12a0_flee_fallback() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006d_12a0,
            pathfind_solvers::fn_006d12a0(Ptr<_>, Ptr<_>) -> bool
        ))
        .common()
        .by(base)
        .family(&EXTRA_DATA)
        .plain(0x006d_12a0)
        .ignore_calls(&[0x0042_fd70])
        .inputs(&inputs(&[
            &SOLVER_POINTS,
            &[
                Input::F32Swept(TEN),
                Input::F32Swept(0x4248_0000),
                Input::Of(&[0, 1, 1 << 2, 1 | 1 << 2]),
            ],
        ]))
        .max_cases(64)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            stand_ins(e);
            solver_stubs(e);
            e.map(0x011a_9000, 0x1000);
            point_at(e, 0x011a_946c, [ONE, 0, 0]); // circle axis B
            point_at(e, 0x011a_9478, [0, ONE, 0]); // circle axis A
                                                   // The random generator behind the native `006d1600`/`006d1620`.
            e.register_double(0x0047_6c00, |_, _| ret(0x0300_2f60));
            e.register_double(0x0047_6be0, |e, _| {
                ret(e.mem.u32(SOLVER_FLAG).wrapping_mul(0x9e37_79b9))
            });
            e.register_double(0x0076_b610, |e, a| ret(u32::from(e.mem.u32(a[0] + 8) == 0)));
            let request = solver_request(e, case);
            if case.word(8) & 1 != 0 {
                // A non-empty avoid-node array at +0x94.
                let buf = e.mem.alloc(0x24);
                let arr = array(e, buf, 1, 1);
                e.mem.set_u32(request + 0x94, arr);
            }
            if case.word(8) & (1 << 2) != 0 {
                e.mem.set_u32(request + 0x0c + 0x18, 0x0300_2f50); // the origin's cell
            }
            let solution = solver_solution(e);
            vec![request, solution]
        })
        .run()
        .assert_same();
    }
}

/// `fn_006d1520` (the virtual-node append). The case word fills the position's three floats;
/// the cell and worldspace come from the second word. Every line is reached: the location
/// construct, the info resolve (flag bit 6), the add-slot, the placement new (0 when the case
/// word is 0), the node construct and the destructor.
#[test]
fn fn_006d1520_append_virtual_node() {
    Diff::new(entry!(
        0x006d_1520,
        pathfind_solvers::fn_006d1520(Ptr<_>, Ptr<_>, u32, u32) -> u32
    ))
    .common()
    .family(&EXTRA_DATA)
    .plain(0x006d_1520)
    .inputs(&inputs(&[&P3, &[Input::Word]]))
    .max_cases(64)
    .float_sweep(FLOAT_SWEEP)
    .setup(|e, case| {
        stand_ins(e);
        solver_stubs(e);
        let solution = solver_solution(e);
        let position = case_point(e, case, 0);
        vec![
            solution,
            position,
            case.word(3) & 0xff,
            case.word(3) >> 8 & 0xff,
        ]
    })
    .run()
    .assert_same();
}

/// The LOS solver's stand-ins: the LOS build answers bit 0, the fallback nodes' words at
/// +0x2090/+0x2094/+0x2098 are the case word's multiples, path-from-node answers bit 3.
fn los_setup(e: &mut Engine, case: &Case) -> Vec<u32> {
    stand_ins(e);
    solver_stubs(e);
    e.register_double(0x006a_a780, |e, a| build_node_path_stub(e, a, 0));
    let m = solver_mesh(e);
    e.mem.set_u32(SOLVER_MESH, m);
    e.register_double(0x0045_8b50, |e, a| {
        let v = if e.mem.u32(a[0]) == 0 {
            e.mem.u32(SOLVER_MESH)
        } else {
            e.mem.u32(a[0])
        };
        ret(v)
    });
    let request = solver_request(e, case);
    let solution = solver_solution(e);
    vec![request, solution]
}

/// `fn_006d1660` (line of sight). Cases: resolve fails (bit 5 clear); the LOS build fails and no
/// fallback node gives a path (bits 0 and 3 clear -> the failed result); the build fails but a
/// fallback does (bit 3 set, bit 0 clear -> the LOS-map block, map find answers bit 1); and the
/// main path (bit 0 set: re-solve through the batch `fn_006d0900`, whose `GetType` answers an
/// unsupported kind so it returns false). The request copy's `GetType` slot answers 1.
#[test]
fn fn_006d1660_los() {
    Diff::new(entry!(
        0x006d_1660,
        pathfind_solvers::fn_006d1660(Ptr<_>, Ptr<_>) -> bool
    ))
    .common()
    .family(&EXTRA_DATA)
    .plain(0x006d_1660)
    .ignore_calls(&[0x0042_fd70])
    .inputs(&inputs(&[
        &SOLVER_POINTS,
        &[
            Input::F32Swept(TEN),
            Input::F32Swept(0x4248_0000),
            Input::Of(&[
                0,
                1 << 5,
                1 << 5 | 1 << 3 | 1 << 1,
                1 << 5 | 1,
                1 << 5 | 1 | 1 << 3,
            ]),
        ],
    ]))
    .setup(|e, case| {
        let args = los_setup(e, case);
        e.register_double(VT_FN + 0x10, |_, _| ret(1)); // the copy's GetType: unsolved
        args
    })
    .run()
    .assert_same();
}

/// The close-point solver. Cases: info resolve fails (bit 6 clear); the mesh-and-triangle fails
/// (the origin's flags word cleared -> the native `006dd640` answers false); the build fails
/// (bit 0 clear); and the main path (all set, smoother runs).
#[test]
fn fn_006d1c60_close_point() {
    Diff::new(entry!(
        0x006d_1c60,
        pathfind_solvers::fn_006d1c60(Ptr<_>, Ptr<_>) -> bool
    ))
    .common()
    .family(&EXTRA_DATA)
    .plain(0x006d_1c60)
    .ignore_calls(&[0x0042_fd70])
    .inputs(&inputs(&[
        &SOLVER_POINTS,
        &[
            Input::F32Swept(TEN),
            Input::F32Swept(0x4248_0000),
            Input::Of(&[0, 1 << 6, 1 << 6 | 1, 1 << 6 | 1 | 1 << 7]),
        ],
    ]))
    .setup(|e, case| {
        stand_ins(e);
        solver_stubs(e);
        e.register_double(0x006a_9d80, |e, a| build_node_path_stub(e, a, 0));
        let m = solver_mesh(e);
        e.mem.set_u32(SOLVER_MESH, m);
        e.register_double(0x0045_8b50, |e, a| {
            let v = if e.mem.u32(a[0]) == 0 {
                e.mem.u32(SOLVER_MESH)
            } else {
                e.mem.u32(a[0])
            };
            ret(v)
        });
        let request = solver_request(e, case);
        if case.word(8) & (1 << 7) == 0 {
            e.mem.set_u8(request + 0x0c + 0x26, 0); // origin's flags: mesh-and-triangle fails
        }
        let solution = solver_solution(e);
        vec![request, solution]
    })
    .run()
    .assert_same();
}

/// The hide solver: like the close-point one but both ends resolve; the hide build is the native
/// `006ac340` on both sides, so the case only picks the early exits (bit 5: origin resolve,
/// bit 6: destination resolve, and the mesh-and-triangle flags of the two locations).
#[test]
fn fn_006d1f80_hide() {
    Diff::new(entry!(
        0x006d_1f80,
        pathfind_solvers::fn_006d1f80(Ptr<_>, Ptr<_>) -> bool
    ))
    .common()
    .family(&EXTRA_DATA)
    .plain(0x006d_1f80)
    .ignore_calls(&[0x0042_fd70])
    .inputs(&inputs(&[
        &SOLVER_POINTS,
        &[
            Input::F32Swept(TEN),
            Input::F32Swept(0x4248_0000),
            Input::Of(&[0, 1 << 5, 1 << 5 | 1 << 6, 1 << 5 | 1 << 6 | 1 << 7]),
        ],
    ]))
    .setup(|e, case| {
        stand_ins(e);
        solver_stubs(e);
        let m = solver_mesh(e);
        e.mem.set_u32(SOLVER_MESH, m);
        e.register_double(0x0045_8b50, |e, a| {
            let v = if e.mem.u32(a[0]) == 0 {
                e.mem.u32(SOLVER_MESH)
            } else {
                e.mem.u32(a[0])
            };
            ret(v)
        });
        let request = solver_request(e, case);
        if case.word(8) & (1 << 7) != 0 {
            e.mem.set_u8(request + 0x34 + 0x26, 0); // destination's flags: its mesh fails
        }
        let solution = solver_solution(e);
        vec![request, solution]
    })
    .run()
    .assert_same();
}

/// The optimal-location solver. Cases: resolve fails (bit 5 clear); the closest-point find (the
/// batch `006d6f80`, translated on both sides) fails; the slack test fails (the case floats make
/// the gap large); the max-cost build answers bit 0, with the path array empty or not (the best
/// node fallback); and the bound tests with the absolute distances from the case floats.
#[test]
fn fn_006d23d0_optimal_location() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006d_23d0,
            pathfind_solvers::fn_006d23d0(Ptr<_>, Ptr<_>) -> bool
        ))
        .common()
        .by(base)
        .family(&EXTRA_DATA)
        .plain(0x006d_23d0)
        .ignore_calls(&[0x0042_fd70])
        .inputs(&inputs(&[
            &SOLVER_POINTS,
            &[
                Input::F32,
                Input::F32,
                Input::Of(&[1 << 5, 1 << 5 | 1, 1 << 5 | 1 << 1]),
            ],
        ]))
        .max_cases(96)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            stand_ins(e);
            solver_stubs(e);
            e.map(0x0101_1000, 0x1000);
            e.mem.set_u64(0x0101_1590, 2.0f64.to_bits()); // the double 2.0
            e.register_double(0x006a_b4a0, |e, a| build_node_path_stub(e, a, 0));
            e.register_double(0x0076_b610, |e, a| ret(u32::from(e.mem.u32(a[0] + 8) == 0)));
            let m = solver_mesh(e);
            e.mem.set_u32(SOLVER_MESH, m);
            e.register_double(0x0045_8b50, |e, a| {
                let v = if e.mem.u32(a[0]) == 0 {
                    e.mem.u32(SOLVER_MESH)
                } else {
                    e.mem.u32(a[0])
                };
                ret(v)
            });
            e.register_double(0x0045_7910, |_, _| {
                ret_f(f64::from(f32::from_bits(0x4120_0000)))
            });
            let request = solver_request(e, case);
            let solution = solver_solution(e);
            vec![request, solution]
        })
        .run()
        .assert_same();
    }
}

/// The covered-move solver. The base solve is the batch `fn_006d0b10` (translated on both sides);
/// its `GetType` answers 0 and the base solver's constructor callees stand in as in the dispatch
/// tests. Cases: the base solve fails (flag bit 0 clear through the builder's build answer);
/// the base solve succeeds but no node passes the covered-move check (bit 4 clear); and one
/// passes and its re-solve succeeds (bits 4 and 8 set -> the replace-and-copy-over exit).
#[test]
fn fn_006d2c80_covered_move() {
    Diff::new(entry!(
        0x006d_2c80,
        pathfind_solvers::fn_006d2c80(Ptr<_>, Ptr<_>) -> bool
    ))
    .common()
    .family(&EXTRA_DATA)
    .plain(0x006d_2c80)
    .ignore_calls(&[0x0042_fd70])
    .inputs(&inputs(&[
        &SOLVER_POINTS,
        &[
            Input::F32Swept(TEN),
            Input::F32Swept(0x4248_0000),
            Input::Of(&[0, 1, 1 | 1 << 4, 1 | 1 << 4 | 1 << 8]),
        ],
    ]))
    .setup(|e, case| {
        stand_ins(e);
        solver_stubs(e);
        base_solver_vtable(e);
        // The base solver's run: `006c8d30`/`006c8e10` are native; their callees stand in.
        e.register_double(0x005e_0510, |_, a| ret(a[0]));
        e.register_double(0x0040_1020, |_, _| ret(0x0300_2f00));
        e.register_double(0x00aa_42e0, |_, a| ret(a[0]));
        e.register_double(0x005e_0540, |e, a| {
            log(e, 0x5e0540, a[0]);
            ret(0)
        });
        e.register_double(VT_FN + 0x10, |_, _| ret(0)); // GetType 0: the base solver
        e.register_double(0x0043_8660, |_, a| ret(a[0]));
        e.register_double(0x0049_f1c0, |_, a| ret(a[0]));
        e.register_double(0x006e_2750, |_, a| ret(a[0]));
        e.register_double(0x0050_7610, |_, _| ret(0));

        e.register_double(0x0050_76c0, |_, _| ret(0));
        e.register_double(0x0069_cfe0, |_, _| ret(0));
        e.register_double(0x006f_2290, |_, _| ret(0));
        // One current node in the solution's array so the loop runs once.
        let request = solver_request(e, case);
        let solution = solver_solution(e);
        e.mem.set_u32(solution + 0x20 + 8, 2); // two current nodes: the loop tries index 1
        let node = e.mem.alloc(0x20);
        e.mem.set_u32(e.mem.u32(solution + 0x20 + 4), node);
        e.mem.set_u32(node + 4, request + 0x34); // the node's location: the destination
        vec![request, solution]
    })
    .run()
    .assert_same();
}

// ---- pathfind_cover ----

fn cover_maps(e: &mut Engine) {
    e.map(0x011f_4000, 0x1000);
    e.map(0x0106_c000, 0x1000);
    e.mem.set_u32(0x0106_cb30, 0x7f7f_ffff);
}

/// The control word the cover stand-ins read (in the `LOG` page's tail), and the word after it
/// where the setup stores the world mesh for the path builder's stand-in.
const CTRL: u32 = LOG + 0x2000;

/// The stand-ins `fn_006d33c0`/`fn_006d34d0` share: the request origin, the resolve, the holder
/// getter, the random-point search's constructor/run/destructor and the scrap link destructor,
/// the info's formless test and the holder's temp/assign, and the circle's random floats.
/// `CTRL` bit 0: the origin resolves; bit 1: the search builds a path (the stand-in then fills
/// the path nodes with one node on the world mesh, triangle 1); bit 3: the origin location is
/// a bare one (no info, so `GetNavMeshAndTriangle` fails) instead of the world's.
fn cover_stand_ins(e: &mut Engine, angle: f64, radius: f64) {
    e.map(0, 0x1000); // a null pointer's read at +4 lands here and both sides continue
    e.register_double(0x0048_d150, |_, a| ret(a[0] + 0xc));
    e.register_double(0x006d_dc00, |e, _| ret(e.mem.u32(CTRL) & 1));
    e.register_double(0x0045_8b50, |e, a| ret(e.mem.u32(a[0])));
    e.register_double(0x006a_8a80, |_, _| ret(0));
    e.register_double(0x006a_8b40, |_, _| ret(0));
    e.register_double(0x006a_bde0, |_, _| ret(0));
    e.register_double(0x0068_f320, |_, _| ret(0));
    e.register_double(0x0046_4ff0, |e, a| {
        e.map(0, 0x1000); // a null pointer's read at +4 lands here and both sides continue
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    // 0x0042_f4c0 (extra_data element_assign) runs native on both sides.
    e.register_double(0x006a_8b60, |e, a| {
        let ok = (e.mem.u32(CTRL) >> 1) & 1;
        if ok != 0 {
            let data = e.mem.alloc(0x20);
            e.mem.set_u32(data, e.mem.u32(CTRL + 4));
            e.mem.set_u16(data + 4, 1);
            for i in 0..3u32 {
                e.mem.set_u32(data + 8 + 4 * i, 0x1111_1111 * (i + 1));
            }
            e.mem.set_u32(a[3] + 4, data);
            e.mem.set_u32(a[3] + 8, 1);
            e.mem.set_u32(a[3] + 0xc, 4);
        }
        ret(ok)
    });
    e.register_double(0x004a_4240, move |_, _| ret_f(angle));
    e.register_double(0x0047_6b70, move |_, _| ret_f(radius));
    e.register_double(0x004e_44d0, |_, a| {
        ret_f(f64::from(f32::from_bits(a[0])).sin())
    });
    e.register_double(0x004e_4490, |_, a| {
        ret_f(f64::from(f32::from_bits(a[0])).cos())
    });
    let draws = Cell::new(0usize);
    e.register_double(0x005c_5420, move |_, _| {
        let v = [0.3f64, 0.7, 0.1, 0.9][draws.get() & 3];
        draws.set(draws.get() + 1);
        ret_f(v)
    });
    // The location position copy and the land height (found on `CTRL` bit 2).
    e.register_double(0x005c_3420, |e, a| {
        for i in 0..3u32 {
            let word = e.mem.u32(a[0] + 4 * i);
            e.mem.set_u32(a[1] + 4 * i, word);
        }
        a[1].into_ret()
    });
    e.register_double(0x0055_47c0, |e, a| {
        e.mem.set_u32(a[2], TEN);
        ret((e.mem.u32(CTRL) >> 2) & 1)
    });
}

/// A request whose origin is the world's location, or a bare one on `CTRL` bit 3, with the
/// minimum and maximum distances at +0xB0/+0xB4 from the case's floats 1 and 2.
fn cover_request_world(e: &mut Engine, w: &World, case: &Case) -> u32 {
    let bare = e.mem.alloc(0x28);
    let location = if e.mem.u32(CTRL) & 8 != 0 {
        bare
    } else {
        w.location
    };
    let request = e.mem.alloc(0xb0);
    e.mem.set_u32(request + 0xc, location);
    e.mem.set_u32(request + 0xb0, bits(case, 1));
    e.mem.set_u32(request + 0xb4, bits(case, 2));
    request
}

#[test]
fn cover_point_30b0() {
    Diff::new(entry!(
        0x006d_30b0,
        pathfind_cover::fn_006d30b0(Ptr<_>, Ptr<_>)
    ))
    .common()
    .plain(0x006d_30b0)
    .inputs(&[Input::Word, Input::Word, Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        let request = e.mem.alloc(0x10c);
        let pt = point(e, [case.word(0), case.word(1), case.word(2)]);
        vec![request, pt]
    })
    .run()
    .assert_same();
}

#[test]
fn cover_search_info_30e0() {
    Diff::new(entry!(
        0x006d_30e0,
        pathfind_cover::fn_006d30e0(Ptr<_>, u32)
    ))
    .common()
    .plain(0x006d_30e0)
    .inputs(&inputs1(&[Input::Of(&[0, 1, 2, 3, 0x1000, u32::MAX])]))
    .setup(|e, case| {
        stand_ins(e);
        let request = e.mem.alloc(0x10c);
        e.mem.set_u32(request + 0x108, 0xaaaa_aaaa);
        vec![request, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn cover_location_ptr_3100() {
    Diff::new(entry!(
        0x006d_3100,
        pathfind_cover::fn_006d3100(Ptr<_>, u32)
    ))
    .common()
    .plain(0x006d_3100)
    .inputs(&inputs1(&[Input::Of(&[0, 1, 2, 3, 0x1000, u32::MAX])]))
    .setup(|e, case| {
        stand_ins(e);
        let request = e.mem.alloc(0x10c);
        e.mem.set_u32(request + 0x104, 0xbbbb_bbbb);
        vec![request, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn cover_clear_ptrs_3120() {
    Diff::new(entry!(0x006d_3120, pathfind_cover::fn_006d3120(Ptr<_>)))
        .common()
        .plain(0x006d_3120)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            stand_ins(e);
            let request = e.mem.alloc(0x10c);
            e.mem.set_u32(request + 0x104, 0x1234);
            e.mem.set_u32(request + 0x108, 0x5678);
            vec![request]
        })
        .run()
        .assert_same();
}

#[test]
fn combat_cover_location_new_3150() {
    Diff::new(entry!(
        0x006d_3150,
        pathfind_cover::fn_006d3150(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .plain(0x006d_3150)
    .inputs(&[Input::Flag])
    .setup(|e, _| {
        stand_ins(e);
        cover_maps(e);
        let this = e.mem.alloc(0x78);
        for i in 0..0x78 / 4 {
            e.mem.set_u32(this + 4 * i, 0xffff_ffff);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn pathing_cover_location_new_3200() {
    Diff::new(entry!(
        0x006d_3200,
        pathfind_cover::fn_006d3200(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .plain(0x006d_3200)
    .inputs(&[Input::Flag])
    .setup(|e, _| {
        stand_ins(e);
        let this = e.mem.alloc(0x54);
        for i in 0..0x54 / 4 {
            e.mem.set_u32(this + 4 * i, 0xffff_ffff);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn cover_reservation_info_new_3280() {
    Diff::new(entry!(
        0x006d_3280,
        pathfind_cover::fn_006d3280(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .plain(0x006d_3280)
    .inputs(&[Input::Flag])
    .setup(|e, _| {
        stand_ins(e);
        let this = e.mem.alloc(8);
        e.mem.set_u32(this, 0xffff_ffff);
        e.mem.set_u32(this + 4, 0xffff_ffff);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn pathing_cover_location_dtor_32c0() {
    Diff::new(entry!(0x006d_32c0, pathfind_cover::fn_006d32c0(Ptr<_>)))
        .common()
        .plain(0x006d_32c0)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            e.register_double(0x004f_f7e0, |e, a| {
                log(e, 0x004f_f7e0, a[0]);
                ret(0)
            });
            let this = e.mem.alloc(0x54);
            e.mem.set_u32(this, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn combat_cover_search_info_new_32e0() {
    Diff::new(entry!(
        0x006d_32e0,
        pathfind_cover::fn_006d32e0(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .plain(0x006d_32e0)
    .inputs(&[Input::Flag])
    .setup(|e, _| {
        stand_ins(e);
        cover_maps(e);
        e.register_double(0x0043_5de0, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            ret(0)
        });
        e.register_double(0x006d_ae60, |_, _| ret(0));
        let this = e.mem.alloc(0x3c);
        for i in 0..0x3c / 4 {
            e.mem.set_u32(this + 4 * i, 0xffff_ffff);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn combat_cover_location_delete_3370() {
    Diff::new(entry!(
        0x006d_3370,
        pathfind_cover::fn_006d3370(Ptr<_>, u32) -> Ptr<_>
    ))
    .common()
    .plain(0x006d_3370)
    .inputs(&inputs1(&[Input::Of(&[0, 1, 2, 3, u32::MAX])]))
    .setup(|e, case| {
        stand_ins(e);
        e.register_double(0x004f_f7e0, |e, a| {
            log(e, 0x004f_f7e0, a[0]);
            ret(0)
        });
        e.register_double(0x0040_1030, |e, a| {
            log(e, 0x0040_1030, a[0]);
            ret(0)
        });
        let this = e.mem.alloc(0x78);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn combat_cover_location_dtor_33a0() {
    Diff::new(entry!(0x006d_33a0, pathfind_cover::fn_006d33a0(Ptr<_>)))
        .common()
        .plain(0x006d_33a0)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            e.register_double(0x004f_f7e0, |e, a| {
                log(e, 0x004f_f7e0, a[0]);
                ret(0)
            });
            let this = e.mem.alloc(0x78);
            e.mem.set_u32(this + 0x14, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

/// `fn_006d34d0`: the cases reach the resolve failure (bit 0 clear), the no-mesh-and-triangle
/// failure (bit 3: a bare origin location, so `GetNavMeshAndTriangle` fails), the search's
/// no-path failure (bit 1 clear after a good resolve) and the full path (bits 0 and 1 on the
/// world's location: one node on the world mesh's triangle 1, whose corners the world mesh
/// supplies, and a random point on it into `out`).
#[test]
fn cover_path_point_34d0() {
    Diff::new(entry!(
        0x006d_34d0,
        pathfind_cover::fn_006d34d0(Ptr<_>, Ptr<_>) -> bool
    ))
    .family(&engine_typed::extra_data::EXTRA_DATA)
    .common()
    .plain(0x006d_34d0)
    .ignore_calls(&[0x0042_fd70])
    .inputs(&inputs1(&[
        Input::Of(&[0, 1, 2, 3, 8, 9, 11]),
        Input::F32Swept(ONE),
        Input::F32Swept(TWO),
    ]))
    .setup(|e, case| {
        let w = world(e);
        e.mem.set_u32(CTRL, case.word(0));
        e.mem.set_u32(CTRL + 4, w.mesh);
        cover_stand_ins(e, 0.7, 0.5);
        let request = cover_request_world(e, &w, case);
        let out = e.mem.alloc(0x10);
        e.mem.set_u32(out, 0xffff_ffff);
        vec![request, out]
    })
    .run()
    .assert_same();
}

/// `fn_006d33c0`: with `fn_006d34d0` failing (bit 0 or 1 clear) the cases reach the circle point
/// (origin position plus `(x, y, 0)` from the random angle and radius), the no-cell early exit
/// (bit 3) and the land-height store (bit 2); with bits 0 and 1 set `fn_006d34d0` answers the
/// point and nothing else runs.
#[test]
fn cover_random_point_33c0() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006d_33c0,
            pathfind_cover::fn_006d33c0(Ptr<_>, Ptr<_>)
        ))
        .family(&engine_typed::extra_data::EXTRA_DATA)
        .common()
        .by(base)
        .plain(0x006d_33c0)
        .ignore_calls(&[0x0042_fd70])
        .inputs(&inputs1(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 11, 12, 15]),
            Input::F32Swept(ONE),
            Input::F32Swept(TWO),
            Input::F32Swept(HALF),
            Input::F32Swept(TEN),
        ]))
        .max_cases(128)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            let w = world(e);
            e.mem.set_u32(CTRL, case.word(0));
            e.mem.set_u32(CTRL + 4, w.mesh);
            let angle = f64::from(f32::from_bits(bits(case, 3)));
            let radius = f64::from(f32::from_bits(bits(case, 4)));
            cover_stand_ins(e, angle, radius);
            let request = cover_request_world(e, &w, case);
            let out = e.mem.alloc(0x10);
            e.mem.set_u32(out, 0xffff_ffff);
            e.mem.set_u32(out + 4, 0xffff_ffff);
            e.mem.set_u32(out + 8, 0xffff_ffff);
            vec![request, out]
        })
        .run()
        .assert_same();
    }
}

// ---- pathfind_points ----

// ---------------------------------------------------------------------------
// 006d3ac0: assign the request's Origin (+0x0C)
// ---------------------------------------------------------------------------

#[test]
fn safe_line_origin_assign() {
    Diff::new(entry!(
        0x006d_3ac0,
        pathfind_points::fn_006d3ac0(Ptr<_>, Ptr<_>)
    ))
    .common()
    .plain(0x006d_3ac0)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        let request = e.mem.alloc(0xb0);
        let location = e.mem.alloc(0x28);
        for i in 0..0xa {
            e.mem
                .set_u32(location + 4 * i, case.word(0).wrapping_mul(i + 1));
        }
        vec![request, location]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// 006d3ae0 / 006d3b00: store fActorRadius (+0x68) and fTargetRadius (+0x74)
// ---------------------------------------------------------------------------

#[test]
fn safe_line_actor_radius() {
    Diff::new(entry!(
        0x006d_3ae0,
        pathfind_points::fn_006d3ae0(Ptr<_>, f32)
    ))
    .common()
    .plain(0x006d_3ae0)
    .inputs(&[Input::F32])
    .float_sweep(FLOAT_SWEEP)
    .setup(|e, case| {
        stand_ins(e);
        vec![e.mem.alloc(0xb0), bits(case, 0)]
    })
    .run()
    .assert_same();
}

#[test]
fn safe_line_target_radius() {
    Diff::new(entry!(
        0x006d_3b00,
        pathfind_points::fn_006d3b00(Ptr<_>, f32)
    ))
    .common()
    .plain(0x006d_3b00)
    .inputs(&[Input::F32])
    .float_sweep(FLOAT_SWEEP)
    .setup(|e, case| {
        stand_ins(e);
        vec![e.mem.alloc(0xb0), bits(case, 0)]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// 006d3b20: the safe-straight-line destructor runs the base destructor 006dad70
// ---------------------------------------------------------------------------

#[test]
fn safe_line_destruct() {
    Diff::new(entry!(0x006d_3b20, pathfind_points::fn_006d3b20(Ptr<_>)))
        .common()
        .plain(0x006d_3b20)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            // 006dad70 is translated, not native: stand it in and log the argument.
            e.register_double(0x006d_ad70, |e, a| {
                log(e, 0xad70, a[0]);
                ret(0)
            });
            vec![e.mem.alloc(0xb0).wrapping_add(case.word(0) & 0)]
        })
        .run()
        .assert_same();
}

// ---------------------------------------------------------------------------
// 006d3ff0: copy the point search's point (this + 0x20cc) to out
// ---------------------------------------------------------------------------

#[test]
fn search_point_copy_out() {
    Diff::new(entry!(
        0x006d_3ff0,
        pathfind_points::fn_006d3ff0(Ptr<_>, Ptr<_>)
    ))
    .common()
    .plain(0x006d_3ff0)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        let search = e.mem.alloc(0x20d0);
        for i in 0..3 {
            e.mem
                .set_u32(search + 0x20cc + 4 * i, case.word(0).wrapping_add(i));
        }
        vec![search, e.mem.alloc(0x10)]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// 006d4020: the qsort comparator: height band (-64, 180) first, then the smaller
// distance at +0x18. The heights compare against the exe's doubles (as doubles).
// ---------------------------------------------------------------------------

#[test]
fn height_band_compare() {
    Diff::new(entry!(
        0x006d_4020,
        pathfind_points::fn_006d4020(Ptr<_>, Ptr<_>) -> i32
    ))
    .common()
    .plain(0x006d_4020)
    // Two swept floats: the distance at +0x18 and the height at +0x1c of each candidate.
    .inputs(&[Input::F32, Input::F32, Input::F32, Input::F32])
    .float_sweep(FLOAT_SWEEP)
    .setup(|e, case| {
        stand_ins(e);
        // The band's doubles the exe reads.
        e.map(0x0104_e000, 0x1000);
        e.mem.set_u64(0x0106_b9f0, (-64.0f64).to_bits());
        e.mem.set_u64(0x0104_ed58, 180.0f64.to_bits());
        let first = e.mem.alloc(0x20);
        let second = e.mem.alloc(0x20);
        e.mem.set_u32(first + 0x18, bits(case, 0));
        e.mem.set_u32(first + 0x1c, bits(case, 1));
        e.mem.set_u32(second + 0x18, bits(case, 2));
        e.mem.set_u32(second + 0x1c, bits(case, 3));
        vec![first, second]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// 006d4550: the candidate's path-point constructor (006a0480 is native pov::vertex_new)
// ---------------------------------------------------------------------------

#[test]
fn candidate_path_point_construct() {
    Diff::new(entry!(
        0x006d_4550,
        pathfind_points::fn_006d4550(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .plain(0x006d_4550)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        let this = e.mem.alloc(0x20);
        for i in 0..8 {
            e.mem
                .set_u32(this + 4 * i, case.word(0).wrapping_mul(i + 1));
        }
        vec![this]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// 006d4120: nearby points of a location without navmesh info.
// Cases reach: the has-navmesh-info early return 1 (location with an info whose mesh is
// loaded and a triangle), and the scan path with an empty navmesh list (the
// NEARBY_NAVMESHES_FILL stand-in leaves it empty) returning 0. The candidate-recording
// path (an edge without neighbour within the radius) is not driven here: it needs a
// filled navmesh list.
// ---------------------------------------------------------------------------

#[test]
fn nearby_points_of_location() {
    Diff::new(entry!(
        0x006d_4120,
        pathfind_points::fn_006d4120(Ptr<_>, u32, Ptr<_>) -> u32
    ))
    .common()
    .family(&EXTRA_DATA)
    .plain(0x006d_4120)
    .inputs(&inputs1(&[Input::Of(&[0, 1, 2, 3, u32::MAX])]))
    .setup(|e, case| {
        stand_ins(e);
        let location = e.mem.alloc(0x28);
        point_at(e, location + 4, [ONE, TWO, HALF]);
        if case.word(0) & 1 != 0 {
            // An info whose mesh is loaded, and a triangle: has_triangle says yes.
            let info = e.mem.alloc(0x58);
            e.mem.set_u32(info + 0x54, 0x1000);
            e.mem.set_u32(location + 0x10, info);
            e.mem.set_u16(location + 0x24, 1);
        }
        // Translated callees, stood in: the resolve, the radius setting's address (a float
        // cell), the list fill (leaves the list empty), the candidate array's construct and
        // destruct, and the empty test.
        e.register_double(0x006d_d6f0, |_, _| ret(0));
        let radius_cell = e.mem.alloc(4);
        e.mem.set_u32(radius_cell, TEN);
        e.register_double(0x0040_3e20, move |_, _| ret(radius_cell));
        e.register_double(0x006d_8a00, |_, _| ret(0));
        e.register_double(0x006d_b3b0, |e, a| {
            let vt = vtable(e);
            e.mem.set_u32(a[0], vt);
            e.mem.set_u32(a[0] + 8, 0);
            e.mem.set_u32(a[0] + 0xc, 0);
            ret(a[0])
        });
        e.register_double(0x006d_b3e0, |_, _| ret(0));
        e.register_double(0x0076_b610, |e, a| ret(u32::from(e.mem.u32(a[0] + 8) == 0)));
        let out = e.mem.alloc(0x20);
        vec![location, case.word(0) & 3, out]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// 006d4570: find a point for a location within a radius.
// Cases reach: the no-navmesh-info branch (asks fn_006d4120, whose stand-in world leaves the
// found array empty, so false), and the has-info branch down to mesh_and_triangle failing on
// an unloaded info's mesh (resolve fails, so false). The triangle flood and the border-edge
// pick are not driven here: they need a real navmesh list and the scrap-array callees.
// ---------------------------------------------------------------------------

#[test]
fn find_point_for_location() {
    Diff::new(entry!(
        0x006d_4570,
        pathfind_points::fn_006d4570(Ptr<_>, f32, Ptr<_>) -> bool
    ))
    .common()
    .family(&EXTRA_DATA)
    .plain(0x006d_4570)
    .inputs(&inputs1(&[Input::F32, Input::Of(&[0, 1])]))
    .float_sweep(FLOAT_SWEEP)
    .setup(|e, case| {
        stand_ins(e);
        let location = e.mem.alloc(0x28);
        point_at(e, location + 4, [ONE, TWO, HALF]);
        if case.word(1) & 1 != 0 {
            // An info word but no loaded mesh: has_triangle false through is_loaded, or
            // mesh_and_triangle false through resolve when the triangle is set.
            let info = e.mem.alloc(0x58);
            e.mem.set_u32(location + 0x10, info);
            e.mem.set_u16(location + 0x24, 1);
        }
        // Translated callees, stood in (see fn_006d4120's test): resolve, the path point
        // array's construct/element/assign/destruct, the empty test, the triangle record and
        // triangle array constructors, and the navmesh holder get.
        e.register_double(0x006d_d6f0, |_, _| ret(0));
        e.register_double(0x006c_f200, |e, a| {
            let vt = vtable(e);
            e.mem.set_u32(a[0], vt);
            e.mem.set_u32(a[0] + 8, 0);
            e.mem.set_u32(a[0] + 0xc, 0);
            ret(a[0])
        });
        e.register_double(0x006c_ee10, |_, _| ret(0));
        e.register_double(0x006c_f900, |_, _| ret(0));
        e.register_double(0x006c_f230, |_, _| ret(0));
        e.register_double(0x0076_b610, |e, a| ret(u32::from(e.mem.u32(a[0] + 8) == 0)));
        e.register_double(0x006d_b4a0, |e, a| {
            let vt = vtable(e);
            e.mem.set_u32(a[0], vt);
            e.mem.set_u32(a[0] + 8, 0);
            e.mem.set_u32(a[0] + 0xc, 0);
            ret(a[0])
        });
        e.register_double(0x006d_b4d0, |_, _| ret(0));
        e.register_double(0x0062_40d0, |_, a| ret(a[0]));
        e.register_double(0x0045_8b50, |e, a| ret(e.mem.u32(a[0])));
        // fn_006d4120's callees (reached through the no-info branch).
        let radius_cell = e.mem.alloc(4);
        e.mem.set_u32(radius_cell, TEN);
        e.register_double(0x0040_3e20, move |_, _| ret(radius_cell));
        e.register_double(0x006d_8a00, |_, _| ret(0));
        e.register_double(0x006d_b3b0, |e, a| {
            let vt = vtable(e);
            e.mem.set_u32(a[0], vt);
            e.mem.set_u32(a[0] + 8, 0);
            e.mem.set_u32(a[0] + 0xc, 0);
            ret(a[0])
        });
        e.register_double(0x006d_b3e0, |_, _| ret(0));
        let out = e.mem.alloc(0x20);
        vec![location, bits(case, 0), out]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// 006d3b40: the safe-straight-line solver.
// Cases reach: the origin not resolving (false at once), and the origin resolving but its
// location having no navmesh info (mesh_and_triangle false, holder released, false). The
// point-search, type-0 solver and close-point fallback run native on both sides on the
// parent branch (006d0b10, 006d34d0 are batch addresses, not stood in) and are not driven
// past their first calls here.
// ---------------------------------------------------------------------------

#[test]
fn safe_line_find_point() {
    Diff::new(entry!(
        0x006d_3b40,
        pathfind_points::fn_006d3b40(Ptr<_>, Ptr<_>, u32) -> bool
    ))
    .common()
    .family(&EXTRA_DATA)
    .plain(0x006d_3b40)
    .ignore_calls(&[0x0042_fd70])
    .inputs(&inputs1(&[Input::Of(&[0, 1, 2])]))
    .setup(|e, case| {
        stand_ins(e);
        let request = e.mem.alloc(0xbc);
        // Translated callees, stood in. The resolve answer comes from the case: 0 fails the
        // origin at once, 1 lets it through to mesh_and_triangle (whose zeroed info fails).
        e.register_double(0x0048_d150, |_, a| ret(a[0] + 0xc));
        let resolve = case.word(0) & 1;
        e.register_double(0x006d_dc00, move |_, _| ret(resolve));
        e.register_double(0x0045_8b50, |e, a| ret(e.mem.u32(a[0])));
        e.register_double(0x006d_91d0, |_, _| ret(0));
        e.register_double(0x006e_2420, |_, a| ret(a[0]));
        e.register_double(0x006e_2750, |_, _| ret(0));
        e.register_double(0x006e_2620, |_, _| ret(0));

        e.register_double(0x006d_ad70, |_, _| ret(0));
        e.register_double(0x008b_6800, |_, _| ret(0));
        e.register_double(0x006e_7e70, |_, _| ret(0));
        e.register_double(0x006e_7720, |_, _| ret(0));
        e.register_double(0x0050_7610, |e, a| {
            e.mem.set_f32(a[0] + 0xb0, f32::from_bits(a[1]));
            ret(0)
        });
        vec![request, e.mem.alloc(0x20), 0]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// 006d3780: Pathing::FindSafeStraightLinePathPoint.
// Cases reach the whole wrapper down to fn_006d3b40's first early exit (the origin not
// resolving, stood in): the request construct, both location constructs and assignments,
// both bound vcalls, both radius computations, both radius stores, both distance stores,
// the find and the destruct. The find's deeper branches are 006d3b40's own test's.
// ---------------------------------------------------------------------------

#[test]
fn safe_straight_line_path_point() {
    Diff::new(entry!(
        0x006d_3780,
        pathfind_points::pathing_find_safe_straight_line_path_point(
            Ptr<_>,
            Ptr<_>,
            f32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .family(&EXTRA_DATA)
    .plain(0x006d_3780)
    .ignore_calls(&[0x0042_fd70])
    .inputs(&inputs1(&[Input::F32, Input::Of(&[0, 1])]))
    .float_sweep(FLOAT_SWEEP)
    .setup(|e, case| {
        stand_ins(e);
        // The exe's double and float globals the radius maths reads, and the default maximum
        // distance the request constructor fills in (`2048.0f`, `01018bfc`).
        e.map(0x0101_8000, 0x1000);
        e.mem.set_u32(0x0101_8bfc, 0x4580_0000);
        e.mem.set_u64(0x0106_b9e8, 0.9f64.to_bits());
        e.mem.set_u64(0x0101_1588, 0.5f64.to_bits());
        e.mem.set_u32(0x0101_e340, 0x4200_0000); // 32.0f32
                                                 // Two references whose vtable slots +0x1dc and +0x1d8 write the bound corners.
        let bounds_vtable = e.mem.alloc(0x1e0);
        for slot in (0..0x1e0).step_by(4) {
            e.mem.set_u32(bounds_vtable + slot, VT_FN + slot);
        }
        let max_corner = point(e, [0x4248_0000, 0x4248_0000, 0]); // 50.0, 50.0
        let min_corner = point(e, [0x4120_0000, 0x4120_0000, 0]); // 10.0, 10.0
        e.register_double(VT_FN + 0x1dc, move |e, a| {
            copy3(e, a[1], max_corner);
            ret(a[1])
        });
        e.register_double(VT_FN + 0x1d8, move |e, a| {
            copy3(e, a[1], min_corner);
            ret(a[1])
        });
        let from = e.mem.alloc(0x10);
        let to = e.mem.alloc(0x10);
        e.mem.set_u32(from, bounds_vtable);
        e.mem.set_u32(to, bounds_vtable);
        // Translated callees, stood in: the location construct-at-reference (the location is
        // its own address), the location destruct, the scale (1.0), the minimum-distance
        // store, the request origin, and the resolve that fails the solver's origin.
        e.register_double(0x006d_cd70, |_, a| ret(a[0]));
        e.register_double(0x004f_f7e0, |_, _| ret(0));
        e.register_double(0x0056_7400, |_, _| ret_f(1.0));
        e.register_double(0x0050_7610, |e, a| {
            e.mem.set_f32(a[0] + 0xb0, f32::from_bits(a[1]));
            ret(0)
        });
        e.register_double(0x0048_d150, |_, a| ret(a[0] + 0xc));
        let resolve = case.word(1) & 1;
        e.register_double(0x006d_dc00, move |_, _| ret(resolve));
        e.register_double(0x0045_8b50, |e, a| ret(e.mem.u32(a[0])));
        e.register_double(0x006d_91d0, |_, _| ret(0));
        e.register_double(0x006e_2420, |_, a| ret(a[0]));
        e.register_double(0x006e_2750, |_, _| ret(0));
        e.register_double(0x006e_2620, |_, _| ret(0));

        e.register_double(0x006d_ad70, |_, _| ret(0));
        e.register_double(0x008b_6800, |_, _| ret(0));
        e.register_double(0x006e_7e70, |_, _| ret(0));
        e.register_double(0x006e_7720, |_, _| ret(0));
        let out = e.mem.alloc(0x20);
        vec![from, to, bits(case, 0), out]
    })
    .run()
    .assert_same();
}

/// Copies a point's three words (a local helper of the draft).
fn copy3(e: &mut Engine, to: u32, from: u32) {
    for i in 0..3 {
        let w = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, w);
    }
}

// ---- pathfind_paths ----

const ARGS: u32 = 0x0300_4000;

fn put_args(e: &mut Engine, case: &Case) {
    e.map(ARGS, 0x1000);
    for i in 0..8u32 {
        let w = match case.0.get(i as usize) {
            Some(engine_core::typed::diff::Value::Word(w)) => *w,
            Some(engine_core::typed::diff::Value::F32(b)) => *b,
            _ => 0,
        };
        e.mem.set_u32(ARGS + 4 * i, w);
    }
}

/// A `PathingLocation` (0x28 bytes) with the case's point `i` as its position.
fn paths_location(e: &mut Engine, case: &Case, i: usize) -> u32 {
    let l = e.mem.alloc(0x28);
    point_at(
        e,
        l + 4,
        [bits(case, i), bits(case, i + 1), bits(case, i + 2)],
    );
    l
}

/// The no-op stand-ins every one of these functions' translated callees needs: the scope timer,
/// the teleport search and path pieces that are not native, the array constructors/destructors
/// (the ones that must leave a usable array header get their own below), and the request and
/// location helpers. Each logs its first word so the comparison sees the call order.
fn paths_stand_ins(e: &mut Engine) {
    stand_ins(e);
    for a in [
        0x0040_4eb0, // TIMER_SCOPE_CONSTRUCT
        0x0040_4ee0, // TIMER_SCOPE_DESTROY
        0x006f_33b0, // TELEPORT_SEARCH_CONSTRUCT
        0x006f_3460, // TELEPORT_SEARCH_DESTRUCT
        0x006c_ee30, // TELEPORT_PATH_RESERVE_STEPS
        0x006c_eea0, // TELEPORT_PATH_RESERVE_DOORS
        // (TELEPORT_PATH_CONSTRUCT, 0x006f48b0, is already native: no double.)
        0x006d_d6f0, // LOCATION_RESOLVE_NAVMESH_INFO
        0x006b_8c50, // LOW_PATH_SEARCH_RUN
        0x006b_8420, // LOW_PATH_SEARCH_DESTRUCT
        0x005e_0540, // INFO_ARRAY_DESTRUCT / the solver member's dtor
        0x005e_04f0, // REFERENCE_ARRAY_DESTRUCT
        // (INFO_VALUE_B, 0x006b77b0, is already registered by `stand_ins`.)
        0x0056_8e50, // REFERENCE_GET_POSITION_OWNER
        0x0071_7e50, // NODE_LOCATION
        0x006c_f4c0, // PATH_STEP_ADD
        0x006d_ae00, // PATH_DOOR_ADD
        0x006d_91d0, // NAVMESH_LIST_FILL
        0x006d_dc00, // LOCATION_RESOLVE_CLOSEST
        0x0045_8b50, // NAV_HOLDER_GET
        0x006a_6b70, // NAVMESH_SEARCH_RUN
        0x006a_6b00, // NAVMESH_SEARCH_DESTRUCT
        0x006a_bbb0, // NODE_ARRAY_A_DEFAULT_CONSTRUCT
        // (NODE_ARRAY_B_CONSTRUCT, 0x006ad250, is already native: no double.)
        0x006a_bde0, // NODE_ARRAY_B_DESTRUCT
        0x006d_b0d0, // PATH_ARRAY_RESERVE
        0x006d_b140, // PATH_ARRAY_REMOVE
        0x0049_f3c0, // NODE_ARRAY_REMOVE
        0x0069_6540, // LINE_REACHES
        0x006e_2420, // REQUEST_CONSTRUCT
        0x006e_2620, // REQUEST_COPY_DESTRUCT
        0x006d_adb0, // AVOID_NODE_ARRAY_ASSIGN
        0x0048_d150, // REQUEST_ORIGIN
        0x005c_3420, // LOCATION_COPY_POSITION
        0x0043_90c0, // POINT3_EQUALS
        0x0043_9090, // POINT3_NOT_EQUALS
        0x004b_3800, // POINT3_CROSS
        0x004a_0c10, // POINT3_NORMALIZE
        0x009a_cce0, // COVER_MAX_RESULTS
        0x006d_aeb0, // COVER_RESULTS_RESERVE
        0x006d_af20, // COVER_RESULTS_INSERT
        0x006d_b680, // KEY_ARRAY_CONSTRUCT
        0x006d_b540, // KEY_ARRAY_INSERT
        0x006d_b740, // KEY_ARRAY_DESTRUCT
        0x009a_7c40, // COVER_ACTOR_HEIGHT
        0x0099_e040, // COVER_MAX_DISTANCE
        0x0064_4a50, // COVER_MAX_HEIGHT_CHANGE
        0x0092_3000, // COVER_PROJECTION_VECTOR
        0x0055_7d30, // COVER_SORT_FROM_TARGET
        0x006d_b7a0, // NAVMESH_LIST_B_CONSTRUCT
        0x006c_6ce0, // NAVMESH_LIST_B_DESTRUCT
        0x006d_8a20, // NEARBY_NAVMESHES_FILL_B
        0x0046_1110, // NAVMESH_COVER_ARRAY
        0x0069_1040, // TRIANGLE_EDGE_INFO
        0x006e_4500, // COVER_LOCATION_SET_COVER
    ] {
        e.map(0, 0x1000); // a null pointer's read at +4 lands here and both sides continue
        e.register_double(a, |e, a| {
            log(e, a[0], a[0]);
            ret(0)
        });
    }
    // The teleport search's build: returns the case's flag, logs the path and the four
    // arguments it was given.
    e.register_double(0x006f_34e0, |e, a| {
        for w in &a[3..8] {
            log(e, 0x34e0, *w);
        }
        ret(e.mem.u32(ARGS))
    });
    // The teleport path's length: a float from the case.

    // The location's position copy: copies the three words at +4, returns `out`.
    e.register_double(0x005c_3420, |e, a| {
        for i in 0..3 {
            let w = e.mem.u32(a[0] + 4 + 4 * i);
            e.mem.set_u32(a[1] + 4 * i, w);
        }
        ret(a[1])
    });
    // The request's origin: this + 0x0C.
    e.register_double(0x0048_d150, |_, a| ret(a[0] + 0xc));
    // The navmesh list fill: one entry whose holder word points at the mesh stored in ARGS+8.
    e.register_double(0x006d_91d0, |e, a| {
        let holder = e.mem.alloc(4);
        e.mem.set_u32(holder, e.mem.u32(ARGS + 8));
        let data = e.mem.alloc(4);
        e.mem.set_u32(data, holder);
        e.mem.set_u32(a[0] + 4, data);
        e.mem.set_u32(a[0] + 8, 1);
        ret(0)
    });
    // The holder's navmesh pointer: the word itself.
    e.register_double(0x0045_8b50, |e, a| ret(e.mem.u32(a[0])));
    // Resolve-to-closest: the flag in ARGS+12 for `from`, ARGS+16 for `to` (matched by address).
    e.register_double(0x006d_dc00, |e, a| {
        let which = if a[0] == e.mem.u32(ARGS + 20) { 12 } else { 16 };
        ret(e.mem.u32(ARGS + which))
    });
    // Resolve navmesh info: ARGS+24 for `from`, ARGS+28 for `to`.
    e.register_double(0x006d_d6f0, |e, a| {
        let which = if a[0] == e.mem.u32(ARGS + 20) { 24 } else { 28 };
        ret(e.mem.u32(ARGS + which))
    });
    // The info and reference array constructors: a real header over a fresh buffer.
    for a in [0x005e_0510, 0x005e_04c0] {
        e.register_double(a, |e, a| {
            let data = e.mem.alloc(0x40);
            let vt = vtable(e);
            e.mem.set_u32(a[0], vt);
            e.mem.set_u32(a[0] + 4, data);
            e.mem.set_u32(a[0] + 8, 0);
            e.mem.set_u32(a[0] + 0xc, 0x10);
            ret(a[0])
        });
    }
    // The low-path search run: appends two reference words to the reference array (a[7]) and
    // returns ARGS+32.
    e.register_double(0x006b_8c50, |e, a| {
        let data = e.mem.u32(a[7] + 4);
        e.mem.set_u32(data, e.mem.u32(ARGS + 36));
        e.mem.set_u32(data + 4, 0);
        e.mem.set_u32(a[7] + 8, 2);
        ret(e.mem.u32(ARGS + 32))
    });
    e.register_double(0x0056_8e50, |_, a| ret(a[0]));
    e.register_double(0x0071_7e50, |e, _a| {
        // The owner's "location": point at a fresh point built from the case.
        let p = e.mem.alloc(0x10);
        for i in 0..3 {
            e.mem.set_u32(p + 4 * i, e.mem.u32(ARGS + 0x28 + 4 * i));
        }
        ret(p)
    });
    e.register_double(0x006c_f4c0, |e, a| {
        log(e, 0xf4c0, a[0]);
        for i in 0..3 {
            log(e, 0xf4c0, e.mem.u32(a[1] + 4 * i));
        }
        ret(0)
    });
    e.register_double(0x006d_ae00, |e, a| {
        log(e, 0xae00, a[0]);
        for i in 0..4 {
            log(e, 0xae00, e.mem.u32(a[1] + 4 * i));
        }
        ret(0)
    });
}

#[test]
fn pathfind_paths_triangle_record_assign() {
    Diff::new(entry!(
        0x006d_4ce0,
        pathfind_paths::fn_006d4ce0(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .common()
    .plain(0x006d_4ce0)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        let this = e.mem.alloc(0x10);
        let other = e.mem.alloc(0x10);
        for i in 0..4 {
            e.mem
                .set_u32(other + 4 * i, case.word(0).wrapping_mul(i + 1));
        }
        e.mem.set_u16(other + 8, case.word(1) as u16);
        e.mem.set_u8(other + 10, case.word(1) as u8);
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn pathfind_paths_build_teleport_door_path() {
    // Cases reach both outcomes of `TeleportDoorSearch::BuildNodePath`: the positions are
    // copied to the path's start and end only when it found a path.
    Diff::new(entry!(
        0x006d_4d20,
        pathfind_paths::pathing_build_teleport_door_path(
            Ptr<_>,
            Ptr<_>,
            Ptr<_>,
            u32,
            f32,
            u32,
            u32,
        ) -> bool
    ))
    .common()
    .plain(0x006d_4d20)
    .inputs(&[
        Input::Flag,
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Word,
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
    ])
    .setup(|e, case| {
        paths_stand_ins(e);
        put_args(e, case);
        let from = paths_location(e, case, 8);
        let to = paths_location(e, case, 11);
        let path = e.mem.alloc(0x38);
        vec![
            from,
            to,
            path,
            case.word(1),
            bits(case, 8),
            case.word(2),
            case.word(3),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn pathfind_paths_compute_teleport_door_path_length() {
    // Drives `pathing_build_teleport_door_path` (0x006d4d20, a batch address: its translation
    // runs until the parent registers it) through the same stand-ins. Cases reach the found
    // branch (the path's `ComputeLength`, a case float) and the not-found branch (`FLT_MAX`).
    Diff::new(entry!(
        0x006d_4eb0,
        pathfind_paths::pathing_compute_teleport_door_path_length(
            Ptr<_>,
            Ptr<_>,
            f32,
            u32,
            u32,
        ) -> f32
    ))
    .common()
    .plain(0x006d_4eb0)
    .inputs(&[
        Input::Flag,
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Word,
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
    ])
    .setup(|e, case| {
        paths_stand_ins(e);
        put_args(e, case);
        vec![
            paths_location(e, case, 8),
            paths_location(e, case, 11),
            bits(case, 8),
            case.word(2),
            case.word(3),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn pathfind_paths_build_low_path() {
    // The flag words pick: both locations resolve or not, and the low-path search's outcome.
    // Reached branches: the low-path success with one non-null reference (a door entry and a
    // second step are appended, the ends copied), the search's failure (teleport fallback),
    // and each location failing to resolve (teleport fallback with argument 0 and 0.0).
    Diff::new(entry!(
        0x006d_4f70,
        pathfind_paths::pathing_build_low_path(Ptr<_>, Ptr<_>, Ptr<_>, u32, u32) -> bool
    ))
    .common()
    .plain(0x006d_4f70)
    .inputs(&inputs1(&[
        Input::Of(&[1, 0]),
        Input::Of(&[1, 0]),
        Input::Of(&[1, 0]),
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Word,
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
    ]))
    .setup(|e, case| {
        paths_stand_ins(e);
        put_args(e, case);
        let from = paths_location(e, case, 8);
        let to = paths_location(e, case, 11);
        // ARGS+20 is `from` for the resolve stand-ins; the search's reference and point words.
        e.mem.set_u32(ARGS + 20, from);
        e.mem.set_u32(ARGS + 36, case.word(3).wrapping_add(0x1000));
        e.mem.set_u32(ARGS + 0x28, ONE);
        e.mem.set_u32(ARGS + 0x2c, TWO);
        e.mem.set_u32(ARGS + 0x30, TEN);
        vec![from, to, e.mem.alloc(0x38), case.word(3), case.word(4)]
    })
    .run()
    .assert_same();
}

// NOTE: 0x006c9170 / 0x006c93d0 / 0x006c93f0 are already native (pathbuilder), so they are not
// registered here; the wrappers run them through `.common()`. fn_006d0b80 (batch) runs its
// translation, which needs the 0x005e0540 stand-in above.

#[test]
fn pathfind_paths_solver_method_5340() {
    Diff::new(entry!(
        0x006d_5340,
        pathfind_paths::fn_006d5340(Ptr<_>, Ptr<_>, u32, u32) -> u32
    ))
    .common()
    .plain(0x006d_5340)
    .inputs(&[Input::Word; 8])
    .setup(|e, case| {
        paths_stand_ins(e);
        put_args(e, case);
        vec![
            e.mem.alloc(0xb0),
            e.mem.alloc(0x44),
            case.word(0),
            case.word(1),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn pathfind_paths_solver_method_53b0() {
    Diff::new(entry!(
        0x006d_53b0,
        pathfind_paths::fn_006d53b0(Ptr<_>, Ptr<_>) -> u32
    ))
    .common()
    .plain(0x006d_53b0)
    .inputs(&[Input::Word; 8])
    .setup(|e, case| {
        paths_stand_ins(e);
        put_args(e, case);
        vec![e.mem.alloc(0xb0), e.mem.alloc(0x44)]
    })
    .run()
    .assert_same();
}

#[test]
fn pathfind_paths_solver_method_5420() {
    Diff::new(entry!(
        0x006d_5420,
        pathfind_paths::fn_006d5420(Ptr<_>, Ptr<_>, u32) -> u32
    ))
    .common()
    .plain(0x006d_5420)
    .inputs(&[Input::Word; 8])
    .setup(|e, case| {
        paths_stand_ins(e);
        put_args(e, case);
        vec![e.mem.alloc(0xb0), e.mem.alloc(0x44), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn pathfind_paths_store_point_61b0() {
    Diff::new(entry!(
        0x006d_61b0,
        pathfind_paths::fn_006d61b0(Ptr<_>, Ptr<_>)
    ))
    .common()
    .plain(0x006d_61b0)
    .inputs(&P3)
    .float_sweep(FLOAT_SWEEP)
    .setup(|e, case| {
        stand_ins(e);
        vec![e.mem.alloc(0x20), case_point(e, case, 0)]
    })
    .run()
    .assert_same();
}

#[test]
fn pathfind_paths_avoid_node_assign_61e0() {
    Diff::new(entry!(
        0x006d_61e0,
        pathfind_paths::fn_006d61e0(Ptr<_>, u32)
    ))
    .common()
    .plain(0x006d_61e0)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        paths_stand_ins(e);
        let r = e.mem.alloc(0xb0);
        vec![r, case.word(1)]
    })
    .run()
    .assert_same();
}

/// The `fn_006d5490` stand-ins: the navmesh search run fills the path array (a[4]) with
/// ARGS+40 node blocks (each a 0x14-byte search node with a point at +8) and the node array
/// (a[5]) with matching portal entries, and returns ARGS+44. `0069_6540` (the line test) returns
/// ARGS+48.
fn navmesh_path_stand_ins(e: &mut Engine) {
    paths_stand_ins(e);
    e.register_double(0x006a_6b70, |e, a| {
        let n = e.mem.u32(ARGS + 40).min(4);
        let nodes_data = e.mem.alloc(0x20 * n.max(1));
        let path_data = e.mem.alloc(0x14 * n.max(1));
        for i in 0..n {
            let node = path_data + 0x14 * i;
            let portal = nodes_data + 0x20 * i;
            // The node: mesh word, triangle at +4, point at +8.
            e.mem.set_u32(node, e.mem.u32(ARGS + 8));
            e.mem.set_u16(node + 4, i as u16);
            for j in 0..3 {
                e.mem
                    .set_u32(node + 8 + 4 * j, e.mem.u32(ARGS + 0x30 + 4 * j) + 4 * i);
            }
            // The portal entry: navmesh, triangle, edge.
            e.mem.set_u32(portal, e.mem.u32(ARGS + 8));
            e.mem.set_u16(portal + 4, i as u16);
            e.mem.set_u32(portal + 8, 0);
        }
        e.mem.set_u32(a[4] + 4, path_data);
        e.mem.set_u32(a[4] + 8, n);
        e.mem.set_u32(a[4] + 0xc, 0x20);
        e.mem.set_u32(a[5] + 4, nodes_data);
        e.mem.set_u32(a[5] + 8, n);
        e.mem.set_u32(a[5] + 0xc, 0x20);
        log(e, 0x6b70, n);
        ret(e.mem.u32(ARGS + 44))
    });
    e.register_double(0x006a_bbb0, |e, a| {
        let data = e.mem.alloc(0x40);
        let vt = vtable(e);
        e.mem.set_u32(a[0], vt);
        e.mem.set_u32(a[0] + 4, data);
        e.mem.set_u32(a[0] + 8, 0);
        e.mem.set_u32(a[0] + 0xc, 4);
        ret(a[0])
    });
    e.register_double(0x006d_b0d0, |e, a| {
        // Reserve: grow the buffer, keep the contents.
        let old = e.mem.u32(a[0] + 4);
        let old_size = e.mem.u32(a[0] + 8);
        let data = e.mem.alloc(0x14 * a[1]);
        for i in 0..old_size {
            e.mem.set_u32(data + 0x14 * i, e.mem.u32(old + 0x14 * i));
        }
        e.mem.set_u32(a[0] + 4, data);
        e.mem.set_u32(a[0] + 0xc, a[1]);
        ret(0)
    });
    e.register_double(0x006d_b140, |e, a| {
        // Remove `count` entries from `first` by shifting the 0x14-byte elements down.
        let data = e.mem.u32(a[0] + 4);
        let size = e.mem.u32(a[0] + 8);
        for i in a[1]..size {
            for j in 0..0x14 / 4 {
                let w = e.mem.u32(data + 0x14 * i + 4 * j);
                e.mem.set_u32(data + 0x14 * (i - a[1] + a[2]) + 4 * j, w);
            }
        }
        e.mem.set_u32(a[0] + 8, size - a[2]);
        ret(0)
    });
    e.register_double(0x0049_f3c0, |e, a| {
        let data = e.mem.u32(a[0] + 4);
        let size = e.mem.u32(a[0] + 8);
        for i in a[1]..size {
            for j in 0..0x20 / 4 {
                let w = e.mem.u32(data + 0x20 * i + 4 * j);
                e.mem.set_u32(data + 0x20 * (i - a[1] + a[2]) + 4 * j, w);
            }
        }
        e.mem.set_u32(a[0] + 8, size - a[2]);
        ret(0)
    });
    e.register_double(0x0069_6540, |e, _| ret(e.mem.u32(ARGS + 48)));
}

#[test]
fn pathfind_paths_navmesh_path_5490() {
    // The flag words choose: `from`/`to` resolve (ARGS+12/16), the search's outcome (ARGS+44),
    // the path's node count (ARGS+40: 1, 2 and 3 nodes reach the no-last-move, the
    // last-node-move-without-smoothing and the smoothing branches), whether the line still
    // reaches (ARGS+48), and whether `out_length` is given (word 5: 0 or a block). The early
    // exits reached: both fail to resolve (returns true), only `to` fails, `from`'s mesh lookup
    // fails, `to`'s mesh lookup fails, and the search fails (each stores the straight-line
    // distance when `out_length` is given).
    Diff::new(entry!(
        0x006d_5490,
        pathfind_paths::fn_006d5490(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>) -> bool
    ))
    .common()
    .plain(0x006d_5490)
    .inputs(&inputs1(&[
        Input::Of(&[1, 0]),
        Input::Of(&[1, 0]),
        Input::Of(&[1, 0]),
        Input::Of(&[1, 3, 0]),
        Input::Of(&[1, 0]),
        Input::Of(&[0, 1]),
        Input::Word,
        Input::Word,
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
    ]))
    .setup(|e, case| {
        navmesh_path_stand_ins(e);
        put_args(e, case);
        let from = paths_location(e, case, 8);
        let to = paths_location(e, case, 11);
        e.mem.set_u32(ARGS + 20, from);
        e.mem.set_u32(ARGS + 12, case.word(0));
        e.mem.set_u32(ARGS + 16, case.word(1));
        e.mem.set_u32(ARGS + 40, case.word(3));
        e.mem.set_u32(ARGS + 44, case.word(2));
        e.mem.set_u32(ARGS + 48, case.word(4));
        let nav = e.mem.alloc(0x108);
        e.mem.set_u32(ARGS + 8, nav); // the "navmesh"
        let out_length = if case.word(5) == 0 { 0 } else { e.mem.alloc(4) };
        vec![
            from,
            to,
            e.mem.alloc(0xb0),
            out_length,
            e.mem.alloc(0x10), // an out_path array header (vtable filled below)
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn pathfind_paths_compute_low_path_distance() {
    // Like the teleport-door length test: drives `pathing_build_low_path` (batch 0x006d4f70)
    // through the low-path stand-ins; found stores the path length (a case float), not found
    // stores 0.0.
    Diff::new(entry!(
        0x006d_6200,
        pathfind_paths::pathing_compute_low_path_distance(Ptr<_>, Ptr<_>, Ptr<_>) -> bool
    ))
    .common()
    .plain(0x006d_6200)
    .inputs(&inputs1(&[
        Input::Of(&[1, 0]),
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Word,
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
    ]))
    .setup(|e, case| {
        paths_stand_ins(e);
        put_args(e, case);
        e.mem.set_u32(ARGS + 24, 1);
        e.mem.set_u32(ARGS + 28, 1);
        e.mem.set_u32(ARGS + 32, case.word(0));
        let from = paths_location(e, case, 8);
        e.mem.set_u32(ARGS + 20, from);
        vec![from, paths_location(e, case, 11), e.mem.alloc(4)]
    })
    .run()
    .assert_same();
}

#[test]
fn pathfind_paths_62c0() {
    // The wrapper passes two null pointers, so it reaches only the no-length, local-path form of
    // `fn_006d5490` (batch 0x006d5490, run through its translation until registered).
    Diff::new(entry!(
        0x006d_62c0,
        pathfind_paths::fn_006d62c0(Ptr<_>, Ptr<_>, Ptr<_>) -> bool
    ))
    .common()
    .plain(0x006d_62c0)
    .inputs(&inputs1(&[
        Input::Of(&[1, 0]),
        Input::Of(&[1, 0]),
        Input::Of(&[1, 0]),
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Word,
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
    ]))
    .setup(|e, case| {
        navmesh_path_stand_ins(e);
        put_args(e, case);
        let from = paths_location(e, case, 8);
        e.mem.set_u32(ARGS + 20, from);
        e.mem.set_u32(ARGS + 12, case.word(0));
        e.mem.set_u32(ARGS + 16, case.word(1));
        e.mem.set_u32(ARGS + 40, 2);
        e.mem.set_u32(ARGS + 44, case.word(2));
        let nav = e.mem.alloc(0x108);
        e.mem.set_u32(ARGS + 8, nav);
        vec![from, paths_location(e, case, 11), e.mem.alloc(0xb0)]
    })
    .run()
    .assert_same();
}

#[test]
fn pathfind_paths_cover_search_62e0() {
    // One navmesh with one cover triangle. The request's flag bytes (from the case words) pick
    // the branches: actor location zero or not, sort-from-target, projection vector zero or
    // not, behind-target, both-sides, farthest-first, hide-cover, can-crouch, the max results
    // limit. Reached cheaply: the not-a-cover-triangle continue (triangle flags word), the
    // too-far continue (fMaxCoverDistance), the height continue (fMaxHeightChange), the
    // wrong-side continue (bFindBothSides off), the class-below-4 and class-too-low continues
    // (TRIANGLE_EDGE_INFO's class), the edge-test continue (segments_cross is native), and the
    // accept path (insert into keys and results, stop at iMaxResults).
    Diff::new(entry!(
        0x006d_62e0,
        pathfind_paths::fn_006d62e0(Ptr<_>, Ptr<_>) -> u32
    ))
    .common()
    .plain(0x006d_62e0)
    .inputs(&[
        Input::Word, // request flag byte bundle
        Input::Word, // iMaxResults / distances seed
        Input::F32,  // fMaxCoverDistance
        Input::F32,  // fMaxHeightChange
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Word,
    ])
    .setup(|e, case| {
        paths_stand_ins(e);
        put_args(e, case);
        let w = world(e);
        // The mesh's cover triangle array at +0x78: one entry, triangle 1.
        let covers_data = e.mem.alloc(2);
        e.mem.set_u16(covers_data, 1);
        let covers = array(e, covers_data, 1, 1);
        e.mem.set_u32(w.mesh + 0x78, covers);
        // Triangle 1 carries cover flags (`0x0fbe0000` in its word at +0xC).
        let tdata = e.mem.u32(w.mesh + 0x38 + 4);
        e.mem.set_u32(tdata + 0x10 + 0xc, 0x0fbe_0000);
        // The request (a PathingRequestCover, 0xEC bytes): threat, distances, flags, projection,
        // actor location, origin location at +0x0C.
        let request = e.mem.alloc(0xec);
        point_at(e, request + 0xb0, [ONE, TWO, HALF]); // Threat
        e.mem.set_u32(request + 0xbc, bits(case, 2)); // fMaxCoverDistance
        e.mem.set_u32(request + 0xc0, ONE); // fActorCrouchHeight
        e.mem.set_u32(request + 0xc4, bits(case, 3)); // fMaxHeightChange
        e.mem.set_u32(request + 0xc8, case.word(1).max(1)); // iMaxResults
        let flags = case.word(0);
        e.mem.set_u8(request + 0xcc, (flags & 1) as u8); // bCanCrouch
        e.mem.set_u8(request + 0xcd, ((flags >> 1) & 1) as u8); // bFindBothSides
        e.mem.set_u8(request + 0xce, ((flags >> 2) & 1) as u8); // bFindBehindTarget
        e.mem.set_u8(request + 0xcf, ((flags >> 3) & 1) as u8); // bSortFarthestFirst
        e.mem.set_u8(request + 0xd0, ((flags >> 4) & 1) as u8); // bSortDistanceFromTarget
        e.mem.set_u8(request + 0xd1, ((flags >> 5) & 1) as u8); // bHideCover
        if flags & (1 << 6) == 0 {
            point_at(e, request + 0xd4, [0, 0, 0]); // zero projection vector
        } else {
            point_at(e, request + 0xd4, [ONE, 0, 0]);
        }
        point_at(e, request + 0xe0, [TWO, TWO, TWO]); // ActorLocation
        point_at(e, request + 0x0c + 4, [ONE, ONE, ONE]); // Origin position
                                                          // The edge info: class 4, both flags set.
        e.register_double(0x0069_1040, |e, a| {
            e.mem.set_u16(a[2], 4);
            e.mem.set_u8(a[3], 1);
            e.mem.set_u8(a[4], 1);
            ret(0)
        });
        // The nearby-navmesh fill: one entry, a holder holding the mesh.
        e.register_double(0x006d_8a20, |e, a| {
            let holder = e.mem.alloc(4);
            e.mem.set_u32(holder, e.mem.u32(ARGS + 8));
            let data = e.mem.alloc(4);
            e.mem.set_u32(data, holder);
            e.mem.set_u32(a[2] + 4, data);
            e.mem.set_u32(a[2] + 8, 1);
            ret(0)
        });
        e.mem.set_u32(ARGS + 8, w.mesh);
        // The cover request accessors that are not native read the request directly.
        e.register_double(0x009a_cce0, |e, a| ret(e.mem.u32(a[0] + 0xc8)));
        let buf = e.mem.alloc(0x54 * 4);
        vec![request, array(e, buf, 0, 4)]
    })
    .run()
    .assert_same();
}

// ---- pathfind_query ----

/// The branch flags the query stand-ins read: bit 0 resolve navmesh info, bit 1 resolve closest,
/// bit 2 navmesh probe A, bit 3 probe B, bit 4-5 filter's answer. +4 holds the world's info.
const QFLAGS: u32 = 0x0301_0000;

/// The stand-ins for the query functions' callees that are not native: the scope timers, the
/// location resolve/construct/destruct/set/copy helpers, the random float, the navmesh probes
/// and `fn_006d7a20` with its `00631820`.
fn query_stand_ins(e: &mut Engine, info: u32) {
    e.map(QFLAGS, 0x1000);
    e.mem.set_u32(QFLAGS + 4, info);
    e.map(0, 0x1000); // a null pointer's read at +4 lands here and both sides continue
    e.register_double(0, |_, _| ret(0)); // a virtual slot read through a null vtable
    e.register_double(0x0040_4eb0, |_, _| ret(0));
    e.register_double(0x0040_4ee0, |_, _| ret(0));
    // `ResolveNavMeshInfo`: a location that has an info answers yes; a bare one gets the world's
    // info and triangle 1 when QFLAGS bit 0 is set, else no.
    e.register_double(0x006d_d6f0, |e, a| {
        e.map(0, 0x1000); // a null pointer's read at +4 lands here and both sides continue
        if e.mem.u32(a[0] + 0x10) != 0 {
            return ret(1);
        }
        if e.mem.u32(QFLAGS) & 1 != 0 {
            e.mem.set_u32(a[0] + 0x10, e.mem.u32(QFLAGS + 4));
            e.mem.set_u16(a[0] + 0x24, 1);
            ret(1)
        } else {
            ret(0)
        }
    });
    // `ResolveToClosestNavmeshAndTriangle`: QFLAGS bit 1.
    e.register_double(0x006d_dc00, |e, _| ret((e.mem.u32(QFLAGS) >> 1) & 1));
    // `PathingLocation(point, cell, world space)` at a mesh point: vtable, point, info, triangle.
    e.register_double(0x006d_d010, |e, a| {
        e.mem.set_u32(a[0], 0x0102_583c);
        for i in 0..3 {
            e.mem.set_u32(a[0] + 4 + 4 * i, e.mem.u32(a[1] + 4 * i));
        }
        e.mem.set_u32(a[0] + 0x10, a[2]);
        e.mem.set_u16(a[0] + 0x24, a[3] as u16);
        ret(a[0])
    });
    e.register_double(0x004f_f7e0, |_, _| ret(0));
    // Copies the position (+4) to `out`.
    e.register_double(0x005c_3420, |e, a| {
        for i in 0..3 {
            e.mem.set_u32(a[1] + 4 * i, e.mem.u32(a[0] + 4 + 4 * i));
        }
        ret(a[1])
    });
    e.register_double(0x006d_d3e0, |e, a| {
        e.mem.set_u32(a[0] + 0x10, a[1]);
        ret(0)
    });
    e.register_double(0x006d_d4d0, |e, a| {
        e.mem.set_u16(a[0] + 0x24, a[1] as u16);
        ret(0)
    });
    e.register_double(0x006d_d460, |e, a| {
        for i in 0..3 {
            e.mem.set_u32(a[0] + 4 + 4 * i, e.mem.u32(a[1] + 4 * i));
        }
        ret(0)
    });
    // A random float in [min, max]: the midpoint, as a double in ST0.
    e.register_double(0x0047_6b70, |_, a| {
        ret_f((f64::from(f32::from_bits(a[0])) + f64::from(f32::from_bits(a[1]))) / 2.0)
    });
    // The navmesh probes: QFLAGS bits 2 and 3; probe A stores the point in `out` when it answers yes.
    e.register_double(0x0069_7c10, |e, a| {
        let yes = (e.mem.u32(QFLAGS) >> 2) & 1;
        if yes != 0 {
            for i in 0..3 {
                e.mem.set_u32(a[3] + 4 * i, e.mem.u32(a[1] + 4 * i));
            }
        }
        ret(yes)
    });
    e.register_double(0x0069_7670, |e, _| ret((e.mem.u32(QFLAGS) >> 3) & 1));
    // `fn_006d7a20` (the unit's own entry) over `00631820`: whether the first words of the two
    // holders differ. The entry itself stays the translation's stub, so no double at 006d7a20.
    e.register_double(0x0063_1820, |e, a| {
        ret(u32::from(e.mem.u32(a[0]) != e.mem.u32(a[1])))
    });
}

/// A cover request (0xEC bytes) filled with the case's words.
fn cover_request_case(e: &mut Engine, case: &Case) -> u32 {
    let r = e.mem.alloc(0xec);
    for i in 0..0x3b {
        e.mem
            .set_u32(r + 4 * i, case.word(0).wrapping_mul(i as u32 + 1));
    }
    r
}

#[test]
fn query_threat() {
    Diff::new(entry!(
        0x006d_6d60,
        pathfind_query::fn_006d6d60(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .common()
    .plain(0x006d_6d60)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        vec![cover_request_case(e, case), outs(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn query_actor_crouch_height() {
    Diff::new(entry!(
        0x006d_6d90,
        pathfind_query::fn_006d6d90(Ptr<_>) -> f32
    ))
    .common()
    .plain(0x006d_6d90)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        vec![cover_request_case(e, case)]
    })
    .run()
    .assert_same();
}

#[test]
fn query_flag_bytes() {
    // The five byte accessors (+0xCC to +0xD1), one comparison each.
    Diff::new(entry!(
        0x006d_6db0,
        pathfind_query::fn_006d6db0(Ptr<_>) -> u8
    ))
    .common()
    .plain(0x006d_6db0)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        vec![cover_request_case(e, case)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x006d_6dd0,
        pathfind_query::fn_006d6dd0(Ptr<_>) -> u8
    ))
    .common()
    .plain(0x006d_6dd0)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        vec![cover_request_case(e, case)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x006d_6df0,
        pathfind_query::fn_006d6df0(Ptr<_>) -> u8
    ))
    .common()
    .plain(0x006d_6df0)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        vec![cover_request_case(e, case)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x006d_6e10,
        pathfind_query::fn_006d6e10(Ptr<_>) -> u8
    ))
    .common()
    .plain(0x006d_6e10)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        vec![cover_request_case(e, case)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x006d_6e30,
        pathfind_query::fn_006d6e30(Ptr<_>) -> u8
    ))
    .common()
    .plain(0x006d_6e30)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        vec![cover_request_case(e, case)]
    })
    .run()
    .assert_same();
}

#[test]
fn query_cover_location_new() {
    Diff::new(entry!(
        0x006d_6e50,
        pathfind_query::fn_006d6e50(Ptr<_>, u32, u32, u16) -> Ptr<_>
    ))
    .common()
    .plain(0x006d_6e50)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        let w = world(e);
        query_stand_ins(e, w.info);
        let this = e.mem.alloc(0x54);
        for i in 0..0x15 {
            e.mem.set_u32(this + 4 * i, 0x6b6b_6b6b);
        }
        let position = point(e, [case.word(0), case.word(1), ONE]);
        vec![this, position, w.info, case.word(0) & 0xffff]
    })
    .run()
    .assert_same();
}

#[test]
fn query_cover_location_points() {
    Diff::new(entry!(
        0x006d_6ee0,
        pathfind_query::fn_006d6ee0(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>)
    ))
    .common()
    .plain(0x006d_6ee0)
    .inputs(&inputs(&[&P3, &P3, &P3]))
    .max_cases(64)
    .float_sweep(FLOAT_SWEEP)
    .setup(|e, case| {
        stand_ins(e);
        let this = e.mem.alloc(0x54);
        for i in 0..0x15 {
            e.mem.set_u32(this + 4 * i, 0x6b6b_6b6b);
        }
        vec![
            this,
            case_point(e, case, 0),
            case_point(e, case, 3),
            case_point(e, case, 6),
        ]
    })
    .run()
    .assert_same();
}

/// Cases reach: the location already has navmesh info (out = point), the resolve-closest branch
/// with a found navmesh and triangle (out = the triangle's center) and without (false), and the
/// resolve-closest failure (false).
#[test]
fn find_closest_point_on_navmesh() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006d_6f80,
            pathfind_query::pathing_find_closest_point_on_navmesh(u32, u32, Ptr<_>, Ptr<_>) -> bool
        ))
        .common()
        .family(&engine_typed::extra_data::EXTRA_DATA)
        .by(base)
        .plain(0x006d_6f80)
        .ignore_calls(&[0x0042_fd70])
        .inputs(&inputs(&[&[Input::Of(&[0, 1, 2, 3])], &[Input::Word], &P3]))
        .max_cases(64)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            let w = world(e);
            query_stand_ins(e, w.info);
            // Bit 0: the frame location gets an info; bit 1: resolve-closest answers yes.
            e.mem.set_u32(QFLAGS, case.word(0) & 3);
            let c = cell(e, case.word(1) & 1 == 1);
            let ws = e.mem.u32(c + 0x20);
            vec![ws, c, case_point(e, case, 2), outs(e)]
        })
        .run()
        .assert_same();
    }
}

/// Cases reach: no navmesh info or no navmesh (the random planar offset, out = point + offset,
/// always true), probe A yes with probe B yes (out as the probe left it), probe A yes with probe
/// B no (the closest triangle's center), probe A no (the closest triangle's center), and the
/// closest triangle not found (false).
#[test]
fn find_point_on_nav_mesh() {
    for base in BY_THREAD {
        Diff::new(entry!(
            0x006d_7110,
            pathfind_query::pathing_find_point_on_nav_mesh(u32, u32, Ptr<_>, f32, Ptr<_>) -> bool
        ))
        .common()
        .family(&engine_typed::extra_data::EXTRA_DATA)
        .by(base)
        .plain(0x006d_7110)
        .local_at(0x0046_4ff0, 0, 0x10)
        .inputs(&inputs(&[
            &[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])],
            &P3,
            &[Input::F32Swept(TEN)],
        ]))
        .max_cases(128)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            let w = world(e);
            query_stand_ins(e, w.info);
            // Bits 0 to 3: resolve info, probe A, probe B; the rest unused.
            e.mem.set_u32(QFLAGS, case.word(0) & 0xf);
            let c = cell(e, case.word(0) & 8 == 0);
            let ws = e.mem.u32(c + 0x20);
            vec![ws, c, case_point(e, case, 1), bits(case, 4), outs(e)]
        })
        .run()
        .assert_same();
    }
}

/// A location for the LOS tests: the world's info and triangle 1 when `has_info`, else bare,
/// at the point of the case floats from `i`.
fn query_location(e: &mut Engine, case: &Case, i: usize, info: u32, has_info: bool) -> u32 {
    let l = e.mem.alloc(0x28);
    e.mem.set_u32(l, 0x0102_583c);
    point_at(
        e,
        l + 4,
        [bits(case, i), bits(case, i + 1), bits(case, i + 2)],
    );
    if has_info {
        e.mem.set_u32(l + 0x10, info);
        e.mem.set_u16(l + 0x24, 1);
    }
    l
}

/// The walk goes through `00698060`, whose translation computes in plain `f64`
/// ([`MAIN_WORD_DIFFERS`]), so these compare under the other threads' word only.
/// Cases reach: `to` with no navmesh info (`from`'s answer decides), `to` with navmesh but no
/// triangle, and the walk with no target, with the target mesh and triangle the walk ended in,
/// and with one it did not.
#[test]
fn check_line_of_sight() {
    Diff::new(entry!(
        0x006d_7350,
        pathfind_query::pathing_check_line_of_sight(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>) -> bool
    ))
    .common()
    .family(&engine_typed::extra_data::EXTRA_DATA)
    .by(other_threads)
    .plain(0x006d_7350)
    .local_at(0x0046_4ff0, 0, 0x10)
    .translation_calls_plainly(&[0x006d_74c0, 0x006d_7a20])
    .inputs(&inputs(&[
        &[Input::Of(&[
            0, 1, 2, 3, 4, 8, 0x10, 0x20, 0x21, 0x22, 0x24, 0x28, 0x2c, 0x30, 0x38, 0x3f,
        ])],
        &P3,
        &P3,
    ]))
    .max_cases(128)
    .float_sweep(FLOAT_SWEEP)
    .setup(|e, case| {
        let w = world(e);
        query_stand_ins(e, w.info);
        let flags = case.word(0);
        e.mem.set_u32(QFLAGS, flags);
        let from = query_location(e, case, 1, w.info, flags & 1 != 0);
        let to = query_location(e, case, 4, w.info, flags & 2 != 0);
        let result = if flags & 4 != 0 { e.mem.alloc(0x28) } else { 0 };
        let filter = if flags & 8 != 0 {
            let vt = vtable(e);
            e.register_double(VT_FN, |e, _| ret((e.mem.u32(QFLAGS) >> 5) & 1));
            vt
        } else {
            0
        };
        vec![from, to, result, filter]
    })
    .run()
    .assert_same();
}

#[test]
fn check_line_of_sight_ov2() {
    Diff::new(entry!(
        0x006d_7490,
        pathfind_query::pathing_check_line_of_sight_ov2(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>) -> bool
    ))
    .common()
    .family(&engine_typed::extra_data::EXTRA_DATA)
    .by(other_threads)
    .plain(0x006d_7490)
    .local_at(0x0046_4ff0, 0, 0x10)
    .translation_calls_plainly(&[0x006d_74c0, 0x006d_7a20])
    .inputs(&inputs(&[
        &[Input::Of(&[
            0, 1, 2, 3, 4, 8, 0x10, 0x20, 0x21, 0x22, 0x24, 0x28, 0x2c, 0x30, 0x38, 0x3f,
        ])],
        &P3,
        &P3,
    ]))
    .max_cases(128)
    .float_sweep(FLOAT_SWEEP)
    .setup(|e, case| {
        let w = world(e);
        query_stand_ins(e, w.info);
        let flags = case.word(0);
        e.mem.set_u32(QFLAGS, flags);
        let from = query_location(e, case, 1, w.info, flags & 1 != 0);
        // `ov2` walks to the location itself: its position is the end point.
        let to = query_location(e, case, 4, w.info, flags & 2 != 0);
        let result = if flags & 4 != 0 { e.mem.alloc(0x28) } else { 0 };
        let filter = if flags & 8 != 0 {
            let vt = vtable(e);
            e.register_double(VT_FN, |e, _| ret((e.mem.u32(QFLAGS) >> 5) & 1));
            vt
        } else {
            0
        };
        vec![from, to, result, filter]
    })
    .run()
    .assert_same();
}

/// The walk itself. Cases reach: no navmesh info for `start` (the answer is whether the target
/// navmesh is null), `start` with info but no mesh, the end inside the start triangle (no
/// crossing, reached), a crossing the filter refuses (false, `result` at the hit point), a
/// crossing with extra info 1 (refused), a plain crossing into the next triangle, and the
/// target checks at the end.
#[test]
fn check_line_of_sight_walk() {
    Diff::new(entry!(
        0x006d_74c0,
        pathfind_query::fn_006d74c0(Ptr<_>, Ptr<_>, u32, u32, Ptr<_>, Ptr<_>) -> bool
    ))
    .common()
    .family(&engine_typed::extra_data::EXTRA_DATA)
    .by(other_threads)
    .plain(0x006d_74c0)
    .local_at(0x0046_4ff0, 0, 0x10)
    .translation_calls_plainly(&[0x006d_7a20])
    .inputs(&inputs(&[
        &[Input::Of(&[
            0, 1, 2, 3, 4, 8, 0x10, 0x20, 0x21, 0x22, 0x24, 0x28, 0x2c, 0x30, 0x38, 0x3f,
        ])],
        &P3,
        &P3,
    ]))
    .max_cases(256)
    .float_sweep(FLOAT_SWEEP)
    .setup(|e, case| {
        let w = world(e);
        query_stand_ins(e, w.info);
        let flags = case.word(0);
        e.mem.set_u32(QFLAGS, flags);
        let start = query_location(e, case, 1, w.info, flags & 1 != 0);
        let end = case_point(e, case, 4);
        let target_mesh = if flags & 2 == 0 { 0 } else { w.mesh };
        let target_triangle = if flags & 4 == 0 { 0xffffu32 } else { 1u32 };
        let result = if flags & 8 != 0 { e.mem.alloc(0x28) } else { 0 };
        let filter = if flags & 16 != 0 {
            let vt = vtable(e);
            e.register_double(VT_FN, |e, _| ret((e.mem.u32(QFLAGS) >> 5) & 1));
            vt
        } else {
            0
        };
        vec![start, end, target_mesh, target_triangle, result, filter]
    })
    .run()
    .assert_same();
}
