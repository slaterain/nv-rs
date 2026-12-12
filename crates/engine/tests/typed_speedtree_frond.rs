//! SpeedTree frond engine differential tests. Each comparison runs with the main and loader
//! control words unless it supplies one of the fixed rounding cases explicitly.

use engine as _;
use engine_core::prelude::*;

#[path = "speedtree/invalid_parameter_fixture.rs"]
mod invalid_parameter_fixture;
#[path = "speedtree/printf_fixture.rs"]
mod printf_fixture;
#[path = "speedtree/trig_fixture.rs"]
mod trig_fixture;
use engine_core::typed::diff::{Case, Diff, Input, MAIN_THREAD, OTHER_THREADS};
use engine_core::typed::leaf;
use engine_typed::speedtree::{self, frondengine};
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

const NEW: u32 = 0x0040_1000;
const ALLOCATE: u32 = 0x00aa_3e40;
const PROXY_ALLOCATE: u32 = 0x0044_d670;
const SCRIPT: u32 = 0x0310_0000;
/// The thread's data block (`_getptd`'s, through the FLS getter).
const THREAD_DATA: u32 = SCRIPT + 0x800;
/// A format of one `%x` for each argument word.
const ARGUMENTS_FORMAT: u32 = SCRIPT + 0x200;
const SPLINE_CACHE: u32 = 0x011f_8e2c;
const DEFAULT_PROFILE_TEXT: u32 = 0x010a_54f0;
const RANDOM_STATE: u32 = 0x011f_9120;
const RANDOM_TABLE: u32 = 0x011f_8f20;
const ONE: u32 = 0x3f80_0000;
const HALF: u32 = 0x3f00_0000;
const NAN: u32 = 0x7f80_1234;
const IDENTITY: [u32; 9] = [ONE, 0, 0, 0, ONE, 0, 0, 0, ONE];

