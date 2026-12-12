//! Tests with doubles for other registered members isolate the entry being compared.
//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;

mod bhknicollisionobject {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::query_ops::layouts::BhkNiCollisionObject;
    use engine_typed::havok::{query_ops, HAVOK};
    const BASE_CONSTRUCTOR: u32 = 0x00a8_0fa0;
    const BASE_CONSTRUCTOR_WITH_SCENE_OBJECT: u32 = 0x00a8_10d0;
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
    #[test]
    fn both_constructors_set_vtable_flags_and_count() {
        Diff::new(entry!(
            0x00c6_b950,
            query_ops::bhknicollisionobject::both_constructors_set_vtable_flags_and_count(
                Ptr<BhkNiCollisionObject>,
                Ptr,
            )
                -> Ptr<
                BhkNiCollisionObject,
            >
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

            e.register(BASE_CONSTRUCTOR, |_, _| ret(0));
            e.register(BASE_CONSTRUCTOR_WITH_SCENE_OBJECT, |_, _| ret(0));
            e.mem.set_u32(OBJECT_COUNT, 5);
            let this = collision_object(e);
            e.set(this, BhkNiCollisionObject::spWorldObject, Ptr::new(0x77));

            let other = collision_object(e);
            args![other, 0x1234u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkragdollcontroller {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{query_ops, HAVOK};

    #[test]
    fn flags_the_kinds_four_and_five() {
        Diff::new(entry!(0x00c7_61f0, query_ops::bhkragdollcontroller::flags_the_kinds_four_and_five(Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let this = e.mem.alloc(0x100);
        let out = e.mem.alloc(4);
        let (kind, _want) = [(3, 0), (4, 1), (5, 1), (6, 0)][0];
            e.mem.set_u8(this + 0xe8, kind);
            e.mem.set_u8(out, 9);
args![this, out].to_vec()
}).run().assert_same();
    }
}

mod bhkutilfunctions {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{query_ops, HAVOK};
    const POOL_REALLOCATE: u32 = 0x00aa_4150;
    fn answer(e: &mut Engine, addr: u32, value: u32) {
        e.register_double(addr, move |_, _| ret(value));
    }
    fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    pub(crate) const POOL_ALLOCATE: u32 = 0x00aa_3e40;
    #[test]
    fn bs_simple_array_av_level_reallocate() {
        Diff::new(entry!(0x00c7_fc40, query_ops::bhkutilfunctions::bs_simple_array_av_level_reallocate(Ptr, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0101_2000, 0x1000);
        e.map(0x0101_7000, 0x2000);
        e.map(0x0126_7000, 0x2000);


        answer(e, POOL_ALLOCATE, 0x1111);
        answer(e, POOL_REALLOCATE, 0x2222);


args![0x5555u32, 0x9000u32, 3u32].to_vec()
}).run().assert_same();
    }
}

mod bhkshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::query_ops;
    const SERIALIZABLE_SAVE_BINARY: u32 = 0x00c8_7850;
    fn shape(e: &mut Engine, cinfo: u32, flag: u8) -> u32 {
        let mut slots = vec![0u32; 0x30];
        slots[0xa4 / 4] = POST_INIT_SLOT;
        slots[0xb4 / 4] = CREATE_CINFO_SLOT;
        e.put_vtable(OBJECT_VTABLE, &slots);
        e.register_double(CREATE_CINFO_SLOT, move |e, a| {
            e.mem.set_u8(a[1], flag);
            cinfo.into_ret()
        });
        e.register(POST_INIT_SLOT, |_, _| Ret::default());
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this, OBJECT_VTABLE);
        this
    }
    const CREATE_CINFO_SLOT: u32 = 0x7000_00b4;
    const OBJECT_VTABLE: u32 = 0x7001_1000;
    const POST_INIT_SLOT: u32 = 0x7000_00a4;
    #[test]
    fn bhk_shape_save_binary() {
        Diff::new(entry!(
            0x00c8_4d50,
            query_ops::bhkshape::bhk_shape_save_binary(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c8_7850])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (byte, _during) = [(1u8, 0x0000_0007u32), (0, 0x0700_0000)][0];

            e.map(0x0100_0000, 0x0030_0000);

            let cinfo = e.mem.alloc(0x10);
            e.register_double(SERIALIZABLE_SAVE_BINARY, move |_e, _| Ret::default());
            let this = shape(e, cinfo, 1);
            e.mem.set_u32(this + 0x10, 0xffff_ffe7);
            let stream = e.mem.alloc(0x200);
            e.mem.set_u8(stream + 0x1e4, byte);
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkmemoryrouter {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{query_ops, HAVOK};
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const TLS_INDEX_01268108: u32 = 0x0126_8108;
    const TLS_SET_VALUE: u32 = 0x00fd_f04c;
    #[test]
    fn hk_memory_router_get_instance_ptr() {
        Diff::new(entry!(0x00c8_5760, query_ops::hkmemoryrouter::hk_memory_router_get_instance_ptr() -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0126_8000, 0x1000);
        e.set_global(TLS_INDEX_01268108, 7u32);
        e.register(TLS_SET_VALUE, |_, _| Ret {
            eax: 1,
            ..Ret::default()
        });
        e.register(TLS_GET_VALUE, |_, a| Ret {
            eax: 0x5000 + a[0],
            ..Ret::default()
        });



args![].to_vec()
}).run().assert_same();
    }
}

mod bhkserializable {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::query_ops;
    const CLASS_RTTI: u32 = 0x0126_8134;
    const GET_VIEWER_STRING: u32 = 0x00a7_d330;
    const REF_OBJECT_GET_VIEWER_STRINGS: u32 = 0x00c8_7de0;
    const SCOPE_WORD: u32 = 0x2b4;
    const STRING_ARRAY_SET_AT: u32 = 0x0096_ae90;
    const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;
    #[test]
    fn bhk_serializable_get_viewer_strings() {
        Diff::new(entry!(
            0x00c8_78c0,
            query_ops::bhkserializable::bhk_serializable_get_viewer_strings(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c8_7de0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (capacity, _grows) = [(0u16, true), (8, false)][0];

            e.map(0x0100_0000, 0x0030_0000);

            e.register(REF_OBJECT_GET_VIEWER_STRINGS, |_, _| Ret::default());
            e.register(GET_VIEWER_STRING, |_, _| 0x1111u32.into_ret());
            e.register(STRING_ARRAY_SET_SIZE, |_, _| Ret::default());
            e.register(STRING_ARRAY_SET_AT, |e, a| {
                let base = e.mem.u32(a[0] + 4);
                let value = e.mem.u32(a[2]);
                e.mem.set_u32(base + a[1] * 4, value);
                Ret::default()
            });
            e.mem.set_u32(CLASS_RTTI, 0x4242);
            let this = e.mem.alloc(0x10);
            let array = e.mem.alloc(0x10);
            let base = e.mem.alloc(0x40);
            e.mem.set_u32(array + 4, base);
            e.mem.set_u16(array + 8, capacity);
            e.mem.set_u16(array + 0xa, 0);
            e.mem.set_u16(array + 0xe, 4);
            let thread = e.tls();
            e.mem.set_u32(thread + SCOPE_WORD, 0x77);
            args![this, array].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkrigidbody {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_core::types::BSSimpleList;
    use engine_typed::havok::query_ops::layouts::{BhkRigidBody, BhkRigidBodyCinfo};
    use engine_typed::havok::{query_ops, HAVOK};
    const ACTION_LIST_ADD_HEAD: u32 = 0x00c8_0a30;
    const CONSTRAINT_RTTI: u32 = 0x0126_818c;
    const FIXED_CONSTRAINT_STRENGTH: u32 = 0x0101_7870;
    const FIX_CONSTRAINT: u32 = 0x00cc_81c0;
    const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
    const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
    const SCOPE_WORD: u32 = 0x2b4;
    const VSLOT_ADD: u32 = 0x9c;
    const VSLOT_CREATE_CLONE: u32 = 0x48;
    const VSLOT_GET_RTTI: u32 = 0x08;
    const VSLOT_REMOVE: u32 = 0xa0;
    const WORLD_OBJECT_GET_WORLD: u32 = 0x00c8_7a40;
    fn constraint(e: &mut Engine) -> u32 {
        item_of(e, CONSTRAINT_RTTI)
    }
    fn install_reference_counting(e: &mut Engine) {
        e.register(INTERLOCKED_INCREMENT, |_, _| ret(2));
        e.register(INTERLOCKED_DECREMENT, |_, _| ret(1));
        e.register(ACTION_LIST_ADD_HEAD, |_, _| Ret::default());
    }
    fn other(e: &mut Engine) -> u32 {
        let rtti = e.mem.alloc(8);
        item_of(e, rtti)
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
    fn set_items(e: &mut Engine, body: Ptr<BhkRigidBody>, items: &[u32]) {
        let mut node = body.at(BhkRigidBody::ActionConstraint);
        for (index, item) in items.iter().enumerate() {
            e.set(node, BSSimpleList::m_item, *item);
            if index + 1 < items.len() {
                let next = e.new_object::<engine_core::types::BSSimpleList>();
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
    fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x100);
        for (offset, target) in slots {
            e.mem.set_u32(table + offset, *target);
        }
        let object = e.mem.alloc(0x400);
        e.mem.set_u32(object, table);
        object
    }
    const GET_RTTI_DOUBLE: u32 = 0x0900_0008;
    const ITEM_ADD: u32 = 0x0900_009c;
    const ITEM_CLONE: u32 = 0x0900_0048;
    const ITEM_DESTROY: u32 = 0x0900_0004;
    const ITEM_REMOVE: u32 = 0x0900_00a0;
    #[test]
    fn motion_type_test_accepts_one_to_three_and_six() {
        Diff::new(entry!(0x00c8_cce0, query_ops::bhkrigidbody::motion_type_test_accepts_one_to_three_and_six(Ptr) -> bool)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let value = e.mem.alloc(4);
        let (motion, _expected) = [
            (-1i32, false),
            (0, false),
            (1, true),
            (2, true),
            (3, true),
            (4, false),
            (5, false),
            (6, true),
            (7, false),
        ][0];
            e.mem.set_i32(value, motion);
args![value].to_vec()
}).run().assert_same();
    }

    #[test]
    fn bhk_rigid_body_cinfo_get_quality_type_string() {
        Diff::new(entry!(
            0x00c8_d4a0,
            query_ops::bhkrigidbody::bhk_rigid_body_cinfo_get_quality_type_string(
                Ptr<BhkRigidBodyCinfo>,
            )
                -> u32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let cinfo = e.new_object::<BhkRigidBodyCinfo>();
            let (quality, _expected) = [
                (0xffu8, 0x0104_8858u32),
                (0, 0x010c_6084),
                (1, 0x010c_6078),
                (2, 0x0102_9400),
                (3, 0),
                (4, 0x0109_25bc),
                (5, 0x010c_606c),
                (6, 0x010c_6064),
                (7, 0x010c_605c),
                (8, 0),
            ][0];
            e.mem.set_u8(cinfo.addr() + 0xd7, quality);
            args![cinfo].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_rigid_body_fix() {
        Diff::new(entry!(
            0x00c8_f080,
            query_ops::bhkrigidbody::bhk_rigid_body_fix(Ptr<BhkRigidBody>)
        ))
        .goes_by_address(&[0x00c8_7a40, 0x00cc_81c0, 0x00c8_ef80])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            install_reference_counting(e);
            let (body, hk) = rigid_body(e, &[]);
            let old = constraint(e);
            let stranger = other(e);
            set_items(e, body, &[old, stranger]);
            let replacement = constraint(e);
            let world = e.mem.alloc(0x400);
            e.mem.set_u32(world + 0x350, 7);
            e.register_double(WORLD_OBJECT_GET_WORLD, move |_, _| ret(world));
            e.register_double(FIX_CONSTRAINT, move |_, _| ret(replacement));
            e.set_global(FIXED_CONSTRAINT_STRENGTH, 0.3f32);
            let scope = e.tls() + SCOPE_WORD;
            e.mem.set_u32(scope, 0x55);
            let (filter, _strength) = [
                (0x1108u32, 0.3f32),
                (0x151d, 0.3),
                (0x161d, 0.3),
                (0x1708, 1.0),
                (0x1103, 1.0),
                (0x0008, 1.0),
            ][0];
            e.mem.set_u32(hk + 0x2c, filter);
            e.set(body, BhkRigidBody::iFlags, 0);

            args![body].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkragdollpenetrationutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::query_ops;
    use engine_typed::havok::query_ops::layouts::{BhkRagdollPenetrationUtil, ConstrainedSystem};
    const ARRAY_GROW: u32 = 0x00c9_0940;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const HEAP_FREE: u32 = 0x00aa_4060;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const SYSTEM_ARRAY_VTABLE: u32 = 0x010c_7310;

    fn util_with_systems_at(
        e: &mut Engine,
        util: Ptr<BhkRagdollPenetrationUtil>,
    ) -> (Ptr<BhkRagdollPenetrationUtil>, Vec<u32>, u32) {
        install_heap(e);
        e.register(0x0900_0800, |_, _| Ret::default());
        e.put_vtable(SYSTEM_ARRAY_VTABLE, &[0, 0, 0x0900_0800]);
        e.mem.set_u32(util.addr() + 4, SYSTEM_ARRAY_VTABLE);
        let buffer = e.mem.alloc(8);
        let mut systems = vec![];
        for i in 0..2 {
            let system = e.new_object::<ConstrainedSystem>();
            e.set(
                system,
                ConstrainedSystem::penetratedBonesCapacity,
                0x8000_0000,
            );
            e.mem.set_u32(buffer + 4 * i, system.addr());
            systems.push(system.addr());
        }
        e.set(
            util,
            BhkRagdollPenetrationUtil::pActiveSystems,
            Ptr::new(buffer),
        );
        e.set(util, BhkRagdollPenetrationUtil::iActiveSystemsSize, 2);
        e.set(util, BhkRagdollPenetrationUtil::iActiveSystemsReserved, 2);
        e.set(util, BhkRagdollPenetrationUtil::timerLimit, 77);
        e.register(HEAP_FREE, |_, _| Ret::default());
        (util, systems, buffer)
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
    #[test]
    fn bhk_ragdoll_penetration_util_scalar_deleting_destructor() {
        Diff::new(entry!(0x00ca_2aa0, query_ops::bhkragdollpenetrationutil::bhk_ragdoll_penetration_util_scalar_deleting_destructor(Ptr<BhkRagdollPenetrationUtil>, u8) -> Ptr<BhkRagdollPenetrationUtil>)).goes_by_address(&[0x00ca_2140]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let (flags, _freed) = [(0u8, false), (1u8, true)][0];

        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

            let block = e.mem.alloc(0x80);
            let object = Ptr::<BhkRagdollPenetrationUtil>::new(block + 8);
            e.mem.set_u8(object.addr() - 1, 8);
            let _ = util_with_systems_at(e, object);

args![object, flags].to_vec()
}).run().assert_same();
    }
}

mod hkstring {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{query_ops, HAVOK};
    const CRT_STRCHR: u32 = 0x00ec_7690;
    const CRT_STRNCMP: u32 = 0x00ec_8a19;
    const CRT_STRNCPY: u32 = 0x00ec_c7b0;
    const CRT_STRSTR: u32 = 0x00ec_7750;
    const CRT_STRTOUL: u32 = 0x00ec_8d33;
    #[test]
    fn hk_string_str_ncpy() {
        Diff::new(
            entry!(0x00cb_10b0, query_ops::hkstring::hk_string_str_ncpy(Ptr, Ptr, u32) -> Ptr),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            for address in [
                CRT_STRNCMP,
                CRT_STRSTR,
                CRT_STRCHR,
                CRT_STRTOUL,
                CRT_STRNCPY,
            ] {
                e.register(address, |_, a| Ret {
                    eax: a.iter().fold(0x1000, |sum, word| sum + word),
                    ..Ret::default()
                });
            }

            args![1u32, 2u32, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_string_atoi() {
        Diff::new(entry!(0x00cb_10f0, query_ops::hkstring::hk_string_atoi(Ptr, i32) -> i32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                for address in [
                    CRT_STRNCMP,
                    CRT_STRSTR,
                    CRT_STRCHR,
                    CRT_STRTOUL,
                    CRT_STRNCPY,
                ] {
                    e.register(address, |_, a| Ret {
                        eax: a.iter().fold(0x1000, |sum, word| sum + word),
                        ..Ret::default()
                    });
                }

                args![0x50u32, 16i32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_string_str_str() {
        Diff::new(entry!(0x00cb_1130, query_ops::hkstring::hk_string_str_str(Ptr, Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                for address in [
                    CRT_STRNCMP,
                    CRT_STRSTR,
                    CRT_STRCHR,
                    CRT_STRTOUL,
                    CRT_STRNCPY,
                ] {
                    e.register(address, |_, a| Ret {
                        eax: a.iter().fold(0x1000, |sum, word| sum + word),
                        ..Ret::default()
                    });
                }

                args![1u32, 2u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_string_str_chr() {
        Diff::new(entry!(0x00cb_1140, query_ops::hkstring::hk_string_str_chr(Ptr, i32) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                for address in [
                    CRT_STRNCMP,
                    CRT_STRSTR,
                    CRT_STRCHR,
                    CRT_STRTOUL,
                    CRT_STRNCPY,
                ] {
                    e.register(address, |_, a| Ret {
                        eax: a.iter().fold(0x1000, |sum, word| sum + word),
                        ..Ret::default()
                    });
                }

                args![1u32, 0x2fu32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkquaternion {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::query_ops;
    const DOUBLE_HALF: u32 = 0x0101_1588;
    const DOUBLE_ONE: u32 = 0x0101_2070;
    const FLOAT_HALF: u32 = 0x0101_6248;
    const FLOAT_MINUS_ONE: u32 = 0x0101_2054;
    const FLOAT_PI: u32 = 0x0102_b3c8;
    const FLOAT_THREE: u32 = 0x0101_7718;
    const FLOAT_ZERO: u32 = 0x0101_1d78;
    const GET_ANGLE: u32 = 0x00c7_4c20;
    const MATH_ACOS: u32 = 0x00c7_4a70;
    const REMOVE_LOWER_LIMIT: u32 = 0x010c_8760;
    const REMOVE_UPPER_LIMIT: u32 = 0x0101_6978;
    const SET_MUL: u32 = 0x00c6_6320;
    const SLERP_THRESHOLD: u32 = 0x010c_8758;
    const VECTOR_IDENTITY: u32 = 0x010c_71b0;
    const VECTOR_MINUS_HALF: u32 = 0x010c_71e0;
    const VECTOR_SIGN_BITS: u32 = 0x010c_4c00;
    pub(crate) type Vec4 = [f32; 4];
    pub(crate) fn load_vec(e: &Engine, address: u32) -> Vec4 {
        std::array::from_fn(|lane| f32::from_bits(e.mem.u32(address + 4 * lane as u32)))
    }
    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.into_iter().enumerate() {
            e.mem.set_u32(address + 4 * lane as u32, part.to_bits());
        }
    }
    fn vec_at(e: &mut Engine, lanes: Vec4) -> u32 {
        let address = e.mem.alloc(0x10);
        store_vec(e, address, lanes);
        address
    }
    #[test]
    fn hk_quaternion_decompose_rest_axis() {
        Diff::new(entry!(
            0x00cb_2ca0,
            query_ops::hkquaternion::hk_quaternion_decompose_rest_axis(Ptr, Ptr, Ptr, Ptr)
        ))
        .goes_by_address(&[0x00cb_2a50, 0x00c6_6320, 0x00c7_4c20])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (quaternion, _expected) = [
                ([0.0, 0.0, 0.6, 0.8], 1.0f32),
                ([0.0, 0.0, -0.6, 0.8], -1.0f32),
            ][0];

            e.map(0x0100_0000, 0x0020_0000);
            e.mem.set_u64(DOUBLE_ONE, 1.0f64.to_bits());
            e.mem.set_u64(DOUBLE_HALF, 0.5f64.to_bits());
            e.mem.set_u64(SLERP_THRESHOLD, 0.999f64.to_bits());
            e.mem.set_u64(REMOVE_LOWER_LIMIT, (-0.001f64).to_bits());
            e.mem.set_u64(REMOVE_UPPER_LIMIT, 0.001f64.to_bits());
            e.mem.set_f32(FLOAT_ZERO, 0.0);
            e.mem.set_f32(FLOAT_THREE, 3.0);
            e.mem.set_f32(FLOAT_HALF, 0.5);
            e.mem.set_f32(FLOAT_MINUS_ONE, -1.0);
            e.mem.set_f32(FLOAT_PI, std::f32::consts::PI);
            store_vec(e, VECTOR_MINUS_HALF, [-0.5; 4]);
            store_vec(e, VECTOR_IDENTITY, [0.0, 0.0, 0.0, 1.0]);
            for (lane, bits) in [0x8000_0000u32, 0x8000_0000, 0x8000_0000, 0]
                .into_iter()
                .enumerate()
            {
                e.mem.set_u32(VECTOR_SIGN_BITS + 4 * lane as u32, bits);
            }
            e.register(MATH_ACOS, |_, a| Ret {
                st0: f64::from(f32::from_bits(a[0])).acos(),
                ..Ret::default()
            });

            e.register(SET_MUL, |e, a| {
                let q = load_vec(e, a[2]);
                store_vec(e, a[0], q);
                Ret::default()
            });
            e.register(GET_ANGLE, |_, _| Ret {
                st0: 1.0,
                ..Ret::default()
            });
            let this = vec_at(e, quaternion);
            let axis = vec_at(e, [0.0, 0.0, 1.0, 0.0]);
            let rest = vec_at(e, [9.0; 4]);
            let angle = e.mem.alloc(4);
            args![this, axis, rest, angle].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkplimitedhingeconstraintdata {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::query_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }
    fn orthonormal_double(e: &mut Engine, log: &Log, answers: Vec<u8>) {
        let log = Rc::clone(log);
        let mut answers = answers.into_iter();
        e.register_double(IS_ORTHONORMAL, move |e, a| {
            log.borrow_mut().push((IS_ORTHONORMAL, a.to_vec()));
            e.mem.set_u8(a[1], answers.next().unwrap());
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
    }
    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;
    pub(crate) const IS_ORTHONORMAL: u32 = 0x00cb_2e70;
    pub(crate) const ORTHONORMAL_TOLERANCE: u32 = 0x0101_7d00;
    #[test]
    fn hkp_limited_hinge_constraint_data_is_valid() {
        Diff::new(entry!(0x00cb_9020, query_ops::hkplimitedhingeconstraintdata::hkp_limited_hinge_constraint_data_is_valid(Ptr, Ptr) -> Ptr)).goes_by_address(&[0x00cb_2e70]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let (answers, motor, limit, _expected, _asked) = [
            (vec![1u8, 1], 0u8, 0u8, 1u8, 2usize),
            (vec![1, 1], 1, 0, 0, 2),
            (vec![1, 1], 1, 1, 1, 2),
            (vec![1, 0], 0, 0, 0, 2),
            (vec![0, 1], 0, 0, 0, 1),
        ].into_iter().next().unwrap();

        e.map(0x0100_0000, 0x0030_0000);

            e.set_global(ORTHONORMAL_TOLERANCE, 0x3a83_126fu32);
            let log = new_log();
            orthonormal_double(e, &log, answers);
            let this = e.mem.alloc(0x100);
            e.mem.set_u8(this + 0xa2, motor);
            e.mem.set_u8(this + 0xc2, limit);
            let result = e.mem.alloc(4);
            e.mem.set_u8(result, 0x55);
args![this, result].to_vec()
}).run().assert_same();
    }
}

mod hkmemorysystem {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{query_ops, HAVOK};
    const MEMORY_SYSTEM_INSTANCE: u32 = 0x0126_8418;
    #[test]
    fn hk_memory_system_scalar_deleting_destructor() {
        Diff::new(entry!(0x00cb_c450, query_ops::hkmemorysystem::hk_memory_system_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0126_8000, 0x1000);
        e.set_global(MEMORY_SYSTEM_INSTANCE, 0x1234u32);

        let this = e.mem.alloc(8);
        e.call(0x00cb_bfe0, &args![this]);

        e.mem.set_u32(this, 0);

        e.call(0x00cb_bff0, &args![this]);


args![this, 3u32].to_vec()
}).run().assert_same();
    }
}

mod hkfreelistmemorysystem {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::query_ops;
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
    fn zeroed_system(e: &mut Engine) -> u32 {
        e.mem.alloc(0x3400)
    }
    #[test]
    fn hk_leak_detect_allocator_scalar_deleting_destructor() {
        Diff::new(entry!(0x00cd_0c50, query_ops::hkfreelistmemorysystem::hk_leak_detect_allocator_scalar_deleting_destructor(Ptr, u32) -> Ptr)).goes_by_address(&[0x00cb_f1a0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        destructor_doubles(e);
        let _system = zeroed_system(e);

        let object = e.mem.alloc(0x40);

args![object, 1u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_memory_block_server_scalar_deleting_destructor() {
        Diff::new(entry!(0x00d6_0540, query_ops::hkfreelistmemorysystem::hk_memory_block_server_scalar_deleting_destructor(Ptr, u32) -> Ptr)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        destructor_doubles(e);
        let _system = zeroed_system(e);

        let object = e.mem.alloc(0x40);




args![object, 1u32].to_vec()
}).run().assert_same();
    }
}

mod hkpphysicscontext {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::query_ops;
    const ADD_ACTION_LISTENER: u32 = 0x00c9_37a0;
    const ADD_CONSTRAINT_LISTENER: u32 = 0x00c9_37e0;
    const ADD_DELETION_LISTENER: u32 = 0x00c9_3a60;
    const ADD_ENTITY_LISTENER: u32 = 0x00c9_3820;
    const ADD_PHANTOM_LISTENER: u32 = 0x00c9_3860;
    const ANNOUNCE_OBJECT: u32 = 0x00cd_1330;
    const GET_WORLD_RECORD: u32 = 0x00c9_1c50;
    const LOCK_WORLD: u32 = 0x00c9_1180;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const OPERATOR_DELETE: u32 = 0x0040_1030;
    const RELEASE: u32 = 0x00c9_05b0;
    const REMOVE_ACTION_LISTENER: u32 = 0x00c9_1700;
    const REMOVE_CONSTRAINT_LISTENER: u32 = 0x00c9_1750;
    const REMOVE_DELETION_LISTENER: u32 = 0x00c9_1a70;
    const REMOVE_ENTITY_LISTENER: u32 = 0x00c9_17a0;
    const REMOVE_PHANTOM_LISTENER: u32 = 0x00c9_17f0;
    const RESERVE_MORE: u32 = 0x00c9_0940;
    const UNLOCK_WORLD: u32 = 0x00c9_1190;
    const VIEWER_REGISTRATIONS: [u32; 19] = [
        0x00d6_ad40,
        0x00d6_a850,
        0x00d6_a180,
        0x00d6_9a00,
        0x00d6_8e40,
        0x00d6_88d0,
        0x00d6_8800,
        0x00d6_86f0,
        0x00d6_7e10,
        0x00d6_78c0,
        0x00d6_6c90,
        0x00d6_6af0,
        0x00d6_5950,
        0x00d6_51c0,
        0x00d6_4630,
        0x00d6_3da0,
        0x00d6_3400,
        0x00d6_3000,
        0x00d6_2e60,
    ];
    const WITHDRAW_OBJECT: u32 = 0x00cd_10a0;
    const WORLD_LISTENER_TABLES: u32 = 0x00c9_29e0;
    const WORLD_RECORD_CONSTRUCTOR: u32 = 0x00c9_0b80;
    const FREE_SLOT: u32 = 0x0900_0750;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Fx {
        this: u32,

        owner: u32,
        world: u32,
        tables: u32,
        allocator: u32,
    }
    const LISTENER_ADDED: u32 = 0x0900_0710;
    const LISTENER_REMOVED: u32 = 0x0900_0720;
    const OUTSIDE: [u32; 23] = [
        OPERATOR_DELETE,
        RELEASE,
        REMOVE_ENTITY_LISTENER,
        REMOVE_PHANTOM_LISTENER,
        REMOVE_ACTION_LISTENER,
        REMOVE_CONSTRAINT_LISTENER,
        ADD_ENTITY_LISTENER,
        ADD_PHANTOM_LISTENER,
        ADD_ACTION_LISTENER,
        ADD_CONSTRAINT_LISTENER,
        REMOVE_DELETION_LISTENER,
        ADD_DELETION_LISTENER,
        LOCK_WORLD,
        UNLOCK_WORLD,
        GET_WORLD_RECORD,
        WORLD_RECORD_CONSTRUCTOR,
        ANNOUNCE_OBJECT,
        WITHDRAW_OBJECT,
        LISTENER_ADDED,
        CONTEXT_LISTENER_ADDED,
        CONTEXT_LISTENER_REMOVED,
        RECORD_DESTRUCTOR,
        FREE_SLOT,
    ];
    fn vtable_with(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x40);
        for (slot, target) in slots {
            e.mem.set_u32(table + slot, *target);
        }
        table
    }
    const CONTEXT_LISTENER_ADDED: u32 = 0x0900_0730;
    const CONTEXT_LISTENER_REMOVED: u32 = 0x0900_0731;
    const RECORD_DESTRUCTOR: u32 = 0x0900_0740;
    #[test]
    fn a_listener_is_removed_by_moving_the_last_one_into_its_place() {
        Diff::new(entry!(0x00cd_2210, query_ops::hkpphysicscontext::a_listener_is_removed_by_moving_the_last_one_into_its_place(Ptr, u32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        for address in OUTSIDE {
            e.register_double(address, |_, _| Ret::default());
        }
        for kind in 1..4 {
            e.register_double(LISTENER_ADDED + kind, |_, _| Ret::default());
        }
        for kind in 0..4 {
            e.register_double(LISTENER_REMOVED + kind, |_, _| Ret::default());
        }
        for address in VIEWER_REGISTRATIONS {
            e.register_double(address, |_, _| Ret::default());
        }
        let free_table = vtable_with(e, &[(0x10, FREE_SLOT)]);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, free_table);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(RESERVE_MORE, |e, a| {
            let (array, element_size) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let fresh = e.mem.alloc(capacity * element_size);
            let old = e.mem.u32(array);
            for word in 0..size * element_size / 4 {
                let value = e.mem.u32(old + 4 * word);
                e.mem.set_u32(fresh + 4 * word, value);
            }
            e.mem.set_u32(array, fresh);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let this = e.mem.alloc(0x100);
        let owner = e.mem.alloc(0x10);
        e.mem.set_u32(this + 0xc, owner);
        for (kind, offset) in [(0, 0x5c), (1, 0x60), (2, 0x68), (3, 0x64)] {
            let table = vtable_with(
                e,
                &[(4, LISTENER_ADDED + kind), (8, LISTENER_REMOVED + kind)],
            );
            e.mem.set_u32(this + offset, table);
        }
        let world = e.mem.alloc(0x10);
        let tables = e.mem.alloc(0x40);
        e.register_double(WORLD_LISTENER_TABLES, move |_, _| Ret {
            eax: tables,
            ..Ret::default()
        });
        let f = Fx{this,
            owner,
            world,
            tables,
            allocator,
        };
        let this = f.this;
        let (target, _expected) = [
            (10u32, vec![30, 20]),
            (20, vec![10, 30]),
            (30, vec![10, 20]),
            (99, vec![10, 20, 30]),
        ].into_iter().next().unwrap();
let items=[10u32,20,30];let data=e.mem.alloc(28);
for (index,item) in items.into_iter().enumerate(){e.mem.set_u32(data+4*index as u32,item);}
e.mem.set_u32(this+0x84,data); e.mem.set_u32(this+0x88,3);e.mem.set_u32(this+0x8c,7);
args![this, target].to_vec()
}).run().assert_same();
    }
}

mod hkaskeletonutils {
    const CONJUGATE_MASK: u32 = 0x010c_4c00;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::query_ops;
    const HALF_VECTOR: u32 = 0x010c_71d0;
    const IDENTITY_TRANSFORM: u32 = 0x0126_8700;
    const LENGTH_EPSILON: u32 = 0x0104_da4c;
    const MINUS_ONE: u32 = 0x0101_2054;
    const ONES_INTERPOLATE: u32 = 0x010e_c7f0;
    const THREE_VECTOR: u32 = 0x010c_71c0;
    const IDENTITY: Vec4 = [0.0, 0.0, 0.0, 1.0];
    fn get_transform(e: &Engine, at: u32) -> [Vec4; 3] {
        [
            load_vec(e, at),
            load_vec(e, at + 0x10),
            load_vec(e, at + 0x20),
        ]
    }
    fn install_set_mul(e: &mut Engine) {
        e.register_double(QUATERNION_SET_MUL, |e, a| {
            let left = load_vec(e, a[1]);
            store_vec(e, a[0], left);
            Ret::default()
        });
    }
    fn put_transform(e: &mut Engine, at: u32, translation: Vec4, rotation: Vec4, scale: Vec4) {
        store_vec(e, at, translation);
        store_vec(e, at + 0x10, rotation);
        store_vec(e, at + 0x20, scale);
    }
    pub(crate) const IDENTITY_QUATERNION: u32 = 0x010c_71b0;
    pub(crate) const QUATERNION_SET_MUL: u32 = 0x00c6_6320;
    pub(crate) const ROTATION_BIAS: u32 = 0x010c_71e0;
    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    pub(crate) type Vec4 = [f32; 4];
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
    pub(crate) const HALF_F32: u32 = 0x0101_6248;
    pub(crate) const ONES: u32 = 0x010c_7170;
    pub(crate) const THREE_F32: u32 = 0x0101_7718;
    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;
    #[test]
    fn hka_skeleton_utils_transform_model_pose_to_local_pose() {
        Diff::new(entry!(
            0x00cd_def0,
            query_ops::hkaskeletonutils::hka_skeleton_utils_transform_model_pose_to_local_pose(
                i32, u32, u32, u32
            )
        ))
        .goes_by_address(&[0x00cd_dd20])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            store_vec(e, ONES, [1.0; 4]);
            store_vec(e, ONES_INTERPOLATE, [1.0; 4]);
            e.mem.set_f32(MINUS_ONE, -1.0);
            e.mem.set_f32(LENGTH_EPSILON, f32::from_bits(0x3400_0000));
            store_vec(e, THREE_VECTOR, [3.0; 4]);
            store_vec(e, HALF_VECTOR, [0.5; 4]);
            store_vec(e, ROTATION_BIAS, [-0.5; 4]);
            store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(HALF_F32, 0.5);
            e.mem.set_f32(THREE_F32, 3.0);
            const SIGN_MASK: u32 = 0x010c_44d0;
            const XYZ_MASK: u32 = 0x010c_4c10;
            store_bits(e, SIGN_MASK, [0x8000_0000; 4]);
            store_bits(
                e,
                CONJUGATE_MASK,
                [0x8000_0000, 0x8000_0000, 0x8000_0000, 0],
            );
            store_bits(e, XYZ_MASK, [u32::MAX, u32::MAX, u32::MAX, 0]);

            install_set_mul(e);
            put_transform(e, IDENTITY_TRANSFORM, [0.0; 4], IDENTITY, [1.0; 4]);
            let parents = e.mem.alloc(2);
            e.mem.set_i16(parents, -1);
            let (pose, out) = (e.mem.alloc(0x30), e.mem.alloc(0x30));
            put_transform(
                e,
                pose,
                [1.0, 2.0, 3.0, 0.0],
                IDENTITY,
                [2.0, 4.0, 8.0, 0.0],
            );
            e.call(0x00cd_dcf0, &args![1i32, parents, pose, out]);

            let _result = get_transform(e, out);

            let back = e.mem.alloc(0x30);
            args![1i32, parents, pose, back].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_90_the_one_vector_function_handles_new_and_existing_modifiers {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::query_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_MODIFIER: u32 = 0x00d2_7960;
    const FIND_MODIFIER: u32 = 0x00d2_77c0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MONITOR_SLOT: u32 = 0x0126_835c;
    const ONE: u32 = 0x0101_2068;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const ALLOCATE_DOUBLE: u32 = 0x0900_0021;
    type Log = crate::Observations<(&'static str, Vec<u32>)>;
    const NOTIFY_SLOT_DOUBLE: u32 = 0x0900_0061;
    const OWNER_SLOT_DOUBLE: u32 = 0x0900_0041;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Rig {
        log: Log,
        first: u32,
        second: u32,
        owner: u32,
        stream: u32,
        block: u32,
    }
    fn vector(e: &mut Engine, words: [u32; 4]) -> u32 {
        let at = e.mem.alloc(0x10);
        for (i, word) in words.into_iter().enumerate() {
            e.mem.set_u32(at + 4 * i as u32, word);
        }
        at
    }

    #[test]
    fn the_one_vector_function_handles_new_and_existing_modifiers() {
        Diff::new(entry!(0x00cd_f960, query_ops::support_90_the_one_vector_function_handles_new_and_existing_modifiers::the_one_vector_function_handles_new_and_existing_modifiers(u32, u32, u32, Ptr))).goes_by_address(&[0x00d2_77c0,0x00c8_5750,0x00d2_7960]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let (side, _vector_at, _ones_at) = [(7u32, 0x20u32, 0x30u32), (8, 0x30, 0x20)][0];
            let owner_answer: bool = true;
let found: u32 =  0;


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let owner = e.mem.alloc(0x40);
        e.mem.set_u32(owner + 0x14, 7);
        let vtable = e.mem.alloc(0x80);
        e.mem.set_u32(vtable + 0x40, OWNER_SLOT_DOUBLE);
        e.mem.set_u32(vtable + 0x18, NOTIFY_SLOT_DOUBLE);
        let first = e.mem.alloc(0x10);
        let second = e.mem.alloc(0x10);
        e.mem.set_u32(first, vtable);
        e.mem.set_u32(second, vtable);
        let sink = Rc::clone(&log);
        let answer = if owner_answer { owner } else { 0 };
        e.register_double(OWNER_SLOT_DOUBLE, move |_, a| {
            sink.borrow_mut().push(("owner", a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
        let sink = Rc::clone(&log);
        e.register_double(NOTIFY_SLOT_DOUBLE, move |_, a| {
            sink.borrow_mut().push(("notify", a.to_vec()));
            Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(FIND_MODIFIER, move |_, a| {
            sink.borrow_mut().push(("find", a.to_vec()));
            Ret {
                eax: found,
                ..Ret::default()
            }
        });
        let sink = Rc::clone(&log);
        e.register_double(ADD_MODIFIER, move |_, a| {
            sink.borrow_mut().push(("add", a.to_vec()));
            Ret::default()
        });
        let block = e.mem.alloc(0x40);
        let allocator_vtable = e.mem.alloc(0x20);
        e.mem.set_u32(allocator_vtable + 4, ALLOCATE_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, allocator_vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(ALLOCATE_DOUBLE, move |_, a| {
            sink.borrow_mut().push(("allocate", a.to_vec()));
            Ret {
                eax: block,
                ..Ret::default()
            }
        });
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
        e.mem.set_u32(ONE, 0x3f80_0000);
        let r = Rig{log,
            first,
            second,
            owner,
            stream,
            block,
        };
            let v = vector(e, [1, 2, 3, 4]);
args![r.first, side, r.second, v].to_vec()
}).run().assert_same();
    }
}

mod support_90_length_flag_compares_with_the_epsilon {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{query_ops, HAVOK};
    const LENGTH_EPSILON: u32 = 0x0104_da4c;
    #[test]
    fn length_flag_compares_with_the_epsilon() {
        Diff::new(entry!(0x00ce_1500, query_ops::support_90_length_flag_compares_with_the_epsilon::length_flag_compares_with_the_epsilon(Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        e.mem.set_u32(LENGTH_EPSILON, 0x3400_0000);
        let vector = e.mem.alloc(0x10);
        let out = e.mem.alloc(0x10);
        let (lanes, _expected) = [
            ([1.0f32, 0.0, 0.0, 9.0], 1u8),
            ([1e-8, 0.0, 0.0, 9.0], 0),
            ([0.0, 0.0, 1.2e-7, 0.0], 1),
            ([0.0, 0.0, 0.0, 5.0], 0),
            ([f32::NAN, 0.0, 0.0, 0.0], 0),
            ([f32::INFINITY, 0.0, 0.0, 0.0], 1),
        ][0];
            for (i, value) in lanes.into_iter().enumerate() {
                e.mem.set_f32(vector + 4 * i as u32, value);
            }
            e.mem.set_u8(out, 0xee);
args![vector, out].to_vec()
}).run().assert_same();
    }
}

mod hkpconstraintinstance {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::query_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const CLONE_DATA: u32 = 0x00d8_5700;
    const CLONE_IF_CAN_HAVE_MOTORS: u32 = 0x00d8_58f0;
    const ENTER_REFERENCE_SECTION: u32 = 0x00c9_0490;
    const LEAVE_REFERENCE_SECTION: u32 = 0x00c9_04e0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const STRING_PTR_ASSIGN: u32 = 0x00cb_0c10;
    const STRING_PTR_CONSTRUCT: u32 = 0x00cb_0a60;
    fn install_allocator(e: &mut Engine, block: u32) -> Calls {
        let log: Calls = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, 0x0900_0004);
        e.mem.set_u32(vtable + 8, 0x0900_0008);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(0x0900_0004, move |_, a| {
            sink.borrow_mut().push((4, a[1..].to_vec()));
            Ret {
                eax: block,
                ..Ret::default()
            }
        });
        let sink = Rc::clone(&log);
        e.register_double(0x0900_0008, move |_, a| {
            sink.borrow_mut().push((8, a[1..].to_vec()));
            Ret::default()
        });
        log
    }
    fn instance_with_data(e: &mut Engine, second_entity: u32) -> u32 {
        let this = e.mem.alloc(0x40);
        let first_entity = e.mem.alloc(0x10);
        e.mem.set_u32(this + 0x14, first_entity);
        e.mem.set_u32(this + 0x18, second_entity);
        e.mem.set_u32(this + 0xc, 0xda7a);
        e.mem.set_u8(this + 0x1c, 6);
        e.mem.set_u32(this + 0x28, 0x7001);
        this
    }
    type Calls = crate::Observations<(u32, Vec<u32>)>;
    #[test]
    fn clone_instance() {
        Diff::new(entry!(0x00cf_3fa0, query_ops::hkpconstraintinstance::clone_instance(Ptr, u32, u32, u32) -> Ptr)).goes_by_address(&[0x00cf_2fb0,0x00c8_5750,0x00cf_3ea0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let block = e.mem.alloc(0x40);
        let log = install_allocator(e, block);
        for address in [
            STRING_PTR_CONSTRUCT,
            ENTER_REFERENCE_SECTION,
            LEAVE_REFERENCE_SECTION,
            ADD_REFERENCE,
            REMOVE_REFERENCE,
            STRING_PTR_ASSIGN,
        ] {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        for address in [CLONE_DATA, CLONE_IF_CAN_HAVE_MOTORS] {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret {
                    eax: 0x0cc0_0000 + address,
                    ..Ret::default()
                }
            });
        }
        let ( _log, _block) = (log, block);

        let world = e.mem.alloc(0x40);
        let this = instance_with_data(e, 0x5ec0);
        let first_entity = e.mem.u32(this + 0x14);
        e.mem.set_u32(first_entity + 8, world);
args![this, 0xa1u32, 0xb1u32, 0u32].to_vec()
}).run().assert_same();
    }
}

mod hkptransformshape {
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::query_ops;
    use engine_typed::havok::query_ops::layouts::HkpTransformShape;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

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

    #[test]
    fn hkp_transform_shape_scalar_deleting_destructor() {
        Diff::new(entry!(
            0x00cf_5e50,
            query_ops::hkptransformshape::hkp_transform_shape_scalar_deleting_destructor(
                Ptr<HkpTransformShape>,
                u8,
            )
                -> Ptr<
                HkpTransformShape,
            >
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (child, flags, _freed) = [
                (0x4242u32, 0xffff_fffeu32, false),
                (0, 1, true),
                (0x4242, 0x101, true),
            ][0];

            e.map(0x0126_8000, 0x1000);
            let stream = e.mem.alloc(0x100);
            e.mem.set_u32(stream + 4, stream + 0x20);
            e.mem.set_u32(stream + 0xc, stream + 0x20);
            e.mem.set_u32(PROFILE_SLOT, 2);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });

            let _removed = log_calls(e, REMOVE_REFERENCE, 0);
            let free_slot = 0x0900_0308;
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 8, free_slot);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let _freed_log = log_calls(e, free_slot, 0);
            let shape = e.mem.alloc(0x70);
            e.mem.set_u16(shape + 4, 0x70);
            e.mem.set_u32(shape + 0x14, child);
            args![shape, flags].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpsimulation {
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{query_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const INTEGRATE_INTERNAL: u32 = 0x00cf_8da0;
    type EventLog = Rc<RefCell<Vec<Vec<u32>>>>;
    fn profile_stream(e: &mut Engine) -> u32 {
        let stream = e.mem.alloc(0x40);
        e.mem.set_u32(stream + 4, stream + 0x20);
        e.mem.set_u32(stream + 0xc, stream + 0x20);
        e.set_global(PROFILE_SLOT, 3u32);
        e.register_double(TLS_GET_VALUE, move |_, _| ret(stream));
        stream
    }
    fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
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
    const SLOT_DOUBLES: u32 = 0x0900_1000;
    #[test]
    fn hkp_simulation_integrate() {
        Diff::new(entry!(0x00cf_9340, query_ops::hkpsimulation::hkp_simulation_integrate(Ptr, f32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let (stage, _flag_after) = [(0u32, 0u8), (4, 1)][0];

        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


            profile_stream(e);
            let world = e.mem.alloc(0x400);
            let this = simulation(e, world);
            let collision_input = e.mem.alloc(0x80);
            e.mem.set_u32(world + 0x78, collision_input);
            let object = e.mem.alloc(0x10);
            let object_table = 0x0900_2200;
            e.put_vtable(object_table, &[0, 0, 0, 0, 0x0900_2300]);
            e.mem.set_u32(object, object_table);
            e.mem.set_u32(world + 0x4c, object);
            let seen: EventLog = Rc::new(RefCell::new(Vec::new()));
            let slot_log = Rc::clone(&seen);
            e.register_double(0x0900_2300, move |e, a| {
                let mut entry = vec![a[0], a[1]];
                entry.extend(words_at(e, a[2], 4));
                slot_log.borrow_mut().push(entry);
                Ret::default()
            });
            let integrate_log = Rc::clone(&seen);
            e.register_double(INTEGRATE_INTERNAL, move |e, a| {
                let mut entry = vec![a[0]];
                entry.extend(words_at(e, a[1], 4));
                integrate_log.borrow_mut().push(entry);
                ret(stage)
            });
            e.mem.set_f32(this + 0x18, 1.0);
            e.mem.set_u8(this + 0x10, 1);
args![this, 0.5f32].to_vec()
}).run().assert_same();
    }
}

mod support_91_record_is_filled_from_the_stack_words {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{query_ops, HAVOK};

    #[test]
    fn record_is_filled_from_the_stack_words() {
        Diff::new(entry!(0x00cf_cba0, query_ops::support_91_record_is_filled_from_the_stack_words::record_is_filled_from_the_stack_words(Ptr, u16, Ptr, u32, u32, u32, u32, u32, u32, u32, f32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let (flag, _expected) = [(0u32, 0x1234u16), (5, 0)][0];

            let source = e.mem.alloc(0x20);
            e.mem.set_u32(source + 8, flag);
            e.mem.set_u16(source + 0x12, 0x1234);
            let this = e.mem.alloc(0x40);
            e.mem.write(this, &[0xaa; 0x40]);
args![this,
                        0x1_beefu32,
                        source,
                        0x22u32,
                        0x33u32,
                        0x44u32,
                        0x55u32,
                        0x66u32,
                        0x77u32,
                        0x88u32,
                        f32::from_bits(0x7f80_0001)].to_vec()
}).run().assert_same();
    }
}

mod support_91_the_adjusted_part_is_asked_for_its_word {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::query_ops;
    const READ_WORD_AT_88: u32 = 0x00cd_2a00;
    #[test]
    fn the_adjusted_part_is_asked_for_its_word() {
        Diff::new(entry!(0x00d0_83e0, query_ops::support_91_the_adjusted_part_is_asked_for_its_word::the_adjusted_part_is_asked_for_its_word(Ptr) -> u32)).goes_by_address(&[0x00cd_2a00]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.register_double(READ_WORD_AT_88, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x88),
            ..Ret::default()
        });
        let block = e.mem.alloc(0x200);
        let object = block + 0x50;
        let (delta, value) = [(0x20i8, 0x111u32), (-0x10, 0x222)][0];
            e.mem.set_u8(object + 0x10, delta as u8);
            let part = object.wrapping_add(delta as i32 as u32);
            e.mem.set_u32(part + 0x88, value);
args![object].to_vec()
}).run().assert_same();
    }
}

mod support_91_releases_the_items_and_the_array {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::query_ops;

    #[test]
    fn releases_the_items_and_the_array() {
        Diff::new(entry!(0x00d0_bb20, query_ops::support_91_releases_the_items_and_the_array::releases_the_items_and_the_array(Ptr))).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let (capacity, _freed) = [(0x4000_0005u32, true), (0x8000_0005, false)][0];

            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 0x10, 0x0900_0011);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(0x00c8_5750, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register(0x00c9_05b0, |_, _| Ret::default());
            e.register(0x0900_0011, |_, _| Ret::default());
            let this = e.mem.alloc(0x50);
            e.mem.set_u32(this + 0x18, 0x1111);
            e.mem.set_u32(this + 0x24, 0x2222);
            e.mem.set_u32(this + 0x28, 0x3333);
            e.mem.set_u32(this + 0x38, 0x7000);
            e.mem.set_u32(this + 0x3c, 9);
            e.mem.set_u32(this + 0x40, capacity);

args![this].to_vec()
}).run().assert_same();
    }
}

mod hkpspheremotion {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{query_ops, HAVOK};
    const ANGULAR_VELOCITY: u32 = 0xe0;
    const CENTRE_OF_MASS: u32 = 0x60;
    const INERTIA_FLOOR: u32 = 0x010c_9300;
    const INERTIA_FLOOR_REPLACEMENT: u32 = 0x0104_da4c;
    const INVERSE_INERTIA: u32 = 0xc0;
    const LINEAR_VELOCITY: u32 = 0xd0;
    fn diagonal_input(e: &mut Engine, values: [f32; 3]) -> u32 {
        let at = e.mem.alloc(0x30);
        for (lane, value) in values.into_iter().enumerate() {
            e.mem.set_f32(at + 0x14 * lane as u32, value);
        }
        at
    }
    fn plain_motion(e: &mut Engine, inverse: Vec4) -> u32 {
        motion(e, inverse, [0.0; 4], [0.0; 4], [0.0; 4])
    }
    fn motion(e: &mut Engine, inverse: Vec4, centre: Vec4, linear: Vec4, angular: Vec4) -> u32 {
        let this = e.mem.alloc(0x100);
        store_vec(e, this + INVERSE_INERTIA, inverse);
        store_vec(e, this + CENTRE_OF_MASS, centre);
        store_vec(e, this + LINEAR_VELOCITY, linear);
        store_vec(e, this + ANGULAR_VELOCITY, angular);
        this
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    #[test]
    fn hkp_sphere_motion_set_inertia_inv_local() {
        Diff::new(entry!(
            0x00d1_e320,
            query_ops::hkpspheremotion::hkp_sphere_motion_set_inertia_inv_local(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(INERTIA_FLOOR, f64::from(f32::EPSILON));
            e.set_global(INERTIA_FLOOR_REPLACEMENT, f32::EPSILON);

            let this = plain_motion(e, [9.0; 4]);
            let (values, _smallest) = [
                ([3.0, 1.0, 2.0], 1.0f32),
                ([1.0, 3.0, 2.0], 1.0),
                ([5.0, 6.0, 0.5], 0.5),
            ][0];
            let inertia = diagonal_input(e, values);
            args![this, inertia].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpconstraintatom {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{query_ops, HAVOK};

    #[test]
    fn hkp_modifier_constraint_atom_add_modifier_data_to_constraint_info() {
        Diff::new(entry!(0x00d2_2090, query_ops::hkpconstraintatom::hkp_modifier_constraint_atom_add_modifier_data_to_constraint_info(Ptr, Ptr, Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let info = e.mem.alloc(0x10);
        let flags = e.mem.alloc(4);
        let atom = e.mem.alloc(0x20);
        let (kind, _add, _flag) = [
            (0x17u16, 0u32, 8u8),
            (0x18, 0x50, 1),
            (0x19, 0, 0x10),
            (0x1a, 0x50, 4),
            (0x1c, 0xd0, 2),
        ][0];
            e.mem.set_u32(info + 4, 7);
            e.mem.set_u8(flags, 0x40);
            e.mem.set_u16(atom, kind);
args![atom, info, flags].to_vec()
}).run().assert_same();
    }
}

mod support_92_builds_the_height_field_constants {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::query_ops;
    const HEIGHT_HALF_DOUBLE: u32 = 0x0101_1588;
    const HEIGHT_MINUS_ONE_SINGLE: u32 = 0x0101_2054;
    const HEIGHT_ZERO_SINGLE: u32 = 0x0101_1d78;
    #[test]
    fn builds_the_height_field_constants() {
        Diff::new(entry!(0x00d2_48a0, query_ops::support_92_builds_the_height_field_constants::builds_the_height_field_constants(Ptr, Ptr, u8) -> Ptr)).goes_by_address(&[0x00d9_7440]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let (q, p, _minus_one) = [(1.0f32, 3.0f32, false), (3.0, 1.0, true)][0];

            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_u32(HEIGHT_ZERO_SINGLE, 0);
            e.mem.set_u32(HEIGHT_MINUS_ONE_SINGLE, 0xbf80_0000);
            e.mem.set_f64(HEIGHT_HALF_DOUBLE, 0.5);
            e.register(0x00d9_7440, |_, _| Ret {
                st0: 0.5,
                ..Ret::default()
            });
            let info = e.mem.alloc(0x30);
            for (lane, value) in [2.0f32, 4.0, 8.0, 16.0].into_iter().enumerate() {
                e.mem.set_f32(info + lane as u32 * 4, value);
            }
            e.mem.set_i32(info + 0x10, 5);
            e.mem.set_i32(info + 0x14, 4);
            e.mem.set_f32(info + 0x18, q);
            e.mem.set_f32(info + 0x1c, p);
            e.mem.set_u8(info + 0x20, 0x9b);
            let this = e.mem.alloc(0x60);
args![this, info, 0x5au32].to_vec()
}).run().assert_same();
    }
}

mod hkpsampledheightfieldshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{query_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const FREE: u32 = 0x0040_1030;
    #[test]
    fn nearest_hit_collector_scalar_deleting_destructor() {
        Diff::new(entry!(0x00d2_6210, query_ops::hkpsampledheightfieldshape::nearest_hit_collector_scalar_deleting_destructor(Ptr, u8) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let (flags, _freed) = [
            (0u32, 0usize),
            (1, 1),
            (2, 0),
            (3, 1),
            (0xffff_ff01, 1),
            (0x100, 0),
        ][0];

        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

            let seen = Rc::new(RefCell::new(Vec::new()));
            let log = Rc::clone(&seen);
            e.register_double(FREE, move |_, a| {
                log.borrow_mut().push(a.to_vec());
                Ret::default()
            });
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this, 0x1111);
args![this, flags].to_vec()
}).run().assert_same();
    }
}

mod support_92_releases_and_frees_the_array {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::query_ops;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const RELEASE_HELD: u32 = 0x00c9_05b0;
    fn install_router(e: &mut Engine) -> u32 {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x10, 0x0900_0051);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(0x0900_0051, |_, _| Ret::default());
        allocator
    }
    #[test]
    fn releases_and_frees_the_array() {
        Diff::new(entry!(
            0x00d2_6760,
            query_ops::support_92_releases_and_frees_the_array::releases_and_frees_the_array(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (capacity, _freed) = [(0x4000_0005u32, true), (0x8000_0005, false)][0];

            let _allocator = install_router(e);
            e.register(RELEASE_HELD, |_, _| Ret::default());
            let this = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0x18, 0x1111);
            e.mem.set_u32(this + 0x24, 0x7000);
            e.mem.set_u32(this + 0x28, 9);
            e.mem.set_u32(this + 0x2c, capacity);

            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkstdiostreamwriter {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::query_ops::layouts::HkStdioStreamWriter;
    use engine_typed::havok::{query_ops, HAVOK};
    const CRT_FSEEK: u32 = 0x00ec_b65a;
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
    const CRT_IOB_FUNC: u32 = 0x00ec_df44;
    #[test]
    fn hk_stdio_stream_writer_seek() {
        Diff::new(entry!(
            0x00d2_bf00,
            query_ops::hkstdiostreamwriter::hk_stdio_stream_writer_seek(
                Ptr<HkStdioStreamWriter>,
                i32,
                i32,
            ) -> u32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = writer(e, 0x7000, true);
            let (result, _expected) = [(0u32, 0u32), (0xffff_ffff, 1), (5, 1)][0];
            answer(e, CRT_FSEEK, result);

            args![this, -4i32, 2i32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn standard_stream_constructor_picks_the_table_entry_by_which() {
        Diff::new(entry!(0x00d2_bf30, query_ops::hkstdiostreamwriter::standard_stream_constructor_picks_the_table_entry_by_which(Ptr<HkStdioStreamWriter>, i32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{




        answer(e, CRT_IOB_FUNC, 0x9000);
        let (which, _file) = [(2i32, 0x9040u32), (1, 0x9020), (0, 0x9020), (3, 0x9020)][0];
            let this = e.mem.alloc(0x10);
            e.mem.set_u8(this + 0xc, 1);
args![this, which].to_vec()
}).run().assert_same();
    }
}

mod hkmemutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{query_ops, HAVOK};

    #[test]
    fn backward_copy_overlaps_correctly_at_every_unit_size() {
        Diff::new(entry!(
            0x00d2_cb70,
            query_ops::hkmemutil::backward_copy_overlaps_correctly_at_every_unit_size(
                u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (shift, bytes) = [(8u32, 16u32), (4, 12), (2, 6), (1, 5), (8, 7), (8, 0)][0];

            let block = e.mem.alloc(64);
            for i in 0..64 {
                e.mem.set_u8(block + i, i as u8);
            }

            let base = (block + 7) & !7;
            let _original: Vec<u8> = (0..bytes).map(|i| e.mem.u8(base + i)).collect();
            args![base + shift, base, bytes].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkcpujobthreadpool {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::query_ops;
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
    fn report_processors(e: &mut Engine, processors: u32) {
        e.register_double(API_GET_SYSTEM_INFO, move |e, a| {
            e.mem.set_u32(a[0] + 0x14, processors);
            Ret::default()
        });
    }
    const POOL_BYTES: u32 = 0x150;
    #[test]
    fn add_thread_sets_up_the_next_record_and_raises_the_count() {
        Diff::new(entry!(0x00d2_d240, query_ops::hkcpujobthreadpool::add_thread_sets_up_the_next_record_and_raises_the_count(Ptr) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let (processors, _ideal) = [(3u32, 0u32), (2, 1)][0];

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


            report_processors(e, processors);
            e.register(THREAD_CREATE, |_, _| 1u32.into_ret());
            let pool = pool_with(e, 2);
            e.mem.set_u32(pool + 0x140, 0x4444);
            e.mem.set_u32(pool + 0x144, 0x2222);
            let r = pool + 8 + 0x60;
            e.mem.set_u8(r + 0x20, 9);
            e.mem.set_u8(r + 0x21, 9);
            e.mem.set_u32(r + 0x28, 5);
            e.mem.set_u32(r + 0x2c, 5);
args![pool].to_vec()
}).run().assert_same();
    }
}

mod hkpspheretriangleagent {
    const ZERO_F32: u32 = 0x0101_1d78;
    const THREE_F32: u32 = 0x0101_7718;
    const HALF_F32: u32 = 0x0101_6248;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{query_ops, HAVOK};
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
    fn hkp_sphere_triangle_agent_cleanup() {
        Diff::new(entry!(
            0x00d3_d200,
            query_ops::hkpspheretriangleagent::hkp_sphere_triangle_agent_cleanup(Ptr, u32)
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

mod hkpspheresphereagent {
    const ZERO_F32: u32 = 0x0101_1d78;
    const THREE_F32: u32 = 0x0101_7718;
    const HALF_F32: u32 = 0x0101_6248;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{query_ops, HAVOK};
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
    fn hkp_sphere_sphere_agent_cleanup() {
        Diff::new(entry!(
            0x00d3_f660,
            query_ops::hkpspheresphereagent::hkp_sphere_sphere_agent_cleanup(Ptr, u32)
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

mod hkserializeutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::query_ops;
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
    const DEPRECATED_LOADER_SINGLETON: u32 = 0x0126_9b74;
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
    const PATCH_MANAGER_SINGLETON: u32 = 0x0126_9b70;
    const PLATFORM_LAYOUT_RULES: u32 = 0x011b_7b88;
    const RECOMPUTE_PATCH_DEPENDENCIES: u32 = 0x00db_8670;
    const REGISTRIES_SINGLETON: u32 = 0x0126_8b08;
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
    const TAGFILE_WRITER_SAVE_SLOT: u32 = TAGFILE_WRITER_VTABLE + 0xc;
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
    const TAGFILE_WRITER_VTABLE: u32 = 0x010c_f9c8;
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
    const SAVE_DOUBLE: u32 = 0x0a50_0000;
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
    fn answer(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    fn clear_word(e: &mut Engine, a: &[u32]) -> Ret {
        e.mem.set_u32(a[0], 0);
        answer(a[0])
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
    fn next_frame(e: &mut Engine, size: u32) -> u32 {
        e.next_stack_local(size)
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
    const ALLOCATOR_FREE: u32 = 0x0a60_0010;
    const CLASS_REGISTRY_LOOKUP: u32 = 0x0a40_0010;
    const DEPRECATED_SLOTS: u32 = 0x0a30_0000;
    type Frees = Rc<RefCell<Vec<[u32; 2]>>>;
    const REGISTRIES_SLOTS: u32 = 0x0a20_0000;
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
    #[test]
    fn hk_serialize_util_detect_format() {
        Diff::new(entry!(
            0x00d4_8af0,
            query_ops::hkserializeutil::hk_serialize_util_detect_format(u32, u32)
        ))
        .goes_by_address(&[0x00d2_cab0, 0x00cb_1280, 0x00cb_1130])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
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
            install_router(e);
            let current = text(e, "Havok-7.1.0-r1");
            e.register_double(CURRENT_VERSION, move |_, _| answer(current));
            e.mem.set_u32(TAGFILE_WRITER_SAVE_SLOT, SAVE_DOUBLE);
            e.register(SAVE_DOUBLE, |_, _| answer(0));
            e.register(WORLD_GET_CONTENTS, |_, a| answer(a[1]));

            let _frame = next_frame(e, 8);
            e.call(0x00d4_8560, &args![0x10u32, 0x20u32, 0x30u32]);

            let _frame = next_frame(e, 0x54);
            e.call(
                0x00d4_85a0,
                &args![0x1111u32, 0x2222u32, 0x3333u32, 0x4444u32, 0x5555u32],
            );

            let source = stream(e, &[0u8; 8], true, true);
            let result = e.mem.alloc(12);
            let _frame = next_frame(e, 0x164);
            args![source, result].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_93_frees_both_arrays {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::query_ops;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    #[test]
    fn frees_both_arrays() {
        Diff::new(entry!(
            0x00d4_bd60,
            query_ops::support_93_frees_both_arrays::frees_both_arrays(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (capacities, _freed) = [
                ((0x4000_0004u32, 0x4000_0002u32), true),
                ((0x8000_0004, 0x8000_0002), false),
            ][0];

            let vtable = e.mem.alloc(0x40);
            e.mem.set_u32(vtable + 0x10, 0x0900_0101);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register(0x0900_0101, |_, _| Ret::default());
            let this = e.mem.alloc(0x60);
            e.mem.set_u32(this + 0x34, 0x7000);
            e.mem.set_u32(this + 0x38, 5);
            e.mem.set_u32(this + 0x3c, capacities.1);
            e.mem.set_u32(this + 0x40, 0x8000);
            e.mem.set_u32(this + 0x44, 9);
            e.mem.set_u32(this + 0x48, capacities.0);

            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpballandsocketconstraintdata {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{query_ops, HAVOK};
    const UNLIMITED_IMPULSE: u32 = 0x0104_e138;
    #[test]
    fn hkp_ball_and_socket_constraint_data_get_runtime_info() {
        Diff::new(entry!(0x00d5_4230, query_ops::hkpballandsocketconstraintdata::hkp_ball_and_socket_constraint_data_get_runtime_info(Ptr, u8, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);


        e.mem.set_f64(UNLIMITED_IMPULSE, f64::from(f32::MAX));
        let data = e.mem.alloc(0x50);
        let info = e.mem.alloc(8);
        let _words = |e: &Engine| (e.mem.u32(info), e.mem.u32(info + 4));
        let (impulse, flag, _expected) = [
            (f32::MAX, 0u8, (0, 0)),
            (f32::MAX, 1, (0x18, 3)),
            (f32::MAX, 0x80, (0x18, 3)),
            (10.0, 0, (0x18, 3)),
            (f32::NAN, 0, (0x18, 3)),
        ][0];
            e.mem.set_f32(data + 0x44, impulse);
            e.mem.set_u32(info, 0xdead);
            e.mem.set_u32(info + 4, 0xbeef);
args![data, u32::from(flag), info].to_vec()
}).run().assert_same();
    }
}

mod bhkheightfieldshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::query_ops;
    use std::cell::Cell;
    use std::rc::Rc;
    const CLASS_NAME_POINTER: u32 = 0x0126_8f90;
    const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
    const SCOPE_WORD: u32 = 0x2b4;
    const SHAPE_GET_VIEWER_STRINGS: u32 = 0x00c8_51c0;
    const STRINGS_GROW: u32 = 0x0096_ad30;
    const STRINGS_SET_AT: u32 = 0x0096_ae90;
    #[test]
    fn bhk_height_field_shape_get_viewer_strings() {
        Diff::new(entry!(
            0x00d5_4ed0,
            query_ops::bhkheightfieldshape::bhk_height_field_shape_get_viewer_strings(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c8_51c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (capacity, size) = [(4u16, 2u16), (3, 3)][0];

            e.map(CLASS_NAME_POINTER, 4);
            e.set_global(CLASS_NAME_POINTER, 0x5151_0001u32);
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x66);
            e.register(SHAPE_GET_VIEWER_STRINGS, |_, _| Ret::default());
            e.register(NI_GET_VIEWER_STRING, |_, _| Ret {
                eax: 0x7777_0001,
                ..Ret::default()
            });
            e.register(STRINGS_GROW, |_, _| Ret::default());
            let stored = Rc::new(Cell::new(0u32));
            let seen = stored.clone();
            e.register_double(STRINGS_SET_AT, move |e, a| {
                seen.set(e.mem.u32(a[2]));
                Ret::default()
            });
            let this = e.mem.alloc(0x20);
            let strings = e.mem.alloc(0x10);
            e.mem.set_u16(strings + 8, capacity);
            e.mem.set_u16(strings + 0xa, size);
            e.mem.set_u16(strings + 0xe, 5);

            args![this, strings].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpextendedmeshshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::query_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ABS_MASK: u32 = 0x0101_7d10;
    const DEGENERACY_TOLERANCE: u32 = 0x011b_2e90;
    const EMPTY_BOX_FILL: u32 = 0x0104_da48;
    const HALF_FACTORS: u32 = 0x010c_71d0;
    const IDENTITY_QUATERNION: u32 = 0x010c_71b0;
    const INITIAL_HALF_EXTENTS: u32 = 0x0104_e148;
    const INITIAL_SCALING: u32 = 0x0101_2068;
    const LANE_MASK: u32 = 0x010c_4c10;
    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;
    const SIGN_MASK: u32 = 0x010c_44d0;
    const TOLERANCE: u32 = 0x0101_7d00;
    const TRIANGLE_RADIUS: u32 = 0x011b_153c;
    fn store_vec(e: &mut Engine, address: u32, vector: Vec4) {
        for (lane, value) in vector.into_iter().enumerate() {
            e.mem.set_f32(address + 4 * lane as u32, value);
        }
    }
    type Vec4 = [f32; 4];
    fn box_vertices(e: &mut Engine) -> u32 {
        let vertices = e.mem.alloc(0x30);
        for (index, vertex) in [
            [1.0, 2.0, 3.0],
            [-1.0, 5.0, 0.0],
            [4.0, -2.0, 7.0],
            [0.0, 0.0, -9.0],
        ]
        .into_iter()
        .enumerate()
        {
            for (lane, value) in vertex.into_iter().enumerate() {
                e.mem
                    .set_f32(vertices + 12 * index as u32 + 4 * lane as u32, value);
            }
        }
        vertices
    }
    fn move_double(e: &mut Engine, log: &CallLog) {
        let log = Rc::clone(log);
        e.register_double(SET_TRANSFORMED_POS, move |e, a| {
            let (out, transform, vector) = (a[0], a[1], a[2]);
            let mut words = vec![transform];
            words.extend((0..4).map(|lane| e.mem.u32(vector + 4 * lane)));
            log.borrow_mut().push((SET_TRANSFORMED_POS, words));
            for lane in 0..4 {
                let moved = e.mem.f32(vector + 4 * lane) + e.mem.f32(transform + 0x30 + 4 * lane);
                e.mem.set_f32(out + 4 * lane, moved);
            }
            Ret::default()
        });
    }
    fn new_log() -> CallLog {
        Rc::new(RefCell::new(Vec::new()))
    }
    fn put_index(e: &mut Engine, address: u32, width: u32, value: u32) {
        match width {
            1 => e.mem.set_u8(address, value as u8),
            2 => e.mem.set_u16(address, value as u16),
            _ => e.mem.set_u32(address, value),
        }
    }

    type CallLog = crate::Observations<(u32, Vec<u32>)>;

    const ARRAY_UTIL_RESERVE: u32 = 0x00c9_08c0;
    const MATRIX_IS_APPROXIMATELY_EQUAL: u32 = 0x00cd_4e00;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const QUATERNION_SET: u32 = 0x00cb_26e0;
    const REFERENCED_OBJECT_ADD: u32 = 0x00c9_0510;
    const REFERENCED_OBJECT_RELEASE: u32 = 0x00c9_05b0;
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
    const FREE_DOUBLE: u32 = 0x0900_0510;
    const SIZED_ALLOC_DOUBLE: u32 = 0x0900_0500;
    #[test]
    fn boxes_the_triangles_of_every_index_width() {
        Diff::new(entry!(
            0x00d5_5680,
            query_ops::hkpextendedmeshshape::boxes_the_triangles_of_every_index_width(
                u32, u32, u32
            )
        ))
        .goes_by_address(&[0x00c7_f640])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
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
            move_double(e, &log);
            let vertices = box_vertices(e);
            let scale = e.mem.alloc(0x10);
            store_vec(e, scale, [2.0, 1.0, 1.0, 1.0]);
            let aabb = e.mem.alloc(0x20);
            let subpart = e.mem.alloc(0x60);
            e.mem.set_u32(subpart + 0x14, 2);
            e.mem.set_u32(subpart + 0x18, vertices);
            e.mem.set_u32(subpart + 0x1c, 12);
            let (kind, width) = [(1u8, 1u32), (2, 2), (3, 4)][0];
            let indices = e.mem.alloc(0x20);
            for (slot, value) in [0u32, 1, 2, 1, 2, 3].into_iter().enumerate() {
                put_index(e, indices + width * slot as u32, width, value);
            }
            e.mem.set_u32(subpart + 0x40, indices);
            e.mem.set_u32(subpart + 0x44, 3 * width);
            e.mem.set_u8(subpart + 0x48, kind);
            log.borrow_mut().clear();
            args![subpart, scale, aabb].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn shapes_subpart_construct() {
        Diff::new(entry!(0x00d5_6660, query_ops::hkpextendedmeshshape::shapes_subpart_construct(Ptr, u32, i32, u32) -> Ptr)).goes_by_address(&[0x00cb_26e0,0x00c8_5750,0x00c9_08c0,0x00cd_4e00]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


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
        record(e, &log, QUATERNION_SET, 0);
        record(e, &log, REFERENCED_OBJECT_ADD, 0);
        record(e, &log, REFERENCED_OBJECT_RELEASE, 0);
        let child = e.mem.alloc(0x10);
        let shapes = shape_list(e, &[child]);
        let transform = e.mem.alloc(0x40);
        store_vec(e, transform + 0x30, [0.0, 0.0, 2.0, 5.0]);
        let (is_identity, _expected) = [(1u8, 0x3f00_0001u32), (0, 0x3f00_0003)][0];
            e.register_double(MATRIX_IS_APPROXIMATELY_EQUAL, move |e, a| {



                e.mem.set_u8(a[1], is_identity);
                Ret {
                    eax: a[1],
                    ..Ret::default()
                }
            });
            let this = e.mem.alloc(0x40);
args![this, shapes, 1i32, transform].to_vec()
}).run().assert_same();
    }
}

mod hkptrisampledheightfieldbvtreeshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::query_ops;
    use engine_typed::havok::query_ops::layouts::HkpTriSampledHeightFieldBvTreeShape;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const FREE_SLOT: u32 = 0x0900_0208;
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
    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;
    #[test]
    fn hkp_tri_sampled_height_field_bv_tree_shape_scalar_deleting_destructor() {
        Diff::new(entry!(0x00d5_e070, query_ops::hkptrisampledheightfieldbvtreeshape::hkp_tri_sampled_height_field_bv_tree_shape_scalar_deleting_destructor(Ptr<HkpTriSampledHeightFieldBvTreeShape>, u8) -> Ptr<HkpTriSampledHeightFieldBvTreeShape>)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let (collection, flags, _freed) = [
            (0x4242u32, 0xfeu8, false),
            (0, 1, true),
            (0x4242, 0x03, true),
        ][0];

        e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            log_double(e, &log, REMOVE_REFERENCE, 0);
            log_double(e, &log, FREE_SLOT, 0);
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 8, FREE_SLOT);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let this = e.mem.alloc(0x30);
            e.mem.set_u16(this + 4, 0x30);
            e.mem.set_u32(this + 0x18, collection);
args![this, u32::from(flags) | 0x100].to_vec()
}).run().assert_same();
    }
}

mod hkpsimulationislandviewer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::query_ops;
    const PROCESS_FACTORY: u32 = 0x0126_9cd0;
    const REGISTER_PROCESS: u32 = 0x00dd_9380;
    #[test]
    fn register_viewer_stores_the_process_tag() {
        Diff::new(entry!(0x00d6_51e0, query_ops::hkpsimulationislandviewer::register_viewer_stores_the_process_tag() -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        e.set_global(PROCESS_FACTORY, 0x1234u32);
        e.register_double(REGISTER_PROCESS, |_, _| Ret {
            eax: 0x77,
            ..Ret::default()
        });
        e.call(0x00d651c0, &args![]);


args![].to_vec()
}).run().assert_same();
    }
}

mod hkptoicontactpointviewer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::query_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROCESS_TAG: u32 = 0x0126_9004;
    const TAG: u32 = 0x66;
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
    fn make_event(e: &mut Engine, level: u32) -> (u32, u32, u32) {
        let contact = e.mem.alloc(0x20);
        let owner = e.mem.alloc(0x20);
        let event = e.mem.alloc(0x20);
        e.mem.set_u32(event + 4, owner);
        e.mem.set_u32(event + 0x10, level);
        e.mem.set_u32(event + 0x14, contact);
        (event, contact, owner)
    }
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }
    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;
    #[test]
    fn the_event_arrow_is_drawn_only_when_the_level_is_not_above_zero() {
        Diff::new(entry!(0x00d6_8670, query_ops::hkptoicontactpointviewer::the_event_arrow_is_drawn_only_when_the_level_is_not_above_zero(Ptr, Ptr))).goes_by_address(&[0x00d6_83b0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        log_double(e, &log, 0x00d6_83b0, 0);
        e.mem.set_u32(PROCESS_TAG, TAG);
        let this = e.mem.alloc(0x40);
        let viewer = this + 0x10;
        e.mem.set_u32(this, 0x7000);
        let (level, _drawn) = [(0u32, true), (0xffff_fffe, true), (1, false), (7, false)][0];
            log.borrow_mut().clear();
            let (event, _contact, _owner) = make_event(e, level);
args![viewer, event].to_vec()
}).run().assert_same();
    }
}

mod hkpconstraintviewer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::query_ops;
    const DRAWER_SCALE: u32 = 0x011b_6168;
    const PROCESS_FACTORY: u32 = 0x0126_9cd0;
    const PROCESS_ID: u32 = 0x0126_901c;
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const REGISTER_PROCESS: u32 = 0x00dd_9380;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    #[test]
    fn viewer_process_id() {
        Diff::new(entry!(0x00d6_9ab0, query_ops::hkpconstraintviewer::viewer_process_id() -> u32))
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                e.set_global(PROFILE_SLOT, 5u32);
                let stream = e.mem.alloc(0x10);
                let records = e.mem.alloc(12 * 16);
                e.mem.set_u32(stream + 4, records);
                e.mem.set_u32(stream + 0xc, records + 12 * 16);
                e.register_double(TLS_GET_VALUE, move |_, a| {
                    assert_eq!(a[0], 5);
                    Ret {
                        eax: stream,
                        ..Ret::default()
                    }
                });
                e.mem.set_f32(DRAWER_SCALE, 0.75);
                e.set_global(PROCESS_ID, 0x1234u32);

                e.set_global(PROCESS_FACTORY, 0xfac7u32);
                e.register(REGISTER_PROCESS, |_, _| Ret {
                    eax: 0x4242,
                    ..Ret::default()
                });
                e.call(0x00d6_9a00, &args![]);

                args![].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkppointtoplaneconstraintdata {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::query_ops;
    const IS_ORTHONORMAL: u32 = 0x00cb_2e70;
    const ORTHONORMAL_EPSILON: u32 = 0x0101_7d00;
    #[test]
    fn point_to_plane_is_valid() {
        Diff::new(entry!(0x00d8_4b70, query_ops::hkppointtoplaneconstraintdata::point_to_plane_is_valid(Ptr, u32) -> u32)).goes_by_address(&[0x00cb_2e70]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        for page in [0x0101_1000, 0x0101_7000, 0x0101_6000] {
            e.map(page, 0x1000);
        }
        e.mem.set_f32(0x0101_1d78, 0.0);
        e.mem.set_f32(0x0101_7718, 3.0);
        e.mem.set_f32(0x0101_6248, 0.5);
        e.mem.set_f32(ORTHONORMAL_EPSILON, 0.001);

        e.register_double(IS_ORTHONORMAL, |e, args| {
            let verdict = e.mem.u8(args[0] + 0x30);
            e.mem.set_u8(args[1], verdict);
            Ret {
                eax: args[1],
                ..Ret::default()
            }
        });
        let data = e.mem.alloc(0xb0);
        let valid = e.mem.alloc(4);

        let (first, second, _want) = [(1u8, 1u8, 1u8), (1, 0, 0), (0, 1, 0), (0, 0, 0)][0];
            e.mem.set_u8(data + 0x50, first);
            e.mem.set_u8(data + 0x90, second);
            e.mem.set_u8(valid, 7);
args![data, valid].to_vec()
}).run().assert_same();
    }
}

mod support_97_frees_the_buffer_unless_the_capacity_word_is_negative {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::query_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    fn recording_double(e: &mut Engine, address: u32, answer: u32) -> CallLog {
        let log: CallLog = Rc::new(RefCell::new(Vec::new()));
        let seen = Rc::clone(&log);
        e.register_double(address, move |_, a| {
            seen.borrow_mut().push(a.to_vec());
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
        log
    }
    type CallLog = Rc<RefCell<Vec<Vec<u32>>>>;
    #[test]
    fn frees_the_buffer_unless_the_capacity_word_is_negative() {
        Diff::new(entry!(0x00da_06d0, query_ops::support_97_frees_the_buffer_unless_the_capacity_word_is_negative::frees_the_buffer_unless_the_capacity_word_is_negative(Ptr))).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let (capacity, _freed) = [(0x4000_0005u32, true), (0x8000_0005, false)][0];

            let _free_log = recording_double(e, 0x7000_0010, 0);
            let allocator_table = e.mem.alloc(0x20);
            e.mem.set_u32(allocator_table + 0x10, 0x7000_0010);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, allocator_table);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            recording_double(e, 0x00c8_5750, router);
            let object = e.mem.alloc(0x60);
            e.mem.set_u32(object + 0x50, 0x6000);
            e.mem.set_u32(object + 0x54, 3);
            e.mem.set_u32(object + 0x58, capacity);
args![object].to_vec()
}).run().assert_same();
    }
}

mod support_97_two_equal_indices_make_a_triangle_degenerate {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{query_ops, HAVOK};

    #[test]
    fn two_equal_indices_make_a_triangle_degenerate() {
        Diff::new(entry!(0x00da_0ba0, query_ops::support_97_two_equal_indices_make_a_triangle_degenerate::two_equal_indices_make_a_triangle_degenerate(u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let words = e.mem.alloc(0x10);
        let out = e.mem.alloc(8);
        let (triple, _want) = [
            ([1u32, 2, 3], 0u8),
            ([1, 1, 3], 1),
            ([1, 2, 1], 1),
            ([1, 2, 2], 1),
            ([5, 5, 5], 1),
        ][0];
            for (i, word) in triple.iter().enumerate() {
                e.mem.set_u32(words + 4 * i as u32, *word);
            }
            e.mem.set_u8(out, 0xee);
args![out, words].to_vec()
}).run().assert_same();
    }
}

mod hkbsdsocket {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{query_ops, HAVOK};

    #[test]
    fn is_digit() {
        Diff::new(entry!(0x00da_2eb0, query_ops::hkbsdsocket::is_digit(u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let out = e.mem.alloc(4);
                for _code in 0x30u32..=0x39 {
                    e.mem.set_u8(out, 7);
                }
                let code = [0x2fu32, 0x3a, 0x41, 0, 0xffff_ffe0][0];
                e.mem.set_u8(out, 7);
                args![code, out].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkdataobjectnative {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::query_ops;
    use engine_typed::havok::query_ops::layouts::{
        HkDataArrayNative, HkDataClassNative, HkDataWorldNative,
    };
    const TYPE_FROM_MEMBER_TYPE: u32 = 0x00dc_1c50;
    fn answer(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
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
    fn hk_data_array_native_constructor() {
        Diff::new(entry!(
            0x00db_bb90,
            query_ops::hkdataobjectnative::hk_data_array_native_constructor(
                Ptr<HkDataArrayNative>,
                Ptr<HkDataWorldNative>,
                Ptr,
                u32,
                u32,
                u32,
                Ptr,
                u32,
            ) -> Ptr<
                HkDataArrayNative,
            >
        ))
        .goes_by_address(&[0x00dc_1c50])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let world = e.mem.alloc(0x28);
            e.register(TYPE_FROM_MEMBER_TYPE, |e, a| answer(e.mem.u32(a[2])));
            let class = e.mem.alloc(4);
            let this = e.mem.alloc(0x2c);
            let (code, _element_type) = [
                (0x30u32, 0x20u32),
                (0x11, 1),
                (0x10, 0x10),
                (0xffff_fff0, 0x10),
            ][0];
            e.mem.set_u32(class, code);
            e.mem.set_u32(this + 6, 0x1_0001);
            args![this, world, 0x7000u32, 5u32, 12u32, 0x19u32, class, 3u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_class_native_get_member_info() {
        Diff::new(entry!(
            0x00db_bfd0,
            query_ops::hkdataobjectnative::hk_data_class_native_get_member_info(
                Ptr<HkDataClassNative>,
                u32,
                u32,
            ) -> u32
        ))
        .goes_by_address(&[0x00d4_6f20, 0x00db_be80])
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

            e.mem.set_u32(out, 0);
            args![this, 2u32, out].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkbinarytagfilewriter {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::query_ops;
    use engine_typed::havok::query_ops::layouts::HkMapBase;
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
    #[test]
    fn reserve_picks_the_power_of_two_slot_count() {
        Diff::new(entry!(
            0x00db_edb0,
            query_ops::hkbinarytagfilewriter::reserve_picks_the_power_of_two_slot_count(
                Ptr<HkMapBase>,
                Ptr,
                i32,
            )
        ))
        .goes_by_address(&[0x00db_ec60])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (count, _slots) = [(0, 8u32), (4, 8), (5, 16), (8, 16), (9, 32)][0];

            e.map(0x0101_1000, 0x1000);
            e.map(0x010d_6000, 0x1000);

            let (_, blocks) = install_router(e);
            let map = new_map(e);
            args![map, blocks, count].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hknativepackfileutils {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::query_ops;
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
    fn hk_native_resource_destructor() {
        Diff::new(entry!(
            0x00dc_0f20,
            query_ops::hknativepackfileutils::hk_native_resource_destructor(Ptr)
        ))
        .goes_by_address(&[0x00dc_0de0, 0x00c8_5750])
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

            e.call(0x00dc_0ef0, &args![this]);

            e.call(0x00dc_0ef0, &args![this]);

            let loaded = unloadable(e);
            e.mem.set_u32(this + 8, loaded);
            e.mem.set_u32(this + 0x14, 0x7777);

            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkdataobjectutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::query_ops;
    use engine_typed::havok::query_ops::layouts::HkMapBase;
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
    #[test]
    fn hk_map_base_get_with_default() {
        Diff::new(entry!(
            0x00dc_36b0,
            query_ops::hkdataobjectutil::hk_map_base_get_with_default(
                Ptr<HkMapBase>,
                u32,
                u32,
                u32,
            ) -> u32
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x010d_6000, 0x1000);
            e.map(0x0126_8000, 0x1000);

            let (_, blocks) = install_router(e);
            let map = new_map(e);

            e.call(0x00dc_3600, &args![map, blocks, 0x100u32, 1u32, 11u32]);

            args![map, 0x100u32, 1u32, 0xffff_ffffu32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_small_map_inserts_looks_up_clears_and_resizes() {
        Diff::new(entry!(
            0x00dc_38f0,
            query_ops::hkdataobjectutil::the_small_map_inserts_looks_up_clears_and_resizes(
                Ptr<HkMapBase>,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x010d_6000, 0x1000);
            e.map(0x0126_8000, 0x1000);

            let (_, blocks) = install_router(e);
            let map = new_map(e);

            e.call(0x00dc_3600, &args![map, blocks, 0x100u32, 1u32, 11u32]);

            let _get = |e: &mut Engine, high: u32, default: u32| {
                e.call(0x00dc_36b0, &args![map, 0x100u32, high, default])
                    .u32()
            };

            e.call(0x00dc_3600, &args![map, blocks, 0x100u32, 1u32, 12u32]);

            for high in 2..=5u32 {
                e.call(0x00dc_3600, &args![map, blocks, 0x100u32, high, high * 10]);
            }

            for _high in 2..=5u32 {}

            let _table = e.mem.u32(map);
            args![map].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_map_base_find_key() {
        Diff::new(entry!(
            0x00dc_3920,
            query_ops::hkdataobjectutil::hk_map_base_find_key(Ptr<HkMapBase>, u32, u32) -> u32
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x010d_6000, 0x1000);
            e.map(0x0126_8000, 0x1000);

            let (_, blocks) = install_router(e);
            let map = new_map(e);
            e.call(
                0x00dc_3740,
                &args![map, blocks, 0x100u32, 1u32, 0xaau32, 0xbbu32],
            );

            let out = e.mem.alloc(8);

            e.mem.set_u32(out, 0);

            args![map, 0x100u32, 1u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_large_map_holds_two_value_words() {
        Diff::new(entry!(
            0x00dc_3980,
            query_ops::hkdataobjectutil::the_large_map_holds_two_value_words(Ptr<HkMapBase>)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x010d_6000, 0x1000);
            e.map(0x0126_8000, 0x1000);

            let (_, blocks) = install_router(e);
            let map = new_map(e);
            e.call(
                0x00dc_3740,
                &args![map, blocks, 0x100u32, 1u32, 0xaau32, 0xbbu32],
            );

            let out = e.mem.alloc(8);

            e.mem.set_u32(out, 0);

            let _slot = e.call(0x00dc_3920, &args![map, 0x100u32, 1u32]).u32();

            e.call(
                0x00dc_3740,
                &args![map, blocks, 0x100u32, 1u32, 0xccu32, 0xddu32],
            );

            for high in 2..=5u32 {
                e.call(
                    0x00dc_3740,
                    &args![map, blocks, 0x100u32, high, high, high + 1],
                );
            }

            for _high in 2..=5u32 {}

            let _table = e.mem.u32(map);
            args![map].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_large_map_resizes_by_the_requested_count() {
        Diff::new(entry!(
            0x00dc_39b0,
            query_ops::hkdataobjectutil::the_large_map_resizes_by_the_requested_count(
                Ptr<HkMapBase>,
                Ptr,
                i32,
            )
        ))
        .goes_by_address(&[0x00dc_3740])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            for (count, _slots) in [(0, 8u32), (5, 16), (9, 32)] {
                e.map(0x010d_6000, 0x1000);
                e.map(0x0126_8000, 0x1000);

                let (_, blocks) = install_router(e);
                let map = new_map(e);
                e.call(0x00dc_3bd0, &args![map, blocks, count]);
            }

            e.map(0x010d_6000, 0x1000);
            e.map(0x0126_8000, 0x1000);

            let (_, blocks) = install_router(e);
            let map = new_map(e);
            e.call(0x00dc_3740, &args![map, blocks, 0x40u32, 1u32, 7u32, 8u32]);
            let _old = e.mem.u32(map);
            args![map, blocks, 3i32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_small_map_inserts_looks_up_clears_and_resizes_ov2() {
        Diff::new(entry!(
            0x00dc_3b60,
            query_ops::hkdataobjectutil::the_small_map_inserts_looks_up_clears_and_resizes_ov2(
                Ptr<HkMapBase>,
                Ptr,
            )
        ))
        .goes_by_address(&[0x00dc_38f0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x010d_6000, 0x1000);
            e.map(0x0126_8000, 0x1000);

            let (_, blocks) = install_router(e);
            let map = new_map(e);

            e.call(0x00dc_3600, &args![map, blocks, 0x100u32, 1u32, 11u32]);

            let _get = |e: &mut Engine, high: u32, default: u32| {
                e.call(0x00dc_36b0, &args![map, 0x100u32, high, default])
                    .u32()
            };

            e.call(0x00dc_3600, &args![map, blocks, 0x100u32, 1u32, 12u32]);

            for high in 2..=5u32 {
                e.call(0x00dc_3600, &args![map, blocks, 0x100u32, high, high * 10]);
            }

            for _high in 2..=5u32 {}

            let _table = e.mem.u32(map);
            e.call(0x00dc_38f0, &args![map]);

            for _slot in 0..16 {}
            args![map, blocks].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_map_base_get() {
        Diff::new(entry!(
            0x00dc_3b90,
            query_ops::hkdataobjectutil::hk_map_base_get(Ptr<HkMapBase>, u32, u32, Ptr) -> u32
        ))
        .goes_by_address(&[0x00dc_3920])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x010d_6000, 0x1000);
            e.map(0x0126_8000, 0x1000);

            let (_, blocks) = install_router(e);
            let map = new_map(e);
            e.call(
                0x00dc_3740,
                &args![map, blocks, 0x100u32, 1u32, 0xaau32, 0xbbu32],
            );

            let out = e.mem.alloc(8);

            args![map, 0x100u32, 1u32, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_large_map_resizes_by_the_requested_count_ov2() {
        Diff::new(entry!(
            0x00dc_3bd0,
            query_ops::hkdataobjectutil::the_large_map_resizes_by_the_requested_count_ov2(
                Ptr<HkMapBase>,
                Ptr,
                i32,
            )
        ))
        .goes_by_address(&[0x00dc_39b0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (count, _slots) = [(0, 8u32), (5, 16), (9, 32)][0];

            e.map(0x010d_6000, 0x1000);
            e.map(0x0126_8000, 0x1000);

            let (_, blocks) = install_router(e);
            let map = new_map(e);
            args![map, blocks, count].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_small_map_resizes_by_the_requested_count() {
        Diff::new(entry!(
            0x00dc_3bf0,
            query_ops::hkdataobjectutil::the_small_map_resizes_by_the_requested_count(
                Ptr<HkMapBase>,
                Ptr,
                i32,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            for (count, _slots) in [(0, 8u32), (4, 8), (5, 16), (8, 16), (9, 32)] {
                e.map(0x010d_6000, 0x1000);
                e.map(0x0126_8000, 0x1000);

                let (_, blocks) = install_router(e);
                let map = new_map(e);
                e.call(0x00dc_3cc0, &args![map, blocks, count]);
            }

            e.map(0x010d_6000, 0x1000);
            e.map(0x0126_8000, 0x1000);

            let (_, blocks) = install_router(e);
            let map = new_map(e);
            args![map, blocks, 3i32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_small_map_resizes_by_the_requested_count_ov2() {
        Diff::new(entry!(
            0x00dc_3cc0,
            query_ops::hkdataobjectutil::the_small_map_resizes_by_the_requested_count_ov2(
                Ptr<HkMapBase>,
                Ptr,
                i32,
            )
        ))
        .goes_by_address(&[0x00dc_3bf0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (count, _slots) = [(0, 8u32), (4, 8), (5, 16), (8, 16), (9, 32)][0];

            e.map(0x010d_6000, 0x1000);
            e.map(0x0126_8000, 0x1000);

            let (_, blocks) = install_router(e);
            let map = new_map(e);
            args![map, blocks, count].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkbinarytagfilereader {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::query_ops;
    use std::cell::RefCell;
    use std::collections::VecDeque;
    use std::rc::Rc;
    const READ_ARRAY: u32 = 0x00dd_8fe0;
    const READ_RAW: u32 = 0x00dd_90d0;
    const SHIFT_LEFT_64: u32 = 0x00ec_7810;
    fn allshl_double(e: &mut Engine) {
        e.register(SHIFT_LEFT_64, |_, a| {
            let value = u64::from(a[0]) | (u64::from(a[1]) << 32);
            let count = a[2] as u8;
            (if count >= 0x40 { 0 } else { value << count }).into_ret()
        });
    }
    fn feed(e: &mut Engine, stream: Vec<u8>) -> Input {
        let input: Input = Rc::new(RefCell::new(stream.into_iter().collect()));
        let reads = Rc::clone(&input);
        e.register_double(READ_ARRAY, move |e, a| {
            for i in 0..a[2].wrapping_mul(a[3]) {
                let byte = reads.borrow_mut().pop_front().expect("the input is empty");
                e.mem.set_u8(a[1] + i, byte);
            }
            Ret::default()
        });
        let raw = Rc::clone(&input);
        e.register_double(READ_RAW, move |e, a| {
            for i in 0..a[2] {
                let byte = raw.borrow_mut().pop_front().expect("the input is empty");
                e.mem.set_u8(a[1] + i, byte);
            }
            Ret::default()
        });
        input
    }
    type Input = Rc<RefCell<VecDeque<u8>>>;
    #[test]
    fn read_int_32() {
        Diff::new(entry!(0x00dc_5bd0, query_ops::hkbinarytagfilereader::read_int_32(u32) -> u32))
            .goes_by_address(&[0x00dd_8fe0])
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                allshl_double(e);
                let this = e.mem.alloc(0x40);
                let _input = feed(e, vec![0b0001_0111]);
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkdataobjectdict {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::query_ops;
    use engine_typed::havok::query_ops::layouts::HkDataObjectDict;
    pub const ADD_REFERENCE: u32 = 0x00c9_0510;
    pub const ARRAY_GROW: u32 = 0x00c9_0940;
    pub const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    pub const MEM_COPY: u32 = 0x00cb_1260;
    pub const MEM_SET: u32 = 0x00ec_61c0;
    pub const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    pub const STRING_DUP: u32 = 0x00cb_1410;
    pub const STRING_FREE: u32 = 0x00cb_13c0;
    fn assign_fixture(e: &mut Engine, member_type: u32) -> u32 {
        basics(e);
        let class = class_dict(e, 0, &[(0xa0, 0, member_type)]);
        dict_object(e, class, &[])
    }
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
    fn dict_object(e: &mut Engine, class: u32, records: &[(u32, u32)]) -> u32 {
        let object = e.mem.alloc(0x1c);
        e.mem.set_u32(object + 8, 1);
        e.mem.set_u32(object + 0xc, class);
        let data = e.mem.alloc(0x10 * records.len().max(1) as u32);
        for (i, (name, value)) in records.iter().enumerate() {
            e.mem.set_u32(data + 0x10 * i as u32, *name);
            e.mem.set_u32(data + 0x10 * i as u32 + 8, *value);
        }
        e.mem.set_u32(object + 0x10, data);
        e.mem.set_u32(object + 0x14, records.len() as u32);
        e.mem.set_u32(object + 0x18, records.len().max(1) as u32);
        object
    }
    const ALLOCATE: u32 = 0x0900_e004;
    const BUFFER_FREE: u32 = 0x0900_e010;
    const FREE: u32 = 0x0900_e008;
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
    fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    fn text(e: &mut Engine, text: &str) -> u32 {
        let block = e.mem.alloc(text.len() as u32 + 1);
        for (i, byte) in text.bytes().enumerate() {
            e.mem.set_u8(block + i as u32, byte);
        }
        block
    }
    #[test]
    fn hk_data_object_dict_assign_ov7() {
        Diff::new(entry!(
            0x00dc_99c0,
            query_ops::hkdataobjectdict::hk_data_object_dict_assign_ov7(
                Ptr<HkDataObjectDict>,
                u32,
                u64,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let (member_type, _expected) = [
                (1u32, (0x1234_5678u32, 0x9abc_def0u32)),
                (2, (0x1234_5678, 0x9abc_def0)),
                (3, (0.0f32.to_bits(), 0)),
                (8, (0, 0)),
            ][0];
            let object = assign_fixture(e, member_type);
            let value = if member_type == 3 {
                5u64
            } else {
                0x9abc_def0_1234_5678
            };
            args![object, 0xa0u32, value].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpmoppraybundlevirtualmachine {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{query_ops, HAVOK};
    const ALL_BITS: u32 = 0x010c_e1c0;
    const FLOAT_16: u32 = 0x0101_e57c;
    const FLOAT_2: u32 = 0x0101_62c0;
    const FLOAT_255: u32 = 0x0102_3cd8;
    const FLOAT_4: u32 = 0x0101_e570;
    const FLOAT_510: u32 = 0x010d_7ba0;
    const FLOAT_8: u32 = 0x0102_918c;
    const INIT_FLAG: u32 = 0x0126_9cbe;
    const ONES: u32 = 0x010c_7170;
    const ONE_FLOAT: u32 = 0x0101_2068;
    const RAY_LANE_MASKS: u32 = 0x010c_92e0;
    const SCALE_DOUBLE: u32 = 0x010d_5198;
    const SIGN_BITS: u32 = 0x010c_44d0;
    fn splat(word: u32) -> Lanes {
        [word; 4]
    }
    fn st(e: &mut Engine, address: u32, v: Lanes) {
        for (lane, word) in v.iter().enumerate() {
            e.mem.set_u32(address.wrapping_add(4 * lane as u32), *word);
        }
    }
    type Lanes = [u32; 4];
    fn put(e: &mut Engine, address: u32, v: [f32; 4]) {
        for (i, x) in v.iter().enumerate() {
            e.mem.set_f32(address + 4 * i as u32, *x);
        }
    }
    #[test]
    fn ascending_count_needs_half_of_the_active_rays() {
        Diff::new(entry!(0x00dd_3120, query_ops::hkpmoppraybundlevirtualmachine::ascending_count_needs_half_of_the_active_rays(u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        for (address, value) in [
            (ONE_FLOAT, 1.0),
            (FLOAT_255, 255.0),
            (FLOAT_510, 510.0),
            (FLOAT_2, 2.0),
            (FLOAT_4, 4.0),
            (FLOAT_8, 8.0),
            (FLOAT_16, 16.0),
        ] {
            e.mem.set_f32(address, value);
        }
        e.mem.set_f64(SCALE_DOUBLE, 1.0 / 65536.0);
        st(e, ALL_BITS, splat(u32::MAX));
        st(e, ONES, splat(1.0f32.to_bits()));
        st(e, SIGN_BITS, splat(0x8000_0000));
        for (lane, bit) in [1u32, 2, 4, 8].into_iter().enumerate() {
            e.mem.set_u32(RAY_LANE_MASKS + 4 * lane as u32, bit);
        }
        e.mem.set_u8(INIT_FLAG, 1);

        let (starts, ends, mask) = (0x0100_1000, 0x0100_1010, 0x0100_1020);
        put(e, ends, [10.0; 4]);
        st(e, mask, splat(u32::MAX));
        let (values, _expected) = [
            ([1.0, 2.0, 3.0, 4.0], 0xf),
            ([20.0, 2.0, 30.0, 40.0], 0),
            ([20.0, 2.0, 3.0, 40.0], 0xf),
        ][0];
            put(e, starts, values);
args![starts, mask, ends].to_vec()
}).run().assert_same();
    }
}

mod hkfreelist {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{query_ops, HAVOK};

    #[test]
    fn the_constructor_rounds_the_element_size_to_the_alignment() {
        Diff::new(entry!(0x00dd_74b0, query_ops::hkfreelist::the_constructor_rounds_the_element_size_to_the_alignment(Ptr, u32, u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let (size, alignment, _rounded) = [
            (0u32, 4u32, 4u32),
            (3, 4, 4),
            (4, 4, 4),
            (5, 4, 8),
            (0x220, 0x80, 0x280),
        ][0];

            let list = e.mem.alloc(0x34);
            e.mem.write(list, &[0xcd; 0x34]);
args![list, size, alignment, 0x5000u32, 0x6000u32].to_vec()
}).run().assert_same();
    }
}

mod support_99_the_comparison_writes_a_byte_and_answers_its_address {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{query_ops, HAVOK};
    fn record(e: &mut Engine, bits: u32) -> u32 {
        let at = e.mem.alloc(0x10);
        e.mem.set_u32(at + 8, bits);
        at
    }
    #[test]
    fn the_comparison_writes_a_byte_and_answers_its_address() {
        Diff::new(entry!(0x00dd_cda0, query_ops::support_99_the_comparison_writes_a_byte_and_answers_its_address::the_comparison_writes_a_byte_and_answers_its_address(u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let out = e.mem.alloc(8);
        let one = record(e, 1.0f32.to_bits());
        let two = record(e, 2.0f32.to_bits());
        let nan = record(e, f32::NAN.to_bits());
        let (a, b, _expected) = [
            (one, two, 1u8),
            (two, one, 0),
            (one, one, 0),
            (one, nan, 0),
            (nan, one, 0),
        ][0];
            e.mem.set_u8(out, 9);
args![out, a, b].to_vec()
}).run().assert_same();
    }
}

mod hkgeometryprocessing {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::query_ops;
    const FREE: u32 = 0x0040_1030;
    const MEMORY_ROUTER_GETTER: u32 = 0x00c8_5750;
    #[test]
    fn hk_geometry_processing_internals_nearest_feature_policy_scalar_deleting_destructor() {
        Diff::new(entry!(0x00de_e6c0, query_ops::hkgeometryprocessing::hk_geometry_processing_internals_nearest_feature_policy_scalar_deleting_destructor(Ptr, u8) -> Ptr)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.register(FREE, |_, _| Ret::default());
        let object = e.mem.alloc(0x40);




        e.call(0x00de_e620, &args![object, 1u8]);

        let vtable = 0x4400_2000;
        e.put_vtable(vtable, &[0, 0, 0x4400_2100]);
        e.register(0x4400_2100, |_, _| Ret::default());
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER_GETTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });

args![object, 0u8].to_vec()
}).run().assert_same();
    }
}

mod hkppointtopathconstraintdata {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{query_ops, HAVOK};
    fn data_object(e: &mut Engine) -> u32 {
        e.mem.alloc(0xb0)
    }
    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;
    #[test]
    fn point_to_path_is_valid() {
        Diff::new(entry!(0x00de_e840, query_ops::hkppointtopathconstraintdata::point_to_path_is_valid(Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        for page in [0x0101_1000, 0x0101_7000, 0x0101_6000, 0x010c_4000] {
            e.map(page, 0x1000);
        }
        e.mem.set_f32(0x0101_1d78, 0.0);
        e.mem.set_f32(0x0101_7718, 3.0);
        e.mem.set_f32(0x0101_6248, 0.5);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }


        let data = data_object(e);
        let out = e.mem.alloc(8);
        let (path, orientation, _expected) = [(0u32, 1u8, 0u8), (0x77, 0, 0), (0x77, 1, 1)][0];
            e.mem.set_u32(data + 0x18, path);
            e.mem.set_u8(data + 0x20, orientation);
            e.mem.set_u8(out, 0xaa);
args![data, out].to_vec()
}).run().assert_same();
    }
}

mod hkppaircollisionfilter {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::query_ops;
    const MAP: u32 = 0x30;
    const MAP_FIND_KEY: u32 = 0x00cb_1c60;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const ALLOCATOR: u32 = 0x0030_2000;
    const ROUTER: u32 = 0x0030_1000;
    #[test]
    fn looking_up_a_pair_compares_the_index_with_the_highest_one() {
        Diff::new(entry!(0x00de_f3d0, query_ops::hkppaircollisionfilter::looking_up_a_pair_compares_the_index_with_the_highest_one(Ptr, u32, u32, u32) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(ROUTER, 0x20);
        e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
        e.register(MEMORY_ROUTER, |_, _| Ret {
            eax: ROUTER,
            ..Ret::default()
        });

        let filter = e.mem.alloc(0x60);
        let out = e.mem.alloc(4);
        e.mem.set_u32(filter + MAP + 8, 7);
        let (index, _expected) = [(7u32, 0u8), (8, 1), (0, 0), (0xffff_ffff, 0)][0];
            e.register_double(MAP_FIND_KEY, move |_, _| Ret {
                eax: index,
                ..Ret::default()
            });
            e.mem.set_u8(out, 9);

args![filter, out, 10u32, 20u32].to_vec()
}).run().assert_same();
    }
}

mod support_102_copies_the_job_and_splits_it {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{query_ops, HAVOK};
    const SPLIT_CASES_00DF7BE0: [SplitCase; 5] = [
        (0x34, 0x3c, 0x38, 0x30),
        (0x24, 0x2c, 0x28, 0x20),
        (0x30, 0x38, 0x34, 0x10),
        (0x30, 0x38, 0x34, 0x40),
        (0x20, 0x28, 0x24, 0x30),
    ];
    type SplitCase = (u32, u32, u32, u32);
    #[test]
    fn copies_the_job_and_splits_it() {
        Diff::new(entry!(0x00df_7ad0, query_ops::support_102_copies_the_job_and_splits_it::copies_the_job_and_splits_it(u32, u32, Ptr, Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let job = e.mem.alloc(0x80);
        let split = e.mem.alloc(0x80);
        for (kind, (count, total, items, _size)) in SPLIT_CASES_00DF7BE0.iter().enumerate() {
            for offset in (0..0x80u32).step_by(4) {
                e.mem.set_u32(job + offset, 0x100 + offset);
            }
            e.mem.set_u8(job, kind as u8);
            e.mem.set_u32(job + count, 3);
            e.mem.set_u32(job + total, 10);
            e.mem.set_u32(job + items, 0x1000);

            e.mem.set_u32(job + total, 3);

            e.mem.set_u32(job + total, 0xffff_fff0);

        }
        e.mem.set_u8(job, 5);
args![0u32, 0u32, job, split].to_vec()
}).run().assert_same();
    }
}

mod hkawaveletcompressedanimationclass {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{query_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;
    fn install_allocator(e: &mut Engine, log: &Log) -> u32 {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 8, ALLOCATOR_FREE_OBJECT);
        e.mem.set_u32(vtable + 0x10, ALLOCATOR_FREE);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        record(e, log, MEMORY_ROUTER, router);
        record(e, log, ALLOCATOR_FREE, 0);
        record(e, log, ALLOCATOR_FREE_OBJECT, 0);
        allocator
    }
    fn record(e: &mut Engine, log: &Log, address: u32, answer: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }
    fn track(e: &mut Engine, count: u32, capacity_word: u32) -> (u32, u32) {
        let this = e.mem.alloc(0x10);
        let data = e.mem.alloc(0x40);
        e.mem.set_u32(this + 4, data);
        e.mem.set_u32(this + 8, count);
        e.mem.set_u32(this + 0xc, capacity_word);
        (this, data)
    }
    const ALLOCATOR_FREE: u32 = 0x0900_0110;
    const ALLOCATOR_FREE_OBJECT: u32 = 0x0900_0108;
    type Log = crate::Observations<(u32, Vec<u32>)>;
    fn animation(e: &mut Engine, tracks: u32, capacity_word: u32, reference: u32) -> (u32, u32) {
        let this = e.mem.alloc(0x80);
        let data = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x1c, data);
        e.mem.set_u32(this + 0x20, tracks);
        e.mem.set_u32(this + 0x24, capacity_word);
        e.mem.set_u32(this + 0x18, reference);
        (this, data)
    }
    fn animation_with_frame(e: &mut Engine, log: &Log, answer: u32) -> (u32, u32) {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, FRAME_SLOT_C);
        e.mem.set_u32(vtable + 0x10, FRAME_SLOT_10);
        let frame = e.mem.alloc(8);
        e.mem.set_u32(frame, vtable);
        let animation = e.mem.alloc(0x80);
        e.mem.set_u32(animation + 0x18, frame);
        record(e, log, FRAME_SLOT_C, answer);
        record(e, log, FRAME_SLOT_10, answer);
        (animation, frame)
    }
    const FRAME_SLOT_10: u32 = 0x0900_0310;
    const FRAME_SLOT_C: u32 = 0x0900_030c;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    #[test]
    fn hka_annotation_track_destructor() {
        Diff::new(entry!(0x00df_b5a0, query_ops::hkawaveletcompressedanimationclass::hka_annotation_track_destructor(Ptr) -> u32)).goes_by_address(&[0x00c8_5750,0x00cb_0c00]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
         let log = Rc::new(RefCell::new(Vec::new()));
        let _allocator = install_allocator(e, &log);
        record(e, &log, STRING_PTR_DESTRUCT, 0x77);
        let (this, _data) = track(e, 2, 5);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hka_animation_get_extracted_motion_reference_frame() {
        Diff::new(entry!(0x00df_b6d0, query_ops::hkawaveletcompressedanimationclass::hka_animation_get_extracted_motion_reference_frame(Ptr, f32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
         let log = Rc::new(RefCell::new(Vec::new()));
        let (animation, _frame) = animation_with_frame(e, &log, 0x1357);
args![animation, f32::from_bits(0x7f80_0001), 0x2000u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_delta_reference_frame_is_forwarded_with_two_quieted_floats() {
        Diff::new(entry!(0x00df_b6f0, query_ops::hkawaveletcompressedanimationclass::the_delta_reference_frame_is_forwarded_with_two_quieted_floats(Ptr, f32, f32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
         let log = Rc::new(RefCell::new(Vec::new()));
        let (animation, _frame) = animation_with_frame(e, &log, 0x2468);
args![animation,
                    f32::from_bits(0xff80_0001),
                    0.25f32,
                    0x11u32,
                    0x22u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hka_animation_destructor() {
        Diff::new(entry!(
            0x00df_b720,
            query_ops::hkawaveletcompressedanimationclass::hka_animation_destructor(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00df_b5a0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            let log = Rc::new(RefCell::new(Vec::new()));
            let _allocator = install_allocator(e, &log);
            record(e, &log, STRING_PTR_DESTRUCT, 0);
            record(e, &log, REMOVE_REFERENCE, 0);
            let (this, data) = animation(e, 2, 3, 0x5555);

            e.mem.set_u32(data + 0xc, 0x8000_0000);
            e.mem.set_u32(data + 0x1c, 0x8000_0000);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hka_wavelet_compressed_animation_scalar_deleting_destructor() {
        Diff::new(entry!(0x00df_b7e0, query_ops::hkawaveletcompressedanimationclass::hka_wavelet_compressed_animation_scalar_deleting_destructor(Ptr, u8) -> Ptr)).goes_by_address(&[0x00c8_5750,0x00df_b720]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
         let log = Rc::new(RefCell::new(Vec::new()));
        let _allocator = install_allocator(e, &log);
        record(e, &log, STRING_PTR_DESTRUCT, 0);
        record(e, &log, REMOVE_REFERENCE, 0);
        let (this, _) = animation(e, 0, 0x8000_0000, 0);
        let buffer = e.mem.alloc(0x20);
        e.mem.set_u32(this + 0x64, buffer);
        e.mem.set_u32(this + 0x68, 7);
        e.mem.set_u32(this + 0x6c, 0x4000_0010);
        e.mem.set_u16(this + 4, 0x70);
args![this, 0xfeu8].to_vec()
}).run().assert_same();
    }
}

mod support_102_frees_the_buffer_unless_the_capacity_word_is_negative {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::query_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    fn recording_double(e: &mut Engine, address: u32, answer: u32) -> CallLog {
        let log: CallLog = Rc::new(RefCell::new(Vec::new()));
        let seen = Rc::clone(&log);
        e.register_double(address, move |_, a| {
            seen.borrow_mut().push(a.to_vec());
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
        log
    }
    type CallLog = Rc<RefCell<Vec<Vec<u32>>>>;
    #[test]
    fn frees_the_buffer_unless_the_capacity_word_is_negative() {
        Diff::new(entry!(0x00df_bac0, query_ops::support_102_frees_the_buffer_unless_the_capacity_word_is_negative::frees_the_buffer_unless_the_capacity_word_is_negative(Ptr))).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let (capacity, _freed) = [(0x4000_0005u32, true), (0x8000_0005, false)][0];

            let _free_log = recording_double(e, 0x7000_0010, 0);
            let allocator_table = e.mem.alloc(0x20);
            e.mem.set_u32(allocator_table + 0x10, 0x7000_0010);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, allocator_table);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            recording_double(e, 0x00c8_5750, router);
            let array = e.mem.alloc(0x10);
            e.mem.set_u32(array, 0x6000);
            e.mem.set_u32(array + 4, 3);
            e.mem.set_u32(array + 8, capacity);
args![array].to_vec()
}).run().assert_same();
    }
}

mod hkmonitorstreamanalyzerclass {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::query_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;
    const FREE_SLOT_DOUBLE: u32 = 0x0900_0011;
    #[test]
    fn hk_monitor_stream_color_table_destruct() {
        Diff::new(entry!(
            0x00df_dfe0,
            query_ops::hkmonitorstreamanalyzerclass::hk_monitor_stream_color_table_destruct(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00cb_0c00])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (capacity, _freed) = [(4u32, true), (0x8000_0004u32, false)][0];

            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = Rc::new(RefCell::new(Vec::new()));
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
            let destroy_log = Rc::clone(&log);
            e.register_double(STRING_PTR_DESTRUCT, move |_, a| {
                destroy_log.borrow_mut().extend([1, a[0]]);
                Ret::default()
            });
            let free_log = Rc::clone(&log);
            e.register_double(FREE_SLOT_DOUBLE, move |_, a| {
                free_log.borrow_mut().extend([2, a[1], a[2]]);
                Ret::default()
            });
            let table = e.mem.alloc(0x20);
            let entries = e.mem.alloc(0x20);
            e.mem.set_u32(table + 8, entries);
            e.mem.set_u32(table + 0xc, 3);
            e.mem.set_u32(table + 0x10, capacity);
            args![table].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkclassupdate {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::query_ops;
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::rc::Rc;
    const CLASS_GET_DECLARED_MEMBER: u32 = 0x00d4_6f80;
    const CLASS_GET_MEMBER: u32 = 0x00d4_6f20;
    const CLASS_GET_MEMBER_BY_NAME: u32 = 0x00d4_6fe0;
    const CLASS_GET_NAME: u32 = 0x00d4_6d40;
    const CLASS_GET_NUM_DECLARED_MEMBERS: u32 = 0x00d4_6f70;
    const CLASS_GET_PARENT_OV2: u32 = 0x00d4_6d60;
    const CLASS_RECORD_CLASS: u32 = 0x0126_ed90;
    const FIRST_STEP_CALLBACK: u32 = 0x00e0_4a60;
    const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;
    const MAP_INSERT: u32 = 0x00cb_1870;
    const MEMBER_GET_CLASS: u32 = 0x00d8_6920;
    const MEMBER_GET_STRUCT_CLASS: u32 = 0x00d8_6910;
    const MEMBER_RECORD_CLASS: u32 = 0x0126_ca58;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const NAME_CONSTRAINT_INSTANCE: u32 = 0x010d_27bc;
    const NAME_HAS_VTABLE: u32 = 0x010e_a4cc;
    const NAME_NUM_IMPLEMENTED_INTERFACES: u32 = 0x010e_5210;
    const SECOND_STEP_CALLBACK: u32 = 0x00e0_4a80;
    const STR_CMP: u32 = 0x00cb_0fa0;
    const ALLOCATOR: u32 = 0x5a5a_0000;
    const MAP: u32 = 0x0300_0000;
    type MapWords = Rc<RefCell<HashMap<(u32, u32), u32>>>;
    fn class(e: &mut Engine, name: &str, parent: u32) -> u32 {
        let c = e.mem.alloc(0x40);
        let n = text(e, name);
        e.mem.set_u32(c, n);
        e.mem.set_u32(c + 4, parent);
        c
    }
    fn describing_classes(e: &mut Engine) {
        e.map(0x0126_c000, 0x3000);
        e.map(0x010e_5000, 0x1000);
        e.map(0x010e_a000, 0x1000);
        e.map(0x010d_2000, 0x1000);
        e.mem.set_cstr(NAME_HAS_VTABLE, b"hasVtable");
        e.mem
            .set_cstr(NAME_NUM_IMPLEMENTED_INTERFACES, b"numImplementedInterfaces");
        e.mem
            .set_cstr(NAME_CONSTRAINT_INSTANCE, b"hkpConstraintInstance");
        let record = members(
            e,
            CLASS_RECORD_CLASS,
            &[("hasVtable", 0), ("numImplementedInterfaces", 0)],
        );

        e.mem.set_u16(record + 0x12, 0x2c);
        e.mem.set_u16(record + 0x18 + 0x12, 0x0c);
        let described = members(
            e,
            MEMBER_RECORD_CLASS,
            &[("a", 0), ("b", 0), ("c", 0), ("d", 0), ("offset", 0)],
        );
        e.mem.set_u16(described + 4 * 0x18 + 0x12, 0x0d);
    }
    fn members(e: &mut Engine, class: u32, list: &[(&str, u32)]) -> u32 {
        let base = e.mem.alloc(0x18 * list.len().max(1) as u32);
        for (i, (name, member_class)) in list.iter().enumerate() {
            let n = text(e, name);
            e.mem.set_u32(base + 0x18 * i as u32, n);
            e.mem.set_u32(base + 0x18 * i as u32 + 4, *member_class);
        }
        e.mem.set_u32(class + 0x18, base);
        e.mem.set_u32(class + 0x1c, list.len() as u32);
        base
    }
    fn recording_callback(e: &mut Engine, address: u32) -> crate::Observations<(u32, u32)> {
        let seen = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&seen);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a[0]));
            Ret::default()
        });
        seen
    }
    fn text(e: &mut Engine, s: &str) -> u32 {
        let a = e.mem.alloc(s.len() as u32 + 1);
        e.mem.set_cstr(a, s.as_bytes());
        a
    }
    #[test]
    fn hk_class_update_metadata_inplace() {
        Diff::new(entry!(
            0x00e0_4d30,
            query_ops::hkclassupdate::hk_class_update_metadata_inplace(u32, u32, i32)
        ))
        .goes_by_address(&[0x00e0_4bb0, 0x00e0_4cc0, 0x00e0_4af0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (version, _expected) = [
                (1, vec![FIRST_STEP_CALLBACK, SECOND_STEP_CALLBACK]),
                (2, vec![FIRST_STEP_CALLBACK, SECOND_STEP_CALLBACK]),
                (3, vec![FIRST_STEP_CALLBACK, SECOND_STEP_CALLBACK]),
                (4, vec![SECOND_STEP_CALLBACK]),
                (5, vec![]),
                (9, vec![]),
            ]
            .into_iter()
            .next()
            .unwrap();

            let words: MapWords = Rc::default();
            let reads = Rc::clone(&words);
            e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| Ret {
                eax: reads.borrow().get(&(a[0], a[1])).copied().unwrap_or(a[2]),
                ..Ret::default()
            });
            let writes = Rc::clone(&words);
            e.register_double(MAP_INSERT, move |_, a| {
                assert_eq!(a[1], ALLOCATOR, "inserted through the router's allocator");
                writes.borrow_mut().insert((a[0], a[2]), a[3]);
                Ret::default()
            });
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, ALLOCATOR);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register(STR_CMP, |e, a| {
                let first = e.mem.cstr(a[0]);
                let second = e.mem.cstr(a[1]);
                Ret {
                    eax: first.cmp(&second) as i32 as u32,
                    ..Ret::default()
                }
            });
            e.register(CLASS_GET_NAME, |e, a| Ret {
                eax: e.mem.u32(a[0]),
                ..Ret::default()
            });
            e.register(CLASS_GET_PARENT_OV2, |e, a| Ret {
                eax: e.mem.u32(a[0] + 4),
                ..Ret::default()
            });
            e.register(CLASS_GET_NUM_DECLARED_MEMBERS, |e, a| Ret {
                eax: e.mem.u32(a[0] + 0x1c),
                ..Ret::default()
            });
            for address in [CLASS_GET_DECLARED_MEMBER, CLASS_GET_MEMBER] {
                e.register(address, |e, a| Ret {
                    eax: e.mem.u32(a[0] + 0x18) + a[1] * 0x18,
                    ..Ret::default()
                });
            }
            e.register(CLASS_GET_MEMBER_BY_NAME, |e, a| {
                let wanted = e.mem.cstr(a[1]);
                let members = e.mem.u32(a[0] + 0x18);
                let count = e.mem.u32(a[0] + 0x1c);
                let found = (0..count)
                    .map(|i| members + 0x18 * i)
                    .find(|&m| e.mem.cstr(e.mem.u32(m)) == wanted);
                Ret {
                    eax: found.unwrap_or(0),
                    ..Ret::default()
                }
            });
            e.register(MEMBER_GET_CLASS, |e, a| Ret {
                eax: e.mem.u32(a[0] + 4),
                ..Ret::default()
            });
            e.register(MEMBER_GET_STRUCT_CLASS, |e, a| Ret {
                eax: e.mem.u32(a[0] + 4),
                ..Ret::default()
            });

            describing_classes(e);
            let _first = recording_callback(e, FIRST_STEP_CALLBACK);
            let _second = recording_callback(e, SECOND_STEP_CALLBACK);
            let c = class(e, "C", 0);
            let _c_members = members(e, c, &[("m", 0)]);
            args![c, MAP, version].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkmemorystreamreader {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::query_ops;
    const EASY_ALLOC: u32 = 0x00c8_5690;
    const EASY_FREE: u32 = 0x00c8_56c0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEM_COPY: u32 = 0x00cb_1260;
    fn install_router(e: &mut Engine) -> (u32, u32) {
        let router = e.mem.alloc(0x24);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(EASY_ALLOC, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register(EASY_FREE, |_, _| Ret::default());
        e.register(MEM_COPY, copy_double);
        (router, allocator)
    }
    fn copy_double(e: &mut Engine, a: &[u32]) -> Ret {
        let bytes = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0], &bytes);
        Ret {
            eax: a[0],
            ..Ret::default()
        }
    }
    #[test]
    fn hk_memory_stream_reader_destructor() {
        Diff::new(entry!(
            0x00e0_5bb0,
            query_ops::hkmemorystreamreader::hk_memory_stream_reader_destructor(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c8_56c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (_, _allocator) = install_router(e);
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 8, 0x1234_5678);
            let (memory_type, _frees) =
                [(0u32, true), (1, true), (2, false), (0xffff_ffff, false)][0];
            e.mem.set_u32(this + 0x18, memory_type);

            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkgpmesh {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{query_ops, HAVOK};
    fn add_triangle(e: &mut Engine, mesh: u32, a: u32, b: u32, c: u32) -> u32 {
        let triangle = e.mem.alloc(0x50);
        e.mem.set_u32(triangle + 8, a);
        e.mem.set_u32(triangle + 0xc, b);
        e.mem.set_u32(triangle + 0x10, c);
        link_front_for_test(e, mesh + 0x20, triangle);
        triangle
    }
    fn new_mesh(e: &mut Engine) -> u32 {
        e.mem.alloc(0x260)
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
    #[test]
    fn finds_the_edge_between_two_vertices() {
        Diff::new(entry!(
            0x00e1_22d0,
            query_ops::hkgpmesh::finds_the_edge_between_two_vertices(Ptr, Ptr, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let mesh = new_mesh(e);
            let [a, b, c, _d] = [0x100u32, 0x200, 0x300, 0x400];
            let _triangle = add_triangle(e, mesh, a, b, c);
            let out = e.mem.alloc(8);

            let (start, end, _index) = [(a, b, 0u32), (b, c, 1), (c, a, 2)][0];
            e.mem.set_u32(out, 0);
            args![mesh, out, start, end].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkxvertexbuffer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::query_ops;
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

    #[test]
    fn hkx_vertex_buffer_get_vertex_data_ptr() {
        Diff::new(entry!(0x00e3_dfb0, query_ops::hkxvertexbuffer::hkx_vertex_buffer_get_vertex_data_ptr(Ptr, Ptr) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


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
        for (offset, value) in [
            (0x38, 0x1000),
            (0x2c, 0x2000),
            (0x20, 0x3000),
            (0x14, 0x4000),
            (0x08, 0x5000),
        ] {
            e.mem.set_u32(this + offset, value);
        }
        let element = e.mem.alloc(0x10);
        e.mem.set_u32(element, 0x24);
        let (kind, _expected) = [
            (1, 0x1024),
            (2, 0x2024),
            (3, 0x3024),
            (4, 0x4024),
            (5, 0x4024),
            (6, 0x5024),
            (7, 0x5024),
            (0, 0),
            (8, 0),
        ][0];
            e.mem.set_u16(element + 4, kind);
args![this, element].to_vec()
}).run().assert_same();
    }

    #[test]
    fn get_vertex_data_ptr_selects_the_array_by_type() {
        Diff::new(entry!(0x00e3_e020, query_ops::hkxvertexbuffer::get_vertex_data_ptr_selects_the_array_by_type(Ptr, Ptr) -> u32)).goes_by_address(&[0x00e3_dfb0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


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
        for (offset, value) in [
            (0x38, 0x1000),
            (0x2c, 0x2000),
            (0x20, 0x3000),
            (0x14, 0x4000),
            (0x08, 0x5000),
        ] {
            e.mem.set_u32(this + offset, value);
        }
        let element = e.mem.alloc(0x10);
        e.mem.set_u32(element, 0x24);
        let (kind, _expected) = [
            (1, 0x1024),
            (2, 0x2024),
            (3, 0x3024),
            (4, 0x4024),
            (5, 0x4024),
            (6, 0x5024),
            (7, 0x5024),
            (0, 0),
            (8, 0),
        ][0];
            e.mem.set_u16(element + 4, kind);

args![this, element].to_vec()
}).run().assert_same();
    }
}

mod hkainterleaveduncompressedanimation {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{query_ops, HAVOK};
    const NUM_FLOAT_TRACKS: u32 = 0x14;
    const NUM_TRANSFORM_TRACKS: u32 = 0x10;
    const ONES: u32 = 0x010e_c7f0;
    fn animation(e: &mut Engine, transforms: u32, floats: u32) -> u32 {
        let table = e.mem.alloc(0x80);
        e.mem.set_u32(table + 0x10, SAMPLE_SLOT);
        e.mem.set_u32(table + 0x28, 0x00e3_fd20);
        let this = e.mem.alloc(0x80);
        e.mem.set_u32(this, table);
        e.mem.set_u32(this + NUM_TRANSFORM_TRACKS, transforms);
        e.mem.set_u32(this + NUM_FLOAT_TRACKS, floats);
        this
    }

    const SAMPLE_SLOT: u32 = 0x0900_0010;

    #[test]
    fn get_num_data_chunks() {
        Diff::new(entry!(0x00e3_f950, query_ops::hkainterleaveduncompressedanimation::get_num_data_chunks(Ptr, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        for lane in 0..4 {
            e.mem.set_f32(ONES + 4 * lane, 1.0);
        }

        let (transforms, floats, _chunks) = [
            (0u32, 0u32, 1u32),
            (2, 0, 2),
            (0, 3, 2),
            (2, 3, 3),
            (u32::MAX, u32::MAX, 1),
        ][0];
            let anim = animation(e, transforms, floats);
args![anim, 0u32, 0u32].to_vec()
}).run().assert_same();
    }
}

mod hkpprojectilegun {
    const ZERO_F32: u32 = 0x0101_1d78;
    const THREE_F32: u32 = 0x0101_7718;
    const HALF_F32: u32 = 0x0101_6248;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::query_ops;
    const DEFAULT_RELOAD_TIME: u32 = 0x0101_7870;
    const ENTITY_FN_C9C140: u32 = 0x00c9_c140;
    const ENTITY_FN_C9C540: u32 = 0x00c9_c540;
    const FIRST_PERSON_GUN_CONSTRUCTOR: u32 = 0x00e4_6660;
    const FIRST_PERSON_GUN_COPY: u32 = 0x00e4_66a0;
    const FIRST_PERSON_GUN_DESTRUCTOR: u32 = 0x00e4_66e0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const TURN_EPSILON: u32 = 0x0107_18c0;
    const TURN_SCALE: u32 = 0x0107_2f80;
    const WORLD_ADD_ENTITY: u32 = 0x00c9_14d0;
    const WORLD_REMOVE_ENTITY: u32 = 0x00c9_1620;

    const ALLOCATOR_TABLE: u32 = 0x0900_0380;
    const GUN_TABLE: u32 = 0x0900_0300;
    const PROJECTILE_TABLE: u32 = 0x0900_0340;
    const SECOND_BASE_TABLE: u32 = 0x0900_03c0;
    const SLOT_AGE: u32 = 0x0900_010c;
    const SLOT_FIRE: u32 = 0x0900_0100;
    const SLOT_FIRST: u32 = 0x0900_0108;
    const SLOT_FREE: u32 = 0x0900_0110;
    const SLOT_SECOND: u32 = 0x0900_0114;
    const SLOT_STEP: u32 = 0x0900_0104;
    fn gun_with(e: &mut Engine, projectiles: &[(u8, f32)]) -> (u32, Vec<u32>) {
        let gun = e.mem.alloc(0x60);
        e.mem.set_u32(gun, GUN_TABLE);
        let array = e.mem.alloc(4 * projectiles.len().max(1) as u32);
        let mut list = vec![];
        for (index, (flags, age)) in projectiles.iter().enumerate() {
            let projectile = e.mem.alloc(0x30);
            e.mem.set_u32(projectile, PROJECTILE_TABLE);
            e.mem.set_u8(projectile + 0xc, *flags);
            e.mem.set_f32(projectile + 0x14, *age);
            e.mem.set_u32(array + 4 * index as u32, projectile);
            list.push(projectile);
        }
        e.mem.set_u32(gun + 0x2c, array);
        e.mem.set_u32(gun + 0x30, projectiles.len() as u32);
        (gun, list)
    }
    #[test]
    fn hkp_projectile_gun_fire_gun() {
        Diff::new(entry!(
            0x00e4_4bc0,
            query_ops::hkpprojectilegun::hkp_projectile_gun_fire_gun(Ptr, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (countdown, _fires) =
                [(1.0, false), (0.0, true), (-1.0, true), (f32::NAN, true)][0];

            for page in [
                0x0101_1000,
                0x0101_6000,
                0x0101_7000,
                0x0107_1000,
                0x0107_2000,
            ] {
                e.map(page, 0x1000);
            }
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(THREE_F32, 3.0);
            e.mem.set_f32(HALF_F32, 0.5);
            e.mem.set_f32(DEFAULT_RELOAD_TIME, 0.3);
            e.mem.set_f32(TURN_EPSILON, 1.0e-5);
            e.mem.set_f64(TURN_SCALE, -5.0);
            e.put_vtable(
                GUN_TABLE,
                &[0, 0, 0, 0, 0, 0, 0, 0, 0, SLOT_FIRE, SLOT_STEP],
            );
            e.put_vtable(PROJECTILE_TABLE, &[0, 0, 0, SLOT_FIRST, 0, SLOT_AGE]);
            e.put_vtable(ALLOCATOR_TABLE, &[0, 0, 0, 0, SLOT_FREE]);
            e.put_vtable(SECOND_BASE_TABLE, &[0, 0, 0, 0, SLOT_SECOND]);
            for address in [
                SLOT_FIRE,
                SLOT_STEP,
                SLOT_FIRST,
                SLOT_AGE,
                SLOT_FREE,
                SLOT_SECOND,
                REMOVE_REFERENCE,
                WORLD_ADD_ENTITY,
                WORLD_REMOVE_ENTITY,
                ENTITY_FN_C9C540,
                ENTITY_FN_C9C140,
                FIRST_PERSON_GUN_CONSTRUCTOR,
                FIRST_PERSON_GUN_COPY,
                FIRST_PERSON_GUN_DESTRUCTOR,
            ] {
                e.register(address, |_, _| Ret::default());
            }
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, ALLOCATOR_TABLE);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });

            let (gun, _) = gun_with(e, &[]);
            e.mem.set_f32(gun + 0x24, 2.5);
            e.mem.set_f32(gun + 0x28, countdown);
            args![gun, 7u32, 8u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_projectile_gun_step_gun() {
        Diff::new(entry!(
            0x00e4_4be0,
            query_ops::hkpprojectilegun::hkp_projectile_gun_step_gun(
                Ptr, f32, u32, u32, u32, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (countdown, _expected) = [(3.0, 2.5), (0.0, 0.0), (-1.0, -1.0)][0];

            for page in [
                0x0101_1000,
                0x0101_6000,
                0x0101_7000,
                0x0107_1000,
                0x0107_2000,
            ] {
                e.map(page, 0x1000);
            }
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(THREE_F32, 3.0);
            e.mem.set_f32(HALF_F32, 0.5);
            e.mem.set_f32(DEFAULT_RELOAD_TIME, 0.3);
            e.mem.set_f32(TURN_EPSILON, 1.0e-5);
            e.mem.set_f64(TURN_SCALE, -5.0);
            e.put_vtable(
                GUN_TABLE,
                &[0, 0, 0, 0, 0, 0, 0, 0, 0, SLOT_FIRE, SLOT_STEP],
            );
            e.put_vtable(PROJECTILE_TABLE, &[0, 0, 0, SLOT_FIRST, 0, SLOT_AGE]);
            e.put_vtable(ALLOCATOR_TABLE, &[0, 0, 0, 0, SLOT_FREE]);
            e.put_vtable(SECOND_BASE_TABLE, &[0, 0, 0, 0, SLOT_SECOND]);
            for address in [
                SLOT_FIRE,
                SLOT_STEP,
                SLOT_FIRST,
                SLOT_AGE,
                SLOT_FREE,
                SLOT_SECOND,
                REMOVE_REFERENCE,
                WORLD_ADD_ENTITY,
                WORLD_REMOVE_ENTITY,
                ENTITY_FN_C9C540,
                ENTITY_FN_C9C140,
                FIRST_PERSON_GUN_CONSTRUCTOR,
                FIRST_PERSON_GUN_COPY,
                FIRST_PERSON_GUN_DESTRUCTOR,
            ] {
                e.register(address, |_, _| Ret::default());
            }
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, ALLOCATOR_TABLE);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });

            let (gun, _) = gun_with(e, &[]);
            e.mem.set_f32(gun + 0x28, countdown);
            args![gun, 0.5f32, 1u32, 2u32, 3u32, 4u32, 5u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn adding_the_entity_runs_the_extra_function_only_for_flag_four() {
        Diff::new(entry!(0x00e4_4c90, query_ops::hkpprojectilegun::adding_the_entity_runs_the_extra_function_only_for_flag_four(Ptr, Ptr))).goes_by_address(&[0x00c9_c540,0x00c9_14d0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let (flags, _extra) = [(0x04, true), (0x00, false)][0];

        for page in [
            0x0101_1000,
            0x0101_6000,
            0x0101_7000,
            0x0107_1000,
            0x0107_2000,
        ] {
            e.map(page, 0x1000);
        }
        e.mem.set_f32(ZERO_F32, 0.0);
        e.mem.set_f32(THREE_F32, 3.0);
        e.mem.set_f32(HALF_F32, 0.5);
        e.mem.set_f32(DEFAULT_RELOAD_TIME, 0.3);
        e.mem.set_f32(TURN_EPSILON, 1.0e-5);
        e.mem.set_f64(TURN_SCALE, -5.0);
        e.put_vtable(
            GUN_TABLE,
            &[0, 0, 0, 0, 0, 0, 0, 0, 0, SLOT_FIRE, SLOT_STEP],
        );
        e.put_vtable(PROJECTILE_TABLE, &[0, 0, 0, SLOT_FIRST, 0, SLOT_AGE]);
        e.put_vtable(ALLOCATOR_TABLE, &[0, 0, 0, 0, SLOT_FREE]);
        e.put_vtable(SECOND_BASE_TABLE, &[0, 0, 0, 0, SLOT_SECOND]);
        for address in [
            SLOT_FIRE,
            SLOT_STEP,
            SLOT_FIRST,
            SLOT_AGE,
            SLOT_FREE,
            SLOT_SECOND,
            REMOVE_REFERENCE,
            WORLD_ADD_ENTITY,
            WORLD_REMOVE_ENTITY,
            ENTITY_FN_C9C540,
            ENTITY_FN_C9C140,
            FIRST_PERSON_GUN_CONSTRUCTOR,
            FIRST_PERSON_GUN_COPY,
            FIRST_PERSON_GUN_DESTRUCTOR,
        ] {
            e.register(address, |_, _| Ret::default());
        }
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, ALLOCATOR_TABLE);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });


            let (_, list) = gun_with(e, &[(flags, 0.0)]);
            e.mem.set_u32(list[0] + 0x10, 0x1234);
args![list[0], 0x5555u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn releasing_the_entity_removes_it_from_a_world_it_is_in() {
        Diff::new(entry!(
            0x00e4_4ea0,
            query_ops::hkpprojectilegun::releasing_the_entity_removes_it_from_a_world_it_is_in(Ptr)
        ))
        .goes_by_address(&[0x00e4_4cf0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            for page in [
                0x0101_1000,
                0x0101_6000,
                0x0101_7000,
                0x0107_1000,
                0x0107_2000,
            ] {
                e.map(page, 0x1000);
            }
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(THREE_F32, 3.0);
            e.mem.set_f32(HALF_F32, 0.5);
            e.mem.set_f32(DEFAULT_RELOAD_TIME, 0.3);
            e.mem.set_f32(TURN_EPSILON, 1.0e-5);
            e.mem.set_f64(TURN_SCALE, -5.0);
            e.put_vtable(
                GUN_TABLE,
                &[0, 0, 0, 0, 0, 0, 0, 0, 0, SLOT_FIRE, SLOT_STEP],
            );
            e.put_vtable(PROJECTILE_TABLE, &[0, 0, 0, SLOT_FIRST, 0, SLOT_AGE]);
            e.put_vtable(ALLOCATOR_TABLE, &[0, 0, 0, 0, SLOT_FREE]);
            e.put_vtable(SECOND_BASE_TABLE, &[0, 0, 0, 0, SLOT_SECOND]);
            for address in [
                SLOT_FIRE,
                SLOT_STEP,
                SLOT_FIRST,
                SLOT_AGE,
                SLOT_FREE,
                SLOT_SECOND,
                REMOVE_REFERENCE,
                WORLD_ADD_ENTITY,
                WORLD_REMOVE_ENTITY,
                ENTITY_FN_C9C540,
                ENTITY_FN_C9C140,
                FIRST_PERSON_GUN_CONSTRUCTOR,
                FIRST_PERSON_GUN_COPY,
                FIRST_PERSON_GUN_DESTRUCTOR,
            ] {
                e.register(address, |_, _| Ret::default());
            }
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, ALLOCATOR_TABLE);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });

            let (_, list) = gun_with(e, &[(0x00, 0.0)]);
            e.call(0x00e4_4cf0, &args![list[0]]);

            let entity = e.mem.alloc(0x20);
            e.mem.set_u32(list[0] + 0x10, entity);
            e.call(0x00e4_4cf0, &args![list[0]]);

            e.mem.set_u32(entity + 8, 0x777);
            e.mem.set_u32(list[0] + 0x10, entity);
            e.call(0x00e4_4cf0, &args![list[0]]);

            e.mem.set_u32(list[0] + 0x10, entity);
            args![list[0]].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_projectile_gun_clear_projectiles() {
        Diff::new(entry!(
            0x00e4_4eb0,
            query_ops::hkpprojectilegun::hkp_projectile_gun_clear_projectiles(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            for address in [0x00e4_4eb0, 0x00e4_4f50] {
                for page in [
                    0x0101_1000,
                    0x0101_6000,
                    0x0101_7000,
                    0x0107_1000,
                    0x0107_2000,
                ] {
                    e.map(page, 0x1000);
                }
                e.mem.set_f32(ZERO_F32, 0.0);
                e.mem.set_f32(THREE_F32, 3.0);
                e.mem.set_f32(HALF_F32, 0.5);
                e.mem.set_f32(DEFAULT_RELOAD_TIME, 0.3);
                e.mem.set_f32(TURN_EPSILON, 1.0e-5);
                e.mem.set_f64(TURN_SCALE, -5.0);
                e.put_vtable(
                    GUN_TABLE,
                    &[0, 0, 0, 0, 0, 0, 0, 0, 0, SLOT_FIRE, SLOT_STEP],
                );
                e.put_vtable(PROJECTILE_TABLE, &[0, 0, 0, SLOT_FIRST, 0, SLOT_AGE]);
                e.put_vtable(ALLOCATOR_TABLE, &[0, 0, 0, 0, SLOT_FREE]);
                e.put_vtable(SECOND_BASE_TABLE, &[0, 0, 0, 0, SLOT_SECOND]);
                for address in [
                    SLOT_FIRE,
                    SLOT_STEP,
                    SLOT_FIRST,
                    SLOT_AGE,
                    SLOT_FREE,
                    SLOT_SECOND,
                    REMOVE_REFERENCE,
                    WORLD_ADD_ENTITY,
                    WORLD_REMOVE_ENTITY,
                    ENTITY_FN_C9C540,
                    ENTITY_FN_C9C140,
                    FIRST_PERSON_GUN_CONSTRUCTOR,
                    FIRST_PERSON_GUN_COPY,
                    FIRST_PERSON_GUN_DESTRUCTOR,
                ] {
                    e.register(address, |_, _| Ret::default());
                }
                let allocator = e.mem.alloc(8);
                e.mem.set_u32(allocator, ALLOCATOR_TABLE);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });

                let (gun, _list) = gun_with(e, &[(0x00, 0.0), (0x01, 0.0)]);
                if address == 0x00e4_4eb0 {
                    e.call(address, &args![gun]);
                } else {
                    e.call(address, &args![gun, 0u32]);
                }
            }

            for page in [
                0x0101_1000,
                0x0101_6000,
                0x0101_7000,
                0x0107_1000,
                0x0107_2000,
            ] {
                e.map(page, 0x1000);
            }
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(THREE_F32, 3.0);
            e.mem.set_f32(HALF_F32, 0.5);
            e.mem.set_f32(DEFAULT_RELOAD_TIME, 0.3);
            e.mem.set_f32(TURN_EPSILON, 1.0e-5);
            e.mem.set_f64(TURN_SCALE, -5.0);
            e.put_vtable(
                GUN_TABLE,
                &[0, 0, 0, 0, 0, 0, 0, 0, 0, SLOT_FIRE, SLOT_STEP],
            );
            e.put_vtable(PROJECTILE_TABLE, &[0, 0, 0, SLOT_FIRST, 0, SLOT_AGE]);
            e.put_vtable(ALLOCATOR_TABLE, &[0, 0, 0, 0, SLOT_FREE]);
            e.put_vtable(SECOND_BASE_TABLE, &[0, 0, 0, 0, SLOT_SECOND]);
            for address in [
                SLOT_FIRE,
                SLOT_STEP,
                SLOT_FIRST,
                SLOT_AGE,
                SLOT_FREE,
                SLOT_SECOND,
                REMOVE_REFERENCE,
                WORLD_ADD_ENTITY,
                WORLD_REMOVE_ENTITY,
                ENTITY_FN_C9C540,
                ENTITY_FN_C9C140,
                FIRST_PERSON_GUN_CONSTRUCTOR,
                FIRST_PERSON_GUN_COPY,
                FIRST_PERSON_GUN_DESTRUCTOR,
            ] {
                e.register(address, |_, _| Ret::default());
            }
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, ALLOCATOR_TABLE);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });

            let (gun, _) = gun_with(e, &[]);
            e.mem.set_u32(gun + 0x30, 0xffff_fffe);
            args![gun].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn constructors_set_the_vtable_and_an_empty_array() {
        Diff::new(entry!(0x00e4_5010, query_ops::hkpprojectilegun::constructors_set_the_vtable_and_an_empty_array(Ptr, u32) -> Ptr)).goes_by_address(&[0x00e4_66a0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        for page in [
            0x0101_1000,
            0x0101_6000,
            0x0101_7000,
            0x0107_1000,
            0x0107_2000,
        ] {
            e.map(page, 0x1000);
        }
        e.mem.set_f32(ZERO_F32, 0.0);
        e.mem.set_f32(THREE_F32, 3.0);
        e.mem.set_f32(HALF_F32, 0.5);
        e.mem.set_f32(DEFAULT_RELOAD_TIME, 0.3);
        e.mem.set_f32(TURN_EPSILON, 1.0e-5);
        e.mem.set_f64(TURN_SCALE, -5.0);
        e.put_vtable(
            GUN_TABLE,
            &[0, 0, 0, 0, 0, 0, 0, 0, 0, SLOT_FIRE, SLOT_STEP],
        );
        e.put_vtable(PROJECTILE_TABLE, &[0, 0, 0, SLOT_FIRST, 0, SLOT_AGE]);
        e.put_vtable(ALLOCATOR_TABLE, &[0, 0, 0, 0, SLOT_FREE]);
        e.put_vtable(SECOND_BASE_TABLE, &[0, 0, 0, 0, SLOT_SECOND]);
        for address in [
            SLOT_FIRE,
            SLOT_STEP,
            SLOT_FIRST,
            SLOT_AGE,
            SLOT_FREE,
            SLOT_SECOND,
            REMOVE_REFERENCE,
            WORLD_ADD_ENTITY,
            WORLD_REMOVE_ENTITY,
            ENTITY_FN_C9C540,
            ENTITY_FN_C9C140,
            FIRST_PERSON_GUN_CONSTRUCTOR,
            FIRST_PERSON_GUN_COPY,
            FIRST_PERSON_GUN_DESTRUCTOR,
        ] {
            e.register(address, |_, _| Ret::default());
        }
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, ALLOCATOR_TABLE);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });


        let gun = e.mem.alloc(0x60);
        e.mem.set_u32(gun + 0x2c, 0x99);










        let other = e.mem.alloc(0x60);
        e.mem.set_u32(other + 0x2c, 0x99);
        e.mem.set_u32(other + 0x30, 0x99);
args![other, 0xccu32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_projectile_gun_destructor() {
        Diff::new(entry!(
            0x00e4_5040,
            query_ops::hkpprojectilegun::hkp_projectile_gun_destructor(Ptr)
        ))
        .goes_by_address(&[0x00e4_4eb0, 0x00c8_5750, 0x00e4_66e0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (capacity, _frees) = [(4u32, true), (0x8000_0004, false)][0];

            for page in [
                0x0101_1000,
                0x0101_6000,
                0x0101_7000,
                0x0107_1000,
                0x0107_2000,
            ] {
                e.map(page, 0x1000);
            }
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(THREE_F32, 3.0);
            e.mem.set_f32(HALF_F32, 0.5);
            e.mem.set_f32(DEFAULT_RELOAD_TIME, 0.3);
            e.mem.set_f32(TURN_EPSILON, 1.0e-5);
            e.mem.set_f64(TURN_SCALE, -5.0);
            e.put_vtable(
                GUN_TABLE,
                &[0, 0, 0, 0, 0, 0, 0, 0, 0, SLOT_FIRE, SLOT_STEP],
            );
            e.put_vtable(PROJECTILE_TABLE, &[0, 0, 0, SLOT_FIRST, 0, SLOT_AGE]);
            e.put_vtable(ALLOCATOR_TABLE, &[0, 0, 0, 0, SLOT_FREE]);
            e.put_vtable(SECOND_BASE_TABLE, &[0, 0, 0, 0, SLOT_SECOND]);
            for address in [
                SLOT_FIRE,
                SLOT_STEP,
                SLOT_FIRST,
                SLOT_AGE,
                SLOT_FREE,
                SLOT_SECOND,
                REMOVE_REFERENCE,
                WORLD_ADD_ENTITY,
                WORLD_REMOVE_ENTITY,
                ENTITY_FN_C9C540,
                ENTITY_FN_C9C140,
                FIRST_PERSON_GUN_CONSTRUCTOR,
                FIRST_PERSON_GUN_COPY,
                FIRST_PERSON_GUN_DESTRUCTOR,
            ] {
                e.register(address, |_, _| Ret::default());
            }
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, ALLOCATOR_TABLE);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });

            let (gun, _list) = gun_with(e, &[(0x00, 0.0), (0x00, 0.0)]);
            let _data = e.mem.u32(gun + 0x2c);
            e.mem.set_u32(gun + 0x34, capacity);
            args![gun].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_116_two_object_thunk_replaces_minus_one_by_the_chain_root {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{query_ops, HAVOK};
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
    fn node(e: &mut Engine, parent: u32, value: u32) -> u32 {
        let node = e.mem.alloc(0x30);
        e.mem.set_u32(node + 0xc, parent);
        e.mem.set_u32(node + 0x1c, value);
        node
    }
    fn selective_filter(e: &mut Engine, a: u32, b: u32) -> u32 {
        let this = e.mem.alloc(0xd0) + 0x20;
        e.mem.set_u32(this + 0x34 + 4 * a, 1 << b);
        this
    }
    #[test]
    fn two_object_thunk_replaces_minus_one_by_the_chain_root() {
        Diff::new(entry!(0x00e4_8ae0, query_ops::support_116_two_object_thunk_replaces_minus_one_by_the_chain_root::two_object_thunk_replaces_minus_one_by_the_chain_root(Ptr, u32, u32, u32, u32, u32, u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let out = e.mem.alloc(8);
        let base = selective_filter(e, 3, 2);
        let root = node(e, 0, 3);
        let leaf = node(e, root, 9);
        let other_root = node(e, 0, 2);
        let other_leaf = node(e, other_root, 8);
        let minus_one = answering_object(e, 0x0ff0_0300, u32::MAX);
        let _plain = answering_object(e, 0x0ff0_0400, 2);

        let _words = args![
            base + 0xc,
            out,
            0u32,
            leaf,
            other_leaf,
            minus_one,
            minus_one,
            1u32,
            2u32
        ];

        let seven = answering_object(e, 0x0ff0_0500, 7);
args![base + 0xc,
                out,
                0u32,
                leaf,
                other_leaf,
                minus_one,
                seven,
                1u32,
                2u32].to_vec()
}).run().assert_same();
    }
}

mod support_114_factorial_table_and_product {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{query_ops, HAVOK};

    #[test]
    fn factorial_table_and_product() {
        Diff::new(entry!(0x00e5_3090, query_ops::support_114_factorial_table_and_product::factorial_table_and_product(i32) -> i32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|_,_|{


args![6i32].to_vec()
}).run().assert_same();
    }
}

mod support_115_member_initialisation {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{query_ops, HAVOK};

    #[test]
    fn member_initialisation() {
        Diff::new(entry!(0x00e6_07c0, query_ops::support_115_member_initialisation::member_initialisation(Ptr, f32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let this = Ptr::<()>::new(e.mem.alloc(0x40));

        let _base = this.addr();






args![this, f32::from_bits(0x7f80_0001)].to_vec()
}).run().assert_same();
    }
}

mod support_116_updates_the_best_direction_only_when_it_is_farther {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{query_ops, HAVOK};
    const HALVES: u32 = 0x010c_71d0;
    const SIGN_MASK: u32 = 0x010c_44d0;
    const THREES: u32 = 0x010c_71c0;
    fn alloc_ptr(e: &mut Engine, size: u32) -> Ptr {
        Ptr::new(e.mem.alloc(size))
    }
    fn make_machine(e: &mut Engine) -> Ptr {
        e.map(0x0126_9000, 0x1000);
        let machine = alloc_ptr(e, 0x80);
        let m = machine.addr();
        store_vec4(e, m, [1.0, 0.0, 0.0, 0.0]);
        store_vec4(e, m + 0x10, [0.0, 1.0, 0.0, 0.0]);
        store_vec4(e, m + 0x20, [0.0, 0.0, 1.0, 0.0]);
        store_vec4(e, m + 0x30, [1.0, 2.0, 3.0, 0.0]);
        let shape_a = make_shape(e, SHAPE_A_SUPPORT, 0x0126_9000, 10.0);
        let shape_b = make_shape(e, SHAPE_B_SUPPORT, 0x0126_9100, 3.0);
        e.mem.set_u32(m + 0x54, shape_a);
        e.mem.set_u32(m + 0x58, shape_b);
        machine
    }
    fn put_vec4(e: &mut Engine, values: [f32; 4]) -> Ptr {
        let at = alloc_ptr(e, 16);
        store_vec4(e, at.addr(), values);
        at
    }
    fn with_constants(e: &mut Engine) {
        e.map(0x010c_4000, 0x4000);
        e.map(0x0102_2000, 0x1000);
        e.map(0x0101_1000, 0x1000);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            e.mem.set_f32(THREES + 4 * lane, 3.0);
            e.mem.set_f32(HALVES + 4 * lane, 0.5);
        }
        e.mem.set_f64(0x0102_29b8, 1.0 / 2_147_483_648.0);
    }
    const SHAPE_A_SUPPORT: u32 = 0x00aa_1000;
    const SHAPE_B_SUPPORT: u32 = 0x00aa_1100;
    fn make_shape(e: &mut Engine, support: u32, vtable: u32, scale: f32) -> u32 {
        e.put_vtable(vtable, &[0, support]);
        let object = e.mem.alloc(8);
        e.mem.set_u32(object, vtable);
        e.register_double(support, move |e, a| {
            let direction = load_vec4(e, a[1]);
            store_vec4(e, a[2], direction.map(|lane| lane * scale));
            Ret::default()
        });
        object
    }
    pub(crate) fn load_vec4(e: &Engine, at: u32) -> Vec4 {
        [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
    }
    pub(crate) type Vec4 = [f32; 4];
    pub(crate) fn store_vec4(e: &mut Engine, at: u32, v: Vec4) {
        for (i, lane) in v.into_iter().enumerate() {
            e.mem.set_u32(at + 4 * i as u32, lane.to_bits());
        }
    }

    fn vec_at(e: &Engine, at: u32) -> [f32; 4] {
        load_vec4(e, at)
    }
    #[test]
    fn updates_the_best_direction_only_when_it_is_farther() {
        Diff::new(entry!(0x00e6_25c0, query_ops::support_116_updates_the_best_direction_only_when_it_is_farther::updates_the_best_direction_only_when_it_is_farther(Ptr, Ptr, Ptr, Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let (limit, _expect_update) = [(-100.0f32, true), (1000.0, false)][0];

            with_constants(e);
            let machine = make_machine(e);
            let m = machine.addr();
            let shape_a = e.mem.u32(m + 0x54);
            let shape_b = e.mem.u32(m + 0x58);
            let direction = put_vec4(e, [1.0, 0.5, 0.0, 0.0]);
            let out = alloc_ptr(e, 0x40);
            e.mem.set_f32(out.addr() + 0x3c, limit);
            e.mem.set_f32(out.addr() + 0x30, 9.0);
args![Ptr::<()>::new(shape_a),
                    machine,
                    direction,
                    Ptr::<()>::new(shape_b),
                    out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn keeps_the_farther_support_point() {
        Diff::new(entry!(0x00e6_2c60, query_ops::support_116_updates_the_best_direction_only_when_it_is_farther::keeps_the_farther_support_point(Ptr, Ptr, Ptr, Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let (origin_x, _expect_copy) = [(-100.0f32, true), (100.0, false)][0];

            with_constants(e);
            let machine = make_machine(e);
            let direction = put_vec4(e, [1.0, 0.0, 0.0, 0.0]);
            let origin = put_vec4(e, [origin_x, 0.0, 0.0, 0.0]);
            let best = alloc_ptr(e, 16);
            let vertex = alloc_ptr(e, 0x40);
            {
                let offset = 0x30u32;
                e.mem.set_u32(vertex.addr() + offset, 0x7777);
            }

            let near = alloc_ptr(e, 0x30);
            e.call(0x00e6_2b20, &args![machine, direction, near]);
            let near_point = vec_at(e, near.addr());
            let negated = put_vec4(e, [-1.0, -0.0, -0.0, -0.0]);
            let far = alloc_ptr(e, 0x30);
            e.call(0x00e6_2b20, &args![machine, negated, far]);
            let far_point = vec_at(e, far.addr());
            let _d1 = near_point[0] - origin_x;
            let _d2 = -(far_point[0] - origin_x);
args![machine, best, direction, origin, vertex].to_vec()
}).run().assert_same();
    }
}
