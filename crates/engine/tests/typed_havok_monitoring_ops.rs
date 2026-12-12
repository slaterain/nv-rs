//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;

mod hkpcontinuoussimulation {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::monitoring_ops;

    #[test]
    fn hk_ls_do_simple_collision_response() {
        Diff::new(entry!(
            0x00d0_c480,
            monitoring_ops::hkpcontinuoussimulation::hk_ls_do_simple_collision_response(
                u32, u32, f32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x100000);
            e.mem.set_f32(0x010c_7954, 0.5);
            e.mem.set_f32(0x010c_795c, 0.25);
            e.mem.set_f64(0x010c_c8d0, 0.0078125);
            e.mem.set_f32(0x0101_e2bc, 0.1);
            e.mem.set_f32(0x0104_da48, 100.0);
            let body_a = e.mem.alloc(0x300);
            let body_b = e.mem.alloc(0x300);
            let event = e.mem.alloc(0x100);
            let manager = e.mem.alloc(0x80);
            e.mem.set_u32(event + 12, body_a);
            e.mem.set_u32(event + 16, body_b);
            e.mem.set_u32(event + 20, manager);
            e.mem.set_f32(event, 0.75);
            e.mem.set_f32(event + 4, -2.0);
            e.mem.set_u32(event + 0x24, 0x050403);
            e.mem.set_u8(body_a + 0xe8, 1);
            e.mem.set_u8(body_b + 0xe8, 1);
            let output = e.mem.alloc(12);
            let data = e.mem.alloc(16);
            e.mem.set_u32(output, data);
            e.mem.set_u32(output + 8, 4);
            e.register_double(0x00d9_f250, |e, a| {
                e.mem.set_f32(a[6] + 4, -2.0);
                e.mem.set_f32(a[6] + 8, -1.0);
                e.mem.set_u8(a[6] + 0x38, 0);
                Ret::default()
            });
            args![0x4242u32, event, 9.0f32, output].to_vec()
        })
        .goes_by_address(&[0x00d9_f250])
        .run()
        .assert_same();
    }
}

mod hkpbvtreestreamagent {
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::monitoring_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const AGENT_1N_PROCESS: u32 = 0x00da_4aa0;
    const GROWTH_FACTOR: u32 = 0x0102_31a8;
    const HALF_F64: u32 = 0x0101_1588;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const QUICK_SORT: u32 = 0x00d2_da70;
    const SET_OUT_OF_MEMORY_STATE: u32 = 0x00d8_8040;
    const SWEEP_FACTOR: u32 = 0x0104_a494;
    const TRANSFORM_SET_INVERSE: u32 = 0x00cb_21e0;
    const TRANSFORM_SET_MUL_INVERSE_MUL: u32 = 0x00cb_22f0;

    const ALLOCATOR: u32 = 0x0930_0000;
    const HIT_SOURCE: u32 = 0x1234_0000;
    const OUTPUT: u32 = 0x0abc_0000;
    const SHAPE_A: u32 = 0x0950_0000;
    const SHAPE_B: u32 = 0x0960_0000;
    const SHAPE_BOX: Bounds = ([1.0, 2.0, 3.0, 0.0], [5.0, 6.0, 7.0, 0.0]);
    type Words = Rc<RefCell<Vec<Vec<u32>>>>;

