//! A `CSpeedTreeRT` with the guest state its loader, instance constructor and `Compute` read, for the
//! test binaries that run those functions.

use super::{crt_fixture, invalid_parameter_fixture, parse_error, printf_fixture};
use engine_core::prelude::*;
use engine_typed::speedtree::speedtreert::CSpeedTreeRT as Tree;

pub const ALLOCATE: u32 = 0x00aa_3e40;
pub const DEALLOCATE: u32 = 0x00aa_4060;
pub const CXX_THROW: u32 = 0x00ec_7894;
pub const THROW_INFO: u32 = 0x0116_f904;
pub const TREE_THROW_INFO: u32 = 0x0117_0384;
pub const MATRIX_COUNT: u32 = 0x011f_8d84;
pub const ERROR: u32 = 0x011f_8ba4;
pub const COPY_CHARS: u32 = 0x0044_ccd0;
pub const LEAF_FREQUENCY_SCALE: u32 = 0x010a_5784;
pub const LEAF_THROW_SCALE: u32 = 0x010a_5788;
pub const SIGNALING_NAN: u32 = 0x7f91_2345;
pub const ONE: u32 = 0x3f80_0000;
pub const HALF: u32 = 0x3f00_0000;
pub const THIRD: u32 = 0x3eaa_aaab;
pub const TENTH: u32 = 0x3dcc_cccd;
/// The formats `LoadTree`'s file errors and its catch blocks give `IdvFormatString`.
const LOAD_TREE_FORMATS: [u32; 7] = [
    0x010a_48f8,
    0x010a_4920,
    0x010a_4a30,
    0x010a_4a6c,
    0x010a_4a8c,
    0x010a_4aac,
    0x010a_4acc,
];
/// Where the FLS getter [`thread_data`] registers stands.
const FLS_GETTER: u32 = 0x0e7f_0000;

pub fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// `__getptd_noexit` (`00ed1165`, in the crt family) finding `block` in the FLS slot: the getter in
/// the TLS slot (`TlsGetValue`, which `___set_flsgetvalue`, the crt family's, reads) hands it back,
/// and `GetLastError` and `SetLastError` keep the last error. Without a block, `__calloc_crt`
/// (`00ed0d24`) has no memory for a new one, so the thread has no data (0).
pub fn thread_data(e: &mut Engine, block: u32) {
    e.map(0x011c_1000, 0x1000);
    e.register(0x00fd_f094, |_, _| ret(0));
    e.register(0x00fd_f1dc, |_, _| ret(0));
    e.register(0x00fd_f044, |_, _| ret(FLS_GETTER));
    e.register_double(FLS_GETTER, move |_, _| ret(block));
    if block == 0 {
        e.register(0x00ed_0d24, |_, _| ret(0));
    }
}

/// The thread's data block: the one [`thread_data`] gave, else a new one (the CRT's 0x214 bytes).
fn thread_block(e: &mut Engine) -> u32 {
    let ptd = e.call(FLS_GETTER, &[]).u32();
    if ptd != 0 {
        return ptd;
    }
    let ptd = block(e, 0x214, &[]);
    thread_data(e, ptd);
    ptd
}

pub fn stub(e: &mut Engine, address: u32, result: u32) {
    e.register_double(address, move |_, _| ret(result));
}

pub fn stubs(e: &mut Engine, addresses: &[u32]) {
    for &address in addresses {
        stub(e, address, 0);
    }
}

pub fn words(e: &mut Engine, address: u32, values: &[u32]) {
    for (index, &bits) in (0u32..).zip(values) {
        e.mem.set_u32(address + index * 4, bits);
    }
}

pub fn block(e: &mut Engine, bytes: u32, values: &[u32]) -> u32 {
    let address = e.mem.alloc(bytes);
    words(e, address, values);
    address
}

