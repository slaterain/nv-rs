//! Differential checks of SpeedTree's container, geometry, branch-info, extents and leaf natives.
//! Fixtures build checked proxies, live strings and nested vectors in guest memory. Parsers and
//! spline construction outside these modules answer synthetic file fields. The functions,
//! the branch maths and the CRT/string natives run on both sides at both thread precisions.

use engine as _;
use engine_core::prelude::*;

#[path = "speedtree/invalid_parameter_fixture.rs"]
mod invalid_parameter_fixture;
#[path = "speedtree/trig_fixture.rs"]
mod trig_fixture;
use engine_core::typed::diff::{Case, Diff, Input, MAIN_THREAD, OTHER_THREADS};
use engine_core::typed::leaf;
use engine_typed::speedtree::{
    self, basic_vectors, billboardleaf, branchinfo, extents, flare_vectors, geometry_storage,
    parts_layout, strip_vectors, texture_vectors,
};
use engine_typed::{crt, forms};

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

const LOG: u32 = 0x0300_0000;
const STATES: &[u32] = &[1, 0, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
const ROUNDING_BY_THREAD: [u16; 2] = [MAIN_THREAD, OTHER_THREADS];
/// `acos`'s x87 body (`00eca228`), which `acos`, a CRT member, reaches plainly in its translation:
/// these tests name the CRT family, so `acos` runs as itself, whose `typed_call!` to the body shows.
const ACOS_BODY: &[u32] = &[0x00ec_a228];
/// Bodies the existing string, word-vector and sqrt natives answer in place.
const IN_PLACE: &[u32] = &[
    0x0044_a2c0,
    0x0044_abf0,
    0x0044_a7b0,
    0x0044_a7d0,
    0x0044_a880,
    0x0044_a8c0,
    0x0044_a970,
    0x0044_a9d0,
    0x0044_ab90,
    0x0068_15c0,
    0x0065_de30,
    0x0082_5c00,
    0x0065_f7f0,
    0x00ed_27c5,
    0x00ec_605d,
];

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}
fn block(e: &mut Engine, size: u32) -> u32 {
    e.mem.alloc(size.max(4))
}
fn words(e: &mut Engine, at: u32, values: &[u32]) {
    for (i, value) in values.iter().enumerate() {
        e.mem.set_u32(at + 4 * i as u32, *value);
    }
}
fn dirty_block(e: &mut Engine, size: u32) -> u32 {
    let at = block(e, size);
    e.mem.write(at, &vec![0x6b; size as usize]);
    at
}

fn world(e: &mut Engine) {
    for page in [
        0x0101_1000,
        0x0101_2000,
        0x0101_3000,
        0x0101_5000,
        0x0101_6000,
        0x0101_7000,
        0x0101_8000,
        0x0101_a000,
        0x0101_e000,
        0x0103_0000,
        0x010a_4000,
        0x010a_5000,
        0x0114_0000,
        0x0117_0000,
        0x011f_6000,
        0x011f_8000,
        0x0127_0000,
        LOG,
    ] {
        e.map(page, 0x1000);
    }
    for (at, value) in [
        (0x0101_2070, 1.0f64),
        (0x0101_2060, 0.0),
        (0x0101_1588, 0.5),
        (0x0101_e568, 255.0),
        (0x0101_a6b0, -1.0),
        (0x0103_0f28, 0.0001),
    ] {
        e.mem.set_u64(at, value.to_bits());
    }
    for (at, value) in [
        (0x0101_7870, 0.3f32),
        (0x0101_8f5c, 30.0),
        (0x0101_7b78, 10.0),
        (0x0101_6248, 0.5),
        (0x0101_622c, 0.25),
        (0x0101_e2bc, 0.1),
        (0x0101_6970, 1.0e30),
        (0x0101_5f5c, -1.0e30),
        (0x0101_6264, 0.75),
        (0x0103_0ff0, 0.125),
    ] {
        e.mem.set_f32(at, value);
    }
    e.mem.set_u32(0x0101_73f0, u32::MAX);
    e.mem.set_cstr(0x0101_73c4, b"vector<T> too long");
    e.mem.set_u32(0x0127_0a6c, 1);
    // Synthetic strings at the error-message addresses exercise construction and throw routing.
    for at in [0x010a_54cc, 0x010a_54a4, 0x010a_5904] {
        e.mem.write(at, b"bad\0");
    }
    e.register(0x0040_1030, |e, a| {
        e.mem.free(a[0]);
        ret(0)
    });
    e.register(0x00aa_3e40, |e, a| ret(e.mem.alloc(a[1].max(4))));
    e.register(0x00aa_4060, |e, a| {
        e.mem.free(a[1]);
        ret(0)
    });
    invalid_parameter_fixture::install_invalid_parameter(e, |e, _| {
        let n = e.mem.u32(LOG);
        e.mem.set_u32(LOG, n + 1);
        ret(0)
    });
    e.register(0x00ec_7894, |_, _| panic!("fixture C++ throw"));
    e.register(0x00ec_78e0, |_, a| ret(a[0]));
    e.mem.set_cstr(0x010a_51e8, b" [");
    e.map(0x0106_3000, 0x1000);
    e.mem.set_cstr(0x0106_3e18, b"]");
    for (address, rhs_is_string) in [(0x00ad_4210, false), (0x00ad_42e0, true)] {
        e.register_double(address, move |e, a| {
            let string_text = |e: &Engine, string| {
                if e.mem.u32(string + 0x18) < 16 {
                    string + 4
                } else {
                    e.mem.u32(string + 4)
                }
            };
            let mut bytes = e.mem.cstr(string_text(e, a[1]));
            let rhs = if rhs_is_string {
                string_text(e, a[2])
            } else {
                a[2]
            };
            bytes.extend(e.mem.cstr(rhs));
            let len = u32::try_from(bytes.len()).unwrap();
            assert!(len < 16);
            e.mem.set_cstr(a[0] + 4, &bytes);
            words(e, a[0] + 0x14, &[len, 15]);
            ret(a[0])
        });
    }
    trig_fixture::install_trig(e);
}

fn element(e: &mut Engine, at: u32, stride: u32, tag: u32) {
    for off in (0..stride).step_by(4) {
        e.mem.set_u32(at + off, 0x3f00_0001 + tag + off);
    }
    if stride == 0x54 {
        e.mem.set_u8(at, tag as u8);
        words(e, at + 0x14, &[0, 0x006b_616f, 0, 0, 0, 3, 15]);
        e.mem.set_u32(at + 0x10, 0x7fa0_1234 + tag);
    }
}
fn vector_at(e: &mut Engine, at: u32, stride: u32, len: u32, cap: u32) -> u32 {
    let proxy = block(e, 4);
    e.mem.set_u32(proxy, at);
    let data = block(e, (cap + 2) * stride);
    for i in 0..cap + 2 {
        element(e, data + i * stride, stride, i + 1);
    }
    words(
        e,
        at,
        &[proxy, 0, 0, data, data + len * stride, data + cap * stride],
    );
    data
}
fn vector(e: &mut Engine, stride: u32, len: u32, cap: u32) -> (u32, u32) {
    let at = block(e, 0x18);
    let data = vector_at(e, at, stride, len, cap);
    (at, data)
}
fn rows(e: &mut Engine, at: u32, len: u32, cap: u32, short: bool) {
    let data = vector_at(e, at, 0x18, len, cap);
    for i in 0..cap + 2 {
        vector_at(e, data + 0x18 * i, if short { 2 } else { 4 }, i % 3, 3);
    }
}
fn iterator(e: &mut Engine, vector: u32, position: u32) -> u32 {
    let at = block(e, 8);
    words(e, at, &[e.mem.u32(vector), position]);
    at
}
fn file(e: &mut Engine) -> u32 {
    let at = block(e, 0x20);
    vector_at(e, at + 4, 1, 8, 12);
    let data = e.mem.u32(at + 0x10);
    e.mem.write(data, &[0, 7, 128, 255, 1, 2, 3, 4]);
    at
}
fn file_bytes(e: &mut Engine, bytes: &[u8]) -> u32 {
    let at = block(e, 0x20);
    let len = u32::try_from(bytes.len()).unwrap();
    let data = vector_at(e, at + 4, 1, len, len);
    e.mem.write(data, bytes);
    at
}

