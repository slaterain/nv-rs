//! Differential tests of the SpeedTree frond engine's native functions
//! (`engine_typed::speedtree::frondengine`) against their translations in
//! `crates/engine-speedtree/src/units/speedtree/frondengine.rs`.
//!
//! The family runs on main and loader threads, so every comparison runs under both control
//! words. The world maps the constants the engine reads and stands in for what lies outside
//! the family: the allocators, the string code, the `std::vector` instantiations of other
//! units, and the CRT maths. Family members (the geometry adders, the `CVec3` maths, the random
//! generator, the spline evaluator) run their translations and native versions against each
//! other as the harness intends.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::leaf;
use engine_typed::speedtree::frondengine;
use engine_typed::speedtree::SPEEDTREE;

// ---- The world ----

const LOG: u32 = 0x0300_0000;
const LOG_SIZE: u32 = 0x2000;
const INVALID_COUNT: u32 = LOG + 0x1ff0;

const OPERATOR_NEW: u32 = 0x0040_1000;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const INVALID_PARAMETER: u32 = 0x00ec_7c56;
const STRING_TIDY: u32 = 0x0044_a730;
const STRING_FROM_CHARS: u32 = 0x0044_a4c0;
const STRING_ASSIGN: u32 = 0x0044_a580;
const STRING_COPY: u32 = 0x0044_a500;
const VSPLINE_PRINTF: u32 = 0x00ec_6cc4;
const ATAN2: u32 = 0x00ec_9760;
const COS: u32 = 0x00ec_9f30;
const SIN: u32 = 0x00ec_a060;
const FTOL: u32 = 0x00ec_62c0;

const ALLOCATE_PROXY: u32 = 0x0044_d670;
const GUIDE_VECTOR_RESERVE: u32 = 0x00b1_eb00;
const VERTEX_VECTOR_TIDY: u32 = 0x00b1_e970;
const GUIDE_VECTOR_TIDY: u32 = 0x00b1_ec70;
const GUIDE_MOVE_DOWN: u32 = 0x00b2_3760;
const GUIDE_MOVE_UP: u32 = 0x00b2_38e0;
const GUIDE_DESTROY_RANGE: u32 = 0x00b1_ebc0;
const GUIDE_LOD_DESTROY_RANGE: u32 = 0x00b2_0c30;
const GUIDE_ALLOCATE: u32 = 0x00b2_3980;
const TEXTURE_MOVE_DOWN: u32 = 0x00b2_3830;
const ITERATORS_DIFFER: u32 = 0x00b1_6830;
const ITERATOR_ADVANCE: u32 = 0x00b2_3460;
const GUIDE_SORT: u32 = 0x00b2_3cd0;

const CVEC3_VECTOR_CONSTRUCT: u32 = 0x00b1_e3e0;
const CVEC3_VECTOR_PUSH: u32 = 0x00b1_e4c0;
const CVEC3_VECTOR_TIDY: u32 = 0x00b1_fca0;
const FLOAT_VECTOR_CONSTRUCT: u32 = 0x0044_9fd0;
const FLOAT_VECTOR_PUSH: u32 = 0x0065_78e0;
const FLOAT_VECTOR_AT: u32 = 0x0065_78b0;
const FLOAT_VECTOR_TIDY: u32 = 0x0065_f240;
const FLOAT_VECTOR_RELEASE: u32 = 0x0065_d6e0;
const VECTOR_VECTOR_CONSTRUCT: u32 = 0x00b3_1270;
const FLOAT_VECTOR_VECTOR_TIDY: u32 = 0x00b1_fe80;

const VECTOR_CLEAR: u32 = 0x00b1_e750;
const VECTOR_ASSIGN_RANGE: u32 = 0x00b2_36a0;
const VECTOR_CONSTRUCT_RANGE: u32 = 0x00b2_5a90;
const VECTOR_RESERVE: u32 = 0x00b1_f590;
const FLOAT_VECTOR_CLEAR: u32 = 0x0044_a0a0;
const FLOAT_COPY_RANGE: u32 = 0x0044_d600;
const FLOAT_CONSTRUCT_RANGE: u32 = 0x0060_c320;
const FLOAT_RESERVE: u32 = 0x0044_a240;
const GUIDE_COPY_CONSTRUCT: u32 = 0x00b1_ff50;
const VERTEX_INSERT_N: u32 = 0x00b2_0360;
const LOD_INSERT_N: u32 = 0x00b2_0ce0;
const TEXTURE_INSERT_N: u32 = 0x00b2_1560;
const FLOAT_VECTOR_VECTOR_CONSTRUCT: u32 = 0x00b2_4580;
const TEXTURE_CONSTRUCT_N: u32 = 0x00b2_43a0;
const LOD_VECTOR_CONSTRUCT_N: u32 = 0x00b2_4290;
const FLOAT_VECTOR_INSERT_N: u32 = 0x00b1_fd50;
const VEC3_DISTANCE: u32 = 0x00b0_4d40;
const ALLOCATE_TEXTURES: u32 = 0x00b2_3b50;
const GEOMETRY_CONSTRUCT: u32 = 0x00b2_e810;

const RANDOM_STATE: u32 = 0x011f_9120;
const RANDOM_TABLE: u32 = 0x011f_8f20;
const RAW_SCALE: u32 = 0x0102_29b8;
const TABLE_SIZE: u32 = 0x0102_e430;
const SEEDED: u32 = 0x011f_8eb8;
const GET_LAST_ERROR: u32 = 0x00fd_f094;
const SQRT: u32 = 0x00ec_6054;

const PAGES: &[u32] = &[
    0x0101_1000,
    0x0101_2000,
    0x0101_6000,
    0x0101_7000,
    0x0101_8000,
    0x0101_a000,
    0x0101_e000,
    0x0102_2000,
    0x0102_e000,
    0x0104_e000,
    0x010a_4000,
    0x0106_3000,
    0x010a_5000,
    0x011c_1000,
    0x011f_8000,
    0x011f_9000,
];

trait FrondFixture {
    fn frond_fixture(self) -> Diff;
}

