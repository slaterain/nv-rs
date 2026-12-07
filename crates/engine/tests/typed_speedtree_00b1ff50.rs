//! Differential coverage for the frond vector operations and the branch-pointer sort.
//! Fixtures own real checked-iterator proxies and heap storage, with string ownership and
//! guide/vertex copies exercised through their implementations.
//! Stand-ins cover invalid-parameter reporting, nonreturning errors and allocation-limit probes.
//! No converted address is stood in. Both thread control words compare payloads bit for bit.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input, MAIN_THREAD, OTHER_THREADS};
use engine_core::typed::leaf;
use engine_typed::speedtree::{self, branch_sort, frond_vectors};
use engine_typed::{crt, forms};

const LOG: u32 = 0x0300_0000;
const NEW: u32 = 0x0040_1000;
const PROXY: u32 = 0x0044_d670;
const INVALID: u32 = 0x00ec_7c56;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn world(e: &mut Engine) {
    e.map(LOG, 0x1000);
    e.map(0x0101_7000, 0x1000);
    e.mem.set_u32(0x0101_73f0, u32::MAX);
    e.register(INVALID, |e, _| {
        let count = e.mem.u32(LOG);
        e.mem.set_u32(LOG, count + 1);
        Ret::default()
    });
    e.mem.set_cstr(0x0101_73c4, b"vector<T> too long");
    e.register(0x00ec_78f1, |_, a| ret(a[0]));
    e.register(0x00ec_7894, |_, _| panic!("bad_alloc"));
}

/// Forms implements these known bodies in place: string _Eos, character assignment, _Myptr,
/// max_size, _Inside, length, the string allocator's max_size and empty constructors, and the
/// word vector's two max_size members. Its own differential tests use the same exclusions;
/// none is replaced by a double, and every write and nontrivial call still compares.
const FORMS_IN_PLACE: &[u32] = &[
    0x0044_a7b0,
    0x0044_a7d0,
    0x0044_a880,
    0x0044_a8c0,
    0x0044_a970,
    0x0044_a9d0,
    0x0044_ab90,
    0x0082_5c00,
    0x0065_f7f0,
    0x0068_15c0,
    0x0065_de30,
    0x0044_a2c0,
    0x0044_abf0,
];

fn heap(e: &mut Engine, size: u32) -> u32 {
    e.call(NEW, &args![size.max(4)]).u32()
}

/// A vector whose element storage and proxy may be released by the real destructors.
fn vector(e: &mut Engine, at: u32, kind: Kind, count: u32, capacity: u32) -> u32 {
    let proxy = e.call(PROXY, &args![1u32, 0u32]).u32();
    e.mem.set_u32(proxy, at);
    e.mem.set_u32(at, proxy);
    let size = kind.size();
    let first = if capacity == 0 {
        0
    } else {
        heap(e, size * capacity)
    };
    for i in 0..count {
        element(e, first + size * i, kind, i + 1);
    }
    e.mem.set_u32(at + 0x0c, first);
    e.mem.set_u32(at + 0x10, first + size * count);
    e.mem.set_u32(at + 0x14, first + size * capacity);
    first
}

#[derive(Clone, Copy)]
enum Kind {
    Vertex,
    Guide,
    GuideVector,
    Texture,
    Vec3,
    FloatVector,
    Word,
}
impl Kind {
    fn size(self) -> u32 {
        match self {
            Self::Vertex | Self::Guide => 0x38,
            Self::GuideVector | Self::FloatVector => 0x18,
            Self::Texture => 0x2c,
            Self::Vec3 => 12,
            Self::Word => 4,
        }
    }
}

fn string(e: &mut Engine, at: u32, seed: u32) {
    // Alternate the small buffer and heap representation, including an empty string.
    let n = if seed % 3 == 0 {
        0
    } else if seed % 2 == 0 {
        22
    } else {
        6
    };
    let capacity = if n > 15 { 31 } else { 15 };
    let text = if capacity > 15 {
        let text = heap(e, capacity + 1);
        e.mem.set_u32(at + 4, text);
        text
    } else {
        at + 4
    };
    for i in 0..n {
        e.mem.set_u8(text + i, b'a' + (i % 20) as u8);
    }
    e.mem.set_u8(text + n, 0);
    e.mem.set_u32(at + 0x14, n);
    e.mem.set_u32(at + 0x18, capacity);
}

fn element(e: &mut Engine, at: u32, kind: Kind, seed: u32) {
    match kind {
        Kind::Guide => {
            vector(e, at, Kind::Vertex, seed % 3, seed % 3 + 1);
            for offset in [0x18, 0x1c, 0x24, 0x28, 0x2c] {
                e.mem.set_u32(at + offset, 0x3f80_0001 + seed * 31 + offset);
            }
            e.mem.set_u8(at + 0x20, seed as u8);
            e.mem.set_u32(at + 0x30, seed * 19);
            e.mem.set_u32(at + 0x34, seed * 7);
        }
        Kind::GuideVector => {
            vector(e, at, Kind::Guide, seed % 3, seed % 3 + 1);
        }
        Kind::FloatVector => {
            vector(e, at, Kind::Word, seed % 3, seed % 3 + 1);
        }
        Kind::Texture => {
            string(e, at, seed);
            for offset in [0x1c, 0x20, 0x24, 0x28] {
                e.mem.set_u32(at + offset, 0x3eaa_aaab + seed * 11 + offset);
            }
        }
        _ => {
            for word in 0..kind.size() / 4 {
                let bits = [
                    0x3f80_0001,
                    0xbfaa_aaaa,
                    0x7f81_2345,
                    1,
                    0x8000_0001,
                    0x7fc5_4321,
                ];
                e.mem
                    .set_u32(at + 4 * word, bits[((word + seed) % 6) as usize]);
            }
        }
    }
}

/// Copies and comparisons contain no arithmetic: their results must be identical under these
/// control words, including subnormals, both signs of zero and signalling/quiet NaN payloads.
const ROUNDING_BY_THREAD: [u16; 2] = [MAIN_THREAD, OTHER_THREADS];

fn branch_array(e: &mut Engine, count: u32, pattern: u32, special: u32) -> u32 {
    let first = heap(e, 4 * count);
    for i in 0..count {
        let value = match pattern {
            0 => ((i * 37 + 13) % 101) as f32,
            1 => i as f32,
            2 => (count - i) as f32,
            3 => (i % 3) as f32,
            _ => 1.0,
        };
        let item = heap(e, 0x38);
        e.mem.set_u32(
            item + 0x34,
            if i == count / 2 {
                special
            } else {
                value.to_bits()
            },
        );
        e.mem.set_u32(first + 4 * i, item);
    }
    first
}

#[test]
fn copy_guide() {
    Diff::new(entry!(0x00b1_ff50, frond_vectors::copy_guide(Ptr, Ptr) -> Ptr))
        .control_words(&ROUNDING_BY_THREAD)
        .family(&speedtree::SPEEDTREE)
        .family(&forms::FORMS)
        .family(&crt::CRT)
        .family(&leaf::LEAVES)
        .ignore_calls(FORMS_IN_PLACE)
        .max_calls(100_000)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(|e, c| {
            world(e);
            let source = heap(e, 0x38);
            element(e, source, Kind::Guide, c.word(0));
            let target = if c.word(1) == 1 {
                source
            } else {
                heap(e, 0x38)
            };
            // Only the map-index byte is copied; the adjacent padding belongs to the target.
            for offset in [0x21, 0x22, 0x23] {
                e.mem.set_u8(source + offset, 0x55);
                if target != source {
                    e.mem.set_u8(target + offset, 0xaa);
                }
            }
            vec![target, source]
        })
        .run()
        .assert_same();
}

#[test]
fn copy_vertex_vector() {
    Diff::new(entry!(0x00b2_00f0, frond_vectors::copy_vertex_vector(Ptr, Ptr) -> Ptr))
        .control_words(&ROUNDING_BY_THREAD)
        .family(&speedtree::SPEEDTREE)
        .family(&forms::FORMS)
        .family(&crt::CRT)
        .family(&leaf::LEAVES)
        .ignore_calls(FORMS_IN_PLACE)
        .max_calls(100_000)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(|e, c| {
            world(e);
            let source = heap(e, 0x38);
            vector(e, source, Kind::Vertex, c.word(0), c.word(0) + 1);
            let target = if c.word(1) == 1 {
                source
            } else {
                heap(e, 0x38)
            };
            vec![target, source]
        })
        .run()
        .assert_same();
}

