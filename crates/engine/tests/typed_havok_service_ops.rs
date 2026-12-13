//! Tests with doubles for other registered members isolate the entry being compared.
//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;
type Recorded<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;

mod bhkworld {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{service_ops, HAVOK};

    #[test]
    fn bhk_world_shutdown() {
        Diff::new(entry!(
            0x00c6_6670,
            service_ops::bhkworld::bhk_world_shutdown()
        ))
        .goes_by_address(&[0x00c6_6570, 0x00cb_bfb0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let startup = e.mem.alloc(4);
            let callback = e.mem.alloc(4);
            e.put_vtable(0x0400_0000, &[0x0400_0100, 0, 0x0400_0108]);
            e.mem.set_u32(startup, 0x0400_0000);
            e.mem.set_u32(callback, 0x0400_0000);
            e.set_global(0x0126_8450, startup);
            e.set_global(0x0126_77d4, callback);
            e.set_global(0x0126_77a8, 0u32);
            e.set_global(0x0126_77d0, 0u32);
            for address in [
                0x00c6_d340,
                0x00c6_d3c0,
                0x00cb_bcb0,
                0x00cb_bfb0,
                0x0400_0100,
                0x0400_0108,
            ] {
                e.register_double(address, move |_, _| Ret::default());
            }

            args![].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_collision_agent_update() {
        Diff::new(entry!(
            0x00c6_6ff0,
            service_ops::bhkworld::bhk_collision_agent_update(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let agent = e.mem.alloc(0x20);
            let filter = e.mem.alloc(0x20);
            e.mem.set_u32(agent + 0x10, 0);
            e.mem.set_u32(filter + 0xc, 5);
            e.mem.set_u32(filter + 0x14, 8);
            args![agent, filter].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhknicollisionobject {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops::layouts::BhkNiCollisionObject;
    use engine_typed::havok::{service_ops, HAVOK};
    const BASE_COPY_MEMBERS: u32 = 0x00aa_1000;
    const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
    const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
    const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
    const OBJECT_COUNT: u32 = 0x0126_7b60;
    const ROTATION_EPSILON: u32 = 0x0101_7d00;
    const TRANSLATION_EPSILON: u32 = 0x0101_3ea4;
    fn collision_object(e: &mut Engine) -> Ptr<BhkNiCollisionObject> {
        e.new_object::<BhkNiCollisionObject>()
    }
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    const BASE_LINK_OBJECT: u32 = 0x00a8_0ff0;
    const STREAM_GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
    const BASE_DESTRUCTOR_BODY: u32 = 0x00a8_0fc0;
    const EMPTY_LOCK: u32 = 0x00a2_9680;
    const REMOVE_PROPERTY: u32 = 0x00cd_2a50;
    const DELETE: u32 = 0x7000_0004;
    fn object_with_slots(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x100);
        for (slot, target) in slots {
            e.mem.set_u32(table + slot, *target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }
    #[test]
    fn copy_members_without_a_world_object_only_copies_the_flags() {
        Diff::new(entry!(0x00c6_ba30, service_ops::bhknicollisionobject::copy_members_without_a_world_object_only_copies_the_flags(Ptr<BhkNiCollisionObject>, Ptr<BhkNiCollisionObject>, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(OBJECT_COUNT, 0x20);
        e.map(EMPTY_FIXED_STRING, 4);
        e.map(ROTATION_EPSILON, 4);
        e.map(TRANSLATION_EPSILON, 4);
        e.register(INTERLOCKED_INCREMENT, |e, a| {
            let value = e.mem.u32(a[0]).wrapping_add(1);
            e.mem.set_u32(a[0], value);
            ret(value)
        });
        e.register(INTERLOCKED_DECREMENT, |e, a| {
            let value = e.mem.u32(a[0]).wrapping_sub(1);
            e.mem.set_u32(a[0], value);
            ret(value)
        });


        e.register(BASE_COPY_MEMBERS, |_, _| ret(0));
        let this = collision_object(e);
        e.set(this, BhkNiCollisionObject::m_uFlags, 0x61);
        let destination = collision_object(e);
args![this, destination, 0x1000u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn bhk_ni_collision_object_link_object() {
        Diff::new(entry!(
            0x00c6_bb70,
            service_ops::bhknicollisionobject::bhk_ni_collision_object_link_object(
                Ptr<BhkNiCollisionObject>,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(OBJECT_COUNT, 0x20);
            e.map(EMPTY_FIXED_STRING, 4);
            e.map(ROTATION_EPSILON, 4);
            e.map(TRANSLATION_EPSILON, 4);
            e.register(INTERLOCKED_INCREMENT, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_add(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });
            e.register(INTERLOCKED_DECREMENT, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });

            e.register(BASE_LINK_OBJECT, |_, _| ret(0));
            let linked = e.mem.alloc(0x20);
            e.register_double(STREAM_GET_OBJECT_FROM_LINK_ID, move |_, _| ret(linked));
            let scene = e.mem.alloc(0x40);
            e.mem.set_u32(scene + 0x30, 0xffff_ffff);
            let this = collision_object(e);
            e.set(this, BhkNiCollisionObject::m_pkSceneObject, Ptr::new(scene));
            args![this, 0x2000u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn destructor_body_clears_the_world_object_and_the_count() {
        Diff::new(entry!(0x00c6_c290, service_ops::bhknicollisionobject::destructor_body_clears_the_world_object_and_the_count(Ptr<BhkNiCollisionObject>))).goes_by_address(&[0x00c6_b980]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(OBJECT_COUNT, 0x20);
        e.map(EMPTY_FIXED_STRING, 4);
        e.map(ROTATION_EPSILON, 4);
        e.map(TRANSLATION_EPSILON, 4);
        e.register(INTERLOCKED_INCREMENT, |e, a| {
            let value = e.mem.u32(a[0]).wrapping_add(1);
            e.mem.set_u32(a[0], value);
            ret(value)
        });
        e.register(INTERLOCKED_DECREMENT, |e, a| {
            let value = e.mem.u32(a[0]).wrapping_sub(1);
            e.mem.set_u32(a[0], value);
            ret(value)
        });


        e.register(EMPTY_LOCK, |_, _| ret(0));
        e.register(REMOVE_PROPERTY, |_, _| ret(0));
        e.register(DELETE, |_, _| ret(0));
        e.register(0x7000_00a0, |_, _| ret(0));
        e.register(BASE_DESTRUCTOR_BODY, |_, _| ret(0));
        e.mem.set_u32(OBJECT_COUNT, 3);
        let havok = e.mem.alloc(0x20);
        let body = object_with_slots(e, 0x20, &[(4, DELETE), (0xa0, 0x7000_00a0)]);
        e.mem.set_u32(body + 4, 1);
        e.mem.set_u32(body + 8, havok);
        let this = collision_object(e);
        e.set(this, BhkNiCollisionObject::spWorldObject, Ptr::new(body));
args![this].to_vec()
}).run().assert_same();
    }
}

mod bhkragdollcontroller {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{service_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const CONSTANT_VECTOR_A: u32 = 0x0126_7e30;
    const CONSTANT_VECTOR_B: u32 = 0x0126_83b0;
    const ONES_VECTOR: u32 = 0x010e_c7f0;
    const SCALE_FACTOR: u32 = 0x0126_7c20;
    fn grab_setup(e: &mut Engine) -> (u32, CallLog, Snapshots) {
        let log = CallLog::default();
        e.set_global(SCALE_FACTOR, 0.5f32);
        e.set_global(0x0126_7dfc, 0.5f32);
        e.set_global(0x0101_3ea4, 0.1f32);
        put_floats(e, ONES_VECTOR, &[1.0; 4]);
        put_floats(e, CONSTANT_VECTOR_A, &[0.0; 4]);
        put_floats(e, CONSTANT_VECTOR_B, &[0.0; 4]);
        e.mem.set_f32(0x0101_2054, 0.0);
        e.register_double(0x00c7_f840, {
            let kept = Rc::clone(&log);
            move |e, a| {
                kept.borrow_mut().push((0x00c7_f840, a.to_vec()));
                put_floats(e, a[0], &[7.0, 8.0, 9.0, 10.0]);
                Ret::default()
            }
        });
        let records = Rc::new(RefCell::new(Vec::new()));
        e.register_double(0x00cd_bae0, {
            let kept = Rc::clone(&log);
            let records = Rc::clone(&records);
            move |e, a| {
                kept.borrow_mut().push((0x00cd_bae0, a.to_vec()));
                records.borrow_mut().push(e.mem.bytes(a[1], 0x90));
                Ret::default()
            }
        });
        let this = e.mem.alloc(0x300);
        e.mem.set_u32(this + 0x88, 0x5151);
        for (index, bone) in [1u16, 2, 3, 4, 5, 6].into_iter().enumerate() {
            e.mem.set_u16(this + 0x210 + 2 * index as u32, bone);
        }
        e.mem.set_u8(this + 0x21e, 0x55);
        (this, log, records)
    }
    fn put_floats(e: &mut Engine, address: u32, values: &[f32]) {
        for (index, value) in values.iter().enumerate() {
            e.mem.set_f32(address + 4 * index as u32, *value);
        }
    }
    fn set_entry(e: &mut Engine, entry: u32, target: u32, blend: f32, weight: f32, flags: [u8; 2]) {
        e.mem.set_u32(entry, target);
        e.mem.set_f32(entry + 4, blend);
        e.mem.set_f32(entry + 8, weight);
        e.mem.set_u8(entry + 0xc, flags[0]);
        e.mem.set_u8(entry + 0xd, flags[1]);
    }
    type CallLog = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    type Snapshots = Rc<RefCell<Vec<Vec<u8>>>>;
    const POINT_COPY: u32 = 0x0045_8620;
    const X87_SQRT: u32 = 0x00ec_6040;
    fn install_sqrt(e: &mut Engine, log: &CallLog) {
        let kept = Rc::clone(log);
        e.register_double(X87_SQRT, move |_, a| {
            kept.borrow_mut().push((X87_SQRT, a.to_vec()));
            st0(f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32).sqrt())
        });
    }
    fn st0(value: f64) -> Ret {
        Ret {
            st0: value,
            ..Ret::default()
        }
    }
    const MEMMOVE: u32 = 0x00ec_7230;
    fn array_setup(e: &mut Engine, log: &CallLog, fresh: u32, resized: u32) -> u32 {
        recorder(e, log, 0x0900_0004, fresh);
        recorder(e, log, 0x0900_0008, 0);
        recorder(e, log, 0x0900_000c, resized);
        object_with_vtable(e, &[(4, 0x0900_0004), (8, 0x0900_0008), (0xc, 0x0900_000c)])
    }
    fn install_memmove(e: &mut Engine) -> CallLog {
        let log = CallLog::default();
        let kept = Rc::clone(&log);
        e.register_double(MEMMOVE, move |e, a| {
            kept.borrow_mut().push((MEMMOVE, a.to_vec()));
            let data = e.mem.bytes(a[1], a[2]);
            e.mem.write(a[0], &data);
            Ret::default()
        });
        log
    }
    fn object_with_vtable(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x100);
        for (slot, function) in slots {
            e.mem.set_u32(vtable + slot, *function);
        }
        let object = e.mem.alloc(0x400);
        e.mem.set_u32(object, vtable);
        object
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
    const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
    const GET_SYNCED_POSE_LOCAL_SPACE: u32 = 0x00cd_b290;
    const MASK_XYZ_LANES: u32 = 0x010c_4c10;
    const MEMCPY: u32 = 0x00cb_1260;
    const NEG_HALF_LANES: u32 = 0x010c_71e0;
    const ONE_LANES: u32 = 0x010c_7170;
    const QUATERNION_SET_MUL: u32 = 0x00c6_6320;
    const SIGN_LANES: u32 = 0x010c_44d0;
    const SIGN_XYZ_LANES: u32 = 0x010c_4c00;
    const SYNC_MODEL_SPACE: u32 = 0x00cd_a340;
    fn body_setup(e: &mut Engine, position: [f32; 3], scale: f32) -> u32 {
        let body = e.mem.alloc(0x100);
        put_floats(e, body + 0x58, &position);
        e.mem.set_f32(body + 0x64, scale);
        body
    }
    fn install_ni2hk(e: &mut Engine) {
        e.set_global(SCALE_FACTOR, 0.5f32);
        e.register_double(0x00a6_df40, |_, _| Ret::default());
        e.register_double(0x0056_11c0, |_, _| Ret::default());
    }
    fn install_set_mul(e: &mut Engine) -> Mul {
        let seen = Mul::default();
        let kept = Rc::clone(&seen);
        e.register_double(QUATERNION_SET_MUL, move |e, a| {
            let bits = (0..4).map(|lane| e.mem.u32(a[1] + 4 * lane)).collect();
            kept.borrow_mut().push((a.to_vec(), bits));
            Ret::default()
        });
        seen
    }
    fn pose_controller(e: &mut Engine, pose: u32, bodies: &[u32], world_scale: f32) -> u32 {
        let this = e.mem.alloc(0x300);
        let world = e.mem.alloc(0x100);
        e.mem.set_f32(world + 0x98, world_scale);
        e.mem.set_u32(this + 0x58, world);
        let source = e.mem.alloc(0x40);
        e.mem.set_u32(source + 0x1c, bodies.len() as u32);
        let owner = e.mem.alloc(0x40);
        e.mem.set_u32(owner + 0xc, source);
        e.mem.set_u32(this + 0x2a4, owner);
        let table = e.mem.alloc(4 * bodies.len() as u32);
        for (index, body) in bodies.iter().enumerate() {
            e.mem.set_u32(table + 4 * index as u32, *body);
        }
        e.mem.set_u32(this + 0xa4, table);
        e.mem.set_u32(this + 0x88, pose);
        this
    }
    fn pose_setup(e: &mut Engine, parents: &[i16], flags: &[u32]) -> u32 {
        let bones = parents.len() as u32;
        let pose = e.mem.alloc(0x40);
        let skeleton = e.mem.alloc(0x40);
        let parent_array = e.mem.alloc(2 * bones);
        let flag_array = e.mem.alloc(4 * bones);
        let output = e.mem.alloc(0x30 * bones);
        let local = e.mem.alloc(0x30 * bones);
        for (index, parent) in parents.iter().enumerate() {
            let index = index as u32;
            e.mem.set_i16(parent_array + 2 * index, *parent);
            e.mem.set_u32(flag_array + 4 * index, flags[index as usize]);
            for array in [output, local] {
                put_floats(e, array + 0x30 * index + 0x10, &[0.0, 0.0, 0.0, 1.0]);
            }
        }
        e.mem.set_u32(skeleton + 0xc, parent_array);
        e.mem.set_u32(skeleton + 0x1c, bones);
        e.mem.set_u32(pose, skeleton);
        e.mem.set_u32(pose + 4, output);
        e.mem.set_u32(pose + 0x10, local);
        e.mem.set_u32(pose + 0x1c, flag_array);
        e.mem.set_u8(pose + 0x28, 1);
        pose
    }
    fn set_pose_constants(e: &mut Engine) {
        put_floats(e, NEG_HALF_LANES, &[-0.5; 4]);
        put_floats(e, ONE_LANES, &[1.0; 4]);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_LANES + 4 * lane, 0x8000_0000);
        }
        for lane in 0..3 {
            e.mem.set_u32(SIGN_XYZ_LANES + 4 * lane, 0x8000_0000);
            e.mem.set_u32(MASK_XYZ_LANES + 4 * lane, 0xffff_ffff);
        }
    }
    type Mul = Rc<RefCell<Vec<(Vec<u32>, Vec<u32>)>>>;
    const SYNC_LOCAL_SPACE: u32 = 0x00cd_a690;
    fn floats(e: &Engine, address: u32, count: u32) -> Vec<f32> {
        (0..count).map(|i| e.mem.f32(address + 4 * i)).collect()
    }
    fn motor_setup(e: &mut Engine, log: &CallLog, kinds: &[u32]) -> (u32, Vec<u32>, Vec<u32>) {
        let controller = e.mem.alloc(0x40);
        let motors = e.mem.alloc(0x40);
        let table = e.mem.alloc(0x40);
        let array = e.mem.alloc(0x200);
        e.mem.set_u32(controller + 0x2c, motors);
        e.mem.set_i32(motors + 0x1c, kinds.len() as i32);
        e.mem.set_u32(controller + 0x20, table);
        e.mem.set_u32(controller + 0x14, array);
        let mut entries = Vec::new();
        let mut datas = Vec::new();
        for (index, kind) in kinds.iter().enumerate() {
            let double = 0x0900_1000 + index as u32;
            recorder(e, log, double, *kind);
            let data = object_with_vtable(e, &[(0x20, double)]);
            let entry = e.mem.alloc(0x20);
            e.mem.set_u32(entry + 0xc, data);
            e.mem.set_u32(array + 4 * index as u32, entry);
            e.mem.set_i32(table + 4 * index as u32, index as i32 + 1);
            entries.push(entry);
            datas.push(data);
        }
        (controller, entries, datas)
    }
    const ADD_CANDIDATE_POSE: u32 = 0x00ce_1420;
    const FIND_BONE_WITH_NAME: u32 = 0x00cd_d390;
    const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
    const LOCAL_TO_MODEL_POSE: u32 = 0x00cd_dcf0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const NAME_HEAD: u32 = 0x0101_f63c;
    const NAME_NON_ACCUM: u32 = 0x0106_4f70;
    const POSE_FINISH: u32 = 0x00cc_1360;
    const POSE_LOADER_LOAD: u32 = 0x00e9_2760;
    const POSE_MATCHING_NEW: u32 = 0x00ce_14b0;
    const STRING_COPY: u32 = 0x00a5_b690;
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
    fn pose_matching_setup(
        e: &mut Engine,
        log: &CallLog,
    ) -> (u32, u32, u32, crate::Recorded<Vec<u32>>) {
        let this = e.mem.alloc(0x300);
        e.mem.set_u8(this + 0x42, 1);
        let skeleton = e.mem.alloc(0x40);
        e.mem.set_u32(skeleton + 0x1c, 2);
        e.mem.set_u32(skeleton + 0xc, 0x5555);
        let owner = e.mem.alloc(0x40);
        e.mem.set_u32(owner + 8, skeleton);
        e.mem.set_u32(this + 0x2a4, owner);
        e.mem.set_u32(this + 0x24c, 0x7000);
        recorder(e, log, STRING_COPY, 0x6100);
        recorder(e, log, INTERLOCKED_DECREMENT, 0);
        let kept = Rc::clone(log);
        e.register_double(FIND_BONE_WITH_NAME, move |_, a| {
            kept.borrow_mut().push((FIND_BONE_WITH_NAME, a.to_vec()));
            let bone = match a[1] {
                NAME_NON_ACCUM => 3,
                NAME_HEAD => 5,
                _ => 0xffff,
            };
            Ret {
                eax: 0x1234_0000 | bone,
                ..Ret::default()
            }
        });
        let candidates = e.mem.alloc(0x40);
        let items = e.mem.alloc(0x10);
        for index in 0..2u32 {
            let item = e.mem.alloc(0x20);
            let poses = e.mem.alloc(0x60);
            for word in 0..24 {
                e.mem.set_u32(poses + 4 * word, 0x1000 * (index + 1) + word);
            }
            e.mem.set_u32(item + 4, poses);
            e.mem.set_u32(items + 4 * index, item);
        }
        e.mem.set_u32(candidates + 0x10, 2);
        e.mem.set_u32(candidates + 0x14, items);
        e.register_double(POSE_LOADER_LOAD, move |e, a| {
            e.mem.set_u32(a[2], candidates);
            Ret::default()
        });
        let kept = Rc::clone(log);
        e.register_double(POSE_MATCHING_NEW, move |e, a| {
            let mut seen = a.to_vec();
            seen.extend((0..4).map(|i| e.mem.u32(a[4] + 4 * i)));
            kept.borrow_mut().push((POSE_MATCHING_NEW, seen));
            Ret {
                eax: 0x3333_0000,
                ..Ret::default()
            }
        });
        let snapshots = Rc::new(RefCell::new(Vec::new()));
        let kept = Rc::clone(&snapshots);
        e.register_double(LOCAL_TO_MODEL_POSE, move |e, a| {
            kept.borrow_mut()
                .push((0..24).map(|i| e.mem.u32(a[2] + 4 * i)).collect());
            Ret::default()
        });
        recorder(e, log, ADD_CANDIDATE_POSE, 0);
        recorder(e, log, POSE_FINISH, 1);
        (this, skeleton, candidates, snapshots)
    }
    const ALLOCATOR_FREE: u32 = 0x0900_a010;
    const ALLOCATOR_FREE_SIZED: u32 = 0x0900_a008;
    const ARRAY_APPEND: u32 = 0x00b5_c360;
    const FIND_NEXT_COLLISION_OBJECT: u32 = 0x00c8_02d0;
    const MAP_LOOKUP: u32 = 0x00c7_4990;
    const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
    const NODE_ARRAY_APPEND: u32 = 0x0076_1540;
    const SKIPPED_TYPE: u32 = 0x0126_817c;
    fn collision_object(e: &mut Engine, double: u32, kind: u32) -> u32 {
        let log = CallLog::default();
        recorder(e, &log, double, kind);
        let object = object_with_vtable(e, &[(8, double)]);
        recorder(e, &log, double + 1, object);
        object_with_vtable(e, &[(0x3c, double + 1)])
    }
    fn hash_map(e: &mut Engine) -> (u32, CallLog) {
        let log = CallLog::default();
        let vtable = e.mem.alloc(0x40);
        for (slot, double) in [
            (4, 0x0900_0004),
            (8, 0x0900_0008),
            (0xc, 0x0900_000c),
            (0x14, 0x0900_0014),
        ] {
            e.mem.set_u32(vtable + slot, double);
        }
        let kept = Rc::clone(&log);
        e.register_double(0x0900_0004, move |_, a| {
            kept.borrow_mut().push((4, a.to_vec()));
            Ret {
                eax: a[1] & 7,
                ..Ret::default()
            }
        });
        let kept = Rc::clone(&log);
        e.register_double(0x0900_0008, move |_, a| {
            kept.borrow_mut().push((8, a.to_vec()));
            Ret {
                eax: u32::from(a[1] == a[2]),
                ..Ret::default()
            }
        });
        let kept = Rc::clone(&log);
        e.register_double(0x0900_0014, move |e, a| {
            kept.borrow_mut().push((0x14, a.to_vec()));
            Ret {
                eax: e.mem.alloc(0x10),
                ..Ret::default()
            }
        });
        let kept = Rc::clone(&log);
        e.register_double(0x0900_000c, move |e, a| {
            kept.borrow_mut().push((0xc, a.to_vec()));
            e.mem.set_u32(a[1] + 4, a[2]);
            e.mem.set_u16(a[1] + 8, a[3] as u16);
            Ret::default()
        });
        let map = e.mem.alloc(0x10);
        e.mem.set_u32(map, vtable);
        let table = e.mem.alloc(0x20);
        e.mem.set_u32(map + 8, table);
        (map, log)
    }
    const TIMER_RESET: u32 = 0x0044_8e30;
    const ELEMENT_DESTRUCT: u32 = 0x00c9_05b0;
    const POSE_LOADER_RELEASE: u32 = 0x00e9_1fd0;
    const RIGID_BODY_CONTROLLER_DESTRUCT: u32 = 0x00cd_b6f0;
    #[test]
    fn bhk_ragdoll_controller_do_grab_ik() {
        Diff::new(entry!(
            0x00c7_51f0,
            service_ops::bhkragdollcontroller::bhk_ragdoll_controller_do_grab_ik(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (this, _log, _records) = grab_setup(e);
            let target = e.mem.alloc(0x100);
            put_floats(e, target + 0x8c, &[2.0, 4.0, 6.0]);
            set_entry(e, this + 0x1b0, target, 0.25, 0.0, [1, 0]);
            args![this, 0x1234u32].to_vec()
        })
        .goes_by_address(&[0x00c7_4ed0])
        .run()
        .assert_same();
    }

    #[test]
    fn converts_each_bone_transform_and_scales_its_point() {
        Diff::new(entry!(
            0x00c7_5b40,
            service_ops::bhkragdollcontroller::converts_each_bone_transform_and_scales_its_point(
                Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = CallLog::default();
            install_sqrt(e, &log);
            let this = e.mem.alloc(0x300);
            let source = e.mem.alloc(0xa0);
            let owner = e.mem.alloc(0x20);
            let skeleton = e.mem.alloc(0x40);
            let transforms = e.mem.alloc(0x60);
            let table = e.mem.alloc(0x10);
            let bones = [e.mem.alloc(0x80), e.mem.alloc(0x80)];
            e.mem.set_f32(source + 0x98, 2.0);
            e.mem.set_u32(this + 0x58, source);
            e.mem.set_u32(this + 0x2a4, owner);
            e.mem.set_u32(owner + 0xc, skeleton);
            e.mem.set_i32(skeleton + 0x1c, 2);
            e.mem.set_u32(this + 0x94, transforms);
            e.mem.set_u32(this + 0xa4, table);
            e.mem.set_u32(table, bones[0]);
            e.mem.set_u32(table + 4, bones[1]);
            e.mem.set_f32(transforms + 0x1c, 1.0);
            e.mem.set_f32(transforms + 0x4c, 1.0);
            let calls = Rc::new(RefCell::new(Vec::new()));
            let kept = Rc::clone(&calls);
            e.register_double(0x004f_0180, move |e, a| {
                let call = kept.borrow().len() as u32;
                kept.borrow_mut().push(a.to_vec());
                for word in 0..9 {
                    e.mem.set_u32(a[1] + 4 * word, 0x1000 * (call + 1) + word);
                }
                Ret::default()
            });
            e.register_double(POINT_COPY, |e, a| {
                put_floats(e, a[0], &[4.0, 6.0, 8.0]);
                Ret::default()
            });
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn allocates_resizes_or_moves_the_elements() {
        Diff::new(entry!(
            0x00c7_6180,
            service_ops::bhkragdollcontroller::allocates_resizes_or_moves_the_elements(
                Ptr, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = CallLog::default();
            let _moves = install_memmove(e);
            let array = array_setup(e, &log, 0x5000, 0x6000);
            args![array, 4u32, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_ragdoll_share_data_destruct() {
        Diff::new(entry!(
            0x00c7_6240,
            service_ops::bhkragdollcontroller::bhk_ragdoll_share_data_destruct(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = CallLog::default();
            for address in [0x00c9_05b0, 0x00a5_d3d0, MEMORY_DEALLOCATE] {
                recorder(e, &log, address, 0);
            }
            recorder(e, &log, 0x0900_0000, 0);
            let this = e.mem.alloc(0x40);
            let deleted = object_with_vtable(e, &[(0, 0x0900_0000)]);
            let holder_object = object_with_vtable(e, &[(0, 0x0900_0000)]);
            let block = e.mem.alloc(0x40);
            e.mem.set_u8(block + 0xf, 9);
            e.mem.set_u32(this + 8, 0x11);
            e.mem.set_u32(this + 0xc, deleted);
            e.mem.set_u32(this + 0x10, 0x22);
            e.mem.set_u32(this + 0x14, 0x33);
            e.mem.set_u32(block + 0x10, holder_object);
            e.mem.set_u32(this + 0x1c, block + 0x10);
            args![this].to_vec()
        })
        .goes_by_address(&[0x00c7_5100])
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_ragdoll_controller_get_sg_pose_local_space() {
        Diff::new(entry!(
            0x00c7_9680,
            service_ops::bhkragdollcontroller::bhk_ragdoll_controller_get_sg_pose_local_space(Ptr)
        ))
        .goes_by_address(&[0x00c7_4dd0, 0x00c6_6320, 0x00cd_a340, 0x00cd_b290])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = CallLog::default();
            install_ni2hk(e);
            set_pose_constants(e);
            recorder(e, &log, SYNC_MODEL_SPACE, 0);
            recorder(e, &log, MEMCPY, 0);
            let transforms = e.mem.alloc(0x80);
            let cell = e.mem.alloc(0x10);
            e.mem.set_u32(cell, transforms);
            recorder(e, &log, GET_SYNCED_POSE_LOCAL_SPACE, cell);
            let _products = install_set_mul(e);
            let pose = pose_setup(e, &[-1, 0], &[0, 1]);
            let _output = e.mem.u32(pose + 4);
            let local = e.mem.u32(pose + 0x10);
            put_floats(e, local, &[1.0, 2.0, 3.0, 0.0]);
            put_floats(e, local + 0x20, &[2.0, 2.0, 2.0, 1.0]);
            put_floats(e, local + 0x30, &[5.0, 5.0, 5.0, 0.0]);
            put_floats(e, local + 0x50, &[3.0, 3.0, 3.0, 1.0]);
            let body = body_setup(e, [2.0, 4.0, 6.0], 3.0);
            let this = pose_controller(e, pose, &[body], 2.0);
            let destination = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0x94, destination);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_ragdoll_controller_set_sg_pose_local_space() {
        Diff::new(entry!(
            0x00c7_9a50,
            service_ops::bhkragdollcontroller::bhk_ragdoll_controller_set_sg_pose_local_space(Ptr)
        ))
        .goes_by_address(&[0x00cd_a690, 0x00c7_4d50, 0x00c6_6320])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = CallLog::default();
            set_pose_constants(e);
            install_sqrt(e, &log);
            install_set_mul(e);
            recorder(e, &log, SYNC_LOCAL_SPACE, 0);
            e.register_double(0x004f_0180, |e, a| {
                for word in 0..9 {
                    e.mem.set_u32(a[1] + 4 * word, 0x100 + word);
                }
                Ret::default()
            });
            e.register_double(POINT_COPY, |e, a| {
                for word in 0..3 {
                    let value = e.mem.u32(a[1] + 4 * word);
                    e.mem.set_u32(a[0] + 4 * word, value);
                }
                Ret::default()
            });
            let pose = pose_setup(e, &[-1, 0], &[1, 1]);
            let _output = e.mem.u32(pose + 4);
            let local = e.mem.u32(pose + 0x10);
            put_floats(e, local, &[1.0, 2.0, 3.0, 0.0]);
            put_floats(e, local + 0x20, &[2.0, 2.0, 2.0, 1.0]);
            put_floats(e, local + 0x30, &[5.0, 5.0, 5.0, 0.0]);
            put_floats(e, local + 0x50, &[3.0, 3.0, 3.0, 1.0]);
            let bodies = [body_setup(e, [0.0; 3], 1.0), body_setup(e, [0.0; 3], 1.0)];
            let record = e.mem.alloc(0x40);
            recorder(e, &log, 0x0900_003c, record);
            let object = object_with_vtable(e, &[(0x3c, 0x0900_003c)]);
            e.mem.set_u32(bodies[0] + 0x1c, object);
            let this = pose_controller(e, pose, &bodies, 2.0);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_ragdoll_powered_constraint_controller_drive_to_pose() {
        Diff::new(entry!(0x00c7_a410, service_ops::bhkragdollcontroller::bhk_ragdoll_powered_constraint_controller_drive_to_pose(u32, u32))).goes_by_address(&[0x00c6_6320,0x00c7_4b70,0x00cb_2d90]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let log = CallLog::default();
        for address in [0x00cb_26e0, 0x00c6_6320, 0x00cb_2d90, 0x00cd_f230] {
            recorder(e, &log, address, 0);
        }
        let axes = Rc::new(RefCell::new(Vec::new()));
        e.register_double(0x00cb_2ca0, {
            let kept = Rc::clone(&log);
            let axes = Rc::clone(&axes);
            move |e, a| {
                kept.borrow_mut().push((0x00cb_2ca0, a.to_vec()));
                axes.borrow_mut().push(floats(e, a[1], 4));
                e.mem.set_f32(a[3], 0.75);
                Ret::default()
            }
        });
        let (controller, _, datas) = motor_setup(e, &log, &[2, 7]);
        let pose = e.mem.alloc(0x100);
        e.mem.set_u32(datas[0] + 0xac, 0x7f80_0001);
args![controller, pose].to_vec()
}).run().assert_same();
    }

    #[test]
    fn bhk_ragdoll_controller_init_pose_matching() {
        Diff::new(entry!(
            0x00c7_b1f0,
            service_ops::bhkragdollcontroller::bhk_ragdoll_controller_init_pose_matching(
                Ptr, u32, u16, u16, u16
            )
        ))
        .goes_by_address(&[
            0x00cd_d390,
            0x00c7_5850,
            0x00c8_5750,
            0x00ce_14b0,
            0x00cd_dcf0,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = CallLog::default();
            let (this, _skeleton, _candidates, _snapshots) = pose_matching_setup(e, &log);
            let cursor = e.mem.alloc(0x400);
            let (_router, _allocator) = install_router(e, &log, cursor);
            e.mem.set_u32(0x0101_1d78, 0);
            e.mem.set_u32(0x0101_2068, 1.0f32.to_bits());
            args![this, 0x6000u32, 0xffffu32, 4u32, 0xffffu32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn records_the_node_and_the_children_that_have_a_collision_object() {
        Diff::new(entry!(0x00c7_b4f0, service_ops::bhkragdollcontroller::records_the_node_and_the_children_that_have_a_collision_object(Ptr, u32, u32, u32))).goes_by_address(&[0x00c7_4dd0,0x00c7_4990,0x00c7_4910,0x00c8_02d0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let log = CallLog::default();
        install_ni2hk(e);
        let (map, _) = hash_map(e);
        let this = e.mem.alloc(0x300);
        let world = e.mem.alloc(0x100);
        e.mem.set_f32(world + 0x98, 3.0);
        e.mem.set_u32(this + 0x58, world);
        let records = e.mem.alloc(0x20);
        let record_data = e.mem.alloc(0x40);
        e.mem.set_u32(records + 4, record_data);
        e.mem.set_u16(records + 8, 123);
        let node_data = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0xa4, node_data);
        let count = Rc::new(std::cell::Cell::new(0u32));
        let kept = Rc::clone(&count);
        e.register_double(ARRAY_APPEND, move |_, _| {
            kept.set(kept.get() + 1);
            Ret {
                eax: kept.get() - 1,
                ..Ret::default()
            }
        });
        let kept = Rc::new(std::cell::Cell::new(0u32));
        let counter = Rc::clone(&kept);
        e.register_double(NODE_ARRAY_APPEND, move |_, _| {
            counter.set(counter.get() + 1);
            Ret {
                eax: counter.get() - 1,
                ..Ret::default()
            }
        });
        e.register_double(MAP_LOOKUP, |e, a| {
            if a[1] == 9 {
                e.mem.set_u32(a[2], 5);
            }
            Ret::default()
        });
        e.register_double(MEMORY_ALLOCATE, |e, _| Ret {
            eax: ((e.mem.alloc(0x90) + 0xf) & !0xf) + 3,
            ..Ret::default()
        });
        recorder(e, &log, 0x0900_c001, 0);
        let leaf_vtable = [(0xc, 0x0900_c001)];
        let children: Vec<u32> = (0..3)
            .map(|_| object_with_vtable(e, &leaf_vtable))
            .collect();
        let walked = children[0];
        let skipped = children[1];
        let plain_type = e.mem.alloc(0x10);
        let skipped_type = e.mem.alloc(0x10);
        e.mem.set_u32(skipped_type + 4, SKIPPED_TYPE);
        let walked_collision = collision_object(e, 0x0900_c100, plain_type);
        let skipped_collision = collision_object(e, 0x0900_c200, skipped_type);
        e.register_double(FIND_NEXT_COLLISION_OBJECT, move |_, a| Ret {
            eax: match a[0] {
                x if x == walked => walked_collision,
                x if x == skipped => skipped_collision,
                _ => 0,
            },
            ..Ret::default()
        });
        let group = e.mem.alloc(0x100);
        let table = e.mem.alloc(0x10);
        for (index, child) in children.iter().enumerate() {
            e.mem.set_u32(table + 4 * index as u32, *child);
        }
        e.mem.set_u32(group + 0xa0, table);
        e.mem.set_u16(group + 0xa6, 3);
        recorder(e, &log, 0x0900_c002, group);
        let node = object_with_vtable(e, &[(0xc, 0x0900_c002)]);
        e.mem.set_u32(node + 8, 0x77);
        e.mem.set_u32(node + 0x18, 9);
        put_floats(e, node + 0x58, &[2.0, 4.0, 6.0]);
        for child in &children {
            e.mem.set_u32(child + 0x18, 10);
            put_floats(e, child + 0x58, &[2.0, 4.0, 6.0]);
        }
args![this, node, records, map].to_vec()
}).run().assert_same();
    }

    #[test]
    fn bhk_ragdoll_controller_set_ragdoll_feedback_active() {
        Diff::new(entry!(
            0x00c7_b6a0,
            service_ops::bhkragdollcontroller::bhk_ragdoll_controller_set_ragdoll_feedback_active(
                Ptr, u8
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = CallLog::default();
            recorder(e, &log, TIMER_RESET, 0);
            let this = e.mem.alloc(0x300);
            args![this, 1u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn destroys_the_members_in_order() {
        Diff::new(entry!(
            0x00c7_d900,
            service_ops::bhkragdollcontroller::destroys_the_members_in_order(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c7_c030])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = CallLog::default();
            let (_, _allocator) = install_router(e, &log, 0);
            for double in [
                ELEMENT_DESTRUCT,
                RIGID_BODY_CONTROLLER_DESTRUCT,
                POSE_LOADER_RELEASE,
                0x0900_0b01,
            ] {
                recorder(e, &log, double, 0);
            }
            recorder(e, &log, INTERLOCKED_DECREMENT, 1);
            e.mem.set_u32(0x0107_1af4, 0x0900_0b01);
            let this = e.mem.alloc(0x300);
            let table = e.mem.alloc(0x1a0);
            let elements = [e.mem.alloc(0x10), e.mem.alloc(0x10)];
            e.mem.set_u32(table, elements[0]);
            e.mem.set_u32(table + 0xd0, elements[1]);
            e.mem.set_u32(this + 0x22c, table);
            e.mem.set_u32(this + 0x230, 2);
            e.mem.set_u32(this + 0x234, 3);
            let rigid_bodies = e.mem.alloc(0x80);
            e.mem.set_u32(this + 0x4c, rigid_bodies);
            let list = e.mem.alloc(0x80);
            e.mem.set_u32(this + 0x48, list);
            let mut empties = Vec::new();
            for field in [0x54, 0x88] {
                let object = e.mem.alloc(0x40);
                for flags in [0xc, 0x18, 0x24, 0x34] {
                    e.mem.set_u32(object + flags, 0x8000_0000);
                }
                e.mem.set_u32(this + field, object);
                empties.push(object);
            }
            let candidates = e.mem.alloc(0x20);
            e.mem.set_u32(candidates + 4, 2);
            e.register_double(POSE_LOADER_LOAD, move |e, a| {
                e.mem.set_u32(a[2], candidates);
                Ret::default()
            });
            e.mem.set_u32(this + 0x24c, 0x6000);
            let owner = e.mem.alloc(0x20);
            e.mem.set_u32(owner + 4, 2);
            e.mem.set_u32(this + 0x2a4, owner);
            e.mem.set_u32(this + 0x2a0, 0x6100);
            let matching = e.mem.alloc(0x20);
            e.mem.set_u32(matching, 0x9000);
            e.mem.set_u32(matching + 4, 5);
            e.mem.set_u32(matching + 8, 2);
            e.mem.set_u32(this + 0x248, matching);
            e.mem.set_u32(this + 0xa4, 0x7000);
            e.mem.set_u32(this + 0xa8, 4);
            e.mem.set_u32(this + 0xac, 4);
            e.mem.set_u32(this + 0x94, 0xe000);
            e.mem.set_u32(this + 0x98, 1);
            e.mem.set_u32(this + 0x9c, 2);
            let reference = e.mem.alloc(0x20);
            e.mem.set_u32(this + 0x84, reference);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkvector4 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{service_ops, HAVOK};
    fn store(e: &mut Engine, addr: u32, v: Lanes) {
        for (lane, value) in v.iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, *value);
        }
    }
    type Lanes = [f32; 4];
    #[test]
    fn hk_vector4_is_ok3() {
        Diff::new(entry!(0x00c7_f4e0, service_ops::hkvector4::hk_vector4_is_ok3(Ptr, Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let vector = e.mem.alloc(0x10);
                store(e, vector, [1.0, 2.0, 3.0, f32::NAN]);
                let out = e.mem.alloc(4);
                args![vector, out].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn is_ok3_and_the_four_lane_form_differ_in_the_last_lane() {
        Diff::new(entry!(0x00c7_f500, service_ops::hkvector4::is_ok3_and_the_four_lane_form_differ_in_the_last_lane(Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let vector = e.mem.alloc(0x10);
        store(e, vector, [1.0, 2.0, 3.0, f32::NAN]);
        let out = e.mem.alloc(4);
        assert_eq!(e.call(0x00c7_f4e0, &args![vector, out]).u32(), out);
        assert_eq!(e.mem.u8(out), 1);
args![vector, out].to_vec()
}).run().assert_same();
    }
}

mod bhkutilfunctions {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{service_ops, HAVOK};
    fn array(e: &mut Engine) -> u32 {
        e.register(ALLOC_D, |e, _| ret(e.mem.alloc(0x400)));
        quiet(e, &[FREE_D]);
        answer(e, REALLOC_D, 0x00c0_ffee);
        object(e, &[(4, ALLOC_D), (8, FREE_D), (0xc, REALLOC_D)])
    }
    const ALLOC_D: u32 = 0x0900_0100;
    const FREE_D: u32 = 0x0900_0104;
    const REALLOC_D: u32 = 0x0900_0108;
    fn answer(e: &mut Engine, addr: u32, value: u32) {
        e.register_double(addr, move |_, _| ret(value));
    }
    fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x200);
        for (offset, target) in slots {
            e.mem.set_u32(vtable + offset, *target);
        }
        let object = e.mem.alloc(0x200);
        e.mem.set_u32(object, vtable);
        object
    }
    fn quiet(e: &mut Engine, addrs: &[u32]) {
        for addr in addrs {
            e.register(*addr, |_, _| Ret::default());
        }
    }
    fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    const OWNER_D: u32 = 0x0900_0400;
    const CAST: u32 = 0x0065_3290;
    const CAST_CDECL: u32 = 0x0065_3270;
    const CAST_TEST: u32 = 0x0043_b300;
    const QUERY_SHAPE: u32 = 0x004a_e6a0;
    const RAY_CAST: u32 = 0x00ca_b3c0;
    const TYPE_CONSTRAINT: u32 = 0x0126_818c;
    const TYPE_ENTITY_HOLDER: u32 = 0x0126_81c0;
    const TYPE_HOLDER: u32 = 0x0120_43f8;
    const TYPE_RAY_SHAPE: u32 = 0x0126_832c;
    fn node(e: &mut Engine) -> u32 {
        e.register(CHILDREN_D, |e, a| ret(e.mem.u32(a[0] + 0x60)));
        object(e, &[(0xc, CHILDREN_D)])
    }
    fn ray(e: &mut Engine, distance: f32, tag: u32) -> u32 {
        let block = e.mem.alloc(0x10);
        e.mem.set_u32(block, distance.to_bits());
        e.mem.set_u32(block + 4, tag);
        block
    }
    fn ray_scene(e: &mut Engine, filter: u32) -> (u32, u32, u32, u32) {
        install_cast(e);
        e.register(FILL_D, |e, a| {
            e.mem.write(a[1], &[0xab; 64]);
            Ret::default()
        });
        answer(e, QUERY_SHAPE, 0x5000);
        e.register(CAST_CDECL, |_, a| {
            ret(if a[0] == TYPE_RAY_SHAPE { 0x6000 } else { 0 })
        });
        e.register(RAY_CAST, |e, a| {
            let distance = e.mem.u32(a[1]);
            let tag = e.mem.u32(a[1] + 4);
            e.mem.set_u32(a[3] + 0x1c, distance);
            e.mem.set_u32(a[3], tag);
            ret(1)
        });
        let node = node(e);
        let (holder, wrapper, body) = collision(e, node, filter, &[(0xf4, FILL_D)]);
        (node, holder, wrapper, body)
    }
    const CHILDREN_D: u32 = 0x0900_0200;
    const FILL_D: u32 = 0x0900_0300;
    fn collision(e: &mut Engine, node: u32, filter: u32, slots: &[(u32, u32)]) -> (u32, u32, u32) {
        let tracker = e.mem.alloc(0x40);
        let holder = e.mem.alloc(0x40);
        let wrapper = object(e, slots);
        let body = e.mem.alloc(0x400);
        e.mem.set_u32(node + 0x1c, tracker);
        e.mem.set_u32(tracker + 8, holder);
        e.mem.set_u32(holder + 0x10, wrapper);
        e.mem.set_u32(wrapper + 8, body);
        e.mem.set_u32(body + 0x2c, filter);
        (holder, wrapper, body)
    }
    fn install_cast(e: &mut Engine) {
        e.register(CAST, |e, a| match a[1] {
            TYPE_HOLDER | TYPE_ENTITY_HOLDER => ret(e.mem.u32(a[0] + 8)),
            TYPE_CONSTRAINT => ret(a[0]),
            _ => ret(0),
        });
    }
    const ENABLE_CONSTRAINT: u32 = 0x00ce_0020;
    const RTTI_D: u32 = 0x0900_0500;
    const SET_ID_D: u32 = 0x0900_050c;
    fn body_object(e: &mut Engine, id: u32) -> u32 {
        let holder = e.mem.alloc(0x400);
        e.mem.set_u32(holder + 0x350, id);
        let body = object(e, &[(0x94, HOLDER_D), (0xf4, TRANSFORM_D)]);
        e.mem.set_u32(body + 0x50, holder);
        e.mem.set_u32(body + 8, id + 0x1000);
        body
    }
    fn constrained_node(e: &mut Engine, items: &[u32]) -> (u32, u32) {
        install_cast(e);
        let root = node(e);
        let (_, wrapper, _) = collision(e, root, 0, &[]);
        constraint_list(e, wrapper, items);
        (root, wrapper)
    }
    fn constraint_doubles(e: &mut Engine) {
        e.register(RTTI_D, |e, a| ret(e.mem.u32(a[0] + 0x44)));
        e.register(BODY_D, |e, a| ret(e.mem.u32(a[0] + 0x48)));
        e.register(BODY2_D, |e, a| ret(e.mem.u32(a[0] + 0x4c)));
        e.register(HOLDER_D, |e, a| ret(e.mem.u32(a[0] + 0x50)));
        e.register(KIND_D, |e, a| ret(e.mem.u32(a[0] + 0x40)));
        quiet(e, &[TRANSFORM_D, DELETE_D]);
    }
    fn constraint_object(e: &mut Engine, data: u32, owner: u32, first: u32, second: u32) -> u32 {
        let chain = e.mem.alloc(8);
        e.mem.set_u32(chain + 4, TYPE_CONSTRAINT);
        let havok = e.mem.alloc(0x40);
        e.mem.set_u32(havok + 0xc, data);
        e.mem.set_u32(havok + 8, owner);
        let item = object(
            e,
            &[
                (4, DELETE_D),
                (8, RTTI_D),
                (0x9c, SET_ID_D),
                (0xcc, BODY_D),
                (0xd0, BODY2_D),
            ],
        );
        e.mem.set_u32(item + 8, havok);
        e.mem.set_u32(item + 0x44, chain);
        e.mem.set_u32(item + 0x48, first);
        e.mem.set_u32(item + 0x4c, second);
        item
    }
    fn data_object(e: &mut Engine, kind: u32, pivot_a: [f32; 4], pivot_b: [f32; 4]) -> u32 {
        let data = object(e, &[(0x20, KIND_D)]);
        e.mem.set_u32(data + 0x40, kind);
        put_vector(e, data + 0x50, pivot_a);
        put_vector(e, data + 0x90, pivot_b);
        data
    }
    fn link_to(e: &mut Engine, body: u32) -> u32 {
        let link = e.mem.alloc(0x20);
        e.mem.set_u32(link + 0xc, body);
        link
    }
    const BODY2_D: u32 = 0x0900_0508;
    const BODY_D: u32 = 0x0900_0504;
    const DELETE_D: u32 = 0x0900_0518;
    const HOLDER_D: u32 = 0x0900_0510;
    const KIND_D: u32 = 0x0900_010c;
    const TRANSFORM_D: u32 = 0x0900_0514;
    fn chain(e: &mut Engine, entries: &[u32]) -> u32 {
        let block = e.mem.alloc(0x200);
        let table = e.mem.alloc(0x100 * 0x30);
        for (index, entry) in entries.iter().enumerate() {
            e.mem.set_u32(table + 0x30 * index as u32, *entry);
        }
        e.mem.set_u32(block + 0xac, table);
        e.mem.set_u16(block + 0xb0, entries.len() as u16);
        block
    }
    fn constraint_list(e: &mut Engine, wrapper: u32, items: &[u32]) -> u32 {
        let mut cell = wrapper + 0x14;
        for (index, item) in items.iter().enumerate() {
            e.mem.set_u32(cell, *item);
            if index + 1 < items.len() {
                let next = e.mem.alloc(8);
                e.mem.set_u32(cell + 4, next);
                cell = next;
            }
        }
        wrapper + 0x14
    }
    fn put_vector(e: &mut Engine, at: u32, lanes: [f32; 4]) {
        for (index, lane) in lanes.iter().enumerate() {
            e.mem.set_u32(at + 4 * index as u32, lane.to_bits());
        }
    }
    const ARRAY_GROW: u32 = 0x00c9_0940;
    fn growing_array(e: &mut Engine) {
        e.register(ARRAY_GROW, |e, a| {
            let array = a[1];
            let old = e.mem.u32(array);
            let count = e.mem.u32(array + 4);
            let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
            let fresh = e.mem.alloc(0x100);
            if count != 0 {
                let kept = e.mem.bytes(old, count * 4);
                e.mem.write(fresh, &kept);
            }
            e.mem.set_u32(array, fresh);
            e.mem.set_u32(array + 8, capacity + a[2]);
            Ret::default()
        });
    }
    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const CINFO_CREATE_DATA: u32 = 0x00cc_5ae0;
    const CINFO_SET_DATA: u32 = 0x00c8_9ac0;
    const CONSTRAINT_INIT: u32 = 0x00c8_9dd0;
    const DISABLE_CONSTRAINT: u32 = 0x00cd_ff60;
    const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
    const LIST_ASSIGN: u32 = 0x006e_5cc0;
    const REF_OBJECT_CONSTRUCT: u32 = 0x00c8_7c30;
    const RELEASE_SLOT: u32 = 0x0045_cec0;
    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;
    const VTABLE_STIFF_SPRING: u32 = 0x010c_52bc;
    fn mark_scope(e: &mut Engine) {
        let word = e.tls() + 0x2b4;
        e.mem.set_u32(word, 0x77);
    }
    fn replacement_scene(
        e: &mut Engine,
        kind: u32,
        pivots: ([f32; 4], [f32; 4]),
    ) -> (u32, u32, u32, u32, u32) {
        replacement_doubles(e);
        let first = body_object(e, 0x11);
        let second = body_object(e, 0x22);
        let links = (link_to(e, first), link_to(e, second));
        let data = data_object(e, kind, pivots.0, pivots.1);
        let item = constraint_object(e, data, 0, links.0, links.1);
        let (root, _) = constrained_node(e, &[item]);
        let created = e.mem.alloc(0x40);
        answer(e, ALLOCATE, created);
        (root, item, first, second, created)
    }
    fn replacement_doubles(e: &mut Engine) {
        constraint_doubles(e);
        quiet(
            e,
            &[
                REF_OBJECT_CONSTRUCT,
                RELEASE_SLOT,
                DISABLE_CONSTRAINT,
                SET_ID_D,
                IMPORT_INTERLOCKED_INCREMENT,
            ],
        );
        e.register(CINFO_SET_DATA, |e, a| {
            let cinfo = e.mem.bytes(a[0], 0x14);
            e.mem.write(SAVED + 0x10, &cinfo);
            Ret::default()
        });
        e.register(CINFO_CREATE_DATA, |e, a| {
            let spring = e.mem.alloc(0x100);
            e.mem.set_u32(a[0] + 4, spring);
            e.mem.set_u32(SAVED, spring);
            Ret::default()
        });
        e.register(SET_TRANSFORMED_POS, |e, a| {
            let pivot = e.mem.bytes(a[2], 16);
            e.mem.write(a[0], &pivot);
            Ret::default()
        });
        e.register(CONSTRAINT_INIT, |e, a| {
            let vtable = e.mem.alloc(0x100);
            e.mem.set_u32(vtable + 0x20, KIND_D);
            let data = e.mem.alloc(0x100);
            e.mem.set_u32(data, vtable);
            e.mem.set_u32(data + 0x40, 3);
            let havok = e.mem.alloc(0x40);
            e.mem.set_u32(havok + 0xc, data);
            e.mem.set_u32(a[0] + 8, havok);
            Ret::default()
        });
        adding_doubles(e);
        let mut slots = vec![0; SPRING_SLOTS];
        slots[0x9c / 4] = SET_ID_D;
        e.put_vtable(VTABLE_STIFF_SPRING, &slots);
    }
    const SAVED: u32 = 0x0126_7f00;
    const SPRING_SLOTS: usize = 0x28;
    fn adding_doubles(e: &mut Engine) {
        e.register(POOL_ALLOCATE, |e, _| ret(e.mem.alloc(8)));
        quiet(e, &[IMPORT_INTERLOCKED_INCREMENT]);
        e.register(LIST_ASSIGN, |e, a| {
            let item = e.mem.u32(a[1]);
            e.mem.set_u32(a[0], item);
            Ret::default()
        });
    }
    pub(crate) const ALLOCATE: u32 = 0x00aa_13e0;
    pub(crate) const POOL_ALLOCATE: u32 = 0x00aa_3e40;
    #[test]
    fn array_room_grows_an_empty_full_and_nearly_full_array() {
        Diff::new(entry!(0x00c7_fc60, service_ops::bhkutilfunctions::array_room_grows_an_empty_full_and_nearly_full_array(Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0101_2000, 0x1000);
        e.map(0x0101_7000, 0x2000);
        e.map(0x0126_7000, 0x2000);


        let this = array(e);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn owner_slot_gets_the_objects_fourth_word() {
        Diff::new(entry!(0x00c8_0020, service_ops::bhkutilfunctions::owner_slot_gets_the_objects_fourth_word(Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0101_2000, 0x1000);
        e.map(0x0101_7000, 0x2000);
        e.map(0x0126_7000, 0x2000);


        e.register(OWNER_D, |_, a| ret(a[1] + 0x1000));
        let owner = object(e, &[(0xe0, OWNER_D)]);
        let inner = e.mem.alloc(0x40);
        e.mem.set_u32(inner + 0xc, 9);
        e.mem.set_u32(inner + 8, owner);
        let target = e.mem.alloc(0x40);
        e.mem.set_u32(target, inner);
        e.mem.set_u32(target + 4, 0x33);
args![target].to_vec()
}).run().assert_same();
    }

    #[test]
    fn nearest_hit_wrapper_is_answered_by_the_wrapper_function() {
        Diff::new(entry!(0x00c8_06b0, service_ops::bhkutilfunctions::nearest_hit_wrapper_is_answered_by_the_wrapper_function(Ptr, u32, u32) -> u32)).family_with_doubles(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0101_2000, 0x1000);
        e.map(0x0101_7000, 0x2000);
        e.map(0x0126_7000, 0x2000);


        let (node, _, _wrapper, _) = ray_scene(e, 0x208);
        answer(e, CAST_TEST, 0);
        let probe = ray(e, 3.0, 9);
args![node, probe, 0u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn constraint_enabling_leaves_owned_and_other_constraints_alone() {
        Diff::new(entry!(0x00c8_0700, service_ops::bhkutilfunctions::constraint_enabling_leaves_owned_and_other_constraints_alone(Ptr))).family_with_doubles(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0101_2000, 0x1000);
        e.map(0x0101_7000, 0x2000);
        e.map(0x0126_7000, 0x2000);


        constraint_doubles(e);
        quiet(e, &[SET_ID_D, ENABLE_CONSTRAINT]);
        let body = body_object(e, 0x55);
        let link = link_to(e, body);

        let data = data_object(e, 2, [0.0; 4], [0.0; 4]);
        let owned = constraint_object(e, data, 0x5555, link, 0);

        let other_data = data_object(e, 3, [0.0; 4], [0.0; 4]);
        let other = constraint_object(e, other_data, 0, link, 0);

        let plain = object(e, &[(8, RTTI_D)]);
        let (root, _) = constrained_node(e, &[plain, owned, other]);
args![root].to_vec()
}).run().assert_same();
    }

    #[test]
    fn chain_end_gathering_appends_the_answer_for_the_node() {
        Diff::new(entry!(
            0x00c8_09e0,
            service_ops::bhkutilfunctions::chain_end_gathering_appends_the_answer_for_the_node(
                Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00c7_fb50, 0x00c8_5750, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0101_2000, 0x1000);
            e.map(0x0101_7000, 0x2000);
            e.map(0x0126_7000, 0x2000);

            growing_array(e);
            let router = e.mem.alloc(0x40);
            answer(e, MEMORY_ROUTER, router);
            let last = chain(e, &[]);
            let array = e.mem.alloc(0x10);
            args![last, array].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_util_functions_replace_constraints() {
        Diff::new(entry!(
            0x00c8_0ce0,
            service_ops::bhkutilfunctions::bhk_util_functions_replace_constraints(Ptr, u32)
        ))
        .goes_by_address(&[0x00cc_5ae0, 0x00c7_f640, 0x00c7_f9e0, 0x00c8_0aa0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0101_2000, 0x1000);
            e.map(0x0101_7000, 0x2000);
            e.map(0x0126_7000, 0x2000);

            mark_scope(e);
            let pivots = ([4.0, 0.0, 0.0, 1.0], [1.0, 0.0, 4.0, 1.0]);
            let (root, _item, _first, _second, _created) = replacement_scene(e, 2, pivots);
            args![root, 8u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpmotion {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{service_ops, HAVOK};

    #[test]
    fn hkp_motion_get_motion_state_and_velocities_and_deactivation_type() {
        Diff::new(entry!(0x00c8_6610, service_ops::hkpmotion::hkp_motion_get_motion_state_and_velocities_and_deactivation_type(Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let this = e.mem.alloc(0x130);
        let other = e.mem.alloc(0x130);
        for offset in (0x10..0xc0).step_by(4) {
            e.mem.set_u32(this + offset, 0x2000 + offset);
        }
        for offset in (0xd0..0xf0).step_by(4) {
            e.mem.set_u32(this + offset, 0x3000 + offset);
        }
        e.mem.set_u8(this + 9, 7);
        e.mem.set_u32(other + 0xcc, 0x55);
args![this, other].to_vec()
}).run().assert_same();
    }
}

mod bhkmousespringaction {
    const SCOPE_WORD: u32 = 0x02b4;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{service_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const CINFO_CONSTRUCT: u32 = 0x004b_4f40;
    const COPY_VECTOR: u32 = 0x004b_4db0;
    const UNARY_COPY_CINFO: u32 = 0x00c8_67d0;
    pub(crate) type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    pub(crate) fn record(e: &mut Engine, addr: u32, eax: u32, log: &Calls) {
        let log = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            log.borrow_mut().push((addr, a.to_vec()));
            ret(eax)
        });
    }
    pub(crate) fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    pub(crate) const POOL_ALLOCATE: u32 = 0x00aa_3e40;
    const DEFAULT_FLOATS: [u32; 4] = [0x0101_6248, 0x0101_7870, 0x0101_b2d0, 0x0101_ffc0];
    const MOUSE_SPRING_RTTI: u32 = 0x0126_812c;
    const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
    const UNARY_GET_VIEWER_STRINGS: u32 = 0x00c8_6b80;
    const VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
    pub(crate) const FREE_TARGET: u32 = 0x0900_0010;
    const STRINGS_GROW: u32 = 0x0096_ad30;
    const STRINGS_SET_AT: u32 = 0x0096_ae90;
    #[test]
    fn bhk_mouse_spring_action_create_cinfo() {
        Diff::new(entry!(0x00c8_7100, service_ops::bhkmousespringaction::bhk_mouse_spring_action_create_cinfo(Ptr, Ptr) -> u32)).family_with_doubles(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let base = e.mem.alloc(0x70);
        let block = base + 4;
        let log: Calls = Rc::default();
        record(e, POOL_ALLOCATE, block, &log);
        record(e, UNARY_COPY_CINFO, 0, &log);
        record(e, COPY_VECTOR, 0, &log);
        let constructed = Rc::clone(&log);
        e.register_double(CINFO_CONSTRUCT, move |_, a| {
            constructed.borrow_mut().push((CINFO_CONSTRUCT, a.to_vec()));
            ret(a[0])
        });
        let this = e.mem.alloc(0x10);
        let created = e.mem.alloc(4);
        let word = e.tls() + 0x2b4;
        e.mem.set_u32(word, 0x77);
args![this, created].to_vec()
}).run().assert_same();
    }

    #[test]
    fn bhk_mouse_spring_action_get_viewer_strings() {
        Diff::new(entry!(
            0x00c8_73d0,
            service_ops::bhkmousespringaction::bhk_mouse_spring_action_get_viewer_strings(Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_6d20])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let block = e.mem.alloc(0x100);
            let heap = e.mem.alloc(0x10);
            let table = e.mem.alloc(0x20);
            e.mem.set_u32(heap, table);
            e.mem.set_u32(table + 4, 0x0900_0004);
            e.mem.set_u32(table + 0x10, FREE_TARGET);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
            e.register_double(0x0900_0004, move |_, a| {
                assert_eq!(a[0], heap);
                ret(block)
            });
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x77);
            let (_word, _) = (word, block);
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(MOUSE_SPRING_RTTI, 0x1234u32);
            e.set_global(DEFAULT_FLOATS[0], 0.5f32);
            e.set_global(DEFAULT_FLOATS[1], 0.25f32);
            e.set_global(DEFAULT_FLOATS[2], 250.0f32);
            e.set_global(DEFAULT_FLOATS[3], 0.75f32);
            let log: Calls = Rc::default();
            record(e, UNARY_GET_VIEWER_STRINGS, 0, &log);
            record(e, NI_GET_VIEWER_STRING, 0x3000, &log);
            record(e, STRINGS_GROW, 0, &log);
            record(e, UNARY_COPY_CINFO, 0, &log);
            record(e, COPY_VECTOR, 0, &log);
            let floats: Rc<RefCell<Vec<(u32, u32)>>> = Rc::default();
            let named = Rc::clone(&floats);
            e.register_double(VIEWER_STRING_FLOAT, move |_, a| {
                named.borrow_mut().push((a[0], a[1]));
                ret(0x3000 + named.borrow().len() as u32)
            });
            let pushed: Rc<RefCell<Vec<(u32, u32)>>> = Rc::default();
            let stored = Rc::clone(&pushed);
            e.register_double(STRINGS_SET_AT, move |e, a| {
                let text = e.mem.u32(a[2]);
                stored.borrow_mut().push((a[1], text));
                let size = e.mem.u16(a[0] + 0xa);
                e.mem.set_u16(a[0] + 0xa, size + 1);
                Ret::default()
            });

            let this = e.mem.alloc(0x10);
            let strings = e.mem.alloc(0x10);
            e.mem.set_u16(strings + 8, 16);
            args![this, strings].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod weaponobject {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    const FIND_NEXT_COLLISION_OBJECT: u32 = 0x00c8_02d0;
    const HAVOK_TO_NI_TRANSFORM: u32 = 0x0062_4ad0;
    const LOCK_ACQUIRE: u32 = 0x0040_fbf0;
    const LOCK_COUNT: u32 = 0x0126_7b84;
    const LOCK_OBJECT: u32 = 0x0126_7b80;
    const MAKE_IDENTITY: u32 = 0x00a8_6bf0;
    const POINT_TO_HAVOK: u32 = 0x004a_3e00;
    const QUATERNION_FROM_ROTATION: u32 = 0x00a6_df40;
    const RTTI_CAST: u32 = 0x0065_3290;
    const SCALE_VECTOR: u32 = 0x0056_11c0;
    const TRANSFORM_MULTIPLY: u32 = 0x0062_c250;
    const RECORD: u32 = 0x0900_1000;
    const SLOT_BASE: u32 = 0x0900_0000;
    fn answer_word(e: &Engine, address: u32) -> Ret {
        ret(e.mem.u32(address))
    }
    fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }
    fn object_with_slots(e: &mut Engine, size: u32, slots: &[u32]) -> u32 {
        let object = e.mem.alloc(size);
        let vtable = e.mem.alloc(0x100);
        e.mem.set_u32(object, vtable);
        for &slot in slots {
            with_slot(e, object, slot);
        }
        object
    }
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    fn with_slot(e: &mut Engine, object: u32, slot: u32) {
        let vtable = e.mem.u32(object);
        e.mem.set_u32(vtable + slot, SLOT_BASE + slot);
        e.register(SLOT_BASE + slot, nothing);
    }
    const BLEND_DESTRUCT: u32 = 0x00c8_1550;
    #[test]
    fn weapon_object_update_rigid_body_transforms() {
        Diff::new(entry!(
            0x00c8_8520,
            service_ops::weaponobject::weapon_object_update_rigid_body_transforms(u32, u32)
        ))
        .goes_by_address(&[0x00c8_02d0, 0x00c8_84c0, 0x0056_11c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(FIND_NEXT_COLLISION_OBJECT, |e, a| {
                answer_word(e, a[0] + 0x30)
            });
            e.register(RTTI_CAST, |_, a| ret(a[0]));
            e.register(HAVOK_TO_NI_TRANSFORM, nothing);
            e.register(TRANSFORM_MULTIPLY, |e, a| {
                let scale = e.mem.u32(a[0] + 0x30);
                e.mem.set_u32(RECORD + 0x10, scale);
                ret(a[1])
            });
            e.register(MAKE_IDENTITY, nothing);
            e.register(QUATERNION_FROM_ROTATION, |e, a| {
                for (lane, value) in [1.0f32, 2.0, 3.0, 4.0].into_iter().enumerate() {
                    e.mem.set_f32(a[0] + 4 * lane as u32, value);
                }
                Ret::default()
            });
            e.register(POINT_TO_HAVOK, nothing);
            e.register(SCALE_VECTOR, nothing);
            e.register(LOCK_ACQUIRE, nothing);
            e.map(RECORD, 0x40);
            e.map(LOCK_OBJECT, 8);
            e.mem.set_u32(LOCK_OBJECT, 0x77);
            e.mem.set_u32(LOCK_COUNT, 2);
            let body = object_with_slots(e, 0x100, &[0xe8]);
            e.register(SLOT_BASE + 0xe8, |e, a| {
                for lane in 0..4 {
                    let value = e.mem.u32(a[2] + 4 * lane);
                    e.mem.set_u32(RECORD + 4 * lane, value);
                }
                Ret::default()
            });
            let source_body = object_with_slots(e, 0x100, &[0xf4]);
            let collision = e.mem.alloc(0x20);
            let target = e.mem.alloc(0x80);
            let node = e.mem.alloc(0x80);
            let root = e.mem.alloc(0xa0);
            let field = e.mem.alloc(0x20);
            let parent = e.mem.alloc(0x20);
            e.mem.set_u32(node + 0x30, collision);
            e.mem.set_u32(collision + 8, target);
            e.mem.set_u32(collision + 0x10, body);
            e.mem.set_u32(target + 0x18, root);
            e.mem.set_u32(root + 0x18, parent);
            e.mem.set_u32(root + 0x1c, field);
            e.mem.set_f32(root + 0x98, 2.5);
            e.mem.set_u32(field + 0x10, source_body);

            args![node, root].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn weapon_object_destructor() {
        Diff::new(entry!(
            0x00c8_8930,
            service_ops::weaponobject::weapon_object_destructor(u32)
        ))
        .goes_by_address(&[0x00c8_86c0, 0x00c8_1550])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(BLEND_DESTRUCT, nothing);
            let this = e.mem.alloc(0x30);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhklistshape {
    const SCOPE_WORD: u32 = 0x02b4;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
    const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
    const SHAPE_LINK: u32 = 0x00c8_4e50;
    pub(crate) type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    pub(crate) const FREE_TARGET: u32 = 0x0900_0010;
    fn list(e: &mut Engine, wrappers: &[u32]) -> (u32, u32) {
        let this = e.mem.alloc(0x20);
        let shape = e.mem.alloc(0x40);
        let table = e.mem.alloc(0x40);
        let count_function = shape | 0x4000_0000;
        e.mem.set_u32(table + 4, count_function);
        e.mem.set_u32(table + 8, SUB_FIRST_KEY);
        e.mem.set_u32(table + 0xc, SUB_NEXT_KEY);
        e.mem.set_u32(table + 0x10, SUB_WORD);
        e.mem.set_u32(shape + 0x10, table);
        let children = e.mem.alloc(0x10 * wrappers.len() as u32 + 0x10);
        for (i, wrapper) in wrappers.iter().enumerate() {
            let child = e.mem.alloc(0x10);
            e.mem.set_u32(child + 8, *wrapper);
            e.mem.set_u32(children + 0x10 * i as u32, child);
        }
        e.mem.set_u32(shape + 0x18, children);
        e.mem.set_u32(this + 8, shape);
        let count = wrappers.len() as u32;
        e.register_double(count_function, move |_, _| ret(count));
        (this, shape)
    }
    pub(crate) fn record(e: &mut Engine, addr: u32, eax: u32, log: &Calls) {
        let log = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            log.borrow_mut().push((addr, a.to_vec()));
            ret(eax)
        });
    }
    pub(crate) fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    const SUB_FIRST_KEY: u32 = 0x0900_0108;
    const SUB_NEXT_KEY: u32 = 0x0900_010c;
    const SUB_WORD: u32 = 0x0900_0110;
    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;
    #[test]
    fn bhk_list_shape_link() {
        Diff::new(entry!(
            0x00c8_b410,
            service_ops::bhklistshape::bhk_list_shape_link(Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_b310, 0x00c8_4e50])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let block = e.mem.alloc(0x100);
            let heap = e.mem.alloc(0x10);
            let table = e.mem.alloc(0x20);
            e.mem.set_u32(heap, table);
            e.mem.set_u32(table + 4, 0x0900_0004);
            e.mem.set_u32(table + 0x10, FREE_TARGET);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
            e.register_double(0x0900_0004, move |_, a| {
                assert_eq!(a[0], heap);
                ret(block)
            });
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x77);
            let (_, _) = (word, block);
            let log: Calls = Rc::default();
            record(e, INTERLOCKED_INCREMENT, 2, &log);
            record(e, INTERLOCKED_DECREMENT, 1, &log);
            record(e, SHAPE_LINK, 0, &log);
            let wrapper = e.mem.alloc(0x20);
            let (this, _) = list(e, &[wrapper]);
            args![this, 0x0100u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkrigidbody {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_core::types::BSSimpleList;
    use engine_typed::havok::service_ops::layouts::{BhkRigidBody, BhkRigidBodyCinfo};
    use engine_typed::havok::{service_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const GET_MAX_LINEAR_VELOCITY: u32 = 0x0057_7b50;
    const MOTION_GET_MASS: u32 = 0x00c8_6430;
    const QUANTISED_FLOAT_TABLE: u32 = 0x010c_7948;
    const RIGID_BODY_GET_CINFO: u32 = 0x00ca_8f50;
    const RIGID_BODY_GET_MOTION: u32 = 0x00ca_86c0;
    const WORLD_OBJECT_COPY_CINFO: u32 = 0x00c8_5880;
    fn fill_table(e: &mut Engine) {
        for index in 0..256u32 {
            e.mem
                .set_f32(QUANTISED_FLOAT_TABLE + 4 * index, index as f32 * 0.5);
        }
    }
    fn float_ret(value: f32) -> Ret {
        Ret {
            st0: f64::from(value),
            ..Ret::default()
        }
    }
    fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x100);
        for (offset, target) in slots {
            e.mem.set_u32(table + offset, *target);
        }
        let object = e.mem.alloc(0x400);
        e.mem.set_u32(object, table);
        object
    }
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    fn rigid_body(e: &mut Engine, slots: &[(u32, u32)]) -> (Ptr<BhkRigidBody>, u32) {
        let body = Ptr::new(object(e, slots));
        let hk = e.mem.alloc(0x400);
        e.set(body, BhkRigidBody::phkObject, Ptr::new(hk));
        (body, hk)
    }
    fn set_vector(e: &mut Engine, address: u32, vector: [f32; 4]) {
        for (lane, value) in vector.into_iter().enumerate() {
            e.mem.set_f32(address + 4 * lane as u32, value);
        }
    }
    fn vector(e: &Engine, address: u32) -> [f32; 4] {
        [0, 4, 8, 12].map(|lane| e.mem.f32(address + lane))
    }
    const CONSTRAINT_RTTI: u32 = 0x0126_818c;
    const EMPTY_LOCK: u32 = 0x00a2_9680;
    const VSLOT_ADD: u32 = 0x9c;
    const VSLOT_CREATE_CLONE: u32 = 0x48;
    const VSLOT_GET_RTTI: u32 = 0x08;
    const VSLOT_REMOVE: u32 = 0xa0;
    const WORLD_OBJECT_ADD: u32 = 0x00c8_5810;
    const WORLD_OBJECT_GET_PROPERTY: u32 = 0x00c8_5ef0;
    const ITEM_REMOVE: u32 = 0x0900_00a0;
    fn constraint(e: &mut Engine) -> u32 {
        item_of(e, CONSTRAINT_RTTI)
    }
    fn install_property(e: &mut Engine, property: bool, record: u32) {
        let property_object = object(e, &[(0x3c, 0x0900_003c)]);
        e.register_double(0x0900_003c, move |_, _| ret(record));
        e.register_double(WORLD_OBJECT_GET_PROPERTY, move |e, a| {
            e.mem
                .set_u32(a[0], if property { property_object } else { 0 });
            ret(a[0])
        });
    }
    fn quiet_lock(e: &mut Engine) {
        e.register(EMPTY_LOCK, |_, _| Ret::default());
    }
    fn set_items(e: &mut Engine, body: Ptr<BhkRigidBody>, items: &[u32]) {
        let mut node = body.at(BhkRigidBody::ActionConstraint);
        for (index, item) in items.iter().enumerate() {
            e.set(node, BSSimpleList::m_item, *item);
            if index + 1 < items.len() {
                let next = e.new_object::<BSSimpleList>();
                e.set(node, BSSimpleList::m_pkNext, next.addr());
                node = next;
            }
        }
    }
    fn item_of(e: &mut Engine, rtti: u32) -> u32 {
        e.register(GET_RTTI_DOUBLE, |e, a| ret(e.mem.u32(a[0] + 0x20)));
        for double in [ITEM_ADD, ITEM_REMOVE, ITEM_DESTROY, ITEM_CLONE] {
            e.register(double, |_, _| Ret::default());
        }
        let item = object(
            e,
            &[
                (VSLOT_GET_RTTI, GET_RTTI_DOUBLE),
                (VSLOT_ADD, ITEM_ADD),
                (VSLOT_REMOVE, ITEM_REMOVE),
                (4, ITEM_DESTROY),
                (VSLOT_CREATE_CLONE, ITEM_CLONE),
            ],
        );
        e.mem.set_u32(item + 0x20, rtti);
        item
    }
    const GET_RTTI_DOUBLE: u32 = 0x0900_0008;
    const ITEM_ADD: u32 = 0x0900_009c;
    const ITEM_CLONE: u32 = 0x0900_0048;
    const ITEM_DESTROY: u32 = 0x0900_0004;
    const ANGLE_THRESHOLD: u32 = 0x0101_6978;
    const HALF_VECTOR: u32 = 0x010c_71e0;
    const ONES_VECTOR: u32 = 0x010e_c7f0;
    const QUATERNION_GET_ANGLE: u32 = 0x00c7_4c20;
    const QUATERNION_GET_AXIS: u32 = 0x00c7_4c90;
    const QUATERNION_NORMALIZE: u32 = 0x0056_11c0;
    const QUATERNION_SET_MUL: u32 = 0x00c6_6320;
    const RIGID_BODY_SET_ANGULAR_VELOCITY: u32 = 0x0056_1800;
    const RIGID_BODY_SET_LINEAR_VELOCITY: u32 = 0x0056_16d0;
    const WORLD_OBJECT_GET_WORLD: u32 = 0x00c8_7a40;
    fn follow_fixture(e: &mut Engine) -> (Ptr<BhkRigidBody>, VectorLog, VectorLog) {
        fill_table(e);
        quiet_lock(e);
        set_vector(e, ONES_VECTOR, [1.0; 4]);
        set_vector(e, HALF_VECTOR, [-0.5; 4]);
        e.set_global(ANGLE_THRESHOLD, 0.001f64);
        e.register(0x0900_00ec, |e, a| {
            set_vector(e, a[1], [0.0; 4]);
            ret(a[1])
        });
        e.register(0x0900_00d8, |e, a| {
            set_vector(e, a[1], [0.0, 0.0, 0.0, 1.0]);
            ret(a[1])
        });
        let (body, hk) = rigid_body(
            e,
            &[
                (0xec, 0x0900_00ec),
                (0xf0, 0x0900_00ec),
                (0xd8, 0x0900_00d8),
            ],
        );
        let motion = e.mem.alloc(0x100);
        e.mem.set_u8(motion + 0xbd, 3);
        e.register_double(RIGID_BODY_GET_MOTION, move |_, _| ret(motion));
        e.register(QUATERNION_SET_MUL, |e, a| {
            set_vector(e, a[0], [0.0, 0.0, 0.0, 1.0]);
            Ret::default()
        });
        e.register(QUATERNION_NORMALIZE, |_, _| Ret::default());
        e.register(QUATERNION_GET_ANGLE, |_, _| float_ret(0.0));
        e.register(QUATERNION_GET_AXIS, |_, _| Ret::default());
        e.register(GET_MAX_LINEAR_VELOCITY, |_, _| float_ret(100.0));
        e.register(WORLD_OBJECT_GET_WORLD, |_, _| ret(0));
        let linear = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&linear);
        e.register_double(RIGID_BODY_SET_LINEAR_VELOCITY, move |e, a| {
            assert_eq!(a[0], hk);
            sink.borrow_mut().push(vector(e, a[1]));
            Ret::default()
        });
        let angular = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&angular);
        e.register_double(RIGID_BODY_SET_ANGULAR_VELOCITY, move |e, a| {
            sink.borrow_mut().push(vector(e, a[1]));
            Ret::default()
        });
        (body, linear, angular)
    }
    type VectorLog = Rc<RefCell<Vec<[f32; 4]>>>;
    const COLLISION_OBJECT_KEY: u32 = 0x0120_43f8;
    const GET_DYNAMIC_MASS: u32 = 0x0062_ab20;
    const VSLOT_IS_NODE: u32 = 0x0c;
    fn leaf_with_body(e: &mut Engine, rigid: u32) -> (u32, u32) {
        install_node_doubles(e);
        let collision = object(e, &[(VSLOT_GET_RTTI, GET_RTTI_DOUBLE)]);
        e.mem.set_u32(collision + 0x20, COLLISION_OBJECT_KEY);
        e.mem.set_u32(collision + 0x10, rigid);
        let node = object(e, &[(VSLOT_IS_NODE, IS_NODE_NONE)]);
        e.mem.set_u32(node + 0x1c, collision);
        (node, collision)
    }
    fn weighted_body(e: &mut Engine, mass: f32, centre: [f32; 4]) -> u32 {
        install_node_doubles(e);
        e.register(GET_DYNAMIC_MASS, |e, a| float_ret(e.mem.f32(a[0] + 0x20)));
        let body = object(e, &[(0xf0, COPY_FROM_OBJECT)]);
        e.mem.set_f32(body + 0x20, mass);
        set_vector(e, body + 0x40, centre);
        body
    }
    const COPY_FROM_OBJECT: u32 = 0x0900_00f0;
    const IS_NODE_NONE: u32 = 0x0900_000c;
    fn install_node_doubles(e: &mut Engine) {
        e.register(IS_NODE_NONE, |_, _| ret(0));
        e.register(IS_NODE_SELF, |_, a| ret(a[0]));
        e.register(GET_RTTI_DOUBLE, |e, a| ret(e.mem.u32(a[0] + 0x20)));
        e.register(COPY_FROM_OBJECT, |e, a| {
            for word in 0..4 {
                let value = e.mem.u32(a[0] + 0x40 + 4 * word);
                e.mem.set_u32(a[1] + 4 * word, value);
            }
            ret(a[1])
        });
    }
    const IS_NODE_SELF: u32 = 0x0900_000d;
    const ACTION_LIST_CLEAR: u32 = 0x004e_e920;
    const ACTION_LIST_DESTRUCT: u32 = 0x004e_e840;
    const ENTITY_DESTRUCT: u32 = 0x00c9_d620;
    const ENTITY_KILL: u32 = 0x00c9_d4c0;
    const RIGID_BODY_COUNT: u32 = 0x0126_81bc;
    const CONSTRAINT_GET_WORLD: u32 = 0x00c8_9a00;
    const ENTITY_REMOVE: u32 = 0x00c9_d590;
    const ACTION_LIST_REMOVE_HEAD: u32 = 0x00c8_8990;
    const CAST_TO_COLLISION_OBJECT: u32 = 0x0065_3290;
    fn body_with_one_constraint(e: &mut Engine) -> (u32, u32) {
        let (body, _) = rigid_body(e, &[]);
        let item = constraint(e);
        set_items(e, body, &[item]);
        (body.addr(), body.addr() + 0x14)
    }
    fn install_remove_head(e: &mut Engine) {
        e.register(ACTION_LIST_REMOVE_HEAD, |e, a| {
            let next = e.mem.u32(a[0] + 4);
            if next == 0 {
                e.mem.set_u32(a[0], 0);
            } else {
                let item = e.mem.u32(next);
                let after = e.mem.u32(next + 4);
                e.mem.set_u32(a[0], item);
                e.mem.set_u32(a[0] + 4, after);
            }
            Ret::default()
        });
    }
    fn node_with_children(e: &mut Engine, children: &[u32]) -> u32 {
        install_node_doubles(e);
        let node = object(e, &[(VSLOT_IS_NODE, IS_NODE_SELF)]);
        let array = e.mem.alloc(4 * children.len() as u32 + 4);
        for (index, child) in children.iter().enumerate() {
            e.mem.set_u32(array + 4 * index as u32, *child);
        }
        e.mem.set_u32(node + 0xa0, array);
        e.mem.set_u16(node + 0xa6, children.len() as u16);
        node
    }
    const ACTION_LIST_ADD_HEAD: u32 = 0x00c8_0a30;
    const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
    const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
    const WORLD_OBJECT_COPY_MEMBERS: u32 = 0x00c8_5900;
    fn install_reference_counting(e: &mut Engine) {
        e.register(INTERLOCKED_INCREMENT, |_, _| ret(2));
        e.register(INTERLOCKED_DECREMENT, |_, _| ret(1));
        e.register(ACTION_LIST_ADD_HEAD, |_, _| Ret::default());
    }
    const ACTION_RTTI: u32 = 0x0126_8158;
    const STREAM_GET_NUMBER_OF_LINK_IDS: u32 = 0x00a6_3460;
    const STREAM_GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
    const WORLD_OBJECT_LINK_OBJECT: u32 = 0x00c8_59e0;
    fn action(e: &mut Engine) -> u32 {
        item_of(e, ACTION_RTTI)
    }
    const SERIALIZABLE_LOAD_CINFO: u32 = 0x00c8_7710;
    #[test]
    fn bhk_rigid_body_cinfo_endian() {
        Diff::new(entry!(
            0x00c8_ce70,
            service_ops::bhkrigidbody::bhk_rigid_body_cinfo_endian(Ptr<BhkRigidBodyCinfo>)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let cinfo = e.mem.alloc(0xe0);
            for word in 0..0x38u32 {
                e.mem.set_u32(cinfo + 4 * word, 0x0102_0300 + word);
            }
            args![cinfo].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_rigid_body_copy_cinfo() {
        Diff::new(entry!(
            0x00c8_cfd0,
            service_ops::bhkrigidbody::bhk_rigid_body_copy_cinfo(
                Ptr<BhkRigidBody>,
                Ptr<BhkRigidBodyCinfo>,
            )
        ))
        .goes_by_address(&[0x00ca_86c0, 0x00c8_6430, 0x00c8_cd20])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            fill_table(e);
            let (body, _hk) = rigid_body(e, &[]);
            let cinfo = e.new_object::<BhkRigidBodyCinfo>();
            let motion = object(e, &[(0x14, 0x0900_0014)]);
            set_vector(e, motion + 0x90, [1.0, 2.0, 3.0, 4.0]);
            e.mem.set_f32(motion + 0xb4, 0.25);
            e.mem.set_f32(motion + 0xb8, 0.5);
            e.mem.set_u8(motion + 0xbd, 20);
            e.register(WORLD_OBJECT_COPY_CINFO, |_, _| Ret::default());
            e.register(RIGID_BODY_GET_CINFO, |_, _| Ret::default());
            e.register_double(RIGID_BODY_GET_MOTION, move |_, _| ret(motion));
            e.register(MOTION_GET_MASS, |_, _| float_ret(5.5));
            e.register(0x0900_0014, |e, a| {
                e.mem.set_u32(a[1], 0x77);
                Ret::default()
            });
            e.register(GET_MAX_LINEAR_VELOCITY, |_, _| float_ret(123.0));

            args![body, cinfo].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_rigid_body_add() {
        Diff::new(entry!(
            0x00c8_db50,
            service_ops::bhkrigidbody::bhk_rigid_body_add(Ptr<BhkRigidBody>, u32) -> bool
        ))
        .goes_by_address(&[0x00c8_5ef0, 0x00c8_dac0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            quiet_lock(e);
            let (body, _hk) = rigid_body(e, &[(0xa0, ITEM_REMOVE)]);
            let item = constraint(e);
            set_items(e, body, &[item]);
            install_property(e, false, 0);
            e.register(WORLD_OBJECT_ADD, |_, _| ret(1));

            args![body, 0x7777u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_rigid_body_force_add() {
        Diff::new(entry!(
            0x00c8_dcb0,
            service_ops::bhkrigidbody::bhk_rigid_body_force_add(Ptr<BhkRigidBody>, u32) -> bool
        ))
        .goes_by_address(&[0x00c8_5ef0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (body, _) = rigid_body(e, &[]);
            let item = constraint(e);
            set_items(e, body, &[item]);
            let record = e.mem.alloc(0x40);
            install_property(e, true, record);
            e.register(WORLD_OBJECT_ADD, |_, _| ret(0));

            args![body, 0x7777u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn blends_the_velocity_towards_the_target() {
        Diff::new(entry!(
            0x00c8_de20,
            service_ops::bhkrigidbody::blends_the_velocity_towards_the_target(
                Ptr<BhkRigidBody>,
                Ptr,
                Ptr,
                f32,
                f32,
            )
        ))
        .goes_by_address(&[
            0x00c6_6320,
            0x0056_11c0,
            0x00c7_4c20,
            0x00c8_cd20,
            0x00c8_7a40,
            0x0056_16d0,
            0x0056_1800,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (body, _linear, _angular) = follow_fixture(e);
            let position = e.mem.alloc(0x10);
            set_vector(e, position, [2.0, 0.0, 0.0, 0.0]);
            let rotation = e.mem.alloc(0x10);
            set_vector(e, rotation, [0.0, 0.0, 0.0, 1.0]);
            args![body, position, rotation, 10.0f32, 0.5f32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn returns_the_centre_and_total_of_a_tree() {
        Diff::new(entry!(
            0x00c8_e940,
            service_ops::bhkrigidbody::returns_the_centre_and_total_of_a_tree(Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            set_vector(e, ONES_VECTOR, [1.0; 4]);
            let body = weighted_body(e, 3.0, [1.0, 2.0, 3.0, 0.0]);
            let (leaf, _) = leaf_with_body(e, body);
            let centre = e.mem.alloc(0x10);
            set_vector(e, centre, [9.0; 4]);
            let total = e.mem.alloc(4);
            e.mem.set_f32(total, 9.0);
            args![leaf, centre, total].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_rigid_body_destruct() {
        Diff::new(entry!(
            0x00c8_e9c0,
            service_ops::bhkrigidbody::bhk_rigid_body_destruct(Ptr<BhkRigidBody>)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let body = e.new_object::<BhkRigidBody>();
            e.set_global(RIGID_BODY_COUNT, 5u32);
            e.register(ACTION_LIST_CLEAR, |_, _| Ret::default());
            e.register(ENTITY_KILL, |_, _| Ret::default());
            e.register(ACTION_LIST_DESTRUCT, |_, _| Ret::default());
            e.register(ENTITY_DESTRUCT, |_, _| Ret::default());

            args![body].to_vec()
        })
        .goes_by_address(&[0x00c8_da40])
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_rigid_body_remove() {
        Diff::new(entry!(
            0x00c8_eb00,
            service_ops::bhkrigidbody::bhk_rigid_body_remove(Ptr<BhkRigidBody>) -> u32
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (body, _) = rigid_body(e, &[]);
            let item = constraint(e);
            set_items(e, body, &[item]);
            e.set(body, BhkRigidBody::iFlags, 0xffff);
            e.register(CONSTRAINT_GET_WORLD, |_, _| ret(1));
            e.register(ENTITY_REMOVE, |_, _| ret(0x1234));

            args![body].to_vec()
        })
        .goes_by_address(&[0x00c8_e770])
        .run()
        .assert_same();
    }

    #[test]
    fn empties_the_lists_of_a_whole_tree() {
        Diff::new(entry!(
            0x00c8_ecf0,
            service_ops::bhkrigidbody::empties_the_lists_of_a_whole_tree(Ptr)
        ))
        .goes_by_address(&[0x00c8_ec60])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            install_remove_head(e);
            e.register(CONSTRAINT_GET_WORLD, |_, _| ret(0));
            e.register(CAST_TO_COLLISION_OBJECT, |_, a| ret(a[0]));
            let (root_body, _root_head) = body_with_one_constraint(e);
            let (first_body, _first_head) = body_with_one_constraint(e);
            let (second_body, _second_head) = body_with_one_constraint(e);
            let (first, _first_collision) = leaf_with_body(e, first_body);
            let (second, _second_collision) = leaf_with_body(e, second_body);
            let root = node_with_children(e, &[first, second]);
            let root_collision = e.mem.alloc(0x20);
            e.mem.set_u32(root_collision + 0x10, root_body);
            e.mem.set_u32(root + 0x1c, root_collision);

            args![root].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_rigid_body_copy_members() {
        Diff::new(entry!(
            0x00c8_f2a0,
            service_ops::bhkrigidbody::bhk_rigid_body_copy_members(
                Ptr<BhkRigidBody>,
                Ptr<BhkRigidBody>,
                Ptr,
            )
        ))
        .goes_by_address(&[0x00c8_cdf0, 0x00c8_ef80])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            quiet_lock(e);
            install_reference_counting(e);
            e.register(WORLD_OBJECT_COPY_MEMBERS, |_, _| Ret::default());
            e.register(0x0900_00c4, |_, _| Ret::default());
            let cinfo = e.mem.alloc(0xe0);
            e.mem.set_f32(cinfo + 0xb0, 1.5);
            e.register_double(0x0900_00b4, move |_, _| ret(cinfo));
            let (this, this_hk) = rigid_body(e, &[(0xb4, 0x0900_00b4)]);
            let (destination, destination_hk) = rigid_body(e, &[(0xc4, 0x0900_00c4)]);
            e.mem.set_u32(this_hk + 0x210, 0x5150);
            e.mem.set_u32(destination_hk + 0x2c, 0x11);
            e.set(this, BhkRigidBody::iFlags, 0x239);
            e.set(destination, BhkRigidBody::iFlags, 0x4);
            let original = constraint(e);
            set_items(e, this, &[original]);
            let clone = constraint(e);
            e.register_double(ITEM_CLONE, move |_, _| ret(clone));
            let context = e.mem.alloc(0x20);
            e.mem.set_f32(context + 0x10, 2.0);

            args![this, destination, context].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_rigid_body_link_object() {
        Diff::new(entry!(
            0x00c8_f3c0,
            service_ops::bhkrigidbody::bhk_rigid_body_link_object(Ptr<BhkRigidBody>, u32)
        ))
        .goes_by_address(&[0x00c8_ef80])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            install_reference_counting(e);
            let (body, _) = rigid_body(e, &[]);
            let first = constraint(e);
            let second = action(e);
            e.register(WORLD_OBJECT_LINK_OBJECT, |_, _| Ret::default());
            e.register(STREAM_GET_NUMBER_OF_LINK_IDS, |_, _| ret(3));
            let objects = Rc::new(RefCell::new(vec![second, 0, first]));
            let queue = Rc::clone(&objects);
            e.register_double(STREAM_GET_OBJECT_FROM_LINK_ID, move |_, _| {
                ret(queue.borrow_mut().pop().unwrap())
            });
            let logged = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&logged);
            e.register_double(ACTION_LIST_ADD_HEAD, move |e, a| {
                sink.borrow_mut().push(e.mem.u32(a[1]));
                Ret::default()
            });

            args![body, 0x5000u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_rigid_body_load_cinfo() {
        Diff::new(entry!(
            0x00c8_f6e0,
            service_ops::bhkrigidbody::bhk_rigid_body_load_cinfo(Ptr<BhkRigidBody>, u32) -> u32
        ))
        .goes_by_address(&[0x00c8_7710])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let cinfo = e.mem.alloc(0xe0);
            e.register(0x0900_00a8, |_, _| ret(0x99));
            e.register_double(0x0900_00b4, move |_, _| ret(cinfo));
            let (body, _) = rigid_body(e, &[(0xa8, 0x0900_00a8), (0xb4, 0x0900_00b4)]);
            e.register(SERIALIZABLE_LOAD_CINFO, |_, _| Ret::default());
            let stream = e.mem.alloc(0x300);
            e.mem.set_u32(stream + 4, 0x23);

            args![body, stream].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpentity {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{service_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const BOUNDING_DATA_ALLOCATE: u32 = 0x00d0_1ae0;
    const BOUNDING_DATA_DEALLOCATE: u32 = 0x00d0_1a80;
    fn new_log() -> CallLog {
        Rc::new(RefCell::new(Vec::new()))
    }
    fn record(e: &mut Engine, log: &CallLog, address: u32, result: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: result,
                ..Ret::default()
            }
        });
    }
    fn shape_scene(e: &mut Engine, flags: u32) -> ShapeScene {
        let entity = e.mem.alloc(0x220);
        let world = e.mem.alloc(0x400);
        let dispatcher = e.mem.alloc(0x200);
        e.mem.set_u32(world + 0x80, dispatcher);
        let shape = e.mem.alloc(0x40);
        e.mem.set_u32(shape + 0xc, 5);
        e.mem.set_u32(dispatcher + 0x110 + 5 * 4, flags);
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x10, SHAPE_VTABLE_SLOT_DOUBLE);
        e.mem.set_u32(shape, vtable);
        let inner = e.mem.alloc(0x40);
        let inner_vtable = e.mem.alloc(0x40);
        e.mem.set_u32(inner_vtable + 4, INNER_SIZE_SLOT_DOUBLE);
        e.mem.set_u32(inner, inner_vtable);
        e.register_double(SHAPE_VTABLE_SLOT_DOUBLE, move |_, _| Ret {
            eax: inner,
            ..Ret::default()
        });
        e.register_double(INNER_SIZE_SLOT_DOUBLE, |_, _| Ret {
            eax: 0x77,
            ..Ret::default()
        });
        ShapeScene {
            entity,
            world,
            shape,
            inner,
        }
    }
    type CallLog = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    const INNER_SIZE_SLOT_DOUBLE: u32 = 0x0900_0021;
    const SHAPE_VTABLE_SLOT_DOUBLE: u32 = 0x0900_0020;
    #[allow(dead_code)] // The fixture records callback arguments and allocated objects for both runs.
    struct ShapeScene {
        entity: u32,
        world: u32,
        shape: u32,
        inner: u32,
    }
    const ARRAY_UTIL_RESERVE: u32 = 0x00c9_08c0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn router_with_frees(e: &mut Engine) -> FreeLog {
        let frees: FreeLog = Rc::default();
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATOR_SLOT_DOUBLE);
        e.mem.set_u32(vtable + 8, SMALL_FREE_DOUBLE);
        e.mem.set_u32(vtable + 0x10, BIG_FREE_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(ALLOCATOR_SLOT_DOUBLE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        for (address, slot) in [(SMALL_FREE_DOUBLE, 8), (BIG_FREE_DOUBLE, 0x10)] {
            let sink = Rc::clone(&frees);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((slot, a[1], a[2]));
                Ret::default()
            });
        }
        frees
    }
    const ALLOCATOR_SLOT_DOUBLE: u32 = 0x0900_0030;
    const BIG_FREE_DOUBLE: u32 = 0x0900_0050;
    type FreeLog = Rc<RefCell<Vec<(u32, u32, u32)>>>;
    const SMALL_FREE_DOUBLE: u32 = 0x0900_0040;
    fn make_constraint(e: &mut Engine, owner: u32, key: u32, uid: u32) -> (u32, u32) {
        let other = e.mem.alloc(0x220);
        e.mem.set_u32(other + 0xd4, uid);
        let constraint = e.mem.alloc(0x40);
        e.mem.set_u32(constraint + 0x34, key);
        e.mem.set_u32(constraint + 0x14, owner);
        e.mem.set_u32(constraint + 0x18, other);
        (constraint, other)
    }
    fn make_small_array(e: &mut Engine, array: u32, items: &[u32], capacity: u16) {
        let data = e.mem.alloc(0x40);
        for (index, item) in items.iter().enumerate() {
            e.mem.set_u32(data + index as u32 * 4, *item);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u16(array + 4, items.len() as u16);
        e.mem.set_u16(array + 6, capacity);
    }
    const FIRE_ENTITY_DELETED: u32 = 0x00cf_fe50;
    const MOTION_DESTRUCT: u32 = 0x00d1_dff0;
    const REFERENCED_OBJECT_RELEASE: u32 = 0x00c9_05b0;
    const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;
    #[test]
    fn hkp_entity_set_cached_shape_data() {
        Diff::new(entry!(
            0x00c9_c040,
            service_ops::hkpentity::hkp_entity_set_cached_shape_data(Ptr, Ptr, Ptr)
        ))
        .goes_by_address(&[0x00d0_1a80])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let scene = shape_scene(e, 0x80);
            let log = new_log();
            record(e, &log, BOUNDING_DATA_DEALLOCATE, 0);
            record(e, &log, BOUNDING_DATA_ALLOCATE, 0);
            e.mem.set_u32(scene.entity + 0x54, 0x4444);
            args![scene.entity, 0u32, scene.shape].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn constraints_are_copied_into_the_array_masters_first() {
        Diff::new(entry!(
            0x00c9_c7c0,
            service_ops::hkpentity::constraints_are_copied_into_the_array_masters_first(Ptr, u32)
        ))
        .goes_by_address(&[0x00c9_c380, 0x00c8_5750, 0x00c9_08c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _frees = router_with_frees(e);
            let reserve_log = new_log();
            let sink = Rc::clone(&reserve_log);
            e.register_double(ARRAY_UTIL_RESERVE, move |e, a| {
                sink.borrow_mut().push((ARRAY_UTIL_RESERVE, a.to_vec()));
                let room = e.mem.alloc(a[2] * 4);
                e.mem.set_u32(a[1], room);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });
            let entity = e.mem.alloc(0x220);
            let masters = e.mem.alloc(0x100);
            e.mem.set_u32(masters, 0x1000);
            e.mem.set_u32(masters + 0x30, 0x2000);
            let slaves = e.mem.alloc(0x10);
            e.mem.set_u32(slaves, 0x3000);
            e.mem.set_u32(entity + 0xac, masters);
            e.mem.set_u16(entity + 0xb0, 2);
            e.mem.set_u32(entity + 0xb4, slaves);
            e.mem.set_u32(entity + 0xb8, 1);
            let array = e.mem.alloc(0x10);
            e.mem.set_u32(array + 8, 0x4000_0001);
            args![entity, array].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_entity_sort_constraints_slaves_deterministically() {
        Diff::new(entry!(
            0x00c9_c860,
            service_ops::hkpentity::hkp_entity_sort_constraints_slaves_deterministically(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let entity = e.mem.alloc(0x220);
            let specs = [(2, 30), (1, 20), (1, 10)];
            let mut made = Vec::new();
            for (key, uid) in specs {
                let (constraint, other) = make_constraint(e, entity, key, uid);

                let masters = e.mem.alloc(0x60);
                e.mem.set_u32(masters, 0xdead);
                e.mem.set_u32(masters + 0x30, constraint);
                e.mem.set_u32(other + 0xac, masters);
                e.mem.set_u16(other + 0xb0, 2);
                made.push((constraint, masters, (key, uid)));
            }
            let slaves = e.mem.alloc(12);
            for (index, (constraint, _, _)) in made.iter().enumerate() {
                e.mem.set_u32(slaves + 4 * index as u32, *constraint);
            }
            e.mem.set_u32(entity + 0xb4, slaves);
            e.mem.set_i32(entity + 0xb8, 3);

            e.mem.set_u8(entity + 0xe8, 4);
            args![entity].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_entity_deallocate_internal_arrays() {
        Diff::new(entry!(
            0x00c9_c8f0,
            service_ops::hkpentity::hkp_entity_deallocate_internal_arrays(Ptr)
        ))
        .goes_by_address(&[0x00c9_c140, 0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _frees = router_with_frees(e);
            let object = e.mem.alloc(0x20);
            let vtable = e.mem.alloc(0x10);
            e.mem.set_u32(vtable, 0x0900_0070);
            e.mem.set_u32(object, vtable);
            let object_calls = new_log();
            record(e, &object_calls, 0x0900_0070, 0);
            let entity = e.mem.alloc(0x220);
            e.mem.set_u32(entity + 0x98, object);
            make_small_array(e, entity + 0x200, &[object + 8, 0], 4);
            e.mem.set_u32(entity + 0x60, 0x6000);
            e.mem.set_u32(entity + 0x68, 2);
            make_small_array(e, entity + 0xac, &[], 2);
            e.mem.set_u32(entity + 0xb4, 0xb400);
            e.mem.set_u32(entity + 0xbc, 3);
            e.mem.set_u32(entity + 0xc0, 0xc000);
            e.mem.set_u32(entity + 0xc8, 0x4000_0005);
            make_small_array(e, entity + 0x208, &[], 5);
            let block = e.mem.alloc(0x10);
            make_small_array(e, block, &[0], 6);
            make_small_array(e, block + 8, &[], 7);
            e.mem.set_u32(entity + 0x214, block);
            let _first_data = e.mem.u32(block);
            let _slot_data = e.mem.u32(entity + 0x200);
            let _master_data = e.mem.u32(entity + 0xac);
            let _extra_data = e.mem.u32(entity + 0x208);
            let _second_data = e.mem.u32(block + 8);
            args![entity].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn entity_destructor_runs_each_step_in_order() {
        Diff::new(entry!(
            0x00c9_cf60,
            service_ops::hkpentity::entity_destructor_runs_each_step_in_order(Ptr)
        ))
        .goes_by_address(&[0x00c9_d340, 0x00c8_5750, 0x00d1_dff0, 0x00c9_d3b0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _frees = router_with_frees(e);
            let log = new_log();
            for address in [
                FIRE_ENTITY_DELETED,
                REFERENCED_OBJECT_RELEASE,
                MOTION_DESTRUCT,
                STRING_PTR_DESTRUCT,
            ] {
                record(e, &log, address, 0);
            }
            let entity = e.mem.alloc(0x220);
            let block = e.mem.alloc(0x10);
            make_small_array(e, block, &[1], 6);
            make_small_array(e, block + 8, &[1], 7);
            e.mem.set_u32(entity + 0x214, block);
            e.mem.set_u32(entity + 0x210, 0xcc);
            make_small_array(e, entity + 0x208, &[], 5);
            make_small_array(e, entity + 0x200, &[], 0x8004);
            make_small_array(e, entity + 0xac, &[], 2);
            e.mem.set_u32(entity + 0xc0, 0xc000);
            e.mem.set_u32(entity + 0xc8, 7);
            e.mem.set_u32(entity + 0xb4, 0xb400);
            e.mem.set_u32(entity + 0xbc, 3);
            e.mem.set_u32(entity + 0x68, 0x8000_0000);
            e.mem.set_u32(entity + 0x80, 0x8000_0000);
            let _block_first = e.mem.u32(block);
            let _block_second = e.mem.u32(block + 8);
            let _extra = e.mem.u32(entity + 0x208);
            let _masters = e.mem.u32(entity + 0xac);
            args![entity].to_vec()
        })
        .goes_by_address(&[0x00cf_fe50])
        .run()
        .assert_same();
    }
}

mod hkpshapephantom {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MOTION_STATE_CONSTRUCT: u32 = 0x00cf_2410;
    const QUATERNION_SET: u32 = 0x00cb_26e0;
    const WORLD_OBJECT_CONSTRUCT: u32 = 0x00cd_2ce0;
    type CallLog = Rc<RefCell<Vec<Vec<u32>>>>;
    fn log_calls(e: &mut Engine, address: u32, log: &CallLog) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            let mut entry = vec![address];
            entry.extend_from_slice(a);
            log.borrow_mut().push(entry);
            Ret::default()
        });
    }
    #[test]
    fn world_object_style_constructors_fill_the_phantom() {
        Diff::new(entry!(0x00c9_ea40, service_ops::hkpshapephantom::world_object_style_constructors_fill_the_phantom(Ptr, u32, Ptr) -> Ptr)).goes_by_address(&[0x00c9_ea90,0x00cf_2410]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let log: CallLog = Rc::new(RefCell::new(Vec::new()));
        for address in [
            WORLD_OBJECT_CONSTRUCT,
            QUATERNION_SET,
            MOTION_STATE_CONSTRUCT,
        ] {
            log_calls(e, address, &log);
        }
        let this = e.mem.alloc(0x100);
        let got = e.call(0x00c9_ea90, &args![this, 0x1111u32]).u32();
        assert_eq!(got, this);
        assert_eq!(
            *log.borrow(),
            vec![vec![WORLD_OBJECT_CONSTRUCT, this, 0x1111, 2]]
        );
        assert_eq!(e.mem.u32(this), 0x010c_7214);
        assert_eq!(e.mem.u32(this + 0x94), 0x8000_0000);
        assert_eq!(e.mem.u32(this + 0xa0), 0x8000_0000);
        assert_eq!(e.mem.u32(this + 0x8c), 0);
        assert_eq!(e.mem.u8(this + 0x20), 0xf0);
        log.borrow_mut().clear();
        let rotation = e.mem.alloc(0x40);
args![this, 0x2222u32, rotation].to_vec()
}).run().assert_same();
    }
}

mod bhkshapephantom {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{service_ops, HAVOK};
    const COPY_VECTOR3: u32 = 0x0045_8620;
    const EMPTY_LOCK: u32 = 0x00a2_9680;
    const HAVOK_TRANSFORM: u32 = 0xb0;
    const MATRIX_FROM_TRANSFORM: u32 = 0x0062_4b10;
    fn conversion_doubles(e: &mut Engine) {
        e.register(MATRIX_FROM_TRANSFORM, |e, a| {
            for word in 0..9 {
                let value = e.mem.u32(a[1] + 4 * word);
                e.mem.set_u32(a[0] + 4 * word, value);
            }
            Ret::default()
        });
        e.register(COPY_VECTOR3, |e, a| {
            for word in 0..3 {
                let value = e.mem.u32(a[1] + 4 * word);
                e.mem.set_u32(a[0] + 4 * word, value);
            }
            Ret::default()
        });
        e.register(EMPTY_LOCK, |_, _| Ret::default());
    }
    fn phantom(e: &mut Engine) -> u32 {
        let object = e.mem.alloc(0x100);
        for word in 0..16u32 {
            e.mem.set_u32(object + HAVOK_TRANSFORM + 4 * word, word + 1);
        }
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 8, object);
        this
    }
    const COPY_VECTOR: u32 = 0x004b_4db0;
    const WORLD_OBJECT_COPY_CINFO: u32 = 0x00c8_5880;
    const CLASS_RTTI: u32 = 0x0126_8224;
    const GET_VIEWER_STRING: u32 = 0x00a7_d330;
    const MATRIX_GET_VIEWER_STRING: u32 = 0x00a5_98f0;
    const PHANTOM_GET_VIEWER_STRINGS: u32 = 0x00c9_f480;
    const POINT_GET_VIEWER_STRING: u32 = 0x00a5_9af0;
    const SCOPE_WORD: u32 = 0x2b4;
    const STRING_ARRAY_SET_AT: u32 = 0x0096_ae90;
    const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;
    #[test]
    fn bhk_shape_phantom_get_transform() {
        Diff::new(entry!(
            0x00c9_ec60,
            service_ops::bhkshapephantom::bhk_shape_phantom_get_transform(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            conversion_doubles(e);
            let this = phantom(e);
            let out = e.mem.alloc(0x30);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn copies_the_cinfo_then_the_four_transform_vectors() {
        Diff::new(entry!(
            0x00c9_ecb0,
            service_ops::bhkshapephantom::copies_the_cinfo_then_the_four_transform_vectors(
                Ptr, Ptr
            )
        ))
        .family_with_doubles(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            conversion_doubles(e);
            e.register(WORLD_OBJECT_COPY_CINFO, |_, _| Ret::default());
            e.register(COPY_VECTOR, |e, a| {
                for word in 0..4 {
                    let value = e.mem.u32(a[1] + 4 * word);
                    e.mem.set_u32(a[0] + 4 * word, value);
                }
                Ret::default()
            });
            let this = phantom(e);
            let cinfo = e.mem.alloc(0x70);
            args![this, cinfo].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_shape_phantom_get_viewer_strings() {
        Diff::new(entry!(
            0x00c9_ed30,
            service_ops::bhkshapephantom::bhk_shape_phantom_get_viewer_strings(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c9_f480, 0x00c9_ec00])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            conversion_doubles(e);
            e.register(PHANTOM_GET_VIEWER_STRINGS, |_, _| Ret::default());
            e.register(GET_VIEWER_STRING, |_, _| 0x1111u32.into_ret());
            e.register(MATRIX_GET_VIEWER_STRING, |_, _| 0x2222u32.into_ret());
            e.register(POINT_GET_VIEWER_STRING, |_, _| 0x3333u32.into_ret());
            e.register(STRING_ARRAY_SET_SIZE, |_, _| Ret::default());
            e.register(STRING_ARRAY_SET_AT, |e, a| {
                let base = e.mem.u32(a[0] + 4);
                let value = e.mem.u32(a[2]);
                e.mem.set_u32(base + a[1] * 4, value);
                e.mem.set_u16(a[0] + 0xa, (a[1] + 1) as u16);
                Ret::default()
            });
            e.mem.set_u32(CLASS_RTTI, 0x4242);
            let this = phantom(e);
            let array = e.mem.alloc(0x10);
            let base = e.mem.alloc(0x40);
            e.mem.set_u32(array + 4, base);
            e.mem.set_u16(array + 8, 2);
            e.mem.set_u16(array + 0xe, 4);
            let thread = e.tls();
            e.mem.set_u32(thread + SCOPE_WORD, 0x77);
            args![this, array].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkragdollpenetrationutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops::layouts::ConstrainedSystem;
    use engine_typed::havok::{service_ops, HAVOK};
    const HEAP_FREE: u32 = 0x00aa_4060;
    const ARRAY_GROW: u32 = 0x00c9_0940;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const DYNAMIC_CAST: u32 = 0x0065_3290;
    const GET_PROPERTY: u32 = 0x00c8_5ef0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const NODE_BODY_TYPE: u32 = 0x0126_81c0;
    const NODE_CAST_TYPE: u32 = 0x011f_4428;
    const NODE_OWNER_TYPE: u32 = 0x0126_7e64;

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
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    const OUTPUT_ELEMENT_DESTRUCT: u32 = 0x00d1_fa10;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    #[test]
    fn bs_simple_array_constrained_system_scalar_deleting_destructor() {
        Diff::new(entry!(0x00ca_0d70, service_ops::bhkragdollpenetrationutil::bs_simple_array_constrained_system_scalar_deleting_destructor(Ptr, u8) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let array = e.mem.alloc(0x10);
        e.register(HEAP_FREE, |_, _| Ret::default());

args![array, 0u8].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_node_walk_hands_physics_objects_to_the_gatherer_and_recurses() {
        Diff::new(entry!(0x00ca_1f00, service_ops::bhkragdollpenetrationutil::the_node_walk_hands_physics_objects_to_the_gatherer_and_recurses(Ptr, u32, u32, u32))).goes_by_address(&[0x00ca_11e0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        install_heap(e);
        let owner = e.mem.alloc(0x20);
        let casted = e.mem.alloc(0x20);
        let holder = e.mem.alloc(0x20);
        let hk_object = e.mem.alloc(0x20);
        let body = object_with_slots(e, 0x0300_0000, &[(0x94, 0x0900_0600)]);
        e.mem.set_u32(body + 8, hk_object);
        e.register(0x0900_0600, |_, _| ret(1));
        e.mem.set_u32(casted + 0x10, holder);
        let node = e.mem.alloc(0x40);
        e.mem.set_u32(node + 0x1c, owner);
        let child = e.mem.alloc(0x40);
        let children = e.mem.alloc(4);
        e.mem.set_u32(children, child);
        let as_node = e.mem.alloc(0x100);
        e.mem.set_u16(as_node + 0xa6, 1);
        e.mem.set_u32(as_node + 0xa0, children);
        e.register_double(DYNAMIC_CAST, move |_, a| {
            let (object, kind) = (a[0], a[1]);
            if object == owner && kind == NODE_OWNER_TYPE {
                ret(casted)
            } else if object == holder && kind == NODE_BODY_TYPE {
                ret(body)
            } else if object == node && kind == NODE_CAST_TYPE {
                ret(as_node)
            } else {
                ret(0)
            }
        });
        e.register_double(GET_PROPERTY, |e, a| {
            e.mem.set_u32(a[0], 0);
            e.mem.set_u32(a[0] + 4, 0);
            ret(a[0])
        });
        let list_a = e.mem.alloc(12);
        let list_b = e.mem.alloc(12);
        e.mem.set_u32(list_a + 8, 0x8000_0000);
        e.mem.set_u32(list_b + 8, 0x8000_0000);

args![0x1234u32, node, list_a, list_b].to_vec()
}).run().assert_same();
    }

    #[test]
    fn destroying_a_system_deletes_its_parts_inside_the_allocation_scope() {
        Diff::new(entry!(0x00ca_2020, service_ops::bhkragdollpenetrationutil::destroying_a_system_deletes_its_parts_inside_the_allocation_scope(Ptr<ConstrainedSystem>))).goes_by_address(&[0x00ca_1fb0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        install_heap(e);
        e.register(OUTPUT_ELEMENT_DESTRUCT, |_, _| Ret::default());
        let word = e.tls() + 0x2b4;
        e.mem.set_u32(word, 0x33);
        e.register_double(0x0900_0700, move |e, a| {
            assert_eq!(e.mem.u32(word), 0x10);
            assert_eq!(a[1], 1);
            Ret::default()
        });
        e.register_double(REMOVE_REFERENCE, move |e, _| {
            assert_eq!(e.mem.u32(word), 0x10);
            Ret::default()
        });
        let skeleton = object_with_slots(e, 0x0300_0000, &[(0, 0x0900_0700)]);
        let phantom = object_with_slots(e, 0x0300_0100, &[(0, 0x0900_0700)]);
        let system = e.new_object::<ConstrainedSystem>();
        e.set(system, ConstrainedSystem::pSkel, Ptr::new(skeleton));
        e.set(
            system,
            ConstrainedSystem::pBoundingPhantom,
            Ptr::new(phantom),
        );
        e.set(
            system,
            ConstrainedSystem::pRagdollInstance,
            Ptr::new(0x4000),
        );
        e.set(system, ConstrainedSystem::pDetectionUtil, Ptr::new(0x5000));
        e.set(
            system,
            ConstrainedSystem::penetratedBonesCapacity,
            0x8000_0000,
        );

args![system].to_vec()
}).run().assert_same();
    }
}

mod hknitristripsshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{service_ops, HAVOK};
    const FREE_BUFFER: u32 = 0x00aa_10f0;
    const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
    const OPERATOR_DELETE: u32 = 0x0040_1030;
    const RAW_ALLOCATE: u32 = 0x00aa_1070;
    const DELETE_SLOT: u32 = 0x0900_0004;
    fn array(e: &mut Engine, capacity: u32, entries: &[(u32, u32)]) -> u32 {
        let array = e.mem.alloc(0x20);
        let data = e.mem.alloc(8 * capacity.max(1));
        e.mem.set_u32(array + 4, data);
        e.mem.set_u32(array + 8, capacity);
        e.mem.set_u32(array + 0xc, entries.len() as u32);
        let filled = entries.iter().filter(|p| **p != (0, 0)).count();
        e.mem.set_u32(array + 0x10, filled as u32);
        e.mem.set_u32(array + 0x14, 3);
        for (i, (pointer, extra)) in entries.iter().enumerate() {
            e.mem.set_u32(data + 8 * i as u32, *pointer);
            e.mem.set_u32(data + 8 * i as u32 + 4, *extra);
        }
        array
    }
    pub(crate) fn interlocked_doubles(e: &mut Engine) {
        e.register(INTERLOCKED_INCREMENT, |e, a| {
            let value = e.mem.u32(a[0]).wrapping_add(1);
            e.mem.set_u32(a[0], value);
            Ret {
                eax: value,
                ..Ret::default()
            }
        });
        e.register(INTERLOCKED_DECREMENT, |e, a| {
            let value = e.mem.u32(a[0]).wrapping_sub(1);
            e.mem.set_u32(a[0], value);
            Ret {
                eax: value,
                ..Ret::default()
            }
        });
    }
    fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }
    pub(crate) const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

    pub(crate) const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
    pub(crate) fn ni_object(e: &mut Engine, ref_count: u32, delete_slot: u32) -> u32 {
        let object = e.mem.alloc(0x40);
        let vtable = e.mem.alloc(0x100);
        e.mem.set_u32(object, vtable);
        e.mem.set_u32(object + 4, ref_count);
        e.mem.set_u32(vtable + 4, delete_slot);
        object
    }
    fn pair(e: &mut Engine, pointer: u32, extra: u32) -> u32 {
        let pair = e.mem.alloc(8);
        e.mem.set_u32(pair, pointer);
        e.mem.set_u32(pair + 4, extra);
        pair
    }
    const GET_STRIP_LISTS: u32 = 0x00a7_5f10;
    #[test]
    fn ni_t_large_array_hk_ni_tri_strips_data_set_size() {
        Diff::new(entry!(
            0x00ca_47f0,
            service_ops::hknitristripsshape::ni_t_large_array_hk_ni_tri_strips_data_set_size(
                u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            interlocked_doubles(e);
            e.register(DELETE_SLOT, nothing);
            e.register(RAW_ALLOCATE, |e, a| {
                let block = e.mem.alloc(a[0]);
                for offset in (0..a[0]).step_by(4) {
                    e.mem.set_u32(block + offset, 0);
                }
                Ret {
                    eax: block,
                    ..Ret::default()
                }
            });
            e.register(FREE_BUFFER, nothing);
            e.register(MEMORY_DEALLOCATE, nothing);
            e.register(OPERATOR_DELETE, nothing);

            let array = array(e, 4, &[]);
            args![array, 4u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn ni_t_large_array_hk_ni_tri_strips_data_set_at() {
        Diff::new(entry!(
            0x00ca_49a0,
            service_ops::hknitristripsshape::ni_t_large_array_hk_ni_tri_strips_data_set_at(
                u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            interlocked_doubles(e);
            e.register(DELETE_SLOT, nothing);
            e.register(RAW_ALLOCATE, |e, a| {
                let block = e.mem.alloc(a[0]);
                for offset in (0..a[0]).step_by(4) {
                    e.mem.set_u32(block + offset, 0);
                }
                Ret {
                    eax: block,
                    ..Ret::default()
                }
            });
            e.register(FREE_BUFFER, nothing);
            e.register(MEMORY_DEALLOCATE, nothing);
            e.register(OPERATOR_DELETE, nothing);

            let object = ni_object(e, 1, DELETE_SLOT);
            let array = array(e, 8, &[(0, 0), (object, 3)]);
            let filled = pair(e, object, 8);
            let _empty = pair(e, 0, 0);
            args![array, 2u32, filled].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_scalar_deleting_destructor_frees_the_aligned_block() {
        Diff::new(entry!(0x00ca_4a90, service_ops::hknitristripsshape::the_scalar_deleting_destructor_frees_the_aligned_block(u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{




        interlocked_doubles(e);
        e.register(DELETE_SLOT, nothing);
        e.register(RAW_ALLOCATE, |e, a| {
            let block = e.mem.alloc(a[0]);
            for offset in (0..a[0]).step_by(4) {
                e.mem.set_u32(block + offset, 0);
            }
            Ret {
                eax: block,
                ..Ret::default()
            }
        });
        e.register(FREE_BUFFER, nothing);
        e.register(MEMORY_DEALLOCATE, nothing);
        e.register(OPERATOR_DELETE, nothing);

        let this = e.mem.alloc(0xd0) + 0x10;
        e.mem.set_u8(this - 1, 6);
args![this, 0u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_next_valid_triangle_skips_degenerate_ones() {
        Diff::new(entry!(0x00ca_4ac0, service_ops::hknitristripsshape::the_next_valid_triangle_skips_degenerate_ones(Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let indices = e.mem.alloc(0x20);
        for (i, v) in [0u16, 1, 2, 3, 4, 5, 5, 6, 7].iter().enumerate() {
            e.mem.set_u16(indices + 2 * i as u32, *v);
        }
        let lengths = e.mem.alloc(8);
        e.mem.set_u16(lengths, 5);
        e.mem.set_u16(lengths + 2, 4);
        let data = e.mem.alloc(0x60);
        e.mem.set_u16(data + 0x40, 5);
        e.mem.set_u16(data + 0x44, 2);
        e.mem.set_u32(data + 0x48, lengths);
        e.register_double(GET_STRIP_LISTS, move |_, a| {
            assert_eq!(a[0], data);
            Ret {
                eax: indices,
                ..Ret::default()
            }
        });
        let table = e.mem.alloc(8);
        e.mem.set_u32(table, data);
        let shape = e.mem.alloc(0xb0);
        e.mem.set_u32(shape + 0x98, table);
        e.mem.set_u32(shape + 0xa0, 1);
        let ( _, sub) = (shape, shape + 0x10);
args![sub, 2u32].to_vec()
}).run().assert_same();
    }
}

mod bhkpackednitristripsshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops::layouts::BhkPackedNiTriStripsShape;
    use engine_typed::havok::{service_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const CLONE_LOCK: u32 = 0x00c8_76f0;
    const CLONE_UNLOCK: u32 = 0x00c8_7700;
    const DISPLAY_SCALE: u32 = 0x011b_1864;
    const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
    const OBJECT_COUNT: u32 = 0x0126_82d8;
    const OPERATOR_NEW: u32 = 0x00aa_13e0;
    const REF_OBJECT_CONSTRUCTOR: u32 = 0x00c8_7c30;
    const SERIALIZABLE_COUNT: u32 = 0x0126_80f8;
    const SHAPE_COUNT: u32 = 0x0126_86d0;
    const UNIT_SCALE: u32 = 0x0101_2068;
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    fn shape_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> Ptr<BhkPackedNiTriStripsShape> {
        Ptr::new(object_with_slots(e, 0x14, slots))
    }
    fn object_with_slots(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x100);
        for (slot, target) in slots {
            e.mem.set_u32(table + slot, *target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }
    const HAVOK_COPY_CINFO: u32 = 0x00ca_3b20;
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
    const SHAPE_COPY_CINFO: u32 = 0x00c8_4e20;
    fn shape(e: &mut Engine) -> Ptr<BhkPackedNiTriStripsShape> {
        e.new_object::<BhkPackedNiTriStripsShape>()
    }
    const MEMORY_MANAGER_FREE: u32 = 0x00aa_4060;
    const ARRAY_ALLOCATE: u32 = 0x00aa_1070;
    const ATTACH_PROPERTY: u32 = 0x0043_9410;
    const FIXED_STRING_CREATE: u32 = 0x00a5_b690;
    const MATERIAL_PROPERTY_CONSTRUCT: u32 = 0x00a7_5650;
    const OPERATOR_DELETE: u32 = 0x00aa_10f0;
    const SET_DATA: u32 = 0x00a6_6b30;
    const SET_NAME: u32 = 0x00a5_b950;
    const SET_TRIANGLES: u32 = 0x00a7_b700;
    const TRI_SHAPE_CONSTRUCT: u32 = 0x00a7_4480;
    const TRI_SHAPE_DATA_CONSTRUCT: u32 = 0x00a7_b690;
    fn display_scene(e: &mut Engine) -> (Ptr<BhkPackedNiTriStripsShape>, u32) {
        e.map(STRING_BLOCK, 0x20);
        e.mem.set_u32(STRING_BLOCK, 5);
        e.mem.set_f32(DISPLAY_SCALE, 0.5);
        let (havok, data) = havok_with_parts(e, &[(0, 4, 0), (0, 3, 0)]);
        e.mem.set_f32(havok + 0x90, -3.0);
        let triangle_block = e.mem.alloc(8 * TRIANGLES.len() as u32);
        for (index, (a, b, c)) in TRIANGLES.iter().enumerate() {
            let record = triangle_block + 8 * index as u32;
            e.mem.set_u16(record, *a);
            e.mem.set_u16(record + 2, *b);
            e.mem.set_u16(record + 4, *c);
        }
        let vertex_block = e.mem.alloc(12 * 7);
        for n in 0..7u32 {
            e.mem.set_f32(vertex_block + 12 * n, n as f32);
            e.mem.set_f32(vertex_block + 12 * n + 4, 10.0 + n as f32);
            e.mem.set_f32(vertex_block + 12 * n + 8, 20.0);
        }
        e.mem.set_u32(data + 8, TRIANGLES.len() as u32);
        e.mem.set_u32(data + 0x14, triangle_block);
        e.mem.set_u32(data + 0x18, vertex_block);
        let this = shape(e);
        e.set(this, BhkPackedNiTriStripsShape::phkObject, Ptr::new(havok));
        let node = object_with_slots(e, 0x40, &[(0xdc, 0x7000_00dc)]);
        (this, node)
    }
    fn install_display_doubles(e: &mut Engine) {
        e.register(OPERATOR_NEW, |e, a| ret(e.mem.alloc(a[0])));
        e.register(MEMORY_MANAGER_ALLOCATE, |e, a| ret(e.mem.alloc(a[1])));
        e.register(TRI_SHAPE_DATA_CONSTRUCT, |_, a| ret(a[0]));
        e.register(TRI_SHAPE_CONSTRUCT, |_, a| ret(a[0]));
        e.register(MATERIAL_PROPERTY_CONSTRUCT, |_, a| ret(a[0]));
        e.register(SET_DATA, |_, _| ret(0));
        e.register(SET_TRIANGLES, |_, _| ret(0));
        e.register(FIXED_STRING_CREATE, |_, _| ret(STRING_HANDLE));
        e.register(SET_NAME, |_, _| ret(0));
        e.register(ATTACH_PROPERTY, |_, _| ret(0));
        e.register(0x7000_00dc, |_, _| ret(0));
    }
    const STRING_BLOCK: u32 = 0x7800_0000;
    const STRING_HANDLE: u32 = STRING_BLOCK + 8;
    const TRIANGLES: [(u16, u16, u16); 3] = [(0, 1, 2), (1, 2, 3), (4, 5, 6)];
    fn havok_with_parts(e: &mut Engine, parts: &[(u32, u32, u32)]) -> (u32, u32) {
        let havok = e.mem.alloc(0xb0);
        let data = e.mem.alloc(0x40);
        let table = e.mem.alloc(12 * parts.len() as u32 + 12);
        for (index, (word, vertices, material)) in parts.iter().enumerate() {
            let record = table + 12 * index as u32;
            e.mem.set_u32(record, *word);
            e.mem.set_u32(record + 4, *vertices);
            e.mem.set_u32(record + 8, *material);
        }
        e.mem.set_u16(data + 0x10, parts.len() as u16);
        e.mem.set_u32(data + 0x24, table);
        e.mem.set_u32(havok + 0x84, data);
        (havok, data)
    }
    #[test]
    fn bhk_packed_ni_tri_strips_shape_create_clone() {
        Diff::new(entry!(0x00ca_56b0, service_ops::bhkpackednitristripsshape::bhk_packed_ni_tri_strips_shape_create_clone(Ptr<BhkPackedNiTriStripsShape>, Ptr) -> Ptr<BhkPackedNiTriStripsShape>)).goes_by_address(&[0x00c8_76f0,0x00c8_7700]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(SERIALIZABLE_COUNT, 4);
        e.map(SHAPE_COUNT, 4);
        e.map(OBJECT_COUNT, 0x10);
        e.map(UNIT_SCALE, 4);
        e.map(DISPLAY_SCALE, 4);
        e.map(0x0109_b220, 4);
        e.mem.set_u32(0x0109_b220, 0x9000);
        e.mem.set_f32(UNIT_SCALE, 1.0);
        e.register(INTERLOCKED_INCREMENT, |e, a| {
            let value = e.mem.u32(a[0]).wrapping_add(1);
            e.mem.set_u32(a[0], value);
            ret(value)
        });
        e.register(0x00fd_f1c4, |e, a| {
            let value = e.mem.u32(a[0]).wrapping_sub(1);
            e.mem.set_u32(a[0], value);
            ret(value)
        });


        e.register(CLONE_LOCK, |_, _| ret(0));
        e.register(CLONE_UNLOCK, |_, _| ret(0));
        e.register(REF_OBJECT_CONSTRUCTOR, |_, _| ret(0));
        let block = e.mem.alloc(0x14);
        e.register_double(OPERATOR_NEW, move |_, _| ret(block));
        let word = e.tls() + 0x2b4;
        e.mem.set_u32(word, 0x33);
        let seen = Rc::new(RefCell::new(0));
        let during = seen.clone();
        e.register_double(0x7000_00c4, move |e, _| {
            *during.borrow_mut() = e.mem.u32(word);
            ret(0)
        });
        let this = shape_with_slots(e, &[(0xc4, 0x7000_00c4)]);
args![this, 0x6000u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn bhk_packed_ni_tri_strips_shape_create_cinfo() {
        Diff::new(entry!(0x00ca_57a0, service_ops::bhkpackednitristripsshape::bhk_packed_ni_tri_strips_shape_create_cinfo(Ptr<BhkPackedNiTriStripsShape>, Ptr) -> Ptr)).goes_by_address(&[0x00ca_5580,0x00ca_5360]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(SERIALIZABLE_COUNT, 4);
        e.map(SHAPE_COUNT, 4);
        e.map(OBJECT_COUNT, 0x10);
        e.map(UNIT_SCALE, 4);
        e.map(DISPLAY_SCALE, 4);
        e.map(0x0109_b220, 4);
        e.mem.set_u32(0x0109_b220, 0x9000);
        e.mem.set_f32(UNIT_SCALE, 1.0);
        e.register(INTERLOCKED_INCREMENT, |e, a| {
            let value = e.mem.u32(a[0]).wrapping_add(1);
            e.mem.set_u32(a[0], value);
            ret(value)
        });
        e.register(0x00fd_f1c4, |e, a| {
            let value = e.mem.u32(a[0]).wrapping_sub(1);
            e.mem.set_u32(a[0], value);
            ret(value)
        });


        let word = e.tls() + 0x2b4;
        e.mem.set_u32(word, 0x33);
        let raw = e.mem.alloc(0x60) + 5;
        e.register_double(MEMORY_MANAGER_ALLOCATE, move |_, a| {
            assert_eq!(a, [MEMORY_MANAGER, 0x30]);
            ret(raw)
        });
        e.register(SHAPE_COPY_CINFO, |_, _| ret(0));
        e.register(HAVOK_COPY_CINFO, |_, _| ret(0));
        let this = shape(e);
        let havok = e.mem.alloc(0xb0);
        e.set(this, BhkPackedNiTriStripsShape::phkObject, Ptr::new(havok));
        let created = e.mem.alloc(4);
        e.mem.set_u8(created, 0xee);
args![this, created].to_vec()
}).run().assert_same();
    }

    #[test]
    fn kill_cinfo_frees_the_info_only_when_asked() {
        Diff::new(entry!(
            0x00ca_5a80,
            service_ops::bhkpackednitristripsshape::kill_cinfo_frees_the_info_only_when_asked(
                Ptr<BhkPackedNiTriStripsShape>,
                u32,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(SERIALIZABLE_COUNT, 4);
            e.map(SHAPE_COUNT, 4);
            e.map(OBJECT_COUNT, 0x10);
            e.map(UNIT_SCALE, 4);
            e.map(DISPLAY_SCALE, 4);
            e.map(0x0109_b220, 4);
            e.mem.set_u32(0x0109_b220, 0x9000);
            e.mem.set_f32(UNIT_SCALE, 1.0);
            e.register(INTERLOCKED_INCREMENT, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_add(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });
            e.register(0x00fd_f1c4, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });

            e.register(MEMORY_MANAGER_FREE, |_, _| ret(0));
            let word = e.tls() + 0x2b4;
            e.mem.set_u32(word, 0x33);
            let block = e.mem.alloc(0x60);
            let cinfo = block + 9;
            e.mem.set_u8(cinfo - 1, 9);
            let this = shape(e);
            e.set(this, BhkPackedNiTriStripsShape::pInfo, Ptr::new(cinfo));
            args![this, 0x100u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_packed_ni_tri_strips_shape_build_display_geometry() {
        Diff::new(entry!(0x00ca_5da0, service_ops::bhkpackednitristripsshape::bhk_packed_ni_tri_strips_shape_build_display_geometry(Ptr<BhkPackedNiTriStripsShape>, Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(SERIALIZABLE_COUNT, 4);
        e.map(SHAPE_COUNT, 4);
        e.map(OBJECT_COUNT, 0x10);
        e.map(UNIT_SCALE, 4);
        e.map(DISPLAY_SCALE, 4);
        e.map(0x0109_b220, 4);
        e.mem.set_u32(0x0109_b220, 0x9000);
        e.mem.set_f32(UNIT_SCALE, 1.0);
        e.register(INTERLOCKED_INCREMENT, |e, a| {
            let value = e.mem.u32(a[0]).wrapping_add(1);
            e.mem.set_u32(a[0], value);
            ret(value)
        });
        e.register(0x00fd_f1c4, |e, a| {
            let value = e.mem.u32(a[0]).wrapping_sub(1);
            e.mem.set_u32(a[0], value);
            ret(value)
        });


        install_display_doubles(e);
        let allocated = Rc::new(RefCell::new(Vec::new()));
        let sink = allocated.clone();
        e.register_double(ARRAY_ALLOCATE, move |e, a| {
            let block = e.mem.alloc(a[0]);
            sink.borrow_mut().push(block);
            ret(block)
        });
        e.register(OPERATOR_DELETE, |_, _| ret(0));
        let word = e.tls() + 0x2b4;
        e.mem.set_u32(word, 0x33);
        let (this, node) = display_scene(e);
        let colour = e.mem.alloc(0xc);
        for (index, value) in [0x3f00_0000u32, 0x3f80_0000, 0x4000_0000]
            .into_iter()
            .enumerate()
        {
            e.mem.set_u32(colour + 4 * index as u32, value);
        }
args![this, node, colour].to_vec()
}).run().assert_same();
    }
}

mod bhknitristripsshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use engine_typed::havok::service_ops::layouts::BhkNiTriStripsShape;
    use std::cell::RefCell;
    use std::rc::Rc;
    const CINFO_FLOAT: u32 = 0x010c_72c0;
    const CLONE_LOCK: u32 = 0x00c8_76f0;
    const CLONE_UNLOCK: u32 = 0x00c8_7700;
    const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
    const LOGGER: u32 = 0x0126_8360;
    const OPERATOR_NEW: u32 = 0x00aa_13e0;
    const REF_OBJECT_CONSTRUCTOR: u32 = 0x00c8_7c30;
    const SERIALIZABLE_COUNT: u32 = 0x0126_80f8;
    const SHAPE_COUNT: u32 = 0x0126_86d0;
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    fn shape_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> Ptr<BhkNiTriStripsShape> {
        Ptr::new(object_with_slots(e, 0x14, slots))
    }
    fn object_with_slots(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x100);
        for (slot, target) in slots {
            e.mem.set_u32(table + slot, *target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const OBJECT_LOAD_BINARY: u32 = 0x00a5_d610;
    const OSTREAM_CONSTRUCT: u32 = 0x00cc_0500;
    const OSTREAM_DESTRUCT: u32 = 0x00cc_00e0;
    const OSTREAM_WRITE_TEXT: u32 = 0x00cc_01c0;
    const STREAM_READ_MULTIPLE_LINK_IDS: u32 = 0x00a6_4670;
    const WARNING_END: u32 = 0x010c_7878;
    const WARNING_FILE: u32 = 0x010c_784c;
    const WARNING_MIDDLE: u32 = 0x010c_7854;
    fn cinfo_fixture(e: &mut Engine) -> u32 {
        let cinfo = e.mem.alloc(0x40);
        e.mem.set_u32(cinfo + 0x1c, 1);
        cinfo
    }
    fn install_logging_doubles(e: &mut Engine) -> Rc<RefCell<Vec<String>>> {
        let texts = Rc::new(RefCell::new(Vec::new()));
        e.register(OSTREAM_CONSTRUCT, |_, _| ret(0));
        e.register(OSTREAM_DESTRUCT, |_, _| ret(0));
        let log = texts.clone();
        e.register_double(OSTREAM_WRITE_TEXT, move |e, a| {
            let text = String::from_utf8(e.mem.cstr(a[1])).unwrap();
            log.borrow_mut().push(text);
            ret(a[0])
        });
        texts
    }
    fn stream_fixture(e: &mut Engine, version: u32, read: u32, write: u32) -> (u32, u32) {
        let stream = object_with_slots(e, 0x260, &[(0x30, 0x7000_0030)]);
        let io = e.mem.alloc(0x20);
        e.mem.set_u32(stream + 4, version);
        e.mem.set_u32(stream + 0x24c, io);
        e.mem.set_u32(stream + 0x250, io);
        e.mem.set_u32(io + 4, 10);
        e.mem.set_u32(io + 8, read);
        e.mem.set_u32(io + 0xc, write);
        (stream, io)
    }
    #[test]
    fn bhk_ni_tri_strips_shape_create_clone() {
        Diff::new(entry!(
            0x00ca_6990,
            service_ops::bhknitristripsshape::bhk_ni_tri_strips_shape_create_clone(
                Ptr<BhkNiTriStripsShape>,
                Ptr,
            )
                -> Ptr<
                BhkNiTriStripsShape,
            >
        ))
        .goes_by_address(&[0x00c8_76f0, 0x00c8_7700])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(SERIALIZABLE_COUNT, 4);
            e.map(SHAPE_COUNT, 4);
            e.map(0x0126_82e0, 0x20);
            e.map(CINFO_FLOAT, 4);
            e.map(LOGGER, 4);
            e.map(0x0109_b220, 4);
            e.mem.set_u32(0x0109_b220, 0x9000);
            e.mem.set_u32(CINFO_FLOAT, 0x3dcc_cccd);
            e.register(INTERLOCKED_INCREMENT, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_add(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });
            e.register(0x00fd_f1c4, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });

            e.register(CLONE_LOCK, |_, _| ret(0));
            e.register(CLONE_UNLOCK, |_, _| ret(0));
            e.register(REF_OBJECT_CONSTRUCTOR, |_, _| ret(0));
            let block = e.mem.alloc(0x14);
            e.register_double(OPERATOR_NEW, move |_, _| ret(block));
            let word = e.tls() + 0x2b4;
            e.mem.set_u32(word, 0x33);
            let seen = Rc::new(RefCell::new(0));
            let during = seen.clone();
            e.register_double(0x7000_00c4, move |e, _| {
                *during.borrow_mut() = e.mem.u32(word);
                ret(0)
            });
            let this = shape_with_slots(e, &[(0xc4, 0x7000_00c4)]);
            args![this, 0x6000u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_ni_tri_strips_shape_load_binary() {
        Diff::new(entry!(
            0x00ca_7a70,
            service_ops::bhknitristripsshape::bhk_ni_tri_strips_shape_load_binary(
                Ptr<BhkNiTriStripsShape>,
                Ptr,
            )
        ))
        .goes_by_address(&[
            0x00cc_0500,
            0x00cc_01c0,
            0x00cc_00e0,
            0x00ca_7310,
            0x00c8_5750,
            0x00ca_73c0,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(SERIALIZABLE_COUNT, 4);
            e.map(SHAPE_COUNT, 4);
            e.map(0x0126_82e0, 0x20);
            e.map(CINFO_FLOAT, 4);
            e.map(LOGGER, 4);
            e.map(0x0109_b220, 4);
            e.mem.set_u32(0x0109_b220, 0x9000);
            e.mem.set_u32(CINFO_FLOAT, 0x3dcc_cccd);
            e.register(INTERLOCKED_INCREMENT, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_add(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });
            e.register(0x00fd_f1c4, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });

            let _texts = install_logging_doubles(e);
            e.register(OBJECT_LOAD_BINARY, |_, _| ret(0));
            e.register(STREAM_READ_MULTIPLE_LINK_IDS, |_, _| ret(0));
            let logger = object_with_slots(e, 0x20, &[(0xc, 0x7000_000c)]);
            e.mem.set_u32(LOGGER, logger);
            e.register(0x7000_000c, |_, _| ret(0));
            e.map(0x010c_7800, 0x100);
            e.mem.set_cstr(WARNING_FILE, b"File ");
            e.mem
                .set_cstr(WARNING_MIDDLE, b" contains an old bhkpMeshShape! ");
            e.mem.set_cstr(WARNING_END, b" re-export\n");
            let router = e.mem.alloc(0x20);
            let allocator = object_with_slots(e, 0x20, &[]);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(router));

            e.register(0x7000_0008, |e, a| {
                e.mem.set_u32(a[1], 0x30);
                ret(0xc0)
            });
            let cinfo = cinfo_fixture(e);
            e.register_double(0x7000_00b4, move |_, _| ret(cinfo));
            let this = shape_with_slots(e, &[(0xb4, 0x7000_00b4)]);
            e.set(this, BhkNiTriStripsShape::eMaterial, 0x77);
            let (stream, _) = stream_fixture(e, 0, 0x7000_0008, 0);
            e.mem.set_u8(stream + 0x1e5, 1);
            e.mem.set_cstr(stream + 8, b"scene");
            e.mem.set_cstr(stream + 0xe0, b"x.nif");
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkcolor {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    const COLOR_SCALE: u32 = 0x0101_e568;
    const FLOAT_TO_INT: u32 = 0x00cb_fef0;
    #[test]
    fn hk_color_rgb_from_floats() {
        Diff::new(entry!(0x00ca_bb30, service_ops::hkcolor::hk_color_rgb_from_floats(f32, f32, f32, f32) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0101_e000, 0x1000);
        e.set_global(COLOR_SCALE, 255.0f64);
        e.register(FLOAT_TO_INT, |_, a| Ret {
            eax: f32::from_bits(a[0]) as i32 as u32,
            ..Ret::default()
        });


args![1.0f32, 0.5f32, 0.25f32, 0.0f32].to_vec()
}).goes_by_address(&[0x00ca_bb00]).run().assert_same();
    }
}

mod hkstringptr {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops::layouts::HkStringPtr;
    use engine_typed::havok::{service_ops, HAVOK};
    const EMPTY_STRING_WORD: u32 = 0x0126_8358;
    const EMPTY: u32 = 0x00ab_0010;
    #[test]
    fn assign() {
        Diff::new(entry!(
            0x00cb_0b10,
            service_ops::hkstringptr::assign(i32, Ptr, Ptr<HkStringPtr>)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            e.set_global(EMPTY_STRING_WORD, EMPTY);

            let this = e.mem.alloc(4);

            e.mem.set_u32(this, 0x5001);
            args![-1i32, 0x5000u32, this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkmonitorstream {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    const GET_MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MONITOR_STREAM_TLS_INDEX: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const TLS_SET_VALUE: u32 = 0x00fd_f04c;
    fn install(e: &mut Engine) -> u32 {
        e.map(0x0126_8000, 0x1000);
        e.set_global(MONITOR_STREAM_TLS_INDEX, 9u32);
        e.put_vtable(0x4400_0000, &[0, 0, 0x4500_0008, 0x4500_000c, 0x4500_0010]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x4400_0000);
        let router = e.mem.alloc(0x24);
        e.mem.set_u32(router + 0x14, allocator);
        e.register_double(GET_MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(0x4500_0008, |_, _| Ret::default());
        e.register(0x4500_000c, |e, a| {
            let requested = e.mem.u32(a[1]);
            e.mem.set_u32(a[1], requested + 0x10);
            Ret {
                eax: 0x6000_0000,
                ..Ret::default()
            }
        });
        e.register(0x4500_0010, |_, _| Ret::default());
        e.register(TLS_SET_VALUE, |_, _| Ret::default());
        e.register(TLS_GET_VALUE, |_, a| Ret {
            eax: 0x7000_0000 + a[0],
            ..Ret::default()
        });
        allocator
    }
    fn stream(e: &mut Engine, start: u32, end: u32, owned: u8) -> u32 {
        let stream = e.mem.alloc(0x14);
        e.mem.set_u32(stream, start);
        e.mem.set_u32(stream + 4, start + 0x20);
        e.mem.set_u32(stream + 8, end);
        e.mem.set_u32(stream + 0xc, end.wrapping_sub(0x20));
        e.mem.set_u8(stream + 0x10, owned);
        stream
    }
    #[test]
    fn hk_monitor_stream_resize() {
        Diff::new(entry!(
            0x00cb_0e50,
            service_ops::hkmonitorstream::hk_monitor_stream_resize(Ptr, i32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            install(e);
            let s = stream(e, 0x6000, 0x6100, 1);

            args![s, 0x100i32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkstring {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    const EASY_ALLOC: u32 = 0x00c8_5690;
    fn answer(e: &mut Engine, address: u32, value: u32) {
        e.register_double(address, move |_, _| Ret {
            eax: value,
            ..Ret::default()
        });
    }
    fn put_string(e: &mut Engine, text: &[u8]) -> u32 {
        let address = e.mem.alloc(text.len() as u32 + 8);
        for (i, byte) in text.iter().enumerate() {
            e.mem.set_u8(address + i as u32, *byte);
        }
        e.mem.set_u8(address + text.len() as u32, 0);
        address
    }
    const EASY_FREE: u32 = 0x00c8_56c0;
    const GET_MEMORY_ROUTER: u32 = 0x00c8_5750;
    #[test]
    fn allocates_length_plus_one_and_copies() {
        Diff::new(entry!(0x00cb_1160, service_ops::hkstring::allocates_length_plus_one_and_copies(Ptr, u32) -> Ptr)).goes_by_address(&[0x00cb_10d0,0x00c8_5690,0x00cb_1090]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let block = e.mem.alloc(16);
        answer(e, EASY_ALLOC, block);

        let text = put_string(e, b"hello");
args![text, 0xa110cu32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_string_str_free() {
        Diff::new(entry!(
            0x00cb_13c0,
            service_ops::hkstring::hk_string_str_free(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00cb_1190])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let router = e.mem.alloc(0x24);
            e.mem.set_u32(router + 0x10, 0xa110c);
            answer(e, GET_MEMORY_ROUTER, router);
            answer(e, EASY_FREE, 0);

            args![0x5000u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkmap {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops::layouts::HkMapBase;
    use engine_typed::havok::{service_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    fn allocator(e: &mut Engine) -> (Ptr, AllocatorLog) {
        let log: AllocatorLog = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x10);
        e.mem.set_u32(vtable + 4, 0x0900_0004);
        e.mem.set_u32(vtable + 8, 0x0900_0008);
        let object = e.mem.alloc(8);
        e.mem.set_u32(object, vtable);
        let allocate_log = Rc::clone(&log);
        e.register_double(0x0900_0004, move |e, a| {
            allocate_log.borrow_mut().push((4, a[1], 0));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let free_log = Rc::clone(&log);
        e.register_double(0x0900_0008, move |_, a| {
            free_log.borrow_mut().push((8, a[1], a[2]));
            Ret::default()
        });
        (Ptr::new(object), log)
    }
    fn buffer_map(e: &mut Engine, slots: u32) -> Ptr<HkMapBase> {
        let this = e.new_object::<HkMapBase>();
        let storage = e.mem.alloc(slots * 16);
        e.call(0x00cb_1b80, &args![this, storage, slots * 16]);
        this
    }
    type AllocatorLog = Rc<RefCell<Vec<(u32, u32, u32)>>>;
    #[test]
    fn hk_map_base_clear_and_deallocate() {
        Diff::new(entry!(
            0x00cb_1e40,
            service_ops::hkmap::hk_map_base_clear_and_deallocate(Ptr<HkMapBase>, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (alloc, _log) = allocator(e);
            let map = buffer_map(e, 8);
            args![map, alloc].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkrigidbodyt {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
    const RIGID_BODY_DESTRUCT: u32 = 0x00c8_e9c0;
    const RIGID_BODY_KILL: u32 = 0x00c8_da40;
    const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
    const REF_OBJECT_CONSTRUCT: u32 = 0x00c8_7c30;
    #[test]
    fn bhk_rigid_body_t_scalar_deleting_destructor() {
        Diff::new(entry!(0x00cb_30a0, service_ops::bhkrigidbodyt::bhk_rigid_body_t_scalar_deleting_destructor(Ptr, u32) -> Ptr)).goes_by_address(&[0x00cb_2ff0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);


        e.register(RIGID_BODY_KILL, |_, _| Ret::default());
        e.register(RIGID_BODY_DESTRUCT, |_, _| Ret::default());
        e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
        let block = e.mem.alloc(0x60);
        let this = block + 5;
        e.mem.set_u8(this - 1, 5);
args![this, 0xfffe_u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn allocates_an_aligned_block_and_constructs_it() {
        Diff::new(entry!(0x00cb_39d0, service_ops::bhkrigidbodyt::allocates_an_aligned_block_and_constructs_it() -> Ptr)).goes_by_address(&[0x00cb_3860]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);


        e.register(REF_OBJECT_CONSTRUCT, |_, _| Ret::default());
        let area = e.mem.alloc(0x200);
        let aligned = (area + 0xf) & !0xf;
        e.register_double(MEMORY_ALLOCATE, move |_, _| (aligned + 5).into_ret());
args![].to_vec()
}).run().assert_same();
    }
}

mod hkpworldoperationutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const ISLAND_DIRTY_INDEX: u32 = 0x22;
    const ISLAND_INDEX: u32 = 0x20;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const WORLD_INACTIVE_ISLANDS: u32 = 0x34;
    const ALLOCATE: u32 = 0x0200_0100;
    const ALLOCATOR_VTABLE: u32 = 0x0200_0000;
    const FREE: u32 = 0x0200_0110;
    const OBJECT_SLOT_10: u32 = 0x0200_0300;
    const OBJECT_SLOT_14: u32 = 0x0200_0304;
    const OBJECT_SLOT_18: u32 = 0x0200_0308;
    const OBJECT_SLOT_1C: u32 = 0x0200_030c;
    const OBJECT_SLOT_20: u32 = 0x0200_0310;
    const OBJECT_SLOT_2C: u32 = 0x0200_0314;
    const OBJECT_SLOT_64: u32 = 0x0200_0318;
    const OBJECT_SLOT_6C: u32 = 0x0200_031c;
    const OBJECT_VTABLE: u32 = 0x0200_0200;
    fn word_array(e: &mut Engine, header: u32, values: &[u32]) {
        let data = e.mem.alloc(values.len() as u32 * 4 + 4);
        for (i, v) in values.iter().enumerate() {
            e.mem.set_u32(data + i as u32 * 4, *v);
        }
        e.mem.set_u32(header, data);
        e.mem.set_u32(header + 4, values.len() as u32);
        e.mem.set_u32(header + 8, values.len() as u32 | 0x8000_0000);
    }
    #[test]
    fn fills_the_hole_with_the_last_island() {
        Diff::new(entry!(
            0x00cb_4000,
            service_ops::hkpworldoperationutil::fills_the_hole_with_the_last_island(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00cb_3fd0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let router = e.mem.alloc(0x20);
            let allocator = e.mem.alloc(0x10);
            let stack = e.mem.alloc(0x1000);
            e.mem.set_u32(router, stack);
            e.mem.set_u32(router + 0x10, allocator);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
            e.put_vtable(ALLOCATOR_VTABLE, &[0, ALLOCATE, 0, 0, FREE]);
            e.register(ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(FREE, |_, _| 0u32.into_ret());
            e.register_double(MEMORY_ROUTER, move |_, _| router.into_ret());
            e.register(ARRAY_RESERVE_MORE, |e, a| {
                let (array, element) = (a[1], a[2]);
                let size = e.mem.u32(array + 4);
                let capacity = ((e.mem.u32(array + 8) & 0x3fff_ffff) * 2).max(4);
                let fresh = e.mem.alloc(capacity * element);
                let old = e.mem.bytes(e.mem.u32(array), size * element);
                e.mem.write(fresh, &old);
                e.mem.set_u32(array, fresh);
                e.mem.set_u32(array + 8, capacity);
                0u32.into_ret()
            });

            let mut words = vec![0u32; 28];
            words[0x10 / 4] = OBJECT_SLOT_10;
            words[0x14 / 4] = OBJECT_SLOT_14;
            words[0x18 / 4] = OBJECT_SLOT_18;
            words[0x1c / 4] = OBJECT_SLOT_1C;
            words[0x20 / 4] = OBJECT_SLOT_20;
            words[0x2c / 4] = OBJECT_SLOT_2C;
            words[0x64 / 4] = OBJECT_SLOT_64;
            words[0x6c / 4] = OBJECT_SLOT_6C;
            e.put_vtable(OBJECT_VTABLE, &words);
            for slot in [
                OBJECT_SLOT_10,
                OBJECT_SLOT_14,
                OBJECT_SLOT_18,
                OBJECT_SLOT_1C,
                OBJECT_SLOT_20,
                OBJECT_SLOT_2C,
                OBJECT_SLOT_64,
                OBJECT_SLOT_6C,
            ] {
                e.register(slot, |_, _| 0u32.into_ret());
            }
            let _ = router;
            let world = e.mem.alloc(0x350);
            let islands: Vec<u32> = (0..3).map(|_| e.mem.alloc(0x6c)).collect();
            for (i, island) in islands.iter().enumerate() {
                e.mem.set_u16(island + ISLAND_INDEX, i as u16);
                e.mem.set_u16(island + ISLAND_DIRTY_INDEX, 0xffff);
            }

            let list = e.mem.alloc(12);
            word_array(e, list, &islands);
            e.mem
                .set_u32(world + WORLD_INACTIVE_ISLANDS, e.mem.u32(list));
            e.mem.set_u32(world + WORLD_INACTIVE_ISLANDS + 4, 3);
            args![world, islands[0]].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkmultisphereshape {
    const SCOPE_WORD: u32 = 0x02b4;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const ARRAYS_EQUAL: u32 = 0x00cf_08c0;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const SHAPE_COPY_CINFO: u32 = 0x00c8_4e20;
    const SHAPE_IS_EQUAL: u32 = 0x00c8_4dc0;
    pub(crate) type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    pub(crate) const FREE_TARGET: u32 = 0x0900_0010;
    pub(crate) fn record(e: &mut Engine, addr: u32, eax: u32, log: &Calls) {
        let log = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            log.borrow_mut().push((addr, a.to_vec()));
            ret(eax)
        });
    }
    fn reserve_double(e: &mut Engine, log: &Calls, buffers: &Rc<RefCell<Vec<u32>>>) {
        let log = Rc::clone(log);
        let buffers = Rc::clone(buffers);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            log.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
            let buffer = e.mem.alloc(0x100);
            buffers.borrow_mut().push(buffer);
            e.mem.set_u32(a[1], buffer);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
    }
    pub(crate) fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    fn wrapper(e: &mut Engine, spheres: &[[f32; 4]], slots: &[(u32, u32)]) -> (u32, u32) {
        let this = vobject(e, 0x14, slots);
        let havok = e.mem.alloc(0x30 + 0x10 * spheres.len() as u32);
        e.mem.set_u32(havok + 0x10, spheres.len() as u32);
        for (index, sphere) in spheres.iter().enumerate() {
            for (lane, value) in sphere.iter().enumerate() {
                let at = havok + 0x20 + 0x10 * index as u32 + 4 * lane as u32;
                e.mem.set_f32(at, *value);
            }
        }
        e.mem.set_u32(this + 8, havok);
        (this, havok)
    }
    pub(crate) fn vobject(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x400);
        for (slot, target) in slots {
            e.mem.set_u32(table + slot, *target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }
    pub(crate) const POOL_ALLOCATE: u32 = 0x00aa_3e40;
    #[test]
    fn bhk_multi_sphere_shape_is_equal() {
        Diff::new(entry!(0x00cb_8150, service_ops::bhkmultisphereshape::bhk_multi_sphere_shape_is_equal(Ptr, u32) -> u8)).goes_by_address(&[0x00cb_7c60,0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let block = e.mem.alloc(0x100);
        let heap = e.mem.alloc(0x10);
        let table = e.mem.alloc(0x20);
        e.mem.set_u32(heap, table);
        e.mem.set_u32(table + 4, 0x0900_0004);
        e.mem.set_u32(table + 0x10, FREE_TARGET);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, heap);
        e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
        e.register_double(0x0900_0004, move |_, a| {
            assert_eq!(a[0], heap);
            ret(block)
        });
        let word = e.tls() + SCOPE_WORD;
        e.mem.set_u32(word, 0x77);
        let ( _word, _) = (word, block);
        let log: Calls = Rc::default();
        let buffers: Rc<RefCell<Vec<u32>>> = Rc::default();
        let base = Rc::new(Cell::new(1u32));
        let answer = Rc::clone(&base);
        let base_log = Rc::clone(&log);
        e.register_double(SHAPE_IS_EQUAL, move |_, a| {
            base_log.borrow_mut().push((SHAPE_IS_EQUAL, a.to_vec()));
            ret(answer.get())
        });
        record(e, SHAPE_COPY_CINFO, 0, &log);
        record(e, ARRAYS_EQUAL, 1, &log);
        record(e, FREE_TARGET, 0, &log);
        reserve_double(e, &log, &buffers);
        let (this, _) = wrapper(e, &[[1.0; 4], [2.0; 4]], &[]);
        let (other, _) = wrapper(e, &[[1.0; 4], [2.0; 4]], &[]);
args![this, other].to_vec()
}).run().assert_same();
    }

    #[test]
    fn bhk_multi_sphere_shape_create_cinfo() {
        Diff::new(entry!(0x00cb_8270, service_ops::bhkmultisphereshape::bhk_multi_sphere_shape_create_cinfo(Ptr, Ptr) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let block = e.mem.alloc(0x100);
        let heap = e.mem.alloc(0x10);
        let table = e.mem.alloc(0x20);
        e.mem.set_u32(heap, table);
        e.mem.set_u32(table + 4, 0x0900_0004);
        e.mem.set_u32(table + 0x10, FREE_TARGET);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, heap);
        e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
        e.register_double(0x0900_0004, move |_, a| {
            assert_eq!(a[0], heap);
            ret(block)
        });
        let word = e.tls() + SCOPE_WORD;
        e.mem.set_u32(word, 0x77);
        let ( _word, _) = (word, block);
        let block = e.mem.alloc(0x10);
        for offset in 0..4 {
            e.mem.set_u32(block + 4 * offset, 0xaaaa_aaaa);
        }
        let log: Calls = Rc::default();
        record(e, POOL_ALLOCATE, block, &log);
        record(e, SHAPE_COPY_CINFO, 0, &log);
        let this = e.mem.alloc(0x14);
        let created = e.mem.alloc(4);
args![this, created].to_vec()
}).run().assert_same();
    }
}

mod bhkorienthingedbodyaction {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops::layouts::BhkOrientHingedBodyAction;
    use engine_typed::havok::{service_ops, HAVOK};
    const ACTION_COUNT: u32 = 0x0126_8118;
    const CLONE_LOCK: u32 = 0x00c8_76f0;
    const CLONE_UNLOCK: u32 = 0x00c8_7700;
    const DEFAULT_FLOAT_30: u32 = 0x0101_6248;
    const DEFAULT_FLOAT_34: u32 = 0x0101_e2bc;
    const DEFAULT_VECTOR: u32 = 0x0126_7e30;
    const OBJECT_COUNT: u32 = 0x0126_83e8;
    const OPERATOR_NEW: u32 = 0x00aa_13e0;
    const REF_OBJECT_CONSTRUCTOR: u32 = 0x00c8_7c30;
    const SERIALIZABLE_COUNT: u32 = 0x0126_8154;
    fn action_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> Ptr<BhkOrientHingedBodyAction> {
        Ptr::new(object_with_slots(e, 0x10, slots))
    }
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    fn object_with_slots(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x100);
        for (slot, target) in slots {
            e.mem.set_u32(table + slot, *target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }
    const BASE_COPY_CINFO: u32 = 0x00c8_67d0;
    const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
    fn aligned_block(e: &mut Engine, size: u32) -> u32 {
        let raw = e.mem.alloc(size + 0x10);
        (raw + 0xf) & !0xf
    }
    #[test]
    fn bhk_orient_hinged_body_action_create_clone() {
        Diff::new(entry!(0x00cb_86f0, service_ops::bhkorienthingedbodyaction::bhk_orient_hinged_body_action_create_clone(Ptr<BhkOrientHingedBodyAction>, Ptr) -> Ptr<BhkOrientHingedBodyAction>)).goes_by_address(&[0x00c8_76f0,0x00c8_7700]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(SERIALIZABLE_COUNT, 4);
        e.map(ACTION_COUNT, 4);
        e.map(OBJECT_COUNT, 0x10);
        e.map(DEFAULT_VECTOR, 0x10);
        e.map(DEFAULT_FLOAT_30, 4);
        e.map(DEFAULT_FLOAT_34, 4);


        e.register(CLONE_LOCK, |_, _| Ret::default());
        e.register(CLONE_UNLOCK, |_, _| Ret::default());
        e.register(REF_OBJECT_CONSTRUCTOR, |_, _| Ret::default());
        e.register(0x7000_00c8, |_, _| Ret::default());
        let block = e.mem.alloc(0x10);
        e.register_double(OPERATOR_NEW, move |_, _| ret(block));
        let word = e.tls() + 0x2b4;
        e.mem.set_u32(word, 0x42);
        let this = action_with_slots(e, &[(0xc8, 0x7000_00c8)]);
args![this, 0x7000u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn bhk_orient_hinged_body_action_create_cinfo() {
        Diff::new(entry!(0x00cb_87e0, service_ops::bhkorienthingedbodyaction::bhk_orient_hinged_body_action_create_cinfo(Ptr<BhkOrientHingedBodyAction>, Ptr) -> Ptr)).family_with_doubles(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(SERIALIZABLE_COUNT, 4);
        e.map(ACTION_COUNT, 4);
        e.map(OBJECT_COUNT, 0x10);
        e.map(DEFAULT_VECTOR, 0x10);
        e.map(DEFAULT_FLOAT_30, 4);
        e.map(DEFAULT_FLOAT_34, 4);


        e.register(BASE_COPY_CINFO, |_, _| Ret::default());

        for word in 0..4 {
            e.mem.set_u32(DEFAULT_VECTOR + 4 * word, 0x300 + word);
        }
        e.mem.set_u32(DEFAULT_FLOAT_30, 0x7f80_0001);
        e.mem.set_f32(DEFAULT_FLOAT_34, 0.75);

        let raw = e.mem.alloc(0x80) + 0x9;
        let raw = raw - (raw & 0xf) + 9;
        e.register_double(MEMORY_MANAGER_ALLOCATE, move |_, _| ret(raw));
        let havok = aligned_block(e, 0x60);
        for word in 0..4 {
            e.mem.set_u32(havok + 0x20 + 4 * word, 0x500 + word);
            e.mem.set_u32(havok + 0x30 + 4 * word, 0x600 + word);
        }
        e.mem.set_f32(havok + 0x50, 1.5);
        e.mem.set_f32(havok + 0x54, 3.5);
        let this = action_with_slots(e, &[]);
        let word = e.tls() + 0x2b4;
        e.mem.set_u32(word, 0x42);
        let created = e.mem.alloc(4);
args![this, created].to_vec()
}).run().assert_same();
    }
}

mod bhkragdolltemplate {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{service_ops, HAVOK};
    const CONSTRAINT_INIT: u32 = 0x00c8_9dd0;
    const COUNT_BALL_AND_SOCKET: u32 = 0x0126_8648;
    const COUNT_CONSTRAINT: u32 = 0x0126_8188;
    const REF_OBJECT_CONSTRUCT: u32 = 0x00c8_7c30;
    fn constructor_doubles(e: &mut Engine) {
        e.register(REF_OBJECT_CONSTRUCT, |_, _| Ret::default());
        e.register(CONSTRAINT_INIT, |_, _| Ret::default());
    }
    const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
    fn array_of(e: &mut Engine, vtable: u32, items: &[u32], reserved: u32) -> u32 {
        let array = e.mem.alloc(0x10);
        e.mem.set_u32(array, vtable);
        if reserved != 0 || !items.is_empty() {
            let buffer = e.mem.alloc(4 * reserved.max(items.len() as u32));
            for (index, item) in items.iter().enumerate() {
                e.mem.set_u32(buffer + 4 * index as u32, *item);
            }
            e.mem.set_u32(array + 4, buffer);
        }
        e.mem.set_u32(array + 8, items.len() as u32);
        e.mem.set_u32(array + 0xc, reserved);
        array
    }
    const FIXED_STRING_ASSIGN: u32 = 0x00a5_b690;
    const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
    const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
    const OBJECT_CONSTRUCT: u32 = 0x00a5_d3a0;
    const OPERATOR_NEW: u32 = 0x00aa_13e0;
    fn interlocked(e: &mut Engine) {
        e.register(INTERLOCKED_INCREMENT, |e, a| {
            let value = e.mem.u32(a[0]).wrapping_add(1);
            e.mem.set_u32(a[0], value);
            value.into_ret()
        });
        e.register(INTERLOCKED_DECREMENT, |e, a| {
            let value = e.mem.u32(a[0]).wrapping_sub(1);
            e.mem.set_u32(a[0], value);
            value.into_ret()
        });
    }
    const ARRAY_REALLOCATE: u32 = 0x00cb_9ce0;
    const VTABLE_TEMPLATE_ARRAY: u32 = 0x010c_8d28;
    fn counted_object(e: &mut Engine, count: u32) -> u32 {
        let table = vtable_with(e, &[(4, DELETE)]);
        let object = object_with(e, table);
        e.mem.set_u32(object + 4, count);
        object
    }
    fn template_array(e: &mut Engine, items: &[u32], reserved: u32) -> u32 {
        array_of(e, VTABLE_TEMPLATE_ARRAY, items, reserved)
    }
    fn template_array_doubles(e: &mut Engine) {
        interlocked(e);
        e.register(DELETE, |_, _| Ret::default());
        e.register(FREE, |_, _| Ret::default());
        e.register(ALLOC, |e, a| {
            let buffer = e.mem.alloc(4 * a[1]);
            for index in 0..a[1] {
                e.mem.set_u32(buffer + 4 * index, 0xdead_beef);
            }
            buffer.into_ret()
        });
        e.register(ARRAY_REALLOCATE, |e, a| {
            let old = e.mem.u32(a[0] + 4);
            let buffer = e.mem.alloc(4 * a[1]);
            for index in 0..a[1] {
                let word = if index < a[2] {
                    e.mem.u32(old + 4 * index)
                } else {
                    0xdead_beef
                };
                e.mem.set_u32(buffer + 4 * index, word);
            }
            e.mem.set_u32(a[0] + 4, buffer);
            Ret::default()
        });
        e.mem.set_u32(VTABLE_TEMPLATE_ARRAY + 4, ALLOC);
        e.mem.set_u32(VTABLE_TEMPLATE_ARRAY + 8, FREE);
    }
    const ALLOC: u32 = 0x7fff_000c;
    const DELETE: u32 = 0x7fff_0004;
    const FREE: u32 = 0x7fff_0008;
    fn object_with(e: &mut Engine, table: u32) -> u32 {
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, table);
        object
    }
    fn vtable_with(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x100);
        for (offset, target) in slots {
            e.mem.set_u32(table + offset, *target);
        }
        table
    }
    const EXTRA_DATA_DESTRUCT: u32 = 0x00a7_b300;
    const EXTRA_DATA_CONSTRUCT: u32 = 0x00a7_b2e0;
    const EXTRA_DATA_SET_NAME: u32 = 0x00a5_b950;
    #[test]
    fn builds_a_ball_and_socket_constraint_from_the_holder() {
        Diff::new(entry!(0x00cb_9b30, service_ops::bhkragdolltemplate::builds_a_ball_and_socket_constraint_from_the_holder(Ptr, u32) -> Ptr)).goes_by_address(&[0x00cb_99a0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);


        constructor_doubles(e);
        let this = e.mem.alloc(0x20);
        e.set_global(COUNT_CONSTRAINT, 1u32);
        e.set_global(COUNT_BALL_AND_SOCKET, 20u32);
args![this, 0x2000u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn bhk_cinfo_array_scalar_deleting_destructor() {
        Diff::new(entry!(0x00cb_a030, service_ops::bhkragdolltemplate::bhk_cinfo_array_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);


        e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
        let array = array_of(e, 0, &[], 0);
args![array, 0xfffe_u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn bhk_type_array_scalar_deleting_destructor() {
        Diff::new(entry!(0x00cb_a080, service_ops::bhkragdolltemplate::bhk_type_array_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);


        e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
        let array = array_of(e, 0, &[], 0);
args![array, 0xfffe_u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn allocates_and_constructs_a_template_data() {
        Diff::new(entry!(0x00cb_a2d0, service_ops::bhkragdolltemplate::allocates_and_constructs_a_template_data() -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);


        interlocked(e);
        e.register(OPERATOR_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register(OBJECT_CONSTRUCT, |_, _| Ret::default());
        e.register(FIXED_STRING_ASSIGN, |_, _| Ret::default());
args![].to_vec()
}).run().assert_same();
    }

    #[test]
    fn releases_the_items_and_frees_the_buffer() {
        Diff::new(entry!(
            0x00cb_adb0,
            service_ops::bhkragdolltemplate::releases_the_items_and_frees_the_buffer(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            template_array_doubles(e);
            let first = counted_object(e, 1);
            let second = counted_object(e, 2);
            let array = template_array(e, &[first, second], 2);
            let _buffer = e.mem.u32(array + 4);
            args![array].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn with_a_count_of_zero_releases_the_items_and_maybe_frees_the_buffer() {
        Diff::new(entry!(0x00cb_adf0, service_ops::bhkragdolltemplate::with_a_count_of_zero_releases_the_items_and_maybe_frees_the_buffer(Ptr, u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);


        template_array_doubles(e);
        let empty = template_array(e, &[], 0);
args![empty, 0u32, 1u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn bhk_template_array_scalar_deleting_destructor() {
        Diff::new(entry!(0x00cb_aec0, service_ops::bhkragdolltemplate::bhk_template_array_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);


        template_array_doubles(e);
        e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
        let first = counted_object(e, 1);
        let second = counted_object(e, 2);
        let array = template_array(e, &[first, second], 2);
        let _buffer = e.mem.u32(array + 4);
args![array, 0xfffe_u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn destroys_a_template() {
        Diff::new(entry!(
            0x00cb_af90,
            service_ops::bhkragdolltemplate::destroys_a_template(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            template_array_doubles(e);
            e.register(EXTRA_DATA_DESTRUCT, |_, _| Ret::default());
            let first = counted_object(e, 1);
            let this = e.mem.alloc(0x20);
            let items = template_array(e, &[first], 1);
            let _buffer = e.mem.u32(items + 4);
            for (member, offset) in [(0, 0xc), (4, 0x10), (8, 0x14), (0xc, 0x18)] {
                let word = e.mem.u32(items + member);
                e.mem.set_u32(this + offset, word);
            }
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn allocates_constructs_and_names_a_template() {
        Diff::new(entry!(0x00cb_b0c0, service_ops::bhkragdolltemplate::allocates_constructs_and_names_a_template() -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);


        e.register(OPERATOR_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register(EXTRA_DATA_CONSTRUCT, |_, _| Ret::default());
        e.register(EXTRA_DATA_SET_NAME, |_, _| Ret::default());
args![].to_vec()
}).run().assert_same();
    }
}

mod bhkliquidaction {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops::layouts::BhkLiquidAction;
    use engine_typed::havok::{service_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const FREE: u32 = 0x00aa_10f0;
    const MAP_REMOVE_ALL: u32 = 0x00b6_01a0;
    const POOL_FREE: u32 = 0x00aa_4060;
    const VTABLE_TI_MAP: u32 = 0x010c_91c8;
    const VTABLE_TI_MAP_BASE: u32 = 0x010c_91a8;
    pub(crate) type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    pub(crate) fn calls_to(log: &Calls, addr: u32) -> Vec<Vec<u32>> {
        log.borrow()
            .iter()
            .filter(|c| c.0 == addr)
            .map(|c| c.1.clone())
            .collect()
    }
    pub(crate) fn record(e: &mut Engine, addr: u32, eax: u32, log: &Calls) {
        let log = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            log.borrow_mut().push((addr, a.to_vec()));
            ret(eax)
        });
    }
    pub(crate) fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    const MAP_GET_AT: u32 = 0x00a5_3c30;
    const MAP_SET_AT: u32 = 0x00b5_7ea0;
    pub(crate) const POOL_ALLOCATE: u32 = 0x00aa_3e40;
    const SCOPE: u32 = 0x2b4;
    const POOL_011F6238: u32 = 0x011f_6238;
    #[test]
    fn ni_t_map_base_scalar_deleting_destructor() {
        Diff::new(entry!(0x00cb_c8b0, service_ops::bhkliquidaction::ni_t_map_base_scalar_deleting_destructor(Ptr, u8) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let log: Calls = Rc::default();
        record(e, MAP_REMOVE_ALL, 0, &log);
        record(e, FREE, 0, &log);
        record(e, POOL_FREE, 0, &log);
        let map = e.mem.alloc(0x14);
        e.mem.set_u32(map + 8, 0x7000);
        e.call(0x00cb_c720, &args![map]);
        assert_eq!(e.mem.u32(map), VTABLE_TI_MAP_BASE);
        assert_eq!(calls_to(&log, MAP_REMOVE_ALL), [[map]]);
        assert_eq!(calls_to(&log, FREE), [[0x7000]]);

        e.register_double(MAP_REMOVE_ALL, {
            let seen = Rc::new(std::cell::RefCell::new(Vec::new()));
            move |e, a| {
                seen.borrow_mut().push(e.mem.u32(a[0]));
                if seen.borrow().len() == 2 {
                    assert_eq!(*seen.borrow(), [VTABLE_TI_MAP, VTABLE_TI_MAP_BASE]);
                }
                Ret::default()
            }
        });
        e.call(0x00cb_c740, &args![map]);
        assert_eq!(e.mem.u32(map), VTABLE_TI_MAP_BASE);
args![map, 0xfeu32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn bhk_liquid_action_set_target_object() {
        Diff::new(entry!(
            0x00cb_cbd0,
            service_ops::bhkliquidaction::bhk_liquid_action_set_target_object(
                Ptr<BhkLiquidAction>,
                u32,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log: Calls = Rc::default();
            let head = e.mem.alloc(8);
            record(e, POOL_ALLOCATE, head, &log);
            record(e, MAP_SET_AT, 0, &log);
            let found = Rc::new(std::cell::Cell::new(0u32));
            let lookup = Rc::clone(&found);
            e.register_double(MAP_GET_AT, move |e, a| {
                e.mem.set_u32(a[2], lookup.get());
                ret(1)
            });
            let this = e.mem.alloc(0x40);
            let word = e.tls() + SCOPE;
            e.mem.set_u32(word, 0x77);
            e.mem.set_u32(head, 0x1111);
            args![this, 0x4444u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn ni_t_map_scalar_deleting_destructor() {
        Diff::new(entry!(0x00cb_d4e0, service_ops::bhkliquidaction::ni_t_map_scalar_deleting_destructor(Ptr, u8) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let log: Calls = Rc::default();
        record(e, MAP_REMOVE_ALL, 0, &log);
        record(e, FREE, 0, &log);
        record(e, POOL_FREE, 0, &log);
        let map = e.mem.alloc(0x14);
        e.mem.set_u32(map + 8, 0x7000);
        e.call(0x00cb_c720, &args![map]);
        assert_eq!(e.mem.u32(map), VTABLE_TI_MAP_BASE);
        assert_eq!(calls_to(&log, MAP_REMOVE_ALL), [[map]]);
        assert_eq!(calls_to(&log, FREE), [[0x7000]]);

        e.register_double(MAP_REMOVE_ALL, {
            let seen = Rc::new(std::cell::RefCell::new(Vec::new()));
            move |e, a| {
                seen.borrow_mut().push(e.mem.u32(a[0]));
                if seen.borrow().len() == 2 {
                    assert_eq!(*seen.borrow(), [VTABLE_TI_MAP, VTABLE_TI_MAP_BASE]);
                }
                Ret::default()
            }
        });
        e.call(0x00cb_c740, &args![map]);
        assert_eq!(e.mem.u32(map), VTABLE_TI_MAP_BASE);

        assert_eq!(e.call(0x00cb_c8b0, &args![map, 0xfeu32]).u32(), map);
        assert!(calls_to(&log, POOL_FREE).is_empty());
        assert_eq!(e.call(0x00cb_c8b0, &args![map, 1u32]).u32(), map);
        assert_eq!(calls_to(&log, POOL_FREE), [[POOL_011F6238, map]]);
args![map, 0u32].to_vec()
}).run().assert_same();
    }
}

mod support_21_nothing_happens_without_a_limit {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{service_ops, HAVOK};
    fn record(e: &mut Engine, value: f32) -> u32 {
        let record = e.mem.alloc(0x80);
        let first = e.mem.alloc(0x10);
        let second = e.mem.alloc(0x10);
        e.mem.set_f32(record + 0x1c, value);
        e.mem.set_u32(record + 0x20, first);
        e.mem.set_u32(record + 0x24, second);
        record
    }
    #[test]
    fn nothing_happens_without_a_limit() {
        Diff::new(entry!(0x00cb_d7a0, service_ops::support_21_nothing_happens_without_a_limit::nothing_happens_without_a_limit(u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let holder = e.mem.alloc(0x20);
        let item = record(e, 1.0);
args![item, holder].to_vec()
}).run().assert_same();
    }
}

mod bhkmultithreadedsystem {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use engine_typed::havok::service_ops::layouts::BhkMultithreadedSystem;
    use std::cell::Cell;
    use std::rc::Rc;
    const HAVOK_ALLOCATOR_HOLDER: u32 = 0x00c8_5750;
    const SETTING_DESTRUCTOR: u32 = 0x0044_f4f0;
    const ALLOCATE_DOUBLE: u32 = 0x7100_0004;
    const ALLOCATOR: u32 = 0x7000_1000;
    const ALLOCATOR_VTABLE: u32 = 0x7000_2000;
    const FREE_ARRAY_DOUBLE: u32 = 0x7100_0010;
    const FREE_SIZED_DOUBLE: u32 = 0x7100_0008;
    const HOLDER: u32 = 0x7000_0000;
    const JOB_POOL_INFO_CONSTRUCTOR: u32 = 0x00d2_d380;
    const JOB_QUEUE_CONSTRUCTOR: u32 = 0x00d0_5490;
    const JOB_QUEUE_INFO_CONSTRUCTOR: u32 = 0x00d0_5450;
    const JOB_QUEUE_INSTALL: u32 = 0x00d2_cca0;
    const JOB_THREAD_POOL_CONSTRUCTOR: u32 = 0x00d2_d110;
    const THREAD_CONTEXT: u32 = 0x2b4;
    #[test]
    fn destructor_releases_then_runs_the_base_destructor() {
        Diff::new(entry!(0x00cb_f430, service_ops::bhkmultithreadedsystem::destructor_releases_then_runs_the_base_destructor(Ptr<BhkMultithreadedSystem>))).goes_by_address(&[0x00cb_f2f0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(HOLDER, 0x20);
        e.mem.set_u32(HOLDER + 0x10, ALLOCATOR);
        e.map(ALLOCATOR, 8);
        e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
        e.put_vtable(
            ALLOCATOR_VTABLE,
            &[0, ALLOCATE_DOUBLE, FREE_SIZED_DOUBLE, 0, FREE_ARRAY_DOUBLE],
        );
        e.register(HAVOK_ALLOCATOR_HOLDER, |_, _| Ret {
            eax: HOLDER,
            ..Ret::default()
        });
        e.register(ALLOCATE_DOUBLE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register(FREE_SIZED_DOUBLE, |_, _| Ret::default());
        e.register(FREE_ARRAY_DOUBLE, |_, _| Ret::default());


        e.register(SETTING_DESTRUCTOR, |_, _| Ret::default());
        let this = e.new_object::<BhkMultithreadedSystem>();
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn bhk_multithreaded_system_init_mt_system() {
        Diff::new(entry!(
            0x00cb_f540,
            service_ops::bhkmultithreadedsystem::bhk_multithreaded_system_init_mt_system(
                Ptr<BhkMultithreadedSystem>,
                Ptr,
                u32,
            )
        ))
        .goes_by_address(&[
            0x00cb_f2f0,
            0x00d2_d380,
            0x00c8_5750,
            0x00d2_d110,
            0x00d0_5450,
            0x00d0_5490,
            0x00cb_f490,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(HOLDER, 0x20);
            e.mem.set_u32(HOLDER + 0x10, ALLOCATOR);
            e.map(ALLOCATOR, 8);
            e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
            e.put_vtable(
                ALLOCATOR_VTABLE,
                &[0, ALLOCATE_DOUBLE, FREE_SIZED_DOUBLE, 0, FREE_ARRAY_DOUBLE],
            );
            e.register(HAVOK_ALLOCATOR_HOLDER, |_, _| Ret {
                eax: HOLDER,
                ..Ret::default()
            });
            e.register(ALLOCATE_DOUBLE, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            e.register(FREE_SIZED_DOUBLE, |_, _| Ret::default());
            e.register(FREE_ARRAY_DOUBLE, |_, _| Ret::default());

            let context = e.tls() + THREAD_CONTEXT;
            e.mem.set_u32(context, 0x55);
            let seen_context = Rc::new(Cell::new(0));
            let seen_capacity = Rc::new(Cell::new(0));
            let seen_threads = Rc::new(Cell::new(0));
            e.register(JOB_POOL_INFO_CONSTRUCTOR, |e, a| {
                e.mem.set_u32(a[0] + 0x10, 0xd000);
                e.mem.set_u32(a[0] + 0x18, 2);
                Ret::default()
            });
            let threads = seen_threads.clone();
            e.register_double(JOB_THREAD_POOL_CONSTRUCTOR, move |e, a| {
                threads.set(e.mem.u32(a[1]));
                assert_eq!(e.mem.u16(a[0] + 4), 0x148);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register(JOB_QUEUE_INFO_CONSTRUCTOR, |e, a| {
                e.mem.set_u32(a[0] + 0x14, 0x8000_0000);
                Ret::default()
            });
            let capacity = seen_capacity.clone();
            e.register_double(JOB_QUEUE_CONSTRUCTOR, move |e, a| {
                capacity.set(e.mem.u32(a[1] + 0x18));
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            let context_during = seen_context.clone();
            e.register_double(JOB_QUEUE_INSTALL, move |e, _| {
                let at = e.tls() + THREAD_CONTEXT;
                context_during.set(e.mem.u32(at));
                Ret::default()
            });

            let this = e.new_object::<BhkMultithreadedSystem>();
            e.set(this, BhkMultithreadedSystem::iNumThreadsValue, 6);
            let thread_id = e.mem.alloc(4);
            e.mem.set_u32(thread_id, 0x1234);
            args![this, thread_id, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpagentregisterutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    const REGISTER_00D2DA20: u32 = 0x00d2_da20;
    const REGISTER_00D2DC70: u32 = 0x00d2_dc70;
    const REGISTER_00D2E6D0: u32 = 0x00d2_e6d0;
    const REGISTER_00D2E760: u32 = 0x00d2_e760;
    const REGISTER_00D2F2C0: u32 = 0x00d2_f2c0;
    const REGISTER_00D314E0: u32 = 0x00d3_14e0;
    const REGISTER_00D321E0: u32 = 0x00d3_21e0;
    const REGISTER_00D331A0: u32 = 0x00d3_31a0;
    const REGISTER_00D346B0: u32 = 0x00d3_46b0;
    const REGISTER_00D362C0: u32 = 0x00d3_62c0;
    const REGISTER_00D367D0: u32 = 0x00d3_67d0;
    const REGISTER_00D36C60: u32 = 0x00d3_6c60;
    const REGISTER_00D377D0: u32 = 0x00d3_77d0;
    const REGISTER_00D389F0: u32 = 0x00d3_89f0;
    const REGISTER_00D39840: u32 = 0x00d3_9840;
    const REGISTER_00D3ABC0: u32 = 0x00d3_abc0;
    const REGISTER_00D3C010: u32 = 0x00d3_c010;
    const REGISTER_00D3CEF0: u32 = 0x00d3_cef0;
    const REGISTER_00D3DCA0: u32 = 0x00d3_dca0;
    const REGISTER_00D3EF70: u32 = 0x00d3_ef70;
    const REGISTER_00D3FD00: u32 = 0x00d3_fd00;
    const REGISTER_00D40130: u32 = 0x00d4_0130;
    const REGISTER_00D40910: u32 = 0x00d4_0910;
    const REGISTER_00D41710: u32 = 0x00d4_1710;
    const REGISTER_00D41F00: u32 = 0x00d4_1f00;
    const REGISTER_00D41FD0: u32 = 0x00d4_1fd0;
    const REGISTER_00D42960: u32 = 0x00d4_2960;
    const REGISTER_00D43120: u32 = 0x00d4_3120;
    const REGISTER_00D44310: u32 = 0x00d4_4310;
    const REGISTER_00D44D50: u32 = 0x00d4_4d50;
    const REGISTER_00D45F80: u32 = 0x00d4_5f80;
    const REGISTER_00D46410: u32 = 0x00d4_6410;
    const SET_FLAG: u32 = 0x00cf_b1e0;
    const CALLEES: [u32; 33] = [
        SET_FLAG,
        REGISTER_00D314E0,
        REGISTER_00D2F2C0,
        REGISTER_00D2E6D0,
        REGISTER_00D2DC70,
        REGISTER_00D2DA20,
        REGISTER_00D36C60,
        REGISTER_00D367D0,
        REGISTER_00D362C0,
        REGISTER_00D346B0,
        REGISTER_00D331A0,
        REGISTER_00D321E0,
        REGISTER_00D41FD0,
        REGISTER_00D41F00,
        REGISTER_00D41710,
        REGISTER_00D40910,
        REGISTER_00D40130,
        REGISTER_00D3FD00,
        REGISTER_00D3EF70,
        REGISTER_00D3DCA0,
        REGISTER_00D3CEF0,
        REGISTER_00D3C010,
        REGISTER_00D3ABC0,
        REGISTER_00D39840,
        REGISTER_00D389F0,
        REGISTER_00D377D0,
        REGISTER_00D2E760,
        REGISTER_00D46410,
        REGISTER_00D45F80,
        REGISTER_00D44D50,
        REGISTER_00D44310,
        REGISTER_00D43120,
        REGISTER_00D42960,
    ];
    #[test]
    fn hkp_agent_register_util_register_all_agents() {
        Diff::new(entry!(
            0x00cb_fd20,
            service_ops::hkpagentregisterutil::hkp_agent_register_util_register_all_agents(u32)
        ))
        .goes_by_address(&[
            0x00d4_6410,
            0x00d4_4d50,
            0x00cb_fc10,
            0x00cf_b1e0,
            0x00d4_4310,
            0x00cb_fc60,
            0x00d4_2960,
            0x00cb_fcb0,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            for address in CALLEES {
                e.register_double(address, |_, _| Ret::default());
            }

            args![0x1234u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkostream {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const NULL_TEXT: u32 = 0x010c_9308;
    const SNPRINTF: u32 = 0x00cb_0f60;
    const ALLOCATE_SLOT: u32 = 0x0900_0031;
    const FREE_ARRAY_SLOT: u32 = 0x0900_0033;
    const FREE_BLOCK_SLOT: u32 = 0x0900_0032;
    type Log = Rc<RefCell<Vec<String>>>;
    const WRITE_SLOT: u32 = 0x0900_0030;
    fn install_snprintf(e: &mut Engine, log: &Log) {
        let seen = Rc::clone(log);
        e.register_double(SNPRINTF, move |e, a| {
            let words: Vec<String> = a[3..].iter().map(|w| format!("{w:x}")).collect();
            seen.borrow_mut()
                .push(format!("snprintf:{:x}:{:x}", a[1], a[2]));
            let text = format!("[{}]", words.join(","));
            e.mem.set_cstr(a[0], text.as_bytes());
            Ret::default()
        });
    }
    const STRING_LENGTH: u32 = 0x00cb_10d0;
    fn stream_rig(e: &mut Engine) -> (u32, WriteLog) {
        const WRITE: u32 = 0x0900_0022;
        let log: WriteLog = Rc::new(RefCell::new(Vec::new()));
        let write_log = Rc::clone(&log);
        e.register_double(WRITE, move |_, a| {
            write_log.borrow_mut().push((a[0], a[1], a[2]));
            Ret {
                eax: 0x77,
                ..Ret::default()
            }
        });
        e.register(STRING_LENGTH, |_, _| Ret {
            eax: 5,
            ..Ret::default()
        });
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x10, WRITE);
        let stream = e.mem.alloc(0x10);
        e.mem.set_u32(stream, vtable);
        (stream, log)
    }
    type WriteLog = Rc<RefCell<Vec<(u32, u32, u32)>>>;
    #[test]
    fn hk_ostream_shl() {
        Diff::new(entry!(0x00cc_0120, service_ops::hkostream::hk_ostream_shl(Ptr, u32) -> Ptr))
            .goes_by_address(&[0x00cc_0080])
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0126_8000, 0x1000);
                e.map(0x010c_9000, 0x1000);
                e.mem.set_cstr(NULL_TEXT, b"(null)");
                let log: Log = Rc::new(RefCell::new(Vec::new()));

                let seen = Rc::clone(&log);
                e.register_double(WRITE_SLOT, move |e, a| {
                    let text = String::from_utf8_lossy(&e.mem.bytes(a[1], a[2])).into_owned();
                    seen.borrow_mut().push(format!("write:{}:{}", a[2], text));
                    Ret {
                        eax: 0x77,
                        ..Ret::default()
                    }
                });
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 0x10, WRITE_SLOT);
                let writer = e.mem.alloc(0x10);
                e.mem.set_u32(writer, vtable);

                let this = e.mem.alloc(0x20);
                e.mem.set_u32(this + 8, writer);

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
                let heap_vtable = e.mem.alloc(0x20);
                e.mem.set_u32(heap_vtable + 4, ALLOCATE_SLOT);
                e.mem.set_u32(heap_vtable + 8, FREE_BLOCK_SLOT);
                e.mem.set_u32(heap_vtable + 0x10, FREE_ARRAY_SLOT);
                let heap = e.mem.alloc(0x10);
                e.mem.set_u32(heap, heap_vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, heap);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let (log, this, _) = (log, this, writer);
                install_snprintf(e, &log);
                args![this, 0x2au32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn writes_through_the_writer_and_returns_this() {
        Diff::new(entry!(0x00cc_01c0, service_ops::hkostream::writes_through_the_writer_and_returns_this(Ptr, Ptr) -> Ptr)).goes_by_address(&[0x00cc_0080]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let (stream, _log) = stream_rig(e);
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this + 8, stream);
        let text = e.mem.alloc(8);
args![this, text].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_ostream_constructor_ov2() {
        Diff::new(entry!(0x00cc_0630, service_ops::hkostream::hk_ostream_constructor_ov2(Ptr, Ptr) -> Ptr)).goes_by_address(&[0x00c8_5750,0x00cc_06f0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0126_8000, 0x1000);
        e.map(0x010c_9000, 0x1000);
        e.mem.set_cstr(NULL_TEXT, b"(null)");
        let log: Log = Rc::new(RefCell::new(Vec::new()));

        let seen = Rc::clone(&log);
        e.register_double(WRITE_SLOT, move |e, a| {
            let text = String::from_utf8_lossy(&e.mem.bytes(a[1], a[2])).into_owned();
            seen.borrow_mut().push(format!("write:{}:{}", a[2], text));
            Ret {
                eax: 0x77,
                ..Ret::default()
            }
        });
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x10, WRITE_SLOT);
        let writer = e.mem.alloc(0x10);
        e.mem.set_u32(writer, vtable);

        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 8, writer);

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
        let heap_vtable = e.mem.alloc(0x20);
        e.mem.set_u32(heap_vtable + 4, ALLOCATE_SLOT);
        e.mem.set_u32(heap_vtable + 8, FREE_BLOCK_SLOT);
        e.mem.set_u32(heap_vtable + 0x10, FREE_ARRAY_SLOT);
        let heap = e.mem.alloc(0x10);
        e.mem.set_u32(heap, heap_vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, heap);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let ( _log, _, _) = (log, this, writer);
        let array = e.mem.alloc(0xc);
        let data = e.mem.alloc(8);
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, 2);
        e.mem.set_u32(array + 8, 8);
        let this = e.mem.alloc(0x20);
args![this, array].to_vec()
}).run().assert_same();
    }
}

mod bhkspringaction {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BINARY_COPY_CINFO: u32 = 0x00c8_a800;
    const COPY_VECTOR: u32 = 0x004b_4db0;
    const DEFAULT_FLOATS: [u32; 2] = [0x0101_3974, 0x0101_e2bc];
    pub(crate) type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    pub(crate) fn record(e: &mut Engine, addr: u32, eax: u32, log: &Calls) {
        let log = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            log.borrow_mut().push((addr, a.to_vec()));
            ret(eax)
        });
    }
    pub(crate) fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    pub(crate) const POOL_ALLOCATE: u32 = 0x00aa_3e40;
    #[test]
    fn bhk_spring_action_create_cinfo() {
        Diff::new(entry!(0x00cc_2f90, service_ops::bhkspringaction::bhk_spring_action_create_cinfo(Ptr, Ptr) -> u32)).goes_by_address(&[0x00cc_2f40]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        e.set_global(DEFAULT_FLOATS[0], 0.5f32);
        e.set_global(DEFAULT_FLOATS[1], 0.25f32);
        let base = e.mem.alloc(0x70);
        let block = base + 4;
        let log: Calls = Rc::default();
        record(e, POOL_ALLOCATE, block, &log);
        record(e, BINARY_COPY_CINFO, 0, &log);
        record(e, COPY_VECTOR, 0, &log);
        let this = e.mem.alloc(0x10);
        let created = e.mem.alloc(4);
        let word = e.tls() + 0x2b4;
        e.mem.set_u32(word, 0x77);
args![this, created].to_vec()
}).run().assert_same();
    }
}

mod bhkmotoraction {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{service_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const COPY_VECTOR: u32 = 0x004b_4db0;
    const DEFAULT_GAIN: u32 = 0x0101_62c0;
    const UNARY_COPY_CINFO: u32 = 0x00c8_67d0;
    pub(crate) type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    pub(crate) fn record(e: &mut Engine, addr: u32, eax: u32, log: &Calls) {
        let log = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            log.borrow_mut().push((addr, a.to_vec()));
            ret(eax)
        });
    }
    pub(crate) fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    pub(crate) const POOL_ALLOCATE: u32 = 0x00aa_3e40;
    #[test]
    fn bhk_motor_action_create_cinfo() {
        Diff::new(entry!(0x00cc_3630, service_ops::bhkmotoraction::bhk_motor_action_create_cinfo(Ptr, Ptr) -> u32)).family_with_doubles(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        e.set_global(DEFAULT_GAIN, 0.75f32);
        let base = e.mem.alloc(0x60);
        for offset in 0..0x18 {
            e.mem.set_u32(base + 4 * offset, 0xaaaa_aaaa);
        }
        let block = base + 4;
        let log: Calls = Rc::default();
        record(e, POOL_ALLOCATE, block, &log);
        record(e, UNARY_COPY_CINFO, 0, &log);
        record(e, COPY_VECTOR, 0, &log);
        let this = e.mem.alloc(0x10);
        let created = e.mem.alloc(4);
        let word = e.tls() + 0x2b4;
        e.mem.set_u32(word, 0x77);
args![this, created].to_vec()
}).run().assert_same();
    }
}

mod bhkdashpotaction {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    const BASE_CONSTRUCT: u32 = 0x00c8_7c30;
    const CLONE_LOCK: u32 = 0x00c8_76f0;
    const CLONE_UNLOCK: u32 = 0x00c8_7700;
    const OPERATOR_NEW: u32 = 0x00aa_13e0;
    fn action(e: &mut Engine) -> u32 {
        let this = object(
            e,
            &[
                (0xb4, 0x0900_0100),
                (0xd0, 0x0900_0101),
                (0x8c, 0x0900_0103),
                (0xbc, 0x0900_0104),
            ],
        );
        e.register(0x0900_0100, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0xc),
            ..Ret::default()
        });
        quiet(e, &[0x0900_0101, 0x0900_0103, 0x0900_0104]);
        this
    }
    fn mark_scope(e: &mut Engine) {
        let word = e.tls() + 0x2b4;
        e.mem.set_u32(word, 0x77);
    }
    fn quiet(e: &mut Engine, addrs: &[u32]) {
        for addr in addrs {
            e.register(*addr, |_, _| Ret::default());
        }
    }
    fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x200);
        for (offset, target) in slots {
            e.mem.set_u32(vtable + offset, *target);
        }
        let object = e.mem.alloc(0x100);
        e.mem.set_u32(object, vtable);
        object
    }
    const BINARY_ACTION_COPY_CINFO: u32 = 0x00c8_a800;
    const DEFAULT_FIRST_FLOAT: u32 = 0x0101_e2bc;
    const DEFAULT_SECOND_FLOAT: u32 = 0x0101_3ea4;
    const POOL_ALLOCATE: u32 = 0x00aa_3e40;
    const BINARY_ACTION_GET_VIEWER_STRINGS: u32 = 0x00c8_ad40;
    const CLASS_TEXT: u32 = 0x0126_85c8;
    const DEFAULT_VECTOR_FLOAT: u32 = 0x0101_1d78;
    const VECTOR_ASSIGN: u32 = 0x004b_4db0;
    const VIEWER_STRING: u32 = 0x00a7_d330;
    #[test]
    fn bhk_dashpot_action_create_clone() {
        Diff::new(entry!(0x00cc_3d60, service_ops::bhkdashpotaction::bhk_dashpot_action_create_clone(Ptr, u32) -> Ptr)).goes_by_address(&[0x00c8_76f0,0x00cc_3b30,0x00c8_7700]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        mark_scope(e);
        e.map(0x0126_8000, 0x1000);
        let this = action(e);
        quiet(e, &[CLONE_LOCK, CLONE_UNLOCK, BASE_CONSTRUCT]);
        e.register(OPERATOR_NEW, |e, a| Ret {
            eax: e.mem.alloc(a[0]),
            ..Ret::default()
        });

args![this, 0x4242u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn bhk_dashpot_action_create_cinfo() {
        Diff::new(entry!(0x00cc_3e50, service_ops::bhkdashpotaction::bhk_dashpot_action_create_cinfo(Ptr, Ptr) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        mark_scope(e);
        quiet(e, &[BINARY_ACTION_COPY_CINFO]);
        for (addr, bits) in [
            (DEFAULT_FIRST_FLOAT, 0x7f80_0001u32),
            (DEFAULT_SECOND_FLOAT, 0x4000_0000),
        ] {
            e.map(addr, 4);
            e.mem.set_u32(addr, bits);
        }

        e.register(POOL_ALLOCATE, |e, a| {
            let block = e.mem.alloc(a[1]);
            for i in 0..a[1] {
                e.mem.set_u8(block + i, 0xff);
            }
            Ret {
                eax: block,
                ..Ret::default()
            }
        });
        let this = action(e);
        let created = e.mem.alloc(8);
        e.mem.set_u8(created, 9);

args![this, created].to_vec()
}).run().assert_same();
    }

    #[test]
    fn bhk_dashpot_action_get_viewer_strings() {
        Diff::new(entry!(
            0x00cc_4070,
            service_ops::bhkdashpotaction::bhk_dashpot_action_get_viewer_strings(Ptr, u32)
        ))
        .goes_by_address(&[0x00cc_3a50])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            mark_scope(e);
            e.map(0x0126_8000, 0x1000);
            e.set_global(CLASS_TEXT, 0x1111u32);
            for (addr, bits) in [
                (DEFAULT_FIRST_FLOAT, 0x3f80_0000u32),
                (DEFAULT_SECOND_FLOAT, 0x4000_0000),
                (DEFAULT_VECTOR_FLOAT, 0),
            ] {
                e.map(addr, 4);
                e.mem.set_u32(addr, bits);
            }
            quiet(e, &[BINARY_ACTION_GET_VIEWER_STRINGS, 0x0096_ad30]);

            e.register(BINARY_ACTION_COPY_CINFO, |e, a| {
                let local = a[1];
                for offset in [0, 4, 8] {
                    assert_eq!(e.mem.u32(local + offset), 0);
                }
                for offset in (0x10..=0x2c).step_by(4) {
                    assert_eq!(e.mem.u32(local + offset), 0, "offset {offset:x}");
                }
                assert_eq!(e.mem.u32(local + 0x30), 0x3f80_0000);
                assert_eq!(e.mem.u32(local + 0x34), 0x4000_0000);
                Ret::default()
            });
            quiet(e, &[VECTOR_ASSIGN]);
            e.register(VIEWER_STRING, |_, a| Ret {
                eax: a[0] + 1,
                ..Ret::default()
            });
            e.register(0x0096_ae90, |e, a| {
                let text = e.mem.u32(a[2]);
                e.mem.set_u32(a[0] + 0x100 + 4 * a[1], text);
                let count = e.mem.u16(a[0] + 0xa);
                e.mem.set_u16(a[0] + 0xa, count + 1);
                Ret::default()
            });
            let list = e.mem.alloc(0x200);
            e.mem.set_u16(list + 8, 8);
            let this = e.mem.alloc(0x20);

            args![this, list].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkprismaticconstraint {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use engine_typed::havok::service_ops::layouts::BhkPrismaticConstraint;
    const BASE_CLONE_STEP: u32 = 0x00c8_9730;
    const BASE_COUNT: u32 = 0x0126_8188;
    const CLONE_LOCK: u32 = 0x00c8_76f0;
    const CLONE_UNLOCK: u32 = 0x00c8_7700;
    const OBJECT_COUNT: u32 = 0x0126_8618;
    const OPERATOR_NEW: u32 = 0x00aa_13e0;
    const REF_OBJECT_CONSTRUCTOR: u32 = 0x00c8_7c30;
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    #[test]
    fn bhk_prismatic_constraint_create_clone() {
        Diff::new(entry!(
            0x00cc_7890,
            service_ops::bhkprismaticconstraint::bhk_prismatic_constraint_create_clone(
                Ptr<BhkPrismaticConstraint>,
                Ptr,
            )
                -> Ptr<
                BhkPrismaticConstraint,
            >
        ))
        .goes_by_address(&[0x00c8_76f0, 0x00c8_7700])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(BASE_COUNT, 4);
            e.map(OBJECT_COUNT, 4);

            e.register(CLONE_LOCK, |_, _| Ret::default());
            e.register(CLONE_UNLOCK, |_, _| Ret::default());
            e.register(REF_OBJECT_CONSTRUCTOR, |_, _| Ret::default());
            e.register(BASE_CLONE_STEP, |_, _| Ret::default());
            let block = e.mem.alloc(0x10);
            e.register_double(OPERATOR_NEW, move |_, _| ret(block));
            let word = e.tls() + 0x2b4;
            e.mem.set_u32(word, 0x42);
            let this = e.new_object::<BhkPrismaticConstraint>();
            args![this, 0x7000u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkextendedmeshshape {
    const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
    const STRINGS_GROW: u32 = 0x0096_ad30;
    const STRINGS_SET_AT: u32 = 0x0096_ae90;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const COUNT_BASE_A: u32 = 0x0126_80f8;
    const COUNT_BASE_B: u32 = 0x0126_86d0;
    const COUNT_SHAPE: u32 = 0x0126_8678;
    const DATA_BASE_CONSTRUCT: u32 = 0x00a5_d3a0;
    const HEAP_FREE: u32 = 0x00aa_10f0;
    const INDEX_ARRAY_SET_SIZE: u32 = 0x00a5_b790;
    const MEMCPY: u32 = 0x00ec_44d0;
    const POINTER_WRAPPER_DESTRUCT: u32 = 0x00ca_5620;
    const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x00ec_782f;
    const SLOT_A: u32 = 0x0900_1000;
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
    fn build_mesh(
        e: &mut Engine,
        triangles: &[[u16; 3]],
        vertices: &[[u32; 3]],
        records: &[(u32, u32, u32)],
    ) -> u32 {
        let mesh = e.mem.alloc(0x40);
        let table = e.mem.alloc(8 * triangles.len() as u32 + 8);
        for (index, triangle) in triangles.iter().enumerate() {
            for (word, value) in triangle.iter().enumerate() {
                e.mem
                    .set_u16(table + 8 * index as u32 + 2 * word as u32, *value);
            }
        }
        let vertex_table = e.mem.alloc(12 * vertices.len() as u32 + 12);
        for (index, vertex) in vertices.iter().enumerate() {
            for (lane, value) in vertex.iter().enumerate() {
                e.mem
                    .set_u32(vertex_table + 12 * index as u32 + 4 * lane as u32, *value);
            }
        }
        let record_table = e.mem.alloc(0xc * records.len() as u32 + 0xc);
        for (index, record) in records.iter().enumerate() {
            let at = record_table + 0xc * index as u32;
            e.mem.set_u32(at, record.0);
            e.mem.set_u32(at + 4, record.1);
            e.mem.set_u32(at + 8, record.2);
        }
        e.mem.set_u16(mesh + 8, triangles.len() as u16);
        e.mem.set_u16(mesh + 0x10, records.len() as u16);
        e.mem.set_u32(mesh + 0x14, table);
        e.mem.set_u32(mesh + 0x18, vertex_table);
        e.mem.set_u32(mesh + 0x24, record_table);
        mesh
    }
    fn conversion_doubles(e: &mut Engine) -> (WrapperSeen, Rc<RefCell<Vec<u32>>>) {
        noop(
            e,
            &[
                DATA_BASE_CONSTRUCT,
                VECTOR_CONSTRUCTOR_ITERATOR,
                POINTER_WRAPPER_DESTRUCT,
            ],
        );
        e.register(INDEX_ARRAY_SET_SIZE, |e, a| {
            let old = e.mem.u32(a[0] + 4);
            let size = u32::from(e.mem.u16(a[0] + 0xa));
            let block = e.mem.alloc(a[1] * 2 + 2);
            if old != 0 {
                let kept = e.mem.bytes(old, size * 2);
                e.mem.write(block, &kept);
            }
            e.mem.set_u32(a[0] + 4, block);
            e.mem.set_u16(a[0] + 8, a[1] as u16);
            Ret::default()
        });
        e.register(MEMCPY, |e, a| {
            let bytes = e.mem.bytes(a[1], a[2]);
            e.mem.write(a[0], &bytes);
            Ret::default()
        });
        let freed = Rc::new(RefCell::new(Vec::new()));
        let freed_log = freed.clone();
        e.register_double(HEAP_FREE, move |_, a| {
            freed_log.borrow_mut().push(a[0]);
            Ret::default()
        });
        let seen = WrapperSeen::default();
        let seen_log = seen.clone();
        e.register_double(SLOT_A, move |e, a| {
            let wrapper = a[1];
            let mut kept = vec![e.mem.u32(wrapper + 4), e.mem.u32(wrapper + 8)];
            kept.extend((0..4).map(|i| e.mem.u32(wrapper + 0x10 + 4 * i)));
            *seen_log.borrow_mut() = kept;
            Ret::default()
        });
        (seen, freed)
    }
    fn conversion_source(e: &mut Engine, mesh: u32) -> u32 {
        let source = e.mem.alloc(0x20);
        e.mem.set_u32(source + 4, mesh);
        e.mem.set_u32(source + 8, 0x7fa0_0000);
        for lane in 0..4 {
            e.mem.set_u32(source + 0x10 + 4 * lane, 0x20 + lane);
        }
        source
    }
    pub(crate) fn interlocked_doubles(e: &mut Engine) {
        e.register(INTERLOCKED_INCREMENT, |e, a| {
            let value = e.mem.u32(a[0]).wrapping_add(1);
            e.mem.set_u32(a[0], value);
            Ret {
                eax: value,
                ..Ret::default()
            }
        });
        e.register(INTERLOCKED_DECREMENT, |e, a| {
            let value = e.mem.u32(a[0]).wrapping_sub(1);
            e.mem.set_u32(a[0], value);
            Ret {
                eax: value,
                ..Ret::default()
            }
        });
    }
    fn object_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let object = e.mem.alloc(0x40);
        let vtable = e.mem.alloc(0x100);
        e.mem.set_u32(object, vtable);
        for &(slot, function) in slots {
            e.mem.set_u32(vtable + slot, function);
        }
        object
    }
    fn scope_word(e: &mut Engine) -> u32 {
        e.tls() + SCOPE_WORD
    }
    pub(crate) fn viewer_doubles(e: &mut Engine) {
        e.register(NI_GET_VIEWER_STRING, |_, a| Ret {
            eax: 0x7000 + a[0],
            ..Ret::default()
        });
        e.register(STRINGS_GROW, |_, _| Ret::default());
        e.register(STRINGS_SET_AT, |e, a| {
            let text = e.mem.u32(a[2]);
            e.mem.set_u32(a[0] + 0x20 + 4 * a[1], text);
            let size = e.mem.u16(a[0] + 0xa);
            e.mem.set_u16(a[0] + 0xa, size + 1);
            Ret::default()
        });
    }
    const ROUTER_CELL: u32 = 0x0900_0f00;
    type WrapperSeen = Rc<RefCell<Vec<u32>>>;
    fn noop(e: &mut Engine, addrs: &[u32]) {
        for &addr in addrs {
            e.register(addr, |_, _| Ret::default());
        }
    }
    pub(crate) const CLONE_LOCK: u32 = 0x00c8_76f0;
    pub(crate) const CLONE_UNLOCK: u32 = 0x00c8_7700;
    pub(crate) const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
    pub(crate) const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
    pub(crate) const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
    pub(crate) const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
    pub(crate) const SCOPE_WORD: u32 = 0x2b4;
    #[test]
    fn conversion_splits_the_mesh_into_sub_parts() {
        Diff::new(entry!(
            0x00cc_c980,
            service_ops::bhkextendedmeshshape::conversion_splits_the_mesh_into_sub_parts(Ptr, u32)
        ))
        .goes_by_address(&[0x00cc_b9a0, 0x00a5_b790, 0x00cc_baa0, 0x00ca_5620])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            interlocked_doubles(e);
            allocator_doubles(e);
            viewer_doubles(e);
            for counter in [COUNT_BASE_A, COUNT_BASE_B, COUNT_SHAPE] {
                e.map(counter, 4);
            }

            let (_seen, _freed) = conversion_doubles(e);
            let vertices: Vec<[u32; 3]> = (0..5u32)
                .map(|k| [3 * k + 1, 3 * k + 2, 3 * k + 3])
                .collect();
            let mut vertices_in = vertices.clone();
            vertices_in[0][0] = 0x7fa0_0000;
            let mesh = build_mesh(
                e,
                &[[0, 1, 2], [3, 4, 4]],
                &vertices_in,
                &[(0xa0, 3, 0xb0), (0xa1, 2, 0xb1)],
            );
            let source = conversion_source(e, mesh);
            let this = object_with_slots(e, &[(0xb0, SLOT_A)]);
            let word = scope_word(e);
            e.mem.set_u32(word, 0x33);
            args![this, source].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkfreelistmemorysystem {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const MEMORY_SYSTEM_PRINT: u32 = 0x00cb_c220;
    const ROUTER_GETTER: u32 = 0x00c8_5750;
    const STREAM_WRITE_TEXT: u32 = 0x00cc_01c0;
    const LIST_VTABLE: u32 = 0x4400_1200;
    const TARGET_B: u32 = 0x4400_0102;
    fn router_engine(e: &mut Engine) -> u32 {
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
        vtable_with(e, ALLOCATOR_VTABLE, &[(0x10, TARGET_A)]);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x14, allocator);
        e.register_double(ROUTER_GETTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(TARGET_A, |_, _| Ret::default());
        allocator
    }
    fn vtable_with(e: &mut Engine, address: u32, slots: &[(u32, u32)]) {
        e.map(address, 0x80);
        for (offset, target) in slots {
            e.mem.set_u32(address + offset, *target);
        }
    }
    fn zeroed_system(e: &mut Engine) -> u32 {
        e.mem.alloc(0x3400)
    }
    const ALLOCATOR_VTABLE: u32 = 0x4400_1100;
    const TARGET_A: u32 = 0x4400_0101;
    const BASE_ALLOCATOR_DESTRUCTOR: u32 = 0x00cb_f1a0;
    const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;
    const FREE_LIST_ALLOCATOR_DESTRUCTOR: u32 = 0x00d5_ffd0;
    const MEMORY_SYSTEM_BASE_DESTRUCTOR: u32 = 0x00cb_bfe0;
    const SOLVER_ALLOCATOR_DESTRUCTOR: u32 = 0x00d5_e940;
    const SYSTEM_ALLOCATOR_GLOBAL: u32 = 0x0126_86cc;
    const THREAD_MEMORY_RELEASE_CACHED: u32 = 0x00d2_c7a0;
    fn destructor_doubles(e: &mut Engine) {
        e.map(SYSTEM_ALLOCATOR_GLOBAL & !0xfff, 0x1000);
        e.register(DELETE_CRITICAL_SECTION, |_, _| Ret::default());
        e.register(THREAD_MEMORY_RELEASE_CACHED, |_, _| Ret::default());
        e.register(BASE_ALLOCATOR_DESTRUCTOR, |_, _| Ret::default());
        e.register(SOLVER_ALLOCATOR_DESTRUCTOR, |_, _| Ret::default());
        e.register(FREE_LIST_ALLOCATOR_DESTRUCTOR, |_, _| Ret::default());
        e.register(MEMORY_SYSTEM_BASE_DESTRUCTOR, |_, _| Ret::default());
    }
    #[test]
    fn hk_free_list_memory_system_print_statistics() {
        Diff::new(entry!(
            0x00cd_0b30,
            service_ops::hkfreelistmemorysystem::hk_free_list_memory_system_print_statistics(
                Ptr, u32
            )
        ))
        .goes_by_address(&[0x00cc_01c0, 0x00c8_5750, 0x00c9_0940, 0x00cd_0c80])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let _allocator = router_engine(e);
            e.register(STREAM_WRITE_TEXT, |_, _| Ret::default());
            e.register(ARRAY_RESERVE_MORE, |e, a| {
                let data = e.mem.alloc(16);
                e.mem.set_u32(a[1], data);
                e.mem.set_u32(a[1] + 8, 4);
                Ret::default()
            });
            let system = zeroed_system(e);
            e.register_double(MEMORY_SYSTEM_PRINT, move |e, a| {
                assert_eq!((a.len(), a[0]), (2, 0x7000));
                assert_eq!(e.mem.u32(a[1]), 0x5555);
                assert_eq!(e.mem.u32(a[1] + 8), 2);
                assert_eq!(e.mem.u32(a[1] + 0x14), 2);
                assert_eq!(e.mem.u32(a[1] + 0x20), 0x3333);
                let first = e.mem.u32(a[1] + 4);
                assert_eq!(e.mem.u32(first), system + 0xc6c);
                assert_eq!(e.mem.u32(first + 4), system + 0xc6c + 3 * 0x138);
                let second = e.mem.u32(a[1] + 0x10);
                assert_eq!(e.mem.u32(second), 0xaaaa);
                assert_eq!(e.mem.u32(second + 4), 0xbbbb);
                Ret::default()
            });
            e.mem.set_u32(system + 0xb08, 0x5555);
            e.mem.set_u32(system + 0x1c, LIST_VTABLE);
            vtable_with(e, LIST_VTABLE, &[(0x50, TARGET_B)]);
            e.register(TARGET_B, |_, _| Ret {
                eax: 0x3333,
                ..Ret::default()
            });
            for (index, router_word) in [(0u32, 0xaaaau32), (3, 0xbbbb)] {
                let record = system + 0xc6c + index * 0x138;
                e.mem.set_u8(record + 0x12c, 1);
                e.mem.set_u32(record + 0x134, router_word);
            }

            args![system, 0x7000u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_free_list_memory_system_scalar_deleting_destructor() {
        Diff::new(entry!(0x00cd_0c70, service_ops::hkfreelistmemorysystem::hk_free_list_memory_system_scalar_deleting_destructor(Ptr, u32) -> Ptr)).goes_by_address(&[0x00cd_09d0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        destructor_doubles(e);
        let system = zeroed_system(e);

args![system, 1u32].to_vec()
}).run().assert_same();
    }
}

mod hkvisualdebugger {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::collections::VecDeque;
    use std::rc::Rc;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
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
    fn log_calls_to(e: &mut Engine, addr: u32) -> Log {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let kept = log.clone();
        e.register_double(addr, move |_, a| {
            kept.borrow_mut().push(a.to_vec());
            Ret::default()
        });
        log
    }
    type Log = Rc<RefCell<Vec<Vec<u32>>>>;
    const ARCHIVE_STREAM_WRITER: u32 = 0x00d6_0800;
    const ARCHIVE_WRITE32U: u32 = 0x00d6_0960;
    const ARCHIVE_WRITE_FLAG: u32 = 0x00d6_05d0;
    const ARCHIVE_WRITE_FLOAT32: u32 = 0x00d6_09c0;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const CLIENT_CONSTRUCT: u32 = 0x00d6_0f30;
    const CLIENT_START: u32 = 0x00d6_0d80;
    const ERROR_HANDLER: u32 = 0x0126_8360;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const OSTREAM_CONSTRUCT: u32 = 0x00cb_1600;
    const OSTREAM_DESTRUCT: u32 = 0x00cc_00e0;
    const OSTREAM_INT: u32 = 0x00cc_0280;
    const OSTREAM_TEXT: u32 = 0x00cc_01c0;
    const SEND_VERSION_INFORMATION: u32 = 0x00d6_1290;
    type Events = Rc<RefCell<Vec<(&'static str, Vec<u32>)>>>;
    type Lives = Rc<RefCell<HashMap<u32, VecDeque<bool>>>>;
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
    const ALLOCATOR_OBJECT: u32 = 0x0062_0000;
    const ALLOCATOR_TABLE: u32 = 0x0062_1000;
    const DOUBLES: u32 = 0x0067_0000;
    const EMBEDDED_TABLE: u32 = 0x0063_0000;
    const FINDER_TABLE: u32 = 0x006a_0000;
    const HANDLER_TABLE: u32 = 0x0061_0000;
    const WRITER_TABLE: u32 = 0x0064_0000;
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
    #[test]
    fn the_sweep_deletes_the_clients_whose_first_word_is_null() {
        Diff::new(entry!(
            0x00cd_12b0,
            service_ops::hkvisualdebugger::the_sweep_deletes_the_clients_whose_first_word_is_null(
                Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let _removed = log_calls_to(e, REMOVE_REFERENCE);
            let this = debugger_with(e, &[(0, 0x51), (0x12, 0x52), (0, 0x53)]);
            args![this].to_vec()
        })
        .goes_by_address(&[0x00cd_0e60])
        .run()
        .assert_same();
    }

    #[test]
    fn hk_visual_debugger_create_client() {
        Diff::new(entry!(
            0x00cd_1440,
            service_ops::hkvisualdebugger::hk_visual_debugger_create_client(Ptr, u32, u32, u32)
        ))
        .goes_by_address(&[
            0x00c8_5750,
            0x00c9_08c0,
            0x00d6_0f30,
            0x00d6_0d80,
            0x00cd_0e00,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let events: Events = Rc::new(RefCell::new(Vec::new()));
            let lives: Lives = Rc::new(RefCell::new(HashMap::new()));
            install_world(e, &events);
            install_embedded_table(e, &events, &lives);
            install_reserve(e, &events);
            let _made = install_client_factory(e, &events, &lives);
            let this = e.mem.alloc(0x90);

            let names = e.mem.alloc(8);
            e.mem.set_u32(names, 0x21);
            e.mem.set_u32(names + 4, 0x300);
            e.mem.set_u32(this + 0x50, names);
            e.mem.set_u32(this + 0x54, 2);
            args![this, 0x91u32, 0x92u32, 0x93u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkmatrix3 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{service_ops, HAVOK};
    const ABS_MASK: u32 = 0x0101_7d10;
    const DETERMINANT_FLOOR_F32: u32 = 0x010c_b414;
    const DETERMINANT_FLOOR_F64: u32 = 0x010c_b418;
    const NEGATIVE_ZERO_F32: u32 = 0x010c_4990;
    const ONE_F32: u32 = 0x0101_2068;
    const ONE_F64: u32 = 0x0101_2070;
    fn store_lanes(e: &mut Engine, addr: u32, v: Lanes) {
        for (lane, value) in v.iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, *value);
        }
    }
    type Lanes = [f32; 4];
    fn matrix(e: &mut Engine, columns: [[f32; 3]; 3]) -> u32 {
        let m = e.mem.alloc(0x30);
        for (i, c) in columns.iter().enumerate() {
            store_lanes(e, m + 16 * i as u32, [c[0], c[1], c[2], 9.0]);
        }
        m
    }
    fn setup_constants(e: &mut Engine) {
        setup_mask(e);
        e.mem.set_u32(NEGATIVE_ZERO_F32, 0x8000_0000);
        e.mem.set_f32(ONE_F32, 1.0);
        e.mem.set_f64(ONE_F64, 1.0);
        e.mem.set_u32(DETERMINANT_FLOOR_F32, 0x1d00_0000);
        e.mem.set_u64(DETERMINANT_FLOOR_F64, 0x3ba0_0000_0000_0000);
    }
    fn setup_mask(e: &mut Engine) {
        e.map(0x0100_0000, 0x0030_0000);
        for lane in 0..4 {
            e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
        }
    }
    const SAMPLE: [[f32; 3]; 3] = [[1.0, 2.0, 3.0], [4.0, 5.0, 6.0], [7.0, 8.0, 9.0]];
    fn load_lanes(e: &Engine, addr: u32) -> Lanes {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    const IDENTITY: [[f32; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() <= 1e-5 * (1.0 + b.abs())
    }
    fn elements(e: &Engine, m: u32) -> [[f32; 3]; 3] {
        std::array::from_fn(|c| {
            let lanes = load_lanes(e, m + 16 * c as u32);
            [lanes[0], lanes[1], lanes[2]]
        })
    }
    fn product(a: [[f32; 3]; 3], b: [[f32; 3]; 3]) -> [[f32; 3]; 3] {
        std::array::from_fn(|j| {
            std::array::from_fn(|i| {
                (0..3)
                    .map(|k| f64::from(b[j][k]) * f64::from(a[k][i]))
                    .sum::<f64>() as f32
            })
        })
    }
    #[test]
    fn hk_matrix3_invert() {
        Diff::new(entry!(0x00cd_4f10, service_ops::hkmatrix3::hk_matrix3_invert(Ptr, f32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                setup_constants(e);
                let columns = [[1.0, 2.0, 3.0], [0.0, 1.0, 4.0], [5.0, 6.0, 0.0]];
                let m = matrix(e, columns);
                args![m, 0.001f32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_matrix3_set_mul_mat3_mat3() {
        Diff::new(entry!(
            0x00cd_5530,
            service_ops::hkmatrix3::hk_matrix3_set_mul_mat3_mat3(Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let a = matrix(e, [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]]);
            let b = matrix(e, SAMPLE);
            let dest = e.mem.alloc(0x30);
            args![dest, a, b].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn invert_symmetric_inverts_and_keeps_the_determinant_above_the_floor() {
        Diff::new(entry!(0x00cd_55a0, service_ops::hkmatrix3::invert_symmetric_inverts_and_keeps_the_determinant_above_the_floor(Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        setup_constants(e);
        let columns = [[2.0, 1.0, 0.0], [1.0, 2.0, 0.0], [0.0, 0.0, 3.0]];
        let m = matrix(e, columns);
        e.call(0x00cd_5050, &args![m]);
        let inverse = elements(e, m);
        let check = product(inverse, columns);
        for c in 0..3 {
            for r in 0..3 {
                assert!(close(check[c][r], IDENTITY[c][r]), "{check:?}");
            }
        }

        let tiny = 1e-8f32;
        let small = matrix(
            e,
            [[tiny, 0.0, 0.0], [0.0, tiny, 0.0], [0.0, 0.0, tiny]],
        );
        e.call(0x00cd_5050, &args![small]);
        let expected = (tiny * tiny) * f32::from_bits(0x6200_0000);
        assert_eq!(e.mem.f32(small), expected);
        assert_eq!(e.mem.f32(small + 0x14), expected);
        assert_eq!(e.mem.f32(small + 0x28), expected);

        let again = matrix(e, columns);
args![again].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_matrix3_set_mul_inverse() {
        Diff::new(entry!(
            0x00cd_5610,
            service_ops::hkmatrix3::hk_matrix3_set_mul_inverse(Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let a = matrix(e, SAMPLE);
            let b = matrix(e, [[1.0, 2.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
            let this = e.mem.alloc(0x30);
            args![this, a, b].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_matrix3_mul() {
        Diff::new(entry!(
            0x00cd_5680,
            service_ops::hkmatrix3::hk_matrix3_mul(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = matrix(e, [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]]);
            let other = matrix(e, [[1.0, 2.0, 3.0], [4.0, 5.0, 6.0], [7.0, 8.0, 9.0]]);
            args![this, other].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_90_decomposition_copies_three_vectors_and_reports_a_zero_flag_byte {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const DECOMPOSE_TRANSFORM: u32 = 0x00d7_2e90;
    fn words(e: &Engine, at: u32, count: u32) -> Vec<u32> {
        (0..count).map(|i| e.mem.u32(at + 4 * i)).collect()
    }
    const BUILD_MATRIX: u32 = 0x00cb_2d90;
    const COPY_MASKED_MATRIX: u32 = 0x00cb_2050;
    const MATRIX_MULTIPLY: u32 = 0x00cd_55b0;
    #[test]
    fn decomposition_copies_three_vectors_and_reports_a_zero_flag_byte() {
        Diff::new(entry!(0x00ce_52e0, service_ops::support_90_decomposition_copies_three_vectors_and_reports_a_zero_flag_byte::decomposition_copies_three_vectors_and_reports_a_zero_flag_byte(Ptr, Ptr))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        e.register_double(DECOMPOSE_TRANSFORM, |e, a| {
            for i in 0..12 {
                e.mem.set_u32(a[1] + 4 * i, 0xd000 + i);
            }
            e.mem.set_u8(a[1] + 0x31, 0);
            e.mem.set_u8(a[1] + 0x30, 9);
            Ret::default()
        });
        let this = e.mem.alloc(0x40);
        let out = e.mem.alloc(8);
        let input = e.mem.alloc(0x40);
        e.mem.set_u8(out, 0xee);
        e.call(0x00ce_5290, &args![this, out, input]);
        assert_eq!(e.mem.u8(out), 1);
        assert_eq!(
            words(e, this, 12),
            (0..12).map(|i| 0xd000 + i).collect::<Vec<_>>()
        );
        assert_eq!(e.mem.u32(this + 0x30), 0);

        e.register_double(DECOMPOSE_TRANSFORM, |e, a| {
            e.mem.set_u8(a[1] + 0x31, 1);
            Ret::default()
        });
        e.call(0x00ce_5290, &args![this, out, input]);
        assert_eq!(e.mem.u8(out), 0);
        let seen = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&seen);
        e.register_double(DECOMPOSE_TRANSFORM, move |e, a| {
            sink.borrow_mut().push(a[0]);
            for i in 0..12 {
                e.mem.set_u32(a[1] + 4 * i, 0xe000 + i);
            }
            Ret::default()
        });
args![this, input].to_vec()
}).goes_by_address(&[0x00ce_5290]).run().assert_same();
    }

    #[test]
    fn transform_is_built_from_the_product_and_the_translation() {
        Diff::new(entry!(0x00ce_5300, service_ops::support_90_decomposition_copies_three_vectors_and_reports_a_zero_flag_byte::transform_is_built_from_the_product_and_the_translation(Ptr, Ptr))).goes_by_address(&[0x00ce_51f0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&log);
        e.register_double(BUILD_MATRIX, move |e, a| {
            sink.borrow_mut().push((1, vec![a[1]]));
            for i in 0..12 {
                e.mem.set_u32(a[0] + 4 * i, 0xa000 + i);
            }
            Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(MATRIX_MULTIPLY, move |e, a| {

            let scale: Vec<u32> = (0..12).map(|i| e.mem.u32(a[2] + 4 * i)).collect();
            let rotation: Vec<u32> = (0..12).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            sink.borrow_mut().push((2, [scale, rotation].concat()));
            for i in 0..12 {
                e.mem.set_u32(a[0] + 4 * i, 0xb000 + i);
            }
            Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(COPY_MASKED_MATRIX, move |e, a| {
            let matrix: Vec<u32> = (0..16).map(|i| e.mem.u32(a[0] + 4 * i)).collect();
            sink.borrow_mut().push((3, [matrix, vec![a[1]]].concat()));
            Ret::default()
        });
        let this = e.mem.alloc(0x40);
        for i in 0..4 {
            e.mem.set_u32(this + 4 * i, 0xc000 + i);
        }
        e.mem.set_u32(this + 0x20, 0x4000_0000);
        e.mem.set_u32(this + 0x24, 0x7f80_0001);
        e.mem.set_u32(this + 0x28, 0x4040_0000);
        let out = e.mem.alloc(0x40);
        e.call(0x00ce_51f0, &args![this, out]);
        let calls = log.borrow().clone();
        assert_eq!(calls[0], (1, vec![this + 0x10]));
        let diagonal = [
            0x4000_0000,
            0,
            0,
            0,
            0,
            0x7fc0_0001,
            0,
            0,
            0,
            0,
            0x4040_0000,
            0,
        ];
        let rotation: Vec<u32> = (0..12).map(|i| 0xa000 + i).collect();
        assert_eq!(calls[1], (2, [diagonal.to_vec(), rotation].concat()));
        let mut matrix: Vec<u32> = (0..12).map(|i| 0xb000 + i).collect();
        matrix.extend([0xc000, 0xc001, 0xc002, 0xc003]);
        matrix.push(out);
        assert_eq!(calls[2], (3, matrix));
args![this, out].to_vec()
}).run().assert_same();
    }
}

mod hkaskeletonmapperutils {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    type Vec4 = [f32; 4];
    const CHAIN_TOLERANCE: u32 = 0x0107_18c0;
    pub(crate) const CONJUGATE_MASK: u32 = 0x010c_4c00;
    const FLOAT_ONE: u32 = 0x0101_2068;
    pub(crate) const IDENTITY_QUATERNION: u32 = 0x010c_71b0;
    const MAPPING_IS_VALID: u32 = 0x00ce_50e0;
    pub(crate) const QUATERNION_SET_MUL: u32 = 0x00c6_6320;
    const QUATERNION_SET_MUL_2: u32 = 0x00c7_4ac0;
    const REPORT_BUILDER_CONSTRUCT: u32 = 0x00cb_1600;
    const REPORT_BUILDER_DESTRUCT: u32 = 0x00cc_00e0;
    const REPORT_BUILDER_TEXT: u32 = 0x00cc_01c0;
    const REPORT_SINK: u32 = 0x0126_8360;
    pub(crate) const ROTATION_BIAS: u32 = 0x010c_71e0;
    pub(crate) const XYZ_MASK: u32 = 0x010c_4c10;
    fn install_quaternion_doubles(e: &mut Engine) {
        e.register(QUATERNION_SET_MUL, |e, a| {
            let left = load_vec(e, a[1]);
            store_vec(e, a[0], left);
            Ret::default()
        });
        e.register(QUATERNION_SET_MUL_2, |e, a| {
            let left = load_vec(e, a[1]);
            store_vec(e, a[0], left);
            Ret::default()
        });
    }
    fn install_report(e: &mut Engine) {
        for address in [
            REPORT_BUILDER_CONSTRUCT,
            REPORT_BUILDER_TEXT,
            REPORT_BUILDER_DESTRUCT,
            SINK_SLOT,
        ] {
            e.register(address, |_, _| Ret::default());
        }
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, SINK_SLOT);
        let sink = e.mem.alloc(0x10);
        e.mem.set_u32(sink, vtable);
        e.mem.set_u32(REPORT_SINK, sink);
    }
    fn install_validity(e: &mut Engine, valid: bool) {
        if valid {
            e.register(MAPPING_IS_VALID, |e, a| {
                e.mem.set_u8(a[1], 1);
                Ret {
                    eax: a[1],
                    ..Ret::default()
                }
            });
        } else {
            e.register(MAPPING_IS_VALID, |e, a| {
                e.mem.set_u8(a[1], 0);
                Ret {
                    eax: a[1],
                    ..Ret::default()
                }
            });
        }
    }
    fn set_bone(e: &mut Engine, bones: u32, index: u32, translation: Vec4, rotation: Vec4) {
        store_vec(e, bones + 0x30 * index, translation);
        store_vec(e, bones + 0x30 * index + 0x10, rotation);
        store_vec(e, bones + 0x30 * index + 0x20, [1.0; 4]);
    }
    const SINK_SLOT: u32 = 0x0900_00c0;
    pub(crate) const HALF_F32: u32 = 0x0101_6248;
    pub(crate) const ONES: u32 = 0x010c_7170;
    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;
    pub(crate) const THREE_F32: u32 = 0x0101_7718;
    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;
    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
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
    #[test]
    fn hka_skeleton_mapper_utils_compute_chain_mapping() {
        Diff::new(entry!(
            0x00ce_5f90,
            service_ops::hkaskeletonmapperutils::hka_skeleton_mapper_utils_compute_chain_mapping(
                u32, Ptr, i16, Ptr, i16, Ptr, f32, f32
            )
        ))
        .goes_by_address(&[0x00ce_5a70])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);
            e.mem.set_f32(FLOAT_ONE, 1.0);
            store_vec(e, ROTATION_BIAS, [-0.5; 4]);
            store_vec(e, ONES, [1.0; 4]);
            store_bits(e, SIGN_MASK, [0x8000_0000; 4]);
            store_bits(
                e,
                CONJUGATE_MASK,
                [0x8000_0000, 0x8000_0000, 0x8000_0000, 0],
            );
            store_bits(e, XYZ_MASK, [u32::MAX, u32::MAX, u32::MAX, 0]);
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(HALF_F32, 0.5);
            e.mem.set_f32(THREE_F32, 3.0);
            e.mem.set_u32(CHAIN_TOLERANCE, 0x3727_c5ac);

            install_report(e);
            install_validity(e, true);
            install_quaternion_doubles(e);
            let bones_a = e.mem.alloc(0x90);
            let bones_b = e.mem.alloc(0x90);
            let identity = [0.0, 0.0, 0.0, 1.0];
            set_bone(e, bones_a, 1, [3.0, 4.0, 0.0, 0.0], identity);
            set_bone(e, bones_b, 0, [0.0, 0.0, 10.0, 0.0], identity);
            let out = e.mem.alloc(0x30);
            args![
                1u32,
                bones_a,
                1i16,
                bones_b + 0x30,
                -1i16,
                out,
                1.0e-5f32,
                7.0f32
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkswepttransformutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const EIGHTH_F64: u32 = 0x0109_24a8;
    const EPSILON_F32: u32 = 0x0104_da4c;
    const HALF_F32: u32 = 0x0101_6248;
    const HALF_F64: u32 = 0x0101_1588;
    type Lanes = [f32; 4];
    const ONES_F32X4: u32 = 0x010e_c7f0;
    const ONE_F64: u32 = 0x0101_2070;
    const ROTATION_SET: u32 = 0x00cb_2d90;
    const THREE_F32: u32 = 0x0101_7718;
    const THREE_HALVES_F64: u32 = 0x0101_6ff0;
    const THREE_QUARTERS_F64: u32 = 0x0101_de30;
    const XYZ_MASK: u32 = 0x010c_bfc0;
    const ZERO_F32: u32 = 0x0101_1d78;
    fn load_lanes(e: &Engine, address: u32) -> Lanes {
        std::array::from_fn(|lane| e.mem.f32(address + 4 * lane as u32))
    }
    fn store_lanes(e: &mut Engine, address: u32, value: Lanes) {
        for (lane, word) in value.iter().enumerate() {
            e.mem.set_f32(address + 4 * lane as u32, *word);
        }
    }
    const IDENTITY: [Lanes; 3] = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
    ];
    fn install_rotation_set(e: &mut Engine, columns: [Lanes; 3]) -> Quaternions {
        let log: Quaternions = Rc::new(RefCell::new(Vec::new()));
        let seen = Rc::clone(&log);
        e.register_double(ROTATION_SET, move |e, a| {
            seen.borrow_mut().push(load_lanes(e, a[1]));
            for (index, column) in columns.iter().enumerate() {
                store_lanes(e, a[0] + 0x10 * index as u32, *column);
            }
            Ret::default()
        });
        log
    }
    fn motion_state(e: &mut Engine) -> u32 {
        record(
            e,
            0xa0,
            &[
                (0x40, [1.0, 2.0, 3.0, 1.0]),
                (0x50, [5.0, 6.0, 7.0, 0.5]),
                (0x60, [0.0, 0.0, 0.0, 1.0]),
                (0x70, [0.0, 0.6, 0.0, 0.8]),
                (0x80, [1.0, 1.0, 1.0, 0.0]),
                (0x90, [4.0, 8.0, 12.0, 16.0]),
            ],
        )
    }
    fn record(e: &mut Engine, size: u32, fields: &[(u32, Lanes)]) -> u32 {
        let at = e.mem.alloc(size);
        for (offset, lanes) in fields {
            store_lanes(e, at + offset, *lanes);
        }
        at
    }
    type Quaternions = Rc<RefCell<Vec<Lanes>>>;
    #[test]
    fn hk_swept_transform_util_warp_to_rotation() {
        Diff::new(entry!(
            0x00cf_2160,
            service_ops::hkswepttransformutil::hk_swept_transform_util_warp_to_rotation(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00cf_1f80])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(EIGHTH_F64, 0.125f64);
            e.set_global(THREE_QUARTERS_F64, 0.75f64);
            e.set_global(HALF_F64, 0.5f64);
            e.set_global(THREE_HALVES_F64, 1.5f64);
            e.set_global(ONE_F64, 1.0f64);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(EPSILON_F32, 1.192_092_9e-7f32);
            for lane in 0..4 {
                e.set_global(ONES_F32X4 + 4 * lane, 1.0f32);
                e.set_global(XYZ_MASK + 4 * lane, if lane < 3 { u32::MAX } else { 0 });
            }

            let _log = install_rotation_set(e, IDENTITY);
            let state = motion_state(e);
            store_lanes(e, state + 0x30, [7.0, 8.0, 9.0, 1.0]);
            let rotation = record(e, 0x10, &[(0, [0.0, 0.0, 0.0, 1.0])]);
            args![rotation, state].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpaabbphantom {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    const COPY_PROPERTIES: u32 = 0x00ca_92a0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const WORLD_OBJECT_CONSTRUCT: u32 = 0x00cd_2ce0;
    const FREE_SIZED_SLOT_DOUBLE: u32 = 0x0900_0023;
    const TAKE_SIZED_SLOT_DOUBLE: u32 = 0x0900_0022;
    const TAKE_SLOT_DOUBLE: u32 = 0x0900_0021;
    fn object(e: &mut Engine, size: u32, vt: u32) -> u32 {
        let o = e.mem.alloc(size);
        e.mem.set_u32(o, vt);
        o
    }
    fn vtable(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x40);
        for (offset, target) in slots {
            e.mem.set_u32(table + offset, *target);
        }
        table
    }
    #[test]
    fn hkp_aabb_phantom_clone() {
        Diff::new(
            entry!(0x00cf_2d50, service_ops::hkpaabbphantom::hkp_aabb_phantom_clone(Ptr) -> Ptr),
        )
        .goes_by_address(&[0x00c8_5750, 0x00cf_2cb0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.register_double(WORLD_OBJECT_CONSTRUCT, |_, _| Ret::default());
            e.register_double(COPY_PROPERTIES, |_, _| Ret::default());
            e.register_double(TAKE_SLOT_DOUBLE, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });

            e.register_double(TAKE_SIZED_SLOT_DOUBLE, |e, a| {
                let wanted = e.mem.u32(a[1]);
                e.mem.set_u32(a[1], wanted + 6);
                Ret {
                    eax: e.mem.alloc(wanted + 6),
                    ..Ret::default()
                }
            });
            e.register_double(FREE_SIZED_SLOT_DOUBLE, |_, _| Ret::default());
            let allocator_vtable = vtable(
                e,
                &[
                    (4, TAKE_SLOT_DOUBLE),
                    (0xc, TAKE_SIZED_SLOT_DOUBLE),
                    (0x10, FREE_SIZED_SLOT_DOUBLE),
                ],
            );
            let router = e.mem.alloc(0x20);
            let allocator = object(e, 0x10, allocator_vtable);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let phantom = e.mem.alloc(0xe0);
            e.mem.set_u32(phantom + 0x2c, 0x4242);
            for i in 0..8u32 {
                e.mem.set_u32(phantom + 0xb0 + 4 * i, 0x300 + i);
            }

            let overlap = e.mem.alloc(8);
            e.mem.set_u32(overlap, 0xaa);
            e.mem.set_u32(overlap + 4, 0xbb);
            let listeners = e.mem.alloc(12);
            for i in 0..3u32 {
                e.mem.set_u32(listeners + 4 * i, 0xc0 + i);
            }
            e.mem.set_u32(phantom + 0x8c, overlap);
            e.mem.set_u32(phantom + 0x90, 2);
            e.mem.set_u32(phantom + 0x94, 2);
            e.mem.set_u32(phantom + 0x98, listeners);
            e.mem.set_u32(phantom + 0x9c, 3);
            e.mem.set_u32(phantom + 0xa0, 3);
            args![phantom].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpbinaryaction {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const ATTACH_ENTITY: u32 = 0x00c9_2bd0;
    const DETACH_ENTITY: u32 = 0x00c9_76a0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const REMOVE_ACTION_IMMEDIATELY: u32 = 0x00c9_7510;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const STRING_PTR_CONSTRUCT: u32 = 0x00cb_0a60;
    const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;
    const WORLD: u32 = 0x08;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    #[test]
    fn hkp_binary_action_construct() {
        Diff::new(entry!(0x00cf_4d80, service_ops::hkpbinaryaction::hkp_binary_action_construct(Ptr, u32, u32, u32) -> Ptr)).goes_by_address(&[0x00cf_4ca0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let allocator = e.mem.alloc(0x10);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        for address in [
            ADD_REFERENCE,
            REMOVE_REFERENCE,
            REMOVE_ACTION_IMMEDIATELY,
            DETACH_ENTITY,
            ATTACH_ENTITY,
            STRING_PTR_CONSTRUCT,
            STRING_PTR_DESTRUCT,
            ARRAY_RESERVE_MORE,
        ] {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        let ( _log, _) = (log, allocator);
        let action = e.mem.alloc(0x40);
        e.mem.set_u32(action + WORLD, 0x99);
args![action, 0x1000u32, 0x2000u32, 0x55u32].to_vec()
}).run().assert_same();
    }
}

mod support_90_first_set_bit_starts_from_minus_one {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{service_ops, HAVOK};
    fn bit_set(e: &mut Engine, count: i32, bits: &[u32]) -> u32 {
        let this = e.mem.alloc(0x80);
        e.mem.set_i32(this + 0xc, count);
        for bit in bits {
            let at = this + 0x40 + (bit >> 5) * 4;
            let word = e.mem.u32(at);
            e.mem.set_u32(at, word | (1 << (bit & 31)));
        }
        this
    }
    #[test]
    fn first_set_bit_starts_from_minus_one() {
        Diff::new(entry!(0x00cf_5880, service_ops::support_90_first_set_bit_starts_from_minus_one::first_set_bit_starts_from_minus_one(Ptr) -> i32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let this = bit_set(e, 64, &[0, 7]);
args![this].to_vec()
}).run().assert_same();
    }
}

mod hkptransformshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use engine_typed::havok::service_ops::layouts::HkpTransformShape;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const QUATERNION_SET: u32 = 0x00cb_26e0;

    fn log_calls(e: &mut Engine, address: u32, eax: u32) -> Rc<RefCell<Vec<Vec<u32>>>> {
        let log = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&log);
        e.register_double(address, move |_, a| {
            sink.borrow_mut().push(a.to_vec());
            Ret {
                eax,
                ..Ret::default()
            }
        });
        log
    }

    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;
    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;
    #[test]
    fn hkp_transform_shape_hkp_transform_shape() {
        Diff::new(entry!(
            0x00cf_5990,
            service_ops::hkptransformshape::hkp_transform_shape_hkp_transform_shape(
                Ptr<HkpTransformShape>,
                Ptr,
                Ptr,
            )
                -> Ptr<
                HkpTransformShape,
            >
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            let stream = e.mem.alloc(0x100);
            e.mem.set_u32(stream + 4, stream + 0x20);
            e.mem.set_u32(stream + 0xc, stream + 0x20);
            e.mem.set_u32(PROFILE_SLOT, 2);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });

            let _added = log_calls(e, ADD_REFERENCE, 0);
            log_calls(e, QUATERNION_SET, 0);
            let source = e.mem.alloc(0x40);
            e.mem.set_u32(source + 0x3c, 0xfeed);
            let shape = e.mem.alloc(0x70);
            e.mem.set_u16(shape + 4, 0x70);
            args![shape, 0x4242u32, source].to_vec()
        })
        .goes_by_address(&[0x00cf_5950])
        .run()
        .assert_same();
    }
}

mod hkpsimulation {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BACK_STEP_MOTION_STATE: u32 = 0x00cf_1b10;
    const COLLIDE_ENTITIES_BROAD_PHASE_DISCRETE: u32 = 0x00cf_9c60;
    const ENTITY_BATCH_RECALC_AABB: u32 = 0x00d1_a330;
    const RIGID_MOTION_UTIL_STEP: u32 = 0x00d2_8680;
    const WORLD_GET_CURRENT_PSI_TIME: u32 = 0x00c9_1030;
    const WORLD_GET_CURRENT_TIME: u32 = 0x00c9_1020;
    const WORLD_UNLOCK_FIRST: u32 = 0x00c9_1120;
    const WORLD_UNLOCK_SECOND: u32 = 0x00c9_1140;
    type EventLog = Rc<RefCell<Vec<Vec<u32>>>>;
    fn reintegrate_doubles(e: &mut Engine) {
        e.register_double(WORLD_GET_CURRENT_TIME, |_, _| Ret {
            st0: 1.0,
            ..Ret::default()
        });
        e.register_double(WORLD_GET_CURRENT_PSI_TIME, |_, _| Ret {
            st0: 2.0,
            ..Ret::default()
        });
        noop(e, BACK_STEP_MOTION_STATE);
        noop(e, COLLIDE_ENTITIES_BROAD_PHASE_DISCRETE);
        noop(e, ENTITY_BATCH_RECALC_AABB);
        noop(e, COLLIDE_ROUTINE);
        unlock_doubles(e);
    }
    fn simulation(e: &mut Engine, world: u32) -> u32 {
        let table = 0x0900_0f00;
        let slots: Vec<u32> = (0..16).map(|slot| SLOT_DOUBLES + 4 * slot).collect();
        e.put_vtable(table, &slots);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this, table);
        e.mem.set_u32(this + 0xc, world);
        this
    }
    fn words_at(e: &Engine, at: u32, count: u32) -> Vec<u32> {
        (0..count).map(|word| e.mem.u32(at + 4 * word)).collect()
    }
    const COLLIDE_ROUTINE: u32 = 0x00cf_9480;
    const SLOT_DOUBLES: u32 = 0x0900_1000;
    fn noop(e: &mut Engine, addr: u32) {
        e.register_double(addr, |_, _| Ret::default());
    }
    fn unlock_doubles(e: &mut Engine) {
        noop(e, WORLD_UNLOCK_FIRST);
        noop(e, WORLD_UNLOCK_SECOND);
    }
    const COLLISION_INPUT_PREPARE_COPY: u32 = 0x00cf_a7d0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    #[test]
    fn hkp_simulation_reintegrate_and_recollide_entities() {
        Diff::new(entry!(
            0x00cf_a470,
            service_ops::hkpsimulation::hkp_simulation_reintegrate_and_recollide_entities(
                Ptr, u32, i32, u32, u32
            )
        ))
        .goes_by_address(&[
            0x00c9_1020,
            0x00c9_1030,
            0x00cf_a400,
            0x00c9_1120,
            0x00c9_1140,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let world = e.mem.alloc(0x400);
            let collision_input = e.mem.alloc(0x80);
            e.mem.set_u32(world + 0x78, collision_input);
            let this = simulation(e, world);
            reintegrate_doubles(e);
            let motion_steps: EventLog = Rc::new(RefCell::new(Vec::new()));
            let motion_log = Rc::clone(&motion_steps);
            e.register_double(RIGID_MOTION_UTIL_STEP, move |e, a| {
                let mut entry = a[1..].to_vec();
                entry.extend(words_at(e, a[0], 4));
                motion_log.borrow_mut().push(entry);
                Ret::default()
            });

            let entity_array = e.mem.alloc(0x10);
            let entities: Vec<u32> = (0..2).map(|_| e.mem.alloc(0x200)).collect();
            e.mem.set_u8(entities[0] + 0xe8, 5);
            e.mem.set_u32(entity_array, entities[0]);
            e.mem.set_u32(entity_array + 4, entities[1]);

            e.mem.set_u32(world + 0x8c, 1);
            e.mem.set_u32(world + 0xa4, 1);
            e.mem.set_u32(world + 0x90, 1);
            args![this, entity_array, 2i32, world, 7u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_simulation_collide_entities_discrete() {
        Diff::new(entry!(
            0x00cf_a5f0,
            service_ops::hkpsimulation::hkp_simulation_collide_entities_discrete(
                Ptr, u32, i32, u32, Ptr, u32
            )
        ))
        .goes_by_address(&[0x00cf_a7d0, 0x00cf_a400, 0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let world = e.mem.alloc(0x400);
            let collision_input = e.mem.alloc(0x80);
            for word in 0..0x14u32 {
                e.mem.set_u32(collision_input + 4 * word, 0x1000 + word);
            }
            e.mem.set_u32(world + 0x78, collision_input);
            let this = simulation(e, world);
            let block = 0x0123_4000u32;
            e.register_double(COLLISION_INPUT_PREPARE_COPY, move |e, a| {
                e.mem.set_u32(a[0] + 0x64, block);
                Ret::default()
            });
            noop(e, COLLIDE_ENTITIES_BROAD_PHASE_DISCRETE);
            unlock_doubles(e);
            let seen: EventLog = Rc::new(RefCell::new(Vec::new()));
            let seen_log = Rc::clone(&seen);
            e.register_double(COLLIDE_ROUTINE, move |e, a| {
                let mut entry = a.to_vec();
                entry.push(e.mem.u32(a[3] + 0x4c));
                entry.extend(words_at(e, a[3] + 0x50, 4));
                entry.push(e.mem.u32(a[3] + 0x64));
                seen_log.borrow_mut().push(entry);
                Ret::default()
            });
            let freed: EventLog = Rc::new(RefCell::new(Vec::new()));
            let free_log = Rc::clone(&freed);
            let free_slot = 0x0900_2400;
            e.register_double(free_slot, move |_, a| {
                free_log.borrow_mut().push(a.to_vec());
                Ret::default()
            });
            let allocator_table = 0x0900_2500;
            e.put_vtable(allocator_table, &[0, 0, free_slot]);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, allocator_table);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
            let step = e.mem.alloc(0x10);
            for (word, value) in [1.0f32, 2.0, 1.0, 1.0].into_iter().enumerate() {
                e.mem.set_f32(step + 4 * word as u32, value);
            }
            args![this, 0x500u32, 4i32, world, step, 9u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpsimpleworldraycaster {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    type EventLog = Rc<RefCell<Vec<Vec<u32>>>>;
    fn broad_phase(e: &mut Engine, log: &EventLog, scratch_size: u32) -> u32 {
        let table = 0x0900_3000;
        e.put_vtable(
            table,
            &(0..0x1c)
                .map(|slot| 0x0900_3100 + 4 * slot)
                .collect::<Vec<u32>>(),
        );
        for slot in [0x5cu32, 0x60, 0x68] {
            let slot_log = Rc::clone(log);
            e.register_double(0x0900_3100 + slot, move |e, a| {
                let mut entry = vec![slot];
                entry.extend_from_slice(a);
                if slot == 0x5c {
                    entry.extend((0..8).map(|word| e.mem.u32(a[1] + 4 * word)));
                }
                if slot == 0x68 {
                    entry.extend(load_bits(e, a[1]));
                    entry.extend(load_bits(e, a[1] + 0x10));
                }
                slot_log.borrow_mut().push(entry);
                Ret {
                    eax: scratch_size,
                    ..Ret::default()
                }
            });
        }
        let object = e.mem.alloc(0x10);
        e.mem.set_u32(object, table);
        object
    }
    fn profile_stream(e: &mut Engine) -> u32 {
        let stream = e.mem.alloc(0x40);
        e.mem.set_u32(stream + 4, stream + 0x20);
        e.mem.set_u32(stream + 0xc, stream + 0x20);
        e.set_global(PROFILE_SLOT, 3u32);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        stream
    }
    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;
    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;
    pub(crate) fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
        std::array::from_fn(|lane| e.mem.u32(addr + 4 * lane as u32))
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    #[test]
    fn hkp_simple_world_ray_caster_cast_ray_group() {
        Diff::new(entry!(
            0x00cf_ac20,
            service_ops::hkpsimpleworldraycaster::hkp_simple_world_ray_caster_cast_ray_group(
                Ptr, Ptr, Ptr, i32, u32, u32
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00cf_ab30])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _stream = profile_stream(e);
            let log: EventLog = Rc::new(RefCell::new(Vec::new()));

            let broad = broad_phase(e, &log, 100);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router, 0x7000);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let this = e.mem.alloc(0x40);
            let rays = e.mem.alloc(0x30 * 3);
            let ends = [
                ([1.0, 5.0, 0.0, 0.0], [2.0, -1.0, 3.0, 0.0]),
                ([-4.0, 0.0, 1.0, 0.0], [0.0, 9.0, 2.0, 0.0]),
                ([0.5, 0.5, -7.0, 0.0], [1.0, 1.0, 8.0, 0.0]),
            ];
            for (index, (start, end)) in ends.into_iter().enumerate() {
                store_vec(e, rays + 0x30 * index as u32, start);
                store_vec(e, rays + 0x30 * index as u32 + 0x10, end);
            }
            let outputs = e.mem.alloc(0x60 * 3);
            args![this, broad, rays, 3i32, 0x6000u32, outputs].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpcollisiondispatcher {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use engine_typed::havok::service_ops::layouts::HkpCollisionDispatcher;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_GROW: u32 = 0x00c9_0940;
    const HAS_ALTERNATE_TYPE: u32 = 0x110;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn dispatcher(e: &mut Engine) -> Ptr<HkpCollisionDispatcher> {
        e.new_object::<HkpCollisionDispatcher>()
    }
    fn install_allocator(e: &mut Engine) -> (Calls, Calls) {
        e.put_vtable(
            ALLOCATOR_VTABLE,
            &[0, 0, FREE_BLOCK_HANDLER, 0, FREE_BUFFER_HANDLER],
        );
        let allocator = e.mem.alloc(4);
        e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.mem.set_u32(router + 0x14, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
        let blocks: Calls = Rc::default();
        let buffers: Calls = Rc::default();
        let log = blocks.clone();
        e.register_double(FREE_BLOCK_HANDLER, move |_, a| {
            log.borrow_mut().push(a.to_vec());
            Ret::default()
        });
        let log = buffers.clone();
        e.register_double(FREE_BUFFER_HANDLER, move |_, a| {
            log.borrow_mut().push(a.to_vec());
            Ret::default()
        });
        (blocks, buffers)
    }
    const ALLOCATOR_VTABLE: u32 = 0x0200_0000;
    type Calls = Rc<RefCell<Vec<Vec<u32>>>>;
    const FREE_BLOCK_HANDLER: u32 = 0x0200_0100;
    const FREE_BUFFER_HANDLER: u32 = 0x0200_0104;
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const AGENT2_FUNC: u32 = 0x9a0;
    const AGENT2_FUNCS_SIZE: u32 = 0x14;
    const AGENT3_FUNC: u32 = 0x16b0;
    const REGISTER_DEFAULT_AGENT3: u32 = 0x00d9_23b0;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    fn inheritance_array(
        e: &mut Engine,
        this: Ptr<HkpCollisionDispatcher>,
        entries: &[(u32, u32)],
        capacity: u32,
    ) {
        let data = e.mem.alloc(8 * capacity);
        for (index, (primary, alternate)) in entries.iter().enumerate() {
            e.mem.set_u32(data + 8 * index as u32, *primary);
            e.mem.set_u32(data + 8 * index as u32 + 4, *alternate);
        }
        e.set(this, HkpCollisionDispatcher::m_shapeInheritanceData, data);
        e.set(
            this,
            HkpCollisionDispatcher::m_shapeInheritanceSize,
            entries.len() as i32,
        );
        e.set(
            this,
            HkpCollisionDispatcher::m_shapeInheritanceCapacityAndFlags,
            capacity,
        );
    }
    #[test]
    fn register_alternate_shape_type_appends_and_grows() {
        Diff::new(entry!(0x00cf_bf60, service_ops::hkpcollisiondispatcher::register_alternate_shape_type_appends_and_grows(Ptr<HkpCollisionDispatcher>, u32, u32))).goes_by_address(&[0x00cf_b510,0x00c8_5750,0x00c9_0940]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x0200_0000, 0x1000);


        install_allocator(e);
        e.register_double(ARRAY_GROW, |e, a| {
            let data = e.mem.alloc(64);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 8, 8);
            Ret::default()
        });
        let this = dispatcher(e);
        e.set(
            this,
            HkpCollisionDispatcher::m_shapeInheritanceCapacityAndFlags,
            0x8000_0000,
        );
        for index in 0..32 {
            e.mem
                .set_u32(this.addr() + HAS_ALTERNATE_TYPE + 4 * index, 1 << index);
        }
args![this, 5u32, 2u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn constructor_initialises_the_dispatcher() {
        Diff::new(entry!(
            0x00cf_c030,
            service_ops::hkpcollisiondispatcher::constructor_initialises_the_dispatcher(
                Ptr<HkpCollisionDispatcher>,
                u32,
                u32,
            )
                -> Ptr<
                HkpCollisionDispatcher,
            >
        ))
        .goes_by_address(&[0x00cf_b080])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x0200_0000, 0x1000);

            e.register(REGISTER_DEFAULT_AGENT3, |_, _| Ret::default());
            e.register(ADD_REFERENCE, |_, _| Ret::default());
            let this = dispatcher(e);
            e.mem
                .set_u8(this.addr() + AGENT2_FUNC + 0x10 + AGENT2_FUNCS_SIZE, 7);
            e.mem.set_u8(this.addr() + AGENT3_FUNC + 0x32, 7);
            args![this, 0x1234u32, 0x5000u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn destructor_releases_factories_and_the_array() {
        Diff::new(entry!(
            0x00cf_c140,
            service_ops::hkpcollisiondispatcher::destructor_releases_factories_and_the_array(
                Ptr<HkpCollisionDispatcher>,
            )
        ))
        .goes_by_address(&[0x00cf_bb40, 0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x0200_0000, 0x1000);

            let (_, _buffers) = install_allocator(e);
            e.register(REMOVE_REFERENCE, |_, _| Ret::default());
            let this = dispatcher(e);
            e.mem.set_u32(this.addr() + 0xc, 0x5000);
            e.mem.set_u32(this.addr() + 0xc + 4 * 9, 0x6000);
            inheritance_array(e, this, &[(1, 2)], 4);
            let _data = e.get(this, HkpCollisionDispatcher::m_shapeInheritanceData);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkjobqueue {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    const CRITICAL_SECTION_CONSTRUCT: u32 = 0x00cf_6da0;
    const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;
    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
    const HW_SETUP_DESTRUCT: u32 = 0x00cb_f490;
    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEM_COPY: u32 = 0x00cb_1260;
    const RING_CONSTRUCT: u32 = 0x00e4_6e80;
    const SEMAPHORE_ACQUIRE: u32 = 0x00d0_4380;
    const SEMAPHORE_CONSTRUCT: u32 = 0x00d0_4350;
    const SEMAPHORE_DESTRUCT: u32 = 0x00d0_4370;
    const SEMAPHORE_RELEASE: u32 = 0x00d0_43c0;
    const THREAD_INDEX_SLOT: u32 = 0x0126_87c8;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const TLS_SET_VALUE: u32 = 0x00fd_f04c;
    const ALLOCATOR_VTABLE: u32 = 0x0128_0000;
    const MONITOR_INDEX: u32 = 1;
    const ROUTER_CELL: u32 = 0x0127_0800;
    const THREAD_INDEX: u32 = 2;
    const TLS_TABLE: u32 = 0x0127_0000;
    fn new_queue(e: &mut Engine) -> (u32, u32) {
        let queue = e.mem.alloc(QUEUE_BYTES);
        let data = e.mem.alloc(SHARED_BYTES);
        e.mem.set_u32(queue + 0x18, data);
        (queue, data)
    }
    fn noop(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }
    fn semaphore_table(e: &mut Engine, queue: u32, count: u32) {
        e.mem.set_u32(queue + 0x8c, count);
        for i in 0..count {
            e.mem.set_u32(queue + 0x78 + 4 * i, 0x7000 + i);
        }
    }
    const QUEUE_BYTES: u32 = 0x1b0;
    const SHARED_BYTES: u32 = 0x170;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const EMPTY_CAPACITY: u32 = 0x8000_0000;
    const THREAD_COUNT_QUERY: u32 = 0x00cb_b960;
    fn ring_of(data: u32, index: u32) -> u32 {
        data.wrapping_add(index.wrapping_mul(RING_BYTES))
            .wrapping_add(RINGS_OFFSET)
    }
    const RINGS_OFFSET: u32 = 0x2c;
    const RING_BYTES: u32 = 0x14;
    fn ring(data: u32, index: u32) -> u32 {
        ring_of(data, index)
    }
    const JOB_BYTES: u32 = 0x80;
    fn make_job(e: &mut Engine, subtype: u8, job_type: u8, marker: u8) -> u32 {
        let job = e.mem.alloc(JOB_BYTES);
        e.mem.set_u8(job, subtype);
        e.mem.set_u8(job + 1, job_type);
        e.mem.set_u16(job + 4, 0x20);
        e.mem.set_u8(job + 8, marker);
        job
    }
    #[test]
    fn stores_the_mask_and_wakes_its_queue_when_a_thread_waits() {
        Diff::new(entry!(
            0x00d0_4450,
            service_ops::hkjobqueue::stores_the_mask_and_wakes_its_queue_when_a_thread_waits(
                Ptr, u32
            )
        ))
        .goes_by_address(&[0x00d0_4400, 0x00d0_43c0, 0x00d0_4420])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            e.map(TLS_TABLE, 0x1000);
            e.set_global(0x0126_835c, MONITOR_INDEX);
            e.set_global(THREAD_INDEX_SLOT, THREAD_INDEX);

            e.put_vtable(
                ALLOCATOR_VTABLE,
                &[0, 0x0900_0001, 0x0900_0002, 0x0900_0003, 0x0900_0004],
            );
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.mem.set_u32(ROUTER_CELL, router);
            e.register(MEMORY_ROUTER, |e, _| e.mem.u32(ROUTER_CELL).into_ret());
            e.register(0x0900_0001, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(0x0900_0002, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            e.register(0x0900_0003, |e, a| {
                let bytes = e.mem.u32(a[1]);
                e.mem.alloc(bytes).into_ret()
            });
            e.register(0x0900_0004, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            e.register(TLS_GET_VALUE, |e, a| {
                e.mem.u32(TLS_TABLE + 4 * a[0]).into_ret()
            });
            for address in [
                TLS_SET_VALUE,
                ENTER_CRITICAL_SECTION,
                LEAVE_CRITICAL_SECTION,
                DELETE_CRITICAL_SECTION,
                SEMAPHORE_RELEASE,
                SEMAPHORE_ACQUIRE,
                SEMAPHORE_DESTRUCT,
                CRITICAL_SECTION_CONSTRUCT,
                RING_CONSTRUCT,
                HW_SETUP_DESTRUCT,
            ] {
                e.register(address, noop);
            }
            e.register(SEMAPHORE_CONSTRUCT, |_, a| a[0].into_ret());
            e.register(MEM_COPY, |e, a| {
                let bytes = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &bytes);
                Ret::default()
            });

            let stream = e.mem.alloc(0x20);
            let records = e.mem.alloc(0x60);
            e.mem.set_u32(stream + 4, records);
            e.mem.set_u32(stream + 0xc, records + 0x60);
            e.mem.set_u32(TLS_TABLE + 4 * MONITOR_INDEX, stream);

            let (queue, data) = new_queue(e);
            semaphore_table(e, queue, 4);
            e.mem.set_u8(queue + 0xea, 2);
            e.mem.set_u16(data + 0x22 + 4, 3);
            args![queue, 0xabu32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_job_queue_release_one_waiting_thread() {
        Diff::new(entry!(
            0x00d0_4990,
            service_ops::hkjobqueue::hk_job_queue_release_one_waiting_thread(Ptr, i32, Ptr)
        ))
        .goes_by_address(&[0x00d0_43c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            e.map(TLS_TABLE, 0x1000);
            e.set_global(0x0126_835c, MONITOR_INDEX);
            e.set_global(THREAD_INDEX_SLOT, THREAD_INDEX);

            e.put_vtable(
                ALLOCATOR_VTABLE,
                &[0, 0x0900_0001, 0x0900_0002, 0x0900_0003, 0x0900_0004],
            );
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.mem.set_u32(ROUTER_CELL, router);
            e.register(MEMORY_ROUTER, |e, _| e.mem.u32(ROUTER_CELL).into_ret());
            e.register(0x0900_0001, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(0x0900_0002, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            e.register(0x0900_0003, |e, a| {
                let bytes = e.mem.u32(a[1]);
                e.mem.alloc(bytes).into_ret()
            });
            e.register(0x0900_0004, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            e.register(TLS_GET_VALUE, |e, a| {
                e.mem.u32(TLS_TABLE + 4 * a[0]).into_ret()
            });
            for address in [
                TLS_SET_VALUE,
                ENTER_CRITICAL_SECTION,
                LEAVE_CRITICAL_SECTION,
                DELETE_CRITICAL_SECTION,
                SEMAPHORE_RELEASE,
                SEMAPHORE_ACQUIRE,
                SEMAPHORE_DESTRUCT,
                CRITICAL_SECTION_CONSTRUCT,
                RING_CONSTRUCT,
                HW_SETUP_DESTRUCT,
            ] {
                e.register(address, noop);
            }
            e.register(SEMAPHORE_CONSTRUCT, |_, a| a[0].into_ret());
            e.register(MEM_COPY, |e, a| {
                let bytes = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &bytes);
                Ret::default()
            });

            let stream = e.mem.alloc(0x20);
            let records = e.mem.alloc(0x60);
            e.mem.set_u32(stream + 4, records);
            e.mem.set_u32(stream + 0xc, records + 0x60);
            e.mem.set_u32(TLS_TABLE + 4 * MONITOR_INDEX, stream);

            let (queue, data) = new_queue(e);
            semaphore_table(e, queue, 3);
            e.mem.set_u16(data + 0x22 + 2, 2);
            args![queue, 1u32, data].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn sets_the_flag_and_wakes_everyone_when_it_is_zero() {
        Diff::new(entry!(
            0x00d0_49d0,
            service_ops::hkjobqueue::sets_the_flag_and_wakes_everyone_when_it_is_zero(Ptr, u32)
        ))
        .goes_by_address(&[0x00d0_4400, 0x00d0_4420])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            e.map(TLS_TABLE, 0x1000);
            e.set_global(0x0126_835c, MONITOR_INDEX);
            e.set_global(THREAD_INDEX_SLOT, THREAD_INDEX);

            e.put_vtable(
                ALLOCATOR_VTABLE,
                &[0, 0x0900_0001, 0x0900_0002, 0x0900_0003, 0x0900_0004],
            );
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.mem.set_u32(ROUTER_CELL, router);
            e.register(MEMORY_ROUTER, |e, _| e.mem.u32(ROUTER_CELL).into_ret());
            e.register(0x0900_0001, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(0x0900_0002, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            e.register(0x0900_0003, |e, a| {
                let bytes = e.mem.u32(a[1]);
                e.mem.alloc(bytes).into_ret()
            });
            e.register(0x0900_0004, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            e.register(TLS_GET_VALUE, |e, a| {
                e.mem.u32(TLS_TABLE + 4 * a[0]).into_ret()
            });
            for address in [
                TLS_SET_VALUE,
                ENTER_CRITICAL_SECTION,
                LEAVE_CRITICAL_SECTION,
                DELETE_CRITICAL_SECTION,
                SEMAPHORE_RELEASE,
                SEMAPHORE_ACQUIRE,
                SEMAPHORE_DESTRUCT,
                CRITICAL_SECTION_CONSTRUCT,
                RING_CONSTRUCT,
                HW_SETUP_DESTRUCT,
            ] {
                e.register(address, noop);
            }
            e.register(SEMAPHORE_CONSTRUCT, |_, a| a[0].into_ret());
            e.register(MEM_COPY, |e, a| {
                let bytes = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &bytes);
                Ret::default()
            });

            let stream = e.mem.alloc(0x20);
            let records = e.mem.alloc(0x60);
            e.mem.set_u32(stream + 4, records);
            e.mem.set_u32(stream + 0xc, records + 0x60);
            e.mem.set_u32(TLS_TABLE + 4 * MONITOR_INDEX, stream);

            let (queue, data) = new_queue(e);
            semaphore_table(e, queue, 2);
            e.mem.set_u16(data + 0x22, 1);
            args![queue, 1u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn appends_a_rule_and_recomputes_the_queues() {
        Diff::new(entry!(
            0x00d0_4a20,
            service_ops::hkjobqueue::appends_a_rule_and_recomputes_the_queues(Ptr, u32, u8, u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_0940, 0x00d0_4590])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            e.map(TLS_TABLE, 0x1000);
            e.set_global(0x0126_835c, MONITOR_INDEX);
            e.set_global(THREAD_INDEX_SLOT, THREAD_INDEX);

            e.put_vtable(
                ALLOCATOR_VTABLE,
                &[0, 0x0900_0001, 0x0900_0002, 0x0900_0003, 0x0900_0004],
            );
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.mem.set_u32(ROUTER_CELL, router);
            e.register(MEMORY_ROUTER, |e, _| e.mem.u32(ROUTER_CELL).into_ret());
            e.register(0x0900_0001, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(0x0900_0002, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            e.register(0x0900_0003, |e, a| {
                let bytes = e.mem.u32(a[1]);
                e.mem.alloc(bytes).into_ret()
            });
            e.register(0x0900_0004, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            e.register(TLS_GET_VALUE, |e, a| {
                e.mem.u32(TLS_TABLE + 4 * a[0]).into_ret()
            });
            for address in [
                TLS_SET_VALUE,
                ENTER_CRITICAL_SECTION,
                LEAVE_CRITICAL_SECTION,
                DELETE_CRITICAL_SECTION,
                SEMAPHORE_RELEASE,
                SEMAPHORE_ACQUIRE,
                SEMAPHORE_DESTRUCT,
                CRITICAL_SECTION_CONSTRUCT,
                RING_CONSTRUCT,
                HW_SETUP_DESTRUCT,
            ] {
                e.register(address, noop);
            }
            e.register(SEMAPHORE_CONSTRUCT, |_, a| a[0].into_ret());
            e.register(MEM_COPY, |e, a| {
                let bytes = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &bytes);
                Ret::default()
            });

            let stream = e.mem.alloc(0x20);
            let records = e.mem.alloc(0x60);
            e.mem.set_u32(stream + 4, records);
            e.mem.set_u32(stream + 0xc, records + 0x60);
            e.mem.set_u32(TLS_TABLE + 4 * MONITOR_INDEX, stream);

            let (queue, _) = new_queue(e);
            e.mem.set_u32(queue + 0x1a8, EMPTY_CAPACITY);
            e.register(ARRAY_RESERVE_MORE, |e, a| {
                let block = e.mem.alloc(48);
                e.mem.set_u32(a[1], block);
                e.mem.set_u32(a[1] + 8, 4);
                Ret::default()
            });
            args![queue, 0x55u32, 9u8, 3u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn makes_room_in_the_shared_and_rule_rings() {
        Diff::new(entry!(
            0x00d0_4a80,
            service_ops::hkjobqueue::makes_room_in_the_shared_and_rule_rings(Ptr, u32, i32)
        ))
        .goes_by_address(&[0x00d0_4400, 0x00d0_56d0, 0x00d0_4420])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            e.map(TLS_TABLE, 0x1000);
            e.set_global(0x0126_835c, MONITOR_INDEX);
            e.set_global(THREAD_INDEX_SLOT, THREAD_INDEX);

            e.put_vtable(
                ALLOCATOR_VTABLE,
                &[0, 0x0900_0001, 0x0900_0002, 0x0900_0003, 0x0900_0004],
            );
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.mem.set_u32(ROUTER_CELL, router);
            e.register(MEMORY_ROUTER, |e, _| e.mem.u32(ROUTER_CELL).into_ret());
            e.register(0x0900_0001, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(0x0900_0002, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            e.register(0x0900_0003, |e, a| {
                let bytes = e.mem.u32(a[1]);
                e.mem.alloc(bytes).into_ret()
            });
            e.register(0x0900_0004, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            e.register(TLS_GET_VALUE, |e, a| {
                e.mem.u32(TLS_TABLE + 4 * a[0]).into_ret()
            });
            for address in [
                TLS_SET_VALUE,
                ENTER_CRITICAL_SECTION,
                LEAVE_CRITICAL_SECTION,
                DELETE_CRITICAL_SECTION,
                SEMAPHORE_RELEASE,
                SEMAPHORE_ACQUIRE,
                SEMAPHORE_DESTRUCT,
                CRITICAL_SECTION_CONSTRUCT,
                RING_CONSTRUCT,
                HW_SETUP_DESTRUCT,
            ] {
                e.register(address, noop);
            }
            e.register(SEMAPHORE_CONSTRUCT, |_, a| a[0].into_ret());
            e.register(MEM_COPY, |e, a| {
                let bytes = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &bytes);
                Ret::default()
            });

            let stream = e.mem.alloc(0x20);
            let records = e.mem.alloc(0x60);
            e.mem.set_u32(stream + 4, records);
            e.mem.set_u32(stream + 0xc, records + 0x60);
            e.mem.set_u32(TLS_TABLE + 4 * MONITOR_INDEX, stream);

            let (queue, _data) = new_queue(e);
            e.mem.set_u32(queue + 0x30, 2);
            e.mem.set_u32(queue + 0x48, 1);
            e.mem.set_u8(queue + 0x3d, 5);
            args![queue, 1u32, 8u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_job_queue_hk_job_queue() {
        Diff::new(entry!(0x00d0_5490, service_ops::hkjobqueue::hk_job_queue_hk_job_queue(Ptr, Ptr) -> Ptr)).goes_by_address(&[0x00cf_6da0,0x00d0_5450,0x00c8_5750,0x00d0_5b50,0x00d0_56d0,0x00d0_4590]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0126_8000, 0x1000);
        e.map(TLS_TABLE, 0x1000);
        e.set_global(0x0126_835c, MONITOR_INDEX);
        e.set_global(THREAD_INDEX_SLOT, THREAD_INDEX);


        e.put_vtable(
            ALLOCATOR_VTABLE,
            &[0, 0x0900_0001, 0x0900_0002, 0x0900_0003, 0x0900_0004],
        );
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.mem.set_u32(ROUTER_CELL, router);
        e.register(MEMORY_ROUTER, |e, _| e.mem.u32(ROUTER_CELL).into_ret());
        e.register(0x0900_0001, |e, a| e.mem.alloc(a[1]).into_ret());
        e.register(0x0900_0002, |e, a| {
            e.mem.free(a[1]);
            Ret::default()
        });
        e.register(0x0900_0003, |e, a| {
            let bytes = e.mem.u32(a[1]);
            e.mem.alloc(bytes).into_ret()
        });
        e.register(0x0900_0004, |e, a| {
            e.mem.free(a[1]);
            Ret::default()
        });
        e.register(TLS_GET_VALUE, |e, a| {
            e.mem.u32(TLS_TABLE + 4 * a[0]).into_ret()
        });
        for address in [
            TLS_SET_VALUE,
            ENTER_CRITICAL_SECTION,
            LEAVE_CRITICAL_SECTION,
            DELETE_CRITICAL_SECTION,
            SEMAPHORE_RELEASE,
            SEMAPHORE_ACQUIRE,
            SEMAPHORE_DESTRUCT,
            CRITICAL_SECTION_CONSTRUCT,
            RING_CONSTRUCT,
            HW_SETUP_DESTRUCT,
        ] {
            e.register(address, noop);
        }
        e.register(SEMAPHORE_CONSTRUCT, |_, a| a[0].into_ret());
        e.register(MEM_COPY, |e, a| {
            let bytes = e.mem.bytes(a[1], a[2]);
            e.mem.write(a[0], &bytes);
            Ret::default()
        });

        let stream = e.mem.alloc(0x20);
        let records = e.mem.alloc(0x60);
        e.mem.set_u32(stream + 4, records);
        e.mem.set_u32(stream + 0xc, records + 0x60);
        e.mem.set_u32(TLS_TABLE + 4 * MONITOR_INDEX, stream);


        e.register(THREAD_COUNT_QUERY, |e, a| {
            e.mem.set_u32(a[0], 2);
            Ret::default()
        });
        let queue = e.mem.alloc(QUEUE_BYTES);
        let setup = e.mem.alloc(0x20);
        e.mem.set_u32(setup, 1);
        e.mem.set_u32(setup + 8, 2);
        e.mem.set_u32(setup + 0x18, 2);

        e.mem.set_u32(setup + 0x14, EMPTY_CAPACITY);
args![queue, setup].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_destructor_body_frees_the_rings_semaphores_rules_and_section() {
        Diff::new(entry!(0x00d0_55c0, service_ops::hkjobqueue::the_destructor_body_frees_the_rings_semaphores_rules_and_section(Ptr))).goes_by_address(&[0x00d0_56a0,0x00c8_5750,0x00d0_4370,0x00cb_f490]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0126_8000, 0x1000);
        e.map(TLS_TABLE, 0x1000);
        e.set_global(0x0126_835c, MONITOR_INDEX);
        e.set_global(THREAD_INDEX_SLOT, THREAD_INDEX);


        e.put_vtable(
            ALLOCATOR_VTABLE,
            &[0, 0x0900_0001, 0x0900_0002, 0x0900_0003, 0x0900_0004],
        );
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.mem.set_u32(ROUTER_CELL, router);
        e.register(MEMORY_ROUTER, |e, _| e.mem.u32(ROUTER_CELL).into_ret());
        e.register(0x0900_0001, |e, a| e.mem.alloc(a[1]).into_ret());
        e.register(0x0900_0002, |e, a| {
            e.mem.free(a[1]);
            Ret::default()
        });
        e.register(0x0900_0003, |e, a| {
            let bytes = e.mem.u32(a[1]);
            e.mem.alloc(bytes).into_ret()
        });
        e.register(0x0900_0004, |e, a| {
            e.mem.free(a[1]);
            Ret::default()
        });
        e.register(TLS_GET_VALUE, |e, a| {
            e.mem.u32(TLS_TABLE + 4 * a[0]).into_ret()
        });
        for address in [
            TLS_SET_VALUE,
            ENTER_CRITICAL_SECTION,
            LEAVE_CRITICAL_SECTION,
            DELETE_CRITICAL_SECTION,
            SEMAPHORE_RELEASE,
            SEMAPHORE_ACQUIRE,
            SEMAPHORE_DESTRUCT,
            CRITICAL_SECTION_CONSTRUCT,
            RING_CONSTRUCT,
            HW_SETUP_DESTRUCT,
        ] {
            e.register(address, noop);
        }
        e.register(SEMAPHORE_CONSTRUCT, |_, a| a[0].into_ret());
        e.register(MEM_COPY, |e, a| {
            let bytes = e.mem.bytes(a[1], a[2]);
            e.mem.write(a[0], &bytes);
            Ret::default()
        });

        let stream = e.mem.alloc(0x20);
        let records = e.mem.alloc(0x60);
        e.mem.set_u32(stream + 4, records);
        e.mem.set_u32(stream + 0xc, records + 0x60);
        e.mem.set_u32(TLS_TABLE + 4 * MONITOR_INDEX, stream);


        e.register(THREAD_COUNT_QUERY, |e, a| {
            e.mem.set_u32(a[0], 1);
            Ret::default()
        });
        let queue = e.mem.alloc(QUEUE_BYTES);
        let setup = e.mem.alloc(0x20);
        e.mem.set_u32(setup + 0x14, EMPTY_CAPACITY);
        e.mem.set_u32(setup + 0x18, 1);
        e.call(0x00d0_5490, &args![queue, setup]);
        let data = e.mem.u32(queue + 0x18);
        let _buffers: Vec<u32> = (0..16).map(|i| e.mem.u32(ring(data, i))).collect();
        let _semaphore = e.mem.u32(queue + 0x78);
        assert_eq!(e.mem.u32(queue + 0x8c), 2);

args![queue].to_vec()
}).run().assert_same();
    }

    #[test]
    fn appends_and_wraps_the_tail() {
        Diff::new(entry!(
            0x00d0_57a0,
            service_ops::hkjobqueue::appends_and_wraps_the_tail(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00d0_56d0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            e.map(TLS_TABLE, 0x1000);
            e.set_global(0x0126_835c, MONITOR_INDEX);
            e.set_global(THREAD_INDEX_SLOT, THREAD_INDEX);

            e.put_vtable(
                ALLOCATOR_VTABLE,
                &[0, 0x0900_0001, 0x0900_0002, 0x0900_0003, 0x0900_0004],
            );
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.mem.set_u32(ROUTER_CELL, router);
            e.register(MEMORY_ROUTER, |e, _| e.mem.u32(ROUTER_CELL).into_ret());
            e.register(0x0900_0001, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(0x0900_0002, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            e.register(0x0900_0003, |e, a| {
                let bytes = e.mem.u32(a[1]);
                e.mem.alloc(bytes).into_ret()
            });
            e.register(0x0900_0004, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            e.register(TLS_GET_VALUE, |e, a| {
                e.mem.u32(TLS_TABLE + 4 * a[0]).into_ret()
            });
            for address in [
                TLS_SET_VALUE,
                ENTER_CRITICAL_SECTION,
                LEAVE_CRITICAL_SECTION,
                DELETE_CRITICAL_SECTION,
                SEMAPHORE_RELEASE,
                SEMAPHORE_ACQUIRE,
                SEMAPHORE_DESTRUCT,
                CRITICAL_SECTION_CONSTRUCT,
                RING_CONSTRUCT,
                HW_SETUP_DESTRUCT,
            ] {
                e.register(address, noop);
            }
            e.register(SEMAPHORE_CONSTRUCT, |_, a| a[0].into_ret());
            e.register(MEM_COPY, |e, a| {
                let bytes = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &bytes);
                Ret::default()
            });

            let stream = e.mem.alloc(0x20);
            let records = e.mem.alloc(0x60);
            e.mem.set_u32(stream + 4, records);
            e.mem.set_u32(stream + 0xc, records + 0x60);
            e.mem.set_u32(TLS_TABLE + 4 * MONITOR_INDEX, stream);

            let ring = e.mem.alloc(0x14);
            let first = make_job(e, 0, 0, 0x01);
            args![ring, first].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn prepends_and_wraps_the_head() {
        Diff::new(entry!(
            0x00d0_57f0,
            service_ops::hkjobqueue::prepends_and_wraps_the_head(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00d0_56d0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            e.map(TLS_TABLE, 0x1000);
            e.set_global(0x0126_835c, MONITOR_INDEX);
            e.set_global(THREAD_INDEX_SLOT, THREAD_INDEX);

            e.put_vtable(
                ALLOCATOR_VTABLE,
                &[0, 0x0900_0001, 0x0900_0002, 0x0900_0003, 0x0900_0004],
            );
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.mem.set_u32(ROUTER_CELL, router);
            e.register(MEMORY_ROUTER, |e, _| e.mem.u32(ROUTER_CELL).into_ret());
            e.register(0x0900_0001, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(0x0900_0002, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            e.register(0x0900_0003, |e, a| {
                let bytes = e.mem.u32(a[1]);
                e.mem.alloc(bytes).into_ret()
            });
            e.register(0x0900_0004, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            e.register(TLS_GET_VALUE, |e, a| {
                e.mem.u32(TLS_TABLE + 4 * a[0]).into_ret()
            });
            for address in [
                TLS_SET_VALUE,
                ENTER_CRITICAL_SECTION,
                LEAVE_CRITICAL_SECTION,
                DELETE_CRITICAL_SECTION,
                SEMAPHORE_RELEASE,
                SEMAPHORE_ACQUIRE,
                SEMAPHORE_DESTRUCT,
                CRITICAL_SECTION_CONSTRUCT,
                RING_CONSTRUCT,
                HW_SETUP_DESTRUCT,
            ] {
                e.register(address, noop);
            }
            e.register(SEMAPHORE_CONSTRUCT, |_, a| a[0].into_ret());
            e.register(MEM_COPY, |e, a| {
                let bytes = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &bytes);
                Ret::default()
            });

            let stream = e.mem.alloc(0x20);
            let records = e.mem.alloc(0x60);
            e.mem.set_u32(stream + 4, records);
            e.mem.set_u32(stream + 0xc, records + 0x60);
            e.mem.set_u32(TLS_TABLE + 4 * MONITOR_INDEX, stream);

            let ring = e.mem.alloc(0x14);
            let first = make_job(e, 0, 0, 0x01);
            args![ring, first].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpphysicssystem {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    const BODIES: u32 = 0x08;
    const CONSTRAINTS: u32 = 0x14;
    const CONSTRAINT_TRANSFORM: u32 = 0x00cf_30f0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const PHANTOMS: u32 = 0x2c;
    const RIGID_BODY_SET_TRANSFORM: u32 = 0x00ca_8890;
    const TRANSFORM_MUL_EQ: u32 = 0x00cb_23e0;

    const ALLOCATE: u32 = 0x0900_0104;
    const ALLOCATE_GRANT: u32 = 0x0900_010c;
    const FREE: u32 = 0x0900_0110;
    fn fill_array(e: &mut Engine, array: u32, items: &[u32], capacity: u32) {
        let data = e.mem.alloc(4 * (items.len() as u32 + 4));
        for (index, item) in items.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *item);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, items.len() as u32);
        e.mem.set_u32(array + 8, capacity);
    }
    fn phantom(e: &mut Engine, kind: u32, base: f32) -> u32 {
        let object = object_with(e, &[(0x14, 0x0900_0200)]);
        e.register_double(0x0900_0200, move |_, _| Ret {
            eax: kind,
            ..Ret::default()
        });
        for word in 0..16 {
            e.mem.set_f32(object + 0xb0 + 4 * word, base + word as f32);
        }
        object
    }

    fn object_with(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for (slot, function) in slots {
            e.mem.set_u32(vtable + slot, *function);
        }
        let object = e.mem.alloc(0x100);
        e.mem.set_u32(object, vtable);
        object
    }
    const ACTIONS: u32 = 0x20;
    const DONT_DEALLOCATE: u32 = 0x8000_0000;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;
    #[test]
    fn physics_system_transform() {
        Diff::new(entry!(
            0x00d0_5f60,
            service_ops::hkpphysicssystem::physics_system_transform(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00cb_23e0, 0x00d0_5df0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, ALLOCATE);
            e.mem.set_u32(vtable + 0xc, ALLOCATE_GRANT);
            e.mem.set_u32(vtable + 0x10, FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register(ALLOCATE, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            e.register(ALLOCATE_GRANT, |e, a| {
                let bytes = e.mem.u32(a[1]) + 8;
                e.mem.set_u32(a[1], bytes);
                Ret {
                    eax: e.mem.alloc(bytes),
                    ..Ret::default()
                }
            });
            e.register(FREE, |_, _| Ret::default());
            e.map(0x0200_0000, 0x1000);

            let system = e.mem.alloc(0x44);
            let bodies = [e.mem.alloc(0x100), e.mem.alloc(0x100)];
            fill_array(e, system + BODIES, &bodies, 2);
            let constraint = e.mem.alloc(0x20);
            fill_array(e, system + CONSTRAINTS, &[constraint], 1);
            let object = phantom(e, 5, 0.0);
            fill_array(e, system + PHANTOMS, &[object], 1);
            let transform = e.mem.alloc(0x40);
            e.register(TRANSFORM_MUL_EQ, |_, _| Ret::default());
            e.register(RIGID_BODY_SET_TRANSFORM, |_, _| Ret::default());
            e.register(CONSTRAINT_TRANSFORM, |_, _| Ret::default());
            args![system, transform].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn physics_system_destruct() {
        Diff::new(entry!(
            0x00d0_6640,
            service_ops::hkpphysicssystem::physics_system_destruct(Ptr)
        ))
        .goes_by_address(&[0x00d0_6090, 0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, ALLOCATE);
            e.mem.set_u32(vtable + 0xc, ALLOCATE_GRANT);
            e.mem.set_u32(vtable + 0x10, FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register(ALLOCATE, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            e.register(ALLOCATE_GRANT, |e, a| {
                let bytes = e.mem.u32(a[1]) + 8;
                e.mem.set_u32(a[1], bytes);
                Ret {
                    eax: e.mem.alloc(bytes),
                    ..Ret::default()
                }
            });
            e.register(FREE, |_, _| Ret::default());
            e.map(0x0200_0000, 0x1000);

            let system = e.mem.alloc(0x44);
            fill_array(e, system + BODIES, &[0x11], 4);
            fill_array(e, system + PHANTOMS, &[], DONT_DEALLOCATE | 4);
            fill_array(e, system + ACTIONS, &[0x41], 4);
            fill_array(e, system + CONSTRAINTS, &[0x31], 2);
            let _owned = [
                e.mem.u32(system + ACTIONS),
                e.mem.u32(system + CONSTRAINTS),
                e.mem.u32(system + BODIES),
            ];
            e.register(REMOVE_REFERENCE, |_, _| Ret::default());
            e.register(STRING_PTR_DESTRUCT, |_, _| Ret::default());
            args![system].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkstatisticscollector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn collector(e: &mut Engine) -> (u32, Chunks, Chunks) {
        let chunks: Chunks = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&chunks);
        e.register_double(0x0d00_0014, move |_, a| {
            log.borrow_mut().push(a[1..].to_vec());
            Ret::default()
        });
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x14, 0x0d00_0014);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this, vtable);
        let sizes: Chunks = Rc::new(RefCell::new(Vec::new()));
        let asked = Rc::clone(&sizes);
        e.register_double(0x0d01_002c, move |_, a| {
            asked.borrow_mut().push(a[1..].to_vec());
            answer(a[2] + 0x10)
        });
        let allocator_vtable = e.mem.alloc(0x40);
        e.mem.set_u32(allocator_vtable + 0x2c, 0x0d01_002c);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, allocator_vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| answer(router));
        (this, chunks, sizes)
    }
    type Chunks = Rc<RefCell<Vec<Vec<u32>>>>;
    fn answer(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    const STRING_LEN: u32 = 0x00cb_10d0;
    #[test]
    fn hk_statistics_collector_add_normal_chunk() {
        Diff::new(entry!(
            0x00d0_6fb0,
            service_ops::hkstatisticscollector::hk_statistics_collector_add_normal_chunk(
                Ptr, u32, u32, i32, u32
            )
        ))
        .goes_by_address(&[0x00d0_6f80])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (this, _chunks, _sizes) = collector(e);
            args![this, 0xaau32, 0x1000u32, 0x30i32, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_statistics_collector_add_string_ptr() {
        Diff::new(entry!(
            0x00d0_7030,
            service_ops::hkstatisticscollector::hk_statistics_collector_add_string_ptr(
                Ptr, u32, u32
            )
        ))
        .goes_by_address(&[0x00cb_10d0, 0x00d0_6f80])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (this, _chunks, _) = collector(e);
            e.register(STRING_LEN, |e, a| answer(e.mem.cstr(a[0]).len() as u32));
            let text = e.mem.alloc(16);
            e.mem.set_cstr(text, b"hello");
            let string = e.mem.alloc(4);

            e.mem.set_u32(string, text | 1);
            args![this, 0xbbu32, string].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpphantom {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{service_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const LISTENER_SLOT: u32 = 0x0900_0010;
    fn calls_to(log: &CallLog, address: u32) -> Vec<Vec<u32>> {
        log.borrow()
            .iter()
            .filter(|(at, _)| *at == address)
            .map(|(_, words)| words.clone())
            .collect()
    }
    fn listener_object(e: &mut Engine) -> u32 {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, LISTENER_SLOT);
        e.mem.set_u32(vtable + 8, LISTENER_SLOT + 0x100);
        let listener = e.mem.alloc(8);
        e.mem.set_u32(listener, vtable);
        listener
    }
    fn make_list(e: &mut Engine, phantom: u32, offset: u32, entries: &[u32]) -> u32 {
        let data = e.mem.alloc(4 * entries.len().max(1) as u32 + 8);
        for (index, entry) in entries.iter().enumerate() {
            e.mem.set_u32(data + 4 + 4 * index as u32, *entry);
        }

        e.mem.set_u32(phantom + offset, data + 4);
        e.mem.set_i32(phantom + offset + 4, entries.len() as i32);
        e.mem.set_u32(phantom + offset + 8, entries.len() as u32);
        data
    }
    fn new_log() -> CallLog {
        Rc::new(RefCell::new(Vec::new()))
    }
    fn read_list(e: &Engine, phantom: u32, offset: u32) -> Vec<u32> {
        let data = e.mem.u32(phantom + offset);
        (0..e.mem.u32(phantom + offset + 4))
            .map(|index| e.mem.u32(data + 4 * index))
            .collect()
    }
    fn record(e: &mut Engine, log: &CallLog, address: u32, result: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: result,
                ..Ret::default()
            }
        });
    }
    type CallLog = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn listener_with_slot(e: &mut Engine, offset: u32, handler: u32) -> u32 {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + offset, handler);
        let listener = e.mem.alloc(8);
        e.mem.set_u32(listener, vtable);
        listener
    }
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const WORLD_OBJECT_DESTRUCT: u32 = 0x00c9_d3b0;
    fn heap_router(e: &mut Engine, log: &CallLog) -> u32 {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x10, ALLOCATOR_FREE_SLOT);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        record(e, log, ALLOCATOR_FREE_SLOT, 0);
        allocator
    }
    const ALLOCATOR_FREE_SLOT: u32 = 0x0900_0011;
    #[test]
    fn hkp_phantom_fire_phantom_removed() {
        Diff::new(entry!(
            0x00d0_7b50,
            service_ops::hkpphantom::hkp_phantom_fire_phantom_removed(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            record(e, &log, LISTENER_SLOT, 0);
            record(e, &log, LISTENER_SLOT + 0x100, 0);
            let first = listener_object(e);
            let second = listener_object(e);
            let phantom = e.mem.alloc(0xa4);
            make_list(e, phantom, 0x98, &[first, 0, second]);
            e.call(0x00d0_7b90, &args![phantom]);
            assert_eq!(
                log.borrow()
                    .iter()
                    .map(|(_, w)| w.clone())
                    .collect::<Vec<_>>(),
                vec![vec![second, phantom], vec![first, phantom]]
            );
            assert_eq!(calls_to(&log, LISTENER_SLOT + 0x100).len(), 0);
            assert_eq!(read_list(e, phantom, 0x98), vec![first, second]);
            log.borrow_mut().clear();
            args![phantom].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_phantom_fire_phantom_added() {
        Diff::new(entry!(
            0x00d0_7b90,
            service_ops::hkpphantom::hkp_phantom_fire_phantom_added(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            record(e, &log, LISTENER_SLOT, 0);
            record(e, &log, LISTENER_SLOT + 0x100, 0);
            let first = listener_object(e);
            let second = listener_object(e);
            let phantom = e.mem.alloc(0xa4);
            make_list(e, phantom, 0x98, &[first, 0, second]);
            args![phantom].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_phantom_fire_phantom_shape_set() {
        Diff::new(entry!(
            0x00d0_7bd0,
            service_ops::hkpphantom::hkp_phantom_fire_phantom_shape_set(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let listener = listener_with_slot(e, 0xc, LISTENER_SLOT + 0x200);
            record(e, &log, LISTENER_SLOT + 0x200, 0);
            let phantom = e.mem.alloc(0xa4);
            make_list(e, phantom, 0x98, &[0, listener, 0]);
            args![phantom].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_phantom_update_broad_phase() {
        Diff::new(entry!(
            0x00d0_7ec0,
            service_ops::hkpphantom::hkp_phantom_update_broad_phase(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let phantom = e.mem.alloc(0xa4);
            let aabb = e.mem.alloc(0x20);
            args![phantom, aabb].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_phantom_destruct() {
        Diff::new(entry!(
            0x00d0_8130,
            service_ops::hkpphantom::hkp_phantom_destruct(Ptr)
        ))
        .goes_by_address(&[0x00d0_7910, 0x00c8_5750, 0x00c9_d3b0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let _allocator = heap_router(e, &log);
            record(e, &log, LISTENER_SLOT + 0x100, 0);
            record(e, &log, WORLD_OBJECT_DESTRUCT, 0);
            let listener = listener_with_slot(e, 0x10, LISTENER_SLOT + 0x100);
            let phantom = e.mem.alloc(0xa4);
            let _overlap_block = make_list(e, phantom, 0x8c, &[3]);
            let _phantom_block = make_list(e, phantom, 0x98, &[listener, 0]);
            args![phantom].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpworldobject {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{service_ops, HAVOK};

    #[test]
    fn hkp_world_object_set_tree_data() {
        Diff::new(entry!(
            0x00d0_8400,
            service_ops::hkpworldobject::hkp_world_object_set_tree_data(Ptr, u16)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let object = e.mem.alloc(0x100);
            let collidable = object + 0x10;

            e.mem.set_u8(collidable + 0x10, 0xf0);
            args![collidable, 0xffff_1234u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpaabbtreeworldmanager {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    const AABB_TREE_CONSTRUCT: u32 = 0x00d9_c180;
    const MAP_RESERVE: u32 = 0x00cb_1fe0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const SEMAPHORE_CONSTRUCT: u32 = 0x00d0_4350;
    const WORLD_ADD_LISTENERS: [u32; 4] = [0x00c9_3820, 0x00c9_3860, 0x00c9_38a0, 0x00c9_3920];
    const SIGNALLING_NAN: u32 = 0x7fa0_0000;
    fn construction_setup(e: &mut Engine) -> (u32, u32) {
        nothing(e, MAP_RESERVE);
        returning_this(e, SEMAPHORE_CONSTRUCT);
        returning_this(e, AABB_TREE_CONSTRUCT);
        for add in WORLD_ADD_LISTENERS {
            nothing(e, add);
        }
        let world = e.mem.alloc(0x100);
        let data = e.mem.alloc(0x80);
        e.mem.set_u32(world + 0x78, data);
        (world, data)
    }
    fn install_router(e: &mut Engine) -> Router {
        install_router_with(e, 0x16, 0)
    }
    fn manager(e: &mut Engine) -> u32 {
        e.mem.alloc(0x80)
    }
    #[allow(dead_code)] // The fixture records callback arguments and allocated objects for both runs.
    struct Router {
        router: u32,
        allocator: u32,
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
    fn nothing(e: &mut Engine, addr: u32) {
        e.register_double(addr, |_, _| Ret::default());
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
    const BUILD_TREE: u32 = 0x00d9_db30;
    const KD_INFO_CONSTRUCT: u32 = 0x00d9_76d0;
    const KD_TREE_CONSTRUCT: u32 = 0x00d9_7970;
    const KD_TREE_RESET: u32 = 0x00d9_78d0;
    const PROJECT_PRIMITIVES: u32 = 0x00d9_dab0;
    const SOURCE_CONSTRUCT: u32 = 0x00d9_df50;
    const SOURCE_COUNT: u32 = 0x00d9_e000;
    fn build_setup(e: &mut Engine, size: u32) -> (u32, u32, u32) {
        let world = empty_world(e);
        let mgr = manager(e);
        e.mem.set_u32(mgr + 0x30, 0x7000);
        e.mem.set_u32(mgr + 0x28, world);
        let array = e.mem.alloc(0x10);
        e.mem.set_u32(array + 4, size);
        (mgr, world, array)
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
    fn empty_world(e: &mut Engine) -> u32 {
        let world = e.mem.alloc(0x120);
        let fixed = island(e, &[]);
        e.mem.set_u32(world + 0x20, fixed);
        give_world_object(e, world);
        world
    }
    fn returning(e: &mut Engine, addr: u32, value: u32) {
        e.register_double(addr, move |_, _| Ret {
            eax: value,
            ..Ret::default()
        });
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
    fn island(e: &mut Engine, entities: &[u32]) -> u32 {
        let island = e.mem.alloc(0x60);
        let list = put_words(e, entities);
        e.mem.set_u32(island + 0x48, list);
        e.mem.set_u32(island + 0x4c, entities.len() as u32);
        island
    }
    const WORLD_OBJECT_FILL: u32 = 0x0900_0011;
    fn put_words(e: &mut Engine, words: &[u32]) -> u32 {
        let at = e.mem.alloc(4 * words.len() as u32 + 4);
        for (i, word) in words.iter().enumerate() {
            e.mem.set_u32(at + 4 * i as u32, *word);
        }
        at
    }
    #[test]
    fn hkp_aabb_tree_world_manager_construct() {
        Diff::new(entry!(0x00d0_8cf0, service_ops::hkpaabbtreeworldmanager::hkp_aabb_tree_world_manager_construct(Ptr, u32, u32, f32) -> Ptr)).goes_by_address(&[0x00c8_5750,0x00d0_4350,0x00d0_8560]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        let _router = install_router(e);
        let (world, _data) = construction_setup(e);
        let mgr = manager(e);
        e.mem.set_u8(mgr + 0x5c, 9);
        e.mem.set_u8(mgr + 0x68, 9);
        e.mem.set_u32(mgr + 0x48, 9);
args![mgr, world, 0u32, f32::from_bits(SIGNALLING_NAN)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn builds_only_for_a_non_empty_active_list() {
        Diff::new(entry!(
            0x00d0_99a0,
            service_ops::hkpaabbtreeworldmanager::builds_only_for_a_non_empty_active_list(
                Ptr, u32, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            install_router(e);
            install_build_doubles(e);
            let (mgr, _world, array) = build_setup(e, 1);
            args![mgr, array, 0u32, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_91_world_helper_is_counted_or_made {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BLOCK_PART_CALL: u32 = 0x00d9_e250;
    const BUILD_PART: u32 = 0x00d9_e860;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const WORLD_CALL_FIRST: u32 = 0x00c9_3a60;
    const WORLD_CALL_SECOND: u32 = 0x00c9_37e0;
    const ALLOCATE_DOUBLE: u32 = 0x0900_0601;
    const FREE_ARRAY_DOUBLE: u32 = 0x0900_0621;
    const FREE_BLOCK_DOUBLE: u32 = 0x0900_0611;
    type Log = Rc<RefCell<Vec<(&'static str, Vec<u32>)>>>;
    #[test]
    fn world_helper_is_counted_or_made() {
        Diff::new(entry!(0x00d0_b040, service_ops::support_91_world_helper_is_counted_or_made::world_helper_is_counted_or_made(Ptr))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let block = e.mem.alloc(0x60);
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_DOUBLE);
        e.mem.set_u32(vtable + 8, FREE_BLOCK_DOUBLE);
        e.mem.set_u32(vtable + 0x10, FREE_ARRAY_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        for (address, name) in [
            (ALLOCATE_DOUBLE, "allocate"),
            (FREE_BLOCK_DOUBLE, "free block"),
            (FREE_ARRAY_DOUBLE, "free array"),
            (WORLD_CALL_FIRST, "world first"),
            (WORLD_CALL_SECOND, "world second"),
            (BLOCK_PART_CALL, "block part"),
            (BUILD_PART, "build part"),
        ] {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((name, a.to_vec()));
                Ret {
                    eax: if name == "allocate" { block } else { 0 },
                    ..Ret::default()
                }
            });
        }
        let ( _log, _block, _allocator) = (log, block, allocator);
        let world = e.mem.alloc(0x200);
        let existing = e.mem.alloc(0x20);
        e.mem.set_u32(existing + 0x10, 4);
        e.mem.set_u32(world + 0x1c0, existing);
args![world].to_vec()
}).run().assert_same();
    }

    #[test]
    fn helper_constructor_and_destructors() {
        Diff::new(entry!(0x00d0_b1e0, service_ops::support_91_world_helper_is_counted_or_made::helper_constructor_and_destructors(Ptr, u8) -> Ptr)).goes_by_address(&[0x00d0_b0d0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let block = e.mem.alloc(0x60);
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_DOUBLE);
        e.mem.set_u32(vtable + 8, FREE_BLOCK_DOUBLE);
        e.mem.set_u32(vtable + 0x10, FREE_ARRAY_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        for (address, name) in [
            (ALLOCATE_DOUBLE, "allocate"),
            (FREE_BLOCK_DOUBLE, "free block"),
            (FREE_ARRAY_DOUBLE, "free array"),
            (WORLD_CALL_FIRST, "world first"),
            (WORLD_CALL_SECOND, "world second"),
            (BLOCK_PART_CALL, "block part"),
            (BUILD_PART, "build part"),
        ] {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((name, a.to_vec()));
                Ret {
                    eax: if name == "allocate" { block } else { 0 },
                    ..Ret::default()
                }
            });
        }
        let ( log, _, _) = (log, block, allocator);
        let this = e.mem.alloc(0x60);
        assert_eq!(e.call(0x00d0_b180, &args![this]).u32(), this);
        assert_eq!(e.mem.u16(this + 6), 1);
        assert_eq!(e.mem.u32(this), 0x010c_d33c);
        assert_eq!(e.mem.u32(this + 8), 0x010c_d31c);
        assert_eq!(e.mem.u32(this + 0xc), 0x010c_d30c);
        assert_eq!(e.mem.u32(this + 0x10), 1);
        assert_eq!(*log.borrow(), vec![("build part", vec![this + 0x14])]);

        log.borrow_mut().clear();
        for (array, data, capacity) in [
            (0x2cu32, 0x5000u32, 2u32),
            (0x20, 0x6000, 0x8000_0003),
            (0x14, 0x7000, 4),
        ] {
            e.mem.set_u32(this + array, data);
            e.mem.set_u32(this + array + 4, 1);
            e.mem.set_u32(this + array + 8, capacity);
        }
        e.call(0x00d0_b0d0, &args![this]);
        let frees: Vec<(&str, Vec<u32>)> = log
            .borrow()
            .iter()
            .map(|(name, words)| (*name, words[1..].to_vec()))
            .collect();
        assert_eq!(
            frees,
            vec![
                ("free array", vec![0x5000, 24]),
                ("free array", vec![0x7000, 48])
            ]
        );
        for array in [0x2cu32, 0x20, 0x14] {
            assert_eq!(e.mem.u32(this + array), 0);
            assert_eq!(e.mem.u32(this + array + 4), 0);
            assert_eq!(e.mem.u32(this + array + 8), 0x8000_0000);
        }
        assert_eq!(e.mem.u32(this + 8), 0x010c_cf7c);
        assert_eq!(e.mem.u32(this), 0x0102_e388);

        log.borrow_mut().clear();
        e.mem.set_u16(this + 4, 0x60);
args![this, 2u32].to_vec()
}).run().assert_same();
    }
}

mod hkpcontinuoussimulation {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use engine_typed::havok::service_ops::layouts::HkpContinuousSimulation;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_GROW: u32 = 0x00c9_0940;
    const ENTITY_CENTER_OF_MASS_1: u32 = 0x140;
    const ENTITY_DELTA_ANGLE: u32 = 0x180;
    const ENTITY_INV_DELTA_TIME: u32 = 0x14c;
    const ENTITY_MOTION_TYPE: u32 = 0xe8;
    const ENTITY_SIMULATION_ISLAND: u32 = 0xcc;
    const ENTITY_SOLVER_DATA: u32 = 0xa4;
    const ENTITY_STORAGE_INDEX: u32 = 0xa8;
    const ENTITY_UID: u32 = 0xd4;
    const GET_TOI_VIOLATING_VELOCITIES: u32 = 0x00d9_f6f0;
    const INSTANCE_INTERNAL: u32 = 0x30;
    const INSTANCE_PRIORITY: u32 = 0x1c;
    const INTERNAL_ENTITY_A: u32 = 4;
    const INTERNAL_ENTITY_B: u32 = 8;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    fn read_vec4(e: &Engine, address: u32) -> [f32; 4] {
        [
            e.mem.f32(address),
            e.mem.f32(address + 4),
            e.mem.f32(address + 8),
            e.mem.f32(address + 12),
        ]
    }
    fn write_vec4(e: &mut Engine, address: u32, value: [f32; 4]) {
        for (i, lane) in value.iter().enumerate() {
            e.mem.set_f32(address + 4 * i as u32, *lane);
        }
    }
    const ALLOCATE_FN: u32 = 0x0400_2104;
    const ALLOCATOR: u32 = ROUTER_BLOCK + 0x40;
    const ALLOCATOR_VTABLE: u32 = 0x0400_2000;
    type Accumulator = ([f32; 4], [f32; 4]);
    const CAN_ALLOCATE_FN: u32 = 0x0400_2124;
    const DELETE_FN: u32 = 0x0400_2108;
    const FREE_FN: u32 = 0x0400_2110;
    const ROUTER_BLOCK: u32 = 0x0400_1000;
    const STACK_BASE: u32 = 0x0500_0000;
    const STREAM: u32 = 0x0400_3000;
    const STREAM_RECORDS: u32 = 0x0400_3100;
    fn body(e: &mut Engine, motion_type: u8, uid: u32, storage_index: u16, island: u32) -> u32 {
        let body = e.mem.alloc(0x220);
        e.mem.set_u8(body + ENTITY_MOTION_TYPE, motion_type);
        e.mem.set_u32(body + ENTITY_UID, uid);
        e.mem.set_u16(body + ENTITY_STORAGE_INDEX, storage_index);
        e.mem.set_u32(body + ENTITY_SIMULATION_ISLAND, island);
        body
    }
    fn instance(e: &mut Engine, first: u32, second: u32, priority: u8) -> u32 {
        let instance = e.mem.alloc(0x40);
        let internal = e.mem.alloc(0x40);
        e.mem.set_u32(instance + INSTANCE_INTERNAL, internal);
        e.mem.set_u32(internal, instance);
        e.mem.set_u32(internal + INTERNAL_ENTITY_A, first);
        e.mem.set_u32(internal + INTERNAL_ENTITY_B, second);
        e.mem.set_u8(instance + INSTANCE_PRIORITY, priority);
        instance
    }
    fn record_array(e: &mut Engine, instances: &[u32], capacity: u32) -> u32 {
        let array = e.mem.alloc(16);
        let data = e.mem.alloc(12 * capacity.max(1));
        for (i, instance) in instances.iter().enumerate() {
            e.mem.set_u32(data + 12 * i as u32, *instance);
            e.mem.set_u32(data + 12 * i as u32 + 4, 0x100 + i as u32);
            e.mem.set_u32(data + 12 * i as u32 + 8, 0x200 + i as u32);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, instances.len() as u32);
        e.mem.set_u32(array + 8, capacity);
        array
    }
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    fn word_array(e: &mut Engine, items: &[u32], capacity: u32) -> u32 {
        let array = e.mem.alloc(16);
        let data = e.mem.alloc(4 * capacity.max(1));
        for (i, item) in items.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *item);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, items.len() as u32);
        e.mem.set_u32(array + 8, capacity);
        array
    }
    const INSTANCE_DATA: u32 = 0xc;
    fn virtual_object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x100);
        for (offset, target) in slots {
            e.mem.set_u32(vtable + offset, *target);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }
    const COLLIDABLE_OWNER_OFFSET: u32 = 0x10;
    const ENTITY_COLLIDABLE: u32 = 0x10;
    const ENTRY_COLLIDABLE_A: u32 = 0x10;
    const ENTRY_COLLIDABLE_B: u32 = 0x14;
    const ENTRY_CONTACT_MANAGER: u32 = 8;
    const ENTRY_QUALITY_INDEX: u32 = 0xc;
    const ISLAND_BYTES_USED: u32 = 0x58;
    const ISLAND_SECTORS: u32 = 0x5c;
    const ISLAND_SECTOR_COUNT: u32 = 0x60;
    const OUTPUT_TOI_TIME: u32 = 0x3030;
    const PROCESS_AGENT: u32 = 0x00cf_edd0;
    const TOI_EVENT_SIZE: u32 = 0x70;
    const TOI_TIME_NOT_SET: u32 = 0x0104_da48;
    const TOI_TIME_SENTINEL: u32 = 0x0104_e138;
    const WORLD_COLLISION_DISPATCHER: u32 = 0x80;
    const WORLD_COLLISION_INPUT: u32 = 0x78;
    const WORLD_SIMULATION: u32 = 8;
    fn events(e: &mut Engine, this: Ptr<HkpContinuousSimulation>, count: i32) -> u32 {
        let data = e.mem.alloc(TOI_EVENT_SIZE * count.max(1) as u32);
        e.set(this, HkpContinuousSimulation::event_data, data);
        e.set(this, HkpContinuousSimulation::event_count, count);
        e.set(
            this,
            HkpContinuousSimulation::event_capacity,
            0x8000_0000 | count as u32,
        );
        data
    }
    fn simulation(e: &mut Engine, world: u32) -> Ptr<HkpContinuousSimulation> {
        let this: Ptr<HkpContinuousSimulation> = e.new_object();
        e.set(this, HkpContinuousSimulation::world, Ptr::new(world));
        e.mem.set_u32(world + WORLD_SIMULATION, this.addr());
        this
    }
    fn world(e: &mut Engine) -> u32 {
        let world = e.mem.alloc(0x400);
        let input = e.mem.alloc(0x100);
        e.mem.set_u32(world + WORLD_COLLISION_INPUT, input);
        let dispatcher = e.mem.alloc(0x2000);
        e.mem
            .set_u32(world + WORLD_COLLISION_DISPATCHER, dispatcher);
        e.mem.set_u32(input, dispatcher);
        world
    }
    #[test]
    fn hk_ls_toi_check_validity_of_constraints() {
        Diff::new(entry!(
            0x00d0_cb00,
            service_ops::hkpcontinuoussimulation::hk_ls_toi_check_validity_of_constraints(
                u32, u32, u32, u32, i32, u32, u32, u32
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00d9_f6f0, 0x00d0_bd30])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.map(ROUTER_BLOCK, 0x1000);
            e.map(STREAM, 0x1000);
            e.map(STACK_BASE, 0x4_0000);
            e.mem.set_u32(ROUTER_BLOCK, STACK_BASE);
            e.mem.set_u32(ROUTER_BLOCK + 0x10, ALLOCATOR);
            e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
            e.put_vtable(
                ALLOCATOR_VTABLE,
                &[
                    0,
                    ALLOCATE_FN,
                    DELETE_FN,
                    0,
                    FREE_FN,
                    0,
                    0,
                    0,
                    0,
                    CAN_ALLOCATE_FN,
                ],
            );
            e.register_double(MEMORY_ROUTER, |_, _| ret(ROUTER_BLOCK));
            e.register_double(ALLOCATE_FN, |e, a| ret(e.mem.alloc(a[1])));
            e.register_double(DELETE_FN, |_, _| Ret::default());
            e.register_double(FREE_FN, |_, _| Ret::default());
            e.register_double(CAN_ALLOCATE_FN, |_, _| ret(1));
            e.mem.set_u32(STREAM + 4, STREAM_RECORDS);
            e.mem.set_u32(STREAM + 0xc, STREAM_RECORDS + 0x400);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, |_, a| {
                assert_eq!(a, [5]);
                ret(STREAM)
            });

            let accumulators = e.mem.alloc(0x400);
            let dispatcher = e.mem.alloc(0x2000);
            e.mem.set_f32(dispatcher + (3 << 6) + 0x1c54, 1.0);
            let conversion = e.mem.alloc(4);
            e.mem.set_u32(conversion, dispatcher);
            let scale_block = e.mem.alloc(0x10);
            e.mem.set_f32(scale_block + 8, 1.0);
            let context = e.mem.alloc(0x40);
            e.mem.set_u32(context, scale_block);
            e.mem.set_u32(context + 4, 0x77);
            e.mem.set_u32(context + 0xc, accumulators);
            let bodies: Vec<u32> = (0..4).map(|i| body(e, 1, i + 1, i as u16, 0)).collect();
            let (x, y, z, w) = (bodies[0], bodies[1], bodies[2], bodies[3]);

            e.mem.set_u32(x + ENTITY_SOLVER_DATA, 0x80);
            write_vec4(e, x + ENTITY_CENTER_OF_MASS_1, [2.0, 4.0, 6.0, 0.0]);
            e.mem.set_f32(x + ENTITY_INV_DELTA_TIME, 0.5);
            write_vec4(e, x + ENTITY_DELTA_ANGLE, [1.0, 1.0, 1.0, 0.0]);
            let accumulator = accumulators + 0x80;
            write_vec4(e, accumulator + 0x10, [9.0; 4]);
            write_vec4(e, accumulator + 0x20, [8.0; 4]);
            let table = e.mem.alloc(8);
            e.mem.write(table, &[0x10, 0, 4, 0]);
            let flags = e.mem.alloc(4);
            e.mem.set_u32(flags, table);
            let instances = [
                instance(e, x, y, 3),
                instance(e, x, y, 0),
                instance(e, z, x, 3),
                instance(e, x, y, 3),
                instance(e, x, w, 3),
            ];
            let records = record_array(e, &instances, 5);
            for i in 0..5 {
                e.mem.set_f32(e.mem.u32(records) + 12 * i + 8, 1.0);
            }
            let entities = word_array(e, &[x], 1);
            let out = word_array(e, &[], 1);
            let counter = e.mem.alloc(4);
            let during: Rc<RefCell<Vec<Accumulator>>> = Rc::default();
            let during_in = during.clone();
            e.register_double(GET_TOI_VIOLATING_VELOCITIES, move |e, a| {
                during_in.borrow_mut().push((
                    read_vec4(e, accumulator + 0x10),
                    read_vec4(e, accumulator + 0x20),
                ));
                assert_eq!((a[0], a[2], a[3]), (0x77, accumulators, 0x100));
                if a[1] == 0x100 {
                    e.mem.set_f32(a[4], 0.5);
                    e.mem.set_f32(a[4] + 4, 5.0);
                    ret(2)
                } else {
                    e.mem.set_f32(a[4], 0.1);
                    ret(1)
                }
            });

            e.register_double(ARRAY_GROW, |e, a| {
                let (array, element) = (a[1], a[2]);
                let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
                let data = e.mem.alloc(element * capacity * 2);
                let old = e.mem.bytes(e.mem.u32(array), element * capacity);
                e.mem.write(data, &old);
                e.mem.set_u32(array, data);
                e.mem.set_u32(array + 8, capacity * 2);
                Ret::default()
            });
            args![context, conversion, records, counter, 1i32, flags, entities, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_ls_toi_check_final_validity_of_critical_constraints() {
        Diff::new(entry!(0x00d0_ceb0, service_ops::hkpcontinuoussimulation::hk_ls_toi_check_final_validity_of_critical_constraints(u32, u32, u32, u32, u32) -> u32)).goes_by_address(&[0x00d9_f6f0,0x00d0_bd30]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        e.map(ROUTER_BLOCK, 0x1000);
        e.map(STREAM, 0x1000);
        e.map(STACK_BASE, 0x4_0000);
        e.mem.set_u32(ROUTER_BLOCK, STACK_BASE);
        e.mem.set_u32(ROUTER_BLOCK + 0x10, ALLOCATOR);
        e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
        e.put_vtable(
            ALLOCATOR_VTABLE,
            &[
                0,
                ALLOCATE_FN,
                DELETE_FN,
                0,
                FREE_FN,
                0,
                0,
                0,
                0,
                CAN_ALLOCATE_FN,
            ],
        );
        e.register_double(MEMORY_ROUTER, |_, _| ret(ROUTER_BLOCK));
        e.register_double(ALLOCATE_FN, |e, a| ret(e.mem.alloc(a[1])));
        e.register_double(DELETE_FN, |_, _| Ret::default());
        e.register_double(FREE_FN, |_, _| Ret::default());
        e.register_double(CAN_ALLOCATE_FN, |_, _| ret(1));
        e.mem.set_u32(STREAM + 4, STREAM_RECORDS);
        e.mem.set_u32(STREAM + 0xc, STREAM_RECORDS + 0x400);
        e.set_global(PROFILE_SLOT, 5u32);
        e.register_double(TLS_GET_VALUE, |_, a| {
            assert_eq!(a, [5]);
            ret(STREAM)
        });

        let dispatcher = e.mem.alloc(0x2000);
        e.mem.set_f32(dispatcher + (5 << 6) + 0x1c54, 1.0);
        let conversion = e.mem.alloc(4);
        e.mem.set_u32(conversion, dispatcher);
        let scale_block = e.mem.alloc(0x10);
        e.mem.set_f32(scale_block + 8, 1.0);
        let context = e.mem.alloc(0x40);
        e.mem.set_u32(context, scale_block);
        e.mem.set_u32(context + 4, 0x77);
        e.mem.set_u32(context + 0xc, 0x88);
        let a = body(e, 1, 1, 0, 0);
        let b = body(e, 1, 2, 1, 0);
        let violating = instance(e, a, b, 5);
        let other = instance(e, a, b, 2);

        let block = e.mem.alloc(0x80);
        e.mem.set_u16(block + 6, 2);
        e.mem.set_u8(block + 0xa, 3);
        let kind = Rc::new(Cell::new(0xbu32));
        let kind_in = kind.clone();
        e.register_double(0x0600_0020, move |_, _| ret(kind_in.get()));
        let data = virtual_object(e, &[(0x20, 0x0600_0020)]);
        e.mem.set_u32(data + 0x28, block);
        e.mem.set_u32(violating + INSTANCE_DATA, data);
        let velocity_calls = Rc::new(Cell::new(0));
        let velocity_calls_in = velocity_calls.clone();
        let violated = Rc::new(Cell::new(true));
        let violated_in = violated.clone();
        e.register_double(GET_TOI_VIOLATING_VELOCITIES, move |e, a| {
            velocity_calls_in.set(velocity_calls_in.get() + 1);
            assert_eq!((a[0], a[2], a[3]), (0x77, 0x88, 0x100));
            e.mem.set_f32(a[4], 0.5);
            e.mem
                .set_f32(a[4] + 4, if violated_in.get() { 5.0 } else { 0.5 });
            ret(2)
        });
        let records = record_array(e, &[other, violating, violating], 3);
        for i in 0..3 {
            e.mem.set_f32(e.mem.u32(records) + 12 * i + 8, 1.0);
        }
        let result = e.mem.alloc(4);
        let _out = record_array(e, &[], 4);
args![result, context, records, conversion, 0u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_continuous_simulation_collide_island_narrow_phase_continuous() {
        Diff::new(entry!(0x00d0_d8b0, service_ops::hkpcontinuoussimulation::hkp_continuous_simulation_collide_island_narrow_phase_continuous(Ptr<HkpContinuousSimulation>, u32, u32))).goes_by_address(&[0x00cf_edd0,0x00d0_d150]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        e.map(ROUTER_BLOCK, 0x1000);
        e.map(STREAM, 0x1000);
        e.map(STACK_BASE, 0x4_0000);
        e.mem.set_u32(ROUTER_BLOCK, STACK_BASE);
        e.mem.set_u32(ROUTER_BLOCK + 0x10, ALLOCATOR);
        e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
        e.put_vtable(
            ALLOCATOR_VTABLE,
            &[
                0,
                ALLOCATE_FN,
                DELETE_FN,
                0,
                FREE_FN,
                0,
                0,
                0,
                0,
                CAN_ALLOCATE_FN,
            ],
        );
        e.register_double(MEMORY_ROUTER, |_, _| ret(ROUTER_BLOCK));
        e.register_double(ALLOCATE_FN, |e, a| ret(e.mem.alloc(a[1])));
        e.register_double(DELETE_FN, |_, _| Ret::default());
        e.register_double(FREE_FN, |_, _| Ret::default());
        e.register_double(CAN_ALLOCATE_FN, |_, _| ret(1));
        e.mem.set_u32(STREAM + 4, STREAM_RECORDS);
        e.mem.set_u32(STREAM + 0xc, STREAM_RECORDS);
        e.set_global(PROFILE_SLOT, 5u32);
        e.register_double(TLS_GET_VALUE, |_, a| {
            assert_eq!(a, [5]);
            ret(STREAM)
        });

        e.set_global(TOI_TIME_NOT_SET, 123.0f32);
        e.set_global(TOI_TIME_SENTINEL, 123.0f64);
        let world = world(e);
        let this = simulation(e, world);
        let data = events(e, this, 0);
        e.set(this, HkpContinuousSimulation::event_capacity, 0x8000_0004);
        let _ = data;
        let dispatcher = e.mem.alloc(0x2000);
        let input = e.mem.alloc(0x100);
        e.mem.set_u32(input, dispatcher);
        e.mem.set_u32(dispatcher + 0x1c20 + 0x10 + 0x40, 0xcafe);
        let island = e.mem.alloc(0x80);
        let sector = e.mem.alloc(0x200);
        let sectors = e.mem.alloc(4);
        e.mem.set_u32(sectors, sector);
        e.mem.set_u32(island + ISLAND_SECTORS, sectors);
        e.mem.set_u32(island + ISLAND_SECTOR_COUNT, 1);
        e.mem.set_u32(island + ISLAND_BYTES_USED, 0x60);
        let seen = Rc::new(RefCell::new(vec![]));
        let seen_in = seen.clone();
        e.register_double(0x0600_0018, move |_, a| {
            seen_in.borrow_mut().push(a.to_vec());
            Ret::default()
        });
        let manager = virtual_object(e, &[(0x18, 0x0600_0018)]);
        let body_a = body(e, 1, 1, 0, 0);
        let body_b = body(e, 1, 2, 0, 0);
        let mut entries = vec![];
        for i in 0..2u32 {
            let entry = sector + 0x30 * i;
            e.mem.set_u8(entry + 3, 0x30);
            e.mem.set_u32(entry + ENTRY_CONTACT_MANAGER, manager);
            e.mem.set_i8(entry + ENTRY_QUALITY_INDEX, 1);
            let collidable_a = body_a + ENTITY_COLLIDABLE;
            let collidable_b = body_b + ENTITY_COLLIDABLE;
            e.mem.set_i8(
                collidable_a + COLLIDABLE_OWNER_OFFSET,
                -(ENTITY_COLLIDABLE as i8),
            );
            e.mem.set_i8(
                collidable_b + COLLIDABLE_OWNER_OFFSET,
                -(ENTITY_COLLIDABLE as i8),
            );
            e.mem.set_u32(entry + ENTRY_COLLIDABLE_A, collidable_a);
            e.mem.set_u32(entry + ENTRY_COLLIDABLE_B, collidable_b);
            entries.push(entry);
        }
        let processed = Rc::new(RefCell::new(vec![]));
        let processed_in = processed.clone();
        let first_entry = entries[0];
        e.register_double(PROCESS_AGENT, move |e, a| {
            let output = a[2];
            processed_in.borrow_mut().push((
                a[0],
                e.mem.u32(a[1] + 0x60),
                e.mem.u32(a[1] + 0x14),
                e.mem.u32(output + 4),
            ));
            if a[0] == first_entry {

                e.mem.set_f32(output + OUTPUT_TOI_TIME, 0.5);
            } else {

                e.mem.set_u32(output, output + 0x40);
            }
            Ret::default()
        });
args![this, island, input].to_vec()
}).run().assert_same();
    }
}

mod hkpsimpleshapephantom {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{service_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];
    const CAST_RECORD_EPSILON: u32 = 0x0104_da4c;
    const TOLERANCE_SCALE: u32 = 0x0101_1588;
    const UPDATE_BROAD_PHASE: u32 = 0x00d0_7ec0;
    fn log_calls(e: &mut Engine, address: u32, log: &EventLog, answer: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            let mut entry = vec![address];
            entry.extend_from_slice(a);
            log.borrow_mut().push(entry);
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }
    fn new_log() -> EventLog {
        Rc::new(RefCell::new(Vec::new()))
    }
    fn phantom_scene(e: &mut Engine, log: &EventLog) -> (u32, u32, u32, [u32; 2]) {
        e.set_global(TOLERANCE_SCALE, 0.5f64);
        e.set_global(CAST_RECORD_EPSILON, 1.0e-7f32);
        let this = e.mem.alloc(0x180);
        let world = e.mem.alloc(0x100);
        let collision_input = e.mem.alloc(0x80);
        let dispatcher = e.mem.alloc(0xa00);
        e.mem.set_u32(this + 8, world);
        e.mem.set_u32(world + 0x78, collision_input);
        e.mem.set_u32(world + 0x80, dispatcher);
        e.mem.set_u32(collision_input, dispatcher);
        for (offset, word) in [
            (4u32, 0x11u32),
            (0xc, 0x13),
            (0x10, 0x14),
            (0x14, 0x15),
            (0x70, 0x77),
        ] {
            e.mem.set_u32(collision_input + offset, word);
        }
        e.mem.set_f32(collision_input + 8, 4.0);
        for lane in 0..4u32 {
            e.mem
                .set_f32(collision_input + 0x20 + 4 * lane, 1.0 + lane as f32);
            e.mem
                .set_f32(collision_input + 0x30 + 4 * lane, 5.0 + lane as f32);
            e.mem
                .set_f32(collision_input + 0x40 + 4 * lane, 9.0 + lane as f32);
        }

        let shape = e.mem.alloc(0x20);
        e.put_vtable(SHAPE_VTABLE, &[0, 0, 0, 0, 0, 0, 0, GET_AABB_DOUBLE]);
        e.mem.set_u32(shape, SHAPE_VTABLE);
        e.mem.set_u32(shape + 0xc, 1);
        e.mem.set_u32(this + 0x10, shape);
        let get_aabb_log = Rc::clone(log);
        e.register_double(GET_AABB_DOUBLE, move |e, a| {
            get_aabb_log
                .borrow_mut()
                .push(vec![GET_AABB_DOUBLE, a[0], a[1], a[2]]);
            store_vec(e, a[3], [-1.0, -1.0, -1.0, 0.0]);
            store_vec(e, a[3] + 0x10, [1.0, 1.0, 1.0, 0.0]);
            Ret::default()
        });

        let mut others = [0u32; 2];
        for (index, shape_type) in [2u32, 3].into_iter().enumerate() {
            let other_shape = e.mem.alloc(0x20);
            e.mem.set_u32(other_shape + 0xc, shape_type);
            let other = e.mem.alloc(0x20);
            e.mem.set_u32(other, other_shape);
            others[index] = other;
        }
        let array = pointer_array(e, &others);
        e.mem.set_u32(this + 0x160, array);
        e.mem.set_u32(this + 0x164, 2);

        e.mem.set_u8(dispatcher + 450, 1);
        e.mem.set_u8(dispatcher + 451, 2);
        for kind in 1..3u32 {
            for (slot, offset) in [(0u32, 0x9a4u32), (1, 0x9a8), (2, 0x9ac)] {
                let function = FUNCTIONS + kind * 0x10 + slot;
                e.mem.set_u32(dispatcher + kind * 20 + offset, function);
                log_calls(e, function, log, 0);
            }
        }
        (this, collision_input, dispatcher, others)
    }
    type EventLog = Rc<RefCell<Vec<Vec<u32>>>>;
    const FUNCTIONS: u32 = 0x0900_4000;
    const GET_AABB_DOUBLE: u32 = 0x0900_311c;
    const SHAPE_VTABLE: u32 = 0x0900_3100;
    fn pointer_array(e: &mut Engine, items: &[u32]) -> u32 {
        let array = e.mem.alloc(4 * items.len() as u32 + 4);
        for (index, item) in items.iter().enumerate() {
            e.mem.set_u32(array + 4 * index as u32, *item);
        }
        array
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    fn records(e: &mut Engine, uids: &[u32]) -> Vec<u32> {
        uids.iter()
            .map(|uid| {
                let record = e.mem.alloc(0x20);
                e.mem.set_u32(record + 0x14, *uid);
                record
            })
            .collect()
    }
    const COPY_PROPERTIES: u32 = 0x00ca_92a0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const SHAPE_PHANTOM_CONSTRUCT: u32 = 0x00c9_ea40;
    fn install_allocator(e: &mut Engine, log: &EventLog) -> u32 {
        e.put_vtable(
            ALLOCATOR_VTABLE,
            &[0, ALLOCATE_SLOT, 0, CHUNK_SLOT, FREE_SLOT],
        );
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let allocate_log = Rc::clone(log);
        e.register_double(ALLOCATE_SLOT, move |e, a| {
            allocate_log.borrow_mut().push(vec![4, a[1]]);
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let chunk_log = Rc::clone(log);
        e.register_double(CHUNK_SLOT, move |e, a| {
            let requested = e.mem.u32(a[1]);
            chunk_log.borrow_mut().push(vec![0xc, requested]);
            e.mem.set_u32(a[1], requested + 8);
            Ret {
                eax: e.mem.alloc(requested + 8),
                ..Ret::default()
            }
        });
        let free_log = Rc::clone(log);
        e.register_double(FREE_SLOT, move |_, a| {
            free_log.borrow_mut().push(vec![0x10, a[1], a[2]]);
            Ret::default()
        });
        allocator
    }
    const ALLOCATE_SLOT: u32 = 0x0900_0504;
    const ALLOCATOR_VTABLE: u32 = 0x0900_0500;
    const CHUNK_SLOT: u32 = 0x0900_050c;
    const FREE_SLOT: u32 = 0x0900_0510;
    #[test]
    fn hkp_simple_shape_phantom_set_transform_and_linear_cast() {
        Diff::new(entry!(0x00d1_f450, service_ops::hkpsimpleshapephantom::hkp_simple_shape_phantom_set_transform_and_linear_cast(Ptr, Ptr, Ptr, u32, u32))).goes_by_address(&[0x00d1_f270]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let log = new_log();
        let (this, _, _, _) = phantom_scene(e, &log);
        e.mem.set_u32(this + 0x164, 0);
        log_calls(e, UPDATE_BROAD_PHASE, &log, 0);
        let transform = e.mem.alloc(0x40);
        for row in 0..4u32 {
            store_vec(e, transform + 0x10 * row, [row as f32, 1.0, 2.0, 3.0]);
        }
        let input = e.mem.alloc(0x20);
        store_vec(e, input, [1.0, 2.0, 3.0, 0.0]);
args![this, transform, input, 0x1u32, 0x2u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_simple_shape_phantom_ensure_deterministic_order() {
        Diff::new(entry!(
            0x00d1_f6f0,
            service_ops::hkpsimpleshapephantom::hkp_simple_shape_phantom_ensure_deterministic_order(
                Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let this = e.mem.alloc(0x180);
            let items = records(e, &[30, 10, 20]);
            let array = pointer_array(e, &items);
            e.mem.set_u32(this + 0x160, array);
            e.mem.set_u32(this + 0x164, 3);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_simple_shape_phantom_clone() {
        Diff::new(entry!(0x00d1_f7e0, service_ops::hkpsimpleshapephantom::hkp_simple_shape_phantom_clone(Ptr) -> Ptr)).goes_by_address(&[0x00c8_5750,0x00d1_f730]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let log = new_log();
        install_allocator(e, &log);
        log_calls(e, COPY_PROPERTIES, &log, 0);


        let spare = e.mem.alloc(0x20);
        let construct_log = Rc::clone(&log);
        e.register_double(SHAPE_PHANTOM_CONSTRUCT, move |e, a| {
            construct_log
                .borrow_mut()
                .push(vec![SHAPE_PHANTOM_CONSTRUCT, a[0], a[1], a[2]]);
            e.mem.set_u32(a[0] + 0x94, 0x8000_0000);
            e.mem.set_u32(a[0] + 0x98, spare);
            e.mem.set_u32(a[0] + 0xa0, 0x4000_0008);
            Ret::default()
        });
        let this = e.mem.alloc(0x180);
        e.mem.set_u32(this + 0x10, 0xabc0);
        e.mem.set_u32(this + 0x2c, 0x1234);
        let first = pointer_array(e, &[0x11, 0x22]);
        e.mem.set_u32(this + 0x8c, first);
        e.mem.set_u32(this + 0x90, 2);
        let second = pointer_array(e, &[0x33]);
        e.mem.set_u32(this + 0x98, second);
        e.mem.set_u32(this + 0x9c, 1);
args![this].to_vec()
}).run().assert_same();
    }
}

mod hkbufferedstreamwriter {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{service_ops, HAVOK};
    const MEM_COPY: u32 = 0x00cb_1260;
    const SLOT_WRITE: u32 = 0x0900_0010;
    fn inner_stream(e: &mut Engine) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for slot in [
            SLOT_IS_OK,
            SLOT_WRITE,
            SLOT_FLUSH,
            SLOT_SUPPORTED,
            SLOT_SEEK,
            SLOT_TELL,
        ] {
            e.mem.set_u32(vtable + (slot & 0xff), slot);
        }
        let stream = e.mem.alloc(0x10);
        e.mem.set_u32(stream, vtable);
        stream
    }
    fn real_mem_copy(e: &mut Engine) {
        e.register_double(MEM_COPY, |e, a| {
            for i in 0..a[2] {
                let byte = e.mem.u8(a[1] + i);
                e.mem.set_u8(a[0] + i, byte);
            }
            Ret::default()
        });
    }
    fn writer(e: &mut Engine, stream: u32, position: u32, limit: u32) -> (u32, u32) {
        let this = e.mem.alloc(0x20);
        let buffer = e.mem.alloc(16);
        e.mem.set_u32(this + 8, stream);
        e.mem.set_u32(this + 0xc, buffer);
        e.mem.set_u32(this + 0x10, position);
        e.mem.set_u32(this + 0x14, limit);
        (this, buffer)
    }
    const SLOT_FLUSH: u32 = 0x0900_0014;
    const SLOT_IS_OK: u32 = 0x0900_000c;
    const SLOT_SEEK: u32 = 0x0900_001c;
    const SLOT_SUPPORTED: u32 = 0x0900_0018;
    const SLOT_TELL: u32 = 0x0900_0020;
    fn answer(e: &mut Engine, address: u32, value: u32) {
        e.register_double(address, move |_, _| Ret {
            eax: value,
            ..Ret::default()
        });
    }
    #[test]
    fn hk_buffered_stream_writer_write() {
        Diff::new(entry!(0x00d2_7260, service_ops::hkbufferedstreamwriter::hk_buffered_stream_writer_write(Ptr, u32, u32) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        real_mem_copy(e);
        let stream = inner_stream(e);
        let (this, _buffer) = writer(e, stream, 5, 8);

        e.register_double(SLOT_WRITE, |_, a| Ret {
            eax: a[2],
            ..Ret::default()
        });
        let data = e.mem.alloc(16);
        e.mem.write(data, b"ABCDEFGHIJKL");
args![this, data, 12u32].to_vec()
}).goes_by_address(&[0x00d2_7210]).run().assert_same();
    }

    #[test]
    fn hk_buffered_stream_writer_flush() {
        Diff::new(entry!(0x00d2_72e0, service_ops::hkbufferedstreamwriter::hk_buffered_stream_writer_flush(Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        let stream = inner_stream(e);
        let (this, _buffer) = writer(e, stream, 3, 16);
        e.register_double(SLOT_WRITE, |_, a| Ret {
            eax: a[2],
            ..Ret::default()
        });
        answer(e, SLOT_FLUSH, 0x55);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_buffered_stream_writer_seek() {
        Diff::new(entry!(0x00d2_7380, service_ops::hkbufferedstreamwriter::hk_buffered_stream_writer_seek(Ptr, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        let stream = inner_stream(e);
        let (this, _buffer) = writer(e, stream, 3, 16);
        e.register_double(SLOT_WRITE, |_, a| Ret {
            eax: a[2],
            ..Ret::default()
        });
        answer(e, SLOT_SEEK, 0x66);
args![this, 40u32, 1u32].to_vec()
}).run().assert_same();
    }
}

mod hkpworldconstraintutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_CONSTRAINT_INFO: u32 = 0x00cb_74d0;
    const ATOM_ADD_MODIFIER_DATA: u32 = 0x00d2_2090;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const SIZE_TABLE: u32 = 0x010c_b7a8;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn atom(e: &mut Engine, kind: u16, size: u16) -> u32 {
        let atom = e.mem.alloc(0x20);
        e.mem.set_u16(atom, kind);
        e.mem.set_u16(atom + 0x10, size);
        atom
    }
    fn chain(e: &mut Engine, instance: u32, atoms: &[u32]) {
        let end = atom(e, 0x10, 0);
        for (i, &a) in atoms.iter().enumerate() {
            let next = atoms.get(i + 1).copied().unwrap_or(end);
            e.mem.set_u32(a + 0x14, next);
            let next_size = e.mem.u16(next + 0x10);
            e.mem.set_u16(a + 0x12, next_size);
        }
        e.mem.set_u32(instance + 0x10, atoms[0]);
    }
    fn instance_with_bodies(e: &mut Engine, a: u8, b: u8) -> u32 {
        let instance = e.mem.alloc(0x40);
        let body_a = e.mem.alloc(0x100);
        let body_b = e.mem.alloc(0x100);
        e.mem.set_u8(body_a + 0xd2, a);
        e.mem.set_u8(body_b + 0xd2, b);
        e.mem.set_u32(instance + 0x14, body_a);
        e.mem.set_u32(instance + 0x18, body_b);
        instance
    }
    fn log_double(e: &mut Engine, log: &Log, address: u32, answer: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }
    fn world(e: &mut Engine, log: &Log) -> u32 {
        let owner = object_with(e, &[(0x18, OWNER_HOOK)]);
        log_double(e, log, OWNER_HOOK, 0);
        let allocator = object_with(e, &[(8, FREE_HOOK)]);
        log_double(e, log, FREE_HOOK, 0);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        log_double(e, log, MEMORY_ROUTER, router);
        for index in 0..8u32 {
            e.mem.set_u16(SIZE_TABLE + 2 * index, 0x10 * index as u16);
        }
        owner
    }
    const FREE_HOOK: u32 = 0x0900_0002;
    const OWNER_HOOK: u32 = 0x0900_0001;
    fn object_with(e: &mut Engine, hooks: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x80);
        for &(slot, target) in hooks {
            e.mem.set_u32(table + slot, target);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, table);
        object
    }
    #[test]
    fn hkp_world_constraint_util_add_modifier() {
        Diff::new(entry!(
            0x00d2_7960,
            service_ops::hkpworldconstraintutil::hkp_world_constraint_util_add_modifier(
                Ptr, Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00d2_77f0, 0x00cb_74d0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let owner = world(e, &log);
            e.mem.set_u32(owner + 0xc, 1000);
            let instance = instance_with_bodies(e, 0x06, 0x03);
            let record = e.mem.alloc(0x40);
            e.mem.set_u16(record + 0x14, 0x400);
            e.mem.set_u32(instance + 0x30, record);
            let first = atom(e, 0x19, 0x30);
            let last = atom(e, 0x1c, 0x40);
            chain(e, instance, &[first, last]);
            e.mem.set_u32(record + 0xc, first);
            e.mem.set_u16(record + 0x10, 0x30);
            e.register_double(ATOM_ADD_MODIFIER_DATA, |e, a| {
                e.mem.set_u8(a[2], 0x0f);
                Ret {
                    eax: 0x1234_5610,
                    ..Ret::default()
                }
            });
            log_double(e, &log, ADD_CONSTRAINT_INFO, 0);

            let new = atom(e, 0x1a, 0x20);
            args![instance, owner, new].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkorienthingedbodyaction {
    const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
    const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
    const CLONE_LOCK: u32 = 0x00c8_76f0;
    const CLONE_UNLOCK: u32 = 0x00c8_7700;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const ACTION_CONSTRUCT: u32 = 0x00d2_b260;
    fn store_vec(e: &mut Engine, address: u32, lanes: Vec4) {
        for (lane, value) in lanes.into_iter().enumerate() {
            e.mem.set_f32(address + 4 * lane as u32, value);
        }
    }
    type Vec4 = [f32; 4];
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
    fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }
    const ROUTER_CELL: u32 = 0x0900_0f00;
    pub(crate) const SCOPE_WORD: u32 = 0x2b4;
    #[test]
    fn hk_orient_hinged_body_action_clone() {
        Diff::new(entry!(0x00d2_b110, service_ops::hkorienthingedbodyaction::hk_orient_hinged_body_action_clone(u32, u32, u32) -> u32)).goes_by_address(&[0x00c8_5750,0x00d2_acf0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{




        allocator_doubles(e);
        e.register(ACTION_CONSTRUCT, nothing);
        let word = e.tls() + SCOPE_WORD;
        e.mem.set_u32(word, 0x77);
        let this = e.mem.alloc(0x60);
        store_vec(e, this + 0x20, [1.0, 2.0, 3.0, 4.0]);
        store_vec(e, this + 0x30, [5.0, 6.0, 7.0, 8.0]);
        store_vec(e, this + 0x40, [9.0, 10.0, 11.0, 12.0]);
        e.mem.set_f32(this + 0x50, 1.5);
        e.mem.set_f32(this + 0x54, 2.5);
        e.mem.set_u32(this + 0x10, 0x4444);
        let owner = e.mem.alloc(8);
        let inner = e.mem.alloc(8);
        e.mem.set_u32(owner, inner);
        e.mem.set_u32(inner, 0x3333);
        e.mem.set_u32(owner + 4, 2);
        let other = e.mem.alloc(8);
args![this, owner, other].to_vec()
}).run().assert_same();
    }
}

mod hkbufferedstreamreader {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{service_ops, HAVOK};
    const SLOT_IS_OK: u32 = 0x0900_000c;
    const SLOT_READ: u32 = 0x0900_0010;
    fn answer(e: &mut Engine, address: u32, value: u32) {
        e.register_double(address, move |_, _| Ret {
            eax: value,
            ..Ret::default()
        });
    }
    fn inner_stream(e: &mut Engine) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for slot in [SLOT_IS_OK, SLOT_READ, SLOT_SUPPORTED, SLOT_SEEK, SLOT_TELL] {
            e.mem.set_u32(vtable + (slot & 0xff), slot);
        }
        let stream = e.mem.alloc(0x10);
        e.mem.set_u32(stream, vtable);
        stream
    }
    fn reader(e: &mut Engine, stream: u32, position: u32, end: u32) -> (u32, u32) {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x30, SLOT_REFILL_DOUBLE);
        let this = e.mem.alloc(0x30);
        let buffer = e.mem.alloc(0x800);
        e.mem.write(buffer, b"ABCDEFGH");
        e.mem.set_u32(this, vtable);
        e.mem.set_u32(this + 8, stream);
        e.mem.set_u32(this + 0xc, buffer);
        e.mem.set_u32(this + 0x10, position);
        e.mem.set_u32(this + 0x14, end);
        e.mem.set_u32(this + 0x18, 8);
        e.mem.set_u32(this + 0x1c, 0xffff_ffff);
        e.mem.set_u32(this + 0x20, 0xffff_ffff);
        (this, buffer)
    }
    fn store_byte(e: &mut Engine, address: u32, value: u8) {
        e.register_double(address, move |e, a| {
            e.mem.set_u8(a[1], value);
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
    }
    const SLOT_REFILL_DOUBLE: u32 = 0x0900_0030;
    const SLOT_SEEK: u32 = 0x0900_0028;
    const SLOT_SUPPORTED: u32 = 0x0900_0024;
    const SLOT_TELL: u32 = 0x0900_002c;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const ALIGNED_ALLOC: u32 = 0x00c8_5620;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn router(e: &mut Engine) -> u32 {
        let allocator = e.mem.alloc(8);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        answer(e, MEMORY_ROUTER, router);
        allocator
    }
    const ALIGNED_FREE: u32 = 0x00c8_5660;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    #[test]
    fn hk_buffered_stream_reader_refill_buffer() {
        Diff::new(entry!(0x00d2_b990, service_ops::hkbufferedstreamreader::hk_buffered_stream_reader_refill_buffer(Ptr) -> bool)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        let stream = inner_stream(e);

        store_byte(e, SLOT_IS_OK, 0);
        answer(e, SLOT_READ, 0);
        let (this, _) = reader(e, stream, 0, 0);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn construct() {
        Diff::new(entry!(0x00d2_bc30, service_ops::hkbufferedstreamreader::construct(Ptr, u32, u32) -> Ptr)).goes_by_address(&[0x00d2_bbd0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        router(e);
        answer(e, ALIGNED_ALLOC, 0x7000);
        answer(e, ADD_REFERENCE, 0);
        let this = e.mem.alloc(0x30);
args![this, 0x4444u32, 0x200u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn destructor() {
        Diff::new(entry!(
            0x00d2_bc70,
            service_ops::hkbufferedstreamreader::destructor(Ptr)
        ))
        .goes_by_address(&[0x00d2_bc10])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _allocator = router(e);
            answer(e, REMOVE_REFERENCE, 0);
            answer(e, ALIGNED_FREE, 0);
            let this = e.mem.alloc(0x30);
            e.mem.set_u32(this + 8, 0x4444);
            e.mem.set_u32(this + 0xc, 0x7000);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkstdiostreamwriter {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops::layouts::HkStdioStreamWriter;
    use engine_typed::havok::{service_ops, HAVOK};
    const CRT_FCLOSE: u32 = 0x00ec_9907;
    const CRT_FWRITE: u32 = 0x00ec_b086;
    fn answer(e: &mut Engine, address: u32, value: u32) {
        e.register_double(address, move |_, _| Ret {
            eax: value,
            ..Ret::default()
        });
    }
    fn writer(e: &mut Engine, file: u32, closes: bool) -> u32 {
        let record = e.mem.alloc(0x10);
        e.mem.set_u32(record + 8, file);
        e.mem.set_u8(record + 0xc, u8::from(closes));
        record
    }
    const CRT_FOPEN: u32 = 0x00ec_9a47;
    #[test]
    fn hk_stdio_stream_writer_write() {
        Diff::new(entry!(
            0x00d2_be80,
            service_ops::hkstdiostreamwriter::hk_stdio_stream_writer_write(
                Ptr<HkStdioStreamWriter>,
                Ptr,
                u32,
            ) -> i32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            answer(e, CRT_FCLOSE, 0);

            answer(e, CRT_FWRITE, 5);
            let this = writer(e, 0x7000, true);
            args![this, 0x3000u32, 5u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn file_constructor_opens_a_given_name_for_writing() {
        Diff::new(entry!(0x00d2_bf70, service_ops::hkstdiostreamwriter::file_constructor_opens_a_given_name_for_writing(Ptr<HkStdioStreamWriter>, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{




        answer(e, CRT_FOPEN, 0x7000);
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this + 8, 0x1234);
args![this, 0x4000u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn destructor_closes_the_file_and_leaves_the_base_vtable() {
        Diff::new(entry!(0x00d2_bfb0, service_ops::hkstdiostreamwriter::destructor_closes_the_file_and_leaves_the_base_vtable(Ptr<HkStdioStreamWriter>))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{




        answer(e, CRT_FCLOSE, 0);
        let this = writer(e, 0x7000, true);
        e.mem.set_u32(this, 0x1111);
args![this].to_vec()
}).run().assert_same();
    }
}

mod hkthreadmemory {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{service_ops, HAVOK};

    #[test]
    fn hk_thread_memory_hk_thread_memory() {
        Diff::new(entry!(0x00d2_c720, service_ops::hkthreadmemory::hk_thread_memory_hk_thread_memory(Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let object = e.mem.alloc(0x138);
        e.mem.write(object, &[0xcd; 0x138]);
args![object].to_vec()
}).run().assert_same();
    }
}

mod hkliquidaction {
    const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
    const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
    const CLONE_LOCK: u32 = 0x00c8_76f0;
    const CLONE_UNLOCK: u32 = 0x00c8_7700;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const ACTION_CONSTRUCT: u32 = 0x00d2_b260;
    const VECTOR_START: u32 = 0x0101_1d78;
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
    fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }
    const ROUTER_CELL: u32 = 0x0900_0f00;
    pub(crate) const SCOPE_WORD: u32 = 0x2b4;
    #[test]
    fn hk_liquid_action_clone() {
        Diff::new(entry!(0x00d2_c9d0, service_ops::hkliquidaction::hk_liquid_action_clone(u32, u32, u32) -> u32)).goes_by_address(&[0x00c8_5750,0x00d2_c910]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let first_kind: u32 = 2;
let second_kind: u32 =  0;



        allocator_doubles(e);
        e.register(ACTION_CONSTRUCT, nothing);
        e.map(VECTOR_START, 4);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x10, 0x3333);
        e.mem.set_u32(this + 0x20, 0xaaaa);
        e.mem.set_u32(this + 0x2c, 0xbbbb);
        let first = e.mem.alloc(0x10);
        let inner = e.mem.alloc(0x10);
        e.mem.set_u32(inner, 0x2222);
        e.mem.set_u32(first, inner);
        e.mem.set_u32(first + 4, first_kind);
        let second = e.mem.alloc(0x10);
        e.mem.set_u32(second + 4, second_kind);

        let word = e.tls() + SCOPE_WORD;
        e.mem.set_u32(word, 4);
args![this, first, second].to_vec()
}).run().assert_same();
    }
}

mod hkcpujobthreadpool {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    const API_GET_CURRENT_THREAD: u32 = 0x00fd_f120;
    const API_GET_SYSTEM_INFO: u32 = 0x00fd_f0f8;
    const API_SET_THREAD_IDEAL_PROCESSOR: u32 = 0x00fd_f12c;
    const API_TLS_GET_VALUE: u32 = 0x00fd_f044;
    const API_TLS_SET_VALUE: u32 = 0x00fd_f04c;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const JOB_QUEUE_PROCESS: u32 = 0x00d0_51b0;
    const MEMORY_INIT_THREAD: u32 = 0x00cb_b930;
    const MEMORY_QUIT_THREAD: u32 = 0x00cb_b990;
    const MEMORY_SYSTEM: u32 = 0x00cb_bfc0;
    const MONITOR_RESET: u32 = 0x00cb_0da0;
    const MONITOR_RESIZE: u32 = 0x00cb_0e50;
    const MONITOR_TLS_INDEX: u32 = 0x0126_835c;
    const ROUTER_CONSTRUCT: u32 = 0x00c8_5770;
    const SEMAPHORE_ACQUIRE: u32 = 0x00d0_4380;
    const SEMAPHORE_CONSTRUCT: u32 = 0x00d0_4350;
    const SEMAPHORE_DESTRUCT: u32 = 0x00d0_4370;
    const SEMAPHORE_RELEASE: u32 = 0x00d0_4390;
    const SET_LOCK_MODE: u32 = 0x00c9_0410;
    const THREAD_CLOSE: u32 = 0x00d8_7920;
    const THREAD_CONSTRUCT: u32 = 0x00d8_7910;
    const THREAD_COUNT: u32 = 0x130;
    const THREAD_CREATE: u32 = 0x00d8_7940;
    const THREAD_DESTRUCT: u32 = 0x00d8_7a70;
    const THREAD_NUMBER_TLS_INDEX: u32 = 0x0126_87c8;
    fn pool_with(e: &mut Engine, count: u32) -> u32 {
        let pool = e.mem.alloc(POOL_BYTES);
        e.mem.set_u32(pool + THREAD_COUNT, count);
        pool
    }
    const POOL_BYTES: u32 = 0x150;
    fn creation_info(e: &mut Engine, count: u32, ideal: Option<[u32; 2]>) -> u32 {
        let info = e.mem.alloc(0x20);
        e.mem.set_u32(info, count);
        e.mem.set_u32(info + 4, 0x1111);
        e.mem.set_u32(info + 8, 0x2222);
        e.mem.set_u32(info + 0xc, 0x3333);
        e.mem.set_u32(info + 0x1c, 0x4444);
        if let Some(ideal) = ideal {
            let array = e.mem.alloc(8);
            e.mem.set_u32(array, ideal[0]);
            e.mem.set_u32(array + 4, ideal[1]);
            e.mem.set_u32(info + 0x10, array);
            e.mem.set_u32(info + 0x14, 2);
        }
        info
    }
    fn report_processors(e: &mut Engine, processors: u32) {
        e.register_double(API_GET_SYSTEM_INFO, move |e, a| {
            e.mem.set_u32(a[0] + 0x14, processors);
            Ret::default()
        });
    }
    #[test]
    fn hk_cpu_job_thread_pool_destruct() {
        Diff::new(entry!(
            0x00d2_cf00,
            service_ops::hkcpujobthreadpool::hk_cpu_job_thread_pool_destruct(Ptr)
        ))
        .goes_by_address(&[
            0x00d2_ce90,
            0x00d0_4390,
            0x00d0_4380,
            0x00c9_0410,
            0x00d0_4370,
            0x00d8_7a70,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            e.set_global(THREAD_NUMBER_TLS_INDEX, 7u32);
            e.set_global(MONITOR_TLS_INDEX, 9u32);
            for address in [
                SEMAPHORE_CONSTRUCT,
                SEMAPHORE_DESTRUCT,
                SEMAPHORE_ACQUIRE,
                SEMAPHORE_RELEASE,
                THREAD_CONSTRUCT,
                THREAD_CLOSE,
                THREAD_CREATE,
                THREAD_DESTRUCT,
                SET_LOCK_MODE,
                JOB_QUEUE_PROCESS,
                ARRAY_RESERVE_MORE,
                ROUTER_CONSTRUCT,
                MEMORY_SYSTEM,
                MEMORY_INIT_THREAD,
                MEMORY_QUIT_THREAD,
                MONITOR_RESIZE,
                MONITOR_RESET,
                API_TLS_GET_VALUE,
                API_TLS_SET_VALUE,
                API_GET_SYSTEM_INFO,
                API_GET_CURRENT_THREAD,
                API_SET_THREAD_IDEAL_PROCESSOR,
            ] {
                e.register(address, |_, _| Ret::default());
            }

            let pool = pool_with(e, 2);
            e.mem.set_u8(pool + 0x13c, 1);
            args![pool].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn construct_starts_the_threads_with_ideal_processors_from_the_thread_number() {
        Diff::new(entry!(0x00d2_d110, service_ops::hkcpujobthreadpool::construct_starts_the_threads_with_ideal_processors_from_the_thread_number(Ptr, Ptr) -> Ptr)).goes_by_address(&[0x00d2_cda0,0x00d2_cd80,0x00c9_0410]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0126_8000, 0x1000);
        e.set_global(THREAD_NUMBER_TLS_INDEX, 7u32);
        e.set_global(MONITOR_TLS_INDEX, 9u32);
        for address in [
            SEMAPHORE_CONSTRUCT,
            SEMAPHORE_DESTRUCT,
            SEMAPHORE_ACQUIRE,
            SEMAPHORE_RELEASE,
            THREAD_CONSTRUCT,
            THREAD_CLOSE,
            THREAD_CREATE,
            THREAD_DESTRUCT,
            SET_LOCK_MODE,
            JOB_QUEUE_PROCESS,
            ARRAY_RESERVE_MORE,
            ROUTER_CONSTRUCT,
            MEMORY_SYSTEM,
            MEMORY_INIT_THREAD,
            MEMORY_QUIT_THREAD,
            MONITOR_RESIZE,
            MONITOR_RESET,
            API_TLS_GET_VALUE,
            API_TLS_SET_VALUE,
            API_GET_SYSTEM_INFO,
            API_GET_CURRENT_THREAD,
            API_SET_THREAD_IDEAL_PROCESSOR,
        ] {
            e.register(address, |_, _| Ret::default());
        }


        report_processors(e, 4);
        let pool = e.mem.alloc(POOL_BYTES);
        let info = creation_info(e, 2, None);
        e.mem.set_u8(pool + 8 + 0x21, 0x77);
        e.mem.set_u8(pool + 0x13c, 0x66);
args![pool, info].to_vec()
}).run().assert_same();
    }
}

mod hkpconvexlistagent3 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const REGISTER_AGENT: u32 = 0x00cf_bd60;
    #[test]
    fn register_convex_list_agent() {
        Diff::new(entry!(
            0x00d3_31a0,
            service_ops::hkpconvexlistagent3::register_convex_list_agent(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let seen = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&seen);
            e.register_double(REGISTER_AGENT, move |e, a| {
                let table: Vec<u32> = (0..13).map(|word| e.mem.u32(a[1] + 4 * word)).collect();
                sink.borrow_mut().push((a[0], a[2], a[3], table));
                Ret::default()
            });
            let dispatcher = e.mem.alloc(0x20);
            args![dispatcher].to_vec()
        })
        .goes_by_address(&[0x00d3_3140])
        .run()
        .assert_same();
    }
}

mod support_92_registers_a_prepared_record {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;

    #[test]
    fn registers_a_prepared_record() {
        Diff::new(entry!(
            0x00d3_67d0,
            service_ops::support_92_registers_a_prepared_record::registers_a_prepared_record(Ptr)
        ))
        .goes_by_address(&[0x00d3_67b0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let seen = Rc::new(RefCell::new(Vec::<u32>::new()));
            let log = Rc::clone(&seen);
            e.register_double(0x00da_6fd0, move |e, a| {
                for offset in [0x18u32, 0x1c, 0x20, 0x24, 0x28] {
                    assert_eq!(e.mem.u32(a[0] + offset), 0);
                }
                e.mem.set_u32(a[0], 0x1111);
                log.borrow_mut().push(a[0]);
                Ret::default()
            });
            let registered = Rc::new(RefCell::new(Vec::<u32>::new()));
            let call = Rc::clone(&registered);
            e.register_double(0x00cf_bd60, move |e, a| {
                call.borrow_mut().extend_from_slice(a);
                call.borrow_mut().push(e.mem.u32(a[1]));
                call.borrow_mut().push(e.mem.u32(a[1] + 0x2c));
                Ret::default()
            });
            let queue = e.mem.alloc(0x10);
            args![queue].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkplistagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const LINEAR_CAST_BODY: u32 = 0x00d3_4810;
    const SETUP_ENTRIES: u32 = 0x00da_4430;
    fn install_allocator(e: &mut Engine, block: u32) -> std::rc::Rc<std::cell::RefCell<Vec<u32>>> {
        let sizes = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let seen = std::rc::Rc::clone(&sizes);
        e.map(block, 0x100);
        e.put_vtable(0x0900_0000, &[0, 0x0900_0100]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x0900_0000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(0x00c8_5750, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(0x0900_0100, move |_, a| {
            seen.borrow_mut().push(a[1]);
            Ret {
                eax: block,
                ..Ret::default()
            }
        });
        e.register(SETUP_ENTRIES, |_, _| Ret::default());
        sizes
    }
    const REGISTER_AGENT: u32 = 0x00cf_bbe0;
    type Calls = Rc<RefCell<Vec<Vec<u32>>>>;
    fn words(e: &Engine, addr: u32, count: u32) -> Vec<u32> {
        (0..count).map(|i| e.mem.u32(addr + 4 * i)).collect()
    }
    const UPDATE_FILTER_ENTRIES: u32 = 0x00da_48e0;
    const SLOT_DOUBLE: u32 = 0x0900_0011;
    fn object_with_slot(e: &mut Engine, slot: u32, target: u32) -> u32 {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + slot, target);
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }
    const CLOSEST_POINTS_BODY: u32 = 0x00d3_6920;
    const PENETRATIONS_BODY: u32 = 0x00d3_6990;
    const WRAPPER_FLOAT: u32 = 0x0104_da48;
    #[test]
    fn hkp_list_agent_linear_cast() {
        Diff::new(entry!(
            0x00d3_6960,
            service_ops::hkplistagent::hkp_list_agent_linear_cast(Ptr, u32, u32, u32, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let seen = Rc::new(RefCell::new(vec![]));
            let sink = seen.clone();
            e.register_double(LINEAR_CAST_BODY, move |_, a| {
                sink.borrow_mut().push(a.to_vec());
                Ret::default()
            });
            args![0x99u32, 1u32, 2u32, 3u32, 4u32, 5u32].to_vec()
        })
        .goes_by_address(&[0x00d3_6930])
        .run()
        .assert_same();
    }

    #[test]
    fn allocates_the_agent_and_runs_the_constructor() {
        Diff::new(entry!(0x00d3_6b70, service_ops::hkplistagent::allocates_the_agent_and_runs_the_constructor(u32, u32, Ptr, u32) -> u32)).goes_by_address(&[0x00c8_5750,0x00d3_6b20]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let _sizes = install_allocator(e, 0x0800_0000);
        let input = e.mem.alloc(0x20);
        e.mem.set_u32(input, 0x77);
args![1u32, 2u32, input, 0x88u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn makes_the_flipped_agent() {
        Diff::new(entry!(0x00d3_6be0, service_ops::hkplistagent::makes_the_flipped_agent(u32, u32, Ptr, u32) -> u32)).goes_by_address(&[0x00c8_5750,0x00d3_6b20]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let _sizes = install_allocator(e, 0x0800_0000);
        let input = e.mem.alloc(0x20);
        e.mem.set_u32(input, 0x77);
args![1u32, 2u32, input, 0x88u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_registration_fills_two_records_and_registers_both() {
        Diff::new(entry!(
            0x00d3_6c60,
            service_ops::hkplistagent::the_registration_fills_two_records_and_registers_both(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let seen: Calls = Rc::default();
            let sink = Rc::clone(&seen);
            e.register_double(REGISTER_AGENT, move |e, a| {
                let mut row = a.to_vec();
                row.extend(words(e, a[1], 4));
                row.push(u32::from(e.mem.u8(a[1] + 0x10)));
                row.push(u32::from(e.mem.u8(a[1] + 0x11)));
                sink.borrow_mut().push(row);
                Ret::default()
            });
            args![0x4000u32].to_vec()
        })
        .goes_by_address(&[0x00d3_6c30, 0x00d3_6bb0])
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_symmetric_agent_linear_cast_hkp_list_agent_update_shape_collection_filter() {
        Diff::new(entry!(0x00d3_6cc0, service_ops::hkplistagent::hkp_symmetric_agent_linear_cast_hkp_list_agent_update_shape_collection_filter(Ptr, u32, u32, u32, u32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let seen: Calls = Rc::default();
        let sink = Rc::clone(&seen);
        e.register_double(UPDATE_FILTER_ENTRIES, move |e, a| {
            let mut row = vec![a[0]];
            row.extend(words(e, a[1], 8));
            sink.borrow_mut().push(row);
            Ret::default()
        });
        e.register_double(SLOT_DOUBLE, |_, _| Ret {
            eax: 0x777,
            ..Ret::default()
        });
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 8, 0x55);
        let object = object_with_slot(e, 0x10, SLOT_DOUBLE);
        let b = e.mem.alloc(8);
        e.mem.set_u32(b, object);
        e.call(0x00d368c0, &args![this, 1u32, b, 3u32, 4u32]);
        let row = seen.borrow()[0].clone();
        assert_eq!(row[0], this + 0x10);

        assert_eq!([row[1], row[2], row[4], row[5]], [1, b, 0x777, 3]);
        assert_eq!([row[6], row[7]], [0x55, 4]);

        seen.borrow_mut().clear();
args![this, b, 8u32, 3u32, 4u32].to_vec()
}).goes_by_address(&[0x00d3_68c0]).run().assert_same();
    }

    #[test]
    fn hkp_symmetric_agent_linear_cast_hkp_list_agent_get_closest_points() {
        Diff::new(entry!(0x00d3_6ce0, service_ops::hkplistagent::hkp_symmetric_agent_linear_cast_hkp_list_agent_get_closest_points(Ptr, u32, u32, u32, u32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_u32(WRAPPER_FLOAT, 0x7fa0_0000);
        let seen: Calls = Rc::default();
        let sink = Rc::clone(&seen);
        e.register_double(CLOSEST_POINTS_BODY, move |e, a| {
            let mut row = a.to_vec();
            row.extend(words(e, a[3], 3));
            sink.borrow_mut().push(row);
            Ret::default()
        });
        let sink = Rc::clone(&seen);
        e.register_double(PENETRATIONS_BODY, move |e, a| {
            let mut row = a.to_vec();
            row.extend(words(e, a[3], 3));
            sink.borrow_mut().push(row);
            Ret::default()
        });
args![0x9000u32, 1u32, 2u32, 3u32, 0x44u32].to_vec()
}).goes_by_address(&[0x00d3_6940]).run().assert_same();
    }

    #[test]
    fn hkp_symmetric_agent_linear_cast_hkp_list_agent_get_penetrations() {
        Diff::new(entry!(0x00d3_6d20, service_ops::hkplistagent::hkp_symmetric_agent_linear_cast_hkp_list_agent_get_penetrations(Ptr, u32, u32, u32, u32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_u32(WRAPPER_FLOAT, 0x7fa0_0000);
        let seen: Calls = Rc::default();
        let sink = Rc::clone(&seen);
        e.register_double(CLOSEST_POINTS_BODY, move |e, a| {
            let mut row = a.to_vec();
            row.extend(words(e, a[3], 3));
            sink.borrow_mut().push(row);
            Ret::default()
        });
        let sink = Rc::clone(&seen);
        e.register_double(PENETRATIONS_BODY, move |e, a| {
            let mut row = a.to_vec();
            row.extend(words(e, a[3], 3));
            sink.borrow_mut().push(row);
            Ret::default()
        });
        e.call(0x00d36ce0, &args![0x9000u32, 1u32, 2u32, 3u32, 0x44u32]);
args![0x9000u32, 5u32, 6u32, 7u32, 0x88u32].to_vec()
}).goes_by_address(&[0x00d3_6b00]).run().assert_same();
    }
}

mod support_92_hands_its_words_to_the_notifying_function {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{service_ops, HAVOK};

    #[test]
    fn hands_its_words_to_the_notifying_function() {
        Diff::new(entry!(0x00d3_9130, service_ops::support_92_hands_its_words_to_the_notifying_function::hands_its_words_to_the_notifying_function(u32, u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.register(0x0900_00c1, |_, _| Ret::default());
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x14, 0x0900_00c1);
        let receiver = e.mem.alloc(0x10);
        e.mem.set_u32(receiver, vtable);
        let record = e.mem.alloc(0x30);
        for (index, value) in [5u16, 0xffff, 7].into_iter().enumerate() {
            e.mem.set_u16(record + 2 * index as u32, value);
        }

args![1u32, record, receiver, 9u32].to_vec()
}).run().assert_same();
    }
}

mod hkpsphereboxagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    type Vec4 = [f32; 4];
    const ABS_MASK: u32 = 0x0101_7d10;
    const NEGATE_XYZ_MASK: u32 = 0x010c_4c00;
    const SET_TRANSFORMED_INVERSE_POS: u32 = 0x00c7_f690;
    const AGENT_VTABLE: u32 = 0x0900_6100;
    const COLLECTOR_DOUBLE: u32 = 0x0900_6004;
    const COLLECTOR_VTABLE: u32 = 0x0900_6300;
    const CREATE_DOUBLE: u32 = 0x0900_600c;
    const DESTRUCTOR_DOUBLE: u32 = 0x0900_6000;
    const OWNER_VTABLE: u32 = 0x0900_6200;
    const REMOVE_DOUBLE: u32 = 0x0900_6014;
    const VCALL_THIS: u32 = 0x7777_0000;
    fn collector_object(e: &mut Engine) -> u32 {
        let block = e.mem.alloc(0xc);
        e.mem.set_u32(block, COLLECTOR_VTABLE);
        block
    }
    fn noop(e: &mut Engine, addr: u32) {
        e.register_double(addr, |_, _| Ret::default());
    }
    fn profile(e: &mut Engine) -> u32 {
        let stream = e.mem.alloc(0x40);
        e.mem.set_u32(stream + 4, stream + 0x20);
        e.mem.set_u32(stream + 0xc, stream + 0x20);
        e.set_global(PROFILE_SLOT, 3u32);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        stream
    }
    fn scene(e: &mut Engine, centre: [f32; 3]) -> (u32, u32) {
        inverse_position_double(e);
        let sphere_shape = e.mem.alloc(0x30);
        e.mem.set_f32(sphere_shape + 0x10, 0.5);
        let box_shape = e.mem.alloc(0x30);
        e.mem.set_f32(box_shape + 0x10, 0.25);
        store_vec(e, box_shape + 0x20, [1.0, 1.0, 1.0, 0.0]);
        let sphere_transform = transform(e, centre);
        let box_transform = transform(e, [0.0; 3]);
        let sphere = collidable(e, sphere_shape, sphere_transform);
        let cuboid = collidable(e, box_shape, box_transform);
        (sphere, cuboid)
    }
    fn collidable(e: &mut Engine, shape: u32, transform: u32) -> u32 {
        let block = e.mem.alloc(0x10);
        e.mem.set_u32(block, shape);
        e.mem.set_u32(block + 8, transform);
        block
    }
    fn inverse_position_double(e: &mut Engine) {
        e.register_double(SET_TRANSFORMED_INVERSE_POS, |e, a| {
            let origin = load_vec(e, a[1] + 0x30);
            let point = load_vec(e, a[2]);
            let offset: [f32; 3] = std::array::from_fn(|lane| point[lane] - origin[lane]);
            let local: [f32; 3] = std::array::from_fn(|axis| {
                let direction = load_vec(e, a[1] + 0x10 * axis as u32);
                direction[0] * offset[0] + direction[1] * offset[1] + direction[2] * offset[2]
            });
            store_vec(e, a[0], [local[0], local[1], local[2], 0.0]);
            Ret::default()
        });
    }
    fn transform(e: &mut Engine, translation: [f32; 3]) -> u32 {
        let block = e.mem.alloc(0x40);
        store_vec(e, block, [1.0, 0.0, 0.0, 0.0]);
        store_vec(e, block + 0x10, [0.0, 1.0, 0.0, 0.0]);
        store_vec(e, block + 0x20, [0.0, 0.0, 1.0, 0.0]);
        store_vec(
            e,
            block + 0x30,
            [translation[0], translation[1], translation[2], 0.0],
        );
        block
    }
    pub(crate) const HALF_F32: u32 = 0x0101_6248;
    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;
    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;
    pub(crate) const THREE_F32: u32 = 0x0101_7718;
    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;
    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    fn agent(e: &mut Engine, id: u16) -> (u32, u32) {
        let owner = e.mem.alloc(8);
        e.mem.set_u32(owner, OWNER_VTABLE);
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this, AGENT_VTABLE);
        e.mem.set_u32(this + 8, owner);
        e.mem.set_u16(this + 0xc, id);
        (this, owner)
    }
    fn input(e: &mut Engine, max_distance: f32) -> u32 {
        let block = e.mem.alloc(0x10);
        e.mem.set_f32(block + 8, max_distance);
        block
    }
    fn output(e: &mut Engine) -> (u32, u32) {
        let out = e.mem.alloc(0x3100);
        let buffer = e.mem.alloc(0x60);
        e.mem.set_u32(out, buffer);
        e.mem.set_u32(out + 4, 0xabcd);
        (out, buffer)
    }
    #[test]
    fn hkp_sphere_box_agent_get_penetrations() {
        Diff::new(entry!(
            0x00d3_c590,
            service_ops::hkpsphereboxagent::hkp_sphere_box_agent_get_penetrations(
                u32, u32, u32, u32, u32
            )
        ))
        .goes_by_address(&[0x00d3_c440])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            for lane in 0..4 {
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                e.mem.set_u32(NEGATE_XYZ_MASK + 4 * lane, 0x8000_0000);
            }
            e.mem.set_u32(NEGATE_XYZ_MASK + 12, 0);
            e.mem.set_f32(THREE_F32, 3.0);
            e.mem.set_f32(HALF_F32, 0.5);
            e.put_vtable(AGENT_VTABLE, &[DESTRUCTOR_DOUBLE]);
            e.put_vtable(OWNER_VTABLE, &[0, 0, 0, CREATE_DOUBLE, 0, REMOVE_DOUBLE]);
            e.put_vtable(COLLECTOR_VTABLE, &[0, COLLECTOR_DOUBLE]);

            noop(e, COLLECTOR_DOUBLE);
            profile(e);
            let collector = collector_object(e);
            let (sphere, cuboid) = scene(e, [1.5, 0.0, 0.0]);
            args![VCALL_THIS, sphere, cuboid, 0xdeadu32, collector].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_symmetric_agent_linear_cast_sphere_box_agent_process_collision() {
        Diff::new(entry!(0x00d3_d080, service_ops::hkpsphereboxagent::hkp_symmetric_agent_linear_cast_sphere_box_agent_process_collision(u32, u32, u32, u32, u32))).goes_by_address(&[0x00d3_c5b0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        for lane in 0..4 {
            e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            e.mem.set_u32(NEGATE_XYZ_MASK + 4 * lane, 0x8000_0000);
        }
        e.mem.set_u32(NEGATE_XYZ_MASK + 12, 0);
        e.mem.set_f32(THREE_F32, 3.0);
        e.mem.set_f32(HALF_F32, 0.5);
        e.put_vtable(AGENT_VTABLE, &[DESTRUCTOR_DOUBLE]);
        e.put_vtable(OWNER_VTABLE, &[0, 0, 0, CREATE_DOUBLE, 0, REMOVE_DOUBLE]);
        e.put_vtable(COLLECTOR_VTABLE, &[0, COLLECTOR_DOUBLE]);

        profile(e);


        e.register_double(CREATE_DOUBLE, |e, a| {
            e.mem.set_f32(a[4] + 0x3030, 2.0);
            Ret {
                eax: 5,
                ..Ret::default()
            }
        });
        let (sphere, cuboid) = scene(e, [3.0, 0.0, 0.0]);
        let (this, _owner) = agent(e, 0xffff);
        let (out, _buffer) = output(e);
        let close = input(e, 2.0);
        e.mem.set_f32(out + 0x3030, 1.0);
        store_vec(e, out + 0x3020, [1.0, 2.0, 3.0, 4.0]);
        e.mem.set_u8(out + 0x3048, 2);
        e.mem.set_u8(out + 0x3049, 2);
        e.mem.set_u8(out + 0x304a, 0x12);
        for (index, value) in [0xa0u16, 0xa1, 0xa2, 0xa3].into_iter().enumerate() {
            e.mem.set_u16(out + 0x3040 + 2 * index as u32, value);
        }
args![this, cuboid, sphere, close, out].to_vec()
}).run().assert_same();
    }
}

mod support_92_registers_the_record {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;

    #[test]
    fn registers_the_record() {
        Diff::new(entry!(
            0x00d3_fd00,
            service_ops::support_92_registers_the_record::registers_the_record(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::<u32>::new()));
            let log = std::rc::Rc::clone(&seen);
            e.register_double(0x00cf_bbe0, move |e, a| {
                let mut words = a.to_vec();
                for word in 0..4 {
                    words.push(e.mem.u32(a[1] + word * 4));
                }
                words.push(u32::from(e.mem.u8(a[1] + 0x10)));
                words.push(u32::from(e.mem.u8(a[1] + 0x11)));
                *log.borrow_mut() = words;
                Ret::default()
            });
            let queue = e.mem.alloc(0x10);
            args![queue].to_vec()
        })
        .goes_by_address(&[0x00d3_fce0])
        .run()
        .assert_same();
    }
}

mod support_93_registers_the_record {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;

    #[test]
    fn registers_the_record() {
        Diff::new(entry!(
            0x00d4_0130,
            service_ops::support_93_registers_the_record::registers_the_record(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::<u32>::new()));
            let log = std::rc::Rc::clone(&seen);
            e.register_double(0x00cf_bd60, move |e, a| {
                let mut words = a.to_vec();
                for word in 0..12 {
                    words.push(e.mem.u32(a[1] + word * 4));
                }
                words.push(e.mem.u32(a[1] + 0x30));
                *log.borrow_mut() = words;
                Ret::default()
            });
            let queue = e.mem.alloc(0x10);
            args![queue].to_vec()
        })
        .goes_by_address(&[0x00d4_00f0])
        .run()
        .assert_same();
    }
}

mod support_93_registers_the_record_group_74 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;

    #[test]
    fn registers_the_record() {
        Diff::new(entry!(
            0x00d4_0910,
            service_ops::support_93_registers_the_record_group_74::registers_the_record(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::<u32>::new()));
            let log = std::rc::Rc::clone(&seen);
            e.register_double(0x00cf_bbe0, move |e, a| {
                let mut words = a.to_vec();
                for word in 0..4 {
                    words.push(e.mem.u32(a[1] + word * 4));
                }
                words.push(e.mem.u32(a[1] + 0x10));
                *log.borrow_mut() = words;
                Ret::default()
            });
            let queue = e.mem.alloc(0x10);
            args![queue].to_vec()
        })
        .goes_by_address(&[0x00d4_08e0])
        .run()
        .assert_same();
    }
}

mod support_93_registers_the_record_with_the_two_numbers {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;

    #[test]
    fn registers_the_record_with_the_two_numbers() {
        Diff::new(entry!(0x00d4_1f00, service_ops::support_93_registers_the_record_with_the_two_numbers::registers_the_record_with_the_two_numbers(Ptr, u32, u32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::<u32>::new()));
        let log = std::rc::Rc::clone(&seen);
        e.register_double(0x00cf_bd60, move |e, a| {
            let mut words = a.to_vec();
            for word in 0..13 {
                words.push(e.mem.u32(a[1] + word * 4));
            }
            *log.borrow_mut() = words;
            Ret::default()
        });
        let queue = e.mem.alloc(0x10);
args![queue, 6u32, 9u32].to_vec()
}).goes_by_address(&[0x00d4_1ec0]).run().assert_same();
    }
}

mod support_93_allocates_the_agent_and_runs_the_constructor_in_order {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn install_allocator(e: &mut Engine, block: u32) -> std::rc::Rc<std::cell::RefCell<Vec<u32>>> {
        let sizes = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let seen = std::rc::Rc::clone(&sizes);
        e.map(block, 0x100);
        e.put_vtable(0x0900_0000, &[0, 0x0900_0100]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x0900_0000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(0x0900_0100, move |_, a| {
            seen.borrow_mut().push(a[1]);
            Ret {
                eax: block,
                ..Ret::default()
            }
        });
        sizes
    }
    fn sources_00d44280(e: &mut Engine) -> (u32, u32) {
        e.put_vtable(0x0900_0600, &[0, 0x0900_0620, 0x0900_0630]);
        e.register(0x0900_0620, |_, _| Ret::default());
        e.register(0x0900_0630, |_, _| Ret {
            eax: 0xffff_ffff,
            ..Ret::default()
        });
        let container = e.mem.alloc(8);
        e.mem.set_u32(container, 0x0900_0600);
        let mut sources = Vec::new();
        for (vtable, getter) in [(0x0900_0700, 0x0900_0710), (0x0900_0800, 0x0900_0810)] {
            e.put_vtable(vtable, &[0, 0, 0, 0, getter]);
            e.register_double(getter, move |_, _| Ret {
                eax: container,
                ..Ret::default()
            });
            let holder = e.mem.alloc(8);
            e.mem.set_u32(holder, vtable);
            let source = e.mem.alloc(0x10);
            e.mem.set_u32(source, holder);
            sources.push(source);
        }
        (sources[0], sources[1])
    }
    #[test]
    fn allocates_the_agent_and_runs_the_constructor_in_order() {
        Diff::new(entry!(0x00d4_4280, service_ops::support_93_allocates_the_agent_and_runs_the_constructor_in_order::allocates_the_agent_and_runs_the_constructor_in_order(u32, u32, u32, u32) -> u32)).goes_by_address(&[0x00c8_5750,0x00d4_40f0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let _sizes = install_allocator(e, 0x0800_0000);
        let (a, b) = sources_00d44280(e);

args![a, b, 0x33u32, 0x44u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn exchanges_the_first_two_words_and_stores_the_flipped_vtable() {
        Diff::new(entry!(0x00d4_42c0, service_ops::support_93_allocates_the_agent_and_runs_the_constructor_in_order::exchanges_the_first_two_words_and_stores_the_flipped_vtable(u32, u32, u32, u32) -> u32)).goes_by_address(&[0x00c8_5750,0x00d4_40f0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let _sizes = install_allocator(e, 0x0800_0000);
        let (a, b) = sources_00d44280(e);

args![a, b, 0x33u32, 0x44u32].to_vec()
}).run().assert_same();
    }
}

mod hkarraystreamwriter {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const GET_ALLOCATED_SIZE: u32 = 0x00d0_6f80;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEM_COPY: u32 = 0x00cb_1260;
    const MEM_SET: u32 = 0x00ec_61c0;
    const ALLOCATED_SIZE: u32 = 0x77;
    const ALLOCATE_SLOT: u32 = 0x0900_0021;
    const FREE_ARRAY_SLOT: u32 = 0x0900_0023;
    const FREE_BLOCK_SLOT: u32 = 0x0900_0022;
    type Log = Rc<RefCell<Vec<(u32, Words)>>>;
    fn counting_track(e: &mut Engine) -> u32 {
        track(
            e,
            8,
            5,
            &[(0..8).collect(), (8..16).collect(), (16..21).collect()],
            4,
        )
    }
    fn reader(e: &mut Engine, track: u32, position: u32, answer: &Rc<Cell<u8>>) -> u32 {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, IS_OK_SLOT);
        let object = stream(e, track, position);
        e.mem.set_u32(object, vtable);
        let answer = Rc::clone(answer);
        e.register_double(IS_OK_SLOT, move |e, a| {
            e.mem.set_u8(a[1], answer.get());
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
        object
    }
    fn regrow(e: &mut Engine, array: u32, capacity: u32, element: u32) {
        let old = e.mem.u32(array);
        let used = e.mem.u32(array + 4) * element;
        let fresh = e.mem.alloc(capacity * element);
        let kept = e.mem.bytes(old, used);
        e.mem.write(fresh, &kept);
        e.mem.set_u32(array, fresh);
        e.mem.set_u32(array + 8, capacity);
    }
    const IS_OK_SLOT: u32 = 0x0900_0025;
    type Words = Vec<u32>;
    fn stream(e: &mut Engine, target: u32, position: u32) -> u32 {
        let object = e.mem.alloc(0x14);
        e.mem.set_u32(object + 8, target);
        e.mem.set_u32(object + 0xc, position);
        object
    }
    fn track(e: &mut Engine, block_size: u32, fill: u32, blocks: &[Vec<u8>], capacity: u32) -> u32 {
        let t = e.mem.alloc(0x14);
        let array = e.mem.alloc(4 * capacity);
        for (index, contents) in blocks.iter().enumerate() {
            let block = e.mem.alloc(block_size);
            e.mem.write(block, contents);
            e.mem.set_u32(array + 4 * index as u32, block);
        }
        e.mem.set_u32(t, block_size);
        e.mem.set_u32(t + 4, fill);
        e.mem.set_u32(t + 8, array);
        e.mem.set_u32(t + 0xc, blocks.len() as u32);
        e.mem.set_u32(t + 0x10, capacity);
        t
    }
    fn block_of(e: &Engine, track: u32, index: u32) -> u32 {
        e.mem.u32(e.mem.u32(track + 8) + 4 * index)
    }
    #[test]
    fn memory_track_stream_reader_read() {
        Diff::new(entry!(0x00d4_6710, service_ops::hkarraystreamwriter::memory_track_stream_reader_read(Ptr, u32, i32) -> i32)).goes_by_address(&[0x00d4_6660]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let log: Log = Rc::default();
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_SLOT);
        e.mem.set_u32(vtable + 8, FREE_BLOCK_SLOT);
        e.mem.set_u32(vtable + 0x10, FREE_ARRAY_SLOT);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let l = Rc::clone(&log);
        e.register_double(ALLOCATE_SLOT, move |e, a| {
            l.borrow_mut().push((4, a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let l = Rc::clone(&log);
        e.register_double(FREE_BLOCK_SLOT, move |_, a| {
            l.borrow_mut().push((8, a[1..].to_vec()));
            Ret::default()
        });
        let l = Rc::clone(&log);
        e.register_double(FREE_ARRAY_SLOT, move |_, a| {
            l.borrow_mut().push((0x10, a[1..].to_vec()));
            Ret::default()
        });
        let l = Rc::clone(&log);
        e.register_double(MEM_COPY, move |e, a| {
            l.borrow_mut().push((MEM_COPY, a.to_vec()));
            let data = e.mem.bytes(a[1], a[2]);
            e.mem.write(a[0], &data);
            Ret::default()
        });
        let l = Rc::clone(&log);
        e.register_double(MEM_SET, move |e, a| {
            l.borrow_mut().push((MEM_SET, a.to_vec()));
            for offset in 0..a[2] {
                e.mem.set_u8(a[0] + offset, a[1] as u8);
            }
            Ret::default()
        });
        let l = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            l.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
            regrow(e, a[1], a[2], a[3]);
            Ret::default()
        });
        let l = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            l.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
            let doubled = (e.mem.u32(a[1] + 8) & CAPACITY_MASK) * 2;
            regrow(e, a[1], doubled, a[2]);
            Ret::default()
        });
        let l = Rc::clone(&log);
        e.register_double(GET_ALLOCATED_SIZE, move |_, a| {
            l.borrow_mut().push((GET_ALLOCATED_SIZE, a.to_vec()));
            Ret {
                eax: ALLOCATED_SIZE,
                ..Ret::default()
            }
        });
        let ( _log, _) = (log, allocator);
        let t = counting_track(e);
        let answer = Rc::new(Cell::new(1));
        let r = reader(e, t, 3, &answer);
        let dest = e.mem.alloc(32);
args![r, dest, 100i32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn memory_track_stream_writer_write() {
        Diff::new(entry!(0x00d4_68a0, service_ops::hkarraystreamwriter::memory_track_stream_writer_write(Ptr, u32, i32) -> i32)).goes_by_address(&[0x00d4_67c0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let log: Log = Rc::default();
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_SLOT);
        e.mem.set_u32(vtable + 8, FREE_BLOCK_SLOT);
        e.mem.set_u32(vtable + 0x10, FREE_ARRAY_SLOT);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let l = Rc::clone(&log);
        e.register_double(ALLOCATE_SLOT, move |e, a| {
            l.borrow_mut().push((4, a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let l = Rc::clone(&log);
        e.register_double(FREE_BLOCK_SLOT, move |_, a| {
            l.borrow_mut().push((8, a[1..].to_vec()));
            Ret::default()
        });
        let l = Rc::clone(&log);
        e.register_double(FREE_ARRAY_SLOT, move |_, a| {
            l.borrow_mut().push((0x10, a[1..].to_vec()));
            Ret::default()
        });
        let l = Rc::clone(&log);
        e.register_double(MEM_COPY, move |e, a| {
            l.borrow_mut().push((MEM_COPY, a.to_vec()));
            let data = e.mem.bytes(a[1], a[2]);
            e.mem.write(a[0], &data);
            Ret::default()
        });
        let l = Rc::clone(&log);
        e.register_double(MEM_SET, move |e, a| {
            l.borrow_mut().push((MEM_SET, a.to_vec()));
            for offset in 0..a[2] {
                e.mem.set_u8(a[0] + offset, a[1] as u8);
            }
            Ret::default()
        });
        let l = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            l.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
            regrow(e, a[1], a[2], a[3]);
            Ret::default()
        });
        let l = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            l.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
            let doubled = (e.mem.u32(a[1] + 8) & CAPACITY_MASK) * 2;
            regrow(e, a[1], doubled, a[2]);
            Ret::default()
        });
        let l = Rc::clone(&log);
        e.register_double(GET_ALLOCATED_SIZE, move |_, a| {
            l.borrow_mut().push((GET_ALLOCATED_SIZE, a.to_vec()));
            Ret {
                eax: ALLOCATED_SIZE,
                ..Ret::default()
            }
        });
        let ( _log, _) = (log, allocator);
        let t = track(e, 8, 5, &[vec![0; 8]], 2);
        let writer = stream(e, t, 0);
        let source = e.mem.alloc(8);
        e.mem.write(source, &[7, 8, 9]);
args![writer, source, 3i32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn memory_track_stream_writer_clear() {
        Diff::new(entry!(
            0x00d4_6b20,
            service_ops::hkarraystreamwriter::memory_track_stream_writer_clear(Ptr)
        ))
        .goes_by_address(&[0x00d4_69e0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log: Log = Rc::default();
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, ALLOCATE_SLOT);
            e.mem.set_u32(vtable + 8, FREE_BLOCK_SLOT);
            e.mem.set_u32(vtable + 0x10, FREE_ARRAY_SLOT);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(ALLOCATE_SLOT, move |e, a| {
                l.borrow_mut().push((4, a[1..].to_vec()));
                Ret {
                    eax: e.mem.alloc(a[1]),
                    ..Ret::default()
                }
            });
            let l = Rc::clone(&log);
            e.register_double(FREE_BLOCK_SLOT, move |_, a| {
                l.borrow_mut().push((8, a[1..].to_vec()));
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(FREE_ARRAY_SLOT, move |_, a| {
                l.borrow_mut().push((0x10, a[1..].to_vec()));
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(MEM_COPY, move |e, a| {
                l.borrow_mut().push((MEM_COPY, a.to_vec()));
                let data = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &data);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(MEM_SET, move |e, a| {
                l.borrow_mut().push((MEM_SET, a.to_vec()));
                for offset in 0..a[2] {
                    e.mem.set_u8(a[0] + offset, a[1] as u8);
                }
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                l.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                regrow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                l.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
                let doubled = (e.mem.u32(a[1] + 8) & CAPACITY_MASK) * 2;
                regrow(e, a[1], doubled, a[2]);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(GET_ALLOCATED_SIZE, move |_, a| {
                l.borrow_mut().push((GET_ALLOCATED_SIZE, a.to_vec()));
                Ret {
                    eax: ALLOCATED_SIZE,
                    ..Ret::default()
                }
            });
            let (_log, _) = (log, allocator);
            let t = track(e, 8, 2, &[vec![1; 8]], 1);
            let _block = block_of(e, t, 0);
            let writer = stream(e, t, 0);
            args![writer].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkbuiltintyperegistry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    const CLASS_NAME_REGISTRY: u32 = 0x0126_9b14;
    const REGISTER_LISTED_VTABLES: u32 = 0x00db_78a0;
    const TYPE_INFO_REGISTRY: u32 = 0x0126_9b18;
    const VTABLE_CLASS_REGISTRY: u32 = 0x0126_9b10;
    fn answer(e: &mut Engine, address: u32, value: u32) {
        e.register_double(address, move |_, _| Ret {
            eax: value,
            ..Ret::default()
        });
    }
    fn global_registries(e: &mut Engine) -> (u32, u32, u32) {
        let names = object_with(e, &[(0x1c, DOUBLE_A), (0x24, 0x0900_0a06)]);
        let type_infos = object_with(e, &[(0xc, DOUBLE_B)]);
        let vtables = object_with(e, &[(0xc, DOUBLE_C)]);
        e.mem.set_u32(CLASS_NAME_REGISTRY, names);
        e.mem.set_u32(TYPE_INFO_REGISTRY, type_infos);
        e.mem.set_u32(VTABLE_CLASS_REGISTRY, vtables);
        (names, type_infos, vtables)
    }
    const DOUBLE_A: u32 = 0x0900_0a01;
    const DOUBLE_B: u32 = 0x0900_0a02;
    const DOUBLE_C: u32 = 0x0900_0a03;
    fn object_with(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x80);
        for (offset, double) in slots {
            e.mem.set_u32(vtable + offset, *double);
            answer(e, *double, 0);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }
    const MAP_RESERVE: u32 = 0x00cb_1fe0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const REMOVE_REFERENCE: u32 = 0x00c9_03b0;
    const STRING_MAP_CONSTRUCT: u32 = 0x00d8_7790;
    const VTABLE_CLASS_NAMES: u32 = 0x010c_f804;
    const VTABLE_TYPE_INFOS: u32 = 0x010c_f7b0;
    const DOUBLE_ALLOCATE: u32 = 0x0900_0a05;
    fn router(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let allocator = object_with(e, slots);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        answer(e, MEMORY_ROUTER, router);
        allocator
    }
    #[test]
    fn construct() {
        Diff::new(entry!(0x00d4_78c0, service_ops::hkbuiltintyperegistry::construct(Ptr) -> Ptr))
            .goes_by_address(&[0x00d4_7860])
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                global_registries(e);
                answer(e, REGISTER_LISTED_VTABLES, 0);
                let this = e.mem.alloc(0x20);
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_default_builtin_type_registry_reinitialize() {
        Diff::new(entry!(
            0x00d4_7d70,
            service_ops::hkbuiltintyperegistry::hk_default_builtin_type_registry_reinitialize(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00d4_7860])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.mem.set_u32(CLASS_NAME_REGISTRY, 0xaaaa);
            e.mem.set_u32(TYPE_INFO_REGISTRY, 0xbbbb);
            e.mem.set_u32(VTABLE_CLASS_REGISTRY, 0xcccc);
            answer(e, REMOVE_REFERENCE, 0);
            answer(e, STRING_MAP_CONSTRUCT, 0);
            answer(e, MAP_RESERVE, 0);
            answer(e, REGISTER_LISTED_VTABLES, 0);

            let blocks: Vec<u32> = (0..3).map(|_| e.mem.alloc(0x40)).collect();
            let mut next = blocks.clone().into_iter();
            let allocator = router(e, &[]);
            let vtable = e.mem.u32(allocator);
            e.mem.set_u32(vtable + 4, DOUBLE_ALLOCATE);
            e.register_double(DOUBLE_ALLOCATE, move |_, _| Ret {
                eax: next.next().unwrap(),
                ..Ret::default()
            });
            e.mem.set_u32(VTABLE_CLASS_NAMES + 0x24, DOUBLE_A);
            e.mem.set_u32(VTABLE_TYPE_INFOS + 0xc, DOUBLE_B);
            answer(e, DOUBLE_A, 0);
            answer(e, DOUBLE_B, 0);
            let this: u32 = 0x1234_5678;
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_93_destructs_with_the_flag_word_zero {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const RELEASE_REFERENCE: u32 = 0x00c9_05b0;
    const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;
    fn array_rig(e: &mut Engine, capacity: u32) -> (u32, u32, u32) {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 8, 0x0900_0008);
        e.mem.set_u32(vtable + 0x10, 0x0900_0010);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(RELEASE_REFERENCE, |_, _| Ret::default());
        e.register(STRING_PTR_DESTRUCT, |_, _| Ret::default());
        e.register(0x0900_0008, |_, _| Ret::default());
        e.register(0x0900_0010, |_, _| Ret::default());
        let data = e.mem.alloc(0x40);
        e.mem.set_u32(data + 8, 0x1111);
        let array = e.mem.alloc(0x10);
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, 2);
        e.mem.set_u32(array + 8, capacity);
        (array, data, allocator)
    }
    #[test]
    fn destructs_with_the_flag_word_zero() {
        Diff::new(entry!(0x00d4_7fd0, service_ops::support_93_destructs_with_the_flag_word_zero::destructs_with_the_flag_word_zero(Ptr) -> Ptr)).goes_by_address(&[0x00d4_7fe0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (array, _, _) = array_rig(e, 4);

args![array].to_vec()
}).run().assert_same();
    }
}

mod hkserializeutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const APPLY_PATCHES: u32 = 0x00db_a0d0;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const CLASS_GET_DESCRIBED_VERSION: u32 = 0x00d4_7120;
    const CRT_MEMSET: u32 = 0x00ec_61c0;
    const CURRENT_CONTENTS_VERSION: u32 = 0x010c_f830;
    const CURRENT_VERSION: u32 = 0x00dc_0fb0;
    const DATA_CLASS_DESTRUCTOR: u32 = 0x00db_a660;
    const DATA_CLASS_GET_NAME: u32 = 0x00db_a680;
    const DATA_OBJECT_CONSTRUCTOR: u32 = 0x00db_a760;
    const DATA_OBJECT_COPY_CONSTRUCTOR: u32 = 0x00db_a780;
    const DATA_OBJECT_DESTRUCTOR: u32 = 0x00db_a7f0;
    const DATA_OBJECT_GET_CLASS: u32 = 0x00db_a850;
    const DATA_OBJECT_GET_HANDLE: u32 = 0x00db_a810;
    const DATA_OBJECT_IS_NULL: u32 = 0x00db_a980;
    const DICT_CONSTRUCTOR: u32 = 0x00dc_8030;
    const DICT_DESTRUCTOR: u32 = 0x00dc_8080;
    const DICT_GET_CONTENTS: u32 = 0x00dc_72a0;
    const ISTREAM_CONSTRUCTOR: u32 = 0x00dc_c6a0;
    const ISTREAM_DESTRUCTOR: u32 = 0x00dc_c160;
    const KEY_CLASS_VERSION: u32 = 0x010c_fa58;
    const KEY_CONTENTS_VERSION: u32 = 0x010c_fa48;
    const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1cb0;
    const MEMORY_COMPARE: u32 = 0x00cb_1290;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEMORY_SET: u32 = 0x00cb_1280;
    const MEM_UTIL_COPY: u32 = 0x00d2_caa0;
    const MEM_UTIL_SET: u32 = 0x00d2_cab0;
    const MESSAGE_STREAM_NOT_OK: u32 = 0x010c_fab8;
    const MESSAGE_STREAM_NULL: u32 = 0x010c_facc;
    const MESSAGE_UNABLE_TO_DETECT: u32 = 0x010c_fa94;
    const MESSAGE_WRONG_PLATFORM: u32 = 0x010c_f9d8;
    const NATIVE_PACKFILE_LOAD: u32 = 0x00dc_0cd0;
    const PATCH_MANAGER_GET_UID: u32 = 0x00db_7dd0;
    const PLATFORM_LAYOUT_RULES: u32 = 0x011b_7b88;
    const RECOMPUTE_PATCH_DEPENDENCIES: u32 = 0x00db_8670;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const STRING_BUF_CONSTRUCTOR: u32 = 0x00d6_1a50;
    const STRING_CHR: u32 = 0x00cb_1140;
    const STRING_COMPARE: u32 = 0x00cb_0fa0;
    const STRING_LEN: u32 = 0x00cb_10d0;
    const STRING_MAP_CONSTRUCTOR: u32 = 0x00d8_7790;
    const STRING_MAP_DESTRUCTOR: u32 = 0x00d8_77d0;
    const STRING_PTR_ASSIGN: u32 = 0x00cb_0c10;
    const STRING_PTR_CONSTRUCTOR: u32 = 0x00cb_0a60;
    const STRING_PTR_DESTRUCTOR: u32 = 0x00cb_0c00;
    const STRING_PTR_PRINTF: u32 = 0x00cb_0c70;
    const STRING_PTR_SET: u32 = 0x00cb_0c50;
    const STRING_STR: u32 = 0x00cb_1130;
    const STRING_TO_INT: u32 = 0x00cb_10f0;
    const TAGFILE_READER_CONSTRUCTOR: u32 = 0x00dc_5d30;
    const TAGFILE_READER_DETECT_FORMAT: u32 = 0x00dc_ca60;
    const TAGFILE_READER_LOAD: u32 = 0x00dc_5d50;
    const TAG_PACKFILE_OPEN: u32 = 0x010c_fa68;
    const TAG_PACKFILE_OPEN_CLOSE: u32 = 0x010c_fa74;
    const TAG_PACKFILE_OPEN_SPACE: u32 = 0x010c_fa84;
    const TO_OBJECT_WITH_REGISTRY: u32 = 0x00dc_32c0;
    const TO_RESOURCE_WITH_REGISTRY: u32 = 0x00dc_3300;
    const TYPE_INFO_REGISTRY_MERGE: u32 = 0x00d4_7970;
    const VERSION_3_0_0: u32 = 0x010c_fa28;
    const VERSION_3_1_0: u32 = 0x010c_fa3c;
    const VERSION_ERROR: u32 = 0x010c_fa34;
    const WORLD_CONSTRUCTOR: u32 = 0x00db_b360;
    const WORLD_DESTRUCTOR: u32 = 0x00db_b3f0;
    const WORLD_GET_CONTENTS: u32 = 0x00db_b620;
    const WORLD_SET_CLASS_REGISTRY: u32 = 0x00db_b490;
    const WORLD_SET_CONTENTS: u32 = 0x00db_b730;
    const WORLD_WRAP_OBJECT: u32 = 0x00db_b4f0;
    const EXTERNAL: &[u32] = &[
        MEMORY_ROUTER,
        STRING_PTR_CONSTRUCTOR,
        STRING_PTR_DESTRUCTOR,
        STRING_PTR_ASSIGN,
        STRING_PTR_SET,
        STRING_PTR_PRINTF,
        STRING_STR,
        STRING_LEN,
        STRING_CHR,
        STRING_COMPARE,
        MEMORY_COMPARE,
        MEMORY_SET,
        STRING_TO_INT,
        MEM_UTIL_SET,
        MEM_UTIL_COPY,
        CRT_MEMSET,
        STRING_BUF_CONSTRUCTOR,
        ARRAY_RESERVE,
        REMOVE_REFERENCE,
        STRING_MAP_CONSTRUCTOR,
        STRING_MAP_DESTRUCTOR,
        TYPE_INFO_REGISTRY_MERGE,
        CURRENT_VERSION,
        NATIVE_PACKFILE_LOAD,
        TAGFILE_READER_CONSTRUCTOR,
        TAGFILE_READER_LOAD,
        TAGFILE_READER_DETECT_FORMAT,
        WORLD_CONSTRUCTOR,
        WORLD_DESTRUCTOR,
        WORLD_SET_CONTENTS,
        WORLD_GET_CONTENTS,
        WORLD_SET_CLASS_REGISTRY,
        WORLD_WRAP_OBJECT,
        DICT_CONSTRUCTOR,
        DICT_DESTRUCTOR,
        DICT_GET_CONTENTS,
        DATA_OBJECT_CONSTRUCTOR,
        DATA_OBJECT_COPY_CONSTRUCTOR,
        DATA_OBJECT_DESTRUCTOR,
        DATA_OBJECT_IS_NULL,
        DATA_OBJECT_GET_CLASS,
        DATA_OBJECT_GET_HANDLE,
        DATA_CLASS_DESTRUCTOR,
        DATA_CLASS_GET_NAME,
        TO_OBJECT_WITH_REGISTRY,
        TO_RESOURCE_WITH_REGISTRY,
        CLASS_GET_DESCRIBED_VERSION,
        RECOMPUTE_PATCH_DEPENDENCIES,
        PATCH_MANAGER_GET_UID,
        APPLY_PATCHES,
        MAP_GET_WITH_DEFAULT,
        ISTREAM_CONSTRUCTOR,
        ISTREAM_DESTRUCTOR,
    ];
    const STRINGS: &[(u32, &str)] = &[
        (VERSION_3_0_0, "Havok-3.0.0"),
        (VERSION_3_1_0, "Havok-3.1.0"),
        (VERSION_ERROR, "error"),
        (KEY_CLASS_VERSION, "classversion"),
        (KEY_CONTENTS_VERSION, "contentsversion"),
        (TAG_PACKFILE_OPEN, "<hkpackfile"),
        (TAG_PACKFILE_OPEN_SPACE, "<hkpackfile "),
        (TAG_PACKFILE_OPEN_CLOSE, "<hkpackfile>"),
        (CURRENT_CONTENTS_VERSION, "Havok-7.1.0-r1"),
        (
            MESSAGE_UNABLE_TO_DETECT,
            "Unable to detect format from stream",
        ),
        (MESSAGE_STREAM_NOT_OK, "Stream is not ok"),
        (MESSAGE_STREAM_NULL, "Stream pointer is null"),
        (MESSAGE_WRONG_PLATFORM, "Wrong platform for packfile"),
    ];
    fn clear_word(e: &mut Engine, a: &[u32]) -> Ret {
        e.mem.set_u32(a[0], 0);
        answer(a[0])
    }
    fn mem_cmp(e: &mut Engine, a: &[u32]) -> Ret {
        let (x, y) = (e.mem.bytes(a[0], a[2]), e.mem.bytes(a[1], a[2]));
        answer(u32::from(x != y))
    }
    fn mem_copy(e: &mut Engine, a: &[u32]) -> Ret {
        let bytes = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0], &bytes);
        answer(a[0])
    }
    fn mem_set(e: &mut Engine, a: &[u32]) -> Ret {
        e.mem.write(a[0], &vec![a[1] as u8; a[2] as usize]);
        answer(a[0])
    }
    fn store_first_word(e: &mut Engine, a: &[u32]) -> Ret {
        e.mem.set_u32(a[0], a[1]);
        answer(a[0])
    }
    fn str_chr(e: &mut Engine, a: &[u32]) -> Ret {
        let text = e.mem.cstr(a[0]);
        let at = text.iter().position(|c| u32::from(*c) == a[1]);
        answer(at.map_or(0, |i| a[0] + i as u32))
    }
    fn str_cmp(e: &mut Engine, a: &[u32]) -> Ret {
        answer(u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])))
    }
    fn str_len(e: &mut Engine, a: &[u32]) -> Ret {
        answer(e.mem.cstr(a[0]).len() as u32)
    }
    fn str_str(e: &mut Engine, a: &[u32]) -> Ret {
        let haystack = e.mem.cstr(a[0]);
        let needle = e.mem.cstr(a[1]);
        let at = haystack
            .windows(needle.len())
            .position(|window| window == needle.as_slice());
        answer(at.map_or(0, |i| a[0] + i as u32))
    }
    fn string_ptr_assign(e: &mut Engine, a: &[u32]) -> Ret {
        if a[1] == 0 {
            e.mem.set_u32(a[0], 0);
        } else {
            let text = e.mem.cstr(a[1]);
            let copy = e.mem.alloc(text.len() as u32 + 1);
            e.mem.set_cstr(copy, &text);
            e.mem.set_u32(a[0], copy | 1);
        }
        Ret::default()
    }
    fn string_ptr_set(e: &mut Engine, a: &[u32]) -> Ret {
        let text = e.mem.bytes(a[1], a[2]);
        let copy = e.mem.alloc(a[2] + 1);
        e.mem.set_cstr(copy, &text);
        e.mem.set_u32(a[0], copy | 1);
        Ret::default()
    }
    fn text(e: &mut Engine, s: &str) -> u32 {
        let at = e.mem.alloc(s.len() as u32 + 1);
        e.mem.set_cstr(at, s.as_bytes());
        at
    }
    fn to_int(e: &mut Engine, a: &[u32]) -> Ret {
        let text = String::from_utf8(e.mem.cstr(a[0])).unwrap();
        answer(text.trim().parse::<i32>().map_or(a[1], |n| n as u32))
    }
    fn zero(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }
    fn answer(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    fn stream(e: &mut Engine, data: &[u8], ok: bool, seekable: bool) -> u32 {
        let state = Rc::new(RefCell::new(StreamState {
            data: data.to_vec(),
            position: 0,
            ok,
            seekable,
        }));
        let slots: [u32; 7] = [0xc, 0x10, 0x1c, 0x20, 0x24, 0x28, 0x2c];
        let table: Vec<(u32, u32)> = slots.iter().map(|s| (*s, STREAM_SLOTS + s)).collect();
        let object = object_with_slots(e, &table);
        let s = Rc::clone(&state);
        e.register_double(STREAM_SLOTS + 0xc, move |e, a| {
            e.mem.set_u8(a[1], u8::from(s.borrow().ok));
            answer(a[1])
        });
        let s = Rc::clone(&state);
        e.register_double(STREAM_SLOTS + 0x10, move |e, a| {
            let mut st = s.borrow_mut();
            let count = (a[2] as usize).min(st.data.len() - st.position);
            let chunk = st.data[st.position..st.position + count].to_vec();
            e.mem.write(a[1], &chunk);
            st.position += count;
            answer(count as u32)
        });
        e.register(STREAM_SLOTS + 0x1c, zero);
        let s = Rc::clone(&state);
        e.register_double(STREAM_SLOTS + 0x20, move |_, _| {
            s.borrow_mut().position = 0;
            Ret::default()
        });
        let s = Rc::clone(&state);
        e.register_double(STREAM_SLOTS + 0x24, move |e, a| {
            e.mem.set_u8(a[1], u8::from(s.borrow().seekable));
            answer(a[1])
        });
        let s = Rc::clone(&state);
        e.register_double(STREAM_SLOTS + 0x28, move |_, a| {
            let mut st = s.borrow_mut();
            st.position = if a[2] == 2 {
                st.data.len()
            } else {
                a[1] as usize
            };
            Ret::default()
        });
        let s = Rc::clone(&state);
        e.register_double(STREAM_SLOTS + 0x2c, move |_, _| {
            answer(s.borrow().position as u32)
        });
        object
    }
    const STREAM_SLOTS: u32 = 0x0a00_0000;
    struct StreamState {
        data: Vec<u8>,
        position: usize,
        ok: bool,
        seekable: bool,
    }
    fn object_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for (slot, target) in slots {
            e.mem.set_u32(vtable + slot, *target);
        }
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object, vtable);
        object
    }
    const TAGFILE_WRITER_SAVE_SLOT: u32 = TAGFILE_WRITER_VTABLE + 0xc;
    const TAGFILE_WRITER_VTABLE: u32 = 0x010c_f9c8;
    const SAVE_DOUBLE: u32 = 0x0a50_0000;
    const DEPRECATED_LOADER_SINGLETON: u32 = 0x0126_9b74;
    const PATCH_MANAGER_SINGLETON: u32 = 0x0126_9b70;
    const REGISTRIES_SINGLETON: u32 = 0x0126_8b08;
    fn header(e: &mut Engine, format: u32, version: Option<&str>, rules: [u8; 4]) -> u32 {
        let record = e.mem.alloc(0xc);
        e.mem.set_u32(record, format);
        if let Some(version) = version {
            let at = text(e, version);
            e.mem.set_u32(record + 4, at);
        }
        e.mem.write(record + 8, &rules);
        record
    }
    fn install_router(e: &mut Engine) -> Frees {
        let frees: Frees = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&frees);
        e.register_double(ALLOCATOR_FREE, move |_, a| {
            log.borrow_mut().push([a[1], a[2]]);
            Ret::default()
        });
        let allocator = object_with_slots(e, &[(0x10, ALLOCATOR_FREE)]);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0xc, allocator);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| answer(router));
        frees
    }
    fn install_singletons(e: &mut Engine) -> u32 {
        let class_registry = object_with_slots(e, &[(0x10, CLASS_REGISTRY_LOOKUP)]);
        e.register_double(CLASS_REGISTRY_LOOKUP, |_, _| answer(0));
        e.register(REGISTRIES_SLOTS + 0xc, |_, _| answer(0x7001));
        e.register_double(REGISTRIES_SLOTS + 0x10, move |_, _| answer(class_registry));
        let registries = object_with_slots(
            e,
            &[
                (0xc, REGISTRIES_SLOTS + 0xc),
                (0x10, REGISTRIES_SLOTS + 0x10),
            ],
        );
        e.mem.set_u32(REGISTRIES_SINGLETON, registries);
        for slot in [0x10, 0x14, 0x18] {
            e.register_double(DEPRECATED_SLOTS + slot, move |_, _| answer(0xd000 + slot));
        }
        let deprecated = object_with_slots(
            e,
            &[
                (0x10, DEPRECATED_SLOTS + 0x10),
                (0x14, DEPRECATED_SLOTS + 0x14),
                (0x18, DEPRECATED_SLOTS + 0x18),
            ],
        );
        e.mem.set_u32(DEPRECATED_LOADER_SINGLETON, deprecated);
        e.mem.set_u32(PATCH_MANAGER_SINGLETON, 0x7002);
        class_registry
    }
    fn next_frame(e: &mut Engine, size: u32) -> u32 {
        e.next_stack_local(size)
    }
    const ALLOCATOR_FREE: u32 = 0x0a60_0010;
    const CLASS_REGISTRY_LOOKUP: u32 = 0x0a40_0010;
    const DEPRECATED_SLOTS: u32 = 0x0a30_0000;
    type Frees = Rc<RefCell<Vec<[u32; 2]>>>;
    const REGISTRIES_SLOTS: u32 = 0x0a20_0000;
    fn registry_knowing(e: &mut Engine, known: &'static [(u32, u32)]) -> u32 {
        e.register_double(CLASS_REGISTRY_LOOKUP, move |_, a| {
            answer(known.iter().find(|k| k.0 == a[1]).map_or(0, |k| k.1))
        });
        e.register(CLASS_GET_DESCRIBED_VERSION, |_, a| answer(a[0] - 0x1000));
        object_with_slots(e, &[(0x10, CLASS_REGISTRY_LOOKUP)])
    }
    fn world_with_classes(e: &mut Engine, classes: &[(u32, u32)]) -> u32 {
        for (i, (name, version)) in classes.iter().enumerate() {
            let base = CLASS_OBJECT_SLOTS + 0x100 * i as u32;
            let (name, version) = (*name, *version);
            e.register_double(base + 8, move |_, _| answer(name));
            e.register_double(base + 0xc, move |_, _| answer(version));
        }
        let objects: Vec<u32> = (0..classes.len() as u32)
            .map(|i| {
                let base = CLASS_OBJECT_SLOTS + 0x100 * i;
                object_with_slots(e, &[(8, base + 8), (0xc, base + 0xc)])
            })
            .collect();
        let count = objects.len() as u32;
        e.register_double(WORLD_SLOTS + 0x20, move |e, a| {
            let data = e.mem.alloc(4 * count.max(1));
            for (i, object) in objects.iter().enumerate() {
                e.mem.set_u32(data + 4 * i as u32, *object);
            }
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 4, count);
            e.mem.set_u32(a[1] + 8, 4);
            Ret::default()
        });
        object_with_slots(e, &[(0x20, WORLD_SLOTS + 0x20)])
    }
    const CLASS_OBJECT_SLOTS: u32 = 0x0aa0_0000;
    const WORLD_SLOTS: u32 = 0x0a90_0000;
    #[test]
    fn find_text_value() {
        Diff::new(entry!(0x00d4_8440, service_ops::hkserializeutil::find_text_value(u32, u32, u32) -> u32)).goes_by_address(&[0x00cb_10d0,0x00d4_8420]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x010c_f000, 0x1000);
        e.map(0x011b_7000, 0x1000);
        e.map(0x0126_8000, 0x2000);
        for address in EXTERNAL {
            e.register(*address, zero);
        }
        e.register(STRING_STR, str_str);
        e.register(STRING_LEN, str_len);
        e.register(STRING_CHR, str_chr);
        e.register(STRING_COMPARE, str_cmp);
        e.register(MEMORY_COMPARE, mem_cmp);
        e.register(MEMORY_SET, mem_set);
        e.register(MEM_UTIL_SET, mem_set);
        e.register(CRT_MEMSET, mem_set);
        e.register(MEM_UTIL_COPY, mem_copy);
        e.register(STRING_TO_INT, to_int);
        e.register(STRING_PTR_CONSTRUCTOR, clear_word);
        e.register(STRING_PTR_ASSIGN, string_ptr_assign);
        e.register(STRING_PTR_SET, string_ptr_set);
        e.register(STRING_BUF_CONSTRUCTOR, store_first_word);
        for (address, text) in STRINGS {
            e.mem.set_cstr(*address, text.as_bytes());
        }
        e.mem.write(PLATFORM_LAYOUT_RULES, &[1, 2, 3, 4]);

        let needle = text(e, "key");
        let destination = e.mem.alloc(4);
        let ok = text(e, "<a key  =  \"value\" other=\"x\">");

args![ok, needle, destination].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_serialize_util_save_tagfile() {
        Diff::new(entry!(0x00d4_85a0, service_ops::hkserializeutil::hk_serialize_util_save_tagfile(u32, u32, u32, u32, u32) -> u32)).goes_by_address(&[0x00db_b730,0x00db_b620,0x00d4_8560,0x00db_a7f0,0x00db_b3f0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x010c_f000, 0x1000);
        e.map(0x011b_7000, 0x1000);
        e.map(0x0126_8000, 0x2000);
        for address in EXTERNAL {
            e.register(*address, zero);
        }
        e.register(STRING_STR, str_str);
        e.register(STRING_LEN, str_len);
        e.register(STRING_CHR, str_chr);
        e.register(STRING_COMPARE, str_cmp);
        e.register(MEMORY_COMPARE, mem_cmp);
        e.register(MEMORY_SET, mem_set);
        e.register(MEM_UTIL_SET, mem_set);
        e.register(CRT_MEMSET, mem_set);
        e.register(MEM_UTIL_COPY, mem_copy);
        e.register(STRING_TO_INT, to_int);
        e.register(STRING_PTR_CONSTRUCTOR, clear_word);
        e.register(STRING_PTR_ASSIGN, string_ptr_assign);
        e.register(STRING_PTR_SET, string_ptr_set);
        e.register(STRING_BUF_CONSTRUCTOR, store_first_word);
        for (address, text) in STRINGS {
            e.mem.set_cstr(*address, text.as_bytes());
        }
        e.mem.write(PLATFORM_LAYOUT_RULES, &[1, 2, 3, 4]);

        e.mem.set_u32(TAGFILE_WRITER_SAVE_SLOT, SAVE_DOUBLE);
        let seen: Rc<RefCell<Vec<[u32; 6]>>> = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&seen);
        e.register_double(SAVE_DOUBLE, move |e, a| {
            let listener = a[3];
            log.borrow_mut().push([
                a[1],
                a[2],
                e.mem.u32(listener),
                e.mem.u32(listener + 8),
                e.mem.u32(listener + 0xc),
                u32::from(e.mem.u16(listener + 6)),
            ]);
            answer(0x5a5a)
        });
        e.register(WORLD_GET_CONTENTS, |e, a| {
            e.mem.set_u32(a[1], 0xc0de);
            answer(a[1])
        });

args![0x1111u32, 0x2222u32, 0x3333u32, 0x4444u32, 0x5555u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn load_packfile() {
        Diff::new(entry!(0x00d4_8760, service_ops::hkserializeutil::load_packfile(u32, u32, u32, u32) -> u32)).goes_by_address(&[0x00dc_0fb0,0x00d4_9350,0x00d4_8680,0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x010c_f000, 0x1000);
        e.map(0x011b_7000, 0x1000);
        e.map(0x0126_8000, 0x2000);
        for address in EXTERNAL {
            e.register(*address, zero);
        }
        e.register(STRING_STR, str_str);
        e.register(STRING_LEN, str_len);
        e.register(STRING_CHR, str_chr);
        e.register(STRING_COMPARE, str_cmp);
        e.register(MEMORY_COMPARE, mem_cmp);
        e.register(MEMORY_SET, mem_set);
        e.register(MEM_UTIL_SET, mem_set);
        e.register(CRT_MEMSET, mem_set);
        e.register(MEM_UTIL_COPY, mem_copy);
        e.register(STRING_TO_INT, to_int);
        e.register(STRING_PTR_CONSTRUCTOR, clear_word);
        e.register(STRING_PTR_ASSIGN, string_ptr_assign);
        e.register(STRING_PTR_SET, string_ptr_set);
        e.register(STRING_BUF_CONSTRUCTOR, store_first_word);
        for (address, text) in STRINGS {
            e.mem.set_cstr(*address, text.as_bytes());
        }
        e.mem.write(PLATFORM_LAYOUT_RULES, &[1, 2, 3, 4]);

        install_singletons(e);
        let _frees = install_router(e);
        e.register_double(ARRAY_RESERVE, |e, a| {
            let data = e.mem.alloc(a[2]);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
        let current = text(e, "Havok-7.1.0-r1");
        e.register_double(CURRENT_VERSION, move |_, _| answer(current));
        e.register(NATIVE_PACKFILE_LOAD, |_, a| answer(a[0] ^ a[1] ^ a[2]));
        let record = header(e, 2, Some("Havok-7.1.0-r1"), [1, 2, 3, 4]);
        let source = stream(e, &[9; 64], true, true);


        let frame = next_frame(e, 0x18);
        let _flag_frame = e.with_stack(0x18, |e, outer| {
            assert_eq!(outer.addr(), frame);
            e.next_stack_local(8)
        });
args![0xe000u32, record, source, 0x7001u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn load_binary_tagfile_into_world() {
        Diff::new(entry!(0x00d4_8a90, service_ops::hkserializeutil::load_binary_tagfile_into_world(u32, u32, u32, u32) -> u32)).goes_by_address(&[0x00dc_5d30,0x00db_a7f0,0x00d4_8950]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x010c_f000, 0x1000);
        e.map(0x011b_7000, 0x1000);
        e.map(0x0126_8000, 0x2000);
        for address in EXTERNAL {
            e.register(*address, zero);
        }
        e.register(STRING_STR, str_str);
        e.register(STRING_LEN, str_len);
        e.register(STRING_CHR, str_chr);
        e.register(STRING_COMPARE, str_cmp);
        e.register(MEMORY_COMPARE, mem_cmp);
        e.register(MEMORY_SET, mem_set);
        e.register(MEM_UTIL_SET, mem_set);
        e.register(CRT_MEMSET, mem_set);
        e.register(MEM_UTIL_COPY, mem_copy);
        e.register(STRING_TO_INT, to_int);
        e.register(STRING_PTR_CONSTRUCTOR, clear_word);
        e.register(STRING_PTR_ASSIGN, string_ptr_assign);
        e.register(STRING_PTR_SET, string_ptr_set);
        e.register(STRING_BUF_CONSTRUCTOR, store_first_word);
        for (address, text) in STRINGS {
            e.mem.set_cstr(*address, text.as_bytes());
        }
        e.mem.write(PLATFORM_LAYOUT_RULES, &[1, 2, 3, 4]);

        install_router(e);
        e.register(APPLY_PATCHES, |_, a| answer(a[1] + a[2]));
        let world = world_with_classes(e, &[]);
        let registry = registry_knowing(e, &[]);
        e.mem.set_u32(PATCH_MANAGER_SINGLETON, 0x7002);
        let source = stream(e, &[], true, true);
        let err = e.mem.alloc(8);

        let _frame = next_frame(e, 0xc);
args![world, err, registry, source].to_vec()
}).run().assert_same();
    }
}

mod hkpangulardashpotaction {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    const BINARY_ACTION_CONSTRUCT: u32 = 0x00cf_4d80;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn clone_setup(e: &mut Engine, block: u32) -> (u32, u32, u32) {
        e.register_double(BINARY_ACTION_CONSTRUCT, |_, _| Ret::default());
        e.register_double(ALLOCATE_DOUBLE, move |_, _| Ret {
            eax: block,
            ..Ret::default()
        });
        let table = e.mem.alloc(0x20);
        e.mem.set_u32(table + 4, ALLOCATE_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, table);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let source = e.mem.alloc(0x40);
        e.mem.set_u32(source + 0x10, 77);
        set_floats(e, source + 0x20, &[0.1, 0.2, 0.3, 0.4]);
        e.mem.set_u32(source + 0x30, 0x7fa0_0001);
        e.mem.set_f32(source + 0x34, 0.5);
        let array = e.mem.alloc(8);
        e.mem.set_u32(array, 0x1111);
        e.mem.set_u32(array + 4, 0x2222);
        let bodies = e.mem.alloc(8);
        e.mem.set_u32(bodies, array);
        e.mem.set_u32(bodies + 4, 2);
        let other = e.mem.alloc(8);
        (source, bodies, other)
    }
    const ALLOCATE_DOUBLE: u32 = 0x0900_0010;
    fn set_floats(e: &mut Engine, addr: u32, values: &[f32]) {
        for (i, value) in values.iter().enumerate() {
            e.mem.set_f32(addr + 4 * i as u32, *value);
        }
    }
    #[test]
    fn hkp_angular_dashpot_action_clone() {
        Diff::new(entry!(0x00d4_dc30, service_ops::hkpangulardashpotaction::hkp_angular_dashpot_action_clone(Ptr, u32, u32) -> Ptr)).goes_by_address(&[0x00c8_5750,0x00d4_dbe0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);


        let block = e.mem.alloc(0x40);
        let (source, bodies, other) = clone_setup(e, block);
args![source, bodies, other].to_vec()
}).run().assert_same();
    }
}

mod hkpprismaticconstraintdata {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const DEFAULT_LOWER_LIMIT: u32 = 0x0104_e148;
    const DEFAULT_UPPER_LIMIT: u32 = 0x0104_da48;
    const GET_CONSTRAINT_INFO_UTIL: u32 = 0x00d2_1a60;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const SET_TRANSFORMED_INVERSE_POS: u32 = 0x00c7_f690;
    pub(crate) const HALF_F32: u32 = 0x0101_6248;
    pub(crate) const THREE_F32: u32 = 0x0101_7718;
    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;
    #[test]
    fn prismatic_constructor() {
        Diff::new(entry!(0x00d4_fe80, service_ops::hkpprismaticconstraintdata::prismatic_constructor(Ptr) -> Ptr)).goes_by_address(&[0x00d4_ff60]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        for page in [0x0101_1000, 0x0101_6000, 0x0101_7000] {
            e.map(page, 0x1000);
        }
        e.map(0x0104_d000, 0x2000);
        e.mem.set_f32(ZERO_F32, 0.0);
        e.mem.set_f32(THREE_F32, 3.0);
        e.mem.set_f32(HALF_F32, 0.5);
        for address in [
            ADD_REFERENCE,
            REMOVE_REFERENCE,
            GET_CONSTRAINT_INFO_UTIL,
            SET_TRANSFORMED_INVERSE_POS,
        ] {
            e.register(address, |_, _| Ret::default());
        }


        e.mem.set_u32(DEFAULT_LOWER_LIMIT, 0xff7f_ffee);
        e.mem.set_u32(DEFAULT_UPPER_LIMIT, 0x7f7f_ffee);
        let data = e.mem.alloc(0xe0);
        for offset in (0..0xe0).step_by(4) {
            e.mem.set_u32(data + offset, 0xcccc_cccc);
        }
args![data].to_vec()
}).run().assert_same();
    }
}

mod hkpgenericconstraintdata {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const EPSILON: u32 = 0x0104_da4c;
    const HALF: u32 = 0x0101_6248;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MINUS_PI: u32 = 0x0101_ff58;
    const ONE: u32 = 0x0101_2070;
    const PI: u32 = 0x0101_ff40;
    const RELEASE_OBJECT: u32 = 0x00c9_05b0;
    const SIGN_MASK: u32 = 0x010c_44d0;
    const TABLE_A: u32 = 0x011b_5a90;
    const TWO_PI: u32 = 0x0101_ff48;
    fn new_log() -> Log {
        Rc::default()
    }
    fn put_words(e: &mut Engine, address: u32, values: &[u32]) {
        for (n, value) in values.iter().enumerate() {
            e.mem.set_u32(address + 4 * n as u32, *value);
        }
    }
    fn router(e: &mut Engine) -> Log {
        let log = new_log();
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x10, FREE_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        watch(e, &log, FREE_DOUBLE, 0);
        log
    }
    fn watch(e: &mut Engine, log: &Log, address: u32, words: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |e, a| {
            let block = (0..words).map(|n| e.mem.u32(a[0] + 4 * n)).collect();
            log.borrow_mut().push(Call {
                address,
                args: a.to_vec(),
                block,
            });
            Ret::default()
        });
    }
    #[allow(dead_code)] // The fixture records callback arguments and allocated objects for both runs.
    struct Call {
        address: u32,
        args: Vec<u32>,
        block: Vec<u32>,
    }
    const FREE_DOUBLE: u32 = 0x0900_0031;
    type Log = Rc<RefCell<Vec<Call>>>;
    #[test]
    fn releases_the_objects_and_empties_the_member() {
        Diff::new(entry!(
            0x00d5_0c50,
            service_ops::hkpgenericconstraintdata::releases_the_objects_and_empties_the_member(Ptr)
        ))
        .goes_by_address(&[0x00d5_1620])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.mem.set_f32(HALF, 0.5);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f32(EPSILON, 1.192_092_9e-7);
            put_words(e, SIGN_MASK, &[0x8000_0000; 4]);
            e.mem.set_u64(PI, 0x4009_21fb_6000_0000);
            e.mem.set_u64(TWO_PI, 0x4019_21fb_6000_0000);
            e.mem.set_u64(MINUS_PI, 0xc009_21fb_6000_0000_u64);
            e.mem.set_f64(ONE, 1.0);
            e.mem.set_u32(TABLE_A + 4, 1);
            e.mem.set_u32(TABLE_A + 8, 2);

            let _frees = router(e);
            let log = new_log();
            watch(e, &log, RELEASE_OBJECT, 0);
            let this = e.mem.alloc(0x60);
            let list = e.mem.alloc(8);
            put_words(e, list, &[0xa1, 0xa2]);

            put_words(e, this + 0x4c, &[list, 2, 0x8000_0002]);
            put_words(e, this + 0x18 + 0x1c, &[0x3000, 1, 2]);

            e.mem.set_u32(this + 0x30, 0x8000_0000);
            e.mem.set_u32(this + 0x48, 0x8000_0000);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpextendedmeshshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const DEGENERACY_TOLERANCE: u32 = 0x011b_2e90;
    const IS_DEGENERATE: u32 = 0x00ce_b8d0;
    const LANE_MASK: u32 = 0x010c_4c10;
    const TRIANGLE_RADIUS: u32 = 0x011b_153c;
    fn new_shape(e: &mut Engine, triangle_subparts: u32) -> u32 {
        let shape = e.mem.alloc(0x100);
        e.mem.set_u32(shape + 0xb0, 8);
        e.mem.set_u32(shape + 0xb8, triangle_subparts);
        put(
            e,
            shape + 0x80,
            &[0x3f80_0000, 0x4000_0000, 0x4040_0000, 0x3f80_0000],
        );
        e.mem.set_u8(shape + 0xd8, 3);
        e.mem.set_u32(shape + 0xdc, 0xf1f1);
        e.mem.set_u32(shape + 0xe4, 0x3dcc_cccd);
        shape
    }
    fn put(e: &mut Engine, address: u32, words: &[u32]) {
        for (i, word) in words.iter().enumerate() {
            e.mem.set_u32(address + 4 * i as u32, *word);
        }
    }
    fn triangle_subpart(e: &mut Engine, subpart: u32, vertices: u32, indices: (u32, u32, u8, u8)) {
        let (base, stride, index_type, mask) = indices;
        e.mem.set_u32(subpart + 0x18, vertices);
        e.mem.set_u32(subpart + 0x1c, 12);
        e.mem.set_u32(subpart + 0x40, base);
        e.mem.set_u32(subpart + 0x44, stride);
        e.mem.set_u8(subpart + 0x48, index_type);
        e.mem.set_u8(subpart + 0x49, mask);
    }
    fn vertices(e: &mut Engine) -> u32 {
        let vertices = e.mem.alloc(0x60);
        for i in 0..8u32 {
            for lane in 0..3 {
                e.mem
                    .set_f32(vertices + 12 * i + 4 * lane, (i + 10 * lane) as f32);
            }
        }
        vertices
    }
    const ABS_MASK: u32 = 0x0101_7d10;
    const ARRAY_UTIL_RESERVE: u32 = 0x00c9_08c0;
    const EMPTY_BOX_FILL: u32 = 0x0104_da48;
    const HALF_FACTORS: u32 = 0x010c_71d0;
    const IDENTITY_QUATERNION: u32 = 0x010c_71b0;
    const INITIAL_HALF_EXTENTS: u32 = 0x0104_e148;
    const INITIAL_SCALING: u32 = 0x0101_2068;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const SET_TRANSFORM: u32 = 0x00cb_2d90;
    const SHAPES_SUBPART_COPY: u32 = 0x00d4_ad60;
    const SIGN_MASK: u32 = 0x010c_44d0;
    const TOLERANCE: u32 = 0x0101_7d00;
    type Vec4 = [f32; 4];
    fn store_vec(e: &mut Engine, address: u32, vector: Vec4) {
        for (lane, value) in vector.into_iter().enumerate() {
            e.mem.set_f32(address + 4 * lane as u32, value);
        }
    }
    fn box_child(e: &mut Engine, low: Vec4, high: Vec4) -> u32 {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x1c, BOX_DOUBLE);
        let child = e.mem.alloc(0x20);
        e.mem.set_u32(child, vtable);
        store_vec(e, child + 0x10, low);
        store_vec(e, vtable + 0x20, high);
        child
    }
    fn box_double(e: &mut Engine, log: &CallLog) {
        let log = Rc::clone(log);
        e.register_double(BOX_DOUBLE, move |e, a| {
            log.borrow_mut().push((BOX_DOUBLE, a.to_vec()));
            let vtable = e.mem.u32(a[0]);
            for lane in 0..4 {
                let low = e.mem.u32(a[0] + 0x10 + 4 * lane);
                e.mem.set_u32(a[3] + 4 * lane, low);
                let high = e.mem.u32(vtable + 0x20 + 4 * lane);
                e.mem.set_u32(a[3] + 0x10 + 4 * lane, high);
            }
            Ret::default()
        });
    }
    fn new_log() -> CallLog {
        Rc::new(RefCell::new(Vec::new()))
    }
    fn reserve_double(e: &mut Engine, log: &CallLog) {
        let log = Rc::clone(log);
        e.register_double(ARRAY_UTIL_RESERVE, move |e, a| {
            log.borrow_mut().push((ARRAY_UTIL_RESERVE, a.to_vec()));
            let (array, capacity, element) = (a[1], a[2], a[3]);
            let old = e.mem.u32(array);
            let size = e.mem.u32(array + 4);
            let block = e.mem.alloc(capacity * element);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(block + byte, value);
            }
            e.mem.set_u32(array, block);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
    }
    fn router(e: &mut Engine, log: &CallLog) -> u32 {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, SIZED_ALLOC_DOUBLE);
        e.mem.set_u32(vtable + 0x10, FREE_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sink = Rc::clone(log);
        e.register_double(SIZED_ALLOC_DOUBLE, move |e, a| {
            let wanted = e.mem.u32(a[1]);
            sink.borrow_mut().push((SIZED_ALLOC_DOUBLE, vec![wanted]));
            e.mem.set_u32(a[1], wanted + 4);
            Ret {
                eax: e.mem.alloc(wanted + 4),
                ..Ret::default()
            }
        });
        record(e, log, FREE_DOUBLE, 0);
        allocator
    }
    fn shape_list(e: &mut Engine, children: &[u32]) -> u32 {
        let list = e.mem.alloc(4 * children.len() as u32 + 4);
        for (index, child) in children.iter().enumerate() {
            e.mem.set_u32(list + 4 * index as u32, *child);
        }
        list
    }
    const BOX_DOUBLE: u32 = 0x0900_0520;
    type CallLog = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    const FREE_DOUBLE: u32 = 0x0900_0510;
    const SIZED_ALLOC_DOUBLE: u32 = 0x0900_0500;
    fn record(e: &mut Engine, log: &CallLog, address: u32, result: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: result,
                ..Ret::default()
            }
        });
    }
    #[test]
    fn get_num_child_shapes_in_triangles_subpart() {
        Diff::new(entry!(0x00d5_6160, service_ops::hkpextendedmeshshape::get_num_child_shapes_in_triangles_subpart(Ptr, u32, u32) -> i32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_u32(TRIANGLE_RADIUS, 0x3d4c_cccd);
        e.mem.set_u32(DEGENERACY_TOLERANCE, 0x33d6_bf95);
        for (lane, word) in [!0u32, !0, !0, 0].into_iter().enumerate() {
            e.mem.set_u32(LANE_MASK + 4 * lane as u32, word);
        }

        let shape = new_shape(e, 2);
        let vertices = vertices(e);
        let subparts = e.mem.alloc(0xc0);
        e.mem.set_u32(shape + 0xb4, subparts);
        let indices = e.mem.alloc(0x10);
        put(e, indices, &[0x0102_0100, 0x0000_0302]);
        triangle_subpart(e, subparts + 0x60, vertices, (indices, 3, 1, 0));
        e.mem.set_u32(subparts + 0x60 + 0x14, 2);
        let flag = e.mem.alloc(4);
        let answers = RefCell::new(vec![true, false].into_iter());
        e.register_double(IS_DEGENERATE, move |e, _| {
            let answer = answers
                .borrow_mut()
                .next()
                .expect("unexpected isDegenerate");
            e.mem.set_u8(flag, u8::from(answer));
            Ret {
                eax: flag,
                ..Ret::default()
            }
        });
args![shape, subparts + 0x60, 1u32].to_vec()
}).goes_by_address(&[0x00d5_5ce0]).run().assert_same();
    }

    #[test]
    fn adds_a_convex_subpart_and_grows_the_box() {
        Diff::new(entry!(0x00d5_6900, service_ops::hkpextendedmeshshape::adds_a_convex_subpart_and_grows_the_box(Ptr, u32) -> i32)).goes_by_address(&[0x00d5_6880,0x00d4_ad60,0x00d5_58b0,0x00d5_5520]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_u32(TRIANGLE_RADIUS, 0x3d4c_cccd);
        e.mem.set_u32(DEGENERACY_TOLERANCE, 0x33d6_bf95);
        for (lane, word) in [!0u32, !0, !0, 0].into_iter().enumerate() {
            e.mem.set_u32(LANE_MASK + 4 * lane as u32, word);
        }

        e.mem.set_f32(EMPTY_BOX_FILL, 1.0e30);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            e.mem.set_f32(HALF_FACTORS + 4 * lane, 0.5);
            e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
        }
        e.mem.set_f32(TOLERANCE, 0.001);
        store_vec(e, IDENTITY_QUATERNION, [0.0, 0.0, 0.0, 1.0]);
        e.mem.set_f32(INITIAL_SCALING, 1.0);
        e.mem.set_f32(INITIAL_HALF_EXTENTS, 0.25);

        let log = new_log();
        router(e, &log);
        reserve_double(e, &log);
        box_double(e, &log);
        e.register_double(SET_TRANSFORM, |_, _| Ret::default());
        e.register_double(SHAPES_SUBPART_COPY, |e, a| {
            for byte in 0..0x40 {
                let value = e.mem.u8(a[1] + byte);
                e.mem.set_u8(a[0] + byte, value);
            }
            Ret::default()
        });
        let shape = new_shape(e, 0);
        e.mem.set_u32(shape + 0xe0, 7);
        let child = box_child(e, [-2.0, -1.0, -1.0, 0.0], [3.0, 1.0, 1.0, 0.0]);
        let source = e.mem.alloc(0x40);
        let list = shape_list(e, &[child]);
        e.mem.set_u32(source + 0x14, list);
        e.mem.set_u32(source + 0x18, 1);
args![shape, source].to_vec()
}).run().assert_same();
    }
}

mod hkpcylindershape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{service_ops, HAVOK};
    const EPSILON: u32 = 0x0104_da4c;
    const EXTENT_LIMIT_DOUBLE: u32 = 0x010d_0f68;
    const FOUR_DOUBLE: u32 = 0x0101_db80;
    const HALF: u32 = 0x0101_6248;
    const HALF_DOUBLE: u32 = 0x0101_1588;
    const ID_ANGLE_SCALE: u32 = 0x011b_5be4;
    const INDEX_BIAS: u32 = 0x0103_c7c8;
    const INDEX_OFFSET: u32 = 0x011b_5be8;
    const INDEX_SLOPE: u32 = 0x011b_5be0;
    const LANE_MASK: u32 = 0x010c_bfc0;
    const LARGE_DISTANCE: u32 = 0x0104_da48;
    const MINUS_ONE: u32 = 0x0101_2054;
    const ONES: u32 = 0x010e_c7f0;
    const ROOT_HALF_DOUBLE: u32 = 0x010d_0f10;
    const SEARCH_LIMIT: u32 = 0x0105_6528;
    const SEARCH_STEP: u32 = 0x0101_6408;
    const THREE: u32 = 0x0101_7718;
    const TINY_LENGTH_SQUARED: u32 = 0x010c_b428;
    const ZERO: u32 = 0x0101_1d78;
    #[test]
    fn loaded_object_constructor_only_settles_the_constant_when_asked() {
        Diff::new(entry!(0x00d5_7b20, service_ops::hkpcylindershape::loaded_object_constructor_only_settles_the_constant_when_asked(Ptr, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        e.set_global(HALF, 0.5f32);
        e.set_global(ZERO, 0.0f32);
        e.set_global(THREE, 3.0f32);
        e.set_global(MINUS_ONE, -1.0f32);
        e.set_global(EPSILON, f32::from_bits(0x3400_0000));
        e.set_global(LARGE_DISTANCE, f32::from_bits(0x7f7f_ffee));
        e.set_global(TINY_LENGTH_SQUARED, f32::from_bits(0x2880_0000));
        e.set_global(INDEX_SLOPE, f32::from_bits(0x402b_fe8d));
        e.set_global(ID_ANGLE_SCALE, f32::from_bits(0x3ebe_8495));
        e.set_global(INDEX_OFFSET, -1.0f32);
        e.set_global(INDEX_BIAS, f64::from_bits(0x3fa9_9999_a000_0000));
        e.set_global(HALF_DOUBLE, 0.5f64);
        e.set_global(FOUR_DOUBLE, 4.0f64);
        e.set_global(ROOT_HALF_DOUBLE, f64::from_bits(0x3fe6_a09e_6000_0000));
        e.set_global(EXTENT_LIMIT_DOUBLE, f64::from_bits(0x3ff0_28f5_c000_0000));
        for lane in 0..4 {
            e.mem.set_f32(ONES + 4 * lane, 1.0);
            e.mem
                .set_u32(LANE_MASK + 4 * lane, if lane < 3 { 0xffff_ffff } else { 0 });
        }

        e.set_global(SEARCH_STEP, f64::from(0.01f32));
        e.set_global(SEARCH_LIMIT, 1.1f32);
        let this = e.mem.alloc(0x60);
args![this, 0u32].to_vec()
}).run().assert_same();
    }
}

mod hkpconvexverticesshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const BEST_INITIAL_SOURCE: u32 = 0x0104_e148;
    const CALC_AABB: u32 = 0x00cb_eaf0;
    const HALF: u32 = 0x0101_6248;
    const HALF_VECTOR: u32 = 0x010c_71d0;
    const LANE_NUMBERS: u32 = 0x010d_9fe0;
    const LANE_STEP: u32 = 0x010d_0fa0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MINUS_ONE: u32 = 0x0101_2054;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const SET_ROTATED_DIR: u32 = 0x00c7_f700;
    const SIGN_MASK: u32 = 0x010c_44d0;
    const THREE: u32 = 0x0101_7718;
    const ZERO: u32 = 0x0101_1d78;
    fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    type Vec4 = [f32; 4];
    fn services(e: &mut Engine) -> (u32, Events) {
        let events = Events::default();
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, 0x0900_000c);
        e.mem.set_u32(vtable + 0x10, 0x0900_0010);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
        let sink = Rc::clone(&events);
        e.register_double(0x0900_000c, move |e, a| {
            let size = e.mem.u32(a[1]);
            sink.borrow_mut().push(("alloc", vec![size]));
            e.mem.set_u32(a[1], size + 16);
            ret(e.mem.alloc(size + 16))
        });
        let sink = Rc::clone(&events);
        e.register_double(0x0900_0010, move |_, a| {
            sink.borrow_mut().push(("free", a[1..].to_vec()));
            Ret::default()
        });
        let sink = Rc::clone(&events);
        e.register_double(REMOVE_REFERENCE, move |_, a| {
            sink.borrow_mut().push(("release", a.to_vec()));
            Ret::default()
        });
        let sink = Rc::clone(&events);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            sink.borrow_mut().push(("reserve", a[1..].to_vec()));
            let data = e.mem.alloc(a[2] * a[3]);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
        let sink = Rc::clone(&events);
        e.register_double(CALC_AABB, move |e, a| {
            sink.borrow_mut().push(("aabb", a.to_vec()));
            store_vec(e, a[3], [-1.0, -2.0, -3.0, -4.0]);
            store_vec(e, a[3] + 0x10, [3.0, 2.0, 1.0, 0.0]);
            Ret::default()
        });
        let sink = Rc::clone(&events);
        e.register_double(SET_ROTATED_DIR, move |e, a| {
            sink.borrow_mut().push(("rotate", a.to_vec()));
            let rows: Vec<f32> = (0..12).map(|word| e.mem.f32(a[1] + 4 * word)).collect();
            let source = load_vec(e, a[2]);
            let rotated = std::array::from_fn(|lane| {
                source[1] * rows[4 + lane] + source[0] * rows[lane] + source[2] * rows[8 + lane]
            });
            store_vec(e, a[0], rotated);
            Ret::default()
        });
        store_vec(e, HALF_VECTOR, [0.5; 4]);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }
        (router, events)
    }
    fn vertex_block(e: &mut Engine, count: u32) -> u32 {
        let source = e.mem.alloc(20 * count + 4);
        for index in 0..count {
            let at = source + 20 * index;
            e.mem.set_f32(at, index as f32);
            e.mem.set_f32(at + 4, index as f32 + 0.5);
            e.mem.set_f32(at + 8, -(index as f32));
        }
        e.mem.set_u32(source, 0x7f80_0001);
        source
    }
    type Events = Rc<RefCell<Vec<(&'static str, Vec<u32>)>>>;
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    const AABB_CENTRE: u32 = 0x30;
    const NUM_VERTICES: u32 = 0x4c;
    const RADIUS: u32 = 0x10;
    const ROTATED_VERTICES: u32 = 0x40;
    const ROTATED_VERTICES_SIZE: u32 = 0x44;
    fn hull(e: &mut Engine) -> Ptr {
        let this = e.mem.alloc(0x70);
        let data = e.mem.alloc(0x60);
        store_vec(e, data, [0.0, 1.0, 0.0, 0.0]);
        store_vec(e, data + 0x10, [0.0, 0.0, 1.0, 0.0]);
        store_vec(e, data + 0x20, [0.0, 0.0, 0.0, 1.0]);
        store_vec(e, data + 0x30, [2.0, -1.0, 0.0, 0.0]);
        store_vec(e, data + 0x40, [3.0, -2.0, 0.0, 0.0]);
        store_vec(e, data + 0x50, [4.0, -3.0, 0.0, 0.0]);
        e.mem.set_u32(this + ROTATED_VERTICES, data);
        e.mem.set_u32(this + ROTATED_VERTICES_SIZE, 2);
        e.mem.set_u32(this + NUM_VERTICES, 6);
        e.mem.set_f32(this + RADIUS, 0.25);
        store_vec(e, this + AABB_CENTRE, [1.0, 2.0, 3.0, 4.0]);
        Ptr::new(this)
    }
    #[test]
    fn hkp_convex_vertices_shape_ctor() {
        Diff::new(entry!(0x00d5_9bd0, service_ops::hkpconvexverticesshape::hkp_convex_vertices_shape_ctor(Ptr, Ptr, Ptr, f32) -> Ptr)).goes_by_address(&[0x00c8_5750,0x00d5_9900]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        e.set_global(HALF, 0.5f32);
        e.set_global(ZERO, 0.0f32);
        e.set_global(THREE, 3.0f32);
        e.set_global(MINUS_ONE, -1.0f32);
        e.set_global(BEST_INITIAL_SOURCE, f32::from_bits(0xff7f_ffee));
        store_vec(e, LANE_NUMBERS, [0.5, 1.5, 2.5, 3.5]);
        store_vec(e, LANE_STEP, [4.0; 4]);

        let (_, _events) = services(e);
        let this = e.mem.alloc(0x70);
        let source = vertex_block(e, 2);
        let strided = e.mem.alloc(0xc);
        e.mem.set_u32(strided, source);
        e.mem.set_u32(strided + 4, 2);
        e.mem.set_u32(strided + 8, 20);
        let plane_data = e.mem.alloc(0x20);
        store_vec(e, plane_data, [1.0, 0.0, 0.0, 5.0]);
        store_vec(e, plane_data + 0x10, [0.0, 1.0, 0.0, 6.0]);
        let planes = e.mem.alloc(0xc);
        e.mem.set_u32(planes, plane_data);
        e.mem.set_u32(planes + 4, 2);
args![this, strided, planes, 0.5f32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_convex_vertices_shape_transform_vertices_and_plane_equations() {
        Diff::new(entry!(0x00d5_9cc0, service_ops::hkpconvexverticesshape::hkp_convex_vertices_shape_transform_vertices_and_plane_equations(Ptr, Ptr))).goes_by_address(&[0x00c8_5750,0x00d5_9200,0x00d5_9900,0x00c7_f700]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{




        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        e.set_global(HALF, 0.5f32);
        e.set_global(ZERO, 0.0f32);
        e.set_global(THREE, 3.0f32);
        e.set_global(MINUS_ONE, -1.0f32);
        e.set_global(BEST_INITIAL_SOURCE, f32::from_bits(0xff7f_ffee));
        store_vec(e, LANE_NUMBERS, [0.5, 1.5, 2.5, 3.5]);
        store_vec(e, LANE_STEP, [4.0; 4]);

        let (router, _events) = services(e);
        let this = hull(e).addr();
        e.mem.set_u32(this + NUM_VERTICES, 0);
        let table = e.mem.alloc(0x40);
        e.mem.set_u32(table + 0x2c, 0x0900_002c);
        e.mem.set_u32(this, table);
        e.register_double(0x0900_002c, move |_, _| ret(0));
        let base = e.mem.alloc(0x400) + 0x100;
        e.mem.set_u32(router, base);
        store_vec(e, base - 0x10, [1.0, 0.0, 0.0, 0.0]);
        let planes = e.mem.alloc(0x20);
        store_vec(e, planes, [1.0, 0.0, 0.0, 5.0]);
        e.mem.set_u32(this + 0x54, planes);
        e.mem.set_u32(this + 0x58, 1);
        e.mem.set_u32(this + 0x5c, 0x8000_0001);
        let matrix = e.mem.alloc(0x40);
        store_vec(e, matrix, [0.0, 1.0, 0.0, 0.0]);
        store_vec(e, matrix + 0x10, [-1.0, 0.0, 0.0, 0.0]);
        store_vec(e, matrix + 0x20, [0.0, 0.0, 1.0, 0.0]);
        store_vec(e, matrix + 0x30, [1.0, 2.0, 3.0, 1.0]);
args![this, matrix].to_vec()
}).run().assert_same();
    }
}

mod hkgeometryutility {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BUILD_CONFIG_CONSTRUCTOR: u32 = 0x00d7_4d40;
    const BUILD_INDICES_FLOAT: u32 = 0x0106_ea1c;
    const CONVEX_HULL_BUILD: u32 = 0x00d7_7200;
    const CONVEX_HULL_CONSTRUCTOR: u32 = 0x00d7_6ca0;
    const CONVEX_HULL_DESTRUCTOR: u32 = 0x00d7_6940;
    const CONVEX_HULL_GENERATE_GEOMETRY: u32 = 0x00d7_6410;
    const CONVEX_VERTICES_FROM_PLANES: u32 = 0x00dd_6270;
    const HALF_AS_DOUBLE: u32 = 0x0101_1588;
    const HALF_FLOAT: u32 = 0x0101_6248;
    const MEMORY_ROUTER_GETTER_UTILITY: u32 = 0x00c8_5750;
    const ONE_AS_DOUBLE: u32 = 0x0101_2070;
    const ONE_FLOAT_UTILITY: u32 = 0x0101_2068;
    const SIGN_MASK: u32 = 0x010c_44d0;
    const START_MAXIMUM: u32 = 0x010d_1010;
    const START_MINIMUM: u32 = 0x010d_1014;
    #[test]
    fn hk_geometry_utility_create_geometry_from_plane_equations() {
        Diff::new(entry!(0x00d5_c110, service_ops::hkgeometryutility::hk_geometry_utility_create_geometry_from_plane_equations(u32, u32))).goes_by_address(&[0x00dd_6270,0x00d5_a5e0,0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        for page in [
            0x0101_1000,
            0x0101_2000,
            0x0101_6000,
            0x0106_e000,
            0x010c_4000,
            0x010d_1000,
        ] {
            e.map(page, 0x1000);
        }
        e.mem.set_f32(HALF_FLOAT, 0.5);
        e.mem.set_f32(ONE_FLOAT_UTILITY, 1.0);
        e.mem.set_f64(HALF_AS_DOUBLE, 0.5);
        e.mem.set_f64(ONE_AS_DOUBLE, 1.0);
        e.mem.set_f32(BUILD_INDICES_FLOAT, 0.75);
        e.mem.set_f32(START_MINIMUM, 1e30);
        e.mem.set_f32(START_MAXIMUM, -1e30);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }

        e.put_vtable(0x4400_7000, &[0, 0, 0, 0, 0x4400_7001]);
        let frees: Rc<RefCell<Vec<Vec<u32>>>> = Rc::default();
        let sink = Rc::clone(&frees);
        e.register_double(0x4400_7001, move |_, a| {
            sink.borrow_mut().push(a[1..].to_vec());
            Ret::default()
        });
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x4400_7000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER_GETTER_UTILITY, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });

        e.register(CONVEX_VERTICES_FROM_PLANES, |e, a| {
            let data = e.mem.alloc(32);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 4, 2);
            e.mem.set_u32(a[1] + 8, 2);
            Ret::default()
        });
        let strided: Rc<RefCell<Vec<u32>>> = Rc::default();
        let sink = Rc::clone(&strided);
        e.register_double(CONVEX_HULL_BUILD, move |e, a| {
            sink.borrow_mut()
                .extend([e.mem.u32(a[1]), e.mem.u32(a[1] + 4), e.mem.u32(a[1] + 8)]);
            Ret::default()
        });
        for address in [
            CONVEX_HULL_CONSTRUCTOR,
            BUILD_CONFIG_CONSTRUCTOR,
            CONVEX_HULL_GENERATE_GEOMETRY,
            CONVEX_HULL_DESTRUCTOR,
        ] {
            e.register(address, |_, _| Ret::default());
        }
        let geometry = e.mem.alloc(0x20);
        e.mem.set_u32(geometry + 4, 7);
        e.mem.set_u32(geometry + 0x10, 9);
args![0x6000u32, geometry].to_vec()
}).run().assert_same();
    }
}

mod support_94_constructs_and_collects_the_bounds {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn router(e: &mut Engine) -> u32 {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x10, 0x0900_0131);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(0x0900_0131, |_, _| Ret::default());
        allocator
    }
    #[test]
    fn constructs_and_collects_the_bounds() {
        Diff::new(entry!(0x00d5_e750, service_ops::support_94_constructs_and_collects_the_bounds::constructs_and_collects_the_bounds(Ptr, u32, i32) -> Ptr)).goes_by_address(&[0x00d5_e6e0,0x00d5_e210]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        router(e);
        e.register(0x00d5_e210, |_, _| Ret::default());
        let object = e.mem.alloc(0x20);
        e.mem.set_f32(object + 0x10, 4.5);
        let source = e.mem.alloc(8);
        e.mem.set_u32(source, object);
        let this = e.mem.alloc(0x60);
        for word in 0..0x18 {
            e.mem.set_u32(this + word * 4, 0xffff_ffff);
        }

args![this, source, 0u32].to_vec()
}).run().assert_same();
    }
}

mod hkleakdetectallocator {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const EMPTY: u32 = 0xffff_ffff;
    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
    const GET_CALL_STACK: u32 = 0x00da_2b50;
    const GET_CURRENT_PROCESS: u32 = 0x00fd_f110;
    const GET_STACK_TRACE: u32 = 0x00da_2b20;
    const HK_SNPRINTF: u32 = 0x00cb_0f60;
    const INSERT_CALL_STACK: u32 = 0x00da_2bd0;
    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
    const MAP_INSERT: u32 = 0x00d5_f480;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEM_COPY: u32 = 0x00d2_caa0;
    const MEM_SET: u32 = 0x00d2_cab0;
    const SNAPSHOT_CLEAR: u32 = 0x00dd_6ec0;
    const STRING_MEM_COPY: u32 = 0x00cb_1260;
    const UNKNOWN_NAME: u32 = 0x010d_4e08;
    const WIN_MAIN: u32 = 0x010d_4e00;
    const CHILD_ALLOC: u32 = 0x0900_7001;
    const CHILD_FREE: u32 = 0x0900_7002;
    const CHILD_SIZE: u32 = 0x0900_7004;
    const CHILD_STATS: u32 = 0x0900_7003;
    const CHILD_VTABLE: u32 = 0x0128_6000;
    const COUNT_CELL: u32 = 0x0127_0804;
    const ERROR_FUNCTION: u32 = 0x0900_7007;
    const FIRST_SIZE: u32 = 0x0900_7005;
    const FIRST_VTABLE: u32 = 0x0128_6100;
    const ROUTER_CELL: u32 = 0x0127_0800;
    const SECOND_ALLOC: u32 = 0x0900_7006;
    const SECOND_VTABLE: u32 = 0x0128_6200;
    type Texts = Rc<RefCell<Vec<(String, u32)>>>;
    fn allocator(e: &mut Engine, with_tracer: bool) -> (u32, u32) {
        let object = e.mem.alloc(0x50);
        let child = e.mem.alloc(8);
        e.mem.set_u32(child, CHILD_VTABLE);
        let map = new_map(e);
        if with_tracer {
            e.mem.set_u32(object + 4, 0x1234);
        }
        e.mem.set_u32(object + 0x30, child);
        e.mem.set_u32(object + 0x34, 0x5678);
        e.mem.set_u32(object + 0x38, ERROR_FUNCTION);
        e.mem.set_u32(object + 0x3c, 0x9abc);
        e.mem.set_u32(object + 0x40, map);
        (object, map)
    }
    fn noop(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }
    fn put_entry(e: &mut Engine, map: u32, key: u32, entry: u32, size: u32, flag: u32) {
        let slots = e.mem.u32(map);
        let mask = e.mem.u32(map + 8);
        let mut slot = (key >> 4).wrapping_mul(0x9e37_79b1) & mask;
        while e.mem.u32(slots + 16 * slot) != EMPTY {
            slot = (slot + 1) & mask;
        }
        let at = slots + 16 * slot;
        e.mem.set_u32(at, key);
        e.mem.set_u32(at + 4, entry);
        e.mem.set_u32(at + 8, size);
        e.mem.set_u32(at + 0xc, flag);
        let count = e.mem.u32(map + 4);
        e.mem.set_u32(map + 4, count + 1);
    }
    fn new_map(e: &mut Engine) -> u32 {
        let map = e.mem.alloc(0xc);
        let slots = e.mem.alloc(8 * 16);
        for slot in 0..8 {
            e.mem.set_u32(slots + 16 * slot, EMPTY);
        }
        e.mem.set_u32(map, slots);
        e.mem.set_u32(map + 8, 7);
        map
    }
    #[test]
    fn hk_leak_detect_allocator_danger() {
        Diff::new(entry!(
            0x00d5_edc0,
            service_ops::hkleakdetectallocator::hk_leak_detect_allocator_danger(Ptr, u32, u32, Ptr)
        ))
        .goes_by_address(&[0x00da_2b50, 0x00da_2990])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0127_0000, 0x1000);
            e.map(0x0126_9000, 0x1000);
            e.map(0x010d_1000, 0x1000);
            e.map(0x010d_4000, 0x2000);
            e.mem.set_cstr(WIN_MAIN, b"WinMain");
            e.mem.set_cstr(UNKNOWN_NAME, b"(unknown)");
            e.put_vtable(
                CHILD_VTABLE,
                &[
                    0,
                    CHILD_ALLOC,
                    CHILD_FREE,
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                    CHILD_STATS,
                    CHILD_SIZE,
                ],
            );
            e.put_vtable(FIRST_VTABLE, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, FIRST_SIZE]);
            e.put_vtable(SECOND_VTABLE, &[0, SECOND_ALLOC]);
            let first = e.mem.alloc(8);
            e.mem.set_u32(first, FIRST_VTABLE);
            let second = e.mem.alloc(8);
            e.mem.set_u32(second, SECOND_VTABLE);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, first);
            e.mem.set_u32(router + 0x14, second);
            e.mem.set_u32(ROUTER_CELL, router);
            e.register(MEMORY_ROUTER, |e, _| e.mem.u32(ROUTER_CELL).into_ret());
            e.register(CHILD_ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(CHILD_FREE, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            e.register(CHILD_STATS, |_, _| 0x5151u32.into_ret());
            e.register(CHILD_SIZE, |_, a| (a[2] + 0x10).into_ret());
            e.register(FIRST_SIZE, noop);
            e.register(SECOND_ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
            for address in [
                ENTER_CRITICAL_SECTION,
                LEAVE_CRITICAL_SECTION,
                SNAPSHOT_CLEAR,
                HK_SNPRINTF,
            ] {
                e.register(address, noop);
            }
            e.register(GET_CURRENT_PROCESS, |_, _| 0x4242u32.into_ret());
            e.register(MEM_SET, |e, a| {
                let bytes = vec![a[1] as u8; a[2] as usize];
                e.mem.write(a[0], &bytes);
                Ret::default()
            });
            for address in [MEM_COPY, STRING_MEM_COPY] {
                e.register(address, |e, a| {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                    Ret::default()
                });
            }
            e.register(GET_STACK_TRACE, |e, a| {
                for (i, word) in [0x31u32, 0x32, 0x33].into_iter().enumerate() {
                    e.mem.set_u32(a[1] + 4 * i as u32, word);
                }
                3u32.into_ret()
            });
            e.register(INSERT_CALL_STACK, |_, _| 0x77u32.into_ret());
            e.register(GET_CALL_STACK, |e, a| {
                let count = e.mem.u32(COUNT_CELL).min(a[3]);
                for i in 0..count {
                    e.mem.set_u32(a[2] + 4 * i, 0xa1 + i);
                }
                count.into_ret()
            });
            e.register(MAP_INSERT, |e, a| {
                put_entry(e, a[0], a[2], a[3], a[4], a[5]);
                Ret::default()
            });
            let texts: Texts = Rc::default();
            let log = Rc::clone(&texts);
            e.register_double(ERROR_FUNCTION, move |e, a| {
                let text = String::from_utf8_lossy(&e.mem.cstr(a[0])).into_owned();
                log.borrow_mut().push((text, a[1]));
                Ret::default()
            });

            let _ = texts;
            let (object, _) = allocator(e, true);
            e.mem.set_u32(COUNT_CELL, 0);
            let record = e.mem.alloc(12);
            e.mem.set_u32(record, 0x77);
            e.mem.set_u32(record + 4, 0x40);
            let message = e.mem.alloc(16);
            e.mem.set_cstr(message, b"msg");
            args![object, message, 0x2222u32, record].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkfreelistallocator {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
    const FREE_LIST_CLEAR: u32 = 0x00dd_7200;
    const LARGE_BLOCK_QUIT: u32 = 0x00dd_7fc0;
    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
    fn list_at(e: &mut Engine, allocator: u32, index: u32, list: u32) {
        e.mem.set_u32(allocator + 0x190 + 4 * index, list);
    }
    fn list_block(e: &mut Engine) -> u32 {
        e.mem.alloc(0x80)
    }
    fn zeroed_allocator(e: &mut Engine) -> u32 {
        e.mem.alloc(0xaa8)
    }
    const CRITICAL_SECTION_CONSTRUCTOR: u32 = 0x00cf_6da0;
    const FREE_LIST_CONSTRUCTOR: u32 = 0x00dd_7650;
    const FREE_LIST_DEFAULT_CONSTRUCTOR: u32 = 0x00dd_7110;
    const LARGE_BLOCK_ALLOCATOR_CONSTRUCTOR: u32 = 0x00dd_8d40;
    fn allocator_object(e: &mut Engine) -> u32 {
        let object = e.mem.alloc(SIZE + 0x20);
        e.mem.write(object, &vec![0xcd; SIZE as usize]);
        object
    }
    const SIZE: u32 = 0xaa0;
    #[test]
    fn hk_free_list_allocator_quit() {
        Diff::new(entry!(
            0x00d5_ff50,
            service_ops::hkfreelistallocator::hk_free_list_allocator_quit(Ptr)
        ))
        .goes_by_address(&[0x00d5_fc70, 0x00dd_7fc0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(ENTER_CRITICAL_SECTION, |_, _| Ret::default());
            e.register(LEAVE_CRITICAL_SECTION, |_, _| Ret::default());

            e.register(FREE_LIST_CLEAR, |_, _| Ret::default());
            e.register(LARGE_BLOCK_QUIT, |_, _| Ret::default());
            let allocator = zeroed_allocator(e);
            let (first, second) = (list_block(e), list_block(e));
            for (i, list) in [first, second, first, 0, second].into_iter().enumerate() {
                list_at(e, allocator, i as u32, list);
            }
            e.mem.set_u32(allocator + 0x234, 5);

            args![allocator].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_free_list_allocator_hk_free_list_allocator() {
        Diff::new(entry!(0x00d6_0270, service_ops::hkfreelistallocator::hk_free_list_allocator_hk_free_list_allocator(Ptr, u32) -> Ptr)).goes_by_address(&[0x00cf_6da0,0x00dd_8d40,0x00dd_7110,0x00d5_fb70,0x00d6_0020]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.register(CRITICAL_SECTION_CONSTRUCTOR, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        e.register(LARGE_BLOCK_ALLOCATOR_CONSTRUCTOR, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        e.register(FREE_LIST_DEFAULT_CONSTRUCTOR, |e, a| {
            e.mem.set_u32(a[0] + 4, 0);
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        e.register(ENTER_CRITICAL_SECTION, |_, _| Ret::default());
        e.register(LEAVE_CRITICAL_SECTION, |_, _| Ret::default());


        e.register(FREE_LIST_CONSTRUCTOR, |e, a| {
            e.mem.set_u32(a[0] + 4, a[0]);
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        e.register(FREE_LIST_CLEAR, |_, _| Ret::default());

        let object = allocator_object(e);

args![object, 0x7000u32].to_vec()
}).run().assert_same();
    }
}

mod hkserverprocesshandler {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const FREE: u32 = 0x0040_1030;
    const IARCHIVE_IS_OK: u32 = 0x00dd_90e0;
    const IARCHIVE_READ_ARRAY_GENERIC: u32 = 0x00dd_8fe0;
    const INPUT_OBJECT_CONSTRUCTOR: u32 = 0x00dd_abe0;
    const MAP_CLEANUP: u32 = 0x00a2_9680;
    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
    const MAP_RESERVE: u32 = 0x00cb_1fe0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const OARCHIVE_IS_OK: u32 = 0x00d6_07e0;
    const OARCHIVE_WRITE_16: u32 = 0x00d6_0920;
    const OARCHIVE_WRITE_32: u32 = 0x00d6_0940;
    const OARCHIVE_WRITE_BYTE: u32 = 0x00d6_05d0;
    const OARCHIVE_WRITE_RAW: u32 = 0x00d6_07b0;
    const OUTPUT_OBJECT_CONSTRUCTOR: u32 = 0x00dd_a6e0;
    const REGISTRY_MAKE_PROCESS: u32 = 0x00dd_92f0;
    const ROUTER_CONSUME_COMMANDS: u32 = 0x00dd_9660;
    const ROUTER_OBJECT_CONSTRUCTOR: u32 = 0x00dd_9cc0;
    const ROUTER_REGISTER: u32 = 0x00dd_9600;
    const ROUTER_UNREGISTER: u32 = 0x00dd_95b0;
    const STRING_LEN: u32 = 0x00cb_10d0;
    const EXTERNAL: &[u32] = &[
        MEMORY_ROUTER,
        OARCHIVE_WRITE_32,
        OARCHIVE_WRITE_16,
        OARCHIVE_WRITE_RAW,
        OARCHIVE_WRITE_BYTE,
        OARCHIVE_IS_OK,
        IARCHIVE_READ_ARRAY_GENERIC,
        IARCHIVE_IS_OK,
        STRING_LEN,
        FREE,
        MAP_CLEAR_AND_DEALLOCATE,
        MAP_CLEANUP,
        MAP_RESERVE,
        ROUTER_REGISTER,
        ROUTER_UNREGISTER,
        ROUTER_CONSUME_COMMANDS,
        REGISTRY_MAKE_PROCESS,
        ARRAY_RESERVE_MORE,
        INPUT_OBJECT_CONSTRUCTOR,
        OUTPUT_OBJECT_CONSTRUCTOR,
        ROUTER_OBJECT_CONSTRUCTOR,
    ];
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn handler_with_processes(e: &mut Engine, ids: &[u32], log: &Log) -> u32 {
        let this = e.mem.alloc(0x60);
        let data = e.mem.alloc(4 * ids.len().max(1) as u32);
        for (i, id) in ids.iter().enumerate() {
            let p = process(e, *id, log);
            e.mem.set_u32(data + 4 * i as u32, p);
        }
        e.mem.set_u32(this + 0x38, data);
        e.mem.set_u32(this + 0x3c, ids.len() as u32);
        e.mem.set_u32(this + 0x40, 8);
        this
    }
    fn process(e: &mut Engine, id: u32, log: &Log) -> u32 {
        let base = 0x0b20_0000 + 0x100 * id;
        e.register_double(base + 4, move |_, _| answer(id));
        let l = Rc::clone(log);
        e.register_double(base + 0x18, move |_, a| {
            l.borrow_mut().push((id, a[1..].to_vec()));
            Ret::default()
        });
        let l = Rc::clone(log);
        e.register_double(base, move |_, a| {
            l.borrow_mut().push((0x1000 + id, a[1..].to_vec()));
            Ret::default()
        });
        let l = Rc::clone(log);
        e.register_double(base + 0x14, move |_, _| {
            l.borrow_mut().push((0x2000 + id, vec![]));
            Ret::default()
        });
        object_with_slots(
            e,
            &[
                (0, base),
                (4, base + 4),
                (0x14, base + 0x14),
                (0x18, base + 0x18),
            ],
        )
    }
    fn answer(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    fn object_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for (slot, target) in slots {
            e.mem.set_u32(vtable + slot, *target);
        }
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object, vtable);
        object
    }
    const PROCESS_REGISTRY: u32 = 0x0126_9cd0;
    fn install_allocator(e: &mut Engine) -> (u32, Log) {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let l = Rc::clone(&log);
        e.register_double(0x0b00_0004, move |e, a| {
            l.borrow_mut().push((4, a[1..].to_vec()));
            answer(e.mem.alloc(a[1]))
        });
        let l = Rc::clone(&log);
        e.register_double(0x0b00_0008, move |_, a| {
            l.borrow_mut().push((8, a[1..].to_vec()));
            Ret::default()
        });
        let l = Rc::clone(&log);
        e.register_double(0x0b00_000c, move |e, a| {
            l.borrow_mut().push((0xc, vec![e.mem.u32(a[1])]));
            let size = e.mem.u32(a[1]);
            e.mem.set_u32(a[1], size * 2);
            answer(e.mem.alloc(size * 2))
        });
        let l = Rc::clone(&log);
        e.register_double(0x0b00_0010, move |_, a| {
            l.borrow_mut().push((0x10, a[1..].to_vec()));
            Ret::default()
        });
        let allocator = object_with_slots(
            e,
            &[
                (4, 0x0b00_0004),
                (8, 0x0b00_0008),
                (0xc, 0x0b00_000c),
                (0x10, 0x0b00_0010),
            ],
        );
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| answer(router));
        (allocator, log)
    }
    #[test]
    fn removes_the_process_by_swapping_in_the_last() {
        Diff::new(entry!(0x00d6_0e20, service_ops::hkserverprocesshandler::removes_the_process_by_swapping_in_the_last(u32, u32) -> u32)).goes_by_address(&[0x00d6_0d40,0x00dd_95b0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0126_9000, 0x1000);
        for address in EXTERNAL {
            e.register(*address, |_, _| Ret::default());
        }

        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let whole = handler_with_processes(e, &[1, 2, 3], &log);
        let this = whole + 8;
        let data = e.mem.u32(whole + 0x38);
        let _first = e.mem.u32(data);
        let _last = e.mem.u32(data + 8);
        let _second = e.mem.u32(data + 4);

args![this, 1u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn adds_a_new_process_and_registers_it() {
        Diff::new(entry!(0x00d6_0e80, service_ops::hkserverprocesshandler::adds_a_new_process_and_registers_it(u32, u32) -> u32)).goes_by_address(&[0x00d6_0d40]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0126_9000, 0x1000);
        for address in EXTERNAL {
            e.register(*address, |_, _| Ret::default());
        }

        install_allocator(e);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let whole = handler_with_processes(e, &[1], &log);
        let this = whole + 8;

        e.mem.set_u32(this + 0xc, 0xaaa1);
        e.mem.set_u32(this + 0x10, 0xbbb2);
        e.mem.set_u32(this + 0x14, 0xccc3);
        let created = process(e, 5, &log);
        e.register_double(REGISTRY_MAKE_PROCESS, move |_, _| answer(created));
        let registry = e.mem.alloc(0x20);
        e.mem.set_u32(PROCESS_REGISTRY, registry);

args![this, 1u32].to_vec()
}).run().assert_same();
    }
}

mod support_94_splits_at_the_separator {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const STRING_LENGTH: u32 = 0x00cb_10d0;
    const ALLOCATOR: u32 = 0x0900_0300;
    const ALLOCATOR_ALLOCATE: u32 = 0x0900_0002;
    const ALLOCATOR_FREE: u32 = 0x0900_0001;
    const ALLOCATOR_VTABLE: u32 = 0x0900_0100;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    const ROUTER: u32 = 0x0900_0200;
    fn buffer(e: &mut Engine, text: &[u8], capacity: u32) -> Ptr {
        let this = Ptr::new(e.mem.alloc(0x10));
        let data = e
            .mem
            .alloc((capacity & 0x3fff_ffff).max(text.len() as u32 + 1));
        e.mem.write(data, text);
        e.mem.set_u32(this.addr(), data);
        e.mem.set_u32(this.addr() + 4, text.len() as u32 + 1);
        e.mem.set_u32(this.addr() + 8, capacity);
        this
    }

    #[test]
    fn splits_at_the_separator() {
        Diff::new(entry!(0x00d6_1910, service_ops::support_94_splits_at_the_separator::splits_at_the_separator(Ptr, u8, Ptr) -> i32)).goes_by_address(&[0x00c8_5750,0x00c9_0940,0x00d6_1600]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0900_0000, 0x1000);
        e.mem.set_u32(ROUTER + 0xc, ALLOCATOR);
        e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
        e.mem.set_u32(ALLOCATOR_VTABLE + 0xc, ALLOCATOR_ALLOCATE);
        e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, ALLOCATOR_FREE);
        e.register(MEMORY_ROUTER, |_, _| Ret {
            eax: ROUTER,
            ..Ret::default()
        });
        e.register(STRING_LENGTH, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });
        let log: Log = Rc::default();
        let seen = Rc::clone(&log);
        e.register_double(ALLOCATOR_FREE, move |_, a| {
            seen.borrow_mut().push((ALLOCATOR_FREE, a.to_vec()));
            Ret::default()
        });
        e.register(ALLOCATOR_ALLOCATE, |e, a| {
            let requested = e.mem.u32(a[1]);
            let granted = requested + 8;
            e.mem.set_u32(a[1], granted);
            Ret {
                eax: e.mem.alloc(granted),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(0x00c9_0940, move |e, a| {
            seen.borrow_mut().push((0x00c9_0940, a.to_vec()));
            let (array, element) = (a[1], a[2]);
            let data = e.mem.alloc(8 * element);
            let size = e.mem.u32(array + 4);
            if size > 0 {
                let bytes = e.mem.bytes(e.mem.u32(array), size * element);
                e.mem.write(data, &bytes);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, 8);
            Ret::default()
        });

        let this = buffer(e, b"ab,cd,,e", 16);
        let _data = e.mem.u32(this.addr());

        let pieces = e.mem.alloc(0xc);
args![this, b',' as u32, pieces].to_vec()
}).run().assert_same();
    }
}

mod hkstringbuf {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use engine_typed::havok::service_ops::layouts::HkStringBuf;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const ARRAY_SPLICE: u32 = 0x00d6_25a0;
    const GET_MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEM_CPY: u32 = 0x00cb_1260;
    const STR_LEN: u32 = 0x00cb_10d0;
    fn buffer(e: &mut Engine) -> u32 {
        e.mem.alloc(0x8c)
    }
    fn install(e: &mut Engine) {
        let router = e.mem.alloc(0x24);
        e.mem.set_u32(router + 0xc, TEMP_ALLOCATOR);
        answer(e, GET_MEMORY_ROUTER, router);
        e.register(STR_LEN, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });
        e.register(MEM_CPY, |e, a| {
            for i in 0..a[2] {
                let byte = e.mem.u8(a[1] + i);
                e.mem.set_u8(a[0] + i, byte);
            }
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        e.register(ARRAY_RESERVE, |e, a| {
            let (array, count) = (a[1], a[2]);
            let block = e.mem.alloc(count);
            let size = e.mem.u32(array + 4);
            let old = e.mem.u32(array);
            for i in 0..size.min(count) {
                let byte = e.mem.u8(old + i);
                e.mem.set_u8(block + i, byte);
            }
            e.mem.set_u32(array, block);
            e.mem.set_u32(array + 8, count);
            Ret::default()
        });
    }
    fn put_string(e: &mut Engine, text: &[u8]) -> u32 {
        let address = e.mem.alloc(text.len() as u32 + 8);
        e.mem.write(address, text);
        e.mem.set_u8(address + text.len() as u32, 0);
        address
    }
    const TEMP_ALLOCATOR: u32 = 0x00a1_10c0;
    fn answer(e: &mut Engine, address: u32, value: u32) {
        e.register_double(address, move |_, _| Ret {
            eax: value,
            ..Ret::default()
        });
    }
    #[test]
    fn appends_through_the_splice() {
        Diff::new(entry!(
            0x00d6_1df0,
            service_ops::hkstringbuf::appends_through_the_splice(
                Ptr<HkStringBuf>,
                Ptr,
            ) -> Ptr<HkStringBuf>
        ))
        .goes_by_address(&[0x00cb_10d0, 0x00c8_5750, 0x00d6_2630])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            install(e);
            e.register_double(ARRAY_SPLICE, |_, _| Ret::default());
            let this = buffer(e);
            let first = put_string(e, b"ab");
            e.call(0x00d6_1a50, &args![this, first]);

            let text = put_string(e, b"cde");
            args![this, text].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_94_makes_a_viewer_with_the_flag_cleared {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const WORLD_VIEWER_CONSTRUCT: u32 = 0x00dd_ccb0;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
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
    fn record(e: &mut Engine, log: &Log, address: u32, answer: u32) {
        let seen = Rc::clone(log);
        e.register_double(address, move |_, a| {
            seen.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }
    #[test]
    fn makes_a_viewer_with_the_flag_cleared() {
        Diff::new(entry!(0x00d6_2f20, service_ops::support_94_makes_a_viewer_with_the_flag_cleared::makes_a_viewer_with_the_flag_cleared(Ptr) -> u32)).goes_by_address(&[0x00c8_5750,0x00d6_2ef0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let log: Log = Rc::default();
        record(e, &log, WORLD_VIEWER_CONSTRUCT, 0);
        let _sizes = install_allocator(e, 0x0800_0000);
        e.mem.set_u8(0x0800_0028, 0x7f);
args![0x1234u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn makes_a_viewer_with_the_flag_set() {
        Diff::new(entry!(0x00d6_2f60, service_ops::support_94_makes_a_viewer_with_the_flag_cleared::makes_a_viewer_with_the_flag_set(Ptr) -> u32)).goes_by_address(&[0x00c8_5750,0x00d6_2ef0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let log: Log = Rc::default();
        record(e, &log, WORLD_VIEWER_CONSTRUCT, 0);
        let _sizes = install_allocator(e, 0x0800_0000);
args![0x1234u32].to_vec()
}).run().assert_same();
    }
}

mod support_95_adds_every_world_on_this_minus_8 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const WORLD_ADD_PHANTOM_LISTENER: u32 = 0x00c9_3860;
    const WORLD_ADD_POST_SIMULATION_LISTENER: u32 = 0x00c9_3920;
    const WORLD_REMOVE_PHANTOM_LISTENER: u32 = 0x00c9_17f0;
    const WORLD_REMOVE_POST_SIMULATION_LISTENER: u32 = 0x00c9_18e0;
    const WORLD_VIEWER_CONSTRUCT: u32 = 0x00dd_ccb0;
    const WORLD_VIEWER_DESTRUCT: u32 = 0x00dd_cc60;
    const ALLOCATOR: u32 = 0x0900_0120;
    const ALLOCATOR_VTABLE: u32 = 0x0900_0140;
    const FREE_ARRAY: u32 = 0x0900_0203;
    const HANDLER: u32 = 0x0900_0180;
    const HANDLER_CALL: u32 = 0x0900_0206;
    const HANDLER_VTABLE: u32 = 0x0900_01a0;
    const LISTENER_ADDED: u32 = 0x0900_0204;
    const LISTENER_REMOVED: u32 = 0x0900_0205;
    const LISTENER_VTABLE: u32 = 0x0900_0160;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    const ROUTER: u32 = 0x0900_0100;
    fn record(e: &mut Engine, log: &Log, address: u32, answer: u32) {
        let seen = Rc::clone(log);
        e.register_double(address, move |_, a| {
            seen.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }
    fn viewer(e: &mut Engine) -> u32 {
        let this = e.mem.alloc(0x60);
        e.mem.set_u32(this + 0x28, LISTENER_VTABLE);
        this
    }
    fn world(e: &mut Engine, phantoms: &[u32]) -> u32 {
        let world = e.mem.alloc(0x120);
        let data = e.mem.alloc(4 * phantoms.len() as u32 + 4);
        for (i, p) in phantoms.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *p);
        }
        e.mem.set_u32(world + 0x110, data);
        e.mem.set_u32(world + 0x114, phantoms.len() as u32);
        world
    }
    #[test]
    fn adds_every_world_on_this_minus_8() {
        Diff::new(entry!(0x00d6_6330, service_ops::support_95_adds_every_world_on_this_minus_8::adds_every_world_on_this_minus_8(Ptr))).goes_by_address(&[0x00d6_62c0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0900_0000, 0x1000);
        e.map(0x0126_8000, 0x1000);
        let log: Log = Rc::default();
        e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
        e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
        e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, FREE_ARRAY);
        e.mem.set_u32(LISTENER_VTABLE + 4, LISTENER_ADDED);
        e.mem.set_u32(LISTENER_VTABLE + 8, LISTENER_REMOVED);
        e.mem.set_u32(HANDLER, HANDLER_VTABLE);
        e.mem.set_u32(HANDLER_VTABLE + 0x14, HANDLER_CALL);
        record(e, &log, MEMORY_ROUTER, ROUTER);
        for address in [
            FREE_ARRAY,
            LISTENER_ADDED,
            LISTENER_REMOVED,
            HANDLER_CALL,
            WORLD_ADD_PHANTOM_LISTENER,
            WORLD_REMOVE_PHANTOM_LISTENER,
            WORLD_ADD_POST_SIMULATION_LISTENER,
            WORLD_REMOVE_POST_SIMULATION_LISTENER,
            WORLD_VIEWER_CONSTRUCT,
        ] {
            record(e, &log, address, 0);
        }
        record(e, &log, WORLD_VIEWER_DESTRUCT, 0x99);

        let viewer_base = viewer(e);
        let this = viewer_base + 8;
        let first = world(e, &[]);
        let second = world(e, &[]);
        let list = e.mem.alloc(8);
        e.mem.set_u32(list, first);
        e.mem.set_u32(list + 4, second);
        let container = e.mem.alloc(0x80);
        e.mem.set_u32(container + 0x70, 2);
        e.mem.set_u32(container + 0x6c, list);
        e.mem.set_u32(this + 0x1c, container);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn removes_every_world_and_frees_the_array() {
        Diff::new(entry!(0x00d6_6490, service_ops::support_95_adds_every_world_on_this_minus_8::removes_every_world_and_frees_the_array(Ptr) -> u32)).goes_by_address(&[0x00d6_6250,0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0900_0000, 0x1000);
        e.map(0x0126_8000, 0x1000);
        let log: Log = Rc::default();
        e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
        e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
        e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, FREE_ARRAY);
        e.mem.set_u32(LISTENER_VTABLE + 4, LISTENER_ADDED);
        e.mem.set_u32(LISTENER_VTABLE + 8, LISTENER_REMOVED);
        e.mem.set_u32(HANDLER, HANDLER_VTABLE);
        e.mem.set_u32(HANDLER_VTABLE + 0x14, HANDLER_CALL);
        record(e, &log, MEMORY_ROUTER, ROUTER);
        for address in [
            FREE_ARRAY,
            LISTENER_ADDED,
            LISTENER_REMOVED,
            HANDLER_CALL,
            WORLD_ADD_PHANTOM_LISTENER,
            WORLD_REMOVE_PHANTOM_LISTENER,
            WORLD_ADD_POST_SIMULATION_LISTENER,
            WORLD_REMOVE_POST_SIMULATION_LISTENER,
            WORLD_VIEWER_CONSTRUCT,
        ] {
            record(e, &log, address, 0);
        }
        record(e, &log, WORLD_VIEWER_DESTRUCT, 0x99);

        let this = viewer(e);
        let first = world(e, &[]);
        let second = world(e, &[]);
        let list = e.mem.alloc(8);
        e.mem.set_u32(list, first);
        e.mem.set_u32(list + 4, second);
        let container = e.mem.alloc(0x80);
        e.mem.set_u32(container + 0x70, 2);
        e.mem.set_u32(container + 0x6c, list);
        e.mem.set_u32(this + 0x24, container);
        let data = e.mem.alloc(16);
        e.mem.set_u32(this + 0x30, data);
        e.mem.set_u32(this + 0x34, 2);
        e.mem.set_u32(this + 0x38, 4);
args![this].to_vec()
}).run().assert_same();
    }
}

mod hkpmousepickingviewer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const RELEASE_REFERENCE: u32 = 0x00c9_05b0;
    fn log_callees(e: &mut Engine, log: &Log, addresses: &[u32]) {
        for &address in addresses {
            let sink = Rc::clone(log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
    }
    fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    const BASE_DESTRUCT: u32 = 0x00dd_cc60;
    const IS_OK: u32 = 0x00dd_90e0;
    const READ_ARRAY: u32 = 0x00dd_8fe0;
    const READ_QUAD_VECTOR: u32 = 0x00dd_ac60;
    #[test]
    fn the_inner_release_callback_releases_only_for_its_own_world() {
        Diff::new(entry!(0x00d6_6cb0, service_ops::hkpmousepickingviewer::the_inner_release_callback_releases_only_for_its_own_world(Ptr, u32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        log_callees(e, &log, &[RELEASE_REFERENCE]);
        let viewer = e.mem.alloc(0x40);
        let action = e.mem.alloc(0x20);
        e.mem.set_u32(viewer + 0x28, 0x555);
        e.mem.set_u32(viewer + 0x2c, action);
args![viewer + 0x20, 0x556u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_destructor_sets_the_vtables_and_jumps_to_the_base() {
        Diff::new(entry!(0x00d6_6cd0, service_ops::hkpmousepickingviewer::the_destructor_sets_the_vtables_and_jumps_to_the_base(Ptr))).goes_by_address(&[0x00d6_6c10,0x00dd_cc60]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        log_callees(e, &log, &[RELEASE_REFERENCE, BASE_DESTRUCT]);
        let viewer = e.mem.alloc(0x40);
        let action = e.mem.alloc(0x20);
        e.mem.set_u32(viewer + 0x2c, action);
args![viewer].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_mouse_picking_viewer_consume_command() {
        Diff::new(entry!(
            0x00d6_6e10,
            service_ops::hkpmousepickingviewer::hkp_mouse_picking_viewer_consume_command(Ptr, u8)
        ))
        .goes_by_address(&[0x00dd_ac60, 0x00dd_8fe0, 0x00dd_90e0, 0x00d6_6d00])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let ok: u8 = 1;

            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let viewer = e.mem.alloc(0x40);
            let stream = e.mem.alloc(0x20);
            e.mem.set_u32(viewer + 0x10, stream);
            let sink = Rc::clone(&log);
            e.register_double(READ_QUAD_VECTOR, move |e, a| {
                sink.borrow_mut().push((READ_QUAD_VECTOR, a.to_vec()));
                for lane in 0..4u32 {
                    e.mem.set_u32(a[1] + 4 * lane, 0x1000 + lane);
                }
                Ret::default()
            });
            let sink = Rc::clone(&log);
            e.register_double(READ_ARRAY, move |e, a| {
                sink.borrow_mut().push((READ_ARRAY, a.to_vec()));
                e.mem.set_u32(a[1], 0x2000);
                e.mem.set_u32(a[1] + 4, 0x2001);
                Ret::default()
            });
            let sink = Rc::clone(&log);
            e.register_double(IS_OK, move |e, a| {
                sink.borrow_mut().push((IS_OK, a.to_vec()));
                e.mem.set_u8(a[1], ok);
                Ret {
                    eax: a[1],
                    ..Ret::default()
                }
            });
            log_callees(e, &log, &[0x00d6_6bf0]);

            e.map(0x2000, 0x200);
            e.mem.set_u8(0x2018, 1);
            e.mem.set_u32(0x2008, 0x7777);
            e.mem.set_u8(0x20e8, 5);
            args![viewer + 8, 0xb0u8].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_95_adds_every_world_on_this_minus_8_with_the_count_read_once {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const WORLD_ADD_ISLAND_LISTENER: u32 = 0x00c9_3820;
    const WORLD_ADD_POST_SIMULATION_LISTENER: u32 = 0x00c9_3920;
    const WORLD_REMOVE_ISLAND_LISTENER: u32 = 0x00c9_17a0;
    const WORLD_REMOVE_POST_SIMULATION_LISTENER: u32 = 0x00c9_18e0;
    const WORLD_VIEWER_CONSTRUCT: u32 = 0x00dd_ccb0;
    const WORLD_VIEWER_DESTRUCT: u32 = 0x00dd_cc60;
    const ALLOCATOR: u32 = 0x0900_0120;
    const ALLOCATOR_VTABLE: u32 = 0x0900_0140;
    const ELEMENT_DESTRUCTOR: u32 = 0x0900_0206;
    const ELEMENT_VTABLE: u32 = 0x0900_0180;
    const FREE_ARRAY: u32 = 0x0900_0203;
    const LISTENER_ADDED: u32 = 0x0900_0204;
    const LISTENER_REMOVED: u32 = 0x0900_0205;
    const LISTENER_VTABLE: u32 = 0x0900_0160;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    const ROUTER: u32 = 0x0900_0100;
    fn record(e: &mut Engine, log: &Log, address: u32, answer: u32) {
        let seen = Rc::clone(log);
        e.register_double(address, move |_, a| {
            seen.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }
    fn viewer(e: &mut Engine) -> u32 {
        let this = e.mem.alloc(0x60);
        e.mem.set_u32(this + 0x28, LISTENER_VTABLE);
        this
    }
    fn world(e: &mut Engine, single: Option<&[u32]>) -> u32 {
        let world = e.mem.alloc(0x80);
        let first = island(e, &[0x11]);
        let second = island(e, &[0x21, 0x22]);
        let third = island(e, &[0x41]);
        let list_a = e.mem.alloc(8);
        e.mem.set_u32(list_a, first);
        e.mem.set_u32(list_a + 4, second);
        let list_b = e.mem.alloc(4);
        e.mem.set_u32(list_b, third);
        if let Some(entities) = single {
            let single = island(e, entities);
            e.mem.set_u32(world + 0x20, single);
        }
        e.mem.set_u32(world + 0x28, list_a);
        e.mem.set_u32(world + 0x2c, 2);
        e.mem.set_u32(world + 0x34, list_b);
        e.mem.set_u32(world + 0x38, 1);
        world
    }
    fn island(e: &mut Engine, entities: &[u32]) -> u32 {
        let island = e.mem.alloc(0x60);
        let data = e.mem.alloc(4 * entities.len() as u32 + 4);
        for (i, v) in entities.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *v);
        }
        e.mem.set_u32(island + 0x48, data);
        e.mem.set_u32(island + 0x4c, entities.len() as u32);
        island
    }
    #[test]
    fn adds_every_world_on_this_minus_8_with_the_count_read_once() {
        Diff::new(entry!(0x00d6_7110, service_ops::support_95_adds_every_world_on_this_minus_8_with_the_count_read_once::adds_every_world_on_this_minus_8_with_the_count_read_once(Ptr))).goes_by_address(&[0x00d6_7020]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0900_0000, 0x1000);
        e.map(0x0126_8000, 0x1000);
        let log: Log = Rc::default();
        e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
        e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
        e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, FREE_ARRAY);
        e.mem.set_u32(LISTENER_VTABLE + 4, LISTENER_ADDED);
        e.mem.set_u32(LISTENER_VTABLE + 8, LISTENER_REMOVED);
        e.mem.set_u32(ELEMENT_VTABLE, ELEMENT_DESTRUCTOR);
        record(e, &log, MEMORY_ROUTER, ROUTER);
        for address in [
            FREE_ARRAY,
            LISTENER_ADDED,
            LISTENER_REMOVED,
            ELEMENT_DESTRUCTOR,
            WORLD_ADD_ISLAND_LISTENER,
            WORLD_REMOVE_ISLAND_LISTENER,
            WORLD_ADD_POST_SIMULATION_LISTENER,
            WORLD_REMOVE_POST_SIMULATION_LISTENER,
            WORLD_VIEWER_CONSTRUCT,
        ] {
            record(e, &log, address, 0);
        }
        record(e, &log, WORLD_VIEWER_DESTRUCT, 0x99);

        let viewer_base = viewer(e);
        let this = viewer_base + 8;
        let first = world(e, None);
        let second = world(e, None);
        let list = e.mem.alloc(8);
        e.mem.set_u32(list, first);
        e.mem.set_u32(list + 4, second);
        let container = e.mem.alloc(0x80);
        e.mem.set_u32(container + 0x70, 2);
        e.mem.set_u32(container + 0x6c, list);
        e.mem.set_u32(this + 0x1c, container);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn removes_the_worlds_destroys_the_elements_and_frees_both_arrays() {
        Diff::new(entry!(0x00d6_7250, service_ops::support_95_adds_every_world_on_this_minus_8_with_the_count_read_once::removes_the_worlds_destroys_the_elements_and_frees_both_arrays(Ptr) -> u32)).goes_by_address(&[0x00d6_6f30,0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0900_0000, 0x1000);
        e.map(0x0126_8000, 0x1000);
        let log: Log = Rc::default();
        e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
        e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
        e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, FREE_ARRAY);
        e.mem.set_u32(LISTENER_VTABLE + 4, LISTENER_ADDED);
        e.mem.set_u32(LISTENER_VTABLE + 8, LISTENER_REMOVED);
        e.mem.set_u32(ELEMENT_VTABLE, ELEMENT_DESTRUCTOR);
        record(e, &log, MEMORY_ROUTER, ROUTER);
        for address in [
            FREE_ARRAY,
            LISTENER_ADDED,
            LISTENER_REMOVED,
            ELEMENT_DESTRUCTOR,
            WORLD_ADD_ISLAND_LISTENER,
            WORLD_REMOVE_ISLAND_LISTENER,
            WORLD_ADD_POST_SIMULATION_LISTENER,
            WORLD_REMOVE_POST_SIMULATION_LISTENER,
            WORLD_VIEWER_CONSTRUCT,
        ] {
            record(e, &log, address, 0);
        }
        record(e, &log, WORLD_VIEWER_DESTRUCT, 0x99);

        let this = viewer(e);
        let first = world(e, None);

        e.mem.set_u32(first + 0x2c, 0);
        e.mem.set_u32(first + 0x38, 0);
        let list = e.mem.alloc(4);
        e.mem.set_u32(list, first);
        let container = e.mem.alloc(0x80);
        e.mem.set_u32(container + 0x70, 1);
        e.mem.set_u32(container + 0x6c, list);
        e.mem.set_u32(this + 0x24, container);

        let elements = e.mem.alloc(0xe0);
        e.mem.set_u32(elements, ELEMENT_VTABLE);
        e.mem.set_u32(elements + 0x70, ELEMENT_VTABLE);
        e.mem.set_u32(this + 0x3c, elements);
        e.mem.set_u32(this + 0x40, 2);
        e.mem.set_u32(this + 0x44, 3);
        let words = e.mem.alloc(16);
        e.mem.set_u32(this + 0x30, words);
        e.mem.set_u32(this + 0x34, 2);
        e.mem.set_u32(this + 0x38, 4);
args![this].to_vec()
}).run().assert_same();
    }
}

mod support_95_takes_the_worlds_off_clears_the_map_and_calls_the_base_destructor {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const EMPTY_DESTRUCTOR: u32 = 0x00a2_9680;
    const ENTITY_REMOVE_LISTENER: u32 = 0x00c9_c670;
    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
    const MAP_REMOVE: u32 = 0x00cb_1fb0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const WORLD_REMOVE_ISLAND_ACTIVATION_LISTENER: u32 = 0x00c9_1a20;
    const WORLD_REMOVE_POST_SIMULATION_LISTENER: u32 = 0x00c9_18e0;
    const WORLD_VIEWER_DESTRUCT: u32 = 0x00dd_cc60;
    const ALLOCATOR: u32 = 0x0900_0120;
    const ALLOCATOR_VTABLE: u32 = 0x0900_0140;
    const FREE_ARRAY: u32 = 0x0900_0203;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    const RESERVE: u32 = 0x00c9_0940;
    const ROUTER: u32 = 0x0900_0100;
    fn record(e: &mut Engine, log: &Log, address: u32, answer: u32) {
        let seen = Rc::clone(log);
        e.register_double(address, move |_, a| {
            seen.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }
    #[test]
    fn takes_the_worlds_off_clears_the_map_and_calls_the_base_destructor() {
        Diff::new(entry!(0x00d6_7fa0, service_ops::support_95_takes_the_worlds_off_clears_the_map_and_calls_the_base_destructor::takes_the_worlds_off_clears_the_map_and_calls_the_base_destructor(Ptr) -> u32)).goes_by_address(&[0x00d6_7e30,0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0900_0000, 0x1000);
        e.map(0x0100_0000, 0x0030_0000);
        let log: Log = Rc::default();

        e.mem.set_u32(ROUTER + 0xc, ALLOCATOR);
        e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
        e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
        e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, FREE_ARRAY);
        record(e, &log, MEMORY_ROUTER, ROUTER);
        for address in [
            FREE_ARRAY,
            WORLD_REMOVE_ISLAND_ACTIVATION_LISTENER,
            WORLD_REMOVE_POST_SIMULATION_LISTENER,
            ENTITY_REMOVE_LISTENER,
            MAP_REMOVE,
            MAP_CLEAR_AND_DEALLOCATE,
            EMPTY_DESTRUCTOR,
        ] {
            record(e, &log, address, 0);
        }
        record(e, &log, WORLD_VIEWER_DESTRUCT, 0x99);
        let seen = Rc::clone(&log);
        e.register_double(RESERVE, move |e, a| {
            seen.borrow_mut().push((RESERVE, a.to_vec()));
            let array = a[1];
            let data = e.mem.alloc(16);
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, 4);
            Ret::default()
        });

        let this = e.mem.alloc(0x80);

        let data = e.mem.alloc(8);
        e.mem.set_u32(this + 0x34, data);
        e.mem.set_u32(this + 0x3c, 0xffff_ffff);
        let list = e.mem.alloc(4);
        e.mem.set_u32(list, 0x7000);
        let container = e.mem.alloc(0x80);
        e.mem.set_u32(container + 0x70, 1);
        e.mem.set_u32(container + 0x6c, list);
        e.mem.set_u32(this + 0x24, container);
args![this].to_vec()
}).run().assert_same();
    }
}

mod support_96_init_adds_each_world_of_the_context_to_the_viewer_before_it {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const WORLD_ADD_LISTENER_FIRST: u32 = 0x00c9_3820;
    const WORLD_ADD_POST_SIMULATION_LISTENER: u32 = 0x00c9_3920;
    fn pointer_array(e: &mut Engine, items: &[u32]) -> u32 {
        let data = e.mem.alloc(16);
        for (i, item) in items.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *item);
        }
        data
    }
    fn viewer(e: &mut Engine, capacity: u32) -> u32 {
        install_router(e);
        let base = e.mem.alloc(0x60);
        let listener_vtable = e.mem.alloc(0x10);
        e.mem.set_u32(listener_vtable + 4, ENTITY_SLOT);
        e.mem.set_u32(base + 0x28, listener_vtable);
        let data = e.mem.alloc(16);
        e.mem.set_u32(base + 0x30, data);
        e.mem.set_u32(base + 0x38, capacity);
        e.register(WORLD_ADD_LISTENER_FIRST, |_, _| Ret::default());
        e.register(WORLD_ADD_POST_SIMULATION_LISTENER, |_, _| Ret::default());
        e.register(ENTITY_SLOT, |_, _| Ret::default());
        base
    }
    const ENTITY_SLOT: u32 = 0x0900_0004;
    fn install_router(e: &mut Engine) -> u32 {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOC_SLOT);
        e.mem.set_u32(vtable + 8, FREE_SLOT);
        e.mem.set_u32(vtable + 0x10, BUFFER_FREE_SLOT);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(ALLOC_SLOT, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register(FREE_SLOT, |_, _| Ret::default());
        e.register(BUFFER_FREE_SLOT, |_, _| Ret::default());
        allocator
    }
    const ALLOC_SLOT: u32 = 0x0900_0001;
    const BUFFER_FREE_SLOT: u32 = 0x0900_0003;
    const FREE_SLOT: u32 = 0x0900_0002;
    const REMOVE_WORLD_GEOMETRIES: u32 = 0x00d6_8b20;
    const WORLD_REMOVE_LISTENER_FIRST: u32 = 0x00c9_17a0;
    const WORLD_REMOVE_LISTENER_SECOND: u32 = 0x00c9_18e0;
    const WORLD_VIEWER_BASE_DESTRUCTOR: u32 = 0x00dd_cc60;
    fn viewer_with_records(e: &mut Engine) -> (u32, [u32; 3]) {
        let this = viewer(e, 4);
        let mut records = [0u32; 3];
        for (i, record) in records.iter_mut().enumerate() {
            *record = e.mem.alloc(0x10);
            e.mem.set_u32(*record, 0x100 * (i as u32 + 1));
            e.mem.set_u32(*record + 4, 0x5000 + i as u32);
        }
        e.mem.set_u32(records[0] + 0xc, 3);
        e.mem.set_u32(records[1] + 0xc, 0x8000_0000);
        e.mem.set_u32(records[2] + 0xc, 0x8000_0000);
        let data = e.mem.u32(this + 0x30);
        for (i, record) in records.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *record);
        }
        e.mem.set_u32(this + 0x34, 3);
        e.register(WORLD_REMOVE_LISTENER_FIRST, |_, _| Ret::default());
        e.register(WORLD_REMOVE_LISTENER_SECOND, |_, _| Ret::default());
        e.register(REMOVE_WORLD_GEOMETRIES, |_, _| Ret::default());
        (this, records)
    }
    const FIND_WORLD: u32 = 0x00d6_8a70;
    #[test]
    fn init_adds_each_world_of_the_context_to_the_viewer_before_it() {
        Diff::new(entry!(0x00d6_8fc0, service_ops::support_96_init_adds_each_world_of_the_context_to_the_viewer_before_it::init_adds_each_world_of_the_context_to_the_viewer_before_it(Ptr))).goes_by_address(&[0x00d6_8e60]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let base = viewer(e, 4);
        let this = base + 8;

        let world_a = e.mem.alloc(0x80);
        let world_b = e.mem.alloc(0x80);
        let data = pointer_array(e, &[world_a, world_b]);
        let context = e.mem.alloc(0x80);
        e.mem.set_u32(context + 0x6c, data);
        e.mem.set_u32(context + 0x70, 2);
        e.mem.set_u32(this + 0x1c, context);

args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn destructor_removes_the_records_last_first_and_hands_over_to_the_base() {
        Diff::new(entry!(0x00d6_90d0, service_ops::support_96_init_adds_each_world_of_the_context_to_the_viewer_before_it::destructor_removes_the_records_last_first_and_hands_over_to_the_base(Ptr))).goes_by_address(&[0x00d6_9010,0x00c8_5750,0x00dd_cc60]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (this, _records) = viewer_with_records(e);
        let _array = e.mem.u32(this + 0x30);
        e.register(WORLD_VIEWER_BASE_DESTRUCTOR, |_, _| Ret::default());

args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn world_removed_thunk_removes_the_record_found_for_the_world() {
        Diff::new(entry!(0x00d6_9160, service_ops::support_96_init_adds_each_world_of_the_context_to_the_viewer_before_it::world_removed_thunk_removes_the_record_found_for_the_world(Ptr, u32))).goes_by_address(&[0x00d6_9010]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (base, _records) = viewer_with_records(e);
        e.register(FIND_WORLD, |_, a| Ret {
            eax: if a[1] == 0x200 { 1 } else { u32::MAX },
            ..Ret::default()
        });

args![base + 0x20, 0x200u32].to_vec()
}).run().assert_same();
    }
}

mod hkpconstraintviewer {
    enum Flavour {
        Plain,
        OneGeometry,
        Ragdoll,
    }
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    const DRAWER_CONSTRUCT: u32 = 0x00de_4470;
    const DRAWER_SCALE: u32 = 0x011b_6168;
    const DRAWER_SET_SCALE: u32 = 0x00de_47d0;
    const GEOMETRY_CONSTRUCT_LAST: u32 = 0x00de_4ff0;
    const GEOMETRY_CONSTRUCT_LIMIT: u32 = 0x00de_5450;
    const GEOMETRY_CONSTRUCT_ONE: u32 = 0x00de_4a80;
    const GEOMETRY_DESTRUCT: u32 = 0x00da_2560;
    const INSTANCE_DESTRUCT: u32 = 0x00cf_40b0;
    const LOCK_ENTER: u32 = 0x00c9_0490;
    const LOCK_LEAVE: u32 = 0x00c9_04e0;
    const PROCESS_ID: u32 = 0x0126_901c;
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    fn drawing_for(kind: u32) -> Option<(Flavour, u32)> {
        Some(match kind {
            0 => (Flavour::Plain, 0x00de_8090),
            1 => (Flavour::Plain, 0x00de_7f20),
            2 => (Flavour::OneGeometry, 0x00de_7a70),
            3 => (Flavour::Plain, 0x00de_7020),
            6 => (Flavour::Plain, 0x00de_7730),
            7 => (Flavour::Ragdoll, 0x00de_6730),
            8 => (Flavour::Plain, 0x00de_7580),
            9 => (Flavour::Plain, 0x00de_71d0),
            14 => (Flavour::Plain, 0x00de_6d80),
            15 => (Flavour::Plain, 0x00de_6550),
            18 => (Flavour::OneGeometry, 0x00de_5fe0),
            19 => (Flavour::Ragdoll, 0x00de_59f0),
            100..=102 => (Flavour::Plain, 0x00de_6390),
            _ => return None,
        })
    }
    fn constraint_of(e: &mut Engine, kind: u32) -> u32 {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x20, 0x0900_1000 + kind);
        e.register_double(0x0900_1000 + kind, move |_, _| Ret {
            eax: kind,
            ..Ret::default()
        });
        let data = e.mem.alloc(0x40);
        e.mem.set_u32(data, vtable);
        let constraint = e.mem.alloc(0x40);
        e.mem.set_u32(constraint + 0xc, data);
        constraint
    }
    fn draw_callees(e: &mut Engine) -> Vec<u32> {
        let mut addresses = vec![
            LOCK_ENTER,
            LOCK_LEAVE,
            DRAWER_CONSTRUCT,
            DRAWER_SET_SCALE,
            GEOMETRY_CONSTRUCT_ONE,
            GEOMETRY_CONSTRUCT_LIMIT,
            GEOMETRY_CONSTRUCT_LAST,
            GEOMETRY_DESTRUCT,
            INSTANCE_DESTRUCT,
        ];
        for kind in 0..0x70 {
            if let Some((_, address)) = drawing_for(kind) {
                if !addresses.contains(&address) {
                    addresses.push(address);
                }
            }
        }
        for address in &addresses {
            e.register(*address, |_, _| Ret::default());
        }
        addresses
    }
    #[test]
    fn draw() {
        Diff::new(entry!(
            0x00d6_9260,
            service_ops::hkpconstraintviewer::draw(Ptr, Ptr, Ptr, u32)
        ))
        .goes_by_address(&[0x00c9_0490, 0x00de_4470, 0x00de_47d0, 0x00c9_04e0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.set_global(PROFILE_SLOT, 5u32);
            let stream = e.mem.alloc(0x10);
            let records = e.mem.alloc(12 * 16);
            e.mem.set_u32(stream + 4, records);
            e.mem.set_u32(stream + 0xc, records);
            e.register_double(TLS_GET_VALUE, move |_, a| {
                assert_eq!(a[0], 5);
                Ret {
                    eax: stream,
                    ..Ret::default()
                }
            });
            e.mem.set_f32(DRAWER_SCALE, 0.75);
            e.set_global(PROCESS_ID, 0x1234u32);
            let _ = stream;
            let _interesting = draw_callees(e);
            let constraint = constraint_of(e, 0);
            let entity = e.mem.alloc(0x100);
            e.mem.set_u32(DRAWER_SCALE, 0x7f80_0001);
            args![0u32, constraint, entity, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_96_matrix_is_copied_completed_and_decomposed {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{service_ops, HAVOK};
    const DECOMPOSE_4X4_COL_TRANSFORM: u32 = 0x00d7_2e90;
    const SET_BOTTOM_ROW: u32 = 0x00de_8f10;
    const TRANSLATION_COLUMN: u32 = 0x0126_7e30;
    #[test]
    fn matrix_is_copied_completed_and_decomposed() {
        Diff::new(entry!(0x00d7_3390, service_ops::support_96_matrix_is_copied_completed_and_decomposed::matrix_is_copied_completed_and_decomposed(u32, u32))).goes_by_address(&[0x00de_8f10,0x00d7_3380]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0126_7000, 0x1000);
        for lane in 0..4u32 {
            e.set_global(TRANSLATION_COLUMN + 4 * lane, 0x4000_0000 + lane);
        }
        let source = e.mem.alloc(0x30);
        for word in 0..12u32 {
            e.mem.set_u32(source + 4 * word, 0x100 + word);
        }
        e.register(SET_BOTTOM_ROW, |e, a| {
            e.mem.set_u32(a[0] + 0xc, 0);
            e.mem.set_u32(a[0] + 0x3c, 0x3f80_0000);
            Ret::default()
        });
        let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let log = std::rc::Rc::clone(&seen);
        e.register_double(DECOMPOSE_4X4_COL_TRANSFORM, move |e, a| {
            let words: Vec<u32> = (0..16).map(|i| e.mem.u32(a[0] + 4 * i)).collect();
            log.borrow_mut().push((a[1], words));
            Ret::default()
        });
args![source, 0x5555u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn clearing_functions_zero_four_words() {
        Diff::new(entry!(0x00d7_3410, service_ops::support_96_matrix_is_copied_completed_and_decomposed::clearing_functions_zero_four_words(Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let this = e.mem.alloc(0x20);
        for offset in 0..5 {
            e.mem.set_u32(this + 4 * offset, 0xffff_ffff);
        }
        assert_eq!(e.call(0x00d7_3400, &args![this]).u32(), 0);
        assert_eq!(e.mem.u32(this + 0xc), 0);
        assert_eq!(e.mem.u32(this + 0x10), 0xffff_ffff);
        for offset in 0..4 {
            e.mem.set_u32(this + 4 * offset, 0x1234);
        }
args![this].to_vec()
}).run().assert_same();
    }
}

mod hkgpconvexhull {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops::layouts::HkgpConvexHull;
    use engine_typed::havok::{service_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];
    const FLOAT_MAX_DOUBLE: u32 = 0x0104_e138;
    fn hull_with_impl(e: &mut Engine) -> (u32, u32) {
        let implementation = e.mem.alloc(0x1c0);
        let hull = e.mem.alloc(0x14);
        e.mem.set_u32(hull + 8, implementation);
        (hull, implementation)
    }
    const POW: u32 = 0x00ec_9b00;
    const SPHERICITY_EXPONENT: u32 = 0x010d_35e8;
    const SPHERICITY_FACTOR: u32 = 0x010d_35e0;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    const NEGATIVE_FLOAT_MAX: u32 = 0x0104_e148;
    fn put_vec(e: &mut Engine, at: u32, v: [f32; 4]) {
        store_vec(e, at, v);
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    const HALF_DOUBLE: u32 = 0x0101_1588;
    const HALF_FLOAT: u32 = 0x0101_6248;
    fn box_constants(e: &mut Engine) {
        e.mem.set_f64(HALF_DOUBLE, 0.5);
        e.mem.set_f32(HALF_FLOAT, 0.5);
        e.mem.set_f32(ZERO_F32, 0.0);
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
    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const REPORT_BUILDER_CONSTRUCT: u32 = 0x00cb_1600;
    const REPORT_BUILDER_DESTRUCT: u32 = 0x00cc_00e0;
    const REPORT_BUILDER_NUMBER: u32 = 0x00cc_02d0;
    const REPORT_BUILDER_SIGNED_NUMBER: u32 = 0x00cc_0280;
    const REPORT_BUILDER_TEXT: u32 = 0x00cc_01c0;
    const REPORT_SINK: u32 = 0x0126_8360;
    fn install_memory(e: &mut Engine) -> (Log, Log) {
        let reserves: Log = Rc::new(RefCell::new(Vec::new()));
        let frees: Log = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x10, FREE_SLOT_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let free_log = Rc::clone(&frees);
        e.register_double(FREE_SLOT_DOUBLE, move |_, a| {
            free_log.borrow_mut().push((FREE_SLOT_DOUBLE, a.to_vec()));
            Ret::default()
        });
        let reserve_log = Rc::clone(&reserves);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            reserve_log.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
            let (array, capacity, element) = (a[1], a[2], a[3]);
            let old = e.mem.u32(array);
            let size = e.mem.u32(array + 4);
            let block = e.mem.alloc(capacity * element);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(block + byte, value);
            }
            e.mem.set_u32(array, block);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        (reserves, frees)
    }
    fn install_report(e: &mut Engine, answer: u32) -> Log {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        for address in [
            REPORT_BUILDER_CONSTRUCT,
            REPORT_BUILDER_TEXT,
            REPORT_BUILDER_NUMBER,
            REPORT_BUILDER_SIGNED_NUMBER,
            REPORT_BUILDER_DESTRUCT,
        ] {
            let log = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
        }
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, REPORT_SINK_DOUBLE);
        let sink = e.mem.alloc(0x10);
        e.mem.set_u32(sink, vtable);
        e.mem.set_u32(REPORT_SINK, sink);
        let sink_log = Rc::clone(&log);
        e.register_double(REPORT_SINK_DOUBLE, move |_, a| {
            sink_log.borrow_mut().push((REPORT_SINK_DOUBLE, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
        log
    }
    const FREE_SLOT_DOUBLE: u32 = 0x0900_0011;
    const REPORT_SINK_DOUBLE: u32 = 0x0900_0020;
    const SUPPORT_BUILD: u32 = 0x00de_dcf0;
    const SUPPORT_QUERY: u32 = 0x00de_a810;
    fn install_support(e: &mut Engine) -> Log {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let build_log = Rc::clone(&log);
        e.register_double(SUPPORT_BUILD, move |e, a| {
            let (array, _) = (a[0], a[1]);
            let size = e.mem.u32(array + 4);
            let data = e.mem.u32(array);
            let mut words = vec![size];
            for word in 0..size * 4 {
                words.push(e.mem.u32(data + 4 * word));
            }
            build_log.borrow_mut().push((SUPPORT_BUILD, words));
            Ret::default()
        });
        let query_log = Rc::clone(&log);
        e.register_double(SUPPORT_QUERY, move |e, a| {
            let input = load_vec(e, a[1]);
            query_log.borrow_mut().push((
                SUPPORT_QUERY,
                [a.to_vec(), input.map(f32::to_bits).to_vec()].concat(),
            ));
            store_vec(e, a[2], input.map(|lane| lane * 2.0));
            Ret::default()
        });
        log
    }
    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;
    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    #[test]
    fn runs_the_centre_on_the_implementation() {
        Diff::new(entry!(
            0x00d7_52d0,
            service_ops::hkgpconvexhull::runs_the_centre_on_the_implementation(
                Ptr<HkgpConvexHull>,
            ) -> Ptr
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.mem.set_f64(FLOAT_MAX_DOUBLE, f64::from(f32::MAX));
            let (hull, imp) = hull_with_impl(e);

            e.mem.set_f32(imp + 0x7c, 1.0);
            args![hull].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkgp_convex_hull_get_sphericity() {
        Diff::new(entry!(
            0x00d7_5440,
            service_ops::hkgpconvexhull::hkgp_convex_hull_get_sphericity(
                Ptr<HkgpConvexHull>,
            ) -> f32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (hull, imp) = hull_with_impl(e);
            e.mem.set_u8(imp + 0x1b4, 1);
            e.mem.set_f32(imp + 0x1a0, 8.0);
            e.mem.set_f32(imp + 0x1a4, 4.0);
            e.mem.set_f64(SPHERICITY_EXPONENT, 2.0);
            e.mem.set_f64(SPHERICITY_FACTOR, 3.0);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let pow_log = Rc::clone(&log);
            e.register_double(POW, move |_, a| {
                pow_log.borrow_mut().push((POW, a.to_vec()));
                Ret {
                    st0: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32)
                        .powf(f64::from_bits(u64::from(a[2]) | u64::from(a[3]) << 32)),
                    ..Ret::default()
                }
            });

            args![hull].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn is_the_largest_signed_distance_to_the_planes() {
        Diff::new(entry!(
            0x00d7_5880,
            service_ops::hkgpconvexhull::is_the_largest_signed_distance_to_the_planes(
                Ptr<HkgpConvexHull>,
                Ptr,
            )
                -> f32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (hull, imp) = hull_with_impl(e);
            e.mem.set_u32(NEGATIVE_FLOAT_MAX, 0xff7f_ffee);
            let planes = e.mem.alloc(0x20);
            put_vec(e, planes, [0.0, 1.0, 0.0, -2.0]);
            put_vec(e, planes + 0x10, [1.0, 0.0, 0.0, -1.0]);
            e.mem.set_u32(imp + 0x54, planes);
            e.mem.set_u8(imp + 0x1b5, 1);
            let point = e.mem.alloc(0x10);
            put_vec(e, point, [3.0, 5.0, 0.0, 7.0]);
            e.mem.set_i32(imp + 0x58, 2);
            args![hull, point].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn builds_and_caches_the_box_of_the_positions() {
        Diff::new(entry!(
            0x00d7_5920,
            service_ops::hkgpconvexhull::builds_and_caches_the_box_of_the_positions(
                Ptr<HkgpConvexHull>,
                Ptr,
                u32,
                f32,
                f32,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            box_constants(e);
            let (hull, imp) = hull_with_impl(e);
            vertex_list(
                e,
                imp,
                &[
                    [0.0, 0.0, 0.0, 0.0],
                    [1.0, 2.0, 3.0, 0.0],
                    [-1.0, 5.0, 0.0, 0.0],
                ],
            );
            let out = e.mem.alloc(0x20);
            args![hull, out, 0u32, 1.0f32, 0.0f32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkgp_convex_hull_fetch_planes() {
        Diff::new(entry!(
            0x00d7_6250,
            service_ops::hkgpconvexhull::hkgp_convex_hull_fetch_planes(Ptr<HkgpConvexHull>, Ptr)
        ))
        .goes_by_address(&[0x00d7_4f10, 0x00c8_5750, 0x00c9_08c0, 0x00d7_4fb0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (_reserves, _) = install_memory(e);
            install_report(e, 0);
            let (hull, imp) = hull_with_impl(e);
            let planes = e.mem.alloc(0x30);
            for plane in 0..3u32 {
                put_vec(e, planes + 0x10 * plane, [plane as f32, 1.0, 2.0, 3.0]);
            }
            e.mem.set_u32(imp + 0x54, planes);
            e.mem.set_i32(imp + 0x58, 3);
            e.mem.set_u8(imp + 0x1b5, 1);
            let array = e.mem.alloc(0x10);
            args![hull, array].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn support_functions_evaluate_the_plane_at_the_support_point() {
        Diff::new(entry!(0x00d7_6840, service_ops::hkgpconvexhull::support_functions_evaluate_the_plane_at_the_support_point(Ptr<HkgpConvexHull>, Ptr) -> f32)).goes_by_address(&[0x00d7_6320]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        install_memory(e);
        let log = install_support(e);
        e.mem.set_f32(ZERO_F32, 0.0);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }
        let (hull, imp) = hull_with_impl(e);
        e.mem.set_u32(imp + 0x64, 1);
        let plane = e.mem.alloc(0x10);
        put_vec(e, plane, [1.0, 2.0, 3.0, 5.0]);

        assert_eq!(e.call(0x00d7_68b0, &args![hull, plane]).f32(), 28.0 + 5.0);
        assert_eq!(log.borrow()[0].1[1], plane);
args![hull, plane].to_vec()
}).run().assert_same();
    }

    #[test]
    fn support_functions_evaluate_the_plane_at_the_support_point_ov2() {
        Diff::new(entry!(0x00d7_68b0, service_ops::hkgpconvexhull::support_functions_evaluate_the_plane_at_the_support_point_ov2(Ptr<HkgpConvexHull>, Ptr) -> f32)).goes_by_address(&[0x00d7_6320]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        install_memory(e);
        let _log = install_support(e);
        e.mem.set_f32(ZERO_F32, 0.0);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }
        let (hull, imp) = hull_with_impl(e);
        e.mem.set_u32(imp + 0x64, 1);
        let plane = e.mem.alloc(0x10);
        put_vec(e, plane, [1.0, 2.0, 3.0, 5.0]);
args![hull, plane].to_vec()
}).run().assert_same();
    }
}

mod hkpconstraintcallbackutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{service_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    fn array_of(e: &mut Engine, entries: &[u32]) -> u32 {
        let header = e.mem.alloc(8);
        let data = e.mem.alloc(4 * entries.len() as u32 + 4);
        for (index, entry) in entries.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *entry);
        }
        e.mem.set_u32(header, data);
        e.mem.set_u16(header + 4, entries.len() as u16);
        header
    }
    fn listener(e: &mut Engine, vtable: u32) -> u32 {
        let object = e.mem.alloc(8);
        e.mem.set_u32(object, vtable);
        object
    }
    fn listener_setup(e: &mut Engine, room: u32) -> (crate::Recorded<(u32, u32, u32)>, u32, u32) {
        let log = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        for (slot, double) in [(4u32, 0x0900_0004u32), (8, 0x0900_0008), (0xc, 0x0900_000c)] {
            e.mem.set_u32(vtable + slot, double);
            let sink = Rc::clone(&log);
            e.register_double(double, move |_, a| {
                sink.borrow_mut().push((a[0], slot, a[1]));
                Ret::default()
            });
        }
        e.set_global(0x0126_835c, 5u32);
        let stream = e.mem.alloc(0x10);
        let records = e.mem.alloc(12 * room.max(1));
        e.mem.set_u32(stream + 4, records);
        e.mem.set_u32(stream + 0xc, records + 12 * room);
        e.register_double(0x00fd_f044, move |_, a| {
            assert_eq!(a[0], 5);
            Ret {
                eax: stream,
                ..Ret::default()
            }
        });
        (log, vtable, stream)
    }
    #[test]
    fn hkp_constraint_callback_util_fire_constraint_deleted() {
        Diff::new(entry!(0x00d8_5ef0, service_ops::hkpconstraintcallbackutil::hkp_constraint_callback_util_fire_constraint_deleted(Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let (_log, vtable, stream) = listener_setup(e, 0);
        let only = listener(e, vtable);
        let instance = e.mem.alloc(0x40);
        let header = array_of(e, &[only]);
        e.mem.set_u32(instance + 0x20, e.mem.u32(header));
        e.mem.set_u16(instance + 0x24, 1);
        let _records = e.mem.u32(stream + 4);
args![instance].to_vec()
}).run().assert_same();
    }
}

mod hkclassmember {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    const CLASS_GET_MEMBER: u32 = 0x00d4_6f20;
    const CLASS_GET_NUM_MEMBERS: u32 = 0x00d4_6f00;
    const CLASS_GET_OBJECT_SIZE: u32 = 0x00d4_70d0;
    const TYPE_PROPERTIES: u32 = 0x011b_6ab0;
    fn member(e: &mut Engine, kind: u8, subtype: u8, array_size: i16, flags: u16) -> u32 {
        let m = e.mem.alloc(0x18);
        e.mem.set_u8(m + 0xc, kind);
        e.mem.set_u8(m + 0xd, subtype);
        e.mem.set_i16(m + 0xe, array_size);
        e.mem.set_u16(m + 0x10, flags);
        m
    }
    #[test]
    fn hk_class_member_get_size_in_bytes() {
        Diff::new(entry!(0x00d8_6980, service_ops::hkclassmember::hk_class_member_get_size_in_bytes(Ptr) -> i32)).goes_by_address(&[0x00d8_6940]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x011b_6000, 0x1000);
        for kind in 0..0x22u32 {
            e.mem
                .set_i16(TYPE_PROPERTIES + kind * 12 + 8, (kind * 10) as i16);
            e.mem
                .set_i16(TYPE_PROPERTIES + kind * 12 + 0xa, kind as i16);
        }
        e.register(CLASS_GET_OBJECT_SIZE, |e, a| Ret {
            eax: e.mem.u32(a[0] + 8),
            ..Ret::default()
        });
        e.register(CLASS_GET_NUM_MEMBERS, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x1c),
            ..Ret::default()
        });
        e.register(CLASS_GET_MEMBER, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x18) + a[1] * 0x18,
            ..Ret::default()
        });

        let single = member(e, 4, 0, 0, 0);
        let _array = member(e, 4, 0, 5, 0);
        let _negative = member(e, 0x21, 0, -2, 0);
args![single].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_class_member_get_array_member_size() {
        Diff::new(entry!(0x00d8_6b40, service_ops::hkclassmember::hk_class_member_get_array_member_size(Ptr) -> i32)).goes_by_address(&[0x00d8_6b30]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x011b_6000, 0x1000);
        for kind in 0..0x22u32 {
            e.mem
                .set_i16(TYPE_PROPERTIES + kind * 12 + 8, (kind * 10) as i16);
            e.mem
                .set_i16(TYPE_PROPERTIES + kind * 12 + 0xa, kind as i16);
        }
        e.register(CLASS_GET_OBJECT_SIZE, |e, a| Ret {
            eax: e.mem.u32(a[0] + 8),
            ..Ret::default()
        });
        e.register(CLASS_GET_NUM_MEMBERS, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x1c),
            ..Ret::default()
        });
        e.register(CLASS_GET_MEMBER, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x18) + a[1] * 0x18,
            ..Ret::default()
        });

        let class = e.mem.alloc(0x30);
        e.mem.set_u32(class + 8, 0x44);
        let plain = member(e, 0x18, 5, 0, 0);
        let _nested = member(e, 0x18, 0x18, 0, 0);
        let _nested_other = member(e, 0x18, 0x1f, 0, 0);
        let structs = member(e, 0x18, 0x19, 0, 0);
        e.mem.set_u32(structs + 4, class);
args![plain].to_vec()
}).run().assert_same();
    }
}

mod hkpconstraintsolversetup {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn offsets_state(e: &mut Engine, divided: i32, count: u32) -> u32 {
        let state = e.mem.alloc(0x60);
        e.mem.set_u32(state + 0x4c, count);
        e.mem.set_i32(state + 0x1c, divided);
        e.mem.set_u32(state + 0x14, 10);
        e.mem.set_u32(state + 0xc, 0x20);
        state
    }
    #[test]
    fn calc_buffer_size() {
        Diff::new(entry!(0x00d8_89f0, service_ops::hkpconstraintsolversetup::calc_buffer_size(Ptr) -> u32)).goes_by_address(&[0x00d8_83c0,0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{




        let router_object = e.mem.alloc(0x20);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router_object,
            ..Ret::default()
        });
        let state = offsets_state(e, 5 * 0x90, 2);
args![state].to_vec()
}).run().assert_same();
    }

    #[test]
    fn calc_buffer_size_answers_the_lane_offset_for_base_zero_without_freeing() {
        Diff::new(entry!(0x00d8_8aa0, service_ops::hkpconstraintsolversetup::calc_buffer_size_answers_the_lane_offset_for_base_zero_without_freeing(Ptr) -> u32)).goes_by_address(&[0x00d8_83c0,0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{




        let router_object = e.mem.alloc(0x20);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router_object,
            ..Ret::default()
        });
        let state = offsets_state(e, 5 * 0x90, 2);


        assert_eq!(e.call(0x00d8_89f0, &args![state]).u32(), 0x3f0);
args![state].to_vec()
}).run().assert_same();
    }
}

mod hkpconstraintatomutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn install_allocator(e: &mut Engine) -> (Allocations, Allocations) {
        let allocated: Allocations = Rc::new(RefCell::new(Vec::new()));
        let freed: Allocations = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_SLOT);
        e.mem.set_u32(vtable + 8, FREE_SLOT);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sizes = Rc::clone(&allocated);
        e.register_double(ALLOCATE_SLOT, move |e, a| {
            sizes.borrow_mut().push(a[1]);
            let block = e.mem.alloc(a[1]);
            for offset in 0..a[1] {
                e.mem.set_u8(block + offset, 0xcc);
            }
            Ret {
                eax: block,
                ..Ret::default()
            }
        });
        let log = Rc::clone(&freed);
        e.register_double(FREE_SLOT, move |_, a| {
            log.borrow_mut().extend([a[1], a[2]]);
            Ret::default()
        });
        (allocated, freed)
    }
    const ALLOCATE_SLOT: u32 = 0x0900_0001;
    type Allocations = Rc<RefCell<Vec<u32>>>;
    const FREE_SLOT: u32 = 0x0900_0002;
    #[test]
    fn hkp_simple_contact_constraint_atom_util_allocate_atom() {
        Diff::new(entry!(0x00d9_2510, service_ops::hkpconstraintatomutil::hkp_simple_contact_constraint_atom_util_allocate_atom(u32, u32, u32, u32) -> Ptr)).goes_by_address(&[0x00c8_5750,0x00d9_2440]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (_allocated, _) = install_allocator(e);
args![3u32, 1u32, 2u32, 9u32].to_vec()
}).run().assert_same();
    }
}

mod hkpsimplecontactconstraintdata {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const EXPAND_ONE: u32 = 0x00d9_2690;
    const OWNER_ADD_CONSTRAINT_INFO: u32 = 0x00cb_74d0;
    const UPDATE_FATHER_OF_MOVED_ATOM: u32 = 0x00d2_75a0;
    type Seen = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    #[test]
    fn hkp_simple_contact_constraint_data_allocate_contact_point() {
        Diff::new(entry!(0x00d9_2df0, service_ops::hkpsimplecontactconstraintdata::hkp_simple_contact_constraint_data_allocate_contact_point(Ptr, Ptr, Ptr, Ptr) -> i32)).goes_by_address(&[0x00cb_74d0,0x00d9_3140]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let count: u16 = 0;

        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        let data = e.mem.alloc(0x40);
        let atom = e.mem.alloc(0x400);
        e.mem.set_u16(atom + 2, 0x300);
        e.mem.set_u16(atom + 4, count);
        e.mem.set_u16(atom + 6, 4);
        e.mem.set_u8(atom + 0xa, 0x10);
        e.mem.set_u32(data + 0x28, atom);
        e.mem.set_u32(data + 0x24, 0x7777);
        let table = e.mem.alloc(8);
        e.mem.set_u8(table, 0);
        e.mem.set_u8(table + 1, 0xff);
        e.mem.set_u32(data + 0xc, table);
        e.mem.set_u32(data + 0x10, 2);
        e.mem.set_u32(data + 0x14, 8);
        let log = Rc::clone(&seen);
        e.register_double(EXPAND_ONE, move |_, a| {
            log.borrow_mut().push((EXPAND_ONE, a.to_vec()));
            a[0].into_ret()
        });
        for address in [OWNER_ADD_CONSTRAINT_INFO, UPDATE_FATHER_OF_MOVED_ATOM] {
            let log = Rc::clone(&seen);
            e.register_double(address, move |e, a| {
                let mut words = a.to_vec();
                if address == OWNER_ADD_CONSTRAINT_INFO {
                    words.extend((0..4).map(|i| e.mem.u32(a[2] + 4 * i)));
                }
                log.borrow_mut().push((address, words));
                Ret::default()
            });
        }
        let ( _seen, data, _atom) = (seen, data, atom);
        let outputs = e.mem.alloc(8);
args![data, 0x5000u32, outputs, outputs + 4].to_vec()
}).run().assert_same();
    }
}

mod hkkdtree {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const LARGEST_FLOAT: u32 = 0x0104_da48;
    const LOWEST_FLOAT: u32 = 0x0104_e148;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const NOT_OWNED: u32 = 0x8000_0000;
    fn cinfo(e: &mut Engine, count: u32, divisor: u8, extra: u8) -> u32 {
        let cinfo = e.mem.alloc(0x30);
        e.mem.set_u32(cinfo, count);
        e.mem.set_u8(cinfo + 4, divisor);
        e.mem.set_u8(cinfo + 5, extra);
        for lane in 0..4 {
            e.mem.set_u32(cinfo + 0x10 + 4 * lane, 0x100 + lane);
            e.mem.set_u32(cinfo + 0x20 + 4 * lane, 0x200 + lane);
        }
        cinfo
    }
    fn memory(e: &mut Engine) -> (Calls, Calls) {
        let frees: Calls = Rc::default();
        let reserves: Calls = Rc::default();
        e.put_vtable(ALLOCATOR_VTABLE, &[0, 0, 0, 0, FREE_TARGET]);
        let sink = Rc::clone(&frees);
        e.register_double(FREE_TARGET, move |_, a| {
            sink.borrow_mut().push(a[1..].to_vec());
            Ret::default()
        });
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sink = Rc::clone(&reserves);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            sink.borrow_mut().push(a.to_vec());
            let data = e.mem.alloc(a[2] * a[3]);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
        (frees, reserves)
    }
    const ALLOCATOR_VTABLE: u32 = 0x4400_5100;
    type Calls = Rc<RefCell<Vec<Vec<u32>>>>;
    const FREE_TARGET: u32 = 0x4400_5001;
    #[test]
    fn hk_kd_tree_reset() {
        Diff::new(entry!(
            0x00d9_78d0,
            service_ops::hkkdtree::hk_kd_tree_reset(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00d9_7770, 0x00c8_5750, 0x00c9_08c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0104_d000, 0x2000);
            e.mem.set_u32(LARGEST_FLOAT, 0x7f7f_ffee);
            e.mem.set_u32(LOWEST_FLOAT, 0xff7f_ffee);

            let (_, _reserves) = memory(e);
            let tree = e.mem.alloc(0x50);
            e.mem.set_u32(tree + 8, NOT_OWNED);
            e.mem.set_u32(tree + 0x24, NOT_OWNED);
            let info = cinfo(e, 8, 2, 1);
            args![tree, info].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_97_the_two_fraction_getters_around_the_dispatcher {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{service_ops, HAVOK};
    fn dispatch_fixture(e: &mut Engine) -> (u32, u32, u32) {
        let dispatcher = e.mem.alloc(0xc00);
        e.mem.set_u8(dispatcher + 32 * (3 + 0xd) + 5, 2);
        e.mem.set_u32(dispatcher + 0x9ac + 2 * 0x14, 0x0900_0400);
        let shape = e.mem.alloc(0x20);
        e.mem.set_u32(shape + 0xc, 5);
        let arg = e.mem.alloc(0x10);
        e.mem.set_u32(arg, shape);

        e.put_vtable(0x0900_0300, &[0, 0x0900_0304]);
        let checker = e.mem.alloc(0x10);
        e.mem.set_u32(checker, 0x0900_0300);
        let flag = e.mem.alloc(8);
        e.mem.set_u8(flag, 1);
        e.register_double(0x0900_0304, move |_, _| Ret {
            eax: flag,
            ..Ret::default()
        });
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0xc, checker);
        e.mem.set_u32(this + 0x10, 0x11);
        e.mem.set_u32(this + 0x14, 0x22);
        e.mem.set_u32(this + 0x18, 0x9999);
        e.mem.set_u32(this + 0x1c, 3);
        e.mem.set_u32(this + 0x20, dispatcher);
        (this, arg, flag)
    }
    #[test]
    fn the_two_fraction_getters_around_the_dispatcher() {
        Diff::new(entry!(0x00d9_a480, service_ops::support_97_the_two_fraction_getters_around_the_dispatcher::the_two_fraction_getters_around_the_dispatcher(Ptr, u32) -> f32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (this, arg, _) = dispatch_fixture(e);
        e.register(0x0900_0400, |_, _| Ret::default());
        let fractions = e.mem.alloc(0x10);
        e.mem.set_f32(fractions + 4, 0.25);
        e.mem.set_u32(this + 0x10, fractions);
        let holder = e.mem.alloc(0x40);
        e.mem.set_u32(holder + 0x20, arg);
        assert_eq!(e.call(0x00d9_a4a0, &args![this, holder]).f32(), 0.25);

        let other = e.mem.alloc(0x20);
        e.mem.set_u32(other + 0xc, arg);
args![this + 4, other].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_two_fraction_getters_around_the_dispatcher_ov2() {
        Diff::new(entry!(0x00d9_a4a0, service_ops::support_97_the_two_fraction_getters_around_the_dispatcher::the_two_fraction_getters_around_the_dispatcher_ov2(Ptr, u32) -> f32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (this, arg, _) = dispatch_fixture(e);
        e.register(0x0900_0400, |_, _| Ret::default());
        let fractions = e.mem.alloc(0x10);
        e.mem.set_f32(fractions + 4, 0.25);
        e.mem.set_u32(this + 0x10, fractions);
        let holder = e.mem.alloc(0x40);
        e.mem.set_u32(holder + 0x20, arg);
args![this, holder].to_vec()
}).run().assert_same();
    }
}

mod hkbsdsocket {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{service_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const CLOSE_SOCKET: u32 = 0x00ee_6d44;
    const HANDLE: u32 = 0x20;
    fn answer(e: &mut Engine, address: u32, value: u32) {
        e.register_double(address, move |_, _| Ret {
            eax: value,
            ..Ret::default()
        });
    }
    fn socket_object(e: &mut Engine, handle: u32) -> u32 {
        answer(e, CLOSE_SLOT_DOUBLE, 0);
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x10, CLOSE_SLOT_DOUBLE);
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        e.mem.set_u32(object + HANDLE, handle);
        object
    }
    const CLOSE_SLOT_DOUBLE: u32 = 0x0900_0010;
    const BASE_CONSTRUCT: u32 = 0x00d2_b850;
    const CREATE_SOCKET: u32 = 0x00ee_6d4a;
    const VTABLE: u32 = 0x010d_5030;
    const BIND: u32 = 0x00ee_6d98;
    const GET_HOST_NAME: u32 = 0x00ee_6d8c;
    const HOST_TO_NET_SHORT: u32 = 0x00ee_6d74;
    const LISTEN: u32 = 0x00ee_6d92;
    const MEM_COPY: u32 = 0x00cb_1260;
    const MEM_SET: u32 = 0x00cb_1280;
    const NO_SOCKET: u32 = 0xffff_ffff;
    const REPORT_SINK: u32 = 0x0126_8360;
    const SET_SOCKET_OPTION: u32 = 0x00ee_6d9e;
    const STRING_BUF_ASSIGN: u32 = 0x00d6_1c10;
    const STRING_BUF_CONSTRUCT: u32 = 0x00cb_bd80;
    const STRING_BUF_DESTRUCT: u32 = 0x00cb_bd40;
    const STRING_BUF_FORMAT: u32 = 0x00d6_1d00;
    const TEXT_BUILDER_APPEND: u32 = 0x00cc_01c0;
    const TEXT_BUILDER_APPEND_INT: u32 = 0x00cc_0280;
    const TEXT_BUILDER_APPEND_STRING_BUF: u32 = 0x00cc_05f0;
    const TEXT_BUILDER_CONSTRUCT: u32 = 0x00cb_1600;
    const TEXT_BUILDER_DESTRUCT: u32 = 0x00cc_00e0;
    fn capture(e: &mut Engine, address: u32, index: usize, length: u32, value: u32) -> Seen {
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&seen);
        e.register_double(address, move |e, a| {
            *sink.borrow_mut() = e.mem.bytes(a[index], length);
            Ret {
                eax: value,
                ..Ret::default()
            }
        });
        seen
    }
    fn memory_doubles(e: &mut Engine) {
        e.register_double(MEM_SET, |e, a| {
            for i in 0..a[2] {
                e.mem.set_u8(a[0] + i, a[1] as u8);
            }
            Ret::default()
        });
        e.register_double(MEM_COPY, |e, a| {
            for i in 0..a[2] {
                let byte = e.mem.u8(a[1] + i);
                e.mem.set_u8(a[0] + i, byte);
            }
            Ret::default()
        });
        answer(e, HOST_TO_NET_SHORT, 0x5000);
    }
    fn text_doubles(e: &mut Engine, verdict: u32) {
        answer(e, SINK_SLOT_DOUBLE, verdict);
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, SINK_SLOT_DOUBLE);
        let sink = e.mem.alloc(8);
        e.mem.set_u32(sink, vtable);
        e.mem.set_u32(REPORT_SINK, sink);
        for address in [
            TEXT_BUILDER_APPEND,
            TEXT_BUILDER_APPEND_STRING_BUF,
            TEXT_BUILDER_APPEND_INT,
        ] {
            e.register_double(address, |_, a| Ret {
                eax: a[0],
                ..Ret::default()
            });
        }
        for address in [
            TEXT_BUILDER_CONSTRUCT,
            TEXT_BUILDER_DESTRUCT,
            STRING_BUF_CONSTRUCT,
            STRING_BUF_DESTRUCT,
            STRING_BUF_ASSIGN,
            STRING_BUF_FORMAT,
        ] {
            answer(e, address, 0);
        }
    }
    const SINK_SLOT_DOUBLE: u32 = 0x0900_0020;
    type Seen = Rc<RefCell<Vec<u8>>>;
    #[test]
    fn destructor() {
        Diff::new(entry!(
            0x00da_3080,
            service_ops::hkbsdsocket::destructor(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            answer(e, CLOSE_SOCKET, 0);
            let socket = socket_object(e, 7);
            args![socket].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn construct() {
        Diff::new(entry!(0x00da_30a0, service_ops::hkbsdsocket::construct(Ptr, u32) -> Ptr))
            .goes_by_address(&[0x00d2_b850])
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                answer(e, BASE_CONSTRUCT, 0);
                answer(e, CREATE_SOCKET, 12);
                answer(e, CLOSE_SLOT_DOUBLE, 0);
                e.mem.set_u32(VTABLE + 0x10, CLOSE_SLOT_DOUBLE);
                let this = e.mem.alloc(0x40);
                args![this, 6u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_bsd_socket_listen() {
        Diff::new(
            entry!(0x00da_30d0, service_ops::hkbsdsocket::hk_bsd_socket_listen(Ptr, u32) -> u32),
        )
        .goes_by_address(&[
            0x00da_2de0,
            0x00cb_1600,
            0x00cc_01c0,
            0x00cc_05f0,
            0x00cc_00e0,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            memory_doubles(e);
            text_doubles(e, 0);
            answer(e, CREATE_SOCKET, 4);
            answer(e, SET_SOCKET_OPTION, 0);
            answer(e, GET_HOST_NAME, 0);
            answer(e, LISTEN, 0);
            let _bound = capture(e, BIND, 1, 8, 0);
            answer(e, HOST_TO_NET_SHORT, 0x901f);
            let socket = socket_object(e, NO_SOCKET);
            args![socket, 8080u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_98_the_agent_is_registered_with_the_table_minus_one_and_nine {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const REGISTER_AGENT: u32 = 0x00cf_bd60;
    #[test]
    fn the_agent_is_registered_with_the_table_minus_one_and_nine() {
        Diff::new(entry!(0x00da_7020, service_ops::support_98_the_agent_is_registered_with_the_table_minus_one_and_nine::the_agent_is_registered_with_the_table_minus_one_and_nine(u32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let seen = Rc::new(RefCell::new(Vec::new()));
        let log = seen.clone();
        e.register_double(REGISTER_AGENT, move |e, a| {
            let words: Vec<u32> = (0..0xc).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            log.borrow_mut()
                .push((a[0], a[2], a[3], words, e.mem.u8(a[1] + 0x30)));
            Ret::default()
        });
args![0x9000u32].to_vec()
}).goes_by_address(&[0x00da_6fd0]).run().assert_same();
    }
}

mod hkpgsk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{service_ops, HAVOK};
    const ABS_MASK: u32 = 0x0101_7d10;
    const BIG_FLOAT: u32 = 0x0104_da48;
    const HALF: u32 = 0x0101_6248;
    const MASK_TABLE: u32 = 0x010c_b438;
    const MINUS_ONE: u32 = 0x0101_2054;
    const NEAR_ZERO: u32 = 0x010c_6090;
    const ONES: u32 = 0x010e_c7f0;
    const SIGN_MASK: u32 = 0x010c_44d0;
    const THREE: u32 = 0x0101_7718;
    const TIE_FACTOR: u32 = 0x0102_90f8;
    type Vec4 = [f32; 4];
    const ZERO: u32 = 0x0101_1d78;
    fn st(e: &mut Engine, at: u32, v: Vec4) {
        for (i, lane) in v.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * i as u32, lane);
        }
    }
    const BASE: Vec4 = [0.0, 0.0, 0.0, 0.0];
    const RIGHT: Vec4 = [1.0, 0.0, 0.0, 0.0];
    const UP: Vec4 = [0.0, 1.0, 0.0, 0.0];
    fn constants(e: &mut Engine) {
        e.mem.write(
            MASK_TABLE,
            &[0xff, 0, 1, 0xfa, 2, 0xf9, 0xf8, 0xff, 2, 0, 1, 2, 0],
        );
        for i in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * i, 0x8000_0000);
            e.mem.set_u32(ABS_MASK + 4 * i, 0x7fff_ffff);
            e.mem.set_f32(ONES + 4 * i, 1.0);
        }
        e.mem.set_f32(MINUS_ONE, -1.0);
        e.mem.set_f32(BIG_FLOAT, f32::from_bits(0x7f7f_ffee));
        e.mem.set_f32(ZERO, 0.0);
        e.mem.set_f32(THREE, 3.0);
        e.mem.set_f32(HALF, 0.5);
    }
    fn triangle(e: &mut Engine, at: u32, p0: Vec4, p1: Vec4, p2: Vec4) {
        st(e, at, p0);
        st(e, at + 0x10, p1);
        st(e, at + 0x20, p2);
    }
    #[test]
    fn find_closest_triangle() {
        Diff::new(
            entry!(0x00da_8fb0, service_ops::hkpgsk::find_closest_triangle(Ptr, Ptr, f32) -> i32),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            constants(e);
            e.mem.set_f32(NEAR_ZERO, 1e-6);
            e.mem.set_f64(TIE_FACTOR, 1.1);
            let tri = e.mem.alloc(0x40);
            triangle(e, tri, BASE, RIGHT, UP);
            st(e, tri + 0x30, [0.0, 0.0, 1.0, 0.0]);
            let point = e.mem.alloc(0x10);
            let one = 1.0f32.to_bits();

            st(e, point, [0.0, 0.0, 1.0, 0.0]);
            args![tri, point, one].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpgskfagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const REGISTER_AGENT: u32 = 0x00cf_bbe0;
    #[test]
    fn registers_the_entry_for_the_convex_shape_types() {
        Diff::new(entry!(
            0x00da_cca0,
            service_ops::hkpgskfagent::registers_the_entry_for_the_convex_shape_types(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let seen = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&seen);
            e.register_double(REGISTER_AGENT, move |e, a| {
                let mut words = a.to_vec();
                words.extend((0..4).map(|word| e.mem.u32(a[1] + 4 * word)));
                words.push(u32::from(e.mem.u8(a[1] + 0x10)));
                words.push(u32::from(e.mem.u8(a[1] + 0x11)));
                sink.borrow_mut().push(words);
                Ret::default()
            });
            args![0x5000u32].to_vec()
        })
        .goes_by_address(&[0x00da_cc70])
        .run()
        .assert_same();
    }
}

mod hkpboxboxmanifold {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{service_ops, HAVOK};
    const COUNT: u32 = 0x21;
    fn key(e: &mut Engine, a: u8, b: u8) -> u32 {
        let key = e.mem.alloc(8);
        e.mem.set_u8(key, a);
        e.mem.set_u8(key + 1, b);
        e.mem.set_u16(key + 2, 0x5a5a);
        key
    }
    fn manifold(e: &mut Engine, ids: &[(u8, u8)]) -> u32 {
        let manifold = e.mem.alloc(0x30);
        for (i, (a, b)) in ids.iter().enumerate() {
            e.mem.set_u8(manifold + 4 * i as u32, *a);
            e.mem.set_u8(manifold + 4 * i as u32 + 1, *b);
            e.mem.set_u16(manifold + 4 * i as u32 + 2, 0x100 + i as u16);
        }
        e.mem.set_u8(manifold + COUNT, ids.len() as u8);
        manifold
    }
    #[test]
    fn hkp_box_box_manifold_add_point() {
        Diff::new(entry!(0x00db_0960, service_ops::hkpboxboxmanifold::hkp_box_box_manifold_add_point(Ptr, u32, u32, Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let m = manifold(e, &[(1, 2)]);
        let fresh = key(e, 9, 9);
args![m, 0u32, 0u32, fresh].to_vec()
}).run().assert_same();
    }
}

mod hkcrc32streamwriter {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{service_ops, HAVOK};

    #[test]
    fn hk_crc32_stream_writer_write() {
        Diff::new(entry!(0x00db_7810, service_ops::hkcrc32streamwriter::hk_crc32_stream_writer_write(Ptr, Ptr, i32) -> i32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let writer = e.mem.alloc(0x10);
        let text = e.mem.alloc(16);
        e.mem.set_cstr(text, b"123456789");
        assert_eq!(e.call(0x00db_7870, &args![writer, 0u32]).u32(), writer);
        assert_eq!(e.mem.u16(writer + 6), 1);
        assert_eq!(e.mem.u32(writer), 0x010d_538c);
        assert_eq!(e.mem.u32(writer + 8), 0xffff_ffff);
args![writer, text, 9u32].to_vec()
}).run().assert_same();
    }
}

mod hkversionpatchmanager {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    fn install_allocator_by_size(e: &mut Engine, blocks: &'static [(u32, u32)]) -> u32 {
        for (_, block) in blocks {
            if *block != 0 {
                e.map(*block, 0x100);
            }
        }
        e.put_vtable(0x0900_0000, &[0, 0x0900_0100]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x0900_0000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(0x00c8_5750, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(0x0900_0100, move |_, a| Ret {
            eax: blocks
                .iter()
                .find(|(size, _)| *size == a[1])
                .map_or(0, |(_, block)| *block),
            ..Ret::default()
        });
        allocator
    }
    #[test]
    fn allocates_the_object_and_sets_it_up() {
        Diff::new(entry!(0x00db_a1e0, service_ops::hkversionpatchmanager::allocates_the_object_and_sets_it_up() -> Ptr)).goes_by_address(&[0x00c8_5750,0x00db_8540]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        install_allocator_by_size(e, &[(0x24, 0x0800_0000), (0x2c, 0x0801_0000)]);
        e.register(0x00cb_2030, |_, _| Ret::default());
        e.register(0x00d8_7790, |_, _| Ret::default());
args![].to_vec()
}).run().assert_same();
    }
}

mod hkdataobjectnative {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use engine_typed::havok::service_ops::layouts::{HkDataClassNative, HkDataWorldNative};
    use std::cell::RefCell;
    use std::rc::Rc;
    const CLASS_ACCESSOR_COPY: u32 = 0x00d8_73d0;
    const ERROR_OBJECT: u32 = 0x0126_8360;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const STREAM_CONSTRUCT: u32 = 0x00cb_1600;
    const STREAM_DESTRUCT: u32 = 0x00cc_00e0;
    const STREAM_WRITE_POINTER: u32 = 0x00cc_0120;
    const STREAM_WRITE_TEXT: u32 = 0x00cc_01c0;
    const FIND_CLASS_DOUBLE: u32 = 0x0910_0005;
    fn install_allocator(e: &mut Engine) -> u32 {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_DOUBLE);
        e.mem.set_u32(vtable + 8, FREE_SLOT_DOUBLE);
        e.mem.set_u32(vtable + 0x10, FREE_SIZED_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        stub(e, MEMORY_ROUTER, router);
        e.register(ALLOCATE_DOUBLE, |e, a| {
            answer(if a[1] == 0xdead { 0 } else { e.mem.alloc(a[1]) })
        });
        stub(e, FREE_SLOT_DOUBLE, 0);
        stub(e, FREE_SIZED_DOUBLE, 0);
        allocator
    }
    fn install_pair_copy(e: &mut Engine) -> PairLog {
        let log: PairLog = Rc::new(RefCell::new(Vec::new()));
        let pairs = Rc::clone(&log);
        e.register_double(CLASS_ACCESSOR_COPY, move |e, a| {
            let pair = (e.mem.u32(a[1]), e.mem.u32(a[1] + 4));
            pairs.borrow_mut().push(pair);
            e.mem.set_u32(a[0], pair.0);
            e.mem.set_u32(a[0] + 4, pair.1);
            answer(a[0])
        });
        log
    }
    fn install_reporting(e: &mut Engine) -> u32 {
        stub(e, STREAM_CONSTRUCT, 0);
        e.register(STREAM_WRITE_TEXT, |_, a| answer(a[0]));
        e.register(STREAM_WRITE_POINTER, |_, a| answer(a[0]));
        stub(e, STREAM_DESTRUCT, 0);
        let error_object = object_with(e, &[(0xc, REPORT_DOUBLE)]);
        e.mem.set_u32(ERROR_OBJECT, error_object);
        stub(e, REPORT_DOUBLE, 0);
        error_object
    }
    fn object_with(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x80);
        for (offset, target) in slots {
            e.mem.set_u32(vtable + offset, *target);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }
    const ALLOCATE_DOUBLE: u32 = 0x0910_0001;
    const FREE_SIZED_DOUBLE: u32 = 0x0910_0003;
    const FREE_SLOT_DOUBLE: u32 = 0x0900_0011;
    type PairLog = Rc<RefCell<Vec<(u32, u32)>>>;
    const REPORT_DOUBLE: u32 = 0x0910_0004;
    fn answer(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    fn stub(e: &mut Engine, address: u32, eax: u32) {
        e.register_double(address, move |_, _| answer(eax));
    }
    const CLASS_GET_NAME: u32 = 0x00d4_6d40;
    const CLASS_GET_OBJECT_SIZE: u32 = 0x00d4_70d0;
    const DATA_CLASS_GET_NAME: u32 = 0x00db_a680;
    const MEMORY_SET: u32 = 0x00cb_1280;
    const REGISTRY_SINGLETON: u32 = 0x0126_8b08;
    const FINISH_DOUBLE: u32 = 0x0910_0009;
    const OTHER_SLOT_DOUBLE: u32 = 0x0910_0007;
    const SLOT_DOUBLE: u32 = 0x0910_0006;
    fn install_class_names(e: &mut Engine) {
        e.register(CLASS_GET_NAME, |_, a| answer(a[0] + 0x5000));
    }
    const CLASS_GET_DECLARED_MEMBER: u32 = 0x00d4_6f80;
    const CLASS_GET_MEMBER: u32 = 0x00d4_6f20;
    fn class_native(e: &mut Engine, hk_class: u32, world: u32) -> u32 {
        let class = e.mem.alloc(0x14);
        e.mem.set_u32(class + 0xc, hk_class);
        e.mem.set_u32(class + 0x10, world);
        class
    }
    fn member_record(e: &mut Engine, name: u32, member_type: u8, subtype: u8, flags: u16) -> u32 {
        let member = e.mem.alloc(0x20);
        e.mem.set_u32(member, name);
        e.mem.set_u8(member + 0xc, member_type);
        e.mem.set_u8(member + 0xd, subtype);
        e.mem.set_u16(member + 0x10, flags);
        member
    }
    #[test]
    fn hk_data_world_native_wrap_object() {
        Diff::new(entry!(
            0x00db_b4f0,
            service_ops::hkdataobjectnative::hk_data_world_native_wrap_object(
                Ptr<HkDataWorldNative>,
                u32,
                u32,
            ) -> u32
        ))
        .goes_by_address(&[0x00db_b260])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            install_allocator(e);
            install_reporting(e);
            let _pairs = install_pair_copy(e);
            let world = object_with(e, &[(0x24, FIND_CLASS_DOUBLE)]);
            args![world, 0x7000u32, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_world_native_new_object() {
        Diff::new(entry!(
            0x00db_b680,
            service_ops::hkdataobjectnative::hk_data_world_native_new_object(
                Ptr<HkDataWorldNative>,
                Ptr,
            ) -> u32
        ))
        .goes_by_address(&[0x00db_a680, 0x00d4_70d0, 0x00c8_5750, 0x00db_b260])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            install_allocator(e);
            install_reporting(e);
            install_class_names(e);
            let _pairs = install_pair_copy(e);
            e.register(DATA_CLASS_GET_NAME, |_, a| answer(a[0] + 0x100));
            stub(e, CLASS_GET_OBJECT_SIZE, 0x20);
            stub(e, MEMORY_SET, 0);
            stub(e, FINISH_DOUBLE, 0);

            let class_registry = object_with(e, &[(0x10, SLOT_DOUBLE)]);
            stub(e, SLOT_DOUBLE, 0x6000);
            let entry = e.mem.alloc(0x10);
            e.mem.set_u32(entry + 4, FINISH_DOUBLE);
            let vtable_registry = object_with(e, &[(0x1c, OTHER_SLOT_DOUBLE)]);
            stub(e, OTHER_SLOT_DOUBLE, entry);
            let singleton = object_with(e, &[(0xc, FIND_CLASS_DOUBLE)]);
            e.mem.set_u32(REGISTRY_SINGLETON, singleton);
            stub(e, FIND_CLASS_DOUBLE, vtable_registry);
            let world_find = 0x0910_000a;
            let world = object_with(e, &[(0x24, world_find)]);
            let registered = e.mem.alloc(0x20);
            e.mem.set_u32(registered + 0xc, 0x6500);
            stub(e, world_find, registered);
            e.mem.set_u32(world + 8, class_registry);
            args![world, 0x9000u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_class_native_get_declared_member_info() {
        Diff::new(entry!(
            0x00db_bfa0,
            service_ops::hkdataobjectnative::hk_data_class_native_get_declared_member_info(
                Ptr<HkDataClassNative>,
                u32,
                u32,
            )
                -> u32
        ))
        .goes_by_address(&[0x00d4_6f80, 0x00db_be80])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let this = class_native(e, 0x6000, 0);
            let member = member_record(e, 0x9100, 4, 0, 0x400);
            e.register_double(CLASS_GET_DECLARED_MEMBER, move |_, a| {
                answer(if a[1] == 1 { member } else { 0 })
            });
            e.register_double(CLASS_GET_MEMBER, move |_, a| {
                answer(if a[1] == 2 { member } else { 0 })
            });
            let out = e.mem.alloc(0x14);
            args![this, 1u32, out].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkbinarytagfilewriter {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use engine_typed::havok::service_ops::layouts::{HkMapBase, ListenerCache};
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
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
    fn new_map(e: &mut Engine) -> u32 {
        let map = e.mem.alloc(12);
        e.mem.set_i32(map + 8, -1);
        map
    }
    const ALLOCATOR_BLOCKS: u32 = 0x0900_0200;
    const ALLOCATOR_GROWTH: u32 = 0x0900_0100;
    fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    const DATA_OBJECT_CONSTRUCT: u32 = 0x00db_a760;
    const DATA_OBJECT_CONSTRUCT_COPY: u32 = 0x00db_a780;
    const DATA_OBJECT_DESTRUCT: u32 = 0x00db_a7f0;
    const DATA_OBJECT_GET_HANDLE: u32 = 0x00db_a810;
    const DATA_OBJECT_IS_NULL: u32 = 0x00db_a980;
    fn cached_cache(e: &mut Engine, blocks: u32, listener: u32) -> u32 {
        let cache = e.mem.alloc(0x1c);
        e.mem.set_u32(cache, listener);
        let handles = cache + 4;
        e.mem.set_i32(handles + 8, -1);
        e.call(0x00db_e810, &args![handles, blocks, 0x30u32, 0u32, 1u32]);
        let objects = e.mem.alloc(8);
        let cached = e.mem.alloc(4);
        e.mem.set_u32(cached, 0xabc);
        e.mem.set_u32(objects + 4, cached);
        e.mem.set_u32(cache + 0x10, objects);
        e.mem.set_u32(cache + 0x14, 2);
        e.mem.set_u32(cache + 0x18, 2);
        cache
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
    #[test]
    fn clear_and_free_returns_owned_slots_only() {
        Diff::new(entry!(
            0x00db_e950,
            service_ops::hkbinarytagfilewriter::clear_and_free_returns_owned_slots_only(
                Ptr<HkMapBase>,
                Ptr,
            )
        ))
        .goes_by_address(&[0x00db_e920])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0101_1000, 0x1000);
            e.map(0x010d_6000, 0x1000);

            let (_, blocks) = install_router(e);
            let map = new_map(e);
            e.call(0x00db_e810, &args![map, blocks, 0x100u32, 1u32, 11u32]);
            let _table = e.mem.u32(map);
            args![map, blocks].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn writer_listener_cache_get_cached_data_object() {
        Diff::new(entry!(
            0x00db_ebe0,
            service_ops::hkbinarytagfilewriter::writer_listener_cache_get_cached_data_object(
                Ptr<ListenerCache>,
                Ptr,
                Ptr,
            )
                -> Ptr
        ))
        .goes_by_address(&[0x00db_a980, 0x00db_a810, 0x00db_e8c0, 0x00db_a760])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0101_1000, 0x1000);
            e.map(0x010d_6000, 0x1000);

            let (_, blocks) = install_router(e);
            install_object_handles(e);
            let cache = cached_cache(e, blocks, 0x77);
            let out = e.mem.alloc(4);
            let object = e.mem.alloc(4);

            e.mem.set_u32(object, 0x30);
            args![cache, out, object].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hknativepackfileutils {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    const SECTION_FIRST: u32 = 0x00e0_2f60;
    const SECTION_SECOND: u32 = 0x00e0_3010;
    fn loaded_object(e: &mut Engine) -> u32 {
        let loaded = e.mem.alloc(0x40);
        let headers = e.mem.alloc(0x60);
        e.mem.set_u32(headers + 0x14, 0x10);
        e.mem.set_u32(headers + 0x30 + 0x14, 0x30);
        e.mem.set_u32(loaded + 0x14, headers);
        e.mem.set_u32(loaded + 0x18, 2);
        loaded
    }
    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const RETURN_ONLY: u32 = 0x00a2_9680;
    fn install_allocator(e: &mut Engine) -> u32 {
        e.put_vtable(0x4400_0000, &[0, 0x4500_0004, 0, 0, 0x4500_0010]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x4400_0000);
        let router = e.mem.alloc(0x24);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(0x4500_0004, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register(0x4500_0010, |_, _| Ret::default());
        allocator
    }
    fn unloadable(e: &mut Engine) -> u32 {
        let loaded = e.mem.alloc(0x40);
        let pairs = e.mem.alloc(0x20);
        let with_function = e.mem.alloc(0x10);
        e.mem.set_u32(with_function + 8, 0x4500_0040);
        let without = e.mem.alloc(0x10);
        for (slot, key, value) in [
            (0u32, 0xffff_ffffu32, 0u32),
            (1, 0x1000, with_function),
            (2, 0xffff_ffff, 0),
            (3, 0x2000, without),
        ] {
            e.mem.set_u32(pairs + 8 * slot, key);
            e.mem.set_u32(pairs + 8 * slot + 4, value);
        }
        e.mem.set_u32(loaded, 0xd510_9142);
        e.mem.set_u32(loaded + 8, pairs);
        e.mem.set_u32(loaded + 0xc, 2);
        e.mem.set_u32(loaded + 0x10, 3);
        let headers = e.mem.alloc(0xc0);
        e.mem.set_u32(loaded + 0x14, headers);
        e.mem.set_u32(loaded + 0x18, 2);
        e.mem.set_u32(loaded + 0x1c, 4);
        e.register(0x4500_0040, |_, _| Ret::default());
        e.register(MAP_CLEAR_AND_DEALLOCATE, |_, _| Ret::default());
        e.register(RETURN_ONLY, |_, _| Ret::default());
        loaded
    }
    #[test]
    fn hk_native_resource_get_imports_exports() {
        Diff::new(entry!(
            0x00dc_0ed0,
            service_ops::hknativepackfileutils::hk_native_resource_get_imports_exports(
                Ptr, u32, u32
            )
        ))
        .goes_by_address(&[0x00dc_08f0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(SECTION_FIRST, |_, _| Ret::default());
            e.register(SECTION_SECOND, |_, _| Ret::default());
            let loaded = loaded_object(e);
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 8, loaded);

            args![this, 0x11u32, 0x22u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_native_resource_call_destructors() {
        Diff::new(entry!(
            0x00dc_0ef0,
            service_ops::hknativepackfileutils::hk_native_resource_call_destructors(Ptr)
        ))
        .goes_by_address(&[0x00dc_0de0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let _allocator = install_allocator(e);
            let loaded = unloadable(e);
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this, 0x1111);
            e.mem.set_u32(this + 8, loaded);
            e.mem.set_u32(this + 0xc, 0x1b8);
            e.mem.set_u32(this + 0x10, 0x1b8);
            e.mem.set_u32(this + 0x14, 0x7777);
            e.mem.set_u32(this + 0x18, 0x5555);

            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkversionutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;
    const COPIER_CONSTRUCT: u32 = 0x00e0_3120;
    const COPIER_COPY_OBJECT: u32 = 0x00e0_4920;
    const COPIER_DESTRUCT: u32 = 0x00e0_3160;
    const LAYOUT_CONSTRUCT_FROM_RULES: u32 = 0x00dc_1680;
    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
    const MAP_DESTRUCT: u32 = 0x00a2_9680;
    const MAP_INSERT: u32 = 0x00cb_1870;
    const MAP_RESERVE: u32 = 0x00cb_1fe0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEM_CPY: u32 = 0x00cb_1260;
    const OSTREAM_CONSTRUCT_FROM_ARRAY: u32 = 0x00cc_0630;
    const OSTREAM_DESTRUCT: u32 = 0x00cc_00e0;
    const RELOCATION_INFO_DESTRUCT: u32 = 0x00e0_28e0;
    type Events = Rc<RefCell<Vec<(&'static str, Vec<u32>)>>>;
    fn install_copy_doubles(
        e: &mut Engine,
        events: &Events,
        bytes_per_copy: u32,
    ) -> Rc<RefCell<Vec<Vec<u32>>>> {
        let stream_array = Rc::new(Cell::new(0u32));
        let kept = stream_array.clone();
        let log = events.clone();
        e.register_double(OSTREAM_CONSTRUCT_FROM_ARRAY, move |e, a| {
            log.borrow_mut().push(("stream", a.to_vec()));
            kept.set(a[1]);
            e.mem.set_u32(a[0] + 8, 0x7a7a_0000);
            Ret::default()
        });
        for (address, tag) in [
            (LAYOUT_CONSTRUCT_FROM_RULES, "layout"),
            (MAP_RESERVE, "map_reserve"),
            (MAP_INSERT, "map_insert"),
            (MAP_CLEAR_AND_DEALLOCATE, "map_clear"),
            (MAP_DESTRUCT, "map_destruct"),
            (COPIER_DESTRUCT, "copier_destruct"),
            (RELOCATION_INFO_DESTRUCT, "relocations_destruct"),
            (OSTREAM_DESTRUCT, "stream_destruct"),
            (COPIER_CONSTRUCT, "copier"),
        ] {
            tag_calls(e, events, address, tag, 0);
        }
        e.register_double(MEM_CPY, {
            let log = events.clone();
            move |e, a| {
                log.borrow_mut().push(("memcpy", a.to_vec()));
                let bytes = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &bytes);
                Ret::default()
            }
        });
        let copies = Rc::new(RefCell::new(Vec::new()));
        let kept_copies = copies.clone();
        let array = stream_array.clone();
        e.register_double(COPIER_COPY_OBJECT, move |e, a| {
            kept_copies.borrow_mut().push(a.to_vec());
            if bytes_per_copy == 0 {
                return Ret::default();
            }
            let bytes = array.get();
            let size = e.mem.u32(bytes + 4);
            if e.mem.u32(bytes) == 0 {
                let data = e.mem.alloc(256);
                e.mem.set_u32(bytes, data);
                e.mem.set_u32(bytes + 8, 0x4000_0100);
            }
            let data = e.mem.u32(bytes);
            for byte in 0..bytes_per_copy {
                e.mem
                    .set_u8(data + size + byte, (a[1] as u8).wrapping_add(byte as u8));
            }
            e.mem.set_u32(bytes + 4, size + bytes_per_copy);

            let relocations = a[5];
            let fixups = e.mem.alloc(64);
            e.mem.set_u32(relocations, fixups);
            e.mem.set_u32(relocations + 4, 1);
            e.mem.set_u32(fixups, 4);
            e.mem.set_u32(fixups + 4, 0x10);
            let imports = e.mem.alloc(64);
            e.mem.set_u32(relocations + 0xc, imports);
            e.mem.set_u32(relocations + 0x10, 1);
            e.mem.set_u32(imports, 8);
            e.mem.set_u32(imports + 4, 0x99);
            Ret::default()
        });
        copies
    }
    fn install_router(e: &mut Engine, events: &Events) -> (u32, u32) {
        let router = e.mem.alloc(0x20);
        let allocator_b = e.mem.alloc(8);
        let allocator_c = e.mem.alloc(8);
        e.mem.set_u32(router + 0x10, allocator_b);
        e.mem.set_u32(router + 0xc, allocator_c);
        e.mem.set_u32(allocator_b, ROUTER_TABLE_B);
        e.mem.set_u32(allocator_c, ROUTER_TABLE_C);
        let mut table = vec![0u32; 5];
        table[1] = DOUBLES;
        table[4] = DOUBLES + 0x10;
        e.put_vtable(ROUTER_TABLE_B, &table);
        let mut table = vec![0u32; 5];
        table[4] = DOUBLES + 0x20;
        e.put_vtable(ROUTER_TABLE_C, &table);
        let kept = events.clone();
        e.register_double(DOUBLES, move |e, a| {
            kept.borrow_mut().push(("alloc", a.to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        tag_calls(e, events, DOUBLES + 0x10, "free", 0);
        tag_calls(e, events, DOUBLES + 0x20, "free_temporary", 0);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        (allocator_b, allocator_c)
    }
    fn install_sink(e: &mut Engine, events: &Events) -> Ptr {
        let sink = e.mem.alloc(8);
        e.mem.set_u32(sink, SINK_TABLE);
        let mut table = vec![0u32; 6];
        table[4] = DOUBLES + 0x40;
        table[5] = DOUBLES + 0x50;
        e.put_vtable(SINK_TABLE, &table);
        tag_calls(e, events, DOUBLES + 0x40, "sink_block", 0);
        tag_calls(e, events, DOUBLES + 0x50, "sink_import", 0);
        Ptr::new(sink)
    }
    fn object_arrays(e: &mut Engine, count: u32) -> (Ptr, Ptr, Ptr) {
        let records = e.mem.alloc(0x10);
        let record_data = e.mem.alloc(8 * count + 8);
        let offsets = e.mem.alloc(0x10);
        let offset_data = e.mem.alloc(8 * count + 8);
        let indices = e.mem.alloc(0x10);
        let index_data = e.mem.alloc(4 * count + 4);
        for index in 0..count {
            e.mem.set_u32(record_data + 8 * index, 0x100 * (index + 1));
            e.mem
                .set_u32(record_data + 8 * index + 4, 0x200 * (index + 1));
            e.mem.set_u32(offset_data + 8 * index + 4, 0x5000 + index);
            e.mem.set_u32(index_data + 4 * index, index);
        }
        e.mem.set_u32(records, record_data);
        e.mem.set_u32(records + 4, count);
        e.mem.set_u32(offsets, offset_data);
        e.mem.set_u32(offsets + 4, count);
        e.mem.set_u32(indices, index_data);
        e.mem.set_u32(indices + 4, count);
        (Ptr::new(records), Ptr::new(offsets), Ptr::new(indices))
    }
    const DOUBLES: u32 = 0x0064_0000;
    const ROUTER_TABLE_B: u32 = 0x0062_0000;
    const ROUTER_TABLE_C: u32 = 0x0062_1000;
    const SINK_TABLE: u32 = 0x0063_0000;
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
    #[test]
    fn copy_some_objects() {
        Diff::new(entry!(0x00dc_12c0, service_ops::hkversionutil::copy_some_objects(Ptr, Ptr, Ptr, Ptr) -> u32)).goes_by_address(&[0x00cc_0630,0x00c8_5750,0x00dc_1040,0x00e0_28e0,0x00cc_00e0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let events: Events = Rc::new(RefCell::new(Vec::new()));
        let (_allocator, _) = install_router(e, &events);
        let _copies = install_copy_doubles(e, &events, 16);
        let sink = install_sink(e, &events);
        let (records, offsets, indices) = object_arrays(e, 2);
args![indices, records, offsets, sink].to_vec()
}).run().assert_same();
    }
}

mod hkdataobjectdict {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::rc::Rc;
    pub const ADD_REFERENCE: u32 = 0x00c9_0510;
    pub const ARRAY_GROW: u32 = 0x00c9_0940;
    pub const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    pub const DATA_OBJECT_VALUE_AS_INT: u32 = 0x00db_a990;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    pub const MEM_COPY: u32 = 0x00cb_1260;
    pub const MEM_SET: u32 = 0x00ec_61c0;
    pub const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    pub const STRING_DUP: u32 = 0x00cb_1410;
    pub const STRING_FREE: u32 = 0x00cb_13c0;
    pub const STRING_MAP_CONSTRUCT: u32 = 0x00d8_7790;
    pub const STRING_MAP_DESTRUCT: u32 = 0x00d8_77d0;
    pub const STRING_MAP_FIND_ITERATOR: u32 = 0x00d8_7580;
    pub const STRING_MAP_GET_ITERATOR: u32 = 0x00d8_7410;
    pub const STRING_MAP_GET_NEXT: u32 = 0x00d8_7480;
    pub const STRING_MAP_GET_VALUE: u32 = 0x00d8_7440;
    pub const STRING_MAP_GET_WITH_DEFAULT: u32 = 0x00d8_7800;
    pub const STRING_MAP_INSERT: u32 = 0x00d8_74d0;
    pub const STRING_MAP_IS_VALID: u32 = 0x00d8_74b0;
    pub const STRING_MAP_REMOVE: u32 = 0x00d8_7820;
    const SLOT_B: u32 = 0x0900_b004;
    const STUB_A: u32 = 0x0910_0000;
    const STUB_B: u32 = 0x0910_1000;
    fn object_with(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x80);
        for slot in (0..0x80).step_by(4) {
            e.mem.set_u32(vtable + slot, ANY_SLOT);
        }
        e.register(ANY_SLOT, |_, _| Ret::default());
        for &(slot, target) in slots {
            e.mem.set_u32(vtable + slot, target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, vtable);
        object
    }
    fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    fn struct_fixture(e: &mut Engine) -> (u32, u32, [u32; 2], [u32; 2]) {
        basics(e);
        let maps = string_maps(e);
        let (world, tracker) = make_world(e);
        let (a, b) = (text(e, "a"), text(e, "b"));
        put_entry(&maps, tracker + 0x4c, "a", a, a);
        put_entry(&maps, tracker + 0x4c, "b", b, b);
        let class = class_dict(e, world, &[]);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 0x18, class);
        let (first, second) = (stub_object(e, STUB_A, 0x20), stub_object(e, STUB_B, 0x20));
        let records = e.mem.alloc(0x10);
        for (i, (name, array)) in [(a, first), (b, second)].into_iter().enumerate() {
            e.mem.set_u32(records + 8 * i as u32, name);
            e.mem.set_u32(records + 8 * i as u32 + 4, array);
        }
        e.mem.set_u32(this + 0xc, records);
        e.mem.set_u32(this + 0x10, 2);
        e.mem.set_u32(this + 0x14, 2);
        let view = e.mem.alloc(0x14);
        e.mem.set_u32(view + 0xc, this);
        e.mem.set_u32(view + 0x10, 7);
        (this, view, [first, second], [a, b])
    }
    const ANY_SLOT: u32 = 0x0900_f000;
    fn basics(e: &mut Engine) -> (u32, u32, u32) {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE);
        e.mem.set_u32(vtable + 8, FREE);
        e.mem.set_u32(vtable + 0x10, BUFFER_FREE);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, vtable);
        let temp_vtable = e.mem.alloc(0x20);
        e.mem.set_u32(temp_vtable + 0xc, TEMP_ALLOCATE);
        e.mem.set_u32(temp_vtable + 0x10, TEMP_BUFFER_FREE);
        let temp_allocator = e.mem.alloc(8);
        e.mem.set_u32(temp_allocator, temp_vtable);
        let stack = e.mem.alloc(0x2000);
        let block = e.mem.alloc(0x20);
        e.mem.set_u32(block, stack);
        e.mem.set_u32(block + 0xc, temp_allocator);
        e.mem.set_u32(block + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| ret(block));
        e.register(ALLOCATE, |e, a| ret(e.mem.alloc(a[1])));
        e.register(TEMP_ALLOCATE, |e, a| {
            let wanted = e.mem.u32(a[1]);
            ret(e.mem.alloc(wanted))
        });
        for address in [FREE, BUFFER_FREE, TEMP_BUFFER_FREE] {
            e.register(address, |_, _| Ret::default());
        }
        e.register(ARRAY_GROW, |e, a| {
            let capacity = e.mem.u32(a[1] + 8) & 0x3fff_ffff;
            grow(e, a[1], a[2], (capacity * 2).max(4));
            Ret::default()
        });
        e.register(ARRAY_RESERVE, |e, a| {
            grow(e, a[1], a[3], a[2]);
            Ret::default()
        });
        e.register(MEM_COPY, |e, a| {
            for i in 0..a[2] {
                let byte = e.mem.u8(a[1] + i);
                e.mem.set_u8(a[0] + i, byte);
            }
            ret(a[0])
        });
        e.register(MEM_SET, |e, a| {
            for i in 0..a[2] {
                e.mem.set_u8(a[0] + i, a[1] as u8);
            }
            ret(a[0])
        });
        e.register(STRING_DUP, |e, a| {
            let copy = read_text(e, a[0]);
            ret(text(e, &copy))
        });
        for address in [STRING_FREE, ADD_REFERENCE, REMOVE_REFERENCE] {
            e.register(address, |_, _| Ret::default());
        }
        (block, allocator, stack)
    }
    fn class_dict(e: &mut Engine, world: u32, members: &[(u32, u32, u32)]) -> u32 {
        let class = e.mem.alloc(0x40);
        e.mem.set_u32(class + 8, 1);
        e.mem.set_u32(class + 0xc, world);

        let data = e.mem.alloc(0x18 + 0x18 * members.len().max(1) as u32) + 0x18;
        for (i, (name, handle, member_type)) in members.iter().enumerate() {
            let record = data + 0x18 * i as u32;
            e.mem.set_u32(record, *name);
            e.mem.set_u32(record + 4, *handle);
            e.mem.set_u32(record + 0x10, *member_type);
        }
        e.mem.set_u32(class + 0x28, data);
        e.mem.set_u32(class + 0x2c, members.len() as u32);
        e.mem.set_u32(class + 0x30, members.len().max(1) as u32);
        class
    }
    fn make_world(e: &mut Engine) -> (u32, u32) {
        let world = e.mem.alloc(0x0c);
        let tracker = e.mem.alloc(0x88);
        e.mem.set_u32(world + 8, tracker);
        (world, tracker)
    }
    fn put_entry(maps: &StringMaps, map: u32, key: &str, pointer: u32, value: u32) {
        maps.borrow_mut()
            .entry(map)
            .or_default()
            .push((key.to_string(), pointer, value));
    }
    fn string_maps(e: &mut Engine) -> StringMaps {
        let state: StringMaps = Rc::default();
        let maps = Rc::clone(&state);
        e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |e, a| {
            let key = read_text(e, a[1]);
            let found = maps
                .borrow()
                .get(&a[0])
                .and_then(|m| m.iter().find(|entry| entry.0 == key).map(|entry| entry.2));
            ret(found.unwrap_or(a[2]))
        });
        let maps = Rc::clone(&state);
        e.register_double(STRING_MAP_INSERT, move |e, a| {
            let key = read_text(e, a[1]);
            let mut maps = maps.borrow_mut();
            let entries = maps.entry(a[0]).or_default();
            match entries.iter_mut().find(|entry| entry.0 == key) {
                Some(entry) => {
                    entry.1 = a[1];
                    entry.2 = a[2];
                }
                None => entries.push((key, a[1], a[2])),
            }
            Ret::default()
        });
        let maps = Rc::clone(&state);
        e.register_double(STRING_MAP_REMOVE, move |e, a| {
            let key = read_text(e, a[1]);
            if let Some(entries) = maps.borrow_mut().get_mut(&a[0]) {
                entries.retain(|entry| entry.0 != key);
            }
            Ret::default()
        });
        let maps = Rc::clone(&state);
        e.register_double(STRING_MAP_FIND_ITERATOR, move |e, a| {
            let key = read_text(e, a[1]);
            let maps = maps.borrow();
            let entries = maps.get(&a[0]);
            let position = entries.and_then(|m| m.iter().position(|entry| entry.0 == key));
            ret(position.unwrap_or(entries.map_or(0, Vec::len)) as u32)
        });
        e.register(STRING_MAP_GET_ITERATOR, |_, _| ret(0));
        let maps = Rc::clone(&state);
        e.register_double(STRING_MAP_IS_VALID, move |e, a| {
            let length = maps.borrow().get(&a[0]).map_or(0, Vec::len);
            e.mem.set_u8(a[1], u8::from((a[2] as usize) < length));
            Ret::default()
        });
        let maps = Rc::clone(&state);
        e.register_double(STRING_MAP_GET_VALUE, move |_, a| {
            ret(maps.borrow()[&a[0]][a[1] as usize].2)
        });
        e.register(STRING_MAP_GET_NEXT, |_, a| ret(a[1] + 1));
        for address in [STRING_MAP_CONSTRUCT, STRING_MAP_DESTRUCT] {
            e.register(address, |_, _| Ret::default());
        }
        state
    }
    fn stub_object(e: &mut Engine, base: u32, size: u32) -> u32 {
        let vtable = e.mem.alloc(0x80);
        for slot in (0..0x80).step_by(4) {
            e.mem.set_u32(vtable + slot, base + slot);
            e.register(base + slot, |_, _| ret(0x99));
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, vtable);
        object
    }
    fn text(e: &mut Engine, text: &str) -> u32 {
        let block = e.mem.alloc(text.len() as u32 + 1);
        for (i, byte) in text.bytes().enumerate() {
            e.mem.set_u8(block + i as u32, byte);
        }
        block
    }
    const ALLOCATE: u32 = 0x0900_e004;
    const BUFFER_FREE: u32 = 0x0900_e010;
    const FREE: u32 = 0x0900_e008;
    type StringMaps = Rc<RefCell<HashMap<u32, Vec<(String, u32, u32)>>>>;
    const TEMP_ALLOCATE: u32 = 0x0900_e10c;
    const TEMP_BUFFER_FREE: u32 = 0x0900_e110;
    fn grow(e: &mut Engine, array: u32, element_size: u32, capacity: u32) {
        let data = e.mem.u32(array);
        let size = e.mem.u32(array + 4);
        let block = e.mem.alloc(capacity * element_size);
        for i in 0..size * element_size {
            let byte = e.mem.u8(data + i);
            e.mem.set_u8(block + i, byte);
        }
        e.mem.set_u32(array, block);
        e.mem.set_u32(array + 8, capacity);
    }
    fn read_text(e: &Engine, address: u32) -> String {
        let mut out = String::new();
        let mut at = address;
        while e.mem.u8(at) != 0 {
            out.push(char::from(e.mem.u8(at)));
            at += 1;
        }
        out
    }
    #[test]
    fn struct_array_implementation_set_object() {
        Diff::new(entry!(
            0x00dc_b1c0,
            service_ops::hkdataobjectdict::struct_array_implementation_set_object(u32, i32, u32)
        ))
        .goes_by_address(&[0x00dc_af70])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let (this, _, _arrays, _names) = struct_fixture(e);
            for base in [STUB_A, STUB_B] {
                e.register(base + 4, |_, _| ret(1));
            }
            e.register(DATA_OBJECT_VALUE_AS_INT, |_, _| ret(0x55));
            let value = e.mem.alloc(8);
            e.mem.set_u32(value, 0x31);
            e.mem.set_u32(value + 4, 0x32);
            e.register_double(SLOT_B, move |_, _| ret(value));
            let source = object_with(e, 0x20, &[(0xc, SLOT_B)]);
            args![this, 5i32, source].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_98_a_leading_sign_and_point_are_a_number {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const NO_NUMBER: u32 = 0x0101_2054;
    const READ_CHARACTER: u32 = 0x00cb_1550;
    const TEXT_TO_FLOAT: u32 = 0x00ec_df2d;
    const MARK_DOUBLE: u32 = 0x0072_001c;
    const READ_DOUBLE: u32 = 0x0072_0010;
    const REWIND_DOUBLE: u32 = 0x0072_0020;
    const SKIP_DOUBLE: u32 = 0x0072_0014;
    type Shared = Rc<RefCell<Stream>>;
    struct Stream {
        data: Vec<u8>,
        position: usize,
        mark: usize,
        log: Vec<String>,
    }
    fn set_up_number_reading(e: &mut Engine) {
        e.map(NO_NUMBER, 8);
        e.mem.set_f32(NO_NUMBER, -1.0);

        e.register_double(TEXT_TO_FLOAT, |e, a| {
            let text = String::from_utf8(e.mem.cstr(a[0])).unwrap();
            Ret {
                st0: text.parse::<f64>().unwrap(),
                ..Ret::default()
            }
        });
    }
    #[test]
    fn a_leading_sign_and_point_are_a_number() {
        Diff::new(entry!(0x00dc_c3b0, service_ops::support_98_a_leading_sign_and_point_are_a_number::a_leading_sign_and_point_are_a_number(u32) -> f32)).goes_by_address(&[0x00dc_c1b0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let text: &[u8] = b"-.5";

        let stream: Shared = Rc::new(RefCell::new(Stream {
            data: text.to_vec(),
            position: 0,
            mark: 0,
            log: Vec::new(),
        }));
        e.put_vtable(
            0x0072_1000,
            &[
                0,
                0,
                0,
                0,
                READ_DOUBLE,
                SKIP_DOUBLE,
                0,
                MARK_DOUBLE,
                REWIND_DOUBLE,
            ],
        );
        let reader = e.mem.alloc(8);
        e.mem.set_u32(reader, 0x0072_1000);
        let s = Rc::clone(&stream);
        e.register_double(READ_DOUBLE, move |e, a| {
            let mut s = s.borrow_mut();
            let wanted = a[2] as usize;
            let available = s.data.len() - s.position;
            let n = wanted.min(available);
            for i in 0..n {
                let byte = s.data[s.position + i];
                e.mem.set_u8(a[1] + i as u32, byte);
            }
            s.position += n;
            s.log.push(format!("read {wanted} -> {n}"));
            Ret {
                eax: n as u32,
                ..Ret::default()
            }
        });
        let s = Rc::clone(&stream);
        e.register_double(SKIP_DOUBLE, move |_, a| {
            let mut s = s.borrow_mut();
            s.position += a[1] as usize;
            s.log.push(format!("skip {}", a[1]));
            Ret::default()
        });
        let s = Rc::clone(&stream);
        e.register_double(MARK_DOUBLE, move |_, a| {
            let mut s = s.borrow_mut();
            s.mark = s.position;
            s.log.push(format!("mark {}", a[1]));
            Ret::default()
        });
        let s = Rc::clone(&stream);
        e.register_double(REWIND_DOUBLE, move |_, _| {
            let mut s = s.borrow_mut();
            s.position = s.mark;
            s.log.push("rewind".to_string());
            Ret::default()
        });
        let s = Rc::clone(&stream);
        e.register_double(READ_CHARACTER, move |_, _| {
            let mut s = s.borrow_mut();
            let value = match s.data.get(s.position) {
                Some(&byte) => i32::from(byte as i8) as u32,
                None => 0xffff_ffff,
            };
            s.position += 1;
            Ret {
                eax: value,
                ..Ret::default()
            }
        });
        let ( reader, _) = (reader, stream);
        set_up_number_reading(e);
args![reader].to_vec()
}).run().assert_same();
    }
}

mod hkfreelist {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{service_ops, HAVOK};
    fn allocator(e: &mut Engine) -> u32 {
        e.put_vtable(0x4400_0000, &[0, 0, ALLOCATOR_FREE]);
        e.register(ALLOCATOR_FREE, |_, _| Ret::default());
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x4400_0000);
        allocator
    }
    fn block(e: &mut Engine, next: u32, size: u32) -> u32 {
        let block = e.mem.alloc(0x20);
        e.mem.set_u32(block, next);
        e.mem.set_u32(block + 0xc, size);
        block
    }
    const ALLOCATOR_FREE: u32 = 0x4500_0000;
    fn block_of(e: &mut Engine, next: u32, first: u32, count: u32) -> u32 {
        let block = e.mem.alloc(0x20);
        e.mem.set_u32(block, next);
        e.mem.set_u32(block + 8, first);
        e.mem.set_u32(block + 0xc, count);
        block
    }
    fn full_allocator(e: &mut Engine) -> u32 {
        e.put_vtable(
            0x4600_0000,
            &[
                0,
                ALLOC_SLOT_4,
                FREE_SLOT_8,
                0,
                SIZE_SLOT_10,
                0,
                ARRAY_ALLOC_18,
                ARRAY_FREE_1C,
            ],
        );
        e.register(ALLOC_SLOT_4, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register(FREE_SLOT_8, |_, _| Ret::default());
        e.register(SIZE_SLOT_10, |_, a| Ret {
            eax: a[2],
            ..Ret::default()
        });
        e.register(ARRAY_ALLOC_18, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register(ARRAY_FREE_1C, |_, _| Ret::default());
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x4600_0000);
        allocator
    }
    fn list_of(e: &mut Engine, allocator: u32) -> u32 {
        let list = e.mem.alloc(0x34);
        e.mem.set_u32(list + 4, 0x10);
        e.mem.set_u32(list + 0x30, allocator);
        list
    }
    const ALLOC_SLOT_4: u32 = 0x4600_0004;
    const ARRAY_ALLOC_18: u32 = 0x4600_0018;
    const ARRAY_FREE_1C: u32 = 0x4600_001c;
    const FREE_SLOT_8: u32 = 0x4600_0008;
    const SIZE_SLOT_10: u32 = 0x4600_0010;
    #[test]
    fn clearing_frees_both_chains_and_zeroes_the_fields() {
        Diff::new(entry!(
            0x00dd_7200,
            service_ops::hkfreelist::clearing_frees_both_chains_and_zeroes_the_fields(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let allocator = allocator(e);
            let list = e.mem.alloc(0x34);
            e.mem.write(list, &[0xcd; 0x34]);
            e.mem.set_u32(list + 0x28, 0x100);
            e.mem.set_u32(list + 0x2c, 0x100);
            e.mem.set_u32(list + 0x30, allocator);
            let a = block(e, 0, 0x10);
            let b = block(e, 0, 0x20);
            e.mem.set_u32(list + 0xc, a);
            e.mem.set_u32(list + 0x10, b);

            args![list].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_free_list_free_all_free_blocks() {
        Diff::new(entry!(
            0x00dd_7360,
            service_ops::hkfreelist::hk_free_list_free_all_free_blocks(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let allocator = allocator(e);
            let list = e.mem.alloc(0x34);
            e.mem.set_u32(list + 0x28, 0x100);
            e.mem.set_u32(list + 0x2c, 0x200);
            e.mem.set_u32(list + 0x30, allocator);
            let second = block(e, 0, 0x30);
            let first = block(e, second, 0x10);
            e.mem.set_u32(list + 0x10, first);

            args![list].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_statistics_record_adds_the_block_sizes_and_counts_the_elements() {
        Diff::new(entry!(0x00dd_7430, service_ops::hkfreelist::the_statistics_record_adds_the_block_sizes_and_counts_the_elements(Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let allocator = full_allocator(e);
        let list = list_of(e, allocator);
        e.mem.set_u32(list + 0x28, 3);
        e.mem.set_u32(list + 0x2c, 10);
        let spare = block_of(e, 0, 0, 0);
        e.mem.set_u32(spare + 4, 0x100);
        let used = block_of(e, 0, 0, 0);
        e.mem.set_u32(used + 4, 0x40);
        e.mem.set_u32(list + 0x10, spare);
        e.mem.set_u32(list + 0xc, used);
        let out = e.mem.alloc(0x20);
args![list, out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_free_list_add_space() {
        Diff::new(entry!(0x00dd_7540, service_ops::hkfreelist::hk_free_list_add_space(Ptr) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let list = e.mem.alloc(0x34);
                e.mem.set_u32(list + 4, 0x20);
                e.mem.set_u32(list + 0xc, 0x1111);
                e.mem.set_u32(list + 0x28, 5);
                let next_spare = block_of(e, 0, 0, 0);
                let spare = block_of(e, next_spare, 0x9000, 4);
                e.mem.set_u32(list + 0x10, spare);
                args![list].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_99_the_walk_answers_its_flag_pointer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const QUICK_SORT: u32 = 0x00dd_7d00;
    fn free_list(e: &mut Engine, count: u32) -> (u32, u32, u32) {
        let this = e.mem.alloc(0x40);
        let block = e.mem.alloc(0x10);
        let start = e.mem.alloc(0x10 * count.max(1) + 0x40);
        e.mem.set_u32(this + 4, 0x10);
        e.mem.set_u32(block + 8, start);
        e.mem.set_u32(block + 0xc, count);
        (this, block, start)
    }
    #[test]
    fn the_walk_answers_its_flag_pointer() {
        Diff::new(entry!(0x00dd_7c40, service_ops::support_99_the_walk_answers_its_flag_pointer::the_walk_answers_its_flag_pointer(u32, u32, i32, u32) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let area = e.mem.alloc(0x100);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router, area);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sorts: Rc<RefCell<Vec<Vec<u32>>>> = Rc::default();
        let seen = Rc::clone(&sorts);
        e.register_double(QUICK_SORT, move |e, a| {
            seen.borrow_mut().push(a[1..].to_vec());
            let mut values: Vec<u32> = (0..=a[2]).map(|i| e.mem.u32(a[0] + 4 * i)).collect();
            values.sort_unstable();
            for (i, v) in values.into_iter().enumerate() {
                e.mem.set_u32(a[0] + 4 * i as u32, v);
            }
            Ret::default()
        });
        let ( _, _, _) = (router, area, sorts);
        let (this, _, _) = free_list(e, 2);
        let flag = e.mem.alloc(8);
        let looked = e.mem.alloc(8);

args![this, flag, 0i32, looked].to_vec()
}).run().assert_same();
    }
}

mod hklargeblockallocator {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{service_ops, HAVOK};
    const OPERATOR_DELETE: u32 = 0x0040_1030;
    const VTABLE: u32 = 0x010d_7c34;
    const FALLBACK_GIVE_UP: u32 = 0x0900_3009;
    const FALLBACK_ROOM: u32 = 0x0900_3008;
    const FALLBACK_VTABLE: u32 = 0x0128_2100;
    const SERVER_ALLOC: u32 = 0x0900_3003;
    const SERVER_CRITICAL_ALLOC: u32 = 0x0900_3006;
    const SERVER_CRITICAL_FREE: u32 = 0x0900_3007;
    const SERVER_FLAG: u32 = 0x0900_3001;
    const SERVER_FREE: u32 = 0x0900_3004;
    const SERVER_RESIZE: u32 = 0x0900_3005;
    const SERVER_ROUND: u32 = 0x0900_3002;
    const SERVER_VTABLE: u32 = 0x0128_2000;
    const SWITCHES: u32 = 0x0127_0900;

    fn heap(e: &mut Engine) -> (u32, u32) {
        let allocator = e.mem.alloc(0xd0);
        let server = e.mem.alloc(8);
        e.mem.set_u32(server, SERVER_VTABLE);
        e.call(0x00dd_8d40, &args![allocator, server]);
        (allocator, server)
    }
    fn noop(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }
    fn two_segments(e: &mut Engine, allocator: u32) -> (u32, u32) {
        let (first, second) = (e.mem.alloc(0x40), e.mem.alloc(0x40));
        let sentinel = allocator + 0xa4;
        e.mem.set_u32(first + 0xc, 0x1000);
        e.mem.set_u32(second + 0xc, 0x2000);
        e.mem.set_u32(sentinel + 4, first);
        e.mem.set_u32(first, sentinel);
        e.mem.set_u32(first + 4, second);
        e.mem.set_u32(second, first);
        e.mem.set_u32(second + 4, sentinel);
        e.mem.set_u32(sentinel, second);
        (first, second)
    }
    fn free_chunk(e: &mut Engine, size: u32) -> u32 {
        let block = e.mem.alloc(size + 0x40);
        e.mem.set_u32(block + 4, size | 1);
        e.mem.set_u32(block + size + 4, 2);
        block
    }
    const SIZE: u32 = 0xd0;
    #[test]
    fn gives_the_segments_back_and_resets_the_state() {
        Diff::new(entry!(
            0x00dd_7fc0,
            service_ops::hklargeblockallocator::gives_the_segments_back_and_resets_the_state(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0127_0000, 0x1000);
            e.put_vtable(
                VTABLE,
                &[
                    0x00dd_8df0,
                    0x00dd_84c0,
                    0x00dd_89b0,
                    0x00dd_8910,
                    0x00dd_8a80,
                    0x00dd_8a90,
                    0x00dd_8700,
                    0x00dd_8750,
                ],
            );
            e.put_vtable(
                SERVER_VTABLE,
                &[
                    0,
                    SERVER_FLAG,
                    SERVER_ROUND,
                    SERVER_ALLOC,
                    SERVER_FREE,
                    SERVER_RESIZE,
                    0,
                    0,
                    0,
                    SERVER_CRITICAL_ALLOC,
                    SERVER_CRITICAL_FREE,
                ],
            );
            e.put_vtable(FALLBACK_VTABLE, &[0, FALLBACK_ROOM, FALLBACK_GIVE_UP]);
            e.register(SERVER_FLAG, |e, a| {
                let flag = e.mem.u32(SWITCHES);
                e.mem.set_u8(a[1], flag as u8);
                a[1].into_ret()
            });
            e.register(SERVER_ROUND, |_, a| ((a[1] + 0xfff) & !0xfff).into_ret());
            e.register(SERVER_ALLOC, |e, a| {
                if e.mem.u32(SWITCHES + 8) != 0 {
                    return 0u32.into_ret();
                }

                let block = e.mem.alloc(a[1] + 0x2_0000);
                e.mem.set_u32(a[2], a[1]);
                block.into_ret()
            });
            e.register(SERVER_FREE, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            e.register(SERVER_RESIZE, |e, a| {
                let ok = e.mem.u32(SWITCHES + 4);
                e.mem.set_u8(a[1], ok as u8);
                if ok != 0 {
                    e.mem.set_u32(a[5], a[4]);
                }
                a[1].into_ret()
            });
            e.register(SERVER_CRITICAL_ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(SERVER_CRITICAL_FREE, noop);
            e.register(FALLBACK_ROOM, noop);
            e.register(FALLBACK_GIVE_UP, noop);
            e.register(OPERATOR_DELETE, noop);

            let (allocator, _) = heap(e);
            let (_, _second) = two_segments(e, allocator);
            e.mem.set_u32(allocator + 0xbc, 77);
            args![allocator].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_large_block_allocator_insert_large_chunk() {
        Diff::new(entry!(
            0x00dd_8010,
            service_ops::hklargeblockallocator::hk_large_block_allocator_insert_large_chunk(
                Ptr, Ptr, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0127_0000, 0x1000);
            e.put_vtable(
                VTABLE,
                &[
                    0x00dd_8df0,
                    0x00dd_84c0,
                    0x00dd_89b0,
                    0x00dd_8910,
                    0x00dd_8a80,
                    0x00dd_8a90,
                    0x00dd_8700,
                    0x00dd_8750,
                ],
            );
            e.put_vtable(
                SERVER_VTABLE,
                &[
                    0,
                    SERVER_FLAG,
                    SERVER_ROUND,
                    SERVER_ALLOC,
                    SERVER_FREE,
                    SERVER_RESIZE,
                    0,
                    0,
                    0,
                    SERVER_CRITICAL_ALLOC,
                    SERVER_CRITICAL_FREE,
                ],
            );
            e.put_vtable(FALLBACK_VTABLE, &[0, FALLBACK_ROOM, FALLBACK_GIVE_UP]);
            e.register(SERVER_FLAG, |e, a| {
                let flag = e.mem.u32(SWITCHES);
                e.mem.set_u8(a[1], flag as u8);
                a[1].into_ret()
            });
            e.register(SERVER_ROUND, |_, a| ((a[1] + 0xfff) & !0xfff).into_ret());
            e.register(SERVER_ALLOC, |e, a| {
                if e.mem.u32(SWITCHES + 8) != 0 {
                    return 0u32.into_ret();
                }

                let block = e.mem.alloc(a[1] + 0x2_0000);
                e.mem.set_u32(a[2], a[1]);
                block.into_ret()
            });
            e.register(SERVER_FREE, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            e.register(SERVER_RESIZE, |e, a| {
                let ok = e.mem.u32(SWITCHES + 4);
                e.mem.set_u8(a[1], ok as u8);
                if ok != 0 {
                    e.mem.set_u32(a[5], a[4]);
                }
                a[1].into_ret()
            });
            e.register(SERVER_CRITICAL_ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(SERVER_CRITICAL_FREE, noop);
            e.register(FALLBACK_ROOM, noop);
            e.register(FALLBACK_GIVE_UP, noop);
            e.register(OPERATOR_DELETE, noop);

            let (allocator, _) = heap(e);
            let _bin2 = allocator + 0x18 + 2 * 4;
            let a = free_chunk(e, 0x200);
            let _b = free_chunk(e, 0x200);
            let _c = free_chunk(e, 0x280);
            let _d = free_chunk(e, 0x300);
            args![allocator, a, 0x200u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn largest_chunk_functions_walk_the_tree() {
        Diff::new(entry!(0x00dd_8350, service_ops::hklargeblockallocator::largest_chunk_functions_walk_the_tree(Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0127_0000, 0x1000);
        e.put_vtable(
            VTABLE,
            &[
                0x00dd_8df0,
                0x00dd_84c0,
                0x00dd_89b0,
                0x00dd_8910,
                0x00dd_8a80,
                0x00dd_8a90,
                0x00dd_8700,
                0x00dd_8750,
            ],
        );
        e.put_vtable(
            SERVER_VTABLE,
            &[
                0,
                SERVER_FLAG,
                SERVER_ROUND,
                SERVER_ALLOC,
                SERVER_FREE,
                SERVER_RESIZE,
                0,
                0,
                0,
                SERVER_CRITICAL_ALLOC,
                SERVER_CRITICAL_FREE,
            ],
        );
        e.put_vtable(FALLBACK_VTABLE, &[0, FALLBACK_ROOM, FALLBACK_GIVE_UP]);
        e.register(SERVER_FLAG, |e, a| {
            let flag = e.mem.u32(SWITCHES);
            e.mem.set_u8(a[1], flag as u8);
            a[1].into_ret()
        });
        e.register(SERVER_ROUND, |_, a| ((a[1] + 0xfff) & !0xfff).into_ret());
        e.register(SERVER_ALLOC, |e, a| {
            if e.mem.u32(SWITCHES + 8) != 0 {
                return 0u32.into_ret();
            }

            let block = e.mem.alloc(a[1] + 0x2_0000);
            e.mem.set_u32(a[2], a[1]);
            block.into_ret()
        });
        e.register(SERVER_FREE, |e, a| {
            e.mem.free(a[1]);
            Ret::default()
        });
        e.register(SERVER_RESIZE, |e, a| {

            let ok = e.mem.u32(SWITCHES + 4);
            e.mem.set_u8(a[1], ok as u8);
            if ok != 0 {
                e.mem.set_u32(a[5], a[4]);
            }
            a[1].into_ret()
        });
        e.register(SERVER_CRITICAL_ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
        e.register(SERVER_CRITICAL_FREE, noop);
        e.register(FALLBACK_ROOM, noop);
        e.register(FALLBACK_GIVE_UP, noop);
        e.register(OPERATOR_DELETE, noop);


        let (allocator, _) = heap(e);
        let root = free_chunk(e, 0x1000);
        let second = free_chunk(e, 0x3000);
        let first_of_second = free_chunk(e, 0x2000);
        e.mem.set_u32(root + 0x14, second);
        e.mem.set_u32(second + 0x10, first_of_second);
        assert_eq!(e.call(0x00dd_8310, &args![root, 0x500u32]).u32(), 0x3000);
        assert_eq!(e.call(0x00dd_8310, &args![root, 0x9000u32]).u32(), 0x9000);
        assert_eq!(e.call(0x00dd_8310, &args![0u32, 0x42u32]).u32(), 0x42);

        e.mem.set_u32(allocator + 0x14, 0x500);
args![allocator].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_large_block_allocator_hk_large_block_allocator() {
        Diff::new(entry!(0x00dd_8d40, service_ops::hklargeblockallocator::hk_large_block_allocator_hk_large_block_allocator(Ptr, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let object = e.mem.alloc(SIZE);
        e.mem.write(object, &[0xcd; SIZE as usize]);
args![object, 0x1234_0000u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_large_block_allocator_scalar_deleting_destructor() {
        Diff::new(entry!(0x00dd_8df0, service_ops::hklargeblockallocator::hk_large_block_allocator_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0127_0000, 0x1000);
        e.put_vtable(
            VTABLE,
            &[
                0x00dd_8df0,
                0x00dd_84c0,
                0x00dd_89b0,
                0x00dd_8910,
                0x00dd_8a80,
                0x00dd_8a90,
                0x00dd_8700,
                0x00dd_8750,
            ],
        );
        e.put_vtable(
            SERVER_VTABLE,
            &[
                0,
                SERVER_FLAG,
                SERVER_ROUND,
                SERVER_ALLOC,
                SERVER_FREE,
                SERVER_RESIZE,
                0,
                0,
                0,
                SERVER_CRITICAL_ALLOC,
                SERVER_CRITICAL_FREE,
            ],
        );
        e.put_vtable(FALLBACK_VTABLE, &[0, FALLBACK_ROOM, FALLBACK_GIVE_UP]);
        e.register(SERVER_FLAG, |e, a| {
            let flag = e.mem.u32(SWITCHES);
            e.mem.set_u8(a[1], flag as u8);
            a[1].into_ret()
        });
        e.register(SERVER_ROUND, |_, a| ((a[1] + 0xfff) & !0xfff).into_ret());
        e.register(SERVER_ALLOC, |e, a| {
            if e.mem.u32(SWITCHES + 8) != 0 {
                return 0u32.into_ret();
            }

            let block = e.mem.alloc(a[1] + 0x2_0000);
            e.mem.set_u32(a[2], a[1]);
            block.into_ret()
        });
        e.register(SERVER_FREE, |e, a| {
            e.mem.free(a[1]);
            Ret::default()
        });
        e.register(SERVER_RESIZE, |e, a| {

            let ok = e.mem.u32(SWITCHES + 4);
            e.mem.set_u8(a[1], ok as u8);
            if ok != 0 {
                e.mem.set_u32(a[5], a[4]);
            }
            a[1].into_ret()
        });
        e.register(SERVER_CRITICAL_ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
        e.register(SERVER_CRITICAL_FREE, noop);
        e.register(FALLBACK_ROOM, noop);
        e.register(FALLBACK_GIVE_UP, noop);
        e.register(OPERATOR_DELETE, noop);


        let (allocator, _) = heap(e);
        let (_, _second) = two_segments(e, allocator);
args![allocator, 1u32].to_vec()
}).run().assert_same();
    }
}

mod hkdisplayserializeistream {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::collections::VecDeque;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const READ_ARRAY_GENERIC: u32 = 0x00dd_8fe0;
    fn floats(values: &[f32]) -> Vec<u8> {
        values
            .iter()
            .flat_map(|v| v.to_bits().to_le_bytes())
            .collect()
    }
    fn install_arrays(e: &mut Engine) {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(ALLOCATE_DOUBLE, |e, a| Ret {
            eax: aligned(e, a[1]),
            ..Ret::default()
        });
        e.register(ARRAY_RESERVE, |e, a| {
            let (array, capacity) = (a[1], a[2]);
            let data = aligned(e, capacity * 16);
            let old = e.mem.u32(array);
            for word in 0..e.mem.u32(array + 4) * 4 {
                let value = e.mem.u32(old + 4 * word);
                e.mem.set_u32(data + 4 * word, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
    }
    fn install_reader(e: &mut Engine, bytes: &[u8]) -> Stream {
        let stream: Stream = Rc::new(RefCell::new(bytes.iter().copied().collect()));
        let source = Rc::clone(&stream);
        e.register_double(READ_ARRAY_GENERIC, move |e, a| {
            for i in 0..a[2].wrapping_mul(a[3]) {
                let Some(byte) = source.borrow_mut().pop_front() else {
                    break;
                };
                e.mem.set_u8(a[1] + i, byte);
            }
            Ret::default()
        });
        stream
    }
    fn words(values: &[u32]) -> Vec<u8> {
        values.iter().flat_map(|v| v.to_le_bytes()).collect()
    }
    const ALLOCATE_DOUBLE: u32 = 0x4a00_0004;
    type Stream = Rc<RefCell<VecDeque<u8>>>;
    fn aligned(e: &mut Engine, size: u32) -> u32 {
        (e.mem.alloc(size + 16) + 15) & !15
    }
    #[test]
    fn hk_display_serialize_i_stream_read_geometry() {
        Diff::new(entry!(
            0x00dd_acd0,
            service_ops::hkdisplayserializeistream::hk_display_serialize_i_stream_read_geometry(
                Ptr, Ptr
            )
        ))
        .goes_by_address(&[
            0x00dd_8fe0,
            0x00c8_5750,
            0x00c9_08c0,
            0x00dd_ac60,
            0x00dd_ac00,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            install_arrays(e);
            let mut bytes = words(&[2]);
            bytes.extend(floats(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]));
            bytes.extend(words(&[1, 7, 8, 9]));
            install_reader(e, &bytes);
            let geometry = e.mem.alloc(0x18);
            for array in [0, 0xc] {
                e.mem.set_u32(geometry + array + 8, 0x8000_0000);
            }
            args![0x1000u32, geometry].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkinspectprocess {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const INIT_BYTES: u32 = 0x011b_7b88;
    const WRITE_BYTE: u32 = 0x00d6_05d0;
    const WRITE_RAW: u32 = 0x00d6_07b0;
    const WRITE_U32: u32 = 0x00d6_0960;
    const WRITE_U64: u32 = 0x00d6_09a0;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn process(e: &mut Engine, registry: u32) -> u32 {
        let process = e.mem.alloc(0x60);
        let context = e.mem.alloc(0x60);
        e.mem.set_u32(context + 0x4c, registry);
        e.mem.set_u32(process + 0x14, ARCHIVE);
        e.mem.set_u32(process + 0x2c, context);
        process
    }
    const ARCHIVE: u32 = 0x4400_6000;
    const ADD_LISTENER: u32 = 0x00cd_13c0;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const LISTENER_CALLBACK: u32 = 0x00dd_b5d0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const NOT_OWNED: u32 = 0x8000_0000;
    const PROCESS_VTABLE: u32 = 0x010d_7e0c;
    const PROCESS_VTABLE_AT_8: u32 = 0x010d_7dec;
    const REMOVE_LISTENER: u32 = 0x00cd_1140;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    fn calls(log: &Log, address: u32) -> Vec<Vec<u32>> {
        log.borrow()
            .iter()
            .filter(|c| c.0 == address)
            .map(|c| c.1.clone())
            .collect()
    }
    fn memory(e: &mut Engine) -> Frees {
        let frees: Frees = Rc::default();
        e.put_vtable(ALLOCATOR_VTABLE, &[0, 0, 0, ALLOC_TARGET, FREE_TARGET]);
        let sink = Rc::clone(&frees);
        e.register_double(FREE_TARGET, move |_, a| {
            sink.borrow_mut().push(a[1..].to_vec());
            Ret::default()
        });
        e.register(ALLOC_TARGET, |e, a| Ret {
            eax: e.mem.alloc(e.mem.u32(a[1])),
            ..Ret::default()
        });
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(ARRAY_RESERVE_MORE, |e, a| {
            let data = e.mem.alloc(8 * 8);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 8, 8);
            Ret::default()
        });
        frees
    }
    const ALLOCATOR_VTABLE: u32 = 0x4400_6100;
    const ALLOC_TARGET: u32 = 0x4400_6002;
    const FREE_TARGET: u32 = 0x4400_6001;
    type Frees = Rc<RefCell<Vec<Vec<u32>>>>;
    const SERIALIZE_WRITE_OBJECT: u32 = 0x00e0_bd40;
    const STREAM_WRITER_CONSTRUCTOR: u32 = 0x00cc_06f0;
    const STREAM_WRITER_DESTRUCTOR: u32 = 0x00cc_0780;
    const STRUCTURE_LAYOUT_CONSTRUCTOR: u32 = 0x00dc_1680;
    #[test]
    fn hk_inspect_process_init() {
        Diff::new(entry!(
            0x00dd_b3a0,
            service_ops::hkinspectprocess::hk_inspect_process_init(Ptr)
        ))
        .goes_by_address(&[0x00dd_b310])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Log = Rc::default();
            for address in [WRITE_U32, WRITE_BYTE, WRITE_U64, WRITE_RAW] {
                let sink = Rc::clone(&log);
                e.register_double(address, move |_, a| {
                    sink.borrow_mut().push((address, a.to_vec()));
                    Ret::default()
                });
            }
            e.map(0x011b_7000, 0x1000);
            for (offset, byte) in [1u8, 2, 3, 4].into_iter().enumerate() {
                e.mem.set_u8(INIT_BYTES + offset as u32, byte);
            }
            let process = process(e, 0);
            let sub_object = process + 8;

            let context = e.mem.u32(sub_object + 0x24);
            let entries = e.mem.alloc(0x18);
            for (i, value) in [0x10u32, 0x11, 0x12, 0x20, 0x21, 0x22]
                .into_iter()
                .enumerate()
            {
                e.mem.set_u32(entries + 4 * i as u32, value);
            }
            e.mem.set_u32(context + 0x28, entries);
            e.mem.set_u32(context + 0x2c, 2);
            args![sub_object].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_constructor_registers_with_the_context_and_the_destructor_undoes_it() {
        Diff::new(entry!(0x00dd_b670, service_ops::hkinspectprocess::the_constructor_registers_with_the_context_and_the_destructor_undoes_it(Ptr))).goes_by_address(&[0x00dd_b550,0x00cd_1140,0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let log: Log = Rc::default();
        for address in [WRITE_U32, WRITE_BYTE, WRITE_U64, WRITE_RAW] {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }

        let _frees = memory(e);
        e.register_double(ADD_REFERENCE, {
            let sink = Rc::clone(&log);
            move |_, a| {
                sink.borrow_mut().push((ADD_REFERENCE, a.to_vec()));
                Ret::default()
            }
        });
        for address in [ADD_LISTENER, REMOVE_LISTENER, REMOVE_REFERENCE] {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }

        let context = e.mem.alloc(0x60);
        let holder = e.mem.alloc(8);
        e.mem.set_u32(holder + 4, context);
        let data = e.mem.alloc(4);
        e.mem.set_u32(data, holder);
        let contexts = e.mem.alloc(12);
        e.mem.set_u32(contexts, data);
        e.mem.set_u32(contexts + 4, 1);
        let process = e.mem.alloc(0x60);
        e.mem.write(process, &[0xcd; 0x60]);
        assert_eq!(
            e.call(0x00dd_b600, &args![process, contexts]).u32(),
            process
        );
        assert_eq!(e.mem.u16(process + 6), 1);
        assert_eq!(e.mem.u8(process + 0xc), 1);
        assert_eq!(e.mem.u32(process), PROCESS_VTABLE);
        assert_eq!(e.mem.u32(process + 8), PROCESS_VTABLE_AT_8);
        assert_eq!(e.mem.u32(process + 0x2c), context);
        assert_eq!(
            (
                e.mem.u32(process + 0x20),
                e.mem.u32(process + 0x24),
                e.mem.u32(process + 0x28)
            ),
            (0, 0, NOT_OWNED)
        );
        assert_eq!(calls(&log, ADD_REFERENCE), vec![vec![context]]);
        assert_eq!(
            calls(&log, ADD_LISTENER),
            vec![vec![context, LISTENER_CALLBACK, process]]
        );

        e.mem.set_u32(contexts + 4, 0);
        let other = e.mem.alloc(0x60);
        e.call(0x00dd_b600, &args![other, contexts]);
        assert_eq!(e.mem.u32(other + 0x2c), 0);
        assert_eq!(calls(&log, ADD_REFERENCE).len(), 1);

        e.mem.set_u32(process + 0x14, ARCHIVE);
        let entries = e.mem.alloc(0x18);
        for (i, value) in [0x10u32, 0, 0, 0x20, 0, 0].into_iter().enumerate() {
            e.mem.set_u32(entries + 4 * i as u32, value);
        }
        e.mem.set_u32(context + 0x28, entries);
        e.mem.set_u32(context + 0x2c, 2);
        let top = e.mem.alloc(0x20);
        e.mem.set_u32(process + 0x20, top);
        e.mem.set_u32(process + 0x24, 0);
        e.mem.set_u32(process + 0x28, 4);
        log.borrow_mut().clear();
args![process].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_inspect_process_step() {
        Diff::new(entry!(
            0x00dd_ba20,
            service_ops::hkinspectprocess::hk_inspect_process_step(Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00dd_b770])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Log = Rc::default();
            for address in [WRITE_U32, WRITE_BYTE, WRITE_U64, WRITE_RAW] {
                let sink = Rc::clone(&log);
                e.register_double(address, move |_, a| {
                    sink.borrow_mut().push((address, a.to_vec()));
                    Ret::default()
                });
            }
            let _ = log;
            memory(e);
            e.register(STRUCTURE_LAYOUT_CONSTRUCTOR, |_, _| Ret::default());
            e.register(STREAM_WRITER_CONSTRUCTOR, |_, _| Ret::default());
            e.register(STREAM_WRITER_DESTRUCTOR, |_, _| Ret::default());
            let seen: Log = Rc::default();
            let sink = Rc::clone(&seen);
            e.register_double(SERIALIZE_WRITE_OBJECT, move |_, a| {
                sink.borrow_mut().push((0, a.to_vec()));
                Ret::default()
            });
            let process = process(e, 0);
            let sub_object = process + 8;
            let entries = e.mem.alloc(0x10);
            for (i, value) in [0x10u32, 0x11, 0x20, 0x21].into_iter().enumerate() {
                e.mem.set_u32(entries + 4 * i as u32, value);
            }
            e.mem.set_u32(sub_object + 0x18, entries);
            e.mem.set_u32(sub_object + 0x1c, 2);
            args![sub_object, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_101_welding_with_a_record_builds_the_array_and_gives_the_cursor_back {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BOX_BASE: u32 = 0x010c_4990;
    const BOX_W: u32 = 0x0101_1d78;
    const DEGENERATE_TOLERANCE: u32 = 0x011b_2e90;
    const MARGIN: u32 = 0x0101_41cc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const RECORD_TEMPLATE: u32 = 0x0126_8370;
    const WELDING_MULTI_SHAPE: u32 = 0x00dd_dcd0;
    type Log = Rc<RefCell<Vec<Vec<u32>>>>;
    const ROUTER_CELL: u32 = 0x0126_8100;
    fn bits(value: f32) -> u32 {
        value.to_bits()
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
    const FREE_SLOT: u32 = 0x0900_0910;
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
    const MEM_MOVE: u32 = 0x00d2_cc70;
    fn array_of(e: &mut Engine, values: &[u32], capacity: u32) -> u32 {
        let array = e.mem.alloc(12);
        let data = e.mem.alloc(12 * 16);
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, values.len() as u32);
        e.mem.set_u32(array + 8, capacity);
        for (i, v) in values.iter().enumerate() {
            e.mem.set_u32(data + 12 * i as u32, *v);
            e.mem.set_u32(data + 12 * i as u32 + 4, *v + 1);
            e.mem.set_u32(data + 12 * i as u32 + 8, *v + 2);
        }
        array
    }
    fn move_double(e: &mut Engine, log: &Log) {
        let log = log.clone();
        e.register_double(MEM_MOVE, move |e, words| {
            let mut row = vec![0];
            row.extend_from_slice(words);
            log.borrow_mut().push(row);
            let bytes = e.mem.bytes(words[1], words[2]);
            e.mem.write(words[0], &bytes);
            Ret::default()
        });
    }
    #[test]
    fn welding_with_a_record_builds_the_array_and_gives_the_cursor_back() {
        Diff::new(entry!(0x00dd_e760, service_ops::support_101_welding_with_a_record_builds_the_array_and_gives_the_cursor_back::welding_with_a_record_builds_the_array_and_gives_the_cursor_back(u32, u32, u32, u32))).goes_by_address(&[0x00c8_5750,0x00dd_ea00]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let log: Log = Rc::default();
        let log: &Log = &log;

        e.map(0x0101_0000, 0x1_0000);
        e.map(0x010c_4000, 0x1000);
        e.map(0x011b_2000, 0x1000);
        e.map(0x0126_8000, 0x1000);
        e.mem.set_u32(MARGIN, bits(0.5));
        e.mem.set_u32(BOX_BASE, 0x8000_0000);
        e.mem.set_u32(BOX_W, bits(0.0));
        e.mem.set_u32(DEGENERATE_TOLERANCE, bits(0.25));

        let allocator = router(e, log);
        let router_object = e.mem.u32(ROUTER_CELL);
        let block = e.mem.alloc(0x100);
        e.mem.set_u32(router_object, block);
        for word in 0..16u32 {
            e.mem.set_u32(RECORD_TEMPLATE + 4 * word, 0x100 + word);
        }
        let ( _block, _) = (block, allocator);
        let router_object = e.mem.u32(ROUTER_CELL);
        {
            let log = log.clone();
            e.register_double(WELDING_MULTI_SHAPE, move |e, words| {
                let array = words[3];
                let data = e.mem.u32(array);
                let mut row = vec![
                    e.mem.u32(router_object),
                    words[0],
                    words[1],
                    words[2],
                    words[4],
                    data,
                    e.mem.u32(array + 4),
                    e.mem.u32(array + 8),
                ];
                row.extend((0..17).map(|w| e.mem.u32(data + 4 * w)));
                log.borrow_mut().push(row);
                Ret::default()
            });
        }
args![11u32, 22u32, 33u32, 44u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn insert_at_is_a_splice_without_deletion_and_insert_one_adds_a_record() {
        Diff::new(entry!(0x00dd_ecb0, service_ops::support_101_welding_with_a_record_builds_the_array_and_gives_the_cursor_back::insert_at_is_a_splice_without_deletion_and_insert_one_adds_a_record(Ptr, u32, i32, u32, i32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let log: Log = Rc::default();
        move_double(e, &log);
        let array = array_of(e, &[10, 20, 30], 8);
        let source = array_of(e, &[5, 6], 2);
        let source_data = e.mem.u32(source);
args![array, 0u32, 1u32, source_data, 2u32].to_vec()
}).goes_by_address(&[0x00dd_eab0]).run().assert_same();
    }
}

mod support_101_the_destructor_removes_the_listener_from_every_world {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BASE_DESTRUCT: u32 = 0x00dd_cc60;
    const WORLD_REMOVE_LISTENER: u32 = 0x00c9_18e0;
    fn context(e: &mut Engine, worlds: &[u32]) -> u32 {
        let context = e.mem.alloc(0x80);
        let array = e.mem.alloc(16);
        for (i, w) in worlds.iter().enumerate() {
            e.mem.set_u32(array + 4 * i as u32, *w);
        }
        e.mem.set_u32(context + 0x6c, array);
        e.mem.set_u32(context + 0x70, worlds.len() as u32);
        context
    }
    fn log_calls(e: &mut Engine, addresses: &[u32]) -> Log {
        let log: Log = Rc::default();
        for &address in addresses {
            let log = log.clone();
            e.register_double(address, move |_, words| {
                log.borrow_mut().push((address, words.to_vec()));
                Ret::default()
            });
        }
        log
    }
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    #[test]
    fn the_destructor_removes_the_listener_from_every_world() {
        Diff::new(entry!(0x00de_2a40, service_ops::support_101_the_destructor_removes_the_listener_from_every_world::the_destructor_removes_the_listener_from_every_world(Ptr))).goes_by_address(&[0x00de_2980,0x00dd_cc60]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let _log = log_calls(e, &[WORLD_REMOVE_LISTENER, BASE_DESTRUCT]);
        let viewer = e.mem.alloc(0x40);
        let ctx = context(e, &[0x111, 0x222]);
        e.mem.set_u32(viewer + 0x24, ctx);
args![viewer].to_vec()
}).run().assert_same();
    }
}

mod hkdisplaysemicircle {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use engine_typed::havok::service_ops::layouts::HkDisplaySemiCircle;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const ROTATION_SET_AXIS_ANGLE: u32 = 0x00cb_2e30;
    const SET_ROTATED_DIR: u32 = 0x00c7_f700;
    const RESERVE_DOUBLE: u32 = ARRAY_RESERVE;
    fn aligned(e: &mut Engine, size: u32) -> u32 {
        (e.mem.alloc(size + 16) + 15) & !15
    }
    fn install_rotation(e: &mut Engine) {
        e.register(ROTATION_DOUBLE, |e, a| {
            e.mem.set_u32(a[0], a[2]);
            Ret::default()
        });
        e.register(ROTATE_DOUBLE, |e, a| {
            let angle = e.mem.f32(a[1]);
            let lane = e.mem.f32(a[2]) + angle;
            e.mem.set_f32(a[0], lane);
            for i in 1..4 {
                let value = e.mem.u32(a[2] + 4 * i);
                e.mem.set_u32(a[0] + 4 * i, value);
            }
            Ret::default()
        });
    }
    fn install_router(e: &mut Engine) -> u32 {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_DOUBLE);
        e.mem.set_u32(vtable + 0x10, FREE_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register(MEMORY_ROUTER, |e, _| {
            let router = e.mem.u32(0x4800_0000);
            Ret {
                eax: router,
                ..Ret::default()
            }
        });
        e.map(0x4800_0000, 0x1000);
        e.mem.set_u32(0x4800_0000, router);
        e.register(ALLOCATE_DOUBLE, |e, a| Ret {
            eax: aligned(e, a[1]),
            ..Ret::default()
        });
        e.register(FREE_DOUBLE, |_, _| Ret::default());
        allocator
    }
    fn semicircle(e: &mut Engine, start: f32, end: f32, radius: f32, segments: i32) -> u32 {
        let this = aligned(e, 0xa0);
        for (offset, lanes) in [
            (0x60u32, [0.0f32, 0.0, 1.0, 0.0]),
            (0x70, [1.0, 0.0, 0.0, 0.0]),
            (0x80, [10.0, 20.0, 30.0, 1.0]),
        ] {
            for (i, lane) in lanes.into_iter().enumerate() {
                e.mem.set_f32(this + offset + 4 * i as u32, lane);
            }
        }
        e.mem.set_f32(this + 0x90, start);
        e.mem.set_f32(this + 0x94, end);
        e.mem.set_f32(this + 0x98, radius);
        e.mem.set_i32(this + 0x9c, segments);
        this
    }
    const ALLOCATE_DOUBLE: u32 = 0x4800_0004;
    const FREE_DOUBLE: u32 = 0x4800_0010;
    const ROTATE_DOUBLE: u32 = SET_ROTATED_DIR;
    const ROTATION_DOUBLE: u32 = ROTATION_SET_AXIS_ANGLE;
    const ARRAY_GROW_BY_ONE: u32 = 0x00c9_0940;
    #[test]
    fn hk_display_semi_circle_get_wireframe_geometry() {
        Diff::new(entry!(
            0x00de_4c40,
            service_ops::hkdisplaysemicircle::hk_display_semi_circle_get_wireframe_geometry(
                Ptr<HkDisplaySemiCircle>,
                Ptr,
                u32,
            )
        ))
        .goes_by_address(&[0x00de_4af0, 0x00c9_08c0, 0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            install_router(e);
            install_rotation(e);
            e.register(RESERVE_DOUBLE, |e, a| {
                let data = aligned(e, a[2] * 16);
                e.mem.set_u32(a[1], data);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });
            let this = semicircle(e, 0.25, 2.25, 2.0, 4);
            let out = e.mem.alloc(0x10);
            e.mem.set_u32(out + 8, 0x8000_0000);

            args![this, out, 0x1234u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_display_semi_circle_build_geometry() {
        Diff::new(entry!(
            0x00de_4d20,
            service_ops::hkdisplaysemicircle::hk_display_semi_circle_build_geometry(
                Ptr<HkDisplaySemiCircle>,
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00de_4af0, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            install_router(e);
            install_rotation(e);
            e.register(RESERVE_DOUBLE, |e, a| {
                let data = aligned(e, a[2] * 16);
                e.mem.set_u32(a[1], data);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });
            e.register(ARRAY_GROW_BY_ONE, |e, a| {
                let data = aligned(e, 0x100);
                let size = e.mem.u32(a[1] + 4);
                for word in 0..size * 4 {
                    let value = e.mem.u32(e.mem.u32(a[1]) + 4 * word);
                    e.mem.set_u32(data + 4 * word, value);
                }
                e.mem.set_u32(a[1], data);
                e.mem.set_u32(a[1] + 8, 16);
                Ret::default()
            });
            let this = semicircle(e, 0.25, 2.25, 2.0, 0);

            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkdisplaycone {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];
    const ARRAY_GROW_BY_ONE: u32 = 0x00c9_0940;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const FULL_TURN: u32 = 0x0101_ff48;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const QUATERNION_SET_AXIS_ANGLE: u32 = 0x00cb_2450;
    const ALLOCATE_SLOT_DOUBLE: u32 = 0x0900_0051;
    type AxisCalls = Rc<RefCell<Vec<(Vec4, u32)>>>;
    const FREE_SLOT_DOUBLE: u32 = 0x0900_0052;
    const HALF_F32: u32 = 0x0101_6248;
    const ROTATION_BIAS: u32 = 0x010c_71e0;
    const THREE_F32: u32 = 0x0101_7718;
    const ZERO_F32: u32 = 0x0101_1d78;
    fn cone(e: &mut Engine, direction: Vec4, sides: i32) -> u32 {
        let this = e.mem.alloc(0x90);
        store_vec(e, this + 0x60, APEX);
        store_vec(e, this + 0x70, direction);
        e.mem.set_i32(this + 0x80, sides);
        e.mem.set_f32(this + 0x84, 0.5);
        e.mem.set_f32(this + 0x88, 2.0);
        this
    }
    fn move_array(e: &mut Engine, array: u32, capacity: u32, element: u32) {
        let old = e.mem.u32(array);
        let size = e.mem.u32(array + 4);
        let fresh = e.mem.alloc(capacity * element);
        if size > 0 {
            let bytes = e.mem.bytes(old, size * element);
            e.mem.write(fresh, &bytes);
        }
        e.mem.set_u32(array, fresh);
        e.mem.set_u32(array + 8, capacity);
    }
    const APEX: Vec4 = [1.0, 2.0, 3.0, 0.0];
    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    #[test]
    fn hk_display_cone_build_geometry() {
        Diff::new(entry!(
            0x00de_57a0,
            service_ops::hkdisplaycone::hk_display_cone_build_geometry(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00de_54b0, 0x00c9_0940, 0x00c9_08c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(FULL_TURN, std::f64::consts::TAU);
            for lane in 0..4 {
                e.mem.set_f32(ROTATION_BIAS + 4 * lane, -0.5);
            }
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, ALLOCATE_SLOT_DOUBLE);
            e.mem.set_u32(vtable + 0x10, FREE_SLOT_DOUBLE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(ALLOCATE_SLOT_DOUBLE, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            e.register_double(FREE_SLOT_DOUBLE, |_, _| Ret::default());
            e.register_double(ARRAY_RESERVE, |e, a| {
                move_array(e, a[1], a[2], a[3]);
                Ret::default()
            });
            e.register_double(ARRAY_GROW_BY_ONE, |e, a| {
                let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
                move_array(e, a[1], capacity, a[2]);
                Ret::default()
            });
            let calls: AxisCalls = Rc::new(RefCell::new(Vec::new()));
            let record = Rc::clone(&calls);
            e.register_double(QUATERNION_SET_AXIS_ANGLE, move |e, a| {
                let axis = load_vec(e, a[1]);
                record.borrow_mut().push((axis, a[2]));
                let (sin, cos) = (f64::from(f32::from_bits(a[2])) / 2.0).sin_cos();
                let sin = sin as f32;
                store_vec(
                    e,
                    a[0],
                    [axis[0] * sin, axis[1] * sin, axis[2] * sin, cos as f32],
                );
                Ret::default()
            });
            let _ = calls;
            let this = cone(e, [0.0, 0.0, 1.0, 0.0], 4);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_display_cone_get_wireframe_geometry() {
        Diff::new(entry!(
            0x00de_58c0,
            service_ops::hkdisplaycone::hk_display_cone_get_wireframe_geometry(Ptr, Ptr, u32)
        ))
        .goes_by_address(&[0x00de_54b0, 0x00c9_08c0, 0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(FULL_TURN, std::f64::consts::TAU);
            for lane in 0..4 {
                e.mem.set_f32(ROTATION_BIAS + 4 * lane, -0.5);
            }
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, ALLOCATE_SLOT_DOUBLE);
            e.mem.set_u32(vtable + 0x10, FREE_SLOT_DOUBLE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(ALLOCATE_SLOT_DOUBLE, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            e.register_double(FREE_SLOT_DOUBLE, |_, _| Ret::default());
            e.register_double(ARRAY_RESERVE, |e, a| {
                move_array(e, a[1], a[2], a[3]);
                Ret::default()
            });
            e.register_double(ARRAY_GROW_BY_ONE, |e, a| {
                let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
                move_array(e, a[1], capacity, a[2]);
                Ret::default()
            });
            let calls: AxisCalls = Rc::new(RefCell::new(Vec::new()));
            let record = Rc::clone(&calls);
            e.register_double(QUATERNION_SET_AXIS_ANGLE, move |e, a| {
                let axis = load_vec(e, a[1]);
                record.borrow_mut().push((axis, a[2]));
                let (sin, cos) = (f64::from(f32::from_bits(a[2])) / 2.0).sin_cos();
                let sin = sin as f32;
                store_vec(
                    e,
                    a[0],
                    [axis[0] * sin, axis[1] * sin, axis[2] * sin, cos as f32],
                );
                Ret::default()
            });
            let _ = calls;
            let this = cone(e, [0.0, 0.0, 1.0, 0.0], 4);
            let out = e.mem.alloc(0x10);
            args![this, out, 0x6666u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkgeometryprocessing {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const BOX_TREE_CONSTRUCTOR: u32 = 0x00d9_c110;
    const BOX_TREE_DESTRUCTOR: u32 = 0x00d9_be30;
    const BOX_TREE_MEMBER_DESTRUCTOR: u32 = 0x00d9_c010;
    const BOX_TREE_UPDATE: u32 = 0x00d9_be50;
    const LARGEST_DISTANCE: u32 = 0x0104_da48;
    const MEMORY_ROUTER_GETTER: u32 = 0x00c8_5750;
    const RANDOM_VECTOR: u32 = 0x00d5_d660;
    const REGISTER_AT_EXIT: u32 = 0x00ec_658f;
    const SHAPE_BOUNDS: u32 = 0x00e1_1530;
    const SHAPE_CONSTRUCTOR: u32 = 0x00e1_b750;
    const SHAPE_DESTRUCTOR: u32 = 0x00e1_8a50;
    const SHAPE_FINISH: u32 = 0x00e1_5e50;
    const SHAPE_POINT_QUERY: u32 = 0x00e1_3660;
    const SHAPE_PREPARE: u32 = 0x00e1_1e10;
    const SHAPE_SET_UP: u32 = 0x00e1_ce10;
    pub(crate) type Vec4 = [f32; 4];
    pub(crate) fn store_vec4(e: &mut Engine, at: u32, v: Vec4) {
        for (i, lane) in v.into_iter().enumerate() {
            e.mem.set_u32(at + 4 * i as u32, lane.to_bits());
        }
    }
    fn point_array(e: &mut Engine, capacity: u32) -> u32 {
        let array = e.mem.alloc(0xc);
        let data = e.mem.alloc(16 * capacity);
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 8, capacity);
        array
    }
    fn relaxation_doubles(e: &mut Engine) -> CallLog {
        use std::rc::Rc;
        let log = CallLog::default();
        for page in [0x0101_1000, 0x0126_7000, 0x0126_a000, 0x0104_d000] {
            e.map(page, 0x1000);
        }
        e.mem.set_f32(LARGEST_DISTANCE, f32::MAX);
        for address in [
            REGISTER_AT_EXIT,
            SHAPE_CONSTRUCTOR,
            SHAPE_SET_UP,
            SHAPE_PREPARE,
            SHAPE_FINISH,
            SHAPE_DESTRUCTOR,
            BOX_TREE_CONSTRUCTOR,
            BOX_TREE_UPDATE,
            BOX_TREE_DESTRUCTOR,
            BOX_TREE_MEMBER_DESTRUCTOR,
            ALLOCATOR_FREE,
        ] {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        e.put_vtable(0x4400_8100, &[0, 0, 0, 0, ALLOCATOR_FREE]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x4400_8100);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER_GETTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(ARRAY_RESERVE, |e, a| {
            grow_array(e, a[1], a[2], a[3]);
            Ret::default()
        });
        e.register(ARRAY_RESERVE_MORE, |e, a| {
            let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff) * 2;
            grow_array(e, a[1], capacity.max(4), a[2]);
            Ret::default()
        });
        log
    }
    fn sampling_doubles(
        e: &mut Engine,
        script: &[Vec4],
        accept: bool,
    ) -> std::rc::Rc<std::cell::RefCell<Vec<(u32, u32)>>> {
        let mut script: std::collections::VecDeque<Vec4> = script.iter().copied().collect();
        let seeds = std::rc::Rc::<std::cell::RefCell<Vec<(u32, u32)>>>::default();
        let sink = std::rc::Rc::clone(&seeds);
        e.register(SHAPE_BOUNDS, |e, a| {
            store_vec4(e, a[1], [0.0; 4]);
            store_vec4(e, a[1] + 0x10, [2.0, 2.0, 2.0, 0.0]);
            Ret::default()
        });
        e.register_double(RANDOM_VECTOR, move |e, a| {
            sink.borrow_mut()
                .push((e.mem.u32(a[0]), e.mem.u32(a[0] + 4)));
            let next = script.pop_front().unwrap_or([0.5, 0.5, 0.5, 0.0]);
            store_vec4(e, a[1], next);
            Ret::default()
        });
        e.register_double(SHAPE_POINT_QUERY, move |e, a| {
            e.mem.set_u8(a[3], u8::from(accept));
            Ret::default()
        });
        seeds
    }
    const ALLOCATOR_FREE: u32 = 0x4400_8102;
    type CallLog = std::rc::Rc<std::cell::RefCell<Vec<(u32, Vec<u32>)>>>;
    fn grow_array(e: &mut Engine, array: u32, capacity: u32, element: u32) {
        let data = e.mem.alloc(capacity * element);
        let old = e.mem.u32(array);
        for i in 0..e.mem.u32(array + 4) * element {
            let byte = e.mem.u8(old + i);
            e.mem.set_u8(data + i, byte);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 8, capacity);
    }
    #[test]
    fn the_relaxation_without_iterations_only_samples_the_shape() {
        Diff::new(entry!(0x00de_df10, service_ops::hkgeometryprocessing::the_relaxation_without_iterations_only_samples_the_shape(u32, i32, u32, i32, u32, u32) -> bool)).goes_by_address(&[0x00de_dbb0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let _log = relaxation_doubles(e);
        let _seeds = sampling_doubles(
            e,
            &[[0.25, 0.5, 0.5, 0.0], [0.75, 0.25, 0.25, 0.0]],
            true,
        );
        let points = point_array(e, 8);
args![0x7000u32, 2u32, points, 0u32, 0x1234u32, 0u32].to_vec()
}).run().assert_same();
    }
}

mod hkpsimpleconstraintutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{service_ops, HAVOK};
    type Vec4 = [f32; 4];
    const FLYING_COLORS_FLAG: u32 = 0x0126_a42c;
    const KEEP_XYZ_MASK: u32 = 0x010c_bfc0;
    const X87_SQRT: u32 = 0x00ec_6040;
    const ZERO: Vec4 = [0.0; 4];
    fn collide_scene(
        e: &mut Engine,
        first_linear: Vec4,
        second_linear: Vec4,
        parameters: [f32; 6],
    ) -> (u32, u32, u32, u32) {
        e.mem.set_u8(FLYING_COLORS_FLAG, 1);
        e.register_double(X87_SQRT, |_, a| {
            let value = f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32));
            Ret {
                st0: value.sqrt(),
                ..Ret::default()
            }
        });
        let info = e.mem.alloc(0x200);
        store_vec(e, info + 0x100, ROW_X);
        store_vec(e, info + 0x110, ROW_Y);
        store_vec(e, info + 0x120, ROW_Z);
        store_vec(e, info + 0x160, ROW_X);
        store_vec(e, info + 0x170, ROW_Y);
        store_vec(e, info + 0x180, ROW_Z);

        store_vec(e, info + 0x130, [1.0, 0.0, 0.0, 1.0]);
        store_vec(e, info + 0x140, [0.0, 1.0, 0.0, 1.0]);
        store_vec(e, info + 0x150, [0.0, 0.0, 1.0, 0.0]);
        store_vec(e, info + 0x60, [0.0, 0.0, 0.0, 1.0]);
        store_vec(e, info + 0xe0, [0.0, 0.0, 0.0, 1.0]);
        let params = e.mem.alloc(0x20);
        for (index, value) in parameters.into_iter().enumerate() {
            e.mem.set_f32(params + 4 * index as u32, value);
        }
        e.mem.set_u8(params + 0x18, 0xaa);
        let first = e.mem.alloc(0x20);
        let second = e.mem.alloc(0x20);
        store_vec(e, first, first_linear);
        store_vec(e, second, second_linear);
        (info, params, first, second)
    }
    const ROW_X: Vec4 = [1.0, 0.0, 0.0, 0.0];
    const ROW_Y: Vec4 = [0.0, 1.0, 0.0, 0.0];
    const ROW_Z: Vec4 = [0.0, 0.0, 1.0, 0.0];
    pub(crate) const ONES: u32 = 0x010c_7170;
    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    #[test]
    fn hk_simple_constraint_util_collide() {
        Diff::new(entry!(0x00df_5f80, service_ops::hkpsimpleconstraintutil::hk_simple_constraint_util_collide(u32, u32, u32, u32) -> f32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        for lane in 0..4 {
            e.mem.set_f32(ONES + 4 * lane, 1.0);
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            e.mem.set_u32(KEEP_XYZ_MASK + 4 * lane, 0xffff_ffff);
        }
        e.mem.set_u32(KEEP_XYZ_MASK + 12, 0);

        let (info, params, first, second) = collide_scene(
            e,
            [5.0, 1.0, 2.0, 0.0],
            ZERO,
            [2.0, 0.5, 10.0, 3.0, 2.0, 1.0],
        );
args![info, params, first, second].to_vec()
}).run().assert_same();
    }
}

mod hkpconvexpenetrationutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::Cell;
    use std::rc::Rc;
    const EXACT_DEPTH: u32 = 0x00e2_db70;
    const FILL_VERTEX: u32 = 0x00df_9b50;
    const FINISH: u32 = 0x00df_9d90;
    const MONITOR_SLOT: u32 = 0x0126_835c;
    const PERTURBATION_OFFSET: u32 = 0x0103_2980;
    const PERTURBATION_SCALE: u32 = 0x010d_bb40;
    const RANDOM_VALUE: u32 = 0x00df_9ae0;
    const SEARCH_STEP: u32 = 0x00df_9fe0;
    const SIMPLEX_INIT: u32 = 0x00df_af80;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const STREAM: u32 = 0x0300_0000;
    fn scripted_step(e: &mut Engine, script: Vec<(u32, i32)>) {
        let turn = Rc::new(Cell::new(0usize));
        e.register_double(SEARCH_STEP, move |e, a| {
            let (decided, outcome) = script[turn.get().min(script.len() - 1)];
            turn.set(turn.get() + 1);
            e.mem.set_i32(a[2], outcome);
            decided.into_ret()
        });
    }
    #[test]
    fn hk_calculate_penetration_depth() {
        Diff::new(entry!(0x00df_aac0, service_ops::hkpconvexpenetrationutil::hk_calculate_penetration_depth(u32, u32, Ptr, f32, u32, u32, u32, u32, u32) -> i32)).goes_by_address(&[0x00df_b1e0,0x00df_a940]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f64(PERTURBATION_OFFSET, 0.0001);
        e.mem.set_f64(PERTURBATION_SCALE, 0.0002);
        e.map(STREAM, 0x200);
        let stream = STREAM;
        e.mem.set_u32(stream + 4, stream + 0x40);
        e.mem.set_u32(stream + 0xc, stream + 0x40);
        e.mem.set_u32(MONITOR_SLOT, 5);
        e.register_double(TLS_GET_VALUE, move |_, _| stream.into_ret());
        for addr in [SIMPLEX_INIT, FILL_VERTEX, FINISH, EXACT_DEPTH, RANDOM_VALUE] {
            e.register(addr, |_, _| Ret::default());
        }

        let transform = e.mem.alloc(0x40);
        scripted_step(e, vec![(1, 3), (1, 3), (1, 3)]);
args![1u32,
                    2u32,
                    Ptr::<()>::new(transform),
                    0.5f32,
                    5u32,
                    6u32,
                    7u32,
                    8u32,
                    9u32].to_vec()
}).run().assert_same();
    }
}

mod hkxsparselyanimatedenumclass {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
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
    fn log_calls(e: &mut Engine, addr: u32, answer: u32) -> Log {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let kept = log.clone();
        e.register_double(addr, move |_, a| {
            kept.borrow_mut().push(a.to_vec());
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
        log
    }
    const ALLOCATOR_OBJECT: u32 = 0x0060_0000;
    const ALLOCATOR_TABLE: u32 = 0x0060_1000;
    const DELETE_DOUBLE: u32 = 0x0060_2008;
    const FREE_DOUBLE: u32 = 0x0060_2010;
    type Log = Rc<RefCell<Vec<Vec<u32>>>>;
    #[test]
    fn hkx_sparsely_animated_enum_scalar_deleting_destructor() {
        Diff::new(entry!(0x00df_dcb0, service_ops::hkxsparselyanimatedenumclass::hkx_sparsely_animated_enum_scalar_deleting_destructor(Ptr, u8) -> Ptr)).goes_by_address(&[0x00df_db90]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (_frees, _deletes) = install_memory(e);
        let _removed = log_calls(e, REMOVE_REFERENCE, 0);
        let this = e.mem.alloc(0x30);
        e.mem.set_u16(this + 4, 0x28);
        e.mem.set_u32(this + 0x20, 0x66);
        e.mem.set_u32(this + 0x14, 0x3000);
        e.mem.set_u32(this + 0x1c, 2);
args![this, 0u8].to_vec()
}).run().assert_same();
    }
}

mod hkrelocationinfo {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const FREE_ARRAY: u32 = 0x0900_0020;
    const FREE_BLOCK: u32 = 0x0900_0010;
    type Log = Rc<RefCell<Vec<String>>>;
    #[test]
    fn hk_relocation_info_destructor() {
        Diff::new(entry!(
            0x00e0_28e0,
            service_ops::hkrelocationinfo::hk_relocation_info_destructor(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 8, FREE_BLOCK);
            e.mem.set_u32(vtable + 0x10, FREE_ARRAY);
            let heap = e.mem.alloc(0x10);
            e.mem.set_u32(heap, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(FREE_BLOCK, move |_, a| {
                seen.borrow_mut()
                    .push(format!("block:{:x}:{:x}", a[1], a[2]));
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(FREE_ARRAY, move |_, a| {
                seen.borrow_mut()
                    .push(format!("array:{:x}:{:x}", a[1], a[2]));
                Ret::default()
            });
            let this = e.mem.alloc(0x40);

            e.mem.set_u32(this + 0x24, 0xa000);
            e.mem.set_u32(this + 0x28, 3);
            e.mem.set_u32(this + 0x2c, 3);
            e.mem.set_u32(this + 0x18, 0xb000);
            e.mem.set_u32(this + 0x1c, 1);
            e.mem.set_u32(this + 0x20, 0x8000_0004);
            e.mem.set_u32(this + 0x0c, 0xc000);
            e.mem.set_u32(this + 0x10, 2);
            e.mem.set_u32(this + 0x14, 2);
            e.mem.set_u32(this, 0xd000);
            e.mem.set_u32(this + 4, 4);
            e.mem.set_u32(this + 8, 5);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpackfiledata {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    const CLASS_CHAIN_CONTAINS: u32 = 0x00d4_6d80;
    const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;
    const STRING_MAP_INSERT: u32 = 0x00d8_74d0;
    fn pointer_fixture(e: &mut Engine, found: u8) -> u32 {
        e.register_double(MAP_GET_WITH_DEFAULT, |_, _| Ret {
            eax: 0x6000,
            ..Ret::default()
        });
        e.register_double(LOOKUP_DOUBLE, |_, a| Ret {
            eax: a[1] + 0x10,
            ..Ret::default()
        });
        e.register_double(CLASS_CHAIN_CONTAINS, move |e, a| {
            e.mem.set_u8(a[1], found);
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
        e.register_double(STRING_MAP_INSERT, |_, _| Ret::default());
        let lookup = object_with_slot_10(e, LOOKUP_DOUBLE);
        let entries = e.mem.alloc(0x20);
        for index in 0..4u32 {
            let used = index == 1 || index == 3;
            let key = if used { 0x100 + index / 2 } else { 0xffff_ffff };
            e.mem.set_u32(entries + 8 * index, key);
            e.mem.set_u32(entries + 8 * index + 4, 0x200 + index / 2);
        }
        let data = e.mem.alloc(0x70);
        e.mem.set_u32(data + 8, 0x4000);
        e.mem.set_u32(data + 0x10, entries);
        e.mem.set_u32(data + 0x14, 2);
        e.mem.set_u32(data + 0x18, 3);
        e.mem.set_u32(data + 0x2c, lookup);
        data
    }
    const LOOKUP_DOUBLE: u32 = 0x0900_0050;
    fn object_with_slot_10(e: &mut Engine, target: u32) -> u32 {
        let table = e.mem.alloc(0x40);
        e.mem.set_u32(table + 0x10, target);
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object, table);
        object
    }
    const EASY_FREE: u32 = 0x00c8_56c0;
    const MAP_CLEAR: u32 = 0x00cb_1a60;
    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const NO_EFFECT: u32 = 0x00a2_9680;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const STRING_MAP_CLEAR: u32 = 0x00d8_7760;
    const STRING_MAP_DESTRUCT: u32 = 0x00d8_77d0;
    fn destruct_fixture(e: &mut Engine) -> (u32, u32) {
        for address in [
            EASY_FREE,
            MAP_CLEAR,
            STRING_MAP_CLEAR,
            STRING_MAP_DESTRUCT,
            MAP_CLEAR_AND_DEALLOCATE,
            NO_EFFECT,
            REMOVE_REFERENCE,
        ] {
            e.register_double(address, |_, _| Ret::default());
        }
        let pointers = e.mem.alloc(8);
        e.mem.set_u32(pointers, 0xa1);
        e.mem.set_u32(pointers + 4, 0xa2);
        let chunks = e.mem.alloc(0x18);
        for (i, word) in [0xb1u32, 0x10, 0, 0xb2, 0x20, 0].into_iter().enumerate() {
            e.mem.set_u32(chunks + 4 * i as u32, word);
        }
        let data = e.mem.alloc(0x70);
        e.mem.set_u32(data + 0xc, 0xc1);
        e.mem.set_u32(data + 0x2c, 0xd1);
        e.mem.set_u32(data + 0x30, 0);
        e.mem.set_u32(data + 0x34, pointers);
        e.mem.set_u32(data + 0x38, 2);
        e.mem.set_u32(data + 0x3c, 4);
        e.mem.set_u32(data + 0x40, chunks);
        e.mem.set_u32(data + 0x44, 2);
        e.mem.set_u32(data + 0x48, 0x8000_0002);
        e.mem.set_u32(data + 0x4c, 0x2000);
        e.mem.set_u32(data + 0x50, 3);
        e.mem.set_u32(data + 0x54, 5);
        e.mem.set_u32(data + 0x58, 0x3000);
        e.mem.set_u32(data + 0x5c, 1);
        e.mem.set_u32(data + 0x60, 6);
        (data, pointers)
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
    const FREE_BLOCK_DOUBLE: u32 = 0x0900_0010;
    const FREE_DATA_DOUBLE: u32 = 0x0900_0020;
    #[test]
    fn hkp_packfile_data_get_contents_pointer() {
        Diff::new(entry!(0x00e0_55f0, service_ops::hkpackfiledata::hkp_packfile_data_get_contents_pointer(Ptr, u32, u32) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x0126_8000, 0x1000);


        let data = pointer_fixture(e, 1);
        e.mem.set_u32(data + 8, 0);
args![data, 0u32, 0u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_packfile_data_destruct() {
        Diff::new(entry!(
            0x00e0_57c0,
            service_ops::hkpackfiledata::hkp_packfile_data_destruct(Ptr)
        ))
        .goes_by_address(&[0x00e0_5370, 0x00c8_5750, 0x00c8_56c0, 0x00d8_77d0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x0126_8000, 0x1000);

            let _allocator = install_allocator(e);
            let (data, _pointers) = destruct_fixture(e);
            args![data].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpmoppdefaultassembler {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    const GENERATOR_RESIZE: u32 = 0x00e0_6490;
    const VALIDATE_JUMP_COMMANDS: u32 = 0x00e0_6480;
    fn make_assembler(e: &mut Engine, capacity: u32) -> (u32, u32) {
        let this = e.mem.alloc(0x80);
        let generator = make_generator(e, capacity);
        e.mem.set_u32(this + 0x10, generator);
        (this, generator)
    }
    fn make_generator(e: &mut Engine, capacity: u32) -> u32 {
        let generator = e.mem.alloc(0x20);
        let buffer = e.mem.alloc(capacity);
        e.mem.set_u32(generator + 8, capacity);
        e.mem.set_u32(generator + 0x10, buffer);
        generator
    }
    const ARRAY_INSERT_AT: u32 = 0x00cd_1e20;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEM_COPY: u32 = 0x00cb_1260;
    fn install_arrays(e: &mut Engine) -> (u32, u32) {
        let allocator = make_object(e, 0x10, 0x0900_0010);
        let vtable = e.mem.u32(allocator);
        e.mem.set_u32(vtable + 4, 0x0900_0011);
        e.register(0x0900_0010, |e, a| {
            e.mem.free(a[1]);
            Ret::default()
        });
        e.register(0x0900_0011, |e, a| word(e.mem.alloc(a[1])));
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| word(router));
        e.register(ARRAY_RESERVE_MORE, |e, a| {
            let (array, element) = (a[1], a[2]);
            let old = e.mem.u32(array);
            let size = e.mem.u32(array + 4);
            let data = e.mem.alloc(16 * element);
            for index in 0..size * element / 4 {
                let value = e.mem.u32(old + 4 * index);
                e.mem.set_u32(data + 4 * index, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, 16);
            Ret::default()
        });
        e.register(ARRAY_INSERT_AT, |e, a| {
            let (array, index, source, count) = (a[0], a[2], a[3], a[4]);
            if e.mem.u32(array) == 0 {
                let data = e.mem.alloc(0x100);
                e.mem.set_u32(array, data);
            }
            let data = e.mem.u32(array);
            let size = e.mem.u32(array + 4);
            for position in (index..size).rev() {
                let value = e.mem.u32(data + 4 * position);
                e.mem.set_u32(data + 4 * (position + count), value);
            }
            for position in 0..count {
                let value = e.mem.u32(source + 4 * position);
                e.mem.set_u32(data + 4 * (index + position), value);
            }
            e.mem.set_u32(array + 4, size + count);
            Ret::default()
        });
        e.register(MEM_COPY, |e, a| {
            let bytes = e.mem.bytes(a[1], a[2]);
            e.mem.write(a[0], &bytes);
            word(a[0])
        });
        (allocator, router)
    }
    fn make_source(e: &mut Engine) -> u32 {
        let source = make_generator(e, 0x20);
        e.mem.set_u32(source + 0xc, 5);
        let top = e.mem.u32(source + 0x10) + 0x20;
        for index in 0..5u32 {
            e.mem.set_u8(top - 5 + index, 10 + index as u8);
        }
        let records = e.mem.alloc(0x40);
        e.mem.set_u32(records, 2);
        e.mem.set_u32(records + 4, 0x77);
        e.mem.set_u32(source + 0x14, records);
        e.mem.set_u32(source + 0x18, 1);
        e.mem.set_u32(source + 0x1c, 4);
        source
    }
    fn make_object(e: &mut Engine, slot: u32, target: u32) -> u32 {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + slot, target);
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }
    fn word(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    const FLOAT_TO_INT: u32 = 0x00cb_fef0;
    const FLOOR_TO_INT: u32 = 0x00cb_fe20;
    const HK_FLOOR: u32 = 0x00cb_fd80;

    fn install_float_doubles(e: &mut Engine) {
        e.register(
            FLOAT_TO_INT,
            |_, a| word(f32::from_bits(a[0]) as i32 as u32),
        );
        e.register(FLOOR_TO_INT, |_, a| {
            word(f32::from_bits(a[0]).floor() as i32 as u32)
        });
        e.register(HK_FLOOR, |_, a| Ret {
            st0: f64::from(f32::from_bits(a[0]).floor()),
            ..Ret::default()
        });
    }
    #[test]
    fn a_command_is_sized_to_its_value() {
        Diff::new(entry!(
            0x00e0_6bc0,
            service_ops::hkpmoppdefaultassembler::a_command_is_sized_to_its_value(Ptr, u32, i32)
        ))
        .goes_by_address(&[0x00e0_67b0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(GENERATOR_RESIZE, |_, _| Ret::default());
            e.register(VALIDATE_JUMP_COMMANDS, |_, _| Ret::default());

            let (this, _generator) = make_assembler(e, 0x40);
            args![this, 2u32, 0x50i32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_raw_word_command_returns_five() {
        Diff::new(entry!(0x00e0_6c20, service_ops::hkpmoppdefaultassembler::the_raw_word_command_returns_five(Ptr, u32) -> u32)).goes_by_address(&[0x00e0_69a0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.register(GENERATOR_RESIZE, |_, _| Ret::default());
        e.register(VALIDATE_JUMP_COMMANDS, |_, _| Ret::default());


        let (this, _generator) = make_assembler(e, 0x40);
args![this, 0x0102_0304u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_mopp_default_assembler_add_data_offset() {
        Diff::new(entry!(0x00e0_6c40, service_ops::hkpmoppdefaultassembler::hkp_mopp_default_assembler_add_data_offset(Ptr, i32, i32) -> u32)).goes_by_address(&[0x00e0_6800]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.register(GENERATOR_RESIZE, |_, _| Ret::default());
        e.register(VALIDATE_JUMP_COMMANDS, |_, _| Ret::default());


        let (this, _generator) = make_assembler(e, 0x40);
args![this, 0x0102i32, 0x0304i32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_mopp_default_assembler_check_and_add_properties() {
        Diff::new(entry!(0x00e0_6d70, service_ops::hkpmoppdefaultassembler::hkp_mopp_default_assembler_check_and_add_properties(Ptr, u32))).goes_by_address(&[0x00e0_67b0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.register(GENERATOR_RESIZE, |_, _| Ret::default());
        e.register(VALIDATE_JUMP_COMMANDS, |_, _| Ret::default());


        let (this, _generator) = make_assembler(e, 0x40);
args![this, 0x50u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn requantising_copies_the_words_when_there_is_no_room() {
        Diff::new(entry!(0x00e0_7070, service_ops::hkpmoppdefaultassembler::requantising_copies_the_words_when_there_is_no_room(Ptr, Ptr, Ptr))).goes_by_address(&[0x00e0_7040]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.register(GENERATOR_RESIZE, |_, _| Ret::default());
        e.register(VALIDATE_JUMP_COMMANDS, |_, _| Ret::default());


        let first = e.mem.alloc(0x40);
        let second = e.mem.alloc(0x40);
        let out = e.mem.alloc(0x20);
        e.mem.set_u8(out, 7);
        e.mem.set_i32(first + 0x24, 3);
        for (offset, value) in [(0x28, 11), (0x2c, 12), (0x30, 13)] {
            e.mem.set_i32(first + offset, value);
        }
        e.mem.set_i32(second + 8, 100);
args![first, second, out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_mopp_default_assembler_add_cut() {
        Diff::new(entry!(
            0x00e0_7550,
            service_ops::hkpmoppdefaultassembler::hkp_mopp_default_assembler_add_cut(Ptr, Ptr, Ptr)
        ))
        .goes_by_address(&[0x00e0_6920])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(GENERATOR_RESIZE, |_, _| Ret::default());
            e.register(VALIDATE_JUMP_COMMANDS, |_, _| Ret::default());

            let (this, _generator) = make_assembler(e, 0x40);
            let node = e.mem.alloc(0x80);
            let info = e.mem.alloc(0x80);
            e.mem.set_u8(node + 0x3b, 1);
            e.mem.set_u8(node + 0x3c, 2);
            e.mem.set_u32(info + 0x24, 2);
            e.mem.set_i32(info + 0x28, 10);
            e.mem.set_i32(info + 0x10, 50);
            e.mem.set_i32(info + 0xc, 26);
            e.mem.set_i32(info + 0x18, 0x12_3456);
            e.mem.set_i32(info + 0x14, 0x01_0203);
            args![this, node, info].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn copy_code_and_embed_terminals() {
        Diff::new(entry!(0x00e0_8380, service_ops::hkpmoppdefaultassembler::copy_code_and_embed_terminals(Ptr, Ptr, Ptr, Ptr) -> i32)).goes_by_address(&[0x00e0_6a60,0x00e0_6480,0x00e0_8320]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.register(GENERATOR_RESIZE, |_, _| Ret::default());
        e.register(VALIDATE_JUMP_COMMANDS, |_, _| Ret::default());


        install_arrays(e);
        let generator = make_generator(e, 0x40);
        let records = e.mem.alloc(0x40);
        e.mem.set_u32(generator + 0x14, records);
        e.mem.set_u32(generator + 0x1c, 4);
        let source = make_source(e);
        let assembler = e.mem.alloc(0x40);
        let terminals = e.mem.alloc(8);
        e.mem.set_u32(terminals + 4, 9);
args![generator, assembler, source, terminals].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_mopp_assembler_node_info_construct() {
        Diff::new(entry!(0x00e0_95d0, service_ops::hkpmoppdefaultassembler::hkp_mopp_assembler_node_info_construct(Ptr, Ptr, Ptr, Ptr) -> Ptr)).goes_by_address(&[0x00e0_66f0,0x00e0_94a0,0x00e0_9540]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.register(GENERATOR_RESIZE, |_, _| Ret::default());
        e.register(VALIDATE_JUMP_COMMANDS, |_, _| Ret::default());


        install_float_doubles(e);
        let this = e.mem.alloc(0x60);
        let source = e.mem.alloc(0x60);
        let node = e.mem.alloc(0x80);
        let origin = e.mem.alloc(0x10);
        for word in 0..0x12u32 {
            e.mem.set_u32(source + 4 * word, 0x1000 + word);
        }
        e.mem.set_u32(source, 4);
        e.mem.set_u32(node + 0x24, 2);
        e.mem.set_u32(node + 0x28, 5);
        for lane in 0..3u32 {
            e.mem.set_f32(node + 0x10 + 8 * lane, 100.0);
        }
        e.mem.set_f32(origin + 0xc, 1.0);
args![this, source, node, origin].to_vec()
}).run().assert_same();
    }
}

mod hkpmoppdefaultsplitter {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{service_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    type Log = Rc<RefCell<Vec<Vec<u32>>>>;
    type Table = Rc<Vec<Vec<(f32, f32)>>>;
    fn items(e: &mut Engine, array: u32, count: u32, third: u32) -> u32 {
        let at = e.mem.alloc(0x10);
        e.mem.set_u32(at, array);
        e.mem.set_u32(at + 4, count);
        e.mem.set_u32(at + 8, third);
        at
    }
    fn mediator(e: &mut Engine, log: &Log, count: u32, table: Table) -> u32 {
        e.register_double(M_COUNT, move |_, _| Ret {
            eax: count,
            ..Ret::default()
        });
        for (target, row_kind, write) in [(M_PROJECT, 0x18, true), (M_EXTENTS, 0x1c, false)] {
            let sink = Rc::clone(log);
            let table = Rc::clone(&table);
            e.register_double(target, move |e, a| {
                let (axis, primitives, count) = (a[2], a[3], a[4] as i32);
                push(&sink, vec![row_kind, a[1], axis, primitives, count as u32]);
                let (mut low, mut high) = (f32::INFINITY, f32::NEG_INFINITY);
                for i in 0..count.max(0) as u32 {
                    let primitive = primitives + 0x14 * i;
                    let index = e.mem.u32(primitive + 4) as usize;
                    let (l, h) = table[axis as usize][index];
                    if write {
                        e.mem.set_f32(primitive + 8, l);
                        e.mem.set_f32(primitive + 0xc, h);
                    }
                    low = low.min(l);
                    high = high.max(h);
                }
                e.mem.set_f32(a[5], low);
                e.mem.set_f32(a[6], high);
                Ret::default()
            });
        }
        let sink = Rc::clone(log);
        e.register_double(M_SPLIT, move |e, a| {
            let lanes: Vec<u32> = (0..4).map(|i| e.mem.u32(a[2] + 4 * i)).collect();
            let mut row = vec![0x20, a[1], a[3], a[4], a[5]];
            row.extend(lanes);
            push(&sink, row);
            for i in 0..5 {
                let value = e.mem.u32(a[1] + 4 * i);
                e.mem.set_u32(a[5] + 4 * i, value);
            }
            Ret::default()
        });
        e.register_double(M_PROPERTIES, |e, a| {
            e.mem.set_u32(a[2], 0);
            Ret {
                eax: 1,
                ..Ret::default()
            }
        });
        object(
            e,
            &[
                (0x10, M_COUNT),
                (0x18, M_PROJECT),
                (0x1c, M_EXTENTS),
                (0x20, M_SPLIT),
                (0x24, M_PROPERTIES),
            ],
        )
    }
    fn primitives(e: &mut Engine, count: u32) -> u32 {
        let at = e.mem.alloc(0x14 * count + 0x14);
        for i in 0..count {
            e.mem.set_u32(at + 0x14 * i, 10 * (i + 1));
            e.mem.set_u32(at + 0x14 * i + 4, i);
        }
        at
    }
    const M_COUNT: u32 = 0x0900_0701;
    const M_EXTENTS: u32 = 0x0900_0703;
    const M_PROJECT: u32 = 0x0900_0702;
    const M_PROPERTIES: u32 = 0x0900_0705;
    const M_SPLIT: u32 = 0x0900_0704;
    fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x80);
        for (offset, target) in slots {
            e.mem.set_u32(vtable + offset, *target);
        }
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object, vtable);
        object
    }
    fn push(log: &Log, row: Vec<u32>) {
        log.borrow_mut().push(row);
    }
    #[test]
    fn a_leaf_comes_off_the_second_free_list_with_its_extents() {
        Diff::new(entry!(0x00e0_9f80, service_ops::hkpmoppdefaultsplitter::a_leaf_comes_off_the_second_free_list_with_its_extents(Ptr, Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let log: Log = Rc::default();
        let intervals: Table = Rc::new(vec![vec![(1.0, 2.0)], vec![(3.0, 4.0)], vec![(5.0, 6.0)]]);
        let mediator = mediator(e, &log, 1, intervals);
        let this = e.mem.alloc(0x40);
        let descriptors = e.mem.alloc(0x80);
        let node = e.mem.alloc(0x80);
        let spare = e.mem.alloc(0x80);
        e.mem.set_u32(node, spare);
        e.mem.set_u32(this + 0x18, node);
        e.mem.set_u32(this + 0x1c, 2);
        e.mem.set_u32(this + 0x28, mediator);
        e.mem.set_u32(this + 0x34, descriptors);
        let array = primitives(e, 1);
        let description = items(e, array, 1, 0);
        let parent = 0x7777u32;
args![this, parent, description].to_vec()
}).run().assert_same();
    }
}

mod hkmonitorstreamanalyzer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const BAR_SCALE: u32 = 0x0102_fc70;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const COLOR_MAP_CLEAR: u32 = 0x00cb_1a90;
    const COLOR_MAP_DELETE: u32 = 0x00a2_9680;
    const COLOR_MAP_RESERVE: u32 = 0x00cb_1fe0;
    const CRT_MEMSET: u32 = 0x00ec_61c0;
    const DEFAULT_TOTAL: u32 = 0x0101_3974;
    const EASY_ALLOC: u32 = 0x00c8_5690;
    const EASY_FREE: u32 = 0x00c8_56c0;
    const FTOL: u32 = 0x00ec_62c0;
    const GLYPH_TABLE: u32 = 0x011b_dea0;
    const HUNDRED: u32 = 0x0101_7a40;
    const LIMIT_FLOOR_DOUBLE: u32 = 0x010e_a718;
    const LIMIT_FLOOR_FLOAT: u32 = 0x010e_a710;
    const LIMIT_UNSET: u32 = 0x0101_2054;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEM_SET: u32 = 0x00cb_1280;
    const ONE_DOUBLE: u32 = 0x0101_2070;
    const PRINTF: u32 = 0x00cc_0410;
    const QUARTER: u32 = 0x0102_90b0;
    const SMOOTHING: u32 = 0x0103_c7c8;
    const SMOOTH_LIMIT: u32 = 0x011b_dd84;
    const SNPRINTF: u32 = 0x00cb_0f60;
    const START_UNSET: u32 = 0x010e_a720;
    const STREAM_PUT_CHAR: u32 = 0x00cc_01a0;
    const STREAM_PUT_STRING: u32 = 0x00cc_01c0;
    const STREAM_WRITE: u32 = 0x00cc_0470;
    const STR_CASE_CMP: u32 = 0x00cb_0fe0;
    const STR_CMP: u32 = 0x00cb_0fa0;
    const STR_LEN: u32 = 0x00cb_10d0;
    const TEXT_STREAM_DELETE: u32 = 0x00cc_00e0;
    const TEXT_STREAM_NEW: u32 = 0x00cc_0630;
    const THOUSAND: u32 = 0x0101_7b70;
    const THOUSANDTH: u32 = 0x0101_6978;
    const TICK_THRESHOLD: u32 = 0x0101_712c;
    const TWO_POW_32: u32 = 0x0109_9378;
    const TWO_POW_32_DOUBLE: u32 = 0x0101_a6b8;
    const ALLOCATE: u32 = 0x4500_0100;
    const FREE_BLOCK: u32 = 0x4500_0101;
    const FREE_DATA: u32 = 0x4500_0102;
    fn grow(e: &mut Engine, array: u32, capacity: u32, element: u32) {
        let size = e.mem.u32(array + 4);
        let old = e.mem.u32(array);
        let new = e.mem.alloc(capacity.max(1) * element);
        if old != 0 && size != 0 {
            let bytes = e.mem.bytes(old, size * element);
            e.mem.write(new, &bytes);
        }
        e.mem.set_u32(array, new);
        e.mem.set_u32(array + 8, capacity);
    }
    const CHILDREN: u32 = 0x30;
    const COUNTS: u32 = 0x20;
    const NODE_NAME: u32 = 0x4c;
    const NODE_SIZE: u32 = 0x58;
    const NOT_OWNED: u32 = 0x8000_0000;
    const START_TIME: u32 = 0x40;
    fn adopt(e: &mut Engine, parent: u32, child: u32) {
        let mut data = e.mem.u32(parent + CHILDREN);
        if data == 0 {
            data = e.mem.alloc(64);
            e.mem.set_u32(parent + CHILDREN, data);
            e.mem.set_u32(parent + CHILDREN + 8, 16 | NOT_OWNED);
        }
        let size = e.mem.u32(parent + CHILDREN + 4);
        e.mem.set_u32(data + 4 * size, child);
        e.mem.set_u32(parent + CHILDREN + 4, size + 1);
        e.mem.set_u32(child + 0x48, parent);
    }
    fn named(e: &mut Engine, name: &str) -> u32 {
        let name = text(e, name);
        node(e, name, [0.0; 8], [0; 8])
    }
    fn node(e: &mut Engine, name: u32, values: [f32; 8], counts: [u16; 8]) -> u32 {
        let node = e.mem.alloc(NODE_SIZE);
        for (slot, value) in values.into_iter().enumerate() {
            e.mem.set_f32(node + 4 * slot as u32, value);
        }
        for (slot, count) in counts.into_iter().enumerate() {
            e.mem.set_u16(node + COUNTS + 2 * slot as u32, count);
        }
        e.mem.set_u32(node + NODE_NAME, name);
        e.mem.set_u32(node + CHILDREN + 8, NOT_OWNED);
        node
    }
    fn text(e: &mut Engine, string: &str) -> u32 {
        let at = e.mem.alloc(string.len() as u32 + 1);
        e.mem.set_cstr(at, string.as_bytes());
        at
    }
    const MEM_COPY: u32 = 0x00cb_1260;
    const NODE_KIND: u32 = 0x54;
    fn analyzer(e: &mut Engine, threads: u32) -> u32 {
        let this = e.mem.alloc(0x30);
        let arrays = e.mem.alloc(12 * threads.max(1));
        for thread in 0..threads {
            e.mem.set_u32(arrays + 12 * thread + 8, NOT_OWNED);
        }
        e.mem.set_u32(this, arrays);
        e.mem.set_u32(this + 4, threads);
        let buffer = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0xc, buffer);
        this
    }
    fn put_words(e: &mut Engine, words: &[u32]) -> (u32, u32) {
        let begin = e.mem.alloc(4 * words.len() as u32 + 4);
        for (index, word) in words.iter().enumerate() {
            e.mem.set_u32(begin + 4 * index as u32, *word);
        }
        (begin, begin + 4 * words.len() as u32)
    }
    fn record_printf(e: &mut Engine) -> Rc<RefCell<Vec<PrintEvent>>> {
        let events = Rc::new(RefCell::new(Vec::new()));
        let seen = events.clone();
        e.register_double(PRINTF, move |e, a| {
            let indented = [
                0x010e_a7d4u32,
                0x010e_a7bc,
                0x010e_a784,
                0x010e_a768,
                0x010e_a7a0,
                0x010e_a754,
                0x010e_a724,
            ];
            if indented.contains(&a[1]) {
                let length = e.mem.cstr(a[2]).len();
                seen.borrow_mut().push((a[1], length, a[3..].to_vec()));
            } else {
                seen.borrow_mut().push((a[1], 0, a[2..].to_vec()));
            }
            Ret::default()
        });
        events
    }
    fn router_of(e: &mut Engine) -> u32 {
        e.call(MEMORY_ROUTER, &args![]).u32()
    }
    fn tag(e: &mut Engine, tag: u8, name: &str) -> u32 {
        let at = e.mem.alloc(name.len() as u32 + 3);
        e.mem.set_u8(at, tag);
        e.mem.set_u8(at + 1, b' ');
        e.mem.set_cstr(at + 2, name.as_bytes());
        at
    }
    type PrintEvent = (u32, usize, Vec<u32>);
    const SIZE_MAP_GET: u32 = 0x00d8_7800;
    const SIZE_MAP_INSERT: u32 = 0x00d8_74d0;
    fn install_size_map(e: &mut Engine) -> SizeMapEntries {
        let entries: SizeMapEntries = Rc::new(RefCell::new(Vec::new()));
        let found = entries.clone();
        e.register_double(SIZE_MAP_GET, move |e, a| {
            let key = e.mem.cstr(a[1]);
            let value = found
                .borrow()
                .iter()
                .find(|entry| entry.0 == key)
                .map_or(a[2], |entry| entry.1);
            Ret {
                eax: value,
                ..Ret::default()
            }
        });
        let inserted = entries.clone();
        e.register_double(SIZE_MAP_INSERT, move |e, a| {
            let key = e.mem.cstr(a[1]);
            let mut entries = inserted.borrow_mut();
            entries.push((key, a[2]));
            let count = entries.len() as u32;
            e.mem.set_u32(a[0] + 4, count);
            Ret::default()
        });
        entries
    }
    type SizeMapEntries = Rc<RefCell<Vec<(Vec<u8>, u32)>>>;
    #[test]
    fn draw_number() {
        Diff::new(entry!(
            0x00e0_c210,
            service_ops::hkmonitorstreamanalyzer::draw_number(u32, i32, u32)
        ))
        .goes_by_address(&[0x00e0_c1c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.put_vtable(0x4400_0000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_DATA]);
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, 0x4400_0000);
            let router = e.mem.alloc(0x24);
            for offset in [0xc, 0x10, 0x14] {
                e.mem.set_u32(router + offset, allocator);
            }
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register(ALLOCATE, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            e.register(FREE_BLOCK, |_, _| Ret::default());
            e.register(FREE_DATA, |_, _| Ret::default());
            e.register(PRINTF, |_, _| Ret::default());
            e.register(SNPRINTF, |_, _| Ret::default());
            e.register(MEM_SET, |e, a| {
                for at in 0..a[2] {
                    e.mem.set_u8(a[0] + at, a[1] as u8);
                }
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register(ARRAY_RESERVE, |e, a| {
                grow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            e.register(ARRAY_RESERVE_MORE, |e, a| {
                let capacity = e.mem.u32(a[1] + 8) & CAPACITY_MASK;
                grow(e, a[1], (capacity * 2).max(4), a[2]);
                Ret::default()
            });
            e.register(STR_CMP, |e, a| {
                let (first, second) = (e.mem.cstr(a[0]), e.mem.cstr(a[1]));
                Ret {
                    eax: match first.cmp(&second) {
                        std::cmp::Ordering::Less => u32::MAX,
                        std::cmp::Ordering::Equal => 0,
                        std::cmp::Ordering::Greater => 1,
                    },
                    ..Ret::default()
                }
            });
            e.register(STR_CASE_CMP, |e, a| {
                let first = e.mem.cstr(a[0]).to_ascii_lowercase();
                let second = e.mem.cstr(a[1]).to_ascii_lowercase();
                Ret {
                    eax: match first.cmp(&second) {
                        std::cmp::Ordering::Less => u32::MAX,
                        std::cmp::Ordering::Equal => 0,
                        std::cmp::Ordering::Greater => 1,
                    },
                    ..Ret::default()
                }
            });
            e.register(0x00dd_eff0, |_, _| Ret::default());
            e.register(STR_LEN, |e, a| Ret {
                eax: e.mem.cstr(a[0]).len() as u32,
                ..Ret::default()
            });
            e.register(CRT_MEMSET, |e, a| {
                for at in 0..a[2] {
                    e.mem.set_u8(a[0] + at, a[1] as u8);
                }
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register(FTOL, |_, a| {
                let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                Ret {
                    eax: value.trunc() as i64 as u32,
                    ..Ret::default()
                }
            });
            e.register(EASY_ALLOC, |e, a| Ret {
                eax: e.mem.alloc(a[1].max(8)),
                ..Ret::default()
            });
            for address in [
                EASY_FREE,
                STREAM_WRITE,
                STREAM_PUT_CHAR,
                STREAM_PUT_STRING,
                TEXT_STREAM_NEW,
                TEXT_STREAM_DELETE,
                COLOR_MAP_RESERVE,
                COLOR_MAP_CLEAR,
                COLOR_MAP_DELETE,
            ] {
                e.register(address, |_, _| Ret::default());
            }
            e.mem.set_f64(HUNDRED, 100.0);
            e.mem.set_f32(TWO_POW_32, 4_294_967_296.0);
            e.mem.set_f64(TWO_POW_32_DOUBLE, 4_294_967_296.0);
            e.mem.set_f64(ONE_DOUBLE, 1.0);
            e.mem.set_f32(LIMIT_UNSET, -1.0);
            e.mem.set_f32(TICK_THRESHOLD, 5.0);
            e.mem.set_f64(THOUSANDTH, f64::from(0.001f32));
            e.mem.set_f64(THOUSAND, 1000.0);
            e.mem.set_f64(QUARTER, 0.25);
            e.mem.set_f64(SMOOTHING, f64::from(0.05f32));
            e.mem.set_f64(LIMIT_FLOOR_DOUBLE, 16666.0);
            e.mem.set_f32(LIMIT_FLOOR_FLOAT, 16666.0);
            e.mem.set_f32(START_UNSET, 1.0e30);
            e.mem.set_f32(SMOOTH_LIMIT, 20000.0);
            e.mem.set_f32(DEFAULT_TOTAL, 1000.0);
            e.mem.set_f64(BAR_SCALE, 20.0);

            for digit in 0..8u32 {
                let rows = e.mem.alloc(0x20);
                e.mem.set_u32(rows + 0x18, 0xf000_0000u32 >> (4 * digit));
                e.mem.set_u32(GLYPH_TABLE + 4 * digit, rows);
            }
            let image = e.mem.alloc(32 * 7 * 4);
            args![image, 1234i32, 32u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_running_node_search_starts_at_the_candidate_and_goes_down() {
        Diff::new(entry!(0x00e0_cc40, service_ops::hkmonitorstreamanalyzer::the_running_node_search_starts_at_the_candidate_and_goes_down(u32, u32, f64, u32) -> u32)).goes_by_address(&[0x00e1_0820]).allow_nan_payloads().max_calls(2000).float_sweep(24).inputs(&[engine_core::typed::diff::Input::Of(&[0,1,2,3])]).setup(|e,c|{


        e.map(0x0100_0000, 0x0030_0000);
        e.put_vtable(0x4400_0000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_DATA]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x4400_0000);
        let router = e.mem.alloc(0x24);
        for offset in [0xc, 0x10, 0x14] {
            e.mem.set_u32(router + offset, allocator);
        }
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(ALLOCATE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register(FREE_BLOCK, |_, _| Ret::default());
        e.register(FREE_DATA, |_, _| Ret::default());
        e.register(PRINTF, |_, _| Ret::default());
        e.register(SNPRINTF, |_, _| Ret::default());
        e.register(MEM_SET, |e, a| {
            for at in 0..a[2] {
                e.mem.set_u8(a[0] + at, a[1] as u8);
            }
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        e.register(ARRAY_RESERVE, |e, a| {
            grow(e, a[1], a[2], a[3]);
            Ret::default()
        });
        e.register(ARRAY_RESERVE_MORE, |e, a| {
            let capacity = e.mem.u32(a[1] + 8) & CAPACITY_MASK;
            grow(e, a[1], (capacity * 2).max(4), a[2]);
            Ret::default()
        });
        e.register(STR_CMP, |e, a| {
            let (first, second) = (e.mem.cstr(a[0]), e.mem.cstr(a[1]));
            Ret {
                eax: match first.cmp(&second) {
                    std::cmp::Ordering::Less => u32::MAX,
                    std::cmp::Ordering::Equal => 0,
                    std::cmp::Ordering::Greater => 1,
                },
                ..Ret::default()
            }
        });
        e.register(STR_CASE_CMP, |e, a| {
            let first = e.mem.cstr(a[0]).to_ascii_lowercase();
            let second = e.mem.cstr(a[1]).to_ascii_lowercase();
            Ret {
                eax: match first.cmp(&second) {
                    std::cmp::Ordering::Less => u32::MAX,
                    std::cmp::Ordering::Equal => 0,
                    std::cmp::Ordering::Greater => 1,
                },
                ..Ret::default()
            }
        });
        e.register(0x00dd_eff0, |_, _| Ret::default());
        e.register(STR_LEN, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });
        e.register(CRT_MEMSET, |e, a| {
            for at in 0..a[2] {
                e.mem.set_u8(a[0] + at, a[1] as u8);
            }
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        e.register(FTOL, |_, a| {
            let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
            Ret {
                eax: value.trunc() as i64 as u32,
                ..Ret::default()
            }
        });
        e.register(EASY_ALLOC, |e, a| Ret {
            eax: e.mem.alloc(a[1].max(8)),
            ..Ret::default()
        });
        for address in [
            EASY_FREE,
            STREAM_WRITE,
            STREAM_PUT_CHAR,
            STREAM_PUT_STRING,
            TEXT_STREAM_NEW,
            TEXT_STREAM_DELETE,
            COLOR_MAP_RESERVE,
            COLOR_MAP_CLEAR,
            COLOR_MAP_DELETE,
        ] {
            e.register(address, |_, _| Ret::default());
        }
        e.mem.set_f64(HUNDRED, 100.0);
        e.mem.set_f32(TWO_POW_32, 4_294_967_296.0);
        e.mem.set_f64(TWO_POW_32_DOUBLE, 4_294_967_296.0);
        e.mem.set_f64(ONE_DOUBLE, 1.0);
        e.mem.set_f32(LIMIT_UNSET, -1.0);
        e.mem.set_f32(TICK_THRESHOLD, 5.0);
        e.mem.set_f64(THOUSANDTH, f64::from(0.001f32));
        e.mem.set_f64(THOUSAND, 1000.0);
        e.mem.set_f64(QUARTER, 0.25);
        e.mem.set_f64(SMOOTHING, f64::from(0.05f32));
        e.mem.set_f64(LIMIT_FLOOR_DOUBLE, 16666.0);
        e.mem.set_f32(LIMIT_FLOOR_FLOAT, 16666.0);
        e.mem.set_f32(START_UNSET, 1.0e30);
        e.mem.set_f32(SMOOTH_LIMIT, 20000.0);
        e.mem.set_f32(DEFAULT_TOTAL, 1000.0);
        e.mem.set_f64(BAR_SCALE, 20.0);

        let fallback = named(e, "fallback");
        let running = named(e, "running");
        e.mem.set_f64(running + START_TIME, 1.0);
        e.mem.set_f32(running, 10.0);
        adopt(e, fallback, running);
        let start = named(e, "start");
        e.mem.set_f64(start + START_TIME, 2.0);
        e.mem.set_f32(start, 4.0);
let (candidate,time)=match c.word(0){0=>(start,5.0f64),1=>(start,7.0),2=>(0,5.0),_=>(0,20.0)};
args![fallback, candidate, time, 0u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn a_recorded_frame_is_copied_into_the_buffer_and_the_thread_array() {
        Diff::new(entry!(0x00e0_ce00, service_ops::hkmonitorstreamanalyzer::a_recorded_frame_is_copied_into_the_buffer_and_the_thread_array(Ptr, Ptr, u32, u32, Ptr) -> Ptr)).goes_by_address(&[0x00c8_5750,0x00c9_0940,0x00e0_c320]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.put_vtable(0x4400_0000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_DATA]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x4400_0000);
        let router = e.mem.alloc(0x24);
        for offset in [0xc, 0x10, 0x14] {
            e.mem.set_u32(router + offset, allocator);
        }
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(ALLOCATE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register(FREE_BLOCK, |_, _| Ret::default());
        e.register(FREE_DATA, |_, _| Ret::default());
        e.register(PRINTF, |_, _| Ret::default());
        e.register(SNPRINTF, |_, _| Ret::default());
        e.register(MEM_SET, |e, a| {
            for at in 0..a[2] {
                e.mem.set_u8(a[0] + at, a[1] as u8);
            }
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        e.register(ARRAY_RESERVE, |e, a| {
            grow(e, a[1], a[2], a[3]);
            Ret::default()
        });
        e.register(ARRAY_RESERVE_MORE, |e, a| {
            let capacity = e.mem.u32(a[1] + 8) & CAPACITY_MASK;
            grow(e, a[1], (capacity * 2).max(4), a[2]);
            Ret::default()
        });
        e.register(STR_CMP, |e, a| {
            let (first, second) = (e.mem.cstr(a[0]), e.mem.cstr(a[1]));
            Ret {
                eax: match first.cmp(&second) {
                    std::cmp::Ordering::Less => u32::MAX,
                    std::cmp::Ordering::Equal => 0,
                    std::cmp::Ordering::Greater => 1,
                },
                ..Ret::default()
            }
        });
        e.register(STR_CASE_CMP, |e, a| {
            let first = e.mem.cstr(a[0]).to_ascii_lowercase();
            let second = e.mem.cstr(a[1]).to_ascii_lowercase();
            Ret {
                eax: match first.cmp(&second) {
                    std::cmp::Ordering::Less => u32::MAX,
                    std::cmp::Ordering::Equal => 0,
                    std::cmp::Ordering::Greater => 1,
                },
                ..Ret::default()
            }
        });
        e.register(0x00dd_eff0, |_, _| Ret::default());
        e.register(STR_LEN, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });
        e.register(CRT_MEMSET, |e, a| {
            for at in 0..a[2] {
                e.mem.set_u8(a[0] + at, a[1] as u8);
            }
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        e.register(FTOL, |_, a| {
            let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
            Ret {
                eax: value.trunc() as i64 as u32,
                ..Ret::default()
            }
        });
        e.register(EASY_ALLOC, |e, a| Ret {
            eax: e.mem.alloc(a[1].max(8)),
            ..Ret::default()
        });
        for address in [
            EASY_FREE,
            STREAM_WRITE,
            STREAM_PUT_CHAR,
            STREAM_PUT_STRING,
            TEXT_STREAM_NEW,
            TEXT_STREAM_DELETE,
            COLOR_MAP_RESERVE,
            COLOR_MAP_CLEAR,
            COLOR_MAP_DELETE,
        ] {
            e.register(address, |_, _| Ret::default());
        }
        e.mem.set_f64(HUNDRED, 100.0);
        e.mem.set_f32(TWO_POW_32, 4_294_967_296.0);
        e.mem.set_f64(TWO_POW_32_DOUBLE, 4_294_967_296.0);
        e.mem.set_f64(ONE_DOUBLE, 1.0);
        e.mem.set_f32(LIMIT_UNSET, -1.0);
        e.mem.set_f32(TICK_THRESHOLD, 5.0);
        e.mem.set_f64(THOUSANDTH, f64::from(0.001f32));
        e.mem.set_f64(THOUSAND, 1000.0);
        e.mem.set_f64(QUARTER, 0.25);
        e.mem.set_f64(SMOOTHING, f64::from(0.05f32));
        e.mem.set_f64(LIMIT_FLOOR_DOUBLE, 16666.0);
        e.mem.set_f32(LIMIT_FLOOR_FLOAT, 16666.0);
        e.mem.set_f32(START_UNSET, 1.0e30);
        e.mem.set_f32(SMOOTH_LIMIT, 20000.0);
        e.mem.set_f32(DEFAULT_TOTAL, 1000.0);
        e.mem.set_f64(BAR_SCALE, 20.0);

        e.register(MEM_COPY, |_, _| Ret::default());
        let this = e.mem.alloc(0x20);
        let threads = e.mem.alloc(24);
        e.mem.set_u32(threads + 8, NOT_OWNED);
        e.mem.set_u32(threads + 12 + 8, NOT_OWNED);
        let buffer = e.mem.alloc(0x40);
        e.mem.set_u32(this, threads);
        e.mem.set_u32(this + 0xc, buffer);
        e.mem.set_u32(this + 0x10, 8);
        e.mem.set_u32(this + 0x14, 0x30 | NOT_OWNED);
        let frame = e.mem.alloc(0x24);
        for word in 0..9 {
            e.mem.set_u32(frame + 4 * word, 0x500 + word);
        }
        e.mem.set_u32(frame + 0x18, 1);
        let out = e.mem.alloc(4);
        e.mem.set_u8(out, 0xaa);
        let source = e.mem.alloc(0x20);

args![this, out, source, source + 0x10, frame].to_vec()
}).run().assert_same();
    }

    #[test]
    fn merging_children_creates_the_missing_ones_and_blends_one_value() {
        Diff::new(entry!(0x00e0_d180, service_ops::hkmonitorstreamanalyzer::merging_children_creates_the_missing_ones_and_blends_one_value(u32, u32, i32, u32, f32))).goes_by_address(&[0x00e0_c690,0x00c8_5750,0x00e0_d000]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.put_vtable(0x4400_0000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_DATA]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x4400_0000);
        let router = e.mem.alloc(0x24);
        for offset in [0xc, 0x10, 0x14] {
            e.mem.set_u32(router + offset, allocator);
        }
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(ALLOCATE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register(FREE_BLOCK, |_, _| Ret::default());
        e.register(FREE_DATA, |_, _| Ret::default());
        e.register(PRINTF, |_, _| Ret::default());
        e.register(SNPRINTF, |_, _| Ret::default());
        e.register(MEM_SET, |e, a| {
            for at in 0..a[2] {
                e.mem.set_u8(a[0] + at, a[1] as u8);
            }
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        e.register(ARRAY_RESERVE, |e, a| {
            grow(e, a[1], a[2], a[3]);
            Ret::default()
        });
        e.register(ARRAY_RESERVE_MORE, |e, a| {
            let capacity = e.mem.u32(a[1] + 8) & CAPACITY_MASK;
            grow(e, a[1], (capacity * 2).max(4), a[2]);
            Ret::default()
        });
        e.register(STR_CMP, |e, a| {
            let (first, second) = (e.mem.cstr(a[0]), e.mem.cstr(a[1]));
            Ret {
                eax: match first.cmp(&second) {
                    std::cmp::Ordering::Less => u32::MAX,
                    std::cmp::Ordering::Equal => 0,
                    std::cmp::Ordering::Greater => 1,
                },
                ..Ret::default()
            }
        });
        e.register(STR_CASE_CMP, |e, a| {
            let first = e.mem.cstr(a[0]).to_ascii_lowercase();
            let second = e.mem.cstr(a[1]).to_ascii_lowercase();
            Ret {
                eax: match first.cmp(&second) {
                    std::cmp::Ordering::Less => u32::MAX,
                    std::cmp::Ordering::Equal => 0,
                    std::cmp::Ordering::Greater => 1,
                },
                ..Ret::default()
            }
        });
        e.register(0x00dd_eff0, |_, _| Ret::default());
        e.register(STR_LEN, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });
        e.register(CRT_MEMSET, |e, a| {
            for at in 0..a[2] {
                e.mem.set_u8(a[0] + at, a[1] as u8);
            }
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        e.register(FTOL, |_, a| {
            let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
            Ret {
                eax: value.trunc() as i64 as u32,
                ..Ret::default()
            }
        });
        e.register(EASY_ALLOC, |e, a| Ret {
            eax: e.mem.alloc(a[1].max(8)),
            ..Ret::default()
        });
        for address in [
            EASY_FREE,
            STREAM_WRITE,
            STREAM_PUT_CHAR,
            STREAM_PUT_STRING,
            TEXT_STREAM_NEW,
            TEXT_STREAM_DELETE,
            COLOR_MAP_RESERVE,
            COLOR_MAP_CLEAR,
            COLOR_MAP_DELETE,
        ] {
            e.register(address, |_, _| Ret::default());
        }
        e.mem.set_f64(HUNDRED, 100.0);
        e.mem.set_f32(TWO_POW_32, 4_294_967_296.0);
        e.mem.set_f64(TWO_POW_32_DOUBLE, 4_294_967_296.0);
        e.mem.set_f64(ONE_DOUBLE, 1.0);
        e.mem.set_f32(LIMIT_UNSET, -1.0);
        e.mem.set_f32(TICK_THRESHOLD, 5.0);
        e.mem.set_f64(THOUSANDTH, f64::from(0.001f32));
        e.mem.set_f64(THOUSAND, 1000.0);
        e.mem.set_f64(QUARTER, 0.25);
        e.mem.set_f64(SMOOTHING, f64::from(0.05f32));
        e.mem.set_f64(LIMIT_FLOOR_DOUBLE, 16666.0);
        e.mem.set_f32(LIMIT_FLOOR_FLOAT, 16666.0);
        e.mem.set_f32(START_UNSET, 1.0e30);
        e.mem.set_f32(SMOOTH_LIMIT, 20000.0);
        e.mem.set_f32(DEFAULT_TOTAL, 1000.0);
        e.mem.set_f64(BAR_SCALE, 20.0);

        let dest = named(e, "dst");
        let existing = named(e, "A");
        e.mem.set_f32(existing + 24, 1.0);
        adopt(e, dest, existing);
        let source = named(e, "src");
        let (first, second, nested) = (named(e, "A"), named(e, "B"), named(e, "G"));
        for (node, value, count) in [(first, 10.0f32, 3u16), (second, 20.0, 4), (nested, 4.0, 1)] {
            e.mem.set_f32(node + 8, value);
            e.mem.set_u16(node + COUNTS + 4, count);
        }
        e.mem.set_u32(second + NODE_KIND, 5);
        adopt(e, source, first);
        adopt(e, source, second);
        adopt(e, first, nested);

args![dest, source, 9i32, 2u32, 0.25f32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn adding_trees_sums_the_values_and_makes_missing_children() {
        Diff::new(entry!(0x00e0_d880, service_ops::hkmonitorstreamanalyzer::adding_trees_sums_the_values_and_makes_missing_children(u32, u32))).goes_by_address(&[0x00e0_cb80,0x00c8_5750,0x00e0_d000]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.put_vtable(0x4400_0000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_DATA]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x4400_0000);
        let router = e.mem.alloc(0x24);
        for offset in [0xc, 0x10, 0x14] {
            e.mem.set_u32(router + offset, allocator);
        }
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(ALLOCATE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register(FREE_BLOCK, |_, _| Ret::default());
        e.register(FREE_DATA, |_, _| Ret::default());
        e.register(PRINTF, |_, _| Ret::default());
        e.register(SNPRINTF, |_, _| Ret::default());
        e.register(MEM_SET, |e, a| {
            for at in 0..a[2] {
                e.mem.set_u8(a[0] + at, a[1] as u8);
            }
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        e.register(ARRAY_RESERVE, |e, a| {
            grow(e, a[1], a[2], a[3]);
            Ret::default()
        });
        e.register(ARRAY_RESERVE_MORE, |e, a| {
            let capacity = e.mem.u32(a[1] + 8) & CAPACITY_MASK;
            grow(e, a[1], (capacity * 2).max(4), a[2]);
            Ret::default()
        });
        e.register(STR_CMP, |e, a| {
            let (first, second) = (e.mem.cstr(a[0]), e.mem.cstr(a[1]));
            Ret {
                eax: match first.cmp(&second) {
                    std::cmp::Ordering::Less => u32::MAX,
                    std::cmp::Ordering::Equal => 0,
                    std::cmp::Ordering::Greater => 1,
                },
                ..Ret::default()
            }
        });
        e.register(STR_CASE_CMP, |e, a| {
            let first = e.mem.cstr(a[0]).to_ascii_lowercase();
            let second = e.mem.cstr(a[1]).to_ascii_lowercase();
            Ret {
                eax: match first.cmp(&second) {
                    std::cmp::Ordering::Less => u32::MAX,
                    std::cmp::Ordering::Equal => 0,
                    std::cmp::Ordering::Greater => 1,
                },
                ..Ret::default()
            }
        });
        e.register(0x00dd_eff0, |_, _| Ret::default());
        e.register(STR_LEN, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });
        e.register(CRT_MEMSET, |e, a| {
            for at in 0..a[2] {
                e.mem.set_u8(a[0] + at, a[1] as u8);
            }
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        e.register(FTOL, |_, a| {
            let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
            Ret {
                eax: value.trunc() as i64 as u32,
                ..Ret::default()
            }
        });
        e.register(EASY_ALLOC, |e, a| Ret {
            eax: e.mem.alloc(a[1].max(8)),
            ..Ret::default()
        });
        for address in [
            EASY_FREE,
            STREAM_WRITE,
            STREAM_PUT_CHAR,
            STREAM_PUT_STRING,
            TEXT_STREAM_NEW,
            TEXT_STREAM_DELETE,
            COLOR_MAP_RESERVE,
            COLOR_MAP_CLEAR,
            COLOR_MAP_DELETE,
        ] {
            e.register(address, |_, _| Ret::default());
        }
        e.mem.set_f64(HUNDRED, 100.0);
        e.mem.set_f32(TWO_POW_32, 4_294_967_296.0);
        e.mem.set_f64(TWO_POW_32_DOUBLE, 4_294_967_296.0);
        e.mem.set_f64(ONE_DOUBLE, 1.0);
        e.mem.set_f32(LIMIT_UNSET, -1.0);
        e.mem.set_f32(TICK_THRESHOLD, 5.0);
        e.mem.set_f64(THOUSANDTH, f64::from(0.001f32));
        e.mem.set_f64(THOUSAND, 1000.0);
        e.mem.set_f64(QUARTER, 0.25);
        e.mem.set_f64(SMOOTHING, f64::from(0.05f32));
        e.mem.set_f64(LIMIT_FLOOR_DOUBLE, 16666.0);
        e.mem.set_f32(LIMIT_FLOOR_FLOAT, 16666.0);
        e.mem.set_f32(START_UNSET, 1.0e30);
        e.mem.set_f32(SMOOTH_LIMIT, 20000.0);
        e.mem.set_f32(DEFAULT_TOTAL, 1000.0);
        e.mem.set_f64(BAR_SCALE, 20.0);

        let dest = named(e, "d");
        let existing = node(
            e,
            0,
            [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0],
            [1, 2, 3, 4, 5, 6, 7, 8],
        );
        let name = text(e, "A");
        e.mem.set_u32(existing + NODE_NAME, name);
        adopt(e, dest, existing);
        let source = named(e, "s");
        let same = node(e, 0, [10.0; 8], [10; 8]);
        let name = text(e, "A");
        e.mem.set_u32(same + NODE_NAME, name);
        let extra = node(e, 0, [5.0; 8], [2; 8]);
        let name = text(e, "B");
        e.mem.set_u32(extra + NODE_NAME, name);
        e.mem.set_u32(extra + NODE_KIND, 7);
        let deeper = node(e, 0, [0.5; 8], [1; 8]);
        let name = text(e, "C");
        e.mem.set_u32(deeper + NODE_NAME, name);
        adopt(e, source, same);
        adopt(e, source, extra);
        adopt(e, extra, deeper);
args![dest, source].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_monitor_stream_analyzer_write_raw_statistics() {
        Diff::new(entry!(
            0x00e0_eef0,
            service_ops::hkmonitorstreamanalyzer::hk_monitor_stream_analyzer_write_raw_statistics(
                Ptr, u32
            )
        ))
        .goes_by_address(&[0x00e1_08b0, 0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.put_vtable(0x4400_0000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_DATA]);
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, 0x4400_0000);
            let router = e.mem.alloc(0x24);
            for offset in [0xc, 0x10, 0x14] {
                e.mem.set_u32(router + offset, allocator);
            }
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register(ALLOCATE, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            e.register(FREE_BLOCK, |_, _| Ret::default());
            e.register(FREE_DATA, |_, _| Ret::default());
            e.register(PRINTF, |_, _| Ret::default());
            e.register(SNPRINTF, |_, _| Ret::default());
            e.register(MEM_SET, |e, a| {
                for at in 0..a[2] {
                    e.mem.set_u8(a[0] + at, a[1] as u8);
                }
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register(ARRAY_RESERVE, |e, a| {
                grow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            e.register(ARRAY_RESERVE_MORE, |e, a| {
                let capacity = e.mem.u32(a[1] + 8) & CAPACITY_MASK;
                grow(e, a[1], (capacity * 2).max(4), a[2]);
                Ret::default()
            });
            e.register(STR_CMP, |e, a| {
                let (first, second) = (e.mem.cstr(a[0]), e.mem.cstr(a[1]));
                Ret {
                    eax: match first.cmp(&second) {
                        std::cmp::Ordering::Less => u32::MAX,
                        std::cmp::Ordering::Equal => 0,
                        std::cmp::Ordering::Greater => 1,
                    },
                    ..Ret::default()
                }
            });
            e.register(STR_CASE_CMP, |e, a| {
                let first = e.mem.cstr(a[0]).to_ascii_lowercase();
                let second = e.mem.cstr(a[1]).to_ascii_lowercase();
                Ret {
                    eax: match first.cmp(&second) {
                        std::cmp::Ordering::Less => u32::MAX,
                        std::cmp::Ordering::Equal => 0,
                        std::cmp::Ordering::Greater => 1,
                    },
                    ..Ret::default()
                }
            });
            e.register(0x00dd_eff0, |_, _| Ret::default());
            e.register(STR_LEN, |e, a| Ret {
                eax: e.mem.cstr(a[0]).len() as u32,
                ..Ret::default()
            });
            e.register(CRT_MEMSET, |e, a| {
                for at in 0..a[2] {
                    e.mem.set_u8(a[0] + at, a[1] as u8);
                }
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register(FTOL, |_, a| {
                let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                Ret {
                    eax: value.trunc() as i64 as u32,
                    ..Ret::default()
                }
            });
            e.register(EASY_ALLOC, |e, a| Ret {
                eax: e.mem.alloc(a[1].max(8)),
                ..Ret::default()
            });
            for address in [
                EASY_FREE,
                STREAM_WRITE,
                STREAM_PUT_CHAR,
                STREAM_PUT_STRING,
                TEXT_STREAM_NEW,
                TEXT_STREAM_DELETE,
                COLOR_MAP_RESERVE,
                COLOR_MAP_CLEAR,
                COLOR_MAP_DELETE,
            ] {
                e.register(address, |_, _| Ret::default());
            }
            e.mem.set_f64(HUNDRED, 100.0);
            e.mem.set_f32(TWO_POW_32, 4_294_967_296.0);
            e.mem.set_f64(TWO_POW_32_DOUBLE, 4_294_967_296.0);
            e.mem.set_f64(ONE_DOUBLE, 1.0);
            e.mem.set_f32(LIMIT_UNSET, -1.0);
            e.mem.set_f32(TICK_THRESHOLD, 5.0);
            e.mem.set_f64(THOUSANDTH, f64::from(0.001f32));
            e.mem.set_f64(THOUSAND, 1000.0);
            e.mem.set_f64(QUARTER, 0.25);
            e.mem.set_f64(SMOOTHING, f64::from(0.05f32));
            e.mem.set_f64(LIMIT_FLOOR_DOUBLE, 16666.0);
            e.mem.set_f32(LIMIT_FLOOR_FLOAT, 16666.0);
            e.mem.set_f32(START_UNSET, 1.0e30);
            e.mem.set_f32(SMOOTH_LIMIT, 20000.0);
            e.mem.set_f32(DEFAULT_TOTAL, 1000.0);
            e.mem.set_f64(BAR_SCALE, 20.0);

            let _events = record_printf(e);
            let tags = (
                tag(e, b'T', "ta"),
                tag(e, b'L', "lo"),
                tag(e, b'M', "mv"),
                tag(e, b'N', ""),
            );
            let moves = (tag(e, b'm', "mm"), tag(e, b'm', "mn"));
            let (split, plain, back, close) = (
                tag(e, b'S', "sx"),
                tag(e, b'S', "sp"),
                tag(e, b'l', "le"),
                tag(e, b'E', "ee"),
            );
            let words = [
                tags.0,
                1,
                2, // T
                tags.1,
                3,
                4,
                split, // L
                tags.2,
                1.5f32.to_bits(), // M
                tags.3,           // N
                moves.0,
                0xa000,
                0x8000_0010, // m: a free
                moves.1,
                0xb000,
                0x20, // m: an allocation
                plain,
                5,
                6, // S
                back,
                9,
                10, // l
                close,
                11,
                12, // E
            ];
            let (begin, end) = put_words(e, &words);
            let buffer = begin;
            let this = analyzer(e, 1);
            let records = e.mem.alloc(0x24);
            let heading = text(e, "Thread 3");
            e.mem.set_u32(records, heading);
            e.mem.set_u32(records + 0xc, 77);
            e.mem.set_u32(records + 0x18, 3);
            e.mem.set_u32(records + 0x1c, 0);
            e.mem.set_u32(records + 0x20, end - begin);
            let arrays = e.mem.u32(this);
            e.mem.set_u32(arrays, records);
            e.mem.set_u32(arrays + 4, 1);
            e.mem.set_u32(this + 0xc, buffer);
            e.mem.set_u32(this + 0x18, 4);
            e.mem.set_u32(this + 0x1c, 2);
            let stream = e.mem.alloc(8);
            let router = router_of(e);
            let _allocator = e.mem.u32(router + 0x14);

            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn resizing_the_array_of_arrays_constructs_new_ones_and_frees_the_extra_ones() {
        Diff::new(entry!(0x00e0_f710, service_ops::hkmonitorstreamanalyzer::resizing_the_array_of_arrays_constructs_new_ones_and_frees_the_extra_ones(Ptr, u32, u32))).goes_by_address(&[0x00c8_5750,0x00c9_08c0,0x00e0_ccf0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.put_vtable(0x4400_0000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_DATA]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x4400_0000);
        let router = e.mem.alloc(0x24);
        for offset in [0xc, 0x10, 0x14] {
            e.mem.set_u32(router + offset, allocator);
        }
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(ALLOCATE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register(FREE_BLOCK, |_, _| Ret::default());
        e.register(FREE_DATA, |_, _| Ret::default());
        e.register(PRINTF, |_, _| Ret::default());
        e.register(SNPRINTF, |_, _| Ret::default());
        e.register(MEM_SET, |e, a| {
            for at in 0..a[2] {
                e.mem.set_u8(a[0] + at, a[1] as u8);
            }
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        e.register(ARRAY_RESERVE, |e, a| {
            grow(e, a[1], a[2], a[3]);
            Ret::default()
        });
        e.register(ARRAY_RESERVE_MORE, |e, a| {
            let capacity = e.mem.u32(a[1] + 8) & CAPACITY_MASK;
            grow(e, a[1], (capacity * 2).max(4), a[2]);
            Ret::default()
        });
        e.register(STR_CMP, |e, a| {
            let (first, second) = (e.mem.cstr(a[0]), e.mem.cstr(a[1]));
            Ret {
                eax: match first.cmp(&second) {
                    std::cmp::Ordering::Less => u32::MAX,
                    std::cmp::Ordering::Equal => 0,
                    std::cmp::Ordering::Greater => 1,
                },
                ..Ret::default()
            }
        });
        e.register(STR_CASE_CMP, |e, a| {
            let first = e.mem.cstr(a[0]).to_ascii_lowercase();
            let second = e.mem.cstr(a[1]).to_ascii_lowercase();
            Ret {
                eax: match first.cmp(&second) {
                    std::cmp::Ordering::Less => u32::MAX,
                    std::cmp::Ordering::Equal => 0,
                    std::cmp::Ordering::Greater => 1,
                },
                ..Ret::default()
            }
        });
        e.register(0x00dd_eff0, |_, _| Ret::default());
        e.register(STR_LEN, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });
        e.register(CRT_MEMSET, |e, a| {
            for at in 0..a[2] {
                e.mem.set_u8(a[0] + at, a[1] as u8);
            }
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        e.register(FTOL, |_, a| {
            let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
            Ret {
                eax: value.trunc() as i64 as u32,
                ..Ret::default()
            }
        });
        e.register(EASY_ALLOC, |e, a| Ret {
            eax: e.mem.alloc(a[1].max(8)),
            ..Ret::default()
        });
        for address in [
            EASY_FREE,
            STREAM_WRITE,
            STREAM_PUT_CHAR,
            STREAM_PUT_STRING,
            TEXT_STREAM_NEW,
            TEXT_STREAM_DELETE,
            COLOR_MAP_RESERVE,
            COLOR_MAP_CLEAR,
            COLOR_MAP_DELETE,
        ] {
            e.register(address, |_, _| Ret::default());
        }
        e.mem.set_f64(HUNDRED, 100.0);
        e.mem.set_f32(TWO_POW_32, 4_294_967_296.0);
        e.mem.set_f64(TWO_POW_32_DOUBLE, 4_294_967_296.0);
        e.mem.set_f64(ONE_DOUBLE, 1.0);
        e.mem.set_f32(LIMIT_UNSET, -1.0);
        e.mem.set_f32(TICK_THRESHOLD, 5.0);
        e.mem.set_f64(THOUSANDTH, f64::from(0.001f32));
        e.mem.set_f64(THOUSAND, 1000.0);
        e.mem.set_f64(QUARTER, 0.25);
        e.mem.set_f64(SMOOTHING, f64::from(0.05f32));
        e.mem.set_f64(LIMIT_FLOOR_DOUBLE, 16666.0);
        e.mem.set_f32(LIMIT_FLOOR_FLOAT, 16666.0);
        e.mem.set_f32(START_UNSET, 1.0e30);
        e.mem.set_f32(SMOOTH_LIMIT, 20000.0);
        e.mem.set_f32(DEFAULT_TOTAL, 1000.0);
        e.mem.set_f64(BAR_SCALE, 20.0);

        let this = e.mem.alloc(0x20);
        let elements = e.mem.alloc(12 * 3);

        let owned = e.mem.alloc(0x24 * 4);
        e.mem.set_u32(elements, owned);
        e.mem.set_u32(elements + 4, 2);
        e.mem.set_u32(elements + 8, 4);
        let borrowed = e.mem.alloc(0x24);
        e.mem.set_u32(elements + 12, borrowed);
        e.mem.set_u32(elements + 16, 1);
        e.mem.set_u32(elements + 20, 1 | NOT_OWNED);
        e.mem.set_u32(this, elements);
        e.mem.set_u32(this + 4, 2);
        e.mem.set_u32(this + 8, 3);
        e.mem.set_u32(this + 0x10, 99);
        let router = router_of(e);
        let _allocator = e.mem.u32(router + 0x10);


args![this, 1u32, 3u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_build_size_per_name() {
        Diff::new(entry!(
            0x00e0_f880,
            service_ops::hkmonitorstreamanalyzer::hk_build_size_per_name(Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00e0_d000, 0x00c9_08c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.put_vtable(0x4400_0000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_DATA]);
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, 0x4400_0000);
            let router = e.mem.alloc(0x24);
            for offset in [0xc, 0x10, 0x14] {
                e.mem.set_u32(router + offset, allocator);
            }
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register(ALLOCATE, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            e.register(FREE_BLOCK, |_, _| Ret::default());
            e.register(FREE_DATA, |_, _| Ret::default());
            e.register(PRINTF, |_, _| Ret::default());
            e.register(SNPRINTF, |_, _| Ret::default());
            e.register(MEM_SET, |e, a| {
                for at in 0..a[2] {
                    e.mem.set_u8(a[0] + at, a[1] as u8);
                }
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register(ARRAY_RESERVE, |e, a| {
                grow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            e.register(ARRAY_RESERVE_MORE, |e, a| {
                let capacity = e.mem.u32(a[1] + 8) & CAPACITY_MASK;
                grow(e, a[1], (capacity * 2).max(4), a[2]);
                Ret::default()
            });
            e.register(STR_CMP, |e, a| {
                let (first, second) = (e.mem.cstr(a[0]), e.mem.cstr(a[1]));
                Ret {
                    eax: match first.cmp(&second) {
                        std::cmp::Ordering::Less => u32::MAX,
                        std::cmp::Ordering::Equal => 0,
                        std::cmp::Ordering::Greater => 1,
                    },
                    ..Ret::default()
                }
            });
            e.register(STR_CASE_CMP, |e, a| {
                let first = e.mem.cstr(a[0]).to_ascii_lowercase();
                let second = e.mem.cstr(a[1]).to_ascii_lowercase();
                Ret {
                    eax: match first.cmp(&second) {
                        std::cmp::Ordering::Less => u32::MAX,
                        std::cmp::Ordering::Equal => 0,
                        std::cmp::Ordering::Greater => 1,
                    },
                    ..Ret::default()
                }
            });
            e.register(0x00dd_eff0, |_, _| Ret::default());
            e.register(STR_LEN, |e, a| Ret {
                eax: e.mem.cstr(a[0]).len() as u32,
                ..Ret::default()
            });
            e.register(CRT_MEMSET, |e, a| {
                for at in 0..a[2] {
                    e.mem.set_u8(a[0] + at, a[1] as u8);
                }
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register(FTOL, |_, a| {
                let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                Ret {
                    eax: value.trunc() as i64 as u32,
                    ..Ret::default()
                }
            });
            e.register(EASY_ALLOC, |e, a| Ret {
                eax: e.mem.alloc(a[1].max(8)),
                ..Ret::default()
            });
            for address in [
                EASY_FREE,
                STREAM_WRITE,
                STREAM_PUT_CHAR,
                STREAM_PUT_STRING,
                TEXT_STREAM_NEW,
                TEXT_STREAM_DELETE,
                COLOR_MAP_RESERVE,
                COLOR_MAP_CLEAR,
                COLOR_MAP_DELETE,
            ] {
                e.register(address, |_, _| Ret::default());
            }
            e.mem.set_f64(HUNDRED, 100.0);
            e.mem.set_f32(TWO_POW_32, 4_294_967_296.0);
            e.mem.set_f64(TWO_POW_32_DOUBLE, 4_294_967_296.0);
            e.mem.set_f64(ONE_DOUBLE, 1.0);
            e.mem.set_f32(LIMIT_UNSET, -1.0);
            e.mem.set_f32(TICK_THRESHOLD, 5.0);
            e.mem.set_f64(THOUSANDTH, f64::from(0.001f32));
            e.mem.set_f64(THOUSAND, 1000.0);
            e.mem.set_f64(QUARTER, 0.25);
            e.mem.set_f64(SMOOTHING, f64::from(0.05f32));
            e.mem.set_f64(LIMIT_FLOOR_DOUBLE, 16666.0);
            e.mem.set_f32(LIMIT_FLOOR_FLOAT, 16666.0);
            e.mem.set_f32(START_UNSET, 1.0e30);
            e.mem.set_f32(SMOOTH_LIMIT, 20000.0);
            e.mem.set_f32(DEFAULT_TOTAL, 1000.0);
            e.mem.set_f64(BAR_SCALE, 20.0);

            let _entries = install_size_map(e);
            let up = named(e, "up");
            let root = named(e, "root");
            let kid = named(e, "kid");
            for (node, value, count) in [(up, 3.0f32, 3u16), (root, 1.0, 1), (kid, 2.0, 2)] {
                e.mem.set_f32(node, value);
                e.mem.set_u16(node + COUNTS, count);
            }
            adopt(e, up, root);
            adopt(e, root, kid);
            let map = e.mem.alloc(16);
            args![root, map].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_monitor_stream_analyzer_print_by_type_info_destructor() {
        Diff::new(entry!(0x00e1_0930, service_ops::hkmonitorstreamanalyzer::hk_monitor_stream_analyzer_print_by_type_info_destructor(Ptr))).goes_by_address(&[0x00c8_5750,0x00e0_d0a0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.put_vtable(0x4400_0000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_DATA]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x4400_0000);
        let router = e.mem.alloc(0x24);
        for offset in [0xc, 0x10, 0x14] {
            e.mem.set_u32(router + offset, allocator);
        }
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(ALLOCATE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register(FREE_BLOCK, |_, _| Ret::default());
        e.register(FREE_DATA, |_, _| Ret::default());
        e.register(PRINTF, |_, _| Ret::default());
        e.register(SNPRINTF, |_, _| Ret::default());
        e.register(MEM_SET, |e, a| {
            for at in 0..a[2] {
                e.mem.set_u8(a[0] + at, a[1] as u8);
            }
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        e.register(ARRAY_RESERVE, |e, a| {
            grow(e, a[1], a[2], a[3]);
            Ret::default()
        });
        e.register(ARRAY_RESERVE_MORE, |e, a| {
            let capacity = e.mem.u32(a[1] + 8) & CAPACITY_MASK;
            grow(e, a[1], (capacity * 2).max(4), a[2]);
            Ret::default()
        });
        e.register(STR_CMP, |e, a| {
            let (first, second) = (e.mem.cstr(a[0]), e.mem.cstr(a[1]));
            Ret {
                eax: match first.cmp(&second) {
                    std::cmp::Ordering::Less => u32::MAX,
                    std::cmp::Ordering::Equal => 0,
                    std::cmp::Ordering::Greater => 1,
                },
                ..Ret::default()
            }
        });
        e.register(STR_CASE_CMP, |e, a| {
            let first = e.mem.cstr(a[0]).to_ascii_lowercase();
            let second = e.mem.cstr(a[1]).to_ascii_lowercase();
            Ret {
                eax: match first.cmp(&second) {
                    std::cmp::Ordering::Less => u32::MAX,
                    std::cmp::Ordering::Equal => 0,
                    std::cmp::Ordering::Greater => 1,
                },
                ..Ret::default()
            }
        });
        e.register(0x00dd_eff0, |_, _| Ret::default());
        e.register(STR_LEN, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });
        e.register(CRT_MEMSET, |e, a| {
            for at in 0..a[2] {
                e.mem.set_u8(a[0] + at, a[1] as u8);
            }
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        e.register(FTOL, |_, a| {
            let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
            Ret {
                eax: value.trunc() as i64 as u32,
                ..Ret::default()
            }
        });
        e.register(EASY_ALLOC, |e, a| Ret {
            eax: e.mem.alloc(a[1].max(8)),
            ..Ret::default()
        });
        for address in [
            EASY_FREE,
            STREAM_WRITE,
            STREAM_PUT_CHAR,
            STREAM_PUT_STRING,
            TEXT_STREAM_NEW,
            TEXT_STREAM_DELETE,
            COLOR_MAP_RESERVE,
            COLOR_MAP_CLEAR,
            COLOR_MAP_DELETE,
        ] {
            e.register(address, |_, _| Ret::default());
        }
        e.mem.set_f64(HUNDRED, 100.0);
        e.mem.set_f32(TWO_POW_32, 4_294_967_296.0);
        e.mem.set_f64(TWO_POW_32_DOUBLE, 4_294_967_296.0);
        e.mem.set_f64(ONE_DOUBLE, 1.0);
        e.mem.set_f32(LIMIT_UNSET, -1.0);
        e.mem.set_f32(TICK_THRESHOLD, 5.0);
        e.mem.set_f64(THOUSANDTH, f64::from(0.001f32));
        e.mem.set_f64(THOUSAND, 1000.0);
        e.mem.set_f64(QUARTER, 0.25);
        e.mem.set_f64(SMOOTHING, f64::from(0.05f32));
        e.mem.set_f64(LIMIT_FLOOR_DOUBLE, 16666.0);
        e.mem.set_f32(LIMIT_FLOOR_FLOAT, 16666.0);
        e.mem.set_f32(START_UNSET, 1.0e30);
        e.mem.set_f32(SMOOTH_LIMIT, 20000.0);
        e.mem.set_f32(DEFAULT_TOTAL, 1000.0);
        e.mem.set_f64(BAR_SCALE, 20.0);

        e.register(0x00dd_eff0, |_, _| Ret::default());
        let owned = e.mem.alloc(NODE_SIZE * 2);
        let borrowed = e.mem.alloc(NODE_SIZE);
        for node in [owned, owned + NODE_SIZE, borrowed] {
            e.mem.set_u32(node + CHILDREN + 8, NOT_OWNED);
        }

        let info = e.mem.alloc(0x80);
        e.mem.set_u32(info + 0x64, owned);
        e.mem.set_u32(info + 0x68, 2);
        e.mem.set_u32(info + 0x6c, 2);
        e.mem.set_u32(info + 0x58, borrowed);
        e.mem.set_u32(info + 0x5c, 1);
        e.mem.set_u32(info + 0x60, 1 | NOT_OWNED);
        e.mem.set_u32(info + CHILDREN + 8, NOT_OWNED);
        let router = router_of(e);
        let _allocator = e.mem.u32(router + 0x14);

args![info].to_vec()
}).run().assert_same();
    }
}

mod hkgpmesh {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{service_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    fn new_mesh(e: &mut Engine) -> u32 {
        e.mem.alloc(0x260)
    }
    fn put_vec(e: &mut Engine, address: u32, value: [f32; 4]) {
        for (lane, word) in value.iter().enumerate() {
            e.mem.set_f32(address + 4 * lane as u32, *word);
        }
    }
    const ARRAY_GROW: u32 = 0x00c9_0940;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const CRT_SQRT: u32 = 0x00ec_6040;
    const IS_NORMALIZED_3: u32 = 0x00c7_f520;
    const MATH_ACOS: u32 = 0x00c7_4a70;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn add_right_triangle(e: &mut Engine, mesh: u32, leg: f32) -> u32 {
        let a = add_vertex(e, mesh, [0.0, 0.0, 0.0, 1.0]);
        let b = add_vertex(e, mesh, [leg, 0.0, 0.0, 1.0]);
        let c = add_vertex(e, mesh, [0.0, leg, 0.0, 1.0]);
        add_triangle(e, mesh, a, b, c)
    }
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
    type HeapLog = Rc<RefCell<Vec<(u32, u32, u32)>>>;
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
    fn edge_table(e: &mut Engine, mesh: u32, entries: &[(u32, u32, u32)]) {
        let table = e.mem.alloc(0x10);
        let bucket = e.mem.alloc(12);
        let storage = e.mem.alloc(12 * entries.len().max(1) as u32);
        for (index, (start, end, value)) in entries.iter().enumerate() {
            let at = storage + 12 * index as u32;
            e.mem.set_u32(at, *start);
            e.mem.set_u32(at + 4, *end);
            e.mem.set_u32(at + 8, *value);
        }
        e.mem.set_u32(bucket, storage);
        e.mem.set_u32(bucket + 4, entries.len() as u32);
        e.mem.set_u32(table, bucket);
        e.mem.set_u32(table + 4, 1);
        e.mem.set_u32(mesh + 0x24c, table);
    }
    fn words_array(e: &mut Engine, words: &[u32]) -> u32 {
        let array = e.mem.alloc(0x10);
        let storage = e.mem.alloc(4 * words.len().max(1) as u32);
        for (index, word) in words.iter().enumerate() {
            e.mem.set_u32(storage + 4 * index as u32, *word);
        }
        e.mem.set_u32(array, storage);
        e.mem.set_u32(array + 4, words.len() as u32);
        e.mem.set_u32(array + 8, words.len() as u32);
        array
    }
    #[test]
    fn returns_the_distance_and_copies_the_location() {
        Diff::new(entry!(0x00e1_3660, service_ops::hkgpmesh::returns_the_distance_and_copies_the_location(Ptr, u32, Ptr, u32) -> f32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        e.register(0x00e1_3210, |e, a| {
            let record = a[2];
            put_vec(e, record, [1.0, 2.0, 3.0, 4.0]);
            e.mem.set_f32(record + 0x40, 0.5);
            e.mem.set_u8(record + 0x44, 1);
            Ret::default()
        });
        let mesh = new_mesh(e);
        let out = e.mem.alloc(0x10);
        let found = e.mem.alloc(8);
args![mesh, 0x1234u32, out, found].to_vec()
}).goes_by_address(&[0x00e2_2ca0]).run().assert_same();
    }

    #[test]
    fn groups_triangles_into_regions_of_similar_planes() {
        Diff::new(entry!(0x00e1_3b00, service_ops::hkgpmesh::groups_triangles_into_regions_of_similar_planes(Ptr, f32, f32, u8) -> u32)).goes_by_address(&[0x00e1_2890,0x00c8_5750,0x00c9_0940]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        install_heap(e);
        install_vector_math(e);
        let mesh = new_mesh(e);
        let first = add_right_triangle(e, mesh, 3.0);
        let second = add_right_triangle(e, mesh, 2.0);
        let third = add_right_triangle(e, mesh, 1.0);
        let fourth = add_right_triangle(e, mesh, 1.5);
        put_vec(e, first + 0x20, [0.0, 0.0, 1.0, 0.0]);
        put_vec(e, second + 0x20, [0.0, 0.0, 1.0, 0.001]);
        put_vec(e, third + 0x20, [0.0, 0.0, 1.0, 5.0]);
        put_vec(e, fourth + 0x20, [1.0, 0.0, 0.0, 0.0]);

        e.mem.set_u32(first + 0x14, second);
        e.mem.set_u32(second + 0x14, first);
        e.mem.set_u32(second + 0x18, third);
        e.mem.set_u32(third + 0x14, second + 1);
        e.mem.set_u32(first + 0x18, fourth);
        e.mem.set_u32(fourth + 0x14, first + 1);

        e.mem.set_u32(mesh + 0xd0, 7);
        e.mem.set_u32(mesh + 0xdc, 7);
args![mesh, 0.9f32, 0.01f32, 0u8].to_vec()
}).run().assert_same();
    }

    #[test]
    fn compares_the_edges_found_in_the_table_with_those_lost() {
        Diff::new(entry!(0x00e2_3bb0, service_ops::hkgpmesh::compares_the_edges_found_in_the_table_with_those_lost(Ptr) -> bool)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let triangulator = new_mesh(e);
        let vertices: Vec<u32> = (0..4).map(|_| e.mem.alloc(0x50)).collect();
        let (a, b, c, d) = (vertices[0], vertices[1], vertices[2], vertices[3]);
        let x = e.mem.alloc(0x50);
        let y = e.mem.alloc(0x50);
        let skipped = e.mem.alloc(0x50);
        for (triangle, corners) in [(x, [a, b, c]), (y, [b, a, d]), (skipped, [a, b, c])] {
            for (slot, vertex) in corners.into_iter().enumerate() {
                e.mem.set_u32(triangle + 8 + 4 * slot as u32, vertex);
            }
            e.mem.set_u8(triangle + 0x20, 0x10);
        }
        e.mem.set_u8(skipped + 0x20, 0);
        e.mem.set_u32(x, y);
        e.mem.set_u32(y, skipped);
        e.mem.set_u32(triangulator + 0x34, x);

        e.mem.set_u32(x + 0x14, y);
        e.mem.set_u32(y + 0x14, x);

        let table = e.mem.alloc(0x10);
        let bucket = e.mem.alloc(12);
        let entries = e.mem.alloc(12 * 5);
        e.mem.set_u32(table, bucket);
        e.mem.set_u32(table + 4, 1);
        e.mem.set_u32(triangulator + 0x24c, table);
        e.mem.set_u32(bucket, entries);
        e.mem.set_u32(bucket + 4, 5);
        for (slot, (from, to)) in [(a, b), (b, c), (c, a), (a, d), (d, b)]
            .into_iter()
            .enumerate()
        {
            e.mem.set_u32(entries + 12 * slot as u32, from);
            e.mem.set_u32(entries + 12 * slot as u32 + 4, to);
            e.mem.set_u32(entries + 12 * slot as u32 + 8, 1);
        }
args![triangulator].to_vec()
}).run().assert_same();
    }

    #[test]
    fn destroys_the_object_at_plus_0x24c() {
        Diff::new(entry!(
            0x00e2_7400,
            service_ops::hkgpmesh::destroys_the_object_at_plus_0x24c(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _log = install_heap(e);
            let mesh = new_mesh(e);
            args![mesh].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn reads_the_table_values_of_an_edge_and_its_neighbour() {
        Diff::new(entry!(
            0x00e2_7ae0,
            service_ops::hkgpmesh::reads_the_table_values_of_an_edge_and_its_neighbour(
                Ptr, u32, u32, Ptr
            )
        ))
        .goes_by_address(&[0x00e2_3900, 0x00e2_3a60])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            install_heap(e);
            let seen: Rc<RefCell<Vec<(u32, u32, u32)>>> = Rc::new(RefCell::new(Vec::new()));
            let log = Rc::clone(&seen);
            e.register_double(0x00e2_7450, move |e, a| {
                log.borrow_mut()
                    .push((a[0], e.mem.u32(a[1]), e.mem.u32(a[1] + 4)));
                Ret::default()
            });
            let mesh = new_mesh(e);
            let vertices: Vec<u32> = (0..6).map(|_| e.mem.alloc(0x50)).collect();
            let first = add_triangle(e, mesh, vertices[0], vertices[1], vertices[2]);
            let second = add_triangle(e, mesh, vertices[3], vertices[4], vertices[5]);

            e.mem.set_u32(first + 0x14, second | 1);
            let ours = words_array(e, &[10, 20]);
            let theirs = words_array(e, &[30]);
            edge_table(
                e,
                mesh,
                &[
                    (vertices[0], vertices[1], ours),
                    (vertices[4], vertices[5], theirs),
                ],
            );
            let out = e.mem.alloc(0x40);
            e.mem.set_u8(out, 9);
            e.mem.set_u8(out + 0x20, 9);
            args![mesh, first, 0u32, out].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkawaveletcompressedanimation {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{service_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    fn block_animation(e: &mut Engine) -> (u32, u32) {
        let animation = e.mem.alloc(0x80);
        let data = e.mem.alloc(0x400);
        e.mem.set_u32(animation + 0x64, data);
        e.mem.set_u32(animation + 0x5c, 0x20);
        e.mem.set_u32(animation + 0x54, 0x100);
        e.mem.set_u32(animation + 0x58, 3);
        e.mem.set_u32(animation + 0x60, 0x90);
        e.mem.set_u32(animation + 0x2c, 4);
        for (index, entry) in [0x10u32, 0x35, 0x62].into_iter().enumerate() {
            e.mem.set_u32(data + 0x100 + 4 * index as u32, entry);
        }
        (animation, data)
    }
    const BLOCK_DECODE: u32 = 0x00e5_1a60;
    const CALC_QUANTIZED_SIZE: u32 = 0x00e5_1da0;
    const EXPAND_REAL: u32 = 0x00e5_1660;
    const ROW_PASS: u32 = 0x00e5_1140;
    fn decompress_doubles(e: &mut Engine) -> crate::Recorded<(&'static str, Vec<u32>)> {
        let log: crate::Recorded<(&'static str, Vec<u32>)> = Rc::new(RefCell::new(Vec::new()));
        let sizes = Rc::clone(&log);
        e.register_double(CALC_QUANTIZED_SIZE, move |e, a| {
            let width = u32::from(e.mem.u8(a[1]));
            let other = u32::from(e.mem.u8(a[1] + 1));
            sizes.borrow_mut().push(("size", vec![a[0], width, other]));
            Ret {
                eax: 20,
                ..Ret::default()
            }
        });
        let decodes = Rc::clone(&log);
        e.register_double(BLOCK_DECODE, move |e, a| {
            let (width, quantised) = (e.mem.u32(a[1]), e.mem.u32(a[1] + 4));
            decodes
                .borrow_mut()
                .push(("decode", vec![a[0], width, quantised, a[3]]));
            Ret {
                eax: 10,
                ..Ret::default()
            }
        });
        let expands = Rc::clone(&log);
        e.register_double(EXPAND_REAL, move |e, a| {
            let width = u32::from(e.mem.u8(a[1]));
            expands
                .borrow_mut()
                .push(("expand", vec![a[0], width, a[2], a[3]]));
            Ret::default()
        });
        let passes = Rc::clone(&log);
        e.register_double(ROW_PASS, move |_, a| {
            passes.borrow_mut().push(("pass", a.to_vec()));
            Ret::default()
        });
        log
    }
    fn install_big_stream(e: &mut Engine) -> u32 {
        let records = e.mem.alloc(0xc0);
        let stream = e.mem.alloc(0x10);
        e.mem.set_u32(stream + 4, records);
        e.mem.set_u32(stream + 0xc, records);
        e.set_global(PROFILE_SLOT, 5u32);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        stream
    }
    fn install_router(e: &mut Engine) -> u32 {
        let router = e.mem.alloc(0x20);
        let base = e.mem.alloc(0x400);
        e.mem.set_u32(router, base);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        router
    }
    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;
    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;
    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;
    #[test]
    fn hka_wavelet_compressed_animation_get_data_chunks() {
        Diff::new(entry!(0x00e2_fac0, service_ops::hkawaveletcompressedanimation::hka_wavelet_compressed_animation_get_data_chunks(Ptr, u32, u32, u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);


        let (animation, _data) = block_animation(e);
        let out = e.mem.alloc(0x40);

args![animation, 9u32, 0u32, out, 4u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn decompress_block_to_cache() {
        Diff::new(entry!(
            0x00e3_06d0,
            service_ops::hkawaveletcompressedanimation::decompress_block_to_cache(
                u32, u32, u32, u32
            )
        ))
        .goes_by_address(&[0x00e3_00b0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            install_router(e);
            let _stream = install_big_stream(e);
            let _log = decompress_doubles(e);
            let (animation, data) = block_animation(e);
            e.mem.set_u8(animation + 0x30, 0x08);
            e.mem.set_u8(animation + 0x31, 0x05);
            e.mem.set_u32(animation + 0x38, 0x180);
            e.mem.set_u32(animation + 0x3c, 0x190);
            e.mem.set_u32(animation + 0x40, 0x1a0);
            e.mem.set_f32(data + 0x180, -0.25);
            e.mem.set_f32(data + 0x190, 1.0);
            e.mem.set_u8(data + 0x1a0, 6);
            let dest = 0x0a00_0000u32;
            args![animation, 6u32, dest, 1u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_113_zero_flags_do_nothing {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{service_ops, HAVOK};
    fn set_tables(e: &mut Engine) {
        e.mem.set_u32(0x010e_b3b8 + 4, 4);
        e.mem.set_u32(0x010e_b3d0 + 4, 4);
        e.mem.set_u32(0x010e_b3b8 + 12, 2);
        e.mem.set_u32(0x010e_b3d0 + 12, 1);
    }
    #[test]
    fn zero_flags_do_nothing() {
        Diff::new(entry!(
            0x00e3_1010,
            service_ops::support_113_zero_flags_do_nothing::zero_flags_do_nothing(
                u8, i32, u32, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            set_tables(e);
            let cursor = e.mem.alloc(4);
            e.mem.set_u32(cursor, 5);
            args![0u32, 3i32, 1u32, cursor].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_113_reads_the_length {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{service_ops, HAVOK};
    fn buffer(e: &mut Engine, at: u32) -> (u32, u32) {
        let data = e.mem.alloc(0x40);
        for index in 0..0x40u32 {
            e.mem.set_u8(data + index, 0x10 + index as u8);
        }
        let cursor = e.mem.alloc(4);
        e.mem.set_u32(cursor, data + at);
        (data, cursor)
    }
    #[test]
    fn reads_the_length() {
        Diff::new(entry!(0x00e3_1570, service_ops::support_113_reads_the_length::reads_the_length(u8, Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (_data, cursor) = buffer(e, 0);
args![0x0fu32, cursor].to_vec()
}).run().assert_same();
    }

    #[test]
    fn steps_over_the_selected_fields() {
        Diff::new(entry!(
            0x00e3_15a0,
            service_ops::support_113_reads_the_length::steps_over_the_selected_fields(
                u8, i32, u32, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (_data, cursor) = buffer(e, 1);
            args![0u32, 0i32, 0u32, cursor].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkadeltacompressedanimation {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{service_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const BLOCK_BYTES: u32 = 0x64;
    const BLOCK_SIZE: u32 = 0x2c;
    const DATA: u32 = 0x6c;
    const LAST_BLOCK_BYTES: u32 = 0x68;
    const NUM_FRAMES: u32 = 0x28;
    const STATIC_DATA_SIZE: u32 = 0x44;
    fn chunked(e: &mut Engine) -> u32 {
        let this = e.mem.alloc(0x80);
        for (offset, value) in [
            (NUM_FRAMES, 10),
            (BLOCK_SIZE, 4),
            (BLOCK_BYTES, 0x40),
            (LAST_BLOCK_BYTES, 0x28),
            (DATA, 0x2005),
            (STATIC_DATA_SIZE, 0x21),
        ] {
            e.mem.set_u32(this + offset, value);
        }
        this
    }
    const BYTE_ARRAY: u32 = 0x40;
    const CALC_QUANTIZED_SIZE: u32 = 0x00e5_1da0;
    const EXPAND_REAL: u32 = 0x00e5_1660;
    const FIRST_FLOAT_ARRAY: u32 = 0x38;
    const FLOATS_PER_FRAME: u32 = 0x34;
    const INVERSE_DELTA_TRANSFORM: u32 = 0x00e5_92a0;
    const NUM_FLOAT_TRACKS: u32 = 0x14;
    const NUM_TRANSFORM_TRACKS: u32 = 0x10;
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const QUANTISATION_BYTE_0: u32 = 0x30;
    const QUANTISATION_BYTE_1: u32 = 0x31;
    const RECOMPOSE_DYNAMIC_RANGE: u32 = 0x60;
    const RECOMPOSE_STATIC_RANGE: u32 = 0x5c;
    const SECOND_FLOAT_ARRAY: u32 = 0x3c;
    const STATIC_FLOATS: u32 = 0x54;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const TRACK_DESCRIPTION: u32 = 0x4c;
    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn animation(e: &mut Engine, calls: &Calls) -> (u32, u32) {
        let anim = object(e, calls, ANIM_BASE, &[(0x40, KEY), (0x20, 10), (0x10, 0)]);
        let data = e.mem.alloc(0x800);
        for (offset, value) in [
            (NUM_TRANSFORM_TRACKS, 2),
            (NUM_FLOAT_TRACKS, 1),
            (NUM_FRAMES, 10),
            (BLOCK_SIZE, 4),
            (FLOATS_PER_FRAME, 2),
            (FIRST_FLOAT_ARRAY, 0x100),
            (SECOND_FLOAT_ARRAY, 0x180),
            (BYTE_ARRAY, 0x200),
            (STATIC_DATA_SIZE, 0x20),
            (TRACK_DESCRIPTION, 0x40),
            (STATIC_FLOATS, 0x60),
            (RECOMPOSE_STATIC_RANGE, 3),
            (RECOMPOSE_DYNAMIC_RANGE, 5),
            (BLOCK_BYTES, 0x100),
            (LAST_BLOCK_BYTES, 0x80),
            (DATA, data),
        ] {
            e.mem.set_u32(anim + offset, value);
        }
        e.mem.set_u8(anim + QUANTISATION_BYTE_0, 0x0a);
        e.mem.set_u8(anim + QUANTISATION_BYTE_1, 0x0b);
        e.mem.set_f32(data + 0x100, 10.0);
        e.mem.set_f32(data + 0x104, 20.0);
        e.mem.set_f32(data + 0x180, 2000.0);
        e.mem.set_f32(data + 0x184, 2001.0);
        e.mem.set_u8(data + 0x200, 5);
        e.mem.set_u8(data + 0x201, 6);
        (anim, data)
    }
    fn expansion(e: &mut Engine, calls: &Calls, later: u32) {
        let log = Rc::clone(calls);
        e.register_double(EXPAND_REAL, move |e, a| {
            let record = a[1];
            let first = e.mem.f32(record + 8);
            log.borrow_mut().push((
                EXPAND_REAL,
                vec![
                    a[0],
                    e.mem.u32(record) & 0xffff,
                    e.mem.u32(record + 4),
                    e.mem.u32(record + 8),
                    a[2],
                    a[3],
                ],
            ));
            let shift = if a[0] >= later { 100.0 } else { 0.0 };
            for k in 0..a[3] {
                e.mem.set_f32(a[2] + 4 * k, first + k as f32 + shift);
            }
            Ret::default()
        });
        recorder(e, calls, INVERSE_DELTA_TRANSFORM, 0);
        recorder(e, calls, CALC_QUANTIZED_SIZE, 100);
    }
    fn profile(e: &mut Engine) -> (u32, u32) {
        let stream = e.mem.alloc(0x20);
        let records = e.mem.alloc(0x400);
        e.mem.set_u32(stream + 4, records);
        e.mem.set_u32(stream + 0xc, records);
        e.set_global(PROFILE_SLOT, 3u32);
        e.register_double(TLS_GET_VALUE, move |_, a| {
            assert_eq!(a[0], 3);
            Ret {
                eax: stream,
                ..Ret::default()
            }
        });
        (stream, records)
    }
    const ANIM_BASE: u32 = 0x0900_0000;
    const KEY: u32 = 0x1234;
    fn object(e: &mut Engine, calls: &Calls, base: u32, offsets: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x80);
        let this = e.mem.alloc(0x100);
        e.mem.set_u32(this, table);
        for &(offset, answer) in offsets {
            e.mem.set_u32(table + offset, base + offset);
            recorder(e, calls, base + offset, answer);
        }
        this
    }
    fn recorder(e: &mut Engine, calls: &Calls, address: u32, answer: u32) {
        let log = Rc::clone(calls);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }
    #[test]
    fn get_data_chunks() {
        Diff::new(entry!(
            0x00e3_4c10,
            service_ops::hkadeltacompressedanimation::get_data_chunks(Ptr, u32, u32, Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let this = chunked(e);
            let out = e.mem.alloc(0x40);
            args![this, 5u32, 0xdead_u32, out, 3u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn get_max_size_of_combined_data_chunks() {
        Diff::new(entry!(0x00e3_4c90, service_ops::hkadeltacompressedanimation::get_max_size_of_combined_data_chunks(Ptr) -> i32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let this = chunked(e);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn decompress_block_to_cache_ov2() {
        Diff::new(entry!(
            0x00e3_4d80,
            service_ops::hkadeltacompressedanimation::decompress_block_to_cache_ov2(
                Ptr, u32, Ptr, u32
            )
        ))
        .goes_by_address(&[0x00e3_49c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let calls: Calls = Rc::default();
            let (anim, _data) = animation(e, &calls);
            let (_stream, _records) = profile(e);
            expansion(e, &calls, u32::MAX);
            let dest = e.mem.alloc(0x100);
            args![anim, 9u32, dest, 2u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_113_box_function_reads_the_table_inside_the_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{service_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];
    const LANE_THREE: u32 = 0x0101_1d78;
    fn quantised_box(e: &mut Engine, base: Vec4, values: &[u16], count: u32) -> u32 {
        let words = e.mem.alloc(2 * values.len() as u32 + 8);
        put_words(e, words, values);
        let this = e.mem.alloc(0x50);
        store_vec(e, this, base);
        put_u32s(e, this, &[(0x10, words), (0x14, count)]);
        this
    }
    fn put_u32s(e: &mut Engine, address: u32, values: &[(u32, u32)]) {
        for (offset, value) in values {
            e.mem.set_u32(address + offset, *value);
        }
    }
    fn put_words(e: &mut Engine, address: u32, values: &[u16]) {
        for (index, value) in values.iter().enumerate() {
            e.mem.set_u16(address + 2 * index as u32, *value);
        }
    }
    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }
    const BOX_MAXIMUM_START: u32 = 0x0104_e148;
    const BOX_MINIMUM_START: u32 = 0x0104_da48;
    const BUILD_SHAPE_OBJECT: u32 = 0x00d5_9710;
    const HALF_VECTOR: u32 = 0x010c_71d0;
    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;
    fn load_rows(e: &Engine, source: u32) -> [Vec4; 4] {
        std::array::from_fn(|row| load_vec(e, source.wrapping_add(16 * row as u32)))
    }
    type Calls = Rc<RefCell<Vec<Vec<u32>>>>;
    fn shape_source(e: &mut Engine) -> u32 {
        let this = e.mem.alloc(0x100);
        put_u32s(
            e,
            this,
            &[
                (0xc, 28),
                (0x10, 0xff),
                (0x14, 0xff),
                (0x18, 0.25f32.to_bits()),
                (0x80, 1.0f32.to_bits()),
            ],
        );
        e.mem.set_u8(this + 0x1c, 3);
        this
    }
    fn transform_double(e: &mut Engine) -> TransformCalls {
        let seen = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&seen);
        e.register_double(SET_TRANSFORMED_POS, move |e, a| {
            let rows = load_rows(e, a[1]);
            let pos = load_vec(e, a[2]);
            let moved = std::array::from_fn(|lane| pos[lane] + rows[3][lane]);
            store_vec(e, a[0], moved);
            log.borrow_mut().push((a.to_vec(), rows));
            Ret::default()
        });
        seen
    }
    type TransformCalls = Rc<RefCell<Vec<(Vec<u32>, [Vec4; 4])>>>;
    pub(crate) fn load_vec(e: &Engine, address: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(address.wrapping_add(4 * lane as u32)))
    }
    #[test]
    fn box_function_reads_the_table_inside_the_object() {
        Diff::new(entry!(0x00e3_cd20, service_ops::support_113_box_function_reads_the_table_inside_the_object::box_function_reads_the_table_inside_the_object(Ptr, f32, u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        e.mem.set_f32(LANE_THREE, 8.0);
        let this = quantised_box(e, [1.0, 2.0, 3.0, 4.0], &[2, 6, 4], 3);
        let factor = e.mem.alloc(16);
        store_vec(e, factor, [1.0, 1.0, 2.0, 2.0]);
        let out = e.mem.alloc(32);
args![this, 2.0f32, out, factor].to_vec()
}).run().assert_same();
    }

    #[test]
    fn whole_shape_writes_the_transposed_points_and_the_box() {
        Diff::new(entry!(0x00e3_d3f0, service_ops::support_113_box_function_reads_the_table_inside_the_object::whole_shape_writes_the_transposed_points_and_the_box(Ptr, u32, u32) -> u32)).goes_by_address(&[0x00d5_9710,0x00c7_f640]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        store_vec(e, HALF_VECTOR, [0.5; 4]);
        e.mem.set_f32(BOX_MINIMUM_START, 1.0e30);
        e.mem.set_f32(BOX_MAXIMUM_START, -1.0e30);
        let _seen = transform_double(e);
        let built: Calls = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&built);
        e.register_double(BUILD_SHAPE_OBJECT, move |_, a| {
            log.borrow_mut().push(a.to_vec());
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        let this = shape_source(e);
        let records = e.mem.alloc(0x100);
        e.mem.set_u32(this + 0x74, records);

        let leaf = records + 0x40;
        store_vec(e, leaf, [100.0, 100.0, 100.0, 0.0]);
        let words = e.mem.alloc(16);
        put_words(e, words, &[1, 2, 3, 4, 5, 6]);
        put_u32s(e, leaf, &[(0x10, words), (0x14, 6)]);
        put_words(e, leaf + 0x34, &[0xffff, 0xffff]);
        let out = e.mem.alloc(0x80);
args![this, 0xf000_0001u32, out].to_vec()
}).run().assert_same();
    }
}

mod hkxvertexbuffer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    const ARRAY_GROW: u32 = 0x00c9_0940;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEM_COPY: u32 = 0x00cb_1260;
    const MEM_SET: u32 = 0x00cb_1280;
    const ARRAY_FREE_DOUBLE: u32 = 0x0900_0021;
    fn relocate(e: &mut Engine, array: u32, capacity: u32, element_size: u32) {
        let new = e.mem.alloc(capacity * element_size);
        let size = e.mem.u32(array + 4);
        if size <= capacity {
            let old = e.mem.u32(array);
            let bytes = e.mem.bytes(old, size * element_size);
            e.mem.write(new, &bytes);
        }
        e.mem.set_u32(array, new);
        e.mem.set_u32(array + 8, capacity);
    }
    fn wanted_description(e: &mut Engine, elements: &[(u16, u16)]) -> u32 {
        let this = e.mem.alloc(0x10);
        let data = e.mem.alloc(0xc * elements.len().max(1) as u32);
        for (i, &(kind, usage)) in elements.iter().enumerate() {
            let at = data + 0xc * i as u32;
            e.mem.set_u16(at + 4, kind);
            e.mem.set_u16(at + 6, usage);
        }
        e.mem.set_u32(this, data);
        e.mem.set_u32(this + 4, elements.len() as u32);
        this
    }
    #[test]
    fn constructor_writes_the_vtable_word() {
        Diff::new(entry!(0x00e3_e380, service_ops::hkxvertexbuffer::constructor_writes_the_vtable_word(Ptr, u32) -> Ptr)).goes_by_address(&[0x00e3_df50]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x10, ARRAY_FREE_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(MEM_COPY, |e, a| {
            let bytes = e.mem.bytes(a[1], a[2]);
            e.mem.write(a[0], &bytes);
            Ret::default()
        });
        e.register_double(MEM_SET, |e, a| {
            e.mem.write(a[0], &vec![a[1] as u8; a[2] as usize]);
            Ret::default()
        });
        e.register_double(ARRAY_GROW, |e, a| {
            let capacity = e.mem.u32(a[1] + 8) & CAPACITY_MASK;
            relocate(e, a[1], (capacity * 2).max(4), a[2]);
            Ret::default()
        });
        e.register_double(ARRAY_RESERVE, |e, a| {
            relocate(e, a[1], a[2], a[3]);
            Ret::default()
        });

        let this = e.mem.alloc(0x70);
args![this, 5u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkx_vertex_buffer_set_num_vertices() {
        Diff::new(entry!(
            0x00e3_e3a0,
            service_ops::hkxvertexbuffer::hkx_vertex_buffer_set_num_vertices(Ptr, i32, Ptr)
        ))
        .goes_by_address(&[0x00e3_e220, 0x00c8_5750, 0x00c9_0940, 0x00c9_08c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 0x10, ARRAY_FREE_DOUBLE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(MEM_COPY, |e, a| {
                let bytes = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &bytes);
                Ret::default()
            });
            e.register_double(MEM_SET, |e, a| {
                e.mem.write(a[0], &vec![a[1] as u8; a[2] as usize]);
                Ret::default()
            });
            e.register_double(ARRAY_GROW, |e, a| {
                let capacity = e.mem.u32(a[1] + 8) & CAPACITY_MASK;
                relocate(e, a[1], (capacity * 2).max(4), a[2]);
                Ret::default()
            });
            e.register_double(ARRAY_RESERVE, |e, a| {
                relocate(e, a[1], a[2], a[3]);
                Ret::default()
            });

            let wanted =
                wanted_description(e, &[(6, 1), (4, 2), (5, 3), (1, 4), (3, 5), (2, 6), (9, 7)]);
            let this = e.mem.alloc(0x70);

            args![this, 3i32, wanted].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_113_heap_sort_orders_by_both_keys_and_keeps_the_reference_counts {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    fn count_references(e: &mut Engine) -> Counts {
        let counts: Counts = Rc::new(RefCell::new(HashMap::new()));
        for (address, delta) in [(ADD_REFERENCE, 1), (REMOVE_REFERENCE, -1)] {
            let log = Rc::clone(&counts);
            e.register_double(address, move |_, a| {
                *log.borrow_mut().entry(a[0]).or_insert(1) += delta;
                Ret::default()
            });
        }
        counts
    }
    fn heap(e: &mut Engine, entries: &[(u32, i32, i32)]) -> u32 {
        let base = e.mem.alloc(12 * entries.len() as u32);
        for (index, (object, first, second)) in entries.iter().enumerate() {
            let at = base + 12 * index as u32;
            e.mem.set_u32(at, *object);
            e.mem.set_i32(at + 4, *first);
            e.mem.set_i32(at + 8, *second);
        }
        base
    }
    type Counts = Rc<RefCell<HashMap<u32, i32>>>;
    #[test]
    fn heap_sort_orders_by_both_keys_and_keeps_the_reference_counts() {
        Diff::new(entry!(0x00e3_eff0, service_ops::support_113_heap_sort_orders_by_both_keys_and_keeps_the_reference_counts::heap_sort_orders_by_both_keys_and_keeps_the_reference_counts(u32, i32, u32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let _counts = count_references(e);
        let base = heap(
            e,
            &[
                (0x11, 3, 0),
                (0x22, 1, 5),
                (0x33, 2, 2),
                (0x44, 1, 1),
                (0x55, 5, 0),
                (0, 4, 4),
            ],
        );
args![base, 6i32, 0u32].to_vec()
}).goes_by_address(&[0x00e3_eec0]).run().assert_same();
    }
}

mod hkxenvironment {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const STRING_CASECMP: u32 = 0x00cb_0fe0;
    const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;
    fn environment(e: &mut Engine, names: &[&str]) -> (u32, u32) {
        let this = e.mem.alloc(0x20);
        let data = e.mem.alloc(8 * 4);
        for (index, name) in names.iter().enumerate() {
            let text = put_text(e, name.as_bytes());

            e.mem.set_u32(data + 8 * index as u32, text | 1);
            e.mem
                .set_u32(data + 8 * index as u32 + 4, 0x7000 + index as u32);
        }
        e.mem.set_u32(this + 8, data);
        e.mem.set_u32(this + 0xc, names.len() as u32);
        e.mem.set_u32(this + 0x10, 4);
        (this, data)
    }
    fn install_casecmp(e: &mut Engine) {
        e.register(STRING_CASECMP, |e, a| {
            let left: Vec<u8> = e.mem.cstr(a[0]).to_ascii_lowercase();
            let right: Vec<u8> = e.mem.cstr(a[1]).to_ascii_lowercase();
            Ret {
                eax: u32::from(left != right),
                ..Ret::default()
            }
        });
    }
    fn log_calls(e: &mut Engine, addr: u32, answer: u32) -> Log {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let kept = log.clone();
        e.register_double(addr, move |_, a| {
            kept.borrow_mut().push(a.to_vec());
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
        log
    }
    fn put_text(e: &mut Engine, text: &[u8]) -> u32 {
        let at = e.mem.alloc(text.len() as u32 + 1);
        e.mem.set_cstr(at, text);
        at
    }
    type Log = Rc<RefCell<Vec<Vec<u32>>>>;
    #[test]
    fn hkx_environment_set_variable() {
        Diff::new(entry!(0x00e3_f3b0, service_ops::hkxenvironment::hkx_environment_set_variable(Ptr, u32, u32) -> u32)).goes_by_address(&[0x00e3_f230]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        install_casecmp(e);
        let _strings = log_calls(e, STRING_PTR_DESTRUCT, 0);
        let (this, _data) = environment(e, &["a", "b", "c"]);
        let name = put_text(e, b"A");
args![this, name, 0u32].to_vec()
}).run().assert_same();
    }
}

mod support_113_thunks_adjust_this_and_pick_the_mask_words {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{service_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    fn filter(e: &mut Engine, default: u8) -> u32 {
        let this = e.mem.alloc(0xb8);
        e.mem.set_u8(this + 0x30, default);
        for bit in 0..32u32 {
            e.mem.set_u32(this + 0x34 + 4 * bit, 1 << bit);
        }
        this
    }
    fn holder(e: &mut Engine, at_1c: u32, at_20: u32, at_24: u32) -> u32 {
        let holder = e.mem.alloc(0x30);
        e.mem.set_u32(holder + 0x1c, at_1c);
        e.mem.set_u32(holder + 0x20, at_20);
        e.mem.set_u32(holder + 0x24, at_24);
        holder
    }
    fn answering(
        e: &mut Engine,
        value: u32,
        log: &Rc<RefCell<Vec<u32>>>,
        slot_address: u32,
    ) -> u32 {
        let seen = Rc::clone(log);
        e.register_double(slot_address, move |_, a| {
            seen.borrow_mut().push(a[1]);
            Ret {
                eax: value,
                ..Ret::default()
            }
        });
        e.put_vtable(slot_address + 0x1000, &[0, 0, 0, 0, slot_address]);
        let object = e.mem.alloc(8);
        e.mem.set_u32(object, slot_address + 0x1000);
        object
    }
    #[test]
    fn thunks_adjust_this_and_pick_the_mask_words() {
        Diff::new(entry!(0x00e4_5890, service_ops::support_113_thunks_adjust_this_and_pick_the_mask_words::thunks_adjust_this_and_pick_the_mask_words(Ptr, u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let object = filter(e, 0);
        let first = holder(e, 0b01, 0b10, 0b100);
        let second = holder(e, 0b100, 0, 0);
        let out = e.mem.alloc(8);

args![object + 8, out, first, second].to_vec()
}).run().assert_same();
    }

    #[test]
    fn chain_thunk_walks_to_the_root_node() {
        Diff::new(entry!(0x00e4_58c0, service_ops::support_113_thunks_adjust_this_and_pick_the_mask_words::chain_thunk_walks_to_the_root_node(Ptr, u32, u32, u32, u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let object = filter(e, 0);
        let log = Rc::new(RefCell::new(Vec::new()));
        let answerer = answering(e, 0b100, &log, 0x0ff0_0010);
        let root = holder(e, 0b100, 0, 0);
        let middle = holder(e, 0b1, 0, 0);
        e.mem.set_u32(middle + 0xc, root);
        let leaf = holder(e, 0b10, 0, 0);
        e.mem.set_u32(leaf + 0xc, middle);
        let out = e.mem.alloc(8);
args![object + 0xc, out, 0u32, leaf, 0u32, answerer, 0x55u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn two_object_thunk_asks_both_objects() {
        Diff::new(entry!(0x00e4_5910, service_ops::support_113_thunks_adjust_this_and_pick_the_mask_words::two_object_thunk_asks_both_objects(Ptr, u32, u32, u32, u32, u32, u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let object = filter(e, 0);
        let first_log = Rc::new(RefCell::new(Vec::new()));
        let second_log = Rc::new(RefCell::new(Vec::new()));
        let first = answering(e, 0b11, &first_log, 0x0ff0_0100);
        let second = answering(e, 0b10, &second_log, 0x0ff0_0200);
        let out = e.mem.alloc(8);
args![object + 0xc,
                    out,
                    0u32,
                    0u32,
                    0u32,
                    first,
                    second,
                    7u32,
                    8u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn holder_thunk_reads_the_word_at_0x20() {
        Diff::new(entry!(0x00e4_5950, service_ops::support_113_thunks_adjust_this_and_pick_the_mask_words::holder_thunk_reads_the_word_at_0x20(Ptr, u32, u32, u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let object = filter(e, 0);
        let log = Rc::new(RefCell::new(Vec::new()));
        let answerer = answering(e, 0b1000, &log, 0x0ff0_0040);
        let holder = holder(e, 0, 0b1000, 0);
        let out = e.mem.alloc(8);
args![object + 0x10, out, holder, 0u32, answerer, 9u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn thunks_adjust_this_and_pick_the_mask_words_ov2() {
        Diff::new(entry!(0x00e4_5990, service_ops::support_113_thunks_adjust_this_and_pick_the_mask_words::thunks_adjust_this_and_pick_the_mask_words_ov2(Ptr, u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let object = filter(e, 0);
        let first = holder(e, 0b01, 0b10, 0b100);
        let second = holder(e, 0b100, 0, 0);
        let out = e.mem.alloc(8);

        assert_eq!(
            e.call(0x00e4_5890, &args![object + 8, out, first, second])
                .u32(),
            out
        );
        assert_eq!(e.mem.u8(out), 0);
        assert_eq!(
            e.call(0x00e4_5890, &args![object + 8, out, second, second])
                .u32(),
            out
        );
        assert_eq!(e.mem.u8(out), 1);

args![object + 0x14, out, first, second].to_vec()
}).run().assert_same();
    }
}

mod support_113_interface_removal_releases_the_item_with_this {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const RELEASE_ITEM: u32 = 0x00c9_c670;
    fn owner(e: &mut Engine, items: &[u32]) -> u32 {
        let this = e.mem.alloc(0x40);
        let array = e.mem.alloc(4 * items.len() as u32 + 4);
        for (index, item) in items.iter().enumerate() {
            e.mem.set_u32(array + 4 * index as u32, *item);
        }
        e.mem.set_u32(this + 0x34, array);
        e.mem.set_u32(this + 0x38, items.len() as u32);
        this
    }
    fn release_double(e: &mut Engine) -> Rc<RefCell<Vec<Vec<u32>>>> {
        let seen = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&seen);
        e.register_double(RELEASE_ITEM, move |_, a| {
            log.borrow_mut().push(a.to_vec());
            Ret::default()
        });
        seen
    }

    #[test]
    fn interface_removal_releases_the_item_with_this() {
        Diff::new(entry!(0x00e4_6880, service_ops::support_113_interface_removal_releases_the_item_with_this::interface_removal_releases_the_item_with_this(Ptr, u32))).goes_by_address(&[0x00e4_6820,0x00c9_c670]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let _seen = release_double(e);
        let object = owner(e, &[0x11, 0x22]);
args![object + 0x30, 0x11u32].to_vec()
}).run().assert_same();
    }
}

mod hkpballgun {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];
    const BASE_DESTRUCT: u32 = 0x00e4_66e0;
    const LISTENERS: u32 = 0x14;
    const LISTENER_COUNT: u32 = 0x18;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const QUEUE: u32 = 0x50;
    const RELEASE_REFERENCE: u32 = 0x00c9_05b0;
    const REMOVE_ENTITY: u32 = 0x00c9_1620;
    const ALLOC_DOUBLE: u32 = 0x0900_0001;
    const FREE_DOUBLE: u32 = 0x0900_0002;
    const LISTENER_ADDED: u32 = 0x0900_0003;
    const LISTENER_FIRED: u32 = 0x0900_0005;
    const LISTENER_REMOVED: u32 = 0x0900_0004;
    const LISTENER_VTABLE: u32 = 0x0100_0100;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn bits(v: Vec4) -> [u32; 4] {
        v.map(f32::to_bits)
    }
    fn body_in_world(e: &mut Engine, world: u32) -> u32 {
        let body = e.mem.alloc(0x20);
        e.mem.set_u32(body + 8, world);
        body
    }
    fn gun_with_queue(e: &mut Engine, capacity: u32, head: u32, bodies: &[u32]) -> (u32, u32, u32) {
        let gun = e.mem.alloc(0x60);
        let listeners = e.mem.alloc(8);
        let listener = e.mem.alloc(8);
        e.mem.set_u32(listener, LISTENER_VTABLE);
        e.mem.set_u32(listeners, listener);
        e.mem.set_u32(gun + LISTENERS, listeners);
        e.mem.set_u32(gun + LISTENER_COUNT, 1);
        let queue = e.mem.alloc(0x14);
        let data = e.mem.alloc(4 * capacity);
        e.mem.set_u32(queue, data);
        e.mem.set_u32(queue + 4, capacity);
        e.mem.set_u32(queue + 8, head);
        e.mem
            .set_u32(queue + 0xc, (head + bodies.len() as u32) % capacity);
        e.mem.set_u32(queue + 0x10, bodies.len() as u32);
        for (i, body) in bodies.iter().enumerate() {
            e.mem
                .set_u32(data + 4 * ((head + i as u32) % capacity), *body);
        }
        e.mem.set_u32(gun + QUEUE, queue);
        (gun, queue, listener)
    }
    fn log_callees(e: &mut Engine, log: &Log, addresses: &[u32]) {
        for &address in addresses {
            let sink = Rc::clone(log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
    }
    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    #[test]
    fn hkp_ball_gun_destruct() {
        Diff::new(entry!(
            0x00e4_7020,
            service_ops::hkpballgun::hkp_ball_gun_destruct(Ptr)
        ))
        .goes_by_address(&[0x00c9_1620, 0x00e4_7390, 0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, ALLOC_DOUBLE);
            e.mem.set_u32(vtable + 8, FREE_DOUBLE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let sink = Rc::clone(&log);
            e.register_double(ALLOC_DOUBLE, move |e, a| {
                sink.borrow_mut().push((ALLOC_DOUBLE, a[1..].to_vec()));
                Ret {
                    eax: e.mem.alloc(a[1]),
                    ..Ret::default()
                }
            });
            log_callees(e, &log, &[FREE_DOUBLE, LISTENER_ADDED, LISTENER_REMOVED]);
            let sink = Rc::clone(&log);
            e.register_double(LISTENER_FIRED, move |e, a| {
                let mut words = vec![a[0]];
                words.extend(bits(load_vec(e, a[1])));
                words.extend(bits(load_vec(e, a[2])));
                sink.borrow_mut().push((LISTENER_FIRED, words));
                Ret::default()
            });
            e.put_vtable(
                LISTENER_VTABLE,
                &[0, 0, 0, LISTENER_ADDED, LISTENER_REMOVED, LISTENER_FIRED],
            );
            log_callees(e, &log, &[REMOVE_ENTITY, RELEASE_REFERENCE, BASE_DESTRUCT]);
            let in_world = body_in_world(e, 0x7000);
            let loose = body_in_world(e, 0);
            let (gun, queue, _) = gun_with_queue(e, 4, 1, &[in_world, loose]);
            let _data = e.mem.u32(queue);
            args![gun].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_116_thunks_use_their_adjusted_this_and_words {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{service_ops, HAVOK};
    fn answering_object(e: &mut Engine, slot_address: u32, value: u32) -> u32 {
        e.register_double(slot_address, move |_, _| Ret {
            eax: value,
            ..Ret::default()
        });
        e.put_vtable(slot_address + 0x1000, &[0, 0, 0, 0, slot_address]);
        let object = e.mem.alloc(8);
        e.mem.set_u32(object, slot_address + 0x1000);
        object
    }
    fn put_u32s(e: &mut Engine, address: u32, values: &[(u32, u32)]) {
        for (offset, value) in values {
            e.mem.set_u32(address + offset, *value);
        }
    }
    fn selective_filter(e: &mut Engine, a: u32, b: u32) -> u32 {
        let this = e.mem.alloc(0xd0) + 0x20;
        e.mem.set_u32(this + 0x34 + 4 * a, 1 << b);
        this
    }
    fn chain_setup(e: &mut Engine, kind: u32, flags: u32, wanted: u32) -> ChainSetup {
        let table = e.mem.alloc(0x200);
        e.mem.set_u32(table + 0x110 + 4 * kind, flags);
        let table_owner = e.mem.alloc(8);
        e.mem.set_u32(table_owner, table);
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object + 0xc, kind);
        let link = node(e, 0, 5);
        e.mem.set_u32(link, object);
        let start = node(e, link, 7);
        e.mem.set_u32(start + 4, 0x321);
        ChainSetup {
            base: selective_filter(e, wanted, 2),
            table_owner,
            start,
            link,
            out: e.mem.alloc(8),
        }
    }
    fn node(e: &mut Engine, parent: u32, value: u32) -> u32 {
        let node = e.mem.alloc(0x30);
        e.mem.set_u32(node + 0xc, parent);
        e.mem.set_u32(node + 0x1c, value);
        node
    }
    #[allow(dead_code)] // The fixture records callback arguments and allocated objects for both runs.
    struct ChainSetup {
        base: u32,
        table_owner: u32,
        start: u32,
        link: u32,
        out: u32,
    }
    #[test]
    fn thunks_use_their_adjusted_this_and_words() {
        Diff::new(entry!(0x00e4_88a0, service_ops::support_116_thunks_use_their_adjusted_this_and_words::thunks_use_their_adjusted_this_and_words(Ptr, u32, u32, u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let out = e.mem.alloc(8);
        let holder = e.mem.alloc(0x40);
        let other = e.mem.alloc(0x40);
        put_u32s(e, holder, &[(0x1c, 3), (0x20, 3), (0x24, 3)]);
        put_u32s(e, other, &[(0x1c, 2), (0x20, 2), (0x24, 2)]);
        let base = selective_filter(e, 3, 2);

        assert_eq!(
            e.call(0x00e4_8ab0, &args![base + 8, out, holder, other])
                .u32(),
            out
        );
        assert_eq!(e.mem.u8(out), 1);
        e.call(0x00e4_8ab0, &args![base + 8, out, other, holder]);
        assert_eq!(e.mem.u8(out), 0);

        e.call(0x00e4_8b60, &args![base + 0x14, out, holder, other]);
        assert_eq!(e.mem.u8(out), 1);

        let object = answering_object(e, 0x0ff0_0010, 2);
args![base + 0x10, out, holder, 0u32, object, 5u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn thunks_use_their_adjusted_this_and_words_ov2() {
        Diff::new(entry!(0x00e4_8ab0, service_ops::support_116_thunks_use_their_adjusted_this_and_words::thunks_use_their_adjusted_this_and_words_ov2(Ptr, u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let out = e.mem.alloc(8);
        let holder = e.mem.alloc(0x40);
        let other = e.mem.alloc(0x40);
        put_u32s(e, holder, &[(0x1c, 3), (0x20, 3), (0x24, 3)]);
        put_u32s(e, other, &[(0x1c, 2), (0x20, 2), (0x24, 2)]);
        let base = selective_filter(e, 3, 2);
args![base + 8, out, holder, other].to_vec()
}).run().assert_same();
    }

    #[test]
    fn thunks_use_their_adjusted_this_and_words_ov3() {
        Diff::new(entry!(0x00e4_8b60, service_ops::support_116_thunks_use_their_adjusted_this_and_words::thunks_use_their_adjusted_this_and_words_ov3(Ptr, u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let out = e.mem.alloc(8);
        let holder = e.mem.alloc(0x40);
        let other = e.mem.alloc(0x40);
        put_u32s(e, holder, &[(0x1c, 3), (0x20, 3), (0x24, 3)]);
        put_u32s(e, other, &[(0x1c, 2), (0x20, 2), (0x24, 2)]);
        let base = selective_filter(e, 3, 2);

        assert_eq!(
            e.call(0x00e4_8ab0, &args![base + 8, out, holder, other])
                .u32(),
            out
        );
        assert_eq!(e.mem.u8(out), 1);
        e.call(0x00e4_8ab0, &args![base + 8, out, other, holder]);
        assert_eq!(e.mem.u8(out), 0);
args![base + 0x14, out, holder, other].to_vec()
}).run().assert_same();
    }

    #[test]
    fn minus_one_answer_uses_the_fallback_root() {
        Diff::new(entry!(0x00e4_8b90, service_ops::support_116_thunks_use_their_adjusted_this_and_words::minus_one_answer_uses_the_fallback_root(Ptr, u32, u32, u32, u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let setup = chain_setup(e, 1, 0, 5);
        let fallback = node(e, 0, 2);
        let object = answering_object(e, 0x0ff0_0090, u32::MAX);
args![setup.base + 0xc,
                    setup.out,
                    setup.table_owner,
                    setup.start,
                    fallback,
                    object,
                    0u32].to_vec()
}).run().assert_same();
    }
}

mod support_116_polygon_entry_keeps_the_vertices_with_set_bits {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];
    const BUILD_SHAPE_OBJECT: u32 = 0x00e6_07c0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn owner(e: &mut Engine) -> u32 {
        let owner = e.mem.alloc(0x40);
        let numbers = e.mem.alloc(8);
        put_u32s(e, numbers, &[(0, 0), (4, 4)]);
        let words = e.mem.alloc(0x40);

        put_u32s(e, words, &[(0, 2), (4, 5), (8, 6), (0xc, 0b10101)]);

        put_u32s(e, words, &[(0x10, 1), (0x14, 7), (0x18, 0b111)]);
        let extra = e.mem.alloc(16);
        put_u32s(e, extra, &[(0, 8), (4, 9)]);
        put_u32s(
            e,
            owner,
            &[
                (8, words),
                (0x14, numbers),
                (0x18, 2),
                (0x20, extra),
                (0x24, 2),
            ],
        );
        owner
    }
    fn put_u32s(e: &mut Engine, address: u32, values: &[(u32, u32)]) {
        for (offset, value) in values {
            e.mem.set_u32(address + offset, *value);
        }
    }
    fn shape_builder(e: &mut Engine) -> Calls {
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&calls);
        e.register_double(BUILD_SHAPE_OBJECT, move |_, a| {
            log.borrow_mut().push((BUILD_SHAPE_OBJECT, a.to_vec()));
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        calls
    }
    fn source_object(e: &mut Engine) -> (u32, Calls) {
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&calls);
        e.register_double(0x0ff0_0014, move |e, a| {
            log.borrow_mut().push((0x14, a.to_vec()));
            let triangle = e.mem.alloc(0x60);
            for vertex in 0..3u32 {
                store_vec(
                    e,
                    triangle + 0x20 + 16 * vertex,
                    [(a[1] * 10 + vertex) as f32; 4],
                );
            }
            Ret {
                eax: triangle,
                ..Ret::default()
            }
        });
        let log = Rc::clone(&calls);
        e.register_double(0x0ff0_0010, move |_, a| {
            log.borrow_mut().push((0x10, a.to_vec()));
            Ret {
                eax: a[1] + 100,
                ..Ret::default()
            }
        });
        e.put_vtable(0x0126_0400, &[0, 0, 0, 0, 0x0ff0_0010, 0x0ff0_0014]);
        let source = e.mem.alloc(0x40);
        e.mem.set_u32(source + 0x10, 0x0126_0400);
        (source, calls)
    }
    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }
    #[test]
    fn polygon_entry_keeps_the_vertices_with_set_bits() {
        Diff::new(entry!(0x00e4_9120, service_ops::support_116_polygon_entry_keeps_the_vertices_with_set_bits::polygon_entry_keeps_the_vertices_with_set_bits(Ptr, u32, u32) -> u32)).goes_by_address(&[0x00e4_9040]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_u32(0x0126_0010, 0x4444);
        e.register(MEMORY_ROUTER, |_, _| Ret {
            eax: 0x0126_0000,
            ..Ret::default()
        });

        let _built = shape_builder(e);
        let (source, _calls) = source_object(e);
        let owner = owner(e);
        let this = e.mem.alloc(0x40);
        put_u32s(
            e,
            this,
            &[(8, owner), (0xc, source), (0x10, 0.5f32.to_bits())],
        );
        let buffer = e.mem.alloc(0x200);
args![this, 0u32, buffer].to_vec()
}).run().assert_same();
    }
}

mod support_116_found_path_applies_the_clamped_transforms_in_order {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const APPLY_TRANSFORM: u32 = 0x00de_8e50;
    const FIND_PATH: u32 = 0x00e3_ed00;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn node(e: &mut Engine, count: u32) -> u32 {
        let node = e.mem.alloc(0x30);
        let transforms = e.mem.alloc(0x40 * count);
        for index in 0..count {
            e.mem.set_u32(transforms + 0x40 * index, index + 1);
        }
        e.mem.set_u32(node + 0x1c, transforms);
        e.mem.set_u32(node + 0x20, count);
        node
    }
    fn path_double(e: &mut Engine, nodes: Vec<u32>, answer: u32) {
        e.register_double(FIND_PATH, move |e, a| {
            let array = a[2];
            let data = e.mem.u32(array);
            for (index, node) in nodes.iter().enumerate() {
                e.mem.set_u32(data + 4 * index as u32, *node);
            }
            e.mem.set_u32(array + 4, nodes.len() as u32);
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }
    fn record(e: &mut Engine, addresses: &[u32]) -> Calls {
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        for address in addresses {
            let address = *address;
            let log = Rc::clone(&calls);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        calls
    }
    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    #[test]
    fn found_path_applies_the_clamped_transforms_in_order() {
        Diff::new(entry!(0x00e4_a5a0, service_ops::support_116_found_path_applies_the_clamped_transforms_in_order::found_path_applies_the_clamped_transforms_in_order(Ptr, u32, u32, i32) -> u32)).goes_by_address(&[0x00e4_a540,0x00de_8e50,0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.register(MEMORY_ROUTER, |_, _| Ret {
            eax: 0x0126_0000,
            ..Ret::default()
        });
        e.mem.set_u32(0x0126_0010, 0x0126_0100);
        e.mem.set_u32(0x0126_0100, 0x0126_0200);
        e.put_vtable(0x0126_0200, &[0, 0, 0, 0, 0x0ff0_0010]);

        let _applied = record(e, &[APPLY_TRANSFORM]);
        let first = node(e, 3);
        let second = node(e, 1);
        path_double(e, vec![first, second], 0);
        let this = e.mem.alloc(0x20);
        let out = e.mem.alloc(0x40);
        for word in 0..16u32 {
            e.mem.set_u32(out + 4 * word, 0xffff_ffff);
        }
args![this, 0x77u32, out, 1i32].to_vec()
}).run().assert_same();
    }
}

mod hkpconstraintutils {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const FLOAT_EPSILON: u32 = 0x0104_da4c;
    const PIVOT_TOLERANCE: u32 = 0x0109_59f4;
    const SET_ANGULAR_VELOCITY: u32 = 0x0056_1800;
    const SET_LINEAR_VELOCITY: u32 = 0x0056_16d0;
    const SET_POSITION: u32 = 0x00ca_8800;
    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;
    const VECTOR_ONES: u32 = 0x010e_c7f0;
    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn constraint(e: &mut Engine, data: u32) -> (u32, u32, u32) {
        let body_a = e.mem.alloc(0x1d0);
        let body_b = e.mem.alloc(0x1d0);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0xc, data);
        e.mem.set_u32(this + 0x14, body_a);
        e.mem.set_u32(this + 0x18, body_b);
        e.mem.set_u8(this + 0x1c, 5);
        (this, body_a, body_b)
    }
    fn data_object(e: &mut Engine, kind: u32, slot: u32, size: u32) -> u32 {
        let block = e.mem.alloc(size);
        for word in 0..size / 4 {
            e.mem.set_u32(block + 4 * word, 0x1000 + word);
        }
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x20, slot);
        e.mem.set_u32(block, vtable);
        e.register_double(slot, move |_, _| Ret {
            eax: kind,
            ..Ret::default()
        });
        block
    }
    fn set_vector(e: &mut Engine, at: u32, lanes: [f32; 4]) {
        for (lane, value) in lanes.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * lane as u32, value);
        }
    }
    #[test]
    fn check_and_fix_constraint() {
        Diff::new(entry!(0x00e5_af80, service_ops::hkpconstraintutils::check_and_fix_constraint(Ptr, Ptr, u32, u32) -> Ptr)).goes_by_address(&[0x00e5_ad40,0x00c7_f640,0x0056_16d0,0x0056_1800]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f32(FLOAT_EPSILON, 1.192_092_9e-7);
        e.mem.set_f32(PIVOT_TOLERANCE, 1e-6);
        for lane in 0..4 {
            e.mem.set_f32(VECTOR_ONES + 4 * lane, 1.0);
        }

        let data = data_object(e, 1, 0x0900_0100, 0xa0);
        let (this, body_a, body_b) = constraint(e, data);
        for at in [data + 0x50, data + 0x90] {
            set_vector(e, at, [0.0; 4]);
        }
        set_vector(e, body_a + 0xf0, [0.0; 4]);
        set_vector(e, body_b + 0xf0, [3.0, 0.0, 0.0, 0.0]);
        set_vector(e, body_b + 0x120, [4.0, 8.0, 12.0, 0.0]);
        e.register_double(SET_TRANSFORMED_POS, |e, a| {
            for lane in 0..3 {
                let value = e.mem.f32(a[2] + 4 * lane) + e.mem.f32(a[1] + 4 * lane);
                e.mem.set_f32(a[0] + 4 * lane, value);
            }
            let w = e.mem.u32(a[2] + 12);
            e.mem.set_u32(a[0] + 12, w);
            Ret::default()
        });
        let log: Calls = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&log);
        e.register_double(SET_POSITION, move |e, a| {
            let lanes = [0, 1, 2, 3].map(|lane| e.mem.u32(a[1] + 4 * lane));
            sink.borrow_mut().push((
                SET_POSITION,
                vec![a[0], lanes[0], lanes[1], lanes[2], lanes[3]],
            ));
            Ret::default()
        });
        for address in [SET_LINEAR_VELOCITY, SET_ANGULAR_VELOCITY] {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        let ( this, _body_a, _body_b, _log) = (this, body_a, body_b, log);
        let out = e.mem.alloc(4);
        e.mem.set_u8(out, 9);
args![out, this, 2.0f32.to_bits(), 0.25f32.to_bits()].to_vec()
}).run().assert_same();
    }
}

mod support_116_the_wrappers_insert_with_the_right_counts {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEM_MOVE: u32 = 0x00d2_cc70;
    fn array32(e: &mut Engine, size: u32, capacity: u32) -> u32 {
        let array = e.mem.alloc(12);
        let data = e.mem.alloc(32 * capacity.max(size) + 32);
        for element in 0..size {
            for word in 0..8 {
                e.mem
                    .set_u32(data + 32 * element + 4 * word, element * 100 + word + 1);
            }
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, size);
        e.mem.set_u32(array + 8, capacity);
        array
    }

    #[test]
    fn the_wrappers_insert_with_the_right_counts() {
        Diff::new(entry!(0x00e5_c420, service_ops::support_116_the_wrappers_insert_with_the_right_counts::the_wrappers_insert_with_the_right_counts(Ptr, u32, u32, u32, u32))).goes_by_address(&[0x00e5_c370]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.register(MEMORY_ROUTER, |_, _| Ret {
            eax: 0x0126_0000,
            ..Ret::default()
        });
        e.mem.set_u32(0x0126_0010, 0x4444);
        e.register(MEM_MOVE, |e, a| {
            let bytes = e.mem.bytes(a[1], a[2]);
            e.mem.write(a[0], &bytes);
            Ret::default()
        });

        let array = array32(e, 1, 4);
        let items = array32(e, 2, 2);
        let new_items = e.mem.u32(items);
args![array, 0x99u32, 1u32, new_items, 2u32].to_vec()
}).run().assert_same();
    }
}

mod hkxattributeholder {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const REF_PTR_COPY: u32 = 0x00d4_7750;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const STRING_CASECMP: u32 = 0x00cb_0fe0;
    type Events = Rc<RefCell<Vec<(&'static str, Vec<u32>)>>>;
    fn group_with(e: &mut Engine, attributes: &[(&str, u32)]) -> u32 {
        let this = e.mem.alloc(0x10);
        let data = e.mem.alloc(8 * attributes.len() as u32 + 8);
        for (index, (name, value)) in attributes.iter().enumerate() {
            let text = put_text(e, name.as_bytes());
            e.mem.set_u32(data + 8 * index as u32, text | 1);
            e.mem.set_u32(data + 8 * index as u32 + 4, *value);
        }
        e.mem.set_u32(this + 4, data);
        e.mem.set_u32(this + 8, attributes.len() as u32);
        this
    }
    fn install_casecmp(e: &mut Engine) {
        e.register(STRING_CASECMP, |e, a| {
            let left: Vec<u8> = e.mem.cstr(a[0]).to_ascii_lowercase();
            let right: Vec<u8> = e.mem.cstr(a[1]).to_ascii_lowercase();
            Ret {
                eax: u32::from(left != right),
                ..Ret::default()
            }
        });
    }
    fn install_ref_copy(e: &mut Engine, events: &Events) {
        let kept = events.clone();
        e.register_double(REF_PTR_COPY, move |e, a| {
            kept.borrow_mut().push(("copy", a.to_vec()));
            let word = e.mem.u32(a[1]);
            e.mem.set_u32(a[0], word);
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
    }
    fn put_text(e: &mut Engine, text: &[u8]) -> u32 {
        let at = e.mem.alloc(text.len() as u32 + 1);
        e.mem.set_cstr(at, text);
        at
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
    #[test]
    fn hkx_attribute_holder_find_attribute_variant_by_name() {
        Diff::new(entry!(0x00e5_c4d0, service_ops::hkxattributeholder::hkx_attribute_holder_find_attribute_variant_by_name(Ptr, Ptr, u32) -> Ptr)).goes_by_address(&[0x00e5_c490]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        install_casecmp(e);
        let events: Events = Rc::new(RefCell::new(Vec::new()));
        tag_calls(e, &events, ADD_REFERENCE, "add", 0);
        tag_calls(e, &events, REMOVE_REFERENCE, "remove", 0);
        install_ref_copy(e, &events);
        let this = group_with(e, &[("a", 0x1111), ("b", 0x2222)]);
        let out = e.mem.alloc(4);
        let name = put_text(e, b"B");
args![this, out, name].to_vec()
}).run().assert_same();
    }
}

mod hkxattributegroup {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const FIND_ATTRIBUTE_OBJECT_BY_NAME: u32 = 0x00e5_c540;
    const OSTREAM_CONSTRUCT: u32 = 0x00cb_1600;
    fn attribute_with_value(e: &mut Engine) -> (u32, u32) {
        let object = e.mem.alloc(16);
        let value = e.mem.alloc(64);
        for word in 0..16u32 {
            e.mem.set_u32(value + 4 * word, 0x100 + word);
        }
        e.mem.set_u32(object + 8, value);
        (object, value)
    }
    fn log_calls(e: &mut Engine, addr: u32, answer: u32) -> Log {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let kept = log.clone();
        e.register_double(addr, move |_, a| {
            kept.borrow_mut().push(a.to_vec());
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
        log
    }
    type Log = Rc<RefCell<Vec<Vec<u32>>>>;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const MEM_MOVE: u32 = 0x00d2_cc70;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const STRING_PTR_COPY_CONSTRUCT: u32 = 0x00cb_0bd0;
    const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;
    type Events = Rc<RefCell<Vec<(&'static str, Vec<u32>)>>>;
    fn install_array_doubles(e: &mut Engine, events: &Events) {
        tag_calls(e, events, STRING_PTR_DESTRUCT, "destroy", 0);
        tag_calls(e, events, REMOVE_REFERENCE, "remove", 0);
        tag_calls(e, events, ADD_REFERENCE, "add", 0);
        let kept = events.clone();
        e.register_double(STRING_PTR_COPY_CONSTRUCT, move |e, a| {
            kept.borrow_mut().push(("copy", a.to_vec()));
            let word = e.mem.u32(a[1]);
            e.mem.set_u32(a[0], word);
            Ret::default()
        });
        let kept = events.clone();
        e.register_double(MEM_MOVE, move |e, a| {
            kept.borrow_mut().push(("move", a.to_vec()));
            let bytes = e.mem.bytes(a[1], a[2]);
            e.mem.write(a[0], &bytes);
            Ret::default()
        });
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
    #[test]
    fn hkx_attribute_group_get_quaternion_value() {
        Diff::new(entry!(0x00e5_cb40, service_ops::hkxattributegroup::hkx_attribute_group_get_quaternion_value(Ptr, u32, u8, Ptr) -> u32)).goes_by_address(&[0x00e5_c670]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (object, _value) = attribute_with_value(e);
        e.register_double(FIND_ATTRIBUTE_OBJECT_BY_NAME, move |_, _| Ret {
            eax: object,
            ..Ret::default()
        });
        let _constructed = log_calls(e, OSTREAM_CONSTRUCT, 0);
        let this = e.mem.alloc(0x10);
        let out = e.mem.alloc(0x40);
        e.mem.write(out, &[0xee; 0x40]);
args![this, 0x5000u32, 1u8, out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkx_attribute_group_get_matrix_value() {
        Diff::new(entry!(0x00e5_cc00, service_ops::hkxattributegroup::hkx_attribute_group_get_matrix_value(Ptr, u32, u8, Ptr) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (object, _value) = attribute_with_value(e);
        e.register_double(FIND_ATTRIBUTE_OBJECT_BY_NAME, move |_, _| Ret {
            eax: object,
            ..Ret::default()
        });
        let this = e.mem.alloc(0x10);
        let out = e.mem.alloc(0x40);
args![this, 0x5000u32, 0u8, out].to_vec()
}).goes_by_address(&[0x00e5_c690]).run().assert_same();
    }

    #[test]
    fn splice_with_room_does_not_reserve_and_the_insert_form_deletes_nothing() {
        Diff::new(entry!(0x00e5_cec0, service_ops::hkxattributegroup::splice_with_room_does_not_reserve_and_the_insert_form_deletes_nothing(Ptr, u32, i32, u32, i32))).goes_by_address(&[0x00e5_cdb0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let events: Events = Rc::new(RefCell::new(Vec::new()));
        install_array_doubles(e, &events);
        tag_calls(e, &events, ARRAY_RESERVE, "reserve", 0);
        let array = e.mem.alloc(0x10);
        let data = e.mem.alloc(32);
        e.mem.set_u32(data, 0x10);
        e.mem.set_u32(data + 4, 0x20);
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, 1);
        e.mem.set_u32(array + 8, 4);
        let source = e.mem.alloc(8);
        e.mem.set_u32(source, 0x30);
        e.mem.set_u32(source + 4, 0);
args![array, 0xa11cu32, 1i32, source, 1i32].to_vec()
}).run().assert_same();
    }
}

mod support_116_makes_a_copy_with_the_vtable {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::service_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn alloc_ptr(e: &mut Engine, size: u32) -> Ptr {
        Ptr::new(e.mem.alloc(size))
    }
    fn make_source(e: &mut Engine) -> Ptr {
        let source = alloc_ptr(e, 0x28);
        let s = source.addr();
        e.mem.set_u16(s + 4, 0x1234);
        e.mem.set_u16(s + 6, 7);
        e.mem.set_u32(s + 8, 0x1000);
        put_array(e, s + 0xc, &[0x2000, 0x2001, 0x2002], 4);
        e.mem.set_u32(s + 0x18, 0x3000);
        put_array(e, s + 0x1c, &[0x4000, 0x4001], 2);
        source
    }
    fn put_array(e: &mut Engine, at: u32, items: &[u32], capacity: u32) {
        let data = e.mem.alloc(capacity.max(1) * 4);
        for (i, item) in items.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *item);
        }
        e.mem.set_u32(at, data);
        e.mem.set_u32(at + 4, items.len() as u32);
        e.mem.set_u32(at + 8, capacity);
    }
    #[test]
    fn makes_a_copy_with_the_vtable() {
        Diff::new(entry!(0x00e6_1720, service_ops::support_116_makes_a_copy_with_the_vtable::makes_a_copy_with_the_vtable(Ptr, Ptr) -> Ptr)).goes_by_address(&[0x00e6_1770]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, 0xa110c);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        for address in [ADD_REFERENCE, REMOVE_REFERENCE] {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        let sink = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            sink.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
            let (array, wanted) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let data = e.mem.alloc(wanted * 4);
            for i in 0..size {
                let word = e.mem.u32(e.mem.u32(array) + 4 * i);
                e.mem.set_u32(data + 4 * i, word);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, wanted);
            Ret::default()
        });

        let source = make_source(e);
        let this = alloc_ptr(e, 0x28);
        let t = this.addr();

        e.mem.set_u32(t + 0x14, 0x1234_5678);
args![this, source].to_vec()
}).run().assert_same();
    }
}