fn append_words(bytes: &mut Vec<u8>, values: &[u32]) {
    bytes.extend(values.iter().flat_map(|word| word.to_le_bytes()));
}

fn branch_file(e: &mut Engine, mode: u32) -> u32 {
    let mut bytes = Vec::new();
    if mode == 10 {
        append_words(&mut bytes, &[0x111]);
    } else {
        append_words(&mut bytes, &[0x3f8]);
        if mode != 11 {
            let tags: &[u32] = if mode == 0 {
                &[0x1770]
            } else {
                &[
                    0x1770, 0x1771, 0x1772, 0x1773, 0x1774, 0x1775, 0x1776, 0x1777, 0x1781,
                ]
            };
            for &tag in tags {
                append_words(&mut bytes, &[tag, 3]);
                bytes.extend_from_slice(b"oak");
            }
            if mode != 0 {
                append_words(&mut bytes, &[0x1778, 9, 0x1779, 8]);
                for tag in 0x177a..=0x177e {
                    append_words(
                        &mut bytes,
                        &[tag, 0x3eaa_aaab + (tag - 0x177a) * 0x0010_0101],
                    );
                }
                append_words(&mut bytes, &[0x177f]);
                bytes.push(u8::from(mode % 2 == 0));
                append_words(&mut bytes, &[0x1780]);
                bytes.push(u8::from(mode % 2 != 0));
            }
        }
        append_words(&mut bytes, &[0x3f9]);
    }
    file_bytes(e, &bytes)
}

fn billboard_file(e: &mut Engine, mode: u32, bits: u32) -> u32 {
    let mut bytes = Vec::new();
    let vec3 = [bits, 0x3f80_0001, 0x8000_0001];
    match mode {
        11 => append_words(&mut bytes, &[0x1b5d]),
        10 => append_words(&mut bytes, &[0x1b61]),
        _ => {
            append_words(&mut bytes, &[0x1b5e, 0xff12_3456, 0, 0x1b5f]);
            bytes.push(7);
            append_words(&mut bytes, &[0x1b60]);
            bytes.push(128);
            append_words(&mut bytes, &[0x1b62]);
            append_words(&mut bytes, &vec3);
            append_words(&mut bytes, &[0x1b63]);
            bytes.push(255);
            append_words(&mut bytes, &[0x1b64]);
            bytes.push(1);
            append_words(&mut bytes, &[0x1b65, 17, 0x1b67]);
            append_words(&mut bytes, &[0x3e7f_0003, bits ^ 0x8000_0000, 0x3f40_0157]);
            append_words(&mut bytes, &[0x1b68, 0x3eaa_aaab, 0x1b5d]);
        }
    }
    file_bytes(e, &bytes)
}

fn geometry(e: &mut Engine, n: u32) -> u32 {
    let at = block(e, 0x190);
    e.call(0x00b2_e810, &args![at, 0u32, 1u32]);
    if n == 0 {
        return at;
    }
    e.call(0x00b2_fb30, &args![at, 2u32]);
    vector_at(e, at + 0x88, 12, if n == 1 { 0 } else { 3 }, 3);
    for level in 0..2u32 {
        for strip in 0..if n == 2 {
            0
        } else if n == 3 {
            1
        } else {
            3
        } {
            let len = if strip == 0 && n % 2 == 0 { 3 } else { 4 };
            let data = block(e, len * 2);
            for i in 0..len {
                e.mem.set_u16(data + 2 * i, (10 * strip + i) as u16);
            }
            e.mem.set_u16(at + 0x26, strip as u16);
            e.call(0x00b2_fdc0, &args![at, level, data, len]);
        }
    }
    at
}

fn spline(e: &mut Engine, populated: bool) -> u32 {
    let spline = block(e, 0x84);
    e.call(0x00b3_7590, &args![spline]);
    if populated {
        let data = block(e, 0x18);
        words(e, data, &[0x3f80_0000, 0x3f00_0000, 0, 0, 0, 2]);
        words(e, spline + 0x60, &[data, data + 0x18, data + 0x18]);
    }
    spline
}

fn cache_spline(e: &mut Engine) {
    const CACHE: u32 = 0x011f_8e2c;
    let comparator = block(e, 4);
    e.call(0x00b3_b770, &args![CACHE, comparator, 0u32]);
    let key = block(e, 0x1c);
    e.mem.set_cstr(key + 4, b"oak");
    words(e, key + 0x14, &[3, 15]);
    let slot = e.call(0x00b3_9210, &args![CACHE, key]).u32();
    let cached = spline(e, true);
    e.mem.set_u32(slot, cached);
}

