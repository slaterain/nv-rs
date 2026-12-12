//! SpeedTreeRT's tree-file parsers and geometry queries under both x87 control words.

use engine as _;
use engine_core::prelude::*;

#[path = "speedtree/invalid_parameter_fixture.rs"]
mod invalid_parameter_fixture;
#[path = "speedtree/printf_fixture.rs"]
mod printf_fixture;
use engine_core::typed::diff::{Case, Diff, Input, MAIN_THREAD, OTHER_THREADS};
use engine_core::typed::leaf;
use engine_typed::speedtree::speedtreert::CSpeedTreeRT;
use engine_typed::speedtree::{geometry, speedtreert, tree_file, SPEEDTREE};
use engine_typed::{crt, forms, scene};
use std::{cell::RefCell, rc::Rc};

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

const SCENARIOS: &[u32] = &[0, 1, 2, 3];
const DISCRETE_LEAF_LOD: u32 = 0x011f_8b78;
const FLIP_BILLBOARD_V: u32 = 0x011f_8b79;
const CAMERA_DIRECTION: u32 = 0x011f_8eac;
const BILLBOARD_CORNERS: u32 = 0x011f_8d08;
const ALLOCATE: u32 = 0x00aa_3e40;
/// The formats SpeedTree's errors give `IdvFormatString`: `LoadTree`'s file errors and catch
/// blocks, the collision object index and the unknown shadow chunk.
const ERROR_FORMATS: [u32; 9] = [
    0x010a_48f8,
    0x010a_4920,
    0x010a_4a30,
    0x010a_4a6c,
    0x010a_4a8c,
    0x010a_4aac,
    0x010a_4acc,
    0x010a_52c8,
    0x010a_558c,
];
const DEALLOCATE: u32 = 0x00aa_4060;