impl FrondFixture for Diff {
    fn frond_fixture(self) -> Diff {
        self.family_with_doubles(&SPEEDTREE)
            .family_with_doubles(&engine_typed::forms::FORMS)
            .family_with_doubles(&engine_typed::scene::SCENE)
            .family_with_doubles(&engine_typed::crt::CRT)
            .family(&leaf::LEAVES)
            // As in the frond tests, Forms implements the string and vector
            // helpers in place. The comparison still checks all writes.
            .ignore_calls(&[
                0x0044_abf0,
                0x0044_a970,
                0x0044_a9d0,
                0x0044_a880,
                0x0044_a8c0,
                0x0044_ab90,
                0x0044_a7b0,
                0x0044_a7d0,
            ])
    }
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

fn f(bits: u32) -> f32 {
    f32::from_bits(bits)
}

fn dbl(a: &[u32], at: usize) -> f64 {
    f64::from_bits(u64::from(a[at]) | (u64::from(a[at + 1]) << 32))
}

fn words(e: &mut Engine, at: u32, w: &[u32]) {
    for (i, v) in (0u32..).zip(w) {
        e.mem.set_u32(at + 4 * i, *v);
    }
}

fn block(e: &mut Engine, size: u32, w: &[u32]) -> u32 {
    let a = e.mem.alloc(size.max(4 * w.len() as u32).max(4));
    words(e, a, w);
    a
}

fn heap(e: &mut Engine, size: u32, w: &[u32]) -> u32 {
    let a = e.call(OPERATOR_NEW, &args![size.max(4)]).u32();
    for offset in (0..size).step_by(4) {
        e.mem.set_u32(a + offset, 0);
    }
    words(e, a, w);
    a
}

/// A `std::vector` at `at` with a real proxy, `elements.len()` elements of `size` bytes, and room
/// for `capacity` (none when zero).
fn vector(e: &mut Engine, at: u32, size: u32, elements: &[&[u32]], capacity: u32) -> u32 {
    let proxy = e.mem.alloc(4);
    e.mem.set_u32(proxy, at);
    e.mem.set_u32(at, proxy);
    let count = elements.len() as u32;
    let capacity = capacity.max(count);
    let data = if capacity == 0 {
        0
    } else {
        heap(e, size * capacity, &[])
    };
    for (i, element) in (0u32..).zip(elements) {
        words(e, data + size * i, element);
    }
    e.mem.set_u32(at + 0x0c, data);
    e.mem.set_u32(at + 0x10, data + size * count);
    e.mem.set_u32(at + 0x14, data + size * capacity);
    data
}

fn bits(case: &Case, i: usize) -> u32 {
    case.f32(i).to_bits()
}

fn floats(case: &Case, from: usize, n: usize) -> Vec<u32> {
    (from..from + n).map(|i| bits(case, i)).collect()
}

fn inputs(parts: &[&[Input]]) -> Vec<Input> {
    parts.iter().flat_map(|p| p.iter().copied()).collect()
}

/// The `float` vector helpers: a growable vector whose header is the exe's 0x18-byte form.
fn construct_with_room(e: &mut Engine, a: &[u32], size: u32, capacity: u32) -> Ret {
    let this = a[0];
    let proxy = e.mem.alloc(4);
    e.mem.set_u32(proxy, this);
    e.mem.set_u32(this, proxy);
    let data = e.mem.alloc(size * capacity);
    e.mem.set_u32(this + 0x0c, data);
    e.mem.set_u32(this + 0x10, data);
    e.mem.set_u32(this + 0x14, data + size * capacity);
    ret(this)
}

fn float_vector_construct(e: &mut Engine, a: &[u32]) -> Ret {
    construct_with_room(e, a, 4, 64)
}

fn grow(e: &mut Engine, this: u32, size: u32) {
    let first = e.mem.u32(this + 0x0c);
    let last = e.mem.u32(this + 0x10);
    let end = e.mem.u32(this + 0x14);
    if last != end {
        return;
    }
    let count = if first == 0 { 0 } else { (last - first) / size };
    let capacity = if end == 0 { 0 } else { (end - first) / size };
    let new_capacity = capacity * 2 + 4;
    let storage = e.mem.alloc(new_capacity * size);
    if count != 0 {
        for i in 0..count * size {
            let word = e.mem.u32(first + i);
            e.mem.set_u32(storage + i, word);
        }
        e.mem.free(first);
    }
    e.mem.set_u32(this + 0x0c, storage);
    e.mem.set_u32(this + 0x10, storage + count * size);
    e.mem.set_u32(this + 0x14, storage + new_capacity * size);
}

fn float_vector_push(e: &mut Engine, a: &[u32]) -> Ret {
    let (this, value) = (a[0], a[1]);
    grow(e, this, 4);
    let last = e.mem.u32(this + 0x10);
    e.mem.set_u32(last, e.mem.u32(value));
    e.mem.set_u32(this + 0x10, last + 4);
    Ret::default()
}

fn float_vector_index(e: &mut Engine, a: &[u32]) -> Ret {
    let (this, index) = (a[0], a[1]);
    let first = e.mem.u32(this + 0x0c);
    let last = e.mem.u32(this + 0x10);
    if index * 4 >= last.wrapping_sub(first) {
        e.call(INVALID_PARAMETER, &args![]);
    }
    ret(first + index * 4)
}

fn float_vector_tidy(e: &mut Engine, a: &[u32]) -> Ret {
    let this = a[0];
    let first = e.mem.u32(this + 0x0c);
    if first != 0 {
        e.mem.free(first);
    }
    e.mem.set_u32(this + 0x0c, 0);
    e.mem.set_u32(this + 0x10, 0);
    e.mem.set_u32(this + 0x14, 0);
    Ret::default()
}

fn float_vector_release(e: &mut Engine, a: &[u32]) -> Ret {
    let proxy = e.mem.u32(a[0]);
    if proxy != 0 {
        e.mem.free(proxy);
    }
    e.mem.set_u32(a[0], 0);
    Ret::default()
}

fn cvec3_vector_construct(e: &mut Engine, a: &[u32]) -> Ret {
    construct_with_room(e, a, 12, 64)
}

fn cvec3_vector_push(e: &mut Engine, a: &[u32]) -> Ret {
    let (this, value) = (a[0], a[1]);
    grow(e, this, 12);
    let last = e.mem.u32(this + 0x10);
    for i in 0..3 {
        let word = e.mem.u32(value + 4 * i);
        e.mem.set_u32(last + 4 * i, word);
    }
    e.mem.set_u32(this + 0x10, last + 12);
    Ret::default()
}

fn cvec3_vector_tidy(e: &mut Engine, a: &[u32]) -> Ret {
    float_vector_tidy(e, a)
}

fn vector_vector_construct(e: &mut Engine, a: &[u32]) -> Ret {
    construct_with_room(e, a, 0x18, 64)
}

fn float_vector_vector_push(e: &mut Engine, a: &[u32]) -> Ret {
    let (this, value) = (a[0], a[1]);
    grow(e, this, 0x18);
    let last = e.mem.u32(this + 0x10);
    for i in 0..6 {
        let word = e.mem.u32(value + 4 * i);
        e.mem.set_u32(last + 4 * i, word);
    }
    e.mem.set_u32(this + 0x10, last + 0x18);
    Ret::default()
}

fn float_vector_vector_tidy(_e: &mut Engine, _a: &[u32]) -> Ret {
    Ret::default()
}

fn guide_move_down(e: &mut Engine, a: &[u32]) -> Ret {
    let (first, last, dest) = (a[0], a[1], a[2]);
    let mut source = first;
    let mut target = dest;
    while source != last {
        for i in 0..14 {
            let word = e.mem.u32(source + 4 * i);
            e.mem.set_u32(target + 4 * i, word);
        }
        source += 0x38;
        target += 0x38;
    }
    ret(target)
}

fn guide_move_up(e: &mut Engine, a: &[u32]) -> Ret {
    let (first, last, dest_end) = (a[0], a[1], a[2]);
    let mut source = last;
    let mut target = dest_end;
    while first != source {
        source -= 0x38;
        target -= 0x38;
        for i in 0..14 {
            let word = e.mem.u32(source + 4 * i);
            e.mem.set_u32(target + 4 * i, word);
        }
    }
    Ret::default()
}

fn guide_destroy_range(_e: &mut Engine, _a: &[u32]) -> Ret {
    Ret::default()
}

fn guide_lod_destroy_range(_e: &mut Engine, _a: &[u32]) -> Ret {
    Ret::default()
}

fn guide_allocate(e: &mut Engine, a: &[u32]) -> Ret {
    ret(e.mem.alloc(a[0].clamp(1, 0x1000) * 0x38))
}

fn guide_relocate_copy(e: &mut Engine, a: &[u32]) -> Ret {
    let (first, last, dest) = (a[0], a[1], a[2]);
    let mut source = first;
    let mut target = dest;
    while source != last {
        for i in 0..14 {
            let word = e.mem.u32(source + 4 * i);
            e.mem.set_u32(target + 4 * i, word);
        }
        source += 0x38;
        target += 0x38;
    }
    ret(target)
}

fn texture_move_down(e: &mut Engine, a: &[u32]) -> Ret {
    let (first, last, dest) = (a[0], a[1], a[2]);
    let mut source = first;
    let mut target = dest;
    while source != last {
        for i in 0..11 {
            let word = e.mem.u32(source + 4 * i);
            e.mem.set_u32(target + 4 * i, word);
        }
        source += 0x2c;
        target += 0x2c;
    }
    ret(target)
}

fn iterators_differ(e: &mut Engine, a: &[u32]) -> Ret {
    let differ = e.mem.u32(a[0]) != e.mem.u32(a[1]) || e.mem.u32(a[0] + 4) != e.mem.u32(a[1] + 4);
    ret(u32::from(differ))
}

fn iterator_advance(e: &mut Engine, a: &[u32]) -> Ret {
    let pos = e.mem.u32(a[0] + 4).wrapping_add(a[1].wrapping_mul(0x38));
    e.mem.set_u32(a[0] + 4, pos);
    ret(a[0])
}

fn guide_sort(_e: &mut Engine, _a: &[u32]) -> Ret {
    Ret::default()
}

fn vec3_distance(e: &mut Engine, a: &[u32]) -> Ret {
    let (p, q) = (a[0], a[1]);
    let mut sum = 0.0f64;
    for i in 0..3 {
        let d = f64::from(f(e.mem.u32(p + 4 * i))) - f64::from(f(e.mem.u32(q + 4 * i)));
        sum += d * d;
    }
    ret_f(sum.sqrt())
}

fn cos_double(_: &mut Engine, a: &[u32]) -> Ret {
    ret_f(dbl(a, 0).cos())
}

fn sin_double(_: &mut Engine, a: &[u32]) -> Ret {
    ret_f(dbl(a, 0).sin())
}

fn atan2_double(_: &mut Engine, a: &[u32]) -> Ret {
    ret_f(dbl(a, 0).atan2(dbl(a, 2)))
}

fn ftol_double(_: &mut Engine, a: &[u32]) -> Ret {
    ret(f64::trunc(dbl(a, 0)) as i32 as u32)
}

fn vsprintf_stub(e: &mut Engine, a: &[u32]) -> Ret {
    let buffer = a[0];
    e.mem.write(buffer, b"text\0");
    ret(4)
}

fn invalid_parameter(e: &mut Engine, _: &[u32]) -> Ret {
    let n = e.mem.u32(INVALID_COUNT);
    e.mem.set_u32(INVALID_COUNT, n + 1);
    ret(0)
}

fn string_from_chars(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.set_u32(a[0], a[1]);
    ret(a[0])
}

fn string_assign(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.set_u32(a[0], a[1]);
    ret(a[0])
}

fn string_copy(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.set_u32(a[0], a[1]);
    ret(a[0])
}

fn allocate_proxy(e: &mut Engine, a: &[u32]) -> Ret {
    ret(e.mem.alloc(4 * a[0].clamp(1, 0x100)))
}

fn guide_vector_reserve(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.set_u32(a[0] + 0x0c, 0);
    e.mem.set_u32(a[0] + 0x10, 0);
    e.mem.set_u32(a[0] + 0x14, 0);
    ret(0)
}

/// The exe's constants, the shared random generator and the stand-ins.
fn init_world(e: &mut Engine) {
    e.map(LOG, LOG_SIZE);
    for page in PAGES {
        e.map(*page, 0x1000);
    }
    for (at, value) in [
        (0x0101_2070, 1.0f64),
        (0x0101_2060, 0.0),
        (0x0101_1588, 0.5),
        (0x0101_a6b0, -1.0),
        (0x0104_ed58, 180.0),
    ] {
        e.mem.set_u64(at, value.to_bits());
    }
    e.mem.set_u64(0x010a_4d90, 0x404c_a5dc_2000_0000);
    e.mem.set_u32(0x0101_6248, 0x3f00_0000); // 0.5
    e.mem.set_u32(0x010a_54ec, 0x38d1_b717); // a small minimum normal length
    e.mem.set_u32(0x010a_54e8, 0x3f80_0000); // texture scale 1.0
    e.mem.set_u32(0x011f_8c9c, 0x0000_0000); // profile angle offset
    e.mem.set_u32(0x0101_7130, 0x47c3_5000); // 100000.0
    e.mem.set_u32(0x0101_81bc, 0x3f00_0000); // large retention 0.5
    e.mem.set_u32(0x0101_73f0, 0xffff_ffff); // string npos
    e.mem.set_u64(0x0101_e568, 255.0f64.to_bits()); // colour scale
    e.mem.write(0x0106_3e18, b"SpeedTree error text\0");
    // The shared random generator: a valid Park-Miller state, a 128-entry table.
    e.mem.set_u8(SEEDED, 1);
    e.mem.set_u64(RANDOM_STATE, 12345.0f64.to_bits());
    e.mem.set_u64(RAW_SCALE, 4.656_613e-10f64.to_bits());
    e.mem.set_u64(TABLE_SIZE, 128.0f64.to_bits());
    for i in 0..128u32 {
        e.mem.set_u32(
            RANDOM_TABLE + 4 * i,
            (0.25 + f64::from(i) * 0.001) as f32 as u32,
        );
        e.mem.set_f32(RANDOM_TABLE + 4 * i, 0.25 + i as f32 * 0.001);
    }
    for (addr, double) in [
        (OPERATOR_NEW, operator_new as fn(&mut Engine, &[u32]) -> Ret),
        (OPERATOR_DELETE, operator_delete),
        (INVALID_PARAMETER, invalid_parameter),
        (STRING_TIDY, string_tidy),
        (STRING_FROM_CHARS, string_from_chars),
        (STRING_ASSIGN, string_assign),
        (STRING_COPY, string_copy),
        (VSPLINE_PRINTF, vsprintf_stub),
        (ATAN2, atan2_double),
        (COS, cos_double),
        (SIN, sin_double),
        (FTOL, ftol_double),
        (ALLOCATE_PROXY, allocate_proxy),
        (GUIDE_MOVE_DOWN, guide_move_down),
        (GUIDE_MOVE_UP, guide_move_up),
        (GUIDE_LOD_DESTROY_RANGE, guide_lod_destroy_range),
        (GUIDE_ALLOCATE, guide_allocate),
        (TEXTURE_MOVE_DOWN, texture_move_down),
        (ITERATOR_ADVANCE, iterator_advance),
        (GUIDE_SORT, guide_sort),
        (CVEC3_VECTOR_TIDY, cvec3_vector_tidy),
        (FLOAT_VECTOR_CONSTRUCT, float_vector_construct),
        (FLOAT_VECTOR_PUSH, float_vector_push),
        (FLOAT_VECTOR_AT, float_vector_index),
        (FLOAT_VECTOR_TIDY, float_vector_tidy),
        (FLOAT_VECTOR_RELEASE, float_vector_release),
        (VECTOR_VECTOR_CONSTRUCT, vector_vector_construct),
        (FLOAT_VECTOR_VECTOR_TIDY, float_vector_vector_tidy),
        (VEC3_DISTANCE, vec3_distance),
        (ALLOCATE_TEXTURES, allocate_textures),
        (VECTOR_ASSIGN_RANGE, vector_assign_range),
        (FLOAT_VECTOR_CLEAR, float_vector_clear),
        (FLOAT_COPY_RANGE, float_copy_range),
        (FLOAT_CONSTRUCT_RANGE, float_construct_range),
        (FLOAT_RESERVE, float_reserve),
        (GUIDE_COPY_CONSTRUCT, guide_copy_construct),
        (GET_LAST_ERROR, last_error),
        (SQRT, sqrt_double),
        (VERTEX_INSERT_N, insert_n_noop),
        (LOD_INSERT_N, insert_n_noop),
        (TEXTURE_INSERT_N, insert_n_noop),
        (FLOAT_VECTOR_INSERT_N, insert_n_noop),
    ] {
        e.register(addr, double);
    }
}

fn operator_new(e: &mut Engine, a: &[u32]) -> Ret {
    ret(e.mem.alloc(a[0].clamp(1, 0x8000)))
}

fn operator_delete(e: &mut Engine, a: &[u32]) -> Ret {
    // The fixture hands some vectors proxies that are not live blocks; the natives now free
    // what the old doubles left to them.
    if a[0] != 0 && e.mem.block_size(a[0]).is_some() {
        e.mem.free(a[0]);
    }
    Ret::default()
}

fn string_tidy(_e: &mut Engine, _a: &[u32]) -> Ret {
    Ret::default()
}

fn vector_tidy_noop(_e: &mut Engine, _a: &[u32]) -> Ret {
    Ret::default()
}

fn guide_vector_tidy(e: &mut Engine, a: &[u32]) -> Ret {
    let this = a[0];
    let storage = e.mem.u32(this + 0x0c);
    if storage != 0 {
        e.mem.free(storage);
    }
    e.mem.set_u32(this + 0x0c, 0);
    e.mem.set_u32(this + 0x10, 0);
    e.mem.set_u32(this + 0x14, 0);
    Ret::default()
}

fn allocate_textures(e: &mut Engine, a: &[u32]) -> Ret {
    ret(e.mem.alloc(a[0].clamp(1, 0x1000) * 0x2c))
}

fn vector_clear(e: &mut Engine, a: &[u32]) -> Ret {
    let this = a[0];
    let first = e.mem.u32(this + 0x0c);
    if first != 0 {
        e.mem.free(first);
    }
    e.mem.set_u32(this + 0x0c, 0);
    e.mem.set_u32(this + 0x10, 0);
    e.mem.set_u32(this + 0x14, 0);
    Ret::default()
}

fn vector_assign_range(e: &mut Engine, a: &[u32]) -> Ret {
    let (first, middle, target) = (a[0], a[1], a[2]);
    let mut source = first;
    let mut to = target;
    while source != middle {
        let word = e.mem.u32(source);
        e.mem.set_u32(to, word);
        source += 4;
        to += 4;
    }
    ret(to)
}

fn vector_construct_range(e: &mut Engine, a: &[u32]) -> Ret {
    let (first, last, target) = (a[0], a[1], a[2]);
    let mut source = first;
    let mut to = target;
    while source != last {
        let word = e.mem.u32(source);
        e.mem.set_u32(to, word);
        source += 4;
        to += 4;
    }
    ret(to)
}

fn vector_reserve(e: &mut Engine, a: &[u32]) -> Ret {
    let (this, count) = (a[0], a[1]);
    if count == 0 {
        return ret(0);
    }
    // `_Buy` leaves the vector empty with fresh storage of `count` elements.
    let storage = e.mem.alloc(count * 0x18);
    e.mem.set_u32(this + 0x0c, storage);
    e.mem.set_u32(this + 0x10, storage);
    e.mem.set_u32(this + 0x14, storage + count * 0x18);
    ret(1)
}

fn float_vector_clear(e: &mut Engine, a: &[u32]) -> Ret {
    vector_clear(e, a)
}

fn float_copy_range(e: &mut Engine, a: &[u32]) -> Ret {
    vector_assign_range(e, a)
}

fn float_construct_range(e: &mut Engine, a: &[u32]) -> Ret {
    vector_construct_range(e, a)
}

fn float_reserve(e: &mut Engine, a: &[u32]) -> Ret {
    let (this, count) = (a[0], a[1]);
    if count == 0 {
        return ret(0);
    }
    let storage = e.mem.alloc(count * 4);
    e.mem.set_u32(this + 0x0c, storage);
    e.mem.set_u32(this + 0x10, storage);
    e.mem.set_u32(this + 0x14, storage + count * 4);
    ret(1)
}

fn sqrt_double(_e: &mut Engine, a: &[u32]) -> Ret {
    ret_f(dbl(a, 0).sqrt())
}

fn last_error(_e: &mut Engine, _a: &[u32]) -> Ret {
    Ret::default()
}

fn insert_n_noop(_e: &mut Engine, _a: &[u32]) -> Ret {
    Ret::default()
}

fn construct_six_words(e: &mut Engine, a: &[u32]) -> Ret {
    let (dest, count, value) = (a[0], a[1], a[2]);
    for n in 0..count {
        if dest == 0 {
            continue;
        }
        for i in 0..6 {
            let word = e.mem.u32(value + 4 * i);
            e.mem.set_u32(dest + n * 0x18 + 4 * i, word);
        }
    }
    ret(dest + count * 0x18)
}

fn construct_eleven_words(e: &mut Engine, a: &[u32]) -> Ret {
    let (dest, count, value) = (a[0], a[1], a[2]);
    for n in 0..count {
        if dest == 0 {
            continue;
        }
        for i in 0..11 {
            let word = e.mem.u32(value + 4 * i);
            e.mem.set_u32(dest + n * 0x2c + 4 * i, word);
        }
    }
    ret(dest + count * 0x2c)
}

fn guide_copy_construct(e: &mut Engine, a: &[u32]) -> Ret {
    let (dest, value) = (a[0], a[1]);
    for i in 0..14 {
        let word = e.mem.u32(value + 4 * i);
        e.mem.set_u32(dest + 4 * i, word);
    }
    ret(dest)
}

// ---- CFrondEngine field access and the CVec3/CRotTransform helpers ----

#[test]
fn frondengine_level_and_enabled() {
    Diff::new(entry!(0x00b1_8300, frondengine::level(Ptr) -> u32))
        .frond_fixture()
        .inputs(&[Input::Of(&[0, 1, 0xffff_ffff])])
        .setup(|e, c| {
            init_world(e);
            let this = block(e, 0x84, &[]);
            e.mem.set_u32(this + 0x48, c.word(0));
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b1_8320, frondengine::enabled(Ptr) -> u8))
        .frond_fixture()
        .inputs(&[Input::Of(&[0, 1, 0xff])])
        .setup(|e, c| {
            init_world(e);
            let this = block(e, 0x84, &[]);
            e.mem.set_u8(this + 0x4c, c.word(0) as u8);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn frondengine_vec3_construct_and_store() {
    let args = inputs(&[&[Input::Flag], &[Input::F32, Input::F32, Input::F32]]);
    Diff::new(entry!(0x00b1_ada0, frondengine::construct_vec3(Ptr, f32, f32, f32) -> Ptr))
        .frond_fixture()
        .inputs(&args)
        .setup(|e, c| {
            init_world(e);
            vec![block(e, 12, &[]), bits(c, 1), bits(c, 2), bits(c, 3)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00b1_add0,
        frondengine::set_vec3(Ptr, f32, f32, f32)
    ))
    .frond_fixture()
    .inputs(&args)
    .setup(|e, c| {
        init_world(e);
        vec![
            block(e, 12, &[0x7777_7777; 3]),
            bits(c, 1),
            bits(c, 2),
            bits(c, 3),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn frondengine_rotate_about_x() {
    Diff::new(entry!(0x00b1_ae00, frondengine::rotate_x(Ptr, f32)))
        .frond_fixture()
        .inputs(&[Input::Flag, Input::F32])
        .float_sweep(16)
        .setup(|e, c| {
            init_world(e);
            let mut matrix = Vec::new();
            for k in 0..9u32 {
                matrix.push(bits(c, 1).wrapping_add(k));
            }
            let this = block(e, 0x24, &matrix);
            vec![this, bits(c, 1)]
        })
        .run()
        .assert_same();
}

#[test]
fn frondengine_texture_construct() {
    Diff::new(entry!(0x00b1_d100, frondengine::construct_texture(Ptr) -> Ptr))
        .frond_fixture()
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            init_world(e);
            vec![block(e, 0x2c, &[0x7777_7777; 11])]
        })
        .run()
        .assert_same();
}

#[test]
fn frondengine_guide_construct_and_destroy() {
    Diff::new(entry!(0x00b1_8970, frondengine::construct_guide(Ptr) -> Ptr))
        .frond_fixture()
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            init_world(e);
            vec![block(e, 0x38, &[0x7777_7777; 14])]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b1_89f0, frondengine::destroy_guide(Ptr)))
        .frond_fixture()
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            init_world(e);
            let this = block(e, 0x38, &[]);
            let proxy = e.mem.alloc(4);
            e.mem.set_u32(this, proxy);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn frondengine_vertex_construct() {
    Diff::new(entry!(0x00b1_8b20, frondengine::construct_vertex(Ptr) -> Ptr))
        .frond_fixture()
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            init_world(e);
            vec![block(e, 0x38, &[0x7777_7777; 14])]
        })
        .run()
        .assert_same();
}

/// A 0x18-byte element `tag` for the vector tests.
fn words_of(tag: u32) -> [u32; 6] {
    [tag, tag + 1, tag + 2, tag + 3, tag + 4, tag + 5]
}

/// A 0x38-byte guide of `tag` (14 words).
fn guide_of(tag: u32) -> [u32; 14] {
    let mut w = [0u32; 14];
    for (i, slot) in w.iter_mut().enumerate() {
        *slot = tag.wrapping_mul(16).wrapping_add(i as u32);
    }
    w
}

#[test]
fn frondengine_spline_assign() {
    Diff::new(entry!(0x00b1_c7a0, frondengine::assign_spline(Ptr, Ptr) -> Ptr))
        .frond_fixture()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            init_world(e);
            let target = block(e, 0x84, &[0x1111_1111; 33]);
            let source = block(e, 0x84, &[0x2222_2222; 33]);
            // The four CVec vectors and the float vector of each block.
            let cvec_offsets = [0x0c, 0x24, 0x54, 0x6c];
            let build = |e: &mut Engine, at: u32, base: u32, count: usize, capacity: u32| {
                for (n, offset) in cvec_offsets.iter().enumerate() {
                    let data: Vec<[u32; 6]> = (0..count)
                        .map(|i| words_of(base + 0x100 * n as u32 + i as u32))
                        .collect();
                    let refs: Vec<&[u32]> = data.iter().map(|v| v.as_slice()).collect();
                    vector(e, at + offset, 0x18, &refs, capacity);
                }
                let data: Vec<[u32; 1]> = (0..count).map(|i| [base + 0x900 + i as u32]).collect();
                let refs: Vec<&[u32]> = data.iter().map(|v| v.as_slice()).collect();
                vector(e, at + 0x3c, 4, &refs, capacity);
            };
            match c.word(0) {
                // Both empty: the clear path.
                0 => build(e, target, 0x10, 0, 0),
                // Source shorter than target: copy and destroy the surplus.
                1 => {
                    build(e, target, 0x10, 3, 4);
                    build(e, source, 0x20, 2, 2);
                }
                // Source fits the target's capacity: assign and construct the rest.
                2 => {
                    build(e, target, 0x10, 1, 4);
                    build(e, source, 0x20, 3, 3);
                }
                // Source longer than the capacity: growth.
                _ => {
                    build(e, target, 0x10, 1, 1);
                    build(e, source, 0x20, 3, 3);
                }
            }
            vec![target, source]
        })
        .run()
        .assert_same();
}

#[test]
fn frondengine_iterator_construct() {
    Diff::new(entry!(0x00b4_2980, frondengine::construct_guide_iterator(Ptr, u32, Ptr) -> Ptr))
        .frond_fixture()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            init_world(e);
            let owner = e.mem.alloc(0x18);
            let data: Vec<[u32; 14]> = (0..3).map(|i| guide_of(i + 1)).collect();
            let refs: Vec<&[u32]> = data.iter().map(|v| v.as_slice()).collect();
            let first = vector(e, owner, 0x38, &refs, 3);
            let position = match c.word(0) {
                0 => first,
                1 => first + 0x38,
                2 => first + 0x38 * 3,
                _ => first + 0x38 * 4,
            };
            vec![e.mem.alloc(8), position, owner]
        })
        .run()
        .assert_same();
}