fn inputs(address: u32, e: &mut Engine, c: &Case) -> Vec<u32> {
    world(e);
    let n = c.word(0);
    let bits = c.words()[1];
    if ([0x00b3_f8e0, 0x00b4_05c0].contains(&address) && n == 9)
        || (address == 0x00b4_03a0 && n == 11)
    {
        e.register(0x00aa_3e40, |_, _| ret(0));
    }
    match address {
        0x00b3_1070 => {
            let g = geometry(e, 0);
            vector_at(e, g + 0x100, 4, 4, 6);
            e.mem.set_u16(g + 0x22, 1);
            let data = vector_at(e, g + 0x130, 1, if n == 2 { 0 } else { 2 }, 3);
            e.mem.set_u8(data + 1, 5);
            let coords = vector_at(e, g + 0x118, 4, if n == 3 { 0 } else { 4 }, 4);
            words(e, coords, &[0, bits, bits, bits]);
            let rect = block(e, 24);
            words(
                e,
                rect,
                &[0x3f80_0001, bits, 0x3eaa_aaab, 0, 0, 0x3e99_999a],
            );
            e.mem.set_u8(0x011f_8b79, (n % 2) as u8);
            vec![g, if n == 0 { 2 } else { 5 }, rect]
        }
        0x00b3_11b0 | 0x00b3_1270 | 0x00b3_1350 | 0x00b3_1ad0 => {
            if n == 0 {
                e.register(0x00aa_3e40, |_, _| ret(0));
            }
            vec![dirty_block(e, 24), n % 4]
        }
        0x00b3_1230 | 0x00b3_19a0 => {
            let stride = if address == 0x00b3_1230 { 4 } else { 24 };
            let (v, _) = vector(e, stride, 3, 4);
            vec![v, n % 6]
        }
        0x00b3_1480 | 0x00b3_1c00 | 0x00b3_19e0 | 0x00b3_2120 => {
            if n == 10 && matches!(address, 0x00b3_19e0 | 0x00b3_2120) {
                e.map(0, 0x1000);
                return vec![0];
            }
            let v = block(e, 24);
            rows(
                e,
                v,
                n % 4,
                4,
                address == 0x00b3_1480 || address == 0x00b3_19e0,
            );
            vec![v]
        }
        0x00b3_14f0 | 0x00b3_1c70 => {
            let short = address == 0x00b3_14f0;
            let v = block(e, 24);
            if n == 10 {
                // Destroying element zero empties the aliased source before the second count.
                rows(e, v, 1, 1, short);
                let other = e.mem.u32(v + 12);
                let first = e.mem.u32(other + 12);
                e.mem.set_u32(other + 16, first + 2 * 24);
                e.register(0x0040_1030, |_, _| ret(0));
                return vec![v, other];
            }
            let other = block(e, 24);
            let (len, cap, source) = match n % 6 {
                0 => (2, 4, 0),
                1 => (3, 4, 1),
                2 => (1, 4, 3),
                3 => (1, 1, 4),
                4 => (0, 0, 3),
                _ => (2, 4, 2),
            };
            rows(e, v, len, cap, short);
            if n == 4 {
                words(e, v + 12, &[0, 0, 0]);
            }
            rows(e, other, source, source + 1, short);
            vec![v, if n == 11 { v } else { other }]
        }
        0x00b2_e330 | 0x00b1_6890 | 0x00b3_e390 => {
            let stride = match address {
                0x00b2_e330 => 4,
                0x00b1_6890 => 24,
                _ => 84,
            };
            let (v, data) = vector(e, stride, 3, 4);
            let it = iterator(e, v, data + stride);
            if n == 3 {
                e.mem.set_u32(it, 0);
                e.map(0, 0x1000);
                words(e, 12, &[data, data + 3 * stride]);
            }
            vec![
                it,
                match n % 4 {
                    0 => 0,
                    1 => 1,
                    2 => u32::MAX,
                    _ => 4,
                },
            ]
        }
        0x00b1_6830 => {
            let (v, data) = vector(e, 4, 3, 4);
            let it = iterator(e, v, data);
            let other = iterator(e, v, data + if n % 2 == 0 { 0 } else { 4 });
            if n == 2 {
                e.mem.set_u32(other, 0);
            }
            if n == 3 {
                e.mem.set_u32(it, 0);
            }
            vec![it, other]
        }
        0x00b2_e250 | 0x00b0_e510 => {
            let stride = if address == 0x00b2_e250 { 84 } else { 1 };
            let (v, data) = vector(e, stride, 4, 6);
            let out = block(e, 8);
            let first = if n == 3 { data - stride } else { data + stride };
            let end = if n % 3 == 0 { first } else { data + 3 * stride };
            vec![v, out, 0, first, 0, end]
        }
        0x00b2_e3f0 | 0x00b2_e500 | 0x00b2_e570 | 0x00b3_e450 | 0x00b3_e4a0 | 0x00b3_e520 => {
            let (_v, data) = vector(e, 84, n % 4, 5);
            let dest = block(e, 84 * 6);
            for i in 0..6 {
                element(e, dest + 84 * i, 84, 20 + i);
            }
            let dest = if n == 4 {
                data + 84
            } else if n == 5
                && address != 0x00b3_e520
                && address != 0x00b2_e3f0
                && address != 0x00b2_e500
            {
                0
            } else {
                dest
            };
            let mut a = vec![
                data,
                data + 84 * (n % 4),
                if address == 0x00b3_e520 {
                    dest + 84 * 3
                } else {
                    dest
                },
            ];
            if matches!(address, 0x00b2_e500 | 0x00b2_e570 | 0x00b3_e520) {
                a.extend([0, 0, 0]);
            }
            if address == 0x00b3_e450 || address == 0x00b3_e4a0 {
                a.push(0);
            }
            a
        }
        0x00b2_e4a0 => vec![if n == 11 { 0x030c_30c4 } else { n % 4 }, 0],
        0x00b2_e680 | 0x00b2_e740 => {
            let a = block(e, 84);
            let b = block(e, 84);
            element(e, a, 84, 1);
            element(e, b, 84, 2);
            e.mem.set_u32(b + 16, bits);
            vec![a, if n % 3 == 0 { a } else { b }]
        }
        0x00b2_e810 => vec![dirty_block(e, 0x190), 0x1234_5678, n],
        0x00b2_e9c0 => {
            let g = geometry(e, n % 6);
            let wind = block(e, 8);
            e.mem.set_u32(g + 12, wind);
            vec![g]
        }
        0x00b2_ed70 => {
            let g = geometry(e, n % 6);
            if n == 6 {
                vector_at(e, g + 0x88, 12, 1, 1);
            }
            if n == 9 || n == 10 {
                // Keep both rows allocated, but shorten the checked vector's logical range.
                let rows = g + if n == 9 { 0x58 } else { 0x40 };
                let first = e.mem.u32(rows + 12);
                e.mem.set_u32(rows + 16, first + 24);
            }
            if n == 11 {
                // The strip pointers still have three entries; only one length is in range.
                let row = e.mem.u32(g + 0x40 + 12);
                let first = e.mem.u32(row + 12);
                e.mem.set_u32(row + 16, first + 2);
            }
            vec![g, n / 6]
        }
        0x00b2_fa30 => {
            let g = geometry(e, 0);
            let data = vector_at(e, g + 0x88, 12, n % 4, 4);
            words(e, data, &[bits, 0xbf80_0000, 0x3f80_0001]);
            let b = block(e, 48);
            e.call(0x00b3_cc30, &args![b]);
            vec![g, b]
        }
        0x00b3_f310 => {
            let at = dirty_block(e, 0x74);
            if n == 2 {
                e.register(0x00aa_3e40, |_, _| ret(0));
            }
            vec![at]
        }
        0x00b3_f620 => {
            let at = block(e, 0x74);
            for i in 0..9 {
                if (n + i) % 3 != 0 {
                    let p = spline(e, i % 2 == 0);
                    e.mem.set_u32(at + 0x50 + 4 * i, p);
                }
            }
            vec![at]
        }
        0x00b3_fc80 | 0x00b3_fcf0 | 0x00b3_fd60 | 0x00b3_fdd0 | 0x00b3_fe40 | 0x00b3_feb0
        | 0x00b3_ff20 | 0x00b3_ff90 | 0x00b4_0000 => {
            let at = block(e, 0x74);
            let offset = 0x50 + 4 * ((address - 0x00b3_fc80) / 0x70);
            let old = spline(e, n % 2 == 0);
            let new = spline(e, false);
            e.mem.set_u32(at + offset, if n == 0 { 0 } else { old });
            vec![
                at,
                match n % 3 {
                    0 => new,
                    1 => old,
                    _ => 0,
                },
            ]
        }
        0x00b3_f8e0 => {
            if n < 9 {
                cache_spline(e);
            }
            vec![branch_file(e, n)]
        }
        0x00b0_e1a0 => {
            let at = block(e, 24);
            let p = block(e, 4);
            e.mem.set_u32(at, if n % 2 == 0 { 0 } else { p });
            vec![at]
        }
        0x00b0_e200 => {
            let (v, _) = vector(e, 1, 3, if n % 2 == 0 { 8 } else { 3 });
            vec![v, n % 6, 0xa5]
        }
        0x00b0_e3e0 | 0x00b0_e600 | 0x00b0_e880 | 0x00b1_56b0 => {
            let stride = match address {
                0x00b0_e3e0 => 1,
                0x00b0_e880 => 28,
                _ => 4,
            };
            let (v, data) = vector(
                e,
                stride,
                if n == 0 { 0 } else { 3 },
                if n % 2 == 0 { 8 } else { 3 },
            );
            let out = block(e, 8);
            let value = block(e, stride);
            element(e, value, stride, 9);
            vec![
                v,
                out,
                if n == 4 { 0 } else { e.mem.u32(v) },
                data + stride * (n % 4).min(if n == 0 { 0 } else { 3 }),
                value,
            ]
        }
        0x00b0_e730 | 0x00b0_e9c0 => {
            let (v, _) = vector(e, 4, 2, 3);
            vec![v, if n == 11 { u32::MAX } else { n % 3 }]
        }
        0x00b0_e7f0 | 0x00b0_ea80 | 0x00b3_db50 => {
            let stride = match address {
                0x00b0_e7f0 => 4,
                0x00b0_ea80 => 28,
                _ => 84,
            };
            let (v, _) = vector(e, stride, n % 4, 4);
            if n == 4 {
                words(e, v + 12, &[0, 0, 0]);
            }
            vec![v]
        }
        0x00b3_c910 | 0x00b3_c930 | 0x00b3_cc30 | 0x00b3_ccb0 | 0x00b3_ccd0 | 0x00b3_cd60
        | 0x00b3_e6c0 => vec![dirty_block(e, 0x80)],
        0x00b3_c9a0 | 0x00b3_caa0 => {
            let a = block(e, 48);
            let b = block(e, 48);
            let out = block(e, 48);
            words(
                e,
                a,
                &[
                    0xbf80_0000,
                    0,
                    0x3f80_0000,
                    0x12345678,
                    0,
                    0,
                    0x3f80_0000,
                    0x4000_0000,
                    0x4040_0000,
                    0,
                    0,
                    0,
                ],
            );
            words(
                e,
                b,
                &[
                    bits,
                    0x3f00_0000,
                    0xc000_0000,
                    0,
                    0,
                    0,
                    bits,
                    0x3f00_0000,
                    0x4080_0000,
                    0,
                    0,
                    0,
                ],
            );
            vec![
                a,
                if n == 1 {
                    a
                } else if n == 2 {
                    b
                } else {
                    out
                },
                b,
            ]
        }
        0x00b3_ce30 => {
            let at = block(e, 0x80);
            e.call(0x00b3_cd60, &args![at]);
            let list = block(e, 16);
            for i in 0..4 {
                let p = block(e, 8);
                e.mem.set_u32(list + 4 * i, p);
            }
            let a = block(e, 8);
            let b = block(e, 8);
            e.mem.set_u32(at + 0x54, a);
            e.mem.set_u32(at + 0x50, b);
            e.mem.set_u32(at + 0x4c, if n % 3 == 0 { 0 } else { list });
            e.mem
                .set_u32(at + 0x44, if n == 4 { u32::MAX } else { n % 4 });
            vec![at]
        }
        0x00b3_f070 => vec![block(e, 0x4c), n % 4],
        0x00b4_0150 => vec![dirty_block(e, 0x4c)],
        0x00b4_02d0 | 0x00b4_03a0 => {
            let a = block(e, 0x4c);
            let b = block(e, 0x4c);
            for at in [a, b] {
                element(e, at, 0x4c, 4);
                e.mem.set_u32(at + 0x44, bits);
            }
            if address == 0x00b4_03a0 {
                vec![a]
            } else {
                vec![a, if n % 2 == 0 { a } else { b }]
            }
        }
        0x00b4_0430 => {
            let a = block(e, 0x4c);
            e.mem
                .set_u32(a + 0x14, 0xff00_0000 | (bits.rotate_left(n) & 0x00ff_ffff));
            let out = dirty_block(e, 12);
            vec![a, if n == 2 { a + 0x14 } else { out }]
        }
        0x00b4_04c0 | 0x00b4_0210 => {
            let a = block(e, 0x4c);
            e.mem.set_u32(a + 0x14, 0xff23_4567);
            e.mem.set_u8(a + 0x18, (n * 23) as u8);
            words(e, a + 4, &[0x3f80_0000, 0x4000_0000, 0x4040_0000]);
            let b = block(e, 12);
            words(e, b, &[bits, 0xbf00_0000, 0x4000_0000]);
            if address == 0x00b4_04c0 {
                vec![a, b, n % 2]
            } else {
                let d = block(e, 12);
                words(e, b, &[0x3f00_0000, 0x3e80_0000, 0]);
                words(e, d, &[0x3f80_0000, 0, 0x3f00_0000]);
                vec![a, b, d, if n == 11 { 0xc04f_cc4f } else { bits }]
            }
        }
        0x00b4_05c0 => {
            vec![billboard_file(e, n, bits)]
        }
        0x00b4_0800 => {
            let f = file(e);
            e.mem.set_u32(f, n);
            vec![f]
        }
        0x00b3_dbd0 | 0x00b1_57e0 | 0x00b1_6070 => {
            let stride = match address {
                0x00b3_dbd0 => 84,
                0x00b1_57e0 => 24,
                _ => 4,
            };
            let (len, cap, pos, count) = match n {
                0 => (0, 0, 0, 0),
                1 => (0, 0, 0, 2),
                2 => (3, 3, 1, 2),
                3 => (3, 9, 2, 3),
                4 => (4, 9, 1, 2),
                5 => (3, 9, 3, 1),
                6 => (3, 9, 0, 1),
                7 => (3, 4, 1, 2),
                8 => (3, 9, 0, u32::MAX),
                9 => (3, 9, 2, 1),
                _ => (3, 9, 1, 1),
            };
            let (v, data) = vector(e, stride, len, cap);
            let data = if n == 1 {
                words(e, v + 12, &[0, 0, 0]);
                0
            } else {
                data
            };
            let value = if n >= 9 {
                data + stride * (n - 9)
            } else {
                let p = block(e, stride);
                element(e, p, stride, 9);
                p
            };
            vec![v, e.mem.u32(v), data + stride * pos, count, value]
        }
        0x00b1_67e0 | 0x00b3_e5b0 => {
            let stride = if address == 0x00b1_67e0 { 4 } else { 84 };
            let dest = block(e, stride * 4);
            let value = block(e, stride);
            element(e, value, stride, 9);
            if address == 0x00b1_67e0 {
                vec![0, dest, n % 4, value]
            } else {
                vec![if n == 5 { 0 } else { dest }, n % 4, value, 0, 0, 0]
            }
        }
        _ => panic!("missing fixture {address:08x}"),
    }
}