fn answer(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn words(e: &mut Engine, address: u32, values: &[u32]) {
    for (offset, value) in (0u32..).zip(values) {
        e.mem.set_u32(address + offset * 4, *value);
    }
}

fn block(e: &mut Engine, size: u32, values: &[u32]) -> u32 {
    let at = e.mem.alloc(size);
    words(e, at, values);
    at
}

fn vector(e: &mut Engine, at: u32, stride: u32, length: u32, capacity: u32) -> u32 {
    let proxy = e.call(PROXY_ALLOCATE, &args![1u32, 0u32]).u32();
    e.mem.set_u32(at, proxy);
    e.mem.set_u32(proxy, at);
    let first = if capacity == 0 {
        0
    } else {
        let first = e.call(NEW, &args![stride * capacity]).u32();
        for offset in (0..stride * capacity).step_by(4) {
            e.mem.set_u32(first + offset, 0);
        }
        first
    };
    words(
        e,
        at + 0x0c,
        &[first, first + stride * length, first + stride * capacity],
    );
    first
}

fn vectors(e: &mut Engine, stride: u32, length: u32, capacity: u32) -> (u32, u32) {
    let at = block(e, 0x18, &[]);
    let first = vector(e, at, stride, length, capacity);
    (at, first)
}

fn texture(e: &mut Engine, at: u32, aspect: u32, scale: u32) {
    words(e, at + 0x18, &[0xf, aspect, scale, HALF, ONE]);
}

fn guide(e: &mut Engine, at: u32, vertices: u32, length: u32, area: u32) {
    let points = vector(e, at, 0x38, vertices, vertices);
    for index in 0..vertices {
        let vertex = points + 0x38 * index;
        e.mem.set_f32(vertex, 1.25 * index as f32);
        e.mem
            .set_f32(vertex + 4, index.wrapping_mul(index) as f32 * 0.375);
        let (sin, cos) = (index as f32 * 0.125).sin_cos();
        words(
            e,
            vertex + 0x0c,
            &[
                ONE,
                0,
                0,
                0,
                cos.to_bits(),
                sin.to_bits(),
                0,
                (-sin).to_bits(),
                cos.to_bits(),
            ],
        );
        words(e, vertex + 0x30, &[HALF, index & 1]);
    }
    words(
        e,
        at + 0x18,
        &[length, 0x3f82_3999, 0, 0x3eaa_aaab, area, area, 0, 7],
    );
}

fn frond(e: &mut Engine, count: u32, vertices: u32, textures: u32) -> u32 {
    let at = block(e, 0x84, &[]);
    let guides = vector(e, at + 8, 0x38, count, count);
    for index in 0..count {
        guide(
            e,
            guides + index * 0x38,
            vertices,
            ONE,
            (1.0 + index as f32).to_bits(),
        );
    }
    vector(e, at + 0x20, 0x18, 0, 0);
    let names = vector(e, at + 0x50, 0x2c, textures, textures);
    for index in 0..textures {
        texture(e, names + 0x2c * index, 0x3f8a_e149 + index, ONE);
    }
    words(e, at + 0x38, &[0, 2, 0, 4, 1]);
    words(e, at + 0x68, &[3, ONE, HALF, 0x3e80_0001, HALF, 2, 1]);
    at
}

fn geometry(e: &mut Engine, weight: u32, levels: u16) -> u32 {
    let g = block(e, 0x190, &[]);
    let wind = block(e, 0x40, &[]);
    words(e, wind + 0x28, &[0, 8]);
    e.call(0x00b2_e810, &args![g, wind, 1u32]);
    e.mem.set_u8(g + 8, u8::from(weight != 0));
    if levels != 0 {
        e.call(0x00b2_fb30, &args![g, levels]);
    }
    g
}

const PARSED_NAME: &[u8] = b"foliage/fr.dds";

fn profile(e: &mut Engine, samples: u32) -> u32 {
    let spline = block(e, 0x84, &[HALF, ONE, 0x3e00_0000]);
    for (offset, stride) in [(0x0c, 0x18), (0x24, 0x18), (0x3c, 4), (0x6c, 0x18)] {
        vector(e, spline + offset, stride, 0, 0);
    }
    let table = vector(e, spline + 0x54, 0x18, samples, samples);
    for k in 0..samples {
        let t = k as f32 / 499.0;
        let point = table + 0x18 * k;
        words(e, point, &[t.to_bits(), (t * t).to_bits(), 0, 0, 0, 2]);
    }
    spline
}

fn cache_profile(e: &mut Engine, name: &[u8]) {
    let comparator = block(e, 4, &[]);
    e.call(0x00b3_b770, &args![SPLINE_CACHE, comparator, 0u32]);
    let key = block(e, 0x1c, &[]);
    e.mem.set_cstr(key + 4, name);
    words(e, key + 0x14, &[u32::try_from(name.len()).unwrap(), 0xf]);
    let slot = e.call(0x00b3_9210, &args![SPLINE_CACHE, key]).u32();
    let cached = profile(e, 0);
    e.mem.set_u32(slot, cached);
}

fn stop_at_length_error(e: &mut Engine) {
    e.register(0x00ec_7894, |_, _| panic!("frond vector length error"));
}

fn stop_at_invalid_parameter(e: &mut Engine) {
    invalid_parameter_fixture::install_invalid_parameter(e, |_, _| {
        panic!("checked frond vector access")
    });
}

fn atan2_descriptor(e: &mut Engine) {
    // atan2's descriptor, its handler table and the FXAM class table.
    let descriptor = 0x011c_26a0;
    e.mem.write(descriptor, b"\x05atan2");
    e.mem.write(descriptor + 0xd, &[2, 0x10]);
    words(
        e,
        descriptor + 0x10,
        &[
            0x00ed_7cbc,
            0x00ed_7d38,
            0x00ed_268f,
            0x00ed_7d15,
            0x00ed_7d15,
            0x00ed_7d15,
            0x00ed_268f,
            0x00ed_7d15,
            0x00ed_268d,
            0x00ed_268d,
            0x00ed_26b7,
            0x00ed_268d,
            0x00ed_7d38,
            0x00ed_7d38,
            0x00ed_268f,
            0x00ed_26f6,
        ],
    );
    e.mem.write(
        0x011c_1d1c,
        &[8, 4, 8, 8, 8, 4, 8, 8, 0, 4, 0xc, 8, 0, 4, 0xc, 8],
    );
    e.mem.set_u64(0x011c_1d00, 0xc000_0000_0000_0000);
    e.mem.set_u16(0x011c_1d08, 0xffff);
    e.mem.set_u64(0x011c_1d0a, 0xc90f_daa2_2168_c235);
    e.mem.set_u16(0x011c_1d12, 0x3fff);
}

fn world(e: &mut Engine) {
    e.map(SCRIPT, 0x1000);
    for page in [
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
        0x010a_5000,
        0x011c_1000,
        0x011c_2000,
        0x011f_8000,
        0x0126_f000,
        0x011f_9000,
        0x0127_0000,
    ] {
        e.map(page, 0x1000);
    }
    for (address, value) in [
        (0x0101_1588, 0.5f64),
        (0x0101_2070, 1.0),
        (0x0101_a6b0, -1.0),
        (0x0101_e568, 255.0),
        (0x0102_29b8, 1.0 / 2147483648.0),
        (0x0102_e430, 128.0),
        (0x0104_ed58, 180.0),
        (0x010a_4d90, 180.0 / std::f64::consts::PI),
        (0x010a_57e0, 499.0),
    ] {
        e.mem.set_u64(address, value.to_bits());
    }
    for (address, value) in [
        (0x0101_6248, 0.5f32),
        (0x0101_7130, 100000.0),
        (0x0101_81bc, 0.5),
        (0x010a_54e8, 0.75),
        (0x010a_54ec, 0.0001),
        (0x010a_57dc, 1.0 / 499.0),
        (0x011f_8c9c, 0.375),
    ] {
        e.mem.set_f32(address, value);
    }
    e.mem.set_u32(0x0101_73f0, u32::MAX);
    e.mem.set_cstr(0x0101_73c4, b"vector<T> too long");
    e.mem.set_cstr(DEFAULT_PROFILE_TEXT, b"default");
    e.mem.set_u32(0x0127_0a6c, 1);
    e.mem.set_u8(0x011f_8eb8, 1);
    e.mem.set_u32(0x011f_8e14, 1);
    e.mem.set_u64(RANDOM_STATE, 1.0f64.to_bits());
    for k in 0..128 {
        e.mem.set_f32(RANDOM_TABLE + 4 * k, (k + 1) as f32 / 129.0);
    }
    // The CRT's TLS slot caches FlsGetValue for the thread error block.
    const FLS_GET_VALUE: u32 = SCRIPT + 0xff0;
    e.register(0x00fd_f044, |_, _| answer(FLS_GET_VALUE));
    e.register(FLS_GET_VALUE, |_, _| answer(THREAD_DATA));
    e.register(0x00fd_f094, |_, _| Ret::default());
    e.register(0x00fd_f1dc, |_, _| Ret::default());
    e.register(0x00fd_f100, |_, _| Ret::default());
    // `vsprintf` runs (the CRT's), over the formats the frond engine's errors give: stand-ins for
    // the exe's texts, each formatting its one word (its low half, so a message stays short
    // enough for the string stand-ins below).
    printf_fixture::install_printf(e, THREAD_DATA);
    for format in [0x010a_558c, 0x010a_55ac, 0x010a_55dc] {
        e.mem.set_cstr(format, b"%hx");
    }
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
            answer(a[0])
        });
    }
    e.register(0x00ec_78e0, |_, a| answer(a[0]));
    e.register(0x00ec_7894, |e, a| {
        e.mem.set_u32(SCRIPT + 0x18, a[1]);
        Ret::default()
    });
    trig_fixture::install_trig(e);
    atan2_descriptor(e);
    invalid_parameter_fixture::install_invalid_parameter(e, |e, _| {
        let count = e.mem.u32(SCRIPT + 0x10);
        e.mem.set_u32(SCRIPT + 0x10, count.wrapping_add(1));
        Ret::default()
    });
}