#[test]
fn copy_texture() {
    Diff::new(entry!(0x00b2_2f80, frond_vectors::copy_texture(Ptr, Ptr) -> Ptr))
        .control_words(&ROUNDING_BY_THREAD)
        .family(&speedtree::SPEEDTREE)
        .family(&forms::FORMS)
        .family(&crt::CRT)
        .family(&leaf::LEAVES)
        .ignore_calls(FORMS_IN_PLACE)
        .max_calls(100_000)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(|e, c| {
            world(e);
            let source = heap(e, 0x38);
            element(e, source, Kind::Texture, c.word(0));
            let target = if c.word(1) == 1 {
                source
            } else {
                heap(e, 0x38)
            };
            vec![target, source]
        })
        .run()
        .assert_same();
}

#[test]
fn copy_float_vector() {
    Diff::new(entry!(0x00b2_2ff0, frond_vectors::copy_float_vector(Ptr, Ptr) -> Ptr))
        .control_words(&ROUNDING_BY_THREAD)
        .family(&speedtree::SPEEDTREE)
        .family(&forms::FORMS)
        .family(&crt::CRT)
        .family(&leaf::LEAVES)
        .ignore_calls(FORMS_IN_PLACE)
        .max_calls(100_000)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(|e, c| {
            world(e);
            let source = heap(e, 0x38);
            vector(e, source, Kind::Word, c.word(0), c.word(0) + 1);
            let target = if c.word(1) == 1 {
                source
            } else {
                heap(e, 0x38)
            };
            vec![target, source]
        })
        .run()
        .assert_same();
}

#[test]
fn copy_guide_vector() {
    Diff::new(entry!(0x00b2_31f0, frond_vectors::copy_guide_vector(Ptr, Ptr) -> Ptr))
        .control_words(&ROUNDING_BY_THREAD)
        .family(&speedtree::SPEEDTREE)
        .family(&forms::FORMS)
        .family(&crt::CRT)
        .family(&leaf::LEAVES)
        .ignore_calls(FORMS_IN_PLACE)
        .max_calls(100_000)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(|e, c| {
            world(e);
            let source = heap(e, 0x38);
            vector(e, source, Kind::Guide, c.word(0), c.word(0) + 1);
            let target = if c.word(1) == 1 {
                source
            } else {
                heap(e, 0x38)
            };
            vec![target, source]
        })
        .run()
        .assert_same();
}

