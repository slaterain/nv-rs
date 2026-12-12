//! Tests with doubles for other registered members isolate the entry being compared.
//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;

mod support_21_constructs_a_character_controller {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sweep_ops;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;
    const CONTEXT_CONSTRUCT: u32 = 0x00ca_9580;
    const CONTROLLER_INIT: u32 = 0x00c7_3ed0;
    const DEGREES_TO_RADIANS: u32 = 0x0102_3128;
    const FLOAT_HEIGHT: u32 = 0x0101_7b78;
    const FLOAT_LOD_DISTANCE: u32 = 0x0101_2054;
    const FLOAT_ONE: u32 = 0x0101_2068;
    const FLOAT_RADIUS: u32 = 0x0101_62c0;
    const FLOAT_ZERO: u32 = 0x0101_1d78;
    const LISTENER_CONSTRUCT: u32 = 0x00c6_c7a0;
    const MAX_TILT_DEGREES: u32 = 0x011b_0148;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const PROXY_CONSTRUCT: u32 = 0x00c6_ce80;
    const SCOPE_WORD: u32 = 0x2b4;
    const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x00ec_782f;
    const ALLOCATOR_TABLE: u32 = 0x0120_8000;
    type Lanes = Rc<RefCell<Vec<f32>>>;
    const SLOT_ALLOCATE: u32 = 0x7000_000c;
    #[test]
    fn constructs_a_character_controller() {
        Diff::new(entry!(0x00c7_41e0, sweep_ops::support_21_constructs_a_character_controller::constructs_a_character_controller(Ptr, Ptr) -> Ptr)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let (granted, _capacity) = [(0xe0u32, 2u32), (0x30, 0x8000_0000)][0];

            e.map(0x0100_0000, 0x0030_0000);

            e.mem.set_f32(FLOAT_ZERO, 0.0);
            e.mem.set_f32(FLOAT_ONE, 1.0);
            e.mem.set_f32(FLOAT_RADIUS, 2.0);
            e.mem.set_f32(FLOAT_HEIGHT, 10.0);
            e.mem.set_f32(FLOAT_LOD_DISTANCE, -1.0);
            e.mem.set_f32(MAX_TILT_DEGREES, 47.0);
            e.mem
                .set_f64(DEGREES_TO_RADIANS, std::f64::consts::PI / 180.0);

            let this = Ptr::<()>::new(e.mem.alloc(0x650));
            let info = e.mem.alloc(0xb0);
            e.mem.set_u32(info + 0x9c, 0x1111);
            e.mem.set_u32(info + 0xa4, 0x2222);
            e.mem.set_f32(info + 0xa8, 4.0);
            e.mem.set_f32(info + 0xac, 0.375);


            let router = e.mem.alloc(0x20);
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(router + 0x10, allocator);
            e.put_vtable(ALLOCATOR_TABLE, &[0, 0, 0, SLOT_ALLOCATE]);
            e.mem.set_u32(allocator, ALLOCATOR_TABLE);
            let block = e.mem.alloc(0x230);
            e.register_double(SLOT_ALLOCATE, move |e, a| {

                e.mem.set_u32(a[1], granted);
                block.into_ret()
            });
            e.register_double(MEMORY_ROUTER, move |_, _| router.into_ret());
            e.register(PROXY_CONSTRUCT, |_, _| Ret::default());
            e.register(CONTEXT_CONSTRUCT, |_, _| Ret::default());
            e.register(VECTOR_CONSTRUCTOR_ITERATOR, |_, _| Ret::default());
            let lanes: Lanes = Rc::default();
            let seen = lanes.clone();
            e.register_double(LISTENER_CONSTRUCT, move |e, a| {
                for lane in 0..4 {
                    seen.borrow_mut().push(e.mem.f32(a[1] + 4 * lane));
                }
                Ret::default()
            });
            let scope = e.tls() + SCOPE_WORD;
            e.mem.set_u32(scope, 0x77);
            let during = Rc::new(Cell::new(0u32));
            let seen_scope = during.clone();
            e.register_double(CONTROLLER_INIT, move |e, _| {
                seen_scope.set(e.mem.u32(scope));
                Ret::default()
            });
args![this, Ptr::<()>::new(info)].to_vec()
}).run().assert_same();
    }
}

