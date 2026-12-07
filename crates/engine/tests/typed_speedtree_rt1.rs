//! SpeedTreeRT's instance, loading, camera, wind, lighting and geometry functions under both x87
//! control words. Fixtures build the tree’s guest state and supply its file bytes.

use engine as _;

#[path = "speedtree/crt_fixture.rs"]
mod crt_fixture;

#[path = "speedtree/invalid_parameter_fixture.rs"]
mod invalid_parameter_fixture;

#[path = "speedtree/printf_fixture.rs"]
mod printf_fixture;

#[path = "speedtree/trig_fixture.rs"]
mod trig_fixture;

#[path = "speedtree/parse_error.rs"]
mod parse_error;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input, MAIN_THREAD, OTHER_THREADS};
use engine_core::typed::leaf;
use engine_typed::speedtree::{speedtreert, SPEEDTREE};
use engine_typed::{crt, forms, scene};
use speedtreert::CSpeedTreeRT as Tree;

const ALLOCATE: u32 = 0x00aa_3e40;
const DEALLOCATE: u32 = 0x00aa_4060;
const CXX_THROW: u32 = 0x00ec_7894;
const THROW_INFO: u32 = 0x0116_f904;
const TREE_THROW_INFO: u32 = 0x0117_0384;
const TREE_LIST: u32 = 0x011f_8bdc;
const MATRIX_COUNT: u32 = 0x011f_8d84;
const ERROR: u32 = 0x011f_8ba4;
const POSITION: u32 = 0x011f_8e9c;
const DIRECTION: u32 = 0x011f_8eac;
const FORMAT: u32 = 0x00b1_8860;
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
const COPY_CHARS: u32 = 0x0044_ccd0;
const FILE_FINDER: u32 = 0x00af_df20;
const PARSE_HEADER: u32 = 0x00b2_b550;
// Native Forms folds these string proxy and storage calls into its string operations.
const STRING_IN_PLACE: &[u32] = &[0x0044_a7b0, 0x0044_a7d0, 0x0065_de30, 0x0068_15c0];
const WIND_TIME: u32 = 0x011f_8d80;
const FROND_TEXTURE_FLAG: u32 = 0x011f_8b79;
const LEAF_FREQUENCY_SCALE: u32 = 0x010a_5784;
const LEAF_THROW_SCALE: u32 = 0x010a_5788;

const ROUNDING_BY_THREAD: [u16; 2] = [MAIN_THREAD, OTHER_THREADS];
const SIGNALING_NAN: u32 = 0x7f91_2345;
const SQRT_IN_PLACE: &[u32] = &[0x00ed_27c5, 0x00ec_605d];
/// `acos`'s x87 body (`00eca228`), which `acos`, a CRT member, reaches plainly in its translation:
/// a test naming the CRT family runs `acos` as itself, whose `typed_call!` to the body shows.
const ACOS_BODY: &[u32] = &[0x00ec_a228];
const ONE: u32 = 0x3f80_0000;
const HALF: u32 = 0x3f00_0000;
const THIRD: u32 = 0x3eaa_aaab;
const TENTH: u32 = 0x3dcc_cccd;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn float_ret(st0: f64) -> Ret {
    Ret {
        st0,
        ..Ret::default()
    }
}

/// `__getptd_noexit` (`00ed1165`, in the crt family) finding `block` in the FLS slot: the getter in
/// the TLS slot (`TlsGetValue`, which `___set_flsgetvalue`, the crt family's, reads) hands it back,
/// and `GetLastError` and `SetLastError` keep the last error. Without a block, `__calloc_crt`
/// (`00ed0d24`) has no memory for a new one, so the thread has no data (0).
fn thread_data(e: &mut Engine, block: u32) {
    e.map(0x011c_1000, 0x1000);
    e.register(0x00fd_f094, |_, _| ret(0));
    e.register(0x00fd_f1dc, |_, _| ret(0));
    e.register(0x00fd_f044, |_, _| ret(FLS_GETTER));
    e.register_double(FLS_GETTER, move |_, _| ret(block));
    if block == 0 {
        e.register(0x00ed_0d24, |_, _| ret(0));
    }
}

fn stub(e: &mut Engine, address: u32, result: u32) {
    e.register_double(address, move |_, _| ret(result));
}

fn stubs(e: &mut Engine, addresses: &[u32]) {
    for &address in addresses {
        stub(e, address, 0);
    }
}

fn words(e: &mut Engine, address: u32, values: &[u32]) {
    for (index, &bits) in (0u32..).zip(values) {
        e.mem.set_u32(address + index * 4, bits);
    }
}

fn block(e: &mut Engine, bytes: u32, values: &[u32]) -> u32 {
    let address = e.mem.alloc(bytes);
    words(e, address, values);
    address
}