pub fn world(e: &mut Engine) {
    for page in [
        0x0101_1000,
        0x0101_2000,
        0x0101_5000,
        0x0101_6000,
        0x0101_a000,
        0x0102_2000,
        0x0102_3000,
        0x010a_4000,
        0x010a_5000,
        0x011a_d000,
        0x011c_1000,
        0x011f_8000,
        0x0127_0000,
    ] {
        e.map(page, 0x1000);
    }
    for (address, value) in [
        (0x0101_1588, 0.5),
        (0x0101_2060, 0.0),
        (0x0101_2070, 1.0),
        (0x0101_a6b0, -1.0),
        (0x010a_4d90, 180.0 / std::f64::consts::PI),
    ] {
        e.mem.set_f64(address, value);
    }
    e.mem.set_f32(0x0101_2054, -1.0);
    e.mem.set_f32(0x0101_5f5c, -1.0e30);
    e.mem.set_f32(0x0101_6248, 0.75);
    e.mem.set_f32(0x0102_295c, -0.5);
    e.mem.set_f32(0x0101_6970, 1.0e30);
    e.mem.set_f32(0x0102_3cd8, 0.8);
    // `operator new` (`00401000`) and `operator delete` (`00401030`) are native: they reach the doubles
    // at `ALLOCATE` and `DEALLOCATE` below, as the trees' own allocations do.
    e.mem.set_f32(0x010a_4d88, 0.3);
    e.mem.set_f32(0x011a_d11c, 15.0);
    e.mem.set_f32(0x011a_d120, 45.0);
    e.mem.set_f32(LEAF_FREQUENCY_SCALE, 8.0);
    e.mem.set_f32(LEAF_THROW_SCALE, 180.0);
    e.mem.set_u32(ERROR + 0x18, 15);
    e.mem.set_u16(MATRIX_COUNT, 4);
    e.register_double(ALLOCATE, |e, a| ret(e.mem.alloc(a[1].max(1))));
    stubs(e, &[DEALLOCATE, 0x00aa_7830]);
    thread_data(e, 0);
    invalid_parameter_fixture::install_invalid_parameter(e, |_, _| ret(0));
    e.register_double(COPY_CHARS, |e, a| {
        let bytes = e.mem.bytes(a[2], a[3]);
        e.mem.write(a[0], &bytes);
        Ret::default()
    });
}

pub fn tree(e: &mut Engine) -> Ptr<Tree> {
    let tree = e.new_object::<Tree>();
    for (field, size) in [
        (Tree::m_pEngine, 0x200),
        (Tree::m_pBranchGeometry, 0x200),
        (Tree::m_pLeafGeometry, 0x80),
        (Tree::m_pSimpleBillboard, 0x40),
        (Tree::m_pLightingEngine, 0xb0),
        (Tree::m_pWindEngine, 0x44),
        (Tree::m_pFrondEngine, 0x84),
        (Tree::m_pFrondGeometry, 0x200),
        (Tree::m_pTreeSizes, 0x1c),
        (Tree::m_pInstanceRefCount, 4),
        (Tree::m_pInstanceList, 0x18),
    ] {
        let part = Ptr::new(e.mem.alloc(size));
        e.set(tree, field, part);
    }
    let geometry = e.get(tree, Tree::m_pLeafGeometry).addr();
    let lod = e.mem.alloc(0x44);
    e.mem.set_u32(geometry + 0x2c, lod);
    e.mem.set_u16(geometry + 0x28, 1);
    e.mem.set_u8(lod + 0x3c, 1);
    tree
}

pub fn vector(e: &mut Engine, base: u32, data: u32, bytes: u32) {
    let proxy = block(e, 8, &[base]);
    e.mem.set_u32(base, proxy);
    words(e, base + 0x0c, &[data, data + bytes, data + bytes]);
}

