//! Tests with doubles for other registered members isolate the entry being compared.
//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;

mod hkpcharacterproxy {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::movement_ops;
    use engine_typed::havok::movement_ops::layouts::HkpCharacterProxy;
    use std::cell::RefCell;
    use std::rc::Rc;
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
    const ROOT_CD_POINT_SIZE: u32 = 0x70;
    const SAME_POINT_DISTANCE: u32 = 0x0101_e2bc;
    const SOLVER_TIME_STEP: u32 = 0x010c_42e8;
    const SUPPORT_LIMIT: u32 = 0x010c_851c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const TOLERANCE: u32 = 0x0101_7d00;
    fn store4(e: &mut Engine, addr: u32, v: [f32; 4]) {
        for (i, lane) in v.iter().enumerate() {
            e.mem.set_f32(addr.wrapping_add(4 * i as u32), *lane);
        }
    }
    const ALLOCATOR_VTABLE: u32 = 0x0200_0000;
    const FREE: u32 = 0x0900_0000;
    fn noop(e: &mut Engine, addrs: &[u32]) {
        for addr in addrs {
            e.register_double(*addr, |_, _| 0u32.into_ret());
        }
    }
    fn vtable(e: &mut Engine, at: u32, slots: &[(u32, u32)]) {
        let count = slots.iter().map(|(o, _)| o / 4 + 1).max().unwrap_or(1);
        let mut words = vec![0u32; count as usize];
        for (offset, target) in slots {
            words[(*offset / 4) as usize] = *target;
        }
        e.put_vtable(at, &words);
    }
    type Proxy = Ptr<HkpCharacterProxy>;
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
    fn object(e: &mut Engine, size: u32, vt: u32) -> u32 {
        let o = e.mem.alloc(size);
        e.mem.set_u32(o, vt);
        o
    }
    const SHAPE_PHANTOM_SET_POSITION: u32 = 0x00c9_e990;
    const ACOS: u32 = 0x00ec_a1d0;
    fn f64_arg(words: &[u32]) -> f64 {
        f64::from_bits(words[0] as u64 | (words[1] as u64) << 32)
    }
    const WORLD_LINEAR_CAST: u32 = 0x00c9_2430;
    fn contact(e: &mut Engine, collidable: u32, normal: [f32; 3], distance: f32) -> u32 {
        let c = e.mem.alloc(ROOT_CD_POINT_SIZE);
        store4(e, c + 0x10, [normal[0], normal[1], normal[2], distance]);
        e.mem.set_u32(c + 0x48, collidable);
        c
    }
    fn owner_block(e: &mut Engine, kind: u8) -> (u32, u32) {
        let owner = e.mem.alloc(0x200);
        let collidable = owner + 0x40;
        e.mem.set_u8(collidable + 0x10, 0xc0);
        e.mem.set_u8(collidable + 0x18, kind);
        (owner, collidable)
    }
    fn copy_bytes(e: &mut Engine, dst: u32, src: u32, n: u32) {
        let bytes = e.mem.bytes(src, n);
        e.mem.write(dst, &bytes);
    }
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
    const SURFACE_RECORD_SIZE: u32 = 0x30;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const COS: u32 = 0x00ec_9f70;
    const ENTITY_REMOVE_LISTENER: u32 = 0x00c9_c670;
    const PHANTOM_REMOVE_LISTENER: u32 = 0x00d0_7c10;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const WORLD_OBJECT_ADD_PROPERTY: u32 = 0x00cd_2be0;
    fn array(e: &mut Engine, at: u32, elems: &[u32], capacity: u32) -> u32 {
        let data = e.mem.alloc((capacity & CAPACITY_MASK).max(1) * 4);
        for (i, word) in elems.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *word);
        }
        e.mem.set_u32(at, data);
        e.mem.set_u32(at + 4, elems.len() as u32);
        e.mem.set_u32(at + 8, capacity);
        data
    }
    fn cinfo_block(e: &mut Engine, phantom: u32) -> u32 {
        let cinfo = e.mem.alloc(0x80);
        store4(e, cinfo + 0x10, [1.0, 2.0, 3.0, 4.0]);
        store4(e, cinfo + 0x30, [0.0, 2.0, 0.0, 0.0]);
        for (offset, value) in [
            (0x20u32, 1.5f32),
            (0x24, 2.5),
            (0x28, 3.5),
            (0x40, 4.5),
            (0x44, 5.5),
            (0x4c, 6.5),
            (0x50, 7.5),
            (0x58, 8.5),
            (0x5c, 9.5),
            (0x60, 10.5),
            (0x64, 1.0),
            (0x68, 11.5),
        ] {
            e.mem.set_f32(cinfo + offset, value);
        }
        e.mem.set_u32(cinfo + 0x48, phantom);
        e.mem.set_u32(cinfo + 0x54, 9);
        e.mem.set_u32(cinfo + 0x6c, 12);
        e.mem.set_u8(cinfo + 0x70, 1);
        cinfo
    }
    fn setup_callees(e: &mut Engine) {
        noop(
            e,
            &[
                ADD_REFERENCE,
                REMOVE_REFERENCE,
                ENTITY_REMOVE_LISTENER,
                PHANTOM_REMOVE_LISTENER,
                WORLD_OBJECT_ADD_PROPERTY,
            ],
        );
        e.register_double(COS, |_, a| f64_arg(a).cos().into_ret());
    }
    fn removal_setup(e: &mut Engine, proxy: Proxy, kind: u8, list: u32) -> (u32, u32, u32) {
        let (owner_x, collidable_x) = owner_block(e, kind);
        let (owner_y, collidable_y) = owner_block(e, kind);
        let entry_x = contact(e, collidable_x, [0.0, 1.0, 0.0], 0.5);
        let entry_y = contact(e, collidable_y, [0.0, 1.0, 0.0], 0.5);
        manifold(e, proxy, &[entry_x, entry_y]);
        array(e, proxy.addr() + list, &[owner_x, owner_y], 2);
        (owner_x, owner_y, collidable_y)
    }
    const GET_ALLOCATED_SIZE: u32 = 0x00d0_6f80;
    const NO_STORAGE: u32 = 0x8000_0000;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const WORLD_OBJECT_REMOVE_PROPERTY: u32 = 0x00cd_2a50;
    const PROXY_VTABLE: u32 = 0x010c_84a4;
    fn load4(e: &Engine, addr: u32) -> [f32; 4] {
        [0, 4, 8, 12].map(|o| e.mem.f32(addr.wrapping_add(o)))
    }
    const PHANTOM_CAST: u32 = 0x0900_0d10;
    const RESET: u32 = 0x0900_0d30;
    const UPDATE: u32 = 0x0900_0d20;
    const ENTITY_ADD_LISTENER: u32 = 0x00c9_c5b0;
    const ROOT_CD_POINT_ASSIGN: u32 = 0x0062_12c0;
    const SIMPLEX_SOLVE: u32 = 0x00d2_4360;
    #[test]
    fn reweights_the_hits_against_the_vector() {
        Diff::new(entry!(
            0x00ca_c890,
            movement_ops::hkpcharacterproxy::reweights_the_hits_against_the_vector(
                Ptr<HkpCharacterProxy>,
                Ptr,
                i32,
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

            let hits = e.mem.alloc(2 * ROOT_CD_POINT_SIZE);
            for i in 0..2u32 {
                let hit = hits + ROOT_CD_POINT_SIZE * i;
                store4(e, hit + 0x10, [0.0, 1.0, 0.0, 0.0]);
                e.mem.set_f32(hit + 0x1c, 2.0 + i as f32);
            }
            let vector = e.mem.alloc(16);
            store4(e, vector, [0.0, -3.0, 0.0, 0.0]);
            args![proxy, hits, 2i32, vector].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_character_proxy_get_position() {
        Diff::new(entry!(
            0x00ca_c910,
            movement_ops::hkpcharacterproxy::hkp_character_proxy_get_position(
                Ptr<HkpCharacterProxy>,
            ) -> Ptr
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

            let phantom = phantom(e, proxy, 0);
            let _motion_state = e.mem.u32(phantom + 0x18);
            args![proxy].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_character_proxy_set_position() {
        Diff::new(entry!(
            0x00ca_c920,
            movement_ops::hkpcharacterproxy::hkp_character_proxy_set_position(
                Ptr<HkpCharacterProxy>,
                Ptr,
            )
        ))
        .goes_by_address(&[0x00c9_e990])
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

            let _phantom = phantom(e, proxy, 0);
            e.mem.set_f32(proxy.addr() + 0x5c, 0.25);
            e.mem.set_f32(proxy.addr() + 0x58, 0.5);
            noop(e, &[SHAPE_PHANTOM_SET_POSITION]);
            let position = e.mem.alloc(16);
            args![proxy, position].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_character_proxy_get_linear_velocity() {
        Diff::new(entry!(
            0x00ca_c950,
            movement_ops::hkpcharacterproxy::hkp_character_proxy_get_linear_velocity(
                Ptr<HkpCharacterProxy>,
            )
                -> Ptr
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

            args![proxy].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn fills_the_cinfo_from_the_proxy() {
        Diff::new(entry!(
            0x00ca_c9a0,
            movement_ops::hkpcharacterproxy::fills_the_cinfo_from_the_proxy(
                Ptr<HkpCharacterProxy>,
                Ptr,
            )
        ))
        .goes_by_address(&[0x00ca_c910])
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

            let me = proxy.addr();
            let phantom = phantom(e, proxy, 0);
            let motion_state = e.mem.u32(phantom + 0x18);
            store4(e, motion_state + 0x30, [1.0, 2.0, 3.0, 4.0]);
            store4(e, me + 0x10, [5.0, 6.0, 7.0, 8.0]);
            store4(e, me + 0x40, [0.0, 1.0, 0.0, 0.0]);
            for (offset, value) in [
                (0x34u32, 1.5f32),
                (0x38, 2.5),
                (0x5c, 3.5),
                (0x50, 4.5),
                (0x54, 5.5),
                (0x58, 6.5),
                (0x60, 7.5),
                (0x68, 8.5),
                (0x6c, 9.5),
                (0x70, 10.5),
                (0xa4, 0.5),
                (0xa8, 11.5),
            ] {
                e.mem.set_f32(me + offset, value);
            }
            e.mem.set_u32(me + 0x64, 9);
            e.mem.set_u32(me + 0xac, 12);
            e.mem.set_u8(me + 0xb0, 1);
            e.register_double(ACOS, |_, a| f64_arg(a).acos().into_ret());
            let cinfo = e.mem.alloc(0x80);
            args![proxy, cinfo].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_character_proxy_linear_cast() {
        Diff::new(entry!(
            0x00ca_caa0,
            movement_ops::hkpcharacterproxy::hkp_character_proxy_linear_cast(
                Ptr<HkpCharacterProxy>,
                bool,
                Ptr,
                Ptr,
                Ptr,
            )
        ))
        .goes_by_address(&[0x00c9_2430])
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

            let _me = proxy.addr();
            let phantom_vt = 0x0200_0100;
            let kind_fn = 0x0900_0200;
            let _cast_fn = 0x0900_0300;
            vtable(e, phantom_vt, &[(0x14, kind_fn)]);
            let phantom = phantom(e, proxy, phantom_vt);
            let _world = e.mem.u32(phantom + 8);
            let input = e.mem.alloc(0x20);
            e.mem.set_u32(input + 0x10, 0.5f32.to_bits());
            e.mem.set_u32(input + 0x14, 2.0f32.to_bits());
            let c1 = e.mem.alloc(0x20);
            let c2 = e.mem.alloc(0x20);

            noop(e, &[WORLD_LINEAR_CAST]);
            args![proxy, true, input, c1, c2].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn blends_the_result_toward_the_start() {
        Diff::new(entry!(
            0x00ca_cc50,
            movement_ops::hkpcharacterproxy::blends_the_result_toward_the_start(
                Ptr<HkpCharacterProxy>,
                Ptr,
                Ptr,
                Ptr,
                Ptr,
            ) -> f32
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

            e.mem.set_f32(proxy.addr() + 0x58, 0.25);
            let displacement = e.mem.alloc(0x30);
            store4(e, displacement, [0.0, -2.0, 0.0, 0.0]);
            e.mem.set_f32(displacement + 0x20, 8.0);
            let hit = e.mem.alloc(0x30);
            store4(e, hit + 0x10, [0.0, 1.0, 0.0, 0.0]);
            e.mem.set_f32(hit + 0xc, 0.75);
            let cast = e.mem.alloc(0x20);
            e.mem.set_u32(cast + 0x10, hit);
            let start = e.mem.alloc(16);
            store4(e, start, [4.0; 4]);
            let result = e.mem.alloc(16);
            store4(e, result, [2.0; 4]);
            args![proxy, displacement, cast, start, result].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_character_proxy_extract_surface_constraint_info() {
        Diff::new(entry!(0x00ca_cd60, movement_ops::hkpcharacterproxy::hkp_character_proxy_extract_surface_constraint_info(Ptr<HkpCharacterProxy>, Ptr, Ptr, f32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{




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

        let me = proxy.addr();
        e.mem.set_f32(me + 0x58, 0.25);
        e.mem.set_f32(me + 0x38, 2.5);
        e.mem.set_f32(me + 0x34, 1.5);
        e.mem.set_f32(me + 0x50, 4.5);
        e.mem.set_f32(me + 0x54, 5.5);
        e.mem.set_f32(me + 0xa8, 0.5);

        let (owner, collidable) = owner_block(e, 1);
        e.mem.set_u8(owner + 0xe8, 1);
        store4(e, owner + 0x140, [0.0, 2.0, 0.0, 0.0]);
        e.mem.set_f32(owner + 0x14c, 2.0);
        let hit = contact(e, collidable, [0.0, 1.0, 0.0], 0.5);
        let info = e.mem.alloc(0x40);
args![proxy, hit, info, 0.5f32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn finds_the_closest_manifold_point() {
        Diff::new(entry!(
            0x00ca_cf10,
            movement_ops::hkpcharacterproxy::finds_the_closest_manifold_point(
                Ptr<HkpCharacterProxy>,
                Ptr,
            ) -> i32
        ))
        .goes_by_address(&[0x00ca_fd90])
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

            e.mem.set_f32(proxy.addr() + 0x60, 1.0);
            let (_, collidable) = owner_block(e, 0);
            let hit = contact(e, collidable, [0.0, 1.0, 0.0], 0.5);
            let far = contact(e, collidable, [1.0, 0.0, 0.0], 0.5);
            let near_one = contact(e, collidable, [0.0, 1.0, 0.0], 0.45);
            manifold(e, proxy, &[far, near_one]);
            args![proxy, hit].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_character_proxy_apply_surface_interactions() {
        Diff::new(entry!(
            0x00ca_cf80,
            movement_ops::hkpcharacterproxy::hkp_character_proxy_apply_surface_interactions(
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

            let me = proxy.addr();
            store4(e, me + 0x10, [0.0, 1.0, 0.0, 0.0]);
            e.mem.set_f32(me + 0x70, 3.0);
            let (owner, collidable) = owner_block(e, 1);
            e.mem.set_u8(owner + 0xe8, 1);
            let motion_vt = 0x0200_0300;
            let apply = 0x0900_0500;
            vtable(e, motion_vt, &[(0x50, apply)]);
            e.mem.set_u32(owner + 0xe0, motion_vt);
            let entry = contact(e, collidable, [0.0, 1.0, 0.0], 0.0);
            manifold(e, proxy, &[entry]);
            let step = e.mem.alloc(0x10);
            e.mem.set_f32(step + 8, 0.5);
            e.mem.set_f32(step + 0xc, 0.25);
            let velocity = e.mem.alloc(16);
            store4(e, velocity, [0.0, -4.0, 0.0, 0.0]);

            let buffer = e.mem.alloc(4 * SURFACE_RECORD_SIZE);
            e.mem
                .set_u32(buffer + SURFACE_RECORD_SIZE + 0x20, 0xffff_ffff);
            let cursor = e.mem.alloc(8);
            e.mem.set_u32(cursor, buffer);
            args![proxy, step, velocity, cursor, 4i32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn sets_the_proxy_up_from_the_cinfo() {
        Diff::new(entry!(
            0x00ca_d500,
            movement_ops::hkpcharacterproxy::sets_the_proxy_up_from_the_cinfo(
                Ptr<HkpCharacterProxy>,
                Ptr,
            )
        ))
        .goes_by_address(&[0x00c9_c670, 0x00d0_7c10, 0x00cd_2be0])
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

            let me = proxy.addr();
            setup_callees(e);
            let old = e.mem.alloc(0x10);
            e.mem.set_u32(me + 0x30, old);
            let new_phantom = e.mem.alloc(0x200);
            let cinfo = cinfo_block(e, new_phantom);
            array(e, me + 0x8c, &[0xb1, 0xb2], 2);
            array(e, me + 0x98, &[0xc1], 1);
            e.mem.set_u32(me + 0x78, 5);
            args![proxy, cinfo].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn removes_a_listener_by_moving_the_last_one_in() {
        Diff::new(entry!(
            0x00ca_d6f0,
            movement_ops::hkpcharacterproxy::removes_a_listener_by_moving_the_last_one_in(
                Ptr<HkpCharacterProxy>,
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

            let me = proxy.addr();
            let _data = array(e, me + 0x80, &[0xa1, 0xb2, 0xc3], 4);
            args![proxy, 0xb2u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_character_proxy_entity_removed_callback() {
        Diff::new(entry!(
            0x00ca_d740,
            movement_ops::hkpcharacterproxy::hkp_character_proxy_entity_removed_callback(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c9_c670])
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

            let me = proxy.addr();
            noop(e, &[ENTITY_REMOVE_LISTENER]);
            let (owner_x, _owner_y, _collidable_y) = removal_setup(e, proxy, 1, 0x8c);
            args![me + 8, owner_x].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_character_proxy_phantom_removed_callback() {
        Diff::new(entry!(
            0x00ca_d820,
            movement_ops::hkpcharacterproxy::hkp_character_proxy_phantom_removed_callback(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00d0_7c10])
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

            let me = proxy.addr();
            noop(e, &[PHANTOM_REMOVE_LISTENER]);
            let (owner_x, _owner_y, _collidable_y) = removal_setup(e, proxy, 2, 0x98);
            args![me + 0xc, owner_x].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_character_proxy_calc_content_statistics() {
        Diff::new(entry!(
            0x00ca_d900,
            movement_ops::hkpcharacterproxy::hkp_character_proxy_calc_content_statistics(
                Ptr<HkpCharacterProxy>,
                Ptr,
                u32,
            )
        ))
        .goes_by_address(&[0x00d0_6f80])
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

            let me = proxy.addr();
            let report = 0x0900_0c00;
            let collector_vt = 0x0200_0800;
            vtable(e, collector_vt, &[(0x14, report)]);
            noop(e, &[report]);
            e.register_double(GET_ALLOCATED_SIZE, |_, a| (a[1] + 8).into_ret());
            array(e, me + 0x74, &[0, 0], 4);
            array(e, me + 0x8c, &[0], NO_STORAGE | 1);
            array(e, me + 0x98, &[0, 0, 0], 4);
            array(e, me + 0x80, &[0], 2);
            let collector = object(e, 0x20, collector_vt);
            let _data = |e: &Engine, offset: u32| e.mem.u32(me + offset);
            args![proxy, collector, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_character_proxy_add_character_proxy_listener() {
        Diff::new(entry!(
            0x00ca_da30,
            movement_ops::hkpcharacterproxy::hkp_character_proxy_add_character_proxy_listener(
                Ptr<HkpCharacterProxy>,
                Ptr,
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_0940])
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

            let me = proxy.addr();
            e.mem.set_u32(me + 0x88, NO_STORAGE);
            e.register_double(ARRAY_RESERVE_MORE, |e, a| {
                let data = e.mem.alloc(16);
                e.mem.set_u32(a[1], data);
                e.mem.set_u32(a[1] + 8, 4);
                0u32.into_ret()
            });
            args![proxy, 0x7001u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn constructs_the_proxy() {
        Diff::new(entry!(
            0x00ca_da70,
            movement_ops::hkpcharacterproxy::constructs_the_proxy(
                Ptr<HkpCharacterProxy>,
                Ptr,
            )
                -> Ptr<HkpCharacterProxy>
        ))
        .goes_by_address(&[0x00ca_d500])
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
            let _proxy = e.new_object::<HkpCharacterProxy>();

            setup_callees(e);
            let this = e.mem.alloc(0xc0);
            let phantom = e.mem.alloc(0x200);
            let cinfo = cinfo_block(e, phantom);
            args![this, cinfo].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn destroys_the_proxy() {
        Diff::new(entry!(
            0x00ca_db00,
            movement_ops::hkpcharacterproxy::destroys_the_proxy(Ptr<HkpCharacterProxy>)
        ))
        .goes_by_address(&[0x00c9_c670, 0x00d0_7c10, 0x00cd_2a50, 0x00c8_5750])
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

            let me = proxy.addr();
            noop(
                e,
                &[
                    ENTITY_REMOVE_LISTENER,
                    PHANTOM_REMOVE_LISTENER,
                    WORLD_OBJECT_REMOVE_PROPERTY,
                    REMOVE_REFERENCE,
                ],
            );
            let phantom = e.mem.alloc(0x200);
            e.mem.set_u32(me + 0x30, phantom);
            array(e, me + 0x8c, &[0xb1], 1);
            array(e, me + 0x98, &[0xc1, 0xc2], 2);
            array(e, me + 0x80, &[0xd1], 2);
            manifold(e, proxy, &[]);
            let (_bodies, _phantoms, _listeners, _points) = (
                e.mem.u32(me + 0x8c),
                e.mem.u32(me + 0x98),
                e.mem.u32(me + 0x80),
                e.mem.u32(me + 0x74),
            );
            args![proxy].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn copies_a_plane_that_faces_the_displacement() {
        Diff::new(entry!(0x00ca_dca0, movement_ops::hkpcharacterproxy::copies_a_plane_that_faces_the_displacement(Ptr, u32, f32, Ptr) -> bool)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{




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
        let _proxy = e.new_object::<HkpCharacterProxy>();

        let planes = e.mem.alloc(0x100);
        store4(e, planes, [0.0, 1.0, 0.0, 0.0]);
        store4(e, planes + 0x10, [7.0, 8.0, 9.0, 10.0]);
        e.mem.set_u32(planes + 0x30, 0x1234);
        let array = e.mem.alloc(16);
        e.mem.set_u32(array, planes);
        e.mem.set_u32(array + 4, 1);
        e.mem.set_u32(array + 8, 4);
        let vector = e.mem.alloc(16);
        store4(e, vector, [0.0, 0.5, 0.0, 0.0]);
args![array, 0u32, 0.25f32, vector].to_vec()
}).run().assert_same();
    }

    #[test]
    fn refreshes_the_manifold_around_the_phantom() {
        Diff::new(entry!(
            0x00ca_e7f0,
            movement_ops::hkpcharacterproxy::refreshes_the_manifold_around_the_phantom(
                Ptr<HkpCharacterProxy>,
                Ptr,
            )
        ))
        .goes_by_address(&[0x00c8_5750])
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

            let me = proxy.addr();
            e.mem.set_f32(me + 0x5c, 0.25);
            e.mem.set_f32(me + 0x58, 0.5);
            vtable(e, PROXY_VTABLE, &[(0xc, UPDATE)]);
            e.mem.set_u32(me, PROXY_VTABLE);
            let phantom_vt = 0x0200_0b00;
            vtable(e, phantom_vt, &[(0x40, PHANTOM_CAST)]);
            let phantom = phantom(e, proxy, phantom_vt);
            let input = e.mem.u32(e.mem.u32(phantom + 8) + 0x78);
            e.mem.set_u32(input, 0x11);
            e.mem.set_u32(input + 4, 0x22);
            e.mem.set_f32(input + 8, 5.0);
            e.mem.set_u32(input + 0x14, 0x55);
            store4(e, input + 0x20, [1.0, 2.0, 3.0, 4.0]);
            let collector_vt = 0x0200_0c00;
            vtable(e, collector_vt, &[(8, RESET)]);
            let collector = object(e, 0x40, collector_vt);
            noop(e, &[RESET]);
            let seen = Rc::new(RefCell::new(Vec::new()));
            let log = seen.clone();
            e.register_double(PHANTOM_CAST, move |e, a| {
                log.borrow_mut().push((
                    e.mem.u32(a[2]),
                    e.mem.u32(a[2] + 4),
                    e.mem.f32(a[2] + 8),
                    e.mem.u32(a[2] + 0x14),
                    load4(e, a[2] + 0x20),
                ));
                0u32.into_ret()
            });
            let local = Rc::new(RefCell::new(Vec::new()));
            let log = local.clone();
            e.register_double(UPDATE, move |e, a| {
                log.borrow_mut()
                    .push((a[1], e.mem.u32(a[2] + 0x14), e.mem.u32(a[2] + 0x18), a[3]));
                0u32.into_ret()
            });
            args![proxy, collector].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_character_proxy_update_manifold() {
        Diff::new(entry!(
            0x00ca_f4d0,
            movement_ops::hkpcharacterproxy::hkp_character_proxy_update_manifold(
                Ptr<HkpCharacterProxy>,
                Ptr,
                Ptr,
                bool,
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00ca_cf10, 0x00c9_c5b0])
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

            let me = proxy.addr();
            e.register_double(ROOT_CD_POINT_ASSIGN, |e, a| {
                copy_bytes(e, a[0], a[1], ROOT_CD_POINT_SIZE);
                0u32.into_ret()
            });
            noop(e, &[ENTITY_ADD_LISTENER]);
            let (_owner, collidable) = owner_block(e, 1);
            let hit = contact(e, collidable, [0.0, 1.0, 0.0], 0.25);
            let start = e.mem.alloc(0x40);
            e.mem.set_u32(start + 0x10, hit);
            e.mem.set_u32(start + 0x14, 1);
            let cast = e.mem.alloc(0x40);
            manifold(e, proxy, &[]);
            array(e, me + 0x8c, &[], 4);
            array(e, me + 0x98, &[], 4);
            args![proxy, start, cast, false].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_character_proxy_check_support() {
        Diff::new(entry!(
            0x00ca_fd00,
            movement_ops::hkpcharacterproxy::hkp_character_proxy_check_support(
                Ptr<HkpCharacterProxy>,
                Ptr,
                Ptr,
            )
        ))
        .goes_by_address(&[0x00c8_5750])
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

            e.register_double(SIMPLEX_SOLVE, |e, a| {
                store4(e, a[1] + 0x10, [1.0, 0.0, 0.0, 0.0]);
                0u32.into_ret()
            });
            let direction = e.mem.alloc(16);
            store4(e, direction, [1.0, 0.0, 0.0, 0.0]);
            let info = e.mem.alloc(0x40);
            e.mem.set_u32(info, 9);
            e.mem.set_f32(info + 0x30, 5.0);
            args![proxy, direction, info].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn measures_how_far_apart_two_contacts_are() {
        Diff::new(entry!(
            0x00ca_fd90,
            movement_ops::hkpcharacterproxy::measures_how_far_apart_two_contacts_are(
                Ptr<HkpCharacterProxy>,
                Ptr,
                Ptr,
            )
                -> f32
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

            e.mem.set_f32(proxy.addr() + 0x60, 0.5);
            let (_owner, _owned) = owner_block(e, 1);
            let (_, plain) = owner_block(e, 0);
            let first = contact(e, plain, [0.0, 1.0, 0.0], 0.5);
            let second = contact(e, plain, [1.0, 0.0, 0.0], 0.25);
            args![proxy, first, second].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkaabbtreequeryutils {
    #[derive(Clone, Copy)]
    enum Kind {
        Narrow,
        Float16,
        Wide,
    }
    enum Shape {
        Inner {
            children: [u32; 2],
            next: Option<u32>,
        },
        Leaf {
            data: u32,
            next: Option<u32>,
        },
    }
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::movement_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ACTIVE_RAY_LANES: u32 = 0x0126_8460;
    const BIG_VECTOR: u32 = 0x010c_d670;
    const NODE_AT_FLOAT16: u32 = 0x00d1_bb40;
    const RAY_BITS: u32 = 0x010c_92e0;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const BIG: f32 = 1.0e30;
    const FREE_ARRAY: u32 = 0x00cc_0010;
    const HIT_FUNCTION: u32 = 0x00cc_0204;
    type Log = crate::Observations<(u32, Vec<u32>)>;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Setup<'a> {
        e: &'a mut Engine,
        log: Log,

        answers: Rc<RefCell<Vec<f64>>>,
        alloc: u32,
    }
    fn grow_array(e: &mut Engine, array: u32, capacity: u32, element: u32) {
        let bytes = capacity * element;
        let data = e.mem.alloc(bytes.max(4));
        let old = e.mem.u32(array);
        let size = e.mem.u32(array + 4);
        if old != 0 {
            for at in 0..size * element {
                let byte = e.mem.u8(old + at);
                e.mem.set_u8(data + at, byte);
            }
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 8, capacity);
    }
    fn new_array(e: &mut Engine, capacity: u32, element: u32) -> u32 {
        let header = e.mem.alloc(12);
        let data = e.mem.alloc(capacity * element);
        e.mem.set_u32(header, data);
        e.mem.set_u32(header + 8, capacity);
        header
    }
    fn p(address: u32) -> Ptr {
        Ptr::new(address)
    }
    fn stride(kind: Kind) -> u32 {
        match kind {
            Kind::Narrow => 0x14,
            Kind::Float16 | Kind::Wide => 0x30,
        }
    }
    pub(crate) const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    pub(crate) const CAPACITY_MASK: u32 = 0x3fff_ffff;
    pub(crate) const FLOAT_ONE: u32 = 0x0101_2068;
    pub(crate) const FLOAT_ZERO: u32 = 0x0101_1d78;
    pub(crate) const NODE_AT_NARROW: u32 = 0x00d9_a4d0;
    pub(crate) const NODE_AT_WIDE: u32 = 0x00d9_a4c0;
    pub(crate) const ONES_VECTOR: u32 = 0x010c_7170;
    pub(crate) const ZERO_VECTOR: u32 = 0x0126_7e30;
    const LEAVES: [Leaf; 2] = [([0.0; 3], [2.0; 3], 111), ([10.0; 3], [12.0; 3], 222)];
    fn query_box(e: &mut Engine, min: [f32; 3], max: [f32; 3]) -> u32 {
        let at = e.mem.alloc(0x20);
        for (lane, (low, high)) in min.iter().zip(max.iter()).enumerate() {
            e.mem.set_f32(at + 4 * lane as u32, *low);
            e.mem.set_f32(at + 0x10 + 4 * lane as u32, *high);
        }
        at
    }
    fn three_node_tree(e: &mut Engine, kind: Kind, leaves: [Leaf; 2]) -> u32 {
        let tree = new_tree(e, kind, 3);
        let min: [f32; 3] = std::array::from_fn(|lane| leaves[0].0[lane].min(leaves[1].0[lane]));
        let max: [f32; 3] = std::array::from_fn(|lane| leaves[0].1[lane].max(leaves[1].1[lane]));
        let root = node_of(e, tree, kind, 0);
        let shape = Shape::Inner {
            children: [1, 2],
            next: None,
        };
        write_node(e, kind, root, min, max, shape);
        for (index, leaf) in leaves.iter().enumerate() {
            let node = node_of(e, tree, kind, 1 + index as u32);
            let next = if index == 0 { Some(2) } else { None };
            let shape = Shape::Leaf { data: leaf.2, next };
            write_node(e, kind, node, leaf.0, leaf.1, shape);
        }
        tree
    }
    type Leaf = ([f32; 3], [f32; 3], u32);
    fn new_tree(e: &mut Engine, kind: Kind, nodes: u32) -> u32 {
        let tree = e.mem.alloc(0x80);
        let storage = e.mem.alloc(stride(kind) * nodes);
        e.mem.set_u32(tree + 0x1c, storage);
        e.mem.set_u32(tree + 0x10, storage);
        e.mem.set_u32(tree + 0x14, 0);
        for lane in 0..4u32 {
            e.mem.set_f32(tree + 0x70 + 4 * lane, 1.0 / 32768.0);
        }
        tree
    }
    fn node_of(e: &Engine, tree: u32, kind: Kind, index: u32) -> u32 {
        e.mem.u32(tree + 0x1c) + stride(kind) * index
    }
    fn write_node(
        e: &mut Engine,
        kind: Kind,
        node: u32,
        min: [f32; 3],
        max: [f32; 3],
        shape: Shape,
    ) {
        set_bounds(e, kind, node, min, max);
        let (next, leaf) = match shape {
            Shape::Inner { next, .. } => (next, false),
            Shape::Leaf { next, .. } => (next, true),
        };
        match kind {
            Kind::Narrow => {
                e.mem
                    .set_u16(node + 0x12, next.map_or(0x7fff, |n| n as u16));
                e.mem.set_u16(node + 0x10, if leaf { 0x8000 } else { 0 });
                match shape {
                    Shape::Inner { children, .. } => {
                        e.mem.set_u16(node + 0xc, children[0] as u16);
                        e.mem.set_u16(node + 0xe, children[1] as u16);
                    }
                    Shape::Leaf { data, .. } => e.mem.set_u32(node + 0xc, data),
                }
            }
            Kind::Float16 => {
                e.mem
                    .set_u16(node + 0x26, next.map_or(0x7fff, |n| n as u16));
                e.mem.set_u16(node + 0x24, if leaf { 0x8000 } else { 0 });
                match shape {
                    Shape::Inner { children, .. } => {
                        e.mem.set_u16(node + 0x20, children[0] as u16);
                        e.mem.set_u16(node + 0x22, children[1] as u16);
                    }
                    Shape::Leaf { data, .. } => e.mem.set_u32(node + 0x20, data),
                }
            }
            Kind::Wide => {
                e.mem.set_u32(node + 0x2c, next.unwrap_or(0x7fff_ffff));
                e.mem
                    .set_u32(node + 0x28, if leaf { 0x8000_0000 } else { 0 });
                match shape {
                    Shape::Inner { children, .. } => {
                        e.mem.set_u32(node + 0x20, children[0]);
                        e.mem.set_u32(node + 0x24, children[1]);
                    }
                    Shape::Leaf { data, .. } => e.mem.set_u32(node + 0x20, data),
                }
            }
        }
    }
    fn set_bounds(e: &mut Engine, kind: Kind, node: u32, min: [f32; 3], max: [f32; 3]) {
        for (lane, (low, high)) in min.iter().zip(max.iter()).enumerate() {
            let lane = lane as u32;
            match kind {
                Kind::Narrow => {
                    e.mem.set_u16(node + 2 * lane, *high as u16);
                    e.mem.set_u16(node + 6 + 2 * lane, *low as u16);
                }
                Kind::Float16 | Kind::Wide => {
                    e.mem.set_f32(node + 4 * lane, *low);
                    e.mem.set_f32(node + 0x10 + 4 * lane, *high);
                }
            }
        }
    }
    fn new_collector(e: &mut Engine) -> u32 {
        let vtable = e.mem.alloc(0x10);
        e.mem.set_u32(vtable + 4, HIT_FUNCTION);
        let object = e.mem.alloc(8);
        e.mem.set_u32(object, vtable);
        object
    }
    fn ray_setup(e: &mut Engine) -> Setup<'_> {
        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f32(FLOAT_ZERO, 0.0);
        e.mem.set_f32(FLOAT_ONE, 1.0);
        for lane in 0..4u32 {
            e.mem.set_f32(ZERO_VECTOR + 4 * lane, 0.0);
            e.mem.set_f32(ONES_VECTOR + 4 * lane, 1.0);
            e.mem.set_f32(BIG_VECTOR + 4 * lane, BIG);
            e.mem.set_u32(RAY_BITS + 4 * lane, 1 << lane);
        }
        for set in 0..16u32 {
            for lane in 0..4u32 {
                let word = if (set >> lane) & 1 != 0 {
                    0xffff_ffff
                } else {
                    0
                };
                e.mem.set_u32(ACTIVE_RAY_LANES + 16 * set + 4 * lane, word);
            }
        }
        let log: Log = Rc::default();
        let vtable = e.mem.alloc(0x20);
        let alloc = e.mem.alloc(0x10);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(alloc, vtable);
        e.mem.set_u32(vtable + 0x10, FREE_ARRAY);
        e.mem.set_u32(router + 0x10, alloc);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let free_log = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            free_log.borrow_mut().push((FREE_ARRAY, a.to_vec()));
            Ret::default()
        });
        let reserve_log = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            reserve_log.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
            grow_array(e, a[1], a[2], a[3]);
            Ret::default()
        });
        let more_log = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            more_log.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
            let capacity = ((e.mem.u32(a[1] + 8) & CAPACITY_MASK) * 2).max(4);
            grow_array(e, a[1], capacity, a[2]);
            Ret::default()
        });
        for (address, stride, narrow_index) in [
            (NODE_AT_NARROW, 0x14, true),
            (NODE_AT_FLOAT16, 0x30, true),
            (NODE_AT_WIDE, 0x30, false),
        ] {
            let node_log = Rc::clone(&log);
            e.register_double(address, move |e, a| {
                node_log.borrow_mut().push((address, a.to_vec()));
                let index = if narrow_index {
                    u32::from(a[1] as u16)
                } else {
                    a[1]
                };
                Ret {
                    eax: e.mem.u32(a[0]).wrapping_add(index.wrapping_mul(stride)),
                    ..Ret::default()
                }
            });
        }
        let answers: Rc<RefCell<Vec<f64>>> = Rc::default();
        let hit_log = Rc::clone(&log);
        let hit_answers = Rc::clone(&answers);
        e.register_double(HIT_FUNCTION, move |_, a| {
            let call = hit_log
                .borrow()
                .iter()
                .filter(|(at, _)| *at == HIT_FUNCTION)
                .count();
            hit_log.borrow_mut().push((HIT_FUNCTION, a.to_vec()));
            let list = hit_answers.borrow();
            let answer = list.get(call).or(list.last()).copied().unwrap_or(0.0);
            Ret {
                eax: u32::from(answer == 1.0),
                st0: answer,
                ..Ret::default()
            }
        });
        Setup {
            e,
            log,
            answers,
            alloc,
        }
    }
    fn vector(e: &mut Engine, lanes: [f32; 4]) -> u32 {
        let at = e.mem.alloc(16);
        for (lane, value) in lanes.iter().enumerate() {
            e.mem.set_f32(at + 4 * lane as u32, *value);
        }
        at
    }
    fn ray_vectors(e: &mut Engine, y: f32) -> (u32, u32) {
        (
            vector(e, [-5.0, y, 1.0, 0.0]),
            vector(e, [20.0, y, 1.0, 0.0]),
        )
    }
    fn padded_ray_block(e: &mut Engine, y: f32, extra: [f32; 4]) -> u32 {
        let at = e.mem.alloc(0x30);
        for (lane, value) in [-5.0, y, 1.0, 0.0].iter().enumerate() {
            e.mem.set_f32(at + 4 * lane as u32, *value);
        }
        for (lane, value) in [20.0, y, 1.0, 0.0].iter().enumerate() {
            e.mem.set_f32(at + 0x10 + 4 * lane as u32, *value);
        }
        for (lane, value) in extra.iter().enumerate() {
            e.mem.set_f32(at + 0x20 + 4 * lane as u32, *value);
        }
        at
    }
    fn four_rays(e: &mut Engine, y: [f32; 4], active: u32) -> u32 {
        let at = e.mem.alloc(0x70);
        let lanes = [([-5.0; 4], [0.04; 4]), (y, [BIG; 4]), ([1.0; 4], [BIG; 4])];
        for (axis, (origin, inverse)) in lanes.iter().enumerate() {
            for (lane, (o, inv)) in origin.iter().zip(inverse.iter()).enumerate() {
                let slot = 16 * axis as u32 + 4 * lane as u32;
                e.mem.set_f32(at + slot, *o);
                e.mem.set_f32(at + 0x30 + slot, *inv);
            }
        }
        e.mem.set_u32(at + 0x60, active);
        at
    }
    const RAY_LEAVES: [Leaf; 2] = [
        ([0.0; 3], [2.0; 3], 111),
        ([10.0, 0.0, 0.0], [12.0, 2.0, 2.0], 222),
    ];
    #[test]
    fn cast_ray_narrow() {
        Diff::new(entry!(
            0x00d1_bd00,
            movement_ops::hkaabbtreequeryutils::cast_ray_narrow(Ptr, Ptr, Ptr, Ptr, f32)
        ))
        .allow_nan_payloads()
        .setup(|e, _| {
            let s = ray_setup(e);
            let kind = Kind::Narrow;
            let tree = three_node_tree(s.e, kind, RAY_LEAVES);
            let (origin, target) = ray_vectors(s.e, 1.0);
            let collector = new_collector(s.e);
            s.answers.replace(vec![0.5]);
            args![tree, origin, target, collector, 1.0f32].to_vec()
        })
        .run()
        .assert_same();
    }
    #[test]
    fn cast_four_rays_narrow() {
        Diff::new(entry!(
            0x00d1_bfa0,
            movement_ops::hkaabbtreequeryutils::cast_four_rays_narrow(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .setup(|e, _| {
            let s = ray_setup(e);
            let kind = Kind::Narrow;
            let tree = three_node_tree(s.e, kind, RAY_LEAVES);
            let root = node_of(s.e, tree, kind, 0);
            let rays = four_rays(s.e, [1.0, 1.0, 5.0, 1.0], 15);
            let collectors = s.e.mem.alloc(16);
            for lane in 0..4u32 {
                let obj = new_collector(s.e);
                s.e.mem.set_u32(collectors + 4 * lane, obj);
            }
            let fractions = vector(s.e, [1.0; 4]);
            s.answers.replace(vec![2.0]);
            args![tree, root, 0, rays, collectors, fractions].to_vec()
        })
        .run()
        .assert_same();
    }
    #[test]
    fn cast_padded_ray_narrow() {
        Diff::new(entry!(0x00d1_c2b0, movement_ops::hkaabbtreequeryutils::cast_padded_ray_narrow(Ptr, u32, Ptr, Ptr, f32, Ptr, i32) -> u32)).allow_nan_payloads().setup(|e,_|{let s=ray_setup(e);let kind=Kind::Narrow;let tree=three_node_tree(s.e,kind,RAY_LEAVES);let ray=padded_ray_block(s.e,1.0,[0.0;4]);args![tree,0,ray,0,0.0f32,0,0].to_vec()}).run().assert_same();
    }
    #[test]
    fn cast_four_rays_float16() {
        Diff::new(entry!(
            0x00d1_ca00,
            movement_ops::hkaabbtreequeryutils::cast_four_rays_float16(
                Ptr, Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .setup(|e, _| {
            let s = ray_setup(e);
            let kind = Kind::Float16;
            let tree = three_node_tree(s.e, kind, RAY_LEAVES);
            let root = node_of(s.e, tree, kind, 0);
            let rays = four_rays(s.e, [1.0, 1.0, 5.0, 1.0], 15);
            let collectors = s.e.mem.alloc(16);
            for lane in 0..4u32 {
                let obj = new_collector(s.e);
                s.e.mem.set_u32(collectors + 4 * lane, obj);
            }
            let fractions = vector(s.e, [1.0; 4]);
            s.answers.replace(vec![2.0]);
            args![tree, root, 0, rays, collectors, fractions].to_vec()
        })
        .run()
        .assert_same();
    }
    #[test]
    fn cast_padded_ray_float16() {
        Diff::new(entry!(0x00d1_cc50, movement_ops::hkaabbtreequeryutils::cast_padded_ray_float16(Ptr, u32, Ptr, Ptr, f32, Ptr, i32) -> u32)).allow_nan_payloads().setup(|e,_|{let s=ray_setup(e);let kind=Kind::Float16;let tree=three_node_tree(s.e,kind,RAY_LEAVES);let ray=padded_ray_block(s.e,1.0,[0.0;4]);args![tree,0,ray,0,0.0f32,0,0].to_vec()}).run().assert_same();
    }
    #[test]
    fn query_aabb_float16() {
        Diff::new(entry!(0x00d1_ce50, movement_ops::hkaabbtreequeryutils::query_aabb_float16(Ptr, Ptr, Ptr, Ptr, Ptr, i32) -> u32)).allow_nan_payloads().setup(|e,_|{let s=ray_setup(e);let kind=Kind::Float16;let tree=three_node_tree(s.e,kind,RAY_LEAVES);let query=query_box(s.e,[-1.0;3],[3.0;3]);let buf=s.e.mem.alloc(16);let cursor=s.e.mem.alloc(4);s.e.mem.set_u32(cursor,buf);args![tree,query,0,0,cursor,4].to_vec()}).run().assert_same();
    }
    #[test]
    fn cast_ray_wide() {
        Diff::new(entry!(
            0x00d1_d0b0,
            movement_ops::hkaabbtreequeryutils::cast_ray_wide(Ptr, Ptr, Ptr, Ptr, f32)
        ))
        .allow_nan_payloads()
        .setup(|e, _| {
            let s = ray_setup(e);
            let kind = Kind::Wide;
            let tree = three_node_tree(s.e, kind, RAY_LEAVES);
            let (origin, target) = ray_vectors(s.e, 1.0);
            let collector = new_collector(s.e);
            s.answers.replace(vec![0.5]);
            args![tree, origin, target, collector, 1.0f32].to_vec()
        })
        .run()
        .assert_same();
    }
    #[test]
    fn query_aabb_wide() {
        Diff::new(entry!(0x00d1_d240, movement_ops::hkaabbtreequeryutils::query_aabb_wide(Ptr, Ptr, Ptr, Ptr, Ptr, i32) -> u32)).allow_nan_payloads().setup(|e,_|{let s=ray_setup(e);let kind=Kind::Wide;let tree=three_node_tree(s.e,kind,RAY_LEAVES);let query=query_box(s.e,[-1.0;3],[3.0;3]);let buf=s.e.mem.alloc(16);let cursor=s.e.mem.alloc(4);s.e.mem.set_u32(cursor,buf);args![tree,query,0,0,cursor,4].to_vec()}).run().assert_same();
    }
    #[test]
    fn forward_four_rays_narrow() {
        Diff::new(entry!(
            0x00d1_d490,
            movement_ops::hkaabbtreequeryutils::forward_four_rays_narrow(
                Ptr, Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .setup(|e, _| {
            let s = ray_setup(e);
            let kind = Kind::Narrow;
            let tree = three_node_tree(s.e, kind, RAY_LEAVES);
            let root = node_of(s.e, tree, kind, 0);
            let rays = four_rays(s.e, [1.0, 1.0, 5.0, 1.0], 15);
            let collectors = s.e.mem.alloc(16);
            for lane in 0..4u32 {
                let obj = new_collector(s.e);
                s.e.mem.set_u32(collectors + 4 * lane, obj);
            }
            let fractions = vector(s.e, [1.0; 4]);
            s.answers.replace(vec![2.0]);
            args![tree, root, 0, rays, collectors, fractions].to_vec()
        })
        .goes_by_address(&[0x00d1_bfa0])
        .run()
        .assert_same();
    }
    #[test]
    fn forward_four_rays_float16() {
        Diff::new(entry!(
            0x00d1_d530,
            movement_ops::hkaabbtreequeryutils::forward_four_rays_float16(
                Ptr, Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .setup(|e, _| {
            let s = ray_setup(e);
            let kind = Kind::Float16;
            let tree = three_node_tree(s.e, kind, RAY_LEAVES);
            let root = node_of(s.e, tree, kind, 0);
            let rays = four_rays(s.e, [1.0, 1.0, 5.0, 1.0], 15);
            let collectors = s.e.mem.alloc(16);
            for lane in 0..4u32 {
                let obj = new_collector(s.e);
                s.e.mem.set_u32(collectors + 4 * lane, obj);
            }
            let fractions = vector(s.e, [1.0; 4]);
            s.answers.replace(vec![2.0]);
            args![tree, root, 0, rays, collectors, fractions].to_vec()
        })
        .goes_by_address(&[0x00d1_ca00])
        .run()
        .assert_same();
    }
    #[test]
    fn hk_aabb_tree_query_utils_pair_collector_add_hit() {
        Diff::new(entry!(0x00d1_bcb0, movement_ops::hkaabbtreequeryutils::hk_aabb_tree_query_utils_pair_collector_add_hit(Ptr, u32, u32) -> bool)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f32(FLOAT_ZERO, 0.0);
        e.mem.set_f32(FLOAT_ONE, 1.0);
        for lane in 0..4u32 {
            e.mem.set_f32(ZERO_VECTOR + 4 * lane, 0.0);
            e.mem.set_f32(ONES_VECTOR + 4 * lane, 1.0);
            e.mem.set_f32(BIG_VECTOR + 4 * lane, BIG);
            e.mem.set_u32(RAY_BITS + 4 * lane, 1 << lane);
        }
        for set in 0..16u32 {
            for lane in 0..4u32 {
                let word = if (set >> lane) & 1 != 0 {
                    0xffff_ffff
                } else {
                    0
                };
                e.mem.set_u32(ACTIVE_RAY_LANES + 16 * set + 4 * lane, word);
            }
        }
        let log: Log = Rc::default();
        let vtable = e.mem.alloc(0x20);
        let alloc = e.mem.alloc(0x10);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(alloc, vtable);
        e.mem.set_u32(vtable + 0x10, FREE_ARRAY);
        e.mem.set_u32(router + 0x10, alloc);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let free_log = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            free_log.borrow_mut().push((FREE_ARRAY, a.to_vec()));
            Ret::default()
        });
        let reserve_log = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            reserve_log.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
            grow_array(e, a[1], a[2], a[3]);
            Ret::default()
        });
        let more_log = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            more_log.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
            let capacity = ((e.mem.u32(a[1] + 8) & CAPACITY_MASK) * 2).max(4);
            grow_array(e, a[1], capacity, a[2]);
            Ret::default()
        });
        for (address, stride, narrow_index) in [
            (NODE_AT_NARROW, 0x14, true),
            (NODE_AT_FLOAT16, 0x30, true),
            (NODE_AT_WIDE, 0x30, false),
        ] {
            let node_log = Rc::clone(&log);
            e.register_double(address, move |e, a| {
                node_log.borrow_mut().push((address, a.to_vec()));
                let index = if narrow_index {
                    u32::from(a[1] as u16)
                } else {
                    a[1]
                };
                Ret {
                    eax: e.mem.u32(a[0]).wrapping_add(index.wrapping_mul(stride)),
                    ..Ret::default()
                }
            });
        }
        let answers: Rc<RefCell<Vec<f64>>> = Rc::default();
        let hit_log = Rc::clone(&log);
        let hit_answers = Rc::clone(&answers);
        e.register_double(HIT_FUNCTION, move |_, a| {
            let call = hit_log
                .borrow()
                .iter()
                .filter(|(at, _)| *at == HIT_FUNCTION)
                .count();
            hit_log.borrow_mut().push((HIT_FUNCTION, a.to_vec()));
            let list = hit_answers.borrow();
            let answer = list.get(call).or(list.last()).copied().unwrap_or(0.0);
            Ret {
                eax: u32::from(answer == 1.0),
                st0: answer,
                ..Ret::default()
            }
        });
        let s = Setup { e, log,
            answers,
            alloc,
        };
        let array = new_array(s.e, 4, 8);
        let this = s.e.mem.alloc(8);
        s.e.mem.set_u32(this + 4, array);
args![p(this), 0x11, 0x22].to_vec()
}).run().assert_same();
    }

    #[test]
    fn query_aabb_narrow_applies_scale_and_offset() {
        Diff::new(entry!(0x00d1_c560, movement_ops::hkaabbtreequeryutils::query_aabb_narrow_applies_scale_and_offset(Ptr, Ptr, Ptr, Ptr, Ptr, i32) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f32(FLOAT_ZERO, 0.0);
        e.mem.set_f32(FLOAT_ONE, 1.0);
        for lane in 0..4u32 {
            e.mem.set_f32(ZERO_VECTOR + 4 * lane, 0.0);
            e.mem.set_f32(ONES_VECTOR + 4 * lane, 1.0);
            e.mem.set_f32(BIG_VECTOR + 4 * lane, BIG);
            e.mem.set_u32(RAY_BITS + 4 * lane, 1 << lane);
        }
        for set in 0..16u32 {
            for lane in 0..4u32 {
                let word = if (set >> lane) & 1 != 0 {
                    0xffff_ffff
                } else {
                    0
                };
                e.mem.set_u32(ACTIVE_RAY_LANES + 16 * set + 4 * lane, word);
            }
        }
        let log: Log = Rc::default();
        let vtable = e.mem.alloc(0x20);
        let alloc = e.mem.alloc(0x10);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(alloc, vtable);
        e.mem.set_u32(vtable + 0x10, FREE_ARRAY);
        e.mem.set_u32(router + 0x10, alloc);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let free_log = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            free_log.borrow_mut().push((FREE_ARRAY, a.to_vec()));
            Ret::default()
        });
        let reserve_log = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            reserve_log.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
            grow_array(e, a[1], a[2], a[3]);
            Ret::default()
        });
        let more_log = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            more_log.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
            let capacity = ((e.mem.u32(a[1] + 8) & CAPACITY_MASK) * 2).max(4);
            grow_array(e, a[1], capacity, a[2]);
            Ret::default()
        });
        for (address, stride, narrow_index) in [
            (NODE_AT_NARROW, 0x14, true),
            (NODE_AT_FLOAT16, 0x30, true),
            (NODE_AT_WIDE, 0x30, false),
        ] {
            let node_log = Rc::clone(&log);
            e.register_double(address, move |e, a| {
                node_log.borrow_mut().push((address, a.to_vec()));
                let index = if narrow_index {
                    u32::from(a[1] as u16)
                } else {
                    a[1]
                };
                Ret {
                    eax: e.mem.u32(a[0]).wrapping_add(index.wrapping_mul(stride)),
                    ..Ret::default()
                }
            });
        }
        let answers: Rc<RefCell<Vec<f64>>> = Rc::default();
        let hit_log = Rc::clone(&log);
        let hit_answers = Rc::clone(&answers);
        e.register_double(HIT_FUNCTION, move |_, a| {
            let call = hit_log
                .borrow()
                .iter()
                .filter(|(at, _)| *at == HIT_FUNCTION)
                .count();
            hit_log.borrow_mut().push((HIT_FUNCTION, a.to_vec()));
            let list = hit_answers.borrow();
            let answer = list.get(call).or(list.last()).copied().unwrap_or(0.0);
            Ret {
                eax: u32::from(answer == 1.0),
                st0: answer,
                ..Ret::default()
            }
        });
        let s = Setup { e, log,
            answers,
            alloc,
        };
        let tree = three_node_tree(s.e, Kind::Narrow, LEAVES);
        s.e.mem.set_f32(tree + 0x40, 100.0);

        let query = query_box(s.e, [-99.0, 1.0, 1.0], [-98.5, 3.0, 3.0]);
        let buffer = s.e.mem.alloc(16);
        let cursor = s.e.mem.alloc(4);
        s.e.mem.set_u32(cursor, buffer);
args![p(tree), p(query), p(0), p(0), p(cursor), 9].to_vec()
}).run().assert_same();
    }

    #[test]
    fn query_aabb_into_array_wrapper() {
        Diff::new(entry!(0x00d1_d4a0, movement_ops::hkaabbtreequeryutils::query_aabb_into_array_wrapper(Ptr, Ptr, Ptr) -> u32)).goes_by_address(&[0x00d1_c560]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f32(FLOAT_ZERO, 0.0);
        e.mem.set_f32(FLOAT_ONE, 1.0);
        for lane in 0..4u32 {
            e.mem.set_f32(ZERO_VECTOR + 4 * lane, 0.0);
            e.mem.set_f32(ONES_VECTOR + 4 * lane, 1.0);
            e.mem.set_f32(BIG_VECTOR + 4 * lane, BIG);
            e.mem.set_u32(RAY_BITS + 4 * lane, 1 << lane);
        }
        for set in 0..16u32 {
            for lane in 0..4u32 {
                let word = if (set >> lane) & 1 != 0 {
                    0xffff_ffff
                } else {
                    0
                };
                e.mem.set_u32(ACTIVE_RAY_LANES + 16 * set + 4 * lane, word);
            }
        }
        let log: Log = Rc::default();
        let vtable = e.mem.alloc(0x20);
        let alloc = e.mem.alloc(0x10);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(alloc, vtable);
        e.mem.set_u32(vtable + 0x10, FREE_ARRAY);
        e.mem.set_u32(router + 0x10, alloc);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let free_log = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            free_log.borrow_mut().push((FREE_ARRAY, a.to_vec()));
            Ret::default()
        });
        let reserve_log = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            reserve_log.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
            grow_array(e, a[1], a[2], a[3]);
            Ret::default()
        });
        let more_log = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            more_log.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
            let capacity = ((e.mem.u32(a[1] + 8) & CAPACITY_MASK) * 2).max(4);
            grow_array(e, a[1], capacity, a[2]);
            Ret::default()
        });
        for (address, stride, narrow_index) in [
            (NODE_AT_NARROW, 0x14, true),
            (NODE_AT_FLOAT16, 0x30, true),
            (NODE_AT_WIDE, 0x30, false),
        ] {
            let node_log = Rc::clone(&log);
            e.register_double(address, move |e, a| {
                node_log.borrow_mut().push((address, a.to_vec()));
                let index = if narrow_index {
                    u32::from(a[1] as u16)
                } else {
                    a[1]
                };
                Ret {
                    eax: e.mem.u32(a[0]).wrapping_add(index.wrapping_mul(stride)),
                    ..Ret::default()
                }
            });
        }
        let answers: Rc<RefCell<Vec<f64>>> = Rc::default();
        let hit_log = Rc::clone(&log);
        let hit_answers = Rc::clone(&answers);
        e.register_double(HIT_FUNCTION, move |_, a| {
            let call = hit_log
                .borrow()
                .iter()
                .filter(|(at, _)| *at == HIT_FUNCTION)
                .count();
            hit_log.borrow_mut().push((HIT_FUNCTION, a.to_vec()));
            let list = hit_answers.borrow();
            let answer = list.get(call).or(list.last()).copied().unwrap_or(0.0);
            Ret {
                eax: u32::from(answer == 1.0),
                st0: answer,
                ..Ret::default()
            }
        });
        let s = Setup { e, log,
            answers,
            alloc,
        };
        let tree = three_node_tree(s.e, Kind::Narrow, LEAVES);
        let both = query_box(s.e, [1.0; 3], [11.0; 3]);
        let array = new_array(s.e, 4, 4);
args![p(tree), p(both), p(array)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn query_aabb_into_buffer_wrapper() {
        Diff::new(entry!(0x00d1_d4d0, movement_ops::hkaabbtreequeryutils::query_aabb_into_buffer_wrapper(Ptr, Ptr, Ptr, i32) -> u32)).goes_by_address(&[0x00d1_c560]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f32(FLOAT_ZERO, 0.0);
        e.mem.set_f32(FLOAT_ONE, 1.0);
        for lane in 0..4u32 {
            e.mem.set_f32(ZERO_VECTOR + 4 * lane, 0.0);
            e.mem.set_f32(ONES_VECTOR + 4 * lane, 1.0);
            e.mem.set_f32(BIG_VECTOR + 4 * lane, BIG);
            e.mem.set_u32(RAY_BITS + 4 * lane, 1 << lane);
        }
        for set in 0..16u32 {
            for lane in 0..4u32 {
                let word = if (set >> lane) & 1 != 0 {
                    0xffff_ffff
                } else {
                    0
                };
                e.mem.set_u32(ACTIVE_RAY_LANES + 16 * set + 4 * lane, word);
            }
        }
        let log: Log = Rc::default();
        let vtable = e.mem.alloc(0x20);
        let alloc = e.mem.alloc(0x10);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(alloc, vtable);
        e.mem.set_u32(vtable + 0x10, FREE_ARRAY);
        e.mem.set_u32(router + 0x10, alloc);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let free_log = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            free_log.borrow_mut().push((FREE_ARRAY, a.to_vec()));
            Ret::default()
        });
        let reserve_log = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            reserve_log.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
            grow_array(e, a[1], a[2], a[3]);
            Ret::default()
        });
        let more_log = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            more_log.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
            let capacity = ((e.mem.u32(a[1] + 8) & CAPACITY_MASK) * 2).max(4);
            grow_array(e, a[1], capacity, a[2]);
            Ret::default()
        });
        for (address, stride, narrow_index) in [
            (NODE_AT_NARROW, 0x14, true),
            (NODE_AT_FLOAT16, 0x30, true),
            (NODE_AT_WIDE, 0x30, false),
        ] {
            let node_log = Rc::clone(&log);
            e.register_double(address, move |e, a| {
                node_log.borrow_mut().push((address, a.to_vec()));
                let index = if narrow_index {
                    u32::from(a[1] as u16)
                } else {
                    a[1]
                };
                Ret {
                    eax: e.mem.u32(a[0]).wrapping_add(index.wrapping_mul(stride)),
                    ..Ret::default()
                }
            });
        }
        let answers: Rc<RefCell<Vec<f64>>> = Rc::default();
        let hit_log = Rc::clone(&log);
        let hit_answers = Rc::clone(&answers);
        e.register_double(HIT_FUNCTION, move |_, a| {
            let call = hit_log
                .borrow()
                .iter()
                .filter(|(at, _)| *at == HIT_FUNCTION)
                .count();
            hit_log.borrow_mut().push((HIT_FUNCTION, a.to_vec()));
            let list = hit_answers.borrow();
            let answer = list.get(call).or(list.last()).copied().unwrap_or(0.0);
            Ret {
                eax: u32::from(answer == 1.0),
                st0: answer,
                ..Ret::default()
            }
        });
        let s = Setup { e, log,
            answers,
            alloc,
        };
        let tree = three_node_tree(s.e, Kind::Narrow, LEAVES);
        let both = query_box(s.e, [1.0; 3], [11.0; 3]);
        let buffer = s.e.mem.alloc(16);
        let cursor = s.e.mem.alloc(4);
        s.e.mem.set_u32(cursor, buffer);
args![p(tree), p(both), p(cursor), 5].to_vec()
}).run().assert_same();
    }

    #[test]
    fn query_aabb_with_collector_wrapper() {
        Diff::new(entry!(0x00d1_d500, movement_ops::hkaabbtreequeryutils::query_aabb_with_collector_wrapper(Ptr, Ptr, Ptr) -> u32)).goes_by_address(&[0x00d1_c560]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f32(FLOAT_ZERO, 0.0);
        e.mem.set_f32(FLOAT_ONE, 1.0);
        for lane in 0..4u32 {
            e.mem.set_f32(ZERO_VECTOR + 4 * lane, 0.0);
            e.mem.set_f32(ONES_VECTOR + 4 * lane, 1.0);
            e.mem.set_f32(BIG_VECTOR + 4 * lane, BIG);
            e.mem.set_u32(RAY_BITS + 4 * lane, 1 << lane);
        }
        for set in 0..16u32 {
            for lane in 0..4u32 {
                let word = if (set >> lane) & 1 != 0 {
                    0xffff_ffff
                } else {
                    0
                };
                e.mem.set_u32(ACTIVE_RAY_LANES + 16 * set + 4 * lane, word);
            }
        }
        let log: Log = Rc::default();
        let vtable = e.mem.alloc(0x20);
        let alloc = e.mem.alloc(0x10);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(alloc, vtable);
        e.mem.set_u32(vtable + 0x10, FREE_ARRAY);
        e.mem.set_u32(router + 0x10, alloc);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let free_log = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            free_log.borrow_mut().push((FREE_ARRAY, a.to_vec()));
            Ret::default()
        });
        let reserve_log = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            reserve_log.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
            grow_array(e, a[1], a[2], a[3]);
            Ret::default()
        });
        let more_log = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            more_log.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
            let capacity = ((e.mem.u32(a[1] + 8) & CAPACITY_MASK) * 2).max(4);
            grow_array(e, a[1], capacity, a[2]);
            Ret::default()
        });
        for (address, stride, narrow_index) in [
            (NODE_AT_NARROW, 0x14, true),
            (NODE_AT_FLOAT16, 0x30, true),
            (NODE_AT_WIDE, 0x30, false),
        ] {
            let node_log = Rc::clone(&log);
            e.register_double(address, move |e, a| {
                node_log.borrow_mut().push((address, a.to_vec()));
                let index = if narrow_index {
                    u32::from(a[1] as u16)
                } else {
                    a[1]
                };
                Ret {
                    eax: e.mem.u32(a[0]).wrapping_add(index.wrapping_mul(stride)),
                    ..Ret::default()
                }
            });
        }
        let answers: Rc<RefCell<Vec<f64>>> = Rc::default();
        let hit_log = Rc::clone(&log);
        let hit_answers = Rc::clone(&answers);
        e.register_double(HIT_FUNCTION, move |_, a| {
            let call = hit_log
                .borrow()
                .iter()
                .filter(|(at, _)| *at == HIT_FUNCTION)
                .count();
            hit_log.borrow_mut().push((HIT_FUNCTION, a.to_vec()));
            let list = hit_answers.borrow();
            let answer = list.get(call).or(list.last()).copied().unwrap_or(0.0);
            Ret {
                eax: u32::from(answer == 1.0),
                st0: answer,
                ..Ret::default()
            }
        });
        let s = Setup { e, log,
            answers,
            alloc,
        };
        let tree = three_node_tree(s.e, Kind::Narrow, LEAVES);
        let both = query_box(s.e, [1.0; 3], [11.0; 3]);
        let collector = new_collector(s.e);
        s.answers.replace(vec![1.0]);
args![p(tree), p(both), p(collector)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn query_aabb_float16_into_buffer_wrapper() {
        Diff::new(entry!(0x00d1_d540, movement_ops::hkaabbtreequeryutils::query_aabb_float16_into_buffer_wrapper(Ptr, Ptr, Ptr, i32) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f32(FLOAT_ZERO, 0.0);
        e.mem.set_f32(FLOAT_ONE, 1.0);
        for lane in 0..4u32 {
            e.mem.set_f32(ZERO_VECTOR + 4 * lane, 0.0);
            e.mem.set_f32(ONES_VECTOR + 4 * lane, 1.0);
            e.mem.set_f32(BIG_VECTOR + 4 * lane, BIG);
            e.mem.set_u32(RAY_BITS + 4 * lane, 1 << lane);
        }
        for set in 0..16u32 {
            for lane in 0..4u32 {
                let word = if (set >> lane) & 1 != 0 {
                    0xffff_ffff
                } else {
                    0
                };
                e.mem.set_u32(ACTIVE_RAY_LANES + 16 * set + 4 * lane, word);
            }
        }
        let log: Log = Rc::default();
        let vtable = e.mem.alloc(0x20);
        let alloc = e.mem.alloc(0x10);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(alloc, vtable);
        e.mem.set_u32(vtable + 0x10, FREE_ARRAY);
        e.mem.set_u32(router + 0x10, alloc);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let free_log = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            free_log.borrow_mut().push((FREE_ARRAY, a.to_vec()));
            Ret::default()
        });
        let reserve_log = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            reserve_log.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
            grow_array(e, a[1], a[2], a[3]);
            Ret::default()
        });
        let more_log = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            more_log.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
            let capacity = ((e.mem.u32(a[1] + 8) & CAPACITY_MASK) * 2).max(4);
            grow_array(e, a[1], capacity, a[2]);
            Ret::default()
        });
        for (address, stride, narrow_index) in [
            (NODE_AT_NARROW, 0x14, true),
            (NODE_AT_FLOAT16, 0x30, true),
            (NODE_AT_WIDE, 0x30, false),
        ] {
            let node_log = Rc::clone(&log);
            e.register_double(address, move |e, a| {
                node_log.borrow_mut().push((address, a.to_vec()));
                let index = if narrow_index {
                    u32::from(a[1] as u16)
                } else {
                    a[1]
                };
                Ret {
                    eax: e.mem.u32(a[0]).wrapping_add(index.wrapping_mul(stride)),
                    ..Ret::default()
                }
            });
        }
        let answers: Rc<RefCell<Vec<f64>>> = Rc::default();
        let hit_log = Rc::clone(&log);
        let hit_answers = Rc::clone(&answers);
        e.register_double(HIT_FUNCTION, move |_, a| {
            let call = hit_log
                .borrow()
                .iter()
                .filter(|(at, _)| *at == HIT_FUNCTION)
                .count();
            hit_log.borrow_mut().push((HIT_FUNCTION, a.to_vec()));
            let list = hit_answers.borrow();
            let answer = list.get(call).or(list.last()).copied().unwrap_or(0.0);
            Ret {
                eax: u32::from(answer == 1.0),
                st0: answer,
                ..Ret::default()
            }
        });
        let s = Setup { e, log,
            answers,
            alloc,
        };
        let tree = three_node_tree(s.e, Kind::Float16, LEAVES);
        let both = query_box(s.e, [1.0; 3], [11.0; 3]);
        let buffer = s.e.mem.alloc(16);
        let cursor = s.e.mem.alloc(4);
        s.e.mem.set_u32(cursor, buffer);
args![p(tree), p(both), p(cursor), 5].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_aabb_tree_query_utils_query_aabb_uint() {
        Diff::new(entry!(0x00d1_d570, movement_ops::hkaabbtreequeryutils::hk_aabb_tree_query_utils_query_aabb_uint(Ptr, Ptr, Ptr) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f32(FLOAT_ZERO, 0.0);
        e.mem.set_f32(FLOAT_ONE, 1.0);
        for lane in 0..4u32 {
            e.mem.set_f32(ZERO_VECTOR + 4 * lane, 0.0);
            e.mem.set_f32(ONES_VECTOR + 4 * lane, 1.0);
            e.mem.set_f32(BIG_VECTOR + 4 * lane, BIG);
            e.mem.set_u32(RAY_BITS + 4 * lane, 1 << lane);
        }
        for set in 0..16u32 {
            for lane in 0..4u32 {
                let word = if (set >> lane) & 1 != 0 {
                    0xffff_ffff
                } else {
                    0
                };
                e.mem.set_u32(ACTIVE_RAY_LANES + 16 * set + 4 * lane, word);
            }
        }
        let log: Log = Rc::default();
        let vtable = e.mem.alloc(0x20);
        let alloc = e.mem.alloc(0x10);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(alloc, vtable);
        e.mem.set_u32(vtable + 0x10, FREE_ARRAY);
        e.mem.set_u32(router + 0x10, alloc);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let free_log = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            free_log.borrow_mut().push((FREE_ARRAY, a.to_vec()));
            Ret::default()
        });
        let reserve_log = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            reserve_log.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
            grow_array(e, a[1], a[2], a[3]);
            Ret::default()
        });
        let more_log = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            more_log.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
            let capacity = ((e.mem.u32(a[1] + 8) & CAPACITY_MASK) * 2).max(4);
            grow_array(e, a[1], capacity, a[2]);
            Ret::default()
        });
        for (address, stride, narrow_index) in [
            (NODE_AT_NARROW, 0x14, true),
            (NODE_AT_FLOAT16, 0x30, true),
            (NODE_AT_WIDE, 0x30, false),
        ] {
            let node_log = Rc::clone(&log);
            e.register_double(address, move |e, a| {
                node_log.borrow_mut().push((address, a.to_vec()));
                let index = if narrow_index {
                    u32::from(a[1] as u16)
                } else {
                    a[1]
                };
                Ret {
                    eax: e.mem.u32(a[0]).wrapping_add(index.wrapping_mul(stride)),
                    ..Ret::default()
                }
            });
        }
        let answers: Rc<RefCell<Vec<f64>>> = Rc::default();
        let hit_log = Rc::clone(&log);
        let hit_answers = Rc::clone(&answers);
        e.register_double(HIT_FUNCTION, move |_, a| {
            let call = hit_log
                .borrow()
                .iter()
                .filter(|(at, _)| *at == HIT_FUNCTION)
                .count();
            hit_log.borrow_mut().push((HIT_FUNCTION, a.to_vec()));
            let list = hit_answers.borrow();
            let answer = list.get(call).or(list.last()).copied().unwrap_or(0.0);
            Ret {
                eax: u32::from(answer == 1.0),
                st0: answer,
                ..Ret::default()
            }
        });
        let s = Setup { e, log,
            answers,
            alloc,
        };
        let tree = three_node_tree(s.e, Kind::Wide, LEAVES);
        let both = query_box(s.e, [1.0; 3], [11.0; 3]);
        let collector = new_collector(s.e);
        s.answers.replace(vec![1.0]);
args![p(tree), p(both), p(collector)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_aabb_tree_query_utils_query_tree_collision_uint() {
        Diff::new(entry!(0x00d1_d5a0, movement_ops::hkaabbtreequeryutils::hk_aabb_tree_query_utils_query_tree_collision_uint(Ptr, Ptr, Ptr) -> u32)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f32(FLOAT_ZERO, 0.0);
        e.mem.set_f32(FLOAT_ONE, 1.0);
        for lane in 0..4u32 {
            e.mem.set_f32(ZERO_VECTOR + 4 * lane, 0.0);
            e.mem.set_f32(ONES_VECTOR + 4 * lane, 1.0);
            e.mem.set_f32(BIG_VECTOR + 4 * lane, BIG);
            e.mem.set_u32(RAY_BITS + 4 * lane, 1 << lane);
        }
        for set in 0..16u32 {
            for lane in 0..4u32 {
                let word = if (set >> lane) & 1 != 0 {
                    0xffff_ffff
                } else {
                    0
                };
                e.mem.set_u32(ACTIVE_RAY_LANES + 16 * set + 4 * lane, word);
            }
        }
        let log: Log = Rc::default();
        let vtable = e.mem.alloc(0x20);
        let alloc = e.mem.alloc(0x10);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(alloc, vtable);
        e.mem.set_u32(vtable + 0x10, FREE_ARRAY);
        e.mem.set_u32(router + 0x10, alloc);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let free_log = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            free_log.borrow_mut().push((FREE_ARRAY, a.to_vec()));
            Ret::default()
        });
        let reserve_log = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            reserve_log.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
            grow_array(e, a[1], a[2], a[3]);
            Ret::default()
        });
        let more_log = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            more_log.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
            let capacity = ((e.mem.u32(a[1] + 8) & CAPACITY_MASK) * 2).max(4);
            grow_array(e, a[1], capacity, a[2]);
            Ret::default()
        });
        for (address, stride, narrow_index) in [
            (NODE_AT_NARROW, 0x14, true),
            (NODE_AT_FLOAT16, 0x30, true),
            (NODE_AT_WIDE, 0x30, false),
        ] {
            let node_log = Rc::clone(&log);
            e.register_double(address, move |e, a| {
                node_log.borrow_mut().push((address, a.to_vec()));
                let index = if narrow_index {
                    u32::from(a[1] as u16)
                } else {
                    a[1]
                };
                Ret {
                    eax: e.mem.u32(a[0]).wrapping_add(index.wrapping_mul(stride)),
                    ..Ret::default()
                }
            });
        }
        let answers: Rc<RefCell<Vec<f64>>> = Rc::default();
        let hit_log = Rc::clone(&log);
        let hit_answers = Rc::clone(&answers);
        e.register_double(HIT_FUNCTION, move |_, a| {
            let call = hit_log
                .borrow()
                .iter()
                .filter(|(at, _)| *at == HIT_FUNCTION)
                .count();
            hit_log.borrow_mut().push((HIT_FUNCTION, a.to_vec()));
            let list = hit_answers.borrow();
            let answer = list.get(call).or(list.last()).copied().unwrap_or(0.0);
            Ret {
                eax: u32::from(answer == 1.0),
                st0: answer,
                ..Ret::default()
            }
        });
        let s = Setup { e, log,
            answers,
            alloc,
        };

        let a = three_node_tree(s.e, Kind::Wide, LEAVES);
        let b = three_node_tree(
            s.e,
            Kind::Wide,
            [([1.0; 3], [3.0; 3], 5), ([20.0; 3], [22.0; 3], 6)],
        );
        let pairs = new_array(s.e, 4, 8);
args![p(a), p(b), p(pairs)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_aabb_tree_query_utils_query_tree_collision_ov2_uint() {
        Diff::new(entry!(0x00d1_d890, movement_ops::hkaabbtreequeryutils::hk_aabb_tree_query_utils_query_tree_collision_ov2_uint(Ptr, Ptr, Ptr) -> u32)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f32(FLOAT_ZERO, 0.0);
        e.mem.set_f32(FLOAT_ONE, 1.0);
        for lane in 0..4u32 {
            e.mem.set_f32(ZERO_VECTOR + 4 * lane, 0.0);
            e.mem.set_f32(ONES_VECTOR + 4 * lane, 1.0);
            e.mem.set_f32(BIG_VECTOR + 4 * lane, BIG);
            e.mem.set_u32(RAY_BITS + 4 * lane, 1 << lane);
        }
        for set in 0..16u32 {
            for lane in 0..4u32 {
                let word = if (set >> lane) & 1 != 0 {
                    0xffff_ffff
                } else {
                    0
                };
                e.mem.set_u32(ACTIVE_RAY_LANES + 16 * set + 4 * lane, word);
            }
        }
        let log: Log = Rc::default();
        let vtable = e.mem.alloc(0x20);
        let alloc = e.mem.alloc(0x10);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(alloc, vtable);
        e.mem.set_u32(vtable + 0x10, FREE_ARRAY);
        e.mem.set_u32(router + 0x10, alloc);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let free_log = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            free_log.borrow_mut().push((FREE_ARRAY, a.to_vec()));
            Ret::default()
        });
        let reserve_log = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            reserve_log.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
            grow_array(e, a[1], a[2], a[3]);
            Ret::default()
        });
        let more_log = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            more_log.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
            let capacity = ((e.mem.u32(a[1] + 8) & CAPACITY_MASK) * 2).max(4);
            grow_array(e, a[1], capacity, a[2]);
            Ret::default()
        });
        for (address, stride, narrow_index) in [
            (NODE_AT_NARROW, 0x14, true),
            (NODE_AT_FLOAT16, 0x30, true),
            (NODE_AT_WIDE, 0x30, false),
        ] {
            let node_log = Rc::clone(&log);
            e.register_double(address, move |e, a| {
                node_log.borrow_mut().push((address, a.to_vec()));
                let index = if narrow_index {
                    u32::from(a[1] as u16)
                } else {
                    a[1]
                };
                Ret {
                    eax: e.mem.u32(a[0]).wrapping_add(index.wrapping_mul(stride)),
                    ..Ret::default()
                }
            });
        }
        let answers: Rc<RefCell<Vec<f64>>> = Rc::default();
        let hit_log = Rc::clone(&log);
        let hit_answers = Rc::clone(&answers);
        e.register_double(HIT_FUNCTION, move |_, a| {
            let call = hit_log
                .borrow()
                .iter()
                .filter(|(at, _)| *at == HIT_FUNCTION)
                .count();
            hit_log.borrow_mut().push((HIT_FUNCTION, a.to_vec()));
            let list = hit_answers.borrow();
            let answer = list.get(call).or(list.last()).copied().unwrap_or(0.0);
            Ret {
                eax: u32::from(answer == 1.0),
                st0: answer,
                ..Ret::default()
            }
        });
        let s = Setup { e, log,
            answers,
            alloc,
        };
        let a = three_node_tree(s.e, Kind::Wide, LEAVES);
        let b = three_node_tree(
            s.e,
            Kind::Wide,
            [([1.0; 3], [3.0; 3], 5), ([20.0; 3], [22.0; 3], 6)],
        );
        let collector = new_collector(s.e);
        let _a_leaf1 = node_of(s.e, a, Kind::Wide, 1);
        let _b_leaf1 = node_of(s.e, b, Kind::Wide, 1);
args![p(a),
            p(b),
            p(collector)].to_vec()
}).run().assert_same();
    }
}

mod hkadetectragdollpenetration {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::movement_ops;
    use std::rc::Rc;
    const AABB_IS_VALID: u32 = 0x00da_0b30;
    const BOX_START_MAXIMUM: u32 = 0x0104_e148;
    const BOX_START_MINIMUM: u32 = 0x0104_da48;
    const CALCULATE_BONE_MODEL_SPACE: u32 = 0x00cd_a180;
    const GET_DESCENDANTS: u32 = 0x00cd_e450;
    const PHANTOM_SET_AABB: u32 = 0x00cf_24a0;
    const FREE_ARRAY: u32 = 0x00cc_0010;
    const FREE_BLOCK: u32 = 0x00cc_0008;
    type Log = crate::Observations<(u32, Vec<u32>)>;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const PHANTOM: u32 = 0x5555_0000;
    const POSITIONS: [[f32; 4]; 4] = [
        [1.0, 2.0, 3.0, 0.0],
        [0.5, 5.0, -1.0, 0.0],
        [-2.0, 4.0, 8.0, 0.0],
        [3.0, -6.0, 2.0, 0.0],
    ];
    const RAY_CAST: u32 = 0x00cc_0020;
    struct Scenario {
        parents: Vec<i16>,
        positions: Positions,
        states: Vec<u32>,
        rays: Vec<bool>,
        descendants: Vec<(u32, Vec<i16>)>,
        box_valid: bool,
        computed: Vec<usize>,
    }
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct World<'a> {
        e: &'a mut Engine,
        log: Log,
        alloc: u32,
        this: u32,
        pose: u32,
        hits: u32,
        found: u32,
        state: u32,
    }
    fn scenario(parents: &[i16], positions: &[[f32; 4]]) -> Scenario {
        Scenario {
            parents: parents.to_vec(),
            positions: positions.to_vec(),
            states: vec![1; parents.len()],
            rays: Vec::new(),
            descendants: Vec::new(),
            box_valid: false,
            computed: Vec::new(),
        }
    }
    type Positions = Vec<[f32; 4]>;
    pub(crate) const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    #[test]
    fn hka_detect_ragdoll_penetration_scalar_deleting_destructor() {
        Diff::new(entry!(0x00d1_fe70, movement_ops::hkadetectragdollpenetration::hka_detect_ragdoll_penetration_scalar_deleting_destructor(Ptr, u8) -> Ptr)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let s = scenario(&[0], &POSITIONS[..1]);
        let s: &Scenario = &s;


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f32(BOX_START_MINIMUM, 3.0e38);
        e.mem.set_f32(BOX_START_MAXIMUM, -3.0e38);
        let log: Log = Rc::default();
        let count = s.parents.len() as u32;

        let vtable = e.mem.alloc(0x20);
        let alloc = e.mem.alloc(0x10);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(alloc, vtable);
        e.mem.set_u32(vtable + 8, FREE_BLOCK);
        e.mem.set_u32(vtable + 0x10, FREE_ARRAY);
        e.mem.set_u32(router + 0x10, alloc);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        for address in [FREE_BLOCK, FREE_ARRAY] {
            let log = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }

        let parents = e.mem.alloc(2 * count);
        for (index, parent) in s.parents.iter().enumerate() {
            e.mem.set_u16(parents + 2 * index as u32, *parent as u16);
        }
        let skeleton = e.mem.alloc(0x20);
        e.mem.set_u32(skeleton + 0xc, parents);
        let ray_table = e.mem.alloc(0x10);
        e.mem.set_u32(ray_table + 4, RAY_CAST);
        let ray_caster = e.mem.alloc(0x10);
        e.mem.set_u32(ray_caster, ray_table);
        let state = e.mem.alloc(4 * count);
        for (index, value) in s.states.iter().enumerate() {
            e.mem.set_u32(state + 4 * index as u32, *value);
        }
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 8, skeleton);
        e.mem.set_u32(this + 0xc, ray_caster);
        e.mem.set_u32(this + 0x10, PHANTOM);
        e.mem.set_u32(this + 0x14, count);
        e.mem.set_u32(this + 0x18, state);
        e.mem.set_u32(this + 0x1c, count);

        let transforms = e.mem.alloc(0x30 * count);
        let computed_transforms = e.mem.alloc(0x30 * count);
        let flags = e.mem.alloc(4 * count);
        for (index, position) in s.positions.iter().enumerate() {
            let at = if s.computed.contains(&index) {
                e.mem.set_u8(flags + 4 * index as u32, 2);
                computed_transforms
            } else {
                transforms
            };
            for (lane, value) in position.iter().enumerate() {
                e.mem
                    .set_f32(at + 0x30 * index as u32 + 4 * lane as u32, *value);
            }
        }
        let pose = e.mem.alloc(0x30);
        e.mem.set_u32(pose + 0x10, transforms);
        e.mem.set_u32(pose + 0x1c, flags);
        let hits = e.mem.alloc(0x10);
        e.mem.set_u32(hits + 4, 7);
        e.mem.set_u32(hits + 8, 0x8000_0000);
        let found = e.mem.alloc(4);
        e.mem.set_u8(found, 0xcc);

        {
            let log = Rc::clone(&log);
            e.register_double(CALCULATE_BONE_MODEL_SPACE, move |_, a| {
                log.borrow_mut()
                    .push((CALCULATE_BONE_MODEL_SPACE, a.to_vec()));
                Ret {
                    eax: computed_transforms + 0x30 * a[1],
                    ..Ret::default()
                }
            });
        }
        {
            let log = Rc::clone(&log);
            let valid = s.box_valid;
            e.register_double(AABB_IS_VALID, move |e, a| {
                let mut words = a.to_vec();
                words.extend((0..8).map(|word| e.mem.u32(a[0] + 4 * word)));
                log.borrow_mut().push((AABB_IS_VALID, words));
                e.mem.set_u8(a[1], u8::from(valid));
                Ret {
                    eax: a[1],
                    ..Ret::default()
                }
            });
        }
        {
            let log = Rc::clone(&log);
            e.register_double(PHANTOM_SET_AABB, move |e, a| {
                let mut words = a.to_vec();
                words.extend((0..8).map(|word| e.mem.u32(a[1] + 4 * word)));
                log.borrow_mut().push((PHANTOM_SET_AABB, words));
                Ret::default()
            });
        }
        {
            let log = Rc::clone(&log);
            let rays = s.rays.clone();
            let mut next = 0usize;
            e.register_double(RAY_CAST, move |e, a| {

                let mut words = a.to_vec();
                words.extend((0..4).map(|word| e.mem.u32(a[3] + 4 * word)));
                words.extend((0..4).map(|word| e.mem.u32(a[4] + 4 * word)));
                log.borrow_mut().push((RAY_CAST, words));
                let hit = rays.get(next).copied().unwrap_or(false);
                for lane in 0..4 {
                    e.mem
                        .set_f32(a[5] + 4 * lane, 100.0 + 10.0 * next as f32 + lane as f32);
                    e.mem
                        .set_f32(a[6] + 4 * lane, 200.0 + 10.0 * next as f32 + lane as f32);
                }
                e.mem.set_u8(a[1], u8::from(hit));
                next += 1;
                Ret::default()
            });
        }
        {
            let log = Rc::clone(&log);
            let descendants = s.descendants.clone();
            e.register_double(GET_DESCENDANTS, move |e, a| {
                log.borrow_mut().push((GET_DESCENDANTS, a.to_vec()));
                let list: Vec<i16> = descendants
                    .iter()
                    .find(|(bone, _)| *bone == a[1])
                    .map(|(_, list)| list.clone())
                    .unwrap_or_default();
                let data = e.mem.alloc(2 * list.len() as u32 + 2);
                for (index, bone) in list.iter().enumerate() {
                    e.mem.set_u16(data + 2 * index as u32, *bone as u16);
                }
                e.mem.set_u32(a[2], data);
                e.mem.set_u32(a[2] + 4, list.len() as u32);
                e.mem.set_u32(a[2] + 8, list.len() as u32);
                Ret::default()
            });
        }
        {
            let log = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                log.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
                let (array, element) = (a[1], a[2]);
                let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff).max(2) * 2;
                let data = e.mem.alloc(capacity * element);
                let old = e.mem.u32(array);
                for byte in 0..e.mem.u32(array + 4) * element {
                    let value = e.mem.u8(old + byte);
                    e.mem.set_u8(data + byte, value);
                }
                e.mem.set_u32(array, data);
                e.mem.set_u32(array + 8, capacity);
                Ret::default()
            });
        }
        let world = World { e, log,
            alloc,
            this,
            pose,
            hits,
            found,
            state,
        };
        let this = world.e.mem.alloc(0x30);
        let data = world.e.mem.alloc(20);
        world.e.mem.set_u32(this + 0x18, data);
        world.e.mem.set_u32(this + 0x1c, 3);
        world.e.mem.set_u32(this + 0x20, 5);
        world.e.mem.set_u16(this + 4, 0x2c);
args![Ptr::<()>::new(this),
            1].to_vec()
}).run().assert_same();
    }
}

mod hkaabbtree {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::movement_ops;
    use std::rc::Rc;
    const ABS_MASK: u32 = 0x0101_7d10;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    pub(crate) const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const BOUNDS_START_MAX: u32 = 0x0104_e148;
    const BOUNDS_START_MIN: u32 = 0x0104_da48;
    pub(crate) const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const CLAMP_LIMIT: u32 = 0x011b_6d70;
    const DOUBLE_HALF: u32 = 0x0101_1588;
    const FIX_UP_NARROW: u32 = 0x00d9_b450;
    const FIX_UP_WIDE: u32 = 0x00d9_af30;
    const FLOAT_HALF: u32 = 0x0101_6248;
    pub(crate) const FLOAT_ONE: u32 = 0x0101_2068;
    pub(crate) const FLOAT_ZERO: u32 = 0x0101_1d78;
    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;
    pub(crate) const NODE_AT_NARROW: u32 = 0x00d9_a4d0;
    pub(crate) const NODE_AT_WIDE: u32 = 0x00d9_a4c0;
    pub(crate) const ONES_VECTOR: u32 = 0x010c_7170;
    const SPLIT_TOLERANCE: u32 = 0x010d_409c;
    pub(crate) const ZERO_VECTOR: u32 = 0x0126_7e30;
    const FREE_ARRAY: u32 = 0x00cc_0010;
    const FREE_BLOCK: u32 = 0x00cc_0008;
    type Log = crate::Observations<(u32, Vec<u32>)>;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Setup<'a> {
        e: &'a mut Engine,
        log: Log,
        alloc: u32,
    }
    fn grow_array(e: &mut Engine, array: u32, capacity: u32, element: u32) {
        let bytes = capacity * element;
        let data = e.mem.alloc(bytes.max(4));
        for at in 0..bytes {
            e.mem.set_u8(data + at, 0xaa);
        }
        let old = e.mem.u32(array);
        let size = e.mem.u32(array + 4);
        if old != 0 {
            for at in 0..size * element {
                let byte = e.mem.u8(old + at);
                e.mem.set_u8(data + at, byte);
            }
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 8, capacity);
    }
    fn narrow_partition_inputs(s: &mut Setup, centres: &[[u16; 3]], order: &[u16]) -> [u32; 6] {
        let e = &mut s.e;
        let aabbs = e.mem.alloc(0xc * centres.len() as u32);
        let mut low = [f32::MAX; 3];
        let mut high = [-f32::MAX; 3];
        for (i, centre) in centres.iter().enumerate() {
            for (lane, value) in centre.iter().enumerate() {
                e.mem
                    .set_u16(aabbs + 0xc * i as u32 + 2 * lane as u32, value + 1);
                e.mem
                    .set_u16(aabbs + 0xc * i as u32 + 6 + 2 * lane as u32, value - 1);
                low[lane] = low[lane].min(f32::from(*value));
                high[lane] = high[lane].max(f32::from(*value));
            }
        }
        let indices = e.mem.alloc(2 * order.len() as u32);
        for (i, index) in order.iter().enumerate() {
            e.mem.set_u16(indices + 2 * i as u32, *index);
        }
        let header = e.mem.alloc(4);
        e.mem.set_u32(header, indices);
        let bounds = e.mem.alloc(0x20);
        for lane in 0..3u32 {
            e.mem.set_f32(bounds + 4 * lane, low[lane as usize]);
            e.mem.set_f32(bounds + 0x10 + 4 * lane, high[lane as usize]);
        }
        let out1 = e.mem.alloc(0x20);
        let out2 = e.mem.alloc(0x20);
        let counts = e.mem.alloc(8);
        [aabbs, header, bounds, out1, out2, counts]
    }
    #[test]
    fn narrow_partition_uses_the_low_word_of_start_and_swaps() {
        Diff::new(entry!(
            0x00d9_a850,
            movement_ops::hkaabbtree::narrow_partition_uses_the_low_word_of_start_and_swaps(
                Ptr, Ptr, Ptr, u32, i32, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f32(FLOAT_ZERO, 0.0);
            e.mem.set_f32(FLOAT_HALF, 0.5);
            e.mem.set_f64(DOUBLE_HALF, 0.5);
            e.mem.set_f32(SPLIT_TOLERANCE, 2.0f32.powi(-22));
            e.mem.set_f32(BOUNDS_START_MIN, f32::MAX);
            e.mem.set_f32(BOUNDS_START_MAX, -f32::MAX);
            e.mem.set_f32(FLOAT_ONE, 1.0);
            for lane in 0..4u32 {
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
                e.mem.set_f32(CLAMP_LIMIT + 4 * lane, 2.0e9);
                e.mem.set_f32(ZERO_VECTOR + 4 * lane, 0.0);
                e.mem.set_f32(ONES_VECTOR + 4 * lane, 1.0);
            }
            let log: Log = Rc::default();
            let vtable = e.mem.alloc(0x20);
            let alloc = e.mem.alloc(0x10);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(alloc, vtable);
            e.mem.set_u32(vtable + 8, FREE_BLOCK);
            e.mem.set_u32(vtable + 0x10, FREE_ARRAY);
            e.mem.set_u32(router + 0x10, alloc);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            for address in [FREE_BLOCK, FREE_ARRAY, FIX_UP_WIDE, FIX_UP_NARROW] {
                let log = Rc::clone(&log);
                e.register_double(address, move |_, a| {
                    log.borrow_mut().push((address, a.to_vec()));
                    Ret::default()
                });
            }
            let reserve_log = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                reserve_log.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                grow_array(e, a[1], a[2], a[3]);
                Ret::default()
            });
            let more_log = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                more_log.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
                let capacity = ((e.mem.u32(a[1] + 8) & CAPACITY_MASK) * 2).max(4);
                grow_array(e, a[1], capacity, a[2]);
                Ret::default()
            });
            e.register_double(NODE_AT_WIDE, |e, a| Ret {
                eax: e.mem.u32(a[0]).wrapping_add(a[1].wrapping_mul(0x30)),
                ..Ret::default()
            });
            e.register_double(NODE_AT_NARROW, |e, a| Ret {
                eax: e.mem.u32(a[0]).wrapping_add(u32::from(a[1] as u16) * 0x14),
                ..Ret::default()
            });
            let mut s = Setup { e, log, alloc };
            let centres = [[1, 1, 1], [3, 1, 1], [21, 1, 1], [23, 1, 1]];
            let [aabbs, header, bounds, out1, out2, counts] =
                narrow_partition_inputs(&mut s, &centres, &[2, 1, 0, 3]);
            args![
                Ptr::<()>::new(bounds),
                Ptr::<()>::new(aabbs),
                Ptr::<()>::new(header),
                0xabcd_0000u32,
                4,
                Ptr::<()>::new(out1),
                Ptr::<()>::new(out2),
                Ptr::<()>::new(counts),
                Ptr::<()>::new(counts + 4)
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn manager_reset_clears_the_node_and_free_counts() {
        Diff::new(entry!(
            0x00d9_be20,
            movement_ops::hkaabbtree::manager_reset_clears_the_node_and_free_counts(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f32(FLOAT_ZERO, 0.0);
            e.mem.set_f32(FLOAT_HALF, 0.5);
            e.mem.set_f64(DOUBLE_HALF, 0.5);
            e.mem.set_f32(SPLIT_TOLERANCE, 2.0f32.powi(-22));
            e.mem.set_f32(BOUNDS_START_MIN, f32::MAX);
            e.mem.set_f32(BOUNDS_START_MAX, -f32::MAX);
            e.mem.set_f32(FLOAT_ONE, 1.0);
            for lane in 0..4u32 {
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
                e.mem.set_f32(CLAMP_LIMIT + 4 * lane, 2.0e9);
                e.mem.set_f32(ZERO_VECTOR + 4 * lane, 0.0);
                e.mem.set_f32(ONES_VECTOR + 4 * lane, 1.0);
            }
            let log: Log = Rc::default();
            let vtable = e.mem.alloc(0x20);
            let alloc = e.mem.alloc(0x10);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(alloc, vtable);
            e.mem.set_u32(vtable + 8, FREE_BLOCK);
            e.mem.set_u32(vtable + 0x10, FREE_ARRAY);
            e.mem.set_u32(router + 0x10, alloc);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            for address in [FREE_BLOCK, FREE_ARRAY, FIX_UP_WIDE, FIX_UP_NARROW] {
                let log = Rc::clone(&log);
                e.register_double(address, move |_, a| {
                    log.borrow_mut().push((address, a.to_vec()));
                    Ret::default()
                });
            }
            let reserve_log = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                reserve_log.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                grow_array(e, a[1], a[2], a[3]);
                Ret::default()
            });
            let more_log = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                more_log.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
                let capacity = ((e.mem.u32(a[1] + 8) & CAPACITY_MASK) * 2).max(4);
                grow_array(e, a[1], capacity, a[2]);
                Ret::default()
            });
            e.register_double(NODE_AT_WIDE, |e, a| Ret {
                eax: e.mem.u32(a[0]).wrapping_add(a[1].wrapping_mul(0x30)),
                ..Ret::default()
            });
            e.register_double(NODE_AT_NARROW, |e, a| Ret {
                eax: e.mem.u32(a[0]).wrapping_add(u32::from(a[1] as u16) * 0x14),
                ..Ret::default()
            });
            let s = Setup { e, log, alloc };
            let manager = s.e.mem.alloc(0x20);
            for at in [0u32, 4, 8, 0xc, 0x10, 0x14] {
                s.e.mem.set_u32(manager + at, 0x11 + at);
            }
            args![Ptr::<()>::new(manager)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_aabb_tree_aabb_uint_construct() {
        Diff::new(entry!(
            0x00d9_c110,
            movement_ops::hkaabbtree::hk_aabb_tree_aabb_uint_construct(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f32(FLOAT_ZERO, 0.0);
            e.mem.set_f32(FLOAT_HALF, 0.5);
            e.mem.set_f64(DOUBLE_HALF, 0.5);
            e.mem.set_f32(SPLIT_TOLERANCE, 2.0f32.powi(-22));
            e.mem.set_f32(BOUNDS_START_MIN, f32::MAX);
            e.mem.set_f32(BOUNDS_START_MAX, -f32::MAX);
            e.mem.set_f32(FLOAT_ONE, 1.0);
            for lane in 0..4u32 {
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
                e.mem.set_f32(CLAMP_LIMIT + 4 * lane, 2.0e9);
                e.mem.set_f32(ZERO_VECTOR + 4 * lane, 0.0);
                e.mem.set_f32(ONES_VECTOR + 4 * lane, 1.0);
            }
            let log: Log = Rc::default();
            let vtable = e.mem.alloc(0x20);
            let alloc = e.mem.alloc(0x10);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(alloc, vtable);
            e.mem.set_u32(vtable + 8, FREE_BLOCK);
            e.mem.set_u32(vtable + 0x10, FREE_ARRAY);
            e.mem.set_u32(router + 0x10, alloc);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            for address in [FREE_BLOCK, FREE_ARRAY, FIX_UP_WIDE, FIX_UP_NARROW] {
                let log = Rc::clone(&log);
                e.register_double(address, move |_, a| {
                    log.borrow_mut().push((address, a.to_vec()));
                    Ret::default()
                });
            }
            let reserve_log = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                reserve_log.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                grow_array(e, a[1], a[2], a[3]);
                Ret::default()
            });
            let more_log = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                more_log.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
                let capacity = ((e.mem.u32(a[1] + 8) & CAPACITY_MASK) * 2).max(4);
                grow_array(e, a[1], capacity, a[2]);
                Ret::default()
            });
            e.register_double(NODE_AT_WIDE, |e, a| Ret {
                eax: e.mem.u32(a[0]).wrapping_add(a[1].wrapping_mul(0x30)),
                ..Ret::default()
            });
            e.register_double(NODE_AT_NARROW, |e, a| Ret {
                eax: e.mem.u32(a[0]).wrapping_add(u32::from(a[1] as u16) * 0x14),
                ..Ret::default()
            });
            let s = Setup { e, log, alloc };
            for (lane, value) in [1.0f32, 2.0, 3.0, 4.0].into_iter().enumerate() {
                s.e.mem.set_f32(ZERO_VECTOR + 4 * lane as u32, value);
            }
            let tree = s.e.mem.alloc(0x80);
            for at in 0..0x20 {
                s.e.mem.set_u32(tree + 4 * at, 0x5555_5555);
            }
            args![Ptr::<()>::new(tree)].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_99_hk_server_debug_display_handler_add_geometry_instance {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::movement_ops;
    use std::cell::Cell;
    use std::rc::Rc;
    const ARCHIVE_IS_OK: u32 = 0x00d6_07e0;
    const ARCHIVE_WRITE_16U: u32 = 0x00d6_0920;
    const ARCHIVE_WRITE_32: u32 = 0x00d6_0940;
    const ARCHIVE_WRITE_32U: u32 = 0x00d6_0960;
    const ARCHIVE_WRITE_64U: u32 = 0x00d6_09a0;
    const ARCHIVE_WRITE_COMMAND: u32 = 0x00d6_05d0;
    const ARCHIVE_WRITE_FLOAT32: u32 = 0x00d6_09c0;
    const ARCHIVE_WRITE_RAW: u32 = 0x00d6_07b0;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const CONVERT_TRANSFORM: u32 = 0x00ce_5300;
    const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;
    const ELEMENT_SIZE: u32 = 0x00dd_a850;
    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const STRING_LENGTH: u32 = 0x00cb_10d0;
    const WRITE_ELEMENT: u32 = 0x00dd_a8c0;
    const WRITE_TRANSFORM: u32 = 0x00dd_a740;
    const WRITE_VECTOR: u32 = 0x00dd_a730;
    const ALLOCATE: u32 = 0x007b_0100;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Env {
        log: Log,

        this: u32,
        archive: u32,
        section: u32,
        ok: Rc<Cell<bool>>,
    }
    const FREE_ARRAY: u32 = 0x007b_0300;
    const FREE_BLOCK: u32 = 0x007b_0200;
    type Log = crate::Observations<(&'static str, Vec<u32>)>;
    fn vector(e: &mut Engine, words: [u32; 4]) -> u32 {
        let at = e.mem.alloc(16);
        for (i, w) in words.into_iter().enumerate() {
            e.mem.set_u32(at + 4 * i as u32, w);
        }
        at
    }
    fn text(e: &mut Engine, s: &[u8]) -> u32 {
        let at = e.mem.alloc(s.len() as u32 + 8);
        e.mem.set_cstr(at, s);
        at
    }
    fn c(name: &'static str, words: &[u32]) -> (&'static str, Vec<u32>) {
        (name, words.to_vec())
    }
    fn element_array(e: &mut Engine, elements: &[u32]) -> u32 {
        let data = e.mem.alloc(4 * elements.len().max(1) as u32);
        for (i, v) in elements.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *v);
        }
        let at = e.mem.alloc(16);
        e.mem.set_u32(at, data);
        e.mem.set_u32(at + 4, elements.len() as u32);
        e.mem.set_u32(at + 8, elements.len() as u32);
        at
    }
    #[test]
    fn hk_server_debug_display_handler_add_geometry_instance() {
        Diff::new(entry!(0x00dd_97e0, movement_ops::support_99_hk_server_debug_display_handler_add_geometry_instance::hk_server_debug_display_handler_add_geometry_instance(u32, u32, u32, u32, u32, u32) -> u32)).goes_by_address(&[0x00d6_07e0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        let log: Log = Rc::default();
        let object = e.mem.alloc(0x20);
        let archive = e.mem.alloc(0x10);
        let section = e.mem.alloc(0x10);
        e.mem.set_u32(object + 0xc, archive);
        e.mem.set_u32(object + 0x10, section);
        let ok = Rc::new(Cell::new(true));
        for (name, slot) in [
            ("enter", ENTER_CRITICAL_SECTION),
            ("leave", LEAVE_CRITICAL_SECTION),
            ("delete", DELETE_CRITICAL_SECTION),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(slot, move |_, a| {
                seen.borrow_mut().push((name, a.to_vec()));
                Ret::default()
            });
        }
        for (name, function) in [
            ("write16u", ARCHIVE_WRITE_16U),
            ("write32", ARCHIVE_WRITE_32),
            ("write32u", ARCHIVE_WRITE_32U),
            ("write64u", ARCHIVE_WRITE_64U),
            ("writeFloat32", ARCHIVE_WRITE_FLOAT32),
            ("writeRaw", ARCHIVE_WRITE_RAW),
            ("command", ARCHIVE_WRITE_COMMAND),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(function, move |_, a| {
                assert_eq!(a[0], archive);
                seen.borrow_mut().push((name, a[1..].to_vec()));
                Ret::default()
            });
        }
        let seen = Rc::clone(&log);
        let answer = Rc::clone(&ok);
        e.register_double(ARCHIVE_IS_OK, move |e, a| {
            assert_eq!(a[0], archive);
            seen.borrow_mut().push(("isOk", vec![]));
            e.mem.set_u8(a[1], u8::from(answer.get()));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });

        let seen = Rc::clone(&log);
        e.register_double(WRITE_VECTOR, move |e, a| {
            let words = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            seen.borrow_mut().push(("vector", words));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_TRANSFORM, move |e, a| {
            let first = e.mem.u32(a[1]);
            seen.borrow_mut().push(("transform", vec![first]));
            Ret::default()
        });
        e.register_double(STRING_LENGTH, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });

        e.register_double(ELEMENT_SIZE, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_ELEMENT, move |_, a| {
            seen.borrow_mut().push(("element", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONVERT_TRANSFORM, move |e, a| {

            let first = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], first);
            seen.borrow_mut().push(("convert", vec![first]));
            Ret::default()
        });

        e.put_vtable(0x007b_1000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_ARRAY]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x007b_1000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_BLOCK, move |_, a| {
            seen.borrow_mut().push(("free", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            seen.borrow_mut().push(("free array", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            seen.borrow_mut().push(("more", a[2..].to_vec()));
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(data + byte, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let env = Env{log,
            this: object + 8,
            archive,
            section,
            ok,
        };
args![env.this, 1, 2, 3, 4, 5].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_server_debug_display_handler_set_geometry_color() {
        Diff::new(entry!(0x00dd_9830, movement_ops::support_99_hk_server_debug_display_handler_add_geometry_instance::hk_server_debug_display_handler_set_geometry_color(u32, u32, u32, u32) -> u32)).goes_by_address(&[0x00d6_07e0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        let log: Log = Rc::default();
        let object = e.mem.alloc(0x20);
        let archive = e.mem.alloc(0x10);
        let section = e.mem.alloc(0x10);
        e.mem.set_u32(object + 0xc, archive);
        e.mem.set_u32(object + 0x10, section);
        let ok = Rc::new(Cell::new(true));
        for (name, slot) in [
            ("enter", ENTER_CRITICAL_SECTION),
            ("leave", LEAVE_CRITICAL_SECTION),
            ("delete", DELETE_CRITICAL_SECTION),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(slot, move |_, a| {
                seen.borrow_mut().push((name, a.to_vec()));
                Ret::default()
            });
        }
        for (name, function) in [
            ("write16u", ARCHIVE_WRITE_16U),
            ("write32", ARCHIVE_WRITE_32),
            ("write32u", ARCHIVE_WRITE_32U),
            ("write64u", ARCHIVE_WRITE_64U),
            ("writeFloat32", ARCHIVE_WRITE_FLOAT32),
            ("writeRaw", ARCHIVE_WRITE_RAW),
            ("command", ARCHIVE_WRITE_COMMAND),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(function, move |_, a| {
                assert_eq!(a[0], archive);
                seen.borrow_mut().push((name, a[1..].to_vec()));
                Ret::default()
            });
        }
        let seen = Rc::clone(&log);
        let answer = Rc::clone(&ok);
        e.register_double(ARCHIVE_IS_OK, move |e, a| {
            assert_eq!(a[0], archive);
            seen.borrow_mut().push(("isOk", vec![]));
            e.mem.set_u8(a[1], u8::from(answer.get()));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });

        let seen = Rc::clone(&log);
        e.register_double(WRITE_VECTOR, move |e, a| {
            let words = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            seen.borrow_mut().push(("vector", words));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_TRANSFORM, move |e, a| {
            let first = e.mem.u32(a[1]);
            seen.borrow_mut().push(("transform", vec![first]));
            Ret::default()
        });
        e.register_double(STRING_LENGTH, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });

        e.register_double(ELEMENT_SIZE, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_ELEMENT, move |_, a| {
            seen.borrow_mut().push(("element", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONVERT_TRANSFORM, move |e, a| {

            let first = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], first);
            seen.borrow_mut().push(("convert", vec![first]));
            Ret::default()
        });

        e.put_vtable(0x007b_1000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_ARRAY]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x007b_1000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_BLOCK, move |_, a| {
            seen.borrow_mut().push(("free", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            seen.borrow_mut().push(("free array", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            seen.borrow_mut().push(("more", a[2..].to_vec()));
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(data + byte, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let env = Env{log,
            this: object + 8,
            archive,
            section,
            ok,
        };
        let _section = env.section;
args![env.this, 5, 6, 7].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_server_debug_display_handler_update_camera() {
        Diff::new(entry!(0x00dd_99d0, movement_ops::support_99_hk_server_debug_display_handler_add_geometry_instance::hk_server_debug_display_handler_update_camera(u32, u32, u32, u32, f32, f32, f32, u32) -> u32)).goes_by_address(&[0x00cb_10d0,0x00d6_07e0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        let log: Log = Rc::default();
        let object = e.mem.alloc(0x20);
        let archive = e.mem.alloc(0x10);
        let section = e.mem.alloc(0x10);
        e.mem.set_u32(object + 0xc, archive);
        e.mem.set_u32(object + 0x10, section);
        let ok = Rc::new(Cell::new(true));
        for (name, slot) in [
            ("enter", ENTER_CRITICAL_SECTION),
            ("leave", LEAVE_CRITICAL_SECTION),
            ("delete", DELETE_CRITICAL_SECTION),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(slot, move |_, a| {
                seen.borrow_mut().push((name, a.to_vec()));
                Ret::default()
            });
        }
        for (name, function) in [
            ("write16u", ARCHIVE_WRITE_16U),
            ("write32", ARCHIVE_WRITE_32),
            ("write32u", ARCHIVE_WRITE_32U),
            ("write64u", ARCHIVE_WRITE_64U),
            ("writeFloat32", ARCHIVE_WRITE_FLOAT32),
            ("writeRaw", ARCHIVE_WRITE_RAW),
            ("command", ARCHIVE_WRITE_COMMAND),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(function, move |_, a| {
                assert_eq!(a[0], archive);
                seen.borrow_mut().push((name, a[1..].to_vec()));
                Ret::default()
            });
        }
        let seen = Rc::clone(&log);
        let answer = Rc::clone(&ok);
        e.register_double(ARCHIVE_IS_OK, move |e, a| {
            assert_eq!(a[0], archive);
            seen.borrow_mut().push(("isOk", vec![]));
            e.mem.set_u8(a[1], u8::from(answer.get()));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });

        let seen = Rc::clone(&log);
        e.register_double(WRITE_VECTOR, move |e, a| {
            let words = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            seen.borrow_mut().push(("vector", words));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_TRANSFORM, move |e, a| {
            let first = e.mem.u32(a[1]);
            seen.borrow_mut().push(("transform", vec![first]));
            Ret::default()
        });
        e.register_double(STRING_LENGTH, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });

        e.register_double(ELEMENT_SIZE, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_ELEMENT, move |_, a| {
            seen.borrow_mut().push(("element", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONVERT_TRANSFORM, move |e, a| {

            let first = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], first);
            seen.borrow_mut().push(("convert", vec![first]));
            Ret::default()
        });

        e.put_vtable(0x007b_1000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_ARRAY]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x007b_1000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_BLOCK, move |_, a| {
            seen.borrow_mut().push(("free", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            seen.borrow_mut().push(("free array", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            seen.borrow_mut().push(("more", a[2..].to_vec()));
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(data + byte, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let env = Env{log,
            this: object + 8,
            archive,
            section,
            ok,
        };
        let _section = env.section;
        let (a, b, cc) = (
            vector(e, [1, 2, 3, 4]),
            vector(e, [5, 6, 7, 8]),
            vector(e, [9, 10, 11, 12]),
        );
        let name = text(e, b"hi");
args![env.this,
            a,
            b,
            cc,
            1.0f32,
            f32::from_bits(0x7f80_0001),
            3.0f32,
            name].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_server_debug_display_handler_display_point() {
        Diff::new(entry!(0x00dd_9ab0, movement_ops::support_99_hk_server_debug_display_handler_add_geometry_instance::hk_server_debug_display_handler_display_point(u32, u32, u32, u32, u32) -> u32)).goes_by_address(&[0x00d6_07e0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        let log: Log = Rc::default();
        let object = e.mem.alloc(0x20);
        let archive = e.mem.alloc(0x10);
        let section = e.mem.alloc(0x10);
        e.mem.set_u32(object + 0xc, archive);
        e.mem.set_u32(object + 0x10, section);
        let ok = Rc::new(Cell::new(true));
        for (name, slot) in [
            ("enter", ENTER_CRITICAL_SECTION),
            ("leave", LEAVE_CRITICAL_SECTION),
            ("delete", DELETE_CRITICAL_SECTION),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(slot, move |_, a| {
                seen.borrow_mut().push((name, a.to_vec()));
                Ret::default()
            });
        }
        for (name, function) in [
            ("write16u", ARCHIVE_WRITE_16U),
            ("write32", ARCHIVE_WRITE_32),
            ("write32u", ARCHIVE_WRITE_32U),
            ("write64u", ARCHIVE_WRITE_64U),
            ("writeFloat32", ARCHIVE_WRITE_FLOAT32),
            ("writeRaw", ARCHIVE_WRITE_RAW),
            ("command", ARCHIVE_WRITE_COMMAND),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(function, move |_, a| {
                assert_eq!(a[0], archive);
                seen.borrow_mut().push((name, a[1..].to_vec()));
                Ret::default()
            });
        }
        let seen = Rc::clone(&log);
        let answer = Rc::clone(&ok);
        e.register_double(ARCHIVE_IS_OK, move |e, a| {
            assert_eq!(a[0], archive);
            seen.borrow_mut().push(("isOk", vec![]));
            e.mem.set_u8(a[1], u8::from(answer.get()));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });

        let seen = Rc::clone(&log);
        e.register_double(WRITE_VECTOR, move |e, a| {
            let words = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            seen.borrow_mut().push(("vector", words));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_TRANSFORM, move |e, a| {
            let first = e.mem.u32(a[1]);
            seen.borrow_mut().push(("transform", vec![first]));
            Ret::default()
        });
        e.register_double(STRING_LENGTH, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });

        e.register_double(ELEMENT_SIZE, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_ELEMENT, move |_, a| {
            seen.borrow_mut().push(("element", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONVERT_TRANSFORM, move |e, a| {

            let first = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], first);
            seen.borrow_mut().push(("convert", vec![first]));
            Ret::default()
        });

        e.put_vtable(0x007b_1000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_ARRAY]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x007b_1000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_BLOCK, move |_, a| {
            seen.borrow_mut().push(("free", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            seen.borrow_mut().push(("free array", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            seen.borrow_mut().push(("more", a[2..].to_vec()));
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(data + byte, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let env = Env{log,
            this: object + 8,
            archive,
            section,
            ok,
        };
        let _section = env.section;
        let (p, _q) = (
            vector(e, [1, 2, 3, 4]),
            vector(e, [5, 6, 7, 8]),
        );
args![env.this,
            p,
            0x10,
            0xffff_fffbu32,
            3].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_server_debug_display_handler_hold_immediate() {
        Diff::new(entry!(0x00dd_9c60, movement_ops::support_99_hk_server_debug_display_handler_add_geometry_instance::hk_server_debug_display_handler_hold_immediate(u32) -> u32)).goes_by_address(&[0x00d6_07e0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        let log: Log = Rc::default();
        let object = e.mem.alloc(0x20);
        let archive = e.mem.alloc(0x10);
        let section = e.mem.alloc(0x10);
        e.mem.set_u32(object + 0xc, archive);
        e.mem.set_u32(object + 0x10, section);
        let ok = Rc::new(Cell::new(true));
        for (name, slot) in [
            ("enter", ENTER_CRITICAL_SECTION),
            ("leave", LEAVE_CRITICAL_SECTION),
            ("delete", DELETE_CRITICAL_SECTION),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(slot, move |_, a| {
                seen.borrow_mut().push((name, a.to_vec()));
                Ret::default()
            });
        }
        for (name, function) in [
            ("write16u", ARCHIVE_WRITE_16U),
            ("write32", ARCHIVE_WRITE_32),
            ("write32u", ARCHIVE_WRITE_32U),
            ("write64u", ARCHIVE_WRITE_64U),
            ("writeFloat32", ARCHIVE_WRITE_FLOAT32),
            ("writeRaw", ARCHIVE_WRITE_RAW),
            ("command", ARCHIVE_WRITE_COMMAND),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(function, move |_, a| {
                assert_eq!(a[0], archive);
                seen.borrow_mut().push((name, a[1..].to_vec()));
                Ret::default()
            });
        }
        let seen = Rc::clone(&log);
        let answer = Rc::clone(&ok);
        e.register_double(ARCHIVE_IS_OK, move |e, a| {
            assert_eq!(a[0], archive);
            seen.borrow_mut().push(("isOk", vec![]));
            e.mem.set_u8(a[1], u8::from(answer.get()));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });

        let seen = Rc::clone(&log);
        e.register_double(WRITE_VECTOR, move |e, a| {
            let words = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            seen.borrow_mut().push(("vector", words));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_TRANSFORM, move |e, a| {
            let first = e.mem.u32(a[1]);
            seen.borrow_mut().push(("transform", vec![first]));
            Ret::default()
        });
        e.register_double(STRING_LENGTH, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });

        e.register_double(ELEMENT_SIZE, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_ELEMENT, move |_, a| {
            seen.borrow_mut().push(("element", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONVERT_TRANSFORM, move |e, a| {

            let first = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], first);
            seen.borrow_mut().push(("convert", vec![first]));
            Ret::default()
        });

        e.put_vtable(0x007b_1000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_ARRAY]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x007b_1000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_BLOCK, move |_, a| {
            seen.borrow_mut().push(("free", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            seen.borrow_mut().push(("free array", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            seen.borrow_mut().push(("more", a[2..].to_vec()));
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(data + byte, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let env = Env{log,
            this: object + 8,
            archive,
            section,
            ok,
        };
        let this = env.this;
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_server_debug_display_handler_add_geometry() {
        Diff::new(entry!(0x00dd_9df0, movement_ops::support_99_hk_server_debug_display_handler_add_geometry_instance::hk_server_debug_display_handler_add_geometry(u32, u32, u32, u32, u32, u32) -> u32)).goes_by_address(&[0x00dd_9d70,0x00dd_9da0,0x00d6_07e0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        let log: Log = Rc::default();
        let object = e.mem.alloc(0x20);
        let archive = e.mem.alloc(0x10);
        let section = e.mem.alloc(0x10);
        e.mem.set_u32(object + 0xc, archive);
        e.mem.set_u32(object + 0x10, section);
        let ok = Rc::new(Cell::new(true));
        for (name, slot) in [
            ("enter", ENTER_CRITICAL_SECTION),
            ("leave", LEAVE_CRITICAL_SECTION),
            ("delete", DELETE_CRITICAL_SECTION),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(slot, move |_, a| {
                seen.borrow_mut().push((name, a.to_vec()));
                Ret::default()
            });
        }
        for (name, function) in [
            ("write16u", ARCHIVE_WRITE_16U),
            ("write32", ARCHIVE_WRITE_32),
            ("write32u", ARCHIVE_WRITE_32U),
            ("write64u", ARCHIVE_WRITE_64U),
            ("writeFloat32", ARCHIVE_WRITE_FLOAT32),
            ("writeRaw", ARCHIVE_WRITE_RAW),
            ("command", ARCHIVE_WRITE_COMMAND),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(function, move |_, a| {
                assert_eq!(a[0], archive);
                seen.borrow_mut().push((name, a[1..].to_vec()));
                Ret::default()
            });
        }
        let seen = Rc::clone(&log);
        let answer = Rc::clone(&ok);
        e.register_double(ARCHIVE_IS_OK, move |e, a| {
            assert_eq!(a[0], archive);
            seen.borrow_mut().push(("isOk", vec![]));
            e.mem.set_u8(a[1], u8::from(answer.get()));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });

        let seen = Rc::clone(&log);
        e.register_double(WRITE_VECTOR, move |e, a| {
            let words = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            seen.borrow_mut().push(("vector", words));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_TRANSFORM, move |e, a| {
            let first = e.mem.u32(a[1]);
            seen.borrow_mut().push(("transform", vec![first]));
            Ret::default()
        });
        e.register_double(STRING_LENGTH, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });

        e.register_double(ELEMENT_SIZE, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_ELEMENT, move |_, a| {
            seen.borrow_mut().push(("element", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONVERT_TRANSFORM, move |e, a| {

            let first = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], first);
            seen.borrow_mut().push(("convert", vec![first]));
            Ret::default()
        });

        e.put_vtable(0x007b_1000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_ARRAY]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x007b_1000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_BLOCK, move |_, a| {
            seen.borrow_mut().push(("free", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            seen.borrow_mut().push(("free array", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            seen.borrow_mut().push(("more", a[2..].to_vec()));
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(data + byte, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let env = Env{log,
            this: object + 8,
            archive,
            section,
            ok,
        };
        let section = env.section;
        let array = element_array(e, &[10, 20]);
        let transform = e.mem.alloc(8);
        e.mem.set_u32(transform, 0x7777);

        let _nested = [
            c("enter", &[section]),
            c("write32", &[2]),
            c("element", &[10]),
            c("element", &[20]),
            c("leave", &[section]),
        ];
args![env.this, array, transform, 5, 6, 0].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_server_debug_display_handler_display_triangle() {
        Diff::new(entry!(0x00dd_9fe0, movement_ops::support_99_hk_server_debug_display_handler_add_geometry_instance::hk_server_debug_display_handler_display_triangle(u32, u32, u32, u32, u32, u32, u32) -> u32)).goes_by_address(&[0x00d6_07e0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        let log: Log = Rc::default();
        let object = e.mem.alloc(0x20);
        let archive = e.mem.alloc(0x10);
        let section = e.mem.alloc(0x10);
        e.mem.set_u32(object + 0xc, archive);
        e.mem.set_u32(object + 0x10, section);
        let ok = Rc::new(Cell::new(true));
        for (name, slot) in [
            ("enter", ENTER_CRITICAL_SECTION),
            ("leave", LEAVE_CRITICAL_SECTION),
            ("delete", DELETE_CRITICAL_SECTION),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(slot, move |_, a| {
                seen.borrow_mut().push((name, a.to_vec()));
                Ret::default()
            });
        }
        for (name, function) in [
            ("write16u", ARCHIVE_WRITE_16U),
            ("write32", ARCHIVE_WRITE_32),
            ("write32u", ARCHIVE_WRITE_32U),
            ("write64u", ARCHIVE_WRITE_64U),
            ("writeFloat32", ARCHIVE_WRITE_FLOAT32),
            ("writeRaw", ARCHIVE_WRITE_RAW),
            ("command", ARCHIVE_WRITE_COMMAND),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(function, move |_, a| {
                assert_eq!(a[0], archive);
                seen.borrow_mut().push((name, a[1..].to_vec()));
                Ret::default()
            });
        }
        let seen = Rc::clone(&log);
        let answer = Rc::clone(&ok);
        e.register_double(ARCHIVE_IS_OK, move |e, a| {
            assert_eq!(a[0], archive);
            seen.borrow_mut().push(("isOk", vec![]));
            e.mem.set_u8(a[1], u8::from(answer.get()));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });

        let seen = Rc::clone(&log);
        e.register_double(WRITE_VECTOR, move |e, a| {
            let words = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            seen.borrow_mut().push(("vector", words));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_TRANSFORM, move |e, a| {
            let first = e.mem.u32(a[1]);
            seen.borrow_mut().push(("transform", vec![first]));
            Ret::default()
        });
        e.register_double(STRING_LENGTH, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });

        e.register_double(ELEMENT_SIZE, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_ELEMENT, move |_, a| {
            seen.borrow_mut().push(("element", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONVERT_TRANSFORM, move |e, a| {

            let first = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], first);
            seen.borrow_mut().push(("convert", vec![first]));
            Ret::default()
        });

        e.put_vtable(0x007b_1000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_ARRAY]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x007b_1000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_BLOCK, move |_, a| {
            seen.borrow_mut().push(("free", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            seen.borrow_mut().push(("free array", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            seen.borrow_mut().push(("more", a[2..].to_vec()));
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(data + byte, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let env = Env{log,
            this: object + 8,
            archive,
            section,
            ok,
        };
        let _section = env.section;
        let a = vector(e, [1, 1, 1, 1]);
        let b = vector(e, [2, 2, 2, 2]);
        let cc = vector(e, [3, 3, 3, 3]);
args![env.this, a, b, cc, 0x30, 6, 7].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_server_debug_display_handler_display_text() {
        Diff::new(entry!(0x00dd_a0e0, movement_ops::support_99_hk_server_debug_display_handler_add_geometry_instance::hk_server_debug_display_handler_display_text(u32, u32, u32, u32, u32) -> u32)).goes_by_address(&[0x00cb_10d0,0x00d6_07e0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        let log: Log = Rc::default();
        let object = e.mem.alloc(0x20);
        let archive = e.mem.alloc(0x10);
        let section = e.mem.alloc(0x10);
        e.mem.set_u32(object + 0xc, archive);
        e.mem.set_u32(object + 0x10, section);
        let ok = Rc::new(Cell::new(true));
        for (name, slot) in [
            ("enter", ENTER_CRITICAL_SECTION),
            ("leave", LEAVE_CRITICAL_SECTION),
            ("delete", DELETE_CRITICAL_SECTION),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(slot, move |_, a| {
                seen.borrow_mut().push((name, a.to_vec()));
                Ret::default()
            });
        }
        for (name, function) in [
            ("write16u", ARCHIVE_WRITE_16U),
            ("write32", ARCHIVE_WRITE_32),
            ("write32u", ARCHIVE_WRITE_32U),
            ("write64u", ARCHIVE_WRITE_64U),
            ("writeFloat32", ARCHIVE_WRITE_FLOAT32),
            ("writeRaw", ARCHIVE_WRITE_RAW),
            ("command", ARCHIVE_WRITE_COMMAND),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(function, move |_, a| {
                assert_eq!(a[0], archive);
                seen.borrow_mut().push((name, a[1..].to_vec()));
                Ret::default()
            });
        }
        let seen = Rc::clone(&log);
        let answer = Rc::clone(&ok);
        e.register_double(ARCHIVE_IS_OK, move |e, a| {
            assert_eq!(a[0], archive);
            seen.borrow_mut().push(("isOk", vec![]));
            e.mem.set_u8(a[1], u8::from(answer.get()));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });

        let seen = Rc::clone(&log);
        e.register_double(WRITE_VECTOR, move |e, a| {
            let words = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            seen.borrow_mut().push(("vector", words));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_TRANSFORM, move |e, a| {
            let first = e.mem.u32(a[1]);
            seen.borrow_mut().push(("transform", vec![first]));
            Ret::default()
        });
        e.register_double(STRING_LENGTH, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });

        e.register_double(ELEMENT_SIZE, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_ELEMENT, move |_, a| {
            seen.borrow_mut().push(("element", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONVERT_TRANSFORM, move |e, a| {

            let first = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], first);
            seen.borrow_mut().push(("convert", vec![first]));
            Ret::default()
        });

        e.put_vtable(0x007b_1000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_ARRAY]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x007b_1000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_BLOCK, move |_, a| {
            seen.borrow_mut().push(("free", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            seen.borrow_mut().push(("free array", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            seen.borrow_mut().push(("more", a[2..].to_vec()));
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(data + byte, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let env = Env{log,
            this: object + 8,
            archive,
            section,
            ok,
        };
        let _section = env.section;
        let abc = text(e, b"abc");
args![env.this, abc, 1, 2, 3].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_server_debug_display_handler_display3d_text() {
        Diff::new(entry!(0x00dd_a1a0, movement_ops::support_99_hk_server_debug_display_handler_add_geometry_instance::hk_server_debug_display_handler_display3d_text(u32, u32, u32, u32, u32, u32) -> u32)).goes_by_address(&[0x00cb_10d0,0x00d6_07e0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        let log: Log = Rc::default();
        let object = e.mem.alloc(0x20);
        let archive = e.mem.alloc(0x10);
        let section = e.mem.alloc(0x10);
        e.mem.set_u32(object + 0xc, archive);
        e.mem.set_u32(object + 0x10, section);
        let ok = Rc::new(Cell::new(true));
        for (name, slot) in [
            ("enter", ENTER_CRITICAL_SECTION),
            ("leave", LEAVE_CRITICAL_SECTION),
            ("delete", DELETE_CRITICAL_SECTION),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(slot, move |_, a| {
                seen.borrow_mut().push((name, a.to_vec()));
                Ret::default()
            });
        }
        for (name, function) in [
            ("write16u", ARCHIVE_WRITE_16U),
            ("write32", ARCHIVE_WRITE_32),
            ("write32u", ARCHIVE_WRITE_32U),
            ("write64u", ARCHIVE_WRITE_64U),
            ("writeFloat32", ARCHIVE_WRITE_FLOAT32),
            ("writeRaw", ARCHIVE_WRITE_RAW),
            ("command", ARCHIVE_WRITE_COMMAND),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(function, move |_, a| {
                assert_eq!(a[0], archive);
                seen.borrow_mut().push((name, a[1..].to_vec()));
                Ret::default()
            });
        }
        let seen = Rc::clone(&log);
        let answer = Rc::clone(&ok);
        e.register_double(ARCHIVE_IS_OK, move |e, a| {
            assert_eq!(a[0], archive);
            seen.borrow_mut().push(("isOk", vec![]));
            e.mem.set_u8(a[1], u8::from(answer.get()));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });

        let seen = Rc::clone(&log);
        e.register_double(WRITE_VECTOR, move |e, a| {
            let words = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            seen.borrow_mut().push(("vector", words));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_TRANSFORM, move |e, a| {
            let first = e.mem.u32(a[1]);
            seen.borrow_mut().push(("transform", vec![first]));
            Ret::default()
        });
        e.register_double(STRING_LENGTH, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });

        e.register_double(ELEMENT_SIZE, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_ELEMENT, move |_, a| {
            seen.borrow_mut().push(("element", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONVERT_TRANSFORM, move |e, a| {

            let first = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], first);
            seen.borrow_mut().push(("convert", vec![first]));
            Ret::default()
        });

        e.put_vtable(0x007b_1000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_ARRAY]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x007b_1000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_BLOCK, move |_, a| {
            seen.borrow_mut().push(("free", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            seen.borrow_mut().push(("free array", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            seen.borrow_mut().push(("more", a[2..].to_vec()));
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(data + byte, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let env = Env{log,
            this: object + 8,
            archive,
            section,
            ok,
        };
        let _section = env.section;
        let abc = text(e, b"ab");
        let position = e.mem.alloc(16);
        for (i, bits) in [1.0f32.to_bits(), 0x7f80_0002, 3.0f32.to_bits()]
            .into_iter()
            .enumerate()
        {
            e.mem.set_u32(position + 4 * i as u32, bits);
        }
args![env.this, abc, position, 7, 8, 9].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_server_debug_display_handler_update_behavior() {
        Diff::new(entry!(0x00dd_a340, movement_ops::support_99_hk_server_debug_display_handler_add_geometry_instance::hk_server_debug_display_handler_update_behavior(u32, u32, u32, u32, u32, u32, u32, u32, u32) -> u32)).goes_by_address(&[0x00cb_10d0,0x00c8_5750,0x00c9_0940,0x00ce_5300,0x00d6_07e0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        let log: Log = Rc::default();
        let object = e.mem.alloc(0x20);
        let archive = e.mem.alloc(0x10);
        let section = e.mem.alloc(0x10);
        e.mem.set_u32(object + 0xc, archive);
        e.mem.set_u32(object + 0x10, section);
        let ok = Rc::new(Cell::new(true));
        for (name, slot) in [
            ("enter", ENTER_CRITICAL_SECTION),
            ("leave", LEAVE_CRITICAL_SECTION),
            ("delete", DELETE_CRITICAL_SECTION),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(slot, move |_, a| {
                seen.borrow_mut().push((name, a.to_vec()));
                Ret::default()
            });
        }
        for (name, function) in [
            ("write16u", ARCHIVE_WRITE_16U),
            ("write32", ARCHIVE_WRITE_32),
            ("write32u", ARCHIVE_WRITE_32U),
            ("write64u", ARCHIVE_WRITE_64U),
            ("writeFloat32", ARCHIVE_WRITE_FLOAT32),
            ("writeRaw", ARCHIVE_WRITE_RAW),
            ("command", ARCHIVE_WRITE_COMMAND),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(function, move |_, a| {
                assert_eq!(a[0], archive);
                seen.borrow_mut().push((name, a[1..].to_vec()));
                Ret::default()
            });
        }
        let seen = Rc::clone(&log);
        let answer = Rc::clone(&ok);
        e.register_double(ARCHIVE_IS_OK, move |e, a| {
            assert_eq!(a[0], archive);
            seen.borrow_mut().push(("isOk", vec![]));
            e.mem.set_u8(a[1], u8::from(answer.get()));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });

        let seen = Rc::clone(&log);
        e.register_double(WRITE_VECTOR, move |e, a| {
            let words = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            seen.borrow_mut().push(("vector", words));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_TRANSFORM, move |e, a| {
            let first = e.mem.u32(a[1]);
            seen.borrow_mut().push(("transform", vec![first]));
            Ret::default()
        });
        e.register_double(STRING_LENGTH, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });

        e.register_double(ELEMENT_SIZE, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_ELEMENT, move |_, a| {
            seen.borrow_mut().push(("element", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONVERT_TRANSFORM, move |e, a| {

            let first = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], first);
            seen.borrow_mut().push(("convert", vec![first]));
            Ret::default()
        });

        e.put_vtable(0x007b_1000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_ARRAY]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x007b_1000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_BLOCK, move |_, a| {
            seen.borrow_mut().push(("free", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            seen.borrow_mut().push(("free array", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            seen.borrow_mut().push(("more", a[2..].to_vec()));
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(data + byte, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let env = Env{log,
            this: object + 8,
            archive,
            section,
            ok,
        };
        let _section = env.section;
        let a = element_array(e, &[1, 2]);
        let b = element_array(e, &[3, 4]);
        let cc = element_array(e, &[5]);

        let d_data = vector(e, [21, 22, 23, 24]);
        let d = e.mem.alloc(16);
        e.mem.set_u32(d, d_data);
        e.mem.set_u32(d + 4, 1);
        let hi = text(e, b"hi");
        let texts = element_array(e, &[hi, 0]);
        let f = element_array(e, &[7]);
        let g = element_array(e, &[]);
        let record = e.mem.alloc(0x30);
        e.mem.set_u32(record, 0x5151);
        let h = e.mem.alloc(16);
        e.mem.set_u32(h, record);
        e.mem.set_u32(h + 4, 1);
args![env.this, a, b, cc, d, texts, f, g, h].to_vec()
}).run().assert_same();
    }
}

mod hkaanimation {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::movement_ops;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const NO_WRAP: u32 = 0x0104_e140;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const STRING_ASSIGN: u32 = 0x00cb_0c30;
    const STRING_COPY_CONSTRUCT: u32 = 0x00cb_0bd0;
    const STRING_DESTRUCT: u32 = 0x00cb_0c00;
    const TRACK_COPY_CONSTRUCT: u32 = 0x00e4_e420;
    const TRACK_DESTRUCT: u32 = 0x00df_b5a0;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    type Log = crate::Observations<(u32, Vec<u32>)>;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Setup<'a> {
        e: &'a mut Engine,
        log: Log,
        alloc: u32,
    }
    fn p(address: u32) -> Ptr {
        Ptr::new(address)
    }
    fn source_animation(s: &mut Setup, tracks: &[&[f32]]) -> u32 {
        let source = animation(s.e, 4.5, tracks);
        s.e.mem.set_u32(source + 8, 0x1111);
        s.e.mem.set_u32(source + 0x10, 7);
        s.e.mem.set_u32(source + 0x14, 3);
        source
    }
    fn animation(e: &mut Engine, duration: f32, tracks: &[&[f32]]) -> u32 {
        let this = e.mem.alloc(0x40);
        let array = e.mem.alloc(0x10 * tracks.len() as u32 + 0x10);
        for (index, times) in tracks.iter().enumerate() {
            fill_track(e, array + 0x10 * index as u32, times);
        }
        e.mem.set_f32(this + 0xc, duration);
        e.mem.set_u32(this + 0x1c, array);
        e.mem.set_u32(this + 0x20, tracks.len() as u32);
        this
    }
    fn fill_track(e: &mut Engine, track: u32, times: &[f32]) {
        let data = e.mem.alloc(8 * times.len() as u32 + 8);
        for (index, time) in times.iter().enumerate() {
            e.mem.set_f32(data + 8 * index as u32, *time);
            e.mem
                .set_u32(data + 8 * index as u32 + 4, 0x7000 + index as u32);
        }
        e.mem.set_u32(track + 4, data);
        e.mem.set_u32(track + 8, times.len() as u32);
        e.mem.set_u32(track + 0xc, times.len() as u32);
    }
    fn annotation_track(e: &mut Engine, name: u32, times: &[f32]) -> u32 {
        let track = e.mem.alloc(0x10);
        e.mem.set_u32(track, name);
        fill_track(e, track, times);
        track
    }
    #[test]
    fn hka_animation_hka_animation() {
        Diff::new(entry!(0x00e2_f500, movement_ops::hkaanimation::hka_animation_hka_animation(Ptr, Ptr) -> Ptr)).goes_by_address(&[0x00c8_5750,0x00c9_08c0,0x00e4_e420]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f64(NO_WRAP, -3.0e38);
        let log: Log = Rc::default();
        let alloc = e.mem.alloc(0x10);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, alloc);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        for address in [
            ADD_REFERENCE,
            REMOVE_REFERENCE,
            TRACK_DESTRUCT,
            TRACK_COPY_CONSTRUCT,
            STRING_ASSIGN,
            STRING_DESTRUCT,
            STRING_COPY_CONSTRUCT,
        ] {
            let log = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        let reserve_log = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            reserve_log.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));

            let (array, capacity, element) = (a[1], a[2], a[3]);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            let size = e.mem.u32(array + 4);
            if old != 0 {
                for at in 0..size * element {
                    let byte = e.mem.u8(old + at);
                    e.mem.set_u8(data + at, byte);
                }
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let mut s = Setup { e, log, alloc };
        let source = source_animation(&mut s, &[&[1.0], &[2.0, 3.0]]);
        s.e.mem.set_u32(source + 0x18, 0x5000);
        let this = s.e.mem.alloc(0x40);
args![p(this), p(source)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn track_assign_into_an_empty_track_constructs_every_annotation() {
        Diff::new(entry!(0x00e2_f680, movement_ops::hkaanimation::track_assign_into_an_empty_track_constructs_every_annotation(Ptr, Ptr) -> Ptr)).goes_by_address(&[0x00c8_5750,0x00c9_08c0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f64(NO_WRAP, -3.0e38);
        let log: Log = Rc::default();
        let alloc = e.mem.alloc(0x10);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, alloc);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        for address in [
            ADD_REFERENCE,
            REMOVE_REFERENCE,
            TRACK_DESTRUCT,
            TRACK_COPY_CONSTRUCT,
            STRING_ASSIGN,
            STRING_DESTRUCT,
            STRING_COPY_CONSTRUCT,
        ] {
            let log = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        let reserve_log = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            reserve_log.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));

            let (array, capacity, element) = (a[1], a[2], a[3]);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            let size = e.mem.u32(array + 4);
            if old != 0 {
                for at in 0..size * element {
                    let byte = e.mem.u8(old + at);
                    e.mem.set_u8(data + at, byte);
                }
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let s = Setup { e, log, alloc };
        let source = annotation_track(s.e, 0x6001, &[1.0, 2.0]);
        let this = annotation_track(s.e, 0x6002, &[]);
        s.e.mem.set_u32(this + 4, 0);
        s.e.mem.set_u32(this + 0xc, 0x8000_0000);
args![p(this), p(source)].to_vec()
}).run().assert_same();
    }
}

mod hkpgravitygun {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::movement_ops;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ABS_MASK: u32 = 0x0101_7d10;
    const ACTIVATE: u32 = 0x00c9_c1d0;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const ARRAY_GROW: u32 = 0x00c9_0940;
    const BASE_CONSTRUCT: u32 = 0x00e4_6660;
    const BASE_CONSTRUCT_FLAGGED: u32 = 0x00e4_66a0;
    const BASE_DESTRUCT: u32 = 0x00e4_66e0;
    const BLEND: u32 = 0x0103_0ff0;
    const CAST_RAY: u32 = 0x00c9_1f70;
    const DEFAULT_SCORE: u32 = 0x0102_1f44;
    const FOUR_TENTHS: u32 = 0x0102_90c0;
    const GET_MASS: u32 = 0x00c8_6430;
    const HALF_DOUBLE: u32 = 0x0101_1588;
    const HUNDRED: u32 = 0x0101_7a40;
    const HUNDREDTH: u32 = 0x0101_6408;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const ONE: u32 = 0x0101_2070;
    const ONES: u32 = 0x010e_c7f0;
    const RELEASE_REFERENCE: u32 = 0x00c9_05b0;
    const SET_BODY_FLOAT: u32 = 0x00ca_88e0;
    const SET_LINEAR_VELOCITY: u32 = 0x0056_16d0;
    const SET_TRANSFORMED_INVERSE_POS: u32 = 0x00c7_f690;
    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;
    const STRING_ASSIGN: u32 = 0x00cb_0c10;
    const TENTH: u32 = 0x0101_ffa0;
    const TOLERANCE: u32 = 0x0101_7d00;
    fn copy_words(e: &mut Engine, from: u32, to: u32, words: u32) {
        for word in 0..words {
            let value = e.mem.u32(from.wrapping_add(4 * word));
            e.mem.set_u32(to.wrapping_add(4 * word), value);
        }
    }
    const ALLOCATOR: u32 = 0x00f4_0000;
    type Heard = crate::Observations<(Option<[f32; 4]>, Option<[f32; 4]>)>;
    const LISTENER: u32 = 0x00f6_0000;
    const MOTION: u32 = 0x00f5_0000;
    type Rays = crate::Observations<(Vec<f32>, Vec<u32>)>;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Rig<'a> {
        e: &'a mut Engine,
        log: Log,
        vectors: Vectors,
        heard: Heard,
        rays: Rays,
        hit: Rc<Cell<u32>>,
        mass: Rc<Cell<f64>>,
        motion: u32,
        listener: u32,
        allocator: u32,
        router: u32,
    }
    type Vectors = crate::Observations<(u32, u32, [f32; 4])>;
    fn body(r: &mut Rig, position: [f32; 4]) -> u32 {
        let b = r.e.mem.alloc(0x200);
        r.e.mem.set_u32(b + 0xe0, r.motion);
        store_vec(r.e, b + 0x140, position);
        b
    }
    fn gun(r: &mut Rig, held: &[u32]) -> u32 {
        let g = r.e.mem.alloc(0x80);
        r.e.mem.set_f32(g + 0x30, 100.0);
        r.e.mem.set_f32(g + 0x34, 50.0);
        r.e.mem.set_f32(g + 0x38, 10.0);
        r.e.mem.set_f32(g + 0x3c, 20.0);
        r.e.mem.set_u32(g + 0x2c, 10);
        store_vec(r.e, g + 0x40, [2.5, 0.6, 0.0, 0.0]);
        store_vec(r.e, g + 0x50, [0.0, 1.0, 0.0, 0.0]);
        let array = r.e.mem.alloc(0x40);
        for (index, body) in held.iter().enumerate() {
            r.e.mem.set_u32(array + 4 * index as u32, *body);
        }
        r.e.mem.set_u32(g + 0x20, array);
        r.e.mem.set_u32(g + 0x24, held.len() as u32);
        r.e.mem.set_u32(g + 0x28, 8);
        let listeners = r.e.mem.alloc(8);
        r.e.mem.set_u32(listeners, r.listener);
        r.e.mem.set_u32(listeners + 4, r.listener);
        r.e.mem.set_u32(g + 0x14, listeners);
        r.e.mem.set_u32(g + 0x18, 2);
        g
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
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }
    fn read_vec(e: &Engine, address: u32) -> Option<[f32; 4]> {
        (address != 0).then(|| load_vec(e, address))
    }
    fn transform(r: &mut Rig, direction: [f32; 4], origin: [f32; 4]) -> u32 {
        let t = r.e.mem.alloc(0x40);
        store_vec(r.e, t, direction);
        store_vec(r.e, t + 0x30, origin);
        t
    }
    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    pub(crate) fn load_vec(e: &Engine, address: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(address + 4 * lane as u32))
    }
    pub(crate) type Vec4 = [f32; 4];
    pub(crate) fn store_vec(e: &mut Engine, address: u32, vector: Vec4) {
        for (lane, value) in vector.into_iter().enumerate() {
            e.mem.set_f32(address + 4 * lane as u32, value);
        }
    }
    fn world(r: &mut Rig, first: &[u32], second: &[u32]) -> u32 {
        let w = r.e.mem.alloc(0x40);
        for (header, bodies) in [(w + 0x28, first), (w + 0x34, second)] {
            if bodies.is_empty() {
                continue;
            }
            let array = r.e.mem.alloc(4 * bodies.len() as u32);
            for (index, body) in bodies.iter().enumerate() {
                r.e.mem.set_u32(array + 4 * index as u32, *body);
            }
            let object = r.e.mem.alloc(0x60);
            r.e.mem.set_u32(object + 0x48, array);
            r.e.mem.set_u32(object + 0x4c, bodies.len() as u32);
            let objects = r.e.mem.alloc(4);
            r.e.mem.set_u32(objects, object);
            r.e.mem.set_u32(header, objects);
            r.e.mem.set_u32(header + 4, 1);
        }
        w
    }
    #[test]
    fn step_targets_move_a_held_body_toward_its_slot() {
        Diff::new(entry!(
            0x00e4_5c90,
            movement_ops::hkpgravitygun::step_targets_move_a_held_body_toward_its_slot(
                Ptr, f32, Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00c7_f640, 0x00c9_c1d0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            for (address, value) in [
                (DEFAULT_SCORE, 0.35f32),
                (TOLERANCE, 0.001),
                (BLEND, 0.8),
                (0x0102_226c, 200.0),
                (0x0101_b268, 50.0),
                (0x0101_6410, 100.0),
                (0x0101_84f4, 2.5),
                (0x0101_8180, 0.6),
                (0x0101_2068, 1.0),
            ] {
                e.mem.set_f32(address, value);
            }
            for (address, value) in [
                (TENTH, 0.1f64),
                (ONE, 1.0),
                (HALF_DOUBLE, 0.5),
                (HUNDRED, 100.0),
                (HUNDREDTH, 0.01),
                (FOUR_TENTHS, 0.4),
            ] {
                e.mem.set_f64(address, value);
            }
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
            }
            for address in [SET_TRANSFORMED_POS, SET_TRANSFORMED_INVERSE_POS] {
                let log = Rc::clone(&log);
                e.register_double(address, move |e, a| {
                    log.borrow_mut().push((address, a.to_vec()));
                    copy_words(e, a[2], a[0], 4);
                    Ret::default()
                });
            }
            let mass = Rc::new(Cell::new(1.0f64));
            let hit = Rc::new(Cell::new(0u32));
            {
                let (log, mass) = (Rc::clone(&log), Rc::clone(&mass));
                e.register_double(GET_MASS, move |_, a| {
                    log.borrow_mut().push((GET_MASS, a.to_vec()));
                    Ret {
                        st0: mass.get(),
                        ..Ret::default()
                    }
                });
            }
            let rays: Rays = Rc::default();
            {
                let (log, rays, hit) = (Rc::clone(&log), Rc::clone(&rays), Rc::clone(&hit));
                e.register_double(CAST_RAY, move |e, a| {
                    log.borrow_mut().push((CAST_RAY, a.to_vec()));
                    let floats = (0..8).map(|i| e.mem.f32(a[1] + 4 * i)).collect();
                    let words = [0u32, 4, 0x20, 0x24, 0x30, 0x50]
                        .iter()
                        .map(|offset| e.mem.u32(a[2] + offset))
                        .collect();
                    rays.borrow_mut().push((floats, words));
                    e.mem.set_u32(a[2] + 0x60, hit.get());
                    Ret::default()
                });
            }
            let vectors: Vectors = Rc::default();
            let motion = e.mem.alloc(0x50);
            for slot in [0x40, 0x44, 0x4c] {
                e.mem.set_u32(motion + slot, MOTION + slot);
            }
            for address in [
                SET_LINEAR_VELOCITY,
                MOTION + 0x40,
                MOTION + 0x44,
                MOTION + 0x4c,
            ] {
                let vectors = Rc::clone(&vectors);
                e.register_double(address, move |e, a| {
                    vectors
                        .borrow_mut()
                        .push((address, a[0], load_vec(e, a[1])));
                    Ret::default()
                });
            }
            let heard: Heard = Rc::default();
            let listener_vtable = e.mem.alloc(0x40);
            e.mem.set_u32(listener_vtable + 0x14, LISTENER + 0x14);
            {
                let heard = Rc::clone(&heard);
                e.register_double(LISTENER + 0x14, move |e, a| {
                    heard
                        .borrow_mut()
                        .push((read_vec(e, a[1]), read_vec(e, a[2])));
                    Ret::default()
                });
            }
            let listener = e.mem.alloc(8);
            e.mem.set_u32(listener, listener_vtable);
            for address in [
                ACTIVATE,
                ADD_REFERENCE,
                RELEASE_REFERENCE,
                SET_BODY_FLOAT,
                BASE_CONSTRUCT,
                BASE_CONSTRUCT_FLAGGED,
                BASE_DESTRUCT,
                STRING_ASSIGN,
            ] {
                log_double(e, &log, address, 0);
            }
            {
                let log = Rc::clone(&log);
                e.register_double(ARRAY_GROW, move |e, a| {
                    log.borrow_mut().push((ARRAY_GROW, a.to_vec()));
                    let (list, old) = (a[1], e.mem.u32(a[1]));
                    let size = e.mem.u32(list + 4);
                    let block = e.mem.alloc(0x40);
                    copy_words(e, old, block, size);
                    e.mem.set_u32(list, block);
                    e.mem.set_u32(list + 8, 0x10);
                    Ret::default()
                });
            }
            let allocator = logging_object(e, &log, ALLOCATOR);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            {
                let log = Rc::clone(&log);
                e.register_double(MEMORY_ROUTER, move |_, a| {
                    log.borrow_mut().push((MEMORY_ROUTER, a.to_vec()));
                    Ret {
                        eax: router,
                        ..Ret::default()
                    }
                });
            }
            let mut r = Rig {
                e,
                log,
                vectors,
                heard,
                rays,
                hit,
                mass,
                motion,
                listener,
                allocator,
                router,
            };
            let b = body(&mut r, [1.0, 1.0, 1.0, 0.0]);
            let c = body(&mut r, [0.0, 3.0, 0.0, 0.0]);
            store_vec(r.e, c + 0x1b0, [1.0, 1.0, 1.0, 0.0]);
            let player = body(&mut r, [0.0; 4]);
            store_vec(r.e, player + 0x1b0, [10.0, 0.0, 0.0, 0.0]);
            let t = transform(&mut r, [0.0; 4], [0.0; 4]);
            let g = gun(&mut r, &[b, c]);
            args![
                Ptr::<()>::new(g),
                0.5,
                Ptr::<()>::new(t),
                Ptr::<()>::new(player)
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn release_slot_removes_a_held_body_and_scales_its_float() {
        Diff::new(entry!(0x00e4_5e60, movement_ops::hkpgravitygun::release_slot_removes_a_held_body_and_scales_its_float(Ptr, i32) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        for (address, value) in [
            (DEFAULT_SCORE, 0.35f32),
            (TOLERANCE, 0.001),
            (BLEND, 0.8),
            (0x0102_226c, 200.0),
            (0x0101_b268, 50.0),
            (0x0101_6410, 100.0),
            (0x0101_84f4, 2.5),
            (0x0101_8180, 0.6),
            (0x0101_2068, 1.0),
        ] {
            e.mem.set_f32(address, value);
        }
        for (address, value) in [
            (TENTH, 0.1f64),
            (ONE, 1.0),
            (HALF_DOUBLE, 0.5),
            (HUNDRED, 100.0),
            (HUNDREDTH, 0.01),
            (FOUR_TENTHS, 0.4),
        ] {
            e.mem.set_f64(address, value);
        }
        for lane in 0..4 {
            e.mem.set_f32(ONES + 4 * lane, 1.0);
            e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
        }
        for address in [SET_TRANSFORMED_POS, SET_TRANSFORMED_INVERSE_POS] {
            let log = Rc::clone(&log);
            e.register_double(address, move |e, a| {
                log.borrow_mut().push((address, a.to_vec()));
                copy_words(e, a[2], a[0], 4);
                Ret::default()
            });
        }
        let mass = Rc::new(Cell::new(1.0f64));
        let hit = Rc::new(Cell::new(0u32));
        {
            let (log, mass) = (Rc::clone(&log), Rc::clone(&mass));
            e.register_double(GET_MASS, move |_, a| {
                log.borrow_mut().push((GET_MASS, a.to_vec()));
                Ret {
                    st0: mass.get(),
                    ..Ret::default()
                }
            });
        }
        let rays: Rays = Rc::default();
        {
            let (log, rays, hit) = (Rc::clone(&log), Rc::clone(&rays), Rc::clone(&hit));
            e.register_double(CAST_RAY, move |e, a| {
                log.borrow_mut().push((CAST_RAY, a.to_vec()));
                let floats = (0..8).map(|i| e.mem.f32(a[1] + 4 * i)).collect();
                let words = [0u32, 4, 0x20, 0x24, 0x30, 0x50]
                    .iter()
                    .map(|offset| e.mem.u32(a[2] + offset))
                    .collect();
                rays.borrow_mut().push((floats, words));
                e.mem.set_u32(a[2] + 0x60, hit.get());
                Ret::default()
            });
        }
        let vectors: Vectors = Rc::default();
        let motion = e.mem.alloc(0x50);
        for slot in [0x40, 0x44, 0x4c] {
            e.mem.set_u32(motion + slot, MOTION + slot);
        }
        for address in [
            SET_LINEAR_VELOCITY,
            MOTION + 0x40,
            MOTION + 0x44,
            MOTION + 0x4c,
        ] {
            let vectors = Rc::clone(&vectors);
            e.register_double(address, move |e, a| {
                vectors
                    .borrow_mut()
                    .push((address, a[0], load_vec(e, a[1])));
                Ret::default()
            });
        }
        let heard: Heard = Rc::default();
        let listener_vtable = e.mem.alloc(0x40);
        e.mem.set_u32(listener_vtable + 0x14, LISTENER + 0x14);
        {
            let heard = Rc::clone(&heard);
            e.register_double(LISTENER + 0x14, move |e, a| {
                heard
                    .borrow_mut()
                    .push((read_vec(e, a[1]), read_vec(e, a[2])));
                Ret::default()
            });
        }
        let listener = e.mem.alloc(8);
        e.mem.set_u32(listener, listener_vtable);
        for address in [
            ACTIVATE,
            ADD_REFERENCE,
            RELEASE_REFERENCE,
            SET_BODY_FLOAT,
            BASE_CONSTRUCT,
            BASE_CONSTRUCT_FLAGGED,
            BASE_DESTRUCT,
            STRING_ASSIGN,
        ] {
            log_double(e, &log, address, 0);
        }
        {
            let log = Rc::clone(&log);
            e.register_double(ARRAY_GROW, move |e, a| {
                log.borrow_mut().push((ARRAY_GROW, a.to_vec()));
                let (list, old) = (a[1], e.mem.u32(a[1]));
                let size = e.mem.u32(list + 4);
                let block = e.mem.alloc(0x40);
                copy_words(e, old, block, size);
                e.mem.set_u32(list, block);
                e.mem.set_u32(list + 8, 0x10);
                Ret::default()
            });
        }
        let allocator = logging_object(e, &log, ALLOCATOR);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        {
            let log = Rc::clone(&log);
            e.register_double(MEMORY_ROUTER, move |_, a| {
                log.borrow_mut().push((MEMORY_ROUTER, a.to_vec()));
                Ret {
                    eax: router,
                    ..Ret::default()
                }
            });
        }
        let mut r = Rig { e, log,
            vectors,
            heard,
            rays,
            hit,
            mass,
            motion,
            listener,
            allocator,
            router,
        };
        let (a, b, c) = (
            body(&mut r, [0.0; 4]),
            body(&mut r, [0.0; 4]),
            body(&mut r, [0.0; 4]),
        );
        r.e.mem.set_f32(b + 0x1ac, 3.0);
        let g = gun(&mut r, &[a, b, c]);
args![Ptr::<()>::new(g), 1].to_vec()
}).run().assert_same();
    }

    #[test]
    fn gravity_gun_push() {
        Diff::new(entry!(
            0x00e4_5ee0,
            movement_ops::hkpgravitygun::gravity_gun_push(Ptr, Ptr, Ptr, Ptr)
        ))
        .goes_by_address(&[0x00e4_5e60, 0x0056_16d0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            for (address, value) in [
                (DEFAULT_SCORE, 0.35f32),
                (TOLERANCE, 0.001),
                (BLEND, 0.8),
                (0x0102_226c, 200.0),
                (0x0101_b268, 50.0),
                (0x0101_6410, 100.0),
                (0x0101_84f4, 2.5),
                (0x0101_8180, 0.6),
                (0x0101_2068, 1.0),
            ] {
                e.mem.set_f32(address, value);
            }
            for (address, value) in [
                (TENTH, 0.1f64),
                (ONE, 1.0),
                (HALF_DOUBLE, 0.5),
                (HUNDRED, 100.0),
                (HUNDREDTH, 0.01),
                (FOUR_TENTHS, 0.4),
            ] {
                e.mem.set_f64(address, value);
            }
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
            }
            for address in [SET_TRANSFORMED_POS, SET_TRANSFORMED_INVERSE_POS] {
                let log = Rc::clone(&log);
                e.register_double(address, move |e, a| {
                    log.borrow_mut().push((address, a.to_vec()));
                    copy_words(e, a[2], a[0], 4);
                    Ret::default()
                });
            }
            let mass = Rc::new(Cell::new(1.0f64));
            let hit = Rc::new(Cell::new(0u32));
            {
                let (log, mass) = (Rc::clone(&log), Rc::clone(&mass));
                e.register_double(GET_MASS, move |_, a| {
                    log.borrow_mut().push((GET_MASS, a.to_vec()));
                    Ret {
                        st0: mass.get(),
                        ..Ret::default()
                    }
                });
            }
            let rays: Rays = Rc::default();
            {
                let (log, rays, hit) = (Rc::clone(&log), Rc::clone(&rays), Rc::clone(&hit));
                e.register_double(CAST_RAY, move |e, a| {
                    log.borrow_mut().push((CAST_RAY, a.to_vec()));
                    let floats = (0..8).map(|i| e.mem.f32(a[1] + 4 * i)).collect();
                    let words = [0u32, 4, 0x20, 0x24, 0x30, 0x50]
                        .iter()
                        .map(|offset| e.mem.u32(a[2] + offset))
                        .collect();
                    rays.borrow_mut().push((floats, words));
                    e.mem.set_u32(a[2] + 0x60, hit.get());
                    Ret::default()
                });
            }
            let vectors: Vectors = Rc::default();
            let motion = e.mem.alloc(0x50);
            for slot in [0x40, 0x44, 0x4c] {
                e.mem.set_u32(motion + slot, MOTION + slot);
            }
            for address in [
                SET_LINEAR_VELOCITY,
                MOTION + 0x40,
                MOTION + 0x44,
                MOTION + 0x4c,
            ] {
                let vectors = Rc::clone(&vectors);
                e.register_double(address, move |e, a| {
                    vectors
                        .borrow_mut()
                        .push((address, a[0], load_vec(e, a[1])));
                    Ret::default()
                });
            }
            let heard: Heard = Rc::default();
            let listener_vtable = e.mem.alloc(0x40);
            e.mem.set_u32(listener_vtable + 0x14, LISTENER + 0x14);
            {
                let heard = Rc::clone(&heard);
                e.register_double(LISTENER + 0x14, move |e, a| {
                    heard
                        .borrow_mut()
                        .push((read_vec(e, a[1]), read_vec(e, a[2])));
                    Ret::default()
                });
            }
            let listener = e.mem.alloc(8);
            e.mem.set_u32(listener, listener_vtable);
            for address in [
                ACTIVATE,
                ADD_REFERENCE,
                RELEASE_REFERENCE,
                SET_BODY_FLOAT,
                BASE_CONSTRUCT,
                BASE_CONSTRUCT_FLAGGED,
                BASE_DESTRUCT,
                STRING_ASSIGN,
            ] {
                log_double(e, &log, address, 0);
            }
            {
                let log = Rc::clone(&log);
                e.register_double(ARRAY_GROW, move |e, a| {
                    log.borrow_mut().push((ARRAY_GROW, a.to_vec()));
                    let (list, old) = (a[1], e.mem.u32(a[1]));
                    let size = e.mem.u32(list + 4);
                    let block = e.mem.alloc(0x40);
                    copy_words(e, old, block, size);
                    e.mem.set_u32(list, block);
                    e.mem.set_u32(list + 8, 0x10);
                    Ret::default()
                });
            }
            let allocator = logging_object(e, &log, ALLOCATOR);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            {
                let log = Rc::clone(&log);
                e.register_double(MEMORY_ROUTER, move |_, a| {
                    log.borrow_mut().push((MEMORY_ROUTER, a.to_vec()));
                    Ret {
                        eax: router,
                        ..Ret::default()
                    }
                });
            }
            let mut r = Rig {
                e,
                log,
                vectors,
                heard,
                rays,
                hit,
                mass,
                motion,
                listener,
                allocator,
                router,
            };
            let a = body(&mut r, [0.0; 4]);
            let player = body(&mut r, [0.0; 4]);
            store_vec(r.e, player + 0x1b0, [1.0, 2.0, 3.0, 0.0]);
            let t = transform(&mut r, [2.0, 3.0, 4.0, 0.0], [0.0; 4]);
            let g = gun(&mut r, &[a]);
            let w = world(&mut r, &[], &[]);
            let (gun_ptr, t_ptr) = (Ptr::<()>::new(g), Ptr::<()>::new(t));
            args![gun_ptr, t_ptr, Ptr::<()>::new(player), Ptr::<()>::new(w)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn release_first_only_acts_on_a_held_body() {
        Diff::new(entry!(
            0x00e4_5fb0,
            movement_ops::hkpgravitygun::release_first_only_acts_on_a_held_body(Ptr, u32, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            for (address, value) in [
                (DEFAULT_SCORE, 0.35f32),
                (TOLERANCE, 0.001),
                (BLEND, 0.8),
                (0x0102_226c, 200.0),
                (0x0101_b268, 50.0),
                (0x0101_6410, 100.0),
                (0x0101_84f4, 2.5),
                (0x0101_8180, 0.6),
                (0x0101_2068, 1.0),
            ] {
                e.mem.set_f32(address, value);
            }
            for (address, value) in [
                (TENTH, 0.1f64),
                (ONE, 1.0),
                (HALF_DOUBLE, 0.5),
                (HUNDRED, 100.0),
                (HUNDREDTH, 0.01),
                (FOUR_TENTHS, 0.4),
            ] {
                e.mem.set_f64(address, value);
            }
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
            }
            for address in [SET_TRANSFORMED_POS, SET_TRANSFORMED_INVERSE_POS] {
                let log = Rc::clone(&log);
                e.register_double(address, move |e, a| {
                    log.borrow_mut().push((address, a.to_vec()));
                    copy_words(e, a[2], a[0], 4);
                    Ret::default()
                });
            }
            let mass = Rc::new(Cell::new(1.0f64));
            let hit = Rc::new(Cell::new(0u32));
            {
                let (log, mass) = (Rc::clone(&log), Rc::clone(&mass));
                e.register_double(GET_MASS, move |_, a| {
                    log.borrow_mut().push((GET_MASS, a.to_vec()));
                    Ret {
                        st0: mass.get(),
                        ..Ret::default()
                    }
                });
            }
            let rays: Rays = Rc::default();
            {
                let (log, rays, hit) = (Rc::clone(&log), Rc::clone(&rays), Rc::clone(&hit));
                e.register_double(CAST_RAY, move |e, a| {
                    log.borrow_mut().push((CAST_RAY, a.to_vec()));
                    let floats = (0..8).map(|i| e.mem.f32(a[1] + 4 * i)).collect();
                    let words = [0u32, 4, 0x20, 0x24, 0x30, 0x50]
                        .iter()
                        .map(|offset| e.mem.u32(a[2] + offset))
                        .collect();
                    rays.borrow_mut().push((floats, words));
                    e.mem.set_u32(a[2] + 0x60, hit.get());
                    Ret::default()
                });
            }
            let vectors: Vectors = Rc::default();
            let motion = e.mem.alloc(0x50);
            for slot in [0x40, 0x44, 0x4c] {
                e.mem.set_u32(motion + slot, MOTION + slot);
            }
            for address in [
                SET_LINEAR_VELOCITY,
                MOTION + 0x40,
                MOTION + 0x44,
                MOTION + 0x4c,
            ] {
                let vectors = Rc::clone(&vectors);
                e.register_double(address, move |e, a| {
                    vectors
                        .borrow_mut()
                        .push((address, a[0], load_vec(e, a[1])));
                    Ret::default()
                });
            }
            let heard: Heard = Rc::default();
            let listener_vtable = e.mem.alloc(0x40);
            e.mem.set_u32(listener_vtable + 0x14, LISTENER + 0x14);
            {
                let heard = Rc::clone(&heard);
                e.register_double(LISTENER + 0x14, move |e, a| {
                    heard
                        .borrow_mut()
                        .push((read_vec(e, a[1]), read_vec(e, a[2])));
                    Ret::default()
                });
            }
            let listener = e.mem.alloc(8);
            e.mem.set_u32(listener, listener_vtable);
            for address in [
                ACTIVATE,
                ADD_REFERENCE,
                RELEASE_REFERENCE,
                SET_BODY_FLOAT,
                BASE_CONSTRUCT,
                BASE_CONSTRUCT_FLAGGED,
                BASE_DESTRUCT,
                STRING_ASSIGN,
            ] {
                log_double(e, &log, address, 0);
            }
            {
                let log = Rc::clone(&log);
                e.register_double(ARRAY_GROW, move |e, a| {
                    log.borrow_mut().push((ARRAY_GROW, a.to_vec()));
                    let (list, old) = (a[1], e.mem.u32(a[1]));
                    let size = e.mem.u32(list + 4);
                    let block = e.mem.alloc(0x40);
                    copy_words(e, old, block, size);
                    e.mem.set_u32(list, block);
                    e.mem.set_u32(list + 8, 0x10);
                    Ret::default()
                });
            }
            let allocator = logging_object(e, &log, ALLOCATOR);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            {
                let log = Rc::clone(&log);
                e.register_double(MEMORY_ROUTER, move |_, a| {
                    log.borrow_mut().push((MEMORY_ROUTER, a.to_vec()));
                    Ret {
                        eax: router,
                        ..Ret::default()
                    }
                });
            }
            let mut r = Rig {
                e,
                log,
                vectors,
                heard,
                rays,
                hit,
                mass,
                motion,
                listener,
                allocator,
                router,
            };
            let _a = body(&mut r, [0.0; 4]);
            let g = gun(&mut r, &[]);
            args![Ptr::<()>::new(g), 0, 0, 0].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn reset() {
        Diff::new(entry!(
            0x00e4_5fc0,
            movement_ops::hkpgravitygun::reset(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            for (address, value) in [
                (DEFAULT_SCORE, 0.35f32),
                (TOLERANCE, 0.001),
                (BLEND, 0.8),
                (0x0102_226c, 200.0),
                (0x0101_b268, 50.0),
                (0x0101_6410, 100.0),
                (0x0101_84f4, 2.5),
                (0x0101_8180, 0.6),
                (0x0101_2068, 1.0),
            ] {
                e.mem.set_f32(address, value);
            }
            for (address, value) in [
                (TENTH, 0.1f64),
                (ONE, 1.0),
                (HALF_DOUBLE, 0.5),
                (HUNDRED, 100.0),
                (HUNDREDTH, 0.01),
                (FOUR_TENTHS, 0.4),
            ] {
                e.mem.set_f64(address, value);
            }
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
            }
            for address in [SET_TRANSFORMED_POS, SET_TRANSFORMED_INVERSE_POS] {
                let log = Rc::clone(&log);
                e.register_double(address, move |e, a| {
                    log.borrow_mut().push((address, a.to_vec()));
                    copy_words(e, a[2], a[0], 4);
                    Ret::default()
                });
            }
            let mass = Rc::new(Cell::new(1.0f64));
            let hit = Rc::new(Cell::new(0u32));
            {
                let (log, mass) = (Rc::clone(&log), Rc::clone(&mass));
                e.register_double(GET_MASS, move |_, a| {
                    log.borrow_mut().push((GET_MASS, a.to_vec()));
                    Ret {
                        st0: mass.get(),
                        ..Ret::default()
                    }
                });
            }
            let rays: Rays = Rc::default();
            {
                let (log, rays, hit) = (Rc::clone(&log), Rc::clone(&rays), Rc::clone(&hit));
                e.register_double(CAST_RAY, move |e, a| {
                    log.borrow_mut().push((CAST_RAY, a.to_vec()));
                    let floats = (0..8).map(|i| e.mem.f32(a[1] + 4 * i)).collect();
                    let words = [0u32, 4, 0x20, 0x24, 0x30, 0x50]
                        .iter()
                        .map(|offset| e.mem.u32(a[2] + offset))
                        .collect();
                    rays.borrow_mut().push((floats, words));
                    e.mem.set_u32(a[2] + 0x60, hit.get());
                    Ret::default()
                });
            }
            let vectors: Vectors = Rc::default();
            let motion = e.mem.alloc(0x50);
            for slot in [0x40, 0x44, 0x4c] {
                e.mem.set_u32(motion + slot, MOTION + slot);
            }
            for address in [
                SET_LINEAR_VELOCITY,
                MOTION + 0x40,
                MOTION + 0x44,
                MOTION + 0x4c,
            ] {
                let vectors = Rc::clone(&vectors);
                e.register_double(address, move |e, a| {
                    vectors
                        .borrow_mut()
                        .push((address, a[0], load_vec(e, a[1])));
                    Ret::default()
                });
            }
            let heard: Heard = Rc::default();
            let listener_vtable = e.mem.alloc(0x40);
            e.mem.set_u32(listener_vtable + 0x14, LISTENER + 0x14);
            {
                let heard = Rc::clone(&heard);
                e.register_double(LISTENER + 0x14, move |e, a| {
                    heard
                        .borrow_mut()
                        .push((read_vec(e, a[1]), read_vec(e, a[2])));
                    Ret::default()
                });
            }
            let listener = e.mem.alloc(8);
            e.mem.set_u32(listener, listener_vtable);
            for address in [
                ACTIVATE,
                ADD_REFERENCE,
                RELEASE_REFERENCE,
                SET_BODY_FLOAT,
                BASE_CONSTRUCT,
                BASE_CONSTRUCT_FLAGGED,
                BASE_DESTRUCT,
                STRING_ASSIGN,
            ] {
                log_double(e, &log, address, 0);
            }
            {
                let log = Rc::clone(&log);
                e.register_double(ARRAY_GROW, move |e, a| {
                    log.borrow_mut().push((ARRAY_GROW, a.to_vec()));
                    let (list, old) = (a[1], e.mem.u32(a[1]));
                    let size = e.mem.u32(list + 4);
                    let block = e.mem.alloc(0x40);
                    copy_words(e, old, block, size);
                    e.mem.set_u32(list, block);
                    e.mem.set_u32(list + 8, 0x10);
                    Ret::default()
                });
            }
            let allocator = logging_object(e, &log, ALLOCATOR);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            {
                let log = Rc::clone(&log);
                e.register_double(MEMORY_ROUTER, move |_, a| {
                    log.borrow_mut().push((MEMORY_ROUTER, a.to_vec()));
                    Ret {
                        eax: router,
                        ..Ret::default()
                    }
                });
            }
            let mut r = Rig {
                e,
                log,
                vectors,
                heard,
                rays,
                hit,
                mass,
                motion,
                listener,
                allocator,
                router,
            };
            let (a, b) = (body(&mut r, [0.0; 4]), body(&mut r, [0.0; 4]));
            let g = gun(&mut r, &[a, b]);
            args![Ptr::<()>::new(g), 0].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn take_object() {
        Diff::new(entry!(
            0x00e4_6000,
            movement_ops::hkpgravitygun::take_object(Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            for (address, value) in [
                (DEFAULT_SCORE, 0.35f32),
                (TOLERANCE, 0.001),
                (BLEND, 0.8),
                (0x0102_226c, 200.0),
                (0x0101_b268, 50.0),
                (0x0101_6410, 100.0),
                (0x0101_84f4, 2.5),
                (0x0101_8180, 0.6),
                (0x0101_2068, 1.0),
            ] {
                e.mem.set_f32(address, value);
            }
            for (address, value) in [
                (TENTH, 0.1f64),
                (ONE, 1.0),
                (HALF_DOUBLE, 0.5),
                (HUNDRED, 100.0),
                (HUNDREDTH, 0.01),
                (FOUR_TENTHS, 0.4),
            ] {
                e.mem.set_f64(address, value);
            }
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
            }
            for address in [SET_TRANSFORMED_POS, SET_TRANSFORMED_INVERSE_POS] {
                let log = Rc::clone(&log);
                e.register_double(address, move |e, a| {
                    log.borrow_mut().push((address, a.to_vec()));
                    copy_words(e, a[2], a[0], 4);
                    Ret::default()
                });
            }
            let mass = Rc::new(Cell::new(1.0f64));
            let hit = Rc::new(Cell::new(0u32));
            {
                let (log, mass) = (Rc::clone(&log), Rc::clone(&mass));
                e.register_double(GET_MASS, move |_, a| {
                    log.borrow_mut().push((GET_MASS, a.to_vec()));
                    Ret {
                        st0: mass.get(),
                        ..Ret::default()
                    }
                });
            }
            let rays: Rays = Rc::default();
            {
                let (log, rays, hit) = (Rc::clone(&log), Rc::clone(&rays), Rc::clone(&hit));
                e.register_double(CAST_RAY, move |e, a| {
                    log.borrow_mut().push((CAST_RAY, a.to_vec()));
                    let floats = (0..8).map(|i| e.mem.f32(a[1] + 4 * i)).collect();
                    let words = [0u32, 4, 0x20, 0x24, 0x30, 0x50]
                        .iter()
                        .map(|offset| e.mem.u32(a[2] + offset))
                        .collect();
                    rays.borrow_mut().push((floats, words));
                    e.mem.set_u32(a[2] + 0x60, hit.get());
                    Ret::default()
                });
            }
            let vectors: Vectors = Rc::default();
            let motion = e.mem.alloc(0x50);
            for slot in [0x40, 0x44, 0x4c] {
                e.mem.set_u32(motion + slot, MOTION + slot);
            }
            for address in [
                SET_LINEAR_VELOCITY,
                MOTION + 0x40,
                MOTION + 0x44,
                MOTION + 0x4c,
            ] {
                let vectors = Rc::clone(&vectors);
                e.register_double(address, move |e, a| {
                    vectors
                        .borrow_mut()
                        .push((address, a[0], load_vec(e, a[1])));
                    Ret::default()
                });
            }
            let heard: Heard = Rc::default();
            let listener_vtable = e.mem.alloc(0x40);
            e.mem.set_u32(listener_vtable + 0x14, LISTENER + 0x14);
            {
                let heard = Rc::clone(&heard);
                e.register_double(LISTENER + 0x14, move |e, a| {
                    heard
                        .borrow_mut()
                        .push((read_vec(e, a[1]), read_vec(e, a[2])));
                    Ret::default()
                });
            }
            let listener = e.mem.alloc(8);
            e.mem.set_u32(listener, listener_vtable);
            for address in [
                ACTIVATE,
                ADD_REFERENCE,
                RELEASE_REFERENCE,
                SET_BODY_FLOAT,
                BASE_CONSTRUCT,
                BASE_CONSTRUCT_FLAGGED,
                BASE_DESTRUCT,
                STRING_ASSIGN,
            ] {
                log_double(e, &log, address, 0);
            }
            {
                let log = Rc::clone(&log);
                e.register_double(ARRAY_GROW, move |e, a| {
                    log.borrow_mut().push((ARRAY_GROW, a.to_vec()));
                    let (list, old) = (a[1], e.mem.u32(a[1]));
                    let size = e.mem.u32(list + 4);
                    let block = e.mem.alloc(0x40);
                    copy_words(e, old, block, size);
                    e.mem.set_u32(list, block);
                    e.mem.set_u32(list + 8, 0x10);
                    Ret::default()
                });
            }
            let allocator = logging_object(e, &log, ALLOCATOR);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            {
                let log = Rc::clone(&log);
                e.register_double(MEMORY_ROUTER, move |_, a| {
                    log.borrow_mut().push((MEMORY_ROUTER, a.to_vec()));
                    Ret {
                        eax: router,
                        ..Ret::default()
                    }
                });
            }
            let mut r = Rig {
                e,
                log,
                vectors,
                heard,
                rays,
                hit,
                mass,
                motion,
                listener,
                allocator,
                router,
            };
            let (a, b) = (body(&mut r, [0.0; 4]), body(&mut r, [0.0; 4]));
            r.e.mem.set_f32(b + 0x1ac, 0.5);
            let g = gun(&mut r, &[a]);
            args![Ptr::<()>::new(g), b].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn gravity_gun_pull() {
        Diff::new(entry!(
            0x00e4_6080,
            movement_ops::hkpgravitygun::gravity_gun_pull(Ptr, Ptr, Ptr, Ptr)
        ))
        .goes_by_address(&[0x00e4_5a60, 0x00e4_6000])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            for (address, value) in [
                (DEFAULT_SCORE, 0.35f32),
                (TOLERANCE, 0.001),
                (BLEND, 0.8),
                (0x0102_226c, 200.0),
                (0x0101_b268, 50.0),
                (0x0101_6410, 100.0),
                (0x0101_84f4, 2.5),
                (0x0101_8180, 0.6),
                (0x0101_2068, 1.0),
            ] {
                e.mem.set_f32(address, value);
            }
            for (address, value) in [
                (TENTH, 0.1f64),
                (ONE, 1.0),
                (HALF_DOUBLE, 0.5),
                (HUNDRED, 100.0),
                (HUNDREDTH, 0.01),
                (FOUR_TENTHS, 0.4),
            ] {
                e.mem.set_f64(address, value);
            }
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
            }
            for address in [SET_TRANSFORMED_POS, SET_TRANSFORMED_INVERSE_POS] {
                let log = Rc::clone(&log);
                e.register_double(address, move |e, a| {
                    log.borrow_mut().push((address, a.to_vec()));
                    copy_words(e, a[2], a[0], 4);
                    Ret::default()
                });
            }
            let mass = Rc::new(Cell::new(1.0f64));
            let hit = Rc::new(Cell::new(0u32));
            {
                let (log, mass) = (Rc::clone(&log), Rc::clone(&mass));
                e.register_double(GET_MASS, move |_, a| {
                    log.borrow_mut().push((GET_MASS, a.to_vec()));
                    Ret {
                        st0: mass.get(),
                        ..Ret::default()
                    }
                });
            }
            let rays: Rays = Rc::default();
            {
                let (log, rays, hit) = (Rc::clone(&log), Rc::clone(&rays), Rc::clone(&hit));
                e.register_double(CAST_RAY, move |e, a| {
                    log.borrow_mut().push((CAST_RAY, a.to_vec()));
                    let floats = (0..8).map(|i| e.mem.f32(a[1] + 4 * i)).collect();
                    let words = [0u32, 4, 0x20, 0x24, 0x30, 0x50]
                        .iter()
                        .map(|offset| e.mem.u32(a[2] + offset))
                        .collect();
                    rays.borrow_mut().push((floats, words));
                    e.mem.set_u32(a[2] + 0x60, hit.get());
                    Ret::default()
                });
            }
            let vectors: Vectors = Rc::default();
            let motion = e.mem.alloc(0x50);
            for slot in [0x40, 0x44, 0x4c] {
                e.mem.set_u32(motion + slot, MOTION + slot);
            }
            for address in [
                SET_LINEAR_VELOCITY,
                MOTION + 0x40,
                MOTION + 0x44,
                MOTION + 0x4c,
            ] {
                let vectors = Rc::clone(&vectors);
                e.register_double(address, move |e, a| {
                    vectors
                        .borrow_mut()
                        .push((address, a[0], load_vec(e, a[1])));
                    Ret::default()
                });
            }
            let heard: Heard = Rc::default();
            let listener_vtable = e.mem.alloc(0x40);
            e.mem.set_u32(listener_vtable + 0x14, LISTENER + 0x14);
            {
                let heard = Rc::clone(&heard);
                e.register_double(LISTENER + 0x14, move |e, a| {
                    heard
                        .borrow_mut()
                        .push((read_vec(e, a[1]), read_vec(e, a[2])));
                    Ret::default()
                });
            }
            let listener = e.mem.alloc(8);
            e.mem.set_u32(listener, listener_vtable);
            for address in [
                ACTIVATE,
                ADD_REFERENCE,
                RELEASE_REFERENCE,
                SET_BODY_FLOAT,
                BASE_CONSTRUCT,
                BASE_CONSTRUCT_FLAGGED,
                BASE_DESTRUCT,
                STRING_ASSIGN,
            ] {
                log_double(e, &log, address, 0);
            }
            {
                let log = Rc::clone(&log);
                e.register_double(ARRAY_GROW, move |e, a| {
                    log.borrow_mut().push((ARRAY_GROW, a.to_vec()));
                    let (list, old) = (a[1], e.mem.u32(a[1]));
                    let size = e.mem.u32(list + 4);
                    let block = e.mem.alloc(0x40);
                    copy_words(e, old, block, size);
                    e.mem.set_u32(list, block);
                    e.mem.set_u32(list + 8, 0x10);
                    Ret::default()
                });
            }
            let allocator = logging_object(e, &log, ALLOCATOR);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            {
                let log = Rc::clone(&log);
                e.register_double(MEMORY_ROUTER, move |_, a| {
                    log.borrow_mut().push((MEMORY_ROUTER, a.to_vec()));
                    Ret {
                        eax: router,
                        ..Ret::default()
                    }
                });
            }
            let mut r = Rig {
                e,
                log,
                vectors,
                heard,
                rays,
                hit,
                mass,
                motion,
                listener,
                allocator,
                router,
            };
            let b = body(&mut r, [1.0, 0.5, 0.0, 0.0]);
            let player = body(&mut r, [9.0; 4]);
            let t = transform(&mut r, [2.0, 3.0, 4.0, 0.0], [0.0; 4]);
            let g = gun(&mut r, &[]);
            let w = world(&mut r, &[b], &[]);
            let (t_ptr, p_ptr, w_ptr) =
                (Ptr::<()>::new(t), Ptr::<()>::new(player), Ptr::<()>::new(w));
            r.e.mem.set_f32(b + 0x1ac, 0.5);
            args![Ptr::<()>::new(g), t_ptr, p_ptr, w_ptr].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_gravity_gun() {
        Diff::new(entry!(0x00e4_6260, movement_ops::hkpgravitygun::hkp_gravity_gun(Ptr) -> Ptr))
            .goes_by_address(&[0x00e4_6660])
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                let log = new_log();
                for (address, value) in [
                    (DEFAULT_SCORE, 0.35f32),
                    (TOLERANCE, 0.001),
                    (BLEND, 0.8),
                    (0x0102_226c, 200.0),
                    (0x0101_b268, 50.0),
                    (0x0101_6410, 100.0),
                    (0x0101_84f4, 2.5),
                    (0x0101_8180, 0.6),
                    (0x0101_2068, 1.0),
                ] {
                    e.mem.set_f32(address, value);
                }
                for (address, value) in [
                    (TENTH, 0.1f64),
                    (ONE, 1.0),
                    (HALF_DOUBLE, 0.5),
                    (HUNDRED, 100.0),
                    (HUNDREDTH, 0.01),
                    (FOUR_TENTHS, 0.4),
                ] {
                    e.mem.set_f64(address, value);
                }
                for lane in 0..4 {
                    e.mem.set_f32(ONES + 4 * lane, 1.0);
                    e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
                }
                for address in [SET_TRANSFORMED_POS, SET_TRANSFORMED_INVERSE_POS] {
                    let log = Rc::clone(&log);
                    e.register_double(address, move |e, a| {
                        log.borrow_mut().push((address, a.to_vec()));
                        copy_words(e, a[2], a[0], 4);
                        Ret::default()
                    });
                }
                let mass = Rc::new(Cell::new(1.0f64));
                let hit = Rc::new(Cell::new(0u32));
                {
                    let (log, mass) = (Rc::clone(&log), Rc::clone(&mass));
                    e.register_double(GET_MASS, move |_, a| {
                        log.borrow_mut().push((GET_MASS, a.to_vec()));
                        Ret {
                            st0: mass.get(),
                            ..Ret::default()
                        }
                    });
                }
                let rays: Rays = Rc::default();
                {
                    let (log, rays, hit) = (Rc::clone(&log), Rc::clone(&rays), Rc::clone(&hit));
                    e.register_double(CAST_RAY, move |e, a| {
                        log.borrow_mut().push((CAST_RAY, a.to_vec()));
                        let floats = (0..8).map(|i| e.mem.f32(a[1] + 4 * i)).collect();
                        let words = [0u32, 4, 0x20, 0x24, 0x30, 0x50]
                            .iter()
                            .map(|offset| e.mem.u32(a[2] + offset))
                            .collect();
                        rays.borrow_mut().push((floats, words));
                        e.mem.set_u32(a[2] + 0x60, hit.get());
                        Ret::default()
                    });
                }
                let vectors: Vectors = Rc::default();
                let motion = e.mem.alloc(0x50);
                for slot in [0x40, 0x44, 0x4c] {
                    e.mem.set_u32(motion + slot, MOTION + slot);
                }
                for address in [
                    SET_LINEAR_VELOCITY,
                    MOTION + 0x40,
                    MOTION + 0x44,
                    MOTION + 0x4c,
                ] {
                    let vectors = Rc::clone(&vectors);
                    e.register_double(address, move |e, a| {
                        vectors
                            .borrow_mut()
                            .push((address, a[0], load_vec(e, a[1])));
                        Ret::default()
                    });
                }
                let heard: Heard = Rc::default();
                let listener_vtable = e.mem.alloc(0x40);
                e.mem.set_u32(listener_vtable + 0x14, LISTENER + 0x14);
                {
                    let heard = Rc::clone(&heard);
                    e.register_double(LISTENER + 0x14, move |e, a| {
                        heard
                            .borrow_mut()
                            .push((read_vec(e, a[1]), read_vec(e, a[2])));
                        Ret::default()
                    });
                }
                let listener = e.mem.alloc(8);
                e.mem.set_u32(listener, listener_vtable);
                for address in [
                    ACTIVATE,
                    ADD_REFERENCE,
                    RELEASE_REFERENCE,
                    SET_BODY_FLOAT,
                    BASE_CONSTRUCT,
                    BASE_CONSTRUCT_FLAGGED,
                    BASE_DESTRUCT,
                    STRING_ASSIGN,
                ] {
                    log_double(e, &log, address, 0);
                }
                {
                    let log = Rc::clone(&log);
                    e.register_double(ARRAY_GROW, move |e, a| {
                        log.borrow_mut().push((ARRAY_GROW, a.to_vec()));
                        let (list, old) = (a[1], e.mem.u32(a[1]));
                        let size = e.mem.u32(list + 4);
                        let block = e.mem.alloc(0x40);
                        copy_words(e, old, block, size);
                        e.mem.set_u32(list, block);
                        e.mem.set_u32(list + 8, 0x10);
                        Ret::default()
                    });
                }
                let allocator = logging_object(e, &log, ALLOCATOR);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                {
                    let log = Rc::clone(&log);
                    e.register_double(MEMORY_ROUTER, move |_, a| {
                        log.borrow_mut().push((MEMORY_ROUTER, a.to_vec()));
                        Ret {
                            eax: router,
                            ..Ret::default()
                        }
                    });
                }
                let r = Rig {
                    e,
                    log,
                    vectors,
                    heard,
                    rays,
                    hit,
                    mass,
                    motion,
                    listener,
                    allocator,
                    router,
                };
                let t = r.e.mem.alloc(0x80);
                r.e.mem.set_u32(0x0102_226c, 0x7f80_0001);
                args![Ptr::<()>::new(t)].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn flagged_constructor_sets_the_mode_byte_only_with_the_flag() {
        Diff::new(entry!(0x00e4_6300, movement_ops::hkpgravitygun::flagged_constructor_sets_the_mode_byte_only_with_the_flag(Ptr, u32) -> Ptr)).goes_by_address(&[0x00e4_66a0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        for (address, value) in [
            (DEFAULT_SCORE, 0.35f32),
            (TOLERANCE, 0.001),
            (BLEND, 0.8),
            (0x0102_226c, 200.0),
            (0x0101_b268, 50.0),
            (0x0101_6410, 100.0),
            (0x0101_84f4, 2.5),
            (0x0101_8180, 0.6),
            (0x0101_2068, 1.0),
        ] {
            e.mem.set_f32(address, value);
        }
        for (address, value) in [
            (TENTH, 0.1f64),
            (ONE, 1.0),
            (HALF_DOUBLE, 0.5),
            (HUNDRED, 100.0),
            (HUNDREDTH, 0.01),
            (FOUR_TENTHS, 0.4),
        ] {
            e.mem.set_f64(address, value);
        }
        for lane in 0..4 {
            e.mem.set_f32(ONES + 4 * lane, 1.0);
            e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
        }
        for address in [SET_TRANSFORMED_POS, SET_TRANSFORMED_INVERSE_POS] {
            let log = Rc::clone(&log);
            e.register_double(address, move |e, a| {
                log.borrow_mut().push((address, a.to_vec()));
                copy_words(e, a[2], a[0], 4);
                Ret::default()
            });
        }
        let mass = Rc::new(Cell::new(1.0f64));
        let hit = Rc::new(Cell::new(0u32));
        {
            let (log, mass) = (Rc::clone(&log), Rc::clone(&mass));
            e.register_double(GET_MASS, move |_, a| {
                log.borrow_mut().push((GET_MASS, a.to_vec()));
                Ret {
                    st0: mass.get(),
                    ..Ret::default()
                }
            });
        }
        let rays: Rays = Rc::default();
        {
            let (log, rays, hit) = (Rc::clone(&log), Rc::clone(&rays), Rc::clone(&hit));
            e.register_double(CAST_RAY, move |e, a| {
                log.borrow_mut().push((CAST_RAY, a.to_vec()));
                let floats = (0..8).map(|i| e.mem.f32(a[1] + 4 * i)).collect();
                let words = [0u32, 4, 0x20, 0x24, 0x30, 0x50]
                    .iter()
                    .map(|offset| e.mem.u32(a[2] + offset))
                    .collect();
                rays.borrow_mut().push((floats, words));
                e.mem.set_u32(a[2] + 0x60, hit.get());
                Ret::default()
            });
        }
        let vectors: Vectors = Rc::default();
        let motion = e.mem.alloc(0x50);
        for slot in [0x40, 0x44, 0x4c] {
            e.mem.set_u32(motion + slot, MOTION + slot);
        }
        for address in [
            SET_LINEAR_VELOCITY,
            MOTION + 0x40,
            MOTION + 0x44,
            MOTION + 0x4c,
        ] {
            let vectors = Rc::clone(&vectors);
            e.register_double(address, move |e, a| {
                vectors
                    .borrow_mut()
                    .push((address, a[0], load_vec(e, a[1])));
                Ret::default()
            });
        }
        let heard: Heard = Rc::default();
        let listener_vtable = e.mem.alloc(0x40);
        e.mem.set_u32(listener_vtable + 0x14, LISTENER + 0x14);
        {
            let heard = Rc::clone(&heard);
            e.register_double(LISTENER + 0x14, move |e, a| {
                heard
                    .borrow_mut()
                    .push((read_vec(e, a[1]), read_vec(e, a[2])));
                Ret::default()
            });
        }
        let listener = e.mem.alloc(8);
        e.mem.set_u32(listener, listener_vtable);
        for address in [
            ACTIVATE,
            ADD_REFERENCE,
            RELEASE_REFERENCE,
            SET_BODY_FLOAT,
            BASE_CONSTRUCT,
            BASE_CONSTRUCT_FLAGGED,
            BASE_DESTRUCT,
            STRING_ASSIGN,
        ] {
            log_double(e, &log, address, 0);
        }
        {
            let log = Rc::clone(&log);
            e.register_double(ARRAY_GROW, move |e, a| {
                log.borrow_mut().push((ARRAY_GROW, a.to_vec()));
                let (list, old) = (a[1], e.mem.u32(a[1]));
                let size = e.mem.u32(list + 4);
                let block = e.mem.alloc(0x40);
                copy_words(e, old, block, size);
                e.mem.set_u32(list, block);
                e.mem.set_u32(list + 8, 0x10);
                Ret::default()
            });
        }
        let allocator = logging_object(e, &log, ALLOCATOR);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        {
            let log = Rc::clone(&log);
            e.register_double(MEMORY_ROUTER, move |_, a| {
                log.borrow_mut().push((MEMORY_ROUTER, a.to_vec()));
                Ret {
                    eax: router,
                    ..Ret::default()
                }
            });
        }
        let r = Rig { e, log,
            vectors,
            heard,
            rays,
            hit,
            mass,
            motion,
            listener,
            allocator,
            router,
        };
        let t = r.e.mem.alloc(0x80);
        r.e.mem.set_u8(t + 8, 0x55);
        r.e.mem.set_u32(t + 0x24, 9);
args![Ptr::<()>::new(t), 0].to_vec()
}).run().assert_same();
    }

    #[test]
    fn deleting_destructor() {
        Diff::new(
            entry!(0x00e4_6340, movement_ops::hkpgravitygun::deleting_destructor(Ptr, u8) -> Ptr),
        )
        .goes_by_address(&[0x00c8_5750, 0x00e4_66e0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            for (address, value) in [
                (DEFAULT_SCORE, 0.35f32),
                (TOLERANCE, 0.001),
                (BLEND, 0.8),
                (0x0102_226c, 200.0),
                (0x0101_b268, 50.0),
                (0x0101_6410, 100.0),
                (0x0101_84f4, 2.5),
                (0x0101_8180, 0.6),
                (0x0101_2068, 1.0),
            ] {
                e.mem.set_f32(address, value);
            }
            for (address, value) in [
                (TENTH, 0.1f64),
                (ONE, 1.0),
                (HALF_DOUBLE, 0.5),
                (HUNDRED, 100.0),
                (HUNDREDTH, 0.01),
                (FOUR_TENTHS, 0.4),
            ] {
                e.mem.set_f64(address, value);
            }
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
            }
            for address in [SET_TRANSFORMED_POS, SET_TRANSFORMED_INVERSE_POS] {
                let log = Rc::clone(&log);
                e.register_double(address, move |e, a| {
                    log.borrow_mut().push((address, a.to_vec()));
                    copy_words(e, a[2], a[0], 4);
                    Ret::default()
                });
            }
            let mass = Rc::new(Cell::new(1.0f64));
            let hit = Rc::new(Cell::new(0u32));
            {
                let (log, mass) = (Rc::clone(&log), Rc::clone(&mass));
                e.register_double(GET_MASS, move |_, a| {
                    log.borrow_mut().push((GET_MASS, a.to_vec()));
                    Ret {
                        st0: mass.get(),
                        ..Ret::default()
                    }
                });
            }
            let rays: Rays = Rc::default();
            {
                let (log, rays, hit) = (Rc::clone(&log), Rc::clone(&rays), Rc::clone(&hit));
                e.register_double(CAST_RAY, move |e, a| {
                    log.borrow_mut().push((CAST_RAY, a.to_vec()));
                    let floats = (0..8).map(|i| e.mem.f32(a[1] + 4 * i)).collect();
                    let words = [0u32, 4, 0x20, 0x24, 0x30, 0x50]
                        .iter()
                        .map(|offset| e.mem.u32(a[2] + offset))
                        .collect();
                    rays.borrow_mut().push((floats, words));
                    e.mem.set_u32(a[2] + 0x60, hit.get());
                    Ret::default()
                });
            }
            let vectors: Vectors = Rc::default();
            let motion = e.mem.alloc(0x50);
            for slot in [0x40, 0x44, 0x4c] {
                e.mem.set_u32(motion + slot, MOTION + slot);
            }
            for address in [
                SET_LINEAR_VELOCITY,
                MOTION + 0x40,
                MOTION + 0x44,
                MOTION + 0x4c,
            ] {
                let vectors = Rc::clone(&vectors);
                e.register_double(address, move |e, a| {
                    vectors
                        .borrow_mut()
                        .push((address, a[0], load_vec(e, a[1])));
                    Ret::default()
                });
            }
            let heard: Heard = Rc::default();
            let listener_vtable = e.mem.alloc(0x40);
            e.mem.set_u32(listener_vtable + 0x14, LISTENER + 0x14);
            {
                let heard = Rc::clone(&heard);
                e.register_double(LISTENER + 0x14, move |e, a| {
                    heard
                        .borrow_mut()
                        .push((read_vec(e, a[1]), read_vec(e, a[2])));
                    Ret::default()
                });
            }
            let listener = e.mem.alloc(8);
            e.mem.set_u32(listener, listener_vtable);
            for address in [
                ACTIVATE,
                ADD_REFERENCE,
                RELEASE_REFERENCE,
                SET_BODY_FLOAT,
                BASE_CONSTRUCT,
                BASE_CONSTRUCT_FLAGGED,
                BASE_DESTRUCT,
                STRING_ASSIGN,
            ] {
                log_double(e, &log, address, 0);
            }
            {
                let log = Rc::clone(&log);
                e.register_double(ARRAY_GROW, move |e, a| {
                    log.borrow_mut().push((ARRAY_GROW, a.to_vec()));
                    let (list, old) = (a[1], e.mem.u32(a[1]));
                    let size = e.mem.u32(list + 4);
                    let block = e.mem.alloc(0x40);
                    copy_words(e, old, block, size);
                    e.mem.set_u32(list, block);
                    e.mem.set_u32(list + 8, 0x10);
                    Ret::default()
                });
            }
            let allocator = logging_object(e, &log, ALLOCATOR);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            {
                let log = Rc::clone(&log);
                e.register_double(MEMORY_ROUTER, move |_, a| {
                    log.borrow_mut().push((MEMORY_ROUTER, a.to_vec()));
                    Ret {
                        eax: router,
                        ..Ret::default()
                    }
                });
            }
            let r = Rig {
                e,
                log,
                vectors,
                heard,
                rays,
                hit,
                mass,
                motion,
                listener,
                allocator,
                router,
            };
            let t = r.e.mem.alloc(0x80);
            let block = r.e.mem.alloc(0x10);
            r.e.mem.set_u32(t + 0x20, block);
            r.e.mem.set_u32(t + 0x24, 3);
            r.e.mem.set_u32(t + 0x28, 4);
            r.e.mem.set_u16(t + 4, 0x80);
            args![Ptr::<()>::new(t), 1].to_vec()
        })
        .run()
        .assert_same();
    }
}
