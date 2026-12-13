//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;

mod hkpspherecapsuleagent {
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const ZERO_F32: u32 = 0x0101_1d78;
    const THREE_F32: u32 = 0x0101_7718;
    const HALF_F32: u32 = 0x0101_6248;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::triangle_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const CLOSEST_POINT_ON_SEGMENT: u32 = 0x00d2_30e0;
    const ENDS: [Vec4; 2] = [[0.0, 0.0, 0.0, 0.0], [0.0, 0.0, 10.0, 0.0]];
    pub(crate) const IDENTITY: [Vec4; 4] = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    const NEAR: Vec4 = [1.0, 2.0, 1.5, 1.0];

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
    pub(crate) fn shaped_body(
        e: &mut Engine,
        radius: f32,
        points: &[Vec4],
        rows: [Vec4; 4],
    ) -> u32 {
        let shape = e.mem.alloc(0x60);
        e.mem.set_f32(shape + 0x10, radius);
        for (n, point) in points.iter().enumerate() {
            store_vec(e, shape + 0x20 + 0x10 * n as u32, *point);
        }
        let motion = e.mem.alloc(0x40);
        for (row, value) in rows.into_iter().enumerate() {
            store_vec(e, motion + 0x10 * row as u32, value);
        }
        let body = e.mem.alloc(0x10);
        e.mem.set_u32(body, shape);
        e.mem.set_u32(body + 8, motion);
        body
    }
    pub(crate) fn sphere_body(e: &mut Engine, radius: f32, centre: [f32; 3]) -> u32 {
        let rows = [
            IDENTITY[0],
            IDENTITY[1],
            IDENTITY[2],
            [centre[0], centre[1], centre[2], 1.0],
        ];
        shaped_body(e, radius, &[], rows)
    }
    pub(crate) fn vector_double(
        e: &mut Engine,
        log: &Log,
        address: u32,
        pointers: &'static [(usize, u32)],
        eax: u32,
        after: impl Fn(&mut Engine, &[u32]) + 'static,
    ) -> Seen {
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        let copy = Rc::clone(&seen);
        let log = Rc::clone(log);
        e.register_double(address, move |e, a| {
            log.borrow_mut().push((address, a.to_vec()));
            let vectors = pointers
                .iter()
                .flat_map(|&(index, count)| (0..count).map(move |n| (index, n)))
                .map(|(index, n)| load_vec(e, a[index] + 0x10 * n))
                .collect();
            copy.borrow_mut().push(vectors);
            after(e, a);
            Ret {
                eax,
                ..Ret::default()
            }
        });
        seen
    }
    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;
    pub(crate) type Seen = Rc<RefCell<Vec<Vec<Vec4>>>>;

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
    fn sphere_capsule_contact() {
        Diff::new(entry!(0x00d3_e530, triangle_ops::hkpspherecapsuleagent::sphere_capsule_contact(Ptr, Ptr, Ptr, Ptr) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                let tolerance = 0.0f32;
                let ends = ENDS;
                let closest = NEAR;
                e.set_global(ZERO_F32, 0.0f32);
                e.set_global(THREE_F32, 3.0f32);
                e.set_global(HALF_F32, 0.5f32);
                for lane in 0..4u32 {
                    e.mem.set_u32(0x010c_44d0 + 4 * lane, 0x8000_0000);
                    let sign = if lane < 3 { 0x8000_0000 } else { 0 };
                    e.mem.set_u32(0x010c_4c00 + 4 * lane, sign);
                }
                let log = new_log();
                let (_stream, _records) = monitor(e, 0x100);
                let a = sphere_body(e, 1.0, [1.0, 2.0, 3.0]);
                let b = shaped_body(e, 1.0, &ends, IDENTITY);
                let input = e.mem.alloc(0x20);
                e.mem.set_f32(input + 8, tolerance);
                let _seen = vector_double(
                    e,
                    &log,
                    CLOSEST_POINT_ON_SEGMENT,
                    &[(0, 1), (1, 1), (2, 1)],
                    0,
                    move |e, a| store_vec(e, a[3], closest),
                );
                let out = e.mem.alloc(0x20);
                args![a, b, input, out].to_vec()
            })
            .goes_by_address(&[0x00d2_30e0,0x00ed_2808,0x00ed_2795]).run()
            .assert_same();
    }
}