trait PartsDiff: Sized {
    fn parts(self, address: u32, floats: bool) -> Self;
}

impl PartsDiff for Diff {
    fn parts(self, address: u32, floats: bool) -> Self {
        self.family(&speedtree::SPEEDTREE)
            .family(&leaf::LEAVES)
            .family(&crt::CRT)
            .family(&forms::FORMS)
            .ignore_calls(IN_PLACE)
            .translation_calls_plainly(ACOS_BODY)
            .max_calls(100_000)
            .max_cases(64)
            .float_sweep(if floats { 8 } else { 0 })
            .inputs(&[
                Input::Of(STATES),
                if floats {
                    Input::F32
                } else {
                    Input::Of(&[0x3eaa_aaab])
                },
            ])
            .expect_stops(move |c| {
                ([0x00b2_e4a0, 0x00b0_e730, 0x00b0_e9c0].contains(&address) && c.word(0) == 11)
                    || ([0x00b3_dbd0, 0x00b1_57e0, 0x00b1_6070].contains(&address)
                        && c.word(0) == 8)
                    || ([0x00b3_f8e0, 0x00b4_05c0].contains(&address) && c.word(0) >= 9)
                    || (address == 0x00b4_03a0 && c.word(0) == 11)
            })
            .setup(move |e, c| inputs(address, e, c))
    }
}

