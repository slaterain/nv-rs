//! SpeedTreeRT's instance, loading, camera, wind, lighting and geometry functions under both x87
//! control words. Stand-ins represent the tree's file and the engines that consume its data.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input, MAIN_THREAD, OTHER_THREADS};
use engine_core::typed::leaf;
use engine_typed::speedtree::{speedtreert, SPEEDTREE};
use engine_typed::{crt, scene};
use speedtreert::CSpeedTreeRT as Tree;

const ALLOCATE: u32 = 0x00aa_3e40;
const DEALLOCATE: u32 = 0x00aa_4060;
const CXX_THROW: u32 = 0x00ec_7894;
const THROW_INFO: u32 = 0x0116_f904;
const INVALID_PARAMETER: u32 = 0x00ec_7c56;
const TREE_LIST: u32 = 0x011f_8bdc;
const MATRIX_COUNT: u32 = 0x011f_8d84;
const ERROR: u32 = 0x011f_8ba4;
const POSITION: u32 = 0x011f_8e9c;
const DIRECTION: u32 = 0x011f_8eac;
const FORMAT: u32 = 0x00b1_8860;
const COPY_CHARS: u32 = 0x0044_ccd0;
const FILE_FINDER: u32 = 0x00af_df20;
const PARSE_HEADER: u32 = 0x00b2_b550;
const PARSE_INT: u32 = 0x00b3_ed80;
const PARSE_FLOAT: u32 = 0x00b3_ed20;
const WIND_TIME: u32 = 0x011f_8d80;
const FROND_TEXTURE_FLAG: u32 = 0x011f_8b79;
const LEAF_FREQUENCY_SCALE: u32 = 0x010a_5784;
const LEAF_THROW_SCALE: u32 = 0x010a_5788;

const ROUNDING_BY_THREAD: [u16; 2] = [MAIN_THREAD, OTHER_THREADS];
const SIGNALING_NAN: u32 = 0x7f91_2345;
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
        0x0101_6000,
        0x0101_7000,
        0x0101_a000,
        0x0102_e000,
        0x0102_2000,
        0x0102_3000,
        0x0106_3000,
        0x010a_4000,
        0x010a_5000,
        0x011a_d000,
        0x011c_1000,
        0x011f_8000,
        0x011f_9000,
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
    e.mem.set_f32(0x0101_6248, 0.75);
    e.mem.set_f32(0x0102_295c, -0.5);
    e.mem.set_f32(0x0102_3cd8, 0.8);
    // `operator new`/`delete` (`00401000`, `00401030`) are crt family members now; the world's
    // `ALLOCATE`/`DEALLOCATE` doubles below are what they call.
    e.mem.set_u32(0x0101_73f0, 0xffff_ffff);
    e.mem.write(0x0106_3e18, b"SpeedTree error text\0");
    // The shared SpeedTree random generator, seeded, with its constants.
    e.mem.set_u8(0x011f_8eb8, 1);
    e.mem.set_u64(0x011f_9120, 12345.0f64.to_bits());
    e.mem.set_u64(0x0102_29b8, 4.656_613e-10f64.to_bits());
    e.mem.set_u64(0x0102_e430, 128.0f64.to_bits());
    e.mem.set_u32(0x0102_2958, 0x461c_4000);
    for i in 0..128u32 {
        e.mem.set_f32(0x011f_8f20 + 4 * i, 0.25 + i as f32 * 0.001);
    }
    e.mem.set_f32(0x010a_4d88, 0.3);
    e.mem.set_f32(0x011a_d11c, 15.0);
    e.mem.set_f32(0x011a_d120, 45.0);
    e.mem.set_f32(LEAF_FREQUENCY_SCALE, 8.0);
    e.mem.set_f32(LEAF_THROW_SCALE, 180.0);
    e.mem.set_u32(ERROR + 0x18, 15);
    e.mem.set_u16(MATRIX_COUNT, 4);
    e.register_double(ALLOCATE, |e, a| ret(e.mem.alloc(a[1].max(1))));
    stubs(
        e,
        &[DEALLOCATE, INVALID_PARAMETER, 0x00aa_7830, 0x00ed_1165],
    );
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
    // The instance list is a live vector: a proxy at its start, nothing in it yet.
    let list = e.get(tree, Tree::m_pInstanceList).addr();
    let proxy = e.mem.alloc(4);
    e.mem.set_u32(proxy, list);
    e.mem.set_u32(list, proxy);
    let geometry = e.get(tree, Tree::m_pLeafGeometry).addr();
    let lod = e.mem.alloc(0x44);
    e.mem.set_u32(geometry + 0x2c, lod);
    e.mem.set_u16(geometry + 0x28, 1);
    e.mem.set_u8(lod + 0x3c, 1);
    // A constructed frond engine: proxies for its three vectors and one LOD level.
    let frond = e.get(tree, Tree::m_pFrondEngine).addr();
    for offset in [8u32, 0x20, 0x50] {
        let proxy = e.mem.alloc(4);
        e.mem.set_u32(proxy, frond + offset);
        e.mem.set_u32(frond + offset, proxy);
    }
    e.mem.set_u32(frond + 0x3c, 1);
    let profile = e.mem.alloc(0x84);
    e.mem.set_u32(frond + 0x40, profile);
    e.mem.set_u32(frond + 0x44, 2);
    e.mem.set_u32(frond + 0x68, 1);
    e.mem.set_f32(frond + 0x6c, 1.0);
    e.mem.set_f32(frond + 0x70, 0.5);
    e.mem.set_f32(frond + 0x74, 0.0);
    e.mem.set_f32(frond + 0x78, 0.5);
    tree
}