#[test]
fn frondengine_iterator_difference() {
    Diff::new(entry!(0x00b1_ff00, frondengine::guide_iterator_distance(Ptr, Ptr) -> i32))
        .frond_fixture()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            init_world(e);
            let a = e.mem.alloc(8);
            let b = e.mem.alloc(8);
            let (pa, pb, ia, ib) = match c.word(0) {
                0 => (0x1000, 0x1000, 0x2000, 0x2000),
                1 => (0x1000, 0x1000, 0x2000, 0x2000 + 0x38 * 2),
                2 => (0x1000, 0x1004, 0x2000, 0x2000),
                _ => (0, 0, 0x2000, 0x2000),
            };
            e.mem.set_u32(a, pa);
            e.mem.set_u32(a + 4, ia);
            e.mem.set_u32(b, pb);
            e.mem.set_u32(b + 4, ib);
            vec![a, b]
        })
        .run()
        .assert_same();
}

#[test]
fn frondengine_copy_vec_elements() {
    Diff::new(
        entry!(0x00b2_3e80, frondengine::copy_point_range(u32, u32, u32, u32, u32, u32) -> u32),
    )
    .frond_fixture()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        init_world(e);
        let source = block(e, 0x60, &[0x3333_3333; 0x18]);
        let destination = block(e, 0x60, &[0x4444_4444; 0x18]);
        let count = c.word(0);
        vec![source, source + 0x18 * count, destination, 0, 0, 0]
    })
    .run()
    .assert_same();
}

