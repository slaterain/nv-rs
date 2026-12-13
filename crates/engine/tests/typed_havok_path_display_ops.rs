//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkppointtopathdrawer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::path_display_ops;
    fn load_vec(e: &Engine, p: u32) -> [f32; 4] {
        std::array::from_fn(|i| e.mem.f32(p + 4 * i as u32))
    }
    fn store_vec(e: &mut Engine, p: u32, v: [f32; 4]) {
        for (i, x) in (0u32..).zip(v) {
            e.mem.set_f32(p + 4 * i, x);
        }
    }
    const CALC_PIVOT: u32 = 0x00de_e820;
    const DRAW_BODY_FRAMES: u32 = 0x00de_4530;
    const DRAW_PIVOTS: u32 = 0x00de_44c0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const QUARTER: u32 = 0x0101_622c;
    const RGB_FROM_FLOATS: u32 = 0x00ca_bb30;
    const SET_DISPLAY_HANDLER: u32 = 0x00e1_0a10;
    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;
    const TRANSFORM_SET_MUL: u32 = 0x00cb_2240;
    const UPDATE_COMMON_PARAMETERS: u32 = 0x00de_47e0;
    const FILL_DOUBLE: u32 = 0x0900_0602;
    const FREE_DOUBLE: u32 = 0x0900_0603;
    const LINE_DOUBLE: u32 = 0x0900_0601;
    #[test]
    fn hkp_point_to_path_drawer_draw_constraint() {
        Diff::new(entry!(
            0x00de_7020,
            path_display_ops::hkppointtopathdrawer::hkp_point_to_path_drawer_draw_constraint(
                Ptr, u32, u32, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f32(QUARTER, 0.25);
            for address in [
                SET_DISPLAY_HANDLER,
                CALC_PIVOT,
                DRAW_BODY_FRAMES,
                DRAW_PIVOTS,
                TRANSFORM_SET_MUL,
                FREE_DOUBLE,
            ] {
                e.register_double(address, |_, _| Ret::default());
            }
            e.register_double(UPDATE_COMMON_PARAMETERS, |e, a| {
                store_vec(e, a[2] + 0x30, [4.0, 5.0, 6.0, 7.0]);
                Ret::default()
            });
            e.register_double(SET_TRANSFORMED_POS, |e, a| {
                let point = load_vec(e, a[2]);
                store_vec(e, a[0], [point[0] + 100.0, point[1], point[2], point[3]]);
                Ret::default()
            });
            e.register_double(RGB_FROM_FLOATS, |_, _| Ret {
                eax: 0xc0de_0001,
                ..Ret::default()
            });
            e.register_double(LINE_DOUBLE, |_, _| Ret::default());
            let table = e.mem.alloc(0x40);
            e.mem.set_u32(table + 0x24, LINE_DOUBLE);
            let handler = e.mem.alloc(0x10);
            e.mem.set_u32(handler, table);
            let allocator_table = e.mem.alloc(0x40);
            e.mem.set_u32(allocator_table + 0x10, FREE_DOUBLE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, allocator_table);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let data = e.mem.alloc(0x100);
            let points = [
                [1.0, 2.0, 3.0, 1.0],
                [4.0, 5.0, 6.0, 1.0],
                [7.0, 8.0, 9.0, 1.0],
            ];
            let capacity = 5u32;
            let buffer = e.mem.alloc(0x10 * points.len() as u32 + 0x10);
            for (index, point) in points.iter().enumerate() {
                store_vec(e, buffer + 0x10 * index as u32, *point);
            }
            let count = points.len() as u32;
            let path_table = e.mem.alloc(0x40);
            e.mem.set_u32(path_table + 0x2c, FILL_DOUBLE);
            let path = e.mem.alloc(0x10);
            e.mem.set_u32(path, path_table);
            e.mem.set_u32(data + 0x18, path);
            e.register_double(FILL_DOUBLE, move |e, a| {
                e.mem.set_u32(a[1], buffer);
                e.mem.set_u32(a[1] + 4, count);
                e.mem.set_u32(a[1] + 8, capacity);
                Ret::default()
            });
            let runtime = e.mem.alloc(0x200);
            let constraint = e.mem.alloc(0x20);
            e.mem.set_u32(constraint + 0xc, data);
            e.mem.set_u32(constraint + 0x14, runtime);
            let drawer = e.mem.alloc(0x100);

            args![drawer, constraint, handler, 11u32, 22u32].to_vec()
        })
        .goes_by_address(&[
            0x00e1_0a10,
            0x00de_47e0,
            0x00de_e820,
            0x00de_4530,
            0x00de_44c0,
            0x00cb_2240,
            0x00c7_f640,
            0x00ca_bb30,
            0x00c8_5750,
        ])
        .run()
        .assert_same();
    }
}