pub fn instance_world(e: &mut Engine, source: Ptr<Tree>, had_instance: bool) {
    let list = e.get(source, Tree::m_pInstanceList).addr();
    let entries = block(e, 8, &[source.addr()]);
    vector(e, list, entries, 4);
    e.mem.set_u32(list + 0x14, entries + 8);
    e.mem.set_u32(0x011f_8b7c, u32::MAX);
    e.mem
        .set_u32(e.get(source, Tree::m_pInstanceRefCount).addr(), 1);
    let engine = e.get(source, Tree::m_pEngine).addr();
    words(e, engine + 4, &[ONE, SIGNALING_NAN, 1]);
    e.mem.set_u32(engine + 0x14, HALF);
    e.set(source, Tree::m_eLeafLodMethod, 2);
    words(e, source.addr() + 0x1c, &[SIGNALING_NAN, THIRD, TENTH, ONE]);
    for field in [
        Tree::m_pLeafLodSizeFactors,
        Tree::m_pEmbeddedTexCoords,
        Tree::m_pProjectedShadow,
        Tree::m_pCollisionObjects,
        Tree::m_pUserData,
    ] {
        let data = e.mem.alloc(4);
        e.set(source, field, Ptr::new(data));
    }
    e.set(source, Tree::m_nFrondLevel, 3);
    e.set(source, Tree::m_ucTargetAlphaValue, 0x97);
    e.set(source, Tree::m_bTreeComputed, 1);
    e.set(source, Tree::m_nBranchWindLevel, 5);
    e.set(source, Tree::m_usNum360Billboards, 0x0107);
    e.set(source, Tree::m_usNumFrondLodLevels, 0x0209);
    e.set(source, Tree::m_b360Billboard, 0x12);
    e.set(source, Tree::m_bHorizontalBillboard, 0x34);
    e.mem.set_u32(source.addr() + 0x70, SIGNALING_NAN);
    for i in 1..12u32 {
        e.mem.set_f32(source.addr() + 0x70 + i * 4, i as f32 * -0.5);
    }
    if had_instance {
        let data = block(e, 0x14, &[0, 0, 0, 0, SIGNALING_NAN]);
        e.set(source, Tree::m_pInstanceData, Ptr::new(data));
    }
}

pub fn word_buffer(e: &mut Engine, address: u32, values: &[u32], spare: u32) {
    let length = 4 * u32::try_from(values.len()).unwrap();
    let data = block(e, (length + spare).max(4), values);
    vector(e, address, data, length);
    e.mem.set_u32(address + 0x14, data + length + spare);
}

pub fn tree_engine_compute_state(e: &mut Engine, tree: Ptr<Tree>) {
    for page in [
        0x0101_7000,
        0x0101_b000,
        0x0102_2000,
        0x0102_e000,
        0x0106_b000,
        0x0107_d000,
        0x011f_9000,
    ] {
        e.map(page, 0x1000);
    }
    for (address, value) in [
        (0x0101_6410, 100.0),
        (0x0101_6970, f32::MAX),
        (0x0101_b268, 50.0),
        (0x0107_d9a0, 1100.0),
        (0x0107_dd24, 2147483648.0),
        (0x010a_54a0, -180.0),
        (0x0106_b158, 180.0),
        (0x010a_57dc, 1.0 / 499.0),
    ] {
        e.mem.set_f32(address, value);
    }
    for (address, value) in [
        (0x0102_29b8, 1.0 / 2147483648.0),
        (0x0102_e430, 128.0),
        (0x010a_57e0, 499.0),
        (0x010a_5990, 2147483648.0),
        (0x011f_9120, 1.0),
    ] {
        e.mem.set_f64(address, value);
    }
    e.mem.set_u8(0x011f_8eb8, 1);
    e.mem.set_u32(0x011f_8e14, 1);
    e.mem.set_u32(0x0127_0a6c, 1);
    for index in 0..128 {
        e.mem.set_f32(0x011f_8f20 + 4 * index, 0.378_192);
    }
    thread_block(e);
    crt_fixture::install_clock(e, |_| 1000);
    e.register_double(0x0044_d670, |e, _| ret(e.mem.alloc(8)));
    e.register_double(0x00ec_7ce3, |e, a| {
        let bytes = e.mem.bytes(a[2], a[3]);
        e.mem.write(a[0], &bytes);
        Ret::default()
    });
    word_buffer(e, 0x011f_8c50, &[], 8);
    word_buffer(e, 0x011f_8c68, &[], 16);
    word_buffer(e, 0x011f_8c18, &[], 16);
    // The branch record produces one vertex and the spline provides all 500 sample rows.
    let spline = block(e, 0x84, &[ONE, ONE]);
    let samples = e.mem.alloc(500 * 0x18);
    vector(e, spline + 0x54, samples, 500 * 0x18);
    let info = block(e, 0x78, &[]);
    words(e, info + 0x50, &[spline; 9]);
    let engine = e.get(tree, Tree::m_pEngine).addr();
    word_buffer(e, engine + 0x60, &[info], 0);
    word_buffer(e, engine + 0x7c, &[], 8);
    let geometry = e.get(tree, Tree::m_pBranchGeometry).addr();
    let wind = e.get(tree, Tree::m_pWindEngine).addr();
    e.call(0x00b2_e810, &args![geometry, wind, 0u32]);
    e.mem.set_u32(engine + 0x5c, geometry);
    e.mem.set_u32(engine + 0x78, 1);
    words(e, engine + 0x48, &[44, 0x3f80_0001, HALF, 222]);
    e.mem.set_u8(engine + 0xf0, 1);
    e.mem.set_f32(engine + 0xf4, 0.125);
    e.mem.set_f32(engine + 0xf8, 1.0);
    e.mem.set_f32(engine + 0x100, 0.75);
    e.mem.set_f32(engine + 0x104, 0.125);
}