// ---- std::vector code of the frond engine's element types ----

fn cvec_vector_at(e: &mut Engine, at: u32, tag: u32, count: usize, capacity: u32) {
    let data: Vec<[u32; 6]> = (0..count).map(|i| words_of(tag + i as u32)).collect();
    let refs: Vec<&[u32]> = data.iter().map(|v| v.as_slice()).collect();
    vector(e, at, 0x18, &refs, capacity);
}

fn float_vector_at(e: &mut Engine, at: u32, values: &[u32], capacity: u32) {
    let data: Vec<[u32; 1]> = values.iter().map(|v| [*v]).collect();
    let refs: Vec<&[u32]> = data.iter().map(|v| v.as_slice()).collect();
    vector(e, at, 4, &refs, capacity);
}

/// A real guide at `at`: an empty vertex vector with a proxy pointing back at `at`, and small
/// field values from `tag`.
fn make_guide_at(e: &mut Engine, at: u32, tag: u32) {
    let proxy = e.mem.alloc(4);
    e.mem.set_u32(proxy, at);
    e.mem.set_u32(at, proxy);
    e.mem.set_u32(at + 0x0c, 0);
    e.mem.set_u32(at + 0x10, 0);
    e.mem.set_u32(at + 0x14, 0);
    e.mem.set_f32(at + 0x18, tag as f32 + 1.0);
    e.mem.set_f32(at + 0x1c, tag as f32 + 2.0);
    e.mem.set_u8(at + 0x20, (tag % 3) as u8);
    e.mem.set_f32(at + 0x24, tag as f32 + 3.0);
    e.mem.set_f32(at + 0x28, tag as f32 + 4.0);
    e.mem.set_f32(at + 0x2c, tag as f32 + 5.0);
    e.mem.set_u32(at + 0x30, tag);
    e.mem.set_u32(at + 0x34, tag + 1);
}

fn guide_vector_at(e: &mut Engine, at: u32, tags: &[u32], capacity: u32) -> u32 {
    let proxy = e.mem.alloc(4);
    e.mem.set_u32(proxy, at);
    e.mem.set_u32(at, proxy);
    let capacity = capacity.max(tags.len() as u32);
    let data = if capacity == 0 {
        0
    } else {
        heap(e, 0x38 * capacity, &[])
    };
    for (i, tag) in tags.iter().enumerate() {
        make_guide_at(e, data + 0x38 * i as u32, *tag);
    }
    e.mem.set_u32(at + 0x0c, data);
    e.mem.set_u32(at + 0x10, data + 0x38 * tags.len() as u32);
    e.mem.set_u32(at + 0x14, data + 0x38 * capacity);
    data
}

/// A standalone real guide of `tag` in a fresh block.
fn guide_value(e: &mut Engine, tag: u32) -> u32 {
    let at = e.mem.alloc(0x38);
    make_guide_at(e, at, tag);
    at
}