    pub(crate) fn body(e: &mut Engine, shape: u32, motion: u32) -> u32 {
        let body = e.mem.alloc(0x10);
        e.mem.set_u32(body, shape);
        e.mem.set_u32(body + 8, motion);
        body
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
    fn words(e: &Engine, at: u32, n: u32) -> Vec<u32> {
        (0..n).map(|word| e.mem.u32(at + 4 * word)).collect()
    }

    type Bounds = (Vec4, Vec4);
    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;
    #[test]
    fn hkp_bv_tree_stream_agent_process_collision() {
        Diff::new(entry!(
            0x00d2_df90,
            monitoring_ops::hkpbvtreestreamagent::hkp_bv_tree_stream_agent_process_collision(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let shape_box = SHAPE_BOX;
            let sweeping = false;
            let log = new_log();
            let (stream, records) = monitor(e, 0x100);
            e.set_global(HALF_F64, 0.5f64);
            e.set_global(GROWTH_FACTOR, 0.5f32);
            e.set_global(SWEEP_FACTOR, -2.0f32);
            for lane in 0..4 {
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }
            let allocator = logging_object(e, &log, ALLOCATOR);
            log_double(e, &log, ALLOCATOR + 0x24, 1);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            log_double(e, &log, MEMORY_ROUTER, router);
            for callee in [
                TRANSFORM_SET_MUL_INVERSE_MUL,
                TRANSFORM_SET_INVERSE,
                QUICK_SORT,
                SET_OUT_OF_MEMORY_STATE,
            ] {
                log_double(e, &log, callee, 0);
            }
            let process: Words = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&process);
            e.register_double(AGENT_1N_PROCESS, move |e, a| {
                let mut seen = a.to_vec();
                seen.extend(words(e, a[1], 5));
                sink.borrow_mut().push(seen);
                Ret::default()
            });

            let shape_a = logging_object(e, &log, SHAPE_A);
            let notes = Rc::clone(&log);
            e.register_double(SHAPE_A + 0x1c, move |e, a| {
                notes.borrow_mut().push((SHAPE_A + 0x1c, a.to_vec()));
                store_vec(e, a[3], shape_box.0);
                store_vec(e, a[3] + 0x10, shape_box.1);
                Ret::default()
            });
            let shape_b = logging_object(e, &log, SHAPE_B);
            log_double(e, &log, SHAPE_B + 0x10, HIT_SOURCE);

            let state_a = e.mem.alloc(0xc0);
            store_vec(e, state_a + 0x40, [2.0, 0.0, 0.0, 0.0]);
            store_vec(e, state_a + 0x50, [1.0, 0.0, 0.0, 0.0]);
            e.mem.set_f32(state_a + 0x5c, 0.5);
            e.mem.set_f32(state_a + 0x9c, 1.0);
            e.mem.set_f32(state_a + 0xa0, 0.25);
            let state_b = e.mem.alloc(0xc0);
            store_vec(e, state_b, [1.0, 0.0, 0.0, 0.0]);
            store_vec(e, state_b + 0x10, [0.0, 1.0, 0.0, 0.0]);
            store_vec(e, state_b + 0x20, [0.0, 0.0, 1.0, 0.0]);
            store_vec(e, state_b + 0x30, [0.5, 0.0, 0.0, 0.0]);
            store_vec(e, state_b + 0x50, [0.0, -0.5, 0.0, 0.0]);
            e.mem.set_f32(state_b + 0x5c, 0.5);
            store_vec(e, state_b + 0x90, [0.0, 1.0, 0.0, 0.0]);
            e.mem.set_f32(state_b + 0x9c, 2.0);
            e.mem.set_f32(state_b + 0xa0, 0.5);
            let body_a = body(e, shape_a, state_a);
            let body_b = body(e, shape_b, state_b);

            let input = e.mem.alloc(0x70);
            e.mem.set_f32(input + 8, 0.5);
            e.mem.set_f32(input + 0x58, 2.0);
            let flags = e.mem.alloc(0x20);
            e.mem.set_u32(flags + 0x10, u32::from(sweeping));
            e.mem.set_u32(input + 0x60, flags);

            let agent = e.mem.alloc(0x40);
            e.mem.set_u32(agent + 8, 0x77);
            e.mem.set_u32(agent + 0x34, 3);
            e.mem.set_u32(stream + 12, records);
            store_vec(e, agent + 0x10, [0.0, 0.0, 0.0, 1000.0]);
            store_vec(e, agent + 0x20, [10.0, 10.0, 10.0, -1000.0]);
            args![agent, body_a, body_b, input, OUTPUT].to_vec()
        })
        .goes_by_address(&[0x00cb_22f0, 0x00cb_21e0, 0x00c8_5750])
        .run()
        .assert_same();
    }
}

mod hkbinarytagfilewriter {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::monitoring_ops;
    use engine_typed::havok::monitoring_ops::layouts::TagfileWriter;