pub fn compute_world(e: &mut Engine) {
    for page in [0x0102_2000, 0x0102_e000, 0x011f_9000] {
        e.map(page, 0x1000);
    }
    e.mem.set_u32(0x0127_0a6c, 1);
    crt_fixture::install_clock(e, |_| 1000);
}

pub fn file_access(e: &mut Engine) {
    e.register_double(0x0065_7b50, |e, a| {
        let proxy = block(e, 8, &[a[0], 0]);
        e.mem.set_u32(a[0], proxy);
        words(e, a[0] + 0x0c, &[0; 3]);
        ret(a[0])
    });
    e.register_double(0x0065_fa30, |e, a| {
        assert!(a[0] <= 0x200, "byte fixture length exceeds 0x200");
        ret(e.mem.alloc(a[0].max(1)))
    });
    e.register_double(0x0065_7f60, |e, a| {
        let first = e.mem.u32(a[0] + 0x0c);
        e.mem.set_u32(a[0] + 0x10, first);
        Ret::default()
    });
}

pub fn append_words(bytes: &mut Vec<u8>, words: &[u32]) {
    bytes.extend(words.iter().flat_map(|word| word.to_le_bytes()));
}

pub fn tree_header() -> Vec<u8> {
    let mut bytes = Vec::new();
    append_words(&mut bytes, &[1000, 3]);
    bytes.extend_from_slice(b"spt");
    append_words(
        &mut bytes,
        &[1002, 2001, HALF, 1003, 1004, 0xbb9, 2, 1005, 1001],
    );
    bytes
}

pub fn tree_loader_state(e: &mut Engine, tree: Ptr<Tree>) {
    parse_error::configure(e);
    let header = block(e, 4, &[0x0074_7073]);
    e.mem.set_u32(0x011a_d36c, header);
    e.mem.set_cstr(0x010a_56b8, b"bad begin");
    e.mem.set_cstr(0x010a_5678, b"bad tag");
    let engine = e.get(tree, Tree::m_pEngine).addr();
    e.mem.set_f32(engine + 0x18, -1.0);
    e.mem.set_u32(engine + 0x3c, 15);
}