#[test]
fn frondengine_cvec_vector_assign() {
    Diff::new(entry!(0x00b1_d130, frondengine::assign_point_vector(Ptr, Ptr) -> Ptr))
        .frond_fixture()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            init_world(e);
            let target = e.mem.alloc(0x18);
            let source = e.mem.alloc(0x18);
            match c.word(0) {
                0 => {
                    cvec_vector_at(e, target, 1, 2, 3);
                    vec![target, target]
                }
                1 => {
                    cvec_vector_at(e, target, 1, 3, 4);
                    cvec_vector_at(e, source, 2, 0, 0);
                    vec![target, source]
                }
                2 => {
                    cvec_vector_at(e, target, 1, 3, 4);
                    cvec_vector_at(e, source, 2, 2, 2);
                    vec![target, source]
                }
                3 => {
                    cvec_vector_at(e, target, 1, 1, 4);
                    cvec_vector_at(e, source, 2, 3, 3);
                    vec![target, source]
                }
                _ => {
                    cvec_vector_at(e, target, 1, 1, 1);
                    cvec_vector_at(e, source, 2, 3, 3);
                    vec![target, source]
                }
            }
        })
        .run()
        .assert_same();
}

#[test]
fn frondengine_float_vector_assign() {
    Diff::new(entry!(0x00b1_d5d0, frondengine::assign_float_vector(Ptr, Ptr) -> Ptr))
        .frond_fixture()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            init_world(e);
            let target = e.mem.alloc(0x18);
            let source = e.mem.alloc(0x18);
            match c.word(0) {
                0 => {
                    float_vector_at(e, target, &[1, 2], 3);
                    vec![target, target]
                }
                1 => {
                    float_vector_at(e, target, &[1, 2, 3], 4);
                    float_vector_at(e, source, &[], 0);
                    vec![target, source]
                }
                2 => {
                    float_vector_at(e, target, &[1, 2, 3], 4);
                    float_vector_at(e, source, &[5, 6], 2);
                    vec![target, source]
                }
                3 => {
                    float_vector_at(e, target, &[1], 4);
                    float_vector_at(e, source, &[5, 6, 7], 3);
                    vec![target, source]
                }
                _ => {
                    float_vector_at(e, target, &[1], 1);
                    float_vector_at(e, source, &[5, 6, 7], 3);
                    vec![target, source]
                }
            }
        })
        .run()
        .assert_same();
}

#[test]
fn frondengine_guide_vector_construct_and_destroy() {
    Diff::new(entry!(0x00b1_d8a0, frondengine::construct_guide_vector(Ptr) -> Ptr))
        .frond_fixture()
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            init_world(e);
            vec![block(e, 0x18, &[0x7777_7777; 6])]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b1_da90, frondengine::destroy_guide_vector(Ptr)))
        .frond_fixture()
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            init_world(e);
            let at = e.mem.alloc(0x18);
            guide_vector_at(e, at, &[1, 2], 2);
            vec![at]
        })
        .run()
        .assert_same();
}

#[test]
fn frondengine_vertex_vector_push_back() {
    Diff::new(entry!(0x00b1_d980, frondengine::push_vertex(Ptr, Ptr)))
        .frond_fixture()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            init_world(e);
            let at = e.mem.alloc(0x18);
            match c.word(0) {
                0 => {
                    guide_vector_at(e, at, &[1], 3);
                }
                _ => {
                    guide_vector_at(e, at, &[1, 2], 2);
                }
            }
            vec![at, guide_value(e, 9)]
        })
        .run()
        .assert_same();
}

#[test]
fn frondengine_checked_vector_at() {
    Diff::new(entry!(0x00b1_db00, frondengine::guide_at(Ptr, u32) -> Ptr))
        .frond_fixture()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            init_world(e);
            let at = e.mem.alloc(0x18);
            guide_vector_at(e, at, &[1, 2, 3], 4);
            vec![at, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn frondengine_guide_vector_push_back() {
    Diff::new(entry!(0x00b1_db40, frondengine::push_guide(Ptr, Ptr)))
        .frond_fixture()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            init_world(e);
            let at = e.mem.alloc(0x18);
            match c.word(0) {
                0 => {
                    guide_vector_at(e, at, &[1], 3);
                }
                _ => {
                    guide_vector_at(e, at, &[1, 2], 2);
                }
            }
            vec![at, guide_value(e, 9)]
        })
        .run()
        .assert_same();
}

#[test]
fn frondengine_guide_vector_insert_one() {
    Diff::new(entry!(0x00b1_dc50, frondengine::insert_guide(Ptr, Ptr, u32, u32, Ptr) -> Ptr))
        .frond_fixture()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            init_world(e);
            let at = e.mem.alloc(0x18);
            let first = guide_vector_at(e, at, &[1, 2, 3], 4);
            let proxy = e.mem.u32(at);
            let position = if c.word(0) == 0 { first } else { first + 0x38 };
            vec![at, e.mem.alloc(8), proxy, position, guide_value(e, 9)]
        })
        .run()
        .assert_same();
}

#[test]
fn frondengine_guide_vector_erase_one() {
    Diff::new(entry!(0x00b1_dd80, frondengine::erase_guide(Ptr, Ptr, u32, u32) -> Ptr))
        .frond_fixture()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            init_world(e);
            let at = e.mem.alloc(0x18);
            let first = guide_vector_at(e, at, &[1, 2, 3, 4], 4);
            let position = first + 0x38 * c.word(0);
            vec![at, e.mem.alloc(8), 0, position]
        })
        .run()
        .assert_same();
}

#[test]
fn frondengine_guide_vector_clear() {
    Diff::new(entry!(0x00b1_de20, frondengine::clear_guides(Ptr)))
        .frond_fixture()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            init_world(e);
            let at = e.mem.alloc(0x18);
            if c.word(0) == 0 {
                guide_vector_at(e, at, &[1, 2, 3], 3);
            } else {
                vector(e, at, 0x38, &[], 0);
            }
            vec![at]
        })
        .run()
        .assert_same();
}

#[test]
fn frondengine_guide_lod_vector_construct_and_destroy() {
    Diff::new(entry!(0x00b1_df10, frondengine::destroy_lod_vector(Ptr)))
        .frond_fixture()
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            init_world(e);
            let at = e.mem.alloc(0x18);
            let data: Vec<[u32; 6]> = (0..2).map(|i| words_of(i + 1)).collect();
            let refs: Vec<&[u32]> = data.iter().map(|v| v.as_slice()).collect();
            vector(e, at, 0x18, &refs, 2);
            vec![at]
        })
        .run()
        .assert_same();
}

#[test]
fn frondengine_guide_lod_vector_push_back() {
    Diff::new(entry!(0x00b1_df80, frondengine::push_lod(Ptr, Ptr)))
        .frond_fixture()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            init_world(e);
            let at = e.mem.alloc(0x18);
            let data: Vec<[u32; 6]> = (0..2).map(|i| words_of(i + 1)).collect();
            let refs: Vec<&[u32]> = data.iter().map(|v| v.as_slice()).collect();
            match c.word(0) {
                0 => {
                    vector(e, at, 0x18, &refs[..1], 3);
                }
                _ => {
                    vector(e, at, 0x18, &refs, 2);
                }
            }
            vec![at, block(e, 0x18, &words_of(9))]
        })
        .run()
        .assert_same();
}

#[test]
fn frondengine_texture_vector_construct_and_destroy() {
    Diff::new(entry!(0x00b1_e090, frondengine::construct_texture_vector(Ptr) -> Ptr))
        .frond_fixture()
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            init_world(e);
            vec![block(e, 0x18, &[0x7777_7777; 6])]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00b1_e170,
        frondengine::destroy_texture_vector(Ptr)
    ))
    .frond_fixture()
    .inputs(&[Input::Flag])
    .setup(|e, _| {
        init_world(e);
        let at = e.mem.alloc(0x18);
        let data: Vec<[u32; 11]> = (0..2).map(|i| [i + 1; 11]).collect();
        let refs: Vec<&[u32]> = data.iter().map(|v| v.as_slice()).collect();
        vector(e, at, 0x2c, &refs, 2);
        vec![at]
    })
    .run()
    .assert_same();
}

#[test]
fn frondengine_texture_vector_push_back_and_clear() {
    Diff::new(entry!(0x00b1_e1e0, frondengine::push_texture(Ptr, Ptr)))
        .frond_fixture()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            init_world(e);
            let at = e.mem.alloc(0x18);
            let data: Vec<[u32; 11]> = (0..2).map(|i| [i + 1; 11]).collect();
            let refs: Vec<&[u32]> = data.iter().map(|v| v.as_slice()).collect();
            match c.word(0) {
                0 => {
                    vector(e, at, 0x2c, &refs[..1], 3);
                }
                _ => {
                    vector(e, at, 0x2c, &refs, 2);
                }
            }
            vec![at, block(e, 0x2c, &[9; 11])]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b1_e2f0, frondengine::clear_textures(Ptr)))
        .frond_fixture()
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            init_world(e);
            let at = e.mem.alloc(0x18);
            let data: Vec<[u32; 11]> = (0..2).map(|i| [i + 1; 11]).collect();
            let refs: Vec<&[u32]> = data.iter().map(|v| v.as_slice()).collect();
            vector(e, at, 0x2c, &refs, 2);
            vec![at]
        })
        .run()
        .assert_same();
}

#[test]
fn frondengine_float_vector_vector_push_back() {
    Diff::new(entry!(
        0x00b1_e640,
        frondengine::push_float_vector(Ptr, Ptr)
    ))
    .frond_fixture()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        init_world(e);
        let at = e.mem.alloc(0x18);
        let data: Vec<[u32; 6]> = (0..2).map(|i| words_of(i + 1)).collect();
        let refs: Vec<&[u32]> = data.iter().map(|v| v.as_slice()).collect();
        match c.word(0) {
            0 => {
                vector(e, at, 0x18, &refs[..1], 3);
            }
            _ => {
                vector(e, at, 0x18, &refs, 2);
            }
        }
        vec![at, block(e, 0x18, &words_of(9))]
    })
    .run()
    .assert_same();
}

