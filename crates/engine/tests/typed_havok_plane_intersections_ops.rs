//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod support_92_closest_line_points {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{plane_intersections_ops, HAVOK};
    const EPSILON: u32 = 0x0104_da4c;
    const HALF: u32 = 0x0101_1588;
    const LINE_EPSILON: u32 = 0x010c_b420;
    const MARGIN_STEP: u32 = 0x010c_9300;
    const MINIMUM_ADVANCE: u32 = 0x0103_2980;
    const ONE: u32 = 0x0101_2070;
    const ONE_THOUSANDTH: u32 = 0x0101_6978;
    const PLANE_TOLERANCE: u32 = 0x0104_ffb8;
    const SQUARE_ROOT: u32 = 0x00ec_6040;
    type Vec4 = [f32; 4];
    const ZERO: u32 = 0x0101_2060;
    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    fn vec_at(e: &mut Engine, v: Vec4) -> u32 {
        let addr = e.mem.alloc(16);
        store_vec(e, addr, v);
        addr
    }
    fn projection(
        e: &mut Engine,
        radius: f32,
        margins: [f32; 2],
        blend: f32,
        side: Vec4,
    ) -> Projection {
        let shape = e.mem.alloc(0x40);
        store_vec(e, shape, [0.0, 0.0, 1.0, 0.0]);
        store_vec(e, shape + 0x10, [1.0, 2.0, 3.0, 0.0]);
        e.mem.set_f32(shape + 0x20, radius);
        e.mem.set_f32(shape + 0x24, margins[0]);
        e.mem.set_f32(shape + 0x28, margins[1]);
        e.mem.set_f32(shape + 0x2c, blend);
        let input = e.mem.alloc(0x80);
        store_vec(e, input + 0x30, side);
        let context = e.mem.alloc(0x70);
        e.mem.set_u32(context + 0x38, input);
        let point = vec_at(e, [5.0, 2.0, 6.0, 0.0]);
        let out = e.mem.alloc(16);
        Projection {
            shape,
            context,
            point,
            out,
        }
    }
    struct Projection {
        shape: u32,
        context: u32,
        point: u32,
        out: u32,
    }
    fn three_planes(e: &mut Engine, offsets: [f32; 3]) -> World {
        let w = world(e);
        for (n, offset) in offsets.into_iter().enumerate() {
            let mut normal = [0.0; 4];
            normal[n] = 1.0;
            let mut along = [0.0; 4];
            along[n] = offset;
            set_plane(e, &w, n as u32, [normal, along], [0.0; 4]);
        }
        w
    }
    struct World {
        context: u32,
        planes: u32,
    }
    fn set_plane(e: &mut Engine, w: &World, index: u32, vectors: [Vec4; 2], scalars: [f32; 4]) {
        let plane = w.planes + 0x40 * index;
        for (n, vector) in vectors.into_iter().enumerate() {
            store_vec(e, plane + 0x10 * n as u32, vector);
        }
        for (n, scalar) in scalars.into_iter().enumerate() {
            e.mem.set_f32(plane + 0x20 + 4 * n as u32, scalar);
        }
    }
    fn world(e: &mut Engine) -> World {
        let context = e.mem.alloc(0x70);
        let input = e.mem.alloc(0x80);
        let output = e.mem.alloc(0x40);
        let planes = e.mem.alloc(0x40 * 4);
        let records = e.mem.alloc(0x10 * 4);
        e.mem.set_u32(context + 0x38, input);
        e.mem.set_u32(context + 0x3c, output);
        e.mem.set_u32(input + 0x48, planes);
        e.mem.set_u32(output + 0x24, records);
        store_vec(e, input + 0x20, [100.0; 4]);
        World { context, planes }
    }
    #[test]
    fn closest_line_points() {
        Diff::new(entry!(0x00d2_31b0, plane_intersections_ops::support_92_closest_line_points::closest_line_points(Ptr, Ptr, Ptr, Ptr, Ptr) -> bool))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_f32(EPSILON, f32::from_bits(0x3400_0000));
                e.mem.set_f32(PLANE_TOLERANCE, -0.001);
                e.mem.set_f64(LINE_EPSILON, 2.0_f64.powi(-20));
                e.mem.set_f64(HALF, 0.5);
                e.mem.set_f64(ZERO, 0.0);
                e.mem.set_f64(ONE, 1.0);
                e.mem.set_f64(ONE_THOUSANDTH, f64::from(0.001_f32));
                e.mem.set_f64(MINIMUM_ADVANCE, f64::from(0.0001_f32));
                e.mem.set_f64(MARGIN_STEP, 2.0_f64.powi(-23));
                e.register_double(SQUARE_ROOT, |_, a| {
                    let bits = u64::from(a[0]) | (u64::from(a[1]) << 32);
                    Ret {
                        st0: f64::from_bits(bits).sqrt(),
                        ..Ret::default()
                    }
                });
                let from = vec_at(e, [0.0, 0.0, 0.0, 0.0]);
                let direction = vec_at(e, [1.0, 0.0, 0.0, 0.0]);
                let other_from = vec_at(e, [2.0, 1.0, 0.0, 0.0]);
                let other_direction = vec_at(e, [0.0, 0.0, 1.0, 0.0]);
                let out = e.mem.alloc(0x30);

                args![from, direction, other_from, other_direction, out].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn project_onto_plane() {
        Diff::new(entry!(
            0x00d2_34e0,
            plane_intersections_ops::support_92_closest_line_points::project_onto_plane(
                Ptr, Ptr, Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f32(EPSILON, f32::from_bits(0x3400_0000));
            e.mem.set_f32(PLANE_TOLERANCE, -0.001);
            e.mem.set_f64(LINE_EPSILON, 2.0_f64.powi(-20));
            e.mem.set_f64(HALF, 0.5);
            e.mem.set_f64(ZERO, 0.0);
            e.mem.set_f64(ONE, 1.0);
            e.mem.set_f64(ONE_THOUSANDTH, f64::from(0.001_f32));
            e.mem.set_f64(MINIMUM_ADVANCE, f64::from(0.0001_f32));
            e.mem.set_f64(MARGIN_STEP, 2.0_f64.powi(-23));
            e.register_double(SQUARE_ROOT, |_, a| {
                let bits = u64::from(a[0]) | (u64::from(a[1]) << 32);
                Ret {
                    st0: f64::from_bits(bits).sqrt(),
                    ..Ret::default()
                }
            });
            let p = projection(e, 0.0, [0.0, 0.0], 0.0, [0.0; 4]);

            args![p.shape, p.point, p.out, p.context].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn intersect_three_planes() {
        Diff::new(entry!(
            0x00d2_3ca0,
            plane_intersections_ops::support_92_closest_line_points::intersect_three_planes(
                Ptr, Ptr, Ptr, Ptr, u32, Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f32(EPSILON, f32::from_bits(0x3400_0000));
            e.mem.set_f32(PLANE_TOLERANCE, -0.001);
            e.mem.set_f64(LINE_EPSILON, 2.0_f64.powi(-20));
            e.mem.set_f64(HALF, 0.5);
            e.mem.set_f64(ZERO, 0.0);
            e.mem.set_f64(ONE, 1.0);
            e.mem.set_f64(ONE_THOUSANDTH, f64::from(0.001_f32));
            e.mem.set_f64(MINIMUM_ADVANCE, f64::from(0.0001_f32));
            e.mem.set_f64(MARGIN_STEP, 2.0_f64.powi(-23));
            e.register_double(SQUARE_ROOT, |_, a| {
                let bits = u64::from(a[0]) | (u64::from(a[1]) << 32);
                Ret {
                    st0: f64::from_bits(bits).sqrt(),
                    ..Ret::default()
                }
            });
            let w = three_planes(e, [7.0, 8.0, 9.0]);
            let out = e.mem.alloc(16);
            let point = vec_at(e, [0.0; 4]);
            let planes = [w.planes, w.planes + 0x40, w.planes + 0x80];

            args![w.context, planes[0], planes[1], planes[2], 0u32, point, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
