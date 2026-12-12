//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkpboxboxcollisiondetection {
    const THREE_F32: u32 = 0x0101_7718;
    const HALF_F32: u32 = 0x0101_6248;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{box_axes_ops, HAVOK};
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
    fn overlap(e: &mut Engine) -> (u32, u32) {
        let t = state(e);
        store_vec(e, t + 0x60, [1.0, 2.0, 3.0, 0.0]);
        store_vec(e, t + 0x70, [0.25, 0.5, 0.75, 0.0]);
        store_vec(e, t + 0xc0, [0.5, -1.0, 1.5, 0.0]);
        store_vec(e, t + 0xd0, [0.1, 0.2, 0.3, 0.0]);
        let tolerance = e.mem.alloc(0x10);
        (t, tolerance)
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
    fn edge_info(e: &mut Engine) -> u32 {
        let info = e.mem.alloc(0x40);
        e.mem.set_u32(info + 0x38, 0x00);
        e.mem.set_u32(info + 0x3c, 0x71);
        info
    }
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
    fn helper_scene(e: &mut Engine, created: u32) -> Helper {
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
        let object = e.mem.alloc(8);
        e.mem.set_u32(object, vtable);
        e.mem.set_u32(t + 0xc, object);
        let records = e.mem.alloc(0x200);
        let record = records + 0x80;
        let cell = e.mem.alloc(0x100);
        e.mem.set_u32(cell, record);
        e.mem.set_u32(t + 0x10, cell);
        let calls = Words::default();
        let sink = Rc::clone(&calls);
        e.register_double(CREATE_POINT, move |_, a| {
            sink.borrow_mut().push(a.to_vec());
            Ret {
                eax: created,
                ..Ret::default()
            }
        });
        let manifold = new_manifold(e, &[]);
        Helper { t, manifold }
    }
    const CREATE_POINT: u32 = 0x00ee_0000;
    struct Helper {
        t: u32,
        manifold: u32,
    }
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
    const FEATURES: [(u32, u32); 14] = [
        (0xe0, 0),
        (0xe4, 1),
        (0xe8, 2),
        (0xf0, 4),
        (0xf4, 5),
        (0xf8, 6),
        (0x100, 8),
        (0x104, 9),
        (0x108, 10),
        (0x110, 12),
        (0x114, 13),
        (0x118, 14),
        (0x120, 16),
        (0x124, 17),
    ];
    fn closest_scene(e: &mut Engine) -> (u32, u32, u32, u32) {
        let t = scene(e);
        let codes = e.mem.alloc(4);
        let out = e.mem.alloc(0x40);
        let manifold = new_manifold(e, &[]);
        (t, codes, out, manifold)
    }
    fn separations(e: &mut Engine, t: u32, values: &[(u32, f32)]) {
        for (offset, _) in FEATURES {
            e.mem.set_f32(t + offset, -5.0);
        }
        e.mem.set_f32(t + 0x128, -9.0);
        for (offset, value) in values {
            e.mem.set_f32(t + offset, *value);
        }
    }
    const PREPARE_QUERY: u32 = 0x00d4_0940;
    fn calculate_scene(e: &mut Engine) -> (u32, u32, u32) {
        let t = scene(e);
        store_vec(e, t + 0x50, [0.5, -1.0, 1.5, 0.0]);
        store_vec(e, t + 0xd0, [0.5, -1.0, 1.5, 0.0]);
        let (m14, m18) = (
            transform(e, [10.0, 20.0, 30.0, 0.0]),
            transform(e, [1.0, 2.0, 3.0, 0.0]),
        );
        e.mem.set_u32(t + 0x14, m14);
        e.mem.set_u32(t + 0x18, m18);
        e.register_double(PREPARE_QUERY, |_, _| Ret::default());
        let result = e.mem.alloc(4);
        let out = e.mem.alloc(0x20);
        (t, result, out)
    }
    #[test]
    fn check_intersection() {
        Diff::new(entry!(0x00db_0ec0, box_axes_ops::hkpboxboxcollisiondetection::check_intersection(Ptr, Ptr) -> u32))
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
                let (t, tolerance) = overlap(e);
                args![t, tolerance].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn is_valid_edge_edge() {
        Diff::new(entry!(0x00db_15a0, box_axes_ops::hkpboxboxcollisiondetection::is_valid_edge_edge(Ptr, Ptr, Ptr) -> Ptr))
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
                let t = scene(e);
                let info = edge_info(e);
                let valid = e.mem.alloc(4);
                e.mem.set_u8(valid, 0xaa);
                args![t, valid, info].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn add_additional_edge_helper() {
        Diff::new(entry!(
            0x00db_1990,
            box_axes_ops::hkpboxboxcollisiondetection::add_additional_edge_helper(
                Ptr, Ptr, Ptr, f32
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
            let h = helper_scene(e, 0x123);
            let address = e.mem.alloc(4);
            e.mem.set_u8(address, 0x80);
            e.mem.set_u8(address + 1, 0x71);
            args![h.t, h.manifold, address, 0.5f32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn find_closest_point() {
        Diff::new(entry!(0x00db_1ed0, box_axes_ops::hkpboxboxcollisiondetection::find_closest_point(Ptr, Ptr, Ptr, Ptr) -> u32))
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
                let (t, codes, out, manifold) = closest_scene(e);
                separations(e, t, &[(0xe0, -3.0), (0xe4, -1.0), (0xe8, -2.0)]);
                args![t, manifold, codes, out].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn calculate_closest_point() {
        Diff::new(entry!(0x00db_2750, box_axes_ops::hkpboxboxcollisiondetection::calculate_closest_point(Ptr, Ptr, Ptr) -> Ptr))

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
                let (t, result, out) = calculate_scene(e);
                args![t, result, out].to_vec()
            })
            .goes_by_address(&[0x00db_0920,0x00d4_0940,0x00db_0ec0,0x00db_1ed0]).run()
            .assert_same();
    }
}
