//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkpcharacterproxy {
    const ALLOCATOR_VTABLE: u32 = 0x0200_0000;

    const FREE: u32 = 0x0900_0000;
    const UPDATE: u32 = 0x0900_0d20;
    const GET_MOTION: u32 = 0x0900_0d00;
    const PHANTOM_CAST: u32 = 0x0900_0d10;
    const RESET: u32 = 0x0900_0d30;

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::proxy_motion_ops;
    use engine_typed::havok::proxy_motion_ops::layouts::HkpCharacterProxy;
    const ABS_MASK: u32 = 0x0101_7d10;
    const DOUBLE_FOUR_TENTHS: u32 = 0x0102_90c0;
    const DOUBLE_HALF: u32 = 0x0101_1588;
    const DOUBLE_NEAR_ONE: u32 = 0x0106_d508;
    const DOUBLE_NINE_TENTHS: u32 = 0x0106_b9e8;
    const DOUBLE_TEN: u32 = 0x0102_0758;
    const DOUBLE_TENTH: u32 = 0x0101_ffa0;
    const DOUBLE_ZERO: u32 = 0x0101_2060;
    const EPSILON: u32 = 0x0104_da4c;
    const FAR_DISTANCE: u32 = 0x0104_da48;
    const FLOAT_HALF: u32 = 0x0101_6248;
    const FLOAT_ONE: u32 = 0x0101_2068;
    const FLOAT_PI: u32 = 0x0102_b3c8;
    const FLOAT_THREE: u32 = 0x0101_7718;
    const FLOAT_ZERO: u32 = 0x0101_1d78;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MONITOR_SLOT: u32 = 0x0126_835c;
    const NEAREST_LIMIT: u32 = 0x0105_6528;
    const NEGATIVE_EPSILON: u32 = 0x010c_8440;
    const ONES_VECTOR: u32 = 0x010e_c7f0;
    const ONE_HUNDREDTH: u32 = 0x0101_3ea4;
    const PROXY_VTABLE: u32 = 0x010c_84a4;
    const SAME_POINT_DISTANCE: u32 = 0x0101_e2bc;
    const SIMPLEX_SOLVE: u32 = 0x00d2_4360;
    const SOLVER_TIME_STEP: u32 = 0x010c_42e8;
    const SUPPORT_LIMIT: u32 = 0x010c_851c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const TOLERANCE: u32 = 0x0101_7d00;
    const ROOT_CD_POINT_SIZE: u32 = 0x70;
    fn copy_bytes(e: &mut Engine, dst: u32, src: u32, n: u32) {
        let bytes = e.mem.bytes(src, n);
        e.mem.write(dst, &bytes);
    }
    type Proxy = Ptr<HkpCharacterProxy>;
    fn noop(e: &mut Engine, addrs: &[u32]) {
        for addr in addrs {
            e.register_double(*addr, |_, _| 0u32.into_ret());
        }
    }

    /// Writes a vtable with the given `(byte offset, target)` slots.
    fn vtable(e: &mut Engine, at: u32, slots: &[(u32, u32)]) {
        let count = slots.iter().map(|(o, _)| o / 4 + 1).max().unwrap_or(1);
        let mut words = vec![0u32; count as usize];
        for (offset, target) in slots {
            words[(*offset / 4) as usize] = *target;
        }
        e.put_vtable(at, &words);
    }

    /// An object of `size` bytes whose first word is the vtable `vt`.
    fn object(e: &mut Engine, size: u32, vt: u32) -> u32 {
        let o = e.mem.alloc(size);
        e.mem.set_u32(o, vt);
        o
    }
    fn owner_block(e: &mut Engine, kind: u8) -> (u32, u32) {
        let owner = e.mem.alloc(0x200);
        let collidable = owner + 0x40;
        e.mem.set_u8(collidable + 0x10, 0xc0);
        e.mem.set_u8(collidable + 0x18, kind);
        (owner, collidable)
    }

    /// A contact point: `normal` and `distance` as the plane at +0x10, the collidable at +0x48.
    fn contact(e: &mut Engine, collidable: u32, normal: [f32; 3], distance: f32) -> u32 {
        let c = e.mem.alloc(ROOT_CD_POINT_SIZE);
        store4(e, c + 0x10, [normal[0], normal[1], normal[2], distance]);
        e.mem.set_u32(c + 0x48, collidable);
        c
    }

    /// Puts copies of the `entries` into the proxy's manifold (room for four).
    fn manifold(e: &mut Engine, proxy: Proxy, entries: &[u32]) {
        let me = proxy.addr();
        let data = e.mem.alloc(ROOT_CD_POINT_SIZE * 4);
        for (i, entry) in entries.iter().enumerate() {
            copy_bytes(
                e,
                data + ROOT_CD_POINT_SIZE * i as u32,
                *entry,
                ROOT_CD_POINT_SIZE,
            );
        }
        e.mem.set_u32(me + 0x74, data);
        e.mem.set_u32(me + 0x78, entries.len() as u32);
        e.mem.set_u32(me + 0x7c, 4);
    }

    /// A shape phantom: its motion state (translation at +0x30) and a world with a collision
    /// input block; the proxy uses it.
    fn phantom(e: &mut Engine, proxy: Proxy, vt: u32) -> u32 {
        let phantom = object(e, 0x400, vt);
        let motion_state = e.mem.alloc(0x100);
        let world = e.mem.alloc(0x200);
        let input = e.mem.alloc(0x100);
        e.mem.set_u32(phantom + 0x18, motion_state);
        e.mem.set_u32(phantom + 8, world);
        e.mem.set_u32(world + 0x78, input);
        e.mem.set_u32(proxy.addr() + 0x30, phantom);
        phantom
    }
    fn store4(e: &mut Engine, addr: u32, v: [f32; 4]) {
        for (i, lane) in v.iter().enumerate() {
            e.mem.set_f32(addr.wrapping_add(4 * i as u32), *lane);
        }
    }
    const SHAPE_PHANTOM_SET_POSITION: u32 = 0x00c9_e990;
    const SORT_HITS: u32 = 0x00ca_bad0;
    #[test]
    fn hkp_character_proxy_check_support_with_collector() {
        Diff::new(entry!(0x00ca_e900, proxy_motion_ops::hkpcharacterproxy::hkp_character_proxy_check_support_with_collector(Ptr<HkpCharacterProxy>, Ptr, Ptr, Ptr)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                for (addr, value) in [
                    (FLOAT_ZERO, 0.0f32),
                    (FLOAT_ONE, 1.0),
                    (FLOAT_THREE, 3.0),
                    (FLOAT_HALF, 0.5),
                    (FLOAT_PI, std::f32::consts::PI),
                    (ONE_HUNDREDTH, 0.01),
                    (EPSILON, 1.192_092_9e-7),
                    (NEGATIVE_EPSILON, -1.192_092_9e-7),
                    (TOLERANCE, 0.001),
                    (SUPPORT_LIMIT, -0.08),
                    (SAME_POINT_DISTANCE, 0.1),
                    (SOLVER_TIME_STEP, 1.0 / 60.0),
                    (NEAREST_LIMIT, 1.1),
                ] {
                    e.set_global(addr, value);
                }
                e.mem.set_u32(FAR_DISTANCE, 0x7f7f_ffee);
                for (addr, value) in [
                    (DOUBLE_ZERO, 0.0f64),
                    (DOUBLE_NINE_TENTHS, 0.9f32 as f64),
                    (DOUBLE_FOUR_TENTHS, 0.4f32 as f64),
                    (DOUBLE_HALF, 0.5),
                    (DOUBLE_TENTH, 0.1f32 as f64),
                    (DOUBLE_TEN, 10.0),
                    (DOUBLE_NEAR_ONE, 0.99f32 as f64),
                ] {
                    e.mem.set_f64(addr, value);
                }
                for lane in 0..4 {
                    e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
                    e.mem.set_f32(ONES_VECTOR + 4 * lane, 1.0);
                }
                let stack = e.mem.alloc(0x2_0000);
                let allocator = e.mem.alloc(8);
                vtable(e, ALLOCATOR_VTABLE, &[(0x10, FREE)]);
                e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
                let router = e.mem.alloc(0x40);
                e.mem.set_u32(router, stack);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| router.into_ret());
                let stream = e.mem.alloc(0x400);
                e.mem.set_u32(stream + 4, stream + 0x40);
                e.mem.set_u32(stream + 0xc, stream + 0x40);
                e.mem.set_u32(MONITOR_SLOT, 5);
                e.register_double(TLS_GET_VALUE, move |_, _| stream.into_ret());
                noop(e, &[FREE]);
                let proxy = e.new_object::<HkpCharacterProxy>();
                let solved = [1.0f32, 0.0, 0.0, 0.0];
                let velocity_offset = 0x10u32;
                let flag_offset = 0x84u32;
                let me = proxy.addr();
                let extract = 0x0900_0e00;
                vtable(e, PROXY_VTABLE, &[(0x10, extract)]);
                e.mem.set_u32(me, PROXY_VTABLE);
                e.register_double(extract, |e, a| {
                    store4(e, a[2], [0.0, 1.0, 0.0, 0.0]);
                    store4(e, a[2] + 0x10, [3.0, 0.0, 0.0, 0.0]);
                    0u32.into_ret()
                });
                e.register_double(SIMPLEX_SOLVE, move |e, a| {
                    let flags = e.mem.u32(a[0] + flag_offset);
                    e.mem.set_u8(flags, 1);
                    store4(e, a[1] + velocity_offset, solved);
                    0u32.into_ret()
                });
                store4(e, me + 0x40, [0.0, 1.0, 0.0, 0.0]);
                e.mem.set_f32(me + 0xa4, 0.5);
                let (_, collidable) = owner_block(e, 0);
                let entry = contact(e, collidable, [0.0, 1.0, 0.0], 0.5);
                manifold(e, proxy, &[entry]);
                let direction = e.mem.alloc(16);
                store4(e, direction, [0.0, -1.0, 0.0, 0.0]);
                let info = e.mem.alloc(0x40);
                e.mem.set_u32(info, 9);
                let collector = e.mem.alloc(0x40);

                args![proxy, direction, info, collector].to_vec()
            })
            .goes_by_address(&[0x00c8_5750,0x00ca_dca0,0x00ca_d440,0x00d2_4360]).run()
            .assert_same();
    }

    #[test]
    fn check_proxy_support() {
        Diff::new(entry!(
            0x00ca_efd0,
            proxy_motion_ops::hkpcharacterproxy::check_proxy_support(
                Ptr<HkpCharacterProxy>,
                Ptr,
                Ptr,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            for (addr, value) in [
                (FLOAT_ZERO, 0.0f32),
                (FLOAT_ONE, 1.0),
                (FLOAT_THREE, 3.0),
                (FLOAT_HALF, 0.5),
                (FLOAT_PI, std::f32::consts::PI),
                (ONE_HUNDREDTH, 0.01),
                (EPSILON, 1.192_092_9e-7),
                (NEGATIVE_EPSILON, -1.192_092_9e-7),
                (TOLERANCE, 0.001),
                (SUPPORT_LIMIT, -0.08),
                (SAME_POINT_DISTANCE, 0.1),
                (SOLVER_TIME_STEP, 1.0 / 60.0),
                (NEAREST_LIMIT, 1.1),
            ] {
                e.set_global(addr, value);
            }
            e.mem.set_u32(FAR_DISTANCE, 0x7f7f_ffee);
            for (addr, value) in [
                (DOUBLE_ZERO, 0.0f64),
                (DOUBLE_NINE_TENTHS, 0.9f32 as f64),
                (DOUBLE_FOUR_TENTHS, 0.4f32 as f64),
                (DOUBLE_HALF, 0.5),
                (DOUBLE_TENTH, 0.1f32 as f64),
                (DOUBLE_TEN, 10.0),
                (DOUBLE_NEAR_ONE, 0.99f32 as f64),
            ] {
                e.mem.set_f64(addr, value);
            }
            for lane in 0..4 {
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
                e.mem.set_f32(ONES_VECTOR + 4 * lane, 1.0);
            }
            let stack = e.mem.alloc(0x2_0000);
            let allocator = e.mem.alloc(8);
            vtable(e, ALLOCATOR_VTABLE, &[(0x10, FREE)]);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
            let router = e.mem.alloc(0x40);
            e.mem.set_u32(router, stack);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| router.into_ret());
            let stream = e.mem.alloc(0x400);
            e.mem.set_u32(stream + 4, stream + 0x40);
            e.mem.set_u32(stream + 0xc, stream + 0x40);
            e.mem.set_u32(MONITOR_SLOT, 5);
            e.register_double(TLS_GET_VALUE, move |_, _| stream.into_ret());
            noop(e, &[FREE]);
            let proxy = e.new_object::<HkpCharacterProxy>();
            let solved = [0.0f32, -0.5, 0.0, 0.0];
            let velocity_offset = 0x10u32;
            let flag_offset = 0x74u32;
            let me = proxy.addr();
            let extract = 0x0900_0e00;
            vtable(e, PROXY_VTABLE, &[(0x10, extract)]);
            e.mem.set_u32(me, PROXY_VTABLE);
            e.register_double(extract, |e, a| {
                store4(e, a[2], [0.0, 1.0, 0.0, 0.0]);
                store4(e, a[2] + 0x10, [3.0, 0.0, 0.0, 0.0]);
                0u32.into_ret()
            });
            e.register_double(SIMPLEX_SOLVE, move |e, a| {
                let flags = e.mem.u32(a[0] + flag_offset);
                e.mem.set_u8(flags, 1);
                store4(e, a[1] + velocity_offset, solved);
                0u32.into_ret()
            });
            store4(e, me + 0x40, [0.0, 1.0, 0.0, 0.0]);
            e.mem.set_f32(me + 0xa4, 0.5);
            let (_, collidable) = owner_block(e, 0);
            let entry = contact(e, collidable, [0.0, 1.0, 0.0], 0.5);
            manifold(e, proxy, &[entry]);
            let direction = e.mem.alloc(16);
            store4(e, direction, [0.0, -1.0, 0.0, 0.0]);
            let info = e.mem.alloc(0x40);

            args![proxy, direction, info].to_vec()
        })
        .goes_by_address(&[0x00c8_5750, 0x00ca_dca0, 0x00ca_d440, 0x00d2_4360])
        .run()
        .assert_same();
    }

    #[test]
    fn integrate_with_local_collectors() {
        Diff::new(entry!(
            0x00ca_fad0,
            proxy_motion_ops::hkpcharacterproxy::integrate_with_local_collectors(
                Ptr<HkpCharacterProxy>,
                Ptr,
                Ptr,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            for (addr, value) in [
                (FLOAT_ZERO, 0.0f32),
                (FLOAT_ONE, 1.0),
                (FLOAT_THREE, 3.0),
                (FLOAT_HALF, 0.5),
                (FLOAT_PI, std::f32::consts::PI),
                (ONE_HUNDREDTH, 0.01),
                (EPSILON, 1.192_092_9e-7),
                (NEGATIVE_EPSILON, -1.192_092_9e-7),
                (TOLERANCE, 0.001),
                (SUPPORT_LIMIT, -0.08),
                (SAME_POINT_DISTANCE, 0.1),
                (SOLVER_TIME_STEP, 1.0 / 60.0),
                (NEAREST_LIMIT, 1.1),
            ] {
                e.set_global(addr, value);
            }
            e.mem.set_u32(FAR_DISTANCE, 0x7f7f_ffee);
            for (addr, value) in [
                (DOUBLE_ZERO, 0.0f64),
                (DOUBLE_NINE_TENTHS, 0.9f32 as f64),
                (DOUBLE_FOUR_TENTHS, 0.4f32 as f64),
                (DOUBLE_HALF, 0.5),
                (DOUBLE_TENTH, 0.1f32 as f64),
                (DOUBLE_TEN, 10.0),
                (DOUBLE_NEAR_ONE, 0.99f32 as f64),
            ] {
                e.mem.set_f64(addr, value);
            }
            for lane in 0..4 {
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
                e.mem.set_f32(ONES_VECTOR + 4 * lane, 1.0);
            }
            let stack = e.mem.alloc(0x2_0000);
            let allocator = e.mem.alloc(8);
            vtable(e, ALLOCATOR_VTABLE, &[(0x10, FREE)]);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
            let router = e.mem.alloc(0x40);
            e.mem.set_u32(router, stack);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| router.into_ret());
            let stream = e.mem.alloc(0x400);
            e.mem.set_u32(stream + 4, stream + 0x40);
            e.mem.set_u32(stream + 0xc, stream + 0x40);
            e.mem.set_u32(MONITOR_SLOT, 5);
            e.register_double(TLS_GET_VALUE, move |_, _| stream.into_ret());
            noop(e, &[FREE]);
            let proxy = e.new_object::<HkpCharacterProxy>();
            let iterations = 0i32;
            let me = proxy.addr();
            e.mem.set_f32(me + 0x5c, 0.25);
            e.mem.set_f32(me + 0x58, 0.5);
            e.mem.set_i32(me + 0xac, iterations);
            vtable(e, PROXY_VTABLE, &[(0xc, UPDATE)]);
            e.mem.set_u32(me, PROXY_VTABLE);
            let phantom_vt = 0x0200_0900;
            vtable(e, phantom_vt, &[(0x10, GET_MOTION), (0x38, PHANTOM_CAST)]);
            let phantom = phantom(e, proxy, phantom_vt);
            let motion_state = e.mem.u32(phantom + 0x18);
            store4(e, motion_state + 0x30, [1.0, 2.0, 3.0, 4.0]);
            let motion = e.mem.alloc(0x100);
            e.register_double(GET_MOTION, move |_, _| motion.into_ret());
            let collector_vt = 0x0200_0a00;
            vtable(e, collector_vt, &[(8, RESET)]);
            let _c1 = object(e, 0x40, collector_vt);
            let _c2 = object(e, 0x40, collector_vt);
            noop(
                e,
                &[
                    PHANTOM_CAST,
                    UPDATE,
                    RESET,
                    SORT_HITS,
                    SHAPE_PHANTOM_SET_POSITION,
                ],
            );
            let step = e.mem.alloc(0x10);
            e.mem.set_f32(step + 8, 1.0 / 60.0);
            let velocity = e.mem.alloc(16);

            args![proxy, step, velocity].to_vec()
        })
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_character_proxy_integrate_with_collectors() {
        Diff::new(entry!(
            0x00ca_fbd0,
            proxy_motion_ops::hkpcharacterproxy::hkp_character_proxy_integrate_with_collectors(
                Ptr<HkpCharacterProxy>,
                Ptr,
                Ptr,
                Ptr,
                Ptr,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            for (addr, value) in [
                (FLOAT_ZERO, 0.0f32),
                (FLOAT_ONE, 1.0),
                (FLOAT_THREE, 3.0),
                (FLOAT_HALF, 0.5),
                (FLOAT_PI, std::f32::consts::PI),
                (ONE_HUNDREDTH, 0.01),
                (EPSILON, 1.192_092_9e-7),
                (NEGATIVE_EPSILON, -1.192_092_9e-7),
                (TOLERANCE, 0.001),
                (SUPPORT_LIMIT, -0.08),
                (SAME_POINT_DISTANCE, 0.1),
                (SOLVER_TIME_STEP, 1.0 / 60.0),
                (NEAREST_LIMIT, 1.1),
            ] {
                e.set_global(addr, value);
            }
            e.mem.set_u32(FAR_DISTANCE, 0x7f7f_ffee);
            for (addr, value) in [
                (DOUBLE_ZERO, 0.0f64),
                (DOUBLE_NINE_TENTHS, 0.9f32 as f64),
                (DOUBLE_FOUR_TENTHS, 0.4f32 as f64),
                (DOUBLE_HALF, 0.5),
                (DOUBLE_TENTH, 0.1f32 as f64),
                (DOUBLE_TEN, 10.0),
                (DOUBLE_NEAR_ONE, 0.99f32 as f64),
            ] {
                e.mem.set_f64(addr, value);
            }
            for lane in 0..4 {
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
                e.mem.set_f32(ONES_VECTOR + 4 * lane, 1.0);
            }
            let stack = e.mem.alloc(0x2_0000);
            let allocator = e.mem.alloc(8);
            vtable(e, ALLOCATOR_VTABLE, &[(0x10, FREE)]);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
            let router = e.mem.alloc(0x40);
            e.mem.set_u32(router, stack);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| router.into_ret());
            let stream = e.mem.alloc(0x400);
            e.mem.set_u32(stream + 4, stream + 0x40);
            e.mem.set_u32(stream + 0xc, stream + 0x40);
            e.mem.set_u32(MONITOR_SLOT, 5);
            e.register_double(TLS_GET_VALUE, move |_, _| stream.into_ret());
            noop(e, &[FREE]);
            let proxy = e.new_object::<HkpCharacterProxy>();
            let iterations = 0i32;
            let me = proxy.addr();
            e.mem.set_f32(me + 0x5c, 0.25);
            e.mem.set_f32(me + 0x58, 0.5);
            e.mem.set_i32(me + 0xac, iterations);
            vtable(e, PROXY_VTABLE, &[(0xc, UPDATE)]);
            e.mem.set_u32(me, PROXY_VTABLE);
            let phantom_vt = 0x0200_0900;
            vtable(e, phantom_vt, &[(0x10, GET_MOTION), (0x38, PHANTOM_CAST)]);
            let phantom = phantom(e, proxy, phantom_vt);
            let motion_state = e.mem.u32(phantom + 0x18);
            store4(e, motion_state + 0x30, [1.0, 2.0, 3.0, 4.0]);
            let motion = e.mem.alloc(0x100);
            e.register_double(GET_MOTION, move |_, _| motion.into_ret());
            let collector_vt = 0x0200_0a00;
            vtable(e, collector_vt, &[(8, RESET)]);
            let c1 = object(e, 0x40, collector_vt);
            let c2 = object(e, 0x40, collector_vt);
            noop(
                e,
                &[
                    PHANTOM_CAST,
                    UPDATE,
                    RESET,
                    SORT_HITS,
                    SHAPE_PHANTOM_SET_POSITION,
                ],
            );
            let step = e.mem.alloc(0x10);
            e.mem.set_f32(step + 8, 1.0 / 60.0);
            let velocity = e.mem.alloc(16);

            args![proxy, step, velocity, c1, c2].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn integrate_motion_state() {
        Diff::new(entry!(
            0x00ca_fbf0,
            proxy_motion_ops::hkpcharacterproxy::integrate_motion_state(
                Ptr<HkpCharacterProxy>,
                Ptr,
                Ptr,
                Ptr,
                i32,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            for (addr, value) in [
                (FLOAT_ZERO, 0.0f32),
                (FLOAT_ONE, 1.0),
                (FLOAT_THREE, 3.0),
                (FLOAT_HALF, 0.5),
                (FLOAT_PI, std::f32::consts::PI),
                (ONE_HUNDREDTH, 0.01),
                (EPSILON, 1.192_092_9e-7),
                (NEGATIVE_EPSILON, -1.192_092_9e-7),
                (TOLERANCE, 0.001),
                (SUPPORT_LIMIT, -0.08),
                (SAME_POINT_DISTANCE, 0.1),
                (SOLVER_TIME_STEP, 1.0 / 60.0),
                (NEAREST_LIMIT, 1.1),
            ] {
                e.set_global(addr, value);
            }
            e.mem.set_u32(FAR_DISTANCE, 0x7f7f_ffee);
            for (addr, value) in [
                (DOUBLE_ZERO, 0.0f64),
                (DOUBLE_NINE_TENTHS, 0.9f32 as f64),
                (DOUBLE_FOUR_TENTHS, 0.4f32 as f64),
                (DOUBLE_HALF, 0.5),
                (DOUBLE_TENTH, 0.1f32 as f64),
                (DOUBLE_TEN, 10.0),
                (DOUBLE_NEAR_ONE, 0.99f32 as f64),
            ] {
                e.mem.set_f64(addr, value);
            }
            for lane in 0..4 {
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
                e.mem.set_f32(ONES_VECTOR + 4 * lane, 1.0);
            }
            let stack = e.mem.alloc(0x2_0000);
            let allocator = e.mem.alloc(8);
            vtable(e, ALLOCATOR_VTABLE, &[(0x10, FREE)]);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
            let router = e.mem.alloc(0x40);
            e.mem.set_u32(router, stack);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| router.into_ret());
            let stream = e.mem.alloc(0x400);
            e.mem.set_u32(stream + 4, stream + 0x40);
            e.mem.set_u32(stream + 0xc, stream + 0x40);
            e.mem.set_u32(MONITOR_SLOT, 5);
            e.register_double(TLS_GET_VALUE, move |_, _| stream.into_ret());
            noop(e, &[FREE]);
            let proxy = e.new_object::<HkpCharacterProxy>();
            let iterations = 0i32;
            let me = proxy.addr();
            e.mem.set_f32(me + 0x5c, 0.25);
            e.mem.set_f32(me + 0x58, 0.5);
            e.mem.set_i32(me + 0xac, iterations);
            vtable(e, PROXY_VTABLE, &[(0xc, UPDATE)]);
            e.mem.set_u32(me, PROXY_VTABLE);
            let phantom_vt = 0x0200_0900;
            vtable(e, phantom_vt, &[(0x10, GET_MOTION), (0x38, PHANTOM_CAST)]);
            let phantom = phantom(e, proxy, phantom_vt);
            let motion_state = e.mem.u32(phantom + 0x18);
            store4(e, motion_state + 0x30, [1.0, 2.0, 3.0, 4.0]);
            let motion = e.mem.alloc(0x100);
            e.register_double(GET_MOTION, move |_, _| motion.into_ret());
            let collector_vt = 0x0200_0a00;
            vtable(e, collector_vt, &[(8, RESET)]);
            let _c1 = object(e, 0x40, collector_vt);
            let _c2 = object(e, 0x40, collector_vt);
            noop(
                e,
                &[
                    PHANTOM_CAST,
                    UPDATE,
                    RESET,
                    SORT_HITS,
                    SHAPE_PHANTOM_SET_POSITION,
                ],
            );
            let step = e.mem.alloc(0x10);
            e.mem.set_f32(step + 8, 1.0 / 60.0);
            let velocity = e.mem.alloc(16);
            let out = e.mem.alloc(0x100);
            let cursor = e.mem.alloc(8);
            e.mem.set_u32(cursor, out);

            args![proxy, step, velocity, cursor, 2i32].to_vec()
        })
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_character_proxy_integrate_implementation() {
        Diff::new(entry!(
            0x00ca_de20,
            proxy_motion_ops::hkpcharacterproxy::hkp_character_proxy_integrate_implementation(
                Ptr<HkpCharacterProxy>,
                Ptr,
                Ptr,
                Ptr,
                Ptr,
                Ptr,
                i32,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            for (addr, value) in [
                (FLOAT_ZERO, 0.0f32),
                (FLOAT_ONE, 1.0),
                (FLOAT_THREE, 3.0),
                (FLOAT_HALF, 0.5),
                (FLOAT_PI, std::f32::consts::PI),
                (ONE_HUNDREDTH, 0.01),
                (EPSILON, 1.192_092_9e-7),
                (NEGATIVE_EPSILON, -1.192_092_9e-7),
                (TOLERANCE, 0.001),
                (SUPPORT_LIMIT, -0.08),
                (SAME_POINT_DISTANCE, 0.1),
                (SOLVER_TIME_STEP, 1.0 / 60.0),
                (NEAREST_LIMIT, 1.1),
            ] {
                e.set_global(addr, value);
            }
            e.mem.set_u32(FAR_DISTANCE, 0x7f7f_ffee);
            for (addr, value) in [
                (DOUBLE_ZERO, 0.0f64),
                (DOUBLE_NINE_TENTHS, 0.9f32 as f64),
                (DOUBLE_FOUR_TENTHS, 0.4f32 as f64),
                (DOUBLE_HALF, 0.5),
                (DOUBLE_TENTH, 0.1f32 as f64),
                (DOUBLE_TEN, 10.0),
                (DOUBLE_NEAR_ONE, 0.99f32 as f64),
            ] {
                e.mem.set_f64(addr, value);
            }
            for lane in 0..4 {
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
                e.mem.set_f32(ONES_VECTOR + 4 * lane, 1.0);
            }
            let stack = e.mem.alloc(0x2_0000);
            let allocator = e.mem.alloc(8);
            vtable(e, ALLOCATOR_VTABLE, &[(0x10, FREE)]);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
            let router = e.mem.alloc(0x40);
            e.mem.set_u32(router, stack);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| router.into_ret());
            let stream = e.mem.alloc(0x400);
            e.mem.set_u32(stream + 4, stream + 0x40);
            e.mem.set_u32(stream + 0xc, stream + 0x40);
            e.mem.set_u32(MONITOR_SLOT, 5);
            e.register_double(TLS_GET_VALUE, move |_, _| stream.into_ret());
            noop(e, &[FREE]);
            let proxy = e.new_object::<HkpCharacterProxy>();
            let iterations = 1i32;
            let me = proxy.addr();
            e.mem.set_f32(me + 0x5c, 0.25);
            e.mem.set_f32(me + 0x58, 0.5);
            e.mem.set_i32(me + 0xac, iterations);
            vtable(e, PROXY_VTABLE, &[(0xc, UPDATE)]);
            e.mem.set_u32(me, PROXY_VTABLE);
            let phantom_vt = 0x0200_0900;
            vtable(e, phantom_vt, &[(0x10, GET_MOTION), (0x38, PHANTOM_CAST)]);
            let phantom = phantom(e, proxy, phantom_vt);
            let motion_state = e.mem.u32(phantom + 0x18);
            store4(e, motion_state + 0x30, [1.0, 2.0, 3.0, 4.0]);
            let motion = e.mem.alloc(0x100);
            e.register_double(GET_MOTION, move |_, _| motion.into_ret());
            let collector_vt = 0x0200_0a00;
            vtable(e, collector_vt, &[(8, RESET)]);
            let c1 = object(e, 0x40, collector_vt);
            let c2 = object(e, 0x40, collector_vt);
            noop(
                e,
                &[
                    PHANTOM_CAST,
                    UPDATE,
                    RESET,
                    SORT_HITS,
                    SHAPE_PHANTOM_SET_POSITION,
                ],
            );
            let step = e.mem.alloc(0x10);
            e.mem.set_f32(step + 8, 1.0 / 60.0);
            let velocity = e.mem.alloc(16);
            e.register_double(SIMPLEX_SOLVE, |e, a| {
                store4(e, a[1] + 0x10, [1.0, 2.0, 3.0, 0.0]);
                e.mem.set_f32(a[1] + 0x20, 1.0 / 60.0);
                0u32.into_ret()
            });

            args![proxy, step, velocity, c1, c2, 0u32, 0i32].to_vec()
        })
        .goes_by_address(&[
            0x00ca_c910,
            0x00c8_5750,
            0x00ca_d440,
            0x00d2_4360,
            0x00ca_cf80,
            0x00c9_e990,
        ])
        .run()
        .assert_same();
    }
}