trait TreeDiff {
    fn speedtree(self) -> Diff;

    fn object_case(
        self,
        inputs: &[Input],
        setup: impl Fn(&mut Engine, Ptr<Tree>, &Case) -> Vec<u32> + 'static,
    ) -> Diff;
}

impl TreeDiff for Diff {
    fn speedtree(self) -> Diff {
        self.family(&SPEEDTREE)
            .family(&crt::CRT)
            .family(&leaf::LEAVES)
            .goes_by_address(&[
                0x0044_a0a0,
                0x0044_a4c0,
                0x0044_a580,
                0x0044_a730,
                0x0044_a7f0,
            ])
            .ignore_calls(&[
                0x0044_a880,
                0x0044_a8c0,
                0x0044_a970,
                0x0044_a9d0,
                0x0044_ab90,
                0x0065_f7f0,
                0x0082_5c00,
            ])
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
    .setup(|e, case| {
        world(e);
        let source = tree(e);
        let mode = case.word(0);
        instance_world(e, source, mode == 1);
        if mode == 2 {
            throw_world(e, true);
            // `00b0ddc0` is a SpeedTree family member now: the throw is injected at the
            // allocator it reaches inside the copy instead.
            throwing(e, ALLOCATE);
        }
        if mode == 3 {
            stub(e, ALLOCATE, 0);
            // `operator new` goes through `ALLOCATE` now: keep the container proxies
            // allocated as they were when it was doubled, so the storage allocation is
            // the one that fails.
            e.register_double(0x0044_d670, |e, _| ret(e.mem.alloc(8)));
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
    .family(&scene::SCENE)
    .run()
    .assert_same();
}

fn compute_world(e: &mut Engine, extents: [u32; 6]) {
    stubs(
        e,
        &[
            0x00b2_c0c0,
            0x00b2_af80,
            0x00b2_ed70,
            0x00b3_ccb0,
            0x00b3_c930,
        ],
    );
    e.register_double(0x00b2_fa30, move |e, a| {
        words(e, a[1], &extents[..3]);
        words(e, a[1] + 0x18, &extents[3..]);
        Ret::default()
    });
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

#[test]
fn compute() {
    Diff::new(entry!(
        0x00b0_44a0,
        speedtreert::compute(Ptr<Tree>, Ptr, u32, bool) -> u8
    ))
    .object_case(
        &[Input::Of(&[0, 1, 2, 3, 4, 5, 6]), Input::Flag],
        |e, tree, c| {
            let mode = c.word(0);
            compute_world(
                e,
                match mode {
                    2 => [4.0, 5.0, -0.5, 1.0, 0.75, 2.0].map(f32::to_bits),
                    3 => [SIGNALING_NAN, HALF, ONE, THIRD, SIGNALING_NAN + 1, TENTH],
                    _ => [-0.75, -0.5, -0.25, 1.0, 1.5, 2.0].map(f32::to_bits),
                },
            );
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
            // The same word is the leaf geometry's count (its low half) and
            // `SIdvLeafInfo::m_nNumLeafLodLevels` (the whole i32, the tables' loop
            // bound): a marker in the high half would loop billions of times.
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
            let frond_geometry = e.get(tree, Tree::m_pFrondGeometry).addr();
            e.mem.set_u16(frond_geometry + 0x20, 0x0203);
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
            if mode >= 2 {
                let embedded = e.mem.alloc(0x54);
                let leaves = e.mem.alloc(0x40);
                let fronds = e.mem.alloc(0x40);
                words(e, embedded, &[2, leaves, 0, 0, 2, fronds]);
                e.set(tree, Tree::m_pEmbeddedTexCoords, Ptr::new(embedded));
                e.set(tree, Tree::m_bHorizontalBillboard, 1);
                e.mem.set_u8(FROND_TEXTURE_FLAG, 0x43);
                let lighting = e.get(tree, Tree::m_pLightingEngine).addr();
                e.mem.set_u32(lighting + 0x38, 1);
            }
            if mode == 3 {
                let collision = shapes(e, &[0, 1, 2], [ONE, HALF, THIRD]);
                e.set(tree, Tree::m_pCollisionObjects, Ptr::new(collision));
            }
            if matches!(mode, 3 | 6) {
                let shadow = e.mem.alloc(4);
                e.set(tree, Tree::m_pProjectedShadow, Ptr::new(shadow));
            }
            if mode == 5 {
                throw_world(e, c.word(1) != 0);
                throwing(e, 0x00b2_c0c0);
            }
            vec![matrix, 0x731a, c.word(1)]
        },
    )
    .stack_bytes(0x40)
    // Leaf extents use the Forms float-vector constructor and accessors.
    .ignore_calls(&[0x0068_15c0, 0x0065_de30, 0x0044_abf0])
    .family(&scene::SCENE)
    .goes_by_address(&[0x0044_9fd0])
    .translation_calls_plainly(&[0x00b3_2880, 0x00b3_2de0])
    .ignore_calls(&[0x00b3_3bd0, 0x00b3_4d90, 0x00b3_4450, 0x00b1_7f50])
    .local_at(0x00b3_36a0, 0, 0x18)
    .run()
    .assert_same();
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
        stub(e, 0x00b2_b940, 0);
        let engine = e.get(tree, Tree::m_pEngine).addr();
        e.mem.set_u8(engine + 0x21, c.word(0).to_le_bytes()[0]);
        e.mem.set_cstr(0x010a_49f4, b"transient");
        vec![]
    })
    .run()
    .assert_same();
}

fn file_access(e: &mut Engine) {
    stub(e, 0x0065_7b50, 0);
    // `resize` (`00b0e200`) is a SpeedTree family member now and runs for real on both sides.
    e.register_double(0x0065_7f60, |e, a| {
        let first = e.mem.u32(a[0] + 0x0c);
        e.mem.set_u32(a[0] + 0x10, first);
        Ret::default()
    });
}

/// The file access for a test that scripts the reads: the byte vector is doubled, so its
/// declared length is the script's, not the data's. That test leaves the SpeedTree family off
/// (the resize is a member), so the double is allowed and the same code runs on both sides.
fn scripted_file_access(e: &mut Engine) {
    stub(e, 0x0065_7b50, 0);
    e.register_double(0x00b0_e200, |e, a| {
        let length = a[1].min(0x100);
        let data = e.mem.alloc(length.max(1));
        vector(e, a[0], data, length);
        Ret::default()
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
    e.register_double(CXX_THROW, |e, a| throw(e, a[0], a[1]));
    let what = e.mem.alloc(16);
    e.mem.set_cstr(what, b"bad file");
    stub(e, 0x0f20_0010, what);
    stub(e, 0x00ec_79a1, 0);
    stub(e, 0x00ec_db42, what);
    let vtable = block(e, 8, &[0, 0x0f20_0010]);
    e.register_double(0x00ec_78f1, move |e, a| {
        e.mem.set_u32(a[0], vtable);
        ret(a[0])
    });
    stub(e, 0x0064_df10, 0);
    // IdvFormatString is native now: its vsprintf and the string constructor it
    // calls are the stand-ins, and they build the same "file error" text.
    let _ = typed;
    e.register_double(0x00ec_6cc4, move |e, a| {
        e.mem.set_cstr(a[0], b"file error");
        ret(10)
    });
}

fn throwing(e: &mut Engine, address: u32) {
    let vtable = block(e, 8, &[0, 0x0f20_0010]);
    let object = block(e, 0xc, &[vtable]);
    e.register_double(address, move |e, _| {
        e.call(CXX_THROW, &args![object, THROW_INFO])
    });
}

#[test]
fn load_tree() {
    Diff::new(entry!(
        0x00b0_5420,
        speedtreert::load_tree(Ptr<Tree>, u32) -> u8
    ))
    .object_case(
        &[Input::Of(&[0, 1, 2, 3, 4, 5, 6]), Input::Flag],
        |e, _, c| {
            let mode = c.word(0);
            let name = block(e, 8, &[0x0065_6572]);
            throw_world(e, c.word(1) != 0);
            file_access(e);
            if mode == 6 {
                e.register_double(PARSE_HEADER, |e, a| {
                    e.mem.set_u32(a[1], 4);
                    ret(1)
                });
                stubs(e, &[0x00b3_7570]);
            } else {
                stub(e, PARSE_HEADER, 0);
            }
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
                    _ => 4,
                },
            );
            stub(e, 0x0f10_0000, 0);
            e.register_double(0x0f10_0010, move |e, a| {
                assert_eq!(e.mem.u32(a[3]), 1);
                for i in 0..a[2] {
                    e.mem.set_u8(a[1] + i, 7);
                }
                ret(if mode == 3 { 2 } else { a[2] })
            });
            vec![if mode == 0 { 0 } else { name }]
        },
    )
    .local_at(0x0f10_0010, 3, 4)
    .local_at(FORMAT, 0, 0x1c)
    .local_at(CXX_THROW, 0, 0xc)
    .local_at(0x00ec_78f1, 0, 0xc)
    .run()
    .assert_same();
}

#[test]
fn load_tree_from_memory() {
    Diff::new(entry!(
        0x00b0_59e0,
        speedtreert::load_tree_from_memory(Ptr<Tree>, u32, u32) -> u8
    ))
    // The parses are scripted doubles (`PARSE_INT`, `PARSE_FLOAT`) and the file vector is
    // doubled too, so the family is left off: its members run as translations on both sides
    // and the doubles stay legal. The target's own typed calls go by address (their direct
    // branches run in the family-on tests).
    .family(&crt::CRT)
    .family(&leaf::LEAVES)
    .goes_by_address(&[
        0x00b0_6090,
        0x00b0_6180,
        0x00b0_61e0,
        0x00b0_6660,
        0x00b0_6810,
        0x00b0_69c0,
        0x00b0_9270,
        0x00b0_92a0,
        0x00b0_97e0,
        0x00b0_9960,
        0x00b0_a490,
        0x00b0_cd40,
        0x00b0_d500,
        0x00b0_d810,
        0x0044_a730,
    ])
    .ignore_calls(&[
        0x0044_a880,
        0x0044_a8c0,
        0x0044_a970,
        0x0044_a9d0,
        0x0044_ab90,
        0x0065_f7f0,
        0x0082_5c00,
    ])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Flag])
    .setup(|e, c| {
        world(e);
        let tree = tree(e);
        let mode = c.word(0);
        scripted_file_access(e);
        throw_world(e, c.word(1) != 0);
        stub(e, PARSE_HEADER, u32::from(mode != 0));
        if mode == 4 {
            throwing(e, PARSE_HEADER);
        }
        if mode == 5 {
            throwing(e, 0x0065_7b50);
        }
        stubs(
            e,
            &[
                0x00b2_a940,
                0x00b2_d090,
                0x00b2_d2e0,
                0x00b2_daf0,
                0x00b3_7570,
                0x00b0_e880,
                0x00b3_e750,
            ],
        );
        e.register_double(0x0044_d670, |e, _| ret(e.mem.alloc(8)));
        e.register_double(0x00b3_e6c0, |_, a| ret(a[0]));
        let mut tags = [
            8000,
            9000,
            9002,
            if c.word(1) == 1 { 2 } else { 1 },
            9001,
            10000,
            10002,
            0,
            10001,
            11000,
            11002,
            2,
            11001,
            12000,
            12002,
            12001,
            13000,
            15000,
            16000,
            16013,
            16014,
            18000,
            19000,
            19099,
            19001,
            20000,
            20005,
            20001,
            21000,
            21001,
            22000,
            0,
            8000,
        ]
        .into_iter();
        let mut floats =
            [0.125; 12]
                .into_iter()
                .chain([1.75, f64::from_bits(0x7ff8_2000_0000_0000), 0.125]);
        e.register_double(PARSE_INT, move |e, a| {
            let index = e.mem.u32(a[0]);
            e.mem.set_u32(a[0], index + 1);
            ret(tags.next().expect("tree fixture exhausted its tags"))
        });
        e.register_double(PARSE_FLOAT, move |e, a| {
            let index = e.mem.u32(a[0]);
            e.mem.set_u32(a[0], index + 1);
            float_ret(floats.next().unwrap())
        });
        let data = e.mem.alloc(64);
        // The boolean follows 31 integer and 15 float reads.
        e.mem.set_u8(data + 46, 1);
        e.set(
            tree,
            Tree::m_eLeafLodMethod,
            if c.word(1) == 1 { 2 } else { 1 },
        );
        let size = match mode {
            1 => 0,
            2 => 20,
            _ => 64,
        };
        vec![tree.addr(), data, size]
    })
    .local_at(PARSE_HEADER, 1, 0x1c)
    .local_at(FORMAT, 0, 0x1c)
    // Mode 3 reaches the frond engine's throw path, whose throw info the fixture
    // does not model: both sides stop there alike.
    .expect_stops(|case| case.word(0) == 3)
    .run()
    .assert_same();
}

#[test]
fn construct_file_access() {
    Diff::new(entry!(0x00b0_6090, speedtreert::construct_file_access(Ptr, u32, i32) -> Ptr))
        .speedtree()
        .inputs(&[Input::Of(&[0, 3, u32::MAX])])
        .setup(|e, c| {
            world(e);
            file_access(e);
            let out = block(e, 0x1c, &[99]);
            let data = block(e, 4, &[0xba12_3400]);
            vec![out, data, c.word(0)]
        })
        // A size of `u32::MAX` (as an i32, -1) asks the real resize for four billion bytes:
        // the engine's heap stops on the multiply's overflow, alike on both sides.
        .expect_stops(|case| case.word(0) == u32::MAX)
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
    .object_case(&[], |e, _, _| {
        e.register_double(0x00b2_bcf0, |e, a| {
            e.mem.set_u32(a[1], ONE);
            e.mem.set_u32(a[2], HALF);
            Ret::default()
        });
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
        stub(e, 0x00b2_bd20, 0);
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
            .speedtree()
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
    stubs(e, &[0x00b3_ccb0, 0x00b3_ccd0]);
    let data = e.mem.alloc(0x80);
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
            stub(e, 0x00b3_7570, 0);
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
    .object_case(&[Input::F32, Input::F32], |e, _, c| {
        stub(e, 0x00b2_bdc0, 0);
        c.words()
    })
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
        stub(e, 0x00b2_e9c0, 0);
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
            let engine = e.get(t, Tree::m_pEngine).addr();
            e.mem.set_u32(engine + 0xd8, 0x1234_0304);
            e.mem.set_u32(engine + 0xec, 0x3f80_1234);
            vec![]
        })
        .control_words(&[control_word])
        .family(&scene::SCENE)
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
