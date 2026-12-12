//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkpagent1nmachine {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{agent_tracks_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const CALC_MULTI_PENETRATION_DEPTH: u32 = 0x00df_aba0;
    const INITIAL_DOT: u32 = 0x0101_62c0;
    const LOW_DOT: u32 = 0x0102_17d8;
    const ONE: u32 = 0x0101_2070;
    const PARALLEL_DOT: u32 = 0x010c_c5d0;
    const SMALL_DEPTH: u32 = 0x0101_ffa0;
    const TOLERANCE_SCALE: u32 = 0x0103_c7c8;
    const WELD_ADDEND: u32 = 0x0101_2060;
    fn contact(e: &mut Engine, normal: [f32; 3], distance: f32, word: u32) -> u32 {
        let at = e.mem.alloc(0x30);
        for (i, value) in normal.iter().enumerate() {
            e.mem.set_f32(at + 0x10 + 4 * i as u32, *value);
        }
        e.mem.set_f32(at + 0x1c, distance);
        e.mem.set_u32(at + 0x20, word);
        at
    }
    fn weld_setup(
        e: &mut Engine,
        records: &[(u32, u32)],
        peers: &[u32],
        handles: &[u32],
        flags: [u32; 4],
    ) -> Weld {
        comparison_constants(e);
        let (dispatcher, _) = dispatcher(e, 0x16bc, &[(1, CALLBACK_C)]);
        e.mem.set_u32(dispatcher + 0x50 + 0x16c0, CALLBACK_D);
        e.mem.set_u32(dispatcher + 0x50 + 0x16c4, CALLBACK_E);
        for (kind, flag) in flags.iter().enumerate() {
            e.mem.set_u32(dispatcher + 0x110 + 4 * kind as u32, *flag);
        }
        for function in [CALLBACK_C, CALLBACK_D, CALLBACK_E, SLOT_10, SLOT_14] {
            e.register_double(function, |_, _| Ret::default());
        }
        let limit = e.mem.alloc(4);
        e.mem.set_f32(limit, 1.0);
        let holder = e.mem.alloc(0x70);
        e.mem.set_u32(holder, dispatcher);
        e.mem.set_u32(holder + 0x60, limit);
        let world = e.mem.alloc(0x20);
        e.mem.set_f32(world + 0x10, 1.0);
        e.mem.set_u32(world + 0xc, 1);
        let ctx0 = e.mem.alloc(0x10);
        e.mem.set_u32(ctx0, world);
        e.mem.set_u32(ctx0 + 8, 0x7a7a);
        let ctx1 = e.mem.alloc(0x10);
        e.mem.set_u32(ctx1 + 8, 0x6b6b);
        let shapes: Shapes = Rc::default();
        let shape_log = Rc::clone(&shapes);
        let queue = Rc::new(RefCell::new(handles.to_vec()));
        e.register_double(SLOT_C, move |e, a| {
            let at = a[2];
            shape_log
                .borrow_mut()
                .push(std::array::from_fn(|i| e.mem.u32(at + 4 * i as u32)));
            let handle = queue.borrow_mut().remove(0);
            Ret {
                eax: 0xbeef_0000 | handle,
                ..Ret::default()
            }
        });
        let callbacks = object(e, &[(0xc, SLOT_C), (0x10, SLOT_10), (0x14, SLOT_14)]);
        let ctx = e.mem.alloc(0x40);
        e.mem.set_u32(ctx, ctx0);
        e.mem.set_u32(ctx + 4, ctx1);
        e.mem.set_u32(ctx + 0xc, holder);
        e.mem.set_u32(ctx + 0x10, callbacks);

        let mut keyed = std::collections::HashMap::new();
        let list = e.mem.alloc(0x408 + 12 * records.len() as u32 + 16);
        for (i, (contact, key)) in records.iter().enumerate() {
            let entry = e.mem.alloc(0x20);
            e.mem.set_u8(entry + 1, 1);
            e.mem.set_u32(entry + 8, *key);
            let at = list + 0x408 + 12 * i as u32;
            e.mem.set_u32(at, *contact);
            e.mem.set_u32(at + 4, entry);
            e.mem.set_u32(at + 8, 0x300 + i as u32);
            let body = e.mem.alloc(0x20);
            e.mem.set_u32(body + 0xc, 2);
            keyed.insert(*key, body);
        }
        e.register_double(WELD_BODY_SLOT, move |_, a| Ret {
            eax: keyed[&a[1]],
            ..Ret::default()
        });
        let bodies = object(e, &[(0x14, WELD_BODY_SLOT)]);
        e.mem
            .set_u32(list, list + 0x408 + 12 * records.len() as u32);
        for (i, peer) in peers.iter().enumerate() {
            e.mem.set_u32(list + 8 + 4 * i as u32, *peer);
        }
        e.mem.set_u32(list + 4, list + 8 + 4 * peers.len() as u32);
        let pool = e.mem.alloc(0x30 * 4);
        let state = e.mem.alloc(0x3100);
        e.mem.set_u32(state, pool + 0x30 * 3);
        e.mem.set_u32(state + 4, 0x5151);
        e.mem.set_u32(state + 0x3080, list);
        for word in 0..9 {
            e.mem.set_u32(pool + 0x60 + 4 * word, 0xa0a0_0000 + word);
        }
        let penetration: Penetrations = Rc::default();
        let penetration_log = Rc::clone(&penetration);
        e.register_double(CALC_MULTI_PENETRATION_DEPTH, move |e, a| {
            let words = |at: u32| vec![e.mem.u32(at), e.mem.u32(at + 4)];
            penetration_log
                .borrow_mut()
                .push((a.to_vec(), words(a[2]), words(a[5])));
            Ret::default()
        });
        Weld { ctx, state, bodies }
    }
    const CALLBACK_C: u32 = 0x0900_0201;
    const CALLBACK_D: u32 = 0x0900_0202;
    const CALLBACK_E: u32 = 0x0900_0203;
    type Penetrations = Rc<RefCell<Vec<(Vec<u32>, Vec<u32>, Vec<u32>)>>>;
    const SLOT_10: u32 = 0x0900_0211;
    const SLOT_14: u32 = 0x0900_0212;
    const SLOT_C: u32 = 0x0900_0210;
    type Shapes = Rc<RefCell<Vec<[u32; 4]>>>;
    const WELD_BODY_SLOT: u32 = 0x0900_0213;
    struct Weld {
        ctx: u32,
        state: u32,
        bodies: u32,
    }
    fn comparison_constants(e: &mut Engine) {
        e.mem.set_f64(ONE, 1.0);
        e.mem.set_f64(PARALLEL_DOT, 0.9999);
        e.mem.set_f64(LOW_DOT, 0.8);
        e.mem.set_f64(SMALL_DEPTH, 0.1);
        e.mem.set_f64(TOLERANCE_SCALE, 0.05);
        e.mem.set_f64(WELD_ADDEND, 0.0);
        e.mem.set_f32(INITIAL_DOT, 2.0);
    }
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
    fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for &(offset, function) in slots {
            e.mem.set_u32(vtable + offset, function);
        }
        let at = e.mem.alloc(0x30);
        e.mem.set_u32(at, vtable);
        at
    }
    #[test]
    fn hk_agent1n_machine_weld() {
        Diff::new(entry!(
            0x00da_3930,
            agent_tracks_ops::hkpagent1nmachine::hk_agent1n_machine_weld(Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.mem.set_u32(0x0126_835c, 5);
            e.register_double(0x00fd_f044, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let first = contact(e, [0.0, 0.0, 1.0], 1.0, 3);
            let second = contact(e, [0.0, 0.0, 1.0], 1.0, 3);
            let weld = weld_setup(
                e,
                &[(first, 0x901), (second, 0x902)],
                &[],
                &[7, 0xffff],
                [0x40000; 4],
            );

            args![weld.ctx, weld.bodies, weld.state].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpagent1nmachineprocess {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::agent_tracks_ops;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const HALF: u32 = 0x0101_1588;
    const SIGN_MASK: u32 = 0x010c_4c00;
    pub(crate) const SKIP_CREATE: u32 = 0x0126_9200;
    const STATE_REORDER: u32 = 0x00d2_eb50;
    pub(crate) const SWEPT_LERP2: u32 = 0x00cf_1510;
    const TENTH: u32 = 0x0101_ffa0;
    pub(crate) const TRANSFORM_SET_INVERSE: u32 = 0x00cb_21e0;
    pub(crate) const TRANSFORM_SET_MUL_INVERSE_MUL: u32 = 0x00cb_22f0;
    const WELD: u32 = 0x00da_3930;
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
    fn world(e: &mut Engine) -> World {
        install_allocator(e);
        monitor_stream(e);
        constants(e);
        let body_b = e.mem.alloc(0x20);
        let body_a = e.mem.alloc(0x20);
        e.mem.set_u32(body_b + 0xc, 2);
        e.mem.set_u32(body_a + 0xc, 3);
        e.register_double(BODY_SLOT_B, move |_, _| Ret {
            eax: body_b,
            ..Ret::default()
        });
        e.register_double(BODY_SLOT_A, move |_, _| Ret {
            eax: body_a,
            ..Ret::default()
        });
        e.register_double(STREAM_SLOT, |_, _| Ret::default());
        let flags = e.mem.alloc(8);
        e.register_double(CREATE_SLOT, move |_, _| Ret {
            eax: flags,
            ..Ret::default()
        });
        e.register_double(PROCESS_TRANSFORMED_SHAPES, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        for double in [
            TRANSFORM_SET_INVERSE,
            TRANSFORM_SET_MUL_INVERSE_MUL,
            SWEPT_LERP2,
            WELD,
            STATE_REORDER,
        ] {
            e.register_double(double, |_, _| Ret::default());
        }
        let dispatcher = e.mem.alloc(0x2000);
        let shapes = [e.mem.alloc(0x20), e.mem.alloc(0x20)];
        let motions = [e.mem.alloc(0x200), e.mem.alloc(0x200)];
        let collidables = [e.mem.alloc(0x20), e.mem.alloc(0x20)];
        for side in 0..2 {
            e.mem.set_u32(shapes[side] + 0xc, 1);
            e.mem.set_u32(collidables[side], shapes[side]);
            e.mem.set_u32(collidables[side] + 8, motions[side]);
        }

        let holder = e.mem.alloc(0x30);
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable, CREATE_SLOT);
        e.mem.set_u32(vtable + 4, CREATE_SLOT);
        e.mem.set_u32(holder + 0xc, vtable);
        let object = e.mem.alloc(0x40);
        e.mem.set_f32(object + 0x18, 4.0);
        let collision_input = e.mem.alloc(0x100);
        e.mem.set_u32(collision_input, dispatcher);
        e.mem.set_f32(collision_input + 8, 1.0);
        e.mem.set_u32(collision_input + 0xc, holder);
        e.mem.set_f32(collision_input + 0x50, 1.0);
        e.mem.set_f32(collision_input + 0x54, 0.5);
        e.mem.set_u32(collision_input + 0x60, object);
        let input = e.mem.alloc(0x80);
        e.mem.set_u32(input, collidables[0]);
        e.mem.set_u32(input + 4, collidables[1]);
        e.mem.set_u32(input + 0xc, collision_input);
        e.mem.set_u32(input + 0x10, 0x4444);
        for word in 8..0x18 {
            e.mem.set_u32(input + 4 * word, 0x2000 + word);
        }
        for (lane, value) in [1.0f32, 0.0, 0.0, 0.5].into_iter().enumerate() {
            e.mem.set_f32(input + 0x70 + 4 * lane as u32, value);
        }
        let state = e.mem.alloc(0x3100);
        let list = e.mem.alloc(0x100);
        e.mem.set_u32(state, list);
        e.mem.set_u32(state + 4, 0x5757);
        e.mem.set_f32(state + 0x3030, 2.0);
        for (lane, value) in [1.0f32, 2.0, 3.0, 4.0].into_iter().enumerate() {
            e.mem.set_f32(state + 0x3020 + 4 * lane as u32, value);
        }
        let provider_b = make_object(e, &[(0x14, BODY_SLOT_B), (0x18, STREAM_SLOT)]);
        let provider_a = make_object(e, &[(0x14, BODY_SLOT_A)]);
        World {
            input,
            state,
            provider_b,
            provider_a,
        }
    }
    const BODY_SLOT_A: u32 = 0x0900_0111;
    const BODY_SLOT_B: u32 = 0x0900_0110;
    const CREATE_SLOT: u32 = 0x0900_0113;
    const STREAM_SLOT: u32 = 0x0900_0112;
    struct World {
        input: u32,
        state: u32,
        provider_b: u32,
        provider_a: u32,
    }
    fn constants(e: &mut Engine) {
        for lane in 0..3 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }
        e.mem.set_u32(SIGN_MASK + 12, 0);
        e.mem.set_f64(HALF, 0.5);
        e.mem.set_f64(TENTH, f64::from(0.1f32));
        e.mem.set_f32(WARP_MISMATCH_TIME, -1.0);
        e.mem.set_u32(SKIP_CREATE, 0);
    }
    fn install_allocator(e: &mut Engine) -> u32 {
        e.register_double(TAKE_DOUBLE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register_double(FREE_BLOCK_DOUBLE, |_, _| Ret::default());
        e.register_double(FREE_DATA_DOUBLE, |_, _| Ret::default());
        let allocator = make_object(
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
    fn make_object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for &(offset, function) in slots {
            e.mem.set_u32(vtable + offset, function);
        }
        let at = e.mem.alloc(0x30);
        e.mem.set_u32(at, vtable);
        at
    }
    fn monitor_stream(e: &mut Engine) -> u32 {
        let stream = e.mem.alloc(0x100);
        e.mem.set_u32(stream + 4, stream + 0x40);
        e.mem.set_u32(stream + 0xc, stream + 0x40);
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
    const FREE_BLOCK_DOUBLE: u32 = 0x0900_0121;
    const FREE_DATA_DOUBLE: u32 = 0x0900_0122;
    const TAKE_DOUBLE: u32 = 0x0900_0120;
    pub(crate) const MONITOR_SLOT: u32 = 0x0126_835c;
    pub(crate) const PROCESS_TRANSFORMED_SHAPES: u32 = 0x00cf_e1d0;
    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;
    pub(crate) const WARP_MISMATCH_TIME: u32 = 0x0101_2054;
    #[test]
    fn hk_agent1n_machine_process() {
        Diff::new(entry!(
            0x00da_4aa0,
            agent_tracks_ops::hkpagent1nmachineprocess::hk_agent1n_machine_process(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let w = world(e);
            let (first, _) = sector(e, &[(0, 0, 0x10)]);
            let (second, _) = sector(e, &[(1, 0, 0x10)]);
            let walked = track(e, &[first, second]);

            args![walked, w.input, w.provider_b, 0u32, w.state].to_vec()
        })
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
    }

    #[test]
    fn hk_agent_nm_machine_process() {
        Diff::new(entry!(
            0x00da_5b80,
            agent_tracks_ops::hkpagent1nmachineprocess::hk_agent_nm_machine_process(
                Ptr, Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let w = world(e);
            let (first, _) = sector(e, &[(0, 0, 0x10)]);
            let (second, _) = sector(e, &[(1, 0, 0x10)]);
            let walked = track(e, &[first, second]);

            args![walked, w.input, w.provider_b, w.provider_a, 0u32, w.state].to_vec()
        })
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
    }
}
