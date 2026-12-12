//! Tests with doubles for other registered members isolate the entry being compared.
//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;

mod bhkragdollcontroller {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::agent_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const CAST_OBJECT: u32 = 0x0065_3290;
    const FIND_NEXT_COLLISION_OBJECT: u32 = 0x00c8_02d0;
    const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
    const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const NULL_STRING: u32 = 0x0109_b220;
    const POSE_LOADER_LOAD: u32 = 0x00e9_2760;
    const SCALE_FACTOR: u32 = 0x0126_7c20;
    const STRING_COPY: u32 = 0x00a5_b690;
    type CallLog = crate::Observations<(u32, Vec<u32>)>;
    const INIT_NAME: u32 = 0x8000;
    const INIT_NODE: u32 = 0x5000;
    fn init_rig(e: &mut Engine, log: &CallLog, reorder: u32, with_cast: bool) -> InitRig {
        install_ni2hk(e);
        e.mem.set_u32(NULL_STRING, 0x7000);
        for address in [
            POSE_LOADER_LOAD,
            0x00b5_82b0,
            0x00a5_d3a0,
            0x00a8_6bf0,
            0x0062_4ad0,
            0x00ce_5310,
            0x00ce_5370,
        ] {
            recorder(e, log, address, 0);
        }
        recorder(e, log, INTERLOCKED_INCREMENT, 1);
        recorder(e, log, INTERLOCKED_DECREMENT, 1);
        answering(e, log, STRING_COPY, |_, a| a[0] + 0x1000);
        let (router, allocator) = install_router(e, log, INIT_CURSOR);
        answering(e, log, 0x0900_a004, |e, a| e.mem.alloc(a[1]));
        answering(e, log, 0x00aa_13e0, |e, a| {
            let object = e.mem.alloc(a[0]);
            for offset in (0..a[0]).step_by(4) {
                e.mem.set_u32(object + offset, 0xdead_beef);
            }
            object
        });
        let conversions = Captures::default();
        let kept = Rc::clone(&conversions);
        e.register_double(0x00a6_df40, move |e, a| {
            kept.borrow_mut().push(vec![
                a[0],
                a[1],
                e.mem.u32(a[1] + 0x24),
                e.mem.u32(a[1] + 0x30),
            ]);
            Ret::default()
        });
        let collision_node = e.mem.alloc(0x80);
        put_floats(e, collision_node + 0x34 + 0x24, &[2.0, 4.0, 6.0]);
        e.mem.set_f32(collision_node + 0x34 + 0x30, 3.0);
        let holder = e.mem.alloc(0x10);
        let cast_object = e.mem.alloc(0x60);
        for offset in 0..8 {
            e.mem
                .set_u32(cast_object + 0x20 + 4 * offset, 0x1111_1111 * (offset + 1));
        }
        let collision = e.mem.alloc(0x20);
        e.mem.set_u32(collision + 8, collision_node);
        e.mem
            .set_u32(collision + 0x10, if with_cast { holder } else { 0 });
        answering(e, log, FIND_NEXT_COLLISION_OBJECT, move |_, a| {
            if a[0] == INIT_NODE {
                collision
            } else {
                0
            }
        });
        answering(e, log, CAST_OBJECT, move |_, a| {
            if a[1] == INIT_CAST_TYPE {
                cast_object
            } else {
                0
            }
        });
        let quaternions = Captures::default();
        let kept = Rc::clone(&quaternions);
        e.register_double(0x00cb_2d90, move |e, a| {
            let mut words = vec![a[0], a[1]];
            words.extend((0..4).map(|i| e.mem.u32(a[0] + 0x30 + 4 * i)));
            kept.borrow_mut().push(words);
            Ret::default()
        });
        let result = e.mem.alloc(0x40);
        put_floats(e, result + 0x24, &[8.0, 10.0, 12.0]);
        e.mem.set_f32(result + 0x30, 7.0);
        answering(e, log, 0x0062_c250, move |_, _| result);
        let arrays = Captures::default();
        let kept = Rc::clone(&arrays);
        let log_reorder = Rc::clone(log);
        e.register_double(0x00ce_a030, move |e, a| {
            log_reorder.borrow_mut().push((0x00ce_a030, a.to_vec()));
            let mut words = vec![a[0], a[1]];
            for array in [a[0], a[1]] {
                words.extend((0..4).map(|i| e.mem.u32(array + 4 * i)));
            }
            kept.borrow_mut().push(words);
            Ret {
                eax: reorder,
                ..Ret::default()
            }
        });
        let built = e.mem.alloc(0x40);
        let built_bones = e.mem.alloc(0x20);
        for (index, name) in [0x6001, 0x6009, 0x6011].into_iter().enumerate() {
            e.mem.set_u32(built_bones + 8 * index as u32, name);
        }
        e.mem.set_u8(built_bones + 4, 1);
        e.mem.set_u32(built + 0x18, built_bones);
        e.mem.set_u32(built + 0x1c, 3);
        let transform = e.mem.alloc(0x40);
        e.mem.set_u32(built + 0x24, transform);
        answering(e, log, 0x00ce_b2c0, move |_, _| built);
        let instance = e.mem.alloc(0x10);
        answering(e, log, 0x00ce_a810, move |_, _| instance);
        answering(e, log, 0x00ec_7750, |_, a| {
            u32::from(a[1] == INIT_HEAD_NAME && (a[0] == 0x6008 || a[0] == 0x6010))
        });
        let controller = e.mem.alloc(0x10);
        let controller_floats = e.mem.alloc(0x30);
        e.mem.set_u32(controller, controller_floats);
        answering(e, log, 0x00cd_b400, move |_, _| controller);
        for index in 0..12 {
            let bits = if index == 1 {
                0x7f80_0001
            } else {
                0x3f80_0000 + index
            };
            e.mem.set_u32(0x0126_7c7c + 0xc * index, bits);
        }
        answering(e, log, 0x00cd_d390, |_, _| 3);
        let params = Captures::default();
        let kept = Rc::clone(&params);
        let log_mapping = Rc::clone(log);
        e.register_double(0x00ce_61c0, move |e, a| {
            log_mapping.borrow_mut().push((0x00ce_61c0, a.to_vec()));
            kept.borrow_mut().push(vec![
                e.mem.u32(a[0]),
                e.mem.u32(a[0] + 4),
                u32::from(e.mem.u8(a[0] + 0x39)),
            ]);
            Ret::default()
        });
        answering(e, log, 0x00ce_4a20, |_, a| a[0] + 0x10);
        let mapper_skeleton = e.mem.alloc(0x40);
        let mapper_structure = e.mem.alloc(0x10);
        e.mem.set_u8(mapper_structure + 4, 1);
        e.mem.set_u32(mapper_skeleton + 0x18, mapper_structure);
        let share = e.mem.alloc(0x40);
        e.mem.set_u32(share + 0xc, mapper_skeleton);
        let this = e.mem.alloc(0x300);
        e.mem.set_u32(this + 0x2a0, INIT_NAME);
        e.mem.set_u32(this + 0x2a4, share);
        InitRig {
            this,
            share,
            collision_node,
            mapper_skeleton,
            mapper_structure,
            built,
            built_bones,
            instance,
            controller,
            controller_floats,
            holder,
            cast_object,
            router,
            allocator,
            arrays,
            params,
            conversions,
            quaternions,
        }
    }
    type Captures = Rc<RefCell<Vec<Vec<u32>>>>;
    const INIT_CAST_TYPE: u32 = 0x0126_83c8;
    const INIT_CURSOR: u32 = 0x0001_0000;
    const INIT_HEAD_NAME: u32 = 0x0101_f604;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct InitRig {
        this: u32,
        share: u32,
        collision_node: u32,
        mapper_skeleton: u32,
        mapper_structure: u32,
        built: u32,
        built_bones: u32,
        instance: u32,
        controller: u32,
        controller_floats: u32,
        holder: u32,
        cast_object: u32,
        router: u32,
        allocator: u32,
        arrays: Captures,
        params: Captures,
        conversions: Captures,
        quaternions: Captures,
    }
    fn answering(
        e: &mut Engine,
        log: &CallLog,
        address: u32,
        mut answer: impl FnMut(&mut Engine, &[u32]) -> u32 + 'static,
    ) {
        let kept = Rc::clone(log);
        e.register_double(address, move |e, a| {
            kept.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: answer(e, a),
                ..Ret::default()
            }
        });
    }
    fn install_ni2hk(e: &mut Engine) {
        e.set_global(SCALE_FACTOR, 0.5f32);
        e.register_double(0x00a6_df40, |_, _| Ret::default());
        e.register_double(0x0056_11c0, |_, _| Ret::default());
    }
    fn install_router(e: &mut Engine, log: &CallLog, cursor: u32) -> (u32, u32) {
        let slots = [
            (4, 0x0900_a004),
            (8, ALLOCATOR_FREE_SIZED),
            (0xc, 0x0900_a00c),
            (0x10, ALLOCATOR_FREE),
        ];
        for (_, double) in slots {
            recorder(e, log, double, 0x2222_0000);
        }
        let allocator = object_with_vtable(e, &slots);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router, cursor);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        (router, allocator)
    }
    fn put_floats(e: &mut Engine, address: u32, values: &[f32]) {
        for (index, value) in values.iter().enumerate() {
            e.mem.set_f32(address + 4 * index as u32, *value);
        }
    }
    fn recorder(e: &mut Engine, log: &CallLog, address: u32, eax: u32) {
        let kept = Rc::clone(log);
        e.register_double(address, move |_, a| {
            kept.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }
    const ALLOCATOR_FREE: u32 = 0x0900_a010;
    const ALLOCATOR_FREE_SIZED: u32 = 0x0900_a008;
    fn object_with_vtable(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x100);
        for (slot, function) in slots {
            e.mem.set_u32(vtable + slot, *function);
        }
        let object = e.mem.alloc(0x400);
        e.mem.set_u32(object, vtable);
        object
    }
    #[test]
    fn bhk_ragdoll_controller_init() {
        Diff::new(entry!(
            0x00c7_e9a0,
            agent_ops::bhkragdollcontroller::bhk_ragdoll_controller_init(Ptr, u32, u32)
        ))
        .goes_by_address(&[
            0x00c8_02d0,
            0x00c8_5750,
            0x00c7_b140,
            0x00ce_a030,
            0x00ce_b2c0,
            0x00c7_4dd0,
            0x00cb_2d90,
            0x00ce_a810,
            0x00cd_b400,
            0x00c7_5460,
            0x00c7_e3b0,
            0x00ce_5310,
            0x00c7_bfd0,
            0x00c7_c2b0,
            0x00c7_9e20,
            0x00ce_4a20,
            0x00ce_5370,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = CallLog::default();
            let rig = init_rig(e, &log, 0, true);
            args![rig.this, INIT_NODE, INIT_NAME].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpboxshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::agent_ops::layouts::HkpBoxShape;
    use engine_typed::havok::{agent_ops, HAVOK};
    const CORNER_SIGNS: u32 = 0x010c_7030;
    const HALF_EXTENTS: u32 = 0x20;
    const MINUS_ONE: u32 = 0x0101_2054;
    const SIGN_MASK: u32 = 0x010c_44d0;
    type Vec4 = [f32; 4];
    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    const SIGNS: [[f32; 4]; 8] = [
        [1.0, 1.0, 1.0, 1.0],
        [-1.0, 1.0, 1.0, 1.0],
        [1.0, -1.0, 1.0, 1.0],
        [-1.0, -1.0, 1.0, 1.0],
        [1.0, 1.0, -1.0, 1.0],
        [-1.0, 1.0, -1.0, 1.0],
        [1.0, -1.0, -1.0, 1.0],
        [-1.0, -1.0, -1.0, 1.0],
    ];
    fn the_box(e: &mut Engine) -> Ptr<HkpBoxShape> {
        let this = e.new_object::<HkpBoxShape>();
        store_vec(e, this.addr() + HALF_EXTENTS, [1.0, 2.0, 3.0, 4.0]);
        e.set(this, HkpBoxShape::m_radius, 0.5);
        this
    }
    fn vector_at(e: &mut Engine, v: Vec4) -> Ptr {
        let address = e.mem.alloc(16);
        store_vec(e, address, v);
        Ptr::new(address)
    }
    #[test]
    fn hkp_box_shape_get_supporting_vertex_impl() {
        Diff::new(entry!(
            0x00c9_dc40,
            agent_ops::hkpboxshape::hkp_box_shape_get_supporting_vertex_impl(
                Ptr<HkpBoxShape>,
                Ptr,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            for (i, signs) in SIGNS.iter().enumerate() {
                store_vec(e, CORNER_SIGNS + 0x10 * i as u32, *signs);
            }
            for lane in 0..4 {
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }
            e.set_global(MINUS_ONE, -1.0f32);

            let this = the_box(e);
            let out = e.mem.alloc(16);

            let direction = vector_at(e, [-1.0, 1.0, -1.0, 0.0]);
            args![this, direction, out].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkragdollpenetrationutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::agent_ops;
    use engine_typed::havok::agent_ops::layouts::BhkRagdollPenetrationUtil;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_GROW: u32 = 0x00c9_0940;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const ERROR_OBJECT: u32 = 0x0126_8360;
    const HALF: u32 = 0x0101_6248;
    const IDENTITY_QUATERNION: u32 = 0x010c_71b0;
    const LANE_MASK_XYZ: u32 = 0x010c_4c10;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MINUS_HALF_VECTOR: u32 = 0x010c_71e0;
    const NO_NAME_TEXT: u32 = 0x010c_30bc;
    const NUB_SUFFIX: u32 = 0x010c_732c;
    const ONE: u32 = 0x0101_2068;
    const QUATERNION_SET_MUL: u32 = 0x00c6_6320;
    const SET_FROM_TRANSFORM_NO_SCALE: u32 = 0x00ce_5070;
    const SIGN_MASK_ALL: u32 = 0x010c_44d0;
    const SIGN_MASK_XYZ: u32 = 0x010c_4c00;
    const STRCAT_S: u32 = 0x00ec_6bd2;
    const STRCPY_S: u32 = 0x00ec_65a6;
    const STREAM_CONSTRUCT: u32 = 0x00cb_1600;
    const STREAM_DESTRUCT: u32 = 0x00cc_00e0;
    const STREAM_WRITE: u32 = 0x00cc_01c0;
    const STRING_DUPLICATE: u32 = 0x00cb_1410;
    const STRING_PTR_ASSIGN: u32 = 0x00cb_0c10;
    const STRING_PTR_ASSIGN_COPY: u32 = 0x00cb_0c30;
    const STRING_PTR_CONSTRUCT: u32 = 0x00cb_0a60;
    const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;
    const STRNCPY_S: u32 = 0x00ec_8d5f;
    const THREE: u32 = 0x0101_7718;
    const TWO_DOUBLE: u32 = 0x0101_1590;
    const UNIT_SCALE_VECTOR: u32 = 0x010c_7170;
    type Vec4 = [f32; 4];
    const ZERO: u32 = 0x0101_1d78;

    fn load_vec(e: &Engine, address: u32) -> Vec4 {
        [
            e.mem.f32(address),
            e.mem.f32(address + 4),
            e.mem.f32(address + 8),
            e.mem.f32(address + 12),
        ]
    }
    fn store_vec(e: &mut Engine, address: u32, vector: Vec4) {
        for (lane, value) in vector.iter().enumerate() {
            e.mem.set_f32(address + 4 * lane as u32, *value);
        }
    }
    fn object_with_slots(e: &mut Engine, vtable: u32, slots: &[(u32, u32)]) -> u32 {
        let mut table = vec![0u32; 0x40];
        for (offset, target) in slots {
            table[(*offset / 4) as usize] = *target;
        }
        e.put_vtable(vtable, &table);
        let object = e.mem.alloc(0x400);
        e.mem.set_u32(object, vtable);
        object
    }
    fn skeleton_doubles(e: &mut Engine) -> crate::Observations<(u32, String)> {
        e.register(STRING_PTR_CONSTRUCT, |_, _| Ret::default());
        e.register(STRING_PTR_DESTRUCT, |_, _| Ret::default());
        e.register_double(SET_FROM_TRANSFORM_NO_SCALE, |e, a| {
            let translation = load_vec(e, a[1] + 0x30);
            store_vec(e, a[0], translation);
            store_vec(e, a[0] + 0x10, [0.0, 0.0, 0.0, 1.0]);
            store_vec(e, a[0] + 0x20, [1.0; 4]);
            Ret::default()
        });
        e.register_double(QUATERNION_SET_MUL, |e, a| {
            store_vec(e, a[0], [7.0, 7.0, 7.0, 7.0]);
            Ret::default()
        });
        e.register_double(STRING_DUPLICATE, |_, a| ret(a[0]));
        let assigned = Rc::new(RefCell::new(Vec::new()));
        let sink = assigned.clone();
        e.register_double(STRING_PTR_ASSIGN, move |e, a| {
            let text = if a[1] == 0 {
                String::new()
            } else {
                String::from_utf8(e.mem.cstr(a[1])).unwrap()
            };
            sink.borrow_mut().push((a[0], text));
            Ret::default()
        });
        e.register(STRING_PTR_ASSIGN_COPY, |_, _| Ret::default());
        e.register_double(STRCPY_S, |e, a| {
            let text = e.mem.cstr(a[2]);
            e.mem.set_cstr(a[0], &text);
            Ret::default()
        });
        e.register_double(STRNCPY_S, |e, a| {
            let text = e.mem.cstr(a[2]);
            e.mem.set_cstr(a[0], &text[..text.len().min(a[3] as usize)]);
            Ret::default()
        });
        e.register_double(STRCAT_S, |e, a| {
            let mut text = e.mem.cstr(a[0]);
            text.extend(e.mem.cstr(a[2]));
            e.mem.set_cstr(a[0], &text);
            Ret::default()
        });
        e.mem.set_cstr(NO_NAME_TEXT, b"No Name");
        e.mem.set_cstr(NUB_SUFFIX, b" Nub");
        assigned
    }
    fn skeleton_scene(e: &mut Engine, shape_kind: u32) -> SkeletonScene {
        install_heap(e);
        let rigid = [e.mem.alloc(0x240), e.mem.alloc(0x240)];
        let name = e.mem.alloc(16);
        e.mem.set_cstr(name, b"Bip01");
        e.mem.set_u32(rigid[0] + 0x74, name | 1);
        put_vec(e, rigid[0] + 0xf0 + 0x30, [1.0, 2.0, 3.0, 0.0]);
        put_vec(e, rigid[1] + 0xf0 + 0x30, [5.0, 5.0, 5.0, 0.0]);
        let bodies = e.mem.alloc(12);
        let data = e.mem.alloc(8);
        e.mem.set_u32(data, rigid[0]);
        e.mem.set_u32(data + 4, rigid[1]);
        e.mem.set_u32(bodies, data);
        e.mem.set_i32(bodies + 4, 2);

        let parents = e.mem.alloc(12);
        let parent_data = e.mem.alloc(4);
        let parent_entry = e.mem.alloc(0x20);
        e.mem.set_u32(parent_entry + 0x18, rigid[0]);
        e.mem.set_u32(parent_data, parent_entry);
        e.mem.set_u32(parents, parent_data);
        e.mem.set_i32(parents + 4, 1);

        let shape = e.mem.alloc(0x40);
        e.mem.set_u32(shape + 0xc, shape_kind);
        e.mem.set_f32(shape + 0x10, 1.5);
        put_vec(e, shape + 0x20, [0.0, 0.0, 0.0, 0.0]);
        put_vec(e, shape + 0x30, [0.0, 0.0, 2.0, 0.0]);
        e.mem.set_u32(rigid[1] + 0x10, shape);
        let record = e.mem.alloc(0x10);
        e.mem.set_u32(record + 8, rigid[1]);
        let record_data = e.mem.alloc(4);
        e.mem.set_u32(record_data, record);
        let extras = e.mem.alloc(0x10);
        e.mem.set_u32(extras + 4, record_data);
        e.mem.set_u32(extras + 8, 1);

        e.set_global(ZERO, 0.0f32);
        e.set_global(ONE, 1.0f32);
        e.set_global(HALF, 0.5f32);
        e.set_global(THREE, 3.0f32);
        e.set_global(TWO_DOUBLE, 2.0f64);
        put_vec(e, MINUS_HALF_VECTOR, [-0.5; 4]);
        put_vec(e, UNIT_SCALE_VECTOR, [1.0; 4]);
        put_vec(e, IDENTITY_QUATERNION, [0.0, 0.0, 0.0, 1.0]);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK_ALL + 4 * lane, 0x8000_0000);
            e.mem.set_u32(
                SIGN_MASK_XYZ + 4 * lane,
                if lane < 3 { 0x8000_0000 } else { 0 },
            );
            e.mem.set_u32(
                LANE_MASK_XYZ + 4 * lane,
                if lane < 3 { 0xffff_ffff } else { 0 },
            );
        }
        SkeletonScene {
            bodies,
            parents,
            extras,
            rigid,
        }
    }
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct SkeletonScene {
        bodies: u32,
        parents: u32,
        extras: u32,
        rigid: [u32; 2],
    }
    fn install_heap(e: &mut Engine) {
        let allocator = object_with_slots(
            e,
            0x0200_0100,
            &[
                (4, 0x0900_0010),
                (8, 0x0900_0011),
                (0xc, 0x0900_0012),
                (0x10, 0x0900_0013),
            ],
        );
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
        e.register_double(0x0900_0010, |e, a| ret(e.mem.alloc(a[1])));
        e.register(0x0900_0011, |_, _| Ret::default());
        e.register_double(0x0900_0012, |e, a| {
            let requested = e.mem.u32(a[1]);
            ret(e.mem.alloc(requested))
        });
        e.register(0x0900_0013, |_, _| Ret::default());

        e.register_double(ARRAY_RESERVE, |e, a| {
            let buffer = e.mem.alloc(a[2] * a[3]);
            e.mem.set_u32(a[1], buffer);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
        e.register_double(ARRAY_GROW, |e, a| {
            let size = e.mem.u32(a[1] + 4);
            let buffer = e.mem.alloc(16 * a[2].max(1));
            for item in 0..size {
                let value = e.mem.u32(e.mem.u32(a[1]) + 4 * item);
                e.mem.set_u32(buffer + 4 * item, value);
            }
            e.mem.set_u32(a[1], buffer);
            e.mem.set_u32(a[1] + 8, 4);
            Ret::default()
        });
    }
    fn put_vec(e: &mut Engine, address: u32, v: Vec4) {
        store_vec(e, address, v);
    }
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    #[test]
    fn bhk_ragdoll_penetration_util_create_skeleton_for_ragdoll() {
        Diff::new(entry!(0x00ca_21c0, agent_ops::bhkragdollpenetrationutil::bhk_ragdoll_penetration_util_create_skeleton_for_ragdoll(Ptr, Ptr, Ptr, Ptr) -> Ptr)).goes_by_address(&[0x00c8_5750,0x00c9_08c0,0x00ce_5070,0x00cb_1410,0x00c6_6320,0x00cb_1600,0x00cc_01c0,0x00cc_00e0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let scene = skeleton_scene(e, 4);
        let _assigned = skeleton_doubles(e);

        let reporter = object_with_slots(e, 0x0300_9000, &[(0xc, 0x0900_0900)]);
        e.set_global(ERROR_OBJECT, reporter);
        e.register(0x0900_0900, |_, _| Ret::default());
        e.register(STREAM_CONSTRUCT, |_, _| Ret::default());
        e.register(STREAM_WRITE, |_, _| Ret::default());
        e.register(STREAM_DESTRUCT, |_, _| Ret::default());

        let util = e.new_object::<BhkRagdollPenetrationUtil>();
args![util, scene.bodies, scene.parents, scene.extras].to_vec()
}).run().assert_same();
    }
}

mod bhkforcecontroller {
    const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
    const CLONE_LOCK: u32 = 0x00c8_76f0;
    const CLONE_UNLOCK: u32 = 0x00c8_7700;
    const SCOPE_WORD: u32 = 0x02b4;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::agent_ops;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const BASE_CONSTRUCT: u32 = 0x00a6_d220;
    const CONTROLLER_VTABLE: u32 = 0x010c_8a2c;
    const DEFAULT_VECTOR: u32 = 0x0126_7e30;
    const FIND_CONTROLLER: u32 = 0x00a5_c570;
    const GET_MAGNITUDE: u32 = 0x0062_ab20;
    const IS_KIND_OF: u32 = 0x0065_3290;
    const MAGNITUDE_FACTOR: u32 = 0x011b_1d3c;
    const SPEED_FACTOR: u32 = 0x0101_de30;
    const STORED_LIMIT: u32 = 0x0101_df44;
    const STORED_STEP: u32 = 0x0101_5f5c;
    fn add_force_doubles(e: &mut Engine) {
        allocator_doubles(e);
        e.register(BASE_CONSTRUCT, |_, _| Ret::default());
        e.register(IS_KIND_OF, |e, _| Ret {
            eax: e.mem.u32(0x0900_1000),
            ..Ret::default()
        });
        e.register(GET_MAGNITUDE, |_, _| Ret {
            st0: 4.0,
            ..Ret::default()
        });
        e.register(0x0900_0098, |_, _| Ret::default());
        e.register(0x0900_008c, |_, _| Ret::default());
        e.map(CONTROLLER_VTABLE, 0x100);
        e.mem.set_u32(CONTROLLER_VTABLE + 0x98, 0x0900_0098);
        e.mem.set_u32(CONTROLLER_VTABLE + 0x8c, 0x0900_008c);
        e.map(0x0900_1000, 4);
        e.map(DEFAULT_VECTOR, 0x10);
        constant(e, MAGNITUDE_FACTOR, 0.5);
        constant(e, STORED_LIMIT, 0.25);
        constant(e, STORED_STEP, 3.0);
        e.map(SPEED_FACTOR, 8);
        e.mem.set_f64(SPEED_FACTOR, 0.75);
    }
    fn force_node(e: &mut Engine) -> u32 {
        let node = e.mem.alloc(0x40);
        let inner = e.mem.alloc(0x10);
        let cast = e.mem.alloc(0x30);
        let holder = e.mem.alloc(0x20);
        let source = e.mem.alloc(0x200);
        e.mem.set_u32(node + 0x1c, inner);
        e.mem.set_u32(cast + 0x10, holder);
        e.mem.set_u32(holder + 8, source);
        e.mem.set_f32(source + 0x194, 2.0);
        e.mem.set_u32(0x0900_1000, cast);
        node
    }
    pub(crate) fn allocator_doubles(e: &mut Engine) {
        let router = e.mem.alloc(0x20);
        let allocator = e.mem.alloc(0x10);
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.mem.set_u32(allocator, vtable);
        e.mem.set_u32(vtable + 4, 0x0900_0f04);
        e.mem.set_u32(vtable + 8, 0x0900_0f08);
        e.map(ROUTER_CELL, 4);
        e.mem.set_u32(ROUTER_CELL, router);
        e.register(MEMORY_ROUTER, |e, _| Ret {
            eax: e.mem.u32(ROUTER_CELL),
            ..Ret::default()
        });
        e.register(0x0900_0f04, |e, a| Ret {
            eax: e.mem.alloc(a[1] + 8),
            ..Ret::default()
        });
        e.register(0x0900_0f08, |_, _| Ret::default());
        const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
        e.register(HEAP_ALLOCATE, |e, a| Ret {
            eax: e.mem.alloc(a[0]),
            ..Ret::default()
        });
        e.register(MEMORY_MANAGER_ALLOCATE, |e, a| Ret {
            eax: e.mem.alloc(a[1] + 0x20) + 3,
            ..Ret::default()
        });
        e.register(CLONE_LOCK, |_, _| Ret::default());
        e.register(CLONE_UNLOCK, |_, _| Ret::default());
    }
    fn constant(e: &mut Engine, address: u32, value: f32) {
        e.map(address, 8);
        e.mem.set_f32(address, value);
    }
    const ROUTER_CELL: u32 = 0x0900_0f00;
    #[test]
    fn first_add_force_creates_a_controller_and_stores_the_scaled_vector() {
        Diff::new(entry!(0x00cb_9320, agent_ops::bhkforcecontroller::first_add_force_creates_a_controller_and_stores_the_scaled_vector(u32, u32, u32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{




        add_force_doubles(e);
        e.register(FIND_CONTROLLER, |_, _| Ret::default());
        let node = force_node(e);
        let vector = e.mem.alloc(0x20);
        for lane in 0..4 {
            e.mem.set_f32(vector + 4 * lane, 1.0 + lane as f32);
        }
args![node, vector, 0u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn second_add_force_uses_the_other_lane_formula_and_the_limit_argument() {
        Diff::new(entry!(0x00cb_94a0, agent_ops::bhkforcecontroller::second_add_force_uses_the_other_lane_formula_and_the_limit_argument(u32, u32, f32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{




        add_force_doubles(e);
        e.register(FIND_CONTROLLER, |_, _| Ret::default());
        let node = force_node(e);
        let vector = e.mem.alloc(0x20);
        for lane in 0..4 {
            e.mem.set_f32(vector + 4 * lane, 1.0 + lane as f32);
        }
        let tls = e.tls();
        e.mem.set_u32(tls + SCOPE_WORD, 9);
args![node, vector, 0.125f32].to_vec()
}).run().assert_same();
    }
}

mod hkvisualdebugger {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::agent_ops;
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::collections::VecDeque;
    use std::rc::Rc;
    const ARCHIVE_STREAM_WRITER: u32 = 0x00d6_0800;
    const ARCHIVE_WRITE32U: u32 = 0x00d6_0960;
    const ARCHIVE_WRITE_FLAG: u32 = 0x00d6_05d0;
    const ARCHIVE_WRITE_FLOAT32: u32 = 0x00d6_09c0;
    const ERROR_HANDLER: u32 = 0x0126_8360;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const OSTREAM_CONSTRUCT: u32 = 0x00cb_1600;
    const OSTREAM_DESTRUCT: u32 = 0x00cc_00e0;
    const OSTREAM_INT: u32 = 0x00cc_0280;
    const OSTREAM_TEXT: u32 = 0x00cc_01c0;
    const SERVER_FACTORY: u32 = 0x011b_3df0;
    const DOUBLES: u32 = 0x0067_0000;
    type Events = crate::Observations<(&'static str, Vec<u32>)>;
    const SERVER_TABLE: u32 = 0x0065_0000;
    fn install_world(e: &mut Engine, events: &Events) -> u32 {
        e.map(ERROR_HANDLER, 4);
        let handler = e.mem.alloc(8);
        e.mem.set_u32(ERROR_HANDLER, handler);
        e.mem.set_u32(handler, HANDLER_TABLE);
        let mut table = vec![0u32; 9];
        table[3] = DOUBLES;
        table[7] = DOUBLES + 0x10;
        table[8] = DOUBLES + 0x20;
        e.put_vtable(HANDLER_TABLE, &table);
        tag_calls(e, events, DOUBLES, "report", 0);
        tag_calls(e, events, DOUBLES + 0x10, "begin", 0);
        tag_calls(e, events, DOUBLES + 0x20, "end", 0);
        tag_calls(e, events, OSTREAM_CONSTRUCT, "construct", 0);
        for (address, tag) in [(OSTREAM_TEXT, "text"), (OSTREAM_INT, "int")] {
            let kept = events.clone();
            e.register_double(address, move |_, a| {
                kept.borrow_mut().push((tag, a.to_vec()));
                Ret {
                    eax: a[0] + 1,
                    ..Ret::default()
                }
            });
        }
        tag_calls(e, events, OSTREAM_DESTRUCT, "destruct", 0);

        e.map(ALLOCATOR_OBJECT, 0x100);
        e.mem.set_u32(ALLOCATOR_OBJECT, ALLOCATOR_TABLE);
        let mut table = vec![0u32; 5];
        table[1] = DOUBLES + 0x30;
        table[3] = DOUBLES + 0x40;
        table[4] = DOUBLES + 0x50;
        e.put_vtable(ALLOCATOR_TABLE, &table);
        let kept = events.clone();
        e.register_double(DOUBLES + 0x30, move |e, a| {
            kept.borrow_mut().push(("alloc", a.to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let kept = events.clone();
        e.register_double(DOUBLES + 0x40, move |e, a| {
            kept.borrow_mut().push(("buf_alloc", a.to_vec()));
            let size = e.mem.u32(a[1]);
            Ret {
                eax: e.mem.alloc(size),
                ..Ret::default()
            }
        });
        tag_calls(e, events, DOUBLES + 0x50, "free", 0);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, ALLOCATOR_OBJECT);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });

        let writer = e.mem.alloc(8);
        e.mem.set_u32(writer, WRITER_TABLE);
        let mut table = vec![0u32; 6];
        table[5] = DOUBLES + 0x60;
        e.put_vtable(WRITER_TABLE, &table);
        tag_calls(e, events, DOUBLES + 0x60, "flush", 0);
        tag_calls(e, events, ARCHIVE_STREAM_WRITER, "stream_writer", writer);
        tag_calls(e, events, ARCHIVE_WRITE32U, "write32u", 0);
        tag_calls(e, events, ARCHIVE_WRITE_FLAG, "write_flag", 0);
        tag_calls(e, events, ARCHIVE_WRITE_FLOAT32, "write_float", 0);
        handler
    }
    fn tag_calls(e: &mut Engine, events: &Events, addr: u32, tag: &'static str, answer: u32) {
        let kept = events.clone();
        e.register_double(addr, move |_, a| {
            kept.borrow_mut().push((tag, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }
    const ALLOCATOR_OBJECT: u32 = 0x0062_0000;
    const ALLOCATOR_TABLE: u32 = 0x0062_1000;
    const HANDLER_TABLE: u32 = 0x0061_0000;
    const WRITER_TABLE: u32 = 0x0064_0000;
    const DEFAULT_STEP: u32 = 0x0101_e57c;
    const DIVIDE64: u32 = 0x00d6_0550;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const STEP_EPSILON: u32 = 0x0104_da4c;
    const THOUSAND: u32 = 0x0101_7b70;
    const TICKS_PER_SECOND: u32 = 0x00d6_0580;
    const TICK_COUNTER: u32 = 0x00d6_0570;
    type Lives = Rc<RefCell<HashMap<u32, VecDeque<bool>>>>;
    fn debugger_with(e: &mut Engine, clients: &[(u32, u32)]) -> u32 {
        let this = e.mem.alloc(0x90);
        let data = e.mem.alloc(8 * clients.len() as u32 + 8);
        for (index, (id, client)) in clients.iter().enumerate() {
            e.mem.set_u32(data + 8 * index as u32, *id);
            e.mem.set_u32(data + 8 * index as u32 + 4, *client);
        }
        e.mem.set_u32(this + 0x10, data);
        e.mem.set_u32(this + 0x14, clients.len() as u32);
        e.mem
            .set_u32(this + 0x18, 0x4000_0000 + clients.len() as u32 + 4);
        this
    }
    fn install_client(e: &mut Engine, lives: &Lives, answers: &[bool]) -> u32 {
        let client = e.mem.alloc(0x50);
        e.mem.set_u32(client + 0xc, EMBEDDED_TABLE);
        e.mem.set_u32(client + 0x18, client + 0x40);
        lives
            .borrow_mut()
            .insert(client + 0xc, answers.iter().copied().collect());
        client
    }
    fn install_clock(e: &mut Engine, events: &Events) {
        let ticks = Rc::new(RefCell::new(1000u64));
        e.register_double(TICK_COUNTER, move |_, _| {
            let mut now = ticks.borrow_mut();
            let value = *now;
            *now += 100;
            Ret {
                eax: value as u32,
                edx: (value >> 32) as u32,
                ..Ret::default()
            }
        });
        e.register(TICKS_PER_SECOND, |_, _| Ret {
            eax: 10,
            ..Ret::default()
        });
        let kept = events.clone();
        e.register_double(DIVIDE64, move |_, a| {
            kept.borrow_mut().push(("divide", a.to_vec()));
            Ret {
                st0: 0.25,
                ..Ret::default()
            }
        });
        e.map(THOUSAND, 8);
        e.mem.set_f64(THOUSAND, 1000.0);
        e.map(DEFAULT_STEP, 4);
        e.mem.set_f32(DEFAULT_STEP, 16.0);
        e.map(STEP_EPSILON, 4);
        e.mem.set_f32(STEP_EPSILON, 1.0e-6);
    }
    fn install_embedded_table(e: &mut Engine, events: &Events, lives: &Lives) {
        let mut table = vec![0u32; 7];
        table[2] = DOUBLES + 0x70;
        table[4] = DOUBLES + 0x80;
        table[6] = DOUBLES + 0x90;
        e.put_vtable(EMBEDDED_TABLE, &table);
        let lives = lives.clone();
        let kept = events.clone();
        e.register_double(DOUBLES + 0x80, move |_, a| {
            let mut lives = lives.borrow_mut();
            let queue = lives.get_mut(&a[0]).expect("a known client");
            let answer = if queue.len() > 1 {
                queue.pop_front().unwrap()
            } else {
                queue[0]
            };
            kept.borrow_mut()
                .push(("alive", vec![a[0], u32::from(answer)]));
            Ret {
                eax: u32::from(answer),
                ..Ret::default()
            }
        });
        tag_calls(e, events, DOUBLES + 0x90, "send_step", 0);

        e.register(DOUBLES + 0x70, |_, a| Ret {
            eax: if a[1] < 0x100 { a[1] } else { u32::MAX },
            ..Ret::default()
        });
        tag_calls(e, events, DOUBLES + 0xa0, "select", 0);
    }
    fn log_calls_to(e: &mut Engine, addr: u32) -> Log {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let kept = log.clone();
        e.register_double(addr, move |_, a| {
            kept.borrow_mut().push(a.to_vec());
            Ret::default()
        });
        log
    }
    const EMBEDDED_TABLE: u32 = 0x0063_0000;
    type Log = Rc<RefCell<Vec<Vec<u32>>>>;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const CLIENT_CONSTRUCT: u32 = 0x00d6_0f30;
    const CLIENT_START: u32 = 0x00d6_0d80;
    const SEND_VERSION_INFORMATION: u32 = 0x00d6_1290;
    fn install_client_factory(e: &mut Engine, events: &Events, lives: &Lives) -> Rc<RefCell<u32>> {
        let mut table = vec![0u32; 5];
        table[2] = DOUBLES + 0x70;
        table[4] = DOUBLES + 0xa0;
        e.put_vtable(FINDER_TABLE, &table);
        let made = Rc::new(RefCell::new(0u32));
        let kept_made = made.clone();
        let lives = lives.clone();
        let kept = events.clone();
        e.register_double(CLIENT_CONSTRUCT, move |e, a| {
            kept.borrow_mut().push(("construct_client", a.to_vec()));
            let client = a[0];
            e.mem.set_u32(client + 8, FINDER_TABLE);
            e.mem.set_u32(client + 0xc, EMBEDDED_TABLE);
            e.mem.set_u32(client + 0x18, client + 0x40);
            lives
                .borrow_mut()
                .insert(client + 0xc, VecDeque::from([true]));
            *kept_made.borrow_mut() = client;
            Ret {
                eax: client,
                ..Ret::default()
            }
        });
        tag_calls(e, events, CLIENT_START, "start", 0);
        tag_calls(e, events, SEND_VERSION_INFORMATION, "version", 0);
        made
    }
    fn install_reserve(e: &mut Engine, events: &Events) {
        let kept = events.clone();
        e.register_double(ARRAY_RESERVE, move |e, a| {
            kept.borrow_mut().push(("reserve", a.to_vec()));
            let data = e.mem.alloc(a[2] * a[3]);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
    }
    const FINDER_TABLE: u32 = 0x006a_0000;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const REGISTER_COMMON_PROCESSES: u32 = 0x00d6_1420;
    const STRING_PTR_ASSIGN_TEXT: u32 = 0x00cb_0c10;
    const STRING_PTR_CONSTRUCT: u32 = 0x00cb_0a60;
    const PROCESS_TABLE: u32 = 0x0066_0000;
    #[test]
    fn hk_visual_debugger_serve() {
        Diff::new(entry!(
            0x00cd_0d00,
            agent_ops::hkvisualdebugger::hk_visual_debugger_serve(Ptr, u32)
        ))
        .goes_by_address(&[0x00cb_1600, 0x00cc_01c0, 0x00cc_00e0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let events: Events = Rc::new(RefCell::new(Vec::new()));
            let _handler = install_world(e, &events);
            let server = e.mem.alloc(8);
            e.mem.set_u32(server, SERVER_TABLE);
            let mut table = vec![0u32; 9];
            table[8] = DOUBLES + 0xb0;
            e.put_vtable(SERVER_TABLE, &table);
            tag_calls(e, &events, DOUBLES + 0xb0, "listen", 0);
            e.map(SERVER_FACTORY, 4);
            e.mem.set_u32(SERVER_FACTORY, DOUBLES + 0xc0);
            tag_calls(e, &events, DOUBLES + 0xc0, "factory", server);
            let this = e.mem.alloc(0x90);
            args![this, 25001u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_visual_debugger_step() {
        Diff::new(entry!(
            0x00cd_0ec0,
            agent_ops::hkvisualdebugger::hk_visual_debugger_step(Ptr, f32)
        ))
        .goes_by_address(&[
            0x00cd_0e00,
            0x00cb_1600,
            0x00cc_01c0,
            0x00cc_00e0,
            0x00cd_0e60,
            0x00d6_0570,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let events: Events = Rc::new(RefCell::new(Vec::new()));
            let lives: Lives = Rc::new(RefCell::new(HashMap::new()));
            let _handler = install_world(e, &events);
            install_embedded_table(e, &events, &lives);
            install_clock(e, &events);
            let _removed = log_calls_to(e, REMOVE_REFERENCE);
            let steady = install_client(e, &lives, &[true]);

            let dying = install_client(e, &lives, &[true, true, false]);
            let this = debugger_with(e, &[(0x31, steady), (0x32, dying)]);

            e.mem.set_u32(this, 0x0068_0000);
            let mut table = vec![0u32; 5];
            table[4] = DOUBLES + 0xd0;
            e.put_vtable(0x0068_0000, &table);
            tag_calls(e, &events, DOUBLES + 0xd0, "poll", 0);
            args![this, 0.5f32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_visual_debugger_shutdown() {
        Diff::new(entry!(
            0x00cd_11a0,
            agent_ops::hkvisualdebugger::hk_visual_debugger_shutdown(Ptr)
        ))
        .goes_by_address(&[
            0x00cd_0e00,
            0x00cd_0e60,
            0x00cb_1600,
            0x00cc_01c0,
            0x00cc_00e0,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let events: Events = Rc::new(RefCell::new(Vec::new()));
            let lives: Lives = Rc::new(RefCell::new(HashMap::new()));
            let _handler = install_world(e, &events);
            install_embedded_table(e, &events, &lives);
            let _removed = log_calls_to(e, REMOVE_REFERENCE);
            let first = install_client(e, &lives, &[true]);
            let second = install_client(e, &lives, &[false]);
            let this = debugger_with(e, &[(0x41, first), (0x42, second)]);
            let server = e.mem.alloc(8);
            e.mem.set_u32(server, SERVER_TABLE);
            let mut table = vec![0u32; 2];
            table[0] = DOUBLES + 0xe0;
            e.put_vtable(SERVER_TABLE, &table);
            tag_calls(e, &events, DOUBLES + 0xe0, "delete_server", 0);
            e.mem.set_u32(this + 8, server);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_visual_debugger_poll_for_new_clients() {
        Diff::new(entry!(
            0x00cd_1520,
            agent_ops::hkvisualdebugger::hk_visual_debugger_poll_for_new_clients(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let events: Events = Rc::new(RefCell::new(Vec::new()));
            let lives: Lives = Rc::new(RefCell::new(HashMap::new()));
            let _handler = install_world(e, &events);
            install_embedded_table(e, &events, &lives);
            install_reserve(e, &events);
            install_client_factory(e, &events, &lives);
            install_clock(e, &events);
            let this = e.mem.alloc(0x90);

            e.mem.set_u8(this + 0xc, 1);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_visual_debugger_hk_visual_debugger() {
        Diff::new(entry!(0x00cd_1780, agent_ops::hkvisualdebugger::hk_visual_debugger_hk_visual_debugger(Ptr, Ptr, u32) -> Ptr)).goes_by_address(&[0x00c8_5750,0x00cb_1600,0x00cc_01c0,0x00cc_00e0,0x00d6_1420,0x00cd_12e0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let events: Events = Rc::new(RefCell::new(Vec::new()));
        let _handler = install_world(e, &events);
        tag_calls(e, &events, REGISTER_COMMON_PROCESSES, "register", 0);
        tag_calls(e, &events, STRING_PTR_CONSTRUCT, "construct_string", 0);
        tag_calls(e, &events, STRING_PTR_ASSIGN_TEXT, "assign_text", 0);
        tag_calls(e, &events, ADD_REFERENCE, "add_reference", 0);
        let kept = events.clone();
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            kept.borrow_mut().push(("grow", a.to_vec()));
            let data = e.mem.alloc(16);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 8, 4);
            Ret::default()
        });

        let mut table = vec![0u32; 3];
        table[2] = DOUBLES + 0x100;
        e.put_vtable(PROCESS_TABLE, &table);
        tag_calls(e, &events, DOUBLES + 0x100, "attach", 0);
        let process_a = e.mem.alloc(8);
        let process_b = e.mem.alloc(8);
        e.mem.set_u32(process_a, PROCESS_TABLE);
        e.mem.set_u32(process_b, PROCESS_TABLE);
        let array = e.mem.alloc(0x10);
        let words = e.mem.alloc(8);
        e.mem.set_u32(words, process_a);
        e.mem.set_u32(words + 4, process_b);
        e.mem.set_u32(array, words);
        e.mem.set_u32(array + 4, 2);
        let this = e.mem.alloc(0x90);
        e.mem.write(this, &[0xee; 0x90]);
args![this, array, 0x777u32].to_vec()
}).run().assert_same();
    }
}

mod hkaragdollutils {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::agent_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const SINK: u32 = 0x0126_8360;
    const TEXT_BUILDER_APPEND: u32 = 0x00cc_01c0;
    const TEXT_BUILDER_APPEND_INT: u32 = 0x00cc_0280;
    const TEXT_BUILDER_APPEND_STRING_PTR: u32 = 0x00cc_05a0;
    const TEXT_BUILDER_CONSTRUCT: u32 = 0x00cb_1600;
    const TEXT_BUILDER_DESTRUCT: u32 = 0x00cc_00e0;
    fn constraint(e: &mut Engine, kind: u32) -> u32 {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x20, TYPE_SLOT + kind);
        let data = e.mem.alloc(0x100);
        e.mem.set_u32(data, vtable);
        let constraint = e.mem.alloc(0x40);
        e.mem.set_u32(constraint + 0xc, data);
        constraint
    }
    fn install_text(e: &mut Engine) -> u32 {
        for address in [
            TEXT_BUILDER_CONSTRUCT,
            TEXT_BUILDER_APPEND,
            TEXT_BUILDER_APPEND_INT,
            TEXT_BUILDER_APPEND_STRING_PTR,
            TEXT_BUILDER_DESTRUCT,
        ] {
            answer_this(e, address);
        }
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0xc, SINK_REPORT);
        e.mem.set_u32(vtable + 0x10, SINK_SET_ENABLED);
        e.mem.set_u32(vtable + 0x14, SINK_IS_ENABLED);
        let sink = e.mem.alloc(0x10);
        e.mem.set_u32(sink, vtable);
        e.mem.set_u32(SINK, sink);
        answer(e, SINK_REPORT, 0);
        answer(e, SINK_SET_ENABLED, 0);
        e.register_double(SINK_IS_ENABLED, |e, a| {
            e.mem.set_u8(a[1], 1);
            Ret::default()
        });
        sink
    }
    fn install_types(e: &mut Engine) {
        for kind in 0..=10 {
            answer(e, TYPE_SLOT + kind, kind);
        }
    }
    const SINK_IS_ENABLED: u32 = 0x0900_2014;
    const SINK_REPORT: u32 = 0x0900_200c;
    const SINK_SET_ENABLED: u32 = 0x0900_2010;
    const TYPE_SLOT: u32 = 0x0900_1000;
    fn answer(e: &mut Engine, address: u32, value: u32) {
        e.register_double(address, move |_, _| Ret {
            eax: value,
            ..Ret::default()
        });
    }
    fn answer_this(e: &mut Engine, address: u32) {
        e.register_double(address, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
    }
    fn data_of(e: &Engine, constraint: u32) -> u32 {
        e.mem.u32(constraint + 0xc)
    }
    const SET_TRANSFORMED_INVERSE_POS: u32 = 0x00c7_f690;
    fn list(e: &mut Engine, items: &[u32]) -> u32 {
        array(e, items, items.len() as u32, 0)
    }
    fn record_inverse_pos(e: &mut Engine) -> crate::Observations<(Vec<u32>, Vec<u32>)> {
        let log = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&log);
        e.register_double(SET_TRANSFORMED_INVERSE_POS, move |e, a| {
            let position = words(e, a[2], 4);
            sink.borrow_mut().push((a.to_vec(), position));
            Ret::default()
        });
        log
    }
    fn array(e: &mut Engine, items: &[u32], capacity_word: u32, room: u32) -> u32 {
        let data = e.mem.alloc(4 * room.max(items.len() as u32).max(1));
        for (index, item) in items.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *item);
        }
        let header = e.mem.alloc(12);
        e.mem.set_u32(header, data);
        e.mem.set_u32(header + 4, items.len() as u32);
        e.mem.set_u32(header + 8, capacity_word);
        header
    }
    fn words(e: &Engine, address: u32, count: u32) -> Vec<u32> {
        (0..count)
            .map(|word| e.mem.u32(address + 4 * word))
            .collect()
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    const ARRAY_GROW: u32 = 0x00c9_0940;
    const RAGDOLL_INSTANCE_CONSTRUCT: u32 = 0x00ce_2510;
    const STR_CMP: u32 = 0x00cb_0fa0;
    const ALLOCATE_SLOT: u32 = 0x0900_3004;
    fn instance_setup(e: &mut Engine) -> (u32, Built) {
        install_text(e);
        let (router, _) = install_arrays(e);
        e.register_double(STR_CMP, |e, a| Ret {
            eax: u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])),
            ..Ret::default()
        });
        let built: Built = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&built);
        e.register_double(RAGDOLL_INSTANCE_CONSTRUCT, move |e, a| {
            sink.borrow_mut().push((
                a[3],
                contents(e, a[1]),
                contents(e, a[2]),
                contents(e, a[4]),
            ));
            Ret {
                eax: 0x7777,
                ..Ret::default()
            }
        });
        (router, built)
    }
    fn link(e: &mut Engine, first: u32, second: u32) -> u32 {
        let link = e.mem.alloc(0x20);
        e.mem.set_u32(link + 0x14, first);
        e.mem.set_u32(link + 0x18, second);
        link
    }
    fn make_skeleton(e: &mut Engine, names: &[Option<&[u8]>], parents: &[u16]) -> u32 {
        let skeleton = e.mem.alloc(0x50);
        e.mem.set_u32(skeleton + 0x1c, names.len() as u32);
        let bones = e.mem.alloc(8 * names.len() as u32);
        for (index, name) in names.iter().enumerate() {
            if let Some(name) = name {
                let at = text(e, name);
                e.mem.set_u32(bones + 8 * index as u32, at);
            }
        }
        e.mem.set_u32(skeleton + 0x18, bones);
        let table = e.mem.alloc(2 * parents.len() as u32);
        for (index, parent) in parents.iter().enumerate() {
            e.mem.set_u16(table + 2 * index as u32, *parent);
        }
        e.mem.set_u32(skeleton + 0xc, table);
        skeleton
    }
    fn rigid_body(e: &mut Engine, name: Option<&[u8]>) -> u32 {
        let body = e.mem.alloc(0x200);
        if let Some(name) = name {
            let at = text(e, name);
            e.mem.set_u32(body + 0x74, at);
        }
        body
    }
    type Built = crate::Observations<(u32, Vec<u32>, Vec<u32>, Vec<u32>)>;
    fn contents(e: &Engine, header: u32) -> Vec<u32> {
        words(e, e.mem.u32(header), e.mem.u32(header + 4))
    }
    fn install_arrays(e: &mut Engine) -> (u32, u32) {
        let (router, allocator) = install_router(e);
        e.register_double(BUFFER_SLOT, |e, a| {
            let requested = e.mem.u32(a[1]);
            e.mem.set_u32(a[1], requested + 4);
            Ret {
                eax: e.mem.alloc(requested + 4),
                ..Ret::default()
            }
        });
        e.register_double(ARRAY_GROW, |e, a| {
            let buffer = e.mem.alloc(0x40);
            e.mem.set_u32(a[1], buffer);
            e.mem.set_u32(a[1] + 8, 16);
            Ret::default()
        });
        (router, allocator)
    }
    fn text(e: &mut Engine, value: &[u8]) -> u32 {
        let at = e.mem.alloc(value.len() as u32 + 1);
        e.mem.set_cstr(at, value);
        at
    }
    const BUFFER_SLOT: u32 = 0x0900_300c;
    fn install_router(e: &mut Engine) -> (u32, u32) {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 4, ALLOCATE_SLOT);
        e.mem.set_u32(vtable + 0xc, BUFFER_SLOT);
        e.mem.set_u32(vtable + 0x10, FREE_SLOT);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        let stack = e.mem.alloc(0x1000);
        e.mem.set_u32(router, stack);
        e.mem.set_u32(router + 0x10, allocator);
        answer(e, MEMORY_ROUTER, router);
        answer(e, FREE_SLOT, 0);
        (router, allocator)
    }
    const FREE_SLOT: u32 = 0x0900_3010;
    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;
    #[test]
    fn an_unsupported_constraint_type_is_reported_when_asked() {
        Diff::new(entry!(0x00ce_9ba0, agent_ops::hkaragdollutils::an_unsupported_constraint_type_is_reported_when_asked(Ptr, u8) -> bool)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);


        install_types(e);
        install_text(e);
        let kind = [3, 4, 5, 9][0];
            let c = constraint(e, kind);
args![c, 0u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_pivots_sit_at_a_type_dependent_offset_of_the_data() {
        Diff::new(entry!(0x00ce_9c40, agent_ops::hkaragdollutils::the_pivots_sit_at_a_type_dependent_offset_of_the_data(Ptr) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);


        install_types(e);
        install_text(e);
        let (kind, _first, _second) = [
            (0u32, Some(0x20u32), Some(0x30u32)),
            (1, Some(0x50), Some(0x90)),
            (2, Some(0x50), Some(0x90)),
            (6, Some(0x50), Some(0x90)),
            (7, Some(0x50), Some(0x90)),
            (8, Some(0x20), Some(0x20)),
            (3, None, None),
            (9, None, None),
        ][0];
            let c = constraint(e, kind);
            let _data = data_of(e, c);
args![c].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_pivots_sit_at_a_type_dependent_offset_of_the_data_ov2() {
        Diff::new(entry!(0x00ce_9cf0, agent_ops::hkaragdollutils::the_pivots_sit_at_a_type_dependent_offset_of_the_data_ov2(Ptr) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);


        install_types(e);
        install_text(e);
        let (kind, _first, _second) = [
            (0u32, Some(0x20u32), Some(0x30u32)),
            (1, Some(0x50), Some(0x90)),
            (2, Some(0x50), Some(0x90)),
            (6, Some(0x50), Some(0x90)),
            (7, Some(0x50), Some(0x90)),
            (8, Some(0x20), Some(0x20)),
            (3, None, None),
            (9, None, None),
        ][0];
            let c = constraint(e, kind);
            let _data = data_of(e, c);

args![c].to_vec()
}).run().assert_same();
    }

    #[test]
    fn aligning_a_constraint_clears_pivot_a_and_moves_pivot_b_into_the_second_bodys_space() {
        Diff::new(entry!(0x00ce_9e90, agent_ops::hkaragdollutils::aligning_a_constraint_clears_pivot_a_and_moves_pivot_b_into_the_second_bodys_space(Ptr) -> u32)).goes_by_address(&[0x00ce_9ba0,0x00ce_9c40,0x00ce_9cf0,0x00c7_f690]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);


        install_types(e);
        install_text(e);
        let _log = record_inverse_pos(e);
        let c = constraint(e, 0);
        let (body_a, body_b) = (e.mem.alloc(0x200), e.mem.alloc(0x200));
        e.mem.set_u32(c + 0x14, body_a);
        e.mem.set_u32(c + 0x18, body_b);
        store_vec(e, body_a + 0x120, [1.0, 2.0, 3.0, 4.0]);
        let data = data_of(e, c);
        store_vec(e, data + 0x20, [9.0, 9.0, 9.0, 9.0]);
        let constraints = list(e, &[c]);
args![constraints].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hka_ragdoll_utils_create_ragdoll_instance_from_skeleton() {
        Diff::new(entry!(0x00ce_a810, agent_ops::hkaragdollutils::hka_ragdoll_utils_create_ragdoll_instance_from_skeleton(Ptr, Ptr, Ptr) -> u32)).goes_by_address(&[0x00c8_5750,0x00cb_0fa0,0x00ce_2510]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);


        let (router, _built) = instance_setup(e);
        let block = e.mem.alloc(0x40);
        answer(e, ALLOCATE_SLOT, block);
        let _before = e.mem.u32(router);
        let names: [&[u8]; 3] = [b"root", b"spine", b"head"];
        let skeleton = make_skeleton(e, &names.map(Some), &[0xffff, 0, 1]);
        let bodies_list: Vec<u32> = names
            .iter()
            .map(|name| rigid_body(e, Some(*name)))
            .collect();
        let c1 = link(e, bodies_list[1], bodies_list[0]);
        let c2 = link(e, bodies_list[2], bodies_list[1]);
        let bodies = list(e, &bodies_list);
        let constraints = list(e, &[c1, c2]);
args![skeleton, bodies, constraints].to_vec()
}).run().assert_same();
    }
}

mod hkpentitycallbackutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::agent_ops;
    use engine_typed::havok::agent_ops::layouts::HkpEntityCallbacks;
    const MONITOR_SLOT: u32 = 0x0126_835c;
    const SORT_CONSTRAINTS_SLAVES: u32 = 0x00c9_c860;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const LISTENER_VTABLE: u32 = 0x0200_0000;
    const OBJECT_VTABLE: u32 = 0x0200_0040;
    const ON_ACTION: u32 = 0x0200_0114;
    const ON_ADDED: u32 = 0x0200_0100;
    const ON_CONSTRAINT: u32 = 0x0200_010c;
    const ON_MOTION: u32 = 0x0200_0108;
    const ON_REMOVED: u32 = 0x0200_0104;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Rig<'a> {
        e: &'a mut Engine,
        entity: Ptr<HkpEntityCallbacks>,
        stream: u32,
    }
    fn add_listeners(r: &mut Rig) -> [u32; 2] {
        let listeners = [r.e.mem.alloc(4), r.e.mem.alloc(4)];
        for l in listeners {
            r.e.mem.set_u32(l, LISTENER_VTABLE);
        }
        let extended = r.e.mem.alloc(0x10);
        let data = r.e.mem.alloc(12);
        r.e.mem.set_u32(data, listeners[0]);
        r.e.mem.set_u32(data + 8, listeners[1]);
        r.e.mem.set_u32(extended + 8, data);
        r.e.mem.set_u16(extended + 0xc, 3);
        r.e.set(
            r.entity,
            HkpEntityCallbacks::m_extendedListeners,
            Ptr::new(extended),
        );
        listeners
    }
    #[test]
    fn hkp_entity_callback_util_fire_entity_removed() {
        Diff::new(entry!(
            0x00cf_fab0,
            agent_ops::hkpentitycallbackutil::hkp_entity_callback_util_fire_entity_removed(
                Ptr<HkpEntityCallbacks>,
            )
        ))
        .goes_by_address(&[0x00c9_c860])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.put_vtable(LISTENER_VTABLE, &[0, ON_ADDED, ON_REMOVED, 0, ON_MOTION]);
            e.put_vtable(OBJECT_VTABLE, &[0, 0, 0, 0, ON_CONSTRAINT, 0, ON_ACTION]);
            for addr in [ON_ADDED, ON_REMOVED, ON_MOTION, SORT_CONSTRAINTS_SLAVES] {
                e.register(addr, |_, _| Ret::default());
            }

            e.register(ON_CONSTRAINT, |e, a| {
                let masters = e.mem.u16(a[1] + 0xb0);
                if masters > 0 {
                    e.mem.set_u16(a[1] + 0xb0, masters - 1);
                } else {
                    let slaves = e.mem.i32(a[1] + 0xb8);
                    e.mem.set_i32(a[1] + 0xb8, slaves - 1);
                }
                Ret::default()
            });
            e.register(ON_ACTION, |e, a| {
                let size = e.mem.u16(a[1] + 0x20c);
                e.mem.set_u16(a[1] + 0x20c, size - 1);
                Ret::default()
            });
            let stream = e.mem.alloc(0x200);
            e.mem.set_u32(stream + 4, stream + 0x40);
            e.mem.set_u32(stream + 0xc, stream + 0x40);
            e.mem.set_u32(MONITOR_SLOT, 5);
            e.register_double(TLS_GET_VALUE, move |_, _| stream.into_ret());
            let entity = e.new_object::<HkpEntityCallbacks>();
            let mut r = Rig { e, entity, stream };
            let _listeners = add_listeners(&mut r);

            let instance = r.e.mem.alloc(4);
            r.e.mem.set_u32(instance, OBJECT_VTABLE);
            let masters = r.e.mem.alloc(8);
            r.e.mem.set_u32(masters, instance);
            r.e.set(
                r.entity,
                HkpEntityCallbacks::m_constraintsMaster,
                Ptr::new(masters),
            );
            r.e.set(r.entity, HkpEntityCallbacks::m_constraintsMasterSize, 2);
            let action = r.e.mem.alloc(4);
            r.e.mem.set_u32(action, OBJECT_VTABLE);
            let actions = r.e.mem.alloc(4);
            r.e.mem.set_u32(actions, action);
            r.e.set(r.entity, HkpEntityCallbacks::m_actions, Ptr::new(actions));
            r.e.set(r.entity, HkpEntityCallbacks::m_actionsSize, 1);

            let slave = r.e.mem.alloc(4);
            r.e.mem.set_u32(slave, OBJECT_VTABLE);
            let slaves = r.e.mem.alloc(4);
            r.e.mem.set_u32(slaves, slave);
            r.e.set(
                r.entity,
                HkpEntityCallbacks::m_constraintsSlave,
                Ptr::new(slaves),
            );
            r.e.set(r.entity, HkpEntityCallbacks::m_constraintsSlaveSize, 1);
            let _entity_word = r.entity.addr();
            args![r.entity].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpaabbtreeworldmanager {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::agent_ops;
    const AABB_TREE_INSERT: u32 = 0x00d9_c610;
    const AABB_TREE_REMOVE: u32 = 0x00d9_c7d0;
    const BUILD_TREE: u32 = 0x00d9_db30;
    const GET_TREE_DATA: u32 = 0x00d0_83e0;
    const KD_INFO_CONSTRUCT: u32 = 0x00d9_76d0;
    const KD_TREE_CONSTRUCT: u32 = 0x00d9_7970;
    const KD_TREE_RESET: u32 = 0x00d9_78d0;
    const MAP_CLEAR: u32 = 0x00cb_1a60;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MONITOR_SLOT: u32 = 0x0126_835c;
    const OWNER_ACTIVITY_STATE: u32 = 0x00c9_bff0;
    const PROJECT_PRIMITIVES: u32 = 0x00d9_dab0;
    const SET_TREE_DATA: u32 = 0x00d0_8400;
    const SOURCE_CONSTRUCT: u32 = 0x00d9_df50;
    const SOURCE_COUNT: u32 = 0x00d9_e000;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Incremental<'a> {
        e: &'a mut Engine,
        router: Router,
        stream: u32,
        region: u32,
        mgr: u32,
        world: u32,
        items: Vec<u32>,
    }
    const SHAPE_AABB: u32 = 0x0900_0010;
    fn empty_world(e: &mut Engine) -> u32 {
        let world = e.mem.alloc(0x120);
        let fixed = island(e, &[]);
        e.mem.set_u32(world + 0x20, fixed);
        give_world_object(e, world);
        world
    }
    fn install_build_doubles(e: &mut Engine) {
        nothing(e, SOURCE_CONSTRUCT);
        returning(e, SOURCE_COUNT, 5);
        nothing(e, KD_INFO_CONSTRUCT);
        nothing(e, KD_TREE_RESET);
        returning_this(e, KD_TREE_CONSTRUCT);
        nothing(e, PROJECT_PRIMITIVES);
        nothing(e, BUILD_TREE);
    }
    fn install_router(e: &mut Engine) -> Router {
        install_router_with(e, 0x16, 0)
    }
    fn install_tree_data(e: &mut Engine) {
        nothing(e, SET_TREE_DATA);
        nothing(e, MAP_CLEAR);
    }
    fn manager(e: &mut Engine) -> u32 {
        e.mem.alloc(0x80)
    }
    fn monitor_stream(e: &mut Engine, room: bool) -> u32 {
        let stream = e.mem.alloc(0x400);
        e.mem.set_u32(stream + 4, stream + 0x40);
        e.mem
            .set_u32(stream + 0xc, stream + if room { 0x3f0 } else { 0x40 });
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
    fn nothing(e: &mut Engine, addr: u32) {
        e.register_double(addr, |_, _| Ret::default());
    }
    fn put_words(e: &mut Engine, words: &[u32]) -> u32 {
        let at = e.mem.alloc(4 * words.len() as u32 + 4);
        for (i, word) in words.iter().enumerate() {
            e.mem.set_u32(at + 4 * i as u32, *word);
        }
        at
    }
    fn returning(e: &mut Engine, addr: u32, value: u32) {
        e.register_double(addr, move |_, _| Ret {
            eax: value,
            ..Ret::default()
        });
    }
    fn scan_setup(e: &mut Engine, flags: &[u8], inactive: &[usize]) -> Vec<u32> {
        let items: Vec<u32> = flags
            .iter()
            .map(|flag| {
                let item = e.mem.alloc(0x40);
                e.mem.set_u8(item + 0x18, *flag);
                item
            })
            .collect();
        let down: Vec<u32> = inactive.iter().map(|i| items[*i]).collect();
        e.register_double(OWNER_ACTIVITY_STATE, move |e, a| {
            e.mem.set_u8(a[1], if down.contains(&a[0]) { 0 } else { 2 });
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
        items
    }
    fn set_active_list(e: &mut Engine, mgr: u32, items: &[u32], capacity_word: u32) {
        let data = put_words(e, items);
        e.mem.set_u32(mgr + 0x44, data);
        e.mem.set_u32(mgr + 0x48, items.len() as u32);
        e.mem.set_u32(mgr + 0x4c, capacity_word);
    }
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Router {
        router: u32,
        allocator: u32,
    }
    fn give_world_object(e: &mut Engine, world: u32) {
        let table = e.mem.alloc(0x50);
        e.mem.set_u32(table + 0x40, WORLD_OBJECT_FILL);
        let object = e.mem.alloc(0x10);
        e.mem.set_u32(object, table);
        e.mem.set_u32(world + 0x58, object);
        let data = e.mem.alloc(0x80);
        e.mem.set_u32(world + 0x78, data);
        nothing(e, WORLD_OBJECT_FILL);
    }
    fn install_router_with(e: &mut Engine, granted: u32, fail_size: u32) -> Router {
        let table = e.mem.alloc(0x20);
        for (slot, double) in [
            (4, TAKE),
            (8, FREE_BLOCK),
            (0xc, TAKE_SIZED),
            (0x10, FREE_DATA),
        ] {
            e.mem.set_u32(table + slot, double);
        }
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, table);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(TAKE, move |e, a| Ret {
            eax: if a[1] == fail_size {
                0
            } else {
                e.mem.alloc(a[1])
            },
            ..Ret::default()
        });
        e.register_double(TAKE_SIZED, move |e, a| {
            let wanted = e.mem.u32(a[1]);
            e.mem.set_u32(a[1], granted);
            Ret {
                eax: e.mem.alloc(wanted),
                ..Ret::default()
            }
        });
        nothing(e, FREE_BLOCK);
        nothing(e, FREE_DATA);
        Router { router, allocator }
    }
    fn island(e: &mut Engine, entities: &[u32]) -> u32 {
        let island = e.mem.alloc(0x60);
        let list = put_words(e, entities);
        e.mem.set_u32(island + 0x48, list);
        e.mem.set_u32(island + 0x4c, entities.len() as u32);
        island
    }
    fn returning_this(e: &mut Engine, addr: u32) {
        e.register_double(addr, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
    }
    const FREE_BLOCK: u32 = 0x0900_0002;
    const FREE_DATA: u32 = 0x0900_0004;
    const TAKE: u32 = 0x0900_0001;
    const TAKE_SIZED: u32 = 0x0900_0003;
    const WORLD_OBJECT_FILL: u32 = 0x0900_0011;
    #[test]
    fn incremental_build() {
        Diff::new(entry!(
            0x00d0_99d0,
            agent_ops::hkpaabbtreeworldmanager::incremental_build(Ptr, u32, u32)
        ))
        .goes_by_address(&[
            0x00c8_5750,
            0x00d0_8800,
            0x00d0_8400,
            0x00d0_83e0,
            0x00d0_8c90,
            0x00d0_99a0,
            0x00d0_8550,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let router = install_router(e);
            let stream = monitor_stream(e, false);
            install_build_doubles(e);
            install_tree_data(e);
            let world = empty_world(e);
            let region = e.mem.alloc(0x400);
            e.mem.set_u32(router.router, region);
            let items = scan_setup(e, &[1, 1, 0], &[1]);
            let mgr = manager(e);
            e.mem.set_u8(mgr + 0x24, 1);
            e.mem.set_u32(mgr + 0x28, world);
            e.mem.set_u32(mgr + 0xc, 0x5000);
            set_active_list(e, mgr, &items, 3);
            let run = Incremental {
                e,
                router,
                stream,
                region,
                mgr,
                world,
                items,
            };

            let mgr = run.mgr;
            run.e.mem.set_u8(mgr + 0x69, 1);
            run.e.mem.set_u8(mgr + 0x5c, 1);

            let table = run.e.mem.alloc(0x40);
            run.e.mem.set_u32(table + 0x1c, SHAPE_AABB);
            let shape = run.e.mem.alloc(0x10);
            run.e.mem.set_u32(shape, table);
            run.e.mem.set_u32(run.items[1], shape);
            run.e.mem.set_u32(run.items[1] + 8, 0x777);
            nothing(run.e, SHAPE_AABB);
            returning(run.e, AABB_TREE_INSERT, 0xabcd_1234);
            nothing(run.e, AABB_TREE_REMOVE);

            let key_1 = run.e.mem.alloc(0x40);
            run.e.mem.set_u8(key_1 + 0x18, 1);
            let key_3 = run.e.mem.alloc(0x40);
            let slots = put_words(
                run.e,
                &[0xffff_ffff, 0, key_1, 1, 0xffff_ffff, 0, key_3, 0xffff_ffff],
            );
            run.e.mem.set_u32(mgr + 0x50, slots);
            run.e.mem.set_u32(mgr + 0x58, 3);
            run.e.register_double(GET_TREE_DATA, move |_, a| Ret {
                eax: if a[0] == key_1 { 5 } else { 0xffff },
                ..Ret::default()
            });
            args![mgr, 0u32, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpcollisioncallbackutil {
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::agent_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ENTITY_FIRE_ADDED: u32 = 0x00cf_ffb0;
    const ENTITY_FIRE_REMOVED: u32 = 0x00d0_0060;
    const GET_CONTACT_MANAGER: u32 = 0x00d9_2820;
    const WORLD_FIRE_ADDED: u32 = 0x00d0_0d40;
    const WORLD_FIRE_REMOVED: u32 = 0x00d0_0de0;
    type Events = crate::Observations<(u32, u32, Vec<u32>)>;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Scene {
        log: Log,
        events: Events,
        constraint: u32,
        entity_a: u32,
        entity_b: u32,
        stream: u32,
        records: u32,
    }
    const TYPE_DOUBLE: u32 = 0x0900_0020;
    const VCALL_THIS: u32 = 0x7777_0000;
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
    pub(crate) fn monitor(e: &mut Engine, room: u32) -> (u32, u32) {
        e.set_global(PROFILE_SLOT, 3u32);
        let stream = e.mem.alloc(0x20);
        let records = e.mem.alloc(room);
        e.mem.set_u32(stream + 4, records);
        e.mem.set_u32(stream + 0xc, records);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        (stream, records)
    }
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }
    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;
    #[test]
    fn hkp_collision_callback_util_constraint_added_callback() {
        Diff::new(entry!(0x00d0_ae80, agent_ops::hkpcollisioncallbackutil::hkp_collision_callback_util_constraint_added_callback(u32, Ptr))).goes_by_address(&[0x00d9_2820]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let kind: u32 = 0xb;


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let (stream, records) = monitor(e, 0x100);
        let world = e.mem.alloc(0x20);
        let entity_a = e.mem.alloc(0x20);
        e.mem.set_u32(entity_a + 8, world);
        let entity_b = e.mem.alloc(0x20);
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x20, TYPE_DOUBLE);
        log_double(e, &log, TYPE_DOUBLE, kind);
        let data = e.mem.alloc(0x10);
        e.mem.set_u32(data, vtable);
        let constraint = e.mem.alloc(0x20);
        e.mem.set_u32(constraint + 0xc, data);
        e.mem.set_u32(constraint + 0x14, entity_a);
        e.mem.set_u32(constraint + 0x18, entity_b);
        log_double(e, &log, GET_CONTACT_MANAGER, 0x3333);
        let events: Events = Rc::new(RefCell::new(Vec::new()));
        for callee in [
            WORLD_FIRE_ADDED,
            ENTITY_FIRE_ADDED,
            WORLD_FIRE_REMOVED,
            ENTITY_FIRE_REMOVED,
        ] {
            let seen = Rc::clone(&events);
            e.register_double(callee, move |e, a| {
                let words = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
                seen.borrow_mut().push((callee, a[0], words));
                Ret::default()
            });
        }
        let s = Scene{log,
            events,
            constraint,
            entity_a,
            entity_b,
            stream,
            records,
        };
args![VCALL_THIS, s.constraint].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_collision_callback_util_constraint_removed_callback() {
        Diff::new(entry!(0x00d0_af60, agent_ops::hkpcollisioncallbackutil::hkp_collision_callback_util_constraint_removed_callback(u32, Ptr))).goes_by_address(&[0x00d9_2820]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let kind: u32 = 0xb;


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let (stream, records) = monitor(e, 0x100);
        let world = e.mem.alloc(0x20);
        let entity_a = e.mem.alloc(0x20);
        e.mem.set_u32(entity_a + 8, world);
        let entity_b = e.mem.alloc(0x20);
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x20, TYPE_DOUBLE);
        log_double(e, &log, TYPE_DOUBLE, kind);
        let data = e.mem.alloc(0x10);
        e.mem.set_u32(data, vtable);
        let constraint = e.mem.alloc(0x20);
        e.mem.set_u32(constraint + 0xc, data);
        e.mem.set_u32(constraint + 0x14, entity_a);
        e.mem.set_u32(constraint + 0x18, entity_b);
        log_double(e, &log, GET_CONTACT_MANAGER, 0x3333);
        let events: Events = Rc::new(RefCell::new(Vec::new()));
        for callee in [
            WORLD_FIRE_ADDED,
            ENTITY_FIRE_ADDED,
            WORLD_FIRE_REMOVED,
            ENTITY_FIRE_REMOVED,
        ] {
            let seen = Rc::clone(&events);
            e.register_double(callee, move |e, a| {
                let words = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
                seen.borrow_mut().push((callee, a[0], words));
                Ret::default()
            });
        }
        let s = Scene{log,
            events,
            constraint,
            entity_a,
            entity_b,
            stream,
            records,
        };
args![VCALL_THIS, s.constraint].to_vec()
}).run().assert_same();
    }
}

mod hkpworldconstraintutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::agent_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_CONSTRAINT_INFO: u32 = 0x00cb_74d0;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const ARRAY_INSERT: u32 = 0x00d2_7ec0;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEM_MOVE: u32 = 0x00cb_1270;
    const MERGE_ISLANDS: u32 = 0x00cb_5570;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct AddRig<'a> {
        e: &'a mut Engine,
        log: Log,
        instance: u32,
        master: u32,
        other: u32,
        island: u32,
        existing_instance: u32,
        runtime_calls: Rc<RefCell<Vec<Vec<u32>>>>,
    }
    type Log = crate::Observations<(u32, Vec<u32>)>;
    fn body(e: &mut Engine) -> u32 {
        let body = e.mem.alloc(0x100);
        let records = e.mem.alloc(0x30 * 4);
        e.mem.set_u32(body + 0xac, records);
        e.mem.set_u16(body + 0xb2, 4);
        let block = e.mem.alloc(0x100);
        e.mem.set_u32(body + 0xc0, block);
        e.mem.set_u32(body + 0xc8, 0x100);
        let slaves = e.mem.alloc(0x40);
        e.mem.set_u32(body + 0xb4, slaves);
        e.mem.set_u32(body + 0xbc, 0x8000_0004);
        body
    }
    fn log_double(e: &mut Engine, log: &Log, address: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret::default()
        });
    }
    fn mem_move_double(e: &mut Engine, log: &Log) {
        let log = Rc::clone(log);
        e.register_double(MEM_MOVE, move |e, a| {
            log.borrow_mut().push((MEM_MOVE, a.to_vec()));
            let bytes = e.mem.bytes(a[1], a[2]);
            e.mem.write(a[0], &bytes);
            Ret::default()
        });
    }
    #[test]
    fn hkp_world_constraint_util_add_constraint() {
        Diff::new(entry!(
            0x00d2_7ac0,
            agent_ops::hkpworldconstraintutil::hkp_world_constraint_util_add_constraint(u32, Ptr)
        ))
        .goes_by_address(&[0x00cb_74d0, 0x00d2_7f50, 0x00c8_5750, 0x00cb_1270])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let master_fixed: bool = false;

            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log: Log = Rc::new(RefCell::new(Vec::new()));
            for address in [
                ADD_REFERENCE,
                MERGE_ISLANDS,
                ADD_CONSTRAINT_INFO,
                ARRAY_RESERVE,
            ] {
                log_double(e, &log, address);
            }
            mem_move_double(e, &log);

            e.register_double(ARRAY_INSERT, |e, a| {
                let (array, index, source) = (a[0], a[1], a[2]);
                let size = u32::from(e.mem.u16(array + 4));
                let data = e.mem.u32(array);
                let tail = e.mem.bytes(data + index * 0x30, (size - index) * 0x30);
                e.mem.write(data + (index + 1) * 0x30, &tail);
                let record = e.mem.bytes(source, 0x30);
                e.mem.write(data + index * 0x30, &record);
                e.mem.set_u16(array + 4, (size + 1) as u16);
                Ret::default()
            });
            let island = e.mem.alloc(0x40);
            let mut bodies = [0u32; 2];
            for body_slot in &mut bodies {
                *body_slot = body(e);
                e.mem.set_u32(*body_slot + 0xcc, island);
                e.mem.set_u8(*body_slot + 0xd2, 0x5);
            }
            let (a, b) = (bodies[0], bodies[1]);
            if master_fixed {
                e.mem.set_u8(a + 0xe8, 5);
            }
            let (master, other) = if master_fixed { (b, a) } else { (a, b) };

            let runtime_calls = Rc::new(RefCell::new(Vec::new()));
            let initialized = Rc::clone(&runtime_calls);
            let atom = e.mem.alloc(0x20);
            e.mem.set_u16(atom, 1);
            e.register_double(0x0900_003c, move |e, a| {
                e.mem.set_u32(a[1] + 0x10, atom);
                e.mem.set_u16(a[1] + 0x14, 0x20);
                Ret::default()
            });
            let reported = e.mem.alloc(4);
            e.mem.set_u8(reported, 1);
            e.register_double(0x0900_0034, move |_, _| Ret {
                eax: reported,
                ..Ret::default()
            });
            e.register_double(0x0900_0024, |e, a| {
                e.mem.set_u32(a[2], 0x15);
                Ret::default()
            });
            e.register_double(0x0900_002c, move |_, a| {
                initialized.borrow_mut().push(a.to_vec());
                Ret::default()
            });
            let data_vtable = e.mem.alloc(0x80);
            for slot in [0x3c, 0x34, 0x24, 0x2c] {
                e.mem.set_u32(data_vtable + slot, 0x0900_0000 + slot);
            }
            let data = e.mem.alloc(0x10);
            e.mem.set_u32(data, data_vtable);
            e.register_double(0x0900_0018, |_, _| Ret {
                eax: 1,
                ..Ret::default()
            });
            let instance_vtable = e.mem.alloc(0x40);
            e.mem.set_u32(instance_vtable + 0x18, 0x0900_0018);
            let instance = e.mem.alloc(0x40);
            e.mem.set_u32(instance, instance_vtable);
            e.mem.set_u32(instance + 0xc, data);
            e.mem.set_u32(instance + 0x14, a);
            e.mem.set_u32(instance + 0x18, b);
            e.mem.set_u8(instance + 0x1c, 3);
            e.mem.set_u8(instance + 0x1d, 9);
            e.mem.set_u32(instance + 0x34, 7);

            let router = e.mem.alloc(0x20);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });

            let records = e.mem.u32(master + 0xac);
            let existing_instance = e.mem.alloc(0x40);
            e.mem.set_u32(records, existing_instance);
            e.mem.set_u32(existing_instance + 0x30, records);
            e.mem.set_u8(records + 0x13, 5);
            e.mem.set_u16(master + 0xb0, 1);
            let block = e.mem.u32(master + 0xc0);
            e.mem.set_u32(records + 0x1c, block);
            e.mem.set_u16(records + 0x20, 0x10);
            e.mem.set_u32(master + 0xc4, 0x10);
            e.mem.write(block, &[0xab; 0x10]);
            let rig = AddRig {
                e,
                log,
                instance,
                master,
                other,
                island,
                existing_instance,
                runtime_calls,
            };
            let (instance, _master, _other, _island) =
                (rig.instance, rig.master, rig.other, rig.island);

            args![0xdeadu32, instance].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpconvexlistagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{agent_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn memory_rig(e: &mut Engine, log: &CallLog) -> (u32, u32) {
        let router = e.mem.alloc(0x20);
        let heap = e.mem.alloc(8);
        let table = e.mem.alloc(0x10);
        e.mem.set_u32(router + 0x10, heap);
        e.mem.set_u32(heap, table);
        e.mem.set_u32(table + 4, ALLOC_SLOT);
        e.mem.set_u32(table + 8, FREE_SLOT);
        double(e, log, MEMORY_ROUTER, move |_, _| returns(router));
        let sink = Rc::clone(log);
        e.register_double(ALLOC_SLOT, move |e, a| {
            let block = e.mem.alloc(a[1]);
            sink.borrow_mut()
                .push((ALLOC_SLOT, vec![a[0], a[1], block]));
            returns(block)
        });
        double(e, log, FREE_SLOT, |_, _| Ret::default());
        (router, heap)
    }
    fn new_log() -> CallLog {
        Rc::new(RefCell::new(Vec::new()))
    }
    const ALLOC_SLOT: u32 = 0x00e0_1000;
    type CallLog = crate::Observations<(u32, Vec<u32>)>;
    const FREE_SLOT: u32 = 0x00e0_1004;
    fn double(
        e: &mut Engine,
        log: &CallLog,
        addr: u32,
        mut behave: impl FnMut(&mut Engine, &[u32]) -> Ret + 'static,
    ) {
        let sink = Rc::clone(log);
        e.register_double(addr, move |e, a| {
            sink.borrow_mut().push((addr, a.to_vec()));
            behave(e, a)
        });
    }
    fn returns(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    const GSK_COMMIT_POTENTIAL: u32 = 0x00da_cb60;
    const GSK_CREATE_ZOMBIE: u32 = 0x00da_cba0;
    const GSK_INVALIDATE_TIM: u32 = 0x00da_beb0;
    const GSK_REMOVE_POINT: u32 = 0x00da_cb20;
    const GSK_WARP_TIME: u32 = 0x00da_bed0;
    const MACHINE_CALC_STATISTICS: u32 = 0x00d9_7250;
    const MACHINE_INVALIDATE_TIM: u32 = 0x00da_3510;
    const MACHINE_WARP_TIME: u32 = 0x00da_35f0;
    fn agent_with_flag(e: &mut Engine, gsk: bool) -> u32 {
        let this = e.mem.alloc(0x100);
        e.mem.set_u8(this + 0x84, u8::from(gsk));
        this
    }
    fn record_calls(e: &mut Engine, log: &CallLog, addrs: &[u32]) {
        for &addr in addrs {
            double(e, log, addr, |_, _| Ret::default());
        }
    }
    const SIGNALLING: u32 = 0x7f80_0001;
    const MACHINE_CLEAR_AND_DESTROY: u32 = 0x00da_42b0;
    const MACHINE_CLEANUP: u32 = 0x00da_d640;
    const DESTRUCTOR_SLOT: u32 = 0x00e0_100c;
    const MACHINE_UPDATE_FILTER: u32 = 0x00da_48e0;
    const FILTER_SLOT: u32 = 0x00e0_1010;
    fn new_words() -> Words {
        Rc::new(RefCell::new(Vec::new()))
    }
    fn snapshot(e: &Engine, address: u32, count: u32) -> Vec<u32> {
        (0..count).map(|i| e.mem.u32(address + 4 * i)).collect()
    }
    type Words = Rc<RefCell<Vec<Vec<u32>>>>;
    const CACHE_INIT: u32 = 0x00da_fcd0;
    const GSK_AGENT_INIT: u32 = 0x00da_cbd0;
    const MINUS_ONE: u32 = 0x0101_2054;
    const SET_MUL_INVERSE_MUL: u32 = 0x00cb_22f0;
    const CHILDREN_CLOSEST_POINTS: u32 = 0x00d4_3960;
    const FAR_DISTANCE: u32 = 0x0104_da48;
    const GSK_STATIC_GET_CLOSEST_POINTS: u32 = 0x00da_c450;
    const GSK_STATIC_GET_PENETRATIONS: u32 = 0x00da_c2b0;
    const MONITOR_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const COLLECT_SLOT: u32 = 0x00e0_1014;
    fn monitor_rig(e: &mut Engine) -> (u32, u32) {
        e.set_global(MONITOR_SLOT, 3u32);
        let stream = e.mem.alloc(0x20);
        let records = e.mem.alloc(0x200);
        e.mem.set_u32(stream + 4, records);
        e.mem.set_u32(stream + 0xc, records);
        e.register_double(TLS_GET_VALUE, move |_, _| returns(stream));
        (stream, records)
    }
    const CHILDREN_PENETRATIONS: u32 = 0x00d4_3dc0;
    const MACHINE_RESET: u32 = 0x00da_4430;
    const REGISTER_AGENT_TABLE: u32 = 0x00cf_bbe0;
    #[test]
    fn hkp_simple_closest_contact_collector_scalar_deleting_destructor() {
        Diff::new(entry!(0x00d2_dc10, agent_ops::hkpconvexlistagent::hkp_simple_closest_contact_collector_scalar_deleting_destructor(Ptr, u32) -> Ptr)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let log = new_log();
        let (_, _heap) = memory_rig(e, &log);
        let this = e.mem.alloc(0x40);
args![this, 2u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_convex_list_agent_calc_content_statistics() {
        Diff::new(entry!(
            0x00d3_3740,
            agent_ops::hkpconvexlistagent::hkp_convex_list_agent_calc_content_statistics(
                Ptr, Ptr, u32
            )
        ))
        .goes_by_address(&[0x00d9_7250])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = new_log();
            record_calls(
                e,
                &log,
                &[
                    MACHINE_CALC_STATISTICS,
                    MACHINE_INVALIDATE_TIM,
                    MACHINE_WARP_TIME,
                    GSK_INVALIDATE_TIM,
                    GSK_WARP_TIME,
                    GSK_REMOVE_POINT,
                    GSK_COMMIT_POTENTIAL,
                    GSK_CREATE_ZOMBIE,
                ],
            );
            let stats = e.mem.alloc(0x10);
            e.mem.set_u32(stats + 8, 0x1234);
            let _one_and_half = 1.5f32.to_bits();
            let multi = agent_with_flag(e, false);
            args![multi, stats, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_convex_list_agent_invalidate_tim() {
        Diff::new(entry!(
            0x00d3_3770,
            agent_ops::hkpconvexlistagent::hkp_convex_list_agent_invalidate_tim(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = new_log();
            record_calls(
                e,
                &log,
                &[
                    MACHINE_CALC_STATISTICS,
                    MACHINE_INVALIDATE_TIM,
                    MACHINE_WARP_TIME,
                    GSK_INVALIDATE_TIM,
                    GSK_WARP_TIME,
                    GSK_REMOVE_POINT,
                    GSK_COMMIT_POTENTIAL,
                    GSK_CREATE_ZOMBIE,
                ],
            );
            let stats = e.mem.alloc(0x10);
            e.mem.set_u32(stats + 8, 0x1234);
            let _one_and_half = 1.5f32.to_bits();
            let multi = agent_with_flag(e, false);
            e.call(0x00d3_3740, &args![multi, stats, 0u32]);
            args![multi, 7u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_convex_list_agent_warp_time() {
        Diff::new(entry!(
            0x00d3_37a0,
            agent_ops::hkpconvexlistagent::hkp_convex_list_agent_warp_time(Ptr, f32, f32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = new_log();
            record_calls(
                e,
                &log,
                &[
                    MACHINE_CALC_STATISTICS,
                    MACHINE_INVALIDATE_TIM,
                    MACHINE_WARP_TIME,
                    GSK_INVALIDATE_TIM,
                    GSK_WARP_TIME,
                    GSK_REMOVE_POINT,
                    GSK_COMMIT_POTENTIAL,
                    GSK_CREATE_ZOMBIE,
                ],
            );
            let stats = e.mem.alloc(0x10);
            e.mem.set_u32(stats + 8, 0x1234);
            let one_and_half = 1.5f32.to_bits();
            let multi = agent_with_flag(e, false);
            e.call(0x00d3_3740, &args![multi, stats, 0u32]);
            e.call(0x00d3_3770, &args![multi, 7u32]);
            args![multi, one_and_half, SIGNALLING, 9u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn leaving_multi_contact_mode_clears_the_machine() {
        Diff::new(entry!(
            0x00d3_3850,
            agent_ops::hkpconvexlistagent::leaving_multi_contact_mode_clears_the_machine(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = new_log();
            record_calls(e, &log, &[MACHINE_CLEAR_AND_DESTROY]);
            let this = agent_with_flag(e, false);
            e.mem.set_u32(this + 8, 0x11);
            e.mem.set_u32(this + 0x80, 0x22);
            e.mem.set_u32(this + 0x30, 0x99);
            args![this, 5u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_convex_list_agent_cleanup() {
        Diff::new(entry!(
            0x00d3_3890,
            agent_ops::hkpconvexlistagent::hkp_convex_list_agent_cleanup(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = new_log();
            record_calls(
                e,
                &log,
                &[MACHINE_CLEAR_AND_DESTROY, MACHINE_CLEANUP, DESTRUCTOR_SLOT],
            );
            let vtable = e.mem.alloc(0x10);
            e.mem.set_u32(vtable, DESTRUCTOR_SLOT);
            let gsk = [false, true][0];
            let this = agent_with_flag(e, gsk);
            e.mem.set_u32(this, vtable);
            e.mem.set_u32(this + 8, 0x11);
            e.mem.set_u32(this + 0x80, 0x22);
            log.borrow_mut().clear();
            args![this, 8u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_convex_list_agent_update_shape_collection_filter() {
        Diff::new(entry!(
            0x00d3_38e0,
            agent_ops::hkpconvexlistagent::hkp_convex_list_agent_update_shape_collection_filter(
                Ptr, Ptr, Ptr, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = new_log();
            let records = new_words();
            let sink = Rc::clone(&records);
            double(e, &log, MACHINE_UPDATE_FILTER, move |e, a| {
                sink.borrow_mut().push(snapshot(e, a[1], 7));
                Ret::default()
            });
            double(e, &log, FILTER_SLOT, |_, _| returns(0x55));
            let shape = e.mem.alloc(8);
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 0x10, FILTER_SLOT);
            e.mem.set_u32(shape, vtable);
            let second = e.mem.alloc(8);
            e.mem.set_u32(second, shape);
            let first = 0x1000u32;
            let gsk = agent_with_flag(e, true);
            args![gsk, first, second, 3u32, 4u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_convex_list_agent_ctor() {
        Diff::new(entry!(0x00d3_3940, agent_ops::hkpconvexlistagent::hkp_convex_list_agent_ctor(Ptr, Ptr, Ptr, Ptr, u32) -> Ptr)).goes_by_address(&[0x00da_cbd0,0x00cb_22f0,0x00da_fcd0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let log = new_log();
        record_calls(
            e,
            &log,
            &[GSK_AGENT_INIT, SET_MUL_INVERSE_MUL, CACHE_INIT],
        );
        e.set_global(MINUS_ONE, SIGNALLING);
        let body_a = e.mem.alloc(0x10);
        e.mem.set_u32(body_a, 0xaaa0);
        e.mem.set_u32(body_a + 8, 0xaaa8);
        let body_b = e.mem.alloc(0x10);
        e.mem.set_u32(body_b, 0xbbb0);
        e.mem.set_u32(body_b + 8, 0xbbb8);
        let pair = e.mem.alloc(8);
        e.mem.set_u32(pair, 0x4242);
        let this = e.mem.alloc(0x100);
        e.mem.set_u8(this + 0x85, 7);
args![this, body_a, body_b, pair, 9u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_convex_list_agent_static_get_closest_points() {
        Diff::new(entry!(
            0x00d3_39d0,
            agent_ops::hkpconvexlistagent::hkp_convex_list_agent_static_get_closest_points(
                Ptr, Ptr, Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00da_c2b0, 0x00da_c450])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = new_log();
            let (_stream, _records) = monitor_rig(e);
            e.set_global(FAR_DISTANCE, SIGNALLING);
            let (flagged, count, limit_bits, distance_bits) =
                (false, 2u32, 1.0f32.to_bits(), 2.0f32.to_bits());
            double(e, &log, GSK_STATIC_GET_PENETRATIONS, move |e, a| {
                e.mem.set_u8(a[3] + 4, u8::from(flagged));
                Ret::default()
            });
            let header = new_words();
            let sink = Rc::clone(&header);
            double(e, &log, GSK_STATIC_GET_CLOSEST_POINTS, move |e, a| {
                let collector = a[3];
                sink.borrow_mut().push(vec![
                    e.mem.u32(collector),
                    e.mem.u32(collector + 4),
                    e.mem.u32(collector + 0x2c),
                    e.mem.u32(collector + 0x30),
                ]);
                e.mem.set_u32(collector + 0x30, count);
                for i in 0..8 {
                    e.mem.set_u32(collector + 0x10 + 4 * i, 0x100 + i);
                }

                e.mem.set_u32(collector + 0x2c, distance_bits);
                Ret::default()
            });
            let collected = new_words();
            let sink = Rc::clone(&collected);
            double(e, &log, COLLECT_SLOT, move |e, a| {
                let mut words = vec![a[0]];
                words.extend(snapshot(e, a[1], 10));
                sink.borrow_mut().push(words);
                Ret::default()
            });
            let children = new_words();
            let sink = Rc::clone(&children);
            double(e, &log, CHILDREN_CLOSEST_POINTS, move |e, a| {
                let mut words = a.to_vec();
                words.extend(snapshot(e, a[3], 3));
                sink.borrow_mut().push(words);
                Ret::default()
            });
            let a = e.mem.alloc(0x10);
            let b = e.mem.alloc(0x10);
            let collidable = e.mem.alloc(0x40);
            e.mem.set_u32(b, collidable);
            e.mem.set_u32(collidable + 0x18, limit_bits);
            let input = e.mem.alloc(0x10);
            let vtable = e.mem.alloc(0x10);
            e.mem.set_u32(vtable + 4, COLLECT_SLOT);
            let collector = e.mem.alloc(0x10);
            e.mem.set_u32(collector, vtable);
            args![a, b, input, collector].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_convex_list_agent_static_get_penetrations() {
        Diff::new(entry!(
            0x00d3_3b90,
            agent_ops::hkpconvexlistagent::hkp_convex_list_agent_static_get_penetrations(
                Ptr, Ptr, Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00da_c2b0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let flagged = [false, true][0];

            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = new_log();
            let (_stream, _records) = monitor_rig(e);
            let flag_collectors = new_words();
            let sink = Rc::clone(&flag_collectors);
            double(e, &log, GSK_STATIC_GET_PENETRATIONS, move |e, a| {
                sink.borrow_mut()
                    .push(vec![e.mem.u32(a[3]), u32::from(e.mem.u8(a[3] + 4))]);
                e.mem.set_u8(a[3] + 4, u8::from(flagged));
                Ret::default()
            });
            let walks = new_words();
            let sink = Rc::clone(&walks);
            double(e, &log, CHILDREN_PENETRATIONS, move |e, a| {
                let mut words = a.to_vec();
                words.push(e.mem.u32(a[3]));
                words.push(u32::from(e.mem.u8(a[3] + 4)));
                words.push(e.mem.u32(a[3] + 8));
                sink.borrow_mut().push(words);
                Ret::default()
            });
            let (a, b, input, collector) = (0x1001u32, 0x1002u32, 0x1003u32, 0x1004u32);
            args![a, b, input, collector].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_convex_list_agent_get_penetrations() {
        Diff::new(entry!(
            0x00d3_3c80,
            agent_ops::hkpconvexlistagent::hkp_convex_list_agent_get_penetrations(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00d3_3b90])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let flagged = [false, true][0];

            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = new_log();
            let (_stream, _records) = monitor_rig(e);
            let flag_collectors = new_words();
            let sink = Rc::clone(&flag_collectors);
            double(e, &log, GSK_STATIC_GET_PENETRATIONS, move |e, a| {
                sink.borrow_mut()
                    .push(vec![e.mem.u32(a[3]), u32::from(e.mem.u8(a[3] + 4))]);
                e.mem.set_u8(a[3] + 4, u8::from(flagged));
                Ret::default()
            });
            let walks = new_words();
            let sink = Rc::clone(&walks);
            double(e, &log, CHILDREN_PENETRATIONS, move |e, a| {
                let mut words = a.to_vec();
                words.push(e.mem.u32(a[3]));
                words.push(u32::from(e.mem.u8(a[3] + 4)));
                words.push(e.mem.u32(a[3] + 8));
                sink.borrow_mut().push(words);
                Ret::default()
            });
            let (a, b, input, collector) = (0x1001u32, 0x1002u32, 0x1003u32, 0x1004u32);
            e.call(0x00d3_3b90, &args![a, b, input, collector]);
            args![0u32, a, b, input, collector].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn re_entering_multi_contact_mode_resets_the_machine() {
        Diff::new(entry!(
            0x00d3_3ef0,
            agent_ops::hkpconvexlistagent::re_entering_multi_contact_mode_resets_the_machine(
                Ptr, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = new_log();
            record_calls(e, &log, &[MACHINE_CLEANUP, MACHINE_RESET]);
            let this = agent_with_flag(e, true);
            e.mem.set_u32(this + 8, 0x11);
            e.mem.set_u32(this + 0x3c, 0x4000_0000);
            args![this, 6u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn registration_hands_the_three_tables_to_the_registry() {
        Diff::new(entry!(
            0x00d3_46b0,
            agent_ops::hkpconvexlistagent::registration_hands_the_three_tables_to_the_registry(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = new_log();
            let tables = new_words();
            let sink = Rc::clone(&tables);
            double(e, &log, REGISTER_AGENT_TABLE, move |e, a| {
                let mut words = snapshot(e, a[1], 4);
                words.push(u32::from(e.mem.u8(a[1] + 0x10)));
                words.push(u32::from(e.mem.u8(a[1] + 0x11)));
                sink.borrow_mut().push(words);
                Ret::default()
            });
            args![0x5000u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn child_walk_stubs_wrap_the_collector() {
        Diff::new(entry!(
            0x00d3_4790,
            agent_ops::hkpconvexlistagent::child_walk_stubs_wrap_the_collector(Ptr, Ptr, Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = new_log();
            let walks = new_words();
            for walker in [CHILDREN_PENETRATIONS, CHILDREN_CLOSEST_POINTS] {
                let sink = Rc::clone(&walks);
                double(e, &log, walker, move |e, a| {
                    let mut words = a.to_vec();
                    words.extend(snapshot(e, a[3], 3));
                    sink.borrow_mut().push(words);
                    Ret::default()
                });
            }
            e.set_global(FAR_DISTANCE, SIGNALLING);
            args![1u32, 2u32, 3u32, 4u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn child_walk_stubs_wrap_the_collector_ov2() {
        Diff::new(entry!(
            0x00d3_47d0,
            agent_ops::hkpconvexlistagent::child_walk_stubs_wrap_the_collector_ov2(
                Ptr, Ptr, Ptr, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = new_log();
            let walks = new_words();
            for walker in [CHILDREN_PENETRATIONS, CHILDREN_CLOSEST_POINTS] {
                let sink = Rc::clone(&walks);
                double(e, &log, walker, move |e, a| {
                    let mut words = a.to_vec();
                    words.extend(snapshot(e, a[3], 3));
                    sink.borrow_mut().push(words);
                    Ret::default()
                });
            }
            e.set_global(FAR_DISTANCE, SIGNALLING);
            e.call(0x00d3_4790, &args![1u32, 2u32, 3u32, 4u32]);
            args![1u32, 2u32, 3u32, 4u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn deleting_destructors_store_the_vtable_and_free_on_bit_zero() {
        Diff::new(entry!(0x00d3_4900, agent_ops::hkpconvexlistagent::deleting_destructors_store_the_vtable_and_free_on_bit_zero(Ptr, u32) -> Ptr)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let log = new_log();
        let (_, _heap) = memory_rig(e, &log);
        let this = e.mem.alloc(0x40);
        let _kept = e.call(0x00d2_dc10, &args![this, 2u32]);



        e.call(0x00d2_dc10, &args![this, 3u32]);

args![this, 0u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn table_stubs_wrap_the_collector_and_swap_the_bodies() {
        Diff::new(entry!(
            0x00d3_4930,
            agent_ops::hkpconvexlistagent::table_stubs_wrap_the_collector_and_swap_the_bodies(
                Ptr, Ptr, Ptr, u32
            )
        ))
        .goes_by_address(&[0x00d3_3b90])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = new_log();
            monitor_rig(e);
            e.set_global(FAR_DISTANCE, SIGNALLING);
            let walks = new_words();

            double(e, &log, GSK_STATIC_GET_PENETRATIONS, |e, a| {
                e.mem.set_u8(a[3] + 4, 1);
                Ret::default()
            });
            for walker in [CHILDREN_PENETRATIONS, CHILDREN_CLOSEST_POINTS] {
                let sink = Rc::clone(&walks);
                double(e, &log, walker, move |e, a| {
                    let mut words = a.to_vec();

                    let inner = e.mem.u32(a[3] + 8);
                    words.extend(snapshot(e, inner, 3));
                    sink.borrow_mut().push(words);
                    Ret::default()
                });
            }
            let (a, b, input, collector) = (0x1001u32, 0x1002u32, 0x1003u32, 0x1004u32);
            args![a, b, input, collector].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn table_stubs_wrap_the_collector_and_swap_the_bodies_ov2() {
        Diff::new(entry!(
            0x00d3_4970,
            agent_ops::hkpconvexlistagent::table_stubs_wrap_the_collector_and_swap_the_bodies_ov2(
                Ptr, Ptr, Ptr, u32
            )
        ))
        .goes_by_address(&[0x00d3_39d0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = new_log();
            monitor_rig(e);
            e.set_global(FAR_DISTANCE, SIGNALLING);
            let walks = new_words();

            double(e, &log, GSK_STATIC_GET_PENETRATIONS, |e, a| {
                e.mem.set_u8(a[3] + 4, 1);
                Ret::default()
            });
            for walker in [CHILDREN_PENETRATIONS, CHILDREN_CLOSEST_POINTS] {
                let sink = Rc::clone(&walks);
                double(e, &log, walker, move |e, a| {
                    let mut words = a.to_vec();

                    let inner = e.mem.u32(a[3] + 8);
                    words.extend(snapshot(e, inner, 3));
                    sink.borrow_mut().push(words);
                    Ret::default()
                });
            }
            let (a, b, input, collector) = (0x1001u32, 0x1002u32, 0x1003u32, 0x1004u32);
            e.call(0x00d3_4930, &args![a, b, input, collector]);
            args![a, b, input, collector].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_symmetric_agent_linear_cast_convex_list_update_shape_collection_filter() {
        Diff::new(entry!(0x00d3_4aa0, agent_ops::hkpconvexlistagent::hkp_symmetric_agent_linear_cast_convex_list_update_shape_collection_filter(Ptr, Ptr, Ptr, u32, u32))).goes_by_address(&[0x00d3_38e0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let log = new_log();
        let records = new_words();
        let sink = Rc::clone(&records);
        double(e, &log, MACHINE_UPDATE_FILTER, move |e, a| {
            sink.borrow_mut().push(snapshot(e, a[1], 7));
            Ret::default()
        });
        double(e, &log, FILTER_SLOT, |_, _| returns(0x55));
        let shape = e.mem.alloc(8);
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x10, FILTER_SLOT);
        e.mem.set_u32(shape, vtable);
        let second = e.mem.alloc(8);
        e.mem.set_u32(second, shape);
        let first = 0x1000u32;
        let gsk = agent_with_flag(e, true);
        e.call(0x00d3_38e0, &args![gsk, first, second, 3u32, 4u32]);

        let multi = agent_with_flag(e, false);
        e.mem.set_u32(multi + 8, 0x77);
        e.call(0x00d3_38e0, &args![multi, first, second, 3u32, 4u32]);

        records.borrow_mut().clear();
        let swapped = e.mem.alloc(8);
        e.mem.set_u32(swapped, shape);
args![multi, swapped, first, 3u32, 4u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_symmetric_agent_linear_cast_convex_list_get_penetrations() {
        Diff::new(entry!(0x00d3_4ac0, agent_ops::hkpconvexlistagent::hkp_symmetric_agent_linear_cast_convex_list_get_penetrations(Ptr, Ptr, Ptr, Ptr, u32))).goes_by_address(&[0x00d3_3c80]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let log = new_log();
        monitor_rig(e);
        e.set_global(FAR_DISTANCE, SIGNALLING);
        let wrappers = new_words();
        let sink = Rc::clone(&wrappers);
        double(e, &log, GSK_STATIC_GET_PENETRATIONS, move |e, a| {
            sink.borrow_mut().push(vec![a[0], a[1], a[2]]);
            e.mem.set_u8(a[3] + 4, 1);
            Ret::default()
        });
        let walks = new_words();
        for walker in [CHILDREN_PENETRATIONS, CHILDREN_CLOSEST_POINTS] {
            let sink = Rc::clone(&walks);
            double(e, &log, walker, move |e, a| {
                let mut words = a.to_vec();
                let inner = e.mem.u32(a[3] + 8);
                words.extend(snapshot(e, inner, 3));
                sink.borrow_mut().push(words);
                Ret::default()
            });
        }
        let (a, b, input, collector) = (0x1001u32, 0x1002u32, 0x1003u32, 0x1004u32);
args![0u32, a, b, input, collector].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_symmetric_agent_linear_cast_convex_list_get_closest_points() {
        Diff::new(entry!(0x00d3_4b00, agent_ops::hkpconvexlistagent::hkp_symmetric_agent_linear_cast_convex_list_get_closest_points(Ptr, Ptr, Ptr, Ptr, u32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let log = new_log();
        monitor_rig(e);
        e.set_global(FAR_DISTANCE, SIGNALLING);
        let wrappers = new_words();
        let sink = Rc::clone(&wrappers);
        double(e, &log, GSK_STATIC_GET_PENETRATIONS, move |e, a| {
            sink.borrow_mut().push(vec![a[0], a[1], a[2]]);
            e.mem.set_u8(a[3] + 4, 1);
            Ret::default()
        });
        let walks = new_words();
        for walker in [CHILDREN_PENETRATIONS, CHILDREN_CLOSEST_POINTS] {
            let sink = Rc::clone(&walks);
            double(e, &log, walker, move |e, a| {
                let mut words = a.to_vec();
                let inner = e.mem.u32(a[3] + 8);
                words.extend(snapshot(e, inner, 3));
                sink.borrow_mut().push(words);
                Ret::default()
            });
        }
        let (a, b, input, collector) = (0x1001u32, 0x1002u32, 0x1003u32, 0x1004u32);
        e.call(0x00d3_4ac0, &args![0u32, a, b, input, collector]);
args![0u32, a, b, input, collector].to_vec()
}).run().assert_same();
    }
}

mod hkpheightfieldagent {
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const FLIP_BODY_COLLECTOR_VTABLE: u32 = 0x010c_e81c;
    const LARGE_FLOAT: u32 = 0x0104_da48;
    const FLIP_COLLECTOR_VTABLE: u32 = 0x010c_e7fc;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::agent_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const SET_MUL_INVERSE_MUL: u32 = 0x00cb_22f0;
    const AGENT: u32 = 0x0970_0000;
    const ALLOCATOR: u32 = 0x0950_0000;
    const COLLECTOR: u32 = 0x0920_0000;
    const MANAGER: u32 = 0x0930_0000;
    const MOVE: [Vec4; 4] = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [10.0, 20.0, 30.0, 1.0],
    ];
    const ROWS_A: [Vec4; 4] = [
        [0.0, 1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [100.0, 200.0, 300.0, 1.0],
    ];
    const ROWS_B: [Vec4; 4] = [
        [0.0, 1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [1.0, 2.0, 3.0, 1.0],
    ];
    type Requests = Rc<RefCell<Vec<Vec<u32>>>>;
    const SHAPE_A: u32 = 0x0900_0000;
    const SHAPE_B: u32 = 0x0910_0000;
    const SPHERES: [Vec4; 3] = [
        [1.0, 2.0, 3.0, 0.5],
        [4.0, 5.0, 6.0, 0.25],
        [7.0, 8.0, 9.0, 0.125],
    ];
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Scene<'a> {
        e: &'a mut Engine,
        log: Log,
        body_a: u32,
        body_b: u32,
        input: u32,
        collector: u32,
        stack: u32,
        router: u32,
        stream: u32,
        records: u32,
        requests: Requests,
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
    pub(crate) fn monitor(e: &mut Engine, room: u32) -> (u32, u32) {
        e.set_global(PROFILE_SLOT, 3u32);
        let stream = e.mem.alloc(0x20);
        let records = e.mem.alloc(room);
        e.mem.set_u32(stream + 4, records);
        e.mem.set_u32(stream + 0xc, records);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        (stream, records)
    }
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;
    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    const CAST_COLLECTOR: u32 = 0x0940_0000;
    fn capture(e: &mut Engine, address: u32, eax: u32, blocks: &'static [(usize, u32)]) -> Seen {
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&seen);
        e.register_double(address, move |e, a| {
            let words = blocks
                .iter()
                .map(|&(index, len)| (0..len / 4).map(|n| e.mem.u32(a[index] + 4 * n)).collect())
                .collect();
            sink.borrow_mut().push((a.to_vec(), words));
            Ret {
                eax,
                ..Ret::default()
            }
        });
        seen
    }
    type Seen = crate::Observations<(Vec<u32>, Vec<Vec<u32>>)>;
    fn flip_probe(e: &mut Engine, vtable: u32) -> crate::Observations<(Vec<u32>, u32, u32)> {
        e.put_vtable(vtable, &[0, FLIP_SLOT]);
        let seen = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&seen);
        e.register_double(FLIP_SLOT, move |e, a| {
            sink.borrow_mut()
                .push((a.to_vec(), e.mem.u32(a[0] + 4), e.mem.u32(a[0] + 8)));
            Ret::default()
        });
        seen
    }
    const FLIP_SLOT: u32 = 0x0960_0000;

    fn set_masks(e: &mut Engine) {
        for lane in 0..4u32 {
            e.set_global(NEGATE_ALL_MASK + 4 * lane, 0x8000_0000u32);
            e.set_global(
                NEGATE_XYZ_MASK + 4 * lane,
                if lane < 3 { 0x8000_0000u32 } else { 0 },
            );
        }
    }
    const NEGATE_ALL_MASK: u32 = 0x010c_44d0;
    const NEGATE_XYZ_MASK: u32 = 0x010c_4c00;
    #[test]
    fn hkp_height_field_agent_cleanup() {
        Diff::new(entry!(
            0x00d3_1770,
            agent_ops::hkpheightfieldagent::hkp_height_field_agent_cleanup(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let distances: &[f32] = &[];

            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let (stream, records) = monitor(e, 0x400);
            let stack = e.mem.alloc(0x1000);
            let allocator = logging_object(e, &log, ALLOCATOR);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router, stack);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(SET_MUL_INVERSE_MUL, |e, a| {
                for (row, value) in MOVE.into_iter().enumerate() {
                    store_vec(e, a[0] + 0x10 * row as u32, value);
                }
                Ret::default()
            });
            let spheres = e.mem.alloc(0x40);
            for (n, sphere) in SPHERES.into_iter().enumerate() {
                store_vec(e, spheres + 0x10 * n as u32, sphere);
            }
            let shape_a = logging_object(e, &log, SHAPE_A);
            log_double(e, &log, SHAPE_A + 0x2c, distances.len() as u32);
            log_double(e, &log, SHAPE_A + 0x30, spheres);
            let shape_b = logging_object(e, &log, SHAPE_B);
            let requests: Requests = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&requests);
            let answers = distances.to_vec();
            e.register_double(SHAPE_B + 0x2c, move |e, a| {
                let request = vec![
                    e.mem.u32(a[1]),
                    e.mem.u32(a[1] + 4),
                    e.mem.u32(a[1] + 8),
                    a[2],
                ];
                sink.borrow_mut().push(request);
                for (n, distance) in answers.iter().enumerate() {
                    store_vec(e, a[2] + 0x10 * n as u32, [1.0, 0.0, 0.0, *distance]);
                }
                Ret::default()
            });
            let collector = logging_object(e, &log, COLLECTOR);
            let mut bodies = [0u32; 2];
            for (body, (shape, rows)) in bodies
                .iter_mut()
                .zip([(shape_a, ROWS_A), (shape_b, ROWS_B)])
            {
                let motion = e.mem.alloc(0x40);
                for (row, value) in rows.into_iter().enumerate() {
                    store_vec(e, motion + 0x10 * row as u32, value);
                }
                *body = e.mem.alloc(0x10);
                e.mem.set_u32(*body, shape);
                e.mem.set_u32(*body + 8, motion);
            }
            let input = e.mem.alloc(0x100);
            e.mem.set_f32(input + 8, 1.0);
            store_vec(e, input + 0x50, [4.0, 8.0, 16.0, 2.0]);
            e.mem.set_f32(input + 0x60, 3.0);
            let s = Scene {
                e,
                log,
                body_a: bodies[0],
                body_b: bodies[1],
                input,
                collector,
                stack,
                router,
                stream,
                records,
                requests,
            };
            let this = logging_object(s.e, &s.log, AGENT);
            let manager = logging_object(s.e, &s.log, MANAGER);
            let ids = s.e.mem.alloc(8);
            for (n, id) in [5u16, 0xffff, 7].into_iter().enumerate() {
                s.e.mem.set_u16(ids + 2 * n as u32, id);
            }
            s.e.mem.set_u32(this + 8, manager);
            s.e.mem.set_u32(this + 0xc, ids);
            s.e.mem.set_u32(this + 0x10, 3);
            args![this, 0x55u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_height_field_agent_linear_cast() {
        Diff::new(entry!(
            0x00d3_2030,
            agent_ops::hkpheightfieldagent::hkp_height_field_agent_linear_cast(
                Ptr, Ptr, Ptr, Ptr, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let distances: &[f32] = &[-1.0];

            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let (stream, records) = monitor(e, 0x400);
            let stack = e.mem.alloc(0x1000);
            let allocator = logging_object(e, &log, ALLOCATOR);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router, stack);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(SET_MUL_INVERSE_MUL, |e, a| {
                for (row, value) in MOVE.into_iter().enumerate() {
                    store_vec(e, a[0] + 0x10 * row as u32, value);
                }
                Ret::default()
            });
            let spheres = e.mem.alloc(0x40);
            for (n, sphere) in SPHERES.into_iter().enumerate() {
                store_vec(e, spheres + 0x10 * n as u32, sphere);
            }
            let shape_a = logging_object(e, &log, SHAPE_A);
            log_double(e, &log, SHAPE_A + 0x2c, distances.len() as u32);
            log_double(e, &log, SHAPE_A + 0x30, spheres);
            let shape_b = logging_object(e, &log, SHAPE_B);
            let requests: Requests = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&requests);
            let answers = distances.to_vec();
            e.register_double(SHAPE_B + 0x2c, move |e, a| {
                let request = vec![
                    e.mem.u32(a[1]),
                    e.mem.u32(a[1] + 4),
                    e.mem.u32(a[1] + 8),
                    a[2],
                ];
                sink.borrow_mut().push(request);
                for (n, distance) in answers.iter().enumerate() {
                    store_vec(e, a[2] + 0x10 * n as u32, [1.0, 0.0, 0.0, *distance]);
                }
                Ret::default()
            });
            let collector = logging_object(e, &log, COLLECTOR);
            let mut bodies = [0u32; 2];
            for (body, (shape, rows)) in bodies
                .iter_mut()
                .zip([(shape_a, ROWS_A), (shape_b, ROWS_B)])
            {
                let motion = e.mem.alloc(0x40);
                for (row, value) in rows.into_iter().enumerate() {
                    store_vec(e, motion + 0x10 * row as u32, value);
                }
                *body = e.mem.alloc(0x10);
                e.mem.set_u32(*body, shape);
                e.mem.set_u32(*body + 8, motion);
            }
            let input = e.mem.alloc(0x100);
            e.mem.set_f32(input + 8, 1.0);
            store_vec(e, input + 0x50, [4.0, 8.0, 16.0, 2.0]);
            e.mem.set_f32(input + 0x60, 3.0);
            let s = Scene {
                e,
                log,
                body_a: bodies[0],
                body_b: bodies[1],
                input,
                collector,
                stack,
                router,
                stream,
                records,
                requests,
            };
            s.e.call(
                0x00d3_2150,
                &args![0x77u32, s.body_a, s.body_b, s.input, s.collector],
            );

            s.log.borrow_mut().clear();
            s.e.call(
                0x00d3_2170,
                &args![0x77u32, s.body_a, s.body_b, s.input, s.collector],
            );

            s.log.borrow_mut().clear();
            args![0x77u32, s.body_a, s.body_b, s.input, 0x7777u32, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_height_field_agent_get_penetrations() {
        Diff::new(entry!(
            0x00d3_2150,
            agent_ops::hkpheightfieldagent::hkp_height_field_agent_get_penetrations(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let distances: &[f32] = &[-1.0];

            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let (stream, records) = monitor(e, 0x400);
            let stack = e.mem.alloc(0x1000);
            let allocator = logging_object(e, &log, ALLOCATOR);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router, stack);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(SET_MUL_INVERSE_MUL, |e, a| {
                for (row, value) in MOVE.into_iter().enumerate() {
                    store_vec(e, a[0] + 0x10 * row as u32, value);
                }
                Ret::default()
            });
            let spheres = e.mem.alloc(0x40);
            for (n, sphere) in SPHERES.into_iter().enumerate() {
                store_vec(e, spheres + 0x10 * n as u32, sphere);
            }
            let shape_a = logging_object(e, &log, SHAPE_A);
            log_double(e, &log, SHAPE_A + 0x2c, distances.len() as u32);
            log_double(e, &log, SHAPE_A + 0x30, spheres);
            let shape_b = logging_object(e, &log, SHAPE_B);
            let requests: Requests = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&requests);
            let answers = distances.to_vec();
            e.register_double(SHAPE_B + 0x2c, move |e, a| {
                let request = vec![
                    e.mem.u32(a[1]),
                    e.mem.u32(a[1] + 4),
                    e.mem.u32(a[1] + 8),
                    a[2],
                ];
                sink.borrow_mut().push(request);
                for (n, distance) in answers.iter().enumerate() {
                    store_vec(e, a[2] + 0x10 * n as u32, [1.0, 0.0, 0.0, *distance]);
                }
                Ret::default()
            });
            let collector = logging_object(e, &log, COLLECTOR);
            let mut bodies = [0u32; 2];
            for (body, (shape, rows)) in bodies
                .iter_mut()
                .zip([(shape_a, ROWS_A), (shape_b, ROWS_B)])
            {
                let motion = e.mem.alloc(0x40);
                for (row, value) in rows.into_iter().enumerate() {
                    store_vec(e, motion + 0x10 * row as u32, value);
                }
                *body = e.mem.alloc(0x10);
                e.mem.set_u32(*body, shape);
                e.mem.set_u32(*body + 8, motion);
            }
            let input = e.mem.alloc(0x100);
            e.mem.set_f32(input + 8, 1.0);
            store_vec(e, input + 0x50, [4.0, 8.0, 16.0, 2.0]);
            e.mem.set_f32(input + 0x60, 3.0);
            let s = Scene {
                e,
                log,
                body_a: bodies[0],
                body_b: bodies[1],
                input,
                collector,
                stack,
                router,
                stream,
                records,
                requests,
            };
            args![0x77u32, s.body_a, s.body_b, s.input, s.collector].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_height_field_agent_get_closest_points() {
        Diff::new(entry!(
            0x00d3_2170,
            agent_ops::hkpheightfieldagent::hkp_height_field_agent_get_closest_points(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let distances: &[f32] = &[-1.0];

            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let (stream, records) = monitor(e, 0x400);
            let stack = e.mem.alloc(0x1000);
            let allocator = logging_object(e, &log, ALLOCATOR);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router, stack);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(SET_MUL_INVERSE_MUL, |e, a| {
                for (row, value) in MOVE.into_iter().enumerate() {
                    store_vec(e, a[0] + 0x10 * row as u32, value);
                }
                Ret::default()
            });
            let spheres = e.mem.alloc(0x40);
            for (n, sphere) in SPHERES.into_iter().enumerate() {
                store_vec(e, spheres + 0x10 * n as u32, sphere);
            }
            let shape_a = logging_object(e, &log, SHAPE_A);
            log_double(e, &log, SHAPE_A + 0x2c, distances.len() as u32);
            log_double(e, &log, SHAPE_A + 0x30, spheres);
            let shape_b = logging_object(e, &log, SHAPE_B);
            let requests: Requests = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&requests);
            let answers = distances.to_vec();
            e.register_double(SHAPE_B + 0x2c, move |e, a| {
                let request = vec![
                    e.mem.u32(a[1]),
                    e.mem.u32(a[1] + 4),
                    e.mem.u32(a[1] + 8),
                    a[2],
                ];
                sink.borrow_mut().push(request);
                for (n, distance) in answers.iter().enumerate() {
                    store_vec(e, a[2] + 0x10 * n as u32, [1.0, 0.0, 0.0, *distance]);
                }
                Ret::default()
            });
            let collector = logging_object(e, &log, COLLECTOR);
            let mut bodies = [0u32; 2];
            for (body, (shape, rows)) in bodies
                .iter_mut()
                .zip([(shape_a, ROWS_A), (shape_b, ROWS_B)])
            {
                let motion = e.mem.alloc(0x40);
                for (row, value) in rows.into_iter().enumerate() {
                    store_vec(e, motion + 0x10 * row as u32, value);
                }
                *body = e.mem.alloc(0x10);
                e.mem.set_u32(*body, shape);
                e.mem.set_u32(*body + 8, motion);
            }
            let input = e.mem.alloc(0x100);
            e.mem.set_f32(input + 8, 1.0);
            store_vec(e, input + 0x50, [4.0, 8.0, 16.0, 2.0]);
            e.mem.set_f32(input + 0x60, 3.0);
            let s = Scene {
                e,
                log,
                body_a: bodies[0],
                body_b: bodies[1],
                input,
                collector,
                stack,
                router,
                stream,
                records,
                requests,
            };
            s.e.call(
                0x00d3_2150,
                &args![0x77u32, s.body_a, s.body_b, s.input, s.collector],
            );

            s.log.borrow_mut().clear();
            args![0x77u32, s.body_a, s.body_b, s.input, s.collector].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_height_field_ray_forwarding_collector_add_ray_hit() {
        Diff::new(entry!(
            0x00d3_2270,
            agent_ops::hkpheightfieldagent::hk_height_field_ray_forwarding_collector_add_ray_hit(
                Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let distances: &[f32] = &[];

            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let (stream, records) = monitor(e, 0x400);
            let stack = e.mem.alloc(0x1000);
            let allocator = logging_object(e, &log, ALLOCATOR);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router, stack);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(SET_MUL_INVERSE_MUL, |e, a| {
                for (row, value) in MOVE.into_iter().enumerate() {
                    store_vec(e, a[0] + 0x10 * row as u32, value);
                }
                Ret::default()
            });
            let spheres = e.mem.alloc(0x40);
            for (n, sphere) in SPHERES.into_iter().enumerate() {
                store_vec(e, spheres + 0x10 * n as u32, sphere);
            }
            let shape_a = logging_object(e, &log, SHAPE_A);
            log_double(e, &log, SHAPE_A + 0x2c, distances.len() as u32);
            log_double(e, &log, SHAPE_A + 0x30, spheres);
            let shape_b = logging_object(e, &log, SHAPE_B);
            let requests: Requests = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&requests);
            let answers = distances.to_vec();
            e.register_double(SHAPE_B + 0x2c, move |e, a| {
                let request = vec![
                    e.mem.u32(a[1]),
                    e.mem.u32(a[1] + 4),
                    e.mem.u32(a[1] + 8),
                    a[2],
                ];
                sink.borrow_mut().push(request);
                for (n, distance) in answers.iter().enumerate() {
                    store_vec(e, a[2] + 0x10 * n as u32, [1.0, 0.0, 0.0, *distance]);
                }
                Ret::default()
            });
            let collector = logging_object(e, &log, COLLECTOR);
            let mut bodies = [0u32; 2];
            for (body, (shape, rows)) in bodies
                .iter_mut()
                .zip([(shape_a, ROWS_A), (shape_b, ROWS_B)])
            {
                let motion = e.mem.alloc(0x40);
                for (row, value) in rows.into_iter().enumerate() {
                    store_vec(e, motion + 0x10 * row as u32, value);
                }
                *body = e.mem.alloc(0x10);
                e.mem.set_u32(*body, shape);
                e.mem.set_u32(*body + 8, motion);
            }
            let input = e.mem.alloc(0x100);
            e.mem.set_f32(input + 8, 1.0);
            store_vec(e, input + 0x50, [4.0, 8.0, 16.0, 2.0]);
            e.mem.set_f32(input + 0x60, 3.0);
            let s = Scene {
                e,
                log,
                body_a: bodies[0],
                body_b: bodies[1],
                input,
                collector,
                stack,
                router,
                stream,
                records,
                requests,
            };
            let cast = logging_object(s.e, &s.log, CAST_COLLECTOR);
            let _contacts = capture(s.e, CAST_COLLECTOR + 4, 0, &[(1, 0x28)]);
            let this = s.e.mem.alloc(0x50);
            store_vec(s.e, this + 0x10, [1.0, 2.0, 3.0, 0.0]);
            s.e.mem.set_f32(this + 0x20, 0.5);
            store_vec(s.e, this + 0x30, [10.0, 20.0, 30.0, 0.0]);
            s.e.mem.set_u32(this + 0x40, s.body_a);
            s.e.mem.set_u32(this + 0x44, cast);
            let hit = s.e.mem.alloc(0x20);
            store_vec(s.e, hit, [1.0, 0.0, 0.0, 0.0]);
            s.e.mem.set_f32(hit + 0x10, 0.5);

            s.e.mem.set_f32(this + 4, 1.0);
            s.e.mem.set_f32(cast + 4, 0.75);
            args![this, s.body_b, hit].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn symmetric_static_queries_swap_the_bodies_and_wrap_the_collector() {
        Diff::new(entry!(0x00d3_2370, agent_ops::hkpheightfieldagent::symmetric_static_queries_swap_the_bodies_and_wrap_the_collector(Ptr, Ptr, Ptr, u32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let distances: &[f32] = &[-1.0];


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let (stream, records) = monitor(e, 0x400);
        let stack = e.mem.alloc(0x1000);
        let allocator = logging_object(e, &log, ALLOCATOR);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router, stack);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(SET_MUL_INVERSE_MUL, |e, a| {
            for (row, value) in MOVE.into_iter().enumerate() {
                store_vec(e, a[0] + 0x10 * row as u32, value);
            }
            Ret::default()
        });
        let spheres = e.mem.alloc(0x40);
        for (n, sphere) in SPHERES.into_iter().enumerate() {
            store_vec(e, spheres + 0x10 * n as u32, sphere);
        }
        let shape_a = logging_object(e, &log, SHAPE_A);
        log_double(e, &log, SHAPE_A + 0x2c, distances.len() as u32);
        log_double(e, &log, SHAPE_A + 0x30, spheres);
        let shape_b = logging_object(e, &log, SHAPE_B);
        let requests: Requests = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&requests);
        let answers = distances.to_vec();
        e.register_double(SHAPE_B + 0x2c, move |e, a| {
            let request = vec![
                e.mem.u32(a[1]),
                e.mem.u32(a[1] + 4),
                e.mem.u32(a[1] + 8),
                a[2],
            ];
            sink.borrow_mut().push(request);
            for (n, distance) in answers.iter().enumerate() {
                store_vec(e, a[2] + 0x10 * n as u32, [1.0, 0.0, 0.0, *distance]);
            }
            Ret::default()
        });
        let collector = logging_object(e, &log, COLLECTOR);
        let mut bodies = [0u32; 2];
        for (body, (shape, rows)) in bodies
            .iter_mut()
            .zip([(shape_a, ROWS_A), (shape_b, ROWS_B)])
        {
            let motion = e.mem.alloc(0x40);
            for (row, value) in rows.into_iter().enumerate() {
                store_vec(e, motion + 0x10 * row as u32, value);
            }
            *body = e.mem.alloc(0x10);
            e.mem.set_u32(*body, shape);
            e.mem.set_u32(*body + 8, motion);
        }
        let input = e.mem.alloc(0x100);
        e.mem.set_f32(input + 8, 1.0);
        store_vec(e, input + 0x50, [4.0, 8.0, 16.0, 2.0]);
        e.mem.set_f32(input + 0x60, 3.0);
        let s = Scene { e, log,
            body_a: bodies[0],
            body_b: bodies[1],
            input,
            collector,
            stack,
            router,
            stream,
            records,
            requests,
        };
        let _hits = flip_probe(s.e, FLIP_BODY_COLLECTOR_VTABLE);
args![s.body_b, s.body_a, s.input, 0x1234u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn symmetric_static_queries_swap_the_bodies_and_wrap_the_collector_ov2() {
        Diff::new(entry!(0x00d3_23b0, agent_ops::hkpheightfieldagent::symmetric_static_queries_swap_the_bodies_and_wrap_the_collector_ov2(Ptr, Ptr, Ptr, u32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let distances: &[f32] = &[-1.0];


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let (stream, records) = monitor(e, 0x400);
        let stack = e.mem.alloc(0x1000);
        let allocator = logging_object(e, &log, ALLOCATOR);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router, stack);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(SET_MUL_INVERSE_MUL, |e, a| {
            for (row, value) in MOVE.into_iter().enumerate() {
                store_vec(e, a[0] + 0x10 * row as u32, value);
            }
            Ret::default()
        });
        let spheres = e.mem.alloc(0x40);
        for (n, sphere) in SPHERES.into_iter().enumerate() {
            store_vec(e, spheres + 0x10 * n as u32, sphere);
        }
        let shape_a = logging_object(e, &log, SHAPE_A);
        log_double(e, &log, SHAPE_A + 0x2c, distances.len() as u32);
        log_double(e, &log, SHAPE_A + 0x30, spheres);
        let shape_b = logging_object(e, &log, SHAPE_B);
        let requests: Requests = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&requests);
        let answers = distances.to_vec();
        e.register_double(SHAPE_B + 0x2c, move |e, a| {
            let request = vec![
                e.mem.u32(a[1]),
                e.mem.u32(a[1] + 4),
                e.mem.u32(a[1] + 8),
                a[2],
            ];
            sink.borrow_mut().push(request);
            for (n, distance) in answers.iter().enumerate() {
                store_vec(e, a[2] + 0x10 * n as u32, [1.0, 0.0, 0.0, *distance]);
            }
            Ret::default()
        });
        let collector = logging_object(e, &log, COLLECTOR);
        let mut bodies = [0u32; 2];
        for (body, (shape, rows)) in bodies
            .iter_mut()
            .zip([(shape_a, ROWS_A), (shape_b, ROWS_B)])
        {
            let motion = e.mem.alloc(0x40);
            for (row, value) in rows.into_iter().enumerate() {
                store_vec(e, motion + 0x10 * row as u32, value);
            }
            *body = e.mem.alloc(0x10);
            e.mem.set_u32(*body, shape);
            e.mem.set_u32(*body + 8, motion);
        }
        let input = e.mem.alloc(0x100);
        e.mem.set_f32(input + 8, 1.0);
        store_vec(e, input + 0x50, [4.0, 8.0, 16.0, 2.0]);
        e.mem.set_f32(input + 0x60, 3.0);
        let s = Scene { e, log,
            body_a: bodies[0],
            body_b: bodies[1],
            input,
            collector,
            stack,
            router,
            stream,
            records,
            requests,
        };
        let _hits = flip_probe(s.e, FLIP_BODY_COLLECTOR_VTABLE);
        s.e.call(0x00d3_2370, &args![s.body_b, s.body_a, s.input, 0x1234u32]);

        s.e.call(
            0x00d3_2970,
            &args![0x77u32, s.body_b, s.body_a, s.input, 0x1235u32],
        );


        let distances=&[0.5f32];e.map(0x0100_0000,0x0030_0000);        let log = new_log();
        let (stream, records) = monitor(e, 0x400);
        let stack = e.mem.alloc(0x1000);
        let allocator = logging_object(e, &log, ALLOCATOR);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router, stack);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(SET_MUL_INVERSE_MUL, |e, a| {
            for (row, value) in MOVE.into_iter().enumerate() {
                store_vec(e, a[0] + 0x10 * row as u32, value);
            }
            Ret::default()
        });
        let spheres = e.mem.alloc(0x40);
        for (n, sphere) in SPHERES.into_iter().enumerate() {
            store_vec(e, spheres + 0x10 * n as u32, sphere);
        }
        let shape_a = logging_object(e, &log, SHAPE_A);
        log_double(e, &log, SHAPE_A + 0x2c, distances.len() as u32);
        log_double(e, &log, SHAPE_A + 0x30, spheres);
        let shape_b = logging_object(e, &log, SHAPE_B);
        let requests: Requests = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&requests);
        let answers = distances.to_vec();
        e.register_double(SHAPE_B + 0x2c, move |e, a| {
            let request = vec![
                e.mem.u32(a[1]),
                e.mem.u32(a[1] + 4),
                e.mem.u32(a[1] + 8),
                a[2],
            ];
            sink.borrow_mut().push(request);
            for (n, distance) in answers.iter().enumerate() {
                store_vec(e, a[2] + 0x10 * n as u32, [1.0, 0.0, 0.0, *distance]);
            }
            Ret::default()
        });
        let collector = logging_object(e, &log, COLLECTOR);
        let mut bodies = [0u32; 2];
        for (body, (shape, rows)) in bodies
            .iter_mut()
            .zip([(shape_a, ROWS_A), (shape_b, ROWS_B)])
        {
            let motion = e.mem.alloc(0x40);
            for (row, value) in rows.into_iter().enumerate() {
                store_vec(e, motion + 0x10 * row as u32, value);
            }
            *body = e.mem.alloc(0x10);
            e.mem.set_u32(*body, shape);
            e.mem.set_u32(*body + 8, motion);
        }
        let input = e.mem.alloc(0x100);
        e.mem.set_f32(input + 8, 1.0);
        store_vec(e, input + 0x50, [4.0, 8.0, 16.0, 2.0]);
        e.mem.set_f32(input + 0x60, 3.0);
        let s = Scene {
            e,
            log,
            body_a: bodies[0],
            body_b: bodies[1],
            input,
            collector,
            stack,
            router,
            stream,
            records,
            requests,
        };
        s.e.set_global(LARGE_FLOAT, 3.5f32);
        let _hits = flip_probe(s.e, FLIP_COLLECTOR_VTABLE);
args![s.body_b, s.body_a, s.input, 0x1236u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn symmetric_linear_casts_swap_the_bodies_and_negate_the_path() {
        Diff::new(entry!(0x00d3_23f0, agent_ops::hkpheightfieldagent::symmetric_linear_casts_swap_the_bodies_and_negate_the_path(Ptr, Ptr, Ptr, u32, u32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let distances: &[f32] = &[5.0];


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let (stream, records) = monitor(e, 0x400);
        let stack = e.mem.alloc(0x1000);
        let allocator = logging_object(e, &log, ALLOCATOR);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router, stack);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(SET_MUL_INVERSE_MUL, |e, a| {
            for (row, value) in MOVE.into_iter().enumerate() {
                store_vec(e, a[0] + 0x10 * row as u32, value);
            }
            Ret::default()
        });
        let spheres = e.mem.alloc(0x40);
        for (n, sphere) in SPHERES.into_iter().enumerate() {
            store_vec(e, spheres + 0x10 * n as u32, sphere);
        }
        let shape_a = logging_object(e, &log, SHAPE_A);
        log_double(e, &log, SHAPE_A + 0x2c, distances.len() as u32);
        log_double(e, &log, SHAPE_A + 0x30, spheres);
        let shape_b = logging_object(e, &log, SHAPE_B);
        let requests: Requests = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&requests);
        let answers = distances.to_vec();
        e.register_double(SHAPE_B + 0x2c, move |e, a| {
            let request = vec![
                e.mem.u32(a[1]),
                e.mem.u32(a[1] + 4),
                e.mem.u32(a[1] + 8),
                a[2],
            ];
            sink.borrow_mut().push(request);
            for (n, distance) in answers.iter().enumerate() {
                store_vec(e, a[2] + 0x10 * n as u32, [1.0, 0.0, 0.0, *distance]);
            }
            Ret::default()
        });
        let collector = logging_object(e, &log, COLLECTOR);
        let mut bodies = [0u32; 2];
        for (body, (shape, rows)) in bodies
            .iter_mut()
            .zip([(shape_a, ROWS_A), (shape_b, ROWS_B)])
        {
            let motion = e.mem.alloc(0x40);
            for (row, value) in rows.into_iter().enumerate() {
                store_vec(e, motion + 0x10 * row as u32, value);
            }
            *body = e.mem.alloc(0x10);
            e.mem.set_u32(*body, shape);
            e.mem.set_u32(*body + 8, motion);
        }
        let input = e.mem.alloc(0x100);
        e.mem.set_f32(input + 8, 1.0);
        store_vec(e, input + 0x50, [4.0, 8.0, 16.0, 2.0]);
        e.mem.set_f32(input + 0x60, 3.0);
        let s = Scene { e, log,
            body_a: bodies[0],
            body_b: bodies[1],
            input,
            collector,
            stack,
            router,
            stream,
            records,
            requests,
        };
        set_masks(s.e);
        s.e.set_global(LARGE_FLOAT, 3.5f32);
        let seen = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&seen);
        s.e.register_double(SHAPE_B + 0x30, move |e, a| {
            let collector: Vec<u32> = (0..18).map(|n| e.mem.u32(a[3] + 4 * n)).collect();
            let first: Vec<u32> = (0..9).map(|n| e.mem.u32(collector[17] + 4 * n)).collect();
            sink.borrow_mut().push((collector, first));
            Ret::default()
        });
        for (address, with_this) in [(0x00d3_23f0u32, false), (0x00d3_29f0, true)] {
            seen.borrow_mut().clear();
            let mut words = if with_this { vec![0x77u32] } else { vec![] };
            words.extend([s.body_b, s.body_a, s.input, 0x7777, 0]);
            s.e.call(address, &words);
            let seen = seen.borrow();



            let _first = &seen[0].1;





        }
args![s.body_b, s.body_a, s.input, 0x7777u32, 0x8888u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_height_field_agent_process_collision() {
        Diff::new(entry!(
            0x00d3_24e0,
            agent_ops::hkpheightfieldagent::hkp_height_field_agent_process_collision(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00cb_22f0, 0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let distances: &[f32] = &[0.5];

            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let (stream, records) = monitor(e, 0x400);
            let stack = e.mem.alloc(0x1000);
            let allocator = logging_object(e, &log, ALLOCATOR);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router, stack);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(SET_MUL_INVERSE_MUL, |e, a| {
                for (row, value) in MOVE.into_iter().enumerate() {
                    store_vec(e, a[0] + 0x10 * row as u32, value);
                }
                Ret::default()
            });
            let spheres = e.mem.alloc(0x40);
            for (n, sphere) in SPHERES.into_iter().enumerate() {
                store_vec(e, spheres + 0x10 * n as u32, sphere);
            }
            let shape_a = logging_object(e, &log, SHAPE_A);
            log_double(e, &log, SHAPE_A + 0x2c, distances.len() as u32);
            log_double(e, &log, SHAPE_A + 0x30, spheres);
            let shape_b = logging_object(e, &log, SHAPE_B);
            let requests: Requests = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&requests);
            let answers = distances.to_vec();
            e.register_double(SHAPE_B + 0x2c, move |e, a| {
                let request = vec![
                    e.mem.u32(a[1]),
                    e.mem.u32(a[1] + 4),
                    e.mem.u32(a[1] + 8),
                    a[2],
                ];
                sink.borrow_mut().push(request);
                for (n, distance) in answers.iter().enumerate() {
                    store_vec(e, a[2] + 0x10 * n as u32, [1.0, 0.0, 0.0, *distance]);
                }
                Ret::default()
            });
            let collector = logging_object(e, &log, COLLECTOR);
            let mut bodies = [0u32; 2];
            for (body, (shape, rows)) in bodies
                .iter_mut()
                .zip([(shape_a, ROWS_A), (shape_b, ROWS_B)])
            {
                let motion = e.mem.alloc(0x40);
                for (row, value) in rows.into_iter().enumerate() {
                    store_vec(e, motion + 0x10 * row as u32, value);
                }
                *body = e.mem.alloc(0x10);
                e.mem.set_u32(*body, shape);
                e.mem.set_u32(*body + 8, motion);
            }
            let input = e.mem.alloc(0x100);
            e.mem.set_f32(input + 8, 1.0);
            store_vec(e, input + 0x50, [4.0, 8.0, 16.0, 2.0]);
            e.mem.set_f32(input + 0x60, 3.0);
            let s = Scene {
                e,
                log,
                body_a: bodies[0],
                body_b: bodies[1],
                input,
                collector,
                stack,
                router,
                stream,
                records,
                requests,
            };
            let manager = logging_object(s.e, &s.log, MANAGER);
            capture(s.e, MANAGER + 0xc, 0xffff, &[]);
            let this = s.e.mem.alloc(0x20);
            let ids = s.e.mem.alloc(8);
            s.e.mem.set_u16(ids, 0xffff);
            s.e.mem.set_u32(this + 8, manager);
            s.e.mem.set_u32(this + 0xc, ids);
            s.e.mem.set_u32(this + 0x10, 1);
            let area = s.e.mem.alloc(0x100);
            let output = s.e.mem.alloc(0x10);
            s.e.mem.set_u32(output, area);
            args![this, s.body_a, s.body_b, s.input, output].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_height_field_agent_scalar_deleting_destructor() {
        Diff::new(entry!(0x00d3_27e0, agent_ops::hkpheightfieldagent::hkp_height_field_agent_scalar_deleting_destructor(Ptr, u8) -> Ptr)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let distances: &[f32] = &[];


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let (stream, records) = monitor(e, 0x400);
        let stack = e.mem.alloc(0x1000);
        let allocator = logging_object(e, &log, ALLOCATOR);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router, stack);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(SET_MUL_INVERSE_MUL, |e, a| {
            for (row, value) in MOVE.into_iter().enumerate() {
                store_vec(e, a[0] + 0x10 * row as u32, value);
            }
            Ret::default()
        });
        let spheres = e.mem.alloc(0x40);
        for (n, sphere) in SPHERES.into_iter().enumerate() {
            store_vec(e, spheres + 0x10 * n as u32, sphere);
        }
        let shape_a = logging_object(e, &log, SHAPE_A);
        log_double(e, &log, SHAPE_A + 0x2c, distances.len() as u32);
        log_double(e, &log, SHAPE_A + 0x30, spheres);
        let shape_b = logging_object(e, &log, SHAPE_B);
        let requests: Requests = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&requests);
        let answers = distances.to_vec();
        e.register_double(SHAPE_B + 0x2c, move |e, a| {
            let request = vec![
                e.mem.u32(a[1]),
                e.mem.u32(a[1] + 4),
                e.mem.u32(a[1] + 8),
                a[2],
            ];
            sink.borrow_mut().push(request);
            for (n, distance) in answers.iter().enumerate() {
                store_vec(e, a[2] + 0x10 * n as u32, [1.0, 0.0, 0.0, *distance]);
            }
            Ret::default()
        });
        let collector = logging_object(e, &log, COLLECTOR);
        let mut bodies = [0u32; 2];
        for (body, (shape, rows)) in bodies
            .iter_mut()
            .zip([(shape_a, ROWS_A), (shape_b, ROWS_B)])
        {
            let motion = e.mem.alloc(0x40);
            for (row, value) in rows.into_iter().enumerate() {
                store_vec(e, motion + 0x10 * row as u32, value);
            }
            *body = e.mem.alloc(0x10);
            e.mem.set_u32(*body, shape);
            e.mem.set_u32(*body + 8, motion);
        }
        let input = e.mem.alloc(0x100);
        e.mem.set_f32(input + 8, 1.0);
        store_vec(e, input + 0x50, [4.0, 8.0, 16.0, 2.0]);
        e.mem.set_f32(input + 0x60, 3.0);
        let s = Scene { e, log,
            body_a: bodies[0],
            body_b: bodies[1],
            input,
            collector,
            stack,
            router,
            stream,
            records,
            requests,
        };
        let _allocator = s.e.mem.u32(s.router + 0x10);
        let this = s.e.mem.alloc(0x30);
        s.e.mem.set_u16(this + 4, 0x30);
        s.e.mem.set_u32(this + 0xc, 0x5555);
        s.e.mem.set_u32(this + 0x10, 3);
        s.e.mem.set_u32(this + 0x14, 5);
args![this, 0xffff_ff01u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_symmetric_agent_linear_cast_height_field_agent_process_collision() {
        Diff::new(entry!(0x00d3_2850, agent_ops::hkpheightfieldagent::hkp_symmetric_agent_linear_cast_height_field_agent_process_collision(Ptr, Ptr, Ptr, Ptr, Ptr))).goes_by_address(&[0x00d3_24e0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let distances: &[f32] = &[0.5];


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let (stream, records) = monitor(e, 0x400);
        let stack = e.mem.alloc(0x1000);
        let allocator = logging_object(e, &log, ALLOCATOR);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router, stack);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(SET_MUL_INVERSE_MUL, |e, a| {
            for (row, value) in MOVE.into_iter().enumerate() {
                store_vec(e, a[0] + 0x10 * row as u32, value);
            }
            Ret::default()
        });
        let spheres = e.mem.alloc(0x40);
        for (n, sphere) in SPHERES.into_iter().enumerate() {
            store_vec(e, spheres + 0x10 * n as u32, sphere);
        }
        let shape_a = logging_object(e, &log, SHAPE_A);
        log_double(e, &log, SHAPE_A + 0x2c, distances.len() as u32);
        log_double(e, &log, SHAPE_A + 0x30, spheres);
        let shape_b = logging_object(e, &log, SHAPE_B);
        let requests: Requests = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&requests);
        let answers = distances.to_vec();
        e.register_double(SHAPE_B + 0x2c, move |e, a| {
            let request = vec![
                e.mem.u32(a[1]),
                e.mem.u32(a[1] + 4),
                e.mem.u32(a[1] + 8),
                a[2],
            ];
            sink.borrow_mut().push(request);
            for (n, distance) in answers.iter().enumerate() {
                store_vec(e, a[2] + 0x10 * n as u32, [1.0, 0.0, 0.0, *distance]);
            }
            Ret::default()
        });
        let collector = logging_object(e, &log, COLLECTOR);
        let mut bodies = [0u32; 2];
        for (body, (shape, rows)) in bodies
            .iter_mut()
            .zip([(shape_a, ROWS_A), (shape_b, ROWS_B)])
        {
            let motion = e.mem.alloc(0x40);
            for (row, value) in rows.into_iter().enumerate() {
                store_vec(e, motion + 0x10 * row as u32, value);
            }
            *body = e.mem.alloc(0x10);
            e.mem.set_u32(*body, shape);
            e.mem.set_u32(*body + 8, motion);
        }
        let input = e.mem.alloc(0x100);
        e.mem.set_f32(input + 8, 1.0);
        store_vec(e, input + 0x50, [4.0, 8.0, 16.0, 2.0]);
        e.mem.set_f32(input + 0x60, 3.0);
        let s = Scene { e, log,
            body_a: bodies[0],
            body_b: bodies[1],
            input,
            collector,
            stack,
            router,
            stream,
            records,
            requests,
        };
        set_masks(s.e);
        let manager = logging_object(s.e, &s.log, MANAGER);
        capture(s.e, MANAGER + 0xc, 5, &[]);
        let this = s.e.mem.alloc(0x20);
        let ids = s.e.mem.alloc(8);
        s.e.mem.set_u16(ids, 0xffff);
        s.e.mem.set_u32(this + 8, manager);
        s.e.mem.set_u32(this + 0xc, ids);
        s.e.mem.set_u32(this + 0x10, 1);
        let area = s.e.mem.alloc(0x100);
        let output = s.e.mem.alloc(0x3100);
        s.e.mem.set_u32(output, area);
args![this, s.body_b, s.body_a, s.input, output].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_symmetric_agent_linear_cast_height_field_agent_get_penetrations() {
        Diff::new(entry!(0x00d3_2970, agent_ops::hkpheightfieldagent::hkp_symmetric_agent_linear_cast_height_field_agent_get_penetrations(Ptr, Ptr, Ptr, Ptr, u32))).goes_by_address(&[0x00d3_2150]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let distances: &[f32] = &[-1.0];


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let (stream, records) = monitor(e, 0x400);
        let stack = e.mem.alloc(0x1000);
        let allocator = logging_object(e, &log, ALLOCATOR);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router, stack);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(SET_MUL_INVERSE_MUL, |e, a| {
            for (row, value) in MOVE.into_iter().enumerate() {
                store_vec(e, a[0] + 0x10 * row as u32, value);
            }
            Ret::default()
        });
        let spheres = e.mem.alloc(0x40);
        for (n, sphere) in SPHERES.into_iter().enumerate() {
            store_vec(e, spheres + 0x10 * n as u32, sphere);
        }
        let shape_a = logging_object(e, &log, SHAPE_A);
        log_double(e, &log, SHAPE_A + 0x2c, distances.len() as u32);
        log_double(e, &log, SHAPE_A + 0x30, spheres);
        let shape_b = logging_object(e, &log, SHAPE_B);
        let requests: Requests = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&requests);
        let answers = distances.to_vec();
        e.register_double(SHAPE_B + 0x2c, move |e, a| {
            let request = vec![
                e.mem.u32(a[1]),
                e.mem.u32(a[1] + 4),
                e.mem.u32(a[1] + 8),
                a[2],
            ];
            sink.borrow_mut().push(request);
            for (n, distance) in answers.iter().enumerate() {
                store_vec(e, a[2] + 0x10 * n as u32, [1.0, 0.0, 0.0, *distance]);
            }
            Ret::default()
        });
        let collector = logging_object(e, &log, COLLECTOR);
        let mut bodies = [0u32; 2];
        for (body, (shape, rows)) in bodies
            .iter_mut()
            .zip([(shape_a, ROWS_A), (shape_b, ROWS_B)])
        {
            let motion = e.mem.alloc(0x40);
            for (row, value) in rows.into_iter().enumerate() {
                store_vec(e, motion + 0x10 * row as u32, value);
            }
            *body = e.mem.alloc(0x10);
            e.mem.set_u32(*body, shape);
            e.mem.set_u32(*body + 8, motion);
        }
        let input = e.mem.alloc(0x100);
        e.mem.set_f32(input + 8, 1.0);
        store_vec(e, input + 0x50, [4.0, 8.0, 16.0, 2.0]);
        e.mem.set_f32(input + 0x60, 3.0);
        let s = Scene { e, log,
            body_a: bodies[0],
            body_b: bodies[1],
            input,
            collector,
            stack,
            router,
            stream,
            records,
            requests,
        };
        let _hits = flip_probe(s.e, FLIP_BODY_COLLECTOR_VTABLE);
        s.e.call(0x00d3_2370, &args![s.body_b, s.body_a, s.input, 0x1234u32]);




args![0x77u32, s.body_b, s.body_a, s.input, 0x1235u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_symmetric_agent_linear_cast_height_field_agent_get_closest_points() {
        Diff::new(entry!(0x00d3_29b0, agent_ops::hkpheightfieldagent::hkp_symmetric_agent_linear_cast_height_field_agent_get_closest_points(Ptr, Ptr, Ptr, Ptr, u32))).goes_by_address(&[0x00d3_2170]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let distances: &[f32] = &[-1.0];


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let (stream, records) = monitor(e, 0x400);
        let stack = e.mem.alloc(0x1000);
        let allocator = logging_object(e, &log, ALLOCATOR);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router, stack);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(SET_MUL_INVERSE_MUL, |e, a| {
            for (row, value) in MOVE.into_iter().enumerate() {
                store_vec(e, a[0] + 0x10 * row as u32, value);
            }
            Ret::default()
        });
        let spheres = e.mem.alloc(0x40);
        for (n, sphere) in SPHERES.into_iter().enumerate() {
            store_vec(e, spheres + 0x10 * n as u32, sphere);
        }
        let shape_a = logging_object(e, &log, SHAPE_A);
        log_double(e, &log, SHAPE_A + 0x2c, distances.len() as u32);
        log_double(e, &log, SHAPE_A + 0x30, spheres);
        let shape_b = logging_object(e, &log, SHAPE_B);
        let requests: Requests = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&requests);
        let answers = distances.to_vec();
        e.register_double(SHAPE_B + 0x2c, move |e, a| {
            let request = vec![
                e.mem.u32(a[1]),
                e.mem.u32(a[1] + 4),
                e.mem.u32(a[1] + 8),
                a[2],
            ];
            sink.borrow_mut().push(request);
            for (n, distance) in answers.iter().enumerate() {
                store_vec(e, a[2] + 0x10 * n as u32, [1.0, 0.0, 0.0, *distance]);
            }
            Ret::default()
        });
        let collector = logging_object(e, &log, COLLECTOR);
        let mut bodies = [0u32; 2];
        for (body, (shape, rows)) in bodies
            .iter_mut()
            .zip([(shape_a, ROWS_A), (shape_b, ROWS_B)])
        {
            let motion = e.mem.alloc(0x40);
            for (row, value) in rows.into_iter().enumerate() {
                store_vec(e, motion + 0x10 * row as u32, value);
            }
            *body = e.mem.alloc(0x10);
            e.mem.set_u32(*body, shape);
            e.mem.set_u32(*body + 8, motion);
        }
        let input = e.mem.alloc(0x100);
        e.mem.set_f32(input + 8, 1.0);
        store_vec(e, input + 0x50, [4.0, 8.0, 16.0, 2.0]);
        e.mem.set_f32(input + 0x60, 3.0);
        let s = Scene { e, log,
            body_a: bodies[0],
            body_b: bodies[1],
            input,
            collector,
            stack,
            router,
            stream,
            records,
            requests,
        };
        let _hits = flip_probe(s.e, FLIP_BODY_COLLECTOR_VTABLE);
        s.e.call(0x00d3_2370, &args![s.body_b, s.body_a, s.input, 0x1234u32]);

        s.e.call(
            0x00d3_2970,
            &args![0x77u32, s.body_b, s.body_a, s.input, 0x1235u32],
        );


        let distances=&[0.5f32];e.map(0x0100_0000,0x0030_0000);        let log = new_log();
        let (stream, records) = monitor(e, 0x400);
        let stack = e.mem.alloc(0x1000);
        let allocator = logging_object(e, &log, ALLOCATOR);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router, stack);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(SET_MUL_INVERSE_MUL, |e, a| {
            for (row, value) in MOVE.into_iter().enumerate() {
                store_vec(e, a[0] + 0x10 * row as u32, value);
            }
            Ret::default()
        });
        let spheres = e.mem.alloc(0x40);
        for (n, sphere) in SPHERES.into_iter().enumerate() {
            store_vec(e, spheres + 0x10 * n as u32, sphere);
        }
        let shape_a = logging_object(e, &log, SHAPE_A);
        log_double(e, &log, SHAPE_A + 0x2c, distances.len() as u32);
        log_double(e, &log, SHAPE_A + 0x30, spheres);
        let shape_b = logging_object(e, &log, SHAPE_B);
        let requests: Requests = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&requests);
        let answers = distances.to_vec();
        e.register_double(SHAPE_B + 0x2c, move |e, a| {
            let request = vec![
                e.mem.u32(a[1]),
                e.mem.u32(a[1] + 4),
                e.mem.u32(a[1] + 8),
                a[2],
            ];
            sink.borrow_mut().push(request);
            for (n, distance) in answers.iter().enumerate() {
                store_vec(e, a[2] + 0x10 * n as u32, [1.0, 0.0, 0.0, *distance]);
            }
            Ret::default()
        });
        let collector = logging_object(e, &log, COLLECTOR);
        let mut bodies = [0u32; 2];
        for (body, (shape, rows)) in bodies
            .iter_mut()
            .zip([(shape_a, ROWS_A), (shape_b, ROWS_B)])
        {
            let motion = e.mem.alloc(0x40);
            for (row, value) in rows.into_iter().enumerate() {
                store_vec(e, motion + 0x10 * row as u32, value);
            }
            *body = e.mem.alloc(0x10);
            e.mem.set_u32(*body, shape);
            e.mem.set_u32(*body + 8, motion);
        }
        let input = e.mem.alloc(0x100);
        e.mem.set_f32(input + 8, 1.0);
        store_vec(e, input + 0x50, [4.0, 8.0, 16.0, 2.0]);
        e.mem.set_f32(input + 0x60, 3.0);
        let s = Scene {
            e,
            log,
            body_a: bodies[0],
            body_b: bodies[1],
            input,
            collector,
            stack,
            router,
            stream,
            records,
            requests,
        };
        s.e.set_global(LARGE_FLOAT, 3.5f32);
        let _hits = flip_probe(s.e, FLIP_COLLECTOR_VTABLE);
        s.e.call(0x00d3_23b0, &args![s.body_b, s.body_a, s.input, 0x1236u32]);
args![0x77u32, s.body_b, s.body_a, s.input, 0x1237u32].to_vec()
}).run().assert_same();
    }
}

mod hkpspherecapsuleagent {
    const ZERO_F32: u32 = 0x0101_1d78;
    const THREE_F32: u32 = 0x0101_7718;
    const HALF_F32: u32 = 0x0101_6248;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{agent_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const MANAGER: u32 = 0x0900_0000;
    const OBJECT: u32 = 0x0920_0000;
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
    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;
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
    #[test]
    fn hkp_sphere_capsule_agent_cleanup() {
        Diff::new(entry!(
            0x00d3_e2b0,
            agent_ops::hkpspherecapsuleagent::hkp_sphere_capsule_agent_cleanup(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (id, param) = [(7u16, 0x55u32), (0xffff, 0x66)][0];

            e.map(0x0100_0000, 0x0030_0000);

            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            for lane in 0..4u32 {
                e.mem.set_u32(0x010c_44d0 + 4 * lane, 0x8000_0000);
                let sign = if lane < 3 { 0x8000_0000 } else { 0 };
                e.mem.set_u32(0x010c_4c00 + 4 * lane, sign);
            }

            let log = new_log();
            let manager = logging_object(e, &log, MANAGER);
            let this = logging_object(e, &log, OBJECT);
            e.mem.set_u32(this + 8, manager);
            e.mem.set_u16(this + 0xc, id);
            args![this, param].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkptransformagent {
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const LARGE_FLOAT: u32 = 0x0104_da48;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::agent_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const QUATERNION_SET_MUL: u32 = 0x00c6_6320;
    const TRANSFORM_SET_MUL: u32 = 0x00cb_2240;
    const CHILD: u32 = 0x0900_0000;
    const CHILD_TYPE: u32 = 3;
    const OTHER_TYPE: u32 = 7;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Rig<'a> {
        e: &'a mut Engine,
        log: Log,
        this: u32,
        child: u32,
        transform_shape: u32,
        child_shape: u32,
        motion: u32,
        body_a: u32,
        body_b: u32,
        input: u32,
        dispatcher: u32,
    }
    const THIS: u32 = 0x0910_0000;
    pub(crate) fn body(e: &mut Engine, shape: u32, motion: u32) -> u32 {
        let body = e.mem.alloc(0x10);
        e.mem.set_u32(body, shape);
        e.mem.set_u32(body + 8, motion);
        body
    }
    pub(crate) fn input(e: &mut Engine) -> (u32, u32) {
        let dispatcher = e.mem.alloc(0x1000);
        let input = e.mem.alloc(0x100);
        e.mem.set_u32(input, dispatcher);
        (input, dispatcher)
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
    pub(crate) fn shape(e: &mut Engine, shape_type: u32, bv: u32, child: u32) -> u32 {
        let shape = e.mem.alloc(0x20);
        e.mem.set_u32(shape + 0xc, shape_type);
        e.mem.set_u32(shape + 0x10, bv);
        e.mem.set_u32(shape + 0x18, child);
        shape
    }
    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;
    const COLLECTOR: u32 = 0x0920_0000;
    fn lay_out_motion(r: &mut Rig) {
        let columns = [
            [1.0f32, 2.0, 3.0, 4.0],
            [5.0, 6.0, 7.0, 8.0],
            [9.0, 10.0, 11.0, 12.0],
            [0.5, 1.5, 2.5, 3.5],
        ];
        for (index, column) in columns.iter().enumerate() {
            for (lane, value) in column.iter().enumerate() {
                r.e.mem.set_f32(
                    r.transform_shape + 0x30 + 0x10 * index as u32 + 4 * lane as u32,
                    *value,
                );
            }
        }
        for (lane, value) in [10.0f32, 20.0, 30.0, 40.0].into_iter().enumerate() {
            r.e.mem.set_f32(r.motion + 0x80 + 4 * lane as u32, value);
        }
        for offset in (0x40..0x60).chain(0x90..0xa0) {
            r.e.mem.set_u8(r.motion + offset, offset as u8);
        }
        r.e.mem.set_u32(r.motion + 0xa0, 0x7f80_0001);
    }
    pub(crate) fn monitor(e: &mut Engine, room: u32) -> (u32, u32) {
        e.set_global(PROFILE_SLOT, 3u32);
        let stream = e.mem.alloc(0x20);
        let records = e.mem.alloc(room);
        e.mem.set_u32(stream + 4, records);
        e.mem.set_u32(stream + 0xc, records);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        (stream, records)
    }
    fn snapshot(e: &mut Engine, log: &Log, address: u32, index: usize, eax: u32) -> Bytes {
        let seen: Bytes = Rc::new(RefCell::new(Vec::new()));
        let copies = Rc::clone(&seen);
        let log = Rc::clone(log);
        e.register_double(address, move |e, a| {
            log.borrow_mut().push((address, a.to_vec()));
            copies.borrow_mut().push(e.mem.bytes(a[index], 0xc0));
            Ret {
                eax,
                ..Ret::default()
            }
        });
        seen
    }
    type Bytes = Rc<RefCell<Vec<Vec<u8>>>>;
    const STATIC_FUNCTION: u32 = 0x0940_0000;
    fn offer(r: &mut Rig, row: u32, index: u8, slot: u32, function: u32) {
        set_matrix(r.e, r.dispatcher, row, (CHILD_TYPE, OTHER_TYPE), index);
        set_entry(r.e, r.dispatcher, index, slot, function);
    }
    pub(crate) fn set_entry(e: &mut Engine, dispatcher: u32, index: u8, slot: u32, function: u32) {
        e.mem.set_u32(
            dispatcher + 0x9a0 + u32::from(index) * 0x14 + slot,
            function,
        );
    }
    pub(crate) fn set_matrix(
        e: &mut Engine,
        dispatcher: u32,
        offset: u32,
        types: (u32, u32),
        index: u8,
    ) {
        e.mem
            .set_u8(dispatcher + offset + (types.0 << 5) + types.1, index);
    }
    fn capture(e: &mut Engine, log: &Log, address: u32, index: usize, n: u32, eax: u32) -> Seen {
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        let copies = Rc::clone(&seen);
        let log = Rc::clone(log);
        e.register_double(address, move |e, a| {
            log.borrow_mut().push((address, a.to_vec()));
            let words = (0..n).map(|word| e.mem.u32(a[index] + 4 * word)).collect();
            copies.borrow_mut().push(words);
            Ret {
                eax,
                ..Ret::default()
            }
        });
        seen
    }
    type Seen = Rc<RefCell<Vec<Vec<u32>>>>;
    fn words(e: &Engine, at: u32, n: u32) -> Vec<u32> {
        (0..n).map(|word| e.mem.u32(at + 4 * word)).collect()
    }
    fn cast_double(e: &mut Engine, log: &Log, address: u32, copy: usize) -> CastSeen {
        let seen: CastSeen = Rc::new(RefCell::new(Vec::new()));
        let copies = Rc::clone(&seen);
        let log = Rc::clone(log);
        e.register_double(address, move |e, a| {
            log.borrow_mut().push((address, a.to_vec()));
            let second = if a[copy + 2] == 0 {
                Vec::new()
            } else {
                collector_words(e, a[copy + 2])
            };
            copies.borrow_mut().push((
                words(e, a[copy] + 0x50, 4),
                words(e, a[copy] + 0x6c, 1),
                collector_words(e, a[copy + 1]),
                second,
            ));
            Ret::default()
        });
        seen
    }
    fn prepare_path(r: &mut Rig) {
        for lane in 0..4u32 {
            r.e.mem
                .set_f32(r.input + 0x50 + 4 * lane, (lane + 1) as f32);
            r.e.mem.set_u32(0x010c_44d0 + 4 * lane, 0x8000_0000);
        }
        r.e.mem.set_u32(r.input + 0x6c, 0x6c6c);
    }
    type CastSeen = crate::Observations<(Vec<u32>, Vec<u32>, Vec<u32>, Vec<u32>)>;
    fn collector_words(e: &Engine, collector: u32) -> Vec<u32> {
        let mut out = words(e, collector, 2);
        out.extend(words(e, collector + 0x10, 5));
        out
    }
    #[test]
    fn hkp_transform_agent_cleanup() {
        Diff::new(entry!(
            0x00d4_29c0,
            agent_ops::hkptransformagent::hkp_transform_agent_cleanup(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
            let child = logging_object(e, &log, CHILD);
            let this = logging_object(e, &log, THIS);
            e.mem.set_u32(this + 0xc, child);
            let child_shape = shape(e, CHILD_TYPE, 0, 0);
            let transform_shape = e.mem.alloc(0x80);
            e.mem.set_u32(transform_shape + 0x14, child_shape);
            let motion = e.mem.alloc(0xb0);
            let other_shape = shape(e, OTHER_TYPE, 0, 0);
            let body_a = body(e, transform_shape, motion);
            let body_b = body(e, other_shape, 0x5678);
            let (input, dispatcher) = input(e);
            log_double(e, &log, TRANSFORM_SET_MUL, 0);
            log_double(e, &log, QUATERNION_SET_MUL, 0);
            let r = Rig {
                e,
                log,
                this,
                child,
                transform_shape,
                child_shape,
                motion,
                body_a,
                body_b,
                input,
                dispatcher,
            };
            args![r.this, 0x44u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_transform_agent_calc_content_statistics() {
        Diff::new(entry!(
            0x00d4_29e0,
            agent_ops::hkptransformagent::hkp_transform_agent_calc_content_statistics(
                Ptr, Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
            let child = logging_object(e, &log, CHILD);
            let this = logging_object(e, &log, THIS);
            e.mem.set_u32(this + 0xc, child);
            let child_shape = shape(e, CHILD_TYPE, 0, 0);
            let transform_shape = e.mem.alloc(0x80);
            e.mem.set_u32(transform_shape + 0x14, child_shape);
            let motion = e.mem.alloc(0xb0);
            let other_shape = shape(e, OTHER_TYPE, 0, 0);
            let body_a = body(e, transform_shape, motion);
            let body_b = body(e, other_shape, 0x5678);
            let (input, dispatcher) = input(e);
            log_double(e, &log, TRANSFORM_SET_MUL, 0);
            log_double(e, &log, QUATERNION_SET_MUL, 0);
            let r = Rig {
                e,
                log,
                this,
                child,
                transform_shape,
                child_shape,
                motion,
                body_a,
                body_b,
                input,
                dispatcher,
            };
            let collector = logging_object(r.e, &r.log, COLLECTOR);
            args![r.this, collector, 0x99u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_transform_agent_warp_time() {
        Diff::new(entry!(
            0x00d4_2a10,
            agent_ops::hkptransformagent::hkp_transform_agent_warp_time(Ptr, f32, f32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
            let child = logging_object(e, &log, CHILD);
            let this = logging_object(e, &log, THIS);
            e.mem.set_u32(this + 0xc, child);
            let child_shape = shape(e, CHILD_TYPE, 0, 0);
            let transform_shape = e.mem.alloc(0x80);
            e.mem.set_u32(transform_shape + 0x14, child_shape);
            let motion = e.mem.alloc(0xb0);
            let other_shape = shape(e, OTHER_TYPE, 0, 0);
            let body_a = body(e, transform_shape, motion);
            let body_b = body(e, other_shape, 0x5678);
            let (input, dispatcher) = input(e);
            log_double(e, &log, TRANSFORM_SET_MUL, 0);
            log_double(e, &log, QUATERNION_SET_MUL, 0);
            let r = Rig {
                e,
                log,
                this,
                child,
                transform_shape,
                child_shape,
                motion,
                body_a,
                body_b,
                input,
                dispatcher,
            };
            args![r.this, f32::from_bits(0x7f80_0001), 2.5f32, 0x66u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_transform_agent_process_collision() {
        Diff::new(entry!(
            0x00d4_2b50,
            agent_ops::hkptransformagent::hkp_transform_agent_process_collision(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00cb_2240, 0x00c6_6320])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
            let child = logging_object(e, &log, CHILD);
            let this = logging_object(e, &log, THIS);
            e.mem.set_u32(this + 0xc, child);
            let child_shape = shape(e, CHILD_TYPE, 0, 0);
            let transform_shape = e.mem.alloc(0x80);
            e.mem.set_u32(transform_shape + 0x14, child_shape);
            let motion = e.mem.alloc(0xb0);
            let other_shape = shape(e, OTHER_TYPE, 0, 0);
            let body_a = body(e, transform_shape, motion);
            let body_b = body(e, other_shape, 0x5678);
            let (input, dispatcher) = input(e);
            log_double(e, &log, TRANSFORM_SET_MUL, 0);
            log_double(e, &log, QUATERNION_SET_MUL, 0);
            let mut r = Rig {
                e,
                log,
                this,
                child,
                transform_shape,
                child_shape,
                motion,
                body_a,
                body_b,
                input,
                dispatcher,
            };
            let (_stream, _records) = monitor(r.e, 0x100);
            lay_out_motion(&mut r);

            let _seen = snapshot(r.e, &r.log, CHILD + 0x18, 1, 0);
            args![r.this, r.body_a, r.body_b, r.input, 0x6161u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn static_linear_cast_passes_both_collectors() {
        Diff::new(entry!(
            0x00d4_2d60,
            agent_ops::hkptransformagent::static_linear_cast_passes_both_collectors(
                Ptr, Ptr, Ptr, u32, u32
            )
        ))
        .goes_by_address(&[0x00cb_2240])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
            let child = logging_object(e, &log, CHILD);
            let this = logging_object(e, &log, THIS);
            e.mem.set_u32(this + 0xc, child);
            let child_shape = shape(e, CHILD_TYPE, 0, 0);
            let transform_shape = e.mem.alloc(0x80);
            e.mem.set_u32(transform_shape + 0x14, child_shape);
            let motion = e.mem.alloc(0xb0);
            let other_shape = shape(e, OTHER_TYPE, 0, 0);
            let body_a = body(e, transform_shape, motion);
            let body_b = body(e, other_shape, 0x5678);
            let (input, dispatcher) = input(e);
            log_double(e, &log, TRANSFORM_SET_MUL, 0);
            log_double(e, &log, QUATERNION_SET_MUL, 0);
            let mut r = Rig {
                e,
                log,
                this,
                child,
                transform_shape,
                child_shape,
                motion,
                body_a,
                body_b,
                input,
                dispatcher,
            };
            offer(&mut r, 0x1a0, 5, 0xc, STATIC_FUNCTION + 0xc);
            log_double(r.e, &r.log, STATIC_FUNCTION + 0xc, 0);
            args![r.body_a, r.body_b, r.input, 0xc1u32, 0xc2u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_transform_agent_update_shape_collection_filter() {
        Diff::new(entry!(
            0x00d4_2fc0,
            agent_ops::hkptransformagent::hkp_transform_agent_update_shape_collection_filter(
                Ptr, Ptr, Ptr, u32, u32
            )
        ))
        .goes_by_address(&[0x00cb_2240])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
            let child = logging_object(e, &log, CHILD);
            let this = logging_object(e, &log, THIS);
            e.mem.set_u32(this + 0xc, child);
            let child_shape = shape(e, CHILD_TYPE, 0, 0);
            let transform_shape = e.mem.alloc(0x80);
            e.mem.set_u32(transform_shape + 0x14, child_shape);
            let motion = e.mem.alloc(0xb0);
            let other_shape = shape(e, OTHER_TYPE, 0, 0);
            let body_a = body(e, transform_shape, motion);
            let body_b = body(e, other_shape, 0x5678);
            let (input, dispatcher) = input(e);
            log_double(e, &log, TRANSFORM_SET_MUL, 0);
            log_double(e, &log, QUATERNION_SET_MUL, 0);
            let r = Rig {
                e,
                log,
                this,
                child,
                transform_shape,
                child_shape,
                motion,
                body_a,
                body_b,
                input,
                dispatcher,
            };
            let _seen = capture(r.e, &r.log, CHILD + 0x20, 1, 4, 0);
            args![r.this, r.body_a, r.body_b, 3u32, 4u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn symmetric_static_linear_cast_negates_the_path_and_wraps_both_collectors() {
        Diff::new(entry!(0x00d4_3370, agent_ops::hkptransformagent::symmetric_static_linear_cast_negates_the_path_and_wraps_both_collectors(Ptr, Ptr, Ptr, u32, u32))).goes_by_address(&[0x00d4_2d60]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let start = [0xc2u32, 0][0];


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
        let child = logging_object(e, &log, CHILD);
        let this = logging_object(e, &log, THIS);
        e.mem.set_u32(this + 0xc, child);
        let child_shape = shape(e, CHILD_TYPE, 0, 0);
        let transform_shape = e.mem.alloc(0x80);
        e.mem.set_u32(transform_shape + 0x14, child_shape);
        let motion = e.mem.alloc(0xb0);
        let other_shape = shape(e, OTHER_TYPE, 0, 0);
        let body_a = body(e, transform_shape, motion);
        let body_b = body(e, other_shape, 0x5678);
        let (input, dispatcher) = input(e);
        log_double(e, &log, TRANSFORM_SET_MUL, 0);
        log_double(e, &log, QUATERNION_SET_MUL, 0);
        let mut r = Rig { e, log,
            this,
            child,
            transform_shape,
            child_shape,
            motion,
            body_a,
            body_b,
            input,
            dispatcher,
        };
            prepare_path(&mut r);
            offer(&mut r, 0x1a0, 5, 0xc, STATIC_FUNCTION + 0xc);
            let _seen = cast_double(r.e, &r.log, STATIC_FUNCTION + 0xc, 2);
args![r.body_b, r.body_a, r.input, 0xc1u32, start].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_symmetric_agent_linear_cast_transform_agent_process_collision() {
        Diff::new(entry!(0x00d4_34e0, agent_ops::hkptransformagent::hkp_symmetric_agent_linear_cast_transform_agent_process_collision(Ptr, Ptr, Ptr, Ptr, Ptr))).goes_by_address(&[0x00d4_2b50]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
        let child = logging_object(e, &log, CHILD);
        let this = logging_object(e, &log, THIS);
        e.mem.set_u32(this + 0xc, child);
        let child_shape = shape(e, CHILD_TYPE, 0, 0);
        let transform_shape = e.mem.alloc(0x80);
        e.mem.set_u32(transform_shape + 0x14, child_shape);
        let motion = e.mem.alloc(0xb0);
        let other_shape = shape(e, OTHER_TYPE, 0, 0);
        let body_a = body(e, transform_shape, motion);
        let body_b = body(e, other_shape, 0x5678);
        let (input, dispatcher) = input(e);
        log_double(e, &log, TRANSFORM_SET_MUL, 0);
        log_double(e, &log, QUATERNION_SET_MUL, 0);
        let r = Rig { e, log,
            this,
            child,
            transform_shape,
            child_shape,
            motion,
            body_a,
            body_b,
            input,
            dispatcher,
        };
        monitor(r.e, 0x100);
        let output = r.e.mem.alloc(0x3100);
        let contacts = r.e.mem.alloc(0x100);
        r.e.mem.set_u32(output, contacts);
let (old_time,new_time,toi_bytes)=(0.5f32,0.25f32,[1u8,2,0x12]);
        r.e.mem.set_f32(output + 0x3030, old_time);
        for lane in 0..4u32 {
            r.e.mem
                .set_f32(output + 0x3020 + 4 * lane, (lane + 1) as f32);
        }
        for (index, byte) in toi_bytes.into_iter().enumerate() {
            r.e.mem.set_u8(output + 0x3048 + index as u32, byte);
        }
        for index in 0..4u32 {
            r.e.mem
                .set_u16(output + 0x3040 + 2 * index, 10 + index as u16);
        }
        for lane in 0..3u32 {
            r.e.mem.set_u32(0x010c_4c00 + 4 * lane, 0x8000_0000);
        }
        let log = Rc::clone(&r.log);
        r.e.register_double(CHILD + 0x18, move |e, a| {
            log.borrow_mut().push((CHILD + 0x18, a.to_vec()));
            let end = e.mem.u32(a[4]);
            for index in 0..2u32 {
                let point = end + 0x30 * index;
                for (lane, v) in [1.0f32, 2.0, 3.0, 4.0].into_iter().enumerate() {
                    e.mem.set_f32(point + 4 * lane as u32, v + index as f32);
                }
                for (lane, v) in [0.5f32, 0.0, 1.0, 2.0].into_iter().enumerate() {
                    e.mem.set_f32(point + 0x10 + 4 * lane as u32, v);
                }
            }
            e.mem.set_u32(a[4], end + 0x60);
            e.mem.set_f32(a[4] + 0x3030, new_time);
            Ret::default()
        });
args![r.this, r.body_b, r.body_a, r.input, output].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_symmetric_agent_linear_cast_transform_agent_update_shape_collection_filter() {
        Diff::new(entry!(0x00d4_3600, agent_ops::hkptransformagent::hkp_symmetric_agent_linear_cast_transform_agent_update_shape_collection_filter(Ptr, Ptr, Ptr, u32, u32))).goes_by_address(&[0x00d4_2fc0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
        let child = logging_object(e, &log, CHILD);
        let this = logging_object(e, &log, THIS);
        e.mem.set_u32(this + 0xc, child);
        let child_shape = shape(e, CHILD_TYPE, 0, 0);
        let transform_shape = e.mem.alloc(0x80);
        e.mem.set_u32(transform_shape + 0x14, child_shape);
        let motion = e.mem.alloc(0xb0);
        let other_shape = shape(e, OTHER_TYPE, 0, 0);
        let body_a = body(e, transform_shape, motion);
        let body_b = body(e, other_shape, 0x5678);
        let (input, dispatcher) = input(e);
        log_double(e, &log, TRANSFORM_SET_MUL, 0);
        log_double(e, &log, QUATERNION_SET_MUL, 0);
        let r = Rig { e, log,
            this,
            child,
            transform_shape,
            child_shape,
            motion,
            body_a,
            body_b,
            input,
            dispatcher,
        };
args![r.this, r.body_b, r.body_a, 3u32, 4u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_symmetric_agent_transform_agent_linear_cast() {
        Diff::new(entry!(
            0x00d4_3620,
            agent_ops::hkptransformagent::hkp_symmetric_agent_transform_agent_linear_cast(
                Ptr, Ptr, Ptr, Ptr, u32, u32
            )
        ))
        .goes_by_address(&[0x00d4_2cf0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
            let child = logging_object(e, &log, CHILD);
            let this = logging_object(e, &log, THIS);
            e.mem.set_u32(this + 0xc, child);
            let child_shape = shape(e, CHILD_TYPE, 0, 0);
            let transform_shape = e.mem.alloc(0x80);
            e.mem.set_u32(transform_shape + 0x14, child_shape);
            let motion = e.mem.alloc(0xb0);
            let other_shape = shape(e, OTHER_TYPE, 0, 0);
            let body_a = body(e, transform_shape, motion);
            let body_b = body(e, other_shape, 0x5678);
            let (input, dispatcher) = input(e);
            log_double(e, &log, TRANSFORM_SET_MUL, 0);
            log_double(e, &log, QUATERNION_SET_MUL, 0);
            let mut r = Rig {
                e,
                log,
                this,
                child,
                transform_shape,
                child_shape,
                motion,
                body_a,
                body_b,
                input,
                dispatcher,
            };
            prepare_path(&mut r);
            let _seen = cast_double(r.e, &r.log, CHILD + 0x14, 3);
            args![r.this, r.body_b, r.body_a, r.input, 0xc1u32, 0xc2u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpbvagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{agent_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    pub(crate) const LARGE_FLOAT: u32 = 0x0104_da48;

    const CREATE_BV: u32 = 0x0920_0100;
    const CREATE_CHILD: u32 = 0x0920_0000;
    const FIRST: u32 = 0x0900_0000;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Fixture<'a> {
        e: &'a mut Engine,
        log: Log,
        stream: u32,
        records: u32,
        this: u32,
        first: u32,
        second: u32,
        child_shape: u32,
        bv_shape: u32,
        body_a: u32,
        body_b: u32,
        input: u32,
        output: u32,
    }
    const SECOND: u32 = 0x0910_0000;
    const STATIC_BV: u32 = 0x0920_0200;
    const STATIC_CHILD: u32 = 0x0920_0300;
    const THIS: u32 = 0x0930_0000;
    const TYPE_BV: u32 = 2;
    const TYPE_CHILD: u32 = 3;
    const TYPE_OTHER: u32 = 7;
    pub(crate) fn body(e: &mut Engine, shape: u32, motion: u32) -> u32 {
        let body = e.mem.alloc(0x10);
        e.mem.set_u32(body, shape);
        e.mem.set_u32(body + 8, motion);
        body
    }
    pub(crate) fn input(e: &mut Engine) -> (u32, u32) {
        let dispatcher = e.mem.alloc(0x1000);
        let input = e.mem.alloc(0x100);
        e.mem.set_u32(input, dispatcher);
        (input, dispatcher)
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
    pub(crate) fn monitor(e: &mut Engine, room: u32) -> (u32, u32) {
        e.set_global(PROFILE_SLOT, 3u32);
        let stream = e.mem.alloc(0x20);
        let records = e.mem.alloc(room);
        e.mem.set_u32(stream + 4, records);
        e.mem.set_u32(stream + 0xc, records);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        (stream, records)
    }
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }
    pub(crate) fn set_entry(e: &mut Engine, dispatcher: u32, index: u8, slot: u32, function: u32) {
        e.mem.set_u32(
            dispatcher + 0x9a0 + u32::from(index) * 0x14 + slot,
            function,
        );
    }
    pub(crate) fn set_matrix(
        e: &mut Engine,
        dispatcher: u32,
        offset: u32,
        types: (u32, u32),
        index: u8,
    ) {
        e.mem
            .set_u8(dispatcher + offset + (types.0 << 5) + types.1, index);
    }
    pub(crate) fn shape(e: &mut Engine, shape_type: u32, bv: u32, child: u32) -> u32 {
        let shape = e.mem.alloc(0x20);
        e.mem.set_u32(shape + 0xc, shape_type);
        e.mem.set_u32(shape + 0x10, bv);
        e.mem.set_u32(shape + 0x18, child);
        shape
    }
    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;
    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;
    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;
    fn probe(
        e: &mut Engine,
        log: &Log,
        address: u32,
        body_index: usize,
        flag: Option<(usize, u32)>,
    ) -> Bodies {
        let bodies: Bodies = Rc::new(RefCell::new(Vec::new()));
        let seen = Rc::clone(&bodies);
        let log = Rc::clone(log);
        e.register_double(address, move |e, a| {
            log.borrow_mut().push((address, a.to_vec()));
            let words = (0..4)
                .map(|word| e.mem.u32(a[body_index] + 4 * word))
                .collect::<Vec<u32>>();
            seen.borrow_mut().push(words);
            if let Some((index, offset)) = flag {
                e.mem.set_u8(a[index] + offset, 1);
            }
            Ret::default()
        });
        bodies
    }
    type Bodies = Rc<RefCell<Vec<Vec<u32>>>>;
    fn words(e: &Engine, at: u32, n: u32) -> Vec<u32> {
        (0..n).map(|word| e.mem.u32(at + 4 * word)).collect()
    }
    fn install_allocator(e: &mut Engine, block: u32) -> Rc<RefCell<Vec<u32>>> {
        let sizes = Rc::new(RefCell::new(Vec::new()));
        let seen = Rc::clone(&sizes);
        e.map(block, 0x100);
        e.put_vtable(0x0950_0000, &[0, 0x0950_0100]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x0950_0000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(0x00c8_5750, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(0x0950_0100, move |_, a| {
            seen.borrow_mut().push(a[1]);
            Ret {
                eax: block,
                ..Ret::default()
            }
        });
        sizes
    }
    const REGISTER_AGENT: u32 = 0x00cf_bbe0;
    fn capture(e: &mut Engine, log: &Log, address: u32, index: usize, n: u32) -> Bodies {
        let seen: Bodies = Rc::new(RefCell::new(Vec::new()));
        let copies = Rc::clone(&seen);
        let log = Rc::clone(log);
        e.register_double(address, move |e, a| {
            log.borrow_mut().push((address, a.to_vec()));
            copies.borrow_mut().push(words(e, a[index], n));
            Ret::default()
        });
        seen
    }
    fn collector_words(e: &Engine, collector: u32) -> Vec<u32> {
        let mut out = words(e, collector, 2);
        out.extend(words(e, collector + 0x10, 5));
        out
    }
    fn prepare_path(f: &mut Fixture) {
        for lane in 0..4u32 {
            f.e.mem
                .set_f32(f.input + 0x50 + 4 * lane, (lane + 1) as f32);
            f.e.mem.set_u32(0x010c_44d0 + 4 * lane, 0x8000_0000);
        }
        f.e.mem.set_u32(f.input + 0x6c, 0x6c6c);
    }
    #[test]
    fn hkp_bv_agent_cleanup() {
        Diff::new(entry!(
            0x00d4_5230,
            agent_ops::hkpbvagent::hkp_bv_agent_cleanup(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let (stream, records) = monitor(e, 0x100);
            e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
            let first = logging_object(e, &log, FIRST);
            let second = logging_object(e, &log, SECOND);
            let this = logging_object(e, &log, THIS);
            e.mem.set_u32(this + 8, 0x77);
            e.mem.set_u32(this + 0xc, first);
            let bv_shape = shape(e, TYPE_BV, 0, 0);
            let child_shape = shape(e, TYPE_CHILD, 0, 0);
            let shape_a = shape(e, 5, bv_shape, child_shape);
            let shape_b = shape(e, TYPE_OTHER, 0, 0);
            let body_a = body(e, shape_a, 0x1234);
            let body_b = body(e, shape_b, 0x5678);
            let (input, dispatcher) = input(e);
            log_double(e, &log, CREATE_CHILD, second);
            log_double(e, &log, CREATE_BV, first);
            set_matrix(e, dispatcher, 0x1a0, (TYPE_CHILD, TYPE_OTHER), 1);
            set_entry(e, dispatcher, 1, 0, CREATE_CHILD);
            set_matrix(e, dispatcher, 0x1a0, (TYPE_BV, TYPE_OTHER), 3);
            set_entry(e, dispatcher, 3, 0, CREATE_BV);
            for slot in [4, 8, 0xc] {
                log_double(e, &log, STATIC_BV + slot, 0);
                log_double(e, &log, STATIC_CHILD + slot, 0);
                set_entry(e, dispatcher, 3, slot, STATIC_BV + slot);
                set_entry(e, dispatcher, 1, slot, STATIC_CHILD + slot);
            }
            let output = e.mem.alloc(0x3100);
            e.mem.set_u32(output + 4, 0xabc0);
            let f = Fixture {
                e,
                log,
                stream,
                records,
                this,
                first,
                second,
                child_shape,
                bv_shape,
                body_a,
                body_b,
                input,
                output,
            };
            f.e.mem.set_u32(f.this + 0x10, f.second);
            args![f.this, 0x44u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_bv_agent_invalidate_tim() {
        Diff::new(entry!(
            0x00d4_5270,
            agent_ops::hkpbvagent::hkp_bv_agent_invalidate_tim(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let (stream, records) = monitor(e, 0x100);
            e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
            let first = logging_object(e, &log, FIRST);
            let second = logging_object(e, &log, SECOND);
            let this = logging_object(e, &log, THIS);
            e.mem.set_u32(this + 8, 0x77);
            e.mem.set_u32(this + 0xc, first);
            let bv_shape = shape(e, TYPE_BV, 0, 0);
            let child_shape = shape(e, TYPE_CHILD, 0, 0);
            let shape_a = shape(e, 5, bv_shape, child_shape);
            let shape_b = shape(e, TYPE_OTHER, 0, 0);
            let body_a = body(e, shape_a, 0x1234);
            let body_b = body(e, shape_b, 0x5678);
            let (input, dispatcher) = input(e);
            log_double(e, &log, CREATE_CHILD, second);
            log_double(e, &log, CREATE_BV, first);
            set_matrix(e, dispatcher, 0x1a0, (TYPE_CHILD, TYPE_OTHER), 1);
            set_entry(e, dispatcher, 1, 0, CREATE_CHILD);
            set_matrix(e, dispatcher, 0x1a0, (TYPE_BV, TYPE_OTHER), 3);
            set_entry(e, dispatcher, 3, 0, CREATE_BV);
            for slot in [4, 8, 0xc] {
                log_double(e, &log, STATIC_BV + slot, 0);
                log_double(e, &log, STATIC_CHILD + slot, 0);
                set_entry(e, dispatcher, 3, slot, STATIC_BV + slot);
                set_entry(e, dispatcher, 1, slot, STATIC_CHILD + slot);
            }
            let output = e.mem.alloc(0x3100);
            e.mem.set_u32(output + 4, 0xabc0);
            let f = Fixture {
                e,
                log,
                stream,
                records,
                this,
                first,
                second,
                child_shape,
                bv_shape,
                body_a,
                body_b,
                input,
                output,
            };
            args![f.this, 9u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_bv_agent_warp_time() {
        Diff::new(entry!(
            0x00d4_52a0,
            agent_ops::hkpbvagent::hkp_bv_agent_warp_time(Ptr, f32, f32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let (stream, records) = monitor(e, 0x100);
            e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
            let first = logging_object(e, &log, FIRST);
            let second = logging_object(e, &log, SECOND);
            let this = logging_object(e, &log, THIS);
            e.mem.set_u32(this + 8, 0x77);
            e.mem.set_u32(this + 0xc, first);
            let bv_shape = shape(e, TYPE_BV, 0, 0);
            let child_shape = shape(e, TYPE_CHILD, 0, 0);
            let shape_a = shape(e, 5, bv_shape, child_shape);
            let shape_b = shape(e, TYPE_OTHER, 0, 0);
            let body_a = body(e, shape_a, 0x1234);
            let body_b = body(e, shape_b, 0x5678);
            let (input, dispatcher) = input(e);
            log_double(e, &log, CREATE_CHILD, second);
            log_double(e, &log, CREATE_BV, first);
            set_matrix(e, dispatcher, 0x1a0, (TYPE_CHILD, TYPE_OTHER), 1);
            set_entry(e, dispatcher, 1, 0, CREATE_CHILD);
            set_matrix(e, dispatcher, 0x1a0, (TYPE_BV, TYPE_OTHER), 3);
            set_entry(e, dispatcher, 3, 0, CREATE_BV);
            for slot in [4, 8, 0xc] {
                log_double(e, &log, STATIC_BV + slot, 0);
                log_double(e, &log, STATIC_CHILD + slot, 0);
                set_entry(e, dispatcher, 3, slot, STATIC_BV + slot);
                set_entry(e, dispatcher, 1, slot, STATIC_CHILD + slot);
            }
            let output = e.mem.alloc(0x3100);
            e.mem.set_u32(output + 4, 0xabc0);
            let f = Fixture {
                e,
                log,
                stream,
                records,
                this,
                first,
                second,
                child_shape,
                bv_shape,
                body_a,
                body_b,
                input,
                output,
            };
            f.e.mem.set_u32(f.this + 0x10, f.second);
            args![f.this, f32::from_bits(0x7f80_0001), 2.5f32, 0x66u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_bv_agent_update_shape_collection_filter() {
        Diff::new(entry!(
            0x00d4_5350,
            agent_ops::hkpbvagent::hkp_bv_agent_update_shape_collection_filter(
                Ptr, Ptr, Ptr, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let (stream, records) = monitor(e, 0x100);
            e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
            let first = logging_object(e, &log, FIRST);
            let second = logging_object(e, &log, SECOND);
            let this = logging_object(e, &log, THIS);
            e.mem.set_u32(this + 8, 0x77);
            e.mem.set_u32(this + 0xc, first);
            let bv_shape = shape(e, TYPE_BV, 0, 0);
            let child_shape = shape(e, TYPE_CHILD, 0, 0);
            let shape_a = shape(e, 5, bv_shape, child_shape);
            let shape_b = shape(e, TYPE_OTHER, 0, 0);
            let body_a = body(e, shape_a, 0x1234);
            let body_b = body(e, shape_b, 0x5678);
            let (input, dispatcher) = input(e);
            log_double(e, &log, CREATE_CHILD, second);
            log_double(e, &log, CREATE_BV, first);
            set_matrix(e, dispatcher, 0x1a0, (TYPE_CHILD, TYPE_OTHER), 1);
            set_entry(e, dispatcher, 1, 0, CREATE_CHILD);
            set_matrix(e, dispatcher, 0x1a0, (TYPE_BV, TYPE_OTHER), 3);
            set_entry(e, dispatcher, 3, 0, CREATE_BV);
            for slot in [4, 8, 0xc] {
                log_double(e, &log, STATIC_BV + slot, 0);
                log_double(e, &log, STATIC_CHILD + slot, 0);
                set_entry(e, dispatcher, 3, slot, STATIC_BV + slot);
                set_entry(e, dispatcher, 1, slot, STATIC_CHILD + slot);
            }
            let output = e.mem.alloc(0x3100);
            e.mem.set_u32(output + 4, 0xabc0);
            let f = Fixture {
                e,
                log,
                stream,
                records,
                this,
                first,
                second,
                child_shape,
                bv_shape,
                body_a,
                body_b,
                input,
                output,
            };
            let _first_body = probe(f.e, &f.log, FIRST + 0x20, 1, None);
            let _second_body = probe(f.e, &f.log, SECOND + 0x20, 1, None);
            f.e.mem.set_u32(f.this + 0x10, f.second);
            args![f.this, f.body_a, f.body_b, 3u32, 4u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn constructor_makes_the_first_agent_for_the_bounding_volume() {
        Diff::new(entry!(0x00d4_53d0, agent_ops::hkpbvagent::constructor_makes_the_first_agent_for_the_bounding_volume(Ptr, Ptr, Ptr, Ptr, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let (stream, records) = monitor(e, 0x100);
        e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
        let first = logging_object(e, &log, FIRST);
        let second = logging_object(e, &log, SECOND);
        let this = logging_object(e, &log, THIS);
        e.mem.set_u32(this + 8, 0x77);
        e.mem.set_u32(this + 0xc, first);
        let bv_shape = shape(e, TYPE_BV, 0, 0);
        let child_shape = shape(e, TYPE_CHILD, 0, 0);
        let shape_a = shape(e, 5, bv_shape, child_shape);
        let shape_b = shape(e, TYPE_OTHER, 0, 0);
        let body_a = body(e, shape_a, 0x1234);
        let body_b = body(e, shape_b, 0x5678);
        let (input, dispatcher) = input(e);
        log_double(e, &log, CREATE_CHILD, second);
        log_double(e, &log, CREATE_BV, first);
        set_matrix(e, dispatcher, 0x1a0, (TYPE_CHILD, TYPE_OTHER), 1);
        set_entry(e, dispatcher, 1, 0, CREATE_CHILD);
        set_matrix(e, dispatcher, 0x1a0, (TYPE_BV, TYPE_OTHER), 3);
        set_entry(e, dispatcher, 3, 0, CREATE_BV);
        for slot in [4, 8, 0xc] {
            log_double(e, &log, STATIC_BV + slot, 0);
            log_double(e, &log, STATIC_CHILD + slot, 0);
            set_entry(e, dispatcher, 3, slot, STATIC_BV + slot);
            set_entry(e, dispatcher, 1, slot, STATIC_CHILD + slot);
        }
        let output = e.mem.alloc(0x3100);
        e.mem.set_u32(output + 4, 0xabc0);
        let f = Fixture { e, log,
            stream,
            records,
            this,
            first,
            second,
            child_shape,
            bv_shape,
            body_a,
            body_b,
            input,
            output,
        };
        let _bodies = probe(f.e, &f.log, CREATE_BV, 0, None);
        let agent = f.e.mem.alloc(0x14);
        f.e.mem.set_u32(agent + 0x10, 0x99);
args![agent, f.body_a, f.body_b, f.input, 0x77u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn allocates_the_agent_and_runs_the_constructor() {
        Diff::new(entry!(0x00d4_5480, agent_ops::hkpbvagent::allocates_the_agent_and_runs_the_constructor(Ptr, Ptr, Ptr, u32) -> u32)).goes_by_address(&[0x00c8_5750,0x00d4_53d0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let (stream, records) = monitor(e, 0x100);
        e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
        let first = logging_object(e, &log, FIRST);
        let second = logging_object(e, &log, SECOND);
        let this = logging_object(e, &log, THIS);
        e.mem.set_u32(this + 8, 0x77);
        e.mem.set_u32(this + 0xc, first);
        let bv_shape = shape(e, TYPE_BV, 0, 0);
        let child_shape = shape(e, TYPE_CHILD, 0, 0);
        let shape_a = shape(e, 5, bv_shape, child_shape);
        let shape_b = shape(e, TYPE_OTHER, 0, 0);
        let body_a = body(e, shape_a, 0x1234);
        let body_b = body(e, shape_b, 0x5678);
        let (input, dispatcher) = input(e);
        log_double(e, &log, CREATE_CHILD, second);
        log_double(e, &log, CREATE_BV, first);
        set_matrix(e, dispatcher, 0x1a0, (TYPE_CHILD, TYPE_OTHER), 1);
        set_entry(e, dispatcher, 1, 0, CREATE_CHILD);
        set_matrix(e, dispatcher, 0x1a0, (TYPE_BV, TYPE_OTHER), 3);
        set_entry(e, dispatcher, 3, 0, CREATE_BV);
        for slot in [4, 8, 0xc] {
            log_double(e, &log, STATIC_BV + slot, 0);
            log_double(e, &log, STATIC_CHILD + slot, 0);
            set_entry(e, dispatcher, 3, slot, STATIC_BV + slot);
            set_entry(e, dispatcher, 1, slot, STATIC_CHILD + slot);
        }
        let output = e.mem.alloc(0x3100);
        e.mem.set_u32(output + 4, 0xabc0);
        let f = Fixture { e, log,
            stream,
            records,
            this,
            first,
            second,
            child_shape,
            bv_shape,
            body_a,
            body_b,
            input,
            output,
        };
        let _sizes = install_allocator(f.e, 0x0800_0000);
args![f.body_a, f.body_b, f.input, 0x77u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_bv_agent_process_collision() {
        Diff::new(entry!(
            0x00d4_54c0,
            agent_ops::hkpbvagent::hkp_bv_agent_process_collision(Ptr, Ptr, Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let (stream, records) = monitor(e, 0x100);
            e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
            let first = logging_object(e, &log, FIRST);
            let second = logging_object(e, &log, SECOND);
            let this = logging_object(e, &log, THIS);
            e.mem.set_u32(this + 8, 0x77);
            e.mem.set_u32(this + 0xc, first);
            let bv_shape = shape(e, TYPE_BV, 0, 0);
            let child_shape = shape(e, TYPE_CHILD, 0, 0);
            let shape_a = shape(e, 5, bv_shape, child_shape);
            let shape_b = shape(e, TYPE_OTHER, 0, 0);
            let body_a = body(e, shape_a, 0x1234);
            let body_b = body(e, shape_b, 0x5678);
            let (input, dispatcher) = input(e);
            log_double(e, &log, CREATE_CHILD, second);
            log_double(e, &log, CREATE_BV, first);
            set_matrix(e, dispatcher, 0x1a0, (TYPE_CHILD, TYPE_OTHER), 1);
            set_entry(e, dispatcher, 1, 0, CREATE_CHILD);
            set_matrix(e, dispatcher, 0x1a0, (TYPE_BV, TYPE_OTHER), 3);
            set_entry(e, dispatcher, 3, 0, CREATE_BV);
            for slot in [4, 8, 0xc] {
                log_double(e, &log, STATIC_BV + slot, 0);
                log_double(e, &log, STATIC_CHILD + slot, 0);
                set_entry(e, dispatcher, 3, slot, STATIC_BV + slot);
                set_entry(e, dispatcher, 1, slot, STATIC_CHILD + slot);
            }
            let output = e.mem.alloc(0x3100);
            e.mem.set_u32(output + 4, 0xabc0);
            let f = Fixture {
                e,
                log,
                stream,
                records,
                this,
                first,
                second,
                child_shape,
                bv_shape,
                body_a,
                body_b,
                input,
                output,
            };
            let _check = probe(f.e, &f.log, FIRST + 0xc, 1, Some((4, 4)));
            let _bodies = probe(f.e, &f.log, SECOND + 0x18, 1, None);
            args![f.this, f.body_a, f.body_b, f.input, f.output].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_bv_agent_linear_cast() {
        Diff::new(entry!(
            0x00d4_5660,
            agent_ops::hkpbvagent::hkp_bv_agent_linear_cast(Ptr, Ptr, Ptr, Ptr, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let (stream, records) = monitor(e, 0x100);
            e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
            let first = logging_object(e, &log, FIRST);
            let second = logging_object(e, &log, SECOND);
            let this = logging_object(e, &log, THIS);
            e.mem.set_u32(this + 8, 0x77);
            e.mem.set_u32(this + 0xc, first);
            let bv_shape = shape(e, TYPE_BV, 0, 0);
            let child_shape = shape(e, TYPE_CHILD, 0, 0);
            let shape_a = shape(e, 5, bv_shape, child_shape);
            let shape_b = shape(e, TYPE_OTHER, 0, 0);
            let body_a = body(e, shape_a, 0x1234);
            let body_b = body(e, shape_b, 0x5678);
            let (input, dispatcher) = input(e);
            log_double(e, &log, CREATE_CHILD, second);
            log_double(e, &log, CREATE_BV, first);
            set_matrix(e, dispatcher, 0x1a0, (TYPE_CHILD, TYPE_OTHER), 1);
            set_entry(e, dispatcher, 1, 0, CREATE_CHILD);
            set_matrix(e, dispatcher, 0x1a0, (TYPE_BV, TYPE_OTHER), 3);
            set_entry(e, dispatcher, 3, 0, CREATE_BV);
            for slot in [4, 8, 0xc] {
                log_double(e, &log, STATIC_BV + slot, 0);
                log_double(e, &log, STATIC_CHILD + slot, 0);
                set_entry(e, dispatcher, 3, slot, STATIC_BV + slot);
                set_entry(e, dispatcher, 1, slot, STATIC_CHILD + slot);
            }
            let output = e.mem.alloc(0x3100);
            e.mem.set_u32(output + 4, 0xabc0);
            let f = Fixture {
                e,
                log,
                stream,
                records,
                this,
                first,
                second,
                child_shape,
                bv_shape,
                body_a,
                body_b,
                input,
                output,
            };
            let seen: Bodies = Rc::new(RefCell::new(Vec::new()));
            let copies = Rc::clone(&seen);
            let log = Rc::clone(&f.log);
            f.e.register_double(FIRST + 0x14, move |e, a| {
                log.borrow_mut().push((FIRST + 0x14, a.to_vec()));
                copies.borrow_mut().push(words(e, a[4], 12));
                let hit = true;
                if hit {
                    e.mem.set_u8(a[4] + 8, 1);
                }
                Ret::default()
            });
            args![f.this, f.body_a, f.body_b, f.input, 0xc1u32, 0xc2u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn static_linear_cast_goes_through_the_static_table() {
        Diff::new(entry!(
            0x00d4_5800,
            agent_ops::hkpbvagent::static_linear_cast_goes_through_the_static_table(
                Ptr, Ptr, Ptr, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let (stream, records) = monitor(e, 0x100);
            e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
            let first = logging_object(e, &log, FIRST);
            let second = logging_object(e, &log, SECOND);
            let this = logging_object(e, &log, THIS);
            e.mem.set_u32(this + 8, 0x77);
            e.mem.set_u32(this + 0xc, first);
            let bv_shape = shape(e, TYPE_BV, 0, 0);
            let child_shape = shape(e, TYPE_CHILD, 0, 0);
            let shape_a = shape(e, 5, bv_shape, child_shape);
            let shape_b = shape(e, TYPE_OTHER, 0, 0);
            let body_a = body(e, shape_a, 0x1234);
            let body_b = body(e, shape_b, 0x5678);
            let (input, dispatcher) = input(e);
            log_double(e, &log, CREATE_CHILD, second);
            log_double(e, &log, CREATE_BV, first);
            set_matrix(e, dispatcher, 0x1a0, (TYPE_CHILD, TYPE_OTHER), 1);
            set_entry(e, dispatcher, 1, 0, CREATE_CHILD);
            set_matrix(e, dispatcher, 0x1a0, (TYPE_BV, TYPE_OTHER), 3);
            set_entry(e, dispatcher, 3, 0, CREATE_BV);
            for slot in [4, 8, 0xc] {
                log_double(e, &log, STATIC_BV + slot, 0);
                log_double(e, &log, STATIC_CHILD + slot, 0);
                set_entry(e, dispatcher, 3, slot, STATIC_BV + slot);
                set_entry(e, dispatcher, 1, slot, STATIC_CHILD + slot);
            }
            let output = e.mem.alloc(0x3100);
            e.mem.set_u32(output + 4, 0xabc0);
            let f = Fixture {
                e,
                log,
                stream,
                records,
                this,
                first,
                second,
                child_shape,
                bv_shape,
                body_a,
                body_b,
                input,
                output,
            };
            let _bv = probe(f.e, &f.log, STATIC_BV + 0xc, 0, Some((3, 8)));
            let _child = probe(f.e, &f.log, STATIC_CHILD + 0xc, 0, None);
            args![f.body_a, f.body_b, f.input, 0xc1u32, 0xc2u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn exchanges_the_bodies_and_stores_the_flipped_vtable() {
        Diff::new(entry!(0x00d4_5f30, agent_ops::hkpbvagent::exchanges_the_bodies_and_stores_the_flipped_vtable(Ptr, Ptr, Ptr, u32) -> u32)).goes_by_address(&[0x00c8_5750,0x00d4_53d0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let (stream, records) = monitor(e, 0x100);
        e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
        let first = logging_object(e, &log, FIRST);
        let second = logging_object(e, &log, SECOND);
        let this = logging_object(e, &log, THIS);
        e.mem.set_u32(this + 8, 0x77);
        e.mem.set_u32(this + 0xc, first);
        let bv_shape = shape(e, TYPE_BV, 0, 0);
        let child_shape = shape(e, TYPE_CHILD, 0, 0);
        let shape_a = shape(e, 5, bv_shape, child_shape);
        let shape_b = shape(e, TYPE_OTHER, 0, 0);
        let body_a = body(e, shape_a, 0x1234);
        let body_b = body(e, shape_b, 0x5678);
        let (input, dispatcher) = input(e);
        log_double(e, &log, CREATE_CHILD, second);
        log_double(e, &log, CREATE_BV, first);
        set_matrix(e, dispatcher, 0x1a0, (TYPE_CHILD, TYPE_OTHER), 1);
        set_entry(e, dispatcher, 1, 0, CREATE_CHILD);
        set_matrix(e, dispatcher, 0x1a0, (TYPE_BV, TYPE_OTHER), 3);
        set_entry(e, dispatcher, 3, 0, CREATE_BV);
        for slot in [4, 8, 0xc] {
            log_double(e, &log, STATIC_BV + slot, 0);
            log_double(e, &log, STATIC_CHILD + slot, 0);
            set_entry(e, dispatcher, 3, slot, STATIC_BV + slot);
            set_entry(e, dispatcher, 1, slot, STATIC_CHILD + slot);
        }
        let output = e.mem.alloc(0x3100);
        e.mem.set_u32(output + 4, 0xabc0);
        let f = Fixture { e, log,
            stream,
            records,
            this,
            first,
            second,
            child_shape,
            bv_shape,
            body_a,
            body_b,
            input,
            output,
        };
        let _sizes = install_allocator(f.e, 0x0800_0000);
args![f.body_b, f.body_a, f.input, 0x77u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn registration_hands_the_dispatcher_both_entries() {
        Diff::new(entry!(
            0x00d4_5f80,
            agent_ops::hkpbvagent::registration_hands_the_dispatcher_both_entries(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let seen: Bodies = Rc::new(RefCell::new(Vec::new()));
            let copies = Rc::clone(&seen);
            e.register_double(REGISTER_AGENT, move |e, a| {
                let mut entry = words(e, a[1], 4);
                entry.push(u32::from(e.mem.u8(a[1] + 0x10)));
                entry.push(u32::from(e.mem.u8(a[1] + 0x11)));
                entry.extend_from_slice(a);
                copies.borrow_mut().push(entry);
                Ret::default()
            });
            args![0x0777_0000u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn symmetric_get_penetrations_swaps_the_bodies_and_flips_the_collector() {
        Diff::new(entry!(0x00d4_6010, agent_ops::hkpbvagent::symmetric_get_penetrations_swaps_the_bodies_and_flips_the_collector(Ptr, Ptr, Ptr, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let (stream, records) = monitor(e, 0x100);
        e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
        let first = logging_object(e, &log, FIRST);
        let second = logging_object(e, &log, SECOND);
        let this = logging_object(e, &log, THIS);
        e.mem.set_u32(this + 8, 0x77);
        e.mem.set_u32(this + 0xc, first);
        let bv_shape = shape(e, TYPE_BV, 0, 0);
        let child_shape = shape(e, TYPE_CHILD, 0, 0);
        let shape_a = shape(e, 5, bv_shape, child_shape);
        let shape_b = shape(e, TYPE_OTHER, 0, 0);
        let body_a = body(e, shape_a, 0x1234);
        let body_b = body(e, shape_b, 0x5678);
        let (input, dispatcher) = input(e);
        log_double(e, &log, CREATE_CHILD, second);
        log_double(e, &log, CREATE_BV, first);
        set_matrix(e, dispatcher, 0x1a0, (TYPE_CHILD, TYPE_OTHER), 1);
        set_entry(e, dispatcher, 1, 0, CREATE_CHILD);
        set_matrix(e, dispatcher, 0x1a0, (TYPE_BV, TYPE_OTHER), 3);
        set_entry(e, dispatcher, 3, 0, CREATE_BV);
        for slot in [4, 8, 0xc] {
            log_double(e, &log, STATIC_BV + slot, 0);
            log_double(e, &log, STATIC_CHILD + slot, 0);
            set_entry(e, dispatcher, 3, slot, STATIC_BV + slot);
            set_entry(e, dispatcher, 1, slot, STATIC_CHILD + slot);
        }
        let output = e.mem.alloc(0x3100);
        e.mem.set_u32(output + 4, 0xabc0);
        let f = Fixture { e, log,
            stream,
            records,
            this,
            first,
            second,
            child_shape,
            bv_shape,
            body_a,
            body_b,
            input,
            output,
        };
        probe(f.e, &f.log, STATIC_BV + 4, 0, Some((3, 4)));
        let _flip = capture(f.e, &f.log, STATIC_CHILD + 4, 3, 3);
args![f.body_b, f.body_a, f.input, 0x5151u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn symmetric_get_closest_points_swaps_the_bodies_and_flips_the_collector() {
        Diff::new(entry!(0x00d4_6050, agent_ops::hkpbvagent::symmetric_get_closest_points_swaps_the_bodies_and_flips_the_collector(Ptr, Ptr, Ptr, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let (stream, records) = monitor(e, 0x100);
        e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
        let first = logging_object(e, &log, FIRST);
        let second = logging_object(e, &log, SECOND);
        let this = logging_object(e, &log, THIS);
        e.mem.set_u32(this + 8, 0x77);
        e.mem.set_u32(this + 0xc, first);
        let bv_shape = shape(e, TYPE_BV, 0, 0);
        let child_shape = shape(e, TYPE_CHILD, 0, 0);
        let shape_a = shape(e, 5, bv_shape, child_shape);
        let shape_b = shape(e, TYPE_OTHER, 0, 0);
        let body_a = body(e, shape_a, 0x1234);
        let body_b = body(e, shape_b, 0x5678);
        let (input, dispatcher) = input(e);
        log_double(e, &log, CREATE_CHILD, second);
        log_double(e, &log, CREATE_BV, first);
        set_matrix(e, dispatcher, 0x1a0, (TYPE_CHILD, TYPE_OTHER), 1);
        set_entry(e, dispatcher, 1, 0, CREATE_CHILD);
        set_matrix(e, dispatcher, 0x1a0, (TYPE_BV, TYPE_OTHER), 3);
        set_entry(e, dispatcher, 3, 0, CREATE_BV);
        for slot in [4, 8, 0xc] {
            log_double(e, &log, STATIC_BV + slot, 0);
            log_double(e, &log, STATIC_CHILD + slot, 0);
            set_entry(e, dispatcher, 3, slot, STATIC_BV + slot);
            set_entry(e, dispatcher, 1, slot, STATIC_CHILD + slot);
        }
        let output = e.mem.alloc(0x3100);
        e.mem.set_u32(output + 4, 0xabc0);
        let f = Fixture { e, log,
            stream,
            records,
            this,
            first,
            second,
            child_shape,
            bv_shape,
            body_a,
            body_b,
            input,
            output,
        };
        f.e.mem.set_u32(LARGE_FLOAT, 0x7f80_0001);
        probe(f.e, &f.log, STATIC_BV + 4, 0, Some((3, 4)));
        let _flip = capture(f.e, &f.log, STATIC_CHILD + 8, 3, 3);
args![f.body_b, f.body_a, f.input, 0x5151u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn symmetric_static_linear_cast_negates_the_path_and_wraps_both_collectors() {
        Diff::new(entry!(0x00d4_6090, agent_ops::hkpbvagent::symmetric_static_linear_cast_negates_the_path_and_wraps_both_collectors(Ptr, Ptr, Ptr, u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let start = [0xc2u32, 0][0];


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let (stream, records) = monitor(e, 0x100);
        e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
        let first = logging_object(e, &log, FIRST);
        let second = logging_object(e, &log, SECOND);
        let this = logging_object(e, &log, THIS);
        e.mem.set_u32(this + 8, 0x77);
        e.mem.set_u32(this + 0xc, first);
        let bv_shape = shape(e, TYPE_BV, 0, 0);
        let child_shape = shape(e, TYPE_CHILD, 0, 0);
        let shape_a = shape(e, 5, bv_shape, child_shape);
        let shape_b = shape(e, TYPE_OTHER, 0, 0);
        let body_a = body(e, shape_a, 0x1234);
        let body_b = body(e, shape_b, 0x5678);
        let (input, dispatcher) = input(e);
        log_double(e, &log, CREATE_CHILD, second);
        log_double(e, &log, CREATE_BV, first);
        set_matrix(e, dispatcher, 0x1a0, (TYPE_CHILD, TYPE_OTHER), 1);
        set_entry(e, dispatcher, 1, 0, CREATE_CHILD);
        set_matrix(e, dispatcher, 0x1a0, (TYPE_BV, TYPE_OTHER), 3);
        set_entry(e, dispatcher, 3, 0, CREATE_BV);
        for slot in [4, 8, 0xc] {
            log_double(e, &log, STATIC_BV + slot, 0);
            log_double(e, &log, STATIC_CHILD + slot, 0);
            set_entry(e, dispatcher, 3, slot, STATIC_BV + slot);
            set_entry(e, dispatcher, 1, slot, STATIC_CHILD + slot);
        }
        let output = e.mem.alloc(0x3100);
        e.mem.set_u32(output + 4, 0xabc0);
        let mut f = Fixture { e, log,
            stream,
            records,
            this,
            first,
            second,
            child_shape,
            bv_shape,
            body_a,
            body_b,
            input,
            output,
        };
            prepare_path(&mut f);
            probe(f.e, &f.log, STATIC_BV + 0xc, 0, Some((3, 8)));
            let seen = Rc::new(RefCell::new(Vec::new()));
            let copies = Rc::clone(&seen);
            let log = Rc::clone(&f.log);
            f.e.register_double(STATIC_CHILD + 0xc, move |e, a| {
                log.borrow_mut().push((STATIC_CHILD + 0xc, a.to_vec()));
                let second = if a[4] == 0 {
                    Vec::new()
                } else {
                    collector_words(e, a[4])
                };
                copies.borrow_mut().push((
                    words(e, a[2] + 0x50, 4),
                    words(e, a[2] + 0x6c, 1),
                    collector_words(e, a[3]),
                    second,
                ));
                Ret::default()
            });
args![f.body_b, f.body_a, f.input, 0xc1u32, start].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_symmetric_agent_linear_cast_bv_agent_update_shape_collection_filter() {
        Diff::new(entry!(0x00d4_6180, agent_ops::hkpbvagent::hkp_symmetric_agent_linear_cast_bv_agent_update_shape_collection_filter(Ptr, Ptr, Ptr, u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let (stream, records) = monitor(e, 0x100);
        e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
        let first = logging_object(e, &log, FIRST);
        let second = logging_object(e, &log, SECOND);
        let this = logging_object(e, &log, THIS);
        e.mem.set_u32(this + 8, 0x77);
        e.mem.set_u32(this + 0xc, first);
        let bv_shape = shape(e, TYPE_BV, 0, 0);
        let child_shape = shape(e, TYPE_CHILD, 0, 0);
        let shape_a = shape(e, 5, bv_shape, child_shape);
        let shape_b = shape(e, TYPE_OTHER, 0, 0);
        let body_a = body(e, shape_a, 0x1234);
        let body_b = body(e, shape_b, 0x5678);
        let (input, dispatcher) = input(e);
        log_double(e, &log, CREATE_CHILD, second);
        log_double(e, &log, CREATE_BV, first);
        set_matrix(e, dispatcher, 0x1a0, (TYPE_CHILD, TYPE_OTHER), 1);
        set_entry(e, dispatcher, 1, 0, CREATE_CHILD);
        set_matrix(e, dispatcher, 0x1a0, (TYPE_BV, TYPE_OTHER), 3);
        set_entry(e, dispatcher, 3, 0, CREATE_BV);
        for slot in [4, 8, 0xc] {
            log_double(e, &log, STATIC_BV + slot, 0);
            log_double(e, &log, STATIC_CHILD + slot, 0);
            set_entry(e, dispatcher, 3, slot, STATIC_BV + slot);
            set_entry(e, dispatcher, 1, slot, STATIC_CHILD + slot);
        }
        let output = e.mem.alloc(0x3100);
        e.mem.set_u32(output + 4, 0xabc0);
        let f = Fixture { e, log,
            stream,
            records,
            this,
            first,
            second,
            child_shape,
            bv_shape,
            body_a,
            body_b,
            input,
            output,
        };
args![f.this, f.body_b, f.body_a, 3u32, 4u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_symmetric_agent_linear_cast_bv_agent_process_collision() {
        Diff::new(entry!(
            0x00d4_6220,
            agent_ops::hkpbvagent::hkp_symmetric_agent_linear_cast_bv_agent_process_collision(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let (stream, records) = monitor(e, 0x100);
            e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
            let first = logging_object(e, &log, FIRST);
            let second = logging_object(e, &log, SECOND);
            let this = logging_object(e, &log, THIS);
            e.mem.set_u32(this + 8, 0x77);
            e.mem.set_u32(this + 0xc, first);
            let bv_shape = shape(e, TYPE_BV, 0, 0);
            let child_shape = shape(e, TYPE_CHILD, 0, 0);
            let shape_a = shape(e, 5, bv_shape, child_shape);
            let shape_b = shape(e, TYPE_OTHER, 0, 0);
            let body_a = body(e, shape_a, 0x1234);
            let body_b = body(e, shape_b, 0x5678);
            let (input, dispatcher) = input(e);
            log_double(e, &log, CREATE_CHILD, second);
            log_double(e, &log, CREATE_BV, first);
            set_matrix(e, dispatcher, 0x1a0, (TYPE_CHILD, TYPE_OTHER), 1);
            set_entry(e, dispatcher, 1, 0, CREATE_CHILD);
            set_matrix(e, dispatcher, 0x1a0, (TYPE_BV, TYPE_OTHER), 3);
            set_entry(e, dispatcher, 3, 0, CREATE_BV);
            for slot in [4, 8, 0xc] {
                log_double(e, &log, STATIC_BV + slot, 0);
                log_double(e, &log, STATIC_CHILD + slot, 0);
                set_entry(e, dispatcher, 3, slot, STATIC_BV + slot);
                set_entry(e, dispatcher, 1, slot, STATIC_CHILD + slot);
            }
            let output = e.mem.alloc(0x3100);
            e.mem.set_u32(output + 4, 0xabc0);
            let f = Fixture {
                e,
                log,
                stream,
                records,
                this,
                first,
                second,
                child_shape,
                bv_shape,
                body_a,
                body_b,
                input,
                output,
            };
            let contacts = f.e.mem.alloc(0x100);
            f.e.mem.set_u32(f.output, contacts);
            let (old_time, new_time, toi_bytes) = (0.5f32, 0.25f32, [1u8, 2, 0x12]);
            f.e.mem.set_f32(f.output + 0x3030, old_time);
            for lane in 0..4u32 {
                f.e.mem
                    .set_f32(f.output + 0x3020 + 4 * lane, (lane + 1) as f32);
            }
            for (index, byte) in toi_bytes.into_iter().enumerate() {
                f.e.mem.set_u8(f.output + 0x3048 + index as u32, byte);
            }
            for index in 0..4u32 {
                f.e.mem
                    .set_u16(f.output + 0x3040 + 2 * index, 10 + index as u16);
            }
            for lane in 0..3u32 {
                f.e.mem.set_u32(0x010c_4c00 + 4 * lane, 0x8000_0000);
            }
            f.e.mem.set_u32(f.this + 0x10, f.second);
            probe(f.e, &f.log, FIRST + 0xc, 1, Some((4, 4)));
            let log = Rc::clone(&f.log);
            f.e.register_double(SECOND + 0x18, move |e, a| {
                log.borrow_mut().push((SECOND + 0x18, a.to_vec()));
                let output = a[4];
                let end = e.mem.u32(output);
                for index in 0..2u32 {
                    let point = end + 0x30 * index;
                    for (lane, v) in [1.0f32, 2.0, 3.0, 4.0].into_iter().enumerate() {
                        e.mem.set_f32(point + 4 * lane as u32, v + index as f32);
                    }
                    for (lane, v) in [0.5f32, 0.0, 1.0, 2.0].into_iter().enumerate() {
                        e.mem.set_f32(point + 0x10 + 4 * lane as u32, v);
                    }
                }
                e.mem.set_u32(output, end + 0x60);
                e.mem.set_f32(output + 0x3030, new_time);
                Ret::default()
            });
            args![f.this, f.body_b, f.body_a, f.input, f.output].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_symmetric_agent_bv_agent_linear_cast() {
        Diff::new(entry!(
            0x00d4_6340,
            agent_ops::hkpbvagent::hkp_symmetric_agent_bv_agent_linear_cast(
                Ptr, Ptr, Ptr, Ptr, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let (stream, records) = monitor(e, 0x100);
            e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
            let first = logging_object(e, &log, FIRST);
            let second = logging_object(e, &log, SECOND);
            let this = logging_object(e, &log, THIS);
            e.mem.set_u32(this + 8, 0x77);
            e.mem.set_u32(this + 0xc, first);
            let bv_shape = shape(e, TYPE_BV, 0, 0);
            let child_shape = shape(e, TYPE_CHILD, 0, 0);
            let shape_a = shape(e, 5, bv_shape, child_shape);
            let shape_b = shape(e, TYPE_OTHER, 0, 0);
            let body_a = body(e, shape_a, 0x1234);
            let body_b = body(e, shape_b, 0x5678);
            let (input, dispatcher) = input(e);
            log_double(e, &log, CREATE_CHILD, second);
            log_double(e, &log, CREATE_BV, first);
            set_matrix(e, dispatcher, 0x1a0, (TYPE_CHILD, TYPE_OTHER), 1);
            set_entry(e, dispatcher, 1, 0, CREATE_CHILD);
            set_matrix(e, dispatcher, 0x1a0, (TYPE_BV, TYPE_OTHER), 3);
            set_entry(e, dispatcher, 3, 0, CREATE_BV);
            for slot in [4, 8, 0xc] {
                log_double(e, &log, STATIC_BV + slot, 0);
                log_double(e, &log, STATIC_CHILD + slot, 0);
                set_entry(e, dispatcher, 3, slot, STATIC_BV + slot);
                set_entry(e, dispatcher, 1, slot, STATIC_CHILD + slot);
            }
            let output = e.mem.alloc(0x3100);
            e.mem.set_u32(output + 4, 0xabc0);
            let mut f = Fixture {
                e,
                log,
                stream,
                records,
                this,
                first,
                second,
                child_shape,
                bv_shape,
                body_a,
                body_b,
                input,
                output,
            };
            prepare_path(&mut f);
            let _seen = capture(f.e, &f.log, FIRST + 0x14, 3, 0x1c);
            args![f.this, f.body_b, f.body_a, f.input, 0xc1u32, 0xc2u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpspringaction {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::agent_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ENTITY_ACTIVATE: u32 = 0x00c9_c1d0;
    const MINIMUM_LENGTH: u32 = 0x0101_7d00;
    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;
    const APPLY_FORCE: u32 = 0x0900_0058;
    type Applied = crate::Observations<(Vec<u32>, Vec4, Vec4)>;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Spring<'a> {
        e: &'a mut Engine,
        log: Log,
        this: u32,
        entity_a: u32,
        entity_b: u32,
        step: u32,
        applied: Applied,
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
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }
    fn world(s: &mut Spring, address: u32, points: [Vec4; 2]) {
        let log = Rc::clone(&s.log);
        let (transform_a, transform_b) = (s.entity_a + 0xf0, s.entity_b + 0xf0);
        s.e.register_double(address, move |e, a| {
            log.borrow_mut().push((address, a.to_vec()));
            let point = if a[1] == transform_a {
                points[0]
            } else {
                assert_eq!(a[1], transform_b);
                points[1]
            };
            store_vec(e, a[0], point);
            Ret::default()
        });
    }
    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;
    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    pub(crate) type Vec4 = [f32; 4];
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    const BINARY_ACTION_CONSTRUCT: u32 = 0x00cf_4d80;
    const DEFAULT_DAMPING: u32 = 0x0101_e2bc;
    const DEFAULT_STRENGTH: u32 = 0x0101_3974;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const SIGNALLING_NAN: u32 = 0x7fa0_0001;
    fn arrays(s: &mut Spring, entities: u32, phantoms: u32) -> (u32, u32) {
        let data = s.e.mem.alloc(8);
        s.e.mem.set_u32(data, s.entity_a);
        s.e.mem.set_u32(data + 4, s.entity_b);
        let first = s.e.mem.alloc(8);
        s.e.mem.set_u32(first, data);
        s.e.mem.set_u32(first + 4, entities);
        let second = s.e.mem.alloc(8);
        s.e.mem.set_u32(second + 4, phantoms);
        (first, second)
    }
    fn router(e: &mut Engine, log: &Log, block: u32) {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let memory = e.mem.alloc(0x20);
        e.mem.set_u32(memory + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: memory,
            ..Ret::default()
        });
        log_double(e, log, ALLOCATE, block);
    }
    const ALLOCATE: u32 = 0x0900_0004;
    const POINT_VELOCITY: u32 = 0x00ca_0c40;
    fn velocities(s: &mut Spring, velocities: [Vec4; 2]) {
        let log = Rc::clone(&s.log);
        let entity_a = s.entity_a;
        s.e.register_double(POINT_VELOCITY, move |e, a| {
            log.borrow_mut().push((POINT_VELOCITY, a.to_vec()));
            let velocity = if a[0] == entity_a {
                velocities[0]
            } else {
                velocities[1]
            };
            store_vec(e, a[2], velocity);
            Ret::default()
        });
    }
    #[test]
    fn hkp_spring_action_set_positions_in_body_space() {
        Diff::new(entry!(
            0x00d4_d410,
            agent_ops::hkpspringaction::hkp_spring_action_set_positions_in_body_space(
                Ptr, Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00c7_f640])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let vtable = e.mem.alloc(0x80);
            e.mem.set_u32(vtable + 0x58, APPLY_FORCE);
            let entity = |e: &mut Engine| {
                let entity = e.mem.alloc(0x200);
                e.mem.set_u32(entity + 0xe0, vtable);
                entity
            };
            let entity_a = entity(e);
            let entity_b = entity(e);
            let this = e.mem.alloc(0x80);
            e.mem.set_u32(this + 0x18, entity_a);
            e.mem.set_u32(this + 0x1c, entity_b);
            let step = e.mem.alloc(0x10);
            e.mem.set_f32(step + 8, 0.5);
            e.mem.set_f32(MINIMUM_LENGTH, 0.001);
            log_double(e, &log, ENTITY_ACTIVATE, 0);
            let applied: Applied = Rc::new(RefCell::new(Vec::new()));
            let copy = Rc::clone(&applied);
            e.register_double(APPLY_FORCE, move |e, a| {
                copy.borrow_mut()
                    .push((a.to_vec(), load_vec(e, a[2]), load_vec(e, a[3])));
                Ret::default()
            });
            let mut s = Spring {
                e,
                log,
                this,
                entity_a,
                entity_b,
                step,
                applied,
            };
            let pivot_a = s.e.mem.alloc(0x10);
            let pivot_b = s.e.mem.alloc(0x10);
            store_vec(s.e, pivot_a, [0.5, 0.25, 7.0, 1.0]);
            store_vec(s.e, pivot_b, [8.0, 9.0, 10.0, 2.0]);
            world(
                &mut s,
                SET_TRANSFORMED_POS,
                [[1.0, 2.0, 3.0, 1.0], [4.0, 6.0, 3.0, 1.0]],
            );
            args![s.this, pivot_a, pivot_b].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_spring_action_clone() {
        Diff::new(entry!(0x00d4_d4a0, agent_ops::hkpspringaction::hkp_spring_action_clone(Ptr, u32, u32) -> Ptr)).goes_by_address(&[0x00c8_5750,0x00d4_d340]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let vtable = e.mem.alloc(0x80);
        e.mem.set_u32(vtable + 0x58, APPLY_FORCE);
        let entity = |e: &mut Engine| {
            let entity = e.mem.alloc(0x200);
            e.mem.set_u32(entity + 0xe0, vtable);
            entity
        };
        let entity_a = entity(e);
        let entity_b = entity(e);
        let this = e.mem.alloc(0x80);
        e.mem.set_u32(this + 0x18, entity_a);
        e.mem.set_u32(this + 0x1c, entity_b);
        let step = e.mem.alloc(0x10);
        e.mem.set_f32(step + 8, 0.5);
        e.mem.set_f32(MINIMUM_LENGTH, 0.001);
        log_double(e, &log, ENTITY_ACTIVATE, 0);
        let applied: Applied = Rc::new(RefCell::new(Vec::new()));
        let copy = Rc::clone(&applied);
        e.register_double(APPLY_FORCE, move |e, a| {
            copy.borrow_mut()
                .push((a.to_vec(), load_vec(e, a[2]), load_vec(e, a[3])));
            Ret::default()
        });
        let mut s = Spring { e, log,
            this,
            entity_a,
            entity_b,
            step,
            applied,
        };
        let block = s.e.mem.alloc(0x80);
        router(s.e, &s.log, block);
        log_double(s.e, &s.log, BINARY_ACTION_CONSTRUCT, 0);
        s.e.mem.set_u32(DEFAULT_STRENGTH, 0x4040_0000);
        s.e.set_global(DEFAULT_DAMPING, 5.0f32);
        let this = s.this;
        s.e.mem.set_u32(this + 0x10, 0x77);
        store_vec(s.e, this + 0x30, [1.0, 2.0, 3.0, 4.0]);
        store_vec(s.e, this + 0x40, [5.0, 6.0, 7.0, 8.0]);
        s.e.mem.set_f32(this + 0x50, 3.0);
        s.e.mem.set_u32(this + 0x54, SIGNALLING_NAN);
        s.e.mem.set_f32(this + 0x58, 4.0);
        s.e.mem.set_u8(this + 0x5c, 0);
        s.e.mem.set_u8(this + 0x5d, 1);
        let (entities, phantoms) = arrays(&mut s, 2, 0);
args![this, entities, phantoms].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_spring_action_apply_action() {
        Diff::new(entry!(
            0x00d4_d530,
            agent_ops::hkpspringaction::hkp_spring_action_apply_action(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c7_f640])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let vtable = e.mem.alloc(0x80);
            e.mem.set_u32(vtable + 0x58, APPLY_FORCE);
            let entity = |e: &mut Engine| {
                let entity = e.mem.alloc(0x200);
                e.mem.set_u32(entity + 0xe0, vtable);
                entity
            };
            let entity_a = entity(e);
            let entity_b = entity(e);
            let this = e.mem.alloc(0x80);
            e.mem.set_u32(this + 0x18, entity_a);
            e.mem.set_u32(this + 0x1c, entity_b);
            let step = e.mem.alloc(0x10);
            e.mem.set_f32(step + 8, 0.5);
            e.mem.set_f32(MINIMUM_LENGTH, 0.001);
            log_double(e, &log, ENTITY_ACTIVATE, 0);
            let applied: Applied = Rc::new(RefCell::new(Vec::new()));
            let copy = Rc::clone(&applied);
            e.register_double(APPLY_FORCE, move |e, a| {
                copy.borrow_mut()
                    .push((a.to_vec(), load_vec(e, a[2]), load_vec(e, a[3])));
                Ret::default()
            });
            let mut s = Spring {
                e,
                log,
                this,
                entity_a,
                entity_b,
                step,
                applied,
            };
            let this = s.this;
            let (world_b, rest, flags) = ([0.0, 0.0, 0.0005, 0.0], 1.0f32, (1u8, 1u8));
            s.e.mem.set_f32(this + 0x50, rest);
            s.e.mem.set_f32(this + 0x54, 10.0);
            s.e.mem.set_f32(this + 0x58, 2.0);
            s.e.mem.set_u8(this + 0x5c, flags.0);
            s.e.mem.set_u8(this + 0x5d, flags.1);
            world(&mut s, SET_TRANSFORMED_POS, [[0.0, 0.0, 0.0, 0.0], world_b]);
            velocities(&mut s, [[0.0, 0.0, 0.5, 0.0], [0.0, 0.0, 1.0, 0.0]]);
            let step = s.step;
            args![this, step].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpmidphaseviewer {
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::agent_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const DISPLAY_AABB_CONSTRUCTOR: u32 = 0x00de_1210;
    const DISPLAY_AABB_SET_EXTENTS: u32 = 0x00de_1170;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const ONES: u32 = 0x010c_7170;
    const PROCESS_ID: u32 = 0x0126_9024;
    const UNSIGNED_BIAS: u32 = 0x0109_9378;
    const ZERO: u32 = 0x0101_1d78;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Callback {
        log: Log,
        this: u32,
        world: u32,
        stream: u32,
    }
    const DESTROY_SLOT: u32 = 0x0900_0101;
    const HANDLER_SLOT: u32 = 0x0900_0102;
    type Log = Rc<RefCell<Vec<Vec<u32>>>>;
    fn install_allocator(e: &mut Engine, log: &Log) -> u32 {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0xc, ALLOCATE_SLOT);
        e.mem.set_u32(vtable + 0x10, FREE_SLOT);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sink = Rc::clone(log);
        e.register_double(ALLOCATE_SLOT, move |e, a| {
            let asked = e.mem.u32(a[1]);
            push(&sink, vec![90, asked]);
            e.mem.set_u32(a[1], asked + 8);
            Ret {
                eax: e.mem.alloc(asked + 8),
                ..Ret::default()
            }
        });
        let sink = Rc::clone(log);
        e.register_double(FREE_SLOT, move |_, a| {
            push(&sink, vec![91, a[1], a[2]]);
            Ret::default()
        });
        allocator
    }
    fn log_double(e: &mut Engine, addr: u32, log: &Log, tag: u32) {
        let sink = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            let mut row = vec![tag];
            row.extend_from_slice(a);
            push(&sink, row);
            Ret::default()
        });
    }
    fn object_with_slot(e: &mut Engine, slot: u32, target: u32) -> u32 {
        let vtable = e.mem.alloc(0x80);
        e.mem.set_u32(vtable + slot, target);
        let object = e.mem.alloc(0x80);
        e.mem.set_u32(object, vtable);
        object
    }
    fn push(log: &Log, row: Vec<u32>) {
        log.borrow_mut().push(row);
    }
    fn put_node(
        e: &mut Engine,
        node: u32,
        low: [u32; 3],
        low_bytes: [u8; 3],
        shift: u8,
        high: [u32; 3],
        high_bytes: [u8; 3],
    ) {
        for i in 0..3u32 {
            e.mem.set_u32(node + 4 * i, low[i as usize]);
            e.mem.set_u8(node + 0xc + i, low_bytes[i as usize]);
            e.mem.set_u32(node + 0x10 + 4 * i, high[i as usize]);
            e.mem.set_u8(node + 0x1c + i, high_bytes[i as usize]);
        }
        e.mem.set_u8(node + 0xf, shift);
    }
    const ALLOCATE_SLOT: u32 = 0x0900_0103;
    const FREE_SLOT: u32 = 0x0900_0104;
    #[test]
    fn hkp_midphase_viewer_post_simulation_callback() {
        Diff::new(entry!(
            0x00d6_a2f0,
            agent_ops::hkpmidphaseviewer::hkp_midphase_viewer_post_simulation_callback(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00de_1210, 0x00de_1170, 0x00c9_08c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let with_nodes: bool = true;

            e.map(0x0100_0000, 0x0030_0000);

            let log: Log = Rc::default();
            install_allocator(e, &log);
            let stream = e.mem.alloc(0x100);
            e.mem.set_u32(stream + 4, stream + 0x20);
            e.mem.set_u32(stream + 0xc, stream + 0x20);
            e.mem.set_u32(PROFILE_SLOT, 2);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            e.set_global(ZERO, 0.0f32);
            e.set_global(UNSIGNED_BIAS, 4294967296.0f32);
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
            }
            e.set_global(PROCESS_ID, 0x42u32);

            e.register_double(ARRAY_RESERVE, {
                let sink = Rc::clone(&log);
                move |e, a| {
                    push(&sink, vec![50, a[0], a[1], a[2], a[3]]);
                    let fresh = e.mem.alloc(a[2] * a[3]);
                    let used = e.mem.u32(a[1] + 4) * a[3];
                    for byte in 0..used {
                        let value = e.mem.u8(e.mem.u32(a[1]) + byte);
                        e.mem.set_u8(fresh + byte, value);
                    }
                    e.mem.set_u32(a[1], fresh);
                    e.mem.set_u32(a[1] + 8, a[2]);
                    Ret::default()
                }
            });
            log_double(e, DISPLAY_AABB_CONSTRUCTOR, &log, 60);
            e.register_double(DISPLAY_AABB_SET_EXTENTS, {
                let sink = Rc::clone(&log);
                move |e, a| {
                    let mut row = vec![70, a[0]];
                    row.extend((0..4).map(|i| e.mem.u32(a[1] + 4 * i)));
                    row.extend((0..4).map(|i| e.mem.u32(a[2] + 4 * i)));
                    push(&sink, row);
                    Ret::default()
                }
            });
            e.register_double(HANDLER_SLOT, {
                let sink = Rc::clone(&log);
                move |e, a| {
                    let size = e.mem.u32(a[1] + 4);
                    let mut row = vec![
                        80,
                        e.mem.u32(a[1] + 4),
                        e.mem.u32(a[1] + 8),
                        a[2],
                        a[3],
                        a[4],
                    ];
                    row.extend((0..size).map(|i| e.mem.u32(e.mem.u32(a[1]) + 4 * i)));
                    push(&sink, row);
                    Ret::default()
                }
            });
            log_double(e, DESTROY_SLOT, &log, 40);

            let block = e.mem.alloc(0x80);
            let this = block + 0x20;
            let old_vtable = e.mem.alloc(0x10);
            e.mem.set_u32(old_vtable, DESTROY_SLOT);
            let old = e.mem.alloc(0x80);
            e.mem.set_u32(old, old_vtable);
            e.mem.set_u32(this + 4, old);
            e.mem.set_u32(this + 8, 1);
            e.mem.set_u32(this + 0xc, 1);
            let handler = object_with_slot(e, 0x38, HANDLER_SLOT);
            e.mem.set_u32(this - 0x10, handler);

            let world = e.mem.alloc(0x100);
            let transform = e.mem.alloc(0x80);
            for (lane, value) in [1.0f32, 2.0, 3.0, 0.0].into_iter().enumerate() {
                e.mem.set_f32(transform + 0x20 + 4 * lane as u32, value);
            }
            for (lane, value) in [2.0f32, 4.0, 8.0, 5.0].into_iter().enumerate() {
                e.mem.set_f32(transform + 0x40 + 4 * lane as u32, value);
            }
            e.mem.set_u32(world + 0x78, transform);
            if with_nodes {
                let nodes = e.mem.alloc(0x40);
                put_node(
                    e,
                    nodes,
                    [100, 50, 10],
                    [3, 1, 2],
                    2,
                    [200, 100, 30],
                    [1, 2, 3],
                );
                put_node(
                    e,
                    nodes + 0x20,
                    [0xffff_fffb, 0, 0],
                    [0, 0, 0],
                    0,
                    [8, 8, 8],
                    [0, 0, 0],
                );
                let child_a = e.mem.alloc(0x60);
                e.mem.set_u16(child_a + 0x50, 2);
                e.mem.set_u32(child_a + 0x54, nodes);
                let child_b = e.mem.alloc(0x60);
                e.mem.set_u16(child_b + 0x50, 3);
                let child_c = e.mem.alloc(0x60);
                e.mem.set_u32(child_c + 0x54, nodes);
                let children_a = e.mem.alloc(8);
                e.mem.set_u32(children_a, child_a);
                e.mem.set_u32(children_a + 4, child_b);
                let entity_a = e.mem.alloc(0x60);
                e.mem.set_u32(entity_a + 0x48, children_a);
                e.mem.set_u32(entity_a + 0x4c, 2);
                let children_c = e.mem.alloc(8);
                e.mem.set_u32(children_c, child_c);
                let entity_c = e.mem.alloc(0x60);
                e.mem.set_u32(entity_c + 0x48, children_c);
                e.mem.set_u32(entity_c + 0x4c, 1);
                let first = e.mem.alloc(8);
                e.mem.set_u32(first, entity_a);
                let second = e.mem.alloc(8);
                e.mem.set_u32(second, entity_c);
                e.mem.set_u32(world + 0x28, first);
                e.mem.set_u32(world + 0x2c, 1);
                e.mem.set_u32(world + 0x34, second);
                e.mem.set_u32(world + 0x38, 1);
            }
            let c = Callback {
                log,
                this,
                world,
                stream,
            };
            let _old = e.mem.u32(c.this + 4);
            args![c.this, c.world].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkptransformcollapseutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::agent_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const ARRAY_GROW_BY_ONE: u32 = 0x00c9_0940;
    const AXIS_TOLERANCE: u32 = 0x0103_2980;
    const BOX_RADIUS: u32 = 0x011b_153c;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const EPSILON: u32 = 0x0101_7d00;
    const IDENTITY_TRANSFORM: u32 = 0x0126_8370;
    const KIND_LIST: u32 = 9;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const NOT_OWNED: u32 = 0x8000_0000;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const TRANSLATION_MASK: u32 = 0x010c_4c10;

    const ALLOCATE: u32 = 0x0900_0004;
    const FREE: u32 = 0x0900_0010;
    const IDENTITY_COLUMNS: Columns = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    fn list_shape(e: &mut Engine, log: &Log, children: &[u32]) -> u32 {
        let count = children.len() as u32;
        let vtable = e.mem.alloc(0x10);
        e.mem.set_u32(vtable + 4, COUNT);
        logged(e, log, COUNT, move |_, _| Ret {
            eax: count,
            ..Ret::default()
        });
        let list = object(e, KIND_LIST);
        e.mem.set_u32(list + 0x10, vtable);
        let block = e.mem.alloc(0x10 * children.len().max(1) as u32);
        for (index, child) in children.iter().enumerate() {
            e.mem.set_u32(block + 0x10 * index as u32, *child);
        }
        e.mem.set_u32(list + 0x18, block);
        list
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
    fn logged(
        e: &mut Engine,
        log: &Log,
        address: u32,
        answer: impl Fn(&mut Engine, &[u32]) -> Ret + 'static,
    ) {
        let log = Rc::clone(log);
        e.register_double(address, move |e, a| {
            record(&log, address, a);
            answer(e, a)
        });
    }
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }
    const COUNT: u32 = 0x0900_0020;
    type Columns = [[f32; 4]; 4];
    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;
    fn object(e: &mut Engine, kind: u32) -> u32 {
        let object = e.mem.alloc(0x100);
        e.mem.set_u32(object + 0xc, kind);
        object
    }
    fn record(log: &Log, address: u32, words: &[u32]) {
        log.borrow_mut().push((address, words.to_vec()));
    }
    pub(crate) fn store_bits(e: &mut Engine, addr: u32, v: [u32; 4]) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_u32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    const KIND_CONVEX_TRANSLATE: u32 = 0xb;

    fn make_policy(e: &mut Engine, mode: u32, limit: u32, flag: u8) -> u32 {
        let policy = e.mem.alloc(0x10);
        e.mem.set_u32(policy, mode);
        e.mem.set_u32(policy + 4, limit);
        e.mem.set_u8(policy + 8, flag);
        policy
    }
    fn shared_array(e: &mut Engine, entries: &[(u32, u32, u32)]) -> u32 {
        let array = e.mem.alloc(0xc);
        let data = e.mem.alloc(12 * entries.len().max(1) as u32);
        for (index, (shape, replacement, uses)) in entries.iter().enumerate() {
            let entry = data + 12 * index as u32;
            e.mem.set_u32(entry, *shape);
            e.mem.set_u32(entry + 4, *replacement);
            e.mem.set_u32(entry + 8, *uses);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, entries.len() as u32);
        e.mem.set_u32(array + 8, entries.len() as u32);
        array
    }

    const COLLAPSE_TRANSFORM_SHAPE: u32 = 0x00d7_39f0;
    const SHARED_SHAPES_ADD_SHAPE: u32 = 0x00d7_38f0;
    const SHARED_SHAPES_CLEAR: u32 = 0x00d7_4aa0;
    const SHARED_SHAPES_FINISH: u32 = 0x00d7_4a20;
    const COLLAPSE_SHAPES_RECURSIVELY: u32 = 0x00d7_4480;
    const COUNTERS_RESET: u32 = 0x00d7_3400;
    const SHARED_SHAPES_BUILD: u32 = 0x00d7_4b20;
    fn word_array(e: &mut Engine, words: &[u32]) -> u32 {
        let array = e.mem.alloc(0xc);
        let data = e.mem.alloc(4 * words.len().max(1) as u32);
        for (index, word) in words.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *word);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, words.len() as u32);
        e.mem.set_u32(array + 8, words.len() as u32);
        array
    }
    #[test]
    fn collect_child_shapes() {
        Diff::new(entry!(
            0x00d7_37d0,
            agent_ops::hkptransformcollapseutil::collect_child_shapes(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, ALLOCATE);
            e.mem.set_u32(vtable + 0x10, FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            log_double(e, &log, MEMORY_ROUTER, router);
            logged(e, &log, ALLOCATE, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            log_double(e, &log, FREE, 0x77);
            logged(e, &log, ARRAY_GROW_BY_ONE, |e, a| {
                let (array, element) = (a[1], a[2]);
                let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK).max(2) * 2;
                let size = e.mem.u32(array + 4);
                let old = e.mem.u32(array);
                let data = e.mem.alloc(capacity * element);
                if size > 0 {
                    let bytes = e.mem.bytes(old, size * element);
                    e.mem.write(data, &bytes);
                }
                e.mem.set_u32(array, data);
                e.mem.set_u32(array + 8, capacity);
                Ret::default()
            });
            log_double(e, &log, ADD_REFERENCE, 0);
            log_double(e, &log, REMOVE_REFERENCE, 0);
            e.mem.set_f32(EPSILON, 0.001);
            e.mem.set_f64(AXIS_TOLERANCE, 0.0001);
            e.mem.set_f32(BOX_RADIUS, 0.05);
            store_bits(
                e,
                TRANSLATION_MASK,
                [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0],
            );
            for (index, column) in IDENTITY_COLUMNS.iter().take(3).enumerate() {
                store_vec(e, IDENTITY_TRANSFORM + 0x10 * index as u32, *column);
            }

            let list = list_shape(e, &log, &[0xc1, 0xc2, 0xc3]);
            let array = e.mem.alloc(0xc);
            e.mem.set_u32(array + 8, NOT_OWNED);
            args![array, list].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn shared_shapes_add_shape() {
        Diff::new(entry!(0x00d7_38f0, agent_ops::hkptransformcollapseutil::shared_shapes_add_shape(Ptr, Ptr) -> u32)).goes_by_address(&[0x00c8_5750,0x00c9_0940,0x00d7_37d0,0x00d7_38f0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE);
        e.mem.set_u32(vtable + 0x10, FREE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        log_double(e, &log, MEMORY_ROUTER, router);
        logged(e, &log, ALLOCATE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        log_double(e, &log, FREE, 0x77);
        logged(e, &log, ARRAY_GROW_BY_ONE, |e, a| {
            let (array, element) = (a[1], a[2]);
            let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK).max(2) * 2;
            let size = e.mem.u32(array + 4);
            let old = e.mem.u32(array);
            let data = e.mem.alloc(capacity * element);
            if size > 0 {
                let bytes = e.mem.bytes(old, size * element);
                e.mem.write(data, &bytes);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        log_double(e, &log, ADD_REFERENCE, 0);
        log_double(e, &log, REMOVE_REFERENCE, 0);
        e.mem.set_f32(EPSILON, 0.001);
        e.mem.set_f64(AXIS_TOLERANCE, 0.0001);
        e.mem.set_f32(BOX_RADIUS, 0.05);
        store_bits(
            e,
            TRANSLATION_MASK,
            [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0],
        );
        for (index, column) in IDENTITY_COLUMNS.iter().take(3).enumerate() {
            store_vec(e, IDENTITY_TRANSFORM + 0x10 * index as u32, *column);
        }

        let shared = e.mem.alloc(0xc);
        e.mem.set_u32(shared + 8, NOT_OWNED);
        let child = object(e, 5);
        let shape = object(e, KIND_CONVEX_TRANSLATE);
        e.mem.set_u32(shape + 0x18, child);
args![shared, shape].to_vec()
}).run().assert_same();
    }

    #[test]
    fn collapse_transform_shape() {
        Diff::new(entry!(0x00d7_39f0, agent_ops::hkptransformcollapseutil::collapse_transform_shape(Ptr, Ptr, Ptr, Ptr) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE);
        e.mem.set_u32(vtable + 0x10, FREE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        log_double(e, &log, MEMORY_ROUTER, router);
        logged(e, &log, ALLOCATE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        log_double(e, &log, FREE, 0x77);
        logged(e, &log, ARRAY_GROW_BY_ONE, |e, a| {
            let (array, element) = (a[1], a[2]);
            let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK).max(2) * 2;
            let size = e.mem.u32(array + 4);
            let old = e.mem.u32(array);
            let data = e.mem.alloc(capacity * element);
            if size > 0 {
                let bytes = e.mem.bytes(old, size * element);
                e.mem.write(data, &bytes);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        log_double(e, &log, ADD_REFERENCE, 0);
        log_double(e, &log, REMOVE_REFERENCE, 0);
        e.mem.set_f32(EPSILON, 0.001);
        e.mem.set_f64(AXIS_TOLERANCE, 0.0001);
        e.mem.set_f32(BOX_RADIUS, 0.05);
        store_bits(
            e,
            TRANSLATION_MASK,
            [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0],
        );
        for (index, column) in IDENTITY_COLUMNS.iter().take(3).enumerate() {
            store_vec(e, IDENTITY_TRANSFORM + 0x10 * index as u32, *column);
        }

        let shape = object(e, 5);
        let (policy, shared, counters) = (
            make_policy(e, 0, 0, 0),
            shared_array(e, &[]),
            e.mem.alloc(0x10),
        );
args![shape, policy, shared, counters].to_vec()
}).run().assert_same();
    }

    #[test]
    fn collapse_shape_with_new_shared_data() {
        Diff::new(entry!(0x00d7_4420, agent_ops::hkptransformcollapseutil::collapse_shape_with_new_shared_data(Ptr, Ptr, Ptr, Ptr) -> u32)).goes_by_address(&[0x00d7_38f0,0x00d7_4a20,0x00d7_39f0,0x00d7_4aa0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE);
        e.mem.set_u32(vtable + 0x10, FREE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        log_double(e, &log, MEMORY_ROUTER, router);
        logged(e, &log, ALLOCATE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        log_double(e, &log, FREE, 0x77);
        logged(e, &log, ARRAY_GROW_BY_ONE, |e, a| {
            let (array, element) = (a[1], a[2]);
            let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK).max(2) * 2;
            let size = e.mem.u32(array + 4);
            let old = e.mem.u32(array);
            let data = e.mem.alloc(capacity * element);
            if size > 0 {
                let bytes = e.mem.bytes(old, size * element);
                e.mem.write(data, &bytes);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        log_double(e, &log, ADD_REFERENCE, 0);
        log_double(e, &log, REMOVE_REFERENCE, 0);
        e.mem.set_f32(EPSILON, 0.001);
        e.mem.set_f64(AXIS_TOLERANCE, 0.0001);
        e.mem.set_f32(BOX_RADIUS, 0.05);
        store_bits(
            e,
            TRANSLATION_MASK,
            [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0],
        );
        for (index, column) in IDENTITY_COLUMNS.iter().take(3).enumerate() {
            store_vec(e, IDENTITY_TRANSFORM + 0x10 * index as u32, *column);
        }

        log_double(e, &log, SHARED_SHAPES_ADD_SHAPE, 0);
        log_double(e, &log, SHARED_SHAPES_FINISH, 0);
        log_double(e, &log, SHARED_SHAPES_CLEAR, 0);
        log_double(e, &log, COLLAPSE_TRANSFORM_SHAPE, 0x9999);
        let (policy, counters) = (make_policy(e, 0, 0, 0), e.mem.alloc(0x10));
        let out = e.mem.alloc(4);
args![0x5150u32, policy, counters, out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn collapse_shapes_recursively() {
        Diff::new(entry!(0x00d7_4480, agent_ops::hkptransformcollapseutil::collapse_shapes_recursively(Ptr, Ptr, Ptr, Ptr) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE);
        e.mem.set_u32(vtable + 0x10, FREE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        log_double(e, &log, MEMORY_ROUTER, router);
        logged(e, &log, ALLOCATE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        log_double(e, &log, FREE, 0x77);
        logged(e, &log, ARRAY_GROW_BY_ONE, |e, a| {
            let (array, element) = (a[1], a[2]);
            let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK).max(2) * 2;
            let size = e.mem.u32(array + 4);
            let old = e.mem.u32(array);
            let data = e.mem.alloc(capacity * element);
            if size > 0 {
                let bytes = e.mem.bytes(old, size * element);
                e.mem.write(data, &bytes);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        log_double(e, &log, ADD_REFERENCE, 0);
        log_double(e, &log, REMOVE_REFERENCE, 0);
        e.mem.set_f32(EPSILON, 0.001);
        e.mem.set_f64(AXIS_TOLERANCE, 0.0001);
        e.mem.set_f32(BOX_RADIUS, 0.05);
        store_bits(
            e,
            TRANSLATION_MASK,
            [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0],
        );
        for (index, column) in IDENTITY_COLUMNS.iter().take(3).enumerate() {
            store_vec(e, IDENTITY_TRANSFORM + 0x10 * index as u32, *column);
        }

        let shape = object(e, 5);
        let shared = shared_array(e, &[(0x31, 0x32, 1), (shape, 0x99, 1)]);
        let (policy, counters) = (make_policy(e, 0, 0, 0), e.mem.alloc(0x10));
args![shape, policy, shared, counters].to_vec()
}).run().assert_same();
    }

    #[test]
    fn collapse_holders() {
        Diff::new(entry!(0x00d7_4850, agent_ops::hkptransformcollapseutil::collapse_holders(Ptr, Ptr, Ptr) -> u32)).goes_by_address(&[0x00d7_3400,0x00d7_4b20,0x00d7_4480,0x00d7_4aa0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE);
        e.mem.set_u32(vtable + 0x10, FREE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        log_double(e, &log, MEMORY_ROUTER, router);
        logged(e, &log, ALLOCATE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        log_double(e, &log, FREE, 0x77);
        logged(e, &log, ARRAY_GROW_BY_ONE, |e, a| {
            let (array, element) = (a[1], a[2]);
            let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK).max(2) * 2;
            let size = e.mem.u32(array + 4);
            let old = e.mem.u32(array);
            let data = e.mem.alloc(capacity * element);
            if size > 0 {
                let bytes = e.mem.bytes(old, size * element);
                e.mem.write(data, &bytes);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        log_double(e, &log, ADD_REFERENCE, 0);
        log_double(e, &log, REMOVE_REFERENCE, 0);
        e.mem.set_f32(EPSILON, 0.001);
        e.mem.set_f64(AXIS_TOLERANCE, 0.0001);
        e.mem.set_f32(BOX_RADIUS, 0.05);
        store_bits(
            e,
            TRANSLATION_MASK,
            [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0],
        );
        for (index, column) in IDENTITY_COLUMNS.iter().take(3).enumerate() {
            store_vec(e, IDENTITY_TRANSFORM + 0x10 * index as u32, *column);
        }

        log_double(e, &log, COUNTERS_RESET, 0);
        log_double(e, &log, SHARED_SHAPES_BUILD, 0);
        log_double(e, &log, SHARED_SHAPES_CLEAR, 0);
        logged(e, &log, COLLAPSE_SHAPES_RECURSIVELY, |_, a| Ret {
            eax: a[0] + 1,
            ..Ret::default()
        });
        let first = e.mem.alloc(0x20);
        e.mem.set_u32(first + 0x10, 0x1000);
        let second = e.mem.alloc(0x20);
        e.mem.set_u32(second + 0x10, 0x2000);
        let holders = word_array(e, &[first, second]);
        let (policy, counters) = (make_policy(e, 0, 0, 0), e.mem.alloc(0x10));
args![holders, policy, counters].to_vec()
}).run().assert_same();
    }

    #[test]
    fn shared_shapes_get_use_count() {
        Diff::new(entry!(0x00d7_4980, agent_ops::hkptransformcollapseutil::shared_shapes_get_use_count(Ptr, Ptr) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE);
        e.mem.set_u32(vtable + 0x10, FREE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        log_double(e, &log, MEMORY_ROUTER, router);
        logged(e, &log, ALLOCATE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        log_double(e, &log, FREE, 0x77);
        logged(e, &log, ARRAY_GROW_BY_ONE, |e, a| {
            let (array, element) = (a[1], a[2]);
            let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK).max(2) * 2;
            let size = e.mem.u32(array + 4);
            let old = e.mem.u32(array);
            let data = e.mem.alloc(capacity * element);
            if size > 0 {
                let bytes = e.mem.bytes(old, size * element);
                e.mem.write(data, &bytes);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        log_double(e, &log, ADD_REFERENCE, 0);
        log_double(e, &log, REMOVE_REFERENCE, 0);
        e.mem.set_f32(EPSILON, 0.001);
        e.mem.set_f64(AXIS_TOLERANCE, 0.0001);
        e.mem.set_f32(BOX_RADIUS, 0.05);
        store_bits(
            e,
            TRANSLATION_MASK,
            [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0],
        );
        for (index, column) in IDENTITY_COLUMNS.iter().take(3).enumerate() {
            store_vec(e, IDENTITY_TRANSFORM + 0x10 * index as u32, *column);
        }
        let _log = log;
        let shared = shared_array(e, &[(0x100, 0x200, 3), (0x300, 0, 5)]);
args![shared, 0x100u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn shared_shapes_set_replacement() {
        Diff::new(entry!(0x00d7_49c0, agent_ops::hkptransformcollapseutil::shared_shapes_set_replacement(Ptr, Ptr, Ptr) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE);
        e.mem.set_u32(vtable + 0x10, FREE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        log_double(e, &log, MEMORY_ROUTER, router);
        logged(e, &log, ALLOCATE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        log_double(e, &log, FREE, 0x77);
        logged(e, &log, ARRAY_GROW_BY_ONE, |e, a| {
            let (array, element) = (a[1], a[2]);
            let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK).max(2) * 2;
            let size = e.mem.u32(array + 4);
            let old = e.mem.u32(array);
            let data = e.mem.alloc(capacity * element);
            if size > 0 {
                let bytes = e.mem.bytes(old, size * element);
                e.mem.write(data, &bytes);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        log_double(e, &log, ADD_REFERENCE, 0);
        log_double(e, &log, REMOVE_REFERENCE, 0);
        e.mem.set_f32(EPSILON, 0.001);
        e.mem.set_f64(AXIS_TOLERANCE, 0.0001);
        e.mem.set_f32(BOX_RADIUS, 0.05);
        store_bits(
            e,
            TRANSLATION_MASK,
            [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0],
        );
        for (index, column) in IDENTITY_COLUMNS.iter().take(3).enumerate() {
            store_vec(e, IDENTITY_TRANSFORM + 0x10 * index as u32, *column);
        }

        let shared = shared_array(e, &[(0x100, 0x555, 1), (0x300, 0, 1)]);
args![shared,0x100u32,0x777u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn shared_shapes_clear() {
        Diff::new(entry!(
            0x00d7_4aa0,
            agent_ops::hkptransformcollapseutil::shared_shapes_clear(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, ALLOCATE);
            e.mem.set_u32(vtable + 0x10, FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            log_double(e, &log, MEMORY_ROUTER, router);
            logged(e, &log, ALLOCATE, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            log_double(e, &log, FREE, 0x77);
            logged(e, &log, ARRAY_GROW_BY_ONE, |e, a| {
                let (array, element) = (a[1], a[2]);
                let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK).max(2) * 2;
                let size = e.mem.u32(array + 4);
                let old = e.mem.u32(array);
                let data = e.mem.alloc(capacity * element);
                if size > 0 {
                    let bytes = e.mem.bytes(old, size * element);
                    e.mem.write(data, &bytes);
                }
                e.mem.set_u32(array, data);
                e.mem.set_u32(array + 8, capacity);
                Ret::default()
            });
            log_double(e, &log, ADD_REFERENCE, 0);
            log_double(e, &log, REMOVE_REFERENCE, 0);
            e.mem.set_f32(EPSILON, 0.001);
            e.mem.set_f64(AXIS_TOLERANCE, 0.0001);
            e.mem.set_f32(BOX_RADIUS, 0.05);
            store_bits(
                e,
                TRANSLATION_MASK,
                [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0],
            );
            for (index, column) in IDENTITY_COLUMNS.iter().take(3).enumerate() {
                store_vec(e, IDENTITY_TRANSFORM + 0x10 * index as u32, *column);
            }

            let shared = shared_array(e, &[(0x100, 0x200, 1), (0x300, 0, 2)]);
            let _data = e.mem.u32(shared);
            e.mem.set_u32(shared + 8, 4);
            args![shared].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn shared_shapes_build() {
        Diff::new(entry!(0x00d7_4b20, agent_ops::hkptransformcollapseutil::shared_shapes_build(Ptr, Ptr) -> Ptr)).goes_by_address(&[0x00d7_38f0,0x00d7_4a20]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE);
        e.mem.set_u32(vtable + 0x10, FREE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        log_double(e, &log, MEMORY_ROUTER, router);
        logged(e, &log, ALLOCATE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        log_double(e, &log, FREE, 0x77);
        logged(e, &log, ARRAY_GROW_BY_ONE, |e, a| {
            let (array, element) = (a[1], a[2]);
            let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK).max(2) * 2;
            let size = e.mem.u32(array + 4);
            let old = e.mem.u32(array);
            let data = e.mem.alloc(capacity * element);
            if size > 0 {
                let bytes = e.mem.bytes(old, size * element);
                e.mem.write(data, &bytes);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        log_double(e, &log, ADD_REFERENCE, 0);
        log_double(e, &log, REMOVE_REFERENCE, 0);
        e.mem.set_f32(EPSILON, 0.001);
        e.mem.set_f64(AXIS_TOLERANCE, 0.0001);
        e.mem.set_f32(BOX_RADIUS, 0.05);
        store_bits(
            e,
            TRANSLATION_MASK,
            [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0],
        );
        for (index, column) in IDENTITY_COLUMNS.iter().take(3).enumerate() {
            store_vec(e, IDENTITY_TRANSFORM + 0x10 * index as u32, *column);
        }

        log_double(e, &log, SHARED_SHAPES_ADD_SHAPE, 0);
        log_double(e, &log, SHARED_SHAPES_FINISH, 0);
        let first = e.mem.alloc(0x20);
        e.mem.set_u32(first + 0x10, 0xa1);
        let second = e.mem.alloc(0x20);
        e.mem.set_u32(second + 0x10, 0xa2);
        let holders = word_array(e, &[first, second]);
        let this = e.mem.alloc(0xc);
        for offset in [0, 4, 8] {
            e.mem.set_u32(this + offset, 9);
        }
args![this, holders].to_vec()
}).run().assert_same();
    }
}

mod hkgpconvexhull {
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::agent_ops::layouts::HkgpConvexHull;
    use engine_typed::havok::{agent_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const SEARCH_START_NEAREST: u32 = 0x0104_da48;
    fn hull_with_impl(e: &mut Engine) -> (u32, u32) {
        let implementation = e.mem.alloc(0x1c0);
        let hull = e.mem.alloc(0x14);
        e.mem.set_u32(hull + 8, implementation);
        (hull, implementation)
    }
    fn put_vec(e: &mut Engine, at: u32, v: [f32; 4]) {
        store_vec(e, at, v);
    }
    fn vertex_list(e: &mut Engine, imp: u32, positions: &[[f32; 4]]) -> Vec<u32> {
        let nodes: Vec<u32> = positions.iter().map(|_| e.mem.alloc(0x30)).collect();
        for (index, position) in positions.iter().enumerate() {
            put_vec(e, nodes[index] + 0x10, *position);
            let next = nodes.get(index + 1).copied().unwrap_or(0);
            e.mem.set_u32(nodes[index], next);
        }
        e.mem
            .set_u32(imp + 0x24, nodes.first().copied().unwrap_or(0));
        e.mem.set_i32(imp + 0x28, positions.len() as i32);
        nodes
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;
    const ALLMUL: u32 = 0x00ec_c300;
    const ARRAY_REDUCE: u32 = 0x00c9_09d0;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const ARRAY_SWAP: u32 = 0x00d9_ec10;
    const CONTAINMENT_MATRIX: u32 = 0x0126_a3e0;
    const FTOL: u32 = 0x00ec_62c0;
    const INTERLOCKED_EXCHANGE_ADD: u32 = 0x00fd_f1ec;
    const LOCAL_NO_EFFECT: u32 = 0x00a2_9680;
    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
    const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;
    const MAP_INSERT: u32 = 0x00cb_1870;
    const MAP_REMOVE_KEY: u32 = 0x00cb_1fb0;
    const MAP_RESERVE: u32 = 0x00cb_1fe0;
    const MATRIX3_ADD_SCALED: u32 = 0x00cd_4d90;
    const MATRIX3_CHANGE_BASIS: u32 = 0x00cd_5880;
    const MATRIX3_DIAGONALIZE: u32 = 0x00cd_56c0;
    const MATRIX3_GET_DETERMINANT: u32 = 0x00cd_51c0;
    const MATRIX3_GET_IDENTITY: u32 = 0x00cd_4b50;
    const MATRIX3_INVERT: u32 = 0x00cd_4f10;
    const MATRIX3_SET_MUL: u32 = 0x00cd_55b0;
    const MATRIX3_SKEW_SYMMETRIC: u32 = 0x00cd_4cc0;
    const MATRIX3_SUB: u32 = 0x00cd_5180;
    const MATRIX3_TRANSPOSE: u32 = 0x00cd_4b60;
    const MATRIX4_MUL_ASSIGN: u32 = 0x00de_8e50;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const ROTATION_RENORMALIZE: u32 = 0x00cb_2fc0;
    const ROTATION_SET: u32 = 0x00cb_2d90;
    const SET_ROTATED_DIR: u32 = 0x00c7_f700;
    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;
    const SUPPORT_BUILD: u32 = 0x00de_dcf0;
    const SUPPORT_QUERY: u32 = 0x00de_a810;
    const VECTOR4_IS_NORMALIZED3: u32 = 0x00c7_f520;
    const X87_SQRT: u32 = 0x00ec_6040;
    fn add(a: Vec4, b: Vec4) -> Vec4 {
        zip_with(a, b, |x, y| x + y)
    }
    fn mul(a: Vec4, b: Vec4) -> Vec4 {
        zip_with(a, b, |x, y| x * y)
    }
    fn splat(value: f32) -> Vec4 {
        [value; 4]
    }
    fn sub(a: Vec4, b: Vec4) -> Vec4 {
        zip_with(a, b, |x, y| x - y)
    }
    const CUBE: [[f32; 3]; 8] = [
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [1.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
        [1.0, 0.0, 1.0],
        [0.0, 1.0, 1.0],
        [1.0, 1.0, 1.0],
    ];
    fn aligned_points(e: &mut Engine, points: &[[f32; 3]]) -> u32 {
        let raw = e.mem.alloc(16 * points.len() as u32 + 16);
        let at = (raw + 15) & !15;
        for (index, p) in points.iter().enumerate() {
            put_vec(e, at + 16 * index as u32, [p[0], p[1], p[2], 1.0]);
        }
        at
    }
    fn config_words(e: &mut Engine, mass: u8, indices: u8) -> u32 {
        let at = e.mem.alloc(0x10);
        e.mem.set_f32(at + 4, 0.25);
        e.mem.set_u8(at + 9, indices);
        e.mem.set_u8(at + 0xa, mass);
        e.mem.set_u8(at + 0xb, 1);
        at
    }
    fn fresh_hull(e: &mut Engine) -> (u32, u32) {
        install_counter(e);
        let block = e.mem.alloc(0x14);
        let hull = e.call(0x00d7_6ca0, &args![block]).u32();
        (hull, e.mem.u32(hull + 8))
    }
    fn install_bench(e: &mut Engine) -> Log {
        install_constants(e);
        install_identity(e);
        install_maps(e);
        install_math(e);
        install_counter(e);
        install_support_points(e);
        let frees: Log = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_SLOT_DOUBLE);
        e.mem.set_u32(vtable + 8, FREE_SLOT_DOUBLE);
        e.mem.set_u32(vtable + 0x10, FREE_ARRAY_SLOT_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0xc, allocator);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(ALLOCATE_SLOT_DOUBLE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        let block_log = Rc::clone(&frees);
        e.register_double(FREE_SLOT_DOUBLE, move |_, a| {
            block_log.borrow_mut().push((FREE_SLOT_DOUBLE, a.to_vec()));
            Ret::default()
        });
        let free_log = Rc::clone(&frees);
        e.register_double(FREE_ARRAY_SLOT_DOUBLE, move |_, a| {
            free_log
                .borrow_mut()
                .push((FREE_ARRAY_SLOT_DOUBLE, a.to_vec()));
            Ret::default()
        });
        fn move_array(e: &mut Engine, array: u32, capacity: u32, element: u32) {
            let old = e.mem.u32(array);
            let size = e.mem.u32(array + 4).min(capacity);
            let raw = e.mem.alloc(capacity * element + 16);
            let block = (raw + 15) & !15;
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(block + byte, value);
            }
            e.mem.set_u32(array, block);
            e.mem.set_u32(array + 8, capacity);
        }
        e.register_double(ARRAY_RESERVE, |e, a| {
            move_array(e, a[1], a[2], a[3]);
            Ret::default()
        });
        e.register_double(ARRAY_RESERVE_MORE, |e, a| {
            let size = e.mem.u32(a[1] + 4);
            move_array(e, a[1], (size * 2).max(4), a[2]);
            Ret::default()
        });
        e.register_double(ARRAY_REDUCE, |e, a| {
            move_array(e, a[1], a[4], a[2]);
            Ret::default()
        });
        e.register_double(ARRAY_SWAP, |e, a| {
            for word in 0..3 {
                let mine = e.mem.u32(a[0] + 4 * word);
                let theirs = e.mem.u32(a[1] + 4 * word);
                e.mem.set_u32(a[0] + 4 * word, theirs);
                e.mem.set_u32(a[1] + 4 * word, mine);
            }
            Ret::default()
        });
        e.register(VECTOR4_IS_NORMALIZED3, |e, a| {
            let v = load_vec(e, a[0]);
            let squared = f64::from(v[0]) * f64::from(v[0])
                + f64::from(v[1]) * f64::from(v[1])
                + f64::from(v[2]) * f64::from(v[2]);
            let normalised = v.iter().all(|lane| lane.is_finite())
                && (squared - 1.0).abs() < f64::from(f32::from_bits(a[2]));
            e.mem.set_u8(a[1], u8::from(normalised));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
        e.register(FTOL, |_, a| Ret {
            eax: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32) as i32 as u32,
            ..Ret::default()
        });
        e.register(X87_SQRT, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32).sqrt(),
            ..Ret::default()
        });
        e.register(ALLMUL, |_, a| {
            let product = (u64::from(a[0]) | u64::from(a[1]) << 32)
                .wrapping_mul(u64::from(a[2]) | u64::from(a[3]) << 32);
            Ret {
                eax: product as u32,
                edx: (product >> 32) as u32,
                ..Ret::default()
            }
        });
        frees
    }
    const ALLOCATE_SLOT_DOUBLE: u32 = 0x0900_0012;
    const FREE_ARRAY_SLOT_DOUBLE: u32 = 0x0900_0013;
    const FREE_SLOT_DOUBLE: u32 = 0x0900_0011;
    type Log = crate::Observations<(u32, Vec<u32>)>;
    fn install_constants(e: &mut Engine) {
        const WORDS: &[(u32, &[u32])] = &[
            (0x0101_1588, &[0x0000_0000, 0x3fe0_0000]),
            (0x0101_1590, &[0x0000_0000, 0x4000_0000]),
            (0x0101_1d78, &[0]),
            (0x0101_2054, &[0xbf80_0000]),
            (0x0101_2068, &[0x3f80_0000]),
            (0x0101_41cc, &[0x38d1_b717]),
            (0x0101_6248, &[0x3f00_0000]),
            (0x0101_7718, &[0x4040_0000]),
            (0x0101_7d10, &[0x7fff_ffff; 4]),
            (0x0101_a6b0, &[0x0000_0000, 0xbff0_0000]),
            (0x0101_dae8, &[0x8000_0000, 0x3ee4_f8b5]),
            (0x0101_db80, &[0x0000_0000, 0x4010_0000]),
            (0x0102_0758, &[0x0000_0000, 0x4024_0000]),
            (0x0102_295c, &[0xbf00_0000]),
            (0x0102_29c0, &[0x0000_0000, 0x3df0_0000]),
            (0x0102_fc70, &[0x0000_0000, 0x4034_0000]),
            (0x0103_2980, &[0xe000_0000, 0x3f1a_36e2]),
            (0x0103_4208, &[0x0000_0000, 0x4018_0000]),
            (0x0104_da48, &[0x7f7f_ffee, 0x3400_0000]),
            (
                0x0104_e138,
                &[0xc000_0000, 0x47ef_fffd, 0xc000_0000, 0xc7ef_fffd],
            ),
            (0x0104_e148, &[0xff7f_ffee]),
            (0x0106_c288, &[0x33d6_bf95]),
            (0x0106_ea1c, &[0x3f7f_f972]),
            (0x0109_9378, &[0x4f80_0000]),
            (0x0109_9ee0, &[0x6000_0000, 0x3fd5_5555]),
            (0x010c_44d0, &[0x8000_0000; 4]),
            (0x010c_4990, &[0x8000_0000]),
            (0x010c_7160, &[0; 4]),
            (0x010c_7170, &[0x3f80_0000; 4]),
            (0x010c_92e0, &[1, 2, 4, 8]),
            (0x010d_1018, &[0x35a0_0000]),
            (
                0x010d_35e0,
                &[0x0000_0000, 0x4013_580a, 0x6000_0000, 0x3fe5_5555],
            ),
            (
                0x010d_3688,
                &[0x0000_0000, 0xc0c0_0000, 0x45ff_f800, 0xc600_0000],
            ),
            (0x010d_3698, &[0x0000_0000, 0x40bf_ff00]),
            (
                0x010d_36cc,
                &[0x00d7_d1c0, 0x00c9_0350, 0x00c9_0360, 0x00d7_c950],
            ),
            (0x010d_36e0, &[0x00d7_f060, 0x00c9_0350, 0x00c9_0360]),
            (0x010d_37d8, &[0x0000_0000, 0x3eb4_0000]),
            (0x010e_c7f0, &[0x3f80_0000; 4]),
        ];
        for (address, words) in WORDS {
            for (index, word) in words.iter().enumerate() {
                e.mem.set_u32(address + 4 * index as u32, *word);
            }
        }

        for diagonal in 0..4u32 {
            e.mem
                .set_u32(CONTAINMENT_MATRIX + 0x14 * diagonal, 0x3f80_0000);
        }
    }
    fn install_counter(e: &mut Engine) {
        e.register_double(INTERLOCKED_EXCHANGE_ADD, |e, a| {
            let old = e.mem.u32(a[0]);
            e.mem.set_u32(a[0], old.wrapping_add(a[1]));
            Ret {
                eax: old,
                ..Ret::default()
            }
        });
    }
    fn install_identity(e: &mut Engine) {
        let identity = e.mem.alloc(0x30);
        for column in 0..3u32 {
            put_vec(e, identity + 0x10 * column, {
                let mut v = [0.0; 4];
                v[column as usize] = 1.0;
                v
            });
        }
        e.register_double(MATRIX3_GET_IDENTITY, move |_, _| Ret {
            eax: identity,
            ..Ret::default()
        });
    }
    fn install_maps(e: &mut Engine) {
        type Pairs = Rc<RefCell<std::collections::HashMap<(u32, u32), u32>>>;
        let pairs: Pairs = Rc::new(RefCell::new(std::collections::HashMap::new()));
        e.register_double(MAP_RESERVE, |_, _| Ret::default());
        e.register_double(LOCAL_NO_EFFECT, |_, _| Ret::default());
        let insert = Rc::clone(&pairs);
        e.register_double(MAP_INSERT, move |_, a| {
            insert.borrow_mut().insert((a[0], a[2]), a[3]);
            Ret::default()
        });
        let get = Rc::clone(&pairs);
        e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| Ret {
            eax: get.borrow().get(&(a[0], a[1])).copied().unwrap_or(a[2]),
            ..Ret::default()
        });
        let remove = Rc::clone(&pairs);
        e.register_double(MAP_REMOVE_KEY, move |_, a| Ret {
            eax: u32::from(remove.borrow_mut().remove(&(a[0], a[1])).is_none()),
            ..Ret::default()
        });
        e.register_double(MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
            pairs.borrow_mut().retain(|(map, _), _| *map != a[0]);
            Ret::default()
        });
    }
    fn install_math(e: &mut Engine) {
        e.mem
            .set_u32(PROFILE_STREAM_AT + 4, PROFILE_STREAM_AT + 0x10);
        e.mem
            .set_u32(PROFILE_STREAM_AT + 0xc, PROFILE_STREAM_AT + 0x10 + 12 * 8);
        e.register(TLS_GET_VALUE, |_, _| Ret {
            eax: PROFILE_STREAM_AT,
            ..Ret::default()
        });
        fn transformed(e: &mut Engine, a: &[u32], translate: bool) -> Ret {
            let position = load_vec(e, a[2]);
            let columns = [0u32, 0x10, 0x20, 0x30].map(|offset| load_vec(e, a[1] + offset));
            let by_y = mul(splat(position[1]), columns[1]);
            let by_x = mul(splat(position[0]), columns[0]);
            let by_z = mul(splat(position[2]), columns[2]);
            let tail = if translate {
                add(by_z, columns[3])
            } else {
                by_z
            };
            let sum = add(add(by_y, by_x), tail);
            store_vec(e, a[0], sum);
            Ret::default()
        }
        e.register(SET_TRANSFORMED_POS, |e, a| transformed(e, a, true));
        e.register(SET_ROTATED_DIR, |e, a| transformed(e, a, false));
        e.register(MATRIX3_INVERT, |e, a| {
            let columns = [0u32, 0x10, 0x20].map(|offset| get_vec(e, a[0] + offset));
            let m = |row: usize, column: usize| f64::from(columns[column][row]);
            let determinant = m(0, 0) * (m(1, 1) * m(2, 2) - m(1, 2) * m(2, 1))
                - m(0, 1) * (m(1, 0) * m(2, 2) - m(1, 2) * m(2, 0))
                + m(0, 2) * (m(1, 0) * m(2, 1) - m(1, 1) * m(2, 0));
            if determinant.abs() < f64::from(f32::from_bits(a[1])) {
                return Ret {
                    eax: 1,
                    ..Ret::default()
                };
            }
            let cofactor = |row: usize, column: usize| {
                let (r1, r2) = ((row + 1) % 3, (row + 2) % 3);
                let (c1, c2) = ((column + 1) % 3, (column + 2) % 3);
                m(r1, c1) * m(r2, c2) - m(r1, c2) * m(r2, c1)
            };
            for column in 0..3 {
                let mut inverse = [0.0f32; 4];
                for (row, value) in inverse.iter_mut().take(3).enumerate() {
                    *value = (cofactor(column, row) / determinant) as f32;
                }
                put_vec(e, a[0] + 0x10 * column as u32, inverse);
            }
            Ret::default()
        });
        e.register(MATRIX3_GET_DETERMINANT, |e, a| {
            let columns = [0u32, 0x10, 0x20].map(|offset| get_vec(e, a[0] + offset));
            let c = |column: usize, row: usize| columns[column][row];
            let determinant = (c(1, 2) * c(0, 1) - c(0, 2) * c(1, 1)) * c(2, 0)
                + (c(0, 2) * c(2, 1) - c(2, 2) * c(0, 1)) * c(1, 0)
                + (c(2, 2) * c(1, 1) - c(1, 2) * c(2, 1)) * c(0, 0);
            put_vec(e, a[1], [determinant, 0.0, 0.0, 0.0]);
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
        e.register(MATRIX3_SKEW_SYMMETRIC, |e, a| {
            let v = get_vec(e, a[1]);
            put_vec(e, a[0], [0.0, v[2], -v[1], 0.0]);
            put_vec(e, a[0] + 0x10, [-v[2], 0.0, v[0], 0.0]);
            put_vec(e, a[0] + 0x20, [v[1], -v[0], 0.0, 0.0]);
            Ret::default()
        });
        e.register(MATRIX3_SET_MUL, |e, a| {
            let first = [0u32, 0x10, 0x20].map(|offset| get_vec(e, a[1] + offset));
            let second = [0u32, 0x10, 0x20].map(|offset| get_vec(e, a[2] + offset));
            for (column, b) in second.iter().enumerate() {
                let sum = add(
                    add(mul(splat(b[0]), first[0]), mul(splat(b[1]), first[1])),
                    mul(splat(b[2]), first[2]),
                );
                put_vec(e, a[0] + 0x10 * column as u32, sum);
            }
            Ret::default()
        });
        e.register(MATRIX3_TRANSPOSE, |e, a| {
            for (low, high) in [(1u32, 4u32), (2, 8), (6, 9)] {
                let (first, second) = (a[0] + 4 * low, a[0] + 4 * high);
                let (x, y) = (e.mem.u32(first), e.mem.u32(second));
                e.mem.set_u32(first, y);
                e.mem.set_u32(second, x);
            }
            Ret::default()
        });
        e.register(MATRIX3_SUB, |e, a| {
            for column in 0..3u32 {
                let difference = sub(
                    get_vec(e, a[0] + 0x10 * column),
                    get_vec(e, a[1] + 0x10 * column),
                );
                put_vec(e, a[0] + 0x10 * column, difference);
            }
            Ret::default()
        });
        e.register(MATRIX3_ADD_SCALED, |e, a| {
            let scale = e.mem.f32(a[1]);
            for column in 0..3u32 {
                let sum = add(
                    mul(splat(scale), get_vec(e, a[2] + 0x10 * column)),
                    get_vec(e, a[0] + 0x10 * column),
                );
                put_vec(e, a[0] + 0x10 * column, sum);
            }
            Ret::default()
        });
        e.register(MATRIX3_DIAGONALIZE, |e, a| {
            let diagonal = [
                e.mem.f32(a[0]),
                e.mem.f32(a[0] + 0x14),
                e.mem.f32(a[0] + 0x28),
                0.0,
            ];
            put_vec(e, a[2], diagonal);
            for column in 0..3u32 {
                let mut identity = [0.0; 4];
                identity[column as usize] = 1.0;
                put_vec(e, a[1] + 0x10 * column, identity);
            }
            Ret::default()
        });

        e.register(MATRIX4_MUL_ASSIGN, |e, a| {
            let this = [0u32, 0x10, 0x20, 0x30].map(|offset| get_vec(e, a[0] + offset));
            let other = [0u32, 0x10, 0x20, 0x30].map(|offset| get_vec(e, a[1] + offset));
            for (row, values) in other.iter().enumerate() {
                let mut product = [0.0f32; 4];
                for (column, value) in product.iter_mut().enumerate() {
                    *value = (0..4).map(|k| values[k] * this[k][column]).sum();
                }
                put_vec(e, a[0] + 0x10 * row as u32, product);
            }
            Ret::default()
        });
        e.register(MATRIX3_CHANGE_BASIS, |_, _| Ret::default());
        e.register(ROTATION_RENORMALIZE, |_, _| Ret::default());
        e.register_double(ROTATION_SET, |e, a| {
            for column in 0..3u32 {
                let mut identity = [0.0; 4];
                identity[column as usize] = 1.0;
                put_vec(e, a[0] + 0x10 * column, identity);
            }
            Ret::default()
        });
    }
    fn install_support_points(e: &mut Engine) {
        type Points = Rc<RefCell<Vec<[f32; 4]>>>;
        let points: Points = Rc::new(RefCell::new(Vec::new()));
        let built = Rc::clone(&points);
        e.register_double(SUPPORT_BUILD, move |e, a| {
            let size = e.mem.u32(a[0] + 4);
            let data = e.mem.u32(a[0]);
            *built.borrow_mut() = (0..size)
                .map(|index| get_vec(e, data + 16 * index))
                .collect();
            e.mem.set_u32(a[1] + 4, 1);
            Ret::default()
        });
        e.register_double(SUPPORT_QUERY, move |e, a| {
            let direction = get_vec(e, a[1]);
            let dot =
                |p: &[f32; 4]| p[0] * direction[0] + p[1] * direction[1] + p[2] * direction[2];
            let mut best = points.borrow()[0];
            for point in points.borrow().iter() {
                if dot(point) > dot(&best) {
                    best = *point;
                }
            }
            put_vec(e, a[2], best);
            Ret::default()
        });
    }
    const PROFILE_STREAM_AT: u32 = 0x0129_0000;
    fn get_vec(e: &Engine, at: u32) -> [f32; 4] {
        load_vec(e, at)
    }
    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    pub(crate) fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
        std::array::from_fn(|lane| f(a[lane], b[lane]))
    }
    fn strided_points(e: &mut Engine, points: &[[f32; 3]], stride: u32) -> u32 {
        let data = e.mem.alloc(stride * points.len() as u32 + 16);
        for (index, p) in points.iter().enumerate() {
            let at = data + stride * index as u32;
            for (lane, value) in p.iter().enumerate() {
                e.mem.set_f32(at + 4 * lane as u32, *value);
            }
        }
        let source = e.mem.alloc(0x10);
        e.mem.set_u32(source, data);
        e.mem.set_i32(source + 4, points.len() as i32);
        e.mem.set_u32(source + 8, stride);
        source
    }
    fn new_pool(e: &mut Engine) -> u32 {
        let pool = e.mem.alloc(0x14);
        e.mem.set_u32(pool + 8, 0x8000_0000);
        pool
    }
    fn pool_block(e: &Engine, pool: u32, index: u32) -> u32 {
        e.mem.u32(e.mem.u32(pool) + 4 * index)
    }
    #[test]
    fn nearest_and_farthest_vertex_searches() {
        Diff::new(entry!(
            0x00d7_5cb0,
            agent_ops::hkgpconvexhull::nearest_and_farthest_vertex_searches(
                Ptr<HkgpConvexHull>,
                u32,
                Ptr,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_u32(SEARCH_START_NEAREST, 0x7f7f_ffff);
            let (hull, imp) = hull_with_impl(e);
            vertex_list(
                e,
                imp,
                &[
                    [10.0, 0.0, 0.0, 1.0],
                    [1.0, 1.0, 0.0, 2.0],
                    [-5.0, 0.0, 0.0, 3.0],
                ],
            );
            let query = e.mem.alloc(0x10);
            let out = e.mem.alloc(0x10);
            put_vec(e, query, [0.0, 0.0, 0.0, 9.0]);
            args![hull, 0u32, query, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn nearest_and_farthest_vertex_searches_ov2() {
        Diff::new(entry!(
            0x00d7_5e30,
            agent_ops::hkgpconvexhull::nearest_and_farthest_vertex_searches_ov2(
                Ptr<HkgpConvexHull>,
                u32,
                Ptr,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_u32(SEARCH_START_NEAREST, 0x7f7f_ffff);
            let (hull, imp) = hull_with_impl(e);
            vertex_list(
                e,
                imp,
                &[
                    [10.0, 0.0, 0.0, 1.0],
                    [1.0, 1.0, 0.0, 2.0],
                    [-5.0, 0.0, 0.0, 3.0],
                ],
            );
            let query = e.mem.alloc(0x10);
            let out = e.mem.alloc(0x10);
            put_vec(e, query, [0.0, 0.0, 0.0, 9.0]);
            e.call(0x00d7_5cb0, &args![hull, 0u32, query, out]);

            args![hull, 0u32, query, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkgp_convex_hull_build_ov2() {
        Diff::new(entry!(
            0x00d7_7200,
            agent_ops::hkgpconvexhull::hkgp_convex_hull_build_ov2(
                Ptr<HkgpConvexHull>,
                Ptr,
                Ptr,
            ) -> i32
        ))
        .goes_by_address(&[0x00d7_71c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _log = install_bench(e);
            e.mem.set_f32(ZERO_F32, 0.0);

            let (hull, _imp) = fresh_hull(e);
            let config = config_words(e, 0, 1);
            let aligned = aligned_points(e, &CUBE);
            let source = e.mem.alloc(0x10);
            e.mem.set_u32(source, aligned);
            e.mem.set_i32(source + 4, 8);
            e.mem.set_u32(source + 8, 0x10);
            args![hull, source, config].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn builds_a_strided_array_in_the_given_plane() {
        Diff::new(entry!(
            0x00d7_7380,
            agent_ops::hkgpconvexhull::builds_a_strided_array_in_the_given_plane(
                Ptr<HkgpConvexHull>,
                Ptr,
                Ptr,
                Ptr,
            )
                -> i32
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0, 0x00d7_7320])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _log = install_bench(e);
            e.mem.set_f32(ZERO_F32, 0.0);

            let (hull, _imp) = fresh_hull(e);
            let config = config_words(e, 0, 1);
            let normal = e.mem.alloc(0x10);
            put_vec(e, normal, [0.0, 0.0, 1.0, 0.0]);
            let source = strided_points(e, &CUBE[..4], 12);
            args![hull, source, normal, config].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn list_allocation_copies_and_links_vertices_and_triangles() {
        Diff::new(entry!(0x00d7_ef20, agent_ops::hkgpconvexhull::list_allocation_copies_and_links_vertices_and_triangles(Ptr, Ptr) -> u32)).goes_by_address(&[0x00d7_c2a0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let _log = install_bench(e);
        e.mem.set_f32(ZERO_F32, 0.0);


        let list = new_pool(e);
        let vertex = e.mem.alloc(0x40);
        for word in 0..10u32 {
            e.mem.set_u32(vertex + 0x10 + 4 * word, 0x100 + word);
        }

        e.mem.set_u32(vertex + 0x2c, 0x7f80_0001);
args![list, vertex].to_vec()
}).run().assert_same();
    }

    #[test]
    fn list_allocation_copies_and_links_vertices_and_triangles_ov2() {
        Diff::new(entry!(0x00d7_efc0, agent_ops::hkgpconvexhull::list_allocation_copies_and_links_vertices_and_triangles_ov2(Ptr, Ptr) -> u32)).goes_by_address(&[0x00d7_c340]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let _log = install_bench(e);
        e.mem.set_f32(ZERO_F32, 0.0);


        let list = new_pool(e);
        let vertex = e.mem.alloc(0x40);
        for word in 0..10u32 {
            e.mem.set_u32(vertex + 0x10 + 4 * word, 0x100 + word);
        }

        e.mem.set_u32(vertex + 0x2c, 0x7f80_0001);
        let _first = e.call(0x00d7_ef20, &args![list, vertex]).u32();
        let _block = pool_block(e, list, 0);








        let _second = e.call(0x00d7_ef20, &args![list, vertex]).u32();

        let list = new_pool(e);
        let triangle = e.mem.alloc(0x50);
        for word in 0..16u32 {
            e.mem.set_u32(triangle + 8 + 4 * word, 0x200 + word);
        }
args![list, triangle].to_vec()
}).run().assert_same();
    }
}

mod hkpsimplecollisionresponse {
    const ZERO_F32: u32 = 0x0101_1d78;
    const THREE_F32: u32 = 0x0101_7718;
    const HALF_F32: u32 = 0x0101_6248;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::agent_ops;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;
    const COLLIDE: u32 = 0x00df_5f80;
    const INIT_INFO: u32 = 0x00df_5950;
    const MATRIX_SET_MUL: u32 = 0x00cd_55b0;
    const MATRIX_TRANSPOSE: u32 = 0x00cd_4b60;
    const UNIT_VECTOR: u32 = 0x010e_c7f0;
    const HANDLER_FIRST_DOUBLE: u32 = 0x0900_7001;
    const HANDLER_SECOND_DOUBLE: u32 = 0x0900_7002;
    const HANDLER_VTABLE: u32 = 0x0900_7100;
    fn object(e: &mut Engine, size: u32, vtable_at: u32) -> u32 {
        let block = e.mem.alloc(size);
        e.mem.set_u32(block, vtable_at);
        block
    }
    fn record(e: &mut Engine, vectors: [[f32; 4]; 4]) -> u32 {
        let block = e.mem.alloc(0x80);
        for (index, vector) in vectors.into_iter().enumerate() {
            store_vec(e, block + 0x10 * (index as u32 + 1), vector);
        }
        store_vec(e, block + 0x50, [1.0, 2.0, 3.0, 4.0]);
        store_vec(e, block + 0x60, [5.0, 6.0, 7.0, 8.0]);
        store_vec(e, block + 0x70, [9.0, 10.0, 11.0, 12.0]);
        block
    }
    fn recorder(
        e: &mut Engine,
        addr: u32,
        spans: &'static [Span],
        act: impl Fn(&mut Engine, &[u32]) -> Ret + 'static,
    ) -> WordLog {
        let log: WordLog = Rc::new(RefCell::new(Vec::new()));
        let kept = Rc::clone(&log);
        e.register_double(addr, move |e, a| {
            let mut entry = a.to_vec();
            for &(index, count) in spans {
                entry.extend(words(e, a[index], count));
            }
            kept.borrow_mut().push(entry);
            act(e, a)
        });
        log
    }
    fn vtable(e: &mut Engine, at: u32, entries: &[(u32, u32)]) {
        let mut slots = vec![0u32; 0x12];
        for &(offset, target) in entries {
            slots[(offset / 4) as usize] = target;
        }
        e.put_vtable(at, &slots);
    }
    type Span = (usize, u32);
    type WordLog = Rc<RefCell<Vec<Vec<u32>>>>;
    fn words(e: &Engine, addr: u32, count: u32) -> Vec<u32> {
        (0..count).map(|word| e.mem.u32(addr + 4 * word)).collect()
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    const GET_POINT_VELOCITY: u32 = 0x00df_5e80;
    const BODY_FILL_DOUBLE: u32 = 0x0900_7010;
    const BODY_FIRST_DOUBLE: u32 = 0x0900_7011;
    const BODY_SECOND_DOUBLE: u32 = 0x0900_7012;
    const BODY_VTABLE: u32 = 0x0900_7200;
    #[test]
    fn hk_simple_collision_response_solve_single_contact2() {
        Diff::new(entry!(0x00d9_ee50, agent_ops::hkpsimplecollisionresponse::hk_simple_collision_response_solve_single_contact2(u32, u32, u32, u32, u32, u32, u32, u32))).goes_by_address(&[0x00cd_4b60,0x00cd_55b0,0x00df_5950,0x00df_5f80]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        e.mem.set_f32(ZERO_F32, 0.0);
        e.mem.set_f32(THREE_F32, 3.0);
        e.mem.set_f32(HALF_F32, 0.5);
        store_vec(e, UNIT_VECTOR, [1.0; 4]);

        e.register_double(MATRIX_TRANSPOSE, |e, a| {
            e.mem.set_f32(a[0], 7.0);
            Ret::default()
        });
        let _set_mul = recorder(e, MATRIX_SET_MUL, &[(1, 12)], |e, a| {
            e.mem.set_f32(a[0], 11.0);
            Ret::default()
        });
        let _first = recorder(
            e,
            HANDLER_FIRST_DOUBLE,
            &[(2, 24), (3, 8), (4, 24), (5, 8)],
            |e, a| {
                store_vec(e, a[3], [1.0, 2.0, 3.0, 4.0]);
                store_vec(e, a[3] + 0x10, [5.0, 6.0, 7.0, 8.0]);
                store_vec(e, a[5], [9.0, 10.0, 11.0, 12.0]);
                store_vec(e, a[5] + 0x10, [13.0, 14.0, 15.0, 16.0]);
                Ret::default()
            },
        );
        let _init = recorder(e, INIT_INFO, &[(2, 12)], |_, _| Ret::default());
        let _collide = recorder(e, COLLIDE, &[(2, 8), (3, 8)], |_, _| Ret {
            st0: 0.25,
            ..Ret::default()
        });
        let _second = recorder(e, HANDLER_SECOND_DOUBLE, &[], |_, _| Ret::default());
        vtable(
            e,
            HANDLER_VTABLE,
            &[(0x40, HANDLER_FIRST_DOUBLE), (0x44, HANDLER_SECOND_DOUBLE)],
        );
        let handler = object(e, 8, HANDLER_VTABLE);
        let contact = e.mem.alloc(0x20);
        store_vec(e, contact, [1.0, 2.0, 3.0, 0.0]);
        store_vec(e, contact + 0x10, [0.6, 0.0, 0.8, 0.0]);
        let body_a = e.mem.alloc(0x200);
        let body_b = e.mem.alloc(0x200);
        e.mem.set_u8(body_b + 0xe8, 5);
        let record_a = record(
            e,
            [
                [0.5; 4],
                [2.0, 3.0, 4.0, 0.0],
                [2.0, 3.0, 4.0, 0.0],
                [0.25, 0.5, 0.75, 0.0],
            ],
        );
        let record_b = record(
            e,
            [
                [0.25; 4],
                [1.0, 0.0, 0.0, 0.0],
                [1.0, 1.0, 1.0, 0.0],
                [1.0, 1.0, 1.0, 0.0],
            ],
        );
        let out = e.mem.alloc(4);
        let params = 0x1111_0000u32;
args![handler, contact, params, body_a, body_b, record_a, record_b, out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_simple_collision_response_solve_single_contact() {
        Diff::new(entry!(0x00d9_f250, agent_ops::hkpsimplecollisionresponse::hk_simple_collision_response_solve_single_contact(u32, f32, u32, u32, u32, u32, u32))).goes_by_address(&[0x00df_5950,0x00df_5f80,0x00df_5e80]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        e.mem.set_f32(ZERO_F32, 0.0);
        e.mem.set_f32(THREE_F32, 3.0);
        e.mem.set_f32(HALF_F32, 0.5);
        store_vec(e, UNIT_VECTOR, [1.0; 4]);

        let _fill = recorder(e, BODY_FILL_DOUBLE, &[], |e, a| {
            e.mem.set_f32(a[1], 33.0);
            Ret::default()
        });
        let _body_first = recorder(e, BODY_FIRST_DOUBLE, &[(1, 4)], |_, _| Ret::default());
        let _body_second = recorder(e, BODY_SECOND_DOUBLE, &[(1, 4)], |_, _| Ret::default());
        vtable(
            e,
            BODY_VTABLE,
            &[
                (0x28, BODY_FILL_DOUBLE),
                (0x40, BODY_FIRST_DOUBLE),
                (0x44, BODY_SECOND_DOUBLE),
            ],
        );
        vtable(
            e,
            HANDLER_VTABLE,
            &[(0x38, HANDLER_FIRST_DOUBLE), (0x3c, HANDLER_SECOND_DOUBLE)],
        );
        let _first = recorder(
            e,
            HANDLER_FIRST_DOUBLE,
            &[(2, 24), (3, 8), (4, 24), (5, 8)],
            |_, _| Ret::default(),
        );
        let _init = recorder(e, INIT_INFO, &[(2, 12)], |_, _| Ret::default());
        let _collide = recorder(e, COLLIDE, &[], |_, _| Ret {
            st0: 0.125,
            ..Ret::default()
        });
        let _second = recorder(e, HANDLER_SECOND_DOUBLE, &[], |e, a| {
            store_vec(e, a[4], [1.0, 2.0, 3.0, 4.0]);
            store_vec(e, a[4] + 0x10, [5.0, 6.0, 7.0, 8.0]);
            store_vec(e, a[6], [9.0, 10.0, 11.0, 12.0]);
            store_vec(e, a[6] + 0x10, [13.0, 14.0, 15.0, 16.0]);
            Ret::default()
        });
        let velocity_calls = Rc::new(Cell::new(0u32));
        let counted = Rc::clone(&velocity_calls);
        let _velocity = recorder(
            e,
            GET_POINT_VELOCITY,
            &[(1, 8), (2, 8)],
            move |e, a| {
                e.mem.set_f32(a[3], 3.5 + counted.get() as f32);
                counted.set(counted.get() + 1);
                Ret::default()
            },
        );
        let handler = object(e, 8, HANDLER_VTABLE);
        let contact = e.mem.alloc(0x20);
        store_vec(e, contact, [10.0, 20.0, 30.0, 0.0]);
        store_vec(e, contact + 0x10, [0.8, 0.6, 0.0, 0.0]);
        let body_a = object(e, 0x100, BODY_VTABLE);
        let body_b = object(e, 0x100, BODY_VTABLE);
        e.mem.set_u8(body_b + 8, 5);
        let setup = [
            (body_a, [1.0, 2.0, 3.0], [3.0, 2.0, 1.0], 1.0, 1.0),
            (body_b, [0.0, 0.0, 0.0], [2.0, 2.0, 2.0], 0.5, 0.5),
        ];
        for (body, from, to, stamp, scale) in setup {
            store_vec(e, body + 0x50, [from[0], from[1], from[2], 0.0]);
            store_vec(e, body + 0x60, [to[0], to[1], to[2], 0.0]);
            e.mem.set_f32(body + 0x5c, stamp);
            e.mem.set_f32(body + 0x6c, scale);
        }
        store_vec(e, body_a + 0xa0, [0.5, 1.0, 1.5, 0.0]);
        store_vec(e, body_b + 0xa0, [4.0, 4.0, 4.0, 0.0]);
        store_vec(e, body_a + 0xc0, [7.0, 8.0, 9.0, 0.0]);
        store_vec(e, body_b + 0xc0, [1.0, 1.0, 1.0, 0.0]);
        store_vec(e, body_a + 0xd0, [10.0, 11.0, 12.0, 13.0]);
        store_vec(e, body_a + 0xe0, [14.0, 15.0, 16.0, 17.0]);
        store_vec(e, body_b + 0xd0, [18.0, 19.0, 20.0, 21.0]);
        store_vec(e, body_b + 0xe0, [22.0, 23.0, 24.0, 25.0]);
        let out = e.mem.alloc(12);
        let params = 0x2222_0000u32;
args![contact, 1.5f32, params, body_a, body_b, handler, out].to_vec()
}).run().assert_same();
    }
}

mod hkpackfilewriter {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::agent_ops;
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::rc::Rc;
    const CLASS_GET_NAME: u32 = 0x00d4_6d40;
    const CLASS_GET_PARENT: u32 = 0x00d4_6d50;
    const CLASS_GET_SIGNATURE: u32 = 0x00d4_7690;
    const CLASS_HAS_VTABLE: u32 = 0x00d4_70f0;
    const MAP_FIND_KEY: u32 = 0x00cb_18f0;
    const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;
    const MAP_INSERT: u32 = 0x00cb_1870;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const NAME_HK_CLASS: u32 = 0x010d_66fc;
    const NAME_HK_CLASS_ENUM: u32 = 0x010d_6640;
    const STRING_COMPARE: u32 = 0x00cb_0fa0;
    const STRING_MAP_GET_WITH_DEFAULT: u32 = 0x00d8_7800;
    const STRING_MAP_INSERT: u32 = 0x00d8_74d0;
    const STRING_MAP_LOOKUP: u32 = 0x00d8_7650;
    fn class(e: &mut Engine, name: &str, parent: u32, signature: u32) -> u32 {
        let name = string(e, name);
        let at = e.mem.alloc(0x10);
        e.mem.set_u32(at, name);
        e.mem.set_u32(at + 4, parent);
        e.mem.set_u32(at + 8, signature);
        at
    }
    fn install_allocator(e: &mut Engine) -> u32 {
        e.register_double(FREE_BLOCK_DOUBLE, |_, _| Ret::default());
        e.register_double(FREE_DATA_DOUBLE, |_, _| Ret::default());
        let table = e.mem.alloc(0x40);
        e.mem.set_u32(table + 8, FREE_BLOCK_DOUBLE);
        e.mem.set_u32(table + 0x10, FREE_DATA_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, table);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        allocator
    }
    fn install_classes(e: &mut Engine) {
        e.register_double(CLASS_GET_NAME, |e, a| Ret {
            eax: e.mem.u32(a[0]),
            ..Ret::default()
        });
        e.register_double(CLASS_GET_PARENT, |e, a| Ret {
            eax: e.mem.u32(a[0] + 4),
            ..Ret::default()
        });
        e.register_double(CLASS_GET_SIGNATURE, |e, a| Ret {
            eax: e.mem.u32(a[0] + 8),
            ..Ret::default()
        });
        e.register_double(CLASS_HAS_VTABLE, |e, a| {
            e.mem.set_u8(a[1], (a[0] & 1) as u8);
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
        e.register_double(STRING_COMPARE, |e, a| {
            let (left, right) = (e.mem.cstr(a[0]), e.mem.cstr(a[1]));
            Ret {
                eax: match left.cmp(&right) {
                    std::cmp::Ordering::Less => 0xffff_ffff,
                    std::cmp::Ordering::Equal => 0,
                    std::cmp::Ordering::Greater => 1,
                },
                ..Ret::default()
            }
        });
        e.mem.set_cstr(NAME_HK_CLASS, b"hkClass");
        e.mem.set_cstr(NAME_HK_CLASS_ENUM, b"hkClassEnum");
    }
    fn install_maps(e: &mut Engine) -> Store {
        let store: Store = Rc::default();
        let inserts = Rc::clone(&store);
        e.register_double(MAP_INSERT, move |_, a| {
            inserts.borrow_mut().insert((a[0], a[2]), a[3]);
            Ret::default()
        });
        let gets = Rc::clone(&store);
        e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| Ret {
            eax: gets.borrow().get(&(a[0], a[1])).copied().unwrap_or(a[2]),
            ..Ret::default()
        });
        let finds = Rc::clone(&store);
        e.register_double(MAP_FIND_KEY, move |e, a| {
            let present = finds.borrow().contains_key(&(a[0], a[1]));
            Ret {
                eax: if present { 0 } else { e.mem.u32(a[0] + 8) + 1 },
                ..Ret::default()
            }
        });
        let string_inserts = Rc::clone(&store);
        e.register_double(STRING_MAP_INSERT, move |_, a| {
            string_inserts.borrow_mut().insert((a[0], a[1]), a[2]);
            Ret::default()
        });
        let string_gets = Rc::clone(&store);
        e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |_, a| Ret {
            eax: string_gets
                .borrow()
                .get(&(a[0], a[1]))
                .copied()
                .unwrap_or(a[2]),
            ..Ret::default()
        });
        let lookups = Rc::clone(&store);
        e.register_double(STRING_MAP_LOOKUP, move |e, a| {
            let value = lookups.borrow().get(&(a[0], a[1])).copied();
            if let Some(value) = value {
                e.mem.set_u32(a[2], value);
            }
            Ret {
                eax: u32::from(value.is_none()),
                ..Ret::default()
            }
        });
        store
    }
    fn metadata_classes(e: &mut Engine) -> (u32, u32, u32) {
        let plain = class(e, "Foo", 0, 0);
        let hk_class = class(e, "hkClass", 0, 0);
        let hk_enum = class(e, "hkClassEnum", 0, 0);
        (plain, hk_class, hk_enum)
    }
    fn writer(e: &mut Engine) -> u32 {
        let this = e.mem.alloc(0xd0);
        e.mem.set_u32(this + 0x1c, 7);
        e.mem.set_u32(this + 0xa4, 7);
        this
    }
    const FREE_BLOCK_DOUBLE: u32 = 0x0900_0012;
    const FREE_DATA_DOUBLE: u32 = 0x0900_0013;
    type Store = Rc<RefCell<HashMap<(u32, u32), u32>>>;
    fn string(e: &mut Engine, text: &str) -> u32 {
        let at = e.mem.alloc(text.len() as u32 + 1);
        e.mem.set_cstr(at, text.as_bytes());
        at
    }
    const STRING_DUPLICATE: u32 = 0x00cb_1410;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    fn section_fixture(e: &mut Engine) -> (u32, Store, [u32; 3]) {
        install_allocator(e);
        install_classes(e);
        install_reserve_more(e);
        let store = install_maps(e);
        let this = writer(e);
        e.register_double(STRING_DUPLICATE, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        let root = class(e, "Root", 0, 0);
        let middle = class(e, "Middle", root, 0);
        let leaf = class(e, "Leaf", middle, 0);
        (this, store, [leaf, middle, root])
    }
    fn install_reserve_more(e: &mut Engine) {
        e.register_double(ARRAY_RESERVE_MORE, |e, a| {
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK) * 2 + 2;
            let block = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for offset in 0..size * element {
                let byte = e.mem.u8(old + offset);
                e.mem.set_u8(block + offset, byte);
            }
            e.mem.set_u32(array, block);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
    }
    const CLASS_OBJECT_C: u32 = 0x0126_cae8;
    const ERROR_REPORTER_GLOBAL: u32 = 0x0126_8360;
    const OFFSET_STREAM_WRITER_CONSTRUCT: u32 = 0x00e0_2ef0;
    const PLATFORM_WRITER_CONSTRUCT: u32 = 0x00e0_2bb0;
    const PLATFORM_WRITER_DESTRUCT: u32 = 0x00e0_2c70;
    const PLATFORM_WRITE_OBJECT: u32 = 0x00e0_2a80;
    const RELOCATION_INFO_CONSTRUCT: u32 = 0x00db_d870;
    const RELOCATION_INFO_DESTRUCT: u32 = 0x00e0_28e0;
    const STRUCTURE_LAYOUT_CONSTRUCT: u32 = 0x00dc_1670;
    const TEXT_BUILDER_APPEND: u32 = 0x00cc_01c0;
    const TEXT_BUILDER_CONSTRUCT: u32 = 0x00cb_1600;
    const TEXT_BUILDER_DESTRUCT: u32 = 0x00cc_00e0;
    const TYPES_TAG_POINTER: u32 = 0x011b_7aec;
    fn add_object_writer(e: &mut Engine, store: &Store) -> u32 {
        let this = writer(e);
        store
            .borrow_mut()
            .insert((this + 0x14, CLASS_OBJECT_C), 0xffff_ffff);
        this
    }
    fn install_add_object(e: &mut Engine) -> (u32, Store) {
        let allocator = install_allocator(e);
        install_classes(e);
        install_reserve_more(e);
        install_reporter(e, 0);
        let store = install_maps(e);
        for address in [
            RELOCATION_INFO_CONSTRUCT,
            RELOCATION_INFO_DESTRUCT,
            STRUCTURE_LAYOUT_CONSTRUCT,
            PLATFORM_WRITER_CONSTRUCT,
            OFFSET_STREAM_WRITER_CONSTRUCT,
            PLATFORM_WRITE_OBJECT,
            PLATFORM_WRITER_DESTRUCT,
        ] {
            e.register_double(address, |_, _| Ret::default());
        }
        e.register_double(STRING_DUPLICATE, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });

        let name = string(e, "ClassObject");
        e.mem.set_u32(CLASS_OBJECT_C, name);
        e.mem.set_u32(TYPES_TAG_POINTER, 0x7777);
        (allocator, store)
    }
    fn install_reporter(e: &mut Engine, result: u32) {
        e.register_double(REPORT_DOUBLE, move |_, _| Ret {
            eax: result,
            ..Ret::default()
        });
        let table = e.mem.alloc(0x20);
        e.mem.set_u32(table + 0xc, REPORT_DOUBLE);
        let reporter = e.mem.alloc(0x10);
        e.mem.set_u32(reporter, table);
        e.mem.set_u32(ERROR_REPORTER_GLOBAL, reporter);
        e.register_double(TEXT_BUILDER_CONSTRUCT, |_, _| Ret::default());
        e.register_double(TEXT_BUILDER_APPEND, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        e.register_double(TEXT_BUILDER_DESTRUCT, |_, _| Ret::default());
    }
    const REPORT_DOUBLE: u32 = 0x0900_0020;
    #[test]
    fn hkp_packfile_writer_not_duplicate_meta_data() {
        Diff::new(entry!(0x00db_db70, agent_ops::hkpackfilewriter::hkp_packfile_writer_not_duplicate_meta_data(Ptr, u32, u32) -> u32)).goes_by_address(&[0x00d4_6d40,0x00cb_0fa0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);



        install_classes(e);
        let _store = install_maps(e);
        install_allocator(e);
        let this = writer(e);
        let (plain, _, _) = metadata_classes(e);
        let object = class(e, "Bar", 0, 0);
args![this, object, plain].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_packfile_writer_section_tag_to_index() {
        Diff::new(entry!(0x00db_dd40, agent_ops::hkpackfilewriter::hkp_packfile_writer_section_tag_to_index(Ptr, u32) -> u32)).goes_by_address(&[0x00d8_7650]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);



        install_allocator(e);
        let store = install_maps(e);
        let this = writer(e);
        store.borrow_mut().insert((this + 0x70, 0x900), 3);
        e.register_double(STRING_DUPLICATE, |_, _| Ret::default());
args![this, 0x900u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_packfile_writer_add_pending_write() {
        Diff::new(entry!(
            0x00db_de40,
            agent_ops::hkpackfilewriter::hkp_packfile_writer_add_pending_write(
                Ptr, u32, u32, u32, u32, u32
            )
        ))
        .goes_by_address(&[0x00db_ddc0, 0x00c8_5750, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (this, store, [leaf, _, _]) = section_fixture(e);
            store.borrow_mut().insert((this + 0x9c, 0x500), 8);
            args![this, 0x10u32, 0x20u32, 0x500u32, leaf, 0x900u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_packfile_writer_add_object() {
        Diff::new(entry!(
            0x00db_e150,
            agent_ops::hkpackfilewriter::hkp_packfile_writer_add_object(
                Ptr, u32, u32, u32, u32, u32
            )
        ))
        .goes_by_address(&[0x00cb_18f0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (_, store) = install_add_object(e);
            let this = add_object_writer(e, &store);
            store.borrow_mut().insert((this + 0x14, 0x500), 1);
            args![this, 0x500u32, 0x1000u32, 0u32, 0u32, 0x900u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkbinarytagfilewriter {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::agent_ops;
    use engine_typed::havok::agent_ops::layouts::TagfileWriter;
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::rc::Rc;
    const ARCHIVE_CONSTRUCT: u32 = 0x00d6_0830;
    const ARCHIVE_DESTRUCT: u32 = 0x00d6_0590;
    const ARRAY_GROW: u32 = 0x00c9_0940;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const ARRAY_VALUE_AS_ARRAY: u32 = 0x00db_acd0;
    const ARRAY_VALUE_AS_INT: u32 = 0x00db_ac90;
    const ARRAY_VALUE_AS_OBJECT: u32 = 0x00db_aca0;
    const ARRAY_VALUE_AS_REAL: u32 = 0x00db_ac80;
    const ARRAY_VALUE_AS_STRING: u32 = 0x00db_ac70;
    const ARRAY_VALUE_AS_VEC: u32 = 0x00db_ac50;
    const ARRAY_VALUE_GET_TYPE: u32 = 0x00db_ac40;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const DATA_ARRAY_DESTRUCT: u32 = 0x00db_ab70;
    const DATA_ARRAY_ELEMENT: u32 = 0x00db_ab90;
    const DATA_ARRAY_ELEMENT_OV2: u32 = 0x00db_abb0;
    const DATA_ARRAY_GET_CLASS: u32 = 0x00db_ac20;
    const DATA_ARRAY_GET_SIZE: u32 = 0x00db_ac00;
    const DATA_ARRAY_GET_TYPE: u32 = 0x00db_ac10;
    const DATA_ARRAY_SWIZZLE_OBJECT_MEMBER: u32 = 0x00db_aea0;
    const DATA_CLASS_CONSTRUCT: u32 = 0x00db_a650;
    const DATA_CLASS_DESTRUCT: u32 = 0x00db_a660;
    const DATA_CLASS_GET_ALL_DECLARED_MEMBER_INFO: u32 = 0x00db_af10;
    const DATA_CLASS_GET_ALL_MEMBER_INFO: u32 = 0x00db_aed0;
    const DATA_CLASS_GET_NAME: u32 = 0x00db_a680;
    const DATA_CLASS_GET_NUM_DECLARED_MEMBERS: u32 = 0x00db_a6f0;
    const DATA_CLASS_GET_NUM_MEMBERS: u32 = 0x00db_a730;
    const DATA_CLASS_GET_PARENT: u32 = 0x00db_a6a0;
    const DATA_CLASS_GET_VERSION: u32 = 0x00db_a690;
    const DATA_CLASS_MEMBER_AT: u32 = 0x00db_a720;
    const DATA_CLASS_MEMBER_INDEX: u32 = 0x00db_a740;
    const DATA_OBJECT_CONSTRUCT: u32 = 0x00db_a760;
    const DATA_OBJECT_CONSTRUCT_COPY: u32 = 0x00db_a780;
    const DATA_OBJECT_DESTRUCT: u32 = 0x00db_a7f0;
    const DATA_OBJECT_GET_CLASS: u32 = 0x00db_a850;
    const DATA_OBJECT_GET_HANDLE: u32 = 0x00db_a810;
    const DATA_OBJECT_IS_NULL: u32 = 0x00db_a980;
    const DATA_OBJECT_ITERATOR_IS_VALID: u32 = 0x00db_a8c0;
    const DATA_OBJECT_ITERATOR_MEMBER: u32 = 0x00db_a8e0;
    const DATA_OBJECT_ITERATOR_NEXT: u32 = 0x00db_a8d0;
    const DATA_OBJECT_ITERATOR_START: u32 = 0x00db_a8b0;
    const DATA_OBJECT_ITERATOR_VALUE: u32 = 0x00db_a8f0;
    const DATA_OBJECT_MEMBER_VALUE: u32 = 0x00db_a890;
    const DEFAULT_OBJECT_RECORD: u32 = 0x010d_6848;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEM_SET: u32 = 0x00ec_61c0;
    const OBJECT_VALUE_AS_ARRAY: u32 = 0x00db_afb0;
    const OBJECT_VALUE_AS_INT: u32 = 0x00db_a990;
    const OBJECT_VALUE_AS_OBJECT: u32 = 0x00db_a9d0;
    const OBJECT_VALUE_AS_REAL: u32 = 0x00db_aa00;
    const OBJECT_VALUE_AS_STRING: u32 = 0x00db_a9c0;
    const OBJECT_VALUE_AS_VEC: u32 = 0x00db_a9a0;
    const OBJECT_VALUE_GET_TYPE: u32 = 0x00db_a920;
    const STRING_LENGTH: u32 = 0x00cb_10d0;
    const STRING_MAP_CONSTRUCT: u32 = 0x00d8_7790;
    const STRING_MAP_DESTRUCT: u32 = 0x00d8_77d0;
    const STRING_MAP_GET_WITH_DEFAULT: u32 = 0x00d8_7800;
    const STRING_MAP_INSERT: u32 = 0x00d8_74d0;
    const WRITE_32: u32 = 0x00d6_0940;
    const WRITE_ARRAY_FLOAT_32: u32 = 0x00d6_0b00;
    const WRITE_BYTE: u32 = 0x00d6_05d0;
    const WRITE_FLOAT_32: u32 = 0x00d6_09c0;
    const WRITE_RAW: u32 = 0x00d6_07b0;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Fixture<'a> {
        e: &'a mut Engine,
        model: Shared<Model>,
        writer: u32,
        stream: Shared<Vec<u8>>,
    }
    #[derive(Clone)]
    #[allow(dead_code)] // The reader doubles also handle fields outside this fixture.
    enum Val {
        Int(i32),
        Real(f32),
        Text(u32),
        Object(u32),
        Array(u32),
        /// A pointer to four floats in game memory.
        Vector(u32),
    }
    #[derive(Default)]
    struct Model {
        classes: Vec<ClassModel>,
        objects: Vec<ObjectModel>,
        arrays: Vec<ArrayModel>,
    }
    type Shared<T> = Rc<RefCell<T>>;
    fn install_archive(e: &mut Engine) -> Shared<Vec<u8>> {
        let stream = Rc::new(RefCell::new(Vec::new()));
        let bytes = Rc::clone(&stream);
        e.register_double(WRITE_BYTE, move |_, a| {
            bytes.borrow_mut().push(a[1] as u8);
            Ret::default()
        });
        let raw = Rc::clone(&stream);
        e.register_double(WRITE_RAW, move |e, a| {
            let block = e.mem.bytes(a[1], a[2]);
            raw.borrow_mut().extend(block);
            Ret::default()
        });
        let words = Rc::clone(&stream);
        e.register_double(WRITE_32, move |_, a| {
            words.borrow_mut().extend(a[1].to_le_bytes());
            Ret::default()
        });
        let floats = Rc::clone(&stream);
        e.register_double(WRITE_FLOAT_32, move |_, a| {
            floats.borrow_mut().extend(a[1].to_le_bytes());
            Ret::default()
        });
        let float_array = Rc::clone(&stream);
        e.register_double(WRITE_ARRAY_FLOAT_32, move |e, a| {
            for n in 0..a[2] {
                let bits = e.mem.u32(a[1] + 4 * n);
                float_array.borrow_mut().extend(bits.to_le_bytes());
            }
            Ret::default()
        });
        stream
    }
    fn install_arrays(e: &mut Engine) {
        e.register(ARRAY_RESERVE, |e, a| {
            reallocate(e, a[1], a[2], a[3]);
            Ret::default()
        });
        e.register(ARRAY_GROW, |e, a| {
            let capacity = (e.mem.u32(a[1] + 8) & CAPACITY_MASK) * 2;
            reallocate(e, a[1], capacity.max(4), a[2]);
            Ret::default()
        });
        e.register(MEM_SET, |e, a| {
            let zeroes = vec![a[1] as u8; a[2] as usize];
            e.mem.write(a[0], &zeroes);
            Ret::default()
        });
    }
    fn install_model(e: &mut Engine, model: &Shared<Model>) {
        install_object_handles(e);
        let m = Rc::clone(model);
        e.register_double(DATA_OBJECT_GET_CLASS, move |e, a| {
            let id = e.mem.u32(a[0]);
            let class = m.borrow().objects[id as usize - 1].class;
            e.mem.set_u32(a[1], class);
            ret(a[1])
        });
        for address in [0x00db_a870, DATA_OBJECT_MEMBER_VALUE] {
            let m = Rc::clone(model);
            e.register_double(address, move |e, a| {
                let id = e.mem.u32(a[0]);
                let index = m.borrow().member_index(id, a[2]);
                e.mem.set_u32(a[1], id);
                e.mem.set_u32(a[1] + 4, index);
                ret(a[1])
            });
        }
        let m = Rc::clone(model);
        let member_count = move |e: &Engine, object: u32| -> u32 {
            let id = e.mem.u32(object);
            let model = m.borrow();
            let class = model.objects[id as usize - 1].class;
            model.classes[class as usize - 1].members.len() as u32
        };
        e.register(DATA_OBJECT_ITERATOR_START, |_, _| ret(0));
        let counter = member_count.clone();
        e.register_double(DATA_OBJECT_ITERATOR_IS_VALID, move |e, a| {
            ret(u32::from(a[1] < counter(e, a[0])))
        });
        e.register(DATA_OBJECT_ITERATOR_NEXT, |_, a| ret(a[1] + 1));
        e.register(DATA_OBJECT_ITERATOR_MEMBER, |_, a| ret(a[1]));
        e.register(DATA_OBJECT_ITERATOR_VALUE, |e, a| {
            let id = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], id);
            e.mem.set_u32(a[1] + 4, a[2]);
            ret(a[1])
        });

        for in_array in [false, true] {
            let (get_type, as_int, as_real, as_object, as_string, as_array, as_vec) = if in_array {
                (
                    ARRAY_VALUE_GET_TYPE,
                    ARRAY_VALUE_AS_INT,
                    ARRAY_VALUE_AS_REAL,
                    ARRAY_VALUE_AS_OBJECT,
                    ARRAY_VALUE_AS_STRING,
                    ARRAY_VALUE_AS_ARRAY,
                    ARRAY_VALUE_AS_VEC,
                )
            } else {
                (
                    OBJECT_VALUE_GET_TYPE,
                    OBJECT_VALUE_AS_INT,
                    OBJECT_VALUE_AS_REAL,
                    OBJECT_VALUE_AS_OBJECT,
                    OBJECT_VALUE_AS_STRING,
                    OBJECT_VALUE_AS_ARRAY,
                    OBJECT_VALUE_AS_VEC,
                )
            };
            let m = Rc::clone(model);
            e.register_double(get_type, move |e, a| {
                let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
                let model = m.borrow();
                if in_array {
                    ret(model.arrays[container as usize - 1].kind)
                } else {
                    let class = model.objects[container as usize - 1].class;
                    ret(model.classes[class as usize - 1].members[index as usize].type_word)
                }
            });
            let m = Rc::clone(model);
            e.register_double(as_int, move |e, a| {
                let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
                match m.borrow().value(container, index, in_array) {
                    Val::Int(number) => ret(number as u32),
                    _ => panic!("not an integer"),
                }
            });
            let m = Rc::clone(model);
            e.register_double(as_real, move |e, a| {
                let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
                match m.borrow().value(container, index, in_array) {
                    Val::Real(real) => Ret {
                        st0: f64::from(real),
                        ..Ret::default()
                    },
                    _ => panic!("not a real"),
                }
            });
            let m = Rc::clone(model);
            e.register_double(as_string, move |e, a| {
                let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
                match m.borrow().value(container, index, in_array) {
                    Val::Text(text) => ret(text),
                    _ => panic!("not a string"),
                }
            });
            let m = Rc::clone(model);
            e.register_double(as_object, move |e, a| {
                let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
                match m.borrow().value(container, index, in_array) {
                    Val::Object(id) => e.mem.set_u32(a[1], id),
                    _ => panic!("not an object"),
                }
                ret(a[1])
            });
            let m = Rc::clone(model);
            e.register_double(as_array, move |e, a| {
                let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
                match m.borrow().value(container, index, in_array) {
                    Val::Array(id) => e.mem.set_u32(a[1], id),
                    _ => panic!("not an array"),
                }
                ret(a[1])
            });
            let m = Rc::clone(model);
            e.register_double(as_vec, move |e, a| {
                let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
                match m.borrow().value(container, index, in_array) {
                    Val::Vector(pointer) => ret(pointer),
                    _ => panic!("not a vector"),
                }
            });
        }

        e.register(DATA_CLASS_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            ret(a[0])
        });
        e.register(DATA_CLASS_DESTRUCT, |_, _| Ret::default());
        let m = Rc::clone(model);
        e.register_double(DATA_CLASS_GET_NAME, move |e, a| {
            let id = e.mem.u32(a[0]);
            ret(m.borrow().classes[id as usize - 1].name)
        });
        let m = Rc::clone(model);
        e.register_double(DATA_CLASS_GET_VERSION, move |e, a| {
            let id = e.mem.u32(a[0]);
            ret(m.borrow().classes[id as usize - 1].version as u32)
        });
        let m = Rc::clone(model);
        e.register_double(DATA_CLASS_GET_PARENT, move |e, a| {
            let id = e.mem.u32(a[0]);
            let parent = m.borrow().classes[id as usize - 1].parent;
            e.mem.set_u32(a[1], parent);
            ret(a[1])
        });
        for address in [
            DATA_CLASS_GET_NUM_DECLARED_MEMBERS,
            DATA_CLASS_GET_NUM_MEMBERS,
        ] {
            let m = Rc::clone(model);
            e.register_double(address, move |e, a| {
                let id = e.mem.u32(a[0]);
                ret(m.borrow().classes[id as usize - 1].members.len() as u32)
            });
        }
        for address in [
            DATA_CLASS_GET_ALL_DECLARED_MEMBER_INFO,
            DATA_CLASS_GET_ALL_MEMBER_INFO,
        ] {
            let m = Rc::clone(model);
            e.register_double(address, move |e, a| {
                let id = e.mem.u32(a[0]);
                let data = e.mem.u32(a[1]);
                let model = m.borrow();
                for (n, member) in model.classes[id as usize - 1].members.iter().enumerate() {
                    put_member_info(e, member, data + 0x14 * n as u32);
                }
                Ret::default()
            });
        }
        let m = Rc::clone(model);
        e.register_double(DATA_CLASS_MEMBER_AT, move |e, a| {
            let id = e.mem.u32(a[0]);
            let model = m.borrow();
            put_member_info(
                e,
                &model.classes[id as usize - 1].members[a[1] as usize],
                a[2],
            );
            Ret::default()
        });
        e.register(DATA_CLASS_MEMBER_INDEX, |_, a| ret(a[1]));

        let m = Rc::clone(model);
        e.register_double(DATA_ARRAY_GET_SIZE, move |e, a| {
            let id = e.mem.u32(a[0]);
            ret(m.borrow().arrays[id as usize - 1].elements.len() as u32)
        });
        let m = Rc::clone(model);
        e.register_double(DATA_ARRAY_GET_TYPE, move |e, a| {
            let id = e.mem.u32(a[0]);
            ret(m.borrow().arrays[id as usize - 1].kind)
        });
        let m = Rc::clone(model);
        e.register_double(DATA_ARRAY_GET_CLASS, move |e, a| {
            let id = e.mem.u32(a[0]);
            let class = m.borrow().arrays[id as usize - 1].class;
            e.mem.set_u32(a[1], class);
            ret(a[1])
        });
        e.register(DATA_ARRAY_DESTRUCT, |_, _| Ret::default());
        for address in [DATA_ARRAY_ELEMENT, DATA_ARRAY_ELEMENT_OV2] {
            e.register(address, |e, a| {
                let id = e.mem.u32(a[0]);
                e.mem.set_u32(a[1], id);
                e.mem.set_u32(a[1] + 4, a[2]);
                ret(a[1])
            });
        }

        let m = Rc::clone(model);
        e.register_double(DATA_ARRAY_SWIZZLE_OBJECT_MEMBER, move |e, a| {
            let id = e.mem.u32(a[0]);
            let mut model = m.borrow_mut();
            let mut elements = Vec::new();
            let mut kind = 0;
            for element in model.arrays[id as usize - 1].elements.clone() {
                let Val::Object(object) = element else {
                    panic!("not an object")
                };
                let index = model.member_index(object, a[2]);
                let class = model.objects[object as usize - 1].class;
                kind = model.classes[class as usize - 1].members[index as usize].type_word;
                elements.push(model.objects[object as usize - 1].values[index as usize].clone());
            }
            model.arrays.push(ArrayModel {
                kind,
                class: 0,
                elements,
            });
            e.mem.set_u32(a[1], model.arrays.len() as u32);
            ret(a[1])
        });
    }
    fn install_router(e: &mut Engine) -> (u32, u32) {
        let mut objects = [0u32; 2];
        for (n, base) in [ALLOCATOR_GROWTH, ALLOCATOR_BLOCKS].into_iter().enumerate() {
            let vtable = e.mem.alloc(0x20);
            for slot in [4u32, 8, 0xc, 0x10] {
                e.mem.set_u32(vtable + slot, base + slot);
            }
            let object = e.mem.alloc(8);
            e.mem.set_u32(object, vtable);
            objects[n] = object;
            e.register(base + 4, |e, a| ret(e.mem.alloc(a[1])));
            e.register(base + 8, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            e.register(base + 0xc, |e, a| {
                let size = e.mem.u32(a[1]);
                ret(e.mem.alloc(size))
            });
            e.register(base + 0x10, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
        }
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0xc, objects[0]);
        e.mem.set_u32(router + 0x10, objects[1]);
        e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
        (objects[0], objects[1])
    }
    fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    const ALLOCATOR_BLOCKS: u32 = 0x0900_0200;
    const ALLOCATOR_GROWTH: u32 = 0x0900_0100;
    struct ArrayModel {
        kind: u32,
        class: u32,
        elements: Vec<Val>,
    }
    struct ClassModel {
        name: u32,
        parent: u32,
        version: i32,
        members: Vec<MemberModel>,
    }
    struct ObjectModel {
        class: u32,
        values: Vec<Val>,
    }

    fn install_object_handles(e: &mut Engine) {
        e.register(DATA_OBJECT_IS_NULL, |e, a| {
            ret(u32::from(e.mem.u32(a[0]) == 0))
        });
        e.register(DATA_OBJECT_GET_HANDLE, |e, a| {
            let implementation = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], implementation);
            e.mem.set_u32(a[1] + 4, 0);
            ret(a[1])
        });
        e.register(DATA_OBJECT_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            ret(a[0])
        });
        e.register(DATA_OBJECT_CONSTRUCT_COPY, |e, a| {
            let implementation = e.mem.u32(a[1]);
            e.mem.set_u32(a[0], implementation);
            ret(a[0])
        });
        e.register(DATA_OBJECT_DESTRUCT, |_, _| Ret::default());
    }
    fn put_member_info(e: &mut Engine, member: &MemberModel, record: u32) {
        e.mem.set_u32(record, member.name);
        e.mem.set_u32(record + 8, member.type_word);
        e.mem.set_u32(record + 0xc, member.class);
        e.mem.set_u32(record + 0x10, member.tuple);
    }
    fn reallocate(e: &mut Engine, array: u32, capacity: u32, element_size: u32) {
        let old = e.mem.u32(array);
        let size = e.mem.u32(array + 4);
        let data = e.mem.alloc(capacity * element_size);
        if old != 0 {
            let bytes = e.mem.bytes(old, size * element_size);
            e.mem.write(data, &bytes);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 8, capacity);
    }
    struct MemberModel {
        name: u32,
        type_word: u32,
        class: u32,
        tuple: u32,
    }
    const VCALL_THIS: u32 = 0x7777_0000;
    #[test]
    fn writer_write_class() {
        Diff::new(entry!(
            0x00db_f1a0,
            agent_ops::hkbinarytagfilewriter::writer_write_class(Ptr<TagfileWriter>, Ptr) -> i32
        ))
        .goes_by_address(&[
            0x00db_a680,
            0x00d8_7800,
            0x00db_a6a0,
            0x00db_a660,
            0x00db_a6f0,
            0x00c8_5750,
            0x00db_af10,
            0x00db_e790,
            0x00db_ed30,
            0x00db_a690,
            0x00db_a650,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0101_1000, 0x1000);
            e.map(0x010d_6000, 0x1000);

            install_router(e);
            install_arrays(e);
            let stream = install_archive(e);
            let model: Shared<Model> = Rc::new(RefCell::new(Model::default()));
            install_model(e, &model);

            let numbers: Shared<HashMap<(u32, u32), u32>> = Rc::new(RefCell::new(HashMap::new()));
            let lookup = Rc::clone(&numbers);
            e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |_, a| {
                ret(lookup.borrow().get(&(a[0], a[1])).copied().unwrap_or(a[2]))
            });
            let insert = Rc::clone(&numbers);
            e.register_double(STRING_MAP_INSERT, move |e, a| {
                insert.borrow_mut().insert((a[0], a[1]), a[2]);
                let count = e.mem.u32(a[0] + 4);
                e.mem.set_u32(a[0] + 4, count + 1);
                Ret::default()
            });
            e.register(STRING_MAP_CONSTRUCT, |e, a| {
                e.mem.set_u32(a[0] + 4, 0);
                ret(a[0])
            });
            e.register(STRING_MAP_DESTRUCT, |_, _| Ret::default());
            e.register(ARCHIVE_CONSTRUCT, |_, a| ret(a[0]));
            e.register(ARCHIVE_DESTRUCT, |_, _| Ret::default());
            e.register(STRING_LENGTH, |e, a| ret(e.mem.cstr(a[0]).len() as u32));
            for (n, value) in [0u32, 0xffff_ffff, 0xffff_ffff, 1, 0, 0]
                .into_iter()
                .enumerate()
            {
                e.set_global(DEFAULT_OBJECT_RECORD + 4 * n as u32, value);
            }
            let stream_object = e.mem.alloc(8);
            let writer = e.mem.alloc(0x74);
            e.call(0x00dc_0500, &args![writer, stream_object, 0u32]);

            stream.borrow_mut().clear();
            let mut f = Fixture {
                e,
                model,
                writer,
                stream,
            };
            let parent = f.class("A", 0, 1, vec![]);
            let x = f.member("x", 1, 0, 0);
            let o = f.member("o", 8, parent, 0);
            let t = f.member("t", 0x21, 0, 4);
            let child = f.class("B", parent, 3, vec![x, o, t]);
            let handle = f.handle(child);
            args![f.writer, handle].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn an_object_met_twice_is_numbered_and_then_referred_to() {
        Diff::new(entry!(0x00db_f450, agent_ops::hkbinarytagfilewriter::an_object_met_twice_is_numbered_and_then_referred_to(Ptr<TagfileWriter>, Ptr, u32))).goes_by_address(&[0x00db_edd0,0x00db_a980,0x00db_a810,0x00db_e8c0,0x00c8_5750,0x00db_e810,0x00c9_0940,0x00db_a850,0x00db_f1a0,0x00db_a730,0x00db_a8b0,0x00db_a8c0,0x00db_a8f0,0x00db_a8e0,0x00db_a740,0x00db_a920,0x00db_a9d0,0x00db_a8d0,0x00c9_08c0,0x00db_f0d0,0x00db_a660,0x00db_a7f0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0101_1000, 0x1000);
        e.map(0x010d_6000, 0x1000);


        install_router(e);
        install_arrays(e);
        let stream = install_archive(e);
        let model: Shared<Model> = Rc::new(RefCell::new(Model::default()));
        install_model(e, &model);

        let numbers: Shared<HashMap<(u32, u32), u32>> = Rc::new(RefCell::new(HashMap::new()));
        let lookup = Rc::clone(&numbers);
        e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |_, a| {
            ret(lookup.borrow().get(&(a[0], a[1])).copied().unwrap_or(a[2]))
        });
        let insert = Rc::clone(&numbers);
        e.register_double(STRING_MAP_INSERT, move |e, a| {
            insert.borrow_mut().insert((a[0], a[1]), a[2]);
            let count = e.mem.u32(a[0] + 4);
            e.mem.set_u32(a[0] + 4, count + 1);
            Ret::default()
        });
        e.register(STRING_MAP_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0] + 4, 0);
            ret(a[0])
        });
        e.register(STRING_MAP_DESTRUCT, |_, _| Ret::default());
        e.register(ARCHIVE_CONSTRUCT, |_, a| ret(a[0]));
        e.register(ARCHIVE_DESTRUCT, |_, _| Ret::default());
        e.register(STRING_LENGTH, |e, a| ret(e.mem.cstr(a[0]).len() as u32));
        for (n, value) in [0u32, 0xffff_ffff, 0xffff_ffff, 1, 0, 0]
            .into_iter()
            .enumerate()
        {
            e.set_global(DEFAULT_OBJECT_RECORD + 4 * n as u32, value);
        }
        let stream_object = e.mem.alloc(8);
        let writer = e.mem.alloc(0x74);
        e.call(0x00dc_0500, &args![writer, stream_object, 0u32]);

        stream.borrow_mut().clear();
        let mut f = Fixture { e, model,
            writer,
            stream,
        };
        let v = f.member("v", 1, 0, 0);
        let leaf_class = f.class("K", 0, 1, vec![v]);
        let a = f.member("a", 8, leaf_class, 0);
        let b = f.member("b", 8, leaf_class, 0);
        let parent_class = f.class("P", 0, 1, vec![a, b]);
        let leaf = f.object(leaf_class, vec![Val::Int(7)]);
        let parent = f.object(parent_class, vec![Val::Object(leaf), Val::Object(leaf)]);
        let handle = f.handle(parent);
        let writer = f.writer;

args![writer, handle, 0u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn writer_write_object() {
        Diff::new(entry!(
            0x00dc_00b0,
            agent_ops::hkbinarytagfilewriter::writer_write_object(Ptr<TagfileWriter>, Ptr)
        ))
        .goes_by_address(&[
            0x00db_ebe0,
            0x00db_a980,
            0x00db_a810,
            0x00db_e8c0,
            0x00db_a850,
            0x00db_f1a0,
            0x00db_e790,
            0x00db_a730,
            0x00d6_07b0,
            0x00db_efc0,
            0x00c8_5750,
            0x00db_aed0,
            0x00db_a890,
            0x00db_a660,
            0x00db_a7f0,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0101_1000, 0x1000);
            e.map(0x010d_6000, 0x1000);

            install_router(e);
            install_arrays(e);
            let stream = install_archive(e);
            let model: Shared<Model> = Rc::new(RefCell::new(Model::default()));
            install_model(e, &model);

            let numbers: Shared<HashMap<(u32, u32), u32>> = Rc::new(RefCell::new(HashMap::new()));
            let lookup = Rc::clone(&numbers);
            e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |_, a| {
                ret(lookup.borrow().get(&(a[0], a[1])).copied().unwrap_or(a[2]))
            });
            let insert = Rc::clone(&numbers);
            e.register_double(STRING_MAP_INSERT, move |e, a| {
                insert.borrow_mut().insert((a[0], a[1]), a[2]);
                let count = e.mem.u32(a[0] + 4);
                e.mem.set_u32(a[0] + 4, count + 1);
                Ret::default()
            });
            e.register(STRING_MAP_CONSTRUCT, |e, a| {
                e.mem.set_u32(a[0] + 4, 0);
                ret(a[0])
            });
            e.register(STRING_MAP_DESTRUCT, |_, _| Ret::default());
            e.register(ARCHIVE_CONSTRUCT, |_, a| ret(a[0]));
            e.register(ARCHIVE_DESTRUCT, |_, _| Ret::default());
            e.register(STRING_LENGTH, |e, a| ret(e.mem.cstr(a[0]).len() as u32));
            for (n, value) in [0u32, 0xffff_ffff, 0xffff_ffff, 1, 0, 0]
                .into_iter()
                .enumerate()
            {
                e.set_global(DEFAULT_OBJECT_RECORD + 4 * n as u32, value);
            }
            let stream_object = e.mem.alloc(8);
            let writer = e.mem.alloc(0x74);
            e.call(0x00dc_0500, &args![writer, stream_object, 0u32]);

            stream.borrow_mut().clear();
            let mut f = Fixture {
                e,
                model,
                writer,
                stream,
            };
            let v = f.member("v", 1, 0, 0);
            let leaf_class = f.class("K", 0, 1, vec![v]);
            let a = f.member("a", 8, leaf_class, 0);
            let b = f.member("b", 8, leaf_class, 0);
            let parent_class = f.class("P", 0, 1, vec![a, b]);
            let leaf = f.object(leaf_class, vec![Val::Int(7)]);
            let parent = f.object(parent_class, vec![Val::Object(leaf), Val::Object(leaf)]);
            let handle = f.handle(parent);
            let writer = f.writer;

            f.e.call(0x00db_f450, &args![writer, handle, 0u32]);

            let index =
                f.e.call(
                    0x00db_e8c0,
                    &args![writer + 0x34, leaf, 0u32, 0xffff_ffffu32],
                )
                .u32();
            let records = f.e.mem.u32(writer + 0x4c);

            let _record = records + 0x18 * index;

            args![writer, handle].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn writer_destructor() {
        Diff::new(entry!(
            0x00dc_0460,
            agent_ops::hkbinarytagfilewriter::writer_destructor(Ptr<TagfileWriter>)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00db_e950, 0x00d8_77d0, 0x00d6_0590])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0101_1000, 0x1000);
            e.map(0x010d_6000, 0x1000);

            install_router(e);
            install_arrays(e);
            let stream = install_archive(e);
            let model: Shared<Model> = Rc::new(RefCell::new(Model::default()));
            install_model(e, &model);

            let numbers: Shared<HashMap<(u32, u32), u32>> = Rc::new(RefCell::new(HashMap::new()));
            let lookup = Rc::clone(&numbers);
            e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |_, a| {
                ret(lookup.borrow().get(&(a[0], a[1])).copied().unwrap_or(a[2]))
            });
            let insert = Rc::clone(&numbers);
            e.register_double(STRING_MAP_INSERT, move |e, a| {
                insert.borrow_mut().insert((a[0], a[1]), a[2]);
                let count = e.mem.u32(a[0] + 4);
                e.mem.set_u32(a[0] + 4, count + 1);
                Ret::default()
            });
            e.register(STRING_MAP_CONSTRUCT, |e, a| {
                e.mem.set_u32(a[0] + 4, 0);
                ret(a[0])
            });
            e.register(STRING_MAP_DESTRUCT, |_, _| Ret::default());
            e.register(ARCHIVE_CONSTRUCT, |_, a| ret(a[0]));
            e.register(ARCHIVE_DESTRUCT, |_, _| Ret::default());
            e.register(STRING_LENGTH, |e, a| ret(e.mem.cstr(a[0]).len() as u32));
            for (n, value) in [0u32, 0xffff_ffff, 0xffff_ffff, 1, 0, 0]
                .into_iter()
                .enumerate()
            {
                e.set_global(DEFAULT_OBJECT_RECORD + 4 * n as u32, value);
            }
            let stream_object = e.mem.alloc(8);
            let writer = e.mem.alloc(0x74);
            e.call(0x00dc_0500, &args![writer, stream_object, 0u32]);

            stream.borrow_mut().clear();
            let mut f = Fixture {
                e,
                model,
                writer,
                stream,
            };
            let writer = f.writer;

            let stream = f.e.mem.alloc(8);
            let other = f.e.mem.alloc(0x74);
            let _got = f.e.call(0x00dc_0500, &args![other, stream, 0x55u32]).u32();

            let _ignored = stream & 0xffff_ff00;

            for _array in [other + 0x40, other + 0x4c] {}

            let n = f.member("n", 1, 0, 0);
            let class = f.class("C", 0, 1, vec![n]);
            let object = f.object(class, vec![Val::Int(1)]);
            let handle = f.handle(object);
            f.e.call(0x00db_f450, &args![writer, handle, 0u32]);
            let _records = f.e.mem.u32(writer + 0x4c);
            let _record_capacity = f.e.mem.u32(writer + 0x54);
            let _bytes = f.e.mem.u32(writer + 0x40);
            let _byte_capacity = f.e.mem.u32(writer + 0x48);
            let _table = f.e.mem.u32(writer + 0x34);
            args![writer].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_binary_tagfile_writer_save() {
        Diff::new(entry!(0x00dc_05b0, agent_ops::hkbinarytagfilewriter::hk_binary_tagfile_writer_save(u32, Ptr, Ptr, Ptr) -> u32)).goes_by_address(&[0x00db_e790,0x00db_f450,0x00dc_00b0,0x00dc_0460]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0101_1000, 0x1000);
        e.map(0x010d_6000, 0x1000);


        install_router(e);
        install_arrays(e);
        let stream = install_archive(e);
        let model: Shared<Model> = Rc::new(RefCell::new(Model::default()));
        install_model(e, &model);

        let numbers: Shared<HashMap<(u32, u32), u32>> = Rc::new(RefCell::new(HashMap::new()));
        let lookup = Rc::clone(&numbers);
        e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |_, a| {
            ret(lookup.borrow().get(&(a[0], a[1])).copied().unwrap_or(a[2]))
        });
        let insert = Rc::clone(&numbers);
        e.register_double(STRING_MAP_INSERT, move |e, a| {
            insert.borrow_mut().insert((a[0], a[1]), a[2]);
            let count = e.mem.u32(a[0] + 4);
            e.mem.set_u32(a[0] + 4, count + 1);
            Ret::default()
        });
        e.register(STRING_MAP_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0] + 4, 0);
            ret(a[0])
        });
        e.register(STRING_MAP_DESTRUCT, |_, _| Ret::default());
        e.register(ARCHIVE_CONSTRUCT, |_, a| ret(a[0]));
        e.register(ARCHIVE_DESTRUCT, |_, _| Ret::default());
        e.register(STRING_LENGTH, |e, a| ret(e.mem.cstr(a[0]).len() as u32));
        for (n, value) in [0u32, 0xffff_ffff, 0xffff_ffff, 1, 0, 0]
            .into_iter()
            .enumerate()
        {
            e.set_global(DEFAULT_OBJECT_RECORD + 4 * n as u32, value);
        }
        let stream_object = e.mem.alloc(8);
        let writer = e.mem.alloc(0x74);
        e.call(0x00dc_0500, &args![writer, stream_object, 0u32]);

        stream.borrow_mut().clear();
        let mut f = Fixture { e, model,
            writer,
            stream,
        };
        let n = f.member("n", 1, 0, 0);
        let z = f.member("z", 1, 0, 0);
        let r = f.member("r", 3, 0, 0);
        let class = f.class("C", 0, 1, vec![n, z, r]);
        let object = f.object(class, vec![Val::Int(5), Val::Int(0), Val::Real(2.5)]);
        let handle = f.handle(object);
        let stream_vtable = f.e.mem.alloc(0x20);
        f.e.mem.set_u32(stream_vtable + 0x14, 0x0900_0400);
        f.e.register(0x0900_0400, |_, _| Ret::default());
        let stream_object = f.e.mem.alloc(8);
        f.e.mem.set_u32(stream_object, stream_vtable);
args![VCALL_THIS, handle, stream_object, 0u32].to_vec()
}).run().assert_same();
    }

    impl Fixture<'_> {
        fn class(
            &mut self,
            name: &str,
            parent: u32,
            version: i32,
            members: Vec<MemberModel>,
        ) -> u32 {
            let name = self.text(name);
            let mut model = self.model.borrow_mut();
            model.classes.push(ClassModel {
                name,
                parent,
                version,
                members,
            });
            model.classes.len() as u32
        }
        fn handle(&mut self, id: u32) -> u32 {
            let block = self.e.mem.alloc(8);
            self.e.mem.set_u32(block, id);
            block
        }
        fn member(&mut self, name: &str, type_word: u32, class: u32, tuple: u32) -> MemberModel {
            MemberModel {
                name: self.text(name),
                type_word,
                class,
                tuple,
            }
        }
        fn object(&mut self, class: u32, values: Vec<Val>) -> u32 {
            let mut model = self.model.borrow_mut();
            model.objects.push(ObjectModel { class, values });
            model.objects.len() as u32
        }
        fn text(&mut self, text: &str) -> u32 {
            let block = self.e.mem.alloc(text.len() as u32 + 1);
            self.e.mem.set_cstr(block, text.as_bytes());
            block
        }
    }

    impl Model {
        fn member_index(&self, object: u32, name: u32) -> u32 {
            let class = self.objects[object as usize - 1].class;
            let members = &self.classes[class as usize - 1].members;
            members.iter().position(|m| m.name == name).unwrap() as u32
        }
        fn value(&self, container: u32, index: u32, in_array: bool) -> Val {
            if in_array {
                self.arrays[container as usize - 1].elements[index as usize].clone()
            } else {
                self.objects[container as usize - 1].values[index as usize].clone()
            }
        }
    }
}

mod hkdataobjectutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::agent_ops;
    use engine_typed::havok::agent_ops::layouts::{
        Cloner, Copier, HkArrayBase, HkClassMember, HkMapBase, MemberInfo,
    };
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const ARRAY_GROW: u32 = 0x00c9_0940;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const ARRAY_VALUE_AS_ARRAY: u32 = 0x00db_acd0;
    const ARRAY_VALUE_AS_INT: u32 = 0x00db_ac90;
    const ARRAY_VALUE_AS_OBJECT: u32 = 0x00db_aca0;
    const ARRAY_VALUE_AS_REAL: u32 = 0x00db_ac80;
    const ARRAY_VALUE_AS_STRING: u32 = 0x00db_ac70;
    const ARRAY_VALUE_AS_VEC: u32 = 0x00db_ac50;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const CLASS_GET_DECLARED_MEMBER: u32 = 0x00d4_6f80;
    const CLASS_GET_DESCRIBED_VERSION: u32 = 0x00d4_7120;
    const CLASS_GET_NAME: u32 = 0x00d4_6d40;
    const CLASS_GET_NUM_DECLARED_MEMBERS: u32 = 0x00d4_6f70;
    const CLASS_GET_OBJECT_SIZE: u32 = 0x00d4_70d0;
    const CLASS_GET_PARENT: u32 = 0x00d4_6d50;
    const CLASS_HAS_VTABLE: u32 = 0x00d4_70f0;
    const CLASS_IS_SUPER_CLASS: u32 = 0x00d4_6d80;
    const DATA_ARRAY_DESTRUCT: u32 = 0x00db_ab70;
    const DATA_ARRAY_ELEMENT: u32 = 0x00db_ab90;
    const DATA_ARRAY_ELEMENT_OV2: u32 = 0x00db_abb0;
    const DATA_ARRAY_GET_SIZE: u32 = 0x00db_ac00;
    const DATA_CLASS_CONSTRUCT: u32 = 0x00db_a650;
    const DATA_CLASS_DESTRUCT: u32 = 0x00db_a660;
    const DATA_CLASS_GET_ALL_MEMBER_INFO: u32 = 0x00db_aed0;
    const DATA_CLASS_GET_NAME: u32 = 0x00db_a680;
    const DATA_CLASS_GET_NUM_MEMBERS: u32 = 0x00db_a730;
    const DATA_CLASS_GET_PARENT: u32 = 0x00db_a6a0;
    const DATA_CLASS_GET_VERSION: u32 = 0x00db_a690;
    const DATA_CLASS_IS_NULL: u32 = 0x00db_a670;
    const DATA_OBJECT_DESTRUCT: u32 = 0x00db_a7f0;
    const DATA_OBJECT_GET_CLASS: u32 = 0x00db_a850;
    const DATA_OBJECT_GET_HANDLE: u32 = 0x00db_a810;
    const DATA_OBJECT_HAS_MEMBER: u32 = 0x00db_a910;
    const DATA_OBJECT_IS_NULL: u32 = 0x00db_a980;
    const DATA_OBJECT_MEMBER_VALUE: u32 = 0x00db_a870;
    const DATA_OBJECT_MEMBER_VALUE_OV2: u32 = 0x00db_a890;
    const MEMBER_CALL_00D86BC0: u32 = 0x00d8_6bc0;
    const MEMBER_GET_ATTRIBUTE: u32 = 0x00d8_6960;
    const MEMBER_GET_CLASS: u32 = 0x00d8_6920;
    const MEMBER_GET_CSTYLE_ARRAY_SIZE: u32 = 0x00d8_6940;
    const MEMBER_GET_SIZE_IN_BYTES: u32 = 0x00d8_6980;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEM_SET: u32 = 0x00cb_1280;
    const OBJECT_VALUE_AS_ARRAY: u32 = 0x00db_afb0;
    const OBJECT_VALUE_AS_INT: u32 = 0x00db_a990;
    const OBJECT_VALUE_AS_OBJECT: u32 = 0x00db_a9d0;
    const OBJECT_VALUE_AS_REAL: u32 = 0x00db_aa00;
    const OBJECT_VALUE_AS_STRING: u32 = 0x00db_a9c0;
    const OBJECT_VALUE_AS_VEC: u32 = 0x00db_a9a0;
    const POINTER_MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
    const POINTER_MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;
    const POINTER_MAP_RESERVE: u32 = 0x00cb_1fe0;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const STRING_COMPARE: u32 = 0x00cb_0fa0;
    const STRING_DUP: u32 = 0x00cb_1410;
    struct Fixture<'a> {
        e: &'a mut Engine,
        model: Shared<Model>,
        natives: Shared<Natives>,
        copier: u32,
        package: u32,
        references: Shared<HashMap<u32, i32>>,
    }
    #[derive(Clone, Debug, PartialEq)]
    enum Val {
        Int(i32),
        Real(f32),
        Text(u32),
        Object(u32),
        Array(u32),
        /// A pointer to floats in game memory.
        Vector(u32),
    }
    #[derive(Default)]
    struct Model {
        classes: Vec<ClassModel>,
        objects: Vec<ObjectModel>,
        arrays: Vec<ArrayModel>,
    }
    #[derive(Default)]
    struct Natives {
        classes: HashMap<u32, NativeClass>,
        by_name: HashMap<u32, u32>,
        sizes_in_bytes: HashMap<u32, i32>,
        next: u32,
    }
    const REGISTRY_SLOT: u32 = 0x0900_0500;
    type Shared<T> = Rc<RefCell<T>>;
    fn copy_into(f: &mut Fixture, subtype: u8, elements: Vec<Val>) -> (u32, u32, u32) {
        let (member, dest) = array_member(f, subtype);
        let array = f.array(1, 0, elements);
        let handle = f.handle(array);
        let copier = f.copier;
        let result =
            f.e.call(0x00dc_1d30, &args![copier, dest, member, handle])
                .u32();
        (result, dest, f.e.mem.u32(dest))
    }
    fn install_arrays(e: &mut Engine) {
        e.register(ARRAY_RESERVE, |e, a| {
            reallocate(e, a[1], a[2], a[3]);
            Ret::default()
        });
        e.register(ARRAY_GROW, |e, a| {
            let capacity = (e.mem.u32(a[1] + 8) & CAPACITY_MASK) * 2;
            reallocate(e, a[1], capacity.max(4), a[2]);
            Ret::default()
        });
        e.register(MEM_SET, |e, a| {
            let zeroes = vec![a[1] as u8; a[2] as usize];
            e.mem.write(a[0], &zeroes);
            Ret::default()
        });
    }
    fn install_model(e: &mut Engine, model: &Shared<Model>) {
        e.register(DATA_OBJECT_IS_NULL, |e, a| {
            ret(u32::from(e.mem.u32(a[0]) == 0))
        });
        e.register(DATA_OBJECT_GET_HANDLE, |e, a| {
            let implementation = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], implementation);
            e.mem.set_u32(a[1] + 4, 0);
            ret(a[1])
        });
        e.register(DATA_OBJECT_DESTRUCT, |_, _| Ret::default());
        let m = Rc::clone(model);
        e.register_double(DATA_OBJECT_GET_CLASS, move |e, a| {
            let id = e.mem.u32(a[0]);
            let class = m.borrow().objects[id as usize - 1].class;
            e.mem.set_u32(a[1], class);
            ret(a[1])
        });
        for address in [DATA_OBJECT_MEMBER_VALUE, DATA_OBJECT_MEMBER_VALUE_OV2] {
            let m = Rc::clone(model);
            e.register_double(address, move |e, a| {
                let id = e.mem.u32(a[0]);
                let index = m.borrow().member_index(id, a[2]).unwrap();
                e.mem.set_u32(a[1], id);
                e.mem.set_u32(a[1] + 4, index);
                ret(a[1])
            });
        }
        let m = Rc::clone(model);
        e.register_double(DATA_OBJECT_HAS_MEMBER, move |e, a| {
            let id = e.mem.u32(a[0]);
            ret(u32::from(m.borrow().member_index(id, a[1]).is_some()))
        });
        for in_array in [false, true] {
            let (as_int, as_real, as_object, as_string, as_array, as_vec) = if in_array {
                (
                    ARRAY_VALUE_AS_INT,
                    ARRAY_VALUE_AS_REAL,
                    ARRAY_VALUE_AS_OBJECT,
                    ARRAY_VALUE_AS_STRING,
                    ARRAY_VALUE_AS_ARRAY,
                    ARRAY_VALUE_AS_VEC,
                )
            } else {
                (
                    OBJECT_VALUE_AS_INT,
                    OBJECT_VALUE_AS_REAL,
                    OBJECT_VALUE_AS_OBJECT,
                    OBJECT_VALUE_AS_STRING,
                    OBJECT_VALUE_AS_ARRAY,
                    OBJECT_VALUE_AS_VEC,
                )
            };
            let m = Rc::clone(model);
            e.register_double(as_int, move |e, a| {
                let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
                match m.borrow().value(container, index, in_array) {
                    Val::Int(number) => ret(number as u32),
                    _ => panic!("not an integer"),
                }
            });
            let m = Rc::clone(model);
            e.register_double(as_real, move |e, a| {
                let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
                match m.borrow().value(container, index, in_array) {
                    Val::Real(real) => Ret {
                        st0: f64::from(real),
                        ..Ret::default()
                    },
                    _ => panic!("not a real"),
                }
            });
            let m = Rc::clone(model);
            e.register_double(as_string, move |e, a| {
                let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
                match m.borrow().value(container, index, in_array) {
                    Val::Text(text) => ret(text),
                    _ => panic!("not a string"),
                }
            });
            let m = Rc::clone(model);
            e.register_double(as_object, move |e, a| {
                let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
                match m.borrow().value(container, index, in_array) {
                    Val::Object(id) => e.mem.set_u32(a[1], id),
                    _ => panic!("not an object"),
                }
                ret(a[1])
            });
            let m = Rc::clone(model);
            e.register_double(as_array, move |e, a| {
                let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
                match m.borrow().value(container, index, in_array) {
                    Val::Array(id) => e.mem.set_u32(a[1], id),
                    _ => panic!("not an array"),
                }
                ret(a[1])
            });
            let m = Rc::clone(model);
            e.register_double(as_vec, move |e, a| {
                let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
                match m.borrow().value(container, index, in_array) {
                    Val::Vector(pointer) => ret(pointer),
                    _ => panic!("not a vector"),
                }
            });
        }
        e.register(DATA_CLASS_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            ret(a[0])
        });
        e.register(DATA_CLASS_DESTRUCT, |_, _| Ret::default());
        let m = Rc::clone(model);
        e.register_double(DATA_CLASS_GET_NAME, move |e, a| {
            let id = e.mem.u32(a[0]);
            ret(m.borrow().classes[id as usize - 1].name)
        });
        e.register(DATA_CLASS_IS_NULL, |e, a| {
            ret(u32::from(e.mem.u32(a[0]) == 0))
        });
        let m = Rc::clone(model);
        e.register_double(DATA_CLASS_GET_VERSION, move |e, a| {
            let id = e.mem.u32(a[0]);
            ret(m.borrow().classes[id as usize - 1].version as u32)
        });
        let m = Rc::clone(model);
        e.register_double(DATA_CLASS_GET_PARENT, move |e, a| {
            let id = e.mem.u32(a[0]);
            let parent = m.borrow().classes[id as usize - 1].parent;
            e.mem.set_u32(a[1], parent);
            ret(a[1])
        });
        let m = Rc::clone(model);
        e.register_double(DATA_CLASS_GET_NUM_MEMBERS, move |e, a| {
            let id = e.mem.u32(a[0]);
            ret(m.borrow().classes[id as usize - 1].members.len() as u32)
        });
        let m = Rc::clone(model);
        e.register_double(DATA_CLASS_GET_ALL_MEMBER_INFO, move |e, a| {
            let id = e.mem.u32(a[0]);
            let data = e.mem.u32(a[1]);
            let model = m.borrow();
            for (n, member) in model.classes[id as usize - 1].members.iter().enumerate() {
                let record = data + 0x14 * n as u32;
                e.mem.set_u32(record, member.name);
                e.mem.set_u32(record + 8, member.type_word);
                e.mem.set_u32(record + 0xc, member.class);
                e.mem.set_u32(record + 0x10, member.tuple);
            }
            Ret::default()
        });
        let m = Rc::clone(model);
        e.register_double(DATA_ARRAY_GET_SIZE, move |e, a| {
            let id = e.mem.u32(a[0]);
            ret(m.borrow().arrays[id as usize - 1].elements.len() as u32)
        });
        e.register(DATA_ARRAY_DESTRUCT, |_, _| Ret::default());
        for address in [DATA_ARRAY_ELEMENT, DATA_ARRAY_ELEMENT_OV2] {
            e.register(address, |e, a| {
                let id = e.mem.u32(a[0]);
                e.mem.set_u32(a[1], id);
                e.mem.set_u32(a[1] + 4, a[2]);
                ret(a[1])
            });
        }
    }
    fn install_router(e: &mut Engine) -> (u32, u32) {
        let mut objects = [0u32; 2];
        for (n, base) in [ALLOCATOR_GROWTH, ALLOCATOR_BLOCKS].into_iter().enumerate() {
            let vtable = e.mem.alloc(0x20);
            for slot in [4u32, 8, 0xc, 0x10] {
                e.mem.set_u32(vtable + slot, base + slot);
            }
            let object = e.mem.alloc(8);
            e.mem.set_u32(object, vtable);
            objects[n] = object;
            e.register(base + 4, |e, a| ret(e.mem.alloc(a[1])));
            e.register(base + 8, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            e.register(base + 0xc, |e, a| {
                let size = e.mem.u32(a[1]);
                ret(e.mem.alloc(size))
            });
            e.register(base + 0x10, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
        }
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0xc, objects[0]);
        e.mem.set_u32(router + 0x10, objects[1]);
        e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
        (objects[0], objects[1])
    }
    fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    const ALLOCATOR_BLOCKS: u32 = 0x0900_0200;
    const ALLOCATOR_GROWTH: u32 = 0x0900_0100;
    struct ArrayModel {
        kind: u32,
        class: u32,
        elements: Vec<Val>,

        view: Vec<(u32, u32)>,
    }
    struct ClassModel {
        name: u32,
        parent: u32,
        version: i32,
        members: Vec<MemberModel>,
    }
    struct NativeClass {
        name: u32,
        parent: u32,
        members: Vec<u32>,
        size: u32,
    }
    struct ObjectModel {
        class: u32,
        values: Vec<Val>,
    }
    fn array_member(f: &mut Fixture, subtype: u8) -> (u32, u32) {
        let member = f.e.mem.alloc(0x18);
        f.e.mem.set_u8(member + 0xc, 0x16);
        f.e.mem.set_u8(member + 0xd, subtype);
        let dest = f.e.mem.alloc(12);
        (member, dest)
    }
    fn reallocate(e: &mut Engine, array: u32, capacity: u32, element_size: u32) {
        let old = e.mem.u32(array);
        let size = e.mem.u32(array + 4);
        let data = e.mem.alloc(capacity * element_size);
        if old != 0 {
            let bytes = e.mem.bytes(old, size * element_size);
            e.mem.write(data, &bytes);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 8, capacity);
    }
    struct MemberModel {
        name: u32,
        type_word: u32,
        class: u32,
        tuple: u32,
    }
    const DATA_CLASS_GET_WORLD: u32 = 0x00db_a6c0;
    const ERROR_REPORTER: u32 = 0x0126_8360;
    const PACKFILE_DATA_CONSTRUCT: u32 = 0x00e0_5700;
    const RESOURCE_CONSTRUCT: u32 = 0x00e0_4f10;
    const RESOURCE_SET_ARGUMENT: u32 = 0x00e0_4ee0;
    const RESOURCE_SET_REGISTRY: u32 = 0x00e0_4eb0;
    const STREAM_APPEND: u32 = 0x00cc_01c0;
    const STREAM_CONSTRUCT: u32 = 0x00cb_1600;
    const STREAM_DESTRUCT: u32 = 0x00cc_00e0;
    fn child_and_root(f: &mut Fixture) -> (u32, u32, u32, u32) {
        let child_name = f.text("Child");
        let root_name = f.text("Root");
        let v = f.text("v");
        let child_member = f.text("child");
        let data_v = f.member(v, 1, 0, 0);
        let child_class = f.class(child_name, vec![data_v]);
        let data_child = f.member(child_member, 8, child_class, 0);
        let root_class = f.class(root_name, vec![data_child]);
        let child = f.object(child_class, vec![Val::Int(42)]);
        let root = f.object(root_class, vec![Val::Object(child)]);

        let native_v = f.native_member(v, 7, 0, 0, 8, 0, 0, 4);
        let child_hk = f.native_class(child_name, 0, vec![native_v], 0x10);
        let native_child = f.native_member(child_member, 0x14, 0x19, 0, 8, child_hk, 0, 4);
        let root_hk = f.native_class(root_name, 0, vec![native_child], 0x10);
        (root, child, root_hk, child_hk)
    }
    fn install_conversion(f: &mut Fixture, finished: u32, count: u32) -> Conversion {
        install_world(f);
        f.e.register(PACKFILE_DATA_CONSTRUCT, |_, a| ret(a[0]));
        let pairs: Shared<Vec<(u32, u32)>> = Rc::new(RefCell::new(Vec::new()));
        let seen = Rc::clone(&pairs);
        f.e.register_double(RESOURCE_CONSTRUCT, move |e, a| {
            seen.borrow_mut()
                .push((e.mem.u32(a[1]), e.mem.u32(a[1] + 4)));
            ret(a[0])
        });
        f.e.register(RESOURCE_SET_REGISTRY, |_, _| Ret::default());
        f.e.register(RESOURCE_SET_ARGUMENT, |_, _| Ret::default());
        f.e.register_double(POINTER_MAP_GET_WITH_DEFAULT, move |_, _| ret(count));
        let finisher_vtable = f.e.mem.alloc(0x20);
        f.e.mem.set_u32(finisher_vtable + 0x10, FINISHER_SLOT);
        let finisher = f.e.mem.alloc(8);
        f.e.mem.set_u32(finisher, finisher_vtable);
        f.e.register_double(FINISHER_SLOT, move |_, _| ret(finished));

        let messages: Shared<Vec<u32>> = Rc::new(RefCell::new(Vec::new()));
        let appended = Rc::clone(&messages);
        f.e.register_double(STREAM_CONSTRUCT, |_, _| Ret::default());
        f.e.register_double(STREAM_APPEND, move |_, a| {
            appended.borrow_mut().push(a[1]);
            ret(a[0])
        });
        f.e.register_double(STREAM_DESTRUCT, |_, _| Ret::default());
        let reports: Shared<Vec<Vec<u32>>> = Rc::new(RefCell::new(Vec::new()));
        let logged = Rc::clone(&reports);
        f.e.register_double(0x0900_0800, move |_, a| {
            logged.borrow_mut().push(a.to_vec());
            Ret::default()
        });
        let reporter_vtable = f.e.mem.alloc(0x20);
        f.e.mem.set_u32(reporter_vtable + 0xc, 0x0900_0800);
        let reporter = f.e.mem.alloc(8);
        f.e.mem.set_u32(reporter, reporter_vtable);
        f.e.set_global(ERROR_REPORTER, reporter);
        Conversion {
            finisher,
            pairs,
            reports,
            messages,
        }
    }
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Conversion {
        finisher: u32,
        pairs: Shared<Vec<(u32, u32)>>,
        reports: Shared<Vec<Vec<u32>>>,
        messages: Shared<Vec<u32>>,
    }
    const FINISHER_SLOT: u32 = 0x0900_0600;
    fn install_world(f: &mut Fixture) -> u32 {
        let vtable = f.e.mem.alloc(0x40);
        f.e.mem.set_u32(vtable + 0x28, WORLD_GET_OBJECT_SLOT);
        let world = f.e.mem.alloc(8);
        f.e.mem.set_u32(world, vtable);
        f.e.register(WORLD_GET_OBJECT_SLOT, |e, a| {
            let id = e.mem.u32(a[2]);
            e.mem.set_u32(a[1], id);
            ret(a[1])
        });
        f.e.register_double(DATA_CLASS_GET_WORLD, move |_, _| ret(world));
        world
    }
    const WORLD_GET_OBJECT_SLOT: u32 = 0x0900_0700;
    const PACKFILE_DATA_SET_CONTENTS: u32 = 0x00e0_5100;
    const POINTER_MAP_INSERT_00CB1870: u32 = 0x00cb_1870;
    const ARRAY_VALUE_GET_TYPE: u32 = 0x00db_ac40;
    const ARRAY_VALUE_SET_INT: u32 = 0x00db_ada0;
    const ARRAY_VALUE_SET_OBJECT: u32 = 0x00db_ad00;
    const ARRAY_VALUE_SET_REAL: u32 = 0x00db_ad20;
    const ARRAY_VALUE_SET_STRING: u32 = 0x00db_adc0;
    const ARRAY_VALUE_SET_VEC: u32 = 0x00db_ad60;
    const DATA_ARRAY_CONSTRUCT: u32 = 0x00db_ab50;
    const DATA_ARRAY_GET_CLASS: u32 = 0x00db_ac20;
    const DATA_ARRAY_GET_TYPE: u32 = 0x00db_ac10;
    const DATA_ARRAY_SET_SIZE: u32 = 0x00db_abe0;
    const DATA_ARRAY_SWIZZLE_OBJECT_MEMBER: u32 = 0x00db_aea0;
    const DATA_CLASS_GET_CINFO: u32 = 0x00db_afe0;
    const DATA_OBJECT_CONSTRUCT: u32 = 0x00db_a760;
    const DATA_OBJECT_CONSTRUCT_COPY: u32 = 0x00db_a780;
    const OBJECT_MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00d5_f640;
    const OBJECT_VALUE_GET_TYPE: u32 = 0x00db_a920;
    const OBJECT_VALUE_SET_INT: u32 = 0x00db_aa30;
    const OBJECT_VALUE_SET_OBJECT: u32 = 0x00db_aa50;
    const OBJECT_VALUE_SET_REAL: u32 = 0x00db_aab0;
    const OBJECT_VALUE_SET_STRING: u32 = 0x00db_ab30;
    const OBJECT_VALUE_SET_VEC: u32 = 0x00db_ab10;
    fn router_allocator(e: &mut Engine, field: u32) -> u32 {
        let router = e.call(MEMORY_ROUTER, &args![]).u32();
        e.mem.u32(router + field)
    }
    fn install_clone(f: &mut Fixture) -> Worlds {
        let state: Shared<CloneState> = Rc::new(RefCell::new(CloneState::default()));
        let model = Rc::clone(&f.model);
        let e = &mut f.e;
        e.map(0x1000, 0x2000);

        let vtable = e.mem.alloc(0x40);
        for (slot, double) in [
            (8, CLASS_NAME_SLOT),
            (0x24, CLASS_COUNT_SLOT),
            (0x28, CLASS_MEMBER_SLOT),
        ] {
            e.mem.set_u32(vtable + slot, double);
        }
        let m = Rc::clone(&model);
        e.register_double(CLASS_NAME_SLOT, move |_, a| {
            ret(m.borrow().classes[a[0] as usize - 1].name)
        });
        let m = Rc::clone(&model);
        e.register_double(CLASS_COUNT_SLOT, move |_, a| {
            ret(m.borrow().classes[a[0] as usize - 1].members.len() as u32)
        });
        let m = Rc::clone(&model);
        e.register_double(CLASS_MEMBER_SLOT, move |e, a| {
            let model = m.borrow();
            let member = &model.classes[a[0] as usize - 1].members[a[1] as usize];
            e.mem.set_u32(a[2], member.name);
            e.mem.set_u32(a[2] + 8, member.type_word);
            e.mem.set_u32(a[2] + 0xc, member.class);
            e.mem.set_u32(a[2] + 0x10, member.tuple);
            Ret::default()
        });

        let source = world_object(e, &[(0x1c, SOURCE_CONTENTS_SLOT), (0x24, SOURCE_FIND_SLOT)]);
        let destination = world_object(
            e,
            &[
                (0xc, DESTINATION_DEFINE_SLOT),
                (0x10, DESTINATION_OBJECT_SLOT),
                (0x14, DESTINATION_ARRAY_SLOT),
                (0x24, DESTINATION_FIND_SLOT),
                (0x28, DESTINATION_GET_OBJECT_SLOT),
            ],
        );
        let s = Rc::clone(&state);
        e.register_double(SOURCE_CONTENTS_SLOT, move |e, a| {
            e.mem.set_u32(a[1], s.borrow().contents);
            ret(a[1])
        });
        for (slot, in_destination) in [(SOURCE_FIND_SLOT, false), (DESTINATION_FIND_SLOT, true)] {
            let (m, s) = (Rc::clone(&model), Rc::clone(&state));
            e.register_double(slot, move |e, a| {
                let made = s.borrow().made.clone();
                ret(find_named(e, &m.borrow(), &made, in_destination, a[1]))
            });
        }
        let (m, s) = (Rc::clone(&model), Rc::clone(&state));
        e.register_double(DESTINATION_DEFINE_SLOT, move |e, a| {
            let token = e.mem.u32(a[1]);
            let (name, parent, members) = {
                let model = m.borrow();
                let class = &model.classes[token as usize - 1];
                let parent = if class.parent == 0 {
                    0
                } else {
                    let parent_name = model.classes[class.parent as usize - 1].name;
                    find_named(e, &model, &s.borrow().made, true, parent_name)
                };
                let members: Vec<MemberModel> = class
                    .members
                    .iter()
                    .map(|member| MemberModel {
                        name: member.name,
                        type_word: member.type_word,
                        class: 0,
                        tuple: member.tuple,
                    })
                    .collect();
                (class.name, parent, members)
            };
            let id = push_spaced_class(
                &mut m.borrow_mut(),
                ClassModel {
                    name,
                    parent,
                    version: 1,
                    members,
                },
            );
            e.mem.set_u32(id, vtable);
            let mut state = s.borrow_mut();
            state.made.push(id);
            state.defined.push(e.mem.cstr(name));
            Ret::default()
        });
        let m = Rc::clone(&model);
        e.register_double(DESTINATION_OBJECT_SLOT, move |e, a| {
            let class = e.mem.u32(a[1]);
            let mut model = m.borrow_mut();
            let count = model.classes[class as usize - 1].members.len();
            model.objects.push(ObjectModel {
                class,
                values: vec![Val::Int(0); count],
            });
            ret(model.objects.len() as u32)
        });
        let m = Rc::clone(&model);
        e.register_double(DESTINATION_ARRAY_SLOT, move |e, a| {
            let (object, name) = (e.mem.u32(a[1]), e.mem.u32(a[2]));
            let kind = e.mem.u32(a[2] + 8) & 0xf;
            let mut model = m.borrow_mut();
            model.arrays.push(ArrayModel {
                kind,
                class: 0,
                elements: Vec::new(),
                view: Vec::new(),
            });
            let array = model.arrays.len() as u32;
            let index = model.member_index(object, name).unwrap();
            model.objects[object as usize - 1].values[index as usize] = Val::Array(array);
            ret(array)
        });
        e.register(DESTINATION_GET_OBJECT_SLOT, |e, a| {
            let id = e.mem.u32(a[2]);
            e.mem.set_u32(a[1], id);
            ret(a[1])
        });

        e.register(DATA_OBJECT_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            ret(a[0])
        });
        e.register(DATA_OBJECT_CONSTRUCT_COPY, |e, a| {
            let id = e.mem.u32(a[1]);
            e.mem.set_u32(a[0], id);
            ret(a[0])
        });
        e.register(DATA_ARRAY_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            ret(a[0])
        });
        e.register(DATA_CLASS_GET_CINFO, |e, a| {
            let id = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], id);
            ret(a[1])
        });
        let s = Rc::clone(&state);
        e.register_double(DATA_CLASS_GET_WORLD, move |e, a| {
            let id = e.mem.u32(a[0]);
            ret(if s.borrow().made.contains(&id) {
                destination
            } else {
                source
            })
        });
        e.register_double(OBJECT_MAP_CLEAR_AND_DEALLOCATE, |_, _| Ret::default());

        let m = Rc::clone(&model);
        e.register_double(DATA_ARRAY_GET_TYPE, move |e, a| {
            let id = e.mem.u32(a[0]);
            ret(m.borrow().arrays[id as usize - 1].kind)
        });
        let m = Rc::clone(&model);
        e.register_double(DATA_ARRAY_GET_CLASS, move |e, a| {
            let id = e.mem.u32(a[0]);
            e.mem
                .set_u32(a[1], m.borrow().arrays[id as usize - 1].class);
            ret(a[1])
        });
        let m = Rc::clone(&model);
        e.register_double(DATA_ARRAY_SET_SIZE, move |e, a| {
            let id = e.mem.u32(a[0]) as usize;
            let mut model = m.borrow_mut();
            let (kind, class) = (model.arrays[id - 1].kind, model.arrays[id - 1].class);
            let wanted = a[1] as usize;
            while model.arrays[id - 1].elements.len() < wanted {
                let value = if kind == 9 {
                    let count = model.classes[class as usize - 1].members.len();
                    model.objects.push(ObjectModel {
                        class,
                        values: vec![Val::Int(0); count],
                    });
                    Val::Object(model.objects.len() as u32)
                } else {
                    Val::Int(0)
                };
                model.arrays[id - 1].elements.push(value);
            }
            model.arrays[id - 1].elements.truncate(wanted);
            Ret::default()
        });
        let m = Rc::clone(&model);
        e.register_double(DATA_ARRAY_SWIZZLE_OBJECT_MEMBER, move |e, a| {
            let id = e.mem.u32(a[0]) as usize;
            let mut model = m.borrow_mut();
            let view: Vec<(u32, u32)> = model.arrays[id - 1]
                .elements
                .iter()
                .map(|element| match element {
                    Val::Object(object) => (*object, model.member_index(*object, a[2]).unwrap()),
                    _ => panic!("not an array of structs"),
                })
                .collect();
            model.arrays.push(ArrayModel {
                kind: 0,
                class: 0,
                elements: vec![Val::Int(0); view.len()],
                view,
            });
            e.mem.set_u32(a[1], model.arrays.len() as u32);
            ret(a[1])
        });

        for (get_type, in_array) in [(ARRAY_VALUE_GET_TYPE, true), (OBJECT_VALUE_GET_TYPE, false)] {
            let m = Rc::clone(&model);
            e.register_double(get_type, move |e, a| {
                let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
                ret(match m.borrow().value(container, index, in_array) {
                    Val::Int(_) => 2,
                    Val::Real(_) => 3,
                    Val::Vector(_) => 4,
                    Val::Object(_) => 8,
                    Val::Text(_) => 10,
                    Val::Array(_) => 0,
                })
            });
        }
        for in_array in [false, true] {
            let (set_int, set_real, set_vec, set_object, set_string) = if in_array {
                (
                    ARRAY_VALUE_SET_INT,
                    ARRAY_VALUE_SET_REAL,
                    ARRAY_VALUE_SET_VEC,
                    ARRAY_VALUE_SET_OBJECT,
                    ARRAY_VALUE_SET_STRING,
                )
            } else {
                (
                    OBJECT_VALUE_SET_INT,
                    OBJECT_VALUE_SET_REAL,
                    OBJECT_VALUE_SET_VEC,
                    OBJECT_VALUE_SET_OBJECT,
                    OBJECT_VALUE_SET_STRING,
                )
            };
            let m = Rc::clone(&model);
            e.register_double(set_int, move |e, a| {
                let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
                m.borrow_mut()
                    .set_value(container, index, in_array, Val::Int(a[1] as i32));
                Ret::default()
            });
            let m = Rc::clone(&model);
            e.register_double(set_real, move |e, a| {
                let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
                m.borrow_mut().set_value(
                    container,
                    index,
                    in_array,
                    Val::Real(f32::from_bits(a[1])),
                );
                Ret::default()
            });
            let m = Rc::clone(&model);
            e.register_double(set_vec, move |e, a| {
                let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
                m.borrow_mut()
                    .set_value(container, index, in_array, Val::Vector(a[1]));
                Ret::default()
            });
            let m = Rc::clone(&model);
            e.register_double(set_object, move |e, a| {
                let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
                let object = e.mem.u32(a[1]);
                m.borrow_mut()
                    .set_value(container, index, in_array, Val::Object(object));
                Ret::default()
            });
            let m = Rc::clone(&model);
            e.register_double(set_string, move |e, a| {
                let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
                m.borrow_mut()
                    .set_value(container, index, in_array, Val::Text(a[1]));
                Ret::default()
            });
        }

        let cloner = e.mem.alloc(0x14);
        e.mem.set_u32(cloner, destination);
        e.mem.set_u32(cloner + 4, source);
        let objects: Ptr<HkMapBase> = Ptr::new(cloner + 8);
        e.set(objects, HkMapBase::m_elem, 0);
        e.set(objects, HkMapBase::m_numElems, 0);
        e.set(objects, HkMapBase::m_hashMod, -1);
        let allocator = router_allocator(e, 0x10);
        e.call(0x00dc_3bd0, &args![cloner + 8, allocator, 0u32]);
        Worlds {
            source,
            destination,
            vtable,
            cloner,
            state,
        }
    }
    fn shapes(f: &mut Fixture, w: &Worlds) -> Shapes {
        let names: Vec<u32> = ["Shape", "Part", "size", "part", "weight"]
            .iter()
            .map(|n| f.text(n))
            .collect();
        let weight = f.member(names[4], 2, 0, 0);
        let part = w.source_class(f, names[1], 0, vec![weight]);
        let members = vec![f.member(names[2], 2, 0, 0), f.member(names[3], 8, part, 0)];
        let class = w.source_class(f, names[0], 0, members);
        let inner = f.object(part, vec![Val::Int(99)]);
        let object = f.object(class, vec![Val::Int(5), Val::Object(inner)]);
        Shapes {
            class,
            size: names[2],
            part: names[3],
            object,
            inner,
        }
    }
    const CLASS_COUNT_SLOT: u32 = 0x0900_0a24;
    const CLASS_MEMBER_SLOT: u32 = 0x0900_0a28;
    const CLASS_NAME_SLOT: u32 = 0x0900_0a08;
    #[derive(Default)]
    struct CloneState {
        made: Vec<u32>,

        defined: Vec<Vec<u8>>,

        contents: u32,
    }
    const DESTINATION_ARRAY_SLOT: u32 = 0x0900_0c14;
    const DESTINATION_DEFINE_SLOT: u32 = 0x0900_0c0c;
    const DESTINATION_FIND_SLOT: u32 = 0x0900_0c24;
    const DESTINATION_GET_OBJECT_SLOT: u32 = 0x0900_0c28;
    const DESTINATION_OBJECT_SLOT: u32 = 0x0900_0c10;
    const SOURCE_CONTENTS_SLOT: u32 = 0x0900_0b1c;
    const SOURCE_FIND_SLOT: u32 = 0x0900_0b24;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Shapes {
        class: u32,
        size: u32,
        part: u32,
        object: u32,
        inner: u32,
    }
    struct Worlds {
        source: u32,
        destination: u32,
        vtable: u32,
        cloner: u32,
        state: Shared<CloneState>,
    }
    fn find_named(e: &Engine, model: &Model, made: &[u32], in_destination: bool, name: u32) -> u32 {
        let wanted = e.mem.cstr(name);
        (1..=model.classes.len() as u32)
            .filter(|id| made.contains(id) == in_destination)
            .find(|id| {
                let class = model.classes[*id as usize - 1].name;
                class != 0 && e.mem.cstr(class) == wanted
            })
            .unwrap_or(0)
    }
    fn push_spaced_class(model: &mut Model, class: ClassModel) -> u32 {
        while model.classes.len() < 0xfff || model.classes.len() % 8 != 7 {
            model.classes.push(ClassModel {
                name: 0,
                parent: 0,
                version: 0,
                members: Vec::new(),
            });
        }
        model.classes.push(class);
        model.classes.len() as u32
    }
    fn world_object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for &(slot, double) in slots {
            e.mem.set_u32(vtable + slot, double);
        }
        let world = e.mem.alloc(8);
        e.mem.set_u32(world, vtable);
        world
    }
    fn member_info(f: &mut Fixture, name: u32, type_word: u32, class: u32, tuple: u32) -> u32 {
        let record = f.e.mem.alloc(0x14);
        f.e.mem.set_u32(record, name);
        f.e.mem.set_u32(record + 8, type_word);
        f.e.mem.set_u32(record + 0xc, class);
        f.e.mem.set_u32(record + 0x10, tuple);
        record
    }
    const NOT_OWNED: u32 = 0x8000_0000;
    fn floats(e: &mut Engine, values: &[f32]) -> u32 {
        let block = e.mem.alloc(4 * values.len() as u32);
        for (n, value) in values.iter().enumerate() {
            e.mem.set_f32(block + 4 * n as u32, *value);
        }
        block
    }
    fn value_at(f: &mut Fixture, container: u32, index: u32) -> u32 {
        let block = f.e.mem.alloc(8);
        f.e.mem.set_u32(block, container);
        f.e.mem.set_u32(block + 4, index);
        block
    }
    #[test]
    fn copier_copy_into_native_array() {
        Diff::new(entry!(
            0x00dc_1d30,
            agent_ops::hkdataobjectutil::copier_copy_into_native_array(
                Ptr<Copier>,
                Ptr<HkArrayBase>,
                Ptr<HkClassMember>,
                Ptr,
            ) -> u32
        ))
        .goes_by_address(&[0x00db_ac00])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let flag: u32 = 0;

            e.map(0x010d_6000, 0x1000);
            e.map(0x0126_8000, 0x1000);

            install_router(e);
            install_arrays(e);
            let model: Shared<Model> = Rc::new(RefCell::new(Model::default()));
            install_model(e, &model);
            let natives: Shared<Natives> = Rc::new(RefCell::new(Natives {
                next: 0x0a00_0000,
                ..Natives::default()
            }));

            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_NAME, move |_, a| {
                ret(n.borrow().classes[&a[0]].name)
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_PARENT, move |_, a| {
                ret(n.borrow().classes[&a[0]].parent)
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_NUM_DECLARED_MEMBERS, move |_, a| {
                ret(n.borrow().classes[&a[0]].members.len() as u32)
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_DECLARED_MEMBER, move |_, a| {
                ret(n.borrow().classes[&a[0]].members[a[1] as usize])
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_OBJECT_SIZE, move |_, a| {
                ret(n.borrow().classes[&a[0]].size)
            });
            e.register(CLASS_GET_DESCRIBED_VERSION, |_, _| Ret::default());
            e.register(CLASS_HAS_VTABLE, |e, a| {
                e.mem.set_u8(a[1], 0);
                ret(a[1])
            });
            e.register(CLASS_IS_SUPER_CLASS, |e, a| {
                e.mem.set_u8(a[1], 0);
                ret(a[1])
            });
            e.register(MEMBER_GET_CLASS, |e, a| ret(e.mem.u32(a[0] + 4)));
            e.register(MEMBER_GET_CSTYLE_ARRAY_SIZE, |e, a| {
                ret(i32::from(e.mem.i16(a[0] + 0xe)) as u32)
            });
            let n = Rc::clone(&natives);
            e.register_double(MEMBER_GET_SIZE_IN_BYTES, move |_, a| {
                ret(n.borrow().sizes_in_bytes[&a[0]] as u32)
            });
            e.register(MEMBER_GET_ATTRIBUTE, |_, _| ret(0));
            e.register_double(MEMBER_CALL_00D86BC0, |_, _| Ret::default());

            let n = Rc::clone(&natives);
            e.register_double(REGISTRY_SLOT, move |_, a| {
                ret(n.borrow().by_name.get(&a[1]).copied().unwrap_or(0))
            });
            let registry_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(registry_vtable + 0x10, REGISTRY_SLOT);
            let registry = e.mem.alloc(8);
            e.mem.set_u32(registry, registry_vtable);

            let references: Shared<HashMap<u32, i32>> = Rc::new(RefCell::new(HashMap::new()));
            let counts = Rc::clone(&references);
            e.register_double(ADD_REFERENCE, move |_, a| {
                *counts.borrow_mut().entry(a[0]).or_insert(0) += 1;
                Ret::default()
            });
            let counts = Rc::clone(&references);
            e.register_double(REMOVE_REFERENCE, move |_, a| {
                *counts.borrow_mut().entry(a[0]).or_insert(0) -= 1;
                Ret::default()
            });

            e.register_double(STRING_DUP, |e, a| {
                let copy = e.mem.alloc(16);
                let text = e.mem.cstr(a[0]);
                e.mem.set_cstr(copy, &text);
                ret(copy)
            });
            e.register(STRING_COMPARE, |e, a| {
                ret(u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])))
            });
            e.register(POINTER_MAP_RESERVE, |_, _| Ret::default());
            e.register(POINTER_MAP_CLEAR_AND_DEALLOCATE, |_, _| Ret::default());
            e.register(POINTER_MAP_GET_WITH_DEFAULT, |_, a| ret(a[2]));
            let package = e.mem.alloc(0x80);
            let copier = e.mem.alloc(0x30);
            e.call(0x00dc_4f20, &args![copier, registry, flag]);
            e.mem.set_u32(copier + 4, package);

            let mut f = Fixture {
                e,
                model,
                natives,
                copier,
                package,
                references,
            };

            let (_result, _dest, _) = copy_into(&mut f, 7, vec![]);

            let member = f.e.mem.alloc(0x18);
            f.e.mem.set_u8(member + 0xc, 0x1a);
            let dest = f.e.mem.alloc(12);
            f.e.mem.set_u32(dest + 8, 0x1234);
            let array = f.array(1, 0, vec![]);
            let handle = f.handle(array);
            let copier = f.copier;
            args![copier, dest, member, handle].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn copier_fill_native_members() {
        Diff::new(entry!(
            0x00dc_2d60,
            agent_ops::hkdataobjectutil::copier_fill_native_members(Ptr<Copier>, u32, Ptr) -> u32
        ))
        .goes_by_address(&[
            0x00db_a850,
            0x00db_a680,
            0x00db_a660,
            0x00d4_6f70,
            0x00d4_6f80,
            0x00db_a910,
            0x00db_a870,
            0x00d8_6940,
            0x00d8_6980,
            0x00d8_6920,
            0x00db_afb0,
            0x00dc_1d30,
            0x00db_ab70,
            0x00cb_1410,
            0x00c8_5750,
            0x00c9_0940,
            0x00db_ac00,
            0x00db_ab90,
            0x00d4_6d50,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let flag: u32 = 0;

            e.map(0x010d_6000, 0x1000);
            e.map(0x0126_8000, 0x1000);

            install_router(e);
            install_arrays(e);
            let model: Shared<Model> = Rc::new(RefCell::new(Model::default()));
            install_model(e, &model);
            let natives: Shared<Natives> = Rc::new(RefCell::new(Natives {
                next: 0x0a00_0000,
                ..Natives::default()
            }));

            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_NAME, move |_, a| {
                ret(n.borrow().classes[&a[0]].name)
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_PARENT, move |_, a| {
                ret(n.borrow().classes[&a[0]].parent)
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_NUM_DECLARED_MEMBERS, move |_, a| {
                ret(n.borrow().classes[&a[0]].members.len() as u32)
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_DECLARED_MEMBER, move |_, a| {
                ret(n.borrow().classes[&a[0]].members[a[1] as usize])
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_OBJECT_SIZE, move |_, a| {
                ret(n.borrow().classes[&a[0]].size)
            });
            e.register(CLASS_GET_DESCRIBED_VERSION, |_, _| Ret::default());
            e.register(CLASS_HAS_VTABLE, |e, a| {
                e.mem.set_u8(a[1], 0);
                ret(a[1])
            });
            e.register(CLASS_IS_SUPER_CLASS, |e, a| {
                e.mem.set_u8(a[1], 0);
                ret(a[1])
            });
            e.register(MEMBER_GET_CLASS, |e, a| ret(e.mem.u32(a[0] + 4)));
            e.register(MEMBER_GET_CSTYLE_ARRAY_SIZE, |e, a| {
                ret(i32::from(e.mem.i16(a[0] + 0xe)) as u32)
            });
            let n = Rc::clone(&natives);
            e.register_double(MEMBER_GET_SIZE_IN_BYTES, move |_, a| {
                ret(n.borrow().sizes_in_bytes[&a[0]] as u32)
            });
            e.register(MEMBER_GET_ATTRIBUTE, |_, _| ret(0));
            e.register_double(MEMBER_CALL_00D86BC0, |_, _| Ret::default());

            let n = Rc::clone(&natives);
            e.register_double(REGISTRY_SLOT, move |_, a| {
                ret(n.borrow().by_name.get(&a[1]).copied().unwrap_or(0))
            });
            let registry_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(registry_vtable + 0x10, REGISTRY_SLOT);
            let registry = e.mem.alloc(8);
            e.mem.set_u32(registry, registry_vtable);

            let references: Shared<HashMap<u32, i32>> = Rc::new(RefCell::new(HashMap::new()));
            let counts = Rc::clone(&references);
            e.register_double(ADD_REFERENCE, move |_, a| {
                *counts.borrow_mut().entry(a[0]).or_insert(0) += 1;
                Ret::default()
            });
            let counts = Rc::clone(&references);
            e.register_double(REMOVE_REFERENCE, move |_, a| {
                *counts.borrow_mut().entry(a[0]).or_insert(0) -= 1;
                Ret::default()
            });

            e.register_double(STRING_DUP, |e, a| {
                let copy = e.mem.alloc(16);
                let text = e.mem.cstr(a[0]);
                e.mem.set_cstr(copy, &text);
                ret(copy)
            });
            e.register(STRING_COMPARE, |e, a| {
                ret(u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])))
            });
            e.register(POINTER_MAP_RESERVE, |_, _| Ret::default());
            e.register(POINTER_MAP_CLEAR_AND_DEALLOCATE, |_, _| Ret::default());
            e.register(POINTER_MAP_GET_WITH_DEFAULT, |_, a| ret(a[2]));
            let package = e.mem.alloc(0x80);
            let copier = e.mem.alloc(0x30);
            e.call(0x00dc_4f20, &args![copier, registry, flag]);
            e.mem.set_u32(copier + 4, package);

            let mut f = Fixture {
                e,
                model,
                natives,
                copier,
                package,
                references,
            };
            let names: Vec<u32> = [
                "flag", "count", "ratio", "items", "name", "absent", "three", "kind",
            ]
            .iter()
            .map(|n| f.text(n))
            .collect();
            let title = f.text("Title");
            let class_name = f.text("N");

            let data_members = [
                (0usize, 1u32),
                (1, 7),
                (2, 3),
                (3, 0x11),
                (4, 10),
                (6, 0x11),
                (7, 1),
            ];
            let members: Vec<MemberModel> = data_members
                .iter()
                .map(|&(n, kind)| f.member(names[n], kind, 0, 0))
                .collect();
            let class = f.class(class_name, members);
            let items = f.array(1, 0, vec![Val::Int(10), Val::Int(20), Val::Int(30)]);
            let three = f.array(1, 0, vec![Val::Int(1), Val::Int(2), Val::Int(3)]);
            let object = f.object(
                class,
                vec![
                    Val::Int(1),
                    Val::Int(5),
                    Val::Real(2.5),
                    Val::Array(items),
                    Val::Text(title),
                    Val::Array(three),
                    Val::Int(9),
                ],
            );

            let natives = [
                f.native_member(names[0], 1, 0, 0, 0x00, 0, 0, 1),
                f.native_member(names[1], 7, 0, 0, 0x04, 0, 0, 4),
                f.native_member(names[2], 0xb, 0, 0, 0x08, 0, 0, 4),
                f.native_member(names[3], 0x16, 7, 0, 0x10, 0, 0, 12),
                f.native_member(names[4], 0x14, 2, 0, 0x1c, 0, 0, 4),
                f.native_member(names[5], 0x16, 7, 0, 0x28, 0, 0, 12),
                f.native_member(names[6], 7, 0, 3, 0x38, 0, 0, 12),
                f.native_member(names[7], 0x18, 7, 0, 0x44, 0, 0x77, 4),
            ];
            f.native_class(class_name, 0, natives.to_vec(), 0x50);
            let target = f.e.mem.alloc(0x60);
            let handle = f.handle(object);
            let copier = f.copier;
            args![copier, target, handle].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_object_util_to_object_with_registry() {
        Diff::new(entry!(0x00dc_32c0, agent_ops::hkdataobjectutil::hk_data_object_util_to_object_with_registry(Ptr, Ptr, Ptr) -> u32)).goes_by_address(&[0x00dc_4710,0x00dc_43a0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let flag: u32 = 1;


        e.map(0x010d_6000, 0x1000);
        e.map(0x0126_8000, 0x1000);


        install_router(e);
        install_arrays(e);
        let model: Shared<Model> = Rc::new(RefCell::new(Model::default()));
        install_model(e, &model);
        let natives: Shared<Natives> = Rc::new(RefCell::new(Natives {
            next: 0x0a00_0000,
            ..Natives::default()
        }));

        let n = Rc::clone(&natives);
        e.register_double(CLASS_GET_NAME, move |_, a| {
            ret(n.borrow().classes[&a[0]].name)
        });
        let n = Rc::clone(&natives);
        e.register_double(CLASS_GET_PARENT, move |_, a| {
            ret(n.borrow().classes[&a[0]].parent)
        });
        let n = Rc::clone(&natives);
        e.register_double(CLASS_GET_NUM_DECLARED_MEMBERS, move |_, a| {
            ret(n.borrow().classes[&a[0]].members.len() as u32)
        });
        let n = Rc::clone(&natives);
        e.register_double(CLASS_GET_DECLARED_MEMBER, move |_, a| {
            ret(n.borrow().classes[&a[0]].members[a[1] as usize])
        });
        let n = Rc::clone(&natives);
        e.register_double(CLASS_GET_OBJECT_SIZE, move |_, a| {
            ret(n.borrow().classes[&a[0]].size)
        });
        e.register(CLASS_GET_DESCRIBED_VERSION, |_, _| Ret::default());
        e.register(CLASS_HAS_VTABLE, |e, a| {
            e.mem.set_u8(a[1], 0);
            ret(a[1])
        });
        e.register(CLASS_IS_SUPER_CLASS, |e, a| {
            e.mem.set_u8(a[1], 0);
            ret(a[1])
        });
        e.register(MEMBER_GET_CLASS, |e, a| ret(e.mem.u32(a[0] + 4)));
        e.register(MEMBER_GET_CSTYLE_ARRAY_SIZE, |e, a| {
            ret(i32::from(e.mem.i16(a[0] + 0xe)) as u32)
        });
        let n = Rc::clone(&natives);
        e.register_double(MEMBER_GET_SIZE_IN_BYTES, move |_, a| {
            ret(n.borrow().sizes_in_bytes[&a[0]] as u32)
        });
        e.register(MEMBER_GET_ATTRIBUTE, |_, _| ret(0));
        e.register_double(MEMBER_CALL_00D86BC0, |_, _| Ret::default());

        let n = Rc::clone(&natives);
        e.register_double(REGISTRY_SLOT, move |_, a| {
            ret(n.borrow().by_name.get(&a[1]).copied().unwrap_or(0))
        });
        let registry_vtable = e.mem.alloc(0x20);
        e.mem.set_u32(registry_vtable + 0x10, REGISTRY_SLOT);
        let registry = e.mem.alloc(8);
        e.mem.set_u32(registry, registry_vtable);

        let references: Shared<HashMap<u32, i32>> = Rc::new(RefCell::new(HashMap::new()));
        let counts = Rc::clone(&references);
        e.register_double(ADD_REFERENCE, move |_, a| {
            *counts.borrow_mut().entry(a[0]).or_insert(0) += 1;
            Ret::default()
        });
        let counts = Rc::clone(&references);
        e.register_double(REMOVE_REFERENCE, move |_, a| {
            *counts.borrow_mut().entry(a[0]).or_insert(0) -= 1;
            Ret::default()
        });

        e.register_double(STRING_DUP, |e, a| {
            let copy = e.mem.alloc(16);
            let text = e.mem.cstr(a[0]);
            e.mem.set_cstr(copy, &text);
            ret(copy)
        });
        e.register(STRING_COMPARE, |e, a| {
            ret(u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])))
        });
        e.register(POINTER_MAP_RESERVE, |_, _| Ret::default());
        e.register(POINTER_MAP_CLEAR_AND_DEALLOCATE, |_, _| Ret::default());
        e.register(POINTER_MAP_GET_WITH_DEFAULT, |_, a| ret(a[2]));
        let package = e.mem.alloc(0x80);
        let copier = e.mem.alloc(0x30);
        e.call(0x00dc_4f20, &args![copier, registry, flag]);
        e.mem.set_u32(copier + 4, package);

        let mut f = Fixture { e, model,
            natives,
            copier,
            package,
            references,
        };
        let (root, _, _root_hk, _) = child_and_root(&mut f);
        let conversion = install_conversion(&mut f, 1, 0);
        let registry = f.e.mem.u32(f.copier);
        let handle = f.handle(root);
        let _before = f.references.borrow()[&registry];
args![handle, registry, conversion.finisher].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_data_object_util_to_resource_with_registry() {
        Diff::new(entry!(0x00dc_3300, agent_ops::hkdataobjectutil::hk_data_object_util_to_resource_with_registry(Ptr, Ptr) -> u32)).goes_by_address(&[0x00db_a980,0x00c8_5750,0x00e0_5700,0x00db_a850,0x00db_a6c0,0x00db_a660,0x00dc_35e0,0x00db_a680,0x00d4_6d40,0x00db_a7f0,0x00e0_5100,0x00dc_43a0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let flag: u32 = 0;


        e.map(0x010d_6000, 0x1000);
        e.map(0x0126_8000, 0x1000);


        install_router(e);
        install_arrays(e);
        let model: Shared<Model> = Rc::new(RefCell::new(Model::default()));
        install_model(e, &model);
        let natives: Shared<Natives> = Rc::new(RefCell::new(Natives {
            next: 0x0a00_0000,
            ..Natives::default()
        }));

        let n = Rc::clone(&natives);
        e.register_double(CLASS_GET_NAME, move |_, a| {
            ret(n.borrow().classes[&a[0]].name)
        });
        let n = Rc::clone(&natives);
        e.register_double(CLASS_GET_PARENT, move |_, a| {
            ret(n.borrow().classes[&a[0]].parent)
        });
        let n = Rc::clone(&natives);
        e.register_double(CLASS_GET_NUM_DECLARED_MEMBERS, move |_, a| {
            ret(n.borrow().classes[&a[0]].members.len() as u32)
        });
        let n = Rc::clone(&natives);
        e.register_double(CLASS_GET_DECLARED_MEMBER, move |_, a| {
            ret(n.borrow().classes[&a[0]].members[a[1] as usize])
        });
        let n = Rc::clone(&natives);
        e.register_double(CLASS_GET_OBJECT_SIZE, move |_, a| {
            ret(n.borrow().classes[&a[0]].size)
        });
        e.register(CLASS_GET_DESCRIBED_VERSION, |_, _| Ret::default());
        e.register(CLASS_HAS_VTABLE, |e, a| {
            e.mem.set_u8(a[1], 0);
            ret(a[1])
        });
        e.register(CLASS_IS_SUPER_CLASS, |e, a| {
            e.mem.set_u8(a[1], 0);
            ret(a[1])
        });
        e.register(MEMBER_GET_CLASS, |e, a| ret(e.mem.u32(a[0] + 4)));
        e.register(MEMBER_GET_CSTYLE_ARRAY_SIZE, |e, a| {
            ret(i32::from(e.mem.i16(a[0] + 0xe)) as u32)
        });
        let n = Rc::clone(&natives);
        e.register_double(MEMBER_GET_SIZE_IN_BYTES, move |_, a| {
            ret(n.borrow().sizes_in_bytes[&a[0]] as u32)
        });
        e.register(MEMBER_GET_ATTRIBUTE, |_, _| ret(0));
        e.register_double(MEMBER_CALL_00D86BC0, |_, _| Ret::default());

        let n = Rc::clone(&natives);
        e.register_double(REGISTRY_SLOT, move |_, a| {
            ret(n.borrow().by_name.get(&a[1]).copied().unwrap_or(0))
        });
        let registry_vtable = e.mem.alloc(0x20);
        e.mem.set_u32(registry_vtable + 0x10, REGISTRY_SLOT);
        let registry = e.mem.alloc(8);
        e.mem.set_u32(registry, registry_vtable);

        let references: Shared<HashMap<u32, i32>> = Rc::new(RefCell::new(HashMap::new()));
        let counts = Rc::clone(&references);
        e.register_double(ADD_REFERENCE, move |_, a| {
            *counts.borrow_mut().entry(a[0]).or_insert(0) += 1;
            Ret::default()
        });
        let counts = Rc::clone(&references);
        e.register_double(REMOVE_REFERENCE, move |_, a| {
            *counts.borrow_mut().entry(a[0]).or_insert(0) -= 1;
            Ret::default()
        });

        e.register_double(STRING_DUP, |e, a| {
            let copy = e.mem.alloc(16);
            let text = e.mem.cstr(a[0]);
            e.mem.set_cstr(copy, &text);
            ret(copy)
        });
        e.register(STRING_COMPARE, |e, a| {
            ret(u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])))
        });
        e.register(POINTER_MAP_RESERVE, |_, _| Ret::default());
        e.register(POINTER_MAP_CLEAR_AND_DEALLOCATE, |_, _| Ret::default());
        e.register(POINTER_MAP_GET_WITH_DEFAULT, |_, a| ret(a[2]));
        let package = e.mem.alloc(0x80);
        let copier = e.mem.alloc(0x30);
        e.call(0x00dc_4f20, &args![copier, registry, flag]);
        e.mem.set_u32(copier + 4, package);

        let mut f = Fixture { e, model,
            natives,
            copier,
            package,
            references,
        };
        let (root, _, _root_hk, _child_hk) = child_and_root(&mut f);
        install_world(&mut f);
        f.e.register(PACKFILE_DATA_CONSTRUCT, |_, a| ret(a[0]));
        f.e.register_double(PACKFILE_DATA_SET_CONTENTS, |_, _| Ret::default());
        f.e.register_double(POINTER_MAP_INSERT_00CB1870, |_, _| Ret::default());
        let registry = f.e.mem.u32(f.copier);
        let handle = f.handle(root);
args![handle, registry].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_data_object_util_deep_copy_world() {
        Diff::new(entry!(0x00dc_3550, agent_ops::hkdataobjectutil::hk_data_object_util_deep_copy_world(Ptr, Ptr) -> u32)).goes_by_address(&[0x00c8_5750,0x00dc_3bd0,0x00dc_5970,0x00db_a7f0,0x00d5_f640]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let flag: u32 = 0;


        e.map(0x010d_6000, 0x1000);
        e.map(0x0126_8000, 0x1000);


        install_router(e);
        install_arrays(e);
        let model: Shared<Model> = Rc::new(RefCell::new(Model::default()));
        install_model(e, &model);
        let natives: Shared<Natives> = Rc::new(RefCell::new(Natives {
            next: 0x0a00_0000,
            ..Natives::default()
        }));

        let n = Rc::clone(&natives);
        e.register_double(CLASS_GET_NAME, move |_, a| {
            ret(n.borrow().classes[&a[0]].name)
        });
        let n = Rc::clone(&natives);
        e.register_double(CLASS_GET_PARENT, move |_, a| {
            ret(n.borrow().classes[&a[0]].parent)
        });
        let n = Rc::clone(&natives);
        e.register_double(CLASS_GET_NUM_DECLARED_MEMBERS, move |_, a| {
            ret(n.borrow().classes[&a[0]].members.len() as u32)
        });
        let n = Rc::clone(&natives);
        e.register_double(CLASS_GET_DECLARED_MEMBER, move |_, a| {
            ret(n.borrow().classes[&a[0]].members[a[1] as usize])
        });
        let n = Rc::clone(&natives);
        e.register_double(CLASS_GET_OBJECT_SIZE, move |_, a| {
            ret(n.borrow().classes[&a[0]].size)
        });
        e.register(CLASS_GET_DESCRIBED_VERSION, |_, _| Ret::default());
        e.register(CLASS_HAS_VTABLE, |e, a| {
            e.mem.set_u8(a[1], 0);
            ret(a[1])
        });
        e.register(CLASS_IS_SUPER_CLASS, |e, a| {
            e.mem.set_u8(a[1], 0);
            ret(a[1])
        });
        e.register(MEMBER_GET_CLASS, |e, a| ret(e.mem.u32(a[0] + 4)));
        e.register(MEMBER_GET_CSTYLE_ARRAY_SIZE, |e, a| {
            ret(i32::from(e.mem.i16(a[0] + 0xe)) as u32)
        });
        let n = Rc::clone(&natives);
        e.register_double(MEMBER_GET_SIZE_IN_BYTES, move |_, a| {
            ret(n.borrow().sizes_in_bytes[&a[0]] as u32)
        });
        e.register(MEMBER_GET_ATTRIBUTE, |_, _| ret(0));
        e.register_double(MEMBER_CALL_00D86BC0, |_, _| Ret::default());

        let n = Rc::clone(&natives);
        e.register_double(REGISTRY_SLOT, move |_, a| {
            ret(n.borrow().by_name.get(&a[1]).copied().unwrap_or(0))
        });
        let registry_vtable = e.mem.alloc(0x20);
        e.mem.set_u32(registry_vtable + 0x10, REGISTRY_SLOT);
        let registry = e.mem.alloc(8);
        e.mem.set_u32(registry, registry_vtable);

        let references: Shared<HashMap<u32, i32>> = Rc::new(RefCell::new(HashMap::new()));
        let counts = Rc::clone(&references);
        e.register_double(ADD_REFERENCE, move |_, a| {
            *counts.borrow_mut().entry(a[0]).or_insert(0) += 1;
            Ret::default()
        });
        let counts = Rc::clone(&references);
        e.register_double(REMOVE_REFERENCE, move |_, a| {
            *counts.borrow_mut().entry(a[0]).or_insert(0) -= 1;
            Ret::default()
        });

        e.register_double(STRING_DUP, |e, a| {
            let copy = e.mem.alloc(16);
            let text = e.mem.cstr(a[0]);
            e.mem.set_cstr(copy, &text);
            ret(copy)
        });
        e.register(STRING_COMPARE, |e, a| {
            ret(u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])))
        });
        e.register(POINTER_MAP_RESERVE, |_, _| Ret::default());
        e.register(POINTER_MAP_CLEAR_AND_DEALLOCATE, |_, _| Ret::default());
        e.register(POINTER_MAP_GET_WITH_DEFAULT, |_, a| ret(a[2]));
        let package = e.mem.alloc(0x80);
        let copier = e.mem.alloc(0x30);
        e.call(0x00dc_4f20, &args![copier, registry, flag]);
        e.mem.set_u32(copier + 4, package);

        let mut f = Fixture { e, model,
            natives,
            copier,
            package,
            references,
        };
        let w = install_clone(&mut f);
        let shape = shapes(&mut f, &w);
        w.state.borrow_mut().contents = shape.object;
args![w.destination, w.source].to_vec()
}).run().assert_same();
    }

    #[test]
    fn copier_get_member_class_and_check() {
        Diff::new(entry!(
            0x00dc_3a80,
            agent_ops::hkdataobjectutil::copier_get_member_class_and_check(
                Ptr<Copier>,
                Ptr<HkClassMember>,
                Ptr,
            ) -> u32
        ))
        .goes_by_address(&[
            0x00db_a980,
            0x00d8_6920,
            0x00db_a850,
            0x00db_a680,
            0x00db_a660,
            0x00d4_6d40,
            0x00cb_0fa0,
            0x00d4_6d80,
            0x00d8_6960,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let flag: u32 = 0;

            e.map(0x010d_6000, 0x1000);
            e.map(0x0126_8000, 0x1000);

            install_router(e);
            install_arrays(e);
            let model: Shared<Model> = Rc::new(RefCell::new(Model::default()));
            install_model(e, &model);
            let natives: Shared<Natives> = Rc::new(RefCell::new(Natives {
                next: 0x0a00_0000,
                ..Natives::default()
            }));

            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_NAME, move |_, a| {
                ret(n.borrow().classes[&a[0]].name)
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_PARENT, move |_, a| {
                ret(n.borrow().classes[&a[0]].parent)
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_NUM_DECLARED_MEMBERS, move |_, a| {
                ret(n.borrow().classes[&a[0]].members.len() as u32)
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_DECLARED_MEMBER, move |_, a| {
                ret(n.borrow().classes[&a[0]].members[a[1] as usize])
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_OBJECT_SIZE, move |_, a| {
                ret(n.borrow().classes[&a[0]].size)
            });
            e.register(CLASS_GET_DESCRIBED_VERSION, |_, _| Ret::default());
            e.register(CLASS_HAS_VTABLE, |e, a| {
                e.mem.set_u8(a[1], 0);
                ret(a[1])
            });
            e.register(CLASS_IS_SUPER_CLASS, |e, a| {
                e.mem.set_u8(a[1], 0);
                ret(a[1])
            });
            e.register(MEMBER_GET_CLASS, |e, a| ret(e.mem.u32(a[0] + 4)));
            e.register(MEMBER_GET_CSTYLE_ARRAY_SIZE, |e, a| {
                ret(i32::from(e.mem.i16(a[0] + 0xe)) as u32)
            });
            let n = Rc::clone(&natives);
            e.register_double(MEMBER_GET_SIZE_IN_BYTES, move |_, a| {
                ret(n.borrow().sizes_in_bytes[&a[0]] as u32)
            });
            e.register(MEMBER_GET_ATTRIBUTE, |_, _| ret(0));
            e.register_double(MEMBER_CALL_00D86BC0, |_, _| Ret::default());

            let n = Rc::clone(&natives);
            e.register_double(REGISTRY_SLOT, move |_, a| {
                ret(n.borrow().by_name.get(&a[1]).copied().unwrap_or(0))
            });
            let registry_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(registry_vtable + 0x10, REGISTRY_SLOT);
            let registry = e.mem.alloc(8);
            e.mem.set_u32(registry, registry_vtable);

            let references: Shared<HashMap<u32, i32>> = Rc::new(RefCell::new(HashMap::new()));
            let counts = Rc::clone(&references);
            e.register_double(ADD_REFERENCE, move |_, a| {
                *counts.borrow_mut().entry(a[0]).or_insert(0) += 1;
                Ret::default()
            });
            let counts = Rc::clone(&references);
            e.register_double(REMOVE_REFERENCE, move |_, a| {
                *counts.borrow_mut().entry(a[0]).or_insert(0) -= 1;
                Ret::default()
            });

            e.register_double(STRING_DUP, |e, a| {
                let copy = e.mem.alloc(16);
                let text = e.mem.cstr(a[0]);
                e.mem.set_cstr(copy, &text);
                ret(copy)
            });
            e.register(STRING_COMPARE, |e, a| {
                ret(u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])))
            });
            e.register(POINTER_MAP_RESERVE, |_, _| Ret::default());
            e.register(POINTER_MAP_CLEAR_AND_DEALLOCATE, |_, _| Ret::default());
            e.register(POINTER_MAP_GET_WITH_DEFAULT, |_, a| ret(a[2]));
            let package = e.mem.alloc(0x80);
            let copier = e.mem.alloc(0x30);
            e.call(0x00dc_4f20, &args![copier, registry, flag]);
            e.mem.set_u32(copier + 4, package);

            let mut f = Fixture {
                e,
                model,
                natives,
                copier,
                package,
                references,
            };
            let (_, child, _, child_hk) = child_and_root(&mut f);
            let other_name = f.text("Other");
            let other_hk = f.native_class(other_name, 0, vec![], 4);
            let member = f.native_member(other_name, 0x14, 0x19, 0, 0, other_hk, 0, 4);
            let handle = f.handle(child);
            let copier = f.copier;

            let child_name = f.natives.borrow().classes[&child_hk].name;
            let name_slot = f.e.mem.alloc(8);
            f.e.mem.set_u32(name_slot, child_name);
            let attribute = f.e.mem.alloc(8);
            f.e.mem.set_u32(attribute, name_slot);
            f.e.register_double(MEMBER_GET_ATTRIBUTE, move |_, _| ret(attribute));
            args![copier, member, handle].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn cloner_copy_array() {
        Diff::new(entry!(
            0x00dc_3d40,
            agent_ops::hkdataobjectutil::cloner_copy_array(Ptr<Cloner>, Ptr, Ptr, i32)
        ))
        .goes_by_address(&[
            0x00db_ac10,
            0x00db_abe0,
            0x00db_abb0,
            0x00db_aca0,
            0x00dc_5970,
            0x00db_ab90,
            0x00db_ad00,
            0x00db_a7f0,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let flag: u32 = 0;

            e.map(0x010d_6000, 0x1000);
            e.map(0x0126_8000, 0x1000);

            install_router(e);
            install_arrays(e);
            let model: Shared<Model> = Rc::new(RefCell::new(Model::default()));
            install_model(e, &model);
            let natives: Shared<Natives> = Rc::new(RefCell::new(Natives {
                next: 0x0a00_0000,
                ..Natives::default()
            }));

            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_NAME, move |_, a| {
                ret(n.borrow().classes[&a[0]].name)
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_PARENT, move |_, a| {
                ret(n.borrow().classes[&a[0]].parent)
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_NUM_DECLARED_MEMBERS, move |_, a| {
                ret(n.borrow().classes[&a[0]].members.len() as u32)
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_DECLARED_MEMBER, move |_, a| {
                ret(n.borrow().classes[&a[0]].members[a[1] as usize])
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_OBJECT_SIZE, move |_, a| {
                ret(n.borrow().classes[&a[0]].size)
            });
            e.register(CLASS_GET_DESCRIBED_VERSION, |_, _| Ret::default());
            e.register(CLASS_HAS_VTABLE, |e, a| {
                e.mem.set_u8(a[1], 0);
                ret(a[1])
            });
            e.register(CLASS_IS_SUPER_CLASS, |e, a| {
                e.mem.set_u8(a[1], 0);
                ret(a[1])
            });
            e.register(MEMBER_GET_CLASS, |e, a| ret(e.mem.u32(a[0] + 4)));
            e.register(MEMBER_GET_CSTYLE_ARRAY_SIZE, |e, a| {
                ret(i32::from(e.mem.i16(a[0] + 0xe)) as u32)
            });
            let n = Rc::clone(&natives);
            e.register_double(MEMBER_GET_SIZE_IN_BYTES, move |_, a| {
                ret(n.borrow().sizes_in_bytes[&a[0]] as u32)
            });
            e.register(MEMBER_GET_ATTRIBUTE, |_, _| ret(0));
            e.register_double(MEMBER_CALL_00D86BC0, |_, _| Ret::default());

            let n = Rc::clone(&natives);
            e.register_double(REGISTRY_SLOT, move |_, a| {
                ret(n.borrow().by_name.get(&a[1]).copied().unwrap_or(0))
            });
            let registry_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(registry_vtable + 0x10, REGISTRY_SLOT);
            let registry = e.mem.alloc(8);
            e.mem.set_u32(registry, registry_vtable);

            let references: Shared<HashMap<u32, i32>> = Rc::new(RefCell::new(HashMap::new()));
            let counts = Rc::clone(&references);
            e.register_double(ADD_REFERENCE, move |_, a| {
                *counts.borrow_mut().entry(a[0]).or_insert(0) += 1;
                Ret::default()
            });
            let counts = Rc::clone(&references);
            e.register_double(REMOVE_REFERENCE, move |_, a| {
                *counts.borrow_mut().entry(a[0]).or_insert(0) -= 1;
                Ret::default()
            });

            e.register_double(STRING_DUP, |e, a| {
                let copy = e.mem.alloc(16);
                let text = e.mem.cstr(a[0]);
                e.mem.set_cstr(copy, &text);
                ret(copy)
            });
            e.register(STRING_COMPARE, |e, a| {
                ret(u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])))
            });
            e.register(POINTER_MAP_RESERVE, |_, _| Ret::default());
            e.register(POINTER_MAP_CLEAR_AND_DEALLOCATE, |_, _| Ret::default());
            e.register(POINTER_MAP_GET_WITH_DEFAULT, |_, a| ret(a[2]));
            let package = e.mem.alloc(0x80);
            let copier = e.mem.alloc(0x30);
            e.call(0x00dc_4f20, &args![copier, registry, flag]);
            e.mem.set_u32(copier + 4, package);

            let mut f = Fixture {
                e,
                model,
                natives,
                copier,
                package,
                references,
            };
            let w = install_clone(&mut f);
            let (name, member) = (f.text("Leaf"), f.text("v"));
            let data_v = f.member(member, 2, 0, 0);
            let leaf = w.source_class(&mut f, name, 0, vec![data_v]);
            let one = f.object(leaf, vec![Val::Int(11)]);
            let two = f.object(leaf, vec![Val::Int(22)]);
            let source = f.array(
                8,
                0,
                vec![Val::Object(one), Val::Object(0), Val::Object(two)],
            );
            let destination = f.array(8, 0, vec![]);
            let (d, s) = (f.handle(destination), f.handle(source));
            args![w.cloner, d, s, 3i32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn cloner_copy_value() {
        Diff::new(entry!(
            0x00dc_4210,
            agent_ops::hkdataobjectutil::cloner_copy_value(Ptr<Cloner>, Ptr, Ptr, Ptr<MemberInfo>)
        ))
        .goes_by_address(&[0x00db_a870, 0x00db_a890, 0x00dc_5ab0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let flag: u32 = 0;

            e.map(0x010d_6000, 0x1000);
            e.map(0x0126_8000, 0x1000);

            install_router(e);
            install_arrays(e);
            let model: Shared<Model> = Rc::new(RefCell::new(Model::default()));
            install_model(e, &model);
            let natives: Shared<Natives> = Rc::new(RefCell::new(Natives {
                next: 0x0a00_0000,
                ..Natives::default()
            }));

            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_NAME, move |_, a| {
                ret(n.borrow().classes[&a[0]].name)
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_PARENT, move |_, a| {
                ret(n.borrow().classes[&a[0]].parent)
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_NUM_DECLARED_MEMBERS, move |_, a| {
                ret(n.borrow().classes[&a[0]].members.len() as u32)
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_DECLARED_MEMBER, move |_, a| {
                ret(n.borrow().classes[&a[0]].members[a[1] as usize])
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_OBJECT_SIZE, move |_, a| {
                ret(n.borrow().classes[&a[0]].size)
            });
            e.register(CLASS_GET_DESCRIBED_VERSION, |_, _| Ret::default());
            e.register(CLASS_HAS_VTABLE, |e, a| {
                e.mem.set_u8(a[1], 0);
                ret(a[1])
            });
            e.register(CLASS_IS_SUPER_CLASS, |e, a| {
                e.mem.set_u8(a[1], 0);
                ret(a[1])
            });
            e.register(MEMBER_GET_CLASS, |e, a| ret(e.mem.u32(a[0] + 4)));
            e.register(MEMBER_GET_CSTYLE_ARRAY_SIZE, |e, a| {
                ret(i32::from(e.mem.i16(a[0] + 0xe)) as u32)
            });
            let n = Rc::clone(&natives);
            e.register_double(MEMBER_GET_SIZE_IN_BYTES, move |_, a| {
                ret(n.borrow().sizes_in_bytes[&a[0]] as u32)
            });
            e.register(MEMBER_GET_ATTRIBUTE, |_, _| ret(0));
            e.register_double(MEMBER_CALL_00D86BC0, |_, _| Ret::default());

            let n = Rc::clone(&natives);
            e.register_double(REGISTRY_SLOT, move |_, a| {
                ret(n.borrow().by_name.get(&a[1]).copied().unwrap_or(0))
            });
            let registry_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(registry_vtable + 0x10, REGISTRY_SLOT);
            let registry = e.mem.alloc(8);
            e.mem.set_u32(registry, registry_vtable);

            let references: Shared<HashMap<u32, i32>> = Rc::new(RefCell::new(HashMap::new()));
            let counts = Rc::clone(&references);
            e.register_double(ADD_REFERENCE, move |_, a| {
                *counts.borrow_mut().entry(a[0]).or_insert(0) += 1;
                Ret::default()
            });
            let counts = Rc::clone(&references);
            e.register_double(REMOVE_REFERENCE, move |_, a| {
                *counts.borrow_mut().entry(a[0]).or_insert(0) -= 1;
                Ret::default()
            });

            e.register_double(STRING_DUP, |e, a| {
                let copy = e.mem.alloc(16);
                let text = e.mem.cstr(a[0]);
                e.mem.set_cstr(copy, &text);
                ret(copy)
            });
            e.register(STRING_COMPARE, |e, a| {
                ret(u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])))
            });
            e.register(POINTER_MAP_RESERVE, |_, _| Ret::default());
            e.register(POINTER_MAP_CLEAR_AND_DEALLOCATE, |_, _| Ret::default());
            e.register(POINTER_MAP_GET_WITH_DEFAULT, |_, a| ret(a[2]));
            let package = e.mem.alloc(0x80);
            let copier = e.mem.alloc(0x30);
            e.call(0x00dc_4f20, &args![copier, registry, flag]);
            e.mem.set_u32(copier + 4, package);

            let mut f = Fixture {
                e,
                model,
                natives,
                copier,
                package,
                references,
            };
            let w = install_clone(&mut f);
            let (class_name, member) = (f.text("Plain"), f.text("count"));
            let data = f.member(member, 2, 0, 0);
            let class = f.class(class_name, vec![data]);
            let source = f.object(class, vec![Val::Int(12)]);
            let destination = f.object(class, vec![Val::Int(0)]);
            let (d, s) = (f.handle(destination), f.handle(source));
            let info = member_info(&mut f, member, 2, 0, 0);
            args![w.cloner, d, s, info].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn copier_destructor() {
        Diff::new(entry!(
            0x00dc_43a0,
            agent_ops::hkdataobjectutil::copier_destructor(Ptr<Copier>)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00dc_3b60, 0x00cb_1a90])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let flag: u32 = 1;

            e.map(0x010d_6000, 0x1000);
            e.map(0x0126_8000, 0x1000);

            install_router(e);
            install_arrays(e);
            let model: Shared<Model> = Rc::new(RefCell::new(Model::default()));
            install_model(e, &model);
            let natives: Shared<Natives> = Rc::new(RefCell::new(Natives {
                next: 0x0a00_0000,
                ..Natives::default()
            }));

            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_NAME, move |_, a| {
                ret(n.borrow().classes[&a[0]].name)
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_PARENT, move |_, a| {
                ret(n.borrow().classes[&a[0]].parent)
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_NUM_DECLARED_MEMBERS, move |_, a| {
                ret(n.borrow().classes[&a[0]].members.len() as u32)
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_DECLARED_MEMBER, move |_, a| {
                ret(n.borrow().classes[&a[0]].members[a[1] as usize])
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_OBJECT_SIZE, move |_, a| {
                ret(n.borrow().classes[&a[0]].size)
            });
            e.register(CLASS_GET_DESCRIBED_VERSION, |_, _| Ret::default());
            e.register(CLASS_HAS_VTABLE, |e, a| {
                e.mem.set_u8(a[1], 0);
                ret(a[1])
            });
            e.register(CLASS_IS_SUPER_CLASS, |e, a| {
                e.mem.set_u8(a[1], 0);
                ret(a[1])
            });
            e.register(MEMBER_GET_CLASS, |e, a| ret(e.mem.u32(a[0] + 4)));
            e.register(MEMBER_GET_CSTYLE_ARRAY_SIZE, |e, a| {
                ret(i32::from(e.mem.i16(a[0] + 0xe)) as u32)
            });
            let n = Rc::clone(&natives);
            e.register_double(MEMBER_GET_SIZE_IN_BYTES, move |_, a| {
                ret(n.borrow().sizes_in_bytes[&a[0]] as u32)
            });
            e.register(MEMBER_GET_ATTRIBUTE, |_, _| ret(0));
            e.register_double(MEMBER_CALL_00D86BC0, |_, _| Ret::default());

            let n = Rc::clone(&natives);
            e.register_double(REGISTRY_SLOT, move |_, a| {
                ret(n.borrow().by_name.get(&a[1]).copied().unwrap_or(0))
            });
            let registry_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(registry_vtable + 0x10, REGISTRY_SLOT);
            let registry = e.mem.alloc(8);
            e.mem.set_u32(registry, registry_vtable);

            let references: Shared<HashMap<u32, i32>> = Rc::new(RefCell::new(HashMap::new()));
            let counts = Rc::clone(&references);
            e.register_double(ADD_REFERENCE, move |_, a| {
                *counts.borrow_mut().entry(a[0]).or_insert(0) += 1;
                Ret::default()
            });
            let counts = Rc::clone(&references);
            e.register_double(REMOVE_REFERENCE, move |_, a| {
                *counts.borrow_mut().entry(a[0]).or_insert(0) -= 1;
                Ret::default()
            });

            e.register_double(STRING_DUP, |e, a| {
                let copy = e.mem.alloc(16);
                let text = e.mem.cstr(a[0]);
                e.mem.set_cstr(copy, &text);
                ret(copy)
            });
            e.register(STRING_COMPARE, |e, a| {
                ret(u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])))
            });
            e.register(POINTER_MAP_RESERVE, |_, _| Ret::default());
            e.register(POINTER_MAP_CLEAR_AND_DEALLOCATE, |_, _| Ret::default());
            e.register(POINTER_MAP_GET_WITH_DEFAULT, |_, a| ret(a[2]));
            let package = e.mem.alloc(0x80);
            let copier = e.mem.alloc(0x30);
            e.call(0x00dc_4f20, &args![copier, registry, flag]);
            e.mem.set_u32(copier + 4, package);

            let f = Fixture {
                e,
                model,
                natives,
                copier,
                package,
                references,
            };
            let _registry = f.e.mem.u32(f.copier);

            let copier = f.e.mem.alloc(0x30);
            f.e.call(0x00dc_4f20, &args![copier, 0u32, 7u32]);

            let package = f.e.mem.u32(f.copier + 4);
            f.references.borrow_mut().insert(package, 1);
            let copier = f.copier;
            args![copier].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn copier_to_object() {
        Diff::new(entry!(
            0x00dc_4710,
            agent_ops::hkdataobjectutil::copier_to_object(Ptr<Copier>, Ptr, Ptr) -> u32
        ))
        .goes_by_address(&[
            0x00c8_5750,
            0x00e0_5700,
            0x00db_a850,
            0x00db_a6c0,
            0x00db_a660,
            0x00db_a680,
            0x00cb_1930,
            0x00d4_70d0,
            0x00db_a7f0,
            0x00d4_6d40,
            0x00d4_70f0,
            0x00e0_4f10,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let flag: u32 = 1;

            e.map(0x010d_6000, 0x1000);
            e.map(0x0126_8000, 0x1000);

            install_router(e);
            install_arrays(e);
            let model: Shared<Model> = Rc::new(RefCell::new(Model::default()));
            install_model(e, &model);
            let natives: Shared<Natives> = Rc::new(RefCell::new(Natives {
                next: 0x0a00_0000,
                ..Natives::default()
            }));

            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_NAME, move |_, a| {
                ret(n.borrow().classes[&a[0]].name)
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_PARENT, move |_, a| {
                ret(n.borrow().classes[&a[0]].parent)
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_NUM_DECLARED_MEMBERS, move |_, a| {
                ret(n.borrow().classes[&a[0]].members.len() as u32)
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_DECLARED_MEMBER, move |_, a| {
                ret(n.borrow().classes[&a[0]].members[a[1] as usize])
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_OBJECT_SIZE, move |_, a| {
                ret(n.borrow().classes[&a[0]].size)
            });
            e.register(CLASS_GET_DESCRIBED_VERSION, |_, _| Ret::default());
            e.register(CLASS_HAS_VTABLE, |e, a| {
                e.mem.set_u8(a[1], 0);
                ret(a[1])
            });
            e.register(CLASS_IS_SUPER_CLASS, |e, a| {
                e.mem.set_u8(a[1], 0);
                ret(a[1])
            });
            e.register(MEMBER_GET_CLASS, |e, a| ret(e.mem.u32(a[0] + 4)));
            e.register(MEMBER_GET_CSTYLE_ARRAY_SIZE, |e, a| {
                ret(i32::from(e.mem.i16(a[0] + 0xe)) as u32)
            });
            let n = Rc::clone(&natives);
            e.register_double(MEMBER_GET_SIZE_IN_BYTES, move |_, a| {
                ret(n.borrow().sizes_in_bytes[&a[0]] as u32)
            });
            e.register(MEMBER_GET_ATTRIBUTE, |_, _| ret(0));
            e.register_double(MEMBER_CALL_00D86BC0, |_, _| Ret::default());

            let n = Rc::clone(&natives);
            e.register_double(REGISTRY_SLOT, move |_, a| {
                ret(n.borrow().by_name.get(&a[1]).copied().unwrap_or(0))
            });
            let registry_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(registry_vtable + 0x10, REGISTRY_SLOT);
            let registry = e.mem.alloc(8);
            e.mem.set_u32(registry, registry_vtable);

            let references: Shared<HashMap<u32, i32>> = Rc::new(RefCell::new(HashMap::new()));
            let counts = Rc::clone(&references);
            e.register_double(ADD_REFERENCE, move |_, a| {
                *counts.borrow_mut().entry(a[0]).or_insert(0) += 1;
                Ret::default()
            });
            let counts = Rc::clone(&references);
            e.register_double(REMOVE_REFERENCE, move |_, a| {
                *counts.borrow_mut().entry(a[0]).or_insert(0) -= 1;
                Ret::default()
            });

            e.register_double(STRING_DUP, |e, a| {
                let copy = e.mem.alloc(16);
                let text = e.mem.cstr(a[0]);
                e.mem.set_cstr(copy, &text);
                ret(copy)
            });
            e.register(STRING_COMPARE, |e, a| {
                ret(u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])))
            });
            e.register(POINTER_MAP_RESERVE, |_, _| Ret::default());
            e.register(POINTER_MAP_CLEAR_AND_DEALLOCATE, |_, _| Ret::default());
            e.register(POINTER_MAP_GET_WITH_DEFAULT, |_, a| ret(a[2]));
            let package = e.mem.alloc(0x80);
            let copier = e.mem.alloc(0x30);
            e.call(0x00dc_4f20, &args![copier, registry, flag]);
            e.mem.set_u32(copier + 4, package);

            let mut f = Fixture {
                e,
                model,
                natives,
                copier,
                package,
                references,
            };
            let (root, _, _root_hk, _child_hk) = child_and_root(&mut f);
            let conversion = install_conversion(&mut f, 1, 3);
            let handle = f.handle(root);
            let (copier, finisher) = (f.copier, conversion.finisher);
            let _old_package = f.package;
            args![copier, handle, finisher].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn cloner_find_dest_class() {
        Diff::new(entry!(
            0x00dc_5440,
            agent_ops::hkdataobjectutil::cloner_find_dest_class(Ptr<Cloner>, u32) -> u32
        ))
        .goes_by_address(&[
            0x00c8_5750,
            0x00c9_08c0,
            0x00db_a650,
            0x00db_afe0,
            0x00db_a6a0,
            0x00db_a670,
            0x00db_a680,
            0x00db_a660,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let flag: u32 = 0;

            e.map(0x010d_6000, 0x1000);
            e.map(0x0126_8000, 0x1000);

            install_router(e);
            install_arrays(e);
            let model: Shared<Model> = Rc::new(RefCell::new(Model::default()));
            install_model(e, &model);
            let natives: Shared<Natives> = Rc::new(RefCell::new(Natives {
                next: 0x0a00_0000,
                ..Natives::default()
            }));

            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_NAME, move |_, a| {
                ret(n.borrow().classes[&a[0]].name)
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_PARENT, move |_, a| {
                ret(n.borrow().classes[&a[0]].parent)
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_NUM_DECLARED_MEMBERS, move |_, a| {
                ret(n.borrow().classes[&a[0]].members.len() as u32)
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_DECLARED_MEMBER, move |_, a| {
                ret(n.borrow().classes[&a[0]].members[a[1] as usize])
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_OBJECT_SIZE, move |_, a| {
                ret(n.borrow().classes[&a[0]].size)
            });
            e.register(CLASS_GET_DESCRIBED_VERSION, |_, _| Ret::default());
            e.register(CLASS_HAS_VTABLE, |e, a| {
                e.mem.set_u8(a[1], 0);
                ret(a[1])
            });
            e.register(CLASS_IS_SUPER_CLASS, |e, a| {
                e.mem.set_u8(a[1], 0);
                ret(a[1])
            });
            e.register(MEMBER_GET_CLASS, |e, a| ret(e.mem.u32(a[0] + 4)));
            e.register(MEMBER_GET_CSTYLE_ARRAY_SIZE, |e, a| {
                ret(i32::from(e.mem.i16(a[0] + 0xe)) as u32)
            });
            let n = Rc::clone(&natives);
            e.register_double(MEMBER_GET_SIZE_IN_BYTES, move |_, a| {
                ret(n.borrow().sizes_in_bytes[&a[0]] as u32)
            });
            e.register(MEMBER_GET_ATTRIBUTE, |_, _| ret(0));
            e.register_double(MEMBER_CALL_00D86BC0, |_, _| Ret::default());

            let n = Rc::clone(&natives);
            e.register_double(REGISTRY_SLOT, move |_, a| {
                ret(n.borrow().by_name.get(&a[1]).copied().unwrap_or(0))
            });
            let registry_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(registry_vtable + 0x10, REGISTRY_SLOT);
            let registry = e.mem.alloc(8);
            e.mem.set_u32(registry, registry_vtable);

            let references: Shared<HashMap<u32, i32>> = Rc::new(RefCell::new(HashMap::new()));
            let counts = Rc::clone(&references);
            e.register_double(ADD_REFERENCE, move |_, a| {
                *counts.borrow_mut().entry(a[0]).or_insert(0) += 1;
                Ret::default()
            });
            let counts = Rc::clone(&references);
            e.register_double(REMOVE_REFERENCE, move |_, a| {
                *counts.borrow_mut().entry(a[0]).or_insert(0) -= 1;
                Ret::default()
            });

            e.register_double(STRING_DUP, |e, a| {
                let copy = e.mem.alloc(16);
                let text = e.mem.cstr(a[0]);
                e.mem.set_cstr(copy, &text);
                ret(copy)
            });
            e.register(STRING_COMPARE, |e, a| {
                ret(u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])))
            });
            e.register(POINTER_MAP_RESERVE, |_, _| Ret::default());
            e.register(POINTER_MAP_CLEAR_AND_DEALLOCATE, |_, _| Ret::default());
            e.register(POINTER_MAP_GET_WITH_DEFAULT, |_, a| ret(a[2]));
            let package = e.mem.alloc(0x80);
            let copier = e.mem.alloc(0x30);
            e.call(0x00dc_4f20, &args![copier, registry, flag]);
            e.mem.set_u32(copier + 4, package);

            let mut f = Fixture {
                e,
                model,
                natives,
                copier,
                package,
                references,
            };
            let w = install_clone(&mut f);
            let names: Vec<u32> = ["Base", "Derived", "Other", "x", "y", "o"]
                .iter()
                .map(|n| f.text(n))
                .collect();
            let other = w.source_class(&mut f, names[2], 0, vec![]);
            let base_member = f.member(names[3], 2, 0, 0);
            let base = w.source_class(&mut f, names[0], 0, vec![base_member]);
            let derived_members =
                vec![f.member(names[4], 2, 0, 0), f.member(names[5], 8, other, 0)];
            let _derived = w.source_class(&mut f, names[1], base, derived_members);
            args![w.cloner, names[1]].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn cloner_get_class_member_infos() {
        Diff::new(entry!(
            0x00dc_56f0,
            agent_ops::hkdataobjectutil::cloner_get_class_member_infos(
                Ptr<Cloner>,
                Ptr<HkArrayBase>,
                Ptr,
                Ptr,
            )
        ))
        .goes_by_address(&[
            0x00db_a730,
            0x00c8_5750,
            0x00c9_08c0,
            0x00db_aed0,
            0x00dc_5440,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let flag: u32 = 0;

            e.map(0x010d_6000, 0x1000);
            e.map(0x0126_8000, 0x1000);

            install_router(e);
            install_arrays(e);
            let model: Shared<Model> = Rc::new(RefCell::new(Model::default()));
            install_model(e, &model);
            let natives: Shared<Natives> = Rc::new(RefCell::new(Natives {
                next: 0x0a00_0000,
                ..Natives::default()
            }));

            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_NAME, move |_, a| {
                ret(n.borrow().classes[&a[0]].name)
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_PARENT, move |_, a| {
                ret(n.borrow().classes[&a[0]].parent)
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_NUM_DECLARED_MEMBERS, move |_, a| {
                ret(n.borrow().classes[&a[0]].members.len() as u32)
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_DECLARED_MEMBER, move |_, a| {
                ret(n.borrow().classes[&a[0]].members[a[1] as usize])
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_OBJECT_SIZE, move |_, a| {
                ret(n.borrow().classes[&a[0]].size)
            });
            e.register(CLASS_GET_DESCRIBED_VERSION, |_, _| Ret::default());
            e.register(CLASS_HAS_VTABLE, |e, a| {
                e.mem.set_u8(a[1], 0);
                ret(a[1])
            });
            e.register(CLASS_IS_SUPER_CLASS, |e, a| {
                e.mem.set_u8(a[1], 0);
                ret(a[1])
            });
            e.register(MEMBER_GET_CLASS, |e, a| ret(e.mem.u32(a[0] + 4)));
            e.register(MEMBER_GET_CSTYLE_ARRAY_SIZE, |e, a| {
                ret(i32::from(e.mem.i16(a[0] + 0xe)) as u32)
            });
            let n = Rc::clone(&natives);
            e.register_double(MEMBER_GET_SIZE_IN_BYTES, move |_, a| {
                ret(n.borrow().sizes_in_bytes[&a[0]] as u32)
            });
            e.register(MEMBER_GET_ATTRIBUTE, |_, _| ret(0));
            e.register_double(MEMBER_CALL_00D86BC0, |_, _| Ret::default());

            let n = Rc::clone(&natives);
            e.register_double(REGISTRY_SLOT, move |_, a| {
                ret(n.borrow().by_name.get(&a[1]).copied().unwrap_or(0))
            });
            let registry_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(registry_vtable + 0x10, REGISTRY_SLOT);
            let registry = e.mem.alloc(8);
            e.mem.set_u32(registry, registry_vtable);

            let references: Shared<HashMap<u32, i32>> = Rc::new(RefCell::new(HashMap::new()));
            let counts = Rc::clone(&references);
            e.register_double(ADD_REFERENCE, move |_, a| {
                *counts.borrow_mut().entry(a[0]).or_insert(0) += 1;
                Ret::default()
            });
            let counts = Rc::clone(&references);
            e.register_double(REMOVE_REFERENCE, move |_, a| {
                *counts.borrow_mut().entry(a[0]).or_insert(0) -= 1;
                Ret::default()
            });

            e.register_double(STRING_DUP, |e, a| {
                let copy = e.mem.alloc(16);
                let text = e.mem.cstr(a[0]);
                e.mem.set_cstr(copy, &text);
                ret(copy)
            });
            e.register(STRING_COMPARE, |e, a| {
                ret(u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])))
            });
            e.register(POINTER_MAP_RESERVE, |_, _| Ret::default());
            e.register(POINTER_MAP_CLEAR_AND_DEALLOCATE, |_, _| Ret::default());
            e.register(POINTER_MAP_GET_WITH_DEFAULT, |_, a| ret(a[2]));
            let package = e.mem.alloc(0x80);
            let copier = e.mem.alloc(0x30);
            e.call(0x00dc_4f20, &args![copier, registry, flag]);
            e.mem.set_u32(copier + 4, package);

            let mut f = Fixture {
                e,
                model,
                natives,
                copier,
                package,
                references,
            };
            let w = install_clone(&mut f);
            let names: Vec<u32> = ["Src", "Dst", "A", "B", "p", "q", "r"]
                .iter()
                .map(|n| f.text(n))
                .collect();
            let class_a = w.source_class(&mut f, names[2], 0, vec![]);
            let class_b = w.source_class(&mut f, names[3], 0, vec![]);
            let source_members = vec![
                f.member(names[4], 2, 0, 0),
                f.member(names[5], 8, class_a, 0),
                f.member(names[6], 8, class_b, 0),
            ];
            let source = w.source_class(&mut f, names[0], 0, source_members);

            let preset = w.destination_class(&mut f, names[3], vec![]);
            let destination_members = vec![
                f.member(names[4], 2, 0, 0),
                f.member(names[5], 8, 0, 0),
                f.member(names[6], 8, preset, 0),
            ];
            let destination = w.destination_class(&mut f, names[1], destination_members);
            let (source_handle, destination_handle) = (f.handle(source), f.handle(destination));
            let out = f.e.mem.alloc(12);
            f.e.mem.set_u32(out + 8, NOT_OWNED);
            args![w.cloner, out, destination_handle, source_handle].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn cloner_copy_object_members() {
        Diff::new(entry!(
            0x00dc_58a0,
            agent_ops::hkdataobjectutil::cloner_copy_object_members(Ptr<Cloner>, Ptr, Ptr)
        ))
        .goes_by_address(&[
            0x00db_a850,
            0x00dc_56f0,
            0x00db_a660,
            0x00dc_4210,
            0x00c8_5750,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let flag: u32 = 0;

            e.map(0x010d_6000, 0x1000);
            e.map(0x0126_8000, 0x1000);

            install_router(e);
            install_arrays(e);
            let model: Shared<Model> = Rc::new(RefCell::new(Model::default()));
            install_model(e, &model);
            let natives: Shared<Natives> = Rc::new(RefCell::new(Natives {
                next: 0x0a00_0000,
                ..Natives::default()
            }));

            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_NAME, move |_, a| {
                ret(n.borrow().classes[&a[0]].name)
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_PARENT, move |_, a| {
                ret(n.borrow().classes[&a[0]].parent)
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_NUM_DECLARED_MEMBERS, move |_, a| {
                ret(n.borrow().classes[&a[0]].members.len() as u32)
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_DECLARED_MEMBER, move |_, a| {
                ret(n.borrow().classes[&a[0]].members[a[1] as usize])
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_OBJECT_SIZE, move |_, a| {
                ret(n.borrow().classes[&a[0]].size)
            });
            e.register(CLASS_GET_DESCRIBED_VERSION, |_, _| Ret::default());
            e.register(CLASS_HAS_VTABLE, |e, a| {
                e.mem.set_u8(a[1], 0);
                ret(a[1])
            });
            e.register(CLASS_IS_SUPER_CLASS, |e, a| {
                e.mem.set_u8(a[1], 0);
                ret(a[1])
            });
            e.register(MEMBER_GET_CLASS, |e, a| ret(e.mem.u32(a[0] + 4)));
            e.register(MEMBER_GET_CSTYLE_ARRAY_SIZE, |e, a| {
                ret(i32::from(e.mem.i16(a[0] + 0xe)) as u32)
            });
            let n = Rc::clone(&natives);
            e.register_double(MEMBER_GET_SIZE_IN_BYTES, move |_, a| {
                ret(n.borrow().sizes_in_bytes[&a[0]] as u32)
            });
            e.register(MEMBER_GET_ATTRIBUTE, |_, _| ret(0));
            e.register_double(MEMBER_CALL_00D86BC0, |_, _| Ret::default());

            let n = Rc::clone(&natives);
            e.register_double(REGISTRY_SLOT, move |_, a| {
                ret(n.borrow().by_name.get(&a[1]).copied().unwrap_or(0))
            });
            let registry_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(registry_vtable + 0x10, REGISTRY_SLOT);
            let registry = e.mem.alloc(8);
            e.mem.set_u32(registry, registry_vtable);

            let references: Shared<HashMap<u32, i32>> = Rc::new(RefCell::new(HashMap::new()));
            let counts = Rc::clone(&references);
            e.register_double(ADD_REFERENCE, move |_, a| {
                *counts.borrow_mut().entry(a[0]).or_insert(0) += 1;
                Ret::default()
            });
            let counts = Rc::clone(&references);
            e.register_double(REMOVE_REFERENCE, move |_, a| {
                *counts.borrow_mut().entry(a[0]).or_insert(0) -= 1;
                Ret::default()
            });

            e.register_double(STRING_DUP, |e, a| {
                let copy = e.mem.alloc(16);
                let text = e.mem.cstr(a[0]);
                e.mem.set_cstr(copy, &text);
                ret(copy)
            });
            e.register(STRING_COMPARE, |e, a| {
                ret(u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])))
            });
            e.register(POINTER_MAP_RESERVE, |_, _| Ret::default());
            e.register(POINTER_MAP_CLEAR_AND_DEALLOCATE, |_, _| Ret::default());
            e.register(POINTER_MAP_GET_WITH_DEFAULT, |_, a| ret(a[2]));
            let package = e.mem.alloc(0x80);
            let copier = e.mem.alloc(0x30);
            e.call(0x00dc_4f20, &args![copier, registry, flag]);
            e.mem.set_u32(copier + 4, package);

            let mut f = Fixture {
                e,
                model,
                natives,
                copier,
                package,
                references,
            };
            let w = install_clone(&mut f);
            let shape = shapes(&mut f, &w);

            let source_handle = f.handle(shape.object);
            let class =
                f.e.call(
                    0x00dc_5440,
                    &args![
                        w.cloner,
                        f.model.borrow().classes[shape.class as usize - 1].name
                    ],
                )
                .u32();
            let destination = f.object(class, vec![Val::Int(0), Val::Int(0)]);
            let destination_handle = f.handle(destination);
            args![w.cloner, destination_handle, source_handle].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn cloner_copy_object() {
        Diff::new(entry!(
            0x00dc_5970,
            agent_ops::hkdataobjectutil::cloner_copy_object(Ptr<Cloner>, Ptr, Ptr) -> Ptr
        ))
        .goes_by_address(&[
            0x00db_a980,
            0x00db_a810,
            0x00dc_3b90,
            0x00db_a850,
            0x00db_a680,
            0x00dc_5440,
            0x00db_a650,
            0x00db_a660,
            0x00db_a760,
            0x00c8_5750,
            0x00dc_3740,
            0x00dc_58a0,
            0x00db_a780,
            0x00db_a7f0,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let flag: u32 = 0;

            e.map(0x010d_6000, 0x1000);
            e.map(0x0126_8000, 0x1000);

            install_router(e);
            install_arrays(e);
            let model: Shared<Model> = Rc::new(RefCell::new(Model::default()));
            install_model(e, &model);
            let natives: Shared<Natives> = Rc::new(RefCell::new(Natives {
                next: 0x0a00_0000,
                ..Natives::default()
            }));

            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_NAME, move |_, a| {
                ret(n.borrow().classes[&a[0]].name)
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_PARENT, move |_, a| {
                ret(n.borrow().classes[&a[0]].parent)
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_NUM_DECLARED_MEMBERS, move |_, a| {
                ret(n.borrow().classes[&a[0]].members.len() as u32)
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_DECLARED_MEMBER, move |_, a| {
                ret(n.borrow().classes[&a[0]].members[a[1] as usize])
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_OBJECT_SIZE, move |_, a| {
                ret(n.borrow().classes[&a[0]].size)
            });
            e.register(CLASS_GET_DESCRIBED_VERSION, |_, _| Ret::default());
            e.register(CLASS_HAS_VTABLE, |e, a| {
                e.mem.set_u8(a[1], 0);
                ret(a[1])
            });
            e.register(CLASS_IS_SUPER_CLASS, |e, a| {
                e.mem.set_u8(a[1], 0);
                ret(a[1])
            });
            e.register(MEMBER_GET_CLASS, |e, a| ret(e.mem.u32(a[0] + 4)));
            e.register(MEMBER_GET_CSTYLE_ARRAY_SIZE, |e, a| {
                ret(i32::from(e.mem.i16(a[0] + 0xe)) as u32)
            });
            let n = Rc::clone(&natives);
            e.register_double(MEMBER_GET_SIZE_IN_BYTES, move |_, a| {
                ret(n.borrow().sizes_in_bytes[&a[0]] as u32)
            });
            e.register(MEMBER_GET_ATTRIBUTE, |_, _| ret(0));
            e.register_double(MEMBER_CALL_00D86BC0, |_, _| Ret::default());

            let n = Rc::clone(&natives);
            e.register_double(REGISTRY_SLOT, move |_, a| {
                ret(n.borrow().by_name.get(&a[1]).copied().unwrap_or(0))
            });
            let registry_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(registry_vtable + 0x10, REGISTRY_SLOT);
            let registry = e.mem.alloc(8);
            e.mem.set_u32(registry, registry_vtable);

            let references: Shared<HashMap<u32, i32>> = Rc::new(RefCell::new(HashMap::new()));
            let counts = Rc::clone(&references);
            e.register_double(ADD_REFERENCE, move |_, a| {
                *counts.borrow_mut().entry(a[0]).or_insert(0) += 1;
                Ret::default()
            });
            let counts = Rc::clone(&references);
            e.register_double(REMOVE_REFERENCE, move |_, a| {
                *counts.borrow_mut().entry(a[0]).or_insert(0) -= 1;
                Ret::default()
            });

            e.register_double(STRING_DUP, |e, a| {
                let copy = e.mem.alloc(16);
                let text = e.mem.cstr(a[0]);
                e.mem.set_cstr(copy, &text);
                ret(copy)
            });
            e.register(STRING_COMPARE, |e, a| {
                ret(u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])))
            });
            e.register(POINTER_MAP_RESERVE, |_, _| Ret::default());
            e.register(POINTER_MAP_CLEAR_AND_DEALLOCATE, |_, _| Ret::default());
            e.register(POINTER_MAP_GET_WITH_DEFAULT, |_, a| ret(a[2]));
            let package = e.mem.alloc(0x80);
            let copier = e.mem.alloc(0x30);
            e.call(0x00dc_4f20, &args![copier, registry, flag]);
            e.mem.set_u32(copier + 4, package);

            let mut f = Fixture {
                e,
                model,
                natives,
                copier,
                package,
                references,
            };
            let w = install_clone(&mut f);
            let shape = shapes(&mut f, &w);
            let source = f.handle(shape.object);
            let out = f.e.mem.alloc(8);
            args![w.cloner, out, source].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn cloner_copy_simple_value_object_value() {
        Diff::new(entry!(
            0x00dc_5ab0,
            agent_ops::hkdataobjectutil::cloner_copy_simple_value_object_value(
                Ptr<Cloner>,
                u32,
                u32,
                Ptr,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let flag: u32 = 0;

            e.map(0x010d_6000, 0x1000);
            e.map(0x0126_8000, 0x1000);

            install_router(e);
            install_arrays(e);
            let model: Shared<Model> = Rc::new(RefCell::new(Model::default()));
            install_model(e, &model);
            let natives: Shared<Natives> = Rc::new(RefCell::new(Natives {
                next: 0x0a00_0000,
                ..Natives::default()
            }));

            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_NAME, move |_, a| {
                ret(n.borrow().classes[&a[0]].name)
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_PARENT, move |_, a| {
                ret(n.borrow().classes[&a[0]].parent)
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_NUM_DECLARED_MEMBERS, move |_, a| {
                ret(n.borrow().classes[&a[0]].members.len() as u32)
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_DECLARED_MEMBER, move |_, a| {
                ret(n.borrow().classes[&a[0]].members[a[1] as usize])
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_OBJECT_SIZE, move |_, a| {
                ret(n.borrow().classes[&a[0]].size)
            });
            e.register(CLASS_GET_DESCRIBED_VERSION, |_, _| Ret::default());
            e.register(CLASS_HAS_VTABLE, |e, a| {
                e.mem.set_u8(a[1], 0);
                ret(a[1])
            });
            e.register(CLASS_IS_SUPER_CLASS, |e, a| {
                e.mem.set_u8(a[1], 0);
                ret(a[1])
            });
            e.register(MEMBER_GET_CLASS, |e, a| ret(e.mem.u32(a[0] + 4)));
            e.register(MEMBER_GET_CSTYLE_ARRAY_SIZE, |e, a| {
                ret(i32::from(e.mem.i16(a[0] + 0xe)) as u32)
            });
            let n = Rc::clone(&natives);
            e.register_double(MEMBER_GET_SIZE_IN_BYTES, move |_, a| {
                ret(n.borrow().sizes_in_bytes[&a[0]] as u32)
            });
            e.register(MEMBER_GET_ATTRIBUTE, |_, _| ret(0));
            e.register_double(MEMBER_CALL_00D86BC0, |_, _| Ret::default());

            let n = Rc::clone(&natives);
            e.register_double(REGISTRY_SLOT, move |_, a| {
                ret(n.borrow().by_name.get(&a[1]).copied().unwrap_or(0))
            });
            let registry_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(registry_vtable + 0x10, REGISTRY_SLOT);
            let registry = e.mem.alloc(8);
            e.mem.set_u32(registry, registry_vtable);

            let references: Shared<HashMap<u32, i32>> = Rc::new(RefCell::new(HashMap::new()));
            let counts = Rc::clone(&references);
            e.register_double(ADD_REFERENCE, move |_, a| {
                *counts.borrow_mut().entry(a[0]).or_insert(0) += 1;
                Ret::default()
            });
            let counts = Rc::clone(&references);
            e.register_double(REMOVE_REFERENCE, move |_, a| {
                *counts.borrow_mut().entry(a[0]).or_insert(0) -= 1;
                Ret::default()
            });

            e.register_double(STRING_DUP, |e, a| {
                let copy = e.mem.alloc(16);
                let text = e.mem.cstr(a[0]);
                e.mem.set_cstr(copy, &text);
                ret(copy)
            });
            e.register(STRING_COMPARE, |e, a| {
                ret(u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])))
            });
            e.register(POINTER_MAP_RESERVE, |_, _| Ret::default());
            e.register(POINTER_MAP_CLEAR_AND_DEALLOCATE, |_, _| Ret::default());
            e.register(POINTER_MAP_GET_WITH_DEFAULT, |_, a| ret(a[2]));
            let package = e.mem.alloc(0x80);
            let copier = e.mem.alloc(0x30);
            e.call(0x00dc_4f20, &args![copier, registry, flag]);
            e.mem.set_u32(copier + 4, package);

            let mut f = Fixture {
                e,
                model,
                natives,
                copier,
                package,
                references,
            };
            let w = install_clone(&mut f);
            let names: Vec<u32> = ["i", "r", "v", "s", "a"]
                .iter()
                .map(|n| f.text(n))
                .collect();
            let members: Vec<MemberModel> = names.iter().map(|&n| f.member(n, 2, 0, 0)).collect();
            let class_name = f.text("Simple");
            let class = f.class(class_name, members);
            let vector = floats(f.e, &[1.0, 2.0, 3.0, 4.0]);
            let text = f.text("hello");
            let sub = f.array(2, 0, vec![]);
            let source = f.object(
                class,
                vec![
                    Val::Int(7),
                    Val::Real(1.5),
                    Val::Vector(vector),
                    Val::Text(text),
                    Val::Array(sub),
                ],
            );
            let destination = f.object(class, vec![Val::Int(0); 5]);

            let index = 0;
            let value = value_at(&mut f, source, index);
            args![w.cloner, destination, index, value].to_vec()
        })
        .run()
        .assert_same();
    }

    impl Fixture<'_> {
        fn array(&mut self, kind: u32, class: u32, elements: Vec<Val>) -> u32 {
            let mut model = self.model.borrow_mut();
            model.arrays.push(ArrayModel {
                kind,
                class,
                elements,
                view: Vec::new(),
            });
            model.arrays.len() as u32
        }
        fn class(&mut self, name: u32, members: Vec<MemberModel>) -> u32 {
            let mut model = self.model.borrow_mut();
            model.classes.push(ClassModel {
                name,
                parent: 0,
                version: 1,
                members,
            });
            model.classes.len() as u32
        }
        fn handle(&mut self, id: u32) -> u32 {
            let block = self.e.mem.alloc(8);
            self.e.mem.set_u32(block, id);
            block
        }
        fn member(&mut self, name: u32, type_word: u32, class: u32, tuple: u32) -> MemberModel {
            MemberModel {
                name,
                type_word,
                class,
                tuple,
            }
        }
        fn native_class(&mut self, name: u32, parent: u32, members: Vec<u32>, size: u32) -> u32 {
            let mut natives = self.natives.borrow_mut();
            natives.next += 0x100;
            let class = natives.next;
            natives.classes.insert(
                class,
                NativeClass {
                    name,
                    parent,
                    members,
                    size,
                },
            );
            natives.by_name.insert(name, class);
            class
        }
        #[allow(clippy::too_many_arguments)] // Match the native member layout.
        fn native_member(
            &mut self,
            name: u32,
            kind: u8,
            subtype: u8,
            array_size: i16,
            offset: u16,
            class: u32,
            member_enum: u32,
            size_in_bytes: i32,
        ) -> u32 {
            let member = self.e.mem.alloc(0x18);
            self.e.mem.set_u32(member, name);
            self.e.mem.set_u32(member + 4, class);
            self.e.mem.set_u32(member + 8, member_enum);
            self.e.mem.set_u8(member + 0xc, kind);
            self.e.mem.set_u8(member + 0xd, subtype);
            self.e.mem.set_i16(member + 0xe, array_size);
            self.e.mem.set_u16(member + 0x12, offset);
            self.natives
                .borrow_mut()
                .sizes_in_bytes
                .insert(member, size_in_bytes);
            member
        }
        fn object(&mut self, class: u32, values: Vec<Val>) -> u32 {
            let mut model = self.model.borrow_mut();
            model.objects.push(ObjectModel { class, values });
            model.objects.len() as u32
        }
        fn text(&mut self, text: &str) -> u32 {
            let block = self.e.mem.alloc(text.len() as u32 + 1);
            self.e.mem.set_cstr(block, text.as_bytes());
            block
        }
    }

    impl Model {
        fn member_index(&self, object: u32, name: u32) -> Option<u32> {
            let class = self.objects[object as usize - 1].class;
            let members = &self.classes[class as usize - 1].members;
            members
                .iter()
                .position(|m| m.name == name)
                .map(|n| n as u32)
        }
        fn set_value(&mut self, container: u32, index: u32, in_array: bool, value: Val) {
            if in_array {
                let array = &mut self.arrays[container as usize - 1];
                if let Some(&(object, member)) = array.view.get(index as usize) {
                    self.objects[object as usize - 1].values[member as usize] = value;
                } else {
                    array.elements[index as usize] = value;
                }
            } else {
                self.objects[container as usize - 1].values[index as usize] = value;
            }
        }
        fn value(&self, container: u32, index: u32, in_array: bool) -> Val {
            if in_array {
                let array = &self.arrays[container as usize - 1];
                if let Some(&(object, member)) = array.view.get(index as usize) {
                    return self.objects[object as usize - 1].values[member as usize].clone();
                }
                array.elements[index as usize].clone()
            } else {
                self.objects[container as usize - 1].values[index as usize].clone()
            }
        }
    }

    impl Worlds {
        fn destination_class(&self, f: &mut Fixture, name: u32, members: Vec<MemberModel>) -> u32 {
            let id = self.source_class(f, name, 0, members);
            self.state.borrow_mut().made.push(id);
            id
        }
        fn source_class(
            &self,
            f: &mut Fixture,
            name: u32,
            parent: u32,
            members: Vec<MemberModel>,
        ) -> u32 {
            let id = push_spaced_class(
                &mut f.model.borrow_mut(),
                ClassModel {
                    name,
                    parent,
                    version: 1,
                    members,
                },
            );
            f.e.mem.set_u32(id, self.vtable);
            id
        }
    }
}

mod support_98_the_next_good_triangle_skips_degenerate_ones_and_changes_subpart {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::agent_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const DEGENERATE_TOLERANCE: u32 = 0x011b_2e90;
    const IS_DEGENERATE: u32 = 0x00ce_b8d0;
    const LARGEST_FLOAT: u32 = 0x0104_da48;
    const SMALLEST_FLOAT: u32 = 0x0104_e148;
    const ZERO_FLOAT: u32 = 0x0101_1d78;
    fn mesh_with_triangles(
        e: &mut Engine,
        degenerate: fn(u32) -> bool,
    ) -> (u32, Rc<RefCell<Vec<u32>>>) {
        e.put_vtable(
            0x0073_1000,
            &[0, 0, 0, NEXT_KEY_DOUBLE, 0, GET_TRIANGLE_DOUBLE],
        );
        let this = e.mem.alloc(0x60);
        e.mem.set_u32(this, 0x0073_1000);
        let keys: Rc<RefCell<Vec<u32>>> = Rc::default();
        let seen = Rc::clone(&keys);
        let shape = e.mem.alloc(0x60);
        e.register_double(GET_TRIANGLE_DOUBLE, move |e, a| {
            seen.borrow_mut().push(a[1]);
            e.mem.set_u32(shape, a[1]);
            Ret {
                eax: shape,
                ..Ret::default()
            }
        });
        e.register_double(IS_DEGENERATE, move |e, a| {
            let key = e.mem.u32(a[1] - 0x20);
            e.mem.set_u8(a[0], u8::from(degenerate(key)));
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        e.register_double(NEXT_KEY_DOUBLE, |_, a| Ret {
            eax: 0x7700 + a[1],
            ..Ret::default()
        });
        (this, keys)
    }
    fn two_subparts(e: &mut Engine, this: u32) {
        let subparts = e.mem.alloc(2 * 0x38);
        put_subpart(e, subparts, &[(0x1c, 3)]);
        put_subpart(e, subparts + 0x38, &[(0x1c, 2)]);
        e.mem.set_u32(this + 0x20, 1);
        e.mem.set_u32(this + 0x24, subparts);
        e.mem.set_u32(this + 0x28, 2);
    }
    const GET_TRIANGLE_DOUBLE: u32 = 0x0073_0010;
    const NEXT_KEY_DOUBLE: u32 = 0x0073_0020;
    fn put_subpart(e: &mut Engine, at: u32, fields: &[(u32, u32)]) {
        for &(offset, value) in fields {
            e.mem.set_u32(at + offset, value);
        }
    }
    #[test]
    fn the_next_good_triangle_skips_degenerate_ones_and_changes_subpart() {
        Diff::new(entry!(0x00dc_cc30, agent_ops::support_98_the_next_good_triangle_skips_degenerate_ones_and_changes_subpart::the_next_good_triangle_skips_degenerate_ones_and_changes_subpart(u32, u32) -> u32)).goes_by_address(&[0x00ce_b8d0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        for page in [0x011b_2000, 0x0104_d000, 0x0104_e000, 0x0101_1000] {
            e.map(page, 0x1000);
        }
        e.mem.set_f32(LARGEST_FLOAT, f32::MAX);
        e.mem.set_f32(SMALLEST_FLOAT, -f32::MAX);
        e.mem.set_f32(ZERO_FLOAT, 0.0);
        e.mem.set_f32(DEGENERATE_TOLERANCE, 1e-7);

        let (this, _keys) = mesh_with_triangles(e, |key| key == 1 || key == 2);
        two_subparts(e, this);
args![this, 0u32].to_vec()
}).run().assert_same();
    }
}

mod support_101_the_winding_check_switches_the_assertion_off_and_back_on {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::agent_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BOX_BASE: u32 = 0x010c_4990;
    const BOX_W: u32 = 0x0101_1d78;
    const DEGENERATE_TOLERANCE: u32 = 0x011b_2e90;
    const EDGE_VALUE: u32 = 0x00dd_dc40;
    const ERROR_HANDLER: u32 = 0x0126_8360;
    const MARGIN: u32 = 0x0101_41cc;
    const MATCH_VERTICES: u32 = 0x00dd_d6f0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const SET_FIELD: u32 = 0x00dd_cdd0;
    const STREAM_BEGIN: u32 = 0x00cb_1600;
    const STREAM_END: u32 = 0x00cc_00e0;
    const STREAM_INT: u32 = 0x00cc_02d0;
    const STREAM_TEXT: u32 = 0x00cc_01c0;
    const ASSERT_SLOT: u32 = 0x0900_0900;
    type Log = Rc<RefCell<Vec<Vec<u32>>>>;
    const OBJECT_SLOT_BOX: u32 = 0x0900_0030;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Rig<'a> {
        e: &'a mut Engine,
        object: u32,
        triangle: u32,
        log: Log,
        flags: u32,
        allocator: u32,
    }
    fn bits(value: f32) -> u32 {
        value.to_bits()
    }
    fn collection(e: &mut Engine, shape: u32) -> u32 {
        let object = e.mem.alloc(8);
        let container = e.mem.alloc(8);
        let object_vtable = e.mem.alloc(0x40);
        let container_vtable = e.mem.alloc(0x40);
        e.mem.set_u32(object, object_vtable);
        e.mem.set_u32(container, container_vtable);
        e.mem.set_u32(object + 4, container);
        e.mem.set_u32(object_vtable + 0x10, OBJECT_SLOT_CONTAINER);
        e.mem.set_u32(object_vtable + 0x30, OBJECT_SLOT_BOX);
        e.mem.set_u32(container_vtable + 0x14, CONTAINER_SLOT_SHAPE);
        e.register(OBJECT_SLOT_CONTAINER, |e, words| Ret {
            eax: e.mem.u32(words[0] + 4),
            ..Ret::default()
        });
        e.register_double(CONTAINER_SLOT_SHAPE, move |_, _| Ret {
            eax: shape,
            ..Ret::default()
        });
        object
    }
    fn error_handler(r: &mut Rig, byte: u8) -> u32 {
        let handler = r.e.mem.u32(ERROR_HANDLER);
        let handler_vtable = r.e.mem.u32(handler);
        r.e.mem.set_u32(handler_vtable + 0x14, 0x0900_0914);
        r.e.mem.set_u32(handler_vtable + 0x10, 0x0900_0920);
        let log = r.log.clone();
        r.e.register_double(0x0900_0914, move |e, words| {
            log.borrow_mut().push(vec![10, words[2]]);
            e.mem.set_u8(words[1], byte);
            Ret::default()
        });
        logging_double(r.e, 0x0900_0920, &r.log, 11, 0);
        handler
    }
    fn logging_double(e: &mut Engine, address: u32, log: &Log, tag: u32, eax: u32) {
        let log = log.clone();
        e.register_double(address, move |_, words| {
            let mut row = vec![tag];
            row.extend_from_slice(words);
            log.borrow_mut().push(row);
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }
    fn router(e: &mut Engine, log: &Log) -> u32 {
        let router = e.mem.alloc(0x20);
        let allocator = e.mem.alloc(8);
        let allocator_vtable = e.mem.alloc(0x20);
        e.mem.set_u32(allocator, allocator_vtable);
        e.mem.set_u32(allocator_vtable + 0x10, FREE_SLOT);
        e.mem.set_u32(router + 0x10, allocator);
        e.mem.set_u32(ROUTER_CELL, router);
        e.register(MEMORY_ROUTER, |e, _| Ret {
            eax: e.mem.u32(ROUTER_CELL),
            ..Ret::default()
        });
        logging_double(e, FREE_SLOT, log, 8, 0);
        allocator
    }
    const CONTAINER_SLOT_SHAPE: u32 = 0x0900_0114;
    const FREE_SLOT: u32 = 0x0900_0910;
    const OBJECT_SLOT_CONTAINER: u32 = 0x0900_0010;
    const ROUTER_CELL: u32 = 0x0126_8100;
    #[test]
    fn the_winding_check_switches_the_assertion_off_and_back_on() {
        Diff::new(entry!(0x00dd_e930, agent_ops::support_101_the_winding_check_switches_the_assertion_off_and_back_on::the_winding_check_switches_the_assertion_off_and_back_on(Ptr, u32, Ptr) -> Ptr)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let keys: Vec<u32> = vec![7];
let shape_type: u32 =  3;
let matches: u32 =  4;
let pair:(u32,u32)=(0,0);


        e.map(0x0101_0000, 0x1_0000);
        e.map(0x010c_4000, 0x1000);
        e.map(0x011b_2000, 0x1000);
        e.map(0x0126_8000, 0x1000);
        e.mem.set_u32(MARGIN, bits(0.5));
        e.mem.set_u32(BOX_BASE, 0x8000_0000);
        e.mem.set_u32(BOX_W, bits(0.0));
        e.mem.set_u32(DEGENERATE_TOLERANCE, bits(0.25));

        let log: Log = Rc::default();
        let shape = e.mem.alloc(0x60);
        e.mem.set_u32(shape + 0xc, shape_type);
        let object = collection(e, shape);
        let triangle = e.mem.alloc(0x80);
        for (vertex, base) in [(0u32, 1.0f32), (1, 2.0), (2, 3.0)] {
            for lane in 0..4 {
                e.mem.set_f32(
                    triangle + 0x20 + 0x10 * vertex + 4 * lane,
                    base + lane as f32 * 0.25,
                );
            }
        }
        let flags = e.mem.alloc(8);
        e.mem.set_u16(flags, 0x1234);
        {
            let log = log.clone();
            e.register_double(OBJECT_SLOT_BOX, move |e, words| {
                let (aabb, array) = (words[1], words[2]);
                let mut row = vec![1];
                row.extend((0..8).map(|lane| e.mem.u32(aabb + 4 * lane)));
                log.borrow_mut().push(row);
                let data = e.mem.u32(array);
                for (i, key) in keys.iter().enumerate() {
                    e.mem.set_u32(data + 4 * i as u32, *key);
                }
                e.mem.set_u32(array + 4, keys.len() as u32);
                Ret::default()
            });
        }
        {
            let log = log.clone();
            e.register_double(MATCH_VERTICES, move |e, words| {
                log.borrow_mut().push(vec![3, words[0], words[1], words[2]]);
                e.mem.set_u32(words[4], pair.0);
                e.mem.set_u32(words[4] + 4, pair.1);
                Ret {
                    eax: matches,
                    ..Ret::default()
                }
            });
        }
        logging_double(e, EDGE_VALUE, &log, 4, 0x55);
        e.register(SET_FIELD, |_, words| Ret {
            eax: (words[0] << 4 | words[2]) & 0xffff,
            ..Ret::default()
        });
        logging_double(e, STREAM_BEGIN, &log, 5, 0);
        e.register(STREAM_TEXT, |_, words| Ret {
            eax: words[0],
            ..Ret::default()
        });
        e.register(STREAM_INT, |_, words| Ret {
            eax: words[0],
            ..Ret::default()
        });
        logging_double(e, STREAM_END, &log, 6, 0);
        let handler = e.mem.alloc(8);
        let handler_vtable = e.mem.alloc(0x20);
        e.mem.set_u32(handler, handler_vtable);
        e.mem.set_u32(handler_vtable + 0xc, ASSERT_SLOT);
        e.mem.set_u32(ERROR_HANDLER, handler);
        logging_double(e, ASSERT_SLOT, &log, 7, 0);
        let allocator = router(e, &log);
        let mut r = Rig { e, object,
            triangle,
            log,
            flags,
            allocator,
        };
        let _handler = error_handler(&mut r, 1);
        let out = r.e.mem.alloc(8);
args![out, 5u32, r.object].to_vec()
}).run().assert_same();
    }
}

mod hkpconvexradiusbuilder {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::agent_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const BUILDER_TOLERANCE: u32 = 0x08;
    const HALF: u32 = 0x0101_6248;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MINUS_ONE: u32 = 0x0101_2054;
    const MINUS_THOUSAND: u32 = 0x0101_b31c;
    const MINUS_ZERO: u32 = 0x010c_4990;
    const ONE: u32 = 0x0101_2068;
    const RADIUS_MARGIN: u32 = 0x0102_3b88;
    const SIGN_MASK: u32 = 0x010c_44d0;
    const THREE: u32 = 0x0101_7718;
    const TRIANGLE_EPSILON: u32 = 0x0101_7d00;
    const ZERO: u32 = 0x0101_1d78;
    const ALLOCATOR: u32 = 0x0900_0000;
    struct World<'a> {
        e: &'a mut Engine,
        log: Log,
        allocator: u32,
        builder: u32,
        out: u32,
    }
    fn double(
        e: &mut Engine,
        log: &Log,
        address: u32,
        body: impl Fn(&mut Engine, &[u32]) -> u32 + 'static,
    ) {
        let log = Rc::clone(log);
        e.register_double(address, move |e, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: body(e, a),
                ..Ret::default()
            }
        });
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

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    const GET_ORIGINAL_VERTICES: u32 = 0x00d5_9200;
    const GET_PLANE_EQUATIONS: u32 = 0x00d5_8d50;
    const SHAPE_RADIUS: u32 = 0x10;
    const SHAPE_TYPE: u32 = 0x0c;
    fn make_shape(e: &mut Engine, shape_type: u32, radius: f32) -> u32 {
        let shape = e.mem.alloc(0x60);
        e.mem.set_u32(shape + SHAPE_TYPE, shape_type);
        e.mem.set_f32(shape + SHAPE_RADIUS, radius);
        shape
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    const CREATE_CONVEX_GEOMETRY: u32 = 0x00d5_a5e0;
    const CREATE_VERTICES_FROM_PLANES: u32 = 0x00d5_a6a0;
    const DISPLAY_CONVEX_CONSTRUCTOR: u32 = 0x00de_1d20;
    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;
    fn plane_doubles(world: &mut World) -> Seen {
        let record = seen();
        let noted = Rc::clone(&record);
        let (e, log) = (&mut world.e, &world.log);
        double(e, log, CREATE_VERTICES_FROM_PLANES, |e, a| {
            let data = e.mem.alloc(32);
            store_vec(e, data, [1.0, 2.0, 3.0, 0.0]);
            store_vec(e, data + 16, [4.0, 5.0, 6.0, 0.0]);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 4, 2);
            e.mem.set_u32(a[1] + 8, 2);
            0
        });
        double(e, log, SET_TRANSFORMED_POS, |e, a| {
            let mut v = load_vec(e, a[2]);
            v[0] += 10.0;
            store_vec(e, a[0], v);
            0
        });
        double(e, log, CREATE_CONVEX_GEOMETRY, move |e, a| {
            let data = e.mem.u32(a[0]);
            let count = e.mem.u32(a[0] + 4);
            let mut notes = noted.borrow_mut();
            notes.push([count as f32, e.mem.u32(a[0] + 8) as f32, 0.0, 0.0]);
            for index in 0..count {
                notes.push(load_vec(e, data + 16 * index));
            }
            0
        });
        double(e, log, DISPLAY_CONVEX_CONSTRUCTOR, |_, _| 0x7777);
        record
    }
    type Seen = Rc<RefCell<Vec<Vec4>>>;
    fn seen() -> Seen {
        Rc::new(RefCell::new(Vec::new()))
    }
    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    const USER_BUILDER: u32 = 0x0126_9ce4;
    const USER_FUNCTION: u32 = 0x0910_0000;
    const USER_TYPE: u32 = 30;
    fn user_builder(e: &mut Engine) {
        let list = e.mem.alloc(0x20);
        let entries = e.mem.alloc(0x20);
        e.mem.set_u32(entries, OTHER_USER_FUNCTION);
        e.mem.set_u32(entries + 4, USER_TYPE + 1);
        e.mem.set_u32(entries + 8, USER_FUNCTION);
        e.mem.set_u32(entries + 12, USER_TYPE);
        e.mem.set_u32(list + 8, entries);
        e.mem.set_u32(list + 0xc, 2);
        e.mem.set_u32(USER_BUILDER, list);
    }
    const OTHER_USER_FUNCTION: u32 = 0x0910_0100;
    #[test]
    fn hkp_user_convex_radius_builder_scalar_deleting_destructor() {
        Diff::new(entry!(0x00de_10e0, agent_ops::hkpconvexradiusbuilder::hkp_user_convex_radius_builder_scalar_deleting_destructor(Ptr, u32) -> Ptr)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        e.set_global(ZERO, 0.0f32);
        e.set_global(THREE, 3.0f32);
        e.set_global(HALF, 0.5f32);
        e.set_global(MINUS_ZERO, -0.0f32);
        e.set_global(ONE, 1.0f32);
        e.set_global(MINUS_ONE, -1.0f32);
        e.set_global(MINUS_THOUSAND, -1000.0f32);
        e.set_global(TRIANGLE_EPSILON, 0.001f32);
        e.set_global(RADIUS_MARGIN, 0.005f64);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }
        let allocator = logging_object(e, &log, ALLOCATOR);
        double(e, &log, ALLOCATOR + 4, |e, a| e.mem.alloc(a[1]));
        double(e, &log, ALLOCATOR + 0xc, |e, a| {
            let size = e.mem.u32(a[1]);
            e.mem.alloc(size)
        });
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        log_double(e, &log, MEMORY_ROUTER, router);
        double(e, &log, ARRAY_RESERVE, |e, a| {
            let (array, capacity, size) = (a[1], a[2], a[3]);
            let data = e.mem.alloc(capacity * size);
            let old = e.mem.u32(array);
            let used = e.mem.u32(array + 4) * size;
            for offset in 0..used {
                let byte = e.mem.u8(old + offset);
                e.mem.set_u8(data + offset, byte);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            0
        });
        let builder = e.mem.alloc(0x20);
        e.mem.set_f32(builder + BUILDER_TOLERANCE, 0.01);
        let out = e.mem.alloc(0xc);
        let room = e.mem.alloc(0x40);
        e.mem.set_u32(out, room);
        e.mem.set_u32(out + 8, 16);
        let world = World { e, log,
            allocator,
            builder,
            out,
        };
        let _allocator = world.allocator;
        let _log=&world.log;
        let this = world.e.mem.alloc(0x20);
        world.e.mem.set_u16(this + 4, 0x18);
        world.e.mem.set_u32(this + 8, 0x1234);
        world.e.mem.set_u32(this + 0xc, 3);
        world.e.mem.set_u32(this + 0x10, 5);
args![this, 1u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn get_plane_to_surface_distance() {
        Diff::new(entry!(0x00de_3110, agent_ops::hkpconvexradiusbuilder::get_plane_to_surface_distance(Ptr) -> f32)).goes_by_address(&[0x00d5_8d50,0x00d5_9200,0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        e.set_global(ZERO, 0.0f32);
        e.set_global(THREE, 3.0f32);
        e.set_global(HALF, 0.5f32);
        e.set_global(MINUS_ZERO, -0.0f32);
        e.set_global(ONE, 1.0f32);
        e.set_global(MINUS_ONE, -1.0f32);
        e.set_global(MINUS_THOUSAND, -1000.0f32);
        e.set_global(TRIANGLE_EPSILON, 0.001f32);
        e.set_global(RADIUS_MARGIN, 0.005f64);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }
        let allocator = logging_object(e, &log, ALLOCATOR);
        double(e, &log, ALLOCATOR + 4, |e, a| e.mem.alloc(a[1]));
        double(e, &log, ALLOCATOR + 0xc, |e, a| {
            let size = e.mem.u32(a[1]);
            e.mem.alloc(size)
        });
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        log_double(e, &log, MEMORY_ROUTER, router);
        double(e, &log, ARRAY_RESERVE, |e, a| {
            let (array, capacity, size) = (a[1], a[2], a[3]);
            let data = e.mem.alloc(capacity * size);
            let old = e.mem.u32(array);
            let used = e.mem.u32(array + 4) * size;
            for offset in 0..used {
                let byte = e.mem.u8(old + offset);
                e.mem.set_u8(data + offset, byte);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            0
        });
        let builder = e.mem.alloc(0x20);
        e.mem.set_f32(builder + BUILDER_TOLERANCE, 0.01);
        let out = e.mem.alloc(0xc);
        let room = e.mem.alloc(0x40);
        e.mem.set_u32(out, room);
        e.mem.set_u32(out + 8, 16);
        let world = World { e, log,
            allocator,
            builder,
            out,
        };
        let _allocator = world.allocator;
        let log=&world.log;
        let planes = world.e.mem.alloc(12);
        let plane_data = world.e.mem.alloc(32);
        store_vec(world.e, plane_data, [0.0, 1.0, 0.0, -2.0]);
        store_vec(world.e, plane_data + 16, [1.0, 0.0, 0.0, -10.0]);
        world.e.mem.set_u32(planes, plane_data);
        world.e.mem.set_u32(planes + 4, 2);
        double(world.e, log, GET_PLANE_EQUATIONS, move |_, _| planes);
        double(world.e, log, GET_ORIGINAL_VERTICES, |e, a| {
            let data = e.mem.alloc(32);
            store_vec(e, data, [0.0, 5.0, 0.0, 0.0]);
            store_vec(e, data + 16, [1.0, 3.0, 0.0, 0.0]);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 4, 2);
            e.mem.set_u32(a[1] + 8, 5);
            0
        });
        let shape = make_shape(world.e, 6, 0.1);
args![shape].to_vec()
}).run().assert_same();
    }

    #[test]
    fn add_bounding_planes() {
        Diff::new(entry!(
            0x00de_3200,
            agent_ops::hkpconvexradiusbuilder::add_bounding_planes(Ptr, Ptr, f32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            e.set_global(ZERO, 0.0f32);
            e.set_global(THREE, 3.0f32);
            e.set_global(HALF, 0.5f32);
            e.set_global(MINUS_ZERO, -0.0f32);
            e.set_global(ONE, 1.0f32);
            e.set_global(MINUS_ONE, -1.0f32);
            e.set_global(MINUS_THOUSAND, -1000.0f32);
            e.set_global(TRIANGLE_EPSILON, 0.001f32);
            e.set_global(RADIUS_MARGIN, 0.005f64);
            for lane in 0..4 {
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }
            let allocator = logging_object(e, &log, ALLOCATOR);
            double(e, &log, ALLOCATOR + 4, |e, a| e.mem.alloc(a[1]));
            double(e, &log, ALLOCATOR + 0xc, |e, a| {
                let size = e.mem.u32(a[1]);
                e.mem.alloc(size)
            });
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            log_double(e, &log, MEMORY_ROUTER, router);
            double(e, &log, ARRAY_RESERVE, |e, a| {
                let (array, capacity, size) = (a[1], a[2], a[3]);
                let data = e.mem.alloc(capacity * size);
                let old = e.mem.u32(array);
                let used = e.mem.u32(array + 4) * size;
                for offset in 0..used {
                    let byte = e.mem.u8(old + offset);
                    e.mem.set_u8(data + offset, byte);
                }
                e.mem.set_u32(array, data);
                e.mem.set_u32(array + 8, capacity);
                0
            });
            let builder = e.mem.alloc(0x20);
            e.mem.set_f32(builder + BUILDER_TOLERANCE, 0.01);
            let out = e.mem.alloc(0xc);
            let room = e.mem.alloc(0x40);
            e.mem.set_u32(out, room);
            e.mem.set_u32(out + 8, 16);
            let world = World {
                e,
                log,
                allocator,
                builder,
                out,
            };
            let _allocator = world.allocator;
            let log = &world.log;
            let shape = world.e.mem.alloc(0x20);
            let vtable = world.e.mem.alloc(0x40);
            world.e.mem.set_u32(vtable + 0x1c, 0x0920_0000);
            world.e.mem.set_u32(shape, vtable);
            double(world.e, log, 0x0920_0000, |e, a| {
                store_vec(e, a[3], [-1.0, -2.0, -3.0, 0.0]);
                store_vec(e, a[3] + 16, [4.0, 5.0, 6.0, 0.0]);
                0
            });
            let array = world.e.mem.alloc(12);
            let data = world.e.mem.alloc(32);
            store_vec(world.e, data, [9.0, 9.0, 9.0, 9.0]);
            world.e.mem.set_u32(array, data);
            world.e.mem.set_u32(array + 4, 1);
            world.e.mem.set_u32(array + 8, 2);
            args![array, shape, 0.25f32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn create_convex_display_from_planes() {
        Diff::new(entry!(0x00de_3360, agent_ops::hkpconvexradiusbuilder::create_convex_display_from_planes(Ptr, Ptr) -> u32)).goes_by_address(&[0x00d5_a6a0,0x00c8_5750,0x00c9_08c0,0x00c7_f640,0x00d5_a5e0,0x00de_1d20]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        e.set_global(ZERO, 0.0f32);
        e.set_global(THREE, 3.0f32);
        e.set_global(HALF, 0.5f32);
        e.set_global(MINUS_ZERO, -0.0f32);
        e.set_global(ONE, 1.0f32);
        e.set_global(MINUS_ONE, -1.0f32);
        e.set_global(MINUS_THOUSAND, -1000.0f32);
        e.set_global(TRIANGLE_EPSILON, 0.001f32);
        e.set_global(RADIUS_MARGIN, 0.005f64);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }
        let allocator = logging_object(e, &log, ALLOCATOR);
        double(e, &log, ALLOCATOR + 4, |e, a| e.mem.alloc(a[1]));
        double(e, &log, ALLOCATOR + 0xc, |e, a| {
            let size = e.mem.u32(a[1]);
            e.mem.alloc(size)
        });
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        log_double(e, &log, MEMORY_ROUTER, router);
        double(e, &log, ARRAY_RESERVE, |e, a| {
            let (array, capacity, size) = (a[1], a[2], a[3]);
            let data = e.mem.alloc(capacity * size);
            let old = e.mem.u32(array);
            let used = e.mem.u32(array + 4) * size;
            for offset in 0..used {
                let byte = e.mem.u8(old + offset);
                e.mem.set_u8(data + offset, byte);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            0
        });
        let builder = e.mem.alloc(0x20);
        e.mem.set_f32(builder + BUILDER_TOLERANCE, 0.01);
        let out = e.mem.alloc(0xc);
        let room = e.mem.alloc(0x40);
        e.mem.set_u32(out, room);
        e.mem.set_u32(out + 8, 16);
        let mut world = World { e, log,
            allocator,
            builder,
            out,
        };
        let _record = plane_doubles(&mut world);
        let _allocator = world.allocator;
        let _log=&world.log;
        let planes = world.e.mem.alloc(12);
        let transform = world.e.mem.alloc(0x40);
args![planes, transform].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_convex_radius_builder_build_display_geometries() {
        Diff::new(entry!(
            0x00de_4420,
            agent_ops::hkpconvexradiusbuilder::hkp_convex_radius_builder_build_display_geometries(
                Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            e.set_global(ZERO, 0.0f32);
            e.set_global(THREE, 3.0f32);
            e.set_global(HALF, 0.5f32);
            e.set_global(MINUS_ZERO, -0.0f32);
            e.set_global(ONE, 1.0f32);
            e.set_global(MINUS_ONE, -1.0f32);
            e.set_global(MINUS_THOUSAND, -1000.0f32);
            e.set_global(TRIANGLE_EPSILON, 0.001f32);
            e.set_global(RADIUS_MARGIN, 0.005f64);
            for lane in 0..4 {
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }
            let allocator = logging_object(e, &log, ALLOCATOR);
            double(e, &log, ALLOCATOR + 4, |e, a| e.mem.alloc(a[1]));
            double(e, &log, ALLOCATOR + 0xc, |e, a| {
                let size = e.mem.u32(a[1]);
                e.mem.alloc(size)
            });
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            log_double(e, &log, MEMORY_ROUTER, router);
            double(e, &log, ARRAY_RESERVE, |e, a| {
                let (array, capacity, size) = (a[1], a[2], a[3]);
                let data = e.mem.alloc(capacity * size);
                let old = e.mem.u32(array);
                let used = e.mem.u32(array + 4) * size;
                for offset in 0..used {
                    let byte = e.mem.u8(old + offset);
                    e.mem.set_u8(data + offset, byte);
                }
                e.mem.set_u32(array, data);
                e.mem.set_u32(array + 8, capacity);
                0
            });
            let builder = e.mem.alloc(0x20);
            e.mem.set_f32(builder + BUILDER_TOLERANCE, 0.01);
            let out = e.mem.alloc(0xc);
            let room = e.mem.alloc(0x40);
            e.mem.set_u32(out, room);
            e.mem.set_u32(out + 8, 16);
            let w = World {
                e,
                log,
                allocator,
                builder,
                out,
            };
            user_builder(w.e);
            let record = Rc::new(RefCell::new(Vec::new()));
            let noted = Rc::clone(&record);
            double(w.e, &w.log, USER_FUNCTION, move |e, a| {
                *noted.borrow_mut() = (0..16).map(|word| e.mem.f32(a[1] + 4 * word)).collect();
                0
            });
            w.e.mem.set_u32(w.builder + 0xc, 0x99);
            w.e.mem.set_u32(w.out + 4, 5);
            let shape = make_shape(w.e, USER_TYPE, 0.5);
            args![w.builder, shape, w.out].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_101_the_forward_pass_alternates_the_apply_helper_with_the_row_subtraction {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{agent_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const MATRIX_APPLY: u32 = 0x00e2_9510;
    pub(crate) fn movaps(e: &Engine, at: u32) -> Xmm {
        std::array::from_fn(|lane| e.mem.f32(at.wrapping_add(4 * lane as u32)))
    }
    pub(crate) fn store_xmm(e: &mut Engine, at: u32, v: Xmm) {
        for (lane, value) in v.iter().enumerate() {
            e.mem.set_f32(at.wrapping_add(4 * lane as u32), *value);
        }
    }
    pub(crate) type Xmm = [f32; 4];
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Chain {
        ctx: u32,
        rows: u32,
        count: u32,
    }
    fn fill(e: &mut Engine, at: u32, words: u32, seed: &mut u32) {
        for word in 0..words {
            let value = small(seed);
            e.mem.set_f32(at + 4 * word, value);
        }
    }
    fn put(e: &mut Engine, at: u32, lanes: [f32; 4]) {
        store_xmm(e, at, lanes);
    }
    fn recording(
        e: &mut Engine,
        address: u32,
        body: impl Fn(&mut Engine, &[u32]) + 'static,
    ) -> CallLog {
        let log: CallLog = Rc::default();
        let seen = log.clone();
        e.register_double(address, move |e, a| {
            seen.borrow_mut().push(a.to_vec());
            body(e, a);
            Ret::default()
        });
        log
    }
    fn sum(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
        [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
    }
    fn vector(e: &Engine, at: u32) -> [f32; 4] {
        movaps(e, at)
    }
    type CallLog = Rc<RefCell<Vec<Vec<u32>>>>;

    fn small(seed: &mut u32) -> f32 {
        *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        ((*seed >> 16) % 7) as f32 - 3.0
    }

    const BUILD_CHAIN_ROWS: u32 = 0x00df_19e0;
    const OUTPUT_BIAS: u32 = 0x010c_9300;
    #[test]
    fn the_forward_pass_alternates_the_apply_helper_with_the_row_subtraction() {
        Diff::new(entry!(0x00df_11a0, agent_ops::support_101_the_forward_pass_alternates_the_apply_helper_with_the_row_subtraction::the_forward_pass_alternates_the_apply_helper_with_the_row_subtraction(Ptr, Ptr))).goes_by_address(&[0x00e2_9510]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let count: u32 = 2;
let seed: u32 =  31;


        let mut seed = seed;
        let info = e.mem.alloc(0x80);
        let ctx = e.mem.alloc(0x30);
        let links = e.mem.alloc(0x90 * count);
        let seconds = e.mem.alloc(0x60 * count);
        let table = e.mem.alloc(4 * (count + 1));
        let bodies = e.mem.alloc(0x100 * (count + 1));
        let matrices = e.mem.alloc(0x3c0 * count);
        let flags = e.mem.alloc(0x40 * count);
        let vectors = e.mem.alloc(0x20 * (count + 1));
        let rows = e.mem.alloc(0x20 * count);
        e.mem.set_f32(info + 0x40, 2.0);
        fill(e, links, 0x90 / 4 * count, &mut seed);
        fill(e, seconds, 0x60 / 4 * count, &mut seed);
        fill(e, bodies, 0x100 / 4 * (count + 1), &mut seed);
        fill(e, flags, 0x40 / 4 * count, &mut seed);
        for index in 0..=count {
            e.mem.set_u32(table + 4 * index, 0x100 * index);
        }
        for word in 0..0x20 / 4 * count {
            e.mem.set_f32(rows + 4 * word, 99.0);
        }
        for (word, value) in [
            (0, info),
            (1, count),
            (2, 3.0f32.to_bits()),
            (3, 2.0f32.to_bits()),
            (4, links),
            (5, seconds),
            (6, table),
            (7, bodies),
            (8, matrices),
            (9, flags),
            (10, vectors),
            (11, rows),
        ] {
            e.mem.set_u32(ctx + 4 * word, value);
        }
        let c = Chain{ctx,
            rows,
            count,
        };
        let out = e.mem.alloc(0x20 * 3);
        let rows = e.mem.u32(c.ctx + 0x2c);
        put(e, rows, [10.0, 20.0, 30.0, 40.0]);
        put(e, rows + 0x10, [50.0, 60.0, 70.0, 80.0]);
        put(e, rows + 0x20, [1.0, 2.0, 3.0, 4.0]);
        put(e, rows + 0x30, [5.0, 6.0, 7.0, 8.0]);
        let _log = recording(e, MATRIX_APPLY, |e, a| {
            let first = sum(vector(e, a[2]), [1.0, 2.0, 3.0, 4.0]);
            let second = sum(vector(e, a[2] + 0x10), [5.0, 6.0, 7.0, 8.0]);
            put(e, a[0], first);
            put(e, a[0] + 0x10, second);
        });
args![c.ctx, out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn a_chain_block_is_written_into_the_output_buffer() {
        Diff::new(entry!(0x00df_21c0, agent_ops::support_101_the_forward_pass_alternates_the_apply_helper_with_the_row_subtraction::a_chain_block_is_written_into_the_output_buffer(Ptr, u32, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f64(OUTPUT_BIAS, 1.192_092_895_507_812_5e-7);
        let source = e.mem.alloc(0x40);
        let array = e.mem.alloc(0x20);
        let records = e.mem.alloc(0x100);
        let out = e.mem.alloc(0x1000);
        let cursor = e.mem.alloc(4);
        e.mem.set_u32(cursor, out);
        e.mem.set_f32(out, 1.5);
        e.mem.set_u32(source, 2);
        e.mem.set_f32(source + 4, 1.25);
        e.mem.set_f32(source + 8, 2.5);
        e.mem.set_u32(source + 0x1c, array);
        e.mem.set_u32(source + 0x20, 0x7777);
        e.mem.set_u32(source + 0x24, records);
        e.mem.set_f32(source + 0x28, 3.5);
        e.mem.set_u32(source + 0x2c, 0xaabb);
        for word in 0..3u32 {
            e.mem.set_u32(array + 4 * word, 0x100 + word);
        }
        for word in 0..32u32 {
            e.mem.set_u32(records + 4 * word, 0x200 + word);
        }
        let _log = recording(e, BUILD_CHAIN_ROWS, |_, _| {});
args![source, 0x99u32, cursor].to_vec()
}).run().assert_same();
    }
}

mod hkpcpuworldraycastjob {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{agent_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const OWNER_SLOT: u32 = 0x0900_105c;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Prepare {
        log: Log,
        owner: u32,
        request: u32,
        state: u32,
        collector: u32,
        cell: u32,
    }
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }
    pub(crate) fn object_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x80);
        for (slot, target) in slots {
            e.mem.set_u32(vtable + slot, *target);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }
    pub(crate) fn set_floats(e: &mut Engine, addr: u32, values: [f32; 4]) {
        for (lane, value) in values.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;
    const CAST_SLOT: u32 = 0x0900_1020;
    const COLLECT_SLOT: u32 = 0x0900_1024;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Cast {
        log: Log,
        this: u32,
        out: u32,
        hit: u32,
        list: u32,
        entries: u32,
        object: u32,
    }
    const FILTER_SLOT: u32 = 0x0900_1004;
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
    #[test]
    fn preparing_a_ray_with_a_collector_fills_state_collector_and_cell() {
        Diff::new(entry!(0x00df_89b0, agent_ops::hkpcpuworldraycastjob::preparing_a_ray_with_a_collector_fills_state_collector_and_cell(u32, Ptr, Ptr, Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let neighbour_flag: u8 = 1;
let collector_flag: u8 =  1;


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let sink = log.clone();
        e.register_double(OWNER_SLOT, move |e, a| {
            let mut words = a.to_vec();
            words.extend((0..8).map(|word| e.mem.u32(a[1] + 4 * word)));
            sink.borrow_mut().push((OWNER_SLOT, words));
            Ret {
                eax: 0x77,
                ..Ret::default()
            }
        });
        let owner = object_with_slots(e, &[(0x5c, OWNER_SLOT)]);
        let request = e.mem.alloc(0x40);
        set_floats(e, request, [1.0, 2.0, 3.0, 4.0]);
        let cell = e.mem.alloc(0x60);
        e.mem.set_u32(request + 0x24, 0x24);
        e.mem.set_u8(request + 0x20, neighbour_flag);
        e.mem.set_u32(request + 0x30, cell);
        e.mem.set_u32(request + 0x34, 0x34);
        e.mem.set_u8(request + 0x3c, collector_flag);
        let state = e.mem.alloc(0x80);
        e.mem.set_u32(state + 0x10, 0x5000);
        let collector = e.mem.alloc(0x20);
        let p = Prepare{log,
            owner,
            request,
            state,
            collector,
            cell,
        };
args![p.owner, p.request, p.state, p.collector].to_vec()
}).run().assert_same();
    }

    #[test]
    fn a_null_object_only_clears_the_output_byte() {
        Diff::new(entry!(0x00df_8aa0, agent_ops::hkpcpuworldraycastjob::a_null_object_only_clears_the_output_byte(Ptr, Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let object_present: bool = false;
let verdict: u8 =  1;


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let answer = e.mem.alloc(4);
        e.mem.set_u8(answer, verdict);
        log_double(e, &log, FILTER_SLOT, answer);
        let filter_vtable = e.mem.alloc(0x10);
        e.mem.set_u32(filter_vtable + 4, FILTER_SLOT);
        let filter = e.mem.alloc(0x40);
        e.mem.set_u32(filter + 0x14, filter_vtable);
        let list = e.mem.alloc(0x50);
        e.mem.set_u32(list + 0x34, 2);
        let entries = e.mem.alloc(0x180);
        let matrix = e.mem.alloc(0x40);
        set_floats(e, matrix, [2.0, 0.0, 0.0, 0.0]);
        set_floats(e, matrix + 0x10, [0.0, 3.0, 0.0, 0.0]);
        set_floats(e, matrix + 0x20, [0.0, 0.0, 4.0, 0.0]);
        set_floats(e, matrix + 0x30, [1.0, 1.0, 1.0, 0.0]);
        let ray = e.mem.alloc(0x20);
        set_floats(e, ray, [3.0, 5.0, 7.0, 0.0]);
        set_floats(e, ray + 0x10, [5.0, 9.0, 13.0, 0.0]);
        let object = object_with_slots(e, &[(0x20, CAST_SLOT), (0x24, COLLECT_SLOT)]);
        let hit = e.mem.alloc(0x10);
        e.mem.set_u32(hit, if object_present { object } else { 0 });
        e.mem.set_u32(hit + 8, matrix);
        let this = e.mem.alloc(0x80);
        e.mem.set_u32(this + 0x10, filter);
        e.mem.set_f32(this + 0x14, 1.0);
        e.mem.set_u32(this + 0x1c, list);
        e.mem.set_u32(this + 0x20, ray);
        e.mem.set_u32(this + 0x24, entries);
        e.mem.set_u32(this + 0x28, entries);
        let out = e.mem.alloc(4);
        e.mem.set_u8(out, 0xff);
        let c = Cast{log,
            this,
            out,
            hit,
            list,
            entries,
            object,
        };
args![c.this, c.out, c.hit].to_vec()
}).run().assert_same();
    }
}

mod hkplatformobjectwriter {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::agent_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const OFFSET_WRITER_CONSTRUCT: u32 = 0x00e0_2ef0;
    const CONVERTER_DOUBLE: u32 = 0x0900_0300;
    const OK_DOUBLE: u32 = 0x0900_0200;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Rig {
        log: Log,
        this: u32,
        stream: u32,
        converter: u32,
        status: u32,
    }
    const TELL_DOUBLE: u32 = 0x0900_0400;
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
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }
    fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for (slot, function) in slots {
            e.mem.set_u32(vtable + slot, *function);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }
    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;
    #[test]
    fn hk_platform_object_writer_write_object() {
        Diff::new(entry!(0x00e0_2a80, agent_ops::hkplatformobjectwriter::hk_platform_object_writer_write_object(Ptr, Ptr, Ptr, Ptr, Ptr) -> u32)).goes_by_address(&[0x00e0_2ef0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let cache: u32 = 0;
let status_byte: u8 =  0;


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let converter = object(e, &[(0xc, CONVERTER_DOUBLE)]);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 8, converter);
        e.mem.set_u32(this + 0xc, cache);
        let status = e.mem.alloc(4);
        e.mem.set_u8(status, status_byte);
        let stream = object(e, &[(0xc, OK_DOUBLE), (0x20, TELL_DOUBLE)]);
        e.register_double(OK_DOUBLE, move |_, _| Ret {
            eax: status,
            ..Ret::default()
        });
        log_double(e, &log, TELL_DOUBLE, 0x44);
        log_double(e, &log, OFFSET_WRITER_CONSTRUCT, 0);
        let r = Rig{log,
            this,
            stream,
            converter,
            status,
        };
        log_double(e, &r.log, CONVERTER_DOUBLE, 0);
        let (object, class, extra) = (0x1000u32, 0x2000u32, 0x3000u32);
args![r.this, r.stream, object, class, extra].to_vec()
}).run().assert_same();
    }
}

mod hkobjectcopier {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::agent_ops;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARCHIVE_STREAM_WRITER: u32 = 0x00d6_0800;
    const ARCHIVE_WRITE16: u32 = 0x00d6_0900;
    const ARCHIVE_WRITE32: u32 = 0x00d6_0940;
    const ARCHIVE_WRITE32U: u32 = 0x00d6_0960;
    const ARCHIVE_WRITE8: u32 = 0x00d6_05b0;
    const ARCHIVE_WRITE_ARRAY: u32 = 0x00d6_0600;
    const ARCHIVE_WRITE_RAW: u32 = 0x00d6_07b0;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const CLASS_DEFAULT: u32 = 0x00d4_71c0;
    const CLASS_MEMBER: u32 = 0x00d4_6f20;
    const CLASS_MEMBER_BY_NAME: u32 = 0x00d4_6fe0;
    const CLASS_NAME: u32 = 0x00d4_6d40;
    const CLASS_NUM_MEMBERS: u32 = 0x00d4_6f00;
    const CLASS_OBJECT_SIZE: u32 = 0x00d4_70d0;
    const LOGGER_GLOBAL: u32 = 0x0126_8360;
    const MEMBER_ARRAY_MEMBER_SIZE: u32 = 0x00d8_6b40;
    const MEMBER_ARRAY_SIZE: u32 = 0x00d8_6940;
    const MEMBER_CLASS: u32 = 0x00d8_6920;
    const MEMBER_ENUM: u32 = 0x00d8_6930;
    const MEMBER_ENUM_VALUE: u32 = 0x00d8_6b80;
    const MEMBER_SIZE_IN_BYTES: u32 = 0x00d8_6980;
    const MEMBER_STRUCT_CLASS: u32 = 0x00d8_6910;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const RELOCATION_ADD_LOCAL: u32 = 0x00db_d820;
    const STREAM_APPEND: u32 = 0x00cc_01c0;
    const STREAM_CONSTRUCTOR: u32 = 0x00cb_1600;
    const STREAM_DESTRUCTOR: u32 = 0x00cc_00e0;
    const FREE_ARRAY: u32 = 0x0900_0020;
    const LOGGER_REPORT: u32 = 0x0900_0030;
    type Log = Rc<RefCell<Vec<String>>>;
    const WRITER_SEEK: u32 = 0x0900_0011;
    const WRITER_TELL: u32 = 0x0900_0012;
    const WRITER_WRITE: u32 = 0x0900_0010;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct World {
        log: Log,
        writer: u32,
        archive: u32,
        router: u32,
        position: Rc<Cell<u32>>,
        report_result: Rc<Cell<u32>>,
    }
    fn hex(bytes: &[u8]) -> String {
        bytes
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<Vec<_>>()
            .join("")
    }
    fn install_class_model(e: &mut Engine, log: &Log) {
        e.register(CLASS_NAME, |e, a| Ret {
            eax: e.mem.u32(a[0]),
            ..Ret::default()
        });
        e.register(CLASS_NUM_MEMBERS, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x1c),
            ..Ret::default()
        });
        e.register(CLASS_MEMBER, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x20) + 0x30 * a[1],
            ..Ret::default()
        });
        e.register(CLASS_MEMBER_BY_NAME, |e, a| {
            let members = e.mem.u32(a[0] + 0x20);
            let found = (0..e.mem.u32(a[0] + 0x1c))
                .map(|i| members + 0x30 * i)
                .find(|m| e.mem.u32(*m) == a[1])
                .unwrap_or(0);
            Ret {
                eax: found,
                ..Ret::default()
            }
        });
        e.register(CLASS_OBJECT_SIZE, |e, a| Ret {
            eax: e.mem.u32(a[0] + 8),
            ..Ret::default()
        });
        let seen = Rc::clone(log);
        e.register_double(CLASS_DEFAULT, move |e, a| {
            seen.borrow_mut().push(format!("default:{}", a[1]));

            Ret {
                eax: u32::from(e.mem.u32(a[0] + 0x30) != 0xdead),
                ..Ret::default()
            }
        });
        e.register(MEMBER_ARRAY_SIZE, |e, a| Ret {
            eax: i32::from(e.mem.i16(a[0] + 0xe)) as u32,
            ..Ret::default()
        });
        for address in [MEMBER_CLASS, MEMBER_STRUCT_CLASS] {
            e.register(address, |e, a| Ret {
                eax: e.mem.u32(a[0] + 4),
                ..Ret::default()
            });
        }
        e.register(MEMBER_ENUM, |e, a| Ret {
            eax: e.mem.u32(a[0] + 8),
            ..Ret::default()
        });
        e.register(MEMBER_SIZE_IN_BYTES, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x14),
            ..Ret::default()
        });
        e.register(MEMBER_ARRAY_MEMBER_SIZE, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x18),
            ..Ret::default()
        });
        e.register(MEMBER_ENUM_VALUE, |e, a| Ret {
            eax: e.mem.u32(a[1]),
            ..Ret::default()
        });
        let seen = Rc::clone(log);
        e.register_double(RELOCATION_ADD_LOCAL, move |_, a| {
            seen.borrow_mut().push(format!("local:{}:{}", a[1], a[2]));
            Ret::default()
        });
    }
    fn name(e: &mut Engine, text: &[u8]) -> u32 {
        let block = e.mem.alloc(text.len() as u32 + 1);
        e.mem.set_cstr(block, text);
        block
    }
    fn copier(e: &mut Engine, flags: u32) -> u32 {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x10, 0x00e0_32d0);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this, vtable);
        e.mem.set_u8(this + 8, 4);
        e.mem.set_u8(this + 0xc, 4);
        e.mem.set_u32(this + 0x10, flags);
        this
    }
    fn member(e: &mut Engine, name: u32, ty: u8, subtype: u8, offset: u16, size: u32) -> u32 {
        let record = e.mem.alloc(0x30);
        e.mem.set_u32(record, name);
        e.mem.set_u8(record + 0xc, ty);
        e.mem.set_u8(record + 0xd, subtype);
        e.mem.set_i16(record + 0xe, 1);
        e.mem.set_u16(record + 0x12, offset);
        e.mem.set_u32(record + 0x14, size);
        record
    }
    fn class(e: &mut Engine, name: &[u8], object_size: u32, members: &[u32]) -> u32 {
        let record = e.mem.alloc(0x40);
        let name_text = e.mem.alloc(name.len() as u32 + 1);
        e.mem.set_cstr(name_text, name);
        e.mem.set_u32(record, name_text);
        e.mem.set_u32(record + 8, object_size);
        e.mem.set_u32(record + 0x1c, members.len() as u32);
        let array = e.mem.alloc(0x30 * members.len().max(1) as u32);
        for (i, source) in members.iter().enumerate() {
            let bytes = e.mem.bytes(*source, 0x30);
            e.mem.write(array + 0x30 * i as u32, &bytes);
        }
        e.mem.set_u32(record + 0x20, array);
        record
    }
    #[test]
    fn write_pod_array() {
        Diff::new(entry!(
            0x00e0_3170,
            agent_ops::hkobjectcopier::write_pod_array(u32, i32, u32, Ptr, Ptr)
        ))
        .goes_by_address(&[0x00d6_0600])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let position = Rc::new(Cell::new(0));
            let report_result = Rc::new(Cell::new(0));

            let seen = Rc::clone(&log);
            e.register_double(WRITER_WRITE, move |e, a| {
                seen.borrow_mut().push(format!(
                    "write:{}:{}",
                    a[2],
                    hex(&e.mem.bytes(a[1], a[2].min(32)))
                ));
                Ret {
                    eax: a[2],
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            let cell = Rc::clone(&position);
            e.register_double(WRITER_SEEK, move |_, a| {
                seen.borrow_mut().push(format!("seek:{}:{}", a[1], a[2]));
                cell.set(a[1]);
                Ret::default()
            });
            let cell = Rc::clone(&position);
            e.register_double(WRITER_TELL, move |_, _| Ret {
                eax: cell.get(),
                ..Ret::default()
            });
            let vtable = e.mem.alloc(0x40);
            e.mem.set_u32(vtable + 0x10, WRITER_WRITE);
            e.mem.set_u32(vtable + 0x1c, WRITER_SEEK);
            e.mem.set_u32(vtable + 0x20, WRITER_TELL);
            let writer = e.mem.alloc(0x10);
            e.mem.set_u32(writer, vtable);
            let archive = e.mem.alloc(0x10);
            e.register_double(ARCHIVE_STREAM_WRITER, move |_, _| Ret {
                eax: writer,
                ..Ret::default()
            });

            let seen = Rc::clone(&log);
            e.register_double(ARCHIVE_WRITE_RAW, move |e, a| {
                seen.borrow_mut().push(format!(
                    "raw:{}:{}",
                    a[2],
                    hex(&e.mem.bytes(a[1], a[2].min(32)))
                ));
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(ARCHIVE_WRITE_ARRAY, move |e, a| {
                let total = a[2].wrapping_mul(a[3]).min(32);
                seen.borrow_mut().push(format!(
                    "array:{}x{}:{}",
                    a[2],
                    a[3],
                    hex(&e.mem.bytes(a[1], total))
                ));
                Ret::default()
            });
            for (address, name) in [
                (ARCHIVE_WRITE8, "w8"),
                (ARCHIVE_WRITE16, "w16"),
                (ARCHIVE_WRITE32, "w32"),
                (ARCHIVE_WRITE32U, "w32u"),
            ] {
                let seen = Rc::clone(&log);
                e.register_double(address, move |_, a| {
                    seen.borrow_mut().push(format!("{name}:{:x}", a[1]));
                    Ret::default()
                });
            }

            let temp = e.mem.alloc(0x4000);
            let seen = Rc::clone(&log);
            e.register_double(FREE_ARRAY, move |_, a| {
                seen.borrow_mut().push(format!("free:{}", a[2]));
                Ret::default()
            });
            let heap_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(heap_vtable + 0x10, FREE_ARRAY);
            let heap = e.mem.alloc(0x10);
            e.mem.set_u32(heap, heap_vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router, temp);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });

            let seen = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                seen.borrow_mut().push(format!("more:{}", a[2]));
                let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
                let size = e.mem.u32(a[1] + 4);
                let block = e.mem.alloc(capacity * a[2]);
                let old = e.mem.u32(a[1]);
                if old != 0 {
                    let bytes = e.mem.bytes(old, size * a[2]);
                    e.mem.write(block, &bytes);
                }
                e.mem.set_u32(a[1], block);
                e.mem.set_u32(a[1] + 8, capacity);
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                seen.borrow_mut().push(format!("reserve:{}:{}", a[2], a[3]));
                let block = e.mem.alloc(a[2] * a[3]);
                e.mem.set_u32(a[1], block);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });

            let seen = Rc::clone(&log);
            e.register_double(STREAM_CONSTRUCTOR, move |_, a| {
                seen.borrow_mut().push("stream".to_string());
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            e.register_double(STREAM_APPEND, move |e, a| {
                let text = if a[1] < 0x2000_0000 {
                    format!("<{:x}>", a[1])
                } else {
                    String::from_utf8_lossy(&e.mem.cstr(a[1])).into_owned()
                };
                seen.borrow_mut().push(format!("text:{text}"));
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            e.register_double(STREAM_DESTRUCTOR, move |_, _| {
                seen.borrow_mut().push("stream-end".to_string());
                Ret::default()
            });
            let seen = Rc::clone(&log);
            let result = Rc::clone(&report_result);
            e.register_double(LOGGER_REPORT, move |_, a| {
                seen.borrow_mut()
                    .push(format!("report:{}:{:x}:{:x}", a[1], a[2], a[5]));
                Ret {
                    eax: result.get(),
                    ..Ret::default()
                }
            });
            let logger_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(logger_vtable + 0xc, LOGGER_REPORT);
            let logger = e.mem.alloc(0x10);
            e.mem.set_u32(logger, logger_vtable);
            e.mem.set_u32(LOGGER_GLOBAL, logger);
            install_class_model(e, &log);
            let w = World {
                log,
                writer,
                archive,
                router,
                position,
                report_result,
            };
            let data = e.mem.alloc(0x40);
            args![1u32, 3u32, 2u32, w.archive, data].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn pad_up() {
        Diff::new(entry!(
            0x00e0_3360,
            agent_ops::hkobjectcopier::pad_up(u32, Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let position = Rc::new(Cell::new(0));
            let report_result = Rc::new(Cell::new(0));

            let seen = Rc::clone(&log);
            e.register_double(WRITER_WRITE, move |e, a| {
                seen.borrow_mut().push(format!(
                    "write:{}:{}",
                    a[2],
                    hex(&e.mem.bytes(a[1], a[2].min(32)))
                ));
                Ret {
                    eax: a[2],
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            let cell = Rc::clone(&position);
            e.register_double(WRITER_SEEK, move |_, a| {
                seen.borrow_mut().push(format!("seek:{}:{}", a[1], a[2]));
                cell.set(a[1]);
                Ret::default()
            });
            let cell = Rc::clone(&position);
            e.register_double(WRITER_TELL, move |_, _| Ret {
                eax: cell.get(),
                ..Ret::default()
            });
            let vtable = e.mem.alloc(0x40);
            e.mem.set_u32(vtable + 0x10, WRITER_WRITE);
            e.mem.set_u32(vtable + 0x1c, WRITER_SEEK);
            e.mem.set_u32(vtable + 0x20, WRITER_TELL);
            let writer = e.mem.alloc(0x10);
            e.mem.set_u32(writer, vtable);
            let archive = e.mem.alloc(0x10);
            e.register_double(ARCHIVE_STREAM_WRITER, move |_, _| Ret {
                eax: writer,
                ..Ret::default()
            });

            let seen = Rc::clone(&log);
            e.register_double(ARCHIVE_WRITE_RAW, move |e, a| {
                seen.borrow_mut().push(format!(
                    "raw:{}:{}",
                    a[2],
                    hex(&e.mem.bytes(a[1], a[2].min(32)))
                ));
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(ARCHIVE_WRITE_ARRAY, move |e, a| {
                let total = a[2].wrapping_mul(a[3]).min(32);
                seen.borrow_mut().push(format!(
                    "array:{}x{}:{}",
                    a[2],
                    a[3],
                    hex(&e.mem.bytes(a[1], total))
                ));
                Ret::default()
            });
            for (address, name) in [
                (ARCHIVE_WRITE8, "w8"),
                (ARCHIVE_WRITE16, "w16"),
                (ARCHIVE_WRITE32, "w32"),
                (ARCHIVE_WRITE32U, "w32u"),
            ] {
                let seen = Rc::clone(&log);
                e.register_double(address, move |_, a| {
                    seen.borrow_mut().push(format!("{name}:{:x}", a[1]));
                    Ret::default()
                });
            }

            let temp = e.mem.alloc(0x4000);
            let seen = Rc::clone(&log);
            e.register_double(FREE_ARRAY, move |_, a| {
                seen.borrow_mut().push(format!("free:{}", a[2]));
                Ret::default()
            });
            let heap_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(heap_vtable + 0x10, FREE_ARRAY);
            let heap = e.mem.alloc(0x10);
            e.mem.set_u32(heap, heap_vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router, temp);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });

            let seen = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                seen.borrow_mut().push(format!("more:{}", a[2]));
                let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
                let size = e.mem.u32(a[1] + 4);
                let block = e.mem.alloc(capacity * a[2]);
                let old = e.mem.u32(a[1]);
                if old != 0 {
                    let bytes = e.mem.bytes(old, size * a[2]);
                    e.mem.write(block, &bytes);
                }
                e.mem.set_u32(a[1], block);
                e.mem.set_u32(a[1] + 8, capacity);
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                seen.borrow_mut().push(format!("reserve:{}:{}", a[2], a[3]));
                let block = e.mem.alloc(a[2] * a[3]);
                e.mem.set_u32(a[1], block);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });

            let seen = Rc::clone(&log);
            e.register_double(STREAM_CONSTRUCTOR, move |_, a| {
                seen.borrow_mut().push("stream".to_string());
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            e.register_double(STREAM_APPEND, move |e, a| {
                let text = if a[1] < 0x2000_0000 {
                    format!("<{:x}>", a[1])
                } else {
                    String::from_utf8_lossy(&e.mem.cstr(a[1])).into_owned()
                };
                seen.borrow_mut().push(format!("text:{text}"));
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            e.register_double(STREAM_DESTRUCTOR, move |_, _| {
                seen.borrow_mut().push("stream-end".to_string());
                Ret::default()
            });
            let seen = Rc::clone(&log);
            let result = Rc::clone(&report_result);
            e.register_double(LOGGER_REPORT, move |_, a| {
                seen.borrow_mut()
                    .push(format!("report:{}:{:x}:{:x}", a[1], a[2], a[5]));
                Ret {
                    eax: result.get(),
                    ..Ret::default()
                }
            });
            let logger_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(logger_vtable + 0xc, LOGGER_REPORT);
            let logger = e.mem.alloc(0x10);
            e.mem.set_u32(logger, logger_vtable);
            e.mem.set_u32(LOGGER_GLOBAL, logger);
            install_class_model(e, &log);
            let w = World {
                log,
                writer,
                archive,
                router,
                position,
                report_result,
            };
            let _top = e.mem.u32(w.router);
            w.position.set(5);
            args![16u32, w.writer].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn write_zero() {
        Diff::new(entry!(
            0x00e0_3460,
            agent_ops::hkobjectcopier::write_zero(Ptr, Ptr, Ptr)
        ))
        .goes_by_address(&[0x00d8_6980, 0x00c8_5750, 0x00d6_07b0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let position = Rc::new(Cell::new(0));
            let report_result = Rc::new(Cell::new(0));

            let seen = Rc::clone(&log);
            e.register_double(WRITER_WRITE, move |e, a| {
                seen.borrow_mut().push(format!(
                    "write:{}:{}",
                    a[2],
                    hex(&e.mem.bytes(a[1], a[2].min(32)))
                ));
                Ret {
                    eax: a[2],
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            let cell = Rc::clone(&position);
            e.register_double(WRITER_SEEK, move |_, a| {
                seen.borrow_mut().push(format!("seek:{}:{}", a[1], a[2]));
                cell.set(a[1]);
                Ret::default()
            });
            let cell = Rc::clone(&position);
            e.register_double(WRITER_TELL, move |_, _| Ret {
                eax: cell.get(),
                ..Ret::default()
            });
            let vtable = e.mem.alloc(0x40);
            e.mem.set_u32(vtable + 0x10, WRITER_WRITE);
            e.mem.set_u32(vtable + 0x1c, WRITER_SEEK);
            e.mem.set_u32(vtable + 0x20, WRITER_TELL);
            let writer = e.mem.alloc(0x10);
            e.mem.set_u32(writer, vtable);
            let archive = e.mem.alloc(0x10);
            e.register_double(ARCHIVE_STREAM_WRITER, move |_, _| Ret {
                eax: writer,
                ..Ret::default()
            });

            let seen = Rc::clone(&log);
            e.register_double(ARCHIVE_WRITE_RAW, move |e, a| {
                seen.borrow_mut().push(format!(
                    "raw:{}:{}",
                    a[2],
                    hex(&e.mem.bytes(a[1], a[2].min(32)))
                ));
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(ARCHIVE_WRITE_ARRAY, move |e, a| {
                let total = a[2].wrapping_mul(a[3]).min(32);
                seen.borrow_mut().push(format!(
                    "array:{}x{}:{}",
                    a[2],
                    a[3],
                    hex(&e.mem.bytes(a[1], total))
                ));
                Ret::default()
            });
            for (address, name) in [
                (ARCHIVE_WRITE8, "w8"),
                (ARCHIVE_WRITE16, "w16"),
                (ARCHIVE_WRITE32, "w32"),
                (ARCHIVE_WRITE32U, "w32u"),
            ] {
                let seen = Rc::clone(&log);
                e.register_double(address, move |_, a| {
                    seen.borrow_mut().push(format!("{name}:{:x}", a[1]));
                    Ret::default()
                });
            }

            let temp = e.mem.alloc(0x4000);
            let seen = Rc::clone(&log);
            e.register_double(FREE_ARRAY, move |_, a| {
                seen.borrow_mut().push(format!("free:{}", a[2]));
                Ret::default()
            });
            let heap_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(heap_vtable + 0x10, FREE_ARRAY);
            let heap = e.mem.alloc(0x10);
            e.mem.set_u32(heap, heap_vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router, temp);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });

            let seen = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                seen.borrow_mut().push(format!("more:{}", a[2]));
                let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
                let size = e.mem.u32(a[1] + 4);
                let block = e.mem.alloc(capacity * a[2]);
                let old = e.mem.u32(a[1]);
                if old != 0 {
                    let bytes = e.mem.bytes(old, size * a[2]);
                    e.mem.write(block, &bytes);
                }
                e.mem.set_u32(a[1], block);
                e.mem.set_u32(a[1] + 8, capacity);
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                seen.borrow_mut().push(format!("reserve:{}:{}", a[2], a[3]));
                let block = e.mem.alloc(a[2] * a[3]);
                e.mem.set_u32(a[1], block);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });

            let seen = Rc::clone(&log);
            e.register_double(STREAM_CONSTRUCTOR, move |_, a| {
                seen.borrow_mut().push("stream".to_string());
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            e.register_double(STREAM_APPEND, move |e, a| {
                let text = if a[1] < 0x2000_0000 {
                    format!("<{:x}>", a[1])
                } else {
                    String::from_utf8_lossy(&e.mem.cstr(a[1])).into_owned()
                };
                seen.borrow_mut().push(format!("text:{text}"));
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            e.register_double(STREAM_DESTRUCTOR, move |_, _| {
                seen.borrow_mut().push("stream-end".to_string());
                Ret::default()
            });
            let seen = Rc::clone(&log);
            let result = Rc::clone(&report_result);
            e.register_double(LOGGER_REPORT, move |_, a| {
                seen.borrow_mut()
                    .push(format!("report:{}:{:x}:{:x}", a[1], a[2], a[5]));
                Ret {
                    eax: result.get(),
                    ..Ret::default()
                }
            });
            let logger_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(logger_vtable + 0xc, LOGGER_REPORT);
            let logger = e.mem.alloc(0x10);
            e.mem.set_u32(logger, logger_vtable);
            e.mem.set_u32(LOGGER_GLOBAL, logger);
            install_class_model(e, &log);
            let w = World {
                log,
                writer,
                archive,
                router,
                position,
                report_result,
            };
            let this = copier(e, 0);

            let plain = member(e, 0, 1, 0, 0, 6);
            args![this, w.archive, plain].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn save_body() {
        Diff::new(entry!(0x00e0_36b0, agent_ops::hkobjectcopier::save_body(Ptr, Ptr, Ptr, Ptr, Ptr) -> u32)).goes_by_address(&[0x00d6_0800,0x00d4_6f00,0x00d4_6f20,0x00d4_6fe0,0x00e0_3100,0x00d8_6980,0x00e0_49c0,0x00e0_3170,0x00e0_3240,0x00d4_70d0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        e.map(0x0126_8000, 0x1000);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let position = Rc::new(Cell::new(0));
        let report_result = Rc::new(Cell::new(0));

        let seen = Rc::clone(&log);
        e.register_double(WRITER_WRITE, move |e, a| {
            seen.borrow_mut().push(format!(
                "write:{}:{}",
                a[2],
                hex(&e.mem.bytes(a[1], a[2].min(32)))
            ));
            Ret {
                eax: a[2],
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        let cell = Rc::clone(&position);
        e.register_double(WRITER_SEEK, move |_, a| {
            seen.borrow_mut().push(format!("seek:{}:{}", a[1], a[2]));
            cell.set(a[1]);
            Ret::default()
        });
        let cell = Rc::clone(&position);
        e.register_double(WRITER_TELL, move |_, _| Ret {
            eax: cell.get(),
            ..Ret::default()
        });
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x10, WRITER_WRITE);
        e.mem.set_u32(vtable + 0x1c, WRITER_SEEK);
        e.mem.set_u32(vtable + 0x20, WRITER_TELL);
        let writer = e.mem.alloc(0x10);
        e.mem.set_u32(writer, vtable);
        let archive = e.mem.alloc(0x10);
        e.register_double(ARCHIVE_STREAM_WRITER, move |_, _| Ret {
            eax: writer,
            ..Ret::default()
        });

        let seen = Rc::clone(&log);
        e.register_double(ARCHIVE_WRITE_RAW, move |e, a| {
            seen.borrow_mut().push(format!(
                "raw:{}:{}",
                a[2],
                hex(&e.mem.bytes(a[1], a[2].min(32)))
            ));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARCHIVE_WRITE_ARRAY, move |e, a| {
            let total = a[2].wrapping_mul(a[3]).min(32);
            seen.borrow_mut().push(format!(
                "array:{}x{}:{}",
                a[2],
                a[3],
                hex(&e.mem.bytes(a[1], total))
            ));
            Ret::default()
        });
        for (address, name) in [
            (ARCHIVE_WRITE8, "w8"),
            (ARCHIVE_WRITE16, "w16"),
            (ARCHIVE_WRITE32, "w32"),
            (ARCHIVE_WRITE32U, "w32u"),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                seen.borrow_mut().push(format!("{name}:{:x}", a[1]));
                Ret::default()
            });
        }

        let temp = e.mem.alloc(0x4000);
        let seen = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            seen.borrow_mut().push(format!("free:{}", a[2]));
            Ret::default()
        });
        let heap_vtable = e.mem.alloc(0x20);
        e.mem.set_u32(heap_vtable + 0x10, FREE_ARRAY);
        let heap = e.mem.alloc(0x10);
        e.mem.set_u32(heap, heap_vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router, temp);
        e.mem.set_u32(router + 0x10, heap);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });

        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            seen.borrow_mut().push(format!("more:{}", a[2]));
            let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
            let size = e.mem.u32(a[1] + 4);
            let block = e.mem.alloc(capacity * a[2]);
            let old = e.mem.u32(a[1]);
            if old != 0 {
                let bytes = e.mem.bytes(old, size * a[2]);
                e.mem.write(block, &bytes);
            }
            e.mem.set_u32(a[1], block);
            e.mem.set_u32(a[1] + 8, capacity);
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            seen.borrow_mut().push(format!("reserve:{}:{}", a[2], a[3]));
            let block = e.mem.alloc(a[2] * a[3]);
            e.mem.set_u32(a[1], block);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });

        let seen = Rc::clone(&log);
        e.register_double(STREAM_CONSTRUCTOR, move |_, a| {
            seen.borrow_mut().push("stream".to_string());
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(STREAM_APPEND, move |e, a| {
            let text = if a[1] < 0x2000_0000 {
                format!("<{:x}>", a[1])
            } else {
                String::from_utf8_lossy(&e.mem.cstr(a[1])).into_owned()
            };
            seen.borrow_mut().push(format!("text:{text}"));
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(STREAM_DESTRUCTOR, move |_, _| {
            seen.borrow_mut().push("stream-end".to_string());
            Ret::default()
        });
        let seen = Rc::clone(&log);
        let result = Rc::clone(&report_result);
        e.register_double(LOGGER_REPORT, move |_, a| {
            seen.borrow_mut()
                .push(format!("report:{}:{:x}:{:x}", a[1], a[2], a[5]));
            Ret {
                eax: result.get(),
                ..Ret::default()
            }
        });
        let logger_vtable = e.mem.alloc(0x20);
        e.mem.set_u32(logger_vtable + 0xc, LOGGER_REPORT);
        let logger = e.mem.alloc(0x10);
        e.mem.set_u32(logger, logger_vtable);
        e.mem.set_u32(LOGGER_GLOBAL, logger);
        install_class_model(e, &log);
        let w = World{log,
            writer,
            archive,
            router,
            position,
            report_result,
        };
        let this = copier(e, 0);
        let a_name = name(e, b"a");
        let b_name = name(e, b"b");
        let c_name = name(e, b"c");
        let in_a = member(e, a_name, 1, 0, 8, 4);
        let class_in = class(e, b"In", 0x10, &[in_a]);
        let out_a = member(e, a_name, 1, 0, 0, 4);
        let out_b = member(e, b_name, 1, 0, 4, 4);
        let out_c = member(e, c_name, 0x1d, 0, 8, 4);
        let class_out = class(e, b"Out", 0x10, &[out_a, out_b, out_c]);
        let data = e.mem.alloc(0x20);
        e.mem.set_u32(data + 8, 0xaabb_ccdd);
        w.position.set(0x100);
args![this, data, class_in, w.archive, class_out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn save_extras() {
        Diff::new(entry!(
            0x00e0_3ea0,
            agent_ops::hkobjectcopier::save_extras(Ptr, Ptr, Ptr, Ptr, Ptr, u32, Ptr, u32)
        ))
        .goes_by_address(&[
            0x00d4_6d40,
            0x00c8_5750,
            0x00c9_0940,
            0x00d4_6f00,
            0x00d4_6f20,
            0x00d4_6fe0,
            0x00e0_3e20,
            0x00d6_0800,
            0x00e0_3360,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let position = Rc::new(Cell::new(0));
            let report_result = Rc::new(Cell::new(0));

            let seen = Rc::clone(&log);
            e.register_double(WRITER_WRITE, move |e, a| {
                seen.borrow_mut().push(format!(
                    "write:{}:{}",
                    a[2],
                    hex(&e.mem.bytes(a[1], a[2].min(32)))
                ));
                Ret {
                    eax: a[2],
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            let cell = Rc::clone(&position);
            e.register_double(WRITER_SEEK, move |_, a| {
                seen.borrow_mut().push(format!("seek:{}:{}", a[1], a[2]));
                cell.set(a[1]);
                Ret::default()
            });
            let cell = Rc::clone(&position);
            e.register_double(WRITER_TELL, move |_, _| Ret {
                eax: cell.get(),
                ..Ret::default()
            });
            let vtable = e.mem.alloc(0x40);
            e.mem.set_u32(vtable + 0x10, WRITER_WRITE);
            e.mem.set_u32(vtable + 0x1c, WRITER_SEEK);
            e.mem.set_u32(vtable + 0x20, WRITER_TELL);
            let writer = e.mem.alloc(0x10);
            e.mem.set_u32(writer, vtable);
            let archive = e.mem.alloc(0x10);
            e.register_double(ARCHIVE_STREAM_WRITER, move |_, _| Ret {
                eax: writer,
                ..Ret::default()
            });

            let seen = Rc::clone(&log);
            e.register_double(ARCHIVE_WRITE_RAW, move |e, a| {
                seen.borrow_mut().push(format!(
                    "raw:{}:{}",
                    a[2],
                    hex(&e.mem.bytes(a[1], a[2].min(32)))
                ));
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(ARCHIVE_WRITE_ARRAY, move |e, a| {
                let total = a[2].wrapping_mul(a[3]).min(32);
                seen.borrow_mut().push(format!(
                    "array:{}x{}:{}",
                    a[2],
                    a[3],
                    hex(&e.mem.bytes(a[1], total))
                ));
                Ret::default()
            });
            for (address, name) in [
                (ARCHIVE_WRITE8, "w8"),
                (ARCHIVE_WRITE16, "w16"),
                (ARCHIVE_WRITE32, "w32"),
                (ARCHIVE_WRITE32U, "w32u"),
            ] {
                let seen = Rc::clone(&log);
                e.register_double(address, move |_, a| {
                    seen.borrow_mut().push(format!("{name}:{:x}", a[1]));
                    Ret::default()
                });
            }

            let temp = e.mem.alloc(0x4000);
            let seen = Rc::clone(&log);
            e.register_double(FREE_ARRAY, move |_, a| {
                seen.borrow_mut().push(format!("free:{}", a[2]));
                Ret::default()
            });
            let heap_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(heap_vtable + 0x10, FREE_ARRAY);
            let heap = e.mem.alloc(0x10);
            e.mem.set_u32(heap, heap_vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router, temp);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });

            let seen = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                seen.borrow_mut().push(format!("more:{}", a[2]));
                let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
                let size = e.mem.u32(a[1] + 4);
                let block = e.mem.alloc(capacity * a[2]);
                let old = e.mem.u32(a[1]);
                if old != 0 {
                    let bytes = e.mem.bytes(old, size * a[2]);
                    e.mem.write(block, &bytes);
                }
                e.mem.set_u32(a[1], block);
                e.mem.set_u32(a[1] + 8, capacity);
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                seen.borrow_mut().push(format!("reserve:{}:{}", a[2], a[3]));
                let block = e.mem.alloc(a[2] * a[3]);
                e.mem.set_u32(a[1], block);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });

            let seen = Rc::clone(&log);
            e.register_double(STREAM_CONSTRUCTOR, move |_, a| {
                seen.borrow_mut().push("stream".to_string());
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            e.register_double(STREAM_APPEND, move |e, a| {
                let text = if a[1] < 0x2000_0000 {
                    format!("<{:x}>", a[1])
                } else {
                    String::from_utf8_lossy(&e.mem.cstr(a[1])).into_owned()
                };
                seen.borrow_mut().push(format!("text:{text}"));
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            e.register_double(STREAM_DESTRUCTOR, move |_, _| {
                seen.borrow_mut().push("stream-end".to_string());
                Ret::default()
            });
            let seen = Rc::clone(&log);
            let result = Rc::clone(&report_result);
            e.register_double(LOGGER_REPORT, move |_, a| {
                seen.borrow_mut()
                    .push(format!("report:{}:{:x}:{:x}", a[1], a[2], a[5]));
                Ret {
                    eax: result.get(),
                    ..Ret::default()
                }
            });
            let logger_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(logger_vtable + 0xc, LOGGER_REPORT);
            let logger = e.mem.alloc(0x10);
            e.mem.set_u32(logger, logger_vtable);
            e.mem.set_u32(LOGGER_GLOBAL, logger);
            install_class_model(e, &log);
            let w = World {
                log,
                writer,
                archive,
                router,
                position,
                report_result,
            };
            let this = copier(e, 0);
            let s_name = name(e, b"s");
            let in_member = member(e, s_name, 0x1d, 0, 4, 4);
            let class_in = class(e, b"In", 8, &[in_member]);
            let out_member = member(e, s_name, 0x1d, 0, 4, 4);
            let class_out = class(e, b"Out", 8, &[out_member]);
            let data = e.mem.alloc(0x10);
            let text = name(e, b"hey");
            e.mem.set_u32(data + 4, text);

            let reloc = e.mem.alloc(0x40);
            w.position.set(0x40);
            args![this, data, class_in, w.archive, class_out, 0x100u32, reloc, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkgpmesh {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::agent_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_GROW: u32 = 0x00c9_0940;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const HK_MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
    const HK_MAP_FIND_KEY: u32 = 0x00cb_18f0;
    const HK_MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;
    const HK_MAP_INSERT: u32 = 0x00cb_1870;
    const HK_MAP_NO_EFFECT: u32 = 0x00a2_9680;
    const HK_MAP_REMOVE: u32 = 0x00cb_1fb0;
    const HK_MAP_RESERVE: u32 = 0x00cb_1fe0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn install_heap(e: &mut Engine) -> HeapLog {
        let log: HeapLog = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, 0x0900_0004);
        e.mem.set_u32(vtable + 8, 0x0900_0008);
        e.mem.set_u32(vtable + 0x0c, 0x0900_000c);
        e.mem.set_u32(vtable + 0x10, 0x0900_0010);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let allocations = Rc::clone(&log);
        e.register_double(0x0900_0004, move |e, a| {
            allocations.borrow_mut().push((4, a[1], 0));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let frees = Rc::clone(&log);
        e.register_double(0x0900_0008, move |e, a| {
            frees.borrow_mut().push((8, a[1], a[2]));
            e.mem.free(a[1]);
            Ret::default()
        });
        let array_allocations = Rc::clone(&log);
        e.register_double(0x0900_000c, move |e, a| {
            let bytes = e.mem.u32(a[1]);
            array_allocations.borrow_mut().push((0x0c, bytes, 0));
            Ret {
                eax: e.mem.alloc(bytes),
                ..Ret::default()
            }
        });
        let storage_frees = Rc::clone(&log);
        e.register_double(0x0900_0010, move |e, a| {
            storage_frees.borrow_mut().push((0x10, a[1], a[2]));
            e.mem.free(a[1]);
            Ret::default()
        });
        e.register(ARRAY_RESERVE, array_reserve_double);
        e.register(ARRAY_GROW, array_grow_double);
        log
    }
    fn install_hk_map(e: &mut Engine) -> MapStore {
        let store: MapStore = Rc::new(RefCell::new(std::collections::HashMap::new()));
        let entries = Rc::clone(&store);
        e.register_double(HK_MAP_INSERT, move |e, a| {
            let (map, key, value) = (a[0], a[2], a[3]);
            if entries.borrow_mut().insert((map, key), value).is_none() {
                let count = e.mem.u32(map + 4);
                e.mem.set_u32(map + 4, count + 1);
                if e.mem.u32(map + 8) == 0xffff_ffff {
                    let data = e.mem.alloc(8 * 32);
                    for slot in 0..32 {
                        e.mem.set_u32(data + 8 * slot, 0xffff_ffff);
                    }
                    e.mem.set_u32(map, data);
                    e.mem.set_u32(map + 8, 31);
                }
                let (data, mask) = (e.mem.u32(map), e.mem.u32(map + 8));
                let mut slot = key & mask;
                while e.mem.u32(data + 8 * slot) != 0xffff_ffff {
                    slot = (slot + 1) & mask;
                }
                e.mem.set_u32(data + 8 * slot, key);
                e.mem.set_u32(data + 8 * slot + 4, value);
            } else if let Some(slot) = map_slot_of(e, map, key) {
                e.mem.set_u32(slot + 4, value);
            }
            Ret::default()
        });
        let entries = Rc::clone(&store);
        e.register_double(HK_MAP_GET_WITH_DEFAULT, move |_, a| Ret {
            eax: entries.borrow().get(&(a[0], a[1])).copied().unwrap_or(a[2]),
            ..Ret::default()
        });
        let entries = Rc::clone(&store);
        e.register_double(HK_MAP_REMOVE, move |e, a| {
            let found = entries.borrow_mut().remove(&(a[0], a[1])).is_some();
            if found {
                let count = e.mem.u32(a[0] + 4);
                e.mem.set_u32(a[0] + 4, count - 1);
                if let Some(slot) = map_slot_of(e, a[0], a[1]) {
                    e.mem.set_u32(slot, 0xffff_ffff);
                }
            }
            Ret {
                eax: u32::from(!found),
                ..Ret::default()
            }
        });
        let entries = Rc::clone(&store);
        e.register_double(HK_MAP_CLEAR_AND_DEALLOCATE, move |e, a| {
            entries.borrow_mut().retain(|(map, _), _| *map != a[0]);
            e.mem.set_u32(a[0], 0);
            e.mem.set_u32(a[0] + 4, 0);
            e.mem.set_u32(a[0] + 8, 0xffff_ffff);
            Ret::default()
        });
        e.register_double(HK_MAP_FIND_KEY, move |e, a| {
            let mask = e.mem.u32(a[0] + 8);
            let slot = map_slot_of(e, a[0], a[1]);
            Ret {
                eax: slot.map_or(mask.wrapping_add(1), |slot| (slot - e.mem.u32(a[0])) / 8),
                ..Ret::default()
            }
        });
        e.register(HK_MAP_RESERVE, |_, _| Ret::default());
        e.register(HK_MAP_NO_EFFECT, |_, _| Ret::default());
        store
    }
    fn pooled_mesh(
        e: &mut Engine,
        positions: &[[f32; 4]],
        corners: &[[usize; 3]],
    ) -> (u32, Vec<u32>, Vec<u32>) {
        let mesh = new_mesh(e);
        let source = e.mem.alloc(0x50);
        let vertices: Vec<u32> = positions
            .iter()
            .map(|position| {
                let vertex = e.call(0x00e2_4140, &args![mesh + 0x08, source]).u32();
                put_vec(e, vertex + 0x10, *position);
                vertex
            })
            .collect();
        let triangles: Vec<u32> = corners
            .iter()
            .map(|corner| {
                let triangle = e.call(0x00e2_41a0, &args![mesh + 0x20, source]).u32();
                for (slot, index) in corner.iter().enumerate() {
                    e.mem
                        .set_u32(triangle + 8 + 4 * slot as u32, vertices[*index]);
                }
                triangle
            })
            .collect();
        (mesh, vertices, triangles)
    }
    type HeapLog = crate::Observations<(u32, u32, u32)>;
    type MapStore = Rc<RefCell<std::collections::HashMap<(u32, u32), u32>>>;
    fn array_grow_double(e: &mut Engine, a: &[u32]) -> Ret {
        let (array, element) = (a[1], a[2]);
        let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
        let wanted = if capacity < 2 { 4 } else { capacity * 2 };
        array_reserve_double(e, &[a[0], array, wanted, element])
    }
    fn array_reserve_double(e: &mut Engine, a: &[u32]) -> Ret {
        let (array, wanted, element) = (a[1], a[2], a[3]);
        let size = e.mem.u32(array + 4);
        let old = e.mem.u32(array);
        let capacity = e.mem.u32(array + 8);
        let storage = e.mem.alloc(wanted * element);
        for byte in 0..size * element {
            let value = e.mem.u8(old + byte);
            e.mem.set_u8(storage + byte, value);
        }
        if (capacity as i32) >= 0 {
            e.mem.free(old);
        }
        e.mem.set_u32(array, storage);
        e.mem.set_u32(array + 8, wanted);
        Ret::default()
    }
    fn map_slot_of(e: &Engine, map: u32, key: u32) -> Option<u32> {
        let (data, mask) = (e.mem.u32(map), e.mem.u32(map + 8));
        if mask == 0xffff_ffff {
            return None;
        }
        (0..=mask)
            .map(|slot| data + 8 * slot)
            .find(|slot| e.mem.u32(*slot) == key)
    }
    fn new_mesh(e: &mut Engine) -> u32 {
        e.mem.alloc(0x260)
    }
    fn put_vec(e: &mut Engine, address: u32, value: [f32; 4]) {
        for (lane, word) in value.iter().enumerate() {
            e.mem.set_f32(address + 4 * lane as u32, *word);
        }
    }
    fn add_triangle(e: &mut Engine, mesh: u32, a: u32, b: u32, c: u32) -> u32 {
        let triangle = e.mem.alloc(0x50);
        e.mem.set_u32(triangle + 8, a);
        e.mem.set_u32(triangle + 0xc, b);
        e.mem.set_u32(triangle + 0x10, c);
        link_front_for_test(e, mesh + 0x20, triangle);
        triangle
    }
    fn add_vertex(e: &mut Engine, mesh: u32, position: [f32; 4]) -> u32 {
        let vertex = e.mem.alloc(0x50);
        put_vec(e, vertex + 0x10, position);
        link_front_for_test(e, mesh + 0x08, vertex);
        vertex
    }
    fn link_front_for_test(e: &mut Engine, pool: u32, element: u32) {
        let head = e.mem.u32(pool + 0x0c);
        e.mem.set_u32(element, head);
        if head != 0 {
            e.mem.set_u32(head + 4, element);
        }
        let count = e.mem.u32(pool + 0x10);
        e.mem.set_u32(pool + 0x10, count + 1);
        e.mem.set_u32(pool + 0x0c, element);
    }
    const CRT_SQRT: u32 = 0x00ec_6040;
    const GET_DETERMINANT: u32 = 0x00cd_51c0;
    const IS_NORMALIZED_3: u32 = 0x00c7_f520;
    const MATH_ACOS: u32 = 0x00c7_4a70;
    fn install_determinant(e: &mut Engine, value: f32) {
        e.register_double(GET_DETERMINANT, move |e, a| {
            put_vec(e, a[1], [value, 0.0, 0.0, 0.0]);
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
    }
    fn install_vector_math(e: &mut Engine) {
        e.register(IS_NORMALIZED_3, |e, a| {
            let unit = (0..3).any(|lane| (e.mem.f32(a[0] + 4 * lane).abs() - 1.0).abs() < 1e-3);
            e.mem.set_u8(a[1], u8::from(unit));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
        e.register(CRT_SQRT, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).sqrt(),
            ..Ret::default()
        });
        e.register(MATH_ACOS, |_, a| Ret {
            st0: f64::from(f32::from_bits(a[0])).acos(),
            ..Ret::default()
        });
        e.mem.set_f32(0x0101_7718, 3.0);
        e.mem.set_f32(0x0101_6248, 0.5);
        e.mem.set_f32(0x0101_41cc, 0.001);
    }
    fn install_hull_functions(
        e: &mut Engine,
        dimensions: u32,
    ) -> crate::Observations<(u32, u32, u8, u8, [f32; 4])> {
        let vtable = e.mem.alloc(0x10);
        e.mem.set_u32(vtable, 0x0900_0020);
        e.register(0x0900_0020, |_, _| Ret::default());
        e.register(0x00d7_4d40, |_, _| Ret::default());
        e.register_double(0x00d7_6ca0, move |e, a| {
            e.mem.set_u32(a[0], vtable);
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        let builds: crate::Observations<(u32, u32, u8, u8, [f32; 4])> =
            Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&builds);
        e.register_double(0x00d7_71c0, move |e, a| {
            log.borrow_mut().push((
                a[1],
                a[2],
                e.mem.u8(a[3] + 9),
                e.mem.u8(a[3] + 0xa),
                vec_at(e, a[1]),
            ));
            Ret::default()
        });
        e.register_double(0x00d7_4e10, move |_, _| Ret {
            eax: dimensions,
            ..Ret::default()
        });
        builds
    }
    fn new_empty_array(e: &mut Engine) -> u32 {
        let array = e.mem.alloc(0x10);
        e.mem.set_u32(array + 8, 0x8000_0000);
        array
    }
    fn vec_at(e: &Engine, address: u32) -> [f32; 4] {
        std::array::from_fn(|lane| e.mem.f32(address + 4 * lane as u32))
    }
    const NODE_MANAGER_DESTRUCTOR: u32 = 0x00d9_c010;
    const QUERY_AABB: u32 = 0x00d1_d570;
    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;
    const STRING_BUFFER_APPEND_INT: u32 = 0x00cc_0280;
    const TREE_CLEAR: u32 = 0x00d9_be30;
    const TREE_CONSTRUCTOR: u32 = 0x00d9_c110;
    const TREE_INSERT: u32 = 0x00d9_d110;
    fn geometry_of(e: &mut Engine, positions: &[[f32; 4]], records: &[[u32; 4]]) -> u32 {
        let geometry = e.mem.alloc(0x18);
        let vertices = e.mem.alloc(16 * positions.len() as u32);
        for (slot, position) in positions.iter().enumerate() {
            put_vec(e, vertices + 16 * slot as u32, *position);
        }
        let triangles = e.mem.alloc(16 * records.len() as u32);
        for (slot, record) in records.iter().enumerate() {
            for (word, value) in record.iter().enumerate() {
                e.mem
                    .set_u32(triangles + 16 * slot as u32 + 4 * word as u32, *value);
            }
        }
        e.mem.set_u32(geometry, vertices);
        e.mem.set_u32(geometry + 4, positions.len() as u32);
        e.mem.set_u32(geometry + 8, positions.len() as u32);
        e.mem.set_u32(geometry + 0xc, triangles);
        e.mem.set_u32(geometry + 0x10, records.len() as u32);
        e.mem.set_u32(geometry + 0x14, records.len() as u32);
        geometry
    }
    fn install_reporter(e: &mut Engine, answer: u32) -> Rc<RefCell<Vec<Vec<u32>>>> {
        let reports: Rc<RefCell<Vec<Vec<u32>>>> = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, 0x0900_0030);
        let reporter = e.mem.alloc(0x10);
        e.mem.set_u32(reporter, vtable);
        e.mem.set_u32(0x0126_8360, reporter);
        let log = Rc::clone(&reports);
        e.register_double(0x0900_0030, move |_, a| {
            log.borrow_mut().push(a.to_vec());
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
        e.register(0x00cb_1600, |_, _| Ret::default());
        e.register(0x00cc_01c0, |_, _| Ret::default());
        e.register(0x00cc_00e0, |_, _| Ret::default());
        reports
    }
    fn install_welding_tree(e: &mut Engine) {
        let inserted: Rc<RefCell<Vec<u32>>> = Rc::new(RefCell::new(Vec::new()));
        e.register(TREE_CONSTRUCTOR, |_, _| Ret::default());
        e.register(TREE_CLEAR, |_, _| Ret::default());
        e.register(NODE_MANAGER_DESTRUCTOR, |_, _| Ret::default());
        e.register(SET_TRANSFORMED_POS, |e, a| {
            for word in 0..4 {
                let value = e.mem.u32(a[2] + 4 * word);
                e.mem.set_u32(a[0] + 4 * word, value);
            }
            Ret::default()
        });
        let list = Rc::clone(&inserted);
        e.register_double(TREE_INSERT, move |_, a| {
            list.borrow_mut().push(a[2]);
            Ret::default()
        });
        let list = Rc::clone(&inserted);
        e.register_double(QUERY_AABB, move |e, a| {
            let collector = a[2];
            let point = vec_at(e, collector + 0x10);
            let limit = e.mem.f32(collector + 0x20);
            for vertex in list.borrow().iter() {
                let at = vec_at(e, vertex + 0x10);
                let squared: f32 = (0..3).map(|lane| (at[lane] - point[lane]).powi(2)).sum();
                if squared <= limit {
                    e.mem.set_u32(collector + 0x24, *vertex);
                    break;
                }
            }
            Ret::default()
        });
    }
    fn square_triangulation(e: &mut Engine) -> (u32, [u32; 4], u32, u32) {
        let triangulator = new_mesh(e);
        let vertices: Vec<u32> = [(0, 0), (100, 0), (100, 100), (0, 100)]
            .iter()
            .map(|(x, y)| {
                let vertex = e.mem.alloc(0x50);
                e.mem.set_i32(vertex + 8, *x);
                e.mem.set_i32(vertex + 0xc, *y);
                vertex
            })
            .collect();
        let (t0, t1) = (e.mem.alloc(0x50), e.mem.alloc(0x50));
        for (triangle, corners) in [(t0, [0usize, 1, 2]), (t1, [0, 2, 3])] {
            for (slot, index) in corners.into_iter().enumerate() {
                e.mem
                    .set_u32(triangle + 8 + 4 * slot as u32, vertices[index]);
            }
        }
        e.mem.set_u32(t0, t1);
        e.mem.set_u32(t0 + 0x1c, t1);
        e.mem.set_u32(t1 + 0x14, t0 + 2);
        e.mem.set_u32(triangulator + 0x34, t0);
        e.mem.set_u32(triangulator + 0x38, 2);
        (
            triangulator,
            [vertices[0], vertices[1], vertices[2], vertices[3]],
            t0,
            t1,
        )
    }

    #[test]
    fn mesh_segregate_vertices_based_on_part_id() {
        Diff::new(entry!(0x00e1_8b70, agent_ops::hkgpmesh::mesh_segregate_vertices_based_on_part_id(Ptr) -> u32)).goes_by_address(&[0x00e1_1960,0x00c8_5750,0x00cb_1fe0,0x00cb_1930,0x00c9_08c0,0x00cb_1a90]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        install_heap(e);
        install_hk_map(e);
        let (mesh, _vertices, triangles) = pooled_mesh(
            e,
            &[
                [0.0, 0.0, 0.0, 1.0],
                [1.0, 0.0, 0.0, 1.0],
                [0.0, 1.0, 0.0, 1.0],
                [0.0, 2.0, 0.0, 1.0],
            ],
            &[[0, 1, 2], [0, 2, 3]],
        );
        e.mem.set_u32(triangles[0] + 0x30, 0);
        e.mem.set_u32(triangles[1] + 0x30, 1);
args![mesh].to_vec()
}).run().assert_same();
    }

    #[test]
    fn mesh_append() {
        Diff::new(entry!(
            0x00e1_92c0,
            agent_ops::hkgpmesh::mesh_append(Ptr, Ptr)
        ))
        .goes_by_address(&[
            0x00c8_5750,
            0x00cb_1fe0,
            0x00e2_3530,
            0x00cb_1930,
            0x00cb_1fb0,
            0x00e1_14c0,
            0x00cb_1a90,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            install_heap(e);
            let _store = install_hk_map(e);
            let other = new_mesh(e);
            let a = add_vertex(e, other, [1.0, 0.0, 0.0, 1.0]);
            let b = add_vertex(e, other, [2.0, 0.0, 0.0, 1.0]);
            let c = add_vertex(e, other, [3.0, 0.0, 0.0, 1.0]);
            let first = add_triangle(e, other, a, b, c);
            let second = add_triangle(e, other, c, b, a);
            e.mem.set_u32(first + 0x14, second);
            e.mem.set_u32(second + 0x14, first);
            put_vec(e, first + 0x20, [0.0, 0.0, 1.0, 5.0]);
            e.mem.set_u32(first + 0x30, 7);
            let this = new_mesh(e);
            args![this, other].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn adds_a_degenerate_triangle_for_each_sharp_edge() {
        Diff::new(entry!(
            0x00e1_95c0,
            agent_ops::hkgpmesh::adds_a_degenerate_triangle_for_each_sharp_edge(Ptr, f32, f32, Ptr)
        ))
        .goes_by_address(&[
            0x00c8_5750,
            0x00c9_08c0,
            0x00e1_3870,
            0x00c7_4a70,
            0x00e2_3530,
            0x00e1_1910,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            install_heap(e);
            install_vector_math(e);
            install_determinant(e, 1.0);
            let other = new_mesh(e);
            let a = add_vertex(e, other, [0.0, 0.0, 0.0, 1.0]);
            let b = add_vertex(e, other, [1.0, 0.0, 0.0, 1.0]);
            let c = add_vertex(e, other, [0.0, 1.0, 0.0, 1.0]);
            let d = add_vertex(e, other, [0.0, 0.0, 1.0, 1.0]);
            for vertex in [a, b] {
                put_vec(e, vertex + 0x20, [0.0, 0.0, 1.0, 0.0]);
            }
            let first = add_triangle(e, other, a, b, c);
            let second = add_triangle(e, other, b, a, d);
            e.mem.set_u32(first + 0x14, second);
            e.mem.set_u32(second + 0x14, first);
            put_vec(e, first + 0x20, [0.0, 0.0, 1.0, 0.0]);
            put_vec(e, second + 0x20, [0.0, 1.0, 0.0, 0.0]);
            let this = new_mesh(e);
            args![this, 0.5f32, 0.5f32, other].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn mesh_explode_parts() {
        Diff::new(
            entry!(0x00e1_b820, agent_ops::hkgpmesh::mesh_explode_parts(Ptr, Ptr, u8, u8) -> i32),
        )
        .goes_by_address(&[
            0x00e1_1960,
            0x00c8_5750,
            0x00cb_1fe0,
            0x00c9_08c0,
            0x00e1_b750,
            0x00e2_3530,
            0x00cb_1930,
            0x00cb_1fb0,
            0x00cb_1a90,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            install_heap(e);
            install_hk_map(e);
            let _builds = install_hull_functions(e, 3);
            e.register(0x00d9_c110, |_, _| Ret::default());
            e.register(CRT_SQRT, |_, a| Ret {
                st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).sqrt(),
                ..Ret::default()
            });
            e.mem.set_f32(0x0106_ea1c, 2.0);
            e.mem.set_f32(0x0101_41cc, 0.001);
            let source = new_mesh(e);
            e.mem.set_u32(source + 0x38, 0x4321);
            let vertices: Vec<u32> = (0..7)
                .map(|index| add_vertex(e, source, [index as f32, 0.0, 0.0, 1.0]))
                .collect();

            let first = add_triangle(e, source, vertices[0], vertices[1], vertices[2]);
            let second = add_triangle(e, source, vertices[0], vertices[2], vertices[3]);
            let third = add_triangle(e, source, vertices[4], vertices[5], vertices[6]);
            let unused = add_triangle(e, source, vertices[0], vertices[1], vertices[2]);
            for (triangle, part) in [
                (first, 0u32),
                (second, 0),
                (third, 1),
                (unused, 0xffff_ffff),
            ] {
                e.mem.set_u32(triangle + 0x30, part);
            }
            e.mem.set_u32(first + 0x1c, second);
            e.mem.set_u32(second + 0x14, first + 2);
            let array = new_empty_array(e);
            args![source, array, 0u8, 0u8].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn mesh_cut() {
        Diff::new(entry!(0x00e1_bd30, agent_ops::hkgpmesh::mesh_cut(Ptr, Ptr, Ptr, u8) -> Ptr))
            .goes_by_address(&[0x00e1_1990])
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                install_heap(e);
                install_hk_map(e);
                let (mesh, _, triangles) = pooled_mesh(
                    e,
                    &[
                        [0.0, 0.0, 0.0, 1.0],
                        [2.0, 0.0, 1.0, 1.0],
                        [0.0, 2.0, 1.0, 1.0],
                    ],
                    &[[0, 1, 2]],
                );
                let plane = e.mem.alloc(0x10);
                let out = e.mem.alloc(4);

                put_vec(e, plane, [0.0, 0.0, 1.0, 5.0]);
                e.mem.set_u32(triangles[0] + 0x30, 9);
                args![mesh, out, plane, 0u8].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn mesh_clone() {
        Diff::new(entry!(0x00e1_c5e0, agent_ops::hkgpmesh::mesh_clone(Ptr) -> Ptr))
            .goes_by_address(&[
                0x00c8_5750,
                0x00e1_b750,
                0x00cb_1fe0,
                0x00e2_3530,
                0x00cb_1930,
                0x00cb_1fb0,
                0x00cb_1a90,
            ])
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let _log = install_heap(e);
                let _store = install_hk_map(e);
                e.register(0x00d9_c110, |_, _| Ret::default());
                e.register(CRT_SQRT, |_, a| Ret {
                    st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).sqrt(),
                    ..Ret::default()
                });
                let source = new_mesh(e);
                e.mem.set_u32(source + 0x38, 0x1234);
                let a = add_vertex(e, source, [1.0, 0.0, 0.0, 1.0]);
                let b = add_vertex(e, source, [2.0, 0.0, 0.0, 1.0]);
                let c = add_vertex(e, source, [3.0, 0.0, 0.0, 1.0]);
                let first = add_triangle(e, source, a, b, c);
                let second = add_triangle(e, source, c, b, a);
                e.mem.set_u32(first + 0x14, second);
                e.mem.set_u32(second + 0x14, first);
                put_vec(e, first + 0x20, [0.0, 0.0, 1.0, 5.0]);
                args![source].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn mesh_append_from_geometry() {
        Diff::new(entry!(
            0x00e1_ce10,
            agent_ops::hkgpmesh::mesh_append_from_geometry(Ptr, Ptr, Ptr, u32)
        ))
        .goes_by_address(&[
            0x00c8_5750,
            0x00c9_08c0,
            0x00c7_f640,
            0x00e2_3530,
            0x00e1_1710,
            0x00c9_0940,
            0x00e1_18e0,
            0x00e1_4a90,
            0x00e1_14c0,
        ])
        .allow_nan_payloads()
        .max_calls(10000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            install_heap(e);
            install_vector_math(e);
            install_welding_tree(e);
            let _reports = install_reporter(e, 0);
            e.register(STRING_BUFFER_APPEND_INT, |_, a| Ret {
                eax: a[0],
                ..Ret::default()
            });
            let mesh = new_mesh(e);
            e.mem.set_f32(mesh + 0x10c, 0.001);

            let geometry = geometry_of(
                e,
                &[
                    [0.0, 0.0, 0.0, 1.0],
                    [1.0, 0.0, 0.0, 1.0],
                    [0.0, 1.0, 0.0, 1.0],
                    [1.0, 1.0, 0.0, 1.0],
                    [1.0, 0.0, 0.0, 1.0],
                ],
                &[[0, 1, 2, 7], [4, 3, 2, 8], [0, 0, 2, 9]],
            );
            let transform = e.mem.alloc(0x40);
            args![mesh, geometry, transform, 3u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn adds_a_copy_of_a_vertex_to_the_pool() {
        Diff::new(entry!(0x00e2_4140, agent_ops::hkgpmesh::adds_a_copy_of_a_vertex_to_the_pool(Ptr, Ptr) -> u32)).goes_by_address(&[0x00e2_3530,0x00e2_2ec0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let _log = install_heap(e);
        let pool = e.mem.alloc(0x14);
        let source = e.mem.alloc(0x50);
        for word in 0..20 {
            e.mem.set_u32(source + 4 * word, 0x500 + word);
        }
args![pool, source].to_vec()
}).run().assert_same();
    }

    #[test]
    fn adds_a_copy_of_a_triangle_to_the_pool() {
        Diff::new(entry!(0x00e2_41a0, agent_ops::hkgpmesh::adds_a_copy_of_a_triangle_to_the_pool(Ptr, Ptr) -> u32)).goes_by_address(&[0x00e2_3530,0x00e2_2f20]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        install_heap(e);
        let pool = e.mem.alloc(0x14);
        let source = e.mem.alloc(0x50);
        for word in 0..20 {
            e.mem.set_u32(source + 4 * word, 0x600 + word);
        }
args![pool, source].to_vec()
}).run().assert_same();
    }

    #[test]
    fn adds_a_copy_of_a_0x14_byte_element_to_the_pool() {
        Diff::new(entry!(
            0x00e2_47c0,
            agent_ops::hkgpmesh::adds_a_copy_of_a_0x14_byte_element_to_the_pool(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00e2_3670])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _log = install_heap(e);
            let pool = e.mem.alloc(0x14);
            let source = e.mem.alloc(0x20);
            for word in 0..5 {
                e.mem.set_u32(source + 4 * word, 0x700 + word);
            }
            args![pool, source].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn adds_a_copy_of_a_0x24_byte_element_to_the_pool() {
        Diff::new(entry!(0x00e2_4850, agent_ops::hkgpmesh::adds_a_copy_of_a_0x24_byte_element_to_the_pool(Ptr, Ptr) -> u32)).goes_by_address(&[0x00e2_3710,0x00e2_3080]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let _log = install_heap(e);
        let pool = e.mem.alloc(0x14);
        let source = e.mem.alloc(0x28);
        for word in 0..9 {
            e.mem.set_u32(source + 4 * word, 0x800 + word);
        }
        e.mem.set_u16(source + 0x20, 0x5a5a);
        e.mem.set_u16(source + 0x22, 0x3c3c);
args![pool, source].to_vec()
}).run().assert_same();
    }

    #[test]
    fn adds_words_to_the_list_kept_for_an_edge() {
        Diff::new(entry!(
            0x00e2_5cd0,
            agent_ops::hkgpmesh::adds_words_to_the_list_kept_for_an_edge(Ptr, Ptr, Ptr)
        ))
        .goes_by_address(&[0x00e2_5ba0, 0x00c8_5750, 0x00c9_0940, 0x00e2_35d0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            install_heap(e);
            let (triangulator, _, t0, _) = square_triangulation(e);
            let edge = e.mem.alloc(8);
            e.mem.set_u32(edge, t0);
            let list = |e: &mut Engine, words: &[u32]| {
                let array = e.mem.alloc(0xc);
                let data = e.mem.alloc(4 * words.len() as u32);
                for (slot, word) in words.iter().enumerate() {
                    e.mem.set_u32(data + 4 * slot as u32, *word);
                }
                e.mem.set_u32(array, data);
                e.mem.set_u32(array + 4, words.len() as u32);
                array
            };
            let _words_of = |e: &Engine, element: u32| -> Vec<u32> {
                (0..e.mem.u32(element + 4))
                    .map(|slot| e.mem.u32(e.mem.u32(element) + 4 * slot))
                    .collect()
            };

            let first = list(e, &[0x11, 0x22]);
            args![triangulator, edge, first].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkresourcehandle {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::agent_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ACCESSOR_CONSTRUCT: u32 = 0x00d8_7180;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const CLASS_MEMBER_BY_NAME: u32 = 0x00d4_6fe0;
    const LOGGER_GLOBAL: u32 = 0x0126_8360;
    const MEMBER_CLASS: u32 = 0x00d8_6920;
    const MEMORY_COPY: u32 = 0x00cb_1260;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const REF_VARIANT_GET_CLASS: u32 = 0x00d4_77a0;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const STREAM_APPEND: u32 = 0x00cc_01c0;
    const STREAM_APPEND_STRING_PTR: u32 = 0x00cc_05a0;
    const STREAM_CONSTRUCTOR: u32 = 0x00cb_1600;
    const STREAM_DESTRUCTOR: u32 = 0x00cc_00e0;
    const STRING_FIND_CHAR: u32 = 0x00cb_1140;
    const STRING_PTR_ASSIGN: u32 = 0x00cb_0c10;
    const STRING_PTR_CONSTRUCT: u32 = 0x00cb_0a60;
    const STRING_PTR_CONSTRUCT_COPY: u32 = 0x00cb_0b80;
    const STRING_PTR_CONSTRUCT_FROM_TEXT: u32 = 0x00cb_0a70;
    const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;
    const ALLOCATE_SLOT: u32 = 0x0900_0001;
    const FREE_ARRAY_SLOT: u32 = 0x0900_0003;
    const FREE_BLOCK_SLOT: u32 = 0x0900_0002;
    const LOGGER_SLOT: u32 = 0x0900_0005;
    type Log = Rc<RefCell<Vec<String>>>;
    const TEMP_FREE_ARRAY_SLOT: u32 = 0x0900_0004;
    struct World<'a> {
        e: &'a mut Engine,
        log: Log,
    }
    fn pointers(e: &mut Engine, items: &[u32], capacity: u32) -> u32 {
        let data = e.mem.alloc(4 * capacity.max(1));
        for (i, item) in items.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *item);
        }
        let record = e.mem.alloc(0xc);
        e.mem.set_u32(record, data);
        e.mem.set_u32(record + 4, items.len() as u32);
        e.mem.set_u32(record + 8, capacity);
        record
    }
    fn text(e: &mut Engine, bytes: &[u8]) -> u32 {
        let block = e.mem.alloc(bytes.len() as u32 + 1);
        e.mem.set_cstr(block, bytes);
        block
    }
    const ACCESSOR_AS_POINTER: u32 = 0x00d8_7210;
    const ACCESSOR_CLASS_MEMBER: u32 = 0x00d8_7370;
    const CLASS_CHAIN_CONTAINS: u32 = 0x00d4_6d80;
    const CLASS_NAME: u32 = 0x00d4_6d40;
    fn install_class_doubles(e: &mut Engine) {
        e.register(ACCESSOR_CLASS_MEMBER, |e, a| Ret {
            eax: e.mem.u32(a[0] + 4),
            ..Ret::default()
        });
        e.register(MEMBER_CLASS, |e, a| Ret {
            eax: e.mem.u32(a[0] + 4),
            ..Ret::default()
        });
        e.register(CLASS_NAME, |e, a| Ret {
            eax: e.mem.u32(a[0]),
            ..Ret::default()
        });
        e.register(CLASS_CHAIN_CONTAINS, |e, a| {
            let found = a[2] == a[0] || e.mem.u32(a[2] + 4) == a[0];
            e.mem.set_u8(a[1], u8::from(found));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
        e.register(ACCESSOR_AS_POINTER, |e, a| Ret {
            eax: e.mem.u32(a[0]) + 4 * a[1],
            ..Ret::default()
        });
    }
    fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x80);
        for (slot, target) in slots {
            e.mem.set_u32(vtable + slot, *target);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }
    fn resolver(w: &mut World) -> u32 {
        w.e.register(FIND_OBJECT_SLOT, |e, a| {
            if a[1] == 0 {
                return Ret::default();
            }
            e.mem.set_u32(a[2], e.mem.u32(a[1] + 4));
            Ret {
                eax: e.mem.u32(a[1]),
                ..Ret::default()
            }
        });
        object(w.e, &[(0, FIND_OBJECT_SLOT)])
    }
    fn resolving_handle(w: &mut World, own: u32, links: [[u32; 4]; 2]) -> u32 {
        w.e.register_double(GET_OBJECT_SLOT, move |_, _| Ret {
            eax: own,
            ..Ret::default()
        });
        w.e.register_double(REMOVE_LINK_SLOT, {
            let seen = Rc::clone(&w.log);
            move |e, a| {
                let name = String::from_utf8_lossy(&e.mem.cstr(a[1])).into_owned();
                seen.borrow_mut().push(format!("unlink:{name}"));
                Ret::default()
            }
        });
        w.e.register_double(GET_LINKS_SLOT, move |e, a| {
            let data = e.mem.alloc(0x20);
            for (i, record) in links.iter().enumerate() {
                for (word, value) in record.iter().enumerate() {
                    e.mem
                        .set_u32(data + 0x10 * i as u32 + 4 * word as u32, *value);
                }
            }
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 4, 2);
            e.mem.set_u32(a[1] + 8, 2);
            Ret::default()
        });
        object(
            w.e,
            &[
                (0x18, GET_OBJECT_SLOT),
                (0x28, REMOVE_LINK_SLOT),
                (0x2c, GET_LINKS_SLOT),
            ],
        )
    }
    const FIND_OBJECT_SLOT: u32 = 0x0900_0043;
    const GET_LINKS_SLOT: u32 = 0x0900_0042;
    const GET_OBJECT_SLOT: u32 = 0x0900_0040;
    const REMOVE_LINK_SLOT: u32 = 0x0900_0041;
    const STRING_COMPARE: u32 = 0x00cb_0fa0;
    const GET_CLASS_SLOT: u32 = 0x0900_0049;
    const GET_NAME_SLOT: u32 = 0x0900_0048;
    #[test]
    fn hk_memory_resource_handle_get_external_links() {
        Diff::new(entry!(
            0x00e2_e0b0,
            agent_ops::hkresourcehandle::hk_memory_resource_handle_get_external_links(Ptr, Ptr)
        ))
        .goes_by_address(&[
            0x00c8_5750,
            0x00d4_77a0,
            0x00cb_1140,
            0x00cb_1260,
            0x00d4_6fe0,
            0x00d8_6920,
            0x00d8_7180,
            0x00cb_1600,
            0x00cc_01c0,
            0x00cc_00e0,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let seen = Rc::clone(&log);
            e.register_double(ALLOCATE_SLOT, move |e, a| {
                seen.borrow_mut().push(format!("allocate:{:x}", a[1]));
                Ret {
                    eax: e.mem.alloc(a[1]),
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            e.register_double(FREE_BLOCK_SLOT, move |_, a| {
                seen.borrow_mut().push(format!("free-block:{:x}", a[2]));
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(FREE_ARRAY_SLOT, move |_, a| {
                seen.borrow_mut().push(format!("free-array:{:x}", a[2]));
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(TEMP_FREE_ARRAY_SLOT, move |_, a| {
                seen.borrow_mut().push(format!("temp-free:{:x}", a[2]));
                Ret::default()
            });
            let heap_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(heap_vtable + 4, ALLOCATE_SLOT);
            e.mem.set_u32(heap_vtable + 8, FREE_BLOCK_SLOT);
            e.mem.set_u32(heap_vtable + 0x10, FREE_ARRAY_SLOT);
            let heap = e.mem.alloc(0x10);
            e.mem.set_u32(heap, heap_vtable);
            let temp_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(temp_vtable + 0x10, TEMP_FREE_ARRAY_SLOT);
            let temp = e.mem.alloc(0x10);
            e.mem.set_u32(temp, temp_vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, heap);
            e.mem.set_u32(router + 0xc, temp);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(ADD_REFERENCE, move |_, a| {
                seen.borrow_mut().push(format!("add:{:x}", a[0]));
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(REMOVE_REFERENCE, move |_, a| {
                seen.borrow_mut().push(format!("remove:{:x}", a[0]));
                Ret::default()
            });

            let seen = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                seen.borrow_mut().push(format!("more:{:x}", a[2]));
                let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
                let size = e.mem.u32(a[1] + 4);
                let block = e.mem.alloc(capacity * a[2]);
                let old = e.mem.u32(a[1]);
                if old != 0 {
                    let bytes = e.mem.bytes(old, size * a[2]);
                    e.mem.write(block, &bytes);
                }
                e.mem.set_u32(a[1], block);
                e.mem.set_u32(a[1] + 8, capacity);
                Ret::default()
            });

            let seen = Rc::clone(&log);
            e.register_double(STRING_PTR_CONSTRUCT, move |e, a| {
                seen.borrow_mut().push(format!("string-new:{:x}", a[0]));
                e.mem.set_u32(a[0], 0);
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(STRING_PTR_ASSIGN, move |e, a| {
                seen.borrow_mut()
                    .push(format!("string-assign:{:x}:{:x}", a[0], a[1]));
                e.mem.set_u32(a[0], a[1]);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            e.register_double(STRING_PTR_DESTRUCT, move |_, a| {
                seen.borrow_mut().push(format!("string-drop:{:x}", a[0]));
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(STRING_PTR_CONSTRUCT_FROM_TEXT, move |e, a| {
                seen.borrow_mut()
                    .push(format!("string-text:{:x}:{:x}", a[0], a[1]));
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(STRING_PTR_CONSTRUCT_COPY, move |e, a| {
                seen.borrow_mut()
                    .push(format!("string-copy:{:x}:{:x}", a[0], a[1]));
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });

            let seen = Rc::clone(&log);
            e.register_double(STREAM_CONSTRUCTOR, move |_, a| {
                seen.borrow_mut().push("stream".to_string());
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            e.register_double(STREAM_APPEND, move |e, a| {
                let text = if a[1] < 0x2000_0000 {
                    format!("<{:x}>", a[1])
                } else {
                    String::from_utf8_lossy(&e.mem.cstr(a[1])).into_owned()
                };
                seen.borrow_mut().push(format!("text:{text}"));
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            e.register_double(STREAM_APPEND_STRING_PTR, move |e, a| {
                let text = String::from_utf8_lossy(&e.mem.cstr(e.mem.u32(a[1]))).into_owned();
                seen.borrow_mut().push(format!("name:{text}"));
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            e.register_double(STREAM_DESTRUCTOR, move |_, _| {
                seen.borrow_mut().push("stream-end".to_string());
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(LOGGER_SLOT, move |_, a| {
                seen.borrow_mut()
                    .push(format!("report:{:x}:{:x}:{:x}", a[1], a[2], a[5]));
                Ret::default()
            });
            let logger_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(logger_vtable + 0xc, LOGGER_SLOT);
            let logger = e.mem.alloc(0x10);
            e.mem.set_u32(logger, logger_vtable);
            e.mem.set_u32(LOGGER_GLOBAL, logger);
            let w = World { e, log };

            let outer = w.e.mem.alloc(0x10);
            let inner_class = w.e.mem.alloc(0x10);
            let inner_member = w.e.mem.alloc(0x20);
            w.e.mem.set_u8(inner_member + 0xc, 0x19);
            w.e.mem.set_u16(inner_member + 0x12, 0x10);
            w.e.mem.set_u32(inner_member + 4, inner_class);
            let value_member = w.e.mem.alloc(0x20);
            w.e.mem.set_u8(value_member + 0xc, 1);
            w.e.mem.set_u16(value_member + 0x12, 4);
            let plain_member = w.e.mem.alloc(0x20);
            w.e.mem.set_u8(plain_member + 0xc, 1);
            w.e.register_double(REF_VARIANT_GET_CLASS, move |_, _| Ret {
                eax: outer,
                ..Ret::default()
            });
            w.e.register_double(CLASS_MEMBER_BY_NAME, move |e, a| {
                let name = String::from_utf8_lossy(&e.mem.cstr(a[1])).into_owned();
                let eax = match (a[0] == outer, a[0] == inner_class, name.as_str()) {
                    (true, _, "inner") => inner_member,
                    (true, _, "plain") => plain_member,
                    (_, true, "value") => value_member,
                    _ => 0,
                };
                Ret {
                    eax,
                    ..Ret::default()
                }
            });
            w.e.register(MEMBER_CLASS, |e, a| Ret {
                eax: e.mem.u32(a[0] + 4),
                ..Ret::default()
            });

            w.e.register(ACCESSOR_CONSTRUCT, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                e.mem.set_u32(a[0] + 4, a[2]);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            w.e.register(STRING_FIND_CHAR, |e, a| {
                let bytes = e.mem.cstr(a[0]);
                let found = bytes.iter().position(|b| u32::from(*b) == a[1]);
                Ret {
                    eax: found.map_or(0, |i| a[0] + i as u32),
                    ..Ret::default()
                }
            });
            w.e.register(MEMORY_COPY, |e, a| {
                let bytes = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &bytes);
                Ret::default()
            });

            let this = w.e.mem.alloc(0x40);
            w.e.mem.set_u32(this + 8, 0x4000);
            let data = w.e.mem.alloc(0x18);
            let paths = [&b"inner.value"[..], b"plain", b"missing.x"];
            let targets = [&b"t0"[..], b"t1", b"t2"];
            for i in 0..3 {
                let path = text(w.e, paths[i]);
                let target = text(w.e, targets[i]);
                w.e.mem.set_u32(data + 8 * i as u32, path | 1);
                w.e.mem.set_u32(data + 8 * i as u32 + 4, target | 1);
            }
            w.e.mem.set_u32(this + 0x10, data);
            w.e.mem.set_u32(this + 0x14, 3);
            let out = pointers(w.e, &[], 4);
            let out_data = w.e.mem.alloc(0x40);
            w.e.mem.set_u32(out, out_data);
            w.e.mem.set_u32(out + 4, 9);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_resource_handle_try_to_resolve_links() {
        Diff::new(entry!(
            0x00e2_e4c0,
            agent_ops::hkresourcehandle::hk_resource_handle_try_to_resolve_links(Ptr, Ptr)
        ))
        .goes_by_address(&[
            0x00d8_7370,
            0x00d8_6920,
            0x00d4_6d80,
            0x00d8_7210,
            0x00c8_5750,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let seen = Rc::clone(&log);
            e.register_double(ALLOCATE_SLOT, move |e, a| {
                seen.borrow_mut().push(format!("allocate:{:x}", a[1]));
                Ret {
                    eax: e.mem.alloc(a[1]),
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            e.register_double(FREE_BLOCK_SLOT, move |_, a| {
                seen.borrow_mut().push(format!("free-block:{:x}", a[2]));
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(FREE_ARRAY_SLOT, move |_, a| {
                seen.borrow_mut().push(format!("free-array:{:x}", a[2]));
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(TEMP_FREE_ARRAY_SLOT, move |_, a| {
                seen.borrow_mut().push(format!("temp-free:{:x}", a[2]));
                Ret::default()
            });
            let heap_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(heap_vtable + 4, ALLOCATE_SLOT);
            e.mem.set_u32(heap_vtable + 8, FREE_BLOCK_SLOT);
            e.mem.set_u32(heap_vtable + 0x10, FREE_ARRAY_SLOT);
            let heap = e.mem.alloc(0x10);
            e.mem.set_u32(heap, heap_vtable);
            let temp_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(temp_vtable + 0x10, TEMP_FREE_ARRAY_SLOT);
            let temp = e.mem.alloc(0x10);
            e.mem.set_u32(temp, temp_vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, heap);
            e.mem.set_u32(router + 0xc, temp);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(ADD_REFERENCE, move |_, a| {
                seen.borrow_mut().push(format!("add:{:x}", a[0]));
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(REMOVE_REFERENCE, move |_, a| {
                seen.borrow_mut().push(format!("remove:{:x}", a[0]));
                Ret::default()
            });

            let seen = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                seen.borrow_mut().push(format!("more:{:x}", a[2]));
                let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
                let size = e.mem.u32(a[1] + 4);
                let block = e.mem.alloc(capacity * a[2]);
                let old = e.mem.u32(a[1]);
                if old != 0 {
                    let bytes = e.mem.bytes(old, size * a[2]);
                    e.mem.write(block, &bytes);
                }
                e.mem.set_u32(a[1], block);
                e.mem.set_u32(a[1] + 8, capacity);
                Ret::default()
            });

            let seen = Rc::clone(&log);
            e.register_double(STRING_PTR_CONSTRUCT, move |e, a| {
                seen.borrow_mut().push(format!("string-new:{:x}", a[0]));
                e.mem.set_u32(a[0], 0);
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(STRING_PTR_ASSIGN, move |e, a| {
                seen.borrow_mut()
                    .push(format!("string-assign:{:x}:{:x}", a[0], a[1]));
                e.mem.set_u32(a[0], a[1]);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            e.register_double(STRING_PTR_DESTRUCT, move |_, a| {
                seen.borrow_mut().push(format!("string-drop:{:x}", a[0]));
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(STRING_PTR_CONSTRUCT_FROM_TEXT, move |e, a| {
                seen.borrow_mut()
                    .push(format!("string-text:{:x}:{:x}", a[0], a[1]));
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(STRING_PTR_CONSTRUCT_COPY, move |e, a| {
                seen.borrow_mut()
                    .push(format!("string-copy:{:x}:{:x}", a[0], a[1]));
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });

            let seen = Rc::clone(&log);
            e.register_double(STREAM_CONSTRUCTOR, move |_, a| {
                seen.borrow_mut().push("stream".to_string());
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            e.register_double(STREAM_APPEND, move |e, a| {
                let text = if a[1] < 0x2000_0000 {
                    format!("<{:x}>", a[1])
                } else {
                    String::from_utf8_lossy(&e.mem.cstr(a[1])).into_owned()
                };
                seen.borrow_mut().push(format!("text:{text}"));
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            e.register_double(STREAM_APPEND_STRING_PTR, move |e, a| {
                let text = String::from_utf8_lossy(&e.mem.cstr(e.mem.u32(a[1]))).into_owned();
                seen.borrow_mut().push(format!("name:{text}"));
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            e.register_double(STREAM_DESTRUCTOR, move |_, _| {
                seen.borrow_mut().push("stream-end".to_string());
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(LOGGER_SLOT, move |_, a| {
                seen.borrow_mut()
                    .push(format!("report:{:x}:{:x}:{:x}", a[1], a[2], a[5]));
                Ret::default()
            });
            let logger_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(logger_vtable + 0xc, LOGGER_SLOT);
            let logger = e.mem.alloc(0x10);
            e.mem.set_u32(logger, logger_vtable);
            e.mem.set_u32(LOGGER_GLOBAL, logger);
            let mut w = World { e, log };
            install_class_doubles(w.e);
            let base_class = w.e.mem.alloc(8);
            let derived_class = w.e.mem.alloc(8);
            w.e.mem.set_u32(derived_class + 4, base_class);

            let mut members = Vec::new();
            let mut cells = Vec::new();
            for name in [&b"first"[..], b"second"] {
                let member = w.e.mem.alloc(8);
                let name = text(w.e, name);
                w.e.mem.set_u32(member, name);
                w.e.mem.set_u32(member + 4, base_class);
                let cell = w.e.mem.alloc(8);
                members.push(member);
                cells.push(cell);
            }

            let target = |w: &mut World, object: u32, class: u32| {
                let record = w.e.mem.alloc(8);
                w.e.mem.set_u32(record, object);
                w.e.mem.set_u32(record + 4, class);
                record
            };
            let own = w.e.mem.alloc(8);
            let other = w.e.mem.alloc(8);
            let target_a = target(&mut w, other, derived_class);
            let target_b = target(&mut w, own, base_class);
            let handle = resolving_handle(
                &mut w,
                own,
                [
                    [0, target_b, cells[0], members[0]],
                    [0, target_a, cells[1], members[1]],
                ],
            );
            let resolver = resolver(&mut w);
            args![handle, resolver].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_memory_resource_container_find_resource_by_name() {
        Diff::new(entry!(0x00e2_edb0, agent_ops::hkresourcehandle::hk_memory_resource_container_find_resource_by_name(Ptr, u32, u32, u32) -> u32)).goes_by_address(&[0x00c8_5750,0x00cb_0fa0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        e.map(0x0126_8000, 0x1000);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let seen = Rc::clone(&log);
        e.register_double(ALLOCATE_SLOT, move |e, a| {
            seen.borrow_mut().push(format!("allocate:{:x}", a[1]));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_BLOCK_SLOT, move |_, a| {
            seen.borrow_mut().push(format!("free-block:{:x}", a[2]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_ARRAY_SLOT, move |_, a| {
            seen.borrow_mut().push(format!("free-array:{:x}", a[2]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(TEMP_FREE_ARRAY_SLOT, move |_, a| {
            seen.borrow_mut().push(format!("temp-free:{:x}", a[2]));
            Ret::default()
        });
        let heap_vtable = e.mem.alloc(0x20);
        e.mem.set_u32(heap_vtable + 4, ALLOCATE_SLOT);
        e.mem.set_u32(heap_vtable + 8, FREE_BLOCK_SLOT);
        e.mem.set_u32(heap_vtable + 0x10, FREE_ARRAY_SLOT);
        let heap = e.mem.alloc(0x10);
        e.mem.set_u32(heap, heap_vtable);
        let temp_vtable = e.mem.alloc(0x20);
        e.mem.set_u32(temp_vtable + 0x10, TEMP_FREE_ARRAY_SLOT);
        let temp = e.mem.alloc(0x10);
        e.mem.set_u32(temp, temp_vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, heap);
        e.mem.set_u32(router + 0xc, temp);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ADD_REFERENCE, move |_, a| {
            seen.borrow_mut().push(format!("add:{:x}", a[0]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(REMOVE_REFERENCE, move |_, a| {
            seen.borrow_mut().push(format!("remove:{:x}", a[0]));
            Ret::default()
        });

        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            seen.borrow_mut().push(format!("more:{:x}", a[2]));
            let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
            let size = e.mem.u32(a[1] + 4);
            let block = e.mem.alloc(capacity * a[2]);
            let old = e.mem.u32(a[1]);
            if old != 0 {
                let bytes = e.mem.bytes(old, size * a[2]);
                e.mem.write(block, &bytes);
            }
            e.mem.set_u32(a[1], block);
            e.mem.set_u32(a[1] + 8, capacity);
            Ret::default()
        });

        let seen = Rc::clone(&log);
        e.register_double(STRING_PTR_CONSTRUCT, move |e, a| {
            seen.borrow_mut().push(format!("string-new:{:x}", a[0]));
            e.mem.set_u32(a[0], 0);
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(STRING_PTR_ASSIGN, move |e, a| {
            seen.borrow_mut()
                .push(format!("string-assign:{:x}:{:x}", a[0], a[1]));
            e.mem.set_u32(a[0], a[1]);
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(STRING_PTR_DESTRUCT, move |_, a| {
            seen.borrow_mut().push(format!("string-drop:{:x}", a[0]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(STRING_PTR_CONSTRUCT_FROM_TEXT, move |e, a| {
            seen.borrow_mut()
                .push(format!("string-text:{:x}:{:x}", a[0], a[1]));
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(STRING_PTR_CONSTRUCT_COPY, move |e, a| {
            seen.borrow_mut()
                .push(format!("string-copy:{:x}:{:x}", a[0], a[1]));
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });

        let seen = Rc::clone(&log);
        e.register_double(STREAM_CONSTRUCTOR, move |_, a| {
            seen.borrow_mut().push("stream".to_string());
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(STREAM_APPEND, move |e, a| {
            let text = if a[1] < 0x2000_0000 {
                format!("<{:x}>", a[1])
            } else {
                String::from_utf8_lossy(&e.mem.cstr(a[1])).into_owned()
            };
            seen.borrow_mut().push(format!("text:{text}"));
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(STREAM_APPEND_STRING_PTR, move |e, a| {
            let text = String::from_utf8_lossy(&e.mem.cstr(e.mem.u32(a[1]))).into_owned();
            seen.borrow_mut().push(format!("name:{text}"));
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(STREAM_DESTRUCTOR, move |_, _| {
            seen.borrow_mut().push("stream-end".to_string());
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(LOGGER_SLOT, move |_, a| {
            seen.borrow_mut()
                .push(format!("report:{:x}:{:x}:{:x}", a[1], a[2], a[5]));
            Ret::default()
        });
        let logger_vtable = e.mem.alloc(0x20);
        e.mem.set_u32(logger_vtable + 0xc, LOGGER_SLOT);
        let logger = e.mem.alloc(0x10);
        e.mem.set_u32(logger, logger_vtable);
        e.mem.set_u32(LOGGER_GLOBAL, logger);
        let w = World { e, log };
        w.e.register(STRING_COMPARE, |e, a| {
            let (x, y) = (e.mem.cstr(a[0]), e.mem.cstr(a[1]));
            Ret {
                eax: u32::from(x != y),
                ..Ret::default()
            }
        });
        install_class_doubles(w.e);


        w.e.register(GET_NAME_SLOT, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x30),
            ..Ret::default()
        });
        w.e.register(GET_CLASS_SLOT, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x34),
            ..Ret::default()
        });
        let base = w.e.mem.alloc(8);
        let base_name = text(w.e, b"Base");
        w.e.mem.set_u32(base, base_name);
        let derived = w.e.mem.alloc(8);
        let derived_name = text(w.e, b"Derived");
        w.e.mem.set_u32(derived, derived_name);
        w.e.mem.set_u32(derived + 4, base);
        let unrelated = w.e.mem.alloc(8);
        let unrelated_name = text(w.e, b"Other");
        w.e.mem.set_u32(unrelated, unrelated_name);
        let slots = [(0x10, GET_NAME_SLOT), (0x1c, GET_CLASS_SLOT)];
        let mut resources = Vec::new();
        for (name, class) in [(&b"a"[..], unrelated), (b"b", derived)] {
            let resource = object(w.e, &slots);
            let name = text(w.e, name);
            w.e.mem.set_u32(resource + 0x30, name);
            w.e.mem.set_u32(resource + 0x34, class);
            resources.push(resource);
        }
        let record = pointers(w.e, &resources, 2);
        let this = w.e.mem.alloc(0x40);
        w.e.mem.set_u32(this + 0x10, w.e.mem.u32(record));
        w.e.mem.set_u32(this + 0x14, 2);
        let name_b = text(w.e, b"b");
        let _name_a = text(w.e, b"a");
args![this,name_b,derived,0u32].to_vec()
}).run().assert_same();
    }
}

mod hkptyremarksinfo {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::agent_ops;
    use engine_typed::havok::agent_ops::layouts::HkpTyremarksInfo;
    const POINT_CONSTRUCTOR: u32 = 0x00e3_9e50;
    const SET_ROTATED_DIR: u32 = 0x00c7_f700;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Rig {
        info: u32,
        vehicle: u32,
        datas: Vec<u32>,
        wheels: Vec<u32>,
    }

    fn wheel(e: &mut Engine, count: i32, current: i32, capacity: u32) -> (u32, u32) {
        let wheel = e.mem.alloc(0x20);
        let data = e.mem.alloc(0x20 * count.max(1) as u32);
        for point in 0..count.max(0) as u32 {
            for lane in 0..8 {
                e.mem.set_f32(data + 0x20 * point + 4 * lane, point as f32);
            }
        }
        e.mem.set_i32(wheel + 8, current);
        e.mem.set_i32(wheel + 0xc, count);
        e.mem.set_u32(wheel + 0x10, data);
        e.mem.set_u32(wheel + 0x14, count as u32);
        e.mem.set_u32(wheel + 0x18, capacity);
        (wheel, data)
    }

    #[test]
    fn update_tyremarks_info() {
        Diff::new(entry!(
            0x00e3_9fd0,
            agent_ops::hkptyremarksinfo::update_tyremarks_info(Ptr<HkpTyremarksInfo>, f32, Ptr)
        ))
        .goes_by_address(&[0x00c7_f700, 0x00e3_9e50, 0x00e3_9f50])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let energies: &[f32] = &[7.0];

            e.map(0x0100_0000, 0x0030_0000);

            let body = e.mem.alloc(0x200);
            for (lane, value) in [1.0f32, 2.0, 3.0, 4.0].into_iter().enumerate() {
                e.mem.set_f32(body + 0x1b0 + 4 * lane as u32, value);
            }
            let data = e.mem.alloc(0x100);
            e.mem.set_u8(data + 0x20, energies.len() as u8);
            let table = e.mem.alloc(0x28 * energies.len().max(1) as u32);
            for i in 0..energies.len() as u32 {
                e.mem.set_f32(table + 0x28 * i + 8, 0.25);
            }
            e.mem.set_u32(data + 0x8c, table);
            let states = e.mem.alloc(0xe0 * energies.len().max(1) as u32);
            for (i, energy) in energies.iter().enumerate() {
                let state = states + 0xe0 * i as u32;
                e.mem.set_f32(state + 0xc8, *energy);
                for (lane, value) in [1.0f32, 2.0, 3.0, 4.0].into_iter().enumerate() {
                    e.mem.set_f32(state + 4 * lane as u32, value);
                    e.mem.set_f32(state + 0x10 + 4 * lane as u32, 8.0 * value);
                }
            }
            let vehicle = e.mem.alloc(0x60);
            e.mem.set_u32(vehicle + 0x18, body);
            e.mem.set_u32(vehicle + 0x1c, data);
            e.mem.set_u32(vehicle + 0x48, states);
            let info = e.mem.alloc(0x18);
            e.mem.set_f32(info + 8, 3.0);
            e.mem.set_f32(info + 0xc, 5.0);
            let list = e.mem.alloc(4 * energies.len().max(1) as u32);
            let mut datas = Vec::new();
            let mut wheels = Vec::new();
            for i in 0..energies.len() as u32 {
                let (w, d) = wheel(e, 2, 0, 2);

                e.mem.write(d, &[0; 0x40]);
                e.mem.set_u32(list + 4 * i, w);
                datas.push(d);
                wheels.push(w);
            }
            e.mem.set_u32(info + 0x10, list);
            e.mem.set_i32(info + 0x14, energies.len() as i32);
            e.register_double(SET_ROTATED_DIR, |e, a| {
                for (lane, value) in [10.0f32, 20.0, 30.0, 40.0].into_iter().enumerate() {
                    e.mem.set_f32(a[0] + 4 * lane as u32, value);
                }
                Ret::default()
            });
            e.register_double(POINT_CONSTRUCTOR, |e, a| {
                e.mem.write(a[0], &[0; 0x20]);
                Ret::default()
            });
            let rig = Rig {
                info,
                vehicle,
                datas,
                wheels,
            };
            args![rig.info, 2.0f32, rig.vehicle].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_113_without_triangles_gives_minus_one {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::agent_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Mesh {
        this: u32,
        vertices: u32,
        log: Rc<RefCell<Vec<Vec<u32>>>>,
    }
    #[test]
    fn without_triangles_gives_minus_one() {
        Diff::new(entry!(0x00e3_c340, agent_ops::support_113_without_triangles_gives_minus_one::without_triangles_gives_minus_one(Ptr) -> i32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let answers: Vec<u8> = vec![];


        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(0x0104_da48, 0x7f7f_ffeeu32);
        e.set_global(0x0104_e148, 0xff7f_ffeeu32);
        e.set_global(0x0101_1d78, 0u32);

        e.set_global(0x011b_2e90, 0x3c23_d70au32);
        let log: Rc<RefCell<Vec<Vec<u32>>>> = Rc::new(RefCell::new(Vec::new()));
        let calls = Rc::clone(&log);
        let remaining = Rc::new(RefCell::new(answers.into_iter()));
        e.register_double(0x00ce_b8d0, move |e, a| {
            calls.borrow_mut().push(a.to_vec());
            let answer = remaining.borrow_mut().next().unwrap_or(0);
            e.mem.set_u8(a[0], answer);
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        let this = e.mem.alloc(0x40);
        let vertices = e.mem.alloc(0x80);
        let triangles = e.mem.alloc(0x40);
        for (index, corners) in [[0u32, 1, 2], [1, 2, 3], [2, 3, 4]].into_iter().enumerate() {
            for (field, corner) in corners.into_iter().enumerate() {
                e.mem
                    .set_u32(triangles + 16 * index as u32 + 4 * field as u32, corner);
            }
        }
        e.mem.set_u32(this + 8, vertices);
        e.mem.set_u32(this + 0x14, triangles);
        e.mem.set_u32(this + 0x18, 3);
        let m = Mesh{this,
            vertices,
            log,
        };
        e.mem.set_u32(m.this + 0x18, 0);
args![m.this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn builds_the_object() {
        Diff::new(entry!(0x00e3_c430, agent_ops::support_113_without_triangles_gives_minus_one::builds_the_object(Ptr, i32, Ptr) -> Ptr)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let answers: Vec<u8> = vec![];


        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(0x0104_da48, 0x7f7f_ffeeu32);
        e.set_global(0x0104_e148, 0xff7f_ffeeu32);
        e.set_global(0x0101_1d78, 0u32);

        e.set_global(0x011b_2e90, 0x3c23_d70au32);
        let log: Rc<RefCell<Vec<Vec<u32>>>> = Rc::new(RefCell::new(Vec::new()));
        let calls = Rc::clone(&log);
        let remaining = Rc::new(RefCell::new(answers.into_iter()));
        e.register_double(0x00ce_b8d0, move |e, a| {
            calls.borrow_mut().push(a.to_vec());
            let answer = remaining.borrow_mut().next().unwrap_or(0);
            e.mem.set_u8(a[0], answer);
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        let this = e.mem.alloc(0x40);
        let vertices = e.mem.alloc(0x80);
        let triangles = e.mem.alloc(0x40);
        for (index, corners) in [[0u32, 1, 2], [1, 2, 3], [2, 3, 4]].into_iter().enumerate() {
            for (field, corner) in corners.into_iter().enumerate() {
                e.mem
                    .set_u32(triangles + 16 * index as u32 + 4 * field as u32, corner);
            }
        }
        e.mem.set_u32(this + 8, vertices);
        e.mem.set_u32(this + 0x14, triangles);
        e.mem.set_u32(this + 0x18, 3);
        let m = Mesh{this,
            vertices,
            log,
        };
        let this = m.this;
        e.mem.set_u32(this + 0x2c, 0x7f80_0001);
        e.mem.set_u8(this + 0x30, 9);
        let triangles = e.mem.u32(this + 0x14);
        e.mem.set_u16(triangles + 16 + 0xc, 0x1357);
        for vertex in 0..5u32 {
            for lane in 0..4u32 {
                e.mem
                    .set_u32(m.vertices + 16 * vertex + 4 * lane, 0x100 * vertex + lane);
            }
        }
        let out = e.mem.alloc(0x60);
        e.mem.write(out, &[0x77; 0x60]);
args![this, 1i32, out].to_vec()
}).run().assert_same();
    }
}

mod hkpvehiclecastbatchingmanager {
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::agent_ops;
    use engine_typed::havok::agent_ops::layouts::HkpVehicleCastBatchingManager;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ALIGNED_ALLOC: u32 = 0x00c8_5620;
    const ALIGNED_FREE: u32 = 0x00c8_5660;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const PROCESS_ALL_JOBS: u32 = 0x00d0_51b0;
    const SEMAPHORE_ACQUIRE: u32 = 0x00d0_4380;
    const SEMAPHORE_CONSTRUCTOR: u32 = 0x00d0_4350;
    const SEMAPHORE_DESTRUCTOR: u32 = 0x00d0_4370;
    const WORLD_LOCK_READ_ONLY: u32 = 0x00c9_11a0;
    const WORLD_UNLOCK_READ_ONLY: u32 = 0x00c9_11b0;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Rig {
        log: Log,
        manager: u32,
        world: u32,
        thread_pool: u32,
        job_queue: u32,
        router: u32,
        allocator: u32,
        stream: u32,
        records: u32,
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
    pub(crate) fn monitor(e: &mut Engine, room: u32) -> (u32, u32) {
        e.set_global(PROFILE_SLOT, 3u32);
        let stream = e.mem.alloc(0x20);
        let records = e.mem.alloc(room);
        e.mem.set_u32(stream + 4, records);
        e.mem.set_u32(stream + 0xc, records);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        (stream, records)
    }
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    #[test]
    fn step_vehicles_synchronously() {
        Diff::new(entry!(
            0x00e4_2960,
            agent_ops::hkpvehiclecastbatchingmanager::step_vehicles_synchronously(
                Ptr<HkpVehicleCastBatchingManager>,
                Ptr,
                Ptr,
                Ptr,
                u32,
            )
        ))
        .goes_by_address(&[
            0x00c8_5750,
            0x00c8_5620,
            0x00d0_4350,
            0x00e4_2940,
            0x00c9_11a0,
            0x00d0_51b0,
            0x00d0_4380,
            0x00c9_11b0,
            0x00d0_4370,
            0x00c8_5660,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let semaphore: u32 = 0x6000;
            let needed: u32 = 0x81;

            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let (stream, records) = monitor(e, 0x100);

            let manager_vtable = e.mem.alloc(0x40);
            for slot in [0x1c, 0x20, 0x24, 0x28] {
                e.mem.set_u32(manager_vtable + slot, 0x0900_0000 + slot);
                log_double(e, &log, 0x0900_0000 + slot, 0);
            }
            let sink = std::rc::Rc::clone(&log);
            e.register_double(0x0900_0020, move |_, a| {
                sink.borrow_mut().push((0x0900_0020, a.to_vec()));
                Ret {
                    eax: needed,
                    ..Ret::default()
                }
            });
            let manager = e.mem.alloc(0x20);
            e.mem.set_u32(manager, manager_vtable);
            let pool_vtable = e.mem.alloc(0x40);
            for slot in [0xc, 0x10] {
                e.mem.set_u32(pool_vtable + slot, 0x0900_0100 + slot);
                log_double(e, &log, 0x0900_0100 + slot, 0);
            }
            let thread_pool = e.mem.alloc(0x10);
            e.mem.set_u32(thread_pool, pool_vtable);
            let world = e.mem.alloc(0x200);
            let simulation = e.mem.alloc(0x40);
            e.mem.set_u32(simulation + 0x20, 2);
            e.mem.set_u32(world + 0x7c, simulation);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router, 0x5000);
            let allocator = 0x7777_0000;
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            for address in [
                ALIGNED_FREE,
                SEMAPHORE_CONSTRUCTOR,
                SEMAPHORE_ACQUIRE,
                SEMAPHORE_DESTRUCTOR,
                PROCESS_ALL_JOBS,
                WORLD_LOCK_READ_ONLY,
                WORLD_UNLOCK_READ_ONLY,
            ] {
                log_double(e, &log, address, 0);
            }
            log_double(e, &log, ALIGNED_ALLOC, semaphore);
            let rig = Rig {
                log,
                manager,
                world,
                thread_pool,
                job_queue: 0x4444,
                router,
                allocator,
                stream,
                records,
            };
            args![
                rig.manager,
                rig.world,
                rig.thread_pool,
                rig.job_queue,
                0x99u32
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpvehiclelinearcastbatchingmanager {
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::agent_ops;
    use engine_typed::havok::agent_ops::layouts::HkpVehicleLinearCastBatchingManager;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_JOB: u32 = 0x00d0_4b90;
    const JOB_CONSTRUCTOR: u32 = 0x00d0_5db0;
    const JOB_FLOAT_A: u32 = 0x0104_da4c;
    const JOB_FLOAT_B: u32 = 0x0101_3ea4;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct BuildRig {
        log: Log,
        jobs: Jobs,
        world: u32,
        manager: u32,
        stream: u32,
        records: u32,
    }
    type Jobs = std::rc::Rc<std::cell::RefCell<Vec<Vec<u32>>>>;
    fn collider(e: &mut Engine, log: &Log, base: u32, casts: u32) -> u32 {
        let vtable = e.mem.alloc(0x50);
        for slot in (0..0x50).step_by(4) {
            let answer = if slot == 0x30 || slot == 0x38 {
                casts
            } else {
                0
            };
            log_double(e, log, base + slot, answer);
            e.mem.set_u32(vtable + slot, base + slot);
        }
        let collider = e.mem.alloc(0x10);
        e.mem.set_u32(collider, vtable);
        collider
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
    fn make_manager(e: &mut Engine, vehicles: &[u32], total_wheels: u16) -> u32 {
        let manager = e.mem.alloc(0x18);
        let list = e.mem.alloc(4 * vehicles.len().max(1) as u32);
        for (i, vehicle) in vehicles.iter().enumerate() {
            e.mem.set_u32(list + 4 * i as u32, *vehicle);
        }
        e.mem.set_u32(manager + 8, list);
        e.mem.set_u32(manager + 0xc, vehicles.len() as u32);
        e.mem.set_u16(manager + 0x14, total_wheels);
        manager
    }
    pub(crate) fn monitor(e: &mut Engine, room: u32) -> (u32, u32) {
        e.set_global(PROFILE_SLOT, 3u32);
        let stream = e.mem.alloc(0x20);
        let records = e.mem.alloc(room);
        e.mem.set_u32(stream + 4, records);
        e.mem.set_u32(stream + 0xc, records);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        (stream, records)
    }
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }
    fn vehicle(e: &mut Engine, wheels: u8, collide: u32) -> u32 {
        let data = e.mem.alloc(0x40);
        e.mem.set_u8(data + 0x20, wheels);
        let vehicle = e.mem.alloc(0x60);
        e.mem.set_u32(vehicle + 0x1c, data);
        e.mem.set_u32(vehicle + 0x3c, collide);
        vehicle
    }
    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const VEHICLE_STEP_USING_WHEEL_COLLIDE_OUTPUT: u32 = 0x00e3_9030;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct StepRig {
        log: Log,
        manager: u32,
        router: u32,
        stream: u32,
        records: u32,
    }
    #[test]
    fn build_and_add_cast_jobs() {
        Diff::new(entry!(
            0x00e4_30b0,
            agent_ops::hkpvehiclelinearcastbatchingmanager::build_and_add_cast_jobs(
                Ptr<HkpVehicleLinearCastBatchingManager>,
                Ptr,
                u32,
                i32,
                Ptr,
                u32,
                u32,
            )
                -> i32
        ))
        .goes_by_address(&[0x00e4_3060, 0x00d0_5db0, 0x00d0_4b90])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let vehicles: &[(u8, u32)] = &[(2, 5)];

            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let (stream, records) = monitor(e, 0x100);
            let mut cars = Vec::new();
            let mut wheels = 0u16;
            for (i, (count, casts)) in vehicles.iter().enumerate() {
                let collide = collider(e, &log, 0x0900_0000 + 0x1000 * i as u32, *casts);
                cars.push(vehicle(e, *count, collide));
                wheels += u16::from(*count);
            }
            let manager = make_manager(e, &cars, wheels);
            let world = e.mem.alloc(0x100);
            let simulation = e.mem.alloc(0x40);
            e.mem.set_u32(world + 0x7c, simulation);
            e.mem.set_u32(world + 0x78, 0xabcd);
            e.mem.set_u32(JOB_FLOAT_A, 0x3400_0000);
            e.mem.set_u32(JOB_FLOAT_B, 0x3c23_d70a);
            log_double(e, &log, JOB_CONSTRUCTOR, 0);
            let jobs: Jobs = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
            let sink = std::rc::Rc::clone(&jobs);
            e.register_double(ADD_JOB, move |e, a| {
                let mut words: Vec<u32> = (0..16).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
                words.insert(0, a[0]);
                words.insert(1, a[2]);
                sink.borrow_mut().push(words);
                Ret::default()
            });
            let rig = BuildRig {
                log,
                jobs,
                world,
                manager,
                stream,
                records,
            };
            let buffer = e.mem.alloc(0x1000);
            args![rig.manager, rig.world, 0u32, 8i32, 0x4444u32, 0u32, buffer].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn step_vehicles_using_cast_results() {
        Diff::new(entry!(
            0x00e4_3320,
            agent_ops::hkpvehiclelinearcastbatchingmanager::step_vehicles_using_cast_results(
                Ptr<HkpVehicleLinearCastBatchingManager>,
                Ptr,
                u32,
                u32,
            )
        ))
        .goes_by_address(&[0x00e4_3060, 0x00c8_5750, 0x00e3_9030])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let vehicles: &[(u8, u32)] = &[(2, 3)];

            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let (stream, records) = monitor(e, 0x100);
            let mut cars = Vec::new();
            let mut wheels = 0u16;
            for (i, (count, casts)) in vehicles.iter().enumerate() {
                let collide = collider(e, &log, 0x0900_0000 + 0x1000 * i as u32, *casts);
                cars.push(vehicle(e, *count, collide));
                wheels += u16::from(*count);
            }
            let manager = make_manager(e, &cars, wheels);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router, 0x5000);
            e.mem.set_u32(router + 0x10, 0x7777_0000);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            log_double(e, &log, VEHICLE_STEP_USING_WHEEL_COLLIDE_OUTPUT, 0);
            log_double(e, &log, ARRAY_RESERVE, 0);
            let rig = StepRig {
                log,
                manager,
                router,
                stream,
                records,
            };
            let step = e.mem.alloc(0x20);
            args![rig.manager, step, 0x99u32, 0x1234_56ffu32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpgravitygun {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::agent_ops;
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
    #[test]
    fn pick_body() {
        Diff::new(
            entry!(0x00e4_5a60, agent_ops::hkpgravitygun::pick_body(Ptr, Ptr, u32, Ptr) -> u32),
        )
        .goes_by_address(&[0x00c7_f690, 0x00c8_6430, 0x00c9_1f70])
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
            let t = transform(&mut r, [0.0; 4], [0.0; 4]);
            let g = gun(&mut r, &[]);
            let w = world(&mut r, &[b], &[]);
            args![g, t, 0u32, w].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn step_gun() {
        Diff::new(entry!(
            0x00e4_6140,
            agent_ops::hkpgravitygun::step_gun(Ptr, f32, Ptr, Ptr, Ptr, u8, u8)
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
            let a = body(&mut r, [0.0; 4]);
            let player = body(&mut r, [9.0; 4]);
            store_vec(r.e, player + 0x1b0, [10.0, 0.0, 0.0, 0.0]);
            let t = transform(&mut r, [0.0; 4], [0.0; 4]);
            let g = gun(&mut r, &[a]);
            let w = world(&mut r, &[], &[]);
            let bits = 0.5f32.to_bits();
            args![g, bits, w, player, t, 0u32, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpcpukdtreeraycastjob {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::agent_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const COPY_HIT_OUTPUT: u32 = 0x009c_1aa0;
    const OUTPUT_ARRAY_INIT: u32 = 0x00d9_8390;
    const OUTPUT_ARRAY_RESET: u32 = 0x00d9_8300;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Bundle {
        log: Log,
        this: u32,
        hit: u32,
        hits: u32,
    }
    const CAST_SLOT: u32 = 0x0900_1028;
    const FILTER_SLOT: u32 = 0x0900_1004;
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
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }
    pub(crate) fn object_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x80);
        for (slot, target) in slots {
            e.mem.set_u32(vtable + slot, *target);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }
    pub(crate) fn set_floats(e: &mut Engine, addr: u32, values: [f32; 4]) {
        for (lane, value) in values.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;
    #[test]
    fn hkp_kd_tree_cpu_broadphase_bundle_cast_collector_add_mid_phase_hit() {
        Diff::new(entry!(0x00e4_de10, agent_ops::hkpcpukdtreeraycastjob::hkp_kd_tree_cpu_broadphase_bundle_cast_collector_add_mid_phase_hit(Ptr, Ptr, u32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let zero_flag: u8 = 0;
let filter_verdict: Option<u8> =  Some(1);


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let matrix = e.mem.alloc(0x40);
        set_floats(e, matrix, [2.0, 0.0, 0.0, 0.0]);
        set_floats(e, matrix + 0x10, [0.0, 3.0, 0.0, 0.0]);
        set_floats(e, matrix + 0x20, [0.0, 0.0, 4.0, 0.0]);
        set_floats(e, matrix + 0x30, [1.0, 1.0, 1.0, 0.0]);
        let sink = log.clone();
        e.register_double(CAST_SLOT, move |e, a| {
            let mut words = a.to_vec();
            words.extend((0..4).map(|lane| e.mem.u32(a[1] + 4 * lane)));
            words.extend((0..24).map(|lane| e.mem.u32(a[2] + 4 * lane)));
            sink.borrow_mut().push((CAST_SLOT, words));

            for (k, fraction) in [0.5f32, 1.0, 0.25, 0.1].into_iter().enumerate() {
                let block = a[3] + 0x50 * k as u32;
                set_floats(e, block, [1.0, 2.0, 3.0, 0.0]);
                e.mem.set_f32(block + 0x10, fraction);
                e.mem.set_u32(block + 0x14, 0x100 + k as u32);
            }
            Ret::default()
        });
        log_double(e, &log, OUTPUT_ARRAY_INIT, 0);
        log_double(e, &log, OUTPUT_ARRAY_RESET, 0);

        let sink = log.clone();
        e.register_double(COPY_HIT_OUTPUT, move |e, a| {
            sink.borrow_mut().push((COPY_HIT_OUTPUT, a.to_vec()));
            for word in 0..0x14 {
                let value = e.mem.u32(a[1] + 4 * word);
                e.mem.set_u32(a[0] + 4 * word, value);
            }
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        let object = object_with_slots(e, &[(0x28, CAST_SLOT)]);
        let hit = e.mem.alloc(0x10);
        e.mem.set_u32(hit, object);
        e.mem.set_u32(hit + 8, matrix);
        let bundle = e.mem.alloc(0xb0);
        for (i, offset) in [0x00, 0x10, 0x30, 0x40, 0x60, 0x70, 0x90, 0xa0]
            .into_iter()
            .enumerate()
        {
            let i = i as f32;
            set_floats(
                e,
                bundle + offset,
                [i + 1.0, 2.0 * i + 1.0, 3.0 * i + 1.0, 0.0],
            );
        }
        let context = e.mem.alloc(0x100);
        let hits = e.mem.alloc(0x180);
        e.mem.set_u32(context + 0xc4, hits);
        e.mem.set_u8(context + 0xc0, zero_flag);
        let this = e.mem.alloc(0x90);
        e.mem.set_u32(this + 8, bundle);
        e.mem.set_u32(this + 0xc, context);
        if let Some(verdict) = filter_verdict {
            let answer = e.mem.alloc(4);
            e.mem.set_u8(answer, verdict);
            log_double(e, &log, FILTER_SLOT, answer);
            let filter_vtable = e.mem.alloc(0x10);
            e.mem.set_u32(filter_vtable + 4, FILTER_SLOT);
            let filter = e.mem.alloc(0x40);
            e.mem.set_u32(filter + 0x14, filter_vtable);
            e.mem.set_u32(this + 4, filter);
        }
        let b = Bundle{log,
            this,
            hit,
            hits,
        };
        e.mem.set_u32(b.hit, 0);
args![b.this, b.hit, 7u32].to_vec()
}).run().assert_same();
    }
}

mod support_114_knot_span_search {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{agent_ops, HAVOK};
    pub(crate) fn cubic_curve(e: &mut Engine) -> (Ptr, Ptr) {
        let knots = float_record(e, &[0.0, 0.0, 0.0, 0.0, 1.0, 2.0, 3.0, 3.0, 3.0, 3.0]);
        let controls = vector_record(
            e,
            &[
                [0.0, 0.0, 0.0, 0.0],
                [1.0, 2.0, 0.0, 0.0],
                [2.0, 3.0, 1.0, 0.0],
                [3.0, 1.0, 2.0, 0.0],
                [4.0, 0.0, 1.0, 0.0],
                [5.0, 1.0, 0.0, 0.0],
            ],
        );
        (knots, controls)
    }
    pub(crate) fn float_record(e: &mut Engine, values: &[f32]) -> Ptr {
        let words: Vec<u32> = values.iter().map(|v| v.to_bits()).collect();
        record(e, &words)
    }
    pub(crate) fn vector_record(e: &mut Engine, points: &[[f32; 4]]) -> Ptr {
        let mut words = Vec::new();
        for p in points {
            words.extend(p.iter().map(|v| v.to_bits()));
        }
        let rec = record(e, &words);
        e.mem.set_u32(rec.addr() + 4, points.len() as u32);
        e.mem.set_u32(rec.addr() + 8, points.len() as u32);
        rec
    }
    pub(crate) fn record(e: &mut Engine, words: &[u32]) -> Ptr {
        let data = e.mem.alloc(4 * words.len() as u32 + 16);
        for (k, w) in words.iter().enumerate() {
            e.mem.set_u32(data + 4 * k as u32, *w);
        }
        let rec = e.mem.alloc(0x40);
        e.mem.set_u32(rec, data);
        e.mem.set_u32(rec + 4, words.len() as u32);
        e.mem.set_u32(rec + 8, words.len() as u32);
        Ptr::new(rec)
    }
    #[test]
    fn knot_span_search() {
        Diff::new(entry!(0x00e5_3830, agent_ops::support_114_knot_span_search::knot_span_search(i32, i32, f32, Ptr) -> i32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (knots, _) = cubic_curve(e);



args![5i32, 3i32, 1.5f32, knots].to_vec()
}).run().assert_same();
    }
}

mod hkxmeshsection {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::agent_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const GET_ELEMENT_DECL: u32 = 0x00e3_df60;
    const GET_VERTEX_DATA_PTR: u32 = 0x00e3_dfb0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn install_growth(e: &mut Engine) -> (Log, Log) {
        let reserves = log_calls_with(e, ARRAY_RESERVE, |e, a| {
            let new_capacity = a[2];
            move_array(e, a[1], new_capacity, a[3]);
        });
        let grows = log_calls_with(e, ARRAY_RESERVE_MORE, |e, a| {
            let capacity = e.mem.u32(a[1] + 8) & 0x3fff_ffff;
            move_array(e, a[1], (capacity * 2).max(4), a[2]);
        });
        (reserves, grows)
    }
    fn install_memory(e: &mut Engine) -> (Log, Log) {
        e.map(ALLOCATOR_OBJECT, 0x100);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, ALLOCATOR_OBJECT);
        e.mem.set_u32(ALLOCATOR_OBJECT, ALLOCATOR_TABLE);
        let mut table = vec![0u32; 5];
        table[2] = DELETE_DOUBLE;
        table[4] = FREE_DOUBLE;
        e.put_vtable(ALLOCATOR_TABLE, &table);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let frees: Log = Rc::new(RefCell::new(Vec::new()));
        let deletes: Log = Rc::new(RefCell::new(Vec::new()));
        let log = frees.clone();
        e.register_double(FREE_DOUBLE, move |_, a| {
            log.borrow_mut().push(vec![a[1], a[2]]);
            Ret::default()
        });
        let log = deletes.clone();
        e.register_double(DELETE_DOUBLE, move |_, a| {
            log.borrow_mut().push(vec![a[1], a[2]]);
            Ret::default()
        });
        (frees, deletes)
    }
    fn install_vertex_buffer(e: &mut Engine, count: u32, stride: u32) -> (u32, u32) {
        let section = e.mem.alloc(0x20);
        let buffer = e.mem.alloc(0x80);
        e.mem.set_u32(section + 8, buffer);
        e.mem.set_u32(buffer + 0x44, count);
        let declaration = e.mem.alloc(0x10);
        e.mem.set_u32(declaration + 8, stride);
        let data = e.mem.alloc(count.max(1) * stride);
        for vertex in 0..count {
            for lane in 0..4 {
                e.mem.set_u32(
                    data + vertex * stride + 4 * lane,
                    0x1000 * (vertex + 1) + lane,
                );
            }
        }
        e.register_double(GET_ELEMENT_DECL, move |_, a| {
            assert_eq!(a[1..], [1, 0]);
            assert_eq!(a[0], buffer + 0x5c);
            Ret {
                eax: declaration,
                ..Ret::default()
            }
        });
        e.register_double(GET_VERTEX_DATA_PTR, move |_, a| {
            assert_eq!(a[..], [buffer, declaration]);
            Ret {
                eax: data,
                ..Ret::default()
            }
        });
        (section, buffer)
    }
    const ALLOCATOR_OBJECT: u32 = 0x0060_0000;
    const ALLOCATOR_TABLE: u32 = 0x0060_1000;
    const DELETE_DOUBLE: u32 = 0x0060_2008;
    const FREE_DOUBLE: u32 = 0x0060_2010;
    type Log = Rc<RefCell<Vec<Vec<u32>>>>;
    fn log_calls_with(
        e: &mut Engine,
        addr: u32,
        action: impl Fn(&mut Engine, &[u32]) + 'static,
    ) -> Log {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let kept = log.clone();
        e.register_double(addr, move |e, a| {
            kept.borrow_mut().push(a.to_vec());
            action(e, a);
            Ret::default()
        });
        log
    }
    fn move_array(e: &mut Engine, array: u32, new_capacity: u32, element: u32) {
        let size = e.mem.u32(array + 4);
        let old = e.mem.u32(array);
        let new = e.mem.alloc(new_capacity * element);
        let bytes = e.mem.bytes(old, size * element);
        e.mem.write(new, &bytes);
        e.mem.set_u32(array, new);
        e.mem.set_u32(array + 8, new_capacity);
    }
    fn index_buffer(e: &mut Engine, kind: u8, words16: &[u16], words32: &[u32]) -> u32 {
        let buffer = e.mem.alloc(0x30);
        e.mem.set_u8(buffer + 8, kind);
        let data16 = e.mem.alloc(2 * words16.len() as u32 + 2);
        for (i, word) in words16.iter().enumerate() {
            e.mem.set_u16(data16 + 2 * i as u32, *word);
        }
        e.mem.set_u32(buffer + 0xc, data16);
        e.mem.set_u32(buffer + 0x10, words16.len() as u32);
        let data32 = e.mem.alloc(4 * words32.len() as u32 + 4);
        for (i, word) in words32.iter().enumerate() {
            e.mem.set_u32(data32 + 4 * i as u32, *word);
        }
        e.mem.set_u32(buffer + 0x18, data32);
        e.mem.set_u32(buffer + 0x1c, words32.len() as u32);
        buffer
    }
    fn section_with(e: &mut Engine, buffers: &[u32]) -> u32 {
        let section = e.mem.alloc(0x20);
        let list = e.mem.alloc(4 * buffers.len() as u32 + 4);
        for (i, buffer) in buffers.iter().enumerate() {
            e.mem.set_u32(list + 4 * i as u32, *buffer);
        }
        e.mem.set_u32(section + 0xc, list);
        e.mem.set_u32(section + 0x10, buffers.len() as u32);
        section
    }
    #[test]
    fn hkx_mesh_section_collect_vertex_positions() {
        Diff::new(entry!(
            0x00e6_1480,
            agent_ops::hkxmeshsection::hkx_mesh_section_collect_vertex_positions(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00e3_df60, 0x00e3_dfb0, 0x00c8_5750, 0x00c9_08c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            install_memory(e);
            let (section, _) = install_vertex_buffer(e, 3, 32);
            let (_reserves, _) = install_growth(e);
            let out = e.mem.alloc(0x20);
            let first = e.mem.alloc(16);
            e.mem.set_u32(first, 0xaa);
            e.mem.set_u32(out, first);
            e.mem.set_u32(out + 4, 1);
            e.mem.set_u32(out + 8, 2);
            args![section, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkx_mesh_section_append_geometry() {
        Diff::new(entry!(
            0x00e6_1530,
            agent_ops::hkxmeshsection::hkx_mesh_section_append_geometry(Ptr, Ptr, u32)
        ))
        .goes_by_address(&[0x00e6_1480, 0x00c8_5750, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            install_memory(e);
            let (_, _grows) = install_growth(e);
            let list16 = index_buffer(e, 1, &[0, 1, 2, 2, 1, 3], &[]);
            let list32 = index_buffer(e, 1, &[], &[5, 6, 7]);
            let strip = index_buffer(e, 2, &[0, 1, 2, 3, 4], &[]);
            let strip32 = index_buffer(e, 2, &[], &[9, 8, 7, 6]);
            let section = section_with(e, &[list16, list32, strip, strip32]);
            let geometry = e.mem.alloc(0x20);
            args![section, geometry, 0x99u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