/// What `Compute` reads: a branch record, two frond levels, seven leaf levels and two leaf maps.
pub fn compute_state(
    e: &mut Engine,
    tree: Ptr<Tree>,
    frond_points: [u32; 6],
    wind_strength: u32,
    strips: bool,
) {
    compute_world(e);
    tree_engine_compute_state(e, tree);
    let frond = e.get(tree, Tree::m_pFrondEngine).addr();
    vector(e, frond + 8, 0, 0);
    let lod = e.mem.alloc(0x18);
    vector(e, frond + 0x20, lod, 0x18);
    e.mem.set_u32(frond + 0x30, lod);
    e.mem.set_u32(frond + 0x68, 1);
    e.set(tree, Tree::m_usNumFrondLodLevels, 0x0203);
    e.mem.set_u8(0x011f_8eb8, 1);
    e.mem.set_f32(0x010a_587c, 1.0);
    let frond_geometry = e.get(tree, Tree::m_pFrondGeometry).addr();
    for offset in [0x28, 0x40, 0x58] {
        vector(e, frond_geometry + offset, 0, 0);
    }
    e.register(0x0044_d670, |e, _| ret(e.mem.alloc(8)));
    for (field, levels, points) in [
        (
            Tree::m_pBranchGeometry,
            1u32,
            [ONE, HALF, 0, THIRD, TENTH, HALF],
        ),
        (Tree::m_pFrondGeometry, 2, frond_points),
    ] {
        let geometry = e.get(tree, field).addr();
        if levels == 2 {
            let wind = e.get(tree, Tree::m_pWindEngine).addr();
            e.call(0x00b2_e810, &args![geometry, wind, 1]);
        }
        e.call(0x00b2_fb30, &args![geometry, levels]);
        if strips {
            let strip = block(e, 8, &[0x0001_0000, 0x0001_0000]);
            e.call(0x00b2_fdc0, &args![geometry, 0, strip, 4]);
        }
        let coords = block(e, 0x18, &points);
        vector(e, geometry + 0x88, coords, 0x18);
    }
    let engine = e.get(tree, Tree::m_pEngine).addr();
    let records = e.mem.alloc(2 * 0x54);
    vector(e, engine + 0xa4, records, 2 * 0x54);
    for index in 0..2 {
        let record = records + index * 0x54;
        words(e, record + 0x30, &[HALF, THIRD, TENTH]);
        words(e, record + 0x48, &[ONE, HALF, THIRD]);
    }
    let levels = 7;
    e.mem.set_u16(engine + 0xd4, 2);
    e.mem.set_u32(engine + 0xd8, levels);
    let textures = e.mem.alloc(0x80);
    e.mem.set_u32(engine + 0xe4, textures);
    let geometry = e.get(tree, Tree::m_pLeafGeometry).addr();
    let wind = e.get(tree, Tree::m_pWindEngine).addr();
    e.mem.set_u32(geometry + 4, wind);
    let vertex_table = e.mem.alloc(levels * 4);
    let lists = e.mem.alloc(levels * 0x18);
    for index in 0..levels {
        let vertices = e.mem.alloc(0x100);
        e.mem.set_u32(vertex_table + index * 4, vertices);
        let leaf = block(e, 0x58, &[0, ONE + index, HALF, THIRD]);
        let items = block(e, 4, &[leaf]);
        vector(e, lists + index * 0x18, items, 4);
    }
    e.mem.set_u32(engine + 0xe0, vertex_table);
    e.mem.set_u32(engine + 0xec, lists);
    if !strips {
        e.mem.set_u16(frond_geometry + 0x20, 0x0203);
    }
    let sizes = e.get(tree, Tree::m_pTreeSizes).addr();
    words(
        e,
        sizes,
        &[THIRD, TENTH, HALF, ONE, 2.0f32.to_bits(), 3.0f32.to_bits()],
    );
    // The wind info `00b37510` reads: leaf factors at `+0x10c` and the strength at
    // `+0x124`. The leaf throw, 180 * (1/3) * (1/3), rounds to 0x41a0_0000 at 24 bits
    // and 0x41a0_0001 at 53.
    words(e, engine + 0x10c, &[THIRD, TENTH]);
    e.mem.set_u32(engine + 0x124, wind_strength);
    e.mem.set_u32(tree.addr() + 0x24, SIGNALING_NAN);
}

/// What a thrown exception needs; `typed` gives it `std::exception`'s type and a longer message.
pub fn throw_world(e: &mut Engine, typed: bool) {
    use engine_core::cxx_exception::{throw, write_throw_info, STD_EXCEPTION_NAME};

    let chain = if typed {
        STD_EXCEPTION_NAME
    } else {
        b".?AVOther@@"
    };
    e.map(THROW_INFO, 0x10);
    write_throw_info(e, THROW_INFO, 0x00ec_79a1, &[chain]);
    e.map(TREE_THROW_INFO, 0x10);
    write_throw_info(e, TREE_THROW_INFO, 0x00ec_79a1, &[chain]);
    e.register_double(CXX_THROW, |e, a| throw(e, a[0], a[1]));
    let what = e.mem.alloc(16);
    e.mem.set_cstr(what, b"bad file");
    stub(e, 0x0f20_0010, what);
    e.put_vtable(0x010f_1fa4, &[0, 0x0f20_0010]);
    e.mem.set_u32(0x010a_51e4, 0x0f20_0010);
    e.register(0x00ec_d1c7, |e, a| ret(e.mem.alloc(a[0])));
    e.register(0x00ec_d291, |e, a| {
        if a[0] != 0 {
            e.mem.free(a[0]);
        }
        Ret::default()
    });
    stub(e, 0x0064_df10, 0);
    // `vsprintf` runs (the CRT's) in the thread's data block, over formats that are the message
    // itself.
    let ptd = thread_block(e);
    printf_fixture::install_printf(e, ptd);
    let text: &[u8] = if typed {
        b"file error from tree loader"
    } else {
        b"file error"
    };
    for format in LOAD_TREE_FORMATS {
        e.mem.set_cstr(format, text);
    }
}