trait Frond {
    fn frond(self) -> Diff;
}

impl Frond for Diff {
    fn frond(self) -> Diff {
        self.family(&speedtree::SPEEDTREE)
            .family(&scene::SCENE)
            .family(&crt::CRT)
            .family(&forms::FORMS)
            .family(&leaf::LEAVES)
            .ignore_calls(&[
                // CRT sqrt's dispatcher and shared math body.
                0x00ed_27c5,
                0x00ec_605d,
                // The Forms string and float-vector members answered in place.
                0x0068_15c0,
                0x0065_de30,
                0x0082_5c00,
                0x0065_f7f0,
                0x0044_a880,
                0x0044_a8c0,
                0x0044_a970,
                0x0044_a9d0,
                0x0044_ab90,
                0x0044_a7b0,
                0x0044_a7d0,
                0x0044_a2c0,
                0x0044_abf0,
            ])
            .max_calls(40_000)
    }
}

#[test]
fn construct_and_destruct() {
    Diff::new(entry!(0x00b1_7fd0, frondengine::construct(Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            if c.word(0) != 0 {
                e.register(ALLOCATE, |e, a| {
                    if a[1] == 0x84 {
                        Ret::default()
                    } else {
                        answer(e.mem.alloc(a[1]))
                    }
                });
            } else {
                cache_profile(e, b"default");
            }
            vec![block(e, 0x84, &[0x6b6b_6b6b; 33])]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b1_81b0, frondengine::destruct(Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            let at = frond(e, c.word(0), 2, c.word(0));
            if c.word(0) != 0 {
                let profile = profile(e, 500);
                e.mem.set_u32(at + 0x40, profile);
            }
            vec![at]
        })
        .run()
        .assert_same();
}

#[test]
fn frond_settings() {
    Diff::new(entry!(0x00b1_8300, frondengine::level(Ptr) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .inputs(&[Input::Of(&[0, 9, u32::MAX])])
        .setup(|e, c| {
            let at = block(e, 0x84, &[]);
            words(e, at + 0x48, &[c.word(0), 0x32]);
            vec![at]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b1_8320, frondengine::enabled(Ptr) -> u8))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .inputs(&[Input::Of(&[0, 1, 0xffff_ff82])])
        .setup(|e, c| {
            let at = block(e, 0x84, &[]);
            words(e, at + 0x48, &[7, c.word(0)]);
            vec![at]
        })
        .run()
        .assert_same();
}

#[test]
fn parse_settings_and_textures() {
    Diff::new(entry!(0x00b1_8340, frondengine::parse(Ptr, Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .control_words(&ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            world(e);
            let at = frond(e, 0, 0, c.word(0).min(2));
            if c.word(0) <= 2 {
                cache_profile(e, PARSED_NAME);
            }
            let mode = c.word(0);
            let mut bytes = Vec::new();
            fn append(bytes: &mut Vec<u8>, values: &[u32]) {
                bytes.extend(values.iter().flat_map(|word| word.to_le_bytes()));
            }
            fn name(bytes: &mut Vec<u8>) {
                append(bytes, &[u32::try_from(PARSED_NAME.len()).unwrap()]);
                bytes.extend_from_slice(PARSED_NAME);
            }
            match mode {
                3 => append(&mut bytes, &[0x9999]),
                4 => append(&mut bytes, &[0x32d0, 1, 0x36b0, 0x9999]),
                _ => {
                    append(&mut bytes, &[0x32ca, 5, 0x32cb, 1, 0x32cc, 3, 0x32cd]);
                    name(&mut bytes);
                    append(&mut bytes, &[0x32ce, 7, 0x32cf]);
                    bytes.push(u8::from(mode != 1));
                    append(
                        &mut bytes,
                        &[
                            0x32d1,
                            6,
                            0x32d2,
                            0x3e80_0001,
                            0x32d3,
                            HALF,
                            0x32d4,
                            0x3f40_0001,
                            0x32d5,
                            NAN,
                            0x36b7,
                            9,
                            0x36b8,
                            2,
                            0x32d0,
                            mode,
                        ],
                    );
                    for _ in 0..mode {
                        append(&mut bytes, &[0x36b0, 0x36b2]);
                        name(&mut bytes);
                        append(
                            &mut bytes,
                            &[
                                0x36b3,
                                0x3f80_0001,
                                0x36b4,
                                HALF,
                                0x36b5,
                                0x3eaa_aaab,
                                0x36b6,
                                0x3f40_0001,
                                0x36b1,
                            ],
                        );
                    }
                    append(&mut bytes, &[0x32c9]);
                }
            }
            let file = block(e, 0x1c, &[]);
            let length = u32::try_from(bytes.len()).unwrap();
            let data = vector(e, file + 4, 1, length, length);
            e.mem.write(data, &bytes);
            vec![at, file]
        })
        .run()
        .assert_same();
}

#[test]
fn formatter_reads_all_argument_words() {
    Diff::new(entry!(0x00b1_8860, frondengine::format_string(Ptr, Ptr, frondengine::FormatArguments) -> Ptr))
.goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Of(&[0, 1, 4, 15])])
        .setup(|e, c| {
            world(e);
            let out = block(e, 0x1c, &[]);
            e.mem
                .set_cstr(ARGUMENTS_FORMAT, "%x ".repeat(c.word(0) as usize).as_bytes());
            let mut arguments = vec![out, ARGUMENTS_FORMAT];
            arguments.extend((0..c.word(0)).map(|k| 10 + k));
            arguments
        })
        .run().assert_same();
}

#[test]
fn guide_and_vertex_lifetime() {
    Diff::new(entry!(0x00b1_88d0, frondengine::begin_guide(Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            vec![frond(e, c.word(0), 2, 0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b1_8970, frondengine::construct_guide(Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .setup(|e, _| {
            world(e);
            vec![block(e, 0x38, &[0x7fff_0000; 14])]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b1_89f0, frondengine::destroy_guide(Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Of(&[0, 2])])
        .setup(|e, c| {
            world(e);
            let at = block(e, 0x38, &[]);
            guide(e, at, c.word(0), ONE, ONE);
            vec![at]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b1_8b20, frondengine::construct_vertex(Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .setup(|e, _| {
            world(e);
            vec![block(e, 0x38, &[0xbb22_eeaa; 14])]
        })
        .run()
        .assert_same();
}

#[test]
fn add_point_keeps_raw_matrix_words_and_quiets_weight() {
    Diff::new(entry!(
        0x00b1_8a60,
        frondengine::add_point(
            Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, f32, u32
        )
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .inputs(&[Input::Of(&[0, 2, 3]), Input::Of(&[NAN, HALF])])
    .setup(|e, c| {
        world(e);
        let guides = u32::from(c.word(0) != 3);
        if guides == 0 {
            stop_at_invalid_parameter(e);
        }
        let at = frond(e, guides, c.word(0), 0);
        let mut arguments = vec![at, NAN, ONE, HALF];
        arguments.extend([NAN, ONE, HALF, 0, ONE, 0, 0, 0, ONE]);
        arguments.extend([c.word(1), 0x0102_0304]);
        arguments
    })
    .expect_stops(|case| case.word(0) == 3)
    .run()
    .assert_same();
}

const ROUNDING_BY_THREAD: [u16; 2] = [MAIN_THREAD, OTHER_THREADS];

#[test]
fn end_guide_rounds_and_selects_texture() {
    for word in ROUNDING_BY_THREAD {
        Diff::new(entry!(0x00b1_8b70, frondengine::end_guide(Ptr, f32)))
            .goes_by_address(LOCKFREE_HELPERS)
            .frond()
            .control_words(&[word])
            .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
            .setup(|e, c| {
                world(e);
                let case = c.word(0);
                if case == 4 {
                    stop_at_invalid_parameter(e);
                    return vec![frond(e, 0, 0, 0), ONE];
                }
                let (guides, vertices, textures, length, scale) = match case {
                    0 => (1, 1, 0, 0x00cd_e378, 0x3e22_abcd),
                    1 => (4, 3, 0, ONE, HALF),
                    2 => (4, 3, 2, ONE, ONE),
                    3 => (3, 3, 3, ONE, HALF),
                    _ => (1, 1, 0, 0x7fc0_1111, NAN),
                };
                let at = frond(e, guides, vertices, textures);
                let last = e.mem.u32(at + 8 + 0x10) - 0x38;
                e.mem.set_u32(last + 0x18, length);
                vec![at, scale]
            })
            .expect_stops(|case| case.word(0) == 4)
            .run()
            .assert_same();
    }
}

#[test]
fn set_profile_releases_previous_owner() {
    Diff::new(entry!(0x00b1_8f60, frondengine::set_profile(Ptr, Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            let at = frond(e, 0, 0, 0);
            let new = block(e, 0x84, &[]);
            let previous = match c.word(0) {
                0 => 0,
                1 => new,
                _ => profile(e, 500),
            };
            e.mem.set_u32(at + 0x40, previous);
            vec![at, new]
        })
        .run()
        .assert_same();
}

#[test]
fn compute_builds_levels_for_blades_and_cross_sections() {
    Diff::new(entry!(0x00b1_8fd0, frondengine::compute(Ptr, Ptr, Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        // The indexed geometry translation lays out the row vector in its own stack frame.
        .translation_calls_plainly(&[0x00b3_2880, 0x00b3_2de0])
        .ignore_calls(&[0x00b3_3bd0, 0x00b3_4d90, 0x00b3_4450, 0x00b1_7f50])
        .local_at(0x00b3_36a0, 0, 0x18)
        .inputs(&[Input::Of(&[0, 1, 7, 8]), Input::Flag])
        .setup(|e, c| {
            world(e);
            let at = frond(e, 2 * c.word(1), 4, 1);
            let g = geometry(e, 0, 0);
            let kind = c.word(0);
            e.mem.set_u32(at + 0x38, if kind == 8 { 0 } else { kind });
            if kind == 8 && c.word(1) != 0 {
                e.mem.set_u32(at + 0x3c, 10_000);
            }
            e.mem.set_u32(at + 0x78, 0);
            vec![at, g, 0]
        })
        .run()
        .assert_same();
}

fn geometry_args(e: &mut Engine, case: &Case) -> Vec<u32> {
    world(e);
    let shape = case.word(0);
    let at = frond(e, 1, if shape >= 3 { 3 } else { 0 }, 0);
    let guide = e.mem.u32(at + 8 + 0x0c);
    if shape != 0 {
        let g = geometry(e, u32::from(shape == 4), 3);
        e.mem.set_u32(at, g);
        if shape == 4 {
            e.mem.set_f32(0x010a_54ec, 2.0);
        }
        if shape == 5 {
            e.mem.set_u32(at + 0x3c, 0);
        }
    }
    if shape >= 2 {
        let lighting = block(e, 0x20, &[]);
        e.mem.set_u32(at + 4, lighting);
    }
    vec![at, guide]
}

#[test]
fn blade_geometry_reaches_first_interior_and_last_pairs() {
    Diff::new(entry!(
        0x00b1_9ad0,
        frondengine::build_blade_geometry(Ptr, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(geometry_args)
    // An empty guide's unsigned length minus one enters the edge pass without coordinates.
    .expect_stops(|case| case.word(0) == 2)
    .run()
    .assert_same();
}

#[test]
fn cross_section_rings_and_length_corrected_uvs() {
    Diff::new(entry!(
        0x00b1_b000,
        frondengine::build_cross_section_geometry(Ptr, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let args = geometry_args(e, c);
        let spline = profile(e, 500);
        e.mem.set_u32(args[0] + 0x40, spline);
        args
    })
    .run()
    .assert_same();
}

#[test]
fn vec3_float_transfers() {
    Diff::new(entry!(0x00b1_ada0, frondengine::construct_vec3(Ptr, f32, f32, f32) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .inputs(&[Input::Of(&[0, NAN, 0x8000_0000])])
        .setup(|e, c| vec![block(e, 12, &[1, 2, 3]), c.word(0), ONE, 1])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00b1_add0,
        frondengine::set_vec3(Ptr, f32, f32, f32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, NAN, 0x8000_0000])])
    .setup(|e, c| vec![block(e, 12, &[1, 2, 3]), ONE, c.word(0), 1])
    .run()
    .assert_same();
}

#[test]
fn rotate_x_uses_both_precisions() {
    Diff::new(entry!(0x00b1_ae00, frondengine::rotate_x(Ptr, f32)))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .control_words(&ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 0x3fc3_61c3, 0x42c7_7031, NAN])])
        .setup(|e, c| {
            world(e);
            let at = block(
                e,
                0x24,
                &[0x3ec7_8b27, HALF, ONE, ONE, 0, HALF, 0, ONE, HALF],
            );
            vec![at, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn blade_strips_use_one_buffer_per_blade() {
    Diff::new(entry!(
        0x00b1_aed0,
        frondengine::add_blade_strips(Ptr, u16, u32, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .inputs(&[Input::Of(&[0, 2, 3]), Input::Of(&[0, 2])])
    .setup(|e, c| {
        world(e);
        let at = frond(e, 1, c.word(0), 0);
        let first = e.mem.u32(at + 8 + 0x0c);
        if c.word(1) != 0 {
            let g = geometry(e, 0, 3);
            e.mem.set_u32(at, g);
        }
        vec![at, c.word(1), 100, first]
    })
    .run()
    .assert_same();
}

#[test]
fn cross_section_strip_reverses_alternate_rows() {
    Diff::new(entry!(
        0x00b1_b960,
        frondengine::add_cross_section_strip(Ptr, u32, u32, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 5]), Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        world(e);
        let at = frond(e, 1, 7, 0);
        let first = e.mem.u32(at + 8 + 0x0c);
        let levels = c.word(0);
        if levels != 0 {
            let g = geometry(e, 0, 5);
            e.mem.set_u32(at, g);
            e.mem.set_u32(at + 0x68, levels);
        }
        vec![at, c.word(1).min(levels.saturating_sub(1)), 0xffc5, first]
    })
    .run()
    .assert_same();
}

#[test]
fn cross_section_strip_saturates_the_index_buffer_size() {
    Diff::new(entry!(
        0x00b1_b960,
        frondengine::add_cross_section_strip(Ptr, u32, u32, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .control_words(&ROUNDING_BY_THREAD)
    .setup(|e, _| {
        world(e);
        let at = frond(e, 1, 1, 0);
        let guide = e.mem.u32(at + 8 + 0x0c);
        let g = geometry(e, 0, 1);
        e.mem.set_u32(at, g);
        e.mem.set_u32(at + 0x68, 1);
        e.mem.set_u32(at + 0x7c, 0);
        e.register(ALLOCATE, |e, a| {
            if a[1] == u32::MAX {
                Ret::default()
            } else {
                answer(e.mem.alloc(a[1]))
            }
        });
        vec![at, 0, 0, guide]
    })
    .run()
    .assert_same();
}

#[test]
fn profile_mirrors_and_rounds_the_sample_parameter() {
    for word in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x00b1_be50,
            frondengine::build_profile(Ptr, Ptr, Ptr, Ptr)
        ))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .control_words(&[word])
        .inputs(&[Input::Of(&[0, 1, 2, 4]), Input::Of(&[ONE, 0x3f82_3999])])
        .setup(|e, c| {
            world(e);
            let at = frond(e, 1, 0, 0);
            let first = e.mem.u32(at + 8 + 0x0c);
            e.mem.set_u32(at + 0x44, c.word(0));
            // One segment computes 0 / 0. An empty sample table returns zero before indexing.
            let spline = profile(e, if c.word(0) == 1 { 0 } else { 500 });
            e.mem.set_u32(at + 0x40, spline);
            e.mem.set_u32(first + 0x1c, c.word(1));
            let (points, _) = vectors(e, 12, 0, 0);
            let (normals, _) = vectors(e, 12, 0, 0);
            vec![at, first, points, normals]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn texture_uv_assignment_optionally_flips_odd_words() {
    Diff::new(entry!(
        0x00b1_c6d0,
        frondengine::set_texture_coords(Ptr, Ptr, u8, Ptr, u8)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .inputs(&[Input::Flag, Input::Of(&[0, 3])])
    .setup(|e, c| {
        world(e);
        let g = geometry(e, 0, 0);
        let coords = block(e, 0x20, &[0, NAN, ONE, HALF, HALF, ONE, 0, HALF]);
        vector(e, g + 0x88, 4, c.word(1) * 3, c.word(1) * 3);
        vector(e, g + 0x100, 4, c.word(1) * 2, c.word(1) * 2);
        vector(e, g + 0x118, 4, c.word(1) * 2, c.word(1) * 2);
        vector(e, g + 0x130, 2, c.word(1), c.word(1));
        vec![0, g, 4, coords, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn spline_assignment_copies_each_vector() {
    Diff::new(entry!(0x00b1_c7a0, frondengine::assign_spline(Ptr, Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            let source = block(e, 0x84, &[NAN, HALF, ONE]);
            let target = block(e, 0x84, &[]);
            for offset in [0x0c, 0x24, 0x3c, 0x54, 0x6c] {
                let size = if offset == 0x3c { 4 } else { 0x18 };
                let first = vector(e, source + offset, size, c.word(0), c.word(0));
                if first != 0 {
                    e.mem.set_u32(first, ONE);
                }
                vector(e, target + offset, size, 1, 2);
            }
            vec![target, source]
        })
        .run()
        .assert_same();
}

#[test]
fn guide_lods_keep_large_guides_and_stop_at_the_budget() {
    Diff::new(entry!(0x00b1_c850, frondengine::build_guide_lods(Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .control_words(&ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            world(e);
            let n = c.word(0);
            let at = frond(e, if n == 0 { 0 } else { 4 }, 2, 1);
            if n == 1 {
                words(e, at + 0x68, &[1, ONE, 0, HALF, HALF]);
            } else if n == 2 {
                words(e, at + 0x68, &[3, 0, 0, 0, 0]);
            } else if n == 3 {
                words(e, at + 0x68, &[4, ONE, 0, 0x3eaa_aaab, HALF]);
            } else if n == 4 {
                words(
                    e,
                    at + 0x68,
                    &[5, 0x3f72_3456, 0x3c01_092a, 0x3e13_7777, 0x3e01_93a8],
                );
                let first = e.mem.u32(at + 8 + 0x0c);
                e.mem.set_f32(first + 0x28, 4.5);
            }
            vec![at]
        })
        .run()
        .assert_same();
}

#[test]
fn construct_texture_empties_only_name() {
    Diff::new(entry!(0x00b1_d100, frondengine::construct_texture(Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .setup(|e, _| {
            world(e);
            vec![block(e, 0x2c, &[0x5555_5555; 11])]
        })
        .run()
        .assert_same();
}

fn assign_args(e: &mut Engine, c: &Case, stride: u32) -> Vec<u32> {
    world(e);
    let case = c.word(0);
    let (length, capacity) = if case == 7 { (0, 0) } else { (2, 4) };
    let (to, _) = vectors(e, stride, length, capacity);
    if case == 0 {
        return vec![to, to];
    }
    let count = case - 1;
    let (from, first) = vectors(e, stride, count, count);
    for offset in (0..count * stride).step_by(4) {
        e.mem
            .set_u32(first + offset, (NAN - 1).wrapping_add(offset));
    }
    vec![to, from]
}

#[test]
fn vector_assign_covers_self_clear_overwrite_extend_reallocate() {
    let inputs = &[Input::Of(&[0, 1, 2, 3, 4, 6, 7])];
    Diff::new(entry!(0x00b1_d130, frondengine::assign_point_vector(Ptr, Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(inputs)
        .setup(|e, c| assign_args(e, c, 0x18))
        .run()
        .assert_same();
    Diff::new(entry!(0x00b1_d5d0, frondengine::assign_float_vector(Ptr, Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(inputs)
        .setup(|e, c| assign_args(e, c, 4))
        .run()
        .assert_same();
}

#[test]
fn vector_construction_and_proxy_lifetime() {
    Diff::new(entry!(0x00b1_d8a0, frondengine::construct_guide_vector(Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            if c.word(0) != 0 {
                e.register(PROXY_ALLOCATE, |_, _| Ret::default());
            }
            vec![block(e, 0x18, &[0x7654_3210; 6])]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b1_e090, frondengine::construct_texture_vector(Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            if c.word(0) != 0 {
                e.register(PROXY_ALLOCATE, |_, _| Ret::default());
            }
            vec![block(e, 0x18, &[0x7654_3210; 6])]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b1_da90, frondengine::destroy_guide_vector(Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Flag])
        .setup(|e, c| guide_vector_args(e, c.word(0), c.word(0)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00b1_df10, frondengine::destroy_lod_vector(Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Flag])
        .setup(|e, c| lod_vector_args(e, c.word(0), c.word(0)))
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00b1_e170,
        frondengine::destroy_texture_vector(Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .inputs(&[Input::Flag])
    .setup(|e, c| texture_vector_args(e, c.word(0), c.word(0)))
    .run()
    .assert_same();
}

fn guide_vector_args(e: &mut Engine, count: u32, capacity: u32) -> Vec<u32> {
    world(e);
    let (at, first) = vectors(e, 0x38, count, capacity);
    for index in 0..count {
        guide(e, first + index * 0x38, 2, ONE, HALF);
    }
    vec![at]
}

fn texture_vector_args(e: &mut Engine, count: u32, capacity: u32) -> Vec<u32> {
    world(e);
    let (at, first) = vectors(e, 0x2c, count, capacity);
    for index in 0..count {
        texture(e, first + index * 0x2c, ONE, HALF);
    }
    vec![at]
}

fn lod_vector_args(e: &mut Engine, count: u32, capacity: u32) -> Vec<u32> {
    world(e);
    let (at, first) = vectors(e, 0x18, count, capacity);
    for index in 0..count {
        let lod = first + index * 0x18;
        let first = vector(e, lod, 0x38, 1, 1);
        guide(e, first, 2, ONE, HALF);
    }
    vec![at]
}

#[test]
fn checked_guide_index() {
    Diff::new(entry!(0x00b1_db00, frondengine::guide_at(Ptr, u32) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            let (at, _) = vectors(e, 0x38, 2, 3);
            vec![at, c.word(0)]
        })
        .run()
        .assert_same();
}

#[derive(Clone, Copy)]
enum Element {
    Guide,
    Vertex,
    Lod,
    Texture,
    FloatVector,
}

impl Element {
    fn size(self) -> u32 {
        match self {
            Self::Guide | Self::Vertex => 0x38,
            Self::Lod | Self::FloatVector => 0x18,
            Self::Texture => 0x2c,
        }
    }

    fn write(self, e: &mut Engine, address: u32) {
        match self {
            Self::Guide => guide(e, address, 2, ONE, HALF),
            Self::Vertex => {
                words(e, address, &[1, NAN, ONE]);
                words(e, address + 0x0c, &IDENTITY);
                words(e, address + 0x30, &[HALF, 2]);
            }
            Self::Lod => {
                let first = vector(e, address, 0x38, 1, 1);
                guide(e, first, 2, HALF, ONE);
            }
            Self::Texture => texture(e, address, HALF, ONE),
            Self::FloatVector => {
                let first = vector(e, address, 4, 2, 2);
                words(e, first, &[HALF, ONE]);
            }
        }
    }

    fn vector(self, e: &mut Engine, count: u32, capacity: u32) -> (u32, u32) {
        let (at, first) = vectors(e, self.size(), count, capacity);
        for index in 0..count {
            self.write(e, first + index * self.size());
        }
        (at, first)
    }
}

fn push_args(e: &mut Engine, c: &Case, element: Element) -> Vec<u32> {
    world(e);
    let count = c.word(0);
    let (at, _) = element.vector(e, count, count + c.word(1));
    let value = block(e, element.size(), &[]);
    element.write(e, value);
    vec![at, value]
}

#[test]
fn push_back_with_and_without_spare_capacity() {
    let inputs = &[Input::Flag, Input::Flag];
    Diff::new(entry!(0x00b1_d980, frondengine::push_vertex(Ptr, Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(inputs)
        .setup(|e, c| push_args(e, c, Element::Vertex))
        .run()
        .assert_same();
    Diff::new(entry!(0x00b1_db40, frondengine::push_guide(Ptr, Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(inputs)
        .setup(|e, c| push_args(e, c, Element::Guide))
        .run()
        .assert_same();
    Diff::new(entry!(0x00b1_df80, frondengine::push_lod(Ptr, Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(inputs)
        .setup(|e, c| push_args(e, c, Element::Lod))
        .run()
        .assert_same();
    Diff::new(entry!(0x00b1_e1e0, frondengine::push_texture(Ptr, Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(inputs)
        .setup(|e, c| push_args(e, c, Element::Texture))
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00b1_e640,
        frondengine::push_float_vector(Ptr, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .inputs(inputs)
    .setup(|e, c| push_args(e, c, Element::FloatVector))
    .run()
    .assert_same();
}

fn insert_args(e: &mut Engine, c: &Case, element: Element) -> Vec<u32> {
    world(e);
    let shape = c.word(0);
    let count = 2 * u32::from(shape >= 2);
    let (at, first) = element.vector(e, count, count + (shape & 1));
    let value = block(e, element.size(), &[]);
    element.write(e, value);
    let out = block(e, 8, &[]);
    let proxy = match shape {
        4 => 0,
        5 => e.mem.u32(at) ^ 1,
        _ => e.mem.u32(at),
    };
    if shape >= 4 {
        stop_at_invalid_parameter(e);
    }
    let position = first + u32::from(count != 0) * element.size();
    vec![at, out, proxy, position, value]
}

#[test]
fn insert_rebases_the_result_iterator() {
    let inputs = &[Input::Of(&[0, 1, 2, 3, 4, 5])];
    Diff::new(entry!(0x00b1_dc50, frondengine::insert_guide(Ptr, Ptr, u32, u32, Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(inputs)
        .setup(|e, c| insert_args(e, c, Element::Guide))
        .expect_stops(|case| case.word(0) >= 4)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b1_e840, frondengine::insert_vertex(Ptr, Ptr, u32, u32, Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(inputs)
        .setup(|e, c| insert_args(e, c, Element::Vertex))
        .expect_stops(|case| case.word(0) >= 4)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b1_f460, frondengine::insert_lod(Ptr, Ptr, u32, u32, Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(inputs)
        .setup(|e, c| insert_args(e, c, Element::Lod))
        .expect_stops(|case| case.word(0) >= 4)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b1_f6d0, frondengine::insert_texture(Ptr, Ptr, u32, u32, Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(inputs)
        .setup(|e, c| insert_args(e, c, Element::Texture))
        .expect_stops(|case| case.word(0) >= 4)
        .run()
        .assert_same();
}

#[test]
fn insert_guide_copies_handles_each_tail_length() {
    Diff::new(entry!(
        0x00b1_ecf0,
        frondengine::insert_guide_copies(Ptr, u32, u32, u32, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(|e, c| {
        world(e);
        let (length, capacity, index, count) = match c.word(0) {
            0 => (0, 0, 0, 0),
            1 => (0, 0, 0, 2),
            2 => (4, 4, 2, 1),
            3 => (4, 8, 3, 2),
            4 => (4, 8, 0, 2),
            6 => (0, 0, 0, 0x0492_4925),
            7 => (4, 8, 2, 2),
            _ => (4, 8, 4, 2),
        };
        if c.word(0) == 6 {
            stop_at_length_error(e);
        }
        let (at, first) = Element::Guide.vector(e, length, capacity);
        let value = block(e, 0x38, &[]);
        guide(e, value, 2, 0x3f82_3999, ONE);
        let proxy = e.mem.u32(at);
        vec![at, proxy, first + index * 0x38, count, value]
    })
    .expect_stops(|c| c.word(0) == 6)
    .run()
    .assert_same();
}

#[test]
fn erase_single_guide() {
    Diff::new(entry!(0x00b1_dd80, frondengine::erase_guide(Ptr, Ptr, u32, u32) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            let (at, first) = Element::Guide.vector(e, 3, 4);
            let out = block(e, 8, &[]);
            vec![at, out, e.mem.u32(at), first + c.word(0) * 0x38]
        })
        .run()
        .assert_same();
}

fn erase_args(e: &mut Engine, c: &Case, element: Element) -> Vec<u32> {
    world(e);
    let (at, first) = element.vector(e, 3, 3);
    let out = block(e, 8, &[]);
    let stride = element.size();
    let proxy = e.mem.u32(at);
    vec![
        at,
        out,
        proxy,
        first + stride,
        proxy,
        first + stride * (1 + c.word(0)),
    ]
}

#[test]
fn erase_empty_partial_and_trailing_ranges() {
    let inputs = &[Input::Of(&[0, 1, 2])];
    Diff::new(entry!(0x00b1_ea20, frondengine::erase_guides(Ptr, Ptr, u32, u32, u32, u32) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(inputs)
        .setup(|e, c| erase_args(e, c, Element::Guide))
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00b1_f800, frondengine::erase_textures(Ptr, Ptr, u32, u32, u32, u32) -> Ptr),
    )
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .inputs(inputs)
    .setup(|e, c| erase_args(e, c, Element::Texture))
    .run()
    .assert_same();
}

#[test]
fn clear_and_tidy_populated_vectors() {
    let inputs = &[Input::Of(&[0, 3])];
    Diff::new(entry!(0x00b1_de20, frondengine::clear_guides(Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(inputs)
        .setup(|e, c| guide_vector_args(e, c.word(0), c.word(0)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00b1_e2f0, frondengine::clear_textures(Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(inputs)
        .setup(|e, c| texture_vector_args(e, c.word(0), c.word(0)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00b1_f650, frondengine::tidy_lod_vector(Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(inputs)
        .setup(|e, c| lod_vector_args(e, c.word(0), c.word(0)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00b1_f9e0, frondengine::tidy_texture_vector(Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(inputs)
        .setup(|e, c| texture_vector_args(e, c.word(0), c.word(0)))
        .run()
        .assert_same();
}

#[test]
fn reserve_textures_resets_all_storage_words() {
    Diff::new(entry!(0x00b1_f920, frondengine::reserve_textures(Ptr, u32) -> bool))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Of(&[0, 1, 3, 0x05d1_745e])])
        .setup(|e, c| {
            world(e);
            if c.word(0) == 0x05d1_745e {
                stop_at_length_error(e);
            }
            vec![block(e, 0x18, &[0, 0, 0, 111, 222, 333]), c.word(0)]
        })
        .expect_stops(|c| c.word(0) == 0x05d1_745e)
        .run()
        .assert_same();
}

#[test]
fn iterator_checks_range_and_counts_signed_distance() {
    Diff::new(entry!(0x00b4_2980, frondengine::construct_guide_iterator(Ptr, u32, Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, c| {
            world(e);
            let (at, first) = vectors(e, 0x38, 2, 3);
            let out = block(e, 8, &[1, 2]);
            match c.word(0) {
                4 => {
                    stop_at_invalid_parameter(e);
                    vec![out, first, 0]
                }
                5 => vec![out, first - 0x38, at],
                offset => vec![out, first + 0x38 * offset, at],
            }
        })
        .expect_stops(|case| case.word(0) == 4)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b1_ff00, frondengine::guide_iterator_distance(Ptr, Ptr) -> i32))
        .goes_by_address(LOCKFREE_HELPERS)
        .frond()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            let (at, base) = vectors(e, 0x38, 2, 3);
            let proxy = e.mem.u32(at);
            let a_proxy = if c.word(1) == 2 { 0 } else { proxy };
            let a = block(e, 8, &[a_proxy, base + 0x38 * c.word(0)]);
            let b = block(e, 8, &[proxy ^ (c.word(1) & 1), base + 0x38]);
            vec![a, b]
        })
        .run()
        .assert_same();
}

#[test]
fn copy_point_range_returns_new_end() {
    Diff::new(
        entry!(0x00b2_3e80, frondengine::copy_point_range(u32, u32, u32, u32, u32, u32) -> u32),
    )
    .goes_by_address(LOCKFREE_HELPERS)
    .frond()
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, c| {
        world(e);
        let inputs = std::array::from_fn::<_, 18, _>(|i| 0x7f80_1234 + u32::try_from(i).unwrap());
        let first = block(e, 0x48, &inputs);
        let dest = block(e, 0x48, &[0x1111_2222; 18]);
        vec![first, first + 0x18 * c.word(0), dest, 0, 0, 0]
    })
    .run()
    .assert_same();
}