    #[test]
    fn writer_write_array_items() {
        Diff::new(entry!(
            0x00db_f930,
            monitoring_ops::hkbinarytagfilewriter::writer_write_array_items(
                Ptr<TagfileWriter>,
                Ptr,
                i32,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let writer = e.mem.alloc(0x100);
            let array = e.mem.alloc(0x20);
            e.register_double(0x00db_ac10, |_, _| Ret {
                eax: 1,
                ..Ret::default()
            });
            e.register_double(0x00db_abb0, |e, a| {
                e.mem.set_u32(a[1], a[2] + 65);
                Ret {
                    eax: a[1],
                    ..Ret::default()
                }
            });
            e.register_double(0x00db_ac90, |e, a| Ret {
                eax: e.mem.u32(a[0]),
                ..Ret::default()
            });
            e.register_double(0x00d6_05d0, |e, a| {
                let i = e.mem.u32(a[0]);
                e.mem.set_u32(a[0] + 4 + 4 * i, a[1]);
                e.mem.set_u32(a[0], i + 1);
                Ret::default()
            });
            args![writer, array, 3i32].to_vec()
        })
        .goes_by_address(&[0x00db_ac10, 0x00db_abb0, 0x00db_ac90, 0x00d6_05d0])
        .run()
        .assert_same();
    }
}

mod hkpmoppdefaultassembler {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::monitoring_ops;
    const FACTOR_HALF: u32 = 0x0101_1588;
    const FACTOR_PAIR_TWO: u32 = 0x0101_ff98;
    const FACTOR_THREE_INNER: u32 = 0x010e_a5c0;
    const FACTOR_THREE_OUTER: u32 = 0x0109_9ee0;
    const FLOAT_TO_INT: u32 = 0x00cb_fef0;
    const FLOOR_TO_INT: u32 = 0x00cb_fe20;
    const HK_FLOOR: u32 = 0x00cb_fd80;
    const SCALE_FACTOR: u32 = 0x0106_b9e8;
    const SCALE_INFO_FACTOR: u32 = 0x0108_e058;
    const SCALE_INFO_FLOOR: u32 = 0x0101_2060;
    const SCALE_INFO_NUMERATOR: u32 = 0x010e_a5c8;
    const SPLIT_LANE_FILL: u32 = 0x0101_1d78;
    const SPLIT_THRESHOLD: u32 = 0x0101_ffa0;
    const SPLIT_THRESHOLD_NEGATIVE: u32 = 0x0106_b170;