#[test]
fn strip_vectors_remap_texture_coords() {
    Diff::new(entry!(
        0x00b3_1070,
        strip_vectors::remap_texture_coords(Ptr<parts_layout::CIndexedGeometry>, u8, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b3_1070, true)
    .run()
    .assert_same();
}

#[test]
fn strip_vectors_construct_counts() {
    Diff::new(entry!(0x00b3_11b0, strip_vectors::construct_counts(Ptr, u32) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .parts(0x00b3_11b0, false)
        .run()
        .assert_same();
}

#[test]
fn strip_vectors_word_element_at() {
    Diff::new(entry!(
        0x00b3_1230,
        strip_vectors::word_element_at(Ptr<parts_layout::StlVector>, u32) -> u32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b3_1230, false)
    .run()
    .assert_same();
}

#[test]
fn strip_vectors_construct_rows() {
    Diff::new(entry!(
        0x00b3_1270,
        strip_vectors::construct_rows(Ptr<parts_layout::StlVector>) -> Ptr<parts_layout::StlVector>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b3_1270, false)
    .run()
    .assert_same();
}

#[test]
fn strip_vectors_construct_lengths() {
    Diff::new(entry!(0x00b3_1350, strip_vectors::construct_lengths(Ptr, u32) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .parts(0x00b3_1350, false)
        .run()
        .assert_same();
}

#[test]
fn strip_vectors_destroy_lengths() {
    Diff::new(entry!(
        0x00b3_1480,
        strip_vectors::destroy_lengths(Ptr<parts_layout::StlVector>)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b3_1480, false)
    .run()
    .assert_same();
}

#[test]
fn strip_vectors_assign_lengths() {
    Diff::new(entry!(
        0x00b3_14f0,
        strip_vectors::assign_lengths(
            Ptr<parts_layout::StlVector>,
            Ptr<parts_layout::StlVector>,
        ) -> Ptr<parts_layout::StlVector>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b3_14f0, false)
    .run()
    .assert_same();
}

#[test]
fn strip_vectors_row_at() {
    Diff::new(entry!(
        0x00b3_19a0,
        strip_vectors::row_at(Ptr<parts_layout::StlVector>, u32) -> u32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b3_19a0, false)
    .run()
    .assert_same();
}

#[test]
fn strip_vectors_clear_lengths() {
    Diff::new(entry!(
        0x00b3_19e0,
        strip_vectors::clear_lengths(Ptr<parts_layout::StlVector>)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b3_19e0, false)
    .run()
    .assert_same();
}

#[test]
fn strip_vectors_construct_strips() {
    Diff::new(entry!(0x00b3_1ad0, strip_vectors::construct_strips(Ptr, u32) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .parts(0x00b3_1ad0, false)
        .run()
        .assert_same();
}

#[test]
fn strip_vectors_destroy_strips() {
    Diff::new(entry!(
        0x00b3_1c00,
        strip_vectors::destroy_strips(Ptr<parts_layout::StlVector>)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b3_1c00, false)
    .run()
    .assert_same();
}

#[test]
fn strip_vectors_assign_strips() {
    Diff::new(entry!(
        0x00b3_1c70,
        strip_vectors::assign_strips(
            Ptr<parts_layout::StlVector>,
            Ptr<parts_layout::StlVector>,
        ) -> Ptr<parts_layout::StlVector>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b3_1c70, false)
    .run()
    .assert_same();
}

#[test]
fn strip_vectors_clear_strips() {
    Diff::new(entry!(
        0x00b3_2120,
        strip_vectors::clear_strips(Ptr<parts_layout::StlVector>)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b3_2120, false)
    .run()
    .assert_same();
}

#[test]
fn geometry_storage_erase_elements() {
    Diff::new(entry!(
        0x00b2_e250,
        geometry_storage::erase_elements(
            Ptr<parts_layout::StlVector>,
            Ptr,
            u32,
            u32,
            u32,
            u32,
        ) -> Ptr
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b2_e250, false)
    .run()
    .assert_same();
}

#[test]
fn geometry_storage_advance_words() {
    Diff::new(entry!(0x00b2_e330, geometry_storage::advance_words(Ptr, u32) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .parts(0x00b2_e330, false)
        .run()
        .assert_same();
}

#[test]
fn geometry_storage_assign_range() {
    Diff::new(entry!(0x00b2_e3f0, geometry_storage::assign_range(u32, u32, u32) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .parts(0x00b2_e3f0, false)
        .run()
        .assert_same();
}

#[test]
fn geometry_storage_allocate_elements() {
    Diff::new(entry!(0x00b2_e4a0, geometry_storage::allocate_elements(u32, u32) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .parts(0x00b2_e4a0, false)
        .run()
        .assert_same();
}

#[test]
fn geometry_storage_copy_elements() {
    Diff::new(
        entry!(0x00b2_e500, geometry_storage::copy_elements(u32, u32, u32, u32, u32, u32) -> u32),
    )
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b2_e500, false)
    .run()
    .assert_same();
}

#[test]
fn geometry_storage_construct_range() {
    Diff::new(
        entry!(0x00b2_e570, geometry_storage::construct_range(u32, u32, u32, u32, u32, u32) -> u32),
    )
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b2_e570, false)
    .run()
    .assert_same();
}

#[test]
fn geometry_storage_assign_element() {
    Diff::new(entry!(0x00b2_e680, geometry_storage::assign_element(Ptr, Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .parts(0x00b2_e680, true)
        .run()
        .assert_same();
}

#[test]
fn geometry_storage_copy_element() {
    Diff::new(entry!(0x00b2_e740, geometry_storage::copy_leaf_texture(Ptr, Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .parts(0x00b2_e740, true)
        .run()
        .assert_same();
}

#[test]
fn geometry_storage_construct() {
    Diff::new(entry!(
        0x00b2_e810,
        geometry_storage::construct(
            Ptr<parts_layout::CIndexedGeometry>,
            Ptr<parts_layout::CWindEngine>,
            u8,
        ) -> Ptr<parts_layout::CIndexedGeometry>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b2_e810, false)
    .run()
    .assert_same();
}

#[test]
fn geometry_storage_destruct() {
    Diff::new(entry!(
        0x00b2_e9c0,
        geometry_storage::destruct(Ptr<parts_layout::CIndexedGeometry>)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b2_e9c0, false)
    .run()
    .assert_same();
}

#[test]
fn geometry_storage_join_strips() {
    Diff::new(entry!(
        0x00b2_ed70,
        geometry_storage::join_strips(Ptr<parts_layout::CIndexedGeometry>, u8)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b2_ed70, false)
    .run()
    .assert_same();
}

#[test]
fn geometry_storage_compute_extents() {
    Diff::new(entry!(
        0x00b2_fa30,
        geometry_storage::compute_extents(Ptr<parts_layout::CIndexedGeometry>, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b2_fa30, true)
    .run()
    .assert_same();
}

#[test]
fn branchinfo_construct() {
    Diff::new(entry!(
        0x00b3_f310,
        branchinfo::construct(Ptr<branchinfo::SIdvBranchInfo>) -> Ptr<branchinfo::SIdvBranchInfo>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b3_f310, false)
    .run()
    .assert_same();
}

#[test]
fn branchinfo_destructor() {
    Diff::new(entry!(
        0x00b3_f620,
        branchinfo::destructor(Ptr<branchinfo::SIdvBranchInfo>)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b3_f620, false)
    .run()
    .assert_same();
}

#[test]
fn branchinfo_set_disturbance() {
    Diff::new(entry!(
        0x00b3_fc80,
        branchinfo::set_disturbance(Ptr<branchinfo::SIdvBranchInfo>, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b3_fc80, false)
    .run()
    .assert_same();
}

#[test]
fn branchinfo_set_gravity() {
    Diff::new(entry!(
        0x00b3_fcf0,
        branchinfo::set_gravity(Ptr<branchinfo::SIdvBranchInfo>, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b3_fcf0, false)
    .run()
    .assert_same();
}

#[test]
fn branchinfo_set_flexibility() {
    Diff::new(entry!(
        0x00b3_fd60,
        branchinfo::set_flexibility(Ptr<branchinfo::SIdvBranchInfo>, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b3_fd60, false)
    .run()
    .assert_same();
}

#[test]
fn branchinfo_set_flexibility_scale() {
    Diff::new(entry!(
        0x00b3_fdd0,
        branchinfo::set_flexibility_scale(Ptr<branchinfo::SIdvBranchInfo>, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b3_fdd0, false)
    .run()
    .assert_same();
}

#[test]
fn branchinfo_set_length() {
    Diff::new(entry!(
        0x00b3_fe40,
        branchinfo::set_length(Ptr<branchinfo::SIdvBranchInfo>, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b3_fe40, false)
    .run()
    .assert_same();
}

#[test]
fn branchinfo_set_radius() {
    Diff::new(entry!(
        0x00b3_feb0,
        branchinfo::set_radius(Ptr<branchinfo::SIdvBranchInfo>, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b3_feb0, false)
    .run()
    .assert_same();
}

#[test]
fn branchinfo_set_radius_scale() {
    Diff::new(entry!(
        0x00b3_ff20,
        branchinfo::set_radius_scale(Ptr<branchinfo::SIdvBranchInfo>, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b3_ff20, false)
    .run()
    .assert_same();
}

#[test]
fn branchinfo_set_start_angle() {
    Diff::new(entry!(
        0x00b3_ff90,
        branchinfo::set_start_angle(Ptr<branchinfo::SIdvBranchInfo>, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b3_ff90, false)
    .run()
    .assert_same();
}

#[test]
fn branchinfo_set_angle_profile() {
    Diff::new(entry!(
        0x00b4_0000,
        branchinfo::set_angle_profile(Ptr<branchinfo::SIdvBranchInfo>, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b4_0000, false)
    .run()
    .assert_same();
}

#[test]
fn branchinfo_parse() {
    Diff::new(entry!(0x00b3_f8e0, branchinfo::parse(Ptr) -> Ptr<branchinfo::SIdvBranchInfo>))
        .goes_by_address(LOCKFREE_HELPERS)
        .parts(0x00b3_f8e0, false)
        .run()
        .assert_same();
}

#[test]
fn basic_vectors_free_proxy() {
    Diff::new(entry!(0x00b0_e1a0, basic_vectors::free_proxy(Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .parts(0x00b0_e1a0, false)
        .run()
        .assert_same();
}

#[test]
fn basic_vectors_resize_bytes() {
    Diff::new(entry!(
        0x00b0_e200,
        basic_vectors::resize_bytes(Ptr<parts_layout::StlVector>, u32, u8)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b0_e200, false)
    .run()
    .assert_same();
}

#[test]
fn basic_vectors_insert_byte() {
    Diff::new(entry!(
        0x00b0_e3e0,
        basic_vectors::insert_byte(Ptr<parts_layout::StlVector>, Ptr, u32, u32, Ptr) -> Ptr
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b0_e3e0, false)
    .run()
    .assert_same();
}

#[test]
fn basic_vectors_erase_bytes() {
    Diff::new(entry!(
        0x00b0_e510,
        basic_vectors::erase_bytes(Ptr<parts_layout::StlVector>, Ptr, u32, u32, u32, u32) -> Ptr
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b0_e510, false)
    .run()
    .assert_same();
}

#[test]
fn basic_vectors_insert_int() {
    Diff::new(entry!(
        0x00b0_e600,
        basic_vectors::insert_int(Ptr<parts_layout::StlVector>, Ptr, u32, u32, Ptr) -> Ptr
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b0_e600, false)
    .run()
    .assert_same();
}

#[test]
fn basic_vectors_buy_ints() {
    Diff::new(entry!(
        0x00b0_e730,
        basic_vectors::buy_ints(Ptr<parts_layout::StlVector>, u32) -> bool
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b0_e730, false)
    .run()
    .assert_same();
}

#[test]
fn basic_vectors_tidy_ints() {
    Diff::new(entry!(
        0x00b0_e7f0,
        basic_vectors::tidy_ints(Ptr<parts_layout::StlVector>)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b0_e7f0, false)
    .run()
    .assert_same();
}

#[test]
fn basic_vectors_insert_struct() {
    Diff::new(entry!(
        0x00b0_e880,
        basic_vectors::insert_struct(Ptr<parts_layout::StlVector>, Ptr, u32, u32, Ptr) -> Ptr
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b0_e880, false)
    .run()
    .assert_same();
}

#[test]
fn basic_vectors_buy_structs() {
    Diff::new(entry!(
        0x00b0_e9c0,
        basic_vectors::buy_structs(Ptr<parts_layout::StlVector>, u32) -> bool
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b0_e9c0, false)
    .run()
    .assert_same();
}

#[test]
fn basic_vectors_tidy_structs() {
    Diff::new(entry!(
        0x00b0_ea80,
        basic_vectors::tidy_structs(Ptr<parts_layout::StlVector>)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b0_ea80, false)
    .run()
    .assert_same();
}

#[test]
fn extents_construct_vtable() {
    Diff::new(entry!(0x00b3_c910, extents::construct_vtable(Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .parts(0x00b3_c910, false)
        .run()
        .assert_same();
}

#[test]
fn extents_construct_box() {
    Diff::new(entry!(0x00b3_c930, extents::construct_box(Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .parts(0x00b3_c930, false)
        .run()
        .assert_same();
}

#[test]
fn extents_union_boxes() {
    Diff::new(entry!(0x00b3_c9a0, extents::union_boxes(Ptr, Ptr, Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .parts(0x00b3_c9a0, true)
        .run()
        .assert_same();
}

#[test]
fn extents_include_point() {
    Diff::new(entry!(0x00b3_caa0, extents::include_point(Ptr, Ptr, Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .parts(0x00b3_caa0, true)
        .run()
        .assert_same();
}

#[test]
fn extents_reset_box() {
    Diff::new(entry!(0x00b3_cc30, extents::reset_box(Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .parts(0x00b3_cc30, false)
        .run()
        .assert_same();
}

#[test]
fn extents_construct_matrix() {
    Diff::new(entry!(0x00b3_ccb0, extents::construct_matrix(Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .parts(0x00b3_ccb0, false)
        .run()
        .assert_same();
}

#[test]
fn extents_identity() {
    Diff::new(entry!(0x00b3_ccd0, extents::identity(Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .parts(0x00b3_ccd0, false)
        .run()
        .assert_same();
}

#[test]
fn extents_construct_owner() {
    Diff::new(entry!(0x00b3_cd60, extents::construct_owner(Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .parts(0x00b3_cd60, false)
        .run()
        .assert_same();
}

#[test]
fn extents_destroy_owner() {
    Diff::new(entry!(0x00b3_ce30, extents::destroy_owner(Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .parts(0x00b3_ce30, false)
        .run()
        .assert_same();
}

#[test]
fn billboardleaf_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x00b3_f070,
        billboardleaf::scalar_deleting_destructor(
            Ptr<billboardleaf::CBillboardLeaf>,
            u32,
        ) -> Ptr<billboardleaf::CBillboardLeaf>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b3_f070, false)
    .run()
    .assert_same();
}

#[test]
fn billboardleaf_construct() {
    Diff::new(entry!(
        0x00b4_0150,
        billboardleaf::construct(
            Ptr<billboardleaf::CBillboardLeaf>,
        ) -> Ptr<billboardleaf::CBillboardLeaf>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b4_0150, false)
    .run()
    .assert_same();
}

#[test]
fn billboardleaf_adjust_static_lighting() {
    Diff::new(entry!(
        0x00b4_0210,
        billboardleaf::adjust_static_lighting(Ptr<billboardleaf::CBillboardLeaf>, Ptr, Ptr, f32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b4_0210, true)
    .run()
    .assert_same();
}

#[test]
fn billboardleaf_assign() {
    Diff::new(entry!(
        0x00b4_02d0,
        billboardleaf::assign(
            Ptr<billboardleaf::CBillboardLeaf>,
            Ptr<billboardleaf::CBillboardLeaf>,
        ) -> Ptr<billboardleaf::CBillboardLeaf>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b4_02d0, true)
    .run()
    .assert_same();
}

#[test]
fn billboardleaf_clone_leaf() {
    Diff::new(entry!(
        0x00b4_03a0,
        billboardleaf::clone_leaf(
            Ptr<billboardleaf::CBillboardLeaf>,
        ) -> Ptr<billboardleaf::CBillboardLeaf>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b4_03a0, true)
    .run()
    .assert_same();
}

#[test]
fn billboardleaf_get_color() {
    Diff::new(entry!(
        0x00b4_0430,
        billboardleaf::get_color(Ptr<billboardleaf::CBillboardLeaf>, Ptr) -> Ptr
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b4_0430, false)
    .run()
    .assert_same();
}

#[test]
fn billboardleaf_set_color() {
    Diff::new(entry!(
        0x00b4_04c0,
        billboardleaf::set_color(Ptr<billboardleaf::CBillboardLeaf>, Ptr, u8)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b4_04c0, true)
    .run()
    .assert_same();
}

#[test]
fn billboardleaf_parse() {
    Diff::new(entry!(
        0x00b4_05c0,
        billboardleaf::parse(
            Ptr<billboardleaf::CTreeFileAccess>,
        ) -> Ptr<billboardleaf::CBillboardLeaf>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b4_05c0, false)
    .run()
    .assert_same();
}

#[test]
fn billboardleaf_read_byte() {
    Diff::new(entry!(
        0x00b4_0800,
        billboardleaf::read_byte(Ptr<billboardleaf::CTreeFileAccess>) -> u8
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b4_0800, false)
    .run()
    .assert_same();
}

#[test]
fn texture_vectors_tidy() {
    Diff::new(entry!(
        0x00b3_db50,
        texture_vectors::tidy(Ptr<parts_layout::StlVector>)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b3_db50, false)
    .run()
    .assert_same();
}

#[test]
fn texture_vectors_insert() {
    Diff::new(entry!(
        0x00b3_dbd0,
        texture_vectors::insert(Ptr<parts_layout::StlVector>, u32, u32, u32, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b3_dbd0, false)
    .run()
    .assert_same();
}

#[test]
fn texture_vectors_advance() {
    Diff::new(entry!(0x00b3_e390, texture_vectors::advance(Ptr, u32) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .parts(0x00b3_e390, false)
        .run()
        .assert_same();
}

#[test]
fn texture_vectors_copy_head() {
    Diff::new(entry!(0x00b3_e450, texture_vectors::copy_head(u32, u32, u32, u32) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .parts(0x00b3_e450, false)
        .run()
        .assert_same();
}

#[test]
fn texture_vectors_copy_tail() {
    Diff::new(entry!(0x00b3_e4a0, texture_vectors::copy_tail(u32, u32, u32, u32) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .parts(0x00b3_e4a0, false)
        .run()
        .assert_same();
}

#[test]
fn texture_vectors_copy_backward() {
    Diff::new(
        entry!(0x00b3_e520, texture_vectors::copy_backward(u32, u32, u32, u32, u32, u32) -> u32),
    )
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b3_e520, false)
    .run()
    .assert_same();
}

#[test]
fn texture_vectors_fill_elements() {
    Diff::new(entry!(
        0x00b3_e5b0,
        texture_vectors::fill_texture_elements(u32, u32, Ptr, u32, u32, u32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b3_e5b0, false)
    .run()
    .assert_same();
}

#[test]
fn texture_vectors_construct_frame() {
    Diff::new(entry!(0x00b3_e6c0, texture_vectors::construct_frame(Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .parts(0x00b3_e6c0, false)
        .run()
        .assert_same();
}

#[test]
fn flare_vectors_insert_word() {
    Diff::new(entry!(
        0x00b1_56b0,
        flare_vectors::insert_word(Ptr<parts_layout::StlVector>, Ptr, u32, u32, Ptr) -> Ptr
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b1_56b0, false)
    .run()
    .assert_same();
}

#[test]
fn flare_vectors_insert_flares() {
    Diff::new(entry!(
        0x00b1_57e0,
        flare_vectors::insert_flares(Ptr<parts_layout::StlVector>, u32, u32, u32, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b1_57e0, false)
    .run()
    .assert_same();
}

#[test]
fn flare_vectors_insert_words() {
    Diff::new(entry!(
        0x00b1_6070,
        flare_vectors::insert_words(Ptr<parts_layout::StlVector>, u32, u32, u32, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .parts(0x00b1_6070, false)
    .run()
    .assert_same();
}

#[test]
fn flare_vectors_fill_words() {
    Diff::new(entry!(0x00b1_67e0, flare_vectors::fill_words(Ptr, u32, u32, Ptr) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .parts(0x00b1_67e0, false)
        .run()
        .assert_same();
}

#[test]
fn flare_vectors_iterators_differ() {
    Diff::new(entry!(0x00b1_6830, flare_vectors::iterators_differ(Ptr, Ptr) -> bool))
        .goes_by_address(LOCKFREE_HELPERS)
        .parts(0x00b1_6830, false)
        .run()
        .assert_same();
}

#[test]
fn flare_vectors_advance_flares() {
    Diff::new(entry!(0x00b1_6890, flare_vectors::advance_flares(Ptr, u32) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .parts(0x00b1_6890, false)
        .run()
        .assert_same();
}

#[test]
fn rounding_remap_subnormal_product() {
    // With nonzero low = 00100001, main's rounded product gives 00480001; a plain double
    // product gives 00480002. This reaches the remap, the native push and the real vector.
    for control in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x00b3_1070,
            strip_vectors::remap_texture_coords(Ptr<parts_layout::CIndexedGeometry>, u8, Ptr)
        ))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .family(&forms::FORMS)
        .family(&crt::CRT)
        .family(&leaf::LEAVES)
        .ignore_calls(IN_PLACE)
        .control_words(&[control])
        .float_sweep(0)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            world(e);
            let g = geometry(e, 0);
            let indices = vector_at(e, g + 0x130, 1, 1, 1);
            e.mem.set_u8(indices, 5);
            let coords = vector_at(e, g + 0x118, 4, 2, 2);
            words(e, coords, &[0x3f00_0002, 0x3f00_0002]);
            let rect = block(e, 24);
            words(
                e,
                rect,
                &[0x0080_0000, 0x0080_0000, 0x0010_0001, 0, 0, 0x0010_0001],
            );
            e.mem.set_u8(0x011f_8b79, 0);
            vec![g, 5, rect]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn rounding_billboard_lighting_factor() {
    for control in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x00b4_0210,
            billboardleaf::adjust_static_lighting(
                Ptr<billboardleaf::CBillboardLeaf>,
                Ptr,
                Ptr,
                f32,
            )
        ))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .family(&forms::FORMS)
        .family(&crt::CRT)
        .family(&leaf::LEAVES)
        .ignore_calls(IN_PLACE)
        .translation_calls_plainly(ACOS_BODY)
        .control_words(&[control])
        .float_sweep(0)
        .inputs(&[
            Input::Of(&[6, 11, 12]),
            Input::Of(&[0xbfba_c8c5, 0xc04f_cc4f]),
        ])
        .setup(|e, c| {
            let args = inputs(0x00b4_0210, e, c);
            if c.word(0) == 12 {
                // The two unit directions have a dot of 1/2. Rounding acos to f32
                // puts cos just below 1/2 and makes the half-sum's float store visible.
                words(e, args[0] + 4, &[0x3f80_0000, 0, 0]);
                words(e, args[1], &[0; 3]);
                words(e, args[2], &[0x3f00_0000, 0x3f5d_b3d7, 0]);
            }
            args
        })
        .run()
        .assert_same();
    }
}

#[test]
fn rounding_parts_float_stores() {
    // Fixed full-mantissa, subnormal and signalling-NaN operands, under each thread's control
    // word, including the products passed to _ftol2 before they are stored as bytes.
    let functions = [
        entry!(
            0x00b4_0430,
            billboardleaf::get_color(Ptr<billboardleaf::CBillboardLeaf>, Ptr) -> Ptr
        ),
        entry!(
            0x00b4_04c0,
            billboardleaf::set_color(Ptr<billboardleaf::CBillboardLeaf>, Ptr, u8)
        ),
        entry!(
            0x00b4_05c0,
            billboardleaf::parse(
                Ptr<billboardleaf::CTreeFileAccess>,
            ) -> Ptr<billboardleaf::CBillboardLeaf>
        ),
        entry!(
            0x00b4_02d0,
            billboardleaf::assign(
                Ptr<billboardleaf::CBillboardLeaf>,
                Ptr<billboardleaf::CBillboardLeaf>,
            ) -> Ptr<billboardleaf::CBillboardLeaf>
        ),
        entry!(0x00b2_e680,geometry_storage::assign_element(Ptr,Ptr)->Ptr),
        entry!(0x00b2_e740,geometry_storage::copy_leaf_texture(Ptr,Ptr)->Ptr),
        entry!(
            0x00b2_fa30,
            geometry_storage::compute_extents(Ptr<parts_layout::CIndexedGeometry>, Ptr)
        ),
        entry!(0x00b3_c9a0,extents::union_boxes(Ptr,Ptr,Ptr)->Ptr),
        entry!(0x00b3_caa0,extents::include_point(Ptr,Ptr,Ptr)->Ptr),
    ];
    for control in ROUNDING_BY_THREAD {
        for (address, function) in functions {
            Diff::new((address, function))
                .goes_by_address(LOCKFREE_HELPERS)
                .family(&speedtree::SPEEDTREE)
                .family(&forms::FORMS)
                .family(&crt::CRT)
                .family(&leaf::LEAVES)
                .ignore_calls(IN_PLACE)
                .control_words(&[control])
                .float_sweep(0)
                .inputs(&[
                    Input::Of(&[1, 2]),
                    Input::Of(&[0x3eaa_aaab, 0x3f00_0004, 0x0080_0001, 0x7fa1_2345]),
                ])
                .setup(move |e, c| inputs(address, e, c))
                .run()
                .assert_same();
        }
    }
}

#[test]
fn extents_equal_signed_zeros() {
    for (address, function) in [
        entry!(0x00b3_c9a0,extents::union_boxes(Ptr,Ptr,Ptr)->Ptr),
        entry!(0x00b3_caa0,extents::include_point(Ptr,Ptr,Ptr)->Ptr),
    ] {
        Diff::new((address, function))
            .goes_by_address(LOCKFREE_HELPERS)
            .family(&speedtree::SPEEDTREE)
            .family(&leaf::LEAVES)
            .inputs(&[Input::Flag])
            .setup(|e, _| {
                world(e);
                let a = block(e, 48);
                let b = block(e, 48);
                let out = block(e, 48);
                for axis in [0, 4, 8, 24, 28, 32] {
                    e.mem.set_u32(b + axis, 0x8000_0000);
                }
                vec![a, out, b]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn remap_nan_operand_choice() {
    Diff::new(entry!(
        0x00b3_1070,
        strip_vectors::remap_texture_coords(Ptr<parts_layout::CIndexedGeometry>, u8, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .family(&speedtree::SPEEDTREE)
    .family(&forms::FORMS)
    .family(&crt::CRT)
    .family(&leaf::LEAVES)
    .ignore_calls(IN_PLACE)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        world(e);
        let g = geometry(e, 0);
        vector_at(e, g + 0x100, 4, 2, 2);
        let index = vector_at(e, g + 0x130, 1, 1, 1);
        e.mem.set_u8(index, 5);
        let (source, high, low) = match c.word(0) {
            0 => (0x3f00_0000, 0x7fc0_0001, 0x7fa0_0003),
            1 => (0x3f00_0000, 0x7fa0_0001, 0x7fc0_0003),
            2 => (0x7fc0_0001, 0x7fa0_0002, 0),
            _ => (0x7fa0_0001, 0x7fc0_0002, 0),
        };
        let coords = vector_at(e, g + 0x118, 4, 2, 2);
        words(e, coords, &[source, source]);
        let rect = block(e, 24);
        words(e, rect, &[high, high, low, 0, 0, low]);
        e.mem.set_u8(0x011f_8b79, 0);
        vec![g, 5, rect]
    })
    .run()
    .assert_same();
}