fn answer(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// `__getptd_noexit` (`00ed1165`, in the crt family) finding `block` in the FLS slot: the getter in
/// the TLS slot (`TlsGetValue`, which `___set_flsgetvalue`, the crt family's, reads) hands it back,
/// and `GetLastError` and `SetLastError` keep the last error. Without a block, `__calloc_crt`
/// (`00ed0d24`) has no memory for a new one, so the thread has no data (0).
fn thread_data(e: &mut Engine, block: u32) {
    const FLS_GETTER: u32 = 0x0e7f_0000;
    e.map(0x011c_1000, 0x1000);
    e.register(0x00fd_f094, |_, _| answer(0));
    e.register(0x00fd_f1dc, |_, _| answer(0));
    e.register(0x00fd_f044, |_, _| answer(FLS_GETTER));
    e.register_double(FLS_GETTER, move |_, _| answer(block));
    if block == 0 {
        e.register(0x00ed_0d24, |_, _| answer(0));
    }
}

fn float(st0: f64) -> Ret {
    Ret {
        st0,
        ..Ret::default()
    }
}

fn double(words: &[u32]) -> f64 {
    f64::from_bits(u64::from(words[0]) | (u64::from(words[1]) << 32))
}

fn words(e: &Engine, at: u32, values: &[u32]) {
    for (offset, value) in (0u32..).zip(values) {
        e.mem.set_u32(at + 4 * offset, *value);
    }
}

fn block(e: &mut Engine, size: u32, values: &[u32]) -> u32 {
    let at = e.mem.alloc(size);
    words(e, at, values);
    at
}

fn vector(e: &mut Engine, at: u32, bytes: u32, spare: u32) -> u32 {
    // Leave storage for a checked access after an invalid-parameter handler returns.
    let first = e.mem.alloc((bytes + spare + 0x54).max(0x54));
    let proxy = block(e, 8, &[at]);
    e.mem.set_u32(at, proxy);
    words(e, at + 0xc, &[first, first + bytes, first + bytes + spare]);
    first
}

fn text(e: &mut Engine, string: u32, bytes: &[u8]) {
    let len = u32::try_from(bytes.len()).unwrap();
    let target = if len < 16 {
        string + 4
    } else {
        e.mem.alloc(len + 1)
    };
    if len >= 16 {
        e.mem.set_u32(string + 4, target);
    }
    e.mem.write(target, bytes);
    e.mem.set_u8(target + len, 0);
    words(e, string + 0x14, &[len, len.max(15)]);
}

fn string_text(e: &Engine, string: u32) -> u32 {
    if e.mem.u32(string + 0x18) < 16 {
        string + 4
    } else {
        e.mem.u32(string + 4)
    }
}

fn tree(e: &mut Engine, levels: u32, lod: f32) -> u32 {
    let tree = e.mem.alloc(0xa0);
    for (offset, size) in [
        (0, 0x200),
        (4, 0x190),
        (8, 0x80),
        (0x14, 0x34),
        (0x30, 4),
        (0x40, 0x1c),
        (0x4c, 0x54),
        (0x50, 0x40),
        (0x58, 0x18),
        (0x5c, 0x80),
        (0x60, 0x190),
    ] {
        let part = e.mem.alloc(size);
        e.mem.set_u32(tree + offset, part);
    }
    let engine = e.mem.u32(tree);
    e.mem.set_f32(engine + 0x14, lod);
    e.mem.set_u32(engine + 0xd8, levels);
    e.mem.set_f32(tree + 0x1c, 0.2);
    e.mem.set_f32(tree + 0x20, 1.5);
    e.mem.set_f32(tree + 0x24, 0.75);
    e.mem.set_f32(tree + 0x28, 0.25);
    e.mem.set_u32(e.mem.u32(tree + 0x30), 1);
    e.mem.set_u8(tree + 0x44, 100);
    e.mem.set_u8(tree + 0x45, 1);
    let embedded = e.mem.u32(tree + 0x4c);
    let coords = e.mem.alloc(0x100);
    words(e, embedded + 8, &[4, coords]);
    words(
        e,
        e.mem.u32(tree + 0x40),
        &[
            0,
            0,
            0,
            3.0f32.to_bits(),
            4.0f32.to_bits(),
            5.0f32.to_bits(),
            6.0f32.to_bits(),
        ],
    );
    tree
}

/// The stand-ins every tree test needs, with `atan2` (`00ec9760`), `pow` (`00ec9ac0`) and `asin`
/// (`00ec9610`), CRT members: a test that has them names no CRT family and goes by address
/// ([`StringFamilies::string_families_by_address`]). See [`world_naming_crt`].
fn world(e: &mut Engine) {
    world_naming_crt(e);
    e.register(0x00ec_9760, |_, a| float(double(a).atan2(double(&a[2..]))));
    e.register(0x00ec_9ac0, |_, a| float(double(a).powf(double(&a[2..]))));
    e.register(0x00ec_9610, |_, a| float(double(a).asin()));
}

/// [`world`] without its CRT stand-ins, for tests that name the CRT family: `atan2`, `pow` and
/// `asin` are members there and run as themselves (`pow` with [`POW_PLAIN`]). A test that reaches
/// `atan2` or `asin` (the azimuth, the leaf geometry and the 360-degree billboards through the
/// camera angles) or needs `pow` rounded (the transition values) has [`world`] and names no CRT
/// family.
fn world_naming_crt(e: &mut Engine) {
    for page in [
        0x0101_1000,
        0x0101_2000,
        0x0101_6000,
        0x0101_7000,
        0x0101_a000,
        0x0101_e000,
        0x0102_3000,
        0x0103_c000,
        0x0106_3000,
        0x010a_4000,
        0x010a_5000,
        0x011a_d000,
        0x011f_8000,
        0x0127_0000,
    ] {
        e.map(page, 0x1000);
    }
    for (at, value) in [
        (0x0101_1588, 0.5),
        (0x0101_1590, 2.0),
        (0x0101_2060, 0.0),
        (0x0101_2070, 1.0),
        (0x0101_a6b0, -1.0),
        (0x0101_e568, 255.0),
        (0x0103_c348, 360.0),
        (0x010a_4d90, f64::from_bits(0x404c_a5dc_2000_0000)),
    ] {
        e.mem.set_f64(at, value);
    }
    e.mem.set_u32(0x0101_73f0, u32::MAX);
    e.mem.set_f32(0x0101_2054, -1.0);
    e.mem.set_f32(0x0101_6248, 0.5);
    e.mem.set_f32(0x0102_3cd8, 255.0);
    e.mem.set_f32(0x011a_d124, 33.0);
    for (at, data) in [
        (0x010a_51c8, &b"bad lod\0"[..]),
        (0x010a_51e8, &b" [\0"[..]),
        (0x0106_3e18, &b"]\0"[..]),
        (0x010a_51ec, &b"end\0"[..]),
        (0x010a_5220, &b"bad wind\0"[..]),
        (0x010a_5238, &b"end\0"[..]),
        (0x010a_5278, &b"bad tex\0"[..]),
        (0x010a_5194, &b"end\0"[..]),
        (0x010a_5300, &b"end\0"[..]),
        (0x010a_535c, &b"bad shape\0"[..]),
        (0x010a_5298, &b"no shapes\0"[..]),
        (0x010a_53c0, &b"no branches\0"[..]),
        (0x010a_5408, &b"no fronds\0"[..]),
    ] {
        e.mem.write(at, data);
    }
    text(e, 0x011f_8ba4, b"");
    for (addr, f) in [
        (
            0x0065_f7a0,
            (|e, a: &[u32]| answer(e.mem.alloc(a[1]))) as AbiFn,
        ),
        (0x0064_df10, |e, a| {
            e.mem.free(a[1]);
            Ret::default()
        }),
        (0x0044_ccd0, |e, a| {
            let bytes = e.mem.bytes(a[2], a[3].min(a[1]));
            e.mem.write(a[0], &bytes);
            answer(a[0])
        }),
        (ALLOCATE, |e, a| answer(e.mem.alloc(a[1].max(1)))),
        (DEALLOCATE, |e, a| {
            e.mem.free(a[1]);
            Ret::default()
        }),
        (0x00ec_78e0, |e, a| {
            words(e, a[0], &[0, 0, 0]);
            answer(a[0])
        }),
        (0x00ac_a270, |e, a| {
            let b = e.mem.bytes(a[1], 0x28);
            e.mem.write(a[0], &b);
            answer(a[0])
        }),
        (0x00ad_4210, |e, a| {
            let mut s = e.mem.cstr(string_text(e, a[1]));
            s.extend(e.mem.cstr(a[2]));
            text(e, a[0], &s);
            answer(a[0])
        }),
        (0x00ad_42e0, |e, a| {
            let mut s = e.mem.cstr(string_text(e, a[1]));
            s.extend(e.mem.cstr(string_text(e, a[2])));
            text(e, a[0], &s);
            answer(a[0])
        }),
        (0x00ec_7894, |_, _| panic!("tree file parse error")),
        (0x0044_d670, |e, _| answer(e.mem.alloc(8))),
    ] {
        e.register(addr, f);
    }
    // The thread's data block at its full size (0x214), so the null `EncodePointer` and
    // `DecodePointer` it caches (+0x1F8, +0x1FC) are its own words.
    let block = e.mem.alloc(0x214);
    thread_data(e, block);
    invalid_parameter_fixture::install_invalid_parameter(e, |_, _| Ret::default());
    // `vsprintf` runs (the CRT's), over formats that are the message itself.
    printf_fixture::install_printf(e, block);
    for format in ERROR_FORMATS {
        e.mem.set_cstr(format, b"error");
    }
    // `strerror` runs as it is: the thread's buffer is there, and the error table (`_sys_nerr`,
    // `_sys_errlist`) has one text.
    let buffer = e.mem.alloc(0x86);
    e.mem.set_u32(block + 0x24, buffer);
    e.map(0x011c_2000, 0x1000);
    e.mem.set_u32(0x011c_2a78, 1);
    e.mem.set_u32(0x011c_29c8, 0x010a_51ec);
}

fn throw_from(e: &mut Engine, address: u32, kind: &[u8]) {
    const THROW_INFO: u32 = 0x010a_5000;
    engine_core::cxx_exception::write_throw_info(e, THROW_INFO, 0, &[kind]);
    const EXCEPTION_WHAT: u32 = 0x0f20_0010;
    e.register(EXCEPTION_WHAT, |_, _| answer(0x010a_51ec));
    let vtable = block(e, 8, &[0, EXCEPTION_WHAT]);
    let object = block(e, 16, &[vtable]);
    e.register_double(address, move |e, _| {
        engine_core::cxx_exception::throw(e, object, THROW_INFO)
    });
}

const OTHER_EXCEPTION_NAME: &[u8] = b".?AVSomeException@@";

// The Forms string members that are answered in place by the existing native implementations.
const STRING_IN_PLACE: &[u32] = &[
    0x0044_a880,
    0x0044_a8c0,
    0x0044_a970,
    0x0044_a9d0,
    0x0044_ab90,
    0x0065_de30,
    0x0082_5c00,
    0x0065_f7f0,
    0x0044_a7b0,
    0x0044_a7d0,
    0x0050_e9c0,
    0x0068_15c0,
];

/// The CRT functions SpeedTree's natives reach through `typed_call!` in the tests that stand in for
/// CRT members ([`world`]) and so name no CRT family: strlen, `_ftol2_sse`, `_errno` and memcpy go
/// by address there. Every one of them has its own Diff in `typed_crt`.
const CRT_BY_ADDRESS: &[u32] = &[
    0x0040_1000,
    0x00ec_9760,
    0x00ec_6130,
    0x00ec_62c0,
    0x00ec_85e3,
    0x00ec_44d0,
];

trait StringFamilies {
    fn string_families(self) -> Diff;

    /// [`StringFamilies::string_families`] without the CRT family, for a test that has [`world`].
    fn string_families_by_address(self) -> Diff;
}

impl StringFamilies for Diff {
    fn string_families(self) -> Diff {
        self.family(&forms::FORMS)
            .family(&crt::CRT)
            .family(&leaf::LEAVES)
            .ignore_calls(STRING_IN_PLACE)
    }

    fn string_families_by_address(self) -> Diff {
        self.family(&forms::FORMS)
            .goes_by_address(CRT_BY_ADDRESS)
            .family(&leaf::LEAVES)
            .ignore_calls(STRING_IN_PLACE)
    }
}

fn file(e: &mut Engine, data: &[u8]) -> u32 {
    let access = e.mem.alloc(0x1c);
    let size = u32::try_from(data.len()).unwrap();
    let first = vector(e, access + 4, size, 0);
    e.mem.write(first, data);
    access
}

fn file_words(e: &mut Engine, data: &[u32]) -> u32 {
    let data: Vec<_> = data.iter().flat_map(|v| v.to_le_bytes()).collect();
    file(e, &data)
}

fn string_chunk(tag: u32, bytes: &[u8], end: u32) -> Vec<u8> {
    let mut data = tag.to_le_bytes().to_vec();
    data.extend(u32::try_from(bytes.len()).unwrap().to_le_bytes());
    data.extend(bytes);
    data.extend(end.to_le_bytes());
    data
}

#[test]
fn lod_chunk() {
    Diff::new(entry!(
        0x00b0_92a0,
        tree_file::parse_lod_info(Ptr<CSpeedTreeRT>, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .string_families()
    .family(&SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        world_naming_crt(e);
        let tree = tree(e, 4, 0.5);
        let data: &[u32] = match c.word(0) {
            0 => &[
                9002,
                3,
                9003,
                0x7f80_1234,
                9004,
                0x007f_ffff,
                9009,
                0x3f00_0100,
                9005,
                9007,
                2,
                9006,
                9001,
            ],
            1 => &[9006],
            _ => &[9002, 3],
        };
        vec![tree, file_words(e, data)]
    })
    .expect_stops(|c| c.word(0) != 0)
    .run()
    .assert_same();
}

#[test]
fn parse_error_lifetime() {
    let setup = |e: &mut Engine, c: &Case, address: u32| {
        world_naming_crt(e);
        let object = e.mem.alloc(0x28);
        let message = e.mem.alloc(0x28);
        text(e, object + 0xc, b"message");
        text(e, message, b"note");
        match address {
            0x00b0_9480 => vec![object, message, c.word(0)],
            0x00b0_9730 => vec![object, c.word(0)],
            0x00b0_9780 => vec![object],
            _ => vec![object, message],
        }
    };
    Diff::new(entry!(0x00b0_9480, tree_file::construct_parse_error(Ptr, Ptr, u32) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .string_families()
        .family(&SPEEDTREE)
        .inputs(&[Input::Of(&[0, 1, 0x100, 0x101])])
        .setup(move |e, c| setup(e, c, 0x00b0_9480))
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_96a0, tree_file::construct_parse_error_base(Ptr, Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .string_families()
        .family(&SPEEDTREE)
        .inputs(&[Input::Of(&[0, 1, 0x100, 0x101])])
        .setup(move |e, c| setup(e, c, 0x00b0_96a0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_9730, tree_file::delete_parse_error_base(Ptr, u32) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .string_families()
        .family(&SPEEDTREE)
        .inputs(&[Input::Of(&[0, 1, 0x100, 0x101])])
        .setup(move |e, c| setup(e, c, 0x00b0_9730))
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00b0_9780,
        tree_file::destroy_parse_error_base(Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .string_families()
    .family(&SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1, 0x100, 0x101])])
    .setup(move |e, c| setup(e, c, 0x00b0_9780))
    .run()
    .assert_same();
    Diff::new(entry!(0x00b0_97b0, tree_file::copy_parse_error(Ptr, Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .string_families()
        .family(&SPEEDTREE)
        .inputs(&[Input::Of(&[0, 1, 0x100, 0x101])])
        .setup(move |e, c| setup(e, c, 0x00b0_97b0))
        .run()
        .assert_same();
}

#[test]
fn wind_chunk() {
    Diff::new(entry!(
        0x00b0_97e0,
        tree_file::parse_wind_info(Ptr<CSpeedTreeRT>, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .string_families()
    .family(&SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        world_naming_crt(e);
        let tree = tree(e, 0, 0.5);
        let data: &[u32] = match c.word(0) {
            0 => &[11002, 6, 11002, u32::MAX, 11001],
            1 => &[11003],
            _ => &[11002, 1],
        };
        vec![tree, file_words(e, data)]
    })
    .expect_stops(|c| c.word(0) != 0)
    .run()
    .assert_same();
}

#[test]
fn embedded_texture_chunk() {
    let allocations = Rc::new(RefCell::new(Vec::new()));
    let recorded_allocations = Rc::clone(&allocations);
    Diff::new(entry!(
        0x00b0_9960,
        tree_file::parse_embedded_tex_coords(Ptr<CSpeedTreeRT>, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .string_families()
    .family(&SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(move |e, c| {
        world_naming_crt(e);
        let tree = tree(e, 0, 0.5);
        let scenario = c.word(0);
        e.mem.set_u8(FLIP_BILLBOARD_V, u8::from(scenario == 1));
        let access = match scenario {
            0 | 1 => {
                e.mem.set_u8(tree + 0x6c, 1);
                let mut data = Vec::new();
                for tag in [10002u32, 10003, 10004] {
                    data.extend([tag, 2]);
                    data.extend((0..16).map(|i| 0x7f80_1234 ^ i));
                }
                let mut bytes: Vec<_> = data.into_iter().flat_map(u32::to_le_bytes).collect();
                bytes.extend(10006u32.to_le_bytes());
                bytes.push(1);
                bytes.extend(10007u32.to_le_bytes());
                bytes.push(0);
                bytes.extend(10001u32.to_le_bytes());
                file(e, &bytes)
            }
            2 => file(e, &string_chunk(10005, b"maps\\b.dds", 10001)),
            3 => file_words(e, &[10002, 0, 10003, u32::MAX, 10004, 0, 10001]),
            4 => file_words(e, &[10009]),
            5 => file_words(e, &[10002, 0]),
            6 => {
                e.register(ALLOCATE, |_, _| answer(0));
                let mut data = 10006u32.to_le_bytes().to_vec();
                data.push(1);
                data.extend(10001u32.to_le_bytes());
                file(e, &data)
            }
            _ => {
                let allocations = Rc::clone(&recorded_allocations);
                let mut first = true;
                e.register_double(ALLOCATE, move |e, a| {
                    allocations.borrow_mut().push(a[1]);
                    if std::mem::take(&mut first) {
                        return answer(e.mem.alloc(0x54));
                    }
                    panic!("oversized embedded texture array");
                });
                file_words(e, &[10002, 0x0800_0000])
            }
        };
        vec![tree, access]
    })
    .expect_stops(|c| matches!(c.word(0), 4 | 5 | 7))
    .run()
    .assert_same();
    let allocations = allocations.borrow();
    assert!(
        !allocations.is_empty(),
        "the overflow allocation must be reached"
    );
    for requests in allocations.chunks(2) {
        assert_eq!(
            requests,
            [0x54, u32::MAX],
            "embedded texture allocation sizes"
        );
    }
}

#[test]
fn filename_strings() {
    let setup = |e: &mut Engine, c: &Case, address: u32| {
        world_naming_crt(e);
        let source = e.mem.alloc(0x1c);
        let out = e.mem.alloc(0x1c);
        let name: &[u8] = match c.word(0) {
            0 => b"map.dds",
            1 => b"dir/map.dds",
            2 => b"dir\\map.dds",
            3 => b"dir/",
            4 => b"",
            _ => b"parent\\another/distant.dds",
        };
        text(e, source, name);
        match address {
            0x00b0_9ef0 => {
                let mut args = vec![out];
                args.extend((0..7).map(|i| e.mem.u32(source + 4 * i)));
                args
            }
            0x00b0_9f70 => vec![source],
            _ => vec![source, out],
        }
    };
    Diff::new(entry!(0x00b0_9ef0, tree_file::construct_filename(Ptr, u32, u32, u32, u32, u32, u32, u32) -> Ptr))
.goes_by_address(LOCKFREE_HELPERS)
    .string_families()
        .family(&SPEEDTREE)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(move |e, c| setup(e, c, 0x00b0_9ef0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_9f70, tree_file::destroy_filename(Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .string_families()
        .family(&SPEEDTREE)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(move |e, c| setup(e, c, 0x00b0_9f70))
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_9f90, tree_file::filename_no_path(Ptr, Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .string_families()
        .family(&SPEEDTREE)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(move |e, c| setup(e, c, 0x00b0_9f90))
        .run()
        .assert_same();
}

#[test]
fn collision_objects() {
    let setup = |e: &mut Engine, c: &Case, address: u32| {
        world_naming_crt(e);
        let tree = tree(e, 0, 0.5);
        let objects = e.mem.u32(tree + 0x58);
        let shapes = vector(e, objects, 0x38, 0);
        words(e, shapes, &[2, 4, 6, 8, 10, 12, 14]);
        words(e, shapes + 0x1c, &[1, 17, 19, 21, 23, 25, 27]);
        let out = e.mem.alloc(0x1c);
        let kind = match c.word(0) {
            0 => {
                e.mem.set_u32(tree + 0x58, 0);
                out
            }
            3 => {
                let alternate = e.mem.alloc(0x18);
                let alternate_shape = vector(e, alternate, 0x1c, 0);
                words(e, alternate_shape, &[1, 21, 22, 23, 24, 25, 26]);
                e.mem.set_u32(shapes, alternate);
                tree + 0x58
            }
            _ => out,
        };
        if address == 0x00b0_a260 {
            vec![tree]
        } else {
            vec![
                tree,
                match c.word(0) {
                    2 => 2,
                    4 => 1,
                    _ => 0,
                },
                kind,
                out + 4,
                out + 0x10,
            ]
        }
    };
    Diff::new(entry!(
        0x00b0_a260,
        tree_file::collision_object_count(Ptr<CSpeedTreeRT>) -> i32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .string_families()
    .family(&SPEEDTREE)
    .inputs(&[Input::Of(SCENARIOS)])
    .setup(move |e, c| setup(e, c, 0x00b0_a260))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b0_a2a0,
        tree_file::get_collision_object(Ptr<CSpeedTreeRT>, u32, u32, u32, u32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .string_families()
    .family(&SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(move |e, c| setup(e, c, 0x00b0_a2a0))
    .run()
    .assert_same();
}

#[test]
fn collision_chunk() {
    Diff::new(entry!(
        0x00b0_a490,
        tree_file::parse_collision_objects(Ptr<CSpeedTreeRT>, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .string_families()
    .family(&SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        world_naming_crt(e);
        let tree = tree(e, 0, 0.5);
        let data = match c.word(0) {
            0 => {
                let mut data = Vec::new();
                for kind in 0..3 {
                    data.push(12002 + kind);
                    data.extend((0..4 + kind).map(|i| 0x3f00_0000 + i));
                }
                data.push(12001);
                data
            }
            1 => vec![12005],
            2 => vec![12002, 0, 0, 0, 0],
            _ => {
                e.register(ALLOCATE, |_, _| answer(0));
                vec![12005]
            }
        };
        vec![tree, file_words(e, &data)]
    })
    .expect_stops(|c| c.word(0) != 0)
    .run()
    .assert_same();
}

#[test]
fn shape_vectors() {
    let setup = |e: &mut Engine, c: &Case, address: u32| {
        world(e);
        let object = e.mem.alloc(0x18);
        match c.word(0) {
            1 => {
                vector(e, object, 0x38, 0);
            }
            2 => {
                vector(e, object, 0x1c, 0x1c);
            }
            3 => {
                let first = vector(e, object, 0, 0);
                e.mem.set_u32(object + 0xc, first + 0x1c);
                invalid_parameter_fixture::install_invalid_parameter(e, move |e, _| {
                    // The invalid range must be diagnosed before the insert uses the storage.
                    e.mem.set_u32(object + 0xc, first);
                    Ret::default()
                });
                e.register(0x0044_d670, |_, _| answer(0));
            }
            _ => {}
        }
        if address == 0x00b0_e090 {
            if c.word(0) == 0 {
                e.call(0x00b0_dfb0, &args![object]);
            }
            let shape = block(e, 0x1c, &[2, 1, 2, 3, 4, 5, 6]);
            vec![object, shape]
        } else {
            vec![object]
        }
    };
    Diff::new(entry!(0x00b0_dc10, tree_file::clear_byte_vector(Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&SPEEDTREE)
        .inputs(&[Input::Of(SCENARIOS)])
        .setup(move |e, c| setup(e, c, 0x00b0_dc10))
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_dfb0, tree_file::construct_collision_shapes(Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&SPEEDTREE)
        .inputs(&[Input::Of(SCENARIOS)])
        .setup(move |e, c| setup(e, c, 0x00b0_dfb0))
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00b0_e090,
        tree_file::push_collision_shape(Ptr, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .family(&SPEEDTREE)
    .inputs(&[Input::Of(SCENARIOS)])
    .setup(move |e, c| setup(e, c, 0x00b0_e090))
    .run()
    .assert_same();
}

#[test]
fn checked_iterators() {
    let setup = |e: &mut Engine, c: &Case| {
        world(e);
        let v = e.mem.alloc(0x18);
        let first = vector(e, v, 0x38, 0);
        let proxy = e.mem.u32(v);
        let iterator = if c.word(0) == 3 {
            e.map(0, 0x1000);
            block(e, 8, &[0, first])
        } else {
            block(
                e,
                8,
                &[
                    u32::from(c.word(0) != 2) * proxy,
                    first + 0x38 * u32::from(c.word(0) == 1),
                ],
            )
        };
        if c.word(0) == 2 {
            invalid_parameter_fixture::install_invalid_parameter(e, move |e, _| {
                e.mem.set_u32(iterator, proxy);
                Ret::default()
            });
        }
        vec![iterator]
    };
    Diff::new(entry!(0x00b0_eb30, tree_file::advance_shape_iterator(Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&SPEEDTREE)
        .inputs(&[Input::Of(SCENARIOS)])
        .setup(setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_ebb0, tree_file::dereference_iterator(Ptr) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&SPEEDTREE)
        .inputs(&[Input::Of(SCENARIOS)])
        .setup(setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_ec20, tree_file::advance_word_iterator(Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&SPEEDTREE)
        .inputs(&[Input::Of(SCENARIOS)])
        .setup(setup)
        .run()
        .assert_same();
}

fn indexed(e: &mut Engine, geometry: u32) {
    e.mem.set_u16(geometry + 0x20, 4);
    for (offset, stride) in [
        (0x70, 4),
        (0x88, 4),
        (0xb8, 4),
        (0xd0, 4),
        (0xe8, 4),
        (0x100, 4),
        (0x148, 4),
        (0x160, 4),
        (0x178, 1),
    ] {
        let start = vector(e, geometry + offset, 6 * stride, 0);
        e.mem.set_u32(start, offset);
    }
    let counts = vector(e, geometry + 0x40, 4 * 0x18, 0);
    let strips = vector(e, geometry + 0x58, 4 * 0x18, 0);
    for level in 0..4 {
        let lengths = vector(e, counts + level * 0x18, 4, 0);
        let pointers = vector(e, strips + level * 0x18, 8, 0);
        e.mem.set_u32(pointers, lengths);
    }
}

#[test]
fn indexed_geometry_vectors() {
    let setup = |e: &mut Engine, c: &Case| {
        world(e);
        let object = e.mem.alloc(0x190);
        if c.word(0) == 1 {
            indexed(e, object);
        }
        vec![object]
    };
    Diff::new(entry!(0x00b0_b4b0, geometry::first_color(Ptr) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&SPEEDTREE)
        .inputs(&[Input::Flag])
        .setup(setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_b530, geometry::first_coord(Ptr) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&SPEEDTREE)
        .inputs(&[Input::Flag])
        .setup(setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_b5b0, geometry::first_normal(Ptr) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&SPEEDTREE)
        .inputs(&[Input::Flag])
        .setup(setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_b630, geometry::first_binormal(Ptr) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&SPEEDTREE)
        .inputs(&[Input::Flag])
        .setup(setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_b6b0, geometry::first_tangent(Ptr) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&SPEEDTREE)
        .inputs(&[Input::Flag])
        .setup(setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_b730, geometry::first_tex_coord(Ptr) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&SPEEDTREE)
        .inputs(&[Input::Flag])
        .setup(setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_b7b0, geometry::first_second_tex_coord(Ptr) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&SPEEDTREE)
        .inputs(&[Input::Flag])
        .setup(setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_b830, geometry::first_wind_weight(Ptr) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&SPEEDTREE)
        .inputs(&[Input::Flag])
        .setup(setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_b8b0, geometry::first_wind_matrix_index(Ptr) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&SPEEDTREE)
        .inputs(&[Input::Flag])
        .setup(setup)
        .run()
        .assert_same();
}

#[test]
fn strip_queries() {
    let setup = |e: &mut Engine, c: &Case| {
        world(e);
        let object = e.mem.alloc(0x190);
        indexed(e, object);
        let counts = e.mem.u32(object + 0x4c);
        e.mem
            .set_u32(counts + 0x18 + 0x10, e.mem.u32(counts + 0x18 + 0xc));
        let level = if c.word(0) == 5 {
            let lengths = object + 0x40;
            e.mem.set_u32(lengths + 0x10, counts);
            let calls = e.mem.alloc(4);
            let first = e.mem.u32(counts + 0xc);
            invalid_parameter_fixture::install_invalid_parameter(e, move |e, _| {
                let count = e.mem.u32(calls) + 1;
                e.mem.set_u32(calls, count);
                if count == 2 {
                    e.mem.set_u32(counts + 0x10, first);
                }
                Ret::default()
            });
            0
        } else {
            c.word(0)
        };
        vec![object, level]
    };
    Diff::new(entry!(0x00b0_a9a0, geometry::strip_count(Ptr, u16) -> u16))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&SPEEDTREE)
        .inputs(&[Input::Of(&[0, 1, 2, 4, u32::MAX, 5])])
        .setup(setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_aa20, geometry::first_strip_length(Ptr, u16) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&SPEEDTREE)
        .inputs(&[Input::Of(&[0, 1, 2, 4, u32::MAX, 5])])
        .setup(setup)
        .run()
        .assert_same();
}

fn geometry_fixture(e: &mut Engine, c: &Case, world: fn(&mut Engine)) -> (u32, u32) {
    world(e);
    let case = c.word(0);
    let lod = match case % 5 {
        0 => 0.5,
        1 => 0.0,
        2 => 0.2,
        3 => 1.0,
        _ => 0.8,
    };
    let tree = tree(e, if case == 10 { 0 } else { 4 }, lod);
    e.mem.set_u32(e.mem.u32(tree) + 0x78, 4);
    let leaf = e.mem.u32(tree + 8);
    let records = e.mem.alloc(4 * 0x44);
    let origins = block(e, 12, &[0.25f32, 0.125, -0.5].map(f32::to_bits));
    let dimensions = block(e, 12, &[2.0f32, 3.0, 0.5].map(f32::to_bits));
    let time_offsets = block(e, 4, &[0]);
    let vertex_table = e.mem.alloc(4 * 4);
    words(
        e,
        leaf + 4,
        &[e.mem.u32(tree + 0x50), 1, time_offsets, vertex_table],
    );
    words(e, leaf + 0x1c, &[1, dimensions, origins, 4, records]);
    for level in 0..4 {
        let vertices = block(e, 0x80, &[0x6b6b_6b6b; 0x80 / 4]);
        e.mem.set_u32(vertex_table + level * 4, vertices);
        let record = records + level * 0x44;
        words(e, record, &[0, 0, level, 0x3f80_0000]);
        e.mem.set_u8(record + 0x3c, u8::from(level == 2));
    }
    for offset in [4, 0x60] {
        let geometry = e.mem.u32(tree + offset);
        indexed(e, geometry);
    }
    e.mem.set_u16(tree + 0x64, 4);
    e.mem
        .set_u32(tree + 0x18, [1, 2, 3][usize::try_from(case % 3).unwrap()]);
    e.mem.set_u8(DISCRETE_LEAF_LOD, u8::from(case != 0));
    e.mem.set_u8(tree + 0x6d, u8::from(case % 2 == 1));
    e.mem.set_u16(tree + 0x54, if case == 5 { 0 } else { 4 });
    words(
        e,
        CAMERA_DIRECTION,
        &[
            1.0f32.to_bits(),
            if case == 6 {
                0.5f32.to_bits()
            } else {
                (-0.5f32).to_bits()
            },
            0.25f32.to_bits(),
        ],
    );
    words(
        e,
        BILLBOARD_CORNERS,
        &[
            -1.0f32, 0.25, 0.0, 1.0, -0.25, 1.0, -1.0, 0.25, 1.0, 1.0, -0.25, 0.0,
        ]
        .map(f32::to_bits),
    );
    let out = block(e, 0x140, &[0x6b6b_6b6b; 0x140 / 4]);
    (tree, out)
}

/// What the crt family's `pow` reaches plainly in its translation: its x87 body, its integer test and
/// its two-argument error handler. The discrete levels' and the billboards' transition values reach
/// `pow`.
const POW_PLAIN: [u32; 3] = [0x00ec_9b5d, 0x00ec_9d22, 0x00ed_2720];

const GEOMETRY_CASES: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14];

#[test]
fn branch_and_frond_geometry() {
    let setup = |e: &mut Engine, c: &Case| {
        let (tree, out) = geometry_fixture(e, c, world_naming_crt);
        if c.word(0) == 5 {
            e.mem.set_u32(tree + 4, 0);
            e.mem.set_u32(tree + 0x60, 0);
        }
        vec![tree, out, if c.word(0) == 4 { u32::MAX } else { 0 }]
    };
    Diff::new(entry!(
        0x00b0_b1d0,
        geometry::get_branch_geometry(Ptr<CSpeedTreeRT>, u32, u16)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .string_families()
    .translation_calls_plainly(&POW_PLAIN)
    .family(&SPEEDTREE)
    .family(&scene::SCENE)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(setup)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b0_b920,
        geometry::get_frond_geometry(Ptr<CSpeedTreeRT>, u32, u16)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .string_families()
    .translation_calls_plainly(&POW_PLAIN)
    .family(&SPEEDTREE)
    .family(&scene::SCENE)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(setup)
    .run()
    .assert_same();
}

#[test]
fn leaf_geometry_queries() {
    Diff::new(entry!(
        0x00b0_ad00,
        geometry::get_leaf_geometry_at_lod(Ptr<CSpeedTreeRT>, u32, f32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .string_families_by_address()
    .family(&SPEEDTREE)
    .family(&scene::SCENE)
    .inputs(&[Input::Of(GEOMETRY_CASES)])
    .setup(|e, c| {
        let (tree, out) = geometry_fixture(e, c, world);
        let lod: f32 = match c.word(0) {
            1 => 0.0,
            2 | 12 => 0.2,
            3 => 0.8,
            5 => -1.25,
            6 => 1.0,
            7 => f32::from_bits(0x7f80_1234),
            9 => 0.0,
            _ => 0.5,
        };
        vec![tree, out, lod.to_bits()]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b0_bc00,
        geometry::get_leaf_geometry(Ptr<CSpeedTreeRT>, u32, u16)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .string_families_by_address()
    .family(&SPEEDTREE)
    .family(&scene::SCENE)
    .inputs(&[Input::Of(GEOMETRY_CASES)])
    .setup(|e, c| {
        let (tree, out) = geometry_fixture(e, c, world);
        if c.word(0) == 12 {
            // Method 1 with four leaf levels blends levels 3 and 4 when billboards are on.
            e.mem.set_f32(e.mem.u32(tree) + 0x14, 0.2);
        }
        vec![tree, out, if c.word(0) < 2 { c.word(0) } else { u32::MAX }]
    })
    .run()
    .assert_same();
}

#[test]
fn geometry_flags() {
    Diff::new(entry!(
        0x00b0_ab20,
        geometry::get_geometry(Ptr<CSpeedTreeRT>, u32, u32, i16, i16, i16)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .string_families_by_address()
    .family(&SPEEDTREE)
    .family(&scene::SCENE)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, c| {
        let (tree, out) = geometry_fixture(e, c, world);
        e.mem.set_u8(tree + 0x6c, u8::from(c.word(0) >= 2));
        let case = c.word(0);
        match case {
            4 => throw_from(e, 0x00ec_9760, OTHER_EXCEPTION_NAME),
            6 => throw_from(e, 0x00ec_9760, STD_EXCEPTION_NAME),
            _ => {}
        }
        let flags = [0, 0xf, 8, 0x18, 4, 7, 4][usize::try_from(case).unwrap()];
        let level = if case == 5 { 0xffff } else { 0 };
        vec![tree, out, flags, level, level, level]
    })
    .run()
    .assert_same();
}

#[test]
fn billboard_records() {
    let setup = |e: &mut Engine, c: &Case, address: u32| {
        // The 360-degree billboards reach `atan2` through the camera angles; the billboard geometry
        // doesn't, and names the CRT family.
        let reaches_atan2 = address == 0x00b0_c050;
        let world = if reaches_atan2 {
            world
        } else {
            world_naming_crt
        };
        let (tree, out) = geometry_fixture(e, c, world);
        let current = e.mem.u32(tree) + 0x14;
        if c.word(0) >= 5 {
            e.mem.set_f32(current, 0.0);
        }
        if c.word(0) == 7 {
            e.mem.set_u32(tree + 0x4c, 0);
        }
        if c.word(0) == 9 {
            e.mem.set_u8(tree + 0x44, 255);
        }
        if c.word(0) == 11 {
            e.mem.set_f32(tree + 0x28, 1.0);
        }
        if c.word(0) == 12 {
            e.mem.set_f32(current, 0.2);
        }
        if c.word(0) == 13 {
            e.mem.set_f32(current, -0.25);
        }
        if c.word(0) == 14 {
            e.mem.set_u16(tree + 0x54, 1);
        }
        if c.word(0) == 15 {
            // An azimuth beyond one turn makes the reversed level wrap more than once.
            e.mem.set_u16(tree + 0x54, 2);
            if reaches_atan2 {
                e.register(0x00ec_9760, |_, _| float(12.0 * std::f64::consts::PI));
            }
        }
        if address == 0x00b0_c050 {
            vec![tree, out, if c.word(0) >= 8 { 0x20 } else { 0 }]
        } else {
            vec![tree, out]
        }
    };
    Diff::new(entry!(
        0x00b0_c050,
        geometry::get_billboards_360(Ptr<CSpeedTreeRT>, u32, u32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .string_families_by_address()
    .family(&SPEEDTREE)
    .family(&scene::SCENE)
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15,
    ])])
    .setup(move |e, c| setup(e, c, 0x00b0_c050))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b0_c4f0,
        geometry::get_billboard_geometry(Ptr<CSpeedTreeRT>, u32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .string_families()
    .translation_calls_plainly(&POW_PLAIN)
    .family(&SPEEDTREE)
    .family(&scene::SCENE)
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15,
    ])])
    .setup(move |e, c| setup(e, c, 0x00b0_c4f0))
    .run()
    .assert_same();
}

#[test]
fn azimuth() {
    Diff::new(entry!(0x00b0_c470, geometry::azimuth(Ptr) -> f32))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&SPEEDTREE)
        .goes_by_address(&[0x00ec_9760])
        .inputs(&[Input::F32, Input::F32])
        .float_sweep(12)
        .setup(|e, c| {
            world(e);
            vec![block(e, 12, &[c.f32(0).to_bits(), c.f32(1).to_bits(), 0])]
        })
        .run()
        .assert_same();
    // The subnormal product rounds to different words at 24 and 53 bits.
    Diff::new(entry!(0x00b0_c470, geometry::azimuth(Ptr) -> f32))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&SPEEDTREE)
        .goes_by_address(&[0x00ec_9760])
        .setup(|e, _| {
            world(e);
            vec![block(e, 12, &[1.0f32.to_bits(), 0x0001_0004, 0])]
        })
        .run()
        .assert_same();
}

// A near-underflow product, different NaN payloads, and full-mantissa values.
const ROUNDING_BY_THREAD: &[(u32, u32)] = &[
    (0x007f_ffff, 0x3f00_0100),
    (0x7f80_1201, 0x7fc0_0002),
    (0x3f00_0001, 0x3eaa_aaab),
    (0x8000_0001, 0x3f00_0001),
];

#[test]
fn billboard_vertices() {
    Diff::new(entry!(0x00b0_c780, geometry::billboard_vertices(Ptr, f32, f32) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&SPEEDTREE)
        .control_words(&[MAIN_THREAD, OTHER_THREADS])
        .inputs(&[Input::Of(SCENARIOS), Input::Flag])
        .setup(|e, c| {
            world(e);
            let (a, b) = ROUNDING_BY_THREAD[usize::try_from(c.word(0)).unwrap()];
            words(
                e,
                BILLBOARD_CORNERS,
                &[a, a ^ 0x8000_0000, a, a, a, a, a, a, a, a, a, a],
            );
            let billboard = e.mem.alloc(0x34);
            e.mem
                .set_u8(billboard + 0x30, u8::try_from(c.word(1)).unwrap());
            vec![billboard, b, b ^ 0x8000_0000]
        })
        .run()
        .assert_same();
}

#[test]
fn transition_values() {
    // Every case but 15 names the crt family, so the real `pow` and `_ftol2` natives run.
    Diff::new(entry!(
        0x00b0_c8d0,
        geometry::get_transition_values(f32, u32, f32, f32, f32, f32, u32, u32, u32, u32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .translation_calls_plainly(&POW_PLAIN)
    .family(&SPEEDTREE)
    .family(&crt::CRT)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 16,
    ])])
    .setup(|e, c| {
        world_naming_crt(e);
        transition_values_args(e, c)
    })
    .run()
    .assert_same();
    // Case 15 rounds `pow` with a stand-in, so the crt family goes by address there.
    Diff::new(entry!(
        0x00b0_c8d0,
        geometry::get_transition_values(f32, u32, f32, f32, f32, f32, u32, u32, u32, u32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .family(&SPEEDTREE)
    .goes_by_address(CRT_BY_ADDRESS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[15])])
    .setup(|e, c| {
        world(e);
        // Rounding pow to 0.5 makes 0.5 * 510 - 255 exactly zero.
        e.register(0x00ec_9ac0, |_, _| float(0.5 + 2.0f64.powi(-26)));
        transition_values_args(e, c)
    })
    .run()
    .assert_same();
}

/// The arguments of `get_transition_values` for each case of [`transition_values`].
fn transition_values_args(e: &mut Engine, c: &Case) -> Vec<u32> {
    let (lod, levels, radius, factor, alpha): (f32, u32, f32, f32, f32) = match c.word(0) {
        0 => (1.0, 4, 1.0, 0.0, 100.0),
        1 => (0.0, 4, 1.0, 0.0, 100.0),
        2 => (0.5, 4, 1.0, 0.0, 100.0),
        3 => (0.625, 4, 0.01, 0.0, 100.0),
        4 => (0.5, 4, 1.0, 0.75, 100.0),
        5 => (0.51, 4, 0.02, 0.75, 100.0),
        6 => (0.49, 4, 0.02, 0.75, 100.0),
        7 => (0.5, 4, 1.0, 1.0, 100.0),
        8 => (0.5, 4, f32::NAN, 1.0, 100.0),
        9 => (f32::NAN, 4, 1.0, 0.0, 100.0),
        10 => (0.5, 0, 1.0, 0.0, 100.0),
        11 => (0.6, 0x1_0003, 0.25, 0.3, 123.0),
        12 => (f32::from_bits(0x3f06_8321), 113, 0.2, 0.4, 113.0),
        13 => (0.5, 4, 1.0, 0.0, f32::from_bits(0x7f80_0123)),
        15 => (0.5, 4, 1.0, 0.0, -255.0),
        16 => (0.625, 4, 0.125, 0.0, 100.0),
        _ => (-0.3, 4, 1.0, 0.2, 25.0),
    };
    let out = e.mem.alloc(16);
    args![
        lod,
        levels,
        radius,
        factor,
        1.25f32,
        alpha,
        out,
        out + 4,
        out + 8,
        out + 10
    ]
    .to_vec()
}

#[test]
fn vector_arithmetic() {
    Diff::new(entry!(0x00b0_cf90, geometry::add_vec3(Ptr, Ptr, Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&SPEEDTREE)
        .inputs(&[Input::Of(SCENARIOS), Input::Flag])
        .setup(|e, c| {
            let (a, b) = ROUNDING_BY_THREAD[usize::try_from(c.word(0)).unwrap()];
            let left = block(e, 16, &[a, b, a ^ 0x8000_0000]);
            let right = block(e, 16, &[b, a, a]);
            let result = if c.word(1) == 0 {
                e.mem.alloc(12)
            } else {
                left + 4
            };
            vec![left, result, right]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_cff0, geometry::scale_vec3(Ptr, Ptr, f32) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&SPEEDTREE)
        .inputs(&[Input::Of(SCENARIOS), Input::Flag])
        .setup(|e, c| {
            let (a, b) = ROUNDING_BY_THREAD[usize::try_from(c.word(0)).unwrap()];
            let left = block(e, 16, &[a, a ^ 0x8000_0000, 1.0f32.to_bits()]);
            let result = if c.word(1) == 0 {
                e.mem.alloc(12)
            } else {
                left + 4
            };
            vec![left, result, b]
        })
        .run()
        .assert_same();
}

#[test]
fn lod_size_adjustments() {
    Diff::new(entry!(
        0x00b0_cb10,
        geometry::get_leaf_lod_size_adjustments(Ptr<CSpeedTreeRT>) -> u32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .string_families()
    .family(&SPEEDTREE)
    .family(&scene::SCENE)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c| {
        world_naming_crt(e);
        let (levels, factor) = match c.word(0) {
            1 => (0, 0x3eaa_aaab),
            5 => (6, 0x3e80_0001),
            _ => (5, 0x3eaa_aaab),
        };
        let tree = tree(e, levels, 0.0);
        e.mem.set_u32(tree + 0x24, factor);
        if c.word(0) == 2 {
            let cached = block(e, 20, &[123, 456]);
            e.mem.set_u32(tree + 0x2c, cached);
        }
        if c.word(0) == 3 {
            throw_from(e, ALLOCATE, OTHER_EXCEPTION_NAME);
        }
        if c.word(0) == 4 {
            throw_from(e, ALLOCATE, STD_EXCEPTION_NAME);
        }
        vec![tree]
    })
    .run()
    .assert_same();
}

#[test]
fn delete_frond_geometry() {
    Diff::new(entry!(
        0x00b0_a7a0,
        geometry::delete_frond_geometry(Ptr<CSpeedTreeRT>)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .string_families()
    .family(&SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(|e, c| {
        world_naming_crt(e);
        let tree = tree(e, 4, 0.0);
        let geometry = e.mem.u32(tree + 0x60);
        e.call(0x00b2_e810, &args![geometry, 0, 1]);
        match c.word(0) {
            1 => e.mem.set_u8(tree + 0x45, 0),
            2 => e.mem.set_u32(tree + 0x60, 0),
            3 => e.mem.set_u32(tree + 0x34, tree),
            4 => e.mem.set_u32(tree + 0x30, 0),
            5 => e.mem.set_u32(e.mem.u32(tree + 0x30), 2),
            6 => throw_from(e, 0x0040_1030, STD_EXCEPTION_NAME),
            7 => throw_from(e, 0x0040_1030, OTHER_EXCEPTION_NAME),
            _ => {}
        }
        vec![tree]
    })
    .run()
    .assert_same();
}

#[test]
fn projected_shadow() {
    Diff::new(entry!(
        0x00b0_cd40,
        tree_file::parse_projected_shadow(Ptr<CSpeedTreeRT>, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .string_families()
    .family(&SPEEDTREE)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        world_naming_crt(e);
        let tree = tree(e, 4, 0.0);
        if c.word(0) == 0 {
            e.register(ALLOCATE, |_, _| answer(0));
        }
        let tags: &[u32] = if c.word(0) == 0 {
            &[18001]
        } else {
            &[18002, 0x3f80_0000, 0, 0, 18003, 0, 0x3f80_0000, 0, 18001]
        };
        vec![tree, file_words(e, tags)]
    })
    .expect_stops(|c| c.word(0) == 0)
    .run()
    .assert_same();
}

#[test]
fn self_shadow_coordinates() {
    Diff::new(entry!(
        0x00b0_cdd0,
        geometry::compute_self_shadow_tex_coords(Ptr<CSpeedTreeRT>)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .family(&SPEEDTREE)
    .family(&scene::SCENE)
    .family(&crt::CRT)
    .ignore_calls(&[0x00ed_27c5, 0x00ec_605d])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, c| {
        world_naming_crt(e);
        let tree = tree(e, 4, 0.0);
        let shadow = e.mem.u32(tree + 0x50);
        words(e, shadow, &[0x3f80_0000, 0, 0, 0, 0x3f80_0000, 0]);
        for offset in [4, 0x60] {
            let geometry = e.mem.u32(tree + offset);
            let vertex = vector(e, geometry + 0x88, 12, 0);
            words(e, vertex, &[0x3f00_0001, 0, 0]);
            vector(e, geometry + 0x148, 0, 8);
        }
        let coords = e.mem.u32(tree + 0x4c);
        words(
            e,
            coords + 0x34,
            &[0, 0, 0x3f80_0000, 0, 0, 0x3f80_0000, 0, 0],
        );
        match c.word(0) {
            1 => e.mem.set_u32(tree + 0x4c, 0),
            2 => e.mem.set_u32(tree + 4, 0),
            3 => e.mem.set_u32(tree + 0x60, 0),
            4 => e.mem.set_u32(tree + 0x50, 0),
            5 => {
                let branch = e.mem.u32(tree + 4);
                let other = e.mem.alloc(0x54);
                words(e, other + 0x34, &[0x3f00_0000; 8]);
                e.register_double(0x0065_78e0, move |e, a| {
                    let end = e.mem.u32(a[0] + 0x10);
                    assert!(end < e.mem.u32(a[0] + 0x14));
                    e.mem.set_u32(end, e.mem.u32(a[1]));
                    e.mem.set_u32(a[0] + 0x10, end + 4);
                    if a[0] == branch + 0x148 {
                        e.mem.set_u32(tree + 0x4c, other);
                    }
                    Ret::default()
                });
            }
            6 => {
                let sizes = e.mem.u32(tree + 0x40);
                words(
                    e,
                    sizes,
                    &[
                        0x3f80_0001,
                        0x007f_ffff,
                        0x3eaa_aaab,
                        0x3f82_0001,
                        0x3f11_1111,
                        0x3eaa_aab1,
                    ],
                );
            }
            _ => {}
        }
        vec![tree]
    })
    .run()
    .assert_same();
}

#[test]
fn texture_names() {
    let setup = |e: &mut Engine, c: &Case, address: u32| {
        world_naming_crt(e);
        let tree = tree(e, 4, 0.0);
        if c.word(0) == 4 {
            throw_from(e, ALLOCATE, OTHER_EXCEPTION_NAME);
        }
        if c.word(0) == 5 {
            throw_from(e, ALLOCATE, STD_EXCEPTION_NAME);
        }
        let engine = e.mem.u32(tree);
        let fronds = e.mem.u32(tree + 0x5c);
        text(e, engine + 0x24, b"branches.dds");
        let leaf_textures = vector(
            e,
            engine + 0xa4,
            0x54 * 2 * u32::from(!matches!(c.word(0), 0 | 6)),
            0,
        );
        let frond_textures = vector(e, fronds + 0x50, 0x2c * 2 * u32::from(c.word(0) != 0), 0);
        let leaf_storage = e.mem.block_size(leaf_textures).unwrap();
        let leaf_name = |e: &mut Engine, index: u32, name: &[u8]| {
            let offset = index * 0x54 + 0x14;
            assert!(
                offset + 0x1c <= leaf_storage,
                "leaf texture {index} exceeds its fixture allocation"
            );
            text(e, leaf_textures + offset, name);
        };
        leaf_name(e, 0, b"leaf.dds");
        text(e, frond_textures, b"leafless_frond_atlas.dds");
        if !matches!(c.word(0), 0 | 6) {
            leaf_name(e, 1, b"secondary_leaf_atlas.dds");
        }
        if c.word(0) != 0 {
            text(e, frond_textures + 0x2c, b"frond.dds");
        }
        if c.word(0) == 6 {
            let replacement = e.mem.alloc(0x80);
            let textures = vector(e, replacement + 0x50, 0x2c * 2, 0);
            text(e, textures, b"replacement.dds");
            text(e, textures + 0x2c, b"second.dds");
            e.register_double(ALLOCATE, move |e, a| {
                e.mem.set_u32(tree + 0x5c, replacement);
                answer(e.mem.alloc(a[1]))
            });
        }
        if c.word(0) >= 2 {
            e.mem.set_u32(tree + 0x50, 0);
            e.mem.set_u32(tree + 0x4c, 0);
        } else {
            text(e, e.mem.u32(tree + 0x50) + 0x24, b"shadow.dds");
            text(e, e.mem.u32(tree + 0x4c) + 0x18, b"composite_atlas.dds");
        }
        if address == 0x00b0_d490 {
            vec![fronds, u32::from(c.word(0) >= 2)]
        } else {
            vec![tree, block(e, 0x1c, &[0x6b6b_6b6b; 0x1c / 4])]
        }
    };
    Diff::new(entry!(
        0x00b0_d040,
        tree_file::get_textures(Ptr<CSpeedTreeRT>, u32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .string_families()
    .family(&SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(move |e, c| setup(e, c, 0x00b0_d040))
    .run()
    .assert_same();
    Diff::new(entry!(0x00b0_d490, tree_file::frond_texture_name(Ptr, u32) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .string_families()
        .family(&SPEEDTREE)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(move |e, c| setup(e, c, 0x00b0_d490))
        .run()
        .assert_same();
}

#[test]
fn user_data() {
    Diff::new(entry!(
        0x00b0_d500,
        tree_file::parse_user_data(Ptr<CSpeedTreeRT>, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .string_families()
    .family(&SPEEDTREE)
    .inputs(&[Input::Of(SCENARIOS)])
    .setup(|e, c| {
        world_naming_crt(e);
        let tree = tree(e, 4, 0.0);
        let mut data = 19099u32.to_le_bytes().to_vec();
        match c.word(0) {
            0 => data.extend(19001u32.to_le_bytes()),
            1 => data.extend(string_chunk(19002, b"", 19001)),
            2 => data.extend(string_chunk(19002, b"name", 19001)),
            _ => data.extend(string_chunk(19002, b"oak with a long user label", 19001)),
        }
        vec![tree, file(e, &data)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x00b0_d7c0, tree_file::copy_user_data(u32) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&SPEEDTREE)
        .family(&crt::CRT)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world_naming_crt(e);
            let text = e.mem.alloc(8);
            if c.word(0) != 0 {
                e.mem.write(text, b"oak\0");
            }
            vec![text]
        })
        .run()
        .assert_same();
}

#[test]
fn horizontal_billboard_corners() {
    Diff::new(entry!(
        0x00b0_d5f0,
        tree_file::set_horizontal_billboard_corners(Ptr<CSpeedTreeRT>)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .family(&SPEEDTREE)
    .inputs(&[Input::Flag, Input::Of(SCENARIOS)])
    .setup(|e, c| {
        world(e);
        let tree = tree(e, 4, 0.0);
        let sizes = e.mem.u32(tree + 0x40);
        let (a, b) = ROUNDING_BY_THREAD[usize::try_from(c.word(1)).unwrap()];
        words(
            e,
            sizes,
            &[0x7f80_1337, 0x4000_0000, a, 0x8000_0000, 0x3f80_0001, b],
        );
        e.mem.set_u8(tree + 0x6d, u8::try_from(c.word(0)).unwrap());
        vec![tree]
    })
    .run()
    .assert_same();
}

#[test]
fn composite_map() {
    Diff::new(entry!(
        0x00b0_d810,
        tree_file::parse_composite_map(Ptr<CSpeedTreeRT>, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .string_families()
    .family(&SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c| {
        world_naming_crt(e);
        let tree = tree(e, 4, 0.0);
        let file = match c.word(0) {
            0 => {
                e.mem.set_u8(tree + 0x6c, 1);
                let mut data = 20003u32.to_le_bytes().to_vec();
                data.push(1);
                data.extend(20004u32.to_le_bytes());
                data.push(0);
                data.extend(20005u32.to_le_bytes());
                for i in 0..8 {
                    data.extend((0x7f80_1000u32 + i).to_le_bytes());
                }
                data.extend(20001u32.to_le_bytes());
                file(e, &data)
            }
            1 => file(e, &string_chunk(20002, b"dir/map.dds", 20001)),
            2 => file_words(e, &[20006]),
            3 => {
                let mut data = 20003u32.to_le_bytes().to_vec();
                data.push(0);
                file(e, &data)
            }
            4 => {
                e.mem.set_u32(tree + 0x4c, 0);
                0
            }
            _ => file(
                e,
                &string_chunk(20002, b"somefolder\\nested\\map.dds", 20001),
            ),
        };
        vec![tree, file]
    })
    .expect_stops(|c| matches!(c.word(0), 2 | 3))
    .run()
    .assert_same();
}

#[test]
fn stored_products_round_at_the_running_threads_precision() {
    use engine_core::x87::{control_word, set_control_word};

    let mut e = Engine::new_untyped_for_test();
    world(&mut e);
    let (a, b) = ROUNDING_BY_THREAD[0];
    e.mem.set_u32(BILLBOARD_CORNERS, a);
    let vector = block(&mut e, 12, &[a, 0, 0]);
    let result = e.mem.alloc(12);
    let original = control_word();
    let results = [MAIN_THREAD, OTHER_THREADS].map(|word| {
        set_control_word(word);
        let billboard = Ptr::new(e.mem.alloc(0x34));
        geometry::billboard_vertices(&mut e, billboard, f32::from_bits(b), 1.0);
        geometry::scale_vec3(
            &mut e,
            Ptr::new(vector),
            Ptr::new(result),
            f32::from_bits(b),
        );
        [e.mem.u32(billboard.addr()), e.mem.u32(result)]
    });
    set_control_word(original);
    assert_eq!(results, [[0x0040_0080; 2], [0x0040_007f; 2]]);
}

#[test]
fn tree_user_data_reads_only_the_requested_word() {
    Diff::new(entry!(
        0x00b0_d5d0,
        speedtreert::tree_user_data_word(Ptr<speedtreert::CSpeedTreeRT>) -> u32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .family(&SPEEDTREE)
    .inputs(&[Input::Of(&[0, 0x3f80_0001, 0xfedc_ba98])])
    .setup(|e, case| {
        let this = e.mem.alloc(0x74);
        e.mem.write(this, &[0xa5; 0x74]);
        e.mem.set_u32(this + 0x68, case.word(0));
        vec![this]
    })
    .run()
    .assert_same();
}
