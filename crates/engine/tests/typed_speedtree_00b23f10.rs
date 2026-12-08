//! Differential checks of the frond containers and sort, leaf geometry, and lighting constructor.
//! Every fixture is built in memory. Container allocation, copies, checked iterators and cleanup
//! run the game's translations; the C runtime's `cos` and `sin` run as they are (their x87 path),
//! and `atan2` and the vector/matrix and extents helpers outside this batch have deterministic
//! stand-ins, with their argument bytes and effects compared.
//! Where a case needs an allocation to fail, `MemoryManager::Allocate` stands in under the C
//! runtime's `operator new`, which runs as itself on both sides.
//! Both thread precisions are checked; ROUNDING_BY_THREAD isolates cancellation and subnormal
//! cases that distinguish the running control word.

use engine as _;
use engine_core::prelude::*;

#[path = "speedtree/invalid_parameter_fixture.rs"]
mod invalid_parameter_fixture;
#[path = "speedtree/trig_fixture.rs"]
mod trig_fixture;
use engine_core::typed::diff::{Diff, Input, MAIN_THREAD, OTHER_THREADS};
use engine_core::typed::leaf;
use engine_typed::speedtree::{self, frond_leaf_geometry as native};
use engine_typed::{crt, forms, scene};

/// The lock-free family's helpers this file's typed code reaches with `typed_call!`; their own
/// differential tests are in `typed_lockfree.rs`.
const LOCKFREE_HELPERS: &[u32] = &[
    0x0044_ccd0,
    0x0044_cd00,
    0x0044_d580,
    0x0044_d600,
    0x0044_d670,
    0x0044_e010,
    0x0044_e360,
];

const ONE: u32 = 0x3f80_0000;
const HALF: u32 = 0x3f00_0000;
const SPECIAL: &[u32] = &[
    ONE,
    0,
    0x8000_0000,
    0x3f80_0001,
    0x3f00_0004,
    0x0080_0001,
    0x007f_ffff,
    1,
    0x7f7f_ffff,
    0x7f80_0000,
    0xff80_0000,
    0x7fc0_0001,
    0x7fa0_0002,
];
const ROUNDING_BY_THREAD: [u16; 2] = [MAIN_THREAD, OTHER_THREADS];
/// `MemoryManager::Allocate` (thiscall: the size is its second word), under the C runtime
/// family's `operator new`, which runs as itself: the allocation-failure cases stand in here.
const ALLOCATE: u32 = 0x00aa_3e40;