#[test]
fn frondengine_vertex_vector_insert_one() {
    Diff::new(entry!(0x00b1_e840, frondengine::insert_vertex(Ptr, Ptr, u32, u32, Ptr) -> Ptr))
        .frond_fixture()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            init_world(e);
            let at = e.mem.alloc(0x18);
            let first = guide_vector_at(e, at, &[1, 2, 3], 4);
            let proxy = e.mem.u32(at);
            let position = if c.word(0) == 0 { first } else { first + 0x38 };
            vec![at, e.mem.alloc(8), proxy, position, guide_value(e, 9)]
        })
        .run()
        .assert_same();
}

#[test]
fn frondengine_guide_vector_erase_range() {
    Diff::new(entry!(0x00b1_ea20, frondengine::erase_guides(Ptr, Ptr, u32, u32, u32, u32) -> Ptr))
        .frond_fixture()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            init_world(e);
            let at = e.mem.alloc(0x18);
            let first = guide_vector_at(e, at, &[1, 2, 3, 4], 4);
            let (from, to) = if c.word(0) == 0 {
                (first + 0x38, first + 0x38 * 3)
            } else {
                (first + 0x38, first + 0x38)
            };
            vec![at, e.mem.alloc(8), 0, from, 0, to]
        })
        .run()
        .assert_same();
}

#[test]
fn frondengine_guide_vector_insert_n() {
    Diff::new(entry!(
        0x00b1_ecf0,
        frondengine::insert_guide_copies(Ptr, u32, u32, u32, Ptr)
    ))
    .frond_fixture()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        init_world(e);
        let at = e.mem.alloc(0x18);
        let value = guide_value(e, 9);
        match c.word(0) {
            // count zero
            0 => {
                let first = guide_vector_at(e, at, &[1, 2], 2);
                vec![at, 0, first, 0, value]
            }
            // growth
            1 => {
                let first = guide_vector_at(e, at, &[1], 1);
                vec![at, 0, first, 2, value]
            }
            // in place, shorter tail
            2 => {
                let first = guide_vector_at(e, at, &[1, 2, 3, 4], 8);
                vec![at, 0, first + 0x38, 2, value]
            }
            // in place, longer tail
            _ => {
                let first = guide_vector_at(e, at, &[1, 2, 3, 4], 8);
                vec![at, 0, first + 0x38 * 3, 2, value]
            }
        }
    })
    .run()
    .assert_same();
}

#[test]
fn frondengine_guide_lod_vector_insert_one() {
    Diff::new(entry!(0x00b1_f460, frondengine::insert_lod(Ptr, Ptr, u32, u32, Ptr) -> Ptr))
        .frond_fixture()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            init_world(e);
            let at = e.mem.alloc(0x18);
            let data: Vec<[u32; 6]> = (0..2).map(|i| words_of(i + 1)).collect();
            let refs: Vec<&[u32]> = data.iter().map(|v| v.as_slice()).collect();
            let first = vector(e, at, 0x18, &refs, 4);
            let proxy = e.mem.u32(at);
            let position = if c.word(0) == 0 { first } else { first + 0x18 };
            vec![
                at,
                e.mem.alloc(8),
                proxy,
                position,
                block(e, 0x18, &words_of(9)),
            ]
        })
        .run()
        .assert_same();
}

#[test]
fn frondengine_guide_lod_vector_tidy() {
    Diff::new(entry!(0x00b1_f650, frondengine::tidy_lod_vector(Ptr)))
        .frond_fixture()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            init_world(e);
            let at = e.mem.alloc(0x18);
            let data: Vec<[u32; 6]> = (0..2).map(|i| words_of(i + 1)).collect();
            let refs: Vec<&[u32]> = data.iter().map(|v| v.as_slice()).collect();
            if c.word(0) == 0 {
                vector(e, at, 0x18, &refs, 4);
            } else {
                vector(e, at, 0x18, &[], 0);
            }
            vec![at]
        })
        .run()
        .assert_same();
}

#[test]
fn frondengine_texture_vector_insert_one_and_erase_range() {
    Diff::new(entry!(0x00b1_f6d0, frondengine::insert_texture(Ptr, Ptr, u32, u32, Ptr) -> Ptr))
        .frond_fixture()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            init_world(e);
            let at = e.mem.alloc(0x18);
            let data: Vec<[u32; 11]> = (0..2).map(|i| [i + 1; 11]).collect();
            let refs: Vec<&[u32]> = data.iter().map(|v| v.as_slice()).collect();
            let first = vector(e, at, 0x2c, &refs, 4);
            let proxy = e.mem.u32(at);
            let position = if c.word(0) == 0 { first } else { first + 0x2c };
            vec![
                at,
                e.mem.alloc(8),
                proxy,
                position,
                block(e, 0x2c, &[9; 11]),
            ]
        })
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00b1_f800, frondengine::erase_textures(Ptr, Ptr, u32, u32, u32, u32) -> Ptr),
    )
    .frond_fixture()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        init_world(e);
        let at = e.mem.alloc(0x18);
        let data: Vec<[u32; 11]> = (0..4).map(|i| [i + 1; 11]).collect();
        let refs: Vec<&[u32]> = data.iter().map(|v| v.as_slice()).collect();
        let first = vector(e, at, 0x2c, &refs, 4);
        let (from, to) = if c.word(0) == 0 {
            (first + 0x2c, first + 0x2c * 3)
        } else {
            (first + 0x2c, first + 0x2c)
        };
        vec![at, e.mem.alloc(8), 0, from, 0, to]
    })
    .run()
    .assert_same();
}

#[test]
fn frondengine_texture_vector_reserve_and_tidy() {
    Diff::new(entry!(0x00b1_f920, frondengine::reserve_textures(Ptr, u32) -> bool))
        .frond_fixture()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            init_world(e);
            let at = e.mem.alloc(0x18);
            let count = match c.word(0) {
                0 => 0,
                1 => 3,
                _ => 8,
            };
            vec![at, count]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b1_f9e0, frondengine::tidy_texture_vector(Ptr)))
        .frond_fixture()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            init_world(e);
            let at = e.mem.alloc(0x18);
            if c.word(0) == 0 {
                let data: Vec<[u32; 11]> = (0..2).map(|i| [i + 1; 11]).collect();
                let refs: Vec<&[u32]> = data.iter().map(|v| v.as_slice()).collect();
                vector(e, at, 0x2c, &refs, 2);
            } else {
                vector(e, at, 0x2c, &[], 0);
            }
            vec![at]
        })
        .run()
        .assert_same();
}

// ---- CFrondEngine construction, parsing, guides and geometry ----

const PARSE_SCRIPT: u32 = LOG + 0x1000;
const PARSE_CURSOR: u32 = LOG + 0x1f00;

fn script_word(e: &mut Engine) -> u32 {
    let cursor = e.mem.u32(PARSE_CURSOR);
    e.mem.set_u32(PARSE_CURSOR, cursor + 4);
    e.mem.u32(PARSE_SCRIPT + cursor)
}

fn parse_int(e: &mut Engine, _a: &[u32]) -> Ret {
    ret(script_word(e))
}

fn parse_float(e: &mut Engine, _a: &[u32]) -> Ret {
    let bits = script_word(e);
    ret_f(f64::from(f(bits)))
}

fn parse_string(e: &mut Engine, a: &[u32]) -> Ret {
    for i in 0..6 {
        e.mem.set_u32(a[1] + 4 * i, 0);
    }
    ret(a[1])
}

fn throw_exception(_e: &mut Engine, _a: &[u32]) -> Ret {
    panic!("cxx throw")
}

fn base_exception_construct(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.set_u32(a[0], 0xdead_0002);
    ret(a[0])
}

fn add_register_world(e: &mut Engine) {
    e.register(THROW, throw_exception);
    e.register(BASE_EXCEPTION_CONSTRUCT, base_exception_construct);
    e.register(GEOMETRY_COORD_POINTER, geometry_coord_pointer);
    e.register(GEOMETRY_TEX_COORD_POINTER, geometry_tex_coord_pointer);
    e.register(GEOMETRY_SET_TEX_COORDS, geometry_set_tex_coords);
}

const PARSE_INT: u32 = 0x00b3_ed80;
const PARSE_FLOAT: u32 = 0x00b3_ed20;
const PARSE_STRING: u32 = 0x00b3_ee40;
const THROW: u32 = 0x00ec_7894;
const BASE_EXCEPTION_CONSTRUCT: u32 = 0x00ec_78e0;
const GEOMETRY_COORD_POINTER: u32 = 0x00b3_0f80;
const GEOMETRY_TEX_COORD_POINTER: u32 = 0x00b3_0fd0;
const GEOMETRY_SET_TEX_COORDS: u32 = 0x00b3_1070;

fn geometry_coord_pointer(e: &mut Engine, a: &[u32]) -> Ret {
    let base = e.mem.u32(a[0] + 0x88 + 0x0c);
    ret(base + a[1] * 12)
}

fn geometry_tex_coord_pointer(e: &mut Engine, a: &[u32]) -> Ret {
    let base = e.mem.u32(a[0] + 0x100 + 0x0c);
    ret(base + a[1] * 8)
}

fn geometry_set_tex_coords(e: &mut Engine, a: &[u32]) -> Ret {
    let counter = e.mem.u16(a[0] + 0x22);
    let base = e.mem.u32(a[0] + 0x100 + 0x0c);
    for i in 0..8 {
        let word = e.mem.u32(a[2] + 4 * i);
        e.mem.set_u32(base + u32::from(counter) * 8 + 4 * i, word);
    }
    Ret::default()
}