mod hkgeometryprocessing {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{triangle_ops, HAVOK};
    const ABS_MASK: u32 = 0x0101_7d10;
    const BLEND_SCALAR: u32 = 0x0101_6248;
    const EDGE_SUM_THRESHOLD: u32 = 0x0104_da4c;
    const HALF_PI_DOUBLE: u32 = 0x0103_0f38;
    const HALVES: u32 = 0x010c_71d0;
    const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
    pub(crate) const ONES: u32 = 0x010e_c7f0;
    const QUARTER_SCALAR: u32 = 0x0101_622c;
    const THIRD_SCALAR: u32 = 0x0106_c2e0;
    const THREE_DOUBLE: u32 = 0x0102_1928;
    const TWO_DOUBLE: u32 = 0x0101_1590;
    pub(crate) type Vec4 = [f32; 4];
    const X87_COS: u32 = 0x00ec_9f70;
    const X87_SIN: u32 = 0x00ec_a0a0;
    pub(crate) const X87_SQRT: u32 = 0x00ec_6040;
    pub(crate) fn store_vec4(e: &mut Engine, at: u32, v: Vec4) {
        for (i, lane) in v.into_iter().enumerate() {
            e.mem.set_u32(at + 4 * i as u32, lane.to_bits());
        }
    }
    fn float_setup(e: &mut Engine) {
        constants(e);
        x87_function_doubles(e);
    }
    fn vector(e: &mut Engine, lanes: Vec4) -> u32 {
        let at = e.mem.alloc(16);
        store_vec4(e, at, lanes);
        at
    }
    fn constants(e: &mut Engine) {
        for page in [
            0x010c_7000,
            0x0101_7000,
            0x0101_1000,
            0x0101_6000,
            0x010e_c000,
            0x0106_c000,
        ] {
            e.map(page, 0x1000);
        }
        e.mem.write(HALVES, &[0, 0, 0, 0x3f].repeat(4));
        e.mem.write(ABS_MASK, &[0xff, 0xff, 0xff, 0x7f].repeat(4));
        e.mem.write(ONES, &[0, 0, 0x80, 0x3f].repeat(4));
        e.mem.set_f32(BLEND_SCALAR, 0.25);
        e.mem.set_f32(THIRD_SCALAR, 0.5);
        e.mem.set_f32(QUARTER_SCALAR, 0.25);
    }
    fn x87_function_doubles(e: &mut Engine) {
        for page in [0x0102_1000, 0x0103_0000, 0x0101_2000] {
            e.map(page, 0x1000);
        }
        e.mem.set_f64(TWO_DOUBLE, 2.0);
        e.mem.set_f64(THREE_DOUBLE, 3.0);
        e.mem
            .set_f64(HALF_PI_DOUBLE, f64::from_bits(0x3ff9_21fb_6000_0000));
        e.mem.set_f32(MINUS_ONE_FLOAT, -1.0);
        for (address, function) in [
            (X87_SQRT, f64::sqrt as fn(f64) -> f64),
            (X87_COS, f64::cos),
            (X87_SIN, f64::sin),
        ] {
            e.register_double(address, move |_, a| Ret {
                st0: function(f64_argument(a)),
                ..Ret::default()
            });
        }
    }
    fn f64_argument(a: &[u32]) -> f64 {
        f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32)
    }
    fn triangle(e: &mut Engine, corners: [[f32; 3]; 3]) -> u32 {
        let at = e.mem.alloc(0x30);
        for (i, p) in corners.iter().enumerate() {
            store_vec4(e, at + 0x10 * i as u32, [p[0], p[1], p[2], 0.0]);
        }
        at
    }
    #[test]
    fn triangle_quality() {
        Diff::new(entry!(0x00de_a980, triangle_ops::hkgeometryprocessing::triangle_quality(u32, u32, u32) -> f32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                float_setup(e);
                e.map(0x0104_d000, 0x1000);
                e.mem.set_f32(EDGE_SUM_THRESHOLD, 0.0);
                let a = vector(e, [0.0; 4]);
                let b = vector(e, [3.0, 0.0, 0.0, 0.0]);
                let c = vector(e, [0.0, 4.0, 0.0, 0.0]);

                args![a, b, c].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_geometry_processing_check_triangles_intersection() {
        Diff::new(entry!(0x00de_ab10, triangle_ops::hkgeometryprocessing::hk_geometry_processing_check_triangles_intersection(u32, u32) -> bool))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let a = triangle(e, [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 2.0, 0.0]]);
                let b = triangle(e, [[0.5, 0.5, -1.0], [0.5, 0.5, 1.0], [1.0, 1.0, 0.0]]);
                args![a, b].to_vec()
            })
            .run()
            .assert_same();
    }
}
