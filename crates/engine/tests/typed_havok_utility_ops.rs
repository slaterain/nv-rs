//! Tests with doubles for other registered members isolate the entry being compared.
//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;

mod hkplimitedhingeconstraintdata {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{utility_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    pub(crate) fn log_double(e: &mut Engine, log: &Log, address: u32, eax: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }
    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;
    #[test]
    fn the_destructor_body_releases_the_motor_and_ends_as_the() {
        Diff::new(entry!(0x00cb_8b40, utility_ops::hkplimitedhingeconstraintdata::the_destructor_body_releases_the_motor_and_ends_as_the(Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        log_double(e, &log, REMOVE_REFERENCE, 0);
        let this = e.mem.alloc(0x100);
args![this].to_vec()
}).run().assert_same();
    }
}

mod hkphingeconstraintdata {
    const ZERO_F32: u32 = 0x0101_1d78;
    const THREE_F32: u32 = 0x0101_7718;
    const HALF_F32: u32 = 0x0101_6248;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::utility_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    pub(crate) const ROTATE_VECTOR: u32 = 0x004b_4ab0;
    pub(crate) const SET_TRANSFORMED_INVERSE_POS: u32 = 0x00c7_f690;
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }
    fn set_constants(e: &mut Engine) {
        e.set_global(ZERO_F32, 0.0f32);
        e.set_global(THREE_F32, 3.0f32);
        e.set_global(HALF_F32, 0.5f32);
    }
    fn vector_double(e: &mut Engine, log: &Log, address: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |e, a| {
            let mut words = a.to_vec();
            words.extend((0..4).map(|lane| e.mem.u32(a[2] + 4 * lane)));
            log.borrow_mut().push((address, words));
            Ret::default()
        });
    }
    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    #[test]
    fn the_unnamed_setter_rotates_the_axis_and_the_two_built() {
        Diff::new(entry!(0x00cb_e240, utility_ops::hkphingeconstraintdata::the_unnamed_setter_rotates_the_axis_and_the_two_built(Ptr, Ptr, Ptr, Ptr, Ptr))).goes_by_address(&[0x004b_4ab0,0x00c7_f690]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        set_constants(e);
        let log = new_log();
        vector_double(e, &log, ROTATE_VECTOR);
        vector_double(e, &log, SET_TRANSFORMED_INVERSE_POS);
        let this = e.mem.alloc(0x100);
        let axis = e.mem.alloc(0x10);
        store_vec(e, axis, [0.0, 0.0, 2.0, 0.0]);
        let pivot = e.mem.alloc(0x10);
        let (transform_a, transform_b) = (0x1000u32, 0x2000u32);
args![this, transform_a, transform_b, pivot, axis].to_vec()
}).run().assert_same();
    }
}

mod hkpcollidecapsuleutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{utility_ops, HAVOK};

    fn put(e: &mut Engine, at: u32, v: [f32; 3]) {
        for (lane, c) in v.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * lane as u32, c);
        }
        e.mem.set_f32(at + 12, 0.0);
    }

    #[test]
    fn the_triangle_helper_makes_the_normal_and_the_transposed_matrix() {
        Diff::new(entry!(0x00cd_6120, utility_ops::hkpcollidecapsuleutil::the_triangle_helper_makes_the_normal_and_the_transposed_matrix(Ptr, Ptr, Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let triangle = e.mem.alloc(0x30);
        for (n, vertex) in [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 1.0]]
            .into_iter()
            .enumerate()
        {
            put(e, triangle + 0x10 * n as u32, vertex);
        }
        let scales = e.mem.alloc(0x14);
        for (n, value) in [2.0f32, 3.0, 5.0, 7.0, 11.0].into_iter().enumerate() {
            e.mem.set_f32(scales + 4 * n as u32, value);
        }
        let matrix = e.mem.alloc(0x40);
        for word in 0..16 {
            e.mem.set_u32(matrix + 4 * word, 0xdead_beef);
        }
        let normal = e.mem.alloc(0x10);
args![matrix, normal, triangle, scales].to_vec()
}).run().assert_same();
    }
}

