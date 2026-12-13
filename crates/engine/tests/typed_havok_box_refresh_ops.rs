//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkpboxboxcollisiondetection {
    const THREE_F32: u32 = 0x0101_7718;
    const HALF_F32: u32 = 0x0101_6248;
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::box_refresh_ops;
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
    const PREPARE_QUERY: u32 = 0x00d4_0940;
    const SIGN_ROWS: u32 = 0x010d_52d0;
    const SMALL_NEGATIVE: u32 = 0x010d_5368;
    const SMALL_POSITIVE: u32 = 0x0107_18c0;
    const THRESHOLD_SCALE: u32 = 0x0109_8bf8;
    const USED_UP: u32 = 0x0104_e148;
    const X87_SQRT: u32 = 0x00ec_6040;
    const CREATE_POINT: u32 = 0x00ee_0000;
    const DROP_POINT: u32 = 0x00ee_0010;
    const FILLER_BITS: u32 = 0xdbb1_a2bc;
    const USED_UP_BITS: u32 = 0xff7f_ffee;
    fn scene(e: &mut Engine) -> u32 {
        let t = state(e);
        store_vec(e, t + 0x50, [0.2, 0.3, 3.0, 0.0]);
        store_vec(e, t + 0x60, [1.0, 1.0, 1.0, 0.0]);
        store_vec(e, t + 0x70, [1.0, 1.0, 1.0, 0.0]);
        store_vec(e, t + 0x90, [10.0; 4]);
        store_vec(e, t + 0xa0, [10.0; 4]);
        e.mem.set_f32(t + 0xb0, 2.0);
        e.mem.set_f32(t + 0xb4, 0.01);
        store_vec(e, t + 0xc0, [0.5, -1.0, 1.5, 0.0]);
        store_vec(e, t + 0xd0, [0.1, 0.2, 0.3, 0.0]);
        t
    }
    fn transform(e: &mut Engine, translation: Vec4) -> u32 {
        let matrix = e.mem.alloc(0x40);
        for axis in 0..3u32 {
            let mut row = [0.0f32; 4];
            row[axis as usize] = 1.0;
            store_vec(e, matrix + 0x10 * axis, row);
        }
        store_vec(e, matrix + 0x30, translation);
        matrix
    }
    fn state(e: &mut Engine) -> u32 {
        let t = e.mem.alloc(0x180);
        for axis in 0..3u32 {
            let mut row = [0.0f32; 4];
            row[axis as usize] = 1.0;
            store_vec(e, t + 0x20 + 0x10 * axis, row);
        }
        t
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;
    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;
    #[test]
    fn calc_manifold() {
        Diff::new(entry!(
            0x00db_2960,
            box_refresh_ops::hkpboxboxcollisiondetection::calc_manifold(Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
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
            let entries: &[[u8; 2]] = if case.word(0) == 0 {
                &[[0, 0], [0, 0x20]]
            } else {
                &[[0, 0], [4, 8], [0x80, 0x71]]
            };
            let t = scene(e);
            let (m14, m18) = (
                transform(e, [10.0, 20.0, 30.0, 0.0]),
                transform(e, [1.0, 2.0, 3.0, 0.0]),
            );
            e.mem.set_u32(t + 0x14, m14);
            e.mem.set_u32(t + 0x18, m18);
            e.mem.set_u32(t, 0x1111);
            e.mem.set_u32(t + 4, 0x2222);
            e.mem.set_u32(t + 8, 0x3333);
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 0xc, CREATE_POINT);
            e.mem.set_u32(vtable + 0x14, DROP_POINT);
            let object = e.mem.alloc(8);
            e.mem.set_u32(object, vtable);
            e.mem.set_u32(t + 0xc, object);
            let cell = e.mem.alloc(0x10 + 0x30 * 16);
            let records = cell + 0x10;
            e.mem.set_u32(cell, records);
            e.mem.set_u32(cell + 4, 0x7777);
            e.mem.set_u32(t + 0x10, cell);
            let manifold = e.mem.alloc(0x40);
            for (index, entry) in entries.iter().enumerate() {
                let at = manifold + 4 * index as u32;
                e.mem.set_u8(at, entry[0]);
                e.mem.set_u8(at + 1, entry[1]);
                e.mem.set_u16(at + 2, 0x500 + index as u16);
            }
            let counted = entries.iter().filter(|entry| entry[0] <= 6).count();
            e.mem.set_u8(manifold + 0x20, counted as u8);
            e.mem.set_u8(manifold + 0x21, entries.len() as u8);
            e.mem.set_u8(manifold + 0x22, 0xaa);
            store_vec(e, manifold + 0x30, [1.0, 0.0, 0.0, 0.0]);
            e.register_double(PREPARE_QUERY, |_, _| Ret::default());
            if case.word(0) == 0 {
                e.mem.set_u8(manifold + 0x23, 1);
                e.mem.set_u32(manifold + 0x24, 0x8080_80f4);
            } else {
                store_vec(e, t + 0xc0, [5.0, -1.0, 1.5, 0.0]);
            }
            args![t, manifold].to_vec()
        })
        .goes_by_address(&[
            0x00d4_0940,
            0x00db_15a0,
            0x004b_4ab0,
            0x00d9_75d0,
            0x00db_0ec0,
        ])
        .run()
        .assert_same();
    }
}