fn ret(value: u32) -> Ret {
    Ret {
        eax: value,
        ..Ret::default()
    }
}
fn real(value: f64) -> Ret {
    Ret {
        st0: value,
        ..Ret::default()
    }
}
fn double(a: &[u32], i: usize) -> f64 {
    f64::from_bits(u64::from(a[i]) | (u64::from(a[i + 1]) << 32))
}
fn words(e: &mut Engine, at: u32, values: &[u32]) {
    for (i, &v) in (0u32..).zip(values) {
        e.mem.set_u32(at + 4 * i, v);
    }
}
fn block(e: &mut Engine, size: u32) -> u32 {
    let at = e.mem.alloc(size.max(4));
    for i in 0..size {
        e.mem.set_u8(at + i, 0);
    }
    at
}
fn heap(e: &mut Engine, size: u32) -> u32 {
    let at = e.call(0x0040_1000, &args![size.max(4)]).u32();
    for i in 0..size {
        e.mem.set_u8(at + i, 0);
    }
    at
}
fn vector(e: &mut Engine, at: u32, size: u32, count: u32, capacity: u32) -> u32 {
    let proxy = e.call(0x0044_d670, &args![1u32, 0u32]).u32();
    words(e, proxy, &[at, 0]);
    words(e, at, &[proxy, 0, 0]);
    let data = if capacity == 0 {
        0
    } else {
        heap(e, size * capacity)
    };
    words(
        e,
        at + 0xc,
        &[data, data + size * count, data + size * capacity],
    );
    data
}
fn vertices(e: &mut Engine, at: u32, count: u32, capacity: u32, salt: u32) -> u32 {
    let data = vector(e, at, 0x38, count, capacity);
    for i in 0..count * 14 {
        e.mem.set_u32(data + 4 * i, salt.wrapping_add(i * 1237));
    }
    data
}
fn guide(e: &mut Engine, at: u32, key: u32, count: u32, tag: u32) {
    vertices(e, at, count, count + 1, tag);
    words(
        e,
        at + 0x18,
        &[tag, 0x7fa0_0002, tag & 255, ONE, key, key, tag, count],
    );
}
fn string(e: &mut Engine, at: u32, tag: u32) {
    words(e, at, &[0; 7]);
    e.mem.set_u8(at + 4, b'a' + (tag % 20) as u8);
    words(e, at + 0x14, &[1, 15]);
}
fn texture(e: &mut Engine, at: u32, tag: u32) {
    string(e, at, tag);
    words(e, at + 0x1c, &[tag, 0x7fa0_0002, HALF, ONE]);
}
fn world(e: &mut Engine) {
    for page in [
        0x0101_2000,
        0x0101_5000,
        0x0101_6000,
        0x0101_7000,
        0x0101_d000,
        0x0102_2000,
        0x0103_0000,
        0x010a_4000,
        0x011f_8000,
        0x0127_0000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_u32(0x0101_2054, 0xbf80_0000);
    e.mem.set_u32(0x0101_6248, HALF);
    e.mem.set_u32(0x0102_295c, 0xbf00_0000);
    e.mem.set_u32(0x0103_0ff0, 0x3f4c_cccd);
    e.mem.set_u32(0x0101_df44, 0x3e4c_cccd);
    e.mem.set_u32(0x0101_73f0, u32::MAX);
    e.mem
        .set_f64(0x010a_4d90, f64::from_bits(0x404c_a5dc_2000_0000));
    trig_fixture::install_trig(e);
    e.mem.set_f32(0x0101_6970, 1.0e30);
    e.mem.set_f32(0x0101_5f5c, -1.0e30);
    invalid_parameter_fixture::install_invalid_parameter(e, |_, _| Ret::default());
}

/// A stand-in for `atan2` (`00ec9760`), for the billboard directions' tests, the only ones here
/// that reach it. `atan2` is a CRT member, so those tests name no CRT family
/// ([`FrondDiff::frond_doubling_atan2`]).
fn atan2_stand_in(e: &mut Engine) {
    e.register(0x00ec_9760, |_, a| real(double(a, 0).atan2(double(a, 2))));
}

/// The CRT functions SpeedTree's natives reach through `typed_call!`: strlen, `_ftol2_sse`,
/// `_errno`, rand, memcpy and strcpy. They go by address in the tests that name no CRT family;
/// every one of them has its own Diff in `typed_crt`.
const CRT_BY_ADDRESS: &[u32] = &[
    0x0040_1000,
    0x00ec_9760,
    0x00ec_6130,
    0x00ec_62c0,
    0x00ec_85e3,
    0x00ec_adb8,
    0x00ec_44d0,
    0x00ec_6370,
];

trait FrondDiff {
    fn frond(self) -> Diff;

    /// [`FrondDiff::frond`] without the CRT family, for a test that stands in for `atan2`.
    fn frond_doubling_atan2(self) -> Diff;
}

impl FrondDiff for Diff {
    fn frond(self) -> Diff {
        frond_families(self, true)
    }

    fn frond_doubling_atan2(self) -> Diff {
        frond_families(self, false)
    }
}

fn frond_families(d: Diff, name_crt: bool) -> Diff {
    let d = d
        .family(&speedtree::SPEEDTREE)
        .family(&forms::FORMS)
        .family(&scene::SCENE);
    let d = if name_crt {
        d.family(&crt::CRT)
    } else {
        d.goes_by_address(CRT_BY_ADDRESS)
    };
    d.family(&leaf::LEAVES)
        // The Forms string/vector implementations fold these empty constructors and accessors;
        // their stores and callees still compare (the same exclusions as typed_forms).
        .ignore_calls(&[
            0x0068_15c0,
            0x0065_de30,
            0x0082_5c00,
            0x0065_f7f0,
            0x0044_a880,
            0x0044_a8c0,
            0x0044_a970,
            0x0044_a9d0,
            0x0044_ab90,
            0x0044_a2c0,
            0x0044_abf0,
        ])
        // A by-value guide may live in the outgoing area or the uniform entry's own area.
        .local_at(0x00b1_ff50, 0, 0x38)
        .local_at(0x00b1_ff50, 1, 0x38)
        .local_at(0x00b2_49d0, 0, 0x38)
        .local_at(0x00b2_49d0, 1, 0x38)
        .local_at(0x00b1_e970, 0, 0x18)
        .goes_by_address(&[0x00ec_6054, 0x00ec_adb8])
        .max_calls(100_000)
        .max_cases(80)
}

/// Count 0/1/3, and a skipped null destination; initialized destination ranges allow overlap.
fn range(e: &mut Engine, mode: u32, size: u32, kind: u32, backward: bool, fill: bool) -> Vec<u32> {
    let count = [0, 1, 3, 1, 3][mode as usize];
    let source = heap(e, size * 5);
    let destination = if mode == 3 {
        0
    } else if mode == 4 {
        source + size
    } else {
        heap(e, size * 5)
    };
    for i in 0..5 {
        let at = source + size * i;
        match kind {
            1 => guide(e, at, (i as f32 * 0.5).to_bits(), i % 2, ONE + i),
            2 => texture(e, at, i),
            3 => {
                let count = (i + 1) % 3;
                let data = vector(e, at, 0x38, count, count + 1);
                for j in 0..count {
                    guide(e, data + 0x38 * j, HALF, 1, ONE + j);
                }
            }
            4 => {
                let count = (i + 1) % 3;
                let data = vector(e, at, 4, count, count + 1);
                for j in 0..count {
                    e.mem.set_u32(data + 4 * j, SPECIAL[j as usize]);
                }
            }
            _ => {
                for w in 0..size / 4 {
                    e.mem.set_u32(at + 4 * w, 0x7f80_0001 + w + 31 * i);
                }
            }
        }
    }
    if matches!(kind, 1 | 2) && destination != 0 && mode != 4 && !fill {
        for i in 0..5 {
            if kind == 1 {
                guide(e, destination + size * i, HALF, 0, ONE);
            } else {
                texture(e, destination + size * i, 10 + i);
            }
        }
    }
    let end = if backward {
        destination + size * count
    } else {
        destination
    };
    if fill {
        vec![destination, count, source, 0, 0, 0]
    } else {
        vec![source, source + size * count, end, 0, 0, 0]
    }
}
fn assignment(e: &mut Engine, mode: u32, guides: bool) -> Vec<u32> {
    let (own, other, cap) = [
        (2, 2, 2),
        (3, 0, 4),
        (3, 1, 4),
        (1, 3, 4),
        (1, 3, 1),
        (0, 3, 0),
        (0, 0, 0),
    ][mode as usize % 7];
    let a = block(e, 0x38);
    let b = block(e, 0x38);
    let aa = vector(e, a, 0x38, own, cap);
    let bb = vector(e, b, 0x38, other, other);
    for (base, n) in [(aa, own), (bb, other)] {
        for i in 0..n {
            if guides {
                guide(e, base + 0x38 * i, HALF, i % 2, ONE + i);
            } else {
                for w in 0..14 {
                    e.mem.set_u32(base + 0x38 * i + 4 * w, base + i + w);
                }
            }
        }
    }
    vec![a, if mode == 7 { a } else { b }]
}
fn sort_range(e: &mut Engine, mode: u32, count: u32) -> (u32, u32) {
    let base = heap(e, 0x38 * count.max(1));
    for i in 0..count {
        let rank = match mode % 6 {
            0 => i,
            1 => count - i,
            2 => i % 3,
            3 => 0,
            4 => (i * 17 + 3) % count.max(1),
            _ => count / 2,
        };
        let key = if mode == 6 && i % 4 == 0 {
            0x7fa0_0002
        } else {
            (rank as f32).to_bits()
        };
        guide(e, base + 0x38 * i, key, i % 2, ONE + i);
    }
    (base, base + 0x38 * count)
}
/// A full leaf geometry: two LODs, two textures, three groups and two leaves per LOD.
/// The vertex and texture tables contain sentinel fourth floats to catch a 12/16-byte stride error.
fn geometry(e: &mut Engine) -> u32 {
    let t = block(e, 0x30);
    let lods = block(e, 0x88);
    let wind = block(e, 0x44);
    let offsets = block(e, 12);
    let verts = block(e, 8);
    let tex = block(e, 128);
    let program = heap(e, 768);
    let dims = heap(e, 24);
    let origins = heap(e, 24);
    words(
        e,
        t,
        &[
            0x101, wind, 3, offsets, verts, tex, program, 2, dims, origins, 2, lods,
        ],
    );
    words(e, wind + 0x10, &[1]);
    words(e, wind + 0x28, &[10, 4]);
    words(
        e,
        dims,
        &[0x3f80_0001, 0x4000_0001, ONE, 0x4040_0001, 0x4080_0001, ONE],
    );
    words(
        e,
        origins,
        &[0x3eaa_aaab, 0x3e4c_cccd, 0, 0x3f00_0001, 0x3f40_0001, 0],
    );
    let matrices = block(e, 0x400);
    e.mem.set_u32(0x011f_8d88, matrices);
    for i in 0..16 {
        let matrix = matrices + 64 * i;
        words(e, matrix, &[ONE, HALF, 0x4000_0000]);
        e.mem.set_f32(matrix + 0x14, 1.25);
        e.mem.set_f32(matrix + 0x28, -0.5);
        e.mem.set_f32(matrix + 0x30, 0.125);
        e.mem.set_f32(matrix + 0x34, -0.75);
    }
    for l in 0..2 {
        let v = block(e, 768);
        e.mem.set_u32(verts + 4 * l, v);
        for i in 0..192 {
            e.mem.set_u32(v + 4 * i, 0xdead_beef);
        }
        let lod = lods + 0x44 * l;
        e.mem.set_u16(lod + 0xc, 2);
        for offset in [
            0x10, 0x14, 0x18, 0x1c, 0x20, 0x24, 0x28, 0x2c, 0x30, 0x34, 0x38, 0x40,
        ] {
            let b = heap(e, 24);
            e.mem.set_u32(lod + offset, b);
            words(
                e,
                b,
                &[ONE, 0x3f80_0001, 0xbf00_0001, 0x3f80_0001, HALF, ONE],
            );
        }
        let original = e.mem.u32(lod + 0x40);
        words(e, original, &[0x3f80_0001, ONE, HALF, ONE, HALF, ONE]);
        let weights = e.mem.u32(lod + 0x34);
        words(e, weights, &[0x3380_0000, 0x3f80_0001]);
        let indices = e.mem.u32(lod + 0x38);
        e.mem.set_u8(indices, 1);
        e.mem.set_u8(indices + 1, 2);
        let textures = e.mem.u32(lod + 0x10);
        e.mem.set_u8(textures, 0);
        e.mem.set_u8(textures + 1, 2);
    }
    t
}
fn leaf_lists(e: &mut Engine) -> u32 {
    let lists = block(e, 0x30);
    for lod in 0..2 {
        let data = vector(e, lists + 0x18 * lod, 4, 2, 2);
        for i in 0..2 {
            let leaf = block(e, 0x4c);
            e.mem.set_u32(data + 4 * i, leaf);
            words(e, leaf + 4, &[ONE, HALF, 0x3f80_0001]);
            e.mem.set_u8(leaf + 0x10, i as u8);
            e.mem.set_u32(leaf + 0x14, 0xff12_3456 + i);
            words(e, leaf + 0x1c, &[ONE, 0x7fa0_0002, 0]);
            words(e, leaf + 0x28, &[HALF, ONE, 0]);
            words(e, leaf + 0x34, &[0, HALF, ONE]);
            e.mem.set_u8(leaf + 0x40, i as u8);
            e.mem.set_u32(leaf + 0x44, 0x3f80_0001);
            e.mem.set_u32(leaf + 0x48, 3 + i);
        }
    }
    lists
}

#[test]
fn speedtree_copy_textures() {
    Diff::new(entry!(0x00b2_3f10, native::copy_textures(u32, u32, u32, u32) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            let m = c.word(0);
            let mut a = range(e, m, 44, 2, false, false);
            a.truncate(4);
            a
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_fill_vertices() {
    Diff::new(entry!(
        0x00b2_3f60,
        native::fill_vertices(u32, u32, u32, u32, u32, u32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        world(e);
        let m = c.word(0);
        let mut a = range(e, m, 56, 0, false, true);
        a.truncate(6);
        a
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_copy_guides() {
    Diff::new(entry!(0x00b2_4030, native::copy_guides(u32, u32, u32, u32) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            let m = c.word(0);
            let mut a = range(e, m, 56, 1, false, false);
            a.truncate(4);
            a
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_assign_guides_backward() {
    Diff::new(
        entry!(0x00b2_40b0, native::assign_guides_backward(u32, u32, u32, u32, u32, u32) -> u32),
    )
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .inputs(&[Input::Of(&[0, 1, 2, 4])])
    .setup(|e, c| {
        world(e);
        let m = c.word(0);
        let mut a = range(e, m, 56, 1, true, false);
        a.truncate(6);
        a
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_fill_guides() {
    Diff::new(entry!(
        0x00b2_4180,
        native::fill_guides(u32, u32, u32, u32, u32, u32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        world(e);
        let m = c.word(0);
        let mut a = range(e, m, 56, 1, false, true);
        a.truncate(6);
        a
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_fill_guide_vectors() {
    Diff::new(entry!(
        0x00b2_4290,
        native::fill_guide_vectors(u32, u32, u32, u32, u32, u32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        world(e);
        let m = c.word(0);
        let mut a = range(e, m, 24, 3, false, true);
        a.truncate(6);
        a
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_fill_textures() {
    Diff::new(entry!(
        0x00b2_43a0,
        native::fill_textures(u32, u32, u32, u32, u32, u32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        world(e);
        let m = c.word(0);
        let mut a = range(e, m, 44, 2, false, true);
        a.truncate(6);
        a
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_fill_vectors() {
    Diff::new(entry!(
        0x00b2_44a0,
        native::fill_vectors(u32, u32, u32, u32, u32, u32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        world(e);
        let m = c.word(0);
        let mut a = range(e, m, 12, 0, false, true);
        a.truncate(6);
        a
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_fill_float_vectors() {
    Diff::new(entry!(
        0x00b2_4580,
        native::fill_float_vectors(u32, u32, u32, u32, u32, u32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        world(e);
        let m = c.word(0);
        let mut a = range(e, m, 24, 4, false, true);
        a.truncate(6);
        a
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_copy_vertices() {
    Diff::new(entry!(0x00b2_4690, native::copy_vertices(u32, u32, u32, u32) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            let m = c.word(0);
            let mut a = range(e, m, 56, 0, false, false);
            a.truncate(4);
            a
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_copy_vertices_backward() {
    Diff::new(
        entry!(0x00b2_4710, native::copy_vertices_backward(u32, u32, u32, u32, u32, u32) -> u32),
    )
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .inputs(&[Input::Of(&[0, 1, 2, 4])])
    .setup(|e, c| {
        world(e);
        let m = c.word(0);
        let mut a = range(e, m, 56, 0, true, false);
        a.truncate(6);
        a
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_copy_texture_range() {
    Diff::new(entry!(0x00b2_47b0, native::copy_texture_range(u32, u32, u32, u32) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            let m = c.word(0);
            let mut a = range(e, m, 44, 2, false, false);
            a.truncate(4);
            a
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_assign_textures_backward() {
    Diff::new(
        entry!(0x00b2_4830, native::assign_textures_backward(u32, u32, u32, u32, u32, u32) -> u32),
    )
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .inputs(&[Input::Of(&[0, 1, 2, 4])])
    .setup(|e, c| {
        world(e);
        let m = c.word(0);
        let mut a = range(e, m, 44, 2, true, false);
        a.truncate(6);
        a
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_copy_vectors_backward() {
    Diff::new(
        entry!(0x00b2_48c0, native::copy_vectors_backward(u32, u32, u32, u32, u32, u32) -> u32),
    )
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .inputs(&[Input::Of(&[0, 1, 2, 4])])
    .setup(|e, c| {
        world(e);
        let m = c.word(0);
        let mut a = range(e, m, 12, 0, true, false);
        a.truncate(6);
        a
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_move_words() {
    Diff::new(entry!(0x00b2_4960, native::move_words(u32, u32, u32, u32, u32, u32) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            let m = c.word(0);
            let mut a = range(e, m, 4, 0, false, false);
            vec![0, a[0], 0, a[1], a.remove(2), 0]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_assign_guide() {
    Diff::new(entry!(0x00b2_49d0, native::assign_guide(Ptr, Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            let m = c.word(0);
            let a = block(e, 0x38);
            let b = block(e, 0x38);
            guide(e, a, HALF, 1, ONE);
            guide(e, b, 0x7fa0_0002, m, 0x3f80_0001);
            vec![a, if m == 2 { a } else { b }]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_assign_texture() {
    Diff::new(entry!(0x00b2_4a80, native::assign_texture(Ptr, Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            let m = c.word(0);
            let a = block(e, 44);
            let b = block(e, 44);
            texture(e, a, 1);
            texture(e, b, 2);
            vec![a, if m == 2 { a } else { b }]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_assign_vertices() {
    Diff::new(entry!(0x00b2_4ae0, native::assign_vertices(Ptr, Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
        .setup(|e, c| {
            world(e);
            let m = c.word(0);
            let args = assignment(e, if m == 8 { 4 } else { m }, false);
            if m == 8 {
                e.register(0x00aa_3e40, |_, _| {
                    panic!("nested vector allocation failed")
                });
            }
            args
        })
        .expect_stops(|c| c.word(0) == 8)
        .run()
        .assert_same();
}

#[test]
fn speedtree_assign_guides() {
    Diff::new(entry!(0x00b2_4f40, native::assign_guides(Ptr, Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
        .setup(|e, c| {
            world(e);
            let m = c.word(0);
            let args = assignment(e, if m == 8 { 4 } else { m }, true);
            if m == 8 {
                e.register(0x00aa_3e40, |_, _| {
                    panic!("nested vector allocation failed")
                });
            }
            args
        })
        .expect_stops(|c| c.word(0) == 8)
        .run()
        .assert_same();
}

#[test]
fn speedtree_assign_guide_range() {
    Diff::new(entry!(0x00b2_53f0, native::assign_guide_range(u32, u32, u32, u32, u32, u32) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            let m = c.word(0);
            let mut a = range(e, m, 56, 1, false, false);
            a.truncate(6);
            a
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_clear_vertices() {
    Diff::new(entry!(0x00b2_5490, native::clear_vertices(Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            let m = c.word(0);
            let a = block(e, 24);
            vertices(e, a, m, m + 1, ONE);
            vec![a]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_erase_vertices() {
    Diff::new(entry!(0x00b2_5580, native::erase_vertices(Ptr, Ptr, u32, u32, u32, u32) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            let m = c.word(0);
            let a = block(e, 24);
            let data = vertices(e, a, 4, 5, ONE);
            let out = block(e, 8);
            let first = data + 56 * (m % 3);
            let last = data + 56 * (m % 3 + if m == 0 { 0 } else { 1 });
            vec![a, out, 0, first, 0, last]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_partition_guides() {
    Diff::new(entry!(0x00b2_5680, native::partition_guides(Ptr, u32, u32, u8) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11])])
        .setup(|e, c| {
            world(e);
            let m = c.word(0);
            let n = if m == 7 {
                1
            } else if m == 8 {
                0
            } else if m == 9 {
                43
            } else {
                7
            };
            let (a, b) = sort_range(e, m, n.max(1));
            if m >= 10 {
                // Equal runs with an intervening unequal key exercise both run rotations.
                let ranks = [[0, 0, 0, 1, 0, 2, 1], [0, 0, 1, 1, 2, 2, 1]][(m - 10) as usize];
                for (i, rank) in (0u32..).zip(ranks) {
                    e.mem.set_f32(a + 56 * i + 0x2c, rank as f32);
                }
            }
            let out = block(e, 8);
            vec![out, a, b, 0]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_copy_records() {
    Diff::new(entry!(0x00b2_5a90, native::copy_records(u32, u32, u32, u32, u32, u32) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            world(e);
            let m = c.word(0);
            let mut a = range(e, m, 24, 0, false, false);
            a.truncate(6);
            a
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_construct_textures() {
    Diff::new(entry!(0x00b2_5ba0, native::construct_textures(u32, u32, u32, u32, u32, u32) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            world(e);
            let m = c.word(0);
            let mut a = range(e, m, 44, 2, false, false);
            a.truncate(6);
            a
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_move_guide_vectors() {
    Diff::new(entry!(0x00b2_5ca0, native::move_guide_vectors(u32, u32, u32, u32, u32, u32) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .expect_stops(|case| case.word(0) == 3)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            world(e);
            let m = c.word(0);
            let mut a = range(e, m, 24, 3, false, false);
            a.truncate(6);
            a
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_move_float_vectors() {
    Diff::new(entry!(0x00b2_5e20, native::move_float_vectors(u32, u32, u32, u32, u32, u32) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .expect_stops(|case| case.word(0) == 3)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            world(e);
            let m = c.word(0);
            let mut a = range(e, m, 24, 4, false, false);
            a.truncate(6);
            a
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_construct_guides() {
    Diff::new(entry!(0x00b2_5fa0, native::construct_guides(u32, u32, u32, u32, u32, u32) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            world(e);
            let m = c.word(0);
            let mut a = range(e, m, 56, 1, false, false);
            a.truncate(6);
            a
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_assign_vertex_range() {
    Diff::new(entry!(0x00b2_60c0, native::assign_vertex_range(u32, u32, u32) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            let m = c.word(0);
            let mut a = range(e, m, 56, 0, false, false);
            a.truncate(3);
            a
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_select_pivot() {
    Diff::new(entry!(0x00b2_6160, native::select_pivot(u32, u32, u32, u8)))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
        .setup(|e, c| {
            world(e);
            let m = c.word(0);
            let n = if m == 7 {
                1
            } else if m == 8 {
                0
            } else if m == 9 {
                43
            } else {
                7
            };
            let (a, b) = sort_range(e, m, n.max(1));
            vec![a, a + 56 * (n.max(1) / 2), b - 56, 0]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_make_heap() {
    Diff::new(entry!(
        0x00b2_6260,
        native::make_heap(u32, u32, u8, u32, u32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10])])
    .setup(|e, c| {
        if c.word(0) == 10 {
            e.mem.enable_freed_check(false);
        }
        world(e);
        let m = c.word(0);
        let n = if m == 7 {
            1
        } else if m == 8 {
            0
        } else if m == 9 {
            43
        } else {
            7
        };
        let (a, b) = sort_range(e, m, n);
        vec![a, b, 0, 0, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_insertion_sort() {
    Diff::new(entry!(
        0x00b2_62d0,
        native::insertion_sort(u32, u32, u32, u32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
    .setup(|e, c| {
        world(e);
        let m = c.word(0);
        let n = if m == 7 {
            1
        } else if m == 8 {
            0
        } else if m == 9 {
            43
        } else {
            7
        };
        let (a, b) = sort_range(e, m, n);
        vec![a, b, 0, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_copy_guide_range() {
    Diff::new(entry!(0x00b2_6450, native::copy_guide_range(u32, u32, u32, u32) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            let m = c.word(0);
            let mut a = range(e, m, 56, 1, false, false);
            a.truncate(4);
            a
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_copy_vertex_range() {
    Diff::new(entry!(0x00b2_64a0, native::copy_vertex_range(u32, u32, u32, u32) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            let m = c.word(0);
            let mut a = range(e, m, 56, 0, false, false);
            a.truncate(4);
            a
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_assign_vertex_records() {
    Diff::new(
        entry!(0x00b2_64f0, native::assign_vertex_records(u32, u32, u32, u32, u32, u32) -> u32),
    )
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        world(e);
        let m = c.word(0);
        let mut a = range(e, m, 56, 0, false, false);
        a.truncate(6);
        a
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_swap_float_vectors() {
    Diff::new(entry!(0x00b2_6570, native::swap_float_vectors(Ptr, Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            let m = c.word(0);
            let a = block(e, 24);
            let b = block(e, 24);
            vector(e, a, 4, m, 3);
            vector(e, b, 4, 2, 4);
            vec![a, if m == 2 { a } else { b }]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_swap_guide_vectors() {
    Diff::new(entry!(0x00b2_67a0, native::swap_guide_vectors(Ptr, Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            let m = c.word(0);
            let a = block(e, 24);
            let b = block(e, 24);
            vector(e, a, 4, m, 3);
            vector(e, b, 4, 2, 4);
            vec![a, if m == 2 { a } else { b }]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_median_three() {
    Diff::new(entry!(
        0x00b2_69d0,
        native::median_three(u32, u32, u32, u32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
    .setup(|e, c| {
        world(e);
        let m = c.word(0);
        let (a, _) = sort_range(e, m, 3);
        vec![a, a + 56, a + 112, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_swap_guides() {
    Diff::new(entry!(0x00b2_6ab0, native::swap_guides(Ptr, Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
        .setup(|e, c| {
            world(e);
            let m = c.word(0);
            let (a, _) = sort_range(e, m, 3);
            vec![a, if m == 7 { a } else { a + 56 }]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_adjust_heap() {
    Diff::new(entry!(
        0x00b2_6b50,
        native::adjust_heap(u32, i32, i32, native::GuideArgument, u8)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        world(e);
        let m = c.word(0);
        let (a, _) = sort_range(e, m, 7);
        let value = block(e, 56);
        guide(e, value, if m % 2 == 0 { 0 } else { 0x4120_0000 }, 1, ONE);
        let mut args = vec![a, if m == 2 { 0 } else { 3 }, if m == 3 { 4 } else { 7 }];
        for i in 0..14 {
            args.push(e.mem.u32(value + 4 * i));
        }
        args.push(0);
        args
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_pop_heap() {
    Diff::new(entry!(0x00b2_6ca0, native::pop_heap(u32, u32, u8)))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
        .setup(|e, c| {
            world(e);
            let m = c.word(0);
            let n = if m == 7 {
                1
            } else if m == 8 {
                0
            } else if m == 9 {
                43
            } else {
                7
            };
            let (a, b) = sort_range(e, m, n);
            vec![a, b, 0]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_move_guides_backward() {
    Diff::new(entry!(0x00b2_6ce0, native::move_guides_backward(u32, u32, u32) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Of(&[0, 1, 2, 4])])
        .setup(|e, c| {
            world(e);
            let m = c.word(0);
            let mut a = range(e, m, 56, 1, true, false);
            a.truncate(3);
            a
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_construct_vertices() {
    Diff::new(entry!(0x00b2_6db0, native::construct_vertices(u32, u32, u32, u32, u32, u32) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            world(e);
            let m = c.word(0);
            let mut a = range(e, m, 56, 0, false, false);
            a.truncate(6);
            a
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_push_heap() {
    Diff::new(entry!(
        0x00b2_6e80,
        native::push_heap(u32, i32, i32, native::GuideArgument, u8)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        world(e);
        let m = c.word(0);
        let (a, _) = sort_range(e, m, 7);
        let value = block(e, 56);
        guide(e, value, if m % 2 == 0 { 0 } else { 0x4120_0000 }, 1, ONE);
        let mut args = vec![a, if m == 2 { 0 } else { 3 }, if m == 3 { 3 } else { 0 }];
        for i in 0..14 {
            args.push(e.mem.u32(value + 4 * i));
        }
        args.push(0);
        args
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_pop_heap_unchecked() {
    Diff::new(entry!(
        0x00b2_6f90,
        native::pop_heap_unchecked(u32, u32, u8, u32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
    .setup(|e, c| {
        world(e);
        let m = c.word(0);
        let n = if m == 7 {
            1
        } else if m == 8 {
            0
        } else if m == 9 {
            43
        } else {
            7
        };
        let (a, b) = sort_range(e, m, n.max(2));
        vec![a, b, 0, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_invalidate_billboard() {
    Diff::new(entry!(0x00b2_7060, native::invalidate_billboard(Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            let m = c.word(0);
            let t = block(e, 0x40);
            e.mem.set_u8(t + 0x30, m as u8);
            vec![t]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_billboard_directions() {
    Diff::new(entry!(0x00b2_7080, native::billboard_directions(Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond_doubling_atan2()
        .inputs(&[Input::Of(&[0, 1, 2, 4, 8, 16, 31])])
        .setup(|e, c| {
            world(e);
            atan2_stand_in(e);
            let m = c.word(0);
            let d = block(e, 12);
            words(e, d, &[0x3f80_0001, 0x3eaa_aaab, ONE]);
            e.mem.set_u32(0x011f_8d04, m);
            vec![d]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_rotate_z() {
    Diff::new(entry!(0x00b2_73d0, native::rotate_z(Ptr, f32)))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            let m = c.word(0);
            let t = block(e, 36);
            words(e, t, &[ONE, HALF, 0, 0, ONE, 0, 0, 0, ONE]);
            vec![t, [0, 0x4234_0000, 0xc2b4_0000][m as usize]]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_construct_lod() {
    Diff::new(entry!(
        0x00b2_74a0,
        native::construct_lod(Ptr<native::SLodGeometry>) -> Ptr<native::SLodGeometry>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _c| {
        world(e);
        let t = block(e, 68);
        for i in 0..68 {
            e.mem.set_u8(t + i, 0xa5);
        }
        vec![t]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_destroy_lod() {
    Diff::new(entry!(
        0x00b2_74d0,
        native::destroy_lod(Ptr<native::SLodGeometry>)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        world(e);
        let m = c.word(0);
        let t = geometry(e);
        let lod = e.mem.u32(t + 0x2c);
        if m == 0 {
            for off in [
                0x10, 0x14, 0x18, 0x1c, 0x20, 0x24, 0x28, 0x2c, 0x30, 0x34, 0x38, 0x40,
            ] {
                e.mem.set_u32(lod + off, 0);
            }
        }
        vec![lod]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_construct() {
    Diff::new(entry!(
        0x00b2_7660,
        native::construct(Ptr<native::CLeafGeometry>, Ptr) -> Ptr<native::CLeafGeometry>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        world(e);
        let m = c.word(0);
        let t = block(e, 48);
        for i in 0..48 {
            e.mem.set_u8(t + i, 0xa5);
        }
        vec![t, m]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_tidy() {
    Diff::new(entry!(
        0x00b2_76f0,
        native::tidy(Ptr<native::CLeafGeometry>)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        world(e);
        let m = c.word(0);
        let t = geometry(e);
        let lods = heap(e, 4 + 136);
        e.mem.set_u32(lods, 2);
        for i in 0..136 {
            e.mem.set_u8(lods + 4 + i, 0);
        }
        e.mem.set_u32(t + 0x2c, if m == 0 { 0 } else { lods + 4 });
        vec![t]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_delete_lods() {
    Diff::new(entry!(0x00b2_77b0, native::delete_lods(Ptr, u32) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            world(e);
            let m = c.word(0);
            let base = heap(e, 4 + 136);
            if m == 1 {
                return vec![heap(e, 68), m];
            }
            e.mem.set_u32(base, 2);
            vec![base + 4, m]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_invalidate() {
    Diff::new(entry!(
        0x00b2_7820,
        native::invalidate(Ptr<native::CLeafGeometry>)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        world(e);
        let m = c.word(0);
        let t = geometry(e);
        let lod = e.mem.u32(t + 0x2c);
        e.mem.set_u8(lod + 0x3c, 1);
        e.mem.set_u8(lod + 68 + 0x3c, 1);
        if m == 0 {
            e.mem.set_u32(t + 0x2c, 0);
        }
        if m == 1 {
            e.mem.set_u16(t + 0x28, 0);
        }
        vec![t]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_transform() {
    Diff::new(entry!(
        0x00b2_8280,
        native::transform(Ptr<native::CLeafGeometry>, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        world(e);
        let m = c.word(0);
        let t = geometry(e);
        let matrix = block(e, 64);
        words(e, matrix, &[0x3f80_0001, HALF, ONE]);
        if m < 2 {
            e.mem.set_u32(t + [0x20, 0x2c][m as usize], 0);
        }
        if m == 2 {
            e.mem.set_u8(t + 1, 0);
        }
        vec![t, matrix]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_scale_vector() {
    Diff::new(entry!(0x00b2_8440, native::scale_vector(Ptr, f32) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12])])
        .setup(|e, c| {
            world(e);
            let m = c.word(0);
            let a = block(e, 12);
            let b = SPECIAL[m as usize];
            words(e, a, &[b, 0x3f00_0004, 0x7fa0_0002]);
            vec![a, if m == 0 { 0x0080_0001 } else { 0x3f80_0001 }]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_set_leaf_data() {
    Diff::new(entry!(
        0x00b2_8480,
        native::set_leaf_data(Ptr<native::CLeafGeometry>, u16, u32, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        world(e);
        let m = c.word(0);
        let t = geometry(e);
        let source = block(e, 0x58);
        let data = vector(e, source + 0x10, 0x54, m, m);
        for i in 0..m {
            let item = data + i * 0x54;
            words(e, item + 0x30, &[HALF + i, ONE + i, 0x3eaa_aaab + i]);
            words(
                e,
                item + 0x48,
                &[0x4000_0000 + i, 0x4040_0000 + i, 0x4080_0000 + i],
            );
        }
        e.mem.set_u16(source + 0x40, 3);
        let tables = [0x10, 0x14, 0xc].map(|offset| e.mem.u32(t + offset));
        words(e, source + 0x4c, &tables);
        e.mem.write(t + 0xc, &[0xa5; 12]);
        e.register(0x00aa_3e40, |e, a| {
            let size = a[1].max(1);
            let block = e.mem.alloc(size);
            e.mem.write(block, &vec![0xa5; size as usize]);
            ret(block)
        });
        vec![t, 0, 0, source]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_set_texture_coordinates() {
    Diff::new(entry!(
        0x00b2_8720,
        native::set_texture_coordinates(Ptr<native::CLeafGeometry>, u32, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        world(e);
        let m = c.word(0);
        let t = geometry(e);
        let table = e.mem.u32(t + 0x14);
        e.mem.write(table, &[0xa5; 128]);
        let s = block(e, 32);
        for i in 0..8 {
            e.mem.set_u32(
                s + 4 * i,
                SPECIAL[(i as usize + m as usize) % SPECIAL.len()],
            );
        }
        e.mem.set_u32(0x011f_8b79, m % 2);
        if m == 2 {
            e.mem.set_u32(t + 0x14, 0);
        }
        vec![t, m % 2, if m == 3 { 0 } else { s }]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_build_corners() {
    Diff::new(entry!(
        0x00b2_88f0,
        native::build_corners(Ptr<native::CLeafGeometry>, Ptr, u16, u32, u32, f32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
    .setup(|e, c| {
        world(e);
        let m = c.word(0);
        let t = geometry(e);
        let out = block(e, 60);
        e.mem.write(out, &[0xa5; 60]);
        let lod = if m == 1 { 2 } else { m % 2 };
        if (2..=6).contains(&m) {
            e.mem
                .set_u32(t + [0x2c, 0x10, 0x24, 0x20, 4][(m - 2) as usize], 0);
        }
        if m == 7 {
            e.mem.set_u32(t + 0xc, 0);
        }
        if m == 8 {
            let p = e.mem.u32(t + 0x2c);
            e.mem.set_u8(p + 0x3c, 1);
        }
        vec![t, out, lod, 0, 0, 0x3eaa_aaab]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_free_lod_arrays() {
    Diff::new(entry!(
        0x00b2_8ed0,
        native::free_lod_arrays(Ptr<native::CLeafGeometry>)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        world(e);
        let m = c.word(0);
        let t = geometry(e);
        if m == 0 {
            e.mem.set_u32(t + 0x2c, 0);
        }
        if m == 1 {
            e.mem.set_u16(t + 0x28, 0);
        }
        vec![t]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_blend_wind() {
    Diff::new(entry!(
        0x00b2_9190,
        native::blend_wind(Ptr<native::CLeafGeometry>, u16)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(|e, c| {
        world(e);
        let m = c.word(0);
        let t = geometry(e);
        if m < 4 {
            let offset = [4, 0x28, 1, 0x2c][m as usize];
            if offset == 1 {
                e.mem.set_u8(t + 1, 0);
            } else {
                e.mem.set_u32(t + offset, 0);
            }
        }
        if m == 4 {
            let lod = e.mem.u32(t + 0x2c);
            e.mem.set_u32(lod + 0x40, 0);
        }
        if m == 5 {
            let lod = e.mem.u32(t + 0x2c);
            e.mem.set_u32(lod + 0x18, 0);
        }
        vec![t, if m == 6 { 2 } else { 0 }]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_construct_lighting() {
    Diff::new(entry!(0x00b2_9fd0, native::construct_lighting(Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12])])
        .setup(|e, c| {
            world(e);
            let m = c.word(0);
            let t = block(e, 0xb0);
            e.mem.write(t, &[0xa5; 0xb0]);
            e.mem.set_u32(0x0103_0ff0, SPECIAL[m as usize]);
            vec![t]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_dot() {
    Diff::new(entry!(0x00b2_a180, native::dot(Ptr, Ptr) -> f32))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12])])
        .setup(|e, c| {
            world(e);
            let m = c.word(0);
            let a = block(e, 12);
            let b = block(e, 12);
            words(e, a, &[SPECIAL[m as usize], 0x3f80_0001, 0xbf80_0000]);
            words(e, b, &[0x3f80_0001, 0x3eaa_aaab, ONE]);
            vec![a, b]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_expand_extents() {
    Diff::new(entry!(
        0x00b2_7910,
        native::expand_extents(Ptr<native::CLeafGeometry>, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        world(e);
        let m = c.word(0);
        let t = geometry(e);
        if m < 3 {
            e.mem.set_u32(t + [0x20, 0x24, 0x2c][m as usize], 0);
        }
        let out = block(e, 48);
        vec![t, out]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_build_lods() {
    Diff::new(entry!(
        0x00b2_9380,
        native::build_lods(Ptr<native::CLeafGeometry>, u16, u32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
    .setup(|e, c| {
        world(e);
        let m = c.word(0);
        let t = geometry(e);
        let lists = leaf_lists(e);
        if m < 3 {
            e.mem.set_u32(t + [0x10, 4, 0x14][m as usize], 0);
        }
        if m == 3 {
            e.mem.set_u8(t, 0);
        }
        if m == 4 {
            e.mem.set_u8(t + 1, 0);
        }
        if m == 8 {
            e.register(ALLOCATE, |_, _| ret(0));
        }
        vec![
            t,
            if m == 5 || m == 8 { 0 } else { 2 },
            if m == 6 { 0 } else { lists },
        ]
    })
    .run()
    .assert_same();
}
#[test]
fn rounding_dot_and_subnormal_scale() {
    // (1+2^-23)^2 + 2^-24: 0x3f800002 at 24 bits, 0x3f800003 at 53.
    // 0x3f000004 * 0x00800001: 0x00400002 on main, 0x00400003 on loaders.
    for word in ROUNDING_BY_THREAD {
        Diff::new(entry!(0x00b2_a180, native::dot(Ptr, Ptr) -> f32))
            .goes_by_address(LOCKFREE_HELPERS)
            .frond()
            .control_words(&[word])
            .float_sweep(0)
            .inputs(&[Input::Flag])
            .setup(|e, _| {
                world(e);
                let a = block(e, 12);
                let b = block(e, 12);
                words(e, a, &[0x3f80_0001, 0x3380_0000, 0]);
                words(e, b, &[0x3f80_0001, ONE, 0]);
                vec![a, b]
            })
            .run()
            .assert_same();
        Diff::new(entry!(0x00b2_8440, native::scale_vector(Ptr, f32) -> Ptr))
            .goes_by_address(LOCKFREE_HELPERS)
            .frond()
            .control_words(&[word])
            .float_sweep(0)
            .inputs(&[Input::Flag])
            .setup(|e, _| {
                world(e);
                let a = block(e, 12);
                words(e, a, &[0x3f00_0004, 0xbf00_0004, 0x7fa0_0002]);
                vec![a, 0x0080_0001]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn rounding_dot_sums_left_to_right() {
    // All three products are nonzero: (2^80 + -2^80) + 1 = 1 at both precisions.
    // Right grouping loses the unit before cancellation and instead returns zero.
    for word in ROUNDING_BY_THREAD {
        Diff::new(entry!(0x00b2_a180, native::dot(Ptr, Ptr) -> f32))
            .goes_by_address(LOCKFREE_HELPERS)
            .frond()
            .control_words(&[word])
            .float_sweep(0)
            .inputs(&[Input::Flag])
            .setup(|e, _| {
                world(e);
                let a = block(e, 12);
                let b = block(e, 12);
                words(e, a, &[0x6780_0000, 0xe780_0000, ONE]);
                words(e, b, &[ONE, ONE, ONE]);
                vec![a, b]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn rounding_leaf_corners_wind_and_extents() {
    for word in ROUNDING_BY_THREAD {
        for entry in [
            entry!(
                0x00b2_88f0,
                native::build_corners(Ptr<native::CLeafGeometry>, Ptr, u16, u32, u32, f32)
            ),
            entry!(
                0x00b2_9190,
                native::blend_wind(Ptr<native::CLeafGeometry>, u16)
            ),
            entry!(
                0x00b2_7910,
                native::expand_extents(Ptr<native::CLeafGeometry>, Ptr)
            ),
        ] {
            let address = entry.0;
            Diff::new(entry)
                .goes_by_address(LOCKFREE_HELPERS)
                .frond()
                .control_words(&[word])
                .float_sweep(0)
                .inputs(&[Input::Flag])
                .setup(move |e, _| {
                    world(e);
                    let t = geometry(e);
                    let out = block(e, 60);
                    match address {
                        0x00b2_88f0 => vec![t, out, 1, 0, 0, 0x3380_0001],
                        0x00b2_9190 => vec![t, 0],
                        _ => vec![t, out],
                    }
                })
                .run()
                .assert_same();
        }
    }
}

#[test]
fn rounding_rotations_billboards_and_texture_coordinates() {
    for word in ROUNDING_BY_THREAD {
        for entry in [
            entry!(0x00b2_73d0, native::rotate_z(Ptr, f32)),
            entry!(0x00b2_7080, native::billboard_directions(Ptr)),
            entry!(
                0x00b2_8720,
                native::set_texture_coordinates(Ptr<native::CLeafGeometry>, u32, Ptr)
            ),
        ] {
            let address = entry.0;
            // The billboard directions reach `atan2`: their Diff stands in for it and names no CRT
            // family.
            let billboards = address == 0x00b2_7080;
            let diff = if billboards {
                Diff::new(entry)
                    .goes_by_address(LOCKFREE_HELPERS)
                    .frond_doubling_atan2()
            } else {
                Diff::new(entry).goes_by_address(LOCKFREE_HELPERS).frond()
            };
            diff.control_words(&[word])
                .float_sweep(0)
                .inputs(&[Input::Flag])
                .setup(move |e, _| {
                    world(e);
                    if billboards {
                        atan2_stand_in(e);
                    }
                    let a = block(e, 36);
                    words(
                        e,
                        a,
                        &[0x3f80_0001, 0x3eaa_aaab, 0, 0x3e4c_cccd, ONE, 0, 0, 0, ONE],
                    );
                    match address {
                        0x00b2_73d0 => vec![a, 0x4234_0001],
                        0x00b2_7080 => vec![a],
                        _ => {
                            let t = geometry(e);
                            // The sign is the executable's -1; copying and sign flips preserve subnormals.
                            e.mem.set_u32(0x011f_8b79, 1);
                            e.mem.set_u32(a + 4, 0x0080_0001);
                            vec![t, 0, a]
                        }
                    }
                })
                .run()
                .assert_same();
        }
    }
}

#[test]
fn leaf_empty_ranges_and_cached_corners() {
    for entry in [
        entry!(
            0x00b2_88f0,
            native::build_corners(Ptr<native::CLeafGeometry>, Ptr, u16, u32, u32, f32)
        ),
        entry!(
            0x00b2_9190,
            native::blend_wind(Ptr<native::CLeafGeometry>, u16)
        ),
        entry!(
            0x00b2_7910,
            native::expand_extents(Ptr<native::CLeafGeometry>, Ptr)
        ),
        entry!(
            0x00b2_8280,
            native::transform(Ptr<native::CLeafGeometry>, Ptr)
        ),
    ] {
        let address = entry.0;
        Diff::new(entry)
            .goes_by_address(LOCKFREE_HELPERS)
            .frond()
            .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
            .setup(move |e, c| {
                world(e);
                let t = geometry(e);
                let out = block(e, 64);
                e.mem.set_u32(out, ONE);
                let m = c.word(0);
                let lods = e.mem.u32(t + 0x2c);
                if m == 0 {
                    e.mem.set_u16(t + 0x28, 0);
                }
                if m == 1 || m == 2 {
                    for i in 0..2 {
                        e.mem.set_u16(lods + 68 * i + 0xc, 0);
                    }
                }
                if m == 2 {
                    e.mem.set_u16(t + 0x1c, 0);
                }
                if m == 3 {
                    e.mem.set_u16(t + 8, 0);
                }
                if m == 4 {
                    let wind = e.mem.u32(t + 4);
                    e.mem.set_u32(wind + 0x10, 0);
                }
                if m == 5 {
                    e.mem.set_u8(lods + 0x3c, 1);
                }
                match address {
                    0x00b2_88f0 => vec![t, out, 0, 0, 0, ONE],
                    0x00b2_9190 => vec![t, 0],
                    _ => vec![t, out],
                }
            })
            .run()
            .assert_same();
    }
}

#[test]
fn median_all_orders_and_single_heap_child() {
    Diff::new(entry!(
        0x00b2_69d0,
        native::median_three(u32, u32, u32, u32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c| {
        world(e);
        let (a, _) = sort_range(e, 0, 3);
        let ranks = [
            [0, 1, 2],
            [0, 2, 1],
            [1, 0, 2],
            [1, 2, 0],
            [2, 0, 1],
            [2, 1, 0],
        ][c.word(0) as usize];
        for i in 0..3 {
            e.mem.set_f32(a + 56 * i + 0x2c, ranks[i as usize] as f32);
        }
        vec![a, a + 56, a + 112, 0]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b2_6b50,
        native::adjust_heap(u32, i32, i32, native::GuideArgument, u8)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        world(e);
        let (a, _) = sort_range(e, c.word(0), 3);
        let g = block(e, 56);
        guide(e, g, HALF, 1, ONE);
        let mut args = vec![a, 0, 2];
        for i in 0..14 {
            args.push(e.mem.u32(g + 4 * i));
        }
        args.push(0);
        args
    })
    .run()
    .assert_same();
}

#[test]
fn float_nan_operand_roles() {
    for entry in [
        entry!(0x00b2_a180, native::dot(Ptr,Ptr) -> f32),
        entry!(0x00b2_8440, native::scale_vector(Ptr,f32) -> Ptr),
        entry!(
            0x00b2_9190,
            native::blend_wind(Ptr<native::CLeafGeometry>, u16)
        ),
    ] {
        let address = entry.0;
        Diff::new(entry)
            .goes_by_address(LOCKFREE_HELPERS)
            .frond()
            .inputs(&[Input::Of(&[0, 1, 2, 3])])
            .setup(move |e, c| {
                world(e);
                let roles = [
                    [0x7fc0_0001, 0x7fa0_0002, ONE],
                    [0x7fa0_0002, 0x7fc0_0001, ONE],
                    [0xffc0_0001, 0x7fc0_0001, 0x7fa0_0002],
                    [0x7fc0_0001, 0xffc0_0001, 0x7fa0_0002],
                ][c.word(0) as usize];
                if address == 0x00b2_9190 {
                    let t = geometry(e);
                    let lod = e.mem.u32(t + 0x2c);
                    e.mem.set_u16(lod + 0xc, 1);
                    let center = e.mem.u32(lod + 0x40);
                    words(e, center, &[roles[0]; 3]);
                    let weights = e.mem.u32(lod + 0x34);
                    words(e, weights, &[roles[1]]);
                    let matrices = e.mem.u32(0x011f_8d88);
                    words(e, matrices + 0x40 + 0x30, &[roles[2]; 3]);
                    vec![t, 0]
                } else {
                    let a = block(e, 12);
                    words(e, a, &[roles[0], 0, 0]);
                    if address == 0x00b2_a180 {
                        let b = block(e, 12);
                        words(e, b, &[roles[1], roles[2], 0]);
                        vec![a, b]
                    } else {
                        vec![a, roles[1]]
                    }
                }
            })
            .run()
            .assert_same();
    }
}

#[test]
fn invalid_iterator_bounds_and_shared_proxies() {
    Diff::new(entry!(0x00b2_5580, native::erase_vertices(Ptr,Ptr,u32,u32,u32,u32) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            world(e);
            let t = block(e, 24);
            let data = vertices(e, t, 3, 4, ONE);
            let out = block(e, 8);
            let at = if c.word(0) == 0 {
                data - 56
            } else {
                data + 56 * 4
            };
            vec![t, out, 0, at, 0, at]
        })
        .run()
        .assert_same();
    for entry in [
        entry!(0x00b2_6570, native::swap_float_vectors(Ptr, Ptr)),
        entry!(0x00b2_67a0, native::swap_guide_vectors(Ptr, Ptr)),
    ] {
        Diff::new(entry)
            .goes_by_address(LOCKFREE_HELPERS)
            .frond()
            .inputs(&[Input::Flag])
            .setup(|e, _| {
                world(e);
                let a = block(e, 24);
                let b = block(e, 24);
                vector(e, a, 4, 1, 2);
                vector(e, b, 4, 2, 3);
                let proxy = e.mem.u32(a);
                e.mem.set_u32(b, proxy);
                vec![a, b]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn rounding_has_the_executable_results() {
    for (word, dot_expected, scale_expected) in [
        (MAIN_THREAD, 0x3f80_0002, 0x0040_0002),
        (OTHER_THREADS, 0x3f80_0003, 0x0040_0003),
    ] {
        let mut e = Engine::new();
        world(&mut e);
        let a = block(&mut e, 12);
        let b = block(&mut e, 12);
        words(&mut e, a, &[0x3f80_0001, 0x3380_0000, 0]);
        words(&mut e, b, &[0x3f80_0001, ONE, 0]);
        let old = engine_core::x87::control_word();
        engine_core::x87::set_control_word(word);
        let dot = native::dot(&mut e, Ptr::new(a), Ptr::new(b)).to_bits();
        words(&mut e, a, &[0x3f00_0004, 0, 0]);
        native::scale_vector(&mut e, Ptr::new(a), f32::from_bits(0x0080_0001));
        let scale = e.mem.u32(a);
        engine_core::x87::set_control_word(old);
        assert_eq!(dot, dot_expected, "dot under {word:04x}");
        assert_eq!(scale, scale_expected, "subnormal product under {word:04x}");
    }
}

#[test]
fn invalid_texture_and_wrapped_lod() {
    Diff::new(entry!(
        0x00b2_7910,
        native::expand_extents(Ptr<native::CLeafGeometry>, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .inputs(&[Input::Flag])
    .setup(|e, _| {
        world(e);
        let t = geometry(e);
        let lod = e.mem.u32(t + 0x2c);
        let textures = e.mem.u32(lod + 0x10);
        e.mem.set_u8(textures, 4);
        let out = block(e, 48);
        vec![t, out]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b2_9190,
        native::blend_wind(Ptr<native::CLeafGeometry>, u16)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .inputs(&[Input::Flag])
    .setup(|e, _| {
        world(e);
        let t = geometry(e);
        e.mem.set_u32(t + 0x2c, 0xffff_ffbc);
        vec![t, 1]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x00b2_5580, native::erase_vertices(Ptr,Ptr,u32,u32,u32,u32) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Flag])
        .expect_stops(|_| true)
        .setup(|e, _| {
            world(e);
            let out = block(e, 8);
            vec![0, out, 0, 0, 0, 0]
        })
        .run()
        .assert_same();
}

#[test]
fn leaf_allocation_null_and_table_overflow() {
    Diff::new(entry!(
        0x00b2_8480,
        native::set_leaf_data(Ptr<native::CLeafGeometry>, u16, u32, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .inputs(&[Input::Of(&[0, 513])])
    .setup(|e, c| {
        world(e);
        let count = c.word(0);
        let t = geometry(e);
        let source = block(e, 0x58);
        vector(e, source + 0x10, 0x54, count, count);
        e.mem.set_u16(source + 0x40, u16::MAX);
        // An empty vector can accept a null zero-size allocation. The table multiplication
        // for 513 textures and 65535 groups overflows; observe its sentinel without allocating it.
        e.register(ALLOCATE, |e, a| {
            ret(if a[1] == 0 || a[1] == u32::MAX {
                0
            } else {
                e.mem.alloc(a[1])
            })
        });
        vec![t, 0, 0, source]
    })
    .run()
    .assert_same();
}

#[test]
fn guide_word_arguments_with_invalid_proxies() {
    Diff::new(entry!(
        0x00b2_6e80,
        native::push_heap(u32, i32, i32, native::GuideArgument, u8)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .expect_stops(|case| case.word(0) != 0)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        world(e);
        let first = block(e, 0x38);
        vertices(e, first, 0, 0, ONE);
        e.map(0x0080_0000, 0x1000);
        let proxy = [0, 0x0090_0000, 0x0080_0fff, u32::MAX][c.word(0) as usize];
        let mut arguments = vec![first, 0, 0, proxy];
        arguments.extend([0; 13]);
        arguments.push(0);
        arguments
    })
    .run()
    .assert_same();
}

#[test]
fn guide_arguments_destroy_only_outgoing_storage() {
    for (address, native) in [
        entry!(
            0x00b2_6b50,
            native::adjust_heap(u32, i32, i32, native::GuideArgument, u8)
        ),
        entry!(
            0x00b2_6e80,
            native::push_heap(u32, i32, i32, native::GuideArgument, u8)
        ),
    ] {
        for typed in [false, true] {
            for checked in [false, true] {
                let mut e = Engine::new_untyped_for_test();
                if checked {
                    e.mem.enable_block_check(false, true);
                }
                world(&mut e);
                e.register(0x0044_d670, |e, _| ret(e.mem.alloc(8)));
                if typed {
                    e.register(address, native);
                }

                let first = block(&mut e, 0x38);
                guide(&mut e, first, 0, 0, ONE);
                let run = |e: &mut Engine, argument: Ptr, outgoing: bool| {
                    let argument = argument.addr();
                    guide(e, argument, ONE, 1, ONE);
                    let storage = e.mem.u32(argument + 0xc);
                    let proxy = e.mem.u32(argument);
                    let mut arguments = vec![first, 0, 0];
                    arguments.extend((0..14).map(|i| e.mem.u32(argument + 4 * i)));
                    arguments.push(0);
                    e.call(address, &arguments);
                    assert_eq!(
                        e.mem.u32(argument + 0xc),
                        if outgoing { 0 } else { storage },
                        "{address:08x}, typed={typed}, checked={checked}, outgoing={outgoing}"
                    );
                    assert_eq!(e.mem.block_size(storage), None);
                    assert_eq!(e.mem.block_size(proxy), None);
                };
                let source = Ptr::new(block(&mut e, 0x38));
                run(&mut e, source, false);
                e.with_stack(0x38, |e, outgoing| run(e, outgoing, true));
            }
        }
    }
}