    fn install_float_doubles(e: &mut Engine) {
        e.register_double(
            FLOAT_TO_INT,
            |_, a| word(f32::from_bits(a[0]) as i32 as u32),
        );
        e.register_double(FLOOR_TO_INT, |_, a| {
            word(f32::from_bits(a[0]).floor() as i32 as u32)
        });
        e.register_double(HK_FLOOR, |_, a| Ret {
            st0: f64::from(f32::from_bits(a[0]).floor()),
            ..Ret::default()
        });
    }
    fn map_split_constants(e: &mut Engine) {
        map_f64(e, SPLIT_THRESHOLD, f64::from(0.1f32));
        map_f64(e, SPLIT_THRESHOLD_NEGATIVE, f64::from(-0.1f32));
        map_f32(e, SPLIT_LANE_FILL, 0.0);
        map_f64(e, FACTOR_HALF, 0.5);
        map_f64(e, FACTOR_PAIR_TWO, f64::from_bits(0x3ff6_a09e_6000_0000));
        map_f64(e, FACTOR_THREE_OUTER, f64::from_bits(0x3fd5_5555_6000_0000));
        map_f64(e, FACTOR_THREE_INNER, f64::from_bits(0x3ffb_b67a_e000_0000));
        map_f64(e, SCALE_FACTOR, f64::from(0.9f32));
        map_f64(e, SCALE_INFO_FLOOR, 0.0);
        map_f64(e, SCALE_INFO_NUMERATOR, 255.0);
        map_f64(e, SCALE_INFO_FACTOR, 65536.0);
    }
    fn map_f32(e: &mut Engine, addr: u32, value: f32) {
        e.map(addr, 4);
        e.mem.set_f32(addr, value);
    }
    fn map_f64(e: &mut Engine, addr: u32, value: f64) {
        e.map(addr, 8);
        e.mem.set_f64(addr, value);
    }
    fn word(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    #[test]
    fn hkp_mopp_default_assembler_find_planes() {
        Diff::new(entry!(
            0x00e0_7880,
            monitoring_ops::hkpmoppdefaultassembler::hkp_mopp_default_assembler_find_planes(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let extents = [0.0f32, 0.0, 2.0];
            install_float_doubles(e);
            map_split_constants(e);
            let this = e.mem.alloc(0x80);
            let node = e.mem.alloc(0x80);
            let info = e.mem.alloc(0x60);
            let vector = e.mem.alloc(0x10);
            for (lane, value) in extents.into_iter().enumerate() {
                e.mem.set_f32(vector + 4 * lane as u32, value);
            }
            e.mem.set_u32(node + 0x60, vector);
            e.mem.set_f32(this + 0x3c, 2.0);
            let outputs = e.mem.alloc(8);
            e.mem.set_f32(this + 0x38, 1.0);
            e.mem.set_f32(node + 0x64, 5.0);
            e.mem.set_f32(node + 0x68, 9.0);
            e.mem.set_u32(info + 0x24, 2);
            args![this, node, info, outputs, outputs + 4].to_vec()
        })
        .goes_by_address(&[0x00cb_fd80, 0x00cb_fef0])
        .run()
        .assert_same();
    }
}

mod hkmonitorstreamanalyzer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::monitoring_ops;

    #[test]
    fn hk_monitor_stream_analyzer_get_timer_limits() {
        Diff::new(entry!(
            0x00e0_dd30,
            monitoring_ops::hkmonitorstreamanalyzer::hk_monitor_stream_analyzer_get_timer_limits(
                u32, u32, u32, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x010e_a000, 0x1000);
            e.mem.set_f32(0x010e_a720, 1.0e20);
            let trees = e.mem.alloc(12);
            let list = e.mem.alloc(4);
            let tree = e.mem.alloc(0x60);
            let frames = e.mem.alloc(4);
            let node = e.mem.alloc(0x60);
            let slots = e.mem.alloc(4);
            let child = e.mem.alloc(0x60);
            e.mem.set_u32(trees, list);
            e.mem.set_u32(trees + 4, 1);
            e.mem.set_u32(list, tree);
            e.mem.set_u32(tree + 0x30, frames);
            e.mem.set_u32(tree + 0x34, 1);
            e.mem.set_u32(frames, node);
            e.mem.set_u32(node + 0x30, slots);
            e.mem.set_u32(node + 0x34, 1);
            e.mem.set_u32(slots, child);
            e.mem.set_f64(child + 0x40, 2.25);
            e.mem.set_f32(child, 0.75);
            let range = e.mem.alloc(0x30);
            e.mem.set_u32(range + 4, 1);
            e.mem.set_f32(range + 0x18, 3.0);
            e.mem.set_f32(range + 0x1c, 0.125);
            let infos = e.mem.alloc(4);
            let table = e.mem.alloc(12);
            let records = e.mem.alloc(0x24);
            e.mem.set_u32(infos, table);
            e.mem.set_u32(table, records);
            let limit = e.mem.alloc(4);
            let starts = e.mem.alloc(12);
            let data = e.mem.alloc(4);
            e.mem.set_u32(starts, data);
            e.mem.set_u32(starts + 8, 1);
            let router = e.mem.alloc(0x20);
            e.register_double(0x00c8_5750, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            args![trees, range, infos, limit, starts].to_vec()
        })
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
    }
}
