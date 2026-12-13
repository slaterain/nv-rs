//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod support_94_draw_triangle_normals {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::triangle_display_ops;
    const ANGLE_TABLE: u32 = 0x0126_9210;
    const ARC_STEPS: u32 = 0x0102_0758;
    const DEBUG_TAG: u32 = 0x0126_8fbc;
    const DOT_LIMIT: u32 = 0x010d_1640;
    const EDGE_FRACTION: u32 = 0x010d_1648;
    const HALF_FLOAT: u32 = 0x0101_6248;
    const ONES: u32 = 0x010e_c7f0;
    const SIGN_MASK: u32 = 0x010c_4c00;
    const THIRD_FLOAT: u32 = 0x0106_c2e0;
    const THREE_FLOAT: u32 = 0x0101_7718;
    const ZERO_FLOAT: u32 = 0x0101_1d78;
    fn store_lanes(e: &mut Engine, at: u32, value: Lanes) {
        for (lane, word) in value.into_iter().enumerate() {
            e.mem
                .set_u32(at.wrapping_add(lane as u32 * 4), word.to_bits());
        }
    }
    type Lanes = [f32; 4];
    #[test]
    fn draw_triangle_normals() {
        Diff::new(entry!(
            0x00d6_2780,
            triangle_display_ops::support_94_draw_triangle_normals::draw_triangle_normals(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let kind = 0u8;
            let sine = 0.0f32;
            let cosine = 1.0f32;
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f32(ZERO_FLOAT, 0.0);
            e.mem.set_f32(THREE_FLOAT, 3.0);
            e.mem.set_f32(HALF_FLOAT, 0.5);
            e.mem.set_f32(THIRD_FLOAT, f32::from_bits(0x3eaa_aaab));
            e.mem.set_f32(EDGE_FRACTION, f32::from_bits(0x3ef5_c28f));
            for lane in 0..4 {
                e.mem.set_f32(ONES + lane * 4, 1.0);
            }
            for (lane, bits) in [0x8000_0000u32, 0x8000_0000, 0x8000_0000, 0]
                .into_iter()
                .enumerate()
            {
                e.mem.set_u32(SIGN_MASK + lane as u32 * 4, bits);
            }
            e.mem
                .set_f64(DOT_LIMIT, f64::from_bits(0xbfef_5c29_0000_0000));
            e.mem.set_f64(ARC_STEPS, 10.0);
            e.mem.set_u32(DEBUG_TAG, 0x7e57);
            e.mem.set_f32(ANGLE_TABLE + u32::from(kind) * 4, sine);
            e.mem.set_f32(ANGLE_TABLE + u32::from(kind) * 4 + 4, cosine);
            e.register_double(0x0900_0171, |_, _| Ret::default());
            let display_vtable = e.mem.alloc(0x40);
            e.mem.set_u32(display_vtable + 0x24, 0x0900_0171);
            let display = e.mem.alloc(0x20);
            e.mem.set_u32(display, display_vtable);
            let holder = e.mem.alloc(0x20);
            e.mem.set_u32(holder, display);
            let this = holder + 0x10;

            let container_vtable = e.mem.alloc(0x20);
            for (slot, double) in [
                (8u32, 0x0900_0172u32),
                (0xc, 0x0900_0173),
                (0x14, 0x0900_0174),
            ] {
                e.mem.set_u32(container_vtable + slot, double);
            }
            let owner = e.mem.alloc(0x40);
            e.mem.set_u32(owner + 0x10, container_vtable);
            let body = e.mem.alloc(0x40);
            e.mem.set_u32(body + 0xc, 0xa);
            e.mem.set_u32(body + 0x34, owner);
            let entity = e.mem.alloc(0x140);
            e.mem.set_u32(entity + 0x10, body);
            for (row, lanes) in [
                (0xf0u32, [1.0f32, 0.0, 0.0, 0.0]),
                (0x100, [0.0, 1.0, 0.0, 0.0]),
                (0x110, [0.0, 0.0, 1.0, 0.0]),
                (0x120, [0.0, 0.0, 0.0, 1.0]),
            ] {
                store_lanes(e, entity + row, lanes);
            }
            let shape = e.mem.alloc(0x60);
            e.mem.set_u32(shape + 0xc, 3);
            e.mem.set_u8(shape + 0x16, kind);
            e.mem.set_u16(shape + 0x14, 0x1234);
            for (offset, lanes) in [
                (0x20u32, [0.0f32, 0.0, 0.0, 0.0]),
                (0x30, [1.0, 0.0, 0.0, 0.0]),
                (0x40, [0.0, 1.0, 0.0, 0.0]),
            ] {
                store_lanes(e, shape + offset, lanes);
            }
            e.register_double(0x0900_0172, |_, _| Ret {
                eax: 7,
                ..Ret::default()
            });
            e.register_double(0x0900_0173, |_, _| Ret {
                eax: 0xffff_ffff,
                ..Ret::default()
            });
            e.register_double(0x0900_0174, move |_, _| Ret {
                eax: shape,
                ..Ret::default()
            });

            let list = e.mem.alloc(0x10);
            let items = e.mem.alloc(8);
            e.mem.set_u32(items, entity);
            e.mem.set_u32(list + 8, items);
            e.mem.set_u32(list + 0xc, 1);
            e.register_double(0x00c9_29e0, move |_, _| Ret {
                eax: list,
                ..Ret::default()
            });
            for address in [0x00c9_1180, 0x00c9_05b0, 0x00c9_1190] {
                e.register_double(address, |_, _| Ret::default());
            }
            e.register_double(0x00dd_d620, |e, a| {
                store_lanes(e, a[3], [0.0, 0.0, 1.0, 0.0]);
                Ret::default()
            });
            e.register_double(0x00dd_cdf0, |_, _| Ret::default());

            e.set_global(0x0126_835c, 3u32);
            let stream = e.mem.alloc(0x40);
            let records = e.mem.alloc(0x40);
            e.mem.set_u32(stream + 4, records);
            e.mem.set_u32(stream + 0xc, records);
            e.register_double(0x00fd_f044, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });

            args![this, 0x5000u32].to_vec()
        })
        .goes_by_address(&[
            0x00c9_1180,
            0x00c9_29e0,
            0x00dd_d620,
            0x00dd_cdf0,
            0x00c9_1190,
        ])
        .run()
        .assert_same();
    }
}