fn fill_vector(
    e: &mut Engine,
    at: u32,
    size: u32,
    count: u32,
    capacity: u32,
    value: impl Fn(u32) -> u32,
) {
    let proxy = e.mem.alloc(4);
    e.mem.set_u32(proxy, at);
    e.mem.set_u32(at, proxy);
    let data = if capacity == 0 {
        0
    } else {
        heap(e, size * capacity, &[])
    };
    for i in 0..count {
        e.mem.set_u32(data + size * i, value(i));
    }
    e.mem.set_u32(at + 0x0c, data);
    e.mem.set_u32(at + 0x10, data + size * count);
    e.mem.set_u32(at + 0x14, data + size * capacity);
}

/// A geometry made by its constructor, with the per-vertex vectors given room.
fn geometry(e: &mut Engine, retain: u32, weighting: u32, method: u32, levels: u32) -> u32 {
    let wind = block(e, 0x44, &[]);
    words(e, wind + 0x28, &[2, 3]);
    let g = heap(e, 0x190, &[]);
    e.call(GEOMETRY_CONSTRUCT, &args![g, wind, retain]);
    e.mem.set_u8(g + 8, weighting as u8);
    e.mem.set_u32(g + 0x14, method);
    if levels > 0 {
        e.call(0x00b2_fb30, &args![g, levels]);
    }
    for (offset, size) in [
        (0x70, 4),
        (0x88, 4),
        (0xa0, 4),
        (0xb8, 4),
        (0xd0, 4),
        (0xe8, 4),
        (0x100, 4),
        (0x118, 4),
        (0x130, 1),
        (0x148, 4),
        (0x160, 4),
        (0x178, 1),
    ] {
        fill_vector(e, g + offset, size, 0, 0x400, |_| 0);
    }
    g
}

/// A vertex (0x38 bytes): position, identity transform, weight and wind group.
fn make_vertex_at(e: &mut Engine, at: u32, tag: u32) {
    for k in 0..3 {
        e.mem.set_f32(at + 4 * k, (tag + k) as f32);
    }
    for k in 0..9 {
        e.mem
            .set_f32(at + 0x0c + 4 * k, if k % 4 == 0 { 1.0 } else { 0.0 });
    }
    e.mem.set_f32(at + 0x30, 0.5);
    e.mem.set_u32(at + 0x34, tag % 2);
}

/// A guide with real vertices `tags` (and a proxy for its vertex vector).
fn guide_with_vertices(e: &mut Engine, tags: &[u32]) -> u32 {
    let at = e.mem.alloc(0x38);
    make_guide_at(e, at, 1);
    let data = heap(e, 0x38 * tags.len() as u32, &[]);
    for (i, tag) in tags.iter().enumerate() {
        make_vertex_at(e, data + 0x38 * i as u32, *tag);
    }
    e.mem.set_u32(at + 0x0c, data);
    e.mem.set_u32(at + 0x10, data + 0x38 * tags.len() as u32);
    e.mem.set_u32(at + 0x14, data + 0x38 * tags.len() as u32);
    at
}

#[test]
fn frondengine_engine_construct() {
    Diff::new(entry!(0x00b1_7fd0, frondengine::construct(Ptr) -> Ptr))
        .frond_fixture()
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            init_world(e);
            add_register_world(e);
            // The spline allocation fails, so the profile stays null.
            e.register(OPERATOR_NEW, |_, _| ret(0));
            vec![block(e, 0x84, &[0x7777_7777; 33])]
        })
        .run()
        .assert_same();
}

#[test]
fn frondengine_engine_destroy() {
    Diff::new(entry!(0x00b1_81b0, frondengine::destruct(Ptr)))
        .frond_fixture()
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            init_world(e);
            let this = block(e, 0x84, &[]);
            let spline = heap(e, 0x84, &[]);
            e.mem.set_u32(this + 0x40, spline);
            vector(e, this + 8, 0x38, &[], 0);
            vector(e, this + 0x20, 0x18, &[], 0);
            vector(e, this + 0x50, 0x2c, &[], 0);
            vec![this]
        })
        .run()
        .assert_same();
}

/// Replaces a guide's vertex vector storage with real vertices `tags`.
fn fill_guide_vertices(e: &mut Engine, guide: u32, tags: &[u32]) {
    let data = heap(e, 0x38 * tags.len() as u32, &[]);
    for (i, tag) in tags.iter().enumerate() {
        make_vertex_at(e, data + 0x38 * i as u32, *tag);
    }
    e.mem.set_u32(guide + 0x0c, data);
    e.mem.set_u32(guide + 0x10, data + 0x38 * tags.len() as u32);
    e.mem.set_u32(guide + 0x14, data + 0x38 * tags.len() as u32);
}

#[test]
fn frondengine_engine_parse() {
    Diff::new(entry!(0x00b1_8340, frondengine::parse(Ptr, Ptr)))
        .frond_fixture()
        .goes_by_address(&[0x00ec_6370, 0x0044_a4c0, 0x0044_a730, 0x0044_a580])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .expect_stops(|c| c.word(0) == 2)
        .setup(|e, c| {
            init_world(e);
            add_register_world(e);
            let this = block(e, 0x84, &[]);
            vector(e, this + 0x50, 0x2c, &[], 0);
            let script: Vec<u32> = match c.word(0) {
                0 => vec![
                    0x32ca,
                    5,
                    0x32cb,
                    0,
                    0x32cc,
                    3,
                    0x32ce,
                    2,
                    0x32d1,
                    3,
                    0x32d2,
                    0x3f80_0000,
                    0x32d3,
                    0x3f00_0000,
                    0x32d4,
                    0,
                    0x32d5,
                    0x3f80_0000,
                    0x36b7,
                    2,
                    0x36b8,
                    1,
                    0x32c9,
                ],
                1 => vec![
                    0x32d0,
                    1,
                    0x9999,
                    0x36b2,
                    0, // an empty texture name
                    0x36b3,
                    0x3f80_0000,
                    0x36b4,
                    0x3f00_0000,
                    0x36b5,
                    0,
                    0x36b6,
                    0x3f80_0000,
                    0x36b1,
                    0x32c9,
                ],
                _ => vec![0x1234],
            };
            for (i, word) in script.iter().enumerate() {
                e.mem.set_u32(PARSE_SCRIPT + 4 * i as u32, *word);
            }
            // The script is the tree file's bytes: the real readers walk it.
            let file = block(e, 0x18, &[]);
            e.mem.set_u32(file + 0x10, PARSE_SCRIPT);
            e.mem.set_u32(file + 0x14, PARSE_SCRIPT + 0xf00);
            vec![this, file]
        })
        .max_cases(4)
        .run()
        .assert_same();
}

#[test]
fn frondengine_idv_format_string() {
    Diff::new(entry!(0x00b1_8860, frondengine::format_string(Ptr, Ptr, frondengine::FormatArguments) -> Ptr))
        .frond_fixture()
        .inputs(&[Input::Flag, Input::Of(&[0x010a_558c, 0x010a_55ac])])
        .setup(|e, c| {
            init_world(e);
            add_register_world(e);
            vec![e.mem.alloc(0x1c), c.word(1), 0x2a]
        })
        .run()
        .assert_same();
}

#[test]
fn frondengine_begin_guide() {
    Diff::new(entry!(0x00b1_88d0, frondengine::begin_guide(Ptr)))
        .frond_fixture()
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            init_world(e);
            let this = block(e, 0x84, &[]);
            vector(e, this + 8, 0x38, &[], 2);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn frondengine_add_point() {
    Diff::new(entry!(
        0x00b1_8a60,
        frondengine::add_point(
            Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, f32, u32
        )
    ))
    .frond_fixture()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        init_world(e);
        let this = block(e, 0x84, &[]);
        let guides = this + 8;
        guide_vector_at(e, guides, &[1], 2);
        let guide = e.mem.u32(guides + 0x0c);
        if c.word(0) == 0 {
            let storage = heap(e, 0x38 * 2, &[]);
            e.mem.set_u32(guide + 0x0c, storage);
            e.mem.set_u32(guide + 0x10, storage);
            e.mem.set_u32(guide + 0x14, storage + 0x38 * 2);
        }
        let mut out = vec![this];
        for i in 0..13 {
            out.push(c.word(0).wrapping_add(i));
        }
        out.push(0x3f00_0000);
        out.push(3);
        out
    })
    .run()
    .assert_same();
}

#[test]
fn frondengine_end_guide() {
    Diff::new(entry!(0x00b1_8b70, frondengine::end_guide(Ptr, f32)))
        .frond_fixture()
        .goes_by_address(&[0x00ec_62c0])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            init_world(e);
            let this = block(e, 0x84, &[]);
            let guides = this + 8;
            let count = if c.word(0) & 1 == 0 { 2 } else { 1 };
            let tags: Vec<u32> = (0..count).collect();
            guide_vector_at(e, guides, &tags, count);
            for i in 0..count {
                let guide = e.mem.u32(guides + 0x0c) + 0x38 * i;
                fill_guide_vertices(e, guide, &[1, 2, 3]);
            }
            if c.word(0) < 2 {
                vector(e, this + 0x50, 0x2c, &[], 0);
            } else {
                let texture = [0x3f80_0000, 0x3f00_0000, 0, 0x3f80_0000];
                let refs: Vec<&[u32]> = vec![&texture];
                vector(e, this + 0x50, 0x2c, &refs, 1);
            }
            vec![this, 0x3f80_0000]
        })
        .run()
        .assert_same();
}

#[test]
fn frondengine_set_profile() {
    Diff::new(entry!(0x00b1_8f60, frondengine::set_profile(Ptr, Ptr)))
        .frond_fixture()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            init_world(e);
            let this = block(e, 0x84, &[]);
            let old = heap(e, 0x84, &[]);
            let new = heap(e, 0x84, &[]);
            if c.word(0) < 2 {
                e.mem.set_u32(this + 0x40, old);
            }
            vec![this, if c.word(0) == 1 { old } else { new }]
        })
        .run()
        .assert_same();
}