fn world(e: &mut Engine) {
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
    // `operator new` (`00401000`) is native in the CRT family: it allocates through the double at
    // `ALLOCATE` below, as the trees' own allocations do.
    e.register(0x0040_1030, |e, a| {
        e.mem.free(a[0]);
        Ret::default()
    });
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

fn tree(e: &mut Engine) -> Ptr<Tree> {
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

/// The CRT functions SpeedTree's natives reach through `typed_call!`. A test that doubles `atan2`
/// (`00ec9760`), a CRT member, names no CRT family, and these go by address in it.
const CRT_BY_ADDRESS: &[u32] = &[
    0x0040_1000,
    0x00ec_9760,
    0x00ec_6130,
    0x00ec_62c0,
    0x00ec_85e3,
    0x00ec_adb8,
];

/// The families every tree test names after SpeedTree's (and the CRT's), and the calls it ignores.
fn tree_families(d: Diff) -> Diff {
    d.family(&forms::FORMS)
        .family(&leaf::LEAVES)
        .ignore_calls(&[
            0x0044_a880,
            0x0044_a8c0,
            0x0044_a970,
            0x0044_a9d0,
            0x0044_ab90,
            0x0065_f7f0,
            0x0082_5c00,
            // IdvFormatString reaches the Forms string constructor on error paths.
            0x0068_15c0,
            0x0044_a7b0,
            0x0044_a7d0,
            0x0044_a2c0,
            0x0044_abf0,
        ])
}

trait TreeDiff {
    fn speedtree(self) -> Diff;

    /// [`TreeDiff::speedtree`] without the CRT family, for a test that doubles `atan2`.
    fn speedtree_doubling_atan2(self) -> Diff;

    fn compute_cases(
        self,
        modes: &'static [u32],
        unordered_corner: Option<std::rc::Rc<std::cell::Cell<bool>>>,
    ) -> Diff;

    fn object_case(
        self,
        inputs: &[Input],
        setup: impl Fn(&mut Engine, Ptr<Tree>, &Case) -> Vec<u32> + 'static,
    ) -> Diff;
}

impl TreeDiff for Diff {
    fn compute_cases(
        self,
        modes: &'static [u32],
        unordered_corner: Option<std::rc::Rc<std::cell::Cell<bool>>>,
    ) -> Diff {
        compute_fixture(self, modes, unordered_corner)
    }

    fn speedtree(self) -> Diff {
        tree_families(self.family(&SPEEDTREE).family(&crt::CRT))
            .translation_calls_plainly(ACOS_BODY)
    }

    fn speedtree_doubling_atan2(self) -> Diff {
        tree_families(self.family(&SPEEDTREE)).goes_by_address(CRT_BY_ADDRESS)
    }

    fn object_case(
        self,
        inputs: &[Input],
        setup: impl Fn(&mut Engine, Ptr<Tree>, &Case) -> Vec<u32> + 'static,
    ) -> Diff {
        self.speedtree().inputs(inputs).setup(move |e, case| {
            world(e);
            let object = tree(e);
            let mut args = vec![object.addr()];
            args.extend(setup(e, object, case));
            args
        })
    }
}

fn configured() -> [Input; 2] {
    [Input::Of(&[0, 1, 0xff]), Input::Of(&[0, 1, 2, u32::MAX])]
}

fn set_computed(e: &mut Engine, tree: Ptr<Tree>, value: u32) {
    e.set(tree, Tree::m_bTreeComputed, value.to_le_bytes()[0]);
}

fn vector(e: &mut Engine, base: u32, data: u32, bytes: u32) {
    let proxy = block(e, 8, &[base]);
    e.mem.set_u32(base, proxy);
    words(e, base + 0x0c, &[data, data + bytes, data + bytes]);
}

fn instance_world(e: &mut Engine, source: Ptr<Tree>, had_instance: bool) {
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

#[test]
fn construct_instance() {
    Diff::new(entry!(
        0x00b0_36d0,
        speedtreert::construct_instance(Ptr<Tree>, Ptr<Tree>) -> Ptr<Tree>
    ))
    .speedtree()
    .family(&scene::SCENE)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .local_at(0x00b0_ddc0, 1, 4)
    .local_at(0x00b3_6b10, 2, 4)
    .setup(|e, case| {
        world(e);
        let source = tree(e);
        let mode = case.word(0);
        instance_world(e, source, mode == 1);
        if mode == 2 {
            throw_world(e, true);
            let list = e.get(source, Tree::m_pInstanceList).addr();
            e.mem.set_u32(list + 0x14, e.mem.u32(list + 0x10));
            throwing(e, ALLOCATE);
        }
        if mode == 3 {
            stub(e, ALLOCATE, 0);
        }
        let dest = e.new_object::<Tree>();
        e.mem.write(dest.addr(), &[0x6b; 0xa0]);
        vec![dest.addr(), source.addr()]
    })
    .expect_stops(|case| case.word(0) == 3)
    .run()
    .assert_same();
}

#[test]
fn make_instance() {
    Diff::new(entry!(
        0x00b0_5210,
        speedtreert::make_instance(Ptr<Tree>) -> Ptr<Tree>
    ))
    .object_case(&[Input::Of(&[0, 1, 2])], |e, source, c| {
        instance_world(e, source, false);
        if c.word(0) == 0 {
            stub(e, ALLOCATE, 0);
        }
        if c.word(0) == 2 {
            throw_world(e, false);
            throwing(e, ALLOCATE);
        }
        vec![]
    })
    .local_at(0x00b0_ddc0, 1, 4)
    .local_at(0x00b3_6b10, 2, 4)
    .family(&scene::SCENE)
    .run()
    .assert_same();
}

fn word_buffer(e: &mut Engine, address: u32, values: &[u32], spare: u32) {
    let length = 4 * u32::try_from(values.len()).unwrap();
    let data = block(e, (length + spare).max(4), values);
    vector(e, address, data, length);
    e.mem.set_u32(address + 0x14, data + length + spare);
}

fn tree_engine_compute_state(e: &mut Engine, tree: Ptr<Tree>) {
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
    let ptd = block(e, 0x214, &[]);
    thread_data(e, ptd);
    crt_fixture::install_clock(e, |_| 1000);
    stub(e, 0x0040_1030, 0);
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

fn lighting_state(e: &mut Engine, tree: Ptr<Tree>) {
    let engine = e.get(tree, Tree::m_pEngine).addr();
    let lighting = e.get(tree, Tree::m_pLightingEngine).addr();
    e.mem.set_u32(lighting + 0x38, 1);
    e.mem.set_u32(lighting + 0x74, 3);
    words(e, lighting + 0x48, &[THIRD, HALF, TENTH]);
    words(e, lighting + 0x60, &[TENTH, HALF, THIRD]);
    e.mem.set_u32(lighting + 0x70, TENTH);
    e.map(0x0101_e000, 0x1000);
    e.mem.set_f64(0x0101_e568, 255.0);
    trig_fixture::install_trig(e);
    e.mem.set_u8(0x011f_8d50, 1);
    words(
        e,
        0x011a_d168,
        &[ONE, 0, 0, ONE, THIRD, TENTH, HALF, TENTH, THIRD],
    );
    let levels = e.mem.alloc(0x30);
    let leaf = e.mem.alloc(0x4c);
    words(e, leaf + 4, &[THIRD, TENTH, HALF]);
    words(e, leaf + 0x1c, &[ONE, 0, 0]);
    e.mem.set_u32(leaf + 0x14, 0xff70_5030);
    let entries = block(e, 4, &[leaf]);
    vector(e, levels, entries, 4);
    vector(e, levels + 0x18, entries + 4, 0);
    e.mem.set_u32(engine + 0xd8, 2);
    e.mem.set_u32(engine + 0xec, levels);
}

fn shadow_state(e: &mut Engine, tree: Ptr<Tree>) {
    let shadow = block(e, 0x40, &[ONE, 0, 0, 0, ONE, 0]);
    e.set(tree, Tree::m_pProjectedShadow, Ptr::new(shadow));
    let embedded = e.get(tree, Tree::m_pEmbeddedTexCoords).addr();
    words(e, embedded + 0x34, &[0, 0, ONE, 0, 0, ONE, ONE, ONE]);
    for field in [Tree::m_pBranchGeometry, Tree::m_pFrondGeometry] {
        let geometry = e.get(tree, field).addr();
        let coords = geometry + 0x88;
        let vertex_count = (e.mem.u32(coords + 0x10) - e.mem.u32(coords + 0x0c)) / 12;
        let texture = e.mem.alloc(vertex_count * 8);
        vector(e, geometry + 0x148, texture, 0);
        e.mem.set_u32(geometry + 0x15c, texture + vertex_count * 8);
    }
}

fn compute_world(e: &mut Engine) {
    for page in [0x0102_2000, 0x0102_e000, 0x011f_9000] {
        e.map(page, 0x1000);
    }
    e.mem.set_u32(0x0127_0a6c, 1);
    crt_fixture::install_clock(e, |_| 1000);
}

fn shapes(e: &mut Engine, types: &[u32], dimensions: [u32; 3]) -> u32 {
    let vector_address = e.mem.alloc(0x18);
    let length = 0x1c * u32::try_from(types.len()).unwrap();
    let data = e.mem.alloc(length.max(4));
    for (index, &kind) in (0u32..).zip(types) {
        let shape = data + index * 0x1c;
        words(e, shape, &[kind, ONE, HALF, SIGNALING_NAN]);
        words(e, shape + 0x10, &dimensions);
    }
    vector(e, vector_address, data, length);
    vector_address
}

fn compute_fixture(
    diff: Diff,
    modes: &'static [u32],
    unordered_corner: Option<std::rc::Rc<std::cell::Cell<bool>>>,
) -> Diff {
    diff.object_case(&[Input::Of(modes), Input::Flag], move |e, tree, c| {
        let mode = c.word(0);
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
        stub(e, 0x0040_1030, 0);
        for (field, levels, points) in [
            (
                Tree::m_pBranchGeometry,
                1u32,
                [ONE, HALF, 0, THIRD, TENTH, HALF],
            ),
            (
                Tree::m_pFrondGeometry,
                2,
                match mode {
                    2 => [4.0, 5.0, -0.5, 1.0, 0.75, 2.0].map(f32::to_bits),
                    3 => [SIGNALING_NAN, HALF, ONE, THIRD, SIGNALING_NAN + 1, TENTH],
                    _ => [-0.75, -0.5, -0.25, 1.0, 1.5, 2.0].map(f32::to_bits),
                },
            ),
        ] {
            let geometry = e.get(tree, field).addr();
            if levels == 2 {
                let wind = e.get(tree, Tree::m_pWindEngine).addr();
                e.call(0x00b2_e810, &args![geometry, wind, 1]);
            }
            e.call(0x00b2_fb30, &args![geometry, levels]);
            if c.word(1) != 0 {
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
        if c.word(1) == 0 {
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
        e.mem
            .set_u32(engine + 0x124, if mode == 2 { HALF } else { THIRD });
        e.mem.set_u32(tree.addr() + 0x24, SIGNALING_NAN);
        set_computed(e, tree, u32::from(mode == 4));
        let matrix = match mode {
            1..=3 => {
                let matrix = e.mem.alloc(0x40);
                for i in 0..16u32 {
                    e.mem.set_f32(matrix + i * 4, (i + 1) as f32 * 0.125);
                }
                matrix
            }
            _ => 0,
        };
        if (2..=3).contains(&mode) || mode == 6 {
            let embedded = e.mem.alloc(0x54);
            let leaves = e.mem.alloc(0x40);
            let fronds = block(
                e,
                0x40,
                &[
                    ONE, HALF, THIRD, TENTH, 0, ONE, TENTH, HALF, TENTH, THIRD, HALF, ONE, THIRD,
                    0, ONE, TENTH,
                ],
            );
            words(e, embedded, &[2, leaves, 0, 0, 2, fronds]);
            let texture_indices = block(e, 4, &[0x0100]);
            vector(e, frond_geometry + 0x130, texture_indices, 2);
            for offset in [0x100, 0x118] {
                let uv = block(e, 16, &[ONE, HALF, THIRD, TENTH]);
                vector(e, frond_geometry + offset, uv, 16);
            }
            e.set(tree, Tree::m_pEmbeddedTexCoords, Ptr::new(embedded));
            e.set(tree, Tree::m_bHorizontalBillboard, 1);
            e.mem.set_u8(FROND_TEXTURE_FLAG, 0x43);
            lighting_state(e, tree);
        }
        if mode == 3 {
            let collision = shapes(e, &[0, 1, 2], [ONE, HALF, THIRD]);
            e.set(tree, Tree::m_pCollisionObjects, Ptr::new(collision));
        }
        if matches!(mode, 3 | 6) {
            shadow_state(e, tree);
        }
        if let Some(reached) = unordered_corner.clone() {
            // The executable's approximate square root turns a NaN sum of squares into
            // a finite distance. Isolate the comparison with an unordered return at
            // the all-minimum corner. Every other call uses the actual distance body.
            e.mem.set_u32(0x0101_6970, SIGNALING_NAN);
            e.register_double(0x00b0_4d40, move |e, a| {
                let minimum = SIGNALING_NAN | 0x0040_0000;
                if e.mem.u32(a[1]) == minimum && e.mem.u32(a[1] + 4) == minimum {
                    reached.set(true);
                    return float_ret(f64::from(f32::from_bits(minimum)));
                }
                float_ret(f64::from(scene::speedtree::distance(
                    e,
                    Ptr::new(a[0]),
                    Ptr::new(a[1]),
                )))
            });
        }
        if mode >= 5 {
            throw_world(e, c.word(1) != 0);
            throwing(e, if mode == 5 { ALLOCATE } else { 0x0065_78e0 });
        }
        vec![matrix, 0x731a, c.word(1)]
    })
    .max_calls(80_000)
    .stack_bytes(0x40)
    // Leaf extents use the Forms float-vector constructor and accessors.
    .ignore_calls(&[0x0068_15c0, 0x0065_de30, 0x0044_abf0])
    // Geometry lays out its short-vector rows in a separate frame on the typed side.
    .local_at(0x00b3_36a0, 0, 0x18)
    .translation_calls_plainly(&[0x00b3_2880, 0x00b3_2de0])
    .ignore_calls(&[0x00b3_3bd0, 0x00b3_4d90, 0x00b3_4450, 0x00b1_7f50])
    .ignore_calls(SQRT_IN_PLACE)
}

#[test]
fn compute() {
    Diff::new(entry!(
        0x00b0_44a0,
        speedtreert::compute(Ptr<Tree>, Ptr, u32, bool) -> u8
    ))
    .compute_cases(&[0, 1, 2, 3, 4, 5, 6], None)
    .family(&scene::SCENE)
    .run()
    .assert_same();

    let reached = std::rc::Rc::new(std::cell::Cell::new(false));
    Diff::new(entry!(
        0x00b0_44a0,
        speedtreert::compute(Ptr<Tree>, Ptr, u32, bool) -> u8
    ))
    .compute_cases(&[3], Some(reached.clone()))
    .goes_by_address(&[0x00b0_4d40, 0x00b0_8710, 0x00b0_2c90])
    .run()
    .assert_same();
    assert!(
        reached.get(),
        "the all-minimum corner did not reach the distance boundary"
    );
}

#[test]
fn transform_collision_shapes() {
    // The first dimension rounds to 0x002aaaa8 at 24 bits and 0x002aaaa9 at 53.
    Diff::new(entry!(
        0x00b0_4db0,
        speedtreert::transform_collision_shapes(Ptr, Ptr)
    ))
    .speedtree()
    .inputs(&[Input::Flag, Input::Of(&[0, 1])])
    .setup(|e, c| {
        world(e);
        let kinds: &[u32] = if c.word(0) == 0 { &[] } else { &[0, 1, 2, 3] };
        let last = if c.word(1) == 0 { ONE } else { SIGNALING_NAN };
        let shape = shapes(e, kinds, [0x0080_0001, 0x7fc0_0001, last]);
        let matrix = block(
            e,
            0x40,
            &[if c.word(1) == 0 {
                0x3eaa_aaa1
            } else {
                SIGNALING_NAN
            }],
        );
        e.mem.set_u32(matrix + 0x14, HALF);
        e.mem.set_u32(matrix + 0x28, ONE);
        vec![shape, matrix]
    })
    .stack_bytes(0x28)
    .run()
    .assert_same();
}

#[test]
fn transform_point() {
    for control_word in ROUNDING_BY_THREAD {
        Diff::new(entry!(0x00b0_5000, speedtreert::transform_point(Ptr, Ptr, Ptr) -> Ptr))
            .speedtree()
            .control_words(&[control_word])
            .inputs(&[Input::Of(&[0, 1, 2]), Input::F32, Input::F32, Input::F32])
            .float_sweep(32)
            .max_cases(108)
            .setup(|e, c| {
                let point = block(
                    e,
                    12,
                    &[c.f32(1).to_bits(), c.f32(2).to_bits(), c.f32(3).to_bits()],
                );
                let matrix = block(
                    e,
                    0x40,
                    &[
                        0x3f80_0001,
                        0x3f80_0001,
                        0x7fc0_0001,
                        0,
                        ONE,
                        HALF,
                        SIGNALING_NAN,
                        0,
                        0xbf80_0000,
                        HALF,
                        ONE,
                        0,
                        HALF,
                        ONE,
                        SIGNALING_NAN,
                        0,
                    ],
                );
                let out = match c.word(0) {
                    1 => point,
                    2 => matrix,
                    _ => e.mem.alloc(12),
                };
                vec![point, out, matrix]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn embedded_coords() {
    Diff::new(entry!(
        0x00b0_50d0,
        speedtreert::destruct_embedded_coords(Ptr)
    ))
    .speedtree()
    .setup(|e, _| {
        world(e);
        vec![e.mem.alloc(0x54)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x00b0_5130, speedtreert::construct_embedded_coords(Ptr) -> Ptr))
        .speedtree()
        .setup(|e, _| {
            world(e);
            let record = block(e, 0x54, &[u32::MAX; 21]);
            vec![record]
        })
        .run()
        .assert_same();
}

#[test]
fn delete_transient_data() {
    Diff::new(entry!(
        0x00b0_53e0,
        speedtreert::delete_transient_data(Ptr<Tree>)
    ))
    .object_case(&[Input::Flag], |e, tree, c| {
        let engine = e.get(tree, Tree::m_pEngine).addr();
        e.mem.set_u8(engine + 0x21, c.word(0).to_le_bytes()[0]);
        e.mem.set_cstr(0x010a_49f4, b"transient");
        vec![]
    })
    .run()
    .assert_same();
}

fn file_access(e: &mut Engine) {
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

fn throw_world(e: &mut Engine, typed: bool) {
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
    // `vsprintf` runs (the CRT's) in the thread's data block, a new one (the CRT's 0x214 bytes)
    // where the world gave none, over formats that are the message itself.
    let mut ptd = e.call(FLS_GETTER, &[]).u32();
    if ptd == 0 {
        ptd = block(e, 0x214, &[]);
        thread_data(e, ptd);
    }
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

fn throwing(e: &mut Engine, address: u32) {
    let vtable = block(e, 8, &[0, 0x0f20_0010]);
    let object = block(e, 0xc, &[vtable]);
    let mut fired = false;
    e.register_double(address, move |e, a| {
        if address == ALLOCATE && std::mem::replace(&mut fired, true) {
            // The catch block can allocate its error message after the injected failure.
            return ret(e.mem.alloc(a[1].max(1)));
        }
        e.call(CXX_THROW, &args![object, THROW_INFO])
    });
}

fn tree_header() -> Vec<u8> {
    let mut bytes = Vec::new();
    append_words(&mut bytes, &[1000, 3]);
    bytes.extend_from_slice(b"spt");
    append_words(
        &mut bytes,
        &[1002, 2001, HALF, 1003, 1004, 0xbb9, 2, 1005, 1001],
    );
    bytes
}

fn tree_loader_state(e: &mut Engine, tree: Ptr<Tree>) {
    parse_error::configure(e);
    let header = block(e, 4, &[0x0074_7073]);
    e.mem.set_u32(0x011a_d36c, header);
    e.mem.set_cstr(0x010a_56b8, b"bad begin");
    e.mem.set_cstr(0x010a_5678, b"bad tag");
    let engine = e.get(tree, Tree::m_pEngine).addr();
    e.mem.set_f32(engine + 0x18, -1.0);
    e.mem.set_u32(engine + 0x3c, 15);
}

#[test]
fn load_tree() {
    Diff::new(entry!(
        0x00b0_5420,
        speedtreert::load_tree(Ptr<Tree>, u32) -> u8
    ))
    .object_case(
        &[Input::Of(&[0, 1, 2, 3, 4, 5, 6]), Input::Flag],
        |e, tree, c| {
            let mode = c.word(0);
            let name = block(e, 8, &[0x0065_6572]);
            throw_world(e, c.word(1) != 0);
            file_access(e);
            tree_loader_state(e, tree);
            let bytes = if mode == 6 { tree_header() } else { vec![7; 4] };
            let size = u32::try_from(bytes.len()).unwrap();
            let vtable = e.mem.alloc(0x2c);
            words(e, vtable, &[0x0f10_0000, 0, 0x0f10_0030]);
            e.mem.set_u32(vtable + 0x28, 0x0f10_0020);
            let file = block(e, 0xc, &[vtable, 0, 0x0f10_0010]);
            stub(e, FILE_FINDER, if mode == 1 { 0 } else { file });
            stub(
                e,
                0x0f10_0020,
                match mode {
                    2 => 0,
                    5 => u32::MAX,
                    _ => size,
                },
            );
            stub(e, 0x0f10_0000, 0);
            e.register_double(0x0f10_0010, move |e, a| {
                assert_eq!(e.mem.u32(a[3]), 1);
                e.mem.write(a[1], &bytes);
                ret(if mode == 3 { 2 } else { a[2] })
            });
            vec![if mode == 0 { 0 } else { name }]
        },
    )
    .local_at(0x00b0_ecf0, 4, 1)
    .local_at(0x0f10_0010, 3, 4)
    .local_at(FORMAT, 0, 0x1c)
    .local_at(CXX_THROW, 0, 0xc)
    .local_at(0x00ec_78f1, 0, 0xc)
    .ignore_calls(STRING_IN_PLACE)
    .run()
    .assert_same();
}

fn append_words(bytes: &mut Vec<u8>, words: &[u32]) {
    bytes.extend(words.iter().flat_map(|word| word.to_le_bytes()));
}

fn tree_from_memory_case(
    e: &mut Engine,
    tree: Ptr<Tree>,
    mode: u32,
    alternate: bool,
    reached: std::rc::Rc<std::cell::Cell<u32>>,
) -> [u32; 2] {
    file_access(e);
    throw_world(e, alternate);
    tree_loader_state(e, tree);
    if mode == 5 {
        throwing(e, 0x0065_7b50);
    }
    e.register_double(0x0044_d670, |e, _| ret(e.mem.alloc(8)));
    let lod_method = if alternate { 2 } else { 1 };
    let mut bytes = tree_header();
    match mode {
        0 => bytes[0] = 0,
        2 | 3 => {
            append_words(
                &mut bytes,
                &[8000, 8002, 0, 8001, 9000, 9002, lod_method, 9001],
            );
        }
        4 => bytes[11] = 0,
        _ => {}
    }
    if mode == 3 {
        let info = block(e, 0x78, &[]);
        let engine = e.get(tree, Tree::m_pEngine).addr();
        word_buffer(e, engine + 0x60, &[info], 0);
        append_words(
            &mut bytes,
            &[
                10000, 10002, 0, 10001, 11000, 11002, 2, 11001, 12000, 12002, TENTH, THIRD, HALF,
                ONE, 12001, 13000, 13002, 5, 13001, 15000, 0x3a9a,
            ],
        );
        bytes.push(1);
        append_words(&mut bytes, &[0x3a9b, THIRD, 0x3a99, 16000]);
        for tag in 0x3e82..=0x3e8c {
            append_words(&mut bytes, &[tag, if tag == 0x3e83 { 3 } else { TENTH }]);
        }
        append_words(
            &mut bytes,
            &[
                0x3e81, 16013, 42, 16014, TENTH, 18000, 18002, ONE, 0, 0, 18001, 19000, 19099,
                19001, 20000, 20005,
            ],
        );
        append_words(&mut bytes, &[THIRD; 8]);
        append_words(
            &mut bytes,
            &[20001, 21000, 1.75f32.to_bits(), 21001, SIGNALING_NAN, 22000],
        );
        bytes.push(1);
        append_words(&mut bytes, &[0, 8000, 8002, 0x7f, 8001]);
    }
    let size = u32::try_from(bytes.len()).unwrap();
    if matches!(mode, 2 | 3) {
        e.mem.set_u8(0x011f_8c04, 0x6b);
        e.register_double(CXX_THROW, |_, a| panic!("valid tree threw {:#x}", a[1]));
        let observed = reached;
        e.register_double(0x0065_7f60, move |e, a| {
            let vector = a[0];
            let first = e.mem.u32(vector + 0x0c);
            if e.mem.u32(vector + 0x10).wrapping_sub(first) == size {
                let expected = if mode == 2 { size } else { size - 12 };
                assert_eq!(e.mem.u32(vector - 4), expected);
                assert_eq!(e.mem.u8(0x011f_8c04), if mode == 2 { 0x6b } else { 1 });
                observed.set(observed.get() | (1 << mode));
            }
            e.mem.set_u32(vector + 0x10, first);
            Ret::default()
        });
    }
    let data = e.mem.alloc(size.max(1));
    e.mem.write(data, &bytes);
    e.set(tree, Tree::m_eLeafLodMethod, lod_method);
    [data, size]
}

#[test]
fn load_tree_from_memory() {
    let reached = std::rc::Rc::new(std::cell::Cell::new(0u32));
    let observed = reached.clone();
    Diff::new(entry!(
        0x00b0_59e0,
        speedtreert::load_tree_from_memory(Ptr<Tree>, u32, u32) -> u8
    ))
    .object_case(
        &[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Flag],
        move |e, tree, c| {
            tree_from_memory_case(e, tree, c.word(0), c.word(1) != 0, observed.clone()).to_vec()
        },
    )
    .local_at(PARSE_HEADER, 1, 0x1c)
    .local_at(0x00b0_ecf0, 4, 1)
    .local_at(FORMAT, 0, 0x1c)
    .ignore_calls(STRING_IN_PLACE)
    .run()
    .assert_same();
    assert_eq!(reached.get(), (1 << 2) | (1 << 3));

    for mode in [2, 3] {
        let mut e = Engine::new_untyped_for_test();
        world(&mut e);
        let tree = tree(&mut e);
        let [data, size] = tree_from_memory_case(&mut e, tree, mode, false, reached.clone());
        assert_eq!(e.call(0x00b0_59e0, &args![tree, data, size]).u32(), 1);
    }
}

#[test]
fn construct_file_access() {
    Diff::new(entry!(0x00b0_6090, speedtreert::construct_file_access(Ptr, u32, i32) -> Ptr))
        .speedtree()
        .inputs(&[Input::Of(&[0, 3, u32::MAX]), Input::Flag])
        .local_at(0x00b0_ecf0, 4, 1)
        .expect_stops(|c| c.word(0) == u32::MAX)
        .setup(|e, c| {
            world(e);
            file_access(e);
            let out = if c.word(1) == 0 {
                block(e, 0x1c, &[99])
            } else {
                block(e, 0x1c, &[0x6b6b_6b6b; 7])
            };
            let data = block(e, 4, &[0xba12_3400]);
            vec![out, data, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn parse_bool() {
    Diff::new(entry!(0x00b0_6180, speedtreert::parse_bool(Ptr) -> bool))
        .speedtree()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            let access = block(e, 0x1c, &[c.word(0)]);
            let data = block(e, 4, &[0x007e_0000]);
            vector(e, access + 4, data, 2);
            vec![access]
        })
        .run()
        .assert_same();
}

#[test]
fn destruct_file_access() {
    Diff::new(entry!(0x00b0_61e0, speedtreert::destruct_file_access(Ptr)))
        .speedtree()
        .setup(|e, _| {
            world(e);
            file_access(e);
            let access = e.mem.alloc(0x1c);
            let data = e.mem.alloc(4);
            vector(e, access + 4, data, 4);
            vec![access]
        })
        .run()
        .assert_same();
}

#[test]
fn get_tree_size() {
    Diff::new(entry!(
        0x00b0_6260,
        speedtreert::get_tree_size(Ptr<Tree>, u32, u32)
    ))
    .object_case(&[], |e, tree, _| {
        let engine = e.get(tree, Tree::m_pEngine).addr();
        words(e, engine + 0x4c, &[SIGNALING_NAN, THIRD]);
        vec![e.mem.alloc(4), e.mem.alloc(4)]
    })
    .run()
    .assert_same();
}

#[test]
fn set_tree_size() {
    Diff::new(entry!(
        0x00b0_6280,
        speedtreert::set_tree_size(Ptr<Tree>, f32, f32)
    ))
    .object_case(&[Input::Flag, Input::F32, Input::F32], |e, t, c| {
        let engine = e.get(t, Tree::m_pEngine).addr();
        e.mem.set_u8(engine + 0x21, c.word(0).to_le_bytes()[0]);
        vec![c.f32(1).to_bits(), c.f32(2).to_bits()]
    })
    .max_cases(80)
    .run()
    .assert_same();
}

#[test]
fn branch_wind_level() {
    Diff::new(entry!(
        0x00b0_6440,
        speedtreert::branch_wind_level(Ptr<Tree>) -> u32
    ))
    .object_case(&[Input::Flag], |e, t, c| {
        let engine = e.get(t, Tree::m_pEngine).addr();
        e.mem.set_u8(engine + 0x21, c.word(0).to_le_bytes()[0]);
        e.mem.set_u32(engine + 0x48, u32::MAX);
        vec![]
    })
    .run()
    .assert_same();
}

fn computed_word(e: &mut Engine, tree: Ptr<Tree>, c: &Case) -> Vec<u32> {
    set_computed(e, tree, c.word(0));
    vec![c.word(1)]
}

#[test]
fn set_branch_lighting_method() {
    Diff::new(entry!(
        0x00b0_6660,
        speedtreert::set_branch_lighting_method(Ptr<Tree>, u32)
    ))
    .object_case(&configured(), computed_word)
    .run()
    .assert_same();
}

#[test]
fn set_leaf_lighting_method() {
    Diff::new(entry!(
        0x00b0_6810,
        speedtreert::set_leaf_lighting_method(Ptr<Tree>, u32)
    ))
    .object_case(&configured(), computed_word)
    .run()
    .assert_same();
}

#[test]
fn set_frond_lighting_method() {
    Diff::new(entry!(
        0x00b0_69c0,
        speedtreert::set_frond_lighting_method(Ptr<Tree>, u32)
    ))
    .object_case(&configured(), computed_word)
    .run()
    .assert_same();
}

#[test]
fn get_camera() {
    Diff::new(entry!(0x00b0_6b70, speedtreert::get_camera(u32, u32)))
        .speedtree()
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            world(e);
            words(e, POSITION, &[ONE, HALF, SIGNALING_NAN]);
            words(e, DIRECTION, &[0, SIGNALING_NAN, ONE]);
            vec![
                if c.word(0) == 1 { e.mem.alloc(12) } else { 0 },
                if c.word(1) == 1 { e.mem.alloc(12) } else { 0 },
            ]
        })
        .stack_bytes(0x18)
        .run()
        .assert_same();
}

fn tree_list(e: &mut Engine, trees: &[Ptr<Tree>]) {
    stubs(e, &[0x00fd_f05c, 0x00fd_f100]);
    let trees: Vec<_> = trees.iter().map(|t| t.addr()).collect();
    let size = 4 * u32::try_from(trees.len()).unwrap();
    let data = block(e, size.max(4), &trees);
    vector(e, TREE_LIST, data, size);
}

#[test]
fn set_camera() {
    for control_word in ROUNDING_BY_THREAD {
        Diff::new(entry!(0x00b0_6c10, speedtreert::set_camera(u32, u32)))
            .speedtree_doubling_atan2()
            .control_words(&[control_word])
            .inputs(&[Input::Of(&[8, 9, 0, 1, 2, 3, 4, 5, 6, 7]), Input::F32])
            .max_cases(80)
            .setup(|e, c| {
                world(e);
                tree_list(e, &[]);
                let first = |a: &[u32]| f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32));
                e.register_double(0x00ec_9760, move |_, a| {
                    float_ret(first(a).atan2(first(&a[2..])))
                });
                e.register_double(0x00ec_9f30, move |_, a| float_ret(first(a).cos()));
                e.register_double(0x00ec_a060, move |_, a| float_ret(first(a).sin()));
                e.register_double(0x00ec_9610, |_, a| {
                    let bits = u64::from(a[0]) | (u64::from(a[1]) << 32);
                    float_ret(f64::from_bits(bits).asin())
                });
                let mode = c.word(0);
                let pos = block(
                    e,
                    12,
                    &[
                        u32::from(mode == 3),
                        u32::from(mode == 4),
                        u32::from(mode == 5),
                    ],
                );
                let dir = block(
                    e,
                    12,
                    &[
                        u32::from(mode == 6),
                        u32::from(mode == 7),
                        match mode {
                            8 => c.f32(1).to_bits(),
                            // At z = 3/8 the stored blend is 0x3f2ed461 at 24 bits
                            // and 0x3f2ed460 at 53 bits.
                            9 => 0x3ec0_0000,
                            _ => 0,
                        },
                    ],
                );
                vec![
                    if c.word(0) == 0 { 0 } else { pos },
                    if c.word(0) == 1 { 0 } else { dir },
                ]
            })
            .stack_bytes(0x3c)
            .run()
            .assert_same();
    }
}

#[test]
fn set_time() {
    Diff::new(entry!(0x00b0_7060, speedtreert::set_time(f32)))
        .speedtree()
        .inputs(&[Input::F32])
        .setup(|e, c| {
            world(e);
            tree_list(e, &[]);
            c.words()
        })
        .run()
        .assert_same();
}

#[test]
fn set_leaf_rocking() {
    Diff::new(entry!(
        0x00b0_71c0,
        speedtreert::set_leaf_rocking(Ptr<Tree>, u8)
    ))
    .object_case(&[Input::Word], |_, _, c| c.words())
    .run()
    .assert_same();
}

#[test]
fn set_num_leaf_rocking_groups() {
    Diff::new(entry!(
        0x00b0_71f0,
        speedtreert::set_num_leaf_rocking_groups(Ptr<Tree>, u32)
    ))
    .object_case(&configured(), computed_word)
    .run()
    .assert_same();
}

fn leaf_float_fixture(e: &mut Engine, t: Ptr<Tree>, c: &Case) -> Vec<u32> {
    if c.word(0) == 0 {
        e.set(t, Tree::m_pEngine, Ptr::NULL);
    }
    vec![c.f32(1).to_bits()]
}

#[test]
fn set_leaf_info_08() {
    Diff::new(entry!(
        0x00b0_7390,
        speedtreert::set_leaf_info_08(Ptr<Tree>, f32)
    ))
    .object_case(&[Input::Flag, Input::F32], leaf_float_fixture)
    .run()
    .assert_same();
}

#[test]
fn set_leaf_dimming_scalar() {
    Diff::new(entry!(
        0x00b0_73c0,
        speedtreert::set_leaf_dimming_scalar(Ptr<Tree>, f32)
    ))
    .object_case(&[Input::Flag, Input::F32], leaf_float_fixture)
    .run()
    .assert_same();
}

#[test]
fn set_leaf_info_38() {
    Diff::new(entry!(
        0x00b0_7490,
        speedtreert::set_leaf_info_38(Ptr<Tree>, f32)
    ))
    .object_case(&[Input::Flag, Input::F32], leaf_float_fixture)
    .run()
    .assert_same();
}

#[test]
fn set_leaf_info_3c() {
    Diff::new(entry!(
        0x00b0_74c0,
        speedtreert::set_leaf_info_3c(Ptr<Tree>, f32)
    ))
    .object_case(&[Input::Flag, Input::F32], leaf_float_fixture)
    .run()
    .assert_same();
}

fn trunk_fixture(e: &mut Engine, t: Ptr<Tree>, c: &Case) -> Vec<u32> {
    let engine = e.get(t, Tree::m_pEngine).addr();
    let geom = block(
        e,
        0x20,
        &[0, 0, 0, 0, 0, 0, c.f32(1).to_bits(), c.f32(1).to_bits()],
    );
    if c.word(0) == 0 {
        e.set(t, Tree::m_pEngine, Ptr::NULL);
    }
    if c.word(0) == 2 {
        e.mem.set_u32(engine + 0x5c, geom);
    }
    vec![]
}

#[test]
fn trunk_width() {
    Diff::new(entry!(
        0x00b0_73f0,
        speedtreert::trunk_width(Ptr<Tree>) -> f32
    ))
    .object_case(&[Input::Of(&[0, 1, 2]), Input::F32], trunk_fixture)
    .run()
    .assert_same();
}

#[test]
fn trunk_length() {
    Diff::new(entry!(
        0x00b0_7440,
        speedtreert::trunk_length(Ptr<Tree>) -> f32
    ))
    .object_case(&[Input::Of(&[0, 1, 2]), Input::F32], trunk_fixture)
    .run()
    .assert_same();
}

fn wind_method_fixture(e: &mut Engine, t: Ptr<Tree>, _: &Case) -> Vec<u32> {
    let wind = e.get(t, Tree::m_pWindEngine).addr();
    words(e, wind + 8, &[1, 0x8000_0000, 3]);
    vec![]
}

#[test]
fn leaf_wind_method() {
    Diff::new(entry!(
        0x00b0_74f0,
        speedtreert::leaf_wind_method(Ptr<Tree>) -> u32
    ))
    .object_case(&[], wind_method_fixture)
    .run()
    .assert_same();
}

#[test]
fn branch_wind_method() {
    Diff::new(entry!(
        0x00b0_76c0,
        speedtreert::branch_wind_method(Ptr<Tree>) -> u32
    ))
    .object_case(&[], wind_method_fixture)
    .run()
    .assert_same();
}

#[test]
fn frond_wind_method() {
    Diff::new(entry!(
        0x00b0_78e0,
        speedtreert::frond_wind_method(Ptr<Tree>) -> u32
    ))
    .object_case(&[], wind_method_fixture)
    .run()
    .assert_same();
}

#[test]
fn set_leaf_wind_method() {
    Diff::new(entry!(
        0x00b0_7510,
        speedtreert::set_leaf_wind_method(Ptr<Tree>, u32)
    ))
    .object_case(&configured(), computed_word)
    .run()
    .assert_same();
}

fn geometry_wind_fixture(e: &mut Engine, t: Ptr<Tree>, c: &Case) -> Vec<u32> {
    set_computed(e, t, c.word(0));
    let wind = e.get(t, Tree::m_pWindEngine).addr();
    words(e, wind + 8, &[c.word(2), c.word(2)]);
    let flag_bytes = e.mem.alloc(4);
    for field in [Tree::m_pBranchGeometry, Tree::m_pFrondGeometry] {
        let geom = e.get(t, field).addr();
        e.mem.set_u32(geom + 0x0c, flag_bytes);
        e.mem.set_u8(geom + 0x12, 1);
        let empty_row = e.mem.alloc(0x18);
        vector(e, geom + 0x58, empty_row, 0x18);
    }
    vec![c.word(1)]
}

#[test]
fn set_branch_wind_method() {
    Diff::new(entry!(
        0x00b0_76e0,
        speedtreert::set_branch_wind_method(Ptr<Tree>, u32)
    ))
    .object_case(
        &[Input::Flag, Input::Of(&[1, 2, 3]), Input::Flag],
        geometry_wind_fixture,
    )
    .run()
    .assert_same();
}

#[test]
fn set_frond_wind_method() {
    Diff::new(entry!(
        0x00b0_7900,
        speedtreert::set_frond_wind_method(Ptr<Tree>, u32)
    ))
    .object_case(
        &[Input::Flag, Input::Of(&[1, 2, 3]), Input::Flag],
        geometry_wind_fixture,
    )
    .run()
    .assert_same();
}

#[test]
fn set_wind_strength() {
    Diff::new(entry!(
        0x00b0_7b00,
        speedtreert::set_wind_strength(Ptr<Tree>, f32, f32, f32) -> f32
    ))
    .object_case(
        &[
            Input::Of(&[0, 1, 2, 3]),
            Input::F32,
            Input::Flag,
            Input::Flag,
        ],
        |e, t, c| {
            let mode = c.word(0);
            let wind = e.get(t, Tree::m_pWindEngine).addr();
            words(
                e,
                wind,
                &[
                    SIGNALING_NAN,
                    HALF,
                    u32::from(mode != 0),
                    u32::from(mode != 0),
                    u32::from(mode == 1),
                    u32::from(mode == 2),
                    THIRD,
                    THIRD,
                ],
            );
            e.mem.set_f32(WIND_TIME, 1.7);
            if mode == 3 {
                e.set(t, Tree::m_pBranchGeometry, Ptr::NULL);
                e.set(t, Tree::m_pFrondGeometry, Ptr::NULL);
            }
            for field in [Tree::m_pBranchGeometry, Tree::m_pFrondGeometry] {
                let geom = e.get(t, field);
                if !geom.is_null() {
                    e.mem.set_u8(geom.addr() + 0x12, 0x7f);
                }
            }
            vec![
                c.f32(1).to_bits(),
                if c.word(2) == 1 {
                    (-1.0f32).to_bits()
                } else {
                    SIGNALING_NAN
                },
                if c.word(3) == 1 {
                    (-1.0f32).to_bits()
                } else {
                    ONE
                },
            ]
        },
    )
    .max_cases(120)
    .run()
    .assert_same();
}

fn matrices(e: &mut Engine, table: u32, mode: u32) {
    let data = block(e, 0x80, &[HALF; 32]);
    e.mem.set_u32(table + 4, data);
    e.mem.set_u16(table, 2);
    if mode == 2 {
        stub(e, ALLOCATE, 0);
    }
}

#[test]
fn cpu_leaf_wind_skips_the_rocking_flag() {
    Diff::new(entry!(
        0x00b0_7b00,
        speedtreert::set_wind_strength(Ptr<Tree>, f32, f32, f32) -> f32
    ))
    .object_case(&[], |e, t, _| {
        // The wind engine `00b37470` updates lies over the tree, its `+4` (the strength it
        // stores) on the tree's `m_pWindEngine`. The strength is the address of a second wind
        // engine whose leaf method (`+0x10`, 1) ends a page: the reads after the update find
        // that one, and its rocking flag (`+0x14`) is unmapped.
        e.map(0x030f_0000, 0x1000);
        let after = 0x030f_0fec;
        e.mem.set_u32(after + 0x10, 1);
        e.set(t, Tree::m_pWindEngine, Ptr::new(t.addr() + 0x0c));
        vec![after, 0, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn resize_wind_matrices() {
    Diff::new(entry!(
        0x00b0_7f20,
        speedtreert::resize_wind_matrices(Ptr, u16)
    ))
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 2, 3, 0x1234_0002])])
    .expect_stops(|c| c.word(0) == 2 && c.word(1) == 3)
    .setup(|e, c| {
        world(e);
        let table = e.mem.alloc(8);
        matrices(e, table, c.word(0));
        vec![table, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn set_num_wind_matrices() {
    Diff::new(entry!(0x00b0_7db0, speedtreert::set_num_wind_matrices(u16)))
        .speedtree()
        .inputs(&[Input::Of(&[0, 2, 3, 0xff00_0002])])
        .setup(|e, c| {
            world(e);
            matrices(e, MATRIX_COUNT, 0);
            c.words()
        })
        .run()
        .assert_same();
}

#[test]
fn set_local_matrices() {
    Diff::new(entry!(
        0x00b0_8050,
        speedtreert::set_local_matrices(Ptr<Tree>, u32, u32)
    ))
    .object_case(
        &[
            Input::Flag,
            Input::Of(&[0, 1, 3, 4, u32::MAX]),
            Input::Of(&[0, 1, 2, 4]),
        ],
        |e, t, c| {
            set_computed(e, t, c.word(0));
            vec![c.word(1), c.word(2)]
        },
    )
    .run()
    .assert_same();
}

#[test]
fn set_discrete_leaf_lod() {
    Diff::new(entry!(0x00b0_84f0, speedtreert::set_discrete_leaf_lod(u32)))
        .speedtree()
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            e.mem.set_u32(0x011f_8b78, 0xdead_beef);
            c.words()
        })
        .run()
        .assert_same();
}

#[test]
fn set_lod_distances() {
    Diff::new(entry!(
        0x00b0_8500,
        speedtreert::set_lod_distances(Ptr<Tree>, f32, f32)
    ))
    .object_case(&[Input::F32, Input::F32], |_, _, c| c.words())
    .max_cases(60)
    .run()
    .assert_same();
}

#[test]
fn get_discrete_frond_lod_level() {
    // Four levels and 0x3e800001 produce level 3 on main and 2 on a loading thread.
    for control_word in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x00b0_85a0,
            speedtreert::get_discrete_frond_lod_level(Ptr<Tree>, f32) -> u16
        ))
        .object_case(
            &[
                Input::Of(&[4, 0, 1, 3, 11, 0x8000, 0xffff]),
                Input::F32,
                Input::Flag,
                Input::Flag,
            ],
            |e, t, c| {
                e.set(
                    t,
                    Tree::m_usNumFrondLodLevels,
                    u16::try_from(c.word(0)).unwrap(),
                );
                let engine = e.get(t, Tree::m_pEngine).addr();
                e.mem.set_u32(engine + 0x14, 0x3eaa_aaab);
                e.mem.set_u32(0x0127_0a6c, c.word(2));
                vec![match (c.word(3), c.f32(1).to_bits()) {
                    (0, _) => (-1.0f32).to_bits(),
                    (_, ONE) => 0x3e80_0001,
                    (_, bits) => bits,
                }]
            },
        )
        .control_words(&[control_word])
        .family(&scene::SCENE)
        .max_cases(88)
        .run()
        .assert_same();
    }
}

#[test]
fn frond_lod_count() {
    Diff::new(entry!(
        0x00b0_8730,
        speedtreert::frond_lod_count(Ptr<Tree>) -> u16
    ))
    .object_case(&[Input::Of(&[0, 3, 0x8000, 0xffff])], |e, t, c| {
        e.mem.set_u32(t.addr() + 0x64, 0x193b_0000 | c.word(0));
        vec![]
    })
    .run()
    .assert_same();
}

fn branch_geometry(e: &mut Engine, t: Ptr<Tree>, present: bool) {
    if !present {
        e.set(t, Tree::m_pBranchGeometry, Ptr::NULL);
    }
}

#[test]
fn clear_branch_colors() {
    Diff::new(entry!(
        0x00b0_8750,
        speedtreert::clear_branch_colors(Ptr<Tree>)
    ))
    .object_case(&[Input::Flag], |e, t, c| {
        branch_geometry(e, t, c.word(0) == 1);
        stub(e, 0x00ac_2f70, 0);
        vec![]
    })
    .run()
    .assert_same();
}

fn word_vector(e: &mut Engine, base: u32) {
    let data = block(e, 8, &[0xdead_beef, 0xfeed_face]);
    vector(e, base, data, 8);
}

#[test]
fn clear_branch_wind() {
    Diff::new(entry!(
        0x00b0_8780,
        speedtreert::clear_branch_wind(Ptr<Tree>)
    ))
    .object_case(&[Input::Flag], |e, t, c| {
        let geom = e.get(t, Tree::m_pBranchGeometry).addr();
        word_vector(e, geom + 0x160);
        branch_geometry(e, t, c.word(0) == 1);
        let empty = e.mem.alloc(4);
        vector(e, geom + 0x178, empty, 0);
        vec![]
    })
    .local_at(0x0065_f550, 1, 8)
    .local_at(0x0044_a170, 1, 8)
    .local_at(0x0065_e000, 0, 8)
    .local_at(0x0044_a1a0, 1, 8)
    .local_at(0x0065_ded0, 1, 8)
    .local_at(0x0065_dfd0, 0, 8)
    .local_at(0x0065_dfd0, 1, 8)
    .run()
    .assert_same();
}

#[test]
fn delete_transient_geometry() {
    Diff::new(entry!(
        0x00b0_87d0,
        speedtreert::delete_transient_geometry(Ptr<Tree>)
    ))
    .object_case(
        &[Input::Of(&[0, 1, 2]), Input::Flag, Input::Flag],
        |e, t, c| {
            let shadow = if c.word(0) == 0 { 0 } else { e.mem.alloc(0x40) };
            if shadow != 0 {
                e.mem
                    .set_u32(shadow + 0x3c, if c.word(0) == 1 { 15 } else { 31 });
                let string = e.mem.alloc(32);
                e.mem.set_u32(shadow + 0x28, string);
                stub(e, 0x0064_df10, 0);
            }
            e.set(t, Tree::m_pProjectedShadow, Ptr::new(shadow));
            for field in [Tree::m_pBranchGeometry, Tree::m_pFrondGeometry] {
                word_vector(e, e.get(t, field).addr() + 0x148);
            }
            branch_geometry(e, t, c.word(1) == 1);
            if c.word(2) == 0 {
                e.set(t, Tree::m_pFrondGeometry, Ptr::NULL);
            }
            vec![]
        },
    )
    .local_at(0x0065_f550, 1, 8)
    .local_at(0x0044_a170, 1, 8)
    .local_at(0x0065_e000, 0, 8)
    .local_at(0x0044_a1a0, 1, 8)
    .local_at(0x0065_ded0, 1, 8)
    .local_at(0x0065_dfd0, 0, 8)
    .local_at(0x0065_dfd0, 1, 8)
    .run()
    .assert_same();
}

#[test]
fn delete_leaf_geometry_data() {
    Diff::new(entry!(
        0x00b0_88b0,
        speedtreert::delete_leaf_geometry_data(Ptr<Tree>)
    ))
    .object_case(&[Input::Flag], |e, t, c| {
        if c.word(0) == 0 {
            e.set(t, Tree::m_pLeafGeometry, Ptr::NULL);
        }
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn delete_branch_geometry() {
    Diff::new(entry!(
        0x00b0_88d0,
        speedtreert::delete_branch_geometry(Ptr<Tree>)
    ))
    .object_case(&[Input::Of(&[0, 1, 2, 3, 4, 5])], |e, t, c| {
        let mode = c.word(0);
        let geom = e.get(t, Tree::m_pBranchGeometry);
        let engine = e.get(t, Tree::m_pEngine).addr();
        e.mem.set_u32(engine + 0x5c, geom.addr());
        set_computed(e, t, u32::from(mode != 0));
        branch_geometry(e, t, mode != 1);
        if mode == 2 {
            let instance = Ptr::new(e.mem.alloc(0x14));
            e.set(t, Tree::m_pInstanceData, instance);
        }
        let count = e.get(t, Tree::m_pInstanceRefCount).addr();
        e.mem.set_u32(count, if mode == 3 { 2 } else { 1 });
        if mode == 4 {
            e.set(t, Tree::m_pEngine, Ptr::NULL);
        }
        if !geom.is_null() {
            e.call(0x00b2_e810, &args![geom, 0, 1]);
        }
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn get_bounding_box() {
    Diff::new(entry!(
        0x00b0_8c80,
        speedtreert::get_bounding_box(Ptr<Tree>, u32)
    ))
    .object_case(&[Input::Flag], |e, t, c| {
        words(
            e,
            e.get(t, Tree::m_pTreeSizes).addr(),
            &[0, 1, ONE, HALF, SIGNALING_NAN, 9],
        );
        vec![if c.word(0) == 1 { e.mem.alloc(0x18) } else { 0 }]
    })
    .run()
    .assert_same();
}

#[test]
fn compute_leaf_static_lighting() {
    for control_word in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x00b0_8cc0,
            speedtreert::compute_leaf_static_lighting(Ptr<Tree>)
        ))
        .object_case(&[Input::F32, Input::F32], |e, t, c| {
            let curve = c.f32(0).to_bits();
            let bound = c.f32(1).to_bits();
            words(
                e,
                e.get(t, Tree::m_pTreeSizes).addr(),
                &[curve, bound, 0x0080_0001, bound, curve, 2],
            );
            lighting_state(e, t);
            let engine = e.get(t, Tree::m_pEngine).addr();
            e.mem.set_u32(engine + 0xd8, 0x1234_0002);
            vec![]
        })
        .control_words(&[control_word])
        .family(&scene::SCENE)
        .ignore_calls(SQRT_IN_PLACE)
        .max_cases(56)
        .local_at(0x00b2_a210, 1, 12)
        .run()
        .assert_same();
    }
}

#[test]
fn notify_trees() {
    Diff::new(entry!(0x00b0_8ec0, speedtreert::notify_trees(i32)))
        .speedtree()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag, Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            if c.word(1) == 0 {
                tree_list(e, &[]);
            } else {
                let trees = [tree(e), tree(e), tree(e)];
                for (i, &t) in (0u8..).zip(&trees) {
                    let wind = e.get(t, Tree::m_pWindEngine).addr();
                    words(
                        e,
                        wind + 8,
                        &[
                            u32::from(i != 0),
                            u32::from(i == 0),
                            u32::from(i == 1),
                            u32::from(i == 2),
                        ],
                    );
                    e.mem
                        .set_u8(e.get(t, Tree::m_pBranchGeometry).addr() + 0x12, 1);
                    e.mem
                        .set_u8(e.get(t, Tree::m_pFrondGeometry).addr() + 0x12, 1);
                    e.mem
                        .set_u8(e.get(t, Tree::m_pSimpleBillboard).addr() + 0x30, 1);
                }
                tree_list(e, &trees);
            }
            if c.word(2) != 0 {
                throw_world(e, c.word(2) == 1);
                throwing(e, 0x00fd_f100);
            }
            vec![c.word(0)]
        })
        .stack_bytes(0x18)
        .local_at(FORMAT, 0, 0x1c)
        .run()
        .assert_same();
}

#[test]
fn set_error() {
    Diff::new(entry!(0x00b0_9270, speedtreert::set_error(u32)))
        .speedtree()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            let text = e.mem.alloc(32);
            e.mem.set_cstr(
                text,
                match c.word(0) {
                    1 => b"missing tree",
                    2 => b"cannot parse collision data",
                    _ => b"",
                },
            );
            e.register_double(0x0065_f7a0, |e, a| ret(e.mem.alloc(a[1])));
            vec![text]
        })
        .run()
        .assert_same();
}