#[test]
fn copy_guide_rounding_by_thread() {
    for word in ROUNDING_BY_THREAD {
        Diff::new(entry!(0x00b1_ff50, frond_vectors::copy_guide(Ptr, Ptr) -> Ptr))
            .family(&speedtree::SPEEDTREE)
            .family(&forms::FORMS)
            .family(&crt::CRT)
            .family(&leaf::LEAVES)
            .ignore_calls(FORMS_IN_PLACE)
            .max_calls(100_000)
            .control_words(&[word])
            .inputs(&[Input::F32])
            .float_sweep(64)
            .setup(|e, c| {
                world(e);
                let source = heap(e, 0x38);
                element(e, source, Kind::Guide, 2);
                for offset in [0x18, 0x1c, 0x24, 0x28, 0x2c] {
                    e.mem.set_u32(source + offset, c.f32(0).to_bits());
                }
                let target = heap(e, 0x38);
                vec![target, source]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn copy_texture_rounding_by_thread() {
    for word in ROUNDING_BY_THREAD {
        Diff::new(entry!(0x00b2_2f80, frond_vectors::copy_texture(Ptr, Ptr) -> Ptr))
            .family(&speedtree::SPEEDTREE)
            .family(&forms::FORMS)
            .family(&crt::CRT)
            .family(&leaf::LEAVES)
            .ignore_calls(FORMS_IN_PLACE)
            .max_calls(100_000)
            .control_words(&[word])
            .inputs(&[Input::F32])
            .float_sweep(64)
            .setup(|e, c| {
                world(e);
                let source = heap(e, 0x38);
                element(e, source, Kind::Texture, 2);
                for offset in [0x1c, 0x20, 0x24, 0x28] {
                    e.mem.set_u32(source + offset, c.f32(0).to_bits());
                }
                let target = heap(e, 0x38);
                vec![target, source]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn insert_vertices() {
    Diff::new(entry!(
        0x00b2_0360,
        frond_vectors::insert_vertices(Ptr, u32, u32, u32, Ptr)
    ))
    .control_words(&ROUNDING_BY_THREAD)
    .family(&speedtree::SPEEDTREE)
    .family(&forms::FORMS)
    .family(&crt::CRT)
    .family(&leaf::LEAVES)
    .ignore_calls(FORMS_IN_PLACE)
    .max_calls(100_000)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]), Input::Flag])
    .expect_stops(|c| matches!(c.word(0), 1 | 10))
    .setup(|e, c| {
        world(e);
        let kind = Kind::Vertex;
        let (len, cap, pos, count) = match c.word(0) {
            0 => (3, 3, 1, 0),
            1 => (3, 3, 1, u32::MAX),
            2 => (0, 0, 0, 2),
            3 => (4, 4, 2, 1),
            4 => (2, 2, 1, 5),
            5 => (4, 9, 3, 3),
            6 => (4, 9, 2, 2),
            7 => (4, 9, 1, 2),
            8 => (4, 9, 4, 2),
            _ => (0, 4, 0, 2),
        };
        let at = heap(e, 0x18);
        let first = vector(e, at, kind, len, cap);
        if c.word(0) == 10 {
            let end = first.wrapping_sub(8 * kind.size());
            e.mem.set_u32(at + 0x10, end);
            e.mem.set_u32(at + 0x14, end);
        }
        let value = if c.word(1) == 1 && len > 0 {
            first + kind.size()
        } else {
            let value = heap(e, kind.size());
            element(e, value, kind, 2);
            value
        };
        vec![
            at,
            0,
            first + kind.size() * pos,
            if c.word(0) == 10 { 1 } else { count },
            value,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn insert_guide_vectors() {
    Diff::new(entry!(
        0x00b2_0ce0,
        frond_vectors::insert_guide_vectors(Ptr, u32, u32, u32, Ptr)
    ))
    .control_words(&ROUNDING_BY_THREAD)
    .family(&speedtree::SPEEDTREE)
    .family(&forms::FORMS)
    .family(&crt::CRT)
    .family(&leaf::LEAVES)
    .ignore_calls(FORMS_IN_PLACE)
    .max_calls(100_000)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]), Input::Flag])
    .expect_stops(|c| matches!(c.word(0), 1 | 10))
    .setup(|e, c| {
        world(e);
        let kind = Kind::GuideVector;
        let (len, cap, pos, count) = match c.word(0) {
            0 => (3, 3, 1, 0),
            1 => (3, 3, 1, u32::MAX),
            2 => (0, 0, 0, 2),
            3 => (4, 4, 2, 1),
            4 => (2, 2, 1, 5),
            5 => (4, 9, 3, 3),
            6 => (4, 9, 2, 2),
            7 => (4, 9, 1, 2),
            8 => (4, 9, 4, 2),
            _ => (0, 4, 0, 2),
        };
        let at = heap(e, 0x18);
        let first = vector(e, at, kind, len, cap);
        if c.word(0) == 10 {
            let end = first.wrapping_sub(8 * kind.size());
            e.mem.set_u32(at + 0x10, end);
            e.mem.set_u32(at + 0x14, end);
        }
        let value = if c.word(1) == 1 && len > 0 {
            first + kind.size()
        } else {
            let value = heap(e, kind.size());
            element(e, value, kind, 2);
            value
        };
        vec![
            at,
            0,
            first + kind.size() * pos,
            if c.word(0) == 10 { 1 } else { count },
            value,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn insert_textures() {
    Diff::new(entry!(
        0x00b2_1560,
        frond_vectors::insert_textures(Ptr, u32, u32, u32, Ptr)
    ))
    .control_words(&ROUNDING_BY_THREAD)
    .family(&speedtree::SPEEDTREE)
    .family(&forms::FORMS)
    .family(&crt::CRT)
    .family(&leaf::LEAVES)
    .ignore_calls(FORMS_IN_PLACE)
    .max_calls(100_000)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]), Input::Flag])
    .expect_stops(|c| matches!(c.word(0), 1 | 10))
    .setup(|e, c| {
        world(e);
        let kind = Kind::Texture;
        let (len, cap, pos, count) = match c.word(0) {
            0 => (3, 3, 1, 0),
            1 => (3, 3, 1, u32::MAX),
            2 => (0, 0, 0, 2),
            3 => (4, 4, 2, 1),
            4 => (2, 2, 1, 5),
            5 => (4, 9, 3, 3),
            6 => (4, 9, 2, 2),
            7 => (4, 9, 1, 2),
            8 => (4, 9, 4, 2),
            _ => (0, 4, 0, 2),
        };
        let at = heap(e, 0x18);
        let first = vector(e, at, kind, len, cap);
        if c.word(0) == 10 {
            let end = first.wrapping_sub(8 * kind.size());
            e.mem.set_u32(at + 0x10, end);
            e.mem.set_u32(at + 0x14, end);
        }
        let value = if c.word(1) == 1 && len > 0 {
            first + kind.size()
        } else {
            let value = heap(e, kind.size());
            element(e, value, kind, 2);
            value
        };
        vec![
            at,
            0,
            first + kind.size() * pos,
            if c.word(0) == 10 { 1 } else { count },
            value,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn insert_vectors() {
    Diff::new(entry!(
        0x00b2_1e00,
        frond_vectors::insert_vectors(Ptr, u32, u32, u32, Ptr)
    ))
    .control_words(&ROUNDING_BY_THREAD)
    .family(&speedtree::SPEEDTREE)
    .family(&forms::FORMS)
    .family(&crt::CRT)
    .family(&leaf::LEAVES)
    .ignore_calls(FORMS_IN_PLACE)
    .max_calls(100_000)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]), Input::Flag])
    .expect_stops(|c| matches!(c.word(0), 1 | 10))
    .setup(|e, c| {
        world(e);
        let kind = Kind::Vec3;
        let (len, cap, pos, count) = match c.word(0) {
            0 => (3, 3, 1, 0),
            1 => (3, 3, 1, u32::MAX),
            2 => (0, 0, 0, 2),
            3 => (4, 4, 2, 1),
            4 => (2, 2, 1, 5),
            5 => (4, 9, 3, 3),
            6 => (4, 9, 2, 2),
            7 => (4, 9, 1, 2),
            8 => (4, 9, 4, 2),
            _ => (0, 4, 0, 2),
        };
        let at = heap(e, 0x18);
        let first = vector(e, at, kind, len, cap);
        if c.word(0) == 10 {
            let end = first.wrapping_sub(8 * kind.size());
            e.mem.set_u32(at + 0x10, end);
            e.mem.set_u32(at + 0x14, end);
        }
        let value = if c.word(1) == 1 && len > 0 {
            first + kind.size()
        } else {
            let value = heap(e, kind.size());
            element(e, value, kind, 2);
            value
        };
        vec![
            at,
            0,
            first + kind.size() * pos,
            if c.word(0) == 10 { 1 } else { count },
            value,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn insert_float_vectors() {
    Diff::new(entry!(
        0x00b2_2700,
        frond_vectors::insert_float_vectors(Ptr, u32, u32, u32, Ptr)
    ))
    .control_words(&ROUNDING_BY_THREAD)
    .family(&speedtree::SPEEDTREE)
    .family(&forms::FORMS)
    .family(&crt::CRT)
    .family(&leaf::LEAVES)
    .ignore_calls(FORMS_IN_PLACE)
    .max_calls(100_000)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]), Input::Flag])
    .expect_stops(|c| matches!(c.word(0), 1 | 10))
    .setup(|e, c| {
        world(e);
        let kind = Kind::FloatVector;
        let (len, cap, pos, count) = match c.word(0) {
            0 => (3, 3, 1, 0),
            1 => (3, 3, 1, u32::MAX),
            2 => (0, 0, 0, 2),
            3 => (4, 4, 2, 1),
            4 => (2, 2, 1, 5),
            5 => (4, 9, 3, 3),
            6 => (4, 9, 2, 2),
            7 => (4, 9, 1, 2),
            8 => (4, 9, 4, 2),
            _ => (0, 4, 0, 2),
        };
        let at = heap(e, 0x18);
        let first = vector(e, at, kind, len, cap);
        if c.word(0) == 10 {
            let end = first.wrapping_sub(8 * kind.size());
            e.mem.set_u32(at + 0x10, end);
            e.mem.set_u32(at + 0x14, end);
        }
        let value = if c.word(1) == 1 && len > 0 {
            first + kind.size()
        } else {
            let value = heap(e, kind.size());
            element(e, value, kind, 2);
            value
        };
        vec![
            at,
            0,
            first + kind.size() * pos,
            if c.word(0) == 10 { 1 } else { count },
            value,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn construct_proxy() {
    Diff::new(entry!(0x00b2_0ba0, frond_vectors::construct_proxy(Ptr, u32) -> Ptr))
        .control_words(&ROUNDING_BY_THREAD)
        .family(&speedtree::SPEEDTREE)
        .family(&forms::FORMS)
        .family(&crt::CRT)
        .family(&leaf::LEAVES)
        .ignore_calls(FORMS_IN_PLACE)
        .max_calls(100_000)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            if c.word(0) == 0 {
                e.register(PROXY, |_, _| ret(0));
            }
            let at = heap(e, 0x18);
            e.mem.set_u32(at + 0x10, 0x1234);
            vec![at, 0]
        })
        .run()
        .assert_same();
}

#[test]
fn destroy_guide_vectors() {
    Diff::new(entry!(
        0x00b2_0c30,
        frond_vectors::destroy_guide_vectors(u32, u32, u32)
    ))
    .control_words(&ROUNDING_BY_THREAD)
    .family(&speedtree::SPEEDTREE)
    .family(&forms::FORMS)
    .family(&crt::CRT)
    .family(&leaf::LEAVES)
    .ignore_calls(FORMS_IN_PLACE)
    .max_calls(100_000)
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, c| {
        world(e);
        let at = heap(e, 0x18);
        let first = vector(e, at, Kind::GuideVector, c.word(0), c.word(0));
        vec![0, first, first + 0x18 * c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn destroy_float_vectors() {
    Diff::new(entry!(
        0x00b2_2650,
        frond_vectors::destroy_float_vectors(u32, u32, u32)
    ))
    .control_words(&ROUNDING_BY_THREAD)
    .family(&speedtree::SPEEDTREE)
    .family(&forms::FORMS)
    .family(&crt::CRT)
    .family(&leaf::LEAVES)
    .ignore_calls(FORMS_IN_PLACE)
    .max_calls(100_000)
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, c| {
        world(e);
        let at = heap(e, 0x18);
        let first = vector(e, at, Kind::FloatVector, c.word(0), c.word(0));
        vec![0, first, first + 0x18 * c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn erase_guide_vectors() {
    Diff::new(
        entry!(0x00b1_ffd0, frond_vectors::erase_guide_vectors(Ptr, Ptr, u32, u32, u32, u32) -> Ptr),
    )
.control_words(&ROUNDING_BY_THREAD)
.family(&speedtree::SPEEDTREE)
.family(&forms::FORMS)
.family(&crt::CRT)
.family(&leaf::LEAVES)
.ignore_calls(FORMS_IN_PLACE)
.max_calls(100_000)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, c| {
        world(e);
        let at = if c.word(0) == 6 {
            e.map(0, 0x1000);
            0
        } else {
            heap(e, 0x18)
        };
        let first = vector(e, at, Kind::GuideVector, 4, 5);
        let (from, to) = match c.word(0) {
            0 => (1, 1),
            1 => (0, 4),
            2 => (1, 3),
            _ => (3, 4),
        };
        let (from, to) = match c.word(0) {
            4 => (first - 0x18, first - 0x18),
            5 => (first + 6 * 0x18, first + 6 * 0x18),
            6 => (first, first),
            _ => (first + 0x18 * from, first + 0x18 * to),
        };
        let out = heap(e, 8);
        vec![at, out, 0, from, 0, to]
    })
    .run()
    .assert_same();
}

#[test]
fn advance_vertex_iterator() {
    Diff::new(entry!(0x00b2_3460, frond_vectors::advance_vertex_iterator(Ptr, i32) -> Ptr))
        .control_words(&ROUNDING_BY_THREAD)
        .family(&speedtree::SPEEDTREE)
        .family(&forms::FORMS)
        .family(&crt::CRT)
        .family(&leaf::LEAVES)
        .ignore_calls(FORMS_IN_PLACE)
        .max_calls(100_000)
        .inputs(&[
            Input::Of(&[0xffff_fffd, 0xffff_fffe, 0xffff_ffff, 0, 1, 2, 3]),
            Input::Flag,
        ])
        .setup(|e, c| {
            world(e);
            let at = heap(e, 0x18);
            let first = vector(e, at, Kind::Vertex, 4, 5);
            // Bounds are bytes; use this instantiation's stride independently of element contents.
            e.mem.set_u32(at + 0x10, first + 4 * 56);
            let iterator = heap(e, 8);
            let proxy = e.mem.u32(at);
            e.mem
                .set_u32(iterator, if c.word(1) == 0 { 0 } else { proxy });
            e.mem.set_u32(iterator + 4, first + 2 * 56);
            if c.word(1) == 0 {
                e.map(0, 0x1000);
                e.mem.set_u32(0x0c, first);
                e.mem.set_u32(0x10, first + 4 * 56);
            }
            vec![iterator, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn advance_texture_iterator() {
    Diff::new(entry!(0x00b2_3520, frond_vectors::advance_texture_iterator(Ptr, i32) -> Ptr))
        .control_words(&ROUNDING_BY_THREAD)
        .family(&speedtree::SPEEDTREE)
        .family(&forms::FORMS)
        .family(&crt::CRT)
        .family(&leaf::LEAVES)
        .ignore_calls(FORMS_IN_PLACE)
        .max_calls(100_000)
        .inputs(&[
            Input::Of(&[0xffff_fffd, 0xffff_fffe, 0xffff_ffff, 0, 1, 2, 3]),
            Input::Flag,
        ])
        .setup(|e, c| {
            world(e);
            let at = heap(e, 0x18);
            let first = vector(e, at, Kind::Vertex, 4, 5);
            // Bounds are bytes; use this instantiation's stride independently of element contents.
            e.mem.set_u32(at + 0x10, first + 4 * 44);
            let iterator = heap(e, 8);
            let proxy = e.mem.u32(at);
            e.mem
                .set_u32(iterator, if c.word(1) == 0 { 0 } else { proxy });
            e.mem.set_u32(iterator + 4, first + 2 * 44);
            if c.word(1) == 0 {
                e.map(0, 0x1000);
                e.mem.set_u32(0x0c, first);
                e.mem.set_u32(0x10, first + 4 * 44);
            }
            vec![iterator, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn advance_vector_iterator() {
    Diff::new(entry!(0x00b2_35e0, frond_vectors::advance_vector_iterator(Ptr, i32) -> Ptr))
        .control_words(&ROUNDING_BY_THREAD)
        .family(&speedtree::SPEEDTREE)
        .family(&forms::FORMS)
        .family(&crt::CRT)
        .family(&leaf::LEAVES)
        .ignore_calls(FORMS_IN_PLACE)
        .max_calls(100_000)
        .inputs(&[
            Input::Of(&[0xffff_fffd, 0xffff_fffe, 0xffff_ffff, 0, 1, 2, 3]),
            Input::Flag,
        ])
        .setup(|e, c| {
            world(e);
            let at = heap(e, 0x18);
            let first = vector(e, at, Kind::Vertex, 4, 5);
            // Bounds are bytes; use this instantiation's stride independently of element contents.
            e.mem.set_u32(at + 0x10, first + 4 * 12);
            let iterator = heap(e, 8);
            let proxy = e.mem.u32(at);
            e.mem
                .set_u32(iterator, if c.word(1) == 0 { 0 } else { proxy });
            e.mem.set_u32(iterator + 4, first + 2 * 12);
            if c.word(1) == 0 {
                e.map(0, 0x1000);
                e.mem.set_u32(0x0c, first);
                e.mem.set_u32(0x10, first + 4 * 12);
            }
            vec![iterator, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn allocate_vertices() {
    Diff::new(entry!(0x00b2_3980, frond_vectors::allocate_vertices(u32, u32) -> u32))
        .control_words(&ROUNDING_BY_THREAD)
        .family(&speedtree::SPEEDTREE)
        .family(&forms::FORMS)
        .family(&crt::CRT)
        .family(&leaf::LEAVES)
        .ignore_calls(FORMS_IN_PLACE)
        .max_calls(100_000)
        .inputs(&[Input::Of(&[0, 1, 3, 76695845, 0xffff_ffff])])
        .expect_stops(|c| c.word(0) > 76695844)
        .setup(|e, c| {
            world(e);
            vec![c.word(0), 0]
        })
        .run()
        .assert_same();
}

#[test]
fn allocate_vectors() {
    Diff::new(entry!(0x00b2_3aa0, frond_vectors::allocate_vectors(u32, u32) -> u32))
        .control_words(&ROUNDING_BY_THREAD)
        .family(&speedtree::SPEEDTREE)
        .family(&forms::FORMS)
        .family(&crt::CRT)
        .family(&leaf::LEAVES)
        .ignore_calls(FORMS_IN_PLACE)
        .max_calls(100_000)
        .inputs(&[Input::Of(&[0, 1, 3, 178956971, 0xffff_ffff])])
        .expect_stops(|c| c.word(0) > 178956970)
        .setup(|e, c| {
            world(e);
            vec![c.word(0), 0]
        })
        .run()
        .assert_same();
}

#[test]
fn allocate_textures() {
    Diff::new(entry!(0x00b2_3b50, frond_vectors::allocate_textures(u32, u32) -> u32))
        .control_words(&ROUNDING_BY_THREAD)
        .family(&speedtree::SPEEDTREE)
        .family(&forms::FORMS)
        .family(&crt::CRT)
        .family(&leaf::LEAVES)
        .ignore_calls(FORMS_IN_PLACE)
        .max_calls(100_000)
        .inputs(&[Input::Of(&[0, 1, 3, 97612894, 0xffff_ffff])])
        .expect_stops(|c| c.word(0) > 97612893)
        .setup(|e, c| {
            world(e);
            vec![c.word(0), 0]
        })
        .run()
        .assert_same();
}

#[test]
fn allocate_vec3s() {
    Diff::new(entry!(0x00b2_3bb0, frond_vectors::allocate_vec3s(u32, u32) -> u32))
        .control_words(&ROUNDING_BY_THREAD)
        .family(&speedtree::SPEEDTREE)
        .family(&forms::FORMS)
        .family(&crt::CRT)
        .family(&leaf::LEAVES)
        .ignore_calls(FORMS_IN_PLACE)
        .max_calls(100_000)
        .inputs(&[Input::Of(&[0, 1, 3, 357913942, 0xffff_ffff])])
        .expect_stops(|c| c.word(0) > 357913941)
        .setup(|e, c| {
            world(e);
            vec![c.word(0), 0]
        })
        .run()
        .assert_same();
}

#[test]
fn allocate_words() {
    Diff::new(entry!(0x00b1_6b00, branch_sort::allocate_words(u32, u32) -> u32))
        .control_words(&ROUNDING_BY_THREAD)
        .family(&speedtree::SPEEDTREE)
        .family(&forms::FORMS)
        .family(&crt::CRT)
        .family(&leaf::LEAVES)
        .ignore_calls(FORMS_IN_PLACE)
        .max_calls(100_000)
        .inputs(&[Input::Of(&[0, 1, 3, 1073741824, 0xffff_ffff])])
        .expect_stops(|c| c.word(0) > 1073741823)
        .setup(|e, c| {
            world(e);
            vec![c.word(0), 0]
        })
        .run()
        .assert_same();
}

#[test]
fn copy_six_words() {
    Diff::new(entry!(0x00b2_36a0, frond_vectors::copy_six_words(u32, u32, u32) -> u32))
        .control_words(&ROUNDING_BY_THREAD)
        .family(&speedtree::SPEEDTREE)
        .family(&forms::FORMS)
        .family(&crt::CRT)
        .family(&leaf::LEAVES)
        .ignore_calls(FORMS_IN_PLACE)
        .max_calls(100_000)
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
        .setup(|e, c| {
            world(e);
            let source = heap(e, 120);
            let target = heap(e, 120);
            for i in 0..30 {
                e.mem.set_u32(source + 4 * i, 0x7f80_0001 + i);
                e.mem.set_u32(target + 4 * i, 0xbe00_0001 + i);
            }
            let count = c.word(0);
            let destination = if c.word(1) == 1 { source + 24 } else { target };
            vec![source, source + 24 * count, destination]
        })
        .run()
        .assert_same();
}

#[test]
fn assign_guides() {
    Diff::new(entry!(0x00b2_3760, frond_vectors::assign_guides(u32, u32, u32) -> u32))
        .control_words(&ROUNDING_BY_THREAD)
        .family(&speedtree::SPEEDTREE)
        .family(&forms::FORMS)
        .family(&crt::CRT)
        .family(&leaf::LEAVES)
        .ignore_calls(FORMS_IN_PLACE)
        .max_calls(100_000)
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
        .setup(|e, c| {
            world(e);
            let source = heap(e, 280);
            let target = heap(e, 280);
            for i in 0..5 {
                element(e, source + 56 * i, Kind::Guide, i + 1);
                element(e, target + 56 * i, Kind::Guide, i + 4);
            }
            let count = c.word(0);
            let destination = if c.word(1) == 1 { source + 56 } else { target };
            vec![source, source + 56 * count, destination]
        })
        .run()
        .assert_same();
}

#[test]
fn assign_textures() {
    Diff::new(entry!(0x00b2_3830, frond_vectors::assign_textures(u32, u32, u32) -> u32))
        .control_words(&ROUNDING_BY_THREAD)
        .family(&speedtree::SPEEDTREE)
        .family(&forms::FORMS)
        .family(&crt::CRT)
        .family(&leaf::LEAVES)
        .ignore_calls(FORMS_IN_PLACE)
        .max_calls(100_000)
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
        .setup(|e, c| {
            world(e);
            let source = heap(e, 220);
            let target = heap(e, 220);
            for i in 0..5 {
                element(e, source + 44 * i, Kind::Texture, i + 1);
                element(e, target + 44 * i, Kind::Texture, i + 4);
            }
            let count = c.word(0);
            let destination = if c.word(1) == 1 { source + 44 } else { target };
            vec![source, source + 44 * count, destination]
        })
        .run()
        .assert_same();
}

#[test]
fn move_guides_backward() {
    Diff::new(entry!(0x00b2_38e0, frond_vectors::move_guides_backward(u32, u32, u32) -> u32))
        .control_words(&ROUNDING_BY_THREAD)
        .family(&speedtree::SPEEDTREE)
        .family(&forms::FORMS)
        .family(&crt::CRT)
        .family(&leaf::LEAVES)
        .ignore_calls(FORMS_IN_PLACE)
        .max_calls(100_000)
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
        .setup(|e, c| {
            world(e);
            let source = heap(e, 280);
            let target = heap(e, 280);
            for i in 0..5 {
                element(e, source + 56 * i, Kind::Guide, i + 1);
                element(e, target + 56 * i, Kind::Guide, i + 4);
            }
            let count = c.word(0);
            let destination = if c.word(1) == 1 { source + 56 } else { target };
            vec![source, source + 56 * count, destination + 56 * count]
        })
        .run()
        .assert_same();
}

#[test]
fn move_vertices_backward() {
    Diff::new(entry!(0x00b2_3930, frond_vectors::move_vertices_backward(u32, u32, u32) -> u32))
        .control_words(&ROUNDING_BY_THREAD)
        .family(&speedtree::SPEEDTREE)
        .family(&forms::FORMS)
        .family(&crt::CRT)
        .family(&leaf::LEAVES)
        .ignore_calls(FORMS_IN_PLACE)
        .max_calls(100_000)
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
        .setup(|e, c| {
            world(e);
            let source = heap(e, 280);
            let target = heap(e, 280);
            for i in 0..70 {
                e.mem.set_u32(source + 4 * i, 0x7f80_0001 + i);
                e.mem.set_u32(target + 4 * i, 0xbe00_0001 + i);
            }
            let count = c.word(0);
            let destination = if c.word(1) == 1 { source + 56 } else { target };
            vec![source, source + 56 * count, destination + 56 * count]
        })
        .run()
        .assert_same();
}

#[test]
fn move_guide_vectors_backward() {
    Diff::new(
        entry!(0x00b2_39e0, frond_vectors::move_guide_vectors_backward(u32, u32, u32) -> u32),
    )
    .control_words(&ROUNDING_BY_THREAD)
    .family(&speedtree::SPEEDTREE)
    .family(&forms::FORMS)
    .family(&crt::CRT)
    .family(&leaf::LEAVES)
    .ignore_calls(FORMS_IN_PLACE)
    .max_calls(100_000)
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
    .setup(|e, c| {
        world(e);
        let source = heap(e, 120);
        let target = heap(e, 120);
        for i in 0..5 {
            element(e, source + 24 * i, Kind::GuideVector, i + 1);
            element(e, target + 24 * i, Kind::GuideVector, i + 4);
        }
        let count = c.word(0);
        let destination = if c.word(1) == 1 { source + 24 } else { target };
        vec![source, source + 24 * count, destination + 24 * count]
    })
    .run()
    .assert_same();
}

#[test]
fn move_textures_backward() {
    Diff::new(entry!(0x00b2_3b00, frond_vectors::move_textures_backward(u32, u32, u32) -> u32))
        .control_words(&ROUNDING_BY_THREAD)
        .family(&speedtree::SPEEDTREE)
        .family(&forms::FORMS)
        .family(&crt::CRT)
        .family(&leaf::LEAVES)
        .ignore_calls(FORMS_IN_PLACE)
        .max_calls(100_000)
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
        .setup(|e, c| {
            world(e);
            let source = heap(e, 220);
            let target = heap(e, 220);
            for i in 0..5 {
                element(e, source + 44 * i, Kind::Texture, i + 1);
                element(e, target + 44 * i, Kind::Texture, i + 4);
            }
            let count = c.word(0);
            let destination = if c.word(1) == 1 { source + 44 } else { target };
            vec![source, source + 44 * count, destination + 44 * count]
        })
        .run()
        .assert_same();
}

#[test]
fn move_float_vectors_backward() {
    Diff::new(
        entry!(0x00b2_3c10, frond_vectors::move_float_vectors_backward(u32, u32, u32) -> u32),
    )
    .control_words(&ROUNDING_BY_THREAD)
    .family(&speedtree::SPEEDTREE)
    .family(&forms::FORMS)
    .family(&crt::CRT)
    .family(&leaf::LEAVES)
    .ignore_calls(FORMS_IN_PLACE)
    .max_calls(100_000)
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
    .setup(|e, c| {
        world(e);
        let source = heap(e, 120);
        let target = heap(e, 120);
        for i in 0..5 {
            element(e, source + 24 * i, Kind::FloatVector, i + 1);
            element(e, target + 24 * i, Kind::FloatVector, i + 4);
        }
        let count = c.word(0);
        let destination = if c.word(1) == 1 { source + 24 } else { target };
        vec![source, source + 24 * count, destination + 24 * count]
    })
    .run()
    .assert_same();
}

#[test]
fn copy_vec3s_backward() {
    Diff::new(entry!(0x00b1_69c0, branch_sort::copy_vec3s_backward(u32, u32, u32) -> u32))
        .control_words(&ROUNDING_BY_THREAD)
        .family(&speedtree::SPEEDTREE)
        .family(&forms::FORMS)
        .family(&crt::CRT)
        .family(&leaf::LEAVES)
        .ignore_calls(FORMS_IN_PLACE)
        .max_calls(100_000)
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
        .setup(|e, c| {
            world(e);
            let source = heap(e, 60);
            let target = heap(e, 60);
            for i in 0..15 {
                e.mem.set_u32(source + 4 * i, 0x7f80_0001 + i);
                e.mem.set_u32(target + 4 * i, 0xbe00_0001 + i);
            }
            let count = c.word(0);
            let destination = if c.word(1) == 1 { source + 12 } else { target };
            vec![source, source + 12 * count, destination + 12 * count]
        })
        .run()
        .assert_same();
}

#[test]
fn copy_six_words_backward() {
    Diff::new(entry!(0x00b1_6a10, branch_sort::copy_six_words_backward(u32, u32, u32) -> u32))
        .control_words(&ROUNDING_BY_THREAD)
        .family(&speedtree::SPEEDTREE)
        .family(&forms::FORMS)
        .family(&crt::CRT)
        .family(&leaf::LEAVES)
        .ignore_calls(FORMS_IN_PLACE)
        .max_calls(100_000)
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
        .setup(|e, c| {
            world(e);
            let source = heap(e, 120);
            let target = heap(e, 120);
            for i in 0..30 {
                e.mem.set_u32(source + 4 * i, 0x7f80_0001 + i);
                e.mem.set_u32(target + 4 * i, 0xbe00_0001 + i);
            }
            let count = c.word(0);
            let destination = if c.word(1) == 1 { source + 24 } else { target };
            vec![source, source + 24 * count, destination + 24 * count]
        })
        .run()
        .assert_same();
}

#[test]
fn copy_words_backward() {
    Diff::new(entry!(0x00b1_6a60, branch_sort::copy_words_backward(u32, u32, u32) -> u32))
        .control_words(&ROUNDING_BY_THREAD)
        .family(&speedtree::SPEEDTREE)
        .family(&forms::FORMS)
        .family(&crt::CRT)
        .family(&leaf::LEAVES)
        .ignore_calls(FORMS_IN_PLACE)
        .max_calls(100_000)
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
        .setup(|e, c| {
            world(e);
            let source = heap(e, 20);
            let target = heap(e, 20);
            for i in 0..5 {
                e.mem.set_u32(source + 4 * i, 0x7f80_0001 + i);
                e.mem.set_u32(target + 4 * i, 0xbe00_0001 + i);
            }
            let count = c.word(0);
            let destination = if c.word(1) == 1 { source + 4 } else { target };
            vec![source, source + 4 * count, destination + 4 * count]
        })
        .run()
        .assert_same();
}

#[test]
fn copy_vec3s() {
    Diff::new(entry!(0x00b1_6dc0, branch_sort::copy_vec3s(u32, u32, u32, u32) -> u32))
        .control_words(&ROUNDING_BY_THREAD)
        .family(&speedtree::SPEEDTREE)
        .family(&forms::FORMS)
        .family(&crt::CRT)
        .family(&leaf::LEAVES)
        .ignore_calls(FORMS_IN_PLACE)
        .max_calls(100_000)
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
        .setup(|e, c| {
            world(e);
            let source = heap(e, 60);
            let target = heap(e, 60);
            for i in 0..15 {
                e.mem.set_u32(source + 4 * i, 0x7f80_0001 + i);
                e.mem.set_u32(target + 4 * i, 0xbe00_0001 + i);
            }
            let count = c.word(0);
            let destination = if c.word(1) == 1 { source + 12 } else { target };
            vec![source, source + 12 * count, destination, 0]
        })
        .run()
        .assert_same();
}

#[test]
fn copy_vectors() {
    Diff::new(entry!(0x00b1_6e40, branch_sort::copy_vectors(u32, u32, u32, u32) -> u32))
        .control_words(&ROUNDING_BY_THREAD)
        .family(&speedtree::SPEEDTREE)
        .family(&forms::FORMS)
        .family(&crt::CRT)
        .family(&leaf::LEAVES)
        .ignore_calls(FORMS_IN_PLACE)
        .max_calls(100_000)
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
        .setup(|e, c| {
            world(e);
            let source = heap(e, 120);
            let target = heap(e, 120);
            for i in 0..30 {
                e.mem.set_u32(source + 4 * i, 0x7f80_0001 + i);
                e.mem.set_u32(target + 4 * i, 0xbe00_0001 + i);
            }
            let count = c.word(0);
            let destination = if c.word(1) == 1 { source + 24 } else { target };
            vec![source, source + 24 * count, destination, 0]
        })
        .run()
        .assert_same();
}

#[test]
fn uninit_six_words_backward() {
    Diff::new(entry!(0x00b1_6ec0, branch_sort::uninit_six_words_backward(u32, u32, u32, u32, u32, u32) -> u32))
.control_words(&ROUNDING_BY_THREAD)
.family(&speedtree::SPEEDTREE)
.family(&forms::FORMS)
.family(&crt::CRT)
.family(&leaf::LEAVES)
.ignore_calls(FORMS_IN_PLACE)
.max_calls(100_000)
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
        .setup(|e, c| {
            world(e);
            let source = heap(e, 120);
            let target = heap(e, 120);
            for i in 0..30 { e.mem.set_u32(source + 4 * i, 0x7f80_0001 + i); e.mem.set_u32(target + 4 * i, 0xbe00_0001 + i); }
            let count = c.word(0);
            let destination = if c.word(1) == 1 { source + 24 } else { target };
            vec![source, source + 24 * count, destination + 24 * count, 0, 0, 0]
        })
        .run().assert_same();
}

#[test]
fn relocate_vec3s() {
    Diff::new(entry!(0x00b1_7740, branch_sort::relocate_vec3s(u32, u32, u32, u32) -> u32))
        .control_words(&ROUNDING_BY_THREAD)
        .family(&speedtree::SPEEDTREE)
        .family(&forms::FORMS)
        .family(&crt::CRT)
        .family(&leaf::LEAVES)
        .ignore_calls(FORMS_IN_PLACE)
        .max_calls(100_000)
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
        .setup(|e, c| {
            world(e);
            let source = heap(e, 60);
            let target = heap(e, 60);
            for i in 0..15 {
                e.mem.set_u32(source + 4 * i, 0x7f80_0001 + i);
                e.mem.set_u32(target + 4 * i, 0xbe00_0001 + i);
            }
            let count = c.word(0);
            let destination = if c.word(1) == 1 { source + 12 } else { target };
            vec![source, source + 12 * count, destination, 0]
        })
        .run()
        .assert_same();
}

#[test]
fn relocate_vectors() {
    Diff::new(entry!(0x00b1_7790, branch_sort::relocate_vectors(u32, u32, u32, u32) -> u32))
        .control_words(&ROUNDING_BY_THREAD)
        .family(&speedtree::SPEEDTREE)
        .family(&forms::FORMS)
        .family(&crt::CRT)
        .family(&leaf::LEAVES)
        .ignore_calls(FORMS_IN_PLACE)
        .max_calls(100_000)
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
        .setup(|e, c| {
            world(e);
            let source = heap(e, 120);
            let target = heap(e, 120);
            for i in 0..30 {
                e.mem.set_u32(source + 4 * i, 0x7f80_0001 + i);
                e.mem.set_u32(target + 4 * i, 0xbe00_0001 + i);
            }
            let count = c.word(0);
            let destination = if c.word(1) == 1 { source + 24 } else { target };
            vec![source, source + 24 * count, destination, 0]
        })
        .run()
        .assert_same();
}

#[test]
fn uninit_words() {
    Diff::new(entry!(0x00b1_77e0, branch_sort::uninit_words(u32, u32, u32, u32) -> u32))
        .control_words(&ROUNDING_BY_THREAD)
        .family(&speedtree::SPEEDTREE)
        .family(&forms::FORMS)
        .family(&crt::CRT)
        .family(&leaf::LEAVES)
        .ignore_calls(FORMS_IN_PLACE)
        .max_calls(100_000)
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
        .setup(|e, c| {
            world(e);
            let source = heap(e, 20);
            let target = heap(e, 20);
            for i in 0..5 {
                e.mem.set_u32(source + 4 * i, 0x7f80_0001 + i);
                e.mem.set_u32(target + 4 * i, 0xbe00_0001 + i);
            }
            let count = c.word(0);
            let destination = if c.word(1) == 1 { source + 4 } else { target };
            vec![source, source + 4 * count, destination, 0]
        })
        .run()
        .assert_same();
}

#[test]
fn move_words_backward() {
    Diff::new(entry!(0x00b1_7ac0, branch_sort::move_words_backward(u32, u32, u32) -> u32))
        .control_words(&ROUNDING_BY_THREAD)
        .family(&speedtree::SPEEDTREE)
        .family(&forms::FORMS)
        .family(&crt::CRT)
        .family(&leaf::LEAVES)
        .ignore_calls(FORMS_IN_PLACE)
        .max_calls(100_000)
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
        .setup(|e, c| {
            world(e);
            let source = heap(e, 20);
            let target = heap(e, 20);
            for i in 0..5 {
                e.mem.set_u32(source + 4 * i, 0x7f80_0001 + i);
                e.mem.set_u32(target + 4 * i, 0xbe00_0001 + i);
            }
            let count = c.word(0);
            let destination = if c.word(1) == 1 { source + 4 } else { target };
            vec![source, source + 4 * count, destination + 4 * count]
        })
        .run()
        .assert_same();
}

#[test]
fn uninit_vec3s() {
    Diff::new(entry!(0x00b1_7b40, branch_sort::uninit_vec3s(u32, u32, u32, u32, u32, u32) -> u32))
        .control_words(&ROUNDING_BY_THREAD)
        .family(&speedtree::SPEEDTREE)
        .family(&forms::FORMS)
        .family(&crt::CRT)
        .family(&leaf::LEAVES)
        .ignore_calls(FORMS_IN_PLACE)
        .max_calls(100_000)
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
        .setup(|e, c| {
            world(e);
            let source = heap(e, 60);
            let target = heap(e, 60);
            for i in 0..15 {
                e.mem.set_u32(source + 4 * i, 0x7f80_0001 + i);
                e.mem.set_u32(target + 4 * i, 0xbe00_0001 + i);
            }
            let count = c.word(0);
            let destination = if c.word(1) == 1 { source + 12 } else { target };
            vec![source, source + 12 * count, destination, 0, 0, 0]
        })
        .run()
        .assert_same();
}

#[test]
fn uninit_vectors() {
    Diff::new(
        entry!(0x00b1_7c20, branch_sort::uninit_vectors(u32, u32, u32, u32, u32, u32) -> u32),
    )
    .control_words(&ROUNDING_BY_THREAD)
    .family(&speedtree::SPEEDTREE)
    .family(&forms::FORMS)
    .family(&crt::CRT)
    .family(&leaf::LEAVES)
    .ignore_calls(FORMS_IN_PLACE)
    .max_calls(100_000)
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
    .setup(|e, c| {
        world(e);
        let source = heap(e, 120);
        let target = heap(e, 120);
        for i in 0..30 {
            e.mem.set_u32(source + 4 * i, 0x7f80_0001 + i);
            e.mem.set_u32(target + 4 * i, 0xbe00_0001 + i);
        }
        let count = c.word(0);
        let destination = if c.word(1) == 1 { source + 24 } else { target };
        vec![source, source + 24 * count, destination, 0, 0, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn uninit_vec3s_null_destination() {
    Diff::new(entry!(0x00b1_7b40, branch_sort::uninit_vec3s(u32, u32, u32, u32, u32, u32) -> u32))
        .control_words(&ROUNDING_BY_THREAD)
        .family(&speedtree::SPEEDTREE)
        .family(&forms::FORMS)
        .family(&crt::CRT)
        .family(&leaf::LEAVES)
        .ignore_calls(FORMS_IN_PLACE)
        .max_calls(100_000)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            let source = heap(e, 12);
            vec![source, source + 12 * c.word(0), 0, 0, 0, 0]
        })
        .run()
        .assert_same();
}

#[test]
fn uninit_vectors_null_destination() {
    Diff::new(
        entry!(0x00b1_7c20, branch_sort::uninit_vectors(u32, u32, u32, u32, u32, u32) -> u32),
    )
    .control_words(&ROUNDING_BY_THREAD)
    .family(&speedtree::SPEEDTREE)
    .family(&forms::FORMS)
    .family(&crt::CRT)
    .family(&leaf::LEAVES)
    .ignore_calls(FORMS_IN_PLACE)
    .max_calls(100_000)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        world(e);
        let source = heap(e, 24);
        vec![source, source + 24 * c.word(0), 0, 0, 0, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn fill_six_words() {
    Diff::new(entry!(
        0x00b1_6cd0,
        branch_sort::fill_six_words(u32, u32, u32, u32, u32, u32)
    ))
    .control_words(&ROUNDING_BY_THREAD)
    .family(&speedtree::SPEEDTREE)
    .family(&forms::FORMS)
    .family(&crt::CRT)
    .family(&leaf::LEAVES)
    .ignore_calls(FORMS_IN_PLACE)
    .max_calls(100_000)
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
    .setup(|e, c| {
        world(e);
        let value = heap(e, 24);
        for i in 0..6 {
            e.mem.set_u32(value + 4 * i, 0x7f80_0001 + i);
        }
        let target = if c.word(1) == 1 {
            heap(e, 72)
        } else {
            e.map(0, 0x1000);
            0
        };
        vec![target, c.word(0), value, 0, 0, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn sort_branches() {
    Diff::new(entry!(
        0x00b1_6b60,
        branch_sort::sort_branches(u32, u32, i32, u8)
    ))
    .control_words(&ROUNDING_BY_THREAD)
    .family(&speedtree::SPEEDTREE)
    .family(&forms::FORMS)
    .family(&crt::CRT)
    .family(&leaf::LEAVES)
    .ignore_calls(FORMS_IN_PLACE)
    .max_calls(100_000)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 7, 8, 31, 32, 33, 40, 41, 42, 63, 96]),
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[0, 1, 100]),
        Input::F32,
    ])
    .max_cases(320)
    .setup(|e, c| {
        world(e);
        let first = branch_array(e, c.word(0), c.word(1), c.f32(3).to_bits());
        vec![first, first + 4 * c.word(0), c.word(2), 0]
    })
    .run()
    .assert_same();
}

#[test]
fn make_heap() {
    Diff::new(entry!(0x00b1_74c0, branch_sort::make_heap(u32, u32, u8)))
        .control_words(&ROUNDING_BY_THREAD)
        .family(&speedtree::SPEEDTREE)
        .family(&forms::FORMS)
        .family(&crt::CRT)
        .family(&leaf::LEAVES)
        .ignore_calls(FORMS_IN_PLACE)
        .max_calls(100_000)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 7, 8, 31, 32, 33, 40, 41, 42, 63, 96]),
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Of(&[0, 1, 100]),
            Input::F32,
        ])
        .max_cases(320)
        .setup(|e, c| {
            world(e);
            let first = branch_array(e, c.word(0), c.word(1), c.f32(3).to_bits());
            vec![first, first + 4 * c.word(0), 0]
        })
        .run()
        .assert_same();
}

#[test]
fn insertion_sort() {
    Diff::new(entry!(
        0x00b1_7630,
        branch_sort::insertion_sort(u32, u32, u32, u32)
    ))
    .control_words(&ROUNDING_BY_THREAD)
    .family(&speedtree::SPEEDTREE)
    .family(&forms::FORMS)
    .family(&crt::CRT)
    .family(&leaf::LEAVES)
    .ignore_calls(FORMS_IN_PLACE)
    .max_calls(100_000)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 7, 8, 31, 32, 33, 40, 41, 42, 63, 96]),
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[0, 1, 100]),
        Input::F32,
    ])
    .max_cases(320)
    .setup(|e, c| {
        world(e);
        let first = branch_array(e, c.word(0), c.word(1), c.f32(3).to_bits());
        vec![first, first + 4 * c.word(0), 0, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn pop_heap() {
    Diff::new(entry!(0x00b1_7a60, branch_sort::pop_heap(u32, u32, u8)))
        .control_words(&ROUNDING_BY_THREAD)
        .family(&speedtree::SPEEDTREE)
        .family(&forms::FORMS)
        .family(&crt::CRT)
        .family(&leaf::LEAVES)
        .ignore_calls(FORMS_IN_PLACE)
        .max_calls(100_000)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 7, 8, 31, 32, 33, 40, 41, 42, 63, 96]),
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Of(&[0, 1, 100]),
            Input::F32,
        ])
        .max_cases(320)
        .setup(|e, c| {
            world(e);
            let first = branch_array(e, c.word(0), c.word(1), c.f32(3).to_bits());
            vec![first, first + 4 * c.word(0), 0]
        })
        .run()
        .assert_same();
}

#[test]
fn partition_branches() {
    Diff::new(entry!(0x00b1_6f70, branch_sort::partition_branches(Ptr, u32, u32, u8) -> Ptr))
        .control_words(&ROUNDING_BY_THREAD)
        .family(&speedtree::SPEEDTREE)
        .family(&forms::FORMS)
        .family(&crt::CRT)
        .family(&leaf::LEAVES)
        .ignore_calls(FORMS_IN_PLACE)
        .max_calls(100_000)
        .inputs(&[
            Input::Of(&[1, 2, 3, 8, 33, 42, 96]),
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::F32,
        ])
        .max_cases(256)
        .setup(|e, c| {
            world(e);
            let first = branch_array(e, c.word(0), c.word(1), c.f32(2).to_bits());
            let pair = heap(e, 8);
            vec![pair, first, first + 4 * c.word(0), 0]
        })
        .run()
        .assert_same();
}

#[test]
fn choose_pivot() {
    Diff::new(entry!(
        0x00b1_7530,
        branch_sort::choose_pivot(u32, u32, u32, u8)
    ))
    .control_words(&ROUNDING_BY_THREAD)
    .family(&speedtree::SPEEDTREE)
    .family(&forms::FORMS)
    .family(&crt::CRT)
    .family(&leaf::LEAVES)
    .ignore_calls(FORMS_IN_PLACE)
    .max_calls(100_000)
    .inputs(&[
        Input::Of(&[1, 2, 3, 40, 41, 42, 96]),
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::F32,
    ])
    .max_cases(256)
    .setup(|e, c| {
        world(e);
        let count = c.word(0);
        let first = branch_array(e, count, c.word(1), c.f32(2).to_bits());
        vec![first, first + 4 * (count / 2), first + 4 * (count - 1), 0]
    })
    .run()
    .assert_same();
}

#[test]
fn median_three() {
    Diff::new(entry!(
        0x00b1_7850,
        branch_sort::median_three(u32, u32, u32, u32)
    ))
    .control_words(&ROUNDING_BY_THREAD)
    .family(&speedtree::SPEEDTREE)
    .family(&forms::FORMS)
    .family(&crt::CRT)
    .family(&leaf::LEAVES)
    .ignore_calls(FORMS_IN_PLACE)
    .max_calls(100_000)
    .inputs(&[Input::F32, Input::F32, Input::F32, Input::Of(&[0, 1, 2])])
    .float_sweep(64)
    .max_cases(256)
    .setup(|e, c| {
        world(e);
        let first = branch_array(e, 3, 0, 0);
        for i in 0..3 {
            let item = e.mem.u32(first + 4 * i);
            e.mem.set_u32(item + 0x34, c.f32(i as usize).to_bits());
        }
        match c.word(3) {
            1 => vec![first, first, first + 8, 0],
            2 => vec![first, first + 4, first + 4, 0],
            _ => vec![first, first + 4, first + 8, 0],
        }
    })
    .run()
    .assert_same();
}

#[test]
fn adjust_heap() {
    Diff::new(entry!(
        0x00b1_7980,
        branch_sort::adjust_heap(u32, i32, i32, u32, u8)
    ))
    .control_words(&ROUNDING_BY_THREAD)
    .family(&speedtree::SPEEDTREE)
    .family(&forms::FORMS)
    .family(&crt::CRT)
    .family(&leaf::LEAVES)
    .ignore_calls(FORMS_IN_PLACE)
    .max_calls(100_000)
    .inputs(&[
        // A count of 6 first, so the listed holes are not all cut to 0 by a count of 1.
        Input::Of(&[6, 1, 2, 3, 7, 8]),
        Input::Of(&[0, 1, 2, 3]),
        Input::F32,
        // The hole: the root, or one further down (below the count).
        Input::Of(&[0, 1, 2, 5]),
    ])
    .setup(|e, c| {
        world(e);
        let count = c.word(0);
        let first = branch_array(e, count, c.word(1), 0x3f80_0001);
        let value = heap(e, 0x38);
        e.mem.set_u32(value + 0x34, c.f32(2).to_bits());
        let hole = c.word(3) % count;
        vec![first, hole, count, value, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn push_heap() {
    Diff::new(entry!(
        0x00b1_7d10,
        branch_sort::push_heap(u32, i32, i32, u32, u8)
    ))
    .control_words(&ROUNDING_BY_THREAD)
    .family(&speedtree::SPEEDTREE)
    .family(&forms::FORMS)
    .family(&crt::CRT)
    .family(&leaf::LEAVES)
    .ignore_calls(FORMS_IN_PLACE)
    .max_calls(100_000)
    .inputs(&[
        Input::Of(&[1, 2, 3, 6, 7, 8]),
        Input::Of(&[0, 1, 2, 3]),
        Input::F32,
    ])
    .setup(|e, c| {
        world(e);
        let count = c.word(0);
        let first = branch_array(e, count, c.word(1), 0x3f80_0001);
        let value = heap(e, 0x38);
        e.mem.set_u32(value + 0x34, c.f32(2).to_bits());
        vec![first, count - 1, 0, value, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn sort_guides() {
    Diff::new(entry!(
        0x00b2_3cd0,
        frond_vectors::sort_guides(u32, u32, i32, u8)
    ))
    .control_words(&ROUNDING_BY_THREAD)
    .family(&speedtree::SPEEDTREE)
    .family(&forms::FORMS)
    .family(&crt::CRT)
    .family(&leaf::LEAVES)
    .ignore_calls(FORMS_IN_PLACE)
    .max_calls(100_000)
    .inputs(&[
        Input::Of(&[0, 1, 2, 32, 33, 63]),
        Input::Of(&[0, 1, 100]),
        Input::Of(&[0, 1, 2, 3]),
    ])
    .setup(|e, c| {
        world(e);
        let count = c.word(0);
        let first = heap(e, count * 0x38);
        for i in 0..count {
            element(e, first + i * 0x38, Kind::Guide, i + 1);
            let key = match c.word(2) {
                0 => ((i * 37) % 101) as f32,
                1 => i as f32,
                2 => (count - i) as f32,
                _ => 1.0,
            };
            e.mem.set_f32(first + i * 0x38 + 0x2c, key);
        }
        vec![first, first + count * 0x38, c.word(1), 0]
    })
    .run()
    .assert_same();
}

#[test]
fn construct_word_vector() {
    Diff::new(entry!(0x00b1_7db0, branch_sort::construct_word_vector(Ptr) -> Ptr))
        .control_words(&ROUNDING_BY_THREAD)
        .family(&speedtree::SPEEDTREE)
        .family(&forms::FORMS)
        .family(&crt::CRT)
        .family(&leaf::LEAVES)
        .ignore_calls(FORMS_IN_PLACE)
        .max_calls(100_000)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            if c.word(0) == 0 {
                e.register(PROXY, |_, _| ret(0));
            }
            let at = heap(e, 0x18);
            for offset in [0x0c, 0x10, 0x14] {
                e.mem.set_u32(at + offset, 0x9876);
            }
            vec![at]
        })
        .run()
        .assert_same();
}

#[test]
fn buy_words() {
    Diff::new(entry!(0x00b1_7e90, branch_sort::buy_words(Ptr, u32) -> bool))
        .control_words(&ROUNDING_BY_THREAD)
        .family(&speedtree::SPEEDTREE)
        .family(&forms::FORMS)
        .family(&crt::CRT)
        .family(&leaf::LEAVES)
        .ignore_calls(FORMS_IN_PLACE)
        .max_calls(100_000)
        .inputs(&[Input::Of(&[0, 1, 3, 0x4000_0000])])
        .expect_stops(|c| c.word(0) > 0x3fff_ffff)
        .setup(|e, c| {
            world(e);
            let at = heap(e, 0x18);
            e.mem.write(at, &[0x6b; 0x18]);
            vec![at, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn tidy_words() {
    Diff::new(entry!(0x00b1_7f50, branch_sort::tidy_words(Ptr)))
        .control_words(&ROUNDING_BY_THREAD)
        .family(&speedtree::SPEEDTREE)
        .family(&forms::FORMS)
        .family(&crt::CRT)
        .family(&leaf::LEAVES)
        .ignore_calls(FORMS_IN_PLACE)
        .max_calls(100_000)
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, c| {
            world(e);
            let at = heap(e, 0x18);
            vector(e, at, Kind::Word, c.word(0), c.word(0));
            vec![at]
        })
        .run()
        .assert_same();
}

#[test]
fn branch_comparisons_rounding_by_thread() {
    for word in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x00b1_7850,
            branch_sort::median_three(u32, u32, u32, u32)
        ))
        .family(&speedtree::SPEEDTREE)
        .family(&forms::FORMS)
        .family(&crt::CRT)
        .family(&leaf::LEAVES)
        .ignore_calls(FORMS_IN_PLACE)
        .max_calls(100_000)
        .control_words(&[word])
        .inputs(&[Input::F32, Input::F32, Input::F32])
        .float_sweep(64)
        .max_cases(128)
        .setup(|e, c| {
            world(e);
            let first = branch_array(e, 3, 0, 0);
            for i in 0..3 {
                let item = e.mem.u32(first + 4 * i);
                e.mem.set_u32(item + 0x34, c.f32(i as usize).to_bits());
            }
            vec![first, first + 4, first + 8, 0]
        })
        .run()
        .assert_same();
    }
}

/// The largest request is observed at operator new without allocating gigabytes of guest memory.
fn allocation_boundary(diff: Diff, size: u32) {
    diff.control_words(&ROUNDING_BY_THREAD)
        .family(&speedtree::SPEEDTREE)
        .family(&forms::FORMS)
        .family(&crt::CRT)
        .family(&leaf::LEAVES)
        .ignore_calls(FORMS_IN_PLACE)
        .max_calls(100_000)
        .inputs(&[Input::Flag])
        .expect_stops(|c| c.word(0) == 1)
        .setup(move |e, c| {
            world(e);
            e.register(0x00aa_3e40, |_, _| ret(0));
            vec![u32::MAX / size + c.word(0), 0]
        })
        .run()
        .assert_same();
}

#[test]
fn allocation_boundaries() {
    allocation_boundary(
        Diff::new(entry!(0x00b2_3980, frond_vectors::allocate_vertices(u32, u32) -> u32)),
        56,
    );
    allocation_boundary(
        Diff::new(entry!(0x00b2_3aa0, frond_vectors::allocate_vectors(u32, u32) -> u32)),
        24,
    );
    allocation_boundary(
        Diff::new(entry!(0x00b2_3b50, frond_vectors::allocate_textures(u32, u32) -> u32)),
        44,
    );
    allocation_boundary(
        Diff::new(entry!(0x00b2_3bb0, frond_vectors::allocate_vec3s(u32, u32) -> u32)),
        12,
    );
    allocation_boundary(
        Diff::new(entry!(0x00b1_6b00, branch_sort::allocate_words(u32, u32) -> u32)),
        4,
    );
}

fn reversed_word_range(diff: Diff) {
    diff.control_words(&ROUNDING_BY_THREAD)
        .family(&speedtree::SPEEDTREE)
        .family(&forms::FORMS)
        .family(&crt::CRT)
        .family(&leaf::LEAVES)
        .ignore_calls(FORMS_IN_PLACE)
        .max_calls(100_000)
        .setup(|e, _| {
            world(e);
            let source = heap(e, 16);
            let target = heap(e, 16);
            vec![source + 12, source, target]
        })
        .run()
        .assert_same();
}

#[test]
fn reversed_word_ranges_skip_the_move() {
    reversed_word_range(Diff::new(
        entry!(0x00b1_6a60, branch_sort::copy_words_backward(u32, u32, u32) -> u32),
    ));
    reversed_word_range(Diff::new(
        entry!(0x00b1_7ac0, branch_sort::move_words_backward(u32, u32, u32) -> u32),
    ));
}
