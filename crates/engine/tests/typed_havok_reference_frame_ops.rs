//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkadefaultanimatedreferenceframe {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{reference_frame_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const ANGLE_LOWER_LIMIT: u32 = 0x0101_ff58;
    const ANGLE_PERIOD: u32 = 0x0101_ff48;
    const ANGLE_UPPER_LIMIT: u32 = 0x0101_ff40;
    const CONJUGATE_MASK: u32 = 0x010c_4c00;
    const FLOAT_TO_INT: u32 = 0x00ec_62c0;
    const MISALIGNMENT_LIMIT: u32 = 0x0101_3ea4;
    const NEGATIVE_HALF_VECTOR: u32 = 0x010c_71e0;
    const ONES_INTERPOLATION: u32 = 0x010e_c7f0;
    const SET_AXIS_ANGLE: u32 = 0x00cb_2450;
    const SIGN_MASK: u32 = 0x010c_44d0;
    const THREE_LANE_MASK: u32 = 0x010c_4c10;
    const TWO_POW_32: u32 = 0x0109_9378;
    fn store_lanes(e: &mut Engine, at: u32, lanes: Vec4) {
        for (lane, value) in lanes.into_iter().enumerate() {
            e.mem
                .set_u32(at.wrapping_add(4 * lane as u32), value.to_bits());
        }
    }
    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn install_float_to_int(e: &mut Engine, calls: &Calls, forced: Option<u32>) {
        logged(e, calls, FLOAT_TO_INT, move |_, a| {
            let value = f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32));
            let eax = match forced {
                Some(index) => index,
                None if value.is_nan() => 0x8000_0000,
                None => value as i32 as u32,
            };
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }
    fn keyed_object(e: &mut Engine) -> u32 {
        let this = e.mem.alloc(0x40);
        let keys = e.mem.alloc(5 * 16);
        for index in 0..5u32 {
            let i = index as f32;
            put(e, keys + 16 * index, [i, 10.0 * i, 100.0 * i, i / 4.0]);
        }
        e.mem.set_f32(this + 0x30, 4.0);
        e.mem.set_u32(this + 0x34, keys);
        e.mem.set_u32(this + 0x38, 5);
        this
    }
    fn logged(
        e: &mut Engine,
        calls: &Calls,
        address: u32,
        mut body: impl FnMut(&mut Engine, &[u32]) -> Ret + 'static,
    ) {
        let calls = Rc::clone(calls);
        e.register_double(address, move |e, a| {
            calls.borrow_mut().push((address, a.to_vec()));
            body(e, a)
        });
    }
    fn pi() -> f64 {
        f64::from_bits(0x4009_21fb_6000_0000)
    }
    fn tau() -> f64 {
        f64::from_bits(0x4019_21fb_6000_0000)
    }
    fn put(e: &mut Engine, at: u32, lanes: Vec4) {
        store_lanes(e, at, lanes);
    }
    pub(crate) type Vec4 = [f32; 4];
    pub(crate) const FLOAT_ONE: u32 = 0x0101_2068;
    pub(crate) const ONES_VECTOR: u32 = 0x010c_7170;
    fn options_record(e: &mut Engine, flags: [u8; 4]) -> u32 {
        let record = e.mem.alloc(0x40);
        for (index, flag) in flags.into_iter().enumerate() {
            e.mem.set_u8(record + 0x10 + index as u32, flag);
        }
        put(e, record + 0x20, [1.0, 0.0, 0.0, 0.0]);
        put(e, record + 0x30, [0.0, 1.0, 0.0, 0.0]);
        record
    }
    const QUATERNION_MUL: u32 = 0x00c6_6320;
    const REFERENCE_FRAME_SLOT: u32 = 0xc;
    fn framed_object(e: &mut Engine, calls: &Calls) -> u32 {
        let this = e.mem.alloc(0x40);
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(this, vtable);
        e.mem
            .set_u32(vtable + REFERENCE_FRAME_SLOT, REFERENCE_FRAME);
        e.mem.set_f32(this + 0x30, 4.0);
        logged(e, calls, REFERENCE_FRAME, |e, a| {
            let time = f32::from_bits(a[1]);
            let frame = if time == 4.0 {
                [
                    [10.0, 4.0, 7.0, 0.0],
                    [0.0, 0.0, 1.0, 0.0],
                    [2.0, 2.0, 2.0, 0.0],
                ]
            } else {
                [
                    [time, 2.0 * time, 3.0 * time, 0.0],
                    [0.0, 0.0, 0.0, 1.0],
                    [1.0, 1.0, 1.0, 0.0],
                ]
            };
            for (part, lanes) in frame.into_iter().enumerate() {
                put(e, a[2] + 0x10 * part as u32, lanes);
            }
            Ret::default()
        });
        this
    }
    fn install_mul(e: &mut Engine) {
        e.register_double(QUATERNION_MUL, |e, a| {
            let product = quaternion_product(get(e, a[1]), get(e, a[2]));
            put(e, a[0], product);
            Ret::default()
        });
    }
    const REFERENCE_FRAME: u32 = 0x00e4_1100;
    fn get(e: &Engine, at: u32) -> Vec4 {
        load_vec(e, at)
    }
    fn quaternion_product(a: Vec4, b: Vec4) -> Vec4 {
        [
            a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
            a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
            a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
            a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
        ]
    }
    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    const MESSAGE_SINK: u32 = 0x0126_8360;
    const PROJECT: u32 = 0x00e4_1220;
    const QUATERNION_PAIR_OP: u32 = 0x00c7_4ac0;
    const SAMPLER: u32 = 0x00e4_1bf0;
    const STREAM_CONSTRUCT: u32 = 0x00cb_1600;
    const STREAM_DESTRUCT: u32 = 0x00cc_00e0;
    const STREAM_WRITE_FLOAT: u32 = 0x00cc_0320;
    const STREAM_WRITE_STRING: u32 = 0x00cc_01c0;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    type Pairs = Rc<RefCell<Vec<(Vec4, Vec4)>>>;
    const SINK_FUNCTION: u32 = 0x0070_0001;
    type Views = Rc<RefCell<Vec<(Vec4, Vec4)>>>;
    fn results(count: usize) -> Vec<Vec4> {
        (0..count)
            .map(|n| [n as f32 + 1.0, 0.0, 0.0, 0.0])
            .collect()
    }
    const FIRST_LANE_BASE: u32 = 0x010c_7160;
    const QUATERNION_THUNK: u32 = 0x0056_11c0;
    fn track_of_three(e: &mut Engine) -> u32 {
        let base = e.mem.alloc(3 * 0x30);
        let entries: [[Vec4; 3]; 3] = [
            [[0.0; 4], [0.0, 0.0, 0.0, 1.0], [1.0, 1.0, 1.0, 0.0]],
            [
                [2.0, 4.0, 6.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [3.0, 3.0, 3.0, 0.0],
            ],
            [
                [4.0, 8.0, 12.0, 0.0],
                [0.0, 0.0, -1.0, 0.0],
                [5.0, 5.0, 5.0, 0.0],
            ],
        ];
        for (index, entry) in entries.iter().enumerate() {
            for (part, lanes) in entry.iter().enumerate() {
                put(e, base + 0x30 * index as u32 + 0x10 * part as u32, *lanes);
            }
        }
        base
    }
    #[test]
    fn hka_default_animated_reference_frame_get_reference_frame() {
        Diff::new(entry!(0x00e4_1100, reference_frame_ops::hkadefaultanimatedreferenceframe::hka_default_animated_reference_frame_get_reference_frame(Ptr, f32, Ptr)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                for lane in 0..4u32 {
                    let at = 4 * lane;
                    let three = if lane < 3 { u32::MAX } else { 0 };
                    e.mem.set_f32(ONES_INTERPOLATION + at, 1.0);
                    e.mem.set_f32(ONES_VECTOR + at, 1.0);
                    e.mem.set_f32(NEGATIVE_HALF_VECTOR + at, -0.5);
                    e.mem.set_u32(SIGN_MASK + at, 0x8000_0000);
                    e.mem.set_u32(CONJUGATE_MASK + at, three & 0x8000_0000);
                    e.mem.set_u32(THREE_LANE_MASK + at, three);
                }
                e.mem.set_f32(FLOAT_ONE, 1.0);
                e.mem.set_f32(TWO_POW_32, 4_294_967_296.0);
                e.mem.set_f32(MISALIGNMENT_LIMIT, 0.01);
                e.mem.set_f64(ANGLE_UPPER_LIMIT, pi());
                e.mem.set_f64(ANGLE_PERIOD, tau());
                e.mem.set_f64(ANGLE_LOWER_LIMIT, -pi());
                let calls: Calls = Rc::default();
                logged(e, &calls, SET_AXIS_ANGLE, |_, _| Ret::default());
                install_float_to_int(e, &calls, None);
                let this = keyed_object(e);
                let out = e.mem.alloc(0x30);
                args![this, 2.5f32, out].to_vec()
            })
            .goes_by_address(&[0x00cb_2450]).run()
            .assert_same();
    }

    #[test]
    fn hka_default_animated_reference_frame_project() {
        Diff::new(entry!(0x00e4_1220, reference_frame_ops::hkadefaultanimatedreferenceframe::hka_default_animated_reference_frame_project(Ptr, Ptr, Ptr, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                for lane in 0..4u32 {
                    let at = 4 * lane;
                    let three = if lane < 3 { u32::MAX } else { 0 };
                    e.mem.set_f32(ONES_INTERPOLATION + at, 1.0);
                    e.mem.set_f32(ONES_VECTOR + at, 1.0);
                    e.mem.set_f32(NEGATIVE_HALF_VECTOR + at, -0.5);
                    e.mem.set_u32(SIGN_MASK + at, 0x8000_0000);
                    e.mem.set_u32(CONJUGATE_MASK + at, three & 0x8000_0000);
                    e.mem.set_u32(THREE_LANE_MASK + at, three);
                }
                e.mem.set_f32(FLOAT_ONE, 1.0);
                e.mem.set_f32(TWO_POW_32, 4_294_967_296.0);
                e.mem.set_f32(MISALIGNMENT_LIMIT, 0.01);
                e.mem.set_f64(ANGLE_UPPER_LIMIT, pi());
                e.mem.set_f64(ANGLE_PERIOD, tau());
                e.mem.set_f64(ANGLE_LOWER_LIMIT, -pi());
                let options = options_record(e, [1, 1, 1, 0]);
                let vector = e.mem.alloc(0x20);
                put(e, vector, [2.0, -3.0, 4.0, 0.0]);
                let previous = e.mem.alloc(0x10);
                let out = e.mem.alloc(0x10);
                put(e, out, [9.0; 4]);
                args![options, vector, previous, out].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hka_default_animated_reference_frame_get_delta_reference_frame() {
        Diff::new(entry!(0x00e4_13d0, reference_frame_ops::hkadefaultanimatedreferenceframe::hka_default_animated_reference_frame_get_delta_reference_frame(Ptr, f32, f32, i32, Ptr)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                for lane in 0..4u32 {
                    let at = 4 * lane;
                    let three = if lane < 3 { u32::MAX } else { 0 };
                    e.mem.set_f32(ONES_INTERPOLATION + at, 1.0);
                    e.mem.set_f32(ONES_VECTOR + at, 1.0);
                    e.mem.set_f32(NEGATIVE_HALF_VECTOR + at, -0.5);
                    e.mem.set_u32(SIGN_MASK + at, 0x8000_0000);
                    e.mem.set_u32(CONJUGATE_MASK + at, three & 0x8000_0000);
                    e.mem.set_u32(THREE_LANE_MASK + at, three);
                }
                e.mem.set_f32(FLOAT_ONE, 1.0);
                e.mem.set_f32(TWO_POW_32, 4_294_967_296.0);
                e.mem.set_f32(MISALIGNMENT_LIMIT, 0.01);
                e.mem.set_f64(ANGLE_UPPER_LIMIT, pi());
                e.mem.set_f64(ANGLE_PERIOD, tau());
                e.mem.set_f64(ANGLE_LOWER_LIMIT, -pi());
                let calls: Calls = Rc::default();
                let this = framed_object(e, &calls);
                install_mul(e);
                let out = e.mem.alloc(0x30);

                args![this, 0.5f32, 1.0f32, 1i32, out].to_vec()
            })
            .goes_by_address(&[0x00c6_6320]).run()
            .assert_same();
    }

    #[test]
    fn hka_default_animated_reference_frame_hka_default_animated_reference_frame() {
        Diff::new(entry!(0x00e4_1830, reference_frame_ops::hkadefaultanimatedreferenceframe::hka_default_animated_reference_frame_hka_default_animated_reference_frame(Ptr, Ptr) -> Ptr))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                for lane in 0..4u32 {
                    let at = 4 * lane;
                    let three = if lane < 3 { u32::MAX } else { 0 };
                    e.mem.set_f32(ONES_INTERPOLATION + at, 1.0);
                    e.mem.set_f32(ONES_VECTOR + at, 1.0);
                    e.mem.set_f32(NEGATIVE_HALF_VECTOR + at, -0.5);
                    e.mem.set_u32(SIGN_MASK + at, 0x8000_0000);
                    e.mem.set_u32(CONJUGATE_MASK + at, three & 0x8000_0000);
                    e.mem.set_u32(THREE_LANE_MASK + at, three);
                }
                e.mem.set_f32(FLOAT_ONE, 1.0);
                e.mem.set_f32(TWO_POW_32, 4_294_967_296.0);
                e.mem.set_f32(MISALIGNMENT_LIMIT, 0.01);
                e.mem.set_f64(ANGLE_UPPER_LIMIT, pi());
                e.mem.set_f64(ANGLE_PERIOD, tau());
                e.mem.set_f64(ANGLE_LOWER_LIMIT, -pi());
                let count_c = 4u32;
                let count_4 = 4u32;
                let flag = 0u8;
                let results = &results(5);
                let calls: Calls = Rc::default();
                let alloc = e.mem.alloc(0x10);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, alloc);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                logged(e, &calls, ARRAY_RESERVE, |e, a| {
                    let data = e.mem.alloc(a[2] * a[3]);
                    e.mem.set_u32(a[1], data);
                    e.mem.set_u32(a[1] + 8, a[2]);
                    Ret::default()
                });
                let queue = Rc::new(RefCell::new(results.to_vec()));
                let views: Views = Rc::default();
                let seen = Rc::clone(&views);
                logged(e, &calls, PROJECT, move |e, a| {
                    seen.borrow_mut().push((get(e, a[1]), get(e, a[2])));
                    let result = if queue.borrow().is_empty() {
                        [0.0; 4]
                    } else {
                        queue.borrow_mut().remove(0)
                    };
                    put(e, a[3], result);
                    Ret::default()
                });
                logged(e, &calls, SAMPLER, |e, a| {
                    put(e, a[0], [f32::from_bits(a[1]), 0.0, 0.0, 0.0]);
                    put(e, a[0] + 0x10, [0.0, 0.0, 0.0, 1.0]);
                    put(e, a[0] + 0x20, [1.0; 4]);
                    Ret::default()
                });
                let pairs: Pairs = Rc::default();
                let seen_pairs = Rc::clone(&pairs);
                logged(e, &calls, QUATERNION_PAIR_OP, move |e, a| {
                    seen_pairs.borrow_mut().push((get(e, a[1]), get(e, a[2])));
                    Ret::default()
                });
                for address in [STREAM_CONSTRUCT, STREAM_DESTRUCT] {
                    logged(e, &calls, address, |_, _| Ret::default());
                }
                for address in [STREAM_WRITE_STRING, STREAM_WRITE_FLOAT] {
                    logged(e, &calls, address, |_, a| Ret {
                        eax: a[0] + 1,
                        ..Ret::default()
                    });
                }
                let sink = e.mem.alloc(0x10);
                let sink_table = e.mem.alloc(0x20);
                e.mem.set_u32(sink, sink_table);
                e.mem.set_u32(sink_table + 0xc, SINK_FUNCTION);
                e.mem.set_u32(MESSAGE_SINK, sink);
                logged(e, &calls, SINK_FUNCTION, |_, _| Ret::default());

                let transforms = e.mem.alloc(0x30);
                put(e, transforms, [1.0, 2.0, 3.0, 0.0]);
                put(e, transforms + 0x10, [0.5; 4]);
                put(e, transforms + 0x20, [4.0, 5.0, 6.0, 0.0]);
                let options = e.mem.alloc(0x40);
                e.mem.set_u32(options, transforms);
                e.mem.set_u32(options + 4, count_4);
                e.mem.set_f32(options + 8, 3.0);
                e.mem.set_u32(options + 0xc, count_c);
                e.mem.set_u8(options + 0x13, flag);
                put(e, options + 0x20, [1.0, 0.0, 0.0, 0.0]);
                put(e, options + 0x30, [0.0, 1.0, 0.0, 0.0]);
                let this = e.mem.alloc(0x40);

                args![this, options].to_vec()
            })
            .goes_by_address(&[0x00e4_1220,0x00c8_5750,0x00c9_08c0,0x00e4_1bf0]).run()
            .assert_same();
    }

    #[test]
    fn sample_transform_track() {
        Diff::new(entry!(
            0x00e4_1bf0,
            reference_frame_ops::hkadefaultanimatedreferenceframe::sample_transform_track(
                Ptr, f32, Ptr, u32, f32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            for lane in 0..4u32 {
                let at = 4 * lane;
                let three = if lane < 3 { u32::MAX } else { 0 };
                e.mem.set_f32(ONES_INTERPOLATION + at, 1.0);
                e.mem.set_f32(ONES_VECTOR + at, 1.0);
                e.mem.set_f32(NEGATIVE_HALF_VECTOR + at, -0.5);
                e.mem.set_u32(SIGN_MASK + at, 0x8000_0000);
                e.mem.set_u32(CONJUGATE_MASK + at, three & 0x8000_0000);
                e.mem.set_u32(THREE_LANE_MASK + at, three);
            }
            e.mem.set_f32(FLOAT_ONE, 1.0);
            e.mem.set_f32(TWO_POW_32, 4_294_967_296.0);
            e.mem.set_f32(MISALIGNMENT_LIMIT, 0.01);
            e.mem.set_f64(ANGLE_UPPER_LIMIT, pi());
            e.mem.set_f64(ANGLE_PERIOD, tau());
            e.mem.set_f64(ANGLE_LOWER_LIMIT, -pi());
            let first_lane = 1.0f32;
            let calls: Calls = Rc::default();
            logged(e, &calls, QUATERNION_THUNK, |e, a| {
                let doubled = get(e, a[0]).map(|lane| lane * 2.0);
                put(e, a[0], doubled);
                Ret::default()
            });
            e.mem.set_f32(FIRST_LANE_BASE, first_lane);
            let track = track_of_three(e);
            let out = e.mem.alloc(0x30);

            args![out, 0.25f32, track, 3u32, 2.0f32].to_vec()
        })
        .goes_by_address(&[0x0056_11c0])
        .run()
        .assert_same();
    }
}