mod hkaabbutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sweep_ops, HAVOK};
    const BOUNDS_START_MAX: u32 = 0x0104_e148;
    const BOUNDS_START_MIN: u32 = 0x0104_da48;
    const KEEP_THREE_LANES: u32 = 0x010c_4c10;
    const HIGHEST: f32 = f32::MAX;
    fn out_block(e: &mut Engine) -> u32 {
        let at = e.mem.alloc(0x20);
        for word in 0..8u32 {
            e.mem.set_u32(at + 4 * word, 0xaaaa_aaaa);
        }
        at
    }
    fn points(e: &mut Engine, stride: u32, list: &[[f32; 3]]) -> u32 {
        let at = e.mem.alloc(stride * list.len() as u32 + 16);
        for (index, point) in list.iter().enumerate() {
            for (lane, value) in point.iter().enumerate() {
                e.mem
                    .set_f32(at + stride * index as u32 + 4 * lane as u32, *value);
            }
        }
        at
    }
    #[test]
    fn hk_aabb_util_calc_aabb() {
        Diff::new(entry!(
            0x00cb_eaf0,
            sweep_ops::hkaabbutil::hk_aabb_util_calc_aabb(Ptr, i32, i32, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f32(BOUNDS_START_MIN, HIGHEST);
            e.mem.set_f32(BOUNDS_START_MAX, -HIGHEST);
            for lane in 0..3u32 {
                e.mem.set_u32(KEEP_THREE_LANES + 4 * lane, 0xffff_ffff);
            }
            e.mem.set_u32(KEEP_THREE_LANES + 12, 0);

            let at = points(
                e,
                16,
                &[[1.0, 5.0, -2.0], [3.0, -1.0, 0.0], [-4.0, 2.0, 7.0]],
            );
            let out = out_block(e);
            args![Ptr::<()>::new(at), 3, 16, Ptr::<()>::new(out)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_aabb_util_calc_aabb_ov2() {
        Diff::new(entry!(
            0x00cb_eb70,
            sweep_ops::hkaabbutil::hk_aabb_util_calc_aabb_ov2(Ptr, i32, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f32(BOUNDS_START_MIN, HIGHEST);
            e.mem.set_f32(BOUNDS_START_MAX, -HIGHEST);
            for lane in 0..3u32 {
                e.mem.set_u32(KEEP_THREE_LANES + 4 * lane, 0xffff_ffff);
            }
            e.mem.set_u32(KEEP_THREE_LANES + 12, 0);

            let out = out_block(e);
            args![Ptr::<()>::new(0), 0, Ptr::<()>::new(out)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bounds_of_pointed_to_vectors_for_no_vectors() {
        Diff::new(entry!(
            0x00cb_ebf0,
            sweep_ops::hkaabbutil::bounds_of_pointed_to_vectors_for_no_vectors(Ptr, i32, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f32(BOUNDS_START_MIN, HIGHEST);
            e.mem.set_f32(BOUNDS_START_MAX, -HIGHEST);
            for lane in 0..3u32 {
                e.mem.set_u32(KEEP_THREE_LANES + 4 * lane, 0xffff_ffff);
            }
            e.mem.set_u32(KEEP_THREE_LANES + 12, 0);

            let out = out_block(e);
            args![Ptr::<()>::new(0), 0, Ptr::<()>::new(out)].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkafootplacementiksolver {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sweep_ops, HAVOK};
    const INPUT_DEFAULT_A: u32 = 0x0101_8238;
    const INPUT_DEFAULT_B: u32 = 0x0105_0de4;
    const INPUT_DEFAULT_C: u32 = 0x0101_2054;
    const INPUT_DEFAULT_D: u32 = 0x0101_6248;
    const INPUT_DEFAULT_E: u32 = 0x0103_0ff0;
    const VECTOR_GLOBAL: u32 = 0x0126_7e30;
    fn set_vector_global(e: &mut Engine) -> [u32; 4] {
        let words = [0x1111_1111, 0x2222_2222, 0x3333_3333, 0x4444_4444];
        for (lane, word) in words.iter().enumerate() {
            e.mem.set_u32(VECTOR_GLOBAL + 4 * lane as u32, *word);
        }
        words
    }
    const INPUT_FLOAT: u32 = 0x0101_df44;
    #[test]
    fn the_second_constructor_sets_words_vectors_and_floats() {
        Diff::new(entry!(0x00cd_8920, sweep_ops::hkafootplacementiksolver::the_second_constructor_sets_words_vectors_and_floats(Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let _vector = set_vector_global(e);
        e.mem.set_u32(INPUT_DEFAULT_A, 0x3e80_0000);
        e.mem.set_u32(INPUT_DEFAULT_B, 0x7f80_0001);
        e.mem.set_u32(INPUT_DEFAULT_C, 0x4000_0000);
        e.mem.set_u32(INPUT_DEFAULT_D, 0xbf00_0000);
        e.mem.set_u32(INPUT_DEFAULT_E, 0x4120_0000);
        let this = e.mem.alloc(0x80);
        for offset in 0..0x80 {
            e.mem.set_u8(this + offset, 0xaa);
        }
args![Ptr::<()>::new(this)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hka_foot_placement_ik_solver_input_input() {
        Diff::new(entry!(0x00cd_8a10, sweep_ops::hkafootplacementiksolver::hka_foot_placement_ik_solver_input_input(Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        e.mem.set_u32(INPUT_FLOAT, 0x3e4c_cccd);
        let this = e.mem.alloc(0x90);
        for offset in 0..0x90 {
            e.mem.set_u8(this + offset, 0xaa);
        }
args![Ptr::<()>::new(this)].to_vec()
}).run().assert_same();
    }
}

mod hkalookatiksolver {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sweep_ops;

    use std::rc::Rc;
    const CRT_FIRST_TRIG: u32 = 0x00ec_9f70;
    const CRT_SECOND_TRIG: u32 = 0x00ec_a0a0;
    const LAST_LANE: u32 = 0x0101_1d78;
    const MINIMUM_LENGTH: u32 = 0x0103_2980;
    const PAIR_ANGLE: u32 = 0x00ce_00f0;
    const RATIO_ANGLE: u32 = 0x00ce_0c40;
    type Calls = crate::Observations<(u32, Vec<u32>)>;
    fn vector(e: &mut Engine, lanes: [f32; 4]) -> u32 {
        let at = e.mem.alloc(16);
        for (lane, value) in lanes.iter().enumerate() {
            e.mem.set_f32(at + 4 * lane as u32, *value);
        }
        at
    }

    #[test]
    fn spherical_to_cartesian_uses_the_helpers_in_the_exe_order() {
        Diff::new(entry!(
            0x00ce_0110,
            sweep_ops::hkalookatiksolver::spherical_to_cartesian_uses_the_helpers_in_the_exe_order(
                Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f64(MINIMUM_LENGTH, f64::from(0.0001f32));
            let calls: Calls = Rc::default();
            for address in [CRT_FIRST_TRIG, CRT_SECOND_TRIG, RATIO_ANGLE, PAIR_ANGLE] {
                let calls = Rc::clone(&calls);
                e.register_double(address, move |_, a| {
                    calls.borrow_mut().push((address, a.to_vec()));
                    let wide = f64::from_bits(
                        u64::from(a[0]) | (u64::from(a.get(1).copied().unwrap_or(0)) << 32),
                    );
                    let first = f32::from_bits(a[0]);
                    let value = match address {
                        CRT_FIRST_TRIG => wide.cos(),
                        CRT_SECOND_TRIG => wide.sin(),
                        RATIO_ANGLE => f64::from(first * 2.0),
                        _ => f64::from(first - f32::from_bits(a[1])),
                    };
                    Ret {
                        st0: value,
                        ..Ret::default()
                    }
                });
            }

            let at = vector(e, [2.0, 0.5, 0.25, 9.0]);
            e.mem.set_u32(LAST_LANE, 0x3f00_0000);
            args![Ptr::<()>::new(at)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn cartesian_to_spherical_computes_length_and_angles() {
        Diff::new(entry!(
            0x00ce_01c0,
            sweep_ops::hkalookatiksolver::cartesian_to_spherical_computes_length_and_angles(Ptr)
        ))
        .goes_by_address(&[0x00ce_0c40, 0x00ce_00f0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f64(MINIMUM_LENGTH, f64::from(0.0001f32));
            let calls: Calls = Rc::default();
            for address in [CRT_FIRST_TRIG, CRT_SECOND_TRIG, RATIO_ANGLE, PAIR_ANGLE] {
                let calls = Rc::clone(&calls);
                e.register_double(address, move |_, a| {
                    calls.borrow_mut().push((address, a.to_vec()));
                    let wide = f64::from_bits(
                        u64::from(a[0]) | (u64::from(a.get(1).copied().unwrap_or(0)) << 32),
                    );
                    let first = f32::from_bits(a[0]);
                    let value = match address {
                        CRT_FIRST_TRIG => wide.cos(),
                        CRT_SECOND_TRIG => wide.sin(),
                        RATIO_ANGLE => f64::from(first * 2.0),
                        _ => f64::from(first - f32::from_bits(a[1])),
                    };
                    Ret {
                        st0: value,
                        ..Ret::default()
                    }
                });
            }

            let at = vector(e, [3.0, 4.0, 12.0, 77.0]);
            e.mem.set_u32(LAST_LANE, 0x3f80_0000);
            args![Ptr::<()>::new(at)].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkp3axissweep {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sweep_ops;
    use engine_typed::havok::sweep_ops::layouts::Hkp3AxisSweep;
    pub(crate) const ARRAY_GROW: u32 = 0x00c9_0940;
    pub(crate) const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const BASE_CONSTRUCTOR: u32 = 0x00d9_7010;
    const BASE_DESTRUCTOR: u32 = 0x00d9_70c0;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const EASY_ALLOC: u32 = 0x00c8_5690;
    const EASY_FREE: u32 = 0x00c8_56c0;
    const ELEVEN_DOUBLE: u32 = 0x0103_5718;
    const ELEVEN_FLOAT: u32 = 0x0105_0cb0;
    const FLOAT_TO_INT64: u32 = 0x00ec_62f6;
    const HALF_DOUBLE: u32 = 0x0101_1588;
    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const NEG_TWO_FLOAT: u32 = 0x0104_a494;
    const NODE_FIELD_TABLE: u32 = 0x011b_37a4;
    const ONES: u32 = 0x010c_7170;
    const QUANTISE_ADD: u32 = 0x011b_3770;
    const QUANTISE_MAX: u32 = 0x011b_3790;
    const QUANTISE_MAX_32: u32 = 0x011b_6d70;
    const QUANTISE_MIN_32: u32 = 0x0126_7e30;
    const RADIX_SORT_16: u32 = 0x00d9_fcf0;
    const RUNNING_MAX_START: u32 = 0x0104_e148;
    const RUNNING_MIN_START: u32 = 0x0104_da48;
    const SCALE_FLOAT: u32 = 0x010c_d5b0;
    const SIGN_MASK: u32 = 0x010c_44d0;
    const STATISTICS_ADD_NORMAL_CHUNK: u32 = 0x00d0_6fb0;
    const STATISTICS_ALLOCATED_SIZE: u32 = 0x00d0_6f80;
    const TEN_FLOAT: u32 = 0x0101_7b78;
    const TINY_DOUBLE: u32 = 0x010c_9300;
    const TWO_FLOAT: u32 = 0x0101_62c0;
    const UNIT_FLOAT: u32 = 0x0101_2068;
    const VTABLE: u32 = 0x010c_d5cc;
    const ZERO_FLOAT: u32 = 0x0101_1d78;
    const ALLOCATOR_VTABLES: u32 = 0x0030_3000;
    const BUMP_REGION: u32 = 0x0034_0000;
    const COLLECTOR_VTABLE: u32 = 0x0030_4000;
    const FAKE_COLLECT: u32 = 0x7000_0004;
    const FAKE_HEAP_NOOP: u32 = 0x7000_0003;
    const FAKE_STACK_ALLOC: u32 = 0x7000_0001;
    const FAKE_STACK_FREE: u32 = 0x7000_0002;
    const FAKE_STATISTICS: u32 = 0x7000_0005;
    const HEAP_ALLOCATOR: u32 = 0x0030_2000;
    const ROUTER: u32 = 0x0030_0000;
    const STACK_ALLOCATOR: u32 = 0x0030_1000;
    fn fake_allocated_size(_: &mut Engine, a: &[u32]) -> Ret {
        a[1].into_ret()
    }
    fn fake_collect(e: &mut Engine, a: &[u32]) -> Ret {
        Ret {
            st0: e.mem.f32(a[0] + 8) as f64,
            ..Ret::default()
        }
    }
    fn fake_easy_alloc(e: &mut Engine, a: &[u32]) -> Ret {
        e.mem.alloc(a[1]).into_ret()
    }
    fn fake_float_to_int64(_: &mut Engine, a: &[u32]) -> Ret {
        let value = f64::from_bits(a[0] as u64 | (a[1] as u64) << 32);
        (value as i64 as u64).into_ret()
    }
    fn fake_grow(e: &mut Engine, a: &[u32]) -> Ret {
        let capacity = e.mem.u32(a[1] + 8) & CAPACITY_MASK;
        grow_to(e, a[1], (capacity * 2).max(4), a[2]);
        Ret::default()
    }
    fn fake_radix_sort(e: &mut Engine, a: &[u32]) -> Ret {
        let mut entries: Vec<u32> = (0..a[1]).map(|i| e.mem.u32(a[0] + 4 * i)).collect();
        entries.sort_by_key(|entry| entry & 0xffff);
        for (i, entry) in entries.iter().enumerate() {
            e.mem.set_u32(a[0] + 4 * i as u32, *entry);
        }
        Ret::default()
    }
    fn fake_reserve(e: &mut Engine, a: &[u32]) -> Ret {
        grow_to(e, a[1], a[2], a[3]);
        Ret::default()
    }
    fn fake_router(_: &mut Engine, _: &[u32]) -> Ret {
        ROUTER.into_ret()
    }
    fn fake_stack_alloc(e: &mut Engine, a: &[u32]) -> Ret {
        let bytes = e.mem.u32(a[1]);
        e.mem.alloc(bytes).into_ret()
    }
    fn noop(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }
    fn put_f32s(e: &mut Engine, addr: u32, values: &[f32]) {
        e.map(addr, 4 * values.len() as u32);
        for (i, v) in values.iter().enumerate() {
            e.mem.set_f32(addr + 4 * i as u32, *v);
        }
    }
    fn put_nodes(e: &mut Engine, nodes: &[[u16; 6]]) -> u32 {
        let at = e.mem.alloc(16 * nodes.len() as u32 + 16);
        for (i, node) in nodes.iter().enumerate() {
            for (field, value) in node.iter().enumerate() {
                e.mem.set_u16(at + 16 * i as u32 + 2 * field as u32, *value);
            }
        }
        at
    }
    fn put_u32s(e: &mut Engine, addr: u32, values: &[u32]) {
        e.map(addr, 4 * values.len() as u32);
        for (i, v) in values.iter().enumerate() {
            e.mem.set_u32(addr + 4 * i as u32, *v);
        }
    }
    fn grow_to(e: &mut Engine, array: u32, capacity: u32, element: u32) {
        let old = e.mem.u32(array);
        let size = e.mem.u32(array + 4);
        let data = e.mem.alloc(capacity.max(1) * element);
        if old != 0 {
            let bytes = e.mem.bytes(old, size * element);
            e.mem.write(data, &bytes);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 8, capacity);
    }
    const OFFSET_LOW: u32 = 0x40;
    const SCALE: u32 = 0x60;
    fn store_vec4(e: &mut Engine, addr: u32, v: Vec4) {
        for (i, lane) in v.iter().enumerate() {
            e.mem.set_f32(addr + 4 * i as u32, *lane);
        }
    }
    type Vec4 = [f32; 4];
    fn word_array(e: &mut Engine, words: &[u32]) -> u32 {
        let array = e.mem.alloc(12);
        let capacity = words.len() as u32 + 16;
        let data = e.mem.alloc(capacity * 4);
        for (i, w) in words.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *w);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, words.len() as u32);
        e.mem.set_u32(array + 8, capacity);
        array
    }
    const OFFSET_LOW_32: u32 = 0x70;
    const SCALE_32: u32 = 0x90;
    fn load_vec4(e: &Engine, addr: u32) -> Vec4 {
        [
            e.mem.f32(addr),
            e.mem.f32(addr + 4),
            e.mem.f32(addr + 8),
            e.mem.f32(addr + 12),
        ]
    }
    fn vec_at(e: &mut Engine, v: Vec4) -> u32 {
        let at = e.mem.alloc(16);
        store_vec4(e, at, v);
        at
    }
    const WORLD_MAX: u32 = 0x30;
    const WORLD_MIN: u32 = 0x20;
    fn ep(value: u32, id: u32) -> u32 {
        value | (id << 16)
    }
    const NOT_OWNED: u32 = 0x8000_0000;
    fn empty_array(e: &mut Engine) -> u32 {
        let array = e.mem.alloc(12);
        e.mem.set_u32(array + 8, NOT_OWNED);
        array
    }
    fn handle_of(e: &mut Engine, id: u32) -> u32 {
        let handle = e.mem.alloc(4);
        e.mem.set_u32(handle, id);
        handle
    }
    fn records(e: &mut Engine, spans: &[(u16, u16, u32)]) -> u32 {
        let list = e.mem.alloc(16 * spans.len() as u32 + 16);
        for (i, (min_x, max_x, handle)) in spans.iter().enumerate() {
            record(
                e,
                list + 16 * i as u32,
                0x0001_0001,
                0x0005_0005,
                *min_x,
                *max_x,
                *handle,
            );
        }
        record(e, list + 16 * spans.len() as u32, 0, 0, 0xffff, 0xffff, 0);
        list
    }
    fn record(e: &mut Engine, at: u32, low: u32, high: u32, min_x: u16, max_x: u16, handle: u32) {
        e.mem.set_u32(at, low);
        e.mem.set_u32(at + 4, high);
        e.mem.set_u16(at + 8, min_x);
        e.mem.set_u16(at + 10, max_x);
        e.mem.set_u32(at + 12, handle);
    }
    const HEAP_ALLOC_FN: u32 = 0x7000_0006;
    const OFFSET_HIGH_32: u32 = 0x80;
    #[test]
    fn new_node_raises_the_indices_above_its_endpoints() {
        Diff::new(entry!(
            0x00d1_0b30,
            sweep_ops::hkp3axissweep::new_node_raises_the_indices_above_its_endpoints(
                u32, u32, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            put_f32s(e, QUANTISE_MAX, &[65532.0; 4]);
            put_f32s(e, QUANTISE_ADD, &[65536.0; 4]);
            put_f32s(e, QUANTISE_MAX_32, &[2147352576.0; 4]);
            put_f32s(e, QUANTISE_MIN_32, &[0.0; 4]);
            put_u32s(e, SIGN_MASK, &[0x8000_0000; 4]);
            put_f32s(e, ONES, &[1.0; 4]);
            put_f32s(e, SCALE_FLOAT, &[65532.0, 1.0 / 65532.0]);
            put_f32s(e, ZERO_FLOAT, &[0.0]);
            put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
            put_f32s(e, TEN_FLOAT, &[10.0]);
            put_f32s(e, ELEVEN_FLOAT, &[11.0]);
            put_f32s(e, UNIT_FLOAT, &[1.0]);
            put_f32s(e, NEG_TWO_FLOAT, &[-2.0]);
            put_f32s(e, TWO_FLOAT, &[2.0]);
            put_u32s(e, RUNNING_MIN_START, &[0x7f7f_ffee]);
            put_u32s(e, RUNNING_MAX_START, &[0xff7f_ffee]);
            e.map(HALF_DOUBLE, 8);
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.map(ELEVEN_DOUBLE, 8);
            e.mem.set_f64(ELEVEN_DOUBLE, 11.0);
            e.map(TINY_DOUBLE, 8);
            e.mem.set_f64(TINY_DOUBLE, 1.1920928955078125e-07);
            let slots: [u32; 30] = [
                0x00d1_a2d0,
                0x00c9_0350,
                0x00d1_19e0,
                0x00d1_0ac0,
                0x00d1_14e0,
                0x00d1_42b0,
                0x00d1_8400,
                0x00d1_4600,
                0x00d1_93e0,
                0x00d1_1620,
                0x00d1_2040,
                0x00d1_2b80,
                0x00d1_5fc0,
                0x00d1_0ff0,
                0x00d1_1fa0,
                0x00d1_19c0,
                0x00d1_0e10,
                0x00d1_4ef0,
                0x00d1_4100,
                0x00d1_1470,
                0x00d1_75f0,
                0x00d1_0f00,
                0x00d1_a2a0,
                0x00d1_6300,
                0x00d1_1630,
                0x00d1_5f10,
                0x00d1_59a0,
                0x00d1_6c50,
                0x00d1_1020,
                0x00d1_54a0,
            ];
            e.put_vtable(VTABLE, &slots);

            e.map(ROUTER, 0x20);
            e.map(BUMP_REGION, 0x2_0000);
            e.mem.set_u32(ROUTER, BUMP_REGION);
            e.mem.set_u32(ROUTER + 0xc, STACK_ALLOCATOR);
            e.mem.set_u32(ROUTER + 0x10, HEAP_ALLOCATOR);
            e.put_vtable(
                ALLOCATOR_VTABLES,
                &[
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_STACK_ALLOC,
                    FAKE_STACK_FREE,
                ],
            );

            e.map(STACK_ALLOCATOR, 8);
            e.map(HEAP_ALLOCATOR, 8);
            e.mem.set_u32(STACK_ALLOCATOR, ALLOCATOR_VTABLES);
            e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES);
            e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
            e.register(MEMORY_ROUTER, fake_router);
            e.register(ARRAY_GROW, fake_grow);
            e.register(ARRAY_RESERVE, fake_reserve);
            e.register(EASY_ALLOC, fake_easy_alloc);
            e.register(EASY_FREE, noop);
            e.register(BASE_CONSTRUCTOR, noop);
            e.register(BASE_DESTRUCTOR, noop);
            e.register(STATISTICS_ALLOCATED_SIZE, fake_allocated_size);
            e.register(STATISTICS_ADD_NORMAL_CHUNK, noop);
            e.register(RADIX_SORT_16, fake_radix_sort);
            e.register(FLOAT_TO_INT64, fake_float_to_int64);
            e.register(FAKE_STACK_ALLOC, fake_stack_alloc);
            e.register(FAKE_STACK_FREE, noop);
            e.register(FAKE_HEAP_NOOP, noop);
            e.register(FAKE_COLLECT, fake_collect);
            e.register(FAKE_STATISTICS, noop);

            let new_node = put_nodes(e, &[[2, 3, 5, 6, 4, 7]]);
            let nodes = put_nodes(e, &[[1, 2, 6, 7, 3, 9], [4, 3, 4, 5, 4, 6]]);
            args![0, nodes, 2, new_node].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn indices_above_a_limit_move_by_delta() {
        Diff::new(entry!(
            0x00d1_0c40,
            sweep_ops::hkp3axissweep::indices_above_a_limit_move_by_delta(u32, u32, i32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            put_f32s(e, QUANTISE_MAX, &[65532.0; 4]);
            put_f32s(e, QUANTISE_ADD, &[65536.0; 4]);
            put_f32s(e, QUANTISE_MAX_32, &[2147352576.0; 4]);
            put_f32s(e, QUANTISE_MIN_32, &[0.0; 4]);
            put_u32s(e, SIGN_MASK, &[0x8000_0000; 4]);
            put_f32s(e, ONES, &[1.0; 4]);
            put_f32s(e, SCALE_FLOAT, &[65532.0, 1.0 / 65532.0]);
            put_f32s(e, ZERO_FLOAT, &[0.0]);
            put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
            put_f32s(e, TEN_FLOAT, &[10.0]);
            put_f32s(e, ELEVEN_FLOAT, &[11.0]);
            put_f32s(e, UNIT_FLOAT, &[1.0]);
            put_f32s(e, NEG_TWO_FLOAT, &[-2.0]);
            put_f32s(e, TWO_FLOAT, &[2.0]);
            put_u32s(e, RUNNING_MIN_START, &[0x7f7f_ffee]);
            put_u32s(e, RUNNING_MAX_START, &[0xff7f_ffee]);
            e.map(HALF_DOUBLE, 8);
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.map(ELEVEN_DOUBLE, 8);
            e.mem.set_f64(ELEVEN_DOUBLE, 11.0);
            e.map(TINY_DOUBLE, 8);
            e.mem.set_f64(TINY_DOUBLE, 1.1920928955078125e-07);
            let slots: [u32; 30] = [
                0x00d1_a2d0,
                0x00c9_0350,
                0x00d1_19e0,
                0x00d1_0ac0,
                0x00d1_14e0,
                0x00d1_42b0,
                0x00d1_8400,
                0x00d1_4600,
                0x00d1_93e0,
                0x00d1_1620,
                0x00d1_2040,
                0x00d1_2b80,
                0x00d1_5fc0,
                0x00d1_0ff0,
                0x00d1_1fa0,
                0x00d1_19c0,
                0x00d1_0e10,
                0x00d1_4ef0,
                0x00d1_4100,
                0x00d1_1470,
                0x00d1_75f0,
                0x00d1_0f00,
                0x00d1_a2a0,
                0x00d1_6300,
                0x00d1_1630,
                0x00d1_5f10,
                0x00d1_59a0,
                0x00d1_6c50,
                0x00d1_1020,
                0x00d1_54a0,
            ];
            e.put_vtable(VTABLE, &slots);

            e.map(ROUTER, 0x20);
            e.map(BUMP_REGION, 0x2_0000);
            e.mem.set_u32(ROUTER, BUMP_REGION);
            e.mem.set_u32(ROUTER + 0xc, STACK_ALLOCATOR);
            e.mem.set_u32(ROUTER + 0x10, HEAP_ALLOCATOR);
            e.put_vtable(
                ALLOCATOR_VTABLES,
                &[
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_STACK_ALLOC,
                    FAKE_STACK_FREE,
                ],
            );

            e.map(STACK_ALLOCATOR, 8);
            e.map(HEAP_ALLOCATOR, 8);
            e.mem.set_u32(STACK_ALLOCATOR, ALLOCATOR_VTABLES);
            e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES);
            e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
            e.register(MEMORY_ROUTER, fake_router);
            e.register(ARRAY_GROW, fake_grow);
            e.register(ARRAY_RESERVE, fake_reserve);
            e.register(EASY_ALLOC, fake_easy_alloc);
            e.register(EASY_FREE, noop);
            e.register(BASE_CONSTRUCTOR, noop);
            e.register(BASE_DESTRUCTOR, noop);
            e.register(STATISTICS_ALLOCATED_SIZE, fake_allocated_size);
            e.register(STATISTICS_ADD_NORMAL_CHUNK, noop);
            e.register(RADIX_SORT_16, fake_radix_sort);
            e.register(FLOAT_TO_INT64, fake_float_to_int64);
            e.register(FAKE_STACK_ALLOC, fake_stack_alloc);
            e.register(FAKE_STACK_FREE, noop);
            e.register(FAKE_HEAP_NOOP, noop);
            e.register(FAKE_COLLECT, fake_collect);
            e.register(FAKE_STATISTICS, noop);

            let nodes = put_nodes(e, &[[1, 4, 3, 2, 4, 5]]);
            let limits = e.mem.alloc(16);
            e.mem.set_u16(limits, 5);
            e.mem.set_u16(limits + 4, 3);
            e.mem.set_u16(limits + 8, 4);
            args![nodes, 1, 10, limits].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn removed_node_lowers_the_indices_above_its_endpoints() {
        Diff::new(entry!(
            0x00d1_0d10,
            sweep_ops::hkp3axissweep::removed_node_lowers_the_indices_above_its_endpoints(
                u32, u32, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            put_f32s(e, QUANTISE_MAX, &[65532.0; 4]);
            put_f32s(e, QUANTISE_ADD, &[65536.0; 4]);
            put_f32s(e, QUANTISE_MAX_32, &[2147352576.0; 4]);
            put_f32s(e, QUANTISE_MIN_32, &[0.0; 4]);
            put_u32s(e, SIGN_MASK, &[0x8000_0000; 4]);
            put_f32s(e, ONES, &[1.0; 4]);
            put_f32s(e, SCALE_FLOAT, &[65532.0, 1.0 / 65532.0]);
            put_f32s(e, ZERO_FLOAT, &[0.0]);
            put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
            put_f32s(e, TEN_FLOAT, &[10.0]);
            put_f32s(e, ELEVEN_FLOAT, &[11.0]);
            put_f32s(e, UNIT_FLOAT, &[1.0]);
            put_f32s(e, NEG_TWO_FLOAT, &[-2.0]);
            put_f32s(e, TWO_FLOAT, &[2.0]);
            put_u32s(e, RUNNING_MIN_START, &[0x7f7f_ffee]);
            put_u32s(e, RUNNING_MAX_START, &[0xff7f_ffee]);
            e.map(HALF_DOUBLE, 8);
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.map(ELEVEN_DOUBLE, 8);
            e.mem.set_f64(ELEVEN_DOUBLE, 11.0);
            e.map(TINY_DOUBLE, 8);
            e.mem.set_f64(TINY_DOUBLE, 1.1920928955078125e-07);
            let slots: [u32; 30] = [
                0x00d1_a2d0,
                0x00c9_0350,
                0x00d1_19e0,
                0x00d1_0ac0,
                0x00d1_14e0,
                0x00d1_42b0,
                0x00d1_8400,
                0x00d1_4600,
                0x00d1_93e0,
                0x00d1_1620,
                0x00d1_2040,
                0x00d1_2b80,
                0x00d1_5fc0,
                0x00d1_0ff0,
                0x00d1_1fa0,
                0x00d1_19c0,
                0x00d1_0e10,
                0x00d1_4ef0,
                0x00d1_4100,
                0x00d1_1470,
                0x00d1_75f0,
                0x00d1_0f00,
                0x00d1_a2a0,
                0x00d1_6300,
                0x00d1_1630,
                0x00d1_5f10,
                0x00d1_59a0,
                0x00d1_6c50,
                0x00d1_1020,
                0x00d1_54a0,
            ];
            e.put_vtable(VTABLE, &slots);

            e.map(ROUTER, 0x20);
            e.map(BUMP_REGION, 0x2_0000);
            e.mem.set_u32(ROUTER, BUMP_REGION);
            e.mem.set_u32(ROUTER + 0xc, STACK_ALLOCATOR);
            e.mem.set_u32(ROUTER + 0x10, HEAP_ALLOCATOR);
            e.put_vtable(
                ALLOCATOR_VTABLES,
                &[
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_STACK_ALLOC,
                    FAKE_STACK_FREE,
                ],
            );

            e.map(STACK_ALLOCATOR, 8);
            e.map(HEAP_ALLOCATOR, 8);
            e.mem.set_u32(STACK_ALLOCATOR, ALLOCATOR_VTABLES);
            e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES);
            e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
            e.register(MEMORY_ROUTER, fake_router);
            e.register(ARRAY_GROW, fake_grow);
            e.register(ARRAY_RESERVE, fake_reserve);
            e.register(EASY_ALLOC, fake_easy_alloc);
            e.register(EASY_FREE, noop);
            e.register(BASE_CONSTRUCTOR, noop);
            e.register(BASE_DESTRUCTOR, noop);
            e.register(STATISTICS_ALLOCATED_SIZE, fake_allocated_size);
            e.register(STATISTICS_ADD_NORMAL_CHUNK, noop);
            e.register(RADIX_SORT_16, fake_radix_sort);
            e.register(FLOAT_TO_INT64, fake_float_to_int64);
            e.register(FAKE_STACK_ALLOC, fake_stack_alloc);
            e.register(FAKE_STACK_FREE, noop);
            e.register(FAKE_HEAP_NOOP, noop);
            e.register(FAKE_COLLECT, fake_collect);
            e.register(FAKE_STATISTICS, noop);

            let removed = put_nodes(e, &[[2, 3, 5, 6, 4, 7]]);
            let nodes = put_nodes(e, &[[1, 4, 8, 7, 5, 9]]);
            args![0, nodes, 1, removed].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn get_extents() {
        Diff::new(entry!(
            0x00d1_0e10,
            sweep_ops::hkp3axissweep::get_extents(Ptr<Hkp3AxisSweep>, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            put_f32s(e, QUANTISE_MAX, &[65532.0; 4]);
            put_f32s(e, QUANTISE_ADD, &[65536.0; 4]);
            put_f32s(e, QUANTISE_MAX_32, &[2147352576.0; 4]);
            put_f32s(e, QUANTISE_MIN_32, &[0.0; 4]);
            put_u32s(e, SIGN_MASK, &[0x8000_0000; 4]);
            put_f32s(e, ONES, &[1.0; 4]);
            put_f32s(e, SCALE_FLOAT, &[65532.0, 1.0 / 65532.0]);
            put_f32s(e, ZERO_FLOAT, &[0.0]);
            put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
            put_f32s(e, TEN_FLOAT, &[10.0]);
            put_f32s(e, ELEVEN_FLOAT, &[11.0]);
            put_f32s(e, UNIT_FLOAT, &[1.0]);
            put_f32s(e, NEG_TWO_FLOAT, &[-2.0]);
            put_f32s(e, TWO_FLOAT, &[2.0]);
            put_u32s(e, RUNNING_MIN_START, &[0x7f7f_ffee]);
            put_u32s(e, RUNNING_MAX_START, &[0xff7f_ffee]);
            e.map(HALF_DOUBLE, 8);
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.map(ELEVEN_DOUBLE, 8);
            e.mem.set_f64(ELEVEN_DOUBLE, 11.0);
            e.map(TINY_DOUBLE, 8);
            e.mem.set_f64(TINY_DOUBLE, 1.1920928955078125e-07);
            let slots: [u32; 30] = [
                0x00d1_a2d0,
                0x00c9_0350,
                0x00d1_19e0,
                0x00d1_0ac0,
                0x00d1_14e0,
                0x00d1_42b0,
                0x00d1_8400,
                0x00d1_4600,
                0x00d1_93e0,
                0x00d1_1620,
                0x00d1_2040,
                0x00d1_2b80,
                0x00d1_5fc0,
                0x00d1_0ff0,
                0x00d1_1fa0,
                0x00d1_19c0,
                0x00d1_0e10,
                0x00d1_4ef0,
                0x00d1_4100,
                0x00d1_1470,
                0x00d1_75f0,
                0x00d1_0f00,
                0x00d1_a2a0,
                0x00d1_6300,
                0x00d1_1630,
                0x00d1_5f10,
                0x00d1_59a0,
                0x00d1_6c50,
                0x00d1_1020,
                0x00d1_54a0,
            ];
            e.put_vtable(VTABLE, &slots);

            e.map(ROUTER, 0x20);
            e.map(BUMP_REGION, 0x2_0000);
            e.mem.set_u32(ROUTER, BUMP_REGION);
            e.mem.set_u32(ROUTER + 0xc, STACK_ALLOCATOR);
            e.mem.set_u32(ROUTER + 0x10, HEAP_ALLOCATOR);
            e.put_vtable(
                ALLOCATOR_VTABLES,
                &[
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_STACK_ALLOC,
                    FAKE_STACK_FREE,
                ],
            );

            e.map(STACK_ALLOCATOR, 8);
            e.map(HEAP_ALLOCATOR, 8);
            e.mem.set_u32(STACK_ALLOCATOR, ALLOCATOR_VTABLES);
            e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES);
            e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
            e.register(MEMORY_ROUTER, fake_router);
            e.register(ARRAY_GROW, fake_grow);
            e.register(ARRAY_RESERVE, fake_reserve);
            e.register(EASY_ALLOC, fake_easy_alloc);
            e.register(EASY_FREE, noop);
            e.register(BASE_CONSTRUCTOR, noop);
            e.register(BASE_DESTRUCTOR, noop);
            e.register(STATISTICS_ALLOCATED_SIZE, fake_allocated_size);
            e.register(STATISTICS_ADD_NORMAL_CHUNK, noop);
            e.register(RADIX_SORT_16, fake_radix_sort);
            e.register(FLOAT_TO_INT64, fake_float_to_int64);
            e.register(FAKE_STACK_ALLOC, fake_stack_alloc);
            e.register(FAKE_STACK_FREE, noop);
            e.register(FAKE_HEAP_NOOP, noop);
            e.register(FAKE_COLLECT, fake_collect);
            e.register(FAKE_STATISTICS, noop);

            let this = e.new_object::<Hkp3AxisSweep>();
            let me = this.addr();
            store_vec4(e, me + OFFSET_LOW, [100.0, 50.0, -20.0, 0.0]);
            store_vec4(e, me + SCALE, [2.0, 4.0, 8.0, 1.0]);
            let low = e.mem.alloc(16);
            let high = e.mem.alloc(16);
            args![this, low, high].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_bp_axis_find() {
        Diff::new(entry!(0x00d1_0ea0, sweep_ops::hkp3axissweep::hkp_bp_axis_find(u32, u32, u32, u16) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        put_f32s(e, QUANTISE_MAX, &[65532.0; 4]);
        put_f32s(e, QUANTISE_ADD, &[65536.0; 4]);
        put_f32s(e, QUANTISE_MAX_32, &[2147352576.0; 4]);
        put_f32s(e, QUANTISE_MIN_32, &[0.0; 4]);
        put_u32s(e, SIGN_MASK, &[0x8000_0000; 4]);
        put_f32s(e, ONES, &[1.0; 4]);
        put_f32s(e, SCALE_FLOAT, &[65532.0, 1.0 / 65532.0]);
        put_f32s(e, ZERO_FLOAT, &[0.0]);
        put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
        put_f32s(e, TEN_FLOAT, &[10.0]);
        put_f32s(e, ELEVEN_FLOAT, &[11.0]);
        put_f32s(e, UNIT_FLOAT, &[1.0]);
        put_f32s(e, NEG_TWO_FLOAT, &[-2.0]);
        put_f32s(e, TWO_FLOAT, &[2.0]);
        put_u32s(e, RUNNING_MIN_START, &[0x7f7f_ffee]);
        put_u32s(e, RUNNING_MAX_START, &[0xff7f_ffee]);
        e.map(HALF_DOUBLE, 8);
        e.mem.set_f64(HALF_DOUBLE, 0.5);
        e.map(ELEVEN_DOUBLE, 8);
        e.mem.set_f64(ELEVEN_DOUBLE, 11.0);
        e.map(TINY_DOUBLE, 8);
        e.mem.set_f64(TINY_DOUBLE, 1.1920928955078125e-07);
        let slots: [u32; 30] = [
            0x00d1_a2d0,
            0x00c9_0350,
            0x00d1_19e0,
            0x00d1_0ac0,
            0x00d1_14e0,
            0x00d1_42b0,
            0x00d1_8400,
            0x00d1_4600,
            0x00d1_93e0,
            0x00d1_1620,
            0x00d1_2040,
            0x00d1_2b80,
            0x00d1_5fc0,
            0x00d1_0ff0,
            0x00d1_1fa0,
            0x00d1_19c0,
            0x00d1_0e10,
            0x00d1_4ef0,
            0x00d1_4100,
            0x00d1_1470,
            0x00d1_75f0,
            0x00d1_0f00,
            0x00d1_a2a0,
            0x00d1_6300,
            0x00d1_1630,
            0x00d1_5f10,
            0x00d1_59a0,
            0x00d1_6c50,
            0x00d1_1020,
            0x00d1_54a0,
        ];
        e.put_vtable(VTABLE, &slots);

        e.map(ROUTER, 0x20);
        e.map(BUMP_REGION, 0x2_0000);
        e.mem.set_u32(ROUTER, BUMP_REGION);
        e.mem.set_u32(ROUTER + 0xc, STACK_ALLOCATOR);
        e.mem.set_u32(ROUTER + 0x10, HEAP_ALLOCATOR);
        e.put_vtable(
            ALLOCATOR_VTABLES,
            &[
                FAKE_HEAP_NOOP,
                FAKE_HEAP_NOOP,
                FAKE_HEAP_NOOP,
                FAKE_STACK_ALLOC,
                FAKE_STACK_FREE,
            ],
        );

        e.map(STACK_ALLOCATOR, 8);
        e.map(HEAP_ALLOCATOR, 8);
        e.mem.set_u32(STACK_ALLOCATOR, ALLOCATOR_VTABLES);
        e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES);
        e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
        e.register(MEMORY_ROUTER, fake_router);
        e.register(ARRAY_GROW, fake_grow);
        e.register(ARRAY_RESERVE, fake_reserve);
        e.register(EASY_ALLOC, fake_easy_alloc);
        e.register(EASY_FREE, noop);
        e.register(BASE_CONSTRUCTOR, noop);
        e.register(BASE_DESTRUCTOR, noop);
        e.register(STATISTICS_ALLOCATED_SIZE, fake_allocated_size);
        e.register(STATISTICS_ADD_NORMAL_CHUNK, noop);
        e.register(RADIX_SORT_16, fake_radix_sort);
        e.register(FLOAT_TO_INT64, fake_float_to_int64);
        e.register(FAKE_STACK_ALLOC, fake_stack_alloc);
        e.register(FAKE_STACK_FREE, noop);
        e.register(FAKE_HEAP_NOOP, noop);
        e.register(FAKE_COLLECT, fake_collect);
        e.register(FAKE_STATISTICS, noop);

        let words: Vec<u32> = (0..100u32).map(|i| 2 * i).collect();
        let array = word_array(e, &words);
        let data = e.mem.u32(array);
        let end = data + 99 * 4;
args![0, data, end, 101].to_vec()
}).run().assert_same();
    }

    #[test]
    fn shift_broad_phase() {
        Diff::new(entry!(
            0x00d1_0f00,
            sweep_ops::hkp3axissweep::shift_broad_phase(Ptr<Hkp3AxisSweep>, u32, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            put_f32s(e, QUANTISE_MAX, &[65532.0; 4]);
            put_f32s(e, QUANTISE_ADD, &[65536.0; 4]);
            put_f32s(e, QUANTISE_MAX_32, &[2147352576.0; 4]);
            put_f32s(e, QUANTISE_MIN_32, &[0.0; 4]);
            put_u32s(e, SIGN_MASK, &[0x8000_0000; 4]);
            put_f32s(e, ONES, &[1.0; 4]);
            put_f32s(e, SCALE_FLOAT, &[65532.0, 1.0 / 65532.0]);
            put_f32s(e, ZERO_FLOAT, &[0.0]);
            put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
            put_f32s(e, TEN_FLOAT, &[10.0]);
            put_f32s(e, ELEVEN_FLOAT, &[11.0]);
            put_f32s(e, UNIT_FLOAT, &[1.0]);
            put_f32s(e, NEG_TWO_FLOAT, &[-2.0]);
            put_f32s(e, TWO_FLOAT, &[2.0]);
            put_u32s(e, RUNNING_MIN_START, &[0x7f7f_ffee]);
            put_u32s(e, RUNNING_MAX_START, &[0xff7f_ffee]);
            e.map(HALF_DOUBLE, 8);
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.map(ELEVEN_DOUBLE, 8);
            e.mem.set_f64(ELEVEN_DOUBLE, 11.0);
            e.map(TINY_DOUBLE, 8);
            e.mem.set_f64(TINY_DOUBLE, 1.1920928955078125e-07);
            let slots: [u32; 30] = [
                0x00d1_a2d0,
                0x00c9_0350,
                0x00d1_19e0,
                0x00d1_0ac0,
                0x00d1_14e0,
                0x00d1_42b0,
                0x00d1_8400,
                0x00d1_4600,
                0x00d1_93e0,
                0x00d1_1620,
                0x00d1_2040,
                0x00d1_2b80,
                0x00d1_5fc0,
                0x00d1_0ff0,
                0x00d1_1fa0,
                0x00d1_19c0,
                0x00d1_0e10,
                0x00d1_4ef0,
                0x00d1_4100,
                0x00d1_1470,
                0x00d1_75f0,
                0x00d1_0f00,
                0x00d1_a2a0,
                0x00d1_6300,
                0x00d1_1630,
                0x00d1_5f10,
                0x00d1_59a0,
                0x00d1_6c50,
                0x00d1_1020,
                0x00d1_54a0,
            ];
            e.put_vtable(VTABLE, &slots);

            e.map(ROUTER, 0x20);
            e.map(BUMP_REGION, 0x2_0000);
            e.mem.set_u32(ROUTER, BUMP_REGION);
            e.mem.set_u32(ROUTER + 0xc, STACK_ALLOCATOR);
            e.mem.set_u32(ROUTER + 0x10, HEAP_ALLOCATOR);
            e.put_vtable(
                ALLOCATOR_VTABLES,
                &[
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_STACK_ALLOC,
                    FAKE_STACK_FREE,
                ],
            );

            e.map(STACK_ALLOCATOR, 8);
            e.map(HEAP_ALLOCATOR, 8);
            e.mem.set_u32(STACK_ALLOCATOR, ALLOCATOR_VTABLES);
            e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES);
            e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
            e.register(MEMORY_ROUTER, fake_router);
            e.register(ARRAY_GROW, fake_grow);
            e.register(ARRAY_RESERVE, fake_reserve);
            e.register(EASY_ALLOC, fake_easy_alloc);
            e.register(EASY_FREE, noop);
            e.register(BASE_CONSTRUCTOR, noop);
            e.register(BASE_DESTRUCTOR, noop);
            e.register(STATISTICS_ALLOCATED_SIZE, fake_allocated_size);
            e.register(STATISTICS_ADD_NORMAL_CHUNK, noop);
            e.register(RADIX_SORT_16, fake_radix_sort);
            e.register(FLOAT_TO_INT64, fake_float_to_int64);
            e.register(FAKE_STACK_ALLOC, fake_stack_alloc);
            e.register(FAKE_STACK_FREE, noop);
            e.register(FAKE_HEAP_NOOP, noop);
            e.register(FAKE_COLLECT, fake_collect);
            e.register(FAKE_STATISTICS, noop);

            let this = e.new_object::<Hkp3AxisSweep>();
            let me = this.addr();
            e.mem.set_u32(me, VTABLE);
            e.register(0x00d1_75f0, |e, a| {
                let seen = load_vec4(e, a[1]);
                e.map(0x0030_5000, 0x20);
                store_vec4(e, 0x0030_5000, seen);
                store_vec4(e, a[2], [3.0, 4.0, 5.0, 0.0]);
                e.mem.set_u32(0x0030_5010, a[3]);
                Ret::default()
            });
            store_vec4(e, me + OFFSET_LOW, [10.0, 20.0, 30.0, 0.0]);
            store_vec4(e, me + SCALE, [2.0, 2.0, 2.0, 1.0]);
            store_vec4(e, me + OFFSET_LOW_32, [1.0, 2.0, 3.0, 0.0]);
            store_vec4(e, me + SCALE_32, [4.0, 4.0, 4.0, 1.0]);
            let amount = vec_at(e, [1.0, -2.0, 0.5, 0.0]);
            let result = e.mem.alloc(16);
            args![this, amount, result, 0x1234].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn set_32_bit_offset_and_scale() {
        Diff::new(entry!(
            0x00d1_1020,
            sweep_ops::hkp3axissweep::set_32_bit_offset_and_scale(
                Ptr<Hkp3AxisSweep>,
                u32,
                u32,
                u32,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            put_f32s(e, QUANTISE_MAX, &[65532.0; 4]);
            put_f32s(e, QUANTISE_ADD, &[65536.0; 4]);
            put_f32s(e, QUANTISE_MAX_32, &[2147352576.0; 4]);
            put_f32s(e, QUANTISE_MIN_32, &[0.0; 4]);
            put_u32s(e, SIGN_MASK, &[0x8000_0000; 4]);
            put_f32s(e, ONES, &[1.0; 4]);
            put_f32s(e, SCALE_FLOAT, &[65532.0, 1.0 / 65532.0]);
            put_f32s(e, ZERO_FLOAT, &[0.0]);
            put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
            put_f32s(e, TEN_FLOAT, &[10.0]);
            put_f32s(e, ELEVEN_FLOAT, &[11.0]);
            put_f32s(e, UNIT_FLOAT, &[1.0]);
            put_f32s(e, NEG_TWO_FLOAT, &[-2.0]);
            put_f32s(e, TWO_FLOAT, &[2.0]);
            put_u32s(e, RUNNING_MIN_START, &[0x7f7f_ffee]);
            put_u32s(e, RUNNING_MAX_START, &[0xff7f_ffee]);
            e.map(HALF_DOUBLE, 8);
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.map(ELEVEN_DOUBLE, 8);
            e.mem.set_f64(ELEVEN_DOUBLE, 11.0);
            e.map(TINY_DOUBLE, 8);
            e.mem.set_f64(TINY_DOUBLE, 1.1920928955078125e-07);
            let slots: [u32; 30] = [
                0x00d1_a2d0,
                0x00c9_0350,
                0x00d1_19e0,
                0x00d1_0ac0,
                0x00d1_14e0,
                0x00d1_42b0,
                0x00d1_8400,
                0x00d1_4600,
                0x00d1_93e0,
                0x00d1_1620,
                0x00d1_2040,
                0x00d1_2b80,
                0x00d1_5fc0,
                0x00d1_0ff0,
                0x00d1_1fa0,
                0x00d1_19c0,
                0x00d1_0e10,
                0x00d1_4ef0,
                0x00d1_4100,
                0x00d1_1470,
                0x00d1_75f0,
                0x00d1_0f00,
                0x00d1_a2a0,
                0x00d1_6300,
                0x00d1_1630,
                0x00d1_5f10,
                0x00d1_59a0,
                0x00d1_6c50,
                0x00d1_1020,
                0x00d1_54a0,
            ];
            e.put_vtable(VTABLE, &slots);

            e.map(ROUTER, 0x20);
            e.map(BUMP_REGION, 0x2_0000);
            e.mem.set_u32(ROUTER, BUMP_REGION);
            e.mem.set_u32(ROUTER + 0xc, STACK_ALLOCATOR);
            e.mem.set_u32(ROUTER + 0x10, HEAP_ALLOCATOR);
            e.put_vtable(
                ALLOCATOR_VTABLES,
                &[
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_STACK_ALLOC,
                    FAKE_STACK_FREE,
                ],
            );

            e.map(STACK_ALLOCATOR, 8);
            e.map(HEAP_ALLOCATOR, 8);
            e.mem.set_u32(STACK_ALLOCATOR, ALLOCATOR_VTABLES);
            e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES);
            e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
            e.register(MEMORY_ROUTER, fake_router);
            e.register(ARRAY_GROW, fake_grow);
            e.register(ARRAY_RESERVE, fake_reserve);
            e.register(EASY_ALLOC, fake_easy_alloc);
            e.register(EASY_FREE, noop);
            e.register(BASE_CONSTRUCTOR, noop);
            e.register(BASE_DESTRUCTOR, noop);
            e.register(STATISTICS_ALLOCATED_SIZE, fake_allocated_size);
            e.register(STATISTICS_ADD_NORMAL_CHUNK, noop);
            e.register(RADIX_SORT_16, fake_radix_sort);
            e.register(FLOAT_TO_INT64, fake_float_to_int64);
            e.register(FAKE_STACK_ALLOC, fake_stack_alloc);
            e.register(FAKE_STACK_FREE, noop);
            e.register(FAKE_HEAP_NOOP, noop);
            e.register(FAKE_COLLECT, fake_collect);
            e.register(FAKE_STATISTICS, noop);

            let this = e.new_object::<Hkp3AxisSweep>();
            let me = this.addr();
            store_vec4(e, me + WORLD_MIN, [-100.0, -50.0, 0.0, 0.0]);
            store_vec4(e, me + WORLD_MAX, [100.0, 50.0, 8.0, 0.0]);
            let low = vec_at(e, [100.0, 50.0, 0.0, 5.0]);
            let high = vec_at(e, [101.0, 51.0, 1.0, 6.0]);
            let scale = vec_at(e, [7.0, 8.0, 9.0, 3.0]);
            args![this, low, high, scale].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn fix_deterministic_order_after_node_id_was_decreased() {
        Diff::new(entry!(
            0x00d1_1790,
            sweep_ops::hkp3axissweep::fix_deterministic_order_after_node_id_was_decreased(
                Ptr<Hkp3AxisSweep>,
                u32,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            put_f32s(e, QUANTISE_MAX, &[65532.0; 4]);
            put_f32s(e, QUANTISE_ADD, &[65536.0; 4]);
            put_f32s(e, QUANTISE_MAX_32, &[2147352576.0; 4]);
            put_f32s(e, QUANTISE_MIN_32, &[0.0; 4]);
            put_u32s(e, SIGN_MASK, &[0x8000_0000; 4]);
            put_f32s(e, ONES, &[1.0; 4]);
            put_f32s(e, SCALE_FLOAT, &[65532.0, 1.0 / 65532.0]);
            put_f32s(e, ZERO_FLOAT, &[0.0]);
            put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
            put_f32s(e, TEN_FLOAT, &[10.0]);
            put_f32s(e, ELEVEN_FLOAT, &[11.0]);
            put_f32s(e, UNIT_FLOAT, &[1.0]);
            put_f32s(e, NEG_TWO_FLOAT, &[-2.0]);
            put_f32s(e, TWO_FLOAT, &[2.0]);
            put_u32s(e, RUNNING_MIN_START, &[0x7f7f_ffee]);
            put_u32s(e, RUNNING_MAX_START, &[0xff7f_ffee]);
            e.map(HALF_DOUBLE, 8);
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.map(ELEVEN_DOUBLE, 8);
            e.mem.set_f64(ELEVEN_DOUBLE, 11.0);
            e.map(TINY_DOUBLE, 8);
            e.mem.set_f64(TINY_DOUBLE, 1.1920928955078125e-07);
            let slots: [u32; 30] = [
                0x00d1_a2d0,
                0x00c9_0350,
                0x00d1_19e0,
                0x00d1_0ac0,
                0x00d1_14e0,
                0x00d1_42b0,
                0x00d1_8400,
                0x00d1_4600,
                0x00d1_93e0,
                0x00d1_1620,
                0x00d1_2040,
                0x00d1_2b80,
                0x00d1_5fc0,
                0x00d1_0ff0,
                0x00d1_1fa0,
                0x00d1_19c0,
                0x00d1_0e10,
                0x00d1_4ef0,
                0x00d1_4100,
                0x00d1_1470,
                0x00d1_75f0,
                0x00d1_0f00,
                0x00d1_a2a0,
                0x00d1_6300,
                0x00d1_1630,
                0x00d1_5f10,
                0x00d1_59a0,
                0x00d1_6c50,
                0x00d1_1020,
                0x00d1_54a0,
            ];
            e.put_vtable(VTABLE, &slots);

            e.map(ROUTER, 0x20);
            e.map(BUMP_REGION, 0x2_0000);
            e.mem.set_u32(ROUTER, BUMP_REGION);
            e.mem.set_u32(ROUTER + 0xc, STACK_ALLOCATOR);
            e.mem.set_u32(ROUTER + 0x10, HEAP_ALLOCATOR);
            e.put_vtable(
                ALLOCATOR_VTABLES,
                &[
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_STACK_ALLOC,
                    FAKE_STACK_FREE,
                ],
            );

            e.map(STACK_ALLOCATOR, 8);
            e.map(HEAP_ALLOCATOR, 8);
            e.mem.set_u32(STACK_ALLOCATOR, ALLOCATOR_VTABLES);
            e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES);
            e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
            e.register(MEMORY_ROUTER, fake_router);
            e.register(ARRAY_GROW, fake_grow);
            e.register(ARRAY_RESERVE, fake_reserve);
            e.register(EASY_ALLOC, fake_easy_alloc);
            e.register(EASY_FREE, noop);
            e.register(BASE_CONSTRUCTOR, noop);
            e.register(BASE_DESTRUCTOR, noop);
            e.register(STATISTICS_ALLOCATED_SIZE, fake_allocated_size);
            e.register(STATISTICS_ADD_NORMAL_CHUNK, noop);
            e.register(RADIX_SORT_16, fake_radix_sort);
            e.register(FLOAT_TO_INT64, fake_float_to_int64);
            e.register(FAKE_STACK_ALLOC, fake_stack_alloc);
            e.register(FAKE_STACK_FREE, noop);
            e.register(FAKE_HEAP_NOOP, noop);
            e.register(FAKE_COLLECT, fake_collect);
            e.register(FAKE_STATISTICS, noop);

            let this = e.new_object::<Hkp3AxisSweep>();
            let me = this.addr();

            let nodes = put_nodes(
                e,
                &[
                    [0; 6],
                    [0; 6],
                    [0; 6],
                    [1, 1, 2, 2, 2, 3],
                    [0; 6],
                    [0; 6],
                    [0; 6],
                    [0; 6],
                    [0; 6],
                    [1, 1, 2, 2, 1, 4],
                ],
            );
            e.mem.set_u32(me + 0xa0, nodes);
            e.mem.set_u32(me + 0xa4, 10);
            let x = word_array(e, &[0, ep(10, 9), ep(10, 3), ep(11, 3), ep(12, 9)]);
            let y = word_array(e, &[0, ep(5, 3), ep(6, 3)]);
            let z = word_array(e, &[0, ep(5, 3), ep(6, 3)]);
            for (array, source) in [(0xac, x), (0xb8, y), (0xc4, z)] {
                for word in 0..3 {
                    let value = e.mem.u32(source + 4 * word);
                    e.mem.set_u32(me + array + 4 * word, value);
                }
            }
            args![this, 3].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn two_elements_are_removed_from_an_array() {
        Diff::new(entry!(
            0x00d1_1960,
            sweep_ops::hkp3axissweep::two_elements_are_removed_from_an_array(u32, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            put_f32s(e, QUANTISE_MAX, &[65532.0; 4]);
            put_f32s(e, QUANTISE_ADD, &[65536.0; 4]);
            put_f32s(e, QUANTISE_MAX_32, &[2147352576.0; 4]);
            put_f32s(e, QUANTISE_MIN_32, &[0.0; 4]);
            put_u32s(e, SIGN_MASK, &[0x8000_0000; 4]);
            put_f32s(e, ONES, &[1.0; 4]);
            put_f32s(e, SCALE_FLOAT, &[65532.0, 1.0 / 65532.0]);
            put_f32s(e, ZERO_FLOAT, &[0.0]);
            put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
            put_f32s(e, TEN_FLOAT, &[10.0]);
            put_f32s(e, ELEVEN_FLOAT, &[11.0]);
            put_f32s(e, UNIT_FLOAT, &[1.0]);
            put_f32s(e, NEG_TWO_FLOAT, &[-2.0]);
            put_f32s(e, TWO_FLOAT, &[2.0]);
            put_u32s(e, RUNNING_MIN_START, &[0x7f7f_ffee]);
            put_u32s(e, RUNNING_MAX_START, &[0xff7f_ffee]);
            e.map(HALF_DOUBLE, 8);
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.map(ELEVEN_DOUBLE, 8);
            e.mem.set_f64(ELEVEN_DOUBLE, 11.0);
            e.map(TINY_DOUBLE, 8);
            e.mem.set_f64(TINY_DOUBLE, 1.1920928955078125e-07);
            let slots: [u32; 30] = [
                0x00d1_a2d0,
                0x00c9_0350,
                0x00d1_19e0,
                0x00d1_0ac0,
                0x00d1_14e0,
                0x00d1_42b0,
                0x00d1_8400,
                0x00d1_4600,
                0x00d1_93e0,
                0x00d1_1620,
                0x00d1_2040,
                0x00d1_2b80,
                0x00d1_5fc0,
                0x00d1_0ff0,
                0x00d1_1fa0,
                0x00d1_19c0,
                0x00d1_0e10,
                0x00d1_4ef0,
                0x00d1_4100,
                0x00d1_1470,
                0x00d1_75f0,
                0x00d1_0f00,
                0x00d1_a2a0,
                0x00d1_6300,
                0x00d1_1630,
                0x00d1_5f10,
                0x00d1_59a0,
                0x00d1_6c50,
                0x00d1_1020,
                0x00d1_54a0,
            ];
            e.put_vtable(VTABLE, &slots);

            e.map(ROUTER, 0x20);
            e.map(BUMP_REGION, 0x2_0000);
            e.mem.set_u32(ROUTER, BUMP_REGION);
            e.mem.set_u32(ROUTER + 0xc, STACK_ALLOCATOR);
            e.mem.set_u32(ROUTER + 0x10, HEAP_ALLOCATOR);
            e.put_vtable(
                ALLOCATOR_VTABLES,
                &[
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_STACK_ALLOC,
                    FAKE_STACK_FREE,
                ],
            );

            e.map(STACK_ALLOCATOR, 8);
            e.map(HEAP_ALLOCATOR, 8);
            e.mem.set_u32(STACK_ALLOCATOR, ALLOCATOR_VTABLES);
            e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES);
            e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
            e.register(MEMORY_ROUTER, fake_router);
            e.register(ARRAY_GROW, fake_grow);
            e.register(ARRAY_RESERVE, fake_reserve);
            e.register(EASY_ALLOC, fake_easy_alloc);
            e.register(EASY_FREE, noop);
            e.register(BASE_CONSTRUCTOR, noop);
            e.register(BASE_DESTRUCTOR, noop);
            e.register(STATISTICS_ALLOCATED_SIZE, fake_allocated_size);
            e.register(STATISTICS_ADD_NORMAL_CHUNK, noop);
            e.register(RADIX_SORT_16, fake_radix_sort);
            e.register(FLOAT_TO_INT64, fake_float_to_int64);
            e.register(FAKE_STACK_ALLOC, fake_stack_alloc);
            e.register(FAKE_STACK_FREE, noop);
            e.register(FAKE_HEAP_NOOP, noop);
            e.register(FAKE_COLLECT, fake_collect);
            e.register(FAKE_STATISTICS, noop);

            let words: Vec<u32> = (0..10).collect();
            let array = word_array(e, &words);
            args![array, 2, 5].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn pair_of_handles_is_appended() {
        Diff::new(entry!(
            0x00d1_1bc0,
            sweep_ops::hkp3axissweep::pair_of_handles_is_appended(u32, u32, u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            put_f32s(e, QUANTISE_MAX, &[65532.0; 4]);
            put_f32s(e, QUANTISE_ADD, &[65536.0; 4]);
            put_f32s(e, QUANTISE_MAX_32, &[2147352576.0; 4]);
            put_f32s(e, QUANTISE_MIN_32, &[0.0; 4]);
            put_u32s(e, SIGN_MASK, &[0x8000_0000; 4]);
            put_f32s(e, ONES, &[1.0; 4]);
            put_f32s(e, SCALE_FLOAT, &[65532.0, 1.0 / 65532.0]);
            put_f32s(e, ZERO_FLOAT, &[0.0]);
            put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
            put_f32s(e, TEN_FLOAT, &[10.0]);
            put_f32s(e, ELEVEN_FLOAT, &[11.0]);
            put_f32s(e, UNIT_FLOAT, &[1.0]);
            put_f32s(e, NEG_TWO_FLOAT, &[-2.0]);
            put_f32s(e, TWO_FLOAT, &[2.0]);
            put_u32s(e, RUNNING_MIN_START, &[0x7f7f_ffee]);
            put_u32s(e, RUNNING_MAX_START, &[0xff7f_ffee]);
            e.map(HALF_DOUBLE, 8);
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.map(ELEVEN_DOUBLE, 8);
            e.mem.set_f64(ELEVEN_DOUBLE, 11.0);
            e.map(TINY_DOUBLE, 8);
            e.mem.set_f64(TINY_DOUBLE, 1.1920928955078125e-07);
            let slots: [u32; 30] = [
                0x00d1_a2d0,
                0x00c9_0350,
                0x00d1_19e0,
                0x00d1_0ac0,
                0x00d1_14e0,
                0x00d1_42b0,
                0x00d1_8400,
                0x00d1_4600,
                0x00d1_93e0,
                0x00d1_1620,
                0x00d1_2040,
                0x00d1_2b80,
                0x00d1_5fc0,
                0x00d1_0ff0,
                0x00d1_1fa0,
                0x00d1_19c0,
                0x00d1_0e10,
                0x00d1_4ef0,
                0x00d1_4100,
                0x00d1_1470,
                0x00d1_75f0,
                0x00d1_0f00,
                0x00d1_a2a0,
                0x00d1_6300,
                0x00d1_1630,
                0x00d1_5f10,
                0x00d1_59a0,
                0x00d1_6c50,
                0x00d1_1020,
                0x00d1_54a0,
            ];
            e.put_vtable(VTABLE, &slots);

            e.map(ROUTER, 0x20);
            e.map(BUMP_REGION, 0x2_0000);
            e.mem.set_u32(ROUTER, BUMP_REGION);
            e.mem.set_u32(ROUTER + 0xc, STACK_ALLOCATOR);
            e.mem.set_u32(ROUTER + 0x10, HEAP_ALLOCATOR);
            e.put_vtable(
                ALLOCATOR_VTABLES,
                &[
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_STACK_ALLOC,
                    FAKE_STACK_FREE,
                ],
            );

            e.map(STACK_ALLOCATOR, 8);
            e.map(HEAP_ALLOCATOR, 8);
            e.mem.set_u32(STACK_ALLOCATOR, ALLOCATOR_VTABLES);
            e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES);
            e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
            e.register(MEMORY_ROUTER, fake_router);
            e.register(ARRAY_GROW, fake_grow);
            e.register(ARRAY_RESERVE, fake_reserve);
            e.register(EASY_ALLOC, fake_easy_alloc);
            e.register(EASY_FREE, noop);
            e.register(BASE_CONSTRUCTOR, noop);
            e.register(BASE_DESTRUCTOR, noop);
            e.register(STATISTICS_ALLOCATED_SIZE, fake_allocated_size);
            e.register(STATISTICS_ADD_NORMAL_CHUNK, noop);
            e.register(RADIX_SORT_16, fake_radix_sort);
            e.register(FLOAT_TO_INT64, fake_float_to_int64);
            e.register(FAKE_STACK_ALLOC, fake_stack_alloc);
            e.register(FAKE_STACK_FREE, noop);
            e.register(FAKE_HEAP_NOOP, noop);
            e.register(FAKE_COLLECT, fake_collect);
            e.register(FAKE_STATISTICS, noop);

            let pairs = empty_array(e);
            let nodes = put_nodes(e, &[[0; 6], [0; 6]]);
            e.mem.set_u32(nodes + 0xc, 0x111);
            e.mem.set_u32(nodes + 0x1c, 0x222);
            args![nodes, nodes + 16, pairs].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn identical_twin_appends_the_same_pair() {
        Diff::new(entry!(
            0x00d1_1c10,
            sweep_ops::hkp3axissweep::identical_twin_appends_the_same_pair(u32, u32, u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            put_f32s(e, QUANTISE_MAX, &[65532.0; 4]);
            put_f32s(e, QUANTISE_ADD, &[65536.0; 4]);
            put_f32s(e, QUANTISE_MAX_32, &[2147352576.0; 4]);
            put_f32s(e, QUANTISE_MIN_32, &[0.0; 4]);
            put_u32s(e, SIGN_MASK, &[0x8000_0000; 4]);
            put_f32s(e, ONES, &[1.0; 4]);
            put_f32s(e, SCALE_FLOAT, &[65532.0, 1.0 / 65532.0]);
            put_f32s(e, ZERO_FLOAT, &[0.0]);
            put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
            put_f32s(e, TEN_FLOAT, &[10.0]);
            put_f32s(e, ELEVEN_FLOAT, &[11.0]);
            put_f32s(e, UNIT_FLOAT, &[1.0]);
            put_f32s(e, NEG_TWO_FLOAT, &[-2.0]);
            put_f32s(e, TWO_FLOAT, &[2.0]);
            put_u32s(e, RUNNING_MIN_START, &[0x7f7f_ffee]);
            put_u32s(e, RUNNING_MAX_START, &[0xff7f_ffee]);
            e.map(HALF_DOUBLE, 8);
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.map(ELEVEN_DOUBLE, 8);
            e.mem.set_f64(ELEVEN_DOUBLE, 11.0);
            e.map(TINY_DOUBLE, 8);
            e.mem.set_f64(TINY_DOUBLE, 1.1920928955078125e-07);
            let slots: [u32; 30] = [
                0x00d1_a2d0,
                0x00c9_0350,
                0x00d1_19e0,
                0x00d1_0ac0,
                0x00d1_14e0,
                0x00d1_42b0,
                0x00d1_8400,
                0x00d1_4600,
                0x00d1_93e0,
                0x00d1_1620,
                0x00d1_2040,
                0x00d1_2b80,
                0x00d1_5fc0,
                0x00d1_0ff0,
                0x00d1_1fa0,
                0x00d1_19c0,
                0x00d1_0e10,
                0x00d1_4ef0,
                0x00d1_4100,
                0x00d1_1470,
                0x00d1_75f0,
                0x00d1_0f00,
                0x00d1_a2a0,
                0x00d1_6300,
                0x00d1_1630,
                0x00d1_5f10,
                0x00d1_59a0,
                0x00d1_6c50,
                0x00d1_1020,
                0x00d1_54a0,
            ];
            e.put_vtable(VTABLE, &slots);

            e.map(ROUTER, 0x20);
            e.map(BUMP_REGION, 0x2_0000);
            e.mem.set_u32(ROUTER, BUMP_REGION);
            e.mem.set_u32(ROUTER + 0xc, STACK_ALLOCATOR);
            e.mem.set_u32(ROUTER + 0x10, HEAP_ALLOCATOR);
            e.put_vtable(
                ALLOCATOR_VTABLES,
                &[
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_STACK_ALLOC,
                    FAKE_STACK_FREE,
                ],
            );

            e.map(STACK_ALLOCATOR, 8);
            e.map(HEAP_ALLOCATOR, 8);
            e.mem.set_u32(STACK_ALLOCATOR, ALLOCATOR_VTABLES);
            e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES);
            e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
            e.register(MEMORY_ROUTER, fake_router);
            e.register(ARRAY_GROW, fake_grow);
            e.register(ARRAY_RESERVE, fake_reserve);
            e.register(EASY_ALLOC, fake_easy_alloc);
            e.register(EASY_FREE, noop);
            e.register(BASE_CONSTRUCTOR, noop);
            e.register(BASE_DESTRUCTOR, noop);
            e.register(STATISTICS_ALLOCATED_SIZE, fake_allocated_size);
            e.register(STATISTICS_ADD_NORMAL_CHUNK, noop);
            e.register(RADIX_SORT_16, fake_radix_sort);
            e.register(FLOAT_TO_INT64, fake_float_to_int64);
            e.register(FAKE_STACK_ALLOC, fake_stack_alloc);
            e.register(FAKE_STACK_FREE, noop);
            e.register(FAKE_HEAP_NOOP, noop);
            e.register(FAKE_COLLECT, fake_collect);
            e.register(FAKE_STATISTICS, noop);

            let pairs = empty_array(e);
            let nodes = put_nodes(e, &[[0; 6], [0; 6]]);
            e.mem.set_u32(nodes + 0xc, 0x111);
            e.mem.set_u32(nodes + 0x1c, 0x222);
            args![nodes, nodes + 16, pairs].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn new_overlap_is_a_pair_or_a_marker_entry() {
        Diff::new(entry!(
            0x00d1_1c60,
            sweep_ops::hkp3axissweep::new_overlap_is_a_pair_or_a_marker_entry(
                u32, u32, u16, u32, u32
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            put_f32s(e, QUANTISE_MAX, &[65532.0; 4]);
            put_f32s(e, QUANTISE_ADD, &[65536.0; 4]);
            put_f32s(e, QUANTISE_MAX_32, &[2147352576.0; 4]);
            put_f32s(e, QUANTISE_MIN_32, &[0.0; 4]);
            put_u32s(e, SIGN_MASK, &[0x8000_0000; 4]);
            put_f32s(e, ONES, &[1.0; 4]);
            put_f32s(e, SCALE_FLOAT, &[65532.0, 1.0 / 65532.0]);
            put_f32s(e, ZERO_FLOAT, &[0.0]);
            put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
            put_f32s(e, TEN_FLOAT, &[10.0]);
            put_f32s(e, ELEVEN_FLOAT, &[11.0]);
            put_f32s(e, UNIT_FLOAT, &[1.0]);
            put_f32s(e, NEG_TWO_FLOAT, &[-2.0]);
            put_f32s(e, TWO_FLOAT, &[2.0]);
            put_u32s(e, RUNNING_MIN_START, &[0x7f7f_ffee]);
            put_u32s(e, RUNNING_MAX_START, &[0xff7f_ffee]);
            e.map(HALF_DOUBLE, 8);
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.map(ELEVEN_DOUBLE, 8);
            e.mem.set_f64(ELEVEN_DOUBLE, 11.0);
            e.map(TINY_DOUBLE, 8);
            e.mem.set_f64(TINY_DOUBLE, 1.1920928955078125e-07);
            let slots: [u32; 30] = [
                0x00d1_a2d0,
                0x00c9_0350,
                0x00d1_19e0,
                0x00d1_0ac0,
                0x00d1_14e0,
                0x00d1_42b0,
                0x00d1_8400,
                0x00d1_4600,
                0x00d1_93e0,
                0x00d1_1620,
                0x00d1_2040,
                0x00d1_2b80,
                0x00d1_5fc0,
                0x00d1_0ff0,
                0x00d1_1fa0,
                0x00d1_19c0,
                0x00d1_0e10,
                0x00d1_4ef0,
                0x00d1_4100,
                0x00d1_1470,
                0x00d1_75f0,
                0x00d1_0f00,
                0x00d1_a2a0,
                0x00d1_6300,
                0x00d1_1630,
                0x00d1_5f10,
                0x00d1_59a0,
                0x00d1_6c50,
                0x00d1_1020,
                0x00d1_54a0,
            ];
            e.put_vtable(VTABLE, &slots);

            e.map(ROUTER, 0x20);
            e.map(BUMP_REGION, 0x2_0000);
            e.mem.set_u32(ROUTER, BUMP_REGION);
            e.mem.set_u32(ROUTER + 0xc, STACK_ALLOCATOR);
            e.mem.set_u32(ROUTER + 0x10, HEAP_ALLOCATOR);
            e.put_vtable(
                ALLOCATOR_VTABLES,
                &[
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_STACK_ALLOC,
                    FAKE_STACK_FREE,
                ],
            );

            e.map(STACK_ALLOCATOR, 8);
            e.map(HEAP_ALLOCATOR, 8);
            e.mem.set_u32(STACK_ALLOCATOR, ALLOCATOR_VTABLES);
            e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES);
            e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
            e.register(MEMORY_ROUTER, fake_router);
            e.register(ARRAY_GROW, fake_grow);
            e.register(ARRAY_RESERVE, fake_reserve);
            e.register(EASY_ALLOC, fake_easy_alloc);
            e.register(EASY_FREE, noop);
            e.register(BASE_CONSTRUCTOR, noop);
            e.register(BASE_DESTRUCTOR, noop);
            e.register(STATISTICS_ALLOCATED_SIZE, fake_allocated_size);
            e.register(STATISTICS_ADD_NORMAL_CHUNK, noop);
            e.register(RADIX_SORT_16, fake_radix_sort);
            e.register(FLOAT_TO_INT64, fake_float_to_int64);
            e.register(FAKE_STACK_ALLOC, fake_stack_alloc);
            e.register(FAKE_STACK_FREE, noop);
            e.register(FAKE_HEAP_NOOP, noop);
            e.register(FAKE_COLLECT, fake_collect);
            e.register(FAKE_STATISTICS, noop);

            let pairs = empty_array(e);
            let markers = e.mem.alloc(0x40);
            let nodes = put_nodes(e, &[[0; 6], [0; 6]]);
            e.mem.set_u32(nodes + 0xc, 0x111);
            e.mem.set_u32(nodes + 0x1c, 0x222);
            args![markers, nodes, 9, nodes + 16, pairs].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn ended_overlap_is_a_pair_or_leaves_the_marker() {
        Diff::new(entry!(
            0x00d1_1d00,
            sweep_ops::hkp3axissweep::ended_overlap_is_a_pair_or_leaves_the_marker(
                u32, u32, u16, u32, u32
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            put_f32s(e, QUANTISE_MAX, &[65532.0; 4]);
            put_f32s(e, QUANTISE_ADD, &[65536.0; 4]);
            put_f32s(e, QUANTISE_MAX_32, &[2147352576.0; 4]);
            put_f32s(e, QUANTISE_MIN_32, &[0.0; 4]);
            put_u32s(e, SIGN_MASK, &[0x8000_0000; 4]);
            put_f32s(e, ONES, &[1.0; 4]);
            put_f32s(e, SCALE_FLOAT, &[65532.0, 1.0 / 65532.0]);
            put_f32s(e, ZERO_FLOAT, &[0.0]);
            put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
            put_f32s(e, TEN_FLOAT, &[10.0]);
            put_f32s(e, ELEVEN_FLOAT, &[11.0]);
            put_f32s(e, UNIT_FLOAT, &[1.0]);
            put_f32s(e, NEG_TWO_FLOAT, &[-2.0]);
            put_f32s(e, TWO_FLOAT, &[2.0]);
            put_u32s(e, RUNNING_MIN_START, &[0x7f7f_ffee]);
            put_u32s(e, RUNNING_MAX_START, &[0xff7f_ffee]);
            e.map(HALF_DOUBLE, 8);
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.map(ELEVEN_DOUBLE, 8);
            e.mem.set_f64(ELEVEN_DOUBLE, 11.0);
            e.map(TINY_DOUBLE, 8);
            e.mem.set_f64(TINY_DOUBLE, 1.1920928955078125e-07);
            let slots: [u32; 30] = [
                0x00d1_a2d0,
                0x00c9_0350,
                0x00d1_19e0,
                0x00d1_0ac0,
                0x00d1_14e0,
                0x00d1_42b0,
                0x00d1_8400,
                0x00d1_4600,
                0x00d1_93e0,
                0x00d1_1620,
                0x00d1_2040,
                0x00d1_2b80,
                0x00d1_5fc0,
                0x00d1_0ff0,
                0x00d1_1fa0,
                0x00d1_19c0,
                0x00d1_0e10,
                0x00d1_4ef0,
                0x00d1_4100,
                0x00d1_1470,
                0x00d1_75f0,
                0x00d1_0f00,
                0x00d1_a2a0,
                0x00d1_6300,
                0x00d1_1630,
                0x00d1_5f10,
                0x00d1_59a0,
                0x00d1_6c50,
                0x00d1_1020,
                0x00d1_54a0,
            ];
            e.put_vtable(VTABLE, &slots);

            e.map(ROUTER, 0x20);
            e.map(BUMP_REGION, 0x2_0000);
            e.mem.set_u32(ROUTER, BUMP_REGION);
            e.mem.set_u32(ROUTER + 0xc, STACK_ALLOCATOR);
            e.mem.set_u32(ROUTER + 0x10, HEAP_ALLOCATOR);
            e.put_vtable(
                ALLOCATOR_VTABLES,
                &[
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_STACK_ALLOC,
                    FAKE_STACK_FREE,
                ],
            );

            e.map(STACK_ALLOCATOR, 8);
            e.map(HEAP_ALLOCATOR, 8);
            e.mem.set_u32(STACK_ALLOCATOR, ALLOCATOR_VTABLES);
            e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES);
            e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
            e.register(MEMORY_ROUTER, fake_router);
            e.register(ARRAY_GROW, fake_grow);
            e.register(ARRAY_RESERVE, fake_reserve);
            e.register(EASY_ALLOC, fake_easy_alloc);
            e.register(EASY_FREE, noop);
            e.register(BASE_CONSTRUCTOR, noop);
            e.register(BASE_DESTRUCTOR, noop);
            e.register(STATISTICS_ALLOCATED_SIZE, fake_allocated_size);
            e.register(STATISTICS_ADD_NORMAL_CHUNK, noop);
            e.register(RADIX_SORT_16, fake_radix_sort);
            e.register(FLOAT_TO_INT64, fake_float_to_int64);
            e.register(FAKE_STACK_ALLOC, fake_stack_alloc);
            e.register(FAKE_STACK_FREE, noop);
            e.register(FAKE_HEAP_NOOP, noop);
            e.register(FAKE_COLLECT, fake_collect);
            e.register(FAKE_STATISTICS, noop);

            let pairs = empty_array(e);
            let markers = e.mem.alloc(0x40);
            let nodes = put_nodes(e, &[[0; 6], [0; 6]]);
            e.mem.set_u32(nodes + 0xc, 0x111);
            e.mem.set_u32(nodes + 0x1c, 0x222);
            args![markers, nodes, 9, nodes + 16, pairs].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_bp_axis_insert() {
        Diff::new(entry!(
            0x00d1_1da0,
            sweep_ops::hkp3axissweep::hkp_bp_axis_insert(u32, u32, u32, u16, u16, u32, u32)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            put_f32s(e, QUANTISE_MAX, &[65532.0; 4]);
            put_f32s(e, QUANTISE_ADD, &[65536.0; 4]);
            put_f32s(e, QUANTISE_MAX_32, &[2147352576.0; 4]);
            put_f32s(e, QUANTISE_MIN_32, &[0.0; 4]);
            put_u32s(e, SIGN_MASK, &[0x8000_0000; 4]);
            put_f32s(e, ONES, &[1.0; 4]);
            put_f32s(e, SCALE_FLOAT, &[65532.0, 1.0 / 65532.0]);
            put_f32s(e, ZERO_FLOAT, &[0.0]);
            put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
            put_f32s(e, TEN_FLOAT, &[10.0]);
            put_f32s(e, ELEVEN_FLOAT, &[11.0]);
            put_f32s(e, UNIT_FLOAT, &[1.0]);
            put_f32s(e, NEG_TWO_FLOAT, &[-2.0]);
            put_f32s(e, TWO_FLOAT, &[2.0]);
            put_u32s(e, RUNNING_MIN_START, &[0x7f7f_ffee]);
            put_u32s(e, RUNNING_MAX_START, &[0xff7f_ffee]);
            e.map(HALF_DOUBLE, 8);
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.map(ELEVEN_DOUBLE, 8);
            e.mem.set_f64(ELEVEN_DOUBLE, 11.0);
            e.map(TINY_DOUBLE, 8);
            e.mem.set_f64(TINY_DOUBLE, 1.1920928955078125e-07);
            let slots: [u32; 30] = [
                0x00d1_a2d0,
                0x00c9_0350,
                0x00d1_19e0,
                0x00d1_0ac0,
                0x00d1_14e0,
                0x00d1_42b0,
                0x00d1_8400,
                0x00d1_4600,
                0x00d1_93e0,
                0x00d1_1620,
                0x00d1_2040,
                0x00d1_2b80,
                0x00d1_5fc0,
                0x00d1_0ff0,
                0x00d1_1fa0,
                0x00d1_19c0,
                0x00d1_0e10,
                0x00d1_4ef0,
                0x00d1_4100,
                0x00d1_1470,
                0x00d1_75f0,
                0x00d1_0f00,
                0x00d1_a2a0,
                0x00d1_6300,
                0x00d1_1630,
                0x00d1_5f10,
                0x00d1_59a0,
                0x00d1_6c50,
                0x00d1_1020,
                0x00d1_54a0,
            ];
            e.put_vtable(VTABLE, &slots);

            e.map(ROUTER, 0x20);
            e.map(BUMP_REGION, 0x2_0000);
            e.mem.set_u32(ROUTER, BUMP_REGION);
            e.mem.set_u32(ROUTER + 0xc, STACK_ALLOCATOR);
            e.mem.set_u32(ROUTER + 0x10, HEAP_ALLOCATOR);
            e.put_vtable(
                ALLOCATOR_VTABLES,
                &[
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_STACK_ALLOC,
                    FAKE_STACK_FREE,
                ],
            );

            e.map(STACK_ALLOCATOR, 8);
            e.map(HEAP_ALLOCATOR, 8);
            e.mem.set_u32(STACK_ALLOCATOR, ALLOCATOR_VTABLES);
            e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES);
            e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
            e.register(MEMORY_ROUTER, fake_router);
            e.register(ARRAY_GROW, fake_grow);
            e.register(ARRAY_RESERVE, fake_reserve);
            e.register(EASY_ALLOC, fake_easy_alloc);
            e.register(EASY_FREE, noop);
            e.register(BASE_CONSTRUCTOR, noop);
            e.register(BASE_DESTRUCTOR, noop);
            e.register(STATISTICS_ALLOCATED_SIZE, fake_allocated_size);
            e.register(STATISTICS_ADD_NORMAL_CHUNK, noop);
            e.register(RADIX_SORT_16, fake_radix_sort);
            e.register(FLOAT_TO_INT64, fake_float_to_int64);
            e.register(FAKE_STACK_ALLOC, fake_stack_alloc);
            e.register(FAKE_STACK_FREE, noop);
            e.register(FAKE_HEAP_NOOP, noop);
            e.register(FAKE_COLLECT, fake_collect);
            e.register(FAKE_STATISTICS, noop);

            let array = word_array(e, &[0, ep(0x20, 1), ep(0x40, 2), 0xfffd]);
            let out = e.mem.alloc(8);
            args![array, 0, 9, 0x30, 0x50, out, out + 4].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_bp_axis_insert_tail() {
        Diff::new(entry!(0x00d1_1e80, sweep_ops::hkp3axissweep::hkp_bp_axis_insert_tail(u32, u32, u32, u32, i32) -> i32)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        put_f32s(e, QUANTISE_MAX, &[65532.0; 4]);
        put_f32s(e, QUANTISE_ADD, &[65536.0; 4]);
        put_f32s(e, QUANTISE_MAX_32, &[2147352576.0; 4]);
        put_f32s(e, QUANTISE_MIN_32, &[0.0; 4]);
        put_u32s(e, SIGN_MASK, &[0x8000_0000; 4]);
        put_f32s(e, ONES, &[1.0; 4]);
        put_f32s(e, SCALE_FLOAT, &[65532.0, 1.0 / 65532.0]);
        put_f32s(e, ZERO_FLOAT, &[0.0]);
        put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
        put_f32s(e, TEN_FLOAT, &[10.0]);
        put_f32s(e, ELEVEN_FLOAT, &[11.0]);
        put_f32s(e, UNIT_FLOAT, &[1.0]);
        put_f32s(e, NEG_TWO_FLOAT, &[-2.0]);
        put_f32s(e, TWO_FLOAT, &[2.0]);
        put_u32s(e, RUNNING_MIN_START, &[0x7f7f_ffee]);
        put_u32s(e, RUNNING_MAX_START, &[0xff7f_ffee]);
        e.map(HALF_DOUBLE, 8);
        e.mem.set_f64(HALF_DOUBLE, 0.5);
        e.map(ELEVEN_DOUBLE, 8);
        e.mem.set_f64(ELEVEN_DOUBLE, 11.0);
        e.map(TINY_DOUBLE, 8);
        e.mem.set_f64(TINY_DOUBLE, 1.1920928955078125e-07);
        let slots: [u32; 30] = [
            0x00d1_a2d0,
            0x00c9_0350,
            0x00d1_19e0,
            0x00d1_0ac0,
            0x00d1_14e0,
            0x00d1_42b0,
            0x00d1_8400,
            0x00d1_4600,
            0x00d1_93e0,
            0x00d1_1620,
            0x00d1_2040,
            0x00d1_2b80,
            0x00d1_5fc0,
            0x00d1_0ff0,
            0x00d1_1fa0,
            0x00d1_19c0,
            0x00d1_0e10,
            0x00d1_4ef0,
            0x00d1_4100,
            0x00d1_1470,
            0x00d1_75f0,
            0x00d1_0f00,
            0x00d1_a2a0,
            0x00d1_6300,
            0x00d1_1630,
            0x00d1_5f10,
            0x00d1_59a0,
            0x00d1_6c50,
            0x00d1_1020,
            0x00d1_54a0,
        ];
        e.put_vtable(VTABLE, &slots);

        e.map(ROUTER, 0x20);
        e.map(BUMP_REGION, 0x2_0000);
        e.mem.set_u32(ROUTER, BUMP_REGION);
        e.mem.set_u32(ROUTER + 0xc, STACK_ALLOCATOR);
        e.mem.set_u32(ROUTER + 0x10, HEAP_ALLOCATOR);
        e.put_vtable(
            ALLOCATOR_VTABLES,
            &[
                FAKE_HEAP_NOOP,
                FAKE_HEAP_NOOP,
                FAKE_HEAP_NOOP,
                FAKE_STACK_ALLOC,
                FAKE_STACK_FREE,
            ],
        );

        e.map(STACK_ALLOCATOR, 8);
        e.map(HEAP_ALLOCATOR, 8);
        e.mem.set_u32(STACK_ALLOCATOR, ALLOCATOR_VTABLES);
        e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES);
        e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
        e.register(MEMORY_ROUTER, fake_router);
        e.register(ARRAY_GROW, fake_grow);
        e.register(ARRAY_RESERVE, fake_reserve);
        e.register(EASY_ALLOC, fake_easy_alloc);
        e.register(EASY_FREE, noop);
        e.register(BASE_CONSTRUCTOR, noop);
        e.register(BASE_DESTRUCTOR, noop);
        e.register(STATISTICS_ALLOCATED_SIZE, fake_allocated_size);
        e.register(STATISTICS_ADD_NORMAL_CHUNK, noop);
        e.register(RADIX_SORT_16, fake_radix_sort);
        e.register(FLOAT_TO_INT64, fake_float_to_int64);
        e.register(FAKE_STACK_ALLOC, fake_stack_alloc);
        e.register(FAKE_STACK_FREE, noop);
        e.register(FAKE_HEAP_NOOP, noop);
        e.register(FAKE_COLLECT, fake_collect);
        e.register(FAKE_STATISTICS, noop);

        let nodes = put_nodes(e, &[[0; 6]; 4]);
        let array = word_array(e, &[0, ep(0x10, 1), ep(0x20, 2), ep(0x30, 3), 0xfffd]);
        let new = word_array(e, &[ep(0x15, 7), ep(0x25, 7)]);
        let new_data = e.mem.u32(new);
args![array, nodes, 0, new_data, 2].to_vec()
}).run().assert_same();
    }

    #[test]
    fn collide_1_axis_one_list() {
        Diff::new(entry!(
            0x00d1_38a0,
            sweep_ops::hkp3axissweep::collide_1_axis_one_list(u32, u32, i32, u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            put_f32s(e, QUANTISE_MAX, &[65532.0; 4]);
            put_f32s(e, QUANTISE_ADD, &[65536.0; 4]);
            put_f32s(e, QUANTISE_MAX_32, &[2147352576.0; 4]);
            put_f32s(e, QUANTISE_MIN_32, &[0.0; 4]);
            put_u32s(e, SIGN_MASK, &[0x8000_0000; 4]);
            put_f32s(e, ONES, &[1.0; 4]);
            put_f32s(e, SCALE_FLOAT, &[65532.0, 1.0 / 65532.0]);
            put_f32s(e, ZERO_FLOAT, &[0.0]);
            put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
            put_f32s(e, TEN_FLOAT, &[10.0]);
            put_f32s(e, ELEVEN_FLOAT, &[11.0]);
            put_f32s(e, UNIT_FLOAT, &[1.0]);
            put_f32s(e, NEG_TWO_FLOAT, &[-2.0]);
            put_f32s(e, TWO_FLOAT, &[2.0]);
            put_u32s(e, RUNNING_MIN_START, &[0x7f7f_ffee]);
            put_u32s(e, RUNNING_MAX_START, &[0xff7f_ffee]);
            e.map(HALF_DOUBLE, 8);
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.map(ELEVEN_DOUBLE, 8);
            e.mem.set_f64(ELEVEN_DOUBLE, 11.0);
            e.map(TINY_DOUBLE, 8);
            e.mem.set_f64(TINY_DOUBLE, 1.1920928955078125e-07);
            let slots: [u32; 30] = [
                0x00d1_a2d0,
                0x00c9_0350,
                0x00d1_19e0,
                0x00d1_0ac0,
                0x00d1_14e0,
                0x00d1_42b0,
                0x00d1_8400,
                0x00d1_4600,
                0x00d1_93e0,
                0x00d1_1620,
                0x00d1_2040,
                0x00d1_2b80,
                0x00d1_5fc0,
                0x00d1_0ff0,
                0x00d1_1fa0,
                0x00d1_19c0,
                0x00d1_0e10,
                0x00d1_4ef0,
                0x00d1_4100,
                0x00d1_1470,
                0x00d1_75f0,
                0x00d1_0f00,
                0x00d1_a2a0,
                0x00d1_6300,
                0x00d1_1630,
                0x00d1_5f10,
                0x00d1_59a0,
                0x00d1_6c50,
                0x00d1_1020,
                0x00d1_54a0,
            ];
            e.put_vtable(VTABLE, &slots);

            e.map(ROUTER, 0x20);
            e.map(BUMP_REGION, 0x2_0000);
            e.mem.set_u32(ROUTER, BUMP_REGION);
            e.mem.set_u32(ROUTER + 0xc, STACK_ALLOCATOR);
            e.mem.set_u32(ROUTER + 0x10, HEAP_ALLOCATOR);
            e.put_vtable(
                ALLOCATOR_VTABLES,
                &[
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_STACK_ALLOC,
                    FAKE_STACK_FREE,
                ],
            );

            e.map(STACK_ALLOCATOR, 8);
            e.map(HEAP_ALLOCATOR, 8);
            e.mem.set_u32(STACK_ALLOCATOR, ALLOCATOR_VTABLES);
            e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES);
            e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
            e.register(MEMORY_ROUTER, fake_router);
            e.register(ARRAY_GROW, fake_grow);
            e.register(ARRAY_RESERVE, fake_reserve);
            e.register(EASY_ALLOC, fake_easy_alloc);
            e.register(EASY_FREE, noop);
            e.register(BASE_CONSTRUCTOR, noop);
            e.register(BASE_DESTRUCTOR, noop);
            e.register(STATISTICS_ALLOCATED_SIZE, fake_allocated_size);
            e.register(STATISTICS_ADD_NORMAL_CHUNK, noop);
            e.register(RADIX_SORT_16, fake_radix_sort);
            e.register(FLOAT_TO_INT64, fake_float_to_int64);
            e.register(FAKE_STACK_ALLOC, fake_stack_alloc);
            e.register(FAKE_STACK_FREE, noop);
            e.register(FAKE_HEAP_NOOP, noop);
            e.register(FAKE_COLLECT, fake_collect);
            e.register(FAKE_STATISTICS, noop);

            let (h1, h2, h3) = (handle_of(e, 4), handle_of(e, 5), handle_of(e, 6));
            let list = records(e, &[(10, 30, h1), (20, 25, h2), (35, 40, h3)]);
            let pairs = empty_array(e);
            args![0, list, 3, pairs].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_3_axis_sweep() {
        Diff::new(entry!(
            0x00d1_3bd0,
            sweep_ops::hkp3axissweep::hkp_3_axis_sweep(
                Ptr<Hkp3AxisSweep>,
                u32,
                u32,
                i32,
            ) -> Ptr<Hkp3AxisSweep>
        ))
        .goes_by_address(&[0x00d9_7010, 0x00c8_5750, 0x00c9_08c0, 0x00c8_5690])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            put_f32s(e, QUANTISE_MAX, &[65532.0; 4]);
            put_f32s(e, QUANTISE_ADD, &[65536.0; 4]);
            put_f32s(e, QUANTISE_MAX_32, &[2147352576.0; 4]);
            put_f32s(e, QUANTISE_MIN_32, &[0.0; 4]);
            put_u32s(e, SIGN_MASK, &[0x8000_0000; 4]);
            put_f32s(e, ONES, &[1.0; 4]);
            put_f32s(e, SCALE_FLOAT, &[65532.0, 1.0 / 65532.0]);
            put_f32s(e, ZERO_FLOAT, &[0.0]);
            put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
            put_f32s(e, TEN_FLOAT, &[10.0]);
            put_f32s(e, ELEVEN_FLOAT, &[11.0]);
            put_f32s(e, UNIT_FLOAT, &[1.0]);
            put_f32s(e, NEG_TWO_FLOAT, &[-2.0]);
            put_f32s(e, TWO_FLOAT, &[2.0]);
            put_u32s(e, RUNNING_MIN_START, &[0x7f7f_ffee]);
            put_u32s(e, RUNNING_MAX_START, &[0xff7f_ffee]);
            e.map(HALF_DOUBLE, 8);
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.map(ELEVEN_DOUBLE, 8);
            e.mem.set_f64(ELEVEN_DOUBLE, 11.0);
            e.map(TINY_DOUBLE, 8);
            e.mem.set_f64(TINY_DOUBLE, 1.1920928955078125e-07);
            let slots: [u32; 30] = [
                0x00d1_a2d0,
                0x00c9_0350,
                0x00d1_19e0,
                0x00d1_0ac0,
                0x00d1_14e0,
                0x00d1_42b0,
                0x00d1_8400,
                0x00d1_4600,
                0x00d1_93e0,
                0x00d1_1620,
                0x00d1_2040,
                0x00d1_2b80,
                0x00d1_5fc0,
                0x00d1_0ff0,
                0x00d1_1fa0,
                0x00d1_19c0,
                0x00d1_0e10,
                0x00d1_4ef0,
                0x00d1_4100,
                0x00d1_1470,
                0x00d1_75f0,
                0x00d1_0f00,
                0x00d1_a2a0,
                0x00d1_6300,
                0x00d1_1630,
                0x00d1_5f10,
                0x00d1_59a0,
                0x00d1_6c50,
                0x00d1_1020,
                0x00d1_54a0,
            ];
            e.put_vtable(VTABLE, &slots);

            e.map(ROUTER, 0x20);
            e.map(BUMP_REGION, 0x2_0000);
            e.mem.set_u32(ROUTER, BUMP_REGION);
            e.mem.set_u32(ROUTER + 0xc, STACK_ALLOCATOR);
            e.mem.set_u32(ROUTER + 0x10, HEAP_ALLOCATOR);
            e.put_vtable(
                ALLOCATOR_VTABLES,
                &[
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_STACK_ALLOC,
                    FAKE_STACK_FREE,
                ],
            );

            e.map(STACK_ALLOCATOR, 8);
            e.map(HEAP_ALLOCATOR, 8);
            e.mem.set_u32(STACK_ALLOCATOR, ALLOCATOR_VTABLES);
            e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES);
            e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
            e.register(MEMORY_ROUTER, fake_router);
            e.register(ARRAY_GROW, fake_grow);
            e.register(ARRAY_RESERVE, fake_reserve);
            e.register(EASY_ALLOC, fake_easy_alloc);
            e.register(EASY_FREE, noop);
            e.register(BASE_CONSTRUCTOR, noop);
            e.register(BASE_DESTRUCTOR, noop);
            e.register(STATISTICS_ALLOCATED_SIZE, fake_allocated_size);
            e.register(STATISTICS_ADD_NORMAL_CHUNK, noop);
            e.register(RADIX_SORT_16, fake_radix_sort);
            e.register(FLOAT_TO_INT64, fake_float_to_int64);
            e.register(FAKE_STACK_ALLOC, fake_stack_alloc);
            e.register(FAKE_STACK_FREE, noop);
            e.register(FAKE_HEAP_NOOP, noop);
            e.register(FAKE_COLLECT, fake_collect);
            e.register(FAKE_STATISTICS, noop);

            let this = e.new_object::<Hkp3AxisSweep>();
            let min = vec_at(e, [-100.0, -50.0, -25.0, 0.0]);
            let max = vec_at(e, [100.0, 50.0, 25.0, 0.0]);

            args![this, min, max, 4].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn creation_function_allocates_and_constructs() {
        Diff::new(entry!(0x00d1_82a0, sweep_ops::hkp3axissweep::creation_function_allocates_and_constructs(u32, u32, i32) -> Ptr<Hkp3AxisSweep>)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        put_f32s(e, QUANTISE_MAX, &[65532.0; 4]);
        put_f32s(e, QUANTISE_ADD, &[65536.0; 4]);
        put_f32s(e, QUANTISE_MAX_32, &[2147352576.0; 4]);
        put_f32s(e, QUANTISE_MIN_32, &[0.0; 4]);
        put_u32s(e, SIGN_MASK, &[0x8000_0000; 4]);
        put_f32s(e, ONES, &[1.0; 4]);
        put_f32s(e, SCALE_FLOAT, &[65532.0, 1.0 / 65532.0]);
        put_f32s(e, ZERO_FLOAT, &[0.0]);
        put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
        put_f32s(e, TEN_FLOAT, &[10.0]);
        put_f32s(e, ELEVEN_FLOAT, &[11.0]);
        put_f32s(e, UNIT_FLOAT, &[1.0]);
        put_f32s(e, NEG_TWO_FLOAT, &[-2.0]);
        put_f32s(e, TWO_FLOAT, &[2.0]);
        put_u32s(e, RUNNING_MIN_START, &[0x7f7f_ffee]);
        put_u32s(e, RUNNING_MAX_START, &[0xff7f_ffee]);
        e.map(HALF_DOUBLE, 8);
        e.mem.set_f64(HALF_DOUBLE, 0.5);
        e.map(ELEVEN_DOUBLE, 8);
        e.mem.set_f64(ELEVEN_DOUBLE, 11.0);
        e.map(TINY_DOUBLE, 8);
        e.mem.set_f64(TINY_DOUBLE, 1.1920928955078125e-07);
        let slots: [u32; 30] = [
            0x00d1_a2d0,
            0x00c9_0350,
            0x00d1_19e0,
            0x00d1_0ac0,
            0x00d1_14e0,
            0x00d1_42b0,
            0x00d1_8400,
            0x00d1_4600,
            0x00d1_93e0,
            0x00d1_1620,
            0x00d1_2040,
            0x00d1_2b80,
            0x00d1_5fc0,
            0x00d1_0ff0,
            0x00d1_1fa0,
            0x00d1_19c0,
            0x00d1_0e10,
            0x00d1_4ef0,
            0x00d1_4100,
            0x00d1_1470,
            0x00d1_75f0,
            0x00d1_0f00,
            0x00d1_a2a0,
            0x00d1_6300,
            0x00d1_1630,
            0x00d1_5f10,
            0x00d1_59a0,
            0x00d1_6c50,
            0x00d1_1020,
            0x00d1_54a0,
        ];
        e.put_vtable(VTABLE, &slots);

        e.map(ROUTER, 0x20);
        e.map(BUMP_REGION, 0x2_0000);
        e.mem.set_u32(ROUTER, BUMP_REGION);
        e.mem.set_u32(ROUTER + 0xc, STACK_ALLOCATOR);
        e.mem.set_u32(ROUTER + 0x10, HEAP_ALLOCATOR);
        e.put_vtable(
            ALLOCATOR_VTABLES,
            &[
                FAKE_HEAP_NOOP,
                FAKE_HEAP_NOOP,
                FAKE_HEAP_NOOP,
                FAKE_STACK_ALLOC,
                FAKE_STACK_FREE,
            ],
        );

        e.map(STACK_ALLOCATOR, 8);
        e.map(HEAP_ALLOCATOR, 8);
        e.mem.set_u32(STACK_ALLOCATOR, ALLOCATOR_VTABLES);
        e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES);
        e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
        e.register(MEMORY_ROUTER, fake_router);
        e.register(ARRAY_GROW, fake_grow);
        e.register(ARRAY_RESERVE, fake_reserve);
        e.register(EASY_ALLOC, fake_easy_alloc);
        e.register(EASY_FREE, noop);
        e.register(BASE_CONSTRUCTOR, noop);
        e.register(BASE_DESTRUCTOR, noop);
        e.register(STATISTICS_ALLOCATED_SIZE, fake_allocated_size);
        e.register(STATISTICS_ADD_NORMAL_CHUNK, noop);
        e.register(RADIX_SORT_16, fake_radix_sort);
        e.register(FLOAT_TO_INT64, fake_float_to_int64);
        e.register(FAKE_STACK_ALLOC, fake_stack_alloc);
        e.register(FAKE_STACK_FREE, noop);
        e.register(FAKE_HEAP_NOOP, noop);
        e.register(FAKE_COLLECT, fake_collect);
        e.register(FAKE_STATISTICS, noop);

        let min = vec_at(e, [-10.0, -10.0, -10.0, 0.0]);
        let max = vec_at(e, [10.0, 10.0, 10.0, 0.0]);
        e.register(HEAP_ALLOC_FN, |e, _a| {

            e.mem.alloc(0xe0).into_ret()
        });
        e.put_vtable(
            ALLOCATOR_VTABLES + 0x100,
            &[
                FAKE_HEAP_NOOP,
                HEAP_ALLOC_FN,
                FAKE_HEAP_NOOP,
                FAKE_STACK_ALLOC,
                FAKE_STACK_FREE,
            ],
        );
        e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES + 0x100);
args![min, max, 2].to_vec()
}).run().assert_same();
    }

    #[test]
    fn index_of_the_smallest_of_three_floats() {
        Diff::new(entry!(0x00d1_9d10, sweep_ops::hkp3axissweep::index_of_the_smallest_of_three_floats(u32, u32) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        put_f32s(e, QUANTISE_MAX, &[65532.0; 4]);
        put_f32s(e, QUANTISE_ADD, &[65536.0; 4]);
        put_f32s(e, QUANTISE_MAX_32, &[2147352576.0; 4]);
        put_f32s(e, QUANTISE_MIN_32, &[0.0; 4]);
        put_u32s(e, SIGN_MASK, &[0x8000_0000; 4]);
        put_f32s(e, ONES, &[1.0; 4]);
        put_f32s(e, SCALE_FLOAT, &[65532.0, 1.0 / 65532.0]);
        put_f32s(e, ZERO_FLOAT, &[0.0]);
        put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
        put_f32s(e, TEN_FLOAT, &[10.0]);
        put_f32s(e, ELEVEN_FLOAT, &[11.0]);
        put_f32s(e, UNIT_FLOAT, &[1.0]);
        put_f32s(e, NEG_TWO_FLOAT, &[-2.0]);
        put_f32s(e, TWO_FLOAT, &[2.0]);
        put_u32s(e, RUNNING_MIN_START, &[0x7f7f_ffee]);
        put_u32s(e, RUNNING_MAX_START, &[0xff7f_ffee]);
        e.map(HALF_DOUBLE, 8);
        e.mem.set_f64(HALF_DOUBLE, 0.5);
        e.map(ELEVEN_DOUBLE, 8);
        e.mem.set_f64(ELEVEN_DOUBLE, 11.0);
        e.map(TINY_DOUBLE, 8);
        e.mem.set_f64(TINY_DOUBLE, 1.1920928955078125e-07);
        let slots: [u32; 30] = [
            0x00d1_a2d0,
            0x00c9_0350,
            0x00d1_19e0,
            0x00d1_0ac0,
            0x00d1_14e0,
            0x00d1_42b0,
            0x00d1_8400,
            0x00d1_4600,
            0x00d1_93e0,
            0x00d1_1620,
            0x00d1_2040,
            0x00d1_2b80,
            0x00d1_5fc0,
            0x00d1_0ff0,
            0x00d1_1fa0,
            0x00d1_19c0,
            0x00d1_0e10,
            0x00d1_4ef0,
            0x00d1_4100,
            0x00d1_1470,
            0x00d1_75f0,
            0x00d1_0f00,
            0x00d1_a2a0,
            0x00d1_6300,
            0x00d1_1630,
            0x00d1_5f10,
            0x00d1_59a0,
            0x00d1_6c50,
            0x00d1_1020,
            0x00d1_54a0,
        ];
        e.put_vtable(VTABLE, &slots);

        e.map(ROUTER, 0x20);
        e.map(BUMP_REGION, 0x2_0000);
        e.mem.set_u32(ROUTER, BUMP_REGION);
        e.mem.set_u32(ROUTER + 0xc, STACK_ALLOCATOR);
        e.mem.set_u32(ROUTER + 0x10, HEAP_ALLOCATOR);
        e.put_vtable(
            ALLOCATOR_VTABLES,
            &[
                FAKE_HEAP_NOOP,
                FAKE_HEAP_NOOP,
                FAKE_HEAP_NOOP,
                FAKE_STACK_ALLOC,
                FAKE_STACK_FREE,
            ],
        );

        e.map(STACK_ALLOCATOR, 8);
        e.map(HEAP_ALLOCATOR, 8);
        e.mem.set_u32(STACK_ALLOCATOR, ALLOCATOR_VTABLES);
        e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES);
        e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
        e.register(MEMORY_ROUTER, fake_router);
        e.register(ARRAY_GROW, fake_grow);
        e.register(ARRAY_RESERVE, fake_reserve);
        e.register(EASY_ALLOC, fake_easy_alloc);
        e.register(EASY_FREE, noop);
        e.register(BASE_CONSTRUCTOR, noop);
        e.register(BASE_DESTRUCTOR, noop);
        e.register(STATISTICS_ALLOCATED_SIZE, fake_allocated_size);
        e.register(STATISTICS_ADD_NORMAL_CHUNK, noop);
        e.register(RADIX_SORT_16, fake_radix_sort);
        e.register(FLOAT_TO_INT64, fake_float_to_int64);
        e.register(FAKE_STACK_ALLOC, fake_stack_alloc);
        e.register(FAKE_STACK_FREE, noop);
        e.register(FAKE_HEAP_NOOP, noop);
        e.register(FAKE_COLLECT, fake_collect);
        e.register(FAKE_STATISTICS, noop);

        let values = e.mem.alloc(12);
        let out = e.mem.alloc(4);
        let (triple, _index) = [
            ([1.0f32, 2.0, 3.0], 0),
            ([2.0, 1.0, 3.0], 1),
            ([3.0, 2.0, 1.0], 2),
            ([2.0, 2.0, 2.0], 2),
        ][0];
            for (i, v) in triple.iter().enumerate() {
                e.mem.set_f32(values + 4 * i as u32, *v);
            }
args![values, out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn quick_sort_recursive() {
        Diff::new(entry!(
            0x00d1_9fa0,
            sweep_ops::hkp3axissweep::quick_sort_recursive(u32, i32, i32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            put_f32s(e, QUANTISE_MAX, &[65532.0; 4]);
            put_f32s(e, QUANTISE_ADD, &[65536.0; 4]);
            put_f32s(e, QUANTISE_MAX_32, &[2147352576.0; 4]);
            put_f32s(e, QUANTISE_MIN_32, &[0.0; 4]);
            put_u32s(e, SIGN_MASK, &[0x8000_0000; 4]);
            put_f32s(e, ONES, &[1.0; 4]);
            put_f32s(e, SCALE_FLOAT, &[65532.0, 1.0 / 65532.0]);
            put_f32s(e, ZERO_FLOAT, &[0.0]);
            put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
            put_f32s(e, TEN_FLOAT, &[10.0]);
            put_f32s(e, ELEVEN_FLOAT, &[11.0]);
            put_f32s(e, UNIT_FLOAT, &[1.0]);
            put_f32s(e, NEG_TWO_FLOAT, &[-2.0]);
            put_f32s(e, TWO_FLOAT, &[2.0]);
            put_u32s(e, RUNNING_MIN_START, &[0x7f7f_ffee]);
            put_u32s(e, RUNNING_MAX_START, &[0xff7f_ffee]);
            e.map(HALF_DOUBLE, 8);
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.map(ELEVEN_DOUBLE, 8);
            e.mem.set_f64(ELEVEN_DOUBLE, 11.0);
            e.map(TINY_DOUBLE, 8);
            e.mem.set_f64(TINY_DOUBLE, 1.1920928955078125e-07);
            let slots: [u32; 30] = [
                0x00d1_a2d0,
                0x00c9_0350,
                0x00d1_19e0,
                0x00d1_0ac0,
                0x00d1_14e0,
                0x00d1_42b0,
                0x00d1_8400,
                0x00d1_4600,
                0x00d1_93e0,
                0x00d1_1620,
                0x00d1_2040,
                0x00d1_2b80,
                0x00d1_5fc0,
                0x00d1_0ff0,
                0x00d1_1fa0,
                0x00d1_19c0,
                0x00d1_0e10,
                0x00d1_4ef0,
                0x00d1_4100,
                0x00d1_1470,
                0x00d1_75f0,
                0x00d1_0f00,
                0x00d1_a2a0,
                0x00d1_6300,
                0x00d1_1630,
                0x00d1_5f10,
                0x00d1_59a0,
                0x00d1_6c50,
                0x00d1_1020,
                0x00d1_54a0,
            ];
            e.put_vtable(VTABLE, &slots);

            e.map(ROUTER, 0x20);
            e.map(BUMP_REGION, 0x2_0000);
            e.mem.set_u32(ROUTER, BUMP_REGION);
            e.mem.set_u32(ROUTER + 0xc, STACK_ALLOCATOR);
            e.mem.set_u32(ROUTER + 0x10, HEAP_ALLOCATOR);
            e.put_vtable(
                ALLOCATOR_VTABLES,
                &[
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_STACK_ALLOC,
                    FAKE_STACK_FREE,
                ],
            );

            e.map(STACK_ALLOCATOR, 8);
            e.map(HEAP_ALLOCATOR, 8);
            e.mem.set_u32(STACK_ALLOCATOR, ALLOCATOR_VTABLES);
            e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES);
            e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
            e.register(MEMORY_ROUTER, fake_router);
            e.register(ARRAY_GROW, fake_grow);
            e.register(ARRAY_RESERVE, fake_reserve);
            e.register(EASY_ALLOC, fake_easy_alloc);
            e.register(EASY_FREE, noop);
            e.register(BASE_CONSTRUCTOR, noop);
            e.register(BASE_DESTRUCTOR, noop);
            e.register(STATISTICS_ALLOCATED_SIZE, fake_allocated_size);
            e.register(STATISTICS_ADD_NORMAL_CHUNK, noop);
            e.register(RADIX_SORT_16, fake_radix_sort);
            e.register(FLOAT_TO_INT64, fake_float_to_int64);
            e.register(FAKE_STACK_ALLOC, fake_stack_alloc);
            e.register(FAKE_STACK_FREE, noop);
            e.register(FAKE_HEAP_NOOP, noop);
            e.register(FAKE_COLLECT, fake_collect);
            e.register(FAKE_STATISTICS, noop);

            let array = word_array(
                e,
                &[ep(5, 3), ep(2, 9), ep(5, 1), ep(2, 4), ep(9, 0), ep(1, 7)],
            );
            let data = e.mem.u32(array);
            args![data, 1, 4, 0].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn value_only_sort_orders_endpoints_by_value() {
        Diff::new(entry!(
            0x00d1_a220,
            sweep_ops::hkp3axissweep::value_only_sort_orders_endpoints_by_value(u32, i32, i32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            put_f32s(e, QUANTISE_MAX, &[65532.0; 4]);
            put_f32s(e, QUANTISE_ADD, &[65536.0; 4]);
            put_f32s(e, QUANTISE_MAX_32, &[2147352576.0; 4]);
            put_f32s(e, QUANTISE_MIN_32, &[0.0; 4]);
            put_u32s(e, SIGN_MASK, &[0x8000_0000; 4]);
            put_f32s(e, ONES, &[1.0; 4]);
            put_f32s(e, SCALE_FLOAT, &[65532.0, 1.0 / 65532.0]);
            put_f32s(e, ZERO_FLOAT, &[0.0]);
            put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
            put_f32s(e, TEN_FLOAT, &[10.0]);
            put_f32s(e, ELEVEN_FLOAT, &[11.0]);
            put_f32s(e, UNIT_FLOAT, &[1.0]);
            put_f32s(e, NEG_TWO_FLOAT, &[-2.0]);
            put_f32s(e, TWO_FLOAT, &[2.0]);
            put_u32s(e, RUNNING_MIN_START, &[0x7f7f_ffee]);
            put_u32s(e, RUNNING_MAX_START, &[0xff7f_ffee]);
            e.map(HALF_DOUBLE, 8);
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.map(ELEVEN_DOUBLE, 8);
            e.mem.set_f64(ELEVEN_DOUBLE, 11.0);
            e.map(TINY_DOUBLE, 8);
            e.mem.set_f64(TINY_DOUBLE, 1.1920928955078125e-07);
            let slots: [u32; 30] = [
                0x00d1_a2d0,
                0x00c9_0350,
                0x00d1_19e0,
                0x00d1_0ac0,
                0x00d1_14e0,
                0x00d1_42b0,
                0x00d1_8400,
                0x00d1_4600,
                0x00d1_93e0,
                0x00d1_1620,
                0x00d1_2040,
                0x00d1_2b80,
                0x00d1_5fc0,
                0x00d1_0ff0,
                0x00d1_1fa0,
                0x00d1_19c0,
                0x00d1_0e10,
                0x00d1_4ef0,
                0x00d1_4100,
                0x00d1_1470,
                0x00d1_75f0,
                0x00d1_0f00,
                0x00d1_a2a0,
                0x00d1_6300,
                0x00d1_1630,
                0x00d1_5f10,
                0x00d1_59a0,
                0x00d1_6c50,
                0x00d1_1020,
                0x00d1_54a0,
            ];
            e.put_vtable(VTABLE, &slots);

            e.map(ROUTER, 0x20);
            e.map(BUMP_REGION, 0x2_0000);
            e.mem.set_u32(ROUTER, BUMP_REGION);
            e.mem.set_u32(ROUTER + 0xc, STACK_ALLOCATOR);
            e.mem.set_u32(ROUTER + 0x10, HEAP_ALLOCATOR);
            e.put_vtable(
                ALLOCATOR_VTABLES,
                &[
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_STACK_ALLOC,
                    FAKE_STACK_FREE,
                ],
            );

            e.map(STACK_ALLOCATOR, 8);
            e.map(HEAP_ALLOCATOR, 8);
            e.mem.set_u32(STACK_ALLOCATOR, ALLOCATOR_VTABLES);
            e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES);
            e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
            e.register(MEMORY_ROUTER, fake_router);
            e.register(ARRAY_GROW, fake_grow);
            e.register(ARRAY_RESERVE, fake_reserve);
            e.register(EASY_ALLOC, fake_easy_alloc);
            e.register(EASY_FREE, noop);
            e.register(BASE_CONSTRUCTOR, noop);
            e.register(BASE_DESTRUCTOR, noop);
            e.register(STATISTICS_ALLOCATED_SIZE, fake_allocated_size);
            e.register(STATISTICS_ADD_NORMAL_CHUNK, noop);
            e.register(RADIX_SORT_16, fake_radix_sort);
            e.register(FLOAT_TO_INT64, fake_float_to_int64);
            e.register(FAKE_STACK_ALLOC, fake_stack_alloc);
            e.register(FAKE_STACK_FREE, noop);
            e.register(FAKE_HEAP_NOOP, noop);
            e.register(FAKE_COLLECT, fake_collect);
            e.register(FAKE_STATISTICS, noop);

            let words = [
                ep(5, 3),
                ep(2, 9),
                ep(5, 1),
                ep(2, 4),
                ep(9, 0),
                ep(1, 7),
                ep(0xfffc, 2),
            ];
            let array = word_array(e, &words);
            let data = e.mem.u32(array);
            args![data, 0, 6, 0].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn get_offset_low_high_32_bit() {
        Diff::new(entry!(
            0x00d1_a2a0,
            sweep_ops::hkp3axissweep::get_offset_low_high_32_bit(Ptr<Hkp3AxisSweep>, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            put_f32s(e, QUANTISE_MAX, &[65532.0; 4]);
            put_f32s(e, QUANTISE_ADD, &[65536.0; 4]);
            put_f32s(e, QUANTISE_MAX_32, &[2147352576.0; 4]);
            put_f32s(e, QUANTISE_MIN_32, &[0.0; 4]);
            put_u32s(e, SIGN_MASK, &[0x8000_0000; 4]);
            put_f32s(e, ONES, &[1.0; 4]);
            put_f32s(e, SCALE_FLOAT, &[65532.0, 1.0 / 65532.0]);
            put_f32s(e, ZERO_FLOAT, &[0.0]);
            put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
            put_f32s(e, TEN_FLOAT, &[10.0]);
            put_f32s(e, ELEVEN_FLOAT, &[11.0]);
            put_f32s(e, UNIT_FLOAT, &[1.0]);
            put_f32s(e, NEG_TWO_FLOAT, &[-2.0]);
            put_f32s(e, TWO_FLOAT, &[2.0]);
            put_u32s(e, RUNNING_MIN_START, &[0x7f7f_ffee]);
            put_u32s(e, RUNNING_MAX_START, &[0xff7f_ffee]);
            e.map(HALF_DOUBLE, 8);
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.map(ELEVEN_DOUBLE, 8);
            e.mem.set_f64(ELEVEN_DOUBLE, 11.0);
            e.map(TINY_DOUBLE, 8);
            e.mem.set_f64(TINY_DOUBLE, 1.1920928955078125e-07);
            let slots: [u32; 30] = [
                0x00d1_a2d0,
                0x00c9_0350,
                0x00d1_19e0,
                0x00d1_0ac0,
                0x00d1_14e0,
                0x00d1_42b0,
                0x00d1_8400,
                0x00d1_4600,
                0x00d1_93e0,
                0x00d1_1620,
                0x00d1_2040,
                0x00d1_2b80,
                0x00d1_5fc0,
                0x00d1_0ff0,
                0x00d1_1fa0,
                0x00d1_19c0,
                0x00d1_0e10,
                0x00d1_4ef0,
                0x00d1_4100,
                0x00d1_1470,
                0x00d1_75f0,
                0x00d1_0f00,
                0x00d1_a2a0,
                0x00d1_6300,
                0x00d1_1630,
                0x00d1_5f10,
                0x00d1_59a0,
                0x00d1_6c50,
                0x00d1_1020,
                0x00d1_54a0,
            ];
            e.put_vtable(VTABLE, &slots);

            e.map(ROUTER, 0x20);
            e.map(BUMP_REGION, 0x2_0000);
            e.mem.set_u32(ROUTER, BUMP_REGION);
            e.mem.set_u32(ROUTER + 0xc, STACK_ALLOCATOR);
            e.mem.set_u32(ROUTER + 0x10, HEAP_ALLOCATOR);
            e.put_vtable(
                ALLOCATOR_VTABLES,
                &[
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_STACK_ALLOC,
                    FAKE_STACK_FREE,
                ],
            );

            e.map(STACK_ALLOCATOR, 8);
            e.map(HEAP_ALLOCATOR, 8);
            e.mem.set_u32(STACK_ALLOCATOR, ALLOCATOR_VTABLES);
            e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES);
            e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
            e.register(MEMORY_ROUTER, fake_router);
            e.register(ARRAY_GROW, fake_grow);
            e.register(ARRAY_RESERVE, fake_reserve);
            e.register(EASY_ALLOC, fake_easy_alloc);
            e.register(EASY_FREE, noop);
            e.register(BASE_CONSTRUCTOR, noop);
            e.register(BASE_DESTRUCTOR, noop);
            e.register(STATISTICS_ALLOCATED_SIZE, fake_allocated_size);
            e.register(STATISTICS_ADD_NORMAL_CHUNK, noop);
            e.register(RADIX_SORT_16, fake_radix_sort);
            e.register(FLOAT_TO_INT64, fake_float_to_int64);
            e.register(FAKE_STACK_ALLOC, fake_stack_alloc);
            e.register(FAKE_STACK_FREE, noop);
            e.register(FAKE_HEAP_NOOP, noop);
            e.register(FAKE_COLLECT, fake_collect);
            e.register(FAKE_STATISTICS, noop);

            let this = e.new_object::<Hkp3AxisSweep>();
            store_vec4(e, this.addr() + OFFSET_LOW_32, [1.0, 2.0, 3.0, 4.0]);
            store_vec4(e, this.addr() + OFFSET_HIGH_32, [5.0, 6.0, 7.0, 8.0]);
            let low = e.mem.alloc(16);
            let high = e.mem.alloc(16);
            args![this, low, high].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkadetectragdollpenetration {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sweep_ops, HAVOK};

    #[test]
    fn the_record_constructor_sets_words_and_clears_two_vectors() {
        Diff::new(entry!(0x00d1_f9f0, sweep_ops::hkadetectragdollpenetration::the_record_constructor_sets_words_and_clears_two_vectors(Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        let record = e.mem.alloc(0x30);
        for byte in 0..0x30 {
            e.mem.set_u8(record + byte, 0xaa);
        }
args![Ptr::<()>::new(record)].to_vec()
}).run().assert_same();
    }
}

mod hkpbuildjacobianfromatoms {
    const ZERO_F32: u32 = 0x0101_1d78;
    const THREE_F32: u32 = 0x0101_7718;
    const HALF_F32: u32 = 0x0101_6248;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sweep_ops, HAVOK};

    use std::rc::Rc;
    const ADD_SURFACE_VISCOSITY: u32 = 0x00d7_2090;
    const AXIS_TABLE: u32 = 0x0126_8370;
    const BUILD_CONTACT_JACOBIAN: u32 = 0x00d7_2190;
    const BUILD_NOT_CONTACT_JACOBIAN: u32 = 0x00d6_f460;
    const EPSILON: u32 = 0x010c_9300;
    const MAX_FLOAT: u32 = 0x0104_e138;
    type Log = crate::Observations<(u32, Vec<u32>)>;
    fn cell(e: &mut Engine, value: u32) -> u32 {
        let address = e.mem.alloc(8);
        e.mem.set_u32(address, value);
        address
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;
    const INTERLOCKED_EXCHANGE_ADD: u32 = 0x00fd_f1ec;
    const ROTATE_ANGULAR: u32 = 0x004b_4ab0;
    fn counter_double(e: &mut Engine) {
        e.register_double(INTERLOCKED_EXCHANGE_ADD, |e, a| {
            let old = e.mem.u32(a[0]);
            e.mem.set_u32(a[0], old + a[1]);
            Ret {
                eax: old,
                ..Ret::default()
            }
        });
    }
    /// A body: inverse inertia at `+0x30`, centre of mass at `+0x40`, identity rotation rows.
    fn spin_body(e: &mut Engine, position: Vec4, inverse: Vec4, angular: Vec4) -> u32 {
        let body = e.mem.alloc(0x80);
        store_vec(e, body + 0x20, angular);
        store_vec(e, body + 0x30, inverse);
        store_vec(e, body + 0x40, position);
        store_vec(e, body + 0x50, [1.0, 0.0, 0.0, 0.0]);
        store_vec(e, body + 0x60, [0.0, 1.0, 0.0, 0.0]);
        store_vec(e, body + 0x70, [0.0, 0.0, 1.0, 0.0]);
        body
    }

    /// An info block with weight 2, slope 5 and two bodies (inverse inertias 1 and 2, w lanes
    /// 0.5; B turning about z when `spin` is set).
    fn spin_info(e: &mut Engine, spin: bool) -> u32 {
        let first = spin_body(e, [0.0; 4], [1.0, 1.0, 1.0, 0.5], [0.0; 4]);
        let angular = if spin { [0.0, 0.0, 1.0, 0.0] } else { [0.0; 4] };
        let second = spin_body(e, [0.0; 4], [2.0, 2.0, 2.0, 0.5], angular);
        let info = e.mem.alloc(0x80);
        e.mem.set_f32(info + 0x20, 2.0);
        e.mem.set_f32(info + 0x24, 5.0);
        e.mem.set_u32(info + 0x30, first);
        e.mem.set_u32(info + 0x34, second);
        info
    }
    fn info(e: &mut Engine) -> u32 {
        let first = body(e, [1.0; 3], [0.0; 4]);
        let second = body(e, [2.0; 3], [0.0; 4]);
        let info = e.mem.alloc(0x80);
        e.mem.set_f32(info + 4, 0.5);
        e.mem.set_f32(info + 8, 1.5);
        e.mem.set_f32(info + 0x20, 2.0);
        e.mem.set_f32(info + 0x24, 5.0);
        e.mem.set_u32(info + 0x30, first);
        e.mem.set_u32(info + 0x34, second);
        info
    }
    fn point(e: &mut Engine, value: Vec4) -> u32 {
        let address = e.mem.alloc(0x10);
        store_vec(e, address, value);
        address
    }
    fn rotate_double(e: &mut Engine) {
        e.register_double(ROTATE_ANGULAR, |e, a| {
            let vector = load_vec(e, a[2]);
            store_vec(e, a[0], vector);
            Ret::default()
        });
    }
    fn body(e: &mut Engine, inverse: [f32; 3], position: Vec4) -> u32 {
        let body = e.mem.alloc(0x80);
        store_vec(e, body + 0x30, [inverse[0], inverse[1], inverse[2], 0.5]);
        store_vec(e, body + 0x40, position);
        for axis in 0..3u32 {
            let mut row = [0.0f32; 4];
            row[axis as usize] = 1.0;
            store_vec(e, body + 0x50 + 0x10 * axis, row);
        }
        body
    }
    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    const ANGLE_OFFSET_TABLE: u32 = 0x010d_33d8;
    const ANGLE_SCALE_TABLE: u32 = 0x010d_33e0;
    const ATAN2_APPROXIMATION: u32 = 0x00cb_ff80;
    const AXIS_SIGN_TABLE: u32 = 0x010d_33e4;
    const HALF: u32 = 0x0101_1588;
    const LIMIT_SCALE: u32 = 0x0103_c7c8;
    const MINUS_ONE: u32 = 0x0101_a6b0;
    const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
    const NEXT_AXIS_TABLE: u32 = 0x010d_33c1;
    const PI: u32 = 0x0101_ff40;
    const SIGN_MASK_XYZ: u32 = 0x010c_4c00;
    const SMALL_FLOAT: u32 = 0x0104_da4c;
    const TINY: u32 = 0x010d_33d0;
    const TWO_PI: u32 = 0x0101_ff48;
    fn atan2_double(e: &mut Engine, log: &Log, angle: f64) {
        let sink = Rc::clone(log);
        e.register_double(ATAN2_APPROXIMATION, move |_, a| {
            sink.borrow_mut().push((ATAN2_APPROXIMATION, a.to_vec()));
            Ret {
                st0: angle,
                ..Ret::default()
            }
        });
    }
    fn identity(e: &mut Engine) -> u32 {
        let rows = e.mem.alloc(0x30);
        for axis in 0..3u32 {
            let mut row = [0.0f32; 4];
            row[axis as usize] = 1.0;
            store_vec(e, rows + 0x10 * axis, row);
        }
        rows
    }
    const X87_SQRT: u32 = 0x00ec_6040;
    const ANGULAR_FRICTION: u32 = 0x00dc_efb0;
    const CALC_MOTOR_DATA: u32 = 0x00dc_fff0;
    fn motor_atom(e: &mut Engine) -> u32 {
        let atom = e.mem.alloc(0x60);
        e.mem.set_u8(atom + 2, 1);
        e.mem.set_u8(atom + 3, 0);
        e.mem.set_u16(atom + 4, 0x10);
        e.mem.set_u16(atom + 6, 0x14);
        e.mem.set_f32(atom + 0xc, 3.0);
        e.mem.set_u32(atom + 0x10, 0xabc);
        atom
    }
    fn motor_double(e: &mut Engine, log: &Log, out: [f32; 6]) {
        let sink = Rc::clone(log);
        e.register_double(CALC_MOTOR_DATA, move |e, a| {
            let mut words = vec![a[0]];
            words.extend((0..6).map(|n| e.mem.u32(a[1] + 4 * n)));
            sink.borrow_mut().push((CALC_MOTOR_DATA, words));
            for (index, value) in out.into_iter().enumerate() {
                e.mem.set_f32(a[2] + 4 * index as u32, value);
            }
            Ret::default()
        });
    }
    const SET_MUL_MAT3_MAT3: u32 = 0x00cd_5530;
    const LINEAR_FRICTION: u32 = 0x00dc_f100;
    fn spring_points() -> [Vec4; 4] {
        [
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 0.0],
            [3.0, 1.0, 0.0, 0.0],
            [0.0, -4.0, 0.0, 0.0],
        ]
    }
    fn modifier_atom(e: &mut Engine, kind: u16) -> (u32, u32) {
        let node = e.mem.alloc(0x100);
        e.mem.set_u16(node, kind);
        let atom = e.mem.alloc(0x80);
        e.mem.set_u16(atom + 0x12, 0x1234);
        e.mem.set_u32(atom + 0x14, node);
        (atom, node)
    }
    const PUSH_VECTOR_PAIR: u32 = 0x00dc_ed90;
    const SCALE_ROWS: u32 = 0x00cd_4c70;
    const SET_CENTER_OF_MASS: u32 = 0x00dc_ee10;
    const SET_CROSS_SKEW_SYMMETRIC: u32 = 0x00cd_4cc0;
    const SET_MUL3: u32 = 0x00c7_f750;
    const SET_MUL_INVERSE: u32 = 0x00cd_5610;
    const SET_ROTATED_DIR: u32 = 0x00c7_f700;
    pub(crate) fn copy_vec(e: &mut Engine, from: u32, to: u32) {
        for lane in 0..4 {
            let word = e.mem.u32(from + 4 * lane);
            e.mem.set_u32(to + 4 * lane, word);
        }
    }
    const ADD_VELOCITY: u32 = 0x00dc_edd0;
    const COPY_BODY_DATA: u32 = 0x00d7_2030;
    const LINEAR_VELOCITY_BEGIN: u32 = 0x00dd_0260;
    const LINEAR_VELOCITY_COMMIT: u32 = 0x00dd_03c0;
    fn spy(e: &mut Engine, address: u32, log: &Log) {
        let sink = Rc::clone(log);
        e.register_double(address, move |_, a| {
            sink.borrow_mut().push((address, a.to_vec()));
            Ret::default()
        });
    }
    #[test]
    fn build_jacobian_from_viscous_surface_modifier() {
        Diff::new(entry!(
            0x00d6_c5a0,
            sweep_ops::hkpbuildjacobianfromatoms::build_jacobian_from_viscous_surface_modifier(
                Ptr, Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00d7_2090, 0x00d6_f460])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let contact = [false, true][0];

            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(EPSILON, f64::from(f32::EPSILON));
            e.set_global(MAX_FLOAT, f64::from(f32::MAX));
            for axis in 0..3u32 {
                let mut vector = [0.0f32; 4];
                vector[axis as usize] = 1.0;
                store_vec(e, AXIS_TABLE + 0x10 * axis, vector);
            }
            for lane in 0..4 {
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }

            let log: Log = Rc::default();
            let source = e.mem.alloc(0x80);
            for word in 0..0x20 {
                e.mem.set_u32(source + 4 * word, 0x100 + word);
            }
            for (callee, tag) in [
                (ADD_SURFACE_VISCOSITY, 1u32),
                (BUILD_CONTACT_JACOBIAN, 2),
                (BUILD_NOT_CONTACT_JACOBIAN, 3),
            ] {
                let sink = Rc::clone(&log);
                e.register_double(callee, move |e, a| {
                    let mut words = vec![tag];
                    words.extend_from_slice(&a[..4.min(a.len())]);
                    if tag != 1 {
                        let copy = if tag == 2 { a[1] } else { a[2] };
                        words.push((0..0x20).all(|n| e.mem.u32(copy + 4 * n) == 0x100 + n) as u32);
                    }
                    sink.borrow_mut().push((callee, words));
                    Ret::default()
                });
            }
            let atom = e.mem.alloc(0x20);
            let first = e.mem.alloc(0x40);
            let second = e.mem.alloc(0x40);
            e.mem.set_u16(atom + 0x12, 0x77);
            e.mem.set_u32(atom + 0x14, first);
            e.mem.set_u16(first, if contact { 0x16 } else { 0x30 });
            e.mem.set_u32(first + 0x14, second);
            e.mem.set_u16(second, 5);
            let cursor = cell(e, 0x5000);
            args![
                Ptr::<()>::new(source),
                Ptr::<()>::new(atom),
                Ptr::<()>::new(cursor)
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn limit_records_add_the_rotation_error_and_tag_the_limit() {
        Diff::new(entry!(0x00d6_c630, sweep_ops::hkpbuildjacobianfromatoms::limit_records_add_the_rotation_error_and_tag_the_limit(Ptr, Ptr, Ptr, Ptr, f32, f32))).goes_by_address(&[0x004b_4ab0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(EPSILON, f64::from(f32::EPSILON));
        e.set_global(MAX_FLOAT, f64::from(f32::MAX));
        for axis in 0..3u32 {
            let mut vector = [0.0f32; 4];
            vector[axis as usize] = 1.0;
            store_vec(e, AXIS_TABLE + 0x10 * axis, vector);
        }
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }

        rotate_double(e);
        counter_double(e);
        let info = spin_info(e, true);
        e.mem.set_f32(info + 0x50, 1.0);
        e.mem.set_u32(info + 0x60, 0x1234);
        let list = e.mem.alloc(0x20);
        e.mem.set_u32(info + 0x68, list);
        let a = point(e, [1.0, 0.0, 0.0, 0.0]);
        let b = point(e, [3.0, 0.0, 0.0, 0.0]);
        let record = e.mem.alloc(0x90);
        let cursor = cell(e, record);
args![Ptr::<()>::new(info),
            Ptr::<()>::new(a),
            Ptr::<()>::new(b),
            Ptr::<()>::new(cursor),
            f32::MAX,
            4.0].to_vec()
}).run().assert_same();
    }

    #[test]
    fn plain_axis_records_carry_the_axis_the_angular_terms_and_the_mass() {
        Diff::new(entry!(0x00d6_c970, sweep_ops::hkpbuildjacobianfromatoms::plain_axis_records_carry_the_axis_the_angular_terms_and_the_mass(Ptr, Ptr, Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(EPSILON, f64::from(f32::EPSILON));
        e.set_global(MAX_FLOAT, f64::from(f32::MAX));
        for axis in 0..3u32 {
            let mut vector = [0.0f32; 4];
            vector[axis as usize] = 1.0;
            store_vec(e, AXIS_TABLE + 0x10 * axis, vector);
        }
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }

        let info = spin_info(e, false);
        let a = point(e, [1.0, 0.0, 0.0, 0.0]);
        let b = point(e, [3.0, 0.0, 0.0, 0.0]);
        let record = e.mem.alloc(0x90);
args![Ptr::<()>::new(a),
            Ptr::<()>::new(b),
            Ptr::<()>::new(info),
            Ptr::<()>::new(record)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_angular_record_scales_the_motor_terms() {
        Diff::new(entry!(
            0x00d6_cb30,
            sweep_ops::hkpbuildjacobianfromatoms::the_angular_record_scales_the_motor_terms(
                Ptr, Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(EPSILON, f64::from(f32::EPSILON));
            e.set_global(MAX_FLOAT, f64::from(f32::MAX));
            for axis in 0..3u32 {
                let mut vector = [0.0f32; 4];
                vector[axis as usize] = 1.0;
                store_vec(e, AXIS_TABLE + 0x10 * axis, vector);
            }
            for lane in 0..4 {
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }

            let info = spin_info(e, false);
            e.mem.set_f32(info + 8, 1.5);
            let input = e.mem.alloc(0x40);
            store_vec(e, input, [1.0, 0.0, 0.0, 0.0]);
            e.mem.set_f32(input + 0x10, 2.0);
            e.mem.set_f32(input + 0x14, 3.0);
            e.mem.set_f32(input + 0x18, 4.0);
            e.mem.set_f32(input + 0x1c, 0.5);
            let record = e.mem.alloc(0x40);
            let cursor = cell(e, record);
            args![
                Ptr::<()>::new(input),
                Ptr::<()>::new(info),
                Ptr::<()>::new(cursor)
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk1d_angular_velocity_motor_commit_jacobian() {
        Diff::new(entry!(
            0x00d6_ce70,
            sweep_ops::hkpbuildjacobianfromatoms::hk1d_angular_velocity_motor_commit_jacobian(
                Ptr, Ptr, Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(EPSILON, f64::from(f32::EPSILON));
            e.set_global(MAX_FLOAT, f64::from(f32::MAX));
            for axis in 0..3u32 {
                let mut vector = [0.0f32; 4];
                vector[axis as usize] = 1.0;
                store_vec(e, AXIS_TABLE + 0x10 * axis, vector);
            }
            for lane in 0..4 {
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }

            let block = e.mem.alloc(0x40);
            for (index, value) in [2.0f32, 7.0, 3.0, 4.0, 8.0, 9.0].into_iter().enumerate() {
                e.mem.set_f32(block + 4 * index as u32, value);
            }
            let state = e.mem.alloc(0x10);
            e.mem.set_f32(state + 4, 0.5);
            e.mem.set_f32(state + 8, 10.0);
            let begin = e.mem.alloc(0x40);
            let record = e.mem.alloc(0x40);
            e.mem.set_f32(record, 1.0);
            let cursor = cell(e, record);
            args![
                Ptr::<()>::new(block),
                Ptr::<()>::new(state),
                Ptr::<()>::new(begin),
                Ptr::<()>::new(cursor)
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_angular_limit_record_wraps_the_angle_into_the_limit() {
        Diff::new(entry!(0x00d6_d2e0, sweep_ops::hkpbuildjacobianfromatoms::the_angular_limit_record_wraps_the_angle_into_the_limit(Ptr, Ptr, Ptr, Ptr, Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let two_pi = f64::from_bits(0x4019_21fb_6000_0000);
        let (angle, _expected) = [(0.5f64, 0.5f32), (5.0, (5.0 - two_pi) as f32)][0];

        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(EPSILON, f64::from(f32::EPSILON));
        e.set_global(SMALL_FLOAT, f32::EPSILON);
        e.set_global(ZERO_F32, 0.0f32);
        e.set_global(THREE_F32, 3.0f32);
        e.set_global(HALF_F32, 0.5f32);
        e.set_global(PI, f64::from_bits(0x4009_21fb_6000_0000));
        e.set_global(TWO_PI, f64::from_bits(0x4019_21fb_6000_0000));
        e.set_global(MINUS_ONE, -1.0f64);
        e.set_global(HALF, 0.5f64);
        e.set_global(TINY, 1e-16f64);
        e.set_global(LIMIT_SCALE, 0.25f64);
        e.set_global(MINUS_ONE_FLOAT, -1.0f32);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            e.mem.set_u32(
                SIGN_MASK_XYZ + 4 * lane,
                if lane < 3 { 0x8000_0000 } else { 0 },
            );
        }
        for axis in 0..3u32 {
            let mut vector = [0.0f32; 4];
            vector[axis as usize] = 1.0;
            store_vec(e, AXIS_TABLE + 0x10 * axis, vector);
        }
        for (index, offset) in [0x10u8, 0x20, 0x00, 0x10].into_iter().enumerate() {
            e.mem.set_u8(NEXT_AXIS_TABLE + index as u32, offset);
        }

        e.mem.set_f32(ANGLE_OFFSET_TABLE + 4, 0.5);
        e.mem.set_f32(AXIS_SIGN_TABLE - 4, -1.0);
        e.mem.set_f32(ANGLE_SCALE_TABLE + 4, 2.0);

            let log = Log::default();
            atan2_double(e, &log, angle);
            let info = e.mem.alloc(0x80);
            e.mem.set_f32(info + 0x40, 2.0);
            let limits = e.mem.alloc(0x20);
            e.mem.set_f32(limits + 4, 1.0);
            e.mem.set_u32(info + 0x64, limits);
            let atom = e.mem.alloc(0x20);
            e.mem.set_u8(atom + 2, 1);
            e.mem.set_f32(atom + 4, 0.25);
            e.mem.set_f32(atom + 8, 0.75);
            e.mem.set_f32(atom + 0xc, 3.0);
            let (rows_a, rows_b) = (identity(e), identity(e));
            let record = e.mem.alloc(0x40);
args![Ptr::<()>::new(atom),
                Ptr::<()>::new(record),
                Ptr::<()>::new(info),
                Ptr::<()>::new(rows_a),
                Ptr::<()>::new(rows_b)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_summed_axis_record_normalises_the_sum_or_keeps_the_second_axis() {
        Diff::new(entry!(0x00d6_d450, sweep_ops::hkpbuildjacobianfromatoms::the_summed_axis_record_normalises_the_sum_or_keeps_the_second_axis(Ptr, Ptr, Ptr, Ptr, Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let (second_axis, _normal, _half_weight) = [
            ([1.0f32, 0.0, 0.0], [1.0f32, 0.0, 0.0], 8.0f32),
            ([-1.0, 0.0, 0.0], [-1.0, 0.0, 0.0], 0.0),
        ][0];

        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(EPSILON, f64::from(f32::EPSILON));
        e.set_global(SMALL_FLOAT, f32::EPSILON);
        e.set_global(ZERO_F32, 0.0f32);
        e.set_global(THREE_F32, 3.0f32);
        e.set_global(HALF_F32, 0.5f32);
        e.set_global(PI, f64::from_bits(0x4009_21fb_6000_0000));
        e.set_global(TWO_PI, f64::from_bits(0x4019_21fb_6000_0000));
        e.set_global(MINUS_ONE, -1.0f64);
        e.set_global(HALF, 0.5f64);
        e.set_global(TINY, 1e-16f64);
        e.set_global(LIMIT_SCALE, 0.25f64);
        e.set_global(MINUS_ONE_FLOAT, -1.0f32);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            e.mem.set_u32(
                SIGN_MASK_XYZ + 4 * lane,
                if lane < 3 { 0x8000_0000 } else { 0 },
            );
        }
        for axis in 0..3u32 {
            let mut vector = [0.0f32; 4];
            vector[axis as usize] = 1.0;
            store_vec(e, AXIS_TABLE + 0x10 * axis, vector);
        }
        for (index, offset) in [0x10u8, 0x20, 0x00, 0x10].into_iter().enumerate() {
            e.mem.set_u8(NEXT_AXIS_TABLE + index as u32, offset);
        }

        e.mem.set_f32(ANGLE_OFFSET_TABLE + 4, 0.5);
        e.mem.set_f32(AXIS_SIGN_TABLE - 4, -1.0);
        e.mem.set_f32(ANGLE_SCALE_TABLE + 4, 2.0);

            let log = Log::default();
            atan2_double(e, &log, 0.5);
            let info = e.mem.alloc(0x80);
            e.mem.set_f32(info + 0x40, 2.0);
            let atom = e.mem.alloc(0x20);
            e.mem.set_u8(atom + 3, 0);
            e.mem.set_u8(atom + 4, 1);
            e.mem.set_f32(atom + 8, 0.25);
            e.mem.set_f32(atom + 0xc, 0.75);
            e.mem.set_f32(atom + 0x10, 4.0);
            let (base_a, base_b) = (identity(e), identity(e));
            store_vec(
                e,
                base_b,
                [second_axis[0], second_axis[1], second_axis[2], 0.0],
            );
            let record = e.mem.alloc(0x40);
args![Ptr::<()>::new(base_a),
                Ptr::<()>::new(atom),
                Ptr::<()>::new(record),
                Ptr::<()>::new(info),
                Ptr::<()>::new(base_b)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_two_axis_record_scales_the_angle_and_signs_the_axis() {
        Diff::new(entry!(0x00d6_d5d0, sweep_ops::hkpbuildjacobianfromatoms::the_two_axis_record_scales_the_angle_and_signs_the_axis(Ptr, Ptr, Ptr, Ptr, Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let parallel: bool = false;

        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(EPSILON, f64::from(f32::EPSILON));
        e.set_global(SMALL_FLOAT, f32::EPSILON);
        e.set_global(ZERO_F32, 0.0f32);
        e.set_global(THREE_F32, 3.0f32);
        e.set_global(HALF_F32, 0.5f32);
        e.set_global(PI, f64::from_bits(0x4009_21fb_6000_0000));
        e.set_global(TWO_PI, f64::from_bits(0x4019_21fb_6000_0000));
        e.set_global(MINUS_ONE, -1.0f64);
        e.set_global(HALF, 0.5f64);
        e.set_global(TINY, 1e-16f64);
        e.set_global(LIMIT_SCALE, 0.25f64);
        e.set_global(MINUS_ONE_FLOAT, -1.0f32);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            e.mem.set_u32(
                SIGN_MASK_XYZ + 4 * lane,
                if lane < 3 { 0x8000_0000 } else { 0 },
            );
        }
        for axis in 0..3u32 {
            let mut vector = [0.0f32; 4];
            vector[axis as usize] = 1.0;
            store_vec(e, AXIS_TABLE + 0x10 * axis, vector);
        }
        for (index, offset) in [0x10u8, 0x20, 0x00, 0x10].into_iter().enumerate() {
            e.mem.set_u8(NEXT_AXIS_TABLE + index as u32, offset);
        }

        e.mem.set_f32(ANGLE_OFFSET_TABLE + 4, 0.5);
        e.mem.set_f32(AXIS_SIGN_TABLE - 4, -1.0);
        e.mem.set_f32(ANGLE_SCALE_TABLE + 4, 2.0);

        let log = Log::default();
        atan2_double(e, &log, 2.0);
        e.register_double(X87_SQRT, |_, a| {
            let mut next = 0;
            Ret {
                st0: f64::take(a, &mut next).sqrt(),
                ..Ret::default()
            }
        });
        let info = e.mem.alloc(0x80);
        e.mem.set_f32(info + 0x40, 2.0);
        e.mem.set_f32(info + 0xc, 0.5);
        let limits = e.mem.alloc(0x20);
        e.mem.set_f32(limits + 4, -3.0);
        e.mem.set_f32(limits + 8, 4.0);
        e.mem.set_u32(info + 0x64, limits);
        let atom = e.mem.alloc(0x20);
        e.mem.set_u8(atom + 3, 0);
        e.mem.set_u8(atom + 4, if parallel { 0 } else { 1 });
        e.mem.set_u8(atom + 5, 1);
        e.mem.set_f32(atom + 8, 0.25);
        e.mem.set_f32(atom + 0xc, 0.75);
        e.mem.set_f32(atom + 0x10, 4.0);
        let (rows_a, rows_b) = (identity(e), identity(e));
        let record = e.mem.alloc(0x40);
        let ( _log, [atom, record, info, rows_a, rows_b]) = (log, [atom, record, info, rows_a, rows_b]);
args![Ptr::<()>::new(atom),
            Ptr::<()>::new(record),
            Ptr::<()>::new(info),
            Ptr::<()>::new(rows_a),
            Ptr::<()>::new(rows_b)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_limit_variant_lowers_the_bound_by_the_angle_overshoot() {
        Diff::new(entry!(0x00d6_d720, sweep_ops::hkpbuildjacobianfromatoms::the_limit_variant_lowers_the_bound_by_the_angle_overshoot(Ptr, Ptr, Ptr, Ptr, Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let parallel: bool = false;

        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(EPSILON, f64::from(f32::EPSILON));
        e.set_global(SMALL_FLOAT, f32::EPSILON);
        e.set_global(ZERO_F32, 0.0f32);
        e.set_global(THREE_F32, 3.0f32);
        e.set_global(HALF_F32, 0.5f32);
        e.set_global(PI, f64::from_bits(0x4009_21fb_6000_0000));
        e.set_global(TWO_PI, f64::from_bits(0x4019_21fb_6000_0000));
        e.set_global(MINUS_ONE, -1.0f64);
        e.set_global(HALF, 0.5f64);
        e.set_global(TINY, 1e-16f64);
        e.set_global(LIMIT_SCALE, 0.25f64);
        e.set_global(MINUS_ONE_FLOAT, -1.0f32);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            e.mem.set_u32(
                SIGN_MASK_XYZ + 4 * lane,
                if lane < 3 { 0x8000_0000 } else { 0 },
            );
        }
        for axis in 0..3u32 {
            let mut vector = [0.0f32; 4];
            vector[axis as usize] = 1.0;
            store_vec(e, AXIS_TABLE + 0x10 * axis, vector);
        }
        for (index, offset) in [0x10u8, 0x20, 0x00, 0x10].into_iter().enumerate() {
            e.mem.set_u8(NEXT_AXIS_TABLE + index as u32, offset);
        }

        e.mem.set_f32(ANGLE_OFFSET_TABLE + 4, 0.5);
        e.mem.set_f32(AXIS_SIGN_TABLE - 4, -1.0);
        e.mem.set_f32(ANGLE_SCALE_TABLE + 4, 2.0);

        let log = Log::default();
        atan2_double(e, &log, 2.0);
        e.register_double(X87_SQRT, |_, a| {
            let mut next = 0;
            Ret {
                st0: f64::take(a, &mut next).sqrt(),
                ..Ret::default()
            }
        });
        let info = e.mem.alloc(0x80);
        e.mem.set_f32(info + 0x40, 2.0);
        e.mem.set_f32(info + 0xc, 0.5);
        let limits = e.mem.alloc(0x20);
        e.mem.set_f32(limits + 4, -3.0);
        e.mem.set_f32(limits + 8, 4.0);
        e.mem.set_u32(info + 0x64, limits);
        let atom = e.mem.alloc(0x20);
        e.mem.set_u8(atom + 3, 0);
        e.mem.set_u8(atom + 4, if parallel { 0 } else { 1 });
        e.mem.set_u8(atom + 5, 1);
        e.mem.set_f32(atom + 8, 0.25);
        e.mem.set_f32(atom + 0xc, 0.75);
        e.mem.set_f32(atom + 0x10, 4.0);
        let (rows_a, rows_b) = (identity(e), identity(e));
        let record = e.mem.alloc(0x40);
        let ( _, [atom, record, info, rows_a, rows_b]) = (log, [atom, record, info, rows_a, rows_b]);
args![Ptr::<()>::new(atom),
            Ptr::<()>::new(record),
            Ptr::<()>::new(info),
            Ptr::<()>::new(rows_a),
            Ptr::<()>::new(rows_b)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn friction_calls_the_builder_for_a_nonzero_value_and_otherwise_writes_a_record() {
        Diff::new(entry!(0x00d6_d990, sweep_ops::hkpbuildjacobianfromatoms::friction_calls_the_builder_for_a_nonzero_value_and_otherwise_writes_a_record(Ptr, Ptr, Ptr, u32))).goes_by_address(&[0x00dc_efb0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(EPSILON, f64::from(f32::EPSILON));
        e.set_global(MAX_FLOAT, f64::from(f32::MAX));
        for axis in 0..3u32 {
            let mut vector = [0.0f32; 4];
            vector[axis as usize] = 1.0;
            store_vec(e, AXIS_TABLE + 0x10 * axis, vector);
        }
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }

        let log: Log = Rc::default();
        let sink = Rc::clone(&log);
        e.register_double(ANGULAR_FRICTION, move |e, a| {
            let mut words = a[1..3].to_vec();
            words.extend((0..4).map(|n| e.mem.u32(a[0] + 4 * n)));
            sink.borrow_mut().push((a[0], words));
            Ret::default()
        });
        let atom = e.mem.alloc(0x10);
        e.mem.set_u8(atom + 2, 1);
        e.mem.set_u8(atom + 3, 1);
        e.mem.set_u8(atom + 4, 6);
        e.mem.set_f32(atom + 8, 0.3);
        let info = e.mem.alloc(0x80);
        e.mem.set_u32(info + 0x64, 0xabcd);
        let record = e.mem.alloc(0x20);
        let cursor = cell(e, record);
args![Ptr::<()>::new(atom),
            Ptr::<()>::new(cursor),
            Ptr::<()>::new(info),
            0x4000_0000].to_vec()
}).run().assert_same();
    }

    #[test]
    fn build_jacobian_from_ang_motor_atom() {
        Diff::new(entry!(
            0x00d6_da00,
            sweep_ops::hkpbuildjacobianfromatoms::build_jacobian_from_ang_motor_atom(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00dc_fff0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(EPSILON, f64::from(f32::EPSILON));
            e.set_global(SMALL_FLOAT, f32::EPSILON);
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(PI, f64::from_bits(0x4009_21fb_6000_0000));
            e.set_global(TWO_PI, f64::from_bits(0x4019_21fb_6000_0000));
            e.set_global(MINUS_ONE, -1.0f64);
            e.set_global(HALF, 0.5f64);
            e.set_global(TINY, 1e-16f64);
            e.set_global(LIMIT_SCALE, 0.25f64);
            e.set_global(MINUS_ONE_FLOAT, -1.0f32);
            for lane in 0..4 {
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                e.mem.set_u32(
                    SIGN_MASK_XYZ + 4 * lane,
                    if lane < 3 { 0x8000_0000 } else { 0 },
                );
            }
            for axis in 0..3u32 {
                let mut vector = [0.0f32; 4];
                vector[axis as usize] = 1.0;
                store_vec(e, AXIS_TABLE + 0x10 * axis, vector);
            }
            for (index, offset) in [0x10u8, 0x20, 0x00, 0x10].into_iter().enumerate() {
                e.mem.set_u8(NEXT_AXIS_TABLE + index as u32, offset);
            }

            e.mem.set_f32(ANGLE_OFFSET_TABLE + 4, 0.5);
            e.mem.set_f32(AXIS_SIGN_TABLE - 4, -1.0);
            e.mem.set_f32(ANGLE_SCALE_TABLE + 4, 2.0);

            let log = Log::default();
            atan2_double(e, &log, 0.75);
            motor_double(e, &log, [5.0, 7.0, 2.0, 4.0, 8.0, 9.0]);
            let info = info(e);
            let limits = e.mem.alloc(0x40);
            e.mem.set_u32(limits, 0x1111);
            e.mem.set_u32(limits + 4, 0x2222);
            e.mem.set_u32(info + 0x64, limits);
            let atom = motor_atom(e);
            let (rows_a, rows_b) = (identity(e), identity(e));
            let record = e.mem.alloc(0x80);
            let cursor = cell(e, record);
            args![
                Ptr::<()>::new(info),
                Ptr::<()>::new(atom),
                Ptr::<()>::new(rows_a),
                Ptr::<()>::new(rows_b),
                Ptr::<()>::new(cursor)
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn build_jacobian_from_ragdoll_motor_atom() {
        Diff::new(entry!(
            0x00d6_dd60,
            sweep_ops::hkpbuildjacobianfromatoms::build_jacobian_from_ragdoll_motor_atom(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00cd_5530, 0x00dc_fff0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(EPSILON, f64::from(f32::EPSILON));
            e.set_global(SMALL_FLOAT, f32::EPSILON);
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(PI, f64::from_bits(0x4009_21fb_6000_0000));
            e.set_global(TWO_PI, f64::from_bits(0x4019_21fb_6000_0000));
            e.set_global(MINUS_ONE, -1.0f64);
            e.set_global(HALF, 0.5f64);
            e.set_global(TINY, 1e-16f64);
            e.set_global(LIMIT_SCALE, 0.25f64);
            e.set_global(MINUS_ONE_FLOAT, -1.0f32);
            for lane in 0..4 {
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                e.mem.set_u32(
                    SIGN_MASK_XYZ + 4 * lane,
                    if lane < 3 { 0x8000_0000 } else { 0 },
                );
            }
            for axis in 0..3u32 {
                let mut vector = [0.0f32; 4];
                vector[axis as usize] = 1.0;
                store_vec(e, AXIS_TABLE + 0x10 * axis, vector);
            }
            for (index, offset) in [0x10u8, 0x20, 0x00, 0x10].into_iter().enumerate() {
                e.mem.set_u8(NEXT_AXIS_TABLE + index as u32, offset);
            }

            e.mem.set_f32(ANGLE_OFFSET_TABLE + 4, 0.5);
            e.mem.set_f32(AXIS_SIGN_TABLE - 4, -1.0);
            e.mem.set_f32(ANGLE_SCALE_TABLE + 4, 2.0);

            let log = Log::default();
            atan2_double(e, &log, 0.5);
            motor_double(e, &log, [5.0, 7.0, 2.0, 4.0, 8.0, 9.0]);

            e.register_double(SET_MUL_MAT3_MAT3, |e, a| {
                for axis in 0..3u32 {
                    let mut row = [0.0f32; 4];
                    row[axis as usize] = 1.0;
                    store_vec(e, a[0] + 0x10 * axis, row);
                }
                Ret::default()
            });
            let info = info(e);
            let limits = e.mem.alloc(0x80);
            e.mem.set_u32(info + 0x64, limits);
            let atom = e.mem.alloc(0x60);
            e.mem.set_u8(atom + 2, 1);
            e.mem.set_u16(atom + 4, 0x20);
            e.mem.set_u16(atom + 6, 0x30);
            e.mem.set_u32(atom + 0x40, 0xaaa);
            e.mem.set_u32(atom + 0x48, 0xbbb);
            let (rows_a, rows_b) = (identity(e), identity(e));
            let record = e.mem.alloc(0x100);
            let cursor = cell(e, record);
            args![
                Ptr::<()>::new(atom),
                Ptr::<()>::new(info),
                Ptr::<()>::new(rows_a),
                Ptr::<()>::new(rows_b),
                Ptr::<()>::new(cursor)
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_friction_atom_passes_a_block_or_appends_the_placeholder() {
        Diff::new(entry!(0x00d6_e280, sweep_ops::hkpbuildjacobianfromatoms::the_friction_atom_passes_a_block_or_appends_the_placeholder(Ptr, Ptr, Ptr, Ptr, Ptr))).goes_by_address(&[0x00dc_f100]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(EPSILON, f64::from(f32::EPSILON));
        e.set_global(SMALL_FLOAT, f32::EPSILON);
        e.set_global(ZERO_F32, 0.0f32);
        e.set_global(THREE_F32, 3.0f32);
        e.set_global(HALF_F32, 0.5f32);
        e.set_global(PI, f64::from_bits(0x4009_21fb_6000_0000));
        e.set_global(TWO_PI, f64::from_bits(0x4019_21fb_6000_0000));
        e.set_global(MINUS_ONE, -1.0f64);
        e.set_global(HALF, 0.5f64);
        e.set_global(TINY, 1e-16f64);
        e.set_global(LIMIT_SCALE, 0.25f64);
        e.set_global(MINUS_ONE_FLOAT, -1.0f32);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            e.mem.set_u32(
                SIGN_MASK_XYZ + 4 * lane,
                if lane < 3 { 0x8000_0000 } else { 0 },
            );
        }
        for axis in 0..3u32 {
            let mut vector = [0.0f32; 4];
            vector[axis as usize] = 1.0;
            store_vec(e, AXIS_TABLE + 0x10 * axis, vector);
        }
        for (index, offset) in [0x10u8, 0x20, 0x00, 0x10].into_iter().enumerate() {
            e.mem.set_u8(NEXT_AXIS_TABLE + index as u32, offset);
        }

        e.mem.set_f32(ANGLE_OFFSET_TABLE + 4, 0.5);
        e.mem.set_f32(AXIS_SIGN_TABLE - 4, -1.0);
        e.mem.set_f32(ANGLE_SCALE_TABLE + 4, 2.0);

        let log = Log::default();
        let sink = Rc::clone(&log);
        e.register_double(LINEAR_FRICTION, move |e, a| {
            let mut words = vec![a[1], a[2]];
            words.extend((0..10).map(|n| e.mem.u32(a[0] + 4 * n)));
            sink.borrow_mut().push((LINEAR_FRICTION, words));
            Ret::default()
        });
        let bodies = e.mem.alloc(0x40);
        store_vec(e, bodies + 0x30, [1.0, 2.0, 3.0, 4.0]);
        let rows = e.mem.alloc(0x40);
        store_vec(e, rows + 0x10, [5.0, 6.0, 7.0, 8.0]);
        let info = e.mem.alloc(0x80);
        e.mem.set_u32(info + 0x64, 0x7777);
        let atom = e.mem.alloc(0x10);
        e.mem.set_u8(atom + 2, 1);
        e.mem.set_u8(atom + 3, 1);
        e.mem.set_f32(atom + 4, 0.5);
        let record = e.mem.alloc(0x20);
        let cursor = cell(e, record);
args![Ptr::<()>::new(atom),
            Ptr::<()>::new(info),
            Ptr::<()>::new(cursor),
            Ptr::<()>::new(rows),
            Ptr::<()>::new(bodies)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_length_record_holds_the_directions_arms_and_the_stretch() {
        Diff::new(entry!(0x00d6_e300, sweep_ops::hkpbuildjacobianfromatoms::the_length_record_holds_the_directions_arms_and_the_stretch(Ptr, Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(EPSILON, f64::from(f32::EPSILON));
        e.set_global(SMALL_FLOAT, f32::EPSILON);
        e.set_global(ZERO_F32, 0.0f32);
        e.set_global(THREE_F32, 3.0f32);
        e.set_global(HALF_F32, 0.5f32);
        e.set_global(PI, f64::from_bits(0x4009_21fb_6000_0000));
        e.set_global(TWO_PI, f64::from_bits(0x4019_21fb_6000_0000));
        e.set_global(MINUS_ONE, -1.0f64);
        e.set_global(HALF, 0.5f64);
        e.set_global(TINY, 1e-16f64);
        e.set_global(LIMIT_SCALE, 0.25f64);
        e.set_global(MINUS_ONE_FLOAT, -1.0f32);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            e.mem.set_u32(
                SIGN_MASK_XYZ + 4 * lane,
                if lane < 3 { 0x8000_0000 } else { 0 },
            );
        }
        for axis in 0..3u32 {
            let mut vector = [0.0f32; 4];
            vector[axis as usize] = 1.0;
            store_vec(e, AXIS_TABLE + 0x10 * axis, vector);
        }
        for (index, offset) in [0x10u8, 0x20, 0x00, 0x10].into_iter().enumerate() {
            e.mem.set_u8(NEXT_AXIS_TABLE + index as u32, offset);
        }

        e.mem.set_f32(ANGLE_OFFSET_TABLE + 4, 0.5);
        e.mem.set_f32(AXIS_SIGN_TABLE - 4, -1.0);
        e.mem.set_f32(ANGLE_SCALE_TABLE + 4, 2.0);

        let points = spring_points();
        let info = info(e);
        let block = e.mem.alloc(0x50);
        for (index, point) in points.into_iter().enumerate() {
            store_vec(e, block + 0x10 * index as u32, point);
        }
        e.mem.set_f32(block + 0x40, 1.0);
        e.mem.set_f32(block + 0x44, 2.0);
        let record = e.mem.alloc(0x80);
        let cursor = cell(e, record);
args![Ptr::<()>::new(block), Ptr::<()>::new(info), Ptr::<()>::new(cursor)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_lowering_modifier_scales_the_info_copy_and_caps_the_node_entries() {
        Diff::new(entry!(0x00d6_ea70, sweep_ops::hkpbuildjacobianfromatoms::the_lowering_modifier_scales_the_info_copy_and_caps_the_node_entries(Ptr, Ptr, Ptr))).goes_by_address(&[0x00d7_2190]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let (kind, _contact) = [(0x16u16, true), (0x10, false)][0];

        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(EPSILON, f64::from(f32::EPSILON));
        e.set_global(SMALL_FLOAT, f32::EPSILON);
        e.set_global(ZERO_F32, 0.0f32);
        e.set_global(THREE_F32, 3.0f32);
        e.set_global(HALF_F32, 0.5f32);
        e.set_global(PI, f64::from_bits(0x4009_21fb_6000_0000));
        e.set_global(TWO_PI, f64::from_bits(0x4019_21fb_6000_0000));
        e.set_global(MINUS_ONE, -1.0f64);
        e.set_global(HALF, 0.5f64);
        e.set_global(TINY, 1e-16f64);
        e.set_global(LIMIT_SCALE, 0.25f64);
        e.set_global(MINUS_ONE_FLOAT, -1.0f32);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            e.mem.set_u32(
                SIGN_MASK_XYZ + 4 * lane,
                if lane < 3 { 0x8000_0000 } else { 0 },
            );
        }
        for axis in 0..3u32 {
            let mut vector = [0.0f32; 4];
            vector[axis as usize] = 1.0;
            store_vec(e, AXIS_TABLE + 0x10 * axis, vector);
        }
        for (index, offset) in [0x10u8, 0x20, 0x00, 0x10].into_iter().enumerate() {
            e.mem.set_u8(NEXT_AXIS_TABLE + index as u32, offset);
        }

        e.mem.set_f32(ANGLE_OFFSET_TABLE + 4, 0.5);
        e.mem.set_f32(AXIS_SIGN_TABLE - 4, -1.0);
        e.mem.set_f32(ANGLE_SCALE_TABLE + 4, 2.0);

            let log = Log::default();
            for callee in [BUILD_CONTACT_JACOBIAN, BUILD_NOT_CONTACT_JACOBIAN] {
                let sink = Rc::clone(&log);
                e.register_double(callee, move |e, a| {
                    let copy = if callee == BUILD_CONTACT_JACOBIAN {
                        a[1]
                    } else {
                        a[2]
                    };
                    let mut words = a.to_vec();
                    words.extend([0x24, 0x40, 0x44].map(|offset| e.mem.u32(copy + offset)));
                    sink.borrow_mut().push((callee, words));
                    Ret::default()
                });
            }
            let info = e.mem.alloc(0x80);
            for (offset, value) in [
                (0, 2.0f32),
                (4, 3.0),
                (0x24, 5.0),
                (0x40, 7.0),
                (0x44, 11.0),
            ] {
                e.mem.set_f32(info + offset, value);
            }
            let (atom, node) = modifier_atom(e, kind);
            e.mem.set_f32(atom + 0x20, 0.5);
            e.mem.set_f32(atom + 0x24, 0.25);
            e.mem.set_u16(node + 4, 2);
            e.mem.set_u16(node + 6, 1);
            e.mem.set_u8(node + 0xa, 0x20);
            e.mem.set_f32(node + 0x4c, 1.0);
            e.mem.set_f32(node + 0x6c, 10.0);
            e.mem.set_f32(node + 0x60, 100.0);
            e.mem.set_f32(node + 0x80, 5.0);
            let record = e.mem.alloc(0x40);
            let cursor = cell(e, record + 0x10);
args![Ptr::<()>::new(info), Ptr::<()>::new(atom), Ptr::<()>::new(cursor)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_scaling_modifier_wraps_the_jacobian_between_two_vector_records() {
        Diff::new(entry!(0x00d6_ecb0, sweep_ops::hkpbuildjacobianfromatoms::the_scaling_modifier_wraps_the_jacobian_between_two_vector_records(Ptr, Ptr, Ptr))).goes_by_address(&[0x00d7_1f90,0x00dc_ed90,0x00d7_2190]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(EPSILON, f64::from(f32::EPSILON));
        e.set_global(SMALL_FLOAT, f32::EPSILON);
        e.set_global(ZERO_F32, 0.0f32);
        e.set_global(THREE_F32, 3.0f32);
        e.set_global(HALF_F32, 0.5f32);
        e.set_global(PI, f64::from_bits(0x4009_21fb_6000_0000));
        e.set_global(TWO_PI, f64::from_bits(0x4019_21fb_6000_0000));
        e.set_global(MINUS_ONE, -1.0f64);
        e.set_global(HALF, 0.5f64);
        e.set_global(TINY, 1e-16f64);
        e.set_global(LIMIT_SCALE, 0.25f64);
        e.set_global(MINUS_ONE_FLOAT, -1.0f32);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            e.mem.set_u32(
                SIGN_MASK_XYZ + 4 * lane,
                if lane < 3 { 0x8000_0000 } else { 0 },
            );
        }
        for axis in 0..3u32 {
            let mut vector = [0.0f32; 4];
            vector[axis as usize] = 1.0;
            store_vec(e, AXIS_TABLE + 0x10 * axis, vector);
        }
        for (index, offset) in [0x10u8, 0x20, 0x00, 0x10].into_iter().enumerate() {
            e.mem.set_u8(NEXT_AXIS_TABLE + index as u32, offset);
        }

        e.mem.set_f32(ANGLE_OFFSET_TABLE + 4, 0.5);
        e.mem.set_f32(AXIS_SIGN_TABLE - 4, -1.0);
        e.mem.set_f32(ANGLE_SCALE_TABLE + 4, 2.0);

        let log = Log::default();
        let sink = Rc::clone(&log);
        e.register_double(PUSH_VECTOR_PAIR, move |e, a| {
            let mut words = a.to_vec();
            for pointer in &a[..2] {
                words.extend((0..4).map(|n| e.mem.u32(pointer + 4 * n)));
            }
            sink.borrow_mut().push((PUSH_VECTOR_PAIR, words));
            Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(BUILD_CONTACT_JACOBIAN, move |e, a| {
            let mut words = a.to_vec();
            words.extend([e.mem.u32(a[1] + 0x30), e.mem.u32(a[1] + 0x34)]);
            sink.borrow_mut().push((BUILD_CONTACT_JACOBIAN, words));
            Ret::default()
        });
        let info = e.mem.alloc(0x80);
        let body_a = e.mem.alloc(0x80);
        let body_b = e.mem.alloc(0x80);
        store_vec(e, body_a + 0x30, [1.0, 2.0, 3.0, 4.0]);
        store_vec(e, body_b + 0x30, [5.0, 6.0, 7.0, 8.0]);
        e.mem.set_u32(info + 0x30, body_a);
        e.mem.set_u32(info + 0x34, body_b);
        let (atom, _node) = modifier_atom(e, 0x16);
        e.mem.set_u16(atom + 0x12, 0x0207);
        store_vec(e, atom + 0x20, [2.0; 4]);
        store_vec(e, atom + 0x30, [3.0; 4]);
        let cursor = cell(e, 0x5000);
args![Ptr::<()>::new(atom), Ptr::<()>::new(info), Ptr::<()>::new(cursor)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn build_jacobian_from_center_of_mass_changer_modifier() {
        Diff::new(entry!(0x00d6_edf0, sweep_ops::hkpbuildjacobianfromatoms::build_jacobian_from_center_of_mass_changer_modifier(Ptr, Ptr, Ptr))).goes_by_address(&[0x00c7_f700,0x00d7_1f90,0x00cd_4cc0,0x00cd_5610,0x00cd_4c70,0x00c7_f750,0x00dc_ee10,0x00d6_f460]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(EPSILON, f64::from(f32::EPSILON));
        e.set_global(SMALL_FLOAT, f32::EPSILON);
        e.set_global(ZERO_F32, 0.0f32);
        e.set_global(THREE_F32, 3.0f32);
        e.set_global(HALF_F32, 0.5f32);
        e.set_global(PI, f64::from_bits(0x4009_21fb_6000_0000));
        e.set_global(TWO_PI, f64::from_bits(0x4019_21fb_6000_0000));
        e.set_global(MINUS_ONE, -1.0f64);
        e.set_global(HALF, 0.5f64);
        e.set_global(TINY, 1e-16f64);
        e.set_global(LIMIT_SCALE, 0.25f64);
        e.set_global(MINUS_ONE_FLOAT, -1.0f32);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            e.mem.set_u32(
                SIGN_MASK_XYZ + 4 * lane,
                if lane < 3 { 0x8000_0000 } else { 0 },
            );
        }
        for axis in 0..3u32 {
            let mut vector = [0.0f32; 4];
            vector[axis as usize] = 1.0;
            store_vec(e, AXIS_TABLE + 0x10 * axis, vector);
        }
        for (index, offset) in [0x10u8, 0x20, 0x00, 0x10].into_iter().enumerate() {
            e.mem.set_u8(NEXT_AXIS_TABLE + index as u32, offset);
        }

        e.mem.set_f32(ANGLE_OFFSET_TABLE + 4, 0.5);
        e.mem.set_f32(AXIS_SIGN_TABLE - 4, -1.0);
        e.mem.set_f32(ANGLE_SCALE_TABLE + 4, 2.0);

        let log = Log::default();
        e.register_double(SET_ROTATED_DIR, |e, a| {
            copy_vec(e, a[2], a[0]);
            Ret::default()
        });
        e.register_double(SET_CROSS_SKEW_SYMMETRIC, |e, a| {
            let source = load_vec(e, a[1]);
            for row in 0..3 {
                store_vec(e, a[0] + 0x10 * row, [source[row as usize]; 4]);
            }
            Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(SET_MUL_INVERSE, move |e, a| {
            sink.borrow_mut().push((SET_MUL_INVERSE, a.to_vec()));
            for row in 0..3 {
                copy_vec(e, a[1] + 0x10 * row, a[0] + 0x10 * row);
            }
            Ret::default()
        });
        e.register_double(SCALE_ROWS, |e, a| {
            let factor = e.mem.f32(a[1]);
            for row in 0..3 {
                let scaled = load_vec(e, a[0] + 0x10 * row).map(|lane| lane * factor);
                store_vec(e, a[0] + 0x10 * row, scaled);
            }
            Ret::default()
        });
        e.register_double(SET_MUL3, |e, a| {
            copy_vec(e, a[1], a[0]);
            Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(SET_CENTER_OF_MASS, move |e, a| {
            let mut words = a.to_vec();
            words.extend(a[..2].iter().map(|matrix| e.mem.u32(*matrix)));
            sink.borrow_mut().push((SET_CENTER_OF_MASS, words));
            Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(BUILD_NOT_CONTACT_JACOBIAN, move |e, a| {
            let mut words = a.to_vec();
            for buffer in [e.mem.u32(a[2] + 0x30), e.mem.u32(a[2] + 0x34)] {
                words.push(buffer);
                for offset in [0x10, 0x40] {
                    words.extend((0..4).map(|n| e.mem.u32(buffer + offset + 4 * n)));
                }
            }
            sink.borrow_mut().push((BUILD_NOT_CONTACT_JACOBIAN, words));
            Ret::default()
        });
        let info = e.mem.alloc(0x80);
        let body_a = e.mem.alloc(0x80);
        let body_b = e.mem.alloc(0x80);
        store_vec(e, body_a + 0x10, [10.0; 4]);
        store_vec(e, body_b + 0x10, [20.0; 4]);
        e.mem.set_u32(info + 0x30, body_a);
        e.mem.set_u32(info + 0x34, body_b);
        e.mem.set_u32(info + 0x38, 0x1111);
        e.mem.set_u32(info + 0x3c, 0x2222);
        let (atom, _node) = modifier_atom(e, 0x10);
        store_vec(e, atom + 0x20, [1.0, 2.0, 3.0, 0.0]);
        store_vec(e, atom + 0x30, [4.0, 5.0, 6.0, 0.0]);
        let cursor = cell(e, 0x6000);
args![Ptr::<()>::new(atom),
            Ptr::<()>::new(info),
            Ptr::<()>::new(cursor)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn build_jacobian_from_moving_surface_modifier() {
        Diff::new(entry!(
            0x00d6_f0c0,
            sweep_ops::hkpbuildjacobianfromatoms::build_jacobian_from_moving_surface_modifier(
                Ptr, Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00d7_2030, 0x00dc_edd0, 0x00d7_2190])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let second_body = [true, false][0];

            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(EPSILON, f64::from(f32::EPSILON));
            e.set_global(SMALL_FLOAT, f32::EPSILON);
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(PI, f64::from_bits(0x4009_21fb_6000_0000));
            e.set_global(TWO_PI, f64::from_bits(0x4019_21fb_6000_0000));
            e.set_global(MINUS_ONE, -1.0f64);
            e.set_global(HALF, 0.5f64);
            e.set_global(TINY, 1e-16f64);
            e.set_global(LIMIT_SCALE, 0.25f64);
            e.set_global(MINUS_ONE_FLOAT, -1.0f32);
            for lane in 0..4 {
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                e.mem.set_u32(
                    SIGN_MASK_XYZ + 4 * lane,
                    if lane < 3 { 0x8000_0000 } else { 0 },
                );
            }
            for axis in 0..3u32 {
                let mut vector = [0.0f32; 4];
                vector[axis as usize] = 1.0;
                store_vec(e, AXIS_TABLE + 0x10 * axis, vector);
            }
            for (index, offset) in [0x10u8, 0x20, 0x00, 0x10].into_iter().enumerate() {
                e.mem.set_u8(NEXT_AXIS_TABLE + index as u32, offset);
            }

            e.mem.set_f32(ANGLE_OFFSET_TABLE + 4, 0.5);
            e.mem.set_f32(AXIS_SIGN_TABLE - 4, -1.0);
            e.mem.set_f32(ANGLE_SCALE_TABLE + 4, 2.0);

            let log = Log::default();
            e.register_double(COPY_BODY_DATA, |e, a| {
                for word in 0..0x20 {
                    let value = e.mem.u32(a[1] + 4 * word);
                    e.mem.set_u32(a[0] + 4 * word, value);
                }
                Ret::default()
            });
            let sink = Rc::clone(&log);
            e.register_double(ADD_VELOCITY, move |e, a| {
                let mut words = a.to_vec();
                words.extend((0..4).map(|n| e.mem.u32(a[0] + 4 * n)));
                sink.borrow_mut().push((ADD_VELOCITY, words));
                Ret::default()
            });
            let sink = Rc::clone(&log);
            e.register_double(BUILD_CONTACT_JACOBIAN, move |e, a| {
                let mut words = a.to_vec();
                words.extend([e.mem.u32(a[1] + 0x30), e.mem.u32(a[1] + 0x34)]);
                sink.borrow_mut().push((BUILD_CONTACT_JACOBIAN, words));
                Ret::default()
            });
            let info = e.mem.alloc(0x80);
            let body_a = e.mem.alloc(0x80);
            let body_b = e.mem.alloc(0x80);
            store_vec(e, body_a + 0x10, [10.0; 4]);
            store_vec(e, body_b + 0x10, [20.0; 4]);
            e.mem.set_u32(info + 0x30, body_a);
            e.mem.set_u32(info + 0x34, body_b);
            e.mem.set_u32(info + 0x60, 0x1234_5678);
            e.mem.set_u32(info + 0x6c, u32::from(!second_body));
            let (atom, node) = modifier_atom(e, 0x16);
            store_vec(e, atom + 0x20, [1.0, 2.0, 3.0, 4.0]);
            e.mem.set_u16(node + 6, 1);
            e.mem.set_u8(node + 0xa, 3);
            store_vec(e, node + 0x40, [0.0, 1.0, 0.0, 0.0]);
            let record = e.mem.alloc(0x40);
            let cursor = cell(e, record + 0x10);
            args![
                Ptr::<()>::new(atom),
                Ptr::<()>::new(info),
                Ptr::<()>::new(cursor)
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn both_header_records_hold_the_ids_the_value_and_the_flag() {
        Diff::new(entry!(0x00d6_f2b0, sweep_ops::hkpbuildjacobianfromatoms::both_header_records_hold_the_ids_the_value_and_the_flag(Ptr, Ptr, f32, u8))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(EPSILON, f64::from(f32::EPSILON));
        e.set_global(MAX_FLOAT, f64::from(f32::MAX));
        for axis in 0..3u32 {
            let mut vector = [0.0f32; 4];
            vector[axis as usize] = 1.0;
            store_vec(e, AXIS_TABLE + 0x10 * axis, vector);
        }
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }

        let info = e.mem.alloc(0x80);
        e.mem.set_u32(info + 0x60, 0xaa);
        e.mem.set_u32(info + 0x6c, 0x1111_2222);
        e.mem.set_u32(info + 0x70, 0x3333_4444);
        let _plain = [true, false][0];
            let record = e.mem.alloc(0x20);
            e.mem.set_f32(record, 2.0);
            let cursor = cell(e, record);
args![Ptr::<()>::new(info), Ptr::<()>::new(cursor), 1.5, 7].to_vec()
}).run().assert_same();
    }

    #[test]
    fn build_jacobian_from_lin_motor_atom() {
        Diff::new(entry!(
            0x00d6_f300,
            sweep_ops::hkpbuildjacobianfromatoms::build_jacobian_from_lin_motor_atom(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00dd_0260, 0x00dc_fff0, 0x00dd_03c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(EPSILON, f64::from(f32::EPSILON));
            e.set_global(SMALL_FLOAT, f32::EPSILON);
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(PI, f64::from_bits(0x4009_21fb_6000_0000));
            e.set_global(TWO_PI, f64::from_bits(0x4019_21fb_6000_0000));
            e.set_global(MINUS_ONE, -1.0f64);
            e.set_global(HALF, 0.5f64);
            e.set_global(TINY, 1e-16f64);
            e.set_global(LIMIT_SCALE, 0.25f64);
            e.set_global(MINUS_ONE_FLOAT, -1.0f32);
            for lane in 0..4 {
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                e.mem.set_u32(
                    SIGN_MASK_XYZ + 4 * lane,
                    if lane < 3 { 0x8000_0000 } else { 0 },
                );
            }
            for axis in 0..3u32 {
                let mut vector = [0.0f32; 4];
                vector[axis as usize] = 1.0;
                store_vec(e, AXIS_TABLE + 0x10 * axis, vector);
            }
            for (index, offset) in [0x10u8, 0x20, 0x00, 0x10].into_iter().enumerate() {
                e.mem.set_u8(NEXT_AXIS_TABLE + index as u32, offset);
            }

            e.mem.set_f32(ANGLE_OFFSET_TABLE + 4, 0.5);
            e.mem.set_f32(AXIS_SIGN_TABLE - 4, -1.0);
            e.mem.set_f32(ANGLE_SCALE_TABLE + 4, 2.0);

            let log = Log::default();
            let sink = Rc::clone(&log);
            e.register_double(LINEAR_VELOCITY_BEGIN, move |e, a| {
                sink.borrow_mut().push((LINEAR_VELOCITY_BEGIN, a.to_vec()));
                let seen = [e.mem.u32(a[4] + 8), e.mem.u32(a[4] + 0xc)];
                sink.borrow_mut().push((0, seen.to_vec()));
                e.mem.set_f32(a[4], 0.125);
                Ret::default()
            });
            motor_double(e, &log, [5.0, 7.0, 2.0, 4.0, 8.0, 9.0]);
            spy(e, LINEAR_VELOCITY_COMMIT, &log);
            let info = e.mem.alloc(0x80);
            let limits = e.mem.alloc(0x40);
            e.mem.set_u32(limits, 0x1111);
            e.mem.set_u32(limits + 4, 0x2222);
            e.mem.set_u32(info + 0x64, limits);
            let first = e.mem.alloc(0x40);
            store_vec(e, first + 0x30, [4.0, 0.0, 0.0, 0.0]);
            let second = e.mem.alloc(0x40);
            store_vec(e, second + 0x30, [1.0, 0.0, 0.0, 0.0]);
            store_vec(e, second + 0x10, [1.0, 0.0, 0.0, 0.0]);
            let atom = e.mem.alloc(0x20);
            e.mem.set_u8(atom + 2, 1);
            e.mem.set_u8(atom + 3, 1);
            e.mem.set_u16(atom + 4, 0x10);
            e.mem.set_u16(atom + 6, 0x14);
            e.mem.set_f32(atom + 8, 2.5);
            e.mem.set_u32(atom + 0xc, 0xbeef);
            let record = e.mem.alloc(0x40);
            let cursor = cell(e, record);
            args![
                Ptr::<()>::new(atom),
                Ptr::<()>::new(info),
                Ptr::<()>::new(first),
                Ptr::<()>::new(second),
                Ptr::<()>::new(cursor)
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_body_copy_leaves_the_flag_bytes_and_quiets_the_float() {
        Diff::new(entry!(0x00d7_1f90, sweep_ops::hkpbuildjacobianfromatoms::the_body_copy_leaves_the_flag_bytes_and_quiets_the_float(Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(EPSILON, f64::from(f32::EPSILON));
        e.set_global(SMALL_FLOAT, f32::EPSILON);
        e.set_global(ZERO_F32, 0.0f32);
        e.set_global(THREE_F32, 3.0f32);
        e.set_global(HALF_F32, 0.5f32);
        e.set_global(PI, f64::from_bits(0x4009_21fb_6000_0000));
        e.set_global(TWO_PI, f64::from_bits(0x4019_21fb_6000_0000));
        e.set_global(MINUS_ONE, -1.0f64);
        e.set_global(HALF, 0.5f64);
        e.set_global(TINY, 1e-16f64);
        e.set_global(LIMIT_SCALE, 0.25f64);
        e.set_global(MINUS_ONE_FLOAT, -1.0f32);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            e.mem.set_u32(
                SIGN_MASK_XYZ + 4 * lane,
                if lane < 3 { 0x8000_0000 } else { 0 },
            );
        }
        for axis in 0..3u32 {
            let mut vector = [0.0f32; 4];
            vector[axis as usize] = 1.0;
            store_vec(e, AXIS_TABLE + 0x10 * axis, vector);
        }
        for (index, offset) in [0x10u8, 0x20, 0x00, 0x10].into_iter().enumerate() {
            e.mem.set_u8(NEXT_AXIS_TABLE + index as u32, offset);
        }

        e.mem.set_f32(ANGLE_OFFSET_TABLE + 4, 0.5);
        e.mem.set_f32(AXIS_SIGN_TABLE - 4, -1.0);
        e.mem.set_f32(ANGLE_SCALE_TABLE + 4, 2.0);

        let source = e.mem.alloc(0x80);
        let target = e.mem.alloc(0x80);
        for word in 0..0x20 {
            e.mem.set_u32(source + 4 * word, 0x1000_0000 + word);
            e.mem.set_u32(target + 4 * word, 0xaaaa_aaaa);
        }
        e.mem.set_u32(source + 8, 0x7f80_0001);
args![Ptr::<()>::new(target), Ptr::<()>::new(source)].to_vec()
}).run().assert_same();
    }
}

mod hkpboxboxcollisiondetection {
    const THREE_F32: u32 = 0x0101_7718;
    const HALF_F32: u32 = 0x0101_6248;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sweep_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const ABS_MASK: u32 = 0x0101_7d10;
    const ALIGNED_LIMIT: u32 = 0x010d_5378;
    const DIRECTION_LIMIT: u32 = 0x0107_d1b8;
    const DIRECTION_SCALE: u32 = 0x010c_e488;
    const EPSILON: u32 = 0x010c_9300;
    const FOUR: u32 = 0x0101_db80;
    const HALF: u32 = 0x0101_1588;
    const LENGTH_FILL: u32 = 0x010d_5360;
    const LENGTH_LIMIT: u32 = 0x010d_5364;
    const MINIMUM_SCALE: u32 = 0x0103_c7c8;
    const MINUS_TWO: u32 = 0x0106_d4c8;
    const NEARLY_ONE: u32 = 0x010d_5370;
    const NEIGHBOUR_MASKS: u32 = 0x010d_5350;
    const SIGN_ROWS: u32 = 0x010d_52d0;
    const SMALL_NEGATIVE: u32 = 0x010d_5368;
    const SMALL_POSITIVE: u32 = 0x0107_18c0;
    const THRESHOLD_SCALE: u32 = 0x0109_8bf8;
    const USED_UP: u32 = 0x0104_e148;
    const X87_SQRT: u32 = 0x00ec_6040;
    const FILLER_BITS: u32 = 0xdbb1_a2bc;
    const USED_UP_BITS: u32 = 0xff7f_ffee;
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;
    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;
    const FIND_IN_MANIFOLD: u32 = 0x00db_09b0;
    type Words = Rc<RefCell<Vec<Vec<u32>>>>;
    fn new_manifold(e: &mut Engine, entries: &[[u8; 2]]) -> u32 {
        let manifold = e.mem.alloc(0x30);
        for (index, entry) in entries.iter().enumerate() {
            e.mem.set_u8(manifold + 4 * index as u32, entry[0]);
            e.mem.set_u8(manifold + 4 * index as u32 + 1, entry[1]);
        }
        e.mem.set_u8(manifold + 0x21, entries.len() as u8);
        e.mem.set_u8(manifold + 0x22, 0xaa);
        manifold
    }
    #[test]
    fn packs_signs_and_axes_of_both_vectors() {
        Diff::new(entry!(
            0x00db_0dc0,
            sweep_ops::hkpboxboxcollisiondetection::packs_signs_and_axes_of_both_vectors(
                Ptr, Ptr, Ptr, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(EPSILON, f64::from(f32::EPSILON));
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(LENGTH_LIMIT, f32::from_bits(0x4479_ffff));
            e.mem.set_u32(LENGTH_FILL, FILLER_BITS);
            e.set_global(MINUS_TWO, -2.0f64);
            e.set_global(FOUR, 4.0f64);
            e.set_global(NEARLY_ONE, f64::from_bits(0x3fef_ffff_c000_0000));
            e.set_global(HALF, 0.5f64);
            e.set_global(DIRECTION_SCALE, f64::from_bits(0x3f81_9999_a000_0000));
            e.set_global(DIRECTION_LIMIT, f64::from_bits(0x3fee_6666_6000_0000));
            e.set_global(MINIMUM_SCALE, f64::from_bits(0x3fa9_9999_a000_0000));
            e.set_global(ALIGNED_LIMIT, f64::from_bits(0x3fef_5c29_0000_0000));
            let masks: [u16; 7] = [0x50, 0x30, 0x60, 0x10, 0x20, 0x40, 0x00];
            for (index, word) in masks.into_iter().enumerate() {
                e.mem.set_u16(NEIGHBOUR_MASKS + 2 * index as u32, word);
            }
            e.set_global(THRESHOLD_SCALE, f64::from_bits(0x3fef_f7ce_e000_0000));
            e.mem.set_u32(SMALL_POSITIVE, 0x3727_c5ac);
            e.mem.set_u32(SMALL_NEGATIVE, 0xb727_c5ac);
            e.mem.set_u32(USED_UP, USED_UP_BITS);
            for lane in 0..4 {
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }
            for row in 0..8u32 {
                let sign = |bit: u32| if row & bit != 0 { -1.0 } else { 1.0 };
                store_vec(e, SIGN_ROWS + 0x10 * row, [sign(1), sign(2), sign(4), 0.0]);
            }
            e.register_double(X87_SQRT, |_, a| {
                let mut next = 0;
                Ret {
                    st0: f64::take(a, &mut next).sqrt(),
                    ..Ret::default()
                }
            });

            let a = e.mem.alloc(0x10);
            let b = e.mem.alloc(0x10);
            let out = e.mem.alloc(4);
            store_vec(e, a, [-1.0, 2.0, 3.0, 0.0]);
            store_vec(e, b, [1.0, -2.0, 5.0, 0.0]);
            args![
                Ptr::<()>::new(b),
                Ptr::<()>::new(out),
                Ptr::<()>::new(a),
                1,
                2
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn packs_sign_bits_and_the_side_flag() {
        Diff::new(entry!(0x00db_0e50, sweep_ops::hkpboxboxcollisiondetection::packs_sign_bits_and_the_side_flag(Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(EPSILON, f64::from(f32::EPSILON));
        e.set_global(ZERO_F32, 0.0f32);
        e.set_global(THREE_F32, 3.0f32);
        e.set_global(HALF_F32, 0.5f32);
        e.set_global(LENGTH_LIMIT, f32::from_bits(0x4479_ffff));
        e.mem.set_u32(LENGTH_FILL, FILLER_BITS);
        e.set_global(MINUS_TWO, -2.0f64);
        e.set_global(FOUR, 4.0f64);
        e.set_global(NEARLY_ONE, f64::from_bits(0x3fef_ffff_c000_0000));
        e.set_global(HALF, 0.5f64);
        e.set_global(DIRECTION_SCALE, f64::from_bits(0x3f81_9999_a000_0000));
        e.set_global(DIRECTION_LIMIT, f64::from_bits(0x3fee_6666_6000_0000));
        e.set_global(MINIMUM_SCALE, f64::from_bits(0x3fa9_9999_a000_0000));
        e.set_global(ALIGNED_LIMIT, f64::from_bits(0x3fef_5c29_0000_0000));
        let masks: [u16; 7] = [0x50, 0x30, 0x60, 0x10, 0x20, 0x40, 0x00];
        for (index, word) in masks.into_iter().enumerate() {
            e.mem.set_u16(NEIGHBOUR_MASKS + 2 * index as u32, word);
        }
        e.set_global(THRESHOLD_SCALE, f64::from_bits(0x3fef_f7ce_e000_0000));
        e.mem.set_u32(SMALL_POSITIVE, 0x3727_c5ac);
        e.mem.set_u32(SMALL_NEGATIVE, 0xb727_c5ac);
        e.mem.set_u32(USED_UP, USED_UP_BITS);
        for lane in 0..4 {
            e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }
        for row in 0..8u32 {
            let sign = |bit: u32| if row & bit != 0 { -1.0 } else { 1.0 };
            store_vec(
                e,
                SIGN_ROWS + 0x10 * row,
                [sign(1), sign(2), sign(4), 0.0],
            );
        }
        e.register_double(X87_SQRT, |_, a| {
            let mut next = 0;
            Ret {
                st0: f64::take(a, &mut next).sqrt(),
                ..Ret::default()
            }
        });

        let v = e.mem.alloc(0x10);
        store_vec(e, v, [-1.0, 1.0, -1.0, -5.0]);
args![Ptr::<()>::new(v), 0].to_vec()
}).run().assert_same();
    }

    #[test]
    fn runs_the_helper_for_the_four_side_combinations() {
        Diff::new(entry!(
            0x00db_1d90,
            sweep_ops::hkpboxboxcollisiondetection::runs_the_helper_for_the_four_side_combinations(
                Ptr, Ptr, u32, u32, u32, u32, Ptr, Ptr, f32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(EPSILON, f64::from(f32::EPSILON));
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(LENGTH_LIMIT, f32::from_bits(0x4479_ffff));
            e.mem.set_u32(LENGTH_FILL, FILLER_BITS);
            e.set_global(MINUS_TWO, -2.0f64);
            e.set_global(FOUR, 4.0f64);
            e.set_global(NEARLY_ONE, f64::from_bits(0x3fef_ffff_c000_0000));
            e.set_global(HALF, 0.5f64);
            e.set_global(DIRECTION_SCALE, f64::from_bits(0x3f81_9999_a000_0000));
            e.set_global(DIRECTION_LIMIT, f64::from_bits(0x3fee_6666_6000_0000));
            e.set_global(MINIMUM_SCALE, f64::from_bits(0x3fa9_9999_a000_0000));
            e.set_global(ALIGNED_LIMIT, f64::from_bits(0x3fef_5c29_0000_0000));
            let masks: [u16; 7] = [0x50, 0x30, 0x60, 0x10, 0x20, 0x40, 0x00];
            for (index, word) in masks.into_iter().enumerate() {
                e.mem.set_u16(NEIGHBOUR_MASKS + 2 * index as u32, word);
            }
            e.set_global(THRESHOLD_SCALE, f64::from_bits(0x3fef_f7ce_e000_0000));
            e.mem.set_u32(SMALL_POSITIVE, 0x3727_c5ac);
            e.mem.set_u32(SMALL_NEGATIVE, 0xb727_c5ac);
            e.mem.set_u32(USED_UP, USED_UP_BITS);
            for lane in 0..4 {
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }
            for row in 0..8u32 {
                let sign = |bit: u32| if row & bit != 0 { -1.0 } else { 1.0 };
                store_vec(e, SIGN_ROWS + 0x10 * row, [sign(1), sign(2), sign(4), 0.0]);
            }
            e.register_double(X87_SQRT, |_, a| {
                let mut next = 0;
                Ret {
                    st0: f64::take(a, &mut next).sqrt(),
                    ..Ret::default()
                }
            });

            let keys = Words::default();
            let sink = Rc::clone(&keys);
            e.register_double(FIND_IN_MANIFOLD, move |e, a| {
                sink.borrow_mut().push(vec![
                    u32::from(e.mem.u8(a[2])),
                    u32::from(e.mem.u8(a[2] + 1)),
                ]);
                e.mem.set_u8(a[1], 1);
                Ret {
                    eax: a[1],
                    ..Ret::default()
                }
            });
            let a = e.mem.alloc(0x10);
            let b = e.mem.alloc(0x10);
            store_vec(e, a, [-1.0, 2.0, 3.0, 0.0]);
            store_vec(e, b, [1.0, -2.0, 5.0, 0.0]);
            let manifold = new_manifold(e, &[]);

            args![
                Ptr::<()>::new(0x1000),
                Ptr::<()>::new(manifold),
                1,
                2,
                0,
                2,
                Ptr::<()>::new(a),
                Ptr::<()>::new(b),
                0.5
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkversionutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sweep_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const LAYOUT_CONSTRUCT: u32 = 0x00dc_1670;
    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
    const MAP_DESTRUCT: u32 = 0x00a2_9680;
    const MAP_RESERVE: u32 = 0x00cb_1fe0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const PREPARE_CLASSES: u32 = 0x00e0_4d90;
    type Events = crate::Observations<(&'static str, Vec<u32>)>;
    fn install_router(e: &mut Engine, events: &Events) -> (u32, u32) {
        let router = e.mem.alloc(0x20);
        let allocator_b = e.mem.alloc(8);
        let allocator_c = e.mem.alloc(8);
        e.mem.set_u32(router + 0x10, allocator_b);
        e.mem.set_u32(router + 0xc, allocator_c);
        e.mem.set_u32(allocator_b, ROUTER_TABLE_B);
        e.mem.set_u32(allocator_c, ROUTER_TABLE_C);
        let mut table = vec![0u32; 5];
        table[1] = DOUBLES;
        table[4] = DOUBLES + 0x10;
        e.put_vtable(ROUTER_TABLE_B, &table);
        let mut table = vec![0u32; 5];
        table[4] = DOUBLES + 0x20;
        e.put_vtable(ROUTER_TABLE_C, &table);
        let kept = events.clone();
        e.register_double(DOUBLES, move |e, a| {
            kept.borrow_mut().push(("alloc", a.to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        tag_calls(e, events, DOUBLES + 0x10, "free", 0);
        tag_calls(e, events, DOUBLES + 0x20, "free_temporary", 0);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        (allocator_b, allocator_c)
    }
    fn tag_calls(e: &mut Engine, events: &Events, addr: u32, tag: &'static str, answer: u32) {
        let kept = events.clone();
        e.register_double(addr, move |_, a| {
            kept.borrow_mut().push((tag, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }
    const DOUBLES: u32 = 0x0064_0000;
    const ROUTER_TABLE_B: u32 = 0x0062_0000;
    const ROUTER_TABLE_C: u32 = 0x0062_1000;
    #[test]
    fn the_map_starts_as_zero_zero_minus_one() {
        Diff::new(entry!(
            0x00dc_1230,
            sweep_ops::hkversionutil::the_map_starts_as_zero_zero_minus_one(Ptr, u32)
        ))
        .goes_by_address(&[0x00e0_4d90, 0x00c8_5750, 0x00cb_1fe0, 0x00cb_1a90])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let events: Events = Rc::new(RefCell::new(Vec::new()));
            install_router(e, &events);
            tag_calls(e, &events, PREPARE_CLASSES, "prepare", 0);
            tag_calls(e, &events, LAYOUT_CONSTRUCT, "layout", 0);
            let seen = Rc::new(RefCell::new(Vec::new()));
            let kept = seen.clone();
            e.register_double(MAP_RESERVE, move |e, a| {
                *kept.borrow_mut() =
                    vec![e.mem.u32(a[0]), e.mem.u32(a[0] + 4), e.mem.u32(a[0] + 8)];
                Ret::default()
            });
            tag_calls(e, &events, MAP_CLEAR_AND_DEALLOCATE, "clear", 0);
            tag_calls(e, &events, MAP_DESTRUCT, "destruct", 0);
            let classes = e.mem.alloc(8);
            args![Ptr::<()>::new(classes), 3].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpmoppraybundlevirtualmachine {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sweep_ops::layouts::HkpMoppRayBundleVirtualMachine;
    use engine_typed::havok::{sweep_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const ALL_BITS: u32 = 0x010c_e1c0;
    const FLOAT_16: u32 = 0x0101_e57c;
    const FLOAT_2: u32 = 0x0101_62c0;
    const FLOAT_255: u32 = 0x0102_3cd8;
    const FLOAT_4: u32 = 0x0101_e570;
    const FLOAT_510: u32 = 0x010d_7ba0;
    const FLOAT_8: u32 = 0x0102_918c;
    const INIT_FLAG: u32 = 0x0126_9cbe;
    const ONES: u32 = 0x010c_7170;
    const ONE_FLOAT: u32 = 0x0101_2068;
    const RAY_LANE_MASKS: u32 = 0x010c_92e0;
    const SCALE_DOUBLE: u32 = 0x010d_5198;
    const SIGN_BITS: u32 = 0x010c_44d0;
    fn splat(word: u32) -> Lanes {
        [word; 4]
    }
    fn st(e: &mut Engine, address: u32, v: Lanes) {
        for (lane, word) in v.iter().enumerate() {
            e.mem.set_u32(address.wrapping_add(4 * lane as u32), *word);
        }
    }
    type Lanes = [u32; 4];
    fn put(e: &mut Engine, address: u32, v: [f32; 4]) {
        for (i, x) in v.iter().enumerate() {
            e.mem.set_f32(address + 4 * i as u32, *x);
        }
    }
    #[test]
    fn query_ray_bundle() {
        Diff::new(entry!(
            0x00dd_4870,
            sweep_ops::hkpmoppraybundlevirtualmachine::query_ray_bundle(
                Ptr<HkpMoppRayBundleVirtualMachine>,
                Ptr,
                Ptr,
                Ptr,
                Ptr,
                Ptr,
                Ptr,
            ) -> Ptr
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            for (address, value) in [
                (ONE_FLOAT, 1.0),
                (FLOAT_255, 255.0),
                (FLOAT_510, 510.0),
                (FLOAT_2, 2.0),
                (FLOAT_4, 4.0),
                (FLOAT_8, 8.0),
                (FLOAT_16, 16.0),
            ] {
                e.mem.set_f32(address, value);
            }
            e.mem.set_f64(SCALE_DOUBLE, 1.0 / 65536.0);
            st(e, ALL_BITS, splat(u32::MAX));
            st(e, ONES, splat(1.0f32.to_bits()));
            st(e, SIGN_BITS, splat(0x8000_0000));
            for (lane, bit) in [1u32, 2, 4, 8].into_iter().enumerate() {
                e.mem.set_u32(RAY_LANE_MASKS + 4 * lane as u32, bit);
            }
            e.mem.set_u8(INIT_FLAG, 1);

            let this = e.mem.alloc(0xe0);
            let (result, container, info, rays, output, mask) = (
                e.mem.alloc(0x10),
                e.mem.alloc(0x10),
                e.mem.alloc(0x40),
                e.mem.alloc(0x70),
                e.mem.alloc(0x140),
                e.mem.alloc(0x10),
            );
            let code = e.mem.alloc(0x10);
            e.mem.set_u8(code, 0x0d);
            e.mem.set_u32(info + 0x20, code);
            put(e, info + 0x10, [1.0, 2.0, 3.0, 2.0]);
            for vector in 0..6 {
                put(e, rays + 0x10 * vector, [10.0 + vector as f32; 4]);
            }
            st(e, mask, [u32::MAX, 0, u32::MAX, 0]);
            let seen = Rc::new(RefCell::new(Vec::new()));
            let log = Rc::clone(&seen);
            e.register_double(0x00dd_3210, move |e, a| {
                let block = a[3];
                let words: Vec<u32> = (0..28).map(|i| e.mem.u32(block + 4 * i)).collect();
                let state: Vec<u32> = (0..14).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
                log.borrow_mut().push((a.to_vec(), words, state));

                let this = a[0];
                e.mem.set_u32(this + 0xa4, u32::MAX);
                Ret::default()
            });
            args![
                Ptr::<()>::new(this),
                Ptr::<()>::new(result),
                Ptr::<()>::new(container),
                Ptr::<()>::new(info),
                Ptr::<()>::new(rays),
                Ptr::<()>::new(output),
                Ptr::<()>::new(mask)
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkstatisticsprocess {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sweep_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const ARRAY_STREAM_WRITER_CONSTRUCTOR: u32 = 0x00cc_06f0;
    const ARRAY_STREAM_WRITER_DESTRUCTOR: u32 = 0x00cc_0780;
    const FRAME_INFO_CONSTRUCTOR: u32 = 0x00e0_c320;
    const GET_TICKS_PER_SECOND: u32 = 0x00d6_0580;
    const LAYOUT_RULES_COPY: u32 = 0x00dc_1680;
    const MAP_CLEANUP: u32 = 0x00a2_9680;
    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
    const MAP_RESERVE: u32 = 0x00cb_1fe0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const OARCHIVE_WRITE_32: u32 = 0x00d6_0940;
    const OARCHIVE_WRITE_32U: u32 = 0x00d6_0960;
    const OARCHIVE_WRITE_BYTE: u32 = 0x00d6_05d0;
    const OARCHIVE_WRITE_RAW: u32 = 0x00d6_07b0;
    const PROCESS_FACTORY_REGISTER: u32 = 0x00dd_9380;
    const READ_MONITOR_RANGE: u32 = 0x00e0_cd20;
    const STRING_MAP_ARRAY_CONSTRUCTOR: u32 = 0x00e0_f6e0;
    const STRING_MAP_ELEMENT_CONSTRUCTOR: u32 = 0x00e0_bf20;
    const STRING_PTR_ASSIGN: u32 = 0x00cb_0c10;
    const STRING_PTR_DESTRUCTOR: u32 = 0x00cb_0c00;
    const THOUSAND: u32 = 0x0101_7b70;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const WRITE_OBJECT: u32 = 0x00e0_bd40;
    const ALLOCATE_SLOT: u32 = 0x0f00_000c;
    const FREE_SLOT: u32 = 0x0f00_0010;
    type Log = crate::Observations<(u32, Vec<u32>)>;
    fn answer(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    fn logging(e: &mut Engine, log: &Log, address: u32, result: u32) {
        let l = Rc::clone(log);
        e.register_double(address, move |_, a| {
            l.borrow_mut().push((address, a.to_vec()));
            answer(result)
        });
    }
    #[test]
    fn hk_monitor_stream_string_map_destructor() {
        Diff::new(entry!(
            0x00dd_c870,
            sweep_ops::hkstatisticsprocess::hk_monitor_stream_string_map_destructor(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00cb_0c00])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0101_7000, 0x1000);
            e.map(0x0126_8000, 0x2000);
            e.mem.set_f64(THOUSAND, 1000.0);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let l = Rc::clone(&log);
            e.register_double(ALLOCATE_SLOT, move |e, a| {
                let requested = e.mem.u32(a[1]);
                l.borrow_mut().push((ALLOCATE_SLOT, vec![requested]));
                e.mem.set_u32(a[1], requested + 4);
                answer(e.mem.alloc(requested + 4))
            });
            let l = Rc::clone(&log);
            e.register_double(FREE_SLOT, move |_, a| {
                l.borrow_mut().push((FREE_SLOT, a[1..].to_vec()));
                Ret::default()
            });
            let vtable = e.mem.alloc(0x40);
            e.mem.set_u32(vtable + 0xc, ALLOCATE_SLOT);
            e.mem.set_u32(vtable + 0x10, FREE_SLOT);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| answer(router));

            let l = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                l.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
                let (array, element_size) = (a[1], a[2]);
                let size = e.mem.u32(array + 4);
                let capacity = (size * 2).max(1);
                let data = e.mem.alloc(capacity * element_size);
                if size > 0 {
                    let old = e.mem.u32(array);
                    let kept = e.mem.bytes(old, size * element_size);
                    e.mem.write(data, &kept);
                }
                e.mem.set_u32(array, data);
                e.mem.set_u32(array + 8, capacity);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(STRING_MAP_ARRAY_CONSTRUCTOR, move |e, a| {
                l.borrow_mut()
                    .push((STRING_MAP_ARRAY_CONSTRUCTOR, a.to_vec()));
                e.mem.set_u32(a[0], 0);
                e.mem.set_u32(a[0] + 4, 0);
                e.mem.set_u32(a[0] + 8, 0x8000_0000);
                answer(a[0])
            });
            for address in [
                FRAME_INFO_CONSTRUCTOR,
                GET_TICKS_PER_SECOND,
                ARRAY_STREAM_WRITER_CONSTRUCTOR,
                ARRAY_STREAM_WRITER_DESTRUCTOR,
                LAYOUT_RULES_COPY,
                WRITE_OBJECT,
                ARRAY_RESERVE,
                MAP_RESERVE,
                MAP_CLEAR_AND_DEALLOCATE,
                MAP_CLEANUP,
                STRING_MAP_ELEMENT_CONSTRUCTOR,
                READ_MONITOR_RANGE,
                STRING_PTR_ASSIGN,
                STRING_PTR_DESTRUCTOR,
                OARCHIVE_WRITE_32U,
                OARCHIVE_WRITE_32,
                OARCHIVE_WRITE_RAW,
                OARCHIVE_WRITE_BYTE,
                PROCESS_FACTORY_REGISTER,
                TLS_GET_VALUE,
            ] {
                logging(e, &log, address, 0);
            }

            let map = e.mem.alloc(12);
            let data = e.mem.alloc(0x40);
            e.mem.set_u32(map, data);
            e.mem.set_u32(map + 4, 3);
            e.mem.set_u32(map + 8, 4);
            args![Ptr::<()>::new(map)].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpshapedisplaybuilder {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sweep_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const ABSOLUTE_MASK: u32 = 0x0101_7d10;
    const ARRAY_GROW: u32 = 0x00c9_0940;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const BOUNDS_CONSTRUCTOR: u32 = 0x00de_4f20;
    const BOUNDS_TOLERANCE: u32 = 0x0101_7d00;
    const BOX_CONSTRUCTOR: u32 = 0x00de_1f50;
    const CAPSULE_CONSTRUCTOR: u32 = 0x00d2_2dc0;
    const CONVEX_CONSTRUCTOR: u32 = 0x00de_1d20;
    const CYLINDER_CONSTRUCTOR: u32 = 0x00d5_8510;
    const CYLINDER_RADIUS: u32 = 0x00d5_71a0;
    const DOUBLE_ONE: u32 = 0x0101_2070;
    const RAW_GEOMETRY_CONSTRUCTOR: u32 = 0x00cc_e5e0;
    const ROUTER: u32 = 0x00c8_5750;
    const SET_MUL: u32 = 0x00cb_2240;
    const SET_TRANSFORM: u32 = 0x00c6_cd60;
    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;
    const SMALL_FLOAT: u32 = 0x0101_3ea4;
    const SPHERE_CONSTRUCTOR: u32 = 0x00e0_af50;
    fn rig(e: &mut Engine) -> Rig {
        let log = new_log();
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE);
        e.mem.set_u32(vtable + 0x10, DEALLOCATE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        let scratch = e.mem.alloc(0x400);
        e.mem.set_u32(router, scratch);
        log_double(e, &log, ROUTER, router);
        let allocations = Rc::clone(&log);
        e.register_double(ALLOCATE, move |e, a| {
            allocations.borrow_mut().push((ALLOCATE, a.to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        log_double(e, &log, DEALLOCATE, 0);
        let growths = Rc::clone(&log);
        e.register_double(ARRAY_GROW, move |e, a| {
            growths.borrow_mut().push((ARRAY_GROW, a.to_vec()));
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
        let reserves = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            reserves.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
            let size = e.mem.u32(a[1] + 4);
            let old = e.mem.u32(a[1]);
            let block = e.mem.alloc(a[2] * a[3]);
            for index in 0..size * a[3] / 4 {
                let word = e.mem.u32(old + 4 * index);
                e.mem.set_u32(block + 4 * index, word);
            }
            e.mem.set_u32(a[1], block);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
        let positions = Rc::clone(&log);
        e.register_double(SET_TRANSFORMED_POS, move |e, a| {
            positions
                .borrow_mut()
                .push((SET_TRANSFORMED_POS, a.to_vec()));
            let point = load_vec(e, a[2]);
            let shift = load_vec(e, a[1] + 0x30);
            store_vec(e, a[0], zip_with(point, shift, |x, y| x + y));
            Ret::default()
        });
        log_double(e, &log, SET_TRANSFORM, 0);
        log_double(e, &log, SET_MUL, 0);
        for address in [
            SPHERE_CONSTRUCTOR,
            BOX_CONSTRUCTOR,
            CAPSULE_CONSTRUCTOR,
            CYLINDER_CONSTRUCTOR,
            BOUNDS_CONSTRUCTOR,
            CONVEX_CONSTRUCTOR,
            RAW_GEOMETRY_CONSTRUCTOR,
        ] {
            let constructions = Rc::clone(&log);
            e.register_double(address, move |e, a| {
                constructions.borrow_mut().push((address, a.to_vec()));
                if address == CONVEX_CONSTRUCTOR {
                    e.mem.set_u32(a[0] + 8, a[1]);
                }
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
        }
        let radii = Rc::clone(&log);
        e.register_double(CYLINDER_RADIUS, move |_, a| {
            radii.borrow_mut().push((CYLINDER_RADIUS, a.to_vec()));
            Ret {
                st0: 0.5,
                ..Ret::default()
            }
        });
        e.set_global(SMALL_FLOAT, 0.01f32);
        e.set_global(HALF_F32, 0.5f32);
        e.set_global(BOUNDS_TOLERANCE, 0.001f32);
        e.set_global(DOUBLE_ONE, 1.0f64);
        store_bits(e, ABSOLUTE_MASK, [0x7fff_ffff; 4]);
        let builder = e.mem.alloc(0x20);
        e.mem.set_u32(builder + 8, 0x1111);
        e.mem.set_u32(builder + 0xc, 0x2222);
        let transform = e.mem.alloc(0x40);
        store_vec(e, transform + 0x30, TRANSLATION);
        let array = e.mem.alloc(0x10);
        Rig {
            log,
            builder,
            transform,
            array,
            allocator,
            router,
            scratch,
        }
    }
    const ALLOCATE: u32 = 0x0a20_0004;
    const DEALLOCATE: u32 = 0x0a20_0010;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Rig {
        log: Log,
        builder: u32,
        transform: u32,
        array: u32,
        allocator: u32,
        router: u32,
        scratch: u32,
    }
    const TRANSLATION: Vec4 = [1.0, 2.0, 3.0, 0.0];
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
    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    pub(crate) type Vec4 = [f32; 4];
    pub(crate) fn store_bits(e: &mut Engine, addr: u32, v: [u32; 4]) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_u32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
        std::array::from_fn(|lane| f(a[lane], b[lane]))
    }
    pub(crate) const HALF_F32: u32 = 0x0101_6248;
    fn box_shape(e: &mut Engine) -> u32 {
        let shape = shape_of(e, 4);
        store_vec(e, shape + 0x20, [1.0, 2.0, 3.0, 0.0]);
        shape
    }

    fn shape_of(e: &mut Engine, kind: u32) -> u32 {
        let shape = e.mem.alloc(0x100);
        e.mem.set_u32(shape + 0xc, kind);
        shape
    }
    pub(crate) fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
        std::array::from_fn(|lane| e.mem.u32(addr + 4 * lane as u32))
    }
    #[test]
    fn forgetting_the_raw_geometry_clears_the_word() {
        Diff::new(entry!(
            0x00dd_fbb0,
            sweep_ops::hkpshapedisplaybuilder::forgetting_the_raw_geometry_clears_the_word(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 0x10, 0x1234);
            args![Ptr::<()>::new(this)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_shape_display_builder_get_current_raw_geometry() {
        Diff::new(entry!(0x00dd_fc30, sweep_ops::hkpshapedisplaybuilder::hkp_shape_display_builder_get_current_raw_geometry(Ptr, Ptr) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let rig = rig(e);
        e.mem.set_u32(rig.builder + 0x10, 0x1234);
args![Ptr::<()>::new(rig.builder),
            Ptr::<()>::new(rig.array)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_shape_display_builder_build_display_geometries() {
        Diff::new(entry!(
            0x00de_0f90,
            sweep_ops::hkpshapedisplaybuilder::hkp_shape_display_builder_build_display_geometries(
                Ptr, Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00dd_fbb0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let rig = rig(e);
            let matrices = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&matrices);
            e.register_double(SET_TRANSFORM, move |e, a| {
                let mut words = Vec::new();
                for row in 0..4 {
                    words.push(load_bits(e, a[1] + 16 * row));
                }
                sink.borrow_mut().push(words);
                Ret::default()
            });
            let shape = box_shape(e);
            e.mem.set_u32(rig.builder + 0x10, 0x77);
            e.mem.set_u32(rig.array + 4, 9);
            args![
                Ptr::<()>::new(rig.builder),
                Ptr::<()>::new(shape),
                Ptr::<()>::new(rig.array)
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkadeltacompressedanimationclass {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sweep_ops;

    use std::rc::Rc;
    const BASE_DESTRUCTOR: u32 = 0x00df_b720;
    const FREE_ARRAY: u32 = 0x00cc_0010;
    const FREE_BLOCK: u32 = 0x00cc_0008;
    type Log = crate::Observations<(u32, Vec<u32>)>;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn array(e: &mut Engine, header: u32, capacity: u32, element: u32, owned: bool) -> u32 {
        let data = e.mem.alloc(capacity * element);
        e.mem.set_u32(header, data);
        e.mem.set_u32(header + 4, 2);
        e.mem
            .set_u32(header + 8, capacity | if owned { 0 } else { 0x8000_0000 });
        data
    }
    #[test]
    fn hka_delta_compressed_animation_scalar_deleting_destructor() {
        Diff::new(entry!(0x00df_bb80, sweep_ops::hkadeltacompressedanimationclass::hka_delta_compressed_animation_scalar_deleting_destructor(Ptr, u8) -> Ptr)).goes_by_address(&[0x00c8_5750,0x00df_b720]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let others: &[u32] = &[BASE_DESTRUCTOR];

        e.map(0x0100_0000, 0x0030_0000);
        let log: Log = Rc::default();
        let vtable = e.mem.alloc(0x20);
        let alloc = e.mem.alloc(0x10);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(alloc, vtable);
        e.mem.set_u32(vtable + 8, FREE_BLOCK);
        e.mem.set_u32(vtable + 0x10, FREE_ARRAY);
        e.mem.set_u32(router + 0x10, alloc);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        for address in [FREE_BLOCK, FREE_ARRAY]
            .iter()
            .chain(others.iter())
            .copied()
        {
            let log = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        let ( _log, _alloc) = (log, alloc);
        let this = e.mem.alloc(0x80);
        let _data = array(e, this + 0x6c, 12, 1, true);
args![Ptr::<()>::new(this), 0].to_vec()
}).run().assert_same();
    }
}

mod hkainterleaveduncompressedanimationclass {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sweep_ops;

    use std::rc::Rc;
    const BASE_DESTRUCTOR: u32 = 0x00df_b720;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const FREE_ARRAY: u32 = 0x00cc_0010;
    const FREE_BLOCK: u32 = 0x00cc_0008;
    type Log = crate::Observations<(u32, Vec<u32>)>;
    fn array(e: &mut Engine, header: u32, capacity: u32, element: u32, owned: bool) -> u32 {
        let data = e.mem.alloc(capacity * element);
        e.mem.set_u32(header, data);
        e.mem.set_u32(header + 4, 2);
        e.mem
            .set_u32(header + 8, capacity | if owned { 0 } else { 0x8000_0000 });
        data
    }
    #[test]
    fn hka_interleaved_uncompressed_animation_destructor() {
        Diff::new(entry!(0x00df_e360, sweep_ops::hkainterleaveduncompressedanimationclass::hka_interleaved_uncompressed_animation_destructor(Ptr))).goes_by_address(&[0x00c8_5750,0x00df_b720]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let others: &[u32] = &[BASE_DESTRUCTOR];

        e.map(0x0100_0000, 0x0030_0000);
        let log: Log = Rc::default();
        let vtable = e.mem.alloc(0x20);
        let alloc = e.mem.alloc(0x10);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(alloc, vtable);
        e.mem.set_u32(vtable + 8, FREE_BLOCK);
        e.mem.set_u32(vtable + 0x10, FREE_ARRAY);
        e.mem.set_u32(router + 0x10, alloc);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        for address in [FREE_BLOCK, FREE_ARRAY]
            .iter()
            .chain(others.iter())
            .copied()
        {
            let log = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        let ( _log, _alloc) = (log, alloc);
        let this = e.mem.alloc(0x50);
        let _floats = array(e, this + 0x34, 6, 4, true);
        let _transforms = array(e, this + 0x28, 3, 0x30, true);
args![Ptr::<()>::new(this)].to_vec()
}).run().assert_same();
    }
}

mod hkadefaultanimatedreferenceframeclass {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sweep_ops;

    use std::rc::Rc;
    const FREE_ARRAY: u32 = 0x00cc_0010;
    const FREE_BLOCK: u32 = 0x00cc_0008;
    type Log = crate::Observations<(u32, Vec<u32>)>;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn array(e: &mut Engine, header: u32, capacity: u32, element: u32, owned: bool) -> u32 {
        let data = e.mem.alloc(capacity * element);
        e.mem.set_u32(header, data);
        e.mem.set_u32(header + 4, 2);
        e.mem
            .set_u32(header + 8, capacity | if owned { 0 } else { 0x8000_0000 });
        data
    }
    #[test]
    fn hka_default_animated_reference_frame_scalar_deleting_destructor() {
        Diff::new(entry!(0x00df_e520, sweep_ops::hkadefaultanimatedreferenceframeclass::hka_default_animated_reference_frame_scalar_deleting_destructor(Ptr, u8) -> Ptr)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let others: &[u32] = &[];

        e.map(0x0100_0000, 0x0030_0000);
        let log: Log = Rc::default();
        let vtable = e.mem.alloc(0x20);
        let alloc = e.mem.alloc(0x10);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(alloc, vtable);
        e.mem.set_u32(vtable + 8, FREE_BLOCK);
        e.mem.set_u32(vtable + 0x10, FREE_ARRAY);
        e.mem.set_u32(router + 0x10, alloc);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        for address in [FREE_BLOCK, FREE_ARRAY]
            .iter()
            .chain(others.iter())
            .copied()
        {
            let log = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        let ( _log, _alloc) = (log, alloc);
        let this = e.mem.alloc(0x50);
        let _data = array(e, this + 0x34, 5, 16, true);
args![Ptr::<()>::new(this),
            0].to_vec()
}).run().assert_same();
    }
}

mod hkaanimationcontainerclass {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sweep_ops;

    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const FREE_ARRAY: u32 = 0x00cc_0010;
    const FREE_BLOCK: u32 = 0x00cc_0008;
    type Log = crate::Observations<(u32, Vec<u32>)>;
    fn objects(e: &mut Engine, header: u32, held: &[u32], capacity: u32, owned: bool) -> u32 {
        let data = e.mem.alloc(capacity * 4);
        for (index, object) in held.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *object);
        }
        e.mem.set_u32(header, data);
        e.mem.set_u32(header + 4, held.len() as u32);
        e.mem
            .set_u32(header + 8, capacity | if owned { 0 } else { 0x8000_0000 });
        data
    }
    #[test]
    fn container_destructor_releases_the_five_arrays_in_order() {
        Diff::new(entry!(0x00df_e720, sweep_ops::hkaanimationcontainerclass::container_destructor_releases_the_five_arrays_in_order(Ptr))).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let others: &[u32] = &[REMOVE_REFERENCE];

        e.map(0x0100_0000, 0x0030_0000);
        let log: Log = Rc::default();
        let vtable = e.mem.alloc(0x20);
        let alloc = e.mem.alloc(0x10);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(alloc, vtable);
        e.mem.set_u32(vtable + 8, FREE_BLOCK);
        e.mem.set_u32(vtable + 0x10, FREE_ARRAY);
        e.mem.set_u32(router + 0x10, alloc);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        for address in [FREE_BLOCK, FREE_ARRAY]
            .iter()
            .chain(others.iter())
            .copied()
        {
            let log = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        let ( _log, _alloc) = (log, alloc);
        let this = e.mem.alloc(0x50);
        let _skins = objects(e, this + 0x38, &[0x9001], 2, true);
        let _attachments = objects(e, this + 0x2c, &[], 2, true);
        let _bindings = objects(e, this + 0x20, &[0x7001, 0, 0x7002], 4, true);
        objects(e, this + 0x14, &[0x6001], 3, false);
        let _skeletons = objects(e, this + 0x8, &[0, 0x5001], 5, true);
args![Ptr::<()>::new(this)].to_vec()
}).run().assert_same();
    }
}

mod hkalignscenetonodeoptions {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sweep_ops;

    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const STRING_DESTRUCT: u32 = 0x00cb_0c00;
    const FREE_BLOCK: u32 = 0x00cc_0008;
    type Log = crate::Observations<(u32, Vec<u32>)>;
    #[test]
    fn hk_align_scene_to_node_options_scalar_deleting_destructor() {
        Diff::new(entry!(0x00e4_afa0, sweep_ops::hkalignscenetonodeoptions::hk_align_scene_to_node_options_scalar_deleting_destructor(Ptr, u8) -> Ptr)).goes_by_address(&[0x00cb_0c00]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        let log: Log = Rc::default();
        let vtable = e.mem.alloc(0x20);
        let allocator = e.mem.alloc(0x10);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(allocator, vtable);
        e.mem.set_u32(vtable + 8, FREE_BLOCK);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        for address in [FREE_BLOCK, STRING_DESTRUCT] {
            let log = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        let ( _log, _) = (log, allocator);
        let this = e.mem.alloc(0x20);
args![Ptr::<()>::new(this), 0xfe].to_vec()
}).run().assert_same();
    }
}

mod support_114_binomial_coefficient {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sweep_ops, HAVOK};

    #[test]
    fn binomial_coefficient() {
        Diff::new(entry!(0x00e5_3130, sweep_ops::support_114_binomial_coefficient::binomial_coefficient(i32, i32) -> i32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|_,_|{


args![5, 2].to_vec()
}).run().assert_same();
    }
}

mod support_115_base_member_address_or_null {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sweep_ops, HAVOK};
    pub(crate) fn vector(e: &mut Engine, lanes: [f32; 4]) -> Ptr {
        let p = e.mem.alloc(16);
        for (k, v) in lanes.iter().enumerate() {
            e.mem.set_f32(p + 4 * k as u32, *v);
        }
        Ptr::new(p)
    }

    #[test]
    fn base_member_address_or_null() {
        Diff::new(entry!(0x00e6_0660, sweep_ops::support_115_base_member_address_or_null::base_member_address_or_null(Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let m = Ptr::<()>::new(e.mem.alloc(0x40));
args![m].to_vec()
}).run().assert_same();
    }

    #[test]
    fn copy_the_vector_the_member_points_at() {
        Diff::new(entry!(0x00e6_06c0, sweep_ops::support_115_base_member_address_or_null::copy_the_vector_the_member_points_at(Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let source = vector(e, [1.0, 2.0, 3.0, 4.0]);
        let this = Ptr::<()>::new(e.mem.alloc(0x40));
        e.mem.set_u32(this.addr() + 0x18, source.addr());
        let out = vector(e, [0.0; 4]);
args![this, out].to_vec()
}).run().assert_same();
    }
}
