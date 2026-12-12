//! Tests with doubles for other registered members isolate the entry being compared.
//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;

mod support_21_adds_the_cross_product_to_the_base {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{contact_ops, HAVOK};
    fn put_floats_00ca0c40(e: &mut Engine, addr: u32, values: [f32; 4]) {
        for (i, value) in values.iter().enumerate() {
            e.mem.set_f32(addr + 4 * i as u32, *value);
        }
    }
    #[test]
    fn adds_the_cross_product_to_the_base() {
        Diff::new(entry!(0x00ca_0c40, contact_ops::support_21_adds_the_cross_product_to_the_base::adds_the_cross_product_to_the_base(Ptr, Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let this = e.mem.alloc(0x200);
        put_floats_00ca0c40(e, this + 0x140, [1.0, 1.0, 1.0, 0.0]);
        put_floats_00ca0c40(e, this + 0x1b0, [10.0, 20.0, 30.0, 40.0]);
        put_floats_00ca0c40(e, this + 0x1c0, [0.0, 0.0, 2.0, 5.0]);
        let point = e.mem.alloc(16);
        put_floats_00ca0c40(e, point, [4.0, 6.0, 1.0, 7.0]);
        let out = e.mem.alloc(16);
args![Ptr::<()>::new(this),
                Ptr::<()>::new(point),
                Ptr::<()>::new(out)].to_vec()
}).run().assert_same();
    }
}

mod support_90_right_angle_triangle_factors {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{contact_ops, HAVOK};
    fn triangle(e: &mut Engine, vertices: [[f32; 4]; 3]) -> u32 {
        let at = e.mem.alloc(0x30);
        for (i, vertex) in vertices.into_iter().enumerate() {
            for (lane, value) in vertex.into_iter().enumerate() {
                e.mem.set_f32(at + 0x10 * i as u32 + 4 * lane as u32, value);
            }
        }
        at
    }
    #[test]
    fn right_angle_triangle_factors() {
        Diff::new(entry!(
            0x00cd_7160,
            contact_ops::support_90_right_angle_triangle_factors::right_angle_triangle_factors(
                Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let t = triangle(e, [[1.0, 0.0, 0.0, 1.0], [0.0; 4], [0.0, 2.0, 0.0, 1.0]]);
            let out = e.mem.alloc(0x10);
            args![t, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn edge_lengths_and_normal_length_are_inverted() {
        Diff::new(entry!(0x00cd_72a0, contact_ops::support_90_right_angle_triangle_factors::edge_lengths_and_normal_length_are_inverted(Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let triangle = e.mem.alloc(0x30);
        for (i, v) in [[0.0, 0.0, 0.0], [3.0, 0.0, 0.0], [0.0, 4.0, 0.0]]
            .into_iter()
            .enumerate()
        {
            for (j, c) in v.into_iter().enumerate() {
                e.mem.set_f32(triangle + 0x10 * i as u32 + 4 * j as u32, c);
            }
        }
        let out = e.mem.alloc(0x20);
args![triangle, out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn frame_matrix_and_normal_follow_the_formulas() {
        Diff::new(entry!(0x00cd_73e0, contact_ops::support_90_right_angle_triangle_factors::frame_matrix_and_normal_follow_the_formulas(Ptr, Ptr, Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let a = [1.0, 2.0, 3.0, 4.0];
        let b = [2.0, 0.0, 1.0, 0.0];
        let c = [0.0, 1.0, 5.0, 2.0];
        let t = triangle(e, [a, b, c]);
        let q = [1.0f32, 2.0, 3.0, 4.0, 5.0];
        let factors = e.mem.alloc(0x20);
        for (i, value) in q.into_iter().enumerate() {
            e.mem.set_f32(factors + 4 * i as u32, value);
        }
        let matrix = e.mem.alloc(0x40);
        let normal = e.mem.alloc(0x10);
args![t, factors, matrix, normal].to_vec()
}).run().assert_same();
    }
}

mod support_90_line_triangle_intersection {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{contact_ops, HAVOK};
    const EPSILON: u32 = 0x0103_2980;
    const MINUS_EPSILON: u32 = 0x010c_b430;
    const HIT: u32 = 0;
    const SCALED: u32 = 4;
    const U: u32 = 8;
    const V: u32 = 12;
    fn vector(e: &mut Engine, v: [f32; 3]) -> Ptr {
        let at = e.mem.alloc(0x10);
        for (i, value) in v.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * i as u32, value);
        }
        Ptr::new(at)
    }
    #[test]
    fn line_triangle_intersection() {
        Diff::new(entry!(
            0x00ce_b6f0,
            contact_ops::support_90_line_triangle_intersection::line_triangle_intersection(
                Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, u8
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f64(EPSILON, 0.0001);
            e.mem.set_f64(MINUS_EPSILON, -0.0001);

            let outputs = e.mem.alloc(0x10);
            e.mem.set_u8(outputs + HIT, 0xee);
            for lane in 1..4 {
                e.mem.set_f32(outputs + 4 * lane, -7.0);
            }
            let point = [0.25, 0.25, 5.0];
            let direction = [0.0, 0.0, -1.0];
            let corners = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
            let flag = 0u8;
            let point = vector(e, point);
            let direction = vector(e, direction);
            let [base, first, second] = corners.map(|corner| vector(e, corner));
            args![
                outputs + HIT,
                outputs + SCALED,
                outputs + U,
                outputs + V,
                point,
                direction,
                base,
                first,
                second,
                flag
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkswepttransformutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{contact_ops, HAVOK};
    const EIGHTH_F64: u32 = 0x0109_24a8;
    const EPSILON_F32: u32 = 0x0104_da4c;
    const HALF_F32: u32 = 0x0101_6248;
    const HALF_F64: u32 = 0x0101_1588;
    type Lanes = [f32; 4];
    const ONES_F32X4: u32 = 0x010e_c7f0;
    const ONE_F64: u32 = 0x0101_2070;
    const THREE_F32: u32 = 0x0101_7718;
    const THREE_HALVES_F64: u32 = 0x0101_6ff0;
    const THREE_QUARTERS_F64: u32 = 0x0101_de30;
    const XYZ_MASK: u32 = 0x010c_bfc0;
    const ZERO_F32: u32 = 0x0101_1d78;
    fn store_lanes(e: &mut Engine, address: u32, value: Lanes) {
        for (lane, word) in value.iter().enumerate() {
            e.mem.set_f32(address + 4 * lane as u32, *word);
        }
    }
    fn motion_state(e: &mut Engine) -> u32 {
        record(
            e,
            0xa0,
            &[
                (0x40, [1.0, 2.0, 3.0, 1.0]),
                (0x50, [5.0, 6.0, 7.0, 0.5]),
                (0x60, [0.0, 0.0, 0.0, 1.0]),
                (0x70, [0.0, 0.6, 0.0, 0.8]),
                (0x80, [1.0, 1.0, 1.0, 0.0]),
                (0x90, [4.0, 8.0, 12.0, 16.0]),
            ],
        )
    }
    fn record(e: &mut Engine, size: u32, fields: &[(u32, Lanes)]) -> u32 {
        let at = e.mem.alloc(size);
        for (offset, lanes) in fields {
            store_lanes(e, at + offset, *lanes);
        }
        at
    }
    #[test]
    fn hk_swept_transform_util_warp_to_position() {
        Diff::new(entry!(
            0x00cf_20d0,
            contact_ops::hkswepttransformutil::hk_swept_transform_util_warp_to_position(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(EIGHTH_F64, 0.125f64);
            e.set_global(THREE_QUARTERS_F64, 0.75f64);
            e.set_global(HALF_F64, 0.5f64);
            e.set_global(THREE_HALVES_F64, 1.5f64);
            e.set_global(ONE_F64, 1.0f64);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(EPSILON_F32, 1.192_092_9e-7f32);
            for lane in 0..4 {
                e.set_global(ONES_F32X4 + 4 * lane, 1.0f32);
                e.set_global(XYZ_MASK + 4 * lane, if lane < 3 { u32::MAX } else { 0 });
            }

            let state = motion_state(e);

            store_lanes(e, state, [0.0, 1.0, 0.0, 0.0]);
            store_lanes(e, state + 0x10, [-1.0, 0.0, 0.0, 0.0]);
            store_lanes(e, state + 0x20, [0.0, 0.0, 1.0, 0.0]);
            e.mem.set_u32(state + 0x4c, 0x7f80_0001);
            let position = record(e, 0x10, &[(0, [10.0, 20.0, 30.0, 1.0])]);
            args![position, state].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpagentnnmachine {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::contact_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const UNSET_DISTANCE: u32 = 0x0104_e148;
    const WARP_MISMATCH_TIME: u32 = 0x0101_2054;
    fn process_world(e: &mut Engine) -> Process {
        let log = new_log();
        let snapshots: Snapshots = Rc::default();
        e.mem.set_f32(WARP_MISMATCH_TIME, -1.0);
        e.mem.set_u32(SKIP_CREATE, 0);
        e.mem.set_u32(UNSET_DISTANCE, 0xff7f_ffee);
        record(e, &log, TRANSFORM_SET_MUL_INVERSE_MUL, 0);
        record(e, &log, SWEPT_LERP2, 0);
        record(e, &log, PASS_FUNCTION, 0);
        record(e, &log, OBJECT_SLOT, 0);
        for address in [PROCESS_FUNCTION, PREPARE_FUNCTION, CREATE_FUNCTION] {
            snapshot(e, &snapshots, address);
        }
        let dispatcher = e.mem.alloc(0x2000);
        for (table, function) in [
            (0x16b0, CREATE_FUNCTION),
            (0x16b8, PASS_FUNCTION),
            (0x16d8, PREPARE_FUNCTION),
            (0x16dc, PROCESS_FUNCTION),
        ] {
            e.mem.set_u32(dispatcher + 0x50 + table, function);
        }
        e.mem.set_u32(dispatcher + 0xa0 + 0x16b0, CREATE_FUNCTION);
        e.mem.set_u32(dispatcher + 0xa0 + 0x16dc, PROCESS_FUNCTION);

        let motions = [e.mem.alloc(0x100), e.mem.alloc(0x100)];
        let (a, b) = (motions[0], motions[1]);
        e.mem.set_f32(a + 0x40, 4.0);
        e.mem.set_f32(a + 0x44, 2.0);
        e.mem.set_f32(a + 0x5c, 2.0);
        e.mem.set_f32(a + 0x9c, 2.0);
        e.mem.set_f32(a + 0xa0, 3.0);
        e.mem.set_f32(b + 0x48, 1.0);
        e.mem.set_f32(b + 0x5c, 4.0);
        e.mem.set_f32(b + 0x9c, 1.0);
        e.mem.set_f32(b + 0xa0, 5.0);
        let shapes = [e.mem.alloc(0x20), e.mem.alloc(0x20)];
        let bodies = [e.mem.alloc(0x60), e.mem.alloc(0x60)];
        for side in 0..2 {
            e.mem.set_u32(bodies[side], shapes[side]);
            e.mem.set_u32(bodies[side] + 4, 0x5b00 + side as u32);
            e.mem.set_u32(bodies[side] + 8, motions[side]);
        }
        let object = e.mem.alloc(0x40);
        let ctx = e.mem.alloc(0x100);
        e.mem.set_u32(ctx, dispatcher);
        e.mem.set_f32(ctx + 8, 1.0);
        e.mem.set_f32(ctx + 0x50, 1.0);
        e.mem.set_f32(ctx + 0x54, 0.5);
        e.mem.set_f32(ctx + 0x58, 0.25);
        e.mem.set_u32(ctx + 0x60, object);
        let third = e.mem.alloc(8);
        e.mem.set_u32(third, 0x7777);
        e.mem.set_u32(third + 4, 0x6666);
        Process {
            dispatcher,
            ctx,
            third,
            shapes,
            bodies,
            motions,
            object,
            log,
            snapshots,
        }
    }
    fn swept_entry(e: &mut Engine, w: &Process, kind: u8, flag: u8, time: f32) -> u32 {
        let entry = make_entry(e, kind);
        e.mem.set_u8(entry + 2, flag);
        e.mem.set_u8(entry + 3, 0x40);
        e.mem.set_u32(entry + 8, 0x1234);
        e.mem.set_u32(entry + 0x10, w.bodies[0]);
        e.mem.set_u32(entry + 0x14, w.bodies[1]);
        e.mem.set_f32(entry + 0x18, time);
        for (lane, value) in [1.0f32, 2.0, 3.0, 20.0].into_iter().enumerate() {
            e.mem.set_f32(entry + 0x20 + 4 * lane as u32, value);
        }
        entry
    }
    const CREATE_FUNCTION: u32 = 0x0900_0053;
    const OBJECT_SLOT: u32 = 0x0900_0054;
    const PASS_FUNCTION: u32 = 0x0900_0050;
    const PREPARE_FUNCTION: u32 = 0x0900_0051;
    const PROCESS_FUNCTION: u32 = 0x0900_0052;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Process {
        dispatcher: u32,
        ctx: u32,
        third: u32,
        shapes: [u32; 2],
        bodies: [u32; 2],
        motions: [u32; 2],
        object: u32,
        log: CallLog,
        snapshots: Snapshots,
    }
    type Snapshots = Rc<RefCell<Vec<Snapshot>>>;
    fn make_entry(e: &mut Engine, kind: u8) -> u32 {
        let entry = e.mem.alloc(0x80);
        e.mem.set_u8(entry, kind);
        e.mem.set_u8(entry + 1, 1);
        entry
    }
    fn new_log() -> CallLog {
        Rc::new(RefCell::new(Vec::new()))
    }
    fn record(e: &mut Engine, log: &CallLog, address: u32, result: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: result,
                ..Ret::default()
            }
        });
    }
    fn snapshot(e: &mut Engine, log: &Snapshots, address: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |e, a| {
            let words: Vec<u32> = (0..5).map(|i| e.mem.u32(a[0] + 4 * i)).collect();
            let first = (0..4).map(|i| e.mem.u32(words[0] + 4 * i)).collect();
            let second = (0..4).map(|i| e.mem.u32(words[1] + 4 * i)).collect();
            let vector = (0..4).map(|i| e.mem.f32(a[0] + 0x70 + 4 * i)).collect();
            log.borrow_mut().push(Snapshot {
                address,
                args: a.to_vec(),
                words,
                first,
                second,
                pending: e.mem.f32(a[0] + 0x60),
                vector,
            });
            Ret::default()
        });
    }
    type CallLog = crate::Observations<(u32, Vec<u32>)>;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Snapshot {
        address: u32,
        args: Vec<u32>,

        words: Vec<u32>,

        first: Vec<u32>,
        second: Vec<u32>,
        pending: f32,
        vector: Vec<f32>,
    }
    pub(crate) const SKIP_CREATE: u32 = 0x0126_9200;
    pub(crate) const SWEPT_LERP2: u32 = 0x00cf_1510;
    pub(crate) const TRANSFORM_SET_MUL_INVERSE_MUL: u32 = 0x00cb_22f0;
    const NOT_OWNED: u32 = 0x8000_0001;
    fn make_slot_object(e: &mut Engine) -> u32 {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x18, OBJECT_SLOT);
        let object = e.mem.alloc(0x10);
        e.mem.set_u32(object, vtable);
        object
    }
    fn make_track(e: &mut Engine, sectors: &[u32], used: u32, capacity_word: u32) -> u32 {
        let track = e.mem.alloc(0x20);
        let data = e.mem.alloc(4 * sectors.len().max(1) as u32);
        for (index, sector) in sectors.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *sector);
        }
        e.mem.set_u32(track, used);
        e.mem.set_u32(track + 4, data);
        e.mem.set_u32(track + 8, sectors.len() as u32);
        e.mem.set_u32(track + 0xc, capacity_word);
        track
    }
    fn monitor_stream(e: &mut Engine) -> u32 {
        let stream = e.mem.alloc(0x100);
        e.mem.set_u32(stream + 4, stream + 0x40);
        e.mem.set_u32(stream + 0xc, stream + 0xf0);
        e.mem.set_u32(MONITOR_SLOT, 5);
        e.register_double(TLS_GET_VALUE, move |_, a| {
            assert_eq!(a[0], 5);
            Ret {
                eax: stream,
                ..Ret::default()
            }
        });
        stream
    }
    fn write_entry(e: &mut Engine, w: &Process, at: u32, (kind, flag, size): (u8, u8, u8)) {
        e.mem.set_u8(at, kind);
        e.mem.set_u8(at + 1, 1);
        e.mem.set_u8(at + 2, flag);
        e.mem.set_u8(at + 3, size);
        e.mem.set_u32(at + 8, 0x1234);
        e.mem.set_u32(at + 0x10, w.bodies[0]);
        e.mem.set_u32(at + 0x14, w.bodies[1]);
        e.mem.set_f32(at + 0x18, 1.0);
        for (lane, value) in [1.0f32, 2.0, 3.0, 20.0].into_iter().enumerate() {
            e.mem.set_f32(at + 0x20 + 4 * lane as u32, value);
        }
    }
    pub(crate) const MONITOR_SLOT: u32 = 0x0126_835c;
    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;
    #[test]
    fn hk_agent_nn_machine_inline_process_agent() {
        Diff::new(entry!(
            0x00cf_e370,
            contact_ops::hkpagentnnmachine::hk_agent_nn_machine_inline_process_agent(
                Ptr, Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let w = process_world(e);
            let counter = e.mem.alloc(4);
            let entry = swept_entry(e, &w, 4, 1, 1.0);
            let _silent = swept_entry(e, &w, 4, 0, 1.0);
            args![entry, w.ctx, counter, w.third].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_agent_nn_machine_process_track() {
        Diff::new(entry!(
            0x00cf_f3c0,
            contact_ops::hkpagentnnmachine::hk_agent_nn_machine_process_track(u32, Ptr, Ptr)
        ))
        .goes_by_address(&[0x00cb_22f0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let w = process_world(e);
            let _stream = monitor_stream(e);
            let (first, last) = (e.mem.alloc(0x200), e.mem.alloc(0x200));

            write_entry(e, &w, first, (4, 1, 0x80));
            write_entry(e, &w, first + 0x80, (4, 0, 0x80));
            write_entry(e, &w, first + 0x100, (4, 1, 0x80));
            write_entry(e, &w, first + 0x180, (3, 1, 0x80));
            write_entry(e, &w, last, (2, 1, 0x40));
            write_entry(e, &w, last + 0x40, (6, 0, 0x40));
            let asked = make_slot_object(e);
            e.mem.set_u32(last + 0x40 + 0x20, asked);

            write_entry(e, &w, last + 0x80, (2, 1, 0x40));
            let track = make_track(e, &[first, last], 0x80, NOT_OWNED);
            args![0x6666u32, track, w.ctx].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpkeyframedrigidmotion {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{contact_ops, HAVOK};
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    #[test]
    fn hkp_keyframed_rigid_motion_get_projected_point_velocity() {
        Diff::new(entry!(0x00d1_e090, contact_ops::hkpkeyframedrigidmotion::hkp_keyframed_rigid_motion_get_projected_point_velocity(Ptr, Ptr, Ptr, Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let motion = e.mem.alloc(0x120);
        let [point, normal, velocity, distance] = [0; 4].map(|_| e.mem.alloc(0x10));
        store_vec(e, motion + 0x60, [1.0, 2.0, 3.0, 0.0]);
        store_vec(e, motion + 0xd0, [4.0, 0.5, 0.0, 0.0]);
        store_vec(e, motion + 0xe0, [0.0, 0.0, 2.0, 0.0]);
        store_vec(e, point, [2.0, 2.0, 3.0, 0.0]);
        e.mem.set_f32(distance, 9.0);

        store_vec(e, normal, [0.0, 1.0, 0.0, 0.0]);
args![motion, point, normal, velocity, distance].to_vec()
}).run().assert_same();
    }
}

mod hkpboxmotion {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{contact_ops, HAVOK};
    use std::rc::Rc;
    type Log = crate::Observations<(u32, Vec<u32>)>;
    fn motion(e: &mut Engine, log: &Log) -> u32 {
        e.map(0x0100_0000, 0x0030_0000);
        let table = e.mem.alloc(0x60);
        e.mem.set_u32(table + 0x10, SLOT_INVERSE_MASS);
        e.mem.set_u32(table + 0x50, SLOT_FORCE_AT_POINT);
        e.mem.set_u32(table + 0x54, SLOT_TORQUE);
        for address in [SLOT_INVERSE_MASS, SLOT_FORCE_AT_POINT, SLOT_TORQUE] {
            let sink = Rc::clone(log);
            e.register_double(address, move |e, a| {
                let mut words = a.to_vec();
                if address != SLOT_INVERSE_MASS {
                    words.extend(bits(load_vec(e, a[1])));
                }
                sink.borrow_mut().push((address, words));
                Ret::default()
            });
        }
        let motion = e.mem.alloc(0x100);
        e.mem.set_u32(motion, table);
        store_vec(e, motion + 0x10, [1.0, 2.0, 0.0, 1.0]);
        store_vec(e, motion + 0x20, [0.0, 1.0, 3.0, 2.0]);
        store_vec(e, motion + 0x30, [2.0, 0.0, 1.0, 3.0]);
        store_vec(e, motion + 0x60, [1.0, 1.0, 1.0, 0.0]);
        store_vec(e, motion + 0xc0, [2.0, 3.0, 4.0, 5.0]);
        store_vec(e, motion + 0xd0, [1.0, 2.0, 3.0, 4.0]);
        store_vec(e, motion + 0xe0, [5.0, 6.0, 7.0, 8.0]);
        motion
    }
    fn vector(e: &mut Engine, v: Vec4) -> u32 {
        let address = e.mem.alloc(0x10);
        store_vec(e, address, v);
        address
    }
    const SLOT_FORCE_AT_POINT: u32 = 0x0900_0002;
    const SLOT_INVERSE_MASS: u32 = 0x0900_0001;
    const SLOT_TORQUE: u32 = 0x0900_0003;
    fn bits(v: Vec4) -> [u32; 4] {
        v.map(f32::to_bits)
    }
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
    fn hkp_box_motion_apply_point_impulse() {
        Diff::new(entry!(
            0x00d1_e9f0,
            contact_ops::hkpboxmotion::hkp_box_motion_apply_point_impulse(Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Log = Rc::default();
            let m = motion(e, &log);
            let impulse = vector(e, [1.0, 2.0, 3.0, 0.0]);
            let point = vector(e, [2.0, 3.0, 1.0, 0.0]);
            args![m, impulse, point].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_box_motion_apply_angular_impulse() {
        Diff::new(entry!(
            0x00d1_eaf0,
            contact_ops::hkpboxmotion::hkp_box_motion_apply_angular_impulse(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Log = Rc::default();
            let m = motion(e, &log);
            let impulse = vector(e, [1.0, 2.0, 3.0, 0.0]);
            args![m, impulse].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_box_motion_get_projected_point_velocity() {
        Diff::new(entry!(
            0x00d1_eba0,
            contact_ops::hkpboxmotion::hkp_box_motion_get_projected_point_velocity(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Log = Rc::default();
            let m = motion(e, &log);
            let point = vector(e, [2.0, 3.0, 1.0, 0.0]);
            let normal = vector(e, [0.0, 1.0, 2.0, 0.0]);
            let velocity = e.mem.alloc(8);
            let factor = e.mem.alloc(8);
            args![m, point, normal, velocity, factor].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpcharactermotion {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::contact_ops::layouts::HkpCharacterMotion;
    use engine_typed::havok::{contact_ops, HAVOK};
    const ANGULAR_VELOCITY: u32 = 0xe0;
    const CENTER_OF_MASS: u32 = 0x60;
    const INERTIA_AND_MASS_INV: u32 = 0xc0;
    const LINEAR_VELOCITY: u32 = 0xd0;
    type Vec4 = [f32; 4];
    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    fn motion(e: &mut Engine) -> Ptr<HkpCharacterMotion> {
        let this = e.new_object::<HkpCharacterMotion>();
        let me = this.addr();
        store_vec(e, me + CENTER_OF_MASS, [1.0, 0.0, 0.0, 0.0]);
        store_vec(e, me + INERTIA_AND_MASS_INV, [0.5, 0.25, 0.125, 2.0]);
        store_vec(e, me + LINEAR_VELOCITY, [1.0, 2.0, 3.0, 4.0]);
        store_vec(e, me + ANGULAR_VELOCITY, [0.5, 0.5, 0.5, 0.5]);
        this
    }
    fn vector_at(e: &mut Engine, v: Vec4) -> Ptr {
        let address = e.mem.alloc(16);
        store_vec(e, address, v);
        Ptr::new(address)
    }
    #[test]
    fn hkp_character_motion_apply_point_impulse() {
        Diff::new(entry!(
            0x00d1_eec0,
            contact_ops::hkpcharactermotion::hkp_character_motion_apply_point_impulse(
                Ptr<HkpCharacterMotion>,
                Ptr,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let this = motion(e);
            let impulse = vector_at(e, [0.0, 0.0, 1.0, 0.0]);

            let point = vector_at(e, [1.0, 1.0, 0.0, 0.0]);
            args![this, impulse, point].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_character_motion_apply_force() {
        Diff::new(entry!(
            0x00d1_ef80,
            contact_ops::hkpcharactermotion::hkp_character_motion_apply_force(
                Ptr<HkpCharacterMotion>,
                f32,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let this = motion(e);
            let force = vector_at(e, [1.0, 0.0, 0.0, 0.0]);
            args![this, 0.5f32, force].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_character_motion_get_projected_point_velocity() {
        Diff::new(entry!(
            0x00d1_f050,
            contact_ops::hkpcharactermotion::hkp_character_motion_get_projected_point_velocity(
                Ptr<HkpCharacterMotion>,
                Ptr,
                Ptr,
                Ptr,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let this = motion(e);

            let point = vector_at(e, [1.0, 1.0, 0.0, 0.0]);
            let normal = vector_at(e, [0.0, 0.0, 1.0, 0.0]);
            let out = e.mem.alloc(8);
            args![this, point, normal, out, out + 4].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkptriangleshape {
    const ZERO_F32: u32 = 0x0101_1d78;
    const THREE_F32: u32 = 0x0101_7718;
    const HALF_F32: u32 = 0x0101_6248;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::contact_ops::layouts::HkpTriangleShape;
    use engine_typed::havok::{contact_ops, HAVOK};
    const ALL_ONES: u32 = 0x010c_e1c0;
    const BUNDLE_THRESHOLD_FACTOR: u32 = 0x010c_e1e0;
    const EDGE_THRESHOLD_FACTOR: u32 = 0x010c_b430;
    const EXTRUSION: u32 = 0x50;
    const EXTRUSION_FACTOR_TABLE: u32 = 0x011b_3b20;
    const ONES_CAST_RAY: u32 = 0x010e_c7f0;
    const ONE_THIRD: u32 = 0x0106_c2e0;
    const VERTEX_A: u32 = 0x20;
    const VERTEX_B: u32 = 0x30;
    const VERTEX_C: u32 = 0x40;
    const VERTEX_INDEX_TABLE: u32 = 0x011b_3b4c;
    fn triangle(e: &mut Engine, extruded: bool) -> Ptr<HkpTriangleShape> {
        let this = e.new_object::<HkpTriangleShape>();
        e.set(this, HkpTriangleShape::m_radius, 0.1);
        e.set(this, HkpTriangleShape::m_isExtruded, extruded as u8);
        let base = this.addr();
        store_vec(e, base + VERTEX_A, [0.0, 0.0, 0.0, 0.0]);
        store_vec(e, base + VERTEX_B, [1.0, 0.0, 0.0, 0.0]);
        store_vec(e, base + VERTEX_C, [0.0, 1.0, 0.0, 0.0]);
        store_vec(e, base + EXTRUSION, [0.0, 0.0, -1.0, 0.0]);
        this
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    pub(crate) const LANE_BITS: u32 = 0x010c_92e0;
    pub(crate) const ONES: u32 = 0x010c_7170;
    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;
    #[test]
    fn hkp_triangle_shape_get_collision_spheres_impl() {
        Diff::new(entry!(
            0x00d2_0110,
            contact_ops::hkptriangleshape::hkp_triangle_shape_get_collision_spheres_impl(
                Ptr<HkpTriangleShape>,
                Ptr,
            )
                -> Ptr
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(ONE_THIRD, 1.0f32 / 3.0);
            e.set_global(EDGE_THRESHOLD_FACTOR, -0.0001f64);
            e.set_global(BUNDLE_THRESHOLD_FACTOR, -0.0001f32);
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem.set_f32(ONES_CAST_RAY + 4 * lane, 1.0);
                e.mem.set_u32(ALL_ONES + 4 * lane, u32::MAX);
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                e.mem.set_u32(LANE_BITS + 4 * lane, 1 << lane);
            }

            for (index, corner) in [0u32, 1, 2, 0, 1, 2, 0].into_iter().enumerate() {
                e.mem.set_u32(VERTEX_INDEX_TABLE + 4 * index as u32, corner);
            }
            for (index, factor) in [0.0f32, 0.0, 0.0, 1.0, 1.0, 1.0].into_iter().enumerate() {
                e.mem
                    .set_f32(EXTRUSION_FACTOR_TABLE + 4 * index as u32, factor);
            }

            let this = triangle(e, false);
            let out = e.mem.alloc(0x60);

            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpconstraintatom {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{contact_ops, HAVOK};
    fn put_lanes(e: &mut Engine, addr: u32, lanes: [f32; 4]) {
        for (lane, value) in lanes.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    #[test]
    fn soft_contact_saves_the_vectors_and_blends_with_them() {
        Diff::new(entry!(
            0x00d2_1d10,
            contact_ops::hkpconstraintatom::soft_contact_saves_the_vectors_and_blends_with_them(
                Ptr, u32, u32, u32, Ptr, u32, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            put_lanes(e, 0x010e_c7f0, [1.0; 4]);
            let atom = e.mem.alloc(0x40);
            let source_a = e.mem.alloc(0x20);
            let source_b = e.mem.alloc(0x20);
            let rows = [
                [4.0, 8.0, 12.0, 16.0],
                [2.0, 4.0, 6.0, 8.0],
                [1.0, 3.0, 5.0, 7.0],
                [0.5, 1.5, 2.5, 3.5],
            ];
            put_lanes(e, source_a, rows[0]);
            put_lanes(e, source_a + 0x10, rows[1]);
            put_lanes(e, source_b, rows[2]);
            put_lanes(e, source_b + 0x10, rows[3]);
            e.call(
                0x00d2_1f10,
                &args![atom, 0u32, 0u32, source_a, 0u32, source_b],
            );

            e.mem.set_f32(atom + 0x20, 0.25);
            let first = e.mem.alloc(0x20);
            let second = e.mem.alloc(0x20);
            let currents = [
                [8.0, 8.0, 8.0, 8.0],
                [4.0, 4.0, 4.0, 4.0],
                [16.0, 0.0, -16.0, 32.0],
                [-4.0, 4.0, -8.0, 8.0],
            ];
            put_lanes(e, first, currents[0]);
            put_lanes(e, first + 0x10, currents[1]);
            put_lanes(e, second, currents[2]);
            put_lanes(e, second + 0x10, currents[3]);
            args![atom, 0u32, 0u32, 0u32, first, 0u32, second].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn moving_surface_adds_and_removes_the_same_term() {
        Diff::new(entry!(
            0x00d2_1f50,
            contact_ops::hkpconstraintatom::moving_surface_adds_and_removes_the_same_term(
                Ptr, Ptr, u32, u32, u32, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let atom = e.mem.alloc(0x40);
            put_lanes(e, atom + 0x20, [0.5, 0.25, 0.5, 1.0]);
            let record = e.mem.alloc(0x20);
            put_lanes(e, record + 0x10, [1.0, 2.0, 4.0, 8.0]);
            let target = e.mem.alloc(0x10);
            put_lanes(e, target, [10.0, 20.0, 30.0, 40.0]);
            args![atom, record, 0u32, 0u32, 0u32, target].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn moving_surface_adds_and_removes_the_same_term_ov2() {
        Diff::new(entry!(
            0x00d2_1fc0,
            contact_ops::hkpconstraintatom::moving_surface_adds_and_removes_the_same_term_ov2(
                Ptr, Ptr, u32, u32, u32, u32, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let atom = e.mem.alloc(0x40);
            put_lanes(e, atom + 0x20, [0.5, 0.25, 0.5, 1.0]);
            let record = e.mem.alloc(0x20);
            put_lanes(e, record + 0x10, [1.0, 2.0, 4.0, 8.0]);
            let target = e.mem.alloc(0x10);
            put_lanes(e, target, [10.0, 20.0, 30.0, 40.0]);

            e.call(0x00d2_1f50, &args![atom, record, 0u32, 0u32, 0u32, target]);

            args![atom, record, 0u32, 0u32, 0u32, 0u32, target].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hklinesegmentutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{contact_ops, HAVOK};
    fn vector(e: &mut Engine, v: [f32; 3]) -> Ptr {
        let at = e.mem.alloc(0x40);
        for (i, c) in v.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * i as u32, c);
        }
        e.mem.set_f32(at + 12, 1.0);
        Ptr::new(at)
    }
    #[test]
    fn hk_line_segment_closest_point() {
        Diff::new(entry!(0x00d2_30e0, contact_ops::hklinesegmentutil::hk_line_segment_closest_point(Ptr, Ptr, Ptr, Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let point = vector(e, [-1.0,2.0,0.0]);
        let a = vector(e, [0.0, 0.0, 0.0]);
        let b = vector(e, [4.0, 0.0, 0.0]);
        let out = vector(e, [9.0; 3]);
args![point, a, b, out].to_vec()
}).run().assert_same();
    }
}

mod support_93_builds_the_packed_product {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{contact_ops, HAVOK};

    #[test]
    fn builds_the_packed_product() {
        Diff::new(entry!(
            0x00d4_0940,
            contact_ops::support_93_builds_the_packed_product::builds_the_packed_product(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = e.mem.alloc(0x100);
            let vectors = [
                (0x20u32, [1.0f32, 2.0, 3.0, 4.0]),
                (0x30, [5.0, 6.0, 7.0, 8.0]),
                (0x40, [9.0, 10.0, 11.0, 12.0]),
                (0x50, [1.0, 10.0, 100.0, 0.0]),
            ];
            for (offset, lanes) in vectors {
                for (lane, value) in lanes.into_iter().enumerate() {
                    e.mem.set_f32(this + offset + lane as u32 * 4, value);
                }
            }
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpprismaticconstraintdata {
    const ZERO_F32: u32 = 0x0101_1d78;
    const THREE_F32: u32 = 0x0101_7718;
    const HALF_F32: u32 = 0x0101_6248;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::contact_ops;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const GET_CONSTRAINT_INFO_UTIL: u32 = 0x00d2_1a60;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const SET_TRANSFORMED_INVERSE_POS: u32 = 0x00c7_f690;
    fn vector(e: &mut Engine, v: Vec4) -> u32 {
        let at = e.mem.alloc(16);
        store_vec(e, at, v);
        at
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    #[test]
    fn prismatic_set_in_body_space() {
        Diff::new(entry!(
            0x00d4_fba0,
            contact_ops::hkpprismaticconstraintdata::prismatic_set_in_body_space(
                Ptr, u32, u32, u32, u32, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            for page in [0x0101_1000, 0x0101_6000, 0x0101_7000] {
                e.map(page, 0x1000);
            }
            e.map(0x0104_d000, 0x2000);
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(THREE_F32, 3.0);
            e.mem.set_f32(HALF_F32, 0.5);
            for address in [
                ADD_REFERENCE,
                REMOVE_REFERENCE,
                GET_CONSTRAINT_INFO_UTIL,
                SET_TRANSFORMED_INVERSE_POS,
            ] {
                e.register(address, |_, _| Ret::default());
            }

            let data = e.mem.alloc(0x100);
            let pivot_a = vector(e, [1.0, 2.0, 3.0, 4.0]);
            let pivot_b = vector(e, [5.0, 6.0, 7.0, 8.0]);
            let axis_a = vector(e, [2.0, 0.0, 0.0, 0.0]);
            let axis_b = vector(e, [0.0, 0.0, 5.0, 0.0]);
            let second_a = vector(e, [0.0, 3.0, 0.0, 0.0]);
            let second_b = vector(e, [5.0, 0.0, 0.0, 0.0]);
            args![data, pivot_a, pivot_b, axis_a, axis_b, second_a, second_b].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpagent1nmachine {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{contact_ops, HAVOK};
    use std::rc::Rc;
    const INVALIDATE_TIME_FUNCTION: u32 = 0x16d0;
    pub(crate) const WARP_MISMATCH_TIME: u32 = 0x0101_2054;
    const FUNCTION_A: u32 = 0x0900_0101;
    fn dispatcher(e: &mut Engine, table: u32, agents: &[(u8, u32)]) -> (u32, u32) {
        let dispatcher = e.mem.alloc(0x2000);
        for &(agent, function) in agents {
            e.mem
                .set_u32(dispatcher + u32::from(agent) * 0x50 + table, function);
        }
        let input = e.mem.alloc(0x20);
        e.mem.set_u32(input, dispatcher);
        (dispatcher, input)
    }
    fn sector(e: &mut Engine, entries: &[(u8, u8, u8)]) -> (u32, Vec<u32>) {
        let at = e.mem.alloc(0x200);
        let mut offset = 0x10;
        let mut addresses = Vec::new();
        for &(kind, agent, size) in entries {
            let entry = at + offset;
            e.mem.set_u8(entry, kind);
            e.mem.set_u8(entry + 1, agent);
            e.mem.set_u8(entry + 3, size);
            addresses.push(entry);
            offset += u32::from(size);
        }
        e.mem.set_u32(at, offset - 0x10);
        (at, addresses)
    }
    fn track(e: &mut Engine, sectors: &[u32]) -> u32 {
        let data = e.mem.alloc(4 * sectors.len() as u32 + 32);
        for (i, sector) in sectors.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *sector);
        }
        let at = e.mem.alloc(0x10);
        e.mem.set_u32(at, data);
        e.mem.set_u32(at + 4, sectors.len() as u32);
        e.mem.set_u32(at + 8, sectors.len() as u32 + 8);
        at
    }
    const WARP_TIME_FUNCTION: u32 = 0x16d4;
    const DESTROY_FUNCTION: u32 = 0x16b4;
    const UPDATE_FILTER_FUNCTION: u32 = 0x16c8;
    fn context(e: &mut Engine, slot: u32, flagged: bool, kind: u8, with_update: bool) -> Context {
        for function in [
            FUNCTION_A,
            FUNCTION_B,
            FUNCTION_C,
            BODY_SLOT,
            SECOND_BODY_SLOT,
        ] {
            e.register_double(function, |_, _| Ret::default());
        }
        let flag = e.mem.alloc(8);
        e.mem.set_u8(flag, u8::from(flagged));
        e.register_double(SLOT_FIRST, move |_, _| Ret {
            eax: flag,
            ..Ret::default()
        });
        e.register_double(BODY_SLOT, |_, _| Ret {
            eax: 0xb0d1,
            ..Ret::default()
        });
        e.register_double(SECOND_BODY_SLOT, |_, _| Ret {
            eax: 0xb0d2,
            ..Ret::default()
        });
        let dispatcher = e.mem.alloc(0x2000);
        e.mem
            .set_u32(dispatcher + 0x50 + DESTROY_FUNCTION, FUNCTION_A);
        if with_update {
            e.mem
                .set_u32(dispatcher + 0x50 + UPDATE_FILTER_FUNCTION, FUNCTION_B);
        }
        let decider = object(e, &[(slot, SLOT_FIRST)]);
        let ctx4 = e.mem.alloc(0x20);
        e.mem.set_u32(ctx4, dispatcher);
        e.mem.set_u32(ctx4 + 0xc, decider - 0xc);
        let ctx0 = e.mem.alloc(0x10);
        e.mem.set_u32(ctx0 + 8, 0x7a7a);
        let ctx1 = e.mem.alloc(0x10);
        e.mem.set_u32(ctx1 + 8, 0x6b6b);
        let ctx2 = object(e, &[(0x14, SECOND_BODY_SLOT)]);
        let ctx3 = object(e, &[(0x14, BODY_SLOT)]);
        let ctx = e.mem.alloc(0x20);
        for (offset, value) in [
            (0, ctx0),
            (4, ctx1),
            (8, ctx2),
            (0xc, ctx3),
            (0x10, ctx4),
            (0x14, 5),
            (0x18, 6),
        ] {
            e.mem.set_u32(ctx + offset, value);
        }
        let entry = e.mem.alloc(0x40);
        e.mem.set_u8(entry, kind);
        e.mem.set_u8(entry + 1, 1);
        e.mem.set_u8(entry + 3, 0x30);
        e.mem.set_u32(entry + 4, 0x4444);
        e.mem.set_u32(entry + 8, 0x8888);
        Context {
            ctx,
            entry,
            dispatcher,
            ctx0,
            ctx1,
            flag,
        }
    }
    const BODY_SLOT: u32 = 0x0900_0113;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Context {
        ctx: u32,
        entry: u32,
        dispatcher: u32,
        ctx0: u32,
        ctx1: u32,
        flag: u32,
    }
    const FUNCTION_B: u32 = 0x0900_0102;
    const FUNCTION_C: u32 = 0x0900_0103;
    const SECOND_BODY_SLOT: u32 = 0x0900_0114;
    const SLOT_FIRST: u32 = 0x0900_0110;
    fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for &(offset, function) in slots {
            e.mem.set_u32(vtable + offset, function);
        }
        let at = e.mem.alloc(0x30);
        e.mem.set_u32(at, vtable);
        at
    }
    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn install_allocator(e: &mut Engine) -> u32 {
        e.register_double(TAKE_DOUBLE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register_double(FREE_BLOCK_DOUBLE, |_, _| Ret::default());
        e.register_double(FREE_DATA_DOUBLE, |_, _| Ret::default());
        let allocator = object(
            e,
            &[
                (4, TAKE_DOUBLE),
                (8, FREE_BLOCK_DOUBLE),
                (0x10, FREE_DATA_DOUBLE),
            ],
        );
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        allocator
    }
    const FREE_BLOCK_DOUBLE: u32 = 0x0900_0121;
    const FREE_DATA_DOUBLE: u32 = 0x0900_0122;
    const TAKE_DOUBLE: u32 = 0x0900_0120;
    pub(crate) const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    pub(crate) const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    fn install_reserve(e: &mut Engine) {
        fn grow(e: &mut Engine, array: u32, capacity: u32, element: u32) {
            let size = e.mem.u32(array + 4);
            let block = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for offset in 0..size * element {
                let byte = e.mem.u8(old + offset);
                e.mem.set_u8(block + offset, byte);
            }
            e.mem.set_u32(array, block);
            e.mem.set_u32(array + 8, capacity);
        }
        e.register_double(ARRAY_RESERVE, |e, a| {
            grow(e, a[1], a[2], a[3]);
            Ret::default()
        });
        e.register_double(ARRAY_RESERVE_MORE, |e, a| {
            let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff) * 2 + 4;
            grow(e, a[1], capacity, a[2]);
            Ret::default()
        });
    }
    const CALLBACK_DOUBLE: u32 = 0x0900_0130;
    fn install_visitor(e: &mut Engine, size: Option<u8>) -> Visits {
        let seen: Visits = Rc::default();
        let log = Rc::clone(&seen);
        e.register_double(CALLBACK_DOUBLE, move |e, a| {
            let words = std::array::from_fn(|i| e.mem.u32(a[0] + 4 * i as u32));
            log.borrow_mut().push((a.to_vec(), words));
            if let Some(size) = size {
                e.mem.set_u8(a[1] + 3, size);
            }
            Ret {
                eax: a[1] + u32::from(e.mem.u8(a[1] + 3)),
                ..Ret::default()
            }
        });
        seen
    }
    fn visit_input(e: &mut Engine) -> u32 {
        let at = e.mem.alloc(0x20);
        for word in 0..8 {
            e.mem.set_u32(at + 4 * word, 0x1000 + word);
        }
        at
    }
    type Visits = crate::Observations<(Vec<u32>, [u32; 8])>;
    #[test]
    fn hk_agent1n_machine_invalidate_tim() {
        Diff::new(entry!(
            0x00da_3510,
            contact_ops::hkpagent1nmachine::hk_agent1n_machine_invalidate_tim(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.map(0x0126_8000, 0x1000);

            e.mem
                .set_f32(WARP_MISMATCH_TIME, f32::from_bits(0x7f80_0001));
            let (first, a) = sector(e, &[(4, 1, 0x30), (0, 0, 0x10), (2, 2, 0x20)]);
            let (second, _b) = sector(e, &[(10, 1, 0x20), (13, 1, 0x30), (1, 0, 0x10)]);
            for word in 0..8 {
                e.mem.set_u32(a[0] + 0xc + 4 * word, 0x1111_1111);
            }
            e.mem.set_u32(a[2] + 0xc, 0x2222_2222);
            let walked = track(e, &[first, second]);
            let (_, input) = dispatcher(e, INVALIDATE_TIME_FUNCTION, &[(1, FUNCTION_A)]);
            e.register_double(FUNCTION_A, |_, _| Ret::default());
            args![walked, input].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_agent1n_machine_warp_time() {
        Diff::new(entry!(
            0x00da_35f0,
            contact_ops::hkpagent1nmachine::hk_agent1n_machine_warp_time(Ptr, f32, f32, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.map(0x0126_8000, 0x1000);

            e.mem.set_f32(WARP_MISMATCH_TIME, -1.0);
            let (first, a) = sector(
                e,
                &[(4, 1, 0x30), (12, 1, 0x30), (2, 1, 0x20), (3, 2, 0x20)],
            );
            let (second, _b) = sector(e, &[(0, 0, 0x10), (14, 1, 0x20), (1, 0, 0x10)]);
            e.mem.set_f32(a[0] + 0xc, 2.0);
            e.mem.set_f32(a[1] + 0xc, 3.0);
            let walked = track(e, &[first, second]);
            let (_, input) = dispatcher(e, WARP_TIME_FUNCTION, &[(1, FUNCTION_A)]);
            e.register_double(FUNCTION_A, |_, _| Ret::default());
            args![walked, 2.0f32, 5.0f32, input].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn destroys_the_agent_when_the_flag_is_clear() {
        Diff::new(entry!(0x00da_3f90, contact_ops::hkpagent1nmachine::destroys_the_agent_when_the_flag_is_clear(Ptr, Ptr, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        e.map(0x0126_8000, 0x1000);



        let c = context(e, 4, false, 2, true);
args![c.ctx, c.entry, 0x1234u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn destroys_the_agent_when_the_flag_is_clear_ov2() {
        Diff::new(entry!(0x00da_40e0, contact_ops::hkpagent1nmachine::destroys_the_agent_when_the_flag_is_clear_ov2(Ptr, Ptr, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        e.map(0x0126_8000, 0x1000);



        let c = context(e, 0, false, 2, true);
args![c.ctx, c.entry, 0x1234u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_agent1n_machine_destroy() {
        Diff::new(entry!(
            0x00da_42b0,
            contact_ops::hkpagent1nmachine::hk_agent1n_machine_destroy(Ptr, Ptr, u32, u32)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.map(0x0126_8000, 0x1000);

            let _allocator = install_allocator(e);
            let (first, _a) = sector(e, &[(4, 1, 0x30), (0, 0, 0x10), (2, 1, 0x20)]);
            let (second, _b) = sector(e, &[(13, 1, 0x30), (0, 0, 0x10), (1, 0, 0x10)]);
            let walked = track(e, &[first, second]);
            let _data = e.mem.u32(walked);
            let (dispatcher, _) = dispatcher(e, DESTROY_FUNCTION, &[(1, FUNCTION_A)]);
            e.register_double(FUNCTION_A, |_, _| Ret::default());
            args![walked, dispatcher, 11u32, 22u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn makes_a_track_with_one_end_sector() {
        Diff::new(entry!(
            0x00da_4430,
            contact_ops::hkpagent1nmachine::makes_a_track_with_one_end_sector(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.map(0x0126_8000, 0x1000);

            let _allocator = install_allocator(e);
            install_reserve(e);
            let walked = e.mem.alloc(0x10);
            e.mem.set_u32(walked + 4, 9);
            e.mem.set_u32(walked + 8, 0x8000_0000);
            args![walked].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_agent1n_machine_visit_all_agents() {
        Diff::new(entry!(
            0x00da_44d0,
            contact_ops::hkpagent1nmachine::hk_agent1n_machine_visit_all_agents(Ptr, Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.map(0x0126_8000, 0x1000);

            let _allocator = install_allocator(e);
            let _seen = install_visitor(e, None);
            let input = visit_input(e);
            let (first, _) = sector(
                e,
                &[
                    (2, 1, 0x20),
                    (7, 0, 0x10),
                    (0, 0, 0x10),
                    (5, 1, 0x30),
                    (1, 0, 0x10),
                ],
            );
            let walked = track(e, &[first]);
            args![walked, input, CALLBACK_DOUBLE].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkdisplayplane {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{contact_ops, HAVOK};
    fn plane(e: &mut Engine) -> u32 {
        let this = e.mem.alloc(0xa0);
        for (offset, v) in [(0x60, A), (0x70, B), (0x80, C), (0x90, D)] {
            store_vec(e, this + offset, v);
        }
        this
    }
    const A: Vec4 = [1.0, 2.0, 3.0, 4.0];
    const B: Vec4 = [10.0, 20.0, 30.0, 40.0];
    const C: Vec4 = [-1.0, 4.0, 2.0, 7.0];
    const D: Vec4 = [2.0, 3.0, 5.0, 6.0];
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    #[test]
    fn hk_display_plane_create_plane_points() {
        Diff::new(entry!(0x00de_4e20, contact_ops::hkdisplayplane::hk_display_plane_create_plane_points(Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{




        let this = plane(e);
        let out = e.mem.alloc(0x40);
args![this, out].to_vec()
}).run().assert_same();
    }
}

mod support_101_the_drift_along_the_normal_is_a_difference_of_two_cross_products {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{contact_ops, HAVOK};
    fn put(e: &mut Engine, at: u32, lanes: [f32; 4]) {
        for (lane, value) in lanes.iter().enumerate() {
            e.mem.set_f32(at + 4 * lane as u32, *value);
        }
    }
    #[test]
    fn the_drift_along_the_normal_is_a_difference_of_two_cross_products() {
        Diff::new(entry!(0x00df_2510, contact_ops::support_101_the_drift_along_the_normal_is_a_difference_of_two_cross_products::the_drift_along_the_normal_is_a_difference_of_two_cross_products(Ptr, Ptr, Ptr, Ptr, Ptr) -> f32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let a1 = e.mem.alloc(0x1d0 + 0x10);
        let a2 = e.mem.alloc(0x1d0 + 0x10);
        let a3 = e.mem.alloc(0x10);
        let a4 = e.mem.alloc(0x10);
        let a5 = e.mem.alloc(0x20);
        put(e, a5, [5.0, 3.0, 2.0, 0.0]);
        put(e, a5 + 0x10, [1.0, 2.0, 3.0, 0.0]);
        put(e, a3, [1.0, 1.0, 1.0, 0.0]);
        put(e, a4, [2.0, 0.0, 1.0, 0.0]);
        put(e, a1 + 0x1c0, [1.0, 2.0, 3.0, 0.0]);
        put(e, a1 + 0x1b0, [1.0, 0.0, 0.0, 0.0]);
        put(e, a2 + 0x1c0, [0.0, 1.0, 2.0, 0.0]);
        put(e, a2 + 0x1b0, [0.0, 1.0, 0.0, 0.0]);


args![a1, a2, a3, a4, a5].to_vec()
}).run().assert_same();
    }
}