mod hkpinertiatensorcomputer {
    const ZERO_F32: u32 = 0x0101_1d78;
    const THREE_F32: u32 = 0x0101_7718;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{utility_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const AABB_ONES: u32 = 0x010e_c7f0;
    const ABS_MASK: u32 = 0x0101_7d10;
    const CENTRE: u32 = 0x10;
    const CYLINDER_UP: u32 = 0x0126_8390;
    const EIGHT: u32 = 0x0102_40b0;
    const FIVE_D: u32 = 0x0102_0998;
    const FLAT_LIMIT: u32 = 0x0107_18c0;
    const FOUR_D: u32 = 0x0101_db80;
    const FOUR_PI_D: u32 = 0x010c_bf50;
    const HALF_D: u32 = 0x0101_1588;
    const INERTIA: u32 = 0x20;
    const JACOBI_THRESHOLD: u32 = 0x010c_b428;
    const LARGE_FLOAT: u32 = 0x0104_da48;
    const MARGIN_SEED: u32 = 0x011b_153c;
    const MASS: u32 = 4;
    const MINIMUM_VOLUME_D: u32 = 0x010c_bf48;
    const MINUS_ONE_F32: u32 = 0x0101_2054;
    const MINUS_THREE_EIGHTHS_D: u32 = 0x010c_bf60;
    const NEARLY_ONE_D: u32 = 0x010c_bf70;
    const NINE_D: u32 = 0x0102_e438;
    const ONE_D: u32 = 0x0101_2070;
    const PI_D: u32 = 0x0101_ff40;
    const PROJECTION_DIVISORS: [(u32, u32); 9] = [
        (0x10, 0x0103_4208),
        (0x18, 0x0103_5710),
        (0x24, 0x0102_fc70),
        (0x14, 0x010a_57b8),
        (0x20, 0x010a_57b0),
        (0x30, 0x0107_4f30),
        (0x1c, 0x0103_56d8),
        (0x28, 0x0101_2638),
        (0x2c, 0x010c_bf58),
    ];
    const QUARTER_D: u32 = 0x0102_90b0;
    const RETRY_PARAMETER: u32 = 0x0101_3ea4;
    const SPHERE_MOMENT_FACTOR: u32 = 0x0102_90c0;
    const SPHERE_VOLUME_FACTOR: u32 = 0x010c_bf40;
    const TENTH_D: u32 = 0x0101_ffa0;
    const THIRD: u32 = 0x0109_9ee0;
    const THIRD_F32: u32 = 0x0106_c2e0;
    const THREE_D: u32 = 0x0102_1928;
    const THREE_EIGHTHS_D: u32 = 0x010c_bf68;
    const TINY_AREA: u32 = 0x010c_bf78;
    const TWELVE_D: u32 = 0x0103_5710;
    const TWO_D: u32 = 0x0101_1590;
    const VOLUME: u32 = 0;
    fn exe_data(e: &mut Engine) {
        for (address, bits) in [
            (ZERO_F32, 0),
            (THREE_F32, 3.0f32.to_bits()),
            (HALF_F32, 0.5f32.to_bits()),
            (MINUS_ONE_F32, (-1.0f32).to_bits()),
            (LARGE_FLOAT, 0x7f7f_ffee),
            (JACOBI_THRESHOLD, 1.4210855e-14f32.to_bits()),
            (THIRD_F32, 0x3eaa_aaab),
            (FLAT_LIMIT, 0x3727_c5ac),
            (TINY_AREA, 0x36a7_c5ac),
            (RETRY_PARAMETER, 0x3c23_d70a),
            (MARGIN_SEED, 0.05f32.to_bits()),
        ] {
            e.mem.set_u32(address, bits);
        }
        for (address, words) in [
            (SIGN_MASK, [0x8000_0000; 4]),
            (ABS_MASK, [0x7fff_ffff; 4]),
            (AABB_ONES, [1.0f32.to_bits(); 4]),
            (CYLINDER_UP, [0, 0, 1.0f32.to_bits(), 0]),
        ] {
            for (lane, word) in words.into_iter().enumerate() {
                e.mem.set_u32(address + 4 * lane as u32, word);
            }
        }
        for (address, value) in [
            (SPHERE_MOMENT_FACTOR, 0.4),
            (SPHERE_VOLUME_FACTOR, f64::from(4.1887903f32)),
            (THIRD, f64::from(0.33333334f32)),
            (EIGHT, 8.0),
            (ONE_D, 1.0),
            (TWO_D, 2.0),
            (THREE_D, 3.0),
            (FOUR_D, 4.0),
            (HALF_D, 0.5),
            (FIVE_D, 5.0),
            (FOUR_PI_D, f64::from(12.566371f32)),
            (MINIMUM_VOLUME_D, 1.1920928955078125e-5),
            (NINE_D, 9.0),
            (TWELVE_D, 12.0),
            (TENTH_D, 0.1),
            (PI_D, f64::from(std::f32::consts::PI)),
            (QUARTER_D, 0.25),
            (THREE_EIGHTHS_D, 0.375),
            (MINUS_THREE_EIGHTHS_D, -0.375),
            (NEARLY_ONE_D, f64::from(0.99999f32)),
        ] {
            e.mem.set_f64(address, value);
        }
        let divisors = [6.0, 12.0, 20.0, -6.0, -12.0, -20.0, 24.0, 60.0, -60.0];
        for ((_, address), value) in PROJECTION_DIVISORS.into_iter().zip(divisors) {
            e.mem.set_f64(address, value);
        }
    }
    fn put_record(e: &mut Engine, volume: f32, mass: f32, centre: Vec4, rows: [Vec4; 3]) -> u32 {
        let at = e.mem.alloc(0x50);
        e.mem.set_f32(at + VOLUME, volume);
        e.mem.set_f32(at + MASS, mass);
        store_vec(e, at + CENTRE, centre);
        for (index, row) in rows.into_iter().enumerate() {
            store_vec(e, at + INERTIA + 0x10 * index as u32, row);
        }
        at
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    pub(crate) const HALF_F32: u32 = 0x0101_6248;
    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;
    const X87_SQRT: u32 = 0x00ec_6040;
    fn put_rows(e: &mut Engine, rows: [Vec4; 3]) -> u32 {
        put_vecs(e, &rows)
    }
    fn sqrt_double(e: &mut Engine) {
        e.register_double(X87_SQRT, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32).sqrt(),
            ..Ret::default()
        });
    }
    fn tensor(diagonal: [f32; 3], pairs: [f32; 3]) -> [Vec4; 3] {
        let [xx, yy, zz] = diagonal;
        let [xy, yz, zx] = pairs;
        [[xx, xy, zx, 0.0], [xy, yy, yz, 0.0], [zx, yz, zz, 0.0]]
    }
    fn put_vecs(e: &mut Engine, vectors: &[Vec4]) -> u32 {
        let at = e.mem.alloc(0x10 * vectors.len() as u32);
        for (index, v) in vectors.iter().enumerate() {
            store_vec(e, at + 0x10 * index as u32, *v);
        }
        at
    }
    const ROTATION_BASIS: u32 = 0x00d5_ac50;
    const SHAPE: u32 = 0x0920_0000;
    pub(crate) fn logging_object(e: &mut Engine, log: &Log, base: u32) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for slot in (0..0x40).step_by(4) {
            log_double(e, log, base + slot, 0);
            e.mem.set_u32(vtable + slot, base + slot);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;
    pub(crate) fn log_double(e: &mut Engine, log: &Log, address: u32, eax: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }
    fn heap(e: &mut Engine, log: &Log) -> (u32, u32) {
        let stack = e.mem.alloc(0x1000);
        let allocator = logging_object(e, log, ALLOCATOR);
        e.register_double(ALLOCATOR + 0xc, |e, a| {
            let size = e.mem.u32(a[1]);
            Ret {
                eax: e.mem.alloc(size),
                ..Ret::default()
            }
        });
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router, stack);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        for (address, grow) in [(ARRAY_RESERVE, false), (ARRAY_GROW, true)] {
            let log = Rc::clone(log);
            e.register_double(address, move |e, a| {
                log.borrow_mut().push((address, a.to_vec()));
                let array = a[1];
                let (data, size) = (e.mem.u32(array), e.mem.u32(array + 4));
                let (capacity, element) = if grow {
                    ((e.mem.u32(array + 8) & 0x3fff_ffff).max(1) * 2, a[2])
                } else {
                    (a[2], a[3])
                };
                let moved = if size > 0 {
                    e.mem.bytes(data, size * element)
                } else {
                    Vec::new()
                };
                let buffer = e.mem.alloc(capacity * element);
                e.mem.write(buffer, &moved);
                e.mem.set_u32(array, buffer);
                e.mem.set_u32(array + 8, capacity);
                Ret::default()
            });
        }
        (router, stack)
    }
    const ALLOCATOR: u32 = 0x0900_0000;
    pub(crate) const ARRAY_GROW: u32 = 0x00c9_0940;
    pub(crate) const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const SET_INERTIA: u32 = 0x00ca_8920;
    fn graph(e: &mut Engine, diagonal_a: [f32; 3], diagonal_b: [f32; 3]) -> (u32, u32) {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x14, NODE + 0x14);
        e.register_double(NODE + 0x14, |e, a| {
            for axis in 0..3 {
                let diagonal = e.mem.f32(a[0] - 0xe0 + 0x20 + 4 * axis);
                e.mem.set_f32(a[1] + 0x14 * axis, diagonal);
            }
            Ret::default()
        });
        let [a, b] = [diagonal_a, diagonal_b].map(|diagonal| {
            let node = e.mem.alloc(0x100);
            e.mem.set_u32(node + 0xe0, vtable);
            for (axis, value) in diagonal.into_iter().enumerate() {
                e.mem.set_f32(node + 0x20 + 4 * axis as u32, value);
            }
            node
        });
        let entry = e.mem.alloc(0x20);
        e.mem.set_u32(entry + 0x14, a);
        e.mem.set_u32(entry + 0x18, b);
        let entries = e.mem.alloc(4);
        e.mem.set_u32(entries, entry);
        let list = e.mem.alloc(0x10);
        e.mem.set_u32(list, entries);
        e.mem.set_u32(list + 4, 1);
        e.mem.set_u32(list + 8, 0x8000_0001);
        (list, a)
    }
    fn inertia_double(e: &mut Engine, log: &Log, router: u32) {
        let sink = Rc::clone(log);
        e.register_double(SET_INERTIA, move |e, a| {
            let mut words = a.to_vec();
            words.extend([0, 0x14, 0x28].map(|diagonal| e.mem.u32(a[1] + diagonal)));
            words.push(e.mem.u32(router));
            sink.borrow_mut().push((SET_INERTIA, words));
            Ret::default()
        });
    }
    const NODE: u32 = 0x0910_0000;
    #[test]
    fn mass_and_vectors_are_copied_into_the_constraint_block() {
        Diff::new(entry!(0x00ce_bdb0, utility_ops::hkpinertiatensorcomputer::mass_and_vectors_are_copied_into_the_constraint_block(Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        exe_data(e);

        let rows = [
            [1.0, 2.0, 3.0, 4.0],
            [5.0, 6.0, 7.0, 8.0],
            [9.0, 10.0, 11.0, 12.0],
        ];
        let source = put_record(e, 1.5, 5.0, [13.0, 14.0, 15.0, 16.0], rows);
        let block = e.mem.alloc(0xa0);
args![source, block].to_vec()
}).run().assert_same();
    }

    #[test]
    fn a_symmetric_matrix_is_diagonalised_and_its_axes_are_orthonormal() {
        Diff::new(entry!(0x00ce_c880, utility_ops::hkpinertiatensorcomputer::a_symmetric_matrix_is_diagonalised_and_its_axes_are_orthonormal(Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        exe_data(e);

        sqrt_double(e);
        let original = tensor([2.0, 2.0, 3.0], [1.0, 0.0, 0.0]);
        let matrix = put_rows(e, original);
        let axes = e.mem.alloc(0x30);
args![matrix, axes].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_diagonal_becomes_its_largest_entry() {
        Diff::new(entry!(
            0x00ce_d310,
            utility_ops::hkpinertiatensorcomputer::the_diagonal_becomes_its_largest_entry(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            exe_data(e);

            let matrix = put_rows(e, tensor([1.0, 5.0, 3.0], [0.5, 0.25, 0.125]));
            args![matrix].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_two_longest_axes_of_the_bounds_are_picked() {
        Diff::new(entry!(
            0x00ce_dae0,
            utility_ops::hkpinertiatensorcomputer::the_two_longest_axes_of_the_bounds_are_picked(
                Ptr, Ptr, Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00d5_ac50])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            exe_data(e);

            let log = new_log();
            e.register_double(ROTATION_BASIS, |e, a| {
                for (column, vector) in [
                    [1.0, 2.0, 3.0, 0.0],
                    [4.0, 5.0, 6.0, 0.0],
                    [7.0, 8.0, 9.0, 0.0],
                ]
                .into_iter()
                .enumerate()
                {
                    store_vec(e, a[2 + column], vector);
                }
                Ret::default()
            });
            let shape = logging_object(e, &log, SHAPE);
            let sink = Rc::clone(&log);
            e.register_double(SHAPE + 0x1c, move |e, a| {
                let mut words = a.to_vec();
                words.extend((0..12).map(|word| e.mem.u32(a[1] + 4 * word)));
                sink.borrow_mut().push((SHAPE + 0x1c, words));
                store_vec(e, a[3], [0.0; 4]);
                store_vec(e, a[3] + 0x10, [1.0, 3.0, 2.0, 0.0]);
                Ret::default()
            });
            let rotation = put_rows(e, tensor([1.0, 1.0, 1.0], [0.0; 3]));
            let first = e.mem.alloc(0x10);
            let second = e.mem.alloc(0x10);
            args![shape, rotation, first, second].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn point_masses_give_the_summed_squares_about_their_mean() {
        Diff::new(entry!(0x00ce_dcb0, utility_ops::hkpinertiatensorcomputer::point_masses_give_the_summed_squares_about_their_mean(Ptr, i32, i32, f32, Ptr) -> u32)).goes_by_address(&[0x00c8_5750,0x00c9_08c0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        exe_data(e);

        let log = new_log();
        let (router, _) = heap(e, &log);
        let _allocator = e.mem.u32(router + 0x10);
        let points = e.mem.alloc(0x30);
        for (index, point) in [
            [1.0f32, 0.0, 0.0],
            [-1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, -1.0, 0.0],
        ]
        .into_iter()
        .enumerate()
        {
            for (lane, value) in point.into_iter().enumerate() {
                e.mem
                    .set_f32(points + 12 * index as u32 + 4 * lane as u32, value);
            }
        }
        let out = e.mem.alloc(0x50);
args![points, 12i32, 4i32, 4.0f32, out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn inertia_is_raised_to_the_largest_of_the_linked_nodes() {
        Diff::new(entry!(0x00ce_dec0, utility_ops::hkpinertiatensorcomputer::inertia_is_raised_to_the_largest_of_the_linked_nodes(Ptr, Ptr, f32) -> f32)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        exe_data(e);

        let log = new_log();
        let (router, _) = heap(e, &log);
        inertia_double(e, &log, router);


        let (list, a) = graph(e, [1.0; 3], [2.0, 3.0, 1.0]);
args![list, a, 2.0f32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_entries_are_copied_onto_the_router_stack_for_the() {
        Diff::new(entry!(0x00ce_e1c0, utility_ops::hkpinertiatensorcomputer::the_entries_are_copied_onto_the_router_stack_for_the(Ptr, i32, Ptr, f32))).goes_by_address(&[0x00c8_5750,0x00ce_dec0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        exe_data(e);

        let log = new_log();
        let (router, _stack) = heap(e, &log);
        inertia_double(e, &log, router);
        let (list, a) = graph(e, [1.0; 3], [2.0, 3.0, 1.0]);
        let entries = e.mem.u32(list);
args![entries, 1i32, a, 2.0f32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn a_record_is_copied_with_signalling_floats_quieted() {
        Diff::new(entry!(0x00cf_0820, utility_ops::hkpinertiatensorcomputer::a_record_is_copied_with_signalling_floats_quieted(Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        exe_data(e);

        let rows = [
            [1.0, 2.0, 3.0, 4.0],
            [5.0, 6.0, 7.0, 8.0],
            [9.0, 10.0, 11.0, 12.0],
        ];
        let source = put_record(e, 1.5, 2.5, [13.0, 14.0, 15.0, 16.0], rows);
        let copy = e.mem.alloc(0x50);
args![copy, source].to_vec()
}).run().assert_same();
    }
}

mod hkpaabbtreeworldmanager {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{utility_ops, HAVOK};
    const FREE: u32 = 0x0040_1030;
    fn nothing(e: &mut Engine, addr: u32) {
        e.register_double(addr, |_, _| Ret::default());
    }
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn install_router(e: &mut Engine) -> Router {
        install_router_with(e, 0x16, 0)
    }
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Router {
        router: u32,
        allocator: u32,
    }
    fn install_router_with(e: &mut Engine, granted: u32, fail_size: u32) -> Router {
        let table = e.mem.alloc(0x20);
        for (slot, double) in [
            (4, TAKE),
            (8, FREE_BLOCK),
            (0xc, TAKE_SIZED),
            (0x10, FREE_DATA),
        ] {
            e.mem.set_u32(table + slot, double);
        }
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, table);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(TAKE, move |e, a| Ret {
            eax: if a[1] == fail_size {
                0
            } else {
                e.mem.alloc(a[1])
            },
            ..Ret::default()
        });
        e.register_double(TAKE_SIZED, move |e, a| {
            let wanted = e.mem.u32(a[1]);
            e.mem.set_u32(a[1], granted);
            Ret {
                eax: e.mem.alloc(wanted),
                ..Ret::default()
            }
        });
        nothing(e, FREE_BLOCK);
        nothing(e, FREE_DATA);
        Router { router, allocator }
    }
    const FREE_BLOCK: u32 = 0x0900_0002;
    const FREE_DATA: u32 = 0x0900_0004;
    const TAKE: u32 = 0x0900_0001;
    const TAKE_SIZED: u32 = 0x0900_0003;
    #[test]
    fn deleting_destructor() {
        Diff::new(entry!(0x00d0_8330, utility_ops::hkpaabbtreeworldmanager::deleting_destructor(Ptr, u8) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        nothing(e, FREE);
        let this = e.mem.alloc(0x20);
args![this, 0xffff_fffeu32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn deleting_destructor_ov2() {
        Diff::new(entry!(0x00d0_8350, utility_ops::hkpaabbtreeworldmanager::deleting_destructor_ov2(Ptr, u8) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        nothing(e, FREE);
        let this = e.mem.alloc(0x20);
args![this, 0xffff_fffeu32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn deleting_destructor_ov3() {
        Diff::new(entry!(0x00d0_a130, utility_ops::hkpaabbtreeworldmanager::deleting_destructor_ov3(Ptr, u8) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        nothing(e, FREE);
        let this = e.mem.alloc(0x20);
args![this, 0xffff_fffeu32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn deleting_destructor_ov4() {
        Diff::new(entry!(0x00d0_a150, utility_ops::hkpaabbtreeworldmanager::deleting_destructor_ov4(Ptr, u8) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        nothing(e, FREE);
        let this = e.mem.alloc(0x20);
args![this, 0xffff_fffeu32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn deleting_destructor_ov5() {
        Diff::new(entry!(0x00d0_a170, utility_ops::hkpaabbtreeworldmanager::deleting_destructor_ov5(Ptr, u8) -> Ptr)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        let _router = install_router(e);
        let this = e.mem.alloc(0x20);
args![this, 0xffff_fffeu32].to_vec()
}).run().assert_same();
    }
}

mod support_91_writes_vtables_and_calls_on_bit_zero {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{utility_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;

    #[test]
    fn writes_vtables_and_calls_on_bit_zero() {
        Diff::new(entry!(0x00d0_a1a0, utility_ops::support_91_writes_vtables_and_calls_on_bit_zero::writes_vtables_and_calls_on_bit_zero(Ptr, u8) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.register(0x0040_1030, |_, _| Ret::default());
        let this = e.mem.alloc(0x10);

args![this, 0xffff_fffeu32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hands_the_raised_word_to() {
        Diff::new(entry!(
            0x00d0_a270,
            utility_ops::support_91_writes_vtables_and_calls_on_bit_zero::hands_the_raised_word_to(
                Ptr, u32
            )
        ))
        .goes_by_address(&[0x00d9_7710])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(0x00d9_7710, |_, _| Ret::default());

            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 0x10, 0x4444);
            args![this, 0x100u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn sets_the_flag_or_jumps_to() {
        Diff::new(entry!(
            0x00d0_a340,
            utility_ops::support_91_writes_vtables_and_calls_on_bit_zero::sets_the_flag_or_jumps_to(
                Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(0x00d0_a270, |_, _| Ret::default());
            let this = e.mem.alloc(0x20);

            args![this, 0x77u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn sets_the_flag_or_jumps_to_ov2() {
        Diff::new(entry!(0x00d0_a360, utility_ops::support_91_writes_vtables_and_calls_on_bit_zero::sets_the_flag_or_jumps_to_ov2(Ptr, Ptr))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.register(0x00d0_a270, |_, _| Ret::default());
        let this = e.mem.alloc(0x20);
        let other = e.mem.alloc(0x20);

        e.mem.set_u8(this + 9, 1);
args![this, other].to_vec()
}).run().assert_same();
    }

    #[test]
    fn builds_the_record_and_calls() {
        Diff::new(entry!(0x00d0_a390, utility_ops::support_91_writes_vtables_and_calls_on_bit_zero::builds_the_record_and_calls(Ptr, u32, u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let (second, _at_8, _at_c) = [(0x5000u32, 0x5014u32, 0x5010u32), (0, 0, 0)][0];

            let seen = Rc::new(RefCell::new(Vec::<Vec<u32>>::new()));
            let log = Rc::clone(&seen);
            e.register_double(0x00d9_8ca0, move |e, a| {
                let mut words = a.to_vec();
                words.push(e.mem.u32(a[0]));
                for offset in (0..0x18).step_by(4) {
                    words.push(e.mem.u32(a[4] + offset));
                }
                log.borrow_mut().push(words);
                Ret::default()
            });
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 0x10, 0x7777);
args![this, 0x4000u32, second, 0x99u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn builds_the_frame_and_calls() {
        Diff::new(entry!(0x00d0_a400, utility_ops::support_91_writes_vtables_and_calls_on_bit_zero::builds_the_frame_and_calls(Ptr, u32, u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let (second, _at_8, _at_c) = [(0x5000u32, 0x5014u32, 0x5010u32), (0, 0, 0)][0];

            let seen = Rc::new(RefCell::new(Vec::<Vec<u32>>::new()));
            let log = Rc::clone(&seen);
            e.register_double(0x00d9_8ca0, move |e, a| {
                let mut words = a.to_vec();
                for offset in (0..0x18).step_by(4) {
                    words.push(e.mem.u32(a[4] + offset));
                }
                let buffer = e.mem.u32(a[4] + 0x10);
                for offset in [0x10, 0x14, 0x20, 0x40, 0x50] {
                    words.push(e.mem.u32(buffer + offset));
                }
                log.borrow_mut().push(words);
                Ret::default()
            });
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 0x10, 0x7777);
args![this, 0x4000u32, second, 0x99u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn builds_the_object_and_calls() {
        Diff::new(entry!(0x00d0_a490, utility_ops::support_91_writes_vtables_and_calls_on_bit_zero::builds_the_object_and_calls(Ptr, u32, u32, u32, u32, u32, u32, u32))).goes_by_address(&[0x00d9_84b0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let (stored, _copied) = [(0x3400_0000u32, 0x3400_0000u32), (0x7f80_0001, 0x7fc0_0001)][0];

            e.map(0x0104_d000, 0x1000);
            e.set_global(0x0104_da4c, stored);
            let seen = Rc::new(RefCell::new(Vec::<Vec<u32>>::new()));
            let log = Rc::clone(&seen);
            e.register_double(0x00d9_84b0, move |e, a| {
                let mut words = a.to_vec();
                words.push(e.mem.u32(a[0]));
                words.push(e.mem.u32(a[0] + 0x24));
                words.push(e.mem.u32(a[0] + 0x80));
                log.borrow_mut().push(words);
                Ret::default()
            });
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 0x10, 0x7777);
args![this, 1u32, 2u32, 3u32, 4u32, 5u32, 6u32, 7u32].to_vec()
}).run().assert_same();
    }
}

mod support_92_passes_the_record_to {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::utility_ops;
    use std::cell::RefCell;
    use std::rc::Rc;

    #[test]
    fn passes_the_record_to() {
        Diff::new(entry!(0x00d2_d3e0, utility_ops::support_92_passes_the_record_to::passes_the_record_to(u32, u32, u32, Ptr, u32, u32, u32) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x10, 0x0900_0071);
        let object = e.mem.alloc(0x10);
        e.mem.set_u32(object, vtable);
        let holder = e.mem.alloc(0x10);
        e.mem.set_u32(holder, object);
        e.register(0x0900_0071, |_, _a| {

            Ret {
                eax: 0x5555,
                ..Ret::default()
            }
        });
        let seen = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&seen);
        e.register_double(0x00da_48e0, move |e, a| {
            let mut words = vec![a[0]];
            for offset in 0..8 {
                words.push(e.mem.u32(a[1] + offset * 4));
            }
            log.borrow_mut().push(words);
            Ret {
                eax: 0x9999,
                ..Ret::default()
            }
        });
args![0u32, 0x11u32, 0x22u32, holder, 0x44u32, 0x55u32, 0x66u32].to_vec()
}).run().assert_same();
    }
}

mod support_92_builds_the_records_and_calls {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::utility_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const LARGE_FLOAT: u32 = 0x0104_da48;
    const SIGN_MASK: u32 = 0x010c_44d0;
    #[test]
    fn builds_the_records_and_calls() {
        Diff::new(entry!(
            0x00d2_daf0,
            utility_ops::support_92_builds_the_records_and_calls::builds_the_records_and_calls(
                u32, u32, Ptr, u32, u32
            )
        ))
        .goes_by_address(&[0x00d2_f0d0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (value_b, _with_second) = [(0x66u32, true), (0, false)][0];

            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
            for lane in 0..4 {
                e.mem.set_u32(SIGN_MASK + lane * 4, 0x8000_0000);
            }
            let info = e.mem.alloc(0x70);
            for word in 0..0x1c {
                e.mem.set_u32(info + word * 4, 0x1000 + word);
            }
            let seen = Rc::new(RefCell::new(Vec::<Vec<u32>>::new()));
            let log = Rc::clone(&seen);
            e.register_double(0x00d2_f0d0, move |e, a| {
                let mut words = a.to_vec();

                for word in 0..0x1c {
                    words.push(e.mem.u32(a[2] + word * 4));
                }
                for word in 0..9 {
                    words.push(e.mem.u32(a[3] + word * 4));
                }
                if a[4] != 0 {
                    for word in 0..9 {
                        words.push(e.mem.u32(a[4] + word * 4));
                    }
                }
                log.borrow_mut().push(words);
                Ret::default()
            });
            args![0x11u32, 0x22u32, info, 0x44u32, value_b].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpbvtreestreamagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{utility_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const STREAM_INIT: u32 = 0x00da_4430;

    pub(crate) fn log_double(e: &mut Engine, log: &Log, address: u32, eax: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }
    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const SHAPE_COLLECTION_CONSTRUCTOR: u32 = 0x00d4_40f0;

    const MEDIATOR: u32 = 0x0940_0000;
    pub(crate) fn logging_object(e: &mut Engine, log: &Log, base: u32) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for slot in (0..0x40).step_by(4) {
            log_double(e, log, base + slot, 0);
            e.mem.set_u32(vtable + slot, base + slot);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }
    fn memory(e: &mut Engine, log: &Log) {
        let allocator = logging_object(e, log, ALLOCATOR);
        let notes = Rc::clone(log);
        e.register_double(ALLOCATOR + 4, move |e, a| {
            notes.borrow_mut().push((ALLOCATOR + 4, a.to_vec()));
            Ret {
                eax: e.mem.alloc(0x40),
                ..Ret::default()
            }
        });
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        log_double(e, log, MEMORY_ROUTER, router);
    }
    const ALLOCATOR: u32 = 0x0930_0000;
    const REGISTER_AGENT: u32 = 0x00cf_bbe0;
    type Words = Rc<RefCell<Vec<Vec<u32>>>>;
    fn words(e: &Engine, at: u32, n: u32) -> Vec<u32> {
        (0..n).map(|word| e.mem.u32(at + 4 * word)).collect()
    }
    #[test]
    fn constructor_builds_an_empty_agent() {
        Diff::new(entry!(0x00d2_def0, utility_ops::hkpbvtreestreamagent::constructor_builds_an_empty_agent(Ptr, u32, u32, Ptr, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        log_double(e, &log, STREAM_INIT, 0);
        let this = e.mem.alloc(0x40);
        e.mem.write(this, &[0xff; 0x40]);
        let input = e.mem.alloc(8);
        e.mem.set_u32(input, 0x1234);
args![this, 1, 2, input, 0x88].to_vec()
}).run().assert_same();
    }

    #[test]
    fn create_asks_the_mediator_and_makes_the_agent_it_names() {
        Diff::new(entry!(0x00d2_e5a0, utility_ops::hkpbvtreestreamagent::create_asks_the_mediator_and_makes_the_agent_it_names(Ptr, Ptr, Ptr, u32) -> u32)).goes_by_address(&[0x00c8_5750,0x00d4_40f0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let kind: u32 = 1;

        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        memory(e, &log);
        let mediator = logging_object(e, &log, MEDIATOR);
        log_double(e, &log, MEDIATOR + 0xc, kind);
        let input = e.mem.alloc(0x40);
        e.mem.set_u32(input, 0x4242);
        e.mem.set_u32(input + 0x10, mediator);
        log_double(e, &log, STREAM_INIT, 0);
        log_double(e, &log, SHAPE_COLLECTION_CONSTRUCTOR, 0xfeed);
        let ( _log, input) = (log, input);
args![0xa, 0xb, input, 0x88].to_vec()
}).run().assert_same();
    }

    #[test]
    fn registration_for_the_types_8_and_0x12() {
        Diff::new(entry!(
            0x00d2_e6d0,
            utility_ops::hkpbvtreestreamagent::registration_for_the_types_8_and_0x12(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let seen: Words = Rc::new(RefCell::new(Vec::new()));
            let copy = Rc::clone(&seen);
            e.register_double(REGISTER_AGENT, move |e, a| {
                let mut entry = words(e, a[1], 4);
                entry.push(u32::from(e.mem.u8(a[1] + 0x10)));
                entry.push(u32::from(e.mem.u8(a[1] + 0x11)));
                entry.extend([e.mem.u8(a[1] + 0x12), e.mem.u8(a[1] + 0x13)].map(u32::from));
                entry.extend_from_slice(a);
                copy.borrow_mut().push(entry);
                Ret::default()
            });
            args![0x0777_0000].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn registration_for_the_types_8_and_0x18() {
        Diff::new(entry!(
            0x00d2_e760,
            utility_ops::hkpbvtreestreamagent::registration_for_the_types_8_and_0x18(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let seen: Words = Rc::new(RefCell::new(Vec::new()));
            let copy = Rc::clone(&seen);
            e.register_double(REGISTER_AGENT, move |e, a| {
                let mut entry = words(e, a[1], 4);
                entry.push(u32::from(e.mem.u8(a[1] + 0x10)));
                entry.push(u32::from(e.mem.u8(a[1] + 0x11)));
                entry.extend([e.mem.u8(a[1] + 0x12), e.mem.u8(a[1] + 0x13)].map(u32::from));
                entry.extend_from_slice(a);
                copy.borrow_mut().push(entry);
                Ret::default()
            });
            args![0x0777_0000].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn registration_for_the_types_8_and_0x16() {
        Diff::new(entry!(
            0x00d2_e8e0,
            utility_ops::hkpbvtreestreamagent::registration_for_the_types_8_and_0x16(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let seen: Words = Rc::new(RefCell::new(Vec::new()));
            let copy = Rc::clone(&seen);
            e.register_double(REGISTER_AGENT, move |e, a| {
                let mut entry = words(e, a[1], 4);
                entry.push(u32::from(e.mem.u8(a[1] + 0x10)));
                entry.push(u32::from(e.mem.u8(a[1] + 0x11)));
                entry.extend([e.mem.u8(a[1] + 0x12), e.mem.u8(a[1] + 0x13)].map(u32::from));
                entry.extend_from_slice(a);
                copy.borrow_mut().push(entry);
                Ret::default()
            });
            args![0x0777_0000].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn flip_toi_words_turns_the_block_at_this() {
        Diff::new(entry!(
            0x00d2_eb50,
            utility_ops::hkpbvtreestreamagent::flip_toi_words_turns_the_block_at_this(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let at = e.mem.alloc(0x20);
            for n in 0..4 {
                e.mem.set_u16(at + 2 * n, 10 + n as u16);
            }
            e.mem.set_u8(at + 8, 1);
            e.mem.set_u8(at + 9, 2);
            e.mem.set_u8(at + 0xa, 0x12);
            args![at].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_92_builds_the_record_and_calls {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{utility_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;

    #[test]
    fn builds_the_record_and_calls() {
        Diff::new(entry!(
            0x00d3_1730,
            utility_ops::support_92_builds_the_record_and_calls::builds_the_record_and_calls(
                Ptr, u32, u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0104_d000, 0x1000);
            e.mem.set_u32(0x0104_da48, 0x7f7f_ffee);
            let seen = Rc::new(RefCell::new(Vec::<Vec<u32>>::new()));
            let log = Rc::clone(&seen);
            e.register_double(0x00d3_15d0, move |e, a| {
                let mut words = a.to_vec();
                for word in 0..3 {
                    words.push(e.mem.u32(a[4] + word * 4));
                }
                log.borrow_mut().push(words);
                Ret::default()
            });
            let this = e.mem.alloc(0x10);
            args![this, 1u32, 2u32, 3u32, 4u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpheightfieldagent {
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::utility_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const REGISTER_AGENT: u32 = 0x00cf_bbe0;
    const SET_MUL_INVERSE_MUL: u32 = 0x00cb_22f0;
    const ALLOCATOR: u32 = 0x0950_0000;
    const COLLECTOR: u32 = 0x0920_0000;
    const MOVE: [Vec4; 4] = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [10.0, 20.0, 30.0, 1.0],
    ];
    const ROWS_A: [Vec4; 4] = [
        [0.0, 1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [100.0, 200.0, 300.0, 1.0],
    ];
    const ROWS_B: [Vec4; 4] = [
        [0.0, 1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [1.0, 2.0, 3.0, 1.0],
    ];
    type Requests = Rc<RefCell<Vec<Vec<u32>>>>;
    const SHAPE_A: u32 = 0x0900_0000;
    const SHAPE_B: u32 = 0x0910_0000;
    const SPHERES: [Vec4; 3] = [
        [1.0, 2.0, 3.0, 0.5],
        [4.0, 5.0, 6.0, 0.25],
        [7.0, 8.0, 9.0, 0.125],
    ];
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Scene {
        log: Log,
        body_a: u32,
        body_b: u32,
        input: u32,
        collector: u32,
        stack: u32,
        router: u32,
        stream: u32,
        records: u32,
        requests: Requests,
    }

    fn capture(e: &mut Engine, address: u32, eax: u32, blocks: &'static [(usize, u32)]) -> Seen {
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&seen);
        e.register_double(address, move |e, a| {
            let words = blocks
                .iter()
                .map(|&(index, len)| (0..len / 4).map(|n| e.mem.u32(a[index] + 4 * n)).collect())
                .collect();
            sink.borrow_mut().push((a.to_vec(), words));
            Ret {
                eax,
                ..Ret::default()
            }
        });
        seen
    }

    pub(crate) fn log_double(e: &mut Engine, log: &Log, address: u32, eax: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }
    pub(crate) fn logging_object(e: &mut Engine, log: &Log, base: u32) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for slot in (0..0x40).step_by(4) {
            log_double(e, log, base + slot, 0);
            e.mem.set_u32(vtable + slot, base + slot);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }
    pub(crate) fn monitor(e: &mut Engine, room: u32) -> (u32, u32) {
        e.set_global(PROFILE_SLOT, 3u32);
        let stream = e.mem.alloc(0x20);
        let records = e.mem.alloc(room);
        e.mem.set_u32(stream + 4, records);
        e.mem.set_u32(stream + 0xc, records + room);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        (stream, records)
    }
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;
    type Seen = crate::Observations<(Vec<u32>, Vec<Vec<u32>>)>;
    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    #[test]
    fn registration_builds_the_agent_entries_for_the_height_field_pair() {
        Diff::new(entry!(0x00d3_21e0, utility_ops::hkpheightfieldagent::registration_builds_the_agent_entries_for_the_height_field_pair(Ptr))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let distances: &[f32] = &[];


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let (stream, records) = monitor(e, 0x400);
        let stack = e.mem.alloc(0x1000);
        let allocator = logging_object(e, &log, ALLOCATOR);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router, stack);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(SET_MUL_INVERSE_MUL, |e, a| {
            for (row, value) in MOVE.into_iter().enumerate() {
                store_vec(e, a[0] + 0x10 * row as u32, value);
            }
            Ret::default()
        });
        let spheres = e.mem.alloc(0x40);
        for (n, sphere) in SPHERES.into_iter().enumerate() {
            store_vec(e, spheres + 0x10 * n as u32, sphere);
        }
        let shape_a = logging_object(e, &log, SHAPE_A);
        log_double(e, &log, SHAPE_A + 0x2c, distances.len() as u32);
        log_double(e, &log, SHAPE_A + 0x30, spheres);
        let shape_b = logging_object(e, &log, SHAPE_B);
        let requests: Requests = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&requests);
        let answers = distances.to_vec();
        e.register_double(SHAPE_B + 0x2c, move |e, a| {
            let request = vec![
                e.mem.u32(a[1]),
                e.mem.u32(a[1] + 4),
                e.mem.u32(a[1] + 8),
                a[2],
            ];
            sink.borrow_mut().push(request);
            for (n, distance) in answers.iter().enumerate() {
                store_vec(e, a[2] + 0x10 * n as u32, [1.0, 0.0, 0.0, *distance]);
            }
            Ret::default()
        });
        let collector = logging_object(e, &log, COLLECTOR);
        let mut bodies = [0u32; 2];
        for (body, (shape, rows)) in bodies
            .iter_mut()
            .zip([(shape_a, ROWS_A), (shape_b, ROWS_B)])
        {
            let motion = e.mem.alloc(0x40);
            for (row, value) in rows.into_iter().enumerate() {
                store_vec(e, motion + 0x10 * row as u32, value);
            }
            *body = e.mem.alloc(0x10);
            e.mem.set_u32(*body, shape);
            e.mem.set_u32(*body + 8, motion);
        }
        let input = e.mem.alloc(0x100);
        e.mem.set_f32(input + 8, 1.0);
        store_vec(e, input + 0x50, [4.0, 8.0, 16.0, 2.0]);
        e.mem.set_f32(input + 0x60, 3.0);
        let _s = Scene{log,
            body_a: bodies[0],
            body_b: bodies[1],
            input,
            collector,
            stack,
            router,
            stream,
            records,
            requests,
        };
        let _seen = capture(e, REGISTER_AGENT, 0, &[(1, 0x14)]);
args![0xd15bu32].to_vec()
}).run().assert_same();
    }
}

mod hkpcollectioncollectionagent3 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{utility_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const STREAM_VISIT: u32 = 0x00da_4900;
    const FIRST: u32 = 0x0910_0000;
    const SECOND: u32 = 0x0920_0000;
    pub(crate) fn log_double(e: &mut Engine, log: &Log, address: u32, eax: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }
    pub(crate) fn logging_object(e: &mut Engine, log: &Log, base: u32) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for slot in (0..0x40).step_by(4) {
            log_double(e, log, base + slot, 0);
            e.mem.set_u32(vtable + slot, base + slot);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }
    fn words(e: &Engine, at: u32, n: u32) -> Vec<u32> {
        (0..n).map(|word| e.mem.u32(at + 4 * word)).collect()
    }
    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;
    const REGISTER_AGENT3: u32 = 0x00cf_bd60;
    #[test]
    fn hands_its_last_two_words_to() {
        Diff::new(entry!(0x00d3_4d60, utility_ops::hkpcollectioncollectionagent3::hands_its_last_two_words_to(u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.register(0x00da_3510, |_, a| Ret {
            eax: a[0] + a[1],
            ..Ret::default()
        });

args![1u32, 2u32, 3u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_visit_block_holds_the_words_and_the_two_answers() {
        Diff::new(entry!(0x00d3_4db0, utility_ops::hkpcollectioncollectionagent3::the_visit_block_holds_the_words_and_the_two_answers(u32, u32, Ptr, Ptr, u32, u32, u32))).goes_by_address(&[0x00da_4900]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let first = logging_object(e, &log, FIRST);
        let second = logging_object(e, &log, SECOND);
        log_double(e, &log, FIRST + 0x10, 0xa1);
        log_double(e, &log, SECOND + 0x10, 0xb2);
        let holders = e.mem.alloc(8);
        e.mem.set_u32(holders, first);
        e.mem.set_u32(holders + 4, second);
        let seen: Rc<RefCell<Vec<Vec<u32>>>> = Rc::new(RefCell::new(Vec::new()));
        let copy = Rc::clone(&seen);
        e.register_double(STREAM_VISIT, move |e, a| {
            let mut noted = a.to_vec();
            noted.extend(words(e, a[1], 7));
            copy.borrow_mut().push(noted);
            Ret::default()
        });
args![0xdead, 0x1000, holders, holders + 4, 0x55, 0x66, 0x77].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_entry_filler_sets_the_functions_and_the_first_flag() {
        Diff::new(entry!(0x00d3_6270, utility_ops::hkpcollectioncollectionagent3::the_entry_filler_sets_the_functions_and_the_first_flag(Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let entry = e.mem.alloc(0x40);
        e.mem.write(entry, &[0xaa; 0x40]);
args![entry].to_vec()
}).run().assert_same();
    }

    #[test]
    fn registration_covers_the_four_type_pairs() {
        Diff::new(entry!(
            0x00d3_62c0,
            utility_ops::hkpcollectioncollectionagent3::registration_covers_the_four_type_pairs(
                Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let dispatcher = e.mem.alloc(0x2000);
            let seen: Rc<RefCell<Vec<Vec<u32>>>> = Rc::new(RefCell::new(Vec::new()));
            let copy = Rc::clone(&seen);
            e.register_double(REGISTER_AGENT3, move |e, a| {
                let mut noted = a.to_vec();
                noted.extend(words(e, a[1], 12));
                noted.extend(e.mem.bytes(a[1] + 0x30, 4).into_iter().map(u32::from));
                copy.borrow_mut().push(noted);
                Ret::default()
            });
            args![dispatcher].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpspheretriangleagent {
    const ZERO_F32: u32 = 0x0101_1d78;
    const THREE_F32: u32 = 0x0101_7718;
    const HALF_F32: u32 = 0x0101_6248;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{utility_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    fn registrar(e: &mut Engine, address: u32) -> Rc<RefCell<Vec<Vec<u32>>>> {
        let seen: Rc<RefCell<Vec<Vec<u32>>>> = Rc::new(RefCell::new(Vec::new()));
        let copy = Rc::clone(&seen);
        e.register_double(address, move |e, a| {
            let mut words = a.to_vec();
            words.extend((0..4).map(|n| e.mem.u32(a[1] + 4 * n)));
            words.extend([0x10, 0x11].map(|at| u32::from(e.mem.u8(a[1] + at))));
            copy.borrow_mut().push(words);
            Ret::default()
        });
        seen
    }
    #[test]
    fn the_direct_entry_is_filled() {
        Diff::new(entry!(0x00d3_dbe0, utility_ops::hkpspheretriangleagent::the_direct_entry_is_filled(Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        e.set_global(ZERO_F32, 0.0f32);
        e.set_global(THREE_F32, 3.0f32);
        e.set_global(HALF_F32, 0.5f32);
        for lane in 0..4u32 {
            e.mem.set_u32(0x010c_44d0 + 4 * lane, 0x8000_0000);
            let sign = if lane < 3 { 0x8000_0000 } else { 0 };
            e.mem.set_u32(0x010c_4c00 + 4 * lane, sign);
        }

        let entry = e.mem.alloc(0x14);
args![entry].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_symmetric_entry_is_filled() {
        Diff::new(entry!(0x00d3_dc10, utility_ops::hkpspheretriangleagent::the_symmetric_entry_is_filled(Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        e.set_global(ZERO_F32, 0.0f32);
        e.set_global(THREE_F32, 3.0f32);
        e.set_global(HALF_F32, 0.5f32);
        for lane in 0..4u32 {
            e.mem.set_u32(0x010c_44d0 + 4 * lane, 0x8000_0000);
            let sign = if lane < 3 { 0x8000_0000 } else { 0 };
            e.mem.set_u32(0x010c_4c00 + 4 * lane, sign);
        }

        let entry = e.mem.alloc(0x14);
args![entry].to_vec()
}).run().assert_same();
    }

    #[test]
    fn registration_adds_the_symmetric_then_the_direct_entry() {
        Diff::new(entry!(0x00d3_dc40, utility_ops::hkpspheretriangleagent::registration_adds_the_symmetric_then_the_direct_entry(Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let registrar_at: u32 = 0x00cf_bbe0;


        e.map(0x0100_0000, 0x0030_0000);

        e.set_global(ZERO_F32, 0.0f32);
        e.set_global(THREE_F32, 3.0f32);
        e.set_global(HALF_F32, 0.5f32);
        for lane in 0..4u32 {
            e.mem.set_u32(0x010c_44d0 + 4 * lane, 0x8000_0000);
            let sign = if lane < 3 { 0x8000_0000 } else { 0 };
            e.mem.set_u32(0x010c_4c00 + 4 * lane, sign);
        }

        let _seen = registrar(e, registrar_at);
args![0xd15bu32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_other_registration_adds_the_same_entries() {
        Diff::new(entry!(
            0x00d3_dca0,
            utility_ops::hkpspheretriangleagent::the_other_registration_adds_the_same_entries(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let registrar_at: u32 = 0x00cf_bcc0;
            e.map(0x0100_0000, 0x0030_0000);

            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            for lane in 0..4u32 {
                e.mem.set_u32(0x010c_44d0 + 4 * lane, 0x8000_0000);
                let sign = if lane < 3 { 0x8000_0000 } else { 0 };
                e.mem.set_u32(0x010c_4c00 + 4 * lane, sign);
            }

            let _seen = registrar(e, registrar_at);
            args![0xd15bu32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpspherecapsuleagent {
    const ZERO_F32: u32 = 0x0101_1d78;
    const THREE_F32: u32 = 0x0101_7718;
    const HALF_F32: u32 = 0x0101_6248;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{utility_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const REGISTER_AGENT: u32 = 0x00cf_bbe0;
    #[test]
    fn registration_adds_the_symmetric_then_the_direct_entry() {
        Diff::new(entry!(0x00d3_ef70, utility_ops::hkpspherecapsuleagent::registration_adds_the_symmetric_then_the_direct_entry(Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        e.set_global(ZERO_F32, 0.0f32);
        e.set_global(THREE_F32, 3.0f32);
        e.set_global(HALF_F32, 0.5f32);
        for lane in 0..4u32 {
            e.mem.set_u32(0x010c_44d0 + 4 * lane, 0x8000_0000);
            let sign = if lane < 3 { 0x8000_0000 } else { 0 };
            e.mem.set_u32(0x010c_4c00 + 4 * lane, sign);
        }

        let seen: Rc<RefCell<Vec<Vec<u32>>>> = Rc::new(RefCell::new(Vec::new()));
        let copy = Rc::clone(&seen);
        e.register_double(REGISTER_AGENT, move |e, a| {
            let mut words = a.to_vec();
            words.extend((0..4).map(|n| e.mem.u32(a[1] + 4 * n)));
            words.extend([0x10, 0x11].map(|at| u32::from(e.mem.u8(a[1] + at))));
            copy.borrow_mut().push(words);
            Ret::default()
        });
args![0xd15bu32].to_vec()
}).run().assert_same();
    }
}

mod support_92_calls_on_a_non_null_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{utility_ops, HAVOK};

    #[test]
    fn calls_on_a_non_null_object() {
        Diff::new(entry!(0x00d3_fdf0, utility_ops::support_92_calls_on_a_non_null_object::calls_on_a_non_null_object(u32, u32, u32) -> u32)).goes_by_address(&[0x00db_0920]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.register(0x00db_0920, |_, _| Ret::default());

args![0u32, 0u32, 0x1000u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hands_its_four_words_to() {
        Diff::new(entry!(0x00d3_fe70, utility_ops::support_92_calls_on_a_non_null_object::hands_its_four_words_to(u32, Ptr, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let owner = e.mem.alloc(8);
        e.mem.set_u8(owner + 2, 7);
        let object = e.mem.alloc(0x60);
        e.mem.set_u8(object + 0x21, 1);
        e.mem.set_u16(object + 2, 0x1234);
        e.put_vtable(0x0900_0000, &[0, 0, 0, 0, 0, 0x0900_0100]);
        let receiver = e.mem.alloc(8);
        e.mem.set_u32(receiver, 0x0900_0000);
        e.register(0x0900_0100, |_, _| Ret::default());

args![owner, object, receiver, 0x99u32].to_vec()
}).run().assert_same();
    }
}

mod support_93_finds_the_entry_and_calls {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::utility_ops;

    #[test]
    fn finds_the_entry_and_calls() {
        Diff::new(entry!(0x00d4_17b0, utility_ops::support_93_finds_the_entry_and_calls::finds_the_entry_and_calls(u32, u32, u32) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.register(0x00da_e340, |_, _| Ret {
            eax: 0x4242,
            ..Ret::default()
        });
        let object = e.mem.alloc(0x60);
        e.mem.set_u8(object + 0xe, 3);
        for (index, word) in [5u16, 9, 7].into_iter().enumerate() {
            e.mem.set_u16(object + 0x12 + index as u32 * 8, word);
        }

args![0u32, object, 0x1_0009u32].to_vec()
}).run().assert_same();
    }
}

mod hkarraystreamwriter {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{utility_ops, HAVOK};

    #[test]
    fn constructor() {
        Diff::new(entry!(0x00d4_66e0, utility_ops::hkarraystreamwriter::constructor(Ptr, u32, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let this = e.mem.alloc(0x14);
args![this, 0x1234u32, 1u32].to_vec()
}).run().assert_same();
    }
}

mod support_93_hands_the_object_to_and_answers_its_result {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::utility_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    fn recording_double(e: &mut Engine, address: u32, answer: u32) -> CallLog {
        let log: CallLog = Rc::new(RefCell::new(Vec::new()));
        let seen = Rc::clone(&log);
        e.register_double(address, move |_, a| {
            seen.borrow_mut().push(a.to_vec());
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
        log
    }
    type CallLog = Rc<RefCell<Vec<Vec<u32>>>>;
    #[test]
    fn hands_the_object_to_and_answers_its_result() {
        Diff::new(entry!(0x00d4_b380, utility_ops::support_93_hands_the_object_to_and_answers_its_result::hands_the_object_to_and_answers_its_result(Ptr) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let _log = recording_double(e, 0x00d5_6800, 0x66);
args![0x4000u32].to_vec()
}).run().assert_same();
    }
}

mod hkpspringaction {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::utility_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ENTITY_ACTIVATE: u32 = 0x00c9_c1d0;
    const MINIMUM_LENGTH: u32 = 0x0101_7d00;
    const SET_TRANSFORMED_INVERSE_POS: u32 = 0x00c7_f690;
    const APPLY_FORCE: u32 = 0x0900_0058;
    type Applied = crate::Observations<(Vec<u32>, Vec4, Vec4)>;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Spring<'a> {
        e: &'a mut Engine,
        log: Log,
        this: u32,
        entity_a: u32,
        entity_b: u32,
        step: u32,
        applied: Applied,
    }
    pub(crate) fn log_double(e: &mut Engine, log: &Log, address: u32, eax: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }
    fn world(s: &mut Spring, address: u32, points: [Vec4; 2]) {
        let log = Rc::clone(&s.log);
        let (transform_a, transform_b) = (s.entity_a + 0xf0, s.entity_b + 0xf0);
        s.e.register_double(address, move |e, a| {
            log.borrow_mut().push((address, a.to_vec()));
            let point = if a[1] == transform_a {
                points[0]
            } else {
                assert_eq!(a[1], transform_b);
                points[1]
            };
            store_vec(e, a[0], point);
            Ret::default()
        });
    }
    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;
    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    pub(crate) type Vec4 = [f32; 4];
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    #[test]
    fn world_space_pivots_go_into_each_entitys_space() {
        Diff::new(entry!(
            0x00d4_d390,
            utility_ops::hkpspringaction::world_space_pivots_go_into_each_entitys_space(
                Ptr, Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00c7_f690])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let vtable = e.mem.alloc(0x80);
            e.mem.set_u32(vtable + 0x58, APPLY_FORCE);
            let entity = |e: &mut Engine| {
                let entity = e.mem.alloc(0x200);
                e.mem.set_u32(entity + 0xe0, vtable);
                entity
            };
            let entity_a = entity(e);
            let entity_b = entity(e);
            let this = e.mem.alloc(0x80);
            e.mem.set_u32(this + 0x18, entity_a);
            e.mem.set_u32(this + 0x1c, entity_b);
            let step = e.mem.alloc(0x10);
            e.mem.set_f32(step + 8, 0.5);
            e.mem.set_f32(MINIMUM_LENGTH, 0.001);
            log_double(e, &log, ENTITY_ACTIVATE, 0);
            let applied: Applied = Rc::new(RefCell::new(Vec::new()));
            let copy = Rc::clone(&applied);
            e.register_double(APPLY_FORCE, move |e, a| {
                copy.borrow_mut()
                    .push((a.to_vec(), load_vec(e, a[2]), load_vec(e, a[3])));
                Ret::default()
            });
            let mut s = Spring {
                e,
                log,
                this,
                entity_a,
                entity_b,
                step,
                applied,
            };
            let pivot_a = s.e.mem.alloc(0x10);
            let pivot_b = s.e.mem.alloc(0x10);
            store_vec(s.e, pivot_a, [1.0, 2.0, 3.0, 0.0]);
            store_vec(s.e, pivot_b, [4.0, 6.0, 3.0, 0.0]);
            world(&mut s, SET_TRANSFORMED_INVERSE_POS, [[0.5; 4], [0.25; 4]]);
            args![s.this, pivot_a, pivot_b].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_95_runs_for_each_world_on_this_minus_8 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::utility_ops;
    use std::cell::Cell;
    use std::rc::Rc;
    const FIND_WORLD_RECORD: u32 = 0x00d6_3ff0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const TAKE_DOWN_WORLD_RECORD: u32 = 0x00d6_41f0;
    const WORLD_ADD_ISLAND_LISTENER: u32 = 0x00c9_3820;
    const WORLD_ADD_POST_SIMULATION_LISTENER: u32 = 0x00c9_3920;
    const WORLD_REMOVE_ISLAND_LISTENER: u32 = 0x00c9_17a0;
    const WORLD_REMOVE_POST_SIMULATION_LISTENER: u32 = 0x00c9_18e0;
    const WORLD_VIEWER_CONSTRUCT: u32 = 0x00dd_ccb0;
    const WORLD_VIEWER_DESTRUCT: u32 = 0x00dd_cc60;
    const ALLOCATE: u32 = 0x0900_0201;
    const ALLOCATOR: u32 = 0x0900_0120;
    const ALLOCATOR_VTABLE: u32 = 0x0900_0140;
    const FREE_ARRAY: u32 = 0x0900_0203;
    const FREE_BLOCK: u32 = 0x0900_0202;
    const LISTENER_CALLBACK: u32 = 0x0900_0204;
    const LISTENER_VTABLE: u32 = 0x0900_0160;
    type Log = crate::Observations<(u32, Vec<u32>)>;
    const ROUTER: u32 = 0x0900_0100;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Rig<'a> {
        e: &'a mut Engine,
        log: Log,
        found: Rc<Cell<i32>>,
        fail_allocation: Rc<Cell<bool>>,
    }
    fn record(e: &mut Engine, log: &Log, address: u32, answer: u32) {
        let seen = Rc::clone(log);
        e.register_double(address, move |_, a| {
            seen.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }
    fn viewer(e: &mut Engine) -> u32 {
        let this = e.mem.alloc(0x60);
        e.mem.set_u32(this + 0x28, LISTENER_VTABLE);
        this
    }
    fn world(e: &mut Engine) -> u32 {
        let world = e.mem.alloc(0x80);
        let single = island(e, &[0x31, 0x32]);
        let first = island(e, &[0x11]);
        let second = island(e, &[0x21, 0x22]);
        let third = island(e, &[]);
        let list_a = e.mem.alloc(8);
        e.mem.set_u32(list_a, first);
        e.mem.set_u32(list_a + 4, second);
        let list_b = e.mem.alloc(4);
        e.mem.set_u32(list_b, third);
        e.mem.set_u32(world + 0x20, single);
        e.mem.set_u32(world + 0x28, list_a);
        e.mem.set_u32(world + 0x2c, 2);
        e.mem.set_u32(world + 0x34, list_b);
        e.mem.set_u32(world + 0x38, 1);
        world
    }
    fn island(e: &mut Engine, entities: &[u32]) -> u32 {
        let island = e.mem.alloc(0x60);
        let data = e.mem.alloc(4 * entities.len() as u32 + 4);
        for (i, v) in entities.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *v);
        }
        e.mem.set_u32(island + 0x48, data);
        e.mem.set_u32(island + 0x4c, entities.len() as u32);
        island
    }
    #[test]
    fn runs_for_each_world_on_this_minus_8() {
        Diff::new(entry!(0x00d6_47b0, utility_ops::support_95_runs_for_each_world_on_this_minus_8::runs_for_each_world_on_this_minus_8(Ptr))).goes_by_address(&[0x00d6_4650]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        e.map(0x0900_0000, 0x1000);
        e.map(0x0126_8000, 0x1000);
        let log: Log = Rc::default();
        e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
        e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
        e.mem.set_u32(ALLOCATOR_VTABLE + 4, ALLOCATE);
        e.mem.set_u32(ALLOCATOR_VTABLE + 8, FREE_BLOCK);
        e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, FREE_ARRAY);
        e.mem.set_u32(LISTENER_VTABLE + 4, LISTENER_CALLBACK);
        record(e, &log, MEMORY_ROUTER, ROUTER);
        let fail_allocation = Rc::new(Cell::new(false));
        let seen = Rc::clone(&log);
        let fail = Rc::clone(&fail_allocation);
        e.register_double(ALLOCATE, move |e, a| {
            seen.borrow_mut().push((ALLOCATE, a.to_vec()));
            Ret {
                eax: if fail.get() { 0 } else { e.mem.alloc(a[1]) },
                ..Ret::default()
            }
        });
        record(e, &log, FREE_BLOCK, 0);
        record(e, &log, FREE_ARRAY, 0);
        record(e, &log, LISTENER_CALLBACK, 0);
        for address in [
            WORLD_ADD_ISLAND_LISTENER,
            WORLD_REMOVE_ISLAND_LISTENER,
            WORLD_ADD_POST_SIMULATION_LISTENER,
            WORLD_REMOVE_POST_SIMULATION_LISTENER,
            TAKE_DOWN_WORLD_RECORD,
            WORLD_VIEWER_CONSTRUCT,
        ] {
            record(e, &log, address, 0);
        }
        record(e, &log, WORLD_VIEWER_DESTRUCT, 0x99);
        let found = Rc::new(Cell::new(-1));
        let seen = Rc::clone(&log);
        let index = Rc::clone(&found);
        e.register_double(FIND_WORLD_RECORD, move |_, a| {
            seen.borrow_mut().push((FIND_WORLD_RECORD, a.to_vec()));
            Ret {
                eax: index.get() as u32,
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(0x00c9_0940, move |e, a| {
            seen.borrow_mut().push((0x00c9_0940, a.to_vec()));
            let array = a[1];
            let data = e.mem.alloc(64);
            let size = e.mem.u32(array + 4);
            for i in 0..size {
                let word = e.mem.u32(e.mem.u32(array) + 4 * i);
                e.mem.set_u32(data + 4 * i, word);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, 16);
            Ret::default()
        });
        let rig = Rig { e, log,
            found,
            fail_allocation,
        };

        let viewer_base = viewer(rig.e);
        let this = viewer_base + 8;
        let first = world(rig.e);
        let second = world(rig.e);
        let list = rig.e.mem.alloc(8);
        rig.e.mem.set_u32(list, first);
        rig.e.mem.set_u32(list + 4, second);
        let container = rig.e.mem.alloc(0x80);
        rig.e.mem.set_u32(container + 0x70, 2);
        rig.e.mem.set_u32(container + 0x6c, list);
        rig.e.mem.set_u32(this + 0x1c, container);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn runs_on_this_minus_0x20() {
        Diff::new(entry!(
            0x00d6_47f0,
            utility_ops::support_95_runs_for_each_world_on_this_minus_8::runs_on_this_minus_0x20(
                Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00d6_4650])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0900_0000, 0x1000);
            e.map(0x0126_8000, 0x1000);
            let log: Log = Rc::default();
            e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
            e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
            e.mem.set_u32(ALLOCATOR_VTABLE + 4, ALLOCATE);
            e.mem.set_u32(ALLOCATOR_VTABLE + 8, FREE_BLOCK);
            e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, FREE_ARRAY);
            e.mem.set_u32(LISTENER_VTABLE + 4, LISTENER_CALLBACK);
            record(e, &log, MEMORY_ROUTER, ROUTER);
            let fail_allocation = Rc::new(Cell::new(false));
            let seen = Rc::clone(&log);
            let fail = Rc::clone(&fail_allocation);
            e.register_double(ALLOCATE, move |e, a| {
                seen.borrow_mut().push((ALLOCATE, a.to_vec()));
                Ret {
                    eax: if fail.get() { 0 } else { e.mem.alloc(a[1]) },
                    ..Ret::default()
                }
            });
            record(e, &log, FREE_BLOCK, 0);
            record(e, &log, FREE_ARRAY, 0);
            record(e, &log, LISTENER_CALLBACK, 0);
            for address in [
                WORLD_ADD_ISLAND_LISTENER,
                WORLD_REMOVE_ISLAND_LISTENER,
                WORLD_ADD_POST_SIMULATION_LISTENER,
                WORLD_REMOVE_POST_SIMULATION_LISTENER,
                TAKE_DOWN_WORLD_RECORD,
                WORLD_VIEWER_CONSTRUCT,
            ] {
                record(e, &log, address, 0);
            }
            record(e, &log, WORLD_VIEWER_DESTRUCT, 0x99);
            let found = Rc::new(Cell::new(-1));
            let seen = Rc::clone(&log);
            let index = Rc::clone(&found);
            e.register_double(FIND_WORLD_RECORD, move |_, a| {
                seen.borrow_mut().push((FIND_WORLD_RECORD, a.to_vec()));
                Ret {
                    eax: index.get() as u32,
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            e.register_double(0x00c9_0940, move |e, a| {
                seen.borrow_mut().push((0x00c9_0940, a.to_vec()));
                let array = a[1];
                let data = e.mem.alloc(64);
                let size = e.mem.u32(array + 4);
                for i in 0..size {
                    let word = e.mem.u32(e.mem.u32(array) + 4 * i);
                    e.mem.set_u32(data + 4 * i, word);
                }
                e.mem.set_u32(array, data);
                e.mem.set_u32(array + 8, 16);
                Ret::default()
            });
            let rig = Rig {
                e,
                log,
                found,
                fail_allocation,
            };
            let world = world(rig.e);
            let base = viewer(rig.e);
            args![base + 0x20, world].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn and_pass_the_adjusted_listener() {
        Diff::new(entry!(0x00d6_49f0, utility_ops::support_95_runs_for_each_world_on_this_minus_8::and_pass_the_adjusted_listener(Ptr, Ptr))).goes_by_address(&[0x00c9_3920]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        e.map(0x0900_0000, 0x1000);
        e.map(0x0126_8000, 0x1000);
        let log: Log = Rc::default();
        e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
        e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
        e.mem.set_u32(ALLOCATOR_VTABLE + 4, ALLOCATE);
        e.mem.set_u32(ALLOCATOR_VTABLE + 8, FREE_BLOCK);
        e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, FREE_ARRAY);
        e.mem.set_u32(LISTENER_VTABLE + 4, LISTENER_CALLBACK);
        record(e, &log, MEMORY_ROUTER, ROUTER);
        let fail_allocation = Rc::new(Cell::new(false));
        let seen = Rc::clone(&log);
        let fail = Rc::clone(&fail_allocation);
        e.register_double(ALLOCATE, move |e, a| {
            seen.borrow_mut().push((ALLOCATE, a.to_vec()));
            Ret {
                eax: if fail.get() { 0 } else { e.mem.alloc(a[1]) },
                ..Ret::default()
            }
        });
        record(e, &log, FREE_BLOCK, 0);
        record(e, &log, FREE_ARRAY, 0);
        record(e, &log, LISTENER_CALLBACK, 0);
        for address in [
            WORLD_ADD_ISLAND_LISTENER,
            WORLD_REMOVE_ISLAND_LISTENER,
            WORLD_ADD_POST_SIMULATION_LISTENER,
            WORLD_REMOVE_POST_SIMULATION_LISTENER,
            TAKE_DOWN_WORLD_RECORD,
            WORLD_VIEWER_CONSTRUCT,
        ] {
            record(e, &log, address, 0);
        }
        record(e, &log, WORLD_VIEWER_DESTRUCT, 0x99);
        let found = Rc::new(Cell::new(-1));
        let seen = Rc::clone(&log);
        let index = Rc::clone(&found);
        e.register_double(FIND_WORLD_RECORD, move |_, a| {
            seen.borrow_mut().push((FIND_WORLD_RECORD, a.to_vec()));
            Ret {
                eax: index.get() as u32,
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(0x00c9_0940, move |e, a| {
            seen.borrow_mut().push((0x00c9_0940, a.to_vec()));
            let array = a[1];
            let data = e.mem.alloc(64);
            let size = e.mem.u32(array + 4);
            for i in 0..size {
                let word = e.mem.u32(e.mem.u32(array) + 4 * i);
                e.mem.set_u32(data + 4 * i, word);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, 16);
            Ret::default()
        });
        let _rig = Rig { e, log,
            found,
            fail_allocation,
        };
args![0x2020u32, 0x5000u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn and_pass_the_adjusted_listener_ov2() {
        Diff::new(entry!(0x00d6_4a20, utility_ops::support_95_runs_for_each_world_on_this_minus_8::and_pass_the_adjusted_listener_ov2(Ptr, Ptr))).goes_by_address(&[0x00c9_18e0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        e.map(0x0900_0000, 0x1000);
        e.map(0x0126_8000, 0x1000);
        let log: Log = Rc::default();
        e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
        e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
        e.mem.set_u32(ALLOCATOR_VTABLE + 4, ALLOCATE);
        e.mem.set_u32(ALLOCATOR_VTABLE + 8, FREE_BLOCK);
        e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, FREE_ARRAY);
        e.mem.set_u32(LISTENER_VTABLE + 4, LISTENER_CALLBACK);
        record(e, &log, MEMORY_ROUTER, ROUTER);
        let fail_allocation = Rc::new(Cell::new(false));
        let seen = Rc::clone(&log);
        let fail = Rc::clone(&fail_allocation);
        e.register_double(ALLOCATE, move |e, a| {
            seen.borrow_mut().push((ALLOCATE, a.to_vec()));
            Ret {
                eax: if fail.get() { 0 } else { e.mem.alloc(a[1]) },
                ..Ret::default()
            }
        });
        record(e, &log, FREE_BLOCK, 0);
        record(e, &log, FREE_ARRAY, 0);
        record(e, &log, LISTENER_CALLBACK, 0);
        for address in [
            WORLD_ADD_ISLAND_LISTENER,
            WORLD_REMOVE_ISLAND_LISTENER,
            WORLD_ADD_POST_SIMULATION_LISTENER,
            WORLD_REMOVE_POST_SIMULATION_LISTENER,
            TAKE_DOWN_WORLD_RECORD,
            WORLD_VIEWER_CONSTRUCT,
        ] {
            record(e, &log, address, 0);
        }
        record(e, &log, WORLD_VIEWER_DESTRUCT, 0x99);
        let found = Rc::new(Cell::new(-1));
        let seen = Rc::clone(&log);
        let index = Rc::clone(&found);
        e.register_double(FIND_WORLD_RECORD, move |_, a| {
            seen.borrow_mut().push((FIND_WORLD_RECORD, a.to_vec()));
            Ret {
                eax: index.get() as u32,
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(0x00c9_0940, move |e, a| {
            seen.borrow_mut().push((0x00c9_0940, a.to_vec()));
            let array = a[1];
            let data = e.mem.alloc(64);
            let size = e.mem.u32(array + 4);
            for i in 0..size {
                let word = e.mem.u32(e.mem.u32(array) + 4 * i);
                e.mem.set_u32(data + 4 * i, word);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, 16);
            Ret::default()
        });
        let rig = Rig { e, log,
            found,
            fail_allocation,
        };
        rig.e.call(0x00d6_49f0, &args![0x2020u32, 0x5000u32]);
        rig.e.call(0x00d6_49f0, &args![0x20u32, 0x5000u32]);
args![0x2020u32, 0x5000u32].to_vec()
}).run().assert_same();
    }
}

mod hkpshapedisplayviewer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{utility_ops, HAVOK};
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::rc::Rc;
    const GET_PROPERTY: u32 = 0x00c6_d840;
    const PROCESS_ID: u32 = 0x0126_8fe0;
    const HANDLER: u32 = 0x0a30_0000;
    const PROCESS: u32 = 0x55;
    fn body_with(e: &mut Engine, props: &[(u32, u32)]) -> u32 {
        let body = e.mem.alloc(0x100);
        let records = e.mem.alloc(16 * props.len().max(1) as u32);
        for (index, (key, value)) in props.iter().enumerate() {
            e.mem.set_u32(records + 16 * index as u32, *key);
            e.mem.set_u32(records + 16 * index as u32 + 8, *value);
        }
        e.mem.set_u32(body + 0x78, records);
        e.mem.set_i32(body + 0x7c, props.len() as i32);
        body
    }
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }
    fn object_with_slots(e: &mut Engine, log: &Log, base: u32, slots: &[u32]) -> u32 {
        let vtable = e.mem.alloc(0x80);
        for slot in slots {
            log_double(e, log, base + slot, 0);
            e.mem.set_u32(vtable + slot, base + slot);
        }
        let object = e.mem.alloc(0x100);
        e.mem.set_u32(object, vtable);
        object
    }
    fn properties(e: &mut Engine, log: &Log) {
        let log = Rc::clone(log);
        e.register_double(GET_PROPERTY, move |e, a| {
            log.borrow_mut().push((GET_PROPERTY, a.to_vec()));
            let records = e.mem.u32(a[0] + 0x78);
            let count = e.mem.i32(a[0] + 0x7c);
            let mut value = [0, 0];
            for index in 0..count.max(0) as u32 {
                if e.mem.u32(records + 16 * index) == a[2] {
                    value = [
                        e.mem.u32(records + 16 * index + 8),
                        e.mem.u32(records + 16 * index + 0xc),
                    ];
                    break;
                }
            }
            e.mem.set_u32(a[1], value[0]);
            e.mem.set_u32(a[1] + 4, value[1]);
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
    }
    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    pub(crate) fn log_double(e: &mut Engine, log: &Log, address: u32, eax: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }

    const BUILDER_CONSTRUCTOR: u32 = 0x00dd_fb80;
    const BUILDER_ENVIRONMENT: u32 = 0x00dd_fb70;
    const DIAGNOSTIC_SINK: u32 = 0x0126_8360;
    const DISPLAY_CONVEX_CONSTRUCTOR: u32 = 0x00de_1d20;
    const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;
    const MAP_INSERT: u32 = 0x00cb_1870;
    const MAP_REMOVE: u32 = 0x00cb_1fb0;
    const REMOVE_PROPERTY: u32 = 0x00cd_2a50;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const ROUTER: u32 = 0x00c8_5750;
    const STRING_BUFFER_APPEND: u32 = 0x00cc_01c0;
    const STRING_BUFFER_CONSTRUCTOR: u32 = 0x00cb_1600;
    const STRING_BUFFER_DESTRUCTOR: u32 = 0x00cc_00e0;
    fn added_body(e: &mut Engine, props: &[(u32, u32)], shape: u32) -> u32 {
        let body = body_with(e, props);
        e.mem.set_u32(body + 8, WORLD);
        e.mem.set_u32(body + 0x10, shape);
        body
    }
    fn rig(e: &mut Engine, log: &Log, options: [u8; 6]) -> Rig {
        let allocator = memory(e, log);
        properties(e, log);
        let maps = maps(e, log);
        let handler = object_with_slots(e, log, HANDLER, &[4, 8, 0xc, 0x10, 0x14, 0x48, 0x4c]);
        let viewer = e.mem.alloc(0x100);
        e.mem.set_u32(viewer + 0x18, handler);
        let list = e.mem.alloc(0x10);
        e.mem.set_u32(list, WORLD);
        let data = e.mem.alloc(64);
        e.mem.set_u32(list + 4, data);
        e.mem.set_u32(list + 0xc, 16);
        let lists = e.mem.alloc(4);
        e.mem.set_u32(lists, list);
        e.mem.set_u32(viewer + 0x30, lists);
        e.mem.set_u32(viewer + 0x34, 1);
        let listener = viewer + 0x28;
        for (index, option) in options.iter().enumerate() {
            e.mem.set_u8(listener + 0x39 + index as u32, *option);
        }
        e.set_global(PROCESS_ID, PROCESS);
        let sink = object_with_slots(e, log, SINK, &[0xc]);
        e.set_global(DIAGNOSTIC_SINK, sink);
        let vtable = e.mem.alloc(0x10);
        e.mem.set_u32(vtable, GEOMETRY_DESTRUCTOR);
        log_double(e, log, GEOMETRY_DESTRUCTOR, 0);
        let constructions = Rc::clone(log);
        e.register_double(DISPLAY_CONVEX_CONSTRUCTOR, move |e, a| {
            constructions
                .borrow_mut()
                .push((DISPLAY_CONVEX_CONSTRUCTOR, a.to_vec()));
            e.mem.set_u32(a[0], vtable);
            e.mem.set_u32(a[0] + 8, 0x99);
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        for address in [
            BUILDER_ENVIRONMENT,
            BUILDER_CONSTRUCTOR,
            STRING_BUFFER_CONSTRUCTOR,
            STRING_BUFFER_APPEND,
            STRING_BUFFER_DESTRUCTOR,
            REMOVE_PROPERTY,
            REMOVE_REFERENCE,
        ] {
            log_double(e, log, address, 0);
        }
        Rig {
            viewer,
            listener,
            handler,
            list,
            allocator,
            sink,
            maps,
        }
    }
    const GEOMETRY_DESTRUCTOR: u32 = 0x0a80_0000;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Rig {
        viewer: u32,
        listener: u32,
        handler: u32,
        list: u32,
        allocator: u32,
        sink: u32,
        maps: MapState,
    }
    const SINK: u32 = 0x0a50_0000;
    const WORLD: u32 = 0x4444;
    fn maps(e: &mut Engine, log: &Log) -> MapState {
        let state: MapState = Rc::new(RefCell::new(HashMap::new()));
        let get_state = Rc::clone(&state);
        let get_log = Rc::clone(log);
        e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| {
            get_log
                .borrow_mut()
                .push((MAP_GET_WITH_DEFAULT, a.to_vec()));
            Ret {
                eax: get_state
                    .borrow()
                    .get(&(a[0], a[1]))
                    .copied()
                    .unwrap_or(a[2]),
                ..Ret::default()
            }
        });
        let insert_state = Rc::clone(&state);
        let insert_log = Rc::clone(log);
        e.register_double(MAP_INSERT, move |_, a| {
            insert_log.borrow_mut().push((MAP_INSERT, a.to_vec()));
            insert_state.borrow_mut().insert((a[0], a[2]), a[3]);
            Ret::default()
        });
        let remove_state = Rc::clone(&state);
        let remove_log = Rc::clone(log);
        e.register_double(MAP_REMOVE, move |_, a| {
            remove_log.borrow_mut().push((MAP_REMOVE, a.to_vec()));
            remove_state.borrow_mut().remove(&(a[0], a[1]));
            Ret::default()
        });
        state
    }
    fn memory(e: &mut Engine, log: &Log) -> u32 {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE);
        e.mem.set_u32(vtable + 0x10, DEALLOCATE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        log_double(e, log, ROUTER, router);
        let allocations = Rc::clone(log);
        e.register_double(ALLOCATE, move |e, a| {
            allocations.borrow_mut().push((ALLOCATE, a.to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        log_double(e, log, DEALLOCATE, 0);
        allocator
    }
    const ALLOCATE: u32 = 0x0a20_0004;
    const DEALLOCATE: u32 = 0x0a20_0010;
    type MapState = Rc<RefCell<HashMap<(u32, u32), u32>>>;
    const PROCESS_FACTORY: u32 = 0x0126_9cd0;
    const REGISTER_PROCESS: u32 = 0x00dd_9380;
    const ADD_ENTITY_LISTENER: u32 = 0x00c9_3820;
    const ADD_POST_SIMULATION_LISTENER: u32 = 0x00c9_3920;
    const ARRAY_GROW: u32 = 0x00c9_0940;
    const LISTENER: u32 = 0x0a40_0000;
    fn growing_arrays(e: &mut Engine, log: &Log) {
        let log = Rc::clone(log);
        e.register_double(ARRAY_GROW, move |e, a| {
            log.borrow_mut().push((ARRAY_GROW, a.to_vec()));
            let size = e.mem.u32(a[1] + 4);
            let old = e.mem.u32(a[1]);
            let block = e.mem.alloc(64);
            for index in 0..size {
                let word = e.mem.u32(old + 4 * index);
                e.mem.set_u32(block + 4 * index, word);
            }
            e.mem.set_u32(a[1], block);
            e.mem.set_u32(a[1] + 8, 16);
            Ret::default()
        });
    }
    fn registration_world(e: &mut Engine) -> u32 {
        let world = e.mem.alloc(0x80);
        set_islands(e, world, 0x28, &[&[1, 2], &[3]]);
        set_islands(e, world, 0x34, &[&[4]]);
        let fixed = island_with(e, &[5]);
        e.mem.set_u32(world + 0x20, fixed);
        world
    }
    fn island_with(e: &mut Engine, bodies: &[u32]) -> u32 {
        let island = e.mem.alloc(0x60);
        let data = e.mem.alloc(4 * bodies.len().max(1) as u32);
        for (index, body) in bodies.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *body);
        }
        e.mem.set_u32(island + 0x48, data);
        e.mem.set_i32(island + 0x4c, bodies.len() as i32);
        island
    }
    fn set_islands(e: &mut Engine, world: u32, offset: u32, islands: &[&[u32]]) {
        let data = e.mem.alloc(4 * islands.len().max(1) as u32);
        for (index, bodies) in islands.iter().enumerate() {
            let island = island_with(e, bodies);
            e.mem.set_u32(data + 4 * index as u32, island);
        }
        e.mem.set_u32(world + offset, data);
        e.mem.set_i32(world + offset + 4, islands.len() as i32);
    }
    #[test]
    fn list_index_finds_the_entry_with_the_key() {
        Diff::new(entry!(0x00d6_55e0, utility_ops::hkpshapedisplayviewer::list_index_finds_the_entry_with_the_key(Ptr, u32) -> i32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let this = e.mem.alloc(0x40);
        let data = e.mem.alloc(12);
        for (index, key) in [10u32, 20, 30].iter().enumerate() {
            let entry = e.mem.alloc(8);
            e.mem.set_u32(entry, *key);
            e.mem.set_u32(data + 4 * index as u32, entry);
        }
        e.mem.set_u32(this + 0x30, data);
        e.mem.set_i32(this + 0x34, 3);
args![this, 20u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn display_update_hands_the_transform_words_to_the_handler() {
        Diff::new(entry!(0x00d6_5610, utility_ops::hkpshapedisplayviewer::display_update_hands_the_transform_words_to_the_handler(Ptr, Ptr))).goes_by_address(&[0x00d6_6180]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        properties(e, &log);
        e.set_global(PROCESS_ID, PROCESS);
        let handler = object_with_slots(e, &log, HANDLER, &[0x10]);
        let this = e.mem.alloc(0x40) + 0x20;
        e.mem.set_u32(this - 0x14, handler);
        let named = body_with(e, &[(0x1134, 0x777)]);
args![this, named].to_vec()
}).run().assert_same();
    }

    #[test]
    fn entity_removed_drops_the_display_id_from_the_list() {
        Diff::new(entry!(
            0x00d6_5640,
            utility_ops::hkpshapedisplayviewer::entity_removed_drops_the_display_id_from_the_list(
                Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00d6_55e0, 0x00d6_6180])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let rig = rig(e, &log, [0; 6]);
            let body = added_body(e, &[(0x1135, 0x300)], 0);
            let id = body + 0x10;
            let data = e.mem.u32(rig.list + 4);
            for (index, item) in [1u32, id, 3, 4].iter().enumerate() {
                e.mem.set_u32(data + 4 * index as u32, *item);
            }
            e.mem.set_u32(rig.list + 8, 4);
            args![rig.listener, body].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn list_clear_hands_every_item_to_the_handler_and_empties() {
        Diff::new(entry!(0x00d6_5750, utility_ops::hkpshapedisplayviewer::list_clear_hands_every_item_to_the_handler_and_empties(Ptr, u32))).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let rig = rig(e, &log, [0; 6]);
        let first = e.mem.alloc(8);
        e.mem.set_u32(first, 0x11);
        let second = e.mem.alloc(8);
        e.mem.set_u32(second, 0x22);
        let data = e.mem.u32(rig.list + 4);
        e.mem.set_u32(data, first);
        e.mem.set_u32(data + 4, second);
        e.mem.set_u32(rig.list + 8, 2);
args![rig.viewer, 0u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn register_keeps_the_process_id() {
        Diff::new(entry!(0x00d6_5950, utility_ops::hkpshapedisplayviewer::register_keeps_the_process_id() -> u32)).goes_by_address(&[0x00dd_9380]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        e.set_global(PROCESS_FACTORY, 0x7000u32);
        log_double(e, &log, REGISTER_PROCESS, 9);
args![].to_vec()
}).run().assert_same();
    }

    #[test]
    fn registration_registers_the_listeners_and_announces_the_bodies() {
        Diff::new(entry!(0x00d6_5970, utility_ops::hkpshapedisplayviewer::registration_registers_the_listeners_and_announces_the_bodies(Ptr, Ptr))).goes_by_address(&[0x00c9_3820,0x00c9_3920,0x00c8_5750,0x00c9_0940]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let rig = rig(e, &log, [0; 6]);
        growing_arrays(e, &log);
        log_double(e, &log, ADD_ENTITY_LISTENER, 0);
        log_double(e, &log, ADD_POST_SIMULATION_LISTENER, 0);
        let listener_vtable = e.mem.alloc(0x10);
        e.mem.set_u32(listener_vtable + 4, LISTENER + 4);
        e.mem.set_u32(rig.listener, listener_vtable);
        log_double(e, &log, LISTENER + 4, 0);
        let world = registration_world(e);

        e.mem.set_u32(rig.viewer + 0x30, 0);
        e.mem.set_u32(rig.viewer + 0x34, 0);
        e.mem.set_u32(rig.viewer + 0x38, 0x8000_0000);
args![rig.viewer, world].to_vec()
}).run().assert_same();
    }

    #[test]
    fn display_id_is_the_property_value_or_an_address_in() {
        Diff::new(entry!(0x00d6_6180, utility_ops::hkpshapedisplayviewer::display_id_is_the_property_value_or_an_address_in(Ptr) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        properties(e, &log);
        let plain = body_with(e, &[(0x1135, 5)]);
args![plain].to_vec()
}).run().assert_same();
    }
}

mod support_95_runs_for_each_world_on_this_minus_8_group_22 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::utility_ops;
    use std::cell::Cell;
    use std::rc::Rc;
    const EMPTY_DESTRUCTOR: u32 = 0x00a2_9680;
    const FIND_WORLD_RECORD: u32 = 0x00d6_55e0;
    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const TAKE_DOWN_WORLD_RECORD: u32 = 0x00d6_5750;
    const WORLD_ADDED: u32 = 0x00d6_5970;
    const WORLD_VIEWER_DESTRUCT: u32 = 0x00dd_cc60;
    const ALLOCATOR: u32 = 0x0900_0120;
    const ALLOCATOR_VTABLE: u32 = 0x0900_0140;
    const FREE_ARRAY: u32 = 0x0900_0203;
    const FREE_BLOCK: u32 = 0x0900_0202;
    type Log = crate::Observations<(u32, Vec<u32>)>;
    const ROUTER: u32 = 0x0900_0100;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Rig {
        log: Log,
        found: Rc<Cell<i32>>,
    }
    const WORLD_REMOVE_ISLAND_LISTENER: u32 = 0x00c9_17a0;
    const WORLD_REMOVE_POST_SIMULATION_LISTENER: u32 = 0x00c9_18e0;
    fn record(e: &mut Engine, log: &Log, address: u32, answer: u32) {
        let seen = Rc::clone(log);
        e.register_double(address, move |_, a| {
            seen.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }
    fn viewer_with_records(e: &mut Engine, worlds: &[u32]) -> (u32, Vec<(u32, u32)>) {
        let this = e.mem.alloc(0x60);
        let data = e.mem.alloc(4 * worlds.len() as u32 + 4);
        let mut records = Vec::new();
        for (i, world) in worlds.iter().enumerate() {
            let node = e.mem.alloc(0x10);
            let block = e.mem.alloc(8);
            e.mem.set_u32(node, *world);
            e.mem.set_u32(node + 4, block);
            e.mem.set_u32(node + 8, 2);
            e.mem.set_u32(node + 0xc, 2);
            e.mem.set_u32(data + 4 * i as u32, node);
            records.push((node, block));
        }
        e.mem.set_u32(this + 0x30, data);
        e.mem.set_u32(this + 0x34, worlds.len() as u32);
        e.mem.set_u32(this + 0x38, worlds.len() as u32 + 1);
        (this, records)
    }
    #[test]
    fn runs_for_each_world_on_this_minus_8() {
        Diff::new(entry!(0x00d6_5f70, utility_ops::support_95_runs_for_each_world_on_this_minus_8_group_22::runs_for_each_world_on_this_minus_8(Ptr))).goes_by_address(&[0x00d6_5970]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        e.map(0x0900_0000, 0x1000);
        let log: Log = Rc::default();
        e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
        e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
        e.mem.set_u32(ALLOCATOR_VTABLE + 8, FREE_BLOCK);
        e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, FREE_ARRAY);
        record(e, &log, MEMORY_ROUTER, ROUTER);
        for address in [
            FREE_BLOCK,
            FREE_ARRAY,
            WORLD_ADDED,
            TAKE_DOWN_WORLD_RECORD,
            MAP_CLEAR_AND_DEALLOCATE,
            EMPTY_DESTRUCTOR,
            WORLD_REMOVE_ISLAND_LISTENER,
            WORLD_REMOVE_POST_SIMULATION_LISTENER,
        ] {
            record(e, &log, address, 0);
        }
        record(e, &log, WORLD_VIEWER_DESTRUCT, 0x99);
        let found = Rc::new(Cell::new(-1));
        let seen = Rc::clone(&log);
        let index = Rc::clone(&found);
        e.register_double(FIND_WORLD_RECORD, move |_, a| {
            seen.borrow_mut().push((FIND_WORLD_RECORD, a.to_vec()));
            Ret {
                eax: index.get() as u32,
                ..Ret::default()
            }
        });
        let _rig = Rig{log, found };
        let this = e.mem.alloc(0x60) + 8;
        let list = e.mem.alloc(8);
        e.mem.set_u32(list, 0x1111);
        e.mem.set_u32(list + 4, 0x2222);
        let container = e.mem.alloc(0x80);
        e.mem.set_u32(container + 0x70, 2);
        e.mem.set_u32(container + 0x6c, list);
        e.mem.set_u32(this + 0x1c, container);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn runs_on_this_minus_0x20() {
        Diff::new(entry!(0x00d6_5fb0, utility_ops::support_95_runs_for_each_world_on_this_minus_8_group_22::runs_on_this_minus_0x20(Ptr, Ptr))).goes_by_address(&[0x00d6_5970]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        e.map(0x0900_0000, 0x1000);
        let log: Log = Rc::default();
        e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
        e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
        e.mem.set_u32(ALLOCATOR_VTABLE + 8, FREE_BLOCK);
        e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, FREE_ARRAY);
        record(e, &log, MEMORY_ROUTER, ROUTER);
        for address in [
            FREE_BLOCK,
            FREE_ARRAY,
            WORLD_ADDED,
            TAKE_DOWN_WORLD_RECORD,
            MAP_CLEAR_AND_DEALLOCATE,
            EMPTY_DESTRUCTOR,
            WORLD_REMOVE_ISLAND_LISTENER,
            WORLD_REMOVE_POST_SIMULATION_LISTENER,
        ] {
            record(e, &log, address, 0);
        }
        record(e, &log, WORLD_VIEWER_DESTRUCT, 0x99);
        let found = Rc::new(Cell::new(-1));
        let seen = Rc::clone(&log);
        let index = Rc::clone(&found);
        e.register_double(FIND_WORLD_RECORD, move |_, a| {
            seen.borrow_mut().push((FIND_WORLD_RECORD, a.to_vec()));
            Ret {
                eax: index.get() as u32,
                ..Ret::default()
            }
        });
        let _rig = Rig{log, found };
args![0x2020u32, 0x5000u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn takes_a_record_down_through() {
        Diff::new(entry!(0x00d6_5fc0, utility_ops::support_95_runs_for_each_world_on_this_minus_8_group_22::takes_a_record_down_through(Ptr, i32))).goes_by_address(&[0x00c9_17a0,0x00c9_18e0,0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        e.map(0x0900_0000, 0x1000);
        let log: Log = Rc::default();
        e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
        e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
        e.mem.set_u32(ALLOCATOR_VTABLE + 8, FREE_BLOCK);
        e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, FREE_ARRAY);
        record(e, &log, MEMORY_ROUTER, ROUTER);
        for address in [
            FREE_BLOCK,
            FREE_ARRAY,
            WORLD_ADDED,
            TAKE_DOWN_WORLD_RECORD,
            MAP_CLEAR_AND_DEALLOCATE,
            EMPTY_DESTRUCTOR,
            WORLD_REMOVE_ISLAND_LISTENER,
            WORLD_REMOVE_POST_SIMULATION_LISTENER,
        ] {
            record(e, &log, address, 0);
        }
        record(e, &log, WORLD_VIEWER_DESTRUCT, 0x99);
        let found = Rc::new(Cell::new(-1));
        let seen = Rc::clone(&log);
        let index = Rc::clone(&found);
        e.register_double(FIND_WORLD_RECORD, move |_, a| {
            seen.borrow_mut().push((FIND_WORLD_RECORD, a.to_vec()));
            Ret {
                eax: index.get() as u32,
                ..Ret::default()
            }
        });
        let _rig = Rig{log, found };
        let (this, _records) = viewer_with_records(e, &[0xa1, 0xa2]);
args![this, 0u32].to_vec()
}).run().assert_same();
    }
}

mod support_95_and_run_the_callbacks_on_this_minus_0x20 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::utility_ops;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const WORLD_ADD_PHANTOM_LISTENER: u32 = 0x00c9_3860;
    const WORLD_ADD_POST_SIMULATION_LISTENER: u32 = 0x00c9_3920;
    const WORLD_REMOVE_PHANTOM_LISTENER: u32 = 0x00c9_17f0;
    const WORLD_REMOVE_POST_SIMULATION_LISTENER: u32 = 0x00c9_18e0;
    const WORLD_VIEWER_CONSTRUCT: u32 = 0x00dd_ccb0;
    const WORLD_VIEWER_DESTRUCT: u32 = 0x00dd_cc60;
    const ALLOCATOR: u32 = 0x0900_0120;
    const ALLOCATOR_VTABLE: u32 = 0x0900_0140;
    const FREE_ARRAY: u32 = 0x0900_0203;
    const HANDLER: u32 = 0x0900_0180;
    const HANDLER_CALL: u32 = 0x0900_0206;
    const HANDLER_VTABLE: u32 = 0x0900_01a0;
    const LISTENER_ADDED: u32 = 0x0900_0204;
    const LISTENER_REMOVED: u32 = 0x0900_0205;
    const LISTENER_VTABLE: u32 = 0x0900_0160;
    type Log = crate::Observations<(u32, Vec<u32>)>;
    const ROUTER: u32 = 0x0900_0100;
    fn record(e: &mut Engine, log: &Log, address: u32, answer: u32) {
        let seen = Rc::clone(log);
        e.register_double(address, move |_, a| {
            seen.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }
    fn viewer(e: &mut Engine) -> u32 {
        let this = e.mem.alloc(0x60);
        e.mem.set_u32(this + 0x28, LISTENER_VTABLE);
        this
    }
    fn world(e: &mut Engine, phantoms: &[u32]) -> u32 {
        let world = e.mem.alloc(0x120);
        let data = e.mem.alloc(4 * phantoms.len() as u32 + 4);
        for (i, p) in phantoms.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *p);
        }
        e.mem.set_u32(world + 0x110, data);
        e.mem.set_u32(world + 0x114, phantoms.len() as u32);
        world
    }
    #[test]
    fn and_run_the_callbacks_on_this_minus_0x20() {
        Diff::new(entry!(0x00d6_6370, utility_ops::support_95_and_run_the_callbacks_on_this_minus_0x20::and_run_the_callbacks_on_this_minus_0x20(Ptr, Ptr))).goes_by_address(&[0x00d6_6250]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0900_0000, 0x1000);
        e.map(0x0126_8000, 0x1000);
        let log: Log = Rc::default();
        e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
        e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
        e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, FREE_ARRAY);
        e.mem.set_u32(LISTENER_VTABLE + 4, LISTENER_ADDED);
        e.mem.set_u32(LISTENER_VTABLE + 8, LISTENER_REMOVED);
        e.mem.set_u32(HANDLER, HANDLER_VTABLE);
        e.mem.set_u32(HANDLER_VTABLE + 0x14, HANDLER_CALL);
        record(e, &log, MEMORY_ROUTER, ROUTER);
        for address in [
            FREE_ARRAY,
            LISTENER_ADDED,
            LISTENER_REMOVED,
            HANDLER_CALL,
            WORLD_ADD_PHANTOM_LISTENER,
            WORLD_REMOVE_PHANTOM_LISTENER,
            WORLD_ADD_POST_SIMULATION_LISTENER,
            WORLD_REMOVE_POST_SIMULATION_LISTENER,
            WORLD_VIEWER_CONSTRUCT,
        ] {
            record(e, &log, address, 0);
        }
        record(e, &log, WORLD_VIEWER_DESTRUCT, 0x99);

        let base = viewer(e);
        let world = world(e, &[]);
args![base + 0x20, world].to_vec()
}).run().assert_same();
    }

    #[test]
    fn and_run_the_callbacks_on_this_minus_0x20_ov2() {
        Diff::new(entry!(0x00d6_6380, utility_ops::support_95_and_run_the_callbacks_on_this_minus_0x20::and_run_the_callbacks_on_this_minus_0x20_ov2(Ptr, Ptr))).goes_by_address(&[0x00d6_62c0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0900_0000, 0x1000);
        e.map(0x0126_8000, 0x1000);
        let log: Log = Rc::default();
        e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
        e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
        e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, FREE_ARRAY);
        e.mem.set_u32(LISTENER_VTABLE + 4, LISTENER_ADDED);
        e.mem.set_u32(LISTENER_VTABLE + 8, LISTENER_REMOVED);
        e.mem.set_u32(HANDLER, HANDLER_VTABLE);
        e.mem.set_u32(HANDLER_VTABLE + 0x14, HANDLER_CALL);
        record(e, &log, MEMORY_ROUTER, ROUTER);
        for address in [
            FREE_ARRAY,
            LISTENER_ADDED,
            LISTENER_REMOVED,
            HANDLER_CALL,
            WORLD_ADD_PHANTOM_LISTENER,
            WORLD_REMOVE_PHANTOM_LISTENER,
            WORLD_ADD_POST_SIMULATION_LISTENER,
            WORLD_REMOVE_POST_SIMULATION_LISTENER,
            WORLD_VIEWER_CONSTRUCT,
        ] {
            record(e, &log, address, 0);
        }
        record(e, &log, WORLD_VIEWER_DESTRUCT, 0x99);

        let base = viewer(e);
        let world = world(e, &[]);
        e.call(0x00d6_6370, &args![base + 0x20, world]);
args![base + 0x20, world].to_vec()
}).run().assert_same();
    }
}

mod support_95_and_run_the_callbacks_on_this_minus_0x20_group_24 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::utility_ops;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const WORLD_ADD_ISLAND_LISTENER: u32 = 0x00c9_3820;
    const WORLD_ADD_POST_SIMULATION_LISTENER: u32 = 0x00c9_3920;
    const WORLD_REMOVE_ISLAND_LISTENER: u32 = 0x00c9_17a0;
    const WORLD_REMOVE_POST_SIMULATION_LISTENER: u32 = 0x00c9_18e0;
    const WORLD_VIEWER_CONSTRUCT: u32 = 0x00dd_ccb0;
    const WORLD_VIEWER_DESTRUCT: u32 = 0x00dd_cc60;
    const ALLOCATOR: u32 = 0x0900_0120;
    const ALLOCATOR_VTABLE: u32 = 0x0900_0140;
    const ELEMENT_DESTRUCTOR: u32 = 0x0900_0206;
    const ELEMENT_VTABLE: u32 = 0x0900_0180;
    const FREE_ARRAY: u32 = 0x0900_0203;
    const LISTENER_ADDED: u32 = 0x0900_0204;
    const LISTENER_REMOVED: u32 = 0x0900_0205;
    const LISTENER_VTABLE: u32 = 0x0900_0160;
    type Log = crate::Observations<(u32, Vec<u32>)>;
    const ROUTER: u32 = 0x0900_0100;
    fn record(e: &mut Engine, log: &Log, address: u32, answer: u32) {
        let seen = Rc::clone(log);
        e.register_double(address, move |_, a| {
            seen.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }
    fn viewer(e: &mut Engine) -> u32 {
        let this = e.mem.alloc(0x60);
        e.mem.set_u32(this + 0x28, LISTENER_VTABLE);
        this
    }
    fn world(e: &mut Engine, single: Option<&[u32]>) -> u32 {
        let world = e.mem.alloc(0x80);
        let first = island(e, &[0x11]);
        let second = island(e, &[0x21, 0x22]);
        let third = island(e, &[0x41]);
        let list_a = e.mem.alloc(8);
        e.mem.set_u32(list_a, first);
        e.mem.set_u32(list_a + 4, second);
        let list_b = e.mem.alloc(4);
        e.mem.set_u32(list_b, third);
        if let Some(entities) = single {
            let single = island(e, entities);
            e.mem.set_u32(world + 0x20, single);
        }
        e.mem.set_u32(world + 0x28, list_a);
        e.mem.set_u32(world + 0x2c, 2);
        e.mem.set_u32(world + 0x34, list_b);
        e.mem.set_u32(world + 0x38, 1);
        world
    }
    fn island(e: &mut Engine, entities: &[u32]) -> u32 {
        let island = e.mem.alloc(0x60);
        let data = e.mem.alloc(4 * entities.len() as u32 + 4);
        for (i, v) in entities.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *v);
        }
        e.mem.set_u32(island + 0x48, data);
        e.mem.set_u32(island + 0x4c, entities.len() as u32);
        island
    }
    #[test]
    fn and_run_the_callbacks_on_this_minus_0x20() {
        Diff::new(entry!(0x00d6_7150, utility_ops::support_95_and_run_the_callbacks_on_this_minus_0x20_group_24::and_run_the_callbacks_on_this_minus_0x20(Ptr, Ptr))).goes_by_address(&[0x00d6_6f30]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0900_0000, 0x1000);
        e.map(0x0126_8000, 0x1000);
        let log: Log = Rc::default();
        e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
        e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
        e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, FREE_ARRAY);
        e.mem.set_u32(LISTENER_VTABLE + 4, LISTENER_ADDED);
        e.mem.set_u32(LISTENER_VTABLE + 8, LISTENER_REMOVED);
        e.mem.set_u32(ELEMENT_VTABLE, ELEMENT_DESTRUCTOR);
        record(e, &log, MEMORY_ROUTER, ROUTER);
        for address in [
            FREE_ARRAY,
            LISTENER_ADDED,
            LISTENER_REMOVED,
            ELEMENT_DESTRUCTOR,
            WORLD_ADD_ISLAND_LISTENER,
            WORLD_REMOVE_ISLAND_LISTENER,
            WORLD_ADD_POST_SIMULATION_LISTENER,
            WORLD_REMOVE_POST_SIMULATION_LISTENER,
            WORLD_VIEWER_CONSTRUCT,
        ] {
            record(e, &log, address, 0);
        }
        record(e, &log, WORLD_VIEWER_DESTRUCT, 0x99);

        let base = viewer(e);
        let world = world(e, None);
        e.mem.set_u32(world + 0x2c, 0);
        e.mem.set_u32(world + 0x38, 0);
args![base + 0x20, world].to_vec()
}).run().assert_same();
    }

    #[test]
    fn and_run_the_callbacks_on_this_minus_0x20_ov2() {
        Diff::new(entry!(0x00d6_7160, utility_ops::support_95_and_run_the_callbacks_on_this_minus_0x20_group_24::and_run_the_callbacks_on_this_minus_0x20_ov2(Ptr, Ptr))).goes_by_address(&[0x00d6_7020]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0900_0000, 0x1000);
        e.map(0x0126_8000, 0x1000);
        let log: Log = Rc::default();
        e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
        e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
        e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, FREE_ARRAY);
        e.mem.set_u32(LISTENER_VTABLE + 4, LISTENER_ADDED);
        e.mem.set_u32(LISTENER_VTABLE + 8, LISTENER_REMOVED);
        e.mem.set_u32(ELEMENT_VTABLE, ELEMENT_DESTRUCTOR);
        record(e, &log, MEMORY_ROUTER, ROUTER);
        for address in [
            FREE_ARRAY,
            LISTENER_ADDED,
            LISTENER_REMOVED,
            ELEMENT_DESTRUCTOR,
            WORLD_ADD_ISLAND_LISTENER,
            WORLD_REMOVE_ISLAND_LISTENER,
            WORLD_ADD_POST_SIMULATION_LISTENER,
            WORLD_REMOVE_POST_SIMULATION_LISTENER,
            WORLD_VIEWER_CONSTRUCT,
        ] {
            record(e, &log, address, 0);
        }
        record(e, &log, WORLD_VIEWER_DESTRUCT, 0x99);

        let base = viewer(e);
        let world = world(e, None);
        e.mem.set_u32(world + 0x2c, 0);
        e.mem.set_u32(world + 0x38, 0);
        e.call(0x00d6_7150, &args![base + 0x20, world]);
args![base + 0x20, world].to_vec()
}).run().assert_same();
    }
}

mod support_95_and_answer_the_registered_process_ids {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{utility_ops, HAVOK};
    use std::rc::Rc;
    const ABS_MASK: u32 = 0x0101_7d10;
    const HALF: u32 = 0x0101_6248;
    const INERTIA_PROCESS_ID: u32 = 0x0126_8ffc;
    const TOI_COUNT_PROCESS_ID: u32 = 0x0126_9000;
    const ENTITY_REMOVE_LISTENER: u32 = 0x00c9_c670;
    const MAP_REMOVE: u32 = 0x00cb_1fb0;
    type Log = crate::Observations<(u32, Vec<u32>)>;
    fn record(e: &mut Engine, log: &Log, address: u32, answer: u32) {
        let seen = Rc::clone(log);
        e.register_double(address, move |_, a| {
            seen.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }
    #[test]
    fn and_answer_the_registered_process_ids() {
        Diff::new(entry!(0x00d6_78e0, utility_ops::support_95_and_answer_the_registered_process_ids::and_answer_the_registered_process_ids() -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x0126_8000, 0x2000);
        for lane in 0..4 {
            e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
        }
        e.mem.set_u32(HALF, 0.5f32.to_bits());

        e.set_global(INERTIA_PROCESS_ID, 0x11u32);
        e.set_global(TOI_COUNT_PROCESS_ID, 0x22u32);
args![].to_vec()
}).run().assert_same();
    }

    #[test]
    fn and_answer_the_registered_process_ids_ov2() {
        Diff::new(entry!(0x00d6_7960, utility_ops::support_95_and_answer_the_registered_process_ids::and_answer_the_registered_process_ids_ov2() -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x0126_8000, 0x2000);
        for lane in 0..4 {
            e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
        }
        e.mem.set_u32(HALF, 0.5f32.to_bits());

        e.set_global(INERTIA_PROCESS_ID, 0x11u32);
        e.set_global(TOI_COUNT_PROCESS_ID, 0x22u32);

args![].to_vec()
}).run().assert_same();
    }

    #[test]
    fn and_take_the_entity_out_of_the_listener_and_the() {
        Diff::new(entry!(0x00d6_7b90, utility_ops::support_95_and_answer_the_registered_process_ids::and_take_the_entity_out_of_the_listener_and_the(Ptr, u32))).goes_by_address(&[0x00c9_c670,0x00cb_1fb0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x0126_8000, 0x2000);
        for lane in 0..4 {
            e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
        }
        e.mem.set_u32(HALF, 0.5f32.to_bits());

        let log: Log = Rc::default();
        record(e, &log, ENTITY_REMOVE_LISTENER, 0);
        record(e, &log, MAP_REMOVE, 0);
args![0x1000u32, 0x77u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn and_take_the_entity_out_of_the_listener_and_the_ov2() {
        Diff::new(entry!(0x00d6_7bc0, utility_ops::support_95_and_answer_the_registered_process_ids::and_take_the_entity_out_of_the_listener_and_the_ov2(Ptr, u32))).goes_by_address(&[0x00c9_c670,0x00cb_1fb0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x0126_8000, 0x2000);
        for lane in 0..4 {
            e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
        }
        e.mem.set_u32(HALF, 0.5f32.to_bits());

        let log: Log = Rc::default();
        record(e, &log, ENTITY_REMOVE_LISTENER, 0);
        record(e, &log, MAP_REMOVE, 0);
        e.call(0x00d6_7b90, &args![0x1000u32, 0x77u32]);
args![0x30u32, 0x78u32].to_vec()
}).run().assert_same();
    }
}

mod hkpconvexradiusviewer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{utility_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROCESS_TAG: u32 = 0x0126_9010;
    const TAG: u32 = 0x77;
    fn entry(e: &mut Engine, key: u32, ids: &[u32]) -> u32 {
        let entry = e.mem.alloc(0x10);
        let data = e.mem.alloc(0x20);
        for (index, id) in ids.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *id);
        }
        e.mem.set_u32(entry, key);
        e.mem.set_u32(entry + 4, data);
        e.mem.set_u32(entry + 8, ids.len() as u32);
        e.mem.set_u32(entry + 0xc, 8);
        entry
    }
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }
    fn set_entries(e: &mut Engine, viewer: u32, entries: &[u32]) {
        let data = e.mem.alloc(0x20);
        for (index, entry) in entries.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *entry);
        }
        e.mem.set_u32(viewer + 0x30, data);
        e.mem.set_u32(viewer + 0x34, entries.len() as u32);
    }
    fn viewer(e: &mut Engine, log: &Log) -> (u32, u32) {
        let handler = logging_object(e, log, HANDLER);
        let viewer = e.mem.alloc(0x50);
        e.mem.set_u32(viewer + 0x18, handler);
        (viewer, handler)
    }
    const HANDLER: u32 = 0x0900_0000;
    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;
    pub(crate) fn logging_object(e: &mut Engine, log: &Log, base: u32) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for slot in (0..0x40).step_by(4) {
            log_double(e, log, base + slot, 0);
            e.mem.set_u32(vtable + slot, base + slot);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }
    pub(crate) fn log_double(e: &mut Engine, log: &Log, address: u32, eax: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const COLOUR_AT_3C: u32 = 0x0126_9018;
    const COLOUR_AT_40: u32 = 0x0126_9014;
    const VIEWER_BASE_CONSTRUCTOR: u32 = 0x00dd_ccb0;
    #[test]
    fn lookup_finds_the_entry_of_a_key() {
        Diff::new(entry!(0x00d6_8a70, utility_ops::hkpconvexradiusviewer::lookup_finds_the_entry_of_a_key(Ptr, u32) -> i32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        e.set_global(PROCESS_TAG, TAG);

        let viewer = e.mem.alloc(0x50);
        let first = entry(e, 0x10, &[]);
        let second = entry(e, 0x20, &[]);
        set_entries(e, viewer, &[first, second]);
args![viewer, 0x20u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn removing_an_entity_takes_its_id_out_of_the_entry() {
        Diff::new(entry!(
            0x00d6_8aa0,
            utility_ops::hkpconvexradiusviewer::removing_an_entity_takes_its_id_out_of_the_entry(
                Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.set_global(PROCESS_TAG, TAG);
            let log = new_log();
            let (viewer, handler) = viewer(e, &log);
            let entity = e.mem.alloc(0x20);
            e.mem.set_u32(entity + 8, 0x20);
            e.mem.set_u32(entity + 0x10, 0x1234);
            let id = entity + 0x13;
            let listed = entry(e, 0x20, &[0x111, id, 0x333]);
            let other = entry(e, 0x10, &[]);
            set_entries(e, viewer, &[other, listed]);

            let this = viewer + 0x28;
            e.mem.set_u32(this - 0x10, handler);
            args![this, entity].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn clearing_an_entry_removes_all_its_geometries() {
        Diff::new(entry!(
            0x00d6_8b20,
            utility_ops::hkpconvexradiusviewer::clearing_an_entry_removes_all_its_geometries(
                Ptr, u32
            )
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.set_global(PROCESS_TAG, TAG);
            let log = new_log();
            let (viewer, _handler) = viewer(e, &log);
            let router = e.mem.alloc(0x20);
            log_double(e, &log, MEMORY_ROUTER, router);
            let first = entry(e, 0x10, &[0xa1, 0xa2]);
            let second = entry(e, 0x20, &[0xb1]);
            set_entries(e, viewer, &[first, second]);
            args![viewer, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn constructor_installs_the_vtables_and_colours() {
        Diff::new(entry!(0x00d6_8b90, utility_ops::hkpconvexradiusviewer::constructor_installs_the_vtables_and_colours(Ptr, u32) -> Ptr)).goes_by_address(&[0x00dd_ccb0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        e.set_global(PROCESS_TAG, TAG);
        let log = new_log();
        log_double(e, &log, VIEWER_BASE_CONSTRUCTOR, 0);
        e.set_global(COLOUR_AT_3C, 0xc3c3u32);
        e.set_global(COLOUR_AT_40, 0xc4c4u32);
        let this = e.mem.alloc(0x50);
args![this, 0x5555u32].to_vec()
}).run().assert_same();
    }
}

mod support_96_thunk_adds_the_world_to_the_viewer_at_minus_0x20 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::utility_ops;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const WORLD_ADD_LISTENER_FIRST: u32 = 0x00c9_3820;
    const WORLD_ADD_POST_SIMULATION_LISTENER: u32 = 0x00c9_3920;
    fn viewer(e: &mut Engine, capacity: u32) -> u32 {
        install_router(e);
        let base = e.mem.alloc(0x60);
        let listener_vtable = e.mem.alloc(0x10);
        e.mem.set_u32(listener_vtable + 4, ENTITY_SLOT);
        e.mem.set_u32(base + 0x28, listener_vtable);
        let data = e.mem.alloc(16);
        e.mem.set_u32(base + 0x30, data);
        e.mem.set_u32(base + 0x38, capacity);
        e.register(WORLD_ADD_LISTENER_FIRST, |_, _| Ret::default());
        e.register(WORLD_ADD_POST_SIMULATION_LISTENER, |_, _| Ret::default());
        e.register(ENTITY_SLOT, |_, _| Ret::default());
        base
    }
    const ENTITY_SLOT: u32 = 0x0900_0004;
    fn install_router(e: &mut Engine) -> u32 {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOC_SLOT);
        e.mem.set_u32(vtable + 8, FREE_SLOT);
        e.mem.set_u32(vtable + 0x10, BUFFER_FREE_SLOT);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(ALLOC_SLOT, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register(FREE_SLOT, |_, _| Ret::default());
        e.register(BUFFER_FREE_SLOT, |_, _| Ret::default());
        allocator
    }
    const ALLOC_SLOT: u32 = 0x0900_0001;
    const BUFFER_FREE_SLOT: u32 = 0x0900_0003;
    const FREE_SLOT: u32 = 0x0900_0002;
    #[test]
    fn thunk_adds_the_world_to_the_viewer_at_minus_0x20() {
        Diff::new(entry!(0x00d6_9000, utility_ops::support_96_thunk_adds_the_world_to_the_viewer_at_minus_0x20::thunk_adds_the_world_to_the_viewer_at_minus_0x20(Ptr, u32))).goes_by_address(&[0x00d6_8e60]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let base = viewer(e, 4);
        let world = e.mem.alloc(0x80);

args![base + 0x20, world].to_vec()
}).run().assert_same();
    }
}

mod support_96_and_pass_the_adjusted_listener {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::utility_ops;
    use std::rc::Rc;
    const ADD_LISTENER: u32 = 0x00c9_3920;
    const REMOVE_LISTENER: u32 = 0x00c9_18e0;
    type Log = crate::Observations<(u32, Vec<u32>)>;
    fn record(e: &mut Engine, log: &Log, address: u32) {
        let seen = Rc::clone(log);
        e.register_double(address, move |_, a| {
            seen.borrow_mut().push((address, a.to_vec()));
            Ret::default()
        });
    }
    #[test]
    fn and_pass_the_adjusted_listener() {
        Diff::new(entry!(
            0x00d6_a220,
            utility_ops::support_96_and_pass_the_adjusted_listener::and_pass_the_adjusted_listener(
                Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00c9_3920])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Log = Rc::default();
            record(e, &log, ADD_LISTENER);
            record(e, &log, REMOVE_LISTENER);
            args![0x2020u32, 0x5000u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn and_pass_the_adjusted_listener_ov2() {
        Diff::new(entry!(0x00d6_a250, utility_ops::support_96_and_pass_the_adjusted_listener::and_pass_the_adjusted_listener_ov2(Ptr, Ptr))).goes_by_address(&[0x00c9_18e0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let log: Log = Rc::default();
        record(e, &log, ADD_LISTENER);
        record(e, &log, REMOVE_LISTENER);
        e.call(0x00d6_a220, &args![0x2020u32, 0x5000u32]);
        e.call(0x00d6_a220, &args![0x20u32, 0x5000u32]);
args![0x2020u32, 0x5000u32].to_vec()
}).run().assert_same();
    }
}

mod hkgpconvexhull {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::utility_ops::layouts::HkgpConvexHull;
    use engine_typed::havok::{utility_ops, HAVOK};
    fn hull_with_impl(e: &mut Engine) -> (u32, u32) {
        let implementation = e.mem.alloc(0x1c0);
        let hull = e.mem.alloc(0x14);
        e.mem.set_u32(hull + 8, implementation);
        (hull, implementation)
    }
    #[test]
    fn and_answer_block_addresses() {
        Diff::new(entry!(
            0x00d7_5560,
            utility_ops::hkgpconvexhull::and_answer_block_addresses(Ptr<HkgpConvexHull>) -> u32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (hull, imp) = hull_with_impl(e);
            e.mem.set_u8(imp + 0x1b4, 1);
            args![hull].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn and_answer_block_addresses_ov2() {
        Diff::new(entry!(
            0x00d7_5600,
            utility_ops::hkgpconvexhull::and_answer_block_addresses_ov2(Ptr<HkgpConvexHull>) -> u32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (hull, imp) = hull_with_impl(e);
            e.mem.set_u8(imp + 0x1b4, 1);

            args![hull].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_97_the_first_cast_records_the_query_and_hands_the_box {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{utility_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const BOX_SCALE: u32 = 0x010e_c7f0;
    const CAST_FIRST: u32 = 0x00df_2750;
    const CAST_SECOND: u32 = 0x00d1_c2b0;
    const PADDING: u32 = 0x0101_6248;
    fn cast_fixture(e: &mut Engine) -> (u32, u32, u32, u32, u32) {
        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(PADDING, 0.25f32);
        put(e, BOX_SCALE, [2.0, 3.0, 4.0, 5.0]);

        e.put_vtable(0x0900_0000, &[0; 8]);
        e.mem.set_u32(0x0900_0000 + 0x1c, BOUNDS_SLOT);
        e.register(BOUNDS_SLOT, |e, a| {
            store_vec(e, a[3], [-1.0, -2.0, -3.0, 0.0]);
            store_vec(e, a[3] + 0x10, [1.0, 2.0, 3.0, 0.0]);
            Ret::default()
        });
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object, 0x0900_0000);
        e.mem.set_u32(object + 0xc, 0x7e7e);
        let transform = e.mem.alloc(0x40);
        put(e, transform + 0x30, [1.0, 2.0, 3.0, 0.0]);
        let node = e.mem.alloc(0x20);
        e.mem.set_u32(node, object);
        e.mem.set_u32(node + 8, transform);
        let ray = e.mem.alloc(0x20);
        put(e, ray, [4.0, 6.0, 3.0, 0.0]);
        e.mem.set_f32(ray + 0x10, 7.5);
        e.mem.set_f32(ray + 0x14, 0.5);
        let record = e.mem.alloc(0x50);
        for word in 0..0x14u32 {
            e.mem.set_u32(record + 4 * word, 0x100 + word);
        }
        put(e, record + 0x20, [11.0, 12.0, 13.0, 14.0]);
        put(e, record + 0x30, [21.0, 22.0, 23.0, 24.0]);
        put(e, record + 0x40, [31.0, 32.0, 33.0, 34.0]);
        let fraction = e.mem.alloc(8);
        e.mem.set_f32(fraction, 9.0);
        let this = e.mem.alloc(0xa0);
        (this, node, ray, record, fraction)
    }
    fn final_double(e: &mut Engine) -> Seen {
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        for address in [CAST_FIRST, CAST_SECOND] {
            let log = Rc::clone(&seen);
            e.register_double(address, move |e, a| {
                let boxes = [
                    load_vec(e, a[2]),
                    load_vec(e, a[2] + 0x10),
                    load_vec(e, a[2] + 0x20),
                ];
                log.borrow_mut().push((a.to_vec(), boxes));
                Ret {
                    eax: 0x5151,
                    ..Ret::default()
                }
            });
        }
        seen
    }
    const BOUNDS_SLOT: u32 = 0x0900_001c;
    type Seen = crate::Observations<(Vec<u32>, [Vec4; 3])>;
    fn put(e: &mut Engine, address: u32, vector: Vec4) {
        store_vec(e, address, vector);
    }
    pub(crate) fn load_vec(e: &Engine, address: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(address.wrapping_add(4 * lane as u32)))
    }
    pub(crate) type Vec4 = [f32; 4];
    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }
    fn ray_fixture(e: &mut Engine) -> (u32, u32, u32) {
        e.put_vtable(0x0900_0200, &[0; 10]);
        e.mem.set_u32(0x0900_0200 + 0x20, 0x0900_0220);
        e.mem.set_u32(0x0900_0200 + 0x24, 0x0900_0224);
        let shape = e.mem.alloc(0x20);
        e.mem.set_u32(shape, 0x0900_0200);
        let transform = e.mem.alloc(0x40);
        put(e, transform, [1.0, 0.0, 0.0, 0.0]);
        put(e, transform + 0x10, [0.0, 1.0, 0.0, 0.0]);
        put(e, transform + 0x20, [0.0, 0.0, 1.0, 0.0]);
        put(e, transform + 0x30, [1.0, 2.0, 3.0, 0.0]);
        let query = e.mem.alloc(0x20);
        e.mem.set_u32(query, shape);
        e.mem.set_u32(query + 8, transform);
        let ray = e.mem.alloc(0x40);
        put(e, ray, [5.0, 7.0, 9.0, 0.0]);
        put(e, ray + 0x10, [6.0, 8.0, 10.0, 0.0]);
        e.mem.set_u32(ray + 0x24, 0xabcd);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 8, ray);
        e.mem.set_u32(this + 0x10, 0x4321);
        (this, query, shape)
    }
    #[test]
    fn the_first_cast_records_the_query_and_hands_the_box() {
        Diff::new(entry!(0x00d9_84b0, utility_ops::support_97_the_first_cast_records_the_query_and_hands_the_box::the_first_cast_records_the_query_and_hands_the_box(Ptr, u32, u32, u32, u32, u32, u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (this, node, ray, record, fraction) = cast_fixture(e);
        let _seen = final_double(e);
args![this, 0x9000u32, node, ray, 0x33u32, record, fraction, 0x66u32, 0x77u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_float_getters_run_and_return_the_stored_fraction() {
        Diff::new(entry!(0x00d9_a220, utility_ops::support_97_the_first_cast_records_the_query_and_hands_the_box::the_float_getters_run_and_return_the_stored_fraction(Ptr, u32) -> f32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (this, query, _) = ray_fixture(e);
        let hit_holder = e.mem.alloc(0x60);
        e.mem.set_u32(this + 0x14, hit_holder);
        e.register(0x0900_0220, |_, _| Ret::default());
        e.mem.set_f32(this + 0x1c, 0.125);
        let holder = e.mem.alloc(0x40);
        e.mem.set_u32(holder + 0x20, query);
args![this, holder].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_float_getters_run_and_return_the_stored_fraction_ov2() {
        Diff::new(entry!(0x00d9_a240, utility_ops::support_97_the_first_cast_records_the_query_and_hands_the_box::the_float_getters_run_and_return_the_stored_fraction_ov2(Ptr, u32) -> f32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (this, query, _) = ray_fixture(e);
        let hit_holder = e.mem.alloc(0x60);
        e.mem.set_u32(this + 0x14, hit_holder);
        e.register(0x0900_0220, |_, _| Ret::default());
        e.mem.set_f32(this + 0x1c, 0.125);
        let holder = e.mem.alloc(0x40);
        e.mem.set_u32(holder + 0x20, query);

        let base = e.mem.alloc(0x60);
        let second = base + 4;
        e.mem.set_u32(base + 8, e.mem.u32(this + 8));
        e.mem.set_u32(base + 0x10, 0x4321);
        e.mem.set_u32(base + 0x14, hit_holder);
        e.mem.set_f32(second + 0x18, 0.375);
        let other = e.mem.alloc(0x40);
        e.mem.set_u32(other + 0xc, query);
args![second, other].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_second_cast_shifts_the_fields_and_ends_in() {
        Diff::new(entry!(0x00d9_a2a0, utility_ops::support_97_the_first_cast_records_the_query_and_hands_the_box::the_second_cast_shifts_the_fields_and_ends_in(Ptr, u32, u32, u32, u32, u32, u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (this, node, ray, record, fraction) = cast_fixture(e);
        let _seen = final_double(e);
args![this, 0x9000u32, node, ray, 0x33u32, record, fraction, 0x66u32, 0x77u32].to_vec()
}).run().assert_same();
    }
}

mod support_98_hands_its_last_two_words_to {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{utility_ops, HAVOK};
    use std::rc::Rc;
    type Calls = crate::Observations<(u32, Vec<u32>)>;
    fn recording_double(e: &mut Engine, calls: &Calls, address: u32, eax: u32) {
        let seen = Rc::clone(calls);
        e.register_double(address, move |_, a| {
            seen.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }
    #[test]
    fn hands_its_last_two_words_to() {
        Diff::new(entry!(0x00da_6e10, utility_ops::support_98_hands_its_last_two_words_to::hands_its_last_two_words_to(u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let calls: Calls = Rc::default();
        recording_double(e, &calls, 0x00da_3510, 0x55);
args![1u32, 2u32, 3u32].to_vec()
}).run().assert_same();
    }
}

mod support_98_triangle_from_first_vertex {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{utility_ops, HAVOK};
    const FLOAT_HALF: u32 = 0x0101_6248;
    const FLOAT_THREE: u32 = 0x0101_7718;
    const FLOAT_ZERO: u32 = 0x0101_1d78;
    const ONES: u32 = 0x010e_c7f0;
    const SIGN_BITS: u32 = 0x010c_44d0;
    const OFFSETS: [u8; 4] = [0x10, 0x20, 0x30, 0x40];
    struct Rig {
        base: u32,
        record: u32,
        out: u32,
    }
    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    #[test]
    fn triangle_from_first_vertex() {
        Diff::new(entry!(0x00da_cf10, utility_ops::support_98_triangle_from_first_vertex::triangle_from_first_vertex(u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let points: [Vec4; 4] = [[1.0,1.0,0.0,0.5],[0.0,0.0,0.0,0.25],[4.0,0.0,0.0,0.75],[0.0,4.0,0.0,1.5]];
let extra: Vec4 = [0.0,0.0,2.0,0.0];
let order: [usize; 4] = [0, 1, 2, 3];

        let points: [Vec4; 4] = points;
let extra: Vec4 =  extra;
let order: [usize; 4] =  order;


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_u32(FLOAT_ZERO, 0);
        e.mem.set_u32(FLOAT_THREE, 3.0f32.to_bits());
        e.mem.set_u32(FLOAT_HALF, 0.5f32.to_bits());
        for lane in 0..4 {
            e.mem.set_u32(SIGN_BITS + 4 * lane, 0x8000_0000);
            e.mem.set_u32(ONES + 4 * lane, 1.0f32.to_bits());
        }
        let base = e.mem.alloc(0x120);
        for (k, point) in points.iter().enumerate() {
            store_vec(e, base + u32::from(OFFSETS[order[k]]), *point);
        }
        store_vec(e, base + 0x100, extra);
        let record = e.mem.alloc(8);
        for (k, slot) in order.iter().enumerate() {
            e.mem.set_u8(record + 4 + k as u32, OFFSETS[*slot]);
        }
        let out = e.mem.alloc(0x30);
        for word in 0..12 {
            e.mem.set_u32(out + 4 * word, 0xdead);
        }
        let r = Rig{base,
            record,
            out,
        };
args![r.record, r.base, r.out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn triangle_from_fourth_vertex() {
        Diff::new(entry!(0x00da_d110, utility_ops::support_98_triangle_from_first_vertex::triangle_from_fourth_vertex(u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let points: [Vec4; 4] = [[1.0,1.0,3.0,0.5],[0.0,0.0,0.0,0.25],[4.0,0.0,0.0,0.75],[0.0,4.0,0.0,1.5]];
let extra: Vec4 = [0.0,0.0,2.0,0.0];
let order: [usize; 4] = [0, 1, 2, 3];

        let points: [Vec4; 4] = points;
let extra: Vec4 =  extra;
let order: [usize; 4] =  order;


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_u32(FLOAT_ZERO, 0);
        e.mem.set_u32(FLOAT_THREE, 3.0f32.to_bits());
        e.mem.set_u32(FLOAT_HALF, 0.5f32.to_bits());
        for lane in 0..4 {
            e.mem.set_u32(SIGN_BITS + 4 * lane, 0x8000_0000);
            e.mem.set_u32(ONES + 4 * lane, 1.0f32.to_bits());
        }
        let base = e.mem.alloc(0x120);
        for (k, point) in points.iter().enumerate() {
            store_vec(e, base + u32::from(OFFSETS[order[k]]), *point);
        }
        store_vec(e, base + 0x100, extra);
        let record = e.mem.alloc(8);
        for (k, slot) in order.iter().enumerate() {
            e.mem.set_u8(record + 4 + k as u32, OFFSETS[*slot]);
        }
        let out = e.mem.alloc(0x30);
        for word in 0..12 {
            e.mem.set_u32(out + 4 * word, 0xdead);
        }
        let r = Rig{base,
            record,
            out,
        };
args![r.record, r.base, r.out].to_vec()
}).run().assert_same();
    }
}

mod hkdataobjectdict {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::utility_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn install(e: &mut Engine, base: u32) -> Rc<RefCell<Vec<u32>>> {
        let log = Rc::new(RefCell::new(Vec::new()));
        let base_log = Rc::clone(&log);
        e.register_double(base, move |_, a| {
            base_log.borrow_mut().extend([1, a[0]]);
            Ret::default()
        });
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 8, FREE_SLOT_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let free_log = Rc::clone(&log);
        e.register_double(FREE_SLOT_DOUBLE, move |_, a| {
            free_log.borrow_mut().extend([2, a[1], a[2]]);
            Ret::default()
        });
        log
    }
    const FREE_SLOT_DOUBLE: u32 = 0x0900_0011;
    #[test]
    fn deleting_destructor() {
        Diff::new(
            entry!(0x00dc_9a20, utility_ops::hkdataobjectdict::deleting_destructor(Ptr, u8) -> Ptr),
        )
        .goes_by_address(&[0x00dc_96a0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let base: u32 = 0x00dc_96a0;
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _log = install(e, base);
            let this = e.mem.alloc(0x40);
            e.mem.set_u16(this + 4, 0x1234);
            args![this, 0xffff_fffeu32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn deleting_destructor_ov2() {
        Diff::new(entry!(0x00dc_a190, utility_ops::hkdataobjectdict::deleting_destructor_ov2(Ptr, u8) -> Ptr)).goes_by_address(&[0x00dc_a0f0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let base: u32 = 0x00dc_a0f0;


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let _log = install(e, base);
        let this = e.mem.alloc(0x40);
        e.mem.set_u16(this + 4, 0x1234);
args![this, 0xffff_fffeu32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn deleting_destructor_ov3() {
        Diff::new(entry!(0x00dc_bf90, utility_ops::hkdataobjectdict::deleting_destructor_ov3(Ptr, u8) -> Ptr)).goes_by_address(&[0x00dc_8080]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let base: u32 = 0x00dc_8080;


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let _log = install(e, base);
        let this = e.mem.alloc(0x40);
        e.mem.set_u16(this + 4, 0x1234);
args![this, 0xffff_fffeu32].to_vec()
}).run().assert_same();
    }
}

mod hkpsavecontactpointsutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{utility_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn install(e: &mut Engine, base: u32) -> Rc<RefCell<Vec<u32>>> {
        let log = Rc::new(RefCell::new(Vec::new()));
        let base_log = Rc::clone(&log);
        e.register_double(base, move |_, a| {
            base_log.borrow_mut().extend([1, a[0]]);
            Ret::default()
        });
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 8, FREE_SLOT_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let free_log = Rc::clone(&log);
        e.register_double(FREE_SLOT_DOUBLE, move |_, a| {
            free_log.borrow_mut().extend([2, a[1], a[2]]);
            Ret::default()
        });
        log
    }
    const FREE_SLOT_DOUBLE: u32 = 0x0900_0011;

    #[test]
    fn record_constructor_sets_the_vtable_and_empty_arrays() {
        Diff::new(entry!(0x00dc_e930, utility_ops::hkpsavecontactpointsutil::record_constructor_sets_the_vtable_and_empty_arrays(Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let this = e.mem.alloc(0x140);
        for offset in 0..0x140 {
            e.mem.set_u8(this + offset, 0xff);
        }
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn deleting_destructor() {
        Diff::new(entry!(0x00dc_e9e0, utility_ops::hkpsavecontactpointsutil::deleting_destructor(Ptr, u8) -> Ptr)).goes_by_address(&[0x00e0_5d10]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let base: u32 = 0x00e0_5d10;


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let _log = install(e, base);
        let this = e.mem.alloc(0x40);
        e.mem.set_u16(this + 4, 0x1234);
args![this, 0xffff_fffeu32].to_vec()
}).run().assert_same();
    }
}

mod support_99_hk_server_debug_display_handler_update_geometry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::utility_ops;
    use std::cell::Cell;
    use std::rc::Rc;
    const ARCHIVE_IS_OK: u32 = 0x00d6_07e0;
    const ARCHIVE_WRITE_16U: u32 = 0x00d6_0920;
    const ARCHIVE_WRITE_32: u32 = 0x00d6_0940;
    const ARCHIVE_WRITE_32U: u32 = 0x00d6_0960;
    const ARCHIVE_WRITE_64U: u32 = 0x00d6_09a0;
    const ARCHIVE_WRITE_COMMAND: u32 = 0x00d6_05d0;
    const ARCHIVE_WRITE_FLOAT32: u32 = 0x00d6_09c0;
    const ARCHIVE_WRITE_RAW: u32 = 0x00d6_07b0;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const CONVERT_TRANSFORM: u32 = 0x00ce_5300;
    const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;
    const ELEMENT_SIZE: u32 = 0x00dd_a850;
    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const STRING_LENGTH: u32 = 0x00cb_10d0;
    const WRITE_ELEMENT: u32 = 0x00dd_a8c0;
    const WRITE_TRANSFORM: u32 = 0x00dd_a740;
    const WRITE_VECTOR: u32 = 0x00dd_a730;
    const ALLOCATE: u32 = 0x007b_0100;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Env {
        log: Log,

        this: u32,
        archive: u32,
        section: u32,
        ok: Rc<Cell<bool>>,
    }
    const FREE_ARRAY: u32 = 0x007b_0300;
    const FREE_BLOCK: u32 = 0x007b_0200;
    type Log = crate::Observations<(&'static str, Vec<u32>)>;

    fn vector(e: &mut Engine, words: [u32; 4]) -> u32 {
        let at = e.mem.alloc(16);
        for (i, w) in words.into_iter().enumerate() {
            e.mem.set_u32(at + 4 * i as u32, w);
        }
        at
    }
    fn c(name: &'static str, words: &[u32]) -> (&'static str, Vec<u32>) {
        (name, words.to_vec())
    }
    fn element_array(e: &mut Engine, elements: &[u32]) -> u32 {
        let data = e.mem.alloc(4 * elements.len().max(1) as u32);
        for (i, v) in elements.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *v);
        }
        let at = e.mem.alloc(16);
        e.mem.set_u32(at, data);
        e.mem.set_u32(at + 4, elements.len() as u32);
        e.mem.set_u32(at + 8, elements.len() as u32);
        at
    }
    fn text(e: &mut Engine, s: &[u8]) -> u32 {
        let at = e.mem.alloc(s.len() as u32 + 8);
        e.mem.set_cstr(at, s);
        at
    }
    #[test]
    fn hk_server_debug_display_handler_update_geometry() {
        Diff::new(entry!(0x00dd_98c0, utility_ops::support_99_hk_server_debug_display_handler_update_geometry::hk_server_debug_display_handler_update_geometry(u32, u32, u32, u32) -> u32)).goes_by_address(&[0x00d6_07e0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        let log: Log = Rc::default();
        let object = e.mem.alloc(0x20);
        let archive = e.mem.alloc(0x10);
        let section = e.mem.alloc(0x10);
        e.mem.set_u32(object + 0xc, archive);
        e.mem.set_u32(object + 0x10, section);
        let ok = Rc::new(Cell::new(true));
        for (name, slot) in [
            ("enter", ENTER_CRITICAL_SECTION),
            ("leave", LEAVE_CRITICAL_SECTION),
            ("delete", DELETE_CRITICAL_SECTION),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(slot, move |_, a| {
                seen.borrow_mut().push((name, a.to_vec()));
                Ret::default()
            });
        }
        for (name, function) in [
            ("write16u", ARCHIVE_WRITE_16U),
            ("write32", ARCHIVE_WRITE_32),
            ("write32u", ARCHIVE_WRITE_32U),
            ("write64u", ARCHIVE_WRITE_64U),
            ("writeFloat32", ARCHIVE_WRITE_FLOAT32),
            ("writeRaw", ARCHIVE_WRITE_RAW),
            ("command", ARCHIVE_WRITE_COMMAND),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(function, move |_, a| {
                assert_eq!(a[0], archive);
                seen.borrow_mut().push((name, a[1..].to_vec()));
                Ret::default()
            });
        }
        let seen = Rc::clone(&log);
        let answer = Rc::clone(&ok);
        e.register_double(ARCHIVE_IS_OK, move |e, a| {
            assert_eq!(a[0], archive);
            seen.borrow_mut().push(("isOk", vec![]));
            e.mem.set_u8(a[1], u8::from(answer.get()));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });

        let seen = Rc::clone(&log);
        e.register_double(WRITE_VECTOR, move |e, a| {
            let words = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            seen.borrow_mut().push(("vector", words));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_TRANSFORM, move |e, a| {
            let first = e.mem.u32(a[1]);
            seen.borrow_mut().push(("transform", vec![first]));
            Ret::default()
        });
        e.register_double(STRING_LENGTH, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });

        e.register_double(ELEMENT_SIZE, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_ELEMENT, move |_, a| {
            seen.borrow_mut().push(("element", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONVERT_TRANSFORM, move |e, a| {

            let first = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], first);
            seen.borrow_mut().push(("convert", vec![first]));
            Ret::default()
        });

        e.put_vtable(0x007b_1000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_ARRAY]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x007b_1000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_BLOCK, move |_, a| {
            seen.borrow_mut().push(("free", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            seen.borrow_mut().push(("free array", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            seen.borrow_mut().push(("more", a[2..].to_vec()));
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(data + byte, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let env = Env{log,
            this: object + 8,
            archive,
            section,
            ok,
        };
        let _section = env.section;
        e.call(0x00dd_9830, &args![env.this, 5, 6, 7]).u32();

        env.log.borrow_mut().clear();
        let transform = e.mem.alloc(8);
        e.mem.set_u32(transform, 0x7777);
args![env.this, transform, 8, 9].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_server_debug_display_handler_remove_geometry() {
        Diff::new(entry!(0x00dd_9950, utility_ops::support_99_hk_server_debug_display_handler_update_geometry::hk_server_debug_display_handler_remove_geometry(u32, u32, u32, u32) -> u32)).goes_by_address(&[0x00d6_07e0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        let log: Log = Rc::default();
        let object = e.mem.alloc(0x20);
        let archive = e.mem.alloc(0x10);
        let section = e.mem.alloc(0x10);
        e.mem.set_u32(object + 0xc, archive);
        e.mem.set_u32(object + 0x10, section);
        let ok = Rc::new(Cell::new(true));
        for (name, slot) in [
            ("enter", ENTER_CRITICAL_SECTION),
            ("leave", LEAVE_CRITICAL_SECTION),
            ("delete", DELETE_CRITICAL_SECTION),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(slot, move |_, a| {
                seen.borrow_mut().push((name, a.to_vec()));
                Ret::default()
            });
        }
        for (name, function) in [
            ("write16u", ARCHIVE_WRITE_16U),
            ("write32", ARCHIVE_WRITE_32),
            ("write32u", ARCHIVE_WRITE_32U),
            ("write64u", ARCHIVE_WRITE_64U),
            ("writeFloat32", ARCHIVE_WRITE_FLOAT32),
            ("writeRaw", ARCHIVE_WRITE_RAW),
            ("command", ARCHIVE_WRITE_COMMAND),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(function, move |_, a| {
                assert_eq!(a[0], archive);
                seen.borrow_mut().push((name, a[1..].to_vec()));
                Ret::default()
            });
        }
        let seen = Rc::clone(&log);
        let answer = Rc::clone(&ok);
        e.register_double(ARCHIVE_IS_OK, move |e, a| {
            assert_eq!(a[0], archive);
            seen.borrow_mut().push(("isOk", vec![]));
            e.mem.set_u8(a[1], u8::from(answer.get()));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });

        let seen = Rc::clone(&log);
        e.register_double(WRITE_VECTOR, move |e, a| {
            let words = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            seen.borrow_mut().push(("vector", words));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_TRANSFORM, move |e, a| {
            let first = e.mem.u32(a[1]);
            seen.borrow_mut().push(("transform", vec![first]));
            Ret::default()
        });
        e.register_double(STRING_LENGTH, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });

        e.register_double(ELEMENT_SIZE, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_ELEMENT, move |_, a| {
            seen.borrow_mut().push(("element", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONVERT_TRANSFORM, move |e, a| {

            let first = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], first);
            seen.borrow_mut().push(("convert", vec![first]));
            Ret::default()
        });

        e.put_vtable(0x007b_1000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_ARRAY]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x007b_1000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_BLOCK, move |_, a| {
            seen.borrow_mut().push(("free", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            seen.borrow_mut().push(("free array", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            seen.borrow_mut().push(("more", a[2..].to_vec()));
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(data + byte, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let env = Env{log,
            this: object + 8,
            archive,
            section,
            ok,
        };
        let _section = env.section;
        e.call(0x00dd_9830, &args![env.this, 5, 6, 7]).u32();

        env.log.borrow_mut().clear();
        let transform = e.mem.alloc(8);
        e.mem.set_u32(transform, 0x7777);
        e.call(0x00dd_98c0, &args![env.this, transform, 8, 9]).u32();

        env.log.borrow_mut().clear();
args![env.this, 10, 11, 12].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_server_debug_display_handler_display_line() {
        Diff::new(entry!(0x00dd_9b40, utility_ops::support_99_hk_server_debug_display_handler_update_geometry::hk_server_debug_display_handler_display_line(u32, u32, u32, u32, u32, u32) -> u32)).goes_by_address(&[0x00d6_07e0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        let log: Log = Rc::default();
        let object = e.mem.alloc(0x20);
        let archive = e.mem.alloc(0x10);
        let section = e.mem.alloc(0x10);
        e.mem.set_u32(object + 0xc, archive);
        e.mem.set_u32(object + 0x10, section);
        let ok = Rc::new(Cell::new(true));
        for (name, slot) in [
            ("enter", ENTER_CRITICAL_SECTION),
            ("leave", LEAVE_CRITICAL_SECTION),
            ("delete", DELETE_CRITICAL_SECTION),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(slot, move |_, a| {
                seen.borrow_mut().push((name, a.to_vec()));
                Ret::default()
            });
        }
        for (name, function) in [
            ("write16u", ARCHIVE_WRITE_16U),
            ("write32", ARCHIVE_WRITE_32),
            ("write32u", ARCHIVE_WRITE_32U),
            ("write64u", ARCHIVE_WRITE_64U),
            ("writeFloat32", ARCHIVE_WRITE_FLOAT32),
            ("writeRaw", ARCHIVE_WRITE_RAW),
            ("command", ARCHIVE_WRITE_COMMAND),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(function, move |_, a| {
                assert_eq!(a[0], archive);
                seen.borrow_mut().push((name, a[1..].to_vec()));
                Ret::default()
            });
        }
        let seen = Rc::clone(&log);
        let answer = Rc::clone(&ok);
        e.register_double(ARCHIVE_IS_OK, move |e, a| {
            assert_eq!(a[0], archive);
            seen.borrow_mut().push(("isOk", vec![]));
            e.mem.set_u8(a[1], u8::from(answer.get()));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });

        let seen = Rc::clone(&log);
        e.register_double(WRITE_VECTOR, move |e, a| {
            let words = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            seen.borrow_mut().push(("vector", words));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_TRANSFORM, move |e, a| {
            let first = e.mem.u32(a[1]);
            seen.borrow_mut().push(("transform", vec![first]));
            Ret::default()
        });
        e.register_double(STRING_LENGTH, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });

        e.register_double(ELEMENT_SIZE, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_ELEMENT, move |_, a| {
            seen.borrow_mut().push(("element", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONVERT_TRANSFORM, move |e, a| {

            let first = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], first);
            seen.borrow_mut().push(("convert", vec![first]));
            Ret::default()
        });

        e.put_vtable(0x007b_1000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_ARRAY]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x007b_1000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_BLOCK, move |_, a| {
            seen.borrow_mut().push(("free", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            seen.borrow_mut().push(("free array", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            seen.borrow_mut().push(("more", a[2..].to_vec()));
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(data + byte, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let env = Env{log,
            this: object + 8,
            archive,
            section,
            ok,
        };
        let _section = env.section;
        let (p, q) = (
            vector(e, [1, 2, 3, 4]),
            vector(e, [5, 6, 7, 8]),
        );
        e.call(0x00dd_9ab0, &args![env.this,
            p,
            0x10,
            0xffff_fffbu32,
            3,]).u32();

        env.log.borrow_mut().clear();
args![env.this, p, q, 0x20, 4, 5].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_server_debug_display_handler_send_mem_stats_dump() {
        Diff::new(entry!(0x00dd_9be0, utility_ops::support_99_hk_server_debug_display_handler_update_geometry::hk_server_debug_display_handler_send_mem_stats_dump(u32, u32, u32) -> u32)).goes_by_address(&[0x00d6_07e0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        let log: Log = Rc::default();
        let object = e.mem.alloc(0x20);
        let archive = e.mem.alloc(0x10);
        let section = e.mem.alloc(0x10);
        e.mem.set_u32(object + 0xc, archive);
        e.mem.set_u32(object + 0x10, section);
        let ok = Rc::new(Cell::new(true));
        for (name, slot) in [
            ("enter", ENTER_CRITICAL_SECTION),
            ("leave", LEAVE_CRITICAL_SECTION),
            ("delete", DELETE_CRITICAL_SECTION),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(slot, move |_, a| {
                seen.borrow_mut().push((name, a.to_vec()));
                Ret::default()
            });
        }
        for (name, function) in [
            ("write16u", ARCHIVE_WRITE_16U),
            ("write32", ARCHIVE_WRITE_32),
            ("write32u", ARCHIVE_WRITE_32U),
            ("write64u", ARCHIVE_WRITE_64U),
            ("writeFloat32", ARCHIVE_WRITE_FLOAT32),
            ("writeRaw", ARCHIVE_WRITE_RAW),
            ("command", ARCHIVE_WRITE_COMMAND),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(function, move |_, a| {
                assert_eq!(a[0], archive);
                seen.borrow_mut().push((name, a[1..].to_vec()));
                Ret::default()
            });
        }
        let seen = Rc::clone(&log);
        let answer = Rc::clone(&ok);
        e.register_double(ARCHIVE_IS_OK, move |e, a| {
            assert_eq!(a[0], archive);
            seen.borrow_mut().push(("isOk", vec![]));
            e.mem.set_u8(a[1], u8::from(answer.get()));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });

        let seen = Rc::clone(&log);
        e.register_double(WRITE_VECTOR, move |e, a| {
            let words = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            seen.borrow_mut().push(("vector", words));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_TRANSFORM, move |e, a| {
            let first = e.mem.u32(a[1]);
            seen.borrow_mut().push(("transform", vec![first]));
            Ret::default()
        });
        e.register_double(STRING_LENGTH, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });

        e.register_double(ELEMENT_SIZE, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_ELEMENT, move |_, a| {
            seen.borrow_mut().push(("element", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONVERT_TRANSFORM, move |e, a| {

            let first = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], first);
            seen.borrow_mut().push(("convert", vec![first]));
            Ret::default()
        });

        e.put_vtable(0x007b_1000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_ARRAY]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x007b_1000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_BLOCK, move |_, a| {
            seen.borrow_mut().push(("free", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            seen.borrow_mut().push(("free array", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            seen.borrow_mut().push(("more", a[2..].to_vec()));
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(data + byte, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let env = Env{log,
            this: object + 8,
            archive,
            section,
            ok,
        };
        let _section = env.section;
        let (p, q) = (
            vector(e, [1, 2, 3, 4]),
            vector(e, [5, 6, 7, 8]),
        );
        e.call(0x00dd_9ab0, &args![env.this,
            p,
            0x10,
            0xffff_fffbu32,
            3,]).u32();

        env.log.borrow_mut().clear();
        e.call(0x00dd_9b40, &args![env.this, p, q, 0x20, 4, 5]).u32();

        env.log.borrow_mut().clear();
args![env.this, 0x9000, 7].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_server_debug_display_handler_display_geometry_ov2() {
        Diff::new(entry!(0x00dd_9e90, utility_ops::support_99_hk_server_debug_display_handler_update_geometry::hk_server_debug_display_handler_display_geometry_ov2(u32, u32, u32, u32, u32, u32) -> u32)).goes_by_address(&[0x00dd_9d70,0x00dd_9da0,0x00d6_07e0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        let log: Log = Rc::default();
        let object = e.mem.alloc(0x20);
        let archive = e.mem.alloc(0x10);
        let section = e.mem.alloc(0x10);
        e.mem.set_u32(object + 0xc, archive);
        e.mem.set_u32(object + 0x10, section);
        let ok = Rc::new(Cell::new(true));
        for (name, slot) in [
            ("enter", ENTER_CRITICAL_SECTION),
            ("leave", LEAVE_CRITICAL_SECTION),
            ("delete", DELETE_CRITICAL_SECTION),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(slot, move |_, a| {
                seen.borrow_mut().push((name, a.to_vec()));
                Ret::default()
            });
        }
        for (name, function) in [
            ("write16u", ARCHIVE_WRITE_16U),
            ("write32", ARCHIVE_WRITE_32),
            ("write32u", ARCHIVE_WRITE_32U),
            ("write64u", ARCHIVE_WRITE_64U),
            ("writeFloat32", ARCHIVE_WRITE_FLOAT32),
            ("writeRaw", ARCHIVE_WRITE_RAW),
            ("command", ARCHIVE_WRITE_COMMAND),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(function, move |_, a| {
                assert_eq!(a[0], archive);
                seen.borrow_mut().push((name, a[1..].to_vec()));
                Ret::default()
            });
        }
        let seen = Rc::clone(&log);
        let answer = Rc::clone(&ok);
        e.register_double(ARCHIVE_IS_OK, move |e, a| {
            assert_eq!(a[0], archive);
            seen.borrow_mut().push(("isOk", vec![]));
            e.mem.set_u8(a[1], u8::from(answer.get()));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });

        let seen = Rc::clone(&log);
        e.register_double(WRITE_VECTOR, move |e, a| {
            let words = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            seen.borrow_mut().push(("vector", words));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_TRANSFORM, move |e, a| {
            let first = e.mem.u32(a[1]);
            seen.borrow_mut().push(("transform", vec![first]));
            Ret::default()
        });
        e.register_double(STRING_LENGTH, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });

        e.register_double(ELEMENT_SIZE, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_ELEMENT, move |_, a| {
            seen.borrow_mut().push(("element", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONVERT_TRANSFORM, move |e, a| {

            let first = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], first);
            seen.borrow_mut().push(("convert", vec![first]));
            Ret::default()
        });

        e.put_vtable(0x007b_1000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_ARRAY]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x007b_1000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_BLOCK, move |_, a| {
            seen.borrow_mut().push(("free", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            seen.borrow_mut().push(("free array", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            seen.borrow_mut().push(("more", a[2..].to_vec()));
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(data + byte, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let env = Env{log,
            this: object + 8,
            archive,
            section,
            ok,
        };
        let section = env.section;
        let array = element_array(e, &[10, 20]);
        let transform = e.mem.alloc(8);
        e.mem.set_u32(transform, 0x7777);

        let nested = vec![
            c("enter", &[section]),
            c("write32", &[2]),
            c("element", &[10]),
            c("element", &[20]),
            c("leave", &[section]),
        ];
        e.call(0x00dd_9df0, &args![env.this, array, transform, 5, 6, 0,]).u32();
        let mut expected = vec![
            c("enter", &[section]),
            c("write32", &[34 + 0x29]),
            c("command", &[1]),
        ];
        expected.extend(nested.clone());
        expected.extend([
            c("transform", &[0x7777]),
            c("write64u", &[5, 0]),
            c("write32", &[6]),
            c("isOk", &[]),
            c("leave", &[section]),
        ]);

        env.log.borrow_mut().clear();
args![env.this,
            array,
            transform,
            0x40,
            0xffff_ffffu32,
            7].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_server_debug_display_handler_display_geometry() {
        Diff::new(entry!(0x00dd_9f40, utility_ops::support_99_hk_server_debug_display_handler_update_geometry::hk_server_debug_display_handler_display_geometry(u32, u32, u32, u32, u32) -> u32)).goes_by_address(&[0x00dd_9d70,0x00dd_9da0,0x00d6_07e0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        let log: Log = Rc::default();
        let object = e.mem.alloc(0x20);
        let archive = e.mem.alloc(0x10);
        let section = e.mem.alloc(0x10);
        e.mem.set_u32(object + 0xc, archive);
        e.mem.set_u32(object + 0x10, section);
        let ok = Rc::new(Cell::new(true));
        for (name, slot) in [
            ("enter", ENTER_CRITICAL_SECTION),
            ("leave", LEAVE_CRITICAL_SECTION),
            ("delete", DELETE_CRITICAL_SECTION),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(slot, move |_, a| {
                seen.borrow_mut().push((name, a.to_vec()));
                Ret::default()
            });
        }
        for (name, function) in [
            ("write16u", ARCHIVE_WRITE_16U),
            ("write32", ARCHIVE_WRITE_32),
            ("write32u", ARCHIVE_WRITE_32U),
            ("write64u", ARCHIVE_WRITE_64U),
            ("writeFloat32", ARCHIVE_WRITE_FLOAT32),
            ("writeRaw", ARCHIVE_WRITE_RAW),
            ("command", ARCHIVE_WRITE_COMMAND),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(function, move |_, a| {
                assert_eq!(a[0], archive);
                seen.borrow_mut().push((name, a[1..].to_vec()));
                Ret::default()
            });
        }
        let seen = Rc::clone(&log);
        let answer = Rc::clone(&ok);
        e.register_double(ARCHIVE_IS_OK, move |e, a| {
            assert_eq!(a[0], archive);
            seen.borrow_mut().push(("isOk", vec![]));
            e.mem.set_u8(a[1], u8::from(answer.get()));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });

        let seen = Rc::clone(&log);
        e.register_double(WRITE_VECTOR, move |e, a| {
            let words = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            seen.borrow_mut().push(("vector", words));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_TRANSFORM, move |e, a| {
            let first = e.mem.u32(a[1]);
            seen.borrow_mut().push(("transform", vec![first]));
            Ret::default()
        });
        e.register_double(STRING_LENGTH, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });

        e.register_double(ELEMENT_SIZE, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_ELEMENT, move |_, a| {
            seen.borrow_mut().push(("element", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONVERT_TRANSFORM, move |e, a| {

            let first = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], first);
            seen.borrow_mut().push(("convert", vec![first]));
            Ret::default()
        });

        e.put_vtable(0x007b_1000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_ARRAY]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x007b_1000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_BLOCK, move |_, a| {
            seen.borrow_mut().push(("free", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            seen.borrow_mut().push(("free array", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            seen.borrow_mut().push(("more", a[2..].to_vec()));
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(data + byte, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let env = Env{log,
            this: object + 8,
            archive,
            section,
            ok,
        };
        let section = env.section;
        let array = element_array(e, &[10, 20]);
        let transform = e.mem.alloc(8);
        e.mem.set_u32(transform, 0x7777);

        let nested = vec![
            c("enter", &[section]),
            c("write32", &[2]),
            c("element", &[10]),
            c("element", &[20]),
            c("leave", &[section]),
        ];
        e.call(0x00dd_9df0, &args![env.this, array, transform, 5, 6, 0,]).u32();
        let mut expected = vec![
            c("enter", &[section]),
            c("write32", &[34 + 0x29]),
            c("command", &[1]),
        ];
        expected.extend(nested.clone());
        expected.extend([
            c("transform", &[0x7777]),
            c("write64u", &[5, 0]),
            c("write32", &[6]),
            c("isOk", &[]),
            c("leave", &[section]),
        ]);

        env.log.borrow_mut().clear();
        e.call(0x00dd_9e90, &args![env.this,
            array,
            transform,
            0x40,
            0xffff_ffffu32,
            7,]).u32();
        let mut expected = vec![
            c("enter", &[section]),
            c("write32", &[34 + 0x2d]),
            c("command", &[5]),
        ];
        expected.extend(nested.clone());
        expected.extend([
            c("transform", &[0x7777]),
            c("write32u", &[0x40]),
            c("write64u", &[0xffff_ffff, 0xffff_ffff]),
            c("write32", &[7]),
            c("isOk", &[]),
            c("leave", &[section]),
        ]);

        env.log.borrow_mut().clear();
args![env.this, array, 0x50, 8, 9].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_server_debug_display_handler_display_annotation() {
        Diff::new(entry!(0x00dd_a290, utility_ops::support_99_hk_server_debug_display_handler_update_geometry::hk_server_debug_display_handler_display_annotation(u32, u32, u32, u32) -> u32)).goes_by_address(&[0x00cb_10d0,0x00d6_07e0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        let log: Log = Rc::default();
        let object = e.mem.alloc(0x20);
        let archive = e.mem.alloc(0x10);
        let section = e.mem.alloc(0x10);
        e.mem.set_u32(object + 0xc, archive);
        e.mem.set_u32(object + 0x10, section);
        let ok = Rc::new(Cell::new(true));
        for (name, slot) in [
            ("enter", ENTER_CRITICAL_SECTION),
            ("leave", LEAVE_CRITICAL_SECTION),
            ("delete", DELETE_CRITICAL_SECTION),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(slot, move |_, a| {
                seen.borrow_mut().push((name, a.to_vec()));
                Ret::default()
            });
        }
        for (name, function) in [
            ("write16u", ARCHIVE_WRITE_16U),
            ("write32", ARCHIVE_WRITE_32),
            ("write32u", ARCHIVE_WRITE_32U),
            ("write64u", ARCHIVE_WRITE_64U),
            ("writeFloat32", ARCHIVE_WRITE_FLOAT32),
            ("writeRaw", ARCHIVE_WRITE_RAW),
            ("command", ARCHIVE_WRITE_COMMAND),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(function, move |_, a| {
                assert_eq!(a[0], archive);
                seen.borrow_mut().push((name, a[1..].to_vec()));
                Ret::default()
            });
        }
        let seen = Rc::clone(&log);
        let answer = Rc::clone(&ok);
        e.register_double(ARCHIVE_IS_OK, move |e, a| {
            assert_eq!(a[0], archive);
            seen.borrow_mut().push(("isOk", vec![]));
            e.mem.set_u8(a[1], u8::from(answer.get()));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });

        let seen = Rc::clone(&log);
        e.register_double(WRITE_VECTOR, move |e, a| {
            let words = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            seen.borrow_mut().push(("vector", words));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_TRANSFORM, move |e, a| {
            let first = e.mem.u32(a[1]);
            seen.borrow_mut().push(("transform", vec![first]));
            Ret::default()
        });
        e.register_double(STRING_LENGTH, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });

        e.register_double(ELEMENT_SIZE, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_ELEMENT, move |_, a| {
            seen.borrow_mut().push(("element", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONVERT_TRANSFORM, move |e, a| {

            let first = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], first);
            seen.borrow_mut().push(("convert", vec![first]));
            Ret::default()
        });

        e.put_vtable(0x007b_1000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_ARRAY]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x007b_1000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_BLOCK, move |_, a| {
            seen.borrow_mut().push(("free", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            seen.borrow_mut().push(("free array", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            seen.borrow_mut().push(("more", a[2..].to_vec()));
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(data + byte, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let env = Env{log,
            this: object + 8,
            archive,
            section,
            ok,
        };
        let _section = env.section;
        let abc = text(e, b"abc");
        e.call(0x00dd_a0e0, &args![env.this, abc, 1, 2, 3]).u32();

        let (length, _written) = [(70000u32, 0xffffu32), (0xfffe, 0xfffe), (0xffff, 0xffff)][0];
            env.log.borrow_mut().clear();
            e.register_double(STRING_LENGTH, move |_, _| Ret {
                eax: length,
                ..Ret::default()
            });
args![env.this, abc, 4, 5].to_vec()
}).run().assert_same();
    }
}

mod hkinspectprocess {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::utility_ops;

    #[test]
    fn with_the_flag_runs_with_three_words() {
        Diff::new(entry!(0x00dd_b5d0, utility_ops::hkinspectprocess::with_the_flag_runs_with_three_words(u32, u32, u8, u32, Ptr) -> u32)).goes_by_address(&[0x00dd_b310]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.register(0x00dd_b310, |_, _| Ret {
            eax: 0x31,
            ..Ret::default()
        });

args![1u32, 2u32, 0x101u32, 4u32, 0x5000u32].to_vec()
}).run().assert_same();
    }
}

mod hkpconvexradiusbuilder {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::utility_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const BUILDER_TOLERANCE: u32 = 0x08;
    const HALF: u32 = 0x0101_6248;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MINUS_ONE: u32 = 0x0101_2054;
    const MINUS_THOUSAND: u32 = 0x0101_b31c;
    const MINUS_ZERO: u32 = 0x010c_4990;
    const ONE: u32 = 0x0101_2068;
    const RADIUS_MARGIN: u32 = 0x0102_3b88;
    const SIGN_MASK: u32 = 0x010c_44d0;
    const THREE: u32 = 0x0101_7718;
    const TRIANGLE_EPSILON: u32 = 0x0101_7d00;
    const ZERO: u32 = 0x0101_1d78;
    const ALLOCATOR: u32 = 0x0900_0000;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct World {
        log: Log,
        allocator: u32,
        builder: u32,
        out: u32,
    }
    fn double(
        e: &mut Engine,
        log: &Log,
        address: u32,
        body: impl Fn(&mut Engine, &[u32]) -> u32 + 'static,
    ) {
        let log = Rc::clone(log);
        e.register_double(address, move |e, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: body(e, a),
                ..Ret::default()
            }
        });
    }
    pub(crate) fn log_double(e: &mut Engine, log: &Log, address: u32, eax: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }
    pub(crate) fn logging_object(e: &mut Engine, log: &Log, base: u32) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for slot in (0..0x40).step_by(4) {
            log_double(e, log, base + slot, 0);
            e.mem.set_u32(vtable + slot, base + slot);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    const ARRAY_GROW: u32 = 0x00c9_0940;
    const DISPLAY_CONVEX_CONSTRUCTOR: u32 = 0x00de_1d20;
    #[test]
    fn forgetting_the_display_convex() {
        Diff::new(entry!(
            0x00de_3090,
            utility_ops::hkpconvexradiusbuilder::forgetting_the_display_convex(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            e.set_global(ZERO, 0.0f32);
            e.set_global(THREE, 3.0f32);
            e.set_global(HALF, 0.5f32);
            e.set_global(MINUS_ZERO, -0.0f32);
            e.set_global(ONE, 1.0f32);
            e.set_global(MINUS_ONE, -1.0f32);
            e.set_global(MINUS_THOUSAND, -1000.0f32);
            e.set_global(TRIANGLE_EPSILON, 0.001f32);
            e.set_global(RADIUS_MARGIN, 0.005f64);
            for lane in 0..4 {
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }
            let allocator = logging_object(e, &log, ALLOCATOR);
            double(e, &log, ALLOCATOR + 4, |e, a| e.mem.alloc(a[1]));
            double(e, &log, ALLOCATOR + 0xc, |e, a| {
                let size = e.mem.u32(a[1]);
                e.mem.alloc(size)
            });
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            log_double(e, &log, MEMORY_ROUTER, router);
            double(e, &log, ARRAY_RESERVE, |e, a| {
                let (array, capacity, size) = (a[1], a[2], a[3]);
                let data = e.mem.alloc(capacity * size);
                let old = e.mem.u32(array);
                let used = e.mem.u32(array + 4) * size;
                for offset in 0..used {
                    let byte = e.mem.u8(old + offset);
                    e.mem.set_u8(data + offset, byte);
                }
                e.mem.set_u32(array, data);
                e.mem.set_u32(array + 8, capacity);
                0
            });
            let builder = e.mem.alloc(0x20);
            e.mem.set_f32(builder + BUILDER_TOLERANCE, 0.01);
            let out = e.mem.alloc(0xc);
            let room = e.mem.alloc(0x40);
            e.mem.set_u32(out, room);
            e.mem.set_u32(out + 8, 16);
            let world = World {
                log,
                allocator,
                builder,
                out,
            };
            let builder = world.builder;
            e.mem.set_u32(builder + 0xc, 0x77);
            args![builder].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn display_convex_is_made_once() {
        Diff::new(entry!(0x00de_4340, utility_ops::hkpconvexradiusbuilder::display_convex_is_made_once(Ptr, Ptr) -> u32)).goes_by_address(&[0x00c8_5750,0x00de_1d20,0x00c9_0940]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        e.set_global(ZERO, 0.0f32);
        e.set_global(THREE, 3.0f32);
        e.set_global(HALF, 0.5f32);
        e.set_global(MINUS_ZERO, -0.0f32);
        e.set_global(ONE, 1.0f32);
        e.set_global(MINUS_ONE, -1.0f32);
        e.set_global(MINUS_THOUSAND, -1000.0f32);
        e.set_global(TRIANGLE_EPSILON, 0.001f32);
        e.set_global(RADIUS_MARGIN, 0.005f64);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }
        let allocator = logging_object(e, &log, ALLOCATOR);
        double(e, &log, ALLOCATOR + 4, |e, a| e.mem.alloc(a[1]));
        double(e, &log, ALLOCATOR + 0xc, |e, a| {
            let size = e.mem.u32(a[1]);
            e.mem.alloc(size)
        });
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        log_double(e, &log, MEMORY_ROUTER, router);
        double(e, &log, ARRAY_RESERVE, |e, a| {
            let (array, capacity, size) = (a[1], a[2], a[3]);
            let data = e.mem.alloc(capacity * size);
            let old = e.mem.u32(array);
            let used = e.mem.u32(array + 4) * size;
            for offset in 0..used {
                let byte = e.mem.u8(old + offset);
                e.mem.set_u8(data + offset, byte);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            0
        });
        let builder = e.mem.alloc(0x20);
        e.mem.set_f32(builder + BUILDER_TOLERANCE, 0.01);
        let out = e.mem.alloc(0xc);
        let room = e.mem.alloc(0x40);
        e.mem.set_u32(out, room);
        e.mem.set_u32(out + 8, 16);
        let w = World{log,
            allocator,
            builder,
            out,
        };
        double(e, &w.log, DISPLAY_CONVEX_CONSTRUCTOR, |_, _| 0xd15);
        double(e, &w.log, ARRAY_GROW, |e, a| {
            let data = e.mem.alloc(16);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 8, 4);
            0
        });
        let list = e.mem.alloc(12);
args![w.builder, list].to_vec()
}).run().assert_same();
    }
}

mod support_102_deleting_destructor {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::utility_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const FREE_SLOT_DOUBLE: u32 = 0x0900_0011;
    type Log = Rc<RefCell<Vec<Vec<u32>>>>;
    const ROUTER: u32 = 0x00c8_5750;
    #[test]
    fn deleting_destructor() {
        Diff::new(entry!(0x00df_71b0, utility_ops::support_102_deleting_destructor::deleting_destructor(Ptr, u8) -> Ptr)).goes_by_address(&[0x00df_71d0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 8, FREE_SLOT_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let free_log = Rc::clone(&log);
        e.register_double(FREE_SLOT_DOUBLE, move |_, a| {
            free_log.borrow_mut().push(a.to_vec());
            Ret::default()
        });
        let block = e.mem.alloc(0x90);
args![block + 0xc, 0xffff_fffeu32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn deleting_destructor_ov2() {
        Diff::new(entry!(0x00df_71d0, utility_ops::support_102_deleting_destructor::deleting_destructor_ov2(Ptr, u8) -> Ptr)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 8, FREE_SLOT_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let free_log = Rc::clone(&log);
        e.register_double(FREE_SLOT_DOUBLE, move |_, a| {
            free_log.borrow_mut().push(a.to_vec());
            Ret::default()
        });
        let block = e.mem.alloc(0x90);
args![block, 0u32].to_vec()
}).run().assert_same();
    }
}

mod hkpcpuworldraycastjob {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{utility_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const CAST_SLOT: u32 = 0x0900_1020;
    const COLLECT_SLOT: u32 = 0x0900_1024;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Cast {
        log: Log,
        this: u32,
        out: u32,
        hit: u32,
        list: u32,
        entries: u32,
        object: u32,
    }
    const FILTER_SLOT: u32 = 0x0900_1004;
    pub(crate) fn log_double(e: &mut Engine, log: &Log, address: u32, eax: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }
    pub(crate) fn object_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x80);
        for (slot, target) in slots {
            e.mem.set_u32(vtable + slot, *target);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }
    pub(crate) fn set_floats(e: &mut Engine, addr: u32, values: [f32; 4]) {
        for (lane, value) in values.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;
    #[test]
    fn wrapper_follows_the_signed_offset_and_returns_the_limit() {
        Diff::new(entry!(0x00df_8d60, utility_ops::hkpcpuworldraycastjob::wrapper_follows_the_signed_offset_and_returns_the_limit(Ptr, Ptr, u32) -> f32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let object_present: bool = true;
let verdict: u8 =  0;


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let answer = e.mem.alloc(4);
        e.mem.set_u8(answer, verdict);
        log_double(e, &log, FILTER_SLOT, answer);
        let filter_vtable = e.mem.alloc(0x10);
        e.mem.set_u32(filter_vtable + 4, FILTER_SLOT);
        let filter = e.mem.alloc(0x40);
        e.mem.set_u32(filter + 0x14, filter_vtable);
        let list = e.mem.alloc(0x50);
        e.mem.set_u32(list + 0x34, 2);
        let entries = e.mem.alloc(0x180);
        let matrix = e.mem.alloc(0x40);
        set_floats(e, matrix, [2.0, 0.0, 0.0, 0.0]);
        set_floats(e, matrix + 0x10, [0.0, 3.0, 0.0, 0.0]);
        set_floats(e, matrix + 0x20, [0.0, 0.0, 4.0, 0.0]);
        set_floats(e, matrix + 0x30, [1.0, 1.0, 1.0, 0.0]);
        let ray = e.mem.alloc(0x20);
        set_floats(e, ray, [3.0, 5.0, 7.0, 0.0]);
        set_floats(e, ray + 0x10, [5.0, 9.0, 13.0, 0.0]);
        let object = object_with_slots(e, &[(0x20, CAST_SLOT), (0x24, COLLECT_SLOT)]);
        let hit = e.mem.alloc(0x10);
        e.mem.set_u32(hit, if object_present { object } else { 0 });
        e.mem.set_u32(hit + 8, matrix);
        let this = e.mem.alloc(0x80);
        e.mem.set_u32(this + 0x10, filter);
        e.mem.set_f32(this + 0x14, 1.0);
        e.mem.set_u32(this + 0x1c, list);
        e.mem.set_u32(this + 0x20, ray);
        e.mem.set_u32(this + 0x24, entries);
        e.mem.set_u32(this + 0x28, entries);
        let out = e.mem.alloc(4);
        e.mem.set_u8(out, 0xff);
        let c = Cast{log,
            this,
            out,
            hit,
            list,
            entries,
            object,
        };
        e.mem.set_f32(c.this + 0x14, 0.25);
        let entry = e.mem.alloc(0x30);
        let target = entry + 0x10;
        e.mem.set_u8(target + 5, 0xf0);
        let _hit = target.wrapping_sub(0x10);

        e.mem.set_u32(entry, c.object);
args![c.this, target, 0u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn wrapper_moves_this_back_four_and_returns_the_output_cell() {
        Diff::new(entry!(0x00df_8d90, utility_ops::hkpcpuworldraycastjob::wrapper_moves_this_back_four_and_returns_the_output_cell(Ptr, Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let object_present: bool = true;
let verdict: u8 =  0;


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let answer = e.mem.alloc(4);
        e.mem.set_u8(answer, verdict);
        log_double(e, &log, FILTER_SLOT, answer);
        let filter_vtable = e.mem.alloc(0x10);
        e.mem.set_u32(filter_vtable + 4, FILTER_SLOT);
        let filter = e.mem.alloc(0x40);
        e.mem.set_u32(filter + 0x14, filter_vtable);
        let list = e.mem.alloc(0x50);
        e.mem.set_u32(list + 0x34, 2);
        let entries = e.mem.alloc(0x180);
        let matrix = e.mem.alloc(0x40);
        set_floats(e, matrix, [2.0, 0.0, 0.0, 0.0]);
        set_floats(e, matrix + 0x10, [0.0, 3.0, 0.0, 0.0]);
        set_floats(e, matrix + 0x20, [0.0, 0.0, 4.0, 0.0]);
        set_floats(e, matrix + 0x30, [1.0, 1.0, 1.0, 0.0]);
        let ray = e.mem.alloc(0x20);
        set_floats(e, ray, [3.0, 5.0, 7.0, 0.0]);
        set_floats(e, ray + 0x10, [5.0, 9.0, 13.0, 0.0]);
        let object = object_with_slots(e, &[(0x20, CAST_SLOT), (0x24, COLLECT_SLOT)]);
        let hit = e.mem.alloc(0x10);
        e.mem.set_u32(hit, if object_present { object } else { 0 });
        e.mem.set_u32(hit + 8, matrix);
        let this = e.mem.alloc(0x80);
        e.mem.set_u32(this + 0x10, filter);
        e.mem.set_f32(this + 0x14, 1.0);
        e.mem.set_u32(this + 0x1c, list);
        e.mem.set_u32(this + 0x20, ray);
        e.mem.set_u32(this + 0x24, entries);
        e.mem.set_u32(this + 0x28, entries);
        let out = e.mem.alloc(4);
        e.mem.set_u8(out, 0xff);
        let c = Cast{log,
            this,
            out,
            hit,
            list,
            entries,
            object,
        };
args![c.this + 4, c.out, c.hit].to_vec()
}).run().assert_same();
    }

    #[test]
    fn wrapper_takes_the_entry_from_word_0x20() {
        Diff::new(entry!(0x00df_8db0, utility_ops::hkpcpuworldraycastjob::wrapper_takes_the_entry_from_word_0x20(Ptr, Ptr) -> f32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let object_present: bool = true;
let verdict: u8 =  0;


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let answer = e.mem.alloc(4);
        e.mem.set_u8(answer, verdict);
        log_double(e, &log, FILTER_SLOT, answer);
        let filter_vtable = e.mem.alloc(0x10);
        e.mem.set_u32(filter_vtable + 4, FILTER_SLOT);
        let filter = e.mem.alloc(0x40);
        e.mem.set_u32(filter + 0x14, filter_vtable);
        let list = e.mem.alloc(0x50);
        e.mem.set_u32(list + 0x34, 2);
        let entries = e.mem.alloc(0x180);
        let matrix = e.mem.alloc(0x40);
        set_floats(e, matrix, [2.0, 0.0, 0.0, 0.0]);
        set_floats(e, matrix + 0x10, [0.0, 3.0, 0.0, 0.0]);
        set_floats(e, matrix + 0x20, [0.0, 0.0, 4.0, 0.0]);
        set_floats(e, matrix + 0x30, [1.0, 1.0, 1.0, 0.0]);
        let ray = e.mem.alloc(0x20);
        set_floats(e, ray, [3.0, 5.0, 7.0, 0.0]);
        set_floats(e, ray + 0x10, [5.0, 9.0, 13.0, 0.0]);
        let object = object_with_slots(e, &[(0x20, CAST_SLOT), (0x24, COLLECT_SLOT)]);
        let hit = e.mem.alloc(0x10);
        e.mem.set_u32(hit, if object_present { object } else { 0 });
        e.mem.set_u32(hit + 8, matrix);
        let this = e.mem.alloc(0x80);
        e.mem.set_u32(this + 0x10, filter);
        e.mem.set_f32(this + 0x14, 1.0);
        e.mem.set_u32(this + 0x1c, list);
        e.mem.set_u32(this + 0x20, ray);
        e.mem.set_u32(this + 0x24, entries);
        e.mem.set_u32(this + 0x28, entries);
        let out = e.mem.alloc(4);
        e.mem.set_u8(out, 0xff);
        let c = Cast{log,
            this,
            out,
            hit,
            list,
            entries,
            object,
        };
        let holder = e.mem.alloc(0x40);
        e.mem.set_u32(holder + 0x20, c.hit);
        e.mem.set_f32(c.this + 0x14, 0.125);
args![c.this + 8, holder].to_vec()
}).run().assert_same();
    }

    #[test]
    fn wrapper_takes_the_entry_from_word_0xc() {
        Diff::new(entry!(0x00df_8dd0, utility_ops::hkpcpuworldraycastjob::wrapper_takes_the_entry_from_word_0xc(Ptr, Ptr) -> f32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let object_present: bool = true;
let verdict: u8 =  0;


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let answer = e.mem.alloc(4);
        e.mem.set_u8(answer, verdict);
        log_double(e, &log, FILTER_SLOT, answer);
        let filter_vtable = e.mem.alloc(0x10);
        e.mem.set_u32(filter_vtable + 4, FILTER_SLOT);
        let filter = e.mem.alloc(0x40);
        e.mem.set_u32(filter + 0x14, filter_vtable);
        let list = e.mem.alloc(0x50);
        e.mem.set_u32(list + 0x34, 2);
        let entries = e.mem.alloc(0x180);
        let matrix = e.mem.alloc(0x40);
        set_floats(e, matrix, [2.0, 0.0, 0.0, 0.0]);
        set_floats(e, matrix + 0x10, [0.0, 3.0, 0.0, 0.0]);
        set_floats(e, matrix + 0x20, [0.0, 0.0, 4.0, 0.0]);
        set_floats(e, matrix + 0x30, [1.0, 1.0, 1.0, 0.0]);
        let ray = e.mem.alloc(0x20);
        set_floats(e, ray, [3.0, 5.0, 7.0, 0.0]);
        set_floats(e, ray + 0x10, [5.0, 9.0, 13.0, 0.0]);
        let object = object_with_slots(e, &[(0x20, CAST_SLOT), (0x24, COLLECT_SLOT)]);
        let hit = e.mem.alloc(0x10);
        e.mem.set_u32(hit, if object_present { object } else { 0 });
        e.mem.set_u32(hit + 8, matrix);
        let this = e.mem.alloc(0x80);
        e.mem.set_u32(this + 0x10, filter);
        e.mem.set_f32(this + 0x14, 1.0);
        e.mem.set_u32(this + 0x1c, list);
        e.mem.set_u32(this + 0x20, ray);
        e.mem.set_u32(this + 0x24, entries);
        e.mem.set_u32(this + 0x28, entries);
        let out = e.mem.alloc(4);
        e.mem.set_u8(out, 0xff);
        let c = Cast{log,
            this,
            out,
            hit,
            list,
            entries,
            object,
        };
        let holder = e.mem.alloc(0x40);
        e.mem.set_u32(holder + 0xc, c.hit);
        e.mem.set_f32(c.this + 0x14, 0.0625);
args![c.this + 0xc, holder].to_vec()
}).run().assert_same();
    }
}

mod support_102_hands_the_object_to_and_answers_its_result {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::utility_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    fn recording_double(e: &mut Engine, address: u32, answer: u32) -> CallLog {
        let log: CallLog = Rc::new(RefCell::new(Vec::new()));
        let seen = Rc::clone(&log);
        e.register_double(address, move |_, a| {
            seen.borrow_mut().push(a.to_vec());
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
        log
    }
    type CallLog = Rc<RefCell<Vec<Vec<u32>>>>;
    #[test]
    fn hands_the_object_to_and_answers_its_result() {
        Diff::new(entry!(0x00df_b980, utility_ops::support_102_hands_the_object_to_and_answers_its_result::hands_the_object_to_and_answers_its_result(Ptr) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let _log = recording_double(e, 0x00ce_5370, 0x77);
args![0x4000u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn stores_the_vtable_and_runs_only_when_flagged() {
        Diff::new(entry!(0x00df_bb50, utility_ops::support_102_hands_the_object_to_and_answers_its_result::stores_the_vtable_and_runs_only_when_flagged(Ptr, u32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let _log = recording_double(e, 0x00e3_5050, 0);
        let object = e.mem.alloc(0x20);
args![object, 0u32].to_vec()
}).run().assert_same();
    }
}

mod hkpserializeddisplaymarkerlistclass {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::utility_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    fn array_router(e: &mut Engine, log: &Log) -> u32 {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x10, ARRAY_FREE_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        log_double(e, log, ARRAY_FREE_DOUBLE, 0);
        allocator
    }
    pub(crate) fn log_double(e: &mut Engine, log: &Log, address: u32, eax: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }
    const ARRAY_FREE_DOUBLE: u32 = 0x0900_0014;
    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;
    #[test]
    fn destructor_releases_the_objects_and_frees_an_owned_array() {
        Diff::new(entry!(0x00df_f010, utility_ops::hkpserializeddisplaymarkerlistclass::destructor_releases_the_objects_and_frees_an_owned_array(Ptr))).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let log = new_log();
        let _allocator = array_router(e, &log);
        log_double(e, &log, REMOVE_REFERENCE, 0);
        let this = e.mem.alloc(0x20);
        let data = e.mem.alloc(0x10);
        e.mem.set_u32(data, 0x1111);
        e.mem.set_u32(data + 4, 0x2222);
        e.mem.set_u32(this + 8, data);
        e.mem.set_u32(this + 0xc, 2);
        e.mem.set_u32(this + 0x10, 3);
args![this].to_vec()
}).run().assert_same();
    }
}

mod hkpdisplaybindingdataclass {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::utility_ops;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    fn pointer_array(e: &mut Engine, array: u32, entries: &[u32], capacity: u32) -> u32 {
        let data = e.mem.alloc(4 * entries.len() as u32 + 4);
        for (slot, entry) in entries.iter().enumerate() {
            e.mem.set_u32(data + 4 * slot as u32, *entry);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, entries.len() as u32);
        e.mem.set_u32(array + 8, capacity);
        data
    }
    fn watch(e: &mut Engine) -> Events {
        let events = Events::default();
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 8, 0x0900_0008);
        e.mem.set_u32(vtable + 0x10, 0x0900_0010);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        for (address, tag) in [
            (0x0900_0008, "free object"),
            (0x0900_0010, "free storage"),
            (REMOVE_REFERENCE, "release"),
        ] {
            let sink = Rc::clone(&events);
            e.register_double(address, move |_, a| {
                let words = if address == REMOVE_REFERENCE {
                    a.to_vec()
                } else {
                    a[1..].to_vec()
                };
                sink.borrow_mut().push((tag, words));
                Ret::default()
            });
        }
        events
    }
    type Events = crate::Observations<(&'static str, Vec<u32>)>;
    #[test]
    fn destructor_releases_the_reference_and_the_array() {
        Diff::new(entry!(0x00df_f6a0, utility_ops::hkpdisplaybindingdataclass::destructor_releases_the_reference_and_the_array(Ptr))).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let _events = watch(e);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x14, 0xc0);
        let _data = pointer_array(e, this + 8, &[0xd0, 0, 0xd1], 4);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn destructor_empties_both_arrays_and_keeps_borrowed_storage() {
        Diff::new(entry!(0x00df_f730, utility_ops::hkpdisplaybindingdataclass::destructor_empties_both_arrays_and_keeps_borrowed_storage(Ptr))).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let _events = watch(e);
        let this = e.mem.alloc(0x40);
        let _first = pointer_array(e, this + 0x14, &[0xe0], 2);
        pointer_array(e, this + 8, &[0xf0], 0x8000_0002);
args![this].to_vec()
}).run().assert_same();
    }
}

mod hkpdisableentitycollisionfilterclass {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::utility_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn install(e: &mut Engine, base: u32) -> Rc<RefCell<Vec<u32>>> {
        let log = Rc::new(RefCell::new(Vec::new()));
        let base_log = Rc::clone(&log);
        e.register_double(base, move |_, a| {
            base_log.borrow_mut().extend([1, a[0]]);
            Ret::default()
        });
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 8, FREE_SLOT_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let free_log = Rc::clone(&log);
        e.register_double(FREE_SLOT_DOUBLE, move |_, a| {
            free_log.borrow_mut().extend([2, a[1], a[2]]);
            Ret::default()
        });
        log
    }
    const FREE_SLOT_DOUBLE: u32 = 0x0900_0011;
    #[test]
    fn deleting_destructor() {
        Diff::new(entry!(0x00df_f930, utility_ops::hkpdisableentitycollisionfilterclass::deleting_destructor(Ptr, u8) -> Ptr)).goes_by_address(&[0x00e4_6900]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let base: u32 = 0x00e4_6900;


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let _log = install(e, base);
        let this = e.mem.alloc(0x40);
        e.mem.set_u16(this + 4, 0x1234);
args![this, 0xffff_fffeu32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn destructor_detaches_the_listener_and_frees_the_entity_array() {
        Diff::new(entry!(0x00e4_6900, utility_ops::hkpdisableentitycollisionfilterclass::destructor_detaches_the_listener_and_frees_the_entity_array(Ptr))).goes_by_address(&[0x00c8_5750,0x00c9_c670]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        let log = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, 0x0900_0004);
        e.mem.set_u32(vtable + 0x10, 0x0900_0010);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });

        let fresh = e.mem.alloc(0x10);
        for word in 0..4 {
            e.mem.set_u32(fresh + 4 * word, 0xdddd_dddd);
        }
        let sink = Rc::clone(&log);
        e.register_double(0x0900_0004, move |_, a| {
            sink.borrow_mut().push(vec![4, a[0], a[1]]);
            Ret {
                eax: fresh,
                ..Ret::default()
            }
        });
        let sink = Rc::clone(&log);
        e.register_double(0x0900_0010, move |_, a| {
            sink.borrow_mut().push(vec![0x10, a[0], a[1], a[2]]);
            Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(0x00c9_c670, move |_, a| {
            sink.borrow_mut().push(vec![0x670, a[0], a[1]]);
            Ret::default()
        });
        let this = e.mem.alloc(0x50);
        let bare = e.mem.alloc(0x220);
        let attached = e.mem.alloc(0x220);

        let record = e.mem.alloc(0x10);
        let listeners = e.mem.alloc(8);
        e.mem.set_u32(listeners, 0x4444);
        e.mem.set_u32(listeners + 4, this + 0x30);
        e.mem.set_u32(record + 8, listeners);
        e.mem.set_u16(record + 0xc, 2);
        e.mem.set_u32(attached + 0x214, record);
        let entities = e.mem.alloc(8);
        e.mem.set_u32(entities, bare);
        e.mem.set_u32(entities + 4, attached);
        e.mem.set_u32(this + 0x34, entities);
        e.mem.set_u32(this + 0x38, 2);
        e.mem.set_u32(this + 0x3c, 6);
args![this].to_vec()
}).run().assert_same();
    }
}

mod hkpconstrainedsystemfilterclass {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{utility_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn install(e: &mut Engine, base: u32) -> Rc<RefCell<Vec<u32>>> {
        let log = Rc::new(RefCell::new(Vec::new()));
        let base_log = Rc::clone(&log);
        e.register_double(base, move |_, a| {
            base_log.borrow_mut().extend([1, a[0]]);
            Ret::default()
        });
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 8, FREE_SLOT_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let free_log = Rc::clone(&log);
        e.register_double(FREE_SLOT_DOUBLE, move |_, a| {
            free_log.borrow_mut().extend([2, a[1], a[2]]);
            Ret::default()
        });
        log
    }
    const FREE_SLOT_DOUBLE: u32 = 0x0900_0011;
    const RELEASE: u32 = 0x00c9_05b0;
    fn filter(e: &mut Engine, log: &Log, answer: u8) -> u32 {
        let byte = e.mem.alloc(4);
        e.mem.set_u8(byte, answer);
        log_double(e, log, FILTER_SLOT_4, byte);
        log_double(e, log, FILTER_SLOT_0, byte);
        let vtable_8 = e.mem.alloc(8);
        e.mem.set_u32(vtable_8 + 4, FILTER_SLOT_4);
        let vtable_10 = e.mem.alloc(8);
        e.mem.set_u32(vtable_10, FILTER_SLOT_0);
        let filter = e.mem.alloc(0x40);
        e.mem.set_u32(filter + 8, vtable_8);
        e.mem.set_u32(filter + 0x10, vtable_10);
        filter
    }
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }
    const FILTER_SLOT_0: u32 = 0x0900_0100;
    const FILTER_SLOT_4: u32 = 0x0900_0004;
    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;
    pub(crate) fn log_double(e: &mut Engine, log: &Log, address: u32, eax: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }
    #[test]
    fn deleting_destructor() {
        Diff::new(entry!(0x00df_fb00, utility_ops::hkpconstrainedsystemfilterclass::deleting_destructor(Ptr, u8) -> Ptr)).goes_by_address(&[0x00e4_6b80]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let base: u32 = 0x00e4_6b80;


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let _log = install(e, base);
        let this = e.mem.alloc(0x40);
        e.mem.set_u16(this + 4, 0x1234);
args![this, 0xffff_fffeu32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn destructor_body_installs_vtables_and_releases() {
        Diff::new(entry!(0x00e4_6b80, utility_ops::hkpconstrainedsystemfilterclass::destructor_body_installs_vtables_and_releases(Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let this = e.mem.alloc(0x40);
        let held = e.mem.alloc(0x10);
        e.mem.set_u32(this + 0x34, held);
        let seen: Rc<RefCell<Vec<u32>>> = Rc::new(RefCell::new(Vec::new()));
        let copy = Rc::clone(&seen);
        e.register_double(RELEASE, move |e, a| {
            let mut words = vec![a[0]];
            words.extend([0x0, 0x8, 0xc, 0x10, 0x14, 0x30].map(|offset| e.mem.u32(this + offset)));
            copy.borrow_mut().extend(words);
            Ret::default()
        });
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn four_word_variant_asks_the_filter() {
        Diff::new(entry!(0x00e4_6da0, utility_ops::hkpconstrainedsystemfilterclass::four_word_variant_asks_the_filter(Ptr, Ptr, u32, u32, u32, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let answer = [0u8, 1][0];

        e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let filter = filter(e, &log, answer);
            let this = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0x24, filter);
            let out = e.mem.alloc(4);
args![this, out, 1, 2, 3, 4].to_vec()
}).run().assert_same();
    }
}

mod hkpsavecontactpointsendianutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{utility_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const SWAP_FOUR_DWORDS: u32 = 0x00e0_5de0;
    fn bytes(e: &Engine, at: u32, len: u32) -> Vec<u8> {
        (0..len).map(|index| e.mem.u8(at + index)).collect()
    }
    pub(crate) fn log_double(e: &mut Engine, log: &Log, address: u32, eax: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }
    fn numbered(e: &mut Engine, len: u32) -> u32 {
        let block = e.mem.alloc(len + 0x10);
        for index in 0..len {
            e.mem.set_u8(block + index, (index + 1) as u8);
        }
        block
    }
    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;
    #[test]
    fn the_first_swapper_hands_the_next_dwords_on() {
        Diff::new(entry!(
            0x00e0_5e20,
            utility_ops::hkpsavecontactpointsendianutil::the_first_swapper_hands_the_next_dwords_on(
                Ptr
            )
        ))
        .goes_by_address(&[0x00e0_5de0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            log_double(e, &log, SWAP_FOUR_DWORDS, 0);
            let block = numbered(e, 0x30);
            let _before = bytes(e, block, 0x30);
            args![block].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_second_swapper_swaps_three_dwords_and_hands_the_next() {
        Diff::new(entry!(0x00e0_5e50, utility_ops::hkpsavecontactpointsendianutil::the_second_swapper_swaps_three_dwords_and_hands_the_next(Ptr))).goes_by_address(&[0x00e0_5de0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        log_double(e, &log, SWAP_FOUR_DWORDS, 0);
        let block = numbered(e, 0x20);
        let _before = bytes(e, block, 0x20);
args![block].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_third_swapper_swaps_two_dwords() {
        Diff::new(entry!(
            0x00e0_5eb0,
            utility_ops::hkpsavecontactpointsendianutil::the_third_swapper_swaps_two_dwords(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let block = numbered(e, 0x10);
            let _before = bytes(e, block, 0x10);
            args![block].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_word_and_dword_swapper_follows_the_word_count() {
        Diff::new(entry!(0x00e0_5ef0, utility_ops::hkpsavecontactpointsendianutil::the_word_and_dword_swapper_follows_the_word_count(Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let count = [0u8, 1, 3, 8][0];

        e.map(0x0100_0000, 0x0030_0000);

            let block = numbered(e, 0x40);
            e.mem.set_u8(block + 0x21, count);
            let _before = bytes(e, block, 0x40);
args![block].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_three_words_and_five_dwords_are_swapped() {
        Diff::new(entry!(0x00e0_5f60, utility_ops::hkpsavecontactpointsendianutil::the_three_words_and_five_dwords_are_swapped(Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let block = numbered(e, 0x20);
        let _before = bytes(e, block, 0x20);
args![block].to_vec()
}).run().assert_same();
    }

    #[test]
    fn four_words_are_swapped() {
        Diff::new(entry!(
            0x00e0_5fe0,
            utility_ops::hkpsavecontactpointsendianutil::four_words_are_swapped(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let block = numbered(e, 0x10);
            let _before = bytes(e, block, 0x10);
            args![block].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkmonitorstreamanalyzer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::utility_ops;

    #[test]
    fn runs_on_the_member_and_answers_this() {
        Diff::new(entry!(0x00e0_bf30, utility_ops::hkmonitorstreamanalyzer::runs_on_the_member_and_answers_this(Ptr, u32) -> Ptr)).goes_by_address(&[0x00cb_0a70]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.register(0x00cb_0a70, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });

args![0x1000u32, 0x55u32].to_vec()
}).run().assert_same();
    }
}

mod hkgpmesh {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::utility_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_GROW: u32 = 0x00c9_0940;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const CRT_COSINE: u32 = 0x00ec_9f70;
    const CRT_FTOL: u32 = 0x00ec_62c0;
    const CRT_SINE: u32 = 0x00ec_a0a0;
    const HK_MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
    const HK_MAP_FIND_KEY: u32 = 0x00cb_18f0;
    const HK_MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;
    const HK_MAP_INSERT: u32 = 0x00cb_1870;
    const HK_MAP_NO_EFFECT: u32 = 0x00a2_9680;
    const HK_MAP_REMOVE: u32 = 0x00cb_1fb0;
    const HK_MAP_RESERVE: u32 = 0x00cb_1fe0;
    const LARGEST_FLOAT: u32 = 0x0104_da48;
    const MATRIX_CALL_00DE8C50: u32 = 0x00de_8c50;
    const MATRIX_PRODUCT_00DE8DA0: u32 = 0x00de_8da0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MINIMUM_SIDE: u32 = 0x010c_bf48;
    const SET_ROTATED_DIR: u32 = 0x00c7_f700;
    const SMALLEST_FLOAT: u32 = 0x0104_e148;
    fn clockwise_octahedron(e: &mut Engine) -> u32 {
        let (mesh, _, triangles) = pooled_mesh(
            e,
            &[
                [0.0, 0.0, 1.0, 1.0],
                [0.0, 0.0, -1.0, 1.0],
                [1.0, 0.0, 0.0, 1.0],
                [0.0, 1.0, 0.0, 1.0],
                [-1.0, 0.0, 0.0, 1.0],
                [0.0, -1.0, 0.0, 1.0],
            ],
            &[
                [0, 3, 2],
                [0, 4, 3],
                [0, 5, 4],
                [0, 2, 5],
                [1, 2, 3],
                [1, 3, 4],
                [1, 4, 5],
                [1, 5, 2],
            ],
        );
        link_triangles(e, &triangles);
        mesh
    }
    fn install_heap(e: &mut Engine) -> HeapLog {
        let log: HeapLog = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, 0x0900_0004);
        e.mem.set_u32(vtable + 8, 0x0900_0008);
        e.mem.set_u32(vtable + 0x0c, 0x0900_000c);
        e.mem.set_u32(vtable + 0x10, 0x0900_0010);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let allocations = Rc::clone(&log);
        e.register_double(0x0900_0004, move |e, a| {
            allocations.borrow_mut().push((4, a[1], 0));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let frees = Rc::clone(&log);
        e.register_double(0x0900_0008, move |e, a| {
            frees.borrow_mut().push((8, a[1], a[2]));
            e.mem.free(a[1]);
            Ret::default()
        });
        let array_allocations = Rc::clone(&log);
        e.register_double(0x0900_000c, move |e, a| {
            let bytes = e.mem.u32(a[1]);
            array_allocations.borrow_mut().push((0x0c, bytes, 0));
            Ret {
                eax: e.mem.alloc(bytes),
                ..Ret::default()
            }
        });
        let storage_frees = Rc::clone(&log);
        e.register_double(0x0900_0010, move |e, a| {
            storage_frees.borrow_mut().push((0x10, a[1], a[2]));
            e.mem.free(a[1]);
            Ret::default()
        });
        e.register(ARRAY_RESERVE, array_reserve_double);
        e.register(ARRAY_GROW, array_grow_double);
        log
    }
    fn install_hk_map(e: &mut Engine) -> MapStore {
        let store: MapStore = Rc::new(RefCell::new(std::collections::HashMap::new()));
        let entries = Rc::clone(&store);
        e.register_double(HK_MAP_INSERT, move |e, a| {
            let (map, key, value) = (a[0], a[2], a[3]);
            if entries.borrow_mut().insert((map, key), value).is_none() {
                let count = e.mem.u32(map + 4);
                e.mem.set_u32(map + 4, count + 1);
                if e.mem.u32(map + 8) == 0xffff_ffff {
                    let data = e.mem.alloc(8 * 32);
                    for slot in 0..32 {
                        e.mem.set_u32(data + 8 * slot, 0xffff_ffff);
                    }
                    e.mem.set_u32(map, data);
                    e.mem.set_u32(map + 8, 31);
                }
                let (data, mask) = (e.mem.u32(map), e.mem.u32(map + 8));
                let mut slot = key & mask;
                while e.mem.u32(data + 8 * slot) != 0xffff_ffff {
                    slot = (slot + 1) & mask;
                }
                e.mem.set_u32(data + 8 * slot, key);
                e.mem.set_u32(data + 8 * slot + 4, value);
            } else if let Some(slot) = map_slot_of(e, map, key) {
                e.mem.set_u32(slot + 4, value);
            }
            Ret::default()
        });
        let entries = Rc::clone(&store);
        e.register_double(HK_MAP_GET_WITH_DEFAULT, move |_, a| Ret {
            eax: entries.borrow().get(&(a[0], a[1])).copied().unwrap_or(a[2]),
            ..Ret::default()
        });
        let entries = Rc::clone(&store);
        e.register_double(HK_MAP_REMOVE, move |e, a| {
            let found = entries.borrow_mut().remove(&(a[0], a[1])).is_some();
            if found {
                let count = e.mem.u32(a[0] + 4);
                e.mem.set_u32(a[0] + 4, count - 1);
                if let Some(slot) = map_slot_of(e, a[0], a[1]) {
                    e.mem.set_u32(slot, 0xffff_ffff);
                }
            }
            Ret {
                eax: u32::from(!found),
                ..Ret::default()
            }
        });
        let entries = Rc::clone(&store);
        e.register_double(HK_MAP_CLEAR_AND_DEALLOCATE, move |e, a| {
            entries.borrow_mut().retain(|(map, _), _| *map != a[0]);
            e.mem.set_u32(a[0], 0);
            e.mem.set_u32(a[0] + 4, 0);
            e.mem.set_u32(a[0] + 8, 0xffff_ffff);
            Ret::default()
        });
        e.register_double(HK_MAP_FIND_KEY, move |e, a| {
            let mask = e.mem.u32(a[0] + 8);
            let slot = map_slot_of(e, a[0], a[1]);
            Ret {
                eax: slot.map_or(mask.wrapping_add(1), |slot| (slot - e.mem.u32(a[0])) / 8),
                ..Ret::default()
            }
        });
        e.register(HK_MAP_RESERVE, |_, _| Ret::default());
        e.register(HK_MAP_NO_EFFECT, |_, _| Ret::default());
        store
    }
    fn install_projection(e: &mut Engine) {
        e.register(CRT_SINE, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).sin(),
            ..Ret::default()
        });
        e.register(CRT_COSINE, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).cos(),
            ..Ret::default()
        });
        e.register(MATRIX_CALL_00DE8C50, |e, a| {
            put_vec(e, a[0], [1000.0, 0.0, 0.0, 0.0]);
            put_vec(e, a[0] + 0x10, [0.0, 1000.0, 0.0, 0.0]);
            put_vec(e, a[0] + 0x20, [0.0, 0.0, 0.0, 0.0]);
            put_vec(e, a[0] + 0x30, [5000.0, 5000.0, 0.0, 1.0]);
            Ret::default()
        });
        e.register(0x00cd_9d10, |_, _| Ret::default());
        e.register(0x00cb_2d90, |_, _| Ret::default());
        e.register(0x00de_90f0, |e, a| {
            for row in 0..4u32 {
                let mut lanes = [0.0; 4];
                lanes[row as usize] = 1.0;
                put_vec(e, a[0] + 0x10 * row, lanes);
            }
            Ret::default()
        });
        e.register(MATRIX_PRODUCT_00DE8DA0, |e, a| {
            put_vec(e, a[0], [1000.0, 0.0, 0.0, 0.0]);
            put_vec(e, a[0] + 0x10, [0.0, 1000.0, 0.0, 0.0]);
            put_vec(e, a[0] + 0x20, [0.0, 0.0, 0.0, 0.0]);
            put_vec(e, a[0] + 0x30, [5000.0, 5000.0, 0.0, 1.0]);
            Ret::default()
        });
        install_ftol(e);
        e.mem.set_f32(0x0101_2054, -1.0);
        e.mem.set_f32(0x0101_2068, 1.0);
        e.mem.set_f32(LARGEST_FLOAT, 1.0e30);
        e.mem.set_f32(SMALLEST_FLOAT, -1.0e30);
        e.mem.set_f64(MINIMUM_SIDE, 1.192_092_9e-5);
        e.mem.set_f64(0x0101_1588, 0.5);
        e.mem.set_f64(0x0102_9790, 32767.0);
        for (row, base) in [0x0126_a3e0u32, 0x0126_a3f0, 0x0126_a400, 0x0126_a410]
            .into_iter()
            .enumerate()
        {
            let mut lanes = [0.0; 4];
            lanes[row] = 1.0;
            put_vec(e, base, lanes);
        }
        e.mem.set_u32(0x010e_b088 + 0xc, ABSTRACT_RESET_SLOT);
        e.register(ABSTRACT_RESET_SLOT, |e, a| {
            e.call(0x00e2_4a80, &args![Ptr::<()>::new(a[0])]);
            Ret::default()
        });
    }
    fn install_reporter(e: &mut Engine, answer: u32) -> Rc<RefCell<Vec<Vec<u32>>>> {
        let reports: Rc<RefCell<Vec<Vec<u32>>>> = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, 0x0900_0030);
        let reporter = e.mem.alloc(0x10);
        e.mem.set_u32(reporter, vtable);
        e.mem.set_u32(0x0126_8360, reporter);
        let log = Rc::clone(&reports);
        e.register_double(0x0900_0030, move |_, a| {
            log.borrow_mut().push(a.to_vec());
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
        e.register(0x00cb_1600, |_, _| Ret::default());
        e.register(0x00cc_01c0, |_, _| Ret::default());
        e.register(0x00cc_00e0, |_, _| Ret::default());
        reports
    }
    fn install_rotated_dir(e: &mut Engine) {
        e.register(SET_ROTATED_DIR, |e, a| {
            let rows = [
                vec_at(e, a[1]),
                vec_at(e, a[1] + 0x10),
                vec_at(e, a[1] + 0x20),
            ];
            let v = vec_at(e, a[2]);
            let out: [f32; 4] = std::array::from_fn(|lane| {
                if lane < 3 {
                    rows[0][lane] * v[0] + rows[1][lane] * v[1] + rows[2][lane] * v[2]
                } else {
                    0.0
                }
            });
            put_vec(e, a[0], out);
            Ret::default()
        });
    }
    fn put_vec(e: &mut Engine, address: u32, value: [f32; 4]) {
        for (lane, word) in value.iter().enumerate() {
            e.mem.set_f32(address + 4 * lane as u32, *word);
        }
    }
    const ABSTRACT_RESET_SLOT: u32 = 0x0900_00a0;
    type HeapLog = crate::Observations<(u32, u32, u32)>;
    type MapStore = Rc<RefCell<std::collections::HashMap<(u32, u32), u32>>>;
    fn array_grow_double(e: &mut Engine, a: &[u32]) -> Ret {
        let (array, element) = (a[1], a[2]);
        let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
        let wanted = if capacity < 2 { 4 } else { capacity * 2 };
        array_reserve_double(e, &[a[0], array, wanted, element])
    }
    fn array_reserve_double(e: &mut Engine, a: &[u32]) -> Ret {
        let (array, wanted, element) = (a[1], a[2], a[3]);
        let size = e.mem.u32(array + 4);
        let old = e.mem.u32(array);
        let capacity = e.mem.u32(array + 8);
        let storage = e.mem.alloc(wanted * element);
        for byte in 0..size * element {
            let value = e.mem.u8(old + byte);
            e.mem.set_u8(storage + byte, value);
        }
        if (capacity as i32) >= 0 {
            e.mem.free(old);
        }
        e.mem.set_u32(array, storage);
        e.mem.set_u32(array + 8, wanted);
        Ret::default()
    }
    fn install_ftol(e: &mut Engine) {
        e.register(CRT_FTOL, |_, a| Ret {
            eax: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)) as i32 as u32,
            ..Ret::default()
        });
    }
    fn link_triangles(e: &mut Engine, triangles: &[u32]) {
        let corner = |e: &Engine, triangle: u32, edge: u32| e.mem.u32(triangle + 8 + 4 * edge);
        for &first in triangles {
            for edge in 0..3u32 {
                let (from, to) = (
                    corner(e, first, edge),
                    corner(e, first, (9 >> (2 * edge)) & 3),
                );
                for &second in triangles {
                    for other in 0..3u32 {
                        if corner(e, second, other) == to
                            && corner(e, second, (9 >> (2 * other)) & 3) == from
                        {
                            e.mem.set_u32(first + 0x14 + 4 * edge, second + other);
                        }
                    }
                }
            }
        }
    }
    fn map_slot_of(e: &Engine, map: u32, key: u32) -> Option<u32> {
        let (data, mask) = (e.mem.u32(map), e.mem.u32(map + 8));
        if mask == 0xffff_ffff {
            return None;
        }
        (0..=mask)
            .map(|slot| data + 8 * slot)
            .find(|slot| e.mem.u32(*slot) == key)
    }
    fn pooled_mesh(
        e: &mut Engine,
        positions: &[[f32; 4]],
        corners: &[[usize; 3]],
    ) -> (u32, Vec<u32>, Vec<u32>) {
        let mesh = new_mesh(e);
        let source = e.mem.alloc(0x50);
        let vertices: Vec<u32> = positions
            .iter()
            .map(|position| {
                let vertex = e.call(0x00e2_4140, &args![mesh + 0x08, source]).u32();
                put_vec(e, vertex + 0x10, *position);
                vertex
            })
            .collect();
        let triangles: Vec<u32> = corners
            .iter()
            .map(|corner| {
                let triangle = e.call(0x00e2_41a0, &args![mesh + 0x20, source]).u32();
                for (slot, index) in corner.iter().enumerate() {
                    e.mem
                        .set_u32(triangle + 8 + 4 * slot as u32, vertices[*index]);
                }
                triangle
            })
            .collect();
        (mesh, vertices, triangles)
    }
    fn vec_at(e: &Engine, address: u32) -> [f32; 4] {
        std::array::from_fn(|lane| e.mem.f32(address + 4 * lane as u32))
    }
    fn new_mesh(e: &mut Engine) -> u32 {
        e.mem.alloc(0x260)
    }
    const CRT_SQRT: u32 = 0x00ec_6040;
    const HULL_SPHERICITY: u32 = 0x00d7_5440;
    const HULL_VOLUME: u32 = 0x00d7_52e0;
    const IS_NORMALIZED_3: u32 = 0x00c7_f520;
    const MATH_ACOS: u32 = 0x00c7_4a70;
    const TREE_CONSTRUCTOR: u32 = 0x00d9_c110;
    fn install_hull_functions(
        e: &mut Engine,
        dimensions: u32,
    ) -> crate::Observations<(u32, u32, u8, u8, [f32; 4])> {
        let vtable = e.mem.alloc(0x10);
        e.mem.set_u32(vtable, 0x0900_0020);
        e.register(0x0900_0020, |_, _| Ret::default());
        e.register(0x00d7_4d40, |_, _| Ret::default());
        e.register_double(0x00d7_6ca0, move |e, a| {
            e.mem.set_u32(a[0], vtable);
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        let builds: crate::Observations<(u32, u32, u8, u8, [f32; 4])> =
            Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&builds);
        e.register_double(0x00d7_71c0, move |e, a| {
            log.borrow_mut().push((
                a[1],
                a[2],
                e.mem.u8(a[3] + 9),
                e.mem.u8(a[3] + 0xa),
                vec_at(e, a[1]),
            ));
            Ret::default()
        });
        e.register_double(0x00d7_4e10, move |_, _| Ret {
            eax: dimensions,
            ..Ret::default()
        });
        builds
    }
    fn install_vector_math(e: &mut Engine) {
        e.register(IS_NORMALIZED_3, |e, a| {
            let unit = (0..3).any(|lane| (e.mem.f32(a[0] + 4 * lane).abs() - 1.0).abs() < 1e-3);
            e.mem.set_u8(a[1], u8::from(unit));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
        e.register(CRT_SQRT, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).sqrt(),
            ..Ret::default()
        });
        e.register(MATH_ACOS, |_, a| Ret {
            st0: f64::from(f32::from_bits(a[0])).acos(),
            ..Ret::default()
        });
        e.mem.set_f32(0x0101_7718, 3.0);
        e.mem.set_f32(0x0101_6248, 0.5);
        e.mem.set_f32(0x0101_41cc, 0.001);
    }
    fn new_empty_array(e: &mut Engine) -> u32 {
        let array = e.mem.alloc(0x10);
        e.mem.set_u32(array + 8, 0x8000_0000);
        array
    }
    const HULL_BEST_PLANE: u32 = 0x00d7_6d90;
    const HULL_BUILD: u32 = 0x00d7_7200;
    const HULL_DESTRUCTOR: u32 = 0x00d7_6940;
    const SQUARE_TO_DIRECTION: u32 = 0x00de_9650;
    const STRING_BUFFER_APPEND_INT: u32 = 0x00cc_0280;
    fn tetrahedron_without_base(e: &mut Engine) -> (u32, Vec<u32>, Vec<u32>) {
        let (mesh, vertices, triangles) = pooled_mesh(
            e,
            &[
                [0.0, 0.0, 0.0, 1.0],
                [10.0, 0.0, 0.0, 1.0],
                [0.0, 10.0, 0.0, 1.0],
                [0.0, 0.0, 10.0, 1.0],
            ],
            &[[0, 3, 1], [1, 3, 2], [2, 3, 0]],
        );
        link_triangles(e, &triangles);
        (mesh, vertices, triangles)
    }
    const CALC_AABB_OF_POINTERS: u32 = 0x00cb_ebf0;
    const TREE_BUILD: u32 = 0x00d9_d650;
    const TREE_CLEAR: u32 = 0x00d9_be30;
    fn install_tree_rebuild(e: &mut Engine) {
        e.register(TREE_CLEAR, |_, _| Ret::default());
        e.register(CALC_AABB_OF_POINTERS, |e, a| {
            let points: Vec<[f32; 4]> = (0..a[1])
                .map(|index| vec_at(e, e.mem.u32(a[0] + 4 * index)))
                .collect();
            let low: [f32; 4] = std::array::from_fn(|lane| {
                points
                    .iter()
                    .map(|point| point[lane])
                    .fold(f32::MAX, f32::min)
            });
            let high: [f32; 4] = std::array::from_fn(|lane| {
                points
                    .iter()
                    .map(|point| point[lane])
                    .fold(f32::MIN, f32::max)
            });
            put_vec(e, a[2], low);
            put_vec(e, a[2] + 0x10, high);
            Ret::default()
        });
        e.register_double(TREE_BUILD, |e, a| {
            let (remap, count) = (a[4], a[3]);
            let table = e.mem.alloc(4 * count.max(1));
            for index in 0..count {
                e.mem.set_u32(table + 4 * index, index);
            }
            e.mem.set_u32(remap, table);
            e.mem.set_u32(remap + 4, count);
            Ret::default()
        });
        e.mem.set_f64(0x0101_1588, 0.5);
        e.mem.set_f64(0x0101_6408, 0.01);
    }
    fn build_local_triangulator(e: &mut Engine, t: u32) {
        e.mem.set_u16(t + 6, 1);
        e.mem.set_u16(t + 0xe, 1);
        e.mem.set_u32(t + 0x18, 0x8000_0000);
        e.mem.set_u32(t + 0x30, 0x8000_0000);
        e.mem.set_u32(t + 0x258, 0x8000_0000);
        e.mem.set_u32(t + 0x40, t + 0x4c);
        e.mem.set_u32(t, 0x010e_b0e0);
        e.mem.set_u32(t + 8, 0x010e_b088);
        for word in [
            0x10u32, 0x14, 0x1c, 0x20, 0x28, 0x2c, 0x34, 0x38, 0x44, 0x24c, 0x250, 0x254,
        ] {
            e.mem.set_u32(t + word, 0);
        }
        e.mem.set_u32(t + 0x48, 0x8000_0040);
    }
    fn insert_grid_point(
        e: &mut Engine,
        triangulator: u32,
        x: u32,
        y: u32,
        flip: u8,
        constrained: u8,
    ) -> (u32, u32, u32) {
        let located = e.mem.alloc(0xc);
        let out = e.mem.alloc(0xc);
        e.call(0x00e2_4200, &args![triangulator, located, x, y]);
        e.call(
            0x00e2_7ea0,
            &args![triangulator, out, x, y, flip, located, constrained],
        );
        (e.mem.u32(out), e.mem.u32(out + 4), e.mem.u32(out + 8))
    }
    fn new_triangulator(e: &mut Engine) -> u32 {
        let triangulator = e.mem.alloc(0x700);
        build_local_triangulator(e, triangulator);
        e.mem.set_u32(0x010e_b088 + 0xc, ABSTRACT_RESET_SLOT);
        e.register(ABSTRACT_RESET_SLOT, |e, a| {
            e.call(0x00e2_4a80, &args![Ptr::<()>::new(a[0])]);
            Ret::default()
        });
        e.call(0x00e2_75d0, &args![triangulator, 1]);
        triangulator
    }
    fn triangulator_triangles(e: &Engine, triangulator: u32) -> Vec<u32> {
        let mut list = Vec::new();
        let mut triangle = e.mem.u32(triangulator + 0x34);
        while triangle != 0 {
            list.push(triangle);
            triangle = e.mem.u32(triangle);
        }
        list
    }
    fn assert_links_symmetric(e: &Engine, triangles: &[u32]) {
        for &triangle in triangles {
            for edge in 0..3u32 {
                let link = e.mem.u32(triangle + 0x14 + 4 * edge);
                if link & !3 != 0 {
                    assert_eq!(
                        e.mem.u32((link & !3) + 0x14 + 4 * (link & 3)),
                        triangle + edge,
                        "link {edge} of {triangle:#x}"
                    );
                }
            }
        }
    }
    fn mark_edge(e: &mut Engine, triangle: u32, edge: u32) {
        let from = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * edge);
        let to = e
            .mem
            .u32(triangle + TRIANGLE_VERTEX_0 + 4 * next_corner(edge));
        let (owner, owner_edge) = edge_mark_owner(e, triangle, edge, from, to);
        set_edge_mark(e, owner, owner_edge);
    }
    const TRIANGLE_VERTEX_0: u32 = 0x08;
    fn edge_mark_owner(e: &Engine, triangle: u32, edge: u32, from: u32, to: u32) -> (u32, u32) {
        if !vertex_not_above(e, from, to) {
            let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * edge);
            if link & 0xffff_fffc != 0 {
                return (link & 0xffff_fffc, link & 3);
            }
        }
        (triangle, edge)
    }
    fn next_corner(k: u32) -> u32 {
        (9i32 >> (k.wrapping_mul(2) & 31)) as u32 & 3
    }
    fn set_edge_mark(e: &mut Engine, triangle: u32, edge: u32) {
        let flags = u32::from(e.mem.u16(triangle + 0x20));
        let bit = 1u32.wrapping_shl(edge);
        e.mem.set_u16(
            triangle + 0x20,
            ((((bit | flags) ^ flags) & 7) ^ flags) as u16,
        );
    }
    const TRIANGLE_LINK_0: u32 = 0x14;
    fn vertex_not_above(e: &Engine, from: u32, to: u32) -> bool {
        let (from_x, to_x) = (e.mem.i32(from + 8), e.mem.i32(to + 8));
        if from_x != to_x {
            return from_x < to_x;
        }
        e.mem.i32(from + 0xc) <= e.mem.i32(to + 0xc)
    }
    #[test]
    fn mesh_cut_and_cap() {
        Diff::new(
            entry!(0x00e1_de00, utility_ops::hkgpmesh::mesh_cut_and_cap(Ptr, Ptr, Ptr) -> Ptr),
        )
        .goes_by_address(&[
            0x00e1_2920,
            0x00e1_bd30,
            0x00e2_48b0,
            0x00c8_5750,
            0x00c9_0940,
            0x00c7_f700,
            0x00e2_7b50,
            0x00cb_1fe0,
            0x00e2_4200,
            0x00e2_7ea0,
            0x00e2_6010,
            0x00e2_4b70,
            0x00e2_4aa0,
            0x00cb_1930,
            0x00cb_1fb0,
            0x00cb_1a90,
            0x00e2_7df0,
            0x00e1_4a90,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            install_heap(e);
            install_hk_map(e);
            install_projection(e);
            install_rotated_dir(e);
            e.mem.set_f32(0x0104_da4c, 1.0e-7);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f32(0x0101_6248, 0.5);
            install_reporter(e, 0);
            let mesh = clockwise_octahedron(e);
            let plane = e.mem.alloc(0x10);
            put_vec(e, plane, [0.0, 0.0, 1.0, 0.0]);
            let out = e.mem.alloc(4);
            e.mem.set_u32(out, 0xdead);
            args![mesh, out, plane].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn mesh_cut_and_cap_ov2() {
        Diff::new(entry!(0x00e1_f360, utility_ops::hkgpmesh::mesh_cut_and_cap_ov2(Ptr, Ptr, Ptr, Ptr, f32, f32) -> Ptr)).goes_by_address(&[0x00e1_c5e0,0x00e1_de00,0x00e1_2960,0x00e1_b820,0x00e1_14a0,0x00d7_5440,0x00d7_52e0,0x00c8_5750,0x00c9_0940]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        use std::cell::Cell;

        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        install_heap(e);
        install_hk_map(e);
        install_vector_math(e);
        install_projection(e);
        install_rotated_dir(e);
        install_hull_functions(e, 3);
        e.register(TREE_CONSTRUCTOR, |_, _| Ret::default());
        e.mem.set_f32(0x0104_da4c, 1.0e-7);
        e.mem.set_f32(0x0106_ea1c, 2.0);
        install_reporter(e, 0);

        e.mem.set_u32(0x010e_b000, 0x0900_00b0);
        e.register(0x0900_00b0, |_, _| Ret::default());
        let sphericity: Rc<Cell<f64>> = Rc::new(Cell::new(0.9));
        let volume: Rc<Cell<f64>> = Rc::new(Cell::new(2.0));
        let value = Rc::clone(&sphericity);
        e.register_double(HULL_SPHERICITY, move |_, _| Ret {
            st0: value.get(),
            ..Ret::default()
        });
        let value = Rc::clone(&volume);
        e.register_double(HULL_VOLUME, move |_, _| Ret {
            st0: value.get(),
            ..Ret::default()
        });
        let plane = e.mem.alloc(0x10);
        put_vec(e, plane, [0.0, 0.0, 1.0, 0.0]);
        let out = e.mem.alloc(4);
        let mesh = clockwise_octahedron(e);
        let parts = new_empty_array(e);
args![mesh, out, plane, parts, 1.0f32, 0.5f32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn mesh_fill_holes() {
        Diff::new(entry!(
            0x00e1_f4e0,
            utility_ops::hkgpmesh::mesh_fill_holes(Ptr, Ptr)
        ))
        .goes_by_address(&[
            0x00c8_5750,
            0x00c9_0940,
            0x00e2_48b0,
            0x00c9_08c0,
            0x00d7_4d40,
            0x00d7_7200,
            0x00d7_4e10,
            0x00d7_6d90,
            0x00e2_7b50,
            0x00e2_7c90,
            0x00e2_4200,
            0x00e2_7ea0,
            0x00e2_6010,
            0x00e2_4b70,
            0x00e2_4fa0,
            0x00e2_3bb0,
            0x00e2_41a0,
            0x00e1_1710,
            0x00e2_3900,
            0x00e1_24d0,
            0x00e2_7df0,
            0x00e2_3af0,
            0x00d7_6940,
            0x00cb_1600,
            0x00cc_01c0,
            0x00cc_00e0,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            install_heap(e);
            install_hk_map(e);
            install_vector_math(e);
            install_projection(e);
            install_hull_functions(e, 3);
            let _reports = install_reporter(e, 0);
            e.register(STRING_BUFFER_APPEND_INT, |_, a| Ret {
                eax: a[0],
                ..Ret::default()
            });
            e.register(SQUARE_TO_DIRECTION, |e, a| {
                let point = vec_at(e, a[0]);
                put_vec(e, a[1], [point[0], point[1], 1.0, 0.0]);
                Ret::default()
            });
            e.register(HULL_BUILD, |_, _| Ret::default());
            e.register(HULL_DESTRUCTOR, |_, _| Ret::default());
            e.register(HULL_BEST_PLANE, |e, a| {
                put_vec(e, a[1], [0.0, 0.0, 1.0, 0.0]);
                Ret::default()
            });
            e.mem.set_f64(0x0101_5a40, 7.0);
            e.mem.set_u32(0x0104_da48, 0x4120_0000);

            let (mesh, _vertices, _triangles) = tetrahedron_without_base(e);
            let config = e.mem.alloc(0xc);
            e.mem.set_u32(config + 4, 1);
            e.mem.set_u8(mesh + 0x101, 1);
            args![mesh, config].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn mesh_retriangulate_from_planes() {
        Diff::new(entry!(
            0x00e2_1100,
            utility_ops::hkgpmesh::mesh_retriangulate_from_planes(Ptr)
        ))
        .goes_by_address(&[
            0x00c8_5750,
            0x00c9_08c0,
            0x00c9_0940,
            0x00e2_7b50,
            0x00e2_7c90,
            0x00e2_4200,
            0x00e2_7ea0,
            0x00e2_6010,
            0x00e2_4b70,
            0x00e2_4fa0,
            0x00e1_2230,
            0x00e2_7df0,
            0x00e1_4fe0,
            0x00e1_4a90,
            0x00e1_5e50,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            install_heap(e);
            install_vector_math(e);
            install_tree_rebuild(e);
            install_projection(e);
            install_reporter(e, 0);

            let (mesh, _vertices, triangles) = pooled_mesh(
                e,
                &[
                    [0.0, 0.0, 0.0, 1.0],
                    [10.0, 0.0, 0.0, 1.0],
                    [0.0, 10.0, 0.0, 1.0],
                ],
                &[[0, 1, 2]],
            );
            let planes = e.mem.alloc(0x10);
            put_vec(e, planes, [0.0, 0.0, 1.0, 0.0]);
            e.mem.set_u32(mesh + 0xcc, planes);
            e.mem.set_u32(mesh + 0xd0, 1);
            e.mem.set_u32(triangles[0] + 0x30, 0);
            e.mem.set_u32(triangles[0] + 0x34, 0);
            e.mem.set_u32(triangles[0] + 0x38, 0x55);
            e.mem.set_u8(mesh + 0x101, 1);
            args![mesh].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn pool_allocator_release() {
        Diff::new(entry!(
            0x00e2_2f90,
            utility_ops::hkgpmesh::pool_allocator_release(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = install_heap(e);
            let pool = e.mem.alloc(0x14);
            let source = e.mem.alloc(0x50);
            let _first = e.call(0x00e2_4140, &args![pool, source]).u32();
            let _second = e.call(0x00e2_4140, &args![pool, source]).u32();
            let _block = e.mem.u32(e.mem.u32(pool));
            log.borrow_mut().clear();
            args![pool, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkgp_abstract_mesh_reset() {
        Diff::new(entry!(
            0x00e2_38e0,
            utility_ops::hkgpmesh::hkgp_abstract_mesh_reset(Ptr)
        ))
        .goes_by_address(&[0x00e2_34e0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = install_heap(e);
            let mesh = new_mesh(e);
            e.call(0x00e2_3530, &args![mesh + 0x08]);
            e.call(0x00e2_3530, &args![mesh + 0x20]);
            let _vertex_block = e.mem.u32(e.mem.u32(mesh + 0x08));
            let _triangle_block = e.mem.u32(e.mem.u32(mesh + 0x20));
            e.mem.set_u32(mesh + 0x14, 1);
            e.mem.set_u32(mesh + 0x2c, 2);
            log.borrow_mut().clear();
            args![mesh].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkgp_abstract_mesh_reset_ov2() {
        Diff::new(entry!(
            0x00e2_4a80,
            utility_ops::hkgpmesh::hkgp_abstract_mesh_reset_ov2(Ptr)
        ))
        .goes_by_address(&[0x00e2_39c0, 0x00e2_3a10])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = install_heap(e);
            let mesh = new_mesh(e);
            e.call(0x00e2_3670, &args![mesh + 0x08]);
            e.call(0x00e2_3710, &args![mesh + 0x20]);
            let _first_block = e.mem.u32(e.mem.u32(mesh + 0x08));
            let _second_block = e.mem.u32(e.mem.u32(mesh + 0x20));
            log.borrow_mut().clear();
            args![mesh].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn triangulator_insert_edge() {
        Diff::new(entry!(0x00e2_6010, utility_ops::hkgpmesh::triangulator_insert_edge(Ptr, Ptr, i32, i32, i32, i32, u8, u32) -> Ptr)).goes_by_address(&[0x00e2_4200,0x00c8_5750,0x00e2_5570,0x00e2_4650]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        install_heap(e);
        install_reporter(e, 0);
        let triangulator = new_triangulator(e);
        let (from, to) = ((2000u32, 10000u32), (28000u32, 10000u32));
        for (x, y) in [
            from,
            (6000, 13000),
            (10000, 7000),
            (14000, 13000),
            (18000, 7000),
            (22000, 13000),
            (26000, 7000),
            to,
        ] {
            insert_grid_point(e, triangulator, x, y, 1, 0);
        }
        let _before = triangulator_triangles(e, triangulator).len();
        let out = e.mem.alloc(0xc);
args![triangulator, out, from.0, from.1, to.0, to.1, 1u8, 0u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn takes_an_edge_out_of_the_table() {
        Diff::new(entry!(
            0x00e2_7450,
            utility_ops::hkgpmesh::takes_an_edge_out_of_the_table(Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            install_heap(e);
            let triangulator = new_triangulator(e);
            let list = triangulator_triangles(e, triangulator);
            let triangle = list[1];
            let words = e.mem.alloc(0xc);
            let data = e.mem.alloc(8);
            e.mem.set_u32(words, data);
            e.mem.set_u32(words + 4, 0);
            let edge = e.mem.alloc(8);
            e.mem.set_u32(edge, triangle);
            args![triangulator, edge].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn triangulator_reset() {
        Diff::new(entry!(
            0x00e2_75d0,
            utility_ops::hkgpmesh::triangulator_reset(Ptr, u8)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00e2_5f00])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = install_heap(e);
            let triangulator = new_triangulator(e);

            let mut corners = Vec::new();
            let mut vertex = e.mem.u32(triangulator + 0x1c);
            while vertex != 0 {
                corners.push((e.mem.u32(vertex + 8), e.mem.u32(vertex + 0xc)));
                vertex = e.mem.u32(vertex);
            }
            corners.sort_unstable();

            let list = triangulator_triangles(e, triangulator);

            let (second, first) = (list[0], list[1]);

            assert_links_symmetric(e, &[first, second]);

            let edge = e.mem.alloc(8);
            e.mem.set_u32(edge, first);
            let words = e.mem.alloc(8);
            let data = e.mem.alloc(8);
            e.mem.set_u32(words, data);
            e.mem.set_u32(words + 4, 0);
            e.call(0x00e2_5cd0, &args![triangulator, edge, words]);
            let _table = e.mem.u32(triangulator + 0x24c);

            log.borrow_mut().clear();
            args![triangulator, 0u8].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn fits_the_points_into_the_grid() {
        Diff::new(entry!(
            0x00e2_7850,
            utility_ops::hkgpmesh::fits_the_points_into_the_grid(Ptr, Ptr, Ptr, u8, u8)
        ))
        .goes_by_address(&[0x00de_8da0, 0x00de_8c50, 0x00e2_75d0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            install_heap(e);
            let triangulator = new_triangulator(e);
            e.mem.set_f32(LARGEST_FLOAT, 1.0e30);
            e.mem.set_f32(SMALLEST_FLOAT, -1.0e30);
            e.mem.set_f64(MINIMUM_SIDE, 1.192_092_9e-5);
            e.mem.set_f64(0x0101_1588, 0.5);
            e.mem.set_f64(0x0102_9790, 32767.0);
            for (row, base) in [0x0126_a3e0u32, 0x0126_a3f0, 0x0126_a400, 0x0126_a410]
                .into_iter()
                .enumerate()
            {
                let mut lanes = [0.0; 4];
                lanes[row] = 1.0;
                put_vec(e, base, lanes);
            }

            let scaling: Rc<RefCell<Vec<Vec<f32>>>> = Rc::new(RefCell::new(Vec::new()));
            let seen = Rc::clone(&scaling);

            e.register_double(MATRIX_PRODUCT_00DE8DA0, move |e, a| {
                seen.borrow_mut()
                    .push((0..16).map(|word| e.mem.f32(a[1] + 4 * word)).collect());
                Ret::default()
            });
            e.register(MATRIX_CALL_00DE8C50, |_, _| Ret::default());

            let points = e.mem.alloc(0x40);
            let matrix = e.mem.alloc(0x40);
            for row in 0..4u32 {
                let mut lanes = [0.0; 4];
                lanes[row as usize] = 1.0;
                put_vec(e, matrix + 0x10 * row, lanes);
            }
            put_vec(e, points + 0x10, [0.0, 0.0, 0.0, 0.0]);
            put_vec(e, points + 0x20, [10.0, 20.0, 0.0, 0.0]);
            let descriptor = e.mem.alloc(0xc);
            e.mem.set_u32(descriptor, points + 0x10);
            e.mem.set_u32(descriptor + 4, 2);
            e.mem.set_u32(descriptor + 8, 0x10);
            args![triangulator, descriptor, matrix, 1u8, 0u8].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn builds_the_transform_of_a_projection_and_resets() {
        Diff::new(entry!(
            0x00e2_7b50,
            utility_ops::hkgpmesh::builds_the_transform_of_a_projection_and_resets(
                Ptr, Ptr, Ptr, f32, u8
            )
        ))
        .goes_by_address(&[0x00de_8c50, 0x00e2_75d0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            install_heap(e);
            let triangulator = new_triangulator(e);

            e.register(CRT_SINE, |_, a| Ret {
                st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).sin(),
                ..Ret::default()
            });
            e.register(CRT_COSINE, |_, a| Ret {
                st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).cos(),
                ..Ret::default()
            });
            e.register(MATRIX_CALL_00DE8C50, |_, _| Ret::default());
            e.mem.set_f64(0x0102_9790, 32767.0);
            for (row, base) in [0x0126_a3e0u32, 0x0126_a3f0, 0x0126_a400, 0x0126_a410]
                .into_iter()
                .enumerate()
            {
                put_vec(e, base, [row as f32 + 10.0; 4]);
            }
            let from = e.mem.alloc(0x10);
            let to = e.mem.alloc(0x10);
            put_vec(e, from, [1.0, 2.0, 0.0, 0.0]);

            put_vec(e, to, [32766.0, 16384.5, 0.0, 0.0]);
            args![triangulator, from, to, 0.0f32, 1u8].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn aligns_the_projection_with_a_direction() {
        Diff::new(entry!(
            0x00e2_7c90,
            utility_ops::hkgpmesh::aligns_the_projection_with_a_direction(Ptr, Ptr, u32, u32, u32)
        ))
        .goes_by_address(&[0x00cd_9d10, 0x00cb_2d90, 0x00de_90f0, 0x00e2_7850])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            install_heap(e);
            let triangulator = new_triangulator(e);

            e.mem.set_f32(0x0101_2068, 1.0);
            e.mem.set_f32(LARGEST_FLOAT, 1.0e30);
            e.mem.set_f32(SMALLEST_FLOAT, -1.0e30);
            e.mem.set_f64(MINIMUM_SIDE, 1.192_092_9e-5);
            e.mem.set_f64(0x0101_1588, 0.5);
            e.mem.set_f64(0x0102_9790, 32767.0);
            for (row, base) in [0x0126_a3e0u32, 0x0126_a3f0, 0x0126_a400, 0x0126_a410]
                .into_iter()
                .enumerate()
            {
                let mut lanes = [0.0; 4];
                lanes[row] = 1.0;
                put_vec(e, base, lanes);
            }
            for (row, base) in [0x0126_8370u32, 0x0126_8380, 0x0126_8390, 0x0126_83a0]
                .into_iter()
                .enumerate()
            {
                put_vec(e, base, [row as f32 + 20.0; 4]);
            }

            let axes: Rc<RefCell<Vec<[f32; 4]>>> = Rc::new(RefCell::new(Vec::new()));
            let seen = Rc::clone(&axes);
            e.register_double(0x00cd_9d10, move |e, a| {
                seen.borrow_mut().push(vec_at(e, a[2]));
                Ret::default()
            });
            e.register(0x00cb_2d90, |_, _| Ret::default());
            e.register(0x00de_90f0, |e, a| {
                for row in 0..4u32 {
                    let mut lanes = [0.0; 4];
                    lanes[row as usize] = 1.0;
                    put_vec(e, a[0] + 0x10 * row, lanes);
                }
                Ret::default()
            });
            e.register(MATRIX_PRODUCT_00DE8DA0, |_, _| Ret::default());
            e.register(MATRIX_CALL_00DE8C50, |_, _| Ret::default());
            let points = e.mem.alloc(0x40);
            put_vec(e, points + 0x10, [0.0; 4]);
            put_vec(e, points + 0x20, [4.0, 8.0, 0.0, 0.0]);
            let descriptor = e.mem.alloc(0xc);
            e.mem.set_u32(descriptor, points + 0x10);
            e.mem.set_u32(descriptor + 4, 2);
            e.mem.set_u32(descriptor + 8, 0x10);
            let direction = e.mem.alloc(0x10);
            put_vec(e, direction, [0.0, 1.0, 0.0, 0.0]);
            args![triangulator, descriptor, direction, 1u32, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn triangulator_insert_point() {
        Diff::new(entry!(0x00e2_7ea0, utility_ops::hkgpmesh::triangulator_insert_point(Ptr, Ptr, u32, u32, u8, Ptr, u8) -> Ptr)).goes_by_address(&[0x00e2_2c80]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        install_heap(e);
        install_reporter(e, 0);
        let triangulator = new_triangulator(e);
        let located = e.mem.alloc(0xc);
        let out = e.mem.alloc(0xc);


        e.call(
            0x00e2_4200,
            &args![triangulator, located, 0x7fffu32, 5000u32],
        );
        let (triangle, corner) = (e.mem.u32(located + 4), e.mem.u32(located + 8));

        mark_edge(e, triangle, corner);
        let _count = e.mem.u32(triangulator + 0x38);
args![triangulator, out, 0x7fffu32, 5000u32, 1u8, located, 0u8].to_vec()
}).run().assert_same();
    }
}

mod hkxvertexbuffer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::utility_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_GROW: u32 = 0x00c9_0940;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const DATA_ARRAYS_DESTRUCT: u32 = 0x00df_d680;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEM_COPY: u32 = 0x00cb_1260;
    const MEM_SET: u32 = 0x00cb_1280;
    const ARRAY_FREE_DOUBLE: u32 = 0x0900_0021;
    fn relocate(e: &mut Engine, array: u32, capacity: u32, element_size: u32) {
        let new = e.mem.alloc(capacity * element_size);
        let size = e.mem.u32(array + 4);
        if size <= capacity {
            let old = e.mem.u32(array);
            let bytes = e.mem.bytes(old, size * element_size);
            e.mem.write(new, &bytes);
        }
        e.mem.set_u32(array, new);
        e.mem.set_u32(array + 8, capacity);
    }
    #[test]
    fn destructor_frees_the_description_when_owned() {
        Diff::new(entry!(
            0x00e3_e760,
            utility_ops::hkxvertexbuffer::destructor_frees_the_description_when_owned(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00df_d680])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 0x10, ARRAY_FREE_DOUBLE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(MEM_COPY, |e, a| {
                let bytes = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &bytes);
                Ret::default()
            });
            e.register_double(MEM_SET, |e, a| {
                e.mem.write(a[0], &vec![a[1] as u8; a[2] as usize]);
                Ret::default()
            });
            e.register_double(ARRAY_GROW, |e, a| {
                let capacity = e.mem.u32(a[1] + 8) & CAPACITY_MASK;
                relocate(e, a[1], (capacity * 2).max(4), a[2]);
                Ret::default()
            });
            e.register_double(ARRAY_RESERVE, |e, a| {
                relocate(e, a[1], a[2], a[3]);
                Ret::default()
            });

            let freed = Rc::new(RefCell::new(Vec::new()));
            let free_log = Rc::clone(&freed);
            e.register_double(ARRAY_FREE_DOUBLE, move |_, a| {
                free_log.borrow_mut().push((a[1], a[2]));
                Ret::default()
            });
            let arrays = Rc::new(RefCell::new(Vec::new()));
            let arrays_log = Rc::clone(&arrays);
            e.register_double(DATA_ARRAYS_DESTRUCT, move |_, a| {
                arrays_log.borrow_mut().push(a[0]);
                Ret::default()
            });
            let this = e.mem.alloc(0x70);
            e.mem.set_u32(this + 0x5c, 0x0222_0000);
            e.mem.set_u32(this + 0x60, 2);
            e.mem.set_u32(this + 0x64, 6);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkafootstepanalysisinfo {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{utility_ops, HAVOK};
    const INFO_SIZE: u32 = 0x98;
    #[test]
    fn constructor() {
        Diff::new(
            entry!(0x00e4_0ca0, utility_ops::hkafootstepanalysisinfo::constructor(Ptr, u32) -> Ptr),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let this = e.mem.alloc(INFO_SIZE);
            e.mem.set_u32(this + 8, 0x1234);
            args![this, 7u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpcompressedsampledheightfieldshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{utility_ops, HAVOK};
    use std::rc::Rc;
    const CELL_BIAS: u32 = 0x011b_1bd0;
    const HALF: u32 = 0x0101_6248;
    const LARGE: u32 = 0x0104_da48;
    const ONE: u32 = 0x0101_2068;
    const ONE_DOUBLE: u32 = 0x0101_2070;
    const SLOT_DIAGONAL: u32 = 0x38;
    const SLOT_HEIGHT: u32 = 0x34;
    const THREE: u32 = 0x0101_7718;
    const ZERO: u32 = 0x0101_1d78;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Field {
        this: u32,
        positions: u32,
        out: u32,
        samples: Samples,
    }
    const LARGE_BITS: u32 = 0x7f7f_ffee;
    const SHAPE_DIAGONAL: u32 = 0x0900_0038;
    const SHAPE_HEIGHT: u32 = 0x0900_0034;
    type Samples = crate::Observations<(u32, u32)>;
    fn height_at(x: u32, z: u32) -> f32 {
        0.5 * x as f32 + 2.0 * z as f32 + 0.25 * (x * z) as f32
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    #[test]
    fn collide_points_outside_the_grid_keep_the_default_vector() {
        Diff::new(entry!(0x00e4_9530, utility_ops::hkpcompressedsampledheightfieldshape::collide_points_outside_the_grid_keep_the_default_vector(Ptr, Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let points = [
            [9.5, 3.0, 4.5, 0.5],
            [2.5, 3.0, 9.5, 0.5],
            [-1.0, 3.0, 4.5, 0.5],
            [2.5, 3.0, 4.5, 0.5],
        ];
        let diagonal: u8 = 1;
let flagged: u8 =  0;
let points: &[[f32; 4]] =  &points;


        e.map(0x0100_0000, 0x0030_0000);

        e.mem.set_f32(ZERO, 0.0);
        e.mem.set_f32(ONE, 1.0);
        e.mem.set_u64(ONE_DOUBLE, 1.0f64.to_bits());
        e.mem.set_u32(LARGE, LARGE_BITS);
        e.mem.set_f32(THREE, 3.0);
        e.mem.set_f32(HALF, 0.5);
        for lane in 0..4 {
            e.mem.set_u32(CELL_BIAS + 4 * lane, 0x4840_0000);
        }
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + SLOT_HEIGHT, SHAPE_HEIGHT);
        e.mem.set_u32(vtable + SLOT_DIAGONAL, SHAPE_DIAGONAL);
        let this = e.mem.alloc(0x60);
        e.mem.set_u32(this, vtable);
        e.mem.set_u32(this + 0x10, 10);
        e.mem.set_u32(this + 0x14, 10);
        e.mem.set_u8(this + 0x1c, flagged);
        store_vec(e, this + 0x20, [1.0, 2.0, 1.0, 0.0]);
        store_vec(e, this + 0x30, [1.0; 4]);
        store_vec(e, this + 0x40, [0.0; 4]);
        let samples = Samples::default();
        let seen = Rc::clone(&samples);
        e.register_double(SHAPE_HEIGHT, move |_, a| {
            seen.borrow_mut().push((a[1], a[2]));
            Ret {
                st0: f64::from(height_at(a[1], a[2])),
                ..Ret::default()
            }
        });
        e.register_double(SHAPE_DIAGONAL, move |e, a| {
            e.mem.set_u8(a[1], diagonal);
            Ret::default()
        });
        let list = e.mem.alloc(0x10 * points.len() as u32 + 0x10);
        let out = e.mem.alloc(0x10 * points.len() as u32 + 0x10);
        for (n, point) in points.iter().enumerate() {
            store_vec(e, list + 0x10 * n as u32, *point);
            store_vec(e, out + 0x10 * n as u32, [7.0; 4]);
        }
        let positions = e.mem.alloc(8);
        e.mem.set_u32(positions, list);
        e.mem.set_u32(positions + 4, points.len() as u32);
        let f = Field{this,
            positions,
            out,
            samples,
        };
args![f.this, f.positions, f.out].to_vec()
}).run().assert_same();
    }
}

mod support_114_vector_set_stores_the_four_components_and_quiets_nans {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{utility_ops, HAVOK};
    pub(crate) fn vector(e: &mut Engine, lanes: [f32; 4]) -> Ptr {
        let p = e.mem.alloc(16);
        for (k, v) in lanes.iter().enumerate() {
            e.mem.set_f32(p + 4 * k as u32, *v);
        }
        Ptr::new(p)
    }

    #[test]
    fn vector_set_stores_the_four_components_and_quiets_nans() {
        Diff::new(entry!(0x00e5_3160, utility_ops::support_114_vector_set_stores_the_four_components_and_quiets_nans::vector_set_stores_the_four_components_and_quiets_nans(Ptr, f32, f32, f32, f32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let v = vector(e, [9.0; 4]);
        args![v, 1.0f32, 2.0f32, 3.0f32, f32::from_bits(0x7f80_0001)].to_vec()
}).run().assert_same();
    }
}

mod support_116_clip_against_plane {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{utility_ops, HAVOK};
    const EPSILON_0109A3A0: u32 = 0x0109_a3a0;
    #[test]
    fn clip_against_plane() {
        Diff::new(entry!(0x00e6_3af0, utility_ops::support_116_clip_against_plane::clip_against_plane(Ptr, Ptr, Ptr, Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let z: f32 = 2.0;
let low: f32 = 0.0;
let high: f32 = 5.0;


        e.map(0x0109_a000, 0x1000);
        e.mem.set_f64(EPSILON_0109A3A0, 1.0e-7);
        let origin = e.mem.alloc(16);
        let this = e.mem.alloc(0x20);
        e.mem.set_f32(this + 8, 1.0);
        e.mem.set_u32(this + 0x10, origin);
        let point = e.mem.alloc(16);
        e.mem.set_f32(point + 8, z);
        let interval = e.mem.alloc(8);
        e.mem.set_f32(interval, low);
        e.mem.set_f32(interval + 4, high);
args![Ptr::<()>::new(this),
                    Ptr::<()>::new(point),
                    Ptr::<()>::new(interval),
                    Ptr::<()>::new(interval + 4)].to_vec()
}).run().assert_same();
    }
}