#[test]
fn frondengine_write_strips() {
    Diff::new(entry!(
        0x00b1_aed0,
        frondengine::add_blade_strips(Ptr, u16, u32, Ptr)
    ))
    .frond_fixture()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        init_world(e);
        let this = block(e, 0x84, &[]);
        let value = geometry(e, 0, 1, 0, 2);
        e.mem.set_u32(this, value);
        e.mem.set_u32(this + 0x3c, 2);
        let at = e.mem.alloc(0x18);
        guide_vector_at(e, at, &[1, 2, 3], 3);
        vec![this, c.word(0), 7, at]
    })
    .run()
    .assert_same();
}

#[test]
fn frondengine_write_cross_strips() {
    Diff::new(entry!(
        0x00b1_b960,
        frondengine::add_cross_section_strip(Ptr, u32, u32, Ptr)
    ))
    .frond_fixture()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        init_world(e);
        let this = block(e, 0x84, &[]);
        let value = geometry(e, 0, 1, 0, 2);
        e.mem.set_u32(this, value);
        e.mem
            .set_u32(this + 0x68, if c.word(0) == 0 { 1 } else { 2 });
        e.mem.set_u32(this + 0x7c, 1);
        e.mem.set_u32(this + 0x80, 1);
        let guide = guide_with_vertices(e, &[1, 2, 3]);
        let level = c.word(0) % 2;
        vec![this, level, 5, guide]
    })
    .run()
    .assert_same();
}

#[test]
fn frondengine_build_profile() {
    Diff::new(entry!(
        0x00b1_be50,
        frondengine::build_profile(Ptr, Ptr, Ptr, Ptr)
    ))
    .frond_fixture()
    .goes_by_address(&[0x00ec_6054, 0x00ed_2795, 0x00ed_5ae4, 0x00ed_5abb])
    .inputs(&[Input::Of(&[2, 3, 5])])
    .setup(|e, c| {
        init_world(e);
        let this = block(e, 0x84, &[]);
        let spline = heap(e, 0x84, &[]);
        e.mem.set_u32(this + 0x40, spline);
        e.mem.set_u32(this + 0x44, c.word(0));
        let guide = e.mem.alloc(0x38);
        let proxy = e.mem.alloc(4);
        e.mem.set_u32(proxy, guide);
        e.mem.set_u32(guide, proxy);
        let storage = e.mem.alloc(0x38 * 4);
        e.mem.set_u32(guide + 0x0c, storage);
        e.mem.set_u32(guide + 0x10, storage);
        e.mem.set_u32(guide + 0x14, storage + 0x38 * 4);
        e.mem.set_f32(guide + 0x1c, 2.0);
        let points = e.mem.alloc(0x18);
        let normals = e.mem.alloc(0x18);
        for vector in [points, normals] {
            let proxy = e.mem.alloc(4);
            e.mem.set_u32(proxy, vector);
            e.mem.set_u32(vector, proxy);
            let storage = e.mem.alloc(0x60);
            e.mem.set_u32(vector + 0x0c, storage);
            e.mem.set_u32(vector + 0x10, storage);
            e.mem.set_u32(vector + 0x14, storage + 0x60);
        }
        vec![this, guide, points, normals]
    })
    .run()
    .assert_same();
}

#[test]
fn frondengine_set_texture_coordinates() {
    Diff::new(entry!(
        0x00b1_c6d0,
        frondengine::set_texture_coords(Ptr, Ptr, u8, Ptr, u8)
    ))
    .frond_fixture()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        init_world(e);
        add_register_world(e);
        let g = e.mem.alloc(0x190);
        fill_vector(e, g + 0x88, 4, 9, 9, |i| 0x3f80_0000 + i);
        fill_vector(e, g + 0x100, 4, 0, 9, |_| 0);
        let coords = block(e, 0x20, &[1, 2, 3, 4, 5, 6, 7, 8]);
        vec![0, g, 2, coords, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn frondengine_build_guide_lods() {
    Diff::new(entry!(0x00b1_c850, frondengine::build_guide_lods(Ptr)))
        .frond_fixture()
        .goes_by_address(&[0x00ec_62c0])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            init_world(e);
            let this = block(e, 0x84, &[]);
            let guides = this + 8;
            guide_vector_at(e, guides, &[1, 2, 3], 4);
            let first = e.mem.u32(guides + 0x0c);
            for i in 0..3 {
                e.mem.set_f32(first + 0x38 * i + 0x28, 0.2 + i as f32 * 0.3);
            }
            e.mem
                .set_u32(this + 0x68, if c.word(0) == 0 { 1 } else { 2 });
            e.mem.set_f32(this + 0x6c, 1.0);
            e.mem.set_f32(this + 0x70, 0.25);
            e.mem.set_f32(this + 0x74, 0.5);
            e.mem.set_f32(this + 0x78, 0.5);
            vector(e, this + 0x20, 0x18, &[], 0);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn frondengine_compute() {
    Diff::new(entry!(0x00b1_8fd0, frondengine::compute(Ptr, Ptr, Ptr)))
        .frond_fixture()
        .goes_by_address(&[
            0x0044_a4c0,
            0x0044_a730,
            0x0044_a580,
            0x00ec_6370,
            0x00ec_62c0,
            0x00ec_6054,
            0x0068_15c0,
        ])
        .translation_calls_plainly(&[0x00b3_2880, 0x00b3_2de0])
        .ignore_calls(&[0x00b3_3bd0, 0x00b3_4d90, 0x00b3_4450, 0x00b1_7f50])
        .local_at(0x00b3_36a0, 0, 0x18)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .expect_stops(|c| c.word(0) == 2)
        .setup(|e, c| {
            init_world(e);
            let this = block(e, 0x84, &[]);
            let guides = this + 8;
            guide_vector_at(e, guides, &[1, 2], 4);
            let first = e.mem.u32(guides + 0x0c);
            for i in 0..2 {
                let guide = first + 0x38 * i;
                fill_guide_vertices(e, guide, &[1, 2]);
                e.mem.set_f32(guide + 0x28, 0.5);
            }
            e.mem.set_u32(this + 0x38, c.word(0));
            e.mem.set_u32(this + 0x3c, 1);
            let value = heap(e, 0x84, &[]);
            e.mem.set_u32(this + 0x40, value);
            e.mem.set_u32(this + 0x44, 2);
            e.mem.set_u32(this + 0x68, 1);
            e.mem.set_f32(this + 0x6c, 1.0);
            e.mem.set_f32(this + 0x70, 0.5);
            e.mem.set_f32(this + 0x74, 0.0);
            e.mem.set_f32(this + 0x78, 0.5);
            vector(e, this + 0x20, 0x18, &[], 4);
            let g = geometry(e, 0, 1, 0, 1);
            let lengths_row = e.mem.u32(g + 0x40 + 0x0c);
            let strips_row = e.mem.u32(g + 0x58 + 0x0c);
            e.call(0x00b3_37f0, &args![lengths_row, 8u32, 0u32]);
            e.call(0x00b3_33e0, &args![strips_row, 8u32, 0u32]);
            let lighting = block(e, 0x10, &[]);
            vec![this, g, lighting]
        })
        .max_cases(3)
        .run()
        .assert_same();
}

#[test]
fn frondengine_write_guide_blades() {
    Diff::new(entry!(
        0x00b1_9ad0,
        frondengine::build_blade_geometry(Ptr, Ptr)
    ))
    .frond_fixture()
    .goes_by_address(&[
        0x00ec_6054,
        0x00ec_62c0,
        0x00ed_2795,
        0x00ed_5ae4,
        0x00ed_5abb,
    ])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        init_world(e);
        let this = block(e, 0x84, &[]);
        let value = geometry(e, 0, if c.word(0) == 0 { 1 } else { 0 }, 0, 2);
        e.mem.set_u32(this, value);
        let value = block(e, 0x10, &[]);
        e.mem.set_u32(this + 4, value);
        e.mem.set_u32(this + 0x3c, 2);
        let value = heap(e, 0x84, &[]);
        e.mem.set_u32(this + 0x40, value);
        e.mem.set_u32(this + 0x44, 2);
        let guide = guide_with_vertices(e, &[1, 2, 3]);
        e.mem.set_f32(guide + 0x1c, 1.0);
        e.mem.set_u8(guide + 0x20, 0);
        e.mem.set_f32(guide + 0x24, 0.5);
        vec![this, guide]
    })
    .max_cases(2)
    .run()
    .assert_same();
}

#[test]
fn frondengine_write_guide_cross_section() {
    Diff::new(entry!(
        0x00b1_b000,
        frondengine::build_cross_section_geometry(Ptr, Ptr)
    ))
    .frond_fixture()
    .goes_by_address(&[0x00ec_6054, 0x00ec_62c0, 0x0068_15c0])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        init_world(e);
        let this = block(e, 0x84, &[]);
        let value = geometry(e, 0, if c.word(0) == 0 { 1 } else { 0 }, 0, 2);
        e.mem.set_u32(this, value);
        let value = block(e, 0x10, &[]);
        e.mem.set_u32(this + 4, value);
        let value = heap(e, 0x84, &[]);
        e.mem.set_u32(this + 0x40, value);
        e.mem.set_u32(this + 0x44, 2);
        let guide = guide_with_vertices(e, &[1, 2]);
        e.mem.set_f32(guide + 0x1c, 1.0);
        e.mem.set_u8(guide + 0x20, 0);
        e.mem.set_f32(guide + 0x24, 0.5);
        vec![this, guide]
    })
    .max_cases(2)
    .run()
    .assert_same();
}
